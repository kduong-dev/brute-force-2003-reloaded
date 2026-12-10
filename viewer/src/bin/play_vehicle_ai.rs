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
//!   (`SEAT_SIDE`, `SEAT_HIPS`, `SEAT_HEAD`, `SEAT_FLOOR`: `seat_of`) and is a target again (play.rs `sight_list`). Every rule about a
//!   character contact (kind 1: the scan, the identification, the pair ray, the muzzle corridor, the attack check, the target pick, a
//!   squad's broadcast, the forgetting) works on him unchanged, keyed by his `Who`, and the same contact goes on with the body where it
//!   stands from the frame he gets out (PARKED is cleared at once, play_vehicles.rs `leave`, and so is the seat).
//! * **The rays to him pass the hummer** (`passes`, `clear_past`): the game's pair ray has the objects of both its ends on its
//!   exclusion list (FUN_0004cfd0 puts them there, FUN_000df0a0 skips them), and the driver's end is his hummer and its cargo. A ray
//!   with an end inside the hull is taken for a ray to him (play_brain.rs `line_of_sight` and `corridor`, and so the cover's flank
//!   test and ATTACK_VARY's line, which call them). The hummer is open (its windows): the AI sees him through it.
//! * **The shots meet the hummer** (the ticket's simple rule: its body shields him): an AI aims at the contact's hips, the seat, and the
//!   shot's own ray (`shots::hit_normal`, which passes no object) meets the hull first. The hit is then a breakable object's, as a shot
//!   at a barrel's (play_scenery.rs `hit_scenery`: the roll x the shooter's factors x the falloff, then the hummer's own factor for the
//!   damage type, FUN_002232d0), and the driver takes nothing (#649, `vehicles::safe_inside`). The body parked beside the hummer is met
//!   by no shot, bolt or missile on the way (play.rs's AI shots, play_bolts.rs `units_met`, play_missile.rs `tick` and its launch's
//!   target): it is in the hummer. A rider who isn't safe (the product owner's call for #561's squad riders) would be a seat of its own,
//!   seen as this one is; nothing below takes the driver for the only one who can be.
//! * **The engine is heard** (`watch`): while the ride's hummer moves, the driver posts EVT_SOUND_QUIET_UNIDENTIFIED (52), the
//!   movement noise (FUN_0001aeb0's event, every 0.5 s as its timer), from his seat, at a radius that grows with the speed
//!   (`ENGINE_BASE`, `ENGINE_PER_SPEED`: play_hearing.rs `engine`); the hearing rule (FUN_0004d230) takes it to the hostile brains,
//!   which turn to it (INVESTIGATE_GUARD, play_alarm.rs). The horn isn't heard (#645: not this ticket).
//! * **Out of its way** (`watch`, `threat`), modelled on the game's one "get away from this" reaction, a grenade near (FUN_00043f00:
//!   EVT_GRENADE_NEAR, whose entry draws GOAL_DIVE): an AI character that a hummer's hull, coming on at `DIVE_SPEED` or more, will reach
//!   within `DIVE_AHEAD` s at its velocity now dives out of the path (`Player::dive_from`, the grenade's dive in play.rs `step_player`:
//!   GOAL_DIVE's start, whose DODGE cooldown play_squad_hit.rs `dived` sets), across it toward the side of the path's middle line it is
//!   on (on the line, away from the way the hull's turn sweeps; to the other side when the first has no room). A friend of the player's
//!   side it will reach within `STEP_AHEAD` s steps aside first (`aside`: play.rs `squad_ai` runs to a spot `STEP_CLEAR` beyond the
//!   path, over the follow, and goes on until within the lane step's `LANE_STOP` of it, as its lane step does). The follow is what
//!   takes the spot: a squad member in FOLLOW or WINGMAN (play_orders.rs `think`), a test map NPC that follows, a level character
//!   whose brain follows (play_brain.rs); one in GUARD or MOVE_OUT, or an NPC that fights without following, only dives. Enemies only
//!   dive: their goals walk them (play_goals.rs), which this doesn't drive.
//!   Who doesn't react: the controlled character, the dead, those out of the world, the body parked in the ride, a test map dummy or a
//!   frozen character, and one held by a script or a test hook. Whatever doesn't get out of the way is hit as before
//!   (play_vehicle_impacts.rs, Vehicles 5). The game's GOAL_DIVE also sets a DIVE cooldown of 7 s (0x40af0), which the demo's dive has
//!   never kept (the grenade's either): a body still in the way when its dive ends dives again.
//!
//! **Where it runs.** One system, `watch`, in the ride's schedule (`VehicleUpdate`, play_vehicles.rs), after the impacts' `run_over`
//! and before the view (`place_view`): the hummers are where this frame's drive has put them. What it decides is read in the next
//! frame's `Update` (the seat by the sight list, the dive by the step, the step aside by the follow, the noise by the hearing's
//! delivery), when the hummers are still where it saw them. It keeps the seat and the steps aside in statics (`SEAT`, `ASIDE`), as
//! play_vehicles.rs keeps `PARKED`, so that the `Update` chain reads them without this module's resource and no schedule's order moves;
//! a map's end clears them (`leave_map`, from play_vehicles.rs's).
//!
//! **Hooks.** None of its own: an enemy or a friend in the way (`BF_TEST_NPC=<s>,<type>,<enemy|friend>,fight,x,z`), a match's bots
//! (`BF_MATCH`), the hummer put down and driven (`BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`). `BF_VEHICLE_LOG=1`
//! logs the seat the AI sees, each engine noise and each dive and step aside asked; `BF_COMBAT_LOG` (the dive's start, the shots),
//! `BF_SCENERY_LOG` (the hummer's hit points), `BF_SIGHT_LOG` and `BF_HEARING_LOG` the rest. docs/play/vehicles.md, "Vehicles 6", has
//! the recipes and what they showed.

use std::sync::Mutex;

use super::driving::Driving;
use super::vehicles::{self, VehicleControl, VehicleUpdate};
use super::*;

/// Where the driver sits in the hummer, in its model's frame: `SEAT_SIDE` of the way from the hull's middle line to the driver's side
/// (local -x, play_vehicles.rs `Side::Driver`: a guess there, left-hand drive), at the doors' centre along it (`Vehicle::door_z`), his
/// hips `SEAT_HIPS` m and his head `SEAT_HEAD` m over the model's origin (the ground between the wheels) and his feet on the cab's floor
/// `SEAT_FLOOR` m up. **Invented**: the model has no seat; a man seated in a cab whose roof is 2.27 m up (sdm_e10's hull), his head
/// node (`brain::ray_point`'s point on foot) under the roof.
const SEAT_SIDE: f32 = 0.5;
const SEAT_HIPS: f32 = 1.15;
const SEAT_HEAD: f32 = 1.8;
const SEAT_FLOOR: f32 = 0.7;
/// How far outside the hull's box (m) a ray's end may be and still be taken for the driver's (`Seat::holds`): the seat is well inside
/// it; this is room for rounding. **Invented**.
const INSIDE_SLACK: f32 = 0.05;
/// The engine noise's timer (s): the movement noise's (play_hearing.rs `STEP_EVERY`, FUN_0001aeb0's 0.5 s), counted down while the
/// hummer moves and started again each time it runs out, when the noise is posted; started at a ride's first frame.
const ENGINE_EVERY: f32 = 0.5;
/// The speed (m/s) under which the ride's hummer posts no engine noise, as a character standing posts none (FUN_0001aeb0's gait is
/// none). **Invented**: play_vehicle_impacts.rs `NUDGE_SPEED`'s creep.
const ENGINE_MOVING: f32 = 0.3;
/// The engine noise's radius (m): `ENGINE_BASE` + `ENGINE_PER_SPEED` x the speed (m/s), 15 at a crawl and 60 at the hummer's top speed
/// (15 m/s). **Invented**: the base is a dash's footstep (play_hearing.rs: 1.0 x 15), the loudest movement noise the game has; the top
/// a rifle's round (the Saryl-45's `noise-factor`, 60), which a mutant (hearing value 50) hears as far as the radius.
const ENGINE_BASE: f32 = 15.0;
const ENGINE_PER_SPEED: f32 = 3.0;
/// The speed (m/s) from which a hummer coming at a character makes it dive: play_vehicle_impacts.rs `HURT_SPEED`, from which its
/// run-in hurts (slower, it pushes the body aside unhurt). **Invented**, as that one.
const DIVE_SPEED: f32 = 3.0;
/// How soon (s) the hull must be due to reach a character, at its velocity now, for the character to dive. **Fitted to the dive**:
/// Tex's dive (the grenade's, `BF_TEST_DIVE=1.5` on sdm_e10) starts the frame after it is asked, moves him 0.06 m in its first 0.13 s,
/// 2.1 m (half the hull's width and a body's radius: what a body on the path's middle line has to go) by 0.47 s and 5.7 m in all, so
/// one asked a second ahead is clear of a hummer that keeps its speed with about half a second to spare.
const DIVE_AHEAD: f32 = 1.0;
/// How soon (s) the hull must be due to reach a friend for it to step aside (`aside`), and the speed (m/s) from which it does.
/// **Invented**: a friend standing in the hummer's way moves before a dive is needed (the step's run, 4 to 5 m/s, takes about 0.8 s
/// to the spot from the path's middle line); from a creep (`NUDGE_SPEED`'s), the speed at which the hull starts to push a body.
const STEP_AHEAD: f32 = 2.5;
const STEP_SPEED: f32 = 0.3;
/// How much wider (m) than the hull and a body's radius a body's way through the hull's frame is tested (`threat`): a near miss counts.
/// **Invented**.
const PATH_SLACK: f32 = 0.3;
/// How far beyond the path's edge (m) the spot a friend steps aside to is. **Invented**: a stride and a half.
const STEP_CLEAR: f32 = 1.0;
/// How fast (m/s) a friend is taken to run across the path when the near side has no room and it steps aside to the far side: Flint's
/// run, 4.06 m/s (his clips' ground speed, the slowest run of the squad's four: Tex 4.80, Brutus 4.54, Hawk 5.02, the play log's
/// "ground" lists). The far side is taken only when the hull is due later than that run across takes; else no step (`watch`).
const CROSS_SPEED: f32 = 4.06;
/// How near (m) the path's middle line a body is on it, for its way out to be taken from the hull's turn instead of its own side
/// (`threat`). **Invented**.
const ON_LINE: f32 = 0.1;
/// How far out (m) the side a body dives to is tested for room for it (`Arena::clear`): past where it is clear of a hull on the line
/// (2.1 m), well short of where Tex's dive puts him down (5.7 m). **Invented**.
const DIVE_ROOM: f32 = 2.5;

/// The driver's seat as the AI sees it while a ride runs (`watch`), else None: see `Seat`.
static SEAT: Mutex<Option<Seat>> = Mutex::new(None);
/// The spots the friends in a hummer's way step aside to, this frame (`watch`), by who they are: read by play.rs `squad_ai` (`aside`).
static ASIDE: Mutex<Vec<(Who, Vec3)>> = Mutex::new(Vec::new());

/// The driver in the player's hummer as the AI sees him (`SEAT`).
#[derive(Clone, Debug)]
struct Seat {
    /// who he is: the body parked in the ride (play_vehicles.rs `parks`)
    who: Who,
    /// where he is seen (`SeatPoints`)
    points: SeatPoints,
    /// the hummer's placement's inverse (a world point into its model's frame) and its hull's box there (`Vehicle::hull`): a ray's end
    /// inside it is his (`holds`)
    inverse: Mat4,
    lo: Vec3,
    hi: Vec3,
    /// the placed objects a ray to him leaves out: the hummer's and what stood inside its hull at the ride's start (play_vehicle_camera.rs
    /// `own_objects`, the cargo play_driving.rs carries)
    own: Vec<u32>,
}

impl Seat {
    /// Whether `p` is inside the hummer's hull (`INSIDE_SLACK` to spare).
    fn holds(&self, p: Vec3) -> bool {
        let l = self.inverse.transform_point3(p);
        l.cmpge(self.lo - Vec3::splat(INSIDE_SLACK)).all() && l.cmple(self.hi + Vec3::splat(INSIDE_SLACK)).all()
    }
}

/// Where the AI sees the driver (`seat_of`, play.rs `sight_list`): his hips (the contact's point: the aim, the reach, the field of view,
/// the last place seen, `Seen::hips`), his head (the end of the sight ray and of the muzzle's first corridor, `Seen::head`) and his feet
/// (`Seen::feet`), in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SeatPoints {
    pub hips: Vec3,
    pub head: Vec3,
    pub feet: Vec3,
}

/// The seat's points of a hummer placed at `place` (its model's frame to the world, `Vehicle::place`) with hull `lo..hi` and its doors'
/// centre at `door_z` along it (`SEAT_SIDE`, `SEAT_HIPS`, `SEAT_HEAD`, `SEAT_FLOOR`).
fn seat_points(place: Mat4, lo: Vec3, hi: Vec3, door_z: f32) -> SeatPoints {
    let middle = (lo.x + hi.x) * 0.5;
    let x = middle + (lo.x - middle) * SEAT_SIDE;
    let at = |y: f32| place.transform_point3(Vec3::new(x, y, door_z));
    SeatPoints { hips: at(SEAT_HIPS), head: at(SEAT_HEAD), feet: at(SEAT_FLOOR) }
}

/// Where the AI sees `u`, if `u` is the driver of the player's hummer (the body parked in the ride, play_vehicles.rs `parks`, whose
/// seat `watch` has placed): his seat's points. None for anyone else, and for the parked body before the ride's first `watch`.
pub(super) fn seat_of(u: &Player) -> Option<SeatPoints> {
    if !vehicles::parks(u) {
        return None;
    }
    SEAT.lock().ok()?.as_ref().filter(|s| s.who == u.who()).map(|s| s.points)
}

/// The placed objects a sight ray or a muzzle corridor between `a` and `b` passes (`clear_past`): the driver's hummer and its cargo when
/// either end is inside its hull (the game's pair ray leaves the objects of its ends out, FUN_0004cfd0), else None. play_brain.rs
/// `world_clear` asks it of every ray.
pub(super) fn passes(a: Vec3, b: Vec3) -> Option<Vec<u32>> {
    let seat = SEAT.lock().ok()?;
    let s = seat.as_ref()?;
    (s.holds(a) || s.holds(b)).then(|| s.own.clone())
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

/// The seat set (a ride's frame) or cleared.
fn set_seat(seat: Option<Seat>) {
    if let Ok(mut s) = SEAT.lock() {
        *s = seat;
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

/// Leaving the map (play_vehicles.rs `leave_map`): no seat and no step aside goes on into the next one.
pub fn leave_map() {
    set_seat(None);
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

/// Whether `m` gets out of a hummer's way (see the module notes): an AI character alive and in the world, not the body parked in the ride,
/// not a test map dummy (an NPC not set to fight, as the grenade's dive leaves them, play_grenade.rs) nor a frozen one, and not held by a
/// script, a scripted walk or a test hook.
fn reacts(m: &Player) -> bool {
    !m.dead && !m.absent && !m.controlled && !m.stand_in && !m.held && m.script_walk.is_empty() && !m.test_hold && !m.held_in_place
        && !m.enemy.frozen && m.npc.is_none_or(|n| n.fight) && !vehicles::parks(m)
}

/// Whether a body can stand with its feet at `feet` (`Arena::clear`, an AI's body: the hinters hold it).
fn room(arena: &world::Arena, feet: Vec3) -> bool {
    arena.clear(Vec2::new(feet.x, feet.z), BODY_RADIUS, feet.y, feet.y + BODY_HEIGHT, STEP_UP, world::Mover::Ai)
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
    /// the steps aside going on: who, the spot, and how long (s) it is still held once no hull comes at it (`watch`)
    steps: Vec<(Who, Vec3, f32)>,
}

/// The module's system, in the ride's schedule (see the module notes).
pub fn plugin(app: &mut App) {
    app.init_resource::<VehicleAi>()
        .add_systems(VehicleUpdate, watch.after(super::vehicle_impacts::run_over).before(super::vehicle_camera::place_view)
            .run_if(in_state(AppState::Playing)));
}

/// The frame's look at the hummers, after this frame's drive and impacts (see the module notes):
/// * the seat: while the player rides (the ride's hummer, its body parked), the driver's seat where the hummer is now (`seat_points`)
///   and what a ray to him passes, for the next frame's sight list; cleared on foot;
/// * the engine: while the ride's hummer moves at `ENGINE_MOVING` or more, its timer counted down, and each time it runs out the driver
///   posts the noise at `engine_radius` of the speed, from the seat (play_hearing.rs `engine`, delivered in the next frame's
///   `update_player`);
/// * the way: for each hummer awake and whole (`Car::whole`) and each AI character that reacts (`reacts`), the `Threat` its hull makes:
///   a dive asked (`Player::dive_from`, a metre against the way out, unless it dives already) when the hull is due within `DIVE_AHEAD` s
///   and comes on at `DIVE_SPEED` or more, to the other side when the way out has no room `DIVE_ROOM` out; else, for a friend of the
///   player's side, a step aside when the hull is due within `STEP_AHEAD` s at `STEP_SPEED` or more, to `STEP_CLEAR` beyond the
///   path on its own side if that has room, else on the far side if that has room and the run across at `CROSS_SPEED` is done before
///   the hull is due, else none; its spot held once the hull no longer comes at it until the friend is within `LANE_STOP` of it, dives
///   or stops reacting, for at most `STEP_AHEAD` s. Nothing of the way under a pause (the frame's time is none) or a cutscene.
///   BF_VEHICLE_LOG logs the seat as it is set and cleared, each noise, and each dive and step aside as it starts.
#[allow(clippy::too_many_arguments)]
pub(super) fn watch(mut ai: ResMut<VehicleAi>, driving: Res<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, mut player: ResMut<Player>,
                    mut squad: ResMut<Squad>, game: Res<GameData>) {
    let (now, dt, log) = (player.sim_time, frame_dt(&time), std::env::var("BF_VEHICLE_LOG").is_ok());
    // the seat
    let ride = ctl.riding().filter(|_| vehicles::parks(&player)).cloned();
    let mut seat = None;
    match &ride {
        Some(v) => {
            let object = v.object as u32;
            if ai.ride.as_ref().is_none_or(|r| r.0 != object) {
                ai.ride = Some((object, super::vehicle_camera::own_objects(v)));
                ai.engine = ENGINE_EVERY;
            }
            let own = ai.ride.as_ref().map_or_else(Vec::new, |r| r.1.clone());
            let place = v.place();
            let points = seat_points(place, v.hull.lo, v.hull.hi, v.door_z);
            let first = SEAT.lock().is_ok_and(|s| s.is_none());
            if log && first {
                println!("t {now:.2}: the AI sees {} in {}'s seat: hips at {:.2}, head at {:.2}; its rays to him pass objects {own:?} (#558)",
                         who_name(player.who(), &game.0), vehicles::name_of(v.name), points.hips, points.head);
            }
            seat = Some(points);
            set_seat(Some(Seat { who: player.who(), points, inverse: place.inverse(), lo: v.hull.lo, hi: v.hull.hi, own }));
        }
        None => {
            if ai.ride.take().is_some() && log {
                println!("t {now:.2}: {} is out of the hummer: the AI sees him where he stands (#558)", who_name(player.who(), &game.0));
            }
            set_seat(None);
        }
    }
    if dt <= 0.0 || script::in_cutscene() {
        set_aside(vec![]);
        ai.asked.clear();
        ai.steps.clear();
        return;
    }
    // the engine
    if let (Some(v), Some(points)) = (&ride, seat) {
        let speed = driving.cars().iter().find(|c| c.object == v.object as u32).map_or(0.0, |c| c.velocity().length());
        if speed >= ENGINE_MOVING {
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
    for car in driving.cars().iter().filter(|c| !c.asleep && c.whole(&arena)) {
        let hull = HullBox::of(&car.place(), car.body_box());
        for m in squad.0.iter_mut().filter(|m| reacts(m)) {
            let feet = Vec3::new(m.position.x, m.position.y + GROUND + m.height, m.position.z);
            let Some(t) = threat(&hull, |p| car.velocity_at(p), feet) else { continue };
            let who = m.who();
            let fresh = |dive: bool| log && !ai.asked.contains(&(car.object, who, dive));
            if t.speed >= DIVE_SPEED && t.time <= DIVE_AHEAD {
                // (the way out, or the other side when it has no room)
                let out = if room(&arena, feet + t.out * DIVE_ROOM) || !room(&arena, feet - t.out * DIVE_ROOM) { t.out } else { -t.out };
                let diving = matches!(m.action, Action::Dive);
                if !diving {
                    m.dive_from = Some(m.position - out);
                }
                if fresh(true) {
                    println!("t {now:.2}: {} bears down on {} at {:.2} m/s: due in {:.2} s, {:.2} m off the path's middle line, {:.2} m to go to be clear; {} \
                              (#558: the demo's 'hummer near', as EVT_GRENADE_NEAR -> GOAL_DIVE)", vehicles::name_of(car.name), who_name(who, &game.0),
                             t.speed, t.time, t.off, if out == t.out { t.clear() } else { t.clear_back() },
                             if diving { "diving already".to_string() }
                             else { format!("asked to dive toward {:.2}{}", out, if out == t.out { "" } else { " (the nearer side has no room)" }) });
                }
                asked.push((car.object, who, true));
                dived.push(who);
            } else if !damage::hostile(side, m.team) && t.speed >= STEP_SPEED && t.time <= STEP_AHEAD {
                // (the near side, else the far side if the run across it is done before the hull is due)
                let near = feet + t.out * (t.clear().max(0.0) + STEP_CLEAR);
                let across = t.clear_back() + STEP_CLEAR;
                let far = (t.time * CROSS_SPEED >= across).then(|| feet - t.out * across);
                let spot = [Some(near), far].into_iter().flatten().find(|&s| room(&arena, s));
                match spot {
                    Some(s) if !spots.iter().any(|x: &(Who, Vec3, f32)| x.0 == who) => spots.push((who, s, STEP_AHEAD)),
                    Some(_) => {}
                    None => stuck.push(who),
                }
                if fresh(false) {
                    println!("t {now:.2}: {} comes at {} at {:.2} m/s: due in {:.2} s; {} (#558)", vehicles::name_of(car.name), who_name(who, &game.0), t.speed,
                             t.time, spot.map_or("no spot beside its path to step aside to (no room on its side, no time to cross)".to_string(),
                                                 |s| format!("its spot beside the path {s:.2}, where the follow (play.rs squad_ai) runs")));
                }
                asked.push((car.object, who, false));
            }
        }
    }
    // (a step asked before and not now, the hull no longer coming at it: held until the friend is within the lane step's LANE_STOP
    // of its spot, dives or no longer reacts, for at most STEP_AHEAD s more; so it doesn't stop on the edge of the path's slack, a
    // body's radius off the flank. Not one whose hull comes at it still with no spot to go to: its old spot may lie across the path)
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

    /// #558: the seat is inside the hull, on the driver's side (the model's -x) at the doors, his head over his hips over his feet; a
    /// ray's end there is his, one a little outside the hull isn't.
    #[test]
    fn the_seat_is_inside_the_hull_on_the_drivers_side() {
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(20.2, 16.93, -23.0));
        let door_z = -0.42;
        let points = seat_points(place, LO, HI, door_z);
        let seat = Seat { who: Who::Squad(0), points, inverse: place.inverse(), lo: LO, hi: HI, own: vec![131] };
        for p in [points.hips, points.head, points.feet] {
            assert!(seat.holds(p), "{p}");
            let l = place.inverse().transform_point3(p);
            assert!(l.x < (LO.x + HI.x) * 0.5 && (l.z - door_z).abs() < 1e-4, "{l}");
        }
        assert!(points.head.y > points.hips.y && points.hips.y > points.feet.y);
        // (in the world, turned half round: the model's -x is +x; half the way from the middle line, 0.005, to the side, -1.72)
        assert!(points.hips.abs_diff_eq(Vec3::new(20.2 + 0.8575, 16.93 + SEAT_HIPS, -23.0 - door_z), 1e-4), "{}", points.hips);
        assert!(!seat.holds(place.transform_point3(Vec3::new(HI.x + 0.2, 1.0, 0.0))));
        assert!(!seat.holds(place.transform_point3(Vec3::new(0.0, HI.y + 0.2, 0.0))));
        assert!(seat.holds(place.transform_point3(Vec3::new(HI.x + INSIDE_SLACK * 0.5, 1.0, 0.0))));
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
