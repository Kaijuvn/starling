// LD Menu's rules, with nothing of the game in them: the toggle table, the
// aimbot setting and the settings' on/off values. Injected as
// `crate::game::ldmenu`; native.rs applies them, apply.rs (in the potions
// module) gives and clears the effects.
//
// LD Menu by Ly Dung — a utility panel in the style of Meteor Client's module
// list, written for the native-mods surface of Starling/Horizon (no Java).

pub const ID: &str = "ldmenu";
pub const VERSION: &str = "1.0.0";
pub const DESCRIPTION: &str = "LD Menu by Ly Dung — bang tien ich kieu Meteor: 17 hieu ung \
     (Night Vision, Speed, Haste...), Aimbot, xem seed. Hieu ung tu bat lai sau khi chet.";

/// One effect toggle: its setting key (the file keeps `on`/`off`), the mob
/// effect it gives the world's own player, the amplifier (0 = level I) and
/// its label on the settings page.
pub struct Toggle {
    pub setting: &'static str,
    pub effect: &'static str,
    pub amplifier: i32,
    pub label: &'static str,
}

/// The effect toggles, in the page's order. Effects are vanilla's; apply.rs
/// names them `minecraft:<id>`.
pub const TOGGLES: &[Toggle] = &[
    Toggle { setting: "night-vision",    effect: "night_vision",    amplifier: 0, label: "Night Vision (sang trong toi)" },
    Toggle { setting: "speed",           effect: "speed",           amplifier: 1, label: "Speed II (chay nhanh)" },
    Toggle { setting: "haste",           effect: "haste",           amplifier: 1, label: "Haste II (dao nhanh)" },
    Toggle { setting: "jump-boost",      effect: "jump_boost",      amplifier: 1, label: "Jump Boost II (nhay cao)" },
    Toggle { setting: "strength",        effect: "strength",        amplifier: 1, label: "Strength II (danh manh)" },
    Toggle { setting: "regeneration",    effect: "regeneration",    amplifier: 1, label: "Regeneration II (hoi mau)" },
    Toggle { setting: "resistance",      effect: "resistance",      amplifier: 1, label: "Resistance II (giam sat thuong)" },
    Toggle { setting: "fire-resistance", effect: "fire_resistance", amplifier: 0, label: "Fire Resistance (chong lua)" },
    Toggle { setting: "water-breathing", effect: "water_breathing", amplifier: 0, label: "Water Breathing (tho duoi nuoc)" },
    Toggle { setting: "conduit-power",   effect: "conduit_power",   amplifier: 0, label: "Conduit Power (suc manh duoi nuoc)" },
    Toggle { setting: "dolphins-grace",  effect: "dolphins_grace",  amplifier: 0, label: "Dolphin's Grace (boi nhanh)" },
    Toggle { setting: "slow-falling",    effect: "slow_falling",    amplifier: 0, label: "Slow Falling (roi cham)" },
    Toggle { setting: "invisibility",    effect: "invisibility",    amplifier: 0, label: "Invisibility (tang hinh)" },
    Toggle { setting: "absorption",      effect: "absorption",      amplifier: 1, label: "Absorption II (mau vang)" },
    Toggle { setting: "health-boost",    effect: "health_boost",    amplifier: 1, label: "Health Boost II (them tim)" },
    Toggle { setting: "saturation",      effect: "saturation",      amplifier: 0, label: "Saturation (khong doi)" },
    Toggle { setting: "luck",            effect: "luck",            amplifier: 0, label: "Luck (may man)" },
];

/// The aimbot: a plain on/off setting (no effect); native.rs turns the view
/// to the nearest mob every tick while it is on.
pub const AIMBOT_SETTING: &str = "aimbot";
pub const AIMBOT_LABEL: &str = "Aimbot (tu nham vao sinh vat gan nhat)";
/// Its reach, in blocks.
pub const AIMBOT_RANGE: f64 = 20.0;

/// The action rows after the toggles (a click does, not toggles).
pub const SEED_LABEL: &str = ">> Xem seed cua world nay";
pub const CLEAR_LABEL: &str = ">> Tat het hieu ung";
pub const REAPPLY_LABEL: &str = ">> Bat lai cac hieu ung dang chon";

/// A setting value read as a switch: "on" is on, anything else is off.
pub fn on(value: Option<&str>) -> bool {
    matches!(value, Some("on"))
}
