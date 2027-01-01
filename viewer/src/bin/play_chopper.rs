//! Vehicles 10 (#562, under the vehicles epic #552): flying a chopper. The player gets into one of a map's parked choppers as into a
//! hummer (play_vehicles.rs, #554: the prompt, here "Hold [X] to fly the chopper.", the take-over, the body parked, the
//! leave; the ride's view, play_vehicle_camera.rs, on a longer boom, `BOOM`; its HUD, play_vehicle_hud.rs, with the flight's controls
//! on its bottom row), lifts off, flies over the map and lands; the get-out on the ground (E, the pad's X: #826) gets out beside it.
//! Since #985 it has a cockpit, in which its pilot is seen at the sticks (play_cockpit.rs).
//!
//! **What the real game does: it never lets anyone fly.** `fv_chopper` (type h_f96a4b05, 400 hit points; placed on e10 6 times,
//! sdm_e10 4, on its pads, e05 and mp6 once) stands as breakable scenery, and e16's escape chopper (the same mesh,
//! `fv_chopper_nondestory`) flies only along its script's paths (todo/vehicles-research/leads.md 1.1 to 1.4). What is the game's here:
//!  - **the model** and its collision, drawn and met where it flies (`Arena::movable`, play_moving.rs `move_placed`, as the driven
//!    hummer's are, #553, #555); its scenery record goes with it, so its break (#85: 400 hit points, BLADED x0.25, SONIC x5,
//!    EXPLOSION x10; the debris h_ee73f308 and the effect h_0aa3f030, `exp-chopper-master` and `exp-chopper-add`) happens wherever
//!    it is;
//!  - **the gear**: three hardpoints on the model's ground plane, the feet it stands on (`FEET`: h_0540bf09 `rear_landing` (0, 0.02,
//!    8.80), h_14b7924a (-3.1, 0.02, -4.2) and h_1ba036e1 (3.1, 0.02, -4.2), read from the model, `Gear::of`);
//!  - **the engine loop**: e16's chopper's looping sound-trigger, the sound h_1f936150 on hardpoint h_e96f8d7c at its volume 100 with
//!    the min distance 30 m and the max 50 (`ENGINE_POINT`, `ENGINE_VOLUME`, `ENGINE_MIN`, `ENGINE_MAX`), read from e34's, e40's or
//!    e16's libraries as the hummer's engine is (`borrow`; play_vehicle_sound.rs `ENGINE`, #639): sdm_e10's lack it;
//!  - **the beacons**: e16's chopper's two red lights, effect objects of type h_0f13084a (`drop_light_red`, its alchemy h_1a5e2cf9 in
//!    common's effects: a small flare that pulses, about once a second), one 5.42 m over its origin and one on hardpoint h_006607e0,
//!    the nose (`BEACONS`);
//!  - **the speeds the game flies it at**: e16's paths, about 29 m/s on path4 (722 m of keys in 25.16 s) and 19 m/s on path6 (662 m in
//!    35.46 s), the game moving an object along a path at a constant speed: the reference for `TOP_SPEED`.
//!
//! **The model has no rotors**: it is a jet-lift gunship (a turbine pod on each side, a gun pod under each, skids, a tail boom; one
//! mesh of 14 geosets, none of them a disc or a blade, its drawn top at 5.12 m, BF_PART_DUMP=f96a4b05 on sdm_e10 and this ticket's
//! frames), so nothing turns and no blur disc is drawn. The leads' rotor candidates (h_050c6928 and h_17020804, radius 10.18 at y 1.55;
//! h_1e053892, 7.25 at y 3.64) are the wings' and the hull's geosets.
//!
//! **What is Reloaded's own: the flight model, its controls and its numbers** (each const below marked **invented**):
//!  - #1006 defaults to rifle aim, W/S lift and A/D slide (play_flight_aim.rs). The settings screen offers the earlier layout.
//!  - **Classic controls**, a modern arcade layout on the hummer's: the left stick forward and back flies forward and back, across turns
//!    it (the craft banks into the turn by itself); the right trigger climbs, the left descends; the right stick and the mouse look
//!    round (the ride's view, as in the hummer); X gets out, on the ground (#826: the button that gets the pilot in; A before it).
//!    The keys: W and S forward and back, A and D turn, Space climbs (and lifts off), Shift descends, E gets out (#826, the product
//!    owner's: Shift climbed, Ctrl descended and Space got out before; Ctrl does nothing now). A Space held on from a menu's accept
//!    (the pause menu's RESUME, a panel's) climbs nothing until it is pressed again (`Fleet::space`). Nothing strafes.
//!  - **The hover assist**: let go of everything and it slows to a hover and holds its height (`BRAKE`, `LIFT_ACCEL`); nobody at its
//!    controls (a ride ended in the air by a hand-over or a turret, or its pilot dead at them) and it keeps its momentum and falls under gravity.
//!  - **The engine** spools up over `SPOOL_UP` once someone is in it; it lifts off at `LIFT_SPOOL` with the climb held, and spools
//!    down over `SPOOL_DOWN` once it is on the ground with nobody in it. The engine loop and the beacons run while it turns.
//!  - **The flight**: forward at `TOP_SPEED` at most (`BACK_SPEED` back), reached at `ACCEL`, slowed at `BRAKE`; climbing at
//!    `CLIMB_SPEED`, descending at `DESCENT_SPEED`; turning at `TURN_RATE` after a lag; climbing no higher than `CEILING` over the floor
//!    under it or `CLEARANCE` over the scenery within `TOPS_REACH` of it, the higher (`lid`, `Tops`: the product owner's "fly over
//!    the trees"), the jungle's giant tree left out (`LEFT_OUT`: the product owner's cap near the pads, which its boughs overhang). The
//!    craft's attitude is for the look: its nose dips with its speed and its pull and rises as it slows (`PITCH_SPEED`, `PITCH_ACCEL`),
//!    it banks into a turn (`ROLL_MAX`), each followed with a lag (`TILT_LAG`).
//!  - **Its body** meets the world as eleven spheres fitted to the model (`SPHERES`): it is pushed out of what it flies into and slides
//!    along it. Its gear meets the floors under its feet: they hold it up. It isn't let past the map's edge, where the ground under it
//!    ends (`edge_held`).
//!  - **Landing**: within `LAND_ASSIST` of the ground the descent slows to `LAND_SPEED`; once a foot touches with nobody climbing and
//!    the craft slow across the ground (`LAND_DRIFT`), it settles on its three feet on the floor under them (`settle`: the plane through
//!    the three floor points, the craft's up along its normal), if that is no steeper than `MAX_SLOPE`; on steeper ground it hovers
//!    over it on its gear. Where the ground under its hull holds it up before its feet reach the ground (a hump under it, or two banks
//!    it is wedged between: its body's pushes, summed, from below and no steeper than `MAX_SLOPE`), it is set down as it rests
//!    (`Down::Body`). Held still from under it for `STALL_TIME` with no stick input (`idle`: the left stick let go, nobody climbing)
//!    anywhere else it can't settle (its gear on ground too steep, its hull caught), it is set down as it is (`Down::Stall`), so a pilot
//!    is never held in the air with the get-out refused, and one steering into a bank isn't set down there. A hard landing does no damage.
//!  - **The pilot's body** stays parked where it got in, as a turret's operator's does (play_vehicles.rs: there is no
//!    ground beside a chopper in the air to carry it along on), so the AI doesn't see it, the squad stays with it and the radar is
//!    drawn round it. Only his model goes along, in the cockpit's seat (#985, play_cockpit.rs `seat_pilot`; the hounds and the Shadoon, who
//!    aren't drawn there, play_vehicle_seated.rs `HIDDEN_SETS`, stay hidden, as every pilot was), and there he can be hit, by whatever gets past the hull
//!    or goes off near it (play_vehicles.rs `met`: the product owner's decision of 2027-01-01; nothing hurt him before). **Dead in the air**, he goes down
//!    with it, and his ride is over once it is on the ground (play_vehicles.rs `died`). The get-out in the air is refused
//!    (`AIRBORNE`); on the ground it sets him down at the chopper's side (the hummer's exit spots, `Vehicle::exit_among`). Shot down, the
//!    pilot is put out at the chopper's side if it is on the ground, else thrown out under it where it breaks, at the first spot clear of
//!    walls and roofs (`thrown_out`), and falls under the game's fall rule (a long fall hurts, or kills).
//!
//! The systems run in the ride's schedule (`VehicleUpdate`, play_vehicles.rs): the flight after the take-over (`control`) and before
//! the view (play_vehicle_camera.rs `place_view`), the engine and the beacons after the view (the listener is its eye).
//!
//! **The choppers the map editor puts down** (#824, play_placed_vehicles.rs): the object tool's vehicles group has the attack chopper
//! (`CHOPPER`, `fv_chopper`) and a makeshift transport chopper (`TRANSPORT`, the original `xv_transport` model, flown as the chopper is
//! until #973 gives it its own flight); one put down is made a level's chopper is (play_placed_vehicles.rs `late_vehicles`) and is
//! flown by this module the same way, its gear read from its own model (`Vehicle::arch`).
//!
//! Test hooks: BF_TEST_VEHICLE_ENTER=<s>,fv_chopper_<n> gets into a chopper by its name (play_vehicles.rs; without a name the hook
//! takes the nearest hummer); BF_TEST_PILOT=<s>,<climb>,<forward>,<turn>[;...] flies it, each entry held from its time until the next
//! (each -1..1: the climb up positive, the left trigger's descent negative; the forward forward positive; the turn right positive),
//! added to the pad and the keys; BF_TEST_VEHICLE_LEAVE presses the get-out; on the test map BF_TEST_KEYS=<s>,space,<hold s> and
//! `shift` climb and descend by the keys, `e` gets out (play_testtools.rs). BF_VEHICLE_LOG logs each frame of a flight (its place, heading,
//! pitch and bank, speeds, its gear's height over the ground, the spool, the controls, what its body met) and the flight's events
//! (the map's tallest scenery, the first flight's gear, the lift-off, the landing with the slope and the feet, a ground too steep to
//! land on, the stall, the ceiling, the map's edge, the pilot thrown out, its end); BF_SOUND_LOG its engine (start, stop, every
//! `LOG_EVERY` s its playback speed and volume).

use std::sync::Mutex;

use bf_viewer::ale_fx::{AleAssets, AleEffect};

use super::driving::{self, Held};
use super::turret_gun::Pad;
use super::vehicle_camera::Boom;
use super::vehicles::{self, Exit, Side, Vehicle, VehicleControl};
use super::*;

/// `fv_chopper`'s object type: h_f96a4b05 (its placements' kind: todo/vehicles-research/leads.md 1.1).
pub(super) const CHOPPER: u32 = 0xF96A_4B05;
/// `xv_transport`'s object type: h_f8f66fa8, the original game's transport on m01_a (`fv_transport_0`; leads.md 1.1: 40 hit points, no
/// debris, four parts, two sliding doors). Its model has the chopper's footprint (20 m long, 12 m wide); the map editor puts it down as
/// a **makeshift transport chopper** (#824), flown as the chopper is until #973 gives it its own flight, seats and doors.
pub(super) const TRANSPORT: u32 = 0xF8F6_6FA8;
/// The gear's feet, the model's three hardpoints on its ground plane, and where each is when the model lacks it (the leads' reading
/// of the model, 1.2): h_0540bf09 (`rear_landing`, a dictionary hit) at the tail, h_14b7924a on the left and h_1ba036e1 on the right
/// ahead of the middle. The feet's names are the leads' inference: they are the model's lowest points, 0.02 m over its origin. A foot a
/// model lacks sits on the model's own lowest point (`Gear::of`): the chopper's is 0.02, the transport's -2.27 (its origin is 2.27 m over
/// the bottom of its hull).
const FEET: [(u32, Vec3); 3] = [
    (0x0540_BF09, Vec3::new(0.0, 0.02, 8.80)),
    (0x14B7_924A, Vec3::new(-3.1, 0.02, -4.2)),
    (0x1BA0_36E1, Vec3::new(3.1, 0.02, -4.2)),
];
/// Where the engine loop sounds from: hardpoint h_e96f8d7c, which e16's chopper's sound-trigger names (leads.md 1.4), at the left of
/// the tail's twin exhausts; where the model lacks it, its place on the model (-0.87, 3.19, 8.67).
const ENGINE_POINT: (u32, Vec3) = (0xE96F_8D7C, Vec3::new(-0.87, 3.19, 8.67));
/// The nose's beacon's place: hardpoint h_006607e0, which e16's second `drop_light_red` hangs on (leads.md 1.4), at the nose's tip;
/// where the model lacks it, its place on the model (0, 0.75, -8.83).
const NOSE_POINT: (u32, Vec3) = (0x0066_07E0, Vec3::new(0.0, 0.75, -8.83));
/// The top beacon's place in the chopper's frame: e16's first `drop_light_red`'s, linked to the chopper with this offset (its parent
/// link of Type 1; BF_LEVEL_DUMP on e16), 5.42 m over the origin, 0.3 m over the model's top.
const TOP_BEACON: Vec3 = Vec3::new(-0.008_304, 5.416_771, 1.458_297);
/// The beacons' ALE effect: h_1a5e2cf9, `drop_light_red` (common's effects: drop_light.emt, an endless emitter of about a particle a
/// second, and drop_light.app's small-flare.tga, white to red, its size pulsing), the alchemy of e16's effect type h_0f13084a.
const BEACON: u32 = 0x1A5E_2CF9;
/// The beacons' user parameter: e16's effect type h_0f13084a's, 1.
const BEACON_USER: f32 = 1.0;
/// The beacons' bounding radius (m), for their distance LOD: e16's effect type h_0f13084a's, 4.
const BEACON_BOUNDS: f32 = 4.0;
/// The engine loop's volume: e16's sound-trigger's 100 (its volume / 100, which stands for the library entry's).
const ENGINE_VOLUME: f32 = 1.0;
/// The engine loop's min distance (m): e16's sound-trigger's 30 (full volume within it).
const ENGINE_MIN: f32 = 30.0;
/// The engine loop's max distance (m): e16's sound-trigger's 50 (nothing heard past it).
const ENGINE_MAX: f32 = 50.0;

/// What the usable calls a chopper (`Usable::label`, the logs'): **Reloaded's own** English, as the hummer's.
pub(super) const LABEL: &str = "chopper";
/// The prompt's words after "Hold [X]": **Reloaded's own** (the game has no string for a vehicle, play_vehicles.rs `PROMPT`).
pub(super) const PROMPT: &str = "to fly the chopper.";
/// The HUD bar's label (play_vehicle_hud.rs): **Reloaded's own** English, as the hummer's "Hummer".
pub(super) const HUD_LABEL: &str = "Chopper";
/// What the HUD's message line says when the get-out (E, the pad's X: #826) is pressed with the chopper off its gear (play_vehicles.rs `control`): **Reloaded's own**
/// English, shown as the game's messages are.
pub(super) const AIRBORNE: &str = "Land the chopper to get out.";
/// The climb's line on the HUD's bottom row, after the right trigger's glyph: **Reloaded's own** English.
pub(super) const CLIMB: &str = "to climb.";
/// The descent's line, after the left trigger's glyph: **Reloaded's own** English.
pub(super) const DESCEND: &str = "to descend.";
/// The virtual button whose glyph the climb's line shows: VB 5, the right trigger's ('F' in the icon font; play_hints.rs `BINDINGS`).
pub(super) const VB_RT: i64 = 5;
/// The virtual button whose glyph the descent's line shows: VB 7, the left trigger's ('E').
pub(super) const VB_LT: i64 = 7;
/// The ride's boom behind a chopper (play_vehicle_camera.rs `Boom`): **invented**. 24 m long at the hummer's pitch, 11.5 degrees down,
/// where the hummer's is 10: the chopper is 20.3 m long and 11.9 m wide against the hummer's 5.9 and 3.5. Its headroom by the boom's
/// rule, 0.2 + 24 sin(5 degrees + 0.2) = 7.0 m.
pub(super) const BOOM: Boom = Boom { distance: 24.0, pitch: -0.2, headroom: 7.0 };

/// The top speed forward (m/s): **invented**, e16's chopper's on path4 (722 m in 25.16 s, 28.7 m/s); its path6 (19 m/s) is a cruise.
pub(super) const TOP_SPEED: f32 = 29.0;
/// The top speed backward (m/s): **invented**.
const BACK_SPEED: f32 = 10.0;
/// How fast it gathers speed across the ground (m/s^2): **invented**, the top speed in 4.1 s.
const ACCEL: f32 = 7.0;
/// How fast it sheds it with the stick let go or pulled against its way (m/s^2): **invented**, from the top speed to a hover in 3.2 s
/// over 47 m.
const BRAKE: f32 = 9.0;
/// The climb at a full right trigger (m/s): **invented**.
const CLIMB_SPEED: f32 = 8.0;
/// The descent at a full left trigger (m/s): **invented**.
const DESCENT_SPEED: f32 = 6.0;
/// How fast its climb or descent changes (m/s^2): **invented**, a full climb in a second.
const LIFT_ACCEL: f32 = 8.0;
/// The turn at a full stick (radians a second): **invented**, 63 degrees a second, a half turn in 2.9 s.
const TURN_RATE: f32 = 1.1;
/// The turn's lag (s): the time constant its turn follows the stick's by: **invented**.
const TURN_LAG: f32 = 0.25;
/// How far the nose dips at the top speed (radians): **invented**, 5.7 degrees.
const PITCH_SPEED: f32 = 0.10;
/// How far the nose dips with a full pull forward and rises with a full brake (radians, x the pull over `ACCEL`): **invented**, 11.5
/// degrees, 14.7 braking.
const PITCH_ACCEL: f32 = 0.20;
/// The most the nose dips or rises (radians): **invented**, 20 degrees.
const PITCH_MAX: f32 = 0.35;
/// How far it banks in a full turn at the top speed (radians): **invented**, 26 degrees.
const ROLL_MAX: f32 = 0.45;
/// The share of `ROLL_MAX` it banks in a full turn at a hover: **invented**.
const ROLL_HOVER: f32 = 0.35;
/// The attitude's lag (s): the time constant the pitch and the bank follow theirs by: **invented**.
const TILT_LAG: f32 = 0.35;
/// The engine's spool up from still to running (s): **invented**.
const SPOOL_UP: f32 = 2.0;
/// The engine's spool down from running to still (s): **invented**.
const SPOOL_DOWN: f32 = 4.0;
/// The spool at which it can lift off (0..1): **invented**, 1.2 s after the pilot gets in.
const LIFT_SPOOL: f32 = 0.6;
/// The gear's height over the ground (m) under which the descent slows for the landing (and the craft comes level with the ground under
/// it as it slows): **invented**.
const LAND_ASSIST: f32 = 5.0;
/// The descent at the touch (m/s): **invented**; it slows to this from `DESCENT_SPEED` over `LAND_ASSIST`.
const LAND_SPEED: f32 = 1.5;
/// The fastest across the ground (m/s) it lands at: **invented**; faster, its gear skims the ground.
const LAND_DRIFT: f32 = 6.0;
/// How close to its floor (m) a foot touches: **invented**.
const TOUCH: f32 = 0.05;
/// The steepest ground it lands on (radians): **invented**, 30 degrees. Its level placements on sdm_e10's pads lean 9 degrees.
const MAX_SLOPE: f32 = 30.0 * std::f32::consts::PI / 180.0;
/// How long (s) a chopper with no stick input (`idle`) is held still from under it where it can't settle before it is set down as it is
/// (`Down::Stall`): **invented** (#562's review: wedged between two banks of a channel on mp6, or its gear on ground steeper than
/// `MAX_SLOPE`, it hung in the air for good, A refused).
const STALL_TIME: f32 = 0.5;
/// How far (m) a held chopper may move from where it was first held and still count as held still (`STALL_TIME`): **invented**; wedged,
/// its pushes from the two banks jiggle it by centimetres a frame.
const STALL_REACH: f32 = 0.3;
/// How far from straight up (radians) the pushes on its body may lean and still hold it up for a stall (`STALL_TIME`): **invented**, 75
/// degrees: a channel's banks of 53 to 67 degrees count, a wall doesn't.
const STALL_LEAN: f32 = 75.0 * std::f32::consts::PI / 180.0;
/// How high over the floor under it (m) it can climb where the scenery round it is lower (`lid`): **invented**. Over no floor at all
/// (off the map) only `CLEARANCE` counts.
const CEILING: f32 = 60.0;
/// How far over the top of the scenery round it (m: `TOPS_REACH`, `Tops::over`) it can climb (`lid`), wherever that is higher than
/// `CEILING` over the floor: **invented**, the product owner's "fly over the trees" (#562). On sdm_e10, whose ground is at about y 16,
/// the leaf canopy (three placements of h_ea84a9e9, at (48.76, 22.56, -91.11), (46.90, 17.76, 63.65) and (-77.75, 22.56, -83.53), the
/// same on e10; each 245 by 270 m, its leaves from y 38 to 100) and the jungle giants (h_e9363827 and h_f7e1998b, to y 104 to 115)
/// stand higher than 60 m over the floor, which left the first flights among the leaves. 10 m over the treetops the canopy is in sight
/// under the chopper, through the fog (#562's run north of the pads at y 117; sdm_e10's fog starts 10 m from the eye and is whole at
/// 99 m); 25 m over them it has faded into the fog.
const CLEARANCE: f32 = 10.0;
/// The side of a cell of the grid the scenery's tops are measured on (m, `Tops`): **invented**, a third of the chopper's 11.9 m width.
const TOPS_CELL: f32 = 4.0;
/// How far round a chopper across the ground (m) the scenery's tops count for its ceiling (`Tops::over`): **invented**, its 20.3 m
/// length and some, so the ceiling rises before it is over a tree that stands above it (at its top speed, 29 m/s, a second ahead).
const TOPS_REACH: f32 = 30.0;
/// The scenery types whose tops don't count for the ceiling (`Tops::of`): h_f7424e69, the jungle's giant tree (sdm_e10's and e10's
/// h_197628f3 at (33.6, -9.8, -92.5), drawn from y -77 to 143.95 over x -66.7..125.8 and z -180.9..1.1 (BF_VEHICLE_LOG); its two
/// boughs, parts h_0ecbb4d3 and h_ea432cb2, span y 70 to 144 by their boxes, BF_PART_DUMP=f7424e69). **Reloaded's own**, the product
/// owner's cap near the pads (#562's review): counted, it was the top within `TOPS_REACH` of three of sdm_e10's four pads
/// (fv_chopper_2, 3 and 6; three of e10's six) and lifted their ceiling to y 151.79 over fv_chopper_2's and 3's, 136 m over the pads
/// (about 154 over 6's by the tops round it), where the view is all fog; left out, the four pads' come from the canopy and the giants
/// round them, y 106.32 to 113.29, 90 to 95 m over the pads, the canopy's leaves in sight under the chopper. Its boughs don't meet the
/// chopper where it has flown (#562's climbs through them over three pads and its flight north under them met no face, the floor under
/// it the ground's all the way up), so it flies among them. Left out rather than capped within a radius of each pad: its boughs cover
/// 190 by 180 m round the pads, and a radius would leave its 141 to 154 wherever it ends under them. The type is placed on e06, m01 and
/// m05 too, which have no chopper.
const LEFT_OUT: [u32; 1] = [0xF742_4E69];
/// The longest move (m) of a step of its flight: **invented**, a frame's move cut into steps of this so its body doesn't pass through
/// a thin wall (its spheres' radii are 0.8 m and more).
const MAX_STEP: f32 = 0.5;
/// How far over a foot (m) the floor under it is looked for: **invented**, a foot pushed into the ground still finds it.
const FOOT_REACH: f32 = 1.0;
/// The passes of the push out of what its body meets in a step: **invented**.
const PUSH_PASSES: usize = 3;
/// The passes of the settle onto the ground: **invented**; the feet move as the craft tilts, and the floors under them with them.
const SETTLE_PASSES: usize = 4;
/// Its body, as the spheres (centre in its frame, radius, m) that meet the world: **invented**, fitted to the model's vertices
/// (x -5.94..5.94, y 0.02..5.12, z -8.76..11.53) by slices along it: the nose (z -9..-7, y 0.5..2.5), the canopy (z -5..-2, x
/// +-1.6, y 1.4..4.9), the gun pods (|x| 1.7..3.3, y 0.15..1.8), the hull and the turbine pods (z -1..3, |x| up to 5.94, y 1.25..4.95),
/// the boom (z 3..9) and the tail fin (z 10..11.5). Every sphere's bottom is 0.4 m or more over the feet, so on the ground the gear
/// holds it.
const SPHERES: [(Vec3, f32); 11] = [
    (Vec3::new(0.0, 1.6, -7.6), 1.0),
    (Vec3::new(0.0, 3.0, -4.5), 1.6),
    (Vec3::new(0.0, 3.2, -2.0), 1.7),
    (Vec3::new(-2.6, 1.4, -4.5), 0.9),
    (Vec3::new(2.6, 1.4, -4.5), 0.9),
    (Vec3::new(0.0, 3.3, 0.5), 1.8),
    (Vec3::new(-4.2, 3.1, 0.8), 1.8),
    (Vec3::new(4.2, 3.1, 0.8), 1.8),
    (Vec3::new(0.0, 3.3, 4.5), 1.0),
    (Vec3::new(0.0, 2.6, 7.0), 1.0),
    (Vec3::new(0.0, 2.2, 10.5), 0.8),
];
/// Where a pilot shot down in the air is thrown out (its feet, in the chopper's frame), the first of them that is clear (`thrown_out`),
/// and what the log calls each: **invented**, each 2 m under the gear, clear of the hull's collision: under the canopy's left side, its
/// right side, the hull's middle, the boom.
const THROWN_OUT: [(Vec3, &str); 4] = [
    (Vec3::new(-2.6, -2.0, -3.5), "the canopy's left side"),
    (Vec3::new(2.6, -2.0, -3.5), "the canopy's right side"),
    (Vec3::new(0.0, -2.0, 0.5), "the hull's middle"),
    (Vec3::new(0.0, -2.0, 6.0), "the boom"),
];
/// The engine loop's share of its volume at no load (0..1, with the spool): **invented**.
const IDLE_VOLUME: f32 = 0.6;
/// How far the engine loop's pitch rises with a full load (octaves): **invented**.
const LOAD_OCTAVES: f32 = 0.3;
/// How far under its own pitch the engine loop is at no spool (octaves; it rises to its own as the spool does): **invented**.
const SPOOL_OCTAVES: f32 = 1.0;
/// The engine loop's fade out when it stops at once (s: the chopper broken, a cutscene, the map editor): **invented**, the hummer's.
const VOICE_FADE: f32 = 0.3;
/// How long a beacon switched off is kept while its last flares live out (s): **invented**, past drop_light's particles' life.
const BEACON_FADE: f32 = 2.0;
/// BF_SOUND_LOG's engine line comes this often (s of the game's clock).
const LOG_EVERY: f32 = 0.5;
/// A hook's entry is due this close before its time (s), as the other hooks' (play_driving.rs's).
const HOOK_SLACK: f32 = 1e-3;

/// The choppers that are off their gear (their level objects): flying, or coming down with nobody at their controls. Written by `fly`
/// each frame, read by the use prompt and the take-over (play_vehicles.rs `Vehicle::rolling`: none is got into then) and by the leave
/// (the get-out is refused then). A static as play_driving.rs's `ROLLING` is, so their systems read it without this module's resource.
static ALOFT: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the chopper of level object `object` is off its gear (see ALOFT).
pub(super) fn aloft(object: u32) -> bool {
    ALOFT.lock().is_ok_and(|a| a.contains(&object))
}

/// ALOFT set to `objects`.
fn set_aloft(objects: Vec<u32>) {
    if let Ok(mut a) = ALOFT.lock() {
        if *a != objects {
            *a = objects;
        }
    }
}

/// The pilots a chopper's own break spares: each chopper (its level name) with who flies it (the parked body, play_vehicles.rs
/// `driver`), kept while he does and, where it is destroyed with him in it, until the map ends, so its break's effect (its debris list's
/// h_0aa3f030: 250 EXPLOSION over half a second to 15 m) leaves him alone whenever it starts (play_scenery.rs, `spared`). Written by
/// `fly`. As a wrecked hummer's driver is spared its blast (#649, play_vehicle_wreck.rs): **the product owner's rule for the hummer,
/// taken for the chopper (Reloaded's own)**, and kept since a pilot can be hurt in his seat (2027-01-01), as that is about what hits him there and not
/// about the chopper's own end; the fall from one shot down in the air is not spared.
static PILOTS: Mutex<Vec<(u32, Who)>> = Mutex::new(Vec::new());

/// Whom the break of the chopper named `name` leaves alone (see PILOTS): its pilot, if it was destroyed with him in it.
pub(super) fn spared(name: u32) -> Option<Who> {
    PILOTS.lock().ok().and_then(|p| p.iter().find(|p| p.0 == name).map(|p| p.1))
}

/// PILOTS' entry for the chopper named `name` set to `who`, or taken out (None).
fn set_pilot(name: u32, who: Option<Who>) {
    if let Ok(mut p) = PILOTS.lock() {
        p.retain(|p| p.0 != name);
        p.extend(who.map(|w| (name, w)));
    }
}

/// The flight's systems in the ride's schedule (see the module notes).
pub fn plugin(app: &mut App) {
    app.init_resource::<Fleet>()
        .add_systems(OnEnter(AppState::Playing), measure)
        .add_systems(vehicles::VehicleUpdate, fly.after(vehicles::control).before(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)))
        .add_systems(vehicles::VehicleUpdate, (engine, beacons).chain().after(super::vehicle_camera::place_view).run_if(in_state(AppState::Playing)));
}

/// Leaving the map (play.rs `end_play`): its flights go with it (their voices and beacons with the map's entities), and the hook's times
/// start over.
pub fn leave_map(fleet: &mut Fleet) {
    *fleet = Fleet::default();
    set_aloft(vec![]);
    if let Ok(mut p) = PILOTS.lock() {
        p.clear();
    }
}

/// The map's choppers (#562): its `fv_chopper` placements, each measured as a hummer is (play_vehicles.rs `Vehicle::made`: the hull of
/// its collision, the exit spots at its middle), in the level's order. What play_usables.rs offers to fly: on every map, campaign maps
/// included (e10, e05), the product owner's choice (#562's review), so a pilot may fly past a campaign level's walls and its scripted
/// progress.
pub(super) fn of_level(level: &Level, game: &Game) -> Vec<Vehicle> {
    level.objects.iter().enumerate().filter(|(_, o)| o.kind == CHOPPER)
        .filter_map(|(i, o)| Vehicle::made(o.name, i, o.archetype?, o.transform, game, None)).collect()
}

/// Reads into `game` the engine loop a map with a chopper lacks (h_1f936150, from e34's, e40's or e16's libraries: play_vehicle_sound.rs
/// `borrow`'s donors), at the map's load (play.rs `load_map`); nothing where the map has it, or a hummer's borrow has read it already.
/// BF_SOUND_LOG says where from.
pub fn borrow(game: &mut Game) -> Vec<(u32, String)> {
    let engine = super::vehicle_sound::ENGINE;
    let found = game.load_sounds_from(&data_dir(), &super::vehicle_sound::ENGINE_DONORS, super::vehicle_sound::LANG, &[engine]);
    if std::env::var("BF_SOUND_LOG").is_ok() {
        for (id, from) in &found {
            println!("sound {id:08x}: the chopper's engine read from {from}'s libraries (the map's own lack it)");
        }
        if !game.sounds.has(engine) {
            println!("sound {engine:08x}: the chopper's engine is in no library tried: none plays");
        }
    }
    found
}

/// Where the pilot of chopper `v`, shot down at `now` where no spot round it has ground (in the air), is put out (play_vehicles.rs
/// `control`): the first of `THROWN_OUT`'s spots, each on the floor there if that is higher, that is clear for a body standing there
/// (`Arena::clear`, the player's radius, height and step, as the exits' `ground_in`) with nothing but the chopper between its chest and
/// the pilot's hips in his seat (play_cockpit_design.rs `HIPS`), so he isn't put in a wall or over a roof; the first spot where none is.
/// Facing along the chopper.
/// **Reloaded's own**; the body falls from there under the game's fall rule. BF_VEHICLE_LOG says which.
pub(super) fn thrown_out(v: &Vehicle, now: f32) -> Option<Exit> {
    let place = v.place();
    let own = [v.object as u32];
    let arena = world::arena();
    let seat = place.transform_point3(super::cockpit_design::HIPS);
    let feet_at = |at: Vec3| {
        let mut feet = place.transform_point3(at);
        if let Some((y, _)) = arena.as_ref().and_then(|a| a.floor_below_except(feet.x, feet.z, place.w_axis.y + FOOT_REACH, world::Body::Player, &own)) {
            feet.y = feet.y.max(y);
        }
        feet
    };
    let clear = |feet: Vec3| arena.as_ref().is_none_or(|a| {
        let chest = feet + Vec3::Y * CHEST;
        a.clear(Vec2::new(feet.x, feet.z), BODY_RADIUS, feet.y, feet.y + BODY_HEIGHT, STEP_UP, world::Mover::Player)
            && super::ray_hit_past(seat, (chest - seat).normalize_or_zero(), seat.distance(chest), &own).is_none()
    });
    let found = THROWN_OUT.iter().position(|(at, _)| clear(feet_at(*at)));
    let k = found.unwrap_or(0);
    let feet = feet_at(THROWN_OUT[k].0);
    if std::env::var("BF_VEHICLE_LOG").is_ok() {
        let how = if found.is_some() { format!("spot {} of {}, the first clear of walls and roofs", k + 1, THROWN_OUT.len()) }
                  else { format!("none of its {} spots is clear of walls and roofs: the first", THROWN_OUT.len()) };
        println!("t {now:.2}: {}'s pilot is thrown out under {} at {feet:.2} ({how})", vehicles::name_of(v.name), THROWN_OUT[k].1);
    }
    let heading = vehicles::heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    Some(Exit { feet, yaw: heading, look: heading, side: Side::Driver, round: false, tried: [0, 0], around: 0, flipped: false })
}

/// What the pilot pushes in a frame (`controls`), each -1..1: `climb` up positive (the right trigger, Space; the left trigger and Shift
/// down: #826), `forward` forward positive (the left stick forward, W; back and S negative), `turn` right positive (the left stick right, D;
/// A left).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Controls {
    pub(super) climb: f32,
    pub(super) forward: f32,
    pub(super) turn: f32,
}

/// What the pilot pushes this frame: the pad's left stick (its tracker's dead zone, `Pad::drive`: its y down positive) and triggers, the
/// keys and BF_TEST_PILOT's entry `hook`, added and held to -1..1; as `held` says (play_driving.rs `Blocks::held`, the driving's rule):
/// nothing under a cutscene or the Squad Command menu, the hook alone under the test tools' free camera or the map editor's flight.
/// The climb's key is Space as `space` says (`Fleet::space`: held since a press in the chopper), the descent's Shift (`DESCEND_KEYS`).
pub(super) fn controls(pad: &mut Pad, now: f32, keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, hook: Controls, held: Held, space: bool) -> Controls {
    if held == Held::All {
        return Controls::default();
    }
    let (stick, rt, lt) = if held == Held::Player { (Vec2::ZERO, 0.0, 0.0) } else { pad.drive(now, pads) };
    let key = |k: [KeyCode; 2]| if held == Held::None && keys.any_pressed(k) { 1.0 } else { 0.0 };
    let climb_key = if held == Held::None && space { 1.0 } else { 0.0 };
    Controls {
        climb: (rt - lt + climb_key - key(DESCEND_KEYS) + hook.climb).clamp(-1.0, 1.0),
        forward: (-stick.y + key([KeyCode::KeyW, KeyCode::ArrowUp]) - key([KeyCode::KeyS, KeyCode::ArrowDown]) + hook.forward).clamp(-1.0, 1.0),
        turn: (stick.x + key([KeyCode::KeyD, KeyCode::ArrowRight]) - key([KeyCode::KeyA, KeyCode::ArrowLeft]) + hook.turn).clamp(-1.0, 1.0),
    }
}

/// BF_TEST_PILOT's entries: `<s>,<climb>,<forward>,<turn>` split by `;`, each value held to -1..1. An entry that doesn't read is skipped
/// with a warning; an empty one (a `;` at the end) quietly.
pub(super) fn parse_fly(v: &str) -> Vec<(f32, Controls)> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let n: Option<Vec<f32>> = e.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|f| f.is_finite())).collect();
        let entry = n.filter(|n| n.len() == 4)
            .map(|n| (n[0], Controls { climb: n[1].clamp(-1.0, 1.0), forward: n[2].clamp(-1.0, 1.0), turn: n[3].clamp(-1.0, 1.0) }));
        if entry.is_none() {
            warn!("BF_TEST_PILOT: {e:?} isn't <s>,<climb>,<forward>,<turn>; skipped");
        }
        entry
    }).collect()
}

/// What BF_TEST_PILOT's `entries` push at sim time `now`: the last one begun; nothing before the first.
pub(super) fn fly_hook(entries: &[(f32, Controls)], now: f32) -> Controls {
    entries.iter().rev().find(|e| now >= e.0 - HOOK_SLACK).map_or_else(Controls::default, |e| e.1)
}

/// The climb's key (#826, the product owner's): Space, held, lifts a chopper off and climbs (the right trigger's on the pad). It was Shift
/// before. Reloaded's own: the game flies no chopper and has no keyboard.
const CLIMB_KEY: KeyCode = KeyCode::Space;
/// The descent's keys (#826): Shift, either one (the left trigger's on the pad). Ctrl was before, and does nothing in a chopper now.
const DESCEND_KEYS: [KeyCode; 2] = [KeyCode::ShiftLeft, KeyCode::ShiftRight];

/// Whether Space counts as the climb this frame (`Fleet::space`, #826): it went down (`just_pressed`) while the player was at a chopper's
/// controls (`at_controls`: piloting, the parked body his, nothing holding his keys, on a running frame: a paused one lets it go), and
/// has been held since (`was`). A Space held on from before (a menu's accept: the pause menu's RESUME, a panel's or the
/// objectives' close, whose press the menu takes, and whose key is still down in the first frames after it; a jump on foot before the
/// ride) climbs nothing until it is let go and pressed again, so the press that resumes the game doesn't lift a landed chopper off.
/// Reloaded's own.
pub(super) fn space_climbs(was: bool, keys: &ButtonInput<KeyCode>, at_controls: bool) -> bool {
    at_controls && keys.pressed(CLIMB_KEY) && (was || keys.just_pressed(CLIMB_KEY))
}

/// The points of a chopper's model the flight uses (`Gear::of`): its three feet (`FEET`), the engine's (`ENGINE_POINT`) and the nose's
/// (`NOSE_POINT`), and how many of the five the model has (the rest are their places as measured).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Gear {
    feet: [Vec3; 3],
    engine: Vec3,
    nose: Vec3,
    found: usize,
}

/// How far below a model's origin its lowest vertex lies (m): `WeaponModel::load` through its parts' offsets and turns, as the editor's
/// `lift` measures it (play_testtools.rs `catalogue`). None if the model has no vertices.
fn lowest_of(model: &WeaponModel) -> Option<f32> {
    let y = model.parts.iter()
        .flat_map(|p| p.geosets.iter().flat_map(move |g| g.positions.iter().map(move |v| (p.offset + p.rotation * Vec3::from(*v)).y)))
        .fold(f32::MAX, f32::min);
    y.is_finite().then_some(y)
}

impl Gear {
    /// The points of the model of archetype `arch` (its hardpoints: `WeaponModel::load`), each that it lacks at its measured place; a
    /// foot it lacks is at the model's lowest point (`lowest_of`), where the hull stands on the ground (#824: the transport's origin is
    /// 2.27 m over its hull's bottom, so its feet are 2.27 m under its origin, and its gear and landings keep the hull on the floor).
    fn of(game: &Game, arch: Option<u32>) -> Gear {
        let model = arch.and_then(|a| WeaponModel::load(game, a).ok());
        let floor = model.as_ref().and_then(lowest_of).unwrap_or(FEET[0].1.y);
        let points = model.map(|m| m.hardpoints).unwrap_or_default();
        let at = |(k, or): (u32, Vec3)| points.get(&k).map_or((or, 0), |h| (h.point, 1));
        let feet = FEET.map(|(k, or)| points.get(&k).map_or((Vec3::new(or.x, floor, or.z), 0), |h| (h.point, 1)));
        let (engine, nose) = (at(ENGINE_POINT), at(NOSE_POINT));
        Gear { feet: feet.map(|f| f.0), engine: engine.0, nose: nose.0, found: feet.iter().map(|f| f.1).sum::<usize>() + engine.1 + nose.1 }
    }

    /// The model's beacons' places: the top's (`TOP_BEACON`) and the nose's.
    fn beacons(&self) -> [Vec3; 2] {
        [TOP_BEACON, self.nose]
    }
}

/// Where a flight is: on its gear (where the level put it, or where it landed) or in the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Landed,
    Flying,
}

/// What the ground under a chopper is (`Flight::ground`): how high its lowest foot is over the floor under it (m; infinite with no floor
/// under any), how high its origin is over the floor under that (infinite with none), the up of the plane through the floors under
/// its three feet (None where a foot has no floor under it), the top of the scenery round it (`Tops::over`; None: none drawn there)
/// and the height (world y) its origin climbs no higher than (`lid`).
#[derive(Clone, Copy, Debug)]
struct Ground {
    gear: f32,
    over: f32,
    plane: Option<Vec3>,
    top: Option<f32>,
    lid: f32,
}

/// The height (world y) a chopper's origin climbs no higher than, over a floor at `floor` (None: no floor under it) with the top of
/// the scenery round it at `top` (`Tops::over`; None: no drawn scenery round it): `CEILING` over the floor or `CLEARANCE` over that top,
/// the higher. Over no floor with no scenery round it, minus infinity: it doesn't climb. **Reloaded's own** (#562): the game flies no
/// chopper by hand.
fn lid(floor: Option<f32>, top: Option<f32>) -> f32 {
    floor.map(|y| y + CEILING).into_iter().chain(top.map(|y| y + CLEARANCE)).fold(f32::NEG_INFINITY, f32::max)
}

/// The top of a map's tallest scenery (`Tops::tallest`): its height (world y) and the level object it is (its index).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Top {
    y: f32,
    object: usize,
}

/// A placement whose tops don't count (`LEFT_OUT`, `Tops::of`): the level object it is (its index) and the box of its drawn triangles
/// (world), for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Out {
    object: usize,
    lo: Vec3,
    hi: Vec3,
}

/// The tops of a map's drawn scenery (`Tops::of`): over a grid of `TOPS_CELL` cells across the ground from `lo`, `w` cells along x and
/// `h` along z, the height (world y) of the highest drawn surface over each cell (minus infinity over none); the tallest of all; and
/// the placements left out of them (`LEFT_OUT`).
struct Tops {
    lo: Vec2,
    w: usize,
    h: usize,
    cells: Vec<f32>,
    tallest: Option<Top>,
    left_out: Vec<Out>,
}

impl Tops {
    /// The tops of the models a level draws: each placement with a model, its parts' drawn geosets (`level_scene::visible`) placed
    /// through their joints at rest (`WeaponModel::load`, as `level_scene::spawn_level` draws them) and put by the placement's
    /// transform, each triangle laid on the grid (`Tops::lay`). Left out: the spawn-triggers' templates, which aren't in the world (as
    /// `spawn_level` leaves them out; their pickups are drawn hidden), the choppers, which fly, and the types of `LEFT_OUT` (the jungle's
    /// giant tree: the product owner's cap near the pads), whose boxes are kept for the log. Each archetype's model is read once.
    fn of(level: &Level, game: &Game) -> Tops {
        let templates = level.spawn_templates();
        let mut models: std::collections::HashMap<u32, Vec<[Vec3; 3]>> = std::collections::HashMap::new();
        let mut placed: Vec<(usize, [Vec3; 3])> = vec![];
        let mut left_out = vec![];
        for (index, o) in level.objects.iter().enumerate() {
            let Some(arch) = o.archetype.filter(|_| o.kind != CHOPPER && !templates.contains(&o.name)) else { continue };
            let tris = models.entry(arch).or_insert_with(|| {
                let Ok(m) = WeaponModel::load(game, arch) else { return vec![] };
                m.parts.iter().flat_map(|p| p.geosets.iter().filter(|g| bf_viewer::level_scene::visible(game, g)).flat_map(move |g| {
                    let at = |i: u32| g.positions.get(i as usize).map(|v| p.offset + p.rotation * Vec3::from(*v));
                    g.indices.chunks_exact(3).filter_map(move |t| Some([at(t[0])?, at(t[1])?, at(t[2])?]))
                })).collect()
            });
            let world = tris.iter().map(|t| t.map(|v| o.transform.transform_point3(v)));
            if LEFT_OUT.contains(&o.kind) {
                let (lo, hi) = world.flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
                if lo.y <= hi.y {
                    left_out.push(Out { object: index, lo, hi });
                }
                continue;
            }
            placed.extend(world.map(|t| (index, t)));
        }
        let (lo, hi) = placed.iter().flat_map(|(_, t)| t.iter()).fold((Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                                                                     |(lo, hi), v| (lo.min(v.xz()), hi.max(v.xz())));
        let (w, h) = if placed.is_empty() { (0, 0) } else { (((hi.x - lo.x) / TOPS_CELL) as usize + 1, ((hi.y - lo.y) / TOPS_CELL) as usize + 1) };
        let mut tops = Tops { lo, w, h, cells: vec![f32::NEG_INFINITY; w * h], tallest: None, left_out };
        for (object, t) in &placed {
            tops.lay(t);
            let y = t[0].y.max(t[1].y).max(t[2].y);
            if tops.tallest.is_none_or(|top| y > top.y) {
                tops.tallest = Some(Top { y, object: *object });
            }
        }
        tops
    }

    /// The triangle `t` (world) laid on the grid: each cell takes the highest of its height over the cell's middle (where the middle
    /// is under it), over points along its edges every half a cell, and at its corners, so a small triangle or one standing on its edge
    /// (a wall, a billboard) is laid where it stands.
    fn lay(&mut self, t: &[Vec3; 3]) {
        for (k, a) in t.iter().enumerate() {
            let b = t[(k + 1) % 3];
            let n = ((b.xz() - a.xz()).length() / (TOPS_CELL / 2.0)).ceil().max(1.0) as usize;
            for i in 0..n {
                self.put(a.lerp(b, i as f32 / n as f32));
            }
        }
        let (a, b, c) = (t[0].xz(), t[1].xz(), t[2].xz());
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 1e-6 {
            return;
        }
        let cell = |v: f32, lo: f32| ((v - lo) / TOPS_CELL).floor().max(0.0) as usize;
        let (x0, x1) = (cell(a.x.min(b.x).min(c.x), self.lo.x), cell(a.x.max(b.x).max(c.x), self.lo.x).min(self.w - 1));
        let (z0, z1) = (cell(a.y.min(b.y).min(c.y), self.lo.y), cell(a.y.max(b.y).max(c.y), self.lo.y).min(self.h - 1));
        for z in z0..=z1 {
            for x in x0..=x1 {
                let p = self.lo + (Vec2::new(x as f32, z as f32) + 0.5) * TOPS_CELL;
                let (u, v) = ((p - a).perp_dot(c - a) / area, (b - a).perp_dot(p - a) / area);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    let y = t[0].y + u * (t[1].y - t[0].y) + v * (t[2].y - t[0].y);
                    let i = z * self.w + x;
                    self.cells[i] = self.cells[i].max(y);
                }
            }
        }
    }

    /// The point `p` put in its cell: the cell's top raised to its height.
    fn put(&mut self, p: Vec3) {
        let (x, z) = (((p.x - self.lo.x) / TOPS_CELL).floor(), ((p.z - self.lo.y) / TOPS_CELL).floor());
        if x >= 0.0 && z >= 0.0 && (x as usize) < self.w && (z as usize) < self.h {
            let i = z as usize * self.w + x as usize;
            self.cells[i] = self.cells[i].max(p.y);
        }
    }

    /// The top of the drawn scenery within `reach` of `at` across the ground (the cells whose middles are within `reach` and half a
    /// cell's diagonal of it); None where nothing is drawn there.
    fn over(&self, at: Vec2, reach: f32) -> Option<f32> {
        let r = reach + TOPS_CELL * std::f32::consts::FRAC_1_SQRT_2;
        // (the cells along one axis whose middles can be within `r`: none where it is off the grid)
        let span = |v: f32, lo: f32, n: usize| {
            let a = ((v - r - lo) / TOPS_CELL).floor().max(0.0);
            let b = ((v + r - lo) / TOPS_CELL).floor().min(n as f32 - 1.0);
            a as usize..(b + 1.0).max(a) as usize
        };
        let mut top = f32::NEG_INFINITY;
        for z in span(at.y, self.lo.y, self.h) {
            for x in span(at.x, self.lo.x, self.w) {
                let p = self.lo + (Vec2::new(x as f32, z as f32) + 0.5) * TOPS_CELL;
                if p.distance(at) <= r {
                    top = top.max(self.cells[z * self.w + x]);
                }
            }
        }
        top.is_finite().then_some(top)
    }
}

/// What a step of a flight met (`Flight::travel`): the deepest push out of what its body met (how far, and the way), the pushes'
/// sum (how far they moved it, all told: two banks it is wedged between push it up between them, each from its side), whether a floor
/// pushed its gear up, and whether the map's edge held it back (`edge_held`).
#[derive(Clone, Copy, Debug, Default)]
struct Touch {
    body: Option<(f32, Vec3)>,
    push: Vec3,
    gear: bool,
    edge: bool,
}

impl Touch {
    /// Whether the frame's pushes, summed, held it up within `lean` (radians) of straight up.
    fn held_up(&self, lean: f32) -> bool {
        self.push.length() > 1e-5 && self.push.normalize().y >= lean.cos()
    }

    /// How far the frame's pushes, summed, lean from straight up (degrees; 180 straight down, 90 with none), for the log.
    fn lean(&self) -> f32 {
        if self.push.length() > 1e-5 { self.push.normalize().y.clamp(-1.0, 1.0).acos().to_degrees() } else { 90.0 }
    }
}

/// A chopper set down on the ground (`settle`): its origin and its tilt (the world's turn of its up onto the ground's), how steep the
/// ground is (radians) and the floors' heights under its three feet.
#[derive(Clone, Copy, Debug)]
struct Settled {
    origin: Vec3,
    tilt: Quat,
    slope: f32,
    floors: [f32; 3],
}

/// How a flight came down (`fly`): settled on its three feet (`settle`); held up by the ground under its hull, its feet short of it (a
/// hump under it, or two banks it is wedged between), set down as it rests; or held still from under it for `STALL_TIME` with no stick
/// input (`idle`) where it can't settle (its gear on ground too steep, a foot over no floor, its hull caught), set down as it is.
#[derive(Clone, Copy, Debug)]
enum Down {
    Gear(Settled),
    Body,
    Stall,
}

/// The engine loop of a flight while it sounds: its voice (none under BF_MUTE), its own volume now and when it was last logged.
struct EngineSound {
    voice: Option<Entity>,
    own: f32,
    logged: f32,
}

/// An engine loop stopped, fading out: its voice, its own volume when it stopped and the time left (s).
struct Fading {
    voice: Option<Entity>,
    own: f32,
    left: f32,
}

/// A chopper that has been flown (made at its pilot's first frame in it): where it is and how it moves, its engine's spool, its sound
/// and its beacons. Its place is `origin`, its heading `yaw` (the player's convention: heading (-sin, -cos)) and its `tilt` (the world's
/// turn applied after the heading: its pitch and bank in the air, the ground's lean on it), so its rotation is `tilt` x Ry(`yaw`).
struct Flight {
    /// the chopper (its measure; a copy)
    vehicle: Vehicle,
    gear: Gear,
    phase: Phase,
    origin: Vec3,
    yaw: f32,
    tilt: Quat,
    /// Present only for the pilot using #1006. Classic keeps its original steering path.
    aim: Option<flight_aim::Aim>,
    /// its velocity (m/s), its turn (radians a second, left positive) and the last step's pull across the ground (m/s^2)
    velocity: Vec3,
    yaw_rate: f32,
    accel: Vec3,
    /// the engine's spool (0 still, 1 running)
    spool: f32,
    /// what the pilot pushed in the last step (None: nobody at its controls)
    pushed: Option<Controls>,
    /// how high its lowest foot is over the ground under it (m: `Ground::gear`), for its pilot's HUD (#1036)
    height: f32,
    /// its collision made movable (at its first lift-off), or refused (it isn't flown)
    movable: bool,
    refused: bool,
    /// where it was last put (None before its first lift-off): one moved by another since (the map editor) is taken up from there
    written: Option<Mat4>,
    /// broken, destroyed or gone: flown no more
    over: bool,
    /// the log's notes, each said once until it changes: the ground under it too steep to land on, the ceiling reached; and the map's
    /// edge met, said once a flight (until it lands)
    steep: bool,
    capped: bool,
    edged: bool,
    /// held still from under it where it can't settle (`STALL_TIME`): where it was first held and for how long (s)
    stall: Option<(Vec3, f32)>,
    engine: Option<EngineSound>,
    beacons: Vec<Entity>,
}

impl Flight {
    /// A flight of chopper `v` from where it is now (`Vehicle::place`), on its gear.
    fn new(v: Vehicle, gear: Gear) -> Flight {
        let mut f = Flight { vehicle: v, gear, phase: Phase::Landed, aim: None, origin: Vec3::ZERO, yaw: 0.0, tilt: Quat::IDENTITY, velocity: Vec3::ZERO, yaw_rate: 0.0,
                             accel: Vec3::ZERO, spool: 0.0, pushed: None, height: 0.0, movable: false, refused: false, written: None, over: false, steep: false,
                             capped: false, edged: false, stall: None, engine: None, beacons: vec![] };
        f.take_up(f.vehicle.place());
        f
    }

    /// Its level object.
    fn object(&self) -> u32 {
        self.vehicle.object as u32
    }

    /// Where it is put from `at` (its placement), still.
    fn take_up(&mut self, at: Mat4) {
        let (_, rotation, origin) = at.to_scale_rotation_translation();
        self.origin = origin;
        self.yaw = vehicles::heading_yaw(rotation * Vec3::NEG_Z);
        self.tilt = (rotation * Quat::from_rotation_y(self.yaw).inverse()).normalize();
        self.velocity = Vec3::ZERO;
        self.yaw_rate = 0.0;
        self.accel = Vec3::ZERO;
    }

    /// Its rotation: `tilt` x Ry(`yaw`).
    fn rotation(&self) -> Quat {
        self.tilt * Quat::from_rotation_y(self.yaw)
    }

    /// Its placement now.
    fn transform(&self) -> Transform {
        Transform::from_translation(self.origin).with_rotation(self.rotation())
    }

    /// Its speed across the ground (m/s).
    fn across(&self) -> f32 {
        Vec2::new(self.velocity.x, self.velocity.z).length()
    }

    /// Its nose's angle over level and its bank (degrees: the right wing down positive), for the log.
    fn attitude(&self) -> (f32, f32) {
        let r = self.rotation();
        ((r * Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin().to_degrees(), -(r * Vec3::X).y.clamp(-1.0, 1.0).asin().to_degrees())
    }

    /// The ground under it on the arena `a` (`Ground`), with the map's scenery's tops `tops` (None: not measured) for its ceiling.
    fn ground(&self, a: &world::Arena, tops: Option<&Tops>) -> Ground {
        let own = [self.object()];
        let floor = |p: Vec3| a.floor_below_except(p.x, p.z, p.y + FOOT_REACH, world::Body::Player, &own).map(|f| f.0);
        let rot = self.rotation();
        let feet = self.gear.feet.map(|f| self.origin + rot * f);
        let floors = feet.map(floor);
        let gear = feet.iter().zip(&floors).filter_map(|(p, f)| f.map(|y| p.y - y)).fold(f32::INFINITY, f32::min);
        let under = floor(self.origin);
        let over = under.map_or(f32::INFINITY, |y| self.origin.y - y);
        let plane = (floors.iter().all(Option::is_some)).then(|| {
            let p = std::array::from_fn::<Vec3, 3, _>(|i| Vec3::new(feet[i].x, floors[i].unwrap_or(0.0), feet[i].z));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
            if n.y < 0.0 { -n } else { n }
        });
        let top = tops.and_then(|t| t.over(self.origin.xz(), TOPS_REACH));
        Ground { gear, over, plane, top, lid: lid(under, top) }
    }

    /// The step's turn, velocity and attitude by `dt` (s) with the controls `c` (None: nobody at them) over the ground `g`: the turn
    /// follows the stick's after `TURN_LAG`; across the ground the velocity heads for the stick's along its heading at `ACCEL` (`BRAKE`
    /// where that is slower); up and down for the triggers' at `LIFT_ACCEL` (a descent with nobody at the controls; slowed for the
    /// landing within `LAND_ASSIST` of the ground; no climb past the ground's `lid`, the climb easing off at `LIFT_ACCEL` to stop there);
    /// the pitch from the speed and the pull and the bank from the turn, near the ground and slow the ground's lean, followed after
    /// `TILT_LAG`. **Invented**, all of it.
    fn steer(&mut self, c: Option<Controls>, g: &Ground, dt: f32) {
        let Some(push) = c else {
            // Without a pilot the rotor supplies neither lift nor horizontal braking.
            self.velocity.y -= flight_aim::GRAVITY * dt;
            self.accel = Vec3::ZERO;
            self.yaw_rate = 0.;
            return;
        };
        // the turn
        let want_rate = -push.turn * TURN_RATE * if self.aim.is_some() { flight_aim::TURN_SCALE } else { 1. };
        self.yaw_rate += (want_rate - self.yaw_rate) * (1.0 - (-dt / TURN_LAG).exp());
        self.yaw = super::turrets::wrap(self.yaw + self.yaw_rate * dt);
        // across the ground
        let heading = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
        let want = heading * if push.forward >= 0.0 { push.forward * TOP_SPEED } else { push.forward * BACK_SPEED };
        // With rifle aim the tilted rotor supplies the horizontal pull. Turning banks right,
        // while the pedals give a stronger independent side pull even without yaw.
        let (boost, lift) = self.aim.map_or((0., push.climb), |a| a.dive_power(push.climb, g.gear, 12.));
        let want = if let Some(aim) = self.aim {
            let right = heading.cross(Vec3::Y);
            let side = (aim.slide * 0.75 + aim.roll * 0.25).clamp(-1., 1.);
            (want + right * side * BACK_SPEED).clamp_length_max(TOP_SPEED) + heading * (boost * CLIMB_SPEED)
        } else { want };
        let across = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let rate = if want.length() > across.length() { ACCEL } else { BRAKE };
        let dv = (want - across).clamp_length_max(rate * dt);
        self.accel = dv / dt.max(1e-6);
        // up and down
        let mut want_vy = if push.climb >= 0.0 { lift * CLIMB_SPEED } else { push.climb * DESCENT_SPEED };
        if let Some(a) = self.aim {
            // At vertical pitch trade forward travel for a 12 m/s dive. Start recovery
            // well above the gear so the rotor and nose have time to level (Reloaded tuning).
            want_vy -= 9.8 * a.dive() * ((g.gear - 10.) / 14.).clamp(0., 1.);
            want_vy -= a.sink() * (g.gear / LAND_ASSIST).clamp(0., 1.);
        }
        if want_vy < 0.0 && g.gear < LAND_ASSIST {
            want_vy = want_vy.max(-(LAND_SPEED + (DESCENT_SPEED - LAND_SPEED) * g.gear.max(0.0) / LAND_ASSIST));
        }
        // (the lid: no climb at or past it, and under it no faster than stops there at `LIFT_ACCEL`)
        if want_vy > 0.0 {
            want_vy = want_vy.min((2.0 * LIFT_ACCEL * (g.lid - self.origin.y).max(0.0)).sqrt());
        }
        let vy = self.velocity.y + (want_vy - self.velocity.y).clamp(-LIFT_ACCEL * dt, LIFT_ACCEL * dt);
        self.velocity = Vec3::new(across.x + dv.x, vy, across.z + dv.z);
        // the attitude: the nose with the speed and the pull, the bank with the turn
        let along = self.velocity.dot(heading);
        let pull = self.accel.dot(heading);
        let pitch = (-(along / TOP_SPEED) * PITCH_SPEED - (pull / ACCEL) * PITCH_ACCEL).clamp(-PITCH_MAX, PITCH_MAX);
        let speed = (self.across() / TOP_SPEED).min(1.0);
        let roll = ((self.yaw_rate / TURN_RATE) * ROLL_MAX * (ROLL_HOVER + (1.0 - ROLL_HOVER) * speed)).clamp(-ROLL_MAX, ROLL_MAX);
        let (pitch, roll) = self.aim.map_or((pitch, roll), |a| (-a.nose(PITCH_MAX, g.gear, 12.), -a.roll * ROLL_MAX));
        let turn = Quat::from_rotation_y(self.yaw);
        let mut want_tilt = turn * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll) * turn.inverse();
        // (near the ground and slow it comes level with the ground under it, where that is one it can land on)
        if let Some(n) = g.plane.filter(|n| g.gear < LAND_ASSIST && n.y >= MAX_SLOPE.cos()) {
            let k = (1.0 - g.gear.max(0.0) / LAND_ASSIST) * (1.0 - speed);
            want_tilt = want_tilt.slerp(Quat::from_rotation_arc(Vec3::Y, n), k);
        }
        self.tilt = self.tilt.slerp(want_tilt, 1.0 - (-dt / TILT_LAG).exp()).normalize();
    }

    /// The step's move by `dt` (s) on the arena `a`, its velocity cut into moves of `MAX_STEP` at most: each held to the map's ground
    /// (`edge_held`), then its body pushed out of the faces it meets (`push_out`, sliding along them) and its gear held up by the floors
    /// under its feet (`gear_lift`).
    fn travel(&mut self, a: &world::Arena, dt: f32) -> Touch {
        let own = [self.object()];
        let rot = self.rotation();
        let end = self.origin + self.velocity * dt;
        let reach = Vec3::splat(reach());
        let faces: Vec<(world::Face, Vec3, Vec3)> = a.faces_near_except(self.origin.min(end) - reach, self.origin.max(end) + reach, world::Body::Player, &own)
            .into_iter().map(|f| (f, f.v[0].min(f.v[1]).min(f.v[2]), f.v[0].max(f.v[1]).max(f.v[2]))).collect();
        let steps = ((self.velocity.length() * dt) / MAX_STEP).ceil().max(1.0);
        let h = dt / steps;
        let mut touch = Touch::default();
        let floored = |p: Vec3| a.floor_below_except(p.x, p.z, p.y + FOOT_REACH, world::Body::Player, &own).is_some();
        for _ in 0..steps as usize {
            let before = self.origin;
            self.origin += self.velocity * h;
            touch.edge |= edge_held(before, &mut self.origin, &mut self.velocity, floored);
            if let Some((p, moved)) = push_out(&mut self.origin, &mut self.velocity, rot, &faces) {
                touch.body = Some(touch.body.map_or(p, |b: (f32, Vec3)| if p.0 > b.0 { p } else { b }));
                touch.push += moved;
            }
            let lift = self.gear_lift(a, rot);
            if lift > 0.0 {
                self.origin.y += lift;
                self.velocity.y = self.velocity.y.max(0.0);
                touch.gear = true;
            }
        }
        touch
    }

    /// How far the floors under its feet are over the feet (m, the most; 0 where none is): what holds its gear up.
    fn gear_lift(&self, a: &world::Arena, rot: Quat) -> f32 {
        let own = [self.object()];
        self.gear.feet.iter().filter_map(|f| {
            let p = self.origin + rot * *f;
            a.floor_below_except(p.x, p.z, p.y + FOOT_REACH, world::Body::Player, &own).map(|(y, _)| y - p.y)
        }).fold(0.0, f32::max)
    }
}

/// The map's edge (**Reloaded's own**): a chopper that has the map's ground under it (a floor under its origin, `floored`) isn't let
/// past where it has none, so it doesn't fly out over the void round a map (sdm_e10's ground ends about 100 m south-east of
/// fv_chopper_2's pad and 172 m north of it, at z 128, and past it there is only fog: #562's first flights). Its move from `before` to
/// `origin` is held to the ground: kept along x or along z alone where either keeps a floor
/// under it (it slides along the edge, its velocity across the edge taken off), else its move across the ground undone and that velocity
/// gone. One already over no floor (moved there by the map editor) moves as it likes. Whether it held it back.
fn edge_held(before: Vec3, origin: &mut Vec3, velocity: &mut Vec3, floored: impl Fn(Vec3) -> bool) -> bool {
    if floored(*origin) || !floored(before) {
        return false;
    }
    let along_x = Vec3::new(origin.x, origin.y, before.z);
    let along_z = Vec3::new(before.x, origin.y, origin.z);
    if origin.x != before.x && floored(along_x) {
        *origin = along_x;
        velocity.z = 0.0;
    } else if origin.z != before.z && floored(along_z) {
        *origin = along_z;
        velocity.x = 0.0;
    } else {
        *origin = Vec3::new(before.x, origin.y, before.z);
        velocity.x = 0.0;
        velocity.z = 0.0;
    }
    true
}

/// A chopper's stall (`Flight::stall`: where it was first held still and for how long) after a step of `dt` (s) that left it at
/// `origin`, `held` still from under it there or not: held, the time grows while it stays within `STALL_REACH` of where it was first
/// held and starts again from where it is once it has moved further; not held, there is none.
fn stalled(stall: Option<(Vec3, f32)>, origin: Vec3, held: bool, dt: f32) -> Option<(Vec3, f32)> {
    held.then(|| stall.filter(|(at, _)| at.distance(origin) <= STALL_REACH).map_or((origin, 0.0), |(at, t)| (at, t + dt)))
}

/// Whether the controls `c` (None: nobody at them) give no stick input at all: the left stick let go and nobody climbing (the descent's
/// trigger may be held). A let-go stick reads 0 (`Pad::drive`'s dead zone; the keys and BF_TEST_PILOT give 0 let go). Only an idle
/// chopper stalls (`STALL_TIME`): **Reloaded's own** (#562's review: a pilot easing forward into a hillside on mp6 was set down there,
/// its gear 21 m over the floor).
fn idle(c: Option<Controls>) -> bool {
    c.is_none_or(|c| c.climb <= 0.0 && c.forward == 0.0 && c.turn == 0.0)
}

/// How far from a chopper's origin (m) its body's spheres reach at most: what the faces round it are gathered within.
fn reach() -> f32 {
    SPHERES.iter().map(|(c, r)| c.length() + r).fold(0.0, f32::max)
}

/// Pushes the chopper at `origin` turned `rot` out of `faces` (each with its box): over `PUSH_PASSES` passes, the deepest of its
/// `SPHERES` into a face (a one-sided face from its front alone) out along the way from the face's nearest point, and the velocity into
/// that way taken off (it slides along). The first pass's push (how deep, the way) and the passes' pushes summed, if any met.
fn push_out(origin: &mut Vec3, velocity: &mut Vec3, rot: Quat, faces: &[(world::Face, Vec3, Vec3)]) -> Option<((f32, Vec3), Vec3)> {
    let mut first = None;
    let mut moved = Vec3::ZERO;
    for _ in 0..PUSH_PASSES {
        let mut deepest: Option<(f32, Vec3)> = None;
        for &(centre, r) in &SPHERES {
            let c = *origin + rot * centre;
            for (f, lo, hi) in faces {
                if (c - Vec3::splat(r)).cmpgt(*hi).any() || (c + Vec3::splat(r)).cmplt(*lo).any() {
                    continue;
                }
                if !f.two_sided && (c - f.v[0]).dot(f.n) < 0.0 {
                    continue;
                }
                let d = c - super::ragdoll::closest_on_triangle(c, f.v);
                let dist = d.length();
                if dist >= r {
                    continue;
                }
                let way = if dist > 1e-4 { d / dist } else { f.n };
                if deepest.is_none_or(|(dd, _)| r - dist > dd) {
                    deepest = Some((r - dist, way));
                }
            }
        }
        let Some((depth, way)) = deepest else { break };
        *origin += way * depth;
        moved += way * depth;
        let into = velocity.dot(way);
        if into < 0.0 {
            *velocity -= way * into;
        }
        first.get_or_insert((depth, way));
    }
    first.map(|f| (f, moved))
}

/// A chopper with its feet `feet` (its frame), heading `yaw`, set down from `origin` and `tilt` on the floors `floor` gives under points
/// (the height of the floor under a point, looked for from `FOOT_REACH` over it): over `SETTLE_PASSES` passes, its up turned onto the
/// plane through the floors under its three feet and its feet's middle put on that plane's. None where a foot has no floor under it, or
/// the plane is steeper than `MAX_SLOPE`. **Reloaded's own**: the game's choppers never land.
fn settle(feet: &[Vec3; 3], yaw: f32, origin: Vec3, tilt: Quat, floor: impl Fn(Vec3) -> Option<f32>) -> Option<Settled> {
    let turn = Quat::from_rotation_y(yaw);
    let (mut rot, mut origin, mut out) = (tilt * turn, origin, None);
    let middle = (feet[0] + feet[1] + feet[2]) / 3.0;
    for _ in 0..SETTLE_PASSES {
        let world = feet.map(|f| origin + rot * f);
        let mut p = [Vec3::ZERO; 3];
        for (k, w) in world.iter().enumerate() {
            p[k] = Vec3::new(w.x, floor(*w)?, w.z);
        }
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let n = if n.y < 0.0 { -n } else { n };
        if n.y < MAX_SLOPE.cos() {
            return None;
        }
        let tilt = Quat::from_rotation_arc(Vec3::Y, n);
        rot = tilt * turn;
        origin = (p[0] + p[1] + p[2]) / 3.0 - rot * middle;
        out = Some(Settled { origin, tilt, slope: n.y.clamp(-1.0, 1.0).acos(), floors: [p[0].y, p[1].y, p[2].y] });
    }
    out
}

/// The map's flights (each chopper flown since the map began) and BF_TEST_PILOT's entries, the engine loops fading out and the beacons
/// dying down. The map's (`leave_map`).
#[derive(Resource, Default)]
pub(super) struct Fleet {
    flights: Vec<Flight>,
    hook: Option<Vec<(f32, Controls)>>,
    /// Space counts as the climb (#826, `space_climbs`): pressed on a running frame with the player at a chopper's controls and his keys
    /// his own, and held since; a paused frame lets it go
    space: bool,
    fading: Vec<Fading>,
    dimming: Vec<(Entity, f32)>,
    /// the tops of the map's scenery (`Tops::of`), once measured (`Fleet::measure`)
    tops: Option<Tops>,
}

/// What a chopper's instruments read (`Fleet::reading`): its speed across the ground (m/s), how high its lowest foot is over the ground under it (m; None
/// over none), and whether it is keeping itself where it is: in the air with nothing pushed that would move it, so stopping, or stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reading {
    pub speed: f32,
    pub height: Option<f32>,
    pub hovers: bool,
}

impl Fleet {
    /// What the instruments of the chopper that is level object `object` read, for its pilot's HUD (#1036, play_flight_hud.rs). None if nobody has flown
    /// it (`fly` makes its flight in its pilot's first frame).
    pub(super) fn reading(&self, object: u32) -> Option<Reading> {
        let f = self.flights.iter().find(|f| f.object() == object)?;
        let let_go = f.pushed.is_some_and(|c| c.climb == 0.0 && c.forward == 0.0)
            && f.aim.is_none_or(|a| a.pitch == 0. && a.roll.abs() < 0.01 && a.slide == 0.);
        Some(Reading { speed: f.across(), height: f.height.is_finite().then_some(f.height.max(0.0)), hovers: f.phase == Phase::Flying && let_go })
    }

    /// Whether the map has a chopper: the tops of its scenery have been measured, at its start (`measure`) or for the first flight.
    pub(super) fn on_map(&self) -> bool {
        self.tops.is_some()
    }

    /// The tops of the map's scenery measured (`Tops::of`) if they haven't been on this map (at the map's start, `measure`, on a map
    /// with a chopper; else at the first flight). BF_VEHICLE_LOG says how they came out.
    fn measure(&mut self, level: Option<&Level>, game: &Game, now: f32) {
        if self.tops.is_some() {
            return;
        }
        let started = std::time::Instant::now();
        let tops = level.map_or(Tops { lo: Vec2::ZERO, w: 0, h: 0, cells: vec![], tallest: None, left_out: vec![] }, |l| Tops::of(l, game));
        if std::env::var("BF_VEHICLE_LOG").is_ok() {
            let ms = started.elapsed().as_secs_f64() * 1e3;
            match (tops.tallest, level) {
                (Some(t), Some(l)) => {
                    let o = &l.objects[t.object];
                    let held = tops.cells.iter().filter(|y| y.is_finite()).count();
                    // (the placements whose tops don't count: `LEFT_OUT`)
                    let out: Vec<String> = tops.left_out.iter().map(|x| {
                        let o = &l.objects[x.object];
                        format!("h_{:08x} (type h_{:08x}) at {:.2}, drawn from y {:.2} to {:.2} over x {:.1}..{:.1}, z {:.1}..{:.1}", o.name, o.kind,
                                o.transform.w_axis.truncate(), x.lo.y, x.hi.y, x.lo.x, x.hi.x, x.lo.z, x.hi.z)
                    }).collect();
                    let out = if out.is_empty() { String::new() } else { format!("; its tops not counted: {}", out.join("; ")) };
                    println!("t {now:.2}: the map's scenery measured: its tops on a {TOPS_CELL} m grid of {} by {} cells from {:.1} ({held} of them under a drawn \
                              surface), the tallest h_{:08x} (type h_{:08x}) at {:.2}, its top at y {:.2}{out}: a chopper climbs to {CLEARANCE} m over the \
                              scenery within {TOPS_REACH} m of it, or {CEILING} m over the floor under it, the higher (measured in {ms:.0} ms)", tops.w, tops.h,
                             tops.lo, o.name, o.kind, o.transform.w_axis.truncate(), t.y);
                }
                _ => println!("t {now:.2}: the map's scenery measured: none drawn: a chopper climbs to {CEILING} m over the floor under it (measured in {ms:.0} ms)"),
            }
        }
        self.tops = Some(tops);
    }
}

/// At the start of a map with a chopper (#562): the tops of its scenery measured (`Fleet::measure`), so the first flight doesn't wait
/// on them.
fn measure(mut fleet: ResMut<Fleet>, game: Option<Res<GameData>>, map: Option<Res<MapLevel>>, player: Option<Res<Player>>) {
    let (Some(game), Some(map)) = (game, map) else { return };
    let Some(level) = map.0.as_ref().filter(|l| l.objects.iter().any(|o| o.kind == CHOPPER)) else { return };
    fleet.measure(Some(level), &game.0, player.map_or(0.0, |p| p.sim_time));
}

/// The frame's flight: a flight made for the chopper the player has got into (`Flight::new`: its gear read from its model); each flight
/// that hasn't ended stepped. The engine spools up while its pilot is in it or it is in the air and down after; one on its gear lifts off
/// when the pilot climbs with the engine spooled up to `LIFT_SPOOL` (its collision made movable then, `Arena::movable`; refused, with a
/// warning, for one whose collision can't move); one in the air is steered (`Flight::steer`: the pilot's controls, or none, a dead pilot's: it comes down),
/// moved (`Flight::travel`), and set down on its gear where a foot touches the ground (`settle`), or as it rests where the ground under
/// its hull holds it up (`Down::Body`), or as it is where it has been held still from under it for `STALL_TIME` with no stick input
/// (`idle`) without settling (`Down::Stall`); its collision, model and scenery record put where it is (play_moving.rs `move_placed`).
/// One someone else has moved since it last moved (the map editor) is taken up from there. A chopper broken, destroyed or taken out of
/// the world, or fallen under its floor, is flown no more. Nothing under a pause. The choppers off their gear are noted for the prompt
/// and the leave (`ALOFT`); the pilot its break would spare, for the break (`PILOTS`). BF_VEHICLE_LOG logs each step and each event.
#[allow(clippy::too_many_arguments)]
fn fly(aim_input: flight_aim::Input, mut fleet: ResMut<Fleet>, ctl: Res<VehicleControl>, time: Res<Time>, player: Res<Player>, mut pad: ResMut<Pad>, keys: Res<ButtonInput<KeyCode>>,
       pads: Query<&Gamepad>, blocks: driving::Blocks, (game, map): (Res<GameData>, Res<MapLevel>), roots: driving::Roots,
       mut transforms: Query<&mut Transform>, mut scenery: ResMut<super::scenery::Scenery>) {
    let Some(arena) = world::arena() else { return };
    let now = player.sim_time;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let fleet = &mut *fleet;
    let piloted = ctl.piloted().cloned();
    if let Some(v) = piloted.as_ref().filter(|v| !fleet.flights.iter().any(|f| f.object() == v.object as u32)) {
        let f = Flight::new(v.clone(), Gear::of(&game.0, Some(v.arch)));
        if log {
            let (pitch, bank) = f.attitude();
            println!("t {now:.2}: {} (object {}) is flown: on its gear at {:.2}, heading {:.1}, pitch {pitch:+.1} bank {bank:+.1}; its feet at {:.2?}, the engine \
                      at {:.2}, the nose at {:.2} ({} of the 5 points from the model's hardpoints); hull x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}; \
                      {} body spheres reaching {:.1} m", vehicles::name_of(v.name), v.object, f.origin, f.yaw.to_degrees(), f.gear.feet, f.gear.engine,
                     f.gear.nose, f.gear.found, v.hull.lo.x, v.hull.hi.x, v.hull.lo.y, v.hull.hi.y, v.hull.lo.z, v.hull.hi.z, SPHERES.len(), reach());
        }
        fleet.flights.push(f);
    }
    let dt = frame_dt(&time);
    // (Space's climb, #826: from a press made at the controls, on a running frame with the keys the pilot's, while it is held; a frame
    // under the pause lets it go, so the Space that resumes the game, held on, climbs nothing)
    let flies = piloted.is_some() && vehicles::parks(&player) && !player.dead;
    let at_controls = dt > 0.0 && flies && blocks.held() == Held::None;
    fleet.space = space_climbs(fleet.space, &keys, at_controls);
    if dt <= 0.0 {
        return;
    }
    let hook = fly_hook(fleet.hook.get_or_insert_with(|| parse_fly(&std::env::var("BF_TEST_PILOT").unwrap_or_default())), now);
    // (the tops of the map's scenery, for the ceiling: `lid`; measured at the map's start, `measure`)
    if !fleet.flights.is_empty() {
        fleet.measure(map.0.as_ref(), &game.0, now);
    }
    let tops = fleet.tops.as_ref();
    // (the pilot's controls: the player's, with the player in the parked body, `parks`, and alive)
    let pilot = piloted.as_ref().filter(|_| flies);
    let aimed = pilot.filter(|_| !aim_input.settings.classic_flight)
        .map(|_| aim_input.read(&mut pad, &keys, &pads, now, dt, blocks.held(), hook, false));
    let pushed = pilot.filter(|_| aimed.is_none()).map(|_| controls(&mut pad, now, &keys, &pads, hook, blocks.held(), fleet.space));
    for f in fleet.flights.iter_mut().filter(|f| !f.over && !f.refused) {
        let object = f.object();
        let name = vehicles::name_of(f.vehicle.name);
        // (broken, destroyed or taken out of the world, or under its floor: it stays where it is, and its break is the scenery's)
        let ended = arena.breakable(object as usize).map(|b| if arena.is_gone(b) { "taken out of the world" } else if arena.is_dead(b) { "destroyed" }
                                                         else if arena.is_broken(b) { "broken" } else { "" }).filter(|w| !w.is_empty())
            .or_else(|| (f.vehicle.place().w_axis.y < driving::OUT_OF_WORLD).then_some("under the world's floor"));
        if let Some(why) = ended {
            f.over = true;
            if log {
                println!("t {now:.2}: {name} is {why} at {:.2}, {}: it is flown no more", f.origin, if f.phase == Phase::Flying { "in the air" } else { "on the ground" });
            }
            continue;
        }
        let mine = piloted.as_ref().is_some_and(|v| v.object as u32 == object);
        // (whom its break would spare: its pilot while he is in it; one destroyed with him in it keeps him, above: `PILOTS`)
        set_pilot(f.vehicle.name, if mine { vehicles::driver() } else { None });
        let c = if let Some(input) = aimed.filter(|_| mine) {
            if f.phase == Phase::Landed { f.aim = None; }
            Some(f.aim.get_or_insert_with(default).step(input, dt, 0.))
        } else {
            f.aim = None;
            if mine { pushed } else { None }
        };
        if f.pushed.is_some() && c.is_none() && f.phase == Phase::Flying && log {
            println!("t {now:.2}: {name} has nobody at its controls in the air at {:.2}: it comes down on its own", f.origin);
        }
        f.pushed = c;
        // the engine: running while its pilot is in it, or while it is in the air; still once it is down with nobody in it
        f.spool = if mine || f.phase == Phase::Flying { (f.spool + dt / SPOOL_UP).min(1.0) } else { (f.spool - dt / SPOOL_DOWN).max(0.0) };
        // (moved by another since it last moved: the map editor's move; taken up from there, still)
        if let Some(at) = f.written.zip(arena.moving_place(object)).filter(|(w, at)| w != at).map(|(_, at)| at) {
            f.take_up(at);
            f.phase = Phase::Flying;
            if log {
                println!("t {now:.2}: {name} was moved by another: taken up at {:.2}", f.origin);
            }
        }
        // the lift-off: the climb held with the engine spooled up
        if f.phase == Phase::Landed {
            if c.is_none_or(|c| c.climb <= 0.0) || f.spool < LIFT_SPOOL || !scenery.is_ready() {
                continue;
            }
            if !f.movable {
                if let Err(why) = arena.movable(object, f.vehicle.rest) {
                    warn!("{name} can't be flown: its collision can't be made to move ({why:?})");
                    f.refused = true;
                    continue;
                }
                f.movable = true;
            }
            f.take_up(f.vehicle.place());
            f.phase = Phase::Flying;
            if log {
                println!("t {now:.2}: {name} lifts off at {:.2}, heading {:.1}, the engine spooled to {:.2}", f.origin, f.yaw.to_degrees(), f.spool);
            }
        }
        // the step: steered, moved, and set down where its gear touches the ground
        let g = f.ground(&arena, tops);
        f.steer(c, &g, dt);
        // (at its ceiling, `lid`: said once until it is under it again)
        let capped = f.origin.y >= g.lid;
        if f.capped != capped {
            f.capped = capped;
            if log && capped {
                let floor = g.over.is_finite().then(|| f.origin.y - g.over);
                let why = match (floor, g.top) {
                    (Some(y), Some(t)) if t + CLEARANCE >= y + CEILING => format!("{CLEARANCE} m over the scenery within {TOPS_REACH} m of it, its top at y {t:.2}; \
                                                                                   {CEILING} m over the floor under it, y {y:.2}, is lower"),
                    (Some(y), Some(t)) => format!("{CEILING} m over the floor under it, y {y:.2}; {CLEARANCE} m over the scenery within {TOPS_REACH} m of it, its \
                                                   top at y {t:.2}, is lower"),
                    (Some(y), None) => format!("{CEILING} m over the floor under it, y {y:.2}; no scenery is drawn within {TOPS_REACH} m of it"),
                    (None, Some(t)) => format!("over no floor: {CLEARANCE} m over the scenery within {TOPS_REACH} m of it, its top at y {t:.2}"),
                    (None, None) => format!("over no floor, with no scenery drawn within {TOPS_REACH} m of it"),
                };
                println!("t {now:.2}: {name}, at y {:.2}, reaches its ceiling, y {:.2} ({why}): it climbs no higher", f.origin.y, g.lid);
            }
        }
        let touch = f.travel(&arena, dt);
        if touch.edge && !f.edged {
            f.edged = true;
            if log {
                println!("t {now:.2}: {name} meets the map's edge at {:.2} (no floor past it): held back, sliding along it where it can", f.origin);
            }
        }
        let g = f.ground(&arena, tops);
        f.height = g.gear;
        let down = c.is_none_or(|c| c.climb <= 0.0);
        // (its body held up from under it, by ground no steeper than it lands on: a hump under its hull that its feet don't reach, or two
        // banks it is wedged between, their pushes summed: `Touch::held_up`)
        let rests = touch.held_up(MAX_SLOPE);
        if c.is_none() && (g.gear <= TOUCH || rests) && f.velocity.y <= 0.05 {
            f.velocity = Vec3::ZERO;
        }
        let mut landed = None;
        if (g.gear <= TOUCH || rests) && f.velocity.y <= 0.05 && f.across() <= LAND_DRIFT && down {
            let own = [object];
            let floor = |p: Vec3| arena.floor_below_except(p.x, p.z, p.y + FOOT_REACH, world::Body::Player, &own).map(|f| f.0);
            let settled = if g.gear <= TOUCH { settle(&f.gear.feet, f.yaw, f.origin, f.tilt, floor) } else { None };
            match settled {
                Some(s) => {
                    f.origin = s.origin;
                    f.tilt = s.tilt;
                    f.height = 0.0;
                    landed = Some(Down::Gear(s));
                }
                // (set down where it rests, as it is: **Reloaded's own**, so a pilot over a hump isn't held in the air with the get-out refused)
                None if rests => landed = Some(Down::Body),
                None if !f.steep => {
                    f.steep = true;
                    if log {
                        println!("t {now:.2}: {name}'s gear touches at {:.2}, but the ground under its feet is steeper than {:.0} degrees, or a foot has no floor: \
                                  it hovers over it", f.origin, MAX_SLOPE.to_degrees());
                    }
                }
                None => {}
            }
        }
        // (held still from under it where it can't settle, with no stick input (`idle`), for `STALL_TIME`: set down as it is, **Reloaded's
        // own** (#562's review: wedged in a channel, or its gear on ground too steep, it hung in the air for good with A refused; a pilot
        // steering into a bank stays in the air))
        let held = touch.gear || g.gear <= TOUCH || touch.held_up(STALL_LEAN);
        f.stall = stalled(f.stall, f.origin, landed.is_none() && idle(c) && held, dt);
        if f.stall.is_some_and(|(_, t)| t >= STALL_TIME) {
            landed = Some(Down::Stall);
        }
        if landed.is_some() {
            f.velocity = Vec3::ZERO;
            f.yaw_rate = 0.0;
            f.accel = Vec3::ZERO;
            f.phase = Phase::Landed;
            f.steep = false;
            f.edged = false;
            f.stall = None;
        }
        let place = f.transform();
        super::moving::move_placed(&arena, object, place, driving::root_of(&roots, object), &mut transforms, &mut scenery);
        f.written = Some(place.compute_matrix());
        if log {
            let (pitch, bank) = f.attitude();
            let push = c.map_or("nobody at its controls".to_string(), |c| format!("climb {:+.2} forward {:+.2} turn {:+.2}", c.climb, c.forward, c.turn));
            let met = touch.body.map_or(String::new(), |(d, w)| format!("; its body pushed {d:.3} m out along {w:.2} (the pushes summed {:.3} m, {:.0} degrees from \
                                                                         straight up)", touch.push.length(), touch.lean()))
                + if touch.gear { "; its gear on a floor" } else { "" } + if touch.edge { "; held at the map's edge" } else { "" }
                + &f.stall.filter(|(_, t)| *t > 0.0).map_or(String::new(), |(at, t)| format!("; held still {t:.2} s, {:.2} m from {at:.2}", at.distance(f.origin)));
            println!("t {now:.2}: {name} {} at {:.2}, heading {:.1}, pitch {pitch:+.1} bank {bank:+.1}; {:.2} m/s across, {:+.2} up; the gear {:.2} m over the ground, \
                      {:.1} over the floor under it; its ceiling y {:.2}; spool {:.2}; {push}{met}", if landed.is_some() { "lands" } else { "flies" }, f.origin,
                     f.yaw.to_degrees(), f.across(), f.velocity.y, g.gear, g.over, g.lid, f.spool);
            let rest = f.vehicle.rest.w_axis.truncate();
            match landed {
                Some(Down::Gear(s)) => println!("t {now:.2}: {name} is down on its gear at {:.2} ({:.2} m from where the level put it), heading {:.1}, on ground {:.1} \
                                                 degrees steep, the floors under its feet at {:.2?}", s.origin, s.origin.distance(rest), f.yaw.to_degrees(),
                                                s.slope.to_degrees(), s.floors),
                Some(Down::Body) => println!("t {now:.2}: {name} is down on its body at {:.2} ({:.2} m from where the level put it), heading {:.1}: the ground under \
                                              its hull holds it (its body's pushes summed {:.0} degrees from straight up), its gear {:.2} m over the ground", f.origin,
                                             f.origin.distance(rest), f.yaw.to_degrees(), touch.lean(), g.gear),
                Some(Down::Stall) => println!("t {now:.2}: {name} is down as it stalled at {:.2} ({:.2} m from where the level put it), heading {:.1}: held still \
                                               from under it for {STALL_TIME} s where it can't settle ({}), set down as it is, its gear {:.2} m over the ground",
                                              f.origin, f.origin.distance(rest), f.yaw.to_degrees(),
                                              if touch.gear || g.gear <= TOUCH { "its gear on ground steeper than it lands on, or a foot over no floor".to_string() }
                                              else { format!("its body's pushes summed {:.0} degrees from straight up", touch.lean()) }, g.gear),
                None => {}
            }
        }
    }
    set_aloft(fleet.flights.iter().filter(|f| !f.over && f.phase == Phase::Flying).map(Flight::object).collect());
}

/// The engine of a chopper (`fly`'s flights): its loop, h_1f936150, while the engine turns (`Flight::spool` over 0) and the world is not
/// quiet, from the engine's hardpoint (`ENGINE_POINT`) by e16's trigger's distances and volume, its playback speed and volume with the spool
/// and the load (the speed across the ground or the climb, the more: `IDLE_VOLUME`, `LOAD_OCTAVES`, `SPOOL_OCTAVES`, **invented**); stopped
/// when it stills, faded out at once (`VOICE_FADE`) when the chopper breaks or can't be flown (`Flight::refused`) or the world goes quiet
/// (a cutscene, the map editor's edit mode, the player's death). Its voice is a looping one as the hummer's engine is
/// (play_vehicle_sound.rs: `Voice` with its class's slider, the volume set each frame, `BF_MUTE`).
#[allow(clippy::too_many_arguments)]
fn engine(mut commands: Commands, time: Res<Time>, mut fleet: ResMut<Fleet>, player: Res<Player>, game: Res<GameData>, mut cache: ResMut<SoundCache>,
          mut sources: ResMut<Assets<AudioSource>>, settings: Res<Settings>, mode: Res<State<editor::EditorMode>>,
          mut voices: Query<&mut sound_classes::Voice, With<ChopperEngine>>, sinks: Query<&AudioSink, With<ChopperEngine>>) {
    let dt = frame_dt(&time);
    let now = player.sim_time;
    let (log, mute) = (std::env::var("BF_SOUND_LOG").is_ok(), std::env::var("BF_MUTE").is_ok());
    let id = super::vehicle_sound::ENGINE;
    let quiet = script::in_cutscene() || player.dead || *mode.get() == editor::EditorMode::Edit;
    let mix = sound_classes::Mix::from_settings(&settings);
    let listener = vehicles::listener().unwrap_or(player.position);
    let fleet = &mut *fleet;
    for f in &mut fleet.fading {
        f.left -= dt;
        if let Some(voice) = f.voice {
            if let Ok(mut v) = voices.get_mut(voice) {
                v.own = f.own * (f.left / VOICE_FADE).clamp(0.0, 1.0);
            }
            if f.left <= 0.0 {
                commands.entity(voice).try_despawn();
            }
        }
    }
    fleet.fading.retain(|f| f.left > 0.0);
    for f in fleet.flights.iter_mut() {
        let name = vehicles::name_of(f.vehicle.name);
        let runs = f.spool > 0.0 && !f.over && !f.refused && !quiet;
        if !runs {
            if let Some(e) = f.engine.take() {
                if log {
                    let why = if f.over { "the chopper is broken" } else if f.refused { "the chopper can't be flown" } else if quiet { "the world is quiet" }
                              else { "the engine has stilled" };
                    println!("t={now:6.2} sound {id:08x} stops (the chopper's engine, {name}: {why})");
                }
                // (a still engine has spooled its volume away: what is left goes at once)
                fleet.fading.push(Fading { voice: e.voice, own: e.own, left: VOICE_FADE });
            }
            continue;
        }
        if f.engine.is_none() {
            let handle = cache.0.entry(id).or_insert_with(|| game.0.sounds.wav(id).map(|w| sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }))).clone();
            let class = sound_classes::voice_class(&game.0.sounds, id);
            let voice = handle.clone().filter(|_| !mute).map(|h| {
                commands.spawn((AudioPlayer::new(h), PlaybackSettings::LOOP, sound_classes::Voice::new(class, 0.0), ChopperEngine, Name::new("chopper engine"))).id()
            });
            if log {
                println!("t={now:6.2} sound {id:08x} looping (the chopper's engine, {name}){}{} [{}]",
                         match game.0.borrowed_sounds.iter().find(|b| b.0 == id) { Some((_, from)) => format!(", read from {from}'s libraries"), None => String::new() },
                         if mute { ": BF_MUTE" } else if handle.is_none() { ": no sample data" } else { "" }, sound_classes::describe(mix, class, 0.0));
            }
            f.engine = Some(EngineSound { voice, own: 0.0, logged: f32::NEG_INFINITY });
        }
        let load = (f.across() / TOP_SPEED).max(f.pushed.map_or(0.0, |c| c.climb.max(0.0))).clamp(0.0, 1.0);
        let speed = 2f32.powf(SPOOL_OCTAVES * (f.spool - 1.0) + LOAD_OCTAVES * load);
        let at = f.vehicle.place().transform_point3(f.gear.engine);
        let d = listener.distance(at);
        let gain = triggers::sounds::distance_gain(d, ENGINE_MIN, ENGINE_MAX);
        let e = f.engine.as_mut().expect("made above");
        e.own = ENGINE_VOLUME * (IDLE_VOLUME + (1.0 - IDLE_VOLUME) * load) * f.spool * gain;
        if let Some(voice) = e.voice {
            if let Ok(mut v) = voices.get_mut(voice) {
                v.own = e.own;
            }
            if let Ok(sink) = sinks.get(voice) {
                sink.set_speed(speed);
            }
        }
        if log && now - e.logged >= LOG_EVERY {
            e.logged = now;
            println!("t={now:6.2} sound {id:08x} the chopper's engine ({name}): spool {:.2}, load {load:.2}: playback speed {speed:.3} ({:+.2} oct), volume {:.2} \
                      (x {gain:.2} at {d:.1} m from the listener, e16's {ENGINE_MIN} to {ENGINE_MAX} m) [{}]", f.spool, speed.log2(), e.own,
                     sound_classes::describe(mix, sound_classes::voice_class(&game.0.sounds, id), e.own));
        }
    }
}

/// The chopper engine's voice entity.
#[derive(Component)]
pub(super) struct ChopperEngine;

/// A chopper's beacon (`beacons`).
#[derive(Component)]
struct Beacon;

/// The beacons of each chopper: e16's two `drop_light_red`s (`BEACON`, at `Gear::beacons`), lit while its engine turns (`Flight::spool`
/// over 0, the chopper neither broken nor refused: **Reloaded's own**, sdm_e10's choppers have none and e16's burn all its script long)
/// and put on it each frame, their flares riding on it (`AleEffect::with_carried`: drop_light's emitter leaves its particles in the
/// world, which a chopper at 29 m/s would leave 29 m behind in their second); switched off they die down (no new flares) and go after
/// `BEACON_FADE`. BF_VEHICLE_LOG says when.
#[allow(clippy::type_complexity)]
fn beacons(mut commands: Commands, time: Res<Time>, mut fleet: ResMut<Fleet>, mut game: ResMut<GameData>, player: Res<Player>,
           (mut ale, mut images, mut materials): (Option<ResMut<AleAssets>>, ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
           mut effects: Query<(&mut AleEffect, &mut Transform, &mut GlobalTransform), With<Beacon>>) {
    let dt = frame_dt(&time);
    let now = player.sim_time;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let fleet = &mut *fleet;
    fleet.dimming.retain_mut(|(e, left)| {
        *left -= dt;
        if *left <= 0.0 {
            commands.entity(*e).try_despawn();
        }
        *left > 0.0
    });
    for f in fleet.flights.iter_mut() {
        let name = vehicles::name_of(f.vehicle.name);
        let lit = f.spool > 0.0 && !f.over && !f.refused;
        let place = f.vehicle.place();
        let (_, rotation, _) = place.to_scale_rotation_translation();
        if lit && f.beacons.is_empty() {
            let Some(fx) = ale.as_deref_mut().and_then(|a| a.load_placed(&mut game.0, &mut images, &mut materials, BEACON)) else { continue };
            for (k, point) in f.gear.beacons().into_iter().enumerate() {
                let seed = 0x2545_F491 ^ f.object().wrapping_mul(0x85EB_CA6B) ^ (k as u32).wrapping_mul(0x9E37_79B9);
                let run = AleEffect::once(fx.clone(), BEACON_USER, seed).with_lod_sphere(Some((Vec3::ZERO, BEACON_BOUNDS))).with_carried();
                let at = Transform::from_translation(place.transform_point3(point)).with_rotation(rotation);
                f.beacons.push(commands.spawn((at, Visibility::default(), run, Beacon, Name::new(format!("beacon {k} on {name}")))).id());
            }
            if log {
                println!("t {now:.2}: {name}'s beacons light: drop_light_red (h_{BEACON:08x}) at {:.2?} in its frame", f.gear.beacons());
            }
        } else if !lit && !f.beacons.is_empty() {
            for e in f.beacons.drain(..) {
                if let Ok((mut run, ..)) = effects.get_mut(e) {
                    run.active = false;
                }
                fleet.dimming.push((e, BEACON_FADE));
            }
            if log {
                println!("t {now:.2}: {name}'s beacons go out ({})", if f.over { "it is broken" } else if f.refused { "it can't be flown" } else { "its engine has stilled" });
            }
        }
        for (e, point) in f.beacons.iter().zip(f.gear.beacons()) {
            if let Ok((_, mut at, mut global)) = effects.get_mut(*e) {
                let t = Transform::from_translation(place.transform_point3(point)).with_rotation(rotation);
                *at = t;
                *global = GlobalTransform::from(t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names the hooks and the logs go by: `fv_chopper` is the type, `fv_chopper_2` sdm_e10's first pad's chopper (BF_LEVEL_DUMP);
    /// `xv_transport` is the transport the object tool puts down as a chopper (#824).
    #[test]
    fn the_names_hash_to_the_datas() {
        assert_eq!(bf_viewer::bf::hash::h("fv_chopper"), CHOPPER);
        assert_eq!(bf_viewer::bf::hash::h("fv_chopper_2"), 0x1612_97D3);
        assert_eq!(bf_viewer::bf::hash::h("xv_transport"), TRANSPORT);
        assert_eq!(vehicles::name_of(0x1612_97D3), "fv_chopper_2");
        assert_eq!(vehicles::name_of(TRANSPORT), "h_f8f66fa8");
    }

    /// The pilot's keys (#826): Space climbs (once it counts, `space_climbs`), Shift descends, Ctrl does nothing, W / S and A / D fly
    /// and turn as before; under the test tools' free camera (`Held::Player`) none of them.
    #[test]
    fn space_climbs_and_shift_descends() {
        #[derive(Resource, Default)]
        struct Out(Vec<Controls>);
        #[derive(Resource)]
        struct Space(bool);
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(Pad::default()).init_resource::<Out>().insert_resource(Space(true))
            .add_systems(Update, |mut pad: ResMut<Pad>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, space: Res<Space>, mut out: ResMut<Out>| {
                out.0 = [Held::None, Held::Player].map(|h| controls(&mut pad, 0.0, &keys, &pads, Controls::default(), h, space.0)).to_vec();
            });
        let mut read = |down: &[KeyCode], space: bool| {
            app.world_mut().resource_mut::<Space>().0 = space;
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.reset_all();
            for &d in down {
                k.press(d);
            }
            app.update();
            app.world().resource::<Out>().0.clone()
        };
        assert_eq!(read(&[KeyCode::Space], true)[0].climb, 1.0);
        assert_eq!(read(&[KeyCode::Space], false)[0].climb, 0.0, "a Space that doesn't count: nothing");
        assert_eq!(read(&[KeyCode::ShiftLeft], false)[0].climb, -1.0);
        assert_eq!(read(&[KeyCode::ShiftRight], false)[0].climb, -1.0);
        assert_eq!(read(&[KeyCode::Space, KeyCode::ShiftLeft], true)[0].climb, 0.0);
        assert_eq!(read(&[KeyCode::ControlLeft], false)[0], Controls::default(), "Ctrl: nothing");
        assert_eq!(read(&[KeyCode::ControlRight], false)[0], Controls::default());
        let c = read(&[KeyCode::KeyW, KeyCode::KeyD], false)[0];
        assert_eq!((c.forward, c.turn), (1.0, 1.0));
        assert_eq!(read(&[KeyCode::Space, KeyCode::KeyW], true)[1], Controls::default(), "under the free camera: nothing");
    }

    /// Space counts as the climb from a press at the controls on a running frame, while it is held (#826): one held on from before (a
    /// menu's accept, whose press the menu took, or a paused frame between) counts for nothing until it is let go and pressed again.
    #[test]
    fn space_climbs_from_a_press_at_the_controls() {
        let mut keys = ButtonInput::<KeyCode>::default();
        // (the frame's input: the last frame's presses cleared, as bevy_input does at the frame's start)
        let frame = |keys: &mut ButtonInput<KeyCode>, down: bool| {
            keys.clear();
            if down { keys.press(KeyCode::Space) } else { keys.release(KeyCode::Space) }
        };
        frame(&mut keys, true);
        assert!(space_climbs(false, &keys, true), "pressed at the controls");
        frame(&mut keys, true);
        assert!(space_climbs(true, &keys, true), "held");
        assert!(!space_climbs(false, &keys, true), "held on from before: nothing");
        assert!(!space_climbs(true, &keys, false), "a paused frame, a menu, a ride over: let go");
        frame(&mut keys, false);
        assert!(!space_climbs(true, &keys, true), "let go");
        frame(&mut keys, true);
        assert!(!space_climbs(false, &keys, false), "pressed under a menu: the menu's");
    }

    /// BF_TEST_PILOT: each entry holds from its time until the next, its values held to -1..1; an entry that doesn't read is skipped.
    #[test]
    fn the_hook_reads_and_holds() {
        let e = parse_fly("2,1,0,0; 5,0,1,0.5;7,-2,0,0;bad;8,1,1;");
        assert_eq!(e.len(), 3);
        assert_eq!(fly_hook(&e, 1.0), Controls::default());
        assert_eq!(fly_hook(&e, 2.0), Controls { climb: 1.0, forward: 0.0, turn: 0.0 });
        assert_eq!(fly_hook(&e, 6.9), Controls { climb: 0.0, forward: 1.0, turn: 0.5 });
        assert_eq!(fly_hook(&e, 100.0), Controls { climb: -1.0, forward: 0.0, turn: 0.0 });
    }

    /// A flight in the open air (`aloft_flight`'s, at y 30): its floor 30 m under it, on a map with no scenery.
    fn open() -> Ground {
        Ground { gear: 30.0, over: 30.0, plane: None, top: None, lid: lid(Some(0.0), None) }
    }

    /// A chopper in the air at the origin, heading yaw 0 (-z).
    fn aloft_flight() -> Flight {
        let v = Vehicle { name: 0x1612_97D3, object: 3, arch: CHOPPER, rest: Mat4::from_translation(Vec3::new(0.0, 30.0, 0.0)), hull: vehicles::Hull { lo: Vec3::splat(-1.0), hi: Vec3::splat(1.0) },
                          drawn: vehicles::Hull { lo: Vec3::splat(-1.0), hi: Vec3::splat(1.0) }, solid: [].into(), door_z: 0.0, rig: None, wreck: None };
        let gear = Gear { feet: FEET.map(|f| f.1), engine: ENGINE_POINT.1, nose: NOSE_POINT.1, found: 5 };
        let mut f = Flight::new(v, gear);
        f.phase = Phase::Flying;
        f
    }

    /// Full lift adds its climb speed to the manual dive once the nose points down.
    #[test]
    fn powered_chopper_dive() {
        for fps in [15, 30, 60] {
            let mut f = aloft_flight();
            let dt = 1. / fps as f32;
            for _ in 0..5 * fps {
                let c = f.aim.get_or_insert_with(default).step(flight_aim::Push::dive_test(1.), dt, 0.);
                f.steer(Some(c), &open(), dt);
            }
            assert!((f.velocity.y + 12. + CLIMB_SPEED).abs() < 0.01);
            assert!(f.across() < 0.01);
        }
    }

    /// The flight's numbers, as the log reads them: a full stick forward reaches the top speed (29 m/s, e16's path4) in about 4.1 s,
    /// let go it comes to a hover; the full right trigger climbs at 8 m/s within a second and a half, the left descends at 6; nobody at
    /// the controls, it comes down; a full stick across for pi / `TURN_RATE` s turns it a half turn (the lag delays the turn, it doesn't
    /// shorten it). At 15 frames a second, as the captures run.
    #[test]
    fn it_flies_at_the_chosen_numbers() {
        let dt = 1.0 / 15.0;
        let mut f = aloft_flight();
        let forward = Some(Controls { climb: 0.0, forward: 1.0, turn: 0.0 });
        for _ in 0..70 {
            f.steer(forward, &open(), dt);
        }
        assert!((f.across() - TOP_SPEED).abs() < 1e-3, "{}", f.across());
        assert!((f.velocity.z + TOP_SPEED).abs() < 1e-3, "along its heading, -z: {:?}", f.velocity);
        let mut f2 = aloft_flight();
        let mut t = 0.0;
        while f2.across() < TOP_SPEED - 1e-3 {
            f2.steer(forward, &open(), dt);
            t += dt;
        }
        assert!((t - TOP_SPEED / ACCEL).abs() < 2.0 * dt, "the top speed in {t} s");
        for _ in 0..60 {
            f.steer(Some(Controls::default()), &open(), dt);
        }
        assert!(f.across() < 1e-3 && f.velocity.y.abs() < 1e-3, "a hover: {:?}", f.velocity);
        for _ in 0..23 {
            f.steer(Some(Controls { climb: 1.0, ..default() }), &open(), dt);
        }
        assert!((f.velocity.y - CLIMB_SPEED).abs() < 1e-3, "{}", f.velocity.y);
        for _ in 0..40 {
            f.steer(Some(Controls { climb: -1.0, ..default() }), &open(), dt);
        }
        assert!((f.velocity.y + DESCENT_SPEED).abs() < 1e-3, "{}", f.velocity.y);
        f.velocity.x = 7.;
        for _ in 0..30 {
            f.steer(None, &open(), dt);
        }
        assert!((f.velocity.y + DESCENT_SPEED + 30. * dt * flight_aim::GRAVITY).abs() < 1e-3);
        assert_eq!(f.velocity.x, 7.);
        let mut f = aloft_flight();
        let frames = (std::f32::consts::PI / TURN_RATE / dt).round() as usize;
        for k in 0..frames + 30 {
            f.steer(Some(Controls { turn: if k < frames { 1.0 } else { 0.0 }, ..default() }), &open(), dt);
        }
        let turned = super::super::turrets::wrap(f.yaw).abs();
        assert!((turned - std::f32::consts::PI).abs() < 0.05, "a half turn: {} degrees", turned.to_degrees());
    }

    /// The hover assist and the ceiling: over the ground the descent slows to `LAND_SPEED` at the touch; at the ceiling (and over no floor
    /// on a map with no scenery) the climb is none.
    #[test]
    fn it_slows_to_land_and_stops_at_the_ceiling() {
        let dt = 1.0 / 15.0;
        let mut f = aloft_flight();
        let low = Ground { gear: 0.0, over: 0.5, plane: Some(Vec3::Y), top: None, lid: lid(Some(29.5), None) };
        for _ in 0..30 {
            f.steer(Some(Controls { climb: -1.0, ..default() }), &low, dt);
        }
        assert!((f.velocity.y + LAND_SPEED).abs() < 1e-3, "{}", f.velocity.y);
        let mut f = aloft_flight();
        let high = Ground { gear: 70.0, over: CEILING + 1.0, plane: Some(Vec3::Y), top: None, lid: lid(Some(30.0 - CEILING - 1.0), None) };
        for _ in 0..30 {
            f.steer(Some(Controls { climb: 1.0, ..default() }), &high, dt);
        }
        assert_eq!(f.velocity.y, 0.0);
        let void = Ground { gear: f32::INFINITY, over: f32::INFINITY, plane: None, top: None, lid: lid(None, None) };
        for _ in 0..30 {
            f.steer(Some(Controls { climb: 1.0, ..default() }), &void, dt);
        }
        assert_eq!(f.velocity.y, 0.0);
    }

    /// The ceiling (`lid`): `CEILING` over the floor or `CLEARANCE` over the scenery round it, the higher; over no floor the
    /// scenery's alone, and with none round it either, no climb. A full climb eases off to stop at it, 0.3 m over it at most (the
    /// step's lag).
    #[test]
    fn its_ceiling_clears_the_scenery_round_it() {
        assert_eq!(lid(Some(16.0), None), 16.0 + CEILING);
        assert_eq!(lid(Some(16.0), Some(100.0)), 100.0 + CLEARANCE);
        assert_eq!(lid(Some(80.0), Some(100.0)), 80.0 + CEILING);
        assert_eq!(lid(None, Some(100.0)), 100.0 + CLEARANCE);
        assert_eq!(lid(None, None), f32::NEG_INFINITY);
        let dt = 1.0 / 15.0;
        let mut f = aloft_flight();
        let under = Ground { gear: 30.0, over: 30.0, plane: None, top: Some(30.0), lid: 40.0 };
        let mut highest = f.origin.y;
        for _ in 0..120 {
            f.steer(Some(Controls { climb: 1.0, ..default() }), &under, dt);
            f.origin += f.velocity * dt;
            highest = highest.max(f.origin.y);
        }
        assert!(f.origin.y >= 40.0 && highest < 40.3, "stopped at {} (at most {highest})", f.origin.y);
        assert!(f.velocity.y.abs() < 1e-3, "{}", f.velocity.y);
    }

    /// The stall (`stalled`): held still from under it, it is set down after `STALL_TIME` (the ninth frame held at 15 a second: the
    /// first starts it); jiggled within `STALL_REACH` it counts on, moved further it starts again, let go it ends. Only with no stick
    /// input (`idle`): nobody at the controls, or the stick let go with nobody climbing (the descent's trigger held or not); a pilot
    /// easing forward (the review's 0.12 on mp6), turning or climbing isn't idle.
    #[test]
    fn a_chopper_held_still_stalls() {
        assert!(idle(None));
        assert!(idle(Some(Controls::default())));
        assert!(idle(Some(Controls { climb: -1.0, ..default() })));
        assert!(!idle(Some(Controls { forward: 0.12, ..default() })));
        assert!(!idle(Some(Controls { forward: -0.3, ..default() })));
        assert!(!idle(Some(Controls { turn: -0.05, ..default() })));
        assert!(!idle(Some(Controls { climb: 0.2, ..default() })));
        let dt = 1.0 / 15.0;
        let at = Vec3::new(40.6, 17.3, -14.5);
        let mut stall = None;
        for k in 0..9 {
            stall = stalled(stall, at + Vec3::X * if k % 2 == 0 { 0.1 } else { -0.1 }, true, dt);
            assert_eq!(stall.is_some_and(|(_, t)| t >= STALL_TIME), k == 8, "frame {k}: {stall:?}");
        }
        let moved = stalled(stall, at + Vec3::X * (STALL_REACH + 0.2), true, dt);
        assert_eq!(moved, Some((at + Vec3::X * (STALL_REACH + 0.2), 0.0)), "moved off: it starts again");
        assert_eq!(stalled(stall, at, false, dt), None, "let go");
    }

    /// The scenery's tops on their grid (`Tops`): a flat roof 40 m wide at y 30 is laid over every cell under it and none beyond; a
    /// billboard standing on its edge (no area seen from above) along its edges; a tree's top round the chopper counts within
    /// `TOPS_REACH` and not past it; off the grid nothing does.
    #[test]
    fn the_tops_lie_on_their_grid() {
        let roof = [[Vec3::new(0.0, 30.0, 0.0), Vec3::new(40.0, 30.0, 0.0), Vec3::new(40.0, 30.0, 40.0)],
                    [Vec3::new(0.0, 30.0, 0.0), Vec3::new(40.0, 30.0, 40.0), Vec3::new(0.0, 30.0, 40.0)]];
        let card = [Vec3::new(100.0, 0.0, 20.0), Vec3::new(100.0, 90.0, 20.0), Vec3::new(100.0, 0.0, 60.0)];
        let mut tops = Tops { lo: Vec2::ZERO, w: 30, h: 20, cells: vec![f32::NEG_INFINITY; 600], tallest: None, left_out: vec![] };
        for t in roof.iter().chain([&card]) {
            tops.lay(t);
        }
        let at = |x: f32, z: f32| tops.cells[(z / TOPS_CELL) as usize * tops.w + (x / TOPS_CELL) as usize];
        for (x, z) in [(2.0, 2.0), (20.0, 20.0), (38.0, 38.0), (38.0, 2.0), (2.0, 38.0)] {
            assert!((at(x, z) - 30.0).abs() < 1e-3, "under the roof at {x}, {z}: {}", at(x, z));
        }
        // (its edge on the line between two cells is laid in the cell past it, 40..44: past that, nothing)
        assert_eq!(at(46.0, 20.0), f32::NEG_INFINITY, "past the roof");
        assert_eq!(at(101.0, 21.0), 90.0, "the card's top corner");
        assert!(at(101.0, 41.0) > 40.0, "the card's slanted edge, halfway: {}", at(101.0, 41.0));
        assert!(tops.over(Vec2::new(20.0, 20.0), 1.0).is_some_and(|y| (y - 30.0).abs() < 1e-3));
        assert_eq!(tops.over(Vec2::new(70.0, 20.0), TOPS_REACH), Some(90.0), "the card 30 m off");
        assert_eq!(tops.over(Vec2::new(60.0, 20.0), 5.0), None, "nothing within 5 m");
        assert_eq!(tops.over(Vec2::new(500.0, 500.0), TOPS_REACH), None, "off the grid");
        let none = Tops { lo: Vec2::ZERO, w: 0, h: 0, cells: vec![], tallest: None, left_out: vec![] };
        assert_eq!(none.over(Vec2::ZERO, TOPS_REACH), None, "a map that draws nothing");
    }

    /// It banks into a turn (right: the right wing down) and pitches its nose down as it gathers speed, up as it brakes.
    #[test]
    fn it_banks_and_pitches() {
        let dt = 1.0 / 15.0;
        let mut f = aloft_flight();
        for _ in 0..8 {
            f.steer(Some(Controls { forward: 1.0, turn: 1.0, ..default() }), &open(), dt);
        }
        let (pitch, bank) = f.attitude();
        assert!(pitch < -3.0 && bank > 3.0, "nose down, banked right: {pitch} {bank}");
        for _ in 0..60 {
            f.steer(Some(Controls { forward: 1.0, ..default() }), &open(), dt);
        }
        for _ in 0..8 {
            f.steer(Some(Controls::default()), &open(), dt);
        }
        let (pitch, _) = f.attitude();
        assert!(pitch > 3.0, "nose up braking: {pitch}");
    }

    /// The settle on flat ground puts the three feet on it, level; on a 15 degree slope it lies with the slope, each foot on the floor under
    /// it; a 40 degree slope is too steep; ground missing under a foot refuses.
    #[test]
    fn it_settles_on_its_three_feet() {
        let feet = FEET.map(|f| f.1);
        let flat = |_: Vec3| Some(16.0);
        let s = settle(&feet, 0.7, Vec3::new(5.0, 16.4, -3.0), Quat::IDENTITY, flat).unwrap();
        assert!(s.slope.abs() < 1e-4 && (s.origin.y - (16.0 - 0.02)).abs() < 1e-4, "{s:?}");
        let tan = 15f32.to_radians().tan();
        let slope = move |p: Vec3| Some(10.0 + p.x * tan);
        let s = settle(&feet, 0.3, Vec3::new(2.0, 12.0, 1.0), Quat::IDENTITY, slope).unwrap();
        assert!((s.slope.to_degrees() - 15.0).abs() < 0.05, "{}", s.slope.to_degrees());
        let rot = s.tilt * Quat::from_rotation_y(0.3);
        for f in feet {
            let p = s.origin + rot * f;
            assert!((p.y - (10.0 + p.x * tan)).abs() < 1e-3, "a foot on the slope: {p}");
        }
        let tan40 = 40f32.to_radians().tan();
        assert!(settle(&feet, 0.0, Vec3::new(0.0, 12.0, 0.0), Quat::IDENTITY, move |p: Vec3| Some(p.x * tan40)).is_none());
        assert!(settle(&feet, 0.0, Vec3::new(0.0, 12.0, 0.0), Quat::IDENTITY, |p: Vec3| (p.z < 5.0).then_some(0.0)).is_none());
    }

    /// The map's edge: a move off the ground (here x > 10 has none) slides along the edge where one axis keeps it over the ground, and
    /// stops where neither does; a move over the ground, or one from no ground at all, goes as it likes.
    #[test]
    fn it_stays_over_the_map() {
        let ground = |p: Vec3| p.x <= 10.0 && p.z <= 10.0;
        let (mut o, mut v) = (Vec3::new(10.5, 30.0, 0.5), Vec3::new(3.0, 1.0, 4.0));
        assert!(edge_held(Vec3::new(9.5, 30.0, -0.5), &mut o, &mut v, ground));
        assert_eq!((o, v), (Vec3::new(9.5, 30.0, 0.5), Vec3::new(0.0, 1.0, 4.0)), "slides along the edge, along z");
        let (mut o, mut v) = (Vec3::new(10.5, 30.0, 10.5), Vec3::new(3.0, 0.0, 3.0));
        assert!(edge_held(Vec3::new(9.5, 30.0, 9.5), &mut o, &mut v, ground));
        assert_eq!((o, v), (Vec3::new(9.5, 30.0, 9.5), Vec3::ZERO), "held in the corner");
        let (mut o, mut v) = (Vec3::new(5.0, 30.0, 5.0), Vec3::new(3.0, 0.0, 3.0));
        assert!(!edge_held(Vec3::new(4.0, 30.0, 4.0), &mut o, &mut v, ground));
        assert_eq!(o, Vec3::new(5.0, 30.0, 5.0));
        let (mut o, mut v) = (Vec3::new(13.0, 30.0, 0.0), Vec3::new(3.0, 0.0, 0.0));
        assert!(!edge_held(Vec3::new(12.0, 30.0, 0.0), &mut o, &mut v, ground), "already off the map: free to come back");
    }

    /// The pilots' record: a chopper's pilot is spared its break while he flies it, another's isn't, and none once he is out.
    #[test]
    fn its_break_spares_its_pilot() {
        // (names no map has, so no other test's chopper meets them)
        let (one, two) = (0xC0FF_EE01, 0xC0FF_EE02);
        set_pilot(one, Some(Who::Squad(0)));
        set_pilot(two, Some(Who::Squad(2)));
        set_pilot(one, Some(Who::Squad(1)));
        assert_eq!((spared(one), spared(two)), (Some(Who::Squad(1)), Some(Who::Squad(2))));
        set_pilot(one, None);
        set_pilot(two, None);
        assert_eq!((spared(one), spared(two)), (None, None));
    }

    /// The body's spheres stand 0.4 m or more over the feet, so on the ground the gear holds it; they reach no further than the model.
    #[test]
    fn the_body_is_over_the_gear() {
        for (c, r) in SPHERES {
            assert!(c.y - r >= 0.02 + 0.4 - 1e-4, "{c} {r}");
            assert!(c.x.abs() + r <= 6.0 && c.z - r >= -8.8 && c.z + r <= 11.6 && c.y + r <= 5.2, "{c} {r}");
        }
        assert!(reach() < 13.0, "{}", reach());
    }

    /// The boom's headroom is the rule's (play_vehicle_camera.rs `HEADROOM`'s).
    #[test]
    fn the_boom_has_the_rules_headroom() {
        assert!((super::super::vehicle_camera::headroom_for(BOOM.distance, BOOM.pitch) - BOOM.headroom).abs() < 0.01);
    }
}
