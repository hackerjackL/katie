use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Menu item ids emitted through [`MenuEvent`].
pub mod ids {
    pub const CAPTURE: &str = "katie.capture";
    pub const PIN: &str = "katie.pin";
    pub const SETTINGS: &str = "katie.settings";
    pub const RESTORE_PINS: &str = "katie.restore_pins";
    pub const CLOSE_ALL_PINS: &str = "katie.close_all_pins";
    pub const QUIT: &str = "katie.quit";
}

pub struct Tray {
    #[allow(dead_code)]
    tray: TrayIcon,
}

impl Tray {
    pub fn new() -> anyhow::Result<Self> {
        let menu = Menu::new();
        let capture = MenuItem::with_id(ids::CAPTURE, "区域截图", true, None);
        let pin = MenuItem::with_id(ids::PIN, "贴图（剪贴板）", true, None);
        let settings = MenuItem::with_id(ids::SETTINGS, "设置…", true, None);
        let sep1 = PredefinedMenuItem::separator();
        let restore = MenuItem::with_id(ids::RESTORE_PINS, "贴图恢复可交互", true, None);
        let close_all = MenuItem::with_id(ids::CLOSE_ALL_PINS, "关闭所有贴图", true, None);
        let sep2 = PredefinedMenuItem::separator();
        let quit = MenuItem::with_id(ids::QUIT, "退出", true, None);

        menu.append_items(&[
            &capture, &pin, &settings, &sep1, &restore, &close_all, &sep2, &quit,
        ])?;

        let icon = make_icon();
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip("咔贴 KaTie — F1 截图 / F3 贴图")
            .with_icon(icon)
            .build()?;

        Ok(Self { tray })
    }

    /// Show the context menu (used on left click; right-click shows it natively).
    pub fn show_menu(&self) {
        self.tray.show_menu();
    }

    pub fn set_tooltip(&self, capture: &str, pin: &str) -> anyhow::Result<()> {
        self.tray
            .set_tooltip(Some(format!("咔贴 KaTie — {capture} 截图 / {pin} 贴图")))?;
        Ok(())
    }
}

/// Build a simple 32x32 icon: blue rounded square with a white "frame" cut out.
fn make_icon() -> Icon {
    const SIZE: usize = 32;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = (y * SIZE + x) * 4;
            let edge = x < 2 || y < 2 || x >= SIZE - 2 || y >= SIZE - 2;
            let inner = (8..SIZE - 8).contains(&x) && (8..SIZE - 8).contains(&y);
            if edge {
                // white frame
                rgba[i] = 255;
                rgba[i + 1] = 255;
                rgba[i + 2] = 255;
                rgba[i + 3] = 255;
            } else if inner {
                // transparent window
                rgba[i + 3] = 0;
            } else {
                // blue body
                rgba[i] = 30;
                rgba[i + 1] = 100;
                rgba[i + 2] = 220;
                rgba[i + 3] = 255;
            }
        }
    }
    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("valid icon")
}
