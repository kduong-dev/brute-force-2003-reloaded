//! Vehicles: the squad mates out of reach come to the hummer and get in (#678, under the vehicles epic #552). #561's boarding takes
//! the mates near the hummer at the moment the player gets in; this one takes the rest: once the ride has started, a mate in a follow
//! mode who isn't aboard runs to the nearer free door of the hummer on a route and gets in there, into the next free seat, while the
//! hummer is stopped or crawling.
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
//!    nearest the hull first (by slot order on a tie), as many as there are free seats. So the ticket's mate out of `BOARD_RANGE`, and
//!    as well one #561 left out for its height or the line from the door, one ordered back to Cover Me or Fire At Will after the ride
//!    started, and one a script took out of its seat once the script lets it go. A mate on Stand Ground or Move To stays where its
//!    order puts it, as at #561's boarding; a friendly NPC doesn't come (#561 takes one only for a dead mate's seat, at the start).
//!  - **When** (`COME_UNDER`, `DRIVES_OFF`): a mate sets off only while the hummer moves under a walk, so nobody chases a car at speed
//!    (the ticket's "while it is stopped or crawling"); one on its way gives up once the hummer goes faster than a jog and follows on
//!    foot as before, its route dropped and its follow started again from its hold (`back_to_follow`). Between the two, those on their
//!    way go on and nobody new sets off, so a crawl at the edge doesn't start and stop them by turns. Both **guesses**.
//!  - **Which door** (`nearer`): the nearer of the two doors' spots across the ground, the driver's on a tie. A door's spot is the
//!    first of the exit's own spots on that side with dry ground that nobody stands on (`Vehicle::door_spot`: the spots a body getting
//!    out is set down on, nearest the door first); the others there are everyone in the world but the riders, those on their way and the
//!    mate itself, and the driver's parked spot (`vehicle_riders::taken`). A door with no spot isn't free. The side is kept on the way; its spot is
//!    measured again each frame where the hummer is now, and where the side has none left the mate turns to the other door.
//!  - **The run** (`walk`, from play_orders.rs `think` in place of the follow): a route over the level's world points to the spot
//!    (`Dest::Beside`: FUN_00059d40's temporary goal at the spot, linked to a valid point in sight of it, FUN_0004c2e0, or else the
//!    nearest one, FUN_000ab260), planned again when the spot moves `REPLAN` from where it was planned to; walked with the routes' own
//!    step (FUN_00026d80 at 2 m, `AT_DOOR` at its end) and the AI update's catch-up, detour and stuck handling (play_routes.rs
//!    `ai_update`); run as MOVE_OUT runs its route (`dash_to`: the dash, slowed near the end by FUN_0004d840; the avoidance's steering;
//!    firing at what the attack check lets it, as on a Move To). Without a route (none found, or the test map's floor) it runs straight
//!    at the spot.
//!  - **Getting in** (`frame`): within `AT_DOOR` of its spot, by #561's tests (`vehicle_riders::out_of_reach`: the door's height, a
//!    clear line from the door's point) and `free`, into the next free seat in #561's order (the cab's passenger, the back left, the back
//!    right: `vehicle_riders::free_seats`), at once, as #561's boarding puts a mate in (`vehicle_riders::get_in`: placed in the seat,
//!    drawn there sitting from its next step, #668). No walk through the door and no fade, as #561's.
//!  - **Giving up**: the ride ends (the player out, a hand-over to someone on foot, the hummer wrecked or gone), the hummer lies on its
//!    side or roof (#668's `overturned`), it drives off (`DRIVES_OFF`), the mate's order changes (Stand Ground, Move To), it dies, a
//!    script or a hook takes it, the player takes it over, no free seat or door spot is left, or it runs `STALL_TIME` s of its run
//!    without coming `STALL_PROGRESS` m nearer (it then waits `RETRY_AFTER` s before it may set off again). Each goes back to its
//!    follow.
//!
//! **Where it runs.** No system of its own (a new system can reorder the schedule's others: docs/testtools/captures.md): `frame` from
//! play_vehicle_riders.rs `seat` (the ride's schedule `VehicleUpdate`, after the drive, so one who gets in is kept in its seat in the
//! same frame), `walk` from play_orders.rs `think` (play.rs `update_player`, `Update`). Who is on the way where is a static (`STATE`),
//! as play_vehicle_riders.rs keeps `RIDERS`.
//!
//! **Hooks.** None of its own: BF_TEST_WARP puts a mate far off, BF_TEST_ORDER sets its mode (`guard` keeps it), BF_TEST_VEHICLE_ENTER
//! starts the ride and BF_TEST_DRIVE drives off. BF_VEHICLE_LOG logs who sets off for which door and how far, its route, who turns to
//! the other door, who gets in where, who gives up and why, and why each mate that doesn't come doesn't (once each, as it changes);
//! BF_ROUTE_LOG the route's walk; BF_FOLLOW_LOG the follow let go. docs/play/vehicles.md, "The mates out of reach come to the hummer
//! (#678)", has the recipes.

use std::sync::Mutex;

use super::vehicles::{Side, Vehicle};
use super::vehicle_riders::{add_rider, free, free_seats, get_in, mate, out_of_reach, rides, taken, takes_up};
use super::weapon_pickups::HEIGHT;
use super::*;
use bf_viewer::bf::nav::{self, Dest, Graph};
use brain::Mode;

/// The hummer's speed (m/s, across its wheels: play_driving.rs `Driving::speed_of`) under which a mate sets off for a door.
/// **A guess**: the squad's walk, about 1.8 m/s (play_vehicle_impacts.rs `NUDGE_SPEED`'s note): the ticket's "while it is stopped
/// or crawling", so a mate doesn't run after a hummer it couldn't catch on foot.
const COME_UNDER: f32 = 1.8;
/// The hummer's speed (m/s) over which a mate on its way gives up and follows on foot. **A guess**: a brisk jog, play_vehicle_impacts.rs
/// `HURT_SPEED`, the speed it pulls away at in its first second and from which it hurts what it runs into and a friend dives out of its
/// way (play_vehicle_ai.rs `DIVE_SPEED`): over it, the player has driven off. Over `COME_UNDER`, so a crawl between the two neither
/// sends a mate off nor calls one back.
const DRIVES_OFF: f32 = super::vehicle_impacts::HURT_SPEED;
/// How near its door's spot a mate gets in (m, across the ground from its hips to the spot): **the demo's own**, about the room the
/// spot leaves between the body and the hull (play_vehicles.rs `OUT`, 0.7 m from the hull's side) and the stride of a run's last step;
/// the route's last entry is reached within it too (`walk`). A mate getting in stands at most 1.7 m off the hull, inside the player's own
/// reach for the use prompt (2.5 m, play_vehicles.rs `REACH`).
const AT_DOOR: f32 = 1.0;
/// How far the door's spot may move from where the route was planned to before the route is planned again (m): **the demo's own**,
/// `AT_DOOR`, so the route's end is never further from the spot than a mate gets in at. A hummer crawling at `COME_UNDER` moves it that
/// far about twice a second; one stopped never.
const REPLAN: f32 = AT_DOOR;
/// How close to its spot (m, across) a mate with no route left stands rather than walking on (`walk`): **the demo's own**, inside
/// `AT_DOOR`, so it gets in before it would stop.
const STAND_AT: f32 = 0.3;
/// How near its door's spot (m, across) a mate leaves its route and runs straight at the spot once the way there is open (`open_run`):
/// **the demo's own**, #561's boarding reach (play_vehicle_riders.rs `BOARD_RANGE`). The route can't end well at a door: the level's
/// world points don't know where the hummer was left, so on sdm_e10 the search linked the spot to a point 9 m behind the hull and led
/// the first build's Flint past the tail by a point under the hummer, (20.4, -24.0), and back up the far side (16 s from the garage,
/// 27 m off, and not in yet). The route code's own shortcut is the same idea one entry ahead (FUN_00041320: the first entry dropped
/// when the corridor to the second is clear; FUN_00026d80: the next entry taken at once when the corridor to it is clear).
const STRAIGHT_WITHIN: f32 = super::vehicle_riders::BOARD_RANGE;
/// How much nearer its spot (m, across) a mate must come in `STALL_TIME` s of its run for its run to go on: **the demo's own**, as
/// play_orders.rs's Move To straight walk is given up when it stalls (its `STALL_PROGRESS`).
const STALL_PROGRESS: f32 = 0.25;
/// How long a mate may run without coming `STALL_PROGRESS` nearer its spot before it gives up (s, of its run's frames): **the demo's
/// own**, past the routes' own stuck handling (play_routes.rs `STUCK_AFTER`, 2 s, and its detour's and re-route's holds of 1 to 1.5 s)
/// and a door step's wait (0.5 s), so it gives up only where the routes found no way round.
const STALL_TIME: f32 = 5.0;
/// How long a mate that gave up waits before it may set off for the hummer again (s, sim time): **the demo's own**, so one that can't
/// get there doesn't turn back at once to try the same way.
const RETRY_AFTER: f32 = 10.0;

/// A mate on its way to a door of the player's hummer (`STATE`): who, which door, that door's spot (its feet, where the hummer is now:
/// `frame` measures it again each frame), when it set off and how far it was (the log), how near it has come and how long its run has
/// gone without coming nearer (`STALL_TIME`), where its route was planned to (the hips over the spot, None before its first `walk` and
/// while it runs straight) and whether a route was found, whether it runs straight at the spot (`open_run`), and whether its follow has
/// been let go (`walk`'s first frame).
#[derive(Clone, Copy, Debug)]
struct Coming {
    who: Who,
    side: Side,
    spot: Vec3,
    since: f32,
    from: f32,
    best: f32,
    stalled: f32,
    planned: Option<Vec3>,
    routed: bool,
    open: bool,
    started: bool,
}

/// Who is on the way to the hummer (`Coming`, in the order they set off), who gave up and until when they wait (`RETRY_AFTER`), and the
/// last reason the log gave each mate that doesn't come (a tag: a reason is logged again only when it changes, not each frame).
#[derive(Default)]
struct State {
    coming: Vec<Coming>,
    banned: Vec<(Who, f32)>,
    said: Vec<(Who, &'static str)>,
}

/// The mates on their way (`State`): set and kept by `frame` (after the drive), walked by `walk` (the squad's AI), cleared by `forget`
/// at the map's end. A static, as play_vehicle_riders.rs keeps `RIDERS`, so the `Update` chain reads it without a resource.
static STATE: Mutex<State> = Mutex::new(State { coming: Vec::new(), banned: Vec::new(), said: Vec::new() });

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

/// Whether a mate whose hips are at `at` is at the door whose spot (its feet) is `spot`: within `AT_DOOR` across the ground.
fn at_door(at: Vec3, spot: Vec3) -> bool {
    at.xz().distance(spot.xz()) <= AT_DOOR
}

/// A run's progress toward its spot this frame: `across` the distance now, `best` the nearest it has come, `stalled` how long it has
/// gone without coming `STALL_PROGRESS` nearer, `dt` the frame's time. The new nearest and time without, and whether it has stalled
/// (`STALL_TIME`).
fn progress(across: f32, best: f32, stalled: f32, dt: f32) -> (f32, f32, bool) {
    if across < best - STALL_PROGRESS {
        (across, 0.0, false)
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

/// A mate that stops coming goes back to its follow, as a mode change sends it (play_orders.rs `set`): its route to the door dropped at
/// its next AI update (`Router::stale`, before its goal: play_routes.rs `ai_update`) and its follow started again from its hold. One the
/// player has taken over the same, for when the AI has it again.
fn back_to_follow(m: &mut Player) {
    m.router.stale = true;
    m.follow.restart();
}

/// The frame's arrivals and departures, after the drive (play_vehicle_riders.rs `seat`; see the module notes): `v` the hummer the player
/// rides in (None once no ride runs), `speed` how fast it goes (m/s), `parked` the driver's parked spot (its feet). Those on their way
/// give up where the ride or the hummer no longer lets them come, or they no longer may; the rest have their door's spot measured where
/// the hummer is now, and get in at it (`get_in`, into the next free seat); then, the hummer stopped or crawling, the mates that may
/// set off do, nearest first, as many as there are free seats. Nothing while the game's clock is stopped (the map editor's freeze).
pub(super) fn frame(v: Option<&Vehicle>, speed: f32, parked: Option<Vec3>, player: &mut Player, squad: &mut Squad,
                    bodies: &mut Query<&mut Visibility>, log: bool) {
    if paused() {
        return;
    }
    let now = player.sim_time;
    let Ok(mut st) = STATE.lock() else { return };
    st.banned.retain(|&(_, until)| until > now);
    // (the ride: none, or one nobody gets into now; driven off, the rest are told why they don't come, below)
    let off = match v {
        None => Some(("the ride is over".to_string(), true)),
        Some(v) if !v.usable() => Some(("the hummer can no longer be driven".to_string(), true)),
        Some(v) if super::vehicle_seated::overturned(v.place()) => Some(("the hummer lies on its side or its roof (#668)".to_string(), true)),
        Some(_) if drives_off(speed) => Some((format!("the hummer drives off at {speed:.2} m/s (they give up over {DRIVES_OFF} m/s)"), false)),
        Some(_) => None,
    };
    let name = v.map_or("the hummer".to_string(), |v| super::vehicles::name_of(v.name));
    if let Some((why, ends)) = off {
        for c in std::mem::take(&mut st.coming) {
            let Some((m, _)) = unit_mut(player, squad, c.who) else { continue };
            back_to_follow(m);
            if log {
                println!("t {now:.2}: {} stops coming to {name}: {why}; back to its follow, {:.1} m from the {} door's spot (#678)", unit_name(m),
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
    // (what takes up the ground at the doors: everyone in the world but the riders and those on their way, each of whom runs to its own
    // spot, and the driver's parked spot; a mate's own body isn't in the way of its own spot: `others`)
    let on_way: Vec<Who> = st.coming.iter().map(|c| c.who).collect();
    let crowd: Vec<(Option<Who>, Vec3)> = std::iter::once(&*player).chain(squad.0.iter()).filter(|m| !rides(m) && !on_way.contains(&m.who()))
        .flat_map(|m| takes_up(m).into_iter().map(move |p| (Some(m.who()), p))).chain(parked.map(|p| (None, taken(p)))).collect();
    let others = |but: Who| -> Vec<Vec3> { crowd.iter().filter(|(w, _)| *w != Some(but)).map(|&(_, p)| p).collect() };
    let mut kept = vec![];
    for mut c in std::mem::take(&mut st.coming) {
        let Some((m, controlled)) = unit_mut(player, squad, c.who) else { continue };
        let why = if controlled { Some("the player takes it over".to_string()) } else { stops(m) };
        // (its door's spot where the hummer is now; the other door's where that side has none left)
        let near = others(c.who);
        let door = v.door_spot(c.side, &near).map(|s| (c.side, s)).or_else(|| v.door_spot(other(c.side), &near).map(|s| (other(c.side), s)));
        let (side, spot) = match (door, why) {
            (Some(door), None) => door,
            (_, why) => {
                back_to_follow(m);
                if log {
                    println!("t {now:.2}: {} stops coming to {name}: {}; back to its follow (#678)", unit_name(m),
                             why.unwrap_or_else(|| "neither door has a spot to stand at".to_string()));
                }
                continue;
            }
        };
        if side != c.side && log {
            println!("t {now:.2}: {} turns to {name}'s {} door ({}): the {} door has no spot left to stand at (#678)", unit_name(m), side.name(), hand(side),
                     c.side.name());
        }
        (c.side, c.spot) = (side, spot);
        if !(at_door(m.position, spot) && free(m) && out_of_reach(v, place, m).is_none()) {
            kept.push(c);
            continue;
        }
        // (at the door: in, into the next free seat)
        let Some(&seat) = free_seats().first() else {
            back_to_follow(m);
            if log {
                println!("t {now:.2}: {} stops coming to {name}: no seat left; back to its follow (#678)", unit_name(m));
            }
            continue;
        };
        if log {
            let points = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z);
            println!("t {now:.2}: {} (a mate) boards {name} at its {} door into the {} seat, {:.2} m from the door's spot, after running {:.1} m in {:.1} s: \
                      at {:.2}, {}; health {:.1} of {:.1}, mode {} (#678)", unit_name(m), side.name(), seat.name(), m.position.xz().distance(spot.xz()), c.from,
                     now - c.since, points.hips + Vec3::Y * GROUND, super::vehicle_seated::drawn_as(m), m.health, m.max_health, m.command.mode.name());
        }
        get_in(m, v, place, seat, bodies);
        add_rider(m.who(), seat);
    }
    st.coming = kept;
    // (who sets off: the hummer stopped or crawling, a seat for each)
    let seats = free_seats().len();
    let on_way: Vec<Who> = st.coming.iter().map(|c| c.who).collect();
    let mut room = seats.saturating_sub(on_way.len());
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
            ("banned", Some(format!("it gave up its way here (it may set off again at {until:.1} s)")))
        } else if seats == 0 {
            ("full", Some("no seat left".into()))
        } else if !sets_off(speed) {
            ("speed", Some(format!("the hummer moves at {speed:.2} m/s (they set off under {COME_UNDER} m/s)")))
        } else {
            ("", None)
        };
        match why {
            Some(why) => {
                if log {
                    let text = || format!("t {now:.2}: {} doesn't come to {name}: {why} (#678)", unit_name(m));
                    say(&mut st, who, tag, text);
                }
            }
            None => ready.push((v.approach(place, m.position).1, slot(m), i)),
        }
    }
    ready.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (hull, _, i) in ready {
        let m = &squad.0[i];
        let who = m.who();
        if room == 0 {
            if log {
                let text = || format!("t {now:.2}: {} doesn't come to {name}: the free seats are taken by those on their way (#678)", unit_name(m));
                say(&mut st, who, "taken", text);
            }
            continue;
        }
        let near = others(who);
        let Some((side, spot)) = nearer(m.position, [Side::Driver, Side::Passenger].map(|s| v.door_spot(s, &near))) else {
            if log {
                let text = || format!("t {now:.2}: {} doesn't come to {name}: neither door has a spot to stand at (#678)", unit_name(m));
                say(&mut st, who, "door", text);
            }
            continue;
        };
        room -= 1;
        let across = m.position.xz().distance(spot.xz());
        if log {
            println!("t {now:.2}: {} runs to {name}'s {} door ({}), {across:.1} m off ({hull:.1} m from the hull), the hummer at {speed:.2} m/s; {seats} seat{} free, \
                      mode {} (#678)", unit_name(m), side.name(), hand(side), if seats == 1 { "" } else { "s" }, m.command.mode.name());
        }
        st.said.retain(|(w, _)| *w != who);
        st.coming.push(Coming { who, side, spot, since: now, from: across, best: across, stalled: 0.0, planned: None, routed: false, open: false,
                                started: false });
    }
}

/// One frame of `m`'s run to the hummer's door, if it is on its way (`STATE`; from play_orders.rs `think` in FOLLOW and WINGMAN, in place
/// of the follow): false for one that isn't, or that gives up now (its follow then runs this frame). Its first frame lets its follow go
/// (`follow::let_go`: its route dropped, its cover point given up). With the level's world points `graph`, a route to its door's spot
/// (`Dest::Beside`: the spot beside a valid point in sight of it, FUN_0004c2e0, or the nearest valid one, FUN_000ab260), planned again
/// when the spot has moved `REPLAN` from where it was planned to, walked by the routes' step (FUN_00026d80 at `nav::ARRIVE`, the last
/// entry at `AT_DOOR`); past its end, or with no route, straight at the spot to within `STAND_AT`. Run as MOVE_OUT runs (play_orders.rs
/// `dash_to`), firing at `target` and turning to `toward` as the attack check left them; its pace near the end FUN_0004d840's on the
/// route (`routes::pace_near`), else by the distance to the spot (`routes::pace_to`). A run `STALL_TIME` s without coming nearer is given
/// up (`RETRY_AFTER`). BF_VEHICLE_LOG logs its route and a run given up.
pub(super) fn walk(m: &mut Player, dt: f32, target: Option<Vec3>, toward: Option<Vec3>, graph: Option<&mut Graph>) -> bool {
    let who = m.who();
    let Some(mut c) = STATE.lock().ok().and_then(|s| s.coming.iter().find(|c| c.who == who).copied()) else { return false };
    let mut graph = graph;
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let now = m.sim_time;
    if !c.started {
        follow::let_go(m, graph.as_deref_mut());
        c.started = true;
    }
    // (the run's progress: given up when it stalls)
    let across = m.position.xz().distance(c.spot.xz());
    let (best, without, stalled) = progress(across, c.best, c.stalled, dt);
    (c.best, c.stalled) = (best, without);
    if stalled {
        follow::let_go(m, graph.as_deref_mut());
        if let Ok(mut s) = STATE.lock() {
            s.coming.retain(|e| e.who != who);
            s.banned.push((who, now + RETRY_AFTER));
        }
        if log {
            println!("t {now:.2}: {} gives up its way to the hummer's {} door: {STALL_TIME} s without coming {STALL_PROGRESS} m nearer, {across:.1} m off; back \
                      to its follow, and it may set off again in {RETRY_AFTER} s (#678)", unit_name(m), c.side.name());
        }
        return false;
    }
    // (where it runs to: its hips over the spot; straight there once the way is open near it, else on its route)
    let at = c.spot - Vec3::Y * GROUND;
    let open = open_run(m.position, at, &routes::ray);
    if open != c.open && log {
        println!("t {now:.2}: {} {} to the hummer's {} door's spot, {across:.1} m off (#678)", unit_name(m),
                 if open { "has an open way: runs straight" } else { "no longer has an open way: back on a route" }, c.side.name());
    }
    c.open = open;
    let to = match graph.as_deref_mut() {
        Some(g) if open => {
            // (its route dropped, and planned again where the way closes)
            routes::stop(m, g);
            c.planned = None;
            straight(m, at)
        }
        Some(g) => {
            let dropped = c.routed && m.router.walker.is_none() && m.router.dest.is_none();
            if c.planned.is_none_or(|p| p.distance(at) > REPLAN) || dropped {
                c.planned = Some(at);
                let point = g.visible_near(at, &routes::ray).or_else(|| g.nearest_valid(at));
                c.routed = point.is_some_and(|point| routes::plan(m, g, Dest::Beside { at, point }, "to the hummer's door (#678)").is_ok());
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
            if m.router.walking() {
                let s = routes::step(m, g, nav::ARRIVE, AT_DOOR);
                if s.walking { Some(s.target) } else { straight(m, at) }
            } else {
                straight(m, at)
            }
        }
        None => straight(m, at),
    };
    if let Ok(mut s) = STATE.lock() {
        if let Some(e) = s.coming.iter_mut().find(|e| e.who == who) {
            (e.best, e.stalled, e.planned, e.routed, e.open, e.started) = (c.best, c.stalled, c.planned, c.routed, c.open, c.started);
        }
    }
    let g = graph.as_deref();
    super::orders::dash_to(m, to, |m| match g {
        Some(g) if m.router.walking() => routes::pace_near(m, g),
        _ => routes::pace_to(m, at),
    }, dt, target, toward);
    true
}

/// Where `m` runs with no route to walk: straight at `at` (its hips over the door's spot), or None (it stands) within `STAND_AT` of it.
fn straight(m: &Player, at: Vec3) -> Option<Vec3> {
    (m.position.xz().distance(at.xz()) > STAND_AT).then_some(at)
}

/// Whether a mate whose hips are at `from` may leave its route and run straight at `at` (the hips over its door's spot): within
/// `STRAIGHT_WITHIN` across and `HEIGHT` up or down (the use prompt's, as #561's boarding asks of the door's height), and the way open
/// to a body: the world's ray (FUN_0004ce30, play_routes.rs `ray`, the hummer's hull among what stops it) clear down the middle and
/// along both sides a body's radius out (`nav::corridor_blocked`, FUN_000410a0, at `BODY_RADIUS` where the routes take 0.8 m: the spot
/// is only 0.7 m off the hull, so their wider corridor meets the hull whenever a mate comes along its side). **The demo's own** test.
fn open_run(from: Vec3, at: Vec3, clear: nav::Clear) -> bool {
    let len = from.distance(at);
    from.xz().distance(at.xz()) <= STRAIGHT_WITHIN && (at.y - from.y).abs() <= HEIGHT
        && (len < 1e-3 || clear(from, at, len + 0.1)) && !nav::corridor_blocked(from, at, BODY_RADIUS, clear)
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
        assert!(COME_UNDER < DRIVES_OFF);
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

    /// A mate is at its door within `AT_DOOR` of the spot across the ground, its hips over the spot's feet.
    #[test]
    fn at_the_door_within_a_metre() {
        let spot = Vec3::new(10.0, 16.9, -5.0);
        let hips = |dx: f32| spot - Vec3::Y * GROUND + Vec3::X * dx;
        assert!(at_door(hips(0.0), spot) && at_door(hips(AT_DOOR), spot));
        assert!(!at_door(hips(AT_DOOR + 0.01), spot));
        assert!(STAND_AT < AT_DOOR, "one with no route left gets in before it stops");
    }

    /// A run that comes `STALL_PROGRESS` nearer starts its count again; one that doesn't counts its frames and stalls past `STALL_TIME`.
    #[test]
    fn a_run_that_comes_no_nearer_stalls() {
        assert_eq!(progress(9.0, 10.0, 3.0, 0.1), (9.0, 0.0, false), "nearer: the count starts again");
        let (best, stalled, gave_up) = progress(9.9, 10.0, 3.0, 0.1);
        assert!(best == 10.0 && (stalled - 3.1).abs() < 1e-5 && !gave_up, "a step nearer, under the progress: counted");
        let mut s = (10.0, 0.0, false);
        let mut frames = 0;
        while !s.2 {
            s = progress(10.0, s.0, s.1, 1.0 / 15.0);
            frames += 1;
        }
        assert_eq!(frames, (STALL_TIME * 15.0) as usize + 1, "given up the frame its count passes STALL_TIME");
    }
}
