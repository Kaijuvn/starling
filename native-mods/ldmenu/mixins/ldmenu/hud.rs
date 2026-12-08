// Game::hud (not a hook point): a RETURN mixin — the batch the game hands to
// the renderer gets LD Menu's module list drawn on top, after the game's own
// overlays. `batch` is the value `hud` is about to return ($value).
fn ldmenu_hud(game: &mut crate::game::Game<'_>, mut batch: HudBatch) -> HudBatch {
    game.ldmenu_hud(&mut batch);
    batch
}
