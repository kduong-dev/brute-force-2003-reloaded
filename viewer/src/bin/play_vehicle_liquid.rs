//! Vehicles: a hummer in liquid (#650, #1003, under the vehicles epic #552). A hummer drives **through** water, sludge and toxic waste, slower the
//! deeper it is, and **floods** only when the liquid is over the top of its hull: its engine stops for good, nothing the driver pushes does
//! anything, the liquid drags it to a stop where it rests on the bed, and it is never driven out. In **lava** it floods as soon as a wheel hub is
//! under. Splashes, rings and a bow wave mark it in any of them. A liquid that doesn't reach a hub is nothing.
//!
//! **What the real game does: nothing like it.** A hummer is a type-2 game object that no rule of the engine moves (play_driving.rs), and the
//! liquids are phantom volumes (FUN_002218e0) that report the hit parts of characters and the OBJECT bodies of grenades and missiles
//! (FUN_00221af0), not a scenery object, so nothing floods, floats or sinks there. This is the product owner's decision (#650, and #1003 of
//! 2026-12-25, which changed the rule from a hub in any liquid to the hull's top in water: "the hummer isn't fully submerged yet it already
//! dies out"): **every rule and number below is Reloaded's own, invented**, each said so where it stands, and docs/play/vehicles.md has them in
//! a table. What the splash and the rings take from the game, in shape: an object going into a liquid splashes where it meets the surface at
//! h_1f6de6f9's 0.4 m/s or faster, big for a bounding radius from h_e12e7b9d's 0.1 m, which a hummer's far exceeds (FUN_00221af0
//! 0x221ba2-0x221c16: play_liquids.rs `object_enters`); and a wading part rings the surface at most every 0.2 s, once its surface point has
//! moved h_049350bb's 0.1 m from the last ring's (FUN_00221ec0: play_liquids.rs `wade`).
//!
//!  - **Flooded** (`flood`, `floods`): the hummer's hubs are the model's axle centres (`Rig::axle`, 0.572 m over the ground at rest), and it
//!    floods when one is in **lava** (`stalls_at_hubs`, the liquid-type LT_LAVA), or, in any other liquid, when the liquid is over **the top of
//!    its hull** (`over_the_top`): every one of its body's highest points as it stands (`body_top`: the collision mesh's, `Vehicle::solid`, and
//!    the four corners of its cab's drawn roof and roll bar, `CAB_TOP`, 2.41 m over the ground at rest; the aerial over it, to 2.89 m, is
//!    left out). A level hummer's top is its roof; a tilted one's is the edge or corner that stands highest. Sludge and toxic waste are with water,
//!    by the product owner's words ("water, sludge or waste up to just under the hummer's top"), though by the game's data they burn the people
//!    in them (play_liquids.rs `burns_at`: what they do to those aboard is #713). Each hummer on the map is looked at when it has moved since
//!    the last look (and the first time), driven or put there by the map editor or a hook, and each flooded one every frame. **Latched**: a
//!    hummer once flooded is flooded until the map ends (`FLOODED`), wherever it is taken after, so it stays stalled.
//!    **Tilted or overturned** (#635) it is looked at as it stands or lies, its wheels' splashes, rings and drag too: on its side it floods with
//!    the liquid over its upper flank (about 3.45 m of it), on its roof over its underside (2.26 m). That keeps the product owner's rule of
//!    2026-12-10 (one that tips over in shallow water can be righted, only deep water floods it for good); one on its side in 2.41 to 3.45 m
//!    can be too, and floods as it lands, under water then. In lava an overturned one floods where its hubs would be in it **once righted**
//!    (`lava_hubs`), as before #1003, lying on its roof with its hubs in the air too. One being righted is looked at once it has landed.
//!  - **The engine** (`engine`, called by play_driving.rs `drive`): a flooded hummer's driver pushes nothing (the controls are zeroed, the
//!    `driver` flag kept), so the throttle does nothing, the steering and the brake with it, and the hummer is never woken again once it
//!    rests; with nothing pushed it coasts, and the brakes hold it under `HOLD_SPEED`. The hummer's sound stops with it: the engine fades
//!    out (play_vehicle_sound.rs), the horn is dead (play_vehicle_horn.rs). A wading hummer keeps its engine and its horn; it makes no skid
//!    while a hub of it is in the liquid, whichever tyre slides (`wet`).
//!  - **Wading** (`flood`, `wade_drag`, `Driving::wade`): with a hub under and not flooded, the liquid slows the hummer's speeds each frame by
//!    1 / (1 + (`WADE_LINEAR` + `WADE_QUADRATIC` x speed) x strength x dt), the strength from `WADE_AT_HUBS` with the surface at the hubs to 1
//!    with it at the hull's top, averaged over the four hubs (`wade_strength`), so that it wades slower the deeper it is: flat out on level
//!    ground about 8 m/s with the surface at the hubs, 5.4 in 1 m of it, 4.5 in 1.5, 4 in 2 and 3.5 at the top (15 dry). The drag is nothing at
//!    a standstill, so the engine always moves it, and it **gives way up a slope** (`climb_share`), the more the steeper the ground under its
//!    wheels rises the way it goes (`Driving::climb`), to nothing from `WADE_CLIMB` on: a bank's rounded crest catches the hull, which gets
//!    over it on the way it has, and with the whole drag up the bank a hummer in deep water came there too slow and stuck. The
//!    drag costs it the speed it brings to a bank too, and what it costs is given back as pull over a steep crest (play_driving.rs
//!    `Car::wade` and `Car::catch_up`, #1021), so that it gets over most steep crests a dry one takes with a run-up.
//!  - **The drag and the rest of a flooded one** (`drag`): the water drags it to a stop, by 1 / (1 + (`DRAG_LINEAR` + `DRAG_QUADRATIC` x speed) x
//!    the share of the hubs under x dt), more with the speed (a hummer at 11 m/s with every hub under stops in about 4 m) and with the hubs that
//!    are under. No buoyancy: the liquids aren't solid (the characters walk on their beds, play_liquids.rs), so the hummer's wheels already
//!    stand on the bed, and "sinking to rest on the bed" is the drag stopping it there and nothing lifting it, and its sleep (`Car::settle`)
//!    holding it. A wreck keeps this drag too, flooded or not: it has no engine to wade with (#807).
//!  - **The splash and the rings** (`flood`): each hub going under splashes big (`LIQUID_BIG_SPLASH`: the type's effect and sound,
//!    `liquids::splash`) at the surface over it if the hummer moves at the type's `splash_speed` or faster (a hummer set down in the water,
//!    or creeping into it, splashes nothing, as a slow object doesn't); and each hub under rings at its surface point as a wading part does
//!    (`next_ring`, the type's `LIQUID_WADE` effect), so a hummer plowing in leaves a wake while it moves. A hub that has gone under counts
//!    until it has come `HUB_OUT` out again (`holding`), so one bobbing at the waterline splashes once. Nothing for a hub over the surface.
//!  - **The bow wave** (`bow_wave`, #650's second round: the hubs' splash alone, about 24 faint puffs a hub, read as one small grey puff at
//!    15 m/s and hid behind the hull from the chase camera): while a hummer with a hub under, wading or flooded, moves at `WAVE_FROM` or faster
//!    it starts the liquid type's **own effects more than once** (every `WAVE_EVERY` s for a plunge's first `PLUNGE_WAVES`, then every
//!    `WADE_WAVE_EVERY` while it wades, `wave_due`), at the points of its hull's outline that are in the liquid (`wet_line`: the nose,
//!    the front wheels, the middle and the rear wheels of both flanks), the nearest the bow first, which is its tail when it backs: how many
//!    points, `burst_count` of the speed's strength (`wave_strength`, 0 at `WAVE_FROM` to 1 at `WAVE_FULL`; the speed the drag leaves it, so
//!    the wave dies as the hummer slows).
//!    A point makes a jet (the type's shot-in-liquid effect, `LIQUID_SHOT`: the brightest and tallest of its four) and a flank's also a fan
//!    of up to four more at other leans and heights (`fan`, `FAN`) and a cloud (the type's big splash at a user parameter of `WAVE_SP` by the
//!    strength), all laid over (`LEAN_NOSE`, `LEAN_FLANK`: the effects' cones are upright, so each is tilted out along the way the water is
//!    thrown) and started `BOW_LIFT` over the surface (the fan's tall jets another metre) so that the plume stands over the roof, **drawn
//!    without their own rings** (`liquids::spray_above`, `Player::sprays`, `AleEffect::without_rings`: an effect's ring is born where the effect
//!    starts, so the rings of the jets and clouds started up there hung in the air, a column of flat rings along the flank: the review's visual
//!    flaw); a plunge's first wave's first three bursts also play the type's big-splash sound, and each wave rings the surface (the type's
//!    wade effect, at `wave_sp`) at every point, so the water round the hull is ringed all along it and **every ring of the wave lies on the
//!    surface**. **No new effect or sound**: the game's effect system has no size or count for an effect (a spawn is a place,
//!    a rotation, the effect and its user parameter, which moves a few curves only between 0 and 0.973), so the size is the number of spawns
//!    and where and how tilted they are. A creep under `WAVE_FROM` has none.
//!  - **Not got into again** (play_vehicles.rs `Vehicle::usable`, `enter`): the prompt doesn't offer a flooded hummer and `enter` refuses it
//!    ("the hummer is flooded": Reloaded's pick of the ticket's two answers, refusing over a dead engine to sit in). A wading one is got into
//!    and out of as a dry one is (#1003), by the exit rule's spots on the water; its squad mates come to a door through the water too
//!    (play_vehicles.rs `Vehicle::door_spot`). **Got out of** (play_vehicles.rs `Vehicle::exit_among`): where no door spot has dry ground the
//!    exit finds one on the water, the sludge or the lava, for any hummer, flooded or not (the product owner's rule); and a flooded hummer's
//!    driver is never kept in: a last pass takes a steep or far floor (`Floor::Last`), and where even that has none the ride ends with the body
//!    where it is parked. While a hummer wades, its driver's hidden body rides along beside it on the water (play_vehicles.rs `ride_along`), so
//!    the squad, the triggers and the radar have it where the hummer is; the liquids don't reach a parked body (play_liquids.rs `run_liquids`).
//!    In a liquid that burns people (sludge, toxic waste) it stays on the last spot that doesn't, and no mate is sent to a door there.
//!
//! Test hooks: none of its own; BF_TEST_MOVE_OBJECT, BF_TEST_DRIVE, BF_TEST_VEHICLE_ENTER and BF_TEST_VEHICLE_LEAVE drive a hummer into a pond
//! and out of it again, the map editor's pools (#186) and its hummer (#662) stage any depth, and BF_TEST_VEHICLE_WALLED (play_vehicles.rs) gives
//! the press of A at the pond the answer of a hummer with no ground at either door. BF_VEHICLE_LOG=1 logs a hummer going into a liquid and out
//! of it, once a second while it wades (where, the depth over its hubs and under its top, the drag's strength and the speed), the flood (the
//! hummer, where, how fast, why, the liquid), each hub's splash (or why it made none), each ring and each bow wave (its strength and bursts),
//! besides play_vehicles.rs's own lines for the ride's end on the water, a flooded hummer in the body's reach (the prompt leaves it out) and a
//! refused entry (the hook with the hummer's name: `BF_TEST_VEHICLE_ENTER=<s>,fv_hummer_0`).
//!
//! Its system runs in the ride's schedule (`VehicleUpdate`) after the view (play_vehicle_camera.rs `place_view`, so after the drive that
//! precedes it) and after the hummer's sounds (play_vehicle_sound.rs `hum`, play_vehicle_horn.rs `sound`), which read `flooded`: pinned, so that
//! the engine and the horn stop **the frame after** the liquid is over the hummer, whatever order the schedule's unordered systems sort into
//! (without the pin it was the same frame or the next, by the sort); no other schedule's order moves (`BF_SCHEDULE_DUMP`,
//! docs/testtools/captures.md).

use std::sync::Mutex;

use super::driving::{Controls, Driving, WHEELS};
use super::liquids::RING_EVERY;
use super::vehicles::{Hull, Vehicle, VehicleUpdate};
use super::*;
use bf_viewer::bf::character::{LiquidType, LIQUID_BIG_SPLASH, LIQUID_SHOT, LIQUID_WADE};

/// How hard the water drags a hummer with every hub under, for each m/s of its speed (1/m: the speed's share of the drag, `drag`):
/// **invented**, from a hummer's size. A bluff body's water drag is 1/2 x 1000 kg/m^3 x a drag coefficient of 1 x the frontal area the
/// water meets, here the hull's 3.45 m across by a hub's 0.57 m height (2 m^2), and over the mass (play_driving.rs `MASS`, 2500 kg) that
/// is 0.4 m/s^2 for each (m/s)^2. It stops a hummer at 11 m/s in about 4 m (`a_hummer_plowing_in_is_stopped_in_a_few_metres`).
const DRAG_QUADRATIC: f32 = 0.4;
/// What the water drags a hummer with every hub under at any speed (1/s: `drag`): **invented**, so the last of its speed goes quickly as
/// well: a hummer at 1 m/s is under half of it in a second, where the speed's share alone (`DRAG_QUADRATIC`) would take it 6 s to be
/// stopped by the brakes' hold (play_driving.rs `HOLD_SPEED`).
const DRAG_LINEAR: f32 = 1.0;
/// The speed (m/s) under which a hummer plowing into a liquid makes no bow wave (`wave_strength`): it has the hubs' own splashes, the game's rule
/// above, and no more, so a hummer creeping in at 2 m/s is as modest as it was. **Invented** (the product owner's: the hubs' splash alone read as
/// one small grey puff at 15 m/s): a little over the squad's walking pace (1.8 m/s), a jog.
const WAVE_FROM: f32 = 3.0;
/// The speed (m/s) at which the bow wave is whole (`wave_strength`): **invented**. The pond ride reaches the water at 15.3 m/s, and the drag
/// takes it under 12 in about a tenth of a second, so a plunge at its top speed has its whole wave for the first two or three bursts.
const WAVE_FULL: f32 = 12.0;
/// How often the bow wave bursts, at the most, while the hummer is fast enough (s): **invented**, one capture frame at 15 Hz is 0.067 s and
/// the wave comes every second one (a burst's puffs last about a second, so waves a tenth of a second apart run together into a sheet). The
/// wave's timer is set to the frame's time when it bursts (`flood`), not advanced by this, so a wave comes at the first frame at or after
/// it: every 0.133 s at the captures' fixed 15 fps but every 0.1 to 0.117 s at 60 fps, up to a third more waves in live play than the
/// captures measured (docs/play/vehicles.md, "Guessed, not done, found").
const WAVE_EVERY: f32 = 0.1;
/// The effect's user parameter (`liquids::spray_above`'s `sp`) of the weakest bow wave and of the whole one: **invented**. The water's big splash
/// has two variants of its curves, at 0 and at 0.973 (ale_fx.rs `by_sparam` takes the last past it): at 0.973 the puffs' rate is 178 a second
/// where it is 118 at 0, they leave at 2.3 m/s where it is 1.6, and the ring's size is 1.5 times. 0.4 is a slow wave at about two thirds of
/// the whole one's rate and speed.
const WAVE_SP: (f32, f32) = (0.4, 1.0);
/// How far from upright the spray at a point of the nose leans (degrees), forward and, at a corner, out to its side, as water is thrown off a
/// hull going through it. **Invented**, a fit by eye on the chase camera's frames: the effect's own cone is 22.6 degrees wide (the big
/// splash's env_il_mdsplash.emt), so 30 lays it over to the side it is thrown to.
const LEAN_NOSE: f32 = 30.0;
/// How far from upright the spray at a point of a flank leans (degrees), outward and a little forward (`wet_line`'s `out`): 5 degrees more than
/// the nose's. **Invented**, a fit by eye on the chase camera's frames of the pond ride: a flank's spray is what the camera sees beside
/// the hull (`wet_line`), so it is laid over further, out from it.
const LEAN_FLANK: f32 = 35.0;
/// The jets of a fan at one point (`fan`): each how far it leans as a multiple of the point's lean (`LEAN_NOSE`, `LEAN_FLANK`) and how much
/// higher than `BOW_LIFT` it is started (m). The first is the spray's own lean at the base; the next lays it nearly upright and a metre up,
/// so the plume's core rises over the roof; then a wide one just over the base, a middle one and the widest sheet at the base. A point's
/// spray spreads out in a plume as wide as the hull's flank is long and as tall as the hull, not a row of arcs. **Invented**, a fit by eye
/// on the chase camera's frames of the pond ride: the jets leave at 3.5 m/s and slow to 1.2, so each rises a metre or so.
const FAN: [(f32, f32); 5] = [(1.0, 0.0), (0.45, 1.0), (1.6, 0.3), (0.75, 0.6), (2.0, 0.0)];
/// How high over the liquid's surface a burst of the bow wave is started (m): **invented**, a fit by eye on the chase camera's frames of the
/// pond ride. A hull going through water throws it up off its wheel arches and fenders, not off the surface beside it; the jets' own rise
/// is a metre or so, so at the surface their spray stayed under the hull's outline and at 0.5 m it clears the bonnet and the wheel arches.
/// The rings stay on the surface: the jets and the clouds are started without their own (`liquids::spray_above`: started 0.5 m and more up,
/// they hung there as a column of flat rings along the flank), and the wade ring at each point is the surface's.
const BOW_LIFT: f32 = 0.5;
/// How far each jet of a fan is started from the one before (m): 13 mm, so that the jets of one point don't share a random seed (play.rs
/// `spawn_once` seeds an effect from where it starts, as x 977 + z 131 cut to a whole number, so 13 mm moves it by 12 and more) and each draws
/// its own particles, not the first's turned over to another lean, which showed as a comb of arcs. **Invented**; too small to see.
const SEED_NUDGE: f32 = 0.013;
/// How many points the hull's wet line has (`wet_line`), the most bursts a wave makes.
const WET_POINTS: usize = 9;
/// What a liquid drags a **wading** hummer (hubs under, not flooded: #1003) with at full strength (`wade_strength`, 1) at any speed (1/s:
/// `wade_drag`): **invented**. It and `WADE_QUADRATIC` set how fast a wading hummer runs, its engine against them: flat out on level ground
/// about 8 m/s with the surface at the hubs and 3.5 with it at the hull's top, 15 dry (the physics test
/// `a_wading_hummer_drives_on_slower_the_deeper_it_is`; docs/play/vehicles.md has the depths between). Nothing at a standstill (it is times
/// the speed, as is all of `wade_drag`), so the engine always moves it; up a slope it gives way (`WADE_CLIMB`).
const WADE_LINEAR: f32 = 1.0;
/// What a liquid drags a wading hummer with for each m/s of its speed at full strength (1/m: `wade_drag`): **invented** (see `WADE_LINEAR`),
/// a little over what drags a flooded one (`DRAG_QUADRATIC`), as the whole of the hull's side is what a wading hummer at its top meets.
const WADE_QUADRATIC: f32 = 0.5;
/// The part of the whole drag (`wade_strength`) a hub just under the surface feels: **invented**, the tyres' share of the hull's front that
/// the liquid meets there (a tyre is about an eighth of the hummer's front face).
const WADE_AT_HUBS: f32 = 0.12;
/// How hard a slope has to pull against a wading hummer that climbs it (m/s^2: `Driving::climb`) for the liquid to drag it no more
/// (`climb_share`): **invented**, two thirds of the pull its engine starts with (play_driving.rs `LAUNCH`, 9), which is the game's gravity
/// (18 m/s^2) along a slope of 19.5 degrees. Fitted in the first pit of the physics test `a_wading_hummer_gets_over_a_crest_it_gets_over_dry`: in 1 to
/// 2.35 m of water the hummer makes each of the 372 climbs a dry one makes there (up to 58 degrees off square, its front wheels from the bank's
/// foot to 25 m before it, at 15 and 60 fps), with 5 too; with 7.5 one of them sticks, with 9 two and with 12 thirty. And it still climbs a
/// steady slope of up to 15 degrees about as fast as it wades on the level (4.5 to 4.8 m/s with 1 m of liquid over its hubs).
const WADE_CLIMB: f32 = 6.0;
/// How often the bow wave bursts after a plunge's first `PLUNGE_WAVES`, while a wading hummer moves at `WAVE_FROM` or faster (s):
/// **invented**. A wading hummer drives on in the liquid for as long as its driver likes, where a flooded one stopped in a second, and waves
/// at `WAVE_EVERY` for as long would take much of the particles the game keeps alive at once (src/ale_fx.rs `MAX_PARTICLES`, 3000, all
/// its effects together). Measured (BF_ALE_LOG): a steady wade at 6.7 m/s in 0.7 m of water keeps 800 to 1000 alive, where the plunge at 12 m/s
/// before it has 2900 a second after it goes in; one at 16 m/s has all 3000 for about 0.4 s.
const WADE_WAVE_EVERY: f32 = 0.3;
/// How many bow waves a plunge has at `WAVE_EVERY` before a wading hummer's come at `WADE_WAVE_EVERY` (`wave_due`): the number the pond
/// ride's plunge had (#650: docs/play/vehicles.md).
const PLUNGE_WAVES: u32 = 8;
/// How far over the surface a hub that has gone under has to come to count as out (m): **invented**, so that a hummer bobbing on its
/// springs at the waterline splashes once (`holding`).
const HUB_OUT: f32 = 0.1;
/// The top of the hummer's cab, in its own frame: the four corners of its drawn roof's extent, at the height of the roll bar across it
/// (2.41 m over the ground the hummer stands on at rest, the drawn body's highest point). Measured on the model (BF_PART_DUMP=f624d98a):
/// the roll bar is h_0970a3b2's (x -1.37..1.37, z 0.08..0.28, up to 2.41), the roof panels h_065da9ac's (up to 2.37, z -1.07..0.62); **the
/// aerial**, the thin rod h_e2a29334 (x -1.18..-1.13, up to 2.89), **is left out**. The collision mesh's top is 2.27 (`Vehicle::solid`),
/// so the drawn roof stands 14 cm over it: with these a hummer floods only when the liquid is over everything of the body that shows.
const CAB_TOP: [Vec3; 4] = [Vec3::new(-1.37, 2.41, -1.07), Vec3::new(1.37, 2.41, -1.07), Vec3::new(-1.37, 2.41, 0.62), Vec3::new(1.37, 2.41, 0.62)];
/// The points of the body within this of the highest count as its top (m: `body_top`): **invented**, so that a level hummer's top is the
/// whole of its roof (the four corners of `CAB_TOP`) and not whichever rounded highest.
const TOP_LEVEL: f32 = 0.05;
/// How often a wading hummer's line is in the log (BF_VEHICLE_LOG, s).
const WADE_LOG_EVERY: f32 = 1.0;

/// The hummers that have flooded (their level objects, as `Vehicle::object`): a hummer that is in it has a dead engine and is not got into
/// again. Written by `flood`, read by the prompt and the ride (`Vehicle::usable`, `enter`), the drive (`engine`) and the sounds, which
/// are not this module's systems: a static as play_driving.rs `ROLLING` and play_vehicles.rs `PARKED` are, so the readers need no
/// resource of this module and no schedule's order moves. The map's (`leave_map`).
static FLOODED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// The hummers with a wheel hub in a liquid (their level objects), wading or flooded, as the last look at each saw it (`flood`): what stops
/// their skid (play_vehicle_sound.rs) and keeps a wading one's driver's body beside it on the water (play_vehicles.rs `ride_along`).
/// A static as `FLOODED` is, and for the same reason. The map's (`leave_map`).
static WET: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the hummer of level object `object` has flooded (see FLOODED).
pub fn flooded(object: u32) -> bool {
    FLOODED.lock().is_ok_and(|f| f.contains(&object))
}

/// Whether the hummer of level object `object` has a wheel hub in a liquid (see `WET`).
pub fn wet(object: u32) -> bool {
    WET.lock().is_ok_and(|f| f.contains(&object))
}

/// WET with `object` in it or not.
fn set_wet(object: u32, in_it: bool) {
    if let Ok(mut f) = WET.lock() {
        f.retain(|&o| o != object);
        if in_it {
            f.push(object);
        }
    }
}

/// FLOODED with `object` in it.
fn set_flooded(object: u32) {
    if let Ok(mut f) = FLOODED.lock() {
        if !f.contains(&object) {
            f.push(object);
        }
    }
}

/// What the engine of hummer `object` takes of what its driver pushes `c`: all of it, or for a flooded one nothing (the throttle, the brake,
/// Space's brake (#826) and the steering zero; the `driver` flag stays, so it coasts and the brakes hold it under `HOLD_SPEED` as they do with nothing pushed, not
/// the handbrake's grab of an empty seat).
pub fn engine(object: u32, c: Controls) -> Controls {
    if flooded(object) {
        Controls { driver: c.driver, ..Controls::default() }
    } else {
        c
    }
}

/// A hub that is under a liquid (`hubs_under`).
#[derive(Clone, Copy, Debug)]
struct Under {
    /// the hub's place in the world
    hub: Vec3,
    /// the height of the liquid's surface over it
    surface: f32,
    /// the liquid's type: its effects, sounds and thresholds
    liquid: LiquidType,
}

/// Which of a hummer's four hubs (`hubs`, in `Rig::axle`'s order) are under a liquid, by `inside` (the surface over a point and the liquid
/// holding it: `Arena::liquid_inside`): each with where the surface is over it.
fn hubs_under(hubs: &[Vec3; 4], inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> [Option<Under>; 4] {
    std::array::from_fn(|i| inside(hubs[i]).map(|(surface, liquid)| Under { hub: hubs[i], surface, liquid }))
}

/// What a hummer's speeds are multiplied by in a frame of `dt` s while `share` (0..1) of its hubs are under a liquid, at `speed` m/s:
/// 1 / (1 + (`DRAG_LINEAR` + `DRAG_QUADRATIC` x speed) x share x dt). **Invented** (see the two numbers); the speed taken at the end of
/// the step (implicit), so it never reverses or overshoots whatever the step is.
fn drag(speed: f32, share: f32, dt: f32) -> f32 {
    1.0 / (1.0 + (DRAG_LINEAR + DRAG_QUADRATIC * speed) * share * dt)
}

/// Whether a liquid of type `kind` (`LiquidType::kind`, the LT_ names: 0 ocean water, 1 swamp water, 2 lava, 3 toxic waste, 4 sludge, 5
/// chloride) floods a hummer as soon as a wheel hub of it is under: **lava** alone, the hummer's old rule (#650), which the product owner's
/// decision of 2026-12-25 (#1003) left it with. In every other liquid it takes the liquid over the top of the hull (`over_the_top`). Sludge
/// and toxic waste are among the others by the ticket's words, though the game's data has them burn the people in them (`LiquidType::damage`).
fn stalls_at_hubs(kind: i64) -> bool {
    kind == 2
}

/// The hubs lava floods a hummer at `place` by (`floods`): its own (`under`), but an overturned one's (#635: play_vehicle_righting.rs
/// `overturned`, past 45 degrees) where they would be once it is righted (`upright_pose`), the product owner's rule of 2026-12-10: one that
/// tips over in lava too shallow to reach them then can be righted, and one on its roof in lava that would reach them has a dead engine,
/// though its hubs are in the air. One past 45 degrees that doesn't lie on its side or its roof (play_vehicle_seated.rs `overturned`, past
/// 80) and has no hub in a liquid is on its wheels, on a steep bank: its own hubs, which are out. **Reloaded's own**, as the hub rule is.
fn lava_hubs(place: Mat4, hull: Hull, axle: &[Vec3; 4], under: [Option<Under>; 4], inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> [Option<Under>; 4] {
    let over = super::vehicle_righting::overturned(place) && (super::vehicle_seated::overturned(place) || under.iter().any(Option::is_some));
    if !over {
        return under;
    }
    let righted = super::vehicle_righting::upright_pose(place, hull);
    hubs_under(&axle.map(|p| righted.transform_point3(p)), inside)
}

/// The highest points of a hummer's body where it stands or lies at `place`: those of its collision mesh (`solid`, `Vehicle::solid`) and of
/// its cab's drawn top (`CAB_TOP`) within `TOP_LEVEL` of the highest of them, in the world. A gun or an aerial is in neither. A level
/// hummer's is the roof's four corners, a tilted one's an edge or a corner of the body, whichever stands highest, one on its side its upper
/// flank (about 3.45 m over the ground it lies on) and one on its roof its underside (about 2.26 m).
fn body_top(place: Mat4, solid: &[Vec3]) -> Vec<Vec3> {
    let at: Vec<Vec3> = solid.iter().chain(CAB_TOP.iter()).map(|&p| place.transform_point3(p)).collect();
    let highest = at.iter().fold(f32::MIN, |h, p| h.max(p.y));
    at.into_iter().filter(|p| p.y >= highest - TOP_LEVEL).collect()
}

/// The liquid over the whole top of a hummer's body (`top`, `body_top`), by `inside` (as `hubs_under`'s): every one of its highest points
/// is under a liquid, so none of the hummer shows. None when any of them is over the surface.
fn over_the_top(top: &[Vec3], inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> Option<LiquidType> {
    top.iter().map(|&p| inside(p).map(|(_, t)| t)).collect::<Option<Vec<_>>>()?.first().copied()
}

/// Why a hummer floods (`floods`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Why {
    /// a hub of it is in a liquid that burns the engine at the hubs (`stalls_at_hubs`): the liquid's type
    Hubs(i64),
    /// the liquid is over the top of its hull (`over_the_top`): the liquid's type
    Under(i64),
}

/// Whether, and why, a hummer floods with the hubs `under` a liquid (`lava_hubs`) and the liquid `over` its top (`over_the_top`): a hub in
/// lava (`stalls_at_hubs`), or the liquid, whichever it is, over its top. A hub in any other liquid floods nothing: it wades.
fn floods(under: &[Option<Under>; 4], over: Option<LiquidType>) -> Option<Why> {
    under.iter().flatten().find(|u| stalls_at_hubs(u.liquid.kind)).map(|u| Why::Hubs(u.liquid.kind)).or_else(|| over.map(|t| Why::Under(t.kind)))
}

/// The height of the hull's top over a hummer's hubs (m, in its own frame): `CAB_TOP` above the mean of `axle` (`Rig::axle`), 1.84 m on
/// the hummer.
pub(super) fn top_over_hubs(axle: &[Vec3; 4]) -> f32 {
    CAB_TOP[0].y - axle.iter().map(|a| a.y).sum::<f32>() / 4.0
}

/// The part of the whole drag of a hub with the liquid's surface `over` m over it, `span` the height of the hull's top over the hubs
/// (`top_over_hubs`): `WADE_AT_HUBS` with the surface just over it, growing evenly to 1 at the top.
pub(super) fn hub_drag(over: f32, span: f32) -> f32 {
    WADE_AT_HUBS + (1.0 - WADE_AT_HUBS) * (over / span).clamp(0.0, 1.0)
}

/// How strongly a liquid drags a wading hummer (`wade_drag`), 0..1: the mean over its four hubs of each's part (`hub_drag`), nothing for a
/// hub over the surface. So a hummer wades slower the deeper it is.
fn wade_strength(under: &[Option<Under>; 4], span: f32) -> f32 {
    under.iter().flatten().map(|u| hub_drag(u.surface - u.hub.y, span)).sum::<f32>() / 4.0
}

/// What a wading hummer's speeds are multiplied by in a frame of `dt` s at `strength` (`wade_strength`), at `speed` m/s:
/// 1 / (1 + (`WADE_LINEAR` + `WADE_QUADRATIC` x speed) x strength x dt). **Invented** (see the numbers); implicit, as `drag`, so it never
/// reverses it, and nothing at a standstill, so it never holds an engine that pushes.
pub(super) fn wade_drag(speed: f32, strength: f32, dt: f32) -> f32 {
    1.0 / (1.0 + (WADE_LINEAR + WADE_QUADRATIC * speed) * strength * dt)
}

/// The part of the drag (`wade_strength`) a wading hummer feels while the slope it climbs pulls at `climb` m/s^2 against the way it goes
/// (`Driving::climb`): all of it on the level, across a slope and down one, less the steeper it climbs, none from `WADE_CLIMB` on.
/// **Invented** (see it).
pub(super) fn climb_share(climb: f32) -> f32 {
    (1.0 - climb / WADE_CLIMB).clamp(0.0, 1.0)
}

/// Whether a hub that went under is still in the liquid: under, or less than `HUB_OUT` over its surface (`inside` as `hubs_under`'s).
fn holding(hub: Vec3, inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> bool {
    inside(hub - Vec3::Y * HUB_OUT).is_some()
}

/// Whether the bow wave of a hummer may burst again at sim time `now` after its last ones (`last`: when the last was and how many there
/// have been): at once for the first, then every `WAVE_EVERY` s for the plunge's `PLUNGE_WAVES`, then every `WADE_WAVE_EVERY` s.
fn wave_due(last: Option<(f32, u32)>, now: f32) -> bool {
    last.is_none_or(|(at, n)| now - at >= if n < PLUNGE_WAVES { WAVE_EVERY } else { WADE_WAVE_EVERY })
}

/// The last ring a hub under a liquid made (a wade entry's: FUN_00222310, FUN_00221ec0): where its surface point was and when (sim time);
/// the entry's first is where it went under.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ring {
    at: Vec3,
    time: f32,
}

/// The ring a hub's surface point `p` makes at sim time `now` after its last (`last`) in a liquid `t`, if it does (FUN_00221ec0, 0x222008,
/// as play_liquids.rs `wade` has it): more than `RING_EVERY` s since the last, and `p` more than `t.ring_distance` from where it rang and not
/// straight above or below it. Gives the way the ring faces (the level part of the move, unit), the effect's user parameter
/// (clamp((moved - ring_distance) / TICK x ring_scale, 0, 1)) and how far the point moved.
fn next_ring(last: Ring, p: Vec3, now: f32, t: &LiquidType) -> Option<(Vec3, f32, f32)> {
    if now - RING_EVERY <= last.time {
        return None;
    }
    let d = p - last.at;
    let moved = d.length();
    if moved <= t.ring_distance || (d.x == 0.0 && d.z == 0.0) {
        return None;
    }
    let sp = ((moved - t.ring_distance) / shots::TICK * t.ring_scale).clamp(0.0, 1.0);
    Some((Vec3::new(d.x, 0.0, d.z).normalize(), sp, moved))
}

/// What `flood` remembers of a hummer in a liquid, wading or flooded, between frames.
#[derive(Clone, Copy, Debug, Default)]
struct Wet {
    /// the hummer's level object
    object: u32,
    /// its hubs that are in a liquid (`holding`), with the last ring of each (None: out of it)
    rings: [Option<Ring>; 4],
    /// when its last bow wave burst (sim time) and how many there have been (`bow_wave`, `wave_due`)
    waves: Option<(f32, u32)>,
    /// when its last wading line was in the log (sim time)
    logged: f32,
}

/// The flood's state for the map: what `flood` remembers between frames. The map's (`leave_map`).
#[derive(Resource, Default)]
struct Flood {
    /// each hummer's place the last time it was looked at (its level object): one that hasn't moved is not looked at again before it floods
    seen: Vec<(u32, Mat4)>,
    /// the own memory of each hummer in a liquid (`Wet`: its hubs' last rings and its last bow wave), made when a hub first goes under; a
    /// wading hummer's is dropped when its hubs are all out, so that going in again splashes again, a flooded one's is kept to the map's end
    /// (`forget`)
    wet: Vec<Wet>,
}

/// The flood's system, in the ride's schedule after the view (play_vehicle_camera.rs `place_view`, so after the drive): see the module notes.
pub fn plugin(app: &mut App) {
    app.init_resource::<Flood>()
        .add_systems(VehicleUpdate, flood.after(super::vehicle_camera::place_view).after_ignore_deferred(super::vehicle_sound::hum)
            .after_ignore_deferred(super::vehicle_horn::sound).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), leave_map);
}

/// Leaving the map (a level's end, a restart, a quit): no hummer is flooded and nothing is remembered of the last one's. A system of its own on
/// `OnExit(Playing)` and not a call from play.rs `end_play`, as play_vehicle_horn.rs `leave_map` is, so that no shared signature moves.
fn leave_map(mut state: ResMut<Flood>) {
    forget(&mut state);
}

/// A squad deathmatch's next round (#800, play_round_hummers.rs puts the map's hummers back where they were placed): the flood starts
/// over as at a map's start (`forget`), so none of them is flooded and the next `flood` looks at each one afresh.
pub(super) fn round_reset(world: &mut World) {
    forget(&mut world.resource_mut::<Flood>());
}

/// The map's end for the flood: the flood's memory starts over and the list of flooded hummers is emptied (`FLOODED`), so a map loaded after
/// has no hummer flooded and no stale look at a hummer of the last map's (a level's own objects are numbered again: `Vehicle::object`).
fn forget(state: &mut Flood) {
    *state = Flood::default();
    if let Ok(mut f) = FLOODED.lock() {
        f.clear();
    }
    if let Ok(mut f) = WET.lock() {
        f.clear();
    }
}

/// The frame's flood: the map's hummers in the map's liquids (`flood_among`). Nothing while the game's clock is stopped.
fn flood(time: Res<Time>, usables: Option<Res<super::usables::Usables>>, mut driving: ResMut<Driving>, mut player: ResMut<Player>, mut state: ResMut<Flood>) {
    let dt = frame_dt(&time);
    let (Some(a), Some(usables)) = (world::arena(), usables) else { return };
    if dt <= 0.0 {
        return;
    }
    flood_among(usables.vehicles(), dt, |p| a.liquid_inside(p), &mut driving, &mut player, &mut state);
}

/// `flood` over a frame of `dt` s for the hummers `hummers`, in the liquids `liquid` gives (`Arena::liquid_inside`; the tests' own): for each
/// with wheels that has moved since it was last looked at (the first time too) or has flooded already, which of its hubs are under a liquid
/// where it stands, however it is tilted (`hubs_under`), and whether the liquid is over its top (`over_the_top`); it floods if a hub is in
/// lava (`lava_hubs`) or the liquid is over its top (`floods`, `set_flooded`, logged), or it wades. Each hub going under splashes (if it
/// moves at the type's `splash_speed`: `liquids::splash`) and rings as it goes (`next_ring`), the bow wave bursts while it is fast enough,
/// and the liquid drags it: a flooded one (or a wreck) to a stop (`drag`, `Driving::slow`), a wading one as deep as it is in
/// (`wade_drag`, `Driving::wade`). The effects and sounds are queued on the player's (`Player::splashes`, `world_sounds`:
/// play.rs spawns and plays them next frame).
fn flood_among<'a>(hummers: impl Iterator<Item = &'a Vehicle>, dt: f32, liquid: impl Fn(Vec3) -> Option<(u32, f32, LiquidType)>,
                   driving: &mut Driving, player: &mut Player, state: &mut Flood) {
    let (now, log) = (player.sim_time, std::env::var("BF_VEHICLE_LOG").is_ok());
    let inside = |p: Vec3| liquid(p).map(|(_, surface, t)| (surface, t));
    for v in hummers {
        let Some(rig) = v.rig.as_ref() else { continue };
        let (object, place) = (v.object as u32, v.place());
        let moved = match state.seen.iter_mut().find(|s| s.0 == object) {
            Some(s) => std::mem::replace(&mut s.1, place) != place,
            None => {
                state.seen.push((object, place));
                true
            }
        };
        let was = flooded(object);
        // (one being righted, #635, is looked at once it has landed: on the way its hubs pass through what it lay in)
        if !was && (!moved || driving.flipping(object)) {
            continue;
        }
        let hubs = rig.axle.map(|p| place.transform_point3(p));
        let under = hubs_under(&hubs, inside);
        let judged = lava_hubs(place, v.hull, &rig.axle, under, inside);
        let k = state.wet.iter().position(|w| w.object == object);
        // (a hub that went under counts until it has come `HUB_OUT` out again)
        let held: [bool; 4] = std::array::from_fn(|i| under[i].is_some() || (k.is_some_and(|k| state.wet[k].rings[i].is_some()) && holding(hubs[i], inside)));
        // (one on its roof in lava has its hubs in the air and floods: `lava_hubs`)
        if !held.contains(&true) && !was && floods(&judged, None).is_none() {
            if let Some(k) = k {
                state.wet.remove(k);
                if log {
                    println!("t {now:.2}: {} is out of the liquid at {:.2}", vehicles::name_of(v.name), place.w_axis.truncate());
                }
            }
            set_wet(object, false);
            continue;
        }
        set_wet(object, held.contains(&true));
        let count = under.iter().flatten().count();
        let speed = driving.speed_of(object).unwrap_or(0.0);
        let name = vehicles::name_of(v.name);
        let k = k.unwrap_or_else(|| {
            // (a hummer that comes in under `WAVE_FROM`, or is found standing in it, has no plunge: any wave of its later is a wading one)
            let waves = (speed < WAVE_FROM).then_some((f32::MIN, PLUNGE_WAVES));
            state.wet.push(Wet { object, waves, logged: now, ..default() });
            if log && !was && count > 0 {
                let kind = under.iter().flatten().next().map(|u| u.liquid.kind).unwrap_or_default();
                println!("t {now:.2}: {name} goes into a liquid at {:.2}, moving {speed:.2} m/s: liquid type {kind} is over {count} of its hubs", place.w_axis.truncate());
            }
            state.wet.len() - 1
        });
        let top = body_top(place, &v.solid);
        // (only what has a hub under can have its top under: the top is over the hubs)
        let over = if count > 0 { over_the_top(&top, inside) } else { None };
        if !was {
            if let Some(why) = floods(&judged, over) {
                set_flooded(object);
                if log {
                    let (by, why) = match why {
                        Why::Hubs(kind) => (&judged, format!("liquid type {kind} is over {} of its hubs{}", judged.iter().flatten().count(),
                                                             if super::vehicle_righting::overturned(place) { " as it would stand once righted" } else { "" })),
                        Why::Under(kind) => (&under, format!("liquid type {kind} is over the top of its hull ({:.2} m over its origin)", top[0].y - place.w_axis.y)),
                    };
                    let which: Vec<String> = by.iter().enumerate().filter_map(|(i, u)| u.map(|u| format!("{} {:.2} m under", WHEELS[i], u.surface - u.hub.y))).collect();
                    println!("t {now:.2}: {name} floods at {:.2}, moving {speed:.2} m/s: {why} ({}); its engine stalls for good", place.w_axis.truncate(), which.join(", "));
                }
            }
        }
        let flooded = flooded(object);
        let (entries, waves) = {
            let w = &mut state.wet[k];
            (&mut w.rings, &mut w.waves)
        };
        for (i, hub) in under.iter().enumerate() {
            match (hub, entries[i]) {
                // (a hub going under: it splashes big at the surface over it, if the hummer moves fast enough, and starts to ring from there)
                (Some(u), None) => {
                    let at = Vec3::new(u.hub.x, u.surface, u.hub.z);
                    entries[i] = Some(Ring { at, time: now });
                    let t = &u.liquid;
                    if speed >= t.splash_speed {
                        liquids::splash(player, t, LIQUID_BIG_SPLASH, at);
                        if log {
                            println!("t {now:.2}: {name} hub {} goes under at {at:.2}: a big splash, effect h_{:08x}, sound {:08x}", WHEELS[i], t.effects[LIQUID_BIG_SPLASH], t.sounds[LIQUID_BIG_SPLASH]);
                        }
                    } else if log {
                        println!("t {now:.2}: {name} hub {} goes under at {at:.2}: no splash, {speed:.2} m/s is under the type's {} m/s", WHEELS[i], t.splash_speed);
                    }
                }
                // (a hub under: it rings where its surface point has moved)
                (Some(u), Some(last)) => {
                    let at = Vec3::new(u.hub.x, u.surface, u.hub.z);
                    if let Some((way, sp, moved)) = next_ring(last, at, now, &u.liquid) {
                        let ring = u.liquid.effects[LIQUID_WADE];
                        if ring != 0 {
                            player.splashes.push((Transform::from_translation(at).looking_to(way, Vec3::Y), ring, sp));
                            if log {
                                println!("t {now:.2}: {name} hub {} rings the liquid at {at:.2} (moved {moved:.2} m): effect h_{ring:08x} at {sp:.2}", WHEELS[i]);
                            }
                        }
                        entries[i] = Some(Ring { at, time: now });
                    }
                }
                // (a hub come out: its entry is gone, as a wade entry goes when its part comes out)
                (None, Some(_)) => {
                    if !held[i] {
                        entries[i] = None;
                    }
                }
                (None, None) => {}
            }
        }
        // (the bow wave: while it moves fast enough, `wave_due`)
        if let Some(strength) = wave_strength(speed).filter(|_| count > 0 && wave_due(*waves, now)) {
            let (first, back) = (waves.is_none(), driving.backs(object));
            let made = bow_wave(player, &liquid, place, &wet_line(&v.hull, &rig.axle, back), strength, first);
            // (a hub can be under with no point of the hull's outline in the liquid: that is no wave, and the next frame looks again)
            if made.points > 0 {
                let n = waves.map_or(0, |(_, n)| n) + 1;
                *waves = Some((now, n));
                if log {
                    println!("t {now:.2}: {name}'s bow wave {n}{}: {} points in the liquid with {} jets, {} clouds and {} rings, at strength {strength:.2} ({speed:.2} m/s), user parameter {:.2}",
                             if back { " (backing)" } else { "" }, made.points, made.jets, made.clouds, made.points, wave_sp(strength));
                }
            }
        }
        if count > 0 {
            // (a flooded hummer, and a wreck, which has no engine to wade with, are dragged to a stop; a wading one as deep as it is in)
            if flooded || driving.wrecked(object) {
                driving.slow(object, drag(speed, count as f32 / 4.0, dt));
            } else {
                let (scale, _, _) = place.to_scale_rotation_translation();
                let strength = wade_strength(&under, top_over_hubs(&rig.axle) * scale.y) * climb_share(driving.climb(object));
                if log && now - state.wet[k].logged >= WADE_LOG_EVERY {
                    state.wet[k].logged = now;
                    let depth = under.iter().flatten().map(|u| u.surface - u.hub.y).sum::<f32>() / count as f32;
                    let short = under.iter().flatten().next().map(|u| top[0].y - u.surface).unwrap_or_default();
                    println!("t {now:.2}: {name} wades at {:.2}: {depth:.2} m over its hubs, its top {short:.2} m over the surface, drag strength {strength:.2}, {speed:.2} m/s",
                             place.w_axis.truncate());
                }
                // (`wade`, not `slow`: the water's cost of its run-up is given back over a crest, #1021)
                driving.wade(object, wade_drag(speed, strength, dt));
            }
        }
    }
}

/// How strong the bow wave of a hummer moving at `speed` m/s is, 0 to 1: nothing under `WAVE_FROM`, then growing evenly to the whole at
/// `WAVE_FULL`. **Invented** (the speeds' own notes).
fn wave_strength(speed: f32) -> Option<f32> {
    (speed >= WAVE_FROM).then(|| ((speed - WAVE_FROM) / (WAVE_FULL - WAVE_FROM)).clamp(0.0, 1.0))
}

/// How many of the hull's wet-line points (`wet_line`) a wave of `strength` bursts at, at the most: the nose's alone at the weakest, every
/// one at the whole, rounded between.
fn burst_count(strength: f32) -> usize {
    1 + (strength.clamp(0.0, 1.0) * (WET_POINTS - 1) as f32).round() as usize
}

/// The effect's user parameter of a bow wave of `strength` (`WAVE_SP`).
fn wave_sp(strength: f32) -> f32 {
    WAVE_SP.0 + (WAVE_SP.1 - WAVE_SP.0) * strength.clamp(0.0, 1.0)
}

/// A point of the hull's wet line (`wet_line`). Each makes a jet (the type's `LIQUID_SHOT` effect: the one a bullet makes striking the liquid,
/// a narrow cone of 13.5 degrees that leaves at 3.5 m/s and slows, and puffs of an alpha of 0.69 where the big splash's are 0.22) and, where
/// it is on a flank, a fan of jets at other leans and heights and a cloud (a burst of the type's big splash, a wider and slower cone).
#[derive(Clone, Copy, Debug, PartialEq)]
struct WetPoint {
    /// where it is, in the hummer's own frame (x across, -z the front), at the hubs' height
    at: Vec3,
    /// the way the spray there leans, a level unit vector in the hummer's frame: where the water is thrown
    lean: Vec3,
    /// how far it leans (degrees: `LEAN_NOSE`, `LEAN_FLANK`)
    degrees: f32,
    /// whether it has a fan (`fan`) of jets, as strong a wave as there is, and a cloud, and not one jet alone
    full: bool,
}

/// The points of a hull's outline the bow wave bursts at, in the hummer's frame, at the hubs' height (`axle`, in `Rig::axle`'s order), the
/// nearest the bow first so that the weakest wave has the nose's and the strongest every one: the nose's middle, both flanks at the front
/// wheels, the nose's two corners, both flanks at the middle and both at the rear wheels. The flanks have the fan and the cloud (the
/// chase camera sees them beside the hull), the nose's points one jet each (the hull hides them). **Invented** (the product owner asked for
/// bursts "along both flanks and the nose"): the corners are at 0.6 of the hull's half width, the flanks at the wheels' z and midway. The
/// bow is the end that goes first: of a hummer going `back` the same line runs from its tail to its front, its spray leaning that way.
fn wet_line(hull: &Hull, axle: &[Vec3; 4], back: bool) -> [WetPoint; WET_POINTS] {
    let y = (axle[0].y + axle[1].y) * 0.5;
    let (front, rear) = ((axle[0].z + axle[1].z) * 0.5, (axle[2].z + axle[3].z) * 0.5);
    let (mid, middle) = ((front + rear) * 0.5, (hull.lo.x + hull.hi.x) * 0.5);
    // (the way it goes along its length, and what goes first: the end, the wheels nearest it and the others)
    let (ahead, nose, front, rear) = if back { (1.0, hull.hi.z, rear, front) } else { (-1.0, hull.lo.z, front, rear) };
    let (left, right) = (hull.lo.x, hull.hi.x);
    let corner = |side: f32| middle + (if side < 0.0 { left } else { right } - middle) * 0.6;
    let (forward, out) = (Vec3::Z * ahead, |side: f32| Vec3::new(side, 0.0, 0.3 * ahead).normalize());
    let flank = |x: f32, z: f32, side: f32| WetPoint { at: Vec3::new(x, y, z), lean: out(side), degrees: LEAN_FLANK, full: true };
    let bow = |x: f32, lean: Vec3, full: bool| WetPoint { at: Vec3::new(x, y, nose), lean, degrees: LEAN_NOSE, full };
    [
        bow(middle, forward, false),
        flank(left, front, -1.0),
        flank(right, front, 1.0),
        bow(corner(-1.0), Vec3::new(-0.5, 0.0, ahead).normalize(), false),
        bow(corner(1.0), Vec3::new(0.5, 0.0, ahead).normalize(), false),
        flank(left, mid, -1.0),
        flank(right, mid, 1.0),
        flank(left, rear, -1.0),
        flank(right, rear, 1.0),
    ]
}

/// The jets at a point leaning `degrees`, each as (its lean in degrees from upright, how much higher than `BOW_LIFT` it starts): the one jet
/// `FAN` starts with, and for a point with a fan (`WetPoint::full`) one more for each fifth of the strength a wave has, up to `FAN`'s five
/// at the whole.
fn fan(degrees: f32, full: bool, strength: f32) -> Vec<(f32, f32)> {
    let n = if full { 1 + (strength * FAN.len() as f32).floor().clamp(0.0, (FAN.len() - 1) as f32) as usize } else { 1 };
    FAN[..n].iter().map(|(lean, lift)| (degrees * lean, *lift)).collect()
}

/// What a bow wave made, for the log: how many of its wet line's points were in the liquid, and the jets and the clouds it spawned there (it
/// also rings the surface once at each point).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Made {
    points: usize,
    jets: usize,
    clouds: usize,
}

/// One bow wave of a hummer at `place`: for each of the first `burst_count(strength)` of the points of its wet line `line` that are in a
/// liquid (`inside`: `Arena::liquid_inside` at the hubs' height, the flood's own test; so one whose bow is out of the water already bursts
/// where its flanks still are in it), the type's own effects over the surface there
/// (`BOW_LIFT`) **drawn without their rings** (`liquids::spray_above`: an effect's ring is born where it starts, so the ring of a jet started
/// up there hung in the air, a column of flat rings along the flank, the review's visual flaw): its jet (`LIQUID_SHOT`) leaning along the way
/// the water is thrown (`WetPoint::degrees`), a fan of them at other leans and heights where the point has one (`fan`), and its cloud
/// (`LIQUID_BIG_SPLASH`, at `wave_sp`) at the point's lean; **the wade ring on the surface at each point**, facing the way the hummer goes
/// (the line's first point's: `wet_line`), so that the water round the hull is ringed all along it (the wave's only rings, all on the
/// surface); and, in the first wave of a plunge (`first`), the type's big-splash sound at its first three bursts (of a hummer going in
/// nose first, the nose and both front flanks). What it made.
fn bow_wave(player: &mut Player, inside: impl Fn(Vec3) -> Option<(u32, f32, LiquidType)>, place: Mat4, line: &[WetPoint; WET_POINTS], strength: f32, first: bool) -> Made {
    let sp = wave_sp(strength);
    let ahead = place.transform_vector3(line[0].lean);
    let heading = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero();
    let mut made = Made::default();
    for point in line {
        if made.points == burst_count(strength) {
            break;
        }
        let p = place.transform_point3(point.at);
        let Some((_, surface, t)) = inside(p) else { continue };
        let at = Vec3::new(p.x, surface, p.z);
        let lean = place.transform_vector3(point.lean);
        let lean = Vec3::new(lean.x, 0.0, lean.z).normalize_or_zero();
        let tilt = |degrees: f32| Quat::from_rotation_arc(Vec3::Y, (Vec3::Y * degrees.to_radians().cos() + lean * degrees.to_radians().sin()).normalize());
        let from = at + Vec3::Y * BOW_LIFT;
        let jets = fan(point.degrees, point.full, strength);
        for (k, (degrees, lift)) in jets.iter().enumerate() {
            let nudge = Vec3::new(SEED_NUDGE * k as f32, *lift, 0.5 * SEED_NUDGE * k as f32);
            liquids::spray_above(player, &t, LIQUID_SHOT, from + nudge, tilt(*degrees), 1.0);
        }
        if point.full {
            liquids::spray_above(player, &t, LIQUID_BIG_SPLASH, from, tilt(point.degrees), sp);
            made.clouds += 1;
        }
        made.jets += jets.len();
        if first && made.points < 3 && t.sounds[LIQUID_BIG_SPLASH] != 0 {
            liquids::splash_sound(player, &t, LIQUID_BIG_SPLASH, at);
        }
        if t.effects[LIQUID_WADE] != 0 && heading != Vec3::ZERO {
            player.splashes.push((Transform::from_translation(at).looking_to(heading, Vec3::Y), t.effects[LIQUID_WADE], sp));
        }
        made.points += 1;
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests that read or write the process's flood list (`FLOODED`) take this one at a time: `forget` empties the whole list.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    /// A liquid type with the game's ring and splash numbers (0.1 m, 1, 0.4 m/s: `LiquidType`'s doc) for the tests.
    fn water() -> LiquidType {
        LiquidType { kind: 1, ring_distance: 0.1, ring_scale: 1.0, splash_speed: 0.4, big_radius: 0.1, ..Default::default() }
    }

    /// The four hubs of a hummer standing on ground at height `y`, as the model measures them on sdm_e10's: 0.572 m over the ground at the
    /// wheels' x -1.45 / 1.46 and z -2.15 / 2.0 (BF_VEHICLE_LOG's "wheels at").
    fn hubs(y: f32) -> [Vec3; 4] {
        [Vec3::new(-1.449, y + 0.572, -2.146), Vec3::new(1.464, y + 0.572, -2.145), Vec3::new(-1.447, y + 0.572, 2.004), Vec3::new(1.477, y + 0.572, 2.006)]
    }

    /// The liquid is over a hub where the surface is above its centre: a surface 0.5 m up is under every hub (0.572 m), one 0.6 m up is over
    /// them all, and a surface that slopes (a bank) is over the hubs on the low side only. A point over the surface or outside the liquid
    /// (the closure's None) is not under.
    #[test]
    fn a_hub_is_under_where_the_surface_is_over_it() {
        let flat = |surface: f32| move |p: Vec3| (p.y < surface).then_some((surface, water()));
        assert!(hubs_under(&hubs(0.0), flat(0.5)).iter().all(Option::is_none));
        let all = hubs_under(&hubs(0.0), flat(0.6));
        assert!(all.iter().all(Option::is_some));
        assert!((all[0].unwrap().surface - 0.6).abs() < 1e-6 && (all[0].unwrap().hub.y - 0.572).abs() < 1e-6);
        // (a bank: the surface 0.7 m up at the left, 0.3 at the right: the left hubs only)
        let bank = |p: Vec3| { let s = 0.5 - p.x * 0.2; (p.y < s).then_some((s, water())) };
        let on_bank: Vec<bool> = hubs_under(&hubs(0.0), bank).iter().map(Option::is_some).collect();
        assert_eq!(on_bank, [true, false, true, false]);
        // (no liquid anywhere)
        assert!(hubs_under(&hubs(0.0), |_| None).iter().all(Option::is_none));
    }

    /// The water's drag is none with no hub under, grows with the hubs under and with the speed, and is a share of the speed that never goes
    /// below nothing whatever the step is.
    #[test]
    fn the_drag_grows_with_the_hubs_and_the_speed() {
        assert_eq!(drag(11.0, 0.0, 1.0 / 15.0), 1.0);
        let (one, all) = (drag(11.0, 0.25, 1.0 / 15.0), drag(11.0, 1.0, 1.0 / 15.0));
        assert!(all < one && one < 1.0 && all > 0.0, "{one} {all}");
        assert!(drag(11.0, 1.0, 1.0 / 15.0) < drag(2.0, 1.0, 1.0 / 15.0));
        for dt in [1.0 / 120.0, 1.0 / 15.0, 0.5, 5.0, 100.0] {
            let f = drag(30.0, 1.0, dt);
            assert!(f > 0.0 && f < 1.0, "step {dt}: {f}");
        }
    }

    /// The numbers' own claim: a hummer at 11 m/s (what the pond's drive reaches the water at) with every hub under is down to under 1 m/s in
    /// 1.5 s and has gone less than 5 m, at the capture's 15 Hz and at a 60 Hz screen's step alike (the drag is implicit).
    #[test]
    fn a_hummer_plowing_in_is_stopped_in_a_few_metres() {
        for dt in [1.0 / 15.0, 1.0 / 60.0] {
            let (mut v, mut went, mut t) = (11.0f32, 0.0f32, 0.0f32);
            while t < 1.5 - 1e-4 {
                v *= drag(v, 1.0, dt);
                went += v * dt;
                t += dt;
            }
            assert!(v < 1.0 && went < 5.0 && went > 1.0, "step {dt}: {v} m/s after 1.5 s, {went} m gone");
        }
    }

    /// A hub rings once it has gone `RING_EVERY` s from its last ring and its surface point has moved over the type's 0.1 m from it, facing the
    /// level part of the move, at the user parameter (moved - 0.1) / (1/30) x the scale clamped to 0..1; not at a stand, not before the time
    /// and not for a move straight up or down.
    #[test]
    fn a_hub_rings_when_it_has_moved_and_the_time_has_passed() {
        let t = water();
        let last = Ring { at: Vec3::new(10.0, 15.2, 5.0), time: 1.0 };
        // (0.5 m on, 0.25 s later: a ring facing +x at full strength, (0.5 - 0.1) x 30 over 1)
        let (way, sp, moved) = next_ring(last, Vec3::new(10.5, 15.2, 5.0), 1.25, &t).expect("a ring");
        assert!((way - Vec3::X).length() < 1e-6 && sp == 1.0 && (moved - 0.5).abs() < 1e-6);
        // (0.11 m on: just over the distance, the parameter (0.11 - 0.1) x 30 = 0.3)
        let (_, sp, _) = next_ring(last, Vec3::new(10.0, 15.2, 5.11), 1.25, &t).expect("a short ring");
        assert!((sp - 0.3).abs() < 1e-3, "{sp}");
        // (the time: 0.2 s exactly is not over the interval, as the game's `at - 0.2 <= last` has it)
        assert!(next_ring(last, Vec3::new(10.5, 15.2, 5.0), 1.2, &t).is_none());
        assert!(next_ring(last, Vec3::new(10.5, 15.2, 5.0), 1.19, &t).is_none());
        // (not moved the distance, not moved at all, or only up)
        assert!(next_ring(last, Vec3::new(10.05, 15.2, 5.0), 2.0, &t).is_none());
        assert!(next_ring(last, last.at, 2.0, &t).is_none());
        assert!(next_ring(last, Vec3::new(10.0, 15.9, 5.0), 2.0, &t).is_none());
    }

    /// A flooded hummer's driver pushes nothing through the engine (the throttle, the brake and the steering all zero, the driver kept) and
    /// another hummer's controls pass untouched. (Objects of this test's own: the flood list is the process's.)
    #[test]
    fn a_flooded_hummer_has_a_dead_engine() {
        let _only = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let (wet, dry) = (0x7e57_0650, 0x7e57_0651);
        let push = Controls { throttle: 1.0, brake: 0.5, steer: -0.7, driver: true, ..Controls::default() };
        assert_eq!(engine(wet, push), push);
        assert!(!flooded(wet));
        set_flooded(wet);
        set_flooded(wet);
        assert!(flooded(wet) && !flooded(dry));
        assert_eq!(engine(wet, push), Controls { driver: true, ..Controls::default() });
        assert_eq!(engine(wet, Controls::default()), Controls::default());
        assert_eq!(engine(dry, push), push);
        // (once only in the list)
        assert_eq!(FLOODED.lock().unwrap().iter().filter(|&&o| o == wet).count(), 1);
        FLOODED.lock().unwrap().retain(|&o| o != wet);
        assert!(!flooded(wet));
    }

    /// The map's end starts the flood over (`forget`, on `OnExit(Playing)`): a hummer flooded in the map that ended is not flooded in the next
    /// (the level's objects are numbered again, so the same number is another hummer), its engine takes the driver's controls again, and the
    /// memory of where each hummer was last looked at and of its hubs' rings is gone, so the new map's hummer is looked at afresh and one
    /// that is flooded when it is first seen floods at once. (The game's level reload wasn't reachable from the demo's hooks: BF_TEST_LEVEL
    /// doesn't switch maps; this is the unit-level check of what the reload does to the state.)
    #[test]
    fn a_new_map_starts_with_no_hummer_flooded() {
        let _only = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let object = 0x7e57_0652;
        let push = Controls { throttle: 1.0, brake: 0.0, steer: 0.3, driver: true, ..Controls::default() };
        let mut state = Flood::default();
        set_flooded(object);
        state.seen.push((object, Mat4::IDENTITY));
        state.wet.push(Wet { object, rings: [Some(Ring { at: Vec3::new(1.0, 2.0, 3.0), time: 4.0 }), None, None, None], waves: Some((4.0, 3)), ..Default::default() });
        assert!(flooded(object));
        assert_ne!(engine(object, push), push);
        forget(&mut state);
        assert!(!flooded(object) && state.seen.is_empty() && state.wet.is_empty());
        assert_eq!(engine(object, push), push, "the driver's controls reach the engine again");
        // (a second map's end with nothing flooded is nothing)
        forget(&mut state);
        assert!(!flooded(object));
    }

    /// The bow wave's strength by speed: none under `WAVE_FROM` (a creep at 2.65 m/s, the speed a throttle of 0.16 holds, makes none, nor does
    /// a halt), the weakest wave at it, the whole from `WAVE_FULL` up, growing evenly between and never past 1.
    #[test]
    fn the_bow_wave_grows_with_the_speed_from_a_jog_to_a_run() {
        assert_eq!(wave_strength(0.0), None);
        assert_eq!(wave_strength(2.65), None);
        assert_eq!(wave_strength(WAVE_FROM - 0.01), None);
        assert_eq!(wave_strength(WAVE_FROM), Some(0.0));
        assert!((wave_strength((WAVE_FROM + WAVE_FULL) * 0.5).unwrap() - 0.5).abs() < 1e-6);
        assert_eq!(wave_strength(WAVE_FULL), Some(1.0));
        assert_eq!(wave_strength(15.3), Some(1.0), "the pond ride's top speed is the whole wave");
        let steps: Vec<f32> = (0..=20).map(|i| wave_strength(WAVE_FROM + (WAVE_FULL - WAVE_FROM) * i as f32 / 20.0).unwrap()).collect();
        assert!(steps.windows(2).all(|w| w[0] < w[1]), "a faster hummer makes a stronger wave");
        // (the user parameter and the point count follow it: the weakest wave is the nose's alone at the slow parameter, the whole one every point at the whole)
        assert_eq!(burst_count(0.0), 1);
        assert_eq!(burst_count(1.0), WET_POINTS);
        assert!(burst_count(0.5) > 1 && burst_count(0.5) < WET_POINTS);
        assert_eq!((burst_count(-1.0), burst_count(2.0)), (1, WET_POINTS), "the strength is held to 0..1");
        assert!((0..=10).map(|i| burst_count(i as f32 / 10.0)).collect::<Vec<_>>().windows(2).all(|w| w[0] <= w[1]));
        assert_eq!((wave_sp(0.0), wave_sp(1.0)), WAVE_SP);
        assert!((wave_sp(0.5) - (WAVE_SP.0 + WAVE_SP.1) * 0.5).abs() < 1e-6);
    }

    /// The wet line on the sdm_e10 hummer's measured hull (x -1.72..1.73, z -2.88..2.97 in its frame, front -z; hubs at z -2.15 and 2.0): nine
    /// points at the hubs' height, the nose's middle first and all inside the hull's outline, the flank points on the hull's sides at the
    /// wheels' z and midway, each leaning level and a unit vector's length, the nose's forward and the flanks' outward, and the flanks (the ones
    /// with the fan and the cloud) are six and the nose's three.
    #[test]
    fn the_wet_line_runs_along_the_nose_and_both_flanks() {
        let hull = Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };
        let axle = hubs(0.0);
        let line = wet_line(&hull, &axle, false);
        assert_eq!(line.len(), WET_POINTS);
        assert!((line[0].at - Vec3::new(0.005, 0.572, -2.88)).length() < 1e-4, "the nose's middle comes first, the weakest wave's one point: {:?}", line[0]);
        for p in &line {
            assert!(p.at.x >= hull.lo.x && p.at.x <= hull.hi.x && p.at.z >= hull.lo.z && p.at.z <= hull.hi.z, "{p:?} is outside the hull");
            assert!((p.at.y - 0.572).abs() < 1e-3, "at the hubs' height");
            assert!(p.lean.y == 0.0 && (p.lean.length() - 1.0).abs() < 1e-5, "{p:?} leans level, as a unit vector");
        }
        let flanks: Vec<&WetPoint> = line.iter().filter(|p| p.full).collect();
        assert_eq!(flanks.len(), 6, "both flanks at the front wheels, the middle and the rear wheels");
        assert!(flanks.iter().all(|p| p.at.x == hull.lo.x || p.at.x == hull.hi.x), "on the hull's sides");
        assert!(flanks.iter().all(|p| p.lean.x.signum() == p.at.x.signum() && p.degrees == LEAN_FLANK), "thrown outward");
        let mut zs: Vec<f32> = flanks.iter().map(|p| p.at.z).collect();
        zs.sort_by(f32::total_cmp);
        zs.dedup();
        assert_eq!(zs.len(), 3);
        assert!((zs[0] - (-2.146 - 2.145) * 0.5).abs() < 1e-3 && (zs[2] - (2.004 + 2.006) * 0.5).abs() < 1e-3 && zs[0] < zs[1] && zs[1] < zs[2], "the wheels' z and midway: {zs:?}");
        let nose: Vec<&WetPoint> = line.iter().filter(|p| !p.full).collect();
        assert_eq!(nose.len(), 3);
        assert!(nose.iter().all(|p| p.at.z == hull.lo.z && p.lean.z < 0.0 && p.degrees == LEAN_NOSE), "on the nose, thrown forward");
        // (the first of the wave is wetted first: the nose's middle, then the front wheels' flanks, the nearest the bow)
        assert!(line[1].at.z < line[5].at.z && line[5].at.z < line[7].at.z, "the front flanks before the middle's before the rear's");
    }

    /// Of a hummer that backs, the tail goes first: the same line from its tail to its front, thrown the way it goes, and the wave's rings face
    /// that way too.
    #[test]
    fn a_backing_hummers_wave_is_at_its_tail() {
        let (line, axle) = (wet_line(&hull(), &hubs(0.0), true), hubs(0.0));
        assert!((line[0].at - Vec3::new(0.005, 0.572, 2.97)).length() < 1e-4 && line[0].lean == Vec3::Z, "the tail's middle comes first: {:?}", line[0]);
        assert!(line.iter().filter(|p| !p.full).all(|p| p.at.z == hull().hi.z && p.lean.z > 0.0), "the tail's points, thrown backward");
        assert!((line[1].at.z - axle[2].z).abs() < 0.01 && line[1].at.z > line[5].at.z && line[5].at.z > line[7].at.z, "the rear wheels' flanks first");
        assert!(line.iter().filter(|p| p.full).all(|p| p.lean.x.signum() == p.at.x.signum() && p.lean.z > 0.0), "the flanks' outward and backward");
        // (its rings, and those of one going forward, by the way each goes)
        let t = LiquidType { effects: [11, 12, 13, 14], ..water() };
        for (back, way) in [(false, Vec3::NEG_Z), (true, Vec3::Z)] {
            let mut u = Player::new(1);
            bow_wave(&mut u, |p| (p.y < 1.0).then_some((0u32, 1.0, t)), Mat4::IDENTITY, &wet_line(&hull(), &hubs(0.0), back), 1.0, false);
            assert!(!u.splashes.is_empty() && u.splashes.iter().all(|(at, ..)| (*at.forward() - way).length() < 1e-5), "backing {back}");
        }
    }

    /// The fan: a point with none leans its one jet as it should; one with it has one jet at the weakest wave and five at the whole, each wave
    /// no fewer than the one before; the jets of a fan lean differently (the first at the point's own lean) and none past 90 degrees.
    #[test]
    fn a_flank_throws_a_fan_of_jets_and_the_nose_one() {
        for strength in [0.0, 0.5, 1.0] {
            assert_eq!(fan(LEAN_NOSE, false, strength), vec![(LEAN_NOSE, 0.0)], "the nose has one jet at any strength");
        }
        assert_eq!(fan(LEAN_FLANK, true, 0.0), vec![(LEAN_FLANK, 0.0)]);
        assert_eq!(fan(LEAN_FLANK, true, 1.0).len(), FAN.len());
        let counts: Vec<usize> = (0..=10).map(|i| fan(LEAN_FLANK, true, i as f32 / 10.0).len()).collect();
        assert!(counts.windows(2).all(|w| w[0] <= w[1]) && counts[0] == 1 && counts[10] == FAN.len(), "{counts:?}");
        let whole = fan(LEAN_FLANK, true, 1.0);
        assert_eq!(whole[0], (LEAN_FLANK, 0.0), "the first jet leans as the point does, at the base");
        let mut distinct: Vec<f32> = whole.iter().map(|j| j.0).collect();
        distinct.sort_by(f32::total_cmp);
        distinct.dedup();
        assert_eq!(distinct.len(), whole.len(), "no two jets of a fan lean alike: {whole:?}");
        assert!(whole.iter().all(|(d, _)| *d > 0.0 && *d < 90.0), "all lean over, none past level: {whole:?}");
        assert!(whole.iter().all(|(_, lift)| *lift >= 0.0 && *lift <= 1.0), "started at the base or up to a metre over it: {whole:?}");
        assert!(whole.iter().any(|(_, lift)| *lift >= 0.5), "some start well up, so that the plume stands over the roof: {whole:?}");
    }

    /// What a bow wave queues (the review's visual flaw: a column of flat rings hung one above another along the flank, the rings of the jets and
    /// the clouds started 0.5 m and more over the surface): the jets and the clouds go to `Player::sprays`, drawn without their rings, over the
    /// surface by `BOW_LIFT` at least, and everything in `Player::splashes`, which keeps its rings, is a wade ring on the surface itself, one for
    /// each point in the liquid, at any strength and with the hummer turned; with nothing in the liquid nothing is queued.
    #[test]
    fn a_bow_waves_rings_all_lie_on_the_surface_and_its_jets_have_none() {
        const SURFACE: f32 = 15.22;
        let t = LiquidType { effects: [11, 12, 13, 14], ..water() };
        let hull = Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };
        let line = wet_line(&hull, &hubs(0.0), false);
        // (a hummer on a bed 14 m up: its hubs, 0.57 m over it, are under a surface at 15.22)
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(0.3), Vec3::new(50.0, 14.0, 10.0));
        let inside = |p: Vec3| (p.y < SURFACE).then_some((0u32, SURFACE, t));
        for strength in [0.0, 0.5, 1.0] {
            let mut u = Player::new(1);
            let made = bow_wave(&mut u, inside, place, &line, strength, true);
            assert_eq!(made.points, burst_count(strength), "every point asked for was in the liquid");
            assert_eq!(u.splashes.len(), made.points, "one wade ring at each point");
            assert!(u.splashes.iter().all(|(at, effect, _)| *effect == t.effects[LIQUID_WADE] && at.translation.y == SURFACE), "every ring is on the surface");
            assert_eq!(u.sprays.len(), made.jets + made.clouds);
            assert!(u.sprays.iter().all(|(at, effect, _)| (*effect == t.effects[LIQUID_SHOT] || *effect == t.effects[LIQUID_BIG_SPLASH])
                                        && at.translation.y >= SURFACE + BOW_LIFT), "the jets and the clouds start over it, with no ring");
        }
        let mut u = Player::new(1);
        assert_eq!(bow_wave(&mut u, |_| None, place, &line, 1.0, true), Made::default());
        assert!(u.splashes.is_empty() && u.sprays.is_empty() && u.world_sounds.is_empty(), "nothing in the liquid, nothing made");
    }

    /// The sdm_e10 hummer's measured hull (BF_VEHICLE_LOG's "box": the collision's, top 2.27 m).
    fn hull() -> Hull {
        Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) }
    }

    /// A few points of a body as its collision mesh has them, the nose's and the tail's top edges at 1.2 and 1.6 m and the underside's, under
    /// the cab's drawn top (`CAB_TOP`), and the flanks' at their widest and the underside's lowest, as far as `hull` reaches.
    fn solid() -> Vec<Vec3> {
        let edges = [-1.3f32, 1.3].into_iter().flat_map(|x| [Vec3::new(x, 1.2, -2.88), Vec3::new(x, 1.6, 2.97), Vec3::new(x, 0.01, 0.0)]);
        edges.chain([Vec3::new(-1.72, 1.0, 0.0), Vec3::new(1.73, 1.0, 0.0)]).collect()
    }

    /// A flat liquid of `kind` with its surface at `height`, as `hubs_under` and `over_the_top` take it.
    fn level(kind: i64, height: f32) -> impl Fn(Vec3) -> Option<(f32, LiquidType)> + Copy {
        move |p: Vec3| (p.y < height).then_some((height, LiquidType { kind, ..water() }))
    }

    /// The sdm_e10 hummer (`hull`, `solid`, its axles as `hubs` has them) as the level object `object`, standing or lying at `place`: with no
    /// map loaded it is where its level put it (`Vehicle::place`).
    fn hummer(object: u32, place: Mat4) -> Vehicle {
        let rig = super::super::driving::Rig { axle: hubs(0.0), tyre: [(Vec3::ZERO, Vec3::ZERO); 4], radius: 0.575, rolling: 0.645, axles: None };
        Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: object as usize, rest: place, hull: hull(), solid: solid().into(), drawn: hull(), door_z: -0.42,
                  rig: Some(rig), wreck: None }
    }

    /// What the flood made of a hummer in one frame (`look`).
    struct Look {
        /// it flooded, and it is in the list of those with a hub in a liquid
        flooded: bool,
        wet: bool,
        /// what the flood remembers of it, none if it is out of any liquid
        memory: Option<Wet>,
        /// what the liquid left of its speed (`Driving::slow` or `Driving::wade`), 1 for all of it
        kept: f32,
        /// whether the drag was a wading one's (`Driving::waded`)
        waded: bool,
        /// the player's queues: the splashes and rings, and the sprays
        player: Player,
    }

    /// One frame (1/15 s) of the flood's own look (`flood_among`) at a hummer first seen at `place`, moving at `velocity`, in the liquid
    /// `inside`, its wheels off the ground (`look_on`).
    fn look(place: Mat4, velocity: Vec3, inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> Look {
        look_on(None, place, velocity, inside)
    }

    /// `look` at a hummer whose wheels stand on ground that faces `ground`, if any. One at a time, and the lists are empty after it.
    fn look_on(ground: Option<Vec3>, place: Mat4, velocity: Vec3, inside: impl Fn(Vec3) -> Option<(f32, LiquidType)>) -> Look {
        let _only = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let v = hummer(0x7e57_1003, place);
        let object = v.object as u32;
        let (mut driving, mut player, mut state) = (Driving::of(&v, velocity), Player::new(1), Flood::default());
        if let Some(normal) = ground {
            driving.stand_on(normal);
        }
        flood_among(std::iter::once(&v), 1.0 / 15.0, |p| inside(p).map(|(surface, t)| (0, surface, t)), &mut driving, &mut player, &mut state);
        let kept = driving.speed_of(object).unwrap() / velocity.length();
        let waded = driving.waded(object);
        let seen = Look { flooded: flooded(object), wet: wet(object), memory: state.wet.first().copied(), kept, waded, player };
        forget(&mut state);
        seen
    }

    /// Why a hummer at `place` floods (`floods`) in the liquid `inside`.
    fn judge(place: Mat4, inside: impl Fn(Vec3) -> Option<(f32, LiquidType)> + Copy) -> Option<Why> {
        let axle = hubs(0.0);
        let under = hubs_under(&axle.map(|a| place.transform_point3(a)), inside);
        floods(&under, over_the_top(&body_top(place, &solid()), inside))
    }

    /// The product owner's rule of 2026-12-25 (#1003): a level hummer wades in water, sludge and toxic waste (and the other waters) with
    /// the surface anywhere up to the roof, over the collision's top (2.27 m) too, and floods only when the liquid is over the whole of
    /// the roof (2.41 m). (The hub rule of #650, which it replaces for these, floods at the first of these heights.)
    #[test]
    fn water_floods_a_hummer_only_over_the_top_of_its_hull() {
        for kind in [0, 1, 3, 4, 5] {
            for height in [0.6, 1.5, 1.9, 2.2, 2.3, 2.4] {
                assert_eq!(judge(Mat4::IDENTITY, level(kind, height)), None, "kind {kind} at {height} m: it wades");
            }
            for height in [2.42, 3.0, 10.0] {
                assert_eq!(judge(Mat4::IDENTITY, level(kind, height)), Some(Why::Under(kind)), "kind {kind} at {height} m: submerged");
            }
        }
        // (the roof's four corners are the top of a level hummer, not the collision mesh below)
        let top = body_top(Mat4::IDENTITY, &solid());
        assert_eq!(top.len(), 4);
        assert!(top.iter().all(|p| (p.y - 2.41).abs() < 1e-5), "{top:?}");
        // (half of the roof over the pool is not all of it)
        let half = |p: Vec3| (p.x < 0.0 && p.y < 3.0).then_some((3.0, water()));
        assert_eq!(judge(Mat4::IDENTITY, half), None);
    }

    /// #1021: the drag on a wading hummer goes to its car as a wade (`Driving::wade`), so that what the water holds of its run-up is
    /// counted; a flooded one's is a plain slowing (`Driving::slow`).
    #[test]
    fn the_flood_wades_a_wading_hummer_and_only_slows_a_flooded_one() {
        let seen = look(Mat4::IDENTITY, Vec3::NEG_Z * 6.0, level(1, 0.9));
        assert!(!seen.flooded && seen.kept < 1.0 && seen.waded, "wading: {} kept, waded {}", seen.kept, seen.waded);
        let seen = look(Mat4::IDENTITY, Vec3::NEG_Z * 6.0, level(1, 3.0));
        assert!(seen.flooded && seen.kept < 1.0 && !seen.waded, "flooded: {} kept, waded {}", seen.kept, seen.waded);
    }

    /// Lava keeps the hub rule: it floods a hummer as soon as a hub is under, and not before.
    #[test]
    fn lava_floods_a_hummer_at_its_hubs() {
        assert!(stalls_at_hubs(2) && [0, 1, 3, 4, 5].iter().all(|&k| !stalls_at_hubs(k)));
        assert_eq!(judge(Mat4::IDENTITY, level(2, 0.5)), None, "under the hubs");
        assert_eq!(judge(Mat4::IDENTITY, level(2, 0.6)), Some(Why::Hubs(2)));
        // (and by a single hub of them: a bank of lava on the left alone)
        let bank = |p: Vec3| (p.x < 0.0 && p.y < 0.7).then_some((0.7, LiquidType { kind: 2, ..water() }));
        assert_eq!(judge(Mat4::IDENTITY, bank), Some(Why::Hubs(2)));
    }

    /// A tilted hummer floods by its highest point as it stands, however far it is tilted: nose up 25 degrees the front of the roof shows
    /// over water the level roof would be under, nose up 50 degrees the nose's tip stands higher still. (Past 45 degrees the flood used to
    /// ask how it would stand once righted, on its lowest corner: here its roof 2.8 m under its nose.)
    #[test]
    fn a_tilted_hummer_floods_by_the_highest_point_of_its_body() {
        for (deg, low, high) in [(25.0f32, 2.5, 2.7), (50.0, 2.9, 3.1)] {
            let place = Mat4::from_quat(Quat::from_rotation_x(deg.to_radians()));
            let top = body_top(place, &solid());
            let highest = solid().iter().chain(CAB_TOP.iter()).map(|&p| place.transform_point3(p).y).fold(f32::MIN, f32::max);
            assert!(!top.is_empty() && top.iter().all(|p| p.y >= highest - TOP_LEVEL), "{deg}: {top:?}");
            assert!(low < highest && highest < high, "{deg}: {highest}");
            let floods_at = |surface: f32| look(place, Vec3::NEG_Z, level(1, surface)).flooded;
            assert!(!floods_at(low), "{deg} at {low} m: its front shows");
            assert!(floods_at(high), "{deg} at {high} m: none of it does");
        }
    }

    /// A living hummer on its wheels on a 50 degree bank, its nose up and out of the water and its rear wheels in it, is looked at where it
    /// stands: the two rear hubs alone go under, splash and drag it, at the surface over them, and nothing is under where it would stand
    /// if it were righted on its lowest corner, inside the bank (the sdm_e10 pond's climb-out, the first round's review: both front hubs
    /// "went under" with a big splash 2.4 m inside the bank, and the drag jumped).
    #[test]
    fn a_hummer_on_a_steep_bank_wades_where_its_wheels_are() {
        let place = Mat4::from_quat(Quat::from_rotation_x(50f32.to_radians()));
        let at = hubs(0.0).map(|p| place.transform_point3(p));
        assert!(super::super::vehicle_righting::overturned(place) && at[0].y > 2.0 && at[2].y < -1.1, "{at:?}");
        let t = LiquidType { effects: [11, 12, 13, 14], ..water() };
        const SURFACE: f32 = -1.0;
        let up = place.transform_vector3(Vec3::NEG_Z) * 2.0;
        let seen = look(place, up, |p| (p.y < SURFACE).then_some((SURFACE, t)));
        assert!(seen.wet && !seen.flooded);
        let rings = seen.memory.expect("it wades").rings;
        assert!(rings[0].is_none() && rings[1].is_none(), "the front wheels are 3 m over the water: {rings:?}");
        for i in [2, 3] {
            let ring = rings[i].expect("a rear hub is under");
            assert!((ring.at - Vec3::new(at[i].x, SURFACE, at[i].z)).length() < 1e-4, "over the hub itself: {ring:?}, {}", at[i]);
        }
        let mut splashed: Vec<Vec3> = seen.player.splashes.iter().map(|(at, ..)| at.translation).collect();
        splashed.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(splashed.len(), 2, "a big splash at each rear hub: {splashed:?}");
        assert!(splashed.iter().zip([at[2], at[3]]).all(|(s, h)| (*s - Vec3::new(h.x, SURFACE, h.z)).length() < 1e-4), "{splashed:?}");
        // (the drag of the two hubs, 0.16 m under)
        let strength = (hub_drag(SURFACE - at[2].y, top_over_hubs(&hubs(0.0))) + hub_drag(SURFACE - at[3].y, top_over_hubs(&hubs(0.0)))) / 4.0;
        assert!(strength < 0.11 && (seen.kept - wade_drag(2.0, strength, 1.0 / 15.0)).abs() < 1e-4, "{strength} {}", seen.kept);
        // (with nothing over a hub it is out of the water, though its tail's edge is under)
        let out = look(place, up, level(1, -1.3));
        assert!(!out.wet && !out.flooded && out.memory.is_none() && out.kept == 1.0 && out.player.splashes.is_empty());
    }

    /// The hummer on its side (its left flank down) or on its roof on ground at height 0, as `hull` has its box lie on it.
    fn lying(deg: f32) -> Mat4 {
        let q = Quat::from_rotation_z(deg.to_radians());
        let lowest = hull().corners().iter().map(|c| (q * *c).y).fold(f32::MAX, f32::min);
        Mat4::from_rotation_translation(q, Vec3::Y * -lowest)
    }

    /// An overturned hummer floods in water only when none of it shows as it lies: on its side over 3.45 m of it, on its roof over 2.26. So
    /// one that tips over in water it can stand in once righted isn't flooded (the product owner's rule of 2026-12-10: it can be righted). In
    /// shallow water it wades with the hubs that are in it, the lower two on its side and none on its roof.
    #[test]
    fn an_overturned_hummer_floods_in_water_only_where_none_of_it_shows() {
        for (deg, shows, under) in [(90.0, [0.8, 2.41, 3.4], 3.5), (180.0, [0.8, 1.6, 2.2], 2.3)] {
            for surface in shows {
                assert!(!look(lying(deg), Vec3::X, level(1, surface)).flooded, "{deg} degrees over, {surface} m of water");
            }
            assert!(look(lying(deg), Vec3::X, level(1, under)).flooded, "{deg} degrees over, {under} m of water");
        }
        let side = look(lying(90.0), Vec3::X, level(1, 0.8));
        assert_eq!(side.memory.expect("it wades").rings.map(|r| r.is_some()).iter().filter(|r| **r).count(), 2);
        let roof = look(lying(180.0), Vec3::X, level(1, 0.8));
        assert!(side.wet && side.kept < 1.0 && !roof.wet && roof.memory.is_none() && roof.kept == 1.0);
    }

    /// Lava floods an overturned hummer where its hubs would be in it once righted (0.57 m of it), and spares it in less, on its side with its
    /// lower hubs in it as on its roof with them all in the air; a hummer on its wheels on a steep bank it floods at the hubs themselves.
    #[test]
    fn lava_floods_an_overturned_hummer_by_its_hubs_once_righted() {
        for deg in [90.0, 180.0] {
            assert!(!look(lying(deg), Vec3::X, level(2, 0.4)).flooded, "{deg} degrees over, 0.4 m of lava");
            assert!(look(lying(deg), Vec3::X, level(2, 0.7)).flooded, "{deg} degrees over, 0.7 m of lava");
        }
        assert!(look(lying(90.0), Vec3::X, level(2, 0.4)).wet && !look(lying(180.0), Vec3::X, level(2, 0.7)).wet);
        // (its rear hubs 1.17 m under its origin's height, its tail's edge 2.27)
        let bank = Mat4::from_quat(Quat::from_rotation_x(50f32.to_radians()));
        assert!(!look(bank, Vec3::X, level(2, -1.3)).flooded, "the lava is over its tail's edge alone");
        assert!(look(bank, Vec3::X, level(2, -1.1)).flooded, "over its rear hubs");
    }

    /// A bow wave is made at the points of the hull's outline that are in the liquid, and one that would have none is no wave: it doesn't set
    /// the wave's timer, so the next comes at the first frame that has one.
    #[test]
    fn a_wave_with_no_point_in_the_liquid_is_none() {
        // (over the left rear hub alone, inside the hull's outline)
        let hub = |p: Vec3| (p.y < 0.8 && (p.x + 1.447).abs() < 0.1 && (p.z - 2.004).abs() < 0.1).then_some((0.8, water()));
        let seen = look(Mat4::IDENTITY, Vec3::NEG_Z * 6.0, hub);
        assert!(seen.wet && seen.memory.expect("it wades").waves.is_none(), "no wave");
        // (over the left rear of it: its nose is out, and its flank there bursts)
        let rear = |p: Vec3| (p.y < 0.8 && p.x < -1.0 && p.z > 1.0).then_some((0.8, water()));
        assert_eq!(look(Mat4::IDENTITY, Vec3::NEG_Z * 6.0, rear).memory.expect("it wades").waves, Some((0.0, 1)));
    }

    /// The wading drag: nothing for a hummer with no hub under, `WADE_AT_HUBS` with the surface just over the hubs, the more the deeper and
    /// 1 with it at the top; it takes a share of the speed that never reverses it, and nothing from a standstill, so the engine always moves
    /// it; at a bonnet's depth it takes a plunge from 15 m/s to under 8 in a quarter of a second.
    #[test]
    fn the_wading_drag_grows_with_the_depth_and_never_holds_it() {
        let span = CAB_TOP[0].y - hubs(0.0)[0].y;
        let strength = |height: f32| wade_strength(&hubs_under(&hubs(0.0), level(1, height)), span);
        assert_eq!(strength(0.5), 0.0);
        assert!((strength(0.573) - WADE_AT_HUBS).abs() < 1e-3, "{}", strength(0.573));
        let steps: Vec<f32> = [0.6, 0.9, 1.5, 1.9, 2.2, 2.41].iter().map(|&h| strength(h)).collect();
        assert!(steps.windows(2).all(|w| w[0] < w[1]) && (steps[5] - 1.0).abs() < 1e-5 && strength(3.0) == 1.0, "{steps:?}");
        for dt in [1.0 / 120.0, 1.0 / 15.0, 0.5, 100.0] {
            for v in [0.001, 3.0, 30.0] {
                let f = wade_drag(v, 1.0, dt);
                assert!(f > 0.0 && f < 1.0, "step {dt}, {v} m/s: {f}");
            }
        }
        assert_eq!(wade_drag(5.0, 0.0, 1.0 / 15.0), 1.0, "no hub under, no drag");
        // (what it takes of a speed goes to nothing with the speed)
        assert!(0.001 * (1.0 - wade_drag(0.001, 1.0, 1.0 / 15.0)) < 1e-4);
        let (mut v, mut t) = (15.0f32, 0.0f32);
        while t < 0.25 - 1e-4 {
            v *= wade_drag(v, strength(1.5), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(v < 8.0 && v > 3.0, "a plunge at a bonnet's depth: {v} m/s");
    }

    /// Up a slope the liquid drags a hummer less than on the level at the same depth, the less the steeper, and not at all from `WADE_CLIMB`; back
    /// down it, whole. (The water lies along the slope here, 1 m over each hub.)
    #[test]
    fn the_drag_gives_way_up_a_slope() {
        for deg in [0.0f32, 5.0, 10.0, 15.0, 20.0, 35.0] {
            let place = Mat4::from_quat(Quat::from_rotation_x(deg.to_radians()));
            let (up, front) = (place.transform_vector3(Vec3::Y), place.transform_vector3(Vec3::NEG_Z));
            let kept = |v: f32| look_on(Some(up), place, front * v, |p| (p.dot(up) < 1.5).then_some((p.y + 1.0, water()))).kept;
            let whole = hub_drag(1.0, top_over_hubs(&hubs(0.0)));
            let share = (1.0 - GRAVITY * deg.to_radians().sin() / WADE_CLIMB).max(0.0);
            assert!((kept(-3.0) - wade_drag(3.0, whole, 1.0 / 15.0)).abs() < 1e-4, "{deg} degrees, back down: {}", kept(-3.0));
            assert!((kept(3.0) - wade_drag(3.0, whole * share, 1.0 / 15.0)).abs() < 1e-3, "{deg} degrees, up: {}", kept(3.0));
        }
        assert_eq!((climb_share(0.0), climb_share(WADE_CLIMB), climb_share(12.0)), (1.0, 0.0, 0.0));
    }

    /// The bow wave: at once, then every `WAVE_EVERY` s for a plunge's `PLUNGE_WAVES`, then every `WADE_WAVE_EVERY`.
    #[test]
    fn a_plunge_throws_its_waves_fast_and_a_wade_slowly() {
        assert!(wave_due(None, 0.0));
        for n in 1..PLUNGE_WAVES {
            assert!(wave_due(Some((1.0, n)), 1.0 + WAVE_EVERY + 1e-4) && !wave_due(Some((1.0, n)), 1.0 + WAVE_EVERY * 0.5), "wave {n}");
        }
        assert!(!wave_due(Some((1.0, PLUNGE_WAVES)), 1.0 + WAVE_EVERY * 2.0));
        assert!(wave_due(Some((1.0, PLUNGE_WAVES)), 1.0 + WADE_WAVE_EVERY + 1e-4));
    }

    /// A hub that has gone under counts until it is `HUB_OUT` over the surface, so a hummer bobbing at the waterline splashes once.
    #[test]
    fn a_hub_that_went_under_holds_until_it_is_well_out() {
        let hub = Vec3::new(0.0, 0.572, 0.0);
        assert!(holding(hub, level(1, 0.572 - HUB_OUT + 0.01)), "a little over the surface");
        assert!(!holding(hub, level(1, 0.572 - HUB_OUT - 0.01)), "well out");
        assert!(holding(hub, level(1, 1.0)) && !holding(hub, |_| None));
    }
}
