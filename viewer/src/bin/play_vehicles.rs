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
//!    nor a flooded one (a hub under a liquid: play_vehicle_liquid.rs, #650), nor one with no ground at either door to come out
//!    on, on the water if not dry (`Vehicle::exit_anywhere`: nobody gets in who can't get out; `enter` refuses it too, the hook's way in).
//!  - **No seat, the body parked** (`enter`): the body stays where it stood, still (its controls off:
//!    play_script.rs `blocks_input`, the turret's take-over's rule), hidden (play.rs `follow_camera`; drawn
//!    while a cutscene's camera is the picture, `hidden`) and its weapon's crosshair off (play_hud.rs).
//!    It is the parked body by who it is (`parks`), not by being the controlled one: a hand-over's new
//!    character is not it. It is no target for anyone's sight (play.rs `sight_list`) and no pick for a
//!    hostile turret's AI (play_turret_ai.rs `drive`, `aim_fire`), the ticket's choice: nothing of it is
//!    seen while it is hidden. That doesn't wipe what an enemy already knew: it keeps the body as a contact
//!    until its forget time (`brain::FORGET`, 15 s) runs out, so for that long it may still have it as its
//!    target, unseen. The squad's leader stays the player: the squad follows the body where it is, and the
//!    Squad Command menu still takes orders (`script::blocks_orders`: the d-pad's keys 1-4 give the
//!    menu or, on a tap, a hand-over); a hand-over to a squad member on foot ends the ride (`End::Body`), the
//!    character left behind drawn again (play.rs `squad_control`). **Riders** (#561, play_vehicle_riders.rs): the mates near
//!    the hummer get in with the player and ride in its other three seats; a hand-over to one of them keeps the ride going
//!    with the player in that seat and the driver at the wheel (parked and safe still, the hummer held stopped: #665's hook),
//!    and every end of the ride gets them out with the player (`vehicle_riders::all_out`).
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
//!    footage, and a hummer has none; the body takes no damage aboard, #649, and the squad menu is how orders are given):
//!    the bars, the radar, the squad's portraits, the weapon panel, whatever they read of the body (the radar
//!    turns with the body's own view, not this one), but not the crosshair (the body's gun is off while it is
//!    parked: play_hud.rs) nor the item box (play_itembox.rs), with the hummer's health bar and the "[A] to get
//!    out." line more, under a HUD root like the hint lines' so the letterbox fades them.
//!  - **Leaving** (`control`, `Vehicle::exit_among`): A, VB_JUMP 36 (the turret's button), on its press, and not
//!    while a cutscene has the world (`script::in_cutscene`); the "[A] to get out." line (play_vehicle_hud.rs)
//!    says so. The body is set down beside the driver's door on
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
//!    foot, play_liquids.rs); with none on either the press is refused (logged) and the ride goes on (a ride the
//!    prompt or the hook started had an exit at its start, as neither enters a hummer without one; one
//!    since moved or walled in may have lost it), **unless the hummer has flooded** (#650, play_vehicle_liquid.rs: its engine is dead for
//!    good, so the player is not kept in it): a last pass takes floors the first two refuse (`Floor::Last`: up to `LAST_LEVEL` over or
//!    under the hummer, and any slope the game's character stands on), and where even that finds no ground the body stays where it is
//!    parked, as a wrecked hummer's does, and the ride ends. The body's
//!    health, weapons and items are not touched anywhere in all this. The body's camera cuts back
//!    with its wall test and looks at the door from the open side (`Exit::look`: the body faces out,
//!    the camera faces the hummer), so the picture has the hummer and its prompt in it.
//!  - **The ends** (`decide`, in the order of the controller's checks as the turret's are): the
//!    controlled character isn't the body any more; the hummer has left the world; a turret was taken
//!    over meanwhile (one session at a time, a guard); the body died; the hummer was destroyed (the
//!    body is set down as for A, or stays parked where no door has ground); A. Leaving the map ends
//!    the ride with it (`leave_map`).
//!
//! Test hooks: BF_TEST_VEHICLE_ENTER=<s>[,<placement>][;<s>[,<placement>]...] has the player get
//! into the hummer of that placement name (`fv_hummer_0`, hashed, or `h_` and eight hex digits; the
//! hummer nearest the body without one) at that sim time, from wherever the body stands (the prompt's
//! reach is the press's, not the hook's, but a hummer with no exit is refused as at the prompt);
//! BF_TEST_VEHICLE_LEAVE=<s>[;<s>...] presses A at those times (nothing in a cutscene, as the button);
//! BF_VEHICLE_LOG=1 logs the map's hummers and what each side's exit would be once the arena
//! is up, each ride's start (the vehicle, the body and where it parks; the view's first frame is
//! play_vehicle_camera.rs's) and end (how, where the body comes out, what was tried), and each refusal.
//! BF_TEST_VEHICLE_WALLED=1 (#650) gives every press of A the answer of a hummer with no ground at either door, wet, dry or steep: a
//! hummer that hasn't flooded refuses the press (the player stays in), one that has ends the ride and leaves the body parked.
//! BF_TEST_GOTO, BF_TEST_USE (the prompt's hold), BF_TEST_VB=36,<s> (A), BF_TEST_RSTICK and BF_TEST_MOUSE (the
//! camera's swing: `Pad::look`, play_turret_gun.rs, reads the right stick and the mouse, not BF_TEST_LSTICK) and
//! BF_TEST_MOVE_OBJECT (to put a hummer beside a wall or another hummer, play_moving.rs) drive the rest.

use std::sync::Mutex;

use super::weapon_pickups::{HEIGHT, KEEP};
use super::*;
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
/// VB_JUMP, the A button: the turret's leave (play_turret_control.rs `VB_JUMP`: `a-button vb="36"` mode 1, a press
/// edge, in common/game-options-en.xml), the demo's here too; the HUD's "get out" line shows its glyph (play_vehicle_hud.rs).
pub(super) const VB_A: i64 = 36;
/// How far the body's spots are beyond the hull's side, nearest first (m): the body's radius and 0.3 m
/// to spare. **The demo's own.**
const OUT: f32 = BODY_RADIUS + 0.3;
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
/// How close another character can be to a spot for the body to be set down on it (m, across the ground): two bodies'
/// radii, the distance under which play.rs `collide` pushes two characters apart (the player taking 0.2 of the overlap),
/// so the leaver would be shoved off the spot (0.45 m when #554's first build was checked with a body parked on it). **The demo's own** rule.
const CROWD: f32 = 2.0 * BODY_RADIUS;
/// How close two sim times have to be to be the same (a hook's time is met by the frame whose clock is
/// within this): play_turret_gun.rs `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;

/// Who the parked body is while a ride runs (a session that has not left yet): the `Player::who` of the character the player was
/// when it got in; None while none runs. By who it is and not by "the controlled one": a hand-over's new character, which the Update
/// chain meets a frame before `control` ends the ride, is not the parked body, so it is neither hidden nor cut off from its
/// pad for that frame. Read where the body's controls are cut (play_script.rs `blocks_input`, as for a turret), by the camera
/// (play.rs `follow_camera`), the sight list (play.rs `sight_list`: since #558 the AI sees the parked body at the driver's seat,
/// play_vehicle_ai.rs `seat_of`, and takes it for a target there; the attack goals' list of characters has its head and hips there,
/// play_follow.rs `Lead::of`), the shots', bolts' and missiles' body tests, which pass it
/// (#558: play.rs's AI shots, play_bolts.rs `units_met`, play_missile.rs), the way out of a hummer's path (play_vehicle_ai.rs
/// `reacts`), the turrets' AI pick (play_turret_ai.rs), the crosshair (play_hud.rs), the item box (play_itembox.rs, #556), the
/// depth of field (play_dof.rs) and the damage path (`safe_inside`, #649: play.rs `take_hit` and `Player::lose_health`,
/// play_damage.rs `Hit::on`, play_gas.rs). Set by `enter`, cleared by `leave` and by `leave_map`.
static PARKED: Mutex<Option<Who>> = Mutex::new(None);

/// Whether `p` is the body parked in a vehicle (see PARKED).
pub fn parks(p: &Player) -> bool {
    PARKED.lock().is_ok_and(|w| *w == Some(p.who()))
}

/// Who the parked body is (PARKED): the driver of the player's hummer, whoever the player controls now (#561: a hand-over to a rider
/// leaves him at the wheel, play_vehicle_riders.rs). None while no ride runs. What the AI sees in the driver's seat (play_vehicle_ai.rs
/// `watch`) and whom a run-over is put down to (play_vehicle_impacts.rs).
pub fn driver() -> Option<Who> {
    PARKED.lock().ok().and_then(|w| *w)
}

/// Whether `p` takes no damage of any kind: it is the driver's parked body (`parks`), inside the hummer. **The product owner's
/// decision (#649, 2026-12-10); the game has no drivable hummer**, so nothing here is from the game's data. Held where damage
/// is taken, not at each source: `Hit::on` (every hit's amount is 0, so each source that skips a hit of nothing skips this one),
/// `take_hit` (play.rs: the one handler every hit, blast, fall, liquid and trigger kill goes through) and `Player::lose_health`
/// (the three places that take a part of a tick off), and the gas cloud's own victim test (play_gas.rs). The hummer takes its
/// damage as before. The ride ends, the body is a normal one again and the next hit on it counts: a wrecked hummer's rider is put
/// out by `exit_wrecked` and spared the wreck's own blast (`EffectSpawn::spares`, play_vehicle_wreck.rs). Not while a deliberate
/// kill is dealt (the test hooks' BF_TEST_DIE and BF_TEST_SUICIDE, `invincible::killing`).
pub fn safe_inside(p: &Player) -> bool {
    parks(p) && !super::invincible::killing()
}

/// Whether the parked body `p` is kept out of the picture: it is hidden (the ride's camera has nothing to show it for) except
/// while a cutscene's camera is the picture (`cutscene_camera`: `Cutscenes::camera_shown`), where the body stands where it was
/// left, as everyone else does. A rider (#561, play_vehicle_riders.rs `rides`) is hidden whatever the camera: it sits inside the hull,
/// not beside it. The demo's own choice.
pub fn hidden(p: &Player, cutscene_camera: bool) -> bool {
    (parks(p) && !cutscene_camera) || super::vehicle_riders::rides(p)
}

/// The parked body set (`enter`) or cleared (a ride's end, `leave_map`).
fn set_parked(who: Option<Who>) {
    if let Ok(mut w) = PARKED.lock() {
        *w = who;
    }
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
}

/// One of a vehicle's two sides: where the driver's door is (local -x, the left: **a guess**, left-hand drive;
/// the hummer's model has no seat or wheel to say) and the other one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Driver,
    Passenger,
}

impl Side {
    /// Which way the side faces along the hummer's local x: -1 (the left) for the driver's, +1 for the other.
    fn sign(self) -> f32 {
        match self {
            Side::Driver => -1.0,
            Side::Passenger => 1.0,
        }
    }

    /// The side's words for the log.
    fn name(self) -> &'static str {
        match self {
            Side::Driver => "driver's",
            Side::Passenger => "passenger's",
        }
    }
}

/// Where the body comes out (`Vehicle::exit_with`): its feet, the yaw that faces it out (the player's own: heading
/// (-sin, -cos)), the camera's heading (`look`: from the spot toward the door's point on the hull, so the picture the body's camera
/// cuts to has the hummer and its prompt in it and the camera sits on the open side, not jammed against the hull behind a body that
/// faces away from it: **the demo's own**), the side it is on and how many spots were tried on each side up to it (`tried`, the
/// driver's first), the passes that found none before it (`Exit::after_failed`) counted whole.
#[derive(Clone, Copy, Debug)]
pub(super) struct Exit {
    pub feet: Vec3,
    pub yaw: f32,
    pub look: f32,
    pub side: Side,
    pub tried: [usize; 2],
}

impl Exit {
    /// The same exit, found after `passes` earlier passes over every spot that found none (the dry pass before a wet one, #650): each tried all
    /// of `SPOTS` on each side, which the log's "spots tried" counts too (the review of #650: a wet exit said "1 spots tried" after 20 dry ones).
    fn after_failed(mut self, passes: usize) -> Exit {
        self.tried = self.tried.map(|t| t + passes * SPOTS.len());
        self
    }
}

/// A hummer on the map: where the level puts it, the box round its collision and where its doors are along it.
/// What the prompt, the ride and the exit measure from.
#[derive(Clone, Debug)]
pub(super) struct Vehicle {
    /// the placement's name (what the level and the hooks call it: `fv_hummer_0`, hashed)
    pub name: u32,
    /// its place in `Level::objects`: the arena's object number (`Tri::object`), what its collision is by
    pub object: usize,
    /// its transform as the level places it; where it is now is `place`
    pub rest: Mat4,
    /// the box round its collision (`Hull`)
    pub hull: Hull,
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
        let arch = o.archetype?;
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
        let hull = Hull::of(solid).or(model)?;
        let drawn = model.unwrap_or(hull);
        let door_z = Hull::of(doors).map_or((hull.lo.z + hull.hi.z) * 0.5, |d| (d.lo.z + d.hi.z) * 0.5);
        let rig = super::driving::Rig::of(&tyres, &rims, &axles);
        Some(Vehicle { name: o.name, object, rest: o.transform, hull, drawn, door_z, rig, wreck })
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
    /// world's floor (`fallen`), not flooded (a hummer with a hub under a liquid has stalled for good: #650, play_vehicle_liquid.rs).
    pub fn usable(&self) -> bool {
        !self.fallen() && !super::vehicle_liquid::flooded(self.object as u32)
            && world::arena().is_some_and(|a| a.breakable(self.object).is_none_or(|b| !a.is_dead(b) && !a.is_broken(b) && !a.is_gone(b)))
    }

    /// Whether it is under the world's floor (play_driving.rs `OUT_OF_WORLD`, the game's -500 m): driven off the level, or moved
    /// there by a hook (#555). It is driven no more there, and a ride in it ends as for one taken out of the world (`gone`).
    fn fallen(&self) -> bool {
        self.place().w_axis.y < super::driving::OUT_OF_WORLD
    }

    /// Whether it rolls, driven and not stopped yet (play_driving.rs `rolling`, #555): it isn't offered to get into then, and
    /// `enter` refuses it.
    pub fn rolling(&self) -> bool {
        super::driving::rolling(self.object as u32)
    }

    /// Whether it has been taken out of the world (a destroyer-trigger, or its break's countdown ran out), or has fallen under its
    /// floor (`fallen`).
    fn gone(&self) -> bool {
        self.fallen() || world::arena().is_none_or(|a| a.breakable(self.object).is_some_and(|b| a.is_gone(b)))
    }

    /// Whether it has been destroyed or broken (the arena's `is_dead` / `is_broken`).
    fn wrecked(&self) -> bool {
        self.breakable().zip(world::arena()).is_some_and(|(b, a)| a.is_dead(b) || a.is_broken(b))
    }

    /// The hull's nearest point to the character at `at` across the ground, raised to the door's height (`DOOR_UP` over
    /// the hull's floor), in the world, and how far across the ground that is (0 over the hull): where the ring goes and the
    /// use line starts. `place` is where the hummer is.
    pub fn approach(&self, place: Mat4, at: Vec3) -> (Vec3, f32) {
        let p = place.inverse().transform_point3(at);
        let q = Vec3::new(p.x.clamp(self.hull.lo.x, self.hull.hi.x), self.hull.lo.y + DOOR_UP, p.z.clamp(self.hull.lo.z, self.hull.hi.z));
        (place.transform_point3(q), Vec2::new(p.x - q.x, p.z - q.z).length())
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

    /// The spots the body can come out on for `side`, in the order they are tried (`SPOTS`), beyond the box `reach` (the hull, or
    /// the wreck's reach too, `reach_wrecked`) along the doors' centre `z`: each the spot's place on the ground in the world (the
    /// hummer's height) and the door's point on the hull beside it (at `DOOR_UP`), for the line between them.
    fn spots(&self, place: Mat4, side: Side, reach: Hull, z: f32) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let (face, beyond) = if side == Side::Driver { (self.hull.lo.x, reach.lo.x) } else { (self.hull.hi.x, reach.hi.x) };
        SPOTS.iter().map(move |&(out, along)| {
            let z = z + along;
            (place.transform_point3(Vec3::new(beyond + side.sign() * out, 0.0, z)), place.transform_point3(Vec3::new(face, self.hull.lo.y + DOOR_UP, z)))
        })
    }

    /// Where the body comes out at `place`: the driver's side first, then the passenger's, each side's spots nearest the door first,
    /// the first one `ground` accepts (it is given the spot's place across the ground, as (x, z), and the door's point beside it,
    /// and gives the floor's height there if the body can stand on it). None when neither side has one.
    pub fn exit_with(&self, place: Mat4, ground: impl FnMut(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        self.exit_beyond(place, self.hull, ground)
    }

    /// `exit_with` for spots beyond the box `reach` (the hull's, or `reach_wrecked`) instead of the hull's sides.
    fn exit_beyond(&self, place: Mat4, reach: Hull, mut ground: impl FnMut(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        let mut tried = [0usize; 2];
        for (n, side) in [Side::Driver, Side::Passenger].into_iter().enumerate() {
            for (spot, door) in self.spots(place, side, reach, self.door_z) {
                tried[n] += 1;
                if let Some(y) = ground(Vec2::new(spot.x, spot.z), door) {
                    let out = place.transform_vector3(Vec3::new(side.sign(), 0.0, 0.0));
                    let to_door = Vec3::new(door.x - spot.x, 0.0, door.z - spot.z);
                    return Some(Exit { feet: Vec3::new(spot.x, y, spot.z), yaw: heading_yaw(out), look: heading_yaw(to_door), side, tried });
                }
            }
        }
        None
    }

    /// What a destroyed hummer's surroundings must be clear of: the box round its hull and its wreck's collision (`wreck`), whose doors
    /// hang out past the hull's sides. The hull's alone where there is no wreck's.
    fn reach_wrecked(&self) -> Hull {
        self.wreck.map_or(self.hull, |w| self.hull.union(w))
    }

    /// `exit_with` on the arena (`ground_at`: dry ground only), the hummer where it is now: whether anyone can get out of it onto dry
    /// ground. What `ride_along` puts the parked body back on while the hummer moves (the body isn't taken into a liquid unseen, #650);
    /// the prompt and the ride's start ask `exit_anywhere`.
    pub fn exit(&self) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_with(place, self.ground(&a, place, Floor::Dry))
    }

    /// `exit`, then where no spot has dry ground the same spots with a liquid over them (#650, the product owner's rule: the driver is put out
    /// onto the water, the sludge or the lava if need be, and wades as on foot): whether anyone can get out of it, for the prompt (it is
    /// offered only where this is Some) and the ride's start. A flooded hummer isn't offered or entered (`usable`): its last pass is `exit_among`'s.
    pub fn exit_anywhere(&self) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_dry_or_wet(place, &[], self.ground(&a, place, Floor::Dry), self.ground(&a, place, Floor::Wet))
    }

    /// `exit_anywhere`, passing over the spots another character stands on (`crowded`): `others` are the hips (`Player::position`) of the
    /// characters in the world but the one coming out. Where every spot the ground accepts is crowded the first of them is taken,
    /// as `exit` gives it (a crowd never refuses the press: `collide` pushes the leaver clear). The spot the body comes out on: the
    /// dry ground's if any spot has it, else a spot on the water (#650); and for a **flooded** hummer, whose driver is not kept in it,
    /// else a spot on a floor the first two refuse (`Floor::Last`). None where nothing has ground (the press is refused for any hummer
    /// but a flooded one, whose body then stays where it is parked: `control`).
    pub fn exit_among(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        let flooded = super::vehicle_liquid::flooded(self.object as u32);
        self.exit_passes(place, others, flooded, self.ground(&a, place, Floor::Dry), self.ground(&a, place, Floor::Wet), self.ground(&a, place, Floor::Last))
    }

    /// `exit_dry_or_wet`, and where no spot has even the water's ground and the hummer `flooded` (#650: its engine is dead for good, so its
    /// driver is not kept in it), the spots once more with the ground `last` (`Floor::Last`: the floor level and flat enough no longer asked
    /// for, the body's room and the line from the door still). A hummer that hasn't flooded has no last pass: it refuses the press as it
    /// did.
    fn exit_passes(&self, place: Mat4, others: &[Vec3], flooded: bool, dry: impl Fn(Vec2, Vec3) -> Option<f32>, wet: impl Fn(Vec2, Vec3) -> Option<f32>,
                   last: impl Fn(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        self.exit_dry_or_wet(place, others, dry, wet)
            .or_else(|| flooded.then(|| self.exit_avoiding(place, self.hull, others, last).map(|e| e.after_failed(2))).flatten())
    }

    /// The ground test `exit_with` takes, on the arena `a` for the hummer at `place` (`ground_in`), as strict as `floor` says.
    fn ground<'a>(&self, a: &'a world::Arena, place: Mat4, floor: Floor) -> impl Fn(Vec2, Vec3) -> Option<f32> + 'a {
        let (object, ref_y) = (self.object as u32, place.w_axis.y);
        move |at, door| ground_in(a, object, ref_y, at, door, floor)
    }

    /// `exit_avoiding` with the ground `dry`, and where no spot has it the ground `wet` (#650: `ground` with the liquid allowed): a spot
    /// on the water is only the last resort, so a dry one at the other door, or a farther one on the same side, is taken before it.
    fn exit_dry_or_wet(&self, place: Mat4, others: &[Vec3], dry: impl Fn(Vec2, Vec3) -> Option<f32>, wet: impl Fn(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        self.exit_avoiding(place, self.hull, others, dry).or_else(|| self.exit_avoiding(place, self.hull, others, wet).map(|e| e.after_failed(1)))
    }

    /// Where the body comes out when the hummer has been destroyed (`End::Wrecked`, #559): `exit_among` with the spots beyond what
    /// the wreck that replaces it reaches (`reach_wrecked`), not its hull's sides: the wreck's doors hang out past them, and its
    /// collision, put in the next frame, would stand across a body set down at the hull's spot (BLOCKING 1 of #559's review: the
    /// rider landed 0.25 m inside the driver's door). Where neither side has ground beyond the wreck's reach the hull's spots are the
    /// answer, as `exit_among` gives them. **Dry ground first, then the water** (#650): only where no spot at all has dry ground, a hummer
    /// destroyed in a liquid puts its driver out on the water, as A does (`exit_dry_or_wet`); where no spot has ground at all the body stays
    /// where it is parked (None: `leave`).
    pub fn exit_wrecked(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_wrecked_dry_or_wet(place, others, self.ground(&a, place, Floor::Dry), self.ground(&a, place, Floor::Wet))
    }

    /// `exit_wrecked` with the grounds given (`ground`: `dry`, and `wet` with a liquid allowed over the spot): the spots beyond the wreck's
    /// reach and then the hull's with the dry ground, and only where neither has a spot the same two passes with the wet (#650). The dry
    /// outcome of every hummer on dry land is what it was.
    fn exit_wrecked_dry_or_wet(&self, place: Mat4, others: &[Vec3], dry: impl Fn(Vec2, Vec3) -> Option<f32>, wet: impl Fn(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        let beyond = |ground: &dyn Fn(Vec2, Vec3) -> Option<f32>| {
            self.exit_avoiding(place, self.reach_wrecked(), others, ground).or_else(|| self.exit_avoiding(place, self.hull, others, ground))
        };
        beyond(&dry).or_else(|| beyond(&wet).map(|e| e.after_failed(2)))
    }

    /// `exit_among` with the ground given as `exit_with` takes it, the spots beyond the box `reach`: the first spot `ground` accepts that
    /// no one of `others` is on, else the first it accepts.
    fn exit_avoiding(&self, place: Mat4, reach: Hull, others: &[Vec3], ground: impl Fn(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        self.exit_beyond(place, reach, |at, door| ground(at, door).filter(|&y| !crowded(others, at, y)))
            .or_else(|| self.exit_beyond(place, reach, &ground))
    }

    /// Whether a character whose feet are at `feet` stands where the wreck that replaces the hummer at `place` could reach it (#559):
    /// inside `reach_wrecked`'s box grown by a body's radius, at a height the box reaches. Only the cheap first test: the box is the
    /// bounding box of the wreck's collision, most of which is inside the hull's (on sdm_e10 only two door fins reach beyond it, at the
    /// doors' z), so what is near it is measured against the collision's own triangles (play_vehicle_wreck.rs `body_gap`).
    pub fn near_wreck(&self, place: Mat4, feet: Vec3) -> bool {
        let reach = self.reach_wrecked();
        let local = place.inverse().transform_point3(feet);
        let across = |lo: f32, hi: f32, v: f32| v > lo - BODY_RADIUS && v < hi + BODY_RADIUS;
        across(reach.lo.x, reach.hi.x, local.x) && across(reach.lo.z, reach.hi.z, local.z) && local.y + BODY_HEIGHT > reach.lo.y && local.y < reach.hi.y
    }

    /// Where a character whose feet are at `feet`, one the wreck's collision overlaps (the caller's test: `near_wreck`, then the
    /// triangles), goes when the wreck that replaces the hummer is put in at `place` (#559): the nearest spot beyond the wreck's reach
    /// on the side it is nearer to, then the other (`SPOTS`, along the character's own place along the wreck instead of the doors'), that
    /// `ground_at` accepts and no one of `others` stands on (their hips); None where no spot has ground. Where no spot has dry ground
    /// the same spots are tried with a liquid allowed over them (`Floor::Wet`, #650: a character the wreck of a hummer in a pond
    /// overlaps is set down on the water, as the rider is by `exit_wrecked`). **The demo's own**: the game puts no wreck down.
    pub fn out_of_wreck(&self, place: Mat4, feet: Vec3, others: &[Vec3]) -> Option<Vec3> {
        let reach = self.reach_wrecked();
        let local = place.inverse().transform_point3(feet);
        let a = world::arena()?;
        let nearer = if local.x < (reach.lo.x + reach.hi.x) * 0.5 { Side::Driver } else { Side::Passenger };
        let other = if nearer == Side::Driver { Side::Passenger } else { Side::Driver };
        let spots: Vec<(Vec3, Vec3)> = [nearer, other].into_iter().flat_map(|side| self.spots(place, side, reach, local.z)).collect();
        [Floor::Dry, Floor::Wet].into_iter().find_map(|floor| spots.iter().find_map(|&(spot, door)| {
            let at = Vec2::new(spot.x, spot.z);
            ground_in(&a, self.object as u32, feet.y, at, door, floor).filter(|&y| !crowded(others, at, y)).map(|y| Vec3::new(spot.x, y, spot.z))
        }))
    }

    /// What each side's exit is on the arena as it is (the driver's first), for the log: the first spot `ground_at` accepts on
    /// each side (its feet), None for a side with none.
    fn survey(&self) -> [Option<Vec3>; 2] {
        let (Some(a), place) = (world::arena(), self.place()) else { return [None; 2] };
        [Side::Driver, Side::Passenger].map(|side| {
            self.spots(place, side, self.hull, self.door_z).find_map(|(spot, door)| ground_at(&a, self.object as u32, place.w_axis.y, Vec2::new(spot.x, spot.z), door).map(|y| Vec3::new(spot.x, y, spot.z)))
        })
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

/// The floor the body can be set down on at `at` (across the ground), for a hummer standing at height `ref_y` with the
/// door at `door`: the floor within `LEVEL_WITH` of the hummer's height and flatter than `FLAT_ENOUGH`, no liquid over it,
/// `Arena::clear` for a body standing on it (the player's: its radius, height and step), and nothing but the hummer's own
/// collision (`object`) between the door and the body's chest there. Its height; None where any of it fails.
fn ground_at(a: &world::Arena, object: u32, ref_y: f32, at: Vec2, door: Vec3) -> Option<f32> {
    ground_in(a, object, ref_y, at, door, Floor::Dry)
}

/// `ground_at` with the strictness of `floor`: a liquid allowed over the floor (`Floor::Wet`, #650: a character wades there as on foot, the
/// game's characters walking on a liquid's bed: play_liquids.rs), and for a flooded hummer's last pass a floor further from the hummer's
/// height and steeper (`Floor::Last`). The rest of the tests are the same.
fn ground_in(a: &world::Arena, object: u32, ref_y: f32, at: Vec2, door: Vec3, floor: Floor) -> Option<f32> {
    let (g, n) = a.floor_below(at.x, at.y, ref_y + floor.level(), world::Body::Player)?;
    if !floor.fits(g, n, ref_y) || (!floor.wet() && a.liquid_at(at.x, at.y, g).is_some()) {
        return None;
    }
    if !a.clear(at, BODY_RADIUS, g, g + BODY_HEIGHT, STEP_UP, world::Mover::Player) {
        return None;
    }
    let to = Vec3::new(at.x, g + CHEST, at.y) - door;
    (to.length() < 1e-4 || ray_hit_past(door, to.normalize(), to.length(), &[object]).is_none()).then_some(g)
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
/// level names them by the hash of that text), else `h_` and its hash.
pub(super) fn name_of(name: u32) -> String {
    (0..64).map(|n| format!("fv_hummer_{n}")).find(|t| bf_viewer::bf::hash::h(t) == name).unwrap_or_else(|| format!("h_{name:08x}"))
}

/// The player's ride in a hummer (`VehicleControl`): the vehicle, the body parked, the view (play_vehicle_camera.rs) and the HUD
/// (play_vehicle_hud.rs).
pub(super) struct Session {
    /// the hummer it is in (a copy: where it is now is `Vehicle::place`)
    pub vehicle: Vehicle,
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
    /// The hummer the player is in while a ride runs and hasn't been left (`Session::ending`): what play_driving.rs drives (#555).
    pub fn riding(&self) -> Option<&Vehicle> {
        self.session.as_ref().filter(|s| !s.ending).map(|s| &s.vehicle)
    }

    /// The hummer a ride was left in this frame and what ended it (`Session::end`), until `control` drops the session next frame:
    /// what the sound's leave is told by (play_vehicle_sound.rs, #639).
    pub fn ended(&self) -> Option<(&Vehicle, End)> {
        self.session.as_ref().filter(|s| s.ending).and_then(|s| s.end.map(|e| (&s.vehicle, e)))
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
    /// BF_TEST_VEHICLE_WALLED is set (#650): A's press finds no ground at either door, as for a hummer walled in at both flanks or resting
    /// across a bank, which no map's hummer is at a place a recipe can drive it to
    walled: bool,
}

impl Hooks {
    /// The hooks from the environment.
    fn from_env() -> Hooks {
        Hooks {
            enters: parse_enters(&std::env::var("BF_TEST_VEHICLE_ENTER").unwrap_or_default()),
            leaves: parse_leaves(&std::env::var("BF_TEST_VEHICLE_LEAVE").unwrap_or_default()),
            log: std::env::var("BF_VEHICLE_LOG").is_ok(),
            walled: std::env::var("BF_TEST_VEHICLE_WALLED").is_ok(),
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
    /// the body died
    Dead,
    /// the hummer was destroyed
    Wrecked,
    /// A was pressed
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

/// What ends the ride this frame, if anything: the body gone from the slot, the hummer gone from the world, a turret taken, the body dead, the
/// hummer destroyed, then A: each beats the ones after it in the one frame, as the turret controller's checks do
/// (play_turret_control.rs `decide`).
fn decide(f: Frame) -> Option<End> {
    [(f.body_gone, End::Body), (f.gone, End::Gone), (f.taken, End::Taken), (f.body_dead, End::Dead), (f.wrecked, End::Wrecked), (f.leave, End::Button)]
        .into_iter().find(|&(on, _)| on).map(|(_, end)| end)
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

/// Where `who`'s feet are now (its hips `GROUND` under them), the player or one of the squad's list; `or` if it is in neither. Where
/// the ride's driver really stands (#561): `Session::parked` is where `ride_along` last put his body, and play.rs `update_player` may
/// have moved it since (out of a rock, apart from another body).
fn feet_of(player: &Player, squad: &Squad, who: Who, or: Vec3) -> Vec3 {
    std::iter::once(player).chain(squad.0.iter()).find(|m| m.who() == who).map_or(or, |m| m.position + Vec3::Y * GROUND)
}

/// The ride's frame: its end first (a ride left last frame finishes now), then the take-overs asked (the prompt's hold, the hook), the
/// body's controls off while a ride runs (`parks`). No press is read under a pause (the buttons' frame is none then), so nothing ends a
/// ride while the game's clock is stopped, and none under a cutscene (the cutscene bit is the body's other controls' gate: A is one).
/// The squad's mates board with the player at a take-over and get out with him at the end (#561, play_vehicle_riders.rs `board`,
/// `all_out`); the player may ride in a passenger's seat after a hand-over, and A gets everyone out from there too. `last` is who the
/// player controlled at the last frame's pass, which tells a hand-over from a controlled rider put out of its seat (the log's words).
#[allow(clippy::too_many_arguments)]
pub(super) fn control(mut ctl: ResMut<VehicleControl>, tr: Option<Res<triggers::Triggers>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
           cutscenes: Res<script::Cutscenes>, mut usables: Option<ResMut<super::usables::Usables>>, mut vis: Query<&mut Visibility>,
           mut noted: Local<Option<(u32, bool)>>, mut transforms: Query<&mut Transform>, mut last: Local<Option<Who>>) {
    let now = player.sim_time;
    // (#561: whether the controlled character is another than at the last frame's pass: a hand-over, play.rs `squad_control`, earlier in the frame)
    let was = last.replace(player.who());
    let handed = was.is_some_and(|w| w != player.who());
    let body = player.loaded.as_ref().map(|l| l.root);
    let cutscene = script::in_cutscene();
    let a_down = tr.as_ref().is_some_and(|t| t.button(VB_A));
    let hooks = ctl.hooks.get_or_insert_with(Hooks::from_env);
    let (log, walled) = (hooks.log, hooks.walled);
    // the hooks that are due, each once
    let enter_due = hooks.enters.get(hooks.entered).filter(|e| now >= e.0 - HOOK_SLACK).map(|e| e.1);
    hooks.entered += enter_due.is_some() as usize;
    let leave_hook = hooks.leaves.get(hooks.left).is_some_and(|&at| now >= at - HOOK_SLACK);
    hooks.left += leave_hook as usize;
    // (A is the body's control and is off under a cutscene, the hook's press with it: it fires once and is spent)
    let (pressed, leave_due) = (a_down && !cutscene, leave_hook && !cutscene);
    if cutscene && (a_down || leave_hook) && ctl.session.is_some() && log {
        println!("t {now:.2}: A pressed during a cutscene: nothing (the player stays in)");
    }
    // BF_VEHICLE_LOG: the map's hummers and what their sides' exits are, once the arena is up and the clock has run (a hummer
    // BF_TEST_MOVE_OBJECT moves at its time 0 is where it was moved to by then)
    if log && !ctl.surveyed && now > 0.0 && world::arena().is_some() {
        ctl.surveyed = true;
        for v in usables.iter().flat_map(|u| u.vehicles()) {
            let place = v.place();
            let side = |s: Option<Vec3>| s.map_or("blocked".to_string(), |s| format!("{s:.2}"));
            let [d, p] = v.survey();
            println!("hummer {} (h_{:08x}, object {}) at {:.2}, facing yaw {:.1}: hull x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2} (drawn x {:.2}..{:.2} y {:.2}..{:.2} \
                      z {:.2}..{:.2}), doors at z {:.2}; its wreck {}; the driver's side's exit {}, the passenger's {}",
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
            .find(|v| v.reach(v.place(), player.position, false).is_some() && (flooded(v) || v.usable() && v.exit_anywhere().is_none()))
            .map(|v| (v.name, flooded(v)));
        if stuck != *noted {
            if let Some((n, flood)) = stuck {
                println!("t {now:.2}: {} is in reach but the prompt leaves it out: {}", name_of(n),
                         if flood { "it is flooded, its engine dead for good" } else { "no clear ground at either door to come out on" });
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
        // (#561: the controlled character in a passenger's seat, after a hand-over to a rider: aboard all the same, so the ride goes on)
        let rider = super::vehicle_riders::rides(&player);
        let frame = Frame {
            body_gone: body != s.body && !rider,
            gone: s.vehicle.gone(),
            taken: super::turret_control::connected(),
            body_dead: player.dead,
            wrecked: s.vehicle.wrecked(),
            leave: pressed || leave_due,
        };
        if let Some(why) = decide(frame) {
            // (#561: what takes up the ground round the hummer: the others, the dead where they lie; and with another at the wheel the spot
            // his hidden body was last put on, beside where he stands: play_vehicle_riders.rs `taken`)
            let at_wheel = s.driver == player.who();
            let mut near = crowd(&squad);
            near.extend((!at_wheel).then(|| super::vehicle_riders::taken(s.parked)));
            // (A sets the body down at a door, a destroyed hummer's wreck's reach clear of its hanging doors: `exit_wrecked`)
            let exit = match why {
                // (BF_TEST_VEHICLE_WALLED: no ground at either door, wet, dry or steep, whatever the world has there)
                End::Button if walled => None,
                End::Button => s.vehicle.exit_among(&near),
                End::Wrecked => s.vehicle.exit_wrecked(&near),
                // (#561: a rider the player controls sits inside the hull, so it comes out at a door whatever ends the ride; the driver's body
                // is beside the hummer already)
                _ if rider => s.vehicle.exit_among(&near),
                _ => None,
            };
            // (a flooded hummer's driver is not kept in it, #650: its engine is dead for good, so the press ends the ride where no spot has ground
            // either, the body staying where it is parked as a wrecked hummer's does)
            let flooded = super::vehicle_liquid::flooded(s.vehicle.object as u32);
            if why == End::Button && exit.is_none() && !flooded {
                // (no door has ground to come out on: the press is refused and the ride goes on)
                if log {
                    println!("t {now:.2}: {}: A refused, no clear ground at either door (the driver's side {} spots tried, the passenger's {}): the player stays in",
                             name_of(s.vehicle.name), SPOTS.len(), SPOTS.len());
                }
            } else {
                if why == End::Button && exit.is_none() && log {
                    println!("t {now:.2}: {}: A, the hummer is flooded and no spot at either door has ground to come out on, even a steep or far one on the water: \
                              the ride ends and the body stays where it is parked", name_of(s.vehicle.name));
                }
                // (#561: a rider with no spot at either door comes out where the driver's body stands, beside the hummer: where it is, which
                // isn't always where it was last parked, `feet_of`)
                let beside = feet_of(&player, &squad, s.driver, s.parked);
                let exit = exit.or_else(|| rider.then(|| Exit { feet: beside, yaw: player.yaw, look: player.cam_yaw, side: Side::Driver, tried: [SPOTS.len(); 2] }));
                // (#561: `End::Body` with the same character controlled as last frame and another at the wheel: a controlled rider that the
                // seats' system put out of its seat last frame, play_vehicle_riders.rs `seat`)
                let put_out = why == End::Body && !handed && !at_wheel;
                leave(s, exit, &mut player, why, put_out, log);
                // (#561: a rider the player controls has its root put at the door now, not at next frame's step: a body dead in its seat is
                // drawn from the death's frame, play_deathcam.rs, and stood in the seat for that frame)
                if rider {
                    super::vehicle_riders::place_root(&player, &mut transforms);
                }
                // (#561: the riders get out with the player, before the wreck's blast and swap after this system find them in their seats. The
                // driver's body stands where `leave` has left it; the spot it was parked on counts as taken unless it is the one just set down
                // at a door)
                let beside = feet_of(&player, &squad, s.driver, s.parked);
                let parked = (!(at_wheel && exit.is_some())).then_some(s.parked);
                super::vehicle_riders::all_out(&s.vehicle, why, beside, parked, &mut player, &mut squad, &mut vis, &mut transforms, log);
                // (#561: a driver the player handed over from, hidden at the wheel every frame below, is drawn again where his body stands)
                if !at_wheel {
                    if let Some((d, _)) = unit_mut(&mut player, &mut squad, s.driver) {
                        if let Some(Ok(mut v)) = d.loaded.as_ref().filter(|_| !d.vaporised).map(|l| vis.get_mut(l.root)) {
                            *v = Visibility::Inherited;
                        }
                        if log {
                            // (where he stands, and how far that is from where he was last parked: a body put on a rock's top is taken off it,
                            // play.rs `out_of_rocks`)
                            let at = d.position + Vec3::Y * GROUND;
                            let off = at.distance(s.parked);
                            let moved = if off > 0.05 { format!(", {off:.2} m from where it was last parked ({:.2})", s.parked) } else { String::new() };
                            // (the player was at the wheel until this frame's hand-over to a mate on foot: no AI drove)
                            if why == End::Body && handed && was == Some(s.driver) {
                                println!("t {now:.2}: {} (the driver the player handed over from) is drawn again where his body stands, at {at:.2}{moved}", unit_name(d));
                            } else {
                                println!("t {now:.2}: {} (the AI at the wheel) gets out where his body stands, at {at:.2}{moved}", unit_name(d));
                            }
                        }
                    }
                }
            }
        }
    }
    // the take-overs asked for: the prompt's hold, then the hook's
    let rides: Vec<u32> = usables.as_mut().map(|u| u.take_rides()).unwrap_or_default();
    for name in rides {
        if let Some(v) = usables.as_ref().and_then(|u| u.vehicle(name)).cloned() {
            enter(&mut ctl, v, &mut player, &mut squad, &mut vis, body, "the use button", log);
        }
    }
    if let Some(wanted) = enter_due {
        let list: Vec<&Vehicle> = usables.as_ref().map(|u| u.vehicles().collect()).unwrap_or_default();
        let found = match wanted {
            Some(n) => list.iter().copied().find(|v| v.name == n),
            None => nearest(list.iter().copied(), player.position),
        };
        match found.cloned() {
            Some(v) => enter(&mut ctl, v, &mut player, &mut squad, &mut vis, body, "BF_TEST_VEHICLE_ENTER", log),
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
    // wheel, an AI character of the squad's list)
    if let Some((d, _)) = unit_mut(&mut player, &mut squad, s.driver) {
        ride_along(s, d);
    }
    // the body's camera is an uncontrolled character's: cut every frame, so it is on its full boom when the player comes back to it (a
    // rider's too, #561: its view is the ride's)
    player.rig.cut = true;
    // the body isn't drawn from the ride's first frame (`follow_camera` keeps it hidden after: play.rs), not a frame late, unless a
    // cutscene's camera is the picture (`hidden`: `follow_camera` has drawn it already). Whoever the player controls (#561: play.rs
    // `squad_control` draws the body handed over from, the driver's among them, again; and `follow_camera` draws only the player's, so the
    // driver's, the player riding in another seat, is drawn here under a cutscene's camera)
    let cutscene_camera = cutscenes.camera_shown(now);
    let want = if !cutscene_camera { Some(Visibility::Hidden) } else if s.driver != player.who() { Some(Visibility::Inherited) } else { None };
    if let (Some(want), Some(Ok(mut v))) = (want, s.body.map(|b| vis.get_mut(b))) {
        if *v != want {
            *v = want;
        }
    }
}

/// The player gets into hummer `v`: refused (logged) when a ride runs already, the body is dead, not in the world, or its controls are
/// off (a cutscene, a script's hold, a turret), or the hummer is flooded (#650), destroyed, gone, still rolling (#555) or has no ground
/// at either door to come out on, on the water if not dry.
/// Otherwise the body is parked where it stands (hidden and still: `blocks_input`, `follow_camera`, `sight_list` and the rest read
/// `parks`), the scope left, the use button's hold cleared, and the view started behind the hummer looking along its front; and the
/// squad's mates near the hummer board with it, a friendly NPC for a dead mate's seat (#561, play_vehicle_riders.rs `board`).
#[allow(clippy::too_many_arguments)]
fn enter(ctl: &mut VehicleControl, v: Vehicle, player: &mut Player, squad: &mut Squad, vis: &mut Query<&mut Visibility>, body: Option<Entity>, how: &str,
         log: bool) {
    let now = player.sim_time;
    let why = if ctl.session.is_some() { Some("a ride runs already") }
        else if player.dead { Some("the body is dead") }
        else if player.loaded.is_none() || player.absent { Some("the body isn't in the world") }
        else if script::blocks_input(player) { Some("the body's controls are off") }
        else if player.special.is_some() { Some("the body is using something") }
        else if super::vehicle_liquid::flooded(v.object as u32) { Some("the hummer is flooded: its engine is dead for good") }
        else if !v.usable() { Some("the hummer is destroyed or gone") }
        else if v.rolling() { Some("the hummer is still rolling") }
        else if v.exit_anywhere().is_none() { Some("no clear ground at either door to come out on") }
        else { None };
    if let Some(why) = why {
        if log {
            println!("t {now:.2}: getting into {} by {how} refused: {why}", name_of(v.name));
        }
        return;
    }
    let place = v.place();
    let parked = Vec3::new(player.position.x, player.position.y + GROUND, player.position.z);
    set_parked(Some(player.who()));
    player.leave_scope();
    player.use_held = false;
    player.rig.cut = true;
    let heading = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    if log {
        println!("t {now:.2}: the player gets into {} (h_{:08x}) at {:.2} by {how}: the body ({}) parked at {parked:.2}, {:.2} m from the hull, hidden; health {:.1} of {:.1}, weapon {}; \
                  the hummer's front is yaw {:.1}", name_of(v.name), v.name, place.w_axis.truncate(), unit_name(player), v.approach(place, player.position).1, player.health,
                 player.max_health, player.weapon, heading.to_degrees());
    }
    // (where it rides along, #555: where it stood, if that is within the prompt's reach of the hull, else the door's spot)
    let near = v.approach(place, player.position).1 <= REACH;
    let beside = place.inverse().transform_point3(if near { parked } else { v.exit_anywhere().map_or(parked, |e| e.feet) });
    // (the mates near it get in with the player, #561)
    super::vehicle_riders::board(&v, player, squad, vis, log);
    ctl.session = Some(Session { vehicle: v, body, driver: player.who(), parked, beside, turn: player.yaw - heading, carried: place, chase: default(), hud: default(),
                                 since: now, ending: false, to_body: false, end: None });
}

/// The parked body rides along with the hummer (#555): each frame the hummer has moved (driven, or by the map editor), the body is put
/// where it stood beside it when it got in (`Session::beside`, in the hummer's frame), on the floor there and facing as it did to the
/// hummer, if a body can stand there (`ground_at`, the line from the hull's nearest point at the door's height); else on the spot it
/// would come out on (`Vehicle::exit`); and where neither has ground it stays where it was last put. Put down as a ride's end sets it
/// down (`testtools::teleport`: a standing start), hidden still. So the squad follows it, the triggers and the radar have it where the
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
    let spot = place.transform_point3(s.beside);
    let (door, _) = s.vehicle.approach(place, spot);
    let feet = ground_at(&a, s.vehicle.object as u32, place.w_axis.y, Vec2::new(spot.x, spot.z), door).map(|y| Vec3::new(spot.x, y, spot.z))
        .or_else(|| s.vehicle.exit().map(|e| e.feet));
    if let Some(feet) = feet {
        let yaw = super::turrets::wrap(heading_yaw(place.transform_vector3(Vec3::NEG_Z)) + s.turn);
        super::testtools::teleport(player, feet, yaw);
        s.parked = feet;
    }
}

/// A ride ends (`End`): for A and a wrecked hummer the body is set down at `exit` (None: it stays where it is parked), for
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
        // (#561: dead in a passenger's seat, the body is set down at the door as a living one is, and its death camera, whose block
        // `follow_camera` has made at the seat if the kill landed before it this frame, is made again where the body is now,
        // play_camera.rs `dead_moved`: left at the seat's hips, inside the hull, the boom's wall test met the hull from within and the
        // view stayed in the cab for the death's 4 s)
        if player.dead {
            camera::dead_moved(player);
        }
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
            End::Body if put_out => "the controlled character was put out of its seat last frame (a script took hold of it, or it left the world)".to_string(),
            End::Body => "the controlled character is another".to_string(),
            End::Gone => "the hummer has left the world".to_string(),
            End::Taken => "a turret was taken over".to_string(),
            End::Dead => "the body is dead".to_string(),
            End::Wrecked => "the hummer was destroyed".to_string(),
            End::Button => "A".to_string(),
        };
        // (#561: from a passenger's seat, after a hand-over to a rider, not from where the driver's body is parked)
        let from = super::vehicle_riders::riders().into_iter().find(|&(w, _)| w == player.who())
            .map_or(format!("{:.2}", s.parked), |(_, seat)| format!("the {} seat", seat.name()));
        let spot = exit.map_or(format!("the body stays where it is parked, at {:.2}", s.parked), |e| {
            // (a spot on the water, #650: how far the surface is over its feet and the liquid's type, where it is in one)
            let wet = world::arena().and_then(|a| a.liquid_at(e.feet.x, e.feet.z, e.feet.y)).map_or(String::new(), |(y, t)| {
                format!(", on the water: the surface {:.2} m over its feet, liquid type {}", y - e.feet.y, t.kind)
            });
            format!("the body comes out on the {} side at {:.2} facing {:.1} degrees ({} spots tried on the driver's side, {} on the passenger's), from {from}{wet}",
                    e.side.name(), e.feet, e.yaw.to_degrees(), e.tried[0], e.tried[1])
        });
        println!("t {now:.2}: the player leaves {} (h_{:08x}) after {:.2} s: {how}; {spot}; health {:.1} of {:.1}, weapon {}", name_of(s.vehicle.name), s.vehicle.name,
                 now - s.since, player.health, player.max_health, player.weapon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's parked body loses no hit points (#649: `safe_inside`, held in `lose_health`); a body that isn't parked, and the same body once the ride is over, take theirs. Uses a character number
    /// (11) no other test does, as the parked body is a process-wide static.
    #[test]
    fn the_parked_driver_takes_no_damage() {
        let mut driver = Player::new(11);
        let mut other = Player::new(12);
        driver.health = 50.0;
        other.health = 50.0;
        set_parked(Some(driver.who()));
        assert!(safe_inside(&driver) && !safe_inside(&other));
        driver.lose_health(20.0);
        other.lose_health(20.0);
        assert_eq!((driver.health, other.health), (50.0, 30.0));
        set_parked(None);
        assert!(!safe_inside(&driver));
        driver.lose_health(20.0);
        assert_eq!(driver.health, 30.0, "out of the vehicle the hit counts");
    }

    /// The hull of the real hummer's collision, as BF_VEHICLE_LOG measures it on sdm_e10's `fv_hummer_0` (the first hummer of the
    /// map): x -1.72..1.73, y 0.01..2.27, z -2.88..2.97. The tests' numbers come from it, so they agree with the log's.
    const LO: Vec3 = Vec3::new(-1.72, 0.01, -2.88);
    /// The far corner of the same hull (see `LO`).
    const HI: Vec3 = Vec3::new(1.73, 2.27, 2.97);

    /// A hummer as the real one measures (`LO`..`HI`, its doors' centre 0.42 m ahead of the middle: BF_VEHICLE_LOG's "doors at z -0.42"),
    /// placed at sdm_e10's `fv_hummer_0`.
    fn hummer() -> Vehicle {
        Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: 7, rest: Mat4::from_translation(Vec3::new(47.6, 16.9, -31.5)),
                  hull: Hull { lo: LO, hi: HI }, drawn: Hull { lo: LO, hi: HI }, door_z: -0.42, rig: None, wreck: None }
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
        let e = v.exit_with(v.place(), |at, _| Some(16.9 + at.x * 0.0)).expect("an exit");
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
        let e = v.exit_with(v.place(), |_, _| Some(16.9)).expect("an exit");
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
        let e = v.exit_with(p, |at, _| (at.x > 47.6).then_some(16.9)).expect("the other side");
        assert_eq!((e.side, e.tried), (Side::Passenger, [SPOTS.len(), 1]));
        assert!((e.feet.x - (47.6 + HI.x + OUT)).abs() < 1e-4);
        assert!((Vec2::new(-e.yaw.sin(), -e.yaw.cos()) - Vec2::new(1.0, 0.0)).length() < 1e-5);
        // both blocked: none
        assert!(v.exit_with(p, |_, _| None).is_none());
        // the nearest spot blocked takes the next one along the same side
        let mut n = 0;
        let e = v.exit_with(p, |_, _| { n += 1; (n == 2).then_some(16.9) }).expect("the second spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [2, 0]));
        assert!((e.feet.z - (-31.5 - 0.42 + ALONG)).abs() < 1e-4, "{}", e.feet);
    }

    /// A hummer standing in a pond has no dry spot at either door, and the driver is put out on the water (#650): the same spots are tried with
    /// the liquid allowed over them, nearest the door first and the driver's side first; a dry spot anywhere, at the other door too, is taken
    /// before the nearest wet one; the wet pass passes over a spot another stands on, as the dry one does; no ground at all still refuses; and
    /// the spots tried count the dry pass's too (the wet exit's log said "1 spots tried" after twenty).
    #[test]
    fn the_water_is_the_last_resort() {
        let v = hummer();
        let p = v.place();
        let ground = |_: Vec2, _: Vec3| Some(16.9);
        let none = |_: Vec2, _: Vec3| None::<f32>;
        // (nothing dry: the driver's first spot, on the water)
        let e = v.exit_dry_or_wet(p, &[], none, ground).expect("a spot on the water");
        assert_eq!((e.side, e.tried), (Side::Driver, [SPOTS.len() + 1, SPOTS.len()]));
        // (a dry spot on the passenger's side beats the wet one beside the driver's door)
        let dry_far = |at: Vec2, _: Vec3| (at.x > 47.6).then_some(16.9);
        let e = v.exit_dry_or_wet(p, &[], dry_far, ground).expect("the dry side");
        assert_eq!(e.side, Side::Passenger);
        // (dry ground at the first spot: the water isn't asked at all)
        let asked = std::cell::Cell::new(0);
        let e = v.exit_dry_or_wet(p, &[], ground, |_: Vec2, _: Vec3| { asked.set(asked.get() + 1); Some(16.9) }).expect("a dry spot");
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
        let ground = |_: Vec2, _: Vec3| Some(16.9);
        let none = |_: Vec2, _: Vec3| None::<f32>;
        let asked = std::cell::Cell::new(0);
        let last = |_: Vec2, _: Vec3| { asked.set(asked.get() + 1); Some(16.9) };
        // (not flooded: no ground, wet or dry, is a refusal, and the last pass isn't asked)
        assert!(v.exit_passes(p, &[], false, none, none, last).is_none() && asked.get() == 0);
        // (flooded: the last pass's first spot, the driver's, the count the two failed passes' twenty and its own)
        let e = v.exit_passes(p, &[], true, none, none, last).expect("a spot in the last pass");
        assert_eq!((e.side, e.tried, asked.get()), (Side::Driver, [2 * SPOTS.len() + 1, 2 * SPOTS.len()], 1));
        // (dry ground, or the water's, is taken first and the last pass isn't asked)
        asked.set(0);
        assert!(v.exit_passes(p, &[], true, ground, none, last).is_some() && v.exit_passes(p, &[], true, none, ground, last).is_some() && asked.get() == 0);
        // (the last pass's ground only on the passenger's side: that side's first spot)
        let far = |at: Vec2, _: Vec3| (at.x > 47.6).then_some(16.9);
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
        v.exit_with(v.place(), |at, door| { seen.push((at, door)); None });
        assert_eq!(seen.len(), 2 * SPOTS.len());
        let (at, door) = seen[1];
        assert!((door - Vec3::new(47.6 + LO.x, 16.9 + LO.y + DOOR_UP, at.y)).length() < 1e-4, "{door}");
        // (the passenger's side's first is on the +x face)
        let (_, door) = seen[SPOTS.len()];
        assert!((door.x - (47.6 + HI.x)).abs() < 1e-4);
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
        let e = v.exit_beyond(p, v.reach_wrecked(), |_, _| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4, "{}", e.feet);
        assert!(e.feet.x + BODY_RADIUS < 47.6 + WRECK.lo.x - 0.29, "the body clears the door by its 0.3 m to spare: {}", e.feet);
        let mut seen = vec![];
        v.exit_beyond(p, v.reach_wrecked(), |_, door| { seen.push(door); None });
        assert!((seen[0].x - (47.6 + LO.x)).abs() < 1e-4 && (seen[SPOTS.len()].x - (47.6 + HI.x)).abs() < 1e-4, "the lines start on the hull's faces: {seen:?}");
        // (the passenger's side, the driver's blocked: past the wreck's other door)
        let e = v.exit_beyond(p, v.reach_wrecked(), |at, _| (at.x > 47.6).then_some(16.9)).expect("the other side");
        assert_eq!(e.side, Side::Passenger);
        assert!((e.feet.x - (47.6 + WRECK.hi.x + OUT)).abs() < 1e-4, "{}", e.feet);
        // (the hull's spot, which the hummer's own exit uses, is inside the wreck's doors: the case the reach is for)
        assert!(v.exit_with(p, |_, _| Some(16.9)).expect("an exit").feet.x + BODY_RADIUS > 47.6 + WRECK.lo.x, "the hull's spot is under the doors");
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
        let ground = |_: Vec2, _: Vec3| Some(16.9);
        let none = |_: Vec2, _: Vec3| None::<f32>;
        // (nothing dry: the driver's first spot beyond the wreck's reach, on the water)
        let e = v.exit_wrecked_dry_or_wet(p, &[], none, ground).expect("a spot on the water");
        assert_eq!((e.side, e.tried), (Side::Driver, [2 * SPOTS.len() + 1, 2 * SPOTS.len()]));
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4, "{}", e.feet);
        // (dry beyond the reach: that one, and the water is never asked)
        let asked = std::cell::Cell::new(0);
        let e = v.exit_wrecked_dry_or_wet(p, &[], ground, |_: Vec2, _: Vec3| { asked.set(asked.get() + 1); Some(16.9) }).expect("a dry spot");
        assert!((e.feet.x - (47.6 + WRECK.lo.x - OUT)).abs() < 1e-4 && asked.get() == 0, "{} {}", e.feet, asked.get());
        // (dry only at the hull's spots, under the wreck's doors: taken before the water beyond them)
        let dry_hull = |at: Vec2, _: Vec3| ((at.x - 47.6).abs() <= HI.x + OUT + 0.01).then_some(16.9);
        let e = v.exit_wrecked_dry_or_wet(p, &[], dry_hull, |_: Vec2, _: Vec3| { asked.set(asked.get() + 1); Some(16.9) }).expect("the hull's dry spot");
        assert!(e.feet.x + BODY_RADIUS > 47.6 + WRECK.lo.x && asked.get() == 0, "{} {}", e.feet, asked.get());
        // (the passenger's side's water, the driver's blocked: past the wreck's other door)
        let e = v.exit_wrecked_dry_or_wet(p, &[], none, |at: Vec2, _: Vec3| (at.x > 47.6).then_some(16.9)).expect("the other side's water");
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
        let e = v.exit_avoiding(p, v.hull, &on_it, |_, _| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [7, 0]));
        assert!((e.feet.z - (-31.5 - 0.42 + 2.0 * ALONG)).abs() < 1e-4, "{}", e.feet);
        // (no one there: the first spot)
        assert_eq!(v.exit_avoiding(p, v.hull, &[], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (a character 1 m off the spot, or on the floor above it, is no crowd)
        assert_eq!(v.exit_avoiding(p, v.hull, &[hips_at(first.x, 16.9, first.z + 1.0)], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        assert_eq!(v.exit_avoiding(p, v.hull, &[hips_at(first.x, 16.9 + 4.0, first.z)], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (every spot the ground gives crowded: the first of them, as `exit` has it; and none at all is still none)
        let all = [hips_at(first.x, 16.9, first.z), hips_at(first.x, 16.9, first.z + 1.2), hips_at(first.x, 16.9, first.z - 1.2),
                   hips_at(first.x - 0.5, 16.9, first.z), hips_at(first.x - 0.5, 16.9, first.z + 1.2), hips_at(first.x - 0.5, 16.9, first.z - 1.2)];
        let only_driver = |at: Vec2, _: Vec3| (at.x < 47.6).then_some(16.9);
        let e = v.exit_avoiding(p, v.hull, &all, only_driver).expect("the crowded first spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!(v.exit_avoiding(p, v.hull, &all, |_, _| None).is_none());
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
}
