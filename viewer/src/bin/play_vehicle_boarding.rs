//! Vehicles: the squad mates out of reach come to the hummer and get in (#678, under the vehicles epic #552). #561's boarding takes
//! the mates near the hummer at the moment the player gets in; this one takes the rest: once the ride has started, a mate in a follow
//! mode who isn't aboard runs to a free door of the hummer, on a route and then round its hull, and gets in there, into a free seat on
//! that door's side, while the hummer is stopped or crawling.
//!
//! **What the real game does: nothing like it.** Its AI never rides anything (play_vehicle_riders.rs's notes: the lift goals
//! GOAL_VATOR_CALL, GOAL_TK_RIDE and GOAL_PATH_TO_LIFT are stubs, no personality draws them, EVT_RIDER_DEST has no entry), so there is
//! no function to follow and nothing footage can show. The run itself is the game's: MOVE_OUT's (FUN_00045fa0, play_orders.rs
//! `dash_to`) on the AI's routes (play_routes.rs, #335).
//!
//! **So every rule here is the demo's own** (the product owner's request on the ticket, 2026-12-11, and the rest the simplest that
//! fits #561's boarding, the follow and the routes; viewer/docs/squad/riding.md has the same list):
//!  - **Who comes** (`frame`): while a ride runs (the player at the wheel, or in a passenger's seat after a hand-over, the AI driver
//!    holding the hummer stopped), each of the squad's own mates (`vehicle_riders::mate`) in FOLLOW or WINGMAN that isn't aboard and
//!    may get in (`vehicle_riders::free`: alive, in the world, not held by a script or a hook, not frozen, in the air or thrown out),
//!    nearest the hull first (by slot order on a tie), one for each free seat. So the ticket's mate out of `BOARD_RANGE`, and as well
//!    one #561 left out for its height or the line from the door, one ordered back to Cover Me or Fire At Will after the ride started,
//!    and one a script took out of its seat once the script lets it go. A mate on Stand Ground or Move To stays where its order puts
//!    it, as at #561's boarding; a friendly NPC doesn't come (#561 takes one only for a dead mate's seat, at the start).
//!  - **When** (`COME_UNDER`, `DRIVES_OFF`): a mate sets off only while the hummer moves under a walk, so nobody chases a car at speed
//!    (the ticket's "while it is stopped or crawling"); one on its way gives up once the hummer goes faster than a jog and follows on
//!    foot as before, its route dropped and its follow started again from its hold (`back_to_follow`). Between the two, those on their
//!    way go on and nobody new sets off, so a crawl at the edge doesn't start and stop them by turns. Both **guesses**. While the
//!    hummer is being righted (#635) nobody sets off and nobody gets in: they wait until it is on its wheels.
//!  - **Which door and which seat** (`pick`, `keep`, `seat_on`, `across`): a seat on the door's own side (`seat_side`: the back left
//!    on the driver's, the front passenger's and the back right on the passenger's), so nobody climbs across the bed. Of the two doors
//!    that have a spot and a free seat on their side that nobody else on the way runs for, the nearer across the ground, the driver's
//!    on a tie; the first such seat in #561's order. Only where no door has both, a seat whose own door has no spot to stand at is taken
//!    through the other door, and the mate pops across the bed into it (the lead's ruling, the third round: a hummer with one side
//!    against a wall). A door's spot is the first of the exit's own spots on that side with dry ground that nobody stands on
//!    (`Vehicle::door_spot`: the spots a body getting out is set down on, nearest the door first); the others there are everyone in the
//!    world but the riders and the mate itself (those on their way too, so the spot is measured against the same bodies on the frame a
//!    mate sets off and after), and the driver's parked spot (`vehicle_riders::taken`). The door and the seat are kept on the way; the
//!    spots are measured again each frame where the hummer is now, and `keep` turns the mate to the other door where its own has no
//!    spot or no seat it may take there left.
//!  - **The run** (`walk`, from play_orders.rs `think` in place of the follow): within `ROUND_WITHIN` of the spot, its height near, it
//!    runs round the hull (`round_way`: the shortest way to the spot that keeps `KEEP_OFF` off the hull's box, by points `ROUND_OFF`
//!    beyond its corners, each leg open to a body in the world at its hips and just over what it can step onto, `leg_open`). The
//!    level's world points don't know where the hummer was left: the first build's straight run clipped its front corner and fell back
//!    on a route by a point under it (tester, 2026-12-11). Farther off, or where the world shuts the way round from where it stands, a
//!    route over the world points to the spot (`Dest::Beside`: FUN_00059d40's temporary goal at the spot, linked to a valid point in
//!    sight of it, FUN_0004c2e0, or else the nearest one, FUN_000ab260), with the points under the hummer left out (`plan_route`),
//!    planned again when the spot moves `REPLAN` from where it was planned to; walked with the routes' own step (FUN_00026d80 at 2 m,
//!    `AT_DOOR` at its end) and the AI update's catch-up, detour and stuck handling (play_routes.rs `ai_update`, the points under the
//!    hummer avoided for its searches too: `kept_off_hull`). Without a route (none found, or the test map's floor) straight at the
//!    spot. Run as MOVE_OUT runs its route (`dash_to`: the dash, slowed near the end by FUN_0004d840, but not while the hummer moves,
//!    `MOVING`, or it never closes on a crawl; the avoidance's steering; firing at what the attack check lets it, as on a Move To).
//!  - **Getting in** (`frame`): within `AT_DOOR` of its spot, by #561's tests (`vehicle_riders::out_of_reach`: the door's height, a
//!    clear line from the door's point) and `free`, into its seat, at once, as #561's boarding puts a mate in (`vehicle_riders::get_in`:
//!    placed in the seat, drawn there sitting from its next step, #668). No walk through the door and no fade, as #561's.
//!  - **Giving up**: the ride ends (the player out, a hand-over to someone on foot, the hummer wrecked or gone), the hummer lies on its
//!    side or roof (#668's `overturned`), it drives off (`DRIVES_OFF`), the mate's order changes (Stand Ground, Move To), it dies, a
//!    script or a hook takes it, the player takes it over, no seat is left or neither door has a spot, or it runs `STALL_TIME` s
//!    without coming `STALL_PROGRESS` m nearer by the way it goes (`progress`). The last two wait `RETRY_AFTER` s before it may set off
//!    again. One in a follow mode goes back to its follow.
//!
//! **Where it runs.** No system of its own (a new system can reorder the schedule's others: docs/testtools/captures.md): `frame` from
//! play_vehicle_riders.rs `seat` (the ride's schedule `VehicleUpdate`, after the drive, so one who gets in is kept in its seat in the
//! same frame), `walk` from play_orders.rs `think` (play.rs `update_player`, `Update`), and `kept_off_hull` round the routes' AI update
//! in play.rs `update_player`. Who is on the way where, and the hummer as `walk` needs it, is a static (`STATE`), as
//! play_vehicle_riders.rs keeps `RIDERS`.
//!
//! **Hooks.** None of its own: BF_TEST_WARP puts a mate far off, BF_TEST_ORDER sets its mode (`guard` keeps it), BF_TEST_VEHICLE_ENTER
//! starts the ride, BF_TEST_DRIVE drives off, BF_TEST_VEHICLE_ROLL and BF_TEST_VEHICLE_RIGHT stage a righting. BF_VEHICLE_LOG logs who
//! sets off for which door and seat and how far, its way round the hull and its route, who turns to the other door, who gets in where,
//! who gives up, why and what it does then, and why each mate that doesn't come doesn't (once each, as it changes); BF_ROUTE_LOG the
//! route's walk; BF_FOLLOW_LOG the follow let go. docs/play/vehicles.md, "The mates out of reach come to the hummer (#678)", has the
//! recipes.

use std::sync::Mutex;

use super::vehicle_ai::seat_points;
use super::vehicle_riders::{add_rider, free, free_seats, get_in, mate, out_of_reach, rides, taken, takes_up, Seat};
use super::vehicles::{Ground, Side, Vehicle};
use super::weapon_pickups::HEIGHT;
use super::*;
use bf_viewer::bf::nav::{self, Dest, Graph};
use brain::Mode;

/// The hummer's speed (m/s, all of its velocity: play_driving.rs `Driving::speed_of`) under which a mate sets off for a door.
/// **A guess**: the squad's walk, about 1.8 m/s (play_vehicle_impacts.rs `NUDGE_SPEED`'s note): the ticket's "while it is stopped
/// or crawling", so a mate doesn't run after a hummer it couldn't catch on foot.
const COME_UNDER: f32 = 1.8;
/// The hummer's speed (m/s) over which a mate on its way gives up and follows on foot. **A guess**: a brisk jog, play_vehicle_impacts.rs
/// `HURT_SPEED`, the speed it pulls away at in its first second and from which it hurts what it runs into and a friend dives out of its
/// way (play_vehicle_ai.rs `DIVE_SPEED`): over it, the player has driven off. Over `COME_UNDER`, so a crawl between the two neither
/// sends a mate off nor calls one back.
const DRIVES_OFF: f32 = super::vehicle_impacts::HURT_SPEED;
/// The hummer's speed (m/s) over which its door's spot is taken to move, so a mate runs at it at its dash to the end (`walk`): the end's
/// slow-down (FUN_0004d840, play_routes.rs `pace_near`) brings the squad to about 1.8 m/s within 2.7 m of it (the review of #678), so
/// behind a hummer crawling between that and `DRIVES_OFF` it would never close. **The demo's own**: play_vehicle_impacts.rs
/// `NUDGE_SPEED`, the speed under which the hull is taken to stand (it pushes nobody).
const MOVING: f32 = super::vehicle_impacts::NUDGE_SPEED;
/// How near its door's spot a mate gets in (m, across the ground from its hips to the spot): **the demo's own**, about the room the
/// spot leaves between the body and the hull (play_vehicles.rs `OUT`, 0.7 m from the hull's side) and the stride of a run's last step;
/// the route's last entry is reached within it too (`walk`). A mate getting in stands at most 1.7 m off the hull, inside the player's own
/// reach for the use prompt (2.5 m, play_vehicles.rs `REACH`).
const AT_DOOR: f32 = 1.0;
/// How far the door's spot may move from where the route was planned to before the route is planned again (m): **the demo's own**,
/// `AT_DOOR`, so the route's end is never further from the spot than a mate gets in at. A hummer crawling at `COME_UNDER` moves it that
/// far about twice a second; one stopped never.
const REPLAN: f32 = AT_DOOR;
/// How close to its spot (m, across) a mate with nothing left to go round stands rather than running on (`walk`): **the demo's own**,
/// inside `AT_DOOR`, so it gets in before it would stop.
const STAND_AT: f32 = 0.3;
/// How near its door's spot (m, across) a mate leaves its route and runs round the hull itself (`round_way`): **the demo's own**,
/// #561's boarding reach (play_vehicle_riders.rs `BOARD_RANGE`). The route can't end well at a door: the level's world points don't know
/// where the hummer was left, so on sdm_e10 the search linked the spot to a point 9 m behind the hull and led the first build's Flint past
/// the tail by a point under the hummer, (20.4, -24.0), and back up the far side (16 s from the garage, 27 m off, and not in yet).
const ROUND_WITHIN: f32 = super::vehicle_riders::BOARD_RANGE;
/// How far off the hummer's box (m, across the ground) the way round it keeps (`round_way`), and the box round it a world point is
/// under the hummer within (`under`): **the demo's own**, a body's radius (`BODY_RADIUS`, 0.4) and 0.2 to spare, inside the 0.7 m its
/// door's spots stand off its side (play_vehicles.rs `OUT`), so a spot lies outside what the way keeps off. The first build ran straight
/// at the spot down a 0.4 m corridor that the hull's front corner clipped from the front (the tester's run from (32, -2) on sdm_e10).
const KEEP_OFF: f32 = BODY_RADIUS + 0.2;
/// How far beyond the hummer's box (m, across and along it) the points off its four corners are that the way round it heads for
/// (`round_way`): **the demo's own**, the routes' corridor (`nav::CORRIDOR`, 0.8 m, FUN_000410a0's half-width), beyond `KEEP_OFF`, so
/// the legs between them along a side or an end keep off the box.
const ROUND_OFF: f32 = nav::CORRIDOR;
/// The hummer's four corners as `round_way` numbers them (its points 2 to 5), each as which way across (+1 the driver's side, its left)
/// and along (+1 its front) it lies from the middle, in `Ground::local`'s measure, and its name for the log.
const CORNERS: [(f32, f32, &str); 4] = [(1.0, 1.0, "front left"), (1.0, -1.0, "back left"), (-1.0, 1.0, "front right"), (-1.0, -1.0, "back right")];
/// How much nearer its spot (m, by the way it goes) a mate must come in `STALL_TIME` s of its run for its run to go on: **the demo's
/// own**, as play_orders.rs's Move To straight walk is given up when it stalls (its `STALL_PROGRESS`).
const STALL_PROGRESS: f32 = 0.25;
/// How long a mate may run without coming `STALL_PROGRESS` nearer its spot before it gives up (s, of its run's frames): **the demo's
/// own**, past the routes' own stuck handling (play_routes.rs `STUCK_AFTER`, 2 s, and its detour's and re-route's holds of 1 to 1.5 s)
/// and a door step's wait (0.5 s), so it gives up only where the routes found no way round.
const STALL_TIME: f32 = 5.0;
/// How long a mate that gave up its way, or found no door to run to, waits before it may set off for the hummer again (s, sim time):
/// **the demo's own**, so one that can't get there doesn't turn back at once to try the same way.
const RETRY_AFTER: f32 = 10.0;

/// How a mate on its way runs this frame (`walk`), and so what its progress is measured by (`progress`; each way keeps its own nearest).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// round the hummer's hull (`round_way`): by that way's length
    Round,
    /// on a route over the level's world points (play_routes.rs): by the route left (`Walker::remaining`)
    Route,
    /// straight at the spot (no route found, or no points: the test map's floor): by the distance across
    Straight,
}

impl Way {
    /// Its name for the log.
    fn name(self) -> &'static str {
        match self {
            Way::Round => "round the hull",
            Way::Route => "on a route",
            Way::Straight => "straight at it",
        }
    }
}

/// A mate on its way to a door of the player's hummer (`STATE`): who, which door and which seat (`pick`, `keep`: one on the door's side,
/// or one across the bed whose own door has no spot), that door's spot (its feet, where the hummer is now: `frame` measures it again each
/// frame), when it set off and how far it was from the spot then (across), how far it has run since (across, from where it was at its
/// last `walk`), the nearest it has come by each way it went
/// (`Way`, by its index) and how long its run has gone without coming nearer (`STALL_TIME`), the way it went last frame, where its route
/// was planned to (the hips over the spot, None before its first route and while it goes round the hull) and whether one was found,
/// the corners its way round the hull went by at its last log, and whether its follow has been let go (`walk`'s first frame).
#[derive(Clone, Copy, Debug)]
struct Coming {
    who: Who,
    side: Side,
    seat: Seat,
    spot: Vec3,
    since: f32,
    from: f32,
    ran: f32,
    last: Option<Vec3>,
    best: [f32; 3],
    stalled: f32,
    way: Option<Way>,
    planned: Option<Vec3>,
    routed: bool,
    corners: Option<[Option<usize>; 2]>,
    started: bool,
}

/// The player's hummer as `walk` needs it (`frame` keeps it each frame of a ride): its placement's name (for the log), its footprint
/// across the ground (`Vehicle::ground_box`), its placed object (whose own collision the way round it passes: `clear_past`) and its
/// speed (m/s).
#[derive(Clone, Copy, Debug)]
struct Hummer {
    name: u32,
    ground: Ground,
    object: u32,
    speed: f32,
}

/// Who is on the way to the hummer (`Coming`, in the order they set off), who waits to try again and until when (`RETRY_AFTER`), the
/// last reason the log gave each mate that doesn't come (a tag: a reason is logged again only when it changes, not each frame), and the
/// hummer of the ride (None while none runs).
#[derive(Default)]
struct State {
    coming: Vec<Coming>,
    banned: Vec<(Who, f32)>,
    said: Vec<(Who, &'static str)>,
    hummer: Option<Hummer>,
}

/// The mates on their way (`State`): set and kept by `frame` (after the drive), walked by `walk` (the squad's AI), cleared by `forget`
/// at the map's end. A static, as play_vehicle_riders.rs keeps `RIDERS`, so the `Update` chain reads it without a resource.
static STATE: Mutex<State> = Mutex::new(State { coming: Vec::new(), banned: Vec::new(), said: Vec::new(), hummer: None });

/// Whether there is anything to keep or end without a ride (play_vehicle_riders.rs `seat` calls `frame` only while a ride runs or this
/// holds): a mate on its way, one waiting to try again, or a reason the log gave.
pub(super) fn any() -> bool {
    STATE.lock().is_ok_and(|s| !s.coming.is_empty() || !s.banned.is_empty() || !s.said.is_empty())
}

/// Leaving the map (play_vehicle_riders.rs `forget`): nobody is on the way to a hummer of the next one.
pub(super) fn forget() {
    if let Ok(mut s) = STATE.lock() {
        *s = State::default();
    }
}

/// Whether a mate may set off at the hummer's speed `speed` (m/s): `COME_UNDER` at most.
fn sets_off(speed: f32) -> bool {
    speed <= COME_UNDER
}

/// Whether the hummer at `speed` (m/s) has driven off from those on their way: over `DRIVES_OFF`.
fn drives_off(speed: f32) -> bool {
    speed > DRIVES_OFF
}

/// The other side of the hummer.
fn other(side: Side) -> Side {
    if side == Side::Driver { Side::Passenger } else { Side::Driver }
}

/// The side its door is on, in the words the log uses beside the play_vehicles.rs name ("driver's"): the driver's is the hummer's left
/// (play_vehicles.rs `Side`: a guess, left-hand drive).
fn hand(side: Side) -> &'static str {
    if side == Side::Driver { "its left" } else { "its right" }
}

/// The side a passenger's seat is on, the door a mate getting into it comes in by (play_vehicle_ai.rs `seat_local`): the driver's and
/// the back left on the hull's -x, the driver's side; the front passenger's and the back right on its +x, the passenger's. (No mate comes to
/// a chopper: its pilot's is by its one door, on its left, #985.)
fn seat_side(seat: Seat) -> Side {
    match seat {
        Seat::Driver | Seat::BackLeft | Seat::Pilot => Side::Driver,
        Seat::Front | Seat::BackRight => Side::Passenger,
        // (a transport's cabin chairs: no mate comes to a hummer's door for one, but by the side of the cabin it is on; the passenger's side
        // for an index past the design's chairs)
        Seat::Chair(i) => if super::chopper_board::CHAIRS.get(i).is_some_and(|c| c.0 < 0.0) { Side::Driver } else { Side::Passenger },
        // (nobody comes to a ship's seat by a door)
        Seat::Ship(..) => Side::Driver,
    }
}

/// The seat a mate at `side`'s door takes of `open` (the free seats nobody else on the way runs for): `want` while it is among them and
/// on that side, else the first of them on that side in #561's order (`Seat::PASSENGERS`); None where that side has none.
fn seat_on(side: Side, want: Option<Seat>, open: &[Seat]) -> Option<Seat> {
    want.filter(|s| open.contains(s) && seat_side(*s) == side).or_else(|| open.iter().copied().find(|&s| seat_side(s) == side))
}

/// `side`'s door's spot of `spots` (the driver's, then the passenger's; None for a door with none).
fn spot_of(spots: [Option<Vec3>; 2], side: Side) -> Option<Vec3> {
    spots[if side == Side::Driver { 0 } else { 1 }]
}

/// The seat across the bed a mate at `side`'s door may take of `open`, the doors' spots `spots` as they are: one on the other side
/// whose own door has no spot to stand at (`seat_on` there: `want` first), so it is taken through this door and popped across the bed.
/// None while the other door has a spot: a seat is taken by its own door wherever it can be. **The lead's ruling** (#678's third round,
/// 2026-12-11): with the hummer's right side against a wall, a mate whose only free seat was on that side gave up every 10 s and never
/// got in; the seat's side is kept wherever its door has a spot, and the pop across the bed is accepted in this case alone.
fn across(side: Side, want: Option<Seat>, open: &[Seat], spots: [Option<Vec3>; 2]) -> Option<Seat> {
    let far = other(side);
    if spot_of(spots, far).is_some() { None } else { seat_on(far, want, open) }
}

/// Whether a mate at `side`'s door takes `seat` across the bed (`across`): the seat on the other side.
fn crosses_bed(side: Side, seat: Seat) -> bool {
    seat_side(seat) != side
}

/// The nearer door to `from` (hips) of the doors' spots `spots` (the driver's, the passenger's: their feet, None for a door with none),
/// across the ground; the driver's on a tie. None where neither has one.
fn nearer(from: Vec3, spots: [Option<Vec3>; 2]) -> Option<(Side, Vec3)> {
    let across = |s: Option<Vec3>| s.map(|s| (s, from.xz().distance(s.xz())));
    match (across(spots[0]), across(spots[1])) {
        (Some((d, a)), Some((p, b))) => Some(if b < a { (Side::Passenger, p) } else { (Side::Driver, d) }),
        (Some((d, _)), None) => Some((Side::Driver, d)),
        (None, Some((p, _))) => Some((Side::Passenger, p)),
        (None, None) => None,
    }
}

/// The door a mate whose hips are at `from` sets off for, its spot and the seat it takes there: of the doors with a spot (`spots`, the
/// driver's then the passenger's, None for one with none) and a seat of `open` on their side, the nearer (`nearer`: across the ground,
/// the driver's on a tie), and its side's seat (`seat_on`); where no door has both, the door with a spot and a seat across the bed whose
/// own door has none (`across`). None where no seat is open or neither door has a spot.
fn pick(from: Vec3, spots: [Option<Vec3>; 2], open: &[Seat]) -> Option<(Side, Vec3, Seat)> {
    let by = |seat: &dyn Fn(Side) -> Option<Seat>| {
        let (side, spot) = nearer(from, [Side::Driver, Side::Passenger].map(|d| spot_of(spots, d).filter(|_| seat(d).is_some())))?;
        Some((side, spot, seat(side)?))
    };
    by(&|d| seat_on(d, None, open)).or_else(|| by(&|d| across(d, None, open, spots)))
}

/// The door and seat a mate on its way keeps or turns to, the doors' spots `spots` and the free seats `open` as they are now (`side`
/// and `seat` its door and seat so far): its door with a seat on that side, its own first; else the other door with one on its side
/// (its own first there too); else a seat across the bed whose own door has no spot (`across`), by its door first, its own seat first.
/// So a mate that took a seat across the bed takes one on its door's side once one is free, and turns to its seat's own door once that
/// has a spot again. None where no seat is open or neither door has a spot.
fn keep(side: Side, seat: Seat, spots: [Option<Vec3>; 2], open: &[Seat]) -> Option<(Side, Vec3, Seat)> {
    let doors = [side, other(side)];
    doors.into_iter().find_map(|d| Some((d, spot_of(spots, d)?, seat_on(d, Some(seat), open)?)))
        .or_else(|| doors.into_iter().find_map(|d| Some((d, spot_of(spots, d)?, across(d, Some(seat), open, spots)?))))
}

/// Whether a mate whose hips are at `at` is at the door whose spot (its feet) is `spot`: within `AT_DOOR` across the ground.
fn at_door(at: Vec3, spot: Vec3) -> bool {
    at.xz().distance(spot.xz()) <= AT_DOOR
}

/// A run's progress toward its spot this frame: `left` the way left now (by the way it goes: `Way`), `best` what was left by that way
/// when it last came `STALL_PROGRESS` nearer (f32::MAX before its first measure), `stalled` how long it has gone since, `dt` the frame's
/// time. The new mark and time without, and whether it has stalled (`STALL_TIME`).
fn progress(left: f32, best: f32, stalled: f32, dt: f32) -> (f32, f32, bool) {
    if left < best - STALL_PROGRESS {
        (left, 0.0, false)
    } else {
        let stalled = stalled + dt;
        (best, stalled, stalled > STALL_TIME)
    }
}

/// Logs `text` for `who` when `tag` isn't the last reason given it (`State::said`), and keeps it.
fn say(st: &mut State, who: Who, tag: &'static str, text: impl FnOnce() -> String) {
    match st.said.iter_mut().find(|(w, _)| *w == who) {
        Some((_, t)) if *t == tag => return,
        Some((_, t)) => *t = tag,
        None => st.said.push((who, tag)),
    }
    println!("{}", text());
}

/// Why a mate on its way stops coming, whatever the hummer does: dead, out of the world, held or walked by a script, held by a test
/// hook, frozen, thrown out of a hummer, or ordered out of the follow (Stand Ground, Move To). None while it may go on.
fn stops(m: &Player) -> Option<String> {
    if m.dead {
        Some("dead".into())
    } else if m.absent {
        Some("taken out of the world".into())
    } else if m.held || !m.script_walk.is_empty() {
        Some("a script takes hold of it".into())
    } else if m.test_hold || m.stand_in {
        Some("held by a test hook".into())
    } else if m.enemy.frozen {
        Some("frozen".into())
    } else if m.thrown_out.is_some() {
        Some("thrown out of a hummer".into())
    } else if !matches!(m.command.mode, Mode::Follow | Mode::Wingman) {
        Some(format!("ordered to {} (only FOLLOW and WINGMAN come)", m.command.mode.name()))
    } else {
        None
    }
}

/// What a mate that stops coming does next, for the log (`controlled`: the player has taken it over): nothing to say for a dead one or
/// one out of the world; in the player's, a script's or a hook's hands; else what its mode has it do (its Stand Ground, its Move To, or
/// back to its follow in FOLLOW and WINGMAN, a frozen one or one thrown out once it can).
fn then(m: &Player, controlled: bool) -> &'static str {
    if m.dead || m.absent {
        ""
    } else if controlled {
        "; the player has it now"
    } else if m.held || !m.script_walk.is_empty() {
        "; the script has it now"
    } else if m.test_hold || m.stand_in {
        "; the hook holds it"
    } else {
        match m.command.mode {
            Mode::Guard => "; it stands its ground",
            Mode::MoveOut => "; on to its Move To point",
            _ => "; back to its follow",
        }
    }
}

/// A mate that stops coming goes back to what it did (`then`). In FOLLOW or WINGMAN, and walked by no script, its route to the door is
/// dropped at its next AI update (`Router::stale`, before its goal: play_routes.rs `ai_update`), as a mode change drops it (play_orders.rs
/// `set`, which has dropped it already where the mode changed). Not under a script's walk: a 105's walk that began this frame
/// (play_script_walk.rs `begin`, in `Update`, before this) has its route in the router, and the reset would end it at its next step (the
/// review of #678). Its follow is started again from its hold in every case, for when the follow has it again.
fn back_to_follow(m: &mut Player) {
    if m.script_walk.is_empty() && matches!(m.command.mode, Mode::Follow | Mode::Wingman) {
        m.router.stale = true;
    }
    m.follow.restart();
}

/// The frame's arrivals and departures, after the drive (play_vehicle_riders.rs `seat`; see the module notes): `v` the hummer the player
/// rides in (None once no ride runs), `speed` how fast it goes (m/s), `righting` whether it is being righted (#635), `parked` the
/// driver's parked spot (its feet). Those on their way give up where the ride or the hummer no longer lets them come, or they no longer
/// may; the rest have their door's spot and their seat measured where the hummer is now, and get in at it (`get_in`); then, the hummer
/// stopped or crawling, the mates that may set off do, nearest first, one for each free seat. A frame with nobody on the way and nobody
/// who may set off measures no spot. Nothing while the game's clock is stopped (the map editor's freeze).
#[allow(clippy::too_many_arguments)]
pub(super) fn frame(v: Option<&Vehicle>, speed: f32, righting: bool, parked: Option<Vec3>, player: &mut Player, squad: &mut Squad,
                    bodies: &mut Query<&mut Visibility>, log: bool) {
    if paused() {
        return;
    }
    let now = player.sim_time;
    let Ok(mut st) = STATE.lock() else { return };
    st.banned.retain(|&(_, until)| until > now);
    // (the hummer's name for the log: once the ride is over, the one it was, kept from the frame before)
    let last = st.hummer.map(|h| h.name);
    st.hummer = v.map(|v| Hummer { name: v.name, ground: v.ground_box(v.place()), object: v.object as u32, speed });
    let name = || v.map(|v| v.name).or(last).map_or("the hummer".to_string(), super::vehicles::name_of);
    // (the ride: none, or one nobody gets into now; driven off, the rest are told why they don't come, below)
    let off = match v {
        None => Some(("the ride is over".to_string(), true)),
        Some(v) if !v.usable() => Some(("the hummer can no longer be driven".to_string(), true)),
        Some(v) if super::vehicle_seated::overturned(v.place()) => Some(("the hummer lies on its side or its roof (#668)".to_string(), true)),
        Some(_) if drives_off(speed) => Some((format!("the hummer drives off at {speed:.2} m/s (they give up over {DRIVES_OFF} m/s)"), false)),
        Some(_) => None,
    };
    if let Some((why, ends)) = off {
        for c in std::mem::take(&mut st.coming) {
            let Some((m, controlled)) = unit_mut(player, squad, c.who) else { continue };
            back_to_follow(m);
            if log {
                println!("t {now:.2}: {} stops coming to {}: {why}{}, {:.1} m from the {} door's spot (#678)", unit_name(m), name(), then(m, controlled),
                         m.position.xz().distance(c.spot.xz()), c.side.name());
            }
        }
        if v.is_none() {
            *st = State::default();
        }
        if ends {
            return;
        }
    }
    let Some(v) = v else { return };
    let place = v.place();
    // (who may set off: the tests that measure nothing, first; the free seats nobody on the way runs for)
    let seats = free_seats();
    let open = seats.iter().filter(|s| !st.coming.iter().any(|c| c.seat == **s)).count();
    let on_way: Vec<Who> = st.coming.iter().map(|c| c.who).collect();
    let slot = |m: &Player| squad_menu::SLOT_ORDER.iter().position(|&c| c == m.character).unwrap_or(SQUAD);
    let mut ready: Vec<(f32, usize, usize)> = vec![];
    for (i, m) in squad.0.iter().enumerate() {
        if !mate(m) || m.who() == player.who() || on_way.contains(&m.who()) || super::vehicle_riders::aboard(m) {
            continue;
        }
        let who = m.who();
        let banned = st.banned.iter().find(|(w, _)| *w == who).map(|&(_, until)| until);
        let (tag, why): (&'static str, Option<String>) = if m.dead {
            ("dead", Some("dead".into()))
        } else if m.absent {
            ("absent", Some("not in the world".into()))
        } else if !matches!(m.command.mode, Mode::Follow | Mode::Wingman) {
            ("mode", Some(format!("in {} (only FOLLOW and WINGMAN come)", m.command.mode.name())))
        } else if !free(m) {
            ("held", Some("held, frozen, in the air, using something or thrown out of a hummer".into()))
        } else if let Some(until) = banned {
            ("banned", Some(format!("it waits before it tries again (it may set off at {until:.1} s)")))
        } else if seats.is_empty() {
            ("full", Some("no seat left".into()))
        } else if open == 0 {
            ("taken", Some("the free seats are taken by those on their way".into()))
        } else if righting {
            ("righting", Some("the hummer is being righted (#635): it waits until the hummer is on its wheels".into()))
        } else if !sets_off(speed) {
            ("speed", Some(format!("the hummer moves at {speed:.2} m/s (they set off under {COME_UNDER} m/s)")))
        } else {
            ("", None)
        };
        match why {
            Some(why) => {
                if log {
                    let text = || format!("t {now:.2}: {} doesn't come to {}: {why} (#678)", unit_name(m), name());
                    say(&mut st, who, tag, text);
                }
            }
            None => ready.push((v.approach(place, m.position).1, slot(m), i)),
        }
    }
    if st.coming.is_empty() && ready.is_empty() {
        return;
    }
    // (what takes up the ground at the doors: everyone in the world but the riders, and the driver's parked spot; a mate's own body
    // isn't in the way of its own spot: `others`. Those on their way count too, so a mate's spot is measured against the same bodies on
    // the frame it sets off and after. With them left out, Brutus in the righting's recipe (docs/play/vehicles.md), sent off for the
    // spot 0.4 m from him because Hawk stood on the one before it, was sent the next frame, Hawk now on his way, to Hawk's, 2.8 m off
    // beyond the driver's parked spot, and took 1.5 s to get in)
    let crowd: Vec<(Option<Who>, Vec3)> = std::iter::once(&*player).chain(squad.0.iter()).filter(|m| !rides(m))
        .flat_map(|m| takes_up(m).into_iter().map(move |p| (Some(m.who()), p))).chain(parked.map(|p| (None, taken(p)))).collect();
    let others = |but: Who| -> Vec<Vec3> { crowd.iter().filter(|(w, _)| *w != Some(but)).map(|&(_, p)| p).collect() };
    let comers = std::mem::take(&mut st.coming);
    let mut kept: Vec<Coming> = vec![];
    for (k, mut c) in comers.iter().copied().enumerate() {
        let Some((m, controlled)) = unit_mut(player, squad, c.who) else { continue };
        let why = if controlled { Some("the player takes it over".to_string()) } else { stops(m) };
        if let Some(why) = why {
            back_to_follow(m);
            if log {
                println!("t {now:.2}: {} stops coming to {}: {why}{} (#678)", unit_name(m), name(), then(m, controlled));
            }
            continue;
        }
        // (its door and seat as `keep` has them, the doors' spots measured where the hummer is now. The seats the others on their way
        // run for, kept so far or still to come, aren't free to it)
        let held: Vec<Seat> = kept.iter().chain(&comers[k + 1..]).map(|o| o.seat).collect();
        let open: Vec<Seat> = free_seats().into_iter().filter(|s| !held.contains(s)).collect();
        let near = others(c.who);
        let spots = [Side::Driver, Side::Passenger].map(|s| v.door_spot(s, &near));
        let Some((side, spot, seat)) = keep(c.side, c.seat, spots, &open) else {
            back_to_follow(m);
            st.banned.push((c.who, now + RETRY_AFTER));
            if log {
                let why = if open.is_empty() { "no seat left" } else { "neither door has a spot to stand at" };
                println!("t {now:.2}: {} stops coming to {}: {why}{}; it may set off again in {RETRY_AFTER} s (#678)", unit_name(m), name(), then(m, false));
            }
            continue;
        };
        if side != c.side {
            if log {
                let why = if spot_of(spots, c.side).is_none() {
                    format!("the {} door has no spot left to stand at", c.side.name())
                } else if seat == c.seat {
                    format!("the {} seat's own door has a spot to stand at again", seat.name())
                } else {
                    format!("the {} door has no free seat left on its side", c.side.name())
                };
                println!("t {now:.2}: {} turns to {}'s {} door ({}) for the {} seat{}: {why} (#678)", unit_name(m), name(), side.name(), hand(side), seat.name(),
                         if crosses_bed(side, seat) { ", across the bed" } else { "" });
            }
            // (a new door: its progress measured afresh)
            (c.best, c.stalled, c.planned) = ([f32::MAX; 3], 0.0, None);
        }
        (c.side, c.spot, c.seat) = (side, spot, seat);
        if righting || !(at_door(m.position, spot) && free(m) && out_of_reach(v, place, m).is_none()) {
            kept.push(c);
            continue;
        }
        // (at the door: in, into its seat)
        if log {
            let points = seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z);
            let ran = c.ran + c.last.map_or(0.0, |l| m.position.xz().distance(l.xz()));
            println!("t {now:.2}: {} (a mate) boards {} at its {} door into the {} seat{}, {:.2} m from the door's spot, after running {ran:.1} m in {:.1} s \
                      (it set off {:.1} m from the spot): at {:.2}, {}; health {:.1} of {:.1}, mode {} (#678)", unit_name(m), name(), side.name(), seat.name(),
                     if crosses_bed(side, seat) { " across the bed" } else { "" }, m.position.xz().distance(spot.xz()), now - c.since, c.from,
                     points.hips + Vec3::Y * GROUND, super::vehicle_seated::drawn_as(m, seat), m.health, m.max_health, m.command.mode.name());
        }
        get_in(m, v, place, seat, bodies);
        add_rider(m.who(), seat);
    }
    st.coming = kept;
    // (who sets off: the hummer stopped or crawling, a door with a spot and a free seat for each: `pick`)
    ready.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (hull, _, i) in ready {
        let m = &squad.0[i];
        let who = m.who();
        let open: Vec<Seat> = free_seats().into_iter().filter(|s| !st.coming.iter().any(|c| c.seat == *s)).collect();
        if open.is_empty() {
            if log {
                let text = || format!("t {now:.2}: {} doesn't come to {}: the free seats are taken by those on their way (#678)", unit_name(m), name());
                say(&mut st, who, "taken", text);
            }
            continue;
        }
        let near = others(who);
        let Some((side, spot, seat)) = pick(m.position, [Side::Driver, Side::Passenger].map(|s| v.door_spot(s, &near)), &open) else {
            st.banned.push((who, now + RETRY_AFTER));
            if log {
                let text = || format!("t {now:.2}: {} doesn't come to {}: neither door has a spot to stand at; it may try again in {RETRY_AFTER} s (#678)",
                                      unit_name(m), name());
                say(&mut st, who, "door", text);
            }
            continue;
        };
        let off = m.position.xz().distance(spot.xz());
        if log {
            let bed = if crosses_bed(side, seat) { format!(", across the bed (the {} door has no spot to stand at)", other(side).name()) } else { String::new() };
            println!("t {now:.2}: {} runs to {}'s {} door ({}) for the {} seat{bed}, {off:.1} m off ({hull:.1} m from the hull), the hummer at {speed:.2} m/s; \
                      {} seat{} free, mode {} (#678)", unit_name(m), name(), side.name(), hand(side), seat.name(), open.len(), if open.len() == 1 { "" } else { "s" },
                     m.command.mode.name());
        }
        st.said.retain(|(w, _)| *w != who);
        st.coming.push(Coming { who, side, seat, spot, since: now, from: off, ran: 0.0, last: None, best: [f32::MAX; 3], stalled: 0.0, way: None,
                                planned: None, routed: false, corners: None, started: false });
    }
}

/// One frame of `m`'s run to the hummer's door, if it is on its way (`STATE`; from play_orders.rs `think` in FOLLOW and WINGMAN, in place
/// of the follow): false for one that isn't, or that gives up now (its follow then runs this frame). Its first frame lets its follow go
/// (`follow::let_go`: its route dropped, its cover point given up). Within `ROUND_WITHIN` of its door's spot and `HEIGHT` of its height,
/// round the hull (`round_way`), its route dropped; else, with the level's world points `graph`, a route to the spot (`plan_route`),
/// planned again when the spot has moved `REPLAN` from where it was planned to, walked by the routes' step (FUN_00026d80 at
/// `nav::ARRIVE`, the last entry at `AT_DOOR`); past its end, or with no route, straight at the spot to within `STAND_AT`. Run as
/// MOVE_OUT runs (play_orders.rs `dash_to`), firing at `target` and turning to `toward` as the attack check left them; its pace near the
/// end FUN_0004d840's by the way left (`routes::pace_near` on the route, `routes::pace_left` round the hull, `routes::pace_to` straight),
/// none while the hummer moves (`MOVING`). A run `STALL_TIME` s without coming nearer by its way is given up (`RETRY_AFTER`).
/// BF_VEHICLE_LOG logs its way round the hull, its route and a run given up.
pub(super) fn walk(m: &mut Player, dt: f32, target: Option<Vec3>, toward: Option<Vec3>, graph: Option<&mut Graph>) -> bool {
    let who = m.who();
    let Some((mut c, hummer)) = STATE.lock().ok().and_then(|s| s.coming.iter().find(|c| c.who == who).map(|c| (*c, s.hummer))) else { return false };
    let mut graph = graph;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let now = m.sim_time;
    if !c.started {
        follow::let_go(m, graph.as_deref_mut());
        c.started = true;
    }
    // (how far it has run, for the boarding's log)
    if let Some(last) = c.last {
        c.ran += m.position.xz().distance(last.xz());
    }
    c.last = Some(m.position);
    // (where it runs to: its hips over the spot; round the hull near it, else on its route, else straight)
    let at = c.spot - Vec3::Y * GROUND;
    let across = m.position.xz().distance(at.xz());
    let round = hummer.filter(|_| across <= ROUND_WITHIN && (at.y - m.position.y).abs() <= HEIGHT).and_then(|h| {
        let past = move |a: Vec3, b: Vec3, max: f32| clear_past(a, b, max, h.object);
        round_way(m.position, at, &h.ground, &past)
    });
    let (to, way, left) = match (round, graph.as_deref_mut()) {
        (Some(r), g) => {
            if let Some(g) = g {
                routes::stop(m, g);
            }
            c.planned = None;
            let corners = [r.corners.first().copied(), r.corners.get(1).copied()];
            if log && (c.way != Some(Way::Round) || c.corners != Some(corners)) {
                let by = match r.corners.iter().map(|&k| CORNERS[k].2).collect::<Vec<_>>().as_slice() {
                    [] => "straight there".to_string(),
                    [a] => format!("by its {a} corner"),
                    names => format!("by its {} corners", names.join(", then ")),
                };
                println!("t {now:.2}: {} runs round {}'s hull to its {} door's spot ({:.1}, {:.1}), {by}: {:.1} m to run, {across:.1} m across (#678)",
                         unit_name(m), hummer.map_or("the hummer".to_string(), |h| super::vehicles::name_of(h.name)), c.side.name(), at.x, at.z, r.length);
            }
            c.corners = Some(corners);
            let to = if r.corners.is_empty() { straight(m, at) } else { Some(r.next) };
            (to, Way::Round, r.length)
        }
        (None, Some(g)) => {
            if log && c.way == Some(Way::Round) {
                println!("t {now:.2}: {} has no open way round the hull to the hummer's {} door's spot, {across:.1} m off: on a route (#678)", unit_name(m),
                         c.side.name());
            }
            let dropped = c.routed && m.router.walker.is_none() && m.router.dest.is_none();
            if c.planned.is_none_or(|p| p.distance(at) > REPLAN) || dropped {
                c.planned = Some(at);
                c.routed = plan_route(m, g, at, hummer.map(|h| h.ground));
                if !c.routed {
                    routes::stop(m, g);
                }
                if log {
                    let way = match m.router.walker.as_ref().filter(|_| c.routed) {
                        Some(w) => format!("{} entries, {:.1} m to run", w.entries.len(), w.remaining(g, m.position)),
                        None => "none found: it runs straight at it".to_string(),
                    };
                    println!("t {now:.2}: {}'s route to the hummer's {} door's spot ({:.1}, {:.1}): {way} (#678)", unit_name(m), c.side.name(), at.x, at.z);
                }
            }
            let s = if m.router.walking() { Some(routes::step(m, g, nav::ARRIVE, AT_DOOR)) } else { None };
            match (s, m.router.walker.as_ref()) {
                (Some(s), Some(w)) if s.walking => (Some(s.target), Way::Route, w.remaining(g, m.position)),
                _ => (straight(m, at), Way::Straight, across),
            }
        }
        (None, None) => (straight(m, at), Way::Straight, across),
    };
    // (its progress by the way it goes; given up when it stalls)
    let n = way as usize;
    let (best, without, stalled) = progress(left, c.best[n], c.stalled, dt);
    (c.best[n], c.stalled, c.way) = (best, without, Some(way));
    if stalled {
        follow::let_go(m, graph.as_deref_mut());
        if let Ok(mut s) = STATE.lock() {
            s.coming.retain(|e| e.who != who);
            s.banned.push((who, now + RETRY_AFTER));
        }
        if log {
            println!("t {now:.2}: {} gives up its way to the hummer's {} door: {STALL_TIME} s without coming {STALL_PROGRESS} m nearer ({}, {left:.1} m to run), \
                      {across:.1} m off; back to its follow, and it may set off again in {RETRY_AFTER} s (#678)", unit_name(m), c.side.name(), way.name());
        }
        return false;
    }
    if let Ok(mut s) = STATE.lock() {
        if let Some(e) = s.coming.iter_mut().find(|e| e.who == who) {
            (e.ran, e.last, e.best, e.stalled, e.way, e.planned, e.routed, e.corners, e.started) =
                (c.ran, c.last, c.best, c.stalled, c.way, c.planned, c.routed, c.corners, c.started);
        }
    }
    // (its pace near the end, by the way left; none while the hummer moves, so it closes on a crawl)
    let moving = hummer.is_some_and(|h| h.speed > MOVING);
    let g = graph.as_deref();
    super::orders::dash_to(m, to, super::orders::MOVE_OUT_MODE, |m| match (moving, way, g) {
        (true, _, _) => {}
        (_, Way::Route, Some(g)) => routes::pace_near(m, g),
        (_, Way::Round, _) => routes::pace_left(m, left),
        _ => routes::pace_to(m, at),
    }, dt, target, toward);
    true
}

/// Where `m` runs with nothing between it and its spot: straight at `at` (its hips over the door's spot), or None (it stands) within
/// `STAND_AT` of it.
fn straight(m: &Player, at: Vec3) -> Option<Vec3> {
    (m.position.xz().distance(at.xz()) > STAND_AT).then_some(at)
}

/// Plans `m`'s route over the level's world points `g` to `at` (its hips over the door's spot): `Dest::Beside`, the spot linked to the
/// valid point nearest it that it sees (FUN_0004c2e0, `Graph::visible_near_where`, the world's ray `routes::ray`), else the nearest valid
/// one (FUN_000ab260), with the points under the hummer `ground` (`under`) left out: not linked to, and marked `nav::AVOID` for the search
/// (FUN_00059000 never expands an avoided point; the routes' friend in the way, FUN_00041870, marks a blocker's point so for one step
/// too) and the marks taken off again after; the mate's own point is never marked, the search starting from it. The tester's front
/// approach on sdm_e10 went by h_fc8a34a9 (20.4, -24.0), under the hull, and round the tail. Whether a route was found (`routes::plan`,
/// logged under BF_ROUTE_LOG).
fn plan_route(m: &mut Player, g: &mut Graph, at: Vec3, ground: Option<Ground>) -> bool {
    let hidden = |p: Vec3| ground.is_some_and(|h| under(&h, p, at.y));
    let point = g.visible_near_where(at, &routes::ray, |i| !hidden(g.nodes[i as usize].at))
        .or_else(|| g.nearest_valid_where(at, |i| !hidden(g.nodes[i as usize].at)));
    let marked = ground.map(|h| mark_under(g, &h, at.y, m.router.own.point)).unwrap_or_default();
    let found = point.is_some_and(|point| routes::plan(m, g, Dest::Beside { at, point }, "to the hummer's door (#678)").is_ok());
    unmark(g, &marked);
    found
}

/// Marks the world points of `g` under the hummer `h` (`under`, its door's spot's hips at the height `y`) avoided, `nav::AVOID`, for a
/// search: all but `own` (the mate's own point, where the search starts) and those avoided already. The points it marked, for `unmark`.
fn mark_under(g: &mut Graph, h: &Ground, y: f32, own: Option<u32>) -> Vec<u32> {
    let marked: Vec<u32> = g.nodes.iter().enumerate().filter(|(i, n)| Some(*i as u32) != own && n.state & nav::AVOID == 0 && under(h, n.at, y))
        .map(|(i, _)| i as u32).collect();
    for &i in &marked {
        g.nodes[i as usize].state |= nav::AVOID;
    }
    marked
}

/// Takes `mark_under`'s marks off again.
fn unmark(g: &mut Graph, marked: &[u32]) {
    for &i in marked {
        g.nodes[i as usize].state &= !nav::AVOID;
    }
}

/// The routes' AI update `update` for `m` (play.rs `update_player`: play_routes.rs `ai_update`), with the world points under the hummer
/// avoided (`mark_under`, as `plan_route` marks them) while `m` is on its way to a door of it: the stuck handling's detour and re-route
/// (play_routes.rs `detour` and `reroute`, FUN_00042280 and FUN_00042490) plan to the door's spot again, and their searches must not go
/// under the hull either (the review of #678's second round). Anyone else's update runs as it is, nothing marked.
pub(super) fn kept_off_hull(m: &mut Player, g: &mut Graph, update: impl FnOnce(&mut Player, &mut Graph)) {
    let who = m.who();
    let hull = STATE.lock().ok().and_then(|s| {
        let c = s.coming.iter().find(|c| c.who == who)?;
        Some((s.hummer?.ground, (c.spot - Vec3::Y * GROUND).y))
    });
    let marked = hull.map(|(h, y)| mark_under(g, &h, y, m.router.own.point)).unwrap_or_default();
    update(m, g);
    unmark(g, &marked);
}

/// Whether a world point at `p` is under the hummer `h` for a way to its door: inside its box and `KEEP_OFF` round it across the ground,
/// and within `HEIGHT` of `y` (the hips' height at its door: not a point on a bridge over it). A body can't stand there.
fn under(h: &Ground, p: Vec3, y: f32) -> bool {
    out_of(h.local(p.xz()), h.half) < KEEP_OFF && (p.y - y).abs() <= HEIGHT
}

/// How far `p` (in `Ground::local`'s measure) stands out of the box of half-size `half` round the middle, by the farther of its two ways
/// out: negative inside it.
fn out_of(p: Vec2, half: Vec2) -> f32 {
    (p.x.abs() - half.x).max(p.y.abs() - half.y)
}

/// Whether the leg `a`..`b` (in `Ground::local`'s measure) passes inside the box of half-size `half` round the middle: along one of its
/// sides or through a corner doesn't count, nor does a leg that only starts or ends on it. Liang-Barsky's clip of the leg by the box.
fn crosses(a: Vec2, b: Vec2, half: Vec2) -> bool {
    let d = b - a;
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for (p, q) in [(-d.x, a.x + half.x), (d.x, half.x - a.x), (-d.y, a.y + half.y), (d.y, half.y - a.y)] {
        if p.abs() < 1e-9 {
            if q <= 0.0 {
                return false;
            }
        } else if p < 0.0 {
            t0 = t0.max(q / p);
        } else {
            t1 = t1.min(q / p);
        }
    }
    t1 - t0 > 1e-4
}

/// A way round the hummer's hull to its door's spot (`round_way`): where to head now (the first of its points after the mate's, the
/// hips' height of the spot), the corners it goes round in turn (`CORNERS`' indices), and its length (m, across, from the mate).
#[derive(Clone, Debug, PartialEq)]
struct Round {
    next: Vec3,
    corners: Vec<usize>,
    length: f32,
}

/// The shortest way across the ground from `from` to `to` (hips: the mate's and its door's spot's) round the hummer whose footprint is
/// `g`, by the points `ROUND_OFF` beyond the four corners of its box (`CORNERS`): each leg keeps `KEEP_OFF` off the box (`crosses`; a leg
/// from a mate already nearer the box than that keeps off it by how far out it stands, so one leaning on the hull has a way off it), and
/// each is open to a body in the world (`leg_open`, the world's ray `clear`: `walk` passes the hummer's own collision, `clear_past`). A
/// leg between two of the corners and the spot that the world shuts is left out and the way looked for again (a hummer parked with its
/// front to a wall is gone round by its tail); where the first leg, from the mate, is shut there is none (the route goes round what is
/// in the world: `walk`). None too from inside the hull, or where no way keeps off it. A plain shortest path over six points
/// (Dijkstra's): **the demo's own**.
fn round_way(from: Vec3, to: Vec3, g: &Ground, clear: nav::Clear) -> Option<Round> {
    let (s, t) = (g.local(from.xz()), g.local(to.xz()));
    let margin = |p: Vec2| (out_of(p, g.half) - 0.01).min(KEEP_OFF);
    let (ms, mt) = (margin(s), margin(t));
    if ms < 0.0 || mt < 0.0 {
        return None;
    }
    let corner = |k: usize| Vec2::new(CORNERS[k].0 * (g.half.x + ROUND_OFF), CORNERS[k].1 * (g.half.y + ROUND_OFF));
    let pts = [s, t, corner(0), corner(1), corner(2), corner(3)];
    let keep = [ms, mt, KEEP_OFF, KEEP_OFF, KEEP_OFF, KEEP_OFF];
    let world = |i: usize| {
        let p = g.world(pts[i]);
        Vec3::new(p.x, if i == 0 { from.y } else { to.y }, p.y)
    };
    // (what the world says of each leg, asked once: Some(false) shuts it)
    let mut known = [[None::<bool>; 6]; 6];
    for _ in 0..15 {
        let path = shortest(&pts, &keep, g.half, &known)?;
        let mut shut = None;
        for w in path.windows(2) {
            let (i, j) = (w[0].min(w[1]), w[0].max(w[1]));
            if !*known[i][j].get_or_insert_with(|| leg_open(world(w[0]), world(w[1]), clear)) {
                shut = Some(i);
                break;
            }
        }
        match shut {
            // (the first leg shut: the world is between the mate and the hull, which the route goes round)
            Some(0) => return None,
            Some(_) => continue,
            None => {
                let length = path.windows(2).map(|w| pts[w[0]].distance(pts[w[1]])).sum();
                return Some(Round { next: world(path[1]), corners: path[1..path.len() - 1].iter().map(|&i| i - 2).collect(), length });
            }
        }
    }
    None
}

/// Dijkstra's shortest path over `round_way`'s six points `pts` (the mate's, the spot's, the four corners'), from the mate's (0) to the
/// spot's (1): a leg between two is open where it keeps off the box of half-size `half` by the smaller of their margins `keep`
/// (`crosses`) and the world hasn't shut it (`known`, Some(false)). The points in turn, or None where no way is open.
fn shortest(pts: &[Vec2; 6], keep: &[f32; 6], half: Vec2, known: &[[Option<bool>; 6]; 6]) -> Option<Vec<usize>> {
    let mut dist = [f32::MAX; 6];
    let mut prev = [0usize; 6];
    let mut done = [false; 6];
    dist[0] = 0.0;
    while let Some(i) = (0..6).filter(|&i| !done[i] && dist[i] < f32::MAX).min_by(|&a, &b| dist[a].total_cmp(&dist[b])) {
        if i == 1 {
            break;
        }
        done[i] = true;
        for j in 0..6 {
            let (a, b) = (i.min(j), i.max(j));
            if done[j] || known[a][b] == Some(false) || crosses(pts[i], pts[j], half + Vec2::splat(keep[i].min(keep[j]))) {
                continue;
            }
            let d = dist[i] + pts[i].distance(pts[j]);
            if d < dist[j] {
                (dist[j], prev[j]) = (d, i);
            }
        }
    }
    if dist[1] == f32::MAX {
        return None;
    }
    let (mut path, mut k) = (vec![1], 1);
    while k != 0 && path.len() <= 6 {
        k = prev[k];
        path.push(k);
    }
    path.reverse();
    (k == 0).then_some(path)
}

/// How far over the feet (m) the low rays of a leg round the hummer go (`leg_open`): **the demo's own**, the highest ledge a body steps
/// onto (`STEP_UP`, 0.5 m) and 0.05 m over it, so what a body can't step onto stops the leg. The review of #678's second round: at the
/// hips alone (1.05 m up) a crate 0.5 to 0.8 m high passed. The routes' own corridor tests go between the world points, near the ground.
const LEG_LOW: f32 = STEP_UP + 0.05;

/// Whether a body can run the leg `a`..`b` (its hips) of a way round the hummer: the world's ray `clear` clear down the middle and along
/// both sides a body's radius out (`nav::corridor_blocked`, FUN_000410a0, at `BODY_RADIUS` where the routes take 0.8 m: the spots stand
/// only 0.7 m off the hull, and the way keeps the box off itself), at the hips and again `LEG_LOW` over the feet.
fn leg_open(a: Vec3, b: Vec3, clear: nav::Clear) -> bool {
    [0.0, GROUND + LEG_LOW].into_iter().all(|up| {
        let (a, b) = (a + Vec3::Y * up, b + Vec3::Y * up);
        clear(a, b, a.distance(b) + 0.1) && !nav::corridor_blocked(a, b, BODY_RADIUS, clear)
    })
}

/// The world's ray from `a` to `b`, at most `max` m long, with the placed object `object`'s own collision passed (play.rs `ray_hit_past`,
/// as `Vehicle::sees` passes the hummer's): what a way round the hummer is tested against, the way itself keeping off its box. Clear where
/// nothing else is met.
fn clear_past(a: Vec3, b: Vec3, max: f32, object: u32) -> bool {
    let d = b - a;
    let len = d.length();
    len <= max && (len < 1e-4 || ray_hit_past(a, d / len, len, &[object]).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mate sets off only under a walk, and one on its way gives up only over a jog: between the two, neither (the ticket's "stopped
    /// or crawling", with room so a crawl at the edge doesn't start and stop them by turns).
    #[test]
    fn they_come_to_a_crawl_and_give_up_on_a_drive() {
        assert!(sets_off(0.0) && sets_off(COME_UNDER), "stopped or crawling: they set off");
        assert!(!sets_off(COME_UNDER + 0.1));
        assert!(!drives_off(COME_UNDER + 0.1) && !drives_off(DRIVES_OFF), "between the two: those on their way go on");
        assert!(drives_off(DRIVES_OFF + 0.1), "over a jog: driven off");
        assert!(MOVING < COME_UNDER && COME_UNDER < DRIVES_OFF);
    }

    /// The nearer door's spot across the ground (the height doesn't count), the driver's on a tie; the one door that has a spot; none.
    #[test]
    fn a_mate_runs_to_the_nearer_door() {
        let (left, right) = (Vec3::new(-2.4, 16.9, 0.0), Vec3::new(2.4, 16.9, 0.0));
        let from = |x: f32| Vec3::new(x, 30.0, 20.0);
        assert_eq!(nearer(from(-5.0), [Some(left), Some(right)]), Some((Side::Driver, left)));
        assert_eq!(nearer(from(5.0), [Some(left), Some(right)]), Some((Side::Passenger, right)));
        assert_eq!(nearer(from(0.0), [Some(left), Some(right)]), Some((Side::Driver, left)), "a tie: the driver's");
        assert_eq!(nearer(from(-5.0), [None, Some(right)]), Some((Side::Passenger, right)), "the driver's door has no spot");
        assert_eq!(nearer(from(5.0), [Some(left), None]), Some((Side::Driver, left)));
        assert_eq!(nearer(from(0.0), [None, None]), None);
    }

    /// The tester's two mates (2026-12-11): one at the passenger's door was put in the back left seat, across the bed. A seat goes with
    /// its door's side: the back left the driver's, the front passenger's and the back right the passenger's; a mate takes the first free
    /// one on its door's side, keeps its own while it is free, and runs to the door on the side of the seats that are left, the nearer
    /// where both sides have one. Where the seat's own door has no spot it goes in by the other (the next test).
    #[test]
    fn a_mate_takes_a_seat_on_its_doors_side() {
        assert_eq!(Seat::PASSENGERS.map(seat_side), [Side::Passenger, Side::Driver, Side::Passenger]);
        let all = Seat::PASSENGERS;
        assert_eq!(seat_on(Side::Passenger, None, &all), Some(Seat::Front));
        assert_eq!(seat_on(Side::Driver, None, &all), Some(Seat::BackLeft));
        assert_eq!(seat_on(Side::Passenger, Some(Seat::BackRight), &all), Some(Seat::BackRight), "its own, while free");
        assert_eq!(seat_on(Side::Passenger, Some(Seat::BackLeft), &all), Some(Seat::Front), "not one on the other side");
        assert_eq!(seat_on(Side::Driver, None, &[Seat::Front, Seat::BackRight]), None);
        let (left, right) = (Some(Vec3::new(-2.4, 16.9, 0.0)), Some(Vec3::new(2.4, 16.9, 0.0)));
        let near_right = Vec3::new(5.0, 18.0, 0.0);
        assert_eq!(pick(near_right, [left, right], &all), Some((Side::Passenger, right.unwrap(), Seat::Front)));
        assert_eq!(pick(near_right, [left, right], &[Seat::BackLeft]), Some((Side::Driver, left.unwrap(), Seat::BackLeft)),
                   "the seat left is on the far side: its door, the far one");
        assert_eq!(pick(near_right, [left, None], &[Seat::BackRight]), Some((Side::Driver, left.unwrap(), Seat::BackRight)),
                   "the seat's own door has no spot: in by the other, across the bed");
        assert_eq!(pick(near_right, [left, right], &[]), None);
    }

    /// The lead's ruling on the tester's walls (#678's third round): with one side of the hummer against a wall, a seat on that side is
    /// taken through the other door, across the bed, and only then. The hummer's right side walled with the back right the seat left
    /// (Flint from (22, 7)); its left side walled with the back left and the back right free (Brutus and Flint from the front): Brutus
    /// takes the back right on its own side, and Flint the back left through the same door. A seat whose door has a spot is never taken
    /// across; on the way a mate across the bed takes a seat on its door's side once one is free, turns to its seat's own door once that
    /// has a spot again, and one whose door loses its spot turns to the other, keeping its seat across the bed.
    #[test]
    fn a_seat_whose_door_is_walled_is_taken_across_the_bed() {
        let (left, right) = (Vec3::new(-2.4, 16.9, 0.0), Vec3::new(2.4, 16.9, 0.0));
        let from = Vec3::new(5.0, 18.0, 30.0);
        assert_eq!(pick(from, [Some(left), None], &[Seat::BackRight]), Some((Side::Driver, left, Seat::BackRight)), "the right side walled");
        assert_eq!(pick(from, [None, Some(right)], &[Seat::BackLeft, Seat::BackRight]), Some((Side::Passenger, right, Seat::BackRight)),
                   "the left side walled: its own side's seat first");
        assert_eq!(pick(from, [None, Some(right)], &[Seat::BackLeft]), Some((Side::Passenger, right, Seat::BackLeft)), "then the far one");
        assert_eq!(pick(from, [Some(left), Some(right)], &[Seat::BackLeft]), Some((Side::Driver, left, Seat::BackLeft)),
                   "both doors open: the seat's own, though the other is nearer");
        assert_eq!(across(Side::Passenger, None, &[Seat::BackLeft], [Some(left), Some(right)]), None, "its own door has a spot");
        assert_eq!(pick(from, [None, None], &[Seat::BackLeft]), None, "neither door has a spot");
        assert!(crosses_bed(Side::Passenger, Seat::BackLeft) && !crosses_bed(Side::Passenger, Seat::BackRight));
        // (on the way)
        let walled = [None, Some(right)];
        assert_eq!(keep(Side::Passenger, Seat::BackLeft, walled, &[Seat::BackLeft]), Some((Side::Passenger, right, Seat::BackLeft)), "kept");
        assert_eq!(keep(Side::Passenger, Seat::BackLeft, walled, &[Seat::BackLeft, Seat::BackRight]), Some((Side::Passenger, right, Seat::BackRight)),
                   "a seat on its door's side free: that one");
        assert_eq!(keep(Side::Passenger, Seat::BackLeft, [Some(left), Some(right)], &[Seat::BackLeft]), Some((Side::Driver, left, Seat::BackLeft)),
                   "its seat's own door has a spot again: there");
        assert_eq!(keep(Side::Driver, Seat::BackLeft, walled, &[Seat::BackLeft]), Some((Side::Passenger, right, Seat::BackLeft)),
                   "its door lost its spot: the other, across the bed");
        assert_eq!(keep(Side::Driver, Seat::BackLeft, [Some(left), Some(right)], &[Seat::BackLeft, Seat::BackRight]),
                   Some((Side::Driver, left, Seat::BackLeft)), "its own door and seat");
        assert_eq!(keep(Side::Driver, Seat::BackLeft, [None, None], &[Seat::BackLeft]), None);
        assert_eq!(keep(Side::Driver, Seat::BackLeft, [Some(left), Some(right)], &[]), None);
    }

    /// A mate is at its door within `AT_DOOR` of the spot across the ground, its hips over the spot's feet.
    #[test]
    fn at_the_door_within_a_metre() {
        let spot = Vec3::new(10.0, 16.9, -5.0);
        let hips = |dx: f32| spot - Vec3::Y * GROUND + Vec3::X * dx;
        assert!(at_door(hips(0.0), spot) && at_door(hips(AT_DOOR), spot));
        assert!(!at_door(hips(AT_DOOR + 0.01), spot));
        assert!(STAND_AT < AT_DOOR, "one with nothing left to go round gets in before it stops");
    }

    /// A run that comes `STALL_PROGRESS` nearer starts its count again; one that doesn't counts its frames and stalls past `STALL_TIME`;
    /// a way's first measure (its nearest none yet) starts it.
    #[test]
    fn a_run_that_comes_no_nearer_stalls() {
        assert_eq!(progress(9.0, 10.0, 3.0, 0.1), (9.0, 0.0, false), "nearer: the count starts again");
        let (best, stalled, gave_up) = progress(9.9, 10.0, 3.0, 0.1);
        assert!(best == 10.0 && (stalled - 3.1).abs() < 1e-5 && !gave_up, "a step nearer, under the progress: counted");
        assert_eq!(progress(12.0, f32::MAX, 0.0, 0.1), (12.0, 0.0, false), "a new way: its first measure is its nearest");
        let mut s = (10.0, 0.0, false);
        let mut frames = 0;
        while !s.2 {
            s = progress(10.0, s.0, s.1, 1.0 / 15.0);
            frames += 1;
        }
        assert_eq!(frames, (STALL_TIME * 15.0) as usize + 1, "given up the frame its count passes STALL_TIME");
    }

    /// The sdm_e10 hummer's footprint (play_vehicles.rs's test hull, x -1.72..1.73, z -2.88..2.97) at the origin, its driver's side to
    /// +x and its front to +z of the world, as `Ground::local` measures.
    fn ground() -> Ground {
        Ground { middle: Vec2::ZERO, out: Vec2::X, ahead: Vec2::Y, half: Vec2::new(1.725, 2.925) }
    }

    /// The driver's door's spot of `ground`: `OUT` (0.7 m) beyond its side, abreast of the doors (0.465 m ahead of the middle), its hips.
    fn driver_spot() -> Vec3 {
        Vec3::new(1.725 + 0.7, 17.95, 0.465)
    }

    /// Everything open: the world's ray meets nothing.
    fn open(_: Vec3, _: Vec3, _: f32) -> bool {
        true
    }

    /// The tester's front approach (2026-12-11): a mate in front of the hummer goes to the driver's door by its front left corner, not
    /// down a line that clips it; from the far side by both front corners (the doors are ahead of the middle), from behind by the back
    /// left one, and from abreast of its own door straight there. A mate leaning on the hull (0.45 m off it) still has a way off it.
    #[test]
    fn the_way_to_a_door_goes_round_the_hulls_corners() {
        let g = ground();
        let t = driver_spot();
        let way = |x: f32, z: f32| round_way(Vec3::new(x, 17.95, z), t, &g, &open).expect("a way");
        let ahead = way(0.5, 12.0);
        assert_eq!(ahead.corners, vec![0], "in front: by the front left corner");
        let c0 = Vec2::new(1.725 + ROUND_OFF, 2.925 + ROUND_OFF);
        assert!((ahead.next.xz() - c0).length() < 1e-4 && (ahead.next.y - t.y).abs() < 1e-4, "{:?}", ahead.next);
        let expect = Vec2::new(0.5, 12.0).distance(c0) + c0.distance(t.xz());
        assert!((ahead.length - expect).abs() < 1e-3, "{} {}", ahead.length, expect);
        assert_eq!(way(-6.0, 0.465).corners, vec![2, 0], "from the far side: round the front, the shorter way");
        assert_eq!(way(0.0, -12.0).corners, vec![1], "from behind: by the back left corner");
        let abreast = way(6.0, 0.0);
        assert!(abreast.corners.is_empty() && (abreast.next - t).length() < 1e-4, "abreast of its door: straight there");
        assert!(way(1.725 + 0.45, -2.0).corners.is_empty(), "leaning on its side behind the door: along the side");
        assert_eq!(way(0.3, 2.925 + 0.45).corners, vec![0], "leaning on its front: off it by the corner");
        assert!(round_way(Vec3::new(0.0, 17.95, 0.0), t, &g, &open).is_none(), "inside the hull: none");
    }

    /// The world shuts a leg. The front left corner's point inside a wall: from the far side the way goes round the tail instead; from
    /// in front, the mate's own first leg is shut, and there is none (the route takes it round the wall). A pillar by the driver's side
    /// ahead of the door: from in front, round the far side and the tail.
    #[test]
    fn a_way_the_world_shuts_goes_round_the_other_end() {
        let g = ground();
        let t = driver_spot();
        let c0 = Vec2::new(1.725 + ROUND_OFF, 2.925 + ROUND_OFF);
        let wall = |a: Vec3, b: Vec3, _: f32| a.xz().distance(c0) > 0.5 && b.xz().distance(c0) > 0.5;
        let from_right = round_way(Vec3::new(-6.0, 17.95, 0.465), t, &g, &wall).expect("a way");
        assert_eq!(from_right.corners, vec![3, 1], "from the far side: round the back instead");
        assert!(round_way(Vec3::new(0.5, 17.95, 12.0), t, &g, &wall).is_none(), "from in front: its first leg shut, the route instead");
        let pillar = |a: Vec3, b: Vec3, _: f32| {
            let (a, b, p) = (a.xz(), b.xz(), Vec2::new(2.5, 2.0));
            let k = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a + (b - a) * k) > 0.3
        };
        let round = round_way(Vec3::new(0.5, 17.95, 12.0), t, &g, &pillar).expect("a way");
        assert_eq!(round.corners, vec![2, 3, 1], "from in front: round the far side and the tail");
    }

    /// A leg crosses the box only through its inside: along a side, through a corner, or ending on it, it doesn't.
    #[test]
    fn a_leg_crosses_the_box_only_through_it() {
        let half = Vec2::new(1.0, 2.0);
        assert!(crosses(Vec2::new(-3.0, 0.0), Vec2::new(3.0, 0.0), half));
        assert!(!crosses(Vec2::new(-3.0, 2.0), Vec2::new(3.0, 2.0), half), "along its side");
        assert!(!crosses(Vec2::new(0.0, 4.0), Vec2::new(2.0, 0.0), half), "through its corner (1, 2)");
        assert!(!crosses(Vec2::new(3.0, 0.0), Vec2::new(1.0, 0.0), half), "ending on it");
        assert!(crosses(Vec2::new(3.0, 0.0), Vec2::new(0.5, 0.0), half), "ending inside it");
        assert!(!crosses(Vec2::new(-3.0, 5.0), Vec2::new(3.0, 5.0), half));
    }

    /// A leg round the hummer is shut by what a body can't step onto, not only by what stands at its hips (the review of #678's second
    /// round: at the hips alone a crate 0.5 to 0.8 m high passed): a 0.7 m crate across it shuts it, a 0.3 m kerb a body steps onto
    /// doesn't, a rail at the hips does, and nothing over the head.
    #[test]
    fn a_crate_a_body_cant_step_onto_shuts_a_leg() {
        let feet = 16.9;
        let (a, b) = (Vec3::new(-5.0, feet - GROUND, 0.0), Vec3::new(5.0, feet - GROUND, 0.0));
        // (a block across the leg's middle, 1 m deep and 4 m wide, from `low` to `high` over the feet)
        let block = |low: f32, high: f32| {
            move |p: Vec3, q: Vec3, _: f32| !((low..=high).contains(&((p.y + q.y) * 0.5 - feet)) && crosses(p.xz(), q.xz(), Vec2::new(0.5, 2.0)))
        };
        assert!(leg_open(a, b, &open));
        assert!(!leg_open(a, b, &block(0.0, 0.7)), "a crate 0.7 m high");
        assert!(leg_open(a, b, &block(0.0, 0.3)), "a kerb it steps onto");
        assert!(!leg_open(a, b, &block(0.9, 1.2)), "a rail at the hips");
        assert!(leg_open(a, b, &block(2.0, 3.0)), "over its head");
        assert!(LEG_LOW > STEP_UP && LEG_LOW < -GROUND, "between what it steps onto and its hips");
    }

    /// A world point inside the hummer's box and `KEEP_OFF` round it, at its height, is under it; one beside it, or on a bridge over it,
    /// isn't. The tester's h_fc8a34a9 (20.4, -24.0) lay under the sdm_e10 hummer at (20.2, -23.0).
    #[test]
    fn a_point_under_the_hull_is_left_out() {
        let g = Ground { middle: Vec2::new(20.2, -23.0), ..ground() };
        let y = 17.95;
        assert!(under(&g, Vec3::new(20.4, 17.4, -24.0), y));
        assert!(under(&g, Vec3::new(20.2 + 1.725 + 0.5, 17.4, -23.0), y), "within KEEP_OFF of its side");
        assert!(!under(&g, Vec3::new(20.2 + 1.725 + 0.7, 17.4, -23.0), y), "beside it");
        assert!(!under(&g, Vec3::new(20.4, 21.0, -24.0), y), "over it");
    }

    /// The review of #678: a 105's walk that began this frame (play_script_walk.rs `begin`) and a mate that stops coming to the hummer
    /// for it the same frame: the walk goes on at its next step, its route not reset (the reset is only for one the follow has again).
    #[test]
    fn a_scripts_walk_begun_this_frame_goes_on() {
        use super::super::script_walk::{step, Walk};
        use bf_viewer::bf::level::WorldPoint;
        let pts: Vec<WorldPoint> = (0..3_usize).map(|i| WorldPoint {
            name: 100 + i as u32, kind: 0xF95A_FB93, at: Vec3::new(10.0 * i as f32, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
            links: [i.checked_sub(1), (i + 1 < 3).then_some(i + 1)].into_iter().flatten().map(|j| 100 + j as u32).collect(), state: nav::VALID, cover: None,
        }).collect();
        let mut g = Graph::new(&pts);
        let mut m = Player::new(0);
        m.position = Vec3::new(-20.0, 0.0, 0.0);
        m.command.mode = Mode::Follow;
        m.script_walk = Walk::to(vec![(102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        step(&mut m, Some(&mut g), &[], 1.0 / 60.0);
        assert!(m.router.walking(), "the walk is under way");
        back_to_follow(&mut m);
        step(&mut m, Some(&mut g), &[], 1.0 / 60.0);
        assert!(!m.script_walk.is_empty() && m.router.walking(), "and goes on at its next step");
        // (one the follow has again: its route to the door goes at its next AI update)
        let mut f = Player::new(0);
        f.command.mode = Mode::Wingman;
        back_to_follow(&mut f);
        assert!(f.router.stale);
        f.router.stale = false;
        f.command.mode = Mode::Guard;
        back_to_follow(&mut f);
        assert!(!f.router.stale, "a mode change has dropped it already");
    }
}
