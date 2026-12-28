use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use zip::ZipArchive;

use crate::paths::AppPaths;
use crate::save_info::{BaseSaveInfo, SAVE_LENGTH, inject_into_bytes};

pub const DEFAULT_GROUP: &str = "|Default";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomSaveInfo {
    pub group: String,
    pub name: String,
    pub save_path: PathBuf,
}

#[derive(Default, Debug)]
pub struct CustomSavesManager {
    saves: Vec<CustomSaveInfo>,
}

impl CustomSavesManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn saves_count(&self) -> usize {
        self.saves.len()
    }

    pub fn save_groups(&self) -> Vec<(String, Vec<CustomSaveInfo>)> {
        let mut groups: BTreeMap<String, Vec<CustomSaveInfo>> = BTreeMap::new();
        for save in &self.saves {
            groups
                .entry(save.group.clone())
                .or_default()
                .push(save.clone());
        }
        for entries in groups.values_mut() {
            entries.sort_by(|a, b| a.name.cmp(&b.name));
        }
        groups.into_iter().collect()
    }

    pub fn load_custom_saves(&mut self, paths: &AppPaths) -> Result<()> {
        let saves_dir = paths.custom_saves_dir();
        if !saves_dir.exists() {
            fs::create_dir_all(&saves_dir).with_context(|| {
                format!("Failed to create saves directory '{}'", saves_dir.display())
            })?;
        }

        self.saves.clear();
        self.scan_group_dir(&saves_dir, DEFAULT_GROUP)?;

        for entry in fs::read_dir(&saves_dir)
            .with_context(|| format!("Failed to read saves directory '{}'", saves_dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                let group_name = entry.file_name().to_string_lossy().to_string();
                self.scan_group_dir(&path, &group_name)?;
            }
        }

        Ok(())
    }

    fn scan_group_dir(&mut self, dir: &Path, group_name: &str) -> Result<()> {
        for entry in fs::read_dir(dir)
            .with_context(|| format!("Failed to read directory '{}'", dir.display()))?
        {
            let entry = entry?;
            let meta = entry.metadata()?;
            if !meta.is_file() || meta.len() != SAVE_LENGTH as u64 {
                continue;
            }
            let path = entry.path();
            let display_name = format_save_name(&path);
            self.saves.push(CustomSaveInfo {
                group: group_name.to_string(),
                name: display_name,
                save_path: path,
            });
        }
        Ok(())
    }

    pub fn load_save(
        &self,
        save: &CustomSaveInfo,
        slot: u8,
        base_info: &BaseSaveInfo,
        paths: &AppPaths,
    ) -> Result<()> {
        let target_path = paths.game_save_slot_path(slot)?;
        let mut data = fs::read(&save.save_path)
            .with_context(|| format!("Failed to read save '{}'", save.save_path.display()))?;
        inject_into_bytes(&mut data, base_info)?;

        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory '{}'", parent.display()))?;
        }
        fs::write(&target_path, &data)
            .with_context(|| format!("Failed to write save slot '{}'", target_path.display()))?;
        Ok(())
    }

    pub fn create_save(
        &mut self,
        name: &str,
        group: &str,
        slot: u8,
        paths: &AppPaths,
    ) -> Result<()> {
        let name = name.trim();
        let group = group.trim();
        validate_segment(name, "save name")?;
        validate_segment(group, "group name")?;

        let source_path = paths.game_save_slot_path(slot)?;
        if !source_path.exists() {
            bail!(
                "Game save slot {slot} not found at '{}'",
                source_path.display()
            );
        }
        let meta = fs::metadata(&source_path)
            .with_context(|| format!("Failed to inspect '{}'", source_path.display()))?;
        if meta.len() != SAVE_LENGTH as u64 {
            bail!(
                "Game save slot {slot} has invalid size: expected {SAVE_LENGTH} bytes, got {}",
                meta.len()
            );
        }

        let target_dir = paths.custom_saves_dir().join(group);
        fs::create_dir_all(&target_dir)
            .with_context(|| format!("Failed to create group dir '{}'", target_dir.display()))?;

        let target_path = target_dir.join(format!("{name}.dat"));
        fs::copy(&source_path, &target_path).with_context(|| {
            format!(
                "Failed to copy '{}' to '{}'",
                source_path.display(),
                target_path.display()
            )
        })?;

        self.load_custom_saves(paths)?;
        Ok(())
    }

    pub fn import_from_zip(&mut self, archive_path: &Path, paths: &AppPaths) -> Result<usize> {
        if !archive_path.exists() {
            bail!("Archive '{}' does not exist", archive_path.display());
        }

        let group_name = archive_path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Imported");
        validate_segment(group_name, "archive group name")?;

        let file = File::open(archive_path)
            .with_context(|| format!("Failed to open archive '{}'", archive_path.display()))?;
        let mut archive = ZipArchive::new(file)
            .with_context(|| format!("Failed to read zip archive '{}'", archive_path.display()))?;

        let target_dir = paths.custom_saves_dir().join(group_name);
        fs::create_dir_all(&target_dir)
            .with_context(|| format!("Failed to create directory '{}'", target_dir.display()))?;

        let mut imported = 0usize;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.is_dir() || entry.size() != SAVE_LENGTH as u64 {
                continue;
            }
            let Some(file_name) = Path::new(entry.name()).file_name().map(|n| n.to_owned()) else {
                continue;
            };
            if file_name.is_empty() {
                continue;
            }

            // Read bounded bytes to guard against spoofed ZIP size headers.
            let mut buf = Vec::with_capacity(SAVE_LENGTH);
            entry
                .by_ref()
                .take((SAVE_LENGTH + 1) as u64)
                .read_to_end(&mut buf)?;
            if buf.len() != SAVE_LENGTH {
                continue;
            }

            let out_path = target_dir.join(file_name);
            fs::write(&out_path, &buf)
                .with_context(|| format!("Failed to write extracted save '{}'", out_path.display()))?;
            imported += 1;
        }

        self.load_custom_saves(paths)?;
        Ok(imported)
    }

    pub fn import_save_file(
        &mut self,
        file_path: &Path,
        target_group: Option<&str>,
        paths: &AppPaths,
    ) -> Result<CustomSaveInfo> {
        if !file_path.exists() {
            bail!("Save file '{}' does not exist", file_path.display());
        }
        let meta = fs::metadata(file_path)
            .with_context(|| format!("Failed to inspect '{}'", file_path.display()))?;
        if !meta.is_file() || meta.len() != SAVE_LENGTH as u64 {
            bail!(
                "Invalid save file '{}': expected {SAVE_LENGTH} bytes, got {}",
                file_path.display(),
                meta.len()
            );
        }
        let file_name = file_path
            .file_name()
            .filter(|n| !n.is_empty())
            .context("Save file has no valid filename")?;

        let (group_name, target_dir) = match target_group.map(str::trim) {
            Some(g) if !g.is_empty() && g != DEFAULT_GROUP => {
                validate_segment(g, "group name")?;
                (g.to_string(), paths.custom_saves_dir().join(g))
            }
            _ => (DEFAULT_GROUP.to_string(), paths.custom_saves_dir()),
        };

        fs::create_dir_all(&target_dir)
            .with_context(|| format!("Failed to create directory '{}'", target_dir.display()))?;

        let out_path = target_dir.join(file_name);
        if out_path != file_path {
            fs::copy(file_path, &out_path).with_context(|| {
                format!(
                    "Failed to copy '{}' to '{}'",
                    file_path.display(),
                    out_path.display()
                )
            })?;
        }

        self.load_custom_saves(paths)?;
        Ok(CustomSaveInfo {
            group: group_name,
            name: format_save_name(&out_path),
            save_path: out_path,
        })
    }

    pub fn rename_save(
        &mut self,
        save: &CustomSaveInfo,
        new_name: &str,
        paths: &AppPaths,
    ) -> Result<CustomSaveInfo> {
        let new_name = new_name.trim();
        validate_segment(new_name, "save name")?;

        let parent = save
            .save_path
            .parent()
            .context("Save file has no parent directory")?;
        let new_path = parent.join(format!("{new_name}.dat"));
        if new_path == save.save_path {
            return Ok(save.clone());
        }
        let case_only = save
            .save_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|cur| cur.eq_ignore_ascii_case(&format!("{new_name}.dat")));
        if new_path.exists() && !case_only {
            bail!("A save named '{new_name}' already exists in '{}'.", save.group);
        }

        fs::rename(&save.save_path, &new_path).with_context(|| {
            format!(
                "Failed to rename '{}' to '{}'",
                save.save_path.display(),
                new_path.display()
            )
        })?;
        self.load_custom_saves(paths)?;
        Ok(CustomSaveInfo {
            group: save.group.clone(),
            name: new_name.to_string(),
            save_path: new_path,
        })
    }

    pub fn rename_group(
        &mut self,
        old_group: &str,
        new_group: &str,
        paths: &AppPaths,
    ) -> Result<String> {
        if old_group == DEFAULT_GROUP {
            bail!("The '{DEFAULT_GROUP}' group cannot be renamed.");
        }
        let new_group = new_group.trim();
        validate_segment(new_group, "group name")?;

        let saves_dir = paths.custom_saves_dir();
        let old_dir = saves_dir.join(old_group);
        if !old_dir.is_dir() {
            bail!("Group '{old_group}' does not exist.");
        }
        let new_dir = saves_dir.join(new_group);
        if new_dir == old_dir {
            return Ok(old_group.to_string());
        }
        let case_only = old_group.eq_ignore_ascii_case(new_group);
        if new_dir.exists() && !case_only {
            bail!("A group named '{new_group}' already exists.");
        }

        fs::rename(&old_dir, &new_dir).with_context(|| {
            format!(
                "Failed to rename group '{}' to '{}'",
                old_dir.display(),
                new_dir.display()
            )
        })?;
        self.load_custom_saves(paths)?;
        Ok(new_group.to_string())
    }
}

fn format_save_name(path: &Path) -> String {
    let base = path
        .file_stem()
        .or_else(|| path.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    base.replace("_fog", "")
}

fn validate_segment(value: &str, label: &str) -> Result<()> {
    if value.is_empty() {
        bail!("Please enter a non-empty {label}.");
    }
    if value == "." || value == ".." || value.contains("..") {
        bail!("Invalid {label}: cannot contain '..'.");
    }
    if value.contains('/') || value.contains('\\') || value.contains(':') {
        bail!("Invalid {label}: cannot contain path separators or ':'.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save_info::{
        INFO_CONTROLS_LENGTH, INFO_CONTROLS_OFFSET, INFO_SETTINGS_LENGTH, INFO_SETTINGS_OFFSET,
        INFO_STEAM_ID_LENGTH, INFO_STEAM_ID_OFFSET, extract_from_bytes,
    };
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn temp_paths(tag: &str) -> AppPaths {
        let root = std::env::temp_dir().join(format!(
            "yasm_test_manager_{}_{}",
            std::process::id(),
            tag
        ));
        let _ = fs::remove_dir_all(&root);
        AppPaths {
            base_dir: root.join("app"),
            game_save_dir: root.join("game"),
        }
    }

    fn cleanup(paths: &AppPaths) {
        if let Some(root) = paths.base_dir.parent() {
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn scans_groups_strips_fog_and_sorts() {
        let paths = temp_paths("scan");
        let saves_dir = paths.custom_saves_dir();
        fs::create_dir_all(saves_dir.join("02_Desert")).unwrap();
        fs::create_dir_all(saves_dir.join("01_City")).unwrap();

        fs::write(saves_dir.join("RootSave_fog.dat"), vec![1u8; SAVE_LENGTH]).unwrap();
        fs::write(saves_dir.join("wrong_size.dat"), vec![1u8; 42]).unwrap();
        fs::write(
            saves_dir.join("01_City").join("02_B.dat"),
            vec![2u8; SAVE_LENGTH],
        )
        .unwrap();
        fs::write(
            saves_dir.join("01_City").join("01_A_fog.dat"),
            vec![3u8; SAVE_LENGTH],
        )
        .unwrap();
        fs::write(
            saves_dir.join("02_Desert").join("Boss.dat"),
            vec![4u8; SAVE_LENGTH],
        )
        .unwrap();

        let mut mgr = CustomSavesManager::new();
        mgr.load_custom_saves(&paths).unwrap();
        assert_eq!(mgr.saves_count(), 4);

        let groups = mgr.save_groups();
        let group_names: Vec<&str> = groups.iter().map(|(g, _)| g.as_str()).collect();
        assert_eq!(group_names, vec!["01_City", "02_Desert", DEFAULT_GROUP]);

        let city_names: Vec<&str> = groups[0].1.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(city_names, vec!["01_A", "02_B"]);
        assert_eq!(groups[2].1[0].name, "RootSave");

        cleanup(&paths);
    }

    #[test]
    fn creates_and_loads_save_with_injected_settings() {
        let paths = temp_paths("create_load");
        fs::create_dir_all(&paths.game_save_dir).unwrap();

        let slot0_bytes = vec![0x22u8; SAVE_LENGTH];
        fs::write(paths.game_save_slot_path(0).unwrap(), &slot0_bytes).unwrap();

        let mut base_bytes = vec![0x99u8; SAVE_LENGTH];
        base_bytes[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH]
            .copy_from_slice(&[1, 2, 3, 4]);
        let base_info = extract_from_bytes(&base_bytes).unwrap();

        let mut mgr = CustomSavesManager::new();
        mgr.create_save("01_Prologue", "Speedrun", 0, &paths).unwrap();
        assert_eq!(mgr.saves_count(), 1);

        let save = mgr.save_groups()[0].1[0].clone();
        assert_eq!(save.group, "Speedrun");
        assert_eq!(save.name, "01_Prologue");

        mgr.load_save(&save, 2, &base_info, &paths).unwrap();
        let written = fs::read(paths.game_save_slot_path(2).unwrap()).unwrap();
        assert_eq!(written.len(), SAVE_LENGTH);
        assert_eq!(
            &written[INFO_STEAM_ID_OFFSET..INFO_STEAM_ID_OFFSET + INFO_STEAM_ID_LENGTH],
            &[1, 2, 3, 4]
        );
        assert_eq!(
            &written[INFO_SETTINGS_OFFSET..INFO_SETTINGS_OFFSET + INFO_SETTINGS_LENGTH],
            &vec![0x99u8; INFO_SETTINGS_LENGTH][..]
        );
        assert_eq!(
            &written[INFO_CONTROLS_OFFSET..INFO_CONTROLS_OFFSET + INFO_CONTROLS_LENGTH],
            &vec![0x99u8; INFO_CONTROLS_LENGTH][..]
        );
        assert_eq!(written[0], 0x22);

        // Rejects invalid names/groups
        assert!(mgr.create_save("../evil", "Speedrun", 0, &paths).is_err());
        assert!(mgr.create_save("good", "a/b", 0, &paths).is_err());
        assert!(mgr.create_save("   ", "Speedrun", 0, &paths).is_err());

        cleanup(&paths);
    }

    #[test]
    fn imports_valid_zip_entries_and_prevents_zip_slip() {
        let paths = temp_paths("zip");
        fs::create_dir_all(&paths.base_dir).unwrap();
        let zip_path = paths.base_dir.join("MyPack.zip");

        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let opts = SimpleFileOptions::default();

            writer.start_file("nested/01_Start.dat", opts).unwrap();
            writer.write_all(&vec![0x55u8; SAVE_LENGTH]).unwrap();

            writer.start_file("../../escape_fog.dat", opts).unwrap();
            writer.write_all(&vec![0x66u8; SAVE_LENGTH]).unwrap();

            writer.start_file("readme.txt", opts).unwrap();
            writer.write_all(b"not a save").unwrap();

            writer.finish().unwrap();
        }

        let mut mgr = CustomSavesManager::new();
        let count = mgr.import_from_zip(&zip_path, &paths).unwrap();
        assert_eq!(count, 2);
        assert_eq!(mgr.saves_count(), 2);

        let group_dir = paths.custom_saves_dir().join("MyPack");
        assert!(group_dir.join("01_Start.dat").exists());
        assert!(group_dir.join("escape_fog.dat").exists());
        assert!(!paths.base_dir.join("escape_fog.dat").exists());

        cleanup(&paths);
    }

    #[test]
    fn renames_saves_and_groups() {
        let paths = temp_paths("rename");
        fs::create_dir_all(paths.custom_saves_dir().join("OldGroup")).unwrap();
        fs::write(
            paths.custom_saves_dir().join("OldGroup").join("Alpha.dat"),
            vec![0x11u8; SAVE_LENGTH],
        )
        .unwrap();

        let mut mgr = CustomSavesManager::new();
        mgr.load_custom_saves(&paths).unwrap();
        let save = mgr.save_groups()[0].1[0].clone();

        let renamed = mgr.rename_save(&save, "Beta", &paths).unwrap();
        assert_eq!(renamed.name, "Beta");
        assert!(paths.custom_saves_dir().join("OldGroup").join("Beta.dat").exists());
        assert!(!paths.custom_saves_dir().join("OldGroup").join("Alpha.dat").exists());

        assert!(mgr.rename_group(DEFAULT_GROUP, "X", &paths).is_err());
        let new_group = mgr.rename_group("OldGroup", "NewGroup", &paths).unwrap();
        assert_eq!(new_group, "NewGroup");
        assert!(paths.custom_saves_dir().join("NewGroup").join("Beta.dat").exists());
        assert!(!paths.custom_saves_dir().join("OldGroup").exists());

        cleanup(&paths);
    }

    #[test]
    fn imports_single_dat_save_file_into_default_or_named_group() {
        let paths = temp_paths("import_dat");
        fs::create_dir_all(&paths.base_dir).unwrap();
        let src_dat = paths.base_dir.join("Dropped_fog.dat");
        fs::write(&src_dat, vec![0x33u8; SAVE_LENGTH]).unwrap();
        let bad_dat = paths.base_dir.join("bad.dat");
        fs::write(&bad_dat, vec![0x33u8; 64]).unwrap();

        let mut mgr = CustomSavesManager::new();
        assert!(mgr.import_save_file(&bad_dat, None, &paths).is_err());

        let imported_default = mgr
            .import_save_file(&src_dat, Some(DEFAULT_GROUP), &paths)
            .unwrap();
        assert_eq!(imported_default.group, DEFAULT_GROUP);
        assert_eq!(imported_default.name, "Dropped");
        assert!(paths.custom_saves_dir().join("Dropped_fog.dat").exists());

        let imported_group = mgr
            .import_save_file(&src_dat, Some("Practice"), &paths)
            .unwrap();
        assert_eq!(imported_group.group, "Practice");
        assert!(
            paths
                .custom_saves_dir()
                .join("Practice")
                .join("Dropped_fog.dat")
                .exists()
        );
        assert_eq!(mgr.saves_count(), 2);

        cleanup(&paths);
    }
}
