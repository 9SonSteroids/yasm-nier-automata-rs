use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use crate::options::YasmOptions;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub const NIER_STEAM_APP_ID: &str = "524220";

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

/// Parses Steam's `libraryfolders.vdf` to extract configured Steam library root paths.
#[allow(dead_code)]
pub fn parse_steam_library_folders(vdf: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in vdf.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("\"path\"") else {
            continue;
        };
        let rest = rest.trim();
        if let Some(after_open) = rest.strip_prefix('"')
            && let Some(value) = after_open.strip_suffix('"')
        {
            let unescaped = value.replace("\\\\", "\\");
            if !unescaped.is_empty() {
                paths.push(PathBuf::from(unescaped));
            }
        }
    }
    paths
}

#[cfg(target_os = "linux")]
pub fn default_game_save_dir() -> PathBuf {
    detect_linux_game_save_dir()
}

#[cfg(not(target_os = "linux"))]
pub fn default_game_save_dir() -> PathBuf {
    dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("My Games")
        .join("NieR_Automata")
}

#[cfg(target_os = "linux")]
fn detect_linux_game_save_dir() -> PathBuf {
    let mut candidates = Vec::new();
    let rel_proton = Path::new("steamapps")
        .join("compatdata")
        .join(NIER_STEAM_APP_ID)
        .join("pfx")
        .join("drive_c")
        .join("users")
        .join("steamuser")
        .join("Documents")
        .join("My Games")
        .join("NieR_Automata");

    if let Some(home) = dirs::home_dir() {
        let steam_roots = [
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".steam/root"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
            home.join("snap/steam/common/.local/share/Steam"),
        ];

        for root in &steam_roots {
            candidates.push(root.join(&rel_proton));
            let vdf_path = root.join("steamapps/libraryfolders.vdf");
            if let Ok(content) = std::fs::read_to_string(&vdf_path) {
                for lib in parse_steam_library_folders(&content) {
                    candidates.push(lib.join(&rel_proton));
                }
            }
        }

        let user = std::env::var("USER").unwrap_or_else(|_| "steamuser".to_string());
        if let Ok(wineprefix) = std::env::var("WINEPREFIX") {
            let pfx = PathBuf::from(wineprefix);
            candidates.push(pfx.join("drive_c/users").join(&user).join("Documents/My Games/NieR_Automata"));
            candidates.push(pfx.join("drive_c/users/steamuser/Documents/My Games/NieR_Automata"));
        }
        candidates.push(home.join(".wine/drive_c/users").join(&user).join("Documents/My Games/NieR_Automata"));
        candidates.push(home.join(".wine/drive_c/users/steamuser/Documents/My Games/NieR_Automata"));
    }

    for candidate in &candidates {
        if candidate.is_dir() {
            return candidate.clone();
        }
    }

    candidates.into_iter().next().unwrap_or_else(|| {
        dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("My Games")
            .join("NieR_Automata")
    })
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

        Self {
            base_dir,
            game_save_dir: default_game_save_dir(),
        }
    }

    pub fn for_options(options: &YasmOptions) -> Self {
        let mut paths = Self::default_system();
        if let Some(custom) = options.game_save_dir.as_deref()
            && !custom.trim().is_empty()
        {
            paths.game_save_dir = PathBuf::from(custom.trim());
        }
        paths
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

    #[test]
    fn parses_steam_library_folders_vdf() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path"      "/home/user/.local/share/Steam"
        "apps"      {}
    }
    "1"
    {
        "path"      "/mnt/games/SteamLibrary"
    }
}
"#;
        let libs = parse_steam_library_folders(vdf);
        assert_eq!(
            libs,
            vec![
                PathBuf::from("/home/user/.local/share/Steam"),
                PathBuf::from("/mnt/games/SteamLibrary"),
            ]
        );
    }
}
