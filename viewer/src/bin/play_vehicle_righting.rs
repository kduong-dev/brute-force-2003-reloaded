//! #635 (a follow-up of Vehicles 3, #555, under the vehicles epic #552): an overturned hummer is righted by a button press. Getting out of
//! a tilted or overturned one is play_vehicles.rs's (its exit measured level with the world, `Footprint`, and the spots round it); the turn
//! back onto its wheels is played by play_driving.rs (`Car::right`, `Car::advance`); this module holds what is offered and asked, the
//! turn itself (`Flip`), its numbers and its hook.
//!
//! **What the real game does: nothing like it.** The game has no player-driven vehicle (todo/vehicles-research/leads.md §0): nothing of
//! it tips over and nothing rights one. The demo's own driving (play_driving.rs: a centre of mass `COM_UP` 0.9 m over a 2.9 m track, so
//! it tips past about 58 degrees of side slope) could leave a hummer on its side or its roof with its wheels in the air, and before #635
//! its exit spots were laid out in its own tilted frame, so none had ground and A was refused: the player was stuck in it for good.
//!
//! **What is the demo's own, and so invented** (the product owner's decision, 2026-12-10: righted by a press, not by itself after a while;
//! the same words are on docs/play/vehicles.md):
//!  - **The button**: Y (VB 10, `VB_Y`, a press: the Q key, the pad's Y), the turret's second button (its "[Y] to self-destruct." line beside
//!    "[A] to disconnect", play_turret_hud.rs) and the one the driving leaves free (A gets out, L3 sounds the horn, the sticks and the
//!    triggers drive). The parked body's own Y, its weapon switch, is off aboard as all its controls are (play_script.rs `blocks_input`).
//!  - **When it applies** (`Righting::watch`, from play_driving.rs `drive`): the ride's hummer is overturned (`overturned`: its up more than
//!    45 degrees from the world's, `OVERTURNED`), it is not flooded (a flooded one's engine is dead for good, #650: it would only sit
//!    there upright), no righting runs, and it has been calm for `SETTLE` (slower than play_driving.rs `HOLD_SPEED` and turning slower
//!    than `CALM_SPIN`: come to rest, or held still with the throttle down and its wheels spinning in the air). Meanwhile the HUD has
//!    "[Y] to flip it upright." beside "[A] to get out." (play_vehicle_hud.rs: the turret's two lines' layout), and Y asks for it.
//!  - **The turn** (`Flip`, `Car::right`): over `FLIP_TIME` the hummer is turned by this, not by its physics, from where it lies to upright
//!    on its heading (`upright`), about the middle of its hull, the middle lifted `FLIP_LIFT` at the half way and raised more wherever a
//!    corner of its box would go under the ground it lay on or lands on (`Flip::pose`); it lands `FLIP_DROP` over the highest ground
//!    under its four wheels there (`Flip::new`), and from there its own physics drops it onto its springs. It drives again at once.
//!  - **Getting out meanwhile**: A is refused while the turn runs (the body would be set down where the hummer turns to), with a message on
//!    the HUD's message line (play_vehicles.rs `control`, `FLIPPING`).
//!
//! Where it runs: no system of its own (a system added to the ride's schedule could reorder its others: `BF_SCHEDULE_DUMP`,
//! docs/testtools/captures.md). The press is read by play_vehicles.rs `control` (`Righting::press`), the offer kept and the turn started
//! by play_driving.rs `drive` (`Righting::watch`, `Righting::take`), the line shown by play_vehicle_hud.rs `update`; the resource is
//! cleared with the map (play.rs `end_play`, `leave_map`).
//!
//! Test hooks: BF_TEST_VEHICLE_RIGHT=<s>[;<s>...] presses Y at those sim times (each once; nothing under a cutscene, as the button);
//! BF_TEST_VB=10,<s> is the same press by its button. BF_VEHICLE_LOG=1 logs each press and what came of it, the offer as it comes and
//! goes, and the turn's start and end. BF_TEST_VEHICLE_ROLL (play_vehicle_wreck.rs) turns the ridden hummer onto its side (90) or its
//! roof (180) to stage one.

use super::vehicles::{heading_yaw, name_of, Hull};
use super::*;

/// VB_TOGGLE_WEAPON, the Y button (VB 10, a press edge): the turret's second line's button (play_turret_reprogram.rs `VB_Y`); the
/// righting's here (see the module notes).
pub(super) const VB_Y: i64 = super::turret_reprogram::VB_Y;
/// How near the world's up a hummer's up has to stay (the cosine of the angle between them, cos 45 degrees) for it not to be overturned:
/// **the demo's own**. Past 45 degrees its tyres' grip (play_driving.rs `GRIP`, 1.0: what holds 45 degrees) holds it on no slope, so a
/// hummer at rest that far over lies on its side, on its roof or against something, not on its wheels.
pub(super) const OVERTURNED: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// How long (s) the overturned hummer has to have been calm before the righting is offered: **the demo's own**, play_driving.rs's
/// `SLEEP_TIME` (how long a hummer is still before it rests), so the offer doesn't flicker on at the top of a bounce.
const SETTLE: f32 = 0.5;
/// The turn (rad/s) under which an overturned hummer is calm (with play_driving.rs `HOLD_SPEED`, 0.3 m/s, for its speed): **the demo's
/// own**, the same number.
pub(super) const CALM_SPIN: f32 = 0.3;
/// How long the turn takes (s): **the demo's own**, slow enough to read as the hummer rolling back over, quick enough not to keep the
/// player waiting.
pub(super) const FLIP_TIME: f32 = 1.2;
/// How far the hull's middle rises over the straight line from where it lay to where it lands, at the half way (m): **the demo's own**,
/// a hop.
const FLIP_LIFT: f32 = 0.3;
/// How far over the highest ground under its wheels the righted hummer is let go (m): **the demo's own**, so it starts clear of the
/// ground and its springs take the drop.
const FLIP_DROP: f32 = 0.05;
/// How close two sim times have to be to be the same (a hook's time is met by the frame whose clock is within this): play_turret_gun.rs
/// `HOOK_SLACK`.
const HOOK_SLACK: f32 = 1e-3;

/// Whether a hummer placed at `place` is overturned: its up more than 45 degrees from the world's (`OVERTURNED`).
pub(super) fn overturned(place: Mat4) -> bool {
    place.transform_vector3(Vec3::Y).normalize_or_zero().y < OVERTURNED
}

/// The turn of a hummer turned `q` set upright on its heading: a turn about the world's up alone, to where its front (its -z) points
/// across the ground, or, for a hummer whose length stands more than 45 degrees from level (on its nose or its tail), to where its width
/// (its x) points, which is then within 45 degrees of level. A hummer on its side or its roof (turned about its length) keeps its heading:
/// on its roof its width points the other way, so its front is the one to keep (as play_vehicles.rs `Footprint::of` does).
pub(super) fn upright(q: Quat) -> Quat {
    let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    let (front, across) = (flat(q * Vec3::NEG_Z), flat(q * Vec3::X));
    let yaw = if front.length_squared() >= 0.5 { heading_yaw(front) } else { (-across.z).atan2(across.x) };
    Quat::from_rotation_y(yaw)
}

/// A righting under way (`Car::right` starts it, `Car::advance` plays it): the hummer's placement turned from where it lay to upright,
/// about the middle of its hull (`pose`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Flip {
    /// the hull's middle in the hummer's frame (scaled): what it turns about
    middle: Vec3,
    /// the hull's corners in the hummer's frame (scaled): kept over `floor`
    corners: [Vec3; 8],
    /// the middle's place in the world and the turn, where it lay and where it lands
    from: (Vec3, Quat),
    to: (Vec3, Quat),
    /// the height no corner of its box goes under on the way: the lower of the ground it lay on (its lowest corner then) and the ground it
    /// lands on
    floor: f32,
    /// how long it has run (s)
    t: f32,
}

impl Flip {
    /// The righting of a hummer placed at `origin` turned `q`, its hull's box `hull` in its frame (scaled), its four wheels at `wheels`
    /// (its axles, scaled): upright on its heading (`upright`) with its middle where it is across the ground, let go `FLIP_DROP` over the
    /// highest ground under its four wheels there (`ground`, given a wheel's place in the world, gives the ground's height under it), or
    /// where no wheel has ground under it, over the height its lowest corner lay at.
    pub fn new(origin: Vec3, q: Quat, hull: Hull, wheels: [Vec3; 4], ground: impl Fn(Vec3) -> Option<f32>) -> Flip {
        let middle = (hull.lo + hull.hi) * 0.5;
        let corners = hull.corners();
        let to_q = upright(q);
        let mid = origin + q * middle;
        // (upright with its middle where it is, before it is put on the ground)
        let at = mid - to_q * middle;
        let lowest = corners.iter().map(|c| (origin + q * *c).y).fold(f32::MAX, f32::min);
        let under = wheels.iter().filter_map(|w| ground(at + to_q * *w)).reduce(f32::max);
        let land = under.unwrap_or(lowest);
        let to = Vec3::new(at.x, land + FLIP_DROP, at.z) + to_q * middle;
        Flip { middle, corners, from: (mid, q), to: (to, to_q), floor: lowest.min(land), t: 0.0 }
    }

    /// Runs it `dt` s on: whether it has ended (`FLIP_TIME`).
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t >= FLIP_TIME
    }

    /// Its placement at its time now, as (the hummer's origin, its turn): the turn slerped from where it lay to upright and the middle along
    /// the straight line between, both eased in and out (smoothstep), the middle lifted `FLIP_LIFT` x sin(pi x the share of the time gone)
    /// and raised more where a corner of its box would go under `floor`. At the start it is where it lay, at the end where it lands.
    pub fn pose(&self) -> (Vec3, Quat) {
        let s = (self.t / FLIP_TIME).clamp(0.0, 1.0);
        let e = s * s * (3.0 - 2.0 * s);
        let q = self.from.1.slerp(self.to.1, e).normalize();
        let mid = self.from.0.lerp(self.to.0, e) + Vec3::Y * FLIP_LIFT * (std::f32::consts::PI * s).sin();
        let low = self.corners.iter().map(|c| (mid + q * (*c - self.middle)).y).fold(f32::MAX, f32::min);
        let mid = mid + Vec3::Y * (self.floor - low).max(0.0);
        (mid - q * self.middle, q)
    }

    /// Where it lands (the hummer's origin): the log's.
    pub fn landing(&self) -> Vec3 {
        self.to.0 - self.to.1 * self.middle
    }
}

/// What the righting stands at for the ride's hummer (`Righting::state`), kept by play_driving.rs `drive` each frame (`Righting::watch`):
/// whether the HUD's line shows (`Offered`), and what the log says of a press that does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Offer {
    /// no ride, or one in a hummer that isn't driven (no wheels measured: play_driving.rs `Rig`)
    #[default]
    NoRide,
    /// the hummer is on its wheels (not `overturned`)
    Upright,
    /// it has flooded: its engine is dead for good (#650)
    Flooded,
    /// it is overturned but moving, or calm for less than `SETTLE`
    Moving,
    /// a righting of it runs
    Flipping,
    /// Y rights it
    Offered,
}

impl Offer {
    /// Why a press does nothing, for the log.
    fn why(self) -> &'static str {
        match self {
            Offer::NoRide => "the player isn't in a hummer that drives",
            Offer::Upright => "the hummer is on its wheels",
            Offer::Flooded => "the hummer is flooded: its engine is dead for good",
            Offer::Moving => "the hummer is still moving",
            Offer::Flipping => "the hummer is being righted already",
            Offer::Offered => "",
        }
    }
}

/// What play_driving.rs `drive` sees of the ride's hummer in a frame (`Righting::watch`): whether it is `overturned`, calm (slower than
/// `HOLD_SPEED` and turning slower than `CALM_SPIN`, or at rest, or never driven), flooded (#650) and being righted.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seen {
    pub overturned: bool,
    pub calm: bool,
    pub flooded: bool,
    pub flipping: bool,
}

/// The righting's state (see the module notes): where it stands for the ride's hummer, how long that has been overturned and calm, Y's
/// ask this frame, and BF_TEST_VEHICLE_RIGHT's entries.
#[derive(Resource, Default)]
pub(super) struct Righting {
    /// where it stands for the ride's hummer: written by `drive` (`watch`), after `control` has read it for the frame's press, so a press is
    /// answered by what the HUD showed when it was made
    pub state: Offer,
    /// how long the ride's hummer has been overturned and calm (s)
    calm: f32,
    /// Y (or the hook) asked for the righting this frame with it offered: `drive` takes it (`take`)
    asked: bool,
    /// BF_TEST_VEHICLE_RIGHT's times, read at the first press's frame, and how many have fired
    hooks: Option<Vec<f32>>,
    fired: usize,
}

impl Righting {
    /// Whether the righting is offered: the HUD's "[Y] to flip it upright." line shows (play_vehicle_hud.rs).
    pub fn offered(&self) -> bool {
        self.state == Offer::Offered
    }

    /// Whether a righting of the ride's hummer runs: A is refused meanwhile (play_vehicles.rs `control`).
    pub fn flipping(&self) -> bool {
        self.state == Offer::Flipping
    }

    /// The frame's press (play_vehicles.rs `control`): `y` Y's press aboard a ride, and BF_TEST_VEHICLE_RIGHT's next entry if it is due at
    /// `now` (one a frame, each once). Under a cutscene neither does anything (`cutscene`: the hook's entry is spent, as the button's
    /// press). With the righting offered it is asked for (`drive` takes it this frame); else nothing. Each press is logged with what came of
    /// it under BF_VEHICLE_LOG (`log`).
    pub fn press(&mut self, now: f32, y: bool, cutscene: bool, log: bool) {
        let hooks = self.hooks.get_or_insert_with(|| parse_rights(&std::env::var("BF_TEST_VEHICLE_RIGHT").unwrap_or_default()));
        let hook = hooks.get(self.fired).is_some_and(|&at| now >= at - HOOK_SLACK);
        self.fired += hook as usize;
        if !(y || hook) {
            return;
        }
        let how = if y { "Y" } else { "BF_TEST_VEHICLE_RIGHT" };
        if cutscene {
            if log {
                println!("t {now:.2}: {how} pressed during a cutscene: nothing");
            }
        } else if self.offered() {
            self.asked = true;
            if log {
                println!("t {now:.2}: {how}: the hummer is to be righted");
            }
        } else if log {
            println!("t {now:.2}: {how}: nothing, {}", self.state.why());
        }
    }

    /// Takes the frame's ask (`drive`): whether the righting is to start now.
    pub fn take(&mut self) -> bool {
        std::mem::take(&mut self.asked)
    }

    /// The ride's hummer this frame (`drive`), named `name` for the log: flooded, being righted, upright, overturned and moving, or
    /// overturned and calm, which is offered once it has been so for `SETTLE` (`dt` the frame's time). The offer's coming and going is
    /// logged under BF_VEHICLE_LOG (`log`).
    pub fn watch(&mut self, now: f32, dt: f32, seen: Seen, name: u32, log: bool) {
        let calm = seen.overturned && seen.calm && !seen.flooded && !seen.flipping;
        self.calm = if calm { self.calm + dt } else { 0.0 };
        let state = if seen.flooded { Offer::Flooded }
            else if seen.flipping { Offer::Flipping }
            else if !seen.overturned { Offer::Upright }
            else if self.calm + 1e-4 >= SETTLE { Offer::Offered }
            else { Offer::Moving };
        if log && (state == Offer::Offered) != self.offered() {
            if state == Offer::Offered {
                println!("t {now:.2}: {} is overturned and still: the righting is offered (\"[Y] to flip it upright.\")", name_of(name));
            } else {
                println!("t {now:.2}: {}: the righting is no longer offered ({})", name_of(name), state.why());
            }
        }
        self.state = state;
    }

    /// No ride this frame (`drive`): nothing offered, nothing asked.
    pub fn clear(&mut self) {
        self.state = Offer::NoRide;
        self.calm = 0.0;
        self.asked = false;
    }
}

/// Leaving the map (play.rs `end_play`): the righting starts over, its hook too (its times are that map's sim time).
pub fn leave_map(r: &mut Righting) {
    *r = Righting::default();
}

/// BF_TEST_VEHICLE_RIGHT's times: seconds split by `;`; one that doesn't read is skipped with a warning.
fn parse_rights(v: &str) -> Vec<f32> {
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let at = e.trim().parse::<f32>().ok().filter(|t| t.is_finite());
        if at.is_none() {
            warn!("BF_TEST_VEHICLE_RIGHT: {e:?} isn't <s>; skipped");
        }
        at
    }).collect()
}

/// The resource; no system (see the module notes).
pub fn plugin(app: &mut App) {
    app.init_resource::<Righting>();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real hummer's hull (play_vehicles.rs's tests' `LO`..`HI`: sdm_e10's `fv_hummer_0` as BF_VEHICLE_LOG measures it).
    const HULL: Hull = Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };
    /// Its wheels' axles (play_driving.rs's tests' `rig`).
    const WHEELS: [Vec3; 4] = [Vec3::new(-1.45, 0.575, -2.145), Vec3::new(1.465, 0.575, -2.145), Vec3::new(-1.45, 0.575, 2.005), Vec3::new(1.475, 0.575, 2.005)];

    /// The hummer turned `deg` about its length through the hull's middle, heading `yaw`, set down with its lowest corner on the ground at
    /// height 0 (BF_TEST_VEHICLE_ROLL's pose, play_vehicle_wreck.rs `rolled`), as (its origin, its turn).
    fn rolled(yaw: f32, deg: f32) -> (Vec3, Quat) {
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(deg.to_radians());
        let middle = (HULL.lo + HULL.hi) * 0.5;
        let origin = Vec3::new(10.0, 0.0, -4.0) - q * middle;
        let low = HULL.corners().iter().map(|c| (origin + q * *c).y).fold(f32::MAX, f32::min);
        (origin - Vec3::Y * low, q)
    }

    /// A hummer is overturned past 45 degrees from upright, whichever way: on its side, its roof, its nose; not on a 30 or 44 degree lean.
    #[test]
    fn a_hummer_past_45_degrees_is_overturned() {
        let at = |q: Quat| Mat4::from_rotation_translation(q, Vec3::ZERO);
        for deg in [0.0f32, 30.0, 44.0, -44.0] {
            assert!(!overturned(at(Quat::from_rotation_z(deg.to_radians()))), "{deg}");
        }
        for deg in [46.0f32, 90.0, -90.0, 135.0, 180.0] {
            assert!(overturned(at(Quat::from_rotation_z(deg.to_radians()))), "{deg}");
        }
        assert!(overturned(at(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))), "on its nose");
        assert!(!overturned(at(Quat::from_rotation_y(2.0))), "turned about the world's up only");
    }

    /// Set upright, a hummer keeps its heading: on its side or its roof (turned about its length) its front points where it did; on its nose,
    /// its width does.
    #[test]
    fn upright_keeps_the_heading() {
        let yaw = 0.7f32;
        let want = Quat::from_rotation_y(yaw);
        for q in [Quat::from_rotation_y(yaw) * Quat::from_rotation_z(1.5708), Quat::from_rotation_y(yaw) * Quat::from_rotation_z(std::f32::consts::PI),
                  Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-0.9), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-1.5708)] {
            let u = upright(q);
            assert!((u * Vec3::NEG_Z).distance(want * Vec3::NEG_Z) < 1e-4 && (u * Vec3::Y).distance(Vec3::Y) < 1e-5, "{q} -> {u}");
        }
    }

    /// The turn starts where the hummer lies, ends upright on its heading over the same place with its wheels' ground `FLIP_DROP` under it,
    /// rises at the half way, and never puts a corner of its box under the ground on the way: on its side and on its roof.
    #[test]
    fn a_flip_lands_it_upright_where_it_lay() {
        for deg in [90.0f32, -90.0, 180.0, 120.0] {
            let (origin, q) = rolled(0.4, deg);
            let mut f = Flip::new(origin, q, HULL, WHEELS, |_| Some(0.0));
            let (o, r) = f.pose();
            assert!(o.distance(origin) < 1e-4 && r.angle_between(q) < 1e-3, "{deg}: starts where it lies");
            let middle = origin + q * ((HULL.lo + HULL.hi) * 0.5);
            let mut done = false;
            let mut highest = f32::MIN;
            for _ in 0..200 {
                done = f.step(1.0 / 60.0);
                let (o, r) = f.pose();
                let low = HULL.corners().iter().map(|c| (o + r * *c).y).fold(f32::MAX, f32::min);
                assert!(low > -1e-4, "{deg}: a corner under the ground at {}: {low}", f.t);
                highest = highest.max((o + r * ((HULL.lo + HULL.hi) * 0.5)).y);
                if done {
                    break;
                }
            }
            assert!(done && (f.t - FLIP_TIME).abs() < 1.0 / 60.0 + 1e-4, "{deg}: ends at {}", f.t);
            let (o, r) = f.pose();
            assert!(r.angle_between(Quat::from_rotation_y(0.4)) < 1e-3, "{deg}: upright on its heading: {r}");
            assert!((o.y - FLIP_DROP).abs() < 1e-4, "{deg}: let go over its wheels' ground: {o}");
            let landed = o + r * ((HULL.lo + HULL.hi) * 0.5);
            assert!(Vec2::new(landed.x - middle.x, landed.z - middle.z).length() < 1e-3, "{deg}: over the same place: {landed} {middle}");
            assert!((o - f.landing()).length() < 1e-4);
            assert!(highest > landed.y, "{deg}: it rises on the way: {highest} {}", landed.y);
        }
    }

    /// The turn lands on the highest ground under its four wheels (a kerb under one side), and where no wheel has ground under it, at the
    /// height its lowest corner lay at.
    #[test]
    fn a_flip_lands_on_the_ground_under_its_wheels() {
        let (origin, q) = rolled(0.0, 90.0);
        let kerb = |p: Vec3| Some(if p.x > 10.0 { 0.3 } else { 0.0 });
        let mut f = Flip::new(origin, q, HULL, WHEELS, kerb);
        f.step(FLIP_TIME);
        assert!((f.pose().0.y - (0.3 + FLIP_DROP)).abs() < 1e-4, "{}", f.pose().0);
        let mut f = Flip::new(origin + Vec3::Y * 2.0, q, HULL, WHEELS, |_| None);
        f.step(FLIP_TIME);
        assert!((f.pose().0.y - (2.0 + FLIP_DROP)).abs() < 1e-3, "{}", f.pose().0);
    }

    /// The offer waits for an overturned hummer to have been calm for `SETTLE`, goes with a move, and is none for a hummer on its wheels, a
    /// flooded one or one being righted.
    #[test]
    fn the_offer_waits_for_the_hummer_to_settle() {
        let mut r = Righting::default();
        let over = Seen { overturned: true, calm: true, ..default() };
        let dt = 1.0 / 15.0;
        for _ in 0..7 {
            r.watch(0.0, dt, over, 0, false);
            assert_eq!(r.state, Offer::Moving);
        }
        r.watch(0.0, dt, over, 0, false);
        assert!(r.offered(), "{:?} after {} s", r.state, 8.0 * dt);
        r.watch(0.0, dt, Seen { calm: false, ..over }, 0, false);
        assert_eq!(r.state, Offer::Moving);
        r.watch(0.0, dt, over, 0, false);
        assert_eq!(r.state, Offer::Moving, "the wait starts again");
        for (seen, state) in [(Seen { overturned: false, ..over }, Offer::Upright), (Seen { flooded: true, ..over }, Offer::Flooded),
                              (Seen { flipping: true, ..over }, Offer::Flipping)] {
            r.watch(0.0, 1.0, seen, 0, false);
            assert_eq!(r.state, state);
        }
        r.clear();
        assert_eq!(r.state, Offer::NoRide);
    }

    /// Y asks for the righting only while it is offered, never under a cutscene, and the ask is taken once; the hook's entries fire once
    /// each, at their times.
    #[test]
    fn a_press_asks_only_while_it_is_offered() {
        let mut r = Righting { hooks: Some(vec![]), state: Offer::Upright, ..default() };
        r.press(1.0, true, false, false);
        assert!(!r.take(), "on its wheels");
        r.state = Offer::Offered;
        r.press(1.0, true, true, false);
        assert!(!r.take(), "under a cutscene");
        r.press(1.0, true, false, false);
        assert!(r.take() && !r.take(), "asked once");
        let mut r = Righting { hooks: Some(vec![2.0, 3.0]), state: Offer::Offered, ..default() };
        r.press(1.9, false, false, false);
        assert!(!r.take());
        r.press(2.0, false, false, false);
        assert!(r.take());
        r.press(2.5, false, false, false);
        assert!(!r.take(), "each entry once");
        r.press(3.1, false, true, false);
        assert!(!r.take() && r.fired == 2, "spent under a cutscene");
    }

    /// The hook's times: seconds split by `;`, one that doesn't read skipped.
    #[test]
    fn the_hook_reads() {
        assert_eq!(parse_rights("2;3.5; ;x;-1"), vec![2.0, 3.5, -1.0]);
        assert_eq!(parse_rights(""), Vec::<f32>::new());
    }
}
