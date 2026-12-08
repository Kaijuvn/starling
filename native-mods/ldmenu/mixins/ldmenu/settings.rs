// native_hooks::Game::native_settings (a hook point): LD Menu's settings page.
fn ldmenu_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == crate::game::ldmenu::ID {
        buttons.extend(game.ldmenu_settings());
    }
}
