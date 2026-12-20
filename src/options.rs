use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeyKey {
    pub name: &'static str,
    pub vk: u32,
}

pub const HOTKEY_KEYS: &[HotkeyKey] = &[
    HotkeyKey { name: "Backspace", vk: 0x08 },
    HotkeyKey { name: "Tab", vk: 0x09 },
    HotkeyKey { name: "Pause", vk: 0x13 },
    HotkeyKey { name: "Space", vk: 0x20 },
    HotkeyKey { name: "PageUp", vk: 0x21 },
    HotkeyKey { name: "PageDown", vk: 0x22 },
    HotkeyKey { name: "End", vk: 0x23 },
    HotkeyKey { name: "Home", vk: 0x24 },
    HotkeyKey { name: "Insert", vk: 0x2D },
    HotkeyKey { name: "Delete", vk: 0x2E },
    HotkeyKey { name: "0", vk: 0x30 },
    HotkeyKey { name: "1", vk: 0x31 },
    HotkeyKey { name: "2", vk: 0x32 },
    HotkeyKey { name: "3", vk: 0x33 },
    HotkeyKey { name: "4", vk: 0x34 },
    HotkeyKey { name: "5", vk: 0x35 },
    HotkeyKey { name: "6", vk: 0x36 },
    HotkeyKey { name: "7", vk: 0x37 },
    HotkeyKey { name: "8", vk: 0x38 },
    HotkeyKey { name: "9", vk: 0x39 },
    HotkeyKey { name: "A", vk: 0x41 },
    HotkeyKey { name: "B", vk: 0x42 },
    HotkeyKey { name: "C", vk: 0x43 },
    HotkeyKey { name: "D", vk: 0x44 },
    HotkeyKey { name: "E", vk: 0x45 },
    HotkeyKey { name: "F", vk: 0x46 },
    HotkeyKey { name: "G", vk: 0x47 },
    HotkeyKey { name: "H", vk: 0x48 },
    HotkeyKey { name: "I", vk: 0x49 },
    HotkeyKey { name: "J", vk: 0x4A },
    HotkeyKey { name: "K", vk: 0x4B },
    HotkeyKey { name: "L", vk: 0x4C },
    HotkeyKey { name: "M", vk: 0x4D },
    HotkeyKey { name: "N", vk: 0x4E },
    HotkeyKey { name: "O", vk: 0x4F },
    HotkeyKey { name: "P", vk: 0x50 },
    HotkeyKey { name: "Q", vk: 0x51 },
    HotkeyKey { name: "R", vk: 0x52 },
    HotkeyKey { name: "S", vk: 0x53 },
    HotkeyKey { name: "T", vk: 0x54 },
    HotkeyKey { name: "U", vk: 0x55 },
    HotkeyKey { name: "V", vk: 0x56 },
    HotkeyKey { name: "W", vk: 0x57 },
    HotkeyKey { name: "X", vk: 0x58 },
    HotkeyKey { name: "Y", vk: 0x59 },
    HotkeyKey { name: "Z", vk: 0x5A },
    HotkeyKey { name: "F1", vk: 0x70 },
    HotkeyKey { name: "F2", vk: 0x71 },
    HotkeyKey { name: "F3", vk: 0x72 },
    HotkeyKey { name: "F4", vk: 0x73 },
    HotkeyKey { name: "F5", vk: 0x74 },
    HotkeyKey { name: "F6", vk: 0x75 },
    HotkeyKey { name: "F7", vk: 0x76 },
    HotkeyKey { name: "F8", vk: 0x77 },
    HotkeyKey { name: "F9", vk: 0x78 },
    HotkeyKey { name: "F10", vk: 0x79 },
    HotkeyKey { name: "F11", vk: 0x7A },
    HotkeyKey { name: "F12", vk: 0x7B },
    HotkeyKey { name: "Numpad0", vk: 0x60 },
    HotkeyKey { name: "Numpad1", vk: 0x61 },
    HotkeyKey { name: "Numpad2", vk: 0x62 },
    HotkeyKey { name: "Numpad3", vk: 0x63 },
    HotkeyKey { name: "Numpad4", vk: 0x64 },
    HotkeyKey { name: "Numpad5", vk: 0x65 },
    HotkeyKey { name: "Numpad6", vk: 0x66 },
    HotkeyKey { name: "Numpad7", vk: 0x67 },
    HotkeyKey { name: "Numpad8", vk: 0x68 },
    HotkeyKey { name: "Numpad9", vk: 0x69 },
];

fn default_true() -> bool {
    true
}

fn default_shortcut_key() -> String {
    "Backspace".to_string()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct YasmOptions {
    pub allow_resize: bool,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
    #[serde(default = "default_true")]
    pub shortcut_ctrl: bool,
    pub shortcut_shift: bool,
    pub shortcut_alt: bool,
    #[serde(default = "default_shortcut_key")]
    pub shortcut_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_key_name_index: Option<usize>,
}

impl Default for YasmOptions {
    fn default() -> Self {
        Self {
            allow_resize: false,
            always_on_top: true,
            shortcut_ctrl: true,
            shortcut_shift: false,
            shortcut_alt: false,
            shortcut_key: default_shortcut_key(),
            shortcut_key_name_index: None,
        }
    }
}

impl YasmOptions {
    pub fn resolved_hotkey(&self) -> HotkeyKey {
        HOTKEY_KEYS
            .iter()
            .copied()
            .find(|k| k.name.eq_ignore_ascii_case(&self.shortcut_key))
            .unwrap_or(HOTKEY_KEYS[0])
    }

    pub fn resolved_vk(&self) -> u32 {
        self.resolved_hotkey().vk
    }

    pub fn hotkey_display(&self) -> String {
        let mut parts = Vec::with_capacity(4);
        if self.shortcut_ctrl {
            parts.push("Ctrl");
        }
        if self.shortcut_shift {
            parts.push("Shift");
        }
        if self.shortcut_alt {
            parts.push("Alt");
        }
        parts.push(self.resolved_hotkey().name);
        parts.join(" + ")
    }

    pub fn load_from_file(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut opts: Self = serde_json::from_str(&content).unwrap_or_default();
        // Ensure shortcut_key is always normalized to a known key name
        opts.shortcut_key = opts.resolved_hotkey().name.to_string();
        opts
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory '{}'", parent.display()))?;
        }
        let json = serde_json::to_string_pretty(self).context("Failed to serialize YasmOptions")?;
        fs::write(path, json).with_context(|| format!("Failed to write '{}'", path.display()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_display() {
        let mut opts = YasmOptions::default();
        assert!(!opts.allow_resize);
        assert!(opts.always_on_top);
        assert_eq!(opts.resolved_vk(), 0x08);
        assert_eq!(opts.hotkey_display(), "Ctrl + Backspace");

        opts.shortcut_shift = true;
        opts.shortcut_alt = true;
        opts.shortcut_key = "F9".to_string();
        assert_eq!(opts.resolved_vk(), 0x78);
        assert_eq!(opts.hotkey_display(), "Ctrl + Shift + Alt + F9");
    }

    #[test]
    fn loads_csharp_options_json_gracefully() {
        let csharp_json = r#"{
            "AllowResize": true,
            "ShortcutCtrl": true,
            "ShortcutShift": true,
            "ShortcutAlt": false,
            "ShortcutKeyNameIndex": 6
        }"#;
        let opts: YasmOptions = serde_json::from_str(csharp_json).unwrap();
        assert!(opts.allow_resize);
        assert!(opts.always_on_top); // defaulted to true
        assert!(opts.shortcut_ctrl);
        assert!(opts.shortcut_shift);
        assert!(!opts.shortcut_alt);
        assert_eq!(opts.shortcut_key, "Backspace");
        assert_eq!(opts.shortcut_key_name_index, Some(6));
    }

    #[test]
    fn unknown_key_falls_back_to_backspace() {
        let opts = YasmOptions {
            shortcut_key: "NonExistentKey".to_string(),
            ..Default::default()
        };
        assert_eq!(opts.resolved_hotkey().name, "Backspace");
        assert_eq!(opts.resolved_vk(), 0x08);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "yasm_test_options_{}_{}",
            std::process::id(),
            "roundtrip"
        ));
        let path = dir.join("Options.json");
        let _ = fs::remove_dir_all(&dir);

        let opts = YasmOptions {
            allow_resize: true,
            always_on_top: false,
            shortcut_ctrl: false,
            shortcut_shift: true,
            shortcut_alt: true,
            shortcut_key: "F5".to_string(),
            shortcut_key_name_index: None,
        };
        opts.save_to_file(&path).unwrap();
        let loaded = YasmOptions::load_from_file(&path);
        assert_eq!(loaded, opts);

        let _ = fs::remove_dir_all(&dir);
    }
}
