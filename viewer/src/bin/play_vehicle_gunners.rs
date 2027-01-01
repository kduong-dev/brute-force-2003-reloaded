//! Vehicles (#679, under the vehicles epic #552): the hummer's riders shoot. #561 put the squad's mates and a friendly NPC in the
//! hummer's three passengers' seats and #668 drew them sat there, their guns down; now they fight from them: the two in the bed all
//! round, the front passenger leaning out of its window for drive-bys, and the one the player switches to with the usual aim and fire.
//!
//! **What the real game does: nothing like it.** The game has no vehicle the squad rides (play_vehicle_riders.rs's notes), so **every
//! rule here is the demo's own**: the product owner's design of 2026-12-11 on the ticket, and the values below, each a labelled guess.
//!  - **Who fires** (`think`, from play.rs `update_player` in place of #561's `still` for a rider): an AI rider drawn in its seat
//!    (play_vehicle_seated.rs `shown`: not the hunter lord, the hounds or the Shadoon, which ride hidden) fires at what it sees by its
//!    usual sight and fire rules: the target its sensor gives (play_brain.rs `glance` or `sense`), through the skill's hold, the muzzle
//!    corridor's refusal (`brain::fire_gate`) and the Squad Command mode's allow_combat (play_orders.rs `gate`: Fire At Will and Cover
//!    Me as on foot), in windows of the burst gate's timer branch on its type's own values, 3 s on and 2 s off for the four,
//!    whatever its mode (#569, play_vary.rs `rider_fires`: the product owner's decision of 2026-12-20; until then play.rs
//!    `ai_fire`'s random bursts), turned to its target with its gun lowered through a pause (`pause_on`), at the gun's
//!    cadence through a window. Its field of view is all round (play_brain.rs `Sensor::scan`: a seated
//!    body turns its upper body to what it fires at, so it sees as far round as it can turn). The driver doesn't fire (the roof gun is
//!    #560), nor does a friendly NPC set as a dummy, nor a sitter on a transport's cabin chair (#973: not a gunner's seat, its guns down).
//!    No grenades from a seat.
//!  - **A clear line from the gun** (`line_from_gun`): a rider fires only along a line from its gun's muzzle (play_reticle.rs
//!    `gun_muzzle`, where its shots leave) to its target's hips that meets nothing of the world (play_roller.rs `clear`: the hummer's own
//!    collision is part of it, so its cab and hull block) and passes no one else in the hummer (`crosses_aboard`: each other seat's body
//!    as a capsule from its hips to its head, `BODY_RADIUS`, the driver's seat among them), `fires`; and whose muzzle corridor, the AI's
//!    own test, is clear too (play_brain.rs `Sensor::line_clear`: no one else in the way). With its target's line blocked, or the target
//!    refused it by the corridor, it fires at the next hostile it may fire at whose line is clear (`candidates`: those the AI's own pick
//!    chooses among, seen, known and within its gun's reach, nearest first), whenever its skill and its orders let it fire at all
//!    (`gated`); with none it holds its fire, its gun up and turned to the target (play.rs `hold_up`, as a blocked corridor on foot).
//!    Each shot is held to the line again as it leaves (`holds_shot`, play.rs `step_player`), and a rider's shots pass the hummer it
//!    rides (`past`: a graze off the hull's edge, a spread pellet), nor do they strike a body in it (`spares`, play.rs `update_player`,
//!    play_bolts.rs `units_met`).
//!  - **The bed** (play_vehicle_seated.rs `turn_hips`, `aim_limits`): "The upper body turns to the target, and the legs stay seated"
//!    (the ticket's words): the hips a third of the turn (up to 60 degrees), the spine the rest (up to 2.2 radians), so a target
//!    straight behind a rider is in reach. Each mostly fires out over its own side behind it or across the bed past the other one; the
//!    cab blocks the way ahead. Any seated rider's upper body turns round to a new target at a rate, its trigger waiting until its gun
//!    is round (play_vehicle_seated.rs `ease_aim`, `turning`).
//!  - **The front passenger** (`think_front`; play_vehicle_seated.rs `lean_step`, `place`, `lean_pose`): it fires only at a target within
//!    `LEAN_ARC` of the passenger's side (the hummer's +x), seen from its place before the window (`window_reach`; since #984 that isn't its
//!    seat's), and, aiming, leans out of its window: over `LEAN_TIME` it kneels up on the seat facing the window, its hips toward the door,
//!    and its upper body and gun go out through the window's opening; it sits back in as it stops aiming. Its gun's line is held to the
//!    cab's walls as any rider's: it fires once its gun is out of the cab.
//!    The AI's leans out **only for a clear shot** (the product owner's rule of 2026-12-11): the line from where
//!    its gun would be once out (`out_line`, play_vehicle_seated.rs `out_of_window`) clear to one of the hostiles it may fire at
//!    (`candidates`) within the window's reach; a blocked line keeps it sat, its gun down, not exposed. Out, it stays out `LEAN_HOLD`
//!    after that line was last clear, so a line that flickers doesn't bob it in and out. The player's leans out as it aims, whatever the
//!    line (`gate` holds its trigger while the line is blocked): the player chooses.
//!  - **The player in a rider's seat** (`gunner`): the controlled character in a passenger's seat, drawn there, aims and fires from it
//!    with the usual controls (`read`: the mouse's look, the right button's aim or scope, the left's fire, Q's switch, R's reload), its own
//!    follow camera (play.rs `follow_camera`; the ride's chase view is the driver's alone, `chase_view`) over the front passenger's roof
//!    (`pivot`), the usual crosshair and the lock; a gun's scope from the bed, none in front (`scopes`: its eye is in the cab). It can't
//!    sprint, dodge or crouch, use items or skills (play_script.rs `blocks_input` holds). Its trigger is held off while its gun's line is
//!    blocked (`gate`), the press raising the gun and, in front, leaning it out. While its orders are blocked (play_script.rs
//!    `blocks_orders`: a squad deathmatch's round-end banner, the score board) it neither turns nor fires, and the picture is the ride's chase
//!    view in the third person; seen from its own eyes (#1002) the view stays where it aims, as on foot (`own_view`).
//!
//! **Where it runs.** No system of its own (a system added to a schedule can reorder its others: docs/testtools/captures.md): play.rs
//! `update_player` calls `think` for each AI rider and `gate` for the player, and its hitscan asks `spares`, as play_bolts.rs
//! `units_met` does; `step_player` holds each shot (`holds_shot`), takes its `past` and aims past the ride (`ride_past`); play.rs
//! `read_input` reads the gunner's controls (`read`) and `follow_camera`, the HUD, the depth of field, the stealth fade and the reticle
//! ask `chase_view` and `own_view`; play_camera.rs takes the pivot; play_vehicle_riders.rs `all_out` and `forget` let the log's last lines
//! go (`forget`).
//!
//! **Hooks.** None of its own: BF_TEST_VEHICLE_ENTER, BF_TEST_DRIVE, BF_TEST_ORDER, BF_TEST_COMMAND (a hand-over to a rider), BF_TEST_NPC
//! (enemies to fire at), and for the player in a seat BF_TEST_AIM_HOSTILE (its camera onto the nearest hostile, aimed and fired at),
//! BF_TEST_TRIGGER, BF_TEST_AIM, BF_TEST_SWITCH. BF_VEHICLE_LOG says when each rider opens fire, at whom, from which seat, and when it
//! holds it and why; the front passenger's lean out and back in (play_vehicle_seated.rs), and why it stays sat. docs/play/vehicles.md,
//! "The riders shoot (#679)", has the recipes and what they showed; docs/squad/riding.md the rules.

use std::sync::Mutex;

use super::vehicle_ai::{self, RideFrame};
use super::vehicle_riders::{self, Seat};
use super::*;

/// How far round from the hummer's passenger's side (its +x) the front passenger fires (degrees, either way: toward the front and the
/// back; `window_reach`): **the demo's own**, a guess for "as far as the lean allows" (#679's design). Its gun's line still has to clear
/// the cab (`fires`), and the AI's leans out only for a clear line (`out_line`).
const LEAN_ARC: f32 = 80.0;

/// How thick (m) another body in the hummer is to a rider's line of fire (`crosses_aboard`): a capsule round the line from its seat's hips
/// to its head (play_vehicle_ai.rs `SeatPoints`, posed). **The demo's own**: about a seated torso's half width with some room, inside the
/// shots' 0.4 m cylinder (play.rs `BODY_RADIUS`).
const BODY_RADIUS: f32 = 0.3;

/// How far short of the crosshair's point the player's line is tested (m, `gate`): the point is on what the crosshair meets, a wall or a
/// body, which mustn't block its own line. **The demo's own.**
const LINE_SHORT: f32 = 0.3;

/// Where the front passenger's view hangs when the player rides there (`pivot`): `PIVOT_OUT` m out from its place before the window
/// (play_vehicle_seated.rs `at_window`) toward its door and `PIVOT_OVER` m over the hull's top (its box's, 2.27 m up; the cab's roof is
/// 2.37), so the follow camera's boom swings round over the roof, outside the cab its body would otherwise be seen from inside.
/// **Reloaded's own**, a guess.
const PIVOT_OUT: f32 = 0.5;
const PIVOT_OVER: f32 = 0.6;

/// What each rider last said in BF_VEHICLE_LOG (`say`), so a line comes as it changes, not every frame; let go at a ride's end and the
/// map's (`forget`).
static SAID: Mutex<Vec<(Who, String)>> = Mutex::new(Vec::new());

/// Whether `p` is the controlled character (`Player::controlled`) in a passenger's seat it aims and fires from (see the module notes),
/// whether or not anything holds its controls just now (`gunner`): it rides in one (play_vehicle_riders.rs `in_ride`), is drawn there
/// (play_vehicle_seated.rs `shown`) and lives. The driver, and a rider that rides hidden, have the ride's view (#561). None of a large ship's
/// seats is one, its gunner's neither: nobody fires from there (play_ship_seats.rs).
pub(super) fn gunners_seat(p: &Player) -> bool {
    p.controlled && vehicle_riders::in_ride(p) && super::vehicle_seated::shown(p) && !p.dead
}

/// Whether `p` aims and fires from a passenger's seat (`gunners_seat`): nothing else holds its controls (a cutscene, a squad deathmatch's
/// round-end banner, the score board, a script's hold, a turret: play_script.rs `blocks_orders`). What its controls and its trigger ask;
/// what the picture is asks `own_view`.
pub(super) fn gunner(p: &Player) -> bool {
    gunners_seat(p) && !script::blocks_orders(p)
}

/// Whether the picture is `p`'s own view from a passenger's seat (`gunners_seat`), its follow camera (play.rs `follow_camera`), and not the
/// ride's: while it aims and fires from there (`gunner`), and seen from its own eyes (`Player::fp_seat`, #1002) while its orders are blocked
/// too, as the first-person view on foot stays where it is then. (Without that, the banner and the score board turned the view to the
/// hummer's front, with its body still turned to its aim: from the bed's left seat Brutus had himself across two thirds of the picture.) In
/// the third person the ride's chase view is the picture then.
pub(super) fn own_view(p: &Player) -> bool {
    gunner(p) || (p.fp_seat && gunners_seat(p))
}

/// Whether the ride's chase view is `p`'s picture (play_vehicle_camera.rs `place_view`): aboard the player's hummer (play_vehicle_riders.rs
/// `aboard`) and without a view of its own from its seat (`own_view`). So is it for whoever flies a ship (play_ship_flight.rs `fly`); one who
/// only sits in it has his own follow camera there (play_ship_seats.rs).
pub(super) fn chase_view(p: &Player) -> bool {
    vehicle_riders::aboard(p) && !own_view(p) && !super::ship_seats::sits(p)
}

/// Whether `p` may use its gun's scope where it is (play.rs `scope_levels`): not as the gunner in the hummer's front passenger's seat
/// (`gunners_seat`), whose scope's camera, hung over the body's root node (play_camera.rs `SCOPE_PIVOT`, `SCOPE_BOOM`), would be inside the
/// cab, as would the shot the scope sends from the eye (play.rs `step_player`); its right button raises the gun, and leans it out, as
/// with a gun that has none. **The demo's own** (#679: the first build's, the aim helper's scope on Hawk's Foley 356 Tact, looked at
/// the inside of the cab and every shot from it was held). A bed rider's scope is as on foot's, its camera over its seat in the bed.
pub(super) fn scopes(p: &Player) -> bool {
    !(gunners_seat(p) && vehicle_riders::riding_in(p) == Some(Seat::Front))
}

/// The placed objects a rider's own aim and shots pass (`step_player`'s crosshair ray and `past`, play_brain.rs's aim helper): the
/// hummer it rides and its cargo (play_vehicle_ai.rs `ride_objects`) while `p` rides in a passenger's seat; none for anyone else.
pub(super) fn ride_past(p: &Player) -> Vec<u32> {
    if vehicle_riders::in_ride(p) { vehicle_ai::ride_objects() } else { vec![] }
}

/// The test of whether a shot fired by `owner` passes a body (play.rs `update_player`'s bodies hit, play_bolts.rs `units_met`): one fired
/// from a passenger's seat never strikes anyone in the hummer (play_vehicle_riders.rs `aboard`: the driver's body parked beside it, a
/// rider), whose bodies `fires` keeps its line clear of. Whether `owner` rides is asked once, as the test is made for a shooter's shots
/// or a bolt's sweep, not again for each body.
pub(super) fn spares(owner: Option<Who>) -> impl Fn(&Player) -> bool {
    let from_a_seat = owner.is_some_and(|w| vehicle_riders::riders().iter().any(|&(r, _)| r == w));
    move |u: &Player| from_a_seat && vehicle_riders::aboard(u) && !super::ship_seats::sits(u)
}

/// A ride's end and the map's (play_vehicle_riders.rs `all_out`, `forget`): the log's last lines (`SAID`) are let go, so each rider's
/// first line on the next ride is printed whatever it said on the last.
pub(super) fn forget() {
    if let Ok(mut said) = SAID.lock() {
        said.clear();
    }
}

/// What an AI rider asks of its body this frame (play.rs `update_player`, in place of #561's `still` for anyone in a passenger's seat; see
/// the module notes): `target` and `toward` as the AI's gates left them (`seen`'s hips and where it would turn), `me` its place in
/// `sight`. A bed rider fires at the first of the hostiles it may fire at (`candidates`: its target first, else the nearest) whose line
/// from its gun is clear (`line_from_gun`); with none it turns its gun up onto the target, or onto `toward`, and holds its fire. The
/// front passenger leans out of its window only for a clear shot (`think_front`). The driver, a rider not drawn in its seat, a transport's
/// cabin-chair sitter (#973), one who sits in a ship and a friendly NPC that doesn't fight are only held still; so is one with nothing to fire
/// at or turn to, as #561 left it.
pub(super) fn think(m: &mut Player, me: usize, sight: &[Seen], target: Option<Vec3>, toward: Option<Vec3>, game: &Game, dt: f32) {
    // (last frame's aim: a fight that ends lets the gun go, `ai_fire`; the front passenger keeps its gun on it while it holds out)
    let was_at = m.ai_target;
    vehicle_riders::still(m);
    let Some(seat) = vehicle_riders::riding_in(m) else { return };
    // (#973: a transport's cabin chair is no gunner's seat: its guns are down and its model is posed sitting for the chair alone; it is held
    // still, as the driver is. Nor is any of a large ship's)
    if matches!(seat, Seat::Chair(_) | Seat::Ship(..)) || !super::vehicle_seated::shown(m) || m.npc.is_some_and(|n| !n.fight) {
        return;
    }
    // (its target as its gates left it: the one they let through, else the one the muzzle corridor or its orders refused it)
    let first = target.or(toward);
    if seat == Seat::Front {
        think_front(m, me, sight, first, was_at, game, dt);
        return;
    }
    let mut why = None;
    let label = unit_name(m);
    let pick = candidates(m, me, sight, first).into_iter().find(|&i| {
        let line = line_from_gun(m, i, sight);
        why = why.or(Some(line).filter(|&l| l != Line::Clear));
        line == Line::Clear
    });
    match (pick.map(|i| sight[i].hips), first) {
        (Some(at), _) if !vary::rider_fires(m, game, at, dt, &label) => {
            pause_on(m, at);
            say(m, seat, || ("holds its fire: the burst gate's pause (its type's timers: 3 s on, 2 s off for the four)".to_string(),
                             format!(", its gun on {at:.1}{}", in_hummer(m))));
        }
        (Some(at), _) => {
            super::ai_fire(m, Some(at));
            m.aim = true;
            let other = if first.is_some_and(|t| t != at) { " (its target's line is blocked: the nearest it has a clear line to)" } else { "" };
            say(m, seat, || (format!("fires at {}{other}", whom(sight, at)), format!(", {:.1} m off{}", m.position.distance(at), in_hummer(m))));
        }
        (None, Some(at)) => {
            hold_on(m, at);
            let reason = held_by(m, why);
            say(m, seat, || (format!("holds its fire: {reason}"), format!(", its gun up at {at:.1}{}", in_hummer(m))));
        }
        (None, None) => {
            if was_at.is_some() {
                super::ai_fire(m, None);
                say(m, seat, || ("has nothing to fire at: its gun goes down".to_string(), String::new()));
            }
        }
    }
}

/// The AI's front passenger (`think`; the product owner's rule of 2026-12-11 on #679): it leans out of its window only for a clear shot,
/// and stays sat, its gun down, while it has none. Its shot: the first of the hostiles it may fire at (`candidates`: `first`, the target
/// its gates left it, else the nearest) within the window's reach (`window_reach`) whose line from where its gun would be once leant out
/// is clear (`out_line`). With one it aims at it, which leans it out (play_vehicle_seated.rs `lean_step`), and fires once its gun's own
/// line is clear (`line_from_gun`: out of the cab, and its muzzle corridor). It stays out for `LEAN_HOLD` after its line out was last
/// clear, its gun on its target or its last aim (`was_at`, last frame's), then sits back.
fn think_front(m: &mut Player, me: usize, sight: &[Seen], first: Option<Vec3>, was_at: Option<Vec3>, game: &Game, dt: f32) {
    // (the reason it has no shot, for the log: the first line it was refused, one in the window's reach before one out of it)
    let mut why: Option<Line> = None;
    let label = unit_name(m);
    let pick = candidates(m, me, sight, first).into_iter().find(|&i| {
        let line = if window_reach(sight[i].hips) { out_line(m, me, i, sight) } else { Line::OutOfReach };
        if line != Line::Clear && why.is_none_or(|w| w == Line::OutOfReach && line != Line::OutOfReach) {
            why = Some(line);
        }
        line == Line::Clear
    });
    let hold = super::vehicle_seated::out_hold(m);
    match pick {
        Some(i) => {
            super::vehicle_seated::set_out_hold(m, LEAN_HOLD);
            let at = sight[i].hips;
            let other = match first {
                Some(t) if t != at && !window_reach(t) => " (its target is out of its window's reach: the nearest in reach with a clear line out)",
                Some(t) if t != at => " (its target's line out of the window is blocked: the nearest it has one to)",
                _ => "",
            };
            match line_from_gun(m, i, sight) {
                Line::Clear if !vary::rider_fires(m, game, at, dt, &label) => {
                    pause_on(m, at);
                    say(m, Seat::Front, || ("holds its fire, out of its window: the burst gate's pause (its type's timers: 3 s on, 2 s off for the four)".to_string(),
                                            format!(", its gun on {at:.1}{}", in_hummer(m))));
                }
                Line::Clear => {
                    super::ai_fire(m, Some(at));
                    m.aim = true;
                    say(m, Seat::Front, || (format!("fires at {}{other}", whom(sight, at)), format!(", {:.1} m off{}", m.position.distance(at), in_hummer(m))));
                }
                line => {
                    hold_on(m, at);
                    say(m, Seat::Front, || (format!("leans out to fire at {}{other}, its fire held until its gun is out: {}", whom(sight, at), line.why()),
                                            format!(", its gun up at {at:.1}{}", in_hummer(m))));
                }
            }
        }
        None if hold > 0.0 && !gated(m) => {
            super::vehicle_seated::set_out_hold(m, (hold - dt).max(0.0));
            if let Some(at) = first.filter(|&t| window_reach(t)).or(was_at) {
                hold_on(m, at);
                let reason = held_by(m, why);
                say(m, Seat::Front, || (format!("holds its fire, still out of its window for up to {LEAN_HOLD} s: its line out is lost ({reason})"),
                                        format!(", its gun up at {at:.1}{}", in_hummer(m))));
            }
        }
        None => {
            super::vehicle_seated::set_out_hold(m, 0.0);
            // (its gun down at once, so it doesn't lean out: a shot fired on foot just before it boarded holds the gun up for its 0.7 s,
            // play.rs `step_player`'s `aim_hold`, which leant it out at an enemy it had no line to: #679's second run of #561's "shot at
            // in a seat")
            m.aim_hold = 0.0;
            if was_at.is_some() {
                super::ai_fire(m, None);
            }
            let gates = gated(m);
            say(m, Seat::Front, || match why {
                _ if gates => ("stays sat, its gun down: the AI's own gates hold its fire (its orders or its skill)".to_string(), String::new()),
                Some(Line::OutOfReach) => (format!("stays sat, its gun down: {}", Line::OutOfReach.why()), String::new()),
                Some(l) => (format!("stays sat, its gun down: from where its gun would be out of its window, {}", l.why()), String::new()),
                None if was_at.is_some() => ("has nothing to fire at: its gun goes down".to_string(), String::new()),
                None => ("stays sat, its gun down: no hostile it knows in sight within its gun's reach".to_string(), String::new()),
            });
        }
    }
}

/// How long (s) the AI's front passenger stays leant out of its window after its line out was last clear (`think_front`), its gun still on
/// its last aim, so a line that comes and goes (a post or a body crossing it at driving speed) doesn't bob it in and out. **The demo's
/// own**, a guess (the product owner's rule of 2026-12-11 on #679: out only for a clear shot): the gun's own hold after a shot (play.rs
/// `step_player`'s `aim_hold`, 0.7 s), so the lean and the raised gun end together.
const LEAN_HOLD: f32 = 0.7;

/// Whether the AI's own gates hold rider `m`'s fire whatever its line (`candidates`): its skill's hold (play_skills.rs `holds_fire`: a
/// stealthed Hawk's, the attack check FUN_00024f80 at 0x2507a) or its Squad Command mode's (play_orders.rs `holds_fire`: no allow_combat,
/// 0x250c5), the two play.rs `update_player` filters its target with, before and after the muzzle corridor's refusal.
fn gated(m: &Player) -> bool {
    skills::holds_fire(m) || orders::holds_fire(m)
}

/// The hostiles AI rider `m` (unit `me` of `sight`) may fire at this frame, by their places in `sight` (`think`, `think_front`): the ones
/// the AI's own pick chooses among (play_brain.rs `glance`: seen, `Sensor::scan`; contacts, `Sensor::knows`; within its gun's reach,
/// play.rs `ai_range`, as `nearest_within` has it), nearest first, but the one with its hips at `first` (the target its gates gave, or
/// the one the muzzle corridor refused it) put first. None while its skill or its orders hold its fire (`gated`).
fn candidates(m: &Player, me: usize, sight: &[Seen], first: Option<Vec3>) -> Vec<usize> {
    if gated(m) {
        return vec![];
    }
    let range = super::ai_range(m);
    let mut seen: Vec<(usize, f32)> = m.sensor.scan(m, me, sight).into_iter().filter(|&(i, d)| d < range && m.sensor.knows(sight[i].who)).collect();
    seen.sort_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(k) = first.and_then(|t| seen.iter().position(|&(i, _)| sight[i].hips == t)) {
        let target = seen.remove(k);
        seen.insert(0, target);
    }
    seen.into_iter().map(|(i, _)| i).collect()
}

/// Rider `m`'s line from its gun as it is to hostile `i` of `sight` (`think`; `think_front`'s fire): `fires` from its muzzle to the
/// hostile's hips (the world, its own hummer among it, and the bodies aboard), then the AI's own muzzle corridor to it, the contact's bit
/// (play_brain.rs `Sensor::line_clear`, renewed this frame for one it sees: the corridor from the same muzzle to its head, else its hips,
/// clear of the world and of anyone else in the way, `muzzle_line`), which `brain::fire_gate` reads of the AI's own target.
fn line_from_gun(m: &Player, i: usize, sight: &[Seen]) -> Line {
    let Some(from) = reticle::gun_muzzle(m) else { return Line::NoGun };
    match fires(from, sight[i].hips, m.who()) {
        Line::Clear if !m.sensor.line_clear(sight[i].who) => Line::Others,
        line => line,
    }
}

/// The front passenger's line out of its window to hostile `i` of `sight` (its hips; `think_front`), from where its gun would be once
/// leant out (play_vehicle_seated.rs `out_of_window`, in the hummer's frame as its seats were last placed; a kneeler, which doesn't lean,
/// from its gun as it is): `fires`'s test (the world, its own hummer among it, and the bodies aboard), then the AI's muzzle corridor's
/// third bodies (play_brain.rs `corridor`: anyone else in the way, a mate on foot). `me`: the rider's place in `sight`.
fn out_line(m: &Player, me: usize, i: usize, sight: &[Seen]) -> Line {
    let at = sight[i].hips;
    let from = if super::vehicle_seated::leans(m) {
        vehicle_ai::ride_frame().map(|f| {
            let hips = super::vehicle_seated::at_window(f.lo, f.hi, f.door_z);
            f.place.transform_point3(super::vehicle_seated::out_of_window(hips, f.place.inverse().transform_point3(at)))
        })
    } else {
        reticle::gun_muzzle(m)
    };
    let Some(from) = from else { return Line::NoGun };
    match fires(from, at, m.who()) {
        Line::Clear if !brain::corridor(from, at, me, i, sight) => Line::Others,
        line => line,
    }
}

/// Why AI rider `m` holds its fire with nothing it may fire at (`think`, `think_front`), for the log: its gates (`gated`), else `why`, the
/// line it was refused first, else nothing it may fire at in sight.
fn held_by(m: &Player, why: Option<Line>) -> &'static str {
    match why {
        _ if gated(m) => "the AI's own gates hold it (its orders or its skill)",
        Some(line) => line.why(),
        None => "no hostile it knows in sight within its gun's reach",
    }
}

/// An AI rider holding its fire with its gun up on `at` (`think`, `think_front`): turned to it, its gun raised or kept raised (play.rs
/// `hold_up`, as a blocked corridor on foot), aiming at it, not firing; a front passenger so leans out (play_vehicle_seated.rs
/// `lean_step`).
fn hold_on(m: &mut Player, at: Vec3) {
    super::ai_fire(m, None);
    super::hold_up(m);
    super::face_toward(m, at);
    (m.ai_target, m.ai_hips, m.aim, m.fire) = (Some(at), Some(at), true, false);
}

/// An AI rider in the burst gate's pause with a clear shot at `at` (`think`, `think_front`; #569, play_vary.rs `rider_fires`):
/// turned to it and aiming at it, not firing, its gun's ready timer left lowered as the gate's refusal left it
/// (`FireState::lower`, so the next window's first round waits the raise's in-time, as on foot); a front passenger stays
/// leant out, its line out still clear. **Reloaded's own**, as the riders' fire is.
fn pause_on(m: &mut Player, at: Vec3) {
    super::ai_fire(m, None);
    super::face_toward(m, at);
    (m.ai_target, m.ai_hips, m.aim, m.fire) = (Some(at), Some(at), true, false);
}

/// Who of `sight` has its hips at `at`, for the log (`think`): its `Who`, or "a hostile".
fn whom(sight: &[Seen], at: Vec3) -> String {
    sight.iter().find(|s| s.hips == at).map_or("a hostile".to_string(), |s| format!("{:?}", s.who))
}

/// For the log (`think`): where rider `m`'s muzzle is in the hummer's own frame as its seats were last placed (play_vehicle_ai.rs
/// `ride_frame`), +x the passenger's side: the front passenger's is out past the cab's side (x 1.38) once it has leant out. Empty with
/// no muzzle or no ride.
fn in_hummer(m: &Player) -> String {
    reticle::gun_muzzle(m).zip(vehicle_ai::ride_frame())
        .map_or(String::new(), |(g, f)| format!(", its muzzle at {:.2} in the hummer", f.place.inverse().transform_point3(g)))
}

/// How a rider's line of fire to a point came out (`fires`, `line_from_gun`, `out_line`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// clear: it may fire
    Clear,
    /// it meets the hummer it rides first (`meets_own`: its cab, its hull)
    Own,
    /// it meets the rest of the world on the way (the ground, a wall, a placed object)
    World,
    /// it passes another body in the hummer (`crosses_aboard`)
    Aboard,
    /// it passes someone else in the way, outside the hummer: the AI's muzzle corridor's third bodies (play_brain.rs `corridor`; from its
    /// gun as it is, the contact's bit, `line_from_gun`; from where the front passenger's gun would be once out, `out_line`)
    Others,
    /// out of the front passenger's reach (`LEAN_ARC`)
    OutOfReach,
    /// no gun in hand, or no pose to take its muzzle from yet
    NoGun,
}

impl Line {
    /// Why a rider holds its fire, for the log.
    fn why(self) -> &'static str {
        match self {
            Line::Clear => "its line is clear",
            Line::Own => "the line from its gun meets the hummer it rides",
            Line::World => "the line from its gun meets the world (the ground, a wall or an object)",
            Line::Aboard => "the line from its gun passes another body in the hummer",
            Line::Others => "the line from its gun passes someone else in the way",
            Line::OutOfReach => "out of the front passenger's window's reach",
            Line::NoGun => "no gun in hand to fire",
        }
    }
}

/// Whether a rider `shooter` may fire along the line from its gun's muzzle `from` to `to` (see the module notes): the world's sight line
/// (play_roller.rs `clear`: the terrain and the placed objects' collision, the hummer it rides among them; blocked, the log says whether
/// its own hummer is what the line meets first, `meets_own`) and the other bodies in the hummer (`crosses_aboard`).
fn fires(from: Vec3, to: Vec3, shooter: Who) -> Line {
    if !super::roller::clear(from, to) {
        if meets_own(from, to) { Line::Own } else { Line::World }
    } else if crosses_aboard(from, to, shooter).is_some() {
        Line::Aboard
    } else {
        Line::Clear
    }
}

/// Whether the line from `from` to `to` meets the ride's own hummer before anything else (`Arena::ray_shot`'s first hit is one of its
/// objects, play_vehicle_ai.rs `ride_objects`): what `gate` and `holds_shot` keep a rider's fire off. False on the flat test floor.
fn meets_own(from: Vec3, to: Vec3) -> bool {
    let own = vehicle_ai::ride_objects();
    let d = to - from;
    let len = d.length();
    let Some(a) = world::arena().filter(|a| !a.is_flat() && !own.is_empty() && len > 1e-4) else { return false };
    let dir = d / len;
    a.ray_shot(from, dir, len, None).is_some_and(|h| a.ray_shot_past(from, dir, len, &own).is_none_or(|t| t > h.t + 1e-3))
}

/// The first other body in the hummer (play_vehicle_ai.rs `seated`: the driver's seat and each rider's, posed) whose capsule (`BODY_RADIUS`
/// round its hips to its head) the line from `from` to `to` passes, but `shooter`'s own.
fn crosses_aboard(from: Vec3, to: Vec3, shooter: Who) -> Option<Who> {
    vehicle_ai::seated().into_iter().filter(|s| s.0 != shooter).find(|s| apart(from, to, s.2.hips, s.2.head) < BODY_RADIUS).map(|s| s.0)
}

/// The least distance between the segments `a0..a1` and `b0..b1` (the closest points of two segments, clamped to their ends).
fn apart(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> f32 {
    let (d1, d2, r) = (a1 - a0, b1 - b0, a0 - b0);
    let (a, e, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    let (s, t) = if a < 1e-9 && e < 1e-9 {
        (0.0, 0.0)
    } else if a < 1e-9 {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e < 1e-9 {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s = if denom > 1e-9 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    (a0 + d1 * s).distance(b0 + d2 * t)
}

/// Whether `at` is within the front passenger's reach out of its window (`in_arc`), seen from its place before it (play_vehicle_seated.rs
/// `at_window`, in the hummer's frame as its seats were last placed, `ride_frame`): not from the body's place, which its lean moves out and
/// up (play_vehicle_seated.rs `place`), so a target at the arc's edge came and went with the lean, the passenger's gun going up and down
/// every other frame (#679's run of #561's "shot at in a seat", an enemy Brutus on the wall top 80 degrees round). False with no frame.
fn window_reach(at: Vec3) -> bool {
    vehicle_ai::ride_frame().is_some_and(|f| {
        let window = f.place.transform_point3(super::vehicle_seated::at_window(f.lo, f.hi, f.door_z));
        in_arc(&f, window, at)
    })
}

/// Whether `to`, seen from `from` (the front passenger's place), is within `LEAN_ARC` of the passenger's side of the hummer placed as
/// `frame` (its +x), across the ground of its own frame.
fn in_arc(frame: &RideFrame, from: Vec3, to: Vec3) -> bool {
    let d = frame.place.inverse().transform_vector3(to - from);
    Vec2::new(d.x, d.z).try_normalize().is_some_and(|f| f.x >= LEAN_ARC.to_radians().cos())
}

/// The player's trigger in a passenger's seat (play.rs `update_player`, before its step; `point`, the crosshair's point last frame,
/// play_reticle.rs `Reticle::point`): held off, the gun raised all the same (its aim on, so a front passenger leans out), while the line
/// from its gun to the lock's point or the crosshair's (`LINE_SHORT` short of it) meets the hummer it rides (`meets_own`) or another body
/// in it (`crosses_aboard`), or a front passenger's is out of its window's reach (`LEAN_ARC`). Nothing for anyone not a gunner, or not
/// firing. BF_VEHICLE_LOG says as it is first held, and as it is let go.
pub(super) fn gate(p: &mut Player, point: Vec3) {
    if !gunner(p) {
        return;
    }
    let seat = vehicle_riders::riding_in(p);
    let to = p.lock_aim.unwrap_or(point);
    let blocked = match reticle::gun_muzzle(p) {
        _ if !p.fire => None,
        None => None,
        Some(from) => {
            let end = to - (to - from).normalize_or_zero() * LINE_SHORT;
            if seat == Some(Seat::Front) && !window_reach(to) {
                Some(Line::OutOfReach)
            } else if meets_own(from, end) {
                Some(Line::Own)
            } else if crosses_aboard(from, end, p.who()).is_some() {
                Some(Line::Aboard)
            } else {
                None
            }
        }
    };
    if let Some(why) = blocked {
        (p.fire, p.aim) = (false, true);
        if let Some(s) = seat {
            say(p, s, || (format!("(the player) holds the trigger: held off, {}", why.why()), String::new()));
        }
    } else if p.fire {
        if let Some(s) = seat {
            say(p, s, || ("(the player) fires".to_string(), String::new()));
        }
    }
}

/// Whether a shot from rider `p`'s gun at `origin` toward `target` is held as it leaves (play.rs `step_player`, each gun's shot): its line
/// meets the hummer it rides (`meets_own`) or another body in it (`crosses_aboard`), as a burst's next round can after the aim's check
/// (`think`, `gate`) let its first go. None held for anyone not in a passenger's seat.
pub(super) fn holds_shot(p: &Player, origin: Vec3, target: Vec3) -> bool {
    if !vehicle_riders::in_ride(p) {
        return false;
    }
    let held = meets_own(origin, target) || crosses_aboard(origin, target, p.who()).is_some();
    if held && log_on() {
        println!("t {:.2}: {}'s shot from {origin:.2} is held: its line meets the hummer or a body in it (#679)", p.sim_time, unit_name(p));
    }
    held
}

/// The placed objects a shot from rider `p` passes (play.rs `step_player`'s `past`): the hummer it rides and its cargo (`ride_past`), so
/// one that grazes the hull's edge from a line `holds_shot` let go goes on; None for anyone not in a passenger's seat.
pub(super) fn past(p: &Player) -> Option<Vec<u32>> {
    Some(ride_past(p)).filter(|o| !o.is_empty())
}

/// Where the follow camera of the player in the front passenger's seat pivots (play_camera.rs `wanted_pivot`): over the cab's roof on the
/// passenger's side (`PIVOT_OUT`, `PIVOT_OVER`, in the hummer's frame as its seats were last placed, play_vehicle_ai.rs `ride_frame`), so
/// the view looks over the roof and at the body leaning out of its window. None for anyone else: a bed rider's view pivots over its own
/// head, which is over the cab's roof already.
pub(super) fn pivot(p: &Player) -> Option<Vec3> {
    if vehicle_riders::riding_in(p) != Some(Seat::Front) || !own_view(p) {
        return None;
    }
    let f = vehicle_ai::ride_frame()?;
    let at = super::vehicle_seated::at_window(f.lo, f.hi, f.door_z);
    Some(f.place.transform_point3(Vec3::new(at.x + PIVOT_OUT, f.hi.y + PIVOT_OVER, at.z)))
}

/// The gunner's controls (play.rs `read_input`, while its seat cuts the rest, play_script.rs `blocks_input`): the mouse's look (as on foot,
/// the pitch held to `camera::pitch_limits`, AIMING's invert), the right button's aim (or the scope's levels with a gun that has them),
/// BF_TEST_AIM, the left button's fire (not the click that captures the mouse), Q's weapon switch and R's reload. No move, sprint, jump,
/// dodge, crouch, item or use: `script::held_step` left them off. `captured`: the mouse's capture before this frame and now (play.rs
/// `mouse_capture`); `test_px`, BF_TEST_PAUSE's look (play_pause_menu.rs `TestLook`).
#[allow(clippy::too_many_arguments)]
pub(super) fn read(player: &mut Player, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, motion: &AccumulatedMouseMotion,
                   (was_captured, captured): (bool, bool), settings: &Settings, test_px: f32, tools: &testtools::Tools) {
    let turn = settings.mouse_turn();
    let zoom = player.zoom.max(1.0);
    let look = if captured { motion.delta * turn / zoom } else { Vec2::ZERO } + Vec2::new(0.0, test_px * turn / zoom);
    let zoomable = super::scope_levels(player) > 0;
    let scope_pressed = zoomable && captured && tools.freecam.is_none() && mouse.just_pressed(MouseButton::Right);
    player.aim = (!zoomable && mouse.pressed(MouseButton::Right)) || std::env::var("BF_TEST_AIM").is_ok();
    super::scope_input(player, scope_pressed);
    player.fire = was_captured && mouse.pressed(MouseButton::Left);
    player.switch_pressed = keys.just_pressed(KeyCode::KeyQ);
    player.reload_pressed = keys.just_pressed(KeyCode::KeyR);
    player.cam_yaw -= look.x;
    let (down, up) = camera::pitch_limits(player);
    player.cam_pitch = pause_menu::pitched(player.cam_pitch, look.y, pause_menu::AimInvert(settings.profile.aim_invert)).clamp(down, up);
}

/// Whether BF_VEHICLE_LOG is on.
fn log_on() -> bool {
    std::env::var("BF_VEHICLE_LOG").is_ok()
}

/// BF_VEHICLE_LOG's line for rider `m` in `seat`, at its clock: what `line` gives, its what then its more (a distance, a point), made only
/// with the log on and printed when the what differs from the last it said (`SAID`), so a target's distance changing as it moves prints
/// nothing new.
fn say(m: &Player, seat: Seat, line: impl FnOnce() -> (String, String)) {
    if !log_on() {
        return;
    }
    let (what, more) = line();
    let who = m.who();
    let Ok(mut said) = SAID.lock() else { return };
    match said.iter_mut().find(|s| s.0 == who) {
        Some(s) if s.1 == what => return,
        Some(s) => s.1.clone_from(&what),
        None => said.push((who, what.clone())),
    }
    println!("t {:.2}: {} in the {} seat {what}{more} (#679)", m.sim_time, unit_name(m), seat.name());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The segments' distance: crossing ones meet (0), parallel ones keep their gap, and a segment's end is where it stops.
    #[test]
    fn segments_apart() {
        let x = |a: f32| Vec3::new(a, 0.0, 0.0);
        assert!(apart(x(-1.0), x(1.0), Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)) < 1e-6, "crossing");
        assert!((apart(x(-1.0), x(1.0), Vec3::new(-1.0, 0.5, 0.0), Vec3::new(1.0, 0.5, 0.0)) - 0.5).abs() < 1e-6, "parallel");
        assert!((apart(x(-1.0), x(1.0), Vec3::new(3.0, -1.0, 0.0), Vec3::new(3.0, 1.0, 0.0)) - 2.0).abs() < 1e-6, "past the end");
        assert!((apart(x(0.0), x(0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 2.0, 0.0)) - 1.0).abs() < 1e-6, "a point");
    }

    /// The front passenger's reach (`LEAN_ARC`, 80 degrees of the hummer's +x): straight out of its window, toward the front and the back
    /// within it; not straight ahead, behind or across the cab. The hummer turned a quarter (its +x along the world's -z) turns the arc
    /// with it.
    #[test]
    fn the_front_passenger_fires_out_of_its_window() {
        let frame = |yaw: f32| RideFrame { place: Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), Vec3::new(20.0, 17.0, -23.0)),
                                           lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97), door_z: -0.42 };
        let f = frame(0.0);
        let at = Vec3::new(20.0, 17.0, -23.0);
        let toward = |deg: f32| at + Vec3::new(deg.to_radians().cos(), 0.0, -deg.to_radians().sin()) * 10.0;
        for deg in [0.0, 45.0, -45.0, 79.0, -79.0] {
            assert!(in_arc(&f, at, toward(deg)), "{deg} degrees from its side");
        }
        for deg in [81.0, -81.0, 90.0, 180.0, -120.0] {
            assert!(!in_arc(&f, at, toward(deg)), "{deg} degrees from its side");
        }
        let turned = frame(std::f32::consts::FRAC_PI_2);
        assert!(in_arc(&turned, at, at + Vec3::new(0.0, 0.0, -10.0)) && !in_arc(&turned, at, at + Vec3::new(10.0, 0.0, 0.0)));
    }
}
