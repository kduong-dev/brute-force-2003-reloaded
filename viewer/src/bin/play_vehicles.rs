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
//! `leave_map`, `Session`, `control`, `place_view`, `decide`); docs/play/vehicles.md has the checks.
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
//!    nor one with no ground at either door to come out on (`Vehicle::exit`: nobody gets in who can't
//!    get out; `enter` refuses it too, the hook's way in).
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
//!    menu or, on a tap, a hand-over); a hand-over to a squad member ends the ride (`End::Body`), the
//!    character left behind drawn again (play.rs `squad_control`).
//!  - **The view** (`place_view`): a placeholder chase camera on the hummer (`camera::follow_object`,
//!    the turret's camera): its pivot `PIVOT_UP` over the hummer's origin, `DISTANCE` behind it along
//!    the view's turn, at first looking along the hummer's front and `PITCH` down. The right stick and
//!    the mouse swing it round the hummer (`swung`), and it turns with the hummer as it is driven; the left stick, the
//!    triggers and WASD drive (play_driving.rs, Vehicles 3, #555). Its
//!    field of view is the follow camera's, the sounds are heard from it (`listener`), and none of the
//!    body's screen effects show (play_dof.rs), as for a turret. The camera is the view's alone while the
//!    body is parked (play.rs `follow_camera` leaves it as `place_view` left it, one frame behind), so what
//!    reads the view in the Update chain reads the ride's: the reticle's centre ray and the Squad Command
//!    menu's Move To cursor (play_squad_menu.rs `find_point`). The HUD stays (the demo's choice: the
//!    turret's goes with its footage, and a hummer has none; the body can be hurt aboard, and the squad
//!    menu is how orders are given): the bars, the radar, the squad's portraits, whatever they read of the
//!    body (the radar turns with the body's own view, not this one: a placeholder), but not the crosshair
//!    (the body's gun is off while it is parked, so it has nothing to aim: play_hud.rs), with one line
//!    more, the "[A] to get out." (`hud_line`), a HUD root like the hint lines' so the letterbox fades it.
//!  - **Leaving** (`control`, `Vehicle::exit`): A, VB_JUMP 36 (the turret's button), on its press, and not
//!    while a cutscene has the world (`script::in_cutscene`); the "[A] to get out." line (`hud_line`) says
//!    so. The body is set down beside the driver's door on
//!    clear ground facing out: the driver's side is the hummer's local -x, the left (a guess: left-hand
//!    drive, the model has no seat), the doors being the `fv_door` geosets' centre along its length
//!    (`door_z`); the spots are `SPOTS`, nearest the door first (0.7 m beyond the hull's side, then
//!    1.2 m; along it 0, then 0.6 m either way, then 1.2), each tried with `Arena::clear` for a body
//!    on a floor level with the hummer's, no liquid, and nothing but the hummer's own collision
//!    between the door and the spot (`ground_at`). A spot another character stands on (within `CROWD`)
//!    is passed over while any other has ground (`Vehicle::exit_among`), so play.rs `collide` doesn't
//!    shove the leaver off it. A side with no such spot hands the body to the
//!    other side; with none on either the press is refused (logged) and the ride goes on (a ride the
//!    prompt or the hook started had an exit at its start, as neither enters a hummer without one; one
//!    since moved or walled in may have lost it). The body's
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
//! is up, each ride's start (the vehicle, the body and where it parks, the view) and end (how, where
//! the body comes out, what was tried), and each refusal. BF_TEST_GOTO, BF_TEST_USE (the prompt's hold),
//! BF_TEST_VB=36,<s> (A), BF_TEST_RSTICK and BF_TEST_MOUSE (the camera's swing: `Pad::look`, play_turret_gun.rs,
//! reads the right stick and the mouse, not BF_TEST_LSTICK) and BF_TEST_MOVE_OBJECT (to put a hummer beside
//! a wall or another hummer, play_moving.rs) drive the rest.

use std::sync::Mutex;

use super::briefing::FontAtlas;
use super::triggers::hints::{self, Cell};
use super::turret_gun::Pad;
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
/// The view's pivot over the hummer's origin (m): **the demo's own**, about the middle of the cab
/// (the collision's hull is 2.27 m tall at its highest and 0.01 above the origin: sdm_e10's `fv_hummer_0`, BF_VEHICLE_LOG's
/// "hull ... y 0.01..2.27"). A placeholder, the camera being Vehicles 4's.
const PIVOT_UP: f32 = 1.5;
/// The view's boom (m): **the demo's own**, far enough back to take the hummer's 5.9 m in with the
/// follow camera's field of view. A placeholder.
const DISTANCE: f32 = 9.0;
/// The view's pitch at the start (radians, up positive): **the demo's own**, looking about 17 degrees
/// down at the pivot from over and behind it.
const PITCH: f32 = -0.3;
/// How far down the swing can take the view (radians): **the demo's own**, a little short of looking
/// straight down at the hummer.
const PITCH_DOWN: f32 = -1.2;
/// How far up the swing can take the view (radians, up positive): **the demo's own**, 3 degrees. The boom is 9 m and the pivot only
/// `PIVOT_UP` over the hummer's origin, so the eye is 1.5 - 9 sin(pitch) over the ground: 1.05 m at this limit, and under it from
/// about 9.6 degrees up, where the wall test pulls the boom in to a few metres and the hull fills the picture. The first build's
/// limit, 0.35 (20 degrees), did that at a full look-up (found when #554's first build was checked).
const PITCH_UP: f32 = 0.05;
/// How fast the right stick, cubed as the turret's is, swings the view (radians a second at a full push):
/// **the demo's own**.
const STICK_TURN: f32 = 2.0;
/// The view's near plane (m): `turret_camera`'s and the levels' follow cameras' 0.1.
const VIEW_NEAR: f32 = 0.1;
/// The turns from straight behind the hummer the view's start tries (radians), the likeliest first: **the demo's own**. The boom
/// is 9 m, and a hummer parked with a wall at its back (mp8's, 0.4 m of room) would start with the eye inside its hull, so `start_view` takes the
/// first of these with the most room the wall test leaves (a later one only if it has more than `ROOM_GAIN` over the best so far).
const START_TURNS: [f32; 8] = [0.0, std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4, std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2,
                               3.0 * std::f32::consts::FRAC_PI_4, -3.0 * std::f32::consts::FRAC_PI_4, std::f32::consts::PI];
/// How much more room (m) a turn must have than the best so far to take over from it (`start_view`): **the demo's own**, so that
/// the turn behind the hummer is kept unless another has a clear gain.
const ROOM_GAIN: f32 = 0.5;
/// VB_JUMP, the A button: the turret's leave (play_turret_control.rs `VB_JUMP`: `a-button vb="36"` mode 1, a press
/// edge, in common/game-options-en.xml), the demo's here too.
const VB_A: i64 = 36;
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
/// The "get out" line's words (the demo's own English), after the A glyph.
const GET_OUT: &str = "to get out.";
/// The HUD's 640 x 480 unit screen and the line's place: play_turret_hud.rs's.
const SCREEN: Vec2 = Vec2::new(640.0, 480.0);

/// Who the parked body is while a ride runs (a session that has not left yet): the `Player::who` of the character the player was
/// when it got in; None while none runs. By who it is and not by "the controlled one": a hand-over's new character, which the Update
/// chain meets a frame before `control` ends the ride, is not the parked body, so it is neither hidden nor cut off from its
/// pad for that frame. Read where the body's controls are cut (play_script.rs `blocks_input`, as for a turret), by the camera
/// (play.rs `follow_camera`), the sight list, the turrets' AI pick (play_turret_ai.rs), the crosshair (play_hud.rs) and the
/// depth of field (play_dof.rs). Set by `enter`, cleared by `leave` and by `leave_map`.
static PARKED: Mutex<Option<Who>> = Mutex::new(None);

/// Whether `p` is the body parked in a vehicle (see PARKED).
pub fn parks(p: &Player) -> bool {
    PARKED.lock().is_ok_and(|w| *w == Some(p.who()))
}

/// Whether the parked body `p` is kept out of the picture: it is hidden (the ride's camera has nothing to show it for) except
/// while a cutscene's camera is the picture (`cutscene_camera`: `Cutscenes::camera_shown`), where the body stands where it was
/// left, as everyone else does. The demo's own choice.
pub fn hidden(p: &Player, cutscene_camera: bool) -> bool {
    parks(p) && !cutscene_camera
}

/// The parked body set (`enter`) or cleared (a ride's end, `leave_map`).
fn set_parked(who: Option<Who>) {
    if let Ok(mut w) = PARKED.lock() {
        *w = who;
    }
}

/// The sound system's listener while the player is in a vehicle: the view's eye as `place_view` last placed
/// it, as a turret's (play_turret_control.rs `LISTENER`: FUN_00178c10 gives a camera whose target isn't a
/// character its own transform). None while no ride runs or before its view is placed.
static LISTENER: Mutex<Option<Vec3>> = Mutex::new(None);

/// Where the sound system hears from while the player is in a vehicle (see LISTENER): play.rs `play_sounds`,
/// play_sound_triggers.rs `listener` and play_effects.rs's blast sounds take it over the body's place.
pub fn listener() -> Option<Vec3> {
    LISTENER.lock().ok().and_then(|l| *l)
}

/// The listener set (`place_view`) or cleared (a ride's end, `leave_map`).
fn set_listener(at: Option<Vec3>) {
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
    set_listener(None);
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
    fn of(points: impl IntoIterator<Item = Vec3>) -> Option<Hull> {
        points.into_iter().fold(None, |h: Option<Hull>, p| {
            Some(h.map_or(Hull { lo: p, hi: p }, |h| Hull { lo: h.lo.min(p), hi: h.hi.max(p) }))
        })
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
/// faces away from it: **the demo's own**), the side it is on and how many spots were tried on each side before it (`tried`, the
/// driver's first).
#[derive(Clone, Copy, Debug)]
pub(super) struct Exit {
    pub feet: Vec3,
    pub yaw: f32,
    pub look: f32,
    pub side: Side,
    pub tried: [usize; 2],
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
    /// the doors' centre along the hummer (local z, m): the `fv_door` geosets' (the model measures -0.42 on the
    /// real one, a little ahead of its middle)
    pub door_z: f32,
    /// its four wheels as its model draws them, from its `fv_tire`, `fv_wheel` and axle geosets (play_driving.rs `Rig::of`,
    /// #555): what it is driven on; None for a model without a tyre in each quarter (it isn't driven)
    pub rig: Option<super::driving::Rig>,
}

/// The facing that has a character look along horizontal heading `h` (the player's `yaw`: heading (-sin yaw, -cos yaw)).
fn heading_yaw(h: Vec3) -> f32 {
    (-h.x).atan2(-h.z)
}

/// The turn the view starts at for hummer `v` where it is now, and the room the wall test leaves it (m, of `DISTANCE`): straight behind
/// it (looking along its front) when that has the room, else the turn of `START_TURNS` with the most (`ROOM_GAIN`). **The demo's own**:
/// the game's follow camera has no wall test on its cut frame (0x70339-0x70345), and this camera's boom is far longer than a turret's.
fn start_view(v: &Vehicle) -> (f32, f32) {
    let place = v.place();
    let pivot = place.w_axis.truncate() + Vec3::Y * PIVOT_UP;
    let front = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    let mut best = (front, f32::MIN);
    for turn in START_TURNS {
        let yaw = super::turrets::wrap(front + turn);
        let back = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(PITCH) * Vec3::Z;
        let room = camera::wall_room(pivot, back, DISTANCE, Some(v.object));
        if room > best.1 + ROOM_GAIN {
            best = (yaw, room);
        }
    }
    best
}

impl Vehicle {
    /// The hummer a level's placement `o` (the `object`th object) is: the hull of its collision (its drawn model's where
    /// it has none), its doors' centre from the `fv_door` geosets (the hull's middle without them) and its wheels from the
    /// `fv_tire`, `fv_wheel` and axle ones (`Rig::of`). None for a placement whose model can't be loaded.
    fn of(object: usize, o: &Placement, game: &Game) -> Option<Vehicle> {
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
        let hull = Hull::of(solid).or_else(|| Hull::of(body.iter().chain(&doors).chain(&tyres).chain(&rims).chain(&axles).copied()))?;
        let door_z = Hull::of(doors).map_or((hull.lo.z + hull.hi.z) * 0.5, |d| (d.lo.z + d.hi.z) * 0.5);
        let rig = super::driving::Rig::of(&tyres, &rims, &axles);
        Some(Vehicle { name: o.name, object, rest: o.transform, hull, door_z, rig })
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
    /// world's floor (`fallen`).
    pub fn usable(&self) -> bool {
        !self.fallen() && world::arena().is_some_and(|a| a.breakable(self.object).is_none_or(|b| !a.is_dead(b) && !a.is_broken(b) && !a.is_gone(b)))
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

    /// The spots the body can come out on for `side`, in the order they are tried (`SPOTS`): each the spot's place on the ground in
    /// the world (the hummer's height) and the door's point on the hull beside it (at `DOOR_UP`), for the line between them.
    fn spots(&self, place: Mat4, side: Side) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let face = if side == Side::Driver { self.hull.lo.x } else { self.hull.hi.x };
        SPOTS.iter().map(move |&(out, along)| {
            let z = self.door_z + along;
            (place.transform_point3(Vec3::new(face + side.sign() * out, 0.0, z)), place.transform_point3(Vec3::new(face, self.hull.lo.y + DOOR_UP, z)))
        })
    }

    /// Where the body comes out at `place`: the driver's side first, then the passenger's, each side's spots nearest the door first,
    /// the first one `ground` accepts (it is given the spot's place across the ground, as (x, z), and the door's point beside it,
    /// and gives the floor's height there if the body can stand on it). None when neither side has one.
    pub fn exit_with(&self, place: Mat4, mut ground: impl FnMut(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        let mut tried = [0usize; 2];
        for (n, side) in [Side::Driver, Side::Passenger].into_iter().enumerate() {
            for (spot, door) in self.spots(place, side) {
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

    /// `exit_with` on the arena (`ground_at`), the hummer where it is now: whether anyone can get out of it, for the prompt (it is
    /// offered only where this is Some) and the ride's start.
    pub fn exit(&self) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_with(place, |at, door| ground_at(&a, self.object as u32, place.w_axis.y, at, door))
    }

    /// `exit`, passing over the spots another character stands on (`crowded`): `others` are the hips (`Player::position`) of the
    /// characters in the world but the one coming out. Where every spot the ground accepts is crowded the first of them is taken,
    /// as `exit` gives it (a crowd never refuses the press: `collide` pushes the leaver clear). The spot the body comes out on.
    pub fn exit_among(&self, others: &[Vec3]) -> Option<Exit> {
        let a = world::arena()?;
        let place = self.place();
        self.exit_avoiding(place, others, |at, door| ground_at(&a, self.object as u32, place.w_axis.y, at, door))
    }

    /// `exit_among` with the ground given as `exit_with` takes it: the first spot `ground` accepts that no one of `others` is on, else
    /// the first it accepts.
    fn exit_avoiding(&self, place: Mat4, others: &[Vec3], ground: impl Fn(Vec2, Vec3) -> Option<f32>) -> Option<Exit> {
        self.exit_with(place, |at, door| ground(at, door).filter(|&y| !crowded(others, at, y))).or_else(|| self.exit_with(place, &ground))
    }

    /// What each side's exit is on the arena as it is (the driver's first), for the log: the first spot `ground_at` accepts on
    /// each side (its feet), None for a side with none.
    fn survey(&self) -> [Option<Vec3>; 2] {
        let (Some(a), place) = (world::arena(), self.place()) else { return [None; 2] };
        [Side::Driver, Side::Passenger].map(|side| {
            self.spots(place, side).find_map(|(spot, door)| ground_at(&a, self.object as u32, place.w_axis.y, Vec2::new(spot.x, spot.z), door).map(|y| Vec3::new(spot.x, y, spot.z)))
        })
    }
}

/// The floor the body can be set down on at `at` (across the ground), for a hummer standing at height `ref_y` with the
/// door at `door`: the floor within `LEVEL_WITH` of the hummer's height and flatter than `FLAT_ENOUGH`, no liquid over it,
/// `Arena::clear` for a body standing on it (the player's: its radius, height and step), and nothing but the hummer's own
/// collision (`object`) between the door and the body's chest there. Its height; None where any of it fails.
fn ground_at(a: &world::Arena, object: u32, ref_y: f32, at: Vec2, door: Vec3) -> Option<f32> {
    let (g, n) = a.floor_below(at.x, at.y, ref_y + LEVEL_WITH, world::Body::Player)?;
    if (g - ref_y).abs() > LEVEL_WITH || n.y < FLAT_ENOUGH || a.liquid_at(at.x, at.y, g).is_some() {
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
/// once the arena is up (`control`).
pub(super) fn of_level(level: &Level, game: &Game) -> Vec<Vehicle> {
    level.objects.iter().enumerate().filter(|(_, o)| o.kind == HUMMER).filter_map(|(i, o)| Vehicle::of(i, o, game)).collect()
}

/// A hummer's name for the logs (play_driving.rs's too): `fv_hummer_<n>` where the placement's name is one of the editor's (the
/// level names them by the hash of that text), else `h_` and its hash.
pub(super) fn name_of(name: u32) -> String {
    (0..64).map(|n| format!("fv_hummer_{n}")).find(|t| bf_viewer::bf::hash::h(t) == name).unwrap_or_else(|| format!("h_{name:08x}"))
}

/// The player's ride in a hummer (`VehicleControl`): the vehicle, the body parked, the view and the HUD line.
pub(super) struct Session {
    /// the hummer it is in (a copy: where it is now is `Vehicle::place`)
    pub vehicle: Vehicle,
    /// the body left parked, by its root: a hand-over's new controlled character isn't it (`End::Body`)
    body: Option<Entity>,
    /// where the body's feet are parked: where they were when it got in, then where `ride_along` last put them (the log's)
    parked: Vec3,
    /// where the body rides along beside the hummer while it moves (`ride_along`, #555), in the hummer's frame: where its feet were
    /// when it got in, or the door's spot (`Vehicle::exit`) for a body the hook put in from out of the prompt's reach
    beside: Vec3,
    /// the body's facing from the hummer's heading (radians) when it got in, which it keeps as it rides along (`ride_along`)
    turn: f32,
    /// the hummer's place when the body was last put beside it (`ride_along`): where it was at the start
    carried: Mat4,
    /// the view: a follow camera on the hummer (`place_view`), a new one cut on its first frame
    view: camera::Rig,
    /// the view's turn (radians, the player's yaw convention: heading (-sin, -cos), and pitch up positive), which the
    /// swing moves
    yaw: f32,
    pitch: f32,
    /// the hummer's heading (the same convention) when the view last turned with it (`place_view`: the view turns with the
    /// hummer as it is driven, #555)
    heading: f32,
    /// the sim time it started (the log)
    since: f32,
    /// the view has been placed (the log's first line)
    placed: bool,
    /// it has been left this frame: `control` drops it next frame, when the camera is the body's again (this frame's picture is
    /// what the camera was left as: `place_view` writes nothing now, so a turret's first view or a hand-over's new character's, written
    /// earlier in the frame, is not overwritten by the ride's)
    ending: bool,
    /// what ended it, once `ending` (`leave`): the sound's door clunk is for the player's own leave (play_vehicle_sound.rs, #639)
    pub end: Option<End>,
    /// the HUD line's root, once made (`hud_line`)
    line: Option<Entity>,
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
}

impl Hooks {
    /// The hooks from the environment.
    fn from_env() -> Hooks {
        Hooks {
            enters: parse_enters(&std::env::var("BF_TEST_VEHICLE_ENTER").unwrap_or_default()),
            leaves: parse_leaves(&std::env::var("BF_TEST_VEHICLE_LEAVE").unwrap_or_default()),
            log: std::env::var("BF_VEHICLE_LOG").is_ok(),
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
/// docs/testtools/captures.md); nothing runs here until a hummer is entered, bar the hooks' reads.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct VehicleUpdate;

/// The ride's systems: the take-over and its ends (`control`), the view (`place_view`) and the "get out" line (`hud_line`), in that
/// order. Added after `cash_display::plugin` (its schedule is the one this goes after).
pub fn plugin(app: &mut App) {
    app.init_schedule(VehicleUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(cash_display::CashUpdate, VehicleUpdate);
    app.init_resource::<VehicleControl>()
        .add_systems(VehicleUpdate, (control, place_view, hud_line).chain().run_if(in_state(AppState::Playing)));
}

/// What ends a ride, in the order the checks come, for the log (and for the sound: only `Button`, the player's own leave,
/// shuts a door, play_vehicle_sound.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum End {
    /// the controlled character isn't the body any more (a hand-over to a squad member)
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

/// The hips of every other character in the world (`Vehicle::exit_among`'s `others`): the squad's and the map's, those out of the
/// world or dead left out, as play.rs `collide` leaves them out.
fn crowd(squad: &Squad) -> Vec<Vec3> {
    squad.0.iter().filter(|m| !m.absent && !m.dead).map(|m| m.position).collect()
}

/// The ride's frame: its end first (a ride left last frame finishes now), then the take-overs asked (the prompt's hold, the hook), the
/// body's controls off while a ride runs (`parks`). No press is read under a pause (the buttons' frame is none then), so nothing ends a
/// ride while the game's clock is stopped, and none under a cutscene (the cutscene bit is the body's other controls' gate: A is one).
#[allow(clippy::too_many_arguments)]
pub(super) fn control(mut ctl: ResMut<VehicleControl>, tr: Option<Res<triggers::Triggers>>, mut player: ResMut<Player>, squad: Res<Squad>,
           cutscenes: Res<script::Cutscenes>, mut usables: Option<ResMut<super::usables::Usables>>, mut vis: Query<&mut Visibility>,
           mut noted: Local<Option<u32>>) {
    let now = player.sim_time;
    let body = player.loaded.as_ref().map(|l| l.root);
    let cutscene = script::in_cutscene();
    let a_down = tr.as_ref().is_some_and(|t| t.button(VB_A));
    let hooks = ctl.hooks.get_or_insert_with(Hooks::from_env);
    let log = hooks.log;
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
            println!("hummer {} (h_{:08x}, object {}) at {:.2}, facing yaw {:.1}: hull x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}, doors at z {:.2}; the driver's side's exit {}, the passenger's {}",
                     name_of(v.name), v.name, v.object, place.w_axis.truncate(), heading_yaw(place.transform_vector3(Vec3::NEG_Z)).to_degrees(),
                     v.hull.lo.x, v.hull.hi.x, v.hull.lo.y, v.hull.hi.y, v.hull.lo.z, v.hull.hi.z, v.door_z, side(d), side(p));
        }
    }
    // BF_VEHICLE_LOG: a hummer in the body's reach that the prompt leaves out for want of an exit (`Usable::in_front` asks `Vehicle::exit`), once as
    // it comes into reach and again if another does
    if log && ctl.session.is_none() {
        let stuck = usables.iter().flat_map(|u| u.vehicles())
            .find(|v| v.usable() && v.reach(v.place(), player.position, false).is_some() && v.exit().is_none()).map(|v| v.name);
        if stuck != *noted {
            if let Some(n) = stuck {
                println!("t {now:.2}: {} is in reach but the prompt leaves it out: no clear ground at either door to come out on", name_of(n));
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
        let frame = Frame {
            body_gone: body != s.body,
            gone: s.vehicle.gone(),
            taken: super::turret_control::connected(),
            body_dead: player.dead,
            wrecked: s.vehicle.wrecked(),
            leave: pressed || leave_due,
        };
        if let Some(why) = decide(frame) {
            let exit = matches!(why, End::Button | End::Wrecked).then(|| s.vehicle.exit_among(&crowd(&squad))).flatten();
            if why == End::Button && exit.is_none() {
                // (no door has ground to come out on: the press is refused and the ride goes on)
                if log {
                    println!("t {now:.2}: {}: A refused, no clear ground at either door (the driver's side {} spots tried, the passenger's {}): the player stays in",
                             name_of(s.vehicle.name), SPOTS.len(), SPOTS.len());
                }
            } else {
                leave(s, exit, &mut player, why, log);
            }
        }
    }
    // the take-overs asked for: the prompt's hold, then the hook's
    let rides: Vec<u32> = usables.as_mut().map(|u| u.take_rides()).unwrap_or_default();
    for name in rides {
        if let Some(v) = usables.as_ref().and_then(|u| u.vehicle(name)).cloned() {
            enter(&mut ctl, v, &mut player, body, "the use button", log);
        }
    }
    if let Some(wanted) = enter_due {
        let list: Vec<&Vehicle> = usables.as_ref().map(|u| u.vehicles().collect()).unwrap_or_default();
        let found = match wanted {
            Some(n) => list.iter().copied().find(|v| v.name == n),
            None => nearest(list.iter().copied(), player.position),
        };
        match found.cloned() {
            Some(v) => enter(&mut ctl, v, &mut player, body, "BF_TEST_VEHICLE_ENTER", log),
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
    // the body rides along with the hummer (#555)
    ride_along(s, &mut player);
    // the body's camera is an uncontrolled character's: cut every frame, so it is on its full boom when the player comes back to it
    player.rig.cut = true;
    // the body isn't drawn from the ride's first frame (`follow_camera` keeps it hidden after: play.rs), not a frame late, unless a
    // cutscene's camera is the picture (`hidden`: `follow_camera` has drawn it already)
    if hidden(&player, cutscenes.camera_shown(now)) {
        if let Some(Ok(mut v)) = s.body.map(|b| vis.get_mut(b)) {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
        }
    }
}

/// The player gets into hummer `v`: refused (logged) when a ride runs already, the body is dead, not in the world, or its controls are
/// off (a cutscene, a script's hold, a turret), or the hummer is destroyed, gone, still rolling (#555) or has no ground at either door
/// to come out on.
/// Otherwise the body is parked where it stands (hidden and still: `blocks_input`, `follow_camera`, `sight_list` and the rest read
/// `parks`), the scope left, the use button's hold cleared, and the view started behind the hummer looking along its front.
fn enter(ctl: &mut VehicleControl, v: Vehicle, player: &mut Player, body: Option<Entity>, how: &str, log: bool) {
    let now = player.sim_time;
    let why = if ctl.session.is_some() { Some("a ride runs already") }
        else if player.dead { Some("the body is dead") }
        else if player.loaded.is_none() || player.absent { Some("the body isn't in the world") }
        else if script::blocks_input(player) { Some("the body's controls are off") }
        else if player.special.is_some() { Some("the body is using something") }
        else if !v.usable() { Some("the hummer is destroyed or gone") }
        else if v.rolling() { Some("the hummer is still rolling") }
        else if v.exit().is_none() { Some("no clear ground at either door to come out on") }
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
    let (yaw, room) = start_view(&v);
    if log {
        println!("t {now:.2}: the player gets into {} (h_{:08x}) at {:.2} by {how}: the body ({}) parked at {parked:.2}, {:.2} m from the hull, hidden; health {:.1} of {:.1}, weapon {}; \
                  view yaw {:.1} (the hummer's front is {:.1}) pitch {:.1} degrees, {DISTANCE} m back from {PIVOT_UP} over it, the wall test leaves {room:.2} m", name_of(v.name), v.name,
                 place.w_axis.truncate(), unit_name(player), v.approach(place, player.position).1, player.health, player.max_health, player.weapon, yaw.to_degrees(),
                 heading_yaw(place.transform_vector3(Vec3::NEG_Z)).to_degrees(), PITCH.to_degrees());
    }
    let heading = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    // (where it rides along, #555: where it stood, if that is within the prompt's reach of the hull, else the door's spot)
    let near = v.approach(place, player.position).1 <= REACH;
    let beside = place.inverse().transform_point3(if near { parked } else { v.exit().map_or(parked, |e| e.feet) });
    ctl.session = Some(Session { vehicle: v, body, parked, beside, turn: player.yaw - heading, carried: place, view: camera::Rig::default(), yaw, pitch: PITCH,
                                 heading, since: now, placed: false, ending: false, end: None, line: None });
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
/// the others where it is. The session is kept one more frame (`Session::ending`) so the view is the hummer's until the camera cuts to the
/// body (the frame's camera is the one the last frame left: `place_view` doesn't write it again, and `follow_camera` has left it, the body
/// being parked when it ran); the parked body is cleared at once (`set_parked`), so that frame's input, drawing and sight are the body's.
fn leave(s: &mut Session, exit: Option<Exit>, player: &mut Player, why: End, log: bool) {
    let now = player.sim_time;
    if let Some(e) = exit {
        super::testtools::teleport(player, e.feet, e.yaw);
        // (the camera looks at the door, the body's yaw faces out: `Exit::look`)
        player.cam_yaw = e.look;
    }
    player.use_held = false;
    // (the body's camera cuts back with its wall test, as the first-person view's does (`cut_walled`): the game's own cut has none (0x70339-0x70345), and
    // the hummer's hull is where the boom would otherwise start from)
    camera::cut_walled(player);
    s.ending = true;
    s.end = Some(why);
    set_parked(None);
    if log {
        let how = match why {
            End::Body => "the controlled character is another".to_string(),
            End::Gone => "the hummer has left the world".to_string(),
            End::Taken => "a turret was taken over".to_string(),
            End::Dead => "the body is dead".to_string(),
            End::Wrecked => "the hummer was destroyed".to_string(),
            End::Button => "A".to_string(),
        };
        let spot = exit.map_or(format!("the body stays where it is parked, at {:.2}", s.parked), |e| {
            format!("the body comes out on the {} side at {:.2} facing {:.1} degrees ({} spots tried on the driver's side, {} on the passenger's), from {:.2}",
                    e.side.name(), e.feet, e.yaw.to_degrees(), e.tried[0], e.tried[1], s.parked)
        });
        println!("t {now:.2}: the player leaves {} (h_{:08x}) after {:.2} s: {how}; {spot}; health {:.1} of {:.1}, weapon {}", name_of(s.vehicle.name), s.vehicle.name,
                 now - s.since, player.health, player.max_health, player.weapon);
    }
}

/// The view's turn after a frame of `dt` s: the right stick `stick` (as the pad reads it, `Pad::look`: right and down positive, so
/// up is negative) cubed as the turret's sticks are and the mouse's move `mouse` in pixels (`mouse_turn` radians a pixel, play.rs
/// `read_input`'s), `sign` the aim-invert setting's (`AimInvert::sign`). Right turns the view right (the yaw down, as `cam_yaw -= look.x`),
/// up looks up (the pitch up, standard aiming); the pitch is held to `PITCH_DOWN`..`PITCH_UP`. The new yaw and pitch.
fn swung(yaw: f32, pitch: f32, stick: Vec2, mouse: Vec2, dt: f32, mouse_turn: f32, sign: f32) -> (f32, f32) {
    let (x, y) = (stick.x.powi(3), stick.y.powi(3));
    let yaw = super::turrets::wrap(yaw - x * STICK_TURN * dt - mouse.x * mouse_turn);
    let pitch = (pitch - y * sign * STICK_TURN * dt - mouse.y * mouse_turn * sign).clamp(PITCH_DOWN, PITCH_UP);
    (yaw, pitch)
}

/// The ride's view, after the take-over and the characters' step: the swing from the sticks and the mouse (`swung`, not under a pause or a
/// cutscene), then the follow camera on the hummer (`camera::follow_object`, with its own object left out of the wall test): the pivot
/// `PIVOT_UP` over its origin, the turn the swing's, the boom `DISTANCE` straight back in it. It is the picture while a ride runs, in
/// place of the body's camera (play.rs `follow_camera`, which leaves the camera alone while the body is parked, so this is the only
/// writer, and what reads the camera in the next frame's Update chain reads this view); as the turret's is, not over a cutscene's camera, the
/// test tools' free camera or the editor's flight. Nothing on the frame the ride is left (`Session::ending`): the camera is what
/// the frame has made of it already (a turret's first view, a hand-over's new character's) or the last frame's. The field of view is the
/// follow camera's (`FOV_Y`). The sound system hears from it (`listener`). While the hummer is driven (play_driving.rs, #555)
/// the view's turn turns with it, by as much as its heading has turned since the last frame, so the swing is kept from its
/// front: a placeholder as the rest (Vehicles 4's camera); a hummer that doesn't turn leaves the view's turn alone.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn place_view(mut ctl: ResMut<VehicleControl>, time: Res<Time>, player: Res<Player>, mut pad: ResMut<Pad>, settings: Res<Settings>,
              (keys, buttons, motion, windows, pads): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>,
                                                       Query<&Window, With<PrimaryWindow>>, Query<&Gamepad>),
              mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
              cutscenes: Res<script::Cutscenes>, tools: Res<testtools::Tools>, editor: Res<editor::Editor>) {
    let Some(s) = ctl.session.as_mut().filter(|s| !s.ending) else { return };
    let dt = frame_dt(&time);
    if dt > 0.0 && !script::in_cutscene() {
        let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
        let (stick, mouse) = pad.look(player.sim_time, &keys, &buttons, &motion, captured, &pads);
        (s.yaw, s.pitch) = swung(s.yaw, s.pitch, stick, mouse, dt, settings.mouse_turn(), pause_menu::AimInvert(settings.aim_invert).sign());
    }
    let place = s.vehicle.place();
    let heading = heading_yaw(place.transform_vector3(Vec3::NEG_Z));
    let turned = super::turrets::wrap(heading - s.heading);
    if turned != 0.0 {
        s.yaw = super::turrets::wrap(s.yaw + turned);
        s.heading = heading;
    }
    let pivot = place.w_axis.truncate() + Vec3::Y * PIVOT_UP;
    let turn = Quat::from_rotation_y(s.yaw) * Quat::from_rotation_x(s.pitch);
    // (the first frame is a cut, which the game's follow camera gives no wall test (0x70339-0x70345): a turret's 2 m boom doesn't need one,
    // but this camera's 9 m boom came out inside the hangar's wall on sdm_e10 that frame, a flat grey slab over the lower picture. So
    // the cut's boom is the room the wall test leaves, as the first-person view's walled cut puts its own back (`cut_walled`); the
    // eased boom grows out to the full length from there)
    let first = !s.placed;
    let boom = if first { camera::wall_room(pivot, turn * Vec3::Z, DISTANCE, Some(s.vehicle.object)).clamp(0.0, DISTANCE) } else { DISTANCE };
    camera::follow_object(&mut s.view, pivot, turn, Vec3::Z * boom, dt, Some(s.vehicle.object));
    s.placed = true;
    let (at, turn) = (s.view.at, s.view.turn);
    set_listener(Some(at));
    if first && std::env::var("BF_VEHICLE_LOG").is_ok() {
        let (distance, wall) = s.view.boom();
        println!("t {:.2}: {} view (cut): eye {at:.3}, look {:.3}, pivot {pivot:.3}, boom {distance:.3} ({wall:?}), field of view {:.2} degrees (vertical)", player.sim_time,
                 name_of(s.vehicle.name), turn * Vec3::NEG_Z, FOV_Y.to_degrees());
    }
    if cutscenes.camera_shown(player.sim_time) || tools.freecam.is_some() || editor.flying() {
        return;
    }
    let Ok((mut tr, mut projection)) = cam.single_mut() else { return };
    *tr = Transform::from_translation(at).with_rotation(turn);
    if let Projection::Perspective(pp) = projection.as_mut() {
        if (pp.fov - FOV_Y).abs() > 1e-4 {
            pp.fov = FOV_Y;
        }
        if pp.near != VIEW_NEAR {
            pp.near = VIEW_NEAR;
        }
    }
}

/// The HUD line's root: what the ride's end removes.
#[derive(Component)]
struct VehicleHudRoot;

/// The "[A] to get out." line a ride shows (the demo's own, a placeholder HUD: the turret's controls line is the pattern, play_turret_hud.rs):
/// the A glyph and `GET_OUT` in the hint lines' own look (`hints::glyph_line`), centred over the safe area's bottom. Made at the ride's first frame,
/// removed when it ends. Its root is a `hud::HudRoot` as the hint lines' is, so it is part of the HUD: the letterbox fades it with the rest
/// (play_hud_fade.rs; A does nothing under a cutscene, and the line goes with the bars) and the map editor's edit mode hides it. It is
/// hidden while the Squad Command menu or its Move To cursor is up (`SquadMenu::up`): the cursor's own hint rows ("Look to select position,
/// accept, cancel") are at the same place at the bottom and the two overprinted each other, and the menu's buttons are its own then (the
/// cursor's A is let go before it reaches the game's buttons, so accepting a Move To doesn't also get out: play_squad_menu.rs `menu_input`).
#[allow(clippy::too_many_arguments)]
fn hud_line(mut commands: Commands, mut ctl: ResMut<VehicleControl>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
            mut cache: ResMut<hud::HudImages>, font: Option<Res<FontAtlas>>, menu: Res<super::squad_menu::SquadMenu>, hidden: Res<hud::HudHidden>,
            roots: Query<Entity, With<VehicleHudRoot>>, mut shown: Query<&mut Visibility, With<VehicleHudRoot>>) {
    let Some(s) = ctl.session.as_mut().filter(|s| !s.ending) else {
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    };
    if s.line.is_none() {
        let Some(font) = font else { return };
        let icons = hints::icon_atlas(&mut game.0, &mut images, &mut cache);
        let (cells, width) = hints::glyph_line(VB_A, GET_OUT, &game.0.strings);
        let top = (super::turret_hud::safe_bottom(game.0.hud_safe[1]) - super::turret_hud::LINE_HEIGHT).trunc();
        let x = ((SCREEN.x - width) * 0.5).trunc();
        let root = commands.spawn((hud::HudRoot, VehicleHudRoot, Name::new("vehicle HUD"), GlobalZIndex(super::turret_hud::HUD_Z),
                                   Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                          justify_content: JustifyContent::Center, ..default() })).id();
        let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(root))).id();
        spawn_cells(&mut commands, screen, cells, Vec2::new(x, top), icons.as_ref(), &font.0);
        s.line = Some(root);
    }
    for mut v in &mut shown {
        // (the editor's and a turret's hides of every `HudRoot` are written each frame in `Update`, and this system runs after them: it keeps them)
        let want = if menu.up() || hidden.editor || hidden.turret { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
}

/// A glyph line's cells as nodes under `parent` from `corner` (units on the 640 x 480 screen): the icon font's from `icons`
/// (`hints::icon_atlas`), the body font's from `font`, each as the line made it (the shadow's alpha is the cell's own).
fn spawn_cells(commands: &mut Commands, parent: Entity, cells: Vec<Cell>, corner: Vec2, icons: Option<&Handle<Image>>, font: &Handle<Image>) {
    for c in cells {
        let image = if c.icon { icons.cloned() } else { Some(font.clone()) };
        let Some(image) = image else { continue };
        let at = corner + c.at;
        let rect = if c.icon { hints::icon_rect(c.rect) } else { c.rect };
        commands.spawn((ImageNode { rect: Some(rect), color: c.colour, ..ImageNode::new(image) }, hud::at(at.x, at.y, c.size.x, c.size.y), ChildOf(parent)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hull of the real hummer's collision, as BF_VEHICLE_LOG measures it on sdm_e10's `fv_hummer_0` (the first hummer of the
    /// map): x -1.72..1.73, y 0.01..2.27, z -2.88..2.97. The tests' numbers come from it, so they agree with the log's.
    const LO: Vec3 = Vec3::new(-1.72, 0.01, -2.88);
    /// The far corner of the same hull (see `LO`).
    const HI: Vec3 = Vec3::new(1.73, 2.27, 2.97);

    /// A hummer as the real one measures (`LO`..`HI`, its doors' centre 0.42 m ahead of the middle: BF_VEHICLE_LOG's "doors at z -0.42"),
    /// placed at sdm_e10's `fv_hummer_0`.
    fn hummer() -> Vehicle {
        Vehicle { name: bf_viewer::bf::hash::h("fv_hummer_0"), object: 7, rest: Mat4::from_translation(Vec3::new(47.6, 16.9, -31.5)),
                  hull: Hull { lo: LO, hi: HI }, door_z: -0.42, rig: None }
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
        let e = v.exit_avoiding(p, &on_it, |_, _| Some(16.9)).expect("an exit");
        assert_eq!((e.side, e.tried), (Side::Driver, [7, 0]));
        assert!((e.feet.z - (-31.5 - 0.42 + 2.0 * ALONG)).abs() < 1e-4, "{}", e.feet);
        // (no one there: the first spot)
        assert_eq!(v.exit_avoiding(p, &[], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (a character 1 m off the spot, or on the floor above it, is no crowd)
        assert_eq!(v.exit_avoiding(p, &[hips_at(first.x, 16.9, first.z + 1.0)], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        assert_eq!(v.exit_avoiding(p, &[hips_at(first.x, 16.9 + 4.0, first.z)], |_, _| Some(16.9)).expect("an exit").tried, [1, 0]);
        // (every spot the ground gives crowded: the first of them, as `exit` has it; and none at all is still none)
        let all = [hips_at(first.x, 16.9, first.z), hips_at(first.x, 16.9, first.z + 1.2), hips_at(first.x, 16.9, first.z - 1.2),
                   hips_at(first.x - 0.5, 16.9, first.z), hips_at(first.x - 0.5, 16.9, first.z + 1.2), hips_at(first.x - 0.5, 16.9, first.z - 1.2)];
        let only_driver = |at: Vec2, _: Vec3| (at.x < 47.6).then_some(16.9);
        let e = v.exit_avoiding(p, &all, only_driver).expect("the crowded first spot");
        assert_eq!((e.side, e.tried), (Side::Driver, [1, 0]));
        assert!(v.exit_avoiding(p, &all, |_, _| None).is_none());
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

    /// The swing: the stick right turns the view right (the yaw down), up looks up; a mouse moved right turns it right and down looks
    /// down; the inverted setting turns the looks over; the pitch stops at its limits; the left of both is untouched by a zero push.
    #[test]
    fn the_sticks_and_the_mouse_swing_the_view() {
        let (y, p) = swung(0.0, PITCH, Vec2::new(1.0, 0.0), Vec2::ZERO, 0.1, 0.004, 1.0);
        assert!((y + STICK_TURN * 0.1).abs() < 1e-6 && p == PITCH, "{y} {p}");
        // (up is negative on the pad's y)
        let (y, p) = swung(0.0, PITCH, Vec2::new(0.0, -1.0), Vec2::ZERO, 0.1, 0.004, 1.0);
        assert!(y == 0.0 && (p - (PITCH + STICK_TURN * 0.1)).abs() < 1e-6, "{y} {p}");
        let (y, p) = swung(0.0, PITCH, Vec2::ZERO, Vec2::new(10.0, 10.0), 0.1, 0.004, 1.0);
        assert!((y + 0.04).abs() < 1e-6 && (p - (PITCH - 0.04)).abs() < 1e-6, "{y} {p}");
        // (inverted: the vertical look turns over, the turn doesn't)
        let (y, p) = swung(0.0, PITCH, Vec2::ZERO, Vec2::new(10.0, 10.0), 0.1, 0.004, -1.0);
        assert!((y + 0.04).abs() < 1e-6 && (p - (PITCH + 0.04)).abs() < 1e-6, "{y} {p}");
        // (a half push is an eighth: cubed)
        let (y, _) = swung(0.0, PITCH, Vec2::new(0.5, 0.0), Vec2::ZERO, 1.0, 0.004, 1.0);
        assert!((y + STICK_TURN * 0.125).abs() < 1e-6, "{y}");
        // (the limits)
        assert_eq!(swung(0.0, 0.0, Vec2::new(0.0, 1.0), Vec2::ZERO, 10.0, 0.004, 1.0).1, PITCH_DOWN);
        assert_eq!(swung(0.0, 0.0, Vec2::new(0.0, -1.0), Vec2::ZERO, 10.0, 0.004, 1.0).1, PITCH_UP);
        assert_eq!(swung(0.5, PITCH, Vec2::ZERO, Vec2::ZERO, 0.1, 0.004, 1.0), (0.5, PITCH));
    }

    /// A hummer is found by the log's name: the editor's `fv_hummer_<n>`, else its hash.
    #[test]
    fn a_hummer_is_named_for_the_log() {
        assert_eq!(name_of(0xe48c_8f5d), "fv_hummer_0");
        assert_eq!(name_of(0x1234_5678), "h_12345678");
    }
}
