//! Vehicles (#1002, under the vehicles epic #552): the first-person view from a vehicle's seats. With the view on (play_first_person.rs:
//! P, or the First-Person View setting) the player sees from the eyes of the body in the seat: the hummer's driver's, its front passenger's
//! and its two bed riders', and the chopper's pilot's. Getting in goes to those eyes, getting out back to the ones on foot, looking on the same
//! way, and P switches between them and the third person's view from any seat.
//!
//! **Nothing of it is the game's**: it has no first-person camera and nobody rides its vehicles. Every rule and number here is Reloaded's
//! own, and the fits say what they were fitted to.
//!
//!  - **Where the eyes are** (`local`): a fixed place in the vehicle, not the head's own as it is posed, which goes round with each glance of
//!    the idle and bobs with its breath. Each body has its own, measured as it first sits on a chair (play_vehicle_cab_pose.rs
//!    `Sitter::eyes`: Hawk's are 0.2 m under Tex's), held within the room its seat has for them (`Room`): high and far enough ahead to see
//!    the road over the dashboard, clear of the roof. They turn about the neck as one looks round (`NECK`).
//!  - **Two kinds of seat.** The driver and the pilot (and a rider who rides hidden) only look round: `Eyes`, placed by
//!    play_vehicle_camera.rs `place_view` after the drive, where the chase's view would be, on the same controls: the right stick and the
//!    mouse swing it within `Limits`, and it comes back to the front once they are let go, as the chase does. The riders who shoot
//!    (play_vehicle_gunners.rs `gunners_seat`) aim with it: it is the follow camera at their eyes (play.rs `follow_camera`), as on foot, so the
//!    crosshair, the lock, the scope and the shots see it where it is, and their aim turns with the hummer (`seated`).
//!  - **While the player's orders are blocked** (play_script.rs `blocks_orders`: a squad deathmatch's round-end banner, the score board) every
//!    seat's view stays where it was, as on foot: the look round isn't read and doesn't come back to the front (play_vehicle_camera.rs
//!    `place_view`), and the riders who shoot keep the view of their aim, and its crosshair (play_vehicle_gunners.rs `own_view`).
//!  - **In the bed** the gun is held up all the time (`armed`), and the upper body turns to where one looks (play_vehicle_seated.rs
//!    `turn_hips`). The eyes are on its neck (play_vehicle_seated.rs `neck`), so they go round the hips with it.
//!  - **The front passenger leaning out of its window** (play_vehicle_seated.rs `leant`) takes the eyes along on its neck too, out through the
//!    window (`RAIL`), and back in. Only out there does it see far behind it (`limits`).
//!  - **The horizon** (`Calm`): the place is the vehicle's to the millimetre, so that nothing of the interior is cut open; the turn is the
//!    vehicle's too, but calmed. In a hummer the view goes up and down with the slope and leans half as far as the hummer leans, and both
//!    follow over a quarter of a second, so that bumps and hard landings move the cab round the player and not the world. In a chopper it is
//!    fixed to the craft: the cockpit stands still and the horizon tilts, as in the product owner's draft of its HUD (#1036, 1A).
//!    BF_SEAT_HORIZON sets both, to look at the others.
//!  - **The windows** are clear to whoever looks out of them so (play_interior.rs `look_out`).
//!  - **The body** (play_first_person.rs `headless`): the head and the neck are cut out of what is drawn, as on foot, and the rest is left as
//!    the seat has it: no arms are moved into the picture, and his hands are on the wheel or the sticks.
//!
//! **Where it runs.** No system of its own (a system added to a schedule can reorder its others: docs/testtools/captures.md):
//! play.rs `follow_camera` asks `seated` through play_first_person.rs `begin_seat`, and play_vehicle_camera.rs `place_view` has the rest.
//!
//! Test hooks: play_first_person.rs's (BF_FIRST_PERSON, BF_TEST_FIRST_PERSON, BF_FIRST_PERSON_OUT) work in a seat too;
//! BF_SEAT_HORIZON=<slope>,<lean>,<s> is how much of the vehicle's slope and lean the view takes (0 to 1) and how long it takes to follow, in
//! both craft (`0,0,0` a level horizon, `1,1,0` a view fixed to the vehicle); BF_CAMERA_LOG logs the view (`told`). BF_TEST_RSTICK and
//! BF_TEST_MOUSE look round. The rest are the rides' own: docs/play/vehicles.md, "The view from the seats (#1002)".

use std::f32::consts::PI;

use bf_viewer::ship_rooms::seats::EYES;

use super::ship_kit::Model;
use super::vehicle_camera::{heading_of, lag_share, spring_back, STICK_TURN};
use super::vehicle_gunners;
use super::vehicle_riders::{self, Seat};
use super::vehicle_seated;
use super::vehicles::{Craft, Session, Vehicle};
use super::*;

/// How far ahead of the neck the eyes are (m): they go round it by as much as the head turns. A person's, to the centimetre; every body's
/// alike, as the head that would show the difference is cut out.
const NECK: f32 = 0.1;
/// How far out of its window (0 to 1, play_vehicle_seated.rs `leant`) a front passenger's eyes are its body's own, from the seat's `Room` at 0.
/// **Reloaded's own**: soon, as the body is between it and the window until then.
const ON_ITS_NECK: f32 = 0.4;
/// The highest the eyes go on their way out through the front passenger's window (m, the hummer's frame), and from how far out over its
/// middle line on they may be higher, by twice as much as they are further out: 0.09 m under the opening's upper rail, whose underside is
/// 2.17 up at x 1.24 to 1.36 (play_vehicle_cab_design.rs), and past it by the near plane's reach.
const RAIL: (f32, f32) = (2.08, 1.45);

/// Where the eyes of one on a chair may be (m, the vehicle's frame): how high, and how far along. A body's own (play_vehicle_seated.rs
/// `eyes`) are moved to the nearest place within it. Short of the eyes of the Ferals, whose heads hang ahead of their chests, by no more than
/// a few cm: further back, they would look to the side through their own shoulders.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Room {
    up: (f32, f32),
    along: (f32, f32),
}

/// The cab's two seats': **fits**. Up: from where the road is seen over the windscreen's foot (1.86 up and 0.7 m ahead) from 10 m on, over
/// the bonnet, to 0.17 m under the roof's lining (2.25) and 0.1 under the lamp and the hatch's handle. Along: short of the wheel's hands, and
/// clear of the seat's back.
const CAB: Room = Room { up: (2.0, 2.08), along: (-0.5, -0.3) };
/// The cockpit's: **a fit**. Everybody's own are near it; the canopy's glass is 0.45 m over it, and the gun sight's pane 1.25 ahead.
const COCKPIT: Room = Room { up: (3.88, 4.02), along: (-5.46, -5.05) };
/// A ship's seat's, in the seat's own frame (`bf_viewer::ship_rooms::seats`: over its deck, and ahead of the hips): **a fit**. Nothing but the
/// chair is near a sitter's head there, so it is what keeps the eyes off the chair's back and short of the desks.
const SHIP: Room = Room { up: (1.3, 1.6), along: (-0.4, -0.1) };
/// The same of the seats right at a ship's windscreen, the two pilots' of the Phoenix and the Atlas's pilot's: **a fit**, for the ground to be seen
/// over its foot and the sky under its top by everybody. In the Phoenix the tops of the consoles would be 12 degrees under the horizon for Hawk's own
/// eyes, 1.3 up, and hide the ground behind them; here they are at 19 for her, at 23 for Tex (1.49 up) and at 26 for Brutus (1.46 up, the furthest ahead of
/// the four), at the foot of the picture for each, and the top of the window is 13 to 17 over the horizon. In the Atlas one sees, over her nose, from 9
/// degrees under it to 16 over it at the lower end and from 10 to 12 at the upper.
const WINDSCREEN: Room = Room { up: EYES.0, along: (-EYES.1.1, -EYES.1.0) };

/// The room the eyes have in `seat`; None in the hummer's bed, which is open, and on the transport's cabin chairs, which only the squad's
/// mates ever sit in (the player never does, #973).
fn room(seat: Seat) -> Option<Room> {
    match seat {
        Seat::Driver | Seat::Front => Some(CAB),
        Seat::Pilot => Some(COCKPIT),
        Seat::Ship(Model::Phoenix, 0 | 1) | Seat::Ship(Model::Atlas, 0) => Some(WINDSCREEN),
        Seat::Ship(..) => Some(SHIP),
        Seat::BackLeft | Seat::BackRight | Seat::Chair(_) => None,
    }
}

/// How far round the view may look from a seat (radians): from the vehicle's front to the left and to the right, and down and up. **Reloaded's
/// own**: about as far as a head and shoulders go, 100 degrees to a side, which has the picture's edge over the seat's back. Further round the
/// big ones (Brutus, the mutants) have their own shoulders across half of it (play_vehicle_cab_fit.rs `every_body_sees_out_of_its_seat`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Limits {
    left: f32,
    right: f32,
    down: f32,
    up: f32,
}

/// `seat`'s limits; None for the riders in the bed, who turn all the way round, and whose pitch, like the front passenger's, is the aim's own
/// (play_camera.rs `pitch_limits`). The front passenger, `leant` of the way out of its window (0 to 1), sees on round to that side, right out
/// as far as it can fire from there (play_vehicle_gunners.rs `LEAN_ARC`: 80 degrees either way of straight out). None too on the transport's
/// cabin chairs, which the player never sits in (#973).
fn limits(seat: Seat, leant: f32) -> Option<Limits> {
    const ROUND: f32 = 1.75;
    const OUT: f32 = 2.97;
    match seat {
        Seat::Driver | Seat::Pilot | Seat::Ship(..) => Some(Limits { left: ROUND, right: ROUND, down: 1.1, up: 0.9 }),
        Seat::Front => Some(Limits { left: ROUND, right: ROUND + (OUT - ROUND) * leant, down: 1.1, up: 0.9 }),
        Seat::BackLeft | Seat::BackRight | Seat::Chair(_) => None,
    }
}

/// Whether the controlled character, seen from its eyes in `seat`, holds its gun up all the time (`Player::fp_ready`): in the bed, where nothing
/// is in its way. (No arms are moved into the picture there, as they are on foot, so a gun is in it as its own clip holds it: Hawk's all the way
/// round, of Flint's rifle and Brutus's gun the end of the barrel or nothing.) In the front seat a gun raised is a lean out of the window
/// (#679), which is the player's to ask for, and the driver and the pilot have their hands full.
pub(super) fn armed(seat: Seat) -> bool {
    matches!(seat, Seat::BackLeft | Seat::BackRight)
}

/// How the view follows its vehicle's tilt: how much of its slope (its front's angle over level) and of its lean (to its side) it takes, 0 to
/// 1, and how long it takes to follow a change of either (s, a first-order lag's). The heading it has at once.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Calm {
    slope: f32,
    lean: f32,
    time: f32,
}

/// A hummer's: the product owner's choice to make, and the calmest of what was tried. On its springs a hummer nods and leans some degrees at
/// one to three swings a second, over every bump and out of every turn; 0.25 s takes most of that out and still has the view on a hill's slope
/// within half a second of the wheels. Of a lean, which on a hillside stays, half: the world and the cab are each as far off upright.
const HUMMER: Calm = Calm { slope: 1.0, lean: 0.5, time: 0.25 };
/// A chopper's: the craft's own turn (see the module notes). Its flight eases its tilt itself (play_chopper.rs).
const CHOPPER: Calm = Calm { slope: 1.0, lean: 1.0, time: 0.0 };

/// How the view follows `craft`'s tilt, or as BF_SEAT_HORIZON has it.
fn calm(craft: Craft) -> Calm {
    static HOOK: std::sync::OnceLock<Option<Calm>> = std::sync::OnceLock::new();
    let hook = *HOOK.get_or_init(|| {
        let v: Vec<f32> = std::env::var("BF_SEAT_HORIZON").ok()?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let &[slope, lean, time] = &v[..] else { return None };
        Some(Calm { slope, lean, time: time.max(0.0) })
    });
    hook.unwrap_or(match craft {
        Craft::Hummer => HUMMER,
        Craft::Chopper => CHOPPER,
    })
}

/// The turn a view asks for from a vehicle turned `craft`, with `calm`'s shares of its slope and its lean. What is taken out of either is in
/// proportion to its sine, so small ones are shared as `Calm` says, and a vehicle on its side is followed further: rolled right round, the
/// view goes round with it with no jump, whichever way up it is. (Both craft take the slope whole. Of a share of it, a hook's, the view jumps
/// as the vehicle's front goes through straight up or down.)
fn asked(craft: Quat, calm: &Calm) -> Quat {
    let front = craft * Vec3::NEG_Z;
    let less_slope = front.cross(Vec3::Y).try_normalize().map_or(Quat::IDENTITY, |across| Quat::from_axis_angle(across, (calm.slope - 1.0) * front.y));
    let turn = less_slope * craft;
    (turn * Quat::from_rotation_z((calm.lean - 1.0) * (turn * Vec3::X).y)).normalize()
}

/// The view's turn a frame after `was`, on its way to `to`: the heading's change at once, and of the tilt's the share `k`.
fn followed(was: Quat, to: Quat, k: f32) -> Quat {
    let off = to * was.inverse();
    // (of the turn between the two, the part about the upright)
    let round = Quat::from_xyzw(0.0, off.y, 0.0, off.w);
    let round = if round.length_squared() > 1e-6 { round.normalize() } else { Quat::IDENTITY };
    let tilt = off * round.inverse();
    let tilt = if tilt.w < 0.0 { -tilt } else { tilt };
    (Quat::IDENTITY.slerp(tilt, k) * round * was).normalize()
}

/// Where the eyes are (m, the vehicle's frame) with the head turned `turn` from the vehicle's front (radians, + to the left), of a body
/// whose hips are at `hips` in `seat` and whose eyes are `over` from them (play_vehicle_seated.rs `eyes`), and whose neck, if it is drawn, is
/// at `neck` as it is posed (play_vehicle_seated.rs `neck`): the eyes are on that in the bed, and on a chair as a front passenger is `leant`
/// of the way out of its window (0 to 1). See the module notes.
pub(super) fn placed((hips, over): (Vec3, Vec3), seat: Seat, neck: Option<Vec3>, leant: f32, turn: f32) -> Vec3 {
    let ahead = Quat::from_rotation_y(turn) * Vec3::NEG_Z * NECK;
    let own = hips + over;
    let Some(room) = room(seat) else { return neck.unwrap_or(own + Vec3::Z * NECK) + ahead };
    let sat = Vec3::new(own.x, own.y.clamp(room.up.0, room.up.1), own.z.clamp(room.along.0, room.along.1)) + Vec3::Z * NECK;
    let Some(neck) = neck.filter(|_| leant > 0.0) else { return sat + ahead };
    let at = sat.lerp(neck, vehicle_seated::eased((leant / ON_ITS_NECK).min(1.0))) + ahead;
    Vec3 { y: at.y.min(RAIL.0 + 2.0 * (at.x - RAIL.1).max(0.0)), ..at }
}

/// `placed` for `p` in `seat` of `v`.
fn local(p: &Player, v: &Vehicle, seat: Seat, turn: f32) -> Vec3 {
    placed(vehicle_seated::eyes(p, v, seat), seat, vehicle_seated::neck(p, v, seat), vehicle_seated::leant(p), turn)
}

/// Where the eyes of `p` are (m, the ship's frame) in seat `i` of a ship of `model`, its head turned `turn` from the way the chair faces (radians,
/// + to the left): as `placed`, in the seat's own frame. None for a number past the ship's seats.
pub(super) fn in_ship(p: &Player, model: Model, i: usize, turn: f32) -> Option<Vec3> {
    let (seat, place) = (Seat::Ship(model, i), model.seats().get(i)?.place());
    let (hips, over) = vehicle_seated::eyes(p, vehicle_seated::Hull::default(), seat);
    let hips = place.compute_affine().inverse().transform_point3(hips);
    Some(place.transform_point(placed((hips, over), seat, None, 0.0, turn)))
}

/// How far round from the way its chair faces, and how far up, one may look from a ship's seat (`limits`): `look` (yaw + to the left, pitch + up;
/// radians) held within that, at the nearer end past it.
pub(super) fn held(look: Vec2) -> Vec2 {
    let Some(l) = limits(Seat::Ship(Model::Atlas, 0), 0.0) else { return look };
    Vec2::new(wrap_angle(look.x).clamp(-l.right, l.left), look.y.clamp(-l.down, l.up))
}

/// The aim `yaw` (radians) of one who shoots from its seat, a frame on: turned with its vehicle, whose heading was `was` and is `heading`,
/// and held within the seat's limits `l`, at the nearer of the two past them.
fn aimed(yaw: f32, heading: f32, was: f32, l: Option<Limits>) -> f32 {
    let yaw = yaw + wrap_angle(heading - was);
    let Some(l) = l else { return yaw };
    let (off, half) = (wrap_angle(yaw - heading - (l.left - l.right) * 0.5), (l.left + l.right) * 0.5);
    yaw + off.clamp(-half, half) - off
}

/// The view of `p`, the controlled character in a seat of ride `s`, as the frame's `follow_camera` finds the vehicle (where the last frame's
/// drive left it): its eyes in the world, and the vehicle's heading. The aim of one that shoots from its seat has turned with the vehicle
/// since `was`, that heading last frame (None on the view's first), and is held within the seat's limits, whether or not its orders are
/// blocked (the module notes). None for one in no seat.
pub(super) fn seated(s: &Session, p: &mut Player, was: Option<f32>) -> Option<(Vec3, f32)> {
    let seat = vehicle_riders::in_seat(p)?;
    let place = s.vehicle.place();
    let heading = heading_of(place).or(was).unwrap_or(p.cam_yaw);
    let turn = if vehicle_gunners::gunners_seat(p) {
        p.cam_yaw = aimed(p.cam_yaw, heading, was.unwrap_or(heading), limits(seat, vehicle_seated::leant(p)));
        p.cam_yaw - heading
    } else {
        s.chase.eyes.look.x
    };
    Some((place.transform_point3(local(p, &s.vehicle, seat, turn)), heading))
}

/// Which way the controlled character `p` looks from its seat in ride `s`, whose vehicle's heading is `heading`: yaw (the player's, + to the
/// left) and pitch (+ up), radians. It looks on that way when it gets out (play_first_person.rs `step_out`).
pub(super) fn looking(s: &Session, p: &Player, heading: f32) -> Vec2 {
    if vehicle_gunners::gunners_seat(p) { Vec2::new(p.cam_yaw, p.cam_pitch) } else { Vec2::new(heading, 0.0) + s.chase.eyes.look }
}

/// Whether the player looks out of the windows of ride `s`'s vehicle with the eyes of his body in it (play_interior.rs `look_out`): from one of
/// its chairs, and as the picture has it this frame (`view`: play_first_person.rs).
pub(super) fn behind_glass(s: &Session, p: &Player, view: &first_person::FirstPerson) -> bool {
    vehicle_riders::in_seat(p).is_some_and(|seat| room(seat).is_some()) && (s.chase.eyes.last.is_some() || view.in_seat().is_some())
}

/// BF_CAMERA_LOG's words for the view of `p`, who shoots from its seat in `v`: where its eyes are in the vehicle, how far round it aims from the
/// vehicle's front (degrees, + to the left and up), and how far out of its window it is.
pub(super) fn told_aiming(p: &Player, v: &Vehicle) -> String {
    let (Some(seat), Some(heading)) = (vehicle_riders::in_seat(p), heading_of(v.place())) else { return "no seat".into() };
    let turn = p.cam_yaw - heading;
    format!("the eyes at {:.3} in the vehicle, the aim {:+.1} {:+.1}, {:.2} out of the window", local(p, v, seat, turn), wrap_angle(turn).to_degrees(),
            p.cam_pitch.to_degrees(), vehicle_seated::leant(p))
}

/// What the drive since `follow_camera` has done to the view of `p`, who shoots from its seat in `v`: how far its eyes have gone from `eye`
/// (m, the world) and turned from the heading `was` (radians), both as `seated` had them.
pub(super) fn carried(p: &Player, v: &Vehicle, eye: Vec3, was: f32) -> (Vec3, f32) {
    let Some(seat) = vehicle_riders::in_seat(p) else { return (Vec3::ZERO, 0.0) };
    let place = v.place();
    let turned = heading_of(place).map_or(0.0, |h| wrap_angle(h - was));
    (place.transform_point3(local(p, v, seat, p.cam_yaw - was)) - eye, turned)
}

/// The view of one who only looks round from his seat (`Chase::eyes`): the driver, the pilot, a rider who rides hidden.
#[derive(Default)]
pub(super) struct Eyes {
    /// how far round he looks from the vehicle's front (yaw, + left, and pitch, + up; radians), and how long the right stick and the mouse
    /// have been still (s)
    look: Vec2,
    still: f32,
    /// the view's turn without the look (`followed`); None until its first frame
    turn: Option<Quat>,
    /// where the eyes were last, in the vehicle's frame, while the view was the picture: what the frame he gets out in is seen from
    last: Option<Vec3>,
}

impl Eyes {
    /// The look round for a frame of `dt` s: swung by the right stick `stick` and the mouse's move `mouse` as the chase's is
    /// (play_vehicle_camera.rs `swung`: the stick cubed at `STICK_TURN`, `mouse_turn` radians a pixel, `sign` the aim-invert setting's), held
    /// within the seat's limits, and back to the front once they have been still a while (`spring_back`), but not while `held`.
    pub(super) fn swing(&mut self, seat: Seat, stick: Vec2, mouse: Vec2, held: bool, dt: f32, mouse_turn: f32, sign: f32) {
        let l = limits(seat, 0.0).unwrap_or(Limits { left: PI, right: PI, down: 1.1, up: 0.9 });
        self.look.x = (self.look.x - stick.x.powi(3) * STICK_TURN * dt - mouse.x * mouse_turn).clamp(-l.right, l.left);
        self.look.y = (self.look.y - (stick.y.powi(3) * STICK_TURN * dt + mouse.y * mouse_turn) * sign).clamp(-l.down, l.up);
        self.still = if held || stick != Vec2::ZERO || mouse != Vec2::ZERO { 0.0 } else { self.still + dt };
        self.look = spring_back(self.look, self.still, dt);
    }

    /// The view of `p` from `seat` of `v` (its place and its turn) for a frame of `dt` s, after the drive.
    pub(super) fn step(&mut self, p: &Player, v: &Vehicle, craft: Craft, seat: Seat, dt: f32) -> (Vec3, Quat) {
        let (place, calm) = (v.place(), calm(craft));
        let to = asked(place.to_scale_rotation_translation().1, &calm);
        let base = self.turn.map_or(to, |was| followed(was, to, if calm.time > 0.0 { lag_share(dt, calm.time) } else { 1.0 }));
        let at = local(p, v, seat, self.look.x);
        (self.turn, self.last) = (Some(base), Some(at));
        (place.transform_point3(at), base * Quat::from_euler(EulerRot::YXZ, self.look.x, self.look.y, 0.0))
    }

    /// How far round he looks, and up, as `swing` has left it (radians): a ship's pilot's, whose view is placed elsewhere (play_ship_seats.rs).
    pub(super) fn look(&self) -> Vec2 {
        self.look
    }

    /// Whether the frame's picture is from these eyes (the pilot's HUD has one for them, #1036: play_flight_hud.rs).
    pub(super) fn seeing(&self) -> bool {
        self.last.is_some()
    }

    /// The view for the frame the ride of `v` is left in, if it was the picture last frame: from where the eyes were in the vehicle, which has
    /// moved on since, its turn kept. (A camera left where it was would be in the back of the seat for that frame, at any speed.)
    pub(super) fn leave(&mut self, v: &Vehicle) -> Option<Vec3> {
        self.last.take().map(|at| v.place().transform_point3(at))
    }

    /// The view isn't the picture (the third person's, a cutscene's): it starts afresh when it is again, looking to the front.
    pub(super) fn rest(&mut self) {
        *self = Eyes::default();
    }

    /// BF_CAMERA_LOG's words for the view turned `turn`: where the eyes are in the vehicle, how far round he looks, and the slope and the lean
    /// (degrees, nose up and left side down) of the vehicle and of the view without the look.
    pub(super) fn told(&self, v: &Vehicle) -> String {
        let tilt = |q: Quat| {
            let (_, slope, lean) = q.to_euler(EulerRot::YXZ);
            format!("{:+.2} {:+.2}", slope.to_degrees(), lean.to_degrees())
        };
        format!("the eyes at {:.3} in the vehicle, look {:+.1} {:+.1}, the vehicle's slope and lean {}, the view's {}", self.last.unwrap_or_default(), self.look.x.to_degrees(),
                self.look.y.to_degrees(), tilt(v.place().to_scale_rotation_translation().1), self.turn.map_or("-".into(), tilt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The heading, the slope (nose up) and the lean (left side down) of a view or a vehicle turned `q` (degrees).
    fn angles(q: Quat) -> Vec3 {
        let (heading, slope, lean) = q.to_euler(EulerRot::YXZ);
        Vec3::new(heading, slope, lean).map(f32::to_degrees)
    }

    /// A vehicle's turn from those angles (degrees).
    fn turned(heading: f32, slope: f32, lean: f32) -> Quat {
        Quat::from_euler(EulerRot::YXZ, heading.to_radians(), slope.to_radians(), lean.to_radians())
    }

    /// The horizon (`asked`): on a hillside, 10 degrees up and leaning 8, a hummer's view takes all of the slope and half of the lean, a
    /// chopper's is the craft's own, and one with none of either (BF_SEAT_HORIZON=0,0,0) is level, all with the vehicle's heading. A vehicle
    /// rolled right round takes the view round with it with no jump.
    #[test]
    fn the_view_takes_its_share_of_the_tilt() {
        let craft = turned(40.0, 10.0, 8.0);
        let level = Calm { slope: 0.0, lean: 0.0, time: 0.0 };
        for (calm, want) in [(HUMMER, Vec3::new(40.0, 10.0, 4.0)), (CHOPPER, Vec3::new(40.0, 10.0, 8.0)), (level, Vec3::new(40.0, 0.0, 0.0))] {
            let got = angles(asked(craft, &calm));
            assert!(got.abs_diff_eq(want, 0.15), "{calm:?}: {got}, not {want}");
        }
        assert!(asked(craft, &CHOPPER).angle_between(craft) < 1e-3);
        for calm in [HUMMER, level] {
            let at = |deg: i32| asked(turned(40.0, 10.0, deg as f32), &calm);
            for deg in 0..360 {
                let step = at(deg).angle_between(at(deg + 1)).to_degrees();
                assert!(step < 2.5, "{calm:?}: {step} degrees at {deg}");
            }
            assert!(at(0).angle_between(at(360)) < 1e-3);
        }
    }

    /// The lag (`followed`): the vehicle's heading is the view's in the same frame, and of a change of its tilt the view has the share the
    /// frame gives it; a bump's jolt of 6 degrees that is over in a tenth of a second moves a hummer's view by under 2.
    #[test]
    fn a_bump_is_felt_and_a_turn_followed_at_once() {
        for k in [0.0, 0.5, 1.0] {
            let got = angles(followed(turned(20.0, 0.0, 0.0), turned(35.0, 10.0, 0.0), k));
            assert!(got.abs_diff_eq(Vec3::new(35.0, 10.0 * k, 0.0), 0.05), "{k}: {got}");
        }
        let was = turned(90.0, -12.0, 5.0);
        assert!(followed(was, was, 0.3).angle_between(was) < 1e-3);
        for fps in [15.0, 60.0, 144.0] {
            let (dt, mut view, mut most) = (1.0 / fps, Quat::IDENTITY, 0.0f32);
            for n in 0..(2.0 * fps) as usize {
                let jolt = if n as f32 * dt < 0.1 { turned(0.0, 6.0, 0.0) } else { Quat::IDENTITY };
                view = followed(view, jolt, lag_share(dt, HUMMER.time));
                most = most.max(angles(view).y);
            }
            assert!((1.0..2.5).contains(&most) && angles(view).length() < 0.05, "{fps}: {most}, left {}", angles(view));
        }
    }

    /// The look round from the wheel (`Eyes::swing`): the right stick to the right goes to the limit and no further, up to the limit over; it
    /// stays while the Squad Command menu is up or the stick is held, and is back at the front within four seconds of being let go.
    #[test]
    fn a_look_round_stops_at_the_shoulders_and_comes_back() {
        let dt = 1.0 / 15.0;
        let mut eyes = Eyes::default();
        let push = |eyes: &mut Eyes, seat: Seat, stick: Vec2, held: bool, secs: f32| {
            for _ in 0..(secs / dt).round() as usize {
                eyes.swing(seat, stick, Vec2::ZERO, held, dt, 0.004, 1.0);
            }
            eyes.look
        };
        let l = limits(Seat::Driver, 0.0).unwrap();
        // (right and down are positive on the pad; the view's left and up are)
        assert_eq!(push(&mut eyes, Seat::Driver, Vec2::new(1.0, -1.0), false, 3.0), Vec2::new(-l.right, l.up));
        assert_eq!(push(&mut eyes, Seat::Driver, Vec2::ZERO, true, 3.0), Vec2::new(-l.right, l.up), "held for the menu");
        assert_eq!(push(&mut eyes, Seat::Driver, Vec2::ZERO, false, 4.0), Vec2::ZERO);
        assert_eq!(push(&mut eyes, Seat::Driver, Vec2::new(-1.0, 1.0), false, 3.0), Vec2::new(l.left, -l.down));
        // (a mouse moved right 100 pixels at 0.004 radians each)
        let mut eyes = Eyes::default();
        eyes.swing(Seat::Pilot, Vec2::ZERO, Vec2::new(100.0, 0.0), false, dt, 0.004, 1.0);
        assert!((eyes.look.x + 0.4).abs() < 1e-6, "{}", eyes.look);
    }

    /// The aim of one who shoots from his seat (`aimed`) goes round with the vehicle, over the south too, where the headings wrap; past the
    /// front passenger's limits it is held at the nearer one, further round once he is out of his window, and a bed rider's nowhere.
    #[test]
    fn a_gunners_aim_turns_with_the_vehicle() {
        let (sat, front) = (limits(Seat::Front, 0.0), limits(Seat::Front, 1.0));
        assert!((aimed(0.5, 0.3, 0.2, front) - 0.6).abs() < 1e-6);
        // (from 3.1 on through the south to -3.1: 0.0832 to the left)
        for l in [front, None] {
            assert!((aimed(3.3, -3.1, 3.1, l) - (3.3 + std::f32::consts::TAU - 6.2)).abs() < 1e-5);
        }
        let off = |yaw: f32| wrap_angle(aimed(1.0 + yaw, 1.0, 1.0, front) - 1.0);
        assert!((off(2.2) - 1.75).abs() < 1e-5 && (off(-2.9) + 2.9).abs() < 1e-5, "{} {}", off(2.2), off(-2.9));
        assert!((off(-3.1) + 2.97).abs() < 1e-5 && (off(3.1) + 2.97).abs() < 1e-5, "{} {}", off(-3.1), off(3.1));
        assert!((aimed(-2.9, 0.0, 0.0, sat) + 1.75).abs() < 1e-5);
        assert_eq!(aimed(4.0, 1.0, 1.0, limits(Seat::BackLeft, 0.0)), 4.0);
    }

    /// The eyes on a chair (`placed`) are within its room however tall the body, and go round the neck with the look; in the bed they are on the
    /// neck as it is posed, once it is. Those of a front passenger right out of its window are on it too, and on the way there pass between the
    /// window's sill (1.78 up) and its upper rail (2.17) with room to spare at the door's plane (x 1.24 to 1.36), whichever way it looks and
    /// however tall it is.
    #[test]
    fn the_eyes_are_within_their_seats_room() {
        let near = |seat: Seat, r: &Room, at: Vec3| at.y >= r.up.0 - 1e-5 && at.y <= r.up.1 + 1e-5 && at.z >= r.along.0 - 1e-5 && at.z <= r.along.1 + 1e-5
            || panic!("{seat:?}: {at}");
        for seat in [Seat::Driver, Seat::Front, Seat::Pilot, Seat::Ship(Model::Phoenix, 1), Seat::Ship(Model::Atlas, 1)] {
            let r = room(seat).unwrap();
            for (up, along) in [(-0.5, -0.5), (0.0, 0.0), (0.5, 0.5)] {
                let hips = Vec3::new(0.5, r.up.0 - 0.8, r.along.0 + 0.2);
                let own = (hips, Vec3::new(0.0, 0.8 + up, along - 0.2));
                let ahead = placed(own, seat, Some(Vec3::ZERO), 0.0, 0.0);
                assert!(near(seat, &r, ahead) && ahead.x == hips.x);
                let left = placed(own, seat, None, 0.0, std::f32::consts::FRAC_PI_2);
                assert!((left - ahead).abs_diff_eq(Vec3::new(-NECK, 0.0, NECK), 1e-5), "{left} {ahead}");
            }
        }
        // (from the left box of the bed, the look to its left: out over its side)
        let (bed, neck) = ((Vec3::new(-0.9, 1.6, 1.9), Vec3::new(0.0, 0.8, -0.3)), Vec3::new(-1.1, 2.3, 1.9));
        assert!(placed(bed, Seat::BackLeft, Some(neck), 0.0, std::f32::consts::FRAC_PI_2).abs_diff_eq(neck - Vec3::X * NECK, 1e-5));
        assert!(placed(bed, Seat::BackLeft, None, 0.0, 0.0).abs_diff_eq(Vec3::new(-0.9, 2.4, 1.6), 1e-5));
        for (own, neck) in [((Vec3::new(0.5, 1.15, -0.12), Vec3::new(0.0, 0.65, -0.1)), Vec3::new(1.5, 1.98, -0.42)),
                            ((Vec3::new(0.5, 1.15, -0.12), Vec3::new(0.0, 1.1, -0.5)), Vec3::new(1.7, 2.3, -0.3))] {
            let sat = own.0 + own.1;
            for turn in [0.0, -std::f32::consts::FRAC_PI_2, -2.97, 1.2] {
                let right_out = placed(own, Seat::Front, Some(neck), 1.0, turn);
                assert!(right_out.abs_diff_eq(neck + Quat::from_rotation_y(turn) * Vec3::NEG_Z * NECK, 0.06), "{right_out}");
                for k in 0..=200 {
                    let leant = k as f32 / 200.0;
                    let at = placed(own, Seat::Front, Some(sat.lerp(neck, leant)), leant, turn);
                    if (1.2..1.4).contains(&at.x) {
                        assert!(at.y > 1.78 + 0.08 && at.y < 2.17 - 0.08, "{at}");
                    }
                }
            }
        }
    }
}
