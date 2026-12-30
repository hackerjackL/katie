//! Bridge native tray/hotkey events into egui's on-demand event loop.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::Duration;

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use tray_icon::TrayIconEvent;
use tray_icon::menu::MenuEvent;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_INVALIDATE, RedrawWindow};

pub enum AppEvent {
    Hotkey { id: u32, pressed: bool },
    Tray(TrayIconEvent),
    Menu(MenuEvent),
}

pub struct UiWake {
    shutdown: Arc<AtomicBool>,
}

impl Drop for UiWake {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
    }
}

/// One sleeping bridge thread blocks on hotkey events and checks tray channels at
/// a low rate. It only invalidates the egui window when something happened.
pub fn spawn(hwnd: isize) -> (Receiver<AppEvent>, UiWake) {
    let (tx, rx) = std::sync::mpsc::sync_channel(64);
    let shutdown = Arc::new(AtomicBool::new(false));
    let thread_shutdown = Arc::clone(&shutdown);
    std::thread::Builder::new()
        .name("katie-events".into())
        .spawn(move || {
            let hotkeys = GlobalHotKeyEvent::receiver();
            while !thread_shutdown.load(Ordering::Acquire) {
                let mut received = false;
                match hotkeys.recv_timeout(Duration::from_millis(50)) {
                    Ok(event) => {
                        received |= tx
                            .try_send(AppEvent::Hotkey {
                                id: event.id,
                                pressed: event.state == HotKeyState::Pressed,
                            })
                            .is_ok();
                    }
                    Err(_) => {
                        if thread_shutdown.load(Ordering::Acquire) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                    received |= tx.try_send(AppEvent::Tray(event)).is_ok();
                }
                while let Ok(event) = MenuEvent::receiver().try_recv() {
                    received |= tx.try_send(AppEvent::Menu(event)).is_ok();
                }
                if received {
                    wake(hwnd);
                }
            }
        })
        .expect("spawn event bridge");
    (rx, UiWake { shutdown })
}

pub fn wake(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let _ = RedrawWindow(
            Some(HWND(hwnd as *mut _)),
            None,
            None,
            RDW_INVALIDATE | RDW_ALLCHILDREN,
        );
    }
}
