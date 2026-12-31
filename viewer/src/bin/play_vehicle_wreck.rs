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
//!    BF_SCENERY_LOG with its factor), but for a gun's rounds: **BALLISTIC, LASER and PARTICLE x0.25 from a round** (a shot, a bolt,
//!    a ray, the test hit or this module's hook; not a blast or an effect's area, so the Energy grenade's PARTICLE blast stays x1), the
//!    demo's own (#677, the product owner's decisions of 2026-12-11; the game's type lists none of them, so x1): `HUMMER_ROUNDS`,
//!    `damage_factor`.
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
//!    damage areas). Its owner is whoever killed the hummer, as a break's effects are handed their killer (FUN_00156300). It
//!    stands up in the world on the hummer's heading, as the fire does (#807's review: ALE plays an effect in its own frame, and,
//!    turned with a hummer that died on its side or its roof, its shock ring stood up like a wall).
//!  - **The burn** (`burn`, `BURN`): a short fire and its smoke on the wreck, from the game's own ALE
//!    effects `fire_short` and `fsmoke` (nothing in the hummer's data says which; chosen by looking). An effect type of its own,
//!    started when the wreck is put in, at the wreck's place after it has settled, so that a wreck that fell burns where it
//!    lies and not where it died: since #807, where its body came to rest after its throw (the fire waits for the rest: the
//!    effects are placed once, where they start, and don't follow a moving wreck). It stands up in the world, turned only to the
//!    wreck's heading (`fire_place`: ALE plays an effect's particles in the effect's own frame, and a fire turned with its wreck went
//!    into the ground under one on its roof), and starts in the open cab, at the hummer's centre, on a wreck within 45 degrees of
//!    upright (#559's place), else on its upper side as it lies: the top of its box over that centre.
//!  - **The throw** (#807, `wreck`, play_driving.rs `Car::wreck`): the hummer's own body, its car, goes on as its wreck's, with no
//!    wheels: it keeps the speed and spin it died with, the blast kicks it (`kick`: pushed up at `KICK_UP` under a point of its floor's
//!    rim drawn from the game's random, seeded from the hummer and the time, so it rocks up on an edge or goes over), and it slides
//!    (`WRECK_FRICTION`) and rolls on the world's faces until it rests (`Car::settle`) or `REST_CAP` is up. While it moves, its collision
//!    is the hummer's, moved with it (play_driving.rs `drive`, as a driven hummer's), and its hull hits the characters and breakables it
//!    runs into as a driven hummer's does (play_vehicle_impacts.rs, #557), but for the driver its destruction put out, whom it pushes
//!    aside (`WreckBody::spares`); the AI steps out of its way (#558). A hummer Reloaded can't move (no wheels, or a collision
//!    Reloaded's arena won't move: play_driving.rs `Driving::refused`) isn't thrown: its wreck is put in where it stands, as #559's
//!    was. One destroyed while it is being righted (#635) turns on to where it lands first, and isn't kicked.
//!  - **The swap** (`wreck`): the hummer is hidden and the wreck type's model drawn on its body the frame after the death (the
//!    blast's first frame), at its place and heading, following the body while it slides and rolls; when the body rests, the
//!    hummer's collision is taken out of the arena and the wreck's collision (the wreck's own, from `arena::physics_tris`) put in
//!    under an object number of its own (`Arena::place`, as the test tools' scenery is), **on the ground**: as its body lies, if that
//!    came to rest (#807: it is on the ground already, its balls over the wreck's own floor, roof and doors); else, one let go at
//!    `REST_CAP` or a hummer that couldn't be thrown, settled: dropped straight down until the lowest points of its collision, as it
//!    lies (`low_points`: the lowest after its pose, so a wreck on its roof rests on the roof), rest on the floor below them (`settle`),
//!    never raised; one more than `MAX_DROP` above its floor stays where it is. Lit as the hummer was (`light_usage`: sdm_e10's
//!    hangar hummer is lit by the indoor pair, `indoor_material`).
//!  - **Where the wreck's model comes from**: the game's loaded types (`wreck_archetype`): the map's own
//!    when its archive has the wreck (e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and
//!    sdm_m03 do; m03_c, m08_a, m08_b and mp8, which place hummers, don't), else the default level's,
//!    e01's, which every run loads after the map's own (`load_default_level`, play.rs), so in the demo
//!    every map has it. Only if no model is loaded (BF_LEVEL names a default level without it, on a map
//!    without it) it is read from mp6's archive (the smallest that has it) on a thread, as the scenery
//!    menu reads a piece (`Game::load_scenery`, play_testscenery.rs, #185), started when the map starts.
//!    A hummer that dies before it is read blasts at once and is swapped when it is ready.
//!  - **The occupant** (`wreck`, with play_vehicles.rs `control`): the ride ends when the hummer is
//!    destroyed (`End::Wrecked`, #554), the body set down at a door (the driver's side first) on clear ground beyond what the
//!    wreck reaches, its doors hanging out past the hummer's hull (`Vehicle::exit_wrecked`: x -2.41 to 2.27 against the hull's
//!    -1.72 to 1.73; on the water where a hummer wrecked in a liquid has no dry ground to put the body on, #650), the camera back on it on foot
//!    (`leave`); it is put out
//!    **alive and unhurt** (#649, the product owner's decision: the driver takes no damage while inside the hummer, `vehicles::safe_inside`;
//!    #559's first build hurt it 15 and let the blast do the rest, 40 of Tex's 115). The blast's area, which starts the next frame
//!    and would reach it at its door, leaves it alone (`EffectSpawn::spares`); every other hit on it counts once it is out.
//!    **There is no knock-back**: the "throw" is the set-down at the door, and the wreck's body, thrown on past it, pushes the driver
//!    aside without hurting him (#807, play_vehicle_impacts.rs `run_over`). **Riders** (#561, play_vehicle_riders.rs `all_out`) are put
//!    out beyond the wreck's reach the same way, after the player, and are not spared the blast (the product owner's call: only the
//!    driver is safe); with the player riding in another seat the one spared is the AI at the wheel, whose body stays parked beside it.
//!    Anyone else the wreck's collision overlaps when it is put in is set down beyond its doors too: the body itself when it
//!    isn't in the ride and every character in `Squad`, which holds the squad's members **and the map's own characters, the enemies
//!    and the NPCs among them**, each moved the same way (`clear_the_doors`). A character is overlapped where its body's axis, feet to
//!    head, comes within a body's radius of one of the wreck's triangles (`body_gap`): only the two door fins hang out past the hull's
//!    box, so the box (`Vehicle::near_wreck`) is just the first test, and a character beside the wreck that its collision doesn't
//!    touch stays where it is. The move keeps the character's facing and, for the controlled body, its camera's yaw (`set_down`: the
//!    teleport it is made with would turn the view to the body's facing); each one's new place counts for those that come after it.
//!  - **A hummer the map editor puts down** (#662, play_placed_vehicles.rs) is one of the map's hummers from the frame it is made
//!    (`placed_hummers`, from the list of usables): it blasts, burns and is swapped as a level's is, its wreck lit by its light-usage
//!    (`placed_vehicles::LIGHT_USAGE`), on a map with no level (the flat floor, CREATE LEVEL's maps) by no lights (`lamps_of(None)`).
//!    Its root is found by its arena number (`driving::Roots`: `InArena`, where a level's has `LevelObject`) and goes with the swap,
//!    and the editor's listing of it then says it is gone (play_editor.rs `track`); a map file still saves it where it was put.
//!  - **Not done**: a hummer's cargo (the barrels and cans on sdm_m03's and mp8's beds) is carried by its wreck's body as by the
//!    driven hummer (play_driving.rs `Car::board`), over too if the wreck goes over, and left where the body rests (it is set off by
//!    the blast if it explodes), a wreck is not itself damaged or destroyed again nor pushed again once it rests, no part of it flies
//!    off, no fire
//!    is kept on it past the burn effects' own lengths (`fire_short` about 12 s, `fsmoke` about 16 s,
//!    their compiled estimates), and a hummer that is taken away (a destroyer-trigger, the editor's deletion) is not swapped, only
//!    one that dies.
//!
//! Where it runs: in the ride's schedule (`vehicles::VehicleUpdate`), the hooks before `control`
//! (so a ride ends the frame the hummer dies, with its exit worked out while the hummer's collision
//! is still there) and the swap after it and after the drive (play_driving.rs `drive` and `pose_wheels`: `wreck` reads the body the
//! drive has just stepped), and after the impacts' `run_over` as it happens, with no edge to it: the drive names the driver the
//! wreck's body spares before `run_over` runs, in the frame of the death (play_driving.rs `become_wreck`), and the only cars `wreck`
//! names him on with the kick are ones the drive didn't make its wreck's body (never driven, asleep, or landing from a righting,
//! `Driving::make_wreck`), which `run_over` passes over in that frame (play_vehicle_impacts.rs).
//! The ride's checks come in `decide`'s order: the body gone, **the hummer gone**,
//! a turret taken, the body dead, then the hummer destroyed (`End::Wrecked`), then A. So a hummer that is gone, or a body that is
//! dead, the frame the hummer is destroyed ends the ride as those, not as a wreck (and nobody is spared its blast: `wreck` asks
//! what ended the ride). No system is added to `Update`.
//!
//! Test hooks: `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>[,<damage type>[,<hummer>]][;...]` deals `amount` of
//! the damage type (the numbers of the DTYPE_ enum: 1 BALLISTIC, the default, 2 BLADED, 3
//! BIOREACTIVE, 4 GAS, 5 FLAME, 6 PARTICLE, 7 SONIC, 8 LASER, 9 PSYCHIC, 10 EXPLOSION) at sim time `s` to the hummer the
//! player is riding, else the one named (`fv_hummer_0`, or `vehicle:0` for one the map editor put down, hashed, or `h_` and eight hex digits; a name that doesn't read is said
//! and its entry left out), else the nearest one to the body that still stands, as the object's own damage takes it (its factor
//! and hit points are logged: **printed always, with or without BF_VEHICLE_LOG**, as the other test hooks' lines are).
//! `BF_TEST_VEHICLE_ROLL=<s>,<degrees>[,<hummer>][;...]` turns a hummer (the same ways to name it) about its length through the middle of its
//! hull at sim time `s` and sets it down on the ground at the height its lowest corner was, to stage a death on its side (90) or its roof
//! (180). BF_VEHICLE_LOG logs each hummer's death, blast, occupant and swap.
//! BF_SCENERY_LOG logs every hit on the hummer with its factor, whoever dealt it.

use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::time::Instant;

use super::driving::{draws, Roots};
use super::effects::{EffectSpawn, EffectSpawns};
use super::scenery::Scenery;
use super::usables::Usables;
use super::vehicles::{self, End, Hull, Vehicle, VehicleControl, VehicleUpdate, HUMMER};
use super::*;
use bf_viewer::bf::character::{AreaDamage, EffectShake, EffectType};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::level::Level;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::level_scene::{indoor_lit, indoor_material, lamps_of, object_parts, spawn_object_parts, Lamps, LevelLamps, LevelMaterial, ObjectPart};

/// The burnt wreck's object type, h_fc0ef12e (its archetype has the same key: BF_PART_DUMP=fc0ef12e):
/// objecttypes' `<base name="h_fc0ef12e" object-type="2">` with 40 hit points, no factors and no
/// debris, in e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and sdm_m03.
pub(super) const WRECK: u32 = 0xFC0E_F12E;

/// The DTYPE_ enum's BALLISTIC (default.xbe 0x3bd9d0: 1), the damage type of the bullet guns' rounds (the Bower 20's, Flint's
/// L-Shot-50's, Hawk's Foley 356's) and of the test hit (play_scenery.rs `TEST_HIT_TYPE`).
const DTYPE_BALLISTIC: i64 = 1;
/// The DTYPE_ enum's LASER (default.xbe 0x3bd9d0: 8), the damage type of the laser guns' rounds (Tex's sdm_e10 rifle, the Confed
/// LZRs: #559's rifle run logged "x 1 (type 8)").
const DTYPE_LASER: i64 = 8;
/// The DTYPE_ enum's PARTICLE (default.xbe 0x3bd9d0: 6), the damage type of the particle guns' rounds (the Saryl-45's, on Particle
/// Ammo, h_fc0d262e) and of the Energy grenade's blast (h_f7d6b42e, radius 9), which `damage_factor` leaves at the type's x1: it is a
/// blast, not a round.
const DTYPE_PARTICLE: i64 = 6;

/// **The demo's own value, not the game's** (#677, the product owner's decisions of 2026-12-11: BALLISTIC first, then LASER and
/// PARTICLE added the same day, and rounds alone): the hummer takes a round's BALLISTIC, LASER and PARTICLE damage x0.25, a quarter of
/// what a gun's round deals. The game's `fv_hummer` lists no factor for any of them, so it takes rounds x1 (objecttypes, above), which let
/// a squad's and the bots' guns shoot a hummer to pieces in a few seconds. `damage_factor` puts this in place of the type's 1 for a
/// round only: a blast or an effect's area of those types (the Energy grenade's PARTICLE blast) takes the type's x1, as every other
/// blast takes the game's factor. The type's other factors (EXPLOSION x10, BLADED x0.25, SONIC x5, the zeros, and 1 for the rest:
/// POWERBLADE, FLAME, NORMAL) stay the game's.
pub(super) const HUMMER_ROUNDS: f32 = 0.25;

/// The factor an object of type `kind` takes damage of `damage_type` by: its type's own (`ObjectType::factor`, the combat target's
/// h_142be76f list that FUN_002232d0 multiplies a hit's value by; 1 for a type that isn't loaded or doesn't list it), except the
/// hummer's BALLISTIC, LASER and PARTICLE from a `round` (a shot, a bolt, a ray, the test hit, BF_TEST_VEHICLE_DAMAGE: play_scenery.rs
/// says which), which are the demo's `HUMMER_ROUNDS` (#677); a blast, an effect's area, a missile's direct strike or a crash is not a
/// round. Every hit on a breakable object (play_scenery.rs `damage`) and the hook's log (`strike`) read it.
pub(super) fn damage_factor(game: &Game, kind: u32, damage_type: i64, round: bool) -> f32 {
    if round && kind == HUMMER && matches!(damage_type, DTYPE_BALLISTIC | DTYPE_LASER | DTYPE_PARTICLE) {
        return HUMMER_ROUNDS;
    }
    game.object_types.get(&kind).map_or(1.0, |t| t.factor(damage_type))
}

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

/// How far above the lowest point of the wreck's collision a vertex still counts as one of the points it rests on
/// (m). **The demo's choice**, from the model: the chassis and the axle housings of the wreck are within a few decimetres of
/// each other (the collision's boxes: y -0.04 to 0.66 for its chassis), so the band takes the lowest of them and leaves the roof,
/// the doors and the cab's upper parts out.
const LOW_BAND: f32 = 0.3;
/// The cell (m) the resting points are thinned to: one a half metre square, the lowest of its vertices. **The demo's choice**:
/// the wreck's 284 collision triangles have some 850 vertices; a half metre keeps each corner of its 4.7 by 5.9 m footprint and
/// not the crowd of vertices at each.
const LOW_CELL: f32 = 0.5;
/// How far above a resting point the floor is looked for (m): ground that has come up past it (a slope under the wreck's sunk
/// corner, as the level's own wrecks sit 4 cm in) still counts as the floor there. **The demo's choice**: half a metre, the step a
/// character climbs (`STEP_UP`).
const FLOOR_RISE: f32 = 0.5;
/// The farthest a wreck is let fall to settle (m): a hummer driven off a ledge and shot on the way down lands, one with the floor
/// further than this below it stays where it died (`settle` gives it no drop). **The demo's choice**: ten times the hummer's
/// height, about the fall a hummer survives landing on a map's terraces, and so far that "where it died" is no wreck on the
/// ground that the player could see settle.
const MAX_DROP: f32 = 50.0;
/// How fast the blast throws the wreck up (m/s added to its speed, straight up), the least and the most, drawn evenly between them (#807,
/// `kick`; pushed under its floor's rim, play_driving.rs `Car::blast`): **Reloaded's own guess**, from the top of the ticket's 3 to 5 m/s to
/// a little past it, tuned on the hummer's wreck on flat ground (play_driving.rs's body, 32 points round the rim, every quarter m/s).
/// Standing, pushed at 4 to 4.25 m/s it rocks up 26 to 67 degrees on the edge across and falls back; at 4.5 to 5 m/s it goes past 90
/// degrees 10 to 24 times in 32 and rests on its side 7 to 11 times; at 5.5 m/s it goes over 26 times (23 onto its roof). At 13 m/s it
/// goes over 4 to 6 times in 32 at 4 to 4.25 m/s; at 4.5 to 5 m/s it goes past 90 degrees 13 to 26 times and rests over 5 to 7; at
/// 5.5 m/s it goes over 21 times. Drawn evenly in 4 to 5.5, a standing death hops and tips, past 90 degrees about one time in two and
/// resting on its side or roof one in four; one at speed slides on and tumbles, past 90 degrees three times in five, and rests over one
/// in four.
const KICK_UP: (f32, f32) = (4.0, 5.5);
/// The longest a wreck's body slides and rolls (s from the death) before its wreck is put in where it is (#807, `wreck`): **Reloaded's
/// own guess** (the ticket's 8 s), for a body that never stills (rocking on an edge, caught on a slope's faces); it rests by
/// play_driving.rs's own rule well before that (`Car::settle`: under 0.05 m/s and 0.05 rad/s for 0.5 s).
const REST_CAP: f32 = 8.0;

/// The effect type the demo registers for a hummer's death (`explosion`), by this name's hash. The
/// name is the demo's: the game has no such type.
const EXPLOSION_NAME: &str = "fv_hummer_explosion";
/// The effect type the demo registers for the fire on the wreck (`burn`), by this name's hash. The demo's name.
const BURN_NAME: &str = "fv_hummer_burn";

/// The type of the hummer's death effect (`explosion`), the key it is registered under.
fn explosion_type() -> u32 {
    h(EXPLOSION_NAME)
}

/// The type of the fire on the wreck (`burn`), the key it is registered under.
fn burn_type() -> u32 {
    h(BURN_NAME)
}

/// The hummer's death effect (see the module notes): `exp-hummer-master` and `exp-hummer-add` as its
/// ALE effects from its start; the grav rider's sound, damage area and shake. No
/// light effect (the grav rider's has none: the chopper's own has `light_explosion`, but the fireball
/// lit sdm_e10's hangar by itself). The fire is another type (`burn`), started on the wreck once it has settled.
fn explosion() -> EffectType {
    let effects = vec![EXP_HUMMER_MASTER, EXP_HUMMER_ADD];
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

/// The fire on the wreck (see the module notes): `BURN`'s ALE effects from its start, and no sound, damage or shake. Started when the wreck is put
/// in, at its place once settled (`wreck`).
fn burn() -> EffectType {
    let effects: Vec<u32> = BURN.iter().map(|n| h(n)).collect();
    EffectType { starts: vec![0.0; effects.len()], aligns: vec![0; effects.len()], effects, user: 1.0, max_life: f32::MAX, ..default() }
}

/// What a map's hummer has done since the map started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// standing (or damaged: its hit points are the scenery's)
    Whole,
    /// dead: its blast started (sparing its rider), its body thrown and sliding as its wreck's (#807, play_driving.rs `Car::wreck`), its
    /// model swapped for the wreck's the next frame (or when the wreck's model has been read: `Hummer::root`), its wreck not put in yet
    Blasted,
    /// the wreck is in its place, at rest, its collision static and its fire started
    Wrecked,
}

/// A hummer of the map: its arena object (its place in `Level::objects` for a level's; past them for one the map editor put down, #662),
/// its name, its breakable's number, where it was placed (its level placement's transform, or where the editor put it), its centre in
/// its own frame (its archetype's `<h_e99750a9>`: where its effects play), its light-usage (what its wreck is lit by) and what it has
/// done; once dead (#807), when it died, the character its blast spares, whether its wreck's body has been handed the blast's kick, and
/// the root of the wreck's drawn model once that has taken the hummer's place; once its wreck is put in, what that left on the map.
struct Hummer {
    object: u32,
    name: u32,
    breakable: usize,
    rest: Mat4,
    centre: Vec3,
    light_usage: u8,
    stage: Stage,
    died: f32,
    spared: Option<Who>,
    kicked: bool,
    root: Option<Entity>,
    /// what its wreck left on the map once it was put in (#800: a squad deathmatch's next round takes it away, `round_reset`): the
    /// wreck's collision's arena object (None without one, or where it kept its own model, `Model::Failed`), where its fire burns and the
    /// box it lies in, its corners in the world (#725: `fire_place`'s, None without one). The wreck's drawn root is `root`, there from the
    /// swap on (#807: while the wreck is thrown too)
    swapped: Option<(Option<u32>, Vec3, Option<[Vec3; 8]>)>,
}

/// The level's hummers that have hit points (every placement of type `HUMMER` with a breakable number), in its order: their records
/// from their placements, whole.
fn level_hummers(level: &Level, arena: &world::Arena, game: &Game) -> Vec<Hummer> {
    level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER).filter_map(|(i, o)| arena.breakable(i).map(|b| Hummer {
        object: i as u32, name: o.name, breakable: b, rest: o.transform, centre: o.archetype.and_then(|a| game.archetype_centre(a)).unwrap_or(Vec3::ZERO),
        light_usage: o.light_usage, stage: Stage::Whole, died: 0.0, spared: None, kicked: false, root: None, swapped: None,
    })).collect()
}

/// The hummers the map editor put down (#662, play_placed_vehicles.rs) that `known` doesn't have yet: the map's usable hummers
/// (`Usables::vehicles`) past those, each with a breakable number, whole; drawn by `placed_vehicles::LIGHT_USAGE` and centred on the
/// hummer's archetype's centre.
fn placed_hummers(usables: &Usables, known: &[Hummer], arena: &world::Arena, game: &Game) -> Vec<Hummer> {
    let centre = game.object_meshes.get(&HUMMER).and_then(|&a| game.archetype_centre(a)).unwrap_or(Vec3::ZERO);
    usables.vehicles().filter(|v| !known.iter().any(|k| k.object == v.object as u32)).filter_map(|v| arena.breakable(v.object).map(|b| Hummer {
        object: v.object as u32, name: v.name, breakable: b, rest: v.rest, centre, light_usage: super::placed_vehicles::LIGHT_USAGE, stage: Stage::Whole,
        died: 0.0, spared: None, kicked: false, root: None, swapped: None,
    })).collect()
}

/// Every hummer of the map that has hit points, as a hook looks for one (`roll`, `strike`): the level's (`level_hummers`), then those
/// the map editor put down (`placed_hummers`).
fn all_hummers(level: Option<&Level>, usables: Option<&Usables>, arena: &world::Arena, game: &Game) -> Vec<Hummer> {
    let mut out = level.map_or(vec![], |l| level_hummers(l, arena, game));
    if let Some(u) = usables {
        let placed = placed_hummers(u, &out, arena, game);
        out.extend(placed);
    }
    out
}

/// The wreck as it is drawn and collided, built once a map (`prepare`): its drawn parts and its collision triangles (the
/// wreck's own frame, with their materials), whose lowest points as the wreck stands are what it rests on (`low_points`).
struct Built {
    parts: Vec<ObjectPart>,
    collision: Vec<([Vec3; 3], u8)>,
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

/// One entry of BF_TEST_VEHICLE_ROLL: at sim time `at`, the hummer named (`None`: the ridden one, else the nearest that stands) is
/// turned `degrees` about its length (its local z, by the right-hand rule) through the middle of its hull.
#[derive(Clone, Debug, PartialEq)]
struct Roll {
    at: f32,
    degrees: f32,
    hummer: Option<u32>,
}

/// This map's hummers and their wrecks. A component of an entity of its own, which the first `prepare` of a map spawns, so
/// that it goes with the map (play.rs `end_play` despawns what a map made) and the next map starts with a new one: a system
/// in `OnEnter(Playing)` to start it over would reorder that schedule's other systems (captures.md, "When a build's capture
/// moves by a frame").
#[derive(Component, Default)]
pub(super) struct Wrecks {
    /// the map's hummers, found once its arena and scenery are up (`prepare`), and those the map editor puts down after (#662)
    hummers: Option<Vec<Hummer>>,
    /// the death effect and the burn are registered and warmed up (with the map's first hummer)
    effects: bool,
    /// the lights a map with no level draws the wreck by (`lamps_of(None)`, made once a map: the flat floor's and CREATE LEVEL's maps, #662)
    no_lights: Option<Lamps>,
    model: Model,
    /// the materials `object_parts` made, by id (its cache), and their indoor-lit copies
    cache: HashMap<u32, Handle<LevelMaterial>>,
    indoor: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
    /// the hooks' entries (read at the first frame) and how many have been dealt
    strikes: Option<Vec<Strike>>,
    struck: usize,
    rolls: Option<Vec<Roll>>,
    rolled: usize,
}

impl Wrecks {
    /// The arena's numbers of the wrecks that lie on the map (`Hummer::swapped`), each at rest where its hummer's body came to: no wall for a
    /// placed door's switch to hang on (#725, play_door_switches.rs `hang`), as the hummers aren't.
    pub(super) fn objects(&self) -> impl Iterator<Item = u32> + '_ {
        self.hummers.iter().flatten().filter_map(|h| h.swapped?.0)
    }

    /// The box each hummer's wreck at rest lies in, its corners in the world (`Hummer::swapped`): what a placed ramp finds of a wreck on it
    /// (#725, play_placed_doors.rs).
    pub(super) fn boxes(&self) -> impl Iterator<Item = [Vec3; 8]> + '_ {
        self.hummers.iter().flatten().filter_map(|h| h.swapped?.2)
    }
}

/// Marks a wreck's drawn root (the one that stands where a hummer's level object was), so a test or a later ticket can find
/// the wreck. Nothing reads it yet.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct HummerWreck;

/// The wreck's systems, in the ride's schedule (see the module notes): `prepare` then `wreck` after the ride's `control`, `wreck`
/// after the drive too (play_driving.rs `pose_wheels`, its last, after the sync point the drive's commands need already: `wreck`
/// reads the body `drive` has just stepped; #807's review, so that systems added to the schedule later can't put it before), and
/// with the hooks `roll` and `strike` before it. No edge to the impacts' `run_over`, which needs none: the drive names the driver the
/// wreck's body spares before `run_over` runs (play_driving.rs `become_wreck`). One was tried and dropped: a plain `.before(run_over)`
/// put a sync point of its own between `wreck` and `run_over`, and `before_ignore_deferred` pushed that sync point to after
/// `run_over` (Bevy carries an ignored edge's commands on to the next edge). It runs where it ran, after `run_over` and the AI's
/// `watch`, as the schedule dump shows. Nothing in `Update` or `OnEnter`: no other schedule's order moves.
pub fn plugin(app: &mut App) {
    app.add_systems(VehicleUpdate, (prepare, wreck.after(super::driving::pose_wheels)).chain().after(vehicles::control)
        .run_if(in_state(AppState::Playing)));
    // (the hooks' systems only with the hooks: a run without them keeps the schedule it had, #240)
    if std::env::var("BF_TEST_VEHICLE_ROLL").is_ok() {
        app.add_systems(VehicleUpdate, roll.before(vehicles::control).run_if(in_state(AppState::Playing)));
    }
    if std::env::var("BF_TEST_VEHICLE_DAMAGE").is_ok() {
        app.add_systems(VehicleUpdate, strike.before(vehicles::control).run_if(in_state(AppState::Playing)));
    }
}

/// A hummer as a hook names it: a placement's name (hashed) or `h_` and eight hex digits. None for hex that doesn't read.
fn hummer_named(x: &str) -> Option<u32> {
    match x.strip_prefix("h_") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => Some(h(x)),
    }
}

/// BF_TEST_VEHICLE_DAMAGE's entries (`Strike`) from its text: each `<s>,<amount>[,<type>[,<hummer>]]`, entries
/// separated by `;`, in time order. One that doesn't read (a time or an amount that isn't a number, a type that isn't, a hummer's `h_` name
/// whose hex digits aren't) is said and left out.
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
        let hummer = match parts.get(3).filter(|x| !x.is_empty()) {
            Some(x) => match hummer_named(x) {
                Some(n) => Some(n),
                None => {
                    eprintln!("BF_TEST_VEHICLE_DAMAGE: {e:?}: {x:?} isn't a placement's name or h_ and eight hex digits: left out");
                    return None;
                }
            },
            None => None,
        };
        Some(Strike { at, amount, damage_type, hummer })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// BF_TEST_VEHICLE_ROLL's entries (`Roll`) from its text: each `<s>,<degrees>[,<hummer>]`, entries separated by `;`, in time order. One that doesn't
/// read is said and left out.
fn parse_rolls(v: &str) -> Vec<Roll> {
    let mut out: Vec<Roll> = v.split(';').map(str::trim).filter(|e| !e.is_empty()).filter_map(|e| {
        let parts: Vec<&str> = e.split(',').map(str::trim).collect();
        let num = |i: usize| parts.get(i).and_then(|x| x.parse::<f32>().ok()).filter(|f| f.is_finite());
        let (Some(at), Some(degrees)) = (num(0), num(1)) else {
            eprintln!("BF_TEST_VEHICLE_ROLL: {e:?} isn't <s>,<degrees>[,<hummer>]: left out");
            return None;
        };
        let hummer = match parts.get(2).filter(|x| !x.is_empty()) {
            Some(x) => match hummer_named(x) {
                Some(n) => Some(n),
                None => {
                    eprintln!("BF_TEST_VEHICLE_ROLL: {e:?}: {x:?} isn't a placement's name or h_ and eight hex digits: left out");
                    return None;
                }
            },
            None => None,
        };
        Some(Roll { at, degrees, hummer })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// The points a wreck at `pose` rests on, from its collision (its own frame): its vertices as they stand, those within `LOW_BAND` of
/// the lowest of them, the lowest one of each `LOW_CELL` square across the ground, in a fixed order. In the world, as they stand: a
/// wreck on its roof rests on the roof's points, not on the wheel side's, which are then the highest.
fn low_points(collision: &[([Vec3; 3], u8)], pose: Mat4) -> Vec<Vec3> {
    let world: Vec<Vec3> = collision.iter().flat_map(|(t, _)| t.iter()).map(|v| pose.transform_point3(*v)).collect();
    let lowest = world.iter().map(|v| v.y).fold(f32::MAX, f32::min);
    let mut cells: HashMap<(i32, i32), Vec3> = HashMap::new();
    for v in world.iter().filter(|v| v.y <= lowest + LOW_BAND) {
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

/// How far the wreck is dropped to rest on the floor: the least gap between each of its resting points (`low`, in the world,
/// `low_points`) and the floor under it (`floor`, given the point: the floor's height at its x and z no higher than `FLOOR_RISE` above
/// it), 0 when it already touches or sinks into it (never raised: the level's own wrecks sit 4 cm in). Points with no floor under them are left
/// out; with none at all, 0; and a gap of more than `MAX_DROP` is no drop at all: the wreck stays where it died.
fn settle(low: &[Vec3], mut floor: impl FnMut(Vec3) -> Option<f32>) -> f32 {
    let gap = low.iter().filter_map(|&p| floor(p).map(|y| p.y - y)).fold(None, |least: Option<f32>, gap| Some(least.map_or(gap, |l| l.min(gap))));
    gap.filter(|&g| g <= MAX_DROP).map_or(0.0, |g| g.max(0.0))
}

/// The vertices of a collision's triangles, in their own frame and order: what the driving shapes a wreck's body from (#807,
/// `Driving::set_wreck_model`).
fn vertices(collision: &[([Vec3; 3], u8)]) -> Vec<Vec3> {
    collision.iter().flat_map(|(t, _)| t.iter().copied()).collect()
}

/// The blast's kick to the wreck's body of hummer `name` dying at sim time `now` (#807, `Driving::kick`, play_driving.rs `Car::blast`):
/// how fast it throws it up, drawn in `KICK_UP`, and where under its floor's rim it pushes, a share of the way round it (0..1) drawn evenly.
/// Drawn from the game's random, the LCG of 0x46cfd8 (`GameRandom::unit`, FUN_0022c940's [0, 1) fraction), in a value of its own seeded
/// from the placement's name and the time of the death, as each damaged hummer's cues seed theirs from the name (play_vehicle_damage.rs
/// `Hummer::random`, #663): a capture's death repeats its kick (#240), and no shot's draw from the game's own (`GameRandom` the resource)
/// is moved. The seed is stirred first (`GameRandom::stirred`, #807's review): put straight into the LCG, the seeds of deaths a frame
/// apart, which differ in their times' low bits, gave first states that difference times the LCG's multiplier apart, so the kicks of
/// neighbouring frames were tied to each other. **Reloaded's own**: the game destroys no hummer.
fn kick(name: u32, now: f32) -> (f32, f32) {
    let mut r = GameRandom(GameRandom(name ^ now.to_bits()).stirred());
    let up = KICK_UP.0 + (KICK_UP.1 - KICK_UP.0) * r.unit();
    (up, r.unit())
}

/// The box round a collision's triangles, in their own frame: where a wreck reaches (`Vehicle::wreck`). None for none.
fn hull_of(collision: &[([Vec3; 3], u8)]) -> Option<Hull> {
    Hull::of(collision.iter().flat_map(|(t, _)| t.iter().copied()))
}

/// Where the fire on a wreck lying at `pose` starts, how it is turned, and whether that is on its upper side (#807, `wreck`). Turned
/// only to the wreck's heading, standing up in the world (play_vehicle_righting.rs `upright`): ALE plays an effect's particles in the
/// effect's own frame (bf_viewer::ale_fx, the burn's `aligns` being 0), and #807's first build, which turned the fire with its wreck,
/// sent its flames and smoke into the ground under a wreck on its roof and out sideways from one on its side (#807's review). On a
/// wreck within 45 degrees of upright (play_vehicle_righting.rs `overturned`, its `OVERTURNED`) it starts at the hummer's centre
/// `centre` (its own frame), in the open cab, as #559's did; on one further over, on its upper side as it lies: where the vertical
/// through that centre comes into the wreck's box `shape` (its model's frame) from above (the chassis' underside on one on its roof,
/// a flank on one on its side). The box, not the collision's triangles: the wreck's collision is open over the cab and under its
/// middle, and a line down through the centre of one on its roof (sdm_e10, 174 and 176 degrees over) met nothing until the roof, on
/// the ground under it. The centre with no box. **Reloaded's own**: the game burns no wreck.
fn fire_place(pose: Mat4, centre: Vec3, shape: Option<Hull>) -> (Vec3, Quat, bool) {
    let (_, q, _) = pose.to_scale_rotation_translation();
    let turn = super::vehicle_righting::upright(q);
    let at = pose.transform_point3(centre);
    let Some(shape) = shape.filter(|_| super::vehicle_righting::overturned(pose)) else { return (at, turn, false) };
    // (looked for straight down from over its highest corner)
    let tris = box_tris(shape, pose);
    let from = Vec3::new(at.x, tris.iter().flatten().fold(at.y, |y, p| y.max(p.y)) + 1.0, at.z);
    match super::damage::ray_triangles(&tris, from, Vec3::NEG_Y, f32::MAX) {
        Some(t) => (from + Vec3::NEG_Y * t, turn, true),
        None => (at, turn, false),
    }
}

/// The twelve triangles of box `hull` (a model's frame) placed at `pose`: the wreck's box to `fire_place`.
fn box_tris(hull: Hull, pose: Mat4) -> Vec<[Vec3; 3]> {
    let c = hull.corners().map(|p| pose.transform_point3(p));
    // (each face's corners in turn round it, by `Hull::corners`' bits: x 1, y 2, z 4, set for the high side)
    [[0, 2, 6, 4], [1, 3, 7, 5], [0, 1, 5, 4], [2, 3, 7, 6], [0, 1, 3, 2], [4, 5, 7, 6]].into_iter()
        .flat_map(|[a, b, d, e]| [[c[a], c[b], c[d]], [c[a], c[d], c[e]]]).collect()
}

/// The box round the wreck's collision in `game`, if it has the wreck's model (`wreck_archetype`): what every hummer of the map reaches
/// when it is destroyed (`Vehicle::wreck`, measured when the map's usables are made, play_usables.rs). None without the model.
pub(super) fn footprint(game: &Game) -> Option<Hull> {
    let arch = wreck_archetype(game)?;
    hull_of(&bf_viewer::arena::physics_tris(game, arch).into_iter().map(|(t, _, m)| (t, m)).collect::<Vec<_>>())
}

/// The map's hummers, its wreck's model and the effects' render pipelines, once its arena and the scenery's list are up (and on a level,
/// its lights): finds the level's hummers (every placement of type `HUMMER` that has hit points), and each frame after those the map
/// editor puts down (#662, `placed_hummers`); with the first, builds the wreck's model from the map's own types if it has the wreck's
/// (`Model::Ready`), else starts reading `WRECK_ARCHIVE` on a thread (`Model::Loading`) and builds it when it arrives (`Model::Failed`
/// if it can't be had, said once). The death effect's ALE effects and the burn's are compiled and drawn once far below the ground
/// (`ale_fx::warm_up`) so their pipelines are ready when a hummer blows, as the barrels' are (play_scenery.rs `prepare_debris`). The
/// wreck is lit by the level's lights, or on a map with no level (the flat floor, CREATE LEVEL's) by none (`lamps_of(None)`). The built
/// wreck's collision is handed to the driving (`Driving::set_wreck_model`, #807): what a destroyed hummer's wreck's body is shaped from.
#[allow(clippy::too_many_arguments)]
fn prepare(mut commands: Commands, mut states: Query<&mut Wrecks>, scenery: Res<Scenery>, mut game: ResMut<GameData>, map: Res<MapLevel>,
           lamps: Option<Res<LevelLamps>>, mut meshes: ResMut<Assets<Mesh>>, mut level_materials: ResMut<Assets<LevelMaterial>>, mut images: ResMut<Assets<Image>>,
           mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, mut materials: ResMut<Assets<StandardMaterial>>, player: Res<Player>,
           usables: Option<Res<Usables>>, mut buffers: ResMut<Assets<ShaderStorageBuffer>>, mut driving: ResMut<super::driving::Driving>) {
    // (the map's state: made at its first frame, the commands applied before `wreck` runs)
    let Ok(mut wrecks) = states.single_mut() else {
        commands.spawn((Wrecks::default(), Name::new("hummer wrecks")));
        return;
    };
    let level = map.0.as_ref();
    let Some(arena) = world::arena() else { return };
    // (a level's lights; `LevelLamps` is left from the last level played on a map with no level, which takes none)
    let lamps = match level {
        Some(_) => match lamps {
            Some(l) => Some(l),
            None => return,
        },
        None => None,
    };
    if !scenery.is_ready() {
        return;
    }
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let w = &mut *wrecks;
    if w.hummers.is_none() {
        let found = level.map_or(vec![], |l| level_hummers(l, &arena, &game.0));
        if log && level.is_some() {
            println!("wrecks: {} hummers with hit points on this map", found.len());
        }
        w.hummers = Some(found);
    }
    // (those the map editor has put down since, #662)
    if let (Some(hummers), Some(u)) = (w.hummers.as_mut(), usables.as_deref()) {
        for hum in placed_hummers(u, hummers, &arena, &game.0) {
            if log {
                println!("t {:.2}: wrecks: {} (object {}, breakable {}), put down by the map editor, is one of the map's hummers", player.sim_time,
                         vehicles::name_of(hum.name), hum.object, hum.breakable);
            }
            hummers.push(hum);
        }
    }
    if w.hummers.as_ref().is_none_or(|h| h.is_empty()) {
        return;
    }
    if !w.effects {
        w.effects = true;
        // the death effect and the burn, and what warms them up
        game.0.effect_type_defs.entry(explosion_type()).or_insert_with(explosion);
        game.0.effect_type_defs.entry(burn_type()).or_insert_with(burn);
        if let Some(ale) = ale.as_deref_mut() {
            for &e in explosion().effects.iter().chain(&burn().effects) {
                if let Some(c) = ale.load_recorded_facing(&mut game.0, &mut images, &mut materials, e) {
                    bf_viewer::ale_fx::warm_up(&mut commands, ale, &c);
                }
            }
        }
    }
    let lamps = match lamps {
        Some(l) => Lamps { lamps: l.0.clone(), ..default() },
        None => w.no_lights.get_or_insert_with(|| lamps_of(None, &mut buffers)).clone(),
    };
    match &mut w.model {
        Model::Unasked => {
            match wreck_archetype(&game.0) {
                Some(arch) => {
                    let t = Instant::now();
                    let built = build(&mut game.0, arch, &mut meshes, &mut level_materials, &mut images, &lamps, &mut w.cache, "the game's loaded types".to_string());
                    if log {
                        println!("wrecks: the wreck (archetype h_{arch:08x}) is built from the game's loaded types (the map's own, else the default level's): {} meshes, {} collision triangles, in {:.0} ms",
                                 built.parts.len(), built.collision.len(), t.elapsed().as_secs_f32() * 1000.0);
                    }
                    driving.set_wreck_model(vertices(&built.collision));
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
                                println!("t {:.2}: wrecks: the wreck (archetype h_{arch:08x}) is built from {WRECK_ARCHIVE}: {} meshes, {} collision triangles, in {:.0} ms",
                                         player.sim_time, built.parts.len(), built.collision.len(), t.elapsed().as_secs_f32() * 1000.0);
                            }
                            driving.set_wreck_model(vertices(&built.collision));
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
/// (`arena::physics_tris`).
fn build(game: &mut Game, arch: u32, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>, lamps: &Lamps,
         cache: &mut HashMap<u32, Handle<LevelMaterial>>, archive: String) -> Built {
    let parts = object_parts(game, arch, meshes, materials, images, lamps, cache);
    let collision: Vec<([Vec3; 3], u8)> = bf_viewer::arena::physics_tris(game, arch).into_iter().map(|(t, _, m)| (t, m)).collect();
    Built { parts, collision, archive }
}

/// The hummer a hook's entry is for: the one it names (`named`, a placement's name: `fv_hummer_0`, or `vehicle:0` for one the map
/// editor put down), else the one the player is riding, else the nearest to the body (`body`, its hips) that still stands.
fn pick<'a>(hummers: &'a [Hummer], named: Option<u32>, ctl: &VehicleControl, arena: &world::Arena, body: Vec3) -> Option<&'a Hummer> {
    let place = |x: &Hummer| arena.moving_place(x.object).unwrap_or(x.rest).w_axis.truncate();
    match (named, ctl.riding()) {
        (Some(n), _) => hummers.iter().find(|x| x.name == n),
        (None, Some(r)) => hummers.iter().find(|x| x.object == r.object as u32),
        (None, None) => hummers.iter().filter(|x| !arena.is_dead(x.breakable) && !arena.is_gone(x.breakable)).min_by(|a, b| {
            let d = |x: &Hummer| Vec2::new(place(x).x - body.x, place(x).z - body.z).length();
            d(a).total_cmp(&d(b))
        }),
    }
}

/// The eight corners of a box.
fn corners(b: Hull) -> [Vec3; 8] {
    std::array::from_fn(|i| Vec3::new(if i & 1 == 0 { b.lo.x } else { b.hi.x }, if i & 2 == 0 { b.lo.y } else { b.hi.y }, if i & 4 == 0 { b.lo.z } else { b.hi.z }))
}

/// The pose a hummer's box `hull` has at `pose` after it is turned `degrees` about its own z axis through the middle of the box and set
/// down at the height its lowest corner had (the box on its side or its roof rests where it stood on its wheels): what
/// BF_TEST_VEHICLE_ROLL puts it at.
fn rolled(pose: Mat4, hull: Hull, degrees: f32) -> Mat4 {
    let c = (hull.lo + hull.hi) * 0.5;
    let turned = pose * Mat4::from_translation(c) * Mat4::from_rotation_z(degrees.to_radians()) * Mat4::from_translation(-c);
    let lowest = |m: Mat4| corners(hull).iter().map(|p| m.transform_point3(*p).y).fold(f32::MAX, f32::min);
    Mat4::from_translation(Vec3::Y * (lowest(pose) - lowest(turned))) * turned
}

/// Test hook BF_TEST_VEHICLE_ROLL (see the module notes): the entries that are due turn a hummer (`rolled`): its collision, model and scenery record
/// move together (`moving::move_placed`, as BF_TEST_MOVE_OBJECT's slide moves them, #553). Runs before the ride's `control`. A hummer that is
/// destroyed already, or none on the map, is said and the entry spent.
#[allow(clippy::too_many_arguments)]
fn roll(mut states: Query<&mut Wrecks>, mut scenery: ResMut<Scenery>, player: Res<Player>, ctl: Res<VehicleControl>, map: Res<MapLevel>,
        usables: Option<Res<Usables>>, roots: Roots, mut transforms: Query<&mut Transform>, game: Res<GameData>) {
    let Ok(mut wrecks) = states.single_mut() else { return };
    let w = &mut *wrecks;
    let rolls = w.rolls.get_or_insert_with(|| parse_rolls(&std::env::var("BF_TEST_VEHICLE_ROLL").unwrap_or_default()));
    let (Some(arena), Some(usables)) = (world::arena(), usables) else { return };
    if !scenery.is_ready() {
        return;
    }
    let now = player.sim_time;
    while let Some(r) = rolls.get(w.rolled).filter(|r| now >= r.at - 1e-3).cloned() {
        w.rolled += 1;
        let hummers = all_hummers(map.0.as_ref(), Some(&usables), &arena, &game.0);
        let Some(&Hummer { object, name, breakable: b, rest, .. }) = pick(&hummers, r.hummer, &ctl, &arena, player.position) else {
            println!("t {now:.2}: BF_TEST_VEHICLE_ROLL: no hummer to turn on this map");
            continue;
        };
        if arena.is_dead(b) || arena.is_gone(b) {
            println!("t {now:.2}: BF_TEST_VEHICLE_ROLL: {} is destroyed already: nothing", vehicles::name_of(name));
            continue;
        }
        let (Some(v), Ok(())) = (usables.vehicle(name), arena.movable(object, rest)) else {
            println!("t {now:.2}: BF_TEST_VEHICLE_ROLL: {} has no collision to turn: nothing", vehicles::name_of(name));
            continue;
        };
        let from = arena.moving_place(object).unwrap_or(rest);
        let to = rolled(from, v.hull, r.degrees);
        let root = super::driving::root_of(&roots, object);
        super::moving::move_placed(&arena, object, Transform::from_matrix(to), root, &mut transforms, &mut scenery);
        println!("t {now:.2}: BF_TEST_VEHICLE_ROLL: {} turned {:.0} degrees about its length: {:.2} to {:.2}", vehicles::name_of(name), r.degrees,
                 from.w_axis.truncate(), to.w_axis.truncate());
    }
}

/// Test hook BF_TEST_VEHICLE_DAMAGE (see the module notes): the entries that are due deal their damage to a hummer through the
/// object's own damage (`Scenery::hurt_now`: its factor for the type, its hit points, its death), dealt by nobody. Runs
/// before the ride's `control`, so a ride the hit ends is ended in the same frame. A hummer that is already dead, or none on
/// the map, is said and the entry spent.
#[allow(clippy::too_many_arguments)]
fn strike(mut states: Query<&mut Wrecks>, mut scenery: ResMut<Scenery>, game: Res<GameData>, player: Res<Player>, ctl: Res<VehicleControl>, map: Res<MapLevel>,
          usables: Option<Res<Usables>>) {
    let Ok(mut wrecks) = states.single_mut() else { return };
    let w = &mut *wrecks;
    let strikes = w.strikes.get_or_insert_with(|| parse_strikes(&std::env::var("BF_TEST_VEHICLE_DAMAGE").unwrap_or_default()));
    let Some(arena) = world::arena() else { return };
    if !scenery.is_ready() {
        return;
    }
    let now = player.sim_time;
    while let Some(s) = strikes.get(w.struck).filter(|s| now >= s.at - 1e-3).cloned() {
        w.struck += 1;
        let hummers = all_hummers(map.0.as_ref(), usables.as_deref(), &arena, &game.0);
        let Some(&Hummer { object, name, breakable: b, .. }) = pick(&hummers, s.hummer, &ctl, &arena, player.position) else {
            println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: no hummer to hit on this map");
            continue;
        };
        if arena.is_dead(b) || arena.is_gone(b) {
            println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: {} is destroyed already: nothing", vehicles::name_of(name));
            continue;
        }
        // (the hook's damage is a round's: #677's x0.25 applies to its BALLISTIC, LASER and PARTICLE)
        let factor = damage_factor(&game.0, HUMMER, s.damage_type, true);
        let before = scenery.hit_points(b).unwrap_or(0.0);
        scenery.hurt_now(&game.0, b, s.amount, s.damage_type, true, now);
        let after = scenery.hit_points(b).unwrap_or(0.0);
        println!("t {now:.2}: BF_TEST_VEHICLE_DAMAGE: {:.2} of type {} to {} (object {object}) x {factor} = {:.2}: {before:.2} -> {:.2} hit points{}",
                 s.amount, s.damage_type, vehicles::name_of(name), s.amount * factor, after.max(0.0), if arena.is_dead(b) { ", destroyed" } else { "" });
    }
}

/// How far apart the points sampled along a body's axis are (m), for `body_gap`: under its radius, so the spheres of that radius round
/// them cover its cylinder but for a sliver (radius 0.4 at 0.2 apart: 0.387 at the thinnest). The demo's own.
const BODY_SAMPLE: f32 = 0.2;

/// How near a body standing with its feet at `feet` comes to the wreck's collision `wreck` (its triangles, in the world): the least
/// distance from one of them to a point of the body's axis, from its feet to its head (`BODY_HEIGHT`), sampled every `BODY_SAMPLE`
/// (`ragdoll::closest_on_triangle`, either side of a triangle: the arena's walls are one-sided, which says nothing of whether a
/// body is in the way of a door's fin). The body's cylinder (`BODY_RADIUS`, the arena's for a character) overlaps the wreck where this
/// is less than that. `f32::MAX` for a wreck with no triangles.
fn body_gap(wreck: &[[Vec3; 3]], feet: Vec3) -> f32 {
    let samples = (BODY_HEIGHT / BODY_SAMPLE).ceil() as usize;
    (0..=samples)
        .map(|i| feet + Vec3::Y * (BODY_HEIGHT * i as f32 / samples as f32))
        .map(|p| wreck.iter().map(|&t| p.distance(ragdoll::closest_on_triangle(p, t))).fold(f32::MAX, f32::min))
        .fold(f32::MAX, f32::min)
}

/// What `clear_the_doors` made of one character that stood where the wreck's box reaches, for the log.
struct Near {
    /// the character's name (`who_name`)
    name: String,
    /// its feet before
    feet: Vec3,
    /// how near its body came to the wreck's collision (`body_gap`)
    gap: f32,
    /// where it was set down: only a character the collision overlaps (`gap` under `BODY_RADIUS`) is, and only where a spot beyond the
    /// doors has ground
    to: Option<Vec3>,
}

/// Sets `m` down on the ground at `to` as a ride's end sets a body down (`testtools::teleport`: no fall, no slide) with its facing,
/// its camera's yaw and whether its camera is cut kept: the character is moved, its view is not turned (the first build let the
/// teleport turn the camera to the body's facing: #559's review, round 3). Its parts' bodies in a liquid are forgotten (play_liquids.rs
/// `put_down`, #650): a character set down on the water beside a wrecked hummer's wreck is not drawn there from where it stood through the
/// surface, which splashed at the midpoint (the review of #650). A righted hummer's landing sets down who it lands on the same way
/// (#635, play_vehicle_righting.rs `clear_the_landing`). One lying limp, thrown out of a hummer (#668), is moved with its ragdoll
/// (play_vehicle_seated.rs `moved`): its place is its ragdoll's root, which would put it back under the hull the next frame.
pub(super) fn set_down(m: &mut Player, to: Vec3) {
    let (yaw, cam_yaw, cut) = (m.yaw, m.cam_yaw, m.rig.cut);
    let from = m.position + Vec3::Y * (GROUND + m.height);
    super::testtools::teleport(m, to, yaw);
    super::vehicle_seated::moved(m, to - from);
    super::liquids::put_down(m);
    m.cam_yaw = cam_yaw;
    m.rig.cut = cut;
}

/// Sets down beyond the wreck's doors every character its collision overlaps, the wreck being put in at `settled` (`wreck`: its
/// triangles in the world; `Vehicle::out_of_wreck` of hummer `v`): the controlled body (while it isn't in a ride's seat) and every
/// other character of the world, alive and present: `Squad` holds the squad's members and the map's own characters, the enemies and
/// the NPCs among them, and each is moved the same way. A character is overlapped where its body (`body_gap`) comes within
/// `BODY_RADIUS` of one of the triangles: the box round them (`Vehicle::near_wreck`) is only the first test, since all but two door
/// fins of it lie inside the hull's own. None is put onto a spot another stands on (the others' hips, each one's new place counting
/// once it has moved). Run before the wreck's collision is in the arena, so the line from the door to the spot isn't stopped by it.
/// The characters that stood within the box, each with how near it came and where it went.
fn clear_the_doors(v: &Vehicle, settled: Mat4, wreck: &[[Vec3; 3]], game: &Game, player: &mut Player, squad: &mut Squad) -> Vec<Near> {
    // (not one in a ride's seat: the driver parked, or a rider, #561, whose seat `vehicle_riders::seat` keeps)
    let present: Vec<&mut Player> = std::iter::once(player).chain(squad.0.iter_mut())
        .filter(|m| !m.absent && !m.dead && !super::vehicle_riders::aboard(m)).collect();
    let mut hips: Vec<Vec3> = present.iter().map(|m| m.position).collect();
    let mut found = vec![];
    for (i, m) in present.into_iter().enumerate() {
        let feet = Vec3::new(m.position.x, m.position.y + GROUND + m.height, m.position.z);
        if !v.near_wreck(settled, feet) {
            continue;
        }
        let gap = body_gap(wreck, feet);
        let others: Vec<Vec3> = hips.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p).collect();
        let to = if gap < BODY_RADIUS { v.out_of_wreck(settled, feet, &others) } else { None };
        if let Some(to) = to {
            set_down(m, to);
            hips[i] = m.position;
        }
        found.push(Near { name: who_name(m.who(), game), feet, gap, to });
    }
    found
}

/// Whether the player's ride was in hummer `object` as it was destroyed this frame: the ride `control` ended this frame was ended by its
/// destruction (`VehicleControl::ended`: `End::Wrecked` in it), or the ride still runs in it (see `wreck`, step 2). Its driver
/// (`VehicleControl::driver`) is the one its blast spares (#649), and its wreck's body too (#807, play_driving.rs `drive`).
pub(super) fn rides(ctl: &VehicleControl, object: u32) -> bool {
    ctl.ended().is_some_and(|(v, why)| why == End::Wrecked && v.object as u32 == object) || ctl.riding().is_some_and(|v| v.object as u32 == object)
}

/// How near an ALE effect's place must be to a wreck's fire point (m) to be its fire (`round_reset`): `start_effects` puts each of the
/// fire's effects at the point it was asked for, exactly; another effect started at the very same point is all but impossible.
const FIRE_MATCH: f32 = 1e-3;

/// A squad deathmatch's next round (#800, play_round_hummers.rs puts the map's hummers back, repaired): what each hummer's death left
/// undone. Every hummer is `Whole` again; one swapped for its wreck has the wreck's drawn root taken away (#807: one still thrown too,
/// from the swap on, `Hummer::root`), and one whose wreck was put in has the wreck's collision taken out of the arena
/// (`Arena::take_out`) and the fire on it put out (its ALE effects, which play_effects.rs `start_effects` put at the fire's point, taken
/// away with their particles, `ale_fx::TakenAway`, as the game takes an effect object's nodes out at once, FUN_0021c700 with AL 0). A
/// wreck's body still thrown at the cut (#807) is let go (play_driving.rs `Driving::let_go`): its car is the wreck's, with no wheels,
/// so the hummer is made a car again at its next drive (`first_drive`), as one never driven is; play_round_hummers.rs `put_back` puts its
/// collision back. Gives back the arena objects of the hummers whose own model the swap took away, for the caller to draw again.
/// Reloaded's own, as the wreck is.
pub(super) fn round_reset(ecs: &mut World) -> Vec<u32> {
    let (mut again, mut roots, mut fires, mut thrown) = (vec![], vec![], vec![], vec![]);
    let arena = world::arena();
    for mut w in ecs.query::<&mut Wrecks>().iter_mut(ecs) {
        for hum in w.hummers.iter_mut().flatten() {
            if let Some(r) = hum.root.take() {
                roots.push(r);
                again.push(hum.object);
            }
            if let Some((number, fire, _)) = hum.swapped.take() {
                if let (Some(n), Some(a)) = (number, arena.as_ref()) {
                    a.take_out(n);
                }
                fires.push(fire);
            }
            if hum.stage == Stage::Blasted {
                thrown.push(hum.object);
            }
            hum.stage = Stage::Whole;
            (hum.died, hum.spared, hum.kicked) = (0.0, None, false);
        }
    }
    if let Some(mut driving) = ecs.get_resource_mut::<super::driving::Driving>() {
        for object in thrown {
            driving.let_go(object);
        }
    }
    let burning: Vec<Entity> = ecs.query_filtered::<(Entity, &Transform), With<bf_viewer::ale_fx::AleEffect>>().iter(ecs)
        .filter(|(_, t)| fires.iter().any(|f| f.distance(t.translation) < FIRE_MATCH)).map(|(e, _)| e).collect();
    for e in roots {
        let _ = ecs.try_despawn(e);
    }
    for e in burning {
        if let Ok(mut fire) = ecs.get_entity_mut(e) {
            fire.insert(bf_viewer::ale_fx::TakenAway);
        }
    }
    again
}

/// A hummer that has died (`Arena::is_dead`, not broken or taken out): its blast (sparing its rider) once, its wreck's body thrown to slide
/// and roll (#807), its model swapped for the wreck's, and once its body rests its wreck put in where it lies (see the module notes). Runs
/// after the ride's `control`, which has ended any ride in it this frame and set the body down at a door beyond the wreck's reach, and
/// after the drive (play_driving.rs `drive`, which has made a destroyed hummer's car its wreck's body and stepped it, and `pose_wheels`;
/// `plugin` orders it so).
///  1. The blast: `explosion`'s type started at the hummer's centre (its archetype's `<h_e99750a9>`, in its own frame, as the
///     scenery has it, play_scenery.rs `Breakable::centre`), standing up in the world on the hummer's heading (play_vehicle_righting.rs
///     `upright`, as the fire, `fire_place`: #807's review, for a hummer that dies on its side or its roof), by the game's rules for a
///     spawned effect, its owner whoever killed the hummer (`Scenery::killer`, as `break_scenery` hands its effects), the hummer's own
///     record excepted.
///  2. The rider, if the ride that `control` just ended was ended by this hummer's destruction (`VehicleControl::ended`: `End::Wrecked` in
///     this hummer; not a hand-over, a turret or the body's death the same frame), or the ride is still running in this hummer
///     (`VehicleControl::riding`: only a guard, for a kill that comes after `control` in the frame, which none does now: #557's crash runs
///     before `control`; `control` would put the body out the next frame): spared the blast of step 1 (`EffectSpawn::spares`, #649)
///     and not hurt otherwise. The body stays where `control` set it down: nothing knocks it back. The one spared is the driver, the AI
///     at the wheel when the player rode in another seat (#561); the riders `control` put out with the player take the blast.
///  3. The throw (#807): its car, which `drive` made its wreck's body before stepping it this frame (one never driven, or at rest in a
///     frame with nothing else moving, is made so now: `Driving::make_wreck`), handed the blast's kick (`kick`: a push up under a point of
///     its floor's rim, play_driving.rs `Car::blast`) and the rider of step 2 to spare (`Driving::kick`: its hull pushes him aside unhurt,
///     play_vehicle_impacts.rs `run_over`; `drive` has named him already on a car it made so, before `run_over` ran, `become_wreck`); a
///     hummer destroyed while it was being righted (#635) is made so and handed them the frame its turn has played out to where it lands
///     (`Driving::flipping`; until then it hits nobody, `Car::hits`), unkicked, the blast being over by then. One with no car to be had
///     (no wheels, a collision that can't move) has no body: it is at rest from the start, as #559's wreck was.
///  4. The swap of the models, the frame after the blast (the fireball is drawn with the wreck) or once the wreck's model has been read:
///     the hummer's model despawned, its record taken off the scenery's list (`Scenery::take_off`) and marked gone (`Arena::set_gone`: what
///     hangs on it goes), the wreck's model spawned where the hummer is (`Arena::moving_place`, else where the level puts it; lit as the
///     hummer was, its light-usage's, or the map editor's switch's where it was switched indoors or outdoors, #705: play_editor_indoor.rs
///     `LitAs`) and put each frame after where its body is. The hummer's collision goes on with the body (`drive` moves it), so shots and
///     characters meet the sliding wreck.
///  5. The rest, once its body rests (`Driving::resting`: play_driving.rs `Car::settle`), or at once for one with no body, or after
///     `REST_CAP` for one that never stills: its body let go (`Driving::let_go`), the hummer's collision taken out of the arena, the wreck
///     put where it lies: as its body lies, for one that came to rest (on the ground already), else dropped onto the floor (`settle`, from
///     the wreck's lowest points as it stands), anyone its doors would stand on set down beyond them (`clear_the_doors`), its
///     collision put in (`Arena::place`) at that pose, the fire started on it (`burn`: standing up in the world, in its cab or on its
///     upper side, `fire_place`) and a log line. A hummer whose wreck can't be had keeps its own model, and burns where its body rests.
#[allow(clippy::too_many_arguments)]
pub(super) fn wreck(mut commands: Commands, mut states: Query<&mut Wrecks>, mut scenery: ResMut<Scenery>, game: Res<GameData>, mut player: ResMut<Player>,
                    mut squad: ResMut<Squad>, ctl: Res<VehicleControl>, usables: Option<Res<Usables>>,
                    mut spawns: ResMut<EffectSpawns>, mut level_materials: ResMut<Assets<LevelMaterial>>, roots: Roots,
                    mut driving: ResMut<super::driving::Driving>, switched: Option<Res<super::editor_indoor::Indoor>>, map: Res<MapLevel>,
                    mut placed: Query<&mut Transform, With<HummerWreck>>) {
    let Ok(mut wrecks) = states.single_mut() else { return };
    let w = &mut *wrecks;
    let (Some(hummers), model) = (w.hummers.as_mut(), &w.model) else { return };
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let now = player.sim_time;
    for hum in hummers.iter_mut().filter(|h| h.stage != Stage::Wrecked) {
        // (the arena is fetched for each: placing a wreck's collision replaces it with a copy)
        let Some(arena) = world::arena() else { return };
        let b = hum.breakable;
        let name = vehicles::name_of(hum.name);
        if hum.stage == Stage::Whole && (!arena.is_dead(b) || arena.is_broken(b) || arena.is_gone(b)) {
            continue;
        }
        // (taken away before its wreck was put in, by a destroyer-trigger or the map editor's deletion: no wreck, and its body is let go)
        if hum.stage == Stage::Blasted && (arena.is_broken(b) || (arena.is_gone(b) && hum.root.is_none())) {
            hum.stage = Stage::Wrecked;
            driving.let_go(hum.object);
            if log {
                println!("t {now:.2}: {name} is taken away before its wreck is put in: no wreck");
            }
            continue;
        }
        let pose = arena.moving_place(hum.object).unwrap_or(hum.rest);
        // (the hummer's centre, in its own frame: where its effects play)
        let local_centre = hum.centre;
        let dying = hum.stage == Stage::Whole;
        if dying {
            hum.stage = Stage::Blasted;
            hum.died = now;
            let centre = pose.transform_point3(local_centre);
            let (_, rotation, origin) = pose.to_scale_rotation_translation();
            // (standing up in the world, turned only to the hummer's heading, as its fire is, `fire_place`: ALE plays an effect's particles
            // in the effect's own frame, so a hummer that died on its side or its roof had its blast's ring stand up like a wall, #807's review)
            let rotation = super::vehicle_righting::upright(rotation);
            let killer = scenery.killer(b);
            // the rider: the ride `control` ended this frame was ended by this hummer's destruction (a hand-over to a squad member, a turret
            // taken or the body's death the same frame ended it as those, and puts no one out), or the ride still runs in this hummer: only a
            // guard now, for a kill that comes after `control` in the frame (a hit from a hook that runs later; #557's crash runs before
            // `control`, so it is not one), which blasts with the ride not yet ended, and `control` would put the body out next frame; the
            // body is the parked one either way. The one spared is the driver (`VehicleControl::driver`), whoever the player controls: with the
            // player riding in another seat after a hand-over (#561) the AI at the wheel; the riders, put out by `control` with the player
            // (play_vehicle_riders.rs `all_out`), are not spared (the product owner's call: only the driver is safe, #649)
            let rider = rides(&ctl, hum.object);
            let spared = if rider { ctl.driver() } else { None };
            hum.spared = spared;
            // (its killer's slot with it, as a break's effects have it, #214)
            spawns.0.push(EffectSpawn { origin, rotation, source: Some(b), owner: killer, slot: scenery.killer_slot(b), spares: spared,
                                        ..EffectSpawn::new(explosion_type(), centre) });
            if log {
                println!("t {now:.2}: {name} (object {}) is destroyed{}: its blast (h_{:08x}: {BLAST_AMOUNT} EXPLOSION a second for {BLAST_DURATION} s to {BLAST_RANGE} m) starts at {centre:.2}{}",
                         hum.object, killer.map_or(String::new(), |k| format!(" by {}", who_name(k, &game.0))), explosion_type(),
                         if rider { ", with the player in it" } else { "" });
            }
            // (the rider is put out alive, #649: the driver takes no damage inside the hummer, and the blast above leaves the body `control`
            // has just set down alone, so it takes no hurt of its own either: #559 hurt it 15 here). For a ride still running (the guard
            // above: a kill after `control`, which none is now) the line prints a frame before `control` puts the body out; the body is
            // parked, and safe, until then)
            if let (Some(d), true) = (spared, log) {
                if d == player.who() {
                    println!("t {now:.2}: the player is put out of {name}: health {:.1} of {:.1}, spared its blast", player.health, player.max_health);
                } else if let Some(m) = squad.0.iter().find(|m| m.who() == d) {
                    println!("t {now:.2}: {} (the AI at the wheel, #561) is spared the blast of {name}: health {:.1} of {:.1}, where his body stands at {:.2}",
                             unit_name(m), m.health, m.max_health, m.position + Vec3::Y * GROUND);
                }
            }
        }
        // (a hummer destroyed while it was being righted, #635: its turn plays out to where it lands first, play_driving.rs `drive`, and its
        // wreck's body goes on from there)
        if driving.flipping(hum.object) {
            continue;
        }
        // the throw (#807): its wreck's body handed the blast's kick and the rider to spare, once
        if !hum.kicked {
            hum.kicked = true;
            let body = usables.as_ref().and_then(|u| u.vehicle(hum.name)).is_some_and(|v| driving.make_wreck(v, &arena, map.0.as_ref(), now, log));
            let (up, rim) = if dying { kick(hum.name, now) } else { (0.0, 0.0) };
            let thrown = body && driving.kick(hum.object, up, rim, hum.spared);
            if log && thrown {
                println!("t {now:.2}: {name}'s wreck is thrown by its blast: {up:.2} m/s up, pushed under its floor's rim {rim:.3} of the way round from its \
                          front left corner{}", if dying { "" } else { " (no push: it was being righted when it died, and the blast is over)" });
            } else if log {
                println!("t {now:.2}: {name} has no body to throw (no wheels, or a collision that can't move): its wreck is put in where it stands");
            }
        }
        // (the swap waits for the next frame: `start_effects` makes the blast's effects at the start of that frame's `Update`, so the
        // fireball is drawn with the wreck and not a frame after it)
        if dying {
            continue;
        }
        // (at rest: its body has come to rest, it has none, or it has slid and rolled for the longest it may)
        let body = driving.wrecked(hum.object);
        let rests = driving.resting(hum.object);
        let resting = !body || rests || now - hum.died >= REST_CAP;
        let built = match model {
            Model::Ready(b) => b,
            Model::Failed => {
                // (it keeps its own model, which its body moves, and burns where that rests: upright, in its cab or on its upper side,
                // its hull's box for its shape, `fire_place`; its fire's point kept for a squad deathmatch's next round, #800)
                if resting {
                    hum.stage = Stage::Wrecked;
                    driving.let_go(hum.object);
                    let shape = usables.as_ref().and_then(|u| u.vehicle(hum.name)).map(|v| v.hull);
                    let (burn_at, rotation, on_top) = fire_place(pose, local_centre, shape);
                    hum.swapped = Some((None, burn_at, shape.map(|h| h.corners_at(&pose))));
                    spawns.0.push(EffectSpawn { origin: pose.w_axis.truncate(), rotation, ..EffectSpawn::new(burn_type(), burn_at) });
                    if log {
                        println!("t {now:.2}: {name} keeps its own model: no wreck to swap it for; the fire starts at {burn_at:.2}{}",
                                 if on_top { ", on its upper side" } else { "" });
                    }
                }
                continue;
            }
            // (being read: the hummer's model slides on with its body, `drive` moving it, until the wreck's is ready)
            _ => continue,
        };
        // the swap of the models, once: the hummer's model away, its record off the scenery's list, what hangs on it gone (its collision
        // goes on with its body until it rests)
        let first = hum.root.is_none();
        // (the light the map editor's switch gave the hummer, #705: its wreck keeps it, play_editor_indoor.rs `LitAs`)
        let lit = if first { switched.as_ref().and_then(|s| roots.iter().filter(|(_, l, p, _)| draws(*l, *p, hum.object)).find_map(|(e, ..)| s.light_of(e))) } else { None };
        if first {
            for (e, l, p, _) in &roots {
                if draws(l, p, hum.object) {
                    commands.entity(e).despawn();
                }
            }
            scenery.take_off(b);
            arena.set_gone(b);
        }
        let at = if resting {
            hum.stage = Stage::Wrecked;
            driving.let_go(hum.object);
            arena.take_out(hum.object);
            // settled on the floor: put in as its body lies, if that came to rest (#807: on the ground already, its box from the wreck's own
            // floor to its roof; dropped from its lowest points, a wreck at rest across a slope's dip was dropped 12 cm, its high side into
            // the slope); else its lowest points as it stands dropped straight down on what is under them (the hummer's own collision is out)
            let low = low_points(&built.collision, pose);
            let lies = body && rests;
            let drop = if lies { 0.0 } else { settle(&low, |p| arena.floor_below(p.x, p.z, p.y + FLOOR_RISE, world::Body::Thing).map(|f| f.0)) };
            let settled = Mat4::from_translation(Vec3::NEG_Y * drop) * pose;
            // anyone its collision overlaps is set down beyond its doors (before it is in: its own doors would stop the lines from the door)
            let wreck_tris: Vec<[Vec3; 3]> = built.collision.iter().map(|(tri, _)| tri.map(|p| settled.transform_point3(p))).collect();
            let nearby = usables.as_ref().and_then(|u| u.vehicle(hum.name)).map_or(vec![], |v| clear_the_doors(v, settled, &wreck_tris, &game.0, &mut player, &mut squad));
            let cleared = nearby.iter().filter(|n| n.to.is_some()).count();
            let (put, number) = if built.collision.is_empty() { (None, None) } else {
                let (a, n) = world::Arena::place(&built.collision, settled, settled.w_axis.y);
                (Some(a), Some(n))
            };
            // the fire, on the wreck where it lies: upright, in its cab or on its upper side (`fire_place`), the wreck's box the hull's across
            // and along and its collision's floor to roof, as its body's (play_driving.rs `wreck_shape`; the doors' fins left out)
            let shape = usables.as_ref().and_then(|u| u.vehicle(hum.name)).map(|v| v.hull).zip(hull_of(&built.collision))
                .map(|(h, c)| Hull { lo: Vec3::new(h.lo.x, c.lo.y, h.lo.z), hi: Vec3::new(h.hi.x, c.hi.y, h.hi.z) });
            let (burn_at, rotation, on_top) = fire_place(settled, local_centre, shape);
            // (what it leaves on the map, for a squad deathmatch's next round to take away, #800 `round_reset`)
            hum.swapped = Some((number, burn_at, shape.map(|h| h.corners_at(&settled))));
            spawns.0.push(EffectSpawn { origin: settled.w_axis.truncate(), rotation, ..EffectSpawn::new(burn_type(), burn_at) });
            if log {
                for n in &nearby {
                    println!("t {now:.2}: {name}'s wreck: {} stands {:.2} m from its collision (feet {:.2}): {}", n.name, n.gap, n.feet,
                             n.to.map_or(if n.gap < BODY_RADIUS { "overlapped, and no spot beyond its doors has ground: left".to_string() } else { "clear of it: left where it stands".to_string() },
                                         |to| format!("overlapped: set down at {to:.2}")));
                }
                let why = if !body { "it has no body".to_string() } else if rests { format!("its body came to rest {:.2} s after its death", now - hum.died) }
                          else { format!("its body still moved after {REST_CAP} s") };
                let tilt = (settled.transform_vector3(Vec3::Y).normalize_or_zero().y).clamp(-1.0, 1.0).acos().to_degrees();
                let rest = if lies { "as its body lies".to_string() } else { format!("dropped {drop:.3} m to rest on the floor (on {} points)", low.len()) };
                println!("t {now:.2}: {name}'s wreck (from {}) is put in at {:.2}, tilted {tilt:.1} degrees ({why}), {rest}, \
                          {} collision triangles as arena object {}{}; the fire starts at {burn_at:.2}, {}{}",
                         built.archive, settled.w_axis.truncate(), built.collision.len(), number.map_or("-".to_string(), |n| n.to_string()),
                         put.map_or(" (the arena is gone)", |_| ""), if on_top { "on its upper side" } else { "in its cab" },
                         if cleared > 0 { format!("; {cleared} character{} set down beyond its doors", if cleared == 1 { "" } else { "s" }) } else { String::new() });
            }
            settled
        } else {
            pose
        };
        match hum.root {
            Some(root) => {
                let to = Transform::from_matrix(at);
                if let Ok(mut t) = placed.get_mut(root) {
                    if *t != to {
                        *t = to;
                    }
                }
            }
            None => {
                let root = commands.spawn((Transform::from_matrix(at), Visibility::default(), HummerWreck, Name::new(format!("{name} wreck")))).id();
                if let Some(l) = lit {
                    commands.entity(root).insert(super::editor_indoor::LitAs(l));
                }
                let (indoor, light_usage) = (&mut w.indoor, hum.light_usage);
                spawn_object_parts(&mut commands, &built.parts, root, |p| {
                    if indoor_lit(light_usage, p.indoor) { indoor_material(&mut level_materials, indoor, &p.material) } else { p.material.clone() }
                });
                hum.root = Some(root);
                if log && !resting {
                    println!("t {now:.2}: {name}'s model is swapped for its wreck's (from {}) at {:.2}: it slides and rolls on with its body", built.archive, at.w_axis.truncate());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #677: the hummer takes BALLISTIC, LASER and PARTICLE x0.25 (the demo's), and every other type by the data's list (sdm_e10's
    /// `fv_hummer`: 3, 4, 9 x0, 2 x0.25, 7 x5, 10 x10, the rest 1: POWERBLADE 11 among them); another type, a barrel's, takes BALLISTIC,
    /// LASER and PARTICLE by its own list.
    #[test]
    fn the_hummer_takes_a_quarter_of_rounds_and_the_rest_by_its_type() {
        // (`true`: a round's hit; `false`: a blast's or an area's)
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let factors = vec![(3, 0.0), (4, 0.0), (9, 0.0), (2, 0.25), (7, 5.0), (10, 10.0)];
        game.object_types.insert(HUMMER, bf_viewer::bf::character::ObjectType { hitpoints: 100.0, factors: factors.clone(), ..default() });
        let barrel = 0xE04E_5A0E;
        game.object_types.insert(barrel, bf_viewer::bf::character::ObjectType { hitpoints: 1.0, factors: factors.clone(), ..default() });
        assert_eq!(damage_factor(&game, HUMMER, DTYPE_BALLISTIC, true), 0.25);
        assert_eq!(damage_factor(&game, HUMMER, DTYPE_LASER, true), 0.25);
        assert_eq!(damage_factor(&game, barrel, DTYPE_BALLISTIC, true), 1.0, "only the hummer's");
        assert_eq!(damage_factor(&game, barrel, DTYPE_LASER, true), 1.0, "only the hummer's");
        assert_eq!(damage_factor(&game, HUMMER, DTYPE_PARTICLE, true), 0.25);
        assert_eq!(damage_factor(&game, barrel, DTYPE_PARTICLE, true), 1.0, "only the hummer's");
        // (SONIC 7 stays the data's x5 in the list, POWERBLADE 11 its 1)
        for (kind, f) in factors.iter().copied().chain([(0, 1.0), (5, 1.0), (11, 1.0)]) {
            assert_eq!(damage_factor(&game, HUMMER, kind, true), f, "type {kind} as the data has it");
        }
        assert_eq!(damage_factor(&game, HUMMER, 7, true), 5.0, "SONIC stays the game's");
        // (a blast or an effect's area is not a round: the Energy grenade's PARTICLE blast, h_f7d6b42e, takes the type's x1, and so do
        // BALLISTIC and LASER areas; the data's factors still apply to blasts)
        for kind in [DTYPE_BALLISTIC, DTYPE_LASER, DTYPE_PARTICLE] {
            assert_eq!(damage_factor(&game, HUMMER, kind, false), 1.0, "a type-{kind} blast");
        }
        assert_eq!(damage_factor(&game, HUMMER, 10, false), 10.0, "EXPLOSION, a blast");
        // (and with no type loaded, the three are still the demo's quarter)
        let none = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        for kind in [DTYPE_BALLISTIC, DTYPE_LASER, DTYPE_PARTICLE] {
            assert_eq!(damage_factor(&none, HUMMER, kind, true), 0.25, "type {kind}");
        }
    }

    /// The effect type's numbers are the grav rider's record (h_0e8aaf9c in m09_a's objecttypes: 25, Type 10, push 1, 0 s, 1 s, 8 m,
    /// falloff 0; the shake's 0 s, 1 s, 8 m, falloff 0, 0.2 to 0.2; the sound h_065168c9 of 2.4613 s) and its ALE effects are the unused
    /// `exp-hummer-` pair, at the start: what `start_effects` reads is what the notes say.
    #[test]
    fn the_blast_is_the_grav_riders_record_with_the_hummers_effects() {
        let fx = explosion();
        let d = fx.damage[0];
        assert_eq!((d.amount, d.damage_type, d.push, d.delay, d.duration, d.range, d.falloff), (25.0, 10, 1.0, 0.0, 1.0, 8.0, 0));
        let k = fx.shakes[0];
        assert_eq!((k.start, k.duration, k.range, k.falloff, k.from, k.to), (0.0, 1.0, 8.0, 0, 0.2, 0.2));
        assert_eq!(fx.sounds, vec![(0x0651_68C9, 0.0, 2.4613, false)]);
        assert_eq!(fx.effects, vec![h("exp-hummer-master"), h("exp-hummer-add")], "the unused hummer pair, by their names' hashes");
        assert_eq!((h("exp-hummer-master"), h("exp-hummer-add")), (0x085C_80AC, 0xEC17_4367));
        assert!(fx.starts.iter().all(|&s| s == 0.0) && fx.starts.len() == fx.effects.len() && fx.aligns.len() == fx.effects.len());
        assert_eq!((fx.light, fx.user), (0, 1.0), "no light effect (the grav rider has none), the user parameter every type has");
    }

    /// The fire is a type of its own, started on the wreck once it has settled: `fire_short` and `fsmoke` from its start and nothing
    /// else (no sound, no damage, no shake: those are the blast's, at the hummer's place), under a name of its own.
    #[test]
    fn the_burn_is_its_own_type_started_on_the_wreck() {
        let fx = burn();
        assert_eq!(fx.effects, vec![h("fire_short"), h("fsmoke")]);
        assert!(fx.starts.iter().all(|&s| s == 0.0) && fx.starts.len() == fx.effects.len() && fx.aligns.len() == fx.effects.len());
        assert!(fx.sounds.is_empty() && fx.damage.is_empty() && fx.shakes.is_empty() && fx.light == 0);
        assert_eq!(fx.user, 1.0);
        assert_ne!(burn_type(), explosion_type());
        assert!(!explosion().effects.iter().any(|e| fx.effects.contains(e)), "the blast has none of the fire's effects");
    }

    /// The hook reads `<s>,<amount>[,<type>[,<hummer>]]` entries in time order: the type defaults to 1 (BALLISTIC, as
    /// BF_TEST_HIT's), a hummer is a placement's name hashed or `h_` and eight hex digits, and an entry that doesn't read (a hummer's `h_` name
    /// with a bad hex digit too: it would otherwise have been taken for no name and hit the nearest hummer) is left out.
    #[test]
    fn the_damage_hook_reads_its_entries() {
        let s = parse_strikes("5,50;2.5,100,10,fv_hummer_1; 3 , 20 , 7 , h_0000abcd ;x,1;4,5,gas;6,10,1,h_zz;7,5,1,h_");
        assert_eq!(s, vec![
            Strike { at: 2.5, amount: 100.0, damage_type: 10, hummer: Some(h("fv_hummer_1")) },
            Strike { at: 3.0, amount: 20.0, damage_type: 7, hummer: Some(0xabcd) },
            Strike { at: 5.0, amount: 50.0, damage_type: 1, hummer: None },
        ], "time order, defaults, names; the entries with no number, a word for the type and a bad hex name are left out");
        assert!(parse_strikes("").is_empty());
    }

    /// BF_TEST_VEHICLE_ROLL reads `<s>,<degrees>[,<hummer>]` entries in time order, by the same names, and leaves out one that doesn't read.
    #[test]
    fn the_roll_hook_reads_its_entries() {
        let r = parse_rolls("9,180;2,-90,fv_hummer_0;x,1;4,90,h_zz;5,45,h_00001234");
        assert_eq!(r, vec![
            Roll { at: 2.0, degrees: -90.0, hummer: Some(h("fv_hummer_0")) },
            Roll { at: 5.0, degrees: 45.0, hummer: Some(0x1234) },
            Roll { at: 9.0, degrees: 180.0, hummer: None },
        ]);
    }

    /// A box wreck for the tests: its wheels' side at its own y 0 and its roof at 2.3 (a hummer's collision runs about 0.01 to 2.27),
    /// 4 m across and 6 m long, as two triangles a face's corners and a ring of low points the band takes.
    fn crate_wreck() -> Vec<([Vec3; 3], u8)> {
        let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        vec![
            ([c(-2.0, 0.0, -3.0), c(2.0, 0.0, -3.0), c(2.0, 0.0, 3.0)], 0),
            ([c(-2.0, 0.0, -3.0), c(2.0, 0.0, 3.0), c(-2.0, 0.0, 3.0)], 0),
            ([c(-2.0, 2.3, -3.0), c(2.0, 2.3, -3.0), c(2.0, 2.3, 3.0)], 0),
            ([c(-2.0, 2.3, -3.0), c(2.0, 2.3, 3.0), c(-2.0, 2.3, 3.0)], 0),
        ]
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
        let low = low_points(&collision, Mat4::IDENTITY);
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

    /// The resting points are taken as the wreck stands: put on its roof (turned half a turn about its length) the points it rests on are
    /// the roof's, in the world, and the wheel side's, now the highest, are not.
    #[test]
    fn a_wreck_on_its_roof_rests_on_the_roof() {
        let collision = crate_wreck();
        let upside_down = Mat4::from_translation(Vec3::Y * 2.3) * Mat4::from_rotation_z(std::f32::consts::PI);
        let low = low_points(&collision, upside_down);
        assert!(!low.is_empty() && low.iter().all(|p| p.y.abs() < 1e-4), "the roof's points, now at the ground: {low:?}");
        let upright = low_points(&collision, Mat4::IDENTITY);
        assert!(upright.iter().all(|p| p.y.abs() < 1e-4));
        // (the same footprint either way: a box turned about its length)
        assert_eq!(low.len(), upright.len());
    }

    /// Settling drops the wreck by the least gap between a resting point and the floor under it, never raises it (a corner sunk in the
    /// ground leaves it where it is), leaves out points with no floor, and gives no drop at all for a floor further than `MAX_DROP`
    /// (it stays where it died: the notes' and the constant's word).
    #[test]
    fn a_wreck_settles_by_the_least_gap_and_is_never_raised() {
        let low = |y: f32| [Vec3::new(0.0, y + 0.5, 0.0), Vec3::new(2.0, y + 0.3, 0.0)];
        let flat = |_: Vec3| Some(0.0);
        assert!((settle(&low(0.0), flat) - 0.3).abs() < 1e-6, "dropped until the lower point touches");
        assert_eq!(settle(&low(0.0), |p: Vec3| Some(if p.x > 1.0 { 0.4 } else { 0.0 })), 0.0, "a point 0.1 m in the ground: not raised");
        assert!((settle(&low(10.0), flat) - 10.3).abs() < 1e-4, "a wreck in the air falls to the floor");
        assert!((settle(&low(MAX_DROP - 0.4), flat) - (MAX_DROP - 0.1)).abs() < 1e-3, "a floor just inside the limit is reached");
        assert_eq!(settle(&low(100.0), flat), 0.0, "a floor beyond the limit: it stays where it died, not dropped 50 m and left in the air");
        assert_eq!(settle(&low(0.0), |_| None), 0.0, "no floor under any point: stays");
        assert!((settle(&low(0.0), |p: Vec3| (p.x < 1.0).then_some(0.0)) - 0.5).abs() < 1e-6, "the point with no floor is left out");
    }

    /// A wreck that died upside down rests on its roof: settled from the points it stands on (`low_points` after its pose) it drops the
    /// roof's gap to the floor, not the 2.3 m the wheel side's points, now on top, are from it (which sank it into the ground).
    #[test]
    fn an_upside_down_wreck_does_not_sink() {
        let collision = crate_wreck();
        // (turned over and 0.1 m up: the roof 0.1 over the floor at 0, the wheel side 2.4)
        let pose = Mat4::from_translation(Vec3::Y * 2.4) * Mat4::from_rotation_z(std::f32::consts::PI);
        let drop = settle(&low_points(&collision, pose), |_| Some(0.0));
        assert!((drop - 0.1).abs() < 1e-4, "dropped the 0.1 m the roof is up, not sunk: {drop}");
        // (what resting on the wheel side's own-frame points would have done: the least gap of those, 2.3 m more)
        let wrong: Vec<Vec3> = low_points(&collision, Mat4::IDENTITY).into_iter().map(|p| pose.transform_point3(p)).collect();
        assert!((settle(&wrong, |_| Some(0.0)) - 2.4).abs() < 1e-4);
    }

    /// The box round a collision is the box round its triangles' corners, in their own frame; none for none.
    #[test]
    fn the_footprint_is_the_box_round_the_collision() {
        let h = hull_of(&crate_wreck()).expect("a box");
        assert_eq!((h.lo, h.hi), (Vec3::new(-2.0, 0.0, -3.0), Vec3::new(2.0, 2.3, 3.0)));
        assert!(hull_of(&[]).is_none());
    }

    /// A hummer turned about its length through its hull's middle stays where it stands and rests on the ground: on its roof (180) the
    /// hull's lowest corner is where the wheels' side's was, on its side (90) it stands as tall as it was wide and as wide as it was
    /// tall, and a zero turn changes nothing.
    #[test]
    fn a_rolled_hummer_rests_on_the_ground_it_stood_on() {
        let hull = Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };
        let pose = Mat4::from_translation(Vec3::new(47.6, 16.9, -31.5));
        let lowest = |m: Mat4| corners(hull).iter().map(|p| m.transform_point3(*p).y).fold(f32::MAX, f32::min);
        let highest = |m: Mat4| corners(hull).iter().map(|p| m.transform_point3(*p).y).fold(f32::MIN, f32::max);
        assert!(rolled(pose, hull, 0.0).to_cols_array().iter().zip(pose.to_cols_array()).all(|(a, b)| (a - b).abs() < 1e-5), "no turn: the same pose");
        let roof = rolled(pose, hull, 180.0);
        assert!((lowest(roof) - lowest(pose)).abs() < 1e-4 && (highest(roof) - highest(pose)).abs() < 1e-4, "upside down: the same box of the world");
        assert!(roof.transform_vector3(Vec3::Y).y < -0.999, "its up is down");
        let side = rolled(pose, hull, 90.0);
        assert!((lowest(side) - lowest(pose)).abs() < 1e-4, "on its side: its lowest corner where the wheels' were");
        assert!((highest(side) - lowest(side) - (hull.hi.x - hull.lo.x)).abs() < 1e-3, "as tall as it was wide");
    }

    /// A body overlaps the wreck's collision where its axis (feet to head) comes within its radius of a triangle: a door's fin 0.2 m beside
    /// it gives 0.2, 0.5 m beside it more than the radius, a body 0.9 m along the wreck from the fin (the review's repro: Tex 0.5 m off
    /// the hull's side by the rear wheel, where no wreck part stands) is clear, one whose axis runs through it gives 0, one under a
    /// triangle above its head gives the vertical gap, and a wreck with no triangles gives no gap.
    #[test]
    fn a_body_overlaps_the_wreck_where_its_axis_comes_within_its_radius() {
        let fin = [[Vec3::new(-2.0, 0.2, -0.6), Vec3::new(-2.0, 0.2, -0.3), Vec3::new(-2.0, 1.2, -0.3)],
                   [Vec3::new(-2.0, 0.2, -0.6), Vec3::new(-2.0, 1.2, -0.3), Vec3::new(-2.0, 1.2, -0.6)]];
        let at = Vec3::new;
        assert!((body_gap(&fin, at(-2.2, 0.0, -0.45)) - 0.2).abs() < 1e-4, "beside the fin");
        assert!(body_gap(&fin, at(-2.2, 0.0, -0.45)) < BODY_RADIUS);
        assert!(body_gap(&fin, at(-2.5, 0.0, -0.45)) > BODY_RADIUS, "0.5 m off it");
        assert!(body_gap(&fin, at(-2.2, 0.0, 0.6)) > BODY_RADIUS, "along the wreck, past the fin's end");
        assert!(body_gap(&fin, at(-2.0, 0.0, -0.45)) < 1e-4, "its axis through the fin");
        let high = [[Vec3::new(-2.0, 3.0, -0.6), Vec3::new(-2.0, 3.0, -0.3), Vec3::new(-2.0, 4.0, -0.3)]];
        assert!((body_gap(&high, at(-2.0, 0.0, -0.45)) - (3.0 - BODY_HEIGHT)).abs() < 1e-3, "a triangle above its head");
        assert!(body_gap(&high, at(-2.0, 1.5, -0.45)) < 1e-3, "its head through the triangle");
        assert_eq!(body_gap(&[], at(0.0, 0.0, 0.0)), f32::MAX);
    }

    /// The wreck's type and archive are what the notes say: the type's hash is the wreck's, and the other archive is one of the
    /// game's levels.
    #[test]
    fn the_wreck_is_the_burnt_hummers_type() {
        assert_eq!(WRECK, 0xFC0E_F12E);
        assert_ne!(WRECK, HUMMER);
        assert_eq!(WRECK_ARCHIVE, "mp6");
    }

    /// The blast's kick (#807): its push up within `KICK_UP` and its place round the floor's rim within 0..1, the same for the same
    /// placement and time (a capture repeats it), another for another time or another hummer, and the draws of deaths a frame apart not
    /// tied to each other (the seed stirred, #807's review); and the vertices the wreck's body is shaped from are the collision's own.
    #[test]
    fn the_kick_is_drawn_from_the_name_and_the_time() {
        let name = h("fv_hummer_0");
        let (up, rim) = kick(name, 2.0);
        assert_eq!((up, rim), kick(name, 2.0));
        assert!((KICK_UP.0..=KICK_UP.1).contains(&up) && (0.0..1.0).contains(&rim), "{up} {rim}");
        assert_ne!(kick(name, 2.0), kick(name, 2.0 + 1.0 / 15.0));
        assert_ne!(kick(name, 2.0), kick(h("fv_hummer_1"), 2.0));
        // (over many deaths the draws spread over their ranges: each side and end of the rim)
        let draws: Vec<(f32, f32)> = (0..200).map(|i| kick(name, i as f32 / 15.0)).collect();
        assert!(draws.iter().any(|d| d.0 < KICK_UP.0 + 0.1) && draws.iter().any(|d| d.0 > KICK_UP.1 - 0.1), "{draws:?}");
        assert!((0..4).all(|q| draws.iter().filter(|d| (d.1 * 4.0) as usize == q).count() > 25), "{draws:?}");
        // (a death's draws and the next frame's are uncorrelated, over 2000 frames, the pushes and the places round the rim: under 0.08,
        // where 2000 independent pairs fall within about 0.02 of 0. The stirred seed gives 0.041 at most for these three; put straight
        // into the LCG, `name ^ now.to_bits()`, it gave 0.22 for fv_hummer_0's pushes, 0.14 for fv_hummer_1's places and 0.20 for
        // fv_hummer_2's pushes: worked out from the same draws outside the game, #807's review)
        let tied = |xs: &[f64]| {
            let (a, b) = (&xs[..xs.len() - 1], &xs[1..]);
            let n = a.len() as f64;
            let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
            let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
            let (va, vb): (f64, f64) = (a.iter().map(|x| (x - ma).powi(2)).sum(), b.iter().map(|y| (y - mb).powi(2)).sum());
            cov / (va * vb).sqrt()
        };
        for hummer in ["fv_hummer_0", "fv_hummer_1", "fv_hummer_2"] {
            let draws: Vec<(f32, f32)> = (0..2000).map(|i| kick(h(hummer), i as f32 / 15.0)).collect();
            let ups: Vec<f64> = draws.iter().map(|d| d.0 as f64).collect();
            let rims: Vec<f64> = draws.iter().map(|d| d.1 as f64).collect();
            let (ups, rims) = (tied(&ups), tied(&rims));
            assert!(ups.abs() < 0.08 && rims.abs() < 0.08, "{hummer}: {ups} {rims}");
        }
        let tri = [Vec3::X, Vec3::Y, Vec3::Z];
        assert_eq!(vertices(&[(tri, 3)]), tri.to_vec());
    }

    /// The fire on a wreck (#807, `fire_place`): standing up in the world, on the wreck's heading, whichever way it lies; in the open cab
    /// (at the hummer's centre) on one upright or within 45 degrees of it; on top of its box, over the centre, on one on its roof or its
    /// side; at the centre with no box.
    #[test]
    fn the_fire_stands_up_on_the_wreck_as_it_lies() {
        // (sdm_e10's wreck's box: the hull's across and along, the wreck's floor and roof; the centre 0.97 m up its middle; heading 30
        // degrees)
        let shape = Hull { lo: Vec3::new(-1.72, -0.02, -2.88), hi: Vec3::new(1.73, 2.30, 2.97) };
        let centre = Vec3::new(-0.015, 0.97, 0.0);
        let yaw = Quat::from_rotation_y(30f32.to_radians());
        let lies = |roll: f32, lift: f32| Mat4::from_rotation_translation(yaw * Quat::from_rotation_z(roll.to_radians()), Vec3::new(5.0, lift, -3.0));
        let stands_up = |q: Quat| (q * Vec3::Y).distance(Vec3::Y) < 1e-4 && (q * Vec3::NEG_Z).distance(yaw * Vec3::NEG_Z) < 1e-3;
        // upright, and leaning 40 degrees: in the cab, at the centre
        for roll in [0.0, 40.0] {
            let pose = lies(roll, 0.0);
            let (at, q, top) = fire_place(pose, centre, Some(shape));
            assert!(!top && at.distance(pose.transform_point3(centre)) < 1e-4 && stands_up(q), "{roll}: {at} {q}");
        }
        // on its roof (its roof on the ground, its floor 2.32 m up): on its floor, over the centre
        let pose = lies(180.0, 2.30);
        let (at, q, top) = fire_place(pose, centre, Some(shape));
        let over = pose.transform_point3(centre);
        assert!(top && (at.y - 2.32).abs() < 1e-3 && Vec2::new(at.x - over.x, at.z - over.z).length() < 1e-4 && stands_up(q), "{at} {q}");
        // on its side (its right side up, 3.45 m: its left side on the ground): on its right side
        let pose = lies(90.0, 1.72);
        let (at, q, top) = fire_place(pose, centre, Some(shape));
        assert!(top && (at.y - (1.72 + 1.73)).abs() < 1e-3 && stands_up(q), "{at} {q}");
        // (no box: the centre)
        let (at, _, top) = fire_place(pose, centre, None);
        assert!(!top && at.distance(pose.transform_point3(centre)) < 1e-4);
    }
}
