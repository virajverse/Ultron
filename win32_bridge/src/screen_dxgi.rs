//! Real Windows **DXGI Desktop Duplication** capture (`~1-3 ms` GPU frame readback)
//! preserving exact `RowPitch` stride and surfacing `DXGI_ERROR_ACCESS_LOST` honestly!

#[cfg(windows)]
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
#[cfg(windows)]
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Resource, ID3D11Texture2D,
};
#[cfg(windows)]
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
#[cfg(windows)]
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter,
    IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
};
#[cfg(windows)]
use windows::core::Interface;

use ultron_organ_eye::retina::{PixelFormat, RawImage};

#[derive(Clone, Debug)]
pub struct CapturedDesktopFrame {
    pub width: u32,
    pub height: u32,
    pub row_pitch: usize,
    pub bgra_bytes: Vec<u8>,
}

impl CapturedDesktopFrame {
    pub fn as_raw_image(&self) -> RawImage<'_> {
        RawImage {
            width: self.width,
            height: self.height,
            row_pitch: Some(self.row_pitch),
            format: PixelFormat::Bgra32,
            data: &self.bgra_bytes,
        }
    }
}

#[derive(Debug)]
pub enum DxgiCaptureOutcome {
    Frame(CapturedDesktopFrame),
    Timeout,
    AccessLost,
}

#[cfg(windows)]
pub struct DxgiDuplicator {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging: Option<(ID3D11Texture2D, u32, u32)>,
}

#[cfg(windows)]
impl DxgiDuplicator {
    pub fn open_primary() -> Result<Self, String> {
        unsafe {
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                windows::Win32::Foundation::HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .map_err(|e| format!("D3D11CreateDevice failed: {}", e))?;
            let device = device.ok_or("D3D11CreateDevice returned null device")?;
            let context = context.ok_or("D3D11CreateDevice returned null context")?;

            let dxgi_device: IDXGIDevice = device
                .cast()
                .map_err(|e| format!("cast IDXGIDevice failed: {}", e))?;
            let adapter: IDXGIAdapter = dxgi_device
                .GetAdapter()
                .map_err(|e| format!("GetAdapter failed: {}", e))?;
            let output = adapter
                .EnumOutputs(0)
                .map_err(|e| format!("EnumOutputs(0) failed: {}", e))?;
            let output1: IDXGIOutput1 = output
                .cast()
                .map_err(|e| format!("cast IDXGIOutput1 failed: {}", e))?;
            let duplication = output1
                .DuplicateOutput(&device)
                .map_err(|e| format!("DuplicateOutput failed: {}", e))?;
            Ok(Self {
                device,
                context,
                duplication,
                staging: None,
            })
        }
    }

    pub fn capture_frame(&mut self, timeout_ms: u32) -> Result<DxgiCaptureOutcome, String> {
        unsafe {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource: Option<IDXGIResource> = None;
            let hr = self
                .duplication
                .AcquireNextFrame(timeout_ms, &mut info, &mut resource);
            if let Err(err) = hr {
                if err.code() == DXGI_ERROR_WAIT_TIMEOUT {
                    return Ok(DxgiCaptureOutcome::Timeout);
                }
                if err.code() == DXGI_ERROR_ACCESS_LOST {
                    return Ok(DxgiCaptureOutcome::AccessLost);
                }
                return Err(format!("AcquireNextFrame failed: {}", err));
            }
            struct FrameReleaseGuard<'a>(&'a IDXGIOutputDuplication);
            impl<'a> Drop for FrameReleaseGuard<'a> {
                fn drop(&mut self) {
                    unsafe {
                        let _ = self.0.ReleaseFrame();
                    }
                }
            }
            let _guard = FrameReleaseGuard(&self.duplication);

            let res = resource.ok_or("AcquireNextFrame returned null resource")?;
            let tex: ID3D11Texture2D = res
                .cast()
                .map_err(|e| format!("cast ID3D11Texture2D failed: {}", e))?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut desc);
            let w = desc.Width;
            let h = desc.Height;
            // Fail honestly instead of silently emitting black/stale BGRA32 frames on HDR/10-bit monitors (`AUD-H32`)!
            if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
                return Err(format!(
                    "unsupported DXGI desktop format {:?} (expected B8G8R8A8_UNORM)",
                    desc.Format
                ));
            }

            let need_staging = match self.staging {
                Some((_, sw, sh)) => sw != w || sh != h,
                None => true,
            };
            if need_staging {
                let mut sdesc = desc;
                sdesc.Usage = D3D11_USAGE_STAGING;
                sdesc.BindFlags = 0;
                sdesc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                sdesc.MiscFlags = 0;
                sdesc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
                let mut stex: Option<ID3D11Texture2D> = None;
                self.device
                    .CreateTexture2D(&sdesc, None, Some(&mut stex))
                    .map_err(|e| format!("CreateTexture2D staging failed: {}", e))?;
                let stex = stex.ok_or("CreateTexture2D returned null")?;
                self.staging = Some((stex, w, h));
            }
            let stex = &self.staging.as_ref().unwrap().0;
            let dst_res: ID3D11Resource = stex.cast().map_err(|e| format!("dst cast: {}", e))?;
            let src_res: ID3D11Resource = tex.cast().map_err(|e| format!("src cast: {}", e))?;
            self.context.CopyResource(&dst_res, &src_res);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&dst_res, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|e| format!("Map staging failed: {}", e))?;
            struct UnmapGuard<'a>(&'a ID3D11DeviceContext, &'a ID3D11Resource);
            impl<'a> Drop for UnmapGuard<'a> {
                fn drop(&mut self) {
                    unsafe {
                        self.0.Unmap(self.1, 0);
                    }
                }
            }
            let _unmap = UnmapGuard(&self.context, &dst_res);
            if mapped.pData.is_null() {
                return Err("DXGI staging Map returned null pData".to_string());
            }
            let min_pitch = (w as usize)
                .checked_mul(4)
                .ok_or("DXGI row width overflow")?;
            let pitch = mapped.RowPitch as usize;
            if pitch < min_pitch {
                return Err(format!("DXGI RowPitch {} < width*4 {}", pitch, min_pitch));
            }
            let total = pitch
                .checked_mul(h as usize)
                .ok_or("DXGI staging buffer size overflow")?;
            if total > isize::MAX as usize {
                return Err("DXGI staging buffer exceeds isize::MAX".to_string());
            }
            let slice = std::slice::from_raw_parts(mapped.pData as *const u8, total);
            let copy = slice.to_vec();

            Ok(DxgiCaptureOutcome::Frame(CapturedDesktopFrame {
                width: w,
                height: h,
                row_pitch: pitch,
                bgra_bytes: copy,
            }))
        }
    }
}

// ============================================================================
// Unified Dynamic OS Vision Provider -> Plugs ALL visual feeds directly into
// `EyeOrgan` (`EyeStreamSource`) with ZERO per-camera module sprawl!
// ============================================================================

use std::ffi::c_void;
use std::ptr::null_mut;

use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::registry::HardwareFingerprint;
use ultron_organ_eye::{EyeCaptureFrame, EyeSourceDescriptor, EyeStreamSource};

#[cfg(windows)]
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
#[cfg(windows)]
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
#[cfg(windows)]
use windows::core::{GUID, HRESULT, s};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredWebcamInfo {
    pub index: usize,
    pub friendly_name: String,
    pub symbolic_link: String,
    pub is_ir_sensor: bool,
    pub derived_body_id: Option<String>,
}

pub fn derive_camera_body_id(friendly_name: &str, symbolic_link: &str) -> Option<String> {
    if symbolic_link.trim().is_empty() {
        return None;
    }
    let upper = symbolic_link.to_ascii_uppercase();
    let vendor = upper
        .find("VID_")
        .and_then(|i| upper.get(i..i + 8))
        .unwrap_or("usb_vid")
        .to_string();
    let product = upper
        .find("PID_")
        .and_then(|i| upper.get(i..i + 8))
        .unwrap_or(friendly_name.trim())
        .to_string();
    HardwareFingerprint {
        vendor,
        product,
        serial: symbolic_link.trim().to_string(),
        body_type: "camera".to_string(),
        capabilities_root: "camera_rgb".to_string(),
    }
    .derive_body_id()
}

fn is_ir_only_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.contains("ir camera")
        || low.contains("infrared")
        || low.ends_with(" ir")
        || low.contains(" ir ")
}

#[cfg(windows)]
pub struct DxgiEyeStreamSource {
    desc: EyeSourceDescriptor,
    dup: DxgiDuplicator,
}

#[cfg(windows)]
impl EyeStreamSource for DxgiEyeStreamSource {
    fn descriptor(&self) -> &EyeSourceDescriptor {
        &self.desc
    }

    fn poll_frame(&mut self) -> Result<EyeCaptureFrame, String> {
        match self.dup.capture_frame(50)? {
            DxgiCaptureOutcome::Frame(f) => Ok(EyeCaptureFrame::Frame {
                width: f.width,
                height: f.height,
                row_pitch: f.row_pitch,
                format: PixelFormat::Bgra32,
                bytes: f.bgra_bytes,
            }),
            DxgiCaptureOutcome::Timeout => Ok(EyeCaptureFrame::Idle),
            DxgiCaptureOutcome::AccessLost => Ok(EyeCaptureFrame::AccessLost),
        }
    }
}

#[cfg(windows)]
const MF_VERSION: u32 = 0x0002_0070;
#[cfg(windows)]
const MF_SOURCE_READER_FIRST_VIDEO_STREAM: u32 = 0xFFFF_FFFC;
#[cfg(windows)]
const MF_SOURCE_READERF_ERROR: u32 = 0x0000_0001;
#[cfg(windows)]
const MF_SOURCE_READERF_ENDOFSTREAM: u32 = 0x0000_0002;
#[cfg(windows)]
const MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE: GUID =
    GUID::from_u128(0xc60ac5fe_252a_478f_a0ef_bc8fa5f7cad3);
#[cfg(windows)]
const MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID: GUID =
    GUID::from_u128(0x8ac3587a_4ae7_42d8_99e0_0a6013eef90f);
#[cfg(windows)]
const MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME: GUID =
    GUID::from_u128(0x60d0e559_52f8_4fa2_bbce_acdb34a8ec01);
#[cfg(windows)]
const MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK: GUID =
    GUID::from_u128(0x58f0aad8_22bf_4f8a_bb3d_d2c4978c6e2f);
#[cfg(windows)]
const MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING: GUID =
    GUID::from_u128(0xfb394f3d_ccf1_42ee_bbb3_f9b845d5681d);
#[cfg(windows)]
const MF_MT_MAJOR_TYPE: GUID = GUID::from_u128(0x48eba18e_f8c9_4687_bf11_0a74c9f96a8f);
#[cfg(windows)]
const MF_MT_SUBTYPE: GUID = GUID::from_u128(0xf7e34c9a_42e8_4714_b74b_cb29d72c35e5);
#[cfg(windows)]
const MF_MT_FRAME_SIZE: GUID = GUID::from_u128(0x1652c33d_d6b2_4012_b834_72030849a37d);
#[cfg(windows)]
const MF_MT_DEFAULT_STRIDE: GUID = GUID::from_u128(0x644b4e48_1e02_4516_b0eb_c01ca9d49ac6);
#[cfg(windows)]
const MF_MEDIA_TYPE_VIDEO: GUID = GUID::from_u128(0x73646976_0000_0010_8000_00aa00389b71);
#[cfg(windows)]
const MF_VIDEO_FORMAT_RGB32: GUID = GUID::from_u128(0x00000016_0000_0010_8000_00aa00389b71);
#[cfg(windows)]
const IID_IMF_MEDIA_SOURCE: GUID = GUID::from_u128(0x279a808d_aec7_40c8_9c6b_a6b492c78a66);

#[cfg(windows)]
#[repr(C)]
struct ComObj {
    vtbl: *const *const c_void,
}

#[cfg(windows)]
unsafe fn com_release(obj: *mut ComObj) {
    if !obj.is_null() {
        type FnRelease = unsafe extern "system" fn(*mut ComObj) -> u32;
        let f: FnRelease = unsafe { std::mem::transmute(*(*obj).vtbl.add(2)) };
        unsafe {
            let _ = f(obj);
        }
    }
}

#[cfg(windows)]
unsafe fn attr_set_guid(obj: *mut ComObj, key: &GUID, val: &GUID) -> HRESULT {
    type FnSetGuid = unsafe extern "system" fn(*mut ComObj, *const GUID, *const GUID) -> HRESULT;
    let f: FnSetGuid = unsafe { std::mem::transmute(*(*obj).vtbl.add(24)) };
    unsafe { f(obj, key, val) }
}

#[cfg(windows)]
unsafe fn attr_set_u32(obj: *mut ComObj, key: &GUID, val: u32) -> HRESULT {
    type FnSetU32 = unsafe extern "system" fn(*mut ComObj, *const GUID, u32) -> HRESULT;
    let f: FnSetU32 = unsafe { std::mem::transmute(*(*obj).vtbl.add(21)) };
    unsafe { f(obj, key, val) }
}

#[cfg(windows)]
unsafe fn attr_get_u32(obj: *mut ComObj, key: &GUID) -> Option<u32> {
    type FnGetU32 = unsafe extern "system" fn(*mut ComObj, *const GUID, *mut u32) -> HRESULT;
    let f: FnGetU32 = unsafe { std::mem::transmute(*(*obj).vtbl.add(7)) };
    let mut out = 0u32;
    let hr = unsafe { f(obj, key, &mut out) };
    if hr.is_ok() { Some(out) } else { None }
}

#[cfg(windows)]
unsafe fn attr_get_u64(obj: *mut ComObj, key: &GUID) -> Option<u64> {
    type FnGetU64 = unsafe extern "system" fn(*mut ComObj, *const GUID, *mut u64) -> HRESULT;
    let f: FnGetU64 = unsafe { std::mem::transmute(*(*obj).vtbl.add(8)) };
    let mut out = 0u64;
    let hr = unsafe { f(obj, key, &mut out) };
    if hr.is_ok() { Some(out) } else { None }
}

#[cfg(windows)]
unsafe fn attr_get_alloc_string(obj: *mut ComObj, key: &GUID) -> Option<String> {
    type FnGetStr =
        unsafe extern "system" fn(*mut ComObj, *const GUID, *mut *mut u16, *mut u32) -> HRESULT;
    let f: FnGetStr = unsafe { std::mem::transmute(*(*obj).vtbl.add(13)) };
    let mut buf: *mut u16 = null_mut();
    let mut len: u32 = 0;
    let hr = unsafe { f(obj, key, &mut buf, &mut len) };
    if hr.is_err() || buf.is_null() {
        return None;
    }
    let slice = unsafe { std::slice::from_raw_parts(buf, len as usize) };
    let s = String::from_utf16_lossy(slice);
    unsafe {
        CoTaskMemFree(Some(buf as *const c_void));
    }
    Some(s)
}

#[cfg(windows)]
struct MfRuntime {
    mfplat: HMODULE,
    mf: HMODULE,
    mfreadwrite: HMODULE,
    fn_shutdown: unsafe extern "system" fn() -> HRESULT,
    fn_create_attrs: unsafe extern "system" fn(*mut *mut ComObj, u32) -> HRESULT,
    fn_create_mt: unsafe extern "system" fn(*mut *mut ComObj) -> HRESULT,
    fn_enum_devs:
        unsafe extern "system" fn(*mut ComObj, *mut *mut *mut ComObj, *mut u32) -> HRESULT,
    fn_create_reader:
        unsafe extern "system" fn(*mut ComObj, *mut ComObj, *mut *mut ComObj) -> HRESULT,
}

#[cfg(windows)]
impl MfRuntime {
    unsafe fn init() -> Result<Self, String> {
        unsafe {
            let hr_com = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr_com.is_err() && hr_com.0 as u32 != 0x8001_0106 {
                return Err(format!("CoInitializeEx failed: 0x{:08x}", hr_com.0 as u32));
            }
            let mfplat =
                LoadLibraryA(s!("mfplat.dll")).map_err(|e| format!("mfplat.dll: {}", e))?;
            let mf = match LoadLibraryA(s!("mf.dll")) {
                Ok(m) => m,
                Err(e) => {
                    let _ = FreeLibrary(mfplat);
                    return Err(format!("mf.dll: {}", e));
                }
            };
            let mfreadwrite = match LoadLibraryA(s!("mfreadwrite.dll")) {
                Ok(m) => m,
                Err(e) => {
                    let _ = FreeLibrary(mf);
                    let _ = FreeLibrary(mfplat);
                    return Err(format!("mfreadwrite.dll: {}", e));
                }
            };
            let p_start = GetProcAddress(mfplat, s!("MFStartup")).ok_or("no MFStartup")?;
            let p_shut = GetProcAddress(mfplat, s!("MFShutdown")).ok_or("no MFShutdown")?;
            let p_attr =
                GetProcAddress(mfplat, s!("MFCreateAttributes")).ok_or("no MFCreateAttributes")?;
            let p_mt =
                GetProcAddress(mfplat, s!("MFCreateMediaType")).ok_or("no MFCreateMediaType")?;
            let p_enum =
                GetProcAddress(mf, s!("MFEnumDeviceSources")).ok_or("no MFEnumDeviceSources")?;
            let p_rd = GetProcAddress(mfreadwrite, s!("MFCreateSourceReaderFromMediaSource"))
                .ok_or("no MFCreateSourceReaderFromMediaSource")?;

            type FnStart = unsafe extern "system" fn(u32, u32) -> HRESULT;
            let f_start: FnStart = std::mem::transmute(p_start);
            let hr = f_start(MF_VERSION, 0);
            if hr.is_err() {
                let _ = FreeLibrary(mfreadwrite);
                let _ = FreeLibrary(mf);
                let _ = FreeLibrary(mfplat);
                return Err(format!("MFStartup failed: 0x{:08x}", hr.0 as u32));
            }
            Ok(Self {
                mfplat,
                mf,
                mfreadwrite,
                fn_shutdown: std::mem::transmute(p_shut),
                fn_create_attrs: std::mem::transmute(p_attr),
                fn_create_mt: std::mem::transmute(p_mt),
                fn_enum_devs: std::mem::transmute(p_enum),
                fn_create_reader: std::mem::transmute(p_rd),
            })
        }
    }
}

#[cfg(windows)]
impl Drop for MfRuntime {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.fn_shutdown)();
            let _ = FreeLibrary(self.mfreadwrite);
            let _ = FreeLibrary(self.mf);
            let _ = FreeLibrary(self.mfplat);
        }
    }
}

pub fn enumerate_win32_webcams() -> Result<Vec<DiscoveredWebcamInfo>, String> {
    #[cfg(windows)]
    unsafe {
        let rt = MfRuntime::init()?;
        let mut attrs: *mut ComObj = null_mut();
        if (rt.fn_create_attrs)(&mut attrs, 1).is_err() || attrs.is_null() {
            return Err("MFCreateAttributes failed".to_string());
        }
        if attr_set_guid(
            attrs,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )
        .is_err()
        {
            com_release(attrs);
            return Err("SetGUID VIDCAP failed".to_string());
        }
        let mut devs: *mut *mut ComObj = null_mut();
        let mut count = 0u32;
        let hr = (rt.fn_enum_devs)(attrs, &mut devs, &mut count);
        com_release(attrs);
        if hr.is_err() {
            return Err(format!("MFEnumDeviceSources failed: 0x{:08x}", hr.0 as u32));
        }
        let mut out = Vec::new();
        if !devs.is_null() {
            let slice = std::slice::from_raw_parts(devs, count as usize);
            for (idx, &act) in slice.iter().enumerate() {
                if !act.is_null() {
                    let friendly =
                        attr_get_alloc_string(act, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
                            .unwrap_or_else(|| format!("webcam_{}", idx));
                    let sym = attr_get_alloc_string(
                        act,
                        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
                    )
                    .unwrap_or_default();
                    let is_ir = is_ir_only_name(&friendly);
                    let derived_body_id = derive_camera_body_id(&friendly, &sym);
                    out.push(DiscoveredWebcamInfo {
                        index: idx,
                        friendly_name: friendly,
                        symbolic_link: sym,
                        is_ir_sensor: is_ir,
                        derived_body_id,
                    });
                    com_release(act);
                }
            }
            CoTaskMemFree(Some(devs as *const c_void));
        }
        Ok(out)
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

#[cfg(windows)]
pub struct MediaFoundationEyeStreamSource {
    desc: EyeSourceDescriptor,
    width: u32,
    height: u32,
    default_stride: i32,
    warmed_up: bool,
    reader: *mut ComObj,
    media_source: *mut ComObj,
    activate: *mut ComObj,
    _rt: MfRuntime,
}

#[cfg(windows)]
impl MediaFoundationEyeStreamSource {
    unsafe fn shutdown_raw(media_source: *mut ComObj, activate: *mut ComObj) {
        unsafe {
            if !media_source.is_null() {
                type FnShut = unsafe extern "system" fn(*mut ComObj) -> HRESULT;
                let f: FnShut = std::mem::transmute(*(*media_source).vtbl.add(12));
                let _ = f(media_source);
                com_release(media_source);
            }
            if !activate.is_null() {
                type FnShutAct = unsafe extern "system" fn(*mut ComObj) -> HRESULT;
                let f: FnShutAct = std::mem::transmute(*(*activate).vtbl.add(34));
                let _ = f(activate);
                com_release(activate);
            }
        }
    }

    pub fn open_all_rgb(camera_filter: Option<&str>) -> Vec<Box<dyn EyeStreamSource>> {
        unsafe {
            let Ok(rt_probe) = MfRuntime::init() else {
                return Vec::new();
            };
            let mut attrs: *mut ComObj = null_mut();
            if (rt_probe.fn_create_attrs)(&mut attrs, 1).is_err() || attrs.is_null() {
                return Vec::new();
            }
            if attr_set_guid(
                attrs,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
            )
            .is_err()
            {
                com_release(attrs);
                return Vec::new();
            }
            let mut devs: *mut *mut ComObj = null_mut();
            let mut count = 0u32;
            let hr = (rt_probe.fn_enum_devs)(attrs, &mut devs, &mut count);
            com_release(attrs);
            if hr.is_err() || devs.is_null() || count == 0 {
                if !devs.is_null() {
                    CoTaskMemFree(Some(devs as *const c_void));
                }
                return Vec::new();
            }

            let slice = std::slice::from_raw_parts(devs, count as usize);
            let mut indices_to_open = Vec::new();
            for (idx, &act) in slice.iter().enumerate() {
                if !act.is_null() {
                    let friendly =
                        attr_get_alloc_string(act, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
                            .unwrap_or_else(|| format!("webcam_{}", idx));
                    let is_ir = is_ir_only_name(&friendly);
                    let matches = match camera_filter.map(str::trim).filter(|s| !s.is_empty()) {
                        Some(flt) => flt
                            .parse::<usize>()
                            .map(|w| w == idx)
                            .unwrap_or_else(|_| {
                                friendly
                                    .to_ascii_lowercase()
                                    .contains(&flt.to_ascii_lowercase())
                            }),
                        None => !is_ir,
                    };
                    if matches {
                        indices_to_open.push(idx);
                    }
                    com_release(act);
                }
            }
            CoTaskMemFree(Some(devs as *const c_void));
            drop(rt_probe);

            let mut sources: Vec<Box<dyn EyeStreamSource>> = Vec::new();
            for want_idx in indices_to_open {
                if let Ok(src) = Self::open_index(want_idx) {
                    sources.push(Box::new(src));
                }
            }
            sources
        }
    }

    pub fn open_index(target_idx: usize) -> Result<Self, String> {
        unsafe {
            let rt = MfRuntime::init()?;
            let mut attrs: *mut ComObj = null_mut();
            if (rt.fn_create_attrs)(&mut attrs, 1).is_err() || attrs.is_null() {
                return Err("MFCreateAttributes failed".to_string());
            }
            let _ = attr_set_guid(
                attrs,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
            );
            let mut devs: *mut *mut ComObj = null_mut();
            let mut count = 0u32;
            let hr = (rt.fn_enum_devs)(attrs, &mut devs, &mut count);
            com_release(attrs);
            if hr.is_err() || devs.is_null() || target_idx >= count as usize {
                if !devs.is_null() {
                    let s = std::slice::from_raw_parts(devs, count as usize);
                    for &a in s {
                        com_release(a);
                    }
                    CoTaskMemFree(Some(devs as *const c_void));
                }
                return Err(format!("webcam index {} not available", target_idx));
            }

            let slice = std::slice::from_raw_parts(devs, count as usize);
            let mut chosen_act: *mut ComObj = null_mut();
            for (idx, &act) in slice.iter().enumerate() {
                if idx == target_idx {
                    chosen_act = act;
                } else {
                    com_release(act);
                }
            }
            CoTaskMemFree(Some(devs as *const c_void));
            if chosen_act.is_null() {
                return Err("null IMFActivate".to_string());
            }

            let friendly = attr_get_alloc_string(chosen_act, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
                .unwrap_or_else(|| format!("webcam_{}", target_idx));
            let sym = attr_get_alloc_string(
                chosen_act,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
            )
            .unwrap_or_default();
            let hw_body_id = derive_camera_body_id(&friendly, &sym);

            type FnAct =
                unsafe extern "system" fn(*mut ComObj, *const GUID, *mut *mut ComObj) -> HRESULT;
            let fn_act: FnAct = std::mem::transmute(*(*chosen_act).vtbl.add(33));
            let mut media_source: *mut ComObj = null_mut();
            let hr_a = fn_act(chosen_act, &IID_IMF_MEDIA_SOURCE, &mut media_source);
            if hr_a.is_err() || media_source.is_null() {
                com_release(chosen_act);
                return Err(format!(
                    "ActivateObject('{}') failed: 0x{:08x}",
                    friendly, hr_a.0 as u32
                ));
            }

            let mut r_attrs: *mut ComObj = null_mut();
            if (rt.fn_create_attrs)(&mut r_attrs, 1).is_ok() && !r_attrs.is_null() {
                let _ = attr_set_u32(r_attrs, &MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1);
            }
            let mut reader: *mut ComObj = null_mut();
            let hr_r = (rt.fn_create_reader)(media_source, r_attrs, &mut reader);
            com_release(r_attrs);
            if hr_r.is_err() || reader.is_null() {
                Self::shutdown_raw(media_source, chosen_act);
                return Err(format!(
                    "MFCreateSourceReader('{}') failed: 0x{:08x}",
                    friendly, hr_r.0 as u32
                ));
            }

            let mut out_mt: *mut ComObj = null_mut();
            if (rt.fn_create_mt)(&mut out_mt).is_err() || out_mt.is_null() {
                com_release(reader);
                Self::shutdown_raw(media_source, chosen_act);
                return Err("MFCreateMediaType failed".to_string());
            }
            let _ = attr_set_guid(out_mt, &MF_MT_MAJOR_TYPE, &MF_MEDIA_TYPE_VIDEO);
            let _ = attr_set_guid(out_mt, &MF_MT_SUBTYPE, &MF_VIDEO_FORMAT_RGB32);
            type FnSetMt =
                unsafe extern "system" fn(*mut ComObj, u32, *mut u32, *mut ComObj) -> HRESULT;
            let fn_set: FnSetMt = std::mem::transmute(*(*reader).vtbl.add(7));
            let hr_s = fn_set(reader, MF_SOURCE_READER_FIRST_VIDEO_STREAM, null_mut(), out_mt);
            com_release(out_mt);
            if hr_s.is_err() {
                com_release(reader);
                Self::shutdown_raw(media_source, chosen_act);
                return Err(format!(
                    "SetCurrentMediaType(RGB32) failed on '{}': 0x{:08x}",
                    friendly, hr_s.0 as u32
                ));
            }

            type FnGetMt =
                unsafe extern "system" fn(*mut ComObj, u32, *mut *mut ComObj) -> HRESULT;
            let fn_get: FnGetMt = std::mem::transmute(*(*reader).vtbl.add(6));
            let mut cur_mt: *mut ComObj = null_mut();
            if fn_get(reader, MF_SOURCE_READER_FIRST_VIDEO_STREAM, &mut cur_mt).is_err()
                || cur_mt.is_null()
            {
                com_release(reader);
                Self::shutdown_raw(media_source, chosen_act);
                return Err("GetCurrentMediaType failed".to_string());
            }
            let wh = attr_get_u64(cur_mt, &MF_MT_FRAME_SIZE).unwrap_or(0);
            let width = (wh >> 32) as u32;
            let height = (wh & 0xFFFF_FFFF) as u32;
            let default_stride = attr_get_u32(cur_mt, &MF_MT_DEFAULT_STRIDE)
                .map(|u| u as i32)
                .unwrap_or((width as i32).saturating_mul(4));
            com_release(cur_mt);

            if width == 0 || height == 0 || width > 8192 || height > 8192 {
                com_release(reader);
                Self::shutdown_raw(media_source, chosen_act);
                return Err(format!("invalid webcam size {}x{}", width, height));
            }

            let sid = format!("webcam_{}", target_idx);
            let desc = EyeSourceDescriptor {
                source_id: sid.clone(),
                friendly_name: friendly,
                channel_name: "camera_rgb".to_string(),
                capability: CapabilityKey::CameraRgb,
                entity_id: format!("visual_field:{}", sid),
                how_link: "mediafoundation_uvc".to_string(),
                hardware_body_id: hw_body_id,
            };

            Ok(Self {
                desc,
                width,
                height,
                default_stride,
                warmed_up: false,
                reader,
                media_source,
                activate: chosen_act,
                _rt: rt,
            })
        }
    }
}

#[cfg(windows)]
impl EyeStreamSource for MediaFoundationEyeStreamSource {
    fn descriptor(&self) -> &EyeSourceDescriptor {
        &self.desc
    }

    fn poll_frame(&mut self) -> Result<EyeCaptureFrame, String> {
        unsafe {
            type FnReadSample = unsafe extern "system" fn(
                *mut ComObj,
                u32,
                u32,
                *mut u32,
                *mut u32,
                *mut i64,
                *mut *mut ComObj,
            ) -> HRESULT;
            let fn_read: FnReadSample = std::mem::transmute(*(*self.reader).vtbl.add(9));
            let max_tries = if self.warmed_up { 3 } else { 16 };

            for _ in 0..max_tries {
                let mut stream_idx = 0u32;
                let mut flags = 0u32;
                let mut ts = 0i64;
                let mut sample: *mut ComObj = null_mut();
                let hr = fn_read(
                    self.reader,
                    MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                    0,
                    &mut stream_idx,
                    &mut flags,
                    &mut ts,
                    &mut sample,
                );
                if hr.is_err() {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    return Ok(EyeCaptureFrame::AccessLost);
                }
                if (flags & (MF_SOURCE_READERF_ERROR | MF_SOURCE_READERF_ENDOFSTREAM)) != 0 {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    return Ok(EyeCaptureFrame::AccessLost);
                }
                if sample.is_null() {
                    continue;
                }

                type FnContig =
                    unsafe extern "system" fn(*mut ComObj, *mut *mut ComObj) -> HRESULT;
                let fn_contig: FnContig = std::mem::transmute(*(*sample).vtbl.add(41));
                let mut buf: *mut ComObj = null_mut();
                let hr_b = fn_contig(sample, &mut buf);
                com_release(sample);
                if hr_b.is_err() || buf.is_null() {
                    return Err("ConvertToContiguousBuffer failed".to_string());
                }

                type FnLock = unsafe extern "system" fn(
                    *mut ComObj,
                    *mut *mut u8,
                    *mut u32,
                    *mut u32,
                ) -> HRESULT;
                type FnUnlock = unsafe extern "system" fn(*mut ComObj) -> HRESULT;
                let fn_lock: FnLock = std::mem::transmute(*(*buf).vtbl.add(3));
                let fn_unlock: FnUnlock = std::mem::transmute(*(*buf).vtbl.add(4));

                let mut ptr: *mut u8 = null_mut();
                let mut max_len = 0u32;
                let mut cur_len = 0u32;
                if fn_lock(buf, &mut ptr, &mut max_len, &mut cur_len).is_err() || ptr.is_null() {
                    com_release(buf);
                    return Err("IMFMediaBuffer::Lock failed".to_string());
                }

                let w = self.width as usize;
                let h = self.height as usize;
                let row_bytes = w * 4;
                let abs_stride = (self.default_stride.unsigned_abs() as usize).max(row_bytes);
                let needed = abs_stride
                    .saturating_mul(h.saturating_sub(1))
                    .saturating_add(row_bytes);
                if (cur_len as usize) < needed {
                    let _ = fn_unlock(buf);
                    com_release(buf);
                    return Err("webcam frame buffer truncated".to_string());
                }

                let raw = std::slice::from_raw_parts(ptr as *const u8, cur_len as usize);
                let mut out_bgra = Vec::with_capacity(row_bytes * h);
                if self.default_stride >= 0 {
                    for row in 0..h {
                        let start = row * abs_stride;
                        out_bgra.extend_from_slice(&raw[start..start + row_bytes]);
                    }
                } else {
                    for row in (0..h).rev() {
                        let start = row * abs_stride;
                        out_bgra.extend_from_slice(&raw[start..start + row_bytes]);
                    }
                }
                let _ = fn_unlock(buf);
                com_release(buf);
                self.warmed_up = true;
                return Ok(EyeCaptureFrame::Frame {
                    width: self.width,
                    height: self.height,
                    row_pitch: row_bytes,
                    format: PixelFormat::Bgra32,
                    bytes: out_bgra,
                });
            }
            Ok(EyeCaptureFrame::Idle)
        }
    }
}

#[cfg(windows)]
impl Drop for MediaFoundationEyeStreamSource {
    fn drop(&mut self) {
        unsafe {
            com_release(self.reader);
            self.reader = null_mut();
            Self::shutdown_raw(self.media_source, self.activate);
            self.media_source = null_mut();
            self.activate = null_mut();
        }
    }
}

/// Discovers ALL permitted live visual sources on Windows (physical UVC/USB webcams + primary
/// display when permitted by `consent` & `allowed_channels`) so they attach directly to `EyeOrgan`!
pub fn discover_win32_eye_sources(
    consent: &ConsentMatrix,
    allowed_channels: &[String],
    enable_camera: bool,
    enable_screen: bool,
    camera_filter: Option<&str>,
) -> Vec<Box<dyn EyeStreamSource>> {
    #[cfg(windows)]
    {
        let mut out: Vec<Box<dyn EyeStreamSource>> = Vec::new();
        let cam_allowed_by_profile =
            allowed_channels.is_empty() || allowed_channels.iter().any(|c| c == "camera_rgb");
        let scr_allowed_by_profile =
            allowed_channels.is_empty() || allowed_channels.iter().any(|c| c == "screen_capture");

        if enable_camera
            && cam_allowed_by_profile
            && consent.get(CapabilityKey::CameraRgb) == ConsentDecision::Allow
        {
            out.extend(MediaFoundationEyeStreamSource::open_all_rgb(camera_filter));
        }
        if enable_screen
            && scr_allowed_by_profile
            && consent.get(CapabilityKey::ScreenCapture) == ConsentDecision::Allow
        {
            if let Ok(dup) = DxgiDuplicator::open_primary() {
                out.push(Box::new(DxgiEyeStreamSource {
                    desc: EyeSourceDescriptor {
                        source_id: "display_primary".to_string(),
                        friendly_name: "Primary Desktop Display".to_string(),
                        channel_name: "screen_capture".to_string(),
                        capability: CapabilityKey::ScreenCapture,
                        entity_id: "visual_field".to_string(),
                        how_link: "dxgi".to_string(),
                        hardware_body_id: None,
                    },
                    dup,
                }));
            }
        }
        out
    }
    #[cfg(not(windows))]
    {
        let _ = (consent, allowed_channels, enable_camera, enable_screen, camera_filter);
        Vec::new()
    }
}
