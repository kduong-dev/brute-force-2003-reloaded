//! Vehicles 4 (#556, under the vehicles epic #552): the view while the player is in a hummer, and its hand-over from the body's
//! follow camera as a ride starts and back to it as the ride ends. The ride itself (getting in and out, the body parked, the
//! ends) is play_vehicles.rs's (Vehicles 2, #554), the driving play_driving.rs's (Vehicles 3, #555) and the HUD in a vehicle
//! play_vehicle_hud.rs's.
//!
//! **What the real game does: nothing like it.** The game has no vehicle and no vehicle camera (todo/vehicles-research/leads.md
//! §2.4). A game object's own answer to the follow camera (its vtable +0x12c, 0x15b260) is a camera on its origin: the origin as
//! the pivot, its frame as the aim, the boom (0, 0, 1) and zoom 1.0, nothing to build a chase on. So this view is **the demo's
//! own**, in the house style: the follow camera's rig (play_camera.rs `follow_chase`, from FUN_000702a0: the leashed pivot,
//! FUN_00073710, and the dead zone on its height, FUN_00073970; the wedge's wall test, FUN_000718f0; the distance's ease,
//! FUN_00070090), its field of view (play.rs `FOV_Y`) and near plane, and the turret view's take-over and hand-back
//! (play_turret_control.rs). **Every number here is invented** and says so; docs/play/vehicles.md lists them.
//!
//!  - **Where it hangs** (`pivot_of`): over the middle of the hummer's box, `OVER_ROOF` over the highest corner of the box round its
//!    collision and its drawn model (`guard_box`) as the hummer stands now, tilted or not. There it is outside the hull, so the eye,
//!    on a boom that goes back and up from it, is outside it too however far the wall test pulls the boom in. #554's placeholder
//!    hung it 1.5 m over the origin, inside the cab: the wall test, which leaves the hummer's own collision out, pulled the boom in
//!    to its 0.4 m floor whenever its wedge met anything else, and the eye was then inside the hull. What it met on mp8 was the fuel
//!    cans standing in `fv_hummer_0`'s bed (objects 304 and 305: BF_CAMERA_LOG=2's "the wedge meets" lines, 1.7-1.9 m over the
//!    ground 2 m behind the origin, through the hard turn of the PO's report; main's frames 25 to 28 show the hull's insides), so
//!    the wall test now leaves out what stands inside the hull as well (`own_objects`, the objects play_driving.rs's body leaves
//!    out of its contacts).
//!  - **Under a ceiling** (`hang_under`): the ceiling over the pivot is found straight up from the collision's top as the hummer
//!    stands, tilted or not (`top_over`: its drawn top, the antenna's, can be through a roof the collision is under), up to
//!    `HEADROOM` over the pivot, and the pivot hangs `CEILING_ROOM` under it, or halfway down to the collision's top when the room is
//!    less: the wanted pivot and the one the rig's leash and dead zone leave, which is held there at once
//!    (`camera::ChaseRules::ceiling`; their lag left it in the roof of mp8's sheds for up to half a second). Something nearer the
//!    collision's top than `SIGHT_ROOM` is one the hummer is jammed into, and the view stays over it. Where the ceiling has left the
//!    view no room over the middle for `DWELL` (`ROOM_MIN`: a hummer jammed under a roof or half through a wall) and its tail has
//!    the room, the view cuts to hang over the tail (`pivot_of`) until the middle has the room again (`Over`).
//!  - **The boom ducks under it** (`duck_for`): the chase's pitch is raised so the wall test's wedge runs under the ceiling out to
//!    the boom's end, eased in (`DUCK_IN`) and out (`DUCK_OUT`, only once the higher boom has as much room as the ducked one: a boom
//!    still under a roof the hummer has driven out of stays under it). The rising boom met the underside of sdm_e10's dropship
//!    0.4 m over the pivot and the wall test pulled the eye in to 1.25 m over the roof (the review's r2_e10a, t 3.2 to 4.6); under
//!    it the eye goes back low behind the hummer instead.
//!  - **The boom** `DISTANCE` straight back in the view's turn, the turn the chase's heading and `PITCH` down (looking at the pivot:
//!    the hummer sits under the middle of the picture, the way ahead over it). The wall test is the follow camera's wedge with finer
//!    steps (`STEPS`, eighths of the boom, where the game's goes 0.75, 0.5 then the floor) and the game's 0.4 m floor; a pull-in is
//!    the game's ease, held so the eye is never past what the sight line from the pivot leaves (`sight_room`), and the way out eased
//!    (`camera::follow_chase`).
//!  - **The heading lags** (`lag_share`): the view's heading follows the hummer's by a first-order lag of `LAG` s, so a turn is
//!    seen from outside it (12 to 14 degrees behind at full lock's 40 degrees a second); the pitch follows `SLOPE_FOLLOW` of the
//!    hummer's slope along its front with the same lag, so a slope down lifts the eye off the ground behind it. Reversing, the
//!    view stays behind the hummer's front.
//!  - **The look-around**: the right stick (cubed, `STICK_TURN` at a full push) and the mouse swing the view off the chase's turn,
//!    all the way round and from `PITCH_DOWN` to `PITCH_UP`; `LOOK_HOLD` s after they are let go the swing springs back
//!    (`LOOK_RETURN`, at most `LOOK_RETURN_RATE`). Not while the Squad Command menu or its Move To cursor is up: the cursor is on the
//!    view's centre ray (play_squad_menu.rs `find_point`), so the view stays where the player swung it until the menu goes.
//!  - **Never in the hull** (`out_of_hull`): an eye the wall test left at its floor is kept in the pivot's sight (`in_sight`: the
//!    floor is where the game's camera goes whatever stands there); then an eye inside the hull's box grown by `GUARD` is put out
//!    through its nearest face (not its floor) that leaves it in the pivot's sight and under the ceiling, whatever put it there: the
//!    blends below, a pivot held under a ceiling, a hummer on its side. Where no face will do and the eye isn't clear of the
//!    collision (`clear_of`), the chase holds its last clear eye while the hull hasn't reached it, the pivot sees it and it is no
//!    further from the pivot than the boom (`hold`: a hummer jammed under a roof at both ends); else the eye stays squeezed where
//!    the guard left it.
//!  - **The hand-over**: the ride's first frame starts from the view the body's camera left and blends into the chase's over
//!    `BLEND_IN` s; leaving it with the body set down beside the hummer (A, or a wreck with a door to come out of: `Session::to_body`)
//!    blends from the ride's last view back into the body's follow camera over `BLEND_OUT` s (`blend_back`, which play.rs
//!    `follow_camera` applies to what it writes). Each blend is a smooth step from the one place to the other with the turn
//!    slerped, kept in sight of the pivot of the view it blends into (`in_sight`: the straight way between two views can pass
//!    through a fence or a post neither stands behind) and guarded. A start more than `BLEND_REACH` from the view it blends into,
//!    or out of that view's pivot's sight, cuts instead (BF_TEST_VEHICLE_ENTER into a hummer across the map's fences); the
//!    hand-back stops if another character is controlled or the body's view jumps (`camera::CUT_DISTANCE`) before it is done.
//!
//! The view is the picture while a ride runs (play.rs `follow_camera` leaves the camera alone while the body is parked), not over
//! a cutscene's camera, the test tools' free camera or the editor's flight; the sound system hears from its eye
//! (`vehicles::listener`).
//!
//! Test hooks: BF_CAMERA_LOG (any value) logs the view every `LOG_EVERY` s while a ride runs (`log_line`: the hummer, the chase's
//! heading and its lag, the look-around, the pivot, the eye, the boom, the eye in the hummer's frame, the guard's push and the
//! blend) and each hand-back's blend; =2 also the triangles the wedge meets (play_camera.rs). BF_TEST_VEHICLE_ENTER,
//! BF_TEST_VEHICLE_LEAVE (play_vehicles.rs), BF_TEST_DRIVE (play_driving.rs), BF_TEST_RSTICK and BF_TEST_MOUSE (the look-around:
//! `Pad::look`, play_turret_gun.rs) drive it; BF_VEHICLE_LOG logs the ride's first view.

use std::sync::Mutex;

use super::turret_gun::Pad;
use super::vehicles::{Hull, Vehicle, VehicleControl};
use super::*;

/// How far over the highest corner of the hummer's box the view's pivot is (m): **invented**. Enough that the eye, on a boom
/// going back and up from it, clears the roof by more than `GUARD` until the look-around tilts the boom under level (`PITCH_UP`).
const OVER_ROOF: f32 = 0.6;
/// The boom (m): **invented**. From `OVER_ROOF` over the 2.89 m top of the box (`guard_box`: the drawn antenna's; the collision's is
/// 2.27) at `PITCH`, the eye is 9.8 m behind the hummer's middle and 5.5 m over its wheels' ground: the whole hummer (5.93 m long)
/// in the lower half of the follow camera's field of view, its rear bumper 27.2 degrees under the middle of the picture, half a
/// degree inside the field's half (27.7).
const DISTANCE: f32 = 10.0;
/// The view's pitch behind a level hummer (radians, up positive): **invented**, 11.5 degrees down at the pivot.
const PITCH: f32 = -0.2;
/// How far down the look-around can take the view (radians): **invented**, #554's, a little short of straight down.
const PITCH_DOWN: f32 = -1.2;
/// How far up the look-around can take the view (radians, up positive): **invented**, 8.6 degrees. Over a level hummer the eye
/// then hangs at most 2.97 tan(0.15) = 0.45 m under the pivot while it is over the hull's 2.97 m behind its middle, 0.15 m over
/// the roof.
const PITCH_UP: f32 = 0.15;
/// How fast the right stick, cubed as the turret's sticks are, swings the view (radians a second at a full push): **invented**,
/// #554's.
pub(super) const STICK_TURN: f32 = 2.0;
/// The view's near plane (m): `turret_camera`'s and the levels' follow cameras' 0.1.
const VIEW_NEAR: f32 = 0.1;
/// The heading's lag (s): the time constant of the first-order lag the view's heading follows the hummer's by: **invented**. A
/// steady turn of w radians a second is seen w x LAG behind at short frames, a little less at long ones (a frame of dt closes
/// 1 - e^(-dt/LAG) of the gap): 13.7 degrees at 60 frames a second at full lock's 40 degrees a second (BF_VEHICLE_LOG's "turning
/// 40.1 deg/s" on sdm_e10 at 8 m/s), 12.4 measured at the captures' 15 (BF_CAMERA_LOG's `lag`).
const LAG: f32 = 0.35;
/// The share of the hummer's slope (its front's angle over level, nose up positive) the view's pitch takes: **invented**. Down a
/// slope the view looks further down and the eye rises with it, off the ground that rises behind the hummer.
const SLOPE_FOLLOW: f32 = 0.5;
/// How long the look-around stays where it was left after the right stick and the mouse go still (s): **invented**.
const LOOK_HOLD: f32 = 0.6;
/// The look-around's spring back (s): the time constant it returns to the chase's turn with once `LOOK_HOLD` has run: **invented**.
const LOOK_RETURN: f32 = 0.3;
/// How fast the look-around springs back at most (radians a second): **invented**. `LOOK_RETURN`'s return alone brings a wide swing
/// back at hundreds of degrees a second (a half turn starts at 600: the review's "snappy", about 500 measured); held to this, a half
/// turn comes back steadily, most of the way (all but 5%) in about 1.3 s, and one of under a radian as before.
const LOOK_RETURN_RATE: f32 = 3.0;
/// A look-around this close to none (radians) is none.
const LOOK_REST: f32 = 1e-3;
/// The wall test's steps (shares of the boom tried in turn where the world meets the wedge): **invented**, eighths, so a wall
/// pulls the eye in by 1.25 m steps where the game's own 0.75 and 0.5 (play_camera.rs `WEDGE_STEPS`) jumped 2.5 m and then to the
/// floor.
const STEPS: [f32; 7] = [0.875, 0.75, 0.625, 0.5, 0.375, 0.25, 0.125];
/// The wall test's floor (m), with no step clear: the follow camera's (0x3f7f18, play_camera.rs `WEDGE_FLOOR`).
const FLOOR: f32 = 0.4;
/// How far outside the hummer's box the eye is kept (m): **invented**, the near plane's 0.1 and a quarter metre more.
const GUARD: f32 = 0.35;
/// The blend from the body's view into the ride's (s): **invented**.
const BLEND_IN: f32 = 0.6;
/// The blend from the ride's last view back into the body's follow camera (s): **invented**.
const BLEND_OUT: f32 = 0.5;
/// Two views further apart than this (m) cut instead of blending: **invented**. The prompt's reach (2.5 m from the hull) leaves the
/// body's camera at most about 20 m from the chase's; BF_TEST_VEHICLE_ENTER from across a map cuts.
const BLEND_REACH: f32 = 25.0;
/// How much room the eye keeps from what stands between it and the pivot it is seen from (m, `sight_cone`): **invented**, the near
/// plane's 0.1 and as much again. Also the half width of the probe that finds a ceiling (`probe`) and how far over the collision's top
/// it starts (`hang_under`).
const SIGHT_ROOM: f32 = 0.2;
/// How far under a ceiling the pivot hangs at most (m, `hang_under`): **invented**. The wall test's floor (`FLOOR`) leaves the eye
/// at most 0.4 m from the pivot, up to 0.37 m over it at the look-around's steepest (`PITCH_DOWN`), so under a flat ceiling the eye
/// stays `SIGHT_ROOM` under it whatever the boom's pitch.
const CEILING_ROOM: f32 = 0.6;
/// The searches' precision (m): `clear_up_to` halves its range down to this: **invented**.
const SEARCH_TO: f32 = 0.02;
/// The room the view needs between the collision's top and a ceiling over the hummer's middle to hang there (m, `Hang::room`): the
/// guard's and the sight line's (`GUARD` + `SIGHT_ROOM`), an eye clear of the hull and that far under the ceiling. With less (the
/// hummer jammed under a roof or a beam, or against a wall the probe meets beside it), the view hangs over its tail instead
/// (`pivot_of`) where that has the room: mp8's `fv_hummer_0` put half through shed B's back wall (BF_TEST_MOVE_OBJECT), which the
/// driving pushed back into the wall's top and reared into the roof, the middle's room 0.2 m (the probe meeting the wall where it
/// starts) for 0.73 s, its tail out under the sky.
const ROOM_MIN: f32 = GUARD + SIGHT_ROOM;
/// How much more room than `ROOM_MIN` the middle needs for the view to come back there from the tail, and how much less the tail
/// can have before it does (m, `Over::step`): **invented**, so a room wavering about `ROOM_MIN` doesn't cut the view to and fro.
const ROOM_SLACK: f32 = 0.25;
/// How long the middle must have had less room than `ROOM_MIN` before the view cuts to hang over the tail, and how long after a
/// cut no other comes (s, `Over::step`): **invented**, within the review's 0.2 to 0.3 s. A beam over the middle passed at 8 m/s
/// leaves it short of room for about 0.1 s (the probe's 0.4 m and the beam's width), which cuts nothing; a flat ceiling the
/// suspension bobs under cuts once at most.
const DWELL: f32 = 0.25;
/// How far over the pivot the probe looks for a ceiling (m, `hang_under`): as high as the wall test's wedge reaches at the boom's
/// end behind a level hummer, `SIGHT_ROOM` more (`SIGHT_ROOM` + `DISTANCE` sin(`camera::WEDGE_TILT` - `PITCH`), 3.03 m), so any
/// ceiling the rising boom would meet is one the boom ducks under (`duck_for`).
const HEADROOM: f32 = 3.03;
/// How fast the boom ducks deeper under a ceiling (s, `Chase::duck`): the time constant of the first-order lag it follows a deeper
/// duck by: **invented**. Most of the way (86%) in the 0.2 s between sdm_e10's dropship coming over the probe and its underside
/// meeting the rising boom at 10 m/s (r2_e10a, t 3.0 and 3.2), each 15th of a second taking half of what is left.
const DUCK_IN: f32 = 0.1;
/// How fast the boom comes back up from under a ceiling (s): the time constant of its lag, `LAG`'s: **invented**. Only while the
/// higher boom has the room the ducked one has (the wall test's at both).
const DUCK_OUT: f32 = LAG;
/// How far inside the collision's grown box (m) a point still counts as clear of it (`clear_of`): **invented**, the review's
/// 1e-3. The guard puts an eye on a face of its boxes (`out_of_hull`), and the box round the drawn model shares the collision's
/// back face (z 2.97 on sdm_e10's and mp8's hummers), so the round trip through the hummer's frame left such an eye a hair inside
/// about half the time, and the chase held a stale eye in its place (the review's narrow low garage).
const CLEAR_SLACK: f32 = 1e-3;
/// BF_CAMERA_LOG's line every this often (s): the follow camera's 20 Hz (play_camera.rs `LOG_EVERY`).
const LOG_EVERY: f32 = 0.05;

/// A craft's boom (#562): how long it is (m), its pitch behind the craft standing level (radians, up positive) and how far over the
/// pivot a ceiling is looked for (m: `HEADROOM`'s rule, `SIGHT_ROOM` + the length x sin(`camera::WEDGE_TILT` - the pitch)). The
/// hummer's is `HUMMER_BOOM` (10 m, `DISTANCE`); a chopper's is play_chopper.rs `BOOM` (24 m: the chopper is 20.3 m long where the
/// hummer is 5.9). **Invented**, each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Boom {
    pub distance: f32,
    pub pitch: f32,
    pub headroom: f32,
}

/// The hummer's boom: `DISTANCE`, `PITCH` and `HEADROOM`, as the ride's view has always had them.
const HUMMER_BOOM: Boom = Boom { distance: DISTANCE, pitch: PITCH, headroom: HEADROOM };

/// The headroom a boom of `distance` at `pitch` needs (`Boom::headroom`): `SIGHT_ROOM` over the wall test's wedge at its end (`HEADROOM`'s
/// rule), for the tests that hold a boom's constant to it.
#[cfg(test)]
pub(super) fn headroom_for(distance: f32, pitch: f32) -> f32 {
    SIGHT_ROOM + distance * (camera::WEDGE_TILT - pitch).sin()
}

/// The ride's view (`Session::chase`, play_vehicles.rs): the follow camera's rig and what the chase keeps from frame to frame. Made
/// with the session, placed from its first frame (`place_view`).
pub(super) struct Chase {
    /// the follow camera's rig on the pivot (`camera::follow_chase`), a new one cut on its first frame
    rig: camera::Rig,
    /// the heading the view hangs behind (radians, the player's yaw convention: heading (-sin, -cos)): the hummer's, lagged (`LAG`)
    heading: f32,
    /// the slope the pitch follows (radians, nose up positive), lagged as the heading
    slope: f32,
    /// how far the pitch is raised to run the boom under a ceiling (radians, at least 0: `duck_for`), eased (`DUCK_IN`, `DUCK_OUT`)
    duck: f32,
    /// the look-around off the chase's turn (yaw, pitch; radians) and how long the right stick and the mouse have been still (s)
    look: Vec2,
    still: f32,
    /// the placed objects the wall test leaves out: the hummer's own and what stood inside its box at the ride's first frame
    /// (`own_objects`)
    own: Vec<u32>,
    /// the blend in: the view the body's camera left, and how long it has run (s); None once it is done, or for a cut
    from: Option<(Vec3, Quat)>,
    blend: f32,
    /// the view last written (the hand-back's start, `blend_back`), and the highest the guard could put the eye that frame (world y:
    /// `VIEW_NEAR` under the ceiling over the pivot, `hang_under`; infinite under none)
    last: Option<(Vec3, Quat)>,
    top: f32,
    /// the chase's last eye if it was clear of the hull (`clear_of`), which it holds while the guard can't put its eye clear, the hull
    /// hasn't reached it, the pivot sees it and it is within the boom of the pivot (`hold`); None after an eye that wasn't
    clear: Option<Vec3>,
    /// over the hummer's middle or its tail (`ROOM_MIN`), and the dwell between cuts
    over: Over,
    /// the first frame has been placed
    placed: bool,
    /// the ride's view is the picture as of the last frame (`place_view`): written to the camera (not a cutscene's, the free camera's or
    /// the editor's flight) and the blend in from the body's view over; what `ridden_objects` waits for
    picture: bool,
    /// the first-person view from the seat (#1002, play_vehicle_eyes.rs), for the driver, the pilot and a rider who rides hidden
    pub eyes: super::vehicle_eyes::Eyes,
    /// BF_CAMERA_LOG's next line (sim time)
    log_at: f32,
}

impl Default for Chase {
    fn default() -> Self {
        Chase { rig: camera::Rig::default(), heading: 0.0, slope: 0.0, duck: 0.0, look: Vec2::ZERO, still: 0.0, own: vec![], from: None, blend: 0.0,
                last: None, top: f32::INFINITY, clear: None, over: Over::default(), placed: false, picture: false, eyes: default(), log_at: 0.0 }
    }
}

/// The hand-back's blend (`blend_back`): the ride's last view, how long the blend has run (s), the hummer left (its box is
/// guarded through the blend, as the ride's view was, under the ceiling the ride's last frame found over it: `top`, the highest
/// the guard puts the eye, world y) and the objects the ride's wall test left out (`Chase::own`), which the blend's sight line
/// leaves out too; the character the ride set down (`Player::who`) and where the body's view was last frame, the blend's own end:
/// another character controlled, or a jump of that view, ends it.
struct Back {
    from: (Vec3, Quat),
    t: f32,
    /// the hummer left, as a copy whose `rest` is the pose it had when the blend started (`place_view`): where `Vehicle::place` puts it
    /// once it is out of the arena (a wreck's swap takes it out, #559)
    vehicle: Vehicle,
    top: f32,
    own: Vec<u32>,
    who: Who,
    seen: Option<Vec3>,
}

/// The hand-back running (see `Back`): set by `place_view` on the frame a ride is left with the body set down beside the hummer,
/// read by play.rs `follow_camera` (`blend_back`) until it is done; cleared by a new ride and by leaving the map (`forget`). A static
/// as play_vehicles.rs `PARKED` is, so the body's camera system reads it with no new resource and no schedule's order moves.
static BACK: Mutex<Option<Back>> = Mutex::new(None);

/// The ride's view after the drive (play_driving.rs `drive`, `pose_wheels`) and before the HUD line, in the ride's schedule.
pub fn plugin(app: &mut App) {
    app.add_systems(vehicles::VehicleUpdate, place_view.after(vehicles::control).run_if(in_state(AppState::Playing)));
}

/// Leaving the map (play_vehicles.rs `leave_map`): a hand-back running is dropped, so none goes on into the next map.
pub fn forget() {
    if let Ok(mut b) = BACK.lock() {
        *b = None;
    }
}

/// A smooth step from 0 to 1 over `x` in 0..1 (3x^2 - 2x^3): the blends' weight.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The share of a gap a first-order lag of time constant `t` closes in a frame of `dt` s: 1 - e^(-dt/t).
pub(super) fn lag_share(dt: f32, t: f32) -> f32 {
    if dt <= 0.0 { 0.0 } else { 1.0 - (-dt / t).exp() }
}

/// The box `guard_box` guards: the one round the hummer's collision and its drawn model together.
fn guard_box(v: &Vehicle) -> Hull {
    v.hull.union(v.drawn)
}

/// The world's corners of box `b` in the frame `place`.
fn corners(place: Mat4, b: Hull) -> [Vec3; 8] {
    std::array::from_fn(|k| place.transform_point3(Vec3::new(if k & 1 == 0 { b.lo.x } else { b.hi.x }, if k & 2 == 0 { b.lo.y } else { b.hi.y },
                                                             if k & 4 == 0 { b.lo.z } else { b.hi.z })))
}

/// The point the view hangs from over a hummer at `place` with box `b` (`guard_box`): over the middle of the box, or of its back face
/// for `tail` (`ROOM_MIN`), `OVER_ROOF` over its highest corner as it stands now (a tilted hummer's corner rises, and the pivot with
/// it).
fn pivot_of(place: Mat4, b: Hull, tail: bool) -> Vec3 {
    let top = corners(place, b).iter().map(|c| c.y).fold(f32::MIN, f32::max);
    let mid = (b.lo + b.hi) * 0.5;
    let over = place.transform_point3(if tail { Vec3::new(mid.x, mid.y, b.hi.z) } else { mid });
    Vec3::new(over.x, top + OVER_ROOF, over.z)
}

/// The largest `s` in 0..=`d` at which `shape(s)` meets none of `tris` (`world::convex_meet`, the follow camera's test): `d` when that
/// is clear, 0 when even `shape(0)` meets one, else found by halving to within `SEARCH_TO`. The `s` it gives is always clear; for
/// shapes that grow with `s` (`probe`) it is the largest, for ones that nearly do (`sight_cone`) one close to it.
fn clear_up_to<const N: usize>(tris: &[[Vec3; 3]], d: f32, shape: impl Fn(f32) -> [Vec3; N]) -> f32 {
    let meets = |s: f32| {
        let h = shape(s);
        tris.iter().any(|t| world::convex_meet(&h, t))
    };
    if !meets(d) {
        return d;
    }
    if meets(0.0) {
        return 0.0;
    }
    let (mut clear, mut met) = (0.0, d);
    while met - clear > SEARCH_TO {
        let mid = (clear + met) * 0.5;
        if meets(mid) {
            met = mid;
        } else {
            clear = mid;
        }
    }
    clear
}

/// The probe that finds a ceiling (`hang_under`): the upright square prism `SIGHT_ROOM` either way round the line from `from` up
/// `h`.
fn probe(from: Vec3, h: f32) -> [Vec3; 8] {
    std::array::from_fn(|k| {
        let r = |bit: usize| if k & bit == 0 { -SIGHT_ROOM } else { SIGHT_ROOM };
        from + Vec3::new(r(1), if k & 4 == 0 { 0.0 } else { h }, r(2))
    })
}

/// The height (world y) of the first of `tris` the probe (`probe`) meets going up from `from`, within `rise` over it.
fn ceiling_among(tris: &[[Vec3; 3]], from: Vec3, rise: f32) -> Option<f32> {
    if tris.is_empty() || rise <= 0.0 {
        return None;
    }
    let room = clear_up_to(tris, rise, |h| probe(from, h));
    (room < rise).then_some(from.y + room)
}

/// Where the upright line through `at` (world, inside box `b` of a hummer at `place`) leaves the box going up (world y): the box's top
/// over that point as the hummer stands now, a tilted box's sloping top (or a flank, on a hummer lying on its side).
fn top_over(place: Mat4, b: Hull, at: Vec3) -> f32 {
    let (scale, rot, origin) = place.to_scale_rotation_translation();
    let (o, up) = (rot.inverse() * (at - origin), rot.inverse() * Vec3::Y);
    let (lo, hi) = (b.lo * scale, b.hi * scale);
    let t = (0..3).filter(|&i| up[i].abs() > 1e-6).map(|i| ((if up[i] > 0.0 { hi[i] } else { lo[i] }) - o[i]) / up[i]).fold(f32::INFINITY, f32::min);
    at.y + if t.is_finite() { t.max(0.0) } else { 0.0 }
}

/// Where the view hangs over a hummer (`hang_under`).
struct Hang {
    /// the pivot (`pivot_of`), held under the ceiling
    pivot: Vec3,
    /// the highest the rig may hang it this frame (world y, `camera::ChaseRules::ceiling`; infinite under none)
    cap: f32,
    /// the ceiling over it (world y), if there is one
    ceiling: Option<f32>,
    /// how far that ceiling is over the collision's top there (m; infinite under none): the room `ROOM_MIN` asks for
    room: f32,
    /// the collision's top under the pivot (world y): the lowest a held pivot hangs is `SIGHT_ROOM` over it (`place_view`)
    top: f32,
}

/// Where the view hangs over a hummer at `place` with collision `hull` and box `b` (`guard_box`), over its middle or its tail
/// (`pivot_of`), the objects `own` left out of the world. The ceiling is the first thing the probe meets (`probe`, `ceiling_among`,
/// against the follow camera's world: `Arena::hull_triangles_except_all`) going straight up over the pivot from `SIGHT_ROOM` over the
/// collision's top there, as the hummer stands, tilted or not (over the middle, `top_over`: its drawn top, the antenna's 2.89 m, can
/// be through a roof the collision's 2.27 m is under; over the tail, its back face's highest corner), to `HEADROOM` over the pivot.
/// The pivot hangs `CEILING_ROOM` under it, or halfway between it and the collision's top when that leaves less, so it is never in
/// the hull nor in the ceiling; a ceiling higher than `CEILING_ROOM` over the pivot leaves it where it is, and only the boom ducks
/// (`duck_for`). What is nearer the collision's top than `SIGHT_ROOM` isn't a ceiling the view could be under: the hummer is jammed
/// into it (BF_TEST_MOVE_OBJECT put mp8's `fv_hummer_0` through a shelf of shed B, 0.08 m over its top), and the view hangs over it;
/// a wall the probe meets where it starts leaves no room (`ROOM_MIN`). `headroom` is the boom's (`Boom::headroom`: `HEADROOM` behind a
/// hummer).
fn hang_under(place: Mat4, hull: Hull, b: Hull, tail: bool, own: &[u32], headroom: f32) -> Hang {
    let pivot = pivot_of(place, b, tail);
    let top = if tail {
        corners(place, Hull { lo: Vec3::new(hull.lo.x, hull.lo.y, hull.hi.z), hi: hull.hi }).iter().map(|c| c.y).fold(f32::MIN, f32::max)
    } else {
        top_over(place, hull, Vec3::new(pivot.x, place.transform_point3((hull.lo + hull.hi) * 0.5).y, pivot.z))
    };
    let from = Vec3::new(pivot.x, top + SIGHT_ROOM, pivot.z);
    let rise = pivot.y + headroom - from.y;
    let ceiling = world::arena().filter(|_| rise > 0.0).and_then(|a| ceiling_among(&a.hull_triangles_except_all(&probe(from, rise), own), from, rise));
    let Some(ceiling) = ceiling else { return Hang { pivot, cap: f32::INFINITY, ceiling: None, room: f32::INFINITY, top } };
    let cap = (ceiling - CEILING_ROOM).max((top + ceiling) * 0.5);
    Hang { pivot: Vec3::new(pivot.x, pivot.y.min(cap), pivot.z), cap, ceiling: Some(ceiling), room: ceiling - top, top }
}

/// Where the view hangs (`ROOM_MIN`): over the hummer's middle or its tail, and the dwell that keeps it from cutting to and fro
/// (`DWELL`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Over {
    /// over the tail
    tail: bool,
    /// how long since the middle's first frame with less room than `ROOM_MIN` (s; None while it has the room)
    cramped: Option<f32>,
    /// how long since the last cut (s)
    since: f32,
}

impl Default for Over {
    /// Over the middle, as if the middle had been short of room and the last cut were `DWELL` ago, so a ride's first frame decides
    /// at once.
    fn default() -> Self {
        Over { tail: false, cramped: Some(DWELL), since: DWELL }
    }
}

impl Over {
    /// A frame of `dt` s with the room under a ceiling over the collision's top at the middle and at the tail (`Hang::room`; the
    /// tail's is only read while the middle is short of room or the view is over the tail). Over to the tail once the middle has had
    /// less than `ROOM_MIN` for `DWELL` and the tail has `ROOM_MIN`; back over the middle once it has `ROOM_SLACK` more than that, or
    /// the tail has less than `ROOM_MIN` - `ROOM_SLACK` and no more than the middle; no cut within `DWELL` of the last. Whether the
    /// view cuts this frame.
    fn step(&mut self, middle: f32, tail: f32, dt: f32) -> bool {
        self.cramped = (middle < ROOM_MIN).then(|| self.cramped.map_or(0.0, |c| c + dt));
        self.since += dt;
        let want = if self.tail {
            !(middle >= ROOM_MIN + ROOM_SLACK || (tail < ROOM_MIN - ROOM_SLACK && tail <= middle))
        } else {
            self.cramped.is_some_and(|c| c >= DWELL) && tail >= ROOM_MIN
        };
        let cut = want != self.tail && self.since >= DWELL;
        if cut {
            (self.tail, self.since) = (want, 0.0);
        }
        cut
    }
}

/// How far the chase's pitch is raised (radians, at least 0) to run its boom under a ceiling at `ceiling` (world y; none: 0) over a
/// pivot at `pivot` with the chase's own pitch at `base`: so the wall test's wedge, whose top is `camera::WEDGE_TILT` over the boom
/// (play_camera.rs `wedge`), stays `SIGHT_ROOM` under the ceiling out to the boom's end, `distance` away (`DISTANCE` behind a hummer,
/// the boom's: `Boom`). **Reloaded's own** (the game's follow camera only pulls in). Under sdm_e10's dropship, 0.37 m over the pivot:
/// 0.27 (the view looks 4 degrees up).
fn duck_for(ceiling: Option<f32>, pivot: Vec3, base: f32, distance: f32) -> f32 {
    let Some(c) = ceiling else { return 0.0 };
    let rise = ((c - pivot.y - SIGHT_ROOM).max(0.0) / distance).min(1.0).asin();
    (camera::WEDGE_TILT - rise - base).max(0.0)
}

/// The grown boxes the guard keeps the eye out of, in the frame of a hummer at `place` (its scale taken in): the box round the
/// collision and the drawn model (`guard_box`) and the collision's own (`Vehicle::hull`), each grown by `GUARD`.
fn guarded(place: Mat4, (guard, hull): (Hull, Hull)) -> [(Vec3, Vec3); 2] {
    let scale = place.to_scale_rotation_translation().0;
    [guard, hull].map(|b| (b.lo * scale - Vec3::splat(GUARD), b.hi * scale + Vec3::splat(GUARD)))
}

/// Whether `at` is clear of a hummer at `place`: outside its collision's box grown by `GUARD` (`guarded`), where neither its body nor
/// the near plane round the eye reaches into it, or on a face of it (within `CLEAR_SLACK`: where the guard puts an eye). The ride's
/// view holds its last clear eye when the guard leaves one that isn't.
fn clear_of(at: Vec3, place: Mat4, boxes: (Hull, Hull)) -> bool {
    let (_, rot, origin) = place.to_scale_rotation_translation();
    let p = rot.inverse() * (at - origin);
    let (lo, hi) = guarded(place, boxes)[1];
    p.cmplt(lo + Vec3::splat(CLEAR_SLACK)).any() || p.cmpgt(hi - Vec3::splat(CLEAR_SLACK)).any()
}

/// The eye the ride's view writes, given the one the guard left (`eye`, `out_of_hull`), the last clear one the chase kept (`kept`,
/// `Chase::clear`), the pivot the rig hangs from, whether a point is clear of the hull (`clear`: `clear_of`) and whether the pivot
/// sees it (`sees`: `in_sight`). A clear `eye` is written and kept. One that isn't gives way to the kept one while that is still
/// clear of the hull, the pivot sees it and it is no further from the pivot than the boom (`distance`: `DISTANCE` behind a hummer; a
/// hummer jammed under a roof at both
/// ends leaves such an eye a while), which stays kept; else `eye` is written where the guard left it, squeezed, and nothing is
/// kept. Round 2 held the kept eye with no limit but the hull's, so it could be left behind a moving hummer or a wall (the review's
/// round 3). The eye, and whether it is the held one.
fn hold(eye: Vec3, kept: &mut Option<Vec3>, pivot: Vec3, distance: f32, clear: impl Fn(Vec3) -> bool, sees: impl Fn(Vec3) -> bool) -> (Vec3, bool) {
    if clear(eye) {
        *kept = Some(eye);
        return (eye, false);
    }
    match kept.filter(|&k| clear(k) && k.distance(pivot) <= distance && sees(k)) {
        Some(k) => (k, true),
        None => {
            *kept = None;
            (eye, false)
        }
    }
}

/// The eye `at` kept out of a hummer at `place` with boxes `boxes` (`guarded`: the box round its collision and drawn model, and its
/// collision's): one inside the first is put out through the nearest face of it, or of the second, that leaves it in sight of `pivot`
/// (`in_sight`, the objects `own` left out) and no higher than `top` (world y: a near plane's room under the ceiling over the pivot,
/// `hang_under`), so it isn't put into a roof or through a wall beside the hummer; not through a floor, under which the ground is.
/// One only in the drawn model's margin (outside the collision's grown box: by the antenna) tries the nearest face alone and stays
/// if that one won't do; with no face that will, it stays. The eye and how far it was moved (0: it was out, or stayed).
fn out_of_hull(at: Vec3, place: Mat4, boxes: (Hull, Hull), pivot: Vec3, top: f32, own: &[u32]) -> (Vec3, f32) {
    let (_, rot, origin) = place.to_scale_rotation_translation();
    let p = rot.inverse() * (at - origin);
    let inside = |(lo, hi): (Vec3, Vec3)| !(p.cmplt(lo).any() || p.cmpgt(hi).any());
    let ways = |(lo, hi): (Vec3, Vec3)| {
        let mut w = [(hi.y - p.y, Vec3::Y), (p.x - lo.x, Vec3::NEG_X), (hi.x - p.x, Vec3::X), (p.z - lo.z, Vec3::NEG_Z), (hi.z - p.z, Vec3::Z)];
        w.sort_by(|a, b| a.0.total_cmp(&b.0));
        w
    };
    let [g, h] = guarded(place, boxes);
    if !inside(g) {
        return (at, 0.0);
    }
    let fits = |(d, n): (f32, Vec3)| {
        let out = origin + rot * (p + n * d);
        (out.y <= top && in_sight(pivot, out, own).1).then_some((out, d))
    };
    let tried = if inside(h) { 10 } else { 1 };
    ways(g).into_iter().chain(ways(h)).take(tried).find_map(fits).unwrap_or((at, 0.0))
}

/// The thin pyramid from `pivot` to a square `SIGHT_ROOM` either way round the point `d` along `dir` from it, `SIGHT_ROOM` past it:
/// the sight line from a pivot to an eye, with the room the eye's near plane takes round it.
fn sight_cone(pivot: Vec3, dir: Vec3, d: f32) -> [Vec3; 5] {
    let side = dir.any_orthonormal_vector();
    let up = dir.cross(side);
    let end = pivot + dir * (d + SIGHT_ROOM);
    [pivot, end + side * SIGHT_ROOM, end - side * SIGHT_ROOM, end + up * SIGHT_ROOM, end - up * SIGHT_ROOM]
}

/// What every `sight_cone` along `dir` from `pivot` out to `d` lies in: the pivot and the end squares of the shortest cone and of the
/// longest (each one between is a mix of those two), so the triangles gathered round it are all that any of them can meet.
fn sight_reach(pivot: Vec3, dir: Vec3, d: f32) -> [Vec3; 9] {
    let (near, far) = (sight_cone(pivot, dir, 0.0), sight_cone(pivot, dir, d));
    [pivot, near[1], near[2], near[3], near[4], far[1], far[2], far[3], far[4]]
}

/// How far along `dir` (unit) from `pivot`, of `d`, an eye can be with its sight line (`sight_cone`) clear of the follow camera's
/// world but the objects `own` (`Arena::hull_triangles_except_all` round `sight_reach`, then `clear_up_to`): `d` with nothing in the
/// way. A driven hummer's pull-in is held by it (`camera::ChaseRules::sight`).
fn sight_room(pivot: Vec3, dir: Vec3, d: f32, own: &[u32]) -> f32 {
    let Some(a) = world::arena().filter(|_| d > 1e-4) else { return d };
    let tris = a.hull_triangles_except_all(&sight_reach(pivot, dir, d), own);
    if tris.is_empty() {
        return d;
    }
    clear_up_to(&tris, d, |s| sight_cone(pivot, dir, s))
}

/// The eye `at` kept in sight of `pivot`: as it is if nothing of the world but the objects `own` stands between them, else pulled in
/// toward the pivot as far as the sight line needs (`sight_room`), to the pivot itself if none of the way is clear. The eye, and
/// whether it was in sight.
fn in_sight(pivot: Vec3, at: Vec3, own: &[u32]) -> (Vec3, bool) {
    let gap = at - pivot;
    let d = gap.length();
    if d <= 1e-4 {
        return (at, true);
    }
    let dir = gap / d;
    let room = sight_room(pivot, dir, d, own);
    if room >= d { (at, true) } else { (pivot + dir * room, false) }
}

/// The heading (radians, the player's yaw convention) of a hummer at `place`: its front's (local -z) across the ground. None for one
/// standing on its nose or its tail.
pub(super) fn heading_of(place: Mat4) -> Option<f32> {
    let f = place.transform_vector3(Vec3::NEG_Z);
    (Vec2::new(f.x, f.z).length() > 0.1 * f.length()).then(|| vehicles::heading_yaw(f))
}

/// The slope of a hummer at `place` (radians): its front's angle over level, nose up positive.
fn slope_of(place: Mat4) -> f32 {
    place.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin()
}

/// The placed objects the ride's wall test leaves out: hummer `v`'s own and what stands inside its hull (`Arena::objects_within`, the
/// cargo play_driving.rs's body leaves out of its contacts: `CARGO_SLACK`). The AI's rays to the driver pass the same (#558,
/// play_vehicle_ai.rs `watch`).
pub(super) fn own_objects(v: &Vehicle) -> Vec<u32> {
    let mut own = vec![v.object as u32];
    if let Some(a) = world::arena() {
        own.extend(a.objects_within(v.place(), v.hull.lo, v.hull.hi, super::driving::CARGO_SLACK, v.object as u32));
    }
    own
}

/// The placed objects the centre ray leaves out while the ride's view is the picture (#630): the ridden hummer's and what stands inside
/// its hull, the objects the view's wall test passes (`own_objects`, made on the ride's first frame). The view hangs outside the
/// hull over its roof, so the reticle's centre ray (play_reticle.rs `under_ray`), and the Move To cursor on it, would land on the
/// hummer's own roof whenever the view looks down or the hummer tilts; on foot the ray passes the player's own body, which is no
/// placed object, and this passes the hummer likewise. **The demo's own rule: the game has no vehicle, and no footage shows an order
/// given from one.** Empty on foot, until the ride's view is the picture (`Chase::picture`: not on its first frames, which blend in
/// from the body's view, nor under a cutscene's camera, the free camera or the editor's flight) and from the frame the ride is left
/// (`Session::ending`).
pub(super) fn ridden_objects(ctl: &VehicleControl) -> &[u32] {
    ctl.session.as_ref().filter(|s| !s.ending && s.chase.placed && s.chase.picture).map_or(&[], |s| &s.chase.own)
}

/// Whether the ride's view is the one in the picture as far as the ride goes: it has been placed, its blend in from the body's view is over
/// (or was a cut: `Chase::from` is None) and the ride is not ending. The follow camera whose target is the hummer, not a character: the
/// game's FUN_00116340 fades a body by a follow camera only when its target (+0x148) is a character, so under this view no squad body fades
/// by the depth (#648: play_camera.rs `body_alpha`'s `follow_view` is false, play_stealth.rs `fade_bodies`). It reads the ride's own state,
/// not `Chase::picture` (what `place_view` wrote to the camera last frame): `fade_bodies` reads the cutscene live, so on the first
/// frame after a script camera hands back the fade is off again at once, and a free camera or the editor's flight over a ride fades
/// nothing, as over a turret. Not true on the first frames, which blend in from the body's view (the body's follow camera, fading as on
/// foot). Read in Update, before `place_view` runs in VehicleUpdate: it lags the picture by a frame, at the cut-in and at the blend's end.
pub(super) fn picture_shown(ctl: &VehicleControl) -> bool {
    ctl.session.as_ref().is_some_and(|s| !s.ending && s.chase.placed && s.chase.from.is_none())
}

/// The look-around after a frame of `dt` s: the right stick `stick` (as the pad reads it, `Pad::look`: right and down positive, so up
/// is negative) cubed as the turret's sticks are and the mouse's move `mouse` in pixels (`mouse_turn` radians a pixel, play.rs
/// `read_input`'s), `sign` the aim-invert setting's (`AimInvert::sign`). Right turns the view right (the yaw down, as `cam_yaw -=
/// look.x`), up looks up (the pitch up); the yaw wraps, the pitch is held so the view's stays within `PITCH_DOWN`..`PITCH_UP` over
/// `base`.
fn swung(look: Vec2, base: f32, stick: Vec2, mouse: Vec2, dt: f32, mouse_turn: f32, sign: f32) -> Vec2 {
    let (x, y) = (stick.x.powi(3), stick.y.powi(3));
    let yaw = super::turrets::wrap(look.x - x * STICK_TURN * dt - mouse.x * mouse_turn);
    let pitch = (look.y - y * sign * STICK_TURN * dt - mouse.y * mouse_turn * sign).clamp(PITCH_DOWN - base, PITCH_UP - base);
    Vec2::new(yaw, pitch)
}

/// The look-around springing back after a frame of `dt` s with the right stick and the mouse still for `still` s: none while
/// `LOOK_HOLD` runs, then a first-order return of `LOOK_RETURN` s to none, at most `LOOK_RETURN_RATE` radians a second.
pub(super) fn spring_back(look: Vec2, still: f32, dt: f32) -> Vec2 {
    if still <= LOOK_HOLD {
        return look;
    }
    let left = look - (look * lag_share(dt, LOOK_RETURN)).clamp_length_max(LOOK_RETURN_RATE * dt);
    if left.length() < LOOK_REST { Vec2::ZERO } else { left }
}

/// The view `t` of the way from `from` to `to` (a smooth step, `smooth`): the place lerped, the turn slerped.
fn blended(from: (Vec3, Quat), to: (Vec3, Quat), t: f32) -> (Vec3, Quat) {
    let w = smooth(t);
    (from.0.lerp(to.0, w), from.1.slerp(to.1, w).normalize())
}

/// The ride's view, after the take-over and the drive: the chase (see the module notes), the guard, the blend in; written to the
/// camera unless a cutscene's camera, the test tools' free camera or the editor's flight is the picture, or the player aims from a
/// passenger's seat with its own view (#679, play_vehicle_gunners.rs `own_view`: then the sound is heard from its body, and no view of
/// the ride's is kept for a hand-back). On the frame the ride is
/// left (`Session::ending`) nothing is written (the camera is what the frame has made of it, or the last frame's), and a ride left
/// with the body set down beside the hummer starts the hand-back (`BACK`).
///
/// **With the first-person view on** (#1002, `view`; play_vehicle_eyes.rs) the picture is from the eyes of the body in the seat, for whoever
/// has the ride's view, and the right stick and the mouse look round from there. The chase is kept going behind it, looking ahead, for when P
/// is pressed. Between the two, from the eyes on foot and back to them, the view cuts: a blend would go through the hull. The one that aims
/// from its seat has the view `follow_camera` wrote this frame, carried on by what the drive has done since.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn place_view(mut ctl: ResMut<VehicleControl>, time: Res<Time>, player: Res<Player>, mut pad: ResMut<Pad>, settings: Res<Settings>,
                         (keys, buttons, motion, windows, pads): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>,
                                                                  Query<&Window, With<PrimaryWindow>>, Query<&Gamepad>),
                         mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
                         cutscenes: Res<script::Cutscenes>, tools: Res<testtools::Tools>, editor: Res<editor::Editor>,
                         menu: Res<super::squad_menu::SquadMenu>, view: Res<first_person::FirstPerson>) {
    let Some(s) = ctl.session.as_mut() else { return };
    let now = player.sim_time;
    // (nor while the player aims and fires from a passenger's seat, #679: its own follow camera is the picture, play.rs `follow_camera`,
    // and it hears from its body; the chase is kept going under it for a hand-back to the wheel: play_vehicle_gunners.rs `own_view`)
    // (nor in the frame it is put out of a seat it was seen from, thrown out of an overturned hummer: that is seen from there still, #1002)
    let put_out = view.in_seat().is_some() && !super::vehicle_riders::aboard(&player);
    let gunner = super::vehicle_gunners::own_view(&player) || put_out;
    let other = cutscenes.camera_shown(now) || tools.freecam.is_some() || editor.flying();
    let shown = !(other || gunner);
    let log = std::env::var("BF_CAMERA_LOG").is_ok();
    if s.ending {
        // (#1002: left from the eyes in the seat: the frame is seen from there, and the next from those on foot, or from the follow camera's
        // place where the view is suspended, as the body is dead. Not where another camera has written the frame already: a mate's on foot
        // the player went over to, or a turret's; nor from a hummer that is gone, which has no place)
        let stays = !other && matches!(s.end, Some(vehicles::End::Button | vehicles::End::Wrecked | vehicles::End::Dead));
        if let Some(at) = s.chase.eyes.leave(&s.vehicle).filter(|_| stays) {
            if let Ok((mut tr, _)) = cam.single_mut() {
                tr.translation = at;
            }
            return;
        }
        // the hand-back: from the last view written to the body's follow camera, which play.rs `follow_camera` writes from the
        // next frame on (`blend_back`); once (the session goes next frame)
        if let Some(from) = s.chase.last.take().filter(|_| s.to_body) {
            if log {
                println!("t={now:.3} vehicle camera: {} left, the view blends back to the body's over {BLEND_OUT} s from {:.3}", vehicles::name_of(s.vehicle.name), from.0);
            }
            if let Ok(mut b) = BACK.lock() {
                // (its `rest` is the pose it has now: a hummer that is taken out of the arena meanwhile, a wreck's swap (play_vehicle_wreck.rs, #559:
                // `Arena::take_out` drops its moving record), would otherwise be put by `Vehicle::place` at the level's own placement, wherever it was
                // driven from)
                let vehicle = Vehicle { rest: s.vehicle.place(), ..s.vehicle.clone() };
                *b = Some(Back { from, t: 0.0, vehicle, top: s.chase.top, own: s.chase.own.clone(), who: player.who(), seen: None });
            }
        }
        return;
    }
    let dt = frame_dt(&time);
    // (#1002: the seat whose eyes are the picture, for whoever has the ride's view)
    let seat = super::vehicle_riders::in_seat(&player).filter(|_| shown && view.is_on() && !player.dead);
    if seat.is_none() {
        s.chase.eyes.rest();
    }
    // (the craft's boom: a chopper's is longer and higher, #562)
    let guided = s.craft == vehicles::Craft::Chopper && !settings.classic_flight;
    let boom = if s.craft == vehicles::Craft::Chopper { super::chopper::BOOM } else { HUMMER_BOOM };
    let v = &s.vehicle;
    let c = &mut s.chase;
    let place = v.place();
    let b = guard_box(v);
    let first = !c.placed;
    if first {
        // (a new ride: the heading and the slope start as the hummer's, a hand-back still running is over, and the blend starts from
        // what the camera shows now: the body's view, which `follow_camera` wrote earlier this frame)
        c.heading = heading_of(place).unwrap_or(0.0);
        c.slope = slope_of(place);
        c.own = own_objects(v);
        c.from = cam.single().ok().map(|(t, _)| (t.translation, t.rotation));
        c.blend = 0.0;
        forget();
    }
    // the chase's heading and slope: the hummer's, lagged
    let k = lag_share(dt, LAG);
    if let Some(h) = heading_of(place) {
        c.heading = super::turrets::wrap(c.heading + super::turrets::wrap(h - c.heading) * k);
    }
    c.slope += (slope_of(place) - c.slope) * k;
    let base = boom.pitch + SLOPE_FOLLOW * c.slope;
    // the look-around: swung by the right stick and the mouse, back to none once they have been still a while (not read under a
    // pause or a cutscene); held while the Squad Command menu or its Move To cursor is up, whose cursor is on the view's centre ray
    if dt > 0.0 && !script::in_cutscene() && !super::score_board::is_open() {
        let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
        let free = guided && flight_aim::free(&keys, &pads);
        let (stick, mouse) = if guided && !free {
            (Vec2::ZERO, Vec2::ZERO)
        } else {
            let (stick, mouse) = pad.look(now, &keys, &buttons, &motion, captured, &pads);
            (stick * if guided { settings.pad_look().cbrt() } else { 1. }, mouse)
        };
        let moved = stick != Vec2::ZERO || mouse != Vec2::ZERO;
        let sign = pause_menu::AimInvert(settings.profile.aim_invert).sign();
        if let Some(seat) = seat {
            c.eyes.swing(seat, stick, mouse, menu.up(), dt, settings.mouse_turn(), sign);
            (c.look, c.still) = (Vec2::ZERO, 0.0);
        } else {
            c.look = swung(c.look, base, stick, mouse, dt, settings.mouse_turn(), sign);
            c.still = if free || moved || menu.up() { 0.0 } else if guided { 10.0 } else { c.still + dt };
            c.look = spring_back(c.look, c.still, dt);
        }
    }
    // the pivot over the hummer's middle, held under a ceiling over it (`hang_under`), or over its tail once the middle has had no
    // room for the view a while and the tail has (`Over`): the view cuts from the one to the other; the eye the guard puts out of the
    // hull kept a near plane's room under that ceiling
    let boxes = (b, v.hull);
    let middle = hang_under(place, v.hull, b, false, &c.own, boom.headroom);
    let tail = (c.over.tail || middle.room < ROOM_MIN).then(|| hang_under(place, v.hull, b, true, &c.own, boom.headroom));
    let tail_room = tail.as_ref().map_or(0.0, |t| t.room);
    let cut = c.over.step(middle.room, tail_room, dt);
    if cut {
        if log {
            println!("t={now:.3} vehicle camera: the view cuts to hang over the hummer's {}: the room under a ceiling over its middle {:.2} m, over its tail {:.2} m",
                     if c.over.tail { "tail" } else { "middle" }, middle.room, tail_room);
        }
        (c.rig, c.clear) = (camera::Rig::default(), None);
    }
    let hang = match tail {
        Some(t) if c.over.tail => t,
        _ => middle,
    };
    c.top = hang.ceiling.map_or(f32::INFINITY, |y| y - VIEW_NEAR);
    // the boom ducked under that ceiling (`duck_for`): as it is on the first frame and a cut's, else deeper by DUCK_IN; and back up by
    // DUCK_OUT only while the higher view (the wanted pivot, the shallower duck) has at least the room the view has now (the rig's
    // pivot, the duck as it is: the wall test's at both), else the duck and the pivot's height are held (a hummer driven out from
    // under sdm_e10's dropship has its flank over it, and the rising pivot and boom met it: r2_e10a, t 3.67 to 4.5)
    let (yaw, look) = (super::turrets::wrap(c.heading + c.look.x), c.look.y);
    let turn_at = |duck: f32| Quat::from_rotation_y(yaw) * Quat::from_rotation_x((base + duck + look).clamp(PITCH_DOWN, PITCH_UP));
    let duck = duck_for(hang.ceiling, hang.pivot, base, boom.distance);
    let mut cap = hang.cap;
    if first || cut {
        c.duck = duck;
    } else if duck >= c.duck {
        c.duck += (duck - c.duck) * lag_share(dt, DUCK_IN);
    } else if dt > 0.0 {
        let was = c.rig.hang().0;
        let room = |p: Vec3, d: f32| camera::wall_test_in(p, turn_at(d) * Vec3::Z, boom.distance, &c.own, &STEPS, FLOOR).0;
        if room(hang.pivot, duck) >= room(was, c.duck) {
            c.duck += (duck - c.duck) * lag_share(dt, DUCK_OUT);
        } else {
            cap = cap.min(was.y.max(hang.top + SIGHT_ROOM));
        }
    }
    if (c.duck - duck).abs() < LOOK_REST {
        c.duck = duck;
    }
    let turn = turn_at(c.duck);
    let rules = camera::ChaseRules { own: &c.own, steps: &STEPS, floor: FLOOR, ceiling: cap, sight: &|p, d, l| sight_room(p, d, l, &c.own) };
    camera::follow_chase(&mut c.rig, hang.pivot, turn, Vec3::Z * boom.distance, dt, &rules);
    c.placed = true;
    let (hung, _, _, _, wall) = c.rig.hang();
    // (the wall test's floor is where the game's camera goes when no step is clear, whatever stands there: kept in the pivot's sight)
    let boomed = if wall == camera::Wall::Floor { in_sight(hung, c.rig.at, &c.own).0 } else { c.rig.at };
    let (eye, out) = out_of_hull(boomed, place, boxes, hung, c.top, &c.own);
    // (an eye the guard couldn't put clear of the hull: the last clear one while it may be held, `hold`)
    let (eye, held) = hold(eye, &mut c.clear, hung, boom.distance, |p| clear_of(p, place, boxes), |k| in_sight(hung, k, &c.own).1);
    let chase = (eye, c.rig.turn);
    // the blend in from the body's view, kept in sight of the pivot and guarded as the chase is; a start too far off, or out of
    // the pivot's sight, cuts
    let mut cut = "";
    if first {
        if let Some(f) = c.from {
            if f.0.distance(chase.0) > BLEND_REACH {
                (c.from, cut) = (None, "the body's view too far off");
            } else if !in_sight(hung, f.0, &c.own).1 {
                (c.from, cut) = (None, "the body's view out of the pivot's sight");
            }
        }
    }
    // (#1002: nor does the chase blend in from the view on foot behind the eyes in the seat, or under them later)
    if seat.is_some() {
        (c.from, cut) = (None, "the first-person view's");
    }
    let blend = c.from.map(|f| {
        c.blend += dt;
        (f, c.blend / BLEND_IN)
    });
    let (at, turn) = match blend {
        Some((f, t)) if t < 1.0 => {
            let (at, turn) = blended(f, chase, t);
            (out_of_hull(in_sight(hung, at, &c.own).0, place, boxes, hung, c.top, &c.own).0, turn)
        }
        _ => {
            c.from = None;
            chase
        }
    };
    // (#1002: the picture from the eyes in the seat, the chase's kept behind it)
    let (at, turn) = seat.map_or((at, turn), |seat| c.eyes.step(&player, v, s.craft, seat, dt));
    // (a gunner's own view was the picture, #679: a ride left from its seat has no view of the ride's to blend back from; nor has one left
    // from the eyes in the seat, #1002)
    c.last = if gunner || seat.is_some() { None } else { Some((at, turn)) };
    c.picture = shown && blend.is_none_or(|(_, t)| t >= 1.0);
    vehicles::set_listener(if gunner { None } else { Some(at) });
    if first && std::env::var("BF_VEHICLE_LOG").is_ok() {
        let (_, _, _, distance, wall) = c.rig.hang();
        println!("t {now:.2}: {} view: eye {at:.3}, look {:.3}, pivot {:.3}, boom {distance:.3} ({wall:?}) of {}, {} from the body's view, field of view {:.2} degrees \
                  (vertical); the wall test leaves out objects {:?}", vehicles::name_of(v.name), turn * Vec3::NEG_Z, hang.pivot, boom.distance,
                 if blend.is_some() { format!("blending over {BLEND_IN} s") } else { format!("cut ({cut})") }, FOV_Y.to_degrees(), c.own);
    }
    if log && now >= c.log_at {
        c.log_at = now + LOG_EVERY;
        if seat.is_some() {
            println!("t={now:.3} vehicle camera: {} at {:.3}, {}", vehicles::name_of(v.name), place.w_axis.truncate(), c.eyes.told(v));
        } else if view.in_seat().is_some() {
            println!("t={now:.3} vehicle camera: {} at {:.3}, {}", vehicles::name_of(v.name), place.w_axis.truncate(), super::vehicle_eyes::told_aiming(&player, v));
        } else {
            log_line(now, v, place, c, (hang.pivot, hang.ceiling), (at, out, held), blend.map_or(1.0, |(_, t)| smooth(t)));
        }
    }
    if !shown {
        // (#1002: the view of one who aims from the eyes in his seat, carried on with the hummer: `follow_camera` wrote it before the drive)
        if let (Some((eye, heading)), false, Ok((mut tr, _))) = (view.in_seat(), other, cam.single_mut()) {
            let (gone, turned) = super::vehicle_eyes::carried(&player, v, eye, heading);
            tr.translation += gone;
            tr.rotation = Quat::from_rotation_y(turned) * tr.rotation;
        }
        return;
    }
    let Ok((mut tr, mut projection)) = cam.single_mut() else { return };
    let (near, out) = if seat.is_some() { (first_person::NEAR, view.out()) } else { (VIEW_NEAR, Vec3::ZERO) };
    *tr = Transform::from_translation(at + turn * out).with_rotation(turn);
    if let Projection::Perspective(pp) = projection.as_mut() {
        if (pp.fov - FOV_Y).abs() > 1e-4 {
            pp.fov = FOV_Y;
        }
        if pp.near != near {
            pp.near = near;
        }
    }
}

/// BF_CAMERA_LOG's line for the ride's view at sim time `now` (`place_view`): the hummer's origin and heading, the chase's heading and
/// how far it lags (degrees), the look-around (degrees), the slope (degrees), the boom's duck under a ceiling (`duck`, degrees), the
/// wanted pivot and the ceiling over it (`ceil`, world y: `-` for none), the pivot the rig hangs from, the eye written, the boom before the wall test (d'), the test's target and the
/// eased distance (d) and its step, the eye in the hummer's frame and how far it is over the roof (the box's top) and behind the
/// tail, the guard's push (`out`, m; `held` when the eye is the last clear one, `clear_of`) and the blend's weight (1 once it is done);
/// `over tail` while the view hangs over the hummer's tail (`ROOM_MIN`).
fn log_line(now: f32, v: &Vehicle, place: Mat4, c: &Chase, (pivot, ceiling): (Vec3, Option<f32>), (at, out, held): (Vec3, f32, bool), weight: f32) {
    let (hung, wanted, target, distance, wall) = c.rig.hang();
    let wall = match wall { camera::Wall::Clear => "1".to_string(), camera::Wall::Step(k) => format!("{k}"), camera::Wall::Floor => "floor".to_string() };
    let heading = heading_of(place).unwrap_or(c.heading);
    let local = place.inverse().transform_point3(at);
    let b = guard_box(v);
    let ceiling = ceiling.map_or("-".to_string(), |y| format!("{y:.3}"));
    println!("t={now:.3} vehicle camera: {} at {:.3} heading {:.1} chase {:.1} lag {:+.1} look {:+.1} {:+.1} slope {:+.1} duck {:.1} want {:.3} ceil {ceiling} piv {:.3} cam {:.3} \
              d' {:.2} target {:.2} d {:.2} wall {wall} local {:.2} over roof {:+.2} behind tail {:+.2} out {:.3}{} blend {:.2}{}",
             vehicles::name_of(v.name), place.w_axis.truncate(), heading.to_degrees(), c.heading.to_degrees(), super::turrets::wrap(heading - c.heading).to_degrees(),
             c.look.x.to_degrees(), c.look.y.to_degrees(), c.slope.to_degrees(), c.duck.to_degrees(), pivot, hung, at, wanted, target, distance, local, local.y - b.hi.y,
             local.z - b.hi.z, out, if held { " held" } else { "" }, weight, if c.over.tail { " over tail" } else { "" });
}

/// The body's follow camera's view `at`, `turn` (play.rs `follow_camera`, its rig hanging from `pivot`; the controlled character
/// `who`) during a hand-back (`BACK`): the ride's last view blended into it over `BLEND_OUT` s (`blended`), kept in the pivot's sight
/// (`in_sight`, the hummer and its cargo left out as the ride's wall test left them) and the hummer left kept out of the picture
/// (`out_of_hull`); and as it was once the blend is done, when there is none, and for a cut (a last view more than `BLEND_REACH` from
/// it, or out of the pivot's sight, on the blend's first frame). A hand-over to another character, or a jump of the body's view (a
/// teleport: more than `camera::CUT_DISTANCE` in a frame, the follow camera's own cut), ends it there. `dt` is the frame's.
pub fn blend_back(at: Vec3, turn: Quat, pivot: Vec3, who: Who, dt: f32) -> (Vec3, Quat) {
    let Ok(mut back) = BACK.lock() else { return (at, turn) };
    let Some(k) = back.as_mut() else { return (at, turn) };
    let log = std::env::var("BF_CAMERA_LOG").is_ok();
    let jumped = k.seen.is_some_and(|s| s.distance(at) > camera::CUT_DISTANCE);
    if k.who != who || jumped {
        if log {
            println!("vehicle camera: the hand-back ends at {:.2} s: {}", k.t, if k.who != who { "another character is controlled" } else { "the body's view jumped" });
        }
        *back = None;
        return (at, turn);
    }
    k.seen = Some(at);
    if k.t == 0.0 && (k.from.0.distance(at) > BLEND_REACH || !in_sight(pivot, k.from.0, &k.own).1) {
        if log {
            println!("vehicle camera: the hand-back cuts: the ride's last view {:.3} is {:.2} m from the body's {at:.3}, or out of its pivot's sight", k.from.0, k.from.0.distance(at));
        }
        *back = None;
        return (at, turn);
    }
    k.t += dt;
    let t = k.t / BLEND_OUT;
    if t >= 1.0 {
        *back = None;
        return (at, turn);
    }
    let (eye, turn) = blended(k.from, (at, turn), t);
    let (seen, _) = in_sight(pivot, eye, &k.own);
    let (eye, out) = out_of_hull(seen, k.vehicle.place(), (guard_box(&k.vehicle), k.vehicle.hull), pivot, k.top, &k.own);
    if log {
        println!("vehicle camera: the hand-back at {:.2} of {BLEND_OUT} s: weight {:.2}, cam {eye:.3} (the body's {at:.3}), pulled in {:.3}, out {out:.3}", k.t, smooth(t),
                 seen.distance(blended(k.from, (at, turn), t).0));
    }
    (eye, turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hull of the real hummer's collision (BF_VEHICLE_LOG on sdm_e10's `fv_hummer_0`: x -1.72..1.73, y 0.01..2.27, z -2.88..2.97).
    fn hull() -> Hull {
        Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) }
    }

    /// The pivot is over the middle of the box, OVER_ROOF over the roof of a level hummer and over the raised corner of a tilted one;
    /// over the tail, over the middle of the back face at the same height.
    #[test]
    fn the_pivot_is_over_the_highest_corner() {
        let at = Vec3::new(10.0, 5.0, -3.0);
        let level = pivot_of(Mat4::from_translation(at), hull(), false);
        assert!((level - (at + Vec3::new(0.005, 2.27 + OVER_ROOF, 0.045))).length() < 1e-4, "{level}");
        let back = pivot_of(Mat4::from_translation(at), hull(), true);
        assert!((back - (at + Vec3::new(0.005, 2.27 + OVER_ROOF, 2.97))).length() < 1e-4, "{back}");
        // nose down 20 degrees (down a slope): the tail's top corner is the highest, 2.27 cos 20 + 2.97 sin 20 = 3.15 over the origin
        let tilted = Mat4::from_rotation_translation(Quat::from_rotation_x(-20f32.to_radians()), at);
        let p = pivot_of(tilted, hull(), false);
        let tail = 2.27 * 20f32.to_radians().cos() + 2.97 * 20f32.to_radians().sin();
        assert!((p.y - (at.y + tail + OVER_ROOF)).abs() < 1e-3, "{p} {tail}");
    }

    /// The frames of a ride at `fps` frames a second for `secs` s, the rooms over the middle and the tail at each sim time given by
    /// `rooms`: the cuts' times (`Over::step`), and where the view hangs at the end.
    fn cuts(fps: f32, secs: f32, rooms: impl Fn(f32) -> (f32, f32)) -> (Vec<f32>, bool) {
        let (mut over, dt, mut at) = (Over::default(), 1.0 / fps, vec![]);
        for k in 0..(secs * fps) as usize {
            let t = k as f32 * dt;
            let (middle, tail) = rooms(t);
            if over.step(middle, tail, dt) {
                at.push(t);
            }
        }
        (at, over.tail)
    }

    /// The view goes over the tail once the middle has had less room than ROOM_MIN for DWELL and the tail has it, and at once on a
    /// ride's first frame; comes back once the middle has ROOM_SLACK more, or the tail has less than ROOM_MIN - ROOM_SLACK and no more
    /// than the middle; never twice within DWELL; and stays over the middle, squeezed, when neither end has the room. The review's
    /// two chains of cuts (a flat ceiling the suspension bobs under, a beam passed at 8 m/s) cut once and not at all.
    #[test]
    fn a_squeezed_middle_hangs_the_view_over_the_tail() {
        let inf = f32::INFINITY;
        for fps in [15.0, 60.0] {
            // (the first frame: at once)
            assert_eq!(cuts(fps, 0.5, |_| (0.2, inf)), (vec![0.0], true));
            assert_eq!(cuts(fps, 0.5, |_| (1.2, inf)), (vec![], false));
            // (neither end has the room: over the middle, squeezed)
            assert_eq!(cuts(fps, 2.0, |_| (0.2, 0.3)), (vec![], false));
            // (the middle short of room from 1 s on: over the tail DWELL later, not before)
            let (at, tail) = cuts(fps, 3.0, |t| (if t < 1.0 { 1.2 } else { 0.2 }, inf));
            assert!(tail && at.len() == 1 && at[0] >= 1.0 + DWELL - 1e-4 && at[0] < 1.0 + DWELL + 1.5 / fps, "{fps}: {at:?}");
            // (back over the middle once it has ROOM_SLACK more than ROOM_MIN; not with less)
            let (at, tail) = cuts(fps, 3.0, |t| (if t < 1.0 { 0.2 } else { ROOM_MIN + ROOM_SLACK - 0.01 }, inf));
            assert!(tail && at == vec![0.0], "{fps}: {at:?}");
            let (at, tail) = cuts(fps, 3.0, |t| (if t < 1.0 { 0.2 } else { ROOM_MIN + ROOM_SLACK }, inf));
            assert!(!tail && at.len() == 2 && (at[1] - 1.0).abs() < 1e-4, "{fps}: {at:?}");
            // (over the tail: it stays while the tail has ROOM_MIN - ROOM_SLACK, or more than the middle; it goes back over the
            // middle when the tail has less than both)
            assert_eq!(cuts(fps, 3.0, |t| (0.2, if t < 1.0 { inf } else { ROOM_MIN - ROOM_SLACK + 0.01 })), (vec![0.0], true));
            assert_eq!(cuts(fps, 3.0, |t| (0.2, if t < 1.0 { inf } else { 0.25 })), (vec![0.0], true));
            let (at, tail) = cuts(fps, 3.0, |t| (0.25, if t < 1.0 { inf } else { 0.2 }));
            assert!(!tail && at.len() == 2 && (at[1] - 1.0).abs() < 1e-4, "{fps}: {at:?}");
            // (a cut back comes no sooner than DWELL after the last: the tail lost 0.1 s after the view went there)
            let (at, tail) = cuts(fps, 3.0, |t| (if t < 1.0 { 1.2 } else { 0.25 }, if t < 1.0 + DWELL + 0.1 { inf } else { 0.2 }));
            assert!(!tail && at.len() == 2 && at[1] - at[0] >= DWELL - 1e-4, "{fps}: {at:?}");
            // a flat ceiling the suspension bobs under: both ends' rooms 0.55 m +- 0.06 at 2 Hz, out of step; one cut at most
            let bob = |t: f32, phase: f32| ROOM_MIN + 0.06 * (std::f32::consts::TAU * 2.0 * t + phase).sin();
            let (at, _) = cuts(fps, 6.0, |t| (if t < 1.0 { 1.2 } else { bob(t, 0.0) }, if t < 1.0 { inf } else { bob(t, 1.5) }));
            assert!(at.len() <= 1, "{fps}: {at:?}");
            // ... and one under it that always leaves the middle short: one cut, to the tail, and it stays
            let (at, tail) = cuts(fps, 6.0, |t| (if t < 1.0 { 1.2 } else { bob(t, 0.0) - 0.07 }, if t < 1.0 { inf } else { bob(t, 1.5) }));
            assert!(tail && at.len() == 1, "{fps}: {at:?}");
            // a beam 2.5 m up passed at 8 m/s: over the middle for 0.1 s, then over the tail (3 m back) 0.37 s later; no cut
            let beam = |t: f32, at: f32| if (at..at + 0.1).contains(&t) { 0.2 } else { inf };
            assert_eq!(cuts(fps, 3.0, |t| (beam(t, 1.0), beam(t, 1.37))), (vec![], false));
        }
    }

    /// An eye inside the grown box is put out through its nearest face: over the roof from just over it, out of the tail from just
    /// behind it; never down through the floor; one outside is left alone. Under a ceiling (`top`) the roof's way, which would put it
    /// in the ceiling, gives way to the next face; with every face over it, it stays. (No world here: every face is in sight.)
    #[test]
    fn the_eye_is_put_out_of_the_hull() {
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(0.7), Vec3::new(3.0, 1.0, 2.0));
        let world = |p: Vec3| place.transform_point3(p);
        let local = |p: Vec3| place.inverse().transform_point3(p);
        let out_of = |p: Vec3, top: f32| out_of_hull(world(p), place, (hull(), hull()), world(Vec3::new(0.0, 2.9, 0.0)), top, &[]);
        // just over the roof, inside the guard
        let (out, d) = out_of(Vec3::new(0.2, 2.4, 0.5), f32::INFINITY);
        assert!((local(out) - Vec3::new(0.2, 2.27 + GUARD, 0.5)).length() < 1e-4 && (d - (2.27 + GUARD - 2.4)).abs() < 1e-4, "{} {d}", local(out));
        // just behind the tail, low: out through the tail
        let (out, _) = out_of(Vec3::new(0.0, 0.5, 3.1), f32::INFINITY);
        assert!((local(out).z - (2.97 + GUARD)).abs() < 1e-4, "{}", local(out));
        // deep inside, low down: not through the floor (the nearest face would be the floor's)
        let (out, _) = out_of(Vec3::new(0.0, 0.05, 0.0), f32::INFINITY);
        assert!(local(out).y >= 0.05 - 1e-4, "{}", local(out));
        // outside: left alone
        let far = world(Vec3::new(0.0, 4.0, 8.0));
        assert_eq!(out_of_hull(far, place, (hull(), hull()), far, f32::INFINITY, &[]), (far, 0.0));
        // a ceiling 2.5 m over the hummer's ground (the box's top and its guard are 2.62): not up into it, out of the nearer side
        let (out, _) = out_of(Vec3::new(0.9, 2.4, 0.5), 1.0 + 2.5);
        assert!((local(out) - Vec3::new(1.73 + GUARD, 2.4, 0.5)).length() < 1e-4, "{}", local(out));
        // a ceiling under the eye already: no face is under it, and it stays
        let at = Vec3::new(0.9, 2.4, 0.5);
        assert_eq!(out_of(at, 1.0 + 2.0).0, world(at));
        // with the drawn model's box over the collision's (the antenna's 2.89 m): an eye over the collision's guard but under the
        // drawn box's is put over that under the sky, and stays under a ceiling that won't have it there (not out of a side)
        let drawn = Hull { lo: Vec3::new(-1.73, 0.0, -2.96), hi: Vec3::new(1.76, 2.89, 2.97) };
        let over = Vec3::new(0.2, 2.7, 0.5);
        let (out, _) = out_of_hull(world(over), place, (drawn, hull()), world(Vec3::new(0.0, 3.5, 0.0)), f32::INFINITY, &[]);
        assert!((local(out).y - (2.89 + GUARD)).abs() < 1e-4, "{}", local(out));
        let (out, d) = out_of_hull(world(over), place, (drawn, hull()), world(Vec3::new(0.0, 3.5, 0.0)), 1.0 + 3.0, &[]);
        assert!(out.distance(world(over)) < 1e-5 && d == 0.0, "{}", local(out));
        // (and it is clear of the hull, where one just over the collision isn't)
        assert!(clear_of(world(over), place, (drawn, hull())) && !clear_of(world(Vec3::new(0.2, 2.4, 0.5)), place, (drawn, hull())));
        // an eye the guard puts out through the back face the drawn model's box shares with the collision's is clear of the hull,
        // wherever the hummer stands and however it is turned (the review's narrow low garage: the round trip through the hummer's
        // frame left it a hair inside about half the time)
        for k in 0..200 {
            let a = k as f32 * 0.37;
            let place = Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, a, 0.02 * a.sin(), 0.03 * a.cos()),
                                                        Vec3::new(40.0 * a.cos(), 17.0 + a.sin(), 60.0 * a.sin()));
            let at = place.transform_point3(Vec3::new(0.3 * a.sin(), 0.8 + 0.5 * a.cos(), 3.1));
            let (out, d) = out_of_hull(at, place, (drawn, hull()), place.transform_point3(Vec3::new(0.0, 3.5, 6.0)), f32::INFINITY, &[]);
            assert!(d > 0.0 && clear_of(out, place, (drawn, hull())), "{k}: {}", place.inverse().transform_point3(out));
        }
    }

    /// The guard's hold (`hold`): a clear eye is written and kept; one the guard couldn't put clear gives way to the kept one while
    /// that is clear of the hull, in the pivot's sight and within DISTANCE of the pivot, else it is written as it is and nothing is
    /// kept, so nothing is held after (the review's round 3 limits). Here the hull is everything under 2 m.
    #[test]
    fn the_last_clear_eye_is_held_within_limits() {
        let pivot = Vec3::new(0.0, 3.5, 0.0);
        let (inside, near, far) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 5.0, 8.0), Vec3::new(0.0, 5.0, 10.5));
        let clear = |p: Vec3| p.y > 2.0;
        let seen = |_: Vec3| true;
        // (a clear eye: written and kept)
        let mut kept = None;
        assert_eq!(hold(near, &mut kept, pivot, DISTANCE, clear, seen), (near, false));
        assert_eq!(kept, Some(near));
        // (one the guard couldn't put clear: the kept one, still kept)
        assert_eq!(hold(inside, &mut kept, pivot, DISTANCE, clear, seen), (near, true));
        assert_eq!(kept, Some(near));
        // (the kept one out of the pivot's sight: the eye as it is, nothing kept, nothing held the next frame)
        assert_eq!(hold(inside, &mut kept, pivot, DISTANCE, clear, |_| false), (inside, false));
        assert_eq!(kept, None);
        assert_eq!(hold(inside, &mut kept, pivot, DISTANCE, clear, seen), (inside, false));
        // (the kept one further than DISTANCE from the pivot: 10.6 m)
        let mut kept = Some(far);
        assert_eq!(hold(inside, &mut kept, pivot, DISTANCE, clear, seen), (inside, false));
        assert_eq!(kept, None);
        // (the kept one the hull has reached)
        let mut kept = Some(Vec3::new(0.0, 1.5, 3.0));
        assert_eq!(hold(inside, &mut kept, pivot, DISTANCE, clear, seen), (inside, false));
        assert_eq!(kept, None);
    }

    /// The boom ducks under a ceiling so the wedge's top stays SIGHT_ROOM under it at the boom's end: none under no ceiling or one
    /// HEADROOM over the pivot (HEADROOM is the wedge's reach behind a level hummer); under sdm_e10's dropship (0.37 m over the
    /// pivot) the view looks 4 degrees up.
    #[test]
    fn the_boom_ducks_under_a_ceiling() {
        let pivot = Vec3::new(14.0, 19.37, -14.9);
        assert_eq!(duck_for(None, pivot, PITCH, DISTANCE), 0.0);
        assert!((HEADROOM - (SIGHT_ROOM + DISTANCE * (camera::WEDGE_TILT - PITCH).sin())).abs() < 0.005, "{HEADROOM}");
        assert!(duck_for(Some(pivot.y + HEADROOM), pivot, PITCH, DISTANCE) < 0.001);
        let duck = duck_for(Some(19.745), pivot, PITCH, DISTANCE);
        assert!((duck - 0.27).abs() < 0.005 && ((PITCH + duck).to_degrees() - 4.0).abs() < 0.1, "{duck}");
        // (the wedge's top at the boom's end, SIGHT_ROOM under the ceiling, whatever the ceiling's height and the chase's pitch)
        for (h, base) in [(0.5, PITCH), (1.0, PITCH), (2.0, PITCH), (1.0, PITCH - 0.1)] {
            let duck = duck_for(Some(pivot.y + h), pivot, base, DISTANCE);
            let top = pivot + Quat::from_rotation_x(base + duck - camera::WEDGE_TILT) * Vec3::Z * DISTANCE;
            assert!((top.y - (pivot.y + h - SIGHT_ROOM)).abs() < 1e-3, "{h} {base}: {top}");
        }
    }

    /// The collision's top over a point: a level box's top; a box tilted nose up 20 degrees, its sloping top over its middle (the
    /// half height over the cosine).
    #[test]
    fn the_top_follows_the_tilted_box() {
        let at = Vec3::new(4.0, 1.0, -2.0);
        let mid = (hull().lo + hull().hi) * 0.5;
        let level = Mat4::from_translation(at);
        assert!((top_over(level, hull(), level.transform_point3(mid)) - (at.y + 2.27)).abs() < 1e-4);
        let tilted = Mat4::from_rotation_translation(Quat::from_rotation_x(20f32.to_radians()), at);
        let centre = tilted.transform_point3(mid);
        let half = (hull().hi.y - hull().lo.y) * 0.5;
        assert!((top_over(tilted, hull(), centre) - (centre.y + half / 20f32.to_radians().cos())).abs() < 1e-4);
    }

    /// The probe finds the first ceiling over it, and not one beside it or higher than its reach; the search stops within SEARCH_TO.
    #[test]
    fn a_ceiling_is_found_over_the_pivot() {
        // a roof's two triangles at y 3.0 over x, z -5..5, and a wall's beside the probe, 1 m off
        let roof = [[Vec3::new(-5.0, 3.0, -5.0), Vec3::new(5.0, 3.0, -5.0), Vec3::new(5.0, 3.0, 5.0)],
                    [Vec3::new(-5.0, 3.0, -5.0), Vec3::new(5.0, 3.0, 5.0), Vec3::new(-5.0, 3.0, 5.0)]];
        let wall = [Vec3::new(1.0, 0.0, -5.0), Vec3::new(1.0, 6.0, -5.0), Vec3::new(1.0, 0.0, 5.0)];
        let from = Vec3::new(0.0, 1.1, 0.0);
        let found = ceiling_among(&[roof[0], roof[1], wall], from, 3.0).expect("the roof");
        // (`convex_meet` counts shapes within about 0.033 m as meeting: the follow camera's closeness)
        assert!(found <= 3.0 && found > 3.0 - 0.04 - SEARCH_TO, "{found}");
        assert_eq!(ceiling_among(&[wall], from, 3.0), None);
        // (a roof past the probe's reach isn't one)
        assert_eq!(ceiling_among(&roof, from, 1.5), None);
        // (the search's answer is clear of what it found, and that close to it)
        let s = clear_up_to(&roof, 3.0, |h| probe(from, h));
        assert!(!roof.iter().any(|t| world::convex_meet(&probe(from, s), t)) && 1.9 - s < 0.04 + SEARCH_TO, "{s}");
    }

    /// The view's boom from the pivot at the chase's pitch keeps the eye over the roof everywhere over the hull, the look-around's
    /// limits included (the reason for OVER_ROOF and PITCH_UP).
    #[test]
    fn the_boom_never_goes_under_the_roof_over_the_hull() {
        let pivot = pivot_of(Mat4::IDENTITY, hull(), false);
        for pitch in [PITCH, PITCH_UP, PITCH_DOWN] {
            let back = Quat::from_rotation_x(pitch) * Vec3::Z;
            for k in 0..=100 {
                let eye = pivot + back * (DISTANCE * k as f32 / 100.0);
                if eye.z <= hull().hi.z {
                    assert!(eye.y > hull().hi.y + 0.1, "pitch {pitch} at {k}%: {eye}");
                }
            }
        }
    }

    /// The heading lags as a first-order lag: a steady turn of 40 degrees a second ends up LAG x 40 degrees behind.
    #[test]
    fn a_steady_turn_is_seen_lag_behind() {
        let (w, dt) = (40f32.to_radians(), 1.0 / 15.0);
        let (mut heading, mut chase) = (0.0f32, 0.0f32);
        for _ in 0..150 {
            heading += w * dt;
            chase += (heading - chase) * lag_share(dt, LAG);
        }
        let lag = (heading - chase).to_degrees();
        // (a sampled lag trails the continuous one's w LAG by half a frame's turn)
        assert!((lag - 40.0 * LAG).abs() < 40.0 * dt, "{lag}");
    }

    /// The look-around holds while LOOK_HOLD runs, then springs back to none, no faster than LOOK_RETURN_RATE; the stick swings it
    /// right and up as the turret's.
    #[test]
    fn the_look_around_springs_back() {
        let dt = 1.0 / 15.0;
        // a full push right for 8 frames: the yaw goes down by STICK_TURN a second
        let mut look = Vec2::ZERO;
        for _ in 0..8 {
            look = swung(look, PITCH, Vec2::new(1.0, 0.0), Vec2::ZERO, dt, 0.0, 1.0);
        }
        assert!((look.x + STICK_TURN * 8.0 * dt).abs() < 1e-4, "{look}");
        // up looks up, held under PITCH_UP over the base
        let up = swung(Vec2::ZERO, PITCH, Vec2::new(0.0, -1.0), Vec2::ZERO, 1.0, 0.0, 1.0);
        assert!((up.y - (PITCH_UP - PITCH)).abs() < 1e-6, "{up}");
        // let go: held for LOOK_HOLD, then most of the way back (under 5% of it left) three LOOK_RETURNs on, and none at all
        // within three seconds
        let held = look;
        let mut still = 0.0;
        while still < 3.0 {
            still += dt;
            look = spring_back(look, still, dt);
            if still <= LOOK_HOLD {
                assert_eq!(look, held);
            }
            if still >= LOOK_HOLD + 3.0 * LOOK_RETURN {
                assert!(look.length() < 0.05 * held.length() + 1e-3, "{look} of {held} at {still}");
            }
        }
        assert_eq!(look, Vec2::ZERO);
        // a half turn comes back at LOOK_RETURN_RATE at most, so it takes over a second
        let (mut look, mut still, mut back_at) = (Vec2::new(std::f32::consts::PI, 0.0), LOOK_HOLD, None);
        while still < 4.0 {
            still += dt;
            let was = look;
            look = spring_back(look, still, dt);
            assert!((was - look).length() <= LOOK_RETURN_RATE * dt + 1e-5, "{was} -> {look}");
            if look.length() < 0.05 * std::f32::consts::PI && back_at.is_none() {
                back_at = Some(still - LOOK_HOLD);
            }
        }
        assert!(back_at.is_some_and(|t| t > 1.0 && t < 2.0), "{back_at:?}");
    }

    /// The swing (#554's test on the look-around's offsets): the stick right turns the view right (the yaw down), up looks up; a mouse
    /// moved right turns it right and down looks down; the inverted setting turns the looks over, not the turn; a half push is an
    /// eighth (cubed); the view's pitch stops at its limits whatever the base; no push leaves it.
    #[test]
    fn the_sticks_and_the_mouse_swing_the_view() {
        let l = swung(Vec2::ZERO, PITCH, Vec2::new(1.0, 0.0), Vec2::ZERO, 0.1, 0.004, 1.0);
        assert!((l.x + STICK_TURN * 0.1).abs() < 1e-6 && l.y == 0.0, "{l}");
        // (up is negative on the pad's y)
        let l = swung(Vec2::ZERO, PITCH, Vec2::new(0.0, -1.0), Vec2::ZERO, 0.1, 0.004, 1.0);
        assert!(l.x == 0.0 && (l.y - STICK_TURN * 0.1).abs() < 1e-6, "{l}");
        let l = swung(Vec2::ZERO, PITCH, Vec2::ZERO, Vec2::new(10.0, 10.0), 0.1, 0.004, 1.0);
        assert!((l.x + 0.04).abs() < 1e-6 && (l.y + 0.04).abs() < 1e-6, "{l}");
        let l = swung(Vec2::ZERO, PITCH, Vec2::ZERO, Vec2::new(10.0, 10.0), 0.1, 0.004, -1.0);
        assert!((l.x + 0.04).abs() < 1e-6 && (l.y - 0.04).abs() < 1e-6, "{l}");
        let l = swung(Vec2::ZERO, PITCH, Vec2::new(0.5, 0.0), Vec2::ZERO, 1.0, 0.004, 1.0);
        assert!((l.x + STICK_TURN * 0.125).abs() < 1e-6, "{l}");
        // (the limits: the base plus the offset held within PITCH_DOWN..PITCH_UP, a slope's base too)
        for base in [PITCH, PITCH - 0.15, PITCH + 0.1] {
            assert!((base + swung(Vec2::ZERO, base, Vec2::new(0.0, 1.0), Vec2::ZERO, 10.0, 0.004, 1.0).y - PITCH_DOWN).abs() < 1e-6);
            assert!((base + swung(Vec2::ZERO, base, Vec2::new(0.0, -1.0), Vec2::ZERO, 10.0, 0.004, 1.0).y - PITCH_UP).abs() < 1e-6);
        }
        assert_eq!(swung(Vec2::new(0.5, 0.1), PITCH, Vec2::ZERO, Vec2::ZERO, 0.1, 0.004, 1.0), Vec2::new(0.5, 0.1));
    }

    /// A blend starts at its first view and ends at its second, smoothly (no step at either end).
    #[test]
    fn a_blend_runs_from_one_view_to_the_other() {
        let a = (Vec3::new(0.0, 2.0, 0.0), Quat::from_rotation_y(0.3));
        let b = (Vec3::new(4.0, 5.0, 10.0), Quat::from_rotation_y(-0.4) * Quat::from_rotation_x(-0.2));
        assert!(blended(a, b, 0.0).0.distance(a.0) < 1e-6);
        assert!(blended(a, b, 1.0).0.distance(b.0) < 1e-5);
        assert!(blended(a, b, 0.05).0.distance(a.0) < 0.1 && blended(a, b, 0.95).0.distance(b.0) < 0.1);
        assert!((smooth(0.5) - 0.5).abs() < 1e-6);
    }

    /// A heading is the front's across the ground; a hummer on its nose has none.
    #[test]
    fn a_hummer_on_its_nose_has_no_heading() {
        let turned = Mat4::from_rotation_y(0.5);
        assert!((heading_of(turned).unwrap() - 0.5).abs() < 1e-5);
        assert!(heading_of(Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2)).is_none());
        assert!((slope_of(Mat4::from_rotation_x(0.3)) - 0.3).abs() < 1e-5);
    }
}
