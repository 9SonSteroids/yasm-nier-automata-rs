use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{Context, CursorStyle, Entity, FontWeight, SharedString, div, px};

use crate::paths::AppPaths;
use crate::save_catalog::{
    ACCESSORIES, ARCHIVE_IDS, BUDDY_STYLES, CHIP_STORAGE_TIERS, CHIPS, DIFFICULTIES, ENDINGS,
    HAIR_SPRAYS, ITEMS, ItemCategory, OUTFITS, PICTURE_BOOK_IDS, POD_PROGRAMS, POD_SKINS, WEAPONS,
    chip_cost_range, chip_max_level, chip_name, pod_program_name, weapon_name,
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
    show_chip_adder: bool,
    add_chip_idx: usize,
    add_chip_level: u32,
    pub name_input: Entity<TextInput>,
    pub last_msg: Option<(bool, String)>,
}

impl SaveEditorState {
    pub fn new(cx: &mut Context<super::app_view::YasmApp>) -> Self {
        let name_input = cx.new(|cx| TextInput::new("Save name", 33, cx));
        Self {
            target: EditorTarget::GameSlot(0),
            save: None,
            dirty: false,
            tab: EditorTab::Core,
            item_tab: ItemTab::Consumable,
            show_chip_adder: false,
            add_chip_idx: 0,
            add_chip_level: 8,
            name_input,
            last_msg: None,
        }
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
        self.last_msg = None;
        self.name_input.update(cx, |input, cx| input.set_value(save_name, cx));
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
                    EditorTab::Weapons => render_weapons(save, cx).into_any_element(),
                    EditorTab::Pods => render_pods(save, cx).into_any_element(),
                    EditorTab::Chips => render_chips(save, ed, cx).into_any_element(),
                    EditorTab::Items => render_items(save, ed, cx).into_any_element(),
                    EditorTab::Cosmetics => render_cosmetics(save, cx).into_any_element(),
                    EditorTab::Unlocks => render_unlocks(save, cx).into_any_element(),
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
    let chapter = save.chapter();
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
        // Money
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Money"))
                .child(
                    div()
                        .w(px(86.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb_hex(VALUE_COLOR))
                        .child(format!("{money} G")),
                )
                .children([
                    ("m-0", "0", 0),
                    ("m-m10k", "-10k", money - 10_000),
                    ("m-p10k", "+10k", money + 10_000),
                    ("m-p100k", "+100k", money + 100_000),
                    ("m-p1m", "+1M", money + 1_000_000),
                    ("m-max", "MAX", MAX_MONEY),
                ].into_iter().map(|(id, lbl, val)| {
                    mini_pill(id, lbl, false, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor(|s| s.set_money(val), cx);
                    }))
                })),
        )
        // EXP
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("EXP"))
                .child(
                    div()
                        .w(px(86.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb_hex(INFO_COLOR))
                        .child(format!("{exp}")),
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
                        app.mutate_editor(|s| s.set_exp(val), cx);
                    }))
                })),
        )
        // Chapter & Playtime
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(div().w(px(64.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child("Chapter"))
                .child(mini_pill("ch-m", "-", false, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_chapter(s.chapter() - 1), cx);
                })))
                .child(div().w(px(28.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_PRIMARY)).child(format!("{chapter:02}")))
                .child(mini_pill("ch-p", "+", false, cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_chapter(s.chapter() + 1), cx);
                })))
                .child(div().pl(px(10.0)).text_size(px(12.0)).text_color(rgb_hex(TEXT_MUTED)).child(format!("Time: {hours}h {mins:02}m")))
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

fn cycle_weapon_id(save: &EditableSave, cur: i32, allow_empty: bool) -> i32 {
    let mut pool: Vec<i32> = Vec::new();
    if allow_empty {
        pool.push(0);
    }
    pool.push(1000); // Bare fists
    for w in WEAPONS {
        if save.weapon_owned(w.slot_index) {
            pool.push(w.id);
        }
    }
    let idx = pool.iter().position(|&id| id == cur).unwrap_or(0);
    pool[(idx + 1) % pool.len()]
}

fn render_weapons(
    save: &EditableSave,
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
        // Equipped loadouts (click to cycle owned)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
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
                        mini_pill(
                            ("eq2b", i),
                            format!("{tag}: {}", weapon_name(wid)),
                            false,
                            cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(
                                    |s| {
                                        let next = cycle_weapon_id(s, s.equipped_weapon_raw(0, set_i * 2 + hand_i), true);
                                        s.set_equipped_weapon(0, set_i, hand_i, next);
                                    },
                                    cx,
                                );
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
                        mini_pill(
                            ("eq9s", i),
                            format!("{tag}: {}", weapon_name(wid)),
                            false,
                            cx.listener(move |app, _, _, cx| {
                                app.mutate_editor(
                                    |s| {
                                        let next = cycle_weapon_id(s, s.equipped_weapon_raw(1, set_i * 2 + hand_i), true);
                                        s.set_equipped_weapon(1, set_i, hand_i, next);
                                    },
                                    cx,
                                );
                            }),
                        )
                    }),
                ),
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
        .child(section_label("PODS (LEVEL & EQUIPPED PROGRAM)"))
        .children(["Pod A", "Pod B", "Pod C"].into_iter().enumerate().map(|(pod_idx, label)| {
            let lvl = save.pod_level(pod_idx);
            let prog = save.equipped_pod_program(pod_idx);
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
                .child(div().w(px(46.0)).text_size(px(12.0)).font_weight(FontWeight::SEMIBOLD).child(label))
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
    };
    let filtered: Vec<_> = ITEMS.iter().filter(|i| i.category == target_cat).collect();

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
                        .gap(px(3.0))
                        .children([
                            (ItemTab::Consumable, "Consumables"),
                            (ItemTab::Material, "Materials"),
                            (ItemTab::Key, "Keys"),
                            (ItemTab::Cosmetic, "Cosmetics"),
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
                        .child(colored_button("it-max-all", "All Max", VALUE_COLOR, false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| {
                                for item in ITEMS.iter().filter(|i| i.category == target_cat) {
                                    let _ = s.set_item_quantity(item.id, item.max_qty);
                                }
                            }, cx);
                        })))
                        .child(colored_button("it-zero-all", "Clear", 0x4a5568, false, cx.listener(move |app, _, _, cx| {
                            app.mutate_editor(|s| {
                                for item in ITEMS.iter().filter(|i| i.category == target_cat) {
                                    let _ = s.set_item_quantity(item.id, 0);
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
                .children(filtered.into_iter().map(|item| {
                    let id = item.id;
                    let max_q = item.max_qty;
                    let qty = save.item_quantity(id);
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
                                .child(item.name),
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
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .p(px(5.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .child(div().w(px(28.0)).text_size(px(12.0)).font_weight(FontWeight::BOLD).child(cname))
                .child(mini_pill(("coutfit", ci), format!("Outfit: {outfit_name}"), outfit != 0, cx.listener(move |app, _, _, cx| {
                    app.mutate_editor(|s| s.set_equipped_outfit(ci, (s.equipped_outfit(ci) + 1) % 4), cx);
                })))
                .child(mini_pill(("cacc", ci), format!("Acc: {acc_name}"), acc != 0, cx.listener(move |app, _, _, cx| {
                    app.mutate_editor(|s| {
                        let idx = ACCESSORIES.iter().position(|&(id, _, _)| id == s.equipped_accessory(ci)).unwrap_or(0);
                        let next_id = ACCESSORIES[(idx + 1) % ACCESSORIES.len()].0;
                        s.set_equipped_accessory(ci, next_id);
                    }, cx);
                })))
                .child(mini_pill(("cspray", ci), format!("Hair: {spray_name}"), spray != 0, cx.listener(move |app, _, _, cx| {
                    app.mutate_editor(|s| s.set_equipped_hair_spray(ci, (s.equipped_hair_spray(ci) + 1) % 20), cx);
                })))
                .child(checkbox(("cdress", ci), "Dress Module", dress, cx.listener(move |app, _, _, cx| {
                    app.mutate_editor(|s| s.set_dress_module(ci, !s.dress_module(ci)), cx);
                })))
        }))
        .child(section_label("POD SKINS & BULLET SKIN"))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .p(px(5.0))
                .rounded(px(2.0))
                .bg(rgb_hex(BG_PANEL))
                .border_1()
                .border_color(rgb_hex(BORDER_COLOR))
                .children(["Pod A", "Pod B", "Pod C"].into_iter().enumerate().map(|(pi, plbl)| {
                    let skin = save.equipped_pod_skin(pi);
                    let skin_name = POD_SKINS.iter().find(|&&(id, _)| id == skin).map(|&(_, n)| n).unwrap_or("Default");
                    mini_pill(("pskin", pi), format!("{plbl}: {skin_name}"), skin != u32::MAX, cx.listener(move |app, _, _, cx| {
                        app.mutate_editor(|s| {
                            let idx = POD_SKINS.iter().position(|&(id, _)| id == s.equipped_pod_skin(pi)).unwrap_or(0);
                            let next = POD_SKINS[(idx + 1) % POD_SKINS.len()].0;
                            s.set_equipped_pod_skin(pi, next);
                        }, cx);
                    }))
                }))
                .child(checkbox("gunskin", "Pod Bullet Skin", save.gun_skin(), cx.listener(|app, _, _, cx| {
                    app.mutate_editor(|s| s.set_gun_skin(!s.gun_skin()), cx);
                }))),
        )
}

fn render_unlocks(
    save: &EditableSave,
    cx: &mut Context<super::app_view::YasmApp>,
) -> impl IntoElement {
    let arch_c = save.unlocked_archives_count();
    let pic_c = save.unlocked_picture_books_count();
    let all_fish = save.all_fish_unlocked();
    let all_enemies = save.all_enemies_unlocked();
    let all_radar = save.all_radar_unlocked();
    let all_tut = save.all_tutorials_unlocked();
    let all_nov = save.all_novels_unlocked();

    div()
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
}
