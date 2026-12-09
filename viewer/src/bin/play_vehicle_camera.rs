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
//!    collision and its drawn model (`guard_box`) as the hummer stands now, tilted or not, and lowered under a ceiling nearer than
//!    that (`under_ceiling`). There it is outside the hull, so the eye, on a boom that goes back and up from it, is outside it too
//!    however far the wall test pulls the boom in. #554's placeholder hung it 1.5 m over the origin, inside the cab: the wall test,
//!    which leaves the hummer's own collision out, pulled the boom in to its 0.4 m floor whenever its wedge met anything else, and
//!    the eye was then inside the hull. What it met on mp8 was the fuel cans standing in `fv_hummer_0`'s bed (objects 304 and 305:
//!    BF_CAMERA_LOG=2's "the wedge meets" lines, 1.7-1.9 m over the ground 2 m behind the origin, through the hard turn of the
//!    PO's report; main's frames 25 to 28 show the hull's insides), so the wall test now leaves out what stands inside the hull as
//!    well (`own_objects`, the objects play_driving.rs's body leaves out of its contacts).
//!  - **The boom** `DISTANCE` straight back in the view's turn, the turn the chase's heading and `PITCH` down (looking at the pivot:
//!    the hummer sits under the middle of the picture, the way ahead over it). The wall test is the follow camera's wedge with finer
//!    steps (`STEPS`, eighths of the boom, where the game's goes 0.75, 0.5 then the floor) and the game's 0.4 m floor; a pull-in
//!    is at once and the way out eased (`camera::follow_chase`).
//!  - **The heading lags** (`lag_share`): the view's heading follows the hummer's by a first-order lag of `LAG` s, so a turn is
//!    seen from outside it (12 to 14 degrees behind at full lock's 40 degrees a second); the pitch follows `SLOPE_FOLLOW` of the
//!    hummer's slope along its front with the same lag, so a slope down lifts the eye off the ground behind it. Reversing, the
//!    view stays behind the hummer's front.
//!  - **The look-around**: the right stick (cubed, `STICK_TURN` at a full push) and the mouse swing the view off the chase's turn,
//!    all the way round and from `PITCH_DOWN` to `PITCH_UP`; `LOOK_HOLD` s after they are let go the swing springs back (`LOOK_RETURN`).
//!  - **Never in the hull** (`out_of_hull`): last, an eye inside the hull's box grown by `GUARD` is put out through its nearest
//!    face (not its floor), whatever put it there: the blends below, a pivot lowered under a ceiling, a hummer on its side.
//!  - **The hand-over**: the ride's first frame starts from the view the body's camera left and blends into the chase's over
//!    `BLEND_IN` s; leaving it with the body set down beside the hummer (A, or a wreck with a door to come out of: `Session::to_body`)
//!    blends from the ride's last view back into the body's follow camera over `BLEND_OUT` s (`blend_back`, which play.rs
//!    `follow_camera` applies to what it writes). Each blend is a smooth step from the one place to the other with the turn
//!    slerped, kept in sight of the pivot of the view it blends into (`in_sight`: the straight way between two views can pass
//!    through a fence or a post neither stands behind) and guarded. A start more than `BLEND_REACH` from the view it blends into,
//!    or out of that view's pivot's sight, cuts instead (BF_TEST_VEHICLE_ENTER into a hummer across the map's fences).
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
/// The boom (m): **invented**. From `OVER_ROOF` over a 2.27 m roof at `PITCH`, the eye is 9.8 m behind and 4.9 m over the
/// hummer's middle: the whole hummer (5.85 m long) in the lower half of the follow camera's field of view, its rear bumper 24
/// degrees under the middle of the picture (the field's half is 27.7).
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
const STICK_TURN: f32 = 2.0;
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
/// How much room a blend's eye keeps from what stands between it and the pivot it is seen from (m, `sight_cone`): **invented**, the
/// near plane's 0.1 and as much again.
const SIGHT_ROOM: f32 = 0.2;
/// BF_CAMERA_LOG's line every this often (s): the follow camera's 20 Hz (play_camera.rs `LOG_EVERY`).
const LOG_EVERY: f32 = 0.05;

/// The ride's view (`Session::chase`, play_vehicles.rs): the follow camera's rig and what the chase keeps from frame to frame. Made
/// with the session, placed from its first frame (`place_view`).
pub(super) struct Chase {
    /// the follow camera's rig on the pivot (`camera::follow_chase`), a new one cut on its first frame
    rig: camera::Rig,
    /// the heading the view hangs behind (radians, the player's yaw convention: heading (-sin, -cos)): the hummer's, lagged (`LAG`)
    heading: f32,
    /// the slope the pitch follows (radians, nose up positive), lagged as the heading
    slope: f32,
    /// the look-around off the chase's turn (yaw, pitch; radians) and how long the right stick and the mouse have been still (s)
    look: Vec2,
    still: f32,
    /// the placed objects the wall test leaves out: the hummer's own and what stood inside its box at the ride's first frame
    /// (`own_objects`)
    own: Vec<u32>,
    /// the blend in: the view the body's camera left, and how long it has run (s); None once it is done, or for a cut
    from: Option<(Vec3, Quat)>,
    blend: f32,
    /// the view last written (the hand-back's start, `blend_back`)
    last: Option<(Vec3, Quat)>,
    /// the first frame has been placed
    placed: bool,
    /// BF_CAMERA_LOG's next line (sim time)
    log_at: f32,
}

impl Default for Chase {
    fn default() -> Self {
        Chase { rig: camera::Rig::default(), heading: 0.0, slope: 0.0, look: Vec2::ZERO, still: 0.0, own: vec![], from: None, blend: 0.0, last: None,
                placed: false, log_at: 0.0 }
    }
}

/// The hand-back's blend (`blend_back`): the ride's last view, how long the blend has run (s), the hummer left (its box is
/// guarded through the blend, as the ride's view was) and the objects the ride's wall test left out (`Chase::own`), which the
/// blend's sight line leaves out too.
struct Back {
    from: (Vec3, Quat),
    t: f32,
    vehicle: Vehicle,
    own: Vec<u32>,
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
fn lag_share(dt: f32, t: f32) -> f32 {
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

/// The point the view hangs from over a hummer at `place` with box `b` (`guard_box`): over the middle of the box, `OVER_ROOF` over
/// its highest corner as it stands now (a tilted hummer's corner rises, and the pivot with it).
fn pivot_of(place: Mat4, b: Hull) -> Vec3 {
    let top = corners(place, b).iter().map(|c| c.y).fold(f32::MIN, f32::max);
    let mid = place.transform_point3((b.lo + b.hi) * 0.5);
    Vec3::new(mid.x, top + OVER_ROOF, mid.z)
}

/// `pivot` lowered under a ceiling nearer the roof: the follow camera's wedge (`camera::wall_test_in`, with the objects `own` left
/// out) straight up from the top of box `b` at the pivot's x and z to the pivot, which comes down to the room it leaves.
fn under_ceiling(pivot: Vec3, place: Mat4, b: Hull, own: &[u32]) -> Vec3 {
    let roof = place.transform_point3(Vec3::new((b.lo.x + b.hi.x) * 0.5, b.hi.y, (b.lo.z + b.hi.z) * 0.5)).y;
    let rise = pivot.y - roof;
    if rise <= 0.0 {
        return pivot;
    }
    let (room, _) = camera::wall_test_in(Vec3::new(pivot.x, roof, pivot.z), Vec3::Y, rise, own, &STEPS, 0.0);
    Vec3::new(pivot.x, roof + room.clamp(0.0, rise), pivot.z)
}

/// The eye `at` kept out of a hummer at `place` with box `b` grown by `GUARD`: one inside is put out through the nearest face of the
/// grown box (its top, its sides or its ends; not its floor, under which the ground is). The eye and how far it was moved (0: it was
/// out).
fn out_of_hull(at: Vec3, place: Mat4, b: Hull) -> (Vec3, f32) {
    let (scale, rot, origin) = place.to_scale_rotation_translation();
    let p = rot.inverse() * (at - origin);
    let (lo, hi) = (b.lo * scale - Vec3::splat(GUARD), b.hi * scale + Vec3::splat(GUARD));
    if p.cmplt(lo).any() || p.cmpgt(hi).any() {
        return (at, 0.0);
    }
    let ways = [(hi.y - p.y, Vec3::Y), (p.x - lo.x, Vec3::NEG_X), (hi.x - p.x, Vec3::X), (p.z - lo.z, Vec3::NEG_Z), (hi.z - p.z, Vec3::Z)];
    let (d, n) = ways.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, Vec3::Y));
    (origin + rot * (p + n * d), d)
}

/// The thin pyramid from `pivot` to a square `SIGHT_ROOM` either way round the point `d` along `dir` from it, `SIGHT_ROOM` past it:
/// the sight line from a pivot to an eye, with the room the eye's near plane takes round it.
fn sight_cone(pivot: Vec3, dir: Vec3, d: f32) -> [Vec3; 5] {
    let side = dir.any_orthonormal_vector();
    let up = dir.cross(side);
    let end = pivot + dir * (d + SIGHT_ROOM);
    [pivot, end + side * SIGHT_ROOM, end - side * SIGHT_ROOM, end + up * SIGHT_ROOM, end - up * SIGHT_ROOM]
}

/// The eye `at` kept in sight of `pivot`: as it is if nothing of the world but the objects `own` stands between them (`sight_cone`
/// against the follow camera's world, `Arena::hull_triangles_except_all`), else pulled in toward the pivot to the first of `STEPS` of
/// the way that is clear, to the pivot itself if none is. The eye, and whether it was in sight.
fn in_sight(pivot: Vec3, at: Vec3, own: &[u32]) -> (Vec3, bool) {
    let gap = at - pivot;
    let d = gap.length();
    let Some(a) = world::arena().filter(|_| d > 1e-4) else { return (at, true) };
    let dir = gap / d;
    let tris = a.hull_triangles_except_all(&sight_cone(pivot, dir, d), own);
    if tris.is_empty() {
        return (at, true);
    }
    for &k in &STEPS {
        let cone = sight_cone(pivot, dir, d * k);
        if !tris.iter().any(|t| world::convex_meet(&cone, t)) {
            return (pivot + dir * (d * k), false);
        }
    }
    (pivot, false)
}

/// The heading (radians, the player's yaw convention) of a hummer at `place`: its front's (local -z) across the ground. None for one
/// standing on its nose or its tail.
fn heading_of(place: Mat4) -> Option<f32> {
    let f = place.transform_vector3(Vec3::NEG_Z);
    (Vec2::new(f.x, f.z).length() > 0.1 * f.length()).then(|| vehicles::heading_yaw(f))
}

/// The slope of a hummer at `place` (radians): its front's angle over level, nose up positive.
fn slope_of(place: Mat4) -> f32 {
    place.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin()
}

/// The placed objects the ride's wall test leaves out: hummer `v`'s own and what stands inside its hull (`Arena::objects_within`, the
/// cargo play_driving.rs's body leaves out of its contacts: `CARGO_SLACK`).
fn own_objects(v: &Vehicle) -> Vec<u32> {
    let mut own = vec![v.object as u32];
    if let Some(a) = world::arena() {
        own.extend(a.objects_within(v.place(), v.hull.lo, v.hull.hi, super::driving::CARGO_SLACK, v.object as u32));
    }
    own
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
/// `LOOK_HOLD` runs, then a first-order return of `LOOK_RETURN` s to none.
fn spring_back(look: Vec2, still: f32, dt: f32) -> Vec2 {
    if still <= LOOK_HOLD {
        return look;
    }
    let left = look * (1.0 - lag_share(dt, LOOK_RETURN));
    if left.length() < LOOK_REST { Vec2::ZERO } else { left }
}

/// The view `t` of the way from `from` to `to` (a smooth step, `smooth`): the place lerped, the turn slerped.
fn blended(from: (Vec3, Quat), to: (Vec3, Quat), t: f32) -> (Vec3, Quat) {
    let w = smooth(t);
    (from.0.lerp(to.0, w), from.1.slerp(to.1, w).normalize())
}

/// The ride's view, after the take-over and the drive: the chase (see the module notes), the guard, the blend in; written to the
/// camera unless a cutscene's camera, the test tools' free camera or the editor's flight is the picture. On the frame the ride is
/// left (`Session::ending`) nothing is written (the camera is what the frame has made of it, or the last frame's), and a ride left
/// with the body set down beside the hummer starts the hand-back (`BACK`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn place_view(mut ctl: ResMut<VehicleControl>, time: Res<Time>, player: Res<Player>, mut pad: ResMut<Pad>, settings: Res<Settings>,
                         (keys, buttons, motion, windows, pads): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>,
                                                                  Query<&Window, With<PrimaryWindow>>, Query<&Gamepad>),
                         mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
                         cutscenes: Res<script::Cutscenes>, tools: Res<testtools::Tools>, editor: Res<editor::Editor>) {
    let Some(s) = ctl.session.as_mut() else { return };
    let now = player.sim_time;
    let shown = !(cutscenes.camera_shown(now) || tools.freecam.is_some() || editor.flying());
    let log = std::env::var("BF_CAMERA_LOG").is_ok();
    if s.ending {
        // the hand-back: from the last view written to the body's follow camera, which play.rs `follow_camera` writes from the
        // next frame on (`blend_back`); once (the session goes next frame)
        if let Some(from) = s.chase.last.take().filter(|_| s.to_body) {
            if log {
                println!("t={now:.3} vehicle camera: {} left, the view blends back to the body's over {BLEND_OUT} s from {:.3}", vehicles::name_of(s.vehicle.name), from.0);
            }
            if let Ok(mut b) = BACK.lock() {
                *b = Some(Back { from, t: 0.0, vehicle: s.vehicle.clone(), own: s.chase.own.clone() });
            }
        }
        return;
    }
    let dt = frame_dt(&time);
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
    let base = PITCH + SLOPE_FOLLOW * c.slope;
    // the look-around: swung by the right stick and the mouse, back to none once they have been still a while (not read under a
    // pause or a cutscene)
    if dt > 0.0 && !script::in_cutscene() {
        let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
        let (stick, mouse) = pad.look(now, &keys, &buttons, &motion, captured, &pads);
        let moved = stick != Vec2::ZERO || mouse != Vec2::ZERO;
        c.look = swung(c.look, base, stick, mouse, dt, settings.mouse_turn(), pause_menu::AimInvert(settings.aim_invert).sign());
        c.still = if moved { 0.0 } else { c.still + dt };
        c.look = spring_back(c.look, c.still, dt);
    }
    let yaw = super::turrets::wrap(c.heading + c.look.x);
    let pitch = (base + c.look.y).clamp(PITCH_DOWN, PITCH_UP);
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    let pivot = under_ceiling(pivot_of(place, b), place, b, &c.own);
    camera::follow_chase(&mut c.rig, pivot, turn, Vec3::Z * DISTANCE, dt, &c.own, &STEPS, FLOOR);
    c.placed = true;
    let hung = c.rig.hang().0;
    let (eye, out) = out_of_hull(c.rig.at, place, b);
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
    let blend = c.from.map(|f| {
        c.blend += dt;
        (f, c.blend / BLEND_IN)
    });
    let (at, turn) = match blend {
        Some((f, t)) if t < 1.0 => {
            let (at, turn) = blended(f, chase, t);
            (out_of_hull(in_sight(hung, at, &c.own).0, place, b).0, turn)
        }
        _ => {
            c.from = None;
            chase
        }
    };
    c.last = Some((at, turn));
    vehicles::set_listener(Some(at));
    if first && std::env::var("BF_VEHICLE_LOG").is_ok() {
        let (_, _, _, distance, wall) = c.rig.hang();
        println!("t {now:.2}: {} view: eye {at:.3}, look {:.3}, pivot {pivot:.3}, boom {distance:.3} ({wall:?}) of {DISTANCE}, {} from the body's view, field of view {:.2} degrees \
                  (vertical); the wall test leaves out objects {:?}", vehicles::name_of(v.name), turn * Vec3::NEG_Z,
                 if blend.is_some() { format!("blending over {BLEND_IN} s") } else { format!("cut ({cut})") }, FOV_Y.to_degrees(), c.own);
    }
    if log && now >= c.log_at {
        c.log_at = now + LOG_EVERY;
        log_line(now, v, place, c, pivot, (at, out), blend.map_or(1.0, |(_, t)| smooth(t)));
    }
    if !shown {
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

/// BF_CAMERA_LOG's line for the ride's view at sim time `now` (`place_view`): the hummer's origin and heading, the chase's heading and
/// how far it lags (degrees), the look-around (degrees), the slope (degrees), the pivot the rig hangs from, the eye written, the boom
/// before the wall test (d'), the test's target and the eased distance (d) and its step, the eye in the hummer's frame and how far
/// it is over the roof (the box's top) and behind the tail, the guard's push (`out`, m) and the blend's weight (1 once it is done).
fn log_line(now: f32, v: &Vehicle, place: Mat4, c: &Chase, pivot: Vec3, (at, out): (Vec3, f32), weight: f32) {
    let (hung, wanted, target, distance, wall) = c.rig.hang();
    let wall = match wall { camera::Wall::Clear => "1".to_string(), camera::Wall::Step(k) => format!("{k}"), camera::Wall::Floor => "floor".to_string() };
    let heading = heading_of(place).unwrap_or(c.heading);
    let local = place.inverse().transform_point3(at);
    let b = guard_box(v);
    println!("t={now:.3} vehicle camera: {} at {:.3} heading {:.1} chase {:.1} lag {:+.1} look {:+.1} {:+.1} slope {:+.1} want {:.3} piv {:.3} cam {:.3} d' {:.2} target {:.2} d {:.2} wall {wall} \
              local {:.2} over roof {:+.2} behind tail {:+.2} out {:.3} blend {:.2}",
             vehicles::name_of(v.name), place.w_axis.truncate(), heading.to_degrees(), c.heading.to_degrees(), super::turrets::wrap(heading - c.heading).to_degrees(),
             c.look.x.to_degrees(), c.look.y.to_degrees(), c.slope.to_degrees(), pivot, hung, at, wanted, target, distance, local, local.y - b.hi.y, local.z - b.hi.z, out, weight);
}

/// The body's follow camera's view `at`, `turn` (play.rs `follow_camera`, its rig hanging from `pivot`) during a hand-back (`BACK`):
/// the ride's last view blended into it over `BLEND_OUT` s (`blended`), kept in the pivot's sight (`in_sight`, the hummer and its
/// cargo left out as the ride's wall test left them) and the hummer left kept out of the picture (`out_of_hull`); and as it was once
/// the blend is done, when there is none, and for a cut (a last view more than `BLEND_REACH` from it, or out of the pivot's sight,
/// on the blend's first frame). `dt` is the frame's.
pub fn blend_back(at: Vec3, turn: Quat, pivot: Vec3, dt: f32) -> (Vec3, Quat) {
    let Ok(mut back) = BACK.lock() else { return (at, turn) };
    let Some(k) = back.as_mut() else { return (at, turn) };
    let log = std::env::var("BF_CAMERA_LOG").is_ok();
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
    let (eye, out) = out_of_hull(seen, k.vehicle.place(), guard_box(&k.vehicle));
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

    /// The pivot is over the middle of the box, OVER_ROOF over the roof of a level hummer and over the raised corner of a tilted one.
    #[test]
    fn the_pivot_is_over_the_highest_corner() {
        let at = Vec3::new(10.0, 5.0, -3.0);
        let level = pivot_of(Mat4::from_translation(at), hull());
        assert!((level - (at + Vec3::new(0.005, 2.27 + OVER_ROOF, 0.045))).length() < 1e-4, "{level}");
        // nose down 20 degrees (down a slope): the tail's top corner is the highest, 2.27 cos 20 + 2.97 sin 20 = 3.15 over the origin
        let tilted = Mat4::from_rotation_translation(Quat::from_rotation_x(-20f32.to_radians()), at);
        let p = pivot_of(tilted, hull());
        let tail = 2.27 * 20f32.to_radians().cos() + 2.97 * 20f32.to_radians().sin();
        assert!((p.y - (at.y + tail + OVER_ROOF)).abs() < 1e-3, "{p} {tail}");
    }

    /// An eye inside the grown box is put out through its nearest face: over the roof from just over it, out of the tail from just
    /// behind it; never down through the floor; one outside is left alone.
    #[test]
    fn the_eye_is_put_out_of_the_hull() {
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(0.7), Vec3::new(3.0, 1.0, 2.0));
        let world = |p: Vec3| place.transform_point3(p);
        let local = |p: Vec3| place.inverse().transform_point3(p);
        // just over the roof, inside the guard
        let (out, d) = out_of_hull(world(Vec3::new(0.2, 2.4, 0.5)), place, hull());
        assert!((local(out) - Vec3::new(0.2, 2.27 + GUARD, 0.5)).length() < 1e-4 && (d - (2.27 + GUARD - 2.4)).abs() < 1e-4, "{} {d}", local(out));
        // just behind the tail, low: out through the tail
        let (out, _) = out_of_hull(world(Vec3::new(0.0, 0.5, 3.1)), place, hull());
        assert!((local(out).z - (2.97 + GUARD)).abs() < 1e-4, "{}", local(out));
        // deep inside, low down: not through the floor (the nearest face would be the floor's)
        let (out, _) = out_of_hull(world(Vec3::new(0.0, 0.05, 0.0)), place, hull());
        assert!(local(out).y >= 0.05 - 1e-4, "{}", local(out));
        // outside: left alone
        let far = world(Vec3::new(0.0, 4.0, 8.0));
        assert_eq!(out_of_hull(far, place, hull()), (far, 0.0));
    }

    /// The view's boom from the pivot at the chase's pitch keeps the eye over the roof everywhere over the hull, the look-around's
    /// limits included (the reason for OVER_ROOF and PITCH_UP).
    #[test]
    fn the_boom_never_goes_under_the_roof_over_the_hull() {
        let pivot = pivot_of(Mat4::IDENTITY, hull());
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

    /// The look-around holds while LOOK_HOLD runs, then springs back to none; the stick swings it right and up as the turret's.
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
