// LD Menu — ldm1 (Lý Dũng), over [`super::Game`]: the ticks that play LD
// Menu's settings, the same way `native-mods/wrench` shapes
// [`native-mods/wrench/mixins/wrench/native.rs`].
// `ldmenu::...` comes from `runtime.rs`, injected as `crate::game::ldmenu`.
//
// Every game symbol used here was read in the pinned source: Game's own
// fields (`player`, `mobs`, `inventory`, `selected`, `offhand`, `remote`,
// `world`, `pack`, `yaw`, `pitch`, `level`, `gui`), its own functions
// (`attack_block`, `mob_hit_within`, both in game.rs), `Mob`'s public fields
// (`glowing`, `size_answer`, `kind`, `position`, ...) and the bridges
// (`ldmenu_apply` in potions.rs, `ldmenu_melee` in melee.rs, `ldmenu_swing`
// in hand.rs, `ldmenu_remote` in network/remote/mod.rs). A support module is
// a child of the module its file mirrors, so it sees what that module sees.

use super::ldmenu as m;
use super::*;
use crate::pose::SizeAnswer;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

/// The toggle states: one slot per plain effect, per special module and per
/// ESP block row. Kept in the mod, not in the options file: the Mods page
/// re-asks the labels (`native_settings`) every time it opens and after every
/// click, so the labels' `: ON` / `: OFF` ARE the state the player sees — a
/// click flips the slot and the page's refresh reads it back, so a module
/// that runs always shows ON. Restarting the game resets them.
static ON: [AtomicBool; m::ON_COUNT] = [const { AtomicBool::new(false) }; m::ON_COUNT];
/// The chosen level (0 = off) of each level-effect row.
static LEVELS: [AtomicUsize; m::LEVEL_COUNT] = [const { AtomicUsize::new(0) }; m::LEVEL_COUNT];
/// The module settings' chosen values, an index into each cycler's names.
static CYCLERS: [AtomicUsize; m::CYCLER_COUNT] = [const { AtomicUsize::new(0) }; m::CYCLER_COUNT];
/// The hitbox row's choice, an index into `m::HITBOX_SCALES`.
static HITBOX: AtomicUsize = AtomicUsize::new(0);
/// The ore the chooser row points at, an index into `m::ORES`.
static ORE: AtomicUsize = AtomicUsize::new(0);
/// The tick counter, for the modules' periods.
static TICKS: AtomicU32 = AtomicU32::new(0);
/// The last ore the scan found (position and ore index), for the scan row and
/// auto mine.
static FOUND: Mutex<Option<([i32; 3], usize)>> = Mutex::new(None);
/// The last ESP block find: the row, how many and the nearest position.
static FOUND_BLOCK: Mutex<Option<(usize, u32, [i32; 3])>> = Mutex::new(None);
/// What the ESP pass set last time, so turning a toggle off clears once.
static ESP_LAST: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

fn on(i: usize) -> bool {
    ON[i].load(Ordering::Relaxed)
}

fn set_on(i: usize, value: bool) {
    ON[i].store(value, Ordering::Relaxed);
}

/// Plain effect `i` (0..12) in the ON store.
fn plain_slot(i: usize) -> usize {
    i
}
/// Special module `s` (0..15) in the ON store.
fn special_slot(s: usize) -> usize {
    m::PLAIN_COUNT + s
}
/// ESP block row `b` (0..6) in the ON store.
fn esp_slot(b: usize) -> usize {
    m::PLAIN_COUNT + m::SPECIAL_COUNT + b
}

/// Cycler `c`'s chosen index, wrapped to its names.
fn cycler(c: usize) -> usize {
    CYCLERS[c].load(Ordering::Relaxed) % m::CYCLERS[c].names.len()
}

fn found() -> Option<[i32; 3]> {
    FOUND.lock().ok()?.map(|(pos, _)| pos)
}

fn set_found(value: Option<([i32; 3], usize)>) {
    if let Ok(mut slot) = FOUND.lock() {
        *slot = value;
    }
}

fn found_block_text() -> String {
    let Ok(slot) = FOUND_BLOCK.lock() else {
        return "chua thay".to_string();
    };
    match *slot {
        Some((b, n, [x, y, z])) => {
            let label = m::ESP_BLOCK_LABELS[b].trim_start_matches("[ESP] ");
            format!("{label} x{n} gan nhat: {x} {y} {z}")
        }
        None => "chua thay".to_string(),
    }
}

/// The local player's feet position, when in a world.
fn own_pos(g: &Game<'_>) -> Option<(f64, f64, f64)> {
    let p = g.player.as_ref()?;
    Some((p.position.x, p.position.y, p.position.z))
}

/// The angle delta wrapped to -180..180, for smooth turning.
fn wrap_angle(mut a: f32) -> f32 {
    while a > 180.0 {
        a -= 360.0;
    }
    while a < -180.0 {
        a += 360.0;
    }
    a
}

/// The mob nearest the player within `range` (3-D), skipping the removed and
/// the dead. `target` is the aim settings' choice: 0 = everything, 1 = other
/// players only, 2 = mobs only (a mob kind's id is its entity type's name;
/// another player is `minecraft:player`). Returns the mobs index (for
/// `attack_mob`), its entity id (for the server's `Attack` packet), the
/// distance and the yaw/pitch that looks at it.
fn nearest_mob(g: &Game<'_>, target: u8, range: f64) -> Option<(usize, u32, f64, f32, f32)> {
    let (ex, ey, ez) = own_pos(g)?;
    let mut best: Option<(usize, u32, f64, f32, f32)> = None;
    for (index, mob) in g.mobs.iter().enumerate() {
        if mob.removed || !mob.alive() {
            continue;
        }
        let is_player = mob.kind.id == "minecraft:player";
        if (target == 1 && !is_player) || (target == 2 && is_player) {
            continue;
        }
        let (dx, dy, dz) = (
            mob.position.x - ex,
            mob.position.y + mob.kind.eye_height * 0.85 - (ey + 1.62),
            mob.position.z - ez,
        );
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        if dist > range {
            continue;
        }
        // `view_vector`'s inverse: the rotation that looks at (dx, dy, dz).
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        let pitch = (-dy).atan2((dx * dx + dz * dz).sqrt()).to_degrees() as f32;
        if best.as_ref().is_none_or(|b| dist < b.2) {
            best = Some((index, mob.id, dist, yaw, pitch));
        }
    }
    best
}

/// Turn the view (and the body's facing) towards `yaw`/`pitch` by `speed` of
/// the way each tick (1.0 = a snap). The smooth steps move like a fast hand,
/// not a teleport of the view — server anti-cheats watch for snaps.
fn face(g: &mut Game<'_>, yaw: f32, pitch: f32, speed: f32) {
    let new_yaw = g.yaw + wrap_angle(yaw - g.yaw) * speed;
    let new_pitch = (g.pitch + (pitch - g.pitch) * speed).clamp(-90.0, 90.0);
    g.yaw = new_yaw;
    g.pitch = new_pitch;
    if let Some(p) = g.player.as_mut() {
        p.yaw = new_yaw;
        p.head_yaw = new_yaw;
        p.pitch = new_pitch;
    }
}

/// One strike at the mob `index`/`id`, at full charge only (a weak spam hit
/// does less damage than waiting — and servers rate-limit swings). On a
/// server this sends the real `ServerboundInteract` attack; off it this is
/// `Player.attack` on the mob.
fn strike(g: &mut Game<'_>, index: usize, id: u32, dist: f64) {
    if g.ldmenu_attack_charge() < 1.0 {
        return;
    }
    if g.remote.is_some() {
        let _ = g.remote_attack_entity(id as i32, dist);
    } else {
        g.ldmenu_attack_mob(index);
    }
    g.ldmenu_swing();
}

/// Auto Totem: when the offhand holds no totem, put one there. Off a server
/// this swaps the first totem in the inventory with the offhand. On a server
/// the only legal moves are the hotbar: pick the totem's hotbar slot
/// (slots 0..9), tell the server the held slot changed, then swap hands — the
/// same packets the hotbar keys and the swap-hands key send.
fn auto_totem(g: &mut Game<'_>) {
    let has = g.offhand.as_ref().is_some_and(|s| &*s.item == m::TOTEM_ITEM);
    if has {
        return;
    }
    let Some(slot) = g
        .inventory
        .iter()
        .position(|s| s.as_ref().is_some_and(|s| &*s.item == m::TOTEM_ITEM))
    else {
        return;
    };
    if g.remote.is_some() {
        if slot < 9 {
            g.selected = slot;
            g.ldmenu_send_carried();
            g.ldmenu_swap_hands();
        }
        // A totem deeper in the inventory needs a container click, which the
        // survival window only does with the screen open; left out.
    } else {
        std::mem::swap(&mut g.inventory[slot], &mut g.offhand);
    }
}

/// Auto Jump: hold the jump flag while on the ground and give the jump's
/// velocity (0.42, vanilla's), so with an aimbot's hits every landing hit is
/// a critical (the player is falling when it lands).
fn auto_jump(g: &mut Game<'_>) {
    if let Some(p) = g.player.as_mut() {
        if p.ground.on_ground && !p.spectator {
            p.jumping = true;
            p.velocity.y = m::JUMP_VELOCITY;
        }
    }
}

/// Fly (`Abilities.mayfly`): the double-tap-to-fly switch turns on. The
/// flying itself is still the player's double jump, as in creative. On a
/// server the server owns the abilities: expect rubber-bands.
fn fly(g: &mut Game<'_>) {
    if let Some(p) = g.player.as_mut() {
        p.may_fly = true;
    }
}

/// Auto Sprint: sprint whenever already moving (the horizontal speed says so).
fn auto_sprint(g: &mut Game<'_>) {
    if let Some(p) = g.player.as_mut() {
        let moving = p.velocity.x * p.velocity.x + p.velocity.z * p.velocity.z > 0.001;
        if moving {
            p.sprinting = true;
        }
    }
}

/// No Fall, off a server: fall damage reads the fall distance, so keep it at
/// zero. On a server the server counts the fall itself — this cannot help.
fn no_fall(g: &mut Game<'_>) {
    if g.remote.is_some() {
        return;
    }
    if let Some(p) = g.player.as_mut() {
        p.fall_distance = 0.0;
    }
}

/// ESP: the glowing flag (entity shared flag 6) draws the mob's outline
/// through walls — and an invisible player still has an outline, so this is
/// also the anti-invisibility. On a server the flag is the client's copy and
/// the server may re-sync it away; this re-applies every second. Turning a
/// group off clears exactly that group, once.
fn esp_apply(g: &mut Game<'_>) {
    let players_on = on(special_slot(m::SP_ESP_PLAYER));
    let mobs_on = on(special_slot(m::SP_ESP_MOB));
    let was = [
        ESP_LAST[0].swap(players_on, Ordering::Relaxed),
        ESP_LAST[1].swap(mobs_on, Ordering::Relaxed),
    ];
    if !players_on && !mobs_on && !was[0] && !was[1] {
        return;
    }
    for mob in g.mobs.iter_mut() {
        if mob.removed {
            continue;
        }
        let is_player = mob.kind.id == "minecraft:player";
        if is_player {
            if players_on || was[0] {
                mob.glowing = players_on;
            }
        } else if mobs_on || was[1] {
            mob.glowing = mobs_on;
        }
    }
}

/// Hitbox: `Mob::dims` reads the mob's `size_answer` (the `entity_size` event
/// answer) before vanilla's size, so a standing answer with a bigger size is
/// the game's own way to resize a hitbox — the crosshair hit test
/// (`mob_hit_within` → `bounds` → `dims`) then accepts the bigger box. Only
/// players are resized. Vanilla scale (x1) hands the answer back.
fn hitbox_apply(g: &mut Game<'_>) {
    let scale = m::HITBOX_SCALES[HITBOX.load(Ordering::Relaxed) % m::HITBOX_SCALES.len()];
    for mob in g.mobs.iter_mut() {
        if mob.removed || mob.kind.id != "minecraft:player" {
            continue;
        }
        if scale <= 1.0 {
            mob.size_answer = None;
            continue;
        }
        let pose = mob.pose();
        let vanilla = mob.vanilla_dims();
        let size = [vanilla[0] * scale, vanilla[1] * scale, vanilla[2]];
        mob.size_answer = Some(SizeAnswer {
            pose,
            vanilla,
            size: Some(size),
        });
    }
}

/// The name at a block position, when the registry knows it.
fn block_name(g: &Game<'_>, pos: [i32; 3]) -> Option<String> {
    let state = g.world.block(pos[0], pos[1], pos[2]);
    g.pack.assets.registry.state(state).map(|b| b.name.clone())
}

/// The block's name at `pos` borrowed for one test — no allocation, so the
/// box scans can ask it tens of thousands of times a pass.
fn block_name_is(g: &Game<'_>, pos: [i32; 3], test: impl FnOnce(&str) -> bool) -> bool {
    let state = g.world.block(pos[0], pos[1], pos[2]);
    g.pack
        .assets
        .registry
        .state(state)
        .is_some_and(|b| test(b.name.as_str()))
}

/// X-ray's scan: the nearest block of the chosen ore kind in the box around
/// the player. The world itself is the source (not the seed — the blocks are
/// already here; on a server, anti-xray only limits which blocks the server
/// sent, so this can only see what the client was told). The box's radius is
/// the X-ray setting's choice.
fn scan_ores(g: &Game<'_>) -> Option<([i32; 3], usize)> {
    let ore = ORE.load(Ordering::Relaxed) % m::ORES.len();
    let suffix = m::ORES[ore].0;
    let (cx, cy, cz) = own_pos(g)?;
    let (cx, cy, cz) = (cx.floor() as i32, cy.floor() as i32, cz.floor() as i32);
    let r = m::SCAN_RADII[cycler(m::CY_SCAN_RADIUS) % m::SCAN_RADII.len()];
    let mut best: Option<(i64, [i32; 3])> = None;
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                let pos = [cx + dx, cy + dy, cz + dz];
                if !block_name_is(g, pos, |name| name.ends_with(suffix)) {
                    continue;
                }
                let d2 = (dx as i64) * (dx as i64)
                    + (dy as i64) * (dy as i64)
                    + (dz as i64) * (dz as i64);
                if best.is_none_or(|(n, _)| d2 < n) {
                    best = Some((d2, pos));
                }
            }
        }
    }
    best.map(|(_, pos)| (pos, ore))
}

/// Whether `name` is one of the ESP blocks' kind `b` (the row order of
/// `m::ESP_BLOCK_LABELS`).
fn is_esp_block(b: usize, name: &str) -> bool {
    match b {
        0 => name.ends_with("chest") && !name.ends_with("ender_chest"),
        1 => name.ends_with("ender_chest"),
        2 => name.ends_with("shulker_box"),
        3 => name == "minecraft:barrel",
        4 => name.ends_with("furnace") || name == "minecraft:smoker",
        _ => name.ends_with("spawner"),
    }
}

/// The ESP blocks' scan: ONE pass over the box, testing every enabled row per
/// block (six separate passes stuttered the game on phones). Kept for the
/// "Vi tri block" row; the first enabled row that found something is the one
/// shown, with its count and nearest position. The box's radius is the ESP
/// block setting's choice.
fn scan_esp_blocks(g: &Game<'_>) -> Option<(usize, u32, [i32; 3])> {
    let (cx, cy, cz) = own_pos(g)?;
    let (cx, cy, cz) = (cx.floor() as i32, cy.floor() as i32, cz.floor() as i32);
    let r = m::ESP_RADII[cycler(m::CY_ESP_RADIUS) % m::ESP_RADII.len()];
    let mut count = [0_u32; m::ESP_BLOCK_COUNT];
    let mut best: [Option<(i64, [i32; 3])>; m::ESP_BLOCK_COUNT] = [None; m::ESP_BLOCK_COUNT];
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                let pos = [cx + dx, cy + dy, cz + dz];
                let state = g.world.block(pos[0], pos[1], pos[2]);
                let Some(block) = g.pack.assets.registry.state(state) else {
                    continue;
                };
                let name = block.name.as_str();
                let d2 = (dx as i64) * (dx as i64)
                    + (dy as i64) * (dy as i64)
                    + (dz as i64) * (dz as i64);
                for b in 0..m::ESP_BLOCK_COUNT {
                    if !on(esp_slot(b)) || !is_esp_block(b, name) {
                        continue;
                    }
                    count[b] += 1;
                    if best[b].is_none_or(|(n, _)| d2 < n) {
                        best[b] = Some((d2, pos));
                    }
                }
            }
        }
    }
    for b in 0..m::ESP_BLOCK_COUNT {
        if let Some((_, pos)) = best[b] {
            return Some((b, count[b], pos));
        }
    }
    None
}

/// Auto mine: face the found ore, walk towards it (its velocity, at vanilla
/// walk speed) and dig it once within reach. Stops when the toggle goes off
/// or the scan stops finding the ore.
fn auto_mine(g: &mut Game<'_>) {
    let Some(pos) = found() else {
        return;
    };
    let Some((ex, ey, ez)) = own_pos(g) else {
        return;
    };
    let (dx, dy, dz) = (
        pos[0] as f64 + 0.5 - ex,
        pos[1] as f64 + 0.5 - (ey + 1.62),
        pos[2] as f64 + 0.5 - ez,
    );
    let flat = (dx * dx + dz * dz).sqrt();
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(flat).to_degrees() as f32;
    // Digging wants the exact look, at once, not the aimbot's smooth turn.
    face(g, yaw, pitch, 1.0);
    if dist <= m::MINE_REACH {
        if let Some(p) = g.player.as_mut() {
            p.velocity.x = 0.0;
            p.velocity.z = 0.0;
        }
        let _ = g.attack_block(pos);
    } else if flat > 0.01 {
        if let Some(p) = g.player.as_mut() {
            p.velocity.x = dx / flat * m::MINE_SPEED;
            p.velocity.z = dz / flat * m::MINE_SPEED;
        }
    }
}

/// Auto Crystal, on a server: the client cannot create an end crystal's
/// entity — the server does that from a use-on-block of an end crystal on
/// obsidian/bedrock, and the crystal blows up from an attack. So: an end
/// crystal near the player gets the attack packet; else, an end crystal in
/// hand plus obsidian/bedrock under the crosshair gets the use-on-block
/// packet. Both are the server's normal packets through its normal checks.
fn auto_crystal(g: &mut Game<'_>) {
    if g.remote.is_none() {
        return;
    }
    // Detonate: an end crystal near the player.
    let crystal = nearest_mob(g, 0, m::GAZE_RANGE)
        .filter(|(index, _, _, _, _)| g.mobs[*index].kind.id.ends_with("end_crystal"));
    if let Some((_, id, dist, _, _)) = crystal {
        if g.ldmenu_attack_charge() >= 1.0 {
            let _ = g.remote_attack_entity(id as i32, dist);
            g.ldmenu_swing();
        }
        return;
    }
    // Place: end crystal in the main hand, obsidian/bedrock under the gaze.
    let holding = g
        .inventory
        .get(g.selected)
        .and_then(|s| s.as_ref())
        .is_some_and(|s| &*s.item == m::CRYSTAL_ITEM);
    if !holding {
        return;
    }
    let Some((ex, ey, ez)) = own_pos(g) else {
        return;
    };
    let (yaw_r, pitch_r) = ((g.yaw as f64).to_radians(), (g.pitch as f64).to_radians());
    let (vx, vy, vz) = (
        -yaw_r.sin() * pitch_r.cos(),
        -pitch_r.sin(),
        yaw_r.cos() * pitch_r.cos(),
    );
    let step = 0.3_f64;
    let mut walked = 0.0_f64;
    while walked < m::GAZE_RANGE {
        walked += step;
        let pos = [
            (ex + vx * walked).floor() as i32,
            (ey + 1.62 + vy * walked).floor() as i32,
            (ez + vz * walked).floor() as i32,
        ];
        let Some(name) = block_name(g, pos) else {
            continue;
        };
        if name == "minecraft:air" || name.ends_with("_air") {
            continue;
        }
        if name.ends_with("obsidian") || name.ends_with("bedrock") {
            let _ = g.ldmenu_use_on_block();
            g.ldmenu_swing();
        }
        return;
    }
}

impl Game<'_> {
    /// The mods page's rows: the level effects as `label: Tat/I/../V`, the
    /// toggles as `label: ON/OFF` (the page renders those as switches), the
    /// settings and the hitbox and ore choosers as `label: value`, the scan
    /// results and the seed as read-only values, then the two actions.
    pub fn ldmenu_settings(&mut self) -> Vec<String> {
        let mut rows = Vec::with_capacity(m::BUTTON_COUNT);
        for (i, t) in m::LEVEL_EFFECTS.iter().enumerate() {
            let level = LEVELS[i].load(Ordering::Relaxed) % m::LEVEL_NAMES.len();
            rows.push(format!("{}: {}", t.label, m::LEVEL_NAMES[level]));
        }
        for (i, t) in m::PLAIN_EFFECTS.iter().enumerate() {
            rows.push(format!(
                "{}: {}",
                t.label,
                if on(plain_slot(i)) { "ON" } else { "OFF" }
            ));
        }
        for (s, label) in m::SPECIALS.iter().enumerate() {
            rows.push(format!(
                "{}: {}",
                label,
                if on(special_slot(s)) { "ON" } else { "OFF" }
            ));
        }
        for (c, cy) in m::CYCLERS.iter().enumerate() {
            rows.push(format!("   {}: {}", cy.label, cy.names[cycler(c)]));
        }
        let hit = HITBOX.load(Ordering::Relaxed) % m::HITBOX_SCALES.len();
        rows.push(format!("[PvP] Hitbox nguoi choi: {}", m::HITBOX_NAMES[hit]));
        for b in 0..m::ESP_BLOCK_COUNT {
            rows.push(format!(
                "{}: {}",
                m::ESP_BLOCK_LABELS[b],
                if on(esp_slot(b)) { "ON" } else { "OFF" }
            ));
        }
        let ore = ORE.load(Ordering::Relaxed) % m::ORES.len();
        rows.push(format!("Chon quang: {}", m::ORES[ore].1));
        let found_text = match found() {
            Some([x, y, z]) => format!("{x} {y} {z}"),
            None => "chua thay — bam de quet".to_string(),
        };
        rows.push(format!("Vi tri quang: {found_text}"));
        rows.push(format!("Vi tri block: {}", found_block_text()));
        rows.push(format!("Seed cua world: {}", self.level.seed));
        rows.push(">> Tat het cac nut".to_string());
        rows.push(">> Bat lai hieu ung da chon".to_string());
        rows
    }

    /// A click on row `button` of LD Menu's page.
    pub fn ldmenu_settings_click(&mut self, button: usize) {
        if button < m::LEVEL_COUNT {
            let level = (LEVELS[button].load(Ordering::Relaxed) + 1) % m::LEVEL_NAMES.len();
            LEVELS[button].store(level, Ordering::Relaxed);
            let t = &m::LEVEL_EFFECTS[button];
            let _ = self.ldmenu_set_effect(t.effect, level as i32 - 1, level > 0);
            return;
        }
        if button < m::SPECIAL_BASE {
            let i = plain_slot(button - m::LEVEL_COUNT);
            let now = !on(i);
            set_on(i, now);
            let t = &m::PLAIN_EFFECTS[button - m::LEVEL_COUNT];
            let _ = self.ldmenu_set_effect(t.effect, 0, now);
            return;
        }
        if button < m::SETTINGS_BASE {
            let s = button - m::SPECIAL_BASE;
            set_on(special_slot(s), !on(special_slot(s)));
            if s == m::SP_MINE && !on(special_slot(s)) {
                if let Some(p) = self.player.as_mut() {
                    p.velocity.x = 0.0;
                    p.velocity.z = 0.0;
                }
            }
            return;
        }
        if button < m::HITBOX_ROW {
            let c = button - m::SETTINGS_BASE;
            CYCLERS[c].fetch_add(1, Ordering::Relaxed);
            return;
        }
        if button == m::HITBOX_ROW {
            HITBOX.fetch_add(1, Ordering::Relaxed);
            hitbox_apply(self);
            return;
        }
        if button < m::ORE_ROW {
            let b = button - m::ESP_BLOCK_BASE;
            set_on(esp_slot(b), !on(esp_slot(b)));
            return;
        }
        match button {
            m::ORE_ROW => {
                ORE.fetch_add(1, Ordering::Relaxed);
                set_found(None);
            }
            m::SCAN_ROW => set_found(scan_ores(self)),
            m::BLOCK_ROW => {
                let found = scan_esp_blocks(self);
                if let Ok(mut slot) = FOUND_BLOCK.lock() {
                    *slot = found;
                }
            }
            m::SEED_ROW => {}
            m::CLEAR_ROW => {
                for i in 0..m::ON_COUNT {
                    set_on(i, false);
                }
                for i in 0..m::LEVEL_COUNT {
                    LEVELS[i].store(0, Ordering::Relaxed);
                }
                HITBOX.store(0, Ordering::Relaxed);
                let _ = self.ldmenu_clear_effects();
                hitbox_apply(self);
                set_found(None);
                if let Ok(mut slot) = FOUND_BLOCK.lock() {
                    *slot = None;
                }
                if let Some(p) = self.player.as_mut() {
                    p.velocity.x = 0.0;
                    p.velocity.z = 0.0;
                }
            }
            m::REAPPLY_ROW => {
                for (i, t) in m::LEVEL_EFFECTS.iter().enumerate() {
                    let level = LEVELS[i].load(Ordering::Relaxed) % m::LEVEL_NAMES.len();
                    if level > 0 {
                        let _ = self.ldmenu_set_effect(t.effect, level as i32 - 1, true);
                    }
                }
                for (i, t) in m::PLAIN_EFFECTS.iter().enumerate() {
                    if on(plain_slot(i)) {
                        let _ = self.ldmenu_set_effect(t.effect, 0, true);
                    }
                }
            }
            _ => {}
        }
    }

    /// Experimental: outline the nearest selected ore already found by the scan.
    pub(crate) fn ldmenu_xray_outline(&self, draw: &mut horizon_client::world_geometry::WorldGeometry) {
        if !on(special_slot(m::SP_XRAY)) { return; }
        let Some([x, y, z]) = found() else { return; };
        let (x, y, z) = (x as f64, y as f64, z as f64);
        let p = [
            [x,y,z], [x+1.0,y,z], [x+1.0,y,z+1.0], [x,y,z+1.0],
            [x,y+1.0,z], [x+1.0,y+1.0,z], [x+1.0,y+1.0,z+1.0], [x,y+1.0,z+1.0],
        ];
        let edges = [(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)];
        let lines: Vec<_> = edges.into_iter().map(|(a,b)|
            mod_api::WorldLine::new(p[a], p[b], 0xff55ffff, 2.0, mod_api::WorldDepth::ThroughWalls)
        ).collect();
        let _ = draw.lines(&lines);
    }

    /// The mods menu's one tick: effects, then the modules.
    pub fn ldmenu_tick(&mut self) {
        if self.player.is_none() {
            return;
        }
        let ticks = TICKS.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        // Effects: re-apply the chosen ones once a second (death and milk
        // take them); a click gives or clears right away. On a server these
        // are the local body's effects: the visual ones (night vision) show,
        // the physical ones (speed) may rubber-band — the server owns them.
        if ticks % 20 == 0 {
            for (i, t) in m::LEVEL_EFFECTS.iter().enumerate() {
                let level = LEVELS[i].load(Ordering::Relaxed) % m::LEVEL_NAMES.len();
                if level > 0 {
                    let _ = self.ldmenu_set_effect(t.effect, level as i32 - 1, true);
                }
            }
            for (i, t) in m::PLAIN_EFFECTS.iter().enumerate() {
                if on(plain_slot(i)) {
                    let _ = self.ldmenu_set_effect(t.effect, 0, true);
                }
            }
            esp_apply(self);
            hitbox_apply(self);
        }
        if on(special_slot(m::SP_TOTEM)) {
            auto_totem(self);
        }
        // Aiming first, so Kill Aura's strike hits what the aim found. Its
        // target (all / players / mobs), range and turn speed are the
        // Aimbot settings rows.
        if on(special_slot(m::SP_AIMBOT)) {
            let target = cycler(m::CY_AIM_TARGET) as u8;
            let range = m::AIM_RANGES[cycler(m::CY_AIM_RANGE) % m::AIM_RANGES.len()];
            let speed = m::AIM_SPEEDS[cycler(m::CY_AIM_SPEED) % m::AIM_SPEEDS.len()];
            if let Some((_, _, _, yaw, pitch)) = nearest_mob(self, target, range) {
                face(self, yaw, pitch, speed);
            }
        }
        if on(special_slot(m::SP_KILLAURA)) && ticks % 9 == 0 {
            let target = cycler(m::CY_KA_TARGET) as u8;
            let range = m::KA_RANGES[cycler(m::CY_KA_RANGE) % m::KA_RANGES.len()];
            if let Some((index, id, dist, _, _)) = nearest_mob(self, target, range) {
                strike(self, index, id, dist);
            }
        }
        if on(special_slot(m::SP_TRIGGERBOT)) && ticks % 10 == 0 {
            if let Some((index, dist, _)) = self.mob_hit_within(m::GAZE_RANGE) {
                let id = self.mobs[index].id;
                strike(self, index, id, dist);
            }
        }
        if on(special_slot(m::SP_AUTOCLICK)) {
            let every = m::CLICK_TICKS[cycler(m::CY_CLICK_SPEED) % m::CLICK_TICKS.len()];
            if ticks % every == 0 {
                if let Some((index, id, dist, _, _)) = nearest_mob(self, 0, m::KA_RANGES[1]) {
                    strike(self, index, id, dist);
                }
            }
        }
        if on(special_slot(m::SP_JUMP)) {
            auto_jump(self);
        }
        if on(special_slot(m::SP_FLY)) {
            fly(self);
        }
        if on(special_slot(m::SP_SPRINT)) {
            auto_sprint(self);
        }
        if on(special_slot(m::SP_NOFALL)) {
            no_fall(self);
        }
        // X-ray's scan and the ESP blocks' scan, once every two seconds; the
        // page rows and auto mine read the results.
        let xray = on(special_slot(m::SP_XRAY));
        let mine = on(special_slot(m::SP_MINE));
        if (xray || mine) && ticks % 40 == 1 {
            set_found(scan_ores(self));
        }
        let any_esp_block = (0..m::ESP_BLOCK_COUNT).any(|b| on(esp_slot(b)));
        if any_esp_block && ticks % 40 == 21 {
            let found = scan_esp_blocks(self);
            if let Ok(mut slot) = FOUND_BLOCK.lock() {
                *slot = found;
            }
        }
        if mine {
            auto_mine(self);
        }
        if on(special_slot(m::SP_CRYSTAL)) && ticks % 5 == 0 {
            auto_crystal(self);
        }
    }

    /// The HUD's module list (Meteor's "active modules", top right): every
    /// row that is on right now, right-aligned, white on the world's corner
    /// under a violet header. Drawn from the `hud` function's injection after
    /// the game's own overlays, when the HUD toggle is on.
    pub fn ldmenu_hud(&mut self, batch: &mut HudBatch) {
        if self.player.is_none() || !on(special_slot(m::SP_HUD)) {
            return;
        }
        let mut lines: Vec<String> = Vec::new();
        for (i, t) in m::LEVEL_EFFECTS.iter().enumerate() {
            let level = LEVELS[i].load(Ordering::Relaxed) % m::LEVEL_NAMES.len();
            if level > 0 {
                lines.push(format!("{} {}", t.label, m::LEVEL_NAMES[level]));
            }
        }
        for (i, t) in m::PLAIN_EFFECTS.iter().enumerate() {
            if on(plain_slot(i)) {
                lines.push(t.label.to_string());
            }
        }
        for (s, label) in m::SPECIALS.iter().enumerate() {
            if s == m::SP_HUD {
                continue;
            }
            if on(special_slot(s)) {
                lines.push(label.to_string());
            }
        }
        let hit = HITBOX.load(Ordering::Relaxed) % m::HITBOX_SCALES.len();
        if hit > 0 {
            lines.push(format!("Hitbox {}", m::HITBOX_NAMES[hit]));
        }
        for b in 0..m::ESP_BLOCK_COUNT {
            if on(esp_slot(b)) {
                lines.push(m::ESP_BLOCK_LABELS[b].trim_start_matches("[ESP] ").to_string());
            }
        }
        if lines.is_empty() {
            return;
        }
        let atlas = &self.gui.atlas;
        let w = batch.width;
        // The header in LD violet, the modules under it in white, with the
        // text's own shadow so it reads over bright terrain.
        let header = format!("LD Menu {}", m::VERSION);
        let tw = HudBatch::text_width(atlas, &header);
        batch.text(atlas, &header, w - tw - 4.0, 4.0, 0xFFCC66FF, true);
        let mut y = 14.0_f32;
        for line in &lines {
            let tw = HudBatch::text_width(atlas, line);
            batch.text(atlas, line, w - tw - 4.0, y, 0xFFFFFFFF, true);
            y += 10.0;
        }
    }
}
