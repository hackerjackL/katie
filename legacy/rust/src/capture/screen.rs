//! Multi-monitor enumeration and low-overhead GDI screen capture.
//!
//! Coordinates are physical pixels in virtual-screen space; origins may be
//! negative when a monitor is placed to the left or above the primary display.

use std::cell::RefCell;

use anyhow::{Context, Result, bail};
use image::RgbaImage;
use windows::Win32::Foundation::{LPARAM, POINT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, EnumDisplayMonitors, GdiFlush, GetDC, GetMonitorInfoW,
    HGDIOBJ, MONITORINFO, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

impl MonitorInfo {
    pub fn right(&self) -> i32 {
        self.x + self.width as i32
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }

    #[allow(dead_code)]
    pub fn to_logical(&self, px: i32, py: i32) -> (f32, f32) {
        let scale = if self.scale.is_finite() && self.scale > 0.0 {
            self.scale
        } else {
            1.0
        };
        ((px - self.x) as f32 / scale, (py - self.y) as f32 / scale)
    }

    #[allow(dead_code)]
    pub fn logical_size(&self) -> (f32, f32) {
        let scale = if self.scale.is_finite() && self.scale > 0.0 {
            self.scale
        } else {
            1.0
        };
        (self.width as f32 / scale, self.height as f32 / scale)
    }
}

/// Pick the monitor containing `(px, py)` using half-open bounds.
pub fn monitor_at(monitors: &[MonitorInfo], px: i32, py: i32) -> Option<usize> {
    monitors.iter().position(|monitor| monitor.contains(px, py))
}

/// Current cursor position in physical screen coordinates.
pub fn cursor_pos() -> (i32, i32) {
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    (point.x, point.y)
}

/// Enumerate monitors through Win32. This is allocation-light and avoids the
/// capture backends and device re-enumeration used by generic capture crates.
pub fn all_monitors() -> Vec<MonitorInfo> {
    let monitors: RefCell<Vec<MonitorInfo>> = RefCell::new(Vec::new());
    let data = LPARAM(&monitors as *const _ as isize);
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(enum_monitor), data);
    }
    let mut monitors = monitors.into_inner();
    monitors.sort_by_key(|monitor| (monitor.x, monitor.y));
    monitors
}

unsafe extern "system" fn enum_monitor(
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
    _hdc: windows::Win32::Graphics::Gdi::HDC,
    _rect: *mut windows::Win32::Foundation::RECT,
    data: LPARAM,
) -> windows::core::BOOL {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return windows::core::BOOL(1);
        }
        let rect = info.rcMonitor;
        let (Ok(width), Ok(height)) = (
            u32::try_from(rect.right - rect.left),
            u32::try_from(rect.bottom - rect.top),
        ) else {
            return windows::core::BOOL(1);
        };
        if width == 0 || height == 0 {
            return windows::core::BOOL(1);
        }
        let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        let scale = dpi_x.max(1) as f32 / 96.0;
        let monitors = &*(data.0 as *const RefCell<Vec<MonitorInfo>>);
        monitors.borrow_mut().push(MonitorInfo {
            x: rect.left,
            y: rect.top,
            width,
            height,
            scale,
        });
    }
    windows::core::BOOL(1)
}

/// Capture one monitor as straight RGBA using a single GDI `BitBlt`.
pub fn capture_monitor(monitor: &MonitorInfo) -> Result<RgbaImage> {
    let width = i32::try_from(monitor.width).context("显示器宽度无效")?;
    let height = i32::try_from(monitor.height).context("显示器高度无效")?;
    if width <= 0 || height <= 0 {
        bail!("显示器尺寸无效");
    }
    let expected = (monitor.width as u64)
        .checked_mul(monitor.height as u64)
        .and_then(|pixels| pixels.checked_mul(4))
        .context("截图尺寸溢出")?;

    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            bail!("获取屏幕 DC 失败");
        }
        let memory_dc = CreateCompatibleDC(Some(screen_dc));
        if memory_dc.0.is_null() {
            let _ = ReleaseDC(None, screen_dc);
            bail!("创建截图 DC 失败");
        }

        let bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            bmiColors: Default::default(),
        };
        let mut bits = std::ptr::null_mut();
        let bitmap = match CreateDIBSection(
            Some(memory_dc),
            &bitmap_info,
            DIB_RGB_COLORS,
            &mut bits,
            None,
            0,
        ) {
            Ok(bitmap) => bitmap,
            Err(error) => {
                let _ = DeleteDC(memory_dc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(error).context("创建截图位图失败");
            }
        };
        let old_bitmap = SelectObject(memory_dc, HGDIOBJ(bitmap.0));
        let capture_result = BitBlt(
            memory_dc,
            0,
            0,
            width,
            height,
            Some(screen_dc),
            monitor.x,
            monitor.y,
            windows::Win32::Graphics::Gdi::ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0),
        );
        if capture_result.is_ok() {
            let _ = GdiFlush();
        }
        let mut rgba = if capture_result.is_ok() && !bits.is_null() {
            let mut bytes = vec![0u8; expected as usize];
            std::ptr::copy_nonoverlapping(bits as *const u8, bytes.as_mut_ptr(), bytes.len());
            bytes
        } else {
            Vec::new()
        };

        SelectObject(memory_dc, old_bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(memory_dc);
        let _ = ReleaseDC(None, screen_dc);

        capture_result.context("GDI 截图失败")?;
        if rgba.len() != expected as usize {
            bail!("截图数据不完整");
        }
        bgra_to_rgba(&mut rgba);
        RgbaImage::from_raw(monitor.width, monitor.height, rgba).context("构建截图图像失败")
    }
}

/// Convert a top-down 32-bit DIB (B,G,R,unused) to straight RGBA in place.
fn bgra_to_rgba(bytes: &mut [u8]) {
    for pixel in bytes.chunks_exact_mut(4) {
        pixel.swap(0, 2);
        pixel[3] = 255;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitors() -> Vec<MonitorInfo> {
        vec![
            MonitorInfo {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                scale: 1.0,
            },
            MonitorInfo {
                x: 1920,
                y: 0,
                width: 2560,
                height: 1440,
                scale: 1.5,
            },
            MonitorInfo {
                x: -1280,
                y: 200,
                width: 1280,
                height: 1024,
                scale: 1.0,
            },
        ]
    }

    #[test]
    fn monitor_at_picks_containing_screen() {
        let monitors = monitors();
        assert_eq!(monitor_at(&monitors, 100, 100), Some(0));
        assert_eq!(monitor_at(&monitors, 2000, 10), Some(1));
        assert_eq!(monitor_at(&monitors, -10, 300), Some(2));
        assert_eq!(monitor_at(&monitors, 5000, 5000), None);
    }

    #[test]
    fn monitor_bounds_are_half_open() {
        let monitors = monitors();
        assert_eq!(monitor_at(&monitors, 1920, 0), Some(1));
        assert_eq!(monitor_at(&monitors, 1919, 0), Some(0));
        assert!(monitors[0].contains(0, 0));
        assert!(!monitors[0].contains(1920, 1080));
    }

    #[test]
    fn logical_coordinates_use_monitor_dpi() {
        let (x, y) = monitors()[1].to_logical(2220, 150);
        assert!((x - 200.0).abs() < 0.001);
        assert!((y - 100.0).abs() < 0.001);
    }

    #[test]
    fn dib_pixels_become_opaque_rgba() {
        let mut bytes = [0, 0, 255, 0, 0, 255, 0, 0];
        bgra_to_rgba(&mut bytes);
        assert_eq!(bytes, [255, 0, 0, 255, 0, 255, 0, 255]);
    }
}
