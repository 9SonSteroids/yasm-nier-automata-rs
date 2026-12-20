use std::fs;
use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{
    Context, CursorStyle, Entity, FontWeight, SharedString, Window, WindowControlArea, div, px,
};

use crate::humanize::humanize_system_time;
use crate::options::{HOTKEY_KEYS, YasmOptions};
use crate::paths::AppPaths;
use crate::platform_win::{
    HotkeyConfig, HotkeyService, extract_hwnd, pick_zip_file, set_always_on_top,
    set_window_resizable,
};
use crate::save_info::{self, BaseSaveInfo};
use crate::save_manager::{CustomSaveInfo, CustomSavesManager};

use super::text_input::TextInput;
use super::{
    BG_CARD, BG_PANEL, BG_ROOT, BORDER_COLOR, ERROR_COLOR, INFO_COLOR, INFO_COLOR_SECONDARY,
    SUCCESS_COLOR, TEXT_MUTED, TEXT_PRIMARY, TITLE_COLOR, VALUE_COLOR, WARNING_COLOR, checkbox,
    colored_button, hsla_hex, rgb_hex,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainTab {
    SavesLoader,
    SettingsImporter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
struct GameSlotEntry {
    slot: u8,
    file_name: String,
    modified_label: String,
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
    is_importing: bool,
    name_input: Entity<TextInput>,
    group_input: Entity<TextInput>,
    status: (StatusKind, String),
    hwnd: Option<isize>,
    hotkey_service: Option<HotkeyService>,
}

impl YasmApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let paths = AppPaths::default_system();
        let options = YasmOptions::load_from_file(&paths.options_path());

        let base_save_info = match save_info::load_from_file(&paths.base_save_info_path()) {
            Ok(info) => info,
            Err(err) => {
                eprintln!("Failed to load BaseSaveInfo.json: {err:#}");
                None
            }
        };

        let mut saves_manager = CustomSavesManager::new();
        let initial_status = match saves_manager.load_custom_saves(&paths) {
            Ok(()) => {
                if base_save_info.is_some() {
                    (
                        StatusKind::Info,
                        format!(
                            "Ready. Press {} to toggle window visibility.",
                            options.hotkey_display()
                        ),
                    )
                } else {
                    (
                        StatusKind::Info,
                        "Import settings from an existing NieR: Automata save slot to get started."
                            .to_string(),
                    )
                }
            }
            Err(err) => (StatusKind::Error, format!("Failed to scan saves: {err:#}")),
        };

        let active_tab = if base_save_info.is_some() {
            MainTab::SavesLoader
        } else {
            MainTab::SettingsImporter
        };

        let active_group = saves_manager
            .save_groups()
            .into_iter()
            .next()
            .map(|(g, _)| g);

        let game_slots = scan_game_slots(&paths);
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
        let group_input = cx.new(|cx| TextInput::new("e.g. Speedrun", 50, cx));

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
            is_importing: false,
            name_input,
            group_input,
            status: initial_status,
            hwnd,
            hotkey_service,
        }
    }

    fn set_status(&mut self, kind: StatusKind, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.status = (kind, msg.into());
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

    fn sync_active_group(&mut self) {
        let groups = self.saves_manager.save_groups();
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
        self.set_status(StatusKind::Info, format!("Detected {n} game save slot(s)."), cx);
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
                    format!("Imported Steam ID, settings, and controls from SlotData_{slot}.dat."),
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
                    format!("Loaded '{}' into Slot {slot}.", save.name),
                    cx,
                );
            }
            Err(err) => {
                self.set_status(
                    StatusKind::Error,
                    format!("Failed to load '{}' into Slot {slot}: {err:#}", save.name),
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
                    format!("Created '{trimmed_name}' in group '{trimmed_group}' from Slot {slot}."),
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

    fn start_zip_import(&mut self, cx: &mut Context<Self>) {
        if self.is_importing {
            return;
        }
        self.is_importing = true;
        self.set_status(StatusKind::Info, "Select a .zip archive to import...", cx);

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
            .gap(px(8.0))
            .px(px(14.0))
            .py(px(8.0))
            .bg(rgb_hex(BG_PANEL))
            .border_b_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(colored_button("btn-quit", "Quit", ERROR_COLOR, false, {
                        let entity = cx.entity();
                        move |_, _, cx| {
                            entity.update(cx, |app, _| {
                                let _ = app.options.save_to_file(&app.paths.options_path());
                            });
                            cx.quit();
                        }
                    }))
                    .child(colored_button(
                        "btn-options",
                        if self.show_options {
                            "Options ▲"
                        } else {
                            "Options ▼"
                        },
                        if self.show_options {
                            INFO_COLOR
                        } else {
                            0x4a5568
                        },
                        false,
                        cx.listener(|app, _, _, cx| {
                            app.show_options = !app.show_options;
                            if !app.show_options {
                                app.show_key_picker = false;
                            }
                            cx.notify();
                        }),
                    )),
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
                    .h_full()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb_hex(TEXT_MUTED))
                            .child("YASM"),
                    )
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(rgb_hex(BG_CARD))
                            .border_1()
                            .border_color(rgb_hex(BORDER_COLOR))
                            .text_size(px(12.0))
                            .text_color(rgb_hex(TEXT_MUTED))
                            .child(format!("Toggle: {hotkey_text}")),
                    ),
            )
    }

    fn render_options_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current_key = self.options.resolved_hotkey().name;
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(12.0))
            .mx(px(14.0))
            .mt(px(10.0))
            .rounded(px(6.0))
            .bg(rgb_hex(BG_PANEL))
            .border_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb_hex(TEXT_MUTED))
                    .child("GENERAL"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(20.0))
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
                    .pt(px(8.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb_hex(TEXT_MUTED))
                    .child("TOGGLE SHORTCUT"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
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
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(13.0))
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
                        .gap(px(4.0))
                        .max_h(px(120.0))
                        .overflow_y_scroll()
                        .p(px(6.0))
                        .rounded(px(5.0))
                        .bg(rgb_hex(BG_ROOT))
                        .border_1()
                        .border_color(rgb_hex(BORDER_COLOR))
                        .children(HOTKEY_KEYS.iter().enumerate().map(|(idx, hk)| {
                            let is_selected = hk.name == current_key;
                            let key_name = hk.name;
                            div()
                                .id(("hk-item", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .cursor(CursorStyle::PointingHand)
                                .text_size(px(12.0))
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
        let has_base = self.base_save_info.is_some();
        div()
            .flex()
            .flex_row()
            .gap(px(6.0))
            .px(px(14.0))
            .pt(px(8.0))
            .border_b_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .when(has_base, |el| {
                let active = self.active_tab == MainTab::SavesLoader;
                el.child(self.tab_button(
                    "tab-loader",
                    "Saves Loader",
                    active,
                    cx.listener(|app, _, _, cx| {
                        app.active_tab = MainTab::SavesLoader;
                        cx.notify();
                    }),
                ))
            })
            .child(self.tab_button(
                "tab-importer",
                "Settings Importer",
                self.active_tab == MainTab::SettingsImporter,
                cx.listener(|app, _, _, cx| {
                    app.active_tab = MainTab::SettingsImporter;
                    cx.notify();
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
            .px(px(14.0))
            .py(px(7.0))
            .rounded_t(px(5.0))
            .border_t_1()
            .border_l_1()
            .border_r_1()
            .border_color(if active {
                rgb_hex(INFO_COLOR)
            } else {
                rgb_hex(BORDER_COLOR)
            })
            .bg(if active {
                rgb_hex(BG_CARD)
            } else {
                rgb_hex(BG_PANEL)
            })
            .text_size(px(13.0))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if active {
                rgb_hex(TEXT_PRIMARY)
            } else {
                rgb_hex(TEXT_MUTED)
            })
            .cursor(CursorStyle::PointingHand)
            .hover(|s| s.text_color(rgb_hex(TEXT_PRIMARY)))
            .on_click(on_click)
            .child(label)
    }

    fn render_importer_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let save_dir_str = self.paths.game_save_dir.to_string_lossy().to_string();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(12.0))
            .p(px(16.0))
            .child(
                div()
                    .text_size(px(13.0))
                    .text_color(rgb_hex(TEXT_PRIMARY))
                    .child("For the save manager to work, you need to import your Steam ID, game settings, and controls from one of your existing game saves."),
            )
            .child(
                div()
                    .p(px(10.0))
                    .rounded(px(5.0))
                    .bg(hsla_hex(WARNING_COLOR, 0.12))
                    .border_1()
                    .border_color(hsla_hex(WARNING_COLOR, 0.45))
                    .text_size(px(13.0))
                    .text_color(rgb_hex(WARNING_COLOR))
                    .child("Don't forget to import again from an updated save if you ever change your settings or controls."),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb_hex(TEXT_MUTED))
                                    .child("GAME SAVES DIRECTORY"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                    .child(save_dir_str),
                            ),
                    )
                    .child(colored_button(
                        "btn-refresh-slots",
                        "Refresh",
                        INFO_COLOR,
                        false,
                        cx.listener(|app, _, _, cx| app.refresh_game_slots(cx)),
                    )),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .pt(px(10.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb_hex(TEXT_MUTED))
                    .child("DETECTED SAVES"),
            )
            .when(self.game_slots.is_empty(), |el| {
                el.child(
                    div()
                        .p(px(14.0))
                        .rounded(px(6.0))
                        .bg(rgb_hex(BG_PANEL))
                        .border_1()
                        .border_color(rgb_hex(BORDER_COLOR))
                        .text_size(px(13.0))
                        .text_color(rgb_hex(TEXT_MUTED))
                        .child("No SlotData_0.dat / SlotData_1.dat / SlotData_2.dat files found in your NieR_Automata save folder."),
                )
            })
            .children(self.game_slots.iter().map(|entry| {
                let slot = entry.slot;
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb_hex(BG_PANEL))
                    .border_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .child(colored_button(
                        ("btn-import-slot", slot as usize),
                        "Import",
                        TITLE_COLOR,
                        false,
                        cx.listener(move |app, _, _, cx| app.import_base_settings(slot, cx)),
                    ))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb_hex(INFO_COLOR))
                            .child(entry.file_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb_hex(VALUE_COLOR))
                            .child(format!("(last modified: {})", entry.modified_label)),
                    )
            }))
    }

    fn render_loader_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let saves_count = self.saves_manager.saves_count();
        let groups = self.saves_manager.save_groups();
        let active_group_name = self
            .active_group
            .clone()
            .or_else(|| groups.first().map(|(g, _)| g.clone()));
        let active_saves: Vec<CustomSaveInfo> = active_group_name
            .as_ref()
            .and_then(|name| groups.iter().find(|(g, _)| g == name))
            .map(|(_, list)| list.clone())
            .unwrap_or_default();

        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(10.0))
            .p(px(14.0))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(5.0))
                            .text_size(px(14.0))
                            .child(div().text_color(rgb_hex(INFO_COLOR)).child("There are"))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb_hex(VALUE_COLOR))
                                    .child(format!("{saves_count}")),
                            )
                            .child(
                                div()
                                    .text_color(rgb_hex(INFO_COLOR))
                                    .child("saves available."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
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
                                    "Import from archive"
                                },
                                TITLE_COLOR,
                                self.is_importing,
                                cx.listener(|app, _, _, cx| app.start_zip_import(cx)),
                            )),
                    ),
            )
            // Collapsible: Create Save
            .child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(6.0))
                    .bg(rgb_hex(BG_PANEL))
                    .border_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .child(
                        div()
                            .id("hdr-create-save")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(12.0))
                            .py(px(8.0))
                            .cursor(CursorStyle::PointingHand)
                            .hover(|s| s.bg(rgb_hex(BG_CARD)))
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.create_save_open = !app.create_save_open;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb_hex(TEXT_MUTED))
                                    .child(if self.create_save_open { "▼" } else { "▶" }),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                    .child("Create Save"),
                            ),
                    )
                    .when(self.create_save_open, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .px(px(12.0))
                                .pb(px(12.0))
                                .pt(px(6.0))
                                .border_t_1()
                                .border_color(rgb_hex(BORDER_COLOR))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .w(px(54.0))
                                                .text_size(px(13.0))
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
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .w(px(54.0))
                                                .text_size(px(13.0))
                                                .text_color(rgb_hex(TEXT_MUTED))
                                                .child("Group"),
                                        )
                                        .child(div().flex_1().child(self.group_input.clone())),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(8.0))
                                        .pt(px(4.0))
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
                    .min_h(px(140.0))
                    .overflow_hidden()
                    .rounded(px(6.0))
                    .bg(rgb_hex(BG_PANEL))
                    .border_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .child(
                        div()
                            .id("hdr-load-saves")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(12.0))
                            .py(px(8.0))
                            .cursor(CursorStyle::PointingHand)
                            .hover(|s| s.bg(rgb_hex(BG_CARD)))
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.load_saves_open = !app.load_saves_open;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb_hex(TEXT_MUTED))
                                    .child(if self.load_saves_open { "▼" } else { "▶" }),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb_hex(TEXT_PRIMARY))
                                    .child("Load Saves"),
                            ),
                    )
                    .when(self.load_saves_open, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .overflow_hidden()
                                .border_t_1()
                                .border_color(rgb_hex(BORDER_COLOR))
                                .when(groups.is_empty(), |inner| {
                                    inner.child(
                                        div()
                                            .p(px(16.0))
                                            .text_size(px(13.0))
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
                                                .gap(px(4.0))
                                                .p(px(8.0))
                                                .border_b_1()
                                                .border_color(rgb_hex(BORDER_COLOR))
                                                .children(groups.iter().enumerate().map(
                                                    |(idx, (group_name, _))| {
                                                        let selected = active_group_name
                                                            .as_deref()
                                                            == Some(group_name.as_str());
                                                        let target = group_name.clone();
                                                        div()
                                                            .id(("group-tab", idx))
                                                            .px(px(10.0))
                                                            .py(px(4.0))
                                                            .rounded(px(4.0))
                                                            .border_1()
                                                            .text_size(px(12.0))
                                                            .font_weight(if selected {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::NORMAL
                                                            })
                                                            .border_color(if selected {
                                                                rgb_hex(INFO_COLOR)
                                                            } else {
                                                                rgb_hex(BORDER_COLOR)
                                                            })
                                                            .bg(if selected {
                                                                hsla_hex(INFO_COLOR, 0.22)
                                                            } else {
                                                                rgb_hex(BG_CARD).into()
                                                            })
                                                            .text_color(if selected {
                                                                rgb_hex(TEXT_PRIMARY)
                                                            } else {
                                                                rgb_hex(TEXT_MUTED)
                                                            })
                                                            .cursor(CursorStyle::PointingHand)
                                                            .hover(|s| {
                                                                s.text_color(rgb_hex(TEXT_PRIMARY))
                                                            })
                                                            .on_click(cx.listener(
                                                                move |app, _, _, cx| {
                                                                    app.active_group =
                                                                        Some(target.clone());
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(group_name.clone())
                                                    },
                                                )),
                                        )
                                        .child(
                                            div()
                                                .id("saves-scroll-list")
                                                .flex()
                                                .flex_col()
                                                .flex_1()
                                                .gap(px(6.0))
                                                .p(px(10.0))
                                                .overflow_y_scroll()
                                                .children(active_saves.into_iter().enumerate().map(
                                                    |(idx, save)| {
                                                        let s0 = save.clone();
                                                        let s1 = save.clone();
                                                        let s2 = save.clone();
                                                        let display_name = save.name.clone();
                                                        div()
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(6.0))
                                                            .px(px(8.0))
                                                            .py(px(6.0))
                                                            .rounded(px(5.0))
                                                            .bg(rgb_hex(BG_CARD))
                                                            .border_1()
                                                            .border_color(hsla_hex(
                                                                BORDER_COLOR,
                                                                0.7,
                                                            ))
                                                            .child(colored_button(
                                                                ("slot0", idx),
                                                                "Slot 0",
                                                                INFO_COLOR_SECONDARY,
                                                                false,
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
                                                                false,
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
                                                                false,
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
                                                                    .pl(px(4.0))
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::BOLD)
                                                                    .text_color(rgb_hex(
                                                                        WARNING_COLOR,
                                                                    ))
                                                                    .child(">"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex_1()
                                                                    .text_size(px(13.0))
                                                                    .text_color(rgb_hex(INFO_COLOR))
                                                                    .overflow_hidden()
                                                                    .child(SharedString::from(
                                                                        display_name,
                                                                    )),
                                                            )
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
            .px(px(14.0))
            .py(px(6.0))
            .bg(rgb_hex(BG_PANEL))
            .border_t_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .text_size(px(12.0))
            .text_color(rgb_hex(color))
            .child(self.status.1.clone())
    }
}

impl Render for YasmApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let version = env!("CARGO_PKG_VERSION");
        div()
            .flex()
            .flex_col()
            .size_full()
            .border_1()
            .border_color(rgb_hex(BORDER_COLOR))
            .bg(rgb_hex(BG_ROOT))
            .text_color(rgb_hex(TEXT_PRIMARY))
            .child(self.render_top_bar(cx))
            .when(self.show_options, |el| el.child(self.render_options_panel(cx)))
            .child(
                div()
                    .px(px(14.0))
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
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
                        MainTab::SavesLoader if self.base_save_info.is_some() => {
                            self.render_loader_tab(cx).into_any_element()
                        }
                        _ => self.render_importer_tab(cx).into_any_element(),
                    }),
            )
            .child(self.render_status_bar())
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
        {
            let modified_label = meta
                .modified()
                .map(humanize_system_time)
                .unwrap_or_else(|_| "unknown".to_string());
            entries.push(GameSlotEntry {
                slot,
                file_name: format!("SlotData_{slot}.dat"),
                modified_label,
            });
        }
    }
    entries
}
