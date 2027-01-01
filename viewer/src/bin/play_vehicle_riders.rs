//! Vehicles 9 (#561, under the vehicles epic #552): the squad mates ride along in the hummer. When the player gets in, the mates near
//! it get in too, up to its three other seats; they ride in their seats while he drives, are seen and shot at there, and get out with
//! him. A hand-over (the d-pad) to a rider puts the player in that seat; an order to Move To gets that rider out.
//!
//! **What the real game does: nothing like it.** Its AI never rides anything (todo/vehicles-research/leads.md §2.5; code-map/ai.md):
//! the lift goals GOAL_VATOR_CALL (83), GOAL_TK_RIDE (84) and GOAL_PATH_TO_LIFT (85) are stubs (their records filled by FUN_00012b40 at
//! 0x14c95-0x14d7c, their names in the table at 0x3bcf98-0x3bcfb0, their start and end 0x2d5e40 and their update 0x280cb0 returning
//! at once, slots 0x508-0x534 of the goal holder's vtable 0x3a47b8), no personality entry draws them, EVT_RIDER_DEST (60, its name at
//! 0x3bde6c) has no entry, the lift reticule actions (RCT_ 4, 5, 6 and 11 of the table at 0x3bebc4) and the elevator trigger class
//! (vtable 0x395f68) are never used. Its one rule for a character on something that moves is the platform carry (FUN_0011caa0 at
//! 0x11da43-0x11daeb: moved with it in x and z, play.rs's carry), which a seat is more than. The hummer has no seat points either (its
//! four hardpoints 1.24 m up are 0.32 m apart: leads.md §1.2). Nothing can show it in footage.
//!
//! **So every rule here is the demo's own, invented** (the product owner's decisions of 2026-12-10 on the ticket, and the rest the
//! simplest that fits the follow, the hand-over and the Squad Command menu; viewer/docs/squad/riding.md has the same list):
//!  - **The seats** (`Seat`): the driver front left (#558's seat, play_vehicle_ai.rs `seat_points`: the body parked beside the hummer,
//!    play_vehicles.rs `parks`, its model drawn at the wheel since #984, `seat`), one passenger front right in the cab (the driver's seat
//!    mirrored), both on the seats the cab has since #984, and two in the back, on the bed's side boxes over the wheel wells, facing each
//!    other (#668: on the bed's floor before). Four, the whole squad. Where each is: `seat_points`. The transport's four cabin chairs are
//!    seats too (#973, `Seat::Chair`): the squad's mates near the transport board them when the player climbs in (play_chopper_board.rs
//!    `board_chairs`), `chair_seats` keeps them on them where the transport is while he flies it, and puts a sitter out through
//!    `out_of_turn` on the reasons a hummer's rider gets out for, bar the car's: dead, out of the world, a script's hold or walk, or
//!    ordered to MOVE_OUT.
//!  - **Who boards** (`board`), at the moment the player gets in (play_vehicles.rs `enter`: the prompt's hold or the hook): the squad's
//!    mates first, then for each seat still free and each of the mates who is dead a friendly NPC. Each one alive and in the world,
//!    not held by a script, a scripted walk or a test hook, not frozen or in the air, within `BOARD_RANGE` across the ground of the
//!    hull's nearest point with its hips within the use prompt's `HEIGHT` of the door's height, and a clear line from the door's point
//!    to it (`Vehicle::sees`, the prompt's own line). A mate (one of the squad's own members, not a level character that joined it)
//!    boards only in FOLLOW or WINGMAN (Cover Me, Fire At Will): Stand Ground and Move To keep it where its order puts it. A friendly
//!    NPC is a character on the driver's team that isn't one of the squad's own: a test map NPC, a level character, one that joined
//!    the squad. Nearest first (by slot order on a tie): the front passenger's seat, then the back left, then the back right.
//!    **Since #678 the mates left out come afterwards** (play_vehicle_boarding.rs): while the hummer is stopped or crawling, a mate in
//!    FOLLOW or WINGMAN who isn't aboard runs to a door with a free seat on its side, the nearer of two, round the hull for its last
//!    12 m, and gets in there, into that seat (across the bed only where the seat's own door has no spot to stand at).
//!  - **How they get in**: at once, in that frame, as the driver does (no walk to the door, no fade). A mate that came to a door gets in
//!    the same way (`get_in`) once it is within a metre of the door's spot.
//!  - **Inside** (`seat`): placed at their seat every frame after the drive (`driving::pose_wheels`), their place the seat's hips
//!    (`body_feet`, so a shot aimed at the seat strikes the body there), and **drawn there sitting** since #668 (play_vehicle_seated.rs:
//!    the cab's passenger on its seat facing the front, the bed's two on its side boxes facing each other, a Shrike kneeling on the bed's
//!    floor, each model turned with the whole hummer), under any camera; the hunter lord, the hounds and the Shadoon ride hidden, as
//!    everyone did before #668 (standing, the pelvis at the seat's hips, hidden under a cutscene's camera too, unlike such a driver's body,
//!    which stands beside the hummer: `vehicles::hidden`). Their AI runs no goal that moves them (play.rs `update_player`: no move, no
//!    dodge; the follow let go, its route dropped and its cover point given up: `follow::let_go`; one drawn in its seat fires from it
//!    since #679, play_vehicle_gunners.rs `think`), they meet nobody
//!    (play.rs `collide`), stand on no floor, are run over by no hummer and dive or step out of the way of none (play_vehicle_impacts.rs,
//!    play_vehicle_ai.rs `reacts`).
//!  - **They heal in their seats** (the product owner's decision, 2026-12-11): #329's heal runs for a rider, and for the AI driver at
//!    the wheel, as on foot (play_heal.rs `frame`, called before the seat's hold in `update_player`: the low-health poll, the mode's
//!    heal goal, the medkit's use from the squad's store), so one under half its health uses a medkit where it sits, its clip played on
//!    its body (drawn sat there since #668: the use clip's arms over the seated legs; hidden before, and for the hunter lord, the hounds
//!    and the Shadoon), its sound and its "healed" line heard. Only the used medkit isn't dropped (play_pickups.rs `let_go`): it would
//!    fall into the hull, or beside it from the driver's parked body, and lie on where the hummer drives off.
//!  - **Not safe from fire** (the product owner's call; nor is the driver since 2027-01-01, play_vehicles.rs `met`): the AI sees each one at
//!    its seat as it sees the driver (play_vehicle_ai.rs `seat_of`, play.rs `sight_list`), and its rays to it pass the hummer and its cargo, and
//!    so do its shots aimed at it (an instant ray, play.rs `step_player`, and a bolt's sweeps, play_bolts.rs), so they
//!    meet the rider's body there (play.rs `ray_body`). Blasts, gas and liquids reach it where it sits, as anyone where it stands. It
//!    leaves no blood decal and no death splash there (play_fx.rs `spawn_fx`): they would hang where the hummer had been.
//!  - **The hand-over to a rider** (play.rs `squad_control`): the ride goes on, the player in that seat; the view stays the chase camera
//!    (play_vehicle_camera.rs) and the controls off but for A and the d-pad (play_script.rs `blocks_input`) for one riding hidden; since
//!    #679 one drawn in its seat aims and fires under its own follow camera (play_vehicle_gunners.rs `gunner`, `read`); the character
//!    left behind stays where it was: the driver at the wheel (parked beside the hummer), a rider in its seat. Only the driver's seat
//!    drives: with the driver no player's, his AI holds the hummer stopped (`ai_driver_controls`, the handbrake), **#665's hook** for an
//!    AI that drives; nor does the horn sound (play_vehicle_horn.rs). A hand-over to a character on foot ends the ride for everyone
//!    (play_vehicles.rs `End::Body`).
//!  - **Getting out** (`all_out`, from play_vehicles.rs `control` as the ride ends): A or the leave hook from any seat, a hand-over to
//!    someone on foot, the hummer's death or its leaving the world, the controlled character's death: everyone in a seat comes out with
//!    the player, at the door spots `Vehicle::exit_among` gives (the driver's side first), each passing over the spots the others take
//!    up (`takes_up`: the living where they stand, the dead where they lie; and the spot the driver's body was last parked on,
//!    `taken`), beyond the wreck's reach for a destroyed hummer (`Vehicle::exit_wrecked`), and where no spot has ground where the
//!    driver's body stands, beside the hummer. The driver's own body stays where it stands, beside the hummer, when the player isn't
//!    the driver. A body out of a seat has its root placed at the door and is drawn again in the same frame (`get_out`).
//!  - **Orders** (`seat`): a rider whose mode becomes MOVE_OUT (the menu's Move To, BF_TEST_ORDER) gets out at once and goes. Any other
//!    order is kept and acts once it is out. A Move To to the AI driver is kept too (**#665**: an AI driver would drive there).
//!  - **The hummer's death** (play_vehicle_wreck.rs): the riders are put out beyond the wreck's reach as the player is, and are not spared
//!    its blast (25 EXPLOSION a second for 1 s within 8 m): only the driver is, the one thing he still is spared (play_vehicle_wreck.rs).
//!  - **A rider dead in its seat** gets out as a body: set down at a door spot, where its ragdoll falls (play.rs builds none in a seat,
//!    and puts the body's root where it builds one). The controlled character dead in a passenger's seat the same (play_vehicles.rs
//!    `leave`), its death camera made again at the door (play_camera.rs `dead_moved`), and the ride ends for everyone.
//!    So does one a script takes hold of or walks, or that leaves the world; **it isn't put back in its seat** when the cutscene lets it
//!    go (the product owner accepts it): it follows on foot, and since #678 comes back to a door and gets in again while the hummer is
//!    stopped or crawling, as any mate left out does (play_vehicle_boarding.rs).
//!  - **A flooded hummer** (#650): the riders take the liquid as anyone in it does, and get out by the same passes as the player
//!    (`Vehicle::exit_among`'s last one for a flooded hummer), or where the driver's body stands.
//!  - **A tilted or overturned hummer** (#635): the riders get out by the player's search, so at its spots laid out level with the world
//!    and, where neither door has one, round the hummer. Righting it (Y) is the driver's (play_vehicles.rs `parks`: play_driving.rs
//!    `drive`, play_vehicles.rs `control`): with the player in a passenger's seat the line isn't shown and Y does nothing. The riders
//!    keep their seats through the turn: the landing's guard passes everyone aboard (play_vehicle_righting.rs `clear_the_landing`),
//!    who sit inside the hull's box and would each be taken for stood on.
//!  - **Overturned** (#668, the product owner's): once the hummer leans 80 degrees or more from upright (on its side, its roof or its
//!    nose: play_vehicle_seated.rs `overturned`), every rider is **thrown out** (`seat`): set down at its door spot as above and limp
//!    there for a while, then up (play_vehicle_seated.rs `throw`). The controlled character thrown out of a passenger's seat ends the ride
//!    (play_vehicles.rs `End::Body`). Nobody boards an overturned hummer (`board`). So a righting (offered from 45 degrees) turns riders
//!    only from a tilt short of 80.
//!  - **Over the edge** (#662 on #674, a map made with CREATE LEVEL, the demo's own as the edge is): a hummer gone over the edge
//!    (play_editor_edge.rs `gone_over`) takes its riders down with it. Each dies in its seat DEATH_DEPTH under the floor, as anyone gone
//!    over the edge (`seat`, `fell_to_death`), and one that gets out there for any reason, dead or alive (the player's death at the
//!    wheel ends the ride for everyone), comes out beside its seat in the air (`in_the_air`), not where the driver's body stands: no door
//!    spot has ground, and the driver's body goes down with the hummer too (play_vehicles.rs `ride_along`). A dead one's body goes on at
//!    the hummer's speed at its seat; a living one falls from there and dies as anyone does (#692: play_editor_edge.rs `let_go` sets
//!    one on its feet falling where it got out, its death line the floor's; the same into a hole in the map editor's ground).
//!
//! **Where it runs.** The boarding and the getting out are called from play_vehicles.rs `control` (the start and the end of a ride, in
//! the ride's schedule `VehicleUpdate`), so the wreck's systems after it find the riders out; the seats are kept by `seat`, after the
//! drive and before the impacts and the AI's look (`vehicle_impacts::run_over`, `vehicle_ai::watch`), and `seat` first runs #678's
//! frame (play_vehicle_boarding.rs `frame`: the mates on their way, and those at a door getting in). Who rides where is a static
//! (`RIDERS`), as play_vehicles.rs keeps `PARKED`, so the `Update` chain reads it without this module's resource.
//!
//! **Hooks.** None of its own: BF_TEST_VEHICLE_ENTER, BF_TEST_DRIVE, BF_TEST_VEHICLE_LEAVE, BF_TEST_COMMAND (a tap: the hand-over; the
//! menu's Move To; BF_TEST_SELECT is cut aboard), BF_TEST_ORDER (an order; `all,guard` keeps every mate out), BF_TEST_VEHICLE_DAMAGE (the
//! hummer's death), BF_TEST_VEHICLE_ROLL (an overturn, #668), BF_TEST_NPC (a friend or an enemy) and BF_TEST_KILL (a dead mate).
//! BF_VEHICLE_LOG logs who boards and who stays out and why (and how each is drawn, #668), who gets out, where and why, and the seats
//! the AI sees, and #678's lines (who runs to which door, gets in there or gives up: play_vehicle_boarding.rs); BF_FOLLOW_LOG the follow
//! let go and started again. docs/play/vehicles.md, "Vehicles 9" and "The riders sit in the hummer (#668)", has the recipes.

use std::sync::Mutex;

use super::driving::Controls;
use super::ship_kit::Model;
use super::vehicles::{End, Vehicle, VehicleControl};
use super::weapon_pickups::HEIGHT;
use super::*;
use brain::Mode;

/// How far from the hummer's hull (m, across the ground, from the hull's nearest point: `Vehicle::approach`) a mate or a friendly NPC
/// boards when the player gets in. **The demo's own**: FOLLOW's hold distance d0 (11.2 m, play_follow.rs `FOLLOW_D`), within which the
/// follow keeps a member standing near its leader, rounded up, so a mate the follow holds near the player at the door boards, and one
/// still running after him from farther doesn't (since #678 that one runs to a door and gets in there: play_vehicle_boarding.rs).
pub(super) const BOARD_RANGE: f32 = 12.0;

/// A seat in the hummer, a chopper pilot's, one of the transport's cabin chairs, or one of a large ship's. **The product owner's layout**
/// (#561, 2026-12-10): the driver front left, one passenger front right in the cab (it has two doors), two in the back; a chopper's pilot alone
/// in his (#985); the transport's four cabin chairs (#973), its squad's passengers, boarded and kept by play_chopper_board.rs (`board_chairs`,
/// `chair_seats`), not by the hummer's `seat` loop, which leaves them to it; and every chair of the Atlas and the Phoenix (#982, #983), each
/// taken and left on its own, with no ride (play_ship_seats.rs). Where each is: play_vehicle_ai.rs `seat_points`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Seat {
    /// the driver's, front left (#554's guess of left-hand drive): the body parked in the ride sits here as the AI sees it
    Driver,
    /// the front passenger's, front right
    Front,
    /// the back's left one, on the bed's left side box, facing the right one (#668; on the bed's floor before)
    BackLeft,
    /// the back's right one, on the right side box
    BackRight,
    /// the chopper pilot's, on its middle line under the canopy (#985, play_cockpit_design.rs): the body parked in its ride is drawn here
    /// (play_cockpit.rs), and nobody sees it there
    Pilot,
    /// one of the transport's four cabin chairs (#973, play_chopper_board.rs `CHAIRS`, the index its place there): its squad's passengers,
    /// drawn sitting on them while the player flies it (`play_chopper_board.rs` `board_chairs`, `chair_seats`), put out through
    /// `out_of_turn`
    Chair(usize),
    /// one of the seats of the Atlas or the Phoenix, by its place in its ship's list (play_ship_kit.rs `Model::seats`), the pilot's first. Who
    /// sits in one isn't in `RIDERS`: play_ship_seats.rs keeps them, the one who flies among them
    Ship(Model, usize),
}

impl Seat {
    /// The riders' seats in the order they are filled (`board`): the cab's first, then the back's, left before right.
    pub(super) const PASSENGERS: [Seat; 3] = [Seat::Front, Seat::BackLeft, Seat::BackRight];

    /// Its name for the logs.
    pub(super) fn name(self) -> &'static str {
        match self {
            Seat::Driver => "driver's",
            Seat::Front => "front passenger's",
            Seat::BackLeft => "back left",
            Seat::BackRight => "back right",
            Seat::Pilot => "pilot's",
            Seat::Chair(_) => "cabin",
            Seat::Ship(model, i) => model.seats().get(i).map_or("ship's", |s| s.name),
        }
    }
}

/// Who rides in the player's hummer and where, but the driver (play_vehicles.rs `PARKED`): set by `board` at a ride's start, kept by
/// `seat`, cleared by `all_out` at its end and by `forget` at the map's. Read by play.rs (the squad's AI held, `collide` and the floor
/// left out, no ragdoll built in a seat, the sight list), play_vehicle_ai.rs (the seats the AI sees), play_script.rs (the controls off),
/// play_vehicles.rs (the ride goes on for a hand-over to a rider) and the rest that ask `aboard`.
static RIDERS: Mutex<Vec<(Who, Seat)>> = Mutex::new(Vec::new());

/// The riders and their seats (`RIDERS`), in the order they boarded.
pub(super) fn riders() -> Vec<(Who, Seat)> {
    RIDERS.lock().map(|r| r.clone()).unwrap_or_default()
}

/// The riders set.
fn set_riders(list: Vec<(Who, Seat)>) {
    if let Ok(mut r) = RIDERS.lock() {
        if *r != list {
            *r = list;
        }
    }
}

/// `who` added to the riders, in `seat` (`RIDERS`, at the end: the order they boarded): a mate that got in at a door after the ride
/// started (#678, play_vehicle_boarding.rs).
pub(super) fn add_rider(who: Who, seat: Seat) {
    if let Ok(mut r) = RIDERS.lock() {
        r.push((who, seat));
    }
}

/// The passengers' seats no one rides in (`RIDERS`), in the order they are filled (`Seat::PASSENGERS`): what a mate coming to a door
/// chooses from, the first of them on the door's side (#678, play_vehicle_boarding.rs `pick`).
pub(super) fn free_seats() -> Vec<Seat> {
    seats_left(&riders())
}

/// The passengers' seats that `list` (who rides where) leaves free, in `Seat::PASSENGERS`' order.
fn seats_left(list: &[(Who, Seat)]) -> Vec<Seat> {
    Seat::PASSENGERS.into_iter().filter(|s| !list.iter().any(|(_, t)| t == s)).collect()
}

/// Whether `p` rides in a passenger's seat of the player's hummer or transport (`RIDERS`): what goes by the ride asks it, its start and end,
/// the riders' fire. Not the driver, who is `vehicles::parks`, nor one who sits in a ship (`rides` is both).
pub(super) fn in_ride(p: &Player) -> bool {
    RIDERS.lock().is_ok_and(|r| r.iter().any(|(w, _)| *w == p.who()))
}

/// Whether `p` sits in a passenger's seat: of the player's hummer or transport (`in_ride`), or of a large ship (play_ship_seats.rs `sits`),
/// where whoever sits at the controls and isn't the player's counts as one too. Such a one stands on no floor, meets nobody and is placed by
/// its seat.
pub fn rides(p: &Player) -> bool {
    in_ride(p) || super::ship_seats::sits(p)
}

/// The passenger's seat `p` rides in (`rides`), if it rides: what its step draws it in (#668, play_vehicle_seated.rs `before_step`).
pub(super) fn riding_in(p: &Player) -> Option<Seat> {
    let who = p.who();
    let ride = RIDERS.lock().ok().and_then(|r| r.iter().find(|(w, _)| *w == who).map(|&(_, s)| s));
    ride.or_else(|| super::ship_seats::seat_of(p))
}

/// The seat `p` has in the player's vehicle or in a ship: a passenger's (`riding_in`), or for the body parked in it (play_vehicles.rs
/// `drives`, `flies`) the driver's, who is drawn at the wheel (#984), or in a chopper the pilot's, who is at its sticks (#985); and the one's
/// who flies the Atlas or the Phoenix (play_ship_seats.rs `flies`). What its step draws it in (play_vehicle_seated.rs `before_step`).
pub(super) fn in_seat(p: &Player) -> Option<Seat> {
    riding_in(p).or_else(|| super::vehicles::drives(p).then_some(Seat::Driver)).or_else(|| super::vehicles::flies(p).then_some(Seat::Pilot))
        .or_else(|| super::ship_seats::flies(p).map(|model| Seat::Ship(model, 0)))
}

/// Whether `p` is in the player's hummer or in a seat of a ship at all: its driver or pilot (`vehicles::parks`) or a rider (`rides`). What
/// cuts a body's controls, hides its crosshair and item box, and hands the view to the ride's camera, whichever seat the player is in.
pub fn aboard(p: &Player) -> bool {
    super::vehicles::parks(p) || rides(p)
}

/// Leaving the map (play_vehicles.rs `leave_map`): no one rides into the next one or sits in a ship of it (play_ship_seats.rs `forget`), the
/// riders' fire log starts afresh (play_vehicle_gunners.rs `forget`), and no one is on its way to a door (#678, play_vehicle_boarding.rs
/// `forget`).
pub(super) fn forget() {
    set_riders(vec![]);
    super::ship_seats::forget();
    super::vehicle_gunners::forget();
    super::vehicle_boarding::forget();
}

/// What the AI at the wheel asks of the hummer while the player rides in another seat (play_driving.rs `drive`): **#665's hook** for
/// an AI that drives (toward the objective's destination, round the enemy or over it, to a Move To point). Until then it holds the
/// hummer stopped: nobody pushing, the handbrake (`Controls::default`, play_driving.rs `pedal`'s "no driver"), the wheels straight.
pub(super) fn ai_driver_controls(_v: &Vehicle) -> Controls {
    Controls::default()
}

/// Whether `m` may get into a hummer this frame, whoever it is: alive and in the world, not held by a script, a scripted walk or a test
/// hook, not the map editor's stand-in, not frozen, not in the air, not using something (a special use's clip, `Player::special`: the
/// player's own take-over refuses the same, play_vehicles.rs `enter`), not in a seat already, and not down or getting up, thrown out of
/// a hummer (#668, play_vehicle_seated.rs `Thrown`). Asked at a ride's start (`board`) and of a mate at a door (#678,
/// play_vehicle_boarding.rs).
pub(super) fn free(m: &Player) -> bool {
    !m.dead && !m.absent && !m.held && m.script_walk.is_empty() && !m.test_hold && !m.stand_in && !m.enemy.frozen && !m.action.airborne()
        && m.special.is_none() && !aboard(m) && m.thrown_out.is_none()
}

/// Why a character that isn't `free` stays out, for the log (`board`).
const NOT_FREE: &str = "held, frozen, in the air, using something or thrown out of a hummer";

/// Whether `m` is one of the squad's own members (the four, or on the test map whatever stands in their slots), not a level character
/// that joined it (`Player::joined`, which boards as a friendly NPC does) nor an NPC. Only these come to a door once the ride has
/// started (#678, play_vehicle_boarding.rs).
pub(super) fn mate(m: &Player) -> bool {
    m.in_squad() && !m.joined
}

/// Why a character near the hummer at `place` stays out (`board`), or None if it may board: out of `BOARD_RANGE` of the hull, its hips
/// not within `HEIGHT` of the door's, or no clear line from the door's point to it. A mate at a door asks it too before it gets in (#678,
/// play_vehicle_boarding.rs), so it gets in by the same tests.
pub(super) fn out_of_reach(v: &Vehicle, place: Mat4, m: &Player) -> Option<String> {
    let (door, across) = v.approach(place, m.position);
    if across > BOARD_RANGE {
        Some(format!("{across:.1} m from the hull (they board within {BOARD_RANGE} m)"))
    } else if (door.y - m.position.y).abs() > HEIGHT {
        Some(format!("{across:.1} m from the hull but {:.1} m over or under the door (within {HEIGHT} m)", (door.y - m.position.y).abs()))
    } else if !v.sees(m.position) {
        Some(format!("{across:.1} m from the hull, no clear line from the door"))
    } else {
        None
    }
}

/// The mates and friendly NPCs who get into hummer `v` with the player, the driver `driver` (play_vehicles.rs `enter`, the ride's first
/// frame; see the module notes): into the front passenger's seat, then the back's, nearest first; then a friendly NPC for each seat
/// still free and each of the squad's mates who is dead. Each is placed in its seat at once, hidden for that frame (its step ran before
/// the boarding: drawn seated from the next, play_vehicle_seated.rs, and `seat` keeps it there), and the list set (`RIDERS`). Nobody
/// boards a hummer that lies overturned (#668: its riders would be thrown out at once). BF_VEHICLE_LOG says who boards, how it is drawn
/// and who stays out, and why: each of the squad's mates, and the friendly NPCs when a dead mate leaves a seat to them.
pub(super) fn board(v: &Vehicle, driver: &Player, squad: &mut Squad, bodies: &mut Query<&mut Visibility>, log: bool) {
    let place = v.place();
    let now = driver.sim_time;
    let name = super::vehicles::name_of(v.name);
    // (#668: nobody boards a hummer on its side or its roof, whose riders are thrown out, play_vehicle_seated.rs `overturned`; the player
    // may get in to right it, #635)
    if super::vehicle_seated::overturned(place) {
        if log {
            println!("t {now:.2}: nobody boards {name} with the player: it lies on its side or its roof, and its riders would be thrown out (#668)");
        }
        set_riders(vec![]);
        return;
    }
    let near = |m: &Player| v.approach(place, m.position).1;
    // the mates who may: in a follow mode, free, in reach
    let mut mates: Vec<(f32, usize)> = vec![];
    for (i, m) in squad.0.iter().enumerate().filter(|(_, m)| mate(m) && m.who() != driver.who()) {
        let why = if m.dead { Some("dead".to_string()) }
            else if m.absent { Some("not in the world yet".to_string()) }
            else if !matches!(m.command.mode, Mode::Follow | Mode::Wingman) { Some(format!("in {} (only FOLLOW and WINGMAN board)", m.command.mode.name())) }
            else if !free(m) { Some(NOT_FREE.to_string()) }
            else { out_of_reach(v, place, m) };
        match why {
            None => mates.push((near(m), i)),
            Some(why) if log => println!("t {now:.2}: {} stays out of {name}: {why}", unit_name(m)),
            Some(_) => {}
        }
    }
    let slot = |i: usize| squad_menu::SLOT_ORDER.iter().position(|&c| c == squad.0[i].character).unwrap_or(SQUAD);
    mates.sort_by(|a, b| a.0.total_cmp(&b.0).then(slot(a.1).cmp(&slot(b.1))));
    let mut seats = Seat::PASSENGERS.into_iter();
    let mut boarded: Vec<(usize, Seat, &str)> = mates.iter().zip(seats.by_ref()).map(|(&(_, i), seat)| (i, seat, "a mate")).collect();
    for &(_, i) in mates.iter().skip(boarded.len()) {
        if log {
            println!("t {now:.2}: {} stays out of {name}: no seat left", unit_name(&squad.0[i]));
        }
    }
    // the friendly NPCs, one for each seat a dead mate leaves free (the product owner's rule), nearest first
    let dead = squad.0.iter().filter(|m| mate(m) && m.dead).count();
    let left: Vec<Seat> = seats.collect();
    if dead > 0 && !left.is_empty() {
        let mut npcs: Vec<(f32, usize)> = vec![];
        for (i, m) in squad.0.iter().enumerate().filter(|(_, m)| !mate(m) && m.team == driver.team && m.who() != driver.who() && !m.dead && !m.absent) {
            match if free(m) { out_of_reach(v, place, m) } else { Some(NOT_FREE.to_string()) } {
                None => npcs.push((near(m), i)),
                Some(why) if log => println!("t {now:.2}: {} (a friendly NPC) stays out of {name}: {why}", unit_name(m)),
                Some(_) => {}
            }
        }
        npcs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        boarded.extend(npcs.iter().zip(left.into_iter().take(dead)).map(|(&(_, i), seat)| (i, seat, "a friendly NPC, for a dead mate's seat")));
    }
    let mut list = vec![];
    for (i, seat, what) in boarded {
        let m = &mut squad.0[i];
        if log {
            let points = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z);
            println!("t {now:.2}: {} ({what}) boards {name} into the {} seat, {:.1} m from the hull: at {:.2}, {}; health {:.1} of {:.1}, mode {}",
                     unit_name(m), seat.name(), near(m), body_feet(&points), super::vehicle_seated::drawn_as(m, seat), m.health, m.max_health,
                     m.command.mode.name());
        }
        get_in(m, v, place, seat, bodies);
        list.push((m.who(), seat));
    }
    set_riders(list);
}

/// Puts `m` into `seat` of hummer `v`, placed at `place`, at once (`board` at a ride's start; since #678 a mate at a door, play_vehicle_boarding.rs):
/// set at the seat (`sit`: its feet at `body_feet`, facing the hummer's front), its clips dropped so it is drawn in its seat from its
/// first seated step, the next frame's, with no blend from what it was doing (#668, play_vehicle_seated.rs `boarded`), and hidden till
/// then (its step this frame ran before the boarding). The caller puts it in the riders' list (`RIDERS`).
pub(super) fn get_in(m: &mut Player, v: &Vehicle, place: Mat4, seat: Seat, bodies: &mut Query<&mut Visibility>) {
    let heading = super::vehicles::heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    let points = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z);
    sit(m, body_feet(&points), heading);
    super::vehicle_seated::boarded(m);
    if let Some(Ok(mut vis)) = m.loaded.as_ref().map(|l| bodies.get_mut(l.root)) {
        *vis = Visibility::Hidden;
    }
}

/// Where a rider's body has its feet in a seat whose points are `points` (`board`, `seat`): its pelvis (the node, `Player::position`, 1.05 m
/// over the feet: play.rs `GROUND`) at the seat's hips, so its head comes near the seat's head (a standing body's is about 0.7 m over its
/// pelvis, the seat's 0.65 over its hips) and a shot aimed at the seat's hips or head strikes the body's hips or head (play.rs `ray_body`,
/// play_damage.rs `struck_bone`), as it would on foot. **The demo's own.** #561 had no sitting pose, so the body stood there, its legs
/// through the seat into the floor, hidden; set on the seat's floor instead (its first build), an enemy's blade aimed at the hips struck
/// the standing body's calf, x0.5 (sdm_e10, BF_COMBAT_LOG's "Bip01 L Calf 0.5 (nearest)"), so a rider took half of what a body on foot
/// takes. Since #668 this is still a sitter's place (`Player::position`, `GROUND` over these feet), while its model is drawn sat with its
/// posed pelvis on the hips (play_vehicle_seated.rs `place`), and the AI aims at the posed bones (play_vehicle_seated.rs `points`); a
/// rider drawn hidden, and every rider in the frame it boards in, stands here as before.
fn body_feet(points: &super::vehicle_ai::SeatPoints) -> Vec3 {
    points.hips + Vec3::Y * GROUND
}

/// Puts `m` in its seat with its feet at `feet`, facing `yaw` (the hummer's front): set down there as a ride's end sets a body down
/// (`testtools::teleport`: no fall, no slide, its velocities none), its camera's yaw kept (its view is the ride's while it rides).
fn sit(m: &mut Player, feet: Vec3, yaw: f32) {
    let cam_yaw = m.cam_yaw;
    super::testtools::teleport(m, feet, yaw);
    m.cam_yaw = cam_yaw;
}

/// What an AI character in a seat asks of its body this frame before its fire (play_vehicle_gunners.rs `think`, from play.rs
/// `update_player` for the driver at the wheel and every rider): nothing. Its move, its fire, its aim and target, a jump, a dodge, a dive,
/// a kneel, an item, a weapon switch or reload are all none, as a script's hold leaves a body (play_script.rs `held_step`, without the
/// script's own aim); `think` then gives a rider drawn in its seat its aim, its target and its fire (#679).
pub(super) fn still(m: &mut Player) {
    (m.jump_pressed, m.dodge_pressed, m.switch_pressed, m.reload_pressed) = (false, false, false, false);
    (m.item_use, m.next_surface, m.fire, m.aim, m.throw_held, m.sprint) = (false, false, false, false, false, false);
    (m.ai_target, m.ai_hips, m.dive_from, m.face_yaw) = (None, None, None, None);
    m.move_input = Vec2::ZERO;
    m.walk = false;
    m.crouch_wanted = false;
}

/// Where `m` takes up the ground for a body set down out of a hummer (`Vehicle::exit_among`'s `others`, play_vehicles.rs `crowded`; the
/// player's own exit asks it through play_vehicles.rs `crowd`): its hips while it lives; dead, its body where it lies, by its ragdoll's
/// root and hit parts (`Ragdoll::hit_points`: the head, the trunk and the limbs, so a spot under any of them is passed over), or where it
/// stands until its ragdoll is built (the frame it died in, or was set down at a door: `get_out`); nothing for one out of the world or
/// vaporised, which leave no body. **The demo's own** (#561's review: with the dead left out, a rider dead in its seat was put out at
/// the driver's door and the player, or the next rider, was then set down on its body). One lying limp, thrown out of a hummer that
/// rolled over (#668, play_vehicle_seated.rs), takes up where it lies as the dead do.
pub(super) fn takes_up(m: &Player) -> Vec<Vec3> {
    if m.absent || (m.dead && m.vaporised) {
        return vec![];
    }
    let limp = super::vehicle_seated::ragdoll(m).filter(|_| super::vehicle_seated::lying(m));
    match m.ragdoll.as_ref().filter(|_| m.dead).or(limp) {
        Some(r) => std::iter::once(r.root()).chain(r.hit_points()).collect(),
        None => vec![m.position],
    }
}

/// The driver's parked spot (its feet, play_vehicles.rs `Session::parked`) as one of `Vehicle::exit_among`'s `others` (hips, `GROUND`
/// over the feet): the spot his hidden body was last put on beside the hummer (play_vehicles.rs `ride_along`) counts as taken as well as
/// where he stands. He may have been taken off it since (play.rs `out_of_rocks`: on sdm_e10's bank at (34, 57) the one door spot with
/// ground is a rock's top, and BF_INSIDE_LOG has the body put on it "taken out of a rock from [33.99, 57.05] to [34.55, 57.61]" in every
/// frame the hummer moves), and another body set down there is taken off it the same way, onto him (#561's review: the player, out of a
/// passenger's seat, landed on the AI driver, who then walked his Move To through him). **The demo's own.**
pub(super) fn taken(parked: Vec3) -> Vec3 {
    parked - Vec3::Y * GROUND
}

/// What takes up the ground round the hummer for `but` getting out (`Vehicle::exit_among`'s `others`): every character in the world but
/// the seated riders and `but` (`takes_up`: the living's hips, the dead where they lie), the controlled one among them, as
/// play_vehicles.rs `crowd` takes them; and `parked`, the driver's parked spot (`taken`), where one is given.
pub(super) fn others(player: &Player, squad: &Squad, but: Who, parked: Option<Vec3>) -> Vec<Vec3> {
    std::iter::once(player).chain(squad.0.iter()).filter(|m| m.who() != but && !rides(m)).flat_map(takes_up).chain(parked).collect()
}

/// Puts `m`'s root where its body is now, as play.rs `step_player` does at the frame's step (the node at the hips, turned by the body's
/// yaw): for a body moved after that step, in the ride's schedule (`seat`, `get_out`; play_vehicles.rs `control` for the controlled
/// rider), so the frame draws it where it is, and a ragdoll built for it next frame starts from where its root is (play.rs
/// `update_player` builds it in the body's frame and writes its joints under the root).
pub(super) fn place_root(m: &Player, transforms: &mut Query<&mut Transform>) {
    if let Some(Ok(mut tr)) = m.loaded.as_ref().map(|l| transforms.get_mut(l.root)) {
        tr.translation = m.position + Vec3::Y * (m.height + m.lift_now);
        tr.rotation = Quat::from_rotation_y(m.yaw);
    }
}

/// Sets rider `m` down out of hummer `v` (`all_out`, `seat`): at the spot `Vehicle::exit_wrecked` gives for a destroyed hummer, else the
/// one `Vehicle::exit_among` gives (the driver's side first, then since #635 the spots round the hummer, a flooded hummer's last pass among
/// them; measured level with the world for a tilted hummer), passing over the spots `others`
/// take up; where none has ground, at `beside` (where the driver's body stands, beside the hummer), or with the hummer gone over the
/// edge of a map that ends at its ground (#662 on #674) beside its `seat` in the air (`in_the_air`), to fall from there and die
/// DEATH_DEPTH under the floor as anyone gone over the edge (play_editor_edge.rs `fell_to_death`). Facing out, its parts' bodies in a
/// liquid forgotten (play_liquids.rs `put_down`), its root placed there (`place_root`) and its body drawn again, both at once: the root is
/// where the frame's step left it, in the seat, and nothing else places a dead body's (the first build drew a body a frame late, by the
/// controlled character's clock, which stands while it is dead: the riders put out at its death stayed hidden for the death camera's
/// 4 s). One out of the world or vaporised stays undrawn. Where it came out, for the log. The caller then stands a body drawn seated up
/// there (#668, play_vehicle_seated.rs `stand_up`: its seat forgotten, its idle drawn) or throws it (`throw`), and lets go of it in the
/// void (#692, play_editor_edge.rs `let_go`: one on its feet in the air falls from there, and the fall of each began where the hummer's
/// did), after the throw, which sets the body down where the teleport put it.
#[allow(clippy::too_many_arguments)]
fn get_out(v: &Vehicle, seat: Seat, m: &mut Player, others: &[Vec3], wrecked: bool, beside: Vec3, bodies: &mut Query<&mut Visibility>,
           transforms: &mut Query<&mut Transform>) -> String {
    let exit = if wrecked { v.exit_wrecked(others) } else { v.exit_among(others) };
    let at = match exit {
        Some(e) => {
            super::testtools::teleport(m, e.feet, e.yaw);
            m.cam_yaw = e.look;
            // (a spot round the hummer, #635's last resort where neither door has one: the player's leave line says it the same way)
            format!("at {:.2} {} {}", e.feet, if e.round { "round the hummer, on its" } else { "on the" }, e.side_words())
        }
        None => {
            let yaw = m.yaw;
            match in_the_air(v, seat) {
                Some(feet) => {
                    // (#692: the caller lets go of it there once it's thrown or stood up, `let_go`)
                    super::testtools::teleport(m, feet, yaw);
                    format!("beside its seat in the air, {feet:.2}: the hummer has gone over the edge or into a hole (#662 on #674, #692)")
                }
                None => {
                    super::testtools::teleport(m, beside, yaw);
                    format!("where the driver's body stands, {beside:.2} (no door spot has ground)")
                }
            }
        }
    };
    liquids::put_down(m);
    place_root(m, transforms);
    if let Some(Ok(mut vis)) = m.loaded.as_ref().filter(|_| !m.absent && !m.vaporised).map(|l| bodies.get_mut(l.root)) {
        *vis = Visibility::Inherited;
    }
    at
}

/// Where a rider in `seat` of hummer `v` gets out with no door spot with ground, the hummer gone over the edge of a map that ends at its
/// ground (#662 on #674, play_editor_edge.rs `gone_over`): its seat's feet taken out beyond the hull's side on the seat's side, as far
/// as the nearest door spot is (play_vehicles.rs `OUT`), in the air, past the edge (`down_with`). None anywhere else, where it comes out
/// where the driver's body stands (`get_out`).
fn in_the_air(v: &Vehicle, seat: Seat) -> Option<Vec3> {
    let place = v.place();
    let l = super::vehicle_ai::seat_local(seat, v.hull.lo, v.hull.hi, v.door_z).feet;
    let side = if l.x < (v.hull.lo.x + v.hull.hi.x) * 0.5 { v.hull.lo.x - super::vehicles::OUT } else { v.hull.hi.x + super::vehicles::OUT };
    let spot = place.transform_point3(Vec3::new(side, l.y, l.z));
    world::arena().and_then(|a| super::editor_edge::down_with(&a, place, spot))
}

/// The ride in hummer `v` ends (play_vehicles.rs `control`, after the player has been set down: `why`): every rider still in its seat gets
/// out (`get_out`), in the order they boarded, beyond the wreck's reach for a destroyed hummer; `beside` is where the driver's body stands
/// (its feet), for one with no spot, and `parked` the driver's parked spot where it counts as taken (`taken`: unless the driver is the
/// one `control` has just set down at a door). The list is cleared, and the riders' fire log with it (play_vehicle_gunners.rs `forget`).
/// The controlled character, if it rode, has been set down by `control`
/// already, and isn't in a seat any more; dead or alive it takes up its spot (`takes_up`).
#[allow(clippy::too_many_arguments)]
pub(super) fn all_out(v: &Vehicle, why: End, beside: Vec3, parked: Option<Vec3>, player: &mut Player, squad: &mut Squad,
                      bodies: &mut Query<&mut Visibility>, transforms: &mut Query<&mut Transform>, log: bool) {
    // (the controlled character first: `control` has set it down)
    let me = player.who();
    let list: Vec<(Who, Seat)> = riders().into_iter().filter(|&(w, _)| w != me).collect();
    set_riders(list.clone());
    let now = player.sim_time;
    for (who, seat) in list {
        let near = others(player, squad, who, parked.map(taken));
        let Some((m, _)) = unit_mut(player, squad, who) else { continue };
        let at = get_out(v, seat, m, &near, why == End::Wrecked, beside, bodies, transforms);
        super::vehicle_seated::stand_up(m, bodies, transforms);
        // (#692: in the air beside a hummer gone over the edge or into a hole, on its feet: it falls from there, play_editor_edge.rs
        // `let_go`; the driver's body dead first was #692's review's case)
        if let Some(a) = world::arena() {
            super::editor_edge::let_go(&a, m);
        }
        if log {
            println!("t {now:.2}: {} gets out of {}'s {} seat with the player ({why:?}) {at}; health {:.1} of {:.1}", unit_name(m),
                     super::vehicles::name_of(v.name), seat.name(), m.health, m.max_health);
        }
        if let Ok(mut r) = RIDERS.lock() {
            r.retain(|&(w, _)| w != who);
        }
    }
    set_riders(vec![]);
    super::vehicle_gunners::forget();
}

/// The plugin: the seats kept after the drive (`seat`), in the ride's schedule.
pub fn plugin(app: &mut App) {
    app.add_systems(super::vehicles::VehicleUpdate, seat.after(super::driving::pose_wheels).before(super::vehicle_impacts::run_over)
        .before(super::vehicle_ai::watch).run_if(in_state(AppState::Playing)));
}

/// The riders' frame, after the drive (see the module notes): first #678's (play_vehicle_boarding.rs `frame`, while a ride runs or someone
/// is on the way: those on their way to a door kept or sent back to their follow, those at a door put in their seats, those who may set
/// off sent), then each one who gets out now does (dead, out of the world, taken by a
/// script's hold or walk, thrown out of an overturned hummer, #668, or, not the controlled one, ordered to MOVE_OUT), through
/// `out_of_turn`, set down at a door
/// spot (`get_out`; a thrown one goes limp there, play_vehicle_seated.rs `throw`, pushed at the hummer's speed at its seat, `driving`'s
/// `Car::velocity_at`); the rest are put in their seats where the hummer is now and their roots placed (play.rs `update_player` leaves
/// the riders out of its placing, as of `collide` and the floor): one drawn seated (#668, play_vehicle_seated.rs `place`) at the root
/// that sets its posed body in the seat, turned with the hummer, and shown; else at `body_feet` (the pelvis at the seat's hips, facing
/// the front: `place_root`), hidden. A Move To to the AI driver is logged, once (#665). BF_VEHICLE_LOG logs each one who gets out and why
/// (with a thrown one's push), and each hand-over from one seat to another (`in_seat`: the controlled character's seat last frame).
/// In a hummer gone over the edge of a map that ends at its ground (#662 on #674, play_editor_edge.rs `gone_over`) a rider dies in its
/// seat DEATH_DEPTH under the floor, as anyone gone over the edge (`fell_to_death`: play.rs's ground loop, which does it for the rest,
/// leaves the riders out), and gets out dead beside its seat in the air (`get_out`), its body going on at the hummer's speed there.
#[allow(clippy::too_many_arguments)]
pub(super) fn seat(ctl: Res<VehicleControl>, driving: Res<super::driving::Driving>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
                   mut bodies: Query<&mut Visibility>, mut transforms: Query<&mut Transform>, mut told: Local<Option<Vec3>>,
                   mut in_seat: Local<Option<(Who, Seat)>>, game: Res<GameData>) {
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    // (#678: the mates on their way to the hummer, and those at a door getting in, before the seats are kept, so one in this frame is kept
    // with the others: play_vehicle_boarding.rs; nothing while no ride runs and no one is on its way)
    let ride = ctl.riding();
    if ride.is_some() || super::vehicle_boarding::any() {
        let speed = ride.and_then(|v| driving.speed_of(v.object as u32)).unwrap_or(0.0);
        let righted = ride.is_some_and(|v| driving.flipping(v.object as u32));
        super::vehicle_boarding::frame(ride, speed, righted, ctl.parked(), &mut player, &mut squad, &mut bodies, log);
    }
    let list = riders();
    let now = player.sim_time;
    // (a hand-over from one seat to another: the ride goes on, the wheel the driver's whoever the player controls)
    let mine = if super::vehicles::parks(&player) { Some((player.who(), Seat::Driver)) } else { list.iter().copied().find(|&(w, _)| w == player.who()) };
    if mine != *in_seat {
        if let (Some((_, from)), Some((_, to)), true) = (*in_seat, mine, log) {
            let driver = super::vehicles::driver().and_then(|d| squad.0.iter().find(|m| m.who() == d)).map_or(String::new(), |d| {
                format!(", {} at the wheel holding the hummer stopped (play_vehicle_riders.rs `ai_driver_controls`, #665's hook)", unit_name(d))
            });
            println!("t {now:.2}: the player takes {} in the {} seat, from the {} seat: the ride goes on{}", unit_name(&player), to.name(), from.name(),
                     if to == Seat::Driver { ", the player at the wheel" } else { driver.as_str() });
        }
        *in_seat = mine;
    }
    // (#665's hook: the AI driver's Move To, kept for an AI that drives; logged as it comes)
    let order = super::vehicles::driver().filter(|&d| d != player.who())
        .and_then(|d| squad.0.iter().find(|m| m.who() == d)).filter(|m| m.command.mode == Mode::MoveOut).and_then(|m| m.command.point);
    if order != *told {
        if let (Some(p), true) = (order, log) {
            println!("t {now:.2}: the AI driver is ordered to Move To {p:.2}: he holds the hummer stopped (#665: an AI driver would drive there)");
        }
        *told = order;
    }
    // (#984: the driver is drawn at the wheel, his model alone: his place, where the squad follows him and the ride's end finds him, stays
    // the parked one beside the hummer, play_vehicles.rs `ride_along`. Hidden, as he always was, where his model isn't drawn seated)
    if let Some(v) = ride {
        at_controls(v, Seat::Driver, &mut player, &mut squad, &mut bodies, &mut transforms);
    }
    if list.is_empty() {
        return;
    }
    // (#973: a transport's cabin chairs are kept by play_chopper_board.rs `chair_seats`, after the flight; the hummer's seats below are the
    // hummer's alone)
    if ctl.riding().is_none() && ctl.piloted().is_some() && list.iter().all(|(_, s)| matches!(s, Seat::Chair(_))) {
        return;
    }
    let Some(v) = ctl.riding().cloned() else {
        // (no ride and still riders: `control` puts them out as a ride ends, so this is a guard)
        warn!("riders with no ride: let out where they are");
        for (who, _) in &list {
            if let Some((m, _)) = unit_mut(&mut player, &mut squad, *who) {
                if let Some(Ok(mut vis)) = m.loaded.as_ref().map(|l| bodies.get_mut(l.root)) {
                    *vis = Visibility::Inherited;
                }
            }
        }
        set_riders(vec![]);
        return;
    };
    let place = v.place();
    let heading = super::vehicles::heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    let beside = super::vehicles::driver().and_then(|d| {
        std::iter::once(&*player).chain(squad.0.iter()).find(|m| m.who() == d).map(|m| m.position + Vec3::Y * GROUND)
    }).unwrap_or(place.w_axis.truncate());
    // (the driver's parked spot, its feet: `out_of_turn` counts it as taken beside where it stands, `taken`)
    // (#668: rolled past `THROWN_TILT`, the hummer throws its riders out, at its own speed at each one's seat: play_vehicle_seated.rs)
    let overturned = super::vehicle_seated::overturned(place);
    let car = driving.cars().iter().find(|c| c.object == v.object as u32);
    // (#662 on #674: the hummer gone over the edge of a map that ends at its ground, its riders die in it DEATH_DEPTH under the floor)
    let over = world::arena().filter(|a| super::editor_edge::gone_over(a, place));
    for (who, seat) in list {
        let controlled = player.who() == who;
        let Some((m, _)) = unit_mut(&mut player, &mut squad, who) else {
            // (gone from the world's list: the NPC tool took it off)
            if let Ok(mut r) = RIDERS.lock() {
                r.retain(|&(w, _)| w != who);
            }
            continue;
        };
        let fell = over.as_ref().is_some_and(|a| !m.dead && !m.absent && super::editor_edge::fell_to_death(a, m, &game.0));
        let why = out_reason(m, controlled, overturned);
        if let Some(why) = why {
            out_of_turn(&v, seat, who, why, over.as_deref(), fell, overturned, car, beside, ctl.parked(), &mut player, &mut squad, &mut bodies,
                        &mut transforms, log);
            continue;
        }
        let points = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z);
        // (#668: drawn in its seat, its root turned with the hummer and placed by its posed pelvis, play_vehicle_seated.rs `place`; else,
        // hidden, or the frame it boarded in, #561's place: standing, the pelvis at the seat's hips, facing the front)
        let (feet, yaw, root) = match super::vehicle_seated::place(m, &v, seat, place) {
            Some(spot) => (spot.feet, spot.yaw, Some(spot.root)),
            None => (body_feet(&points), heading, None),
        };
        sit(m, feet, yaw);
        // (the player aiming from its seat is shown or hidden by its own follow camera, as on foot: hidden in the scope, #679, play.rs
        // `follow_camera`, play_vehicle_gunners.rs `own_view`)
        let want = if root.is_none() { Some(Visibility::Hidden) } else if super::vehicle_gunners::own_view(m) { None } else { Some(Visibility::Inherited) };
        if let (Some(want), Some(Ok(mut vis))) = (want, m.loaded.as_ref().map(|l| bodies.get_mut(l.root))) {
            if *vis != want {
                *vis = want;
            }
        }
        match root {
            Some(root) => root_at(m, root, &mut transforms),
            None => place_root(m, &mut transforms),
        }
    }
}

/// Why rider `m` gets out of its seat before the ride ends, or None to stay: dead; taken out of the world; a script's hold or walk;
/// thrown out of an overturned hummer (`overturned`, #668, `seat`'s); or, not the controlled one, ordered to MOVE_OUT. `seat` and
/// play_chopper_board.rs `chair_seats` (#973: no overturn there) both ask it, so a transport's cabin-chair sitter leaves on the same rules
/// as a hummer's rider.
pub(super) fn out_reason(m: &Player, controlled: bool, overturned: bool) -> Option<&'static str> {
    if m.dead { Some("dead") }
    else if m.absent { Some("taken out of the world") }
    else if m.held || !m.script_walk.is_empty() { Some("a script takes hold of it") }
    else if overturned { Some("the hummer rolled over: thrown out (#668)") }
    else if !controlled && m.command.mode == Mode::MoveOut { Some("ordered to Move To") }
    else { None }
}

/// A rider put out of its seat before the ride ends, for `why` (`out_reason`'s): dead, taken out of the world, taken by a script's hold or
/// walk, or (not the controlled one) ordered to MOVE_OUT; for a hummer also thrown out of an overturned one (`seat`, #668: `overturned`,
/// and `car` for its speed at the rider's seat, `driving::Car::velocity_at`), or dead in the fall past the edge of a map that ends at its
/// ground (`fell`, `over`: its ragdoll goes on at the car's speed at its seat, play.rs `death_velocity`). A transport's cabin-chair sitter
/// gets out by the same rules through play_chopper_board.rs `chair_seats` (#973), with none of a car's. Off the riders' list, it is set
/// down at a door spot (`get_out`: `others` passed over, and `parked`, the driver's parked spot in feet as `VehicleControl::parked` gives it,
/// `taken` here as `all_out` does; `beside` where the driver's body stands), stood up where it was drawn sat (`stand_up`) or thrown
/// (`throw`), let go of in the void (`let_go`), and logged.
#[allow(clippy::too_many_arguments)]
pub(super) fn out_of_turn(v: &Vehicle, seat: Seat, who: Who, why: &str, over: Option<&world::Arena>, fell: bool, overturned: bool,
                          car: Option<&super::driving::Car>, beside: Vec3, parked: Option<Vec3>, player: &mut Player, squad: &mut Squad,
                          bodies: &mut Query<&mut Visibility>, transforms: &mut Query<&mut Transform>, log: bool) {
    if let Ok(mut r) = RIDERS.lock() {
        r.retain(|&(w, _)| w != who);
    }
    let now = player.sim_time;
    let near = others(player, squad, who, parked.map(taken));
    let Some((m, _)) = unit_mut(player, squad, who) else { return };
    let place = v.place();
    // (where its body is in the seat as the vehicle is now, for the throw's speed)
    let from = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z).hips;
    let at = get_out(v, seat, m, &near, false, beside, bodies, transforms);
    // (dead in the fall past the edge: its ragdoll, built next frame, goes on at the vehicle's speed at its seat, play.rs
    // `death_velocity`, not from a standstill beside the falling vehicle)
    if fell {
        m.last_velocity = car.map_or(Vec3::ZERO, |c| c.velocity_at(from));
    }
    if overturned && !m.dead && !m.absent {
        let out = m.position - place.w_axis.truncate();
        super::vehicle_seated::throw(m, car.map_or(Vec3::ZERO, |c| c.velocity_at(from)), out, bodies, transforms);
    } else {
        super::vehicle_seated::stand_up(m, bodies, transforms);
    }
    // (#692: in the air beside a hummer gone over the edge or into a hole, its fall began where the hummer's did, and one on its feet falls
    // from there, play_editor_edge.rs `let_go`: a Move To mid-fall was #692's review's case. After the throw, which sets a limp body down
    // where the teleport put it)
    if let Some(a) = over {
        super::editor_edge::let_go(a, m);
    }
    if log {
        let name = super::vehicles::name_of(v.name);
        let thrown = super::vehicle_seated::thrown_at(m).map_or(String::new(), |t| format!(", limp at {:.2} m/s ({t:.2})", t.length()));
        println!("t {now:.2}: {} gets out of {name}'s {} seat: {why}; {at}{thrown}; health {:.1} of {:.1}{}", unit_name(m), seat.name(), m.health,
                 m.max_health, m.command.point.filter(|_| m.command.mode == Mode::MoveOut).map_or(String::new(), |p| format!(", on to {p:.2}")));
    }
}

/// Draws the body parked in the player's ride `v` (play_vehicles.rs `driver`) in `seat`, the one at its controls: its model alone, where
/// `v` is now (play_vehicle_seated.rs `place`), and shown; and has what hits him find him there (play_vehicles.rs `sat`), one whose model isn't
/// drawn seated too, at the seat's hips, where a rider riding hidden is. The hummer's driver (`seat`), and a chopper's pilot (#985,
/// play_cockpit.rs `seat_pilot`). Nothing for one out of the world or vaporised.
pub(super) fn at_controls(v: &Vehicle, seat: Seat, player: &mut Player, squad: &mut Squad, bodies: &mut Query<&mut Visibility>,
                          transforms: &mut Query<&mut Transform>) {
    let Some((m, _)) = super::vehicles::driver().and_then(|d| unit_mut(player, squad, d)).filter(|(m, _)| !m.absent && !m.vaporised) else { return };
    let place = v.place();
    let Some(spot) = super::vehicle_seated::place(m, v, seat, place) else {
        let hips = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z).hips;
        super::vehicles::sat(hips, super::vehicles::heading_yaw(place.transform_vector3(Vec3::NEG_Z)));
        return;
    };
    super::vehicles::sat(spot.feet - Vec3::Y * GROUND, spot.yaw);
    root_at(m, spot.root, transforms);
    if let Some(Ok(mut vis)) = m.loaded.as_ref().map(|l| bodies.get_mut(l.root)) {
        if *vis != Visibility::Inherited {
            *vis = Visibility::Inherited;
        }
    }
}

/// Puts `m`'s model at `root` (the world's), where its seat draws it (play_vehicle_seated.rs `place`).
pub(super) fn root_at(m: &Player, root: Mat4, transforms: &mut Query<&mut Transform>) {
    if let Some(Ok(mut tr)) = m.loaded.as_ref().map(|l| transforms.get_mut(l.root)) {
        let (_, turn, at) = root.to_scale_rotation_translation();
        (tr.translation, tr.rotation) = (at, turn);
    }
}

/// For the unit tests: `f` with `who` riding in `seat`, no other test's riders in the list meanwhile (it is the process's, and they run side
/// by side).
#[cfg(test)]
pub(super) fn with_rider(who: Who, seat: Seat, f: impl FnOnce()) {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    set_riders(vec![(who, seat)]);
    f();
    set_riders(vec![]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rider is aboard and rides; the driver is aboard and doesn't ride; neither once the list is cleared. Uses character numbers
    /// (13, 14) no other test does, as the lists are process-wide statics.
    #[test]
    fn a_rider_is_aboard_but_not_the_driver() {
        let (driver, rider, other) = (Player::new(13), Player::new(14), Player::new(15));
        with_rider(rider.who(), Seat::Front, || {
            assert!(rides(&rider) && aboard(&rider));
            assert!(!rides(&other) && !aboard(&other));
            assert!(!rides(&driver));
            if let Ok(mut r) = RIDERS.lock() {
                r.retain(|&(w, _)| w != rider.who());
            }
            assert!(!rides(&rider) && !aboard(&rider));
        });
    }

    /// What takes up the ground for a body getting out (`takes_up`, `others`, `taken`, #561's review): the living where they stand, the
    /// dead too until their ragdoll is built (the frame they died in, or were set down at a door), nothing of one out of the world or
    /// vaporised, not the one getting out, and the driver's parked spot at its hips' height (`GROUND` over the feet, as play_vehicles.rs
    /// `crowded` measures the others). Uses character numbers (16 to 20) no other test does, and leaves the riders' list alone (a
    /// process-wide static another test writes).
    #[test]
    fn the_dead_and_the_parked_spot_take_up_the_ground() {
        let at = |n: usize, x: f32| Player { position: Vec3::new(x, 18.0, 5.0), ..Player::new(n) };
        let (alive, dead, gone, ash) = (at(16, 1.0), Player { dead: true, ..at(17, 2.0) }, Player { absent: true, ..at(18, 3.0) },
                                        Player { dead: true, vaporised: true, ..at(19, 4.0) });
        assert_eq!(takes_up(&alive), vec![alive.position]);
        assert_eq!(takes_up(&dead), vec![dead.position], "a body with no ragdoll yet is where it was set down");
        assert!(takes_up(&gone).is_empty() && takes_up(&ash).is_empty());
        let parked = Vec3::new(9.0, 16.95, 5.0);
        assert_eq!(taken(parked) + Vec3::Y * GROUND, parked, "the parked spot is the feet's, the others are hips");
        let player = at(20, 6.0);
        let squad = Squad(vec![alive, dead, gone, ash]);
        let near = others(&player, &squad, squad.0[0].who(), Some(taken(parked)));
        assert_eq!(near, vec![player.position, squad.0[1].position, taken(parked)], "the player and the dead mate, then the parked spot");
        assert_eq!(others(&player, &squad, player.who(), None), vec![squad.0[0].position, squad.0[1].position], "nor the one getting out");
    }

    /// The seats fill in the product owner's order: the cab's passenger, then the back left, then the back right.
    #[test]
    fn the_cab_fills_before_the_back() {
        assert_eq!(Seat::PASSENGERS, [Seat::Front, Seat::BackLeft, Seat::BackRight]);
    }

    /// The seats left free after the ride started (`seats_left`, what #678's mates coming to a door choose from: play_vehicle_boarding.rs
    /// takes the first of them on the door's side) keep #561's order: with the cab's taken, the back left and the back right; with only
    /// the back left taken, the cab's and the back right; none with all three taken. Pure: the riders' list is given.
    #[test]
    fn the_seats_left_keep_their_order() {
        let (a, b, c) = (Player::new(21).who(), Player::new(22).who(), Player::new(23).who());
        assert_eq!(seats_left(&[]), Seat::PASSENGERS.to_vec());
        assert_eq!(seats_left(&[(a, Seat::Front)]), vec![Seat::BackLeft, Seat::BackRight]);
        assert_eq!(seats_left(&[(a, Seat::BackLeft)]), vec![Seat::Front, Seat::BackRight]);
        assert_eq!(seats_left(&[(a, Seat::Front), (b, Seat::BackLeft)]), vec![Seat::BackRight], "#561's two, then the third at a door");
        assert!(seats_left(&[(a, Seat::Front), (b, Seat::BackLeft), (c, Seat::BackRight)]).is_empty());
    }

    /// A rider's body is placed so the AI's aim points at its seat are on it (`body_feet`): the seat's hips at the pelvis (1.05 m over
    /// the feet), its head within the body's height (BODY_HEIGHT), for every seat; and on its middle line, where a shot at the seat meets
    /// it (`ray_body`'s cylinder) from either side.
    #[test]
    fn a_riders_body_is_where_the_ai_aims() {
        let (lo, hi) = (Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97));
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(0.4), Vec3::new(20.0, 16.9, -23.0));
        for seat in [Seat::Driver, Seat::Front, Seat::BackLeft, Seat::BackRight] {
            let p = super::super::vehicle_ai::seat_points(seat, place, lo, hi, -0.42);
            let feet = body_feet(&p);
            assert!((p.hips.y - feet.y + GROUND).abs() < 1e-4, "{seat:?}: the pelvis at the seat's hips");
            let up = p.head.y - feet.y;
            assert!(up > 0.0 && up < BODY_HEIGHT, "{seat:?}: the seat's head {up:.2} m up the body");
            for side in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
                let from = p.hips + side * 5.0;
                let t = super::super::ray_body(from, -side, &Player { position: p.hips, ..Player::new(13) }, 10.0);
                assert!(t.is_some_and(|t| (t - (5.0 - BODY_RADIUS)).abs() < 1e-3), "{seat:?}: a shot from {side} at the hips meets the body");
            }
        }
    }

    /// Who gets out before a ride ends (`out_reason`, the seats' reasons, shared with the transport's cabin chairs): dead, out of the
    /// world, a script's hold or walk, an overturn (a hummer's, #668), or an order to Move To for anyone but the controlled one.
    /// Character 21 is one no other test uses.
    #[test]
    fn a_rider_gets_out_for_death_a_script_a_move_to_or_an_overturn() {
        let mut m = Player::new(21);
        assert_eq!(out_reason(&m, false, false), None);
        assert!(m.script_walk.is_empty() && !m.held, "a fresh body is free");
        m.command.mode = Mode::MoveOut;
        assert_eq!(out_reason(&m, false, false), Some("ordered to Move To"));
        assert_eq!(out_reason(&m, true, false), None, "the controlled one's own Move To isn't an order to get out");
        assert_eq!(out_reason(&m, false, true), Some("the hummer rolled over: thrown out (#668)"));
        m.held = true;
        assert_eq!(out_reason(&m, true, true), Some("a script takes hold of it"));
        m.held = false;
        m.absent = true;
        assert_eq!(out_reason(&m, false, false), Some("taken out of the world"));
        m.dead = true;
        assert_eq!(out_reason(&m, false, false), Some("dead"));
    }

    /// The AI at the wheel holds the hummer stopped (#665's hook): no one pushes, so the handbrake holds it.
    #[test]
    fn the_ai_driver_holds_the_hummer() {
        let c = Controls::default();
        assert!(!c.driver && c.throttle == 0.0 && c.brake == 0.0 && c.steer == 0.0);
    }
}
