use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const SAVE_LENGTH: usize = 235_980;

pub const INFO_STEAM_ID_OFFSET: usize = 4;
pub const INFO_STEAM_ID_LENGTH: usize = 4;

pub const INFO_SETTINGS_OFFSET: usize = 235_340;
pub const INFO_SETTINGS_LENGTH: usize = 264;

pub const INFO_CONTROLS_OFFSET: usize = 235_604;
pub const INFO_CONTROLS_LENGTH: usize = 172;

mod base64_bytes {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        STANDARD.decode(s.trim()).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BaseSaveInfo {
    #[serde(with = "base64_bytes")]
    pub steam_id: Vec<u8>,
    #[serde(with = "base64_bytes")]
    pub settings: Vec<u8>,
    #[serde(with = "base64_bytes")]
    pub controls: Vec<u8>,
}

impl BaseSaveInfo {
    pub fn validate(&self) -> Result<()> {
        if self.steam_id.len() != INFO_STEAM_ID_LENGTH {
            bail!(
                "Invalid SteamId length: expected {INFO_STEAM_ID_LENGTH}, got {}",
                self.steam_id.len()
            );
        }
        if self.settings.len() != INFO_SETTINGS_LENGTH {
            bail!(
                "Invalid Settings length: expected {INFO_SETTINGS_LENGTH}, got {}",
                self.settings.len()
            );
        }
        if self.controls.len() != INFO_CONTROLS_LENGTH {
            bail!(
                "Invalid Controls length: expected {INFO_CONTROLS_LENGTH}, got {}",
                self.controls.len()
            );
        }
        Ok(())
    }
}

pub fn extract_from_bytes(data: &[u8]) -> Result<BaseSaveInfo> {
    if data.len() != SAVE_LENGTH {
        bail!(
            "Invalid save file size: expected {SAVE_LENGTH} bytes, got {}",
            data.len()
        );
    }

    Ok(BaseSaveInfo {
        steam_id: data[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH].to_vec(),
        settings: data[INFO_SETTINGS_OFFSET..INFO_SETTINGS_OFFSET + INFO_SETTINGS_LENGTH].to_vec(),
        controls: data[INFO_CONTROLS_OFFSET..INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH].to_vec(),
    })
}

pub fn extract_from_file(path: &Path) -> Result<BaseSaveInfo> {
    let data = fs::read(path)
        .with_context(|| format!("Failed to read save file '{}'", path.display()))?;
    extract_from_bytes(&data)
}

pub fn inject_into_bytes(data: &mut [u8], info: &BaseSaveInfo) -> Result<()> {
    if data.len() != SAVE_LENGTH {
        bail!(
            "Invalid save file size: expected {SAVE_LENGTH} bytes, got {}",
            data.len()
        );
    }
    info.validate()?;

    data[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH]
        .copy_from_slice(&info.steam_id);
    data[INFO_SETTINGS_OFFSET..INFO_SETTINGS_OFFSET + INFO_SETTINGS_LENGTH]
        .copy_from_slice(&info.settings);
    data[INFO_CONTROLS_OFFSET..INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH]
        .copy_from_slice(&info.controls);
    Ok(())
}

pub fn load_from_file(path: &Path) -> Result<Option<BaseSaveInfo>> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path)
        .with_context(|| format!("Failed to read '{}'", path.display()))?;
    let info: BaseSaveInfo = serde_json::from_str(&text)
        .with_context(|| format!("Failed to parse BaseSaveInfo JSON in '{}'", path.display()))?;
    info.validate()?;
    Ok(Some(info))
}

pub fn save_to_file(path: &Path, info: &BaseSaveInfo) -> Result<()> {
    info.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory '{}'", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(info).context("Failed to serialize BaseSaveInfo")?;
    fs::write(path, json).with_context(|| format!("Failed to write '{}'", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_save(seed: u8) -> Vec<u8> {
        let mut buf = vec![seed; SAVE_LENGTH];
        for i in 0..INFO_STEAM_ID_LENGTH {
            buf[INFO_STEAM_ID_OFFSET + i] = seed.wrapping_add(i as u8);
        }
        for i in 0..INFO_SETTINGS_LENGTH {
            buf[INFO_SETTINGS_OFFSET + i] = seed.wrapping_add((i * 3) as u8);
        }
        for i in 0..INFO_CONTROLS_LENGTH {
            buf[INFO_CONTROLS_OFFSET + i] = seed.wrapping_add((i * 5) as u8);
        }
        buf
    }

    #[test]
    fn extract_and_inject_roundtrip() {
        let source = make_save(0x42);
        let info = extract_from_bytes(&source).unwrap();
        assert_eq!(info.steam_id.len(), INFO_STEAM_ID_LENGTH);
        assert_eq!(info.settings.len(), INFO_SETTINGS_LENGTH);
        assert_eq!(info.controls.len(), INFO_CONTROLS_LENGTH);

        let mut target = vec![0xAA; SAVE_LENGTH];
        inject_into_bytes(&mut target, &info).unwrap();

        // Non-info regions remain untouched
        assert_eq!(&target[..INFO_STEAM_ID_OFFSET], &[0xAA; INFO_STEAM_ID_OFFSET]);
        assert_eq!(
            &target[INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH..INFO_SETTINGS_OFFSET],
            &vec![0xAA; INFO_SETTINGS_OFFSET - (INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH)][..]
        );
        // Info regions match source
        assert_eq!(
            &target[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH],
            &source[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH]
        );
        assert_eq!(
            &target[INFO_SETTINGS_OFFSET..INFO_SETTINGS_OFFSET + INFO_SETTINGS_LENGTH],
            &source[INFO_SETTINGS_OFFSET..INFO_SETTINGS_OFFSET + INFO_SETTINGS_LENGTH]
        );
        assert_eq!(
            &target[INFO_CONTROLS_OFFSET..INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH],
            &source[INFO_CONTROLS_OFFSET..INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH]
        );
        // Trailing bytes after controls remain untouched
        let tail_start = INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH;
        assert_eq!(&target[tail_start..], &vec![0xAA; SAVE_LENGTH - tail_start][..]);
    }

    #[test]
    fn rejects_invalid_sizes() {
        assert!(extract_from_bytes(&[0u8; 10]).is_err());
        let valid_info = extract_from_bytes(&make_save(1)).unwrap();
        let mut short = vec![0u8; 100];
        assert!(inject_into_bytes(&mut short, &valid_info).is_err());

        let mut bad_info = valid_info;
        bad_info.steam_id.pop();
        let mut buf = vec![0u8; SAVE_LENGTH];
        assert!(inject_into_bytes(&mut buf, &bad_info).is_err());
    }

    #[test]
    fn json_uses_csharp_compatible_pascal_case_base64() {
        let info = extract_from_bytes(&make_save(0x10)).unwrap();
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"SteamId\""));
        assert!(json.contains("\"Settings\""));
        assert!(json.contains("\"Controls\""));

        let parsed: BaseSaveInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, info);
    }

    #[test]
    fn save_and_load_file_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "yasm_test_save_info_{}_{}",
            std::process::id(),
            "roundtrip"
        ));
        let path = dir.join("BaseSaveInfo.json");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(load_from_file(&path).unwrap(), None);

        let info = extract_from_bytes(&make_save(0x7F)).unwrap();
        save_to_file(&path, &info).unwrap();
        let loaded = load_from_file(&path).unwrap().unwrap();
        assert_eq!(loaded, info);

        let _ = fs::remove_dir_all(&dir);
    }
}
