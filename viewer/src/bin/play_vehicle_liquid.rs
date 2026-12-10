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
//!  - **Not got into again** (play_vehicles.rs `Vehicle::usable`, `enter`): the prompt doesn't offer a flooded hummer and `enter` refuses it
//!    ("the hummer is flooded": the demo's pick of the ticket's two answers, refusing over a dead engine to sit in). **Got out of** (play_vehicles.rs
//!    `Vehicle::exit_among`): where no door spot has dry ground the exit finds one on the water.
//!
//! Test hooks: none of its own; BF_TEST_MOVE_OBJECT, BF_TEST_DRIVE, BF_TEST_VEHICLE_ENTER and BF_TEST_VEHICLE_LEAVE drive a hummer into a pond
//! and out of it again. BF_VEHICLE_LOG=1 logs the flood (the hummer, where, how fast, the hubs under and how deep, the liquid), each hub's
//! splash (or why it made none) and each ring, besides play_vehicles.rs's own lines for the ride's end on the water, a flooded hummer in the
//! body's reach (the prompt leaves it out) and a refused entry (the hook with the hummer's name: `BF_TEST_VEHICLE_ENTER=<s>,fv_hummer_0`).
//!
//! Its system runs in the ride's schedule (`VehicleUpdate`) after the view (play_vehicle_camera.rs `place_view`, so after the drive that
//! precedes it): no other schedule's order moves (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).

use std::sync::Mutex;

use super::driving::{Controls, Driving};
use super::vehicles::VehicleUpdate;
use super::*;
use bf_viewer::bf::character::{LiquidType, LIQUID_BIG_SPLASH, LIQUID_WADE};

/// How hard the water drags a hummer with every hub under, for each m/s of its speed (1/m: the speed's share of the drag, `drag`):
/// **invented**, from a hummer's size. A bluff body's water drag is 1/2 x 1000 kg/m^3 x a drag coefficient of 1 x the frontal area the
/// water meets, here the hull's 3.45 m across by a hub's 0.57 m height (2 m^2), and over the mass (play_driving.rs `MASS`, 2500 kg) that
/// is 0.4 m/s^2 for each (m/s)^2. It stops a hummer at 11 m/s in about 4 m (`a_hummer_plowing_in_is_stopped_in_a_few_metres`).
const DRAG_QUADRATIC: f32 = 0.4;
/// What the water drags a hummer with every hub under at any speed (1/s: `drag`): **invented**, so the last of its speed goes quickly as
/// well: a hummer at 1 m/s is under half of it in a second, where the speed's share alone (`DRAG_QUADRATIC`) would take it 6 s to be
/// stopped by the brakes' hold (play_driving.rs `HOLD_SPEED`).
const DRAG_LINEAR: f32 = 1.0;
/// How often a hub under a liquid rings its surface at most (s): the game's wade entries' (FUN_00221ec0, 0x3a4f90; play_liquids.rs `RING_EVERY`).
const RING_EVERY: f32 = 0.2;
/// The wheels' names for the log, in `Rig::axle`'s order (play_driving.rs `WHEELS`).
const HUBS: [&str; 4] = ["FL", "FR", "RL", "RR"];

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

/// What the engine of hummer `object` takes of what its driver pushes `c`: all of it, or for a flooded one nothing (the throttle, the brake
/// and the steering zero; the `driver` flag stays, so it coasts and the brakes hold it under `HOLD_SPEED` as they do with nothing pushed, not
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

/// The flood's state for the map: what `flood` remembers between frames. The map's (`leave_map`).
#[derive(Resource, Default)]
struct Flood {
    /// each hummer's place the last time it was looked at (its level object): one that hasn't moved is not looked at again before it floods
    seen: Vec<(u32, Mat4)>,
    /// each flooded hummer's hubs that are under a liquid, with the last ring of each (None: over the surface)
    wet: Vec<(u32, [Option<Ring>; 4])>,
}

/// The flood's system, in the ride's schedule after the view (play_vehicle_camera.rs `place_view`, so after the drive): see the module notes.
pub fn plugin(app: &mut App) {
    app.init_resource::<Flood>()
        .add_systems(VehicleUpdate, flood.after(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), leave_map);
}

/// Leaving the map (a level's end, a restart, a quit): no hummer is flooded and nothing is remembered of the last one's. A system of its own on
/// `OnExit(Playing)` and not a call from play.rs `end_play`, as play_vehicle_horn.rs `leave_map` is, so that no shared signature moves.
fn leave_map(mut state: ResMut<Flood>) {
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
        if !was && !moved {
            continue;
        }
        let hubs = rig.axle.map(|p| place.transform_point3(p));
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
                let which: Vec<String> = under.iter().enumerate().filter_map(|(i, u)| u.map(|u| format!("{} {:.2} m under", HUBS[i], u.surface - u.hub.y))).collect();
                println!("t {now:.2}: {name} floods at {:.2}, moving {speed:.2} m/s: liquid type {first} is over {count} of its hubs ({}); its engine stalls for good",
                         place.w_axis.truncate(), which.join(", "));
            }
        }
        let k = match state.wet.iter().position(|w| w.0 == object) {
            Some(k) => k,
            None => {
                state.wet.push((object, [None; 4]));
                state.wet.len() - 1
            }
        };
        let entries = &mut state.wet[k].1;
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
                            println!("t {now:.2}: {name} hub {} goes under at {at:.2}: a big splash, effect h_{:08x}, sound {:08x}", HUBS[i], t.effects[LIQUID_BIG_SPLASH], t.sounds[LIQUID_BIG_SPLASH]);
                        }
                    } else if log {
                        println!("t {now:.2}: {name} hub {} goes under at {at:.2}: no splash, {speed:.2} m/s is under the type's {} m/s", HUBS[i], t.splash_speed);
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
                                println!("t {now:.2}: {name} hub {} rings the liquid at {at:.2} (moved {moved:.2} m): effect h_{ring:08x} at {sp:.2}", HUBS[i]);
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
        if count > 0 {
            driving.slow(object, drag(speed, count as f32 / 4.0, dt));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let (wet, dry) = (0x7e57_0650, 0x7e57_0651);
        let push = Controls { throttle: 1.0, brake: 0.5, steer: -0.7, driver: true };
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
}
