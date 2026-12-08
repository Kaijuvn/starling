// LD Menu's adapter to the game, injected as `crate::game::ldmenu_native`: the
// settings page's rows, a click on one, the per-tick work (aimbot, re-applying
// the chosen effects after death) and the action-bar answers. The effect
// give/clear itself is `ldmenu_apply` (in the potions module, whose
// `add_player_effect`/`remove_player_effects` it shares).
use super::{Game, ldmenu as m};
use horizon_client::brewing;
use horizon_client::text::Text;

impl Game<'_> {
    /// Options > Mods' buttons for LD Menu's page: the effect toggles, the
    /// aimbot, then the three action rows.
    pub(super) fn ldmenu_settings(&self) -> Vec<String> {
        let mut rows: Vec<String> = m::TOGGLES
            .iter()
            .map(|t| {
                let on = m::on(self.native_setting(m::ID, t.setting).as_deref());
                format!("{}: {}", t.label, if on { "BAT" } else { "TAT" })
            })
            .collect();
        let aim = m::on(self.native_setting(m::ID, m::AIMBOT_SETTING).as_deref());
        rows.push(format!("{}: {}", m::AIMBOT_LABEL, if aim { "BAT" } else { "TAT" }));
        rows.push(m::SEED_LABEL.to_owned());
        rows.push(m::CLEAR_LABEL.to_owned());
        rows.push(m::REAPPLY_LABEL.to_owned());
        rows
    }

    /// A click on the page: flip that toggle (giving or clearing its effect),
    /// or run that action.
    pub(super) fn ldmenu_settings_click(&mut self, button: usize) {
        let n = m::TOGGLES.len();
        if button < n {
            let t = &m::TOGGLES[button];
            let next = !m::on(self.native_setting(m::ID, t.setting).as_deref());
            self.native_set_setting(m::ID, t.setting, if next { "on" } else { "off" });
            let done = self.ldmenu_set_effect(t.effect, t.amplifier, next);
            let state = match (next, done) {
                (true, true) => "BAT",
                (true, false) => "BAT (vao world de co tac dung)",
                _ => "TAT",
            };
            self.ldmenu_tell(&format!("{}: {}", t.label, state));
            return;
        }
        match button - n {
            0 => {
                let next = !m::on(self.native_setting(m::ID, m::AIMBOT_SETTING).as_deref());
                self.native_set_setting(m::ID, m::AIMBOT_SETTING, if next { "on" } else { "off" });
                self.ldmenu_tell(&format!("{}: {}", m::AIMBOT_LABEL, if next { "BAT" } else { "TAT" }));
            }
            1 => {
                if self.remote.is_some() {
                    self.ldmenu_tell("Chi xem duoc seed o world cua ban");
                } else {
                    self.ldmenu_tell(&format!("Seed: {}", self.level.seed));
                }
            }
            2 => {
                let _ = self.ldmenu_clear_effects();
                self.ldmenu_tell("Da tat het hieu ung (cac nut van giu trang thai BAT)");
            }
            _ => {
                self.ldmenu_reapply();
                self.ldmenu_tell("Da bat lai cac hieu ung dang chon");
            }
        }
    }

    /// Every tick (the `tick` injection): put back any chosen effect death
    /// took away, then the aimbot. Nothing here runs for a window joined to a
    /// server: its world is not its own.
    pub(super) fn ldmenu_tick(&mut self) {
        if self.remote.is_some() || self.player.is_none() {
            return;
        }
        for t in m::TOGGLES {
            if !m::on(self.native_setting(m::ID, t.setting).as_deref()) {
                continue;
            }
            // Missing (died, milk, a command)? Give it again. The id the
            // instance stores is the id `get` asks for, so this agrees with
            // `add_player_effect`.
            let key = format!("minecraft:{}", t.effect);
            let missing = match brewing::effect(&key) {
                Some(def) => self.potions.effects.get(def.id).is_none(),
                None => false,
            };
            if missing {
                let _ = self.ldmenu_set_effect(t.effect, t.amplifier, true);
            }
        }
        self.ldmenu_aimbot();
    }

    /// The aimbot's tick: face the nearest mob in range. Off unless its
    /// setting is on; a spectator keeps their own view.
    fn ldmenu_aimbot(&mut self) {
        if self.spectator() || !m::on(self.native_setting(m::ID, m::AIMBOT_SETTING).as_deref()) {
            return;
        }
        let Some(eye) = self.eye_position() else {
            return;
        };
        let mut best: Option<(f64, f64, f64, f64)> = None;
        for mob in self.mobs.iter() {
            // The mob the player rides is never the target (the game's own
            // aim, `mob_hit_within`, skips it the same way).
            if mob.removed || Some(mob.id) == self.riding {
                continue;
            }
            let dx = f64::from(mob.position.x) - eye[0];
            let dy = f64::from(mob.position.y) + 1.0 - eye[1];
            let dz = f64::from(mob.position.z) - eye[2];
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 > m::AIMBOT_RANGE * m::AIMBOT_RANGE {
                continue;
            }
            if best.map_or(true, |(b, ..)| d2 < b) {
                best = Some((d2, dx, dy, dz));
            }
        }
        let Some((.., dx, dy, dz)) = best else {
            return;
        };
        // The inverse of `view_vector`: its direction is
        // [-sin(yaw)cos(pitch), -sin(pitch), cos(yaw)cos(pitch)].
        self.yaw = (-dx).atan2(dz).to_degrees() as f32;
        let flat = (dx * dx + dz * dz).sqrt();
        self.pitch = (-dy).atan2(flat).to_degrees().clamp(-90.0, 90.0) as f32;
    }

    /// Every chosen toggle's effect, again (the page's re-apply row).
    fn ldmenu_reapply(&mut self) {
        for t in m::TOGGLES {
            if m::on(self.native_setting(m::ID, t.setting).as_deref()) {
                let _ = self.ldmenu_set_effect(t.effect, t.amplifier, true);
            }
        }
    }

    /// A line in the action bar (the settings page's own window: no guest acts).
    fn ldmenu_tell(&mut self, text: &str) {
        self.titles.set_overlay(Text::literal(text.to_owned()), false);
    }
}
