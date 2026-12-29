//! Vehicles the map editor puts down (#662, #824): the object tool's "vehicles" group (play_testtools.rs `VEHICLES`) has the hummer,
//! one put down with it is the drivable hummer a level places (#554-#559, #639, #645, #650, #663): the use prompt, the ride, the exit
//! spots, the sounds, its hit points, its death and its wreck. Since #824 the group also has the attack chopper (`fv_chopper`,
//! play_chopper.rs `CHOPPER`) and a makeshift transport chopper (the original `xv_transport`, `TRANSPORT`): one put down is made as a
//! level's chopper is (its model, hit points and collision, the usable of `Usable::of_chopper`) and play_chopper.rs's flight flies it;
//! the transport's collision is its own model's parts without its two sliding doors' collision shells, which lie across the open
//! doorways (`TRANSPORT_DOOR_SHELLS`). docs/play/vehicles.md ("A hummer the map editor puts down", "Choppers the map editor puts
//! down") and docs/editor.md have the checks.
//!
//! The tool puts down a root where its see-through copy was (its lowest vertex, the tyres', on the ground, turned as the copy was) and
//! marks it `LateVehicle`; this module makes it what a level's hummer is at the map's load, in that same frame (`late_vehicles`), once
//! the map's breakable objects are in (`Scenery::is_ready`):
//!  - **Drawn as a level draws its hummer** (the product owner's choice): its model's geosets as `level_scene::object_parts` makes a
//!    placed object's (`LevelMaterial`, lit by the level's lights, `LevelLamps`; on a map with no level, the flat floor and the maps
//!    CREATE LEVEL makes, by none: `level_scene::lamps_of(None)`), each geoset lit by the pair its light-usage picks (`indoor_lit`):
//!    `LIGHT_USAGE`. Not by the object tool's own way (`StandardMaterial`, as its turrets are), so it looks as a level's hummer beside
//!    it does.
//!  - **Its damage** (`Scenery::add_turret`, which takes any `Game::shootable` type): the type's 100 hit points and its damage
//!    factors; it dies and stays as a level's does (its type has no debris list). The demo's death, blast and wreck are
//!    play_vehicle_wreck.rs', its smoke, sparks and fire play_vehicle_damage.rs': both take it as they take a level's.
//!  - **Its collision and its blocker** (`Arena::place_vehicle`): its model's physics surfaces (`arena::physics_tris`), as the
//!    level's arena has a placed hummer's, and its archetype's blocker surface (`Game::archetype_blocker`, h_01fcdabb, which
//!    FUN_0023f960 reads into the archetype record's +0x28) at the same transform: every level places a `<blocker physics-id="4">`
//!    (PID_BLOCKER: a wall characters meet and shots don't) from that surface with each of its hummers, at the hummer's own transform
//!    (all 2573 `<blocker object-instance>` entries of the levels do so for their owners: #662's leads). Both under one object
//!    number past the level's (`InArena`, what the editor's selection moves and deletes it by) and its breakable number.
//!  - **The hummer** (`Vehicle::made`, measured as `Vehicle::of` measures a level's) and **its usable** (`Usable::of_vehicle`): the
//!    prompt "Hold [X] to drive the hummer.", the ride and what comes with a `Vehicle` in `Usables` (the exits, the camera, the HUD, the
//!    drive, the impacts, the flooding, the squad's riders). Its name is `vehicle:<n>` (`name_of`), the n-th made on the map from 0:
//!    what BF_TEST_VEHICLE_ENTER, BF_TEST_VEHICLE_DAMAGE and the logs call it.
//!  - **Put in the air it falls** (the product owner's choice): its car is made at once (play_driving.rs `Driving::drop_in`), so the
//!    drive's physics takes it down to the ground and lets it come to rest there, as it does a driven hummer off a ledge.
//!  - **Its sounds**: a map's load reads the engine, the door, the horn, the zap and the fire loop from other levels' libraries where
//!    the level places a hummer (play.rs `load_map`); on a map that places none, the first hummer put down borrows what the map lacks
//!    the same way (`vehicle_sound::borrow`, `vehicle_horn::borrow`, `vehicle_damage::borrow`, `borrow_sounds`), on a thread (they read
//!    other levels' archives), merged when it ends (`take_sounds`). A run made to repeat (play_determinism.rs) reads them at once, so
//!    its frames don't wait on a thread's timing.
//!
//! **The editor's selection** (play_editor_select.rs) moves, turns, copies, duplicates and deletes it as it does a placed turret
//! (#623): the root and its collision together (`InArena`). The drive takes up where the editor put it (play_driving.rs `drive`, "moved
//! by another"), and the prompt reads the hummer's place from the arena. A deletion takes its usable off the list
//! (`Usables::remove_vehicle`), its record off the scenery's list and gone, its collision and blocker out of the arena and its root
//! away; its undo has the object tool make it again (a new name, the next `vehicle:<n>`, and new numbers). A level's hummer copied
//! pastes as this entry. The map file saves it as `"object": "vehicle"` (play_editor_maps.rs) where it was put, whatever play did to it.
//!
//! Where it runs: `ready`, `late_vehicles` and `take_sounds`, chained, in `PlacedVehicleUpdate`, a schedule of their own run just
//! before the ride's (`vehicles::VehicleUpdate`): a hummer put down in a frame's `Update` is made in that frame, before the ride's
//! `control` and the drive look at the map's hummers. No system is added to another schedule, so no other system's order moves (#240),
//! and nothing is made on a map until a hummer is put down: `ready` makes the map's book (`Book`, on an entity of its own that goes
//! with the map) and, on the flat floor, the list of usables, for the first.
//!
//! Test hooks: BF_TEST_PLACE=<s>,hummer,... (play_testtools.rs) puts one down; BF_TEST_VEHICLE_ENTER=<s>,vehicle:<n> (play_vehicles.rs)
//! gets in; BF_VEHICLE_LOG=1 or BF_TOOLS_LOG=1 log each hummer made ("placed hummer h_.. (vehicle:0): type .., at .., 100 hp, object ..,
//! breakable .., collision .. triangles, blocker .. triangles"); BF_SOUND_LOG=1 the sounds borrowed for it and where from.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::audio::SoundBank;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::level::LU_GEOSET;
use bf_viewer::level_scene::{indoor_lit, indoor_material, lamps_of, object_parts, spawn_object_parts, Lamps, LevelLamps, LevelMaterial};

use super::driving::Driving;
use super::editor::InArena;
use super::scenery::Scenery;
use super::usables::{Usable, Usables};
use super::vehicles::{Vehicle, VehicleUpdate};
use super::*;

/// A hummer the object tool has put down (play_testtools.rs `place`), waiting to be made one (`late_vehicles`): its object type
/// (`vehicles::HUMMER`, the object tool's `VEHICLES`) and whether it was put in the air (then it falls: the product owner's choice).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct LateVehicle {
    pub kind: u32,
    pub air: bool,
}

/// The light-usage a hummer the editor puts down is drawn by (`level_scene::indoor_lit`; its wreck too, play_vehicle_wreck.rs):
/// LU_GEOSET, each geoset by its own indoor flag, what 21 of the 25 level placements of the hummer have (3 are LU_INDOOR, sdm_e10's in
/// its hangar among them, and 1 LU_OUTDOOR: #662's count over the levels). The demo's choice: a placement's own light-usage is its
/// level's, and nothing in the data picks one for a hummer put down anywhere.
pub(super) const LIGHT_USAGE: u8 = LU_GEOSET;

/// The transport model's two sliding-door collision shells, by their part names in its collision (`h_0d586bb8` the left, 44
/// triangles, and `h_1697ad1d` the right, 44): each lies across its doorway, while the hull's own collision (#973) has the doorway
/// open and the cabin walkable inside. The doors drawn are the hull's own triangles, cut out and slid by play_chopper_board.rs, so
/// a placed transport leaves these two parts out of its collision: left in, they are invisible barriers across both doorways.
const TRANSPORT_DOOR_SHELLS: [u32; 2] = [0x0D58_6BB8, 0x1697_AD1D];

/// The Shrike dropship type in m14_b (#974, scenery_groups.tsv).
pub(super) const DROPSHIP: u32 = 0xEFED_0932;
/// The lighter Ship X type in m14_c (#974, scenery_groups.tsv).
pub(super) const SHIP_X: u32 = 0xE568_4B16;

/// Both Shrike aircraft hang where the editor puts them. Neither takes the hummer or chopper controls.
pub(super) fn is_shrike(kind: u32) -> bool {
    matches!(kind, DROPSHIP | SHIP_X)
}

/// The two flyable choppers (#824).
pub(super) fn is_chopper(kind: u32) -> bool {
    matches!(kind, super::chopper::CHOPPER | super::chopper::TRANSPORT)
}

/// The sounds a hummer plays that a map's libraries may lack, each borrowed from other levels' where a map has a hummer (play.rs
/// `load_map`): the engine and the door (#639, play_vehicle_sound.rs), the horn (#645, play_vehicle_horn.rs), a damaged one's zap and
/// fire loop (#663, play_vehicle_damage.rs).
const SOUNDS: [u32; 5] = [super::vehicle_sound::ENGINE, super::vehicle_sound::DOOR, super::vehicle_horn::HORN, super::vehicle_damage::ZAP,
                          super::vehicle_damage::FIRE_LOOP];

/// The name a hummer put down by the editor goes by (`Vehicle::name`: what the ride, the hooks and the logs call it, play_vehicles.rs
/// `name_of`): the hash of `vehicle:<n>`, for the n-th one made on the map from 0 (#662's name). BF_TEST_VEHICLE_ENTER and
/// BF_TEST_VEHICLE_DAMAGE take `vehicle:<n>` and hash it as they hash a level's `fv_hummer_<n>`.
pub(super) fn name_of(n: usize) -> u32 {
    h(&format!("vehicle:{n}"))
}

/// The schedule of the hummers the editor puts down, run just before the ride's (`vehicles::VehicleUpdate`; see the module notes).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlacedVehicleUpdate;

/// The schedule, put before the ride's (whose plugin is added before this one: play.rs), and its three systems.
pub fn plugin(app: &mut App) {
    app.init_schedule(PlacedVehicleUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(VehicleUpdate, PlacedVehicleUpdate);
    app.add_systems(PlacedVehicleUpdate, (ready, late_vehicles, take_sounds).chain().run_if(in_state(AppState::Playing)));
}

/// The map's book of the hummers the editor put down (see the module notes): how many have been made (the n of the next
/// `vehicle:<n>`), the materials their models were drawn with (`object_parts`' cache, by material id, and their indoor-lit copies,
/// `indoor_material`), the lights they're drawn by on a map with no level (`lamps_of(None)`, made once a map) and where the borrowing
/// of the sounds is. A component of an entity of its own that goes with the map (play.rs `end_play` despawns what a map made), so the
/// next map starts afresh, as play_vehicle_wreck.rs' `Wrecks` does: the materials hold the map's lights, and the names count from 0
/// again on a map entered again (#538's review of the turrets' count).
#[derive(Component, Default)]
struct Book {
    made: usize,
    cache: HashMap<u32, Handle<LevelMaterial>>,
    indoor: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
    no_lights: Option<Lamps>,
    sounds: Sounds,
}

/// Where the borrowing of the hummer's sounds is (`borrow_sounds`, `take_sounds`).
#[derive(Default)]
enum Sounds {
    /// no hummer made on the map yet
    #[default]
    Unasked,
    /// being read on a thread: what it will send back
    Reading(Mutex<Receiver<Borrowed>>),
    /// read, or nothing to read
    Done,
}

/// What the thread of `borrow_sounds` sends back: its bank (the sounds it read, beside those the map had) and what it read where.
struct Borrowed {
    bank: SoundBank,
    found: Vec<(u32, String)>,
}

/// Makes what the first hummer put down on a map needs before it's made (`late_vehicles`, the next system: the commands are applied
/// between them): the map's book, and on the flat floor, which has no list of usables (play.rs `setup`), an empty one. Nothing while
/// no hummer waits, so a map without one has neither.
fn ready(mut commands: Commands, placed: Query<(), With<LateVehicle>>, books: Query<(), With<Book>>, usables: Option<Res<Usables>>) {
    if placed.is_empty() {
        return;
    }
    if books.is_empty() {
        commands.spawn((Book::default(), Name::new("placed hummers")));
    }
    if usables.is_none() {
        commands.insert_resource(Usables::empty());
    }
}

/// The hummers put down this frame (`LateVehicle`), once the map's breakable objects are in (`Scenery::is_ready`: the number a hummer
/// takes is the list's length): each drawn and made a hummer as the module notes say, logged under BF_VEHICLE_LOG or BF_TOOLS_LOG. The
/// first made on a map starts the borrowing of the sounds the map lacks (`borrow_sounds`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn late_vehicles(mut commands: Commands, placed: Query<(Entity, &LateVehicle, &Transform)>, mut books: Query<&mut Book>, mut scenery: ResMut<Scenery>,
                 mut game: ResMut<GameData>, map: Res<MapLevel>, level_lamps: Option<Res<LevelLamps>>, usables: Option<ResMut<Usables>>,
                 mut driving: ResMut<Driving>, player: Res<Player>,
                 (mut meshes, mut materials, mut level_materials, mut images, mut bindposes, mut buffers):
                     (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<LevelMaterial>>, ResMut<Assets<Image>>,
                      ResMut<Assets<SkinnedMeshInverseBindposes>>, ResMut<Assets<ShaderStorageBuffer>>),
                 mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>) {
    if placed.is_empty() || !scenery.is_ready() {
        return;
    }
    let (Ok(mut book), Some(mut usables)) = (books.single_mut(), usables) else { return };
    let book = &mut *book;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok() || std::env::var("BF_TOOLS_LOG").is_ok();
    let now = player.sim_time;
    // the lights it's drawn by: the level's (the buffer its own placed objects' materials share, so a lamp put out darkens it too), none
    // on a map with no level (`LevelLamps` is left from the last level played there)
    let lamps = match (map.0.as_ref(), level_lamps) {
        (Some(_), Some(l)) => Lamps { lamps: l.0.clone(), ..default() },
        _ => book.no_lights.get_or_insert_with(|| lamps_of(None, &mut buffers)).clone(),
    };
    let mut needs_sounds = false;
    for (e, late, &place) in &placed {
        commands.entity(e).remove::<LateVehicle>();
        let kind = late.kind;
        let chopper = is_chopper(kind);
        let word = if chopper { "chopper" } else if is_shrike(kind) { "Shrike aircraft" } else { "hummer" };
        let Some(arch) = game.0.object_meshes.get(&kind).copied() else {
            println!("placed {word}: type h_{kind:08x} has no model in the loaded data");
            continue;
        };
        // its model, as a level draws its hummer or chopper (`spawn_level`: the parts on the root, by the pair the light-usage picks)
        let parts = object_parts(&mut game.0, arch, &mut meshes, &mut level_materials, &mut images, &lamps, &mut book.cache);
        let indoor = &mut book.indoor;
        spawn_object_parts(&mut commands, &parts, e, |p| {
            if indoor_lit(LIGHT_USAGE, p.indoor) { indoor_material(&mut level_materials, indoor, &p.material) } else { p.material.clone() }
        });
        let n = book.made;
        let name = name_of(n);
        let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
        let Some(b) = scenery.add_turret(&mut commands, &mut game.0, &mut assets, ale.as_deref_mut(), kind, name, place, e) else {
            println!("placed {word}: type h_{kind:08x} has no hit points: left as a model");
            continue;
        };
        book.made += 1;
        // its collision and its blocker, as a level's arena has a hummer's or a chopper's (`Arena::new`: the model's physics surfaces,
        // and the level's blocker for it, of its archetype's blocker surface at its transform)
        let physics = |arch: u32| -> Vec<([Vec3; 3], u8)> {
            bf_viewer::arena::physics_tris(&game.0, arch).into_iter().map(|(t, _, m)| (t, m)).collect()
        };
        let mut tris = physics(arch);
        // (#973: the transport's collision is its own model's, but its two sliding doors' collision shells lie across the open
        // doorways: left out, as the doors drawn are the hull's own triangles that play_chopper_board.rs cuts out and slides, and
        // the body walks in through either doorway to the cabin and the ladder's foot)
        if kind == super::chopper::TRANSPORT {
            let parts = bf_viewer::arena::part_tris(&game.0, arch);
            let shells = parts.iter().filter(|p| TRANSPORT_DOOR_SHELLS.contains(&p.name)).count();
            let kept: Vec<_> = parts.into_iter().filter(|p| !TRANSPORT_DOOR_SHELLS.contains(&p.name)).collect();
            if shells > 0 && !kept.is_empty() {
                tris = bf_viewer::arena::stood(&kept, &[]);
            }
        }
        let blocker = game.0.archetype_blocker(arch).map(|s| game.0.collision(s)).unwrap_or_default();
        if tris.is_empty() {
            println!("placed {word} h_{name:08x}: its model h_{arch:08x} has no collision in the loaded data: shots pass through it{}",
                     if chopper { ", and it can't be flown" } else { "" });
        }
        let rest = place.compute_matrix();
        let (arena, object) = world::Arena::place_vehicle(&tris, &blocker, rest, GROUND, b);
        // (what the editor's selection moves it by: its number and where it was put, #623)
        commands.entity(e).insert(InArena { object, rest });
        // The Shrike bridge uses its own station and the same moving collision as the rest of the fleet.
        if is_shrike(kind) {
            commands.entity(e).insert(super::ship_jets::Engines::new(super::ship_jets::shrike(kind == DROPSHIP), object));
            commands.entity(e).insert(super::ship_flight::Station::shrike(kind, object, e, tris.iter().flat_map(|(t, _)| t).map(|p| -p.y).fold(0.0, f32::max)));
            if log {
                println!("t {now:.2}: placed {word} vehicle:{n}, type h_{kind:08x}, at {:.2}, object {object}, breakable {b}, {} collision triangles",
                         place.translation, tris.len());
            }
            continue;
        }
        needs_sounds = true;
        // (a hummer's wreck footprint: a chopper has no wreck of its own, it is flown as a level's is)
        let wreck = if chopper { None } else { super::vehicle_wreck::footprint(&game.0) };
        let Some(v) = Vehicle::made(name, object as usize, arch, rest, &game.0, wreck) else {
            println!("placed {word} h_{name:08x}: its model h_{arch:08x} can't be measured: it can't be {}", if chopper { "flown" } else { "driven" });
            continue;
        };
        usables.add(if chopper { Usable::of_chopper(v.clone()) } else { Usable::of_vehicle(v.clone()) });
        // (a hummer in the air: its car made now, so the drive's physics takes it down, `Driving::drop_in`; a chopper hangs where it is
        // put and flies from there when someone gets in)
        if late.air && !chopper {
            driving.drop_in(&v, &arena, now, std::env::var("BF_VEHICLE_LOG").is_ok());
        }
        if log {
            let hp = game.0.object_types.get(&kind).map_or(0.0, |t| t.hitpoints);
            let note = if chopper || v.rig.is_some() { "" } else { "; no wheels in its model: it isn't driven" };
            println!("t {now:.2}: placed {word} h_{name:08x} (vehicle:{n}): type h_{kind:08x}, model h_{arch:08x}, at {:.2}{}, {hp} hp, object {object}, \
                      breakable {b}, collision {} triangles, blocker {} triangles; drawn by light-usage {LIGHT_USAGE} with {} parts{note}",
                     place.translation, if late.air { if chopper { " in the air" } else { " in the air (it falls)" } } else { "" }, tris.len(),
                     blocker.len(), parts.len());
        }
    }
    // the sounds the map lacks, with the first hummer made on it
    if needs_sounds && matches!(book.sounds, Sounds::Unasked) {
        book.sounds = borrow_sounds(&mut game.0);
    }
}

/// Starts the borrowing of the hummer's sounds that `game` (the map's) can't play (`SOUNDS`), as a hummer map's load does: nothing to
/// do where it has them all (a map that places a hummer read them at its load). Else the three modules' `borrow` read them into a game
/// of their own that holds what the map has of them (`SoundBank::merge`, which shares their bytes), so each reads only what the map lacks
/// and logs it as at a map's load, on a thread (they open other levels' archives: e34's for the engine); `take_sounds` merges what it
/// read. A run made to repeat (`determinism::on`) reads them into the map's game at once instead.
fn borrow_sounds(game: &mut Game) -> Sounds {
    if SOUNDS.iter().all(|&id| game.sounds.has(id)) {
        return Sounds::Done;
    }
    if determinism::on() {
        borrow_into(game);
        return Sounds::Done;
    }
    let mut own = Game::empty(game.schemas.clone());
    own.sounds.merge(&game.sounds, &SOUNDS.into_iter().collect());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let found = borrow_into(&mut own);
        let _ = tx.send(Borrowed { bank: own.sounds, found });
    });
    Sounds::Reading(Mutex::new(rx))
}

/// The three borrowings into `game` (see `borrow_sounds`): what they found and where from.
fn borrow_into(game: &mut Game) -> Vec<(u32, String)> {
    let mut found = super::vehicle_sound::borrow(game);
    found.extend(super::vehicle_horn::borrow(game));
    found.extend(super::vehicle_damage::borrow(game));
    found
}

/// The borrowed sounds, once the thread of `borrow_sounds` has read them: merged into the map's bank (`SoundBank::merge`: what it holds
/// is left alone) and noted as borrowed (`Game::borrowed_sounds`, which the sound logs read), and any of them looked for meanwhile and
/// cached as missing (`SoundCache`: an engine started before they were in) forgotten, so they're looked for again.
fn take_sounds(mut books: Query<&mut Book>, mut game: ResMut<GameData>, mut cache: ResMut<SoundCache>, player: Res<Player>) {
    let Ok(mut book) = books.single_mut() else { return };
    let Sounds::Reading(rx) = &book.sounds else { return };
    let got = match rx.lock().ok().map(|r| r.try_recv()) {
        Some(Ok(b)) => Some(b),
        Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
        // (a thread that ended with nothing, or a lock gone bad: nothing to wait for)
        _ => None,
    };
    book.sounds = Sounds::Done;
    let Some(Borrowed { bank, found }) = got else {
        eprintln!("placed hummer: the borrowing of the hummer's sounds stopped: those the map lacks stay silent");
        return;
    };
    let ids: HashSet<u32> = found.iter().map(|f| f.0).collect();
    game.0.sounds.merge(&bank, &ids);
    game.0.borrowed_sounds.extend(found.iter().cloned());
    cache.0.retain(|id, handle| handle.is_some() || !ids.contains(id));
    if std::env::var("BF_SOUND_LOG").is_ok() {
        println!("t {:.2}: placed hummer: {} of the hummer's sounds borrowed for it ({})", player.sim_time, found.len(),
                 found.iter().map(|(id, from)| format!("{id:08x} from {from}")).collect::<Vec<_>>().join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A placed hummer's name is the hash of `vehicle:<n>` (what BF_TEST_VEHICLE_ENTER's `vehicle:<n>` asks for), each number its own
    /// and none a turret's (`placed:<n>`) or a stand's (`stand:<n>`): the first of each was the same name otherwise (#662's leads).
    /// The logs call it by those words (play_vehicles.rs `name_of`).
    #[test]
    fn a_placed_hummer_has_its_own_name() {
        assert_eq!(name_of(0), h("vehicle:0"));
        assert_ne!(name_of(0), name_of(1));
        assert_ne!(name_of(0), super::super::placed_turrets::name_of(0));
        assert_ne!(name_of(0), super::super::placed_turrets::stand_name(0));
        assert_eq!(super::super::vehicles::name_of(name_of(3)), "vehicle:3");
        assert_eq!(super::super::vehicles::name_of(h("fv_hummer_0")), "fv_hummer_0");
    }

    /// The light-usage is LU_GEOSET (3): a geoset marked indoor takes the indoor pair, the rest the outdoor one, as on 21 of the 25 level
    /// placements.
    #[test]
    fn a_placed_hummer_is_lit_by_each_geosets_flag() {
        assert_eq!(LIGHT_USAGE, 3);
        assert!(indoor_lit(LIGHT_USAGE, true) && !indoor_lit(LIGHT_USAGE, false));
    }

    /// #824: the two choppers the group has (`fv_chopper`, `xv_transport`) are made a level's chopper is and flown by play_chopper.rs;
    /// the hummer is not one of them.
    #[test]
    fn the_choppers_are_made_as_choppers() {
        assert!(is_chopper(super::super::chopper::CHOPPER) && is_chopper(super::super::chopper::TRANSPORT));
        assert!(!is_chopper(super::super::vehicles::HUMMER));
    }

    /// The sounds borrowed for it are the five a hummer map's load borrows, each its own.
    #[test]
    fn the_borrowed_sounds_are_the_hummer_maps() {
        assert_eq!(SOUNDS, [0x1F93_6150, 0x1EDC_357E, 0xF52F_B5CD, 0x0A63_1667, 0xF5C6_B0A2]);
        assert_eq!(SOUNDS.iter().collect::<HashSet<_>>().len(), SOUNDS.len());
    }
}
