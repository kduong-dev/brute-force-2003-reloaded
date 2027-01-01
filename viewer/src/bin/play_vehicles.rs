//! Vehicles 2 (#554, under the vehicles epic #552): the player gets into a hummer and out of it. This
//! is the hand-over and the hand-back; driving it is play_driving.rs's (Vehicles 3, #555).
//!
//! **What the real game does: nothing like it.** There is no vehicle in the engine: no seat, no
//! prompt, no string, no driver camera, and the hummer (`fv_hummer`, 25 placements on 8 maps) is a
//! plain type-2 game object, the class of barrels and crates (todo/vehicles-research/leads.md §0,
//! §2.1 and §2.3). What the engine has that this follows in shape is its one take-over of an object,
//! the turret's: FUN_0008a560(slot, object) keeps the body (slot+0x14 / +0x18) where it stands with
//! its pad and its brain off (char+0x834 bit 4), asks the object's vtable +0x150 for an item
//! controller and gives the slot that controller's view; FUN_0008a560(slot, 0) gives the body back
//! (FUN_0008a720). Any game object's own item controller is the base one, 0x15b210: a
//! `follow_camera` (0x15b260: its pivot the object's origin, its boom (0, 0, 1), zoom 1.0) and no
//! controls. A camera whose target isn't a character is heard from by its own transform
//! (FUN_00178c10) and runs none of the screen-effect block (0x71335). play_turret_control.rs
//! has the turret's side of all of it, which this mirrors (`CONNECTED` / `PARKED`, `listener`,
//! `leave_map`, `Session`, `control`, `decide`; the view is play_vehicle_camera.rs's `place_view`);
//! docs/play/vehicles.md has the checks.
//!
//! **What is the demo's own, and so invented** (the same words are on docs/play/vehicles.md): every
//! number and choice below that isn't a code address or a game value.
//!  - **The prompt and the button** (play_usables.rs `Usable::of_vehicle`, `Usables::new`): a hummer
//!    is a usable object as a console is: "Hold [X] to drive the hummer.", the use button held
//!    `HOLD` (0.3 s) on it, the English text `PROMPT` the demo's (the game has no string for it, and
//!    "Enter" is a menu word). It is offered within `REACH` (2.5 m, the consoles' number) of the
//!    nearest point of its hull, level with it (`HEIGHT`), from any side and whatever the aim (no
//!    facing: a console's front and 60 degree tests are left out), with a clear line from the door's
//!    point to the character (its own collision passed). A hummer that has died or gone isn't offered,
//!    nor a flooded one (the liquid over the top of its hull, or a hub in lava: play_vehicle_liquid.rs, #650, #1003; a hummer only wading
//!    is offered), nor one with no ground at either door or round it to come
//!    out on, on the water if not dry (`Vehicle::exit_anywhere`: nobody gets in who can't get out; `enter` refuses it too, the hook's way in).
//!  - **The body parked** (`enter`): the body stays where it stood, still (its controls off:
//!    play_script.rs `blocks_input`, the turret's take-over's rule), hidden (play.rs `follow_camera`; drawn
//!    while a cutscene's camera is the picture, `hidden`) and its weapon's crosshair off (play_hud.rs). Since #984, whose cab has seats
//!    and windows to see them through, a hummer's driver is drawn: his model alone sits at the wheel (`drives`, play_vehicle_riders.rs
//!    `seat`, play_vehicle_seated.rs), his place stays the parked one, so all that follows of it holds. So since #985 with a chopper's pilot
//!    in its cockpit (`flies`, play_cockpit.rs `seat_pilot`).
//!    It is the parked body by who it is (`parks`), not by being the controlled one: a hand-over's new
//!    character is not it. Nobody sees it where it is parked (play.rs `sight_list`; the AI sees a hummer's
//!    driver in his seat since #558, play_vehicle_ai.rs). That doesn't wipe what an enemy already knew: it keeps the body as a contact
//!    until its forget time (`brain::FORGET`, 15 s) runs out, so for that long it may still have it as its
//!    target, unseen. The squad's leader stays the player: the squad follows the body where it is, and the
//!    Squad Command menu still takes orders (`script::blocks_orders`: the d-pad's keys 1-4 give the
//!    menu or, on a tap, a hand-over); a hand-over to a squad member on foot ends the ride (`End::Body`), the
//!    character left behind drawn again (play.rs `squad_control`). **Riders** (#561, play_vehicle_riders.rs): the mates near
//!    the hummer get in with the player and ride in its other three seats; a hand-over to one of them keeps the ride going
//!    with the player in that seat and the driver at the wheel (parked still, the hummer held stopped: #665's hook),
//!    and every end of the ride gets them out with the player (`vehicle_riders::all_out`).
//!  - **He can be hurt in there** (`met`): a shot, a blast, a blade, a cloud, a liquid or a turret finds the hummer's driver and a chopper's
//!    pilot in their seats, as it finds their passengers in theirs, and takes as much off them. **The product owner's decision** of
//!    2027-01-01; before that nothing did (his of 2026-12-10, #649). What the vehicle itself does still spares them, as driving into a wall or
//!    landing hard was never to kill: its wreck's blast (play_vehicle_wreck.rs), a chopper's break (play_chopper.rs `PILOTS`), and a fall of
//!    the parked body, which is beside the hummer and not in it (play.rs `update_player`).
//!  - **The view** (play_vehicle_camera.rs, Vehicles 4, #556): a chase camera behind and over the hummer, its
//!    heading lagging the hummer's, swung by the right stick and the mouse and springing back, kept out of
//!    walls and out of the hull, blended in from the body's view at the start and back to the body's
//!    follow camera when it is set down beside the hummer (`Session::to_body`); the left stick, the triggers
//!    and WASD drive (play_driving.rs, Vehicles 3, #555). Its field of view is the follow camera's, the
//!    sounds are heard from it (`listener`), and none of the body's screen effects show (play_dof.rs), as
//!    for a turret. The camera is the view's alone while the body is parked (play.rs `follow_camera` leaves
//!    it as the view left it, one frame behind), so what reads the view in the Update chain reads the
//!    ride's: the reticle's centre ray and the Squad Command menu's Move To cursor (play_squad_menu.rs
//!    `find_point`).
//!  - **The HUD** (play_vehicle_hud.rs, #556): the body's stays (the demo's choice: the turret's goes with its
//!    footage, and a hummer has none; its hit points go down in the seat as they do on foot, and the squad menu is how orders are given):
//!    the bars, the radar, the squad's portraits, the weapon panel, whatever they read of the body (the radar
//!    turns with the body's own view, not this one), but not the crosshair (the body's gun is off while it is
//!    parked: play_hud.rs) nor the item box (play_itembox.rs), with the hummer's health bar and the "[X] to get
//!    out." line more, under a HUD root like the hint lines' so the letterbox fades them.
//!  - **Leaving** (`control`, `Vehicle::exit_among`): the button that gets the player in, on its press (#826, the product owner's
//!    decision; #554 had A, VB_JUMP 36, the turret's button): E on the keyboard (`GET_OUT_KEY`, `GetOut::key`: no key repeat), the pad's X (`VB_X`,
//!    read on the pad alone: `Triggers::pad_press`; not while Squad Command's Move To cursor is up, `GetOut::cursor_up`). A press is the
//!    frame the button goes down, so the E held to get in gets nobody out however long it is held; and the use button held as a ride ends
//!    arms no use until it is let go (play_usables.rs `Usables::hold_over`, play_weapon_pickups.rs `Guns::hold_over`), so the E pressed to
//!    get out doesn't get the player straight back in, nor swap his gun for one lying in front of him. Not while a cutscene has the world
//!    (`script::in_cutscene`); the "[X] to get out." line (play_vehicle_hud.rs) says so. The body is set down beside the driver's door on
//!    clear ground facing out: the driver's side is the hummer's local -x, the left (a guess: left-hand
//!    drive, the model has no seat), the doors being the `fv_door` geosets' centre along its length
//!    (`door_z`); the spots are `SPOTS`, nearest the door first (0.7 m beyond the hull's side, then
//!    1.2 m; along it 0, then 0.6 m either way, then 1.2), each tried with `Arena::clear` for a body
//!    on a floor level with the hummer's, no liquid, and nothing but the hummer's own collision
//!    between the door and the spot (`ground_at`). A spot another character stands on (within `CROWD`)
//!    is passed over while any other has ground (`Vehicle::exit_among`), so play.rs `collide` doesn't
//!    shove the leaver off it. A side with no such spot hands the body to the
//!    other side; with no dry spot on either the same spots are tried with a liquid allowed over them (#650, the product owner's rule: the
//!    body is put out onto the water, the sludge or the lava a hummer stands in, a hummer that has not flooded too; it then wades as on
//!    foot, play_liquids.rs); with none on either, nor round the hummer (#635, below), the press is refused (logged, and said on the
//!    HUD's message line since #635) and the ride goes on (a ride the
//!    prompt or the hook started had an exit at its start, as neither enters a hummer without one; one
//!    since moved or walled in may have lost it), **unless the hummer has flooded** (#650, play_vehicle_liquid.rs: its engine is dead for
//!    good, so the player is not kept in it): a last pass takes floors the first two refuse (`Floor::Last`: up to `LAST_LEVEL` over or
//!    under the hummer, and any slope the game's character stands on), and where even that finds no ground the body stays where it is
//!    parked, as a wrecked hummer's does, and the ride ends. The body's
//!    health, weapons and items are not touched anywhere in all this. The body's camera cuts back
//!    with its wall test and looks at the door from the open side (`Exit::look`: the body faces out,
//!    the camera faces the hummer), so the picture has the hummer and its prompt in it.
//!  - **A tilted or overturned hummer** (#635): its spots are laid out level with the world, not in its own frame (`Footprint`: a
//!    frame turned about the world's up alone, the box round its hull's corners in it, the driver's door on the side it faces), and the
//!    floor at a spot is measured from the ground it rests on there (the plane of the face of its box it lies on) or its lowest corner
//!    (`Footprint::levels`), so a hummer across a slope, on its side or on its roof has its doors' spots where a body can stand; one within
//!    1 degree of level (`LEVEL_UP`) is measured as it always was. Where neither door has a spot, dry or wet, the spots round it are tried
//!    (`Footprint::round`: its ends and corners and the rest of its sides, nearest the driver's door first), before a refusal. A refused
//!    get-out says why on the HUD's message line (`NO_GROUND`, and `FLIPPING` while the hummer is being righted, play_vehicle_righting.rs: Y turns
//!    an overturned hummer back onto its wheels, the product owner's decision).
//!  - **The ends** (`decide`, in the order of the controller's checks as the turret's are): the
//!    controlled character isn't the body any more; the hummer has left the world; a turret was taken
//!    over meanwhile (one session at a time, a guard); a death (`died`); the hummer was destroyed (the
//!    body is set down as for the get-out, or stays parked where no door has ground); the get-out. Leaving the map ends
//!    the ride with it (`leave_map`).
//!  - **A death at the controls**, the player's or the AI's he handed over from, ends the ride for everyone: the hummer rolls out as any hummer left does,
//!    the dead one is set down at a door as a dead rider is, and the rest get out with him. In a chopper in the air nobody gets out yet: it has nobody
//!    at its controls and falls (play_chopper.rs `fly`), and the ride is over once it is down. After that it is as with any death: the
//!    player has the next of his squad 4 s later (play_deathcam.rs), in a chair of the transport too while that still falls.
//!
//! Test hooks: BF_TEST_VEHICLE_ENTER=<s>[,<placement>][;<s>[,<placement>]...] has the player get
//! into the hummer of that placement name (`fv_hummer_0`, hashed, or `h_` and eight hex digits; the
//! hummer nearest the body without one) at that sim time, from wherever the body stands (the prompt's
//! reach is the press's, not the hook's, but a hummer with no exit is refused as at the prompt);
//! BF_TEST_VEHICLE_LEAVE=<s>[;<s>...] presses the get-out at those times (nothing in a cutscene, as the button);
//! BF_VEHICLE_LOG=1 logs the map's hummers and what each side's exit would be once the arena
//! is up, each ride's start (the vehicle, the body and where it parks; the view's first frame is
//! play_vehicle_camera.rs's) and end (how, where the body comes out, what was tried), and each refusal.
//! BF_TEST_VEHICLE_WALLED=1 (#650) gives every press of the get-out the answer of a hummer with no ground at either door or round it, wet, dry or
//! steep: a hummer that hasn't flooded refuses the press (the player stays in, the message line says why), one that has ends the ride and
//! leaves the body parked. BF_TEST_VEHICLE_WALLED=doors (#635) walls the doors alone: the spots round the hummer are tried, as for a hummer
//! in a passage as narrow as itself (`Vehicle::exit_round_among`). BF_TEST_VEHICLE_ROLL (play_vehicle_wreck.rs) turns the ridden hummer onto its side or its roof, and
//! BF_TEST_VEHICLE_RIGHT (play_vehicle_righting.rs) presses Y, to stage #635's.
//! BF_TEST_GOTO, BF_TEST_USE (the prompt's hold), BF_TEST_VB=6,<s> (the pad's X: its first frame is the get-out; #826, A's 36 before
//! it), BF_TEST_KEYS=<s>,e[,<hold s>] on the test map (E's press, held that long: play_testtools.rs), BF_TEST_RSTICK and BF_TEST_MOUSE (the
//! camera's swing: `Pad::look`, play_turret_gun.rs, reads the right stick and the mouse, not BF_TEST_LSTICK) and
//! BF_TEST_MOVE_OBJECT (to put a hummer beside a wall or another hummer, play_moving.rs) drive the rest.

use std::sync::Mutex;

use super::weapon_pickups::{HEIGHT, KEEP};
use super::*;
use bevy::input::{keyboard::KeyboardInput, ButtonState};
use bf_viewer::bf::level::{Level, Placement};
use bf_viewer::bf::weapon::WeaponModel;
use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;

/// The hummer's object type, `fv_hummer`: h_f624d98a (tools/xmb_tool.py `name_hash`; 25 placements
/// on m08_a, m08_b, mp8, e16, m03_c, e10, sdm_e10 and sdm_m03: todo/vehicles-research/leads.md §1.1).
pub(super) const HUMMER: u32 = 0xF624_D98A;
/// The material of the hummer's door geosets, `fv_door` (h_fac13a82, by hashing): the hummer's
/// doors are two geosets of its one mesh, not nodes, on both flanks, 1 m or so long
/// (todo/vehicles-research/leads.md §1.2; BF_PART_DUMP). Their centre along the hummer is `door_z`.
const FV_DOOR: u32 = 0xFAC1_3A82;
/// What the usable calls the hummer (`Usable::label`, the logs'): the demo's own English; the game has no label for it.
pub(super) const LABEL: &str = "hummer";
/// The prompt's words after "Hold [X]" (the demo's own: the game has no string for a vehicle, and its
/// "Enter", h_09b67ce0, is a menu word).
pub(super) const PROMPT: &str = "to drive the hummer.";
/// How far from the hummer's hull (m, across the ground, from the hull's nearest point) the use
/// button offers it: **the demo's own**, the ticket's "e.g. 2.5 m of its hull"; the same number as a
/// console's `REACH`.
const REACH: f32 = 2.5;
/// How high over the hull's floor the prompt's ring and the use line are (m): **the demo's own**, about
/// the door handle's height on a character's chest; and the height the character's hips (`Player::position`)
/// must be within `HEIGHT` of.
pub(super) const DOOR_UP: f32 = 1.2;
/// VB_ACTION_BUTTON (6), the X button: the use button, whose hold gets the player in (play_hints.rs `PROMPT_VB`: "Hold [X] to
/// drive the hummer.") and, since #826, whose press gets him out (the product owner's decision of 2026-12-19: the button that gets you
/// in gets you out; #554 had A, VB_JUMP 36, the turret's leave). Read on the pad apart from its keys (`Triggers::pad_press`): the
/// keyboard's is E alone (`GET_OUT_KEY`), not R, which shares VB 6 as the X button's reload and reloads a riding gunner's gun (#679).
/// The HUD's "get out" line shows its glyph (play_vehicle_hud.rs). Reloaded's own: the game has no vehicle.
pub(super) const VB_X: i64 = 6;
/// The keyboard's get-out (#826): E, the key whose hold gets the player in (play.rs `read_input`'s use key), on its press
/// (`GetOut::key`). Off a turret too (play_turret_control.rs), where Space, the keyboard's A, was the key before. Reloaded's own: the
/// game has no keyboard.
pub(super) const GET_OUT_KEY: KeyCode = KeyCode::KeyE;
/// How far the body's spots are beyond the hull's side, nearest first (m): the body's radius and 0.3 m
/// to spare. **The demo's own.** A rider getting out of a hummer gone over the edge of a map that ends at its ground comes out this
/// far beyond its seat's side, in the air (play_vehicle_riders.rs `get_out`, #662).
pub(super) const OUT: f32 = BODY_RADIUS + 0.3;
/// The second row of spots, 0.5 m further out. **The demo's own.**
const OUT_FAR: f32 = OUT + 0.5;
/// How far apart the spots are along the side (m): **the demo's own**.
const ALONG: f32 = 0.6;
/// The spots tried for a side, as (how far beyond the hull's side, how far along it from the door's
/// centre), nearest the door first: ascending in their distance from the door's point on the hull
/// (`spots_run_nearest_first`). **The demo's own.**
const SPOTS: [(f32, f32); 10] = [
    (OUT, 0.0), (OUT, ALONG), (OUT, -ALONG), (OUT_FAR, 0.0), (OUT_FAR, ALONG), (OUT_FAR, -ALONG),
    (OUT, 2.0 * ALONG), (OUT, -2.0 * ALONG), (OUT_FAR, 2.0 * ALONG), (OUT_FAR, -2.0 * ALONG),
];
/// How far over or under the hummer's origin a floor can be for the body to be set down on it (m):
/// **the demo's own**, a floor level with the hummer's (the origin is on the ground between its
/// wheels), as a ledge or a drop beside it isn't ground to get out on.
const LEVEL_WITH: f32 = 1.0;
/// The flattest-as-a-wall floor the body is set down on, as the floor's normal's y: **the demo's own**
/// (45 degrees), under the game's own 65 for a floor to stand on (`Arena::floor_below`).
const FLAT_ENOUGH: f32 = 0.7;
/// How far over or under the hummer's origin a floor can be for the body to be set down on it in a flooded hummer's last pass
/// (`Floor::Last`, m): **the demo's own** (#650). A hummer rests across a slope at the angle its tyres hold, which the demo's drive
/// puts at 45 degrees, and the far row of spots is 2.92 m from its middle along that slope (the hull's half width 1.72 and `OUT_FAR`'s
/// 1.2 m): a floor 2.92 x sin 45 = 2.06 m up or down there (the near row's, 2.42 m out, is 1.71 m), which `LEVEL_WITH`'s 1 m turned away
/// (the review of #650: a hummer across a bank past 24 degrees of roll, where the near row is 1 m up, kept its driver in for good). 3.5 m
/// is room over that, and over what any slope can make of the far row (2.92 m, a wall); a ledge past it is nobody's ground.
const LAST_LEVEL: f32 = 3.5;
/// How high over the floor the line from the door to the spot ends (m): **the demo's own**, the body's
/// chest.
const CHEST: f32 = 1.0;
/// How far a character's body may reach into the box of a righted hummer's hull where it lands and not be stood on (m, `Vehicle::near_hull`,
/// #635): **the demo's own**. The characters' own collision keeps a body against the hull's side its radius from it (BF_TEST_NPC frozen
/// beside a hummer righted on sdm_e10: 2.12 m from the middle of a hull 1.72 m to its side), so a body touching it is left alone and only
/// one well inside is set down beyond it.
const HULL_SLACK: f32 = 0.1;
/// How close another character can be to a spot for the body to be set down on it (m, across the ground): two bodies'
/// radii, the distance under which play.rs `collide` pushes two characters apart (the player taking 0.2 of the overlap),
/// so the leaver would be shoved off the spot (0.45 m when #554's first build was checked with a body parked on it). **The demo's own** rule.
const CROWD: f32 = 2.0 * BODY_RADIUS;
/// How close two sim times have to be to be the same (a hook's time is met by the frame whose clock is
/// within this): play_turret_gun.rs `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;
/// What the HUD's message line says when the get-out finds no ground to set the body down on, at either door or round the hummer (#635, the
/// ticket's "a refused leave says why on screen"): **the demo's own English**, the game having no vehicle; shown as the game's messages
/// are, for `itembox::MESSAGE_TIME` (FUN_000bcfe0(entry, 3.0)).
pub(super) const NO_GROUND: &str = "No clear ground to get out on.";
/// What it says when the get-out is pressed while the hummer is being righted (#635, play_vehicle_righting.rs: the body would be set down where the
/// hummer turns to): **the demo's own English**. It stands while the turn runs: its time left is held at `itembox::MESSAGE_TIME` meanwhile
/// (`control`), so it doesn't run out on the line's own clock, the editor's, where the map editor's freeze (#192) stands the turn (the
/// freeze's switch puts its own message on the line, which the two share, so that was not seen in a capture). Once the turn is over it is
/// given `MESSAGE_FADE` more.
pub(super) const FLIPPING: &str = "Cannot get out while the hummer flips.";
/// How long the message line takes to fade a message out (s): its alpha is 2 x the time left (play_hud.rs `update_message`, the game's
/// update at 0xb33b0), so a message cut to this fades from full at once. `FLIPPING`'s time left is cut to it when the turn is over.
const MESSAGE_FADE: f32 = 0.5;

/// Who the parked body is while a ride runs (a session that has not left yet): the `Player::who` of the character the player was
/// when it got in; None while none runs. By who it is and not by "the controlled one": a hand-over's new character, which the Update
/// chain meets a frame before `control` ends the ride, is not the parked body, so it is neither hidden nor cut off from its
/// pad for that frame. Read where the body's controls are cut (play_script.rs `blocks_input`, as for a turret), by the camera
/// (play.rs `follow_camera`), the sight list (play.rs `sight_list`: since #558 the AI sees the parked body at the driver's seat,
/// play_vehicle_ai.rs `seat_of`, and takes it for a target there; the attack goals' list of characters has its head and hips there,
/// play_follow.rs `Lead::of`), the way out of a hummer's path (play_vehicle_ai.rs `reacts`), the crosshair (play_hud.rs), the item box
/// (play_itembox.rs, #556), the depth of field (play_dof.rs), the falls, of which it takes no harm (play.rs `update_player`), and by all that
/// is after him or hits him, which finds him in his seat (`met`). Set by `enter`, his seat kept by `sat`, cleared by `leave` and by `leave_map`.
static PARKED: Mutex<Option<Parked>> = Mutex::new(None);

/// The body parked in the player's hummer or chopper (PARKED).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Parked {
    /// who it is (`Player::who`)
    who: Who,
    /// the craft it is parked in, whose controls it is drawn at: a hummer's driver's (`drives`, #984) or a chopper's pilot's (`flies`, #985)
    craft: Craft,
    /// where his hips are in his seat there (the world's) and the way he faces (radians, as `Player::yaw`): where the craft stood as he got in, then where
    /// each frame's drive or flight has taken him (`sat`)
    seat: (Vec3, f32),
}

/// Whether `p` is the body parked in a vehicle (see PARKED), or the pilot of a large ship (play_ship_flight.rs `piloting`): the one who has the controls.
pub fn parks(p: &Player) -> bool {
    super::ship_flight::piloting(p) || PARKED.lock().is_ok_and(|w| w.is_some_and(|w| w.who == p.who()))
}

/// Whether `p` is the driver of the player's hummer (PARKED), who is drawn sitting at its wheel (#984: play_vehicle_seated.rs).
pub(super) fn drives(p: &Player) -> bool {
    PARKED.lock().is_ok_and(|w| w.is_some_and(|w| w.who == p.who() && w.craft == Craft::Hummer))
}

/// Whether `p` is the pilot of the player's chopper (PARKED), who is drawn sitting at its sticks (#985: play_cockpit.rs `seat_pilot`). His
/// place stays where he got in (#562).
pub(super) fn flies(p: &Player) -> bool {
    PARKED.lock().is_ok_and(|w| w.is_some_and(|w| w.who == p.who() && w.craft == Craft::Chopper))
}

/// Who the parked body is (PARKED): the driver of the player's hummer, whoever the player controls now (#561: a hand-over to a rider
/// leaves him at the wheel, play_vehicle_riders.rs). None while no ride runs. What the AI sees in the driver's seat (play_vehicle_ai.rs
/// `watch`) and whom a run-over is put down to (play_vehicle_impacts.rs).
pub fn driver() -> Option<Who> {
    PARKED.lock().ok().and_then(|w| w.map(|w| w.who))
}

/// Where whatever is after a character or hits him finds his body (`met`), as `Player::position`, `Player::yaw` and `Player::height` have it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Met {
    pub at: Vec3,
    pub yaw: f32,
    pub height: f32,
}

impl Met {
    /// Where his feet are then.
    pub(super) fn feet(&self) -> Vec3 {
        self.at + Vec3::Y * (GROUND + self.height)
    }
}

/// Where whatever is after `p` or hits him finds his body: for whoever drives the player's hummer or flies his chopper it is his seat (`Parked::seat`), the
/// pelvis at its hips as a rider's is at his (play_vehicle_riders.rs `body_feet`), and not where he is parked, which is where the squad follows him, the radar
/// has him and the triggers and the floors find him. For anyone else it is where he is; a rider and whoever sits in a large ship, her pilot among them, are in their
/// seats already. Asked by every source of a hit, and by what reaches for somebody to hit: **the product owner's decision** of 2027-01-01 that those at the
/// controls can be hurt as their passengers can (the module notes).
pub(super) fn met(p: &Player) -> Met {
    let seat = PARKED.lock().ok().and_then(|w| w.filter(|w| w.who == p.who()).map(|w| w.seat));
    seat.map_or(Met { at: p.position, yaw: p.yaw, height: p.height }, |(at, yaw)| Met { at, yaw, height: 0.0 })
}

/// The seat of whoever is at the controls is where the craft has taken it (`Parked::seat`): his hips at `at`, facing `yaw`. Told each frame after the drive or
/// the flight, by play_vehicle_riders.rs `at_controls`.
pub(super) fn sat(at: Vec3, yaw: f32) {
    if let Ok(mut w) = PARKED.lock() {
        if let Some(parked) = w.as_mut() {
            parked.seat = (at, yaw);
        }
    }
}

/// Whether `p`, aboard, is kept out of the picture. Whoever sits in a hummer's seat, a rider (#561, play_vehicle_riders.rs `rides`) or
/// since #984 its driver (the cab's windows are see-through), or since #985 at a chopper's sticks (its canopy is), is drawn there whatever
/// the camera once the seat has placed it (#668, play_vehicle_seated.rs `shown`), and hidden until then, or for good where its model isn't
/// drawn in that seat (the hounds, the Shadoon, and in a hummer the hunter lord). A parked body that isn't, such a driver's or pilot's, is
/// shown only while a cutscene's camera is the picture (`cutscene_camera`: `Cutscenes::camera_shown`): it stands where it was left, as
/// everyone else does. Reloaded's own choice.
pub fn hidden(p: &Player, cutscene_camera: bool) -> bool {
    !super::vehicle_seated::shown(p) && ((parks(p) && !cutscene_camera) || super::vehicle_riders::rides(p))
}

/// The parked body set (`enter`), or cleared (a ride's end, `leave_map`).
fn set_parked(body: Option<Parked>) {
    if let Ok(mut w) = PARKED.lock() {
        *w = body;
    }
}

/// For the unit tests: `f` with `who` at the controls of a `craft`, his hips at `at` and facing `yaw` there, no other test's ride meanwhile (PARKED is the
/// process's, and they run side by side).
#[cfg(test)]
pub(super) fn with_parked(who: Who, craft: Craft, (at, yaw): (Vec3, f32), f: impl FnOnce()) {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    set_parked(Some(Parked { who, craft, seat: (at, yaw) }));
    f();
    set_parked(None);
}

/// The sound system's listener while the player is in a vehicle: the view's eye as play_vehicle_camera.rs `place_view` last placed
/// it, as a turret's (play_turret_control.rs `LISTENER`: FUN_00178c10 gives a camera whose target isn't a
/// character its own transform). None while no ride runs or before its view is placed.
static LISTENER: Mutex<Option<Vec3>> = Mutex::new(None);

/// Where the sound system hears from while the player is in a vehicle (see LISTENER): play.rs `play_sounds`,
/// play_sound_triggers.rs `listener` and play_effects.rs's blast sounds take it over the body's place.
pub fn listener() -> Option<Vec3> {
    LISTENER.lock().ok().and_then(|l| *l)
}

/// The listener set (play_vehicle_camera.rs `place_view`) or cleared (a ride's end, `leave_map`).
pub(super) fn set_listener(at: Option<Vec3>) {
    if let Ok(mut l) = LISTENER.lock() {
        if *l != at {
            *l = at;
        }
    }
}

/// Leaving the map (play.rs `end_play`: a level's end, a restart, a quit): the ride ends with it, so none
/// goes on into the next map, and the hooks start over (their times are that map's sim time).
pub fn leave_map(ctl: &mut VehicleControl) {
    if let Some(s) = ctl.session.take() {
        if std::env::var("BF_VEHICLE_LOG").is_ok() {
            println!("vehicle h_{:08x} left with the map", s.vehicle.name);
        }
    }
    *ctl = VehicleControl::default();
    set_parked(None);
    // (and its riders, #561)
    super::vehicle_riders::forget();
    set_listener(None);
    // (and a hand-back's blend still running: play_vehicle_camera.rs)
    super::vehicle_camera::forget();
}

/// A squad deathmatch's next round (#800, play_round_hummers.rs): the ride ends where it is, as at a map's end (`leave_map`: the
/// parked body, the riders, the listener and the view's blend let go), with nobody put out (the round's characters are made afresh,
/// play_match.rs `next_round`), while the hooks and the survey stay the map's (their times are its sim time, which runs on).
pub(super) fn end_ride(ctl: &mut VehicleControl) {
    let (hooks, surveyed) = (ctl.hooks.take(), ctl.surveyed);
    leave_map(ctl);
    ctl.hooks = hooks;
    ctl.surveyed = surveyed;
}

/// The ground footprint of a hummer in its own frame and how tall it is: the box round its collision
/// (`Vehicle::of`), x across (local +x the right), y up from where it stands, z along it (-z the front).
///
/// **Which end is the front is the demo's own frames' reading, not the game's footage**: the leads guessed +z (the cab's geosets sit
/// toward -z, leaving the long end at +z: todo/vehicles-research/leads.md §1.2, "shot A1 settles it", not recorded yet), but the ride's
/// start view, which looks along -z from behind, shows the tail lamps and the bed toward the camera, and a swing of the view
/// round the hummer (the right stick, 2 rad) shows the grille and the headlights at the other end: docs/play/vehicles.md, "Verified".
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hull {
    pub lo: Vec3,
    pub hi: Vec3,
}

impl Hull {
    /// The box round `points`; None for none.
    pub(super) fn of(points: impl IntoIterator<Item = Vec3>) -> Option<Hull> {
        points.into_iter().fold(None, |h: Option<Hull>, p| {
            Some(h.map_or(Hull { lo: p, hi: p }, |h| Hull { lo: h.lo.min(p), hi: h.hi.max(p) }))
        })
    }

    /// The box round this one and `other`.
    pub fn union(self, other: Hull) -> Hull {
        Hull { lo: self.lo.min(other.lo), hi: self.hi.max(other.hi) }
    }

    /// The box's eight corners.
    pub(super) fn corners(self) -> [Vec3; 8] {
        std::array::from_fn(|i| Vec3::new(if i & 1 == 0 { self.lo.x } else { self.hi.x }, if i & 2 == 0 { self.lo.y } else { self.hi.y },
                                          if i & 4 == 0 { self.lo.z } else { self.hi.z }))
    }

    /// The box's eight corners in the world, its frame standing at `place`.
    pub(super) fn corners_at(self, place: &Mat4) -> [Vec3; 8] {
        self.corners().map(|c| place.transform_point3(c))
    }
}

/// One of a vehicle's two sides: where the driver's door is (local -x, the left: **a guess**, left-hand drive;
/// the hummer's model has no seat or wheel to say) and the other one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Driver,
    Passenger,
}

impl Side {
    /// The side's words for the log (play_vehicle_boarding.rs's too: the door a mate runs to, #678).
    pub(super) fn name(self) -> &'static str {
        match self {
            Side::Driver => "driver's",
            Side::Passenger => "passenger's",
        }
    }
}

/// Where the body comes out (`Vehicle::exit_with`): its feet, the yaw that faces it out (the player's own: heading
/// (-sin, -cos)), the camera's heading (`look`: from the spot toward the door's point on the hull, so the picture the body's camera
/// cuts to has the hummer and its prompt in it and the camera sits on the open side, not jammed against the hull behind a body that
/// faces away from it: **the demo's own**; one seen from its own eyes looks on as it did in its seat, #1002: play_first_person.rs
/// `step_out`), the side it is on, whether it is one of the spots round the hummer (`round`, #635: the
/// last resort where neither door has one), how many spots were tried up to it: at each door (`tried`, the driver's first) and
/// round the hummer (`around`), the passes that found none before it (`Exit::after_failed`) counted whole; and whether the hummer lies
/// past its side (`flipped`: `Footprint::driver` +1, on its roof), its doors facing across the ground the other way round from upright.
#[derive(Clone, Copy, Debug)]
pub(super) struct Exit {
    pub feet: Vec3,
    pub yaw: f32,
    pub look: f32,
    pub side: Side,
    pub round: bool,
    pub tried: [usize; 2],
    pub around: usize,
    pub flipped: bool,
}

impl Exit {
    /// The same exit, found after `doors` earlier passes over the doors' spots and `rounds` over the `ring` spots round the hummer that found
    /// none (the dry pass before a wet one, #650; the doors' passes before the round ones, #635): each door's pass tried all of `SPOTS` on each
    /// side, which the log's "spots tried" counts too (the review of #650: a wet exit said "1 spots tried" after 20 dry ones).
    fn after_failed(mut self, doors: usize, rounds: usize, ring: usize) -> Exit {
        self.tried = self.tried.map(|t| t + doors * SPOTS.len());
        self.around += rounds * ring;
        self
    }

    /// The side's words for the log ("driver's side"): a side is its door's, which on a hummer past its side faces where the other door
    /// faced upright, so the log says so there (the test of #668: a body thrown out of a hummer on its roof, logged "on the driver's side",
    /// lay on the side the passenger's door had faced).
    pub(super) fn side_words(&self) -> String {
        let other = if self.side == Side::Driver { Side::Passenger } else { Side::Driver };
        if self.flipped {
            format!("{} side (the hummer past its side: where its {} door faced upright)", self.side.name(), other.name())
        } else {
            format!("{} side", self.side.name())
        }
    }
}

/// A hummer on the map: where the level (or the map editor, #662) puts it, the box round its collision and where its doors are
/// along it. What the prompt, the ride and the exit measure from.
#[derive(Clone, Debug)]
pub(super) struct Vehicle {
    /// the placement's name (what the level and the hooks call it: `fv_hummer_0`, hashed); `vehicle:<n>` for the map editor's
    /// `n`th one (play_placed_vehicles.rs `name_of`)
    pub name: u32,
    /// the arena's object number (`Tri::object`), what its collision is by: a level's its place in `Level::objects`, the map
    /// editor's one past them (`Arena::place_vehicle`)
    pub object: usize,
    /// its object type's archetype (the model the flight reads its hardpoints from, play_chopper.rs `Gear::of`)
    pub arch: u32,
    /// its transform as the level places it, or as the map editor put it down; where it is now is `place`
    pub rest: Mat4,
    /// the box round its collision (`Hull`)
    pub hull: Hull,
    /// the points of its collision's mesh, in its own frame: how high its body stands as it is, the liquid having to be over the highest of
    /// them to flood it (play_vehicle_liquid.rs `body_top`, #1003)
    pub solid: std::sync::Arc<[Vec3]>,
    /// the box round its drawn model, every geoset of it (the collision's where it has no model): what the ride's view keeps its
    /// eye out of with the collision's (play_vehicle_camera.rs `guard_box`, #556)
    pub drawn: Hull,
    /// the doors' centre along the hummer (local z, m): the `fv_door` geosets' (the model measures -0.42 on the
    /// real one, a little ahead of its middle)
    pub door_z: f32,
    /// its four wheels as its model draws them, from its `fv_tire`, `fv_wheel` and axle geosets (play_driving.rs `Rig::of`,
    /// #555): what it is driven on; None for a model without a tyre in each quarter (it isn't driven)
    pub rig: Option<super::driving::Rig>,
    /// the box round the collision of the burnt wreck that replaces it when it is destroyed (play_vehicle_wreck.rs, #559), in the
    /// wreck's own frame, which is the hummer's: its doors hang out past the hull's sides (x -2.41..2.27 against the hull's
    /// -1.72..1.73 on sdm_e10). Where the body is set down when the hummer dies is beyond it (`exit_wrecked`, `out_of_wreck`).
    /// None where no wreck model is loaded: the hull's alone is cleared then
    pub wreck: Option<Hull>,
}

/// What a ride is in (#562): a hummer, driven (play_driving.rs, #555), or a chopper, flown (play_chopper.rs). Kept on the usable
/// (play_usables.rs `Usable::craft`) and the ride (`Session::craft`), not on `Vehicle`, whose measure (the hull, the doors, the exit
/// spots) is the same for both. The hummers' own systems (the drive, its sound and horn, its damage and wreck, the AI, the riders, the
/// liquids, the righting) read the hummer's ride alone (`VehicleControl::riding`, `Usables::vehicles`); the chopper's are play_chopper.rs's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Craft {
    #[default]
    Hummer,
    Chopper,
}

impl Craft {
    /// The craft's word in the logs and the refusals ("the hummer is still rolling", "the chopper is still flying").
    pub(super) fn word(self) -> &'static str {
        match self {
            Craft::Hummer => "hummer",
            Craft::Chopper => "chopper",
        }
    }
}

/// The facing that has a character look along horizontal heading `h` (the player's `yaw`: heading (-sin yaw, -cos yaw)).
pub(super) fn heading_yaw(h: Vec3) -> f32 {
    (-h.x).atan2(-h.z)
}

impl Vehicle {
    /// The hummer a level's placement `o` (the `object`th object) is: the hull of its collision (its drawn model's where
    /// it has none), its doors' centre from the `fv_door` geosets (the hull's middle without them) and its wheels from the
    /// `fv_tire`, `fv_wheel` and axle ones (`Rig::of`); `wreck` is the box round its wreck's collision (`Vehicle::wreck`, the same for
    /// every hummer: `vehicle_wreck::footprint`). None for a placement whose model can't be loaded.
    fn of(object: usize, o: &Placement, game: &Game, wreck: Option<Hull>) -> Option<Vehicle> {
        Vehicle::made(o.name, object, o.archetype?, o.transform, game, wreck)
    }

    /// The hummer of archetype `arch` named `name` whose collision is the arena's object `object`, placed at `rest`, measured as `of`
    /// measures a level's: what a level's placement gives `of`, and what the map editor's object tool gives for one it puts down (#662,
    /// play_placed_vehicles.rs: its name `vehicle:<n>`, its object number the arena's next). None for a model that can't be loaded.
    pub(super) fn made(name: u32, object: usize, arch: u32, rest: Mat4, game: &Game, wreck: Option<Hull>) -> Option<Vehicle> {
        let mut body: Vec<Vec3> = vec![];
        let mut doors: Vec<Vec3> = vec![];
        let mut solid: Vec<Vec3> = vec![];
        let (mut tyres, mut rims, mut axles): (Vec<Vec3>, Vec<Vec3>, Vec<Vec3>) = (vec![], vec![], vec![]);
        if let Ok(m) = WeaponModel::load(game, arch) {
            for p in &m.parts {
                let place = Mat4::from_rotation_translation(p.rotation, p.offset);
                for g in &p.geosets {
                    let at = g.positions.iter().map(|v| place.transform_point3(Vec3::from(*v)));
                    match g.material {
                        FV_DOOR => doors.extend(at),
                        super::driving::FV_TIRE => tyres.extend(at),
                        super::driving::FV_WHEEL => rims.extend(at),
                        super::driving::FV_AXLE => axles.extend(at),
                        _ => body.extend(at),
                    }
                }
                // (the part's collision surface placed as the arena places it, `world::physics_tris`, which would load the model again)
                if let Some(s) = p.physics {
                    solid.extend(game.collision(s).into_iter().flat_map(|(t, _)| t.map(|v| place.transform_point3(v))));
                }
            }
        }
        let model = Hull::of(body.iter().chain(&doors).chain(&tyres).chain(&rims).chain(&axles).copied());
        let hull = Hull::of(solid.iter().copied()).or(model)?;
        solid.sort_by(|a, b| a.to_array().partial_cmp(&b.to_array()).unwrap_or(std::cmp::Ordering::Equal));
        solid.dedup();
        let drawn = model.unwrap_or(hull);
        let door_z = Hull::of(doors).map_or((hull.lo.z + hull.hi.z) * 0.5, |d| (d.lo.z + d.hi.z) * 0.5);
        let rig = super::driving::Rig::of(&tyres, &rims, &axles);
        Some(Vehicle { name, object, arch, rest, hull, solid: solid.into(), drawn, door_z, rig, wreck })
    }

    /// Where it is now: the arena's place for it if it is movable and has been moved (BF_TEST_MOVE_OBJECT, #553, and the map
    /// editor's selection, #187, whose `Usables::level_moved` passes a hummer's usable by, #624, as it's measured from here;
    /// driving it, play_driving.rs, #555), else where the level puts it.
    pub fn place(&self) -> Mat4 {
        world::arena().and_then(|a| a.moving_place(self.object as u32)).unwrap_or(self.rest)
    }

    /// Its hit-point record's number (`Arena::breakable`), if it has one.
    fn breakable(&self) -> Option<usize> {
        world::arena().and_then(|a| a.breakable(self.object))
    }

    /// Whether it is in the world and whole enough to be driven: not destroyed, not broken, not taken out, not fallen under the
    /// world's floor (`fallen`), not flooded (a hummer with the liquid over the top of its hull, or a hub in lava, has stalled for good: #650,
    /// #1003, play_vehicle_liquid.rs).
    pub fn usable(&self) -> bool {
        !self.fallen() && !super::vehicle_liquid::flooded(self.object as u32)
            && world::arena().is_some_and(|a| a.breakable(self.object).is_none_or(|b| !a.is_dead(b) && !a.is_broken(b) && !a.is_gone(b)))
    }

    /// Whether its own collision is in the world, at `place`: not a hummer's any more once its wreck lies there in its stead, which is an
    /// object of its own (play_vehicle_wreck.rs `wreck`; until then the wreck slides on with the hummer's), nor that of a chopper that
    /// broke, or of one taken out of the world. What a placed door finds in its way (#725, play_placed_doors.rs).
    pub(super) fn blocks(&self) -> bool {
        world::arena().is_some_and(|a| a.breakable(self.object).is_none_or(|b| {
            !a.is_broken(b) && (a.moving_place(self.object as u32).is_some() || !(a.is_dead(b) || a.is_gone(b)))
        }))
    }

    /// Whether it is under the world's floor (play_driving.rs `OUT_OF_WORLD`, the game's -500 m): driven off the level, or moved
    /// there by a hook (#555). It is driven no more there, and a ride in it ends as for one taken out of the world (`gone`).
    fn fallen(&self) -> bool {
        self.place().w_axis.y < super::driving::OUT_OF_WORLD
    }

    /// Whether it rolls, driven and not stopped yet (play_driving.rs `rolling`, #555), or is being righted (#635), or, a chopper, is off
    /// its gear (#562, play_chopper.rs `aloft`: flown, or coming down with nobody at its controls): it isn't offered to get into then, and
    /// `enter` refuses it.
    pub fn rolling(&self) -> bool {
        super::driving::rolling(self.object as u32) || super::chopper::aloft(self.object as u32)
    }

    /// Whether it hangs clear of any floor (#824): the lowest point of its hull is more than `LEVEL_WITH` over the floor under its
    /// middle, or no floor is under it. True of a chopper the editor put in the air (or moved there): `enter` and `Usable::in_front`
    /// let one be got into with no spot to come out on, its pilot coming out only after it lands. False on the ground.
    pub fn hanging(&self) -> bool {
        let (Some(a), place) = (world::arena(), self.place()) else { return false };
        let bottom = place.transform_point3(Vec3::new(0.0, self.hull.lo.y.min(0.0), 0.0));
        a.floor_below_except(bottom.x, bottom.z, bottom.y + LEVEL_WITH, world::Body::Player, &[self.object as u32])
            .is_none_or(|(y, _)| bottom.y - y > LEVEL_WITH)
    }

    /// Whether it has been taken out of the world (a destroyer-trigger, or its break's countdown ran out), or has fallen under its
    /// floor (`fallen`).
    pub(super) fn gone(&self) -> bool {
        self.fallen() || world::arena().is_none_or(|a| a.breakable(self.object).is_some_and(|b| a.is_gone(b)))
    }

    /// Whether it has been destroyed or broken (the arena's `is_dead` / `is_broken`).
    pub(super) fn wrecked(&self) -> bool {
        self.breakable().zip(world::arena()).is_some_and(|(b, a)| a.is_dead(b) || a.is_broken(b))
    }

    /// The hull's nearest point to the character at `at` across the ground, raised to the door's height (`DOOR_UP` over
    /// the hull's floor), in the world, and how far across the ground that is (0 over the hull): where the ring goes and the
    /// use line starts. `place` is where the hummer is. A tilted or overturned hummer is measured level with the world (#635,
    /// `Footprint::nearest`: from the footprint of its box, the door's height over the ground it rests on).
    pub fn approach(&self, place: Mat4, at: Vec3) -> (Vec3, f32) {
        self.footprint(place).nearest(at)
    }

    /// The point `approach` gives if the character at `at` is in reach of the hummer at `place`: within `REACH` across the
    /// ground (the target it has at `KEEP` of it, `held`: weapon_pickups.rs's tracker rule) of the hull and its hips within `HEIGHT`
    /// of the door's height. None out of it.
    pub fn reach(&self, place: Mat4, at: Vec3, held: bool) -> Option<Vec3> {
        let (point, across) = self.approach(place, at);
        let across = across * if held { KEEP } else { 1.0 };
        (across <= REACH && (point.y - at.y).abs() <= HEIGHT).then_some(point)
    }

    /// The driver's door in the world (#639, where the sound's door clunk plays): on the driver's flank of the hull (`Side::Driver`: its
    /// left, the demo's guess) at the doors' centre along it (`door_z`) and the door's height (`DOOR_UP`), the hummer at `place`.
    pub fn driver_door(&self, place: Mat4) -> Vec3 {
        place.transform_point3(Vec3::new(self.hull.lo.x, self.hull.lo.y + DOOR_UP, self.door_z))
    }

    /// Whether the line from the door's point to the character at `at` is clear of the level: the hummer's own collision is
    /// passed (the line starts on it), the rest stops it (`ray_hit_past`).
    pub fn sees(&self, at: Vec3) -> bool {
        let (from, _) = self.approach(self.place(), at);
        let to = at - from;
        ray_hit_past(from, to.normalize_or_zero(), to.length(), &[self.object as u32]).is_none()
    }

    /// How the hummer at `place` is measured for its exit, its prompt's reach and the body riding along (`Footprint`, #635).
    fn footprint(&self, place: Mat4) -> Footprint {
        Footprint::of(place, self.hull, self.door_z)
    }

    /// Where the body comes out at `place`: the driver's side first, then the passenger's, each side's spots nearest the door first,
    /// the first one `ground` accepts (it is given the spot, `Spot`: its place across the ground, the door's point beside it and the
    /// heights its floor is measured from, and gives the floor's height there if the body can stand on it). None when neither side has one.
    pub fn exit_with(&self, place: Mat4, ground: impl FnMut(&Spot) -> Option<f32>) -> Option<Exit> {
        self.exit_beyond(place, self.hull, ground)
    }

    /// `exit_with` for spots beyond the box `reach` (the hull's, or `reach_wrecked`, in the hummer's own frame) instead of the hull's sides.
    fn exit_beyond(&self, place: Mat4, reach: Hull, mut ground: impl FnMut(&Spot) -> Option<f32>) -> Option<Exit> {
        let f = self.footprint(place);
        let reach = f.boxed(reach);
        let mut tried = [0usize; 2];
        for (n, side) in [Side::Driver, Side::Passenger].into_iter().enumerate() {
            for spot in f.spots(side, reach, f.door_z) {
                tried[n] += 1;
                if let Some(y) = ground(&spot) {
                    return Some(f.exit(&spot, y, tried, 0));
                }
            }
        }
        None
    }

    /// The last resort where neither door has a spot (#635: "or any clear spot round it"): the spots round the box `reach` (`Footprint::round`,
    /// nearest the driver's door first), the first one `ground` accepts. None where none has ground.
    fn exit_round(&self, place: Mat4, reach: Hull, mut ground: impl FnMut(&Spot) -> Option<f32>) -> Option<Exit> {
        let f = self.footprint(place);
        f.round(f.boxed(reach), f.door_z, f.driver_door()).iter().enumerate().find_map(|(k, spot)| ground(spot).map(|y| f.exit(spot, y, [0, 0], k + 1)))
    }

    /// How many spots round the box `reach` the hummer at `place` has (`Footprint::round`): what a pass of them that found none adds to the
    /// log's count (`Exit::after_failed`).
    fn ring(&self, place: Mat4, reach: Hull) -> usize {
        let f = self.footprint(place);
        f.round(f.boxed(reach), f.door_z, f.driver_door()).len()
    }

    /// What a destroyed hummer's surroundings must be clear of: the box round its hull and its wreck's collision (`wreck`), whose doors
    /// hang out past the hull's sides. The hull's alone where there is no wreck's.
    fn reach_wrecked(&self) -> Hull {
        self.wreck.map_or(self.hull, |w| self.hull.union(w))
    }

    /// `exit_with` on the arena (`ground_at`: dry ground only), the hummer where it is now, and where neither door has a spot the spots round
    /// it (#635): whether anyone can get out of it onto dry ground. What `ride_along` puts the parked body back on while the hummer moves (the
    /// body isn't taken into a liquid unseen, #650); the prompt and the ride's start ask `exit_anywhere`.
    pub fn exit(&self) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        let dry = self.ground(&a, Floor::Dry);
        self.exit_with(place, &dry).or_else(|| self.exit_round(place, self.hull, &dry).map(|e| e.after_failed(1, 0, 0)))
    }

    /// `exit`, then where no spot at either door has dry ground the same spots with a liquid over them (#650, the product owner's rule: the
    /// driver is put out onto the water, the sludge or the lava if need be, and wades as on foot), then the spots round the hummer, dry and
    /// then wet (#635): whether anyone can get out of it, for the prompt (it is offered only where this is Some) and the ride's start. A flooded
    /// hummer isn't offered or entered (`usable`): its last pass is `exit_among`'s.
    pub fn exit_anywhere(&self) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_dry_or_wet(place, &[], self.ground(&a, Floor::Dry), self.ground(&a, Floor::Wet))
    }

    /// `exit_anywhere`, passing over the spots another character stands on (`crowded`): `others` are the hips (`Player::position`) of the
    /// characters in the world but the one coming out. Where every spot the ground accepts is crowded the first of them is taken,
    /// as `exit` gives it (a crowd never refuses the press: `collide` pushes the leaver clear). The spot the body comes out on: the
    /// dry ground's at a door if any has it, else a door's spot on the water (#650), else a spot round the hummer, dry and then wet (#635);
    /// and for a **flooded** hummer, whose driver is not kept in it, else a spot on a floor the others refuse (`Floor::Last`). None where
    /// nothing has ground (the press is refused for any hummer but a flooded one, whose body then stays where it is parked: `control`).
    pub fn exit_among(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        let flooded = super::vehicle_liquid::flooded(self.object as u32);
        self.exit_passes(place, others, flooded, self.ground(&a, Floor::Dry), self.ground(&a, Floor::Wet), self.ground(&a, Floor::Last))
    }

    /// `exit_among` with the doors' spots walled (BF_TEST_VEHICLE_WALLED=doors, #635): the spots round the hummer alone, in the same passes
    /// (dry, wet, and for a flooded hummer the last), counted after the doors' that found none.
    pub fn exit_round_among(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        let flooded = super::vehicle_liquid::flooded(self.object as u32);
        let round = |floor: Floor| {
            let ground = self.ground(&a, floor);
            move |s: &Spot| if s.round { ground(s) } else { None }
        };
        self.exit_passes(place, others, flooded, round(Floor::Dry), round(Floor::Wet), round(Floor::Last))
    }

    /// `exit_dry_or_wet`, and where no spot has even the water's ground and the hummer `flooded` (#650: its engine is dead for good, so its
    /// driver is not kept in it), the doors' spots once more with the ground `last` (`Floor::Last`: the floor level and flat enough no longer
    /// asked for, the body's room and the line from the door still), then the spots round it with it (#635). A hummer that hasn't flooded has
    /// no last pass: it refuses the press as it did.
    fn exit_passes(&self, place: Mat4, others: &[Vec3], flooded: bool, dry: impl Fn(&Spot) -> Option<f32>, wet: impl Fn(&Spot) -> Option<f32>,
                   last: impl Fn(&Spot) -> Option<f32>) -> Option<Exit> {
        self.exit_dry_or_wet(place, others, dry, wet).or_else(|| flooded.then(|| {
            let ring = self.ring(place, self.hull);
            self.exit_avoiding(place, self.hull, others, &last).map(|e| e.after_failed(2, 2, ring))
                .or_else(|| self.round_avoiding(place, self.hull, others, &last).map(|e| e.after_failed(3, 2, ring)))
        }).flatten())
    }

    /// The ground test `exit_with` takes, on the arena `a` (`ground_in`), as strict as `floor` says: each spot carries the heights its floor
    /// is measured from (`Spot::level`).
    fn ground<'a>(&self, a: &'a world::Arena, floor: Floor) -> impl Fn(&Spot) -> Option<f32> + 'a {
        let object = self.object as u32;
        move |spot| ground_in(a, object, spot, floor)
    }

    /// `exit_avoiding` with the ground `dry`, and where no door's spot has it the ground `wet` (#650: `ground` with the liquid allowed): a spot
    /// on the water is only the last resort at the doors, so a dry one at the other door, or a farther one on the same side, is taken before it.
    /// Where neither door has a spot of either, the spots round the hummer the same way, dry and then wet (#635): the doors' come first, so a
    /// hummer whose doors have the water's ground puts its driver out there as #650 did.
    fn exit_dry_or_wet(&self, place: Mat4, others: &[Vec3], dry: impl Fn(&Spot) -> Option<f32>, wet: impl Fn(&Spot) -> Option<f32>) -> Option<Exit> {
        self.exit_avoiding(place, self.hull, others, &dry)
            .or_else(|| self.exit_avoiding(place, self.hull, others, &wet).map(|e| e.after_failed(1, 0, 0)))
            .or_else(|| {
                let ring = self.ring(place, self.hull);
                self.round_avoiding(place, self.hull, others, &dry).map(|e| e.after_failed(2, 0, ring))
                    .or_else(|| self.round_avoiding(place, self.hull, others, &wet).map(|e| e.after_failed(2, 1, ring)))
            })
    }

    /// Where the body comes out when the hummer has been destroyed (`End::Wrecked`, #559): `exit_among` with the spots beyond what
    /// the wreck that replaces it reaches (`reach_wrecked`), not its hull's sides: the wreck's doors hang out past them, and its
    /// collision, put in the next frame, would stand across a body set down at the hull's spot (BLOCKING 1 of #559's review: the
    /// rider landed 0.25 m inside the driver's door). Where neither side has ground beyond the wreck's reach the hull's spots are the
    /// answer, as `exit_among` gives them. **Dry ground first, then the water** (#650): only where no spot at all has dry ground, a hummer
    /// destroyed in a liquid puts its driver out on the water, as A does (`exit_dry_or_wet`); then the spots round the wreck's reach (#635);
    /// where no spot has ground at all the body stays where it is parked (None: `leave`).
    pub fn exit_wrecked(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_wrecked_dry_or_wet(place, others, self.ground(&a, Floor::Dry), self.ground(&a, Floor::Wet))
    }

    /// `exit_wrecked` with the grounds given (`ground`: `dry`, and `wet` with a liquid allowed over the spot): the spots beyond the wreck's
    /// reach and then the hull's with the dry ground, and only where neither has a spot the same two passes with the wet (#650); then the
    /// spots round the wreck's reach, dry and then wet (#635). The dry outcome of every hummer on dry land is what it was.
    fn exit_wrecked_dry_or_wet(&self, place: Mat4, others: &[Vec3], dry: impl Fn(&Spot) -> Option<f32>, wet: impl Fn(&Spot) -> Option<f32>) -> Option<Exit> {
        let reach = self.reach_wrecked();
        let beyond = |ground: &dyn Fn(&Spot) -> Option<f32>| {
            self.exit_avoiding(place, reach, others, ground).or_else(|| self.exit_avoiding(place, self.hull, others, ground))
        };
        beyond(&dry).or_else(|| beyond(&wet).map(|e| e.after_failed(2, 0, 0))).or_else(|| {
            let ring = self.ring(place, reach);
            self.round_avoiding(place, reach, others, &dry).map(|e| e.after_failed(4, 0, ring))
                .or_else(|| self.round_avoiding(place, reach, others, &wet).map(|e| e.after_failed(4, 1, ring)))
        })
    }

    /// `exit_among` with the ground given as `exit_with` takes it, the spots beyond the box `reach`: the first spot `ground` accepts that
    /// no one of `others` is on, else the first it accepts.
    fn exit_avoiding(&self, place: Mat4, reach: Hull, others: &[Vec3], ground: impl Fn(&Spot) -> Option<f32>) -> Option<Exit> {
        self.exit_beyond(place, reach, |s| ground(s).filter(|&y| !crowded(others, s.at, y)))
            .or_else(|| self.exit_beyond(place, reach, &ground))
    }

    /// `exit_avoiding` for the spots round the box `reach` (`exit_round`, #635): the first that `ground` accepts and no one of `others` is on,
    /// else the first it accepts.
    fn round_avoiding(&self, place: Mat4, reach: Hull, others: &[Vec3], ground: impl Fn(&Spot) -> Option<f32>) -> Option<Exit> {
        self.exit_round(place, reach, |s| ground(s).filter(|&y| !crowded(others, s.at, y)))
            .or_else(|| self.exit_round(place, reach, &ground))
    }

    /// Whether a character whose feet are at `feet` stands where the wreck that replaces the hummer at `place` could reach it (#559):
    /// inside `reach_wrecked`'s box grown by a body's radius, at a height the box reaches. Only the cheap first test: the box is the
    /// bounding box of the wreck's collision, most of which is inside the hull's (on sdm_e10 only two door fins reach beyond it, at the
    /// doors' z), so what is near it is measured against the collision's own triangles (play_vehicle_wreck.rs `body_gap`).
    pub fn near_wreck(&self, place: Mat4, feet: Vec3) -> bool {
        near_box(place, self.reach_wrecked(), feet, 0.0)
    }

    /// Whether a character whose feet are at `feet` stands where the hull of the hummer, upright at `place`, is (#635: a righted hummer
    /// landing, play_vehicle_righting.rs `clear_the_landing`): its body reaching more than `HULL_SLACK` into the hull's box, at a height the
    /// box reaches. The hull's box is the box of the hummer's own collision, which fills most of it (the bed's and the bonnet's tops are
    /// under the roof's).
    pub fn near_hull(&self, place: Mat4, feet: Vec3) -> bool {
        near_box(place, self.hull, feet, HULL_SLACK)
    }

    /// Where a character whose feet are at `feet`, one the wreck's collision overlaps (the caller's test: `near_wreck`, then the
    /// triangles), goes when the wreck that replaces the hummer is put in at `place` (#559): the nearest spot beyond the wreck's reach
    /// on the side it is nearer to, then the other (`SPOTS`, along the character's own place along the wreck instead of the doors'), that
    /// `ground_at` accepts and no one of `others` stands on (their hips), the floor measured from the character's own feet; None where no
    /// spot has ground. Where no spot has dry ground the same spots are tried with a liquid allowed over them (`Floor::Wet`, #650: a
    /// character the wreck of a hummer in a pond overlaps is set down on the water, as the rider is by `exit_wrecked`), and then the spots
    /// round the wreck's reach, nearest the character first, dry and then wet (#635). Measured level with the world for a wreck on its
    /// side or roof (`Footprint`). **The demo's own**: the game puts no wreck down.
    pub fn out_of_wreck(&self, place: Mat4, feet: Vec3, others: &[Vec3]) -> Option<Vec3> {
        self.out_of(place, self.reach_wrecked(), feet, others)
    }

    /// `out_of_wreck` for a character the hull of the hummer stands on, the hummer upright at `place` (#635: a righted hummer landing,
    /// play_vehicle_righting.rs `clear_the_landing`): the spots beyond the hull's box.
    pub fn out_of_hull(&self, place: Mat4, feet: Vec3, others: &[Vec3]) -> Option<Vec3> {
        self.out_of(place, self.hull, feet, others)
    }

    /// `out_of_wreck` and `out_of_hull`: the spots beyond the box `reach` (in the hummer's own frame).
    fn out_of(&self, place: Mat4, reach: Hull, feet: Vec3, others: &[Vec3]) -> Option<Vec3> {
        let f = self.footprint(place);
        let reach = f.boxed(reach);
        let local = f.frame.inverse().transform_point3(feet);
        let a = world::arena()?;
        let nearer = if (local.x - (reach.lo.x + reach.hi.x) * 0.5) * f.driver > 0.0 { Side::Driver } else { Side::Passenger };
        let other = if nearer == Side::Driver { Side::Passenger } else { Side::Driver };
        // (the floor is measured from the character's own feet, not the hummer's ground)
        let own = |s: Spot| Spot { level: [feet.y; 2], ..s };
        let sides: Vec<Spot> = [nearer, other].into_iter().flat_map(|side| f.spots(side, reach, local.z)).map(own).collect();
        let ring: Vec<Spot> = f.round(reach, local.z, Vec2::new(local.x, local.z)).into_iter().map(own).collect();
        let out = [(&sides, Floor::Dry), (&sides, Floor::Wet), (&ring, Floor::Dry), (&ring, Floor::Wet)].into_iter().find_map(|(spots, floor)| spots.iter().find_map(|s| {
            ground_in(&a, self.object as u32, s, floor).filter(|&y| !crowded(others, s.at, y)).map(|y| Vec3::new(s.at.x, y, s.at.y))
        }));
        out
    }

    /// The spot beside `side`'s door that a squad mate on its way to get in runs to (#678, play_vehicle_boarding.rs), the hummer where it is
    /// now: the first of that side's spots with dry ground (`ground_at`) that no one of `others` (their hips) stands on (`crowded`), as the
    /// exit search takes them for a body coming out (`door_spot_with`); its feet. Where neither door has a spot with dry ground, the same on
    /// the water (#1003: a wading hummer's mates come to a door through the liquid, as its driver gets out onto it), but not in a liquid that
    /// burns (play_liquids.rs `burns_standing`): the AI walks into none, and a mate sent there would stand at its shore. None where the side
    /// has none: that door isn't free.
    pub fn door_spot(&self, side: Side, others: &[Vec3]) -> Option<Vec3> {
        let a = world::arena()?;
        let wet = self.ground(&a, Floor::Wet);
        let cool = |s: &Spot| wet(s).filter(|&y| !super::liquids::burns_standing(&a, Vec3::new(s.at.x, y, s.at.y)));
        self.door_spot_dry_or_wet(self.place(), side, others, self.ground(&a, Floor::Dry), cool)
    }

    /// `door_spot` with the grounds given (`ground`: `dry`, and `wet` with a liquid allowed over the spot): the wet ones only where neither
    /// door has a spot of the dry, whoever stands on it (so a dry door that is only crowded is waited for, as before).
    fn door_spot_dry_or_wet(&self, place: Mat4, side: Side, others: &[Vec3], dry: impl Fn(&Spot) -> Option<f32>, wet: impl Fn(&Spot) -> Option<f32>) -> Option<Vec3> {
        let free = |ground: &dyn Fn(&Spot) -> Option<f32>, s: &Spot| ground(s).filter(|&y| !crowded(others, s.at, y));
        if [Side::Driver, Side::Passenger].into_iter().any(|side| self.door_spot_with(place, side, &dry).is_some()) {
            self.door_spot_with(place, side, |s| free(&dry, s))
        } else {
            self.door_spot_with(place, side, |s| free(&wet, s))
        }
    }

    /// The first of `side`'s spots at `place` (`Footprint::spots` beyond the hull's side along the doors' centre, nearest the door first:
    /// `SPOTS`, the exit's own) that `ground` accepts, its feet on the floor `ground` gives; None where it accepts none.
    fn door_spot_with(&self, place: Mat4, side: Side, ground: impl Fn(&Spot) -> Option<f32>) -> Option<Vec3> {
        let f = self.footprint(place);
        // (in a binding: the spots' iterator borrows `f`, which a tail expression would outlive)
        let spot = f.spots(side, f.boxed(self.hull), f.door_z).find_map(|s| ground(&s).map(|y| Vec3::new(s.at.x, y, s.at.y)));
        spot
    }

    /// The hummer at `place` across the ground (`Ground`, #678: what play_vehicle_boarding.rs takes a squad mate round to its door): the
    /// footprint of its box as its exit spots are laid out round it (`Footprint`, level with the world since #635).
    pub fn ground_box(&self, place: Mat4) -> Ground {
        let f = self.footprint(place);
        let at = |x: f32, z: f32| {
            let p = f.frame.transform_point3(Vec3::new(x, 0.0, z));
            Vec2::new(p.x, p.z)
        };
        let (lo, hi) = (f.hull.lo, f.hull.hi);
        let (corner, across, along) = (at(lo.x, lo.z), at(hi.x, lo.z), at(lo.x, hi.z));
        let (across, along) = (across - corner, along - corner);
        Ground { middle: corner + (across + along) * 0.5, out: across.normalize_or_zero() * f.driver, ahead: -along.normalize_or_zero(),
                 half: Vec2::new(across.length(), along.length()) * 0.5 }
    }

    /// What each side's exit is on the arena as it is (the driver's first), for the log: the first door's spot `ground_at` accepts on
    /// each side (its feet), None for a side with none.
    fn survey(&self) -> [Option<Vec3>; 2] {
        let (Some(a), place) = (world::arena(), self.place()) else { return [None; 2] };
        let f = self.footprint(place);
        [Side::Driver, Side::Passenger].map(|side| f.spots(side, f.hull, f.door_z).find_map(|s| ground_at(&a, self.object as u32, &s).map(|y| Vec3::new(s.at.x, y, s.at.y))))
    }
}

/// How near the world's up a hummer's own up has to be (the cosine of the angle between them, cos 1 degree) for it to be measured in its own
/// frame, as before #635 (`Footprint::of`): **the demo's own**. Within it the footprint of its box and the ground it rests on are its hull's
/// and its origin's height to 4 cm (its 2.26 m height x sin 1 degree at the roof's edge; a far spot's 2.9 m from its origin x sin 1 degree),
/// so a hummer standing level comes out where it always did, to the bit (a ride's frames as main's); past it the exit, the prompt's reach and
/// the body riding along are measured level with the world.
const LEVEL_UP: f32 = 0.999_847_7;

/// A hummer measured level with the world (#635: one tilted across a slope, on its side or on its roof, whose own frame has its sides up in
/// the air or in the ground): what its exit spots, its prompt's reach and the body riding along are laid out in. `frame` is turned about
/// the world's up alone, its z along the hummer's length (along its width, its x, where the length stands more than 45 degrees from level),
/// at the hummer's origin; `hull` the box round the hull's eight corners in that frame (its footprint across the ground, and its height);
/// `door_z` the doors' centre along it; `driver` which way the driver's door faces across it (-1 the frame's -x, as an upright hummer's;
/// +1 its +x, for a hummer past its side, on its roof); `rest` the ground it rests on (`Rest`). A hummer within `LEVEL_UP` of upright is its
/// own frame, its box its hull and its ground its origin's height (`rest` None), exactly as before #635. **The demo's own**: the game has no
/// vehicle to get out of.
#[derive(Clone, Copy, Debug)]
struct Footprint {
    frame: Mat4,
    hull: Hull,
    door_z: f32,
    driver: f32,
    rest: Option<Rest>,
    /// where the hummer is (`boxed` measures its other boxes in the frame: the wreck's reach)
    place: Mat4,
}

/// The ground a tilted or overturned hummer rests on (`Footprint::rest`): the plane of the face of its box it lies on, the one whose outward
/// normal points the most down (the floor pan on its wheels, a flank on its side, the roof on its roof), as that plane's up normal and its
/// face's middle; and the height of the box's lowest corner. What the floor beside it is measured from (`Footprint::levels`), and the ground
/// a righted hummer's wheels are looked for on (play_vehicle_righting.rs `Flip::new`). **The demo's own.**
#[derive(Clone, Copy, Debug)]
pub(super) struct Rest {
    normal: Vec3,
    point: Vec3,
    pub lowest: f32,
}

impl Rest {
    /// The ground the box `hull` (in its own frame) rests on at `place` (see the struct).
    pub(super) fn of(place: Mat4, hull: Hull) -> Rest {
        let middle = (hull.lo + hull.hi) * 0.5;
        // (the face it lies on: of the box's six, the one whose outward normal points the most down)
        let faces = [(Vec3::NEG_X, Vec3::new(hull.lo.x, middle.y, middle.z)), (Vec3::X, Vec3::new(hull.hi.x, middle.y, middle.z)),
                     (Vec3::NEG_Y, Vec3::new(middle.x, hull.lo.y, middle.z)), (Vec3::Y, Vec3::new(middle.x, hull.hi.y, middle.z)),
                     (Vec3::NEG_Z, Vec3::new(middle.x, middle.y, hull.lo.z)), (Vec3::Z, Vec3::new(middle.x, middle.y, hull.hi.z))];
        let (out, point) = faces.into_iter().map(|(n, c)| (place.transform_vector3(n).normalize_or_zero(), place.transform_point3(c)))
            .min_by(|a, b| a.0.y.total_cmp(&b.0.y)).unwrap_or((Vec3::NEG_Y, place.w_axis.truncate()));
        let lowest = hull.corners().iter().map(|c| place.transform_point3(*c).y).fold(f32::MAX, f32::min);
        Rest { normal: -out, point, lowest }
    }

    /// The plane's height at `at` (x, z across the ground). The normal of a box's most downward face is at least 0.577 up (1 / sqrt 3).
    pub(super) fn height(&self, at: Vec2) -> f32 {
        let n = self.normal;
        self.point.y - (n.x * (at.x - self.point.x) + n.z * (at.y - self.point.z)) / n.y.max(1e-3)
    }
}

impl Footprint {
    /// The hummer whose hull is `hull` (its own frame) and doors' centre `door_z`, at `place` (see the struct).
    fn of(place: Mat4, hull: Hull, door_z: f32) -> Footprint {
        let up = place.transform_vector3(Vec3::Y).normalize_or_zero();
        if up.y >= LEVEL_UP {
            return Footprint { frame: place, hull, door_z, driver: -1.0, rest: None, place };
        }
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let (across, along) = (flat(place.transform_vector3(Vec3::X)), flat(place.transform_vector3(Vec3::Z)));
        // (the frame's z along the hummer's length, or its x across its width where the length stands more than 45 degrees from level: a
        // hummer on its nose; the width is then within 45 degrees of level. A hummer on its roof, whose width lies as level as its length,
        // keeps its length's, as one on its side does)
        let yaw = if along.length_squared() >= 0.5 { along.x.atan2(along.z) } else { (-across.z).atan2(across.x) };
        let frame = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), place.w_axis.truncate());
        let to = frame.inverse() * place;
        let middle = (hull.lo + hull.hi) * 0.5;
        let boxed = Hull::of(hull.corners().map(|c| to.transform_point3(c))).unwrap_or(hull);
        let door_z = to.transform_point3(Vec3::new(middle.x, middle.y, door_z)).z;
        // (the driver's door, the hummer's -x, faces the frame's -x but on a hummer past its side; one on its side, its doors facing up and
        // down, keeps the -x, whichever way the last float of its turn leans)
        let driver = if to.transform_vector3(Vec3::NEG_X).x > 1e-3 { 1.0 } else { -1.0 };
        Footprint { frame, hull: boxed, door_z, driver, rest: Some(Rest::of(place, hull)), place }
    }

    /// Another box of the hummer's (`local`, in its own frame: the wreck's reach) as this frame has it: the box round its corners; the box itself
    /// for a level hummer.
    fn boxed(&self, local: Hull) -> Hull {
        if self.rest.is_none() {
            return local;
        }
        let to = self.frame.inverse() * self.place;
        Hull::of(local.corners().map(|c| to.transform_point3(c))).unwrap_or(local)
    }

    /// The heights a floor at `at` (x, z across the ground) is measured from (`Floor::fits`, `ground_in`): the ground the hummer rests on there
    /// (the plane of the face it lies on, `Rest`: a hummer across a slope has the slope's own height there) and its lowest corner (a hummer
    /// propped on a rock has its face's plane in the air and its lowest corner on the ground); a floor near either is level with it. A level
    /// hummer's two are its origin's height, as before #635, or its hull's lowest point where the hull reaches under its origin (#824: the
    /// transport chopper's collision sits on its hull's bottom, 2.27 m under the origin the editor placed it by).
    fn levels(&self, at: Vec2) -> [f32; 2] {
        match self.rest {
            None => [self.frame.w_axis.y + self.hull.lo.y.min(0.0); 2],
            Some(r) => [r.height(at), r.lowest],
        }
    }

    /// The point at (x, z) of the frame at the door's height: `DOOR_UP` over the hull's floor for a level hummer (as before #635), else over the
    /// higher of its two heights there (`levels`), so the line it starts never starts in the ground. Where a line to a spot starts, and the
    /// prompt's ring.
    fn point(&self, x: f32, z: f32) -> Vec3 {
        match self.rest {
            None => self.frame.transform_point3(Vec3::new(x, self.hull.lo.y + DOOR_UP, z)),
            Some(_) => {
                let p = self.frame.transform_point3(Vec3::new(x, 0.0, z));
                let [a, b] = self.levels(Vec2::new(p.x, p.z));
                Vec3::new(p.x, a.max(b) + DOOR_UP, p.z)
            }
        }
    }

    /// Which way `side`'s door faces across the frame: -1 its -x, +1 its +x.
    fn sign(&self, side: Side) -> f32 {
        if side == Side::Driver { self.driver } else { -self.driver }
    }

    /// The driver's door's point on the footprint (x, z of the frame): what the spots round the hummer are tried nearest to.
    fn driver_door(&self) -> Vec2 {
        Vec2::new(if self.driver < 0.0 { self.hull.lo.x } else { self.hull.hi.x }, self.door_z)
    }

    /// The spots `side` has (`SPOTS`, nearest the door first) beyond the box `reach` (this frame's: the hull's, or the wreck's reach with it)
    /// along `z` (the doors' centre, or a character's own place along the wreck), each with the door's point on the hull's side abreast of
    /// it, at the door's height (`point`), and the heights its floor is measured from (`levels`).
    fn spots(&self, side: Side, reach: Hull, z: f32) -> impl Iterator<Item = Spot> + '_ {
        let s = self.sign(side);
        let (face, beyond) = if s < 0.0 { (self.hull.lo.x, reach.lo.x) } else { (self.hull.hi.x, reach.hi.x) };
        SPOTS.iter().map(move |&(out, along)| {
            let z = z + along;
            let p = self.frame.transform_point3(Vec3::new(beyond + s * out, 0.0, z));
            let at = Vec2::new(p.x, p.z);
            Spot { at, door: self.point(face, z), level: self.levels(at), side, round: false }
        })
    }

    /// The spots round the box `reach` (#635, the last resort where neither door has a spot): two rows, `OUT` and `OUT_FAR` beyond it, along
    /// both sides (but the stretch the doors' `spots` take along `z`), across both ends and out from its four corners, at most `ALONG` apart;
    /// nearest `from` (x, z of the frame) first, each with the line from the hull's nearest point to it at the door's height. **The demo's own.**
    fn round(&self, reach: Hull, z: f32, from: Vec2) -> Vec<Spot> {
        let (lo, hi) = (reach.lo, reach.hi);
        let mut ring: Vec<Vec2> = vec![];
        for out in [OUT, OUT_FAR] {
            let n = ((hi.z - lo.z) / ALONG).ceil().max(1.0) as usize;
            for i in 0..=n {
                let k = lo.z + (hi.z - lo.z) * i as f32 / n as f32;
                if (k - z).abs() > 2.0 * ALONG + 1e-3 {
                    ring.extend([Vec2::new(lo.x - out, k), Vec2::new(hi.x + out, k)]);
                }
            }
            let m = ((hi.x - lo.x) / ALONG).ceil().max(1.0) as usize;
            for i in 0..=m {
                let k = lo.x + (hi.x - lo.x) * i as f32 / m as f32;
                ring.extend([Vec2::new(k, lo.z - out), Vec2::new(k, hi.z + out)]);
            }
            let d = out * std::f32::consts::FRAC_1_SQRT_2;
            ring.extend([Vec2::new(lo.x - d, lo.z - d), Vec2::new(hi.x + d, lo.z - d), Vec2::new(lo.x - d, hi.z + d), Vec2::new(hi.x + d, hi.z + d)]);
        }
        // (a stable sort: spots as near as each other keep the order above)
        ring.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        let middle = (self.hull.lo.x + self.hull.hi.x) * 0.5;
        ring.into_iter().map(|q| {
            let p = self.frame.transform_point3(Vec3::new(q.x, 0.0, q.y));
            let at = Vec2::new(p.x, p.z);
            let door = self.point(q.x.clamp(self.hull.lo.x, self.hull.hi.x), q.y.clamp(self.hull.lo.z, self.hull.hi.z));
            let side = if (q.x - middle) * self.driver > 0.0 { Side::Driver } else { Side::Passenger };
            Spot { at, door, level: self.levels(at), side, round: true }
        }).collect()
    }

    /// The box's nearest point to the character at `at` across the ground, at the door's height (`point`), and how far across the ground
    /// that is (0 over the box): `Vehicle::approach`.
    fn nearest(&self, at: Vec3) -> (Vec3, f32) {
        let p = self.frame.inverse().transform_point3(at);
        let (x, z) = (p.x.clamp(self.hull.lo.x, self.hull.hi.x), p.z.clamp(self.hull.lo.z, self.hull.hi.z));
        (self.point(x, z), Vec2::new(p.x - x, p.z - z).length())
    }

    /// The exit at `spot` on a floor at height `y`, with the counts given: the body facing out (a door's spot along its side's way across
    /// the frame, a spot round the hummer away from the hull's nearest point) and the camera looking back at the door's point (`Exit::look`).
    fn exit(&self, spot: &Spot, y: f32, tried: [usize; 2], around: usize) -> Exit {
        let out = if spot.round {
            Vec3::new(spot.at.x - spot.door.x, 0.0, spot.at.y - spot.door.z)
        } else {
            self.frame.transform_vector3(Vec3::new(self.sign(spot.side), 0.0, 0.0))
        };
        let to_door = Vec3::new(spot.door.x - spot.at.x, 0.0, spot.door.z - spot.at.y);
        Exit { feet: Vec3::new(spot.at.x, y, spot.at.y), yaw: heading_yaw(out), look: heading_yaw(to_door), side: spot.side, round: spot.round, tried, around,
               flipped: self.driver > 0.0 }
    }
}

/// A place the body may be set down on (`Footprint::spots`, `Footprint::round`), as the ground test is given it (`Vehicle::exit_with`):
/// where it is across the ground (`at`: x, z), the point on the hull's box at the door's height the line to it starts from (`door`), the
/// heights its floor is measured from (`level`: `Footprint::levels`; a character's own feet for `out_of_wreck`), the side of the hummer it is
/// on, and whether it is one of the spots round the hummer (`round`, #635) rather than a door's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub at: Vec2,
    pub door: Vec3,
    pub level: [f32; 2],
    pub side: Side,
    pub round: bool,
}

/// A hummer across the ground (`Vehicle::ground_box`, #678): the footprint of its box as its exit spots are laid out round it
/// (`Footprint`), as its middle (x, z), the unit way across it that its driver's door faces (`out`), the unit way along it toward its
/// front (`ahead`, its -z) and half its width and half its length (m). What play_vehicle_boarding.rs takes a squad mate round to a door;
/// **the demo's own** measure, as the exit's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ground {
    pub middle: Vec2,
    pub out: Vec2,
    pub ahead: Vec2,
    pub half: Vec2,
}

impl Ground {
    /// `p` (x, z) measured from the footprint's middle: how far toward the driver's side (x) and toward the front (y).
    pub fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.middle;
        Vec2::new(d.dot(self.out), d.dot(self.ahead))
    }

    /// The point (x, z) that is `l` from the middle in the measure `local` gives.
    pub fn world(&self, l: Vec2) -> Vec2 {
        self.middle + self.out * l.x + self.ahead * l.y
    }
}

/// How strict the floor under an exit spot is (`ground_in`): the three passes a ride's end tries in turn, each one only where the one
/// before it found no spot at all (#650).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Floor {
    /// dry ground, level with the hummer (`LEVEL_WITH`) and flatter than `FLAT_ENOUGH`: the exit the ride has always had
    Dry,
    /// the same with a liquid over the spot allowed: the body is put out onto the water, the sludge or the lava, and wades there as on
    /// foot (the product owner's rule, #650)
    Wet,
    /// a flooded hummer's last resort (#650: its engine is dead for good, so its driver is not kept in it): a liquid allowed, and a
    /// floor up to `LAST_LEVEL` over or under the hummer, of any slope `Arena::floor_below` gives (the game's own 65 degrees, normal y
    /// over cos 65) where the first two want 1 m and 45 degrees; the body's room (`Arena::clear`) and the line from the door still hold
    Last,
}

impl Floor {
    /// How far over or under the hummer's height (`ref_y`) a floor can be.
    fn level(self) -> f32 {
        if self == Floor::Last { LAST_LEVEL } else { LEVEL_WITH }
    }

    /// The least normal y a floor can have (the flattest-as-a-wall it is set down on): `Last` takes what `Arena::floor_below` gives.
    fn flat(self) -> f32 {
        if self == Floor::Last { 0.0 } else { FLAT_ENOUGH }
    }

    /// Whether a liquid can be over the floor.
    fn wet(self) -> bool {
        self != Floor::Dry
    }

    /// Whether a floor at height `g` with normal `n` is one a body is set down on for a hummer at height `ref_y`.
    fn fits(self, g: f32, n: Vec3, ref_y: f32) -> bool {
        (g - ref_y).abs() <= self.level() && n.y >= self.flat()
    }
}

/// The floor the body can be set down on at `spot`: the floor within `LEVEL_WITH` of either of the heights it is measured from
/// (`Spot::level`: the hummer's height, or since #635 the ground a tilted hummer rests on and its lowest corner) and flatter than
/// `FLAT_ENOUGH`, no liquid over it, `Arena::clear` for a body standing on it (the player's: its radius, height and step), and nothing but the
/// hummer's own collision (`object`) between the door's point and the body's chest there. Its height; None where any of it fails.
fn ground_at(a: &world::Arena, object: u32, spot: &Spot) -> Option<f32> {
    ground_in(a, object, spot, Floor::Dry)
}

/// `ground_at` with the strictness of `floor`: a liquid allowed over the floor (`Floor::Wet`, #650: a character wades there as on foot, the
/// game's characters walking on a liquid's bed: play_liquids.rs), and for a flooded hummer's last pass a floor further from the hummer's
/// height and steeper (`Floor::Last`). The rest of the tests are the same. The floor is looked for down from the higher of the spot's two
/// heights and `floor`'s reach over it.
fn ground_in(a: &world::Arena, object: u32, spot: &Spot, floor: Floor) -> Option<f32> {
    let (at, [over, low]) = (spot.at, spot.level);
    let (g, n) = a.floor_below(at.x, at.y, over.max(low) + floor.level(), world::Body::Player)?;
    if !(floor.fits(g, n, over) || floor.fits(g, n, low)) || (!floor.wet() && a.liquid_at(at.x, at.y, g).is_some()) {
        return None;
    }
    if !a.clear(at, BODY_RADIUS, g, g + BODY_HEIGHT, STEP_UP, world::Mover::Player) {
        return None;
    }
    let to = Vec3::new(at.x, g + CHEST, at.y) - spot.door;
    (to.length() < 1e-4 || ray_hit_past(spot.door, to.normalize(), to.length(), &[object]).is_none()).then_some(g)
}

/// Whether a character whose feet are at `feet` stands where the box `reach` (in the frame of `place`) reaches (`Vehicle::near_wreck`,
/// `Vehicle::near_hull`): its body (a body's radius round its feet, up to `BODY_HEIGHT` over them) reaching more than `slack` into the
/// box across the ground, and within the box's height.
fn near_box(place: Mat4, reach: Hull, feet: Vec3, slack: f32) -> bool {
    let local = place.inverse().transform_point3(feet);
    let grow = BODY_RADIUS - slack;
    let across = |lo: f32, hi: f32, v: f32| v > lo - grow && v < hi + grow;
    across(reach.lo.x, reach.hi.x, local.x) && across(reach.lo.z, reach.hi.z, local.z) && local.y + BODY_HEIGHT > reach.lo.y && local.y < reach.hi.y
}

/// Whether the spot at `at` (across the ground) on a floor at height `y` has another character on it: any of `others` (their hips,
/// `Player::position`) within `CROWD` of it across the ground and with its feet within a body's height of the floor there
/// (not the floor a storey above or below).
fn crowded(others: &[Vec3], at: Vec2, y: f32) -> bool {
    others.iter().any(|o| Vec2::new(o.x, o.z).distance(at) < CROWD && (o.y + GROUND - y).abs() < BODY_HEIGHT)
}

/// The map's hummers (every placement of type `HUMMER` with a model), in the level's order; BF_VEHICLE_LOG lists them
/// once the arena is up (`control`). The box round their wreck's collision (`Vehicle::wreck`) is measured once, at the first one, from
/// the wreck model the game has loaded (`vehicle_wreck::footprint`), which the default level's types give every map.
pub(super) fn of_level(level: &Level, game: &Game) -> Vec<Vehicle> {
    let wreck = std::cell::OnceCell::new();
    level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER)
        .filter_map(|(i, o)| Vehicle::of(i, o, game, *wreck.get_or_init(|| super::vehicle_wreck::footprint(game)))).collect()
}

/// A hummer's name for the logs (play_driving.rs's too): `fv_hummer_<n>` where the placement's name is one of the editor's (the
/// level names them by the hash of that text), `vehicle:<n>` for one the map editor put down (#662, play_placed_vehicles.rs
/// `name_of`), `fv_chopper_<n>` for a chopper's (#562, play_chopper.rs), else `h_` and its hash. The names are hashed once
/// (`KNOWN_NAMES` of each).
pub(super) fn name_of(name: u32) -> String {
    static NAMES: std::sync::OnceLock<std::collections::HashMap<u32, String>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| (0..KNOWN_NAMES).map(|n| format!("fv_hummer_{n}")).chain((0..KNOWN_NAMES).map(|n| format!("vehicle:{n}")))
        .chain((0..KNOWN_NAMES).map(|n| format!("fv_chopper_{n}"))).map(|t| (bf_viewer::bf::hash::h(&t), t)).collect());
    names.get(&name).cloned().unwrap_or_else(|| format!("h_{name:08x}"))
}

/// How many of each kind of vehicle name `name_of` knows: `fv_hummer_0` to `fv_hummer_63` (a level has 8 at most, m08_a),
/// `vehicle:0` to `vehicle:63` (the map editor's, #662) and `fv_chopper_0` to `fv_chopper_63` (e10 has 6, #562). Reloaded's own bound,
/// for the logs alone: past it a name is its hash.
const KNOWN_NAMES: usize = 64;

/// The player's ride in a hummer (`VehicleControl`): the vehicle, the body parked, the view (play_vehicle_camera.rs) and the HUD
/// (play_vehicle_hud.rs). Or in a chopper (#562, `Craft::Chopper`): the same take-over and hand-back, its flight play_chopper.rs's.
pub(super) struct Session {
    /// the hummer it is in (a copy: where it is now is `Vehicle::place`)
    pub vehicle: Vehicle,
    /// what it is (#562): a hummer or a chopper
    pub craft: Craft,
    /// the body left parked, by its root: a hand-over's new controlled character isn't it (`End::Body`, unless it rides in another seat:
    /// #561, play_vehicle_riders.rs)
    body: Option<Entity>,
    /// who that body is (`Player::who` as it got in): the driver, at the wheel whoever the player controls since (#561); PARKED until the
    /// ride is left, and kept here for its last frame (`VehicleControl::driver`)
    driver: Who,
    /// where the body's feet are parked: where they were when it got in, then where `ride_along` last put them (the log's)
    parked: Vec3,
    /// where the body rides along beside the hummer while it moves (`ride_along`, #555), in the hummer's frame: where its feet were
    /// when it got in, or the door's spot (`Vehicle::exit_anywhere`) for a body the hook put in from out of the prompt's reach
    beside: Vec3,
    /// the body's facing from the hummer's heading (radians) when it got in, which it keeps as it rides along (`ride_along`)
    turn: f32,
    /// the hummer's place when the body was last put beside it (`ride_along`): where it was at the start
    carried: Mat4,
    /// the view: a chase camera on the hummer (play_vehicle_camera.rs, #556), placed from the ride's first frame
    pub chase: super::vehicle_camera::Chase,
    /// the HUD in the hummer (play_vehicle_hud.rs, #556): made at the ride's first frame
    pub hud: super::vehicle_hud::RideHud,
    /// the sim time it started (the log)
    since: f32,
    /// it has been left this frame: `control` drops it next frame, when the camera is the body's again (this frame's picture is
    /// what the camera was left as: the ride's `place_view` writes nothing now, so a turret's first view or a hand-over's new
    /// character's, written earlier in the frame, is not overwritten by the ride's)
    pub ending: bool,
    /// it was left with the body set down beside the hummer (`leave` with an exit: A, or a wreck with ground at a door), so the view
    /// blends back into the body's follow camera (play_vehicle_camera.rs `blend_back`); the other ends cut, as a hand-over does
    pub to_body: bool,
    /// what ended it, once `ending` (`leave`): the sound's door clunk is for the player's own leave (play_vehicle_sound.rs, #639)
    pub end: Option<End>,
}

impl Session {
    /// Whether whoever is on foot since the last frame is the body that was aboard: it got out, was thrown out of its seat (the ride has no end
    /// yet as that frame starts: `End::Body` comes in the course of it), or the vehicle broke up or went from round it. Not one made afresh in
    /// its place in the squad while the ride ran on, as at a squad deathmatch's new round on a map with choppers and no hummer
    /// (play_round_hummers.rs `reset`). What play_first_person.rs `step_out` asks (#1002).
    pub fn same_body(&self) -> bool {
        self.end != Some(End::Body)
    }

    /// A ride of `vehicle` that has just begun, for the unit tests: nobody's body, view or HUD in it yet.
    #[cfg(test)]
    pub(super) fn of(vehicle: Vehicle, craft: Craft, driver: Who) -> Session {
        Session { carried: vehicle.rest, vehicle, craft, body: None, driver, parked: Vec3::ZERO, beside: Vec3::ZERO, turn: 0.0, chase: default(),
                  hud: default(), since: 0.0, ending: false, to_body: false, end: None }
    }
}

/// The player's ride (`Session`): None while the player is on foot; and the hooks' state.
#[derive(Resource, Default)]
pub(super) struct VehicleControl {
    pub session: Option<Session>,
    /// BF_TEST_VEHICLE_ENTER and BF_TEST_VEHICLE_LEAVE, read at the first frame
    hooks: Option<Hooks>,
    /// the map's hummers have been logged (BF_VEHICLE_LOG)
    surveyed: bool,
}

impl VehicleControl {
    /// The hummer the player is in while a ride runs and hasn't been left (`Session::ending`): what play_driving.rs drives (#555). A
    /// hummer's alone (#562): a chopper's ride is `piloted`, so none of the hummers' systems takes a chopper for a hummer.
    pub fn riding(&self) -> Option<&Vehicle> {
        self.session.as_ref().filter(|s| !s.ending && s.craft == Craft::Hummer).map(|s| &s.vehicle)
    }

    /// The hummer a ride was left in this frame and what ended it (`Session::end`), until `control` drops the session next frame:
    /// what the sound's leave is told by (play_vehicle_sound.rs, #639). A hummer's alone, as `riding`.
    pub fn ended(&self) -> Option<(&Vehicle, End)> {
        self.session.as_ref().filter(|s| s.ending && s.craft == Craft::Hummer).and_then(|s| s.end.map(|e| (&s.vehicle, e)))
    }

    /// The chopper the player flies while a ride runs and hasn't been left (#562): what play_chopper.rs flies with the player's controls.
    pub fn piloted(&self) -> Option<&Vehicle> {
        self.session.as_ref().filter(|s| !s.ending && s.craft == Craft::Chopper).map(|s| &s.vehicle)
    }

    /// The ride's driver (`Session::driver`), while it runs and in the frame it is left: whom the wreck's blast spares (#649,
    /// play_vehicle_wreck.rs), whoever the player controls (#561: the player may ride in another seat).
    pub fn driver(&self) -> Option<Who> {
        self.session.as_ref().map(|s| s.driver)
    }

    /// Where the driver's body was last put beside the hummer (its feet, `Session::parked`), while a ride runs and hasn't been left: the
    /// spot a rider getting out mid-ride passes over (#561, play_vehicle_riders.rs `taken`).
    pub fn parked(&self) -> Option<Vec3> {
        self.session.as_ref().filter(|s| !s.ending).map(|s| s.parked)
    }
}

/// BF_TEST_VEHICLE_ENTER's and BF_TEST_VEHICLE_LEAVE's entries, in time order as given, and how many of each have been
/// acted on (each fires once, when the body's sim time reaches it).
#[derive(Default)]
struct Hooks {
    /// (the sim time, the hummer's placement name; None for the nearest)
    enters: Vec<(f32, Option<u32>)>,
    leaves: Vec<f32>,
    entered: usize,
    left: usize,
    /// BF_VEHICLE_LOG is set
    log: bool,
    /// BF_TEST_VEHICLE_WALLED is set (#650): the get-out's press finds no ground at either door, as for a hummer walled in at both flanks or resting
    /// across a bank, which no map's hummer is at a place a recipe can drive it to, nor round it (#635); `doors` walls the doors alone
    /// (#635: the spots round it are tried, as for a hummer in a passage as narrow as itself)
    walled: Option<Walled>,
}

/// What BF_TEST_VEHICLE_WALLED walls in (`Hooks::walled`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Walled {
    /// `1` (any value but `doors`): no ground at either door or round the hummer (#650's trap)
    All,
    /// `doors`: no ground at either door, the spots round it as the world has them (#635)
    Doors,
}

impl Hooks {
    /// The hooks from the environment.
    fn from_env() -> Hooks {
        Hooks {
            enters: parse_enters(&std::env::var("BF_TEST_VEHICLE_ENTER").unwrap_or_default()),
            leaves: parse_leaves(&std::env::var("BF_TEST_VEHICLE_LEAVE").unwrap_or_default()),
            log: std::env::var("BF_VEHICLE_LOG").is_ok(),
            walled: std::env::var("BF_TEST_VEHICLE_WALLED").ok().map(|v| if v.trim() == "doors" { Walled::Doors } else { Walled::All }),
            ..default()
        }
    }
}

/// `BF_TEST_VEHICLE_ENTER`'s entries: `<s>[,<placement>]` split by `;`, the placement a name (hashed) or `h_` and eight hex
/// digits. An entry that doesn't read is skipped with a warning; an empty one (a `;` at the end) quietly.
fn parse_enters(v: &str) -> Vec<(f32, Option<u32>)> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let mut it = e.split(',').map(str::trim);
        let at = it.next().and_then(|t| t.parse::<f32>().ok()).filter(|t| t.is_finite());
        let name = match it.next() {
            None | Some("") => Some(None),
            Some(n) => match n.strip_prefix("h_") {
                Some(x) => u32::from_str_radix(x, 16).ok().map(Some),
                None => Some(Some(bf_viewer::bf::hash::h(n))),
            },
        };
        let entry = at.zip(name).filter(|_| it.next().is_none());
        if entry.is_none() {
            warn!("BF_TEST_VEHICLE_ENTER: {e:?} isn't <s>[,<placement>]; skipped");
        }
        entry
    }).collect()
}

/// `BF_TEST_VEHICLE_LEAVE`'s times: seconds split by `;`; one that doesn't read is skipped with a warning.
fn parse_leaves(v: &str) -> Vec<f32> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let at = e.trim().parse::<f32>().ok().filter(|t| t.is_finite());
        if at.is_none() {
            warn!("BF_TEST_VEHICLE_LEAVE: {e:?} isn't <s>; skipped");
        }
        at
    }).collect()
}

/// The ride's systems, in a schedule of their own after the cash popups' (`CashUpdate`, which is after the turrets'), so every
/// other schedule keeps main's order (a system added to `Update` reorders the rest of it: `BF_SCHEDULE_DUMP`, play_determinism.rs;
/// docs/testtools/captures.md). Its systems run every frame of play: with no ride, the ride's own (`control`, the drive, the riders'
/// seats, the view, the HUD) read their hooks and return, and the hummers' own (their impacts, damage and wreck, liquid, sound and horn)
/// go on for whatever hummers the map has.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct VehicleUpdate;

/// The ride's schedule and its first system, the take-over and its ends (`control`); the drive (play_driving.rs), the view
/// (play_vehicle_camera.rs) and the HUD (play_vehicle_hud.rs) come after it in that order, from their own plugins. Added after
/// `cash_display::plugin` (its schedule is the one this goes after).
pub fn plugin(app: &mut App) {
    app.init_schedule(VehicleUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(cash_display::CashUpdate, VehicleUpdate);
    app.init_resource::<VehicleControl>()
        .add_systems(VehicleUpdate, control.run_if(in_state(AppState::Playing)));
}

/// What ends a ride, in the order the checks come, for the log (and for the sound: only `Button`, the player's own leave,
/// shuts a door, play_vehicle_sound.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum End {
    /// the controlled character isn't the body any more (a hand-over to a squad member), nor a rider (#561: a hand-over to one keeps
    /// the ride going)
    Body,
    /// the hummer has left the world (taken out, or fallen under its floor: `Vehicle::gone`)
    Gone,
    /// a turret was taken over meanwhile
    Taken,
    /// whoever was at the controls died, or the player in his passenger's seat (`died`)
    Dead,
    /// the hummer was destroyed
    Wrecked,
    /// the get-out was pressed (#826: E or the pad's X; A before it)
    Button,
}

/// What the ride's frame reads, for `decide`: plain values, so the order of the checks is unit-tested.
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    body_gone: bool,
    gone: bool,
    taken: bool,
    body_dead: bool,
    wrecked: bool,
    leave: bool,
}

/// Whether a death ends the ride this frame: the one at the controls is dead (`driver`), unless the craft is in the air without him (`falls`), which everyone in
/// it goes down with first; or the player is, in a passenger's seat (`rider`). **Reloaded's own**: #554 ended it at the player's death alone, and the AI
/// he had handed over from was safe at the wheel.
fn died(driver: bool, falls: bool, rider: bool) -> bool {
    driver && !falls || rider
}

/// What ends the ride this frame, if anything: the body gone from the slot, the hummer gone from the world, a turret taken, the body dead, the
/// hummer destroyed, then the get-out: each beats the ones after it in the one frame, as the turret controller's checks do
/// (play_turret_control.rs `decide`).
fn decide(f: Frame) -> Option<End> {
    [(f.body_gone, End::Body), (f.gone, End::Gone), (f.taken, End::Taken), (f.body_dead, End::Dead), (f.wrecked, End::Wrecked), (f.leave, End::Button)]
        .into_iter().find(|&(on, _)| on).map(|(_, end)| end)
}

/// The get-out's keyboard and Squad Command's Move To cursor (#826's review), for `control` and play_turret_control.rs `control`:
/// E's press read with the frame's key events (`key`), and whether the cursor is up (`cursor_up`).
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct GetOut<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    /// the frame's key events, for their `repeat` (`repeated`): read every frame by `key`
    events: EventReader<'w, 's, KeyboardInput>,
    menu: Option<Res<'w, super::squad_menu::SquadMenu>>,
}

impl GetOut<'_, '_> {
    /// Whether the keyboard's get-out (`GET_OUT_KEY`, E) is pressed this frame (#826), out of a ride or off a turret: the frame it
    /// goes down (`just_pressed`), so the hold that got the player in (the use's `HOLD`, and however long past it E is held) is never
    /// a press, and only a press after E has been let go is; and not the OS's key repeat (`repeated`, #826's review). None while the
    /// game's clock is stopped (`paused`: a menu over the game has the frame's keys, as play_hints.rs `buttons` reads no button then);
    /// the menus that take E (the Squad Command menu's cursor, its accept; the pause menu, its tabs) take its press off the frame
    /// before this reads it, in `PreUpdate`. A press in the frame a ride starts is read before the take-over (`control`'s order) and
    /// is spent. Called once a frame, before its system returns anywhere: its reader takes the frame's events, and a frame left unread
    /// would hand them to the next. Reloaded's own: the game has no keyboard.
    pub(super) fn key(&mut self, paused: bool) -> bool {
        let repeat = repeated(self.events.read(), GET_OUT_KEY);
        !paused && self.keys.just_pressed(GET_OUT_KEY) && !repeat
    }

    /// Whether Squad Command's Move To cursor is up (play_squad_menu.rs `SquadMenu::cursor_up`): the pad's X gets nobody out then
    /// (#826's review). The cursor takes its own buttons, the pad's A and B, E and Escape among them (`read_buttons`), so before #826
    /// the get-out, A, was the cursor's while it was up; X isn't one of its buttons, so `control` holds it back here, and the E that
    /// accepts an order is taken by the cursor before `key` reads it.
    pub(super) fn cursor_up(&self) -> bool {
        self.menu.as_ref().is_some_and(|m| m.cursor_up())
    }
}

/// Whether the frame's key events press `key` by the OS's key repeat alone (`KeyboardInput::repeat`, #826's review): a press of it
/// marked a repeat and none that isn't. Bevy 0.16's `keyboard_input_system` presses a key at every event of it, the flag unread, so
/// a key let go in `ButtonInput` while it is still down comes back as a press (`just_pressed`) at the OS's next repeat, about half
/// a second on: the Move To cursor lets its E go so (play_squad_menu.rs `read_buttons`), and the E that accepted an order, held on,
/// got the player out of the hummer. The use key's hold reads it too (play_usables.rs `UseKey`, #835: the same E held on started a
/// use on foot). A frame with no event of it, a test hook's press straight into `ButtonInput`
/// (play_testtools.rs `press_keys`), is no repeat; BF_TEST_PAUSE's `key:` events are fresh presses, and its `repeat:` sends the
/// OS's repeats too (#835). Every event is read, so none is left to the next frame.
pub(super) fn repeated<'a>(events: impl Iterator<Item = &'a KeyboardInput>, key: KeyCode) -> bool {
    let (mut fresh, mut repeat) = (false, false);
    for e in events.filter(|e| e.key_code == key && e.state == ButtonState::Pressed) {
        if e.repeat {
            repeat = true;
        } else {
            fresh = true;
        }
    }
    repeat && !fresh
}

/// The nearest usable hummer to the character at `at`: across the ground, from its hull; None without one.
fn nearest<'a>(list: impl Iterator<Item = &'a Vehicle>, at: Vec3) -> Option<&'a Vehicle> {
    list.filter(|v| v.usable()).map(|v| (v, v.approach(v.place(), at).1)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(v, _)| v)
}

/// What takes up the ground round the hummer for the player getting out (`Vehicle::exit_among`'s `others`): every other character in
/// the world, the squad's and the map's: the living's hips and the dead where they lie (#561, play_vehicle_riders.rs `takes_up`: a body
/// is no spot to be set down on, a rider's dead in its seat and put out at the door least of all); those out of the world left out, as
/// play.rs `collide` leaves them out.
fn crowd(squad: &Squad) -> Vec<Vec3> {
    squad.0.iter().flat_map(super::vehicle_riders::takes_up).collect()
}

/// Where `who`'s feet are now (its hips `GROUND` under them, and its height over its floor: one in the air), the player or one of the
/// squad's list; `or` if it is in neither. Where the ride's driver really stands (#561): `Session::parked` is where `ride_along` last
/// put his body, and play.rs `update_player` may have moved it since (out of a rock, apart from another body). Beside a hummer gone
/// over the edge or into a hole (#662, #692) the ground loop has his body falling, its place on the void's floor 1000 m down and its
/// height over it (a walk-off: play_editor_edge.rs VOID_FLOOR), so its height counts: a controlled rider set down where it stands was
/// put on the void's floor.
fn feet_of(player: &Player, squad: &Squad, who: Who, or: Vec3) -> Vec3 {
    std::iter::once(player).chain(squad.0.iter()).find(|m| m.who() == who).map_or(or, |m| m.position + Vec3::Y * (GROUND + m.height.max(0.0)))
}

/// The ride's frame: its end first (a ride left last frame finishes now), then the righting's button (#635: Y at the wheel, or its hook, asks
/// play_vehicle_righting.rs's `Righting`, which play_driving.rs `drive` acts on after this), then the take-overs asked (the prompt's hold,
/// the hook), the body's controls off while a ride runs (`parks`). No press is read under a pause (the buttons' frame is none then), so
/// nothing ends a ride while the game's clock is stopped, and none under a cutscene (the cutscene bit is the body's other controls' gate:
/// the get-out is one, Y another). A refused get-out says why on the HUD's message line (`panel`, #635: `NO_GROUND`, `FLIPPING`), and so
/// does a refused Y (play_vehicle_righting.rs `NO_ROOM`, the frame after play_driving.rs `drive` found no landing with room).
/// The get-out (#826) is the button that gets the player in, on its press: E on the keyboard (`GetOut::key`, not the OS's key repeat)
/// or the pad's X (`Triggers::pad_press` of `VB_X`; not while the Move To cursor is up, `GetOut::cursor_up`), so the E held to get in,
/// kept held, gets nobody out (a press is the frame a button goes down); whatever ends a ride, the use button held then arms no use
/// until it is let go (play_usables.rs `Usables::hold_over`, play_weapon_pickups.rs `Guns::hold_over`), so the E pressed to get out,
/// held past the use's hold, doesn't get the player straight back in nor pick up a gun lying in front of him.
/// The squad's mates board with the player at a take-over and get out with him at the end (#561, play_vehicle_riders.rs `board`,
/// `all_out`); the player may ride in a passenger's seat after a hand-over, and the get-out gets everyone out from there too. `last` is
/// who the player controlled at the last frame's pass, which tells a hand-over from a controlled rider put out of its seat (the log's
/// words).
#[allow(clippy::too_many_arguments)]
pub(super) fn control(mut ctl: ResMut<VehicleControl>, tr: Option<Res<triggers::Triggers>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
           cutscenes: Res<script::Cutscenes>, mut usables: Option<ResMut<super::usables::Usables>>, mut vis: Query<&mut Visibility>,
           mut noted: Local<Option<(u32, bool)>>, mut panel: ResMut<UsePanel>, mut righting: ResMut<super::vehicle_righting::Righting>,
           mut transforms: Query<&mut Transform>, mut last: Local<Option<Who>>, blocks: super::driving::Blocks, mut get_out: GetOut,
           mut guns: Option<ResMut<super::weapon_pickups::Guns>>) {
    let now = player.sim_time;
    // (#561: whether the controlled character is another than at the last frame's pass: a hand-over, play.rs `squad_control`, earlier in the frame)
    let was = last.replace(player.who());
    let handed = was.is_some_and(|w| w != player.who());
    let body = player.loaded.as_ref().map(|l| l.root);
    let cutscene = script::in_cutscene();
    // (the buttons are the player's: under the test tools' free camera or the map editor's flight they are the camera's, E and Space up
    // and Q down, so the get-out and Y count for nothing, as the driving's pad and keys, #680, `driving::Blocks`; the hooks still press)
    let flying = blocks.flying();
    // (the get-out, #826: E's press, not a key repeat, or the pad's X's, but not while the Move To cursor is up: #826's review)
    let out_pressed = get_out.key(paused()) || (!get_out.cursor_up() && tr.as_ref().is_some_and(|t| t.pad_press(VB_X)));
    let out_down = !flying && out_pressed;
    let riding = ctl.session.is_some();
    let hooks = ctl.hooks.get_or_insert_with(Hooks::from_env);
    let (log, walled) = (hooks.log, hooks.walled);
    if flying && out_pressed && riding && log {
        println!("t {now:.2}: E / X under the free camera or the editor's flight: nothing (the buttons are the camera's)");
    }
    // the hooks that are due, each once
    let enter_due = hooks.enters.get(hooks.entered).filter(|e| now >= e.0 - HOOK_SLACK).map(|e| e.1);
    hooks.entered += enter_due.is_some() as usize;
    let leave_hook = hooks.leaves.get(hooks.left).is_some_and(|&at| now >= at - HOOK_SLACK);
    hooks.left += leave_hook as usize;
    // (the get-out is the body's control and is off under a cutscene, the hook's press with it: it fires once and is spent)
    let (pressed, leave_due) = (out_down && !cutscene, leave_hook && !cutscene);
    if cutscene && (out_down || leave_hook) && ctl.session.is_some() && log {
        println!("t {now:.2}: E / X pressed during a cutscene: nothing (the player stays in)");
    }
    // BF_VEHICLE_LOG: the map's hummers and what their sides' exits are, once the arena is up and the clock has run (a hummer
    // BF_TEST_MOVE_OBJECT moves at its time 0 is where it was moved to by then)
    if log && !ctl.surveyed && now > 0.0 && world::arena().is_some() {
        ctl.surveyed = true;
        for v in usables.iter().flat_map(|u| u.vehicles()) {
            let place = v.place();
            let side = |s: Option<Vec3>| s.map_or("blocked".to_string(), |s| format!("{s:.2}"));
            let [d, p] = v.survey();
            // (how far its up leans from the world's, #635: past 1 degree its exit is measured level with the world, `Footprint`)
            let tilt = place.transform_vector3(Vec3::Y).normalize_or_zero().y.clamp(-1.0, 1.0).acos().to_degrees();
            println!("hummer {} (h_{:08x}, object {}) at {:.2}, facing yaw {:.1}, tilted {tilt:.2} degrees: hull x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2} \
                      (drawn x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}), doors at z {:.2}; its wreck {}; the driver's side's exit {}, the passenger's {}",
                     name_of(v.name), v.name, v.object, place.w_axis.truncate(), heading_yaw(place.transform_vector3(Vec3::NEG_Z)).to_degrees(),
                     v.hull.lo.x, v.hull.hi.x, v.hull.lo.y, v.hull.hi.y, v.hull.lo.z, v.hull.hi.z, v.drawn.lo.x, v.drawn.hi.x, v.drawn.lo.y, v.drawn.hi.y,
                     v.drawn.lo.z, v.drawn.hi.z, v.door_z, v.wreck.map_or("has no model loaded".to_string(), |w| format!("reaches x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}", w.lo.x, w.hi.x, w.lo.y, w.hi.y, w.lo.z, w.hi.z)),
                     side(d), side(p));
        }
    }
    // BF_VEHICLE_LOG: a hummer in the body's reach that the prompt leaves out, once as it comes into reach and again if another does: for want of an exit
    // (`Usable::in_front` asks `Vehicle::exit_anywhere`), or because it has flooded (`Vehicle::usable`: #650, play_vehicle_liquid.rs)
    if log && ctl.session.is_none() {
        let flooded = |v: &Vehicle| super::vehicle_liquid::flooded(v.object as u32);
        let stuck = usables.iter().flat_map(|u| u.vehicles())
            .find(|v| v.reach(v.place(), player.position, false).is_some() && (flooded(v) || v.usable() && v.exit_anywhere().is_none() && !v.hanging()))
            .map(|v| (v.name, flooded(v)));
        if stuck != *noted {
            if let Some((n, flood)) = stuck {
                println!("t {now:.2}: {} is in reach but the prompt leaves it out: {}", name_of(n),
                         if flood { "it is flooded, its engine dead for good" } else { "no clear ground at either door or round it to come out on" });
            }
            *noted = stuck;
        }
    }
    // a ride left last frame is over now: the camera has cut to the body
    if ctl.session.as_ref().is_some_and(|s| s.ending) {
        ctl.session = None;
        set_listener(None);
    }
    // the ride's checks
    if let Some(s) = ctl.session.as_mut() {
        // (#561: the controlled character in a passenger's seat, after a hand-over to a rider: aboard all the same, so the ride goes on; not
        // one who sits in a ship)
        let rider = super::vehicle_riders::in_ride(&player);
        // (whoever is at the controls is dead there: the player, or the AI he handed over from)
        let lost = std::iter::once(&*player).chain(squad.0.iter()).any(|m| m.who() == s.driver && m.dead);
        let falls = s.craft == Craft::Chopper && super::chopper::aloft(s.vehicle.object as u32);
        // (he comes out of it seconds from now, when it is down: what killed him has long thrown him about by then, and throws no body out of it)
        if lost && falls {
            if let Some((d, _)) = unit_mut(&mut player, &mut squad, s.driver) {
                d.shoves.clear();
            }
        }
        let frame = Frame {
            body_gone: body != s.body && !rider,
            gone: s.vehicle.gone(),
            taken: super::turret_control::connected(),
            body_dead: died(lost, falls, rider && player.dead),
            wrecked: s.vehicle.wrecked(),
            // (the dead press nothing, while a chopper falls with its pilot dead in it)
            leave: (pressed || leave_due) && !player.dead,
        };
        if let Some(why) = decide(frame) {
            // (#561: what takes up the ground round the hummer: the others, the dead where they lie; and with another at the wheel the spot
            // his hidden body was last put on, beside where he stands: play_vehicle_riders.rs `taken`)
            let at_wheel = s.driver == player.who();
            let mut near = crowd(&squad);
            near.extend((!at_wheel).then(|| super::vehicle_riders::taken(s.parked)));
            // (the get-out sets the body down at a door, a destroyed hummer's wreck's reach clear of its hanging doors: `exit_wrecked`; the
            // get-out while the hummer is being righted is refused, #635: the body would be set down where the hummer turns to)
            let righted = why == End::Button && righting.flipping();
            // (#562: the get-out in a chopper that isn't down on its gear is refused, the message line says so: land first; play_chopper.rs `aloft`)
            let aloft = why == End::Button && s.craft == Craft::Chopper && super::chopper::aloft(s.vehicle.object as u32);
            let exit = match why {
                _ if righted || aloft => None,
                // (BF_TEST_VEHICLE_WALLED: no ground at either door or round the hummer, wet, dry or steep, whatever the world has there;
                // `doors`: the spots round it alone)
                End::Button if walled == Some(Walled::All) => None,
                End::Button if walled == Some(Walled::Doors) => s.vehicle.exit_round_among(&near),
                End::Button => s.vehicle.exit_among(&near),
                // (#562: a chopper shot down with no ground round it, in the air, throws its pilot out where it breaks: play_chopper.rs
                // `thrown_out`, Reloaded's own)
                End::Wrecked if s.craft == Craft::Chopper => s.vehicle.exit_wrecked(&near).or_else(|| super::chopper::thrown_out(&s.vehicle, now)),
                End::Wrecked => s.vehicle.exit_wrecked(&near),
                // (dead at the controls: the body comes out at a door as a dead rider's does, or where no door has ground stays parked beside the
                // hummer; a chopper's pilot is parked where he got in, so he is put out under it then, as one shot down is)
                End::Dead if at_wheel => s.vehicle.exit_among(&near).or_else(|| dead_pilots_exit(s, now)),
                // (#561: a rider the player controls sits inside the hull, so it comes out at a door whatever ends the ride; the driver's body
                // is beside the hummer already)
                _ if rider => s.vehicle.exit_among(&near),
                _ => None,
            };
            // (a flooded hummer's driver is not kept in it, #650: its engine is dead for good, so the press ends the ride where no spot has ground
            // either, the body staying where it is parked as a wrecked hummer's does)
            let flooded = super::vehicle_liquid::flooded(s.vehicle.object as u32);
            if righted {
                panel.message = Some((FLIPPING.into(), super::itembox::MESSAGE_TIME));
                if log {
                    println!("t {now:.2}: {}: E / X refused, the hummer is being righted: the player stays in; the message line says \"{FLIPPING}\"", name_of(s.vehicle.name));
                }
            } else if aloft {
                panel.message = Some((super::chopper::AIRBORNE.into(), super::itembox::MESSAGE_TIME));
                if log {
                    println!("t {now:.2}: {}: E / X refused, the chopper is off its gear: the player stays in; the message line says \"{}\"", name_of(s.vehicle.name),
                             super::chopper::AIRBORNE);
                }
            } else if why == End::Button && exit.is_none() && !flooded {
                // (no door has ground to come out on, nor any spot round the hummer: the press is refused, the message line says why and the
                // ride goes on)
                panel.message = Some((NO_GROUND.into(), super::itembox::MESSAGE_TIME));
                if log {
                    let tried = if walled == Some(Walled::All) { "BF_TEST_VEHICLE_WALLED".to_string() } else {
                        format!("{} spots tried at each door and {} round it, dry and then on the water", 2 * SPOTS.len(), 2 * s.vehicle.ring(s.vehicle.place(), s.vehicle.hull))
                    };
                    println!("t {now:.2}: {}: E / X refused, no clear ground at either door or round the hummer ({tried}): the player stays in; the message line says \"{NO_GROUND}\"",
                             name_of(s.vehicle.name));
                }
            } else {
                if why == End::Button && exit.is_none() && log {
                    println!("t {now:.2}: {}: E / X, the hummer is flooded and no spot at either door has ground to come out on, even a steep or far one on the water: \
                              the ride ends and the body stays where it is parked", name_of(s.vehicle.name));
                }
                // (#561: a rider with no spot at either door comes out where the driver's body stands, beside the hummer: where it is, which
                // isn't always where it was last parked, `feet_of`)
                let beside = feet_of(&player, &squad, s.driver, s.parked);
                let exit = exit.or_else(|| rider.then(|| Exit { feet: beside, yaw: player.yaw, look: player.cam_yaw, side: Side::Driver, round: false, tried: [SPOTS.len(); 2], around: 0,
                                                                     flipped: false }));
                // (#561: `End::Body` with the same character controlled as last frame and another at the wheel: a controlled rider that the
                // seats' system put out of its seat last frame, play_vehicle_riders.rs `seat`)
                let put_out = why == End::Body && !handed && !at_wheel;
                // (#985, #973: E landed in a chopper: the body gets out by the design's own move, play_chopper_board.rs; the ride
                // is left at once and the follow camera goes with the climbing body)
                if why == End::Button && s.craft == Craft::Chopper && !rider && exit.is_some() && !righted && !aloft
                    && super::chopper_board::begin_out(&s.vehicle, exit.unwrap(), &mut player, log) {
                    leave(s, None, &mut player, why, false, log);
                    // (the view blends back to the body as it would have to the door)
                    s.to_body = true;
                } else {
                    leave(s, exit, &mut player, why, put_out, log);
                }
                // (#826: the use button held as the ride ends, the E that got the player out among them, arms no use until it is let go: held
                // on past the use's hold it would get him straight back in, the hummer's prompt being beside him; nor a gun's pickup, #826's
                // review: it would swap his gun for one lying in front of him)
                if let Some(u) = usables.as_mut() {
                    u.hold_over();
                }
                if let Some(g) = guns.as_mut() {
                    g.hold_over();
                }
                // (#561: a rider the player controls has its root put at the door now, not at next frame's step: a body dead in its seat is
                // drawn from the death's frame, play_deathcam.rs, and stood in the seat for that frame. So has the driver, drawn at the wheel
                // since #984, and a chopper's pilot, at its sticks since #985: where he is set down, or where he was parked)
                if rider || super::vehicle_seated::shown(&player) {
                    super::vehicle_riders::place_root(&player, &mut transforms);
                    // (#668: drawn standing there in this frame, not sat in the air at the door; dead, it falls from its feet)
                    super::vehicle_seated::stand_up(&mut player, &mut vis, &mut transforms);
                    // (the driver, alive, is drawn from the next frame, as he was before #984: the follow camera fades him in as it comes
                    // from the hummer to him, and one frame of him whole before that was a flicker)
                    if at_wheel && !player.dead {
                        if let Some(Ok(mut v)) = player.loaded.as_ref().map(|l| vis.get_mut(l.root)) {
                            *v = Visibility::Hidden;
                        }
                    }
                }
                // (#561: the riders get out with the player, before the wreck's blast and swap after this system find them in their seats. The
                // driver's body stands where `leave` has left it; the spot it was parked on counts as taken unless it is the one just set down
                // at a door)
                let beside = feet_of(&player, &squad, s.driver, s.parked);
                let parked = (!(at_wheel && exit.is_some())).then_some(s.parked);
                super::vehicle_riders::all_out(&s.vehicle, why, beside, parked, &mut player, &mut squad, &mut vis, &mut transforms, log);
                // (#561: a driver the player handed over from, hidden at the wheel every frame below or drawn in his seat, #984, is drawn
                // again where his body stands)
                if !at_wheel {
                    // (a chopper's pilot who is dead in it comes out of it as the rest do, and isn't left where he got in)
                    let out = (lost && s.craft == Craft::Chopper).then(|| {
                        let near = super::vehicle_riders::others(&player, &squad, s.driver, None);
                        let door = if why == End::Wrecked { s.vehicle.exit_wrecked(&near) } else { s.vehicle.exit_among(&near) };
                        door.or_else(|| dead_pilots_exit(s, now))
                    }).flatten();
                    if let Some((d, _)) = unit_mut(&mut player, &mut squad, s.driver) {
                        if let Some(e) = out {
                            super::testtools::teleport(d, e.feet, e.yaw);
                            liquids::put_down(d);
                        }
                        if let Some(Ok(mut v)) = d.loaded.as_ref().filter(|_| !d.vaporised).map(|l| vis.get_mut(l.root)) {
                            *v = Visibility::Inherited;
                        }
                        if super::vehicle_seated::shown(d) {
                            super::vehicle_riders::place_root(d, &mut transforms);
                            super::vehicle_seated::stand_up(d, &mut vis, &mut transforms);
                        }
                        if log {
                            // (where he stands, and how far that is from where he was last parked: a body put on a rock's top is taken off it,
                            // play.rs `out_of_rocks`; in the air beside a hummer gone over the edge or into a hole, where his body is, `feet_of`)
                            let at = d.position + Vec3::Y * (GROUND + d.height.max(0.0));
                            let off = at.distance(s.parked);
                            let moved = if off > 0.05 { format!(", {off:.2} m from where it was last parked ({:.2})", s.parked) } else { String::new() };
                            // (the player was at the wheel until this frame's hand-over to a mate on foot: no AI drove)
                            if why == End::Body && handed && was == Some(s.driver) {
                                println!("t {now:.2}: {} (the driver the player handed over from) is drawn again where his body stands, at {at:.2}{moved}", unit_name(d));
                            } else {
                                println!("t {now:.2}: {} (the AI at the wheel) gets out where his body stands, at {at:.2}{moved}", unit_name(d));
                            }
                        }
                        // (#692: his body left where it was parked, in the air beside a hummer gone over the edge or into a hole, as `leave`
                        // leaves the controlled one's: its fall began where the hummer's did, play_editor_edge.rs `let_go`; the ground
                        // loop's walk-off had begun it where the ride last put it)
                        if let Some(a) = world::arena() {
                            super::editor_edge::let_go(&a, d);
                        }
                    }
                }
            }
        }
    }
    // (`FLIPPING` stands while the turn runs, on the world's clock: the message line's own clock is the editor's (play.rs `doors`, #192),
    // which runs on under the map editor's freeze while the turn stands, so its time left is held meanwhile; what is held is `FLIPPING`
    // where nothing has replaced it, and the freeze's switch puts its own message on the line (play_editor_freeze.rs). Once the turn is
    // over, or the ride, it fades out now rather than at its 3 s)
    if let Some((_, left)) = panel.message.as_mut().filter(|(m, _)| m == FLIPPING) {
        *left = if righting.flipping() { super::itembox::MESSAGE_TIME } else { left.min(MESSAGE_FADE) };
    }
    // (Y found no landing with room for the hummer last frame, #635: the message line says so, as a refused get-out does)
    if righting.refused() {
        panel.message = Some((super::vehicle_righting::NO_ROOM.into(), super::itembox::MESSAGE_TIME));
    }
    // the righting's button (#635): Y aboard a ride that goes on, at the wheel (`parks`: the controlled character is the body parked in the
    // driver's seat; on foot Y is the body's own, and a character riding in another seat, #561's, rights nothing), or BF_TEST_VEHICLE_RIGHT's
    // press; what it asks is play_driving.rs `drive`'s to do, after this, which offers it at the wheel alone too
    // (a hummer's alone, #562: a chopper isn't righted)
    let at_wheel = ctl.session.as_ref().is_some_and(|s| !s.ending && s.craft == Craft::Hummer) && parks(&player);
    let y_down = at_wheel && !flying && tr.as_ref().is_some_and(|t| t.button(super::vehicle_righting::VB_Y));
    righting.press(now, y_down, cutscene, log);
    // the take-overs asked for: the prompt's hold, then the hook's (a hummer's or a chopper's, #562)
    let rides: Vec<u32> = usables.as_mut().map(|u| u.take_rides()).unwrap_or_default();
    for name in rides {
        if let Some((v, craft)) = usables.as_ref().and_then(|u| u.ride(name)).map(|(v, c)| (v.clone(), c)) {
            // (#973: the ladder hold starts either chopper's climb, play_chopper_board.rs; a hanging chopper still enters at once)
            if craft == Craft::Chopper && super::chopper_board::ladder_ride(&v, &mut player) {
                continue;
            }
            enter(&mut ctl, v, craft, &mut player, &mut squad, &mut vis, body, "the use button", log);
        }
    }
    if let Some(wanted) = enter_due {
        // (by its name any craft, a chopper's too, #562; with none the nearest hummer, as it always was)
        let found = match wanted {
            Some(n) => usables.as_ref().and_then(|u| u.ride(n)).map(|(v, c)| (v.clone(), c)),
            None => {
                let list: Vec<&Vehicle> = usables.as_ref().map(|u| u.vehicles().collect()).unwrap_or_default();
                nearest(list.iter().copied(), player.position).map(|v| (v.clone(), Craft::Hummer))
            }
        };
        match found {
            Some((v, craft)) => enter(&mut ctl, v, craft, &mut player, &mut squad, &mut vis, body, "BF_TEST_VEHICLE_ENTER", log),
            None => println!("t {now:.2}: BF_TEST_VEHICLE_ENTER: no usable hummer {} on this map: nothing", wanted.map_or("anywhere".to_string(), |n| format!("h_{n:08x}"))),
        }
    }
    if leave_due && ctl.session.is_none() && log {
        println!("t {now:.2}: BF_TEST_VEHICLE_LEAVE: the player isn't in a vehicle: nothing");
    }
    let Some(s) = ctl.session.as_mut() else { return };
    if s.ending {
        return;
    }
    // the body rides along with the hummer (#555), the driver's wherever the player is (#561: a hand-over to a rider leaves him at the
    // wheel, an AI character of the squad's list). Not with a chopper (#562): its pilot's body stays parked where it got in, as a
    // turret's operator's does, until a leave sets it down beside the chopper where that has landed (Reloaded's own: there is no ground
    // beside a chopper in the air to carry it along on)
    if s.craft == Craft::Hummer {
        if let Some((d, _)) = unit_mut(&mut player, &mut squad, s.driver) {
            ride_along(s, d);
        }
    }
    // the body's camera is an uncontrolled character's: cut every frame, so it is on its full boom when the player comes back to it (a
    // rider's too, #561: its view is the ride's)
    player.rig.cut = true;
    // the body isn't drawn from the ride's first frame (`follow_camera` keeps it hidden after: play.rs), not a frame late, unless a
    // cutscene's camera is the picture (`hidden`: `follow_camera` has drawn it already) or it sits at a hummer's wheel (#984: from its first
    // step there, play_vehicle_riders.rs `seat`) or at a chopper's sticks (#985). Whoever the player controls (#561: play.rs
    // `squad_control` draws the body handed over from, the driver's among them, again; and `follow_camera` draws only the player's, so the
    // driver's, the player riding in another seat, is drawn here under a cutscene's camera)
    let cutscene_camera = cutscenes.camera_shown(now);
    let sits = std::iter::once(&*player).chain(squad.0.iter()).any(|m| m.who() == s.driver && super::vehicle_seated::shown(m));
    let want = if sits { None } else if !cutscene_camera { Some(Visibility::Hidden) } else if s.driver != player.who() { Some(Visibility::Inherited) } else { None };
    if let (Some(want), Some(Ok(mut v))) = (want, s.body.map(|b| vis.get_mut(b))) {
        if *v != want {
            *v = want;
        }
    }
}

/// Where the pilot of a chopper, dead at its controls, is put out where no door of it has ground: under it, as one shot down is (play_chopper.rs `thrown_out`).
/// None for a hummer's driver, who is parked beside that.
fn dead_pilots_exit(s: &Session, now: f32) -> Option<Exit> {
    if s.craft == Craft::Chopper { super::chopper::thrown_out(&s.vehicle, now) } else { None }
}

/// The player gets into hummer `v`: refused (logged) when a ride runs already, the body is dead, not in the world, or its controls are
/// off (a cutscene, a script's hold, a turret), or the hummer is flooded (#650), destroyed, gone, still rolling (#555) or being righted
/// (#635), or has no ground at either door or round it (#635) to come out on, on the water if not dry. A chopper hanging clear of the
/// ground (#824: one the editor put in the air) is let in without a spot to come out on (`Vehicle::hanging`).
/// Otherwise the body is parked where it stands (hidden and still: `blocks_input`, `follow_camera`, `sight_list` and the rest read
/// `parks`), the scope left, the use button's hold cleared, and the view started behind the hummer looking along its front; and the
/// squad's mates near the hummer board with it, a friendly NPC for a dead mate's seat (#561, play_vehicle_riders.rs `board`). Its model
/// is drawn at the wheel from its next step (#984), with no blend from what it was doing (play_vehicle_seated.rs `boarded`).
/// A chopper (`craft`, #562) is got into the same way, refused while it is off its gear or settling (`Vehicle::rolling`), its pilot drawn
/// at its sticks from his next step (#985), and flown alone: no mate boards a chopper here (Reloaded's own; the attack chopper has the pilot's
/// seat alone, and the transport's cabin chairs take the squad's mates, play_chopper_board.rs `board_chairs`).
#[allow(clippy::too_many_arguments)]
pub(super) fn enter(ctl: &mut VehicleControl, v: Vehicle, craft: Craft, player: &mut Player, squad: &mut Squad, vis: &mut Query<&mut Visibility>, body: Option<Entity>,
         how: &str, log: bool) {
    let now = player.sim_time;
    let rolls = if craft == Craft::Chopper { "still flying" } else { "still rolling" };
    let why = if ctl.session.is_some() { Some("a ride runs already".to_string()) }
        else if player.dead { Some("the body is dead".to_string()) }
        else if player.loaded.is_none() || player.absent { Some("the body isn't in the world".to_string()) }
        else if script::blocks_input(player) { Some("the body's controls are off".to_string()) }
        else if player.special.is_some() { Some("the body is using something".to_string()) }
        else if super::vehicle_liquid::flooded(v.object as u32) { Some("the hummer is flooded: its engine is dead for good".to_string()) }
        else if !v.usable() { Some(format!("the {} is destroyed or gone", craft.word())) }
        else if v.rolling() { Some(format!("the {} is {rolls}", craft.word())) }
        else if v.exit_anywhere().is_none() && !(craft == Craft::Chopper && v.hanging()) { Some("no clear ground at either door or round it to come out on".to_string()) }
        else { None };
    if let Some(why) = why {
        if log {
            println!("t {now:.2}: getting into {} by {how} refused: {why}", name_of(v.name));
        }
        return;
    }
    let place = v.place();
    let parked = Vec3::new(player.position.x, player.position.y + GROUND, player.position.z);
    let heading = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    let seat = if craft == Craft::Hummer { super::vehicle_riders::Seat::Driver } else { super::vehicle_riders::Seat::Pilot };
    let hips = super::vehicle_ai::seat_points(seat, place, v.hull.lo, v.hull.hi, v.door_z).hips;
    set_parked(Some(Parked { who: player.who(), craft, seat: (hips, heading) }));
    super::vehicle_seated::boarded(player);
    player.leave_scope();
    player.use_held = false;
    player.rig.cut = true;
    if log {
        let how_drawn = super::vehicle_seated::drawn_as(player, seat);
        println!("t {now:.2}: the player gets into {} (h_{:08x}) at {:.2} by {how}: the body ({}) parked at {parked:.2}, {:.2} m from the hull, {how_drawn}; health {:.1} of {:.1}, weapon {}; \
                  the {}'s front is yaw {:.1}", name_of(v.name), v.name, place.w_axis.truncate(), unit_name(player), v.approach(place, player.position).1, player.health,
                 player.max_health, player.weapon, craft.word(), heading.to_degrees());
    }
    // (where it rides along, #555: where it stood, if that is within the prompt's reach of the hull, else the door's spot; in the hummer's
    // frame measured level with the world, #635: `Footprint`, the hummer's own for a level one)
    let near = v.approach(place, player.position).1 <= REACH;
    let beside = v.footprint(place).frame.inverse().transform_point3(if near { parked } else { v.exit_anywhere().map_or(parked, |e| e.feet) });
    // (the mates near it get in with the player, #561; none into a chopper, #562)
    if craft == Craft::Hummer {
        super::vehicle_riders::board(&v, player, squad, vis, log);
    }
    ctl.session = Some(Session { vehicle: v, craft, body, driver: player.who(), parked, beside, turn: player.yaw - heading, carried: place, chase: default(),
                                 hud: default(), since: now, ending: false, to_body: false, end: None });
}

/// The parked body rides along with the hummer (#555): each frame the hummer has moved (driven, or by the map editor), the body is put
/// where it stood beside it when it got in (`Session::beside`, in the hummer's frame), on the floor there and facing as it did to the
/// hummer, if a body can stand there (`ground_at`, the line from the hull's nearest point at the door's height); else on the spot it
/// would come out on (`Vehicle::exit`); else, while the hummer wades in a liquid (#1003, play_vehicle_liquid.rs `wet`), beside it on the
/// water, or on the water at a door (the liquids have the driver in his seat, play_liquids.rs `run_liquids`), so that the squad follows it
/// and the radar has it where it is, not left on the shore; but on no spot where a liquid burns (sludge, toxic waste, lava: play_liquids.rs
/// `burns_standing`): there it stays on the last one that doesn't, since a ride that ends without setting it down (`End::Body`) leaves
/// it standing where it is; where neither has ground, with the hummer gone over the edge of a map that ends at its ground
/// (#662 on #674), beside it in the air, going down with it (play_editor_edge.rs `down_with`: play.rs's ground loop finds no floor
/// there and kills it DEATH_DEPTH under the floor, `fell_to_death`, which ends the ride, `End::Dead`); and else it stays where it was
/// last put. Put down as a ride's end sets it down (`testtools::teleport`: a standing start), hidden still. So the squad follows it, the triggers and the radar have it where the
/// hummer is, and a hand-over (`End::Body`) leaves it beside the hummer, not where it got in (#555's check: switching to Flint left
/// Tex 19 m behind the hummer, and switching back put him there). **The demo's own**; a hummer that isn't moved leaves the body where it
/// parked (#554's rides).
fn ride_along(s: &mut Session, player: &mut Player) {
    let place = s.vehicle.place();
    if place == s.carried {
        return;
    }
    s.carried = place;
    let Some(a) = world::arena() else { return };
    // (measured level with the world, #635: a hummer that rolls over doesn't swing the body up into the air or down into the ground)
    let f = s.vehicle.footprint(place);
    let spot = f.frame.transform_point3(s.beside);
    let at = Vec2::new(spot.x, spot.z);
    let (door, _) = f.nearest(spot);
    let object = s.vehicle.object as u32;
    let beside = |floor: Floor| ground_in(&a, object, &Spot { at, door, level: f.levels(at), side: Side::Driver, round: false }, floor).map(|y| Vec3::new(spot.x, y, spot.z));
    let wading = super::vehicle_liquid::wet(object) && !super::vehicle_liquid::flooded(object);
    let feet = beside(Floor::Dry)
        .or_else(|| s.vehicle.exit().map(|e| e.feet))
        // (#1003: a wading hummer takes the body on through the water with it)
        .or_else(|| wading.then(|| beside(Floor::Wet).or_else(|| s.vehicle.exit_anywhere().map(|e| e.feet))).flatten())
        // (but nowhere it would burn: a ride can end with the body where it is parked, and it would stand in the sludge)
        .filter(|&feet| !super::liquids::burns_standing(&a, feet))
        // (#662 on #674: a hummer gone over the edge of a map that ends at its ground takes the body down with it, beside it in the air,
        // where it dies DEATH_DEPTH under the floor as anyone gone over the edge: play_editor_edge.rs `down_with`)
        .or_else(|| super::editor_edge::down_with(&a, place, spot));
    if let Some(feet) = feet {
        let yaw = super::turrets::wrap(heading_yaw(place.transform_vector3(Vec3::NEG_Z)) + s.turn);
        super::testtools::teleport(player, feet, yaw);
        s.parked = feet;
    }
}

/// A ride ends (`End`): for the get-out, a wrecked hummer and a death at its controls the body is set down at `exit` (None: it stays where it is parked), for
/// the others where it is. The session is kept one more frame (`Session::ending`) so the view is the hummer's until the camera is the
/// body's (the frame's camera is the one the last frame left: the ride's `place_view` doesn't write it again, and `follow_camera` has left
/// it, the body being parked when it ran); the parked body is cleared at once (`set_parked`), so that frame's input, drawing and sight are
/// the body's. A body set down beside the hummer has the view blend back to its camera (`Session::to_body`, play_vehicle_camera.rs).
/// `put_out`: the end is `End::Body` for a controlled rider put out of its seat, not for a hand-over (the log's words).
fn leave(s: &mut Session, exit: Option<Exit>, player: &mut Player, why: End, put_out: bool, log: bool) {
    let now = player.sim_time;
    if let Some(e) = exit {
        super::testtools::teleport(player, e.feet, e.yaw);
        // (its parts, drawn at the parked place last frame, are not drawn out from there to the door through a liquid's surface: #650's review)
        liquids::put_down(player);
        // (the camera looks at the door, the body's yaw faces out: `Exit::look`)
        player.cam_yaw = e.look;
        // (#561: dead in a seat, the body is set down at the door as a living one is, and its death camera, whose block
        // `follow_camera` has made at the seat if the kill landed before it this frame, is made again where the body is now,
        // play_camera.rs `dead_moved`: left at the seat's hips, inside the hull, the boom's wall test met the hull from within and the
        // view stayed in the cab for the death's 4 s)
        if player.dead {
            camera::dead_moved(player);
        }
    }
    // (#692: left where it was parked, in the air beside a hummer gone over the edge or into a hole, or set down there, a controlled
    // rider where the driver's body is: its fall began where the hummer's did, and on its feet it falls from there, dying under the
    // floor as the hummer's riders, play_editor_edge.rs `let_go`. The ground loop's walk-off had begun it where it was set down)
    if let Some(a) = world::arena() {
        super::editor_edge::let_go(&a, player);
    }
    player.use_held = false;
    // (the body's camera cuts back with its wall test, as the first-person view's does (`cut_walled`): the game's own cut has none (0x70339-0x70345), and
    // the hummer's hull is where the boom would otherwise start from; the ride's view blends into it from there)
    camera::cut_walled(player);
    s.ending = true;
    s.to_body = exit.is_some();
    s.end = Some(why);
    set_parked(None);
    if log {
        let how = match why {
            End::Body if put_out => "the controlled character was put out of its seat last frame (a script took hold of it, it left the world, \
                                     or the hummer rolled over and threw it out: #668)".to_string(),
            End::Body => "the controlled character is another".to_string(),
            End::Gone => format!("the {} has left the world", s.craft.word()),
            End::Taken => "a turret was taken over".to_string(),
            End::Dead if player.dead => "the body is dead".to_string(),
            End::Dead => format!("whoever was at the {}'s controls is dead", s.craft.word()),
            End::Wrecked => format!("the {} was destroyed", s.craft.word()),
            End::Button => "E / X (the get-out)".to_string(),
        };
        // (#561: from a passenger's seat, after a hand-over to a rider, not from where the driver's body is parked)
        let from = super::vehicle_riders::riders().into_iter().find(|&(w, _)| w == player.who())
            .map_or(format!("{:.2}", s.parked), |(_, seat)| format!("the {} seat", seat.name()));
        let spot = exit.map_or(format!("the body stays where it is parked, at {:.2}", s.parked), |e| {
            // (a spot on the water, #650: how far the surface is over its feet and the liquid's type, where it is in one)
            let wet = world::arena().and_then(|a| a.liquid_at(e.feet.x, e.feet.z, e.feet.y)).map_or(String::new(), |(y, t)| {
                format!(", on the water: the surface {:.2} m over its feet, liquid type {}", y - e.feet.y, t.kind)
            });
            // (a spot round the hummer, #635: neither door had one)
            let (whose, around) = if e.round { ("round the hummer, on its", format!(", {} round it", e.around)) } else { ("on the", String::new()) };
            format!("the body comes out {whose} {} at {:.2} facing {:.1} degrees ({} spots tried on the driver's side, {} on the passenger's{around}), from {from}{wet}",
                    e.side_words(), e.feet, e.yaw.to_degrees(), e.tried[0], e.tried[1])
        });
        println!("t {now:.2}: the player leaves {} (h_{:08x}) after {:.2} s: {how}; {spot}; health {:.1} of {:.1}, weapon {}", name_of(s.vehicle.name), s.vehicle.name,
                 now - s.since, player.health, player.max_health, player.weapon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever is at the controls of the player's hummer or chopper is met in his seat and loses his hit points there as anyone does where he stands (`met`; it took
    /// nothing until 2027-01-01, #649): a shot at the seat meets him and one at his parked body nobody, and the seat goes with the craft (`sat`). Somebody else
    /// is met where he is, a rider in his seat and one in the air among them, and so is he once the ride is over. Characters 11 and 12 are no other test's.
    #[test]
    fn whoever_is_at_the_controls_is_met_in_his_seat() {
        let (parked, seat) = (Vec3::new(3.0, 18.0, 5.0), Vec3::new(0.0, 19.2, 4.0));
        let meets = |u: &Player, at: Vec3| super::super::ray_body(at + Vec3::Z * 9.0, Vec3::NEG_Z, u, 12.0).is_some();
        let crafts: [(Craft, fn(&Player) -> bool); 2] = [(Craft::Hummer, drives), (Craft::Chopper, flies)];
        for (craft, seated) in crafts {
            let mut driver = Player { position: parked, yaw: 0.3, health: 50.0, ..Player::new(11) };
            let mut other = Player { position: Vec3::new(8.0, 18.0, 5.0), yaw: 1.0, height: 2.5, health: 50.0, ..Player::new(12) };
            let stands = Met { at: other.position, yaw: 1.0, height: 2.5 };
            with_parked(driver.who(), craft, (seat, 1.5), || {
                assert!(parks(&driver) && seated(&driver) && !parks(&other) && !seated(&other), "{craft:?}");
                assert_eq!(super::driver(), Some(driver.who()));
                assert_eq!(met(&driver), Met { at: seat, yaw: 1.5, height: 0.0 }, "{craft:?}");
                assert!(meets(&driver, seat) && !meets(&driver, parked), "{craft:?}: in his seat, not where he is parked");
                sat(seat + Vec3::X * 20.0, -1.0);
                assert_eq!(met(&driver).at, seat + Vec3::X * 20.0, "{craft:?}: he goes with it");
                assert!(meets(&driver, seat + Vec3::X * 20.0) && !meets(&driver, seat));
                assert_eq!(met(&other), stands);
                assert_eq!(stands.feet(), other.position + Vec3::Y * (GROUND + 2.5));
                driver.lose_health(20.0);
                other.lose_health(20.0);
                assert_eq!((driver.health, other.health), (30.0, 30.0), "{craft:?}");
            });
            assert_eq!(met(&driver), Met { at: parked, yaw: 0.3, height: 0.0 }, "{craft:?}: on his feet again");
            assert!(!parks(&driver) && meets(&driver, parked));
        }
    }

    /// One rule for everyone in a vehicle (the module notes), for each seat of each: whoever drives, flies or rides is met at his seat's hips, by a shot from
    /// either side and from behind and by what measures to his root, and one hit takes as much off each. Characters 46 and 47 are no other test's.
    #[test]
    fn everyone_in_a_vehicle_is_hit_alike() {
        use super::super::vehicle_riders::{with_rider, Seat};
        let (game, even) = (Game::empty(default()), damage::Difficulty { n: 0, name: "none" });
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(0.4), Vec3::new(20.0, 46.9, -23.0));
        let yaw = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
        let hips = |seat: Seat| super::super::vehicle_ai::seat_points(seat, place, LO, HI, -0.42).hips;
        let hit = |u: &mut Player, seat: Seat| {
            let at = hips(seat);
            for side in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
                let t = super::super::ray_body(at + side * 5.0, -side, u, 10.0);
                assert!(t.is_some_and(|t| (t - (5.0 - BODY_RADIUS)).abs() < 1e-3), "{seat:?}: a shot from {side} at the hips meets him, {t:?}");
            }
            assert!(missile::met_root(u).abs_diff_eq(at, 1e-3), "{seat:?}");
            let before = u.health;
            let amount = damage::Hit::new(20.0, "a hit", 1).on(u, &game, &even);
            u.lose_health(amount);
            before - u.health
        };
        let chairs = [0, 1, 2, 3].map(Seat::Chair);
        let vehicles: [(&str, Craft, Seat, &[Seat]); 3] = [("the hummer", Craft::Hummer, Seat::Driver, &Seat::PASSENGERS),
                                                           ("the attack chopper", Craft::Chopper, Seat::Pilot, &[]),
                                                           ("the transport", Craft::Chopper, Seat::Pilot, &chairs)];
        for (name, craft, controls, seats) in vehicles {
            // (parked beside the hummer, or where he got into the chopper: nothing finds him there)
            let mut driver = Player { position: Vec3::new(-60.0, 18.0, 5.0), ..Player::new(46) };
            with_parked(driver.who(), craft, (hips(controls), yaw), || assert_eq!(hit(&mut driver, controls), 20.0, "{name}: who has the controls"));
            for &seat in seats {
                let mut rider = Player { position: hips(seat), yaw, ..Player::new(47) };
                with_rider(rider.who(), seat, || assert_eq!(hit(&mut rider, seat), 20.0, "{name}: {seat:?}"));
            }
        }
    }

    /// What a death in a vehicle does (`died`, `decide`): at the controls of a hummer or of a chopper on the ground it ends the ride, whoever it is, and in the
    /// air only once the chopper is down, or is destroyed on the way; a passenger's ends it if he is the player, in the air too.
    #[test]
    fn a_death_at_the_controls_ends_the_ride_once_it_is_down() {
        assert!(died(true, false, false) && !died(true, true, false) && !died(false, false, false));
        assert!(died(false, false, true) && died(false, true, true) && died(true, true, true));
        let falling = Frame { body_dead: died(true, true, false), ..Frame::default() };
        assert_eq!(decide(falling), None, "it falls with him in it");
        assert_eq!(decide(Frame { wrecked: true, ..falling }), Some(End::Wrecked));
        assert_eq!(decide(Frame { body_gone: true, ..falling }), Some(End::Body), "the player has somebody on foot by then");
        assert_eq!(decide(Frame { body_dead: died(true, false, false), ..falling }), Some(End::Dead), "it is down");
    }

    /// The hull of the real hummer's collision, as BF_VEHICLE_LOG measures it on sdm_e10's `fv_hummer_0` (the first hummer of the
    /// map): x -1.72..1.73, y 0.01..2.27, z -2.88..2.97. The tests' numbers come from it, so they agree with the log's.
    const LO: Vec3 = Vec3::new(-1.72, 0.01, -2.88);
    /// The far corner of the same hull (see `LO`).
    const HI: Vec3 = Vec3::new(1.73, 2.27, 2.97);

    /// A hummer as the real one measures (`LO`..`HI`, its doors' centre 0.42 m ahead of the middle: BF_VEHICLE_LOG's "doors at z -0.42"),
    /// placed at sdm_e10's `fv_hummer_0`.
    fn hummer() -> Vehicle {
        Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: 7, arch: HUMMER, rest: Mat4::from_translation(Vec3::new(47.6, 16.9, -31.5)),
                  hull: Hull { lo: LO, hi: HI }, drawn: Hull { lo: LO, hi: HI }, solid: [].into(), door_z: -0.42, rig: None, wreck: None }
    }

    /// The same hummer turned 90 degrees (its front, -z, to -x): the turn the level's transform gives it.
    fn turned() -> Vehicle {
        let mut v = hummer();
        v.rest = Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::new(47.6, 16.9, -31.5));
        v
    }

    /// The hips of a character standing on the hummer's ground level at (x, z).
    fn hips(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 16.9 - GROUND, z)
    }

    /// The ticket's acceptance: 2 m from the hummer's side the prompt shows, 5 m from it it doesn't (the reach is across the ground
    /// from the hull's nearest point, 2.5 m); the one already offered is kept a while longer (KEEP: out to 3.5 m).
    #[test]
    fn the_prompt_shows_at_two_metres_and_not_at_five() {
        let v = hummer();
        let p = v.place();
        let side = 47.6 + HI.x;
        assert!(v.reach(p, hips(side + 2.0, -31.5), false).is_some());
        assert!(v.reach(p, hips(side + 5.0, -31.5), false).is_none());
        assert!(v.reach(p, hips(side + 2.4, -31.5), false).is_some());
        assert!(v.reach(p, hips(side + 3.0, -31.5), false).is_none());
        // (kept: 3.0 x 0.7 is 2.1)
        assert!(v.reach(p, hips(side + 3.0, -31.5), true).is_some());
        assert!(v.reach(p, hips(side + 3.6, -31.5), true).is_none());
        // (the other side too, and 2 m from the nose)
        assert!(v.reach(p, hips(47.6 + LO.x - 2.0, -31.5), false).is_some());
        assert!(v.reach(p, hips(47.6, -31.5 + LO.z - 2.0), false).is_some());
        // (2 m from its middle is 0.27 m past its side: well in reach, if the body could stand there)
        assert!(v.reach(p, hips(47.6 + 2.0, -31.5), false).is_some());
        // (a floor 3 m up isn't level with it)
        assert!(v.reach(p, Vec3::new(side + 1.0, 16.9 + 3.0 - GROUND, -31.5), false).is_none());
    }

    /// The reach follows a turned hummer: across it is the way along it now.
    #[test]
    fn the_prompt_follows_a_turned_hummer() {
        let v = turned();
        let p = v.place();
        // turned 90 degrees, its sides face +z and -z: 2 m off its +z side shows, 2 m off the old +x side (now its tail's end) too
        // only within its length
        assert!(v.reach(p, hips(47.6, -31.5 - LO.x + 2.0), false).is_some());
        assert!(v.reach(p, hips(47.6, -31.5 - LO.x + 5.0), false).is_none());
        assert!(v.reach(p, hips(47.6 + HI.z + 2.0, -31.5), false).is_some());
        assert!(v.reach(p, hips(47.6 + HI.z + 5.0, -31.5), false).is_none());
    }

    /// The ring and the line start on the hull's nearest point at the door's height: the side's face for a character abreast
    /// of it, the corner for one off its end.
    #[test]
    fn the_ring_sits_on_the_hulls_nearest_point_at_door_height() {
        let v = hummer();
        let (point, across) = v.approach(v.place(), hips(47.6 + HI.x + 2.0, -31.5 - 1.0));
        assert!((point - Vec3::new(47.6 + HI.x, 16.9 + LO.y + DOOR_UP, -31.5 - 1.0)).length() < 1e-4, "{point}");
        assert!((across - 2.0).abs() < 1e-4);
        let (point, across) = v.approach(v.place(), hips(47.6 + HI.x + 3.0, -31.5 + HI.z + 4.0));
        assert!((point - Vec3::new(47.6 + HI.x, 16.9 + LO.y + DOOR_UP, -31.5 + HI.z)).length() < 1e-4, "{point}");
        assert!((across - 5.0).abs() < 1e-4);
        // (over the hull: 0 across)
        assert_eq!(v.approach(v.place(), hips(47.6, -31.5)).1, 0.0);
    }

    /// The spots are tried nearest the door's point on the hull first: ascending in their distance from it.
    #[test]
    fn spots_run_nearest_first() {
        let d: Vec<f32> = SPOTS.iter().map(|&(out, along)| out.hypot(along)).collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1] + 1e-6), "{d:?}");
        assert_eq!(SPOTS[0], (OUT, 0.0));
    }

    /// With every spot clear the body comes out of the driver's door: 0.7 m beyond the left side (the hummer's local -x) abreast of the doors,
    /// facing out (its yaw's heading is the side's way), after the one spot tried.
    #[test]
    fn the_body_comes_out_beside_the_drivers_door() {
        let v = hummer();
        let e = v.exit_with(v.place(), |_: &Spot| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!((e.feet - Vec3::new(47.6 + LO.x - OUT, 16.9, -31.5 - 0.42)).length() < 1e-4, "{}", e.feet);
        // (its heading is -x: the player's yaw's heading is (-sin, -cos))
        assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(-1.0, 0.0)).length() < 1e-5, "{}", e.yaw);
        // (the camera looks the other way, at the door: +x)
        assert!((Vec2::new(-e.look.sin(), -e.look.cos()) - Vec2::new(1.0, 0.0)).length() < 1e-5, "{}", e.look);
    }

    /// A turned hummer's driver door has turned with it: its local -x is now +z, and the body faces that way.
    #[test]
    fn a_turned_hummers_door_turns_with_it() {
        let v = turned();
        let e = v.exit_with(v.place(), |_: &Spot| Some(16.9)).expect("an exit");
        assert_eq!(e.side, Side::Driver);
        // (local -x of a hummer turned about y by +90 degrees is +z: x' = z sin, z' = x cos... checked by the matrix itself)
        let out = v.place().transform_vector3(Vec3::NEG_X);
        assert!(out.z > 0.99, "{out}");
        assert!((e.feet.z - (-31.5 - LO.x + OUT)).abs() < 1e-4 && e.feet.x < 47.6, "{}", e.feet);
        assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(0.0, 1.0)).length() < 1e-5, "{}", e.yaw);
        // (and the camera looks back at the door: -z)
        assert!((Vec2::new(-e.look.sin(), -e.look.cos()) - Vec2::new(0.0, -1.0)).length() < 1e-5, "{}", e.look);
    }

    /// A blocked side puts the body on the other one, and both blocked refuse; a spot or two blocked takes the next nearest on the
    /// same side. The spots' count is each side's own.
    #[test]
    fn a_blocked_side_hands_the_body_to_the_other() {
        let v = hummer();
        let p = v.place();
        // the driver's side (x under the hummer's) blocked all along
        let e = v.exit_with(p, |s: &Spot| (s.at.x > 47.6).then_some(16.9)).expect("the other side");
        assert_eq!((e.side, e.tried), (Side::Passenger, [SPOTS.len(), 1]));
        assert!((e.feet.x - (47.6 + HI.x + OUT)).abs() < 1e-4);
        assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(1.0, 0.0)).length() < 1e-5);
        // both blocked: none
        assert!(v.exit_with(p, |_: &Spot| None).is_none());
        // the nearest spot blocked takes the next one along the same side
        let mut n = 0;
        let e = v.exit_with(p, |_: &Spot| { n += 1; (n == 2).then_some(16.9) }).expect("the second spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [2, 0]));
        assert!((e.feet.z - (-31.5 - 0.42 + ALONG)).abs() < 1e-4, "{}", e.feet);
    }

    /// A mate on its way to get in (#678, play_vehicle_boarding.rs) runs to a door's own spot, the exit's first on that side: 0.7 m beyond
    /// the driver's side or the passenger's, abreast of the doors; a refused spot hands it the next one along the same side, and a side
    /// with none has no free door (the other side's still has).
    #[test]
    fn a_door_spot_is_the_exits_on_its_side() {
        let v = hummer();
        let p = v.place();
        let all = |_: &Spot| Some(16.9);
        let d = v.door_spot_with(p, Side::Driver, all).expect("the driver's door");
        assert!((d - Vec3::new(47.6 + LO.x - OUT, 16.9, -31.5 - 0.42)).length() < 1e-4, "{d}");
        let q = v.door_spot_with(p, Side::Passenger, all).expect("the passenger's door");
        assert!((q - Vec3::new(47.6 + HI.x + OUT, 16.9, -31.5 - 0.42)).length() < 1e-4, "{q}");
        // (the nearest spot refused: the next along the same side)
        let n = std::cell::Cell::new(0);
        let d = v.door_spot_with(p, Side::Driver, |_: &Spot| {
            n.set(n.get() + 1);
            (n.get() == 2).then_some(16.9)
        }).expect("the second spot");
        assert!((d.z - (-31.5 - 0.42 + ALONG)).abs() < 1e-4 && d.x < 47.6, "{d}");
        // (no ground on the driver's side: no free door there, the passenger's is)
        let right = |s: &Spot| (s.at.x > 47.6).then_some(16.9);
        assert!(v.door_spot_with(p, Side::Driver, right).is_none());
        assert!(v.door_spot_with(p, Side::Passenger, right).is_some());
    }

    /// #1003: a mate comes through the water to a door only where neither door has a spot with dry ground, so a hummer on dry land keeps
    /// its doors, a dry door that is only crowded is waited for, and a wading hummer's doors are on the water.
    #[test]
    fn a_mate_wades_to_a_door_where_neither_door_is_dry() {
        let v = hummer();
        let p = v.place();
        let all = |_: &Spot| Some(16.9);
        let none = |_: &Spot| None;
        // (dry ground at both doors: the water's are not looked at)
        let dry = v.door_spot_dry_or_wet(p, Side::Passenger, &[], all, |_: &Spot| Some(10.0)).expect("the passenger's door");
        assert_eq!(dry.y, 16.9);
        // (a dry spot at the driver's door alone: the passenger's, on the water, isn't a door to come to)
        let left = |s: &Spot| (s.at.x < 47.6).then_some(16.9);
        assert!(v.door_spot_dry_or_wet(p, Side::Passenger, &[], left, all).is_none());
        assert!(v.door_spot_dry_or_wet(p, Side::Driver, &[], left, all).is_some());
        // (none dry at either: both on the water)
        for side in [Side::Driver, Side::Passenger] {
            assert!(v.door_spot_dry_or_wet(p, side, &[], none, |_: &Spot| Some(16.0)).is_some_and(|s| s.y == 16.0), "{side:?}");
            assert!(v.door_spot_dry_or_wet(p, side, &[], none, none).is_none());
        }
        // (someone on every dry spot of the driver's door: not the water's, which the hummer's dry ground rules out)
        let f = v.footprint(p);
        let others: Vec<Vec3> = f.spots(Side::Driver, f.boxed(v.hull), f.door_z).map(|s| Vec3::new(s.at.x, 16.9 - GROUND, s.at.y)).collect();
        assert!(v.door_spot_dry_or_wet(p, Side::Driver, &others, left, all).is_none(), "{others:?}");
    }

    /// The hummer's footprint across the ground (#678, `ground_box`): its middle the box's, half its width and length, the driver's door
    /// facing its -x and its front its -z; turned 90 degrees, the same turned. Each door's own spot lies `OUT` beyond its side, abreast of
    /// the doors, in that measure.
    #[test]
    fn the_hummers_ground_is_its_boxs_footprint() {
        for v in [hummer(), turned()] {
            let g = v.ground_box(v.place());
            let mid = v.place().transform_point3((LO + HI) * 0.5);
            assert!((g.middle - mid.xz()).length() < 1e-4, "{} {}", g.middle, mid);
            assert!((g.half - Vec2::new(HI.x - LO.x, HI.z - LO.z) * 0.5).length() < 1e-4, "{}", g.half);
            assert!((g.out - v.place().transform_vector3(Vec3::NEG_X).xz()).length() < 1e-4, "{}", g.out);
            assert!((g.ahead - v.place().transform_vector3(Vec3::NEG_Z).xz()).length() < 1e-4, "{}", g.ahead);
            let all = |_: &Spot| Some(16.9);
            let d = g.local(v.door_spot_with(v.place(), Side::Driver, all).expect("the driver's").xz());
            let q = g.local(v.door_spot_with(v.place(), Side::Passenger, all).expect("the passenger's").xz());
            let door = (LO.z + HI.z) * 0.5 - (-0.42);
            assert!((d - Vec2::new(g.half.x + OUT, door)).length() < 1e-4, "{d}");
            assert!((q - Vec2::new(-g.half.x - OUT, door)).length() < 1e-4, "{q}");
            assert!((g.world(d) - v.door_spot_with(v.place(), Side::Driver, all).expect("the driver's").xz()).length() < 1e-4);
        }
    }

    /// A hummer standing in a pond has no dry spot at either door, and the driver is put out on the water (#650): the same spots are tried with
    /// the liquid allowed over them, nearest the door first and the driver's side first; a dry spot anywhere, at the other door too, is taken
    /// before the nearest wet one; the wet pass passes over a spot another stands on, as the dry one does; no ground at all still refuses; and
    /// the spots tried count the dry pass's too (the wet exit's log said "1 spots tried" after twenty).
    #[test]
    fn the_water_is_the_last_resort() {
        let v = hummer();
        let p = v.place();
        let ground = |_: &Spot| Some(16.9);
        let none = |_: &Spot| None::<f32>;
        // (nothing dry: the driver's first spot, on the water)
        let e = v.exit_dry_or_wet(p, &[], none, ground).expect("a spot on the water");
        assert_eq!((e.side, e.tried), (Side::Driver, [SPOTS.len() + 1, SPOTS.len()]));
        // (a dry spot on the passenger's side beats the wet one beside the driver's door)
        let dry_far = |s: &Spot| (s.at.x > 47.6).then_some(16.9);
        let e = v.exit_dry_or_wet(p, &[], dry_far, ground).expect("the dry side");
        assert_eq!(e.side, Side::Passenger);
        // (dry ground at the first spot: the water isn't asked at all)
        let asked = std::cell::Cell::new(0);
        let e = v.exit_dry_or_wet(p, &[], ground, |_: &Spot| { asked.set(asked.get() + 1); Some(16.9) }).expect("a dry spot");
        assert_eq!((e.side, e.tried, asked.get()), (Side::Driver, [1, 0], 0));
        // (no ground at all, wet or dry: refused)
        assert!(v.exit_dry_or_wet(p, &[], none, none).is_none());
        // (someone on the first wet spot: the next free one, as the dry pass does)
        let first = p.transform_point3(Vec3::new(LO.x - OUT, 0.0, -0.42));
        let on_it = [Vec3::new(first.x, 16.9 - GROUND, first.z)];
        let e = v.exit_dry_or_wet(p, &on_it, none, ground).expect("a free spot on the water");
        assert_eq!((e.side, e.tried), (Side::Driver, [SPOTS.len() + 7, SPOTS.len()]));
    }

    /// What each strictness of floor takes (`Floor::fits`, `level`, `flat`, `wet`): the dry and the wet want a floor within 1 m of the hummer's
    /// height and flatter than 45 degrees, the last (a flooded hummer's, #650) up to `LAST_LEVEL` over or under it and any slope the arena gives;
    /// only the dry refuses a liquid. A hummer resting across a bank (the near row, 2.42 m from its middle, is about 1.6 m up a 40 degree one,
    /// the far row, 2.92 m out, 2.06 m up a 45 degree one) has no floor in the first two and one in the last; the checks use 1.4 m and 3.3 m,
    /// both over the first two's 1 m and under the last's 3.5 m.
    #[test]
    fn the_last_floor_takes_what_the_first_two_refuse() {
        let slope = |deg: f32| Vec3::new(deg.to_radians().sin(), deg.to_radians().cos(), 0.0);
        let ref_y = 16.9;
        for floor in [Floor::Dry, Floor::Wet, Floor::Last] {
            assert!(floor.fits(ref_y, Vec3::Y, ref_y) && floor.fits(ref_y + 0.9, slope(44.0), ref_y), "{floor:?} takes level and flat ground");
        }
        // (the near row up a 40 degree bank is about 1.6 m up; 1.4 m here, in the first two's range of slope but not of height)
        assert!(!Floor::Dry.fits(ref_y + 1.4, slope(40.0), ref_y) && !Floor::Wet.fits(ref_y + 1.4, slope(40.0), ref_y) && Floor::Last.fits(ref_y + 1.4, slope(40.0), ref_y));
        // (the far row of a 45 degree bank is 2.06 m up, and as far down on the low side; 3.3 m here, over the first two's 1 m and under the last's 3.5)
        assert!(!Floor::Wet.fits(ref_y + 3.3, slope(45.0), ref_y) && Floor::Last.fits(ref_y + 3.3, slope(45.0), ref_y) && Floor::Last.fits(ref_y - 3.3, slope(45.0), ref_y));
        // (a steep floor, 55 degrees, level with the hummer: normal y 0.57 is under the first two's 0.7)
        assert!(!Floor::Wet.fits(ref_y, slope(55.0), ref_y) && Floor::Last.fits(ref_y, slope(55.0), ref_y));
        // (a ledge four metres up is nobody's ground)
        assert!(!Floor::Last.fits(ref_y + LAST_LEVEL + 0.1, Vec3::Y, ref_y) && !Floor::Last.fits(ref_y - LAST_LEVEL - 0.1, Vec3::Y, ref_y));
        // (the search for the floor starts from the pass's own height over the hummer)
        assert_eq!((Floor::Dry.level(), Floor::Wet.level(), Floor::Last.level()), (LEVEL_WITH, LEVEL_WITH, LAST_LEVEL));
        // (a liquid over the floor: only the dry pass refuses it)
        assert!(!Floor::Dry.wet() && Floor::Wet.wet() && Floor::Last.wet());
    }

    /// A flooded hummer's driver is not kept in it (#650: the review found a hummer resting across a bank past 24 degrees of roll, and one in a
    /// cut with walls near both flanks, with no spot at either door for the first two passes: A was refused and its engine dead for good):
    /// where the dry and the wet pass find nothing a last pass is made, with its own ground, and its spot is the nearest the door, the driver's
    /// side first, after the two failed passes' spots in the count. Dry and wet ground are taken before it (it is not asked), a hummer that has
    /// not flooded has no last pass (the press is refused as before), and where even that finds nothing the answer is none: the body stays where
    /// it is parked (`control`).
    #[test]
    fn a_flooded_hummers_driver_is_not_kept_in() {
        let v = hummer();
        let p = v.place();
        let ground = |_: &Spot| Some(16.9);
        let none = |_: &Spot| None::<f32>;
        let asked = std::cell::Cell::new(0);
        let last = |_: &Spot| { asked.set(asked.get() + 1); Some(16.9) };
        // (not flooded: no ground, wet or dry, is a refusal, and the last pass isn't asked)
        assert!(v.exit_passes(p, &[], false, none, none, last).is_none() && asked.get() == 0);
        // (flooded: the last pass's first spot, the driver's, the count the two failed passes' twenty and its own)
        let e = v.exit_passes(p, &[], true, none, none, last).expect("a spot in the last pass");
        assert_eq!((e.side, e.tried, asked.get()), (Side::Driver, [2 * SPOTS.len() + 1, 2 * SPOTS.len()], 1));
        // (dry ground, or the water's, is taken first and the last pass isn't asked)
        asked.set(0);
        assert!(v.exit_passes(p, &[], true, ground, none, last).is_some() && v.exit_passes(p, &[], true, none, ground, last).is_some() && asked.get() == 0);
        // (the last pass's ground only on the passenger's side: that side's first spot)
        let far = |s: &Spot| (s.at.x > 47.6).then_some(16.9);
        let e = v.exit_passes(p, &[], true, none, none, far).expect("the other side");
        assert_eq!(e.side, Side::Passenger);
        // (someone on the first spot: the next free one, as in the other passes)
        let first = p.transform_point3(Vec3::new(LO.x - OUT, 0.0, -0.42));
        let on_it = [Vec3::new(first.x, 16.9 - GROUND, first.z)];
        let e = v.exit_passes(p, &on_it, true, none, none, ground).expect("a free spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [2 * SPOTS.len() + 7, 2 * SPOTS.len()]));
        // (no ground even then, a hummer walled in on both flanks: none, the body stays parked)
        assert!(v.exit_passes(p, &[], true, none, none, none).is_none());
    }

    /// The door's point the line is cast from is on the hull's face beside the spot, at the door's height.
    #[test]
    fn the_exit_line_starts_on_the_hull_beside_the_spot() {
        let v = hummer();
        let mut seen = vec![];
        v.exit_with(v.place(), |s: &Spot| { seen.push((s.at, s.door)); None });
        assert_eq!(seen.len(), 2 * SPOTS.len());
        let (at, door) = seen[1];
        assert!((door - Vec3::new(47.6 + LO.x, 16.9 + LO.y + DOOR_UP, at.y)).length() < 1e-4, "{door}");
        // (the passenger's side's first is on the +x face)
        let (_, door) = seen[SPOTS.len()];
        assert!((door.x - (47.6 + HI.x)).abs() < 1e-4);
    }

    /// `hummer()`'s placement turned `deg` about its length through its hull's middle and set down with its lowest corner on the ground at
    /// 16.9 (BF_TEST_VEHICLE_ROLL's turn, play_vehicle_wreck.rs `rolled`): 90 lies on its side (the driver's flank, its -x, down), 180 on its
    /// roof, 30 propped on its passenger's wheels and its driver's sill.
    fn rolled(deg: f32) -> Mat4 {
        let middle = (LO + HI) * 0.5;
        let turned = Mat4::from_translation(Vec3::new(47.6, 16.9, -31.5) + middle) * Mat4::from_rotation_z(deg.to_radians()) * Mat4::from_translation(-middle);
        let low = Hull { lo: LO, hi: HI }.corners().iter().map(|c| turned.transform_point3(*c).y).fold(f32::MAX, f32::min);
        Mat4::from_translation(Vec3::Y * (16.9 - low)) * turned
    }

    /// The ground test of flat ground at 16.9 as `ground_in` makes it, without an arena: taken where it is level with either height the spot
    /// is measured from (`Spot::level`).
    fn flat_at(s: &Spot) -> Option<f32> {
        (Floor::Dry.fits(16.9, Vec3::Y, s.level[0]) || Floor::Dry.fits(16.9, Vec3::Y, s.level[1])).then_some(16.9)
    }

    /// A hummer within a degree of upright is measured in its own frame, as before #635 (its exits to the bit); past it, level with the world.
    #[test]
    fn a_level_hummer_is_its_own_frame() {
        let v = hummer();
        let at = |deg: f32| Mat4::from_rotation_translation(Quat::from_rotation_z(deg.to_radians()), Vec3::new(47.6, 16.9, -31.5));
        for deg in [0.0f32, 0.5, -0.9] {
            let f = v.footprint(at(deg));
            assert!(f.rest.is_none() && f.frame == at(deg) && f.hull == v.hull && f.driver == -1.0, "{deg}");
            assert_eq!(f.levels(Vec2::new(40.0, -30.0)), [16.9; 2]);
        }
        let f = v.footprint(at(2.0));
        assert!(f.rest.is_some() && f.frame != at(2.0), "2 degrees over is measured level");
        // (its frame turns about the world's up alone, at its origin)
        assert!((f.frame.transform_vector3(Vec3::Y) - Vec3::Y).length() < 1e-6 && (f.frame.w_axis - at(2.0).w_axis).length() < 1e-6);
    }

    /// A hull that reaches under its origin (#824: a placed transport chopper's, 2.27 m under it) is measured from its hull's bottom
    /// where it stands; a hummer's stays its origin's height.
    #[test]
    fn a_hull_under_the_origin_is_measured_from_its_bottom() {
        let mut v = hummer();
        assert_eq!(v.footprint(v.rest).levels(Vec2::ZERO), [16.9; 2]);
        v.hull.lo.y = -2.27;
        assert_eq!(v.footprint(v.rest).levels(Vec2::new(40.0, -30.0)), [16.9 - 2.27; 2]);
    }

    /// A hummer across a 30 degree side slope (#635's first case: its own frame's spots sat in the slope on the low side and over it on the
    /// high side, 1.2 m off the origin's height, so neither door had one): its spots are laid out level with the world beyond its box's
    /// footprint (the roof's edge overhangs the low side) and measured from the slope's own height there (the plane of the floor pan it rests
    /// on), so the driver's first spot, down the slope, is taken, and the passenger's up it where the driver's side is blocked.
    #[test]
    fn a_hummer_across_a_slope_comes_out_on_the_slope() {
        let v = hummer();
        let deg = 30.0f32.to_radians();
        let place = Mat4::from_rotation_translation(Quat::from_rotation_z(deg), Vec3::new(47.6, 16.9, -31.5));
        let n = Vec3::new(-deg.sin(), deg.cos(), 0.0);
        let height = |x: f32| 16.9 + deg.tan() * (x - 47.6);
        let slope = |s: &Spot| {
            let g = height(s.at.x);
            (Floor::Dry.fits(g, n, s.level[0]) || Floor::Dry.fits(g, n, s.level[1])).then_some(g)
        };
        let e = v.exit_with(place, slope).expect("the driver's spot down the slope");
        assert_eq!((e.side, e.tried, e.round), (Side::Driver, [1, 0], false));
        // (beyond the box's footprint: its lowest x the roof's low edge, -1.72 cos 30 - 2.27 sin 30 from the origin)
        let low_edge = v.hull.corners().iter().map(|c| place.transform_point3(*c).x).fold(f32::MAX, f32::min);
        assert!((e.feet.x - (low_edge - OUT)).abs() < 1e-3 && (e.feet.z - (-31.5 - 0.42)).abs() < 1e-3, "{}", e.feet);
        assert!((e.feet.y - height(e.feet.x)).abs() < 1e-4, "{}", e.feet);
        // (the origin's height, the reference before #635, is more than a metre over the slope there)
        assert!(!Floor::Dry.fits(height(e.feet.x), n, 16.9));
        // (facing out, down the slope: -x)
        assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(-1.0, 0.0)).length() < 1e-5, "{}", e.yaw);
        let e = v.exit_with(place, |s: &Spot| if s.at.x < 47.6 { None } else { slope(s) }).expect("the passenger's spot up the slope");
        assert_eq!((e.side, e.tried), (Side::Passenger, [SPOTS.len(), 1]));
        assert!((e.feet.y - height(e.feet.x)).abs() < 1e-4 && e.feet.y > 16.9 + 1.0, "{}", e.feet);
    }

    /// A hummer propped at 30 degrees on flat ground (on a rock, against a wall): the plane of its floor pan is in the air on one side and in
    /// the ground on the other, but its lowest corner is on the ground, and the floor level with that is taken on both sides.
    #[test]
    fn a_propped_hummer_comes_out_level_with_its_lowest_corner() {
        let v = hummer();
        let p = rolled(30.0);
        let e = v.exit_with(p, flat_at).expect("the driver's spot");
        assert_eq!((e.side, e.tried, e.feet.y), (Side::Driver, [1, 0], 16.9));
        let mut plane = 0.0;
        let e = v.exit_with(p, |s: &Spot| if s.at.x < p.w_axis.x { None } else { plane = s.level[0]; flat_at(s) }).expect("the passenger's spot");
        assert_eq!((e.side, e.feet.y), (Side::Passenger, 16.9));
        assert!(plane - 16.9 > LEVEL_WITH, "the pan's plane is {plane} there: the lowest corner's height took it");
    }

    /// A hummer on its side (its driver's flank down) or on its roof (#635's other cases: none of its own frame's spots had ground) has its
    /// footprint across the ground (the hull's 2.26 m height across, on its side) and its spots on the ground beside it; the driver's door,
    /// the first tried, is the frame's -x side on its side and its +x side on its roof (the door faces the other way across the ground).
    #[test]
    fn an_overturned_hummer_comes_out_on_the_ground() {
        let v = hummer();
        for (deg, driver) in [(90.0f32, -1.0f32), (180.0, 1.0), (-90.0, -1.0), (135.0, 1.0)] {
            let p = rolled(deg);
            let f = v.footprint(p);
            assert_eq!(f.driver, driver, "{deg}");
            let wide = f.hull.hi.x - f.hull.lo.x;
            let want = match deg.abs() as u32 { 90 => HI.y - LO.y, 180 => HI.x - LO.x, _ => wide };
            assert!((wide - want).abs() < 1e-3, "{deg}: {wide}");
            assert!((f.hull.lo.y - (16.9 - p.w_axis.y)).abs() < 1e-3, "{deg}: lies on the ground");
            let e = v.exit_with(p, flat_at).expect("a spot on the ground");
            assert_eq!((e.side, e.tried, e.feet.y), (Side::Driver, [1, 0], 16.9), "{deg}");
            let edge = p.w_axis.x + if driver < 0.0 { f.hull.lo.x - OUT } else { f.hull.hi.x + OUT };
            assert!((e.feet.x - edge).abs() < 1e-3 && (e.feet.z - (-31.5 - 0.42)).abs() < 1e-3, "{deg}: {}", e.feet);
            // (it faces out, away from the hummer)
            assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(driver, 0.0)).length() < 1e-5, "{deg}: {}", e.yaw);
            // (the line from the door starts at the door's height over the ground it lies flat on, beside the footprint; one balanced on an
            // edge, at 135, has the higher of its face's plane and its lowest corner there)
            let mut doors = vec![];
            v.exit_with(p, |s: &Spot| { doors.push(s.door); None });
            assert!(doors.iter().all(|d| d.y >= 16.9 + DOOR_UP - 1e-3), "{deg}: {doors:?}");
            if deg.abs() as u32 % 90 == 0 {
                assert!(doors.iter().all(|d| (d.y - (16.9 + DOOR_UP)).abs() < 1e-3), "{deg}: {doors:?}");
            }
        }
    }

    /// The prompt's reach to a hummer on its side or its roof is measured from its footprint across the ground, its ring at the door's height
    /// over the ground it lies on: 2 m off its side is in reach and 5 m isn't, as for one on its wheels.
    #[test]
    fn an_overturned_hummers_reach_is_measured_level() {
        let v = hummer();
        for deg in [90.0f32, 180.0] {
            let p = rolled(deg);
            let f = v.footprint(p);
            let side = p.w_axis.x + f.hull.hi.x;
            let (point, across) = v.approach(p, hips(side + 2.0, -31.5));
            assert!((point - Vec3::new(side, 16.9 + DOOR_UP, -31.5)).length() < 1e-3 && (across - 2.0).abs() < 1e-3, "{deg}: {point} {across}");
            assert!(v.reach(p, hips(side + 2.0, -31.5), false).is_some() && v.reach(p, hips(side + 5.0, -31.5), false).is_none(), "{deg}");
        }
    }

    /// Where neither door has a spot (#635: "or any clear spot round it"), the spots round the hummer are tried, nearest the driver's door
    /// first; the doors' spots on the water come before the round ones (#650's exit is as it was), and dry ground round it before the
    /// water round it. Their count is the doors' passes' and the ring's.
    #[test]
    fn a_hummer_walled_at_both_doors_is_left_round_its_end() {
        let v = hummer();
        let p = v.place();
        let front = |s: &Spot| (s.at.y < -31.5 + LO.z - OUT + 1e-3).then_some(16.9);
        let none = |_: &Spot| None::<f32>;
        let all = |_: &Spot| Some(16.9);
        assert!(v.exit_with(p, front).is_none(), "no spot at either door");
        let ring = v.ring(p, v.hull);
        let e = v.exit_round(p, v.hull, front).expect("a spot off the front");
        assert!(e.round && e.feet.z < -31.5 + LO.z && e.around >= 1 && e.around <= ring, "{e:?}");
        // (it faces away from the hull's nearest point: off the front, -z)
        assert!(Vec2::new(-e.yaw.sin(), -e.yaw.cos()).y < -0.7, "{}", e.yaw);
        // (round the hummer, the first spot tried is beside the driver's door: on its side, past the doors' own stretch)
        let first = v.exit_round(p, v.hull, all).expect("the first round spot");
        assert!(first.side == Side::Driver && first.feet.x < 47.6 + LO.x && first.around == 1, "{first:?}");
        // (the passes: dry doors, wet doors, dry round, wet round)
        let e = v.exit_dry_or_wet(p, &[], none, front).expect("off the front, on the water");
        assert!(e.round && e.tried == [2 * SPOTS.len(); 2] && e.around > ring, "{e:?}");
        let e = v.exit_dry_or_wet(p, &[], front, all).expect("the water at the door first");
        assert!(!e.round && e.side == Side::Driver, "{e:?}");
        let e = v.exit_dry_or_wet(p, &[], front, |s: &Spot| s.round.then_some(16.9)).expect("dry round before wet round");
        assert!(e.round && e.feet.z < -31.5 + LO.z && e.around <= ring, "{e:?}");
        assert!(v.exit_dry_or_wet(p, &[], none, none).is_none());
        // (a destroyed hummer's rider the same, round the wreck's reach)
        let w = Vehicle { wreck: Some(WRECK), ..hummer() };
        let e = w.exit_wrecked_dry_or_wet(p, &[], front, none).expect("off the wreck's front");
        assert!(e.round && e.tried == [4 * SPOTS.len(); 2], "{e:?}");
    }

    /// The box round the real wreck's collision, as BF_VEHICLE_LOG measures it on sdm_e10's `fv_hummer_0` ("its wreck reaches"): its doors hang
    /// out to x -2.41 and 2.27, past the hull's -1.72 and 1.73.
    const WRECK: Hull = Hull { lo: Vec3::new(-2.41, -0.02, -2.88), hi: Vec3::new(2.27, 2.30, 2.97) };

    /// A destroyed hummer's body is set down beyond what its wreck reaches, not beyond the hull: the driver's spot is `OUT` past the wreck's
    /// door (0.3 m clear of it for a body's radius, where the hull's spot was 0.25 m inside it: #559's review), the passenger's the same on
    /// its side, the line to it starts on the hull's face as before, and a hummer with no wreck model clears the hull alone.
    #[test]
    fn a_destroyed_hummers_exit_clears_its_wrecks_doors() {
        let v = Vehicle { wreck: Some(WRECK), ..hummer() };
        let p = v.place();
        assert_eq!(v.reach_wrecked(), WRECK, "the wreck's box holds the hull's");
        let e = v.exit_beyond(p, v.reach_wrecked(), |_: &Spot| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4, "{}", e.feet);
        assert!(e.feet.x + BODY_RADIUS < 47.6 + WRECK.lo.x - 0.29, "the body clears the door by its 0.3 m to spare: {}", e.feet);
        let mut seen = vec![];
        v.exit_beyond(p, v.reach_wrecked(), |s: &Spot| { seen.push(s.door); None });
        assert!((seen[0].x - (47.6 + LO.x)).abs() < 1e-4 && (seen[SPOTS.len()].x - (47.6 + HI.x)).abs() < 1e-4, "the lines start on the hull's faces: {seen:?}");
        // (the passenger's side, the driver's blocked: past the wreck's other door)
        let e = v.exit_beyond(p, v.reach_wrecked(), |s: &Spot| (s.at.x > 47.6).then_some(16.9)).expect("the other side");
        assert_eq!(e.side, Side::Passenger);
        assert!((e.feet.x - (47.6 + WRECK.hi.x + OUT)).abs() < 1e-4, "{}", e.feet);
        // (the hull's spot, which the hummer's own exit uses, is inside the wreck's doors: the case the reach is for)
        assert!(v.exit_with(p, |_: &Spot| Some(16.9)).expect("an exit").feet.x + BODY_RADIUS > 47.6 + WRECK.lo.x, "the hull's spot is under the doors");
        // (no model for the wreck: the hull's own reach, as before)
        assert_eq!(hummer().reach_wrecked(), Hull { lo: LO, hi: HI });
    }

    /// A hummer destroyed in a pond puts its rider out on the water (#650: a wreck's exit is A's): the same spots as on dry land, beyond the
    /// wreck's reach and then the hull's, dry before wet (a dry spot under the wreck's doors beats a wet one beyond them, as it did before the
    /// water counted), the failed passes' spots in the count, and no ground at all still gives none (the body stays where it is parked).
    #[test]
    fn a_wrecked_hummer_in_water_puts_its_rider_out_on_the_water() {
        let v = Vehicle { wreck: Some(WRECK), ..hummer() };
        let p = v.place();
        let ground = |_: &Spot| Some(16.9);
        let none = |_: &Spot| None::<f32>;
        // (nothing dry: the driver's first spot beyond the wreck's reach, on the water)
        let e = v.exit_wrecked_dry_or_wet(p, &[], none, ground).expect("a spot on the water");
        assert_eq!((e.side, e.tried), (Side::Driver, [2 * SPOTS.len() + 1, 2 * SPOTS.len()]));
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4, "{}", e.feet);
        // (dry beyond the reach: that one, and the water is never asked)
        let asked = std::cell::Cell::new(0);
        let e = v.exit_wrecked_dry_or_wet(p, &[], ground, |_: &Spot| { asked.set(asked.get() + 1); Some(16.9) }).expect("a dry spot");
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4 && asked.get() == 0, "{} {}", e.feet, asked.get());
        // (dry only at the hull's spots, under the wreck's doors: taken before the water beyond them)
        let dry_hull = |s: &Spot| ((s.at.x - 47.6).abs() <= HI.x + OUT + 0.01).then_some(16.9);
        let e = v.exit_wrecked_dry_or_wet(p, &[], dry_hull, |_: &Spot| { asked.set(asked.get() + 1); Some(16.9) }).expect("the hull's dry spot");
        assert!(e.feet.x + BODY_RADIUS > 47.6 + WRECK.lo.x && asked.get() == 0, "{} {}", e.feet, asked.get());
        // (the passenger's side's water, the driver's blocked: past the wreck's other door)
        let e = v.exit_wrecked_dry_or_wet(p, &[], none, |s: &Spot| (s.at.x > 47.6).then_some(16.9)).expect("the other side's water");
        assert_eq!(e.side, Side::Passenger);
        assert!((e.feet.x - (47.6 + WRECK.hi.x + OUT)).abs() < 1e-4, "{}", e.feet);
        // (no ground at all, wet or dry: none, the body stays where it is parked)
        assert!(v.exit_wrecked_dry_or_wet(p, &[], none, none).is_none());
    }

    /// `near_wreck` is the first test of who the wreck might reach, the wreck's box grown by a body's radius and its height: a body at the
    /// driver's door is in it, so is one by the rear wheel (the box is as long as the hummer: the wreck's triangles decide there, #559's
    /// review, round 3), and one beyond the grown box, or standing on a floor the box is under, is not.
    #[test]
    fn near_wreck_is_the_wrecks_box_grown_by_a_body() {
        let v = Vehicle { wreck: Some(WRECK), ..hummer() };
        let p = v.place();
        let feet = |x: f32, y: f32, z: f32| p.transform_point3(Vec3::new(x, y, z));
        assert!(v.near_wreck(p, feet(-2.1, 0.0, -0.42)), "at the driver's door");
        assert!(v.near_wreck(p, feet(-2.22, 0.0, 2.0)), "by the rear wheel, 0.5 m off the hull's side");
        assert!(v.near_wreck(p, feet(2.27 + BODY_RADIUS - 0.01, 0.0, 0.0)), "just inside the box grown by a body's radius");
        assert!(!v.near_wreck(p, feet(2.27 + BODY_RADIUS + 0.01, 0.0, 0.0)), "just beyond it");
        assert!(!v.near_wreck(p, feet(0.0, 0.0, 2.97 + BODY_RADIUS + 0.01)), "past the tail");
        assert!(!v.near_wreck(p, feet(-2.1, WRECK.hi.y + 0.1, -0.42)), "on a floor over the wreck's top");
        assert!(!v.near_wreck(p, feet(-2.1, WRECK.lo.y - BODY_HEIGHT - 0.1, -0.42)), "on one far enough under it");
    }

    /// `near_hull` (#635, a righted hummer's landing) is the hull's box, which a body has to reach into by more than `HULL_SLACK`: one the
    /// characters' collision holds against the hull's side (its radius from it) is not stood on, one inside the box is, and so is one whose
    /// body reaches into it by more than the slack; past the ends and over the roof, none is.
    #[test]
    fn near_hull_is_a_body_well_inside_the_hulls_box() {
        let v = hummer();
        let p = v.place();
        let feet = |x: f32, y: f32, z: f32| p.transform_point3(Vec3::new(x, y, z));
        assert!(!v.near_hull(p, feet(HI.x + BODY_RADIUS, 0.0, 0.0)), "held against the side");
        assert!(!v.near_hull(p, feet(LO.x - BODY_RADIUS + HULL_SLACK - 0.01, 0.0, 0.0)), "touching the other side, within the slack");
        assert!(v.near_hull(p, feet(LO.x - BODY_RADIUS + HULL_SLACK + 0.01, 0.0, 0.0)), "reaching in past the slack");
        assert!(v.near_hull(p, feet(-0.5, 0.0, 1.0)), "inside the box");
        assert!(!v.near_hull(p, feet(0.0, 0.0, HI.z + BODY_RADIUS)), "against the tail");
        assert!(!v.near_hull(p, feet(-0.5, HI.y + 0.1, 1.0)), "on the roof");
    }

    /// A spot another character stands within `CROWD` of is passed over for the next free one, a crowd is no refusal (the spots
    /// the ground accepts are taken as `exit` takes them when all of them are crowded), and a character on another floor or
    /// out past `CROWD` is no crowd.
    #[test]
    fn a_crowded_spot_is_passed_over() {
        let v = hummer();
        let p = v.place();
        let first = p.transform_point3(Vec3::new(LO.x - OUT, 0.0, -0.42));
        let hips_at = |x: f32, y: f32, z: f32| Vec3::new(x, y - GROUND, z);
        // someone on the first spot: its neighbours 0.6 m along and the spots 0.5 m further out are within 0.8 m too, the next free is
        // the 1.2 m along, the seventh tried
        let on_it = [hips_at(first.x, 16.9, first.z)];
        let e = v.exit_avoiding(p, v.hull, &on_it, |_: &Spot| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [7, 0]));
        assert!((e.feet.z - (-31.5 - 0.42 + 2.0 * ALONG)).abs() < 1e-4, "{}", e.feet);
        // (no one there: the first spot)
        assert_eq!(v.exit_avoiding(p, v.hull, &[], |_: &Spot| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (a character 1 m off the spot, or on the floor above it, is no crowd)
        assert_eq!(v.exit_avoiding(p, v.hull, &[hips_at(first.x, 16.9, first.z + 1.0)], |_: &Spot| Some(16.9)).expect("an exit").tried, [1, 0]);
        assert_eq!(v.exit_avoiding(p, v.hull, &[hips_at(first.x, 16.9 + 4.0, first.z)], |_: &Spot| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (every spot the ground gives crowded: the first of them, as `exit` has it; and none at all is still none)
        let all = [hips_at(first.x, 16.9, first.z), hips_at(first.x, 16.9, first.z + 1.2), hips_at(first.x, 16.9, first.z - 1.2),
                   hips_at(first.x - 0.5, 16.9, first.z), hips_at(first.x - 0.5, 16.9, first.z + 1.2), hips_at(first.x - 0.5, 16.9, first.z - 1.2)];
        let only_driver = |s: &Spot| (s.at.x < 47.6).then_some(16.9);
        let e = v.exit_avoiding(p, v.hull, &all, only_driver).expect("the crowded first spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!(v.exit_avoiding(p, v.hull, &all, |_: &Spot| None).is_none());
    }

    /// A spot is crowded by a character within `CROWD` across the ground and a body's height in feet, not by one beyond either.
    #[test]
    fn a_spot_is_crowded_by_a_near_body_on_its_floor() {
        let at = Vec2::new(10.0, 20.0);
        let hips = |x: f32, y: f32, z: f32| Vec3::new(x, y - GROUND, z);
        assert!(crowded(&[hips(10.5, 5.0, 20.0)], at, 5.0));
        assert!(!crowded(&[hips(10.0 + CROWD + 0.01, 5.0, 20.0)], at, 5.0));
        assert!(crowded(&[hips(10.0, 5.0 + BODY_HEIGHT - 0.1, 20.0)], at, 5.0));
        assert!(!crowded(&[hips(10.0, 5.0 + BODY_HEIGHT + 0.1, 20.0)], at, 5.0));
        assert!(!crowded(&[], at, 5.0));
    }

    /// The hull is the box round the points given; none gives none.
    #[test]
    fn the_hull_is_the_box_round_its_points() {
        let h = Hull::of([Vec3::new(1.0, 2.0, 3.0), Vec3::new(-1.0, 0.5, 4.0), Vec3::new(0.0, 3.0, -2.0)]).unwrap();
        assert_eq!((h.lo, h.hi), (Vec3::new(-1.0, 0.5, -2.0), Vec3::new(1.0, 3.0, 4.0)));
        assert!(Hull::of([]).is_none());
    }

    /// The facing of a heading is the player's yaw: -z is 0, +x (-yaw's sine) is -90 degrees, -x is +90, +z is 180.
    #[test]
    fn a_heading_is_a_yaw() {
        for (h, deg) in [(Vec3::NEG_Z, 0.0), (Vec3::X, -90.0), (Vec3::NEG_X, 90.0)] {
            assert!((heading_yaw(h).to_degrees() - deg).abs() < 1e-3, "{h} {}", heading_yaw(h).to_degrees());
        }
        assert!((heading_yaw(Vec3::Z).to_degrees().abs() - 180.0).abs() < 1e-3);
    }

    /// The hooks: a time and an optional placement (a name hashed, or `h_` and hex), entries split by `;`, one that doesn't read skipped.
    #[test]
    fn the_hooks_read() {
        let n = bf_viewer::bf::hash::h("fv_hummer_0");
        assert_eq!(parse_enters("2,fv_hummer_0;8;9.5, h_e48c8f5d"), vec![(2.0, Some(n)), (8.0, None), (9.5, Some(0xe48c_8f5d))]);
        assert_eq!(parse_enters("x,fv_hummer_0;3,h_zz;4,a,b;;5"), vec![(5.0, None)]);
        assert_eq!(parse_enters(""), vec![]);
        assert_eq!(parse_leaves("5;9.5; ;x;-1"), vec![5.0, 9.5, -1.0]);
        assert_eq!(parse_leaves(""), Vec::<f32>::new());
    }

    /// The checks' order: the body gone, then the hummer gone, a turret taken, the body dead, the hummer destroyed, then A: each beats the
    /// ones after it, and a calm frame ends nothing.
    #[test]
    fn the_ends_come_in_order() {
        assert_eq!(decide(Frame::default()), None);
        let all = Frame { body_gone: true, gone: true, taken: true, body_dead: true, wrecked: true, leave: true };
        assert_eq!(decide(all), Some(End::Body));
        assert_eq!(decide(Frame { body_gone: false, ..all }), Some(End::Gone));
        assert_eq!(decide(Frame { body_gone: false, gone: false, ..all }), Some(End::Taken));
        assert_eq!(decide(Frame { body_gone: false, gone: false, taken: false, ..all }), Some(End::Dead));
        assert_eq!(decide(Frame { leave: true, wrecked: true, ..Frame::default() }), Some(End::Wrecked));
        assert_eq!(decide(Frame { leave: true, ..Frame::default() }), Some(End::Button));
    }

    /// A hummer is found by the log's name: the editor's `fv_hummer_<n>`, else its hash.
    #[test]
    fn a_hummer_is_named_for_the_log() {
        assert_eq!(name_of(0xe48c_8f5d), "fv_hummer_0");
        assert_eq!(name_of(0x1234_5678), "h_12345678");
    }

    /// E's get-out is a press of the key, not the OS's key repeat (#826's review, `GetOut::key`, `repeated`). The Move To cursor
    /// takes its E and lets it go while it is still down (play_squad_menu.rs `read_buttons`), and bevy's keyboard system takes the
    /// OS's next repeat for a press: that press gets nobody out. A fresh press does, and so does a hook's press straight into
    /// `ButtonInput` (no event, as BF_TEST_KEYS presses); a paused frame's gets nobody out either.
    #[test]
    fn a_key_repeat_gets_nobody_out() {
        use bevy::input::keyboard::Key;
        #[derive(Resource, Default)]
        struct Out(Vec<bool>);
        // (the frame's stand-ins: the cursor taking E, a hook pressing it, the game's clock stopped)
        #[derive(Resource, Default)]
        struct Stage { cursor: bool, hook: bool, paused: bool }
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin).init_resource::<Out>().init_resource::<Stage>()
            .add_systems(PreUpdate, (|mut keys: ResMut<ButtonInput<KeyCode>>, s: Res<Stage>| if s.cursor {
                keys.clear_just_pressed(GET_OUT_KEY);
                keys.release(GET_OUT_KEY);
            }).after(bevy::input::InputSystem))
            .add_systems(Update, ((|mut keys: ResMut<ButtonInput<KeyCode>>, s: Res<Stage>| if s.hook {
                keys.press(GET_OUT_KEY);
            }), |mut get_out: GetOut, s: Res<Stage>, mut out: ResMut<Out>| out.0.push(get_out.key(s.paused))).chain());
        let frame = |app: &mut App, event: Option<(ButtonState, bool)>, stage: Stage| -> bool {
            *app.world_mut().resource_mut::<Stage>() = stage;
            if let Some((state, repeat)) = event {
                app.world_mut().send_event(KeyboardInput { key_code: GET_OUT_KEY, logical_key: Key::Character("e".into()), state, text: None,
                                                           repeat, window: Entity::PLACEHOLDER });
            }
            app.update();
            *app.world().resource::<Out>().0.last().expect("a frame")
        };
        let (press, repeat, release) = (Some((ButtonState::Pressed, false)), Some((ButtonState::Pressed, true)), Some((ButtonState::Released, false)));
        assert!(frame(&mut app, press, Stage::default()), "a press gets out");
        assert!(!frame(&mut app, repeat, Stage::default()), "held, its repeats are no press");
        assert!(!frame(&mut app, release, Stage::default()));
        assert!(!frame(&mut app, press, Stage { cursor: true, ..default() }), "the cursor's accept: its E");
        // (the cursor has closed; E is still down, and the OS repeats it)
        assert!(!frame(&mut app, repeat, Stage::default()), "the repeat after the cursor let E go: nobody out");
        assert!(app.world().resource::<ButtonInput<KeyCode>>().just_pressed(GET_OUT_KEY), "(bevy took that repeat for a press: the trap)");
        assert!(!frame(&mut app, repeat, Stage::default()));
        assert!(!frame(&mut app, release, Stage::default()));
        assert!(!frame(&mut app, press, Stage { paused: true, ..default() }), "under a menu: nothing");
        assert!(!frame(&mut app, release, Stage::default()));
        assert!(frame(&mut app, None, Stage { hook: true, ..default() }), "a hook's press: no event, no repeat");
    }
}
