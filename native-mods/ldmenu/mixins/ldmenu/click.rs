// native_hooks::Game::native_settings_click (a hook point): a click on LD
// Menu's page flips that toggle or runs that action.
fn ldmenu_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == crate::game::ldmenu::ID {
        game.ldmenu_settings_click(button);
    }
}
