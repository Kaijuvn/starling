// LD Menu's rules, with nothing of the game in them: the effect tables, the
// module toggles, the ore and ESP block lists. Injected as
// `crate::game::ldmenu`; native.rs applies them, apply.rs (potions module)
// gives and clears the effects, melee.rs (entities module) is the attack
// bridge, hand.rs the swing bridge, remote.rs the server-packet bridge.
//
// LD Menu by Ly Dung — a utility panel in the style of Meteor Client's module
// list, written for the native-mods surface of Starling/Horizon (no Java).

pub const ID: &str = "ldmenu";
pub const VERSION: &str = "1.5.0";
pub const DESCRIPTION: &str = "LD Menu by Ly Dung — menu kieu Meteor, tieng Viet: hieu ung co cap I-V, \
     Aimbot, Kill Aura, Triggerbot, Auto Click, Tu dong Totem, Tu dong Crystal, ESP nguoi choi/mob/ruong \
     (ke ca tang hinh), Hitbox to, Bay, Sprint, X-ray, Tu dong dao quang, HUD danh sach module, xem seed.";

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

/// The plain effect toggles (rows 8..20), amplifier 0 (level I), or II where
/// noted in the label.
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
/// native.rs reads them every game tick.
pub const SPECIALS: &[&str] = &[
    "[PvP] Aimbot (muot, tu nham muc tieu)",
    "[PvP] Kill Aura (tu danh gan)",
    "[PvP] Triggerbot (danh khi ngam trung)",
    "[PvP] Auto Click (danh lien tuc)",
    "[PvP] Aimbot Player (chi nguoi choi)",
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
pub const SPECIAL_COUNT: usize = 16;
/// Special toggle indices inside [`SPECIALS`].
pub const SP_AIMBOT: usize = 0;
pub const SP_KILLAURA: usize = 1;
pub const SP_TRIGGERBOT: usize = 2;
pub const SP_AUTOCLICK: usize = 3;
pub const SP_AIMPLAYER: usize = 4;
pub const SP_TOTEM: usize = 5;
pub const SP_CRYSTAL: usize = 6;
pub const SP_JUMP: usize = 7;
pub const SP_FLY: usize = 8;
pub const SP_SPRINT: usize = 9;
pub const SP_NOFALL: usize = 10;
pub const SP_ESP_PLAYER: usize = 11;
pub const SP_ESP_MOB: usize = 12;
pub const SP_XRAY: usize = 13;
pub const SP_MINE: usize = 14;
pub const SP_HUD: usize = 15;

/// Row numbers on the page.
pub const SPECIAL_BASE: usize = LEVEL_COUNT + PLAIN_COUNT; // 20
pub const HITBOX_ROW: usize = SPECIAL_BASE + SPECIAL_COUNT; // 36
pub const ESP_BLOCK_BASE: usize = HITBOX_ROW + 1; // 37
pub const ESP_BLOCK_COUNT: usize = 6;
pub const ORE_ROW: usize = ESP_BLOCK_BASE + ESP_BLOCK_COUNT; // 43
pub const SCAN_ROW: usize = ORE_ROW + 1; // 44
pub const BLOCK_ROW: usize = ORE_ROW + 2; // 45
pub const SEED_ROW: usize = ORE_ROW + 3; // 46
pub const CLEAR_ROW: usize = ORE_ROW + 4; // 47
pub const REAPPLY_ROW: usize = ORE_ROW + 5; // 48
pub const BUTTON_COUNT: usize = ORE_ROW + 6; // 49

/// The toggle store has one slot per plain effect, per special and per ESP
/// block row (level effects and the hitbox row keep a number instead).
pub const ON_COUNT: usize = PLAIN_COUNT + SPECIAL_COUNT + ESP_BLOCK_COUNT; // 34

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

/// Aimbot's reach, in blocks.
pub const AIM_RANGE: f64 = 20.0;
/// Kill Aura's / Auto Click's reach, in blocks (the game's own attack range
/// still applies).
pub const AURA_RANGE: f64 = 4.0;
/// Triggerbot's gaze reach (the game's own pick reach), in blocks.
pub const GAZE_RANGE: f64 = 4.5;
/// Scan box: +-this on each axis around the player.
pub const SCAN_RADIUS: i32 = 16;
/// ESP block scan box: +-this on each axis.
pub const ESP_RADIUS: i32 = 24;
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
