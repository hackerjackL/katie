//! Win32 layered-window host thread for desktop pins.
//!
//! One thread owns all pin windows and runs a lightweight message loop.
//! All state lives in a thread-local map (window procs run on this thread).

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;

use image::RgbaImage;
use windows::Win32::Foundation::{
    COLORREF, CloseHandle, HANDLE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{INFINITE, ResetEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetWindowLongPtrW, GetWindowRect, MF_SEPARATOR, MF_STRING, MSG,
    MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE, PeekMessageW, QS_ALLINPUT,
    RegisterClassExW, SPI_GETWORKAREA, SW_SHOW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TRACK_POPUP_MENU_FLAGS, TrackPopupMenu, TranslateMessage, ULW_ALPHA,
    WINDOW_LONG_PTR_INDEX, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCHITTEST, WM_RBUTTONUP, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

use super::PinCmd;
use crate::capture::cursor_pos;
use crate::editor::raster::{premultiply, rotate_90_cw};

const CLASS_NAME: PCWSTR = w!("katiePinWindow");
const MENU_ROTATE: usize = 1;
const MENU_PASSTHROUGH: usize = 2;
const MENU_CLOSE: usize = 3;
const MENU_CLOSE_ALL: usize = 4;
const GWL_EXSTYLE: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(-20);
const WM_QUIT: u32 = 0x0012;

thread_local! {
    static PINS: RefCell<HashMap<isize, PinState>> = RefCell::new(HashMap::new());
}

struct PinState {
    base: RgbaImage,
    bitmap: Vec<u8>,
    bitmap_key: Option<(u32, i32, i32)>,
    /// 0 | 90 | 180 | 270
    rotation: u32,
    zoom: f32,
    alpha: u8,
    click_through: bool,
    dragging: Option<(i32, i32)>,
}

impl PinState {
    fn rotated_dims(&self) -> (u32, u32) {
        let (w, h) = self.base.dimensions();
        if self.rotation == 90 || self.rotation == 270 {
            (h, w)
        } else {
            (w, h)
        }
    }

    fn display_size(&self) -> (i32, i32) {
        let (rw, rh) = self.rotated_dims();
        (
            ((rw as f32 * self.zoom).round() as i32).max(1),
            ((rh as f32 * self.zoom).round() as i32).max(1),
        )
    }

    fn rebuild_bitmap(&mut self, size: (i32, i32)) {
        let mut image = self.base.clone();
        for _ in 0..self.rotation / 90 {
            image = rotate_90_cw(&image);
        }
        let (width, height) = image.dimensions();
        let image = if size.0 as u32 == width && size.1 as u32 == height {
            image
        } else {
            image::imageops::resize(
                &image,
                size.0 as u32,
                size.1 as u32,
                image::imageops::FilterType::Triangle,
            )
        };
        let mut bitmap = image.into_raw();
        premultiply(&mut bitmap);
        for pixel in bitmap.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        self.bitmap = bitmap;
        self.bitmap_key = Some((self.rotation, size.0, size.1));
    }

    fn ensure_bitmap(&mut self, size: (i32, i32)) {
        if self.bitmap_key != Some((self.rotation, size.0, size.1)) {
            self.rebuild_bitmap(size);
        }
    }

    /// Compose rotation/zoom/alpha and push to the layered window.
    fn present(&mut self, hwnd: HWND) {
        unsafe {
            let (sw, sh) = self.display_size();
            self.ensure_bitmap((sw, sh));
            let bgra = &self.bitmap;

            let hdc_screen = GetDC(None);
            let hdc_mem = CreateCompatibleDC(Some(hdc_screen));

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: sw,
                    biHeight: -sh, // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: Default::default(),
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let Ok(hbmp) =
                CreateDIBSection(Some(hdc_mem), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                let _ = DeleteDC(hdc_mem);
                ReleaseDC(None, hdc_screen);
                return;
            };

            if !bits.is_null() && bgra.len() == (sw as usize * sh as usize * 4) {
                std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
            }

            let old = SelectObject(hdc_mem, HGDIOBJ(hbmp.0));

            let mut wr = windows::Win32::Foundation::RECT::default();
            let _ = GetWindowRect(hwnd, &mut wr);
            let pos = POINT {
                x: wr.left,
                y: wr.top,
            };
            let size = SIZE { cx: sw, cy: sh };
            let blend = BLENDFUNCTION {
                BlendOp: 0, // AC_SRC_OVER
                BlendFlags: 0,
                SourceConstantAlpha: self.alpha,
                AlphaFormat: 1, // AC_SRC_ALPHA
            };
            let _ = windows::Win32::UI::WindowsAndMessaging::UpdateLayeredWindow(
                hwnd,
                Some(hdc_screen),
                Some(&pos),
                Some(&size),
                Some(hdc_mem),
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );

            SelectObject(hdc_mem, old);
            let _ = DeleteObject(HGDIOBJ(hbmp.0));
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(None, hdc_screen);
        }
    }
}

/// Entry point of the pin thread.
pub fn run(rx: Receiver<PinCmd>, wake_event: HANDLE) {
    unsafe {
        ensure_class();
        'run: loop {
            // 1. Drain window messages (non-blocking).
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'run;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // 2. Reset before draining so a concurrent send cannot be lost.
            let _ = ResetEvent(wake_event);
            let mut quit = false;
            while let Ok(cmd) = rx.try_recv() {
                if handle_cmd(cmd) {
                    quit = true;
                    break;
                }
            }
            if quit {
                break;
            }

            // 3. Sleep until a command or window message arrives.
            let _ = MsgWaitForMultipleObjectsEx(
                Some(&[wake_event]),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
        }

        close_all();
        // Drain any pending destroy messages before exiting.
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = CloseHandle(wake_event);
    }
}

/// Returns true when the thread should exit.
fn handle_cmd(cmd: PinCmd) -> bool {
    match cmd {
        PinCmd::Create { rgba, pos } => {
            create_pin(rgba, pos);
            false
        }
        PinCmd::SetClickThrough(v) => {
            for h in all_hwnds() {
                set_click_through(HWND(h as *mut _), v);
            }
            false
        }
        PinCmd::CloseAll => {
            close_all();
            false
        }
        PinCmd::Shutdown => true,
    }
}

fn all_hwnds() -> Vec<isize> {
    PINS.with(|p| p.borrow().keys().copied().collect())
}

fn close_all() {
    for hwnd in all_hwnds() {
        unsafe {
            let _ = DestroyWindow(HWND(hwnd as *mut _));
        }
    }
}

fn ensure_class() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let hinstance = GetModuleHandleW(None).expect("module handle");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: Default::default(),
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance.into(),
            hIcon: Default::default(),
            hCursor: Default::default(),
            hbrBackground: Default::default(),
            lpszClassName: CLASS_NAME,
            lpszMenuName: PCWSTR::null(),
            hIconSm: Default::default(),
        };
        let _ = RegisterClassExW(&wc);
    }
}

fn create_pin(rgba: RgbaImage, pos: Option<(i32, i32)>) {
    unsafe {
        let (w, h) = rgba.dimensions();
        if w == 0 || h == 0 {
            return;
        }
        let (cx, cy) = cursor_pos();
        let existing = PINS.with(|p| p.borrow().len());
        let (x, y) = pos.unwrap_or_else(|| cascade_pos(cx, cy, existing as i32));

        let mut state = PinState {
            base: rgba,
            bitmap: Vec::new(),
            bitmap_key: None,
            rotation: 0,
            zoom: 1.0,
            alpha: 255,
            click_through: false,
            dragging: None,
        };

        // Fit very large images onto the work area initially.
        let mut rect = windows::Win32::Foundation::RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut core::ffi::c_void),
            Default::default(),
        );
        let (wa_w, wa_h) = (
            (rect.right - rect.left).max(1),
            (rect.bottom - rect.top).max(1),
        );
        let (dw, dh) = state.display_size();
        if dw > wa_w || dh > wa_h {
            let fx = wa_w as f32 / dw as f32;
            let fy = wa_h as f32 / dh as f32;
            state.zoom = fx.min(fy) * 0.9;
        }
        let (sw, sh) = state.display_size();

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED,
            CLASS_NAME,
            w!("咔贴 KaTie pin"),
            WS_POPUP | WS_VISIBLE,
            x,
            y,
            sw,
            sh,
            None,
            None,
            None,
            None,
        )
        .expect("create pin window");

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);

        state.present(hwnd);
        PINS.with(|p| {
            p.borrow_mut().insert(hwnd.0 as isize, state);
        });
    }
}

fn cascade_pos(cx: i32, cy: i32, n: i32) -> (i32, i32) {
    let step = 28;
    let off = (n * step) % 160;
    (cx - 80 + off, cy - 60 + off)
}

fn set_click_through(hwnd: HWND, enable: bool) {
    PINS.with(|p| {
        let mut map = p.borrow_mut();
        let Some(state) = map.get_mut(&(hwnd.0 as isize)) else {
            return;
        };
        if state.click_through == enable {
            return;
        }
        state.click_through = enable;
    });
    unsafe {
        let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if enable {
            ex |= WS_EX_TRANSPARENT.0 as isize;
        } else {
            ex &= !(WS_EX_TRANSPARENT.0 as isize);
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

fn rotate_pin(hwnd: HWND) {
    PINS.with(|p| {
        let mut map = p.borrow_mut();
        if let Some(state) = map.get_mut(&(hwnd.0 as isize)) {
            state.rotation = (state.rotation + 90) % 360;
            state.present(hwnd);
        }
    });
}

// ---------------------------------------------------------------------------
// Window procedure
// ---------------------------------------------------------------------------

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Edition 2024: unsafe fn bodies need an explicit unsafe block.
    unsafe {
        match msg {
            WM_LBUTTONDOWN => {
                let _ = SetCapture(hwnd);
                let (cx, cy) = cursor_pos();
                let mut wr = windows::Win32::Foundation::RECT::default();
                let _ = GetWindowRect(hwnd, &mut wr);
                PINS.with(|p| {
                    if let Some(state) = p.borrow_mut().get_mut(&(hwnd.0 as isize)) {
                        state.dragging = Some((cx - wr.left, cy - wr.top));
                    }
                });
                let _ = SetForegroundWindow(hwnd);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                if wparam.0 & 0x0001 != 0 {
                    // MK_LBUTTON held
                    let drag =
                        PINS.with(|p| p.borrow().get(&(hwnd.0 as isize)).and_then(|s| s.dragging));
                    if let Some((ox, oy)) = drag {
                        let (cx, cy) = cursor_pos();
                        let _ = SetWindowPos(
                            hwnd,
                            None,
                            cx - ox,
                            cy - oy,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                PINS.with(|p| {
                    if let Some(state) = p.borrow_mut().get_mut(&(hwnd.0 as isize)) {
                        state.dragging = None;
                    }
                });
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xffff) as u16 as i16 / 120;
                if delta != 0 {
                    // MK_CONTROL = 0x0008 in the low word of wParam
                    let ctrl = (wparam.0 & 0x0008) != 0;
                    if ctrl {
                        adjust_alpha(hwnd, delta);
                    } else {
                        zoom_at_cursor(hwnd, delta);
                    }
                }
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                show_context_menu(hwnd);
                LRESULT(0)
            }
            WM_MBUTTONUP => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if wparam.0 == 0x1b {
                    // VK_ESCAPE
                    let _ = DestroyWindow(hwnd);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PINS.with(|p| {
                    p.borrow_mut().remove(&(hwnd.0 as isize));
                });
                LRESULT(0)
            }
            WM_NCHITTEST => LRESULT(1), // HTCLIENT
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn zoom_at_cursor(hwnd: HWND, steps: i16) {
    let (cx, cy) = cursor_pos();
    let factor = if steps > 0 { 1.1f32 } else { 1.0 / 1.1 };
    let mut wr = windows::Win32::Foundation::RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut wr);
    }
    let origin = (wr.left as f32, wr.top as f32);
    let size = ((wr.right - wr.left) as f32, (wr.bottom - wr.top) as f32);
    let cursor = (cx as f32, cy as f32);

    PINS.with(|p| {
        let mut map = p.borrow_mut();
        let Some(state) = map.get_mut(&(hwnd.0 as isize)) else {
            return;
        };
        let new_zoom = (state.zoom * factor).clamp(0.05, 16.0);
        let real_factor = new_zoom / state.zoom;
        state.zoom = new_zoom;
        let (new_origin, new_size) = zoom_anchor(origin, size, cursor, real_factor);
        state.present(hwnd);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                new_origin.0.round() as i32,
                new_origin.1.round() as i32,
                new_size.0.round() as i32,
                new_size.1.round() as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    });
}

/// Pure math: keep the point under `cursor` fixed while scaling by `factor`.
fn zoom_anchor(
    origin: (f32, f32),
    size: (f32, f32),
    cursor: (f32, f32),
    factor: f32,
) -> ((f32, f32), (f32, f32)) {
    let new_size = (size.0 * factor, size.1 * factor);
    let new_origin = (
        cursor.0 - (cursor.0 - origin.0) * factor,
        cursor.1 - (cursor.1 - origin.1) * factor,
    );
    (new_origin, new_size)
}

fn adjust_alpha(hwnd: HWND, steps: i16) {
    PINS.with(|p| {
        let mut map = p.borrow_mut();
        let Some(state) = map.get_mut(&(hwnd.0 as isize)) else {
            return;
        };
        let next = (state.alpha as i32 + steps as i32 * 15).clamp(30, 255) as u8;
        if next != state.alpha {
            state.alpha = next;
            state.present(hwnd);
        }
    });
}

fn show_context_menu(hwnd: HWND) {
    unsafe {
        let (mx, my) = cursor_pos();
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, MENU_ROTATE, w!("旋转 90°"));
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            MENU_PASSTHROUGH,
            w!("鼠标穿透（穿透后请用托盘菜单恢复）"),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, MENU_CLOSE, w!("关闭 (Esc)"));
        let _ = AppendMenuW(menu, MF_STRING, MENU_CLOSE_ALL, w!("关闭所有贴图"));

        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TRACK_POPUP_MENU_FLAGS(0x0100 | 0x0002), // TPM_RETURNCMD | TPM_RIGHTBUTTON
            mx,
            my,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match cmd.0 as usize {
            MENU_ROTATE => rotate_pin(hwnd),
            MENU_PASSTHROUGH => set_click_through(hwnd, true),
            MENU_CLOSE => {
                let _ = DestroyWindow(hwnd);
            }
            MENU_CLOSE_ALL => close_all(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::zoom_anchor;
    use image::RgbaImage;

    #[test]
    fn bitmap_cache_reuses_pixels_until_transform_changes() {
        let mut state = super::PinState {
            base: RgbaImage::from_pixel(4, 2, image::Rgba([10, 20, 30, 255])),
            bitmap: Vec::new(),
            bitmap_key: None,
            rotation: 0,
            zoom: 1.0,
            alpha: 255,
            click_through: false,
            dragging: None,
        };
        state.ensure_bitmap((4, 2));
        let first = state.bitmap.as_ptr();
        state.ensure_bitmap((4, 2));
        assert_eq!(state.bitmap.as_ptr(), first);
        state.rotation = 90;
        state.ensure_bitmap((2, 4));
        assert_eq!(state.bitmap.len(), 2 * 4 * 4);
        assert_eq!(state.bitmap_key, Some((90, 2, 4)));
    }

    #[test]
    fn zoom_keeps_cursor_point_fixed() {
        let origin = (100.0, 100.0);
        let size = (200.0, 100.0);
        let cursor = (150.0, 120.0);
        let factor = 2.0;
        let (no, ns) = zoom_anchor(origin, size, cursor, factor);
        let u = (
            (cursor.0 - origin.0) / size.0,
            (cursor.1 - origin.1) / size.1,
        );
        let after = (no.0 + u.0 * ns.0, no.1 + u.1 * ns.1);
        assert!((after.0 - cursor.0).abs() < 1e-3);
        assert!((after.1 - cursor.1).abs() < 1e-3);
    }

    #[test]
    fn zoom_out_shrinks_toward_cursor() {
        let (no, ns) = zoom_anchor((0.0, 0.0), (100.0, 100.0), (100.0, 0.0), 0.5);
        assert_eq!(ns, (50.0, 50.0));
        assert!((no.0 + ns.0 - 100.0).abs() < 1e-3);
        assert!((no.1 - 0.0).abs() < 1e-3);
    }
}
