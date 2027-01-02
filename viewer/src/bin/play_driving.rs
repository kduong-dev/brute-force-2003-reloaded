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
//!    out over the last `TAPER`), the brake stops (`BRAKE`, and what cancels the slope's pull, so it stops the hummer on any
//!    slope its tyres hold) and, at a stop, reverses to `REVERSE_SPEED`; Space on the keyboard (#826, the product owner's) brakes alone:
//!    the same stop at `BRAKE` either way the hummer rolls, held at a stop, never a reverse, and over the pedals (`Controls::stop`);
//!    let go, the hummer rolls to a stop (`COAST`) and the brakes hold it under `HOLD_SPEED`; past the pedal's speed down a slope the engine brakes the slope's pull away
//!    (`governor`); with nobody driving the handbrake holds it.
//!  - **The steering** (`full_lock`, `wheel_steer`): the front wheels turn at `STEER_RATE` to the stick's share of full lock,
//!    which gives `TURN_CIRCLE` at a low speed (the two by Ackermann's geometry, so neither scrubs), less as the speed grows
//!    (`lock_share`).
//!  - **The body's contacts** (`Car::find_contacts`): balls of `POINT_RADIUS` at most `POINT_SPACING` apart over the
//!    surface of the hull's box from `BODY_FLOOR` up, against the same faces (the blockers too, as a character meets them,
//!    and never the hummer's own collision, `Arena::faces_near_except`). Crates and barrels are static objects in the game
//!    (type 2, as the hummer): it stops at them as at a wall, unless it is fast enough to break them first (a breakable
//!    object it is about to run into is hit before this frame's move, play_vehicle_impacts.rs, #557). A ball found in a
//!    face is pushed out of it at `PUSH_SPEED` at most, so no overlap launches the hummer.
//!  - **Cargo** (`Car::board`): what stands inside its hull at its first drive (a barrel or fuel cans in the bed, on sdm_m03
//!    and mp8) is left out of its contacts and carried, moved with it where it stood in it: the level's objects alone (what
//!    the map editor put down there is left out of its contacts and left where it is).
//!  - **Rest** (`Car::settle`): with nothing asked of it and still for `SLEEP_TIME`, the hummer sleeps and isn't stepped:
//!    no creep, no jitter. A push of a control wakes it.
//!  - **Moved by another** (`drive`): a hummer that the map editor or a hook has moved since it last moved itself is taken
//!    up from there, still; one under the world's floor (the game's -500 m, `OUT_OF_WORLD`, where the editor's deletion
//!    sinks it too) is driven no more. Its speed is held to what its contacts hold (`MAX_SPEED`), so a fall stays bounded.
//!  - **In a liquid** (#650, #1003, play_vehicle_liquid.rs): a hummer wades through water, the liquid's drag slowing it (`Driving::wade`) as deep
//!    as it is in, less up a slope (`Car::climb`), its engine against it, and what the drag takes of a run-up it has back as pull over a steep
//!    crest (`Car::catch_up`, #1021). One with the liquid over the top of its hull, or a hub in lava, has
//!    **flooded**: it has stalled for good. The driver's controls reach it through `vehicle_liquid::engine`, which gives a flooded one none (it
//!    coasts and the brakes hold it, as with nothing pushed), and the liquid drags it to a stop.
//!  - **Righted** (#635, play_vehicle_righting.rs): an overturned hummer at rest is set back on its wheels when the player at its wheel asks
//!    (Y): over `vehicle_righting::FLIP_TIME` it is turned by that module's `Flip`, not by its physics (`Car::right`, `Car::advance`: no
//!    speed, no contacts, nothing it meets is hurt), and let go just over the ground under its four wheels, where its physics takes it again.
//!    Its wheels' ground is looked for from a wheel's radius over the ground it lay on (a wall's top beside it is not ground) and its body
//!    has to have room where it lands (`room`: moved across the ground for it, or refused where there is none); one destroyed on the way
//!    turns on to where it lands before its wreck's body takes over (`drive`), and who it lands on is set down beyond it. A hummer never
//!    driven is made drivable for it first (`first_drive`). **Reloaded's own**, as the rest.
//!  - **Destroyed** (#807, play_vehicle_wreck.rs): its car goes on as its wreck's body (`Car::wreck`, made so by `drive` in the frame of the
//!    death): no wheels, its balls over its wreck's shape (`wreck_shape`: the hull's box from the wreck's floor to its roof, and its doors'
//!    fins, which hang out past the hull's sides), sliding at `WRECK_FRICTION`, its landings' bounces gone over until they agree
//!    (`Car::wreck_velocities`). It keeps its speed and spin, takes the blast's kick (`Driving::kick`, `Car::blast`: a push up under a
//!    point of its floor's rim) and is stepped, hitting what it runs into by nobody (play_vehicle_impacts.rs), until it rests and the
//!    wreck's module lets go of it (`Driving::let_go`) and puts the wreck's static collision in where it lies. **Reloaded's own**: the game
//!    destroys no hummer.
//!
//! The arena (`Arena::movable`, `Arena::move_object`) and the model's root (play_moving.rs `move_placed`) follow it each
//! frame; the drawn wheels (`pose_wheels`) are the model's tyre, rim and inner disc geosets cut into four at the first
//! drive (`Rig::wheel_of`), each on a node of its own that the suspension raises, the steering turns and the roll spins;
//! the axle geoset's four halves (`Rig::half_axle_of`) pivot on the middle line as their wheels rise and fall.
//! Nothing happens to a hummer until it is first driven: it is made movable and its wheels cut then, so a map that is only
//! looked at, or a ride that is only got in and out of, is as it was (#554's checks).
//!
//! Its systems run in the ride's schedule (`VehicleUpdate`, play_vehicles.rs) between the take-over and the view: no
//! other schedule's order moves (`BF_SCHEDULE_DUMP`, docs/testtools/captures.md).
//!
//! **What it gives the sound** (#639, play_vehicle_sound.rs): each frame's strongest impact of the body and of the tyres
//! (`Knock`: how fast it closed on the ground or wall, where, which world material), and how hard the tyres worked their
//! grip (`Squeal`), found in the substeps where the speeds are (`Car::substep`, `Car::tyres`) and taken by `Driving::hear`.
//! It makes no sound itself.
//!
//! Test hooks: BF_TEST_DRIVE=<s>,<throttle>,<steer>[;<s>,<throttle>,<steer>...] drives from those sim times on (the
//! throttle -1..1, below 0 the brake and, at a stop, reverse; the steer -1..1, right positive, as the stick); with it, the
//! pad (its left stick, its right and left triggers), W / S and A / D drive too. BF_VEHICLE_LOG=1 logs a hummer's first
//! drive (its layout and its cargo), a line a frame while it moves (where it is, its heading and speed, the pedals and each
//! wheel's contact and compression, the body's contacts, the slope's pull and the pedals' force) and its coming to rest, a
//! move by another, a fall out of the world.

use std::sync::Mutex;

use super::turret_gun::Pad;
use super::vehicles::{Hull, Vehicle, VehicleControl};
use super::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bf_viewer::arena::Face;
use bf_viewer::bf::level::Level;
use bf_viewer::level_scene::{LevelMaterial, LevelObject};

/// The material of the hummer's tyres, `fv_tire` (h_02c44494, by hashing; BF_PART_DUMP=f624d98a: one geoset of 544
/// vertices in four clusters of 136, one a tyre, x -1.73..1.76, y 0..1.21, z -2.79..2.65).
pub(super) const FV_TIRE: u32 = 0x02C4_4494;
/// The material of its rims, `fv_wheel` (h_084f67f9: 136 vertices in four clusters of 34, round about the axle: y
/// 0.23..0.92, centre 0.575).
pub(super) const FV_WHEEL: u32 = 0x084F_67F9;
/// The material of its axles, h_fb371286 (its name isn't known; BF_PART_DUMP=f624d98a: one geoset of 490 vertices, x
/// -1.17..1.17, y 0.24..0.94, z -2.49..2.35: across between each pair of wheels at their height, hubs and shafts, and 30
/// vertices of a shaft between the two pairs). Drawn with the wheels' rise and fall (`Rig::half_axle_of`).
pub(super) const FV_AXLE: u32 = 0xFB37_1286;
/// How far outside a tyre's box (m) a drawn part's vertex may lie and still be that wheel's (`Rig::wheel_of`), and outside
/// the axles' box still theirs: the inner disc behind each rim (h_1dc5f792, x 1.16..1.22) reaches 0.01 m inside the tyre's
/// inner face (1.17). **Invented.**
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
/// The top speed forward (m/s, 54 km/h): **invented**, the ticket's "about 15 m/s". The engine's sound follows it
/// (play_vehicle_sound.rs).
pub(super) const TOP_SPEED: f32 = 15.0;
/// The top speed in reverse (m/s): **invented**, the ticket's "5 m/s back". The engine's sound follows it too.
pub(super) const REVERSE_SPEED: f32 = 5.0;
/// The engine's pull at a start (m/s^2, a share of the mass): **invented**, enough to climb a 30 degree slope against the
/// game's 18 m/s^2 (18 sin 30 = 9).
const LAUNCH: f32 = 9.0;
/// The engine's power (W/kg): **invented**, so that 0 to the top speed takes about 4 s (the ticket's): the pull is the
/// lesser of `LAUNCH` and this over the speed.
const POWER: f32 = 32.0;
/// The engine's pull in reverse (m/s^2): **a guess**. The game's data has no engine, torque or gear value for the hummer
/// (the game drives nothing: vehicles-research/leads.md), so it is raised from the first build's 5 (16 degrees, which left
/// a hummer that ran down mp8's 16.3 degree ramp into the wall at its foot stuck there for good) to what climbs 28.2
/// degrees at a full press (18 sin 28.2 = 8.5): the ticket's "about 25" with a margin, so that a 25 degree ramp is climbed
/// at a usable pace (net 0.9 m/s^2 over the slope's 7.6; 7.8, which climbs 25.7 degrees, only crawled up it at 1 m/s in 6 s)
/// where forward's `LAUNCH` climbs 30. The `POWER` over the speed now caps the pull past 3.8 m/s (with the old 5,
/// 32 / 5 = 6.4 m/s was above `REVERSE_SPEED`: it never did).
const REVERSE_LAUNCH: f32 = 8.5;
/// Over how much speed under the pedal's top speed (m/s) the pull fades to nothing, so it reaches it and holds it:
/// **invented**. Past the pedal's speed the engine brakes, faded in over the same to `COAST` and the slope's pull
/// (`governor`), so a descent with the pedal held stays within this of the pedal's speed.
const TAPER: f32 = 1.0;
/// The brakes (m/s^2): **invented**, from the top speed to a stop in 2 s and 15 m on the flat (the ticket's "about 2 s").
/// On a slope the pedal adds what cancels the slope's pull the way the hummer moves (`pedal`), so a full press stops it
/// on any slope its tyres hold (their grip is the limit, `Car::tyres`: 45 degrees), steeper than any it climbs (30).
const BRAKE: f32 = 7.5;
/// The slowing with nothing pressed, rolling and the engine's drag (m/s^2): **invented**, from the top speed to a stop in
/// 6 s and 45 m on the flat. Down a slope steeper than 8 degrees (18 sin 8 = 2.5) it gathers speed, to the top speed,
/// where the governor holds it (`governor`).
const COAST: f32 = 2.5;
/// Under this speed (m/s) with nothing pressed the brakes hold the hummer (it doesn't creep or roll down a slope), and the
/// brake pedal reverses instead of braking: **invented**. The sound reads it too: below it the brake pedal is the engine's reverse pull.
pub(super) const HOLD_SPEED: f32 = 0.3;
/// How many times as hard a wading hummer's engine pulls while it goes over a crest with some of the run-up the water held
/// (`Car::catch_up`, #1021), within its tyres' grip: **Reloaded's own**. With 3 every one of the ticket's climbs gets out, and
/// with 1.5 not all; 2 and 1.7 get those out too, but free fewer of the physics test's random starts (570 and 518 of the ones a
/// dry hummer makes and a wading one didn't, against 641).
const CATCH_UP: f32 = 3.0;
/// The slope's pull against it (m/s^2: `Car::climb_toward`) under which the ground is the flat of a run-up rather than a bank
/// (#1021): **Reloaded's own**, 9.6 degrees, so that a bank's rounded foot is still the run-up's.
const CATCH_FROM: f32 = 3.0;
/// The steepest bank the pull is given on (m/s^2: 46 degrees under the hummer): **Reloaded's own**, a little over the ticket's
/// banks (12.7 at most). Without it a wading hummer got over a straight bank of 50 degrees, 2.4 m up, from 9 m before its foot,
/// where a dry one needs 23 (the physics test's steep banks).
const CATCH_TO: f32 = 13.0;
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
/// How deep behind a face's plane a ball's middle may be and still be pushed out of it (m): **invented**. With the ball's
/// radius in front, a window of 0.55 m that a ball crosses in one substep only past (`POINT_RADIUS` + this) / `MAX_STEP`
/// = 66 m/s (`MAX_SPEED`, the most the body is let go): the top speed, 15 m/s, is 0.13 m a substep, and a hummer going
/// down a slope or falling faster is still met.
const DEEP: f32 = 0.25;
/// How far off a face a ball's middle behind the face's plane may lie and still be over it (m): **invented**.
const EDGE_SLACK: f32 = 0.02;
/// The body's friction against the world (sliding along a wall): **invented**.
const BODY_FRICTION: f32 = 0.3;
/// How much of the speed it hits the world at the body keeps, back: **invented**.
const RESTITUTION: f32 = 0.1;
/// How many times a substep's body contacts are gone over: **invented**.
const ITERATIONS: usize = 2;
/// How many times a substep's tyre pushes are gone over (`Car::tyres`): **invented**.
const TYRE_ITERATIONS: usize = 4;
/// The longest substep (s): **invented**, 8 to a capture's frame, 2 to a 60 Hz one.
const MAX_STEP: f32 = 1.0 / 120.0;
/// The fastest the body is let move (m/s): what its contacts can hold, a ball's whole window crossed in one substep
/// ((`POINT_RADIUS` + `DEEP`) / `MAX_STEP` = 66 m/s). **Invented** (from the solver's window): only a long fall reaches it,
/// and it bounds how far round the hummer its faces are gathered (`Car::gather`).
const MAX_SPEED: f32 = (POINT_RADIUS + DEEP) / MAX_STEP;
/// How fast a wheel off the ground loses its spin (a share of it a second): **invented**.
const FREE_SPIN_DECAY: f32 = 2.0;
/// The steepest ground a wheel rolls on, as the normal's share of the hummer's up: the game's 65 degrees for a character
/// (cos 65, set up at 0x30c440; arena.rs `FLOOR_NORMAL`). A steeper face is a wall: the body meets it.
const WHEEL_FLOOR: f32 = 0.422_618_26;
/// The world's floor (m): a hummer whose origin is under it is driven no more. The game's: under -500 (0x3a5524) a game
/// object's update refuses it (FUN_00157c40 at 0x157c61, "out of the world"). The map editor's deletion sinks an object
/// 1000 m (play_editor_select.rs `PARK_DEPTH`), under it too. A ride in a hummer under it ends (play_vehicles.rs
/// `Vehicle::fallen`): the body stays where it was last put beside it.
pub(super) const OUT_OF_WORLD: f32 = -500.0;
/// Slower than this (m/s) and turning slower than `SLEEP_SPIN` for `SLEEP_TIME`, with nothing asked of it, the hummer
/// rests: **invented**.
const SLEEP_SPEED: f32 = 0.05;
/// The turning (rad/s) under which it may rest (`SLEEP_SPEED`): **invented**.
const SLEEP_SPIN: f32 = 0.05;
/// How long (s) it has to be still to rest (`SLEEP_SPEED`): **invented**.
const SLEEP_TIME: f32 = 0.5;
/// How far round the hummer's reach this frame (m) the faces are gathered: **invented**.
const FACE_MARGIN: f32 = 0.5;
/// The fastest (m/s) a body contact pushes the hummer out of an overlap it didn't drive into this substep (`find_contacts`):
/// **invented**, so no overlap, an object it was put into or one moved into it, can fling it (#555's check: a barrel in
/// sdm_m03's hummer's bed pushed it out at 13.6 m/s in a frame). What it drove into this substep is all pushed back. The
/// body leaves such an overlap at up to about twice this (`an_overlap_pushes_it_out_slowly`: 1.85 m/s), as the contacts'
/// velocities are taken away at the balls that pushed and the middle keeps some of each push.
const PUSH_SPEED: f32 = 1.0;
/// How far outside the hull's box (m) an object standing inside the hummer may reach and still be its cargo (`Car::board`):
/// **invented**, a little, so a barrel or a can in the bed is and a crate beside the hummer isn't. The ride's view leaves the same
/// objects out of its wall test (play_vehicle_camera.rs `own_objects`, #556).
pub(super) const CARGO_SLACK: f32 = 0.1;
/// How close two sim times have to be to be the same (a hook's time is met by the frame whose clock is within this):
/// play_turret_gun.rs `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;
/// The wheels' names for the log, in `Rig::axle`'s order.
pub(super) const WHEELS: [&str; 4] = ["FL", "FR", "RL", "RR"];
/// The slowest (m/s) a body ball or a tyre has to close on what it meets, along its normal, for the sound to be told of it
/// (`Knock`): **invented**, so a ball resting on a wall, or sliding along it with the solver's small pushes, isn't an impact (a
/// contact the previous substep held has the speed it left at, `RESTITUTION` of its closing speed or none: well under this).
/// The game's own threshold, 3 m/s of relative speed (0x16a7f0), is the sound's (play_vehicle_sound.rs `KNOCK_FROM`).
const IMPACT_MIN: f32 = 1.0;
/// How far under the ground it lay on each wheel of the righted hummer has its ground looked for (m, `Car::right`; from a wheel's radius
/// over it, play_vehicle_righting.rs `Flip::new`): **the demo's own**, the hummer's height (its hull's 2.26 m on sdm_e10), so a wheel over
/// a dip or a drop beside where it lay finds the ground there; the landing is on the highest wheel's ground, so one over a deeper drop hangs.
const RIGHT_REACH: f32 = 2.3;
/// How deep a face may reach into the box of the righted hummer's body where it lands and still leave it room (m, `room`): **the demo's
/// own**, a touch, which the body's balls push out of in a substep or two (`PUSH_SPEED`).
const ROOM_SLACK: f32 = 0.05;
/// How far round the righted hummer's box the faces its landing is tried against are gathered (m, `Car::right`): **the demo's own**, room
/// for play_vehicle_righting.rs `MAX_SHIFT` (1 m) and a wheel's look down (`RIGHT_REACH`) and up (its radius).
const RIGHT_GATHER: f32 = 4.0;
/// How hard a destroyed hummer's wreck slides against the world (#807, its body's friction in `Car::wreck_velocities` in place of
/// `BODY_FRICTION`): **Reloaded's own guess**, bare metal and rims on the ground, more than the driven body's scrape along a wall. Under
/// the game's gravity (18 m/s^2) a wreck sliding on its floor slows at 7.2 m/s^2: one thrown off at the top speed, 15 m/s, slides
/// 15.6 m (15^2 / (2 x 7.2); `a_wreck_slides_to_a_stop`), and it holds on a slope under 22 degrees (tan 22 = 0.4; the tests try 15,
/// held, and 30, slid).
/// Checked by looking (docs/play/vehicles.md, "The throw").
const WRECK_FRICTION: f32 = 0.4;
/// How far (m, the model's frame) a vertex of the wreck's collision has to reach out of its body's box to be given a ball of its own
/// (`wreck_shape`): **Reloaded's own**, a few centimetres, so only what hangs out past the hull's sides has balls: the two doors' fins
/// (sdm_e10's wreck: x -2.41 and 2.27 against the hull's -1.72 and 1.73; its floor and roof, 3 cm past the hull's, are the box's).
const FIN_FROM: f32 = 0.05;
/// How many times a substep's wreck's body's bounces are gone over (`Car::wreck_velocities`, #807): **Reloaded's own**, enough that a
/// flat landing on its roof stays down (`a_wreck_landing_on_its_roof_stays_on_it`; once over, it was thrown back up at its own speed).
const WRECK_PASSES: usize = 8;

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
    /// the box round the model's axle geoset (`FV_AXLE`) in the hummer's frame, if it has one: the drawn part that is cut
    /// into the four halves that follow the wheels (`half_axle_of`)
    pub axles: Option<(Vec3, Vec3)>,
}

impl Rig {
    /// The wheels from the model's tyre vertices (`tyres`, in the hummer's frame), its rims' (`rims`) and its axles'
    /// (`axles`): the tyres split in four about their box's middle, across and along. None unless each quarter has a tyre.
    pub fn of(tyres: &[Vec3], rims: &[Vec3], axles: &[Vec3]) -> Option<Rig> {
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
        Some(Rig { axle, tyre, radius, rolling, axles: bounds(axles.iter().copied()) })
    }

    /// The wheel whose tyre's box (`WHEEL_SLACK` wider) holds `p` (in the hummer's frame), if one does.
    pub fn wheel_of(&self, p: Vec3) -> Option<usize> {
        self.tyre.iter().position(|(lo, hi)| p.cmpge(*lo - Vec3::splat(WHEEL_SLACK)).all() && p.cmple(*hi + Vec3::splat(WHEEL_SLACK)).all())
    }

    /// Whether `p` (in the hummer's frame) is in the axles' box (`WHEEL_SLACK` wider): every vertex of a drawn part that
    /// is the axles' (no other part of the real model is: the chassis's lowest, h_f1101e8c, reaches 1.41 m up).
    pub fn in_axles(&self, p: Vec3) -> bool {
        self.axles.is_some_and(|(lo, hi)| p.cmpge(lo - Vec3::splat(WHEEL_SLACK)).all() && p.cmple(hi + Vec3::splat(WHEEL_SLACK)).all())
    }

    /// The wheel whose half of an axle `p` (in the hummer's frame) is on: the wheel on its side of its pair's middle whose
    /// tyre's length (`WHEEL_SLACK` longer) it is along; None between the two pairs (the shaft there stays with the body).
    pub fn half_axle_of(&self, p: Vec3) -> Option<usize> {
        (0..4).find(|&i| {
            let (lo, hi) = self.tyre[i];
            let along = p.z >= lo.z - WHEEL_SLACK && p.z <= hi.z + WHEEL_SLACK;
            along && (p.x >= self.middle(i)) == (self.axle[i].x >= self.middle(i))
        })
    }

    /// Wheel `i`'s pair's middle across (m, in the hummer's frame): halfway between its axle and the other's on its end.
    fn middle(&self, i: usize) -> f32 {
        (self.axle[i & !1].x + self.axle[i | 1].x) * 0.5
    }
}

/// The box round `points`; None for none.
fn bounds(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.fold(None, |b: Option<(Vec3, Vec3)>, p| Some(b.map_or((p, p), |(l, h)| (l.min(p), h.max(p)))))
}

/// What the driver asks this frame: the throttle and the brake (0..1; at a stop the brake reverses), the steering (-1..1,
/// right positive as the stick's x), whether anyone drives (nobody: the handbrake holds it, the wheels go straight), and the
/// keyboard's Space brake (`stop`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Controls {
    pub throttle: f32,
    pub brake: f32,
    pub steer: f32,
    pub driver: bool,
    /// Space held (#826, the product owner's: Reloaded's own, the game has no keyboard): a brake alone, over the pedals (`controls`
    /// takes the throttle and the brake off while it is held, the pad's triggers and the hook's too): it slows the hummer at `BRAKE`
    /// either way it rolls and holds it at a stop, never reversing (`pedal`). Nothing on the pad
    pub stop: bool,
}

impl Controls {
    /// Whether the driver pushes anything: what wakes a resting hummer (and makes a hummer drivable at all, the first time). Space's
    /// brake (`stop`) is no push: it wakes nothing, as a hummer at rest is held already.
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

/// The pedals at `speed` (m/s along the hummer's front, backward negative) on ground whose slope pulls the hummer along
/// its front at `slope` (m/s^2, its front downhill positive: `Car::slope`), the demo's own logic:
///  - no driver, the handbrake;
///  - the brake while going forward, or the throttle while going backward, brakes: `BRAKE` x the pedal, and the pedal's
///    share of what cancels the slope's pull the way it moves, so a full press slows it at `BRAKE` on any slope (within
///    the tyres' grip, `Car::tyres`) and stops it on any it can climb;
///  - the throttle pulls forward (`engine`), the brake at a stop or going backward pulls backward. A throttle whose pull
///    at a start is less than the slope's against it (`start_pull`: past 30 degrees at a full press) pulls, and doesn't
///    brake, as the hummer rolls back: it slides back down the slope it can't climb, its pull against it. The brake pedal
///    at a stop facing down a slope too steep for reverse to climb (28.2 degrees at a full press) holds the hummer instead
///    of reversing (it would only roll on, and the brakes and the pull would take turns at the stop);
///  - nothing pressed, the hummer rolls to a stop (`COAST`; past the top speed either way the governor, `governor`) and
///    the brakes hold it under `HOLD_SPEED`;
///  - Space (`Controls::stop`, #826) before any pedal: the brake against the way it rolls, a full press's (`BRAKE` and what
///    cancels the slope's pull that way, as the brake pedal going forward and the throttle going backward brake), and the
///    hold under `HOLD_SPEED`: never a pull, so it never reverses, nor drives on with the throttle held.
fn pedal(c: Controls, speed: f32, slope: f32) -> Pedal {
    if !c.driver {
        return Pedal::Hold;
    }
    if c.stop {
        return if speed > HOLD_SPEED {
            Pedal::Brake(MASS * (BRAKE + slope.max(0.0)))
        } else if speed < -HOLD_SPEED {
            Pedal::Brake(MASS * (BRAKE + (-slope).max(0.0)))
        } else {
            Pedal::Hold
        };
    }
    let (throttle, brake) = (c.throttle.clamp(0.0, 1.0), c.brake.clamp(0.0, 1.0));
    let stalled = start_pull(throttle, TOP_SPEED, LAUNCH) < -slope;
    if brake > 0.0 && speed > HOLD_SPEED {
        Pedal::Brake(brake * MASS * (BRAKE + slope.max(0.0)))
    } else if throttle > 0.0 && speed < -HOLD_SPEED && !stalled {
        Pedal::Brake(throttle * MASS * (BRAKE + (-slope).max(0.0)))
    } else if throttle > 0.0 {
        engine(throttle, speed, TOP_SPEED, LAUNCH, 1.0, slope)
    } else if brake > 0.0 {
        if speed.abs() <= HOLD_SPEED && start_pull(brake, REVERSE_SPEED, REVERSE_LAUNCH) < slope {
            Pedal::Hold
        } else {
            engine(brake, -speed, REVERSE_SPEED, REVERSE_LAUNCH, -1.0, -slope)
        }
    } else if speed.abs() < HOLD_SPEED {
        Pedal::Hold
    } else {
        Pedal::Brake(MASS * (COAST + governor(speed.abs() - TOP_SPEED, slope * speed.signum())))
    }
}

/// The engine with a pedal of `share` (0..1) at `speed` (m/s, the way it pulls positive), pulling `way` (+1 forward, -1
/// back) on ground whose slope pulls the hummer `downhill` m/s^2 that way: toward the pedal's share of `top`, at `launch`
/// from a start and `POWER` over the speed beyond, both x the pedal and faded out over the last `TAPER`; past the pedal's
/// speed it brakes, faded in over `TAPER` to `COAST`, with the governor (`governor`) on a descent.
fn engine(share: f32, speed: f32, top: f32, launch: f32, way: f32, downhill: f32) -> Pedal {
    let aim = share * top;
    if speed > aim {
        return Pedal::Brake(MASS * (COAST * ((speed - aim) / TAPER).min(1.0) + governor(speed - aim, downhill)));
    }
    let pull = launch.min(POWER / speed.max(1e-3)) * ((aim - speed) / TAPER).min(1.0);
    Pedal::Drive(way * share * pull * MASS)
}

/// The engine's pull at a standstill (m/s^2) with a pedal of `share` toward `top` from `launch` (`engine` at speed 0).
fn start_pull(share: f32, top: f32, launch: f32) -> f32 {
    share * launch * (share * top / TAPER).min(1.0)
}

/// The governor (m/s^2 of braking): `over` m/s past the speed it holds, going down a slope that pulls the hummer on at
/// `downhill` m/s^2, as much of that pull as `over` is of `TAPER` (all of it from `TAPER` past). **The demo's own** (so a
/// descent with the throttle held, or let go, stays within `TAPER` of its speed instead of gathering speed without end):
/// within the tyres' grip it holds a 20 degree descent 0.7 m/s past the pedal's speed.
fn governor(over: f32, downhill: f32) -> f32 {
    downhill.max(0.0) * (over / TAPER).clamp(0.0, 1.0)
}

/// How much of full lock the stick gets at `speed` (m/s): all of it up to `STEER_FULL`, then 1 / (1 + the speed over it /
/// `STEER_FADE`). **Invented**, so a turn at speed stays within the tyres' grip.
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
    /// where the ball meets the face (the world) and the face's world-material id (`Face::material`): what the sound is told
    at: Vec3,
    material: u8,
}

/// An impact the hummer made, for the sound (#639; the demo's own record, `Car::substep`): the body's ball or a wheel closing on
/// what it met, faster than `IMPACT_MIN`. Each frame keeps the strongest of the body's and of the tyres' (`Car::note`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Knock {
    /// where it struck (the world): the ball's side toward the face, or the ground under the tyre
    pub at: Vec3,
    /// how fast it closed on the surface along its normal (m/s): the `v` of the game's rule (0x16a7f0), which takes the whole
    /// relative speed's length; the demo takes the part along the normal, so a scrape isn't a knock
    pub speed: f32,
    /// what it struck: the world-material id of the face (`Face::material`)
    pub material: u8,
    /// whether a tyre came down (the ground) and not the body
    pub tyre: bool,
}

/// How hard the tyres worked their grip in a frame, for the sound (#639; the demo's own measures, `Car::tyres`). The tyres here hold
/// a hard turn and a hard stop inside their grip (nothing slides but a handbrake at speed), so it is these shares of it and not a
/// slide's speed that tell a tyre is working hard.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Squeal {
    /// the turn's: how much of `GRIP` x gravity the hummer's centripetal acceleration (its speed along its front x its turn about
    /// its up) is, while a wheel is on the ground. Not the tyres' sideways push: that is also what holds the hummer on a side slope
    /// or over a bump, where nothing squeals.
    pub side: f32,
    /// where the turn's measure was greatest (the world): the ground under the wheel on the outside of the turn, the front one first
    pub side_at: Vec3,
    /// the brakes': the largest share of its grip (`GRIP` x its load) a wheel used along its heading while the brake pedal or the
    /// handbrake held it (0..1: 1 is a tyre at its limit)
    pub brake: f32,
    /// where the brakes' measure was greatest (the world): the ground under the wheel that used the most of its grip. The sound
    /// says which of the two places is the louder (`vehicle_sound::squeal_place`), as the two measures have thresholds of their own
    pub brake_at: Vec3,
}

/// What the sound takes from a hummer each frame (`Driving::hear`).
#[derive(Clone, Debug)]
pub(super) struct Heard {
    /// its level object (`Vehicle::object`) and its placement's name (`name_of`, the logs')
    pub object: u32,
    pub name: u32,
    /// its origin (the model's, on the ground between the wheels) and its whole speed (m/s) and speed along its front (backward
    /// negative)
    pub origin: Vec3,
    pub speed: f32,
    pub forward: f32,
    /// what the driver pushed the last time it was stepped
    pub controls: Controls,
    /// the impacts since the last call: the strongest of the body's and of the tyres' in each frame stepped
    pub knocks: Vec<Knock>,
    /// the tyres' work in the last frame stepped
    pub squeal: Squeal,
}

/// A wading hummer's run-up (#1021, `Car::catch_up`): what a dry one would have of it, and what the water holds of that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct RunUp {
    /// the way the engine pushes it: 1 forward, -1 back, 0 nothing pushed (no run-up)
    way: f32,
    /// the speed a dry hummer would have here (m/s)
    dry: f32,
    /// what the water holds this one short of it ((m/s)^2: `dry` squared less its own speed squared)
    held: f32,
    /// how far it has run on the flat since the run-up began (m)
    ran: f32,
    /// where its middle was at the last step
    at: Vec3,
    /// a liquid has dragged it as a wading hummer since it was last stepped (`Car::wade`)
    waded: bool,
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
    /// a wading hummer's run-up, which a crest gets back as pull (`catch_up`, #1021)
    run_up: RunUp,
    /// how many times as hard its engine may pull this frame to give that back (1: as ever)
    pull: f32,
    wheels: [Wheel; 4],
    /// how long it has been still with nothing asked of it (s), and whether it rests (`settle`)
    still: f32,
    pub asleep: bool,
    /// the body's contacts in the last substep (the log)
    touching: usize,
    /// the place it last put its collision at (`Arena::move_object` through `move_placed`; at first where it stood): the
    /// arena's place for it differs from this only when someone else has moved it since (`drive`)
    written: Mat4,
    /// the placed objects its body and wheels don't meet (`Arena::faces_near_except`): its own, and what stood inside it at
    /// its first drive (`board`)
    skip: Vec<u32>,
    /// what it carries (`board`, `Cargo`)
    cargo: Vec<Cargo>,
    /// what the sound is to be told (#639): the impacts since the last `Driving::hear`, the tyres' work in the last frame stepped
    /// and what was pushed then
    knocks: Vec<Knock>,
    squeal: Squeal,
    last: Controls,
    /// the strongest impact its body made in the last frame stepped (`Car::note`), for what a wall costs it (#557,
    /// play_vehicle_impacts.rs): its own record, where `knocks` is the sound's, taken by `Driving::hear`. Cleared when the car is
    /// stepped again (`advance`) or taken (`Driving::bumps`).
    bump: Option<Knock>,
    /// its righting while one runs (#635, `Car::right`): it is turned by that, not by its physics (`advance`)
    flip: Option<super::vehicle_righting::Flip>,
    /// it was destroyed while it was being righted and turns on to where it lands before it is let go (#635, `drive`): for the log's one line
    dying: bool,
    /// the box round its collision in its model's frame (unscaled, `Vehicle::hull`): what its wreck's body is measured from (`Car::wreck`)
    hull: Hull,
    /// its wreck's body, once it is destroyed (#807, `Car::wreck`): no wheels, its wreck's shape
    wreck: Option<WreckBody>,
}

/// What a destroyed hummer's car is as its wreck's body (#807, `Car::wreck`), beyond its balls (`Car::points`) and its body's box
/// (`Car::lo`..`hi`, its wreck's: what the impacts take for its hull): the box round all its balls, its doors' fins' with the rest (scaled:
/// what `find_contacts` tests a face against first), how many of the balls are the fins', and the character its destruction put out
/// (the driver, whom its blast spares, #649), whom its hull pushes aside and doesn't hurt (play_vehicle_impacts.rs `run_over`): named
/// by `drive` as it makes the car the wreck's body in the frame of the death (`become_wreck`, before `run_over` runs), and again by
/// play_vehicle_wreck.rs `wreck` with the kick (`Driving::kick`), which matters only for a car `drive` didn't make so (one never
/// driven, at rest in a frame with nothing else moving, or destroyed while it was being righted and made so where it lands:
/// `Driving::make_wreck`, after `run_over`, which passes over such a car in that frame: it has none yet, it is asleep, or it hits
/// nobody, dead and not yet its wreck's body, `Car::hits`).
#[derive(Clone, Copy, Debug)]
struct WreckBody {
    lo: Vec3,
    hi: Vec3,
    fins: usize,
    spares: Option<Who>,
}

/// A wreck's shape to the world (#807, `wreck_shape`), in its model's frame (unscaled): the box its body's balls cover and the middles of
/// the balls of what reaches out of that box.
#[derive(Clone, Debug, Default, PartialEq)]
struct WreckShape {
    lo: Vec3,
    hi: Vec3,
    fins: Vec<Vec3>,
}

/// The shape a hummer's wreck has to the world while it slides and rolls (#807, `Car::wreck`), from the box round the hummer's
/// collision `hull` and the vertices of the wreck's collision `model` (both in the model's frame, which the wreck shares with the hummer:
/// play_vehicle_wreck.rs puts its model where the hummer was): a box the hull's across and along and as low and as high as either reaches
/// (the wreck has no tyres: it stands on its own floor), and a ball (`POINT_RADIUS`) for what reaches out of that box by more than
/// `FIN_FROM` (its doors, hanging open past the hull's sides), its middle a radius back toward the box from the vertex that reaches out
/// farthest in each cube of `POINT_SPACING`, in the cubes' order. With no `model`, the hull's box and no balls of its own. **Reloaded's own**:
/// the game destroys no hummer.
fn wreck_shape(hull: Hull, model: &[Vec3]) -> WreckShape {
    let (floor, roof) = model.iter().fold((hull.lo.y, hull.hi.y), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
    let (lo, hi) = (Vec3::new(hull.lo.x, floor, hull.lo.z), Vec3::new(hull.hi.x, roof, hull.hi.z));
    // (the cube's farthest vertex out: how far out, the ball's middle)
    let mut cells: std::collections::BTreeMap<(i32, i32, i32), (f32, Vec3)> = std::collections::BTreeMap::new();
    for &p in model {
        let off = p - p.clamp(lo, hi);
        let out = off.length();
        if out <= FIN_FROM {
            continue;
        }
        let key = ((p.x / POINT_SPACING).floor() as i32, (p.y / POINT_SPACING).floor() as i32, (p.z / POINT_SPACING).floor() as i32);
        if cells.get(&key).is_none_or(|(far, _)| out > *far) {
            cells.insert(key, (out, p - off / out * POINT_RADIUS));
        }
    }
    WreckShape { lo, hi, fins: cells.into_values().map(|(_, c)| c).collect() }
}

/// A placed object a hummer carries (`Car::board`): its level object, its placement in the hummer's frame (the hummer's
/// placement's inverse x its own) and the placement it was last put at (the arena's place for it, `Arena::moving_place`,
/// differs from this only when someone else has moved it since: the map editor's move or deletion).
#[derive(Clone, Copy, Debug)]
struct Cargo {
    object: u32,
    rel: Mat4,
    written: Mat4,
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
              v: Vec3::ZERO, w: Vec3::ZERO, steer: 0.0, run_up: RunUp::default(), pull: 1.0, wheels, still: 0.0, asleep: false, touching: 0, written: place, skip: vec![v.object as u32],
              cargo: vec![], knocks: vec![], squeal: Squeal::default(), last: Controls::default(), bump: None, flip: None, dying: false, hull: v.hull,
              wreck: None }
    }

    /// Makes it its wreck's body (#807: a destroyed hummer is thrown by its blast, keeps its speed, slides and rolls, then rests as the
    /// wreck; play_vehicle_wreck.rs): no wheels from now on (none on the ground, none steered or spun: `substep` steps its body alone, and
    /// its drawn wheels, where the hummer's model is still drawn, stay as they were), its balls over its wreck's shape (`wreck_shape`, from
    /// its hull and the vertices of the wreck's collision `model`, scaled by its placement: its box's surface, `surface_points`, and its
    /// doors' fins), its friction `WRECK_FRICTION`; its speed and spin kept, its mass, centre of mass and inertia the hummer's; awake.
    fn wreck(&mut self, model: Option<&[Vec3]>) {
        let shape = wreck_shape(self.hull, model.unwrap_or(&[]));
        let (lo, hi) = (shape.lo * self.scale, shape.hi * self.scale);
        let fins: Vec<Vec3> = shape.fins.iter().map(|f| *f * self.scale).collect();
        let r = Vec3::splat(POINT_RADIUS);
        let (all_lo, all_hi) = fins.iter().fold((lo, hi), |(a, b), f| (a.min(*f - r), b.max(*f + r)));
        self.points = surface_points(lo, hi, POINT_RADIUS, POINT_SPACING);
        self.points.extend(fins.iter().copied());
        self.lo = lo;
        self.hi = hi;
        self.reach = Hull { lo: all_lo, hi: all_hi }.corners().iter().map(|c| (*c - self.com).length()).fold(0.0, f32::max);
        self.steer = 0.0;
        for w in &mut self.wheels {
            w.steer = 0.0;
            w.touch = None;
            w.rate = 0.0;
        }
        self.asleep = false;
        self.still = 0.0;
        self.wreck = Some(WreckBody { lo: all_lo, hi: all_hi, fins: fins.len(), spares: None });
    }

    /// Whether it is its wreck's body (#807, `Car::wreck`).
    pub(super) fn wrecked(&self) -> bool {
        self.wreck.is_some()
    }

    /// The character its wreck's body spares (#807, `WreckBody::spares`): its hull pushes him aside and doesn't hurt him
    /// (play_vehicle_impacts.rs `run_over`). None for a car that is no wreck.
    pub(super) fn spares(&self) -> Option<Who> {
        self.wreck.and_then(|w| w.spares)
    }

    /// Whether it hits what it runs into (#557, play_vehicle_impacts.rs; the AI's dodge, #558): it is whole (`whole`), or it is its
    /// wreck's body (#807), which hits by nobody.
    pub(super) fn hits(&self, arena: &world::Arena) -> bool {
        self.wreck.is_some() || self.whole(arena)
    }

    /// The blast's kick to its wreck's body (#807, play_vehicle_wreck.rs `kick`): a push straight up that adds `up` (m/s) to its speed,
    /// at the point of its floor's rim (the edge of its body's box's underside) `rim` (0..1) of the way round it from its front left
    /// corner, along its front first. The blast lifts it harder at one side or one end, and it turns by as much as that point is off its
    /// centre of mass: up on the edge across from it, and over it when the push is hard enough. **Reloaded's own**: the ticket's first
    /// guess, a spin about its centre of mass (1 to 3 rad/s about a level axis, 3 to 5 m/s up), never turned it over, standing or at
    /// 13 m/s, even at 5 rad/s: the edge the spin turns down is on the ground already, and the ground takes the spin. Awake.
    fn blast(&mut self, up: f32, rim: f32) {
        let (lo, hi) = (self.lo, self.hi);
        let (across, along) = (hi.x - lo.x, hi.z - lo.z);
        let s = rim.rem_euclid(1.0) * 2.0 * (across + along);
        let (x, z) = if s < across {
            (lo.x + s, lo.z)
        } else if s < across + along {
            (hi.x, lo.z + s - across)
        } else if s < 2.0 * across + along {
            (hi.x - (s - across - along), hi.z)
        } else {
            (lo.x, hi.z - (s - 2.0 * across - along))
        };
        let ii = self.inv_inertia_world();
        let r = self.world(Vec3::new(x, lo.y, z)) - self.x;
        self.push(r, Vec3::Y * (MASS * up), &ii);
        self.asleep = false;
        self.still = 0.0;
    }

    /// Its cargo, at its first drive (`drive`): what stands wholly inside the box of its hull (`hull`, in its model's frame)
    /// where it is (`Arena::objects_within`, `CARGO_SLACK` wider) is met by neither its body nor its wheels (`skip`), and
    /// each such level object (its number an index in `level`'s objects) that isn't broken and can be made movable
    /// (`Arena::movable`, where it is: where the map editor has moved it, else its level placement,
    /// `Placement::transform`) is carried (`cargo`): put each frame where it stood in the hummer (`drive`). **The demo's
    /// own**: the game moves no object (module notes). sdm_m03's `fv_hummer_0` has a barrel (h_f865b599) in its bed and
    /// mp8's `fv_hummer_0` and `fv_hummer_2` fuel cans (type h_e995bc09); the body's balls met them from inside, and the
    /// first push of the throttle flung the hummer (#555's check: 53 contacts, 0.6 to 13.6 m/s in a frame, 9.6 m up). What
    /// it leaves out but can't carry is left where it is: one broken (its remains, which the arena keeps where it broke),
    /// and what the map editor put down (its scenery pieces, turrets and stands, numbered past the level's objects, #622,
    /// #623), whose model, listing and record are the editor's, so `drive` would move its collision alone (the review of
    /// #622 and #623: a piece nudged in the bed rode away unseen, its drawn copy left behind and walked through).
    fn board(&mut self, arena: &world::Arena, level: &Level, hull: Hull) -> Vec<u32> {
        let place = self.written;
        let inside = arena.objects_within(place, hull.lo, hull.hi, CARGO_SLACK, self.object);
        for &o in &inside {
            self.skip.push(o);
            let broken = arena.breakable(o as usize).is_some_and(|b| arena.is_broken(b) || arena.is_gone(b));
            // (a level object, where it is now; nothing the map editor put down, numbered past them)
            let rest = level.objects.get(o as usize).map(|p| arena.moving_place(o).unwrap_or(p.transform));
            if broken || rest.is_none_or(|r| arena.movable(o, r).is_err()) {
                continue;
            }
            if let Some(at) = arena.moving_place(o) {
                self.cargo.push(Cargo { object: o, rel: place.inverse() * at, written: at });
            }
        }
        inside
    }

    /// Its placement now: its model's origin and turn (the centre of mass moved back), and the level's scale.
    pub fn place(&self) -> Transform {
        Transform { translation: self.x - self.q * self.com, rotation: self.q, scale: self.scale }
    }

    /// Takes up where `place` has it, still: a hummer someone else has moved since it last moved itself (the map editor,
    /// #187; a test hook). Its steering and wheels are as they were; a righting under way is dropped (their move stands).
    fn put(&mut self, place: Mat4) {
        let (_, q, at) = place.to_scale_rotation_translation();
        self.q = q;
        self.x = at + q * self.com;
        self.v = Vec3::ZERO;
        self.w = Vec3::ZERO;
        self.written = place;
        self.flip = None;
        self.run_up = RunUp::default();
    }

    /// Starts its righting (#635, play_vehicle_righting.rs `Flip`): from where it lies to upright on its heading, its hull's box `hull`
    /// (`Vehicle::hull`, the model's frame, unscaled) kept over the ground on the way, let go over the highest ground under its four wheels
    /// there among the faces of `arena` round it (its own collision and its cargo's left out, `skip`), each wheel's ground met by `ground_ray`
    /// straight down from where `Flip::new` looks from (a wheel's radius over the ground it lay on there) to `RIGHT_REACH` under that ground,
    /// as a wheel finds the ground; where its body has `room`, moved across the ground for it if need be; still and awake. The turn (for the
    /// log: where it lands, how far it was moved), or None where no landing has room (it lies as it was).
    fn right(&mut self, arena: &world::Arena, hull: Hull) -> Option<super::vehicle_righting::Flip> {
        let place = self.place();
        let middle = place.translation + place.rotation * ((hull.lo + hull.hi) * 0.5 * self.scale);
        let e = Vec3::splat((hull.hi - hull.lo).length() * 0.5 * self.scale.max_element() + RIGHT_GATHER);
        let faces = arena.faces_near_except(middle - e, middle + e, world::Body::Player, &self.skip);
        self.right_among(&faces, hull)
    }

    /// `right` among `faces` (the world round it, its own collision left out).
    fn right_among(&mut self, faces: &[Face], hull: Hull) -> Option<super::vehicle_righting::Flip> {
        let place = self.place();
        let hull = Hull { lo: hull.lo * self.scale, hi: hull.hi * self.scale };
        let ground = |p: Vec3, top: f32| ground_ray(faces, Vec3::new(p.x, top, p.z), Vec3::NEG_Y, self.radius + RIGHT_REACH, Vec3::Y).map(|(t, _, _)| top - t);
        let room = |origin: Vec3, q: Quat| room(faces, origin, q, self.lo, self.hi);
        let flip = super::vehicle_righting::Flip::new(place.translation, place.rotation, hull, self.axle, self.radius, ground, room)?;
        self.flip = Some(flip);
        self.v = Vec3::ZERO;
        self.w = Vec3::ZERO;
        self.run_up = RunUp::default();
        self.asleep = false;
        self.still = 0.0;
        Some(flip)
    }

    /// Whether a righting of it runs (`right`).
    pub fn flipping(&self) -> bool {
        self.flip.is_some()
    }

    /// Whether it is calm enough to be righted (#635, play_vehicle_righting.rs `Righting::watch`): at rest, or slower than `HOLD_SPEED` and
    /// turning slower than `vehicle_righting::CALM_SPIN` (an overturned hummer whose wheels the throttle spins in the air is calm: its body
    /// is still).
    pub fn calm(&self) -> bool {
        self.asleep || (self.v.length() < HOLD_SPEED && self.w.length() < super::vehicle_righting::CALM_SPIN)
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

    /// Its velocity (the world's, of its centre of mass): what a thing it runs into is closed on at (#557,
    /// play_vehicle_impacts.rs).
    pub fn velocity(&self) -> Vec3 {
        self.v
    }

    /// The velocity of its body at the world's point `p`: its velocity and its turn's, `w` x the arm from the centre of mass.
    pub fn velocity_at(&self, p: Vec3) -> Vec3 {
        self.v + self.w.cross(p - self.x)
    }

    /// The box of its body in its own frame (scaled: the hull's, from `BODY_FLOOR` up; a wreck's body's, #807, from its wreck's floor
    /// to its roof, `wreck_shape`, its doors' fins left out): the shape the world meets, whose balls
    /// (`points`) cover its surface. With `place` it is where the box stands (play_vehicle_impacts.rs tests what it runs into
    /// against it).
    pub fn body_box(&self) -> (Vec3, Vec3) {
        (self.lo, self.hi)
    }

    /// The placed objects its body and wheels don't meet: its own and its cargo's (`Car::board`).
    pub fn skipped(&self) -> &[u32] {
        &self.skip
    }

    /// Whether its record is intact in `arena`: not destroyed, broken or taken out of the world (`Arena::is_dead`, `is_broken`,
    /// `is_gone`), or it has no record. One that isn't is driven no more (`drive`): a destroyed one goes on as its wreck's body (#807),
    /// which the impact systems take again from when it is made (`hits`), and one broken or taken out is dropped. A hummer a crash or a
    /// blast has just killed hits no breakable that frame (play_vehicle_impacts.rs `ram` runs before `drive` makes it its wreck's body, #557).
    pub(super) fn whole(&self, arena: &world::Arena) -> bool {
        arena.breakable(self.object as usize).is_none_or(|b| !arena.is_dead(b) && !arena.is_broken(b) && !arena.is_gone(b))
    }

    /// Whether it is destroyed but neither broken nor taken out (#635: one destroyed while it is being righted turns on to where it lands
    /// before it is let go, `drive`; one taken out has no collision to move).
    fn only_dead(&self, arena: &world::Arena) -> bool {
        arena.breakable(self.object as usize).is_some_and(|b| arena.is_dead(b) && !arena.is_broken(b) && !arena.is_gone(b))
    }

    /// How hard gravity pulls it along its front over the ground under its wheels (m/s^2, its front downhill positive): the
    /// game's 18 m/s^2 by the slope, along its heading, of the plane of its wheels' ground normals' mean; none with no wheel
    /// on the ground. The body's own pitch on its springs (braking, a launch) isn't in it.
    fn slope(&self) -> f32 {
        self.slope_under(&self.wheels)
    }

    /// `slope` over the ground under `wheels` alone.
    fn slope_under(&self, wheels: &[Wheel]) -> f32 {
        let normal = wheels.iter().filter_map(|w| w.touch.map(|t| t.normal)).sum::<Vec3>().normalize_or_zero();
        if normal == Vec3::ZERO {
            return 0.0;
        }
        let front = self.q * Vec3::NEG_Z;
        -GRAVITY * (front - normal * front.dot(normal)).normalize_or_zero().y
    }

    /// How hard the slope it climbs pulls against the way it goes (m/s^2): the ground's under its front wheels (`slope_under`), under its rear
    /// ones or from the one pair to the other, whichever is steepest, so from its first wheels on a bank until its last are over the crest, on
    /// a step or a bank shorter than itself too, with one pair on level ground and the other over the crest, on the ground or hanging. 0 on the
    /// level, across a slope and down one, whichever end goes first, and with no wheel on the ground. A liquid drags a wading hummer the less,
    /// the more this is (#1003, play_vehicle_liquid.rs `climb_share`).
    pub(super) fn climb(&self) -> f32 {
        self.climb_toward(if self.speed() < 0.0 { -1.0 } else { 1.0 })
    }

    /// `climb` for a hummer going `way` along its heading (1 forward, -1 back), whether or not it moves.
    fn climb_toward(&self, way: f32) -> f32 {
        if self.wheels.iter().all(|w| w.touch.is_none()) {
            return 0.0;
        }
        let (front, rear) = self.wheels.split_at(2);
        // (each wheel's middle, as it stands or hangs)
        let middle = |i: usize| self.world(self.axle[i]) + self.q * Vec3::Y * (BUMP - self.wheels[i].extension);
        let between = -GRAVITY * (middle(0) + middle(1) - middle(2) - middle(3)).normalize_or_zero().y;
        [self.slope_under(front), self.slope_under(rear), between].into_iter().fold(0.0, |most, slope| (-way * slope).max(most))
    }

    /// A wading hummer's run-up (#1021, **Reloaded's own**: the game drives no vehicle), worked out once a frame, before its substeps,
    /// with the pedals `c`. A dry hummer gets over a steep crest on the speed it brings there; a wading one brings under half of it
    /// (`wade`), and it stopped on the crest with its body on the edge and its front wheels over the top. So while one pedal is held,
    /// the speed a dry hummer would have here is worked out alongside (`RunUp::dry`): the engine's pull at that speed over the way
    /// this one covers, less what it climbs (and as much more going down), never over the pedal's speed. What the water holds this one
    /// short of it is `held`; out of the water that only drains, as fast as the engine would make it up. Over a crest (the leading
    /// wheels on ground the engine climbs from a stop, or hanging, the hummer as a whole still on steeper, up to `CATCH_TO`), after a
    /// run-up of its wheelbase on the flat, the engine pulls `CATCH_UP` times as hard (`tyres`) while the hummer is slower than a dry one would
    /// be there. So it is given back only at a crest, and never past the speed worked out for the dry one (which, unlike a real one,
    /// loses nothing to hitting a bank's foot). A pedal let go or changed, rolling back or stopping ends the run-up, as a move or a
    /// righting does (`put`, `right_among`); a hop over a crest keeps it. A hummer that hasn't waded holds nothing and pulls as it
    /// did.
    fn catch_up(&mut self, c: Controls) {
        self.pull = 1.0;
        let waded = std::mem::take(&mut self.run_up.waded);
        // (the one pedal that pushes it: 1 forward, -1 back; none, both, or Space's brake end the run-up)
        let way = match (c.driver && !c.stop, c.throttle > 0.0, c.brake > 0.0) {
            (true, true, false) => 1.0,
            (true, false, true) => -1.0,
            _ => 0.0,
        };
        let along = (self.speed() * way).max(0.0);
        // (rolling back, or stopped, as against a wall: the run-up is over)
        if way != self.run_up.way || self.speed() * way < -HOLD_SPEED || self.v.length() < HOLD_SPEED {
            self.run_up = RunUp { way, dry: along, at: self.x, ..default() };
        }
        // (the way it has covered going its pedal's way, and the height it has gained, since the last step)
        let moved = if along > 0.0 { (self.x - self.run_up.at).length() } else { 0.0 };
        let rise = self.x.y - self.run_up.at.y;
        self.run_up.at = self.x;
        let v2 = self.v.length_squared();
        // (nothing pushed, or no wheel on the ground, as in a hop over a crest: what is held stays, a fall being the dry one's too)
        if way == 0.0 || self.wheels.iter().all(|w| w.touch.is_none()) {
            self.run_up.dry = (v2 + self.run_up.held).sqrt();
            return;
        }
        let (share, top, launch) = if way > 0.0 { (c.throttle.min(1.0), TOP_SPEED, LAUNCH) } else { (c.brake.min(1.0), REVERSE_SPEED, REVERSE_LAUNCH) };
        // (the engine's pull at `speed`, m/s^2)
        let pulls = |speed: f32| match engine(share, speed, top, launch, 1.0, 0.0) {
            Pedal::Drive(f) => f / MASS,
            _ => 0.0,
        };
        let drive = pulls(self.run_up.dry);
        let dry = (self.run_up.dry.powi(2) + 2.0 * (drive * moved - GRAVITY * rise)).min((share * top).powi(2));
        let short = (dry - v2).max(0.0);
        // (out of the water it only drains, by what the engine would make up of it, pulling harder at the lower speed, and never
        // rises: a hummer that is faster than its dry one gets nothing added, so one that never waded holds 0)
        let made_up = (2.0 * (pulls(v2.sqrt()) - drive) * moved).max(0.0);
        self.run_up.held = if waded { short } else { short.min((self.run_up.held - made_up).max(0.0)) };
        let climb = self.climb_toward(way);
        let ahead = if way > 0.0 { &self.wheels[..2] } else { &self.wheels[2..] };
        if climb < CATCH_FROM {
            self.run_up.ran += moved;
        } else if self.run_up.held > 0.0 && self.run_up.ran >= self.wheelbase && (launch..=CATCH_TO).contains(&climb) && -way * self.slope_under(ahead) < launch {
            self.pull = CATCH_UP;
        }
        self.run_up.dry = (v2 + self.run_up.held).sqrt();
    }

    /// A liquid's drag on a wading hummer (#1003, play_vehicle_liquid.rs `flood_among`): `slow`, and marks it as wading, so that
    /// what it then falls short of a dry one's speed is counted to its run-up (#1021, `catch_up`).
    fn wade(&mut self, factor: f32) {
        self.slow(factor);
        self.run_up.waded = true;
    }

    /// A frame of `dt` s with controls `c`, in equal substeps of at most `MAX_STEP`, against `faces` (the world round it, its
    /// own collision left out); then whether it rests (`settle`).
    pub fn advance(&mut self, dt: f32, c: Controls, faces: &[Face]) {
        self.squeal = Squeal::default();
        self.last = c;
        self.bump = None;
        // (being righted, #635: turned by its righting alone, still, until it ends; its physics takes it from there next frame)
        if let Some(flip) = self.flip.as_mut() {
            let done = flip.step(dt);
            let (at, q) = flip.pose();
            self.q = q;
            self.x = at + q * self.com;
            self.v = Vec3::ZERO;
            self.w = Vec3::ZERO;
            self.still = 0.0;
            if done {
                self.flip = None;
            }
            return;
        }
        self.catch_up(c);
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

    /// One substep of `h` s: the steering, the wheels' contacts and loads, the pedals on that ground, gravity, the springs'
    /// push and the tyres', the move (its speed held to `MAX_SPEED`), the body's contacts. The loads are measured before
    /// gravity's pull is added (the dampers would take it for a fall, and the hummer would stand a centimetre high), the
    /// tyres' pushes after it (so they hold what it adds in the same substep: a held hummer doesn't creep down a slope by a
    /// substep's fall each substep).
    fn substep(&mut self, h: f32, c: Controls, faces: &[Face]) {
        // (its wreck's body, #807: no wheels, steering or pedals, gravity and its body's contacts alone)
        if self.wreck.is_some() {
            self.v.y -= GRAVITY * h;
            self.body_step(h, faces);
            return;
        }
        let want = self.wanted_steer(c);
        self.steer += (want - self.steer).clamp(-STEER_RATE * h, STEER_RATE * h);
        for i in 0..4 {
            self.wheels[i].steer = if i < 2 { wheel_steer(self.steer, self.axle[i].x, self.wheelbase) } else { 0.0 };
        }
        let ii = self.inv_inertia_world();
        // the wheels on the ground and their loads
        for i in 0..4 {
            let touch = self.wheel_contact(i, faces);
            let wheel = &mut self.wheels[i];
            let airborne = wheel.touch.is_none();
            wheel.touch = touch;
            // (a wheel that finds the ground again closes on it at its speed along the ground's normal: a tyre's knock, #639)
            if let Some(t) = touch.filter(|_| airborne) {
                let closing = -(self.v + self.w.cross(t.at - self.x)).dot(t.normal);
                if closing >= IMPACT_MIN {
                    self.note(Knock { at: t.at, speed: closing, material: t.material, tyre: true });
                }
            }
            let wheel = &mut self.wheels[i];
            wheel.extension = match touch {
                Some(t) => (rest_length() - t.compression).clamp(0.0, TRAVEL),
                None => (wheel.extension + DROP_SPEED * h).min(TRAVEL),
            };
        }
        let pedal = pedal(c, self.speed(), self.slope());
        self.v.y -= GRAVITY * h;
        for i in 0..4 {
            if let Some(t) = self.wheels[i].touch {
                self.push(t.at - self.x, t.normal * (t.load * h), &ii);
            }
        }
        self.tyres(pedal, c, h, &ii);
        for i in 0..4 {
            match self.wheels[i].touch {
                // (it rolls with the ground under it: forward is a turn about -x)
                Some(t) => {
                    let r = t.at - self.x;
                    let along = self.q * (Quat::from_rotation_y(self.wheels[i].steer) * Vec3::NEG_Z);
                    self.wheels[i].rate = -(self.v + self.w.cross(r)).dot(along) / self.rolling;
                }
                // (a wheel off the ground slows by itself)
                None => self.wheels[i].rate *= 1.0 - (FREE_SPIN_DECAY * h).min(1.0),
            }
        }
        for w in &mut self.wheels {
            w.spin = (w.spin + w.rate * h) % std::f32::consts::TAU;
        }
        self.body_step(h, faces);
    }

    /// A substep's move of `h` s (its speed held to `MAX_SPEED`), then the body's contacts held by moving it out (the ragdoll's way,
    /// play_ragdoll.rs), its speeds taken from the move and the contacts' bounce and friction (`contact_velocities`): `substep`'s end,
    /// and all of a wreck's body's substep after gravity (#807).
    fn body_step(&mut self, h: f32, faces: &[Face]) {
        self.v = self.v.clamp_length_max(MAX_SPEED);
        let (x0, q0) = (self.x, self.q);
        self.x += self.v * h;
        self.q = (self.q + Quat::from_xyzw(self.w.x, self.w.y, self.w.z, 0.0) * self.q * (0.5 * h)).normalize();
        let mut contacts = self.find_contacts(faces, h);
        self.touching = contacts.len();
        if contacts.is_empty() {
            return;
        }
        // (the ball that closes on its face the fastest is the substep's impact, #639)
        if let Some(c) = contacts.iter().filter(|c| -c.vn0 >= IMPACT_MIN).min_by(|a, b| a.vn0.total_cmp(&b.vn0)) {
            self.note(Knock { at: c.at, speed: -c.vn0, material: c.material, tyre: false });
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

    /// Keeps `knock` for the sound if it is the strongest of its kind (body or tyre) since the last `Driving::hear`, and, a body's, as the
    /// frame's `bump` if it is the strongest of the frame's.
    fn note(&mut self, knock: Knock) {
        if !knock.tyre && self.bump.is_none_or(|b| b.speed < knock.speed) {
            self.bump = Some(knock);
        }
        match self.knocks.iter_mut().find(|k| k.tyre == knock.tyre) {
            Some(k) if k.speed >= knock.speed => {}
            Some(k) => *k = knock,
            None => self.knocks.push(knock),
        }
    }

    /// The tyres' pushes for a substep of `h` s with the pedals at `pedal` (`ii` the inverse inertia in the world's frame): at
    /// each wheel on the ground, across its heading the push that stops it sliding sideways, and along it the pedals' (the
    /// engine's pull shared equally among the wheels on the ground, the brakes' shared by their loads up to what stops the
    /// wheel's roll, the hold's all of that), the two together within the tyre's grip (`GRIP` x its load). The brakes by the
    /// loads (**invented**, as a real car's brakes are balanced front to back): shared equally, the wheels the braking and a
    /// descent unload couldn't carry their share, and a full brake down a 30 degree slope slowed the hummer at 4.2 m/s^2, not
    /// the 6.6 its grip holds. Solved as sequential impulses (the wheels one after another, each from the speeds the last
    /// left), `TYRE_ITERATIONS` times over, each wheel's pushes summed and the sum held to its limits, so the four agree: once
    /// over, the wheels pulled against each other and a hummer driven straight drifted 1.5 m sideways in 130 m.
    fn tyres(&mut self, pedal: Pedal, c: Controls, h: f32, ii: &Mat3) {
        let grounded = self.wheels.iter().filter(|w| w.touch.is_some()).count();
        if grounded == 0 {
            return;
        }
        let share = 1.0 / grounded as f32;
        // (a wading hummer going over a crest pulls harder only while it is slower than a dry one would be at this height, #1021
        // `catch_up`)
        let harder = if self.v.length_squared() + 2.0 * GRAVITY * (self.x.y - self.run_up.at.y) < self.run_up.dry * self.run_up.dry { self.pull } else { 1.0 };
        let loads: f32 = self.wheels.iter().filter_map(|w| w.touch.map(|t| t.load)).sum();
        // (each wheel's contact from the centre of mass, its heading along the ground and across it, its grip, its share of
        // the brakes; and the pushes summed: (across, along))
        let mut at: [Option<(Vec3, Vec3, Vec3, f32, f32)>; 4] = [None; 4];
        for (i, a) in at.iter_mut().enumerate() {
            let Some(t) = self.wheels[i].touch else { continue };
            let heading = self.q * (Quat::from_rotation_y(self.wheels[i].steer) * Vec3::NEG_Z);
            let along = (heading - t.normal * heading.dot(t.normal)).normalize_or_zero();
            if along != Vec3::ZERO {
                let braking = if loads > 0.0 { t.load / loads } else { share };
                *a = Some((t.at - self.x, along, t.normal.cross(along), GRIP * t.load * h, braking));
            }
        }
        let mut sum = [Vec2::ZERO; 4];
        for _ in 0..TYRE_ITERATIONS {
            for i in 0..4 {
                let Some((r, along, across, most, braking)) = at[i] else { continue };
                let vel = self.v + self.w.cross(r);
                let (va, vc) = (vel.dot(along), vel.dot(across));
                let side = sum[i].x - vc / self.give(r, across, ii);
                let stop = sum[i].y - va / self.give(r, along, ii);
                let roll = match pedal {
                    Pedal::Drive(f) => f * harder * share * h,
                    Pedal::Brake(f) => stop.clamp(-f * braking * h, f * braking * h),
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
        // the work of the tyres, for the sound (#639): the turn's share of the grip from the hummer's own turn, and along the
        // heading the share each wheel used while the brake pedal (going forward), Space's brake (#826) or the handbrake held it,
        // each with the place it was greatest at
        let up = self.q * Vec3::Y;
        let turn = self.w.dot(up);
        let side = (self.speed() * turn).abs() / (GRIP * GRAVITY);
        let braked = matches!(pedal, Pedal::Hold) || (matches!(pedal, Pedal::Brake(_)) && (c.brake > 0.0 || c.stop));
        let q = &mut self.squeal;
        if side > q.side {
            q.side = side;
            // (the outside of the turn, the front wheel first: a left turn, `turn` over 0, has the right wheels, +x, outside)
            let outer = if turn > 0.0 { [1, 3, 0, 2] } else { [0, 2, 1, 3] };
            if let Some(t) = outer.iter().find_map(|&i| self.wheels[i].touch) {
                q.side_at = t.at;
            }
        }
        for i in 0..4 {
            let (Some(t), Some((_, _, _, most, _))) = (self.wheels[i].touch, at[i]) else { continue };
            let brake = if braked && most > 0.0 { sum[i].y.abs() / most } else { 0.0 };
            if brake > q.brake {
                q.brake = brake;
                q.brake_at = t.at;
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

    /// The body's contacts where it is now, after a substep's move of `h` s: each of its balls (`points`) that meets a face
    /// (the closest point of the face within the ball; a ball whose middle has gone behind the face's plane, over the face
    /// itself), the face taken from the side the body's middle is on (one facing away holds nothing: its twin does, as the
    /// ragdoll's). A face whose plane is clear of the body's box (`clear_of`; a wreck's body's box round all its balls, its doors' fins'
    /// too, #807) is passed at once. Each is held to push the
    /// ball out by what it came in this substep (its speed into the face x `h`) and `PUSH_SPEED` x `h` more: an overlap it
    /// was in already is let go of slowly, not in one substep.
    fn find_contacts(&self, faces: &[Face], h: f32) -> Vec<Contact> {
        let axes = [self.q * Vec3::X, self.q * Vec3::Y, self.q * Vec3::Z];
        let (lo, hi) = self.wreck.map_or((self.lo, self.hi), |w| (w.lo, w.hi));
        let half = (hi - lo) * 0.5 + Vec3::splat(0.01);
        let middle = self.world((lo + hi) * 0.5);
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
                let vn0 = way.dot(self.v + self.w.cross(r));
                let depth = depth.min(((-vn0).max(0.0) + PUSH_SPEED) * h);
                out.push(Contact { point: p - self.com, n: way, d: way.dot(at) + depth, vn0, lambda: 0.0, at: at - way * POINT_RADIUS, material: f.material });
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
    /// `BODY_FRICTION` x the push. A wreck's body's are `wreck_velocities` (#807).
    fn contact_velocities(&mut self, contacts: &[Contact], h: f32) {
        if self.wreck.is_some() {
            self.wreck_velocities(contacts, h);
            return;
        }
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

    /// A wreck's body's contacts' speeds after a substep's solve (#807): `contact_velocities`' bounce gone over `WRECK_PASSES`
    /// times, each contact's pushes summed, then each contact's friction, `WRECK_FRICTION` x its push out of the face and its bounce's.
    /// The sum may take back the speed the contact's push out of the face gave (`lambda` / `h`), no more: over the substep a contact
    /// never pulls, and a ball let out of an overlap at `PUSH_SPEED` leaves at the bounce's speed, as the driven body's do. (Held to
    /// a push of its own, the push out's speed stayed and grew by `PUSH_SPEED` each substep: a wreck's body put 2 cm into flat ground
    /// hopped 8 cm, 20 cm in it was thrown 1.9 m up.) A wreck lands flat, on its floor or its roof, dozens of its balls at once:
    /// gone over once, the last of them were met and the first left as they were, and a roof landing at 7.6 m/s left at 7.7 m/s
    /// rolling at 3.5 rad/s (the driven hummer's body meets the world an edge or a side at a time, behind its wheels).
    fn wreck_velocities(&mut self, contacts: &[Contact], h: f32) {
        let ii = self.inv_inertia_world();
        let held: Vec<&Contact> = contacts.iter().filter(|c| c.lambda > 0.0).collect();
        let mut bounce = vec![0.0; held.len()];
        for _ in 0..WRECK_PASSES {
            for (c, sum) in held.iter().zip(bounce.iter_mut()) {
                let r = self.q * c.point;
                let vn = c.n.dot(self.v + self.w.cross(r));
                let leave = if c.vn0 < -2.0 * GRAVITY * h { -RESTITUTION * c.vn0 } else { 0.0 };
                let total = (*sum + (leave - vn) / self.give(r, c.n, &ii)).max(-c.lambda / h);
                self.push(r, c.n * (total - *sum), &ii);
                *sum = total;
            }
        }
        for (c, sum) in held.iter().zip(&bounce) {
            let r = self.q * c.point;
            let vp = self.v + self.w.cross(r);
            let vt = vp - c.n * c.n.dot(vp);
            let speed = vt.length();
            if speed > 1e-6 {
                let t = vt / speed;
                let k = self.give(r, t, &ii);
                self.push(r, -t * (WRECK_FRICTION * (c.lambda / h + sum)).min(speed / k), &ii);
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

    /// Slows it, and its spin, to `factor` (0..1) of what they are: a liquid's drag on a hummer with its hubs under (#650,
    /// play_vehicle_liquid.rs `drag`, **invented**). Its steering and wheels are as they were.
    fn slow(&mut self, factor: f32) {
        self.v *= factor;
        self.w *= factor;
    }

    /// The box round it and its reach this frame (`dt` s at its speed, at most `MAX_SPEED`), with `FACE_MARGIN`: the faces to
    /// gather.
    fn gather(&self, dt: f32) -> (Vec3, Vec3) {
        let e = Vec3::splat(self.reach + DROOP + self.radius + self.v.length().min(MAX_SPEED) * dt + FACE_MARGIN);
        (self.x - e, self.x + e)
    }

    /// How far wheel `i`'s axle is raised from its place in the model by the suspension (m, unscaled: the drawn model's).
    fn lift(&self, i: usize) -> f32 {
        (BUMP - self.wheels[i].extension) / self.scale.y.max(1e-3)
    }

    /// Drawn wheel `i`'s place on the model's root (unscaled): its axle raised or dropped by the suspension, turned by the
    /// steering and spun by the roll.
    pub fn wheel_pose(&self, i: usize) -> Transform {
        let w = &self.wheels[i];
        Transform::from_translation(self.rig.axle[i] + Vec3::Y * self.lift(i))
            .with_rotation(Quat::from_rotation_y(w.steer) * Quat::from_rotation_x(w.spin))
    }

    /// Where drawn half-axle `i` pivots on the model's root (unscaled): its pair's middle across, at its wheel's axle.
    fn axle_pivot(&self, i: usize) -> Vec3 {
        let a = self.rig.axle[i];
        Vec3::new(self.rig.middle(i), a.y, a.z)
    }

    /// Drawn half-axle `i`'s place on the model's root (unscaled): turned about the hummer's length through its pivot
    /// (`axle_pivot`) so that at its wheel's axle it rises and falls as the wheel does (`lift`). It doesn't steer.
    pub fn axle_pose(&self, i: usize) -> Transform {
        let pivot = self.axle_pivot(i);
        let out = self.rig.axle[i].x - pivot.x;
        let turn = if out.abs() > 1e-3 { (self.lift(i) / out).atan() } else { 0.0 };
        Transform::from_translation(pivot).with_rotation(Quat::from_rotation_z(turn))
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

/// Whether the full separating-axis test of the box (its middle, its three axes and half sizes) against triangle `v` (normal `n`) finds
/// them meeting: `clear_of`'s four axes and the nine of each box axis across each of the triangle's edges, none of which parts them.
fn box_meets(middle: Vec3, axes: [Vec3; 3], half: Vec3, v: &[Vec3; 3], n: Vec3) -> bool {
    if clear_of(middle, axes, half, v, n) {
        return false;
    }
    let edges = [v[1] - v[0], v[2] - v[1], v[0] - v[2]];
    for a in axes {
        for e in edges {
            let axis = a.cross(e);
            if axis.length_squared() < 1e-10 {
                continue;
            }
            let c = axis.dot(middle);
            let r = half.x * axis.dot(axes[0]).abs() + half.y * axis.dot(axes[1]).abs() + half.z * axis.dot(axes[2]).abs();
            let (lo, hi) = v.iter().map(|p| axis.dot(*p)).fold((f32::MAX, f32::MIN), |(l, h), d| (l.min(d), h.max(d)));
            if lo > c + r || hi < c - r {
                return false;
            }
        }
    }
    true
}

/// Whether a hummer's body, the box `lo`..`hi` of its frame (scaled: `Car`'s, from `BODY_FLOOR` up), placed at `origin` turned `q`, has
/// room among `faces` (#635: where a righted hummer lands, play_vehicle_righting.rs `Flip::new`): no face it would meet (as `find_contacts`
/// meets them: one with the box's middle in front of it, either side of a two-sided one, the blockers too) reaches into the box more than
/// `ROOM_SLACK` (`box_meets` on the box shrunk by that).
fn room(faces: &[Face], origin: Vec3, q: Quat, lo: Vec3, hi: Vec3) -> bool {
    let axes = [q * Vec3::X, q * Vec3::Y, q * Vec3::Z];
    let half = ((hi - lo) * 0.5 - Vec3::splat(ROOM_SLACK)).max(Vec3::splat(1e-3));
    let middle = origin + q * ((lo + hi) * 0.5);
    !faces.iter().any(|f| {
        let n = if f.two_sided && (middle - f.v[0]).dot(f.n) < 0.0 { -f.n } else { f.n };
        (middle - f.v[0]).dot(n) >= 0.0 && box_meets(middle, axes, half, &f.v, n)
    })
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
    /// the level objects of the hummers whose collision can't be made to move (`Arena::movable`'s refusal): refused once,
    /// with a warning, and not asked again
    refused: Vec<u32>,
    /// each hummer's level object and the model root its drawn wheels were cut on (`pose_wheels`): kept when its car is
    /// dropped (a fall out of the world, the editor's deletion), so a hummer driven again isn't cut twice
    drawn: Vec<(u32, Entity)>,
    /// the vertices of the wreck's collision (#807, in its model's frame, which is the hummer's), once play_vehicle_wreck.rs has its
    /// model (`set_wreck_model`): what a destroyed hummer's wreck's body is shaped from (`Car::wreck`)
    model: Option<Vec<Vec3>>,
}

impl Driving {
    /// The map's driven hummers (a read: play_vehicle_impacts.rs, #557).
    pub(super) fn cars(&self) -> &[Car] {
        &self.cars
    }

    /// The strongest impact each hummer's body made in the last frame it was stepped (`Car::bump`: the ball that closed on a
    /// face fastest, faster than `IMPACT_MIN`), by its level object, taken: what a hard knock costs it (play_vehicle_impacts.rs,
    /// #557). It is read at the start of the next frame's ride, before `control` (`advance` clears a car's bump only when the
    /// car is stepped again, in `drive`, after it). The sound's own read is `hear`'s.
    pub(super) fn bumps(&mut self) -> Vec<(u32, Knock)> {
        self.cars.iter_mut().filter_map(|c| c.bump.take().map(|k| (c.object, k))).collect()
    }

    /// What the sound hears of each hummer since the last call (#639, play_vehicle_sound.rs): its place and speeds, what was pushed
    /// at its last step, the impacts (taken: the next call gives only the new ones) and the tyres' work in that step.
    pub(super) fn hear(&mut self) -> Vec<Heard> {
        self.cars.iter_mut().map(|c| Heard { object: c.object, name: c.name, origin: c.place().translation, speed: c.v.length(), forward: c.speed(), controls: c.last,
                                             knocks: std::mem::take(&mut c.knocks), squeal: std::mem::take(&mut c.squeal) }).collect()
    }

    /// How fast hummer `object`'s car moves (m/s, all of its velocity): what a liquid's splash is told (#650, play_vehicle_liquid.rs).
    /// None for a hummer that has never been driven (it has no car: it is where the level, the editor or a hook put it).
    pub(super) fn speed_of(&self, object: u32) -> Option<f32> {
        self.cars.iter().find(|c| c.object == object).map(|c| c.v.length())
    }

    /// Whether hummer `object`'s car goes backward (`Car::speed`): its tail then goes first through a liquid (#1003, play_vehicle_liquid.rs
    /// `wet_line`). False for a hummer with no car.
    pub(super) fn backs(&self, object: u32) -> bool {
        self.cars.iter().any(|c| c.object == object && c.speed() < 0.0)
    }

    /// How hard the slope under hummer `object`'s car pulls against the way it goes (m/s^2: `Car::climb`). 0 for a hummer with no car.
    pub(super) fn climb(&self, object: u32) -> f32 {
        self.cars.iter().find(|c| c.object == object).map_or(0.0, |c| c.climb())
    }

    /// The drive of hummer `v` alone, its car where `v` is, moving at `velocity` (m/s, the world's): for other modules' tests.
    #[cfg(test)]
    pub(super) fn of(v: &Vehicle, velocity: Vec3) -> Driving {
        let mut car = Car::new(v, v.rig.clone().expect("a hummer with wheels"), v.place());
        car.v = velocity;
        Driving { cars: vec![car], ..default() }
    }

    /// Whether a liquid has dragged hummer `object`'s car (`Car::wade`) since its last step: for other modules' tests.
    #[cfg(test)]
    pub(super) fn waded(&self, object: u32) -> bool {
        self.cars.iter().any(|c| c.object == object && c.run_up.waded)
    }

    /// Stands its cars' wheels on ground that faces `normal`, where they are: for other modules' tests, which step no car.
    #[cfg(test)]
    pub(super) fn stand_on(&mut self, normal: Vec3) {
        for w in self.cars.iter_mut().flat_map(|c| &mut c.wheels) {
            w.touch = Some(Touch { at: Vec3::ZERO, normal, load: 0.0, compression: 0.0, material: 0 });
        }
    }

    /// Slows hummer `object`'s car to `factor` (0..1) of its speeds: a liquid's drag on a flooded one or a wreck (#650,
    /// play_vehicle_liquid.rs). Nothing for a hummer with no car.
    pub(super) fn slow(&mut self, object: u32, factor: f32) {
        if let Some(c) = self.cars.iter_mut().find(|c| c.object == object) {
            c.slow(factor);
        }
    }

    /// Drags hummer `object`'s car wading through a liquid (`Car::wade`, #1003 and #1021, play_vehicle_liquid.rs). Nothing for a
    /// hummer with no car.
    pub(super) fn wade(&mut self, object: u32, factor: f32) {
        if let Some(c) = self.cars.iter_mut().find(|c| c.object == object) {
            c.wade(factor);
        }
    }

    /// Whether hummer `object` is being righted (#635, `Car::right`): a liquid doesn't flood it on the way (play_vehicle_liquid.rs `flood`).
    pub(super) fn flipping(&self, object: u32) -> bool {
        self.cars.iter().any(|c| c.object == object && c.flipping())
    }

    /// A hummer the map editor put down in the air (#662, play_placed_vehicles.rs: it falls, the product owner's choice): made drivable at
    /// once, as at a first drive (`first_drive`: its collision movable, its car where it was put, still), with nothing taken aboard, so
    /// `drive` steps it with nobody driving and its physics takes it down to the ground, where it comes to rest (`settle`) as a hummer
    /// left rolling does. Nothing for one without wheels (`Vehicle::rig`) or with a car already. BF_VEHICLE_LOG (`log`) logs it.
    pub(super) fn drop_in(&mut self, v: &Vehicle, arena: &world::Arena, now: f32, log: bool) {
        let Some(rig) = v.rig.clone() else { return };
        if !self.cars.iter().any(|c| c.object == v.object as u32) {
            first_drive(self, v, rig, arena, None, now, log);
        }
    }

    /// The vertices of the wreck's collision (#807, play_vehicle_wreck.rs `prepare`, once its model is built), in its model's frame: what a
    /// destroyed hummer's wreck's body is shaped from (`Car::wreck`). Kept for the map (`leave_map`).
    pub(super) fn set_wreck_model(&mut self, vertices: Vec<Vec3>) {
        self.model = Some(vertices);
    }

    /// Whether hummer `object`'s car is its wreck's body (#807, `Car::wreck`).
    pub(super) fn wrecked(&self, object: u32) -> bool {
        self.cars.iter().any(|c| c.object == object && c.wrecked())
    }

    /// Whether hummer `object`'s car rests (`Car::settle`): a wreck's body that has come to rest (#807, play_vehicle_wreck.rs `wreck`).
    pub(super) fn resting(&self, object: u32) -> bool {
        self.cars.iter().any(|c| c.object == object && c.asleep)
    }

    /// Destroyed hummer `v`'s car made its wreck's body (#807, `Car::wreck`) if it isn't yet: `drive` makes it so in the frame of the
    /// death, before it steps it; this is for one that `drive` didn't step (never driven: it has no car, and is made drivable now as at a
    /// first drive, `first_drive`, what stands in it taken aboard from `level`; or one at rest in a frame with nothing else moving, or whose
    /// righting, #635, ended this frame). Not one being righted (its turn plays out first). Whether it is its wreck's body now: false for
    /// one with no wheels (`Vehicle::rig`) or whose collision can't move (`Driving::refused`). BF_VEHICLE_LOG (`log`) logs it.
    pub(super) fn make_wreck(&mut self, v: &Vehicle, arena: &world::Arena, level: Option<&Level>, now: f32, log: bool) -> bool {
        let object = v.object as u32;
        if !self.cars.iter().any(|c| c.object == object) {
            let Some(rig) = v.rig.clone() else { return false };
            first_drive(self, v, rig, arena, level, now, log);
        }
        let Driving { cars, model, .. } = self;
        let Some(car) = cars.iter_mut().find(|c| c.object == object) else { return false };
        if car.flipping() {
            return false;
        }
        if !car.wrecked() {
            become_wreck(car, model.as_deref(), None, now, log);
        }
        true
    }

    /// The blast's kick to hummer `object`'s wreck's body (#807, play_vehicle_wreck.rs `kick`): `Car::blast` with `up` and `rim`, and
    /// `spares` the character it spares (`WreckBody::spares`). False, and nothing done, for a car that isn't its wreck's body.
    pub(super) fn kick(&mut self, object: u32, up: f32, rim: f32, spares: Option<Who>) -> bool {
        let Some(car) = self.cars.iter_mut().find(|c| c.object == object) else { return false };
        let Some(w) = car.wreck.as_mut() else { return false };
        w.spares = spares;
        car.blast(up, rim);
        true
    }

    /// Hummer `object`'s car let go (#807, play_vehicle_wreck.rs `wreck`: its wreck rests and is put in as a static object; or the hummer was
    /// taken away first): stepped no more, its cargo left where it was last put. Where it was last put, if it had a car.
    pub(super) fn let_go(&mut self, object: u32) -> Option<Mat4> {
        let k = self.cars.iter().position(|c| c.object == object)?;
        Some(self.cars.remove(k).written)
    }

    /// A squad deathmatch's next round (#800, play_round_hummers.rs): hummer `object`'s car, if it has one, taken up at `place` (where
    /// it was placed) as a hummer someone else has moved is (`Car::put`), with its steering straight, its wheels at rest as at its first
    /// drive (`Car::new`), awake, so the next `drive` steps it with nobody driving and its cargo goes back with it (`Cargo::rel`).
    /// Nothing for a hummer that has never been driven, nor for one whose car its wreck's rest or the round's reset let go (#807: a
    /// wreck's body, still thrown at the cut, is let go first, play_vehicle_wreck.rs `round_reset`). Reloaded's own: the game's squad
    /// deathmatch has no hummer to put back.
    pub(super) fn put_back(&mut self, object: u32, place: Mat4) {
        let Some(car) = self.cars.iter_mut().find(|c| c.object == object) else { return };
        car.put(place);
        car.steer = 0.0;
        car.wheels = [Wheel { extension: BUMP, ..default() }; 4];
        car.still = 0.0;
        car.asleep = false;
        car.bump = None;
        car.knocks.clear();
        car.dying = false;
    }
}

/// Car `car` (a destroyed hummer's) made its wreck's body (#807, `Car::wreck`) with the vertices of the wreck's collision `model`
/// (`Driving::model`; the hull's box alone without them), sparing `spares` (`WreckBody::spares`; play_vehicle_wreck.rs hands it the
/// blast's own after, `Driving::kick`), logged under BF_VEHICLE_LOG (`log`) at sim time `now`.
fn become_wreck(car: &mut Car, model: Option<&[Vec3]>, spares: Option<Who>, now: f32, log: bool) {
    car.wreck(model);
    if let Some(w) = car.wreck.as_mut() {
        w.spares = spares;
    }
    if log {
        let fins = car.wreck.map_or(0, |w| w.fins);
        println!("t {now:.2}: {} is destroyed: its body goes on as its wreck's, without wheels, at {:.2} m/s turning {:.2} rad/s: {} balls over {:.2}..{:.2}{}, \
                  friction {WRECK_FRICTION}", vehicles::name_of(car.name), car.v.length(), car.w.length(), car.points.len(), car.lo, car.hi,
                 if fins > 0 { format!(" ({fins} of them its doors' fins)") } else if model.is_none() { " (no wreck model: the hull's box)".to_string() } else { String::new() });
    }
}

/// The model roots a hummer can be drawn under, by its arena object: a level's (`LevelObject`, its number its place in the level's
/// objects) or one the map editor put down (#662, play_placed_vehicles.rs: `InArena`, its number the arena's next past the level's).
/// What `drive` and `pose_wheels` move and cut, and the wreck's (play_vehicle_wreck.rs) take away.
pub(super) type Roots<'w, 's, D = ()> =
    Query<'w, 's, (Entity, Option<&'static LevelObject>, Option<&'static super::editor::InArena>, D), Or<(With<LevelObject>, With<super::editor::InArena>)>>;

/// Whether a root of `Roots` (its `LevelObject` and `InArena`) draws arena object `object`.
pub(super) fn draws(level: Option<&LevelObject>, placed: Option<&super::editor::InArena>, object: u32) -> bool {
    level.is_some_and(|l| l.0 == object) || placed.is_some_and(|p| p.object == object)
}

/// The root of `Roots` that draws arena object `object`, if one does.
pub(super) fn root_of(roots: &Roots, object: u32) -> Option<Entity> {
    roots.iter().find(|(_, l, p, _)| draws(*l, *p, object)).map(|(e, ..)| e)
}

/// Leaving the map (play.rs `end_play`): its hummers' bodies go with it, and its wreck's model (#807: the next map's is its own).
pub fn leave_map(driving: &mut Driving) {
    driving.cars.clear();
    driving.refused.clear();
    driving.drawn.clear();
    driving.model = None;
    set_rolling(vec![]);
}

/// The hummers that roll (their level objects): driven at some time, not at rest, and moving at `HOLD_SPEED` or more. Written
/// by `drive` each frame it steps one, read by the use prompt (play_usables.rs `Usable::in_front`, through `rolling`), which
/// offers a hummer only once it has stopped: a hummer left at 12 m/s was offered while it rolled on (#555's check). A static
/// as play_vehicles.rs `PARKED` is, so the prompt's system reads it without this module's resource and no schedule's order
/// moves. **The demo's own** rule.
static ROLLING: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the hummer of level object `object` rolls (see ROLLING): no one gets into it then.
pub fn rolling(object: u32) -> bool {
    ROLLING.lock().is_ok_and(|r| r.contains(&object))
}

/// ROLLING set to `objects`.
fn set_rolling(objects: Vec<u32>) {
    if let Ok(mut r) = ROLLING.lock() {
        if *r != objects {
            *r = objects;
        }
    }
}

/// A drawn wheel's node, or a drawn half-axle's (`pose_wheels`): the hummer's level object, which wheel (`Rig::axle`'s
/// order) and whether it is the half of the axles on that wheel's side.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct WheelNode {
    object: u32,
    wheel: usize,
    axle: bool,
}

/// The driving's systems in the ride's schedule (`VehicleUpdate`, play_vehicles.rs): after the take-over (`control`) and
/// before the view (play_vehicle_camera.rs `place_view`), so the view and the frame's picture have where the hummer is now.
pub fn plugin(app: &mut App) {
    app.init_resource::<Driving>()
        .add_systems(vehicles::VehicleUpdate, (drive, pose_wheels).chain().after(vehicles::control).before(super::vehicle_camera::place_view)
            .run_if(in_state(AppState::Playing)));
}

/// What the player pushes while driving (`Controls`): the pad's left stick across (its tracker's dead zone: `Pad::drive`)
/// and D / A steer, its right trigger and W the throttle, its left trigger and S the brake, Space the brake alone (`STOP_KEY`,
/// #826: the pedals, the triggers and the hook's among them, off while it is held, so it wins over W), and BF_TEST_DRIVE's entry;
/// as `held` says (`Blocks::held`): nothing under a cutscene or the Squad Command menu, the hook alone under the test tools' free
/// camera or the map editor's flight (Space being the free camera's up there).
fn controls(pad: &mut Pad, now: f32, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, hook: (f32, f32), held: Held) -> Controls {
    if held == Held::All {
        return Controls { driver: true, ..default() };
    }
    let (stick, rt, lt) = if held == Held::Player { (Vec2::ZERO, 0.0, 0.0) } else { pad.drive(now, pads) };
    let key = |k: KeyCode| if held == Held::None && keys.pressed(k) { 1.0 } else { 0.0 };
    let stop = key(STOP_KEY) > 0.0;
    Controls {
        throttle: if stop { 0.0 } else { rt.max(key(KeyCode::KeyW)).max(hook.0.max(0.0)) },
        brake: if stop { 0.0 } else { lt.max(key(KeyCode::KeyS)).max((-hook.0).max(0.0)) },
        steer: (stick.x + key(KeyCode::KeyD) - key(KeyCode::KeyA) + hook.1).clamp(-1.0, 1.0),
        driver: true,
        stop,
    }
}

/// The hummer's keyboard brake (#826, the product owner's): Space, held (`Controls::stop`). The pad has none of its own (its left
/// trigger is the brake pedal, which reverses at a stop). Space is a menu's accept too (the pause menu, a panel, the objectives),
/// whose press the menu takes; held on after a menu closes it brakes for as long as it is held, which slows the hummer a little
/// (Reloaded's own, unguarded: a brake that stops nothing it shouldn't). Reloaded's own: the game has no keyboard.
const STOP_KEY: KeyCode = KeyCode::Space;

/// The frame's driving: the ride's controls to its hummer (the player's at the wheel; with the player riding in a passenger's seat,
/// #561, the AI driver's, play_vehicle_riders.rs `ai_driver_controls`), which is made drivable at its first push (`Car::new`: its
/// collision made movable, `Arena::movable`, and what stands inside it taken aboard, `Car::board`; refused, with a warning,
/// for a hummer whose collision can't move) and woken by any push; each hummer that isn't resting stepped (`Car::advance`)
/// against the faces round it, and its collision, model and scenery record put where it is (play_moving.rs `move_placed`),
/// and its cargo where it stood in it. One that someone else has moved since it last moved itself (the map editor's move,
/// turn or deletion; a hook) is taken up from there first (`Car::put`), so their move isn't undone; cargo someone else has
/// moved is let go (and met again where it is), and so is cargo that has broken or gone (a broken one's remains, which the
/// arena keeps where it broke, still left out). Nothing under a pause (the frame's time is none), nor with no ride and every
/// hummer at rest. A hummer destroyed (`Car::only_dead`) goes on as its wreck's body (#807, `Car::wreck`: made so here, in the frame of its
/// death, before it is stepped, so it keeps its speed with no frame of the handbrake), stepped until play_vehicle_wreck.rs lets go of it
/// once it rests (`Driving::let_go`), broken or gone as its record may be by then; one broken or taken out is dropped, and so is
/// one under the world's floor (`OUT_OF_WORLD`: fallen out of the level, or deleted by the editor). The hummers still rolling
/// are noted for the use prompt (`ROLLING`). The ride's hummer is righted when Y asked for it (#635: `Righting::take`, `Car::right`; one
/// never driven is made drivable for it first; one with no landing that has room is not, `Righting::refuse`), a hummer destroyed while it is
/// being righted turns on to where it lands before it becomes its wreck's body, the characters a righted hummer lands on are set down
/// beyond it (`vehicle_righting::clear_the_landing`), and what the righting sees of the ride's hummer is kept for the next frame's press and
/// this frame's HUD (`Righting::watch`), with the player at the wheel alone (`vehicles::parks`: the righting is the driver's).
/// BF_VEHICLE_LOG logs each step.
#[allow(clippy::too_many_arguments)]
pub(super) fn drive(mut driving: ResMut<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, mut player: ResMut<Player>, mut pad: ResMut<Pad>,
         keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, blocks: Blocks, map: Res<MapLevel>,
         roots: Roots, mut transforms: Query<&mut Transform>, mut scenery: ResMut<super::scenery::Scenery>,
         mut righting: ResMut<super::vehicle_righting::Righting>, mut landing: Landing) {
    let dt = frame_dt(&time);
    if dt <= 0.0 {
        return;
    }
    let Some(arena) = world::arena() else { return };
    // the ride's hummer (none: nothing to do unless a hummer left by its driver is still rolling)
    let ride = ctl.riding().filter(|v| v.rig.is_some()).cloned();
    // (the righting, #635, is the driver's: offered and asked for only with the player at the wheel, `vehicles::parks`: the controlled
    // character is the body parked in the driver's seat, which one riding in another seat, #561's, is not)
    let at_wheel = ride.is_some() && vehicles::parks(&player);
    if !at_wheel {
        righting.clear();
    }
    if ride.is_none() && driving.cars.iter().all(|c| c.asleep) {
        set_rolling(vec![]);
        return;
    }
    let now = player.sim_time;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    // (a hummer destroyed goes on as its wreck's body, #807: made so here, before it is stepped, and kept, gone as its record becomes when its
    // wreck's model is put in, until play_vehicle_wreck.rs lets go of it, `Driving::let_go`. One destroyed while it is being righted, #635,
    // turns on to where it lands first, so its wreck's body starts as a hummer at rest does and not on an edge where the turn stood. One broken
    // or taken out of the world is driven no more: it stays where it is, as its collision does, `Arena::move_object`)
    let Driving { cars, model, .. } = &mut *driving;
    cars.retain_mut(|c| {
        if c.wrecked() {
            return true;
        }
        let whole = c.whole(&arena);
        let dead = !whole && c.only_dead(&arena);
        let turning = dead && c.flipping();
        if turning && !c.dying && log {
            println!("t {now:.2}: {} is destroyed while it is being righted: its turn plays out to where it lands, and its wreck's body goes on from there",
                     vehicles::name_of(c.name));
        }
        c.dying |= turning;
        if dead && !turning {
            // (the driver its destruction put out this frame, whom its blast spares, #649, and its body too)
            let spares = if super::vehicle_wreck::rides(&ctl, c.object) { ctl.driver() } else { None };
            become_wreck(c, model.as_deref(), spares, now, log);
        } else if !whole && !dead && log {
            println!("t {now:.2}: {} is broken or taken out of the world: it is driven no more", vehicles::name_of(c.name));
        }
        whole || dead
    });
    let hook = drive_hook(driving.hook.get_or_insert_with(|| parse_drive(&std::env::var("BF_TEST_DRIVE").unwrap_or_default())), now);
    // what the driver pushes (nothing of it reaches a flooded hummer's dead engine: play_vehicle_liquid.rs `engine`, #650): the player's
    // pad and the hook with the player at the wheel; with the player riding in another seat after a hand-over (#561), what the AI at the
    // wheel asks (play_vehicle_riders.rs `ai_driver_controls`, #665's hook: for now the handbrake, the hummer held stopped)
    let at_wheel = vehicles::parks(&player);
    let pushed = ride.as_ref().map(|v| super::vehicle_liquid::engine(v.object as u32, if at_wheel {
        controls(&mut pad, now, &keys, &pads, hook, blocks.held())
    } else {
        super::vehicle_riders::ai_driver_controls(v)
    }));
    if let (Some(v), Some(rig), Some(c)) = (&ride, ride.as_ref().and_then(|v| v.rig.clone()), pushed) {
        let object = v.object as u32;
        let known = driving.cars.iter().position(|k| k.object == object);
        if c.asked() {
            match known {
                None => first_drive(&mut driving, v, rig, &arena, map.0.as_ref(), now, log),
                Some(k) if driving.cars[k].asleep => {
                    let car = &mut driving.cars[k];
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
    // (Y asked to right the ride's hummer, offered last frame, #635: made drivable first if it never has been, taken up where another has
    // put it since it last moved itself, and turned upright from there)
    if let (Some(v), Some(rig)) = (&ride, ride.as_ref().and_then(|v| v.rig.clone())) {
        if righting.take() {
            let object = v.object as u32;
            if !driving.cars.iter().any(|k| k.object == object) {
                first_drive(&mut driving, v, rig, &arena, map.0.as_ref(), now, log);
            }
            if let Some(car) = driving.cars.iter_mut().find(|k| k.object == object) {
                if let Some(at) = arena.moving_place(object).filter(|at| *at != car.written) {
                    car.put(at);
                }
                let from = car.place().translation;
                match car.right(&arena, v.hull) {
                    Some(flip) => if log {
                        let moved = if flip.moved() > 0.0 { format!(" (moved {:.2} m across the ground for room)", flip.moved()) } else { String::new() };
                        println!("t {now:.2}: {} is being righted: from {from:.3} to upright at {:.3}{moved}, over {} s", vehicles::name_of(car.name),
                                 flip.landing(), super::vehicle_righting::FLIP_TIME);
                    },
                    None => {
                        righting.refuse();
                        if log {
                            println!("t {now:.2}: {}: no landing within {} m of where it lies has room for it upright: it stays as it is; the message line says \"{}\"",
                                     vehicles::name_of(car.name), super::vehicle_righting::MAX_SHIFT, super::vehicle_righting::NO_ROOM);
                        }
                    }
                }
            }
        }
    }
    let mut gone = vec![];
    for car in driving.cars.iter_mut().filter(|c| !c.asleep) {
        // (moved since it last moved itself, by the map editor or a hook: taken up from there, still, so their move stands)
        if let Some(at) = arena.moving_place(car.object).filter(|at| *at != car.written) {
            car.put(at);
            if log {
                println!("t {now:.2}: {} was moved by another: taken up at {:.3}", vehicles::name_of(car.name), at.w_axis.truncate());
            }
        }
        // (under the world's floor, deleted by the editor or fallen out of the level: driven no more)
        if car.place().translation.y < OUT_OF_WORLD {
            if log {
                println!("t {now:.2}: {} is out of the world at {:.3}: it is driven no more", vehicles::name_of(car.name), car.place().translation);
            }
            gone.push(car.object);
            continue;
        }
        let driven = ride.as_ref().is_some_and(|v| v.object as u32 == car.object);
        let c = if driven { pushed.unwrap_or_default() } else { Controls::default() };
        let (lo, hi) = car.gather(dt);
        let faces = arena.faces_near_except(lo, hi, world::Body::Player, &car.skip);
        let flipping = car.flipping();
        car.advance(dt, c, &faces);
        let root = root_of(&roots, car.object);
        let place = car.place();
        super::moving::move_placed(&arena, car.object, place, root, &mut transforms, &mut scenery);
        car.written = place.compute_matrix();
        if flipping && !car.flipping() {
            if log && car.dying {
                println!("t {now:.2}: {} has landed at {:.3}, destroyed: its wreck's body goes on from there", vehicles::name_of(car.name), place.translation);
            } else if log {
                println!("t {now:.2}: {} is on its wheels again at {:.3}: its physics takes it from here", vehicles::name_of(car.name), place.translation);
            }
            // (who it landed on is set down beyond it, #635)
            if let Some(v) = landing.usables.as_ref().and_then(|u| u.vehicle(car.name)) {
                super::vehicle_righting::clear_the_landing(v, car.written, &mut player, &mut landing.squad, &landing.game.0, now, log);
            }
        }
        // (its cargo where it stood in it: let go once broken or gone, its remains still left out, or once someone else
        // has moved it, met again where they put it)
        let carrier = car.written;
        let (name, skip) = (car.name, &mut car.skip);
        car.cargo.retain_mut(|k| {
            let whole = arena.breakable(k.object as usize).is_none_or(|b| !arena.is_broken(b) && !arena.is_gone(b));
            let mine = arena.moving_place(k.object) == Some(k.written);
            if !mine {
                skip.retain(|&o| o != k.object);
            }
            if !whole || !mine {
                if log {
                    println!("t {now:.2}: {} lets go of object {}: {}", vehicles::name_of(name), k.object, if mine { "it has broken" } else { "moved by another" });
                }
                return false;
            }
            let to = Transform::from_matrix(carrier * k.rel);
            let root = root_of(&roots, k.object);
            super::moving::move_placed(&arena, k.object, to, root, &mut transforms, &mut scenery);
            k.written = to.compute_matrix();
            true
        });
        if log {
            step_log(car, c, now, faces.len());
        }
    }
    driving.cars.retain(|c| !gone.contains(&c.object));
    // (a hummer being righted rolls too: nobody gets into it meanwhile)
    set_rolling(driving.cars.iter().filter(|c| !c.asleep && (c.v.length() >= HOLD_SPEED || c.flipping())).map(|c| c.object).collect());
    // (what the righting sees of the ride's hummer, #635, with the player at the wheel: overturned where it is now, calm, flooded, being
    // righted)
    if let Some(v) = ride.as_ref().filter(|_| at_wheel) {
        let object = v.object as u32;
        let car = driving.cars.iter().find(|k| k.object == object);
        let seen = super::vehicle_righting::Seen { overturned: super::vehicle_righting::overturned(v.place()), calm: car.is_none_or(|k| k.calm()),
                                                   flooded: super::vehicle_liquid::flooded(object), flipping: car.is_some_and(|k| k.flipping()) };
        righting.watch(now, dt, seen, v.name, log);
    }
}

/// Which of the driver's controls are held this frame (`controls`; `Blocks::held`). A held control pushes nothing, and a hummer
/// pushed by nothing coasts to a stop (`COAST`) and then holds, as when the player lets go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Held {
    /// none: the pad, the keys and BF_TEST_DRIVE
    None,
    /// the player's own, the pad and the keys (BF_TEST_LSTICK and BF_TEST_RT with them: they push through the pad, `Pad::drive`),
    /// not BF_TEST_DRIVE (the test tools' free camera, the map editor's flight)
    Player,
    /// all of them, the hook too (a cutscene, the Squad Command menu)
    All,
}

/// What holds the driver's controls (`Held`), as the player's on foot are held (play.rs `read_input`'s cutscene test,
/// play_testtools.rs `gate_input`, the first-person view's `blocked` in play.rs): a cutscene has the world and the Squad Command
/// menu's cursor has the controls (its own), so nothing reaches the hummer; the test tools' free camera (`Tools::freecam`) or the map
/// editor's flight between its modes (`Editor::flying`) has the keys (#680: W / A / S / D flew the free camera and drove the hummer at
/// once, and the pad's stick drove it, though it doesn't fly the camera), so the pad and the keys don't reach the hummer, but
/// BF_TEST_DRIVE does, as the test hooks that act as input drive the character on foot under the free camera (`gate_input`; the
/// recipes that drive the hummer seen from a free camera's top view). The ride's buttons follow the same test (play_vehicles.rs
/// `control`, `Blocks::flying`): E and Space (the get-out and the brake alone since #826; Space was A's get-out before) and Q (Y,
/// VB 10, the righting) are the free camera's up and down.
/// The demo's own: the game has no vehicle to drive, nor these tools.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Blocks<'w> {
    menu: Res<'w, super::squad_menu::SquadMenu>,
    tools: Res<'w, super::testtools::Tools>,
    editor: Res<'w, super::editor::Editor>,
}

impl Blocks<'_> {
    /// Whether the test tools' free camera or the map editor's flight has the keys this frame (`Held::Player`; see `Blocks`).
    pub(super) fn flying(&self) -> bool {
        self.tools.freecam.is_some() || self.editor.flying()
    }

    /// Which of the driver's controls are held this frame (see `Blocks`); a chopper's pilot's too (#562, play_chopper.rs `controls`).
    pub(super) fn held(&self) -> Held {
        if script::in_cutscene() || super::score_board::is_open() || self.menu.up() {
            Held::All
        } else if self.flying() {
            Held::Player
        } else {
            Held::None
        }
    }
}

/// What `drive` reaches beyond the hummers for a righted hummer's landing (#635, `vehicle_righting::clear_the_landing`): the characters it
/// may land on (the controlled one is `drive`'s own `player`), the game's names for the log, and the map's hummers (`Usables::vehicle`: the
/// landed one's hull and its spots round it).
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Landing<'w> {
    squad: ResMut<'w, Squad>,
    game: Res<'w, GameData>,
    usables: Option<Res<'w, super::usables::Usables>>,
}

/// A hummer's first drive (`drive`; its righting's too, #635): its collision made movable (`Arena::movable`; refused, with a warning, for
/// one whose collision can't move, and not asked again: `Driving::refused`, as its model alone would drive off its collision), its car made
/// where it is now (`Car::new`) and what stands inside it taken aboard (`Car::board`), logged under BF_VEHICLE_LOG (`log`).
fn first_drive(driving: &mut Driving, v: &Vehicle, rig: Rig, arena: &world::Arena, level: Option<&Level>, now: f32, log: bool) {
    let object = v.object as u32;
    if driving.refused.contains(&object) {
        return;
    }
    match arena.movable(object, v.rest) {
        Err(why) => {
            warn!("{} can't be driven: its collision can't be made to move ({why:?})", vehicles::name_of(v.name));
            driving.refused.push(object);
        }
        Ok(()) => {
            let mut car = Car::new(v, rig, v.place());
            let inside = level.map(|level| car.board(arena, level, v.hull)).unwrap_or_default();
            if log {
                println!("t {now:.2}: {} is driven: its collision moving; mass {MASS} kg, the centre of mass {:.2} over the ground, \
                          wheels at {:.3?} (radius {:.3}, rolling {:.3}), wheelbase {:.2} m, full lock {:.1} degrees for a {TURN_CIRCLE} m circle; \
                          springs {:.0} N/m (rest length {:.3} m, travel {BUMP} up and {DROOP} down), dampers {:.0} N s/m; {} body balls",
                         vehicles::name_of(v.name), car.com.y, car.axle, car.radius, car.rolling, car.wheelbase, car.lock.to_degrees(), spring(),
                         rest_length(), damper(), car.points.len());
                if !inside.is_empty() {
                    let carried: Vec<String> = car.cargo.iter().map(|c| format!("{} at {:.2}", c.object, c.rel.w_axis.truncate())).collect();
                    println!("t {now:.2}: {} has {} objects inside it {inside:?}: carries {} ({}), the rest left out of its contacts", vehicles::name_of(v.name),
                             inside.len(), car.cargo.len(), carried.join(", "));
                }
            }
            driving.cars.push(car);
        }
    }
}

/// BF_VEHICLE_LOG's line for a frame of hummer `car` driven with `c` at sim time `now` (`faces` gathered round it): where its
/// origin is, its heading (degrees, the player's yaw convention), its speed (along its front, and all of it), its turn, the
/// steering, the pedals, each wheel's contact (on: how far its spring is pressed and the ground's material; off), the
/// body's contacts, the slope's pull along its front (`Car::slope`) and what the pedals make of it there (`pedal`: the
/// engine's pull or the brakes' force, in N, or the hold), with how many times as hard a wading hummer pulls over a crest and
/// what the water holds of its run-up ((m/s)^2, #1021); and its coming to rest (where, its heading, and since #635 how far it
/// is tilted).
/// A wreck's body's line (#807) has where it is, its heading and tilt, its speed, its spin and its body's contacts.
fn step_log(car: &Car, c: Controls, now: f32, faces: usize) {
    let place = car.place();
    let front = place.rotation * Vec3::NEG_Z;
    // (how far its up leans from the world's, #635: past 45 degrees it is overturned, play_vehicle_righting.rs)
    let tilt = (place.rotation * Vec3::Y).y.clamp(-1.0, 1.0).acos().to_degrees();
    if car.wrecked() {
        println!("t {now:.2}: {}'s wreck at {:.3} heading {:.2}, tilted {tilt:.1} degrees, speed {:.2} m/s, turning {:.2} rad/s; body {} contacts, {faces} faces",
                 vehicles::name_of(car.name), place.translation, (-front.x).atan2(-front.z).to_degrees(), car.v.length(), car.w.length(), car.touching);
        if car.asleep {
            println!("t {now:.2}: {}'s wreck comes to rest at {:.3} heading {:.2}, tilted {tilt:.1} degrees", vehicles::name_of(car.name), place.translation,
                     (-front.x).atan2(-front.z).to_degrees());
        }
        return;
    }
    let wheels: Vec<String> = car.wheels.iter().zip(WHEELS).map(|(w, name)| match w.touch {
        Some(t) => format!("{name} on {:.3} m mat {}", t.compression, t.material),
        None => format!("{name} off"),
    }).collect();
    let slope = car.slope();
    let push = pedal(c, car.speed(), slope);
    // (what the water holds of a wading hummer's run-up, #1021: in the pull's note while the engine pulls harder for it, else on
    // its own)
    let harder = car.pull != 1.0 && matches!(push, Pedal::Drive(_));
    let pedals = match push {
        Pedal::Drive(f) if harder => format!("pull {:.0} N ({:.0}x, the water held {:.0} (m/s)^2 of its run-up)", f * car.pull, car.pull, car.run_up.held),
        Pedal::Drive(f) => format!("pull {f:.0} N"),
        Pedal::Brake(f) => format!("brakes {f:.0} N"),
        Pedal::Hold => "hold".to_string(),
    };
    let held = if !harder && car.run_up.held > 0.0 { format!(", {:.0} (m/s)^2 held by the water", car.run_up.held) } else { String::new() };
    println!("t {now:.2}: {} at {:.3} heading {:.2}, speed {:.2} m/s ({:.2} all), turning {:.1} deg/s, steer {:.1} deg; throttle {:.2} brake {:.2} steer {:.2}{}{}; {}; body {} contacts, {faces} faces;               slope {slope:.2} m/s^2, {pedals}{held}",
             vehicles::name_of(car.name), place.translation, (-front.x).atan2(-front.z).to_degrees(), car.speed(), car.v.length(),
             car.w.dot(place.rotation * Vec3::Y).to_degrees(), car.steer.to_degrees(), c.throttle, c.brake, c.steer, if c.stop { " Space (the brake alone)" } else { "" },
             if c.driver { "" } else { " (nobody driving)" },
             wheels.join(", "), car.touching);
    if car.asleep {
        println!("t {now:.2}: {} comes to rest at {:.3} heading {:.2}, tilted {tilt:.1} degrees", vehicles::name_of(car.name), place.translation,
                 (-front.x).atan2(-front.z).to_degrees());
    }
}

/// The drawn wheels and axles: at a hummer's first drive its model's wheel parts (each drawn part of its root whose every
/// vertex is in a tyre's box, `Rig::wheel_of`: the tyres, the rims and the discs behind them) are hidden and cut into four,
/// one a wheel (each triangle the wheel's its middle is in), each on a node of its own under the root at its axle
/// (`WheelNode`); its axle part (every vertex in the axles' box, `Rig::in_axles`) is cut the same into four halves, one a
/// wheel's side of its pair (`Rig::half_axle_of`), each on a node at its pivot, and what lies between the pairs is kept where
/// it was. Each frame after, the nodes are put where `Car::wheel_pose` and `Car::axle_pose` have them. A root made again (the
/// map editor's) is cut again; a hummer driven again on the same root isn't (`Driving::drawn`). A cut piece takes its part's
/// material and, where the map editor's light switch drew the part by another (#705, play_editor_indoor.rs `OwnLook`), the part's
/// own, so it goes back to it with the rest when the hummer is switched back to as its level.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn pose_wheels(mut commands: Commands, mut driving: ResMut<Driving>, roots: Roots<&Children>,
               parts: Query<(&Mesh3d, &Transform, Option<&MeshMaterial3d<LevelMaterial>>, Option<&super::editor_indoor::OwnLook>), Without<WheelNode>>,
               mut meshes: ResMut<Assets<Mesh>>, mut vis: Query<&mut Visibility>, mut nodes: Query<(&WheelNode, &mut Transform)>) {
    let Driving { cars, drawn, .. } = &mut *driving;
    // (not a wreck's body's, #807: it has no wheels, and the hummer's model it may still be drawn in goes at its swap for the wreck's,
    // play_vehicle_wreck.rs: one never driven is drawn as the model has it, one driven keeps the wheels it was cut into, posed as they stopped)
    for car in cars.iter().filter(|c| !c.wrecked()) {
        let Some((root, _, _, children)) = roots.iter().find(|(_, l, p, _)| draws(*l, *p, car.object)) else { continue };
        if drawn.contains(&(car.object, root)) {
            continue;
        }
        drawn.retain(|d| d.0 != car.object);
        drawn.push((car.object, root));
        let (wheels, halves) = (spawn_nodes(&mut commands, car, root, false), spawn_nodes(&mut commands, car, root, true));
        let (mut cut, mut axles) = (0, 0);
        for child in children.iter() {
            let Ok((mesh, at, material, own)) = parts.get(child) else { continue };
            let Some(m) = meshes.get(&mesh.0).cloned() else { continue };
            let Some(VertexAttributeValues::Float32x3(positions)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
            let place = at.compute_matrix();
            let placed: Vec<Vec3> = positions.iter().map(|p| place.transform_point3(Vec3::from(*p))).collect();
            let wheel = !placed.is_empty() && placed.iter().all(|p| car.rig.wheel_of(*p).is_some());
            let axle = !wheel && !placed.is_empty() && placed.iter().all(|p| car.rig.in_axles(*p));
            if !wheel && !axle {
                continue;
            }
            let Some(indices) = m.indices().map(|i| i.iter().map(|i| i as u32).collect::<Vec<u32>>()) else { continue };
            // (a triangle's owner by its middle: a wheel, a half-axle, or none, which stays where it was)
            let owner = |t: &[u32]| {
                let middle = (placed[t[0] as usize] + placed[t[1] as usize] + placed[t[2] as usize]) / 3.0;
                if wheel { car.rig.wheel_of(middle) } else { car.rig.half_axle_of(middle) }
            };
            // (the part's own vertices, only the triangles given, placed under `under` as it was on the root)
            let mut take = |tris: Vec<u32>, under: Entity, local: Mat4| {
                let mut part = m.clone();
                part.insert_indices(Indices::U32(tris));
                let e = commands.spawn((Mesh3d(meshes.add(part)), Transform::from_matrix(local), NotShadowCaster, ChildOf(under))).id();
                if let Some(mat) = material {
                    commands.entity(e).insert(mat.clone());
                }
                if let Some(own) = own {
                    commands.entity(e).insert(own.clone());
                }
            };
            for i in 0..4 {
                let mine: Vec<u32> = indices.chunks_exact(3).filter(|t| owner(t) == Some(i)).flatten().copied().collect();
                if !mine.is_empty() {
                    let (node, pivot) = if wheel { (wheels[i], car.rig.axle[i]) } else { (halves[i], car.axle_pivot(i)) };
                    take(mine, node, Mat4::from_translation(-pivot) * place);
                }
            }
            let rest: Vec<u32> = indices.chunks_exact(3).filter(|t| owner(t).is_none()).flatten().copied().collect();
            if !rest.is_empty() {
                take(rest, root, place);
            }
            if let Ok(mut v) = vis.get_mut(child) {
                *v = Visibility::Hidden;
            }
            if wheel {
                cut += 1;
            } else {
                axles += 1;
            }
        }
        if std::env::var("BF_VEHICLE_LOG").is_ok() {
            println!("{}: its drawn wheels cut from {cut} of its model's parts, its axles from {axles}", vehicles::name_of(car.name));
        }
    }
    for (node, mut tr) in &mut nodes {
        if let Some(car) = cars.iter().find(|c| c.object == node.object) {
            let want = if node.axle { car.axle_pose(node.wheel) } else { car.wheel_pose(node.wheel) };
            if *tr != want {
                *tr = want;
            }
        }
    }
}

/// Four nodes under hummer `car`'s model root `root` for its drawn wheels (`axle` false) or its half-axles (true), each
/// where it is now (`pose_wheels`).
fn spawn_nodes(commands: &mut Commands, car: &Car, root: Entity, axle: bool) -> [Entity; 4] {
    std::array::from_fn(|i| {
        let (pose, name) = if axle { (car.axle_pose(i), "half-axle") } else { (car.wheel_pose(i), "wheel") };
        commands.spawn((WheelNode { object: car.object, wheel: i, axle }, pose, Visibility::default(), Name::new(format!("{name} {}", WHEELS[i])),
                        ChildOf(root))).id()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real hummer's wheels as `Rig::of` measures them on sdm_e10's `fv_hummer_0` (BF_PART_DUMP=f624d98a's clusters).
    fn rig() -> Rig {
        Rig { axle: [Vec3::new(-1.45, 0.575, -2.145), Vec3::new(1.465, 0.575, -2.145), Vec3::new(-1.45, 0.575, 2.005), Vec3::new(1.475, 0.575, 2.005)],
              tyre: [(Vec3::new(-1.73, 0.0, -2.79), Vec3::new(-1.17, 1.21, -1.5)), (Vec3::new(1.18, 0.0, -2.79), Vec3::new(1.75, 1.21, -1.5)),
                     (Vec3::new(-1.73, 0.0, 1.36), Vec3::new(-1.17, 1.21, 2.65)), (Vec3::new(1.2, 0.0, 1.36), Vec3::new(1.76, 1.21, 2.65))],
              radius: 0.575, rolling: 0.645, axles: Some((Vec3::new(-1.17, 0.24, -2.49), Vec3::new(1.17, 0.94, 2.35))) }
    }

    /// The real hummer (play_vehicles.rs's tests' hull) with `rig`, placed at `place`.
    fn car(place: Mat4) -> Car {
        let v = Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: 7, rest: place,
                          hull: Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) },
                          drawn: Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) }, solid: [].into(), door_z: -0.42, rig: Some(rig()), wreck: None };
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

    /// Ground that runs toward -z, 1 km across: flat at height 0 to z = `from`, then each of `pieces` (its length along the ground
    /// in m, its rise in degrees) one after the other, then flat.
    fn profile(from: f32, pieces: &[(f32, f32)]) -> Vec<Face> {
        let mut at = vec![(500.0f32, 0.0f32), (from, 0.0)];
        for &(long, deg) in pieces {
            let (z, y) = at[at.len() - 1];
            at.push((z - long * deg.to_radians().cos(), y + long * deg.to_radians().sin()));
        }
        at.push((-500.0, at[at.len() - 1].1));
        at.windows(2)
            .flat_map(|p| {
                let (a, b) = (Vec3::new(-500.0, p[0].1, p[0].0), Vec3::new(500.0, p[0].1, p[0].0));
                let (c, d) = (Vec3::new(500.0, p[1].1, p[1].0), Vec3::new(-500.0, p[1].1, p[1].0));
                [face(a, b, d), face(b, c, d)]
            })
            .collect()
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

    /// The most the tyres' work reads over `seconds` of `c` at 15 fps, once the hummer has gone `from` m/s (`Squeal`): (the turn's
    /// share of the grip's cornering, the share of its grip a wheel used along its heading under the brakes). What the invented tyre
    /// noise (play_vehicle_sound.rs `SIDE_FROM`, `BRAKE_FROM`) is set against, measured on flat ground.
    fn grip_used(k: &mut Car, seconds: f32, c: Controls, from: f32) -> (f32, f32) {
        let (mut side, mut brake) = (0.0f32, 0.0f32);
        let dt = 1.0 / 15.0;
        for _ in 0..(seconds / dt).round() as usize {
            k.asleep = false;
            k.advance(dt, c, &flat());
            if k.v.length() >= from {
                side = side.max(k.squeal.side);
                brake = brake.max(k.squeal.brake);
            }
        }
        (side, brake)
    }

    /// The tyres' work, as the sound reads it (`Squeal`, measured on this hummer's tuning, flat ground, 15 fps): rolling straight
    /// and coasting read nothing; a full brake from the top speed uses 0.43 of the grip along its heading, a half brake 0.21, the
    /// handbrake with nobody driving at speed all of it; a full lock at the top speed reads 0.64 across (a turn's speed x yaw rate
    /// against the grip's cornering), three quarters of a lock 0.48, half a lock 0.32; a full lock at 12 m/s reads 0.50, at 8 m/s 0.32.
    #[test]
    fn the_tyres_work_hard_in_a_hard_turn_and_a_hard_stop() {
        let at_top = || {
            let mut k = car(Mat4::IDENTITY);
            run(&mut k, 8.0, gas(1.0), &flat(), |_, _, _| {});
            k
        };
        let lock = |k: &mut Car, throttle: f32, steer: f32| grip_used(k, 3.0, Controls { throttle, steer, driver: true, ..default() }, 3.0).0;
        let (side, brake) = grip_used(&mut at_top(), 4.0, gas(1.0), 3.0);
        assert!(side < 0.01 && brake == 0.0, "straight at full throttle: {side:.2} across, {brake:.2} along");
        let (side, brake) = grip_used(&mut at_top(), 3.0, Controls { driver: true, ..default() }, 3.0);
        assert!(side < 0.01 && brake == 0.0, "coasting: {side:.2} across, {brake:.2} along");
        let (side, brake) = grip_used(&mut at_top(), 1.5, Controls { brake: 1.0, driver: true, ..default() }, 3.0);
        assert!(side < 0.01 && (0.38..0.5).contains(&brake), "a full brake from the top speed: {side:.2} across, {brake:.2} along");
        let (_, brake) = grip_used(&mut at_top(), 1.5, Controls { brake: 0.5, driver: true, ..default() }, 3.0);
        assert!((0.15..0.3).contains(&brake), "a half brake from the top speed: {brake:.2} along");
        let full = lock(&mut at_top(), 1.0, 1.0);
        assert!((0.58..0.7).contains(&full), "a full lock at the top speed: {full:.2} across");
        let three_quarters = lock(&mut at_top(), 1.0, 0.75);
        assert!((0.43..0.55).contains(&three_quarters), "three quarters of a lock at the top speed: {three_quarters:.2} across");
        let half = lock(&mut at_top(), 1.0, 0.5);
        assert!((0.27..0.38).contains(&half), "half a lock at the top speed: {half:.2} across");
        let mut k = car(Mat4::IDENTITY);
        run(&mut k, 3.0, gas(0.8), &flat(), |_, _, _| {});
        let at_12 = lock(&mut k, 0.8, 1.0);
        assert!((0.43..0.57).contains(&at_12), "a full lock at 12 m/s: {at_12:.2} across");
        let mut k = car(Mat4::IDENTITY);
        run(&mut k, 3.0, gas(0.55), &flat(), |_, _, _| {});
        let at_8 = lock(&mut k, 0.55, 1.0);
        assert!((0.25..0.38).contains(&at_8), "a full lock at 8 m/s: {at_8:.2} across");
        let (_, brake) = grip_used(&mut at_top(), 1.0, Controls::default(), 3.0);
        assert!(brake >= 0.99, "the handbrake at speed: {brake:.2} along");
    }

    /// A hummer dropped on flat ground makes its tyres' impact as each wheel finds the ground: at its fall's speed along the
    /// ground's normal, on the ground's material, where the ground is; one standing or rolling on flat ground makes none, nor does
    /// a gentle bump. A hummer driven into a wall makes the body's impact, at the speed it closes on the wall at.
    #[test]
    fn the_impacts_are_found_where_the_speeds_are() {
        // (dropped from 0.8 m: the tyres meet the ground after about 0.55 m of it, the 0.8 less 0.25, at sqrt(2 x 18 m/s^2 x 0.55 m)
        // = 4.45 m/s)
        let mut k = car(Mat4::from_translation(Vec3::Y * 0.8));
        let mut heard = vec![];
        for _ in 0..15 {
            k.asleep = false;
            k.advance(1.0 / 15.0, Controls { driver: true, ..default() }, &flat());
            heard.extend(std::mem::take(&mut k.knocks));
        }
        let tyre = heard.iter().find(|n| n.tyre).expect("a tyre's impact");
        assert!((tyre.speed - (2.0 * GRAVITY * (0.8 - 0.25)).sqrt()).abs() < 1.0, "{} m/s", tyre.speed);
        assert_eq!(tyre.material, 5);
        assert!(tyre.at.y.abs() < 0.05 && tyre.at.x.abs() < 3.0, "{}", tyre.at);
        // (standing, and driving along flat ground: no impact)
        let mut k = car(Mat4::IDENTITY);
        let mut still = vec![];
        for _ in 0..60 {
            k.asleep = false;
            k.advance(1.0 / 15.0, gas(1.0), &flat());
            still.extend(std::mem::take(&mut k.knocks));
        }
        assert!(still.is_empty(), "{still:?}");
        // (a wall across its way, 40 m ahead: it closes on it at the top speed's 15 m/s minus what the wall's balls take at once)
        let wall = vec![face(Vec3::new(-50.0, 0.0, -40.0), Vec3::new(50.0, 0.0, -40.0), Vec3::new(50.0, 10.0, -40.0)),
                        face(Vec3::new(-50.0, 0.0, -40.0), Vec3::new(50.0, 10.0, -40.0), Vec3::new(-50.0, 10.0, -40.0))];
        let mut faces = flat();
        faces.extend(wall.into_iter().map(|f| Face { material: 7, ..f }));
        let mut k = car(Mat4::IDENTITY);
        let mut hits = vec![];
        for _ in 0..(8 * 15) {
            k.asleep = false;
            k.advance(1.0 / 15.0, gas(1.0), &faces);
            hits.extend(std::mem::take(&mut k.knocks).into_iter().filter(|n| !n.tyre));
        }
        assert!(!hits.is_empty(), "no impact with the wall");
        let first = hits[0];
        assert_eq!(first.material, 7);
        assert!(first.speed > 10.0 && first.speed < 16.0, "{} m/s", first.speed);
        assert!((first.at.z + 40.0).abs() < 0.5, "{}", first.at);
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
        let r = Rig::of(&tyres, &rims, &[Vec3::new(-1.17, 0.24, -2.49), Vec3::new(1.17, 0.94, 2.35)]).expect("four wheels");
        for k in 0..4 {
            assert!((r.axle[k] - rig().axle[k]).length() < 0.01, "{k}: {} {}", r.axle[k], rig().axle[k]);
        }
        assert!((r.radius - 0.575).abs() < 1e-3 && (r.rolling - 0.645).abs() < 1e-3, "{} {}", r.radius, r.rolling);
        // (a model with a quarter empty has no rig)
        assert!(Rig::of(&tyres[..9], &rims, &[]).is_none());
        // (a vertex of the disc behind the front left rim, 0.01 m inside the tyre's inner face, is that wheel's; the body's isn't)
        assert_eq!(r.wheel_of(Vec3::new(-1.16, 0.6, -2.1)), Some(0));
        assert_eq!(r.wheel_of(Vec3::new(-0.87, 1.0, -2.1)), None);
        // (the axles: their box, and each half on its wheel's side of its pair, along its tyre; the shaft between the pairs is
        // the body's)
        assert_eq!(r.axles, rig().axles);
        assert!(r.in_axles(Vec3::new(0.0, 0.6, 0.0)) && !r.in_axles(Vec3::new(0.0, 1.2, 0.0)));
        assert_eq!(r.half_axle_of(Vec3::new(-0.5, 0.6, -2.1)), Some(0));
        assert_eq!(r.half_axle_of(Vec3::new(0.5, 0.6, -2.1)), Some(1));
        assert_eq!(r.half_axle_of(Vec3::new(-0.5, 0.6, 2.0)), Some(2));
        assert_eq!(r.half_axle_of(Vec3::new(0.5, 0.6, 2.0)), Some(3));
        assert_eq!(r.half_axle_of(Vec3::new(0.0, 0.6, 0.0)), None);
        assert!(Rig::of(&tyres, &rims, &[]).unwrap().axles.is_none());
    }

    /// The drawn axle halves: a wheel raised by the suspension turns its half about its pair's middle so the half's outer end
    /// rises with it; one where the model has it stays.
    #[test]
    fn the_half_axles_follow_their_wheels() {
        let mut k = car(Mat4::IDENTITY);
        assert_eq!(k.axle_pose(0).rotation, Quat::IDENTITY);
        k.wheels[0].extension = BUMP - 0.1;
        let pose = k.axle_pose(0);
        let end = pose.transform_point(k.rig.axle[0] - k.axle_pivot(0));
        assert!((end.y - (k.rig.axle[0].y + 0.1)).abs() < 0.01 && (end.x - k.rig.axle[0].x).abs() < 0.01, "{end} {}", k.rig.axle[0]);
        assert!((k.wheel_pose(0).translation.y - (k.rig.axle[0].y + 0.1)).abs() < 1e-4);
        // (the other wheel's half on that pair stays)
        assert_eq!(k.axle_pose(1).rotation, Quat::IDENTITY);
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

    /// The real hummer's hull (play_vehicles.rs's tests' `LO`..`HI`).
    const HULL: Hull = Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };

    /// A hummer turned `deg` about its length through its hull's middle and set down with its lowest corner 2 cm over the flat ground
    /// (BF_TEST_VEHICLE_ROLL's turn, play_vehicle_wreck.rs `rolled`), left to settle there for 3 s.
    fn overturned(deg: f32) -> Car {
        let middle = (HULL.lo + HULL.hi) * 0.5;
        let turned = Mat4::from_translation(middle) * Mat4::from_rotation_z(deg.to_radians()) * Mat4::from_translation(-middle);
        let low = HULL.corners().iter().map(|c| turned.transform_point3(*c).y).fold(f32::MAX, f32::min);
        let mut k = car(Mat4::from_translation(Vec3::Y * (0.02 - low)) * turned);
        run(&mut k, 3.0, Controls { driver: true, ..default() }, &flat(), |_, _, _| {});
        k
    }

    /// An overturned hummer righted (#635, `Car::right`), on its side and on its roof: it lies there calm and overturned; the righting turns
    /// it alone for its time (`vehicle_righting::FLIP_TIME`), still all the while, whatever the throttle; then its physics lets it down onto
    /// its wheels at its model's height, its heading as it was, and it drives off.
    #[test]
    fn an_overturned_hummer_is_righted_and_drives_off() {
        for deg in [90.0f32, 180.0] {
            let mut k = overturned(deg);
            let lay = k.place();
            assert!(super::super::vehicle_righting::overturned(lay.compute_matrix()) && k.calm(), "{deg}: lies overturned and calm: {lay:?}");
            let to = k.right_among(&flat(), HULL).expect("room on open ground").landing();
            assert!(k.flipping() && !k.asleep && (to.y - 0.05).abs() < 1e-3, "{deg}: lands 5 cm over its wheels' ground: {to}");
            let dt = 1.0 / 15.0;
            let mut t = 0.0;
            while k.flipping() {
                k.advance(dt, gas(1.0), &flat());
                t += dt;
                assert!(k.v == Vec3::ZERO && k.w == Vec3::ZERO && t < 2.0, "{deg}: turned, not driven");
            }
            assert!((t - super::super::vehicle_righting::FLIP_TIME).abs() < dt, "{deg}: {t}");
            run(&mut k, 2.0, Controls { driver: true, ..default() }, &flat(), |_, _, _| {});
            let at = k.place();
            let front = at.rotation * Vec3::NEG_Z;
            assert!((at.rotation * Vec3::Y).y > 0.999 && at.translation.y.abs() < 0.01, "{deg}: on its wheels: {at:?}");
            assert!(front.z < -0.999, "{deg}: its heading kept: {front}");
            let mut speed = 0.0;
            run(&mut k, 2.0, gas(1.0), &flat(), |_, _, v| speed = v);
            assert!(speed > 3.0, "{deg}: drives off: {speed}");
        }
    }

    /// A righting under way is dropped when someone else moves the hummer (`Car::put`: the map editor's move, a hook): their move stands.
    #[test]
    fn a_move_by_another_drops_the_righting() {
        let mut k = overturned(90.0);
        k.right_among(&flat(), HULL).expect("room");
        k.advance(1.0 / 15.0, Controls::default(), &flat());
        k.put(Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)));
        assert!(!k.flipping() && (k.place().translation - Vec3::new(5.0, 0.0, 0.0)).length() < 1e-4);
    }

    /// A box's faces (outward, one-sided), `lo`..`hi`, as a level's crate or wall block has them.
    fn block(lo: Vec3, hi: Vec3) -> Vec<Face> {
        let c = |i: usize| Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
        // (each side as two triangles, wound so the normal points out)
        let quads = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
        let tri = |a: Vec3, b: Vec3, d: Vec3| Face { v: [a, b, d], n: (b - a).cross(d - a).normalize(), two_sided: false, blocker: false, material: 5 };
        quads.iter().flat_map(|q| [tri(c(q[0]), c(q[1]), c(q[2])), tri(c(q[0]), c(q[2]), c(q[3]))]).collect()
    }

    /// A hummer on its side 0.3 m from a wall 3.2 m tall (the review of #635: it was set down on the wall's top and fell off it) is righted
    /// beside the wall on the ground: the wall's top is over where its wheels' ground is looked for from, and its upright body, wider than it
    /// lay, is moved away from the wall until it has room. In a gap narrower than the upright hummer it isn't righted at all.
    #[test]
    fn a_hummer_by_a_wall_is_righted_beside_it_not_on_it() {
        let mut k = overturned(90.0);
        let lay = k.place().compute_matrix();
        let side = HULL.corners().iter().map(|c| lay.transform_point3(*c).x).fold(f32::MIN, f32::max);
        let mut faces = flat();
        faces.extend(block(Vec3::new(side + 0.3, 0.0, -6.0), Vec3::new(side + 1.3, 3.2, 6.0)));
        let flip = k.right_among(&faces, HULL).expect("room beside the wall");
        let to = flip.landing();
        assert!((to.y - 0.05).abs() < 1e-3, "on the ground, not the wall's top: {to}");
        let reach = HULL.corners().iter().map(|c| (to + *c).x).fold(f32::MIN, f32::max);
        assert!(reach <= side + 0.3 + ROOM_SLACK + 1e-3 && reach > side + 0.3 - 0.15, "beside the wall: reaches {reach}, the wall at {}", side + 0.3);
        assert!(flip.moved() > 0.15 && flip.moved() < 0.45, "moved {}", flip.moved());
        // (a wall on each side, 3 m apart: the hummer, 3.45 m wide upright, has no room within a metre)
        let mut k = overturned(90.0);
        let mut faces = flat();
        faces.extend(block(Vec3::new(side + 0.1, 0.0, -6.0), Vec3::new(side + 1.1, 3.2, 6.0)));
        faces.extend(block(Vec3::new(side + 0.1 - 4.0, 0.0, -6.0), Vec3::new(side + 0.1 - 3.0, 3.2, 6.0)));
        assert!(k.right_among(&faces, HULL).is_none() && !k.flipping(), "no room: it lies as it was");
    }

    /// The box test the landing's room takes (`box_meets`): a triangle through the box meets it, one beside it doesn't, and one that only
    /// the edges' axes part from it (beside a corner, its plane and the box's three axes all overlapping) doesn't either.
    #[test]
    fn the_box_test_takes_all_thirteen_axes() {
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let half = Vec3::ONE;
        let n = |v: &[Vec3; 3]| (v[1] - v[0]).cross(v[2] - v[0]).normalize();
        let through = [Vec3::new(-3.0, 0.0, -3.0), Vec3::new(3.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 3.0)];
        assert!(box_meets(Vec3::ZERO, axes, half, &through, n(&through)));
        let beside = [Vec3::new(1.5, -3.0, -3.0), Vec3::new(1.5, 3.0, -3.0), Vec3::new(1.5, 0.0, 3.0)];
        assert!(!box_meets(Vec3::ZERO, axes, half, &beside, n(&beside)));
        // (a triangle by the box's edge at x = y = 1, its near edge on the line x + y = 2.5 and its far corner leaning away: within the reach of
        // the box's three axes and of its own normal, parted only along z x its near edge)
        let corner = [Vec3::new(2.5, 0.0, 0.0), Vec3::new(0.0, 2.5, 0.0), Vec3::new(2.25, 2.25, 3.0)];
        assert!(!clear_of(Vec3::ZERO, axes, half, &corner, n(&corner)), "the four axes alone don't part them");
        assert!(!box_meets(Vec3::ZERO, axes, half, &corner, n(&corner)));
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

    /// Space (#826, `Controls::stop`) at the top speed stops the hummer within the brake pedal's distance and time (about 15 m and
    /// 2 s, `BRAKE`), and held on it keeps it there: no reverse, where the brake pedal held past a stop reverses
    /// (`the_brake_at_a_stop_reverses`); with the throttle held as well the brake wins.
    #[test]
    fn space_stops_the_hummer_and_holds_it() {
        for throttle in [0.0, 1.0] {
            let mut k = car(Mat4::IDENTITY);
            run(&mut k, 10.0, gas(1.0), &flat(), |_, _, _| {});
            let (from, start) = (k.place().translation, k.speed());
            let space = Controls { throttle, driver: true, stop: true, ..default() };
            let (dt, mut t) = (1.0 / 15.0, 0.0);
            while k.speed() > 0.05 && t < 10.0 {
                k.advance(dt, space, &flat());
                t += dt;
            }
            let d = k.place().translation.distance(from);
            assert!((d - 15.0).abs() < 1.5 && (t - 2.0).abs() < 0.3, "throttle {throttle}, from {start:.2} m/s: {d:.2} m in {t:.2} s");
            // (held on 5 s: the body rocks back on its springs as the stop's pitch settles, a few centimetres a second, and no more; a
            // reverse would run to `REVERSE_SPEED`, 5 m/s)
            let rest = k.place().translation;
            let mut slowest = 0.0f32;
            run(&mut k, 5.0, space, &flat(), |_, _, v| slowest = slowest.min(v));
            assert!(slowest > -0.2, "throttle {throttle}: backed up at {slowest:.3} m/s");
            assert!(k.speed().abs() < 0.01, "throttle {throttle}: still at {:.3} m/s after 5 s", k.speed());
            assert!(k.place().translation.distance(rest) < 0.05, "throttle {throttle}: {rest} -> {}", k.place().translation);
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

    /// Backed up a 25 degree slope from a stop, facing down it, the brake at a full press reverses it up it (the guess
    /// `REVERSE_LAUNCH`), and facing down a 30 degree one it holds it.
    #[test]
    fn reverse_climbs_25_degrees() {
        let a = 25f32.to_radians();
        let down = Quat::from_rotation_x(a) * Quat::from_rotation_y(std::f32::consts::PI);
        let mut k = car(Mat4::from_rotation_translation(down, Vec3::new(0.0, 100.0 * a.tan(), -100.0)));
        let slope = plane(25.0);
        let start = k.place().translation;
        run(&mut k, 6.0, Controls { brake: 1.0, driver: true, ..default() }, &slope, |_, _, _| {});
        let up = k.place().translation;
        assert!(start.z - up.z > 8.0 && up.y > start.y + 3.0, "{start} -> {up} at {:.2} m/s", k.speed());
        assert!(k.speed() < -3.0, "{}", k.speed());

        let a = 30f32.to_radians();
        let down = Quat::from_rotation_x(a) * Quat::from_rotation_y(std::f32::consts::PI);
        let mut k = car(Mat4::from_rotation_translation(down, Vec3::new(0.0, 100.0 * a.tan(), -100.0)));
        let start = k.place().translation;
        run(&mut k, 3.0, Controls { brake: 1.0, driver: true, ..default() }, &plane(30.0), |_, _, _| {});
        assert!(k.place().translation.distance(start) < 0.05, "{start} -> {}", k.place().translation);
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

    /// A frame of `dt` s of a car in a liquid whose surface is level at `surface` m, against the faces of `ground` round it: the drive's
    /// step (`drive_frame`), then the liquid's drag (`drag_frame`).
    fn wade_frame(car: &mut Car, dt: f32, c: Controls, ground: &[Face], surface: f32) {
        drive_frame(car, dt, c, ground);
        drag_frame(car, dt, surface);
    }

    /// The drive's step of `wade_frame`: against the faces of `ground` round the car (`Car::gather`, as `drive` gathers them).
    fn drive_frame(car: &mut Car, dt: f32, c: Controls, ground: &[Face]) {
        let (lo, hi) = car.gather(dt);
        let meets = |f: &&Face| f.v[0].min(f.v[1]).min(f.v[2]).cmple(hi).all() && f.v[0].max(f.v[1]).max(f.v[2]).cmpge(lo).all();
        let faces: Vec<Face> = ground.iter().filter(meets).copied().collect();
        if !car.asleep || c.asked() {
            car.asleep = false;
            car.advance(dt, c, &faces);
        }
    }

    /// The liquid's drag of `wade_frame`, taken from the speed after the drive's step as play_vehicle_liquid.rs `flood` takes it from a
    /// wading hummer's (#1003, `Car::wade`): its hubs under (none: nothing), their depth (`hub_drag`), the slope it climbs (`climb_share`)
    /// and `wade_drag`.
    fn drag_frame(car: &mut Car, dt: f32, surface: f32) {
        use super::super::vehicle_liquid::{climb_share, hub_drag, top_over_hubs, wade_drag};
        let (place, axle) = (car.place().compute_matrix(), rig().axle);
        let under: Vec<f32> = axle.iter().map(|&a| place.transform_point3(a).y).filter(|&y| y < surface).collect();
        if under.is_empty() {
            return;
        }
        let strength = under.iter().map(|y| hub_drag(surface - y, top_over_hubs(&axle))).sum::<f32>() / 4.0;
        car.wade(wade_drag(car.v.length(), strength * climb_share(car.climb()), dt));
    }

    /// `seconds` of `wade_frame` at 15 fps.
    fn wade(car: &mut Car, seconds: f32, c: Controls, ground: &[Face], surface: f32) {
        for _ in 0..(seconds * 15.0).round() as usize {
            wade_frame(car, 1.0 / 15.0, c, ground, surface);
        }
    }

    /// The product owner's rule of 2026-12-25 (#1003): a wading hummer's engine always pushes it on. Flat out on level ground it settles at a
    /// speed lower the deeper the water, never a stop (15 m/s dry, about 8 with the surface at the hubs, about 3.5 at the top of its hull).
    #[test]
    fn a_wading_hummer_drives_on_slower_the_deeper_it_is() {
        let speed = |surface: f32| {
            let mut k = car(Mat4::IDENTITY);
            wade(&mut k, 15.0, gas(1.0), &flat(), surface);
            k.speed()
        };
        // (dry, then the surface at the hubs, at 0.9 m, the bonnet, the windows and the top of the hull)
        let steady: Vec<f32> = [0.0, 0.6, 0.9, 1.5, 1.9, 2.4].iter().map(|&s| speed(s)).collect();
        assert!(steady[0] > 14.0 && steady.windows(2).all(|w| w[0] > w[1] + 0.2) && steady[5] > 2.5, "{steady:?}");
        assert!((6.0..9.0).contains(&steady[1]) && (3.6..4.8).contains(&steady[3]), "{steady:?}");
    }

    /// And it climbs out of any bank it climbs dry: from a standstill on a slope it climbs dry, wading with the surface over its hull it
    /// climbs too, and out of the water; and out of a pool onto a bank from a standstill on the pool's flat bed.
    #[test]
    fn a_wading_hummer_climbs_every_bank_it_climbs_dry() {
        let mut climbed = 0;
        for deg in [10.0f32, 20.0, 25.0, 28.0, 30.0] {
            let a = deg.to_radians();
            let (start, up) = (Vec3::new(0.0, 100.0 * a.tan(), -100.0), Quat::from_rotation_x(a));
            let mut dry = car(Mat4::from_rotation_translation(up, start));
            run(&mut dry, 6.0, gas(1.0), &plane(deg), |_, _, _| {});
            if dry.place().translation.y < start.y + 1.0 {
                continue;
            }
            climbed += 1;
            let mut wet = car(Mat4::from_rotation_translation(up, start));
            wade(&mut wet, 30.0, gas(1.0), &plane(deg), start.y + 2.2);
            assert!(wet.place().translation.y > start.y + 2.2, "{deg} degrees: {start} -> {}", wet.place().translation);
        }
        assert!(climbed >= 4, "{climbed}");
        let mut k = car(Mat4::IDENTITY);
        wade(&mut k, 20.0, gas(1.0), &ramp(25.0, -10.0), 2.2);
        assert!(k.place().translation.y > 5.0, "{}", k.place().translation);
    }

    /// A pit as the map editor makes it (play_editor_ground.rs): Set height to `deep` m under the ground (height 0), held for 8 frames of 1/15 s at
    /// twice that a second with a brush of `radius` m, its middle the origin, on cells of 0.5 m. Its bank is the brush's `weight`, a half cosine
    /// over the outer `falloff` of the radius: a rounded foot and a rounded crest.
    fn pit(radius: f32, deep: f32, falloff: f32) -> Vec<Face> {
        let grid = world::GroundGrid { origin: Vec2::splat(-30.0), spacing: 0.5, cells: 120 };
        let inner = radius * (1.0 - falloff);
        let height = |p: Vec3| {
            let out = ((p.length() - inner) / (radius - inner)).clamp(0.0, 1.0);
            -(8.0 * 2.0 * deep / 15.0 * 0.5 * (1.0 + (std::f32::consts::PI * out).cos())).min(deep)
        };
        let side = grid.side();
        let heights: Vec<f32> = (0..side * side).map(|k| height(grid.point(k % side, k / side, 0.0))).collect();
        let cells = grid.cells as usize;
        (0..cells * cells).flat_map(|k| grid.cell_tris(&heights, k % cells, k / cells)).map(|t| face(t[0], t[1], t[2])).collect()
    }

    /// When a hummer driven flat out from a stop on the bed of `pit`, `deep` m under the ground, at `from` (x, z) and turned `yaw` degrees, stands
    /// on the ground over it (s), the liquid `depth` m deep on the bed (0: dry) and the frames `dt` s long. None if it hasn't in 12 s.
    fn climbs_out(pit: &[Face], deep: f32, from: Vec2, yaw: f32, depth: f32, dt: f32) -> Option<f32> {
        let mut k = car(Mat4::from_rotation_translation(Quat::from_rotation_y(yaw.to_radians()), Vec3::new(from.x, -deep, from.y)));
        let frames = (1..=(12.0 / dt) as usize).find(|_| {
            wade_frame(&mut k, dt, gas(1.0), pit, depth - deep);
            k.place().translation.y > -0.07
        });
        frames.map(|n| n as f32 * dt)
    }

    /// And it gets over a rounded crest, which its hull catches on, wherever it gets over it dry, at any depth short of flooding, at 15 and at 60
    /// fps: out of the pit it was found stuck in (#1003's first check: 3.2 m deep, its bank 6 m long and up to 42 degrees), from a stop 1 m and
    /// 3 m before the bank's foot, up the bank at a slant, and from the foot 16 degrees off square, where a dry one is slowest over; and out of one
    /// whose bank is shorter than itself (1.6 m up in 3), over which its front wheels hang with its rear ones on the bed. (Both banks are steeper
    /// than the 30 degrees the engine climbs from a stop, so it takes the crest on the way it has: with the whole of the drag up the slope it came
    /// there too slow from 2 m of water on, at a slant from 1.5, and stuck.)
    #[test]
    fn a_wading_hummer_gets_over_a_crest_it_gets_over_dry() {
        let long = [(Vec2::new(0.0, 17.04), 180.0), (Vec2::new(0.0, 14.8), 180.0), (Vec2::new(-12.0, -5.1), 49.84), (Vec2::new(-1.42, 16.05), 196.0)];
        let short = [(Vec2::new(0.0, 5.0), 180.0)];
        for (radius, deep, starts, depths) in [(24.0, 3.2, &long[..], &[1.0, 1.5, 2.0, 2.35][..]), (12.0, 1.6, &short[..], &[1.0, 1.5][..])] {
            let pit = pit(radius, deep, 0.25);
            for &(from, yaw) in starts {
                for dt in [1.0 / 15.0, 1.0 / 60.0] {
                    let dry = climbs_out(&pit, deep, from, yaw, 0.0, dt).expect("it gets out dry");
                    for &depth in depths {
                        let wet = climbs_out(&pit, deep, from, yaw, depth, dt);
                        assert!(wet.is_some_and(|t| t < dry + 1.2), "from {from} at {yaw} degrees, {depth} m deep, {dt:.3} s a frame: {wet:?} s, {dry} dry");
                    }
                }
            }
        }
    }

    /// A hummer driven flat out (with `c`: tail first where it brakes) from a stop `len` m short of the foot of `pit`'s bank, `foot` m from its
    /// middle, heading `theta` degrees off straight up it, with `depth` m of liquid on the bed (0: dry) and frames `dt` s long: when it stands on
    /// the ground over the pit (s; None if it hasn't in 14 s) and the most its engine's pull was multiplied by (`Car::pull`) on the way.
    fn runs_up(pit: &[Face], deep: f32, foot: f32, theta: f32, len: f32, c: Controls, depth: f32, dt: f32) -> (Option<f32>, f32) {
        let heading = Vec2::new(theta.to_radians().sin(), theta.to_radians().cos());
        let from = Vec2::new(0.0, foot) - len * heading;
        let turn = if c.brake > 0.0 { 180.0 } else { 0.0 };
        let yaw = (-heading.x).atan2(-heading.y).to_degrees() + turn;
        let mut k = car(Mat4::from_rotation_translation(Quat::from_rotation_y(yaw.to_radians()), Vec3::new(from.x, -deep, from.y)));
        let mut most = 1.0f32;
        let frames = (1..=(14.0 / dt) as usize).find(|_| {
            wade_frame(&mut k, dt, c, pit, depth - deep);
            most = most.max(k.pull);
            k.place().translation.y > -0.07
        });
        (frames.map(|n| n as f32 * dt), most)
    }

    /// #1021: and over a steep crest it takes with a run-up. A wading hummer comes to a bank at under half a dry one's speed, and it
    /// stopped on the crest of these with its body on the edge and its front wheels over the top; so what the water held of its
    /// run-up is given back over the crest as pull (`Car::catch_up`). The ticket's four climbs, each from a stop 14 m short of the foot, at 15
    /// and 60 fps in 1, 1.5, 2 and 2.35 m of water: a bank 2.4 m up and up to 45 degrees straight on, 20 and 55 degrees off square, and one
    /// 3.2 m up and up to 42, tail first. A dry one gets out of each; without the run-up given back, 24 of these 32 stick.
    #[test]
    fn a_wading_hummer_gets_over_a_crest_it_takes_with_a_run_up() {
        let back = Controls { brake: 1.0, driver: true, ..default() };
        // (the pit's radius and depth, the heading off straight up its bank, the pedals)
        for (radius, deep, theta, c) in [(16.0, 2.4, 0.0, gas(1.0)), (16.0, 2.4, 20.0, gas(1.0)), (16.0, 2.4, 55.0, gas(1.0)), (24.0, 3.2, 20.0, back)] {
            let pit = pit(radius, deep, 0.25);
            for dt in [1.0 / 15.0, 1.0 / 60.0] {
                let dry = runs_up(&pit, deep, radius * 0.75, theta, 14.0, c, 0.0, dt).0.expect("it gets out dry");
                for depth in [1.0, 1.5, 2.0, 2.35] {
                    let wet = runs_up(&pit, deep, radius * 0.75, theta, 14.0, c, depth, dt).0;
                    assert!(wet.is_some(), "a bank {deep} m up, {theta} degrees off square, {depth} m deep, {dt:.3} s a frame: {wet:?}, {dry} s dry");
                }
            }
        }
    }

    /// #1021: and its engine pulls harder only there. Never dry (a dry hummer drives as it did), never from a standstill at a bank's
    /// foot, never wading on level ground, never up a bank it climbs from a stop (up to 17 degrees); and from a start no dry one gets
    /// over (55 degrees off square up a bank of 64), no wading one does.
    #[test]
    fn a_wading_hummer_pulls_harder_only_over_a_crest_it_runs_at() {
        let (m, gentle, steep) = (pit(16.0, 2.4, 0.25), pit(24.0, 3.2, 0.75), pit(8.0, 2.4, 0.25));
        let most = |len: f32, depth: f32| runs_up(&m, 2.4, 12.0, 0.0, len, gas(1.0), depth, 1.0 / 15.0).1;
        // (dry with a run-up; wading, from a standstill with its front wheels just short of the foot; wading with a run-up)
        assert_eq!((most(14.0, 0.0), most(2.5, 2.0), most(14.0, 2.0)), (1.0, 1.0, CATCH_UP));
        let (out, pulled) = runs_up(&gentle, 3.2, 6.0, 0.0, 9.0, gas(1.0), 2.0, 1.0 / 15.0);
        assert!(out.is_some() && pulled == 1.0, "a gentle bank: {out:?}, pulled {pulled} times as hard");
        let mut k = car(Mat4::IDENTITY);
        for _ in 0..150 {
            wade_frame(&mut k, 1.0 / 15.0, gas(1.0), &flat(), 2.0);
            assert_eq!(k.pull, 1.0, "level ground");
        }
        for depth in [0.0, 1.0, 2.0, 2.35] {
            let (out, _) = runs_up(&steep, 2.4, 6.0, 55.0, 8.5, gas(1.0), depth, 1.0 / 15.0);
            assert_eq!(out, None, "{depth} m deep");
        }
    }

    /// #1021: what the water held of a run-up is gone once the hummer is out of it and has caught up: up a beach, a long ramp and a
    /// ramp as steep as the engine can climb from a stop, each onto the level, up a rise too gentle to be one (5 degrees), out of
    /// water 2 m deep, and down from dry ground into a dip with water in it and up its far side onto the level (the dry one's speed
    /// worked out for the way down is no more than its engine's top speed: uncapped, what it held would never drain).
    #[test]
    fn the_water_holds_nothing_once_the_hummer_is_out_of_it() {
        // (where the ground starts to change, its pieces, the water's surface, the height it is above once out)
        for (from, pieces, surface, above) in [
            (-10.0f32, &[(12.0f32, 12.0f32)][..], 2.0f32, 2.0f32),
            (-10.0, &[(60.0, 15.0)], 2.0, 2.0),
            (-10.0, &[(24.0, 25.0)], 2.0, 2.0),
            (-10.0, &[(40.0, 5.0)], 2.0, 2.0),
            (-30.0, &[(10.0, -20.0), (20.0, 0.0), (3.3, 20.0)], -2.0, -2.4),
        ] {
            let ground = profile(from, pieces);
            let mut k = car(Mat4::IDENTITY);
            let mut most = 0.0f32;
            for _ in 0..300 {
                wade_frame(&mut k, 1.0 / 15.0, gas(1.0), &ground, surface);
                most = most.max(k.run_up.held);
            }
            let (held, at) = (k.run_up.held, k.place().translation);
            // (1 (m/s)^2 is 0.03 m of height)
            assert!(most > 20.0 && held <= 1.0 && at.y > above, "{pieces:?}: {most} held at most, {held} in the end, at {at}");
        }
    }

    /// #1021: and the run-up is worked out as the speed a dry one would have: wading up a ramp, its `run_up.dry` stays within 1 m/s of
    /// what a dry hummer over the same ground does at the same place. Without the climb taken from it, it would read 3 m/s and more
    /// too fast (3.5 and 3.1 m/s on these two; with it, 0.5 and 0.2).
    #[test]
    fn the_run_up_is_the_speed_a_dry_one_would_have() {
        // (the ramp's degrees and length, from 20 m on, and the water's surface)
        for (deg, long, surface) in [(15.0f32, 10.0f32, 6.0f32), (10.0, 20.0, 8.0)] {
            let ground = profile(-20.0, &[(long, deg)]);
            // (a dry one's way: where it is along z and how fast, each frame)
            let mut dry = car(Mat4::IDENTITY);
            let mut way = vec![(0.0f32, 0.0f32)];
            for _ in 0..150 {
                drive_frame(&mut dry, 1.0 / 15.0, gas(1.0), &ground);
                way.push((dry.x.z, dry.speed()));
            }
            let speed_at = |z: f32| way.windows(2).find(|w| w[1].0 <= z && w[0].0 >= z).map(|w| {
                let t = (w[0].0 - z) / (w[0].0 - w[1].0).max(1e-3);
                w[0].1 + t * (w[1].1 - w[0].1)
            });
            let mut wet = car(Mat4::IDENTITY);
            let (mut far, mut met) = (0.0f32, 0);
            for _ in 0..300 {
                wade_frame(&mut wet, 1.0 / 15.0, gas(1.0), &ground, surface);
                // (from the ramp's foot on)
                if let Some(v) = speed_at(wet.x.z).filter(|_| wet.x.z < -18.0) {
                    far = far.max((wet.run_up.dry - v).abs());
                    met += 1;
                }
            }
            assert!(met > 100 && far < 1.0, "{deg} degrees, {long} m, surface {surface}: {far} m/s off at the most, {met} frames");
        }
    }

    /// #1021: and nothing steeper than `CATCH_TO` is a crest: up a bank of 50 degrees, 2.4 m up, from 9 m before its foot, in 1 m of
    /// water, a wading one gets no further than a dry one, which doesn't get up it, though it is pulled harder over some of it (without
    /// the limit it gets up it).
    #[test]
    fn a_wading_hummer_is_not_pulled_up_a_bank_steeper_than_catch_to() {
        let ground = profile(-9.0, &[(2.4 / 50f32.to_radians().sin(), 50.0)]);
        // (whether it stands past the crest within 16 s flat out, and the most its pull was multiplied by)
        let gets_up = |depth: f32| {
            let mut k = car(Mat4::IDENTITY);
            let (mut up, mut pulled) = (false, 1.0f32);
            for _ in 0..240 {
                wade_frame(&mut k, 1.0 / 15.0, gas(1.0), &ground, depth);
                let at = k.place().translation;
                up |= at.y > 2.3 && at.z < -9.0 - 2.4 / 50f32.to_radians().tan() - 2.0;
                pulled = pulled.max(k.pull);
            }
            (up, pulled)
        };
        // (a surface under the ground: dry)
        assert_eq!((gets_up(-1.0), gets_up(1.0)), ((false, 1.0), (false, CATCH_UP)));
    }

    /// #1021: and a run-up brought to a bank fast is given back over a crest alone, not up its face: a hummer that crosses a 6 m puddle
    /// 0.6 m deep at 13.9 m/s, then meets the sharp foot of a bank of 45 degrees, too tall for either, with the water's cost of its
    /// run-up still held, is pulled no harder and gets no higher than a dry one flat out from the same start. (Pulled up the face
    /// whatever its leading wheels stood on, it got 9.2 m up, the dry one 4.9.)
    #[test]
    fn a_fast_wading_hummer_is_not_pulled_up_a_sharp_footed_bank() {
        let ground = profile(-14.0, &[(12.0 / 45f32.to_radians().sin(), 45.0)]);
        // (the highest it gets from a start at 13.9 m/s, wading where its middle is in the puddle's 6 m before the foot if `wet`,
        // the most its pull was multiplied by and what it held when its front wheels met the foot)
        let run = |wet: bool| {
            let mut k = car(Mat4::IDENTITY);
            k.v = Vec3::NEG_Z * 13.9;
            let (mut high, mut pulled, mut at_foot) = (0.0f32, 1.0f32, None);
            for _ in 0..150 {
                drive_frame(&mut k, 1.0 / 15.0, gas(1.0), &ground);
                // (the front axle is 2.1 m ahead of the middle)
                if at_foot.is_none() && k.x.z - 2.1 <= -14.0 {
                    at_foot = Some(k.run_up.held);
                }
                if wet && (-14.0..=-8.0).contains(&k.x.z) {
                    drag_frame(&mut k, 1.0 / 15.0, 0.6);
                }
                (high, pulled) = (high.max(k.place().translation.y), pulled.max(k.pull));
            }
            (high, pulled, at_foot)
        };
        let (wet, dry) = (run(true), run(false));
        assert!(wet.2.is_some_and(|held| held > 20.0), "it brought a run-up to the foot: {wet:?}");
        assert!(wet.1 == 1.0 && wet.0 <= dry.0, "{wet:?} wading, {dry:?} dry");
    }

    /// #1021: and the run-up ends with the pedal let go or changed, nobody at the wheel, a stall, and a move or a righting.
    #[test]
    fn a_run_up_ends_with_the_pedal_a_stall_or_a_move() {
        // (a hummer that has waded 5 s flat out on the level in 2 m of water)
        let waded = || {
            let mut k = car(Mat4::IDENTITY);
            wade(&mut k, 5.0, gas(1.0), &flat(), 2.0);
            assert!(k.run_up.held > 20.0, "{}", k.run_up.held);
            k
        };
        let let_go = Controls { driver: true, ..default() };
        let back = Controls { brake: 1.0, driver: true, ..default() };
        for (what, c) in [("let go", let_go), ("braked", back), ("nobody at the wheel", Controls::default())] {
            let mut k = waded();
            wade_frame(&mut k, 1.0 / 15.0, c, &flat(), 2.0);
            assert_eq!(k.run_up.held, 0.0, "{what}");
        }
        let mut k = waded();
        k.v = Vec3::ZERO;
        wade_frame(&mut k, 1.0 / 15.0, gas(1.0), &flat(), 2.0);
        assert_eq!(k.run_up.held, 0.0, "stalled");
        let mut k = waded();
        k.put(k.place().compute_matrix());
        assert_eq!(k.run_up.held, 0.0, "moved");
        let mut k = waded();
        k.right_among(&flat(), HULL).expect("room");
        assert_eq!(k.run_up.held, 0.0, "righted");
    }

    /// #1021: and a frame gives no more of the run-up than the water held: within a frame the pull stops once the hummer is as fast
    /// as a dry one would be at its height. Up the ticket's straight bank with a run-up the water held little of (1 (m/s)^2, left at
    /// the start of each frame).
    #[test]
    fn a_wading_hummer_is_pulled_only_until_its_run_up_is_made_up() {
        let pit = pit(16.0, 2.4, 0.25);
        let mut k = car(Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, -2.4, -2.0)));
        let (mut boosted, mut over) = (0, f32::MIN);
        for _ in 0..90 {
            k.run_up.dry = (k.v.length_squared() + 1.0).sqrt();
            drive_frame(&mut k, 1.0 / 15.0, gas(1.0), &pit);
            if k.pull == CATCH_UP {
                boosted += 1;
                // (how far past the dry one's speed at this height it is after the frame, in (m/s)^2, less what the dry one's engine
                // would have added over the way covered)
                let reached = k.v.length_squared() + 2.0 * GRAVITY * (k.x.y - k.run_up.at.y);
                over = over.max(reached - k.run_up.dry * k.run_up.dry - 2.0 * LAUNCH * (k.x - k.run_up.at).length());
            }
            drag_frame(&mut k, 1.0 / 15.0, 2.0 - 2.4);
        }
        assert!(boosted > 0 && over < 1.5, "{boosted} frames pulled harder, {over} (m/s)^2 past a dry one's speed");
    }

    /// #1021: and it climbs no straight bank higher than a dry one does, nor is it pulled harder on one: 40 degrees and 14 m high, too
    /// tall for either, with no crest before the top for its run-up to be given back on. A dry one's run-up takes it about twice as
    /// high as a wading one's (6.9 and 3.8 m at their best); a wading one pulled harder anywhere on a bank, not only at its crest,
    /// got over the dry one's.
    #[test]
    fn a_wading_hummer_climbs_no_tall_bank_higher_than_a_dry_one() {
        // (the highest it gets from `len` m before the foot, flat out for 20 s, and the most its pull was multiplied by)
        let most = |len: f32, depth: f32| {
            let ground = profile(-len, &[(14.0 / 40f32.to_radians().sin(), 40.0)]);
            let mut k = car(Mat4::IDENTITY);
            let (mut high, mut pulled) = (0.0f32, 1.0f32);
            for _ in 0..300 {
                wade_frame(&mut k, 1.0 / 15.0, gas(1.0), &ground, depth);
                (high, pulled) = (high.max(k.place().translation.y), pulled.max(k.pull));
            }
            (high, pulled)
        };
        for len in [8.0, 16.0, 28.0] {
            // (a surface under the ground: dry)
            let (dry, wet) = (most(len, -1.0), most(len, 2.0));
            assert!(wet.1 == 1.0 && wet.0 < dry.0, "{len} m of run-up: {wet:?} wading, {dry:?} dry");
        }
    }

    /// #1021: and it still gets out wherever it did. Tail first up these banks from 44 to 46 degrees it did, and one whose engine
    /// was pulled harder all the way up the bank did not (it was thrown onto the crest wrong, and backing off didn't free it).
    #[test]
    fn a_wading_hummer_still_gets_out_where_it_did() {
        let back = Controls { brake: 1.0, driver: true, ..default() };
        // (the pit's radius and depth, the heading off straight up its bank, the way to its foot, the water)
        for (radius, deep, theta, len, depth) in [(10.0f32, 1.5f32, 12.0f32, 6.6f32, 1.2f32), (12.0, 1.75, 14.0, 7.1, 1.6), (10.0, 1.55, 18.0, 11.1, 1.95)] {
            let pit = pit(radius, deep, 0.25);
            let out = runs_up(&pit, deep, radius * 0.75, theta, len, back, depth, 1.0 / 15.0).0;
            assert!(out.is_some(), "radius {radius}, {deep} m deep, {theta} degrees off square, from {len} m, {depth} m of water");
        }
    }

    /// How hard a slope pulls against the way the hummer goes (`Car::climb`): gravity along it going up it, forward or backing, and nothing on
    /// the level, across it or down it; and with one pair of its wheels alone on the bank, that pair's, and over a step or a bank shorter than
    /// itself, with neither on it, the slope from the one to the other.
    #[test]
    fn a_slope_pulls_against_a_climb_alone() {
        // (a hummer turned `yaw` degrees from facing straight up a slope of `deg`, standing on it, then moving at `v` along its front)
        let climb = |deg: f32, yaw: f32, v: f32| {
            let mut k = car(Mat4::from_quat(Quat::from_rotation_x(deg.to_radians()) * Quat::from_rotation_y(yaw.to_radians())));
            run(&mut k, 0.2, Controls::default(), &plane(deg), |_, _, _| {});
            k.v = k.q * Vec3::NEG_Z * v;
            k.climb()
        };
        let along = |deg: f32| GRAVITY * deg.to_radians().sin();
        for (deg, yaw, v, pull) in [(0.0, 0.0, 3.0, 0.0), (20.0, 90.0, 3.0, 0.0), (20.0, 180.0, 3.0, 0.0), (20.0, 0.0, -3.0, 0.0), (10.0, 0.0, 3.0, along(10.0)),
                                    (20.0, 0.0, 3.0, along(20.0)), (20.0, 180.0, -3.0, along(20.0)), (40.0, 0.0, 3.0, along(40.0))] {
            let found = climb(deg, yaw, v);
            assert!((found - pull).abs() < 0.1, "{deg} degrees, turned {yaw}, {v} m/s: {found}, not {pull}");
        }
        // (the ground under the front wheels and under the rear ones, in degrees up ahead, none for a pair in the air, and the hummer's own pitch: onto
        // a bank, over its crest, down one, onto the bed; up a step, with the front wheels hanging over it, and down it; in the air)
        for (front, rear, pitch, pull) in [(Some(20.0f32), Some(0.0f32), 0.0f32, along(20.0)), (Some(0.0), Some(20.0), 0.0, along(20.0)), (Some(-20.0), Some(20.0), 0.0, along(20.0)),
                                           (Some(-20.0), Some(0.0), 0.0, 0.0), (Some(0.0), Some(-20.0), 0.0, 0.0), (Some(0.0), Some(0.0), 22.0, along(22.0)),
                                           (None, Some(0.0), 22.0, along(22.0)), (Some(0.0), Some(0.0), -22.0, 0.0), (None, None, 22.0, 0.0)] {
            let mut k = car(Mat4::from_quat(Quat::from_rotation_x(pitch.to_radians())));
            k.v = k.q * Vec3::NEG_Z * 3.0;
            for (i, w) in k.wheels.iter_mut().enumerate() {
                let ground = if i < 2 { front } else { rear };
                w.touch = ground.map(|deg| Touch { at: Vec3::ZERO, normal: Quat::from_rotation_x(deg.to_radians()) * Vec3::Y, load: 0.0, compression: 0.0, material: 0 });
            }
            assert!((k.climb() - pull).abs() < 0.05, "{front:?} degrees in front, {rear:?} behind, pitched {pitch}: {}, not {pull}", k.climb());
        }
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

    /// Space (#826, `Controls::stop`) brakes either way the hummer rolls at a full press's rate, what cancels the slope's pull that way
    /// with it, holds it under `HOLD_SPEED`, and never pulls: not with the throttle held, nor with the brake pedal at a stop.
    #[test]
    fn space_brakes_and_holds_and_never_pulls() {
        let space = |t: f32, b: f32| Controls { throttle: t, brake: b, driver: true, stop: true, ..default() };
        for (t, b) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            assert_eq!(pedal(space(t, b), 10.0, 0.0), Pedal::Brake(MASS * BRAKE));
            assert_eq!(pedal(space(t, b), -3.0, 0.0), Pedal::Brake(MASS * BRAKE));
            assert_eq!(pedal(space(t, b), 0.0, 0.0), Pedal::Hold);
            assert_eq!(pedal(space(t, b), 0.2, 2.0), Pedal::Hold);
        }
        assert_eq!(pedal(space(0.0, 0.0), 5.0, 2.0), Pedal::Brake(MASS * (BRAKE + 2.0)));
        assert_eq!(pedal(space(0.0, 0.0), -5.0, -2.0), Pedal::Brake(MASS * (BRAKE + 2.0)));
        assert_eq!(pedal(space(0.0, 0.0), 5.0, -2.0), Pedal::Brake(MASS * BRAKE));
        // (nobody driving: the handbrake, as ever)
        assert_eq!(pedal(Controls { stop: true, ..default() }, 10.0, 0.0), Pedal::Hold);
    }

    /// The keys `controls` reads (#826): W the throttle, S the brake pedal, Space the brake alone over both (their pedals off while it
    /// is held); under the test tools' free camera (`Held::Player`, Space its up) none of them; Space no push (`Controls::asked`).
    #[test]
    fn space_is_the_brake_alone_over_the_pedals() {
        #[derive(Resource, Default)]
        struct Out(Vec<Controls>);
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(Pad::default()).init_resource::<Out>()
            .add_systems(Update, |mut pad: ResMut<Pad>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut out: ResMut<Out>| {
                out.0 = [Held::None, Held::Player].map(|h| controls(&mut pad, 0.0, &keys, &pads, (0.0, 0.0), h)).to_vec();
            });
        let mut read = |down: &[KeyCode]| {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.reset_all();
            for &d in down {
                k.press(d);
            }
            app.update();
            app.world().resource::<Out>().0.clone()
        };
        let w = read(&[KeyCode::KeyW]);
        assert_eq!((w[0].throttle, w[0].brake, w[0].stop), (1.0, 0.0, false));
        let s = read(&[KeyCode::KeyS]);
        assert_eq!((s[0].throttle, s[0].brake, s[0].stop), (0.0, 1.0, false));
        for keys in [[KeyCode::KeyW, KeyCode::Space], [KeyCode::KeyS, KeyCode::Space]] {
            let c = read(&keys);
            assert_eq!((c[0].throttle, c[0].brake, c[0].stop), (0.0, 0.0, true), "{keys:?}");
            assert_eq!(c[1], Controls { driver: true, ..default() }, "{keys:?} under the free camera");
        }
        let space = read(&[KeyCode::Space]);
        assert!(space[0].stop && !space[0].asked());
        assert_eq!(read(&[])[0], Controls { driver: true, ..default() });
    }

    /// The pedals: the brake brakes going forward and reverses at a stop; the throttle brakes going backward; nothing held
    /// coasts, and holds under `HOLD_SPEED`; no driver, the handbrake. On a slope the brake adds what cancels the slope's
    /// pull, a pedal too weak to start the hummer against the slope holds it, and the governor holds a descent.
    #[test]
    fn the_pedals() {
        let c = |t: f32, b: f32| Controls { throttle: t, brake: b, driver: true, ..default() };
        assert!(matches!(pedal(c(0.0, 1.0), 10.0, 0.0), Pedal::Brake(f) if (f - BRAKE * MASS).abs() < 1.0));
        assert!(matches!(pedal(c(0.0, 1.0), 0.0, 0.0), Pedal::Drive(f) if f < 0.0));
        assert!(matches!(pedal(c(1.0, 0.0), -3.0, 0.0), Pedal::Brake(_)));
        assert!(matches!(pedal(c(1.0, 0.0), 0.0, 0.0), Pedal::Drive(f) if (f - LAUNCH * MASS).abs() < 1.0));
        assert_eq!(pedal(c(0.0, 0.0), 0.1, 0.0), Pedal::Hold);
        assert_eq!(pedal(c(0.0, 0.0), 5.0, 0.0), Pedal::Brake(COAST * MASS));
        assert_eq!(pedal(Controls::default(), 10.0, 0.0), Pedal::Hold);
        // (half throttle: half the pull, toward half the top speed, and the engine's brake past it)
        assert!(matches!(pedal(c(0.5, 0.0), 0.0, 0.0), Pedal::Drive(f) if (f - 0.5 * LAUNCH * MASS).abs() < 1.0));
        assert!(matches!(pedal(c(0.5, 0.0), 10.0, 0.0), Pedal::Brake(_)));
        // (going down a slope that pulls it on at 9 m/s^2, a full brake cancels the pull and brakes at BRAKE; going up, BRAKE)
        let down = GRAVITY * 30f32.to_radians().sin();
        assert!(matches!(pedal(c(0.0, 1.0), 10.0, down), Pedal::Brake(f) if (f - (BRAKE + down) * MASS).abs() < 1.0));
        assert!(matches!(pedal(c(0.0, 1.0), 10.0, -down), Pedal::Brake(f) if (f - BRAKE * MASS).abs() < 1.0));
        // (at a stop facing down a slope (slope > 0: the front downhill) too steep for reverse to climb back up: the brake
        // pedal holds it, not rolls it on down; facing up one (slope < 0), reverse pulls it back down as on the flat)
        let steep = GRAVITY * 30f32.to_radians().sin();
        assert_eq!(pedal(c(0.0, 1.0), 0.0, steep), Pedal::Hold);
        assert!(matches!(pedal(c(0.0, 1.0), 0.0, -0.1 * steep), Pedal::Drive(f) if f < 0.0));
        // (a 25 degree slope, 16.3 degrees of mp8's ramp and beyond: reverse climbs it, not the hold)
        for deg in [16.3f32, 25.0] {
            assert!(matches!(pedal(c(0.0, 1.0), 0.0, GRAVITY * deg.to_radians().sin()), Pedal::Drive(f) if f < 0.0), "{deg}");
        }
        // (the throttle facing up a slope steeper than it climbs: it pulls, at a stop and rolling back, so the hummer slides
        // back against its pull; rolling back down a slope it climbs, it brakes first)
        let steeper = -GRAVITY * 35f32.to_radians().sin();
        assert!(matches!(pedal(c(1.0, 0.0), 0.0, steeper), Pedal::Drive(f) if f > 0.0));
        assert!(matches!(pedal(c(1.0, 0.0), -2.0, steeper), Pedal::Drive(f) if f > 0.0));
        assert!(matches!(pedal(c(1.0, 0.0), -2.0, -0.9 * down), Pedal::Brake(_)));
        assert!(matches!(pedal(c(1.0, 0.0), 0.0, -down), Pedal::Drive(_)));
        // (let go past the top speed down a slope: the coast and the governor's share of the slope's pull)
        assert_eq!(pedal(c(0.0, 0.0), TOP_SPEED + 0.5 * TAPER, down), Pedal::Brake(MASS * (COAST + 0.5 * down)));
        // (the throttle held past its speed down a slope: the engine's brake and all of the slope's pull from TAPER past)
        assert_eq!(pedal(c(1.0, 0.0), TOP_SPEED + 2.0 * TAPER, down), Pedal::Brake(MASS * (COAST + down)));
    }

    /// A full brake stops it going down a 30 degree slope (the steepest it climbs) and holds it there.
    #[test]
    fn the_brake_stops_it_down_the_steepest_slope_it_climbs() {
        let a = 30f32.to_radians();
        // (on the plane rising toward -z, facing +z: downhill, up it a way)
        let mut k = car(Mat4::from_rotation_translation(Quat::from_rotation_x(a) * Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 100.0 * a.tan(), -100.0)));
        let slope = plane(30.0);
        // (the throttle down it to about the top speed, then the brake)
        run(&mut k, 2.5, gas(1.0), &slope, |_, _, _| {});
        let before = k.speed();
        let mut speeds = vec![];
        run(&mut k, 4.0, Controls { brake: 1.0, driver: true, ..default() }, &slope, |_, _, v| speeds.push(v));
        assert!(before > TOP_SPEED - 1.0, "{before}");
        let stopped = speeds.iter().position(|v| *v < HOLD_SPEED).expect("stopped");
        assert!((stopped as f32) / 15.0 < 3.0, "{stopped} frames from {before:.2} m/s");
        // (and stays: no creep down, no reverse up)
        let at = k.place().translation;
        run(&mut k, 3.0, Controls { brake: 1.0, driver: true, ..default() }, &slope, |_, _, _| {});
        assert!(k.place().translation.distance(at) < 0.05, "{at} -> {}", k.place().translation);
    }

    /// Down a 20 degree slope with the throttle held it stays near the top speed (the governor), and let go it doesn't
    /// gather speed past it.
    #[test]
    fn a_descent_stays_near_the_top_speed() {
        let a = 20f32.to_radians();
        let slope = plane(20.0);
        for c in [gas(1.0), Controls { driver: true, ..default() }] {
            let mut k = car(Mat4::from_rotation_translation(Quat::from_rotation_x(a) * Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 100.0 * a.tan(), -100.0)));
            // (started at the top speed, as from a run-up)
            k.v = k.q * Vec3::NEG_Z * TOP_SPEED;
            let mut fastest = 0.0f32;
            run(&mut k, 8.0, c, &slope, |_, _, v| fastest = fastest.max(v));
            assert!(fastest < TOP_SPEED + 1.5 * TAPER, "{c:?}: {fastest:.2} m/s");
            assert!(k.speed() > TOP_SPEED - 2.0, "{c:?}: {:.2} m/s", k.speed());
        }
    }

    /// The body's push out of an overlap it was put in is held to `PUSH_SPEED`: a hummer stood with its right side 0.23 m into
    /// a wall leaves it slowly, not in one substep (the whole depth in one substep of 1/120 s would be 28 m/s). It goes at up
    /// to twice that speed (1.85 m/s here): the contacts' velocities are taken away at the balls that pushed, which leaves the
    /// middle some of each push for the next substep.
    #[test]
    fn an_overlap_pushes_it_out_slowly() {
        let mut faces = flat();
        // (a wall along z at x 1.5, facing -x, the hummer's middle's side: its right side is at 1.73)
        let x = 1.5;
        let (a, b, c, d) = (Vec3::new(x, 0.0, -10.0), Vec3::new(x, 0.0, 10.0), Vec3::new(x, 4.0, 10.0), Vec3::new(x, 4.0, -10.0));
        faces.extend([face(a, b, c), face(a, c, d)]);
        let mut k = car(Mat4::IDENTITY);
        let dt = 1.0 / 15.0;
        let mut xs = vec![0.0];
        for _ in 0..30 {
            k.advance(dt, Controls { driver: true, ..default() }, &faces);
            xs.push(k.place().translation.x);
        }
        let steps: Vec<f32> = xs.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(steps.iter().all(|s| s.abs() <= 2.0 * PUSH_SPEED * dt), "{steps:?}");
        assert!(xs[30] < -0.2, "{xs:?}");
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

    /// A wreck's collision as sdm_e10's measures it (#807, its log's box: x -2.41..2.27, y -0.02..2.30, z -2.88..2.97), as vertices: the
    /// hull's box (`HULL`) 3 cm lower and higher, and a door's fin hanging out past each side as its corners (the driver's x -2.41..-1.40,
    /// y 0.71..1.95, z -0.94..-0.48; the passenger's x 1.39..2.27, y 0.70..2.02, z -0.93..-0.27: the wreck's vertices past the hull's sides).
    fn wreck_model() -> Vec<Vec3> {
        let lift = |c: Vec3| c + Vec3::Y * if c.y < 1.0 { -0.03 } else { 0.03 };
        let mut v: Vec<Vec3> = HULL.corners().iter().map(|c| lift(*c)).collect();
        for (lo, hi) in [(Vec3::new(-2.41, 0.71, -0.94), Vec3::new(-1.40, 1.95, -0.48)), (Vec3::new(1.39, 0.70, -0.93), Vec3::new(2.27, 2.02, -0.27))] {
            v.extend(Hull { lo, hi }.corners());
        }
        v
    }

    /// The real hummer made its wreck's body (#807) at `place`, with the speeds `v` and `w`.
    fn wreck_at(place: Mat4, v: Vec3, w: Vec3) -> Car {
        let mut k = car(place);
        k.wreck(Some(&wreck_model()));
        k.v = v;
        k.w = w;
        k
    }

    /// The lowest point of its balls (the world's): what touches the ground.
    fn lowest(k: &Car) -> f32 {
        k.points.iter().map(|p| k.world(*p).y - POINT_RADIUS).fold(f32::MAX, f32::min)
    }

    /// How far its up leans from the world's (degrees).
    fn tilt(k: &Car) -> f32 {
        (k.q * Vec3::Y).y.clamp(-1.0, 1.0).acos().to_degrees()
    }

    /// The wreck's shape (#807): the hull's box across and along, the wreck's own floor and roof, and a ball a radius in from each vertex
    /// of its doors' fins that reaches past the hull's sides, one to a cube; with no wreck model, the hull's box alone.
    #[test]
    fn the_wreck_is_its_floor_its_roof_and_its_doors() {
        let shape = wreck_shape(HULL, &wreck_model());
        assert!(shape.lo.distance(Vec3::new(-1.72, -0.02, -2.88)) < 1e-4 && shape.hi.distance(Vec3::new(1.73, 2.30, 2.97)) < 1e-4, "{shape:?}");
        // (each fin's four outer corners, each in a cube of its own; the hinge's are inside the box)
        assert_eq!(shape.fins.len(), 8, "{:?}", shape.fins);
        assert!(shape.fins.iter().filter(|f| f.x < 0.0).all(|f| (f.x - (-2.41 + POINT_RADIUS)).abs() < 1e-4), "{:?}", shape.fins);
        assert!(shape.fins.iter().filter(|f| f.x > 0.0).all(|f| (f.x - (2.27 - POINT_RADIUS)).abs() < 1e-4), "{:?}", shape.fins);
        assert!(shape.fins.iter().any(|f| f.distance(Vec3::new(-2.11, 0.71, -0.94)) < 1e-4), "{:?}", shape.fins);
        assert_eq!(wreck_shape(HULL, &[]), WreckShape { lo: HULL.lo, hi: HULL.hi, fins: vec![] });
        // (the box round the balls reaches the fins' tips; its body's box, the impacts', doesn't)
        let k = wreck_at(Mat4::IDENTITY, Vec3::ZERO, Vec3::ZERO);
        let w = k.wreck.expect("a wreck");
        assert!((w.lo.x + 2.41).abs() < 1e-4 && (w.hi.x - 2.27).abs() < 1e-4 && k.body_box().0.x == -1.72, "{w:?} {:?}", k.body_box());
        assert!(k.wheels.iter().all(|w| w.touch.is_none()) && k.steer == 0.0);
    }

    /// A wreck's body left on flat ground (#807) rests on its own floor: no wheels hold it up, it sinks no more than a centimetre, and it
    /// stills and sleeps (no jitter).
    #[test]
    fn a_wreck_rests_on_its_floor() {
        let mut k = wreck_at(Mat4::from_translation(Vec3::Y * 0.3), Vec3::ZERO, Vec3::ZERO);
        run(&mut k, 3.0, Controls::default(), &flat(), |_, _, _| {});
        let at = k.place().translation;
        assert!(k.asleep, "rests: {at} at {} m/s", k.v.length());
        assert!((at.y - 0.02).abs() < 0.01 && lowest(&k).abs() < 0.01, "on its floor: {at}, lowest {}", lowest(&k));
        assert!(tilt(&k) < 0.5 && at.x.abs() < 0.01 && at.z.abs() < 0.01, "{at} tilted {}", tilt(&k));
    }

    /// A wreck's body made 20 cm into the ground (#807: the wreck's box reaches lower than the driven hull's, `BODY_FLOOR`, so a hummer
    /// that dies over a kerb or a bump has its floor in it) is let out of it at `PUSH_SPEED` and stops on top, a centimetre or two over
    /// where it rests at most: not thrown (once, 1.9 m up, leaving at 7.7 m/s).
    #[test]
    fn a_wreck_put_into_the_ground_is_let_out_of_it() {
        let mut k = wreck_at(Mat4::from_translation(Vec3::Y * -0.18), Vec3::ZERO, Vec3::ZERO);
        let (mut high, mut rising) = (f32::MIN, 0.0f32);
        for _ in 0..45 {
            if !k.asleep {
                k.advance(1.0 / 15.0, Controls::default(), &flat());
            }
            high = high.max(k.place().translation.y);
            rising = rising.max(k.v.y);
        }
        let at = k.place().translation;
        assert!(high < 0.05 && rising < 0.5, "let out: up to {high}, rising at {rising} m/s");
        assert!(k.asleep && (at.y - 0.02).abs() < 0.01 && tilt(&k) < 0.5, "on its floor: {at} tilted {}", tilt(&k));
    }

    /// A wreck's body thrown off at the top speed along its length on flat ground (#807) keeps its speed and slides to a stop on its
    /// friction (`WRECK_FRICTION` under the game's gravity: 15^2 / (2 x 0.4 x 18) = 15.6 m), upright, on the ground, and rests.
    #[test]
    fn a_wreck_slides_to_a_stop() {
        let mut k = wreck_at(Mat4::IDENTITY, Vec3::NEG_Z * TOP_SPEED, Vec3::ZERO);
        let mut first = 0.0;
        run(&mut k, 6.0, Controls::default(), &flat(), |t, at, _| if t < 0.1 { first = -at.z });
        let at = k.place().translation;
        assert!(first > 0.8, "keeps its speed: {first} m in the first frame");
        assert!((14.5..17.0).contains(&-at.z) && at.x.abs() < 0.1, "slides {} m: {at}", -at.z);
        assert!(k.asleep && tilt(&k) < 1.0 && lowest(&k).abs() < 0.02, "rests upright on the ground: {at} tilted {} lowest {}", tilt(&k), lowest(&k));
    }

    /// A wreck's body on a slope steeper than its friction holds (#807: tan 30 degrees, 0.58, over `WRECK_FRICTION`) slides down it; on
    /// one gentler (15 degrees, 0.27) it holds where it is put and rests. (Put on the slope with its floor, 2 cm under the hummer's origin
    /// in sdm_e10's wreck, 3 cm over it.)
    #[test]
    fn a_wreck_slides_down_a_steep_slope_and_holds_on_a_gentle_one() {
        let on = |deg: f32| {
            let q = Quat::from_rotation_x(deg.to_radians());
            wreck_at(Mat4::from_rotation_translation(q, q * Vec3::Y * 0.05), Vec3::ZERO, Vec3::ZERO)
        };
        let mut k = on(30.0);
        let start = k.place().translation;
        run(&mut k, 2.0, Controls::default(), &plane(30.0), |_, _, _| {});
        let at = k.place().translation;
        assert!(at.z - start.z > 3.0 && at.y < start.y - 1.5, "slides down: {start} -> {at}");
        let mut k = on(15.0);
        run(&mut k, 1.0, Controls::default(), &plane(15.0), |_, _, _| {});
        let settled = k.place().translation;
        run(&mut k, 3.0, Controls::default(), &plane(15.0), |_, _, _| {});
        assert!(k.asleep && k.place().translation.distance(settled) < 0.02 && settled.length() < 0.1, "holds: {settled} -> {}", k.place().translation);
    }

    /// The blast's push (#807, `Car::blast`): under the floor's rim, from its front left corner along its front first; it adds its
    /// speed straight up, and turns it up at the side or end it is under (none about its up, and a push under the middle of its front
    /// turns it about its width, all but alone).
    #[test]
    fn the_blast_pushes_under_its_floors_rim() {
        let k = wreck_at(Mat4::IDENTITY, Vec3::ZERO, Vec3::ZERO);
        let (lo, hi) = k.body_box();
        let rim = 2.0 * (hi.x - lo.x + hi.z - lo.z);
        let corners = [Vec3::new(lo.x, lo.y, lo.z), Vec3::new(hi.x, lo.y, lo.z), Vec3::new(hi.x, lo.y, hi.z), Vec3::new(lo.x, lo.y, hi.z)];
        let shares = [0.0, (hi.x - lo.x) / rim, 0.5, 0.5 + (hi.x - lo.x) / rim];
        for (i, share) in shares.iter().enumerate() {
            let mut b = k.clone();
            b.blast(4.0, *share + 1e-4);
            let rise = |p: Vec3| b.velocity_at(b.world(p)).y;
            assert!((b.v - Vec3::Y * 4.0).length() < 1e-4 && b.w.y.abs() < 1e-4 && !b.asleep, "{} {}", b.v, b.w);
            assert!(rise(corners[i]) > 4.0 && rise(corners[(i + 2) % 4]) < 4.0, "corner {i}: {} {}", rise(corners[i]), rise(corners[(i + 2) % 4]));
        }
        let mut b = k.clone();
        b.blast(4.0, (hi.x - lo.x) * 0.5 / rim);
        // (the hull's box is 5 mm off its middle across: a touch of roll)
        assert!(b.w.x > 0.5 && b.w.z.abs() < 0.01 * b.w.x, "{}", b.w);
    }

    /// A wreck's body kicked by the blast where it stands (#807: `Car::blast`, at 4 m/s, `KICK_UP`'s least, under its front, and 5.5, its
    /// most, under its right side) rocks up on the edge across from the push and falls back onto its floor, or goes over onto its roof;
    /// either way it rests on the ground, there or a few metres off, and sleeps.
    #[test]
    fn a_standing_wreck_is_rocked_or_turned_over() {
        for (up, rim, over) in [(4.0, 2.5 / 32.0, false), (5.5, 10.5 / 32.0, true)] {
            let mut k = wreck_at(Mat4::IDENTITY, Vec3::ZERO, Vec3::ZERO);
            k.blast(up, rim);
            let mut most = 0.0f32;
            for _ in 0..90 {
                if !k.asleep {
                    k.advance(1.0 / 15.0, Controls::default(), &flat());
                }
                most = most.max(tilt(&k));
            }
            let at = k.place().translation;
            assert!(k.asleep && lowest(&k).abs() < 0.02 && at.xz().length() < 5.0, "{up} {rim}: rests on the ground: {at} lowest {} at {} m/s", lowest(&k), k.v.length());
            if over {
                assert!(tilt(&k) > 135.0, "{up} {rim}: over: tilted {}", tilt(&k));
            } else {
                assert!(most > 20.0 && tilt(&k) < 1.0, "{up} {rim}: rocked up {most} and back: tilted {}", tilt(&k));
            }
        }
    }

    /// A wreck's body kicked by the blast at 13 m/s (#807: pushed at 5 m/s under the middle of its rear) goes over onto its roof, slides
    /// on on it, and rests there, upside down on the ground, far down the way it was going.
    #[test]
    fn a_wreck_kicked_at_speed_tumbles_and_slides_on() {
        let mut k = wreck_at(Mat4::IDENTITY, Vec3::NEG_Z * 13.0, Vec3::ZERO);
        k.blast(5.0, 18.5 / 32.0);
        run(&mut k, 8.0, Controls::default(), &flat(), |_, _, _| {});
        let at = k.place().translation;
        assert!(k.asleep && tilt(&k) > 135.0 && lowest(&k).abs() < 0.02, "on its roof: {at} tilted {} lowest {}", tilt(&k), lowest(&k));
        assert!(at.z < -10.0, "slid on: {at}");
    }

    /// A wreck's body that comes down flat on its roof (#807: falling at 7.6 m/s, turning over at 3 rad/s) stays on it: dozens of its balls
    /// meet the ground at once, and one pass over them (`contact_velocities`') threw it back up at 7.7 m/s, rolling, and it landed on its
    /// floor (`Car::wreck_velocities`).
    #[test]
    fn a_wreck_landing_on_its_roof_stays_on_it() {
        let place = Mat4::from_rotation_translation(Quat::from_rotation_z(std::f32::consts::PI), Vec3::Y * 2.5);
        let mut k = wreck_at(place, Vec3::NEG_Y * 7.6, Vec3::X * 3.0);
        let mut bounced = 0.0f32;
        let mut down = false;
        for _ in 0..60 {
            k.advance(1.0 / 15.0, Controls::default(), &flat());
            down |= k.touching > 0;
            if down {
                bounced = bounced.max(lowest(&k));
            }
        }
        assert!(tilt(&k) > 135.0 && k.asleep && bounced < 0.3, "stays on its roof: tilted {}, up {bounced} m after landing", tilt(&k));
    }
}
