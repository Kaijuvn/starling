// Game::hud (not a hook point): after the game's own overlays
// (`self.draw_imports`, the last draw before the batch returns), LD Menu's
// module list goes on top — `batch` is the HUD being built.
fn ldmenu_hud_draw(game: &mut Game<'_>, batch: &mut HudBatch) {
    game.ldmenu_hud(batch);
}
