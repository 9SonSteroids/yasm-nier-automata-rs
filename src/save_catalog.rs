#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponCategory {
    SmallSword,
    LargeSword,
    Spear,
    CombatBracer,
}

impl WeaponCategory {
    pub fn label(self) -> &'static str {
        match self {
            WeaponCategory::SmallSword => "Small Sword",
            WeaponCategory::LargeSword => "Large Sword",
            WeaponCategory::Spear => "Spear",
            WeaponCategory::CombatBracer => "Bracer",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponDef {
    pub slot_index: usize,
    pub id: i32,
    pub name: &'static str,
    pub category: WeaponCategory,
}

/// All 39 vanilla weapons and their save slot indices.
pub const WEAPONS: &[WeaponDef] = &[
    WeaponDef { slot_index: 0, id: 1003, name: "Faith", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 1, id: 1013, name: "Iron Pipe", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 2, id: 1020, name: "Beastbane", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 3, id: 1040, name: "Phoenix Dagger", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 4, id: 1030, name: "Ancient Overlord", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 5, id: 1050, name: "Type-4O Sword", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 6, id: 1060, name: "Type-3 Sword", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 7, id: 1070, name: "Virtuous Contract", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 8, id: 1071, name: "Cruel Oath", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 9, id: 1080, name: "YoRHa-issue Blade", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 10, id: 1090, name: "Machine Sword", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 11, id: 1203, name: "Iron Will", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 12, id: 1213, name: "Fang of the Twins", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 13, id: 1220, name: "Beastlord", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 14, id: 1230, name: "Phoenix Sword", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 15, id: 1240, name: "Type-4O Blade", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 16, id: 1250, name: "Type-3 Blade", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 17, id: 1260, name: "Virtuous Treaty", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 18, id: 1261, name: "Cruel Blood Oath", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 19, id: 1270, name: "Machine Axe", category: WeaponCategory::LargeSword },
    WeaponDef { slot_index: 20, id: 1400, name: "Phoenix Lance", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 21, id: 1420, name: "Beastcurse", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 22, id: 1430, name: "Dragon Lance", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 23, id: 1440, name: "Spear of the Usurper", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 24, id: 1450, name: "Type-4O Lance", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 25, id: 1460, name: "Type-3 Lance", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 26, id: 1470, name: "Virtuous Dignity", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 27, id: 1471, name: "Cruel Arrogance", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 28, id: 1480, name: "Machine Spear", category: WeaponCategory::Spear },
    WeaponDef { slot_index: 29, id: 1640, name: "Angel's Folly", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 30, id: 1630, name: "Demon's Cry", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 31, id: 1610, name: "Type-4O Fists", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 32, id: 1600, name: "Type-3 Fists", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 33, id: 1620, name: "Virtuous Grief", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 34, id: 1621, name: "Cruel Lament", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 35, id: 1650, name: "Machine Heads", category: WeaponCategory::CombatBracer },
    WeaponDef { slot_index: 36, id: 1875, name: "Engine Blade", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 37, id: 1876, name: "Cypress Stick", category: WeaponCategory::SmallSword },
    WeaponDef { slot_index: 38, id: 1877, name: "Emil Heads", category: WeaponCategory::CombatBracer },
];

pub fn weapon_name(id: i32) -> &'static str {
    if id == 0 || id == -1 {
        return "None";
    }
    if id == 1000 {
        return "Bare Fists";
    }
    WEAPONS
        .iter()
        .find(|w| w.id == id)
        .map(|w| w.name)
        .unwrap_or("Unknown")
}

#[derive(Clone, Copy, Debug)]
pub struct PodProgramDef {
    pub slot_index: usize,
    pub item_id: i32,
    pub program_id: i32,
    pub name: &'static str,
}

/// All 17 vanilla Pod Programs.
pub const POD_PROGRAMS: &[PodProgramDef] = &[
    PodProgramDef { slot_index: 1, item_id: 2001, program_id: 1, name: "R010: Laser" },
    PodProgramDef { slot_index: 2, item_id: 2002, program_id: 2, name: "R020: Mirage" },
    PodProgramDef { slot_index: 3, item_id: 2003, program_id: 3, name: "R030: Hammer" },
    PodProgramDef { slot_index: 4, item_id: 2004, program_id: 4, name: "R040: Blade" },
    PodProgramDef { slot_index: 5, item_id: 2005, program_id: 5, name: "R050: Spear" },
    PodProgramDef { slot_index: 6, item_id: 2006, program_id: 6, name: "A060: P Shield" },
    PodProgramDef { slot_index: 7, item_id: 2007, program_id: 7, name: "M Shield" },
    PodProgramDef { slot_index: 8, item_id: 2008, program_id: 8, name: "A080: Wave" },
    PodProgramDef { slot_index: 9, item_id: 2009, program_id: 9, name: "A090: Wire" },
    PodProgramDef { slot_index: 10, item_id: 2010, program_id: 10, name: "A100: Decoy" },
    PodProgramDef { slot_index: 11, item_id: 2011, program_id: 11, name: "A110: Slow" },
    PodProgramDef { slot_index: 12, item_id: 2012, program_id: 12, name: "A120: Repair" },
    PodProgramDef { slot_index: 13, item_id: 2015, program_id: 15, name: "A130: Bomb" },
    PodProgramDef { slot_index: 14, item_id: 2019, program_id: 19, name: "A140: Gravity" },
    PodProgramDef { slot_index: 15, item_id: 2021, program_id: 21, name: "A150: Volt" },
    PodProgramDef { slot_index: 16, item_id: 2022, program_id: 22, name: "A160: Missile" },
    PodProgramDef { slot_index: 17, item_id: 2024, program_id: 24, name: "A170: Scanner" },
];

pub fn pod_program_name(program_id: i32) -> &'static str {
    if program_id == 0 {
        return "None";
    }
    POD_PROGRAMS
        .iter()
        .find(|p| p.program_id == program_id)
        .map(|p| p.name)
        .unwrap_or("Unknown")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipKind {
    Upgradeable,
    SpecialFixed6,
    AutoFixed1,
    Hud,
}

#[derive(Clone, Copy, Debug)]
pub struct ChipDef {
    pub chip_id: i32,
    pub base_code_0: u32,
    pub item_id_0: i32,
    pub name: &'static str,
    pub kind: ChipKind,
}

/// Vanilla Plug-in Chip catalog.
pub const CHIPS: &[ChipDef] = &[
    ChipDef { chip_id: 1, base_code_0: 0, item_id_0: 3001, name: "Weapon Attack Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 2, base_code_0: 9, item_id_0: 3010, name: "Down-Attack Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 3, base_code_0: 18, item_id_0: 3019, name: "Critical Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 4, base_code_0: 27, item_id_0: 3028, name: "Ranged Attack Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 5, base_code_0: 163, item_id_0: 3037, name: "Fast Cooldown", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 6, base_code_0: 73, item_id_0: 3046, name: "Melee Defense", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 7, base_code_0: 82, item_id_0: 3055, name: "Ranged Defense", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 8, base_code_0: 91, item_id_0: 3064, name: "Anti-Chain Damage", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 9, base_code_0: 109, item_id_0: 3073, name: "Max HP Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 10, base_code_0: 118, item_id_0: 3082, name: "Offensive Heal", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 11, base_code_0: 127, item_id_0: 3091, name: "Deadly Heal", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 12, base_code_0: 136, item_id_0: 3100, name: "Auto-Heal", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 13, base_code_0: 172, item_id_0: 3109, name: "Evade Range Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 14, base_code_0: 181, item_id_0: 3118, name: "Moving Speed Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 15, base_code_0: 190, item_id_0: 3127, name: "Drop Rate Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 16, base_code_0: 199, item_id_0: 3136, name: "EXP Gain Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 17, base_code_0: 36, item_id_0: 3145, name: "Shock Wave", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 18, base_code_0: 45, item_id_0: 3154, name: "Last Stand", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 19, base_code_0: 145, item_id_0: 3163, name: "Damage Absorb", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 20, base_code_0: 208, item_id_0: 3172, name: "Vengeance", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 21, base_code_0: 217, item_id_0: 3181, name: "Reset", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 22, base_code_0: 217, item_id_0: 3190, name: "Overclock", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 23, base_code_0: 100, item_id_0: 3199, name: "Resilience", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 24, base_code_0: 54, item_id_0: 3217, name: "Counter", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 25, base_code_0: 226, item_id_0: 3226, name: "Taunt Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 26, base_code_0: 63, item_id_0: 3235, name: "Charge Attack", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 27, base_code_0: 235, item_id_0: 3244, name: "Auto-use Item", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 29, base_code_0: 253, item_id_0: 3262, name: "Hijack Boost", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 30, base_code_0: 262, item_id_0: 3289, name: "Stun", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 31, base_code_0: 271, item_id_0: 3298, name: "Combust", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 34, base_code_0: 280, item_id_0: 3325, name: "Heal Drops Up", kind: ChipKind::Upgradeable },
    ChipDef { chip_id: 35, base_code_0: 289, item_id_0: 3208, name: "Item Scan", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 38, base_code_0: 288, item_id_0: 3334, name: "Death Rattle", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 44, base_code_0: 243, item_id_0: 3339, name: "Evasive System", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 45, base_code_0: 72, item_id_0: 3340, name: "Continuous Combo", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 46, base_code_0: 245, item_id_0: 3341, name: "Bullet Detonation", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 47, base_code_0: 244, item_id_0: 3342, name: "Auto-Collect Item", kind: ChipKind::SpecialFixed6 },
    ChipDef { chip_id: 59, base_code_0: 248, item_id_0: 3354, name: "Auto-Attack", kind: ChipKind::AutoFixed1 },
    ChipDef { chip_id: 60, base_code_0: 249, item_id_0: 3355, name: "Auto-Fire", kind: ChipKind::AutoFixed1 },
    ChipDef { chip_id: 61, base_code_0: 250, item_id_0: 3356, name: "Auto-Evade", kind: ChipKind::AutoFixed1 },
    ChipDef { chip_id: 62, base_code_0: 251, item_id_0: 3357, name: "Auto-Program", kind: ChipKind::AutoFixed1 },
    ChipDef { chip_id: 63, base_code_0: 252, item_id_0: 3358, name: "Auto-Weapon Switch", kind: ChipKind::AutoFixed1 },
    ChipDef { chip_id: 39, base_code_0: 291, item_id_0: 3335, name: "HUD: HP Gauge", kind: ChipKind::Hud },
    ChipDef { chip_id: 40, base_code_0: 292, item_id_0: 3336, name: "HUD: Sound Waves", kind: ChipKind::Hud },
    ChipDef { chip_id: 41, base_code_0: 294, item_id_0: 3337, name: "HUD: Enemy Data", kind: ChipKind::Hud },
    ChipDef { chip_id: 42, base_code_0: 290, item_id_0: 3338, name: "OS Chip", kind: ChipKind::Hud },
    ChipDef { chip_id: 48, base_code_0: 293, item_id_0: 3343, name: "HUD: Skill Gauge", kind: ChipKind::Hud },
    ChipDef { chip_id: 49, base_code_0: 297, item_id_0: 3344, name: "HUD: Text Log", kind: ChipKind::Hud },
    ChipDef { chip_id: 50, base_code_0: 295, item_id_0: 3345, name: "HUD: Mini-map", kind: ChipKind::Hud },
    ChipDef { chip_id: 51, base_code_0: 299, item_id_0: 3346, name: "HUD: EXP Gauge", kind: ChipKind::Hud },
    ChipDef { chip_id: 52, base_code_0: 298, item_id_0: 3347, name: "HUD: Save Points", kind: ChipKind::Hud },
    ChipDef { chip_id: 53, base_code_0: 300, item_id_0: 3348, name: "HUD: Damage Values", kind: ChipKind::Hud },
    ChipDef { chip_id: 54, base_code_0: 296, item_id_0: 3349, name: "HUD: Objectives", kind: ChipKind::Hud },
    ChipDef { chip_id: 55, base_code_0: 302, item_id_0: 3350, name: "HUD: Control", kind: ChipKind::Hud },
    ChipDef { chip_id: 58, base_code_0: 301, item_id_0: 3353, name: "HUD: Fishing Spots", kind: ChipKind::Hud },
];

pub fn chip_def(chip_id: i32) -> Option<&'static ChipDef> {
    CHIPS.iter().find(|c| c.chip_id == chip_id)
}

pub fn chip_name(chip_id: i32) -> &'static str {
    chip_def(chip_id).map(|c| c.name).unwrap_or("Unknown Chip")
}

/// Legal `(min_cost, max_cost)` slot cost range for a chip level.
pub fn chip_cost_range(chip_id: i32, level: u32) -> (u32, u32) {
    match chip_id {
        39 | 41 | 42 | 48 | 49 | 50 => (2, 2),
        40 | 53 | 55 | 58 => (3, 3),
        51 | 52 | 54 => (1, 1),
        35 | 38 | 44 | 45 | 46 | 47 => (6, 6),
        59..=63 => (1, 1),
        _ => match level {
            0 => (4, 10),
            1 => (5, 11),
            2 => (6, 12),
            3 => (7, 15),
            4 => (9, 17),
            5 => (11, 19),
            6 => (14, 22),
            7 => (17, 31),
            _ => (21, 35),
        },
    }
}

pub fn chip_max_level(chip_id: i32) -> u32 {
    match chip_def(chip_id).map(|c| c.kind) {
        Some(ChipKind::Upgradeable) => 8,
        _ => 0,
    }
}

/// Legal Plug-in Chip storage capacity expansion tiers.
/// Base 40 + bits {0:+8, 1:+8, 2:+8, 3:+8, 5:+16, 6:+16, 7:+24}.
pub const CHIP_STORAGE_TIERS: &[(u32, u32)] = &[
    (0x00, 40),
    (0x01, 48),
    (0x03, 56),
    (0x07, 64),
    (0x0F, 72),
    (0x2F, 88),
    (0x6F, 104),
    (0xEF, 128),
];

pub fn chip_storage_capacity(mask: u32) -> u32 {
    const WEIGHTS: [(u32, u32); 7] = [
        (0, 8),
        (1, 8),
        (2, 8),
        (3, 8),
        (5, 16),
        (6, 16),
        (7, 24),
    ];
    let mut cap = 40;
    for (bit, add) in WEIGHTS {
        if (mask & (1 << bit)) != 0 {
            cap += add;
        }
    }
    cap
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemCategory {
    Consumable,
    Material,
    Key,
    Cosmetic,
    Fish,
}

#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub id: i32,
    pub name: &'static str,
    pub category: ItemCategory,
    pub max_qty: i32,
}

pub const ITEMS: &[ItemDef] = &[
    // Consumables
    ItemDef { id: 0, name: "Small Recovery", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 1, name: "Medium Recovery", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 2, name: "Large Recovery", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 3, name: "Full Recovery", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 50, name: "Cure All: Electric", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 60, name: "Cure All: Darkness", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 70, name: "Cure All: Freeze", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 75, name: "Cure All: Control", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 80, name: "Cure All", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 90, name: "All-Purpose Cure", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 100, name: "Melee Attack Up (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 102, name: "Melee Attack Up (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 110, name: "Ranged Attack Up (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 112, name: "Ranged Attack Up (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 120, name: "Melee Defense Up (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 122, name: "Melee Defense Up (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 130, name: "Ranged Defense Up (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 132, name: "Ranged Defense Up (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 140, name: "Skill Salve (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 142, name: "Skill Salve (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 150, name: "Impact Bracer (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 152, name: "Impact Bracer (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 160, name: "Speed Salve (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 162, name: "Speed Salve (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 170, name: "Bitter Beer", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 300, name: "Animal Bait", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 330, name: "Item Drop Up (S)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 332, name: "Item Drop Up (L)", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 400, name: "e-Drug", category: ItemCategory::Consumable, max_qty: 99 },
    ItemDef { id: 410, name: "Mackerel", category: ItemCategory::Consumable, max_qty: 99 },
    // Key upgrade materials
    ItemDef { id: 520, name: "Rusted Clump", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 521, name: "Dented Plate", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 525, name: "Stripped Screw", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 526, name: "Large Gear", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 530, name: "Broken Key", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 531, name: "Titanium Alloy", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 535, name: "Memory Alloy", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 536, name: "Silver Ore", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 545, name: "Small Battery", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 546, name: "Large Battery", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 550, name: "Severed Cable", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 551, name: "Thick Cable", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 570, name: "Machine Arm", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 571, name: "Machine Leg", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 572, name: "Machine Torso", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 573, name: "Machine Head", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 580, name: "Simple Gadget", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 581, name: "Elaborate Gadget", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 582, name: "Powerup Part S", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 583, name: "Powerup Part M", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 584, name: "Powerup Part L", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 600, name: "Copper Ore", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 601, name: "Iron Ore", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 602, name: "Gold Ore", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 603, name: "Meteorite Shard", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 610, name: "Broken Circuit", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 623, name: "Pure Water", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 629, name: "Beast Hide", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 632, name: "Pyrite", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 633, name: "Amber", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 637, name: "Machine Core", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 639, name: "Black Pearl", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 680, name: "Crystal", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 686, name: "Pearl", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 687, name: "Moldavite", category: ItemCategory::Material, max_qty: 99 },
    ItemDef { id: 688, name: "Meteorite", category: ItemCategory::Material, max_qty: 99 },
    // Key items
    ItemDef { id: 820, name: "Access Key 1", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 821, name: "Access Key 2", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 822, name: "Access Key 3", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 845, name: "Shopping Center Key", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 920, name: "Animal Bait Sachet S", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 921, name: "Animal Bait Sachet M", category: ItemCategory::Key, max_qty: 1 },
    ItemDef { id: 922, name: "Animal Bait Sachet L", category: ItemCategory::Key, max_qty: 1 },
    // Cosmetics
    ItemDef { id: 980, name: "Dress Module", category: ItemCategory::Cosmetic, max_qty: 1 },
    ItemDef { id: 981, name: "Heavy Armor A", category: ItemCategory::Cosmetic, max_qty: 1 },
    ItemDef { id: 982, name: "Heavy Armor B", category: ItemCategory::Cosmetic, max_qty: 1 },
    ItemDef { id: 983, name: "DLC Outfit (2B)", category: ItemCategory::Cosmetic, max_qty: 1 },
    ItemDef { id: 984, name: "DLC Outfit (9S)", category: ItemCategory::Cosmetic, max_qty: 1 },
    ItemDef { id: 985, name: "DLC Outfit (A2)", category: ItemCategory::Cosmetic, max_qty: 1 },
];

pub fn item_max_qty(item_id: i32) -> i32 {
    if let Some(item) = ITEMS.iter().find(|i| i.id == item_id) {
        return item.max_qty;
    }
    if FISH_ENTRIES.iter().any(|f| f.item_id == item_id) {
        return 99;
    }
    99
}

/// Exact cumulative EXP required to reach levels 1..=99 in NieR: Automata.
pub const EXP_LEVEL_TABLE: [i32; 99] = [
    0, 48, 139, 294, 525, 843, 1_259, 1_782, 2_421, 3_184, // 1..=10
    4_080, 5_116, 6_300, 7_638, 9_139, 10_809, 12_654, 14_682, 16_898, 19_309, // 11..=20
    21_920, 24_739, 27_770, 31_019, 34_493, 38_196, 42_134, 46_312, 50_736, 55_412, // 21..=30
    60_343, 65_536, 70_994, 76_724, 82_730, 89_017, 95_590, 102_453, 109_611, 117_070, // 31..=40
    124_832, 132_904, 141_288, 149_991, 159_016, 168_368, 178_051, 188_068, 198_426, 209_127, // 41..=50
    220_177, 231_578, 243_336, 255_454, 267_937, 280_788, 294_011, 307_611, 321_591, 335_956, // 51..=60
    350_709, 365_854, 381_395, 397_336, 413_680, 430_431, 447_594, 465_171, 483_167, 501_585, // 61..=70
    520_429, 539_702, 559_408, 579_552, 600_135, 621_162, 642_637, 664_562, 686_942, 709_780, // 71..=80
    733_079, 756_843, 781_075, 805_779, 830_958, 856_615, 882_754, 909_379, 936_491, 964_096, // 81..=90
    992_196, 1_020_794, 1_049_894, 1_079_499, 1_109_612, 1_140_237, 1_171_376, 1_203_033, 1_235_211, // 91..=99
];

pub fn level_from_exp(exp: i32) -> u32 {
    let e = exp.max(0);
    EXP_LEVEL_TABLE
        .iter()
        .rposition(|&req| e >= req)
        .map(|i| (i + 1) as u32)
        .unwrap_or(1)
}

pub fn exp_for_level(level: u32) -> i32 {
    let idx = level.clamp(1, 99) as usize - 1;
    EXP_LEVEL_TABLE[idx]
}

/// Chapter Select numbers & names matching the in-game menu.
pub const CHAPTERS: &[(i32, &str)] = &[
    (0, "Ch. 01-01 Prologue"),
    (1, "Ch. 01 Prologue"),
    (2, "Ch. 02 Resistance Camp"),
    (3, "Ch. 03 Adam and Eve"),
    (4, "Ch. 04 Amusement Park"),
    (5, "Ch. 05-03 Alien Ship"),
    (6, "Ch. 06 King of the Forest"),
    (7, "Ch. 07 Lost Child"),
    (8, "Ch. 08 Copied City"),
    (9, "Ch. 09 Deranged Religion"),
    (10, "Ch. 10 Loss"),
    (11, "Ch. 11 Full-scale Attack"),
    (12, "Ch. 12 Memories of Sand"),
    (13, "Ch. 13 Meat Box"),
    (14, "Ch. 14 Pascal's Despair"),
    (15, "Ch. 15 Soul Box"),
    (16, "Ch. 16 God Box"),
    (17, "Ch. 17 The Tower"),
];

pub fn chapter_label(chapter: i32) -> &'static str {
    CHAPTERS
        .iter()
        .find(|&&(c, _)| c == chapter)
        .map(|&(_, name)| name)
        .unwrap_or("Unknown Chapter")
}

/// All 61 vanilla archive entry IDs.
pub const ARCHIVE_IDS: &[i32] = &[
    1020000, 1020010, 1020020, 1020030, 1020040, 1020050, 1020060, 1020070, 1040010, 1050010,
    1080010, 1090000, 1090010, 1090020, 1090030, 1090040, 1090060, 1090070, 1090080, 1100010,
    1120000, 1120010, 1120020, 1120030, 1130010, 1140000, 1140010, 1140020, 1140030, 1150010,
    1160010, 1161050, 1170000, 1170010, 1170020, 1170030, 1170040, 1170050, 1170060, 1170070,
    1170080, 1170090, 1170100, 1170105, 1170110, 1170112, 1170114, 1170116, 1170118, 1170120,
    1170130, 1170140, 1170150, 1170160, 1170170, 1170180, 1170190, 1170200, 1170210, 1170220,
    1180010,
];

/// Detailed archive entry labels (same order as `ARCHIVE_IDS`).
pub const ARCHIVE_ENTRIES: &[(i32, &str)] = &[
    (1020000, "Pearl Harbor: Descent Summary"),
    (1020010, "Pearl Harbor: YoRHa Gunner 16"),
    (1020020, "Pearl Harbor: YoRHa Attacker 4"),
    (1020030, "Pearl Harbor: YoRHa Attacker 2"),
    (1020040, "Pearl Harbor: YoRHa Scanner 21"),
    (1020050, "Pearl Harbor: Resistance Anemone"),
    (1020060, "Pearl Harbor: Resistance Rose"),
    (1020070, "Pearl Harbor: Command Report"),
    (1040010, "Desert: Machine Record 01"),
    (1050010, "Amusement Park: Theater Log"),
    (1080010, "Copied City: Server Memo"),
    (1090000, "Factory: Religious Pamphlet 1"),
    (1090010, "Factory: Religious Pamphlet 2"),
    (1090020, "Factory: Religious Pamphlet 3"),
    (1090030, "Factory: Religious Pamphlet 4"),
    (1090040, "Factory: Religious Pamphlet 5"),
    (1090060, "Factory: Machine Log A"),
    (1090070, "Factory: Machine Log B"),
    (1090080, "Factory: Machine Log C"),
    (1100010, "Forest: Castle Archives"),
    (1120000, "Old World: Document 1"),
    (1120010, "Old World: Document 2"),
    (1120020, "Old World: Document 3"),
    (1120030, "Old World: Document 4"),
    (1130010, "Bunker: Operator Log"),
    (1140000, "Project YoRHa: Report 1"),
    (1140010, "Project YoRHa: Report 2"),
    (1140020, "Project YoRHa: Report 3"),
    (1140030, "Project YoRHa: Report 4"),
    (1150010, "Council of Humanity: Broadcast"),
    (1160010, "Resistance: Supply Note"),
    (1161050, "Resistance: Camp Journal"),
    (1170000, "Tower: Archive Record 01"),
    (1170010, "Tower: Archive Record 02"),
    (1170020, "Tower: Archive Record 03"),
    (1170030, "Tower: Archive Record 04"),
    (1170040, "Tower: Archive Record 05"),
    (1170050, "Tower: Archive Record 06"),
    (1170060, "Tower: Archive Record 07"),
    (1170070, "Tower: Archive Record 08"),
    (1170080, "Tower: Archive Record 09"),
    (1170090, "Tower: Archive Record 10"),
    (1170100, "Tower: Archive Record 11"),
    (1170105, "Tower: Archive Record 12"),
    (1170110, "Tower: Archive Record 13"),
    (1170112, "Tower: Archive Record 14"),
    (1170114, "Tower: Archive Record 15"),
    (1170116, "Tower: Archive Record 16"),
    (1170118, "Tower: Archive Record 17"),
    (1170120, "Tower: Archive Record 18"),
    (1170130, "Tower: Archive Record 19"),
    (1170140, "Tower: Archive Record 20"),
    (1170150, "Tower: Archive Record 21"),
    (1170160, "Tower: Archive Record 22"),
    (1170170, "Tower: Archive Record 23"),
    (1170180, "Tower: Archive Record 24"),
    (1170190, "Tower: Archive Record 25"),
    (1170200, "Tower: Archive Record 26"),
    (1170210, "Tower: Archive Record 27"),
    (1170220, "Tower: Archive Record 28"),
    (1180010, "Emil's Memories: Final Letter"),
];

/// All 11 vanilla picture book entry IDs.
pub const PICTURE_BOOK_IDS: &[i32] = &[
    7001, 7002, 7003, 7004, 7005, 7006, 7007, 7008, 7011, 7012, 7013,
];

pub const PICTURE_BOOK_ENTRIES: &[(i32, &str)] = &[
    (7001, "Spirit of Fire"),
    (7002, "Treasured Items"),
    (7003, "Parenticide"),
    (7004, "The Kind King"),
    (7005, "A Reason to Live"),
    (7006, "Escape"),
    (7007, "In the Deep Sea"),
    (7008, "Memories of War"),
    (7011, "Restraints"),
    (7012, "Revenge"),
    (7013, "Together"),
];

#[derive(Clone, Copy, Debug)]
pub struct FishDef {
    pub index: usize,
    pub item_id: i32,
    pub name: &'static str,
}

/// All 41 Fishing Encyclopedia entries (`index` maps to MSB-first bit in `PD_FISH_CAUGHT` / `OFF_FISH_SD`).
pub const FISH_ENTRIES: &[FishDef] = &[
    FishDef { index: 0, item_id: 8001, name: "Arowana" },
    FishDef { index: 1, item_id: 8002, name: "Twinfish" },
    FishDef { index: 2, item_id: 8003, name: "Killifish" },
    FishDef { index: 3, item_id: 8004, name: "Carp" },
    FishDef { index: 4, item_id: 8005, name: "Koi Carp" },
    FishDef { index: 5, item_id: 8006, name: "Bloatfish" },
    FishDef { index: 6, item_id: 8007, name: "Bream" },
    FishDef { index: 7, item_id: 8008, name: "Freshwater Ray" },
    FishDef { index: 8, item_id: 8009, name: "Fur Carp" },
    FishDef { index: 9, item_id: 8010, name: "Twoface" },
    FishDef { index: 10, item_id: 8011, name: "Water Flea" },
    FishDef { index: 11, item_id: 8012, name: "Oil Sardine" },
    FishDef { index: 12, item_id: 8013, name: "Coelacanth" },
    FishDef { index: 13, item_id: 8014, name: "Blowfish" },
    FishDef { index: 14, item_id: 8015, name: "Swordfish" },
    FishDef { index: 15, item_id: 8016, name: "Mackerel" },
    FishDef { index: 16, item_id: 8017, name: "Horseshoe Crab" },
    FishDef { index: 17, item_id: 8018, name: "Starfish" },
    FishDef { index: 18, item_id: 8019, name: "Beetle Fish" },
    FishDef { index: 19, item_id: 8020, name: "Arapaima" },
    FishDef { index: 20, item_id: 8021, name: "Basking Shark" },
    FishDef { index: 21, item_id: 8022, name: "Arowana Machine" },
    FishDef { index: 22, item_id: 8023, name: "Twinfish Machine" },
    FishDef { index: 23, item_id: 8024, name: "Killifish Machine" },
    FishDef { index: 24, item_id: 8025, name: "Carp Machine" },
    FishDef { index: 25, item_id: 8026, name: "Koi Carp Machine" },
    FishDef { index: 26, item_id: 8027, name: "Bloatfish Machine" },
    FishDef { index: 27, item_id: 8028, name: "Bream Machine" },
    FishDef { index: 28, item_id: 8029, name: "Freshwater Ray Machine" },
    FishDef { index: 29, item_id: 8030, name: "Fur Carp Machine" },
    FishDef { index: 30, item_id: 8031, name: "Twoface Machine" },
    FishDef { index: 31, item_id: 8032, name: "Water Flea Machine" },
    FishDef { index: 32, item_id: 8033, name: "Oil Sardine Machine" },
    FishDef { index: 33, item_id: 8034, name: "Coelacanth Machine" },
    FishDef { index: 34, item_id: 8035, name: "Blowfish Machine" },
    FishDef { index: 35, item_id: 8036, name: "Swordfish Machine" },
    FishDef { index: 36, item_id: 8037, name: "Mackerel Machine" },
    FishDef { index: 37, item_id: 8038, name: "Horseshoe Crab Machine" },
    FishDef { index: 38, item_id: 8039, name: "Starfish Machine" },
    FishDef { index: 39, item_id: 8040, name: "Beetle Fish Machine" },
    FishDef { index: 40, item_id: 8041, name: "Arapaima Machine" },
];

/// Unit Data / Enemy List categories (each word index matches `ENEMY_LIST_100_MASK`).
pub const UNIT_DATA_GROUPS: &[(usize, &str, u32)] = &[
    (0, "Standard Machines", 0xFDFF_FFFF),
    (1, "Desert & Amusement Machines", 0xFFFF_FFFF),
    (2, "Forest & Special Machines", 0xFFF5_C77F),
    (3, "Enhanced & EMP Machines", 0xFFFF_FFFF),
    (4, "Peculiar & Boss Units", 0xF4FE_7FFF),
    (5, "YoRHa & Special Units", 0xFE5F_F7DF),
];

/// Tutorial entries (word index + bit mask matching `TUTORIALS_100_MASK`).
pub const TUTORIAL_ENTRIES: &[(usize, u32, &str)] = &[
    (0, 0x8000_0000, "Controls & Movement"),
    (0, 0x4000_0000, "Camera Controls"),
    (0, 0x2000_0000, "Light & Heavy Attacks"),
    (0, 0x1000_0000, "Evading & Countering"),
    (0, 0x0800_0000, "Pod Firing"),
    (0, 0x0400_0000, "Pod Programs"),
    (0, 0x0200_0000, "Lock-On"),
    (0, 0x0100_0000, "Quick Menu"),
    (0, 0x0080_0000, "Weapon Switching"),
    (0, 0x0040_0000, "Plug-in Chips"),
    (0, 0x0020_0000, "Saving & Access Points"),
    (0, 0x0010_0000, "Retrieving Bodies"),
    (0, 0x0008_0000, "Map & Objectives"),
    (0, 0x0004_0000, "Fishing"),
    (0, 0x0002_0000, "Animal Riding"),
    (0, 0x0001_0000, "Hacking"),
    (0, 0x0000_8000, "Self-Destruct"),
    (0, 0x0000_4000, "Debug Menu"),
    (1, 0x0040_0000, "Chapter Select"),
    (1, 0x0020_0000, "Trophy Shop"),
    (1, 0x0000_0100, "Extra Controls"),
];

/// Vanilla accessory IDs mapped to their item IDs and display names.
pub const ACCESSORIES: &[(u32, i32, &str)] = &[
    (0, 0, "None"),
    (1, 992, "Lunar Tear"),
    (2, 994, "Machine Mask"),
    (3, 995, "Adam's Glasses"),
    (4, 990, "Machine Head"),
    (5, 993, "Emil Mask"),
    (6, 991, "Emil Head"),
    (7, 996, "Alien Mask"),
    (8, 997, "Valve 1"),
    (9, 998, "Valve 2"),
    (10, 999, "Valve 3"),
    (11, 870, "Valve 4"),
    (12, 873, "Blue Ribbon"),
    (13, 874, "Pink Ribbon"),
    (14, 871, "No Blindfold"),
    (15, 872, "A2 Long Hair Wig"),
    (16, 876, "Forest Mask"),
    (17, 877, "Matsuda Mask"),
    (18, 878, "Sato Mask"),
    (19, 875, "Desert Mask"),
];

pub const OUTFITS: &[(u32, &str)] = &[
    (0, "Default"),
    (1, "DLC Outfit"),
    (2, "Heavy Armor A"),
    (3, "Heavy Armor B"),
];

pub const POD_SKINS: &[(u32, &str)] = &[
    (u32::MAX, "Default"),
    (0, "Play System Pod"),
    (1, "Grimoire Weiss"),
    (2, "Cardboard Pod"),
    (3, "Blue Stripes Pod"),
    (4, "Retro Red Pod"),
    (5, "Retro White Pod"),
    (6, "Retro Black Pod"),
    (7, "Retro Grey Pod"),
    (8, "Retro Purple Pod"),
    (9, "Amazarashi Head"),
];

pub const HAIR_SPRAYS: &[(u8, &str)] = &[
    (0, "Default"),
    (1, "White"),
    (2, "Black"),
    (3, "Brown"),
    (4, "Red"),
    (5, "Blue"),
    (6, "Green"),
    (7, "Purple"),
    (8, "Ash Grey"),
    (9, "Golden"),
    (10, "Pastel Pink"),
    (11, "Light Blue"),
    (12, "Lime Green"),
    (13, "Light Purple"),
    (14, "Neon White"),
    (15, "Neon Yellow"),
    (16, "Neon Pink"),
    (17, "Neon Blue"),
    (18, "Neon Green"),
    (19, "Neon Violet"),
];

pub const DIFFICULTIES: &[(i32, &str)] = &[
    (0, "Easy"),
    (1, "Normal"),
    (2, "Hard"),
    (3, "Very Hard"),
];

pub const BUDDY_STYLES: &[(i32, &str)] = &[
    (0, "Balanced"),
    (1, "Close Range"),
    (2, "Long Range"),
    (3, "Aggressive"),
    (4, "Cautious"),
    (5, "Passive"),
];

pub const ENDINGS: &[(u32, &str)] = &[
    (0, "A"), (1, "B"), (2, "C"), (3, "D"), (4, "E"), (5, "F"), (6, "G"), (7, "H"), (8, "I"),
    (9, "J"), (10, "K"), (11, "L"), (12, "M"), (13, "N"), (14, "O"), (15, "P"), (16, "Q"),
    (17, "R"), (18, "S"), (19, "T"), (20, "U"), (21, "V"), (22, "W"), (23, "X"), (24, "Y"),
    (25, "Z"), (26, "△"),
];

// 100% completion bitmasks
pub const ENEMY_LIST_100_MASK: [u32; 7] = [
    0xFDFF_FFFF, 0xFFFF_FFFF, 0xFFF5_C77F, 0xFFFF_FFFF, 0xF4FE_7FFF, 0xFE5F_F7DF, 0x0000_0000,
];
pub const ENEMY_INTEL_100_MASK: [u32; 2] = [0xFFE1_FFFF, 0xDEFA_7D00];
pub const FISH_CAUGHT_PD_100_MASK: [u32; 2] = [0xFFFF_FFFF, 0xFFE0_0000];
pub const FISH_CAUGHT_SD_100_MASK: [u32; 2] = [0xFFFF_FFFF, 0xFF80_0000];
pub const NOVEL_READ_100_MASK: u32 = 0xFC00_0000;
pub const RADAR_AREAS_100_MASK: u32 = 0xFF8F_FC00;
pub const TUTORIALS_100_MASK: [u32; 2] = [0xFFFF_C000, 0x0060_0100];
