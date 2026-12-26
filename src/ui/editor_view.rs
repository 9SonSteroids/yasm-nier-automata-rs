use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{Context, CursorStyle, Entity, FontWeight, SharedString, div, px};

use crate::paths::AppPaths;
use crate::save_catalog::{
    ACCESSORIES, ARCHIVE_ENTRIES, ARCHIVE_IDS, BUDDY_STYLES, CHAPTERS, CHIP_STORAGE_TIERS, CHIPS,
    DIFFICULTIES, ENDINGS, FISH_ENTRIES, HAIR_SPRAYS, ITEMS, ItemCategory, OUTFITS,
    PICTURE_BOOK_ENTRIES, PICTURE_BOOK_IDS, POD_PROGRAMS, POD_SKINS, TUTORIAL_ENTRIES,
    UNIT_DATA_GROUPS, WEAPONS, chapter_label, chip_cost_range, chip_max_level, chip_name,
    exp_for_level, level_from_exp, pod_program_name, weapon_name,
};
use crate::save_editor::{EditableSave, MAX_EXP, MAX_MONEY, OS_CHIP_ID};
use crate::save_info::BaseSaveInfo;

use super::text_input::TextInput;
use super::{
    BG_CARD, BG_HEADER_BLUE_HOVER, BG_LIST, BG_PANEL, BG_ROW_HOVER, BG_TAB_ACTIVE,
    BORDER_COLOR, ERROR_COLOR, INFO_COLOR, INFO_COLOR_SECONDARY, SUCCESS_COLOR, TEXT_MUTED,
    TEXT_PRIMARY, TITLE_COLOR, VALUE_COLOR, WARNING_COLOR, checkbox, colored_button, hsla_hex,
    rgb_hex,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorTab {
    Core,
    Weapons,
    Pods,
    Chips,
    Items,
    Cosmetics,
    Unlocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemTab {
    Consumable,
    Material,
    Key,
    Cosmetic,
    Fish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnlockTab {
    Overview,
    Archives,
    PictureBooks,
    Fishing,
    UnitData,
    Tutorials,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenDropdown {
    Chapter,
    Weapon {
        char_idx: usize,
        set_idx: usize,
        hand_idx: usize,
    },
    Outfit(usize),
    Accessory(usize),
    HairSpray(usize),
    PodSkin(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorTarget {
    GameSlot(u8),
    CustomFile { name: String, path: PathBuf },
}

impl EditorTarget {
    pub fn label(&self) -> String {
        match self {
            EditorTarget::GameSlot(s) => format!("SlotData_{s}.dat"),
            EditorTarget::CustomFile { name, .. } => name.clone(),
        }
    }

    pub fn path(&self, paths: &AppPaths) -> Option<PathBuf> {
        match self {
            EditorTarget::GameSlot(s) => paths.game_save_slot_path(*s).ok(),
            EditorTarget::CustomFile { path, .. } => Some(path.clone()),
        }
    }
}

pub struct SaveEditorState {
    pub target: EditorTarget,
    pub save: Option<EditableSave>,
    pub dirty: bool,
    pub tab: EditorTab,
    item_tab: ItemTab,
    unlock_tab: UnlockTab,
    open_dropdown: Option<OpenDropdown>,
    show_chip_adder: bool,
    add_chip_idx: usize,
    add_chip_level: u32,
    pub name_input: Entity<TextInput>,
    pub money_input: Entity<TextInput>,
    pub exp_input: Entity<TextInput>,
    pub level_input: Entity<TextInput>,
    pub last_msg: Option<(bool, String)>,
}

impl SaveEditorState {
    pub fn new(cx: &mut Context<super::app_view::YasmApp>) -> Self {
        let name_input = cx.new(|cx| TextInput::new("Save name", 33, cx));
        let money_input = cx.new(|cx| TextInput::new("0..9999999", 9, cx));
        let exp_input = cx.new(|cx| TextInput::new("0..9999999", 9, cx));
        let level_input = cx.new(|cx| TextInput::new("1..99", 2, cx));
        Self {
            target: EditorTarget::GameSlot(0),
            save: None,
            dirty: false,
            tab: EditorTab::Core,
            item_tab: ItemTab::Consumable,
            unlock_tab: UnlockTab::Overview,
            open_dropdown: None,
            show_chip_adder: false,
            add_chip_idx: 0,
            add_chip_level: 8,
            name_input,
            money_input,
            exp_input,
            level_input,
            last_msg: None,
        }
    }

    pub fn sync_core_inputs(&self, cx: &mut Context<super::app_view::YasmApp>) {
        if let Some(save) = self.save.as_ref() {
            let money = save.money().to_string();
            let exp = save.exp();
            let exp_s = exp.to_string();
            let lv_s = level_from_exp(exp).to_string();
            self.money_input.update(cx, |input, cx| input.set_value(money, cx));
            self.exp_input.update(cx, |input, cx| input.set_value(exp_s, cx));
            self.level_input.update(cx, |input, cx| input.set_value(lv_s, cx));
        }
    }

    pub fn apply_money_input(&mut self, cx: &mut Context<super::app_view::YasmApp>) -> Result<(), String> {
        let raw = self.money_input.read(cx).value().replace(',', "").trim().to_string();
        let val = raw.parse::<i32>().map_err(|_| "Enter a valid money value (0–9999999).".to_string())?;
        if let Some(save) = self.save.as_mut() {
            save.set_money(val);
            self.dirty = true;
            let clamped = save.money().to_string();
            self.money_input.update(cx, |input, cx| input.set_value(clamped, cx));
        }
        Ok(())
    }

    pub fn apply_exp_input(&mut self, cx: &mut Context<super::app_view::YasmApp>) -> Result<(), String> {
        let raw = self.exp_input.read(cx).value().replace(',', "").trim().to_string();
        let val = raw.parse::<i32>().map_err(|_| "Enter a valid EXP value (0–9999999).".to_string())?;
        if let Some(save) = self.save.as_mut() {
            save.set_exp(val);
            self.dirty = true;
            self.sync_core_inputs(cx);
        }
        Ok(())
    }

    pub fn apply_level_input(&mut self, cx: &mut Context<super::app_view::YasmApp>) -> Result<(), String> {
        let raw = self.level_input.read(cx).value().trim().to_string();
        let lv = raw.parse::<u32>().map_err(|_| "Enter a valid level (1–99).".to_string())?;
        if let Some(save) = self.save.as_mut() {
            save.set_exp(exp_for_level(lv));
            self.dirty = true;
            self.sync_core_inputs(cx);
        }
        Ok(())
    }

    pub fn load_target(
        &mut self,
        target: EditorTarget,
        paths: &AppPaths,
        cx: &mut Context<super::app_view::YasmApp>,
    ) -> Result<(), String> {
        let path = target
            .path(paths)
            .ok_or_else(|| "Invalid save path.".to_string())?;
        let editable = EditableSave::from_file(&path).map_err(|e| format!("{e:#}"))?;
        let save_name = editable.name();
        self.target = target;
        self.save = Some(editable);
        self.dirty = false;
        self.open_dropdown = None;
        self.last_msg = None;
        self.name_input.update(cx, |input, cx| input.set_value(save_name, cx));
        self.sync_core_inputs(cx);
        Ok(())
    }

    pub fn sync_name_from_input(&mut self, cx: &mut Context<super::app_view::YasmApp>) {
        let typed = self.name_input.read(cx).value();
        if let Some(save) = self.save.as_mut()
            && save.name() != typed
        {
            save.set_name(&typed);
            self.dirty = true;
        }
    }

    pub fn save_in_place(
        &mut self,
        paths: &AppPaths,
        cx: &mut Context<super::app_view::YasmApp>,
    ) -> Result<String, String> {
        self.sync_name_from_input(cx);
        let path = self
            .target
            .path(paths)
            .ok_or_else(|| "Invalid save path.".to_string())?;
        let save = self
            .save
            .as_ref()
            .ok_or_else(|| "No save loaded in editor.".to_string())?;
        save.to_file(&path).map_err(|e| format!("{e:#}"))?;
        self.dirty = false;
        let msg = format!("Saved '{}'.", self.target.label());
        self.last_msg = Some((true, msg.clone()));
        Ok(msg)
    }

    pub fn save_and_load_slot(
        &mut self,
        slot: u8,
        base_info: Option<&BaseSaveInfo>,
        paths: &AppPaths,
        cx: &mut Context<super::app_view::YasmApp>,
    ) -> Result<String, String> {
        self.sync_name_from_input(cx);
        let save = self
            .save
            .as_ref()
            .ok_or_else(|| "No save loaded in editor.".to_string())?;
        let mut out = save.as_bytes().to_vec();
        if let Some(info) = base_info {
            crate::save_info::inject_into_bytes(&mut out, info).map_err(|e| format!("{e:#}"))?;
        }
        let target_path = paths
            .game_save_slot_path(slot)
            .map_err(|e| format!("{e:#}"))?;
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{e:#}"))?;
        }
        std::fs::write(&target_path, &out).map_err(|e| format!("{e:#}"))?;
        let msg = format!("Wrote edited save → Slot {slot}.");
        self.last_msg = Some((true, msg.clone()));
        Ok(msg)
    }
}

fn mini_pill(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(1.5))
        .rounded(px(2.0))
        .text_size(px(11.0))
        .whitespace_nowrap()
        .cursor(CursorStyle::PointingHand)
        .bg(if active {
            rgb_hex(BG_TAB_ACTIVE)
        } else {
            rgb_hex(BG_CARD)
        })
        .text_color(if active {
            rgb_hex(TEXT_PRIMARY)
        } else {
            rgb_hex(TEXT_MUTED)
        })
        .hover(|s| s.bg(rgb_hex(BG_HEADER_BLUE_HOVER)).text_color(rgb_hex(TEXT_PRIMARY)))
        .on_click(on_click)
        .child(label.into())
}

fn section_label(text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb_hex(TEXT_MUTED))
        .child(text)
}

pub fn render_editor_tab(
    app: &super::app_view::YasmApp,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let ed = &app.editor;
    let dirty_mark = if ed.dirty { "*" } else { "" };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(5.0))
        .p(px(8.0))
        .overflow_hidden()
        // Target & Save Strip
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(3.0))
                        .children((0u8..=2).map(|slot| {
                            let active = ed.target == EditorTarget::GameSlot(slot);
                            mini_pill(
                                ("ed-src", slot as usize),
                                format!("S{slot}"),
                                active,
                                cx.listener(move |app, _, _, cx| {
                                    app.open_editor_slot(slot, cx);
                                }),
                            )
                        }))
                        .when_some(
                            match &ed.target {
                                EditorTarget::CustomFile { name, .. } => Some(name.clone()),
                                EditorTarget::GameSlot(_) => None,
                            },
                            |el, name| {
                                el.child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(1.5))
                                        .rounded(px(2.0))
                                        .bg(hsla_hex(TITLE_COLOR, 0.22))
                                        .text_size(px(11.0))
                                        .text_color(rgb_hex(TITLE_COLOR))
                                        .child(format!("{name}{dirty_mark}")),
                                )
                            },
                        )
                        .when(
                            matches!(ed.target, EditorTarget::GameSlot(_)) && ed.dirty,
                            |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb_hex(WARNING_COLOR))
                                        .child("*"),
                                )
                            },
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(3.0))
                        .child(colored_button(
                            "ed-save",
                            "Save",
                            SUCCESS_COLOR,
                            ed.save.is_none(),
                            cx.listener(|app, _, _, cx| app.save_editor_in_place(cx)),
                        ))
                        .child(colored_button(
                            "ed-to-0",
                            "→S0",
                            INFO_COLOR_SECONDARY,
                            ed.save.is_none(),
                            cx.listener(|app, _, _, cx| app.save_editor_to_slot(0, cx)),
                        ))
                        .child(colored_button(
                            "ed-to-1",
                            "→S1",
                            WARNING_COLOR,
                            ed.save.is_none(),
                            cx.listener(|app, _, _, cx| app.save_editor_to_slot(1, cx)),
                        ))
                        .child(colored_button(
                            "ed-to-2",
                            "→S2",
                            VALUE_COLOR,
                            ed.save.is_none(),
                            cx.listener(|app, _, _, cx| app.save_editor_to_slot(2, cx)),
                        ))
                        .child(colored_button(
                            "ed-revert",
                            "Revert",
                            0x4a5568,
                            ed.save.is_none(),
                            cx.listener(|app, _, _, cx| app.revert_editor(cx)),
                        )),
                ),
        )
        // Sub-tab bar
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(3.0))
                .children([
                    (EditorTab::Core, "Core"),
                    (EditorTab::Weapons, "Weapons"),
                    (EditorTab::Pods, "Pods"),
                    (EditorTab::Chips, "Chips"),
                    (EditorTab::Items, "Items"),
                    (EditorTab::Cosmetics, "Cosmetics"),
                    (EditorTab::Unlocks, "Unlocks"),
                ].into_iter().enumerate().map(|(i, (tab, label))| {
                    mini_pill(
                        ("ed-tab", i),
                        label,
                        ed.tab == tab,
                        cx.listener(move |app, _, _, cx| {
                            app.editor.tab = tab;
                            app.editor.open_dropdown = None;
                            cx.notify();
                        }),
                    )
                })),
        )
        // Body
        .child(match &ed.save {
            None => div()
                .flex_1()
                .p(px(12.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_LIST))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .text_size(px(12.0))
                .text_color(rgb_hex(TEXT_MUTED))
                .child("No valid save loaded. Pick S0/S1/S2 above or click Edit on any save in Saves Loader.")
                .into_any_element(),
            Some(save) => div()
                .flex()
                .flex_col()
                .flex_1()
                .overflow_hidden()
                .p(px(6.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_LIST))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(match ed.tab {
                    EditorTab::Core => render_core(save, ed, cx).into_any_element(),
                    EditorTab::Weapons => render_weapons(save, ed, cx).into_any_element(),
                    EditorTab::Pods => render_pods(save, cx).into_any_element(),
                    EditorTab::Chips => render_chips(save, ed, cx).into_any_element(),
                    EditorTab::Items => render_items(save, ed, cx).into_any_element(),
                    EditorTab::Cosmetics => render_cosmetics(save, ed, cx).into_any_element(),
                    EditorTab::Unlocks => render_unlocks(save, ed, cx).into_any_element(),
                })
                .into_any_element(),
        })
}

fn render_core(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let money = save.money();
    let exp = save.exp();
    let level = level_from_exp(exp);
    let chapter = save.chapter();
    let chapter_text = if chapter < 0 {
        "Prologue (Pre-Chapter Select)"
    } else {
        chapter_label(chapter)
    };
    let chapter_open = ed.open_dropdown == Some(OpenDropdown::Chapter);
    let diff = save.difficulty();
    let buddy = save.buddy_style();
    let played = save.played_seconds();
    let hours = played / 3600;
    let mins = (played % 3600) / 60;
    let music = save.music_volume();
    let sfx = save.sfx_volume();
    let voice = save.voice_volume();

    div()
        .id("ed-core-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(6.0))
        .overflow_y_scroll()
        // Name
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Name"))
                .child(div().flex_1().child(ed.name_input.clone())),
        )
        // Money (granular text input + presets)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Money"))
                .child(div().w(px(96.0)).child(ed.money_input.clone()))
                .child(colored_button("m-set", "Set", VALUE_COLOR, false, cx.listener(|app, _, _, cx| {
                    if let Err(err) = app.editor.apply_money_input(cx) {
                        app.set_editor_status(false, err, cx);
                    } else {
                        cx.notify();
                    }
                })))
                .children([
                    ("m-0", "0", 0),
                    ("m-m10k", "-10k", money - 10_000),
                    ("m-p10k", "+10k", money + 10_000),
                    ("m-p100k", "+100k", money + 100_000),
                    ("m-p1m", "+1M", money + 1_000_000),
                    ("m-max", "MAX", MAX_MONEY),
                ].into_iter().map(|(id, lbl, val)| {
                    mini_pill(id, lbl, false, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor_and_sync_core(|s| s.set_money(val), cx);
                    }))
                })),
        )
        // EXP (granular text input + presets + live level display)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("EXP"))
                .child(div().w(px(96.0)).child(ed.exp_input.clone()))
                .child(colored_button("e-set", "Set", INFO_COLOR, false, cx.listener(|app, _, _, cx| {
                    if let Err(err) = app.editor.apply_exp_input(cx) {
                        app.set_editor_status(false, err, cx);
                    } else {
                        cx.notify();
                    }
                })))
                .child(
                    div()
                        .px(px(5.0))
                        .py(px(1.5))
                        .rounded(px(2.0))
                        .bg(hsla_hex(INFO_COLOR, 0.18))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb_hex(INFO_COLOR))
                        .child(format!("Lv. {level}")),
                )
                .children([
                    ("e-0", "0", 0),
                    ("e-m10k", "-10k", exp - 10_000),
                    ("e-p10k", "+10k", exp + 10_000),
                    ("e-p100k", "+100k", exp + 100_000),
                    ("e-p1m", "+1M", exp + 1_000_000),
                    ("e-max", "MAX", MAX_EXP),
                ].into_iter().map(|(id, lbl, val)| {
                    mini_pill(id, lbl, false, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor_and_sync_core(|s| s.set_exp(val), cx);
                    }))
                })),
        )
        // Level (direct level input -> sets EXP)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Level"))
                .child(div().w(px(52.0)).child(ed.level_input.clone()))
                .child(colored_button("lv-set", "Set", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                    if let Err(err) = app.editor.apply_level_input(cx) {
                        app.set_editor_status(false, err, cx);
                    } else {
                        cx.notify();
                    }
                })))
                .child(mini_pill("lv-m", "-", false, cx.listener(|app, _, _, cx| {
                    app.mutate_editor_and_sync_core(|s| {
                        let next = level_from_exp(s.exp()).saturating_sub(1).max(1);
                        s.set_exp(exp_for_level(next));
                    }, cx);
                })))
                .child(mini_pill("lv-p", "+", false, cx.listener(|app, _, _, cx| {
                    app.mutate_editor_and_sync_core(|s| {
                        let next = (level_from_exp(s.exp()) + 1).min(99);
                        s.set_exp(exp_for_level(next));
                    }, cx);
                })))
                .children([("lv-1", "Lv1", 1u32), ("lv-25", "Lv25", 25), ("lv-50", "Lv50", 50), ("lv-99", "Lv99", 99)].into_iter().map(|(id, lbl, lv)| {
                    mini_pill(id, lbl, level == lv, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor_and_sync_core(|s| s.set_exp(exp_for_level(lv)), cx);
                    }))
                })),
        )
        // Chapter dropdown (in-game Chapter Select numbers & names)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(5.0))
                        .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Chapter"))
                        .child(mini_pill(
                            "ch-dd",
                            format!("{chapter_text} ▾"),
                            chapter_open,
                            cx.listener(|app, _, _, cx| {
                                app.editor.open_dropdown = if app.editor.open_dropdown == Some(OpenDropdown::Chapter) {
                                    None
                                } else {
                                    Some(OpenDropdown::Chapter)
                                };
                                cx.notify();
                            }),
                        ))
                        .child(div().pl(px(8.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child(format!("Time: {hours}h {mins:02}m")))
                        .child(mini_pill("tm-0", "0h", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_played_seconds(0), cx);
                        })))
                        .child(mini_pill("tm-p10m", "+10m", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_played_seconds(s.played_seconds() + 600), cx);
                        })))
                        .child(mini_pill("tm-p1h", "+1h", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_played_seconds(s.played_seconds() + 3600), cx);
                        }))),
                )
                .when(chapter_open, |el| {
                    el.child(
                        div()
                            .id("ch-dd-list")
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .max_h(px(140.0))
                            .overflow_y_scroll()
                            .p(px(4.0))
                            .ml(px(69.0))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_PANEL))
                            .border_1()
                            .border_color(rgb_hex(INFO_COLOR))
                            .child(mini_pill(
                                "ch-opt-pre",
                                "Prologue (Pre-Chapter Select)",
                                chapter < 0,
                                cx.listener(|app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_chapter(-1), cx);
                                    app.editor.open_dropdown = None;
                                    cx.notify();
                                }),
                            ))
                            .children(CHAPTERS.iter().map(|&(ch, name)| {
                                mini_pill(
                                    ("ch-opt", ch as usize),
                                    name,
                                    chapter == ch,
                                    cx.listener(move |app, _, _, cx| {
                                        app.mutate_editor(|s| s.set_chapter(ch), cx);
                                        app.editor.open_dropdown = None;
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                }),
        )
        // Difficulty
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Difficulty"))
                .children(DIFFICULTIES.iter().map(|&(val, lbl)| {
                    mini_pill(("diff", val as usize), lbl, diff == val, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor(|s| s.set_difficulty(val), cx);
                    }))
                })),
        )
        // Buddy style
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Partner AI"))
                .children(BUDDY_STYLES.iter().map(|&(val, lbl)| {
                    mini_pill(("buddy", val as usize), lbl, buddy == val, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor(|s| s.set_buddy_style(val), cx);
                    }))
                })),
        )
        // Volumes
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    div().flex().flex_row().items_center().gap(px(3.0))
                        .child(div().text_size(px(11.5)).text_color(rgb_hex(TEXT_MUTED)).child("BGM"))
                        .child(mini_pill("vm-m", "-", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_music_volume(s.music_volume().saturating_sub(1)), cx);
                        })))
                        .child(div().w(px(18.0)).text_size(px(11.5)).child(format!("{music}")))
                        .child(mini_pill("vm-p", "+", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_music_volume(s.music_volume() + 1), cx);
                        }))),
                )
                .child(
                    div().flex().flex_row().items_center().gap(px(3.0))
                        .child(div().text_size(px(11.5)).text_color(rgb_hex(TEXT_MUTED)).child("SFX"))
                        .child(mini_pill("vs-m", "-", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_sfx_volume(s.sfx_volume().saturating_sub(1)), cx);
                        })))
                        .child(div().w(px(18.0)).text_size(px(11.5)).child(format!("{sfx}")))
                        .child(mini_pill("vs-p", "+", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_sfx_volume(s.sfx_volume() + 1), cx);
                        }))),
                )
                .child(
                    div().flex().flex_row().items_center().gap(px(3.0))
                        .child(div().text_size(px(11.5)).text_color(rgb_hex(TEXT_MUTED)).child("VO"))
                        .child(mini_pill("vv-m", "-", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_voice_volume(s.voice_volume().saturating_sub(1)), cx);
                        })))
                        .child(div().w(px(18.0)).text_size(px(11.5)).child(format!("{voice}")))
                        .child(mini_pill("vv-p", "+", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_voice_volume(s.voice_volume() + 1), cx);
                        }))),
                ),
        )
        // Toggles
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(12.0))
                .pt(px(2.0))
                .child(checkbox("ed-minimap", "Minimap Rotation", save.minimap_rotation(), cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_minimap_rotation(!s.minimap_rotation()), cx);
                })))
                .child(checkbox("ed-suicide", "Self-Destruct", save.suicide_enabled(), cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_suicide_enabled(!s.suicide_enabled()), cx);
                })))
                .child(checkbox("ed-autochips", "Auto Chips", save.auto_chips_on(), cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_auto_chips_on(!s.auto_chips_on()), cx);
                })))
                .child(checkbox("ed-debug-menu", "Debug Menu", save.debug_menu_unlocked(), cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_debug_menu_unlocked(!s.debug_menu_unlocked()), cx);
                }))),
        )
        // Counters
        .child(
            div()
                .border_t_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .pt(px(5.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(section_label("COUNTERS"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .text_size(px(11.5))
                        .text_color(rgb_hex(TEXT_MUTED))
                        .child(format!("Deaths: {}", save.death_count()))
                        .child(mini_pill("d-0", "0", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_death_count(0), cx);
                        })))
                        .child(format!("Kills: {}", save.total_enemy_kills()))
                        .child(mini_pill("k-0", "0", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_total_enemy_kills(0), cx);
                        })))
                        .child(format!("Hacked: {}", save.total_hacked()))
                        .child(mini_pill("h-0", "0", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_total_hacked(0), cx);
                        })))
                        .child(format!("Items Used: {}", save.total_items_used()))
                        .child(mini_pill("iu-0", "0", false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_total_items_used(0), cx);
                        }))),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(hsla_hex(TEXT_MUTED, 0.7))
                        .child(format!(
                            "Obtained: {} · Hack Clears: {} · Subjugated: {}",
                            save.item_get_count(),
                            save.hacking_clear_count(),
                            save.total_subjugated()
                        )),
                ),
        )
}

fn render_weapons(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let owned_count = save.owned_weapons_count();
    let eq_2b = [
        save.equipped_weapon_raw(0, 0),
        save.equipped_weapon_raw(0, 1),
        save.equipped_weapon_raw(0, 2),
        save.equipped_weapon_raw(0, 3),
    ];
    let eq_9s = [
        save.equipped_weapon_raw(1, 0),
        save.equipped_weapon_raw(1, 2),
        save.equipped_weapon_raw(1, 3),
    ];
    let open_wp = match ed.open_dropdown {
        Some(OpenDropdown::Weapon {
            char_idx,
            set_idx,
            hand_idx,
        }) => Some((char_idx, set_idx, hand_idx)),
        _ => None,
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(4.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb_hex(INFO_COLOR))
                        .child(format!("Weapons: {owned_count}/{}", WEAPONS.len())),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .child(colored_button("wp-all", "Unlock All", INFO_COLOR, false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.unlock_all_weapons(false), cx);
                        })))
                        .child(colored_button("wp-max", "All Lv4", VALUE_COLOR, false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.unlock_all_weapons(true), cx);
                        }))),
                ),
        )
        // Equipped loadouts (dropdown menus)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(4.0))
                        .child(div().text_size(px(11.0)).text_color(rgb_hex(TEXT_MUTED)).child("2B/A2:"))
                        .children(
                            [
                                ("S1L", 0, 0, eq_2b[0]),
                                ("S1H", 0, 1, eq_2b[1]),
                                ("S2L", 1, 0, eq_2b[2]),
                                ("S2H", 1, 1, eq_2b[3]),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, (tag, set_i, hand_i, wid))| {
                                let target = OpenDropdown::Weapon {
                                    char_idx: 0,
                                    set_idx: set_i,
                                    hand_idx: hand_i,
                                };
                                let is_open = ed.open_dropdown == Some(target);
                                mini_pill(
                                    ("eq2b", i),
                                    format!("{tag}: {} ▾", weapon_name(wid)),
                                    is_open,
                                    cx.listener(move |app, _, _, cx| {
                                        app.editor.open_dropdown = if app.editor.open_dropdown == Some(target) {
                                            None
                                        } else {
                                            Some(target)
                                        };
                                        cx.notify();
                                    }),
                                )
                            }),
                        )
                        .child(div().pl(px(6.0)).text_size(px(11.0)).text_color(rgb_hex(TEXT_MUTED)).child("9S:"))
                        .children(
                            [
                                ("S1L", 0, 0, eq_9s[0]),
                                ("S2L", 1, 0, eq_9s[1]),
                                ("S2H", 1, 1, eq_9s[2]),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, (tag, set_i, hand_i, wid))| {
                                let target = OpenDropdown::Weapon {
                                    char_idx: 1,
                                    set_idx: set_i,
                                    hand_idx: hand_i,
                                };
                                let is_open = ed.open_dropdown == Some(target);
                                mini_pill(
                                    ("eq9s", i),
                                    format!("{tag}: {} ▾", weapon_name(wid)),
                                    is_open,
                                    cx.listener(move |app, _, _, cx| {
                                        app.editor.open_dropdown = if app.editor.open_dropdown == Some(target) {
                                            None
                                        } else {
                                            Some(target)
                                        };
                                        cx.notify();
                                    }),
                                )
                            }),
                        ),
                )
                .when_some(open_wp, |el, (ci, si, hi)| {
                    let cur = save.equipped_weapon_raw(ci, si * 2 + hi);
                    let mut choices: Vec<(i32, &'static str)> = vec![(0, "None"), (1000, "Bare Fists")];
                    for w in WEAPONS {
                        if save.weapon_owned(w.slot_index) {
                            choices.push((w.id, w.name));
                        }
                    }
                    el.child(
                        div()
                            .id("wp-dd-list")
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(3.0))
                            .max_h(px(120.0))
                            .overflow_y_scroll()
                            .p(px(4.0))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_LIST))
                            .border_1()
                            .border_color(rgb_hex(INFO_COLOR))
                            .children(choices.into_iter().enumerate().map(|(idx, (wid, wname))| {
                                mini_pill(
                                    ("wp-opt", idx),
                                    wname,
                                    cur == wid,
                                    cx.listener(move |app, _, _, cx| {
                                        app.mutate_editor(|s| s.set_equipped_weapon(ci, si, hi, wid), cx);
                                        app.editor.open_dropdown = None;
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                }),
        )
        // Weapons list
        .child(
            div()
                .id("ed-weapons-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(2.0))
                .overflow_y_scroll()
                .children(WEAPONS.iter().map(|w| {
                    let slot = w.slot_index;
                    let owned = save.weapon_owned(slot);
                    let lvl = save.weapon_level(slot);
                    let kills = save.weapon_kills(slot);
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .px(px(3.0))
                        .py(px(1.5))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                        .child(checkbox(("w-own", slot), "", owned, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| s.set_weapon_owned(slot, !s.weapon_owned(slot)), cx);
                        })))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(11.5))
                                .text_color(if owned { rgb_hex(TEXT_PRIMARY) } else { rgb_hex(TEXT_MUTED) })
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .child(w.name),
                        )
                        .child(
                            div()
                                .w(px(64.0))
                                .text_size(px(10.5))
                                .text_color(hsla_hex(TEXT_MUTED, 0.7))
                                .child(w.category.label()),
                        )
                        .when(owned, |el| {
                            el.children((1u32..=4).map(|lv| {
                                mini_pill(
                                    ("wlv", slot * 10 + lv as usize),
                                    format!("{lv}"),
                                    lvl == lv,
                                    cx.listener(move |app, _, _, cx| {
                                        app.mutate_editor(|s| s.set_weapon_level(slot, lv), cx);
                                    }),
                                )
                            }))
                            .child(
                                div()
                                    .pl(px(4.0))
                                    .w(px(48.0))
                                    .text_size(px(10.5))
                                    .text_color(rgb_hex(TEXT_MUTED))
                                    .child(format!("K:{kills}")),
                            )
                        })
                })),
        )
}

fn cycle_pod_program(save: &EditableSave, cur: i32) -> i32 {
    let mut pool = vec![0];
    for p in POD_PROGRAMS {
        if save.pod_program_owned(p.slot_index) {
            pool.push(p.program_id);
        }
    }
    let idx = pool.iter().position(|&id| id == cur).unwrap_or(0);
    pool[(idx + 1) % pool.len()]
}

fn render_pods(
    save: &EditableSave,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let owned_count = save.owned_pod_programs_count();
    div()
        .id("ed-pods-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(6.0))
        .overflow_y_scroll()
        .child(section_label("PODS (OWNED, LEVEL & EQUIPPED PROGRAM)"))
        .children(["Pod A", "Pod B", "Pod C"].into_iter().enumerate().map(|(pod_idx, label)| {
            let owned = save.pod_owned(pod_idx);
            let lvl = save.pod_level(pod_idx);
            let prog = save.equipped_pod_program(pod_idx);
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(5.0))
                .p(px(4.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(if owned {
                    rgb_hex(INFO_COLOR)
                } else {
                    rgb_hex(BORDER_COLOR)
                })
                .child(checkbox(
                    ("pown", pod_idx),
                    label,
                    owned,
                    cx.listener(move |app, _, _, cx| {
                        if pod_idx == 0 {
                            return; // Pod A is always owned
                        }
                        app.mutate_editor(
                            |s| s.set_pod_owned(pod_idx, !s.pod_owned(pod_idx)),
                            cx,
                        );
                    }),
                ))
                .children((1i32..=4).map(|lv| {
                    mini_pill(
                        ("plv", pod_idx * 10 + lv as usize),
                        format!("Lv{lv}"),
                        lvl == lv,
                        cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| s.set_pod_level(pod_idx, lv), cx);
                        }),
                    )
                }))
                .child(mini_pill(
                    ("pprog", pod_idx),
                    format!("Program: {}", pod_program_name(prog)),
                    false,
                    cx.listener(move |app, _, _, cx| {
                        app.mutate_editor(
                            |s| {
                                let next = cycle_pod_program(s, s.equipped_pod_program(pod_idx));
                                s.set_equipped_pod_program(pod_idx, next);
                            },
                            cx,
                        );
                    }),
                ))
        }))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .pt(px(4.0))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb_hex(INFO_COLOR))
                        .child(format!("Pod Programs: {owned_count}/{}", POD_PROGRAMS.len())),
                )
                .child(colored_button("pp-all", "Unlock All", INFO_COLOR, false, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.unlock_all_pod_programs(), cx);
                }))),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(4.0))
                .children(POD_PROGRAMS.iter().map(|p| {
                    let slot = p.slot_index;
                    let owned = save.pod_program_owned(slot);
                    div()
                        .w(px(170.0))
                        .px(px(4.0))
                        .py(px(2.0))
                        .rounded(px(2.0))
                        .bg(rgb_hex(BG_CARD))
                        .child(checkbox(("pp", slot), p.name, owned, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| s.set_pod_program_owned(slot, !s.pod_program_owned(slot)), cx);
                        })))
                })),
        )
}

fn render_chips(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let cap = save.chip_storage_capacity();
    let cur_tier = save.chip_storage_tier_index();
    let used_a = save.chip_set_used(0);
    let used_b = save.chip_set_used(1);
    let used_c = save.chip_set_used(2);
    let cur_set = save.cur_chip_set();
    let chips = save.owned_chips();
    let add_def = &CHIPS[ed.add_chip_idx.min(CHIPS.len() - 1)];
    let max_add_lvl = chip_max_level(add_def.chip_id);
    let add_lvl = ed.add_chip_level.min(max_add_lvl);
    let (add_min_cost, _) = chip_cost_range(add_def.chip_id, add_lvl);

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(4.0))
        .overflow_hidden()
        // Storage tier & active set strip
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(3.0))
                        .child(div().text_size(px(11.0)).text_color(rgb_hex(TEXT_MUTED)).child("Cap:"))
                        .children(CHIP_STORAGE_TIERS.iter().enumerate().map(|(i, &(_, c))| {
                            mini_pill(("tier", i), format!("{c}"), i == cur_tier, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_chip_storage_tier(i), cx);
                            }))
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(3.0))
                        .child(colored_button("ch-opt", "All Min ♦", VALUE_COLOR, false, cx.listener(|app, _, _, cx| {
                            let changed = app
                                .editor
                                .save
                                .as_mut()
                                .map(|s| s.optimize_all_chips_min_cost())
                                .unwrap_or(0);
                            if changed > 0 {
                                app.editor.dirty = true;
                            }
                            app.set_editor_status(true, format!("Optimized {changed} chip(s) to min ♦ cost."), cx);
                        })))
                        .child(colored_button(
                            "ch-add-toggle",
                            if ed.show_chip_adder { "Hide Add" } else { "+ Chip" },
                            INFO_COLOR,
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.editor.show_chip_adder = !app.editor.show_chip_adder;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .text_size(px(11.0))
                .text_color(rgb_hex(TEXT_MUTED))
                .child(format!("Owned: {}/200", chips.len()))
                .child(mini_pill("cs-0", format!("A: {used_a}/{cap}"), cur_set == 0, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_cur_chip_set(0), cx);
                })))
                .child(mini_pill("cs-1", format!("B: {used_b}/{cap}"), cur_set == 1, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_cur_chip_set(1), cx);
                })))
                .child(mini_pill("cs-2", format!("C: {used_c}/{cap}"), cur_set == 2, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_cur_chip_set(2), cx);
                }))),
        )
        .when(ed.show_chip_adder, |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.0))
                    .p(px(4.0))
                    .rounded(px(2.0))
                    .bg(rgb_hex(BG_PANEL))
                    .border_1()
                    .border_color(rgb_hex(BORDER_COLOR))
                    .child(mini_pill("ca-prev", "◀", false, cx.listener(|app, _, _, cx| {
                        let len = CHIPS.len();
                        app.editor.add_chip_idx = (app.editor.add_chip_idx + len - 1) % len;
                        cx.notify();
                    })))
                    .child(
                        div()
                            .w(px(150.0))
                            .text_size(px(11.5))
                            .text_color(rgb_hex(TEXT_PRIMARY))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(add_def.name),
                    )
                    .child(mini_pill("ca-next", "▶", false, cx.listener(|app, _, _, cx| {
                        app.editor.add_chip_idx = (app.editor.add_chip_idx + 1) % CHIPS.len();
                        cx.notify();
                    })))
                    .child(mini_pill("ca-lm", "Lv-", false, cx.listener(|app, _, _, cx| {
                        app.editor.add_chip_level = app.editor.add_chip_level.saturating_sub(1);
                        cx.notify();
                    })))
                    .child(div().text_size(px(11.5)).child(format!("+{add_lvl} ♦{add_min_cost}")))
                    .child(mini_pill("ca-lp", "Lv+", false, cx.listener(|app, _, _, cx| {
                        app.editor.add_chip_level = (app.editor.add_chip_level + 1).min(8);
                        cx.notify();
                    })))
                    .child(colored_button("ca-go", "Add", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                        let def = &CHIPS[app.editor.add_chip_idx.min(CHIPS.len() - 1)];
                        let lvl = app.editor.add_chip_level.min(chip_max_level(def.chip_id));
                        let (min_c, _) = chip_cost_range(def.chip_id, lvl);
                        let res = app
                            .editor
                            .save
                            .as_mut()
                            .map(|s| s.add_chip(def, lvl, min_c));
                        match res {
                            Some(Ok(_)) => {
                                app.editor.dirty = true;
                                app.set_editor_status(true, format!("Added {} +{lvl} (♦{min_c}).", def.name), cx);
                            }
                            Some(Err(err)) => {
                                app.set_editor_status(false, format!("{err:#}"), cx);
                            }
                            None => {}
                        }
                    }))),
            )
        })
        // Owned chip list
        .child(
            div()
                .id("ed-chips-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(2.0))
                .overflow_y_scroll()
                .children(chips.into_iter().map(|c| {
                    let slot = c.slot;
                    let (min_c, max_c) = chip_cost_range(c.chip_index, c.level);
                    let max_lvl = chip_max_level(c.chip_index);
                    let is_os = c.chip_index == OS_CHIP_ID;
                    let dia = if c.cost == min_c && max_c > min_c { "♦" } else { "" };
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(3.0))
                        .px(px(2.0))
                        .py(px(1.0))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(11.5))
                                .text_color(if is_os { rgb_hex(TITLE_COLOR) } else { rgb_hex(TEXT_PRIMARY) })
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .child(format!("{} +{}{} ", chip_name(c.chip_index), c.level, dia)),
                        )
                        .when(max_lvl > 0, |el| {
                            el.child(mini_pill(("clm", slot), "L-", false, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_chip_level(slot, c.level.saturating_sub(1)), cx);
                            })))
                            .child(mini_pill(("clp", slot), "L+", false, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_chip_level(slot, c.level + 1), cx);
                            })))
                        })
                        .when(max_c > min_c, |el| {
                            el.child(mini_pill(("ccm", slot), "-", false, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_chip_cost(slot, c.cost.saturating_sub(1)), cx);
                            })))
                        })
                        .child(
                            div()
                                .w(px(26.0))
                                .text_size(px(11.0))
                                .text_color(if c.cost == min_c { rgb_hex(VALUE_COLOR) } else { rgb_hex(TEXT_MUTED) })
                                .child(format!("[{}]", c.cost)),
                        )
                        .when(max_c > min_c, |el| {
                            el.child(mini_pill(("ccp", slot), "+", false, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_chip_cost(slot, c.cost + 1), cx);
                            })))
                        })
                        .children([(0usize, "A"), (1, "B"), (2, "C")].into_iter().map(|(si, slbl)| {
                            let eq = c.set_pos[si] >= 0;
                            mini_pill(("ceq", slot * 10 + si), slbl, eq, cx.listener(move |app, _, _, cx| {
                                let res = app.editor.save.as_mut().map(|s| s.toggle_chip_equip(slot, si));
                                match res {
                                    Some(Ok(_)) => {
                                        app.editor.dirty = true;
                                        cx.notify();
                                    }
                                    Some(Err(err)) => {
                                        app.set_editor_status(false, format!("{err:#}"), cx);
                                    }
                                    None => {}
                                }
                            }))
                        }))
                        .when(!is_os, |el| {
                            el.child(colored_button(("cdel", slot), "×", ERROR_COLOR, false, cx.listener(move |app, _, _, cx| {
                                let res = app.editor.save.as_mut().map(|s| s.delete_chip(slot));
                                match res {
                                    Some(Ok(())) => {
                                        app.editor.dirty = true;
                                        cx.notify();
                                    }
                                    Some(Err(err)) => {
                                        app.set_editor_status(false, format!("{err:#}"), cx);
                                    }
                                    None => {}
                                }
                            })))
                        })
                })),
        )
}

fn render_items(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let target_cat = match ed.item_tab {
        ItemTab::Consumable => ItemCategory::Consumable,
        ItemTab::Material => ItemCategory::Material,
        ItemTab::Key => ItemCategory::Key,
        ItemTab::Cosmetic => ItemCategory::Cosmetic,
        ItemTab::Fish => ItemCategory::Fish,
    };
    let is_single_unlock = matches!(target_cat, ItemCategory::Key | ItemCategory::Cosmetic);
    let rows: Vec<(i32, &'static str, i32)> = if target_cat == ItemCategory::Fish {
        FISH_ENTRIES
            .iter()
            .map(|f| (f.item_id, f.name, 99))
            .collect()
    } else {
        ITEMS
            .iter()
            .filter(|i| i.category == target_cat)
            .map(|i| (i.id, i.name, i.max_qty))
            .collect()
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(4.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(3.0))
                        .children([
                            (ItemTab::Consumable, "Consumables"),
                            (ItemTab::Material, "Materials"),
                            (ItemTab::Key, "Keys"),
                            (ItemTab::Cosmetic, "Cosmetics"),
                            (ItemTab::Fish, "Fish"),
                        ].into_iter().enumerate().map(|(i, (it, lbl))| {
                            mini_pill(("it-tab", i), lbl, ed.item_tab == it, cx.listener(move |app, _, _, cx| {
                                app.editor.item_tab = it;
                                cx.notify();
                            }))
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(3.0))
                        .child(colored_button(
                            "it-max-all",
                            if is_single_unlock { "Unlock All" } else { "All Max" },
                            VALUE_COLOR,
                            false,
                            cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| {
                                    if target_cat == ItemCategory::Fish {
                                        for f in FISH_ENTRIES {
                                            let _ = s.set_item_quantity(f.item_id, 99);
                                        }
                                    } else {
                                        for item in ITEMS.iter().filter(|i| i.category == target_cat) {
                                            let _ = s.set_item_quantity(item.id, item.max_qty);
                                        }
                                    }
                                }, cx);
                            }),
                        ))
                        .child(colored_button("it-zero-all", "Clear", 0x4a5568, false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| {
                                if target_cat == ItemCategory::Fish {
                                    for f in FISH_ENTRIES {
                                        let _ = s.set_item_quantity(f.item_id, 0);
                                    }
                                } else {
                                    for item in ITEMS.iter().filter(|i| i.category == target_cat) {
                                        let _ = s.set_item_quantity(item.id, 0);
                                    }
                                }
                            }, cx);
                        }))),
                ),
        )
        .child(
            div()
                .id("ed-items-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(2.0))
                .overflow_y_scroll()
                .children(rows.into_iter().map(|(id, name, max_q)| {
                    let qty = save.item_quantity(id);
                    if is_single_unlock {
                        return div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .px(px(3.0))
                            .py(px(1.5))
                            .rounded(px(2.0))
                            .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                            .child(checkbox(
                                ("ichk", id as usize),
                                name,
                                qty > 0,
                                cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| {
                                        let next = if s.item_quantity(id) > 0 { 0 } else { 1 };
                                        let _ = s.set_item_quantity(id, next);
                                    }, cx);
                                }),
                            ));
                    }
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(3.0))
                        .px(px(2.0))
                        .py(px(1.0))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(11.5))
                                .text_color(if qty > 0 { rgb_hex(TEXT_PRIMARY) } else { rgb_hex(TEXT_MUTED) })
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .child(name),
                        )
                        .child(mini_pill(("im10", id as usize), "-10", false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| { let _ = s.set_item_quantity(id, s.item_quantity(id) - 10); }, cx);
                        })))
                        .child(mini_pill(("im1", id as usize), "-", false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| { let _ = s.set_item_quantity(id, s.item_quantity(id) - 1); }, cx);
                        })))
                        .child(
                            div()
                                .w(px(26.0))
                                .text_size(px(11.5))
                                .text_color(if qty > 0 { rgb_hex(VALUE_COLOR) } else { rgb_hex(TEXT_MUTED) })
                                .child(format!("{qty}")),
                        )
                        .child(mini_pill(("ip1", id as usize), "+", false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| { let _ = s.set_item_quantity(id, s.item_quantity(id) + 1); }, cx);
                        })))
                        .child(mini_pill(("ip10", id as usize), "+10", false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| { let _ = s.set_item_quantity(id, s.item_quantity(id) + 10); }, cx);
                        })))
                        .child(mini_pill(("imax", id as usize), "Max", qty == max_q, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| { let _ = s.set_item_quantity(id, max_q); }, cx);
                        })))
                })),
        )
}

fn render_cosmetics(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    div()
        .id("ed-cosmetics-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(6.0))
        .overflow_y_scroll()
        .child(section_label("CHARACTER COSMETICS (AUTO-GRANTS REQUIRED ITEM)"))
        .children(["2B", "9S", "A2"].into_iter().enumerate().map(|(ci, cname)| {
            let outfit = save.equipped_outfit(ci);
            let outfit_name = OUTFITS.iter().find(|&&(id, _)| id == outfit).map(|&(_, n)| n).unwrap_or("Default");
            let acc = save.equipped_accessory(ci);
            let acc_name = ACCESSORIES.iter().find(|&&(id, _, _)| id == acc).map(|&(_, _, n)| n).unwrap_or("None");
            let spray = save.equipped_hair_spray(ci);
            let spray_name = HAIR_SPRAYS.iter().find(|&&(id, _)| id == spray).map(|&(_, n)| n).unwrap_or("Default");
            let dress = save.dress_module(ci);
            let dd_outfit = OpenDropdown::Outfit(ci);
            let dd_acc = OpenDropdown::Accessory(ci);
            let dd_spray = OpenDropdown::HairSpray(ci);
            let open_outfit = ed.open_dropdown == Some(dd_outfit);
            let open_acc = ed.open_dropdown == Some(dd_acc);
            let open_spray = ed.open_dropdown == Some(dd_spray);

            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(5.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(4.0))
                        .child(div().w(px(28.0)).text_size(px(12.0)).font_weight(FontWeight::BOLD).child(cname))
                        .child(mini_pill(("coutfit", ci), format!("Outfit: {outfit_name} ▾"), open_outfit || outfit != 0, cx.listener(move |app, _, _, cx| {
                            app.editor.open_dropdown = if app.editor.open_dropdown == Some(dd_outfit) { None } else { Some(dd_outfit) };
                            cx.notify();
                        })))
                        .child(mini_pill(("cacc", ci), format!("Acc: {acc_name} ▾"), open_acc || acc != 0, cx.listener(move |app, _, _, cx| {
                            app.editor.open_dropdown = if app.editor.open_dropdown == Some(dd_acc) { None } else { Some(dd_acc) };
                            cx.notify();
                        })))
                        .child(mini_pill(("cspray", ci), format!("Hair: {spray_name} ▾"), open_spray || spray != 0, cx.listener(move |app, _, _, cx| {
                            app.editor.open_dropdown = if app.editor.open_dropdown == Some(dd_spray) { None } else { Some(dd_spray) };
                            cx.notify();
                        })))
                        .child(checkbox(("cdress", ci), "Dress Module", dress, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| s.set_dress_module(ci, !s.dress_module(ci)), cx);
                        }))),
                )
                .when(open_outfit, |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(3.0))
                            .p(px(4.0))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_LIST))
                            .border_1()
                            .border_color(rgb_hex(INFO_COLOR))
                            .children(OUTFITS.iter().enumerate().map(|(oi, &(oid, oname))| {
                                mini_pill(("oo", ci * 10 + oi), oname, outfit == oid, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_equipped_outfit(ci, oid), cx);
                                    app.editor.open_dropdown = None;
                                    cx.notify();
                                }))
                            })),
                    )
                })
                .when(open_acc, |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(3.0))
                            .p(px(4.0))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_LIST))
                            .border_1()
                            .border_color(rgb_hex(INFO_COLOR))
                            .children(ACCESSORIES.iter().enumerate().map(|(ai, &(aid, _, aname))| {
                                mini_pill(("oa", ci * 100 + ai), aname, acc == aid, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_equipped_accessory(ci, aid), cx);
                                    app.editor.open_dropdown = None;
                                    cx.notify();
                                }))
                            })),
                    )
                })
                .when(open_spray, |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(3.0))
                            .p(px(4.0))
                            .rounded(px(2.0))
                            .bg(rgb_hex(BG_LIST))
                            .border_1()
                            .border_color(rgb_hex(INFO_COLOR))
                            .children(HAIR_SPRAYS.iter().enumerate().map(|(si, &(sid, sname))| {
                                mini_pill(("os", ci * 100 + si), sname, spray == sid, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_equipped_hair_spray(ci, sid), cx);
                                    app.editor.open_dropdown = None;
                                    cx.notify();
                                }))
                            })),
                    )
                })
        }))
        .child(section_label("POD SKINS & BULLET SKIN"))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(5.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .children(["Pod A", "Pod B", "Pod C"].into_iter().enumerate().map(|(pi, plbl)| {
                            let skin = save.equipped_pod_skin(pi);
                            let skin_name = POD_SKINS.iter().find(|&&(id, _)| id == skin).map(|&(_, n)| n).unwrap_or("Default");
                            let dd = OpenDropdown::PodSkin(pi);
                            let is_open = ed.open_dropdown == Some(dd);
                            mini_pill(("pskin", pi), format!("{plbl}: {skin_name} ▾"), is_open || skin != u32::MAX, cx.listener(move |app, _, _, cx| {
                                app.editor.open_dropdown = if app.editor.open_dropdown == Some(dd) { None } else { Some(dd) };
                                cx.notify();
                            }))
                        }))
                        .child(checkbox("gunskin", "Pod Bullet Skin", save.gun_skin(), cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_gun_skin(!s.gun_skin()), cx);
                        }))),
                )
                .when_some(
                    match ed.open_dropdown {
                        Some(OpenDropdown::PodSkin(pi)) => Some(pi),
                        _ => None,
                    },
                    |el, pi| {
                        let cur = save.equipped_pod_skin(pi);
                        el.child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(3.0))
                                .p(px(4.0))
                                .rounded(px(2.0))
                                .bg(rgb_hex(BG_LIST))
                                .border_1()
                                .border_color(rgb_hex(INFO_COLOR))
                                .children(POD_SKINS.iter().enumerate().map(|(si, &(sid, sname))| {
                                    mini_pill(("ops", pi * 100 + si), sname, cur == sid, cx.listener(move |app, _, _, cx| {
                                        app.mutate_editor(|s| s.set_equipped_pod_skin(pi, sid), cx);
                                        app.editor.open_dropdown = None;
                                        cx.notify();
                                    }))
                                })),
                        )
                    },
                ),
        )
}

fn render_unlocks(
    save: &EditableSave,
    ed: &SaveEditorState,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let arch_c = save.unlocked_archives_count();
    let pic_c = save.unlocked_picture_books_count();
    let fish_c = save.unlocked_fish_count();
    let all_fish = save.all_fish_unlocked();
    let all_enemies = save.all_enemies_unlocked();
    let all_radar = save.all_radar_unlocked();
    let all_tut = save.all_tutorials_unlocked();
    let all_nov = save.all_novels_unlocked();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(5.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(3.0))
                .children([
                    (UnlockTab::Overview, "Overview".to_string()),
                    (UnlockTab::Archives, format!("Archives ({arch_c}/{})", ARCHIVE_IDS.len())),
                    (UnlockTab::PictureBooks, format!("Books ({pic_c}/{})", PICTURE_BOOK_IDS.len())),
                    (UnlockTab::Fishing, format!("Fish ({fish_c}/{})", FISH_ENTRIES.len())),
                    (UnlockTab::UnitData, "Unit Data".to_string()),
                    (UnlockTab::Tutorials, "Tutorials".to_string()),
                ].into_iter().enumerate().map(|(i, (ut, lbl))| {
                    mini_pill(("ut-tab", i), lbl, ed.unlock_tab == ut, cx.listener(move |app, _, _, cx| {
                        app.editor.unlock_tab = ut;
                        cx.notify();
                    }))
                })),
        )
        .child(match ed.unlock_tab {
            UnlockTab::Overview => div()
                .id("ed-unlocks-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(6.0))
                .overflow_y_scroll()
                .child(section_label("ENDINGS (A–Z & △)"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(3.0))
                        .children(ENDINGS.iter().map(|&(bit, lbl)| {
                            let has = save.has_ending(bit);
                            mini_pill(("end", bit as usize), lbl, has, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_ending(bit, !s.has_ending(bit)), cx);
                            }))
                        }))
                        .child(colored_button("end-all", "All 27", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_all_endings(true), cx);
                        })))
                        .child(colored_button("end-none", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_all_endings(false), cx);
                        }))),
                )
                .child(section_label("ACCESS KEYS"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(10.0))
                        .children((0usize..3).map(|ki| {
                            let has = save.access_key(ki);
                            checkbox(("ak", ki), format!("Access Key {}", ki + 1), has, cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(|s| s.set_access_key(ki, !s.access_key(ki)), cx);
                            }))
                        })),
                )
                .child(section_label("POST-GAME FLAGS"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(10.0))
                        .child(checkbox("pg-debug-menu", "Debug Menu", save.debug_menu_unlocked(), cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_debug_menu_unlocked(!s.debug_menu_unlocked()), cx);
                        })))
                        .child(checkbox("pg-chapter-select", "Chapter Select", save.chapter_select_unlocked(), cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_chapter_select_unlocked(!s.chapter_select_unlocked()), cx);
                        })))
                        .child(checkbox("pg-trophy-shop", "Trophy Shop", save.trophy_shop_unlocked(), cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| s.set_trophy_shop_unlocked(!s.trophy_shop_unlocked()), cx);
                        }))),
                )
                .child(section_label("COMPLETION FLAGS & COLLECTIONS"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(6.0))
                        .child(colored_button(
                            "ul-arch",
                            format!("Archives ({arch_c}/{})", ARCHIVE_IDS.len()),
                            if arch_c >= ARCHIVE_IDS.len() { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| {
                                    let next = s.unlocked_archives_count() < ARCHIVE_IDS.len();
                                    s.set_all_archives(next);
                                }, cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-pics",
                            format!("Picture Books ({pic_c}/{})", PICTURE_BOOK_IDS.len()),
                            if pic_c >= PICTURE_BOOK_IDS.len() { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| {
                                    let next = s.unlocked_picture_books_count() < PICTURE_BOOK_IDS.len();
                                    s.set_all_picture_books(next);
                                }, cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-fish",
                            if all_fish { "Fish: 100%" } else { "Unlock All Fish" },
                            if all_fish { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_fish(!s.all_fish_unlocked()), cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-enemies",
                            if all_enemies { "Enemies & Intel: 100%" } else { "Unlock All Enemies" },
                            if all_enemies { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_enemies(!s.all_enemies_unlocked()), cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-radar",
                            if all_radar { "Map Radar: 100%" } else { "Unlock Radar Map" },
                            if all_radar { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_radar(!s.all_radar_unlocked()), cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-tut",
                            if all_tut { "Tutorials: 100%" } else { "Unlock Tutorials" },
                            if all_tut { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_tutorials(!s.all_tutorials_unlocked()), cx);
                            }),
                        ))
                        .child(colored_button(
                            "ul-nov",
                            if all_nov { "Novels Read: 100%" } else { "Mark Novels Read" },
                            if all_nov { SUCCESS_COLOR } else { INFO_COLOR },
                            false,
                            cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_novels(!s.all_novels_unlocked()), cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .pt(px(4.0))
                        .child(colored_button("ul-everything", "Unlock Everything (100%)", VALUE_COLOR, false, cx.listener(|app, _, _, cx| {
                            app.mutate_editor(|s| {
                                s.unlock_all_weapons(true);
                                s.unlock_all_pod_programs();
                                s.set_chip_storage_tier(CHIP_STORAGE_TIERS.len() - 1);
                                s.set_all_endings(true);
                                s.set_all_archives(true);
                                s.set_all_picture_books(true);
                                s.set_all_fish(true);
                                s.set_all_enemies(true);
                                s.set_all_radar(true);
                                s.set_all_tutorials(true);
                                s.set_all_novels(true);
                                s.set_chapter_select_unlocked(true);
                                s.set_trophy_shop_unlocked(true);
                                for k in 0..3 {
                                    s.set_access_key(k, true);
                                }
                            }, cx);
                        }))),
                )
                .into_any_element(),
            UnlockTab::Archives => div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(4.0))
                .overflow_hidden()
                .child(
                    div().flex().flex_row().items_center().justify_between()
                        .child(section_label("INDIVIDUAL ARCHIVES (61)"))
                        .child(div().flex().flex_row().gap(px(4.0))
                            .child(colored_button("ar-all", "Unlock All", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_archives(true), cx);
                            })))
                            .child(colored_button("ar-clr", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_archives(false), cx);
                            })))),
                )
                .child(
                    div()
                        .id("ed-arch-scroll")
                        .flex().flex_col().flex_1().gap(px(2.0)).overflow_y_scroll()
                        .children(ARCHIVE_ENTRIES.iter().enumerate().map(|(idx, &(aid, label))| {
                            let owned = save.archive_unlocked(aid);
                            div().px(px(3.0)).py(px(1.5)).rounded(px(2.0)).hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                .child(checkbox(("ar", idx), format!("{label} ({aid})"), owned, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_archive_unlocked(aid, !s.archive_unlocked(aid)), cx);
                                })))
                        })),
                )
                .into_any_element(),
            UnlockTab::PictureBooks => div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(4.0))
                .overflow_hidden()
                .child(
                    div().flex().flex_row().items_center().justify_between()
                        .child(section_label("PICTURE BOOKS (11)"))
                        .child(div().flex().flex_row().gap(px(4.0))
                            .child(colored_button("pb-all", "Unlock All", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_picture_books(true), cx);
                            })))
                            .child(colored_button("pb-clr", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_picture_books(false), cx);
                            })))),
                )
                .child(
                    div()
                        .id("ed-pic-scroll")
                        .flex().flex_col().flex_1().gap(px(2.0)).overflow_y_scroll()
                        .children(PICTURE_BOOK_ENTRIES.iter().enumerate().map(|(idx, &(pid, label))| {
                            let owned = save.picture_book_unlocked(pid);
                            div().px(px(3.0)).py(px(1.5)).rounded(px(2.0)).hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                .child(checkbox(("pb", idx), format!("{label} ({pid})"), owned, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_picture_book_unlocked(pid, !s.picture_book_unlocked(pid)), cx);
                                })))
                        })),
                )
                .into_any_element(),
            UnlockTab::Fishing => div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(4.0))
                .overflow_hidden()
                .child(
                    div().flex().flex_row().items_center().justify_between()
                        .child(section_label("FISHING ENCYCLOPEDIA (41)"))
                        .child(div().flex().flex_row().gap(px(4.0))
                            .child(colored_button("fs-all", "Unlock All", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_fish(true), cx);
                            })))
                            .child(colored_button("fs-clr", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_fish(false), cx);
                            })))),
                )
                .child(
                    div()
                        .id("ed-fish-scroll")
                        .flex().flex_col().flex_1().gap(px(2.0)).overflow_y_scroll()
                        .children(FISH_ENTRIES.iter().map(|f| {
                            let fi = f.index;
                            let owned = save.fish_unlocked(fi);
                            div().px(px(3.0)).py(px(1.5)).rounded(px(2.0)).hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                .child(checkbox(("fs", fi), format!("#{:02} {}", fi + 1, f.name), owned, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| s.set_fish_unlocked(fi, !s.fish_unlocked(fi)), cx);
                                })))
                        })),
                )
                .into_any_element(),
            UnlockTab::UnitData => div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(4.0))
                .overflow_hidden()
                .child(
                    div().flex().flex_row().items_center().justify_between()
                        .child(section_label("UNIT DATA / ENEMIES"))
                        .child(div().flex().flex_row().gap(px(4.0))
                            .child(colored_button("ud-all", "Unlock All", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_enemies(true), cx);
                            })))
                            .child(colored_button("ud-clr", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_enemies(false), cx);
                            })))),
                )
                .child(
                    div()
                        .id("ed-unit-scroll")
                        .flex().flex_col().flex_1().gap(px(2.0)).overflow_y_scroll()
                        .children(UNIT_DATA_GROUPS.iter().enumerate().map(|(idx, &(word_i, label, mask))| {
                            let owned = save.enemy_group_unlocked(word_i, mask);
                            div().px(px(3.0)).py(px(2.0)).rounded(px(2.0)).hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                .child(checkbox(("ud", idx), label, owned, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| {
                                        let next = !s.enemy_group_unlocked(word_i, mask);
                                        s.set_enemy_group_unlocked(word_i, mask, next);
                                    }, cx);
                                })))
                        })),
                )
                .into_any_element(),
            UnlockTab::Tutorials => div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(4.0))
                .overflow_hidden()
                .child(
                    div().flex().flex_row().items_center().justify_between()
                        .child(section_label("TUTORIALS"))
                        .child(div().flex().flex_row().gap(px(4.0))
                            .child(colored_button("tt-all", "Unlock All", SUCCESS_COLOR, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_tutorials(true), cx);
                            })))
                            .child(colored_button("tt-clr", "Clear", 0x4a5568, false, cx.listener(|app, _, _, cx| {
                                app.mutate_editor(|s| s.set_all_tutorials(false), cx);
                            })))),
                )
                .child(
                    div()
                        .id("ed-tut-scroll")
                        .flex().flex_col().flex_1().gap(px(2.0)).overflow_y_scroll()
                        .children(TUTORIAL_ENTRIES.iter().enumerate().map(|(idx, &(word_i, bit, label))| {
                            let owned = save.tutorial_unlocked(word_i, bit);
                            div().px(px(3.0)).py(px(1.5)).rounded(px(2.0)).hover(|s| s.bg(rgb_hex(BG_ROW_HOVER)))
                                .child(checkbox(("tt", idx), label, owned, cx.listener(move |app, _, _, cx| {
                                    app.mutate_editor(|s| {
                                        let next = !s.tutorial_unlocked(word_i, bit);
                                        s.set_tutorial_unlocked(word_i, bit, next);
                                    }, cx);
                                })))
                        })),
                )
                .into_any_element(),
        })
}
