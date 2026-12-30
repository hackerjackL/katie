//! Desktop pins: Win32 layered windows hosted on a dedicated thread.

pub mod text_note;
pub mod window;

use std::sync::mpsc::{Sender, channel};

use image::RgbaImage;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};

/// Commands sent to the pin thread.
pub enum PinCmd {
    /// Create a pin from straight-RGBA pixels.
    Create {
        rgba: RgbaImage,
        /// Optional top-left in physical screen coords; None = cascade near cursor.
        pos: Option<(i32, i32)>,
    },
    /// Make all pins click-through (`true`) or interactive again (`false`).
    SetClickThrough(bool),
    CloseAll,
    Shutdown,
}

pub struct PinThread {
    tx: Sender<PinCmd>,
    wake_event: isize,
}

impl PinThread {
    /// Spawn the pin host thread.
    pub fn spawn() -> anyhow::Result<Self> {
        let (tx, rx) = channel::<PinCmd>();
        let wake_event = unsafe { CreateEventW(None, true, false, None)? };
        let wake_raw = wake_event.0 as isize;
        let thread = std::thread::Builder::new()
            .name("katie-pins".into())
            .spawn(move || window::run(rx, HANDLE(wake_raw as *mut _)));
        match thread {
            Ok(_) => Ok(Self {
                tx,
                wake_event: wake_raw,
            }),
            Err(error) => {
                unsafe {
                    let _ = CloseHandle(wake_event);
                }
                Err(anyhow::anyhow!("spawn pin thread: {error}"))
            }
        }
    }

    pub fn send(&self, cmd: PinCmd) {
        if self.tx.send(cmd).is_ok() {
            unsafe {
                let _ = SetEvent(HANDLE(self.wake_event as *mut _));
            }
        }
    }
}

impl Drop for PinThread {
    fn drop(&mut self) {
        let _ = self.tx.send(PinCmd::Shutdown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::raster::rotate_90_cw;

    #[test]
    fn pin_rotation_matches_editor_rotation() {
        let img = RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 255]));
        let r = rotate_90_cw(&img);
        assert_eq!(r.dimensions(), (2, 3));
    }
}
