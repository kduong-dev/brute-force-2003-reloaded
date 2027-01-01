//! Vehicles 6: the AI and a driven hummer (#558). Enemies see the driver in his seat and shoot at him through the hummer, whose hit
//! points take the shots; they hear its engine; whoever is in its path when it comes on fast dives out of it, and a friend in its way
//! steps aside first.
//!
//! **The game has no drivable hummer and no AI rule about one** (todo/vehicles-research/leads.md §2.7: no contact kind, and no goal
//! drives, follows or avoids a vehicle), so every rule here is **the demo's own**, and each constant says so. What it is built from is
//! the game's machinery for characters, used as it is (viewer/docs/brain/sight-and-contacts.md, code-map/ai.md):
//!
//! * **The driver is the contact**, not a contact kind of its own (the ticket's two choices; #540's turrets are a kind of their own,
//!   5, which for a hummer would mean a second copy of the scan, the pick and the attack goals). The body parked in the player's ride
//!   (play_vehicles.rs `parks`: hidden beside the hummer since #554, and no target) is seen at the driver's seat inside the hummer
//!   (`SEAT_SIDE`, `SEAT_HIPS`, `SEAT_HEAD`, `SEAT_FLOOR`: `seat_of`) and is a target again (play.rs `sight_list`); the attack goals'
//!   list of characters has his head and hips there too (play_follow.rs `Lead::of`). Every rule about a character contact (kind 1: the
//!   scan, the identification, the pair ray, the muzzle corridor, the attack check, the target pick, a squad's broadcast, the
//!   forgetting) works on him unchanged, keyed by his `Who`, and the same contact goes on with the body where it stands from the frame
//!   he gets out (PARKED is cleared at once, play_vehicles.rs `leave`, and so is the seat). What isn't the seat's is the parked body's:
//!   the stealth the identification reads beyond 15 m (`Seen::stealth`, `brain::stealth`: his type's, his posture's and the flag of
//!   the world point under the body, beside the hummer), his visibility (`skills::visibility`) and his place for the goals' walks and
//!   distances (`Lead::at`).
//! * **The rays to him pass the hummer** (`passes`, `clear_past`): the game's pair ray has the objects of both its ends on its
//!   exclusion list (FUN_0004cfd0 puts them there, FUN_000df0a0 skips them), and the driver's end is his hummer and its cargo. A ray is
//!   one to him when an end is at his head or his hips (`SEAT_END`), where the sight ray, the muzzle's corridors, the cover's flank test
//!   and ATTACK_VARY's line end (play_brain.rs `line_of_sight`, `corridor` and `Sensor::sees_at`, play_vary.rs `clear_from`). Any other
//!   ray meets the hummer as it always has, a muzzle's over its bonnet or a body's against its flank at someone across it too. The
//!   hummer is open (its windows): the AI sees him through it.
//! * **The shots meet the hummer** (the ticket's simple rule: its body shields him): an AI aims at the contact's hips, the seat, and the
//!   shot's own ray (`shots::hit_normal`, which passes no object) meets the hull first. The hit is then a breakable object's, as a shot
//!   at a barrel's (play_scenery.rs `hit_scenery`: the roll x the shooter's factors x the falloff, then the hummer's own factor for the
//!   damage type, FUN_002232d0), and the driver takes nothing (#649, `vehicles::safe_inside`). The body parked beside the hummer is met
//!   by no shot, bolt or missile on the way (play.rs's AI shots, play_bolts.rs `units_met`, play_missile.rs `tick` and its launch's
//!   target): it is in the hummer. **The riders** (#561, play_vehicle_riders.rs: the mates who board with the player, in the front
//!   passenger's seat and the two in the back) are seats of their own, seen as his is (`seat_points`, `seat_of`, `passes`), and are not
//!   safe (the product owner's call: only the driver is, #649): unlike his, the AI's shots aimed at a rider pass the hummer and its cargo
//!   (`shot_passes`: an instant ray, play.rs `step_player`; a bolt's sweeps, play_bolts.rs `Shot::past_ride`), so they meet the rider's
//!   body in its seat (play.rs's AI shots, `ray_body`). Since #668 a rider is drawn sitting (play_vehicle_seated.rs): the bed's seats
//!   are on its side boxes (`seat_local`, the `BED_*` constants), a kneeler kneels on the floor (`kneel_local`), and the AI sees and aims
//!   at a seated rider's posed pelvis and head (play_vehicle_seated.rs `points`, read in `watch`) rather than the seat's own points. Since
//!   #984 the cab has seats to sit on (play_vehicle_cab.rs), and the driver's and the front passenger's are over them (`SEAT_SIDE`,
//!   `SEAT_BACK`); the driver is drawn on his too, and seen at the seat's own points as before.
//! * **The engine is heard** (`watch`): while the ride's hummer moves, the driver posts EVT_SOUND_QUIET_UNIDENTIFIED (52), the
//!   movement noise (FUN_0001aeb0's event, every 0.5 s as its timer), from his seat, at a radius that grows with the speed
//!   (`ENGINE_BASE`, `ENGINE_PER_SPEED`: play_hearing.rs `engine`); the hearing rule (FUN_0004d230) takes it to the hostile brains,
//!   which turn to it (INVESTIGATE_GUARD, play_alarm.rs). Not once the hummer has flooded (#650: its engine is dead, `engine_runs`),
//!   however it coasts. The horn isn't heard (#645: not this ticket).
//! * **Out of its way** (`watch`, `threat`), modelled on the game's one "get away from this" reaction, a grenade near (FUN_00043f00:
//!   EVT_GRENADE_NEAR, whose entry draws GOAL_DIVE): an AI character that a hummer's hull, coming on at `DIVE_SPEED` or more, will reach
//!   within `DIVE_AHEAD` s at its velocity now dives out of the path (`Player::dive_from`, the grenade's dive in play.rs `step_player`:
//!   GOAL_DIVE's start, whose DODGE cooldown play_squad_hit.rs `dived` sets), across it toward the side of the path's middle line it is
//!   on (on the line, away from the way the hull's turn sweeps), the way tested by the feelers as GOAL_DIVE tests its tries (`dive_way`:
//!   walled, the other side for a body in the hull's sweep, else no dive). A friend of the player's side it will reach within
//!   `STEP_AHEAD` s steps aside first (`aside`: play.rs `squad_ai` runs to a spot `STEP_CLEAR` beyond the path, over the follow, and
//!   goes on until within the lane step's `LANE_STOP` of it, as its lane step does; `step_spot`: across the path when its own side has
//!   no room and it has the time, kept once taken), and keeps to it while a dive asked of it can't start (a kneel's getting up, a
//!   dodge, a jump: play.rs `step_player` starts the dive from a stand or a kneel). The follow is what takes the spot: a squad member
//!   in FOLLOW or WINGMAN (play_orders.rs `think`), a test map NPC that follows, a level character whose brain follows
//!   (play_brain.rs); one in GUARD or MOVE_OUT, or an NPC that fights without following, only dives. Enemies only dive: their goals
//!   walk them (play_goals.rs), which this doesn't drive.
//!   Who doesn't react: the controlled character, the dead, those out of the world, the body parked in the ride, a test map dummy or a
//!   frozen character, and one held by a script or a test hook. Whatever doesn't get out of the way is hit as before
//!   (play_vehicle_impacts.rs, Vehicles 5). The game's GOAL_DIVE also sets a DIVE cooldown of 7 s (0x40af0), which the demo's dive has
//!   never kept (the grenade's either): a body still in the way when its dive ends dives again.
//!
//! **Where it runs.** One system, `watch`, in the ride's schedule (`VehicleUpdate`, play_vehicles.rs), after the impacts' `run_over`
//! and before the view (`place_view`): the hummers are where this frame's drive has put them. What it decides is read in the next
//! frame's `Update` (the seats by the sight list, the dive by the step, the step aside by the follow, the noise by the hearing's
//! delivery), when the hummers are still where it saw them. It keeps the seats and the steps aside in statics (`SEATS`, `ASIDE`), as
//! play_vehicles.rs keeps `PARKED`, so that the `Update` chain reads them without this module's resource and no schedule's order moves;
//! a map's end clears them and starts the resource over (`leave_map`, on `OnExit(Playing)`).
//!
//! **Hooks.** None of its own: an enemy or a friend in the way (`BF_TEST_NPC=<s>,<type>,<enemy|friend>,fight,x,z`), a match's bots
//! (`BF_MATCH`), the hummer put down and driven (`BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`). `BF_VEHICLE_LOG=1`
//! logs the seat the AI sees, each engine noise and each dive and step aside asked; `BF_COMBAT_LOG` (the dive's start, the shots),
//! `BF_SCENERY_LOG` (the hummer's hit points), `BF_SIGHT_LOG` and `BF_HEARING_LOG` the rest. docs/play/vehicles.md, "Vehicles 6", has
//! the recipes and what they showed.

use std::sync::Mutex;

use super::driving::Driving;
use super::vehicle_riders::{self, Seat};
use super::vehicles::{self, VehicleControl, VehicleUpdate};
use super::*;

/// Where the driver sits in the hummer, in its model's frame: `SEAT_SIDE` m from the hull's middle line on the driver's side (local -x,
/// play_vehicles.rs `Side::Driver`: a guess there, left-hand drive), `SEAT_BACK` m behind the doors' centre along it (`Vehicle::door_z`),
/// his hips `SEAT_HIPS` m and his head `SEAT_HEAD` m over the model's origin (the ground between the wheels) and his feet on the mat on
/// the cab's floor, `SEAT_FLOOR` m up. The front passenger's seat (#561, play_vehicle_riders.rs `Seat::Front`) is the driver's mirrored
/// across the hull's middle line. **Reloaded's own**: the game's hummer has no seat. Since #984 the cab has two, the interior the product
/// owner approved (play_vehicle_cab_design.rs, whose chairs stand on these spots: x ±0.5, z -0.12, their feet on its mats, 0.71 + 0.015):
/// they are nearer the middle and 0.3 m further back than the bare floor's were (half the way to the hull's side, x -0.86, and 0.77 for the
/// front passenger, #668's 0.1 m in from the door; at the doors' centre), clear of the dashboard and the wheel. The hips stay at the 1.15 m
/// they had: 0.425 over the mats, a chair's height, and the tallest head stays under the roof (play_vehicle_cab_design.rs `SEAT_BASE`).
/// At 0.5 m from the middle the broadest rider's elbow (0.53 m out: #668's leads §5) is 0.27 m from the door's inner face.
const SEAT_SIDE: f32 = 0.5;
const SEAT_BACK: f32 = 0.3;
pub(super) const SEAT_HIPS: f32 = 1.15;
const SEAT_HEAD: f32 = 1.8;
pub(super) const SEAT_FLOOR: f32 = 0.725;
/// Where the two riders in the back sit (#561, play_vehicle_riders.rs `Seat::BackLeft` and `Seat::BackRight`), in the model's frame. The
/// bed's floor is the flat panel `BED_FLOOR` m over the model's origin (geoset h_0e40a851's quad facing up, x -0.67..0.66 and z 0.82..2.67:
/// `bf_level` with BF_PART_DUMP=f624d98a BF_PART_VERTS=1; sdm_m03's barrel stands on it, 1.33 up in its hummer's frame, docs/play/vehicles.md
/// "Cargo"), and over the wheel wells either side of it are two side boxes, x ±0.70..±1.30, whose flat top is `BED_BOX_TOP` m up at the
/// bed's middle along the hummer (`BED_Z`, the back, +z; the top slopes from 1.80 at z 1.0 to 1.56 at z 2.6: #668's leads §3). **The
/// product owner's decision** (#668, 2026-12-10, the demo's own pose: the game seats nobody): the two sit on the boxes, troop-truck
/// style, facing the middle line (play_vehicle_seated.rs), the pelvis `BED_SIDE` either side of the middle line and `ON_BOX` over the top,
/// so `BED_HIPS` over the bed's floor, the head `BED_HEAD` over it (the cab's seat's 0.65 m over the hips) and the feet on the bed's
/// floor `BED_FEET` from the middle line (the leads' ±0.53, `FEET_AHEAD` in from the hips). #561 had them on the floor, x ±0.4, hips
/// 0.45 over it, with nothing under the hips.
const BED_FLOOR: f32 = 1.33;
const BED_Z: f32 = 1.75;
const BED_SIDE: f32 = 0.98;
const BED_BOX_TOP: f32 = 1.691;
const ON_BOX: f32 = 0.1;
pub(super) const BED_HIPS: f32 = BED_BOX_TOP + ON_BOX - BED_FLOOR;
const BED_HEAD: f32 = BED_HIPS + SEAT_HEAD - SEAT_HIPS;
const BED_FEET: f32 = BED_SIDE - FEET_AHEAD;
/// How far ahead of a seated rider's hips its ankles go (m, along the way it faces): **the product owner's decision** (#668: the leads'
/// chair pose, "feet 0.45 m ahead"), in the cab and on the bed's side boxes alike (the leads' 0.40-0.45 there, the feet at x ±0.53).
pub(super) const FEET_AHEAD: f32 = 0.45;
/// Where a kneeling rider is in the bed (#668: a model with the Shrikes' digitigrade legs, which the seated pose can't bend: play_vehicle_seated.rs),
/// its feet on the bed's floor `BED_KNEEL_SIDE` either side of the middle line at `BED_Z`, facing the hummer's front. **The demo's own**:
/// #561's place on the floor, inside the panel (x -0.67..0.66), where the leads' Shrike kneel (0.49 m to its right, 0.38 to its left)
/// stays clear of a rider sitting on the other side's box (its feet at x ∓0.53). In the cab a kneeler is on the seat's own floor.
const BED_KNEEL_SIDE: f32 = 0.4;
/// How near (m) the seat's head or hips a ray's end must be for the ray to be taken for one to the driver (`SeatPoints::ends`): the
/// rays to him end on those two points (the sight ray at `Seen::head`, play_brain.rs `line_of_sight`; the muzzle's corridors at
/// `Seen::head` and `Seen::hips`, `corridor`; the cover's flank test at the head, `Sensor::sees_at`), or play_vary.rs `LINE_MORE` past
/// the hips (ATTACK_VARY's line, `clear_from`), and this is that and as much again to spare. **Invented**. A ray with an end anywhere
/// else, inside the hull's box or not (a muzzle over its bonnet, a body against its flank), meets the hummer as any ray does.
const SEAT_END: f32 = super::vary::LINE_MORE + 0.05;
/// The engine noise's timer (s): the movement noise's (play_hearing.rs `STEP_EVERY`, FUN_0001aeb0's 0.5 s), counted down while the
/// hummer moves and started again each time it runs out, when the noise is posted; started at a ride's first frame.
const ENGINE_EVERY: f32 = 0.5;
/// The speed (m/s) under which the ride's hummer posts no engine noise, as a character standing posts none (FUN_0001aeb0's gait is
/// none): play_vehicle_impacts.rs `NUDGE_SPEED`, the creep under which its hull isn't taken to push a body. **Invented**, as that one.
const ENGINE_MOVING: f32 = super::vehicle_impacts::NUDGE_SPEED;
/// The engine noise's radius (m): `ENGINE_BASE` + `ENGINE_PER_SPEED` x the speed (m/s), 15 at a crawl and 60 at the hummer's top speed
/// (15 m/s). **Invented**: the base is a dash's footstep (play_hearing.rs: 1.0 x 15), the loudest movement noise the game has; the top
/// a rifle's round (the Saryl-45's `noise-factor`, 60), which a mutant (hearing value 50) hears as far as the radius.
const ENGINE_BASE: f32 = 15.0;
const ENGINE_PER_SPEED: f32 = 3.0;
/// The speed (m/s) from which a hummer coming at a character makes it dive: play_vehicle_impacts.rs `HURT_SPEED`, from which its
/// run-in hurts (slower, it pushes the body aside unhurt). **Invented**, as that one.
const DIVE_SPEED: f32 = super::vehicle_impacts::HURT_SPEED;
/// How soon (s) the hull must be due to reach a character, at its velocity now, for the character to dive. **Fitted to the dive**:
/// Tex's dive (the grenade's, `BF_TEST_DIVE=1.5` on sdm_e10) starts the frame after it is asked, moves him 0.06 m in its first 0.13 s,
/// 2.1 m (half the hull's width and a body's radius: what a body on the path's middle line has to go) by 0.47 s and 5.7 m in all, so
/// one asked a second ahead is clear of a hummer that keeps its speed with about half a second to spare.
const DIVE_AHEAD: f32 = 1.0;
/// How soon (s) the hull must be due to reach a friend for it to step aside (`aside`), and the speed (m/s) from which it does.
/// **Invented**: a friend standing in the hummer's way moves before a dive is needed (the step's run, 4 to 5 m/s, takes about 0.8 s
/// to the spot from the path's middle line); from a creep, play_vehicle_impacts.rs `NUDGE_SPEED`, the speed at which the hull starts
/// to push a body.
const STEP_AHEAD: f32 = 2.5;
const STEP_SPEED: f32 = super::vehicle_impacts::NUDGE_SPEED;
/// How much wider (m) than the hull and a body's radius a body's way through the hull's frame is tested (`threat`): a near miss counts.
/// **Invented**.
const PATH_SLACK: f32 = 0.3;
/// How far beyond the path's edge (m) the spot a friend steps aside to is. **Invented**: a stride and a half.
const STEP_CLEAR: f32 = 1.0;
/// How fast (m/s) a friend is taken to run across the path when the near side has no room and it steps aside to the far side: Flint's
/// run, 4.06 m/s (his clips' ground speed, the slowest run of the squad's four: Tex 4.80, Brutus 4.54, Hawk 5.02, the play log's
/// "ground" lists). The far side is first taken only when the hull is due later than the friend's start (`start_time`) and that run
/// across take; else no step (`watch`). Once taken it is kept, with no time asked again, until the friend is over the middle line
/// (where it is the near side) or the step ends: a friend isn't left standing halfway across.
const CROSS_SPEED: f32 = 4.06;
/// How long (s) a friend standing takes to get going on its run to a spot across the path (`start_time`), over the run at
/// `CROSS_SPEED`. **Fitted** to a start measured with BF_GAIT_LOG (the review's far-side recipe: a test map Hawk that fights and
/// follows, standing at (22.8, -14) on sdm_e10, the hummer driven at her at 1.5 m/s): she turned the frame the spot came, walked
/// 0.07 s after, ran at 0.27 s and was at her full run (6.33 m/s) at 0.4 s, 1.4 m short of a body that had run from the first
/// frame, about 0.2 s of her run. Her pace's ramp is a follower's (play_routes.rs `pace_ramp`: a notch every 0.17 s, a stand to
/// the dash in 0.34 s), which every friend that steps aside has (the follow in FOLLOW or WINGMAN).
const CROSS_START: f32 = 0.3;
/// How near (m) the path's middle line a body is on it, for its way out to be taken from the hull's turn instead of its own side
/// (`threat`). **Invented**.
const ON_LINE: f32 = 0.1;
/// The length (m) the feelers are forced to on the way a body dives (`dive_way`): GOAL_DIVE's start casts FUN_00018c40 on each way it
/// tries with the forced length holder+0x320 + 3.0 (0x40cdc-0x40ce8, the 3.0 at 0x39a848; 0x40d97 the call). The holder is the brain's
/// +0x40 (the call's first argument, the brain, is the holder less 0x40: 0x40d47-0x40d6e), so its +0x320 is the brain's +0x360. **The
/// demo takes that field's default**, 3.5 from the brain's constructor (0x170f8, beside the dodges' 5.0 at +0x364 and +0x368): 6.5 m
/// for every character. The game also sets it per motion set: the quick goal h_fd0d3492 writes its float to brain+0x360 (FUN_0003a4a0,
/// 0x3a8a9), and the motion sets' personalities give it in their EVT_BASE entry ("Used to set AI data related to the characters ini
/// file", common/ai/personality.xml): ms_tex 5.75, ms_flint 5, ms_hawk 4.25, ms_brutus 6.25, ms_mutant 5, ms_militia 5, ms_follower
/// 7.5, ms_lf 7.4. Those would make Tex's feelers 8.75 m, Flint's 8, Hawk's 7.25 and Brutus's 9.25 (ms_tex's 5.75 is about Tex's dive,
/// 5.7 m measured: `DIVE_AHEAD`). How a brain comes to run its motion set's entry isn't traced, so they aren't applied. At 6.5 m the
/// rays from 0.5 m behind the hips reach 6 m ahead of them, past where Tex's dive puts him down: the dive's whole way is felt.
const DIVE_FEEL: f32 = 3.5 + 3.0;

/// The seats as the AI sees them while a ride runs (`watch`), else None: see `Seats`.
static SEATS: Mutex<Option<Seats>> = Mutex::new(None);
/// The spots the friends in a hummer's way step aside to, this frame (`watch`), by who they are: read by play.rs `squad_ai` (`aside`).
static ASIDE: Mutex<Vec<(Who, Vec3)>> = Mutex::new(Vec::new());

/// Who sits in the player's hummer as the AI sees them (`SEATS`).
#[derive(Clone, Debug)]
struct Seats {
    /// who sits where, and where each is seen (`SeatPoints`: a ray that ends at one's head or hips is one to it, `SeatPoints::ends`): the
    /// driver first (the body parked in the ride, play_vehicles.rs `driver`), then the riders in the order they boarded (#561,
    /// play_vehicle_riders.rs `riders`)
    list: Vec<(Who, Seat, SeatPoints)>,
    /// the placed objects a ray to any of them leaves out: the hummer's and what stood inside its hull at the ride's start
    /// (play_vehicle_camera.rs `own_objects`, the cargo play_driving.rs carries)
    own: Vec<u32>,
    /// where the hummer was when they were placed (`RideFrame`): what play_vehicle_gunners.rs measures its riders' fire by (#679)
    frame: RideFrame,
}

/// The ride's hummer as `watch` last placed its seats: its model's frame to the world (`Vehicle::place`), its hull's box `lo..hi` and its
/// doors' centre along it (`door_z`), the frame `seat_local` is in. Read by play_vehicle_gunners.rs (#679: the cab passenger's arc, its
/// view's pivot over the roof) through `ride_frame`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RideFrame {
    pub place: Mat4,
    pub lo: Vec3,
    pub hi: Vec3,
    pub door_z: f32,
}

/// The ride's hummer as its seats were last placed (`Seats::frame`), while a ride runs; None on foot.
pub(super) fn ride_frame() -> Option<RideFrame> {
    SEATS.lock().ok()?.as_ref().map(|s| s.frame)
}

/// Who sits in the player's hummer and where the AI sees each one (`Seats::list`: the driver first, his seat's points; each rider's
/// posed points), while a ride runs; empty on foot. What play_vehicle_gunners.rs keeps a rider's fire clear of (#679).
pub(super) fn seated() -> Vec<(Who, Seat, SeatPoints)> {
    SEATS.lock().ok().and_then(|s| s.as_ref().map(|s| s.list.clone())).unwrap_or_default()
}

/// Where the AI sees the driver (`seat_of`, play.rs `sight_list`, play_follow.rs `Lead::of`): his hips (the contact's point: the aim,
/// the reach, the field of view, the last place seen, `Seen::hips`, and the end of ATTACK_VARY's line), his head (the end of the sight
/// ray, of the muzzle's first corridor and of the cover's flank test, `Seen::head`) and his feet (`Seen::feet`), in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SeatPoints {
    pub hips: Vec3,
    pub head: Vec3,
    pub feet: Vec3,
}

impl SeatPoints {
    /// Whether the ray from `a` to `b` is one to the driver seen here: an end within `SEAT_END` of his head or his hips, the points the
    /// rays to him end on. Not a ray that only starts or ends inside the hummer's hull (`SEAT_END`'s notes).
    fn ends(&self, a: Vec3, b: Vec3) -> bool {
        [a, b].iter().any(|e| e.distance(self.head) <= SEAT_END || e.distance(self.hips) <= SEAT_END)
    }
}

/// The points of `seat` in a hummer placed at `place` (its model's frame to the world, `Vehicle::place`) with hull `lo..hi` and its doors'
/// centre at `door_z` along it: the driver's and the front passenger's `SEAT_SIDE` from the middle line on their sides, `SEAT_BACK` behind
/// the doors' centre (`SEAT_HIPS`, `SEAT_HEAD`, `SEAT_FLOOR`, the feet on the floor under the hips), the back's on the bed's side boxes
/// (`BED_SIDE`, `BED_Z`, `BED_FLOOR`, `BED_HIPS`, `BED_HEAD`; the feet on the bed's floor at `BED_FEET`, the box being
/// under the hips). Where the AI sees each one sitting (a rider drawn seated, #668, by its posed pelvis and head instead:
/// play_vehicle_seated.rs `points`), where play_vehicle_riders.rs puts a rider's pelvis (#561) and where play_vehicle_seated.rs seats it.
/// A chopper's pilot's (#985) is its cockpit's own (play_cockpit_design.rs `HIPS`), whatever the hull and the doors; no AI sees him there.
/// A transport's cabin chair's (#973) is its chair's (play_chopper_board.rs `CHAIRS`, `CHAIR_HIPS`), on the cabin floor, and one of a ship's
/// (#982, #983) its chair's there (`bf_viewer::ship_rooms::seats`), in the ship's frame.
pub(super) fn seat_points(seat: Seat, place: Mat4, lo: Vec3, hi: Vec3, door_z: f32) -> SeatPoints {
    let l = seat_local(seat, lo, hi, door_z);
    SeatPoints { hips: place.transform_point3(l.hips), head: place.transform_point3(l.head), feet: place.transform_point3(l.feet) }
}

/// `seat_points` in the vehicle's own frame (its model's): see there.
pub(super) fn seat_local(seat: Seat, lo: Vec3, hi: Vec3, door_z: f32) -> SeatPoints {
    let middle = (lo.x + hi.x) * 0.5;
    let cab = (SEAT_FLOOR, SEAT_HIPS, SEAT_HEAD);
    let bed = (BED_FLOOR, BED_FLOOR + BED_HIPS, BED_FLOOR + BED_HEAD);
    let (x, z, (floor, hips, head), feet) = match seat {
        Seat::Driver => (middle - SEAT_SIDE, door_z + SEAT_BACK, cab, 0.0),
        Seat::Front => (middle + SEAT_SIDE, door_z + SEAT_BACK, cab, 0.0),
        Seat::BackLeft => (middle - BED_SIDE, BED_Z, bed, BED_SIDE - BED_FEET),
        Seat::BackRight => (middle + BED_SIDE, BED_Z, bed, BED_FEET - BED_SIDE),
        Seat::Pilot => {
            let hips = super::cockpit_design::HIPS;
            (hips.x, hips.z, (super::cockpit_design::FLOOR, hips.y, hips.y + SEAT_HEAD - SEAT_HIPS), 0.0)
        }
        Seat::Chair(i) => {
            // (#973: a transport's cabin chair, on its cabin floor; its own frame's floor over CF, `CHAIR_HIPS`; an index past the design's
            // chairs is no chair: the middle line)
            let (x, z, _) = super::chopper_board::CHAIRS.get(i).copied().unwrap_or((0.0, 0.0, 0.0));
            let floor = super::chopper_move::CF;
            (x, z, (floor, floor + super::chopper_board::CHAIR_HIPS, floor + super::chopper_board::CHAIR_HIPS + SEAT_HEAD - SEAT_HIPS), 0.0)
        }
        Seat::Ship(model, i) => {
            // (the deck under his hips; a number past the ship's seats is no seat: the ship's middle)
            let at = model.seats().get(i).map_or(Vec3::ZERO, |s| s.place().translation);
            let hips = at.y + bf_viewer::ship_rooms::seats::HIPS.0;
            (at.x, at.z, (at.y, hips, hips + SEAT_HEAD - SEAT_HIPS), 0.0)
        }
    };
    SeatPoints { hips: Vec3::new(x, hips, z), head: Vec3::new(x, head, z), feet: Vec3::new(x + feet, floor, z) }
}

/// Where a kneeling rider's feet are in `seat` (#668, play_vehicle_seated.rs: a model with digitigrade legs, the Shrikes'), in the hummer's
/// own frame: in the back on the bed's floor `BED_KNEEL_SIDE` from the middle line on the seat's side. Nobody kneels in the cab since its
/// seats are there (#984), nor in a chopper or a ship; its feet there are the seat's own.
pub(super) fn kneel_local(seat: Seat, lo: Vec3, hi: Vec3, door_z: f32) -> Vec3 {
    let middle = (lo.x + hi.x) * 0.5;
    match seat {
        Seat::Driver | Seat::Front | Seat::Pilot | Seat::Chair(_) | Seat::Ship(..) => seat_local(seat, lo, hi, door_z).feet,
        Seat::BackLeft => Vec3::new(middle - BED_KNEEL_SIDE, BED_FLOOR, BED_Z),
        Seat::BackRight => Vec3::new(middle + BED_KNEEL_SIDE, BED_FLOOR, BED_Z),
    }
}

/// Where the AI sees `u`, if `u` sits in the player's hummer (play_vehicle_riders.rs `aboard`: the driver, the body parked in the ride,
/// or a rider, #561), whose seats `watch` has placed, or in a large ship (play_ship_seats.rs `points`, where its seat last was): its seat's
/// points. None for anyone else, one who flies a ship among them (he is safe in there, and nobody's target), and for one aboard before the
/// ride's first `watch`.
pub(super) fn seat_of(u: &Player) -> Option<SeatPoints> {
    if !vehicle_riders::aboard(u) {
        return None;
    }
    if let Some(points) = super::ship_seats::points(u) {
        return Some(points);
    }
    let who = u.who();
    SEATS.lock().ok()?.as_ref()?.list.iter().find(|s| s.0 == who).map(|s| s.2)
}

/// The placed objects a sight ray or a muzzle corridor between `a` and `b` passes (`clear_past`): the ride's hummer and its cargo when
/// the ray is one to someone in it (`SeatPoints::ends`: an end at the head or the hips of the driver or a rider; the game's pair ray
/// leaves the objects of its ends out, FUN_0004cfd0), else None. play_brain.rs `world_clear` asks it of every ray.
pub(super) fn passes(a: Vec3, b: Vec3) -> Option<Vec<u32>> {
    let seats = SEATS.lock().ok()?;
    let s = seats.as_ref()?;
    s.list.iter().any(|(_, _, p)| p.ends(a, b)).then(|| s.own.clone())
}

/// The placed objects an AI's shot aimed at `aim` (the target's hips before the accuracy's miss, `Player::ai_hips`) passes (#561): the
/// ride's hummer and its cargo when `aim` is a rider's hips or head (`SeatPoints::ends`), so the shot meets the rider's body in its seat
/// (the product owner's call: the riders are not safe from fire); None for any other aim, the driver's among them, whose shots meet the
/// hull (#558: only the driver is safe, #649). **The demo's own**: the hummer is open.
pub(super) fn shot_passes(aim: Vec3) -> Option<Vec<u32>> {
    let seats = SEATS.lock().ok()?;
    let s = seats.as_ref()?;
    at_a_rider(&s.list, aim).then(|| s.own.clone())
}

/// Whether `aim` is a rider's hips or head among the seats `list` (`shot_passes`; `SeatPoints::ends`): not the driver's.
fn at_a_rider(list: &[(Who, Seat, SeatPoints)], aim: Vec3) -> bool {
    list.iter().any(|(_, seat, p)| *seat != Seat::Driver && p.ends(aim, aim))
}

/// The placed objects a shot aimed at a rider passes (`shot_passes`) while a ride runs, none on foot, and so does a rider's own shot from
/// its seat (#679, play_vehicle_gunners.rs `past`, `ride_past`): what the sweeps of a bolt fired at a rider, or by one, leave out
/// (play_bolts.rs, `Shot::past_ride`), the ride's hummer and its cargo as they are when it sweeps.
pub(super) fn ride_objects() -> Vec<u32> {
    SEATS.lock().ok().and_then(|s| s.as_ref().map(|s| s.own.clone())).unwrap_or_default()
}

/// Whether the sight line from `from` to `to` is clear with the placed objects `own` left out (`Arena::ray_shot_past`): play_roller.rs
/// `clear`'s world (the terrain and the placed objects' collision, the blockers left out) past the ends' objects. On the flat test floor,
/// which holds no hummer, `clear` itself.
pub(super) fn clear_past(from: Vec3, to: Vec3, own: &[u32]) -> bool {
    let d = to - from;
    let len = d.length();
    if len < 1e-5 {
        return true;
    }
    match world::arena().filter(|a| !a.is_flat()) {
        Some(a) => a.ray_shot_past(from, d / len, len, own).is_none_or(|t| t >= len),
        None => super::roller::clear(from, to),
    }
}

/// The spot `who` is to step aside to, out of a hummer's way (`watch`), if any: play.rs `squad_ai` runs there over its follow.
pub(super) fn aside(who: Who) -> Option<Vec3> {
    ASIDE.lock().ok()?.iter().find(|a| a.0 == who).map(|a| a.1)
}

/// The engine noise's radius at `speed` m/s (`ENGINE_BASE`, `ENGINE_PER_SPEED`).
fn engine_radius(speed: f32) -> f32 {
    ENGINE_BASE + ENGINE_PER_SPEED * speed
}

/// Whether the ride's hummer's engine makes its noise this frame (`watch`): it moves at `ENGINE_MOVING` or more and isn't `flooded`
/// (play_vehicle_liquid.rs `flooded`, #650: a hummer driven into deep liquid has a dead engine for good, play_vehicle_liquid.rs
/// `engine`, so one coasting or sinking there is heard no more than one standing). Its timer stands meanwhile.
fn engine_runs(speed: f32, flooded: bool) -> bool {
    !flooded && speed >= ENGINE_MOVING
}

/// The seats set (a ride's frame) or cleared.
fn set_seats(seats: Option<Seats>) {
    if let Ok(mut s) = SEATS.lock() {
        *s = seats;
    }
}

/// The steps aside of the frame set.
fn set_aside(spots: Vec<(Who, Vec3)>) {
    if let Ok(mut a) = ASIDE.lock() {
        if *a != spots {
            *a = spots;
        }
    }
}

/// Leaving the map (`OnExit(Playing)`, where play.rs `end_play` runs: a level's end, a restart, a quit, the test tools' level switch):
/// nothing of this map's goes on into the next one, neither the seats nor a step aside (`SEATS`, `ASIDE`) nor what `watch` keeps
/// (`VehicleAi`: a ride's hummer and objects, the engine's timer, the asks and the steps, whose spots the next map's first frame would
/// hold, logging the end of a ride it never had). A system of its own, as play_vehicle_horn.rs's `leave_map`.
fn leave_map(mut ai: ResMut<VehicleAi>) {
    *ai = VehicleAi::default();
    set_seats(None);
    set_aside(vec![]);
}

/// A hummer's hull where it is (`Car::place`, `Car::body_box`): the box's middle, its axes (the hummer's own x, y and z in the world:
/// unit vectors) and its half sizes along them.
#[derive(Clone, Copy, Debug)]
struct HullBox {
    middle: Vec3,
    axes: [Vec3; 3],
    half: Vec3,
}

impl HullBox {
    /// The box `lo..hi` of a hummer's frame (scaled, from the model's origin) of the hummer placed at `place` (the model's origin and turn).
    fn of(place: &Transform, (lo, hi): (Vec3, Vec3)) -> HullBox {
        let q = place.rotation;
        HullBox { middle: place.translation + q * ((lo + hi) * 0.5), axes: [q * Vec3::X, q * Vec3::Y, q * Vec3::Z], half: (hi - lo) * 0.5 }
    }
}

/// What a hummer coming on means for a body (`threat`): how soon (s) its hull reaches the body's way through its frame, grown by a body's
/// radius and `PATH_SLACK` (0 for a body already in it); how fast the hull there comes on (m/s, across the ground); the way out of the
/// path, across it (a level unit vector, the world's); how far the hull reaches across the path from its middle line (m: its box's half
/// size that way), and how far the body is from that line on the side of the way out (m, 0 or more).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Threat {
    time: f32,
    speed: f32,
    out: Vec3,
    span: f32,
    off: f32,
}

impl Threat {
    /// How far (m) the body has to go along the way out to be clear of the hull's sweep: from its place to the hull's span and a body's
    /// radius beyond the middle line; under 0 for one already clear of the hull itself (in the path's slack alone).
    fn clear(&self) -> f32 {
        self.span + BODY_RADIUS - self.off
    }

    /// How far (m) it has to go the other way (against `out`), across the middle line, to be clear on the far side.
    fn clear_back(&self) -> f32 {
        self.span + BODY_RADIUS + self.off
    }
}

/// The `Threat` hull `hull` makes for a body standing with its feet at `feet`, the hull moving at `hull_at(point)` at a world point
/// (`Car::velocity_at`: its velocity and its turn), taken as it is now: in the hull's frame the body's way is `p - v t`, against the box
/// grown by a body's radius and `PATH_SLACK` across the ground; None if it never comes in (a body beside the path, behind it, or over the
/// roof or under the belly), or the hull is still. The way out is across the path's middle line (the line through the hull's middle along
/// its motion), away from it on the body's side; a body within `ON_LINE` of it goes away from the way the hull's turn sweeps its part
/// there (the hull's velocity at the body, less its middle's, across the path), or to the path's right with no turn.
fn threat(hull: &HullBox, hull_at: impl Fn(Vec3) -> Vec3, feet: Vec3) -> Option<Threat> {
    let d = feet - hull.middle;
    let up = d.dot(hull.axes[1]);
    if up > hull.half.y || up + BODY_HEIGHT < -hull.half.y {
        return None;
    }
    let (ax, az) = (hull.axes[0], hull.axes[2]);
    let level = |w: Vec3| Vec2::new(w.dot(ax), w.dot(az));
    let p = level(d);
    let moving = hull_at(feet);
    let v = level(moving);
    let speed = v.length();
    if speed < 1e-3 {
        return None;
    }
    let grown = BODY_RADIUS + PATH_SLACK;
    let e = Vec2::new(hull.half.x + grown, hull.half.z + grown);
    // (when the way p - v t comes into the grown box and leaves it, by the two slabs)
    let (mut enter, mut exit) = (f32::NEG_INFINITY, f32::INFINITY);
    for k in 0..2 {
        if v[k].abs() < 1e-6 {
            if p[k].abs() > e[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((p[k] - e[k]) / v[k], (p[k] + e[k]) / v[k]);
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    if enter > exit || exit < 0.0 {
        return None;
    }
    let way = v / speed;
    let across = Vec2::new(-way.y, way.x);
    let s = p.dot(across);
    let side = if s.abs() > ON_LINE {
        s.signum()
    } else {
        let sweep = level(moving - hull_at(hull.middle)).dot(across);
        if sweep > 0.0 { -1.0 } else { 1.0 }
    };
    let span = (hull.half.x * across.x).abs() + (hull.half.z * across.y).abs();
    let out = (ax * across.x + az * across.y) * side;
    let out = Vec3::new(out.x, 0.0, out.z).normalize_or_zero();
    Some(Threat { time: enter.max(0.0), speed, out, span, off: (s * side).max(0.0) })
}

/// Whether `m` gets out of a hummer's way (see the module notes): an AI character alive and in the world, not the body parked in the ride
/// nor a rider in its seat (#561: play_vehicle_riders.rs `aboard`) nor one lying limp, thrown out of a hummer (#668:
/// play_vehicle_seated.rs `lying`, its ragdoll has its body), not a test map dummy (an NPC not set to fight, as the grenade's dive
/// leaves them, play_grenade.rs) nor a frozen one, and not held by a script, a scripted walk or a test hook.
fn reacts(m: &Player) -> bool {
    !m.dead && !m.absent && !m.controlled && !m.stand_in && !m.held && m.script_walk.is_empty() && !m.test_hold && !m.held_in_place
        && !m.enemy.frozen && m.npc.is_none_or(|n| n.fight) && !vehicle_riders::aboard(m) && !super::vehicle_seated::lying(m)
}

/// Whether a body can stand with its feet at `feet` (`Arena::clear`, an AI's body: the hinters hold it).
fn room(arena: &world::Arena, feet: Vec3) -> bool {
    arena.clear(Vec2::new(feet.x, feet.z), BODY_RADIUS, feet.y, feet.y + BODY_HEIGHT, STEP_UP, world::Mover::Ai)
}

/// How long (s) `m` takes to get going on a run across a hummer's path (`watch`'s far side): `CROSS_START`, and before it what is
/// left of the action it is in that the run waits for, as play.rs `step_player` plays them: a kneel's getting up (`Action::Rising`,
/// its time left), a kneel (`Action::Crouched`: the getting up, its stance's crouch2stand, whole; `Action::Crouching`: the kneeling down
/// left, then that), a dodge, a jump or a dive (their time left).
fn start_time(m: &Player) -> f32 {
    let rise = || m.loaded.as_ref()
        .map_or(0.0, |l| l.clips.slots[stance_of(l, m.weapon)].crouch2stand.map_or(0.0, |c| l.model.anims[c].duration));
    let left = m.action_left.max(0.0);
    CROSS_START + match m.action {
        Action::None => 0.0,
        Action::Crouched => rise(),
        Action::Crouching => left + rise(),
        _ => left,
    }
}

/// The spot a friend in a hummer's way steps aside to (`watch`), if any, for the threat `t` to it, its feet at `feet`: `STEP_CLEAR`
/// beyond the hull's sweep on its own side (the near side), where a body has room (`room`); else as far beyond it on the far side,
/// where a body has room, if the friend is crossing to it already (`crossing`: the far side is kept once taken, with no time asked
/// again) or if its start (`start`, s: `start_time`) and its run across at `CROSS_SPEED` are done before the hull is due. Crossing, the
/// far side is tried first. None: no step.
fn step_spot(t: &Threat, feet: Vec3, start: f32, crossing: bool, room: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    let near = feet + t.out * (t.clear().max(0.0) + STEP_CLEAR);
    let across = t.clear_back() + STEP_CLEAR;
    let far = (crossing || t.time >= start + across / CROSS_SPEED).then(|| feet - t.out * across);
    let order = if crossing { [far, Some(near)] } else { [Some(near), far] };
    order.into_iter().flatten().find(|&s| room(s))
}

/// Whether `spot` lies across a hummer's path from a body with its feet at `feet`: against its way out `out` (`Threat::out`), the far
/// side of the path's middle line (a step aside's spot there is a crossing, `step_spot`).
fn far_side(spot: Vec3, feet: Vec3, out: Vec3) -> bool {
    (spot - feet).dot(out) < 0.0
}

/// The way a body dives out of a hummer's path for the threat `t` (`watch`), `open` saying whether a way is clear: GOAL_DIVE's start
/// tries its ways one by one with the feelers and takes the first clear one, and with none it doesn't start (FUN_00018c40 at 0x40d97;
/// 0x40da0-0x40db4: three tries, then 0). The demo's tries, of its own: the way out (across the path on the body's side), then the other
/// way, across the path, only for a body in the hull's sweep (`Threat::clear` over 0); one in the path's slack alone is clear of the hull
/// already, and its way across would put it in front of it. In `watch`, `open` is the feelers forced to `DIVE_FEEL` along the way
/// (play_avoid.rs `forced_blocked`: three rays from the hips 0.25 m lower and 0.5 m back, to past where the dive puts the body down),
/// which meet a wall anywhere along it, not a point at its end (#558's review: the first build's room test at 2.5 m out lay past a 1 m
/// wall, and Brutus, 1 m from its face, dove into it with the other side open). The game's feelers are off for a character standing
/// (0x18c40's first test, the pace level 1); the demo's dive tests its way whatever the pace.
fn dive_way(t: &Threat, open: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    if open(t.out) {
        Some(t.out)
    } else if t.clear() > 0.0 && open(-t.out) {
        Some(-t.out)
    } else {
        None
    }
}

/// What the module keeps between frames (`watch`).
#[derive(Resource, Default)]
pub(super) struct VehicleAi {
    /// the ride's hummer (its level object) and the placed objects a ray to its driver passes (play_vehicle_camera.rs `own_objects`),
    /// taken at the ride's first frame; None on foot
    ride: Option<(u32, Vec<u32>)>,
    /// the engine noise's timer (s left: `ENGINE_EVERY`)
    engine: f32,
    /// what was asked last frame, (the hummer's level object, who, a dive?): the log says each once, as it starts
    asked: Vec<(u32, Who, bool)>,
    /// the steps aside going on: who, the spot, and how long (s) it is still held once no hull comes at it (`watch`); a spot on the
    /// far side of the path's middle line from the friend is a crossing, which the next frame keeps
    steps: Vec<(Who, Vec3, f32)>,
}

/// The module's system, in the ride's schedule (see the module notes), and its start over at a map's end (`leave_map`).
pub fn plugin(app: &mut App) {
    app.init_resource::<VehicleAi>()
        .add_systems(VehicleUpdate, watch.after(super::vehicle_impacts::run_over).before(super::vehicle_camera::place_view)
            .run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), leave_map);
}

/// The frame's look at the hummers, after this frame's drive and impacts (see the module notes):
/// * the seats: while a ride runs (the ride's hummer, its driver's body parked), the driver's seat and each rider's (#561) where the
///   hummer is now (`seat_points`; a rider drawn seated, #668, where its posed pelvis and head are, play_vehicle_seated.rs `points`) and
///   what a ray to them passes, for the next frame's sight list; cleared on foot;
/// * the engine: while the ride's hummer moves at `ENGINE_MOVING` or more and hasn't flooded (`engine_runs`), its timer counted down,
///   and each time it runs out the driver posts the noise at `engine_radius` of the speed, from the seat (play_hearing.rs `engine`,
///   delivered in the next frame's `update_player`);
/// * the way: for each hummer awake and whole (`Car::whole`) or a wreck's body (#807, `Car::hits`) and each AI character that reacts (`reacts`), the `Threat` its hull makes:
///   a dive asked (`Player::dive_from`, a metre against the way out, unless it dives already) when the hull is due within `DIVE_AHEAD` s
///   and comes on at `DIVE_SPEED` or more, the way out or across the path as the feelers find them clear (`dive_way`, `DIVE_FEEL`), or
///   none when they find neither; else, for a friend of the player's side, a step aside when the hull is due within `STEP_AHEAD` s at
///   `STEP_SPEED` or more, to `STEP_CLEAR` beyond the path on its own side if that has room, else on the far side if that has room and
///   the friend's start (`start_time`) and its run across at `CROSS_SPEED` are done before the hull is due, or if it is crossing to it
///   already (the far side kept once taken), else none; its spot held once the hull no longer comes at it, or comes on so fast that a
///   dive is asked, until the friend is within `LANE_STOP` of it, is in its dive or stops reacting, for at most `STEP_AHEAD` s.
///   Nothing of the way under a pause (the frame's time is none) or a cutscene.
///   BF_VEHICLE_LOG logs each seat as it is taken and given up, each noise, and each dive and step aside as it starts.
#[allow(clippy::too_many_arguments)]
pub(super) fn watch(mut ai: ResMut<VehicleAi>, driving: Res<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, mut player: ResMut<Player>,
                    mut squad: ResMut<Squad>, game: Res<GameData>) {
    let (now, dt, log) = (player.sim_time, frame_dt(&time), std::env::var("BF_VEHICLE_LOG").is_ok());
    // the seats: the driver's (the body parked, whoever the player controls: #561) and the riders'
    let ride = ctl.riding().cloned().zip(vehicles::driver());
    let was: Vec<(Who, Seat)> = SEATS.lock().ok().and_then(|s| s.as_ref().map(|s| s.list.iter().map(|x| (x.0, x.1)).collect())).unwrap_or_default();
    let mut seat = None;
    match &ride {
        Some((v, driver)) => {
            let object = v.object as u32;
            if ai.ride.as_ref().is_none_or(|r| r.0 != object) {
                ai.ride = Some((object, super::vehicle_camera::own_objects(v)));
                ai.engine = ENGINE_EVERY;
            }
            let own = ai.ride.as_ref().map_or_else(Vec::new, |r| r.1.clone());
            let place = v.place();
            let at = |s: Seat| seat_points(s, place, v.hull.lo, v.hull.hi, v.door_z);
            let points = at(Seat::Driver);
            // (a rider drawn seated is seen where its posed body is, #668: its pelvis and head bones where its seat placed its root)
            let posed = |w: Who, s: Seat| std::iter::once(&*player).chain(squad.0.iter()).find(|m| m.who() == w)
                .map_or(at(s), |m| super::vehicle_seated::points(m, at(s)));
            let list: Vec<(Who, Seat, SeatPoints)> = std::iter::once((*driver, Seat::Driver, points))
                .chain(vehicle_riders::riders().into_iter().map(|(w, s)| (w, s, posed(w, s)))).collect();
            if log {
                for (w, s, p) in list.iter().filter(|x| !was.contains(&(x.0, x.1))) {
                    println!("t {now:.2}: the AI sees {} in {}'s {} seat: hips at {:.2}, head at {:.2}; its rays to them pass objects {own:?} (#558{})",
                             who_name(*w, &game.0), vehicles::name_of(v.name), s.name(), p.hips, p.head,
                             if *s == Seat::Driver { "" } else { "; a rider, and the shots aimed at it pass them too: #561" });
                }
            }
            for (w, _) in was.iter().filter(|x| !list.iter().any(|y| (y.0, y.1) == **x)) {
                if log {
                    println!("t {now:.2}: {} is out of the hummer's seat: the AI sees them where they stand (#558, #561)", who_name(*w, &game.0));
                }
            }
            seat = Some(points);
            set_seats(Some(Seats { list, own, frame: RideFrame { place, lo: v.hull.lo, hi: v.hull.hi, door_z: v.door_z } }));
        }
        None => {
            if ai.ride.take().is_some() && log {
                for (w, _) in &was {
                    println!("t {now:.2}: {} is out of the hummer: the AI sees them where they stand (#558, #561)", who_name(*w, &game.0));
                }
            }
            set_seats(None);
        }
    }
    if dt <= 0.0 || script::in_cutscene() {
        set_aside(vec![]);
        ai.asked.clear();
        ai.steps.clear();
        return;
    }
    // the engine
    if let (Some((v, _)), Some(points)) = (&ride, seat) {
        let speed = driving.cars().iter().find(|c| c.object == v.object as u32).map_or(0.0, |c| c.velocity().length());
        if engine_runs(speed, super::vehicle_liquid::flooded(v.object as u32)) {
            ai.engine = (ai.engine - dt).max(0.0);
            if ai.engine <= 0.0 {
                ai.engine = ENGINE_EVERY;
                let radius = engine_radius(speed);
                if log {
                    println!("t {now:.2}: {}'s engine at {speed:.2} m/s: EVT_SOUND_QUIET_UNIDENTIFIED at {radius:.1} m from the seat (#558)",
                             vehicles::name_of(v.name));
                }
                super::hearing::engine(&mut player, points.hips, radius, format!("its hummer's engine at {speed:.2} m/s ({ENGINE_BASE} + {ENGINE_PER_SPEED} x the speed)"));
            }
        }
    }
    // the way
    let Some(arena) = world::arena() else { return };
    let side = player.team;
    let (mut spots, mut asked, mut dived, mut stuck) = (vec![], vec![], vec![], vec![]);
    for car in driving.cars().iter().filter(|c| !c.asleep && c.hits(&arena)) {
        let hull = HullBox::of(&car.place(), car.body_box());
        for m in squad.0.iter_mut().filter(|m| reacts(m)) {
            let feet = Vec3::new(m.position.x, m.position.y + GROUND + m.height, m.position.z);
            let Some(t) = threat(&hull, |p| car.velocity_at(p), feet) else { continue };
            let who = m.who();
            let fresh = |dive: bool| log && !ai.asked.contains(&(car.object, who, dive));
            if t.speed >= DIVE_SPEED && t.time <= DIVE_AHEAD {
                // (the way out the feelers find clear, `dive_way`; none asked while it dives)
                let diving = matches!(m.action, Action::Dive);
                let out = if diving { None } else { dive_way(&t, |d| !avoid::forced_blocked(&arena, m.position, Vec2::new(d.x, d.z), DIVE_FEEL)) };
                if let Some(out) = out {
                    m.dive_from = Some(m.position - out);
                }
                if fresh(true) {
                    let what = match out {
                        _ if diving => "diving already".to_string(),
                        Some(o) if o == t.out => format!("asked to dive toward {o:.2}"),
                        Some(o) => format!("asked to dive toward {o:.2}, across the path (its own side walled within {DIVE_FEEL} m by the feelers)"),
                        None if t.clear() > 0.0 => format!("no dive: both sides walled within {DIVE_FEEL} m by the feelers"),
                        None => format!("no dive: its own side walled within {DIVE_FEEL} m by the feelers, and it clear of the hull's sweep already"),
                    };
                    println!("t {now:.2}: {} bears down on {} at {:.2} m/s: due in {:.2} s, {:.2} m off the path's middle line, {:.2} m to go to be clear; {what} \
                              (#558: the demo's 'hummer near', as EVT_GRENADE_NEAR -> GOAL_DIVE)", vehicles::name_of(car.name), who_name(who, &game.0),
                             t.speed, t.time, t.off, if out.is_some_and(|o| o != t.out) { t.clear_back() } else { t.clear() });
                }
                asked.push((car.object, who, true));
                // (a step aside going on is dropped once the dive is under way, not while it is only asked: one getting up from a
                // kneel, in a dodge or in the air can't start it yet, and runs on to its spot meanwhile)
                if diving {
                    dived.push(who);
                }
            } else if !damage::hostile(side, m.team) && t.speed >= STEP_SPEED && t.time <= STEP_AHEAD {
                // (crossing to the far side already, by last frame's spot: kept, `step_spot`)
                let crossing = ai.steps.iter().any(|s| s.0 == who && far_side(s.1, feet, t.out));
                let spot = step_spot(&t, feet, start_time(m), crossing, |s| room(&arena, s));
                match spot {
                    Some(s) if !spots.iter().any(|x: &(Who, Vec3, f32)| x.0 == who) => spots.push((who, s, STEP_AHEAD)),
                    Some(_) => {}
                    None => stuck.push(who),
                }
                if fresh(false) {
                    println!("t {now:.2}: {} comes at {} at {:.2} m/s: due in {:.2} s; {} (#558)", vehicles::name_of(car.name), who_name(who, &game.0), t.speed,
                             t.time, spot.map_or("no spot beside its path to step aside to (no room on its side, no time to cross)".to_string(),
                                                 |s| format!("its spot beside the path {s:.2}{}, where the follow (play.rs squad_ai) runs",
                                                             if far_side(s, feet, t.out) { ", across it (no room on its own side)" } else { "" })));
                }
                asked.push((car.object, who, false));
            }
        }
    }
    // (a step asked before and not now, the hull no longer coming at it or coming on so fast that a dive is asked: held until the
    // friend is within the lane step's LANE_STOP of its spot, is in its dive or no longer reacts, for at most STEP_AHEAD s more; so it
    // doesn't stop on the edge of the path's slack, a body's radius off the flank, nor in the path while its dive can't start. Not one
    // whose hull comes at it still with no spot to go to: its old spot may lie across the path)
    for &(who, spot, left) in &ai.steps {
        if spots.iter().any(|s| s.0 == who) || dived.contains(&who) || stuck.contains(&who) {
            continue;
        }
        let left = left - dt;
        let going = squad.0.iter().find(|m| m.who() == who).is_some_and(|m| reacts(m) && m.position.xz().distance(spot.xz()) > LANE_STOP);
        if left > 0.0 && going {
            spots.push((who, spot, left));
        }
    }
    set_aside(spots.iter().map(|&(w, s, _)| (w, s)).collect());
    ai.steps = spots;
    ai.asked = asked;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// sdm_e10's hummer's hull (`Vehicle::hull`: x -1.72..1.73, y 0.01..2.27, z -2.88..2.97).
    const LO: Vec3 = Vec3::new(-1.72, 0.01, -2.88);
    const HI: Vec3 = Vec3::new(1.73, 2.27, 2.97);

    /// A hull standing with its model's origin at `at`, turned `yaw` (rad) about +y.
    fn hull(at: Vec3, yaw: f32) -> HullBox {
        HullBox::of(&Transform { translation: at, rotation: Quat::from_rotation_y(yaw), scale: Vec3::ONE }, (LO, HI))
    }

    /// The feet of a body standing on the hull's floor (the model's origin's height) at `x`, `z`.
    fn feet(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z)
    }

    /// #558: a hull coming straight at a body on its path's middle line is due when the body's way meets the box grown by a body's
    /// radius and `PATH_SLACK`; the way out is across the path (with no turn, to the path's right), and the body has the hull's half
    /// width and a body's radius to go; one off the line goes to its own side, the nearer by what it is off.
    #[test]
    fn a_body_in_the_path_is_due_when_the_grown_box_meets_it() {
        let h = hull(Vec3::ZERO, 0.0);
        let mid = (LO.z + HI.z) * 0.5;
        let half_z = (HI.z - LO.z) * 0.5;
        let half_x = (HI.x - LO.x) * 0.5;
        let middle_x = (LO.x + HI.x) * 0.5;
        // (coming on at 10 m/s toward -z: a body 20 m ahead of its middle)
        let ahead = |x: f32| threat(&h, |_| Vec3::new(0.0, 0.0, -10.0), feet(x, mid - 20.0));
        let t = ahead(middle_x).expect("on the line");
        assert!((t.time - (20.0 - half_z - BODY_RADIUS - PATH_SLACK) / 10.0).abs() < 1e-4, "{t:?}");
        assert!((t.speed - 10.0).abs() < 1e-4);
        // (the right of a hull going -z is +x)
        assert!(t.out.abs_diff_eq(Vec3::X, 1e-5), "{t:?}");
        assert!((t.span - half_x).abs() < 1e-4 && t.off.abs() < 1e-4);
        assert!((t.clear() - (half_x + BODY_RADIUS)).abs() < 1e-4 && (t.clear_back() - (half_x + BODY_RADIUS)).abs() < 1e-4);
        let left = ahead(middle_x - 1.0).expect("a metre off the line");
        assert!(left.out.abs_diff_eq(Vec3::NEG_X, 1e-5) && (left.off - 1.0).abs() < 1e-4, "{left:?}");
        assert!((left.clear() - (half_x + BODY_RADIUS - 1.0)).abs() < 1e-4 && (left.clear_back() - (half_x + BODY_RADIUS + 1.0)).abs() < 1e-4);
        let right = ahead(middle_x + 1.0).expect("a metre off the other way");
        assert!(right.out.abs_diff_eq(Vec3::X, 1e-5) && (right.off - 1.0).abs() < 1e-4, "{right:?}");
        // (a body already in the box: due now)
        let inside = threat(&h, |_| Vec3::new(0.0, 0.0, -10.0), feet(middle_x, mid - half_z)).expect("at the nose");
        assert_eq!(inside.time, 0.0);
    }

    /// #558: no threat for a body beside the path (beyond the grown box), behind the hull, over its roof, or from a hull that stands;
    /// a near miss, within the slack, is one.
    #[test]
    fn a_body_out_of_the_path_is_left_alone() {
        let h = hull(Vec3::ZERO, 0.0);
        let mid = (LO.z + HI.z) * 0.5;
        let half_x = (HI.x - LO.x) * 0.5;
        let middle_x = (LO.x + HI.x) * 0.5;
        let go = |_: Vec3| Vec3::new(0.0, 0.0, -10.0);
        let edge = half_x + BODY_RADIUS + PATH_SLACK;
        assert!(threat(&h, go, feet(middle_x + edge + 0.1, mid - 20.0)).is_none(), "beside");
        assert!(threat(&h, go, feet(middle_x - edge - 0.1, mid - 20.0)).is_none(), "beside, the other side");
        assert!(threat(&h, go, feet(middle_x, mid + 20.0)).is_none(), "behind");
        assert!(threat(&h, go, Vec3::new(middle_x, HI.y + 0.5, mid - 3.0)).is_none(), "over the roof");
        assert!(threat(&h, |_| Vec3::ZERO, feet(middle_x, mid - 3.0)).is_none(), "a hull that stands");
        assert!(threat(&h, go, feet(middle_x + edge - 0.1, mid - 20.0)).is_some(), "a near miss");
    }

    /// #558: a body on the middle line of a turning hull (the line along the hull's motion at the body) goes away from the way the turn
    /// sweeps the hull's part there.
    #[test]
    fn on_the_line_the_body_goes_away_from_the_turn() {
        let h = hull(Vec3::ZERO, 0.0);
        let middle = h.middle;
        let body = feet(middle.x, middle.z - 10.0);
        for (w, out_x) in [(0.05, 1.0), (-0.05, -1.0)] {
            // (turning about +y, anticlockwise from above for w > 0: a point ahead of the middle (-z) is swept toward -x; the middle
            // slides the other way, so that the motion at the body is straight ahead and the body is on its line)
            let turn = Vec3::new(0.0, w, 0.0);
            let sweep = turn.cross(body - middle);
            let at = |p: Vec3| Vec3::new(0.0, 0.0, -10.0) - sweep + turn.cross(p - middle);
            assert!(at(body).abs_diff_eq(Vec3::new(0.0, 0.0, -10.0), 1e-5) && sweep.x * w < 0.0);
            let t = threat(&h, at, body).expect("in the path");
            assert!((t.out.x - out_x).abs() < 1e-4 && t.off.abs() < 1e-4, "{t:?}");
        }
    }

    /// #558: the way out is the world's: a hull turned half round (facing +z) coming on, its path's right is the world's -x.
    #[test]
    fn the_way_out_is_the_worlds() {
        let h = hull(Vec3::new(20.0, 16.9, -23.0), std::f32::consts::PI);
        let t = threat(&h, |_| Vec3::new(0.0, 0.0, 10.0), Vec3::new(h.middle.x, 16.9, h.middle.z + 15.0)).expect("ahead");
        assert!(t.out.abs_diff_eq(Vec3::NEG_X, 1e-4), "{t:?}");
        assert!((t.time - (15.0 - (HI.z - LO.z) * 0.5 - BODY_RADIUS - PATH_SLACK) / 10.0).abs() < 1e-4, "{t:?}");
    }

    /// #558: the engine noise's radius, 15 m at a crawl and 60 at the hummer's top speed.
    #[test]
    fn the_engine_is_heard_farther_the_faster_it_goes() {
        assert_eq!(engine_radius(0.0), 15.0);
        assert_eq!(engine_radius(15.0), 60.0);
        assert!(engine_radius(5.0) < engine_radius(10.0));
    }

    /// #558 after #650: a hummer that has flooded has a dead engine, so it makes no noise however fast it coasts; one that runs does
    /// from `ENGINE_MOVING` up, and not at a creep under it.
    #[test]
    fn a_flooded_hummer_makes_no_engine_noise() {
        assert!(engine_runs(ENGINE_MOVING, false));
        assert!(engine_runs(15.0, false));
        assert!(!engine_runs(ENGINE_MOVING * 0.9, false), "a creep");
        assert!(!engine_runs(15.0, true), "flooded, coasting");
        assert!(!engine_runs(ENGINE_MOVING, true), "flooded, at a crawl");
    }

    /// The hummer of the seat's tests: sdm_e10's hull put at (20.2, 16.93, -23) turned half round (its front, the model's -z, to the
    /// world's +z), its doors' centre -0.42 along it, as in the recipes (docs/play/vehicles.md, "Vehicles 6").
    fn e10_place() -> (Mat4, f32) {
        (Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(20.2, 16.93, -23.0)), -0.42)
    }

    /// Whether the world point `p` is inside the hull's box of the hummer placed at `place`.
    fn in_hull(place: Mat4, p: Vec3) -> bool {
        let l = place.inverse().transform_point3(p);
        l.cmpge(LO).all() && l.cmple(HI).all()
    }

    /// #558: the seat is inside the hull, on the driver's side (the model's -x), a little behind the doors' centre (#984), his head over his
    /// hips over his feet.
    #[test]
    fn the_seat_is_inside_the_hull_on_the_drivers_side() {
        let (place, door_z) = e10_place();
        let points = seat_points(Seat::Driver, place, LO, HI, door_z);
        for p in [points.hips, points.head, points.feet] {
            assert!(in_hull(place, p), "{p}");
            let l = place.inverse().transform_point3(p);
            assert!(l.x < (LO.x + HI.x) * 0.5 && (l.z - door_z - SEAT_BACK).abs() < 1e-4, "{l}");
        }
        assert!(points.head.y > points.hips.y && points.hips.y > points.feet.y);
        // (in the world, turned half round: the model's -x is +x; 0.5 m from the middle line, 0.005, and 0.3 behind the doors' centre)
        assert!(points.hips.abs_diff_eq(Vec3::new(20.2 + 0.495, 16.93 + SEAT_HIPS, -23.0 - door_z - 0.3), 1e-4), "{}", points.hips);
    }

    /// #561: the front passenger sits as the driver does, mirrored to the hull's right (the model's +x), further from the door's inner face
    /// (x 1.30) than the broadest rider's elbow is out (0.53 m, #668's leads); the two in the back sit on the bed's side boxes behind the
    /// cab (#668), either side of the middle line, their hips over the boxes' top, their feet on the bed's floor between the boxes and their
    /// heads over the cab's roof line (the hull's top); the feet and the hips of every seat are inside the hull's box, the head over the
    /// hips over the feet. A kneeler's feet are on the floor: the cab's under the seat, the bed's on its panel on the seat's side.
    #[test]
    fn the_riders_sit_inside_the_hull() {
        let (place, door_z) = e10_place();
        let local = |p: Vec3| place.inverse().transform_point3(p);
        let driver = seat_points(Seat::Driver, place, LO, HI, door_z);
        let front = seat_points(Seat::Front, place, LO, HI, door_z);
        let middle = (LO.x + HI.x) * 0.5;
        let (d, f) = (local(driver.hips), local(front.hips));
        assert!((d.x - middle + (f.x - middle)).abs() < 1e-4 && (d.y - f.y).abs() < 1e-4 && (d.z - f.z).abs() < 1e-4, "the driver's mirror: {d} {f}");
        assert!(f.x > middle && f.x < 1.30 - 0.53 && in_hull(place, front.head), "{f}");
        for seat in [Seat::Front, Seat::BackLeft, Seat::BackRight] {
            let p = seat_points(seat, place, LO, HI, door_z);
            for q in [p.hips, p.feet] {
                assert!(in_hull(place, q), "{seat:?} {q}");
            }
            assert!(p.head.y > p.hips.y && p.hips.y > p.feet.y);
        }
        for seat in [Seat::BackLeft, Seat::BackRight] {
            let (hips, head) = (local(seat_points(seat, place, LO, HI, door_z).hips), local(seat_points(seat, place, LO, HI, door_z).head));
            assert!(head.y > HI.y && head.z < HI.z, "{seat:?} {head}");
            // (on a side box, x ±0.70..±1.30, a little over its top)
            assert!(hips.x.abs() > 0.70 && hips.x.abs() < 1.30 && hips.y > BED_BOX_TOP && hips.y < BED_BOX_TOP + 0.2, "{seat:?} {hips}");
        }
        for (seat, side) in [(Seat::BackLeft, -1.0), (Seat::BackRight, 1.0)] {
            let feet = local(seat_points(seat, place, LO, HI, door_z).feet);
            let hips = local(seat_points(seat, place, LO, HI, door_z).hips);
            // (on the bed's floor panel: x -0.67..0.66, z 0.82..2.67, 1.33 up; FEET_AHEAD in from the hips)
            assert!((feet.y - BED_FLOOR).abs() < 1e-4 && feet.z > 0.82 && feet.z < 2.67 && feet.x.abs() < 0.66, "{seat:?} {feet}");
            assert!((feet.x - middle) * side > 0.0 && ((hips.x - feet.x).abs() - FEET_AHEAD).abs() < 1e-4, "{seat:?} {feet}");
            let kneel = kneel_local(seat, LO, HI, door_z);
            assert!((kneel.y - BED_FLOOR).abs() < 1e-4 && kneel.x.abs() < 0.66 && (kneel.x - middle) * side > 0.0, "{seat:?} {kneel}");
        }
        assert!(kneel_local(Seat::Front, LO, HI, door_z).abs_diff_eq(local(front.feet), 1e-4));
    }

    /// #561: a shot aimed at a rider's hips or head is one that passes the hummer (the riders are not safe); one aimed at the driver's,
    /// or a little off a rider's, isn't.
    #[test]
    fn a_shot_at_a_rider_passes_the_hummer() {
        let (place, door_z) = e10_place();
        let at = |s: Seat| seat_points(s, place, LO, HI, door_z);
        let list = vec![(Who::Squad(3), Seat::Driver, at(Seat::Driver)), (Who::Squad(0), Seat::Front, at(Seat::Front)),
                        (Who::Squad(1), Seat::BackRight, at(Seat::BackRight))];
        assert!(at_a_rider(&list, at(Seat::Front).hips) && at_a_rider(&list, at(Seat::BackRight).head));
        assert!(!at_a_rider(&list, at(Seat::Driver).hips), "the driver's: the hull shields him");
        assert!(!at_a_rider(&list, at(Seat::Front).hips + Vec3::Y * (SEAT_END + 0.05)));
        assert!(!at_a_rider(&list, at(Seat::BackLeft).hips), "an empty seat");
    }

    /// #558: a ray is one to the driver when an end is at his head or his hips, either way round: the sight ray, the muzzle's corridors
    /// and the cover's flank test end there, ATTACK_VARY's line `LINE_MORE` past the hips; a ray that ends a little further off, or at
    /// his feet, which no ray to him ends at, isn't.
    #[test]
    fn a_ray_to_the_seat_is_one_to_the_driver() {
        let (place, door_z) = e10_place();
        let points = seat_points(Seat::Driver, place, LO, HI, door_z);
        let shooter = Vec3::new(35.0, 18.4, -9.0);
        assert!(points.ends(shooter, points.head) && points.ends(points.head, shooter));
        assert!(points.ends(shooter, points.hips));
        let way = (points.hips - shooter).normalize();
        assert!(points.ends(shooter, points.hips + way * super::super::vary::LINE_MORE), "ATTACK_VARY's line");
        assert!(!points.ends(shooter, points.hips + way * (SEAT_END + 0.01)));
        assert!(!points.ends(shooter, points.feet));
    }

    /// #558's review: a muzzle inside the hull's box over the bonnet (a friend hugging the hummer's flank) aiming across the bonnet at
    /// an enemy beyond the driver's side is no ray to the driver, either way round, so the hummer isn't left out of it and blocks it as
    /// it blocks any ray. (While any end inside the box was taken for the driver's, Hawk's corridor across it was clear and her rounds
    /// went into the player's hummer.) Nor is a ray from beside the cab, inside the box, across the cab and past the seat.
    #[test]
    fn a_muzzle_over_the_bonnet_is_no_ray_to_the_driver() {
        let (place, door_z) = e10_place();
        let points = seat_points(Seat::Driver, place, LO, HI, door_z);
        let at = |x: f32, y: f32, z: f32| place.transform_point3(Vec3::new(x, y, z));
        // (the model's -z is its front: the bonnet runs back from the nose at LO.z; +x is the passenger's side)
        let muzzle = at(1.2, 1.4, -2.3);
        let enemy = at(-8.0, 1.2, -2.3);
        assert!(in_hull(place, muzzle) && !in_hull(place, enemy));
        assert!(!points.ends(muzzle, enemy) && !points.ends(enemy, muzzle));
        let beside_cab = at(1.6, 1.4, door_z);
        assert!(in_hull(place, beside_cab) && !points.ends(beside_cab, at(-8.0, 1.4, door_z)));
    }

    /// #558: a friend steps aside to the near side when it has room; with none there, to the far side only when its start and its run
    /// across at `CROSS_SPEED` are done before the hull is due, a kneel's getting up counted in the start; once crossing, the far side
    /// is kept with no time asked again (#558's review: a friend was left standing halfway across), and tried first.
    #[test]
    fn the_far_side_is_kept_once_taken() {
        // (a friend at the origin, 0.5 m off the middle line of the path of a hull 1.725 m across on each side, its way out +x: the
        // near spot 1.725 + 0.4 - 0.5 + 1 = 2.625 m out, the far one 1.725 + 0.4 + 0.5 + 1 = 3.625 m back, 0.893 s at CROSS_SPEED)
        let t = |time: f32| Threat { time, speed: 2.0, out: Vec3::X, span: 1.725, off: 0.5 };
        let (near, far) = (Vec3::new(2.625, 0.0, 0.0), Vec3::new(-3.625, 0.0, 0.0));
        let anywhere = |_: Vec3| true;
        let walled = |s: Vec3| s.x < 0.0;
        let at = |s: Option<Vec3>| s.map(|s| (s * 1000.0).round() / 1000.0);
        assert_eq!(at(step_spot(&t(2.0), Vec3::ZERO, CROSS_START, false, anywhere)), Some(near));
        assert_eq!(at(step_spot(&t(2.0), Vec3::ZERO, CROSS_START, false, walled)), Some(far));
        let short = CROSS_START + 0.8;
        assert_eq!(step_spot(&t(short), Vec3::ZERO, CROSS_START, false, walled), None, "no time to cross");
        assert_eq!(at(step_spot(&t(short), Vec3::ZERO, CROSS_START, true, walled)), Some(far), "crossing already: kept");
        assert_eq!(at(step_spot(&t(0.1), Vec3::ZERO, CROSS_START, true, walled)), Some(far), "kept to the last");
        assert_eq!(step_spot(&t(1.5), Vec3::ZERO, CROSS_START + 0.9, false, walled), None, "a kneel's getting up first: no time");
        assert_eq!(at(step_spot(&t(2.0), Vec3::ZERO, CROSS_START, true, anywhere)), Some(far), "crossing: the far side first");
        assert_eq!(at(step_spot(&t(2.0), Vec3::ZERO, CROSS_START, true, |s: Vec3| s.x > 0.0)), Some(near), "no room across: the near side");
        assert!(far_side(far, Vec3::ZERO, Vec3::X) && !far_side(near, Vec3::ZERO, Vec3::X));
    }

    /// #558's review: a body dives the way out when the feelers find it clear; walled, across the path when it is in the hull's sweep;
    /// in the path's slack alone, walled on its side, it doesn't dive (crossing would put it in front of the hull), nor with both ways
    /// walled.
    #[test]
    fn a_walled_way_out_is_not_dived_into() {
        // (on the path's right, its way out +x: 1.0 m off the line of a hull 1.725 m across, so 1.125 m to go; 2.3 m off, in the slack)
        let t = |off: f32| Threat { time: 0.5, speed: 6.0, out: Vec3::X, span: 1.725, off };
        let walled = |d: Vec3| d.x < 0.0;
        assert_eq!(dive_way(&t(1.0), |_| true), Some(Vec3::X));
        assert_eq!(dive_way(&t(1.0), walled), Some(Vec3::NEG_X), "in the sweep: across the path");
        assert_eq!(dive_way(&t(2.3), walled), None, "in the slack alone: it stays");
        assert_eq!(dive_way(&t(2.3), |_| true), Some(Vec3::X), "in the slack, its side open: away");
        assert_eq!(dive_way(&t(1.0), |_| false), None, "both ways walled");
    }

    /// #558: a friend gets going on its run across after `CROSS_START`, and after the rest of what it is doing that the run waits for:
    /// a kneel's getting up, a dodge.
    #[test]
    fn getting_going_waits_for_the_action() {
        let mut m = Player::new(0);
        assert_eq!(start_time(&m), CROSS_START);
        m.action = Action::Rising;
        m.action_left = 0.4;
        assert!((start_time(&m) - (CROSS_START + 0.4)).abs() < 1e-6);
        m.action = Action::Dodge { left: true };
        m.action_left = -0.1;
        assert_eq!(start_time(&m), CROSS_START);
    }

    /// #558's review: leaving the map (`OnExit(AppState::Playing)`) starts the module over: nothing kept of the last map's ride (its
    /// hummer and objects, the engine's timer, the asks, the steps aside, whose spots the next map's first frame would hold), and the
    /// seat and the spots aside are gone. (The seat is put far under the world and the step to a `Who` no other test has: the statics
    /// are the process's.)
    #[test]
    fn leaving_the_map_starts_over() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin)).insert_state(AppState::Playing).add_plugins(plugin);
        let who = Who::Npc(9558, 0);
        let spot = Vec3::new(0.0, -500.0, 3.0);
        let points = SeatPoints { hips: Vec3::new(0.0, -500.0, 0.0), head: Vec3::new(0.0, -499.35, 0.0), feet: Vec3::new(0.0, -500.45, 0.0) };
        app.insert_resource(VehicleAi { ride: Some((82, vec![82])), engine: 0.25, asked: vec![(82, who, false)], steps: vec![(who, spot, 1.0)] });
        let frame = RideFrame { place: Mat4::from_translation(Vec3::new(0.0, -500.0, 0.0)), lo: Vec3::ZERO, hi: Vec3::ONE, door_z: 0.0 };
        set_seats(Some(Seats { list: vec![(who, Seat::Driver, points)], own: vec![82], frame }));
        set_aside(vec![(who, spot)]);
        app.update();
        assert!(app.world().resource::<VehicleAi>().ride.is_some(), "kept while the map is played");
        assert_eq!(aside(who), Some(spot));
        app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Menu);
        app.update();
        let ai = app.world().resource::<VehicleAi>();
        assert!(ai.ride.is_none() && ai.engine == 0.0 && ai.asked.is_empty() && ai.steps.is_empty());
        assert_eq!(aside(who), None);
        assert_eq!(passes(Vec3::ZERO, points.head), None, "no seat");
    }

    /// #558: the hull's box in the world: its middle the box's middle turned with the hummer, its axes the hummer's, its half sizes the
    /// box's.
    #[test]
    fn the_hull_box_turns_with_the_hummer() {
        let h = hull(Vec3::new(10.0, 2.0, 5.0), std::f32::consts::FRAC_PI_2);
        let turned = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * ((LO + HI) * 0.5);
        assert!(h.middle.abs_diff_eq(Vec3::new(10.0, 2.0, 5.0) + turned, 1e-5), "{}", h.middle);
        assert!(h.axes[0].abs_diff_eq(Vec3::NEG_Z, 1e-5) && h.axes[2].abs_diff_eq(Vec3::X, 1e-5));
        assert!(h.half.abs_diff_eq((HI - LO) * 0.5, 1e-5));
    }
}
