//! Real Windows cross-process **Kernel Shared Memory** (`CreateFileMappingW` / `MapViewOfFile`)
//! protected by an explicit **restricted SDDL DACL** (`D:P(A;;GA;;;OW)(A;;GA;;;SY)` — owner + SYSTEM only!)
//! carrying `ULTF` binary frames with an atomic seqlock header.

#[cfg(windows)]
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering, fence};
#[cfg(windows)]
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
};
#[cfg(windows)]
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
#[cfg(windows)]
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
#[cfg(windows)]
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS,
    MapViewOfFile, OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile,
};
#[cfg(windows)]
use windows::core::PCWSTR;

use ultron_connector::wire::{DecodedUltfFrame, MsgType, decode_ultf_frame, encode_ultf_frame};

const SHM_HEADER_BYTES: usize = 16; // [seq_even_odd: u64][frame_len: u64]

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
pub struct OsShmChannel {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    capacity_bytes: usize,
}

#[cfg(windows)]
unsafe impl Send for OsShmChannel {}
#[cfg(windows)]
unsafe impl Sync for OsShmChannel {}

#[cfg(windows)]
impl OsShmChannel {
    /// Creates a new DACL-restricted named kernel file mapping (`Local\ultron_...`).
    /// Grants access strictly to Creator Owner (`OW`) and LocalSystem (`SY`).
    pub fn create_restricted(name: &str, payload_capacity_bytes: usize) -> Result<Self, String> {
        let total = SHM_HEADER_BYTES
            .checked_add(payload_capacity_bytes)
            .ok_or("SHM capacity overflow")?;
        if payload_capacity_bytes == 0 {
            return Err("SHM capacity must be positive".to_string());
        }
        if !name.starts_with("Local\\ultron_")
            || name.contains('\0')
            || name["Local\\".len()..].contains('\\')
        {
            return Err("invalid SHM object name (must match Local\\ultron_<safe_id>)".to_string());
        }
        unsafe {
            let sddl = to_wide("D:P(A;;GA;;;OW)(A;;GA;;;SY)");
            let mut sd = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
            .map_err(|e| format!("ConvertStringSecurityDescriptorToSecurityDescriptorW failed: {}", e))?;
            let sa = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd.0,
                bInheritHandle: false.into(),
            };
            let wname = to_wide(name);
            let high = (total as u64 >> 32) as u32;
            let low = (total as u64 & 0xFFFF_FFFF) as u32;
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                Some(&sa),
                PAGE_READWRITE,
                high,
                low,
                PCWSTR(wname.as_ptr()),
            );
            let _ = LocalFree(Some(windows::Win32::Foundation::HLOCAL(sd.0)));
            let handle = handle.map_err(|e| format!("CreateFileMappingW failed: {}", e))?;
            // Reject name-squatter pre-existing kernel mappings retaining permissive DACL (`AUD-H33`)!
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return Err(format!("SHM object '{}' already exists (refusing potential name squatter)", name));
            }
            let view = MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, total);
            if view.Value.is_null() {
                let _ = CloseHandle(handle);
                return Err("MapViewOfFile failed".to_string());
            }
            // Zero seqlock header.
            std::ptr::write_bytes(view.Value as *mut u8, 0, SHM_HEADER_BYTES);
            Ok(Self {
                handle,
                view,
                capacity_bytes: total,
            })
        }
    }

    pub fn open_existing(name: &str, payload_capacity_bytes: usize) -> Result<Self, String> {
        let total = SHM_HEADER_BYTES
            .checked_add(payload_capacity_bytes)
            .ok_or("SHM capacity overflow")?;
        unsafe {
            let wname = to_wide(name);
            let handle = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(wname.as_ptr()))
                .map_err(|e| format!("OpenFileMappingW failed: {}", e))?;
            let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, total);
            if view.Value.is_null() {
                let _ = CloseHandle(handle);
                return Err("MapViewOfFile (open) failed".to_string());
            }
            Ok(Self {
                handle,
                view,
                capacity_bytes: total,
            })
        }
    }

    /// Seqlock write with explicit fences and atomic payload byte writes (`AUD-C12`).
    /// Takes `&mut self` to forbid concurrent writer interleaving in safe Rust.
    pub fn write_ultf_frame(
        &mut self,
        msg_type: MsgType,
        flags: u16,
        stream_id: u32,
        body_seq: u64,
        capture_unix_ns: u64,
        payload: &[u8],
    ) -> Result<(), String> {
        let frame = encode_ultf_frame(msg_type, flags, stream_id, body_seq, capture_unix_ns, payload)?;
        let end = SHM_HEADER_BYTES
            .checked_add(frame.len())
            .ok_or("SHM write size overflow")?;
        if end > self.capacity_bytes {
            return Err(format!(
                "ULTF frame {} bytes exceeds SHM slot {}",
                frame.len(),
                self.capacity_bytes - SHM_HEADER_BYTES
            ));
        }
        unsafe {
            let base = self.view.Value as *mut u8;
            let seq_ptr = &*(base as *const AtomicU64);
            let len_ptr = &*((base.add(8)) as *const AtomicU64);
            let data_ptr = base.add(SHM_HEADER_BYTES) as *const AtomicU8;
            let s0 = seq_ptr.load(Ordering::Relaxed);
            seq_ptr.store(s0.wrapping_add(1) | 1, Ordering::Relaxed); // odd = writing
            fence(Ordering::Release);
            for (i, &b) in frame.iter().enumerate() {
                (*data_ptr.add(i)).store(b, Ordering::Relaxed);
            }
            len_ptr.store(frame.len() as u64, Ordering::Relaxed);
            fence(Ordering::Release);
            seq_ptr.store((s0.wrapping_add(2)) & !1, Ordering::Release); // even = committed
        }
        Ok(())
    }

    /// Zero-torn-read seqlock read with explicit acquire fences + atomic byte loads + strict `ULTF` validation.
    pub fn read_ultf_frame(&self) -> Result<Option<DecodedUltfFrame>, String> {
        unsafe {
            let base = self.view.Value as *const u8;
            let seq_ptr = &*(base as *const AtomicU64);
            let len_ptr = &*((base.add(8)) as *const AtomicU64);
            let data_ptr = base.add(SHM_HEADER_BYTES) as *const AtomicU8;
            let s_before = seq_ptr.load(Ordering::Acquire);
            if s_before == 0 || (s_before & 1) == 1 {
                return Ok(None);
            }
            let len_u64 = len_ptr.load(Ordering::Relaxed);
            let len = usize::try_from(len_u64).map_err(|_| "corrupt SHM frame_len".to_string())?;
            let end = SHM_HEADER_BYTES
                .checked_add(len)
                .ok_or("corrupt SHM frame_len overflow".to_string())?;
            if len == 0 || end > self.capacity_bytes {
                return Err("corrupt SHM frame_len".to_string());
            }
            let mut copy = Vec::with_capacity(len);
            for i in 0..len {
                copy.push((*data_ptr.add(i)).load(Ordering::Relaxed));
            }
            fence(Ordering::Acquire);
            let s_after = seq_ptr.load(Ordering::Relaxed);
            if s_before != s_after {
                return Ok(None);
            }
            decode_ultf_frame(&copy).map(Some)
        }
    }
}

#[cfg(windows)]
impl Drop for OsShmChannel {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}
