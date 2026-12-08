// LD Menu's rules, with nothing of the game in them: the effect tables, the
// module toggles, the per-module settings, the ore and ESP block lists.
// Injected as `crate::game::ldmenu`; native.rs applies them, apply.rs
// (potions module) gives and clears the effects, melee.rs (entities module)
// is the attack bridge, hand.rs the swing bridge, remote.rs the server
// packet bridge.
//
// LD Menu by Ly Dung — a utility panel in the style of Meteor Client's module
// list, written for the native-mods surface of Starling/Horizon (no Java).

pub const ID: &str = "ldmenu";
pub const VERSION: &str = "1.6.0";
pub const DESCRIPTION: &str = "LD Menu by Ly Dung — menu kieu Meteor, tieng Viet: hieu ung cap I-V, \
     Aimbot/Kill Aura co setting muc tieu (nguoi choi/mob), tam xa, toc do; Tu dong Totem/Crystal, \
     ESP nguoi choi/mob/ruong (ke ca tang hinh), Hitbox to, Bay, Sprint, X-ray, Tu dong dao quang, \
     HUD danh sach module, xem seed.";

/// An effect row that cycles Tat -> I -> II -> III -> IV -> V: the mob effect
/// id (vanilla's, without the namespace) and its label.
pub struct LevelEffect {
    pub effect: &'static str,
    pub label: &'static str,
}

/// The level effects, in the page's order (rows 0..8). The amplifier the
/// effect gets is the shown level minus one (I = 0).
pub const LEVEL_EFFECTS: &[LevelEffect] = &[
    LevelEffect { effect: "strength",      label: "Danh manh" },
    LevelEffect { effect: "resistance",    label: "Giam sat thuong" },
    LevelEffect { effect: "haste",         label: "Dao nhanh" },
    LevelEffect { effect: "speed",         label: "Chay nhanh" },
    LevelEffect { effect: "regeneration",  label: "Hoi mau" },
    LevelEffect { effect: "jump_boost",    label: "Nhay cao" },
    LevelEffect { effect: "absorption",    label: "Mau vang" },
    LevelEffect { effect: "health_boost",  label: "Them tim" },
];
pub const LEVEL_COUNT: usize = 8;
/// The level names, index 0 = off.
pub const LEVEL_NAMES: &[&str] = &["Tat", "I", "II", "III", "IV", "V"];

/// A plain on/off effect row: the mob effect id and its label.
pub struct PlainEffect {
    pub effect: &'static str,
    pub label: &'static str,
}

/// The plain effect toggles (rows 8..20), level I.
pub const PLAIN_EFFECTS: &[PlainEffect] = &[
    PlainEffect { effect: "night_vision",    label: "Nhin sang trong toi" },
    PlainEffect { effect: "fire_resistance", label: "Chong lua" },
    PlainEffect { effect: "water_breathing", label: "Tho duoi nuoc" },
    PlainEffect { effect: "conduit_power",   label: "Suc manh duoi nuoc" },
    PlainEffect { effect: "dolphins_grace",  label: "Boi nhanh" },
    PlainEffect { effect: "slow_falling",    label: "Roi cham" },
    PlainEffect { effect: "invisibility",    label: "Tang hinh" },
    PlainEffect { effect: "saturation",      label: "Khong doi bung" },
    PlainEffect { effect: "luck",            label: "May man" },
    PlainEffect { effect: "poison",          label: "Trung doc (cho vui)" },
    PlainEffect { effect: "wither",          label: "Hieu ung Withc (cho vui)" },
    PlainEffect { effect: "glowing",         label: "Phat sang (minh tu sang)" },
];
pub const PLAIN_COUNT: usize = 12;

/// The module toggles after the effects (rows 20..35), with group prefixes.
/// native.rs reads them every game tick. (Aimbot's player/mob choice moved
/// into the Aimbot settings below, as Meteor does it.)
pub const SPECIALS: &[&str] = &[
    "[PvP] Aimbot (muot, tu nham muc tieu)",
    "[PvP] Kill Aura (tu danh gan)",
    "[PvP] Triggerbot (danh khi ngam trung)",
    "[PvP] Auto Click (danh lien tuc)",
    "[PvP] Tu dong Totem",
    "[PvP] Tu dong Crystal (server)",
    "[PvP] Tu dong nhay crit",
    "[Di chuyen] Bay",
    "[Di chuyen] Sprint tu dong",
    "[Di chuyen] Chong nga (world cua ban)",
    "[ESP] Nguoi choi (ke ca dang tang hinh)",
    "[ESP] Mob",
    "[The gioi] X-ray (tim quang)",
    "[The gioi] Tu dong dao quang",
    "[HUD] Hien danh sach dang bat (goc phai man hinh)",
];
pub const SPECIAL_COUNT: usize = 15;
/// Special toggle indices inside [`SPECIALS`].
pub const SP_AIMBOT: usize = 0;
pub const SP_KILLAURA: usize = 1;
pub const SP_TRIGGERBOT: usize = 2;
pub const SP_AUTOCLICK: usize = 3;
pub const SP_TOTEM: usize = 4;
pub const SP_CRYSTAL: usize = 5;
pub const SP_JUMP: usize = 6;
pub const SP_FLY: usize = 7;
pub const SP_SPRINT: usize = 8;
pub const SP_NOFALL: usize = 9;
pub const SP_ESP_PLAYER: usize = 10;
pub const SP_ESP_MOB: usize = 11;
pub const SP_XRAY: usize = 12;
pub const SP_MINE: usize = 13;
pub const SP_HUD: usize = 14;

/// One module setting row that cycles a value per click (Meteor's per-module
/// settings, flattened into rows).
pub struct Cycler {
    pub label: &'static str,
    pub names: &'static [&'static str],
}

/// The settings, right after the module rows. The values the codes read live
/// in the tables under them; the cycler's state is an index into `names`.
pub const CYCLERS: &[Cycler] = &[
    Cycler { label: "Aimbot - Muc tieu",     names: &["Tat ca", "Chi nguoi choi", "Chi mob"] },
    Cycler { label: "Aimbot - Tam xa",       names: &["10 o", "15 o", "20 o", "30 o"] },
    Cycler { label: "Aimbot - Toc do quay",  names: &["Cham", "Vua", "Nhanh", "Tuc thi"] },
    Cycler { label: "Kill Aura - Muc tieu",  names: &["Tat ca", "Chi nguoi choi", "Chi mob"] },
    Cycler { label: "Kill Aura - Tam danh",  names: &["3 o", "4 o", "5 o", "6 o"] },
    Cycler { label: "Auto Click - Toc do",   names: &["Cham", "Vua", "Nhanh"] },
    Cycler { label: "X-ray - Ban kinh quet", names: &["8 o", "16 o", "24 o", "32 o"] },
    Cycler { label: "ESP block - Ban kinh",  names: &["16 o", "24 o", "32 o", "48 o"] },
];
pub const CYCLER_COUNT: usize = 8;
/// Cycler indices inside [`CYCLERS`].
pub const CY_AIM_TARGET: usize = 0;
pub const CY_AIM_RANGE: usize = 1;
pub const CY_AIM_SPEED: usize = 2;
pub const CY_KA_TARGET: usize = 3;
pub const CY_KA_RANGE: usize = 4;
pub const CY_CLICK_SPEED: usize = 5;
pub const CY_SCAN_RADIUS: usize = 6;
pub const CY_ESP_RADIUS: usize = 7;
/// The values the cyclers' names stand for, same order.
pub const AIM_RANGES: &[f64] = &[10.0, 15.0, 20.0, 30.0];
pub const AIM_SPEEDS: &[f32] = &[0.2, 0.45, 0.7, 1.0];
pub const KA_RANGES: &[f64] = &[3.0, 4.0, 5.0, 6.0];
pub const CLICK_TICKS: &[u32] = &[10, 7, 5];
pub const SCAN_RADII: &[i32] = &[8, 16, 24, 32];
pub const ESP_RADII: &[i32] = &[16, 24, 32, 48];

/// Row numbers on the page.
pub const SPECIAL_BASE: usize = LEVEL_COUNT + PLAIN_COUNT; // 20
pub const SETTINGS_BASE: usize = SPECIAL_BASE + SPECIAL_COUNT; // 35
pub const HITBOX_ROW: usize = SETTINGS_BASE + CYCLER_COUNT; // 43
pub const ESP_BLOCK_BASE: usize = HITBOX_ROW + 1; // 44
pub const ESP_BLOCK_COUNT: usize = 6;
pub const ORE_ROW: usize = ESP_BLOCK_BASE + ESP_BLOCK_COUNT; // 50
pub const SCAN_ROW: usize = ORE_ROW + 1; // 51
pub const BLOCK_ROW: usize = ORE_ROW + 2; // 52
pub const SEED_ROW: usize = ORE_ROW + 3; // 53
pub const CLEAR_ROW: usize = ORE_ROW + 4; // 54
pub const REAPPLY_ROW: usize = ORE_ROW + 5; // 55
pub const BUTTON_COUNT: usize = ORE_ROW + 6; // 56

/// The toggle store has one slot per plain effect, per special and per ESP
/// block row (level effects, settings and the hitbox row keep numbers).
pub const ON_COUNT: usize = PLAIN_COUNT + SPECIAL_COUNT + ESP_BLOCK_COUNT; // 33

/// The hitbox row's scale choices (x1 = vanilla, off).
pub const HITBOX_SCALES: &[f32] = &[1.0, 1.5, 2.0, 3.0];
pub const HITBOX_NAMES: &[&str] = &["x1 (tat)", "x1.5", "x2", "x3"];

/// (ore name suffix, Vietnamese label) — the ore row cycles through these.
/// The suffix match takes the deepslate variants along.
pub const ORES: &[(&str, &str)] = &[
    ("diamond_ore", "Kim cuong"),
    ("ancient_debris", "Netherite"),
    ("gold_ore", "Vang"),
    ("iron_ore", "Sat"),
    ("redstone_ore", "Redstone"),
    ("lapis_ore", "Lapis lazuli"),
    ("emerald_ore", "Ngoc luc bao"),
    ("copper_ore", "Dong"),
    ("coal_ore", "Than"),
];

/// The ESP block rows' labels, in row order. Matching lives in native.rs.
pub const ESP_BLOCK_LABELS: &[&str] = &[
    "[ESP] Ruong",
    "[ESP] Ruong Ender",
    "[ESP] Shulker",
    "[ESP] Thung",
    "[ESP] Lo nung",
    "[ESP] Spawner",
];

/// Triggerbot's gaze reach (the game's own pick reach), in blocks.
pub const GAZE_RANGE: f64 = 4.5;
/// Auto mine digs once the ore is this near (the game's reach is ~4.5).
pub const MINE_REACH: f64 = 4.0;
/// Walking speed while auto-mining (vanilla walk is ~0.2158).
pub const MINE_SPEED: f64 = 0.2158;
/// The totem's item id as the registry names it.
pub const TOTEM_ITEM: &str = "minecraft:totem_of_undying";
/// The end crystal's item id.
pub const CRYSTAL_ITEM: &str = "minecraft:end_crystal";
/// Vanilla's jump impulse (0.42), for the auto-jump crit hop.
pub const JUMP_VELOCITY: f64 = 0.42;
