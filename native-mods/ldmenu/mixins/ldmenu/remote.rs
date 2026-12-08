// LD Menu's server bridge, injected into the remote module as
// `ldmenu_remote`: `remote_swap_hands` and `remote_send_carried` are this
// module's own, and `remote_use_item_on` is pub(super) in the
// interaction_prediction module — all visible from here, none from the mod's
// game.rs module. These are the packets the hotbar keys, the swap-hands key
// and a right click on a block send; the server checks them as usual.
use super::*;

impl Game<'_> {
    /// Tell the server which hotbar slot is held (`remote_send_carried`).
    pub(crate) fn ldmenu_send_carried(&mut self) {
        self.remote_send_carried();
    }

    /// Swap the main hand with the offhand (the swap-hands key's packet).
    pub(crate) fn ldmenu_swap_hands(&mut self) {
        self.remote_swap_hands();
    }

    /// Use the held item on the block under the crosshair (a right click's
    /// `ServerboundUseItemOn`), predicting as the real click does. False when
    /// nothing was used.
    pub(crate) fn ldmenu_use_on_block(&mut self) -> bool {
        self.remote_use_item_on(Hand::Main)
    }
}
