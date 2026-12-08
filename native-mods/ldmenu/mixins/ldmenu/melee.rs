// LD Menu's combat bridge, injected into the melee module as `ldmenu_melee`:
// `attack`, `attack_strength_scale` and `attack_mob` are pub(super) here, so
// the mod's combat toggles reach them from this module only.
use super::Game;

impl Game<'_> {
    /// The player's own melee attack (a left click's worth: the aimed mob or
    /// block). False when a spectator or nothing answered.
    pub(crate) fn ldmenu_attack(&mut self) -> bool {
        self.attack()
    }

    /// `Player.attack` on mobs `index`, exactly what a crosshair hit does
    /// after `mob_hit` chose it.
    pub(crate) fn ldmenu_attack_mob(&mut self, index: usize) {
        self.attack_mob(index);
    }

    /// The attack charge, 0.0 to 1.0: 1.0 is a full-damage swing.
    pub(crate) fn ldmenu_attack_charge(&self) -> f32 {
        self.attack_strength_scale()
    }
}
