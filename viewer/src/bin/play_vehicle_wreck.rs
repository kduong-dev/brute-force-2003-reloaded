//! Vehicles 7 (#559, under the vehicles epic #552): a hummer's damage and its death.
//!
//! **What the real game does: nothing more than the barrels' class does.** The hummer (`fv_hummer`,
//! h_f624d98a) is a plain type-2 game object. Its combat target has 100 hit points and these damage
//! factors (objecttypes, every map that places one): Type 3 (BIOREACTIVE), 4 (GAS) and 9 (PSYCHIC) 0,
//! Type 2 (BLADED) 0.25, Type 7 (SONIC) 5, Type 10 (EXPLOSION) 10, the rest 1. At 0 its combat target
//! posts CBT_DEAD, FUN_00156e50 sets it dead and FUN_00157260 sends DESTROYED to the trigger runtime; the type's debris list
//! is empty (`<h_197caf14/>`), so nothing is spawned, no effect plays and the object stays where it
//! is, drawn and solid (the demo does that for every object with hit points and no debris list,
//! play_scenery.rs `State::Dead`, #263). **The data has the parts of a death that nothing uses**
//! (todo/vehicles-research/leads.md §1.1, §1.2, §1.4; todo/cut-content/catalogue.md 3.2): the ALE
//! effects `exp-hummer-master` (h_085c80ac, which starts `exp-hummer-trail` h_ef3f78de) and
//! `exp-hummer-add` (h_ec174367: a smoke card, a shock card, `exp-chopper-shock.grav`), and the burnt
//! wreck type h_fc0ef12e (25 geosets, no tyres, the doors hanging, 40 hit points and no factors, 34
//! placements in 11 maps: black and cold, nothing burns on any of them, todo/129-shrikes take01).
//! No object type, level, trigger or code names the effects; no type's debris list names the wreck.
//!
//! **What is the demo's own, and so invented** (the same words are on docs/play/vehicles.md): all of
//! what follows, which is the PO's "add damage or transition it to a different model that makes it
//! look like it's ruined, plus a burst of flame on the vehicle". Every number says where it came from.
//!  - **The damage** is the object's own (the hit points and factors above, `Scenery`: grenades,
//!    shots, areas and the hook below all go through `damage`, which logs each hit under
//!    BF_SCENERY_LOG with its factor); nothing here changes it.
//!  - **The blast** (`explosion`): the effect type is put together from the game's own pieces, a type
//!    of its own that the demo registers (`explosion`): the unused `exp-hummer-master` and
//!    `exp-hummer-add` for what is seen, and the sound, damage area and camera shake of the Shrike
//!    grav rider's death h_0e8aaf9c (m09_a, m09_b, m09_c, m09_x): the one Shrike vehicle of the
//!    hummer's class (100 hit points, 3.21 m radius), whose death plays the `exp-chopper-master` /
//!    `exp-chopper-add` pair that the hummer's pair is named after (master and add), where the
//!    chopper's own explosion h_0aa3f030 is 250 damage in 15 m (a 18 m effect sphere) and kills
//!    what it meets, and the barrels' is 80 for half a second in 3 m (`BLAST_*` below). The pairing
//!    is the demo's: the grav rider's record is 25 EXPLOSION a second for one second, flat to 8 m,
//!    shaking the camera 0.2 for that second. It hurts everyone in range (the player, the squad,
//!    enemies) through the characters' handler and sets off breakable objects by their own factors
//!    (a barrel, x10 for EXPLOSION, goes with it), as every effect's area does (play_effects.rs, FUN_0021ade0's
//!    damage areas). Its owner is whoever killed the hummer, as a break's effects are handed their killer (FUN_00156300).
//!  - **The burn** (`BURN`): a short fire and its smoke on the wreck, from the game's own ALE
//!    effects `fire_short` and `fsmoke` (nothing in the hummer's data says which; chosen by looking).
//!  - **The swap** (`wreck`): the hummer is hidden, its collision taken out of the arena, and the
//!    wreck type's model drawn at its place and heading, its collision (the wreck's own, from
//!    `arena::physics_tris`) put in under an object number of its own (`Arena::place`, as the test
//!    tools' scenery is), **settled on the ground**: dropped straight down until the lowest points
//!    of its collision rest on the floor below them (`settle`), never raised, so a hummer that
//!    died on its wheels keeps its heading and tilt and one that died in the air comes down. Lit as
//!    the hummer was (`light_usage`: sdm_e10's hangar hummer is lit by the indoor pair,
//!    `indoor_material`).
//!  - **Where the wreck's model comes from**: the game's loaded types (`wreck_archetype`): the map's own
//!    when its archive has the wreck (e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and
//!    sdm_m03 do; m03_c, m08_a, m08_b and mp8, which place hummers, don't), else the default level's,
//!    e01's, which every run loads after the map's own (`load_default_level`, play.rs), so in the demo
//!    every map has it. Only if no model is loaded (BF_LEVEL names a default level without it, on a map
//!    without it) it is read from mp6's archive (the smallest that has it) on a thread, as the scenery
//!    menu reads a piece (`Game::load_scenery`, play_testscenery.rs, #185), started when the map starts.
//!    A hummer that dies before it is read blasts at once and is swapped when it is ready.
//!  - **The occupant** (`wreck`, with play_vehicles.rs `control`): the ride ends when the hummer is
//!    destroyed (`End::Wrecked`, #554), the body set down at a door (the driver's side first) on clear ground, the
//!    camera back on it on foot (`leave`); this module then hurts it `THROWN_OUT` (15 EXPLOSION through
//!    the damage handler, so the squad's difficulty step and the type's factor apply) and the blast's
//!    area, which starts the next frame and reaches it at its door, does the rest: 25 over its second.
//!    That is 40 of Tex's 115 hit points on STANDARD (the barrels' blast), and the area's push throws
//!    it clear.
//!  - **Not done**: a hummer put down by the test map's object tool (`LateBreakable`: no arena
//!    collision) is not swapped, its cargo (the barrels and cans on sdm_m03's and mp8's beds) is left where it was
//!    and set off by the blast if it explodes, a wreck is not itself damaged or destroyed again, no fire
//!    is kept on it past the burn effects' own lengths (`fire_short` about 12 s, `fsmoke` about 16 s,
//!    their compiled estimates), and a hummer that is taken away (a destroyer-trigger, the editor's
//!    deletion) is not swapped, only one that dies.
//!
//! Where it runs: in the ride's schedule (`vehicles::VehicleUpdate`), the hook before `control`
//! (so a ride ends the frame the hummer dies, with its exit worked out while the hummer's collision
//! is still there: the order the ride's checks have, `End::Wrecked` before `End::Gone`) and the
//! swap after it. No system is added to `Update`.
//!
//! Test hook: `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>[,<damage type>[,<hummer>]][;...]` deals `amount` of
//! the damage type (the numbers of the DTYPE_ enum: 1 BALLISTIC, the default, 2 BLADED, 3
//! BIOREACTIVE, 4 GAS, 5 FLAME, 7 SONIC, 9 PSYCHIC, 10 EXPLOSION) at sim time `s` to the hummer the
//! player is riding, else the one named (`fv_hummer_0`, hashed, or `h_` and eight hex digits), else
//! the nearest one to the body that still stands, as the object's own damage takes it (its factor
//! and hit points are logged). BF_VEHICLE_LOG logs each hummer's death, blast, occupant and swap.
//! BF_SCENERY_LOG logs every hit on the hummer with its factor, whoever dealt it.

use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::time::Instant;

use super::effects::{EffectSpawn, EffectSpawns};
use super::scenery::Scenery;
use super::vehicles::{self, VehicleControl, VehicleUpdate, HUMMER};
use super::*;
use bf_viewer::bf::character::{AreaDamage, EffectShake, EffectType};
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::{indoor_lit, indoor_material, object_parts, spawn_object_parts, Lamps, LevelLamps, LevelMaterial, LevelObject, ObjectPart};

/// The burnt wreck's object type, h_fc0ef12e (its archetype has the same key: BF_PART_DUMP=fc0ef12e):
/// objecttypes' `<base name="h_fc0ef12e" object-type="2">` with 40 hit points, no factors and no
/// debris, in e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and sdm_m03.
pub(super) const WRECK: u32 = 0xFC0E_F12E;

/// The archive the wreck is read from for a map whose own has none (m03_c, m08_a, m08_b, mp8): mp6's,
/// the smallest that has the type (4.9 MB; the others 6.7-10.5 MB). The demo's choice.
const WRECK_ARCHIVE: &str = "mp6";

/// `exp-hummer-master` (h_085c80ac, by hashing its name: tools/ale_tool.py effects common
/// exp-hummer): the fireball; it starts `exp-hummer-trail` (h_ef3f78de) itself. Unused by the game.
const EXP_HUMMER_MASTER: u32 = 0x085C_80AC;
/// `exp-hummer-add` (h_ec174367): the smoke card, the shock card and `exp-chopper-shock.grav`.
/// Unused by the game.
const EXP_HUMMER_ADD: u32 = 0xEC17_4367;
/// What burns on the wreck after the blast: `fire_short` (h_00dbbb7b) then `fsmoke`, ALE effects of
/// common's library. The demo's choice, looked at beside the others that would do (`fbigflame` and
/// `ffactoryflame` are flare-stack columns several metres tall, `trashfire` and `barrel_fire` a
/// bin's and a barrel's).
const BURN: [&str; 2] = ["fire_short", "fsmoke"];

/// The grav rider's sound, h_065168c9 (sounds-common.xml: a falloff of 20 m; common's air strike
/// h_007aa97d plays it too), its play length 2.4613 s (h_0e8aaf9c's `<Sound>`).
const BLAST_SOUND: u32 = 0x0651_68C9;
const BLAST_SOUND_LENGTH: f32 = 2.4613;
/// The grav rider's damage record (h_0e8aaf9c's `<Damage amount="25" Type="10" h_ed582b3c="1"
/// h_f724cb8c="0" duration="1" range="8" falloff="0"/>`): 25 a second of EXPLOSION (10), push 1, for one
/// second, to 8 m, the same all the way (falloff 0 NONE).
const BLAST_AMOUNT: f32 = 25.0;
const BLAST_DAMAGE_TYPE: i64 = 10;
const BLAST_PUSH: f32 = 1.0;
const BLAST_DURATION: f32 = 1.0;
const BLAST_RANGE: f32 = 8.0;
/// The grav rider's camera shake (its `<shake duration="1" range="8" falloff="0"
/// amplitude 0.2 to 0.2/>`): the blast's own area and time.
const BLAST_SHAKE: f32 = 0.2;

/// What the body takes when the hummer dies under it, before the blast reaches it: 15 EXPLOSION
/// through the damage handler. **Invented**: the game has no vehicle to ride in, so nothing says what its
/// death does to a rider. "Moderate" was taken as the barrels' blast (80 for half a second: 40 in all, a third of
/// Tex's 115 on STANDARD): this and the 25 the blast's own area deals over its second to a body at the door
/// (`BLAST_AMOUNT`) make 40.
const THROWN_OUT: f32 = 15.0;

/// How far above the lowest point of the wreck's collision a vertex still counts as one of the points it rests on
/// (m): the chassis and the axle housings of the wreck are within a few decimetres of each other (the model's boxes:
/// y -0.04..0.66 for its chassis).
const LOW_BAND: f32 = 0.3;
/// The cell (m) the resting points are thinned to: one a half metre square, the lowest of its vertices.
const LOW_CELL: f32 = 0.5;
/// How far above a resting point the floor is looked for (m): ground that has come up past it (a slope under the
/// wreck's sunk corner, as the level's own wrecks sit 4 cm in) still counts as the floor there.
const FLOOR_RISE: f32 = 0.5;
/// The farthest a wreck is let fall to settle (m): a hummer driven off a ledge and shot on the way down lands, one
/// above a floor 50 m down stays where it died. The demo's.
const MAX_DROP: f32 = 50.0;

/// The effect type the demo registers for a hummer's death (`explosion`), by this name's hash. The
/// name is the demo's: the game has no such type.
const EXPLOSION_NAME: &str = "fv_hummer_explosion";

/// The type of the hummer's death effect (`explosion`), the key it is registered under.
fn explosion_type() -> u32 {
    h(EXPLOSION_NAME)
}

/// The hummer's death effect (see the module notes): `exp-hummer-master` and `exp-hummer-add` as its
/// ALE effects, then `BURN`'s, all from its start; the grav rider's sound, damage area and shake. No
/// light effect (the grav rider's has none: the chopper's own has `light_explosion`, but the fireball
/// lit sdm_e10's hangar by itself).
fn explosion() -> EffectType {
    let effects: Vec<u32> = [EXP_HUMMER_MASTER, EXP_HUMMER_ADD].into_iter().chain(BURN.iter().map(|n| h(n))).collect();
    EffectType {
        starts: vec![0.0; effects.len()],
        aligns: vec![0; effects.len()],
        effects,
        sounds: vec![(BLAST_SOUND, 0.0, BLAST_SOUND_LENGTH, false)],
        damage: vec![AreaDamage { amount: BLAST_AMOUNT, damage_type: BLAST_DAMAGE_TYPE, push: BLAST_PUSH, delay: 0.0, duration: BLAST_DURATION, range: BLAST_RANGE, falloff: 0 }],
        shakes: vec![EffectShake { start: 0.0, duration: BLAST_DURATION, range: BLAST_RANGE, falloff: 0, from: BLAST_SHAKE, to: BLAST_SHAKE }],
        user: 1.0,
        max_life: f32::MAX,
        ..default()
    }
}

/// What a map's hummer has done since the map started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// standing (or damaged: its hit points are the scenery's)
    Whole,
    /// dead: its blast started and its rider thrown out, its model not swapped yet (that is the next frame's, or when the wreck's
    /// model has been read)
    Blasted,
    /// the wreck is in its place
    Wrecked,
}

/// A hummer of the map: its level object, its placement's name, its breakable's number and what it has done.
struct Hummer {
    object: u32,
    name: u32,
    breakable: usize,
    stage: Stage,
}

/// The wreck as it is drawn and collided, built once a map (`prepare`): its drawn parts, its collision triangles (the
/// wreck's own frame, with their materials) and the points it rests on (`low_points`).
struct Built {
    parts: Vec<ObjectPart>,
    collision: Vec<([Vec3; 3], u8)>,
    low: Vec<Vec3>,
    /// the archive it was built from, for the log
    archive: String,
}

/// An archive read on a thread (`Game::load_scenery`): its game, or why it couldn't be read.
type Loaded = Result<Game, String>;

/// Where the wreck's model is: not asked for yet, being read from another archive, built, or not to be had.
#[derive(Default)]
enum Model {
    #[default]
    Unasked,
    Loading(Mutex<Receiver<Loaded>>),
    Ready(Built),
    Failed,
}

/// One entry of BF_TEST_VEHICLE_DAMAGE: at sim time `at`, `amount` of `damage_type` to the hummer named (`None`: the ridden one,
/// else the nearest that stands).
#[derive(Clone, Debug, PartialEq)]
struct Strike {
    at: f32,
    amount: f32,
    damage_type: i64,
    hummer: Option<u32>,
}

/// This map's hummers and their wrecks. A component of an entity of its own, which the first `prepare` of a map spawns, so
/// that it goes with the map (play.rs `end_play` despawns what a map made) and the next map starts with a new one: a system
/// in `OnEnter(Playing)` to start it over would reorder that schedule's other systems (captures.md, "When a build's capture
/// moves by a frame").
#[derive(Component, Default)]
struct Wrecks {
    /// the map's hummers, found once the level and its arena are up (`prepare`)
    hummers: Option<Vec<Hummer>>,
    model: Model,
    /// the materials `object_parts` made, by id (its cache), and their indoor-lit copies
    cache: HashMap<u32, Handle<LevelMaterial>>,
    indoor: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
    /// the hook's entries (read at the first frame) and how many have been dealt
    strikes: Option<Vec<Strike>>,
    struck: usize,
}

/// Marks a wreck's drawn root (the one that stands where a hummer's level object was), so a test or a later ticket can find
/// the wreck. Nothing reads it yet.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct HummerWreck;

/// The wreck's systems, in the ride's schedule (see the module notes): `prepare` then `wreck` after the ride's `control`, and with
/// the hook `strike` before it. Nothing in `Update` or `OnEnter`: no other schedule's order moves.
pub fn plugin(app: &mut App) {
    app.add_systems(VehicleUpdate, (prepare, wreck).chain().after(vehicles::control).run_if(in_state(AppState::Playing)));
    // (the hook's system only with the hook: a run without it keeps the schedule it had, #240)
    if std::env::var("BF_TEST_VEHICLE_DAMAGE").is_ok() {
        app.add_systems(VehicleUpdate, strike.before(vehicles::control).run_if(in_state(AppState::Playing)));
    }
}

/// BF_TEST_VEHICLE_DAMAGE's entries (`Strike`) from its text: each `<s>,<amount>[,<type>[,<hummer>]]`, entries
/// separated by `;`, in time order. One that doesn't read is said and left out.
fn parse_strikes(v: &str) -> Vec<Strike> {
    let mut out: Vec<Strike> = v.split(';').map(str::trim).filter(|e| !e.is_empty()).filter_map(|e| {
        let parts: Vec<&str> = e.split(',').map(str::trim).collect();
        let num = |i: usize| parts.get(i).and_then(|x| x.parse::<f32>().ok()).filter(|f| f.is_finite());
        let (Some(at), Some(amount)) = (num(0), num(1)) else {
            eprintln!("BF_TEST_VEHICLE_DAMAGE: {e:?} isn't <s>,<amount>[,<type>[,<hummer>]]: left out");
            return None;
        };
        let damage_type = match parts.get(2).filter(|x| !x.is_empty()) {
            Some(x) => match x.parse::<i64>() {
                Ok(t) => t,
                Err(_) => {
                    eprintln!("BF_TEST_VEHICLE_DAMAGE: {e:?}: the damage type {x:?} isn't a number: left out");
                    return None;
                }
            },
            None => 1,
        };
        let hummer = parts.get(3).filter(|x| !x.is_empty()).and_then(|x| match x.strip_prefix("h_") {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => Some(h(x)),
        });
        Some(Strike { at, amount, damage_type, hummer })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// The points a wreck rests on, from its collision (its own frame): the vertices within `LOW_BAND` of the lowest, the lowest
/// one of each `LOW_CELL` square across the ground, in a fixed order.
fn low_points(collision: &[([Vec3; 3], u8)]) -> Vec<Vec3> {
    let lowest = collision.iter().flat_map(|(t, _)| t.iter()).map(|v| v.y).fold(f32::MAX, f32::min);
    let mut cells: HashMap<(i32, i32), Vec3> = HashMap::new();
    for v in collision.iter().flat_map(|(t, _)| t.iter()).filter(|v| v.y <= lowest + LOW_BAND) {
        let key = ((v.x / LOW_CELL).floor() as i32, (v.z / LOW_CELL).floor() as i32);
        let at = cells.entry(key).or_insert(*v);
        if v.y < at.y {
            *at = *v;
        }
    }
    let mut out: Vec<Vec3> = cells.into_values().collect();
    out.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
    out
}

/// How far the wreck at `pose` is dropped to rest on the floor: the least gap between each of its resting points (`low`, its own
/// frame, put in the world by `pose`) and the floor under it (`floor`, given the point: the floor's height at its x and z no
/// higher than `FLOOR_RISE` above it), 0 when it already touches or sinks into it (never raised: the level's own wrecks sit 4 cm
/// in), and at most `MAX_DROP`. Points with no floor under them are left out; with none at all, 0.
fn settle(pose: Mat4, low: &[Vec3], mut floor: impl FnMut(Vec3) -> Option<f32>) -> f32 {
    low.iter().filter_map(|&p| {
        let p = pose.transform_point3(p);
        floor(p).map(|y| p.y - y)
    }).fold(None, |least: Option<f32>, gap| Some(least.map_or(gap, |l| l.min(gap)))).map_or(0.0, |gap| gap.clamp(0.0, MAX_DROP))
}

/// The map's hummers, its wreck's model and the effects' render pipelines, once the level, its arena and the scenery's list are up:
/// finds the hummers (every placement of type `HUMMER` that has hit points), then builds the wreck's model from the map's
/// own types if it has the wreck's (`Model::Ready`), else starts reading `WRECK_ARCHIVE` on a thread (`Model::Loading`) and
/// builds it when it arrives (`Model::Failed` if it can't be had, said once). The death effect's ALE effects are
/// compiled and drawn once far below the ground (`ale_fx::warm_up`) so their pipelines are ready when a hummer blows,
/// as the barrels' are (play_scenery.rs `prepare_debris`).
#[allow(clippy::too_many_arguments)]
fn prepare(mut commands: Commands, mut states: Query<&mut Wrecks>, scenery: Res<Scenery>, mut game: ResMut<GameData>, map: Res<MapLevel>,
           lamps: Option<Res<LevelLamps>>, mut meshes: ResMut<Assets<Mesh>>, mut level_materials: ResMut<Assets<LevelMaterial>>, mut images: ResMut<Assets<Image>>,
           mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, mut materials: ResMut<Assets<StandardMaterial>>, player: Res<Player>) {
    // (the map's state: made at its first frame, the commands applied before `wreck` runs)
    let Ok(mut wrecks) = states.single_mut() else {
        commands.spawn((Wrecks::default(), Name::new("hummer wrecks")));
        return;
    };
    let (Some(level), Some(arena), Some(lamps)) = (map.0.as_ref(), world::arena(), lamps) else { return };
    if !scenery.is_ready() {
        return;
    }
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let w = &mut *wrecks;
    if w.hummers.is_none() {
        let found: Vec<Hummer> = level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER)
            .filter_map(|(i, o)| arena.breakable(i).map(|b| Hummer { object: i as u32, name: o.name, breakable: b, stage: Stage::Whole })).collect();
        if log {
            println!("wrecks: {} hummers with hit points on this map", found.len());
        }
        if !found.is_empty() {
            // the death effect and what warms it up
            game.0.effect_type_defs.entry(explosion_type()).or_insert_with(explosion);
            if let Some(ale) = ale.as_deref_mut() {
                for &e in &explosion().effects {
                    if let Some(c) = ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, e) {
                        bf_viewer::ale_fx::warm_up(&mut commands, ale, &c);
                    }
                }
            }
        }
        w.hummers = Some(found);
    }
    if w.hummers.as_ref().is_none_or(|h| h.is_empty()) {
        return;
    }
    let lamps = Lamps { lamps: lamps.0.clone(), ..default() };
    match &mut w.model {
        Model::Unasked => {
            match wreck_archetype(&game.0) {
                Some(arch) => {
                    let t = Instant::now();
                    let built = build(&mut game.0, arch, &mut meshes, &mut level_materials, &mut images, &lamps, &mut w.cache, "the game's loaded types".to_string());
                    if log {
                        println!("wrecks: the wreck (archetype h_{arch:08x}) is built from the game's loaded types (the map's own, else the default level's): {} meshes, {} collision triangles, {} resting points, in {:.0} ms",
                                 built.parts.len(), built.collision.len(), built.low.len(), t.elapsed().as_secs_f32() * 1000.0);
                    }
                    w.model = Model::Ready(built);
                }
                None => {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let base = game.0.scenery_base();
                    std::thread::spawn(move || {
                        let mut g = base;
                        let _ = tx.send(g.load_scenery(&data_dir(), WRECK_ARCHIVE).map(|_| g));
                    });
                    if log {
                        println!("wrecks: no wreck model is loaded: reading {WRECK_ARCHIVE}'s on a thread");
                    }
                    w.model = Model::Loading(Mutex::new(rx));
                }
            }
        }
        Model::Loading(rx) => {
            let got = match rx.lock().ok().map(|r| r.try_recv()) {
                Some(Ok(g)) => Some(g),
                Some(Err(std::sync::mpsc::TryRecvError::Empty)) => None,
                // (a thread that ended with nothing, or a lock gone bad: nothing to wait for)
                _ => Some(Err("its reader stopped".to_string())),
            };
            if let Some(got) = got {
                let t = Instant::now();
                w.model = match got {
                    Ok(mut g) => match wreck_archetype(&g) {
                        Some(arch) => {
                            let built = build(&mut g, arch, &mut meshes, &mut level_materials, &mut images, &lamps, &mut w.cache, WRECK_ARCHIVE.to_string());
                            if log {
                                println!("t {:.2}: wrecks: the wreck (archetype h_{arch:08x}) is built from {WRECK_ARCHIVE}: {} meshes, {} collision triangles, {} resting points, in {:.0} ms",
                                         player.sim_time, built.parts.len(), built.collision.len(), built.low.len(), t.elapsed().as_secs_f32() * 1000.0);
                            }
                            Model::Ready(built)
                        }
                        None => {
                            eprintln!("wrecks: {WRECK_ARCHIVE} has no model for h_{WRECK:08x}: a hummer that dies keeps its own model");
                            Model::Failed
                        }
                    },
                    Err(e) => {
                        eprintln!("wrecks: couldn't read {WRECK_ARCHIVE} for the wreck's model ({e}): a hummer that dies keeps its own model");
                        Model::Failed
                    }
                };
            }
        }
        Model::Ready(_) | Model::Failed => {}
    }
}

/// The wreck's archetype in `game`, if it has the model: the type's own entry (`Game::object_meshes`, the archetype the type's
/// `mesh-name` names) else the type's hash itself, for a game read by `load_scenery`, which reads no object types (the wreck's
/// archetype is keyed by the type's name: BF_PART_DUMP=fc0ef12e lists its parts on every map that has the model). None when
/// the archetype won't load.
fn wreck_archetype(game: &Game) -> Option<u32> {
    let arch = game.object_meshes.get(&WRECK).copied().unwrap_or(WRECK);
    bf_viewer::bf::weapon::WeaponModel::load(game, arch).is_ok().then_some(arch)
}

/// The wreck of archetype `arch` of `game` built as a level draws its objects (`object_parts`) with its collision
/// (`arena::physics_tris`) and its resting points (`low_points`).
fn build(game: &mut Game, arch: u32, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>, lamps: &Lamps,
         cache: &mut HashMap<u32, Handle<LevelMaterial>>, archive: String) -> Built {
    let parts = object_parts(game, arch, meshes, materials, images, lamps, cache);
    let collision: Vec<([Vec3; 3], u8)> = bf_viewer::arena::physics_tris(game, arch).into_iter().map(|(t, _, m)| (t, m)).collect();
    let low = low_points(&collision);
    Built { parts, collision, low, archive }
}

/// Test hook BF_TEST_VEHICLE_DAMAGE (see the module notes): the entries that are due deal their damage to a hummer through the
/// object's own damage (`Scenery::hurt_now`: its factor for the type, its hit points, its death), dealt by nobody. Runs
/// before the ride's `control`, so a ride the hit ends is ended in the same frame. A hummer that is already dead, or none on
/// the map, is said and the entry spent.
fn strike(mut states: Query<&mut Wrecks>, mut scenery: ResMut<Scenery>, game: Res<GameData>, player: Res<Player>, ctl: Res<VehicleControl>, map: Res<MapLevel>) {
    let Ok(mut wrecks) = states.single_mut() else { return };
    let w = &mut *wrecks;
    let strikes = w.strikes.get_or_insert_with(|| parse_strikes(&std::env::var("BF_TEST_VEHICLE_DAMAGE").unwrap_or_default()));
    let (Some(level), Some(arena)) = (map.0.as_ref(), world::arena()) else { return };
    if !scenery.is_ready() {
        return;
    }
    let now = player.sim_time;
    while let Some(s) = strikes.get(w.struck).filter(|s| now >= s.at - 1e-3).cloned() {
        w.struck += 1;
        // the hummers of the map that have hit points, as `prepare` finds them
        let hummers: Vec<(u32, u32, usize)> = level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER)
            .filter_map(|(i, o)| arena.breakable(i).map(|b| (i as u32, o.name, b))).collect();
        let place = |object: u32| arena.moving_place(object).unwrap_or(level.objects[object as usize].transform).w_axis.truncate();
        let target = match (s.hummer, ctl.riding()) {
            (Some(n), _) => hummers.iter().find(|x| x.1 == n),
            (None, Some(r)) => hummers.iter().find(|x| x.0 == r.object as u32),
            (None, None) => hummers.iter().filter(|x| !arena.is_dead(x.2) && !arena.is_gone(x.2)).min_by(|a, b| {
                let d = |x: &(u32, u32, usize)| Vec2::new(place(x.0).x - player.position.x, place(x.0).z - player.position.z).length();
                d(a).total_cmp(&d(b))
            }),
        };
        let Some(&(object, name, b)) = target else {
            println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: no hummer to hit on this map");
            continue;
        };
        if arena.is_dead(b) || arena.is_gone(b) {
            println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: {} is destroyed already: nothing", vehicles::name_of(name));
            continue;
        }
        let factor = game.0.object_types.get(&HUMMER).map_or(1.0, |t| t.factor(s.damage_type));
        let before = scenery.hit_points(b).unwrap_or(0.0);
        scenery.hurt_now(&game.0, b, s.amount, s.damage_type, now);
        let after = scenery.hit_points(b).unwrap_or(0.0);
        println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: {:.2} of type {} to {} (object {object}) x {factor} = {:.2}: {before:.2} -> {:.2} hit points{}",
                 s.amount, s.damage_type, vehicles::name_of(name), s.amount * factor, after.max(0.0), if arena.is_dead(b) { ", destroyed" } else { "" });
    }
}

/// A hummer that has died (`Arena::is_dead`, not broken or taken out): its blast and its rider's throw once, and its swap for the wreck
/// as soon as the wreck's model is ready (see the module notes). Runs after the ride's `control`, which has ended any
/// ride in it this frame and set the body down at a door.
///  1. The blast: `explosion`'s type started at the hummer's centre (its archetype's `<h_e99750a9>`, in its own frame, as the
///     scenery has it, play_scenery.rs `Breakable::centre`) by the game's rules for a spawned effect, its owner whoever killed the
///     hummer (`Scenery::killer`, as `break_scenery` hands its effects), the hummer's own record excepted.
///  2. The rider, if the ride that `control` just ended was in this hummer: hurt `THROWN_OUT` through the damage handler, pushed
///     away from the hummer.
///  3. The swap, the frame after the blast (the fireball is drawn with the wreck): the hummer's model despawned, its collision taken out of the arena, its record taken off the scenery's list
///     (`Scenery::take_off`) and marked gone (`Arena::set_gone`: what hangs on it goes), the wreck's model spawned where the hummer
///     is (`Arena::moving_place`, else where the level puts it) dropped to rest on the floor (`settle`), its collision put in
///     (`Arena::place`) at that pose, and a log line. A hummer whose wreck can't be had stays as it is.
#[allow(clippy::too_many_arguments)]
fn wreck(mut commands: Commands, mut states: Query<&mut Wrecks>, mut scenery: ResMut<Scenery>, game: Res<GameData>, map: Res<MapLevel>, mut player: ResMut<Player>,
         difficulty: Res<super::damage::Difficulty>, ctl: Res<VehicleControl>, mut spawns: ResMut<EffectSpawns>, mut level_materials: ResMut<Assets<LevelMaterial>>,
         roots: Query<(Entity, &LevelObject)>) {
    let Some(level) = map.0.as_ref() else { return };
    let Ok(mut wrecks) = states.single_mut() else { return };
    let w = &mut *wrecks;
    let (Some(hummers), model) = (w.hummers.as_mut(), &w.model) else { return };
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let now = player.sim_time;
    for hum in hummers.iter_mut().filter(|h| h.stage != Stage::Wrecked) {
        // (the arena is fetched for each: placing a wreck's collision replaces it with a copy)
        let Some(arena) = world::arena() else { return };
        let b = hum.breakable;
        if !arena.is_dead(b) || arena.is_broken(b) || arena.is_gone(b) {
            continue;
        }
        let o = &level.objects[hum.object as usize];
        let pose = arena.moving_place(hum.object).unwrap_or(o.transform);
        let name = vehicles::name_of(hum.name);
        if hum.stage == Stage::Whole {
            hum.stage = Stage::Blasted;
            let centre = pose.transform_point3(o.archetype.and_then(|a| game.0.archetype_centre(a)).unwrap_or(Vec3::ZERO));
            let (_, rotation, origin) = pose.to_scale_rotation_translation();
            let killer = scenery.killer(b);
            spawns.0.push(EffectSpawn { origin, rotation, source: Some(b), owner: killer, ..EffectSpawn::new(explosion_type(), centre) });
            // the rider: the ride `control` ended this frame was in this hummer
            let rider = ctl.session.as_ref().is_some_and(|s| s.vehicle.object as u32 == hum.object);
            if log {
                println!("t {now:.2}: {name} (object {}) is destroyed{}: its blast (h_{:08x}: {BLAST_AMOUNT} EXPLOSION a second for {BLAST_DURATION} s to {BLAST_RANGE} m, the fire and smoke) starts at {centre:.2}{}",
                         hum.object, killer.map_or(String::new(), |k| format!(" by {}", who_name(k, &game.0))), explosion_type(),
                         if rider { ", with the player in it" } else { "" });
            }
            if rider && !player.dead {
                let away = Vec3::new(player.position.x - centre.x, 0.0, player.position.z - centre.z).normalize_or(Vec3::X);
                let mut hit = super::damage::Hit::new(THROWN_OUT, "thrown out of a hummer", BLAST_DAMAGE_TYPE);
                if let Some(k) = killer {
                    hit = hit.source(k);
                }
                let amount = hit.land(&player, &game.0, &difficulty, now);
                let cause = chatter::Cause { by: killer, ..chatter::Cause::bare(BLAST_DAMAGE_TYPE) };
                let at = player.position;
                let before = player.health;
                hurt(&mut player, &game.0, amount, cause, away * 3.0 + Vec3::Y * 2.0, at, -1);
                if log {
                    println!("t {now:.2}: the player is thrown out of {name}: {THROWN_OUT} EXPLOSION x the step and factors = {amount:.1}, health {before:.1} -> {:.1} of {:.1}",
                             player.health, player.max_health);
                }
            }
            // (the swap waits for the next frame: `start_effects` makes the blast's effects at the start of that frame's `Update`, so the
            // fireball is drawn with the wreck and not a frame after it)
            continue;
        }
        // the swap, once the wreck's model is ready
        let built = match model {
            Model::Ready(b) => b,
            Model::Failed => {
                hum.stage = Stage::Wrecked;
                if log {
                    println!("t {now:.2}: {name} keeps its own model: no wreck to swap it for");
                }
                continue;
            }
            _ => continue,
        };
        hum.stage = Stage::Wrecked;
        // its model away, its record off the scenery's list, its collision out of the arena, what hangs on it gone
        for (e, lo) in &roots {
            if lo.0 == hum.object {
                commands.entity(e).despawn();
            }
        }
        scenery.take_off(b);
        arena.take_out(hum.object);
        arena.set_gone(b);
        // settled on the floor: its resting points dropped straight down on what is under them (the hummer's own collision is out)
        let drop = settle(pose, &built.low, |p| arena.floor_below(p.x, p.z, p.y + FLOOR_RISE, world::Body::Thing).map(|f| f.0));
        let settled = Mat4::from_translation(Vec3::NEG_Y * drop) * pose;
        let root = commands.spawn((Transform::from_matrix(settled), Visibility::default(), HummerWreck,
                                   Name::new(format!("{name} wreck")))).id();
        let indoor = &mut w.indoor;
        spawn_object_parts(&mut commands, &built.parts, root, |p| {
            if indoor_lit(o.light_usage, p.indoor) { indoor_material(&mut level_materials, indoor, &p.material) } else { p.material.clone() }
        });
        let (placed, number) = if built.collision.is_empty() { (None, None) } else {
            let (a, n) = world::Arena::place(&built.collision, settled, settled.w_axis.y);
            (Some(a), Some(n))
        };
        if log {
            println!("t {now:.2}: {name} is swapped for its wreck (from {}) at {:.2}, dropped {drop:.3} m to rest on the floor, {} collision triangles as arena object {}{}",
                     built.archive, settled.w_axis.truncate(), built.collision.len(), number.map_or("-".to_string(), |n| n.to_string()),
                     placed.map_or(" (the arena is gone)", |_| ""));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The effect type's numbers are the grav rider's record (h_0e8aaf9c in m09_a's objecttypes: 25, Type 10, push 1, 0 s, 1 s, 8 m,
    /// falloff 0; the shake's 0 s, 1 s, 8 m, falloff 0, 0.2 to 0.2; the sound h_065168c9 of 2.4613 s) and its ALE effects are the unused
    /// `exp-hummer-` pair then the burn's, all at the start: what `start_effects` reads is what the notes say.
    #[test]
    fn the_blast_is_the_grav_riders_record_with_the_hummers_effects() {
        let fx = explosion();
        let d = fx.damage[0];
        assert_eq!((d.amount, d.damage_type, d.push, d.delay, d.duration, d.range, d.falloff), (25.0, 10, 1.0, 0.0, 1.0, 8.0, 0));
        let k = fx.shakes[0];
        assert_eq!((k.start, k.duration, k.range, k.falloff, k.from, k.to), (0.0, 1.0, 8.0, 0, 0.2, 0.2));
        assert_eq!(fx.sounds, vec![(0x0651_68C9, 0.0, 2.4613, false)]);
        assert_eq!(&fx.effects[..2], &[h("exp-hummer-master"), h("exp-hummer-add")], "the unused hummer pair, by their names' hashes");
        assert_eq!((h("exp-hummer-master"), h("exp-hummer-add")), (0x085C_80AC, 0xEC17_4367));
        assert_eq!(fx.effects.len(), 2 + BURN.len());
        assert!(fx.starts.iter().all(|&s| s == 0.0) && fx.starts.len() == fx.effects.len() && fx.aligns.len() == fx.effects.len());
        assert_eq!((fx.light, fx.user), (0, 1.0), "no light effect (the grav rider has none), the user parameter every type has");
    }

    /// The hook reads `<s>,<amount>[,<type>[,<hummer>]]` entries in time order: the type defaults to 1 (BALLISTIC, as
    /// BF_TEST_HIT's), a hummer is a placement's name hashed or `h_` and eight hex digits, and an entry that doesn't read is left out.
    #[test]
    fn the_damage_hook_reads_its_entries() {
        let s = parse_strikes("5,50;2.5,100,10,fv_hummer_1; 3 , 20 , 7 , h_0000abcd ;x,1;4,5,gas");
        assert_eq!(s, vec![
            Strike { at: 2.5, amount: 100.0, damage_type: 10, hummer: Some(h("fv_hummer_1")) },
            Strike { at: 3.0, amount: 20.0, damage_type: 7, hummer: Some(0xabcd) },
            Strike { at: 5.0, amount: 50.0, damage_type: 1, hummer: None },
        ], "time order, defaults, names; the entry with no number and the one with a word for its type are left out");
        assert!(parse_strikes("").is_empty());
    }

    /// The wreck rests on the lowest points of its collision: the ones within `LOW_BAND` of the lowest, one a `LOW_CELL` square, the
    /// lowest of its square, and not the roof's.
    #[test]
    fn the_wreck_rests_on_its_lowest_points() {
        let tri = |a: Vec3, b: Vec3, c: Vec3| ([a, b, c], 0u8);
        let collision = vec![
            tri(Vec3::new(-1.0, -0.04, -2.0), Vec3::new(1.0, 0.1, -2.0), Vec3::new(1.0, 1.1, 2.0)),
            tri(Vec3::new(-1.0, 0.2, 2.0), Vec3::new(-0.9, 0.05, 2.1), Vec3::new(0.0, 2.4, 0.0)),
        ];
        let low = low_points(&collision);
        assert!(low.iter().all(|p| p.y <= -0.04 + LOW_BAND), "{low:?}");
        assert!(low.contains(&Vec3::new(-1.0, -0.04, -2.0)) && low.contains(&Vec3::new(1.0, 0.1, -2.0)));
        assert!(!low.iter().any(|p| p.y > 1.0), "the roof isn't a resting point");
        // (two vertices in one cell: the lower is the one kept)
        let cell = |p: &Vec3| ((p.x / LOW_CELL).floor() as i32, (p.z / LOW_CELL).floor() as i32);
        let mut cells: Vec<_> = low.iter().map(cell).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), low.len(), "one point a cell");
        assert!(low.windows(2).all(|w| (w[0].x, w[0].z) <= (w[1].x, w[1].z)), "in a fixed order");
    }

    /// Settling drops the wreck by the least gap between a resting point and the floor under it, never raises it (a corner sunk in the
    /// ground leaves it where it is), leaves out points with no floor, and falls no farther than `MAX_DROP`.
    #[test]
    fn a_wreck_settles_by_the_least_gap_and_is_never_raised() {
        let low = [Vec3::new(0.0, 0.5, 0.0), Vec3::new(2.0, 0.3, 0.0)];
        let flat = |_: Vec3| Some(0.0);
        assert!((settle(Mat4::IDENTITY, &low, flat) - 0.3).abs() < 1e-6, "dropped until the lower point touches");
        assert_eq!(settle(Mat4::IDENTITY, &low, |p: Vec3| Some(if p.x > 1.0 { 0.4 } else { 0.0 })), 0.0, "a point 0.1 m in the ground: not raised");
        assert!((settle(Mat4::from_translation(Vec3::Y * 10.0), &low, flat) - 10.3).abs() < 1e-4, "a wreck in the air falls to the floor");
        assert_eq!(settle(Mat4::from_translation(Vec3::Y * 100.0), &low, flat), MAX_DROP, "capped");
        assert_eq!(settle(Mat4::IDENTITY, &low, |_| None), 0.0, "no floor under any point: stays");
        assert!((settle(Mat4::IDENTITY, &low, |p: Vec3| (p.x < 1.0).then_some(0.0)) - 0.5).abs() < 1e-6, "the point with no floor is left out");
    }

    /// The wreck's type and archive are what the notes say: the type's hash is the wreck's, and the other archive is one of the
    /// game's levels.
    #[test]
    fn the_wreck_is_the_burnt_hummers_type() {
        assert_eq!(WRECK, 0xFC0E_F12E);
        assert_ne!(WRECK, HUMMER);
        assert_eq!(WRECK_ARCHIVE, "mp6");
    }
}
