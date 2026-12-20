use std::path::PathBuf;

use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub game_save_dir: PathBuf,
}

impl AppPaths {
    pub fn default_system() -> Self {
        let base_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(PathBuf::from))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));

        let game_save_dir = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("My Games")
            .join("NieR_Automata");

        Self {
            base_dir,
            game_save_dir,
        }
    }

    pub fn options_path(&self) -> PathBuf {
        self.base_dir.join("Options.json")
    }

    pub fn base_save_info_path(&self) -> PathBuf {
        self.base_dir.join("BaseSaveInfo.json")
    }

    pub fn custom_saves_dir(&self) -> PathBuf {
        self.base_dir.join("Saves")
    }

    pub fn game_save_slot_path(&self, slot: u8) -> Result<PathBuf> {
        match slot {
            0..=2 => Ok(self.game_save_dir.join(format!("SlotData_{slot}.dat"))),
            _ => bail!("Slot index must be 0, 1, or 2 (got {slot})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_expected_relative_paths() {
        let paths = AppPaths {
            base_dir: PathBuf::from("/app"),
            game_save_dir: PathBuf::from("/docs/My Games/NieR_Automata"),
        };

        assert_eq!(paths.options_path(), PathBuf::from("/app/Options.json"));
        assert_eq!(
            paths.base_save_info_path(),
            PathBuf::from("/app/BaseSaveInfo.json")
        );
        assert_eq!(paths.custom_saves_dir(), PathBuf::from("/app/Saves"));
        assert_eq!(
            paths.game_save_slot_path(0).unwrap(),
            PathBuf::from("/docs/My Games/NieR_Automata/SlotData_0.dat")
        );
        assert_eq!(
            paths.game_save_slot_path(2).unwrap(),
            PathBuf::from("/docs/My Games/NieR_Automata/SlotData_2.dat")
        );
        assert!(paths.game_save_slot_path(3).is_err());
    }
}
