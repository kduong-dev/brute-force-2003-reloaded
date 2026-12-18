//! Vehicles 5: what a driven hummer does to what it runs into, and what the world does to it (#557).
//!
//! **None of this is the game's.** The game has no moving hazard: its hummer (`fv_hummer`, h_f624d98a) is a plain object of type 2
//! with 100 hit points and a table of damage-type factors (BLADED x0.25, SONIC x5, EXPLOSION x10, BIOREACTIVE, GAS and PSYCHIC 0, the
//! rest 1), and no code in default.xbe is known that turns a moving object's speed into a damage message (the one impact-like damage
//! it has is a character's landing from a fall, FUN_0012b740). So the amounts, the speeds they start at and where a body ends up are
//! the demo's own inventions, in the constants below, each said to be so. What is the game's
//! is the path a hit goes down once it is made, and that is where every hit here goes:
//! * a character: `damage::Hit` (the record, FUN_0022c4d0: the roll, the own side's x0.7 share, FUN_0004b9c0) lands on it
//!   (`Hit::land`: the victim's step, skill and power-up factors, its factor for the damage type, 0x125600 and FUN_002232d0), and
//!   `hurt` takes the hit points, says the hurt or death lines and starts the death (FUN_00125f40), which the ragdoll's own shoves
//!   follow (`ragdoll::death_shoves`: the CBT_DEAD handler's request, FUN_00115f90);
//! * a breakable object: `Scenery::ram` is the damage message of a shot or a blast (`damage`: the type's factor, FUN_002232d0, its
//!   hit points, its death FUN_00156e50 / FUN_00157260 and its break's countdown and debris FUN_0015af20 / FUN_00156300, which
//!   start the debris and the blast of the type's list as for a shot, #85);
//! * the hummer itself: the same `Scenery::ram` on its own record, so its factors, its death and its wreck (play_vehicle_wreck.rs,
//!   #559) are the same as when a test hook or a blast hurts it.
//!
//! **The rules** (the constants' docs say where each number comes from; all are guesses):
//! * *A hummer's hull against a body* (`run_over`, each frame after the drive): the hull's box (`Car::body_box` at `Car::place`) against
//!   the body's three balls (`BALLS`, `BODY_RADIUS` each). How fast the hull closes on the body is the hull's velocity at the
//!   touch (`Car::velocity_at`: its speed and its turn) along the way out of the hull, less the part of the body's own velocity that
//!   takes it away from the hull (`closing_speed`): a scrape along a flank closes at nothing, as `Knock`'s speed is the part along
//!   the normal, and so does a character running into a hull that isn't moving, whose `last_velocity` is the step its legs asked
//!   for before the walls stopped it, not a blow (the review of #557: a squad mate running up to a hummer that was awake but
//!   stopped was hit again and again until it died). A ball that is deep in the box when the frame ends (a hull at 15 m/s moves a metre over a body in one frame at
//!   15 fps) goes out by the end or side the hull's motion relative to it came in through (`Frame::touch`), not the nearest, which
//!   for a body by a corner of the bumper is the flank, at no closing speed.
//!   - under `NUDGE_SPEED` nothing is done: the collision's own push (play.rs `collide`) is all there is;
//!   - up to `HURT_SPEED` the body is **pushed aside, unhurt**: put out of the hull along the way out and slid off the flank it is
//!     nearer to at `SHOVE_SPEED`, each frame it is touched. It is left where it stands once its ball is clear of the box, a tenth
//!     or two of a metre off the flank, and there the hull's own collision (main's: it takes a character within about half a
//!     metre of the flank along with the hull, whether it was pushed there or stood there, which this module doesn't touch or
//!     trace) may carry it forward the hull's length before it is left behind (the review of #557: not "left behind it, standing");
//!   - from `HURT_SPEED` it is **hurt**: `RAM_BASE` and `RAM_PER_SPEED` for each m/s past `HURT_SPEED` of damage type NORMAL, through
//!     the hit's path above, once for `HIT_GAP` s. A body that lives is set down beside the hull, on the flank it was nearer to
//!     (no knock-down: the game has none for the squad either, #471). One it kills is a corpse **thrown forward**: set down just
//!     clear of the hull along the way out of it, its ragdoll started at `THROW_SHARE` x the hull's velocity there, `THROW_SIDE` of
//!     its speed aside toward the flank the body was nearer to and `THROW_UP` m/s up (`death_velocity`: the dead body's own velocity
//!     is what the ragdoll starts with), and its death shoves asked: the hit's, a small push at `RAM_PUSH` on the body's root
//!     (`Target::Root`), and the game's up-kick as its own request.
//!   - A hit is by the driver when the player drives the hummer (`Hit::by`: **the friendly rule is the game's weapons' x0.7 own-side
//!     share**, FUN_0004b9c0, for a squad mate or an NPC of the driver's side, none for an enemy or a neutral); a hummer that rolls on
//!     with nobody in it hits by nobody (no share). The parked body of the ride isn't hit (it rides along beside the hummer), nor are
//!     its riders (#561, play_vehicle_riders.rs: inside the hull); with the player riding in another seat the driver at the wheel is
//!     the one a hit is by. The player's slot goes on the record (the stats' kill, #214, play_stats.rs) only while the driver is the
//!     character he controls (`players_drive`): an AI left at the wheel after a hand-over runs over for nobody's stats.
//! * *A hummer's hull against a breakable object* (`ram`, each frame before the drive): the hull's box, swept along this frame's move
//!   (`SWEEP_STEP` apart), against the box of the object's collision (`Arena::breakable_boxes`: the level's objects; the box of its
//!   model for one the test map's object tool put down, `LateBreakable`, which has no collision). When they meet and the hull is
//!   closing on the object at `HURT_SPEED` or more, the object takes the ram's damage as a shot's would (`Scenery::ram`, damage
//!   type NORMAL, by the driver), and when that kills it, it breaks then, before the hummer's own step (`damage` takes its collision
//!   out at once), so the hummer drives through where it stood and the object's debris and blast play as when it is shot.
//!   Its own cargo, anything that moves (`Arena::breakable_place`: a hummer's cargo, an object the map editor has moved: the box
//!   taken for it would be where it was), the other hummers and the turrets (their take-over, AI and wreck are another ticket's)
//!   aren't rammed, nor is anything by a hummer that has just been destroyed: in the frame of its death `ram` runs before the drive
//!   makes it its wreck's body. Slower than `HURT_SPEED` the object is a wall: it holds the hummer. The sweep asks nothing of what
//!   lies between the hull and the object (a wall: see the notes of the Vehicles 5 section of docs/play/vehicles.md).
//! * *A destroyed hummer's wreck's body* (#807, play_driving.rs `Car::wreck`, thrown by its blast and sliding and rolling to a rest,
//!   play_vehicle_wreck.rs) hits as a hummer that rolls on with nobody in it (`Car::hits`): bodies and breakables by the same rules,
//!   by nobody, until it rests. Bodies from the frame of its death: `run_over` runs after the drive, which makes it its wreck's body
//!   in that frame; breakables from the frame after: `ram` runs before the drive (above). The one it spares is the driver its
//!   destruction put out (`Car::spares`), whom it only pushes aside, as its blast spares him (#649), from the frame of the death:
//!   the drive names him as it makes the car the wreck's body, before `run_over` (play_driving.rs `become_wreck`).
//!   play_vehicle_wreck.rs `wreck` names him again with the kick, after `run_over`, which matters only for a car the drive didn't make
//!   so (one never driven, at rest in a frame with nothing else moving, or destroyed while it was being righted, #635, and made so
//!   where it lands: `Driving::make_wreck`), and `run_over` passes over such a car in that frame (it has none yet, it is asleep, or it
//!   hits nobody, dead and not yet its wreck's body: `Car::hits`). Its box is its wreck's (`Car::body_box`: the
//!   hull's across and along, from the wreck's floor to its roof), turned as it is turned, on its side or its roof. It isn't
//!   charged for its own knocks (`crash` charges only a hummer that is alive).
//! * *The world against the hummer* (`crash`, each frame before the ride's `control`): the hardest knock the hummer's body made in
//!   the last frame it was stepped (`Car::bump`: the ball that closed on a face fastest, along the face's normal, a wall, a rock, an
//!   unbroken object or the ground under the belly; not a tyre's) over `CRASH_SPEED` costs it `CRASH_PER_SPEED` hit points for each
//!   m/s past that, as damage type NORMAL by nobody. A crash is a few bounces: for `CRASH_GAP` s from the first knock charged, a
//!   knock is charged only what it adds to the hardest one charged in the window (`crash_charge`: a harder one pays the difference,
//!   an equal or softer one nothing), so a crash costs what its hardest knock does. The hummer slows by the collision's own solver
//!   (play_driving.rs): none of this takes speed off it, so it drives through a broken barrel and a body at its speed.
//!
//! **Where it runs.** In the ride's schedule (`VehicleUpdate`, play_vehicles.rs), nothing in `Update`: `crash` first, before the ride's
//! take-over (`control`), on the knock the last frame's drive left (`Car::bump` stays until the car is stepped again), so a hummer
//! it kills is seen destroyed by `control` in the same frame, which ends the ride (`End::Wrecked`), and the wreck's rider handling
//! (play_vehicle_wreck.rs, after `control`: the player put out alive and spared the wreck's blast, #649) then happens as for any
//! other death of the hummer, a frame after the knock; `ram` after the take-over and before the drive (so what it breaks no longer holds the hummer that frame);
//! `run_over` after the drive and its wheels and before the view. The wreck's swap for the model waits a frame after its blast
//! as for every death (play_vehicle_wreck.rs). A frame with no hummer driven does nothing here. A body is set
//! down in `VehicleUpdate`, after the frame's `Update`: its model is drawn where it was for one frame (the same as a ride's exit,
//! play_vehicles.rs `leave`), and its `prev_xz` goes with it so the next sweep isn't made through the hull.
//!
//! **Hooks.** None of its own: a frozen enemy or a friend in the way (`BF_TEST_NPC=<s>,<type>,<enemy|friend>,frozen,x,z`, `--test`), the
//! hummer put on open ground and driven (`BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`), a barrel or a crate put
//! down in its path (`BF_TEST_PLACE`), BF_VEHICLE_LOG (a line for each run-in, shove, ram and crash), BF_COMBAT_LOG,
//! BF_SCENERY_LOG and BF_RAGDOLL_LOG. docs/play/vehicles.md, "Vehicles 5", has the recipes and what each showed.

use std::collections::HashMap;
use std::sync::Arc;

use super::driving::{self, Car, Driving};
use super::scenery::Scenery;
use super::vehicles::{self, VehicleControl, VehicleUpdate, HUMMER};
use super::*;

/// The closing speed (m/s) under which the hull isn't taken to push a body: the collision's own push (play.rs `collide`, `walls`)
/// moves what it touches slower than this, a hummer creeping up on a character or a character leaning on a parked one. **Invented**:
/// a sixth of a walking pace (the squad's walk is about 1.8 m/s). play_vehicle_ai.rs takes it for the speed from which the ride's
/// engine is heard and a friend steps out of a hummer's way (#558).
pub(super) const NUDGE_SPEED: f32 = 0.3;
/// The closing speed (m/s) from which a hummer hurts what it runs into, and breaks a breakable object: slower, a body is pushed aside
/// unhurt and an object is a wall. **Invented**: a brisk jog, about the speed a hummer pulls away at in its first second.
/// play_vehicle_ai.rs takes it for the speed from which a body dives out of a hummer's way (#558).
pub(super) const HURT_SPEED: f32 = 3.0;
/// A run-in's damage at `HURT_SPEED`, and what each m/s above it adds (`RAM_PER_SPEED`): `ram_damage`. **Invented**: so that a ram at the
/// hummer's top speed (about 15 m/s) is 190, which kills any of the game's characters (the squad's 100 to 160) outright; at 8 m/s it
/// is 85, a hurt that most survive, which the factors then change.
const RAM_BASE: f32 = 10.0;
const RAM_PER_SPEED: f32 = 15.0;
/// The damage type of a run-in and a crash: NORMAL (`DTYPE` 0, the table of `Damage damage-type`), whose factor is 1 for everyone but
/// the characters and objects whose type lists another. **Invented**: the game's types are weapons'; none is a vehicle's. NORMAL is the
/// one the game's only impact-like damage deals, a character's landing from a fall (FUN_0012b740: a NORMAL record with no attacker), as
/// a crash's here has none either.
const RAM_DAMAGE_TYPE: i64 = 0;
/// The factor on a run-in's death shoves (`ragdoll::death_shoves`' weapon push, which a weapon's record carries, FUN_0022c4d0), which
/// names the root body (`ragdoll::Target::Root`, as every weapon's record names the body it met). **Invented**: a small one, as the
/// throw is the corpse's start velocity (`THROW_SHARE` and the rest) and the shove is only a little on top of it. `Ragdoll::shove`
/// gives the root min(8 x 2 x the damage x this, 300) x 0.9 N s (and nothing to the other bodies under a factor of 1): at 0.01 that is
/// 0.14 N s for each point of damage, 3 N s (0.3 m/s on the root's 9 kg) for a 3.7 m/s kill and 21 (2.3 m/s) for a 12 m/s one. The
/// first build asked it on no body (`Target::None`) at 0.25, which the game's request queue merges with the up-kick (the same body:
/// none) into one request of a factor over 36, an all-body shove of 67.5 N s, so a 3.7 m/s kill flew 14 m and a 12 m/s one 10 (the
/// review of #557); on the root it is its own request, and the up-kick (`UP_KICK`, the game's) stays its own. The ragdoll refuses
/// either while its root goes over 10 m/s (the game's rule), which a hit at speed's corpse does.
const RAM_PUSH: f32 = 0.01;
/// How fast (m/s) a pushed body slides off the flank it is nearer to while the hull is on it. **Invented**: twice the squad's walk.
const SHOVE_SPEED: f32 = 3.0;
/// What the ragdoll of a body the hummer killed is started with (`death_velocity`): `THROW_SHARE` of the hull's velocity at the touch,
/// `THROW_SIDE` of its level speed toward the flank the body was nearer to (`beside`), and `THROW_UP` m/s up. **Invented**.
/// The ragdoll's start rule pushes every body of it at 9 x that velocity (play_ragdoll.rs `START_IMPULSE`, the game's FUN_00127290 push
/// for a moving body) and so sends a limb of about 5 kg off at 1.7 times it: 0.85 gives the body's middle about 1.45 x the hull's
/// speed, a little over what a mass thirty times its own gives it (an inelastic collision's 1 plus the restitution), because the ragdoll's
/// own damping (`LINEAR_DAMPING`: a speed lost as e^-0.95 t) slows it where the hull, which keeps its speed, catches it up
/// within half a second: at 0.7 the corpse of a 14.6 m/s hit ended up on the hummer's hood; at 1.2 it flew 33 m. The side share
/// sends it clear of the hull's width (the hull's half width and a body's radius, 2.1 m) before the hull is on it, as an off-centre
/// hit throws a body off to one side, at a share of the speed so that a slow hit isn't thrown sideways harder than ahead. The lift is what a
/// bumper at that height gives a body's middle (about 0.6 m of rise).
const THROW_SHARE: f32 = 0.85;
const THROW_SIDE: f32 = 0.35;
const THROW_UP: f32 = 2.0;
/// The room left between the hull's box and a body set down beside or ahead of it (m). **Invented**: a hand's width.
const GAP: f32 = 0.1;
/// How long (s) a run-in's body isn't hurt by the same hummer again. **Invented**: the hull stays on a body that survives for a few
/// frames while it is set clear, and one hurt once is not hurt each of them.
const HIT_GAP: f32 = 1.0;
/// The knock (m/s, `Knock::speed`) a hummer's body takes without cost, and what each m/s past it costs in hit points
/// (`crash_damage`). **Invented**, in the shape of the game's fall (FUN_0012b740: nothing for a drop under 5 m, then more the further):
/// a hummer driven into a wall at its top speed (15 m/s) loses 60 of its 100, and one that bumps something at a jog (5 m/s)
/// nothing: the garage's partition at 5.08 m/s (#555's check) costs 0.48.
const CRASH_SPEED: f32 = 5.0;
const CRASH_PER_SPEED: f32 = 6.0;
/// How long (s) from a crash's first charge the same hummer's next knocks are charged only for what they add (`crash_charge`): a crash
/// bounces. **Invented**.
const CRASH_GAP: f32 = 0.5;
/// How fast (m/s) the hull must be moving toward a ball inside it, along a face's normal, for that face to be one the ball can have
/// come in by (`Frame::touch`): the closing speed under which nothing is done anyway (`NUDGE_SPEED`), so a face that moves at the ball
/// slower than that doesn't pick the way out.
const ENTRY_SPEED: f32 = NUDGE_SPEED;
/// The heights over a character's feet of the balls its body is taken as (each `BODY_RADIUS` across): knee-high to chest-high, which
/// covers the body's 1.9 m between the feet and the head (0.05 to 1.85) with a ball to spare. **Invented**: the game's character
/// body is a capsule of its own (the hit-part spheres, play_damage.rs `part_bodies`), which the hull isn't tested against.
const BALLS: [f32; 3] = [0.45, 0.95, 1.45];
/// How steep the hull's face a ball meets can be, as the up part of its normal (`Touch::n`), for it to be a side of the hull: a body
/// on the roof or under the belly is neither run over nor pushed. **Invented**.
const SIDE_NORMAL: f32 = 0.7;
/// How far apart (m) the hull's box is tested along its move this frame for a breakable object in its way: under a barrel's width
/// (0.9 m). The hull is 5.9 m long, so the boxes at the start and the end of a move of up to that meet whatever lies between; the
/// steps are for a frame longer than that (a hitch).
const SWEEP_STEP: f32 = 0.4;

/// What a hummer's run-in does to a body (a character or an object) closing at `closing` m/s: `RAM_BASE` from `HURT_SPEED` and
/// `RAM_PER_SPEED` more for each m/s past it; none under it.
fn ram_damage(closing: f32) -> f32 {
    if closing < HURT_SPEED { 0.0 } else { RAM_BASE + RAM_PER_SPEED * (closing - HURT_SPEED) }
}

/// What a knock of `speed` m/s costs the hummer: `CRASH_PER_SPEED` for each m/s past `CRASH_SPEED`; none under it.
fn crash_damage(speed: f32) -> f32 {
    (CRASH_PER_SPEED * (speed - CRASH_SPEED)).max(0.0)
}

/// What a knock of `speed` m/s is charged when the hardest knock already charged in its window is `paid` m/s (None: none yet):
/// what it adds to that one's cost (`crash_damage`), so a crash that bounces costs what its hardest knock does, however many it
/// is, and a harder one inside the window is not free (the review of #557: the first build charged the first knock and let any in
/// the next half second through free).
fn crash_charge(paid: Option<f32>, speed: f32) -> f32 {
    (crash_damage(speed) - paid.map_or(0.0, crash_damage)).max(0.0)
}

/// Whether a hummer's hit by `driver`, the body at the wheel of the player's ride, is the player's: his slot on the record
/// (`damage::Hit::slot`, #214), so a run-over's kill and a ram's break count in his stats. Only while the driver is the character he
/// controls (`me`, `Player::controlled`, not the map editor's stand-in): after a hand-over to a rider (#561) the body left at the
/// wheel is an AI's, whose hits are nobody's, as its shots are. The product owner's rule (a run-over counts for the player driving);
/// Reloaded's own, as the game has no hummer.
fn players_drive(driver: Option<Who>, me: &Player) -> bool {
    driver.is_some_and(|d| d == me.who()) && me.controlled && !me.stand_in
}

/// A hummer's hull box in the world: where its body is (`Car::place`, `Car::body_box`), for the tests below.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// the box's middle
    middle: Vec3,
    /// the box's three axes (the hummer's own x, y and z in the world: the unit vectors)
    axes: [Vec3; 3],
    /// the box's half sizes along them
    half: Vec3,
}

/// Where a ball meets the hull (`Frame::touch`): the way out of it (the unit vector from the box toward the ball's middle, the
/// world's), how far into it the ball is (m) and the box's point that is nearest the ball's middle (the world's).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Touch {
    n: Vec3,
    depth: f32,
    at: Vec3,
}

impl Frame {
    /// The box `lo..hi` of a hummer's frame (`Car::body_box`: scaled, from the model's origin) of the hummer placed at `place`
    /// (`Car::place`: the model's origin and turn).
    fn of(place: &Transform, (lo, hi): (Vec3, Vec3)) -> Frame {
        let q = place.rotation;
        Frame { middle: place.translation + q * ((lo + hi) * 0.5), axes: [q * Vec3::X, q * Vec3::Y, q * Vec3::Z], half: (hi - lo) * 0.5 }
    }

    /// The same box moved by `by`.
    fn moved(&self, by: Vec3) -> Frame {
        Frame { middle: self.middle + by, ..*self }
    }

    /// A world point in the box's frame (from its middle, along its axes).
    fn local(&self, p: Vec3) -> Vec3 {
        let d = p - self.middle;
        Vec3::new(d.dot(self.axes[0]), d.dot(self.axes[1]), d.dot(self.axes[2]))
    }

    /// The world's point of a point `l` of the box's frame.
    fn world(&self, l: Vec3) -> Vec3 {
        self.middle + self.axes[0] * l.x + self.axes[1] * l.y + self.axes[2] * l.z
    }

    /// Where the ball of middle `c` and radius `r` meets the box: None if it is clear of it. `rel` is the hull's velocity relative to
    /// the ball (the world's). A ball whose middle is inside the box has been run over, and leaves it by an end or a side, not its top
    /// or bottom (the box is 1.8 m deep, so the top and the bottom are nearer than the front to a body's middle; the way out is that
    /// face's normal, the depth the way to its far side and the ball's radius). Which of the four: the one the hull's motion relative to
    /// the ball came in through, the one it touched last: of the faces the hull moves toward the ball at (`ENTRY_SPEED` or more along its
    /// normal), the one the ball's surface met least time ago, `(its depth under the face's plane + r) / that speed`. For a fast hull at
    /// a low frame rate that is the front for a body by the bumper's corner; the nearest face, which it falls back on when the hull
    /// moves at none (or `rel` is zero), is the flank there, at no closing speed, and the hit was missed (the review of #557).
    fn touch(&self, c: Vec3, r: f32, rel: Vec3) -> Option<Touch> {
        let l = self.local(c);
        let q = l.clamp(-self.half, self.half);
        let d = l - q;
        let dist = d.length();
        if dist > r {
            return None;
        }
        if dist > 1e-6 {
            let n = (self.axes[0] * d.x + self.axes[1] * d.y + self.axes[2] * d.z) / dist;
            return Some(Touch { n, depth: r - dist, at: self.world(q) });
        }
        let toward = Vec3::new(rel.dot(self.axes[0]), rel.dot(self.axes[1]), rel.dot(self.axes[2]));
        let mut came: Option<(usize, f32, f32)> = None;
        for k in [0, 2] {
            for sign in [1.0, -1.0] {
                let speed = toward[k] * sign;
                if speed >= ENTRY_SPEED {
                    let time = (self.half[k] - sign * l[k] + r) / speed;
                    if came.is_none_or(|b| time < b.2) {
                        came = Some((k, sign, time));
                    }
                }
            }
        }
        let (k, sign) = came.map_or_else(|| {
            let out = self.half - l.abs();
            let k = if out.x <= out.z { 0 } else { 2 };
            (k, if l[k] >= 0.0 { 1.0 } else { -1.0 })
        }, |(k, sign, _)| (k, sign));
        let mut face = l;
        face[k] = sign * self.half[k];
        Some(Touch { n: self.axes[k] * sign, depth: self.half[k] - sign * l[k] + r, at: self.world(face) })
    }
}

/// Where a standing character with its feet at `feet` meets the hull: of its balls (`BALLS`, `BODY_RADIUS`) that touch a side of it
/// (`SIDE_NORMAL`: a ball on the roof or under the belly doesn't count), the deepest. `rel` gives the hull's velocity relative to the
/// body at a world point (`Frame::touch` takes it at each ball's middle). None if no ball touches.
fn meets(frame: &Frame, feet: Vec3, rel: impl Fn(Vec3) -> Vec3) -> Option<Touch> {
    BALLS.iter().filter_map(|h| { let c = feet + Vec3::Y * *h; frame.touch(c, BODY_RADIUS, rel(c)) }).filter(|t| t.n.y.abs() < SIDE_NORMAL)
        .max_by(|a, b| a.depth.total_cmp(&b.depth))
}

/// What a hull makes of a body it meets (`contact`): where (`Touch`), the hull's velocity there and how fast it closes on the body there.
#[derive(Clone, Copy, Debug)]
struct Contact {
    touch: Touch,
    hull: Vec3,
    speed: f32,
}

/// The hull `frame`'s meeting with a standing character with its feet at `feet` and its own velocity `body` (`Player::last_velocity`):
/// where they meet (`meets`, the hull's velocity relative to the body at a point being `hull_at(point) - body`), then the hull's
/// velocity at that touch and the closing speed there (`closing_speed`). None if they don't meet.
fn contact(frame: &Frame, feet: Vec3, hull_at: impl Fn(Vec3) -> Vec3, body: Vec3) -> Option<Contact> {
    let touch = meets(frame, feet, |p| hull_at(p) - body)?;
    let hull = hull_at(touch.at);
    Some(Contact { touch, hull, speed: closing_speed(hull, body, touch.n) })
}

/// How fast the hull closes on a body: the hull's velocity at the touch along the way out of the hull (`Touch::n`, from the hull toward
/// the body), less the part of the body's own velocity that takes it away from the hull (`max(body . n, 0)`): positive when the hull
/// moves at the body, nothing for a scrape along a flank, and less for a body moving off from the hull. What the body does toward the
/// hull isn't counted: a character's `last_velocity` is the step its legs asked for, taken before the walls stop it, so one running
/// into a hull that stands (or leaning on one that creeps) would be struck by its own run (the review of #557).
fn closing_speed(hull: Vec3, body: Vec3, n: Vec3) -> f32 {
    hull.dot(n) - body.dot(n).max(0.0)
}

/// Where a body with its feet at `feet`, touched as `t` says, stands when it is put out of the hull along the way out: its depth
/// (taken along the way's level part, the body being upright) and `GAP` further.
fn out_along(feet: Vec3, t: &Touch) -> Vec3 {
    let level = Vec2::new(t.n.x, t.n.z);
    let share = level.length();
    if share < 1e-3 {
        return feet;
    }
    let way = level / share;
    feet + Vec3::new(way.x, 0.0, way.y) * (t.depth / share + GAP)
}

/// Where the flank the body at `feet` is nearer to (the hull's own right, at its middle line) is, for it: `BODY_RADIUS` and `GAP` off the
/// hull's side, along the hull where the body is, at the body's height. Also which way along the ground the flank lies from the
/// body (its level unit vector, outward from the hull).
fn beside(frame: &Frame, feet: Vec3) -> (Vec3, Vec3) {
    let l = frame.local(feet);
    let side = if l.x >= 0.0 { 1.0 } else { -1.0 };
    let spot = frame.world(Vec3::new(side * (frame.half.x + BODY_RADIUS + GAP), l.y, l.z));
    let out = Vec3::new(frame.axes[0].x, 0.0, frame.axes[0].z).normalize_or_zero() * side;
    (Vec3::new(spot.x, feet.y, spot.z), out)
}

/// Whether the box `f` meets the axis-aligned box `lo..hi` (the world's): the separating axis test on the 15 axes, the world's three, the box's
/// three and the nine they make in pairs.
fn obb_meets_aabb(f: &Frame, lo: Vec3, hi: Vec3) -> bool {
    let c = (lo + hi) * 0.5;
    let e = (hi - lo) * 0.5;
    let t = c - f.middle;
    let world = [Vec3::X, Vec3::Y, Vec3::Z];
    let mut axes = [Vec3::ZERO; 15];
    axes[..3].copy_from_slice(&world);
    axes[3..6].copy_from_slice(&f.axes);
    for (i, a) in world.iter().enumerate() {
        for (j, b) in f.axes.iter().enumerate() {
            axes[6 + i * 3 + j] = a.cross(*b);
        }
    }
    axes.iter().filter(|a| a.length_squared() > 1e-8).all(|a| {
        let a = a.normalize();
        let ra = e.x * a.x.abs() + e.y * a.y.abs() + e.z * a.z.abs();
        let rb = f.half.x * f.axes[0].dot(a).abs() + f.half.y * f.axes[1].dot(a).abs() + f.half.z * f.axes[2].dot(a).abs();
        t.dot(a).abs() <= ra + rb
    })
}

/// Whether the box `f`, moved along `by` (this frame's move) in `SWEEP_STEP` steps, meets the axis-aligned box `lo..hi` at any of them.
fn swept_meets(f: &Frame, by: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let steps = ((by.length() / SWEEP_STEP).ceil() as usize).max(1);
    (0..=steps).any(|k| obb_meets_aabb(&f.moved(by * (k as f32 / steps as f32)), lo, hi))
}

/// The axis-aligned box round the box `lo..hi` (an object's own frame) placed at `place`.
fn world_box(place: &Transform, lo: Vec3, hi: Vec3) -> (Vec3, Vec3) {
    (0..8).map(|i| place.transform_point(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y },
                                                   if i & 4 == 0 { lo.z } else { hi.z })))
        .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(p), b.max(p)))
}

/// What the impact systems keep between frames (`ram`, `run_over`, `crash`): the breakable objects' boxes, and who was hit or charged
/// when. Made empty; dropped by `ram` when no hummer is driven (a map's end).
#[derive(Resource, Default)]
pub(super) struct Impacts {
    /// the arena the boxes are of (held, so a new map's arena can't be taken for it by an address that was reused) and its breakable
    /// objects' boxes (`Arena::breakable_boxes`), taken at the first frame a hummer is driven in it, and again when the arena is
    /// replaced by a copy (a wreck's collision put in, `Arena::place`)
    boxes: Option<(Arc<world::Arena>, HashMap<usize, (Vec3, Vec3)>)>,
    /// the bodies a hummer hurt lately: (the hummer's level object, who, the sim time), for `HIT_GAP`
    hit: Vec<(u32, Who, f32)>,
    /// the hummers charged for a knock lately (`Charged`), for `CRASH_GAP`
    crashed: Vec<Charged>,
}

/// A crash being paid for (`crash`): the hummer's level object, the sim time its window opened (the first knock charged) and the hardest
/// knock charged in it (m/s).
#[derive(Clone, Copy, Debug)]
struct Charged {
    object: u32,
    since: f32,
    speed: f32,
}

/// The impact systems, in the ride's schedule (see the module notes): nothing in `Update`, so no other schedule's order moves.
pub fn plugin(app: &mut App) {
    app.init_resource::<Impacts>()
        .add_systems(VehicleUpdate, crash.before(vehicles::control).run_if(in_state(AppState::Playing)))
        .add_systems(VehicleUpdate, ram.after(vehicles::control).before(driving::drive).run_if(in_state(AppState::Playing)))
        .add_systems(VehicleUpdate, run_over.after(driving::pose_wheels).before(super::vehicle_camera::place_view)
            .run_if(in_state(AppState::Playing)));
}

/// The breakable objects the hummers' hulls run into, before the drive moves them (see the module notes): for each hummer moving and whole
/// (`Car::whole`: not one this frame's knock or blast has destroyed) or a wreck's body (#807, `Car::hits`: by nobody), each intact breakable object with a debris list
/// (`Scenery::rammable`: not a turret) other than a hummer, the hummer's own cargo and anything that moves (`Arena::breakable_place`:
/// the boxes are taken once, where the level put things), whose box (the arena's, or the model's for a late one) the hull's box meets
/// along this frame's move, and the hummer closes on at `HURT_SPEED` or more (its velocity at the hull's point nearest the object's
/// middle, along the line to it), takes `ram_damage` of type NORMAL as a shot's damage message, by the player when the player drives
/// the hummer, pushed at the point struck along the hummer's way. One it kills breaks at once (`Scenery::ram`). BF_VEHICLE_LOG logs each.
fn ram(mut impacts: ResMut<Impacts>, driving: Res<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, player: Res<Player>, game: Res<GameData>,
       mut scenery: ResMut<Scenery>) {
    if driving.cars().is_empty() {
        impacts.boxes = None;
        return;
    }
    let dt = frame_dt(&time);
    let Some(arena) = world::arena() else { return };
    let cars: Vec<&Car> = driving.cars().iter().filter(|c| !c.asleep && c.hits(&arena)).collect();
    if dt <= 0.0 || cars.is_empty() {
        return;
    }
    let current = impacts.boxes.as_ref().is_some_and(|(a, _)| Arc::ptr_eq(a, &arena));
    if !current {
        impacts.boxes = Some((arena.clone(), arena.breakable_boxes()));
    }
    let Some((_, boxes)) = impacts.boxes.as_ref() else { return };
    let (now, log) = (player.sim_time, std::env::var("BF_VEHICLE_LOG").is_ok());
    for car in cars {
        let frame = Frame::of(&car.place(), car.body_box());
        // (by the driver, whoever the player controls: #561, a hand-over to a rider leaves him at the wheel;
        // the player's when he is the one at the wheel, `players_drive`, #214)
        let by = ctl.riding().filter(|v| v.object as u32 == car.object).and(ctl.driver());
        let slot = players_drive(by, &player);
        // (its own cargo, which its body doesn't meet either, and itself)
        let own: Vec<usize> = car.skipped().iter().filter_map(|&o| arena.breakable(o as usize)).collect();
        let go = car.velocity();
        let moved = go * dt;
        let rammable: Vec<_> = scenery.rammable().filter(|r| r.kind != HUMMER && !own.contains(&r.index)).collect();
        for r in rammable {
            let found = match r.bounds {
                Some((lo, hi)) => Some(world_box(&r.place, lo, hi)),
                None => boxes.get(&r.index).copied(),
            };
            let Some((lo, hi)) = found else { continue };
            if !swept_meets(&frame, moved, lo, hi) || arena.breakable_place(r.index).is_some() {
                continue;
            }
            let middle = (lo + hi) * 0.5;
            let near = frame.world(frame.local(middle).clamp(-frame.half, frame.half));
            let way = (middle - near).normalize_or_zero();
            let closing = car.velocity_at(near).dot(if way == Vec3::ZERO { go.normalize_or_zero() } else { way });
            if closing < HURT_SPEED {
                continue;
            }
            let amount = ram_damage(closing);
            if log {
                println!("t {now:.2}: {} runs into breakable {} (h_{:08x}) at {closing:.2} m/s: {amount:.1} NORMAL at {near:.2}{}", vehicles::name_of(car.name), r.index, r.kind,
                         by.map_or(String::new(), |w| format!(", the player's ({})", who_name(w, &game.0))));
            }
            scenery.ram(&game.0, r.index, amount, RAM_DAMAGE_TYPE, near, go.normalize_or_zero(), by, slot, now);
        }
    }
}

/// The characters the hummers' hulls run into, after the drive has moved them (see the module notes). For each hummer moving and whole
/// (`Car::whole`) or a wreck's body (#807, `Car::hits`: by nobody, and the driver its destruction put out, `Car::spares`, only pushed aside)
/// and each character of the world, alive and present, but not the body parked in the ride nor a rider (#561) nor one
/// lying limp, thrown out of a hummer (#668): where the character's balls
/// meet the hull's box and how fast the hull closes on it there (`contact`: the hull's velocity at the touch along the way out, less
/// what the character's own `last_velocity` takes it away at) says what happens: nothing under `NUDGE_SPEED`; the body put out of the
/// hull and slid aside, unhurt, under `HURT_SPEED` (and for `HIT_GAP` s after a hit that left it alive); and from `HURT_SPEED` the hit,
/// once for `HIT_GAP` s: `ram_damage` of type NORMAL through `Hit` (by the driver's body when it is the player's ride, the player at the wheel or in another seat: the own side's
/// x0.7), `hurt`, then a survivor set down beside the hull (`beside`) and the dead thrown (`out_along`, the start velocity of the
/// ragdoll, `death_shoves`: the hit's small push on the root and the game's up-kick). A body is set only where `Arena::clear` says it
/// stands; a spot with none leaves it where it is (the collision's own push has it). Its `prev_xz` goes with it. BF_VEHICLE_LOG logs each.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_over(mut impacts: ResMut<Impacts>, driving: Res<Driving>, ctl: Res<VehicleControl>, time: Res<Time>, mut player: ResMut<Player>,
            mut squad: ResMut<Squad>, game: Res<GameData>, difficulty: Res<super::damage::Difficulty>) {
    let dt = frame_dt(&time);
    let Some(arena) = world::arena() else { return };
    let cars: Vec<&Car> = driving.cars().iter().filter(|c| !c.asleep && c.hits(&arena)).collect();
    if dt <= 0.0 || cars.is_empty() || script::in_cutscene() {
        return;
    }
    let (now, log) = (player.sim_time, std::env::var("BF_VEHICLE_LOG").is_ok());
    impacts.hit.retain(|h| now >= h.2 && now - h.2 < HIT_GAP);
    for car in cars {
        let frame = Frame::of(&car.place(), car.body_box());
        let name = vehicles::name_of(car.name);
        // (who drives it: the body parked in the player's ride, when it is in it, whoever the player controls: #561, a hand-over to a rider
        // leaves the driver at the wheel)
        let driver = ctl.riding().filter(|v| v.object as u32 == car.object).and(ctl.driver())
            .and_then(|d| std::iter::once(&*player).chain(squad.0.iter()).find(|m| m.who() == d).map(|m| (d, m.team)));
        // (the player's run-over when he is the one at the wheel, not an AI left there: `players_drive`, #214)
        let slot = players_drive(driver.map(|(d, _)| d), &player);
        // (nor anyone in its seats, #561: the riders ride inside the hull, play_vehicle_riders.rs; nor one lying limp, thrown out of a
        // hummer, #668: its ragdoll has its body, whose place this would move for a frame, and the hull passes it as it passes the dead
        // and a shot passes it, play_vehicle_seated.rs `lying`. The demo's own)
        for m in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            if m.dead || m.absent || super::vehicle_riders::aboard(m) || super::vehicle_seated::lying(m) {
                continue;
            }
            let feet = Vec3::new(m.position.x, m.position.y + GROUND + m.height, m.position.z);
            let Some(Contact { touch: t, hull, speed }) = contact(&frame, feet, |p| car.velocity_at(p), m.last_velocity) else { continue };
            if speed < NUDGE_SPEED {
                continue;
            }
            let who = m.who();
            let victim = who_name(who, &game.0);
            let fresh = !impacts.hit.iter().any(|h| h.0 == car.object && h.1 == who);
            // (the driver a wreck's destruction put out, #807: its blast spares him, #649, and so does its body)
            let spared = car.spares() == Some(who);
            if speed < HURT_SPEED || !fresh || spared {
                // pushed aside, unhurt: out of the hull, then slid off the flank it is nearer to
                let (_, outward) = beside(&frame, feet);
                let to = out_along(feet, &t) + outward * (SHOVE_SPEED * dt);
                let pushed = set_feet(&arena, m, to) || set_feet(&arena, m, out_along(feet, &t));
                if log {
                    println!("t {now:.2}: {name} pushes {victim} aside at {speed:.2} m/s: {}{}", if pushed { format!("to {to:.2}") } else { "no clear spot: left".to_string() },
                             if speed < HURT_SPEED { "" } else if spared { " (spared: its destruction put him out)" } else { " (hurt a moment ago)" });
                }
                continue;
            }
            // the hit
            let amount_in = ram_damage(speed);
            let mut hit = super::damage::Hit::new(amount_in, "run over by a hummer", RAM_DAMAGE_TYPE);
            // (by the driver of the player's ride, and with the player's slot on the record for the
            // stats' kill while he is the one at the wheel: `players_drive`, #214)
            if let Some((by, team)) = driver {
                hit = hit.by(by, team, m).from_slot(slot);
            }
            let amount = hit.land(m, &game.0, &difficulty, now);
            let (before, cause) = (m.health, chatter::Cause::hit(&hit));
            let (_, outward) = beside(&frame, feet);
            let launch = hull * THROW_SHARE + outward * (Vec2::new(hull.x, hull.z).length() * THROW_SIDE) + Vec3::Y * THROW_UP;
            hurt(m, &game.0, amount, cause, launch, t.at, -1);
            impacts.hit.push((car.object, who, now));
            let (flank, _) = beside(&frame, feet);
            let ahead = out_along(feet, &t);
            let mut spots = if m.dead { [ahead, flank] } else { [flank, ahead] }.into_iter();
            let placed = spots.find(|&s| set_feet(&arena, m, s));
            if m.dead {
                // (the ragdoll starts with the dead body's own velocity, `death_velocity`, where it has been put)
                m.last_velocity = launch;
                m.air_velocity = Vec3::new(launch.x, 0.0, launch.z);
                m.vy = launch.y;
                // (the hit's request names the root, at the root's place, as the game's records name the body they met: its own request,
                // with the up-kick's apart, `ragdoll::request`)
                ragdoll::death_shoves(m, ragdoll::Target::Root, super::missile::root_point(m), hull.normalize_or_zero(), amount, RAM_DAMAGE_TYPE, RAM_PUSH);
            }
            if log {
                println!("t {now:.2}: {name} runs into {victim} at {speed:.2} m/s (the hull's {:.2} m/s at {:.2}): {amount_in:.1} NORMAL, {amount:.1} after every factor, health {before:.1} -> {:.1} of {:.1}; {}",
                         hull.length(), t.at, m.health, m.max_health,
                         match (m.dead, placed) {
                             (true, Some(p)) => format!("dead: set down at {p:.2}, thrown at {launch:.2}"),
                             (true, None) => format!("dead: no clear spot to set it down, thrown at {launch:.2} from where it is"),
                             (false, Some(p)) => format!("set down beside the hull at {p:.2}"),
                             (false, None) => "no clear spot to set it down: left".to_string(),
                         });
            }
        }
    }
}

/// Puts the character `m` with its feet at `to` (level: its feet's height is the floor's there if the floor is within a step of where
/// they were, else they stay as high as they were), if a body stands there (`Arena::clear`): its position, and its `prev_xz` so the
/// next move isn't swept from where it was through the hull. False, and nothing changed, if the spot isn't clear.
fn set_feet(arena: &world::Arena, m: &mut Player, to: Vec3) -> bool {
    let from = m.position.y + GROUND + m.height;
    let floor = if m.action.airborne() { None } else {
        arena.floor_below(to.x, to.z, from + STEP_UP, world::Mover::of(m.controlled).body()).map(|f| f.0).filter(|g| from - g <= STEP_UP)
    };
    let feet = floor.unwrap_or(from);
    if !arena.clear(Vec2::new(to.x, to.z), BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, world::Mover::of(m.controlled)) {
        return false;
    }
    if let Some(g) = floor {
        m.position.y = g - GROUND;
        m.height = 0.0;
    }
    m.position.x = to.x;
    m.position.z = to.z;
    m.prev_xz = Vec2::new(to.x, to.z);
    true
}

/// What the world does to the hummers (see the module notes), at the start of the ride's frame, before `control`: the hardest knock each
/// one's body made in the last frame it was stepped (`Driving::bumps`: taken, so one is read once) over `CRASH_SPEED` costs the
/// hummer `crash_charge` of type NORMAL, by nobody, through its own record (`Scenery::ram`: its factors, and its death and wreck,
/// play_vehicle_wreck.rs, as any other damage's): the cost of the knock when none was charged in the last `CRASH_GAP` s, else only what
/// it adds to the hardest one charged since the window opened. A hummer that kills is seen destroyed by `control` in this frame, which
/// ends the ride with the player in it as for any other death of the hummer. A hummer already dead, broken or gone takes none.
/// BF_VEHICLE_LOG logs each charge.
pub(super) fn crash(mut impacts: ResMut<Impacts>, mut driving: ResMut<Driving>, game: Res<GameData>, player: Res<Player>, mut scenery: ResMut<Scenery>) {
    let bumps = driving.bumps();
    if bumps.is_empty() {
        return;
    }
    let Some(arena) = world::arena() else { return };
    let (now, log) = (player.sim_time, std::env::var("BF_VEHICLE_LOG").is_ok());
    impacts.crashed.retain(|c| now >= c.since && now - c.since < CRASH_GAP);
    for (object, knock) in bumps {
        let Some(b) = arena.breakable(object as usize).filter(|&b| !arena.is_dead(b) && !arena.is_broken(b) && !arena.is_gone(b)) else { continue };
        let open = impacts.crashed.iter().position(|c| c.object == object);
        let cost = crash_charge(open.map(|i| impacts.crashed[i].speed), knock.speed);
        if cost <= 0.0 {
            continue;
        }
        let before = scenery.hit_points(b).unwrap_or(0.0);
        scenery.ram(&game.0, b, cost, RAM_DAMAGE_TYPE, knock.at, Vec3::ZERO, None, false, now);
        match open {
            // (the window stays where it opened; the hardest knock in it is this one now)
            Some(i) => impacts.crashed[i].speed = knock.speed,
            None => impacts.crashed.push(Charged { object, since: now, speed: knock.speed }),
        }
        if log {
            println!("t {now:.2}: object {object} (a hummer) is knocked at {:.2} m/s at {:.2} (material {}): {cost:.1} NORMAL{}, hit points {before:.1} -> {:.1}", knock.speed, knock.at,
                     knock.material, if open.is_some() { " (what it adds to the crash's hardest knock)" } else { "" }, scenery.hit_points(b).unwrap_or(0.0).max(0.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hummer's hull as sdm_e10's (x -1.72..1.73, y 0.45..2.27, z -2.88..2.97), standing where it is put, facing -z.
    fn hull(at: Vec3, yaw: f32) -> Frame {
        Frame::of(&Transform { translation: at, rotation: Quat::from_rotation_y(yaw), scale: Vec3::ONE }, (Vec3::new(-1.72, 0.45, -2.88), Vec3::new(1.73, 2.27, 2.97)))
    }

    /// #214: a hummer's hit carries the player's slot only with the character he controls at the wheel: not an AI left there after a
    /// hand-over to a rider (#561), not with nobody at the wheel, not the map editor's stand-in.
    #[test]
    fn the_player_at_the_wheel() {
        let mut me = Player::new(0);
        me.controlled = true;
        assert!(players_drive(Some(me.who()), &me));
        assert!(!players_drive(Some(Who::Squad(1)), &me), "an AI at the wheel, the player in another seat");
        assert!(!players_drive(None, &me), "nobody at the wheel");
        me.stand_in = true;
        assert!(!players_drive(Some(me.who()), &me), "the map editor's stand-in");
        me.stand_in = false;
        me.controlled = false;
        assert!(!players_drive(Some(me.who()), &me), "a character the player doesn't control");
    }

    /// #557: the run-in's damage starts at `HURT_SPEED` with `RAM_BASE` and grows `RAM_PER_SPEED` a m/s; the crash's is nothing up to
    /// `CRASH_SPEED` and `CRASH_PER_SPEED` a m/s past it.
    #[test]
    fn the_damage_grows_with_the_speed() {
        assert_eq!(ram_damage(0.0), 0.0);
        assert_eq!(ram_damage(HURT_SPEED - 0.01), 0.0);
        assert_eq!(ram_damage(HURT_SPEED), RAM_BASE);
        assert!((ram_damage(15.0) - (RAM_BASE + RAM_PER_SPEED * 12.0)).abs() < 1e-4);
        assert!(ram_damage(8.0) < ram_damage(9.0));
        assert_eq!(crash_damage(CRASH_SPEED), 0.0);
        assert_eq!(crash_damage(1.0), 0.0);
        assert!((crash_damage(15.0) - 60.0).abs() < 1e-4);
        // (the garage's partition at 5.08 m/s costs half a point, not nothing)
        assert!((crash_damage(5.08) - 0.48).abs() < 1e-4);
    }

    /// #557 (the review): a crash is charged once for its hardest knock: the first pays its cost, an equal or softer one in the window
    /// nothing, a harder one the difference; and the charges of a bouncing crash add up to the cost of its hardest.
    #[test]
    fn a_crash_costs_what_its_hardest_knock_does() {
        assert!((crash_charge(None, 15.0) - 60.0).abs() < 1e-4);
        assert_eq!(crash_charge(None, 4.0), 0.0);
        assert_eq!(crash_charge(Some(9.0), 7.0), 0.0);
        assert_eq!(crash_charge(Some(9.0), 9.0), 0.0);
        assert!((crash_charge(Some(9.0), 12.0) - 18.0).abs() < 1e-4);
        // (9, then a bounce of 7, then 12: 24 + 0 + 18 = the 42 of the 12 alone)
        let mut paid = None;
        let mut total = 0.0;
        for knock in [9.0, 7.0, 12.0, 10.0] {
            total += crash_charge(paid, knock);
            paid = Some(paid.map_or(knock, |p: f32| p.max(knock)));
        }
        assert!((total - crash_damage(12.0)).abs() < 1e-4, "{total}");
    }

    /// #557: a ball outside the box is clear of it past its radius, touches a face by how far it is in (the way out the face's
    /// normal), and one whose middle is inside leaves by the nearest face.
    #[test]
    fn a_ball_meets_the_box_by_its_nearest_face() {
        let f = Frame { middle: Vec3::ZERO, axes: [Vec3::X, Vec3::Y, Vec3::Z], half: Vec3::new(1.0, 1.0, 2.0) };
        assert!(f.touch(Vec3::new(0.0, 0.0, 3.0), 0.5, Vec3::ZERO).is_none());
        let t = f.touch(Vec3::new(0.0, 0.0, 2.3), 0.5, Vec3::ZERO).unwrap();
        assert!((t.n - Vec3::Z).length() < 1e-5 && (t.depth - 0.2).abs() < 1e-5 && (t.at - Vec3::new(0.0, 0.0, 2.0)).length() < 1e-5, "{t:?}");
        // (past a corner: the way out is from the corner, not a face's)
        let t = f.touch(Vec3::new(1.2, 0.0, 2.2), 0.5, Vec3::ZERO).unwrap();
        assert!((t.n - Vec3::new(0.2, 0.0, 0.2).normalize()).length() < 1e-5 && (t.depth - (0.5 - 0.2 * 2f32.sqrt())).abs() < 1e-5, "{t:?}");
        // (inside: by the nearest face, the way to its far side)
        let t = f.touch(Vec3::new(0.2, 0.0, 1.9), 0.4, Vec3::ZERO).unwrap();
        assert!((t.n - Vec3::Z).length() < 1e-5 && (t.depth - 0.5).abs() < 1e-5 && (t.at - Vec3::new(0.2, 0.0, 2.0)).length() < 1e-5, "{t:?}");
        let t = f.touch(Vec3::new(-0.9, 0.0, 0.0), 0.4, Vec3::ZERO).unwrap();
        assert!((t.n + Vec3::X).length() < 1e-5, "{t:?}");
    }

    /// #557: the box turns with the hummer: a hummer turned a quarter (its front, -z, to -x) is touched at its nose by a ball at -x.
    #[test]
    fn the_box_turns_with_the_hummer() {
        let f = hull(Vec3::new(10.0, 0.0, 5.0), std::f32::consts::FRAC_PI_2);
        // (yaw 90 degrees takes -z to -x: the front is toward -x, 2.88 m from the middle of the box's z span)
        let nose = f.world(Vec3::new(0.0, 0.0, -f.half.z));
        assert!((nose.x - (10.0 - 2.88 - 0.045)).abs() < 0.1 && (nose.z - 5.0).abs() < 0.1, "{nose:?}");
        let t = f.touch(nose + Vec3::new(-0.3, 0.0, 0.0), 0.4, Vec3::ZERO).unwrap();
        assert!((t.n - Vec3::NEG_X).length() < 1e-4, "{t:?}");
    }

    /// #557: a character is run over where its balls meet a side of the hull: ahead of the bumper, deep in the front's way out; not
    /// on the roof, under it, or beside the hull out of its radius.
    #[test]
    fn a_character_is_met_at_the_hulls_sides() {
        let f = hull(Vec3::ZERO, 0.0);
        // (the front is -z: the hull's span is z -2.88..2.97)
        let at_rest = |_: Vec3| Vec3::ZERO;
        let t = meets(&f, Vec3::new(0.0, 0.0, -3.1), at_rest).unwrap();
        assert!((t.n - Vec3::NEG_Z).length() < 1e-4 && t.depth > 0.0, "{t:?}");
        // (the hull has moved over it: the middle of a ball inside, out by the front)
        let t = meets(&f, Vec3::new(0.0, 0.0, -2.0), at_rest).unwrap();
        assert!((t.n - Vec3::NEG_Z).length() < 1e-4 && t.depth > 0.4, "{t:?}");
        assert!(meets(&f, Vec3::new(0.0, 2.27, 0.0), at_rest).is_none(), "on the roof");
        assert!(meets(&f, Vec3::new(0.0, 0.0, -3.5), at_rest).is_none(), "clear ahead");
        assert!(meets(&f, Vec3::new(2.3, 0.0, 0.0), at_rest).is_none(), "clear beside");
        let t = meets(&f, Vec3::new(2.0, 0.0, 0.5), at_rest).unwrap();
        assert!((t.n - Vec3::X).length() < 1e-4, "{t:?}");
    }

    /// #557: the hull closes on a body ahead of it at its own speed, on one it passes along its flank at nothing, and on one
    /// walking away from it by what is left; a body's own approach adds nothing (the review: its `last_velocity` is the step its legs
    /// asked for, so a character running into a hull that stands would be struck by its own run).
    #[test]
    fn the_hull_closes_on_a_body_along_the_way_out() {
        let ahead = Vec3::NEG_Z;
        let go = Vec3::new(0.0, 0.0, -8.0);
        assert!((closing_speed(go, Vec3::ZERO, ahead) - 8.0).abs() < 1e-5);
        assert!(closing_speed(go, Vec3::ZERO, Vec3::X).abs() < 1e-5);
        assert!((closing_speed(go, Vec3::new(0.0, 0.0, -2.0), ahead) - 6.0).abs() < 1e-5);
        assert!(closing_speed(go, Vec3::new(0.0, 0.0, -9.0), ahead) < 0.0);
        // (a body running at the hull, 6 m/s along +z toward a hull that comes from -z: not added to the hull's 8 m/s, and nothing to a hull that stands)
        assert!((closing_speed(go, Vec3::new(0.0, 0.0, 6.0), ahead) - 8.0).abs() < 1e-5);
        assert_eq!(closing_speed(Vec3::ZERO, Vec3::new(0.0, 0.0, 6.0), ahead), 0.0);
        assert_eq!(closing_speed(Vec3::ZERO, Vec3::new(0.0, 0.0, -6.0), ahead), -6.0);
    }

    /// #557 (the review): a character running into a hummer that is awake but stopped is not run over, from the front, the side or inside
    /// the box: the closing speed is nothing under `NUDGE_SPEED`, whatever its legs ask for; and at 6 m/s toward a hull creeping at
    /// 1 m/s the blow is the hull's 1 m/s, not 7.
    #[test]
    fn a_character_running_into_a_hull_that_stands_is_not_hit() {
        let f = hull(Vec3::ZERO, 0.0);
        let stopped = |_: Vec3| Vec3::ZERO;
        // (the front is -z: a body in front of the bumper running at it, +z, 6 m/s)
        let c = contact(&f, Vec3::new(0.0, 0.0, -3.1), stopped, Vec3::new(0.0, 0.0, 6.0)).unwrap();
        assert!(c.speed < NUDGE_SPEED, "{c:?}");
        // (beside the flank, running in, -x toward the +x flank)
        let c = contact(&f, Vec3::new(2.0, 0.0, 0.5), stopped, Vec3::new(-6.0, 0.0, 0.0)).unwrap();
        assert!(c.speed < NUDGE_SPEED, "{c:?}");
        // (pressed into the box: the run goes on, the walls hold it, and it is not hit)
        let c = contact(&f, Vec3::new(0.5, 0.0, -2.5), stopped, Vec3::new(0.0, 0.0, 6.0)).unwrap();
        assert!(c.speed < NUDGE_SPEED, "{c:?}");
        // (the hull creeping at 1 m/s toward -z, the body running at it: 1 m/s, a push aside)
        let c = contact(&f, Vec3::new(0.0, 0.0, -3.1), |_| Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 6.0)).unwrap();
        assert!((c.speed - 1.0).abs() < 1e-4, "{c:?}");
    }

    /// #557 (the review): a ball deep in the box goes out by the face the hull came in through, not the nearest: a fast hull at a low
    /// frame rate (15 m/s at 15 fps moves a metre a frame) over a body by the bumper's corner leaves it 0.3 m from the flank and 1 m
    /// into the front, so the nearest face is the flank, at no closing speed, and the hit was missed.
    #[test]
    fn a_ball_deep_in_the_box_goes_out_by_the_face_the_hull_came_in_by() {
        let f = hull(Vec3::ZERO, 0.0);
        // (the hull's z span is -2.88..2.97 and its x -1.72..1.73; the middle of the ball 1 m in from the front, 0.3 m in from the -x flank)
        let c = Vec3::new(-1.42, 1.0, -1.88);
        let come = Vec3::new(0.0, 0.0, -15.0);
        let t = f.touch(c, BODY_RADIUS, come).unwrap();
        assert!((t.n - Vec3::NEG_Z).length() < 1e-5, "the front: {t:?}");
        assert!((t.depth - (1.0 + BODY_RADIUS)).abs() < 1e-3, "{t:?}");
        let near = f.touch(c, BODY_RADIUS, Vec3::ZERO).unwrap();
        assert!((near.n - Vec3::NEG_X).length() < 1e-5, "with no motion, the nearest: the flank {near:?}");
        // (and the hit that follows: the hull's 15 m/s at the front is the closing speed, and the body goes out ahead of the bumper)
        let feet = Vec3::new(-1.42, 0.0, -1.88);
        let hit = contact(&f, feet, |_| come, Vec3::ZERO).unwrap();
        assert!((hit.speed - 15.0).abs() < 1e-4, "{hit:?}");
        let out = out_along(feet, &hit.touch);
        assert!(out.z < -2.88 - BODY_RADIUS && (out.x - feet.x).abs() < 1e-5, "{out:?}");
        // (a hull that turns about its middle at 1 rad/s as it comes: the speed is read where the ball is)
        let turning = |p: Vec3| come + Vec3::Y.cross(p) * 1.0;
        assert!(contact(&f, feet, turning, Vec3::ZERO).unwrap().touch.n.z < -0.99);
        // (the hull moving along its length as it goes backward: the rear face, +z, is the one it came in by for a ball inside it)
        let back = f.touch(Vec3::new(0.2, 1.0, 1.9), BODY_RADIUS, Vec3::new(0.0, 0.0, 15.0)).unwrap();
        assert!((back.n - Vec3::Z).length() < 1e-5, "{back:?}");
        // (a hull sliding sideways at the flank: its side is the face)
        let side = f.touch(Vec3::new(1.5, 1.0, 0.0), BODY_RADIUS, Vec3::new(10.0, 0.0, -1.0)).unwrap();
        assert!((side.n - Vec3::X).length() < 1e-5, "{side:?}");
    }

    /// #557: a body is put out of the hull along the way out by its depth and `GAP` (the level part of it), and beside it on the
    /// flank it is nearer to, `BODY_RADIUS` and `GAP` off the side, along the hull where it stands.
    #[test]
    fn a_body_is_set_down_clear_of_the_hull() {
        let f = hull(Vec3::ZERO, 0.0);
        let feet = Vec3::new(0.4, 0.0, -2.0);
        let t = meets(&f, feet, |_| Vec3::ZERO).unwrap();
        let out = out_along(feet, &t);
        // (the depth of the deepest ball past the front face's plane, z -2.88, and the gap)
        assert!((out.z - (-2.88 - BODY_RADIUS - GAP)).abs() < 1e-3 && (out.x - 0.4).abs() < 1e-5 && out.y == 0.0, "{out:?}");
        assert!(meets(&f, out, |_| Vec3::ZERO).is_none());
        let (side, outward) = beside(&f, Vec3::new(0.4, 0.0, -2.0));
        assert!((side.x - (1.73 + BODY_RADIUS + GAP)).abs() < 1e-3 && (side.z + 2.0).abs() < 1e-5 && (outward - Vec3::X).length() < 1e-5, "{side:?}");
        assert!(meets(&f, side, |_| Vec3::ZERO).is_none());
        let (side, outward) = beside(&f, Vec3::new(-0.4, 0.0, 1.0));
        assert!(side.x < -1.7 - BODY_RADIUS && (outward + Vec3::X).length() < 1e-5, "{side:?}");
        // (turned: the flank is the hummer's own side)
        let g = hull(Vec3::ZERO, std::f32::consts::FRAC_PI_2);
        let (side, outward) = beside(&g, Vec3::new(0.0, 0.0, 0.4));
        assert!(side.z > 1.7 && (outward - Vec3::Z).length() < 1e-4 || side.z < -1.7 && (outward + Vec3::Z).length() < 1e-4, "{side:?} {outward:?}");
    }

    /// #557: the separating axis test finds a box's overlap with the world's, including past the corners of the turned box's own
    /// bounds: a box turned 45 degrees long along the diagonal meets a box on the diagonal and not one in the corner of its bounds.
    #[test]
    fn a_turned_box_meets_a_world_box_by_its_own_shape() {
        let f = Frame { middle: Vec3::ZERO, axes: [Quat::from_rotation_y(0.785_398_2) * Vec3::X, Vec3::Y, Quat::from_rotation_y(0.785_398_2) * Vec3::Z],
                        half: Vec3::new(0.5, 0.5, 3.0) };
        // (its long axis, z, turned 45 degrees about y, is along (1, 0, 1))
        let on = Vec3::new(2.3, 0.0, 2.3);
        let off = Vec3::new(2.3, 0.0, -2.3);
        let bx = |c: Vec3| (c - Vec3::splat(0.3), c + Vec3::splat(0.3));
        assert!(obb_meets_aabb(&f, bx(on).0, bx(on).1));
        assert!(!obb_meets_aabb(&f, bx(off).0, bx(off).1));
        assert!(obb_meets_aabb(&f, bx(Vec3::ZERO).0, bx(Vec3::ZERO).1));
        assert!(!obb_meets_aabb(&f, bx(Vec3::new(0.0, 2.0, 0.0)).0, bx(Vec3::new(0.0, 2.0, 0.0)).1));
    }

    /// #557: the box swept along the hummer's move meets a barrel that the box at the start of the move is short of: at the end of a
    /// 1.5 m move the barrel is under the hull's front, where it wasn't a frame before (its front 0.17 m short of it); a move of a tenth of
    /// that is still short.
    #[test]
    fn a_hull_meets_a_barrel_along_its_move() {
        let f = hull(Vec3::new(0.0, 0.0, 10.0), 0.0);
        // (a barrel 0.9 m wide at z 6.05 to 6.95, the hull's front at z 7.12 now and 5.62 after a move of 1.5 m)
        let (lo, hi) = (Vec3::new(-0.45, 0.0, 6.05), Vec3::new(0.45, 0.9, 6.95));
        let by = Vec3::new(0.0, 0.0, -1.5);
        assert!(!obb_meets_aabb(&f, lo, hi), "not yet");
        assert!(obb_meets_aabb(&f.moved(by), lo, hi), "at the end of the move");
        assert!(swept_meets(&f, by, lo, hi));
        assert!(!swept_meets(&f, Vec3::new(0.0, 0.0, -0.1), lo, hi));
        // (a move past the barrel's far side: its sides too, a barrel to the side of the path is not met)
        assert!(!swept_meets(&f, by, Vec3::new(3.0, 0.0, 6.05), Vec3::new(3.9, 0.9, 6.95)));
    }

    /// #557: an object's box turned and scaled by its placement: the box round the eight corners.
    #[test]
    fn an_objects_box_is_placed() {
        let place = Transform { translation: Vec3::new(1.0, 2.0, 3.0), rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), scale: Vec3::splat(2.0) };
        let (lo, hi) = world_box(&place, Vec3::new(-1.0, 0.0, -0.5), Vec3::new(1.0, 1.0, 0.5));
        // (scaled to x -2..2, y 0..2, z -1..1, turned a quarter: x -1..1, z -2..2, then moved)
        assert!((lo - Vec3::new(0.0, 2.0, 1.0)).length() < 1e-4 && (hi - Vec3::new(2.0, 4.0, 5.0)).length() < 1e-4, "{lo:?} {hi:?}");
    }
}
