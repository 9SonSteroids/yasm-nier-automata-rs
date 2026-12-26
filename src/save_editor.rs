use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::save_catalog::{
    ACCESSORIES, ARCHIVE_IDS, CHIP_STORAGE_TIERS, ChipDef, ENEMY_INTEL_100_MASK,
    ENEMY_LIST_100_MASK, FISH_CAUGHT_PD_100_MASK, FISH_CAUGHT_SD_100_MASK, NOVEL_READ_100_MASK,
    PICTURE_BOOK_IDS, POD_PROGRAMS, RADAR_AREAS_100_MASK, TUTORIALS_100_MASK, WEAPONS,
    chip_cost_range, chip_max_level, chip_storage_capacity, item_max_qty,
};
use crate::save_info::SAVE_LENGTH;

// File header before SaveData struct (12 bytes: 4B unknown + 4B SteamID + 4B header flags)
const HDR: usize = 12;

// SaveData offsets (relative to SaveData start)
const OFF_SIG: usize = 0;
const OFF_VERSION: usize = 2;
const OFF_PLAYED_SECONDS: usize = 24;
const OFF_CHAPTER: usize = 32;
const OFF_ENDINGS: usize = 36;
const OFF_NAME: usize = 40;
const NAME_U16_LEN: usize = 34;
const OFF_FISH_SD: usize = 197_888;

// PlayerData base offset inside SaveData
const PD: usize = 197_984;
const PD_MONEY: usize = PD;
const PD_ITEMS: usize = PD + 4;
const ITEMS_COUNT: usize = 256;
const ITEM_STRIDE: usize = 12;
const ITEM_STATUS_ACTIVE: i32 = 0x70000;

const PD_WEAPONS: usize = PD + 6_148;
const WEAPONS_COUNT: usize = 80;
const WEAPON_STRIDE: usize = 20;

const PD_ACTIVE_SKILLS: usize = PD + 7_752;
const ACTIVE_SKILL_STRIDE: usize = 8;

const PD_CUR_CHIP_SET: usize = PD + 8_008;
const PD_CHIP_STORAGE_MASK: usize = PD + 8_012;
const PD_PLUGIN_CHIPS: usize = PD + 8_016;
const PLUGIN_CHIPS_COUNT: usize = 300;
const PLUGIN_CHIP_MAX_OWNED: usize = 200;
const PLUGIN_CHIP_STRIDE: usize = 48;
const PD_OBTAINED_CHIP_FLAGS: usize = PD + 22_416;

const PD_ARCHIVES: usize = PD + 30_656;
const ARCHIVES_COUNT: usize = 96;
const ARCHIVE_STRIDE: usize = 12;

const PD_PICTURES: usize = PD + 31_808;
const PICTURES_COUNT: usize = 64;
const PICTURE_STRIDE: usize = 8;

const PD_DRESS_MODULE: usize = PD + 32_368;
const PD_HAS_ACCESSORY: usize = PD + 32_380;
const PD_EQUIPPED_ACCESSORY: usize = PD + 32_392;
const PD_EQUIPPED_OUTFIT: usize = PD + 32_404;

const PD_TOTAL_ITEMS_USED: usize = PD + 32_748;
const PD_ITEM_GET_COUNT: usize = PD + 32_752;
const PD_HACKING_CLEAR_COUNT: usize = PD + 32_756;
const PD_DEATH_COUNT: usize = PD + 32_760;
const PD_TOTAL_ENEMY_KILLS: usize = PD + 32_772;
const PD_ENEMY_LIST_UNLOCKED: usize = PD + 32_776;
const PD_ENEMY_LIST_VIEWED: usize = PD + 32_832;
const PD_ENEMY_INTEL_UNLOCKED: usize = PD + 32_860;
const PD_ENEMY_INTEL_READ: usize = PD + 32_868;
const PD_FISH_CAUGHT: usize = PD + 32_876;
const PD_FISH_READ: usize = PD + 32_884;
const PD_AUTO_CHIPS_ON: usize = PD + 32_892;
const PD_NOVEL_READ: usize = PD + 32_896;
const PD_POD_SKIN: usize = PD + 32_900;
const PD_HAIR_SPRAY: usize = PD + 33_040;
const PD_GUN_SKIN: usize = PD + 33_043;
const PD_TOTAL_HACKED: usize = PD + 33_056;
const PD_TOTAL_SUBJUGATED: usize = PD + 33_060;

const PD_EQUIPPED_WEAPONS: usize = PD + 33_160;
const PD_EXP: usize = PD + 33_200;
const PD_POD_LEVEL: usize = PD + 33_212;
const PD_EQUIPPED_POD_PROGRAMS: usize = PD + 33_224;

// UnkwnSaveData1 base offset
const U1: usize = 231_440;
const U1_TUTORIAL_UNLOCKED: usize = U1 + 3_296;
const U1_TUTORIAL_DIALOG_SEEN: usize = U1 + 3_304;
const U1_TUTORIAL_READ: usize = U1 + 3_312;
const U1_PROGRESS_FLAGS: usize = U1 + 3_320;
const U1_RADAR_AREAS: usize = U1 + 3_328;

const PROGRESS_BIT_DEBUG_MENU: u32 = 0x8000_0000 >> 4; // 0x0800_0000
const PROGRESS_BIT_CHAPTER_SELECT: u32 = 0x8000_0000 >> 5; // 0x0400_0000
const PROGRESS_BIT_TROPHY_SHOP: u32 = 0x8000_0000 >> 30; // 0x0000_0002
const DEBUG_TUTORIAL_UNLOCKED_BIT: u32 = 0x8000_0000 >> 17; // 0x0000_4000
const DEBUG_TUTORIAL_DIALOG_SEEN_BIT: u32 = 0x8000_0000 >> 13; // 0x0004_0000

// SaveDataPhase base offset
const PH: usize = 234_976;
const PH_ACCESS_KEYS: usize = PH + 148;

// SettingsExt base offset
const ST: usize = 235_328;
const ST_DIFFICULTY: usize = ST;
const ST_BUDDY_STYLE: usize = ST + 4;
const ST_MINIMAP_ROT: usize = ST + 8;
const ST_SUICIDE: usize = ST + 12;
const ST_MUSIC_VOL: usize = ST + 32;
const ST_SFX_VOL: usize = ST + 36;
const ST_VOICE_VOL: usize = ST + 40;

pub const MAX_MONEY: i32 = 9_999_999;
pub const MAX_EXP: i32 = 9_999_999;
pub const OS_CHIP_ID: i32 = 42;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedChip {
    pub slot: usize,
    pub chip_index: i32,
    pub level: u32,
    pub cost: u32,
    pub set_pos: [i32; 3],
}

#[derive(Clone, Debug)]
pub struct EditableSave {
    data: Vec<u8>,
}

impl EditableSave {
    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        if data.len() != SAVE_LENGTH {
            bail!(
                "Invalid save file size: expected {SAVE_LENGTH} bytes, got {}",
                data.len()
            );
        }
        let save = Self { data };
        let sig = save.read_u16(OFF_SIG);
        let ver = save.read_u16(OFF_VERSION);
        if sig != 0x5954 || (ver & 0xff00) != 0x0900 {
            bail!("Invalid NieR: Automata save signature (sig=0x{sig:04X}, ver=0x{ver:04X})");
        }
        Ok(save)
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)
            .with_context(|| format!("Failed to read save '{}'", path.display()))?;
        Self::from_bytes(bytes)
    }

    pub fn to_file(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory '{}'", parent.display()))?;
        }
        fs::write(path, &self.data)
            .with_context(|| format!("Failed to write save '{}'", path.display()))?;
        Ok(())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    // --- Primitive little-endian helpers ---
    fn read_u16(&self, off: usize) -> u16 {
        let b = &self.data[HDR + off..HDR + off + 2];
        u16::from_le_bytes([b[0], b[1]])
    }
    fn write_u16(&mut self, off: usize, v: u16) {
        self.data[HDR + off..HDR + off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn read_i32(&self, off: usize) -> i32 {
        let b = &self.data[HDR + off..HDR + off + 4];
        i32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn write_i32(&mut self, off: usize, v: i32) {
        self.data[HDR + off..HDR + off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn read_u32(&self, off: usize) -> u32 {
        let b = &self.data[HDR + off..HDR + off + 4];
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn write_u32(&mut self, off: usize, v: u32) {
        self.data[HDR + off..HDR + off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn read_u64(&self, off: usize) -> u64 {
        let b = &self.data[HDR + off..HDR + off + 8];
        u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    }
    fn write_u64(&mut self, off: usize, v: u64) {
        self.data[HDR + off..HDR + off + 8].copy_from_slice(&v.to_le_bytes());
    }

    // --- Core / Header / Settings / Stats ---
    pub fn name(&self) -> String {
        let mut units = Vec::with_capacity(NAME_U16_LEN);
        for i in 0..NAME_U16_LEN {
            let u = self.read_u16(OFF_NAME + i * 2);
            if u == 0 {
                break;
            }
            units.push(u);
        }
        String::from_utf16_lossy(&units)
    }

    pub fn set_name(&mut self, new_name: &str) {
        let encoded: Vec<u16> = new_name.encode_utf16().take(NAME_U16_LEN - 1).collect();
        for i in 0..NAME_U16_LEN {
            let v = encoded.get(i).copied().unwrap_or(0);
            self.write_u16(OFF_NAME + i * 2, v);
        }
    }

    pub fn money(&self) -> i32 {
        self.read_i32(PD_MONEY)
    }
    pub fn set_money(&mut self, v: i32) {
        self.write_i32(PD_MONEY, v.clamp(0, MAX_MONEY));
    }

    pub fn exp(&self) -> i32 {
        self.read_i32(PD_EXP)
    }
    pub fn set_exp(&mut self, v: i32) {
        self.write_i32(PD_EXP, v.clamp(0, MAX_EXP));
    }

    pub fn chapter(&self) -> i32 {
        self.read_i32(OFF_CHAPTER)
    }
    pub fn set_chapter(&mut self, v: i32) {
        self.write_i32(OFF_CHAPTER, v.clamp(-1, 17));
    }

    pub fn played_seconds(&self) -> u64 {
        self.read_u64(OFF_PLAYED_SECONDS)
    }
    pub fn set_played_seconds(&mut self, v: u64) {
        self.write_u64(OFF_PLAYED_SECONDS, v);
    }

    pub fn difficulty(&self) -> i32 {
        self.read_i32(ST_DIFFICULTY)
    }
    pub fn set_difficulty(&mut self, v: i32) {
        self.write_i32(ST_DIFFICULTY, v.clamp(0, 3));
    }

    pub fn buddy_style(&self) -> i32 {
        self.read_i32(ST_BUDDY_STYLE)
    }
    pub fn set_buddy_style(&mut self, v: i32) {
        self.write_i32(ST_BUDDY_STYLE, v.clamp(0, 5));
    }

    pub fn minimap_rotation(&self) -> bool {
        self.read_i32(ST_MINIMAP_ROT) != 0
    }
    pub fn set_minimap_rotation(&mut self, on: bool) {
        self.write_i32(ST_MINIMAP_ROT, i32::from(on));
    }

    pub fn suicide_enabled(&self) -> bool {
        self.read_i32(ST_SUICIDE) != 0
    }
    pub fn set_suicide_enabled(&mut self, on: bool) {
        self.write_i32(ST_SUICIDE, i32::from(on));
    }

    pub fn music_volume(&self) -> u32 {
        self.read_u32(ST_MUSIC_VOL)
    }
    pub fn set_music_volume(&mut self, v: u32) {
        self.write_u32(ST_MUSIC_VOL, v.min(10));
    }
    pub fn sfx_volume(&self) -> u32 {
        self.read_u32(ST_SFX_VOL)
    }
    pub fn set_sfx_volume(&mut self, v: u32) {
        self.write_u32(ST_SFX_VOL, v.min(10));
    }
    pub fn voice_volume(&self) -> u32 {
        self.read_u32(ST_VOICE_VOL)
    }
    pub fn set_voice_volume(&mut self, v: u32) {
        self.write_u32(ST_VOICE_VOL, v.min(10));
    }

    pub fn auto_chips_on(&self) -> bool {
        self.read_i32(PD_AUTO_CHIPS_ON) != 0
    }
    pub fn set_auto_chips_on(&mut self, on: bool) {
        self.write_i32(PD_AUTO_CHIPS_ON, i32::from(on));
    }

    // Counters / stats
    pub fn death_count(&self) -> u32 {
        self.read_u32(PD_DEATH_COUNT)
    }
    pub fn set_death_count(&mut self, v: u32) {
        self.write_u32(PD_DEATH_COUNT, v);
    }
    pub fn total_enemy_kills(&self) -> i32 {
        self.read_i32(PD_TOTAL_ENEMY_KILLS)
    }
    pub fn set_total_enemy_kills(&mut self, v: i32) {
        self.write_i32(PD_TOTAL_ENEMY_KILLS, v.max(0));
    }
    pub fn total_hacked(&self) -> u32 {
        self.read_u32(PD_TOTAL_HACKED)
    }
    pub fn set_total_hacked(&mut self, v: u32) {
        self.write_u32(PD_TOTAL_HACKED, v);
    }
    pub fn total_items_used(&self) -> u32 {
        self.read_u32(PD_TOTAL_ITEMS_USED)
    }
    pub fn set_total_items_used(&mut self, v: u32) {
        self.write_u32(PD_TOTAL_ITEMS_USED, v);
    }
    pub fn item_get_count(&self) -> u32 {
        self.read_u32(PD_ITEM_GET_COUNT)
    }
    pub fn hacking_clear_count(&self) -> u32 {
        self.read_u32(PD_HACKING_CLEAR_COUNT)
    }
    pub fn total_subjugated(&self) -> u32 {
        self.read_u32(PD_TOTAL_SUBJUGATED)
    }

    // --- Weapons ---
    pub fn weapon_owned(&self, slot_index: usize) -> bool {
        if slot_index >= WEAPONS_COUNT {
            return false;
        }
        let id = self.read_i32(PD_WEAPONS + slot_index * WEAPON_STRIDE);
        id > 0
    }

    pub fn weapon_level(&self, slot_index: usize) -> u32 {
        if slot_index >= WEAPONS_COUNT {
            return 1;
        }
        self.read_u32(PD_WEAPONS + slot_index * WEAPON_STRIDE + 4)
            .clamp(1, 4)
    }

    pub fn weapon_kills(&self, slot_index: usize) -> u32 {
        if slot_index >= WEAPONS_COUNT {
            return 0;
        }
        self.read_u32(PD_WEAPONS + slot_index * WEAPON_STRIDE + 16)
    }

    pub fn owned_weapons_count(&self) -> usize {
        WEAPONS.iter().filter(|w| self.weapon_owned(w.slot_index)).count()
    }

    pub fn set_weapon_owned(&mut self, slot_index: usize, owned: bool) {
        let Some(def) = WEAPONS.iter().find(|w| w.slot_index == slot_index) else {
            return;
        };
        let base = PD_WEAPONS + slot_index * WEAPON_STRIDE;
        if owned {
            if self.read_i32(base) <= 0 {
                self.write_i32(base, def.id);
                self.write_u32(base + 4, 1);
                self.write_i32(base + 8, 1);
                self.write_i32(base + 12, 1);
            }
        } else {
            self.write_i32(base, -1);
            self.write_u32(base + 4, 1);
            self.write_i32(base + 8, 1);
            self.write_i32(base + 12, 1);
            self.write_u32(base + 16, 0);
            // Never leave an unowned weapon equipped.
            for char_idx in 0..2 {
                for hand_slot in 0..4 {
                    if self.equipped_weapon_raw(char_idx, hand_slot) == def.id {
                        self.write_i32(PD_EQUIPPED_WEAPONS + (char_idx * 5 + hand_slot) * 4, 0);
                    }
                }
            }
        }
    }

    pub fn set_weapon_level(&mut self, slot_index: usize, level: u32) {
        if slot_index >= WEAPONS_COUNT || !self.weapon_owned(slot_index) {
            return;
        }
        self.write_u32(
            PD_WEAPONS + slot_index * WEAPON_STRIDE + 4,
            level.clamp(1, 4),
        );
    }

    #[allow(dead_code)]
    pub fn set_weapon_kills(&mut self, slot_index: usize, kills: u32) {
        if slot_index >= WEAPONS_COUNT || !self.weapon_owned(slot_index) {
            return;
        }
        self.write_u32(PD_WEAPONS + slot_index * WEAPON_STRIDE + 16, kills);
    }

    pub fn unlock_all_weapons(&mut self, max_level: bool) {
        for w in WEAPONS {
            self.set_weapon_owned(w.slot_index, true);
            if max_level {
                self.set_weapon_level(w.slot_index, 4);
            }
        }
    }

    pub fn equipped_weapon_raw(&self, char_idx: usize, hand_slot: usize) -> i32 {
        self.read_i32(PD_EQUIPPED_WEAPONS + (char_idx.min(1) * 5 + hand_slot.min(4)) * 4)
    }

    /// Logical equip matching `EquipSelectedWeaponToSlot @ 0x0090c460`.
    /// `char_idx`: 0 = 2B/A2, 1 = 9S. `set_idx`: 0/1. `hand_idx`: 0=Light, 1=Heavy.
    pub fn set_equipped_weapon(
        &mut self,
        char_idx: usize,
        set_idx: usize,
        hand_idx: usize,
        weapon_id: i32,
    ) {
        if char_idx > 1 || set_idx > 1 || hand_idx > 1 {
            return;
        }
        // 9S has no heavy weapon slot on Set 1.
        if char_idx == 1 && set_idx == 0 && hand_idx == 1 {
            return;
        }
        let valid = weapon_id == 0
            || weapon_id == 1000
            || WEAPONS
                .iter()
                .find(|w| w.id == weapon_id)
                .is_some_and(|w| self.weapon_owned(w.slot_index));
        if !valid {
            return;
        }

        let slot = set_idx * 2 + hand_idx;
        let other = set_idx * 2 + (1 - hand_idx);
        let prev = self.equipped_weapon_raw(char_idx, slot);
        self.write_i32(PD_EQUIPPED_WEAPONS + (char_idx * 5 + slot) * 4, weapon_id);
        if weapon_id != 0
            && weapon_id != 1000
            && !(char_idx == 1 && set_idx == 0)
            && self.equipped_weapon_raw(char_idx, other) == weapon_id
        {
            self.write_i32(PD_EQUIPPED_WEAPONS + (char_idx * 5 + other) * 4, prev);
        }
    }

    // --- Pods & Pod Programs ---
    fn flag_text_bounds() -> (usize, usize) {
        (HDR + 124, HDR + OFF_FISH_SD)
    }

    fn flag_token(pod_idx: usize) -> Option<&'static str> {
        match pod_idx {
            1 => Some("own_podB"),
            2 => Some("own_podC"),
            _ => None,
        }
    }

    pub fn pod_owned(&self, pod_idx: usize) -> bool {
        let Some(token) = Self::flag_token(pod_idx) else {
            return pod_idx == 0;
        };
        let (start, end) = Self::flag_text_bounds();
        let region = &self.data[start..end];
        let text_len = region.iter().position(|&b| b == 0).unwrap_or(region.len());
        let text = String::from_utf8_lossy(&region[..text_len]);
        text.lines().any(|line| line.trim() == token)
    }

    pub fn set_pod_owned(&mut self, pod_idx: usize, owned: bool) {
        let Some(token) = Self::flag_token(pod_idx) else {
            return;
        };
        let (start, end) = Self::flag_text_bounds();
        let max_len = end - start;
        let region = &self.data[start..end];
        let text_len = region.iter().position(|&b| b == 0).unwrap_or(region.len());
        let text = String::from_utf8_lossy(&region[..text_len]).into_owned();

        let already = text.lines().any(|line| line.trim() == token);
        if owned == already {
            return;
        }

        let updated = if owned {
            let line = format!(" {token}\n");
            if let Some(pos) = text.find(" q") {
                format!("{}{line}{}", &text[..pos], &text[pos..])
            } else if text.ends_with('\n') {
                format!("{text}{line}")
            } else {
                format!("{text}\n{line}")
            }
        } else {
            let mut out = String::with_capacity(text.len());
            for segment in text.split_inclusive('\n') {
                if segment.trim() == token {
                    continue;
                }
                out.push_str(segment);
            }
            out
        };

        let bytes = updated.as_bytes();
        if bytes.len() >= max_len {
            return;
        }
        self.data[start..start + bytes.len()].copy_from_slice(bytes);
        self.data[start + bytes.len()..end].fill(0);
    }

    pub fn pod_level(&self, pod_idx: usize) -> i32 {
        self.read_i32(PD_POD_LEVEL + pod_idx.min(2) * 4).clamp(1, 4)
    }

    pub fn set_pod_level(&mut self, pod_idx: usize, level: i32) {
        if pod_idx > 2 {
            return;
        }
        self.write_i32(PD_POD_LEVEL + pod_idx * 4, level.clamp(1, 4));
    }

    pub fn pod_program_owned(&self, slot_index: usize) -> bool {
        if slot_index >= 32 {
            return false;
        }
        self.read_i32(PD_ACTIVE_SKILLS + slot_index * ACTIVE_SKILL_STRIDE) > 0
    }

    pub fn set_pod_program_owned(&mut self, slot_index: usize, owned: bool) {
        let Some(def) = POD_PROGRAMS.iter().find(|p| p.slot_index == slot_index) else {
            return;
        };
        let base = PD_ACTIVE_SKILLS + slot_index * ACTIVE_SKILL_STRIDE;
        if owned {
            self.write_i32(base, def.item_id);
            self.write_i32(base + 4, 1);
        } else {
            self.write_i32(base, -1);
            self.write_i32(base + 4, 1);
            for pod_idx in 0..3 {
                if self.equipped_pod_program(pod_idx) == def.program_id {
                    self.write_i32(PD_EQUIPPED_POD_PROGRAMS + pod_idx * 4, 0);
                }
            }
        }
    }

    pub fn unlock_all_pod_programs(&mut self) {
        for p in POD_PROGRAMS {
            self.set_pod_program_owned(p.slot_index, true);
        }
    }

    pub fn owned_pod_programs_count(&self) -> usize {
        POD_PROGRAMS
            .iter()
            .filter(|p| self.pod_program_owned(p.slot_index))
            .count()
    }

    pub fn equipped_pod_program(&self, pod_idx: usize) -> i32 {
        self.read_i32(PD_EQUIPPED_POD_PROGRAMS + pod_idx.min(2) * 4)
    }

    pub fn set_equipped_pod_program(&mut self, pod_idx: usize, program_id: i32) {
        if pod_idx > 2 {
            return;
        }
        let valid = program_id == 0
            || POD_PROGRAMS
                .iter()
                .find(|p| p.program_id == program_id)
                .is_some_and(|p| self.pod_program_owned(p.slot_index));
        if !valid {
            return;
        }
        self.write_i32(PD_EQUIPPED_POD_PROGRAMS + pod_idx * 4, program_id);
    }

    // --- Plug-in Chips & Storage ---
    pub fn cur_chip_set(&self) -> usize {
        self.read_i32(PD_CUR_CHIP_SET).clamp(0, 2) as usize
    }
    pub fn set_cur_chip_set(&mut self, set_idx: usize) {
        self.write_i32(PD_CUR_CHIP_SET, set_idx.min(2) as i32);
    }

    pub fn chip_storage_mask(&self) -> u32 {
        self.read_u32(PD_CHIP_STORAGE_MASK)
    }
    pub fn chip_storage_capacity(&self) -> u32 {
        chip_storage_capacity(self.chip_storage_mask())
    }
    pub fn chip_storage_tier_index(&self) -> usize {
        let cap = self.chip_storage_capacity();
        CHIP_STORAGE_TIERS
            .iter()
            .position(|&(_, c)| c >= cap)
            .unwrap_or(CHIP_STORAGE_TIERS.len() - 1)
    }
    pub fn set_chip_storage_tier(&mut self, tier_idx: usize) {
        let (mask, _) = CHIP_STORAGE_TIERS[tier_idx.min(CHIP_STORAGE_TIERS.len() - 1)];
        self.write_u32(PD_CHIP_STORAGE_MASK, mask);
        self.repack_all_chip_sets();
    }

    pub fn owned_chips(&self) -> Vec<OwnedChip> {
        let mut out = Vec::new();
        for slot in 0..PLUGIN_CHIPS_COUNT {
            let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
            let id = self.read_i32(base + 4);
            let pending_delete = self.read_u32(base + 44);
            if id == -1 || pending_delete != 0 {
                continue;
            }
            out.push(OwnedChip {
                slot,
                chip_index: self.read_i32(base + 8),
                level: self.read_u32(base + 12),
                cost: self.read_u32(base + 16),
                set_pos: [
                    self.read_i32(base + 20),
                    self.read_i32(base + 24),
                    self.read_i32(base + 28),
                ],
            });
        }
        out
    }

    pub fn chip_set_used(&self, set_idx: usize) -> u32 {
        if set_idx > 2 {
            return 0;
        }
        self.owned_chips()
            .into_iter()
            .filter(|c| c.set_pos[set_idx] >= 0)
            .map(|c| c.cost)
            .sum()
    }

    /// Recomputes sequential non-overlapping bar offsets for Sets A/B/C and
    /// drops tail chips if total cost exceeds storage capacity.
    pub fn repack_all_chip_sets(&mut self) {
        let cap = self.chip_storage_capacity();
        for set_idx in 0..3 {
            let pos_off = 20 + set_idx * 4;
            let mut equipped: Vec<(i32, usize, u32)> = Vec::new();
            for slot in 0..PLUGIN_CHIPS_COUNT {
                let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
                let id = self.read_i32(base + 4);
                let pending_delete = self.read_u32(base + 44);
                if id == -1 || pending_delete != 0 {
                    continue;
                }
                let pos = self.read_i32(base + pos_off);
                if pos >= 0 {
                    let cost = self.read_u32(base + 16);
                    equipped.push((pos, slot, cost));
                }
            }
            equipped.sort_by_key(|&(pos, slot, _)| (pos, slot));

            let mut cursor = 0u32;
            for (_, slot, cost) in equipped {
                let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
                if cursor + cost <= cap {
                    self.write_i32(base + pos_off, cursor as i32);
                    cursor += cost;
                } else {
                    self.write_i32(base + pos_off, -1);
                }
            }
        }
    }

    pub fn add_chip(&mut self, def: &ChipDef, level: u32, cost: u32) -> Result<usize> {
        let owned_count = self.owned_chips().len();
        if owned_count >= PLUGIN_CHIP_MAX_OWNED {
            bail!("Chip inventory is full (max {PLUGIN_CHIP_MAX_OWNED}).");
        }
        let max_lvl = chip_max_level(def.chip_id);
        let lvl = level.min(max_lvl);
        let (min_c, max_c) = chip_cost_range(def.chip_id, lvl);
        let clamped_cost = cost.clamp(min_c, max_c);

        let free_slot = (0..PLUGIN_CHIPS_COUNT)
            .find(|&slot| self.read_i32(PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE + 4) == -1)
            .context("No empty PluginChip slot available.")?;

        let base = PD_PLUGIN_CHIPS + free_slot * PLUGIN_CHIP_STRIDE;
        self.write_u32(base, def.base_code_0 + lvl);
        self.write_i32(base + 4, def.item_id_0 + lvl as i32);
        self.write_i32(base + 8, def.chip_id);
        self.write_u32(base + 12, lvl);
        self.write_u32(base + 16, clamped_cost);
        self.write_i32(base + 20, -1);
        self.write_i32(base + 24, -1);
        self.write_i32(base + 28, -1);
        self.write_i32(base + 32, -1);
        self.write_i32(base + 36, -1);
        self.write_i32(base + 40, -1);
        self.write_u32(base + 44, 0);

        if def.chip_id >= 0 && (def.chip_id as usize) < 46 {
            self.data[HDR + PD_OBTAINED_CHIP_FLAGS + def.chip_id as usize] = 1;
        }
        Ok(free_slot)
    }

    pub fn set_chip_level(&mut self, slot: usize, new_level: u32) {
        if slot >= PLUGIN_CHIPS_COUNT {
            return;
        }
        let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
        let id = self.read_i32(base + 4);
        if id == -1 {
            return;
        }
        let chip_id = self.read_i32(base + 8);
        let Some(def) = crate::save_catalog::chip_def(chip_id) else {
            return;
        };
        let lvl = new_level.min(chip_max_level(chip_id));
        let (min_c, max_c) = chip_cost_range(chip_id, lvl);
        let cur_cost = self.read_u32(base + 16).clamp(min_c, max_c);
        self.write_u32(base, def.base_code_0 + lvl);
        self.write_i32(base + 4, def.item_id_0 + lvl as i32);
        self.write_u32(base + 12, lvl);
        self.write_u32(base + 16, cur_cost);
        self.repack_all_chip_sets();
    }

    pub fn set_chip_cost(&mut self, slot: usize, new_cost: u32) {
        if slot >= PLUGIN_CHIPS_COUNT {
            return;
        }
        let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
        if self.read_i32(base + 4) == -1 {
            return;
        }
        let chip_id = self.read_i32(base + 8);
        let lvl = self.read_u32(base + 12);
        let (min_c, max_c) = chip_cost_range(chip_id, lvl);
        self.write_u32(base + 16, new_cost.clamp(min_c, max_c));
        self.repack_all_chip_sets();
    }

    pub fn optimize_all_chips_min_cost(&mut self) -> usize {
        let mut changed = 0;
        for slot in 0..PLUGIN_CHIPS_COUNT {
            let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
            if self.read_i32(base + 4) == -1 || self.read_u32(base + 44) != 0 {
                continue;
            }
            let chip_id = self.read_i32(base + 8);
            let lvl = self.read_u32(base + 12);
            let (min_c, _) = chip_cost_range(chip_id, lvl);
            if self.read_u32(base + 16) != min_c {
                self.write_u32(base + 16, min_c);
                changed += 1;
            }
        }
        self.repack_all_chip_sets();
        changed
    }

    pub fn toggle_chip_equip(&mut self, slot: usize, set_idx: usize) -> Result<bool> {
        if slot >= PLUGIN_CHIPS_COUNT || set_idx > 2 {
            bail!("Invalid chip slot or set.");
        }
        let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
        if self.read_i32(base + 4) == -1 {
            bail!("Chip slot is empty.");
        }
        let pos_off = 20 + set_idx * 4;
        if self.read_i32(base + pos_off) >= 0 {
            self.write_i32(base + pos_off, -1);
            self.repack_all_chip_sets();
            Ok(false)
        } else {
            let used = self.chip_set_used(set_idx);
            let cost = self.read_u32(base + 16);
            let cap = self.chip_storage_capacity();
            if used + cost > cap {
                bail!("Not enough chip storage ({used}/{cap}, need +{cost}).");
            }
            self.write_i32(base + pos_off, used as i32);
            self.repack_all_chip_sets();
            Ok(true)
        }
    }

    pub fn delete_chip(&mut self, slot: usize) -> Result<()> {
        if slot >= PLUGIN_CHIPS_COUNT {
            bail!("Invalid chip slot.");
        }
        let base = PD_PLUGIN_CHIPS + slot * PLUGIN_CHIP_STRIDE;
        if self.read_i32(base + 4) == -1 {
            return Ok(());
        }
        if self.read_i32(base + 8) == OS_CHIP_ID {
            bail!("Cannot delete OS Chip (removing it kills the player on load).");
        }
        self.write_u32(base, 0);
        self.write_i32(base + 4, -1);
        self.write_i32(base + 8, -1);
        self.write_u32(base + 12, 0);
        self.write_u32(base + 16, 0);
        for off in [20, 24, 28, 32, 36, 40] {
            self.write_i32(base + off, -1);
        }
        self.write_u32(base + 44, 0);
        self.repack_all_chip_sets();
        Ok(())
    }

    // --- Items ---
    pub fn item_quantity(&self, item_id: i32) -> i32 {
        for slot in 0..ITEMS_COUNT {
            let base = PD_ITEMS + slot * ITEM_STRIDE;
            if self.read_i32(base) == item_id && self.read_i32(base + 4) == ITEM_STATUS_ACTIVE {
                return self.read_i32(base + 8).max(0);
            }
        }
        0
    }

    pub fn set_item_quantity(&mut self, item_id: i32, qty: i32) -> Result<()> {
        let clamped = qty.clamp(0, item_max_qty(item_id));
        if let Some(slot) = (0..ITEMS_COUNT)
            .find(|&s| self.read_i32(PD_ITEMS + s * ITEM_STRIDE) == item_id)
        {
            let base = PD_ITEMS + slot * ITEM_STRIDE;
            if clamped == 0 {
                self.write_i32(base, -1);
                self.write_i32(base + 4, -1);
                self.write_i32(base + 8, 0);
            } else {
                self.write_i32(base + 4, ITEM_STATUS_ACTIVE);
                self.write_i32(base + 8, clamped);
            }
            return Ok(());
        }
        if clamped == 0 {
            return Ok(());
        }
        let free = (0..ITEMS_COUNT)
            .find(|&s| self.read_i32(PD_ITEMS + s * ITEM_STRIDE) == -1)
            .context("Inventory is full (256 items).")?;
        let base = PD_ITEMS + free * ITEM_STRIDE;
        self.write_i32(base, item_id);
        self.write_i32(base + 4, ITEM_STATUS_ACTIVE);
        self.write_i32(base + 8, clamped);
        Ok(())
    }

    // --- Cosmetics (char_idx: 0 = 2B, 1 = 9S, 2 = A2) ---
    pub fn dress_module(&self, char_idx: usize) -> bool {
        self.read_u32(PD_DRESS_MODULE + char_idx.min(2) * 4) != 0
    }
    pub fn set_dress_module(&mut self, char_idx: usize, destroyed: bool) {
        if char_idx > 2 {
            return;
        }
        self.write_u32(PD_DRESS_MODULE + char_idx * 4, u32::from(destroyed));
        if destroyed {
            let _ = self.set_item_quantity(980, 1);
        }
    }

    pub fn equipped_outfit(&self, char_idx: usize) -> u32 {
        self.read_u32(PD_EQUIPPED_OUTFIT + char_idx.min(2) * 4)
    }
    pub fn set_equipped_outfit(&mut self, char_idx: usize, outfit_id: u32) {
        if char_idx > 2 {
            return;
        }
        self.write_u32(PD_EQUIPPED_OUTFIT + char_idx * 4, outfit_id.min(3));
        match outfit_id {
            1 => {
                let _ = self.set_item_quantity(983 + char_idx as i32, 1);
            }
            2 => {
                let _ = self.set_item_quantity(981, 1);
            }
            3 => {
                let _ = self.set_item_quantity(982, 1);
            }
            _ => {}
        }
    }

    pub fn equipped_accessory(&self, char_idx: usize) -> u32 {
        if self.read_u32(PD_HAS_ACCESSORY + char_idx.min(2) * 4) == 0 {
            0
        } else {
            self.read_u32(PD_EQUIPPED_ACCESSORY + char_idx.min(2) * 4)
        }
    }
    pub fn set_equipped_accessory(&mut self, char_idx: usize, acc_id: u32) {
        if char_idx > 2 {
            return;
        }
        if acc_id == 0 {
            self.write_u32(PD_HAS_ACCESSORY + char_idx * 4, 0);
            self.write_u32(PD_EQUIPPED_ACCESSORY + char_idx * 4, 0);
        } else if let Some(&(_, item_id, _)) = ACCESSORIES.iter().find(|&&(id, _, _)| id == acc_id) {
            self.write_u32(PD_HAS_ACCESSORY + char_idx * 4, 1);
            self.write_u32(PD_EQUIPPED_ACCESSORY + char_idx * 4, acc_id);
            let _ = self.set_item_quantity(item_id, 1);
        }
    }

    pub fn equipped_pod_skin(&self, pod_idx: usize) -> u32 {
        self.read_u32(PD_POD_SKIN + pod_idx.min(2) * 4)
    }
    pub fn set_equipped_pod_skin(&mut self, pod_idx: usize, skin_id: u32) {
        if pod_idx > 2 {
            return;
        }
        self.write_u32(PD_POD_SKIN + pod_idx * 4, skin_id);
        if skin_id < 10 {
            let _ = self.set_item_quantity(950 + skin_id as i32, 1);
        }
    }

    pub fn equipped_hair_spray(&self, char_idx: usize) -> u8 {
        self.data[HDR + PD_HAIR_SPRAY + char_idx.min(2)]
    }
    pub fn set_equipped_hair_spray(&mut self, char_idx: usize, spray_id: u8) {
        if char_idx > 2 {
            return;
        }
        let clamped = spray_id.min(19);
        self.data[HDR + PD_HAIR_SPRAY + char_idx] = clamped;
        if clamped > 0 {
            let _ = self.set_item_quantity(879 + clamped as i32, 1);
        }
    }

    pub fn gun_skin(&self) -> bool {
        self.data[HDR + PD_GUN_SKIN] != 0
    }
    pub fn set_gun_skin(&mut self, on: bool) {
        self.data[HDR + PD_GUN_SKIN] = u8::from(on);
        if on {
            let _ = self.set_item_quantity(960, 1);
        }
    }

    // --- Endings & Unlockables ---
    pub fn endings_mask(&self) -> u32 {
        self.read_u32(OFF_ENDINGS)
    }
    pub fn has_ending(&self, bit: u32) -> bool {
        bit < 27 && (self.endings_mask() & (1 << bit)) != 0
    }
    pub fn set_ending(&mut self, bit: u32, unlocked: bool) {
        if bit >= 27 {
            return;
        }
        let mut mask = self.endings_mask();
        if unlocked {
            mask |= 1 << bit;
        } else {
            mask &= !(1 << bit);
        }
        self.write_u32(OFF_ENDINGS, mask);
    }
    pub fn set_all_endings(&mut self, unlocked: bool) {
        self.write_u32(OFF_ENDINGS, if unlocked { 0x07FF_FFFF } else { 0 });
    }

    pub fn access_key(&self, idx: usize) -> bool {
        self.read_i32(PH_ACCESS_KEYS + idx.min(2) * 4) != 0
    }
    pub fn set_access_key(&mut self, idx: usize, owned: bool) {
        if idx > 2 {
            return;
        }
        self.write_i32(PH_ACCESS_KEYS + idx * 4, i32::from(owned));
        let _ = self.set_item_quantity(820 + idx as i32, i32::from(owned));
    }

    pub fn archive_unlocked(&self, archive_id: i32) -> bool {
        (0..ARCHIVES_COUNT)
            .any(|i| self.read_i32(PD_ARCHIVES + i * ARCHIVE_STRIDE) == archive_id)
    }
    pub fn set_archive_unlocked(&mut self, archive_id: i32, unlocked: bool) {
        if unlocked {
            if self.archive_unlocked(archive_id) {
                return;
            }
            if let Some(slot) = (0..ARCHIVES_COUNT)
                .find(|&i| self.read_i32(PD_ARCHIVES + i * ARCHIVE_STRIDE) <= 0)
            {
                let base = PD_ARCHIVES + slot * ARCHIVE_STRIDE;
                self.write_i32(base, archive_id);
                self.write_i32(base + 4, 0);
                self.write_i32(base + 8, 0);
            }
        } else {
            for i in 0..ARCHIVES_COUNT {
                let base = PD_ARCHIVES + i * ARCHIVE_STRIDE;
                if self.read_i32(base) == archive_id {
                    self.write_i32(base, -1);
                    self.write_i32(base + 4, 0);
                    self.write_i32(base + 8, 0);
                }
            }
        }
    }
    pub fn unlocked_archives_count(&self) -> usize {
        (0..ARCHIVES_COUNT)
            .filter(|&i| self.read_i32(PD_ARCHIVES + i * ARCHIVE_STRIDE) > 0)
            .count()
    }
    pub fn set_all_archives(&mut self, unlocked: bool) {
        for i in 0..ARCHIVES_COUNT {
            let base = PD_ARCHIVES + i * ARCHIVE_STRIDE;
            if let Some(&id) = unlocked.then(|| ARCHIVE_IDS.get(i)).flatten() {
                self.write_i32(base, id);
                self.write_i32(base + 4, 0);
                self.write_i32(base + 8, 0);
            } else {
                self.write_i32(base, -1);
                self.write_i32(base + 4, 0);
                self.write_i32(base + 8, 0);
            }
        }
    }

    pub fn picture_book_unlocked(&self, pic_id: i32) -> bool {
        (0..PICTURES_COUNT)
            .any(|i| self.read_i32(PD_PICTURES + i * PICTURE_STRIDE) == pic_id)
    }
    pub fn set_picture_book_unlocked(&mut self, pic_id: i32, unlocked: bool) {
        if unlocked {
            if self.picture_book_unlocked(pic_id) {
                return;
            }
            if let Some(slot) = (0..PICTURES_COUNT)
                .find(|&i| self.read_i32(PD_PICTURES + i * PICTURE_STRIDE) <= 0)
            {
                let base = PD_PICTURES + slot * PICTURE_STRIDE;
                self.write_i32(base, pic_id);
                self.write_i32(base + 4, 0);
            }
        } else {
            for i in 0..PICTURES_COUNT {
                let base = PD_PICTURES + i * PICTURE_STRIDE;
                if self.read_i32(base) == pic_id {
                    self.write_i32(base, -1);
                    self.write_i32(base + 4, 0);
                }
            }
        }
    }
    pub fn unlocked_picture_books_count(&self) -> usize {
        (0..PICTURES_COUNT)
            .filter(|&i| self.read_i32(PD_PICTURES + i * PICTURE_STRIDE) > 0)
            .count()
    }
    pub fn set_all_picture_books(&mut self, unlocked: bool) {
        for i in 0..PICTURES_COUNT {
            let base = PD_PICTURES + i * PICTURE_STRIDE;
            if let Some(&id) = unlocked.then(|| PICTURE_BOOK_IDS.get(i)).flatten() {
                self.write_i32(base, id);
                self.write_i32(base + 4, 0);
            } else {
                self.write_i32(base, -1);
                self.write_i32(base + 4, 0);
            }
        }
    }

    pub fn fish_unlocked(&self, fish_idx: usize) -> bool {
        if fish_idx >= 43 {
            return false;
        }
        let word = fish_idx / 32;
        let bit = 0x8000_0000u32 >> (fish_idx % 32);
        (self.read_u32(PD_FISH_CAUGHT + word * 4) & bit) != 0
    }
    pub fn set_fish_unlocked(&mut self, fish_idx: usize, unlocked: bool) {
        if fish_idx >= 43 {
            return;
        }
        let word = fish_idx / 32;
        let bit = 0x8000_0000u32 >> (fish_idx % 32);
        let mut pd = self.read_u32(PD_FISH_CAUGHT + word * 4);
        let mut pdr = self.read_u32(PD_FISH_READ + word * 4);
        let mut sd = self.read_u32(OFF_FISH_SD + word * 4);
        if unlocked {
            pd |= bit;
            pdr |= bit;
            sd |= bit;
        } else {
            pd &= !bit;
            pdr &= !bit;
            sd &= !bit;
        }
        self.write_u32(PD_FISH_CAUGHT + word * 4, pd);
        self.write_u32(PD_FISH_READ + word * 4, pdr);
        self.write_u32(OFF_FISH_SD + word * 4, sd);
    }
    pub fn unlocked_fish_count(&self) -> usize {
        (0..41).filter(|&i| self.fish_unlocked(i)).count()
    }
    pub fn all_fish_unlocked(&self) -> bool {
        self.read_u32(PD_FISH_CAUGHT) == FISH_CAUGHT_PD_100_MASK[0]
            && self.read_u32(PD_FISH_CAUGHT + 4) == FISH_CAUGHT_PD_100_MASK[1]
    }
    pub fn set_all_fish(&mut self, unlocked: bool) {
        for i in 0..2 {
            let pd_val = if unlocked { FISH_CAUGHT_PD_100_MASK[i] } else { 0 };
            let sd_val = if unlocked { FISH_CAUGHT_SD_100_MASK[i] } else { 0 };
            self.write_u32(PD_FISH_CAUGHT + i * 4, pd_val);
            self.write_u32(PD_FISH_READ + i * 4, pd_val);
            self.write_u32(OFF_FISH_SD + i * 4, sd_val);
        }
    }

    pub fn enemy_group_unlocked(&self, word_idx: usize, mask: u32) -> bool {
        if word_idx >= ENEMY_LIST_100_MASK.len() {
            return false;
        }
        (self.read_u32(PD_ENEMY_LIST_UNLOCKED + word_idx * 4) & mask) == mask
    }
    pub fn set_enemy_group_unlocked(&mut self, word_idx: usize, mask: u32, unlocked: bool) {
        if word_idx >= ENEMY_LIST_100_MASK.len() {
            return;
        }
        let mut ul = self.read_u32(PD_ENEMY_LIST_UNLOCKED + word_idx * 4);
        let mut vw = self.read_u32(PD_ENEMY_LIST_VIEWED + word_idx * 4);
        if unlocked {
            ul |= mask;
            vw |= mask;
        } else {
            ul &= !mask;
            vw &= !mask;
        }
        self.write_u32(PD_ENEMY_LIST_UNLOCKED + word_idx * 4, ul);
        self.write_u32(PD_ENEMY_LIST_VIEWED + word_idx * 4, vw);
    }
    pub fn all_enemies_unlocked(&self) -> bool {
        self.read_u32(PD_ENEMY_LIST_UNLOCKED) == ENEMY_LIST_100_MASK[0]
    }
    pub fn set_all_enemies(&mut self, unlocked: bool) {
        for (i, &mask) in ENEMY_LIST_100_MASK.iter().enumerate() {
            let val = if unlocked { mask } else { 0 };
            self.write_u32(PD_ENEMY_LIST_UNLOCKED + i * 4, val);
            self.write_u32(PD_ENEMY_LIST_VIEWED + i * 4, val);
        }
        for (i, &mask) in ENEMY_INTEL_100_MASK.iter().enumerate() {
            let val = if unlocked { mask } else { 0 };
            self.write_u32(PD_ENEMY_INTEL_UNLOCKED + i * 4, val);
            self.write_u32(PD_ENEMY_INTEL_READ + i * 4, val);
        }
    }

    pub fn all_radar_unlocked(&self) -> bool {
        self.read_u32(U1_RADAR_AREAS) == RADAR_AREAS_100_MASK
    }
    pub fn set_all_radar(&mut self, unlocked: bool) {
        self.write_u32(U1_RADAR_AREAS, if unlocked { RADAR_AREAS_100_MASK } else { 0 });
    }

    pub fn tutorial_unlocked(&self, word_idx: usize, bit: u32) -> bool {
        if word_idx > 1 {
            return false;
        }
        (self.read_u32(U1_TUTORIAL_UNLOCKED + word_idx * 4) & bit) != 0
    }
    pub fn set_tutorial_unlocked(&mut self, word_idx: usize, bit: u32, unlocked: bool) {
        if word_idx > 1 {
            return;
        }
        let mut val = self.read_u32(U1_TUTORIAL_UNLOCKED + word_idx * 4);
        if unlocked {
            val |= bit;
        } else {
            val &= !bit;
        }
        self.write_u32(U1_TUTORIAL_UNLOCKED + word_idx * 4, val);
    }
    pub fn all_tutorials_unlocked(&self) -> bool {
        self.read_u32(U1_TUTORIAL_UNLOCKED) == TUTORIALS_100_MASK[0]
    }
    pub fn set_all_tutorials(&mut self, unlocked: bool) {
        for (i, &mask) in TUTORIALS_100_MASK.iter().enumerate() {
            let val = if unlocked { mask } else { 0 };
            self.write_u32(U1_TUTORIAL_UNLOCKED + i * 4, val);
        }
    }

    pub fn all_novels_unlocked(&self) -> bool {
        self.read_u32(PD_NOVEL_READ) == NOVEL_READ_100_MASK
    }
    pub fn set_all_novels(&mut self, unlocked: bool) {
        self.write_u32(PD_NOVEL_READ, if unlocked { NOVEL_READ_100_MASK } else { 0 });
    }

    pub fn debug_menu_unlocked(&self) -> bool {
        (self.read_u32(U1_PROGRESS_FLAGS) & PROGRESS_BIT_DEBUG_MENU) != 0
    }
    pub fn set_debug_menu_unlocked(&mut self, unlocked: bool) {
        let mut pf = self.read_u32(U1_PROGRESS_FLAGS);
        let mut tut_u = self.read_u32(U1_TUTORIAL_UNLOCKED);
        let mut tut_s = self.read_u32(U1_TUTORIAL_DIALOG_SEEN);
        if unlocked {
            pf |= PROGRESS_BIT_DEBUG_MENU;
            tut_u |= DEBUG_TUTORIAL_UNLOCKED_BIT;
            tut_s |= DEBUG_TUTORIAL_DIALOG_SEEN_BIT;
        } else {
            pf &= !PROGRESS_BIT_DEBUG_MENU;
            tut_u &= !DEBUG_TUTORIAL_UNLOCKED_BIT;
            tut_s &= !DEBUG_TUTORIAL_DIALOG_SEEN_BIT;
            let tut_r = self.read_u32(U1_TUTORIAL_READ) & !DEBUG_TUTORIAL_UNLOCKED_BIT;
            self.write_u32(U1_TUTORIAL_READ, tut_r);
        }
        self.write_u32(U1_PROGRESS_FLAGS, pf);
        self.write_u32(U1_TUTORIAL_UNLOCKED, tut_u);
        self.write_u32(U1_TUTORIAL_DIALOG_SEEN, tut_s);
    }

    pub fn chapter_select_unlocked(&self) -> bool {
        (self.read_u32(U1_PROGRESS_FLAGS) & PROGRESS_BIT_CHAPTER_SELECT) != 0
    }
    pub fn set_chapter_select_unlocked(&mut self, unlocked: bool) {
        let mut pf = self.read_u32(U1_PROGRESS_FLAGS);
        if unlocked {
            pf |= PROGRESS_BIT_CHAPTER_SELECT;
        } else {
            pf &= !PROGRESS_BIT_CHAPTER_SELECT;
        }
        self.write_u32(U1_PROGRESS_FLAGS, pf);
    }

    pub fn trophy_shop_unlocked(&self) -> bool {
        (self.read_u32(U1_PROGRESS_FLAGS) & PROGRESS_BIT_TROPHY_SHOP) != 0
    }
    pub fn set_trophy_shop_unlocked(&mut self, unlocked: bool) {
        let mut pf = self.read_u32(U1_PROGRESS_FLAGS);
        if unlocked {
            pf |= PROGRESS_BIT_TROPHY_SHOP;
        } else {
            pf &= !PROGRESS_BIT_TROPHY_SHOP;
        }
        self.write_u32(U1_PROGRESS_FLAGS, pf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save_catalog::CHIPS;

    fn make_valid_save() -> EditableSave {
        let mut buf = vec![0u8; SAVE_LENGTH];
        // sig = 0x5954, version = 0x0902
        buf[HDR..HDR + 2].copy_from_slice(&0x5954u16.to_le_bytes());
        buf[HDR + 2..HDR + 4].copy_from_slice(&0x0902u16.to_le_bytes());
        // Empty weapons, active skills, items, plugin chips
        for i in 0..WEAPONS_COUNT {
            let o = HDR + PD_WEAPONS + i * WEAPON_STRIDE;
            buf[o..o + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
        for i in 0..32 {
            let o = HDR + PD_ACTIVE_SKILLS + i * ACTIVE_SKILL_STRIDE;
            buf[o..o + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
        for i in 0..ITEMS_COUNT {
            let o = HDR + PD_ITEMS + i * ITEM_STRIDE;
            buf[o..o + 4].copy_from_slice(&(-1i32).to_le_bytes());
            buf[o + 4..o + 8].copy_from_slice(&(-1i32).to_le_bytes());
        }
        for i in 0..PLUGIN_CHIPS_COUNT {
            let o = HDR + PD_PLUGIN_CHIPS + i * PLUGIN_CHIP_STRIDE;
            buf[o + 4..o + 8].copy_from_slice(&(-1i32).to_le_bytes());
            buf[o + 8..o + 12].copy_from_slice(&(-1i32).to_le_bytes());
            for pos in [20, 24, 28, 32, 36, 40] {
                buf[o + pos..o + pos + 4].copy_from_slice(&(-1i32).to_le_bytes());
            }
        }
        EditableSave::from_bytes(buf).unwrap()
    }

    #[test]
    fn validates_signature_and_clamps_core_values() {
        let mut save = make_valid_save();
        save.set_money(99_999_999);
        assert_eq!(save.money(), MAX_MONEY);
        save.set_money(-50);
        assert_eq!(save.money(), 0);
        save.set_exp(99_999_999);
        assert_eq!(save.exp(), MAX_EXP);
        save.set_name("2B Speedrun");
        assert_eq!(save.name(), "2B Speedrun");
        save.set_difficulty(99);
        assert_eq!(save.difficulty(), 3);
        save.set_chapter(99);
        assert_eq!(save.chapter(), 17);

        let mut bad = vec![0u8; SAVE_LENGTH];
        assert!(EditableSave::from_bytes(bad.clone()).is_err());
        bad.truncate(10);
        assert!(EditableSave::from_bytes(bad).is_err());
    }

    #[test]
    fn enforces_weapon_ownership_and_equip_swapping() {
        let mut save = make_valid_save();
        // Cannot equip unowned weapon
        save.set_equipped_weapon(0, 0, 0, 1070);
        assert_eq!(save.equipped_weapon_raw(0, 0), 0);

        save.set_weapon_owned(7, true); // Virtuous Contract (1070)
        save.set_weapon_owned(17, true); // Virtuous Treaty (1260)
        save.set_weapon_level(7, 9);
        assert_eq!(save.weapon_level(7), 4);

        save.set_equipped_weapon(0, 0, 0, 1070);
        save.set_equipped_weapon(0, 0, 1, 1260);
        assert_eq!(save.equipped_weapon_raw(0, 0), 1070);
        assert_eq!(save.equipped_weapon_raw(0, 1), 1260);

        // Equipping same weapon into other hand swaps them
        save.set_equipped_weapon(0, 0, 1, 1070);
        assert_eq!(save.equipped_weapon_raw(0, 0), 1260);
        assert_eq!(save.equipped_weapon_raw(0, 1), 1070);

        // 9S Set 1 heavy slot is blocked
        save.set_equipped_weapon(1, 0, 1, 1260);
        assert_eq!(save.equipped_weapon_raw(1, 1), 0);

        // Removing weapon unequips it automatically
        save.set_weapon_owned(7, false);
        assert_eq!(save.equipped_weapon_raw(0, 1), 0);
    }

    #[test]
    fn enforces_chip_cost_ranges_repacking_and_os_chip_protection() {
        let mut save = make_valid_save();
        save.set_chip_storage_tier(0); // capacity 40
        assert_eq!(save.chip_storage_capacity(), 40);

        let os_def = CHIPS.iter().find(|c| c.chip_id == OS_CHIP_ID).unwrap();
        let os_slot = save.add_chip(os_def, 5, 99).unwrap();
        assert!(save.delete_chip(os_slot).is_err());

        let atk_def = CHIPS.iter().find(|c| c.chip_id == 1).unwrap();
        let s1 = save.add_chip(atk_def, 8, 99).unwrap(); // clamped to 35
        let chip = save.owned_chips().into_iter().find(|c| c.slot == s1).unwrap();
        assert_eq!(chip.cost, 35);

        assert!(save.toggle_chip_equip(os_slot, 0).unwrap());
        assert!(save.toggle_chip_equip(s1, 0).unwrap());
        assert_eq!(save.chip_set_used(0), 37);

        // Adding another cost-6 chip must fail to equip in Set 0 (37 + 6 > 40)
        let spd_def = CHIPS.iter().find(|c| c.chip_id == 14).unwrap();
        let s2 = save.add_chip(spd_def, 0, 6).unwrap();
        assert!(save.toggle_chip_equip(s2, 0).is_err());

        // Optimizing to min ♦ cost drops atk+8 from 35 → 21 and spd+0 from 6 → 4
        let changed = save.optimize_all_chips_min_cost();
        assert_eq!(changed, 2);
        assert_eq!(save.chip_set_used(0), 23);
        assert!(save.toggle_chip_equip(s2, 0).unwrap());
        assert_eq!(save.chip_set_used(0), 27);
    }

    #[test]
    fn enforces_pod_programs_items_cosmetics_and_unlockables() {
        let mut save = make_valid_save();
        save.set_equipped_pod_program(0, 1);
        assert_eq!(save.equipped_pod_program(0), 0);

        save.set_pod_program_owned(1, true);
        save.set_equipped_pod_program(0, 1);
        assert_eq!(save.equipped_pod_program(0), 1);
        save.set_pod_program_owned(1, false);
        assert_eq!(save.equipped_pod_program(0), 0);

        save.set_item_quantity(0, 150).unwrap();
        assert_eq!(save.item_quantity(0), 99);
        save.set_item_quantity(0, 0).unwrap();
        assert_eq!(save.item_quantity(0), 0);

        save.set_equipped_accessory(0, 1); // Lunar Tear -> item 992
        assert_eq!(save.equipped_accessory(0), 1);
        assert_eq!(save.item_quantity(992), 1);

        save.set_all_endings(true);
        assert_eq!(save.endings_mask(), 0x07FF_FFFF);
        save.set_all_archives(true);
        assert_eq!(save.unlocked_archives_count(), ARCHIVE_IDS.len());
        save.set_all_picture_books(true);
        assert_eq!(save.unlocked_picture_books_count(), PICTURE_BOOK_IDS.len());
        save.set_all_fish(true);
        assert!(save.all_fish_unlocked());
        save.set_all_enemies(true);
        assert!(save.all_enemies_unlocked());
        save.set_access_key(0, true);
        assert!(save.access_key(0));
        assert_eq!(save.item_quantity(820), 1);
    }

    #[test]
    fn toggles_debug_menu_and_post_game_flags() {
        let mut save = make_valid_save();
        // Seed unrelated bits plus read state for the Debug Menu tutorial entry
        save.write_u32(U1_PROGRESS_FLAGS, 0x0000_0020);
        save.write_u32(U1_TUTORIAL_UNLOCKED, 0xD700_8000);
        save.write_u32(U1_TUTORIAL_DIALOG_SEEN, 0x700B_E25F);
        save.write_u32(U1_TUTORIAL_READ, 0x0000_C000);

        save.set_chapter_select_unlocked(true);
        save.set_trophy_shop_unlocked(true);
        assert!(save.chapter_select_unlocked());
        assert!(save.trophy_shop_unlocked());
        assert!(!save.debug_menu_unlocked());

        save.set_debug_menu_unlocked(true);
        assert!(save.debug_menu_unlocked());
        assert_eq!(
            save.read_u32(U1_PROGRESS_FLAGS),
            0x0000_0020 | 0x0400_0000 | 0x0000_0002 | 0x0800_0000
        );
        assert_eq!(save.read_u32(U1_TUTORIAL_UNLOCKED), 0xD700_8000 | 0x0000_4000);
        assert_eq!(
            save.read_u32(U1_TUTORIAL_DIALOG_SEEN),
            0x700B_E25F | 0x0004_0000
        );

        save.set_debug_menu_unlocked(false);
        assert!(!save.debug_menu_unlocked());
        assert!(save.chapter_select_unlocked());
        assert!(save.trophy_shop_unlocked());
        assert_eq!(
            save.read_u32(U1_PROGRESS_FLAGS),
            0x0000_0020 | 0x0400_0000 | 0x0000_0002
        );
        assert_eq!(save.read_u32(U1_TUTORIAL_UNLOCKED), 0xD700_8000);
        assert_eq!(save.read_u32(U1_TUTORIAL_DIALOG_SEEN), 0x700B_E25F);
        assert_eq!(save.read_u32(U1_TUTORIAL_READ), 0x0000_8000);
    }

    #[test]
    fn toggles_pod_ownership_individual_unlocks_and_level_math() {
        use crate::save_catalog::{chapter_label, exp_for_level, level_from_exp};

        let mut save = make_valid_save();
        let seed = b"version v0.0.2\nScene\n Action\n  foo\n q006\n";
        let (start, _) = EditableSave::flag_text_bounds();
        save.data[start..start + seed.len()].copy_from_slice(seed);

        assert!(save.pod_owned(0));
        assert!(!save.pod_owned(1));
        assert!(!save.pod_owned(2));
        save.set_pod_owned(1, true);
        save.set_pod_owned(2, true);
        assert!(save.pod_owned(1));
        assert!(save.pod_owned(2));
        save.set_pod_owned(1, false);
        assert!(!save.pod_owned(1));
        assert!(save.pod_owned(2));

        // Individual archives, picture books, fish, tutorials
        save.set_archive_unlocked(1020010, true);
        assert!(save.archive_unlocked(1020010));
        assert_eq!(save.unlocked_archives_count(), 1);
        save.set_archive_unlocked(1020010, false);
        assert!(!save.archive_unlocked(1020010));

        save.set_picture_book_unlocked(7001, true);
        assert!(save.picture_book_unlocked(7001));
        assert_eq!(save.unlocked_picture_books_count(), 1);
        save.set_picture_book_unlocked(7001, false);
        assert!(!save.picture_book_unlocked(7001));

        save.set_fish_unlocked(15, true); // Mackerel
        assert!(save.fish_unlocked(15));
        assert_eq!(save.unlocked_fish_count(), 1);
        save.set_fish_unlocked(15, false);
        assert!(!save.fish_unlocked(15));

        save.set_tutorial_unlocked(0, 0x8000_0000, true);
        assert!(save.tutorial_unlocked(0, 0x8000_0000));
        save.set_tutorial_unlocked(0, 0x8000_0000, false);
        assert!(!save.tutorial_unlocked(0, 0x8000_0000));

        // Level <-> EXP table & chapter labels
        assert_eq!(level_from_exp(0), 1);
        assert_eq!(level_from_exp(47), 1);
        assert_eq!(level_from_exp(48), 2);
        assert_eq!(level_from_exp(209_127), 50);
        assert_eq!(level_from_exp(1_235_211), 99);
        assert_eq!(level_from_exp(9_999_999), 99);
        assert_eq!(exp_for_level(1), 0);
        assert_eq!(exp_for_level(99), 1_235_211);
        assert_eq!(chapter_label(5), "Ch. 05-03 Alien Ship");
    }
}
