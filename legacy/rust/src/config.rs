use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Persisted user configuration (hotkeys for now).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    /// Global hotkey string for region capture, e.g. `"F1"`.
    pub capture_hotkey: String,
    /// Global hotkey string for pinning clipboard content, e.g. `"F3"`.
    pub pin_hotkey: String,
    /// Copy the unannotated crop before opening the editor.
    pub auto_copy_capture: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            capture_hotkey: "F1".to_string(),
            pin_hotkey: "F3".to_string(),
            auto_copy_capture: true,
        }
    }
}

impl Config {
    /// Portable: `config.json` lives next to the exe (no install, no APPDATA).
    pub fn config_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("config.json")))
            .unwrap_or_else(|| PathBuf::from("config.json"))
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match std::fs::read(&path) {
            Ok(bytes) => Self::from_json_bytes(&bytes).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Parse portable UTF-8 JSON, accepting a BOM from external editors.
    pub fn from_json_bytes(bytes: &[u8]) -> serde_json::Result<Self> {
        let text = std::str::from_utf8(bytes).map_err(serde::de::Error::custom)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        serde_json::from_str(text)
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = serde_json::to_vec_pretty(self)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        text.push(b'\n');
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        if let Err(error) = std::fs::rename(&temporary, &path) {
            let _ = std::fs::remove_file(&temporary);
            return Err(error);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkeys_are_f1_f3() {
        let cfg = Config::default();
        assert_eq!(cfg.capture_hotkey, "F1");
        assert_eq!(cfg.pin_hotkey, "F3");
    }

    #[test]
    fn serde_roundtrip() {
        let cfg = Config {
            capture_hotkey: "Ctrl+Shift+S".into(),
            pin_hotkey: "F3".into(),
            auto_copy_capture: false,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let cfg: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn utf8_bom_and_crlf_are_accepted() {
        let json =
            "\u{feff}{\r\n\"capture_hotkey\":\"Ctrl+Shift+S\",\r\n\"pin_hotkey\":\"F3\"\r\n}";
        let cfg = Config::from_json_bytes(json.as_bytes()).unwrap();
        assert_eq!(cfg.capture_hotkey, "Ctrl+Shift+S");
        assert!(cfg.auto_copy_capture);
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        assert!(Config::from_json_bytes(&[0xff, 0xfe, 0x00]).is_err());
    }
}
