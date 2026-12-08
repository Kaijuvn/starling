// LD Menu's swing bridge, injected into the hand module as `ldmenu_swing`:
// `swing_arm` is pub(super) here. The arm swing is the visual half of an
// attack; the damage half is the melee bridge's.
use super::Game;

impl Game<'_> {
    /// Swing the main arm, as after a real attack.
    pub(crate) fn ldmenu_swing(&mut self) {
        self.swing_arm();
    }
}
