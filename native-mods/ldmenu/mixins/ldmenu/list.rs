// native_hooks::Game::native_mods (a hook point): LD Menu's row in Options > Mods.
fn ldmenu_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::ldmenu as m;
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("LD Menu {}", m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: Vec::new(),
    });
}
