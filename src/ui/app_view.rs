use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use gpui::prelude::*;
use gpui::{
    Context, CursorStyle, Entity, ExternalPaths, FontWeight, Pixels, SharedString, Window,
    WindowControlArea, div, px, size,
};

use crate::humanize::humanize_system_time;
use crate::options::{HOTKEY_KEYS, YasmOptions};
use crate::paths::AppPaths;
use crate::platform::{
    HotkeyConfig, HotkeyService, extract_hwnd, pick_folder, pick_zip_file, set_always_on_top,
    set_window_resizable,
};
use crate::save_editor::EditableSave;
use crate::save_info::{self, BaseSaveInfo, SAVE_LENGTH};
use crate::save_manager::{CustomSaveInfo, CustomSavesManager};

use super::editor_view::{EditorTarget, SaveEditorState, render_editor_tab};
use super::text_input::TextInput;
use super::{
    BG_CARD, BG_HEADER_BLUE, BG_HEADER_BLUE_HOVER, BG_LIST, BG_PANEL, BG_ROOT, BG_ROW_HOVER,
    BG_TAB_ACTIVE, BG_TAB_INACTIVE, BG_TOPBAR, BORDER_COLOR, ERROR_COLOR, INFO_COLOR,
    INFO_COLOR_SECONDARY, SUCCESS_COLOR, TEXT_MUTED, TEXT_PRIMARY, TITLE_COLOR, VALUE_COLOR,
    WARNING_COLOR, checkbox, colored_button, hsla_hex, menu_item_button, rgb_hex,
};

const COMPACT_HEIGHT: f32 = 28.0;
const LOADER_WIDTH: f32 = 450.0;
const EDITOR_WIDTH: f32 = 620.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainTab {
    SavesLoader,
    SaveEditor,
    SettingsImporter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusKind {
    Info,
    Success,
    Error,
}

#[derive(Clone)]
struct DraggedGroup(String);

struct DraggedGroupPreview(SharedString);

impl Render for DraggedGroupPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(7.0))
            .py(px(2.0))
            .rounded(px(2.0))
            .bg(rgb_hex(BG_TAB_ACTIVE))
            .border_1()
            .border_color(rgb_hex(INFO_COLOR))
            .text_size(px(11.5))
            .text_color(rgb_hex(TEXT_PRIMARY))
            .child(self.0.clone())
    }
}

#[derive(Clone, Debug)]
struct GameSlotEntry {
    slot: u8,
    file_name: String,
    modified_label: String,
    modified: Option<SystemTime>,
}

pub struct YasmApp {
    paths: AppPaths,
    options: YasmOptions,
    base_save_info: Option<BaseSaveInfo>,
    saves_manager: CustomSavesManager,
    game_slots: Vec<GameSlotEntry>,
    active_tab: MainTab,
    active_group: Option<String>,
    show_options: bool,
    show_key_picker: bool,
    create_save_open: bool,
    load_saves_open: bool,
    renaming_save: Option<CustomSaveInfo>,
    rename_save_input: Entity<TextInput>,
    renaming_group: Option<String>,
    rename_group_input: Entity<TextInput>,
    is_compacted: bool,
    expanded_height: Pixels,
    is_importing: bool,
    is_browsing_dir: bool,
    name_input: Entity<TextInput>,
    group_input: Entity<TextInput>,
    pub editor: SaveEditorState,
    status: (StatusKind, String),
    hwnd: Option<isize>,
    hotkey_service: Option<HotkeyService>,
}

impl YasmApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let options = YasmOptions::load_from_file(&AppPaths::default_system().options_path());
        let paths = AppPaths::for_options(&options);
        let game_slots = scan_game_slots(&paths);

        let mut base_save_info = match save_info::load_from_file(&paths.base_save_info_path()) {
            Ok(info) => info,
            Err(err) => {
                eprintln!("Failed to load BaseSaveInfo.json: {err:#}");
                None
            }
        };

        let mut auto_imported_slot: Option<u8> = None;
        if base_save_info.is_none()
            && let Some(newest) = game_slots
                .iter()
                .max_by_key(|entry| entry.modified.unwrap_or(SystemTime::UNIX_EPOCH))
            && let Ok(slot_path) = paths.game_save_slot_path(newest.slot)
            && let Ok(info) = save_info::extract_from_file(&slot_path)
            && save_info::save_to_file(&paths.base_save_info_path(), &info).is_ok()
        {
            auto_imported_slot = Some(newest.slot);
            base_save_info = Some(info);
        }

        let mut saves_manager = CustomSavesManager::new();
        let initial_status = match saves_manager.load_custom_saves(&paths) {
            Ok(()) => {
                if let Some(slot) = auto_imported_slot {
                    (
                        StatusKind::Success,
                        format!(
                            "Auto-imported settings from SlotData_{slot}.dat. Toggle: {}",
                            options.hotkey_display()
                        ),
                    )
                } else if base_save_info.is_some() {
                    (
                        StatusKind::Info,
                        format!("Ready. Toggle: {}", options.hotkey_display()),
                    )
                } else {
                    (
                        StatusKind::Info,
                        "Import settings from a valid save slot to enable loading.".to_string(),
                    )
                }
            }
            Err(err) => (StatusKind::Error, format!("Failed to scan saves: {err:#}")),
        };

        let active_tab = if base_save_info.is_some() || saves_manager.saves_count() > 0 {
            MainTab::SavesLoader
        } else {
            MainTab::SettingsImporter
        };

        let active_group = options
            .sort_groups(saves_manager.save_groups())
            .into_iter()
            .next()
            .map(|(g, _)| g);

        let hwnd = extract_hwnd(window);
        let hotkey_service = hwnd.map(|h| {
            set_always_on_top(h, options.always_on_top);
            set_window_resizable(h, options.allow_resize);
            HotkeyService::start(
                h,
                HotkeyConfig {
                    ctrl: options.shortcut_ctrl,
                    shift: options.shortcut_shift,
                    alt: options.shortcut_alt,
                    vk: options.resolved_vk(),
                },
            )
        });

        let name_input = cx.new(|cx| TextInput::new("e.g. 01. Prologue", 50, cx));
        let group_input = cx.new(|cx| TextInput::new("e.g. Any% [A]", 50, cx));
        let rename_save_input = cx.new(|cx| TextInput::new("New save name", 50, cx));
        let rename_group_input = cx.new(|cx| TextInput::new("New group name", 50, cx));
        let mut editor = SaveEditorState::new(cx);
        if let Some(first_slot) = game_slots
            .iter()
            .max_by_key(|entry| entry.modified.unwrap_or(SystemTime::UNIX_EPOCH))
            .map(|e| e.slot)
        {
            let _ = editor.load_target(EditorTarget::GameSlot(first_slot), &paths, cx);
        }

        Self {
            paths,
            options,
            base_save_info,
            saves_manager,
            game_slots,
            active_tab,
            active_group,
            show_options: false,
            show_key_picker: false,
            create_save_open: false,
            load_saves_open: true,
            renaming_save: None,
            rename_save_input,
            renaming_group: None,
            rename_group_input,
            is_compacted: false,
            expanded_height: px(580.0),
            is_importing: false,
            is_browsing_dir: false,
            name_input,
            group_input,
            editor,
            status: initial_status,
            hwnd,
            hotkey_service,
        }
    }

    fn switch_main_tab(&mut self, next: MainTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_tab == next {
            return;
        }
        self.active_tab = next;
        if !self.is_compacted {
            let cur = window.viewport_size();
            match next {
                MainTab::SaveEditor if cur.width < px(EDITOR_WIDTH) => {
                    window.resize(size(px(EDITOR_WIDTH), cur.height));
                }
                MainTab::SavesLoader | MainTab::SettingsImporter
                    if !self.options.allow_resize && cur.width > px(LOADER_WIDTH) =>
                {
                    window.resize(size(px(LOADER_WIDTH), cur.height));
                }
                _ => {}
            }
        }
        cx.notify();
    }

    pub fn mutate_editor(&mut self, f: impl FnOnce(&mut EditableSave), cx: &mut Context<Self>) {
        if let Some(save) = self.editor.save.as_mut() {
            f(save);
            self.editor.dirty = true;
            cx.notify();
        }
    }

    pub fn mutate_editor_and_sync_core(
        &mut self,
        f: impl FnOnce(&mut EditableSave),
        cx: &mut Context<Self>,
    ) {
        if let Some(save) = self.editor.save.as_mut() {
            f(save);
            self.editor.dirty = true;
            self.editor.sync_core_inputs(cx);
            cx.notify();
        }
    }

    pub fn set_editor_status(&mut self, ok: bool, msg: String, cx: &mut Context<Self>) {
        self.editor.last_msg = Some((ok, msg.clone()));
        self.set_status(
            if ok {
                StatusKind::Success
            } else {
                StatusKind::Error
            },
            msg,
            cx,
        );
    }

    pub fn open_editor_slot(&mut self, slot: u8, cx: &mut Context<Self>) {
        match self
            .editor
            .load_target(EditorTarget::GameSlot(slot), &self.paths, cx)
        {
            Ok(()) => self.set_status(StatusKind::Info, format!("Editing SlotData_{slot}.dat."), cx),
            Err(err) => self.set_status(StatusKind::Error, err, cx),
        }
    }

    fn open_editor_custom(
        &mut self,
        save: CustomSaveInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = save.name.clone();
        match self.editor.load_target(
            EditorTarget::CustomFile {
                name: save.name,
                path: save.save_path,
            },
            &self.paths,
            cx,
        ) {
            Ok(()) => {
                self.switch_main_tab(MainTab::SaveEditor, window, cx);
                self.set_status(StatusKind::Info, format!("Editing '{name}'."), cx);
            }
            Err(err) => self.set_status(StatusKind::Error, err, cx),
        }
    }

    pub fn save_editor_in_place(&mut self, cx: &mut Context<Self>) {
        match self.editor.save_in_place(&self.paths, cx) {
            Ok(msg) => {
                self.game_slots = scan_game_slots(&self.paths);
                self.set_status(StatusKind::Success, msg, cx);
            }
            Err(err) => self.set_status(StatusKind::Error, err, cx),
        }
    }

    pub fn save_editor_to_slot(&mut self, slot: u8, cx: &mut Context<Self>) {
        match self.editor.save_and_load_slot(
            slot,
            self.base_save_info.as_ref(),
            &self.paths,
            cx,
        ) {
            Ok(msg) => {
                self.game_slots = scan_game_slots(&self.paths);
                self.set_status(StatusKind::Success, msg, cx);
            }
            Err(err) => self.set_status(StatusKind::Error, err, cx),
        }
    }

    pub fn revert_editor(&mut self, cx: &mut Context<Self>) {
        let target = self.editor.target.clone();
        match self.editor.load_target(target.clone(), &self.paths, cx) {
            Ok(()) => self.set_status(
                StatusKind::Info,
                format!("Reverted '{}'.", target.label()),
                cx,
            ),
            Err(err) => self.set_status(StatusKind::Error, err, cx),
        }
    }

    fn start_browse_save_dir(&mut self, cx: &mut Context<Self>) {
        if self.is_browsing_dir {
            return;
        }
        self.is_browsing_dir = true;
        self.set_status(StatusKind::Info, "Select NieR: Automata save directory...", cx);

        cx.spawn(async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move { pick_folder() })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.is_browsing_dir = false;
                if let Some(dir) = picked {
                    let s = dir.to_string_lossy().to_string();
                    app.options.game_save_dir = Some(s.clone());
                    app.paths.game_save_dir = dir;
                    app.game_slots = scan_game_slots(&app.paths);
                    app.persist_options(cx);
                    app.set_status(
                        StatusKind::Success,
                        format!("Game save dir set to '{s}' ({} valid slot(s)).", app.game_slots.len()),
                        cx,
                    );
                } else {
                    app.set_status(StatusKind::Info, "Folder selection cancelled.", cx);
                }
            });
        })
        .detach();
    }

    fn reset_game_save_dir(&mut self, cx: &mut Context<Self>) {
        self.options.game_save_dir = None;
        self.paths.game_save_dir = crate::paths::default_game_save_dir();
        self.game_slots = scan_game_slots(&self.paths);
        self.persist_options(cx);
        let s = self.paths.game_save_dir.to_string_lossy().to_string();
        self.set_status(
            StatusKind::Info,
            format!("Auto-detected save dir: '{s}' ({} valid slot(s)).", self.game_slots.len()),
            cx,
        );
    }

    fn set_status(&mut self, kind: StatusKind, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.status = (kind, msg.into());
        cx.notify();
    }

    fn toggle_compact(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = window.viewport_size();
        if self.is_compacted {
            self.is_compacted = false;
            window.resize(size(current.width, self.expanded_height));
        } else {
            self.expanded_height = current.height.max(px(200.0));
            self.is_compacted = true;
            self.show_options = false;
            self.show_key_picker = false;
            window.resize(size(current.width, px(COMPACT_HEIGHT)));
        }
        cx.notify();
    }

    fn persist_options(&mut self, cx: &mut Context<Self>) {
        if let Err(err) = self.options.save_to_file(&self.paths.options_path()) {
            self.set_status(StatusKind::Error, format!("Failed to save options: {err:#}"), cx);
        }
    }

    fn sync_hotkey(&mut self, cx: &mut Context<Self>) {
        if let Some(svc) = &self.hotkey_service {
            svc.update(HotkeyConfig {
                ctrl: self.options.shortcut_ctrl,
                shift: self.options.shortcut_shift,
                alt: self.options.shortcut_alt,
                vk: self.options.resolved_vk(),
            });
        }
        self.persist_options(cx);
        let display = self.options.hotkey_display();
        self.set_status(StatusKind::Info, format!("Toggle shortcut set to {display}."), cx);
    }

    fn ordered_groups(&self) -> Vec<(String, Vec<CustomSaveInfo>)> {
        self.options.sort_groups(self.saves_manager.save_groups())
    }

    fn move_active_group(&mut self, delta: isize, cx: &mut Context<Self>) {
        let groups = self.ordered_groups();
        if groups.len() < 2 {
            return;
        }
        let current_order: Vec<String> = groups.iter().map(|(g, _)| g.clone()).collect();
        let Some(active) = self
            .active_group
            .clone()
            .or_else(|| current_order.first().cloned())
        else {
            return;
        };
        if self.options.move_group(&current_order, &active, delta) {
            self.active_group = Some(active.clone());
            self.persist_options(cx);
            self.set_status(StatusKind::Info, format!("Moved category '{active}'."), cx);
        }
    }

    fn reorder_group_to(&mut self, from_group: &str, to_group: &str, cx: &mut Context<Self>) {
        let current_order: Vec<String> = self
            .ordered_groups()
            .into_iter()
            .map(|(g, _)| g)
            .collect();
        if self
            .options
            .move_group_to(&current_order, from_group, to_group)
        {
            self.active_group = Some(from_group.to_string());
            self.persist_options(cx);
            self.set_status(
                StatusKind::Info,
                format!("Moved category '{from_group}'."),
                cx,
            );
        }
    }

    fn start_rename_save(&mut self, save: CustomSaveInfo, cx: &mut Context<Self>) {
        let current = save.name.clone();
        self.renaming_save = Some(save);
        self.renaming_group = None;
        self.rename_save_input
            .update(cx, |input, cx| input.set_value(current, cx));
        cx.notify();
    }

    fn commit_rename_save(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.renaming_save.clone() else {
            return;
        };
        let new_name = self.rename_save_input.read(cx).value();
        match self.saves_manager.rename_save(&target, &new_name, &self.paths) {
            Ok(updated) => {
                if let EditorTarget::CustomFile { path, .. } = &self.editor.target
                    && *path == target.save_path
                {
                    self.editor.target = EditorTarget::CustomFile {
                        name: updated.name.clone(),
                        path: updated.save_path.clone(),
                    };
                }
                self.renaming_save = None;
                self.set_status(
                    StatusKind::Success,
                    format!("Renamed '{}' → '{}'.", target.name, updated.name),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(StatusKind::Error, format!("{err:#}"), cx);
            }
        }
    }

    fn start_rename_group(&mut self, group_name: String, cx: &mut Context<Self>) {
        if group_name == crate::save_manager::DEFAULT_GROUP {
            self.set_status(
                StatusKind::Error,
                format!("The '{}' group cannot be renamed.", crate::save_manager::DEFAULT_GROUP),
                cx,
            );
            return;
        }
        self.renaming_save = None;
        self.rename_group_input
            .update(cx, |input, cx| input.set_value(group_name.clone(), cx));
        self.renaming_group = Some(group_name);
        cx.notify();
    }

    fn commit_rename_group(&mut self, cx: &mut Context<Self>) {
        let Some(old_group) = self.renaming_group.clone() else {
            return;
        };
        let new_group = self.rename_group_input.read(cx).value();
        match self
            .saves_manager
            .rename_group(&old_group, &new_group, &self.paths)
        {
            Ok(renamed) => {
                self.options.rename_group(&old_group, &renamed);
                self.persist_options(cx);
                if self.active_group.as_deref() == Some(old_group.as_str()) {
                    self.active_group = Some(renamed.clone());
                }
                // Update editor target path if it lived in the renamed group
                let old_dir = self.paths.custom_saves_dir().join(&old_group);
                let new_dir = self.paths.custom_saves_dir().join(&renamed);
                if let EditorTarget::CustomFile { name, path } = &self.editor.target
                    && let Ok(rel) = path.strip_prefix(&old_dir)
                {
                    self.editor.target = EditorTarget::CustomFile {
                        name: name.clone(),
                        path: new_dir.join(rel),
                    };
                }
                self.renaming_group = None;
                self.set_status(
                    StatusKind::Success,
                    format!("Renamed group '{old_group}' → '{renamed}'."),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(StatusKind::Error, format!("{err:#}"), cx);
            }
        }
    }

    fn sync_active_group(&mut self) {
        let groups = self.ordered_groups();
        let still_exists = self
            .active_group
            .as_ref()
            .is_some_and(|g| groups.iter().any(|(name, _)| name == g));
        if !still_exists {
            self.active_group = groups.into_iter().next().map(|(g, _)| g);
        }
    }

    fn refresh_saves(&mut self, cx: &mut Context<Self>) {
        match self.saves_manager.load_custom_saves(&self.paths) {
            Ok(()) => {
                self.sync_active_group();
                let count = self.saves_manager.saves_count();
                self.set_status(StatusKind::Info, format!("Loaded {count} save(s)."), cx);
            }
            Err(err) => {
                self.set_status(StatusKind::Error, format!("Failed to refresh saves: {err:#}"), cx);
            }
        }
    }

    fn refresh_game_slots(&mut self, cx: &mut Context<Self>) {
        self.game_slots = scan_game_slots(&self.paths);
        let n = self.game_slots.len();
        self.set_status(StatusKind::Info, format!("Detected {n} valid save slot(s)."), cx);
    }

    fn import_base_settings(&mut self, slot: u8, cx: &mut Context<Self>) {
        let path = match self.paths.game_save_slot_path(slot) {
            Ok(p) => p,
            Err(err) => {
                self.set_status(StatusKind::Error, format!("{err:#}"), cx);
                return;
            }
        };
        match save_info::extract_from_file(&path) {
            Ok(info) => {
                if let Err(err) = save_info::save_to_file(&self.paths.base_save_info_path(), &info) {
                    self.set_status(
                        StatusKind::Error,
                        format!("Failed to write BaseSaveInfo.json: {err:#}"),
                        cx,
                    );
                    return;
                }
                self.base_save_info = Some(info);
                self.active_tab = MainTab::SavesLoader;
                self.set_status(
                    StatusKind::Success,
                    format!("Imported settings from SlotData_{slot}.dat."),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(
                    StatusKind::Error,
                    format!("Failed to import SlotData_{slot}.dat: {err:#}"),
                    cx,
                );
            }
        }
    }

    fn load_custom_save(&mut self, save: CustomSaveInfo, slot: u8, cx: &mut Context<Self>) {
        let Some(base_info) = self.base_save_info.as_ref() else {
            self.set_status(
                StatusKind::Error,
                "Import your base settings first in Settings Importer.",
                cx,
            );
            return;
        };
        match self
            .saves_manager
            .load_save(&save, slot, base_info, &self.paths)
        {
            Ok(()) => {
                self.game_slots = scan_game_slots(&self.paths);
                self.set_status(
                    StatusKind::Success,
                    format!("Loaded '{}' → Slot {slot}.", save.name),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(
                    StatusKind::Error,
                    format!("Failed to load '{}' → Slot {slot}: {err:#}", save.name),
                    cx,
                );
            }
        }
    }

    fn create_save_from_slot(&mut self, slot: u8, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value();
        let group = self.group_input.read(cx).value();
        match self
            .saves_manager
            .create_save(&name, &group, slot, &self.paths)
        {
            Ok(()) => {
                let trimmed_group = group.trim().to_string();
                let trimmed_name = name.trim().to_string();
                self.active_group = Some(trimmed_group.clone());
                self.name_input.update(cx, |input, cx| input.clear(cx));
                self.set_status(
                    StatusKind::Success,
                    format!("Created '{trimmed_name}' in '{trimmed_group}' from Slot {slot}."),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(
                    StatusKind::Error,
                    format!("Failed to create save: {err:#}"),
                    cx,
                );
            }
        }
    }

    fn import_dropped_paths(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut imported_count = 0usize;
        let mut errors: Vec<String> = Vec::new();
        let mut last_group: Option<String> = None;
        let active_group = self.active_group.clone();

        for path in dropped.paths() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase());
            match ext.as_deref() {
                Some("zip") => match self.saves_manager.import_from_zip(path, &self.paths) {
                    Ok(count) => {
                        imported_count += count;
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            last_group = Some(stem.to_string());
                        }
                    }
                    Err(err) => errors.push(format!("{err:#}")),
                },
                Some("dat") => {
                    match self
                        .saves_manager
                        .import_save_file(path, active_group.as_deref(), &self.paths)
                    {
                        Ok(info) => {
                            imported_count += 1;
                            last_group = Some(info.group);
                        }
                        Err(err) => errors.push(format!("{err:#}")),
                    }
                }
                _ => {}
            }
        }

        if imported_count > 0 {
            if let Some(g) = last_group {
                self.active_group = Some(g);
            }
            self.sync_active_group();
            self.switch_main_tab(MainTab::SavesLoader, window, cx);
            let msg = if errors.is_empty() {
                format!("Imported {imported_count} save(s) via drag & drop.")
            } else {
                format!(
                    "Imported {imported_count} save(s); {} failed.",
                    errors.len()
                )
            };
            self.set_status(StatusKind::Success, msg, cx);
        } else if let Some(first_err) = errors.into_iter().next() {
            self.set_status(StatusKind::Error, first_err, cx);
        } else {
            self.set_status(
                StatusKind::Info,
                "Drop valid .zip archives or 235,980-byte .dat save files to import.",
                cx,
            );
        }
    }

    fn start_zip_import(&mut self, cx: &mut Context<Self>) {
        if self.is_importing {
            return;
        }
        self.is_importing = true;
        self.set_status(StatusKind::Info, "Select a .zip archive...", cx);

        let paths = self.paths.clone();
        cx.spawn(async move |this, cx| {
            let result: Option<(PathBuf, anyhow::Result<usize>)> = cx
                .background_executor()
                .spawn(async move {
                    let archive = pick_zip_file()?;
                    let mut temp_mgr = CustomSavesManager::new();
                    let res = temp_mgr.import_from_zip(&archive, &paths);
                    Some((archive, res))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.is_importing = false;
                match result {
                    None => {
                        app.set_status(StatusKind::Info, "Archive import cancelled.", cx);
                    }
                    Some((archive, Ok(count))) => {
                        let _ = app.saves_manager.load_custom_saves(&app.paths);
                        if let Some(stem) = archive.file_stem().and_then(|s| s.to_str()) {
                            app.active_group = Some(stem.to_string());
                        }
                        app.sync_active_group();
                        let file_name = archive
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        app.set_status(
                            StatusKind::Success,
                            format!("Imported {count} save(s) from '{file_name}'."),
                            cx,
                        );
                    }
                    Some((_, Err(err))) => {
                        app.set_status(
                            StatusKind::Error,
                            format!("Archive import failed: {err:#}"),
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }

    fn render_top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let hotkey_text = self.options.hotkey_display();
        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(26.0))
            .gap(px(4.0))
            .px(px(6.0))
            .bg(rgb_hex(BG_TOPBAR))
            .when(!self.is_compacted, |el| {
                el.border_b_1().border_color(rgb_hex(BORDER_COLOR))
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .id("btn-compact")
                            .w(px(18.0))
                            .h(px(18.0))
                            .rounded(px(2.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.0))
                            .text_color(rgb_hex(TEXT_PRIMARY))
                            .cursor(CursorStyle::PointingHand)
                            .hover(|s| s.bg(rgb_hex(BG_HEADER_BLUE_HOVER)))
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.toggle_compact(window, cx);
                            }))
                            .child(if self.is_compacted { "▶" } else { "▼" }),
                    )
                    .when(!self.is_compacted, |el| {
                        el.child(menu_item_button("btn-quit", "Quit", false, {
                            let entity = cx.entity();
                            move |_, _, cx| {
                                entity.update(cx, |app, _| {
                                    let _ = app.options.save_to_file(&app.paths.options_path());
                                });
                                cx.quit();
                            }
                        }))
                        .child(menu_item_button(
                            "btn-options",
                            "Options",
                            self.show_options,
                            cx.listener(|app, _, _, cx| {
                                app.show_options = !app.show_options;
                                if !app.show_options {
                                    app.show_key_picker = false;
                                }
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .child(
                div()
                    .id("titlebar-drag-area")
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .flex_1()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .pl(px(8.0))
                    .pr(px(4.0))
                    .h_full()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb_hex(TEXT_MUTED))
                            .child("YASM"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(hsla_hex(TEXT_MUTED, 0.8))
                            .child(hotkey_text),
                    ),
            )
    }

    fn render_options_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current_key = self.options.resolved_hotkey().name;
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(8.0))
            .mx(px(8.0))
            .mt(px(4.0))
            .rounded(px(3.0))
            .bg(rgb_hex(BG_PANEL))
            .border_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb_hex(TEXT_MUTED))
                    .child("GENERAL"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(14.0))
                    .child(checkbox(
                        "chk-always-on-top",
                        "Always on Top",
                        self.options.always_on_top,
                        cx.listener(|app, _, _, cx| {
                            app.options.always_on_top = !app.options.always_on_top;
                            if let Some(h) = app.hwnd {
                                set_always_on_top(h, app.options.always_on_top);
                            }
                            app.persist_options(cx);
                            cx.notify();
                        }),
                    ))
                    .child(checkbox(
                        "chk-allow-resize",
                        "Allow Resize",
                        self.options.allow_resize,
                        cx.listener(|app, _, _, cx| {
                            app.options.allow_resize = !app.options.allow_resize;
                            if let Some(h) = app.hwnd {
                                set_window_resizable(h, app.options.allow_resize);
                            }
                            app.persist_options(cx);
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .pt(px(5.0))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb_hex(TEXT_MUTED))
                    .child("TOGGLE SHORTCUT"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(checkbox(
                        "chk-ctrl",
                        "Ctrl",
                        self.options.shortcut_ctrl,
                        cx.listener(|app, _, _, cx| {
                            app.options.shortcut_ctrl = !app.options.shortcut_ctrl;
                            app.sync_hotkey(cx);
                        }),
                    ))
                    .child(checkbox(
                        "chk-shift",
                        "Shift",
                        self.options.shortcut_shift,
                        cx.listener(|app, _, _, cx| {
                            app.options.shortcut_shift = !app.options.shortcut_shift;
                            app.sync_hotkey(cx);
                        }),
                    ))
                    .child(checkbox(
                        "chk-alt",
                        "Alt",
                        self.options.shortcut_alt,
                        cx.listener(|app, _, _, cx| {
                            app.options.shortcut_alt = !app.options.shortcut_alt;
                            app.sync_hotkey(cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb_hex(TEXT_MUTED))
                                    .child("Key:"),
                            )
                            .child(colored_button(
                                "btn-key-picker",
                                format!("{current_key} ▾"),
                                0x4a5568,
                                false,
                                cx.listener(|app, _, _, cx| {
                                    app.show_key_picker = !app.show_key_picker;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .when(self.show_key_picker, |el| {
                el.child(
                    div()
                        .id("hotkey-key-list")
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(3.0))
                        .max_h(px(100.0))
                        .overflow_y_scroll()
                        .p(px(4.0))
                        .rounded(px(3.0))
                        .bg(rgb_hex(BG_LIST))
                        .border_1()
                        .border_color(rgb_hex(BORDER_COLOR))
                        .children(HOTKEY_KEYS.iter().enumerate().map(|(idx, hk)| {
                            let is_selected = hk.name == current_key;
                            let key_name = hk.name;
                            div()
                                .id(("hk-item", idx))
                                .px(px(5.0))
                                .py(px(1.5))
                                .rounded(px(2.0))
                                .cursor(CursorStyle::PointingHand)
                                .text_size(px(11.0))
                                .bg(if is_selected {
                                    rgb_hex(INFO_COLOR)
                                } else {
                                    rgb_hex(BG_CARD)
                                })
                                .text_color(rgb_hex(TEXT_PRIMARY))
                                .hover(|s| s.bg(rgb_hex(0x3a4254)))
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    app.options.shortcut_key = key_name.to_string();
                                    app.show_key_picker = false;
                                    app.sync_hotkey(cx);
                                }))
                                .child(key_name)
                        })),
                )
            })
    }

    fn render_main_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .gap(px(3.0))
            .px(px(8.0))
            .pt(px(2.0))
            .border_b_1()
            .border_color(rgb_hex(BG_TAB_ACTIVE))
            .child(self.tab_button(
                "tab-loader",
                "Saves Loader",
                self.active_tab == MainTab::SavesLoader,
                cx.listener(|app, _, window, cx| {
                    app.switch_main_tab(MainTab::SavesLoader, window, cx);
                }),
            ))
            .child(self.tab_button(
                "tab-editor",
                "Save Editor",
                self.active_tab == MainTab::SaveEditor,
                cx.listener(|app, _, window, cx| {
                    app.switch_main_tab(MainTab::SaveEditor, window, cx);
                }),
            ))
            .child(self.tab_button(
                "tab-importer",
                "Settings Importer",
                self.active_tab == MainTab::SettingsImporter,
                cx.listener(|app, _, window, cx| {
                    app.switch_main_tab(MainTab::SettingsImporter, window, cx);
                }),
            ))
    }

    fn tab_button(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(8.0))
            .py(px(2.5))
            .rounded_t(px(3.0))
            .bg(if active {
                rgb_hex(BG_TAB_ACTIVE)
            } else {
                rgb_hex(BG_TAB_INACTIVE)
            })
            .text_size(px(12.0))
            .text_color(if active {
                rgb_hex(TEXT_PRIMARY)
            } else {
                rgb_hex(TEXT_MUTED)
            })
            .cursor(CursorStyle::PointingHand)
            .hover(|s| s.bg(rgb_hex(BG_HEADER_BLUE_HOVER)).text_color(rgb_hex(TEXT_PRIMARY)))
            .on_click(on_click)
            .child(label)
    }

    fn render_importer_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let save_dir_str = self.paths.game_save_dir.to_string_lossy().to_string();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(6.0))
            .p(px(8.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb_hex(TEXT_PRIMARY))
                    .child("Import your Steam ID, game settings, and controls from a valid NieR: Automata save."),
            )
            .child(
                div()
                    .px(px(7.0))
                    .py(px(4.0))
                    .rounded(px(2.0))
                    .bg(hsla_hex(WARNING_COLOR, 0.1))
                    .border_1()
                    .border_color(hsla_hex(WARNING_COLOR, 0.4))
                    .text_size(px(11.5))
                    .text_color(rgb_hex(WARNING_COLOR))
                    .child("Re-import after changing in-game settings or controls."),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(px(11.0))
                            .text_color(rgb_hex(TEXT_MUTED))
                            .child(save_dir_str),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(4.0))
                            .child(colored_button(
                                "btn-browse-dir",
                                "Browse",
                                TITLE_COLOR,
                                self.is_browsing_dir,
                                cx.listener(|app, _, _, cx| app.start_browse_save_dir(cx)),
                            ))
                            .child(colored_button(
                                "btn-auto-dir",
                                "Auto",
                                0x4a5568,
                                false,
                                cx.listener(|app, _, _, cx| app.reset_game_save_dir(cx)),
                            ))
                            .child(colored_button(
                                "btn-refresh-slots",
                                "Refresh",
                                INFO_COLOR,
                                false,
                                cx.listener(|app, _, _, cx| app.refresh_game_slots(cx)),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .p(px(5.0))
                    .rounded(px(2.0))
                    .bg(rgb_hex(BG_LIST))
                    .border_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .when(self.game_slots.is_empty(), |el| {
                        el.child(
                            div()
                                .p(px(6.0))
                                .text_size(px(12.0))
                                .text_color(rgb_hex(TEXT_MUTED))
                                .child("No valid 235,980-byte SlotData_*.dat files found."),
                        )
                    })
                    .children(self.game_slots.iter().map(|entry| {
                        let slot = entry.slot;
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(3.0))
                            .py(px(3.0))
                            .rounded(px(2.0))
                            .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                            .child(colored_button(
                                ("btn-import-slot", slot as usize),
                                "Import",
                                TITLE_COLOR,
                                false,
                                cx.listener(move |app, _, _, cx| app.import_base_settings(slot, cx)),
                            ))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb_hex(INFO_COLOR))
                                    .child(entry.file_name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb_hex(VALUE_COLOR))
                                    .child(format!("({})", entry.modified_label)),
                            )
                    })),
            )
    }

    fn render_loader_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let has_base = self.base_save_info.is_some();
        let saves_count = self.saves_manager.saves_count();
        let groups = self.ordered_groups();
        let active_group_name = self
            .active_group
            .clone()
            .or_else(|| groups.first().map(|(g, _)| g.clone()));
        let active_group_idx = active_group_name
            .as_ref()
            .and_then(|name| groups.iter().position(|(g, _)| g == name));
        let can_move_left = active_group_idx.is_some_and(|idx| idx > 0);
        let can_move_right = active_group_idx.is_some_and(|idx| idx + 1 < groups.len());
        let active_saves: Vec<CustomSaveInfo> = active_group_name
            .as_ref()
            .and_then(|name| groups.iter().find(|(g, _)| g == name))
            .map(|(_, list)| list.clone())
            .unwrap_or_default();

        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(5.0))
            .p(px(8.0))
            .overflow_hidden()
            .when(!has_base, |el| {
                el.child(
                    div()
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(2.0))
                        .bg(hsla_hex(WARNING_COLOR, 0.1))
                        .border_1()
                        .border_color(hsla_hex(WARNING_COLOR, 0.4))
                        .text_size(px(11.5))
                        .text_color(rgb_hex(WARNING_COLOR))
                        .child("No base settings imported yet — import a save in Settings Importer before loading slots."),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(4.0))
                    .text_size(px(12.0))
                    .child(div().text_color(rgb_hex(INFO_COLOR)).child("There are"))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb_hex(VALUE_COLOR))
                            .child(format!("{saves_count}")),
                    )
                    .child(div().text_color(rgb_hex(INFO_COLOR)).child("saves available.")),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(5.0))
                    .child(colored_button(
                        "btn-refresh-saves",
                        "Refresh Saves",
                        INFO_COLOR,
                        false,
                        cx.listener(|app, _, _, cx| app.refresh_saves(cx)),
                    ))
                    .child(colored_button(
                        "btn-import-zip",
                        if self.is_importing {
                            "Importing..."
                        } else {
                            "Import from zip"
                        },
                        TITLE_COLOR,
                        self.is_importing,
                        cx.listener(|app, _, _, cx| app.start_zip_import(cx)),
                    )),
            )
            // Collapsible: Create Save
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("hdr-create-save")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .px(px(6.0))
                            .py(px(2.5))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_HEADER_BLUE))
                            .cursor(CursorStyle::PointingHand)
                            .hover(|s| s.bg(rgb_hex(BG_HEADER_BLUE_HOVER)))
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.create_save_open = !app.create_save_open;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                    .child(if self.create_save_open { "▼" } else { "▶" }),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                    .child("Create Save"),
                            ),
                    )
                    .when(self.create_save_open, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .p(px(6.0))
                                .bg(rgb_hex(BG_PANEL))
                                .border_1()
                                .border_t_0()
                                .border_color(rgb_hex(BORDER_COLOR))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .w(px(42.0))
                                                .text_size(px(12.0))
                                                .text_color(rgb_hex(TEXT_MUTED))
                                                .child("Name"),
                                        )
                                        .child(div().flex_1().child(self.name_input.clone())),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .w(px(42.0))
                                                .text_size(px(12.0))
                                                .text_color(rgb_hex(TEXT_MUTED))
                                                .child("Group"),
                                        )
                                        .child(div().flex_1().child(self.group_input.clone())),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(5.0))
                                        .pt(px(2.0))
                                        .child(colored_button(
                                            "btn-create-0",
                                            "Create from Slot 0",
                                            INFO_COLOR_SECONDARY,
                                            false,
                                            cx.listener(|app, _, _, cx| {
                                                app.create_save_from_slot(0, cx)
                                            }),
                                        ))
                                        .child(colored_button(
                                            "btn-create-1",
                                            "Create from Slot 1",
                                            WARNING_COLOR,
                                            false,
                                            cx.listener(|app, _, _, cx| {
                                                app.create_save_from_slot(1, cx)
                                            }),
                                        ))
                                        .child(colored_button(
                                            "btn-create-2",
                                            "Create from Slot 2",
                                            VALUE_COLOR,
                                            false,
                                            cx.listener(|app, _, _, cx| {
                                                app.create_save_from_slot(2, cx)
                                            }),
                                        )),
                                ),
                        )
                    }),
            )
            // Collapsible: Load Saves
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(120.0))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_HEADER_BLUE))
                            .child(
                                div()
                                    .id("hdr-load-saves")
                                    .flex()
                                    .flex_1()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(5.0))
                                    .px(px(6.0))
                                    .py(px(2.5))
                                    .cursor(CursorStyle::PointingHand)
                                    .hover(|s| s.bg(rgb_hex(BG_HEADER_BLUE_HOVER)))
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.load_saves_open = !app.load_saves_open;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(10.0))
                                            .text_color(rgb_hex(TEXT_PRIMARY))
                                            .child(if self.load_saves_open { "▼" } else { "▶" }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(rgb_hex(TEXT_PRIMARY))
                                            .child("Load Saves"),
                                    ),
                            )
                            .when(self.load_saves_open && active_group_name.is_some(), |el| {
                                let grp_for_rename = active_group_name.clone();
                                let can_rename_group = grp_for_rename
                                    .as_deref()
                                    .is_some_and(|g| g != crate::save_manager::DEFAULT_GROUP);
                                el.child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(2.0))
                                        .pr(px(4.0))
                                        .when(can_rename_group, |r| {
                                            let g = grp_for_rename.clone().unwrap();
                                            r.child(
                                                div()
                                                    .id("btn-group-rename")
                                                    .px(px(5.0))
                                                    .py(px(1.0))
                                                    .rounded(px(2.0))
                                                    .text_size(px(10.5))
                                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                                    .cursor(CursorStyle::PointingHand)
                                                    .hover(|s| {
                                                        s.bg(rgb_hex(BG_HEADER_BLUE_HOVER))
                                                    })
                                                    .on_click(cx.listener(move |app, _, _, cx| {
                                                        app.start_rename_group(g.clone(), cx);
                                                    }))
                                                    .child("Rename"),
                                            )
                                        })
                                        .when(groups.len() > 1, |r| {
                                            r.child(
                                                div()
                                                    .id("btn-group-left")
                                                    .px(px(4.0))
                                                    .py(px(1.0))
                                                    .rounded(px(2.0))
                                                    .text_size(px(10.0))
                                                    .text_color(if can_move_left {
                                                        rgb_hex(TEXT_PRIMARY)
                                                    } else {
                                                        hsla_hex(TEXT_MUTED, 0.4).into()
                                                    })
                                                    .when(can_move_left, |b| {
                                                        b.cursor(CursorStyle::PointingHand)
                                                            .hover(|s| {
                                                                s.bg(rgb_hex(BG_HEADER_BLUE_HOVER))
                                                            })
                                                            .on_click(cx.listener(|app, _, _, cx| {
                                                                app.move_active_group(-1, cx);
                                                            }))
                                                    })
                                                    .child("◀"),
                                            )
                                            .child(
                                                div()
                                                    .id("btn-group-right")
                                                    .px(px(4.0))
                                                    .py(px(1.0))
                                                    .rounded(px(2.0))
                                                    .text_size(px(10.0))
                                                    .text_color(if can_move_right {
                                                        rgb_hex(TEXT_PRIMARY)
                                                    } else {
                                                        hsla_hex(TEXT_MUTED, 0.4).into()
                                                    })
                                                    .when(can_move_right, |b| {
                                                        b.cursor(CursorStyle::PointingHand)
                                                            .hover(|s| {
                                                                s.bg(rgb_hex(BG_HEADER_BLUE_HOVER))
                                                            })
                                                            .on_click(cx.listener(|app, _, _, cx| {
                                                                app.move_active_group(1, cx);
                                                            }))
                                                    })
                                                    .child("▶"),
                                            )
                                        }),
                                )
                            }),
                    )
                    .when(self.load_saves_open, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .overflow_hidden()
                                .pt(px(4.0))
                                .when(groups.is_empty(), |inner| {
                                    inner.child(
                                        div()
                                            .p(px(10.0))
                                            .text_size(px(12.0))
                                            .text_color(rgb_hex(TEXT_MUTED))
                                            .child("No saves available, start by creating or importing one."),
                                    )
                                })
                                .when(!groups.is_empty(), |inner| {
                                    inner
                                        .child(
                                            div()
                                                .id("group-tabs")
                                                .flex()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap(px(3.0))
                                                .pb(px(3.0))
                                                .children(groups.iter().enumerate().map(
                                                    |(idx, (group_name, _))| {
                                                        let selected = active_group_name
                                                            .as_deref()
                                                            == Some(group_name.as_str());
                                                        let target = group_name.clone();
                                                        let drop_target = group_name.clone();
                                                        let drag_payload =
                                                            DraggedGroup(group_name.clone());
                                                        div()
                                                            .id(("group-tab", idx))
                                                            .px(px(7.0))
                                                            .py(px(2.0))
                                                            .rounded(px(2.0))
                                                            .border_1()
                                                            .border_color(if selected {
                                                                rgb_hex(BG_TAB_ACTIVE)
                                                            } else {
                                                                rgb_hex(BG_TAB_INACTIVE)
                                                            })
                                                            .text_size(px(11.5))
                                                            .whitespace_nowrap()
                                                            .bg(if selected {
                                                                rgb_hex(BG_TAB_ACTIVE)
                                                            } else {
                                                                rgb_hex(BG_TAB_INACTIVE)
                                                            })
                                                            .text_color(if selected {
                                                                rgb_hex(TEXT_PRIMARY)
                                                            } else {
                                                                rgb_hex(TEXT_MUTED)
                                                            })
                                                            .cursor(CursorStyle::PointingHand)
                                                            .hover(|s| {
                                                                s.bg(rgb_hex(BG_HEADER_BLUE_HOVER))
                                                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                                            })
                                                            .on_click(cx.listener(
                                                                move |app, _, _, cx| {
                                                                    app.active_group =
                                                                        Some(target.clone());
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .on_drag(
                                                                drag_payload,
                                                                |dragged, _, _, cx| {
                                                                    cx.new(|_| {
                                                                        DraggedGroupPreview(
                                                                            dragged.0.clone().into(),
                                                                        )
                                                                    })
                                                                },
                                                            )
                                                            .drag_over::<DraggedGroup>(
                                                                |style, _, _, _| {
                                                                    style
                                                                        .bg(rgb_hex(
                                                                            BG_HEADER_BLUE_HOVER,
                                                                        ))
                                                                        .border_1()
                                                                        .border_color(rgb_hex(
                                                                            WARNING_COLOR,
                                                                        ))
                                                                },
                                                            )
                                                            .on_drop(cx.listener(
                                                                move |app,
                                                                      dragged: &DraggedGroup,
                                                                      _,
                                                                      cx| {
                                                                    app.reorder_group_to(
                                                                        &dragged.0,
                                                                        &drop_target,
                                                                        cx,
                                                                    );
                                                                },
                                                            ))
                                                            .child(group_name.clone())
                                                    },
                                                )),
                                        )
                                        .when(self.renaming_group.is_some(), |r| {
                                            r.child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(4.0))
                                                    .pb(px(4.0))
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(rgb_hex(TEXT_MUTED))
                                                            .child("Group:"),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .child(self.rename_group_input.clone()),
                                                    )
                                                    .child(colored_button(
                                                        "btn-grp-ren-ok",
                                                        "OK",
                                                        SUCCESS_COLOR,
                                                        false,
                                                        cx.listener(|app, _, _, cx| {
                                                            app.commit_rename_group(cx)
                                                        }),
                                                    ))
                                                    .child(colored_button(
                                                        "btn-grp-ren-cancel",
                                                        "Cancel",
                                                        0x4a5568,
                                                        false,
                                                        cx.listener(|app, _, _, cx| {
                                                            app.renaming_group = None;
                                                            cx.notify();
                                                        }),
                                                    )),
                                            )
                                        })
                                        .child(
                                            div()
                                                .id("saves-scroll-list")
                                                .flex()
                                                .flex_col()
                                                .flex_1()
                                                .gap(px(2.0))
                                                .p(px(4.0))
                                                .rounded(px(2.0))
                                                .bg(rgb_hex(BG_LIST))
                                                .border_1()
                                                .border_color(rgb_hex(BORDER_COLOR))
                                                .overflow_y_scroll()
                                                .children(active_saves.into_iter().enumerate().map(
                                                    |(idx, save)| {
                                                        let is_renaming = self
                                                            .renaming_save
                                                            .as_ref()
                                                            .is_some_and(|r| r.save_path == save.save_path);
                                                        let s0 = save.clone();
                                                        let s1 = save.clone();
                                                        let s2 = save.clone();
                                                        let se = save.clone();
                                                        let sr = save.clone();
                                                        let display_name = save.name.clone();
                                                        if is_renaming {
                                                            return div()
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(4.0))
                                                                .px(px(2.0))
                                                                .py(px(1.0))
                                                                .rounded(px(2.0))
                                                                .bg(rgb_hex(BG_CARD))
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .child(self.rename_save_input.clone()),
                                                                )
                                                                .child(colored_button(
                                                                    ("ren-ok", idx),
                                                                    "OK",
                                                                    SUCCESS_COLOR,
                                                                    false,
                                                                    cx.listener(|app, _, _, cx| {
                                                                        app.commit_rename_save(cx)
                                                                    }),
                                                                ))
                                                                .child(colored_button(
                                                                    ("ren-cancel", idx),
                                                                    "Cancel",
                                                                    0x4a5568,
                                                                    false,
                                                                    cx.listener(|app, _, _, cx| {
                                                                        app.renaming_save = None;
                                                                        cx.notify();
                                                                    }),
                                                                ));
                                                        }
                                                        div()
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(4.0))
                                                            .px(px(2.0))
                                                            .py(px(1.0))
                                                            .rounded(px(2.0))
                                                            .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                                            .child(colored_button(
                                                                ("slot0", idx),
                                                                "Slot 0",
                                                                INFO_COLOR_SECONDARY,
                                                                !has_base,
                                                                cx.listener(move |app, _, _, cx| {
                                                                    app.load_custom_save(
                                                                        s0.clone(),
                                                                        0,
                                                                        cx,
                                                                    )
                                                                }),
                                                            ))
                                                            .child(colored_button(
                                                                ("slot1", idx),
                                                                "Slot 1",
                                                                WARNING_COLOR,
                                                                !has_base,
                                                                cx.listener(move |app, _, _, cx| {
                                                                    app.load_custom_save(
                                                                        s1.clone(),
                                                                        1,
                                                                        cx,
                                                                    )
                                                                }),
                                                            ))
                                                            .child(colored_button(
                                                                ("slot2", idx),
                                                                "Slot 2",
                                                                VALUE_COLOR,
                                                                !has_base,
                                                                cx.listener(move |app, _, _, cx| {
                                                                    app.load_custom_save(
                                                                        s2.clone(),
                                                                        2,
                                                                        cx,
                                                                    )
                                                                }),
                                                            ))
                                                            .child(
                                                                div()
                                                                    .pl(px(2.0))
                                                                    .text_size(px(11.5))
                                                                    .font_weight(FontWeight::BOLD)
                                                                    .text_color(rgb_hex(
                                                                        WARNING_COLOR,
                                                                    ))
                                                                    .child(">"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex_1()
                                                                    .text_size(px(12.0))
                                                                    .text_color(rgb_hex(INFO_COLOR))
                                                                    .whitespace_nowrap()
                                                                    .overflow_hidden()
                                                                    .child(SharedString::from(
                                                                        display_name,
                                                                    )),
                                                            )
                                                            .child(colored_button(
                                                                ("ren", idx),
                                                                "Ren",
                                                                0x3b4455,
                                                                false,
                                                                cx.listener(
                                                                    move |app, _, _, cx| {
                                                                        app.start_rename_save(
                                                                            sr.clone(),
                                                                            cx,
                                                                        )
                                                                    },
                                                                ),
                                                            ))
                                                            .child(colored_button(
                                                                ("edit", idx),
                                                                "Edit",
                                                                0x4a5568,
                                                                false,
                                                                cx.listener(
                                                                    move |app, _, window, cx| {
                                                                        app.open_editor_custom(
                                                                            se.clone(),
                                                                            window,
                                                                            cx,
                                                                        )
                                                                    },
                                                                ),
                                                            ))
                                                    },
                                                )),
                                        )
                                })
                        )
                    }),
            )
    }

    fn render_status_bar(&self) -> impl IntoElement {
        let color = match self.status.0 {
            StatusKind::Info => TEXT_MUTED,
            StatusKind::Success => SUCCESS_COLOR,
            StatusKind::Error => ERROR_COLOR,
        };
        div()
            .px(px(8.0))
            .py(px(2.5))
            .bg(rgb_hex(BG_PANEL))
            .border_t_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .text_size(px(11.0))
            .whitespace_nowrap()
            .overflow_hidden()
            .text_color(rgb_hex(color))
            .child(self.status.1.clone())
    }
}

impl Render for YasmApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let version = env!("CARGO_PKG_VERSION");
        div()
            .id("yasm-root")
            .flex()
            .flex_col()
            .size_full()
            .border_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .bg(rgb_hex(BG_ROOT))
            .text_color(rgb_hex(TEXT_PRIMARY))
            .drag_over::<ExternalPaths>(|style, _, _, _| {
                style.border_2().border_color(rgb_hex(INFO_COLOR))
            })
            .on_drop(cx.listener(|app, paths: &ExternalPaths, window, cx| {
                app.import_dropped_paths(paths, window, cx);
            }))
            .child(self.render_top_bar(cx))
            .when(!self.is_compacted, |el| {
                el.when(self.show_options, |el| el.child(self.render_options_panel(cx)))
                    .child(
                        div()
                            .px(px(8.0))
                            .pt(px(4.0))
                            .pb(px(2.0))
                            .text_size(px(12.0))
                            .text_color(rgb_hex(TITLE_COLOR))
                            .child(format!(
                                "Welcome to YASM v{version}, a NieR: Automata save manager."
                            )),
                    )
                    .child(self.render_main_tabs(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            .child(match self.active_tab {
                                MainTab::SavesLoader => {
                                    self.render_loader_tab(cx).into_any_element()
                                }
                                MainTab::SaveEditor => {
                                    render_editor_tab(self, cx).into_any_element()
                                }
                                MainTab::SettingsImporter => {
                                    self.render_importer_tab(cx).into_any_element()
                                }
                            }),
                    )
                    .child(self.render_status_bar())
            })
    }
}

fn scan_game_slots(paths: &AppPaths) -> Vec<GameSlotEntry> {
    let mut entries = Vec::new();
    for slot in 0..=2 {
        let Ok(path) = paths.game_save_slot_path(slot) else {
            continue;
        };
        if let Ok(meta) = fs::metadata(&path)
            && meta.is_file()
            && meta.len() == SAVE_LENGTH as u64
        {
            let modified = meta.modified().ok();
            let modified_label = modified
                .map(humanize_system_time)
                .unwrap_or_else(|| "unknown".to_string());
            entries.push(GameSlotEntry {
                slot,
                file_name: format!("SlotData_{slot}.dat"),
                modified_label,
                modified,
            });
        }
    }
    entries
}
