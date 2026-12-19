//! Vehicles: a hummer in deep liquid (#650, under the vehicles epic #552). Driven into a pond until the liquid is over a wheel hub, the
//! hummer **floods**: its engine stops, nothing the driver pushes does anything, the water drags it to a stop where it rests on the bed,
//! a splash and rings mark it, and it stays flooded, so it is never driven out. A hummer in liquid that doesn't reach a hub is as it was.
//!
//! **What the real game does: nothing like it.** A hummer is a type-2 game object that no rule of the engine moves (play_driving.rs), and the
//! liquids are phantom volumes (FUN_002218e0) that report the hit parts of characters and the OBJECT bodies of grenades and missiles
//! (FUN_00221af0), not a scenery object, so nothing floods, floats or sinks there. This is the product owner's decision (#650): **every rule
//! and number below is the demo's own, invented**, each said so where it stands, and docs/play/vehicles.md has them in a table. What the
//! splash and the rings take from the game, in shape: an object going into a liquid splashes where it meets the surface at h_1f6de6f9's
//! 0.4 m/s or faster, big for a bounding radius from h_e12e7b9d's 0.1 m, which a hummer's far exceeds (FUN_00221af0 0x221ba2-0x221c16:
//! play_liquids.rs `object_enters`); and a wading part rings the surface at most every 0.2 s, once its surface point has moved h_049350bb's
//! 0.1 m from the last ring's (FUN_00221ec0: play_liquids.rs `wade`).
//!
//!  - **Flooded** (`flood`): a wheel's hub, the model's axle centre (`Rig::axle`, 0.572 m over the ground: the ticket's "the wheel hubs"),
//!    inside a liquid (`Arena::liquid_inside`: the liquids are closed volumes, so the surface is over the hub). One hub is enough. Each
//!    hummer on the map is looked at when it has moved since the last look (and the first time), driven or put there by the map editor or a
//!    hook, and each flooded one every frame. **Latched**: a hummer once flooded is flooded until the map ends (`FLOODED`), wherever it
//!    is taken after, so it stays stalled. A liquid under the hubs, however long the drive through it, is nothing: no splash, no drag, no stall.
//!    An overturned hummer (#635: past 45 degrees, on its side or its roof, play_vehicle_righting.rs `overturned`) is looked at where its
//!    hubs would be once righted (`vehicle_righting::upright_hubs`: upright on its heading over the ground its lowest corner lies on), the
//!    product owner's rule (2026-12-10): one that tips over in water shallower than its hubs is not flooded and can be righted, only deep
//!    water floods it for good; one being righted is looked at once it has landed. A hummer tipping over in water between its hubs' height
//!    on its wheels (0.572 m) and their height leaning on two wheels at 45 degrees (0.40 m) floods as it leans, before it is overturned.
//!  - **The engine** (`engine`, called by play_driving.rs `drive`): a flooded hummer's driver pushes nothing (the controls are zeroed, the
//!    `driver` flag kept), so the throttle does nothing, the steering and the brake with it, and the hummer is never woken again once it
//!    rests; with nothing pushed it coasts, and the brakes hold it under `HOLD_SPEED`. The hummer's sound stops with it: the engine fades
//!    out and the tyres make no skid (play_vehicle_sound.rs), the horn is dead (play_vehicle_horn.rs).
//!  - **The drag and the rest** (`drag`, `Driving::slow`): with a hub under, the water slows the hummer's speeds each frame by
//!    1 / (1 + (`DRAG_LINEAR` + `DRAG_QUADRATIC` x speed) x the share of the hubs under x dt), more with the speed (a hummer at 11 m/s with
//!    every hub under stops in about 4 m) and with the hubs that are under. No buoyancy: the liquids aren't solid
//!    (the characters walk on their beds, play_liquids.rs), so the hummer's wheels already stand on the bed, and "sinking to rest on the
//!    bed" is the drag stopping it there and nothing lifting it, and its sleep (`Car::settle`) holding it.
//!  - **The splash and the rings** (`flood`): each hub going under splashes big (`LIQUID_BIG_SPLASH`: the type's effect and sound,
//!    `liquids::splash`) at the surface over it if the hummer moves at the type's `splash_speed` or faster (a hummer set down in the water,
//!    or creeping into it, splashes nothing, as a slow object doesn't); and each hub under rings at its surface point as a wading part does
//!    (`next_ring`, the type's `LIQUID_WADE` effect), so a hummer plowing in leaves a wake while it moves. Nothing for a hub over the surface.
//!  - **The bow wave** (`bow_wave`, #650's second round: the hubs' splash alone, about 24 faint puffs a hub, read as one small grey puff at
//!    15 m/s and hid behind the hull from the chase camera): while a flooded hummer moves at `WAVE_FROM` or faster it starts the liquid type's
//!    **own effects more than once** every `WAVE_EVERY` s, at the points of its hull's outline that are in the liquid (`wet_line`: the nose,
//!    the front wheels, the middle and the rear wheels of both flanks), the nearest the bow first: how many points, `burst_count` of the speed's
//!    strength (`wave_strength`, 0 at `WAVE_FROM` to 1 at `WAVE_FULL`; the speed the drag leaves it, so the wave dies as the hummer slows).
//!    A point makes a jet (the type's shot-in-liquid effect, `LIQUID_SHOT`: the brightest and tallest of its four) and a flank's also a fan
//!    of up to four more at other leans and heights (`fan`, `FAN`) and a cloud (the type's big splash at a user parameter of `WAVE_SP` by the
//!    strength), all laid over (`LEAN_NOSE`, `LEAN_FLANK`: the effects' cones are upright, so each is tilted out along the way the water is
//!    thrown) and started `BOW_LIFT` over the surface (the fan's tall jets another metre) so that the plume stands over the roof, **drawn
//!    without their own rings** (`liquids::spray_above`, `Player::sprays`, `AleEffect::without_rings`: an effect's ring is born where the effect
//!    starts, so the rings of the jets and clouds started up there hung in the air, a column of flat rings along the flank: the review's visual
//!    flaw); the first wave's nose and front flank bursts also play the type's big-splash sound, and each wave rings the surface (the type's
//!    wade effect, at `wave_sp`) at every point, so the water round the hull is ringed all along it and **every ring of the wave lies on the
//!    surface**. **No new effect or sound**: the game's effect system has no size or count for an effect (a spawn is a place,
//!    a rotation, the effect and its user parameter, which moves a few curves only between 0 and 0.973), so the size is the number of spawns
//!    and where and how tilted they are. A creep under `WAVE_FROM` has none.
//!  - **Not got into again** (play_vehicles.rs `Vehicle::usable`, `enter`): the prompt doesn't offer a flooded hummer and `enter` refuses it
//!    ("the hummer is flooded": the demo's pick of the ticket's two answers, refusing over a dead engine to sit in). **Got out of** (play_vehicles.rs
//!    `Vehicle::exit_among`): where no door spot has dry ground the exit finds one on the water, the sludge or the lava, for any hummer, flooded
//!    or not (the product owner's rule); and a flooded hummer's driver is never kept in: a last pass takes a steep or far floor (`Floor::Last`),
//!    and where even that has none the ride ends with the body where it is parked.
//!
//! Test hooks: none of its own; BF_TEST_MOVE_OBJECT, BF_TEST_DRIVE, BF_TEST_VEHICLE_ENTER and BF_TEST_VEHICLE_LEAVE drive a hummer into a pond
//! and out of it again, and BF_TEST_VEHICLE_WALLED (play_vehicles.rs) gives the press of A at the pond the answer of a hummer with no ground at
//! either door. BF_VEHICLE_LOG=1 logs the flood (the hummer, where, how fast, the hubs under and how deep, the liquid), each hub's
//! splash (or why it made none), each ring and each bow wave (its strength and bursts), besides play_vehicles.rs's own lines for the ride's end
//! on the water, a flooded hummer in the body's reach (the prompt leaves it out) and a refused entry (the hook with the hummer's name:
//! `BF_TEST_VEHICLE_ENTER=<s>,fv_hummer_0`).
//!
//! Its system runs in the ride's schedule (`VehicleUpdate`) after the view (play_vehicle_camera.rs `place_view`, so after the drive that
//! precedes it) and after the hummer's sounds (play_vehicle_sound.rs `hum`, play_vehicle_horn.rs `sound`), which read `flooded`: pinned, so that
//! the engine and the horn stop **the frame after** a hub goes under, whatever order the schedule's unordered systems sort into (without the
//! pin it was the same frame or the next, by the sort); no other schedule's order moves (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).

use std::sync::Mutex;

use super::driving::{Controls, Driving, WHEELS};
use super::liquids::RING_EVERY;
use super::vehicles::{Hull, VehicleUpdate};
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

/// The hummers that have flooded (their level objects, as `Vehicle::object`): a hummer that is in it has a dead engine and is not got into
/// again. Written by `flood`, read by the prompt and the ride (`Vehicle::usable`, `enter`), the drive (`engine`) and the sounds, which
/// are not this module's systems: a static as play_driving.rs `ROLLING` and play_vehicles.rs `PARKED` are, so the readers need no
/// resource of this module and no schedule's order moves. The map's (`leave_map`).
static FLOODED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the hummer of level object `object` has flooded (see FLOODED).
pub fn flooded(object: u32) -> bool {
    FLOODED.lock().is_ok_and(|f| f.contains(&object))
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

/// What `flood` remembers of a flooded hummer between frames.
#[derive(Clone, Copy, Debug, Default)]
struct Wet {
    /// the hummer's level object
    object: u32,
    /// its hubs that are under a liquid, with the last ring of each (None: over the surface)
    rings: [Option<Ring>; 4],
    /// when its last bow wave burst (sim time) and how many there have been (`bow_wave`)
    waves: Option<(f32, u32)>,
}

/// The flood's state for the map: what `flood` remembers between frames. The map's (`leave_map`).
#[derive(Resource, Default)]
struct Flood {
    /// each hummer's place the last time it was looked at (its level object): one that hasn't moved is not looked at again before it floods
    seen: Vec<(u32, Mat4)>,
    /// each flooded hummer's own memory (`Wet`: its hubs' last rings and its last bow wave), made the first time it is looked at after it
    /// floods and kept to the map's end (`forget`)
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
}

/// The frame's flood: for each of the map's hummers with wheels that has moved since it was last looked at (the first time too) or has
/// flooded already, which of its hubs are under a liquid (`hubs_under`); the first hub under floods it (`set_flooded`, logged); each hub
/// going under splashes (if it moves at the type's `splash_speed`: `liquids::splash`) and rings as it goes (`next_ring`); and the hubs under
/// drag it (`drag`, `Driving::slow`), more the more of them. Nothing while the game's clock is stopped. The effects and sounds are queued on
/// the player's (`Player::splashes`, `world_sounds`: play.rs spawns and plays them next frame).
fn flood(time: Res<Time>, usables: Option<Res<super::usables::Usables>>, mut driving: ResMut<Driving>, mut player: ResMut<Player>, mut state: ResMut<Flood>) {
    let dt = frame_dt(&time);
    let (Some(a), Some(usables)) = (world::arena(), usables) else { return };
    if dt <= 0.0 {
        return;
    }
    let (now, log) = (player.sim_time, std::env::var("BF_VEHICLE_LOG").is_ok());
    let state = &mut *state;
    for v in usables.vehicles() {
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
        // (an overturned one, #635, where its hubs would be once righted: the product owner's rule for shallow water)
        let hubs = if super::vehicle_righting::overturned(place) { super::vehicle_righting::upright_hubs(place, v.hull, rig.axle) }
                   else { rig.axle.map(|p| place.transform_point3(p)) };
        let under = hubs_under(&hubs, |p| a.liquid_inside(p).map(|(_, surface, liquid)| (surface, liquid)));
        let count = under.iter().flatten().count();
        if !was && count == 0 {
            continue;
        }
        let speed = driving.speed_of(object).unwrap_or(0.0);
        let name = vehicles::name_of(v.name);
        if !was {
            set_flooded(object);
            if log {
                let first = under.iter().flatten().next().map(|u| u.liquid.kind).unwrap_or_default();
                let which: Vec<String> = under.iter().enumerate().filter_map(|(i, u)| u.map(|u| format!("{} {:.2} m under", WHEELS[i], u.surface - u.hub.y))).collect();
                println!("t {now:.2}: {name} floods at {:.2}, moving {speed:.2} m/s: liquid type {first} is over {count} of its hubs ({}); its engine stalls for good",
                         place.w_axis.truncate(), which.join(", "));
            }
        }
        let k = match state.wet.iter().position(|w| w.object == object) {
            Some(k) => k,
            None => {
                state.wet.push(Wet { object, ..default() });
                state.wet.len() - 1
            }
        };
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
                        liquids::splash(&mut player, t, LIQUID_BIG_SPLASH, at);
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
                (None, Some(_)) => entries[i] = None,
                (None, None) => {}
            }
        }
        // (the bow wave: while it moves fast enough, every `WAVE_EVERY` s)
        if let Some(strength) = wave_strength(speed).filter(|_| waves.is_none_or(|(at, _)| now - at >= WAVE_EVERY)) {
            let first = waves.is_none();
            let n = waves.map_or(0, |(_, n)| n) + 1;
            *waves = Some((now, n));
            let made = bow_wave(&mut player, |p| a.liquid_inside(p), place, &wet_line(&v.hull, &rig.axle), strength, first);
            if log {
                println!("t {now:.2}: {name}'s bow wave {n}: {} points in the liquid with {} jets, {} clouds and {} rings, at strength {strength:.2} ({speed:.2} m/s), user parameter {:.2}",
                         made.points, made.jets, made.clouds, made.points, wave_sp(strength));
            }
        }
        if count > 0 {
            driving.slow(object, drag(speed, count as f32 / 4.0, dt));
        }
    }
}

/// How strong the bow wave of a hummer moving at `speed` m/s is, 0 to 1: nothing under `WAVE_FROM`, then growing evenly to the whole at
/// `WAVE_FULL`. **Invented** (the speeds' own notes).
fn wave_strength(speed: f32) -> Option<f32> {
    (speed >= WAVE_FROM).then(|| ((speed - WAVE_FROM) / (WAVE_FULL - WAVE_FROM)).clamp(0.0, 1.0))
}

/// How many of the hull's wet-line points (`wet_line`) a wave of `strength` bursts at: the nose's alone at the weakest, every one at the
/// whole, rounded between.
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
/// bursts "along both flanks and the nose"): the corners are at 0.6 of the hull's half width, the flanks at the wheels' z and midway.
fn wet_line(hull: &Hull, axle: &[Vec3; 4]) -> [WetPoint; WET_POINTS] {
    let y = (axle[0].y + axle[1].y) * 0.5;
    let (front, rear) = ((axle[0].z + axle[1].z) * 0.5, (axle[2].z + axle[3].z) * 0.5);
    let (mid, nose, middle) = ((front + rear) * 0.5, hull.lo.z, (hull.lo.x + hull.hi.x) * 0.5);
    let (left, right) = (hull.lo.x, hull.hi.x);
    let corner = |side: f32| middle + (if side < 0.0 { left } else { right } - middle) * 0.6;
    let (forward, out) = (Vec3::NEG_Z, |side: f32| Vec3::new(side, 0.0, -0.3).normalize());
    let flank = |x: f32, z: f32, side: f32| WetPoint { at: Vec3::new(x, y, z), lean: out(side), degrees: LEAN_FLANK, full: true };
    let bow = |x: f32, lean: Vec3, full: bool| WetPoint { at: Vec3::new(x, y, nose), lean, degrees: LEAN_NOSE, full };
    [
        bow(middle, forward, false),
        flank(left, front, -1.0),
        flank(right, front, 1.0),
        bow(corner(-1.0), Vec3::new(-0.5, 0.0, -1.0).normalize(), false),
        bow(corner(1.0), Vec3::new(0.5, 0.0, -1.0).normalize(), false),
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

/// One bow wave of a flooded hummer at `place`: for each of the first `burst_count(strength)` points of its wet line `line` that is in a
/// liquid (`inside`: `Arena::liquid_inside` at the hubs' height, the flood's own test), the type's own effects over the surface there
/// (`BOW_LIFT`) **drawn without their rings** (`liquids::spray_above`: an effect's ring is born where it starts, so the ring of a jet started
/// up there hung in the air, a column of flat rings along the flank, the review's visual flaw): its jet (`LIQUID_SHOT`) leaning along the way
/// the water is thrown (`WetPoint::degrees`), a fan of them at other leans and heights where the point has one (`fan`), and its cloud
/// (`LIQUID_BIG_SPLASH`, at `wave_sp`) at the point's lean; **the wade ring on the surface at each point**, facing the way the hummer heads,
/// so that the water round the hull is ringed all along it (the wave's only rings, all on the surface); and, in the first wave of a plunge
/// (`first`), the type's big-splash sound at the first three points (the nose and both front flanks). What it made.
fn bow_wave(player: &mut Player, inside: impl Fn(Vec3) -> Option<(u32, f32, LiquidType)>, place: Mat4, line: &[WetPoint; WET_POINTS], strength: f32, first: bool) -> Made {
    let sp = wave_sp(strength);
    let heading = Vec3::new(place.transform_vector3(Vec3::NEG_Z).x, 0.0, place.transform_vector3(Vec3::NEG_Z).z).normalize_or_zero();
    let mut made = Made::default();
    for (i, point) in line.iter().enumerate().take(burst_count(strength)) {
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
        if first && i < 3 && t.sounds[LIQUID_BIG_SPLASH] != 0 {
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
        state.wet.push(Wet { object, rings: [Some(Ring { at: Vec3::new(1.0, 2.0, 3.0), time: 4.0 }), None, None, None], waves: Some((4.0, 3)) });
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
        let line = wet_line(&hull, &axle);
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
        let line = wet_line(&hull, &hubs(0.0));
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
}
