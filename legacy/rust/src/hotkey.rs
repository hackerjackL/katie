use std::str::FromStr;

use anyhow::{Result, bail};
use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::{HotKey, HotKeyParseError};

/// Parse a hotkey string such as `"F1"` or `"Ctrl+Shift+S"`.
pub fn parse(text: &str) -> std::result::Result<HotKey, HotKeyParseError> {
    HotKey::from_str(text.trim())
}

/// Compose a canonical modifier order for the recorder UI.
pub fn compose(key: &str, ctrl: bool, alt: bool, shift: bool) -> String {
    let mut parts = Vec::with_capacity(4);
    if ctrl {
        parts.push("Ctrl");
    }
    if alt {
        parts.push("Alt");
    }
    if shift {
        parts.push("Shift");
    }
    if !key.is_empty() {
        parts.push(key);
    }
    parts.join("+")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    Capture,
    Pin,
}

fn validate_pair(capture: HotKey, pin: HotKey) -> Result<(HotKey, HotKey)> {
    if capture.id() == pin.id() {
        bail!("截图和贴图不能使用同一个快捷键");
    }
    Ok((capture, pin))
}

/// Owns the global hotkey manager and the two active hotkeys.
pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    capture: HotKey,
    pin: HotKey,
}

impl HotkeyManager {
    pub fn new(capture_text: &str, pin_text: &str) -> Result<Self> {
        let (capture, pin) = validate_pair(parse(capture_text)?, parse(pin_text)?)?;
        let manager = GlobalHotKeyManager::new()?;
        manager.register(capture)?;
        if let Err(error) = manager.register(pin) {
            let _ = manager.unregister(capture);
            return Err(error.into());
        }
        Ok(Self {
            manager,
            capture,
            pin,
        })
    }

    /// Create a manager without registering OS hotkeys, used by `--sandbox`.
    pub fn disabled() -> Result<Self> {
        let capture = parse("F1")?;
        let pin = parse("F3")?;
        Ok(Self {
            manager: GlobalHotKeyManager::new()?,
            capture,
            pin,
        })
    }

    /// Re-register transactionally. New keys are registered before old keys are
    /// removed, and any failure restores the previous working pair.
    pub fn update(&mut self, capture_text: &str, pin_text: &str) -> Result<()> {
        let (new_capture, new_pin) = validate_pair(parse(capture_text)?, parse(pin_text)?)?;
        if new_capture.id() == self.capture.id() && new_pin.id() == self.pin.id() {
            return Ok(());
        }

        let old = [self.capture, self.pin];
        let new = [new_capture, new_pin];
        let mut added = Vec::with_capacity(2);
        for hotkey in new {
            if !old.contains(&hotkey) && !added.contains(&hotkey) {
                if let Err(error) = self.manager.register(hotkey) {
                    for registered in added {
                        let _ = self.manager.unregister(registered);
                    }
                    return Err(error.into());
                }
                added.push(hotkey);
            }
        }

        let mut removed = Vec::with_capacity(2);
        for hotkey in old {
            if !new.contains(&hotkey) && !removed.contains(&hotkey) {
                if let Err(error) = self.manager.unregister(hotkey) {
                    for registered in removed {
                        let _ = self.manager.register(registered);
                    }
                    for registered in added {
                        let _ = self.manager.unregister(registered);
                    }
                    return Err(error.into());
                }
                removed.push(hotkey);
            }
        }

        self.capture = new_capture;
        self.pin = new_pin;
        Ok(())
    }

    pub fn action_for(&self, id: u32) -> Option<HotkeyAction> {
        if id == self.capture.id() {
            Some(HotkeyAction::Capture)
        } else if id == self.pin.id() {
            Some(HotkeyAction::Pin)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_function_keys_and_modifiers() {
        assert!(parse("F1").is_ok());
        assert!(parse("f3").is_ok());
        assert!(parse("Ctrl+Shift+S").is_ok());
        assert!(parse("Alt+F2").is_ok());
    }

    #[test]
    fn rejects_garbage_and_pure_modifiers() {
        assert!(parse("").is_err());
        assert!(parse("NotAKey").is_err());
        assert!(parse("Ctrl+Shift").is_err());
    }

    #[test]
    fn roundtrip_display_preserves_id() {
        let hotkey = parse("Ctrl+Shift+S").unwrap();
        let again = parse(&hotkey.to_string()).unwrap();
        assert_eq!(hotkey.id(), again.id());
        assert_eq!(parse("F1").unwrap().id(), parse("F1").unwrap().id());
        assert_ne!(parse("F1").unwrap().id(), parse("F3").unwrap().id());
    }

    #[test]
    fn duplicate_pair_is_rejected() {
        let error = validate_pair(parse("F1").unwrap(), parse("f1").unwrap()).unwrap_err();
        assert!(error.to_string().contains("同一个快捷键"));
    }

    #[test]
    fn compose_uses_stable_modifier_order() {
        assert_eq!(compose("S", true, false, true), "Ctrl+Shift+S");
        assert_eq!(compose("F2", false, true, false), "Alt+F2");
        assert_eq!(compose("", true, true, true), "Ctrl+Alt+Shift");
    }
}
