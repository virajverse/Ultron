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
