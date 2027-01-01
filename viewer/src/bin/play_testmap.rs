//! The test map (`cargo run --bin bf_play -- --test`): the flat test floor, straight in with no
//! boot screen or menu, for trying things out. Reachable by that command (or `--edit`), and from
//! the front end's EDITOR (#193), which opens it in the map editor's edit mode.
//!
//!  - Every hand weapon (a `Game::weapons` definition with a clip, whose model loads; one per
//!    model), from the first mission's and the multiplayer levels' data, floats on a rack in
//!    front of the start, turning slowly. Each is a lying gun with a full clip (#17's,
//!    play_weapon_pickups.rs): in reach the prompt offers it ("Hold [X] to swap ...", or the
//!    refusal for a class the character's slots don't take), X held swaps it in as the game's
//!    pickup does (the gun in hand dropped at the feet), and the rack puts a new one in its place
//!    at once. The walk-over leaves the rack's clips alone (`KeepClip`).
//!  - One of every pickup type with a model (`Game::items`, one per model) is dropped in a
//!    grid behind the rack, upright but tipped a little, settling as it would, a
//!    level's inventory-object as far as play_pickups.rs is concerned: medkits and fruit are
//!    taken and used as on a map; the rest are loose objects. A taken one is gone for good, as on
//!    a map; Home puts back every one taken, the object tool's too, where it was
//!    (play_testpickups.rs).
//!  - The squad carries a full stack (stack-limit) of every grenade type the levels define
//!    (play_grenade.rs: Frag, Gas, Sonic, Energy, Light, Sentry, Roller, the game's store
//!    order); T steps through them.
//!  - Instant kill: the player's shots and grenades kill any squad member they hurt, in one
//!    hit. On at the start; K turns it on and off.
//!  - X kills the controlled character outright (for the death camera and the hand-over to
//!    the next squad member).
//!  - The controls panel (H) lives here; the main game doesn't show it. It starts hidden, with
//!    an "H: help" hint.
//!  - The developer tools (play_testtools.rs): a free camera with a teleport, an NPC spawner
//!    and an object spawner; (play_testworld.rs) a sky and a music picker and a level switch;
//!    (play_testscenery.rs) any level's buildings and static scenery to place; and
//!    (play_testsquad.rs) the squad menu. On a level the switch went to (or `--test` with BF_MAP)
//!    everything here but the rack and the grid holds: the tools, instant kill, X, the grenade
//!    stacks, the help panel.
//!  - The squad starts with the player's character alone (Tex, or BF_CHARACTER's), the squad
//!    menu (T) filling the other slots with any type (#302, play_testsquad.rs `start`), and m04_a's
//!    music plays (play_testworld.rs `TEST_MUSIC`): the product owner's choices.
//!  - The map editor (play_editor.rs, #191): F5 switches between editing (the squad out of the
//!    world, a free camera, the tools at the mouse pointer) and playing. `--edit` in place of
//!    `--test` starts the session editing.

use super::*;

/// The command-line flag that opens the test map; the map editor's flag opens it too, in edit
/// mode (play_editor.rs `FLAG`).
const FLAG: &str = "--test";
/// The weapon rack: how many to a row, the spacing (m), where its first row is (z, ahead of
/// the start), how high they float and how fast they turn (rad/s).
const RACK_ROW: usize = 8;
const RACK_STEP: f32 = 1.6;
const RACK_Z: f32 = -6.0;
const RACK_UP: f32 = 0.9;
const RACK_SPIN: f32 = 0.8;
/// The pickups' grid, behind the rack: how many to a row, the spacing (m) and its first row (z).
const ITEMS_ROW: usize = 8;
const ITEMS_STEP: f32 = 1.4;
const ITEMS_Z: f32 = -12.0;
/// The levels whose weapons the test map loads (see `load_weapon_data`).
/// The multiplayer archives hold 24 hand weapons with models, against the first mission's 10.
/// The campaign adds three: A10 Bioreactive, Confed LZR-50 and Jax-iP, all in m02_a (found by
/// loading every level with BF_TESTMAP_LOG). Every level together loads in about 6 s and
/// adds nothing more; these take about 0.2 s. m09_a adds the Light grenade (h_fd1a966d is only
/// in m09_a/b/c/x; m09_a is the smallest): with the multiplayer levels (Sentry, Roller, Gas,
/// Energy, Sonic, Frag) every squad grenade type is defined. sdm_e34 adds the missile rack
/// (h_fbdcd828) for the object tool's breakable scenery (play_testtools.rs; the barrel and the
/// crate are in the others too): about 0.2 s more, the rack and the pickups unchanged. m01_a adds the original transport craft
/// (xv_transport, h_f8f66fa8) for the object tool's vehicles group (#824; its type and model are in m01_a's archive).
/// The last two supply the Shrike dropship and Ship X (#974, scenery_groups.tsv).
const TEST_LEVELS: [&str; 14] = ["mp_common", "mp1", "mp2", "mp3", "mp4", "mp6", "mp7", "mp8", "m02_a", "m09_a", "sdm_e34", "m01_a", "m14_b", "m14_c"];
/// How high (m) the pickups are dropped from, and how far (rad) each is tipped either way.
const DROP_HEIGHT: f32 = 0.3;
const DROP_TIP: f32 = 0.2;
/// The grid pickups' entity name (the demo's), kept by the pickup reset's put-back.
const GRID_NAME: &str = "test pickup";
/// How long a test-map message shows (s).
const MESSAGE_TIME: f32 = 2.0;

/// The test map is being played (inserted only when it was asked for: `--test`, `--edit`, or the
/// front end's EDITOR for its session, play_editor.rs `open_from_menu`): instant kill on or off.
#[derive(Resource, Clone, Copy)]
pub struct TestMap {
    pub instant_kill: bool,
}

impl TestMap {
    /// A test session's start: instant kill on (test hook: BF_TEST_INSTANT_KILL=0 starts with it
    /// off, as K turns it).
    pub fn for_session() -> TestMap {
        TestMap { instant_kill: std::env::var("BF_TEST_INSTANT_KILL").map_or(true, |v| v != "0") }
    }
}

/// Whether the test map was asked for on the command line (`--test`, or the map editor's
/// `--edit`), or a map file to load at the start (BF_TEST_MAP_FILE, #188: play_editor_maps.rs).
pub fn requested() -> bool {
    std::env::args().any(|a| a == FLAG) || super::editor::requested() || super::editor_maps::requested()
}

/// Whether the map being played is the test map itself: its flat floor in a test session
/// (`--test`, `--edit`, a level switch back to it), not a level the session has loaded (`--test
/// BF_MAP=<level>`, the L menu), whose squad and HUD stay the main game's. There the squad starts
/// with the player's character alone and the HUD shows only the slots held (#302,
/// play_testsquad.rs, play_hud.rs), and dying alone respawns (`testsquad::respawn`).
pub fn on_test_floor(test: Option<&TestMap>, current: &CurrentMap) -> bool {
    test.is_some() && current.0 == "flat"
}

/// Every level's weapon definitions and models, on top of the first mission's (only the
/// definitions with a clip are hand weapons). The test map's levels: BF_TESTMAP_LEVELS
/// (comma-separated) overrides the list. Their data only, not their texture libraries
/// (`Game::load_level_data`): the map played keeps its own (#284).
pub fn load_weapon_data(game: &mut bf_viewer::bf::character::Game) {
    let t = std::time::Instant::now();
    let surfaces = game.surfaces.clone();
    let list = std::env::var("BF_TESTMAP_LEVELS").unwrap_or_else(|_| TEST_LEVELS.join(","));
    for level in list.split(',').filter(|l| !l.is_empty()) {
        if let Err(e) = game.load_level_data(&data_dir(), level) {
            eprintln!("test map: no data from {level}: {e}");
        }
    }
    // (the first mission's surfaces and their footsteps, as on any map)
    game.surfaces = surfaces;
    // mp_common's deathmatch types speak from its sound banks' language wave banks (their death
    // cries: #129, through the chatter gate, play_chatter.rs `Ask::Death`)
    if list.split(',').any(|l| l == "mp_common") {
        match game.load_bank_streams(&data_dir(), "mp_common", "en") {
            Ok(n) => println!("test map: {n} streamed sounds of mp_common's banks"),
            Err(e) => eprintln!("test map: no streamed sounds for mp_common: {e}"),
        }
    }
    let hand = game.weapons.values().filter(|d| d.ammo > 0).count();
    println!("test map: weapon data from {list} in {:.1} s: {hand} hand weapons", t.elapsed().as_secs_f32());
    load_types(game);
}

/// The archives that define the character types the test map's levels don't (#180), in name
/// order: for each of the 73 types BF_DUMP_TYPES on `--test` lacks, the first archive by name
/// that defines it, as `BF_DUMP_TYPES=all` loads them (so each type comes from the archive the
/// full dump names). With them the test map has all 128 of the data's types.
const TYPE_ARCHIVES: [&str; 31] = [
    "e05", "e06", "e10", "e13", "e16", "e23", "e34", "e40", "m01_a", "m01_b", "m02_b", "m02_c", "m03_a", "m03_b", "m03_c",
    "m04_a", "m05_a", "m05_c", "m05_d", "m05_y", "m07_a", "m07_b", "m07_c", "m08_a", "m08_b", "m09_b", "m09_c",
    "m14_a", "m14_b", "m14_d", "tutorial",
];
/// The archives that define the terrorists (the types whose chatter-library is
/// terrorist_chatter: Red Hand, Terrorist, Subversive), the first of each by name: e05, e13,
/// e16, m03_c, m08_a and the tutorial (m08_b's are m08_a's).
const TERRORIST_ARCHIVES: [&str; 6] = ["e05", "e13", "e16", "m03_c", "m08_a", "tutorial"];

/// The character types the test map adds to its levels' (#180), by BF_TEST_TYPES: `all` (the
/// default) every type of the data, from TYPE_ARCHIVES; `terrorists` only the terrorists; a
/// comma-separated list of archives every type they define; `none` nothing more. The types
/// come with their models, clips, chatter, weapons and sounds, not their levels
/// (`Game::load_type_assets`). `all` is the default as it costs little: measured on --test,
/// about 0.9 s more data loading (2.9 s against 1.9 s; the window's start takes 8-10 s either
/// way) and about 145 MB (`terrorists`: 0.3 s, 30 MB). The archives' turret types come with them
/// (`Game::load_assets`, #538: the object tool's turrets group): each archive of the list that
/// defines one the data hasn't, which is e05, m03_b, m09_b and m14_a for the four of the data
/// under `all`; `none` has no turrets either.
pub fn load_types(game: &mut bf_viewer::bf::character::Game) {
    let t = std::time::Instant::now();
    let which = std::env::var("BF_TEST_TYPES").unwrap_or_else(|_| "all".into());
    let before = (game.character_types.len(), game.turret_types.len());
    let terrorist = |t: &bf_viewer::bf::character_type::CharacterType| t.chatter.trim_end_matches("_chatter") == "terrorist";
    let results = match which.as_str() {
        "none" | "0" => {
            add_classes(game);
            return;
        }
        "all" => game.load_assets(&data_dir(), &TYPE_ARCHIVES, "en", true, |_| true),
        "terrorists" => game.load_assets(&data_dir(), &TERRORIST_ARCHIVES, "en", true, terrorist),
        list => {
            let archives: Vec<&str> = list.split(',').map(str::trim).filter(|a| !a.is_empty()).collect();
            game.load_assets(&data_dir(), &archives, "en", true, |_| true)
        }
    };
    for (archive, r) in results {
        match r {
            Err(e) => eprintln!("test map: no character types from {archive}: {e}"),
            Ok(n) if std::env::var("BF_TESTMAP_LOG").is_ok() => println!("test map: {n} character types from {archive}"),
            Ok(_) => {}
        }
    }
    println!("test map: character types ({which}) in {:.1} s: {} more, {} in all; {} turret types more, {} in all",
             t.elapsed().as_secs_f32(), game.character_types.len() - before.0, game.character_types.len(),
             game.turret_types.len() - before.1, game.turret_types.len());
    add_classes(game);
}

/// Adds Reloaded's own types whose base types are loaded (#394, #832, `Game::add_classes`, own_types.rs
/// `own_types`: its deathmatch characters in "reloaded/dm", the classes made by the squad
/// deathmatch types' rule but the V-Squad's Confed Marine, the Feral Meancast, the Lesser Priest and
/// the Seer Slave, then each of its squads' member types in "reloaded/<library>", then the old keys'
/// copies, `OLD_KEYS`, #843), after the test map's types: the NPC and squad menus, `BF_TEST_NPC`, the
/// predefined squads (play_testsquad.rs) and the dump take them as types of their own. The line
/// counts the types made of all of Reloaded's own. One whose base isn't loaded (`BF_TEST_TYPES` left
/// it out) is skipped, saying why under BF_TESTMAP_LOG. Then the loaded types of the data's Feral
/// Meancast, which have no portrait of their own, and Reloaded's tuned copies take Reloaded's own
/// derived portrait (`Game::feral_meancast_portraits`).
fn add_classes(game: &mut bf_viewer::bf::character::Game) {
    let results = game.add_classes();
    // (the data's Feral Meancast types have no portrait of their own: Reloaded's own derives one)
    game.feral_meancast_portraits();
    let made = results.iter().filter(|r| r.1.is_ok()).count();
    println!("test map: {made} of {} of Reloaded's own types (#394, #832)", results.len());
    if std::env::var("BF_TESTMAP_LOG").is_ok() {
        for (key, r) in results {
            match r {
                Ok(k) => println!("test map: own type {key} h_{k:08x}"),
                Err(why) => println!("test map: own type {key} skipped: {why}"),
            }
        }
    }
}

/// A weapon on the rack (its slot is `Rack`'s).
#[derive(Component)]
struct RackWeapon;

/// The rack's slots: each weapon's definition (a `Game::weapons` key), where it floats, and the
/// gun there now (a lying gun: a swap takes it, `restock` puts the next).
#[derive(Resource, Default)]
struct Rack(Vec<(u32, Vec3, Entity)>);

pub fn plugin(app: &mut App) {
    super::testtools::plugin(app);
    super::testworld::plugin(app);
    super::testscenery::plugin(app);
    super::testsquad::plugin(app);
    super::testpickups::plugin(app);
    super::testgallery::plugin(app);
    super::editor::plugin(app);
    super::editor_screen::plugin(app);
    super::invincible::plugin(app);
    super::editor_select::plugin(app);
    super::editor_ground::plugin(app);
    // (its schedule goes after the ground's)
    super::editor_maps::plugin(app);
    // (its schedule goes after the map files')
    super::editor_lights::plugin(app);
    // (#691: its schedule goes after the lights')
    super::editor_effects::plugin(app);
    // (#699: its schedule goes before the map files')
    super::editor_fog::plugin(app);
    // (#704: its schedule goes after the staying effects')
    super::editor_lighting::plugin(app);
    // (#705: in the map lighting's schedule, after it)
    super::editor_indoor::plugin(app);
    super::gun_choice::plugin(app);
    super::thumbs::plugin(app);
    super::npc_ghost::plugin(app);
    // (#192: last, so its two schedules go in after the others' and leave their order as it was)
    super::editor_freeze::plugin(app);
    app.init_resource::<Rack>()
        .add_systems(OnEnter(AppState::Playing), spawn_test_map.after(setup).run_if(resource_exists::<TestMap>))
        .add_systems(Update, (toggle_instant_kill, suicide, restock, spin_rack).chain().after(update_player)
            .run_if(in_state(AppState::Playing).and(resource_exists::<TestMap>)));
}

/// Every hand weapon the test map has, by label: each `Game::weapons` definition with a clip
/// (the rest are pickups, props and level objects) whose model loads and is at least 0.1 m,
/// one per model, with its model. The rack's list, and the object tool's (play_testtools.rs).
/// `log`: print each, and each hand weapon left out with why (BF_TESTMAP_LOG).
pub(super) fn hand_weapons(game: &bf_viewer::bf::character::Game, log: bool) -> Vec<(u32, WeaponDef, WeaponModel)> {
    let mut weapons: Vec<(u32, WeaponDef)> = game.weapons.iter().map(|(&k, d)| (k, d.clone())).collect();
    weapons.sort_by(|a, b| a.1.label.cmp(&b.1.label).then(a.0.cmp(&b.0)));
    let mut out = vec![];
    let mut models = std::collections::HashSet::new();
    for (key, def) in weapons {
        let skip = |why: &str| if log && def.ammo > 0 {
            println!("skipped h_{key:08x} {:24} arch h_{:08x}: {why}", def.label, def.archetype);
        };
        if def.ammo <= 0 || !models.insert(def.archetype) {
            skip("its model is already on the rack");
            continue;
        }
        let Ok(model) = WeaponModel::load(game, def.archetype) else {
            skip("no model");
            continue;
        };
        let size = model.parts.iter().flat_map(|p| p.geosets.iter().flat_map(|g| g.positions.iter().map(|v| Vec3::from(*v))))
            .fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(v), u.max(v)));
        if (size.1 - size.0).max_element() < 0.1 {
            skip("under 0.1 m");
            continue;
        }
        if log {
            let (lo, hi) = model.parts.iter().flat_map(|p| p.geosets.iter().flat_map(move |g| g.positions.iter().map(move |v| p.offset + p.rotation * Vec3::from(*v))))
                .fold((Vec3::MAX, Vec3::MIN), |(l, u), v| (l.min(v), u.max(v)));
            println!("weapon h_{key:08x} {:24} type {:3} ammo {:4} arch h_{:08x} size {:.2}", def.label, def.weapon_type, def.ammo, def.archetype, hi - lo);
        }
        out.push((key, def, model));
    }
    out
}

/// Every pickup type the test map has, by label: each `Game::items` type with a model, one per
/// model: (item type, label, its model). The grid's list, and the object tool's.
pub(super) fn pickup_types(game: &bf_viewer::bf::character::Game) -> Vec<(u32, String, WeaponModel)> {
    let mut items: Vec<(u32, String)> = game.items.iter().filter(|(k, _)| game.object_meshes.contains_key(k))
        .map(|(&k, i)| (k, i.label.clone())).collect();
    items.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let mut models = std::collections::HashSet::new();
    items.into_iter().filter_map(|(kind, label)| {
        let arch = *game.object_meshes.get(&kind)?;
        if !models.insert(arch) {
            return None;
        }
        Some((kind, label, WeaponModel::load(game, arch).ok()?))
    }).collect()
}

/// The rack of every weapon and the row of every pickup, on the flat floor only (the test tools
/// can switch to a level, play_testworld.rs), and not on a bare one (#309, play.rs `bare_floor`: a map
/// the front end's CREATE LEVEL made is empty). The controls panel starts as the Help Line setting says
/// (`Settings::help_line`, #510: hidden by default; H toggles it).
#[allow(clippy::too_many_arguments)]
fn spawn_test_map(mut commands: Commands, mut game: ResMut<GameData>, mut player: ResMut<Player>, current: Res<CurrentMap>, mut rack: ResMut<Rack>,
                  mut shelf: ResMut<super::testpickups::Shelf>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
                  mut images: ResMut<Assets<Image>>, mut bindposes: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>,
                  settings: Res<Settings>) {
    player.show_help = settings.help_line;
    rack.0.clear();
    // (a new map's shelf of pickups starts empty, whatever the map: the object tool fills it)
    shelf.clear();
    if current.0 != "flat" {
        return;
    }
    if super::bare_floor() {
        println!("test map: a bare floor (#309): no rack, no pickups, no pillars, no music");
        return;
    }
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    // every weapon whose model loads, by name
    for (n, (key, _, _)) in hand_weapons(&game.0, std::env::var("BF_TESTMAP_LOG").is_ok()).into_iter().enumerate() {
        let (row, col) = (n / RACK_ROW, n % RACK_ROW);
        let x = (col as f32 - (RACK_ROW as f32 - 1.0) / 2.0) * RACK_STEP;
        let at = Vec3::new(x, GROUND + RACK_UP, RACK_Z - row as f32 * RACK_STEP);
        if let Some(e) = rack_gun(&mut commands, &mut game.0, &mut assets, key, Transform::from_translation(at)) {
            rack.0.push((key, at, e));
        }
    }
    let n = rack.0.len();
    // one of every pickup type with a model
    let mut placed = 0;
    for (kind, _, model) in pickup_types(&game.0) {
        let (row, col) = (placed / ITEMS_ROW, placed % ITEMS_ROW);
        let x = (col as f32 - (ITEMS_ROW as f32 - 1.0) / 2.0) * ITEMS_STEP;
        // dropped from a little height, upright as modelled but turned and tipped a little, so
        // it settles as it would: a crate on its base, the Garo fruit (modelled on its point)
        // and the cards (on their edge) over onto their sides
        let at = Vec3::new(x, GROUND + DROP_HEIGHT, ITEMS_Z - row as f32 * ITEMS_STEP);
        let seed = |k: f32| ((placed as f32 + 1.0) * k).sin().fract().abs() * 2.0 - 1.0;
        let turn = Quat::from_euler(EulerRot::YXZ, seed(12.9898) * std::f32::consts::PI, seed(78.233) * DROP_TIP, seed(37.719) * DROP_TIP);
        // (found at the map's start like a level's own; Home puts it back where it was if it is
        // taken, play_testpickups.rs)
        let pose = Transform::from_translation(at).with_rotation(turn);
        let root = super::testpickups::spawn_pickup(&mut commands, &mut game.0, &mut assets, kind, &model, pose, true, false, GRID_NAME);
        shelf.put(kind, pose, true, GRID_NAME, root, None);
        placed += 1;
    }
    println!("test map: {n} weapons on the rack, {placed} pickups");
}

/// K: instant kill on or off.
/// (test hook: BF_TEST_TOGGLE_KILL=<s>[,<s>...] presses it at those times: e.g. a squadmate
/// killed by BF_TEST_KILL, then instant kill off, for a grenade that hurts the living and throws
/// the dead)
fn toggle_instant_kill(keys: Res<ButtonInput<KeyCode>>, mut test: ResMut<TestMap>, mut status: ResMut<UsePanel>, player: Res<Player>,
                       mut pressed: Local<usize>) {
    let times: Vec<f32> = std::env::var("BF_TEST_TOGGLE_KILL").ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    let hook = times.get(*pressed).is_some_and(|&at| player.sim_time >= at);
    *pressed += hook as usize;
    if keys.just_pressed(KeyCode::KeyK) || hook {
        test.instant_kill = !test.instant_kill;
        status.message = Some((format!("Instant kill {}", if test.instant_kill { "on" } else { "off" }), MESSAGE_TIME));
    }
}

/// X: the controlled character dies on the spot, as from any other hurt (death cry, ragdoll,
/// the death camera, the hand-over to the next squad member). The hurt is `enemies::lethal`, as
/// K's instant kill: its hit points, and the stamina a stamina shield takes first, for a type with
/// one in the player's slot (a deathmatch Shrike, #302's squad menu).
/// (test hook: BF_TEST_SUICIDE=<s> presses it at that time)
fn suicide(keys: Res<ButtonInput<KeyCode>>, game: Res<GameData>, mut player: ResMut<Player>, mut tested: Local<bool>) {
    let test = std::env::var("BF_TEST_SUICIDE").ok().and_then(|v| v.parse::<f32>().ok())
        .is_some_and(|at| player.sim_time >= at && !*tested);
    if (keys.just_pressed(KeyCode::KeyX) || test) && !player.dead {
        *tested |= test;
        let (at, back) = (super::vehicles::met(&player).at + Vec3::Y * 1.0, Quat::from_rotation_y(player.yaw) * Vec3::Z);
        let all = super::enemies::lethal(&player);
        // (a deliberate kill: the editor's invincibility switch doesn't hold it, play_invincible.rs)
        super::invincible::deliberately(|| hurt(&mut player, &game.0, all, chatter::Cause::bare(0), back * 2.0 + Vec3::Y, at, -1));
    }
}

/// A rack gun of weapon `key` at `transform`: its model as the hand's gun has it, a lying gun
/// with its type's full clip (#17's: the prompt offers it, the swap takes it) that the walk-over
/// leaves alone (`KeepClip`). None when the weapon's model doesn't load.
fn rack_gun(commands: &mut Commands, game: &mut bf_viewer::bf::character::Game, assets: &mut ModelAssets, key: u32, transform: Transform) -> Option<Entity> {
    let def = game.weapons.get(&key)?.clone();
    let model = WeaponModel::load(game, def.archetype).ok()?;
    let root = commands.spawn((transform, Visibility::default(), RackWeapon, Name::new(format!("rack {}", def.label)),
                               super::weapon_pickups::LyingGun { kind: key, clip: def.ammo, name: 0 }, super::weapon_pickups::KeepClip)).id();
    for part in &model.parts {
        let pe = commands.spawn((Transform::from_translation(part.offset).with_rotation(part.rotation), Visibility::Inherited, ChildOf(root))).id();
        spawn_static(commands, game, &part.geosets, assets, pe, true);
    }
    Some(root)
}

/// A rack gun the swap has taken (FUN_00117660's grab removes the lying gun) is put back at once:
/// a new one, full, in its slot, turned as the rack turns (the test map's convenience, not the
/// game's).
#[allow(clippy::too_many_arguments)]
fn restock(mut commands: Commands, mut rack: ResMut<Rack>, mut game: ResMut<GameData>, guns: Query<&Transform, With<RackWeapon>>,
           mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>,
           mut bindposes: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>) {
    let turn = guns.iter().next().map_or(Quat::IDENTITY, |t| t.rotation);
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    for (slot, (key, at, entity)) in rack.0.iter_mut().enumerate() {
        if guns.contains(*entity) {
            continue;
        }
        if let Some(e) = rack_gun(&mut commands, &mut game.0, &mut assets, *key, Transform::from_translation(*at).with_rotation(turn)) {
            *entity = e;
            if std::env::var("BF_WEAPON_LOG").is_ok() {
                println!("test map: rack slot {slot} restocked with {}", game.0.weapons.get(key).map_or("?", |d| d.label.as_str()));
            }
        }
    }
}

/// The rack's weapons turn slowly.
fn spin_rack(time: Res<Time>, mut rack: Query<&mut Transform, With<RackWeapon>>) {
    let turn = Quat::from_rotation_y(RACK_SPIN * frame_dt(&time));
    for mut t in &mut rack {
        t.rotation = turn * t.rotation;
    }
}

