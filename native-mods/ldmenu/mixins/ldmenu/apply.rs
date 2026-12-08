// LD Menu's effect adapter, injected into the potions module as
// `ldmenu_apply`: `add_player_effect`/`remove_player_effects` are pub(super)
// here, so this is where the world's own player gets and loses the effects.
// `/effect give ... infinite` is the same two calls (commands/effects.rs).
use super::Game;
use horizon_client::brewing;
use horizon_client::effects::EffectInstance;

impl Game<'_> {
    /// Give (infinite, no particles) or clear the mob effect `id`
    /// (`minecraft:` added when missing) on this world's own player. False
    /// when the effect's name is unknown.
    pub(crate) fn ldmenu_set_effect(&mut self, id: &str, amplifier: i32, on: bool) -> bool {
        let full;
        let key = if id.contains(':') {
            id
        } else {
            full = format!("minecraft:{id}");
            full.as_str()
        };
        let Some(def) = brewing::effect(key) else {
            return false;
        };
        if on {
            // `new MobEffectInstance(effect, -1, amplifier, false, false)`: infinite,
            // not ambient, no particles (a panel's worth of particles would fog
            // the screen).
            let instance = EffectInstance::new(def.id, -1, amplifier).with_flags(false, false);
            self.add_player_effect(instance)
        } else {
            self.remove_player_effects(Some(def.index))
        }
    }

    /// Every effect off the world's own player (`/effect clear`).
    pub(crate) fn ldmenu_clear_effects(&mut self) -> bool {
        self.remove_player_effects(None)
    }
}
