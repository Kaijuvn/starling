// Experimental: the nearest selected ore only; uses the game's world geometry.
fn ldmenu_xray_render(game: &crate::game::Game<'_>, stage: mod_api::RenderLevelStage, draw: &mut horizon_client::world_geometry::WorldGeometry) {
    if stage == mod_api::RenderLevelStage::AfterLevel {
        game.ldmenu_xray_outline(draw);
    }
}
