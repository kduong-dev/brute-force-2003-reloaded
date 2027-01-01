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
//!    It is the driver's: offered, and Y read, only with the player at the wheel (play_vehicles.rs `parks`: the controlled character is the
//!    body parked in the driver's seat; play_driving.rs `drive`, play_vehicles.rs `control`), so that a character riding in another seat
//!    (#561's riders, once the player can be one) is neither shown the line nor rights the hummer (#561's review).
//!  - **When it applies** (`Righting::watch`, from play_driving.rs `drive`): the ride's hummer is overturned (`overturned`: its up more than
//!    45 degrees from the world's, `OVERTURNED`), it is not flooded (a flooded one's engine is dead for good, #650: it would only sit
//!    there upright), no righting runs, and it has been calm for `SETTLE` (slower than play_driving.rs `HOLD_SPEED` and turning slower
//!    than `CALM_SPIN`: come to rest, or held still with the throttle down and its wheels spinning in the air). Meanwhile the HUD has
//!    "[Y] to flip it upright." beside "[A] to get out." (play_vehicle_hud.rs: the turret's two lines' layout), and Y asks for it. Once
//!    offered it stays offered through a stir shorter than `STIR` (the first push of the throttle on a hummer never driven settles its body a
//!    few centimetres onto the ground in a frame, at 1.2 m/s: the review of #635 saw the line go for 0.53 s).
//!  - **In shallow water** (the product owner's decision, 2026-12-10: righting there is allowed, only deep water floods a hummer for good):
//!    since #1003 an overturned hummer floods in water, sludge or waste when none of it shows as it lies (play_vehicle_liquid.rs `body_top`:
//!    over about 3.45 m of it on its side, 2.26 on its roof), so one that tips over in water it can stand in is offered and driven off once
//!    righted; one on its side in more than its roof's 2.41 m floods as it lands. Lava, which floods at the hubs, floods it where they
//!    would be in it once righted (`lava_hubs` asks `upright_pose`: the hummer upright on its heading, over the ground its lowest corner
//!    lies on). One being righted isn't looked at until it lands.
//!  - **Where it lands** (`Flip::new`, `Car::right`): upright on its heading (`upright`), its middle where it lay across the ground, over the
//!    highest ground under its four wheels, each looked for down from a wheel's radius over the ground the hummer lay on there (`Rest`:
//!    the plane of the face of its box it lies on, or its lowest corner, whichever is higher there), so a wall's top, a crate's, another
//!    hummer's roof or an overhang beside it is not ground (the review of #635: a hummer on its side 0.3 m from a 3.2 m wall was set down
//!    on the wall's top and fell off it). Its body's box there (play_driving.rs `room`: the faces its body meets, but a touch `ROOM_SLACK`
//!    deep) has to be clear of the world; where it isn't (the upright hummer is 3.45 m wide, on its side 2.26 m: by a wall it would stand
//!    in it) the landing is moved across the ground, the nearest first, up to `MAX_SHIFT`; where no landing has room, Y is refused and the
//!    HUD's message line says so (`NO_ROOM`, play_vehicles.rs `control`). A character it lands on (a squad member standing against the lying
//!    hull, the review of #635) is set down beyond the hull, as a wreck's doors set them down (`clear_the_landing`).
//!  - **The turn** (`Flip`): over `FLIP_TIME` the hummer is turned by this, not by its physics, from where it lies to where it lands, about
//!    the middle of its hull, the middle lifted `FLIP_LIFT` at the half way and raised more wherever a corner of its box would go under the
//!    ground it lay on or lands on (`Flip::pose`); it is let go `FLIP_DROP` over its wheels' ground, and from there its own physics drops it
//!    onto its springs. It drives again at once. The turn meets nothing on its way: its box sweeps 0.94 m wider than it lay at the half way
//!    (the corners of its 3.45 x 2.26 m section 2.07 m from the middle), through what stands that near.
//!  - **Destroyed during the turn** (#559's wreck): the turn plays out to where it lands before the hummer is let go (play_driving.rs
//!    `drive`), and its wreck waits for it (play_vehicle_wreck.rs `wreck`), so the wreck is put in where it lands and lies as a hummer at rest
//!    does, not balanced on an edge where the turn stood when it was destroyed (the review of #635). Its blast is where it was destroyed.
//!  - **Getting out meanwhile**: A is refused while the turn runs (the body would be set down where the hummer turns to), with a message on
//!    the HUD's message line (play_vehicles.rs `control`, `FLIPPING`) that stands while the turn runs (its time left is held meanwhile:
//!    the line's own clock is the editor's, which runs on while the map editor's freeze, #192, stands the turn; the freeze's switch puts its
//!    own message on the line, though, which the two share), and fades once it is over.
//!
//! Where it runs: no system of its own (a system added to the ride's schedule could reorder its others: `BF_SCHEDULE_DUMP`,
//! docs/testtools/captures.md). The press is read by play_vehicles.rs `control` (`Righting::press`), the offer kept and the turn started
//! by play_driving.rs `drive` (`Righting::watch`, `Righting::take`, `Righting::refuse`), the line shown by play_vehicle_hud.rs `update`; the
//! resource is cleared with the map (play.rs `end_play`, `leave_map`).
//!
//! Test hooks: BF_TEST_VEHICLE_RIGHT=<s>[;<s>...] presses Y at those sim times (each once; nothing under a cutscene, as the button);
//! BF_TEST_VB=10,<s> is the same press by its button. BF_VEHICLE_LOG=1 logs each press and what came of it, the offer as it comes and
//! goes, the turn's start (where it lands, and how far it was moved for room) and end, a refusal for want of room, and who the landing set
//! down. BF_TEST_VEHICLE_ROLL (play_vehicle_wreck.rs) turns the ridden hummer onto its side (90) or its roof (180) to stage one.

use super::vehicles::{heading_yaw, name_of, Hull, Rest, Vehicle};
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
/// How long (s) an offered hummer may stir (not calm) before the offer goes (`Righting::watch`): **the demo's own**, `SETTLE`'s number, so
/// that a jolt of a frame or two doesn't take the line away: the first push of the throttle on an overturned hummer never driven makes it
/// drivable where it lies, and its body settles onto the ground in that frame (4.5 cm, at 1.2 m/s; still from the next: BF_VEHICLE_LOG on
/// sdm_e10, the review of #635, which saw the line go for 0.53 s).
const STIR: f32 = 0.5;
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
/// How far across the ground the landing may be moved from where the hummer lay to find room for it (m, `Flip::new`): **the demo's own**.
/// Upright, the hummer is 3.45 m wide; on its side, 2.26 m (its height): 0.6 m more on each side, so one lying flush against a wall
/// needs 0.6 m, and 0.4 m to spare.
pub(super) const MAX_SHIFT: f32 = 1.0;
/// How far apart the landings tried are (m, `Flip::new`): **the demo's own**, so the one taken is at most this much further from the wall
/// than it need be.
const SHIFT_STEP: f32 = 0.1;
/// The ways across the ground a landing is moved (in the upright hummer's frame: x across it, z along it), each tried at each distance
/// (`SHIFT_STEP` to `MAX_SHIFT`), in this order: across first, then along, then the diagonals. **The demo's own.**
const SHIFTS: [Vec2; 8] = [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0),
                           Vec2::new(0.707_106_8, 0.707_106_8), Vec2::new(-0.707_106_8, 0.707_106_8),
                           Vec2::new(0.707_106_8, -0.707_106_8), Vec2::new(-0.707_106_8, -0.707_106_8)];
/// What the HUD's message line says when Y finds no landing with room for the hummer within `MAX_SHIFT` (`Righting::refuse`,
/// play_vehicles.rs `control`): **the demo's own English**, shown as the game's messages are, for `itembox::MESSAGE_TIME`.
pub(super) const NO_ROOM: &str = "No room to flip it upright.";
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

/// The placement of a hummer placed at `place` (with the level's scale), its hull's box `hull`, would have once righted (play_vehicle_liquid.rs
/// `lava_hubs`, the product owner's rule for shallow liquids: see its module notes): upright on its heading (`upright`), its middle where it is
/// across the ground, its wheels on the height its lowest corner lies at (a hummer at rest on its wheels has its origin on the ground under
/// them). Where it lands (`Flip::new`) is that but on the ground found under each wheel, which the flood's look doesn't search.
pub(super) fn upright_pose(place: Mat4, hull: Hull) -> Mat4 {
    let (scale, q, origin) = place.to_scale_rotation_translation();
    let (lo, hi) = (hull.lo * scale, hull.hi * scale);
    let middle = (lo + hi) * 0.5;
    let to_q = upright(q);
    let at = origin + q * middle - to_q * middle;
    let lowest = Hull { lo, hi }.corners().iter().map(|c| (origin + q * *c).y).fold(f32::MAX, f32::min);
    Mat4::from_scale_rotation_translation(scale, to_q, Vec3::new(at.x, lowest, at.z))
}

/// A righting under way (`Car::right` starts it, `Car::advance` plays it): the hummer's placement turned from where it lay to upright,
/// about the middle of its hull (`pose`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Flip {
    /// the hull's middle in the hummer's frame (scaled): what it turns about
    middle: Vec3,
    /// the hull's corners in the hummer's frame (scaled): kept over `floor`
    corners: [Vec3; 8],
    /// the middle's place in the world and the hummer's turn where it lay
    from: (Vec3, Quat),
    /// the middle's place in the world and the hummer's turn where it lands: upright on its heading, `FLIP_DROP` over its wheels' ground
    to: (Vec3, Quat),
    /// the height no corner of its box goes under on the way: the lower of the ground it lay on (its lowest corner then) and the ground it
    /// lands on
    floor: f32,
    /// how far across the ground its landing was moved from where it lay to find room (m, `new`): the log's
    moved: f32,
    /// how long it has run (s)
    t: f32,
}

impl Flip {
    /// The righting of a hummer placed at `origin` turned `q`, its hull's box `hull` in its frame (scaled), its four wheels at `wheels`
    /// (its axles, scaled), its wheels' radius `step`; or None where no landing has room. It lands upright on its heading (`upright`) with
    /// its middle where it is across the ground, let go `FLIP_DROP` over the highest ground under its four wheels there (`ground`, given a
    /// wheel's place in the world and the height to look down from, gives the ground's height under it: looked for from `step` over the
    /// ground it lay on there, the higher of its `Rest`'s plane and its lowest corner, so what stands higher beside it is not ground), or
    /// where no wheel has ground under it, over the height its lowest corner lay at; if its body has no room there (`room`, given the
    /// hummer's origin and turn), the same at a landing moved across the ground (`SHIFTS`, every `SHIFT_STEP` up to `MAX_SHIFT`), the
    /// nearest that has room.
    pub fn new(origin: Vec3, q: Quat, hull: Hull, wheels: [Vec3; 4], step: f32, ground: impl Fn(Vec3, f32) -> Option<f32>,
               room: impl Fn(Vec3, Quat) -> bool) -> Option<Flip> {
        let middle = (hull.lo + hull.hi) * 0.5;
        let corners = hull.corners();
        let to_q = upright(q);
        let mid = origin + q * middle;
        // (upright with its middle where it is, before it is put on the ground)
        let at = mid - to_q * middle;
        let rest = Rest::of(Mat4::from_rotation_translation(q, origin), hull);
        let steps = (MAX_SHIFT / SHIFT_STEP).round() as usize;
        let mut tried = std::iter::once(Vec2::ZERO).chain((1..=steps).flat_map(|k| SHIFTS.map(|d| d * (k as f32 * SHIFT_STEP))));
        tried.find_map(|shift| {
            let at = at + to_q * Vec3::new(shift.x, 0.0, shift.y);
            let under = wheels.iter().filter_map(|w| {
                let p = at + to_q * *w;
                ground(p, rest.height(Vec2::new(p.x, p.z)).max(rest.lowest) + step)
            }).reduce(f32::max);
            let land = Vec3::new(at.x, under.unwrap_or(rest.lowest) + FLIP_DROP, at.z);
            room(land, to_q).then(|| Flip { middle, corners, from: (mid, q), to: (land + to_q * middle, to_q), floor: rest.lowest.min(land.y - FLIP_DROP),
                                            moved: shift.length(), t: 0.0 })
        })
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

    /// How far across the ground its landing was moved from where it lay to find room (m): the log's.
    pub fn moved(&self) -> f32 {
        self.moved
    }
}

/// Sets down beyond the hull every character the righted hummer `v`, landed upright at `place`, stands on (the review of #635: a squad
/// member standing against the lying hull ended inside the upright one), as a wreck's doors set them down (play_vehicle_wreck.rs
/// `clear_the_doors`): the controlled character and every other character of the world, alive and present (`Squad`: the squad's members
/// and the map's own characters), but those aboard the player's ride (play_vehicle_riders.rs `aboard`: the body parked at its wheel, and
/// since #561 the riders, who sit inside the hull and would each be stood on). A character is stood on where its body reaches into the hull's
/// box by more than play_vehicles.rs `HULL_SLACK` (`Vehicle::near_hull`); it goes to the nearest spot beyond the hull on the side it is
/// nearer to, then round it, with ground and no one else on it (`Vehicle::out_of_hull`), keeping its facing and its camera's yaw
/// (play_vehicle_wreck.rs `set_down`); one with no such spot stays where it is. Each one's new place counts for those after it. Logged under
/// BF_VEHICLE_LOG (`log`). A guard: the characters' own collision pushes a body out of the hummer's as the hull turns into it (BF_TEST_NPC
/// frozen beside the lying hull on sdm_e10, or put in the landing's footprint two frames before it lands, ends touching the upright hull's
/// side, 2.12 m from its middle: none was stood on), so this moves only one that collision has left inside.
pub(super) fn clear_the_landing(v: &Vehicle, place: Mat4, player: &mut Player, squad: &mut Squad, game: &Game, now: f32, log: bool) {
    let present: Vec<&mut Player> = std::iter::once(player).chain(squad.0.iter_mut()).filter(|m| !m.absent && !m.dead && !super::vehicle_riders::aboard(m)).collect();
    let mut hips: Vec<Vec3> = present.iter().map(|m| m.position).collect();
    for (i, m) in present.into_iter().enumerate() {
        let feet = Vec3::new(m.position.x, m.position.y + GROUND + m.height, m.position.z);
        if !v.near_hull(place, feet) {
            continue;
        }
        let others: Vec<Vec3> = hips.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p).collect();
        let to = v.out_of_hull(place, feet, &others);
        if let Some(to) = to {
            super::vehicle_wreck::set_down(m, to);
            hips[i] = m.position;
        }
        if log {
            let what = to.map_or("no spot round it has ground: it stays".to_string(), |to| format!("set down at {to:.2}"));
            println!("t {now:.2}: {} lands where {} stands (feet {feet:.2}): {what}", name_of(v.name), who_name(m.who(), game));
        }
    }
}

/// What the righting stands at for the ride's hummer (`Righting::state`), kept by play_driving.rs `drive` each frame (`Righting::watch`):
/// whether the HUD's line shows (`Offered`), and what the log says of a press that does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Offer {
    /// no ride, one in a hummer that isn't driven (no wheels measured: play_driving.rs `Rig`), or the player not at its wheel (the
    /// controlled character isn't the body parked in the driver's seat, play_vehicles.rs `parks`: riding in another seat, #561)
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
            Offer::NoRide => "the player isn't at the wheel of a hummer that drives",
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

/// The righting's state (see the module notes): where it stands for the ride's hummer, how long that has been overturned and calm and how
/// long it has stirred, Y's ask this frame, a refusal for want of room, and BF_TEST_VEHICLE_RIGHT's entries.
#[derive(Resource, Default)]
pub(super) struct Righting {
    /// where it stands for the ride's hummer: written by `drive` (`watch`), after `control` has read it for the frame's press, so a press is
    /// answered by what the HUD showed when it was made
    pub state: Offer,
    /// how long the ride's hummer has been overturned and calm (s)
    calm: f32,
    /// how long it has not been calm (s): an offer goes once this reaches `STIR`
    stirred: f32,
    /// Y (or the hook) asked for the righting this frame with it offered: `drive` takes it (`take`)
    asked: bool,
    /// the last ask found no landing with room (`refuse`): the next frame's `control` says so on the message line (`refused`)
    blocked: bool,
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

    /// The frame's press (play_vehicles.rs `control`): `y` Y's press at the wheel of a ride, and BF_TEST_VEHICLE_RIGHT's next entry if it
    /// is due at `now` (one a frame, each once). Under a cutscene neither does anything (`cutscene`: the hook's entry is spent, as the
    /// button's press). With the righting offered (to the driver alone: `drive` keeps it so) it is asked for (`drive` takes it this frame);
    /// else nothing. Each press is logged with what came of it under BF_VEHICLE_LOG (`log`).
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

    /// The ask `drive` took found no landing with room for the hummer (play_driving.rs `Car::right`): the offer stays, and the next frame's
    /// `control` puts `NO_ROOM` on the message line (`refused`).
    pub fn refuse(&mut self) {
        self.blocked = true;
    }

    /// Takes a refusal for want of room (play_vehicles.rs `control`): whether the message line is to say `NO_ROOM`.
    pub fn refused(&mut self) -> bool {
        std::mem::take(&mut self.blocked)
    }

    /// The ride's hummer this frame (`drive`), named `name` for the log: flooded, being righted, upright, overturned and moving, or
    /// overturned and calm, which is offered once it has been so for `SETTLE` (`dt` the frame's time) and stays offered until it has stirred
    /// for `STIR`. The offer's coming and going is logged under BF_VEHICLE_LOG (`log`).
    pub fn watch(&mut self, now: f32, dt: f32, seen: Seen, name: u32, log: bool) {
        let calm = seen.overturned && seen.calm && !seen.flooded && !seen.flipping;
        self.calm = if calm { self.calm + dt } else { 0.0 };
        self.stirred = if seen.calm { 0.0 } else { self.stirred + dt };
        let state = if seen.flooded { Offer::Flooded }
            else if seen.flipping { Offer::Flipping }
            else if !seen.overturned { Offer::Upright }
            else if self.calm + 1e-4 >= SETTLE || (self.offered() && self.stirred + 1e-4 < STIR) { Offer::Offered }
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

    /// No ride this frame, or the player not at its wheel (`drive`): nothing offered, nothing asked.
    pub fn clear(&mut self) {
        self.state = Offer::NoRide;
        self.calm = 0.0;
        self.stirred = 0.0;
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

    /// A wheel's radius (play_driving.rs's tests' `rig`): how far over the ground it lay on a wheel's ground is looked for.
    const STEP: f32 = 0.575;

    /// Flat ground at height 0 under the whole world, as `Flip::new`'s `ground` gives it (none over where it is looked for from).
    fn flat(_: Vec3, top: f32) -> Option<f32> {
        (top >= 0.0).then_some(0.0)
    }

    /// Room everywhere, as `Flip::new`'s `room` gives it.
    fn open(_: Vec3, _: Quat) -> bool {
        true
    }

    /// The turn starts where the hummer lies, ends upright on its heading over the same place with its wheels' ground `FLIP_DROP` under it,
    /// rises at the half way, and never puts a corner of its box under the ground on the way: on its side and on its roof.
    #[test]
    fn a_flip_lands_it_upright_where_it_lay() {
        for deg in [90.0f32, -90.0, 180.0, 120.0] {
            let (origin, q) = rolled(0.4, deg);
            let mut f = Flip::new(origin, q, HULL, WHEELS, STEP, flat, open).expect("room");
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
        let kerb = |p: Vec3, top: f32| Some(if p.x > 10.0 { 0.3 } else { 0.0 }).filter(|&g| g <= top);
        let mut f = Flip::new(origin, q, HULL, WHEELS, STEP, kerb, open).expect("room");
        f.step(FLIP_TIME);
        assert!((f.pose().0.y - (0.3 + FLIP_DROP)).abs() < 1e-4, "{}", f.pose().0);
        let mut f = Flip::new(origin + Vec3::Y * 2.0, q, HULL, WHEELS, STEP, |_, _| None, open).expect("room");
        f.step(FLIP_TIME);
        assert!((f.pose().0.y - (2.0 + FLIP_DROP)).abs() < 1e-3, "{}", f.pose().0);
    }

    /// A wall's top beside it is not ground (the review of #635: a hummer on its side 0.3 m from a 3.2 m wall was set down on its top): the
    /// ground is looked for from a wheel's radius over the ground the hummer lay on, so the wall's top over that is never met, and the
    /// landing, whose upright box would stand in the wall, is moved away from it to the nearest with room, `SHIFT_STEP` at a time.
    #[test]
    fn a_flip_by_a_wall_lands_beside_it_and_not_on_it() {
        // (on its side heading yaw 0: its width along the world's x; a wall from x 11.43, 0.3 m past the side of its box at 11.13, 3.2 m tall)
        let (origin, q) = rolled(0.0, 90.0);
        let wall = 11.43;
        let lying = HULL.corners().iter().map(|c| (origin + q * *c).x).fold(f32::MIN, f32::max);
        assert!((lying - (wall - 0.3)).abs() < 0.01, "the box reaches {lying}");
        let ground = |p: Vec3, top: f32| if p.x >= wall { Some(3.2).filter(|&h| h <= top).or(Some(0.0)) } else { Some(0.0) }.filter(|&g| g <= top);
        // (room: the upright box, x from `HULL`'s lo to hi about the origin, short of the wall)
        let room = |o: Vec3, r: Quat| HULL.corners().iter().all(|c| (o + r * *c).x <= wall + 1e-3);
        let f = Flip::new(origin, q, HULL, WHEELS, STEP, ground, room).expect("room 0.3 m to the side");
        let landed = f.landing();
        assert!((landed.y - FLIP_DROP).abs() < 1e-4, "on the ground, not the wall's top: {landed}");
        let reach = HULL.corners().iter().map(|c| (landed + upright(q) * *c).x).fold(f32::MIN, f32::max);
        assert!(reach <= wall && reach > wall - SHIFT_STEP - 1e-3, "beside the wall: reaches {reach}");
        assert!(f.moved() > 0.25 && f.moved() < 0.35, "moved {}", f.moved());
        // (in a gap narrower than the upright hummer: no room anywhere within `MAX_SHIFT`)
        let boxed = |o: Vec3, r: Quat| HULL.corners().iter().all(|c| ((o + r * *c).x - 10.0).abs() <= 1.5);
        assert!(Flip::new(origin, q, HULL, WHEELS, STEP, flat, boxed).is_none());
    }

    /// Once righted, an overturned hummer's hubs are its axles' height over the ground its lowest corner lies on, upright on its heading
    /// with its middle where it lay: what the flood asks of a hummer on its side or its roof in lava.
    #[test]
    fn the_righted_pose_stands_its_hubs_over_the_ground_it_lies_on() {
        for deg in [90.0f32, 180.0] {
            let (origin, q) = rolled(0.4, deg);
            let hubs = WHEELS.map(|a| upright_pose(Mat4::from_rotation_translation(q, origin), HULL).transform_point3(a));
            let middle = origin + q * ((HULL.lo + HULL.hi) * 0.5);
            let want = Quat::from_rotation_y(0.4);
            for (hub, axle) in hubs.iter().zip(WHEELS) {
                assert!((hub.y - axle.y).abs() < 1e-4, "{deg}: {hub}");
                let at = middle - want * ((HULL.lo + HULL.hi) * 0.5) + want * axle;
                assert!(Vec2::new(hub.x - at.x, hub.z - at.z).length() < 1e-4, "{deg}: {hub} {at}");
            }
        }
        // (the level's scale is the axles' and the hull's: the hubs of a hummer drawn at twice its size twice as high)
        let (origin, q) = rolled(0.0, 90.0);
        let hubs = WHEELS.map(|a| upright_pose(Mat4::from_scale_rotation_translation(Vec3::splat(2.0), q, origin * 2.0), HULL).transform_point3(a));
        let low = HULL.corners().iter().map(|c| (origin * 2.0 + q * (*c * 2.0)).y).fold(f32::MAX, f32::min);
        assert!((hubs[0].y - (low + WHEELS[0].y * 2.0)).abs() < 1e-4, "{}", hubs[0]);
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
        // (a stir of a frame keeps it: the first push of the throttle on a hummer never driven)
        r.watch(0.0, dt, Seen { calm: false, ..over }, 0, false);
        assert!(r.offered(), "a frame's stir");
        r.watch(0.0, dt, over, 0, false);
        assert!(r.offered());
        // (one of `STIR` takes it away, and the wait starts again)
        for _ in 0..7 {
            r.watch(0.0, dt, Seen { calm: false, ..over }, 0, false);
            assert!(r.offered(), "under {STIR} s of stir");
        }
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
        r.refuse();
        assert!(r.refused() && !r.refused() && r.offered(), "a refusal is said once and the offer stays");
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
