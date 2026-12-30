#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod clipboard;
mod config;
mod editor;
mod events;
mod font;
mod hotkey;
mod pin;
mod tray;

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::core::w;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let sandbox = args.iter().any(|arg| arg == "--sandbox");
    let self_test = args.iter().any(|arg| arg == "--self-test");

    // Per-monitor v2 DPI: physical-pixel coordinates everywhere.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    if self_test {
        match run_self_test() {
            Ok(report) => {
                println!("{report}");
                return Ok(());
            }
            Err(error) => {
                eprintln!("KaTie self-test failed: {error}");
                std::process::exit(1);
            }
        }
    }

    // Single instance: second launch exits immediately.
    let _mutex = unsafe { CreateMutexW(None, false, w!("Local\\katie-single-instance")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("咔贴 KaTie")
            .with_decorations(false)
            .with_resizable(false)
            .with_inner_size([540.0, 390.0]),
        ..Default::default()
    };

    eframe::run_native(
        "katie",
        options,
        Box::new(move |cc: &eframe::CreationContext<'_>| {
            Ok(Box::new(app::KatieApp::new(cc, sandbox)))
        }),
    )
}

/// Non-interactive smoke test: no global hotkeys, tray, clipboard or windows.
fn run_self_test() -> anyhow::Result<String> {
    eprintln!("KaTie self-test: enumerating monitors");
    let monitors = capture::screen::all_monitors();
    if monitors.is_empty() {
        anyhow::bail!("no monitors found");
    }
    let (cursor_x, cursor_y) = capture::cursor_pos();
    let monitor_index = capture::monitor_at(&monitors, cursor_x, cursor_y).unwrap_or(0);
    let monitor = &monitors[monitor_index];
    eprintln!(
        "KaTie self-test: capturing {}x{} monitor",
        monitor.width, monitor.height
    );
    let image = capture::capture_monitor(monitor)?;
    if image.dimensions() != (monitor.width, monitor.height) {
        anyhow::bail!(
            "capture size mismatch: got {:?}, expected {:?}",
            image.dimensions(),
            (monitor.width, monitor.height)
        );
    }
    if !image.pixels().any(|pixel| pixel[3] == 255) {
        anyhow::bail!("captured image contains no opaque pixels");
    }
    let report = format!(
        "KaTie self-test: OK\nmonitors={}\ncapture={}x{} at ({},{})\ndpi={:.2}\nconfig={}\n",
        monitors.len(),
        image.width(),
        image.height(),
        monitor.x,
        monitor.y,
        monitor.scale,
        config::Config::config_path().display()
    );
    if let Some(parent) = std::env::current_exe()?.parent() {
        eprintln!("KaTie self-test: writing report");
        std::fs::write(parent.join("katie-self-test.txt"), &report)?;
        image.save(parent.join("katie-self-test.png"))?;
    }
    Ok(report)
}
