//! eframe application: status / capture overlay / editor / settings views.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use eframe::egui;
use image::RgbaImage;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetForegroundWindow, SetWindowPos,
};

use crate::capture::{self, MonitorInfo};
use crate::clipboard::{self, ClipboardContent};
use crate::config::Config;
use crate::editor::{EditorResult, EditorState, Point};
use crate::events::{self, AppEvent, UiWake};
use crate::hotkey::{HotkeyAction, HotkeyManager, compose};
use crate::pin::{PinCmd, PinThread};
use crate::tray::{self, Tray};

type CaptureMsg = anyhow::Result<(RgbaImage, MonitorInfo)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecordingTarget {
    Capture,
    Pin,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureDestination {
    Edit,
    Pin,
    Copy,
}

const BG: egui::Color32 = egui::Color32::from_rgb(10, 15, 27);
const PANEL: egui::Color32 = egui::Color32::from_rgb(18, 26, 43);
const CARD: egui::Color32 = egui::Color32::from_rgb(24, 35, 56);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(91, 140, 255);
const GREEN: egui::Color32 = egui::Color32::from_rgb(56, 211, 159);
const TEXT: egui::Color32 = egui::Color32::from_rgb(232, 238, 249);
const MUTED: egui::Color32 = egui::Color32::from_rgb(147, 164, 191);

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = PANEL;
    visuals.faint_bg_color = CARD;
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.hyperlink_color = ACCENT;
    visuals.selection.bg_fill = ACCENT;
    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.window_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(42, 57, 82));
    for widgets in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widgets.corner_radius = egui::CornerRadius::same(8);
    }
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(36, 50, 76);
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(38, 55, 86);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(48, 68, 104);
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.noninteractive.fg_stroke.color = MUTED;
    ctx.set_visuals(visuals);
}

fn hotkey_key_name(key: egui::Key) -> Option<String> {
    let name = match key {
        egui::Key::Num0 => "0",
        egui::Key::Num1 => "1",
        egui::Key::Num2 => "2",
        egui::Key::Num3 => "3",
        egui::Key::Num4 => "4",
        egui::Key::Num5 => "5",
        egui::Key::Num6 => "6",
        egui::Key::Num7 => "7",
        egui::Key::Num8 => "8",
        egui::Key::Num9 => "9",
        egui::Key::Colon => ":",
        egui::Key::Comma => ",",
        egui::Key::Backslash => "\\",
        egui::Key::Slash => "/",
        egui::Key::Pipe => "|",
        egui::Key::Questionmark => "?",
        egui::Key::Exclamationmark => "!",
        egui::Key::OpenBracket => "[",
        egui::Key::CloseBracket => "]",
        egui::Key::OpenCurlyBracket => "{",
        egui::Key::CloseCurlyBracket => "}",
        egui::Key::Backtick => "`",
        egui::Key::Minus => "-",
        egui::Key::Period => ".",
        egui::Key::Plus => "+",
        egui::Key::Equals => "=",
        egui::Key::Semicolon => ";",
        egui::Key::Quote => "'",
        egui::Key::Copy | egui::Key::Cut | egui::Key::Paste => return None,
        _ => return Some(format!("{key:?}")),
    };
    Some(name.to_string())
}

fn hotkey_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    recording: &mut Option<RecordingTarget>,
    target: RecordingTarget,
    error: &mut String,
) {
    let active = *recording == Some(target);
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(value).desired_width(220.0));
        let text = if active {
            "录制中…"
        } else {
            "点击录制"
        };
        let button = egui::Button::new(text)
            .fill(if active { ACCENT } else { CARD })
            .min_size(egui::vec2(92.0, 30.0));
        if ui.add(button).clicked() {
            *recording = Some(target);
            error.clear();
        }
    });
    if !active {
        return;
    }

    let mut recorded = None;
    let mut cancel = false;
    ui.input(|input| {
        for event in &input.events {
            let egui::Event::Key {
                key, pressed: true, ..
            } = event
            else {
                continue;
            };
            if *key == egui::Key::Escape {
                cancel = true;
            } else if let Some(key_name) = hotkey_key_name(*key) {
                let modifiers = input.modifiers;
                recorded = Some(compose(
                    &key_name,
                    modifiers.ctrl || modifiers.command,
                    modifiers.alt,
                    modifiers.shift,
                ));
            }
        }
    });
    if cancel {
        *recording = None;
    } else if let Some(text) = recorded {
        match crate::hotkey::parse(&text) {
            Ok(hotkey) => {
                *value = hotkey.to_string();
                *recording = None;
                error.clear();
            }
            Err(_) => *error = "这个按键组合无法作为全局快捷键".into(),
        }
    }
    ui.label(
        egui::RichText::new("请按下新的组合键 · Esc 取消录制")
            .small()
            .color(ACCENT),
    );
}

enum View {
    Status,
    /// Capture thread is running.
    WaitingCapture,
    Capture(CaptureState),
    Editor(EditorState),
    Settings,
}

struct CaptureState {
    image: RgbaImage,
    texture: Option<egui::TextureHandle>,
    /// Selection in image pixel coords.
    sel: Option<[f32; 4]>, // x, y, w, h
    drag_from: Option<Point>,
}

pub struct KatieApp {
    view: View,
    config: Config,
    hotkeys: HotkeyManager,
    sandbox: bool,
    _tray: Tray,
    pins: PinThread,
    capture_tx: Sender<MonitorInfo>,
    capture_rx: Receiver<CaptureMsg>,
    event_rx: Receiver<AppEvent>,
    _ui_wake: UiWake,
    hwnd: isize,
    /// Window rect before entering capture mode: (x, y, w, h).
    saved_window: Option<(i32, i32, i32, i32)>,
    status: String,
    settings_capture: String,
    settings_pin: String,
    settings_auto_copy: bool,
    settings_error: String,
    recording: Option<RecordingTarget>,
    quitting: bool,
    /// Cached pixels-per-point of the root viewport (for window dragging).
    last_ppp: f32,
}

impl KatieApp {
    pub fn new(cc: &eframe::CreationContext<'_>, sandbox: bool) -> Self {
        let hwnd = cc
            .window_handle()
            .ok()
            .and_then(|h| match h.as_raw() {
                RawWindowHandle::Win32(w) => Some(w.hwnd.get()),
                _ => None,
            })
            .unwrap_or(0);

        apply_theme(&cc.egui_ctx);
        let config = Config::load();
        let initial_status = format!(
            "就绪 — {} 截图，{} 贴图",
            config.capture_hotkey, config.pin_hotkey
        );
        let hotkeys = if sandbox {
            HotkeyManager::disabled().expect("sandbox hotkey manager")
        } else {
            HotkeyManager::new(&config.capture_hotkey, &config.pin_hotkey).unwrap_or_else(|e| {
                eprintln!("hotkey init failed: {e}; falling back to defaults");
                HotkeyManager::new("F1", "F3").expect("default hotkeys")
            })
        };
        let tray = Tray::new().expect("tray icon");
        let _ = tray.set_tooltip(&config.capture_hotkey, &config.pin_hotkey);
        let pins = PinThread::spawn().expect("pin thread");
        let (event_rx, ui_wake) = events::spawn(hwnd);
        let (capture_tx, capture_worker_rx) = channel();
        let (capture_result_tx, capture_rx) = channel();
        let capture_hwnd = hwnd;
        std::thread::Builder::new()
            .name("katie-capture".into())
            .spawn(move || {
                while let Ok(monitor) = capture_worker_rx.recv() {
                    let result = capture::capture_monitor(&monitor);
                    let result = result.map(|image| (image, monitor));
                    if capture_result_tx.send(result).is_err() {
                        break;
                    }
                    events::wake(capture_hwnd);
                }
            })
            .expect("spawn capture worker");

        Self {
            view: View::Status,
            settings_capture: config.capture_hotkey.clone(),
            settings_pin: config.pin_hotkey.clone(),
            settings_auto_copy: config.auto_copy_capture,
            config,
            hotkeys,
            sandbox,
            _tray: tray,
            pins,
            capture_tx,
            capture_rx,
            event_rx,
            _ui_wake: ui_wake,
            hwnd,
            saved_window: None,
            status: initial_status,
            settings_error: String::new(),
            recording: None,
            quitting: false,
            last_ppp: 1.0,
        }
    }

    fn hwnd(&self) -> HWND {
        HWND(self.hwnd as *mut _)
    }

    // ------------------------------------------------------------------
    // Actions
    // ------------------------------------------------------------------

    fn action(&mut self, action: HotkeyAction, ctx: &egui::Context) {
        match action {
            HotkeyAction::Capture => self.start_capture(ctx),
            HotkeyAction::Pin if matches!(self.view, View::Capture(_)) => {
                self.confirm_capture(ctx, CaptureDestination::Pin);
            }
            HotkeyAction::Pin => self.pin_clipboard(),
        }
    }

    fn start_capture(&mut self, ctx: &egui::Context) {
        if matches!(self.view, View::WaitingCapture | View::Capture(_)) {
            return;
        }
        let (cx, cy) = capture::cursor_pos();
        let monitors = capture::screen::all_monitors();
        let Some(idx) = capture::monitor_at(&monitors, cx, cy) else {
            self.status = "未找到显示器".into();
            return;
        };
        let monitor = monitors[idx].clone();

        self.view = View::WaitingCapture;
        self.status = "截屏中…".into();
        if self.capture_tx.send(monitor).is_err() {
            self.view = View::Status;
            self.status = "截图线程不可用".into();
        }
        ctx.request_repaint();
    }

    fn on_capture_ready(&mut self, img: RgbaImage, monitor: MonitorInfo) {
        // Save current window placement, then cover the target monitor.
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(self.hwnd(), &mut rect) }.is_ok() {
            self.saved_window = Some((
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            ));
        }

        // SetWindowPos uses physical pixels — window sits exactly over the monitor.
        let _ = unsafe {
            SetWindowPos(
                self.hwnd(),
                Some(HWND_TOPMOST),
                monitor.x,
                monitor.y,
                monitor.width as i32,
                monitor.height as i32,
                SWP_NOACTIVATE,
            )
        };
        let _ = unsafe { SetForegroundWindow(self.hwnd()) };

        self.status = "框选区域 — Enter 标注 / F3 贴图 / Ctrl+Enter 复制 / Esc 取消".into();
        self.view = View::Capture(CaptureState {
            image: img,

            texture: None,
            sel: None,
            drag_from: None,
        });
    }

    fn restore_window(&self) {
        // HWND_NOTOPMOST clears WS_EX_TOPMOST while restoring placement.
        if let Some((x, y, w, h)) = self.saved_window {
            let _ = unsafe {
                SetWindowPos(
                    self.hwnd(),
                    Some(HWND_NOTOPMOST),
                    x,
                    y,
                    w,
                    h,
                    SWP_NOACTIVATE,
                )
            };
        } else {
            let _ = unsafe {
                SetWindowPos(
                    self.hwnd(),
                    Some(HWND_NOTOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            };
        }
    }

    fn confirm_capture(&mut self, ctx: &egui::Context, destination: CaptureDestination) {
        let View::Capture(state) = &self.view else {
            return;
        };
        let (iw, ih) = (state.image.width(), state.image.height());
        let (rx, ry, rw, rh) = match state.sel {
            Some(s) if s[2] >= 2.0 && s[3] >= 2.0 => (
                s[0].round().clamp(0.0, iw as f32 - 1.0) as u32,
                s[1].round().clamp(0.0, ih as f32 - 1.0) as u32,
                s[2].round().clamp(1.0, iw as f32) as u32,
                s[3].round().clamp(1.0, ih as f32) as u32,
            ),
            // No selection → whole screen
            _ => (0, 0, iw, ih),
        };
        let rw = rw.min(iw - rx);
        let rh = rh.min(ih - ry);
        if rw == 0 || rh == 0 {
            return;
        }
        let cropped = image::imageops::crop_imm(&state.image, rx, ry, rw, rh).to_image();

        if destination != CaptureDestination::Edit {
            let copied = if self.config.auto_copy_capture || destination == CaptureDestination::Copy
            {
                clipboard::copy_image(&cropped)
            } else {
                Ok(())
            };
            if destination == CaptureDestination::Pin {
                self.pins.send(PinCmd::Create {
                    rgba: cropped,
                    pos: None,
                });
                self.status = match copied {
                    Ok(()) => format!("已贴图 {rw}×{rh}，原图已复制"),
                    Err(error) => format!("已贴图 {rw}×{rh}，但复制失败: {error}"),
                };
            } else {
                self.status = match copied {
                    Ok(()) => format!("已复制截图 {rw}×{rh}"),
                    Err(error) => format!("复制失败: {error}"),
                };
            }
            self.restore_window();
            self.view = View::Status;
            ctx.request_repaint();
            return;
        }

        // Resize window for the editor, centered over the saved location.
        let ew = (rw + 48).clamp(720, 1680);
        let eh = (rh + 140).clamp(520, 1050);
        let (px, py) = match self.saved_window {
            Some((sx, sy, sw, sh)) => (sx + sw / 2 - ew as i32 / 2, sy + sh / 2 - eh as i32 / 2),
            None => (100, 100),
        };
        let _ = unsafe {
            SetWindowPos(
                self.hwnd(),
                Some(HWND_NOTOPMOST),
                px,
                py,
                ew as i32,
                eh as i32,
                SWP_NOACTIVATE,
            )
        };

        self.status = if self.config.auto_copy_capture {
            match clipboard::copy_image(&cropped) {
                Ok(()) => "原图已复制，可继续标注".into(),
                Err(error) => format!("原图复制失败: {error}"),
            }
        } else {
            String::new()
        };
        self.view = View::Editor(EditorState::new(cropped));
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    fn cancel_capture(&mut self) {
        self.restore_window();
        self.status = "已取消截图".into();
        self.view = View::Status;
    }

    fn finish_editor(&mut self, result: EditorResult) {
        match result {
            EditorResult::Copied => {
                let copied = match &self.view {
                    View::Editor(ed) => ed.copy_to_clipboard(),
                    _ => Ok(()),
                };
                self.status = match copied {
                    Ok(()) => "已复制到剪贴板 ✓".into(),
                    Err(e) => format!("复制失败: {e}"),
                };
            }
            EditorResult::Cancelled => {
                self.status = if self.config.auto_copy_capture {
                    "已取消标注，原图仍在剪贴板".into()
                } else {
                    "已取消".into()
                };
            }
        }
        self.restore_window();
        self.view = View::Status;
    }

    fn open_settings(&mut self) {
        self.settings_capture = self.config.capture_hotkey.clone();
        self.settings_pin = self.config.pin_hotkey.clone();
        self.settings_auto_copy = self.config.auto_copy_capture;
        self.settings_error.clear();
        self.recording = None;
        self.view = View::Settings;
    }

    fn pin_clipboard(&mut self) {
        match clipboard::read() {
            Ok(Some(ClipboardContent::Image(rgba))) => {
                let (w, h) = rgba.dimensions();
                self.pins.send(PinCmd::Create { rgba, pos: None });
                self.status = format!("已贴图 {w}×{h}");
            }
            Ok(Some(ClipboardContent::Text(text))) => {
                let note = crate::pin::text_note::render(&text);
                self.pins.send(PinCmd::Create {
                    rgba: note,
                    pos: None,
                });
                self.status = "已贴文本便签".into();
            }
            Ok(None) => self.status = "剪贴板中没有图片或文本".into(),
            Err(error) => self.status = format!("剪贴板不可用: {error}"),
        }
    }

    fn apply_settings(&mut self) {
        let old_capture = self.config.capture_hotkey.clone();
        let old_pin = self.config.pin_hotkey.clone();
        let old_auto_copy = self.config.auto_copy_capture;
        let capture_text = self.settings_capture.trim();
        let pin_text = self.settings_pin.trim();
        let (capture_text, pin_text) = match (
            crate::hotkey::parse(capture_text),
            crate::hotkey::parse(pin_text),
        ) {
            (Ok(capture), Ok(pin)) => (capture.to_string(), pin.to_string()),
            _ => {
                self.settings_error = "热键格式无效，请使用 F1 或 Ctrl+Shift+S 等组合".into();
                return;
            }
        };
        if !self.sandbox
            && let Err(error) = self.hotkeys.update(&capture_text, &pin_text)
        {
            self.settings_error = format!("热键更新失败: {error}");
            return;
        }
        self.config.capture_hotkey = capture_text.clone();
        self.config.pin_hotkey = pin_text.clone();
        self.config.auto_copy_capture = self.settings_auto_copy;
        if let Err(error) = self.config.save() {
            if !self.sandbox {
                let _ = self.hotkeys.update(&old_capture, &old_pin);
            }
            self.config.capture_hotkey = old_capture;
            self.config.pin_hotkey = old_pin;
            self.config.auto_copy_capture = old_auto_copy;
            self.settings_error = format!("保存配置失败: {error}");
            return;
        }
        self.settings_capture = capture_text.clone();
        self.settings_pin = pin_text.clone();
        self.settings_error.clear();
        self.recording = None;
        let _ = self._tray.set_tooltip(&capture_text, &pin_text);
        self.status = format!("热键已更新: {capture_text} / {pin_text}");
        self.view = View::Status;
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        self.pins.send(PinCmd::Shutdown);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    // ------------------------------------------------------------------
    // Event polling
    // ------------------------------------------------------------------

    fn poll_events(&mut self, ctx: &egui::Context) {
        let events: Vec<AppEvent> = self.event_rx.try_iter().collect();
        for event in events {
            match event {
                AppEvent::Hotkey { id, pressed: true } => {
                    if let Some(action) = self.hotkeys.action_for(id) {
                        self.action(action, ctx);
                    }
                }
                AppEvent::Hotkey { pressed: false, .. } => {}
                AppEvent::Tray(tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                }) => self._tray.show_menu(),
                AppEvent::Tray(_) => {}
                AppEvent::Menu(event) => match event.id().as_ref() {
                    tray::ids::CAPTURE => self.start_capture(ctx),
                    tray::ids::PIN => self.pin_clipboard(),
                    tray::ids::SETTINGS => self.open_settings(),
                    tray::ids::RESTORE_PINS => self.pins.send(PinCmd::SetClickThrough(false)),
                    tray::ids::CLOSE_ALL_PINS => self.pins.send(PinCmd::CloseAll),
                    tray::ids::QUIT => self.quit(ctx),
                    _ => {}
                },
            }
        }

        while let Ok(msg) = self.capture_rx.try_recv() {
            // Ignore stale results (e.g. user cancelled while waiting).
            if !matches!(self.view, View::WaitingCapture) {
                continue;
            }
            match msg {
                Ok((img, monitor)) => self.on_capture_ready(img, monitor),
                Err(e) => {
                    self.status = format!("截屏失败: {e}");
                    self.view = View::Status;
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Shared chrome
    // ------------------------------------------------------------------

    /// Frameless title bar: drag to move, optional close button.
    fn title_bar(&mut self, ui: &mut egui::Ui, title: &str, with_close: bool) {
        let bar =
            egui::Rect::from_min_size(ui.max_rect().min, egui::vec2(ui.max_rect().width(), 30.0));
        let resp = ui.interact(bar, ui.scope_id().with("titlebar"), egui::Sense::drag());
        if resp.dragged() {
            let delta = resp.drag_delta();
            self.move_window(delta);
        }
        ui.painter().rect_filled(bar, 0, ui.visuals().panel_fill);
        ui.painter().text(
            bar.left_center() + egui::vec2(12.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(14.0),
            ui.visuals().strong_text_color(),
        );
        if with_close {
            let btn = egui::Rect::from_min_size(
                bar.right_top() + egui::vec2(-34.0, 2.0),
                egui::vec2(30.0, 26.0),
            );
            let br = ui.interact(btn, ui.scope_id().with("title_close"), egui::Sense::click());
            let hovered = br.hovered();
            ui.painter().rect_filled(
                btn,
                4,
                if hovered {
                    egui::Color32::from_rgb(220, 80, 80)
                } else {
                    egui::Color32::TRANSPARENT
                },
            );
            ui.painter().text(
                btn.center(),
                egui::Align2::CENTER_CENTER,
                "×",
                egui::FontId::proportional(18.0),
                egui::Color32::WHITE,
            );
            if br.clicked() {
                self.quit(ui.ctx());
            }
        }
        // consume layout space
        ui.allocate_space(egui::vec2(0.0, 30.0));
    }

    fn move_window(&self, delta_pts: egui::Vec2) {
        let ppp = self.current_ppp();
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(self.hwnd(), &mut rect) }.is_ok() {
            let dx = (delta_pts.x * ppp).round() as i32;
            let dy = (delta_pts.y * ppp).round() as i32;
            let _ = unsafe {
                SetWindowPos(
                    self.hwnd(),
                    None,
                    rect.left + dx,
                    rect.top + dy,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                )
            };
        }
    }

    fn current_ppp(&self) -> f32 {
        // pixels-per-point of the root viewport
        // (set each frame in update via ctx)
        self.last_ppp
    }
}

// ppp cache — updated each logic pass.
impl KatieApp {
    fn update_ppp(&mut self, ctx: &egui::Context) {
        self.last_ppp = ctx.pixels_per_point();
    }
}

impl eframe::App for KatieApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.quitting {
            return;
        }
        self.update_ppp(ctx);
        self.poll_events(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.quitting {
            return;
        }
        match &mut self.view {
            View::Status => self.ui_status(ui),
            View::WaitingCapture => self.ui_waiting(ui),
            View::Capture(_) => self.ui_capture(ui),
            View::Editor(_) => self.ui_editor(ui),
            View::Settings => self.ui_settings(ui),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.pins.send(PinCmd::Shutdown);
    }
}

// ---------------------------------------------------------------------------
// Views
// ---------------------------------------------------------------------------

impl KatieApp {
    fn ui_status(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(18.0))
            .show(ui, |ui| {
                self.title_bar(ui, "咔贴 KaTie · 便携版", true);
                ui.label(
                    egui::RichText::new("截图、贴图、标注，一气呵成")
                        .size(24.0)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new(if self.sandbox {
                        "沙箱模式 · 全局热键未注册 · 可安全测试界面"
                    } else {
                        "纯 Rust · 单文件免安装 · 空闲按需唤醒"
                    })
                    .color(MUTED),
                );
                ui.add_space(14.0);

                ui.horizontal(|ui| {
                    let capture =
                        egui::Button::new(egui::RichText::new("区域截图").size(17.0).strong())
                            .fill(ACCENT)
                            .min_size(egui::vec2(232.0, 54.0));
                    if ui.add(capture).clicked() {
                        let ctx = ui.ctx().clone();
                        self.start_capture(&ctx);
                    }
                    let pin =
                        egui::Button::new(egui::RichText::new("贴图剪贴板").size(17.0).strong())
                            .fill(CARD)
                            .min_size(egui::vec2(232.0, 54.0));
                    if ui.add(pin).clicked() {
                        self.pin_clipboard();
                    }
                });
                ui.add_space(12.0);

                egui::Frame::NONE
                    .fill(CARD)
                    .inner_margin(12.0)
                    .corner_radius(8)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("截图").color(MUTED));
                            ui.label(
                                egui::RichText::new(&self.config.capture_hotkey)
                                    .strong()
                                    .color(ACCENT),
                            );
                            ui.add_space(18.0);
                            ui.label(egui::RichText::new("贴图").color(MUTED));
                            ui.label(
                                egui::RichText::new(&self.config.pin_hotkey)
                                    .strong()
                                    .color(GREEN),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("设置").clicked() {
                                        self.open_settings();
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(10.0);

                if !self.status.is_empty() {
                    egui::Frame::NONE
                        .fill(egui::Color32::from_rgb(20, 43, 43))
                        .inner_margin(10.0)
                        .corner_radius(8)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(&self.status)
                                    .color(egui::Color32::from_rgb(141, 240, 205)),
                            );
                        });
                    ui.add_space(8.0);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("退出").clicked() {
                        let ctx = ui.ctx().clone();
                        self.quit(&ctx);
                    }
                    ui.label(
                        egui::RichText::new("拖动 · 滚轮缩放 · Ctrl+滚轮透明度 · 右键更多")
                            .small()
                            .color(MUTED),
                    );
                });
            });
    }

    fn ui_waiting(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut cancel = false;
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                cancel = true;
            }
        });
        if cancel {
            self.view = View::Status;
            self.status = "已取消".into();
            return;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.spinner();
                    ui.label("截屏中…");
                });
            });
        // The capture worker invalidates the window when the image is ready.
    }

    fn ui_capture(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut destination = None;
        let mut cancel = false;
        ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter) {
                destination = Some(CaptureDestination::Copy);
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                destination = Some(CaptureDestination::Edit);
            }
            if i.consume_key(egui::Modifiers::NONE, egui::Key::F3) {
                destination = Some(CaptureDestination::Pin);
            }
            if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                cancel = true;
            }
        });
        if cancel {
            self.cancel_capture();
            return;
        }

        let View::Capture(state) = &mut self.view else {
            return;
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let rect = ui.max_rect();
                if state.texture.is_none() {
                    let img = egui::ColorImage::from_rgba_unmultiplied(
                        [state.image.width() as usize, state.image.height() as usize],
                        state.image.as_raw(),
                    );
                    state.texture = Some(ui.ctx().load_texture("capture", img, Default::default()));
                }
                let painter = ui.painter().clone();
                if let Some(tex) = &state.texture {
                    painter.image(
                        tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }

                let (iw, ih) = (state.image.width() as f32, state.image.height() as f32);
                let to_img = |p: egui::Pos2| -> Point {
                    Point::new(
                        (p.x - rect.left()) / rect.width() * iw,
                        (p.y - rect.top()) / rect.height() * ih,
                    )
                };

                let resp = ui.interact(
                    rect,
                    ui.scope_id().with("capture_canvas"),
                    egui::Sense::click_and_drag(),
                );
                if resp.double_clicked() {
                    state.sel = Some([0.0, 0.0, iw, ih]);
                } else if resp.drag_started() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        state.drag_from = Some(to_img(p));
                    }
                } else if resp.dragged() {
                    if let (Some(from), Some(p)) = (state.drag_from, resp.interact_pointer_pos()) {
                        let cur = to_img(p);
                        state.sel = Some([
                            from.x.min(cur.x),
                            from.y.min(cur.y),
                            (cur.x - from.x).abs(),
                            (cur.y - from.y).abs(),
                        ]);
                    }
                } else if resp.drag_stopped() {
                    state.drag_from = None;
                }

                // Dim outside selection, bright inside.
                if let Some(s) = state.sel {
                    let srect = egui::Rect::from_min_size(
                        rect.min + egui::vec2(s[0] / iw * rect.width(), s[1] / ih * rect.height()),
                        egui::vec2(s[2] / iw * rect.width(), s[3] / ih * rect.height()),
                    );
                    let dim = egui::Color32::from_black_alpha(110);
                    painter.rect_filled(
                        egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, srect.min.y)),
                        0,
                        dim,
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_max(egui::pos2(rect.min.x, srect.max.y), rect.max),
                        0,
                        dim,
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_max(rect.min, egui::pos2(srect.min.x, rect.max.y)),
                        0,
                        dim,
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_max(egui::pos2(srect.max.x, rect.min.y), rect.max),
                        0,
                        dim,
                    );
                    painter.rect_stroke(
                        srect,
                        0,
                        egui::Stroke::new(1.5, egui::Color32::WHITE),
                        egui::StrokeKind::Outside,
                    );
                    // size badge
                    let label = format!("{} × {}", s[2].round(), s[3].round());
                    let pos = egui::pos2(
                        srect.left(),
                        (srect.bottom() + 6.0).min(rect.bottom() - 24.0),
                    );
                    let galley = painter.layout_no_wrap(
                        label,
                        egui::FontId::monospace(13.0),
                        egui::Color32::WHITE,
                    );
                    let br = egui::Rect::from_min_size(pos, galley.size());
                    painter.rect_filled(br.expand(4.0), 3, egui::Color32::from_black_alpha(170));
                    painter.galley(pos, galley, egui::Color32::WHITE);
                }

                // Snipaste-style magnifier: GPU-sampled from the capture texture.
                if let Some(pointer) = ui.input(|input| input.pointer.latest_pos())
                    && rect.contains(pointer)
                    && let Some(texture) = &state.texture
                {
                    let image_pos = to_img(pointer);
                    let magnifier_size = 132.0;
                    let source_size = magnifier_size / 4.0;
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(
                            ((image_pos.x - source_size * 0.5).max(0.0) / iw).min(1.0),
                            ((image_pos.y - source_size * 0.5).max(0.0) / ih).min(1.0),
                        ),
                        egui::pos2(
                            ((image_pos.x + source_size * 0.5).max(0.0) / iw).min(1.0),
                            ((image_pos.y + source_size * 0.5).max(0.0) / ih).min(1.0),
                        ),
                    );
                    let mut x = pointer.x + 20.0;
                    let mut y = pointer.y + 20.0;
                    if x + magnifier_size > rect.right() - 8.0 {
                        x = pointer.x - magnifier_size - 20.0;
                    }
                    if y + magnifier_size > rect.bottom() - 8.0 {
                        y = pointer.y - magnifier_size - 20.0;
                    }
                    let magnifier = egui::Rect::from_min_size(
                        egui::pos2(x.max(rect.left() + 8.0), y.max(rect.top() + 8.0)),
                        egui::vec2(magnifier_size, magnifier_size),
                    );
                    painter.image(texture.id(), magnifier, uv, egui::Color32::WHITE);
                    painter.rect_stroke(
                        magnifier,
                        8,
                        egui::Stroke::new(2.0, egui::Color32::WHITE),
                        egui::StrokeKind::Outside,
                    );
                    let center = magnifier.center();
                    painter.line_segment(
                        [
                            egui::pos2(magnifier.left(), center.y),
                            egui::pos2(magnifier.right(), center.y),
                        ],
                        egui::Stroke::new(1.0, egui::Color32::from_black_alpha(150)),
                    );
                    painter.line_segment(
                        [
                            egui::pos2(center.x, magnifier.top()),
                            egui::pos2(center.x, magnifier.bottom()),
                        ],
                        egui::Stroke::new(1.0, egui::Color32::from_black_alpha(150)),
                    );
                    let px = (image_pos.x.floor().clamp(0.0, iw - 1.0) as u32)
                        .min(state.image.width() - 1);
                    let py = (image_pos.y.floor().clamp(0.0, ih - 1.0) as u32)
                        .min(state.image.height() - 1);
                    let rgba = state.image.get_pixel(px, py).0;
                    let label =
                        format!("#{:02X}{:02X}{:02X}  {px},{py}", rgba[0], rgba[1], rgba[2]);
                    let galley = painter.layout_no_wrap(
                        label,
                        egui::FontId::monospace(12.0),
                        egui::Color32::WHITE,
                    );
                    let label_rect = egui::Rect::from_min_size(
                        egui::pos2(magnifier.left(), magnifier.bottom() - 22.0),
                        galley.size() + egui::vec2(12.0, 6.0),
                    );
                    painter.rect_filled(label_rect, 0, egui::Color32::from_black_alpha(190));
                    painter.galley(
                        label_rect.min + egui::vec2(6.0, 3.0),
                        galley,
                        egui::Color32::WHITE,
                    );
                }

                // hint
                let galley = painter.layout_no_wrap(
                    "拖拽框选 · Enter 标注 · F3 贴图 · Ctrl+Enter 复制 · Esc 取消 · 双击全屏"
                        .to_string(),
                    egui::FontId::proportional(14.0),
                    egui::Color32::WHITE,
                );
                let hp = egui::pos2(
                    rect.center().x - galley.size().x / 2.0,
                    rect.bottom() - 44.0,
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(hp, galley.size()).expand(8.0),
                    4,
                    egui::Color32::from_black_alpha(160),
                );
                painter.galley(hp, galley, egui::Color32::WHITE);
            });

        let mut toolbar_destination = None;
        let mut toolbar_cancel = false;
        egui::Area::new(egui::Id::unique("capture_toolbar"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 16.0))
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                egui::Frame::NONE
                    .fill(BG)
                    .inner_margin(8.0)
                    .corner_radius(10)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new("✓ 标注  Enter")
                                        .fill(ACCENT)
                                        .min_size(egui::vec2(112.0, 34.0)),
                                )
                                .clicked()
                            {
                                toolbar_destination = Some(CaptureDestination::Edit);
                            }
                            if ui
                                .add(
                                    egui::Button::new("⌁ 贴图  F3")
                                        .fill(CARD)
                                        .min_size(egui::vec2(108.0, 34.0)),
                                )
                                .clicked()
                            {
                                toolbar_destination = Some(CaptureDestination::Pin);
                            }
                            if ui
                                .add(
                                    egui::Button::new("⧉ 复制  Ctrl+Enter")
                                        .fill(CARD)
                                        .min_size(egui::vec2(150.0, 34.0)),
                                )
                                .clicked()
                            {
                                toolbar_destination = Some(CaptureDestination::Copy);
                            }
                            if ui.button("×").clicked() {
                                toolbar_cancel = true;
                            }
                        });
                    });
            });

        if let Some(destination) = destination.or(toolbar_destination) {
            self.confirm_capture(&ctx, destination);
        } else if cancel || toolbar_cancel {
            self.cancel_capture();
        }
    }

    fn ui_editor(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut finished = None;
        if let View::Editor(ed) = &mut self.view {
            finished = ed.update(ui);
        }
        if let Some(result) = finished {
            self.finish_editor(result);
            return;
        }
        // thin custom title over the editor
        egui::Area::new(egui::Id::unique("editor_title"))
            .anchor(egui::Align2::LEFT_TOP, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ctx.content_rect().width(), 18.0),
                    egui::Sense::drag(),
                );
                if resp.dragged() {
                    let d = resp.drag_delta();
                    self.move_window(d);
                }
                ui.painter().text(
                    rect.left_center(),
                    egui::Align2::LEFT_CENTER,
                    "  咔贴 KaTie — 标注编辑器",
                    egui::FontId::proportional(12.0),
                    ui.visuals().weak_text_color(),
                );
            });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(18.0))
            .show(ui, |ui| {
                self.title_bar(ui, "设置", false);
                ui.label(egui::RichText::new("快捷键与行为").size(22.0).strong());
                ui.label(
                    egui::RichText::new("点击录制后直接按下组合键，无需手动输入。").color(MUTED),
                );
                ui.add_space(12.0);

                egui::Frame::NONE
                    .fill(CARD)
                    .inner_margin(14.0)
                    .corner_radius(10)
                    .show(ui, |ui| {
                        hotkey_field(
                            ui,
                            "区域截图",
                            &mut self.settings_capture,
                            &mut self.recording,
                            RecordingTarget::Capture,
                            &mut self.settings_error,
                        );
                        ui.add_space(8.0);
                        hotkey_field(
                            ui,
                            "剪贴板贴图",
                            &mut self.settings_pin,
                            &mut self.recording,
                            RecordingTarget::Pin,
                            &mut self.settings_error,
                        );
                    });
                ui.add_space(10.0);

                egui::Frame::NONE
                    .fill(CARD)
                    .inner_margin(14.0)
                    .corner_radius(10)
                    .show(ui, |ui| {
                        ui.checkbox(
                            &mut self.settings_auto_copy,
                            "截图后自动复制原图，再进入标注",
                        );
                        ui.label(
                            egui::RichText::new(
                                "标注完成后按 Ctrl+Enter，会用标注结果替换剪贴板图片。",
                            )
                            .small()
                            .color(MUTED),
                        );
                    });
                ui.add_space(10.0);

                let duplicate = match (
                    crate::hotkey::parse(&self.settings_capture),
                    crate::hotkey::parse(&self.settings_pin),
                ) {
                    (Ok(capture), Ok(pin)) => capture.id() == pin.id(),
                    _ => false,
                };
                if duplicate {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 138, 128),
                        "截图和贴图不能使用同一个快捷键",
                    );
                } else if !self.settings_error.is_empty() {
                    ui.colored_label(egui::Color32::from_rgb(255, 138, 128), &self.settings_error);
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("恢复默认").clicked() {
                        self.settings_capture = "F1".into();
                        self.settings_pin = "F3".into();
                        self.settings_auto_copy = true;
                        self.settings_error.clear();
                        self.recording = None;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("返回").clicked() {
                            self.recording = None;
                            self.view = View::Status;
                        }
                        let apply = egui::Button::new("应用")
                            .fill(ACCENT)
                            .min_size(egui::vec2(76.0, 30.0));
                        if ui.add_enabled(!duplicate, apply).clicked() {
                            self.apply_settings();
                        }
                    });
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::hotkey_key_name;
    use eframe::egui::Key;

    #[test]
    fn recorder_maps_digits_and_punctuation() {
        assert_eq!(hotkey_key_name(Key::Num0).as_deref(), Some("0"));
        assert_eq!(hotkey_key_name(Key::Minus).as_deref(), Some("-"));
        assert_eq!(hotkey_key_name(Key::Slash).as_deref(), Some("/"));
    }

    #[test]
    fn recorder_ignores_clipboard_command_keys() {
        assert!(hotkey_key_name(Key::Copy).is_none());
        assert!(hotkey_key_name(Key::Cut).is_none());
        assert!(hotkey_key_name(Key::Paste).is_none());
    }
}
