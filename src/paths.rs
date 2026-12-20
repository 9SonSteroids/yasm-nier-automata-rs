use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

pub fn resolve_base_dir(exe_dir: &Path) -> PathBuf {
    let is_profile_dir = matches!(
        exe_dir.file_name().and_then(|n| n.to_str()),
        Some("debug" | "release")
    );
    if is_profile_dir
        && let Some(target_dir) = exe_dir.parent()
        && target_dir.file_name().and_then(|n| n.to_str()) == Some("target")
        && let Some(project_root) = target_dir.parent()
        && project_root.join("Cargo.toml").is_file()
    {
        return project_root.to_path_buf();
    }
    exe_dir.to_path_buf()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub game_save_dir: PathBuf,
}

impl AppPaths {
    pub fn default_system() -> Self {
        let base_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(resolve_base_dir))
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

    #[test]
    fn resolves_base_dir_for_cargo_and_standalone_layouts() {
        let root = std::env::temp_dir().join(format!(
            "yasm_test_base_dir_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let debug_dir = root.join("target").join("debug");
        let release_dir = root.join("target").join("release");
        std::fs::create_dir_all(&debug_dir).unwrap();
        std::fs::create_dir_all(&release_dir).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"yasm\"\n").unwrap();

        assert_eq!(resolve_base_dir(&debug_dir), root);
        assert_eq!(resolve_base_dir(&release_dir), root);

        let standalone = root.join("dist");
        std::fs::create_dir_all(&standalone).unwrap();
        assert_eq!(resolve_base_dir(&standalone), standalone);

        let _ = std::fs::remove_dir_all(&root);
    }
}
