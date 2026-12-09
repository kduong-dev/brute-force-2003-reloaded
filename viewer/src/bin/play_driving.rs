//! Vehicles 3 (#555, under the vehicles epic #552): the player drives the hummer. Throttle, brakes and reverse, steering, a
//! spring and damper on each of four wheels standing on the level's ground, and a body that walls, rocks, crates and barrels
//! stop. Getting in and out is play_vehicles.rs's (#554); the moving collision play_moving.rs's and arena.rs's (#553).
//!
//! **What the real game does: nothing like it.** No vehicle moves under anyone's control: default.xbe has no throttle,
//! steering, wheel or suspension code, and the hummer (`fv_hummer`) is a type-2 game object the engine never puts on its
//! list of moving objects (FUN_001590a0; todo/vehicles-research/leads.md §0, §2.1). Its mass is every object's default, 1
//! (h_1a19ff7a): no help. What the game gives here: the characters' gravity, 18 m/s^2 (FUN_0012cd10, play.rs `GRAVITY`), the
//! world this hummer falls in; the steepest ground a character stands on, 65 degrees (0x30c440, arena.rs `FLOOR_NORMAL`), here
//! the steepest a wheel rolls on (`WHEEL_FLOOR`); and the hummer's model, measured: its four wheels' axles and tyres from the
//! `fv_tire` and `fv_wheel` geosets (`Rig::of`), its body from its collision's box (play_vehicles.rs `Hull`).
//!
//! **Every other number is the demo's own, invented** (the ticket's suggested starting points where it gives one), each a
//! named const below that says so; docs/play/vehicles.md has them in a table. The handling is the product owner's to judge.
//!
//! The model (a raycast vehicle on one rigid body, the demo's own; the ragdoll's solver, play_ragdoll.rs, is the house style
//! it borrows its contacts from):
//!  - **The body** (`Car`): one rigid body of `MASS` with a box's inertia (the hull's size) and its centre of mass `COM_UP`
//!    over the ground, stepped in equal substeps of at most `MAX_STEP` a frame (`Car::advance`). Gravity, the wheels' forces,
//!    then a move, then its contacts with the world held by moving it out (extended position-based dynamics, as the ragdoll:
//!    `solve_contact`), the velocities taken from the move and the contacts' bounce and friction (`contact_velocities`).
//!  - **The wheels** (`Wheel`): a ray each, down the hummer's up from over its travel's top, against the faces round the
//!    hummer (`ground_ray`: not the level's blockers, which only characters meet, nor a face steeper than `WHEEL_FLOOR` to
//!    the hummer's up). A spring (`SPRING_HZ`) and a damper (`DAMPING_RATIO`) of a length that holds the hummer at its
//!    model's height on flat ground (`rest_length`), `BUMP` up and `DROOP` down from there, and a stiff stop past the top
//!    (`BUMP_STOP`); the load they give pushes along the ground's normal. The tyre's grip (`GRIP` x the load) holds the
//!    wheel from sliding sideways and carries the engine's pull and the brakes' along its heading, both within that grip.
//!  - **The pedals** (`pedal`): the throttle pulls up to `TOP_SPEED` x the pedal (`LAUNCH` at a start, `POWER` beyond, faded
//!    out over the last `TAPER`), the brake stops (`BRAKE`) and, at a stop, reverses to `REVERSE_SPEED`; let go, the hummer
//!    rolls to a stop (`COAST`) and the brakes hold it under `HOLD_SPEED`; with nobody driving the handbrake holds it.
//!  - **The steering** (`full_lock`, `wheel_steer`): the front wheels turn at `STEER_RATE` to the stick's share of full lock,
//!    which gives `TURN_CIRCLE` at a low speed (the two by Ackermann's geometry, so neither scrubs), less as the speed grows
//!    (`lock_share`).
//!  - **The body's contacts** (`Car::find_contacts`): balls of `POINT_RADIUS` at most `POINT_SPACING` apart over the
//!    surface of the hull's box from `BODY_FLOOR` up, against the same faces (the blockers too, as a character meets them,
//!    and never the hummer's own collision, `Arena::faces_near_except`). Crates and barrels are static objects in the game
//!    (type 2, as the hummer): it stops at them as at a wall (Vehicles 5 adds breaking them).
//!  - **Rest** (`Car::settle`): with nothing asked of it and still for `SLEEP_TIME`, the hummer sleeps and isn't stepped:
//!    no creep, no jitter. A push of a control wakes it.
//!
//! The arena (`Arena::movable`, `Arena::move_object`) and the model's root (play_moving.rs `move_placed`) follow it each
//! frame; the drawn wheels (`pose_wheels`) are the model's tyre, rim and inner disc geosets cut into four at the first
//! drive (`Rig::wheel_of`), each on a node of its own that the suspension raises, the steering turns and the roll spins.
//! Nothing happens to a hummer until it is first driven: it is made movable and its wheels cut then, so a map that is only
//! looked at, or a ride that is only got in and out of, is as it was (#554's checks).
//!
//! Its systems run in the ride's schedule (`VehicleUpdate`, play_vehicles.rs) between the take-over and the view: no
//! other schedule's order moves (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).
//!
//! Test hooks: BF_TEST_DRIVE=<s>,<throttle>,<steer>[;<s>,<throttle>,<steer>...] drives from those sim times on (the
//! throttle -1..1, below 0 the brake and, at a stop, reverse; the steer -1..1, right positive, as the stick); with it, the
//! pad (its left stick, its right and left triggers), W / S and A / D drive too. BF_VEHICLE_LOG=1 logs a hummer's first
//! drive (its layout), a line a frame while it moves (where it is, its heading and speed, the pedals and each wheel's
//! contact and compression, the body's contacts) and its coming to rest.

use super::turret_gun::Pad;
use super::vehicles::{Vehicle, VehicleControl};
use super::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bf_viewer::arena::Face;
use bf_viewer::level_scene::{LevelMaterial, LevelObject};

/// The material of the hummer's tyres, `fv_tire` (h_02c44494, by hashing; BF_PART_DUMP=f624d98a: one geoset of 544
/// vertices in four clusters of 136, one a tyre, x -1.73..1.76, y 0..1.21, z -2.79..2.65).
pub(super) const FV_TIRE: u32 = 0x02C4_4494;
/// The material of its rims, `fv_wheel` (h_084f67f9: 136 vertices in four clusters of 34, round about the axle: y
/// 0.23..0.92, centre 0.575).
pub(super) const FV_WHEEL: u32 = 0x084F_67F9;
/// How far outside a tyre's box (m) a drawn part's vertex may lie and still be that wheel's (`Rig::wheel_of`): the inner
/// disc behind each rim (h_1dc5f792, x 1.16..1.22) reaches 0.01 m inside the tyre's inner face (1.17). The demo's.
const WHEEL_SLACK: f32 = 0.06;

/// The hummer's mass (kg): **invented**, about a real Humvee's 2.4 t. The data's mass is every object's default, 1
/// (h_1a19ff7a: leads.md §1.1), no help; all that matters is its share against the inertia and the forces, which are given
/// as accelerations of it.
const MASS: f32 = 2500.0;
/// How high the centre of mass is over the ground under the hummer at rest (m, over its model's origin): **invented**, low
/// (the ticket's "the centre of mass low"): with the track of 2.9 m it tips only past about 58 degrees of side slope.
const COM_UP: f32 = 0.9;
/// The suspension's natural frequency on one wheel's share of the mass (Hz): **invented**, a soft truck's.
const SPRING_HZ: f32 = 1.6;
/// The suspension's damping, a share of the critical: **invented**.
const DAMPING_RATIO: f32 = 0.45;
/// How far a wheel's axle can rise from its place in the model before its stop (m): **invented**.
const BUMP: f32 = 0.2;
/// How far it can drop below that place (m): **invented**.
const DROOP: f32 = 0.25;
/// The axle's whole travel (m): `BUMP` and `DROOP`.
const TRAVEL: f32 = BUMP + DROOP;
/// The bump stop's stiffness, as a share of the spring's: past the travel's top the wheel pushes this much harder for
/// each metre. **Invented.**
const BUMP_STOP: f32 = 12.0;
/// How fast a wheel off the ground drops to the end of its travel (m/s), drawn: **invented**.
const DROP_SPEED: f32 = 3.0;
/// The tyres' grip: the most force a wheel carries across and along the ground, a share of its load. **Invented**
/// (dry rubber on dirt or concrete); the ground's material (`Face::material`) isn't used for it yet.
const GRIP: f32 = 1.0;
/// The top speed forward (m/s, 54 km/h): **invented**, the ticket's "about 15 m/s".
const TOP_SPEED: f32 = 15.0;
/// The top speed in reverse (m/s): **invented**, the ticket's "5 m/s back".
const REVERSE_SPEED: f32 = 5.0;
/// The engine's pull at a start (m/s^2, a share of the mass): **invented**, enough to climb a 30 degree slope against the
/// game's 18 m/s^2 (18 sin 30 = 9).
const LAUNCH: f32 = 9.0;
/// The engine's power (W/kg): **invented**, so that 0 to the top speed takes about 4 s (the ticket's): the pull is the
/// lesser of `LAUNCH` and this over the speed.
const POWER: f32 = 32.0;
/// The engine's pull in reverse (m/s^2): **invented**.
const REVERSE_LAUNCH: f32 = 5.0;
/// Over how much speed under the pedal's top speed (m/s) the pull fades to nothing, so it reaches it and holds it:
/// **invented**. Past the pedal's speed the engine brakes (`COAST`), over the same.
const TAPER: f32 = 1.0;
/// The brakes (m/s^2): **invented**, from the top speed to a stop in 2 s and 15 m (the ticket's "about 2 s").
const BRAKE: f32 = 7.5;
/// The slowing with nothing pressed, rolling and the engine's drag (m/s^2): **invented**, from the top speed to a stop in
/// 6 s and 45 m.
const COAST: f32 = 2.5;
/// Under this speed (m/s) with nothing pressed the brakes hold the hummer (it doesn't creep or roll down a slope), and the
/// brake pedal reverses instead of braking: **invented**.
const HOLD_SPEED: f32 = 0.3;
/// The turning circle at full lock and a low speed (m, across the circle the hummer's origin runs round): **invented**,
/// the ticket's "about 12 m across".
const TURN_CIRCLE: f32 = 12.0;
/// How fast the front wheels turn to where the stick asks (rad/s): **invented**.
const STEER_RATE: f32 = 2.0;
/// Up to this speed (m/s) the stick turns the wheels to full lock: **invented**.
const STEER_FULL: f32 = 3.0;
/// Past `STEER_FULL` the lock is divided by 1 + the speed over it in these (m/s): **invented**, a third of full lock
/// at the top speed (12 degrees, a 19 m turn the tyres hold at 12 m/s^2).
const STEER_FADE: f32 = 6.0;
/// The underside of the body's box over the ground at rest (m): the chassis's lowest geoset (h_f1101e8c, y 0.43) in the
/// model, rounded. Below it only the wheels meet the world.
const BODY_FLOOR: f32 = 0.45;
/// The body's contact balls' radius (m): **invented**.
const POINT_RADIUS: f32 = 0.3;
/// The most room between two of them (m): **invented**; an edge can come 0.13 m into the box between two.
const POINT_SPACING: f32 = 0.5;
/// How deep behind a face's plane a ball's middle may be and still be pushed out of it (m): a ball can't go further in one
/// substep (15 m/s x `MAX_STEP` is 0.13 m). **The demo's.**
const DEEP: f32 = 0.25;
/// How far off a face a ball's middle behind the face's plane may lie and still be over it (m): the demo's.
const EDGE_SLACK: f32 = 0.02;
/// The body's friction against the world (sliding along a wall): **invented**.
const BODY_FRICTION: f32 = 0.3;
/// How much of the speed it hits the world at the body keeps, back: **invented**.
const RESTITUTION: f32 = 0.1;
/// How many times a substep's body contacts are gone over: **the demo's**.
const ITERATIONS: usize = 2;
/// How many times a substep's tyre pushes are gone over (`Car::tyres`): **the demo's**.
const TYRE_ITERATIONS: usize = 4;
/// The longest substep (s): **the demo's**, 8 to a capture's frame, 2 to a 60 Hz one.
const MAX_STEP: f32 = 1.0 / 120.0;
/// The steepest ground a wheel rolls on, as the normal's share of the hummer's up: the game's 65 degrees for a character
/// (cos 65, set up at 0x30c440; arena.rs `FLOOR_NORMAL`). A steeper face is a wall: the body meets it.
const WHEEL_FLOOR: f32 = 0.422_618_26;
/// Slower than this (m/s) and turning slower than `SLEEP_SPIN` (rad/s) for `SLEEP_TIME` (s), with nothing asked of it, the
/// hummer rests: **the demo's**.
const SLEEP_SPEED: f32 = 0.05;
/// See `SLEEP_SPEED`.
const SLEEP_SPIN: f32 = 0.05;
/// See `SLEEP_SPEED`.
const SLEEP_TIME: f32 = 0.5;
/// How far round the hummer's reach this frame (m) the faces are gathered: **the demo's**.
const FACE_MARGIN: f32 = 0.5;
/// How close two sim times have to be to be the same (a hook's time is met by the frame whose clock is within this):
/// play_turret_gun.rs `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;
/// The wheels' names for the log, in `Rig::axle`'s order.
const WHEELS: [&str; 4] = ["FL", "FR", "RL", "RR"];

/// The suspension's spring (N/m, a wheel's): `SPRING_HZ` on a quarter of `MASS`.
fn spring() -> f32 {
    let w = std::f32::consts::TAU * SPRING_HZ;
    MASS * 0.25 * w * w
}

/// The suspension's damper (N s/m, a wheel's): `DAMPING_RATIO` of the critical on a quarter of `MASS`.
fn damper() -> f32 {
    2.0 * DAMPING_RATIO * (spring() * MASS * 0.25).sqrt()
}

/// How far below its travel's top a wheel's axle hangs with its spring free (m): its place in the model (`BUMP`) and the
/// sag that a quarter of the hummer's weight gives the spring, so the hummer stands at its model's height on flat ground.
fn rest_length() -> f32 {
    BUMP + MASS * 0.25 * GRAVITY / spring()
}

/// The hummer's wheels as its model draws them (`Rig::of`): what the suspension holds up and what is drawn rolling and
/// steering. Measured on the hummer's model (BF_PART_DUMP=f624d98a; the leads' "wheel centres about 0.56-0.58 m up").
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rig {
    /// each wheel's axle in the hummer's frame (x across, the right +; y up from where it stands; z along, the front -z:
    /// play_vehicles.rs `Hull`), in `WHEELS`' order: front left, front right, rear left, rear right. Across and along, the
    /// middle of its tyre's cluster; up, the middle of its rim's (the real one's: (-1.45, 0.575, -2.145), (1.465, 0.575,
    /// -2.145), (-1.45, 0.575, 2.005), (1.475, 0.575, 2.005))
    pub axle: [Vec3; 4],
    /// each tyre's box in the hummer's frame (its cluster's): what the drawn wheels are cut out of the model by
    pub tyre: [(Vec3, Vec3); 4],
    /// the axle's height over its tyre's lowest point (m): 0.575. The tyre is modelled flattened under the axle (the lowest
    /// vertices 0.575 from it, the rest 0.62 to 0.65), as a loaded tyre is: so this is the radius the suspension holds the
    /// hummer up by, and the model's tyres stand on the ground
    pub radius: f32,
    /// the tyre's radius along the hummer (m): half its cluster's length, 0.645; what it rolls by (`Wheel::rate`)
    pub rolling: f32,
}

impl Rig {
    /// The wheels from the model's tyre vertices (`tyres`, in the hummer's frame) and its rims' (`rims`): the tyres split in
    /// four about their box's middle, across and along. None unless each quarter has a tyre.
    pub fn of(tyres: &[Vec3], rims: &[Vec3]) -> Option<Rig> {
        let (lo, hi) = bounds(tyres.iter().copied())?;
        let mid = (lo + hi) * 0.5;
        let quarter = |p: Vec3| (p.x > mid.x) as usize + 2 * (p.z > mid.z) as usize;
        let mut tyre = [(Vec3::ZERO, Vec3::ZERO); 4];
        let mut axle = [Vec3::ZERO; 4];
        let (mut radius, mut rolling) = (0.0f32, 0.0f32);
        for (k, (t, a)) in tyre.iter_mut().zip(&mut axle).enumerate() {
            let (tl, th) = bounds(tyres.iter().copied().filter(|p| quarter(*p) == k))?;
            let rim = bounds(rims.iter().copied().filter(|p| quarter(*p) == k));
            let length = (th.z - tl.z) * 0.5;
            let up = rim.map_or(th.y - length, |(rl, rh)| (rl.y + rh.y) * 0.5);
            *t = (tl, th);
            *a = Vec3::new((tl.x + th.x) * 0.5, up, (tl.z + th.z) * 0.5);
            radius += (up - tl.y) * 0.25;
            rolling += length * 0.25;
        }
        Some(Rig { axle, tyre, radius, rolling })
    }

    /// The wheel whose tyre's box (`WHEEL_SLACK` wider) holds `p` (in the hummer's frame), if one does.
    pub fn wheel_of(&self, p: Vec3) -> Option<usize> {
        self.tyre.iter().position(|(lo, hi)| p.cmpge(*lo - Vec3::splat(WHEEL_SLACK)).all() && p.cmple(*hi + Vec3::splat(WHEEL_SLACK)).all())
    }
}

/// The box round `points`; None for none.
fn bounds(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.fold(None, |b: Option<(Vec3, Vec3)>, p| Some(b.map_or((p, p), |(l, h)| (l.min(p), h.max(p)))))
}

/// What the driver asks this frame: the throttle and the brake (0..1; at a stop the brake reverses), the steering (-1..1,
/// right positive as the stick's x), and whether anyone drives (nobody: the handbrake holds it, the wheels go straight).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Controls {
    pub throttle: f32,
    pub brake: f32,
    pub steer: f32,
    pub driver: bool,
}

impl Controls {
    /// Whether the driver pushes anything: what wakes a resting hummer (and makes a hummer drivable at all, the first time).
    fn asked(&self) -> bool {
        self.driver && (self.throttle > 0.0 || self.brake > 0.0 || self.steer != 0.0)
    }
}

/// What the wheels do along their headings this substep (`pedal`): pull (N, all the wheels on the ground together, + the
/// hummer's front), brake (N, against the way each wheel rolls, never past a stop), or hold (each wheel's roll taken away,
/// within its grip: the brakes at a stop, and the handbrake).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pedal {
    Drive(f32),
    Brake(f32),
    Hold,
}

/// The pedals at `speed` (m/s along the hummer's front, backward negative), the demo's own logic: no driver, the handbrake;
/// the brake while going forward brakes; the throttle while going backward brakes; the throttle pulls forward (`engine`);
/// the brake at a stop or going backward pulls backward; nothing pressed, the hummer rolls to a stop (`COAST`) and the
/// brakes hold it under `HOLD_SPEED`.
fn pedal(c: Controls, speed: f32) -> Pedal {
    if !c.driver {
        return Pedal::Hold;
    }
    let (throttle, brake) = (c.throttle.clamp(0.0, 1.0), c.brake.clamp(0.0, 1.0));
    if brake > 0.0 && speed > HOLD_SPEED {
        Pedal::Brake(brake * BRAKE * MASS)
    } else if throttle > 0.0 && speed < -HOLD_SPEED {
        Pedal::Brake(throttle * BRAKE * MASS)
    } else if throttle > 0.0 {
        engine(throttle, speed, TOP_SPEED, LAUNCH, 1.0)
    } else if brake > 0.0 {
        engine(brake, -speed, REVERSE_SPEED, REVERSE_LAUNCH, -1.0)
    } else if speed.abs() < HOLD_SPEED {
        Pedal::Hold
    } else {
        Pedal::Brake(COAST * MASS)
    }
}

/// The engine with a pedal of `share` (0..1) at `speed` (m/s, the way it pulls positive), pulling `way` (+1 forward, -1
/// back): toward the pedal's share of `top`, at `launch` from a start and `POWER` over the speed beyond, both x the pedal
/// and faded out over the last `TAPER`; past the pedal's speed it brakes, faded in over `TAPER` to `COAST`.
fn engine(share: f32, speed: f32, top: f32, launch: f32, way: f32) -> Pedal {
    let aim = share * top;
    if speed > aim {
        return Pedal::Brake(COAST * MASS * ((speed - aim) / TAPER).min(1.0));
    }
    let pull = launch.min(POWER / speed.max(1e-3)) * ((aim - speed) / TAPER).min(1.0);
    Pedal::Drive(way * share * pull * MASS)
}

/// How much of full lock the stick gets at `speed` (m/s): all of it up to `STEER_FULL`, then 1 / (1 + the speed over it /
/// `STEER_FADE`). **The demo's**, so a turn at speed stays within the tyres' grip.
fn lock_share(speed: f32) -> f32 {
    1.0 / (1.0 + ((speed - STEER_FULL) / STEER_FADE).max(0.0))
}

/// Full lock (radians, the bicycle model's angle) that turns the hummer's origin round a circle `circle` m across at a low
/// speed: the turning centre on the rear axle's line (`rear` its z, the front axle's `front`), as far across as puts the
/// origin half the circle from it.
fn full_lock(front: f32, rear: f32, circle: f32) -> f32 {
    let r = circle * 0.5;
    let across = (r * r - rear * rear).max(1e-3).sqrt();
    ((rear - front) / across).atan()
}

/// A front wheel's steer (radians about the hummer's up, left +) for the steering `steer` (the bicycle model's), the wheel
/// `x` across (m, the right +) and `wheelbase` m ahead of the rear axle: Ackermann's, every wheel's heading square to the
/// line from the one turning centre, so none scrubs (the inner wheel turns more).
fn wheel_steer(steer: f32, x: f32, wheelbase: f32) -> f32 {
    if steer.abs() < 1e-5 {
        return steer;
    }
    (wheelbase / (x + wheelbase / steer.tan())).atan()
}

/// One wheel as it drives (`Car`).
#[derive(Clone, Copy, Debug, Default)]
struct Wheel {
    /// how far its axle hangs below its travel's top (m, 0 to `TRAVEL`): `BUMP` at the model's place
    extension: f32,
    /// its steer (radians about the hummer's up, left +)
    steer: f32,
    /// its turn about its axle (radians) and how fast it turns (rad/s)
    spin: f32,
    rate: f32,
    /// its contact this substep, if it is on the ground
    touch: Option<Touch>,
}

/// A wheel's contact (`Car::wheel_contact`).
#[derive(Clone, Copy, Debug)]
struct Touch {
    /// where the tyre meets the ground, and the ground's normal
    at: Vec3,
    normal: Vec3,
    /// the force the suspension pushes with (N)
    load: f32,
    /// how far the spring is pressed from its free length (m; past the travel's top, more)
    compression: f32,
    /// the ground's world-material id (`Face::material`)
    material: u8,
}

/// A contact of the body with a face (`Car::find_contacts`), the ragdoll's (play_ragdoll.rs `Contact`) for one body.
#[derive(Clone, Copy, Debug)]
struct Contact {
    /// the ball's middle from the centre of mass, in the hummer's frame (scaled)
    point: Vec3,
    /// the way out (unit) and where the ball's middle has to be out to along it (`n . p >= d`)
    n: Vec3,
    d: f32,
    /// its speed along `n` as the substep's move began (for the bounce)
    vn0: f32,
    /// how far the substep's solve has moved it out (the friction's limit)
    lambda: f32,
}

/// A hummer as it drives: its layout from the model (scaled by its placement) and its body's state. Made at its first
/// drive (`Car::new`), kept for the map (`Driving`).
#[derive(Clone, Debug)]
pub(super) struct Car {
    /// its level object (`Tri::object`, `LevelObject`) and its placement's name (the logs')
    pub object: u32,
    pub name: u32,
    /// its wheels as the model has them (unscaled: the drawn wheels' places)
    rig: Rig,
    /// its placement's scale: the model's, kept as it is drawn; the frame the physics turns and moves is unscaled, and the
    /// layout below is scaled by it
    scale: Vec3,
    /// the axles, the centre of mass, the body's balls and box, in the hummer's frame (scaled)
    axle: [Vec3; 4],
    com: Vec3,
    points: Vec<Vec3>,
    lo: Vec3,
    hi: Vec3,
    /// the tyres' radii (scaled: `Rig::radius`, `Rig::rolling`)
    radius: f32,
    rolling: f32,
    /// the wheelbase (m) and full lock (radians)
    wheelbase: f32,
    lock: f32,
    /// the inverse of the inertia about its own axes (a box's: the hull's size)
    inv_inertia: Vec3,
    /// how far from the centre of mass its farthest part is (m): what the faces are gathered round
    reach: f32,
    /// the centre of mass, the turn, the speed and the spin (the world's)
    x: Vec3,
    q: Quat,
    v: Vec3,
    w: Vec3,
    /// the steering now (radians, the bicycle model's, left +)
    steer: f32,
    wheels: [Wheel; 4],
    /// how long it has been still with nothing asked of it (s), and whether it rests (`settle`)
    still: f32,
    pub asleep: bool,
    /// the body's contacts in the last substep (the log)
    touching: usize,
    /// the model's root its drawn wheels were cut on (`pose_wheels`), once they are
    drawn: Option<Entity>,
}

impl Car {
    /// The car of hummer `v` with wheels `rig`, standing still where `place` (its placement now, `Vehicle::place`) has it.
    pub fn new(v: &Vehicle, rig: Rig, place: Mat4) -> Car {
        let (scale, q, at) = place.to_scale_rotation_translation();
        let axle = rig.axle.map(|a| a * scale);
        let (front, rear) = ((axle[0].z + axle[1].z) * 0.5, (axle[2].z + axle[3].z) * 0.5);
        let com = Vec3::new(0.0, COM_UP * scale.y, (front + rear) * 0.5);
        let (lo, hi) = (Vec3::new(v.hull.lo.x, BODY_FLOOR, v.hull.lo.z) * scale, v.hull.hi * scale);
        let size = (v.hull.hi - v.hull.lo) * scale;
        // (a solid box's: m (b^2 + c^2) / 12 about each axis)
        let inertia = Vec3::new(size.y * size.y + size.z * size.z, size.x * size.x + size.z * size.z, size.x * size.x + size.y * size.y) * (MASS / 12.0);
        let points = surface_points(lo, hi, POINT_RADIUS, POINT_SPACING);
        let corners = [lo, hi, Vec3::new(lo.x, 0.0, lo.z), Vec3::new(hi.x, 0.0, hi.z), Vec3::new(lo.x, hi.y, hi.z), Vec3::new(hi.x, 0.0, lo.z)];
        let reach = corners.iter().map(|c| (*c - com).length()).fold(0.0, f32::max);
        let wheels = [Wheel { extension: BUMP, ..default() }; 4];
        Car { object: v.object as u32, name: v.name, radius: rig.radius * scale.y, rolling: rig.rolling * scale.y, rig, scale, axle, com, points, lo, hi,
              wheelbase: rear - front, lock: full_lock(front, rear, TURN_CIRCLE), inv_inertia: inertia.recip(), reach, x: at + q * com, q,
              v: Vec3::ZERO, w: Vec3::ZERO, steer: 0.0, wheels, still: 0.0, asleep: false, touching: 0, drawn: None }
    }

    /// Its placement now: its model's origin and turn (the centre of mass moved back), and the level's scale.
    pub fn place(&self) -> Transform {
        Transform { translation: self.x - self.q * self.com, rotation: self.q, scale: self.scale }
    }

    /// Takes up where `place` has it, still: a resting hummer someone else has moved since (the map editor, #187; a test hook).
    fn put(&mut self, place: Mat4) {
        let (_, q, at) = place.to_scale_rotation_translation();
        self.q = q;
        self.x = at + q * self.com;
        self.v = Vec3::ZERO;
        self.w = Vec3::ZERO;
    }

    /// A point of the hummer's frame (scaled) in the world.
    fn world(&self, p: Vec3) -> Vec3 {
        self.x + self.q * (p - self.com)
    }

    /// The inverse inertia in the world's frame.
    fn inv_inertia_world(&self) -> Mat3 {
        let r = Mat3::from_quat(self.q);
        r * Mat3::from_diagonal(self.inv_inertia) * r.transpose()
    }

    /// How hard the body is to move along `n` at `r` from its centre of mass (the inverse of the effective mass).
    fn give(&self, r: Vec3, n: Vec3, ii: &Mat3) -> f32 {
        let rn = r.cross(n);
        1.0 / MASS + rn.dot(*ii * rn)
    }

    /// An impulse `j` (N s) at `r` from the centre of mass.
    fn push(&mut self, r: Vec3, j: Vec3, ii: &Mat3) {
        self.v += j / MASS;
        self.w += *ii * r.cross(j);
    }

    /// Its speed along its front (m/s, backward negative).
    pub fn speed(&self) -> f32 {
        self.v.dot(self.q * Vec3::NEG_Z)
    }

    /// A frame of `dt` s with controls `c`, in equal substeps of at most `MAX_STEP`, against `faces` (the world round it, its
    /// own collision left out); then whether it rests (`settle`).
    pub fn advance(&mut self, dt: f32, c: Controls, faces: &[Face]) {
        let n = ((dt / MAX_STEP) - 1e-3).ceil().max(1.0) as u32;
        let h = dt / n as f32;
        for _ in 0..n {
            self.substep(h, c, faces);
        }
        self.settle(dt, c);
    }

    /// The steering it turns to with controls `c` at its speed now: the stick's share of the lock its speed allows; none
    /// without a driver.
    fn wanted_steer(&self, c: Controls) -> f32 {
        if c.driver { -c.steer.clamp(-1.0, 1.0) * self.lock * lock_share(self.speed().abs()) } else { 0.0 }
    }

    /// One substep of `h` s: the steering, the wheels' contacts and loads, gravity, the springs' push and the tyres', the
    /// move, the body's contacts. The loads are measured before gravity's pull is added (the dampers would take it for a
    /// fall, and the hummer would stand a centimetre high), the tyres' pushes after it (so they hold what it adds in the same
    /// substep: a held hummer doesn't creep down a slope by a substep's fall each substep).
    fn substep(&mut self, h: f32, c: Controls, faces: &[Face]) {
        let want = self.wanted_steer(c);
        self.steer += (want - self.steer).clamp(-STEER_RATE * h, STEER_RATE * h);
        for i in 0..4 {
            self.wheels[i].steer = if i < 2 { wheel_steer(self.steer, self.axle[i].x, self.wheelbase) } else { 0.0 };
        }
        let pedal = pedal(c, self.speed());
        let ii = self.inv_inertia_world();
        // the wheels on the ground and their loads
        for i in 0..4 {
            let touch = self.wheel_contact(i, faces);
            let wheel = &mut self.wheels[i];
            wheel.touch = touch;
            wheel.extension = match touch {
                Some(t) => (rest_length() - t.compression).clamp(0.0, TRAVEL),
                None => (wheel.extension + DROP_SPEED * h).min(TRAVEL),
            };
        }
        self.v.y -= GRAVITY * h;
        for i in 0..4 {
            if let Some(t) = self.wheels[i].touch {
                self.push(t.at - self.x, t.normal * (t.load * h), &ii);
            }
        }
        self.tyres(pedal, h, &ii);
        for i in 0..4 {
            match self.wheels[i].touch {
                // (it rolls with the ground under it: forward is a turn about -x)
                Some(t) => {
                    let r = t.at - self.x;
                    let along = self.q * (Quat::from_rotation_y(self.wheels[i].steer) * Vec3::NEG_Z);
                    self.wheels[i].rate = -(self.v + self.w.cross(r)).dot(along) / self.rolling;
                }
                // (a wheel off the ground slows by itself)
                None => self.wheels[i].rate *= 1.0 - (2.0 * h).min(1.0),
            }
        }
        for w in &mut self.wheels {
            w.spin = (w.spin + w.rate * h) % std::f32::consts::TAU;
        }
        // the move, then the body's contacts held by moving it out (the ragdoll's way, play_ragdoll.rs)
        let (x0, q0) = (self.x, self.q);
        self.x += self.v * h;
        self.q = (self.q + Quat::from_xyzw(self.w.x, self.w.y, self.w.z, 0.0) * self.q * (0.5 * h)).normalize();
        let mut contacts = self.find_contacts(faces);
        self.touching = contacts.len();
        if contacts.is_empty() {
            return;
        }
        for _ in 0..ITERATIONS {
            for c in &mut contacts {
                self.solve_contact(c);
            }
        }
        self.v = (self.x - x0) / h;
        let dq = self.q * q0.inverse();
        let dq = if dq.w < 0.0 { -dq } else { dq };
        self.w = Vec3::new(dq.x, dq.y, dq.z) * (2.0 / h);
        self.contact_velocities(&contacts, h);
    }

    /// The tyres' pushes for a substep of `h` s with the pedals at `pedal` (`ii` the inverse inertia in the world's frame): at
    /// each wheel on the ground, across its heading the push that stops it sliding sideways, and along it the pedals' (the
    /// engine's pull shared among the wheels on the ground, the brakes' up to what stops the wheel's roll, the hold's all of
    /// that), the two together within the tyre's grip (`GRIP` x its load). Solved as sequential impulses (the wheels one
    /// after another, each from the speeds the last left), `TYRE_ITERATIONS` times over, each wheel's pushes summed and the sum
    /// held to its limits, so the four agree: once over, the wheels pulled against each other and a hummer driven straight
    /// drifted 1.5 m sideways in 130 m.
    fn tyres(&mut self, pedal: Pedal, h: f32, ii: &Mat3) {
        let grounded = self.wheels.iter().filter(|w| w.touch.is_some()).count();
        if grounded == 0 {
            return;
        }
        let share = 1.0 / grounded as f32;
        // (each wheel's contact from the centre of mass, its heading along the ground and across it, its grip; and the pushes
        // summed: (across, along))
        let mut at: [Option<(Vec3, Vec3, Vec3, f32)>; 4] = [None; 4];
        for (i, a) in at.iter_mut().enumerate() {
            let Some(t) = self.wheels[i].touch else { continue };
            let heading = self.q * (Quat::from_rotation_y(self.wheels[i].steer) * Vec3::NEG_Z);
            let along = (heading - t.normal * heading.dot(t.normal)).normalize_or_zero();
            if along != Vec3::ZERO {
                *a = Some((t.at - self.x, along, t.normal.cross(along), GRIP * t.load * h));
            }
        }
        let mut sum = [Vec2::ZERO; 4];
        for _ in 0..TYRE_ITERATIONS {
            for i in 0..4 {
                let Some((r, along, across, most)) = at[i] else { continue };
                let vel = self.v + self.w.cross(r);
                let (va, vc) = (vel.dot(along), vel.dot(across));
                let side = sum[i].x - vc / self.give(r, across, ii);
                let stop = sum[i].y - va / self.give(r, along, ii);
                let roll = match pedal {
                    Pedal::Drive(f) => f * share * h,
                    Pedal::Brake(f) => stop.clamp(-f * share * h, f * share * h),
                    Pedal::Hold => stop,
                };
                let mut want = Vec2::new(side, roll);
                if want.length() > most {
                    want *= most / want.length();
                }
                let d = want - sum[i];
                sum[i] = want;
                self.push(r, across * d.x + along * d.y, ii);
            }
        }
    }

    /// Wheel `i`'s contact with the ground: a ray down the hummer's up from a radius over its travel's top (so ground come
    /// over the top is found, and the bump stop meets it) to its tyre's bottom at full droop (`ground_ray`), and the load
    /// its spring, its stop and its damper give there (none pulls). None off the ground.
    fn wheel_contact(&self, i: usize, faces: &[Face]) -> Option<Touch> {
        let up = self.q * Vec3::Y;
        let top = self.world(self.axle[i]) + up * BUMP;
        let origin = top + up * self.radius;
        let (t, normal, material) = ground_ray(faces, origin, -up, 2.0 * self.radius + TRAVEL, up)?;
        // (how far below its travel's top the axle is: under 0, past the stop)
        let extension = t - 2.0 * self.radius;
        let compression = rest_length() - extension;
        let pressed = spring() * compression.max(0.0) + BUMP_STOP * spring() * (-extension).max(0.0);
        let rising = (self.v + self.w.cross(top - self.x)).dot(up);
        let load = (pressed - damper() * rising).max(0.0);
        Some(Touch { at: origin - up * t, normal, load, compression, material })
    }

    /// The body's contacts where it is now: each of its balls (`points`) that meets a face (the closest point of the face
    /// within the ball; a ball whose middle has gone behind the face's plane, over the face itself), the face taken from the
    /// side the body's middle is on (one facing away holds nothing: its twin does, as the ragdoll's). A face whose plane is
    /// clear of the body's box (`clear_of`) is passed at once.
    fn find_contacts(&self, faces: &[Face]) -> Vec<Contact> {
        let axes = [self.q * Vec3::X, self.q * Vec3::Y, self.q * Vec3::Z];
        let half = (self.hi - self.lo) * 0.5 + Vec3::splat(0.01);
        let middle = self.world((self.lo + self.hi) * 0.5);
        let mut out = vec![];
        for f in faces {
            let n = if f.two_sided && (middle - f.v[0]).dot(f.n) < 0.0 { -f.n } else { f.n };
            if (middle - f.v[0]).dot(n) < 0.0 || clear_of(middle, axes, half, &f.v, n) {
                continue;
            }
            for &p in &self.points {
                let at = self.world(p);
                let s = (at - f.v[0]).dot(n);
                if s >= POINT_RADIUS || s <= -DEEP {
                    continue;
                }
                let close = super::ragdoll::closest_on_triangle(at, f.v);
                let (way, depth) = if s >= 0.0 {
                    let off = at - close;
                    let d = off.length();
                    if d >= POINT_RADIUS {
                        continue;
                    }
                    (if d > 1e-6 { off / d } else { n }, POINT_RADIUS - d)
                } else {
                    if close.distance(at - n * s) > EDGE_SLACK {
                        continue;
                    }
                    (n, POINT_RADIUS - s)
                };
                let r = at - self.x;
                out.push(Contact { point: p - self.com, n: way, d: way.dot(at) + depth, vn0: way.dot(self.v + self.w.cross(r)), lambda: 0.0 });
            }
        }
        out
    }

    /// Contact `c` held: its ball moved out to its plane by moving and turning the body (its effective mass's share of each).
    fn solve_contact(&mut self, c: &mut Contact) {
        let r = self.q * c.point;
        let depth = c.d - c.n.dot(self.x + r);
        if depth <= 0.0 {
            return;
        }
        let ii = self.inv_inertia_world();
        let push = depth / self.give(r, c.n, &ii);
        self.x += c.n * (push / MASS);
        let turn = ii * r.cross(c.n) * push;
        self.q = (self.q + Quat::from_xyzw(turn.x, turn.y, turn.z, 0.0) * self.q * 0.5).normalize();
        c.lambda += push;
    }

    /// The contacts' speeds after a substep's solve (the ragdoll's `contact_velocities`): one pushed out leaves at
    /// `RESTITUTION` of the speed it came in at (none below 2 g h), then its speed across the face is taken away up to
    /// `BODY_FRICTION` x the push.
    fn contact_velocities(&mut self, contacts: &[Contact], h: f32) {
        let ii = self.inv_inertia_world();
        for c in contacts.iter().filter(|c| c.lambda > 0.0) {
            let r = self.q * c.point;
            let vn = c.n.dot(self.v + self.w.cross(r));
            let leave = if c.vn0 < -2.0 * GRAVITY * h { -RESTITUTION * c.vn0 } else { 0.0 };
            if (vn - leave).abs() > 1e-6 {
                let k = self.give(r, c.n, &ii);
                self.push(r, c.n * ((leave - vn) / k), &ii);
            }
            let vp = self.v + self.w.cross(r);
            let vt = vp - c.n * c.n.dot(vp);
            let speed = vt.length();
            if speed > 1e-6 {
                let t = vt / speed;
                let k = self.give(r, t, &ii);
                self.push(r, -t * (BODY_FRICTION * c.lambda / h).min(speed / k), &ii);
            }
        }
    }

    /// The frame's end: still, with nothing asked of it, for `SLEEP_TIME`, it rests (its speeds put to 0; `advance` isn't
    /// called again until a control is pushed).
    fn settle(&mut self, dt: f32, c: Controls) {
        let still = self.v.length() < SLEEP_SPEED && self.w.length() < SLEEP_SPIN && (self.steer - self.wanted_steer(c)).abs() < 1e-4;
        self.still = if !c.asked() && still { self.still + dt } else { 0.0 };
        if self.still >= SLEEP_TIME {
            self.asleep = true;
            self.v = Vec3::ZERO;
            self.w = Vec3::ZERO;
            for w in &mut self.wheels {
                w.rate = 0.0;
            }
        }
    }

    /// The box round it and its reach this frame (`dt` s at its speed), with `FACE_MARGIN`: the faces to gather.
    fn gather(&self, dt: f32) -> (Vec3, Vec3) {
        let e = Vec3::splat(self.reach + DROOP + self.radius + self.v.length() * dt + FACE_MARGIN);
        (self.x - e, self.x + e)
    }

    /// Drawn wheel `i`'s place on the model's root (unscaled): its axle raised or dropped by the suspension, turned by the
    /// steering and spun by the roll.
    pub fn wheel_pose(&self, i: usize) -> Transform {
        let w = &self.wheels[i];
        let lift = (BUMP - w.extension) / self.scale.y.max(1e-3);
        Transform::from_translation(self.rig.axle[i] + Vec3::Y * lift).with_rotation(Quat::from_rotation_y(w.steer) * Quat::from_rotation_x(w.spin))
    }
}

/// Balls of radius `r` over the surface of the box `lo`..`hi`, each touching it from inside, at most `spacing` apart.
fn surface_points(lo: Vec3, hi: Vec3, r: f32, spacing: f32) -> Vec<Vec3> {
    let (a, b) = (lo + Vec3::splat(r), (hi - Vec3::splat(r)).max(lo + Vec3::splat(r)));
    let n = ((b - a) / spacing).ceil().max(Vec3::ONE);
    let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
    let at = |i: usize, k: usize, a: f32, b: f32| a + (b - a) * i as f32 / k as f32;
    let mut out = vec![];
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                if i == 0 || i == nx || j == 0 || j == ny || k == 0 || k == nz {
                    out.push(Vec3::new(at(i, nx, a.x, b.x), at(j, ny, a.y, b.y), at(k, nz, a.z, b.z)));
                }
            }
        }
    }
    out
}

/// Whether the box (its middle, its three axes and half sizes) is clear of triangle `v` (normal `n`) on one of four axes:
/// the box's own and the triangle's normal (a quick part of the separating-axis test: a face that passes it may still be
/// clear, and `find_contacts`' balls then find nothing).
fn clear_of(middle: Vec3, axes: [Vec3; 3], half: Vec3, v: &[Vec3; 3], n: Vec3) -> bool {
    for (k, a) in axes.iter().enumerate() {
        let c = a.dot(middle);
        let (lo, hi) = v.iter().map(|p| a.dot(*p)).fold((f32::MAX, f32::MIN), |(l, h), d| (l.min(d), h.max(d)));
        if lo > c + half[k] || hi < c - half[k] {
            return true;
        }
    }
    let r = half.x * n.dot(axes[0]).abs() + half.y * n.dot(axes[1]).abs() + half.z * n.dot(axes[2]).abs();
    n.dot(middle - v[0]).abs() > r
}

/// Where a wheel's ray from `origin` along `dir` (unit) meets the ground within `max`: the nearest face met from its front
/// (or either side, `Face::two_sided`) that isn't one of the level's blockers, with its normal and material; None if that
/// face is steeper than `WHEEL_FLOOR` to the hummer's `up` (a wall: the body meets it) or there's none.
fn ground_ray(faces: &[Face], origin: Vec3, dir: Vec3, max: f32, up: Vec3) -> Option<(f32, Vec3, u8)> {
    let mut best: Option<(f32, Vec3, u8)> = None;
    for f in faces.iter().filter(|f| !f.blocker) {
        let n = if f.two_sided && f.n.dot(dir) > 0.0 { -f.n } else { f.n };
        if n.dot(dir) >= 0.0 {
            continue;
        }
        if let Some(t) = ray_triangle(&f.v, origin, dir).filter(|&t| (0.0..=max).contains(&t) && best.is_none_or(|b| t < b.0)) {
            best = Some((t, n, f.material));
        }
    }
    best.filter(|b| b.1.dot(up) >= WHEEL_FLOOR)
}

/// Where a ray (from `o` along unit `d`) crosses triangle `v` (Moller-Trumbore), either side: how far along, if it does.
fn ray_triangle(v: &[Vec3; 3], o: Vec3, d: Vec3) -> Option<f32> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = o - v[0];
    let u = s.dot(p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let w = d.dot(q) / det;
    if w < 0.0 || u + w > 1.0 {
        return None;
    }
    Some(e2.dot(q) / det)
}

/// BF_TEST_DRIVE's entries: (the sim time, the throttle, the steer), each from its time until the next's.
fn parse_drive(v: &str) -> Vec<(f32, f32, f32)> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let n: Option<Vec<f32>> = e.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|f| f.is_finite())).collect();
        let entry = n.filter(|n| n.len() == 3).map(|n| (n[0], n[1].clamp(-1.0, 1.0), n[2].clamp(-1.0, 1.0)));
        if entry.is_none() {
            warn!("BF_TEST_DRIVE: {e:?} isn't <s>,<throttle>,<steer>; skipped");
        }
        entry
    }).collect()
}

/// What BF_TEST_DRIVE's `entries` push at sim time `now`: the last one begun, (throttle, steer); nothing before the first.
fn drive_hook(entries: &[(f32, f32, f32)], now: f32) -> (f32, f32) {
    entries.iter().rev().find(|e| now >= e.0 - HOOK_SLACK).map_or((0.0, 0.0), |e| (e.1, e.2))
}

/// The map's driven hummers (`Car`, made at each one's first drive) and BF_TEST_DRIVE's entries.
#[derive(Resource, Default)]
pub(super) struct Driving {
    cars: Vec<Car>,
    hook: Option<Vec<(f32, f32, f32)>>,
}

/// Leaving the map (play.rs `end_play`): its hummers' bodies go with it.
pub fn leave_map(driving: &mut Driving) {
    driving.cars.clear();
}

/// A drawn wheel's node (`pose_wheels`): the hummer's level object and which wheel (`Rig::axle`'s order).
#[derive(Component, Clone, Copy, Debug)]
struct WheelNode {
    object: u32,
    wheel: usize,
}

/// The driving's systems in the ride's schedule (`VehicleUpdate`, play_vehicles.rs): after the take-over (`control`) and
/// before the view (`place_view`), so the view and the frame's picture have where the hummer is now.
pub fn plugin(app: &mut App) {
    app.init_resource::<Driving>()
        .add_systems(vehicles::VehicleUpdate, (drive, pose_wheels).chain().after(vehicles::control).before(vehicles::place_view)
            .run_if(in_state(AppState::Playing)));
}

/// What the player pushes while driving (`Controls`): the pad's left stick across (its tracker's dead zone: `Pad::drive`)
/// and D / A steer, its right trigger and W the throttle, its left trigger and S the brake, and BF_TEST_DRIVE's entry; none
/// under a cutscene or while the Squad Command menu is up (its own controls).
fn controls(pad: &mut Pad, now: f32, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, hook: (f32, f32), blocked: bool) -> Controls {
    if blocked {
        return Controls { driver: true, ..default() };
    }
    let (stick, rt, lt) = pad.drive(now, pads);
    let key = |k: KeyCode| if keys.pressed(k) { 1.0 } else { 0.0 };
    Controls {
        throttle: rt.max(key(KeyCode::KeyW)).max(hook.0.max(0.0)),
        brake: lt.max(key(KeyCode::KeyS)).max((-hook.0).max(0.0)),
        steer: (stick.x + key(KeyCode::KeyD) - key(KeyCode::KeyA) + hook.1).clamp(-1.0, 1.0),
        driver: true,
    }
}

/// The frame's driving: the ride's controls to its hummer, which is made drivable at its first push (`Car::new`: its
/// collision made movable, `Arena::movable`) and woken by any push; each hummer that isn't resting stepped (`Car::advance`)
/// against the faces round it, and its collision, model and scenery record put where it is (play_moving.rs
/// `move_placed`). Nothing under a pause (the frame's time is none), nor with no ride and every hummer at rest. A hummer
/// destroyed, broken or taken out is dropped (its wreck stays where it is: Vehicles 7's). BF_VEHICLE_LOG logs each step.
#[allow(clippy::too_many_arguments)]
fn drive(mut driving: ResMut<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, player: Res<Player>, mut pad: ResMut<Pad>,
         keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, menu: Res<super::squad_menu::SquadMenu>,
         roots: Query<(Entity, &LevelObject)>, mut transforms: Query<&mut Transform>, mut scenery: ResMut<super::scenery::Scenery>) {
    let dt = frame_dt(&time);
    if dt <= 0.0 {
        return;
    }
    let Some(arena) = world::arena() else { return };
    // the ride's hummer (none: nothing to do unless a hummer left by its driver is still rolling)
    let ride = ctl.riding().filter(|v| v.rig.is_some()).cloned();
    if ride.is_none() && driving.cars.iter().all(|c| c.asleep) {
        return;
    }
    let now = player.sim_time;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    // (a hummer destroyed, broken or taken out of the world is driven no more: it stays where it is, as its collision does,
    // `Arena::move_object`)
    driving.cars.retain(|c| {
        let whole = arena.breakable(c.object as usize).is_none_or(|b| !arena.is_dead(b) && !arena.is_broken(b) && !arena.is_gone(b));
        if !whole && log {
            println!("t {now:.2}: {} is wrecked: it is driven no more", vehicles::name_of(c.name));
        }
        whole
    });
    let hook = drive_hook(driving.hook.get_or_insert_with(|| parse_drive(&std::env::var("BF_TEST_DRIVE").unwrap_or_default())), now);
    // what the driver pushes
    let pushed = ride.as_ref().map(|_| controls(&mut pad, now, &keys, &pads, hook, script::in_cutscene() || menu.up()));
    if let (Some(v), Some(rig), Some(c)) = (&ride, ride.as_ref().and_then(|v| v.rig.clone()), pushed) {
        let object = v.object as u32;
        let known = driving.cars.iter().position(|k| k.object == object);
        if c.asked() {
            match known {
                None => {
                    let movable = arena.movable(object, v.rest);
                    let car = Car::new(v, rig, v.place());
                    if log {
                        println!("t {now:.2}: {} is driven: {movable:?} its collision moving; mass {MASS} kg, the centre of mass {:.2} over the ground, \
                                  wheels at {:.3?} (radius {:.3}, rolling {:.3}), wheelbase {:.2} m, full lock {:.1} degrees for a {TURN_CIRCLE} m circle; \
                                  springs {:.0} N/m (rest length {:.3} m, travel {BUMP} up and {DROOP} down), dampers {:.0} N s/m; {} body balls",
                                 vehicles::name_of(v.name), car.com.y, car.axle, car.radius, car.rolling, car.wheelbase, car.lock.to_degrees(), spring(),
                                 rest_length(), damper(), car.points.len());
                    }
                    driving.cars.push(car);
                }
                Some(k) if driving.cars[k].asleep => {
                    let place = v.place();
                    let car = &mut driving.cars[k];
                    // (moved since it rested, by the editor or a hook: from there)
                    if car.place().compute_matrix() != place {
                        car.put(place);
                    }
                    car.asleep = false;
                    car.still = 0.0;
                    if log {
                        println!("t {now:.2}: {} wakes", vehicles::name_of(car.name));
                    }
                }
                Some(_) => {}
            }
        }
    }
    for car in driving.cars.iter_mut().filter(|c| !c.asleep) {
        let driven = ride.as_ref().is_some_and(|v| v.object as u32 == car.object);
        let c = if driven { pushed.unwrap_or_default() } else { Controls::default() };
        let (lo, hi) = car.gather(dt);
        let faces = arena.faces_near_except(lo, hi, world::Body::Player, Some(car.object));
        car.advance(dt, c, &faces);
        let root = roots.iter().find(|(_, o)| o.0 == car.object).map(|(e, _)| e);
        super::moving::move_placed(&arena, car.object, car.place(), root, &mut transforms, &mut scenery);
        if log {
            step_log(car, c, now, faces.len());
        }
    }
}

/// BF_VEHICLE_LOG's line for a frame of hummer `car` driven with `c` at sim time `now` (`faces` gathered round it): where its
/// origin is, its heading (degrees, the player's yaw convention), its speed (along its front, and all of it), its turn, the
/// steering, the pedals, each wheel's contact (on: how far its spring is pressed and the ground's material; off) and the
/// body's contacts; and its coming to rest.
fn step_log(car: &Car, c: Controls, now: f32, faces: usize) {
    let place = car.place();
    let front = place.rotation * Vec3::NEG_Z;
    let wheels: Vec<String> = car.wheels.iter().zip(WHEELS).map(|(w, name)| match w.touch {
        Some(t) => format!("{name} on {:.3} m mat {}", t.compression, t.material),
        None => format!("{name} off"),
    }).collect();
    println!("t {now:.2}: {} at {:.3} heading {:.2}, speed {:.2} m/s ({:.2} all), turning {:.1} deg/s, steer {:.1} deg; throttle {:.2} brake {:.2} steer {:.2}{}; {}; body {} contacts, {faces} faces",
             vehicles::name_of(car.name), place.translation, (-front.x).atan2(-front.z).to_degrees(), car.speed(), car.v.length(),
             car.w.dot(place.rotation * Vec3::Y).to_degrees(), car.steer.to_degrees(), c.throttle, c.brake, c.steer, if c.driver { "" } else { " (nobody driving)" },
             wheels.join(", "), car.touching);
    if car.asleep {
        println!("t {now:.2}: {} comes to rest at {:.3} heading {:.2}", vehicles::name_of(car.name), place.translation, (-front.x).atan2(-front.z).to_degrees());
    }
}

/// The drawn wheels: at a hummer's first drive its model's wheel parts (each drawn part of its root whose every vertex is
/// in a tyre's box, `Rig::wheel_of`: the tyres, the rims and the discs behind them) are hidden and cut into four, one a
/// wheel (each triangle the wheel's its middle is in), each on a node of its own under the root at its axle (`WheelNode`); each
/// frame after, the nodes are put where `Car::wheel_pose` has them. A root made again (the map editor's) is cut again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pose_wheels(mut commands: Commands, mut driving: ResMut<Driving>, roots: Query<(Entity, &LevelObject, &Children)>,
               parts: Query<(&Mesh3d, &Transform, Option<&MeshMaterial3d<LevelMaterial>>), Without<WheelNode>>, mut meshes: ResMut<Assets<Mesh>>,
               mut vis: Query<&mut Visibility>, mut nodes: Query<(&WheelNode, &mut Transform)>) {
    for car in driving.cars.iter_mut() {
        let Some((root, _, children)) = roots.iter().find(|(_, o, _)| o.0 == car.object) else { continue };
        if car.drawn == Some(root) {
            continue;
        }
        car.drawn = Some(root);
        let wheels: [Entity; 4] = std::array::from_fn(|i| {
            commands.spawn((WheelNode { object: car.object, wheel: i }, car.wheel_pose(i), Visibility::default(), Name::new(format!("wheel {}", WHEELS[i])),
                            ChildOf(root))).id()
        });
        let mut cut = 0;
        for child in children.iter() {
            let Ok((mesh, at, material)) = parts.get(child) else { continue };
            let Some(m) = meshes.get(&mesh.0).cloned() else { continue };
            let Some(VertexAttributeValues::Float32x3(positions)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
            let place = at.compute_matrix();
            let placed: Vec<Vec3> = positions.iter().map(|p| place.transform_point3(Vec3::from(*p))).collect();
            if placed.is_empty() || !placed.iter().all(|p| car.rig.wheel_of(*p).is_some()) {
                continue;
            }
            let Some(indices) = m.indices().map(|i| i.iter().map(|i| i as u32).collect::<Vec<u32>>()) else { continue };
            for (i, &node) in wheels.iter().enumerate() {
                let mine: Vec<u32> = indices.chunks_exact(3)
                    .filter(|t| car.rig.wheel_of((placed[t[0] as usize] + placed[t[1] as usize] + placed[t[2] as usize]) / 3.0) == Some(i))
                    .flatten().copied().collect();
                if mine.is_empty() {
                    continue;
                }
                // (the part's own vertices, only this wheel's triangles; placed on the node as it was on the root)
                let mut part = m.clone();
                part.insert_indices(Indices::U32(mine));
                let local = Transform::from_matrix(Mat4::from_translation(-car.rig.axle[i]) * place);
                let e = commands.spawn((Mesh3d(meshes.add(part)), local, NotShadowCaster, ChildOf(node))).id();
                if let Some(mat) = material {
                    commands.entity(e).insert(mat.clone());
                }
            }
            if let Ok(mut v) = vis.get_mut(child) {
                *v = Visibility::Hidden;
            }
            cut += 1;
        }
        if std::env::var("BF_VEHICLE_LOG").is_ok() {
            println!("{}: its drawn wheels cut from {cut} of its model's parts", vehicles::name_of(car.name));
        }
    }
    for (node, mut tr) in &mut nodes {
        if let Some(car) = driving.cars.iter().find(|c| c.object == node.object) {
            let want = car.wheel_pose(node.wheel);
            if *tr != want {
                *tr = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::vehicles::Hull;

    /// The real hummer's wheels as `Rig::of` measures them on sdm_e10's `fv_hummer_0` (BF_PART_DUMP=f624d98a's clusters).
    fn rig() -> Rig {
        Rig { axle: [Vec3::new(-1.45, 0.575, -2.145), Vec3::new(1.465, 0.575, -2.145), Vec3::new(-1.45, 0.575, 2.005), Vec3::new(1.475, 0.575, 2.005)],
              tyre: [(Vec3::new(-1.73, 0.0, -2.79), Vec3::new(-1.17, 1.21, -1.5)), (Vec3::new(1.18, 0.0, -2.79), Vec3::new(1.75, 1.21, -1.5)),
                     (Vec3::new(-1.73, 0.0, 1.36), Vec3::new(-1.17, 1.21, 2.65)), (Vec3::new(1.2, 0.0, 1.36), Vec3::new(1.76, 1.21, 2.65))],
              radius: 0.575, rolling: 0.645 }
    }

    /// The real hummer (play_vehicles.rs's tests' hull) with `rig`, placed at `place`.
    fn car(place: Mat4) -> Car {
        let v = Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: 7, rest: place,
                          hull: Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) }, door_z: -0.42, rig: Some(rig()) };
        Car::new(&v, rig(), place)
    }

    /// A face of corners `a`, `b`, `c` facing their winding's way.
    fn face(a: Vec3, b: Vec3, c: Vec3) -> Face {
        Face { v: [a, b, c], n: (b - a).cross(c - a).normalize(), two_sided: false, blocker: false, material: 5 }
    }

    /// Flat ground at height 0, 1 km across.
    fn flat() -> Vec<Face> {
        let (a, b, c, d) = (Vec3::new(-500.0, 0.0, -500.0), Vec3::new(500.0, 0.0, -500.0), Vec3::new(500.0, 0.0, 500.0), Vec3::new(-500.0, 0.0, 500.0));
        vec![face(a, d, b), face(b, d, c)]
    }

    /// Ground rising toward -z at `deg` degrees from z = `from` on (flat at height 0 before it), 1 km across.
    fn ramp(deg: f32, from: f32) -> Vec<Face> {
        let rise = deg.to_radians().tan();
        let y = |z: f32| (from - z).max(0.0) * rise;
        let (a, b) = (Vec3::new(-500.0, 0.0, 500.0), Vec3::new(500.0, 0.0, 500.0));
        let (c, d) = (Vec3::new(500.0, y(from), from), Vec3::new(-500.0, y(from), from));
        let (e, f) = (Vec3::new(500.0, y(-500.0), -500.0), Vec3::new(-500.0, y(-500.0), -500.0));
        vec![face(a, b, d), face(b, c, d), face(d, c, f), face(c, e, f)]
    }

    /// Ground rising toward -z at `deg` degrees through the origin, 1 km across.
    fn plane(deg: f32) -> Vec<Face> {
        let rise = 500.0 * deg.to_radians().tan();
        let (a, b) = (Vec3::new(-500.0, -rise, 500.0), Vec3::new(500.0, -rise, 500.0));
        let (c, d) = (Vec3::new(500.0, rise, -500.0), Vec3::new(-500.0, rise, -500.0));
        vec![face(a, b, d), face(b, c, d)]
    }

    /// A hummer at the origin facing -z, run `seconds` at 15 fps (the captures' step) with `c`, on `faces`; each frame's
    /// (time, its origin, its speed along its front) given to `each`.
    fn run(car: &mut Car, seconds: f32, c: Controls, faces: &[Face], mut each: impl FnMut(f32, Vec3, f32)) {
        let dt = 1.0 / 15.0;
        let frames = (seconds / dt).round() as usize;
        for k in 0..frames {
            if !car.asleep || c.asked() {
                car.asleep = false;
                car.advance(dt, c, faces);
            }
            each((k + 1) as f32 * dt, car.place().translation, car.speed());
        }
    }

    /// Full throttle.
    fn gas(t: f32) -> Controls {
        Controls { throttle: t, driver: true, ..default() }
    }

    /// The real hummer's clusters give the wheels the model has (`Rig::of`): the axles in the tyres' middle across and
    /// along and the rims' up, the tyre's radius under the axle and along it.
    #[test]
    fn the_wheels_are_measured_from_the_model() {
        let mut tyres = vec![];
        let mut rims = vec![];
        for (lo, hi) in rig().tyre {
            tyres.extend([lo, hi, Vec3::new(lo.x, 0.6, hi.z)]);
            let mid = (lo + hi) * 0.5;
            rims.extend([Vec3::new(mid.x, 0.23, mid.z), Vec3::new(mid.x, 0.92, mid.z)]);
        }
        let r = Rig::of(&tyres, &rims).expect("four wheels");
        for k in 0..4 {
            assert!((r.axle[k] - rig().axle[k]).length() < 0.01, "{k}: {} {}", r.axle[k], rig().axle[k]);
        }
        assert!((r.radius - 0.575).abs() < 1e-3 && (r.rolling - 0.645).abs() < 1e-3, "{} {}", r.radius, r.rolling);
        // (a model with a quarter empty has no rig)
        assert!(Rig::of(&tyres[..9], &rims).is_none());
        // (a vertex of the disc behind the front left rim, 0.01 m inside the tyre's inner face, is that wheel's; the body's isn't)
        assert_eq!(r.wheel_of(Vec3::new(-1.16, 0.6, -2.1)), Some(0));
        assert_eq!(r.wheel_of(Vec3::new(-0.87, 1.0, -2.1)), None);
    }

    /// Left alone on flat ground it stands at its model's height (its springs' rest length is chosen so) and rests.
    #[test]
    fn it_stands_at_its_model_height() {
        let mut k = car(Mat4::IDENTITY);
        run(&mut k, 3.0, Controls { driver: true, ..default() }, &flat(), |_, _, _| {});
        let at = k.place().translation;
        assert!(at.y.abs() < 0.01 && at.x.abs() < 0.01 && at.z.abs() < 0.01, "{at}");
        assert!(k.asleep);
        for w in &k.wheels {
            assert!((w.extension - BUMP).abs() < 0.01, "{}", w.extension);
        }
    }

    /// The straight line: full throttle takes it to about the top speed in about 4 s and holds it there.
    #[test]
    fn it_reaches_its_top_speed_and_holds_it() {
        let mut k = car(Mat4::IDENTITY);
        let mut speeds = vec![];
        run(&mut k, 10.0, gas(1.0), &flat(), |t, _, v| speeds.push((t, v)));
        let at = |s: f32| speeds.iter().find(|x| x.0 >= s - 1e-3).unwrap().1;
        assert!(at(4.0) > 14.0 && at(4.0) < TOP_SPEED, "{}", at(4.0));
        assert!((at(10.0) - TOP_SPEED).abs() < 0.05, "{}", at(10.0));
        // (straight: it went along -z)
        assert!(k.place().translation.x.abs() < 0.05, "{}", k.place().translation);
    }

    /// Let go at the top speed it rolls to a stop in about 6 s and 45 m (`COAST`); braked, in about 2 s and 15 m (`BRAKE`);
    /// stopped and let go, the brakes hold it.
    #[test]
    fn it_rolls_to_a_stop_and_brakes_within_its_distance() {
        for (c, distance, seconds) in [(Controls { driver: true, ..default() }, 45.0, 6.0), (Controls { brake: 1.0, driver: true, ..default() }, 15.0, 2.0)] {
            let mut k = car(Mat4::IDENTITY);
            run(&mut k, 10.0, gas(1.0), &flat(), |_, _, _| {});
            let (from, start) = (k.place().translation, k.speed());
            // (frame by frame until it has stopped: the brake held past a stop reverses)
            let (dt, mut t) = (1.0 / 15.0, 0.0);
            while k.speed() > 0.05 && t < 10.0 {
                k.advance(dt, c, &flat());
                t += dt;
            }
            let d = k.place().translation.distance(from);
            assert!((d - distance).abs() < distance * 0.1, "from {start:.2} m/s: {d:.2} m in {t:.2} s");
            assert!((t - seconds).abs() < seconds * 0.15, "from {start:.2} m/s: {d:.2} m in {t:.2} s");
            let rest = k.place().translation;
            run(&mut k, 2.0, Controls { driver: true, ..default() }, &flat(), |_, _, _| {});
            assert!(k.place().translation.distance(rest) < 0.01, "{rest} -> {}", k.place().translation);
            assert!(k.asleep);
        }
    }

    /// The circle: full lock at a low speed runs the origin round a circle `TURN_CIRCLE` across.
    #[test]
    fn full_lock_turns_the_chosen_circle() {
        let mut k = car(Mat4::IDENTITY);
        let mut track = vec![];
        run(&mut k, 30.0, Controls { throttle: 0.15, steer: 1.0, driver: true, ..default() }, &flat(), |t, at, _| if t > 10.0 { track.push(at) });
        let (lo, hi) = bounds(track.iter().copied()).unwrap();
        let across = ((hi.x - lo.x) + (hi.z - lo.z)) * 0.5;
        assert!((across - TURN_CIRCLE).abs() < 0.5, "{across:.2} m ({lo} .. {hi}) at {:.2} m/s", k.speed());
        // (to the right: the stick's +x turns it clockwise seen from above, toward +x from its -z front)
        assert!(hi.x > 4.0, "{lo} .. {hi}");
    }

    /// The brake held at a stop reverses it to its top speed back.
    #[test]
    fn the_brake_at_a_stop_reverses() {
        let mut k = car(Mat4::IDENTITY);
        run(&mut k, 6.0, Controls { brake: 1.0, driver: true, ..default() }, &flat(), |_, _, _| {});
        assert!((k.speed() + REVERSE_SPEED).abs() < 0.1, "{}", k.speed());
        assert!(k.place().translation.z > 10.0, "{}", k.place().translation);
    }

    /// Left on a 20 degree slope with nobody driving, the handbrake holds it, and it rests.
    #[test]
    fn it_holds_on_a_slope() {
        let tilt = Quat::from_rotation_x(20f32.to_radians());
        let mut k = car(Mat4::from_rotation_translation(tilt, Vec3::ZERO));
        let slope = plane(20.0);
        run(&mut k, 2.0, Controls::default(), &slope, |_, _, _| {});
        let settled = k.place().translation;
        run(&mut k, 5.0, Controls::default(), &slope, |_, _, _| {});
        assert!(k.place().translation.distance(settled) < 0.02, "{settled} -> {}", k.place().translation);
        assert!(k.asleep);
    }

    /// Driven at a wall it stops at it: the body's box never goes more than a few centimetres into it.
    #[test]
    fn it_stops_at_a_wall() {
        let mut faces = flat();
        // (a wall across the way at z -30, facing +z, 4 m high)
        let (a, b, c, d) = (Vec3::new(-50.0, 0.0, -30.0), Vec3::new(50.0, 0.0, -30.0), Vec3::new(50.0, 4.0, -30.0), Vec3::new(-50.0, 4.0, -30.0));
        faces.extend([face(a, b, c), face(a, c, d)]);
        let mut k = car(Mat4::IDENTITY);
        let mut deepest = f32::MAX;
        run(&mut k, 12.0, gas(1.0), &faces, |_, at, _| deepest = deepest.min(at.z - 2.88));
        assert!(deepest > -30.0 - 0.1, "{deepest}");
        assert!(k.speed().abs() < 0.5, "{}", k.speed());
    }

    /// It climbs a 25 degree slope from flat ground.
    #[test]
    fn it_climbs_a_slope() {
        let mut k = car(Mat4::IDENTITY);
        run(&mut k, 12.0, gas(1.0), &ramp(25.0, -10.0), |_, _, _| {});
        let at = k.place().translation;
        assert!(at.y > 10.0, "{at}");
    }

    /// Ackermann's wheels: the inner turns more, both square to the one centre; full lock is what puts the origin on the circle.
    #[test]
    fn the_steering_geometry() {
        let lock = full_lock(-2.145, 2.005, 12.0);
        // (the centre is on the rear axle's line, so far across that the origin is 6 m from it)
        let across = 4.15 / lock.tan();
        assert!(((across * across + 2.005 * 2.005).sqrt() - 6.0).abs() < 1e-3);
        let (inner, outer) = (wheel_steer(lock, -1.45, 4.15), wheel_steer(lock, 1.465, 4.15));
        assert!(inner > lock && outer < lock && outer > 0.0, "{inner} {lock} {outer}");
        assert!(((4.15 / inner.tan()) - (across - 1.45)).abs() < 1e-3);
        assert_eq!(wheel_steer(0.0, 1.0, 4.0), 0.0);
        // (to the right, the mirror)
        assert!((wheel_steer(-lock, 1.465, 4.15) + inner_of(lock)).abs() < 0.02);
        fn inner_of(lock: f32) -> f32 {
            wheel_steer(lock, -1.465, 4.15)
        }
    }

    /// The pedals: the brake brakes going forward and reverses at a stop; the throttle brakes going backward; nothing held
    /// coasts, and holds under `HOLD_SPEED`; no driver, the handbrake.
    #[test]
    fn the_pedals() {
        let c = |t: f32, b: f32| Controls { throttle: t, brake: b, driver: true, ..default() };
        assert!(matches!(pedal(c(0.0, 1.0), 10.0), Pedal::Brake(f) if (f - BRAKE * MASS).abs() < 1.0));
        assert!(matches!(pedal(c(0.0, 1.0), 0.0), Pedal::Drive(f) if f < 0.0));
        assert!(matches!(pedal(c(1.0, 0.0), -3.0), Pedal::Brake(_)));
        assert!(matches!(pedal(c(1.0, 0.0), 0.0), Pedal::Drive(f) if (f - LAUNCH * MASS).abs() < 1.0));
        assert_eq!(pedal(c(0.0, 0.0), 0.1), Pedal::Hold);
        assert_eq!(pedal(c(0.0, 0.0), 5.0), Pedal::Brake(COAST * MASS));
        assert_eq!(pedal(Controls::default(), 10.0), Pedal::Hold);
        // (half throttle: half the pull, toward half the top speed, and the engine's brake past it)
        assert!(matches!(pedal(c(0.5, 0.0), 0.0), Pedal::Drive(f) if (f - 0.5 * LAUNCH * MASS).abs() < 1.0));
        assert!(matches!(pedal(c(0.5, 0.0), 10.0), Pedal::Brake(_)));
    }

    /// The hook: entries split by `;`, each three numbers, the last begun holding; one that doesn't read is skipped.
    #[test]
    fn the_drive_hook_reads() {
        let e = parse_drive("1,1,0; 5,-1,0.5;x;6,2,-3");
        assert_eq!(e, vec![(1.0, 1.0, 0.0), (5.0, -1.0, 0.5), (6.0, 1.0, -1.0)]);
        assert_eq!(drive_hook(&e, 0.5), (0.0, 0.0));
        assert_eq!(drive_hook(&e, 1.0), (1.0, 0.0));
        assert_eq!(drive_hook(&e, 5.5), (-1.0, 0.5));
        assert_eq!(drive_hook(&e, 60.0), (1.0, -1.0));
        assert!(parse_drive("").is_empty());
    }

    /// The balls cover the box's surface, at most `POINT_SPACING` apart, each inside it by its radius.
    #[test]
    fn the_body_balls_cover_its_box() {
        let (lo, hi) = (Vec3::new(-1.72, 0.45, -2.88), Vec3::new(1.73, 2.27, 2.97));
        let p = surface_points(lo, hi, POINT_RADIUS, POINT_SPACING);
        assert!(p.iter().all(|p| p.cmpge(lo + Vec3::splat(POINT_RADIUS - 1e-4)).all() && p.cmple(hi - Vec3::splat(POINT_RADIUS - 1e-4)).all()));
        // (the corners are among them)
        assert!(p.iter().any(|q| q.distance(lo + Vec3::splat(POINT_RADIUS)) < 1e-4));
        assert!(p.iter().any(|q| q.distance(hi - Vec3::splat(POINT_RADIUS)) < 1e-4));
        assert!(p.len() > 150 && p.len() < 300, "{}", p.len());
    }
}
