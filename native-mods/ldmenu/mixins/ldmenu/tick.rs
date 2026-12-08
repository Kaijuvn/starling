// Game::tick (not a hook point): LD Menu's per-tick work — re-apply the
// chosen effects death took away, and the aimbot.
fn ldmenu_tick(game: &mut crate::game::Game<'_>) {
    game.ldmenu_tick();
}
