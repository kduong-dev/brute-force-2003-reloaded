//! Vehicles (#984, #985, under the vehicles epic #552): how a body sits on a chair, in the hummer's cab and in the chopper's cockpit, for
//! play_vehicle_seated.rs, which draws the riders (and poses the bed's itself).
//!
//! **Nothing of it is the game's**: nobody rides its vehicles, and none of its clips sits (play_vehicle_seated.rs's notes). Since #984 the
//! cab has seats, a dashboard, a wheel and a console (play_vehicle_cab_design.rs), and a body among them can't keep its standing idle's
//! arms and stance: a gun carried across the chest is in the wheel, a hunched back has the face on it. So, over the idle its step gives:
//!  - **the hips** are kept still, level and square to the front (`settle`): an idle shifts its weight and a look-around twists its hips, which
//!    from a seat would push a heel into its box and a toe through the board;
//!  - **the trunk** is turned square to the front and straightened to `LEAN` (`straighten`): Brutus and the Ferals hunch 25 degrees on foot
//!    and the Seers' followers 40, and a look-around twists the shoulders, which would go through the seat's back. The head is kept looking
//!    the way it did, as far round as a neck goes (`LOOK`);
//!  - **the legs** are bent onto the floor (`bend`): the driver's feet before the pedals and the wheel's rim between his knees, the
//!    passenger's as on a chair, the pilot's before his own pedals; no foot in a console's side, through the toe board or in a pedal;
//!  - **what hangs of a robe** from the waist lies ahead under the thighs, its hem off the floor (`drape`): the Seers'; and what hangs down a
//!    back, the priests' capes, stays before the seat's (`tuck`);
//!  - **the hands** (`hold`): the driver's round the wheel's rim, "a quarter to three" and a little up, the passenger's laid on its
//!    thighs, the pilot's round the grips of his two sticks, the fingers curled round the ones and loose on the others.
//! While one uses a medkit where it sits the arms are the clip's own (`Sit::hands`), but its hands stay in the room there is before the seat
//! (`keep_in`). A front passenger leaning out of its window (#679) goes over from this pose to another, play_vehicle_seated.rs's own.
//!
//! **What a seat asks of who sits in it** is its `Chair`: the room it has for the head, the feet and the knees, its back, and what the hands
//! hold.
//!
//! **Each body is measured as it first gets in** (`Sitter::new`: its bind pose, its skin, its `idles`), not told by its name: how high its
//! soles are and how long its feet, its palms and fingers, its thighs' girth, how far up and ahead its head reaches in its idles (`LOOKS`
//! looks at each). A head that reaches further than the seat has room for (`Sitter::hips`) sits that much lower or further back, so the Seer
//! Priest's cowl is under the cab's roof and Brutus's snout short of its wheel.
//!
//! **The numbers are fits**, made on all the bodies that can sit here (the 128 character types share 30: a model and its motion set), each in
//! every seat and through its idles (the clips of the first of its types, looked at every 0.2 s), against what the interiors' parts take up:
//! play_vehicle_cab_fit.rs has the tests, and BF_CAB_LOG measures them in the game. docs/play/vehicles.md, "The hummer's cab (#984)" and
//! "The chopper's cockpit (#985)", has what is left of each in what.

use bf_viewer::bf::hash::h;
use bf_viewer::ship_rooms::seats as ship;

use super::cockpit_design as cockpit;
use super::reach::{self, Bones};
use super::vehicle_ai::{SEAT_FLOOR, SEAT_HIPS};
use super::vehicle_cab_design::{BACK_AT, BACK_FACES, CONSOLE_SIDE, SEAT_X, SEAT_Z, TOE_BOARD, WHEEL_AT, WHEEL_FACES, WHEEL_RADIUS, WHEEL_UP};
use super::vehicle_riders::Seat;
use super::*;

/// How far (degrees) a trunk leans ahead of the upright in its seat, at most: the line from its lowest spine joint to between its
/// shoulders. The seats' backs lean back, so an idle's own upright stance (0 to 2 degrees for the people) is kept and a hunch isn't.
const LEAN: f32 = 2.0;
/// How far (degrees) a head looks round from the front in its seat, at most. On foot the shoulders go half the way with it: the marines', the
/// mutants' and the Seers' followers' look 90 to 94 degrees round for a moment of their look-around, which on still shoulders is too far.
const LOOK: f32 = 70.0;
/// How far over its hips a head may reach in the cab, and how far ahead of them (m). Up: 2.21 m from the ground, 4 cm under the roof's
/// lining, what the four Seers' cowls and heads are over (1.11 to 1.19; everyone else's highest is Tex's, 1.01). Ahead: 5 cm short of the
/// wheel's rim, what the snouts of Brutus and the Ferals are past (0.50 to 0.51; the next is a Seer's 0.32).
const HEAD_UP: f32 = 1.06;
const HEAD_AHEAD: f32 = 0.465;
/// The same in the cockpit: 6 cm under the canopy's lowest over the pilot, and well short of the gun sight, 1.3 ahead of him. Nobody is over
/// either.
const PILOT_HEAD_UP: f32 = 1.38;
const PILOT_HEAD_AHEAD: f32 = 0.8;
/// How many times each of a body's idles is looked at for its head's reach (`Sitter::new`): they are 3 to 10 s long and slow.
const LOOKS: usize = 5;

/// How far (m) the ankles are ahead of the hips: the driver's, before the pedals, the front passenger's, a little further than on a chair
/// (play_vehicle_ai.rs `FEET_AHEAD`), its heels clear of the seat's box, and the pilot's. Long feet are drawn back from the toe board and
/// from the pilot's pedals.
const DRIVER_FEET: f32 = 0.55;
const FRONT_FEET: f32 = 0.47;
/// The same on a transport's cabin chair (#973, a plain chair with a back and open floor before it): as the front passenger's, a little
/// less, the seat's back leaving the thighs no room further ahead.
const CHAIR_FEET: f32 = 0.45;
const PILOT_FEET: f32 = 0.5;
/// How far (m) each ankle is set out from its hip's own place, as play_vehicle_seated.rs's `SPLAY` / 2 has the bed's; less where the foot
/// would be nearer the console's side than `CONSOLE_GAP`.
const SPLAY_EACH: f32 = 0.06;
const CONSOLE_GAP: f32 = 0.01;
/// How far out the knees go to either side for each metre up: the driver's either side of the wheel's rim, the passenger's a little apart,
/// the pilot's hardly, between his sticks' arms (at 0.08 Brutus's thigh, the widest, was 2 mm in one: it is 8 mm from it now).
const DRIVER_KNEES: f32 = 0.45;
const FRONT_KNEES: f32 = 0.15;
const PILOT_KNEES: f32 = 0.04;
/// The girth (m, from the bone to the skin) of a thigh whose skin gives none.
const GIRTH_FALLBACK: f32 = 0.08;

/// How far (degrees) a robe's part that hangs from the waist is turned up to lie ahead under the thighs; how far over the hips (m) such a
/// part may begin (`Sitter::hang`); and how far its hem stays off the seat's floor and comes up over where it hangs from, at most (m,
/// `Sitter::drape`): under the wheel's rim, which is 0.23 over the hips there.
const DRAPE: f32 = 95.0;
const WAIST: f32 = 0.04;
const HEM: f32 = 0.01;
const HEM_UP: f32 = 0.2;
/// How far (m) what hangs down a rider's back may be into its seat's back: the padding gives, and that much of it is drawn over the cloth.
const PADDING: f32 = 0.02;

/// Where the driver's hands hold the wheel: this far (degrees) round its rim over the ends of its middle line.
const HANDS_UP: f32 = 20.0;
/// How far (degrees) his fists are tipped back up along the rim, from square to the wheel's face: the forearms come from below it.
const FIST_TIP: f32 = 18.0;
/// Half the rim's thickness (m), measured on the valve's hand wheel as the cab has it: how far its middle is off the palm that holds it.
const RIM_HALF: f32 = 0.0175;
/// How far short of the knuckles the rim's middle lies across the palm, as a share of their distance from the wrist.
const RIM_IN_FIST: f32 = 0.125;
/// How far up a stick's grip, as a share of it, the middle of the fist that holds it is.
const UP_THE_GRIP: f32 = 0.5;
/// Which way the elbows go (in the model's frame, the right one's; the left's is its mirror): the driver's down and a little out and back,
/// the passenger's out and back past its sides, the pilot's out over the arms of his seat.
const DRIVER_ELBOWS: Vec3 = Vec3::new(0.45, -1.0, 0.25);
const FRONT_ELBOWS: Vec3 = Vec3::new(0.7, -0.6, 0.5);
const PILOT_ELBOWS: Vec3 = Vec3::new(0.8, -0.6, 0.3);
/// Where a hand lies on its thigh: its wrist this many times the hand's own length (`Hand::length`: 0.19 to 0.42 m) short of the knee, so its
/// fingertips, a little curled, come just to the knee (the Seers', on their long thighs, are in the grab bar otherwise), but at least
/// `ON_THIGH_FROM` of the thigh's length from the hip.
const SHORT_OF_KNEE: f32 = 0.85;
const ON_THIGH_FROM: f32 = 0.3;
/// The room before a seat that the hands of one using a medkit there keep to (m, the hummer's frame; `Sitter::keep_in`), all their skin: this
/// high, over the seat's arms (1.20); between the levers (0.10 from the middle line) and the door's panel; and short of the dashboard's grab
/// bar (-0.735) or, for the driver, this far before the wheel's middle plane. The clip is made for a standing body: it takes the item at the
/// hip and holds it out at arm's length.
const HANDS_OVER: f32 = 1.22;
const HANDS_BETWEEN: (f32, f32) = (0.12, 1.2);
const HANDS_SHORT: f32 = -0.67;
const HANDS_OFF_WHEEL: f32 = 0.03;
/// How much higher (m) than straight from the one to the other the hands go midway between their place on the wheel or the thighs and the
/// clip's: over the seat's arms.
const HANDS_LIFT: f32 = 0.06;

/// How a hand's fingers are: each joint's curl from the bind pose's straight fingers, knuckle to tip (degrees), and the thumb's, the way its
/// first bone points in the hand's frame (the right hand's: fingers along -x, palm facing +z, thumb's side +y; the left's y is mirrored)
/// and the curl of its two joints after.
struct Fingers {
    curl: [f32; 3],
    thumb: Vec3,
    thumb_curl: [f32; 2],
}

/// The fingers round the wheel's rim, the thumb over it from the other side; and lying loose on a thigh. (The bodies' hands are near enough
/// alike for one set of angles, the mutants' too, whose finger and thumb have two joints each.)
const GRIP: Fingers = Fingers { curl: [65.0, 70.0, 50.0], thumb: Vec3::new(-0.45, 0.55, 0.7), thumb_curl: [35.0, 30.0] };
const REST: Fingers = Fingers { curl: [22.0, 20.0, 15.0], thumb: Vec3::new(-0.7, 0.7, 0.15), thumb_curl: [10.0, 10.0] };

/// The spine's bones, the lowest first; most bodies have the first three.
const SPINE: [&str; 4] = ["Bip01 Spine", "Bip01 Spine1", "Bip01 Spine2", "Bip01 Spine3"];
/// The Biped's own bones, as every model names them: what hangs from its spine and is none of them is a robe's or a coat's (`cloth`).
const BIPED: [&str; 9] = ["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Spine1", "Bip01 Spine2", "Bip01 Spine3", "Bip01 Neck", "Bip01 Neck1", "Bip01 Head"];

/// What the hands of one on a chair hold: the hummer's wheel, its own thighs, or the chopper's two sticks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holds {
    Wheel,
    Thighs,
    Sticks,
}

/// What a chair asks of who sits in it: the room it has, and what the hands hold there (m, its vehicle's frame; a transport's cabin chair's
/// and a ship's seat's in the chair's own frame, play_vehicle_seated.rs `facing` turning the model to it).
#[derive(Clone, Copy, Debug)]
pub(super) struct Chair {
    /// how high its floor is
    floor: f32,
    /// how far over the hips a head may reach, and how far ahead of them
    head_up: f32,
    head_ahead: f32,
    /// how far the ankles are ahead of the hips, and how far out the knees go for each metre up
    feet: f32,
    knees: f32,
    /// what the toes stay short of, along the vehicle, and how far from its middle line the side of the console beside the feet is
    toes: f32,
    console: f32,
    /// the front of its back: its middle and the way it faces
    back: (Vec3, Vec3),
    hands: Holds,
    elbows: Vec3,
    /// what the hands of one using a medkit there stay before (`Sitter::keep_in`): a point of it and the way back from it. None where
    /// nobody uses one: the pilot's controls are off, and a hand-over ends his flight
    before: Option<(Vec3, Vec3)>,
}

impl Chair {
    /// The chair of `seat`; None for the hummer's bed, whose riders sit on its side boxes. The transport's four cabin chairs (#973) share one
    /// plain chair: a back behind the sitter, the feet on the floor ahead, the hands on the thighs. A ship's seats (#982, #983) are the chopper
    /// pilot's chair, sat on as that is, but with the hands on the thighs, its pilots' too.
    pub(super) fn of(seat: Seat) -> Option<Chair> {
        let driver = Chair {
            floor: SEAT_FLOOR, head_up: HEAD_UP, head_ahead: HEAD_AHEAD, feet: DRIVER_FEET, knees: DRIVER_KNEES, toes: TOE_BOARD,
            console: CONSOLE_SIDE, back: (BACK_AT, BACK_FACES), hands: Holds::Wheel, elbows: DRIVER_ELBOWS,
            before: Some((WHEEL_AT + WHEEL_FACES * HANDS_OFF_WHEEL, WHEEL_FACES)),
        };
        match seat {
            Seat::Driver => Some(driver),
            Seat::Front => Some(Chair { feet: FRONT_FEET, knees: FRONT_KNEES, hands: Holds::Thighs, elbows: FRONT_ELBOWS,
                                        before: Some((Vec3::Z * HANDS_SHORT, Vec3::Z)), ..driver }),
            Seat::Pilot => Some(Chair {
                floor: cockpit::FLOOR, head_up: PILOT_HEAD_UP, head_ahead: PILOT_HEAD_AHEAD, feet: PILOT_FEET, knees: PILOT_KNEES,
                toes: cockpit::PEDALS, console: cockpit::CONSOLES, back: (cockpit::BACK_AT, cockpit::BACK_FACES), hands: Holds::Sticks,
                elbows: PILOT_ELBOWS, before: None,
            }),
            Seat::Chair(_) => Some(Chair {
                // (#973: in the chair's own frame, its floor under the sitter, facing the way the chair faces: `facing` turns the model to it
                // and `play_vehicle_ai.rs` `seat_local` gives its place in the transport; nothing before its toes or beside it)
                floor: 0.0, head_up: PILOT_HEAD_UP, head_ahead: PILOT_HEAD_AHEAD, feet: CHAIR_FEET, knees: FRONT_KNEES, toes: -10.0, console: 10.0,
                back: (Vec3::new(0.0, 0.45, 0.18), Vec3::NEG_Z), hands: Holds::Thighs, elbows: FRONT_ELBOWS, before: None,
            }),
            // (a number past the ship's seats is no seat: nothing before its toes)
            Seat::Ship(model, i) => Some(Chair {
                floor: 0.0, head_up: PILOT_HEAD_UP, head_ahead: PILOT_HEAD_AHEAD, feet: PILOT_FEET, knees: FRONT_KNEES,
                toes: -model.seats().get(i).map_or(ship::OPEN, |s| s.toes), console: 10.0, back: ship::BACK, hands: Holds::Thighs,
                elbows: FRONT_ELBOWS, before: None,
            }),
            Seat::BackLeft | Seat::BackRight => None,
        }
    }
}

/// A body as a chair's pose needs it (see the module notes), measured on its model as it first gets in (`Sitter::new`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Sitter {
    pelvis: usize,
    /// its pelvis's turn in the model's frame in the bind pose, level and square to the front
    level: Quat,
    /// its spine's bones, the lowest first, its two clavicles and upper arms, left and right, and its head
    spine: Vec<usize>,
    clavicles: [usize; 2],
    shoulders: [usize; 2],
    head: usize,
    /// its neck's bones, the lowest first, and its head; and its head's turn in the model's frame in the bind pose, facing ahead
    neck: Vec<usize>,
    ahead: Quat,
    /// left and right
    legs: [Leg; 2],
    /// its hands that have fingers to hold with
    hands: Vec<Hand>,
    /// how far its head reaches over its hips, and how far ahead of them, in its idles (m; `LOOKS` looks at each)
    head_up: f32,
    head_ahead: f32,
    /// where its eyes are from its hips as it sits looking ahead, and from its head's joint (m; `looks_from`)
    eyes: Vec3,
    over_joint: Vec3,
    /// what hangs of its robe from the waist, and down its back
    robe: Vec<Cloth>,
    cape: Vec<Cloth>,
}

/// A part of what a body wears that hangs.
#[derive(Clone, Debug, PartialEq)]
struct Cloth {
    /// the bone it hangs by
    bone: usize,
    /// its skin, each corner in the frame of the bone that moves it most: that one or one under it
    skin: Vec<(usize, Vec3)>,
}

/// One of a body's legs.
#[derive(Clone, Debug, PartialEq)]
struct Leg {
    /// -1 the left, 1 the right
    side: f32,
    thigh: usize,
    calf: usize,
    /// its foot, or a digitigrade leg's hock (`HorseLink`: the Shrikes'), which with the foot under it stays as it stands
    foot: usize,
    /// the bones under the foot, with the turn each has in the bind pose
    below: Vec<(usize, Quat)>,
    /// the foot's turn in the model's frame in the bind pose, every body's flat on the ground with the toes ahead
    flat: Quat,
    /// how high its joint is over its own sole, and how far the foot reaches from it ahead and outward (m)
    sole: f32,
    toes: f32,
    out: f32,
    /// the thigh's girth over its middle (m, from the bone)
    girth: f32,
}

/// One of a body's hands. In its bone's frame, whatever the model, the fingers lie along -x and the palm faces +z.
#[derive(Clone, Debug, PartialEq)]
struct Hand {
    /// 1 the right, -1 the left
    side: f32,
    arm: Bones,
    /// the middle of its four knuckles, and how far its palm is from its bone and its longest fingertip from its wrist (m), in the bone's
    /// frame
    knuckles: Vec3,
    palm: f32,
    length: f32,
    /// its fingers' bones, with the turn each has round the wheel's rim (`GRIP`) and on a thigh (`REST`)
    grip: Vec<(usize, Quat)>,
    rest: Vec<(usize, Quat)>,
    /// its skin and its fingers', as `Cloth::skin` has a robe's
    skin: Vec<(usize, Vec3)>,
}

/// What a step asks of a body on a chair (`Sitter::sit`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Sit {
    pub(super) chair: Chair,
    /// its seat's hips in the vehicle's frame (play_vehicle_ai.rs `seat_local`)
    pub(super) hips: Vec3,
    /// how far its hands are where the seat has them, 1, rather than where the clip does, 0
    pub(super) hands: f32,
}

/// Each corner of `model`'s skin with its bones as `world` has them (in the model's frame), and the bone that moves it most.
pub(super) fn corners(model: &Character, world: &[Mat4]) -> Vec<(usize, Vec3)> {
    let skin: Vec<Mat4> = world.iter().zip(&model.inverse_bind).map(|(w, ib)| *w * *ib).collect();
    model.geosets.iter().flat_map(|g| g.positions.iter().zip(g.joints.iter().zip(&g.weights))).map(|(v, (j, w))| {
        let at = (0..4).filter(|&n| w[n] > 0.0).filter_map(|n| skin.get(j[n] as usize).map(|m| m.transform_point3(Vec3::from(*v)) * w[n])).sum::<Vec3>();
        (j[(0..4).fold(0, |most, n| if w[n] > w[most] { n } else { most })] as usize, at)
    }).collect()
}

/// The clips a body of `clips` may stand in, and so sit in (play.rs `step_player`), the one it stands in first: each stance set's idle,
/// carried and ready, and a type of its own's general idle and look-around (play_idle_pick.rs).
pub(super) fn idles(clips: &Clips) -> Vec<usize> {
    let sets = clips.slots.iter().flat_map(|s| [s.carry.idle, s.rp.idle]).chain(clips.idle.iter().flat_map(|c| [c.general, c.cautious]));
    let mut all = vec![];
    for c in std::iter::once(clips.loco.idle).chain(sets).flatten() {
        if !all.contains(&c) {
            all.push(c);
        }
    }
    all
}

/// The bones over bone `i` of `model`, its parent first.
fn over(model: &Character, i: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(model.parent[i], |&p| model.parent[p])
}

/// The skin of `model` that bone `i` and those under it move most (of `skin`, its bind pose's `corners`), each corner in its own bone's
/// frame: carried by that bone alone, it is posed much quicker than with the whole skin.
fn moved_by(model: &Character, skin: &[(usize, Vec3)], i: usize) -> Vec<(usize, Vec3)> {
    skin.iter().filter(|&&(b, _)| b == i || over(model, b).any(|p| p == i)).map(|&(b, at)| (b, model.inverse_bind[b].transform_point3(at))).collect()
}

/// Where bone `i`'s joint is in `world`.
fn joint(world: &[Mat4], i: usize) -> Vec3 {
    world[i].w_axis.truncate()
}

/// Bone `i`'s turn in `world`.
fn turn_of(world: &[Mat4], i: usize) -> Quat {
    world[i].to_scale_rotation_translation().1
}

/// The bone `name` of `model`.
fn bone(model: &Character, name: &str) -> Option<usize> {
    let name = h(name);
    model.bones.iter().position(|&b| b == name)
}

impl Leg {
    /// `model`'s leg on `side` (-1 left, 1 right), measured on its bind pose `bind` and its skin there, `skin` (`corners`). None without
    /// the Biped's bones.
    fn new(model: &Character, bind: &[Mat4], skin: &[(usize, Vec3)], side: f32) -> Option<Leg> {
        let s = if side < 0.0 { "L" } else { "R" };
        let named = |b: &str| bone(model, &format!("Bip01 {s} {b}"));
        let (thigh, calf, foot) = (named("Thigh")?, named("Calf")?, named("HorseLink").or_else(|| named("Foot"))?);
        let below: Vec<(usize, Quat)> = (0..model.bones.len()).filter(|&i| over(model, i).any(|p| p == foot)).map(|i| (i, own_turn(model, bind, i))).collect();
        let of_foot = |b: usize| b == foot || below.iter().any(|&(i, _)| i == b);
        let reach = skin.iter().filter(|&&(b, _)| of_foot(b)).fold(Vec3::ZERO, |most, &(_, at)| {
            let d = at - joint(bind, foot);
            most.max(Vec3::new(d.x * side, -d.y, -d.z))
        });
        // (its girth: how far the skin its bone moves is from the bone, over its lower half, short of the knee)
        let (hip, along) = (joint(bind, thigh), joint(bind, calf) - joint(bind, thigh));
        let (length, along) = (along.length(), along.normalize_or(Vec3::NEG_Y));
        let round: Vec<f32> = skin.iter().filter(|&&(b, _)| b == thigh).filter_map(|&(_, at)| {
            let down = (at - hip).dot(along);
            (down > 0.45 * length && down < 0.95 * length).then(|| (at - hip - along * down).length())
        }).collect();
        let girth = if round.is_empty() { GIRTH_FALLBACK } else { round.iter().sum::<f32>() / round.len() as f32 };
        Some(Leg { side, thigh, calf, foot, below, flat: turn_of(bind, foot), sole: reach.y, toes: reach.z, out: reach.x, girth })
    }
}

/// Bone `i`'s turn under its parent in the bind pose `bind`.
fn own_turn(model: &Character, bind: &[Mat4], i: usize) -> Quat {
    model.parent[i].map_or(turn_of(bind, i), |p| (turn_of(bind, p).inverse() * turn_of(bind, i)).normalize())
}

impl Hand {
    /// `model`'s hand on `side` (1 right, -1 left), measured as `Leg::new` is. None without the Biped's arm or a finger.
    fn new(model: &Character, bind: &[Mat4], skin: &[(usize, Vec3)], side: f32) -> Option<Hand> {
        let s = if side > 0.0 { "R" } else { "L" };
        let named = |b: &str| bone(model, &format!("Bip01 {s} {b}"));
        let arm = Bones { clavicle: named("Clavicle")?, upper: named("UpperArm")?, fore: named("Forearm")?, hand: named("Hand")? };
        let into = bind[arm.hand].inverse();
        let at = |i: usize| into.transform_point3(joint(bind, i));
        // (the thumb, then the four fingers, each knuckle to tip)
        let fingers: Vec<[Option<usize>; 3]> = (0..5).map(|f| ["", "1", "2"].map(|k| named(&format!("Finger{f}{k}")))).collect();
        let first: Vec<Vec3> = fingers[1..].iter().filter_map(|f| f[0].map(at)).collect();
        if first.is_empty() {
            return None;
        }
        let knuckles = first.iter().sum::<Vec3>() / first.len() as f32;
        // (its palm: how far out most of the skin the hand's own bone moves is, past half way to the knuckles)
        let mut out: Vec<f32> = skin.iter().filter(|&&(b, _)| b == arm.hand).map(|&(_, p)| into.transform_point3(p))
            .filter(|p| p.x < knuckles.x * 0.55).map(|p| p.z).collect();
        out.sort_by(f32::total_cmp);
        let palm = out.get((out.len() as f32 * 0.85) as usize).copied().unwrap_or(0.03);
        let length = skin.iter().filter(|&&(b, _)| b == arm.hand || over(model, b).any(|p| p == arm.hand))
            .map(|&(_, p)| -into.transform_point3(p).x).fold(0.0, f32::max);
        let held = |how: &Fingers| {
            let mut turns = vec![];
            for (f, joints) in fingers.iter().enumerate() {
                for (k, b) in joints.iter().enumerate().filter_map(|(k, b)| Some((k, (*b)?))) {
                    let own = own_turn(model, bind, b);
                    turns.push((b, match (f, k, joints[1]) {
                        // (the thumb's first bone, turned the least way from where the bind pose points it)
                        (0, 0, Some(next)) => {
                            let points = (at(next) - at(b)).normalize_or(Vec3::NEG_X);
                            Quat::from_rotation_arc(points, (how.thumb * Vec3::new(1.0, side, 1.0)).normalize()) * own
                        }
                        (0, 0, None) => own,
                        (0, ..) => own * Quat::from_rotation_y(how.thumb_curl[k - 1].to_radians()),
                        _ => own * Quat::from_rotation_y(how.curl[k].to_radians()),
                    }.normalize()));
                }
            }
            turns
        };
        Some(Hand { side, arm, knuckles, palm, length, grip: held(&GRIP), rest: held(&REST), skin: moved_by(model, skin, arm.hand) })
    }
}

impl Sitter {
    /// `model` measured for a chair (see the module notes), on its bind pose and its `idles`, each looked at `LOOKS` times (the bind pose
    /// without any). None for a model without the Biped's pelvis, spine, shoulders, head and legs: it isn't drawn sitting there.
    pub(super) fn new(model: &Character, game: &Game, idles: &[usize]) -> Option<Sitter> {
        let named = |name: &str| bone(model, name);
        let bind: Vec<Mat4> = model.inverse_bind.iter().map(|m| m.inverse()).collect();
        let skin = corners(model, &bind);
        let (pelvis, head) = (named("Bip01 Pelvis")?, named("Bip01 Head")?);
        let spine: Vec<usize> = SPINE.iter().filter_map(|n| named(n)).collect();
        let mut neck: Vec<usize> = std::iter::once(head).chain(over(model, head).take_while(|b| !spine.contains(b))).collect();
        neck.reverse();
        let mut s = Sitter {
            pelvis, level: turn_of(&bind, pelvis), spine, head, neck, ahead: turn_of(&bind, head),
            clavicles: [named("Bip01 L Clavicle")?, named("Bip01 R Clavicle")?], shoulders: [named("Bip01 L UpperArm")?, named("Bip01 R UpperArm")?],
            legs: [Leg::new(model, &bind, &skin, -1.0)?, Leg::new(model, &bind, &skin, 1.0)?],
            hands: [1.0, -1.0].into_iter().filter_map(|side| Hand::new(model, &bind, &skin, side)).collect(), head_up: 0.0, head_ahead: 0.0,
            eyes: Vec3::ZERO, over_joint: Vec3::ZERO, robe: vec![], cape: vec![],
        };
        if s.spine.is_empty() {
            return None;
        }
        let of_head = moved_by(model, &skin, s.head);
        let looks = idles.iter().flat_map(|&c| (0..LOOKS).map(move |k| (c, k as f32 / LOOKS as f32)))
            .map(|(c, share)| model.pose(game, c, model.anims[c].duration * share, None, 0.0));
        let mut poses = looks.chain(idles.is_empty().then(|| model.bind_local())).map(|mut pose| {
            s.settle(model, &mut pose);
            s.straighten(model, &mut pose);
            pose
        }).collect::<Vec<_>>();
        let reach = poses.iter().fold(Vec3::ZERO, |most, pose| {
            let world = model.world(pose);
            let hips = joint(&world, s.pelvis);
            of_head.iter().map(|&(b, p)| world[b].transform_point3(p) - hips).fold(most, |most, at| most.max(Vec3::new(0.0, at.y, -at.z)))
        });
        (s.head_up, s.head_ahead) = (reach.y, reach.z);
        (s.eyes, s.over_joint) = s.looks_from(model, &bind, &poses);
        (s.robe, s.cape) = s.hang(model, &skin, &mut poses[0]);
        Some(s)
    }

    /// Where its eyes are from its hips as it sits looking ahead (m; #1002, the first-person view's: play_vehicle_eyes.rs): its head's joint in
    /// the middle of its idles' looks (`poses`, settled and straightened), then on to its head's line-of-sight point (play_first_person.rs
    /// `LOS`, what the view on foot looks from; without one, `EYE_UP` over the joint) as its head is in the bind pose, facing ahead; on the
    /// body's middle line. One place for every look: a camera carried by the head would go round with each glance and bob with each breath.
    /// With it, how far that point is from the joint.
    fn looks_from(&self, model: &Character, bind: &[Mat4], poses: &[Vec<(Quat, Vec3)>]) -> (Vec3, Vec3) {
        let over = poses.iter().map(|pose| {
            let world = model.world(pose);
            joint(&world, self.head) - joint(&world, self.pelvis)
        }).sum::<Vec3>() / poses.len().max(1) as f32;
        let on = model.hardpoints.get(&first_person::LOS).filter(|&&(b, _)| b < bind.len())
            .map_or(Vec3::Y * first_person::EYE_UP, |(b, los)| bind[*b].transform_point3(los.point) - joint(bind, self.head));
        (Vec3::new(0.0, over.y + on.y, over.z + on.z), on)
    }

    /// Its eyes from its hips, as `looks_from` has them.
    pub(super) fn eyes(&self) -> Vec3 {
        self.eyes
    }

    /// Its eyes from its head's joint, as `looks_from` has them.
    pub(super) fn eyes_over_joint(&self) -> Vec3 {
        self.over_joint
    }

    /// Where its hips' joint is in `world`, its bones in the model's frame, and whether it wears a robe (`hang`): for the clearances' test
    /// (play_vehicle_cab_fit.rs).
    #[cfg(test)]
    pub(super) fn pelvis(&self, world: &[Mat4]) -> Vec3 {
        joint(world, self.pelvis)
    }
    #[cfg(test)]
    pub(super) fn robed(&self) -> bool {
        !self.robe.is_empty()
    }

    /// What of it isn't as `chair` has it, for BF_CAB_LOG (play_vehicle_seated.rs `measured`).
    pub(super) fn told(&self, chair: &Chair) -> String {
        let (down, back) = self.off(chair);
        format!("{down:.3} m lower, {back:.3} m further back, {} parts of a robe and {} of a cape", self.robe.len(), self.cape.len())
    }

    /// What it wears that hangs (of `skin`, its bind pose's `corners`), told apart once, on the idle sat (`pose`, straightened) in the front
    /// passenger's seat. A robe's parts hang by the bones that begin under the waist (`WAIST` over the hips) and hang from one that doesn't.
    /// (Told afresh each step, one near the waist came and went with the breath.) A cape's hang by the first bones over it whose skin is
    /// behind their joints and for the most part under them.
    fn hang(&self, model: &Character, skin: &[(usize, Vec3)], pose: &mut [(Quat, Vec3)]) -> (Vec<Cloth>, Vec<Cloth>) {
        let biped: Vec<u32> = BIPED.iter().map(|n| h(n)).collect();
        let limbs = [self.head, self.clavicles[0], self.clavicles[1], self.legs[0].thigh, self.legs[1].thigh];
        let cloth: Vec<usize> = (0..model.bones.len()).filter(|&i| {
            !biped.contains(&model.bones[i]) && !limbs.contains(&i) && over(model, i).any(|p| p == self.spine[0]) && !over(model, i).any(|p| limbs.contains(&p))
        }).collect();
        if cloth.is_empty() {
            return (vec![], vec![]);
        }
        let Some(chair) = Chair::of(Seat::Front) else { return (vec![], vec![]) };
        self.bend(model, &Sit { chair, hips: Vec3::new(SEAT_X, SEAT_HIPS, SEAT_Z), hands: 0.0 }, pose);
        let world = model.world(pose);
        let waist = joint(&world, self.pelvis).y + WAIST;
        let hangs = |i: usize| cloth.contains(&i) && joint(&world, i).y < waist;
        let of = |bone: usize| Cloth { bone, skin: moved_by(model, skin, bone) };
        let down_the_back = |c: &Cloth| {
            let from = joint(&world, c.bone);
            let all = c.skin.iter().map(|&(b, p)| world[b].transform_point3(p) - from).sum::<Vec3>();
            all.z > 0.0 && all.y < 0.0
        };
        (cloth.iter().copied().filter(|&i| hangs(i) && !model.parent[i].is_some_and(hangs)).map(of).collect(),
         cloth.iter().copied().filter(|&i| !hangs(i) && !model.parent[i].is_some_and(|p| cloth.contains(&p))).map(of).filter(down_the_back).collect())
    }

    /// How much lower it sits than `chair` has the hips, and how much further back (m): by what its head reaches past the room there.
    fn off(&self, chair: &Chair) -> (f32, f32) {
        ((self.head_up - chair.head_up).max(0.0), (self.head_ahead - chair.head_ahead).max(0.0))
    }

    /// Where its hips are from its seat's (m, the vehicle's frame): lower and further back where its head needs it (`off`).
    pub(super) fn hips(&self, chair: &Chair) -> Vec3 {
        let (down, back) = self.off(chair);
        Vec3::new(0.0, -down, back)
    }

    /// Its legs, left and right, as they are bent: thigh, calf, and foot or hock, with how high that is over its sole (m). For its lean out of
    /// the window (play_vehicle_seated.rs `Body::legs`).
    pub(super) fn legs(&self) -> [(usize, usize, usize, f32); 2] {
        self.legs.each_ref().map(|l| (l.thigh, l.calf, l.foot, l.sole))
    }

    /// The seated pose, over the step's `pose` (the model's frame: up +y, forward -z), as `how` asks (see the module notes).
    pub(super) fn sit(&self, model: &Character, how: &Sit, pose: &mut [(Quat, Vec3)]) {
        self.settle(model, pose);
        self.straighten(model, pose);
        let floor = self.bend(model, how, pose);
        self.drape(model, floor, pose);
        self.tuck(model, how, pose);
        self.hold(model, how, pose);
    }

    /// What hangs of a robe: each part turned up `DRAPE` about the bone it hangs by, and then (the idles swing it) as much more as it takes
    /// for none of it to be lower than `HEM` over the `floor`, or back for none to be higher than `HEM_UP`.
    fn drape(&self, model: &Character, floor: f32, pose: &mut [(Quat, Vec3)]) {
        for part in &self.robe {
            locomotion::turn(model, pose, &[part.bone], Vec3::X, DRAPE.to_radians());
            let world = model.world(pose);
            let from = joint(&world, part.bone);
            let (mut up, mut down) = (0.0f32, 0.0f32);
            for d in part.skin.iter().map(|&(b, p)| world[b].transform_point3(p) - from).filter(|d| d.z < 0.0) {
                let to = |height: f32| (height / d.yz().length()).clamp(-1.0, 1.0).asin() - d.y.atan2(-d.z);
                (up, down) = (up.max(to(floor + HEM - from.y)), down.min(to(HEM_UP)));
            }
            locomotion::turn(model, pose, &[part.bone], Vec3::X, if up > 0.0 { up } else { down });
        }
    }

    /// What hangs down its back before the chair's (`Chair::back`): each part turned ahead about the bone it hangs by, as far as it takes for
    /// none of its lower half to be further than `PADDING` behind the seat's face (the idles swing it back), at most to hang straight down
    /// along it.
    fn tuck(&self, model: &Character, how: &Sit, pose: &mut [(Quat, Vec3)]) {
        let at = how.hips + self.hips(&how.chair);
        let (back, faces) = how.chair.back;
        for part in &self.cape {
            let world = model.world(pose);
            let from = joint(&world, part.bone);
            // (the room behind its bone, square to the seat's back; and each corner as it hangs: down along the back and out from it)
            let room = ((from - joint(&world, self.pelvis) + at - back).dot(faces) + PADDING).max(0.0);
            let down = faces.cross(Vec3::X);
            let hung: Vec<Vec2> = part.skin.iter().map(|&(b, p)| world[b].transform_point3(p) - from).map(|d| Vec2::new(d.dot(down), -d.dot(faces))).collect();
            let length = hung.iter().map(|d| d.x).fold(0.0, f32::max);
            let ahead = hung.iter().filter(|d| d.x > length * 0.5).map(|d| d.y.atan2(d.x) - (room / d.length()).min(1.0).asin()).fold(0.0, f32::max);
            locomotion::turn(model, pose, &[part.bone], Vec3::X, ahead);
        }
    }

    /// The hips still: the pelvis at `level`, what is over it left as the clip has it.
    fn settle(&self, model: &Character, pose: &mut [(Quat, Vec3)]) {
        let spine = turn_of(&model.world(pose), self.spine[0]);
        reach::set_world_rot(model, pose, self.pelvis, self.level);
        reach::set_world_rot(model, pose, self.spine[0], spine);
    }

    /// The trunk square to the front and upright: its shoulders' line across the hummer and level, over all the spine's bones, and what it
    /// leans ahead of `LEAN` taken back about the lowest. The head looks where the clip had it look, no further round than `LOOK`, the neck's
    /// bones (a Biped's shoulders hang by the lowest) taking their share of the way round without the shoulders.
    fn straighten(&self, model: &Character, pose: &mut [(Quat, Vec3)]) {
        let looks = turn_of(&model.world(pose), self.head);
        let faces = looks * self.ahead.inverse() * Vec3::NEG_Z;
        let (round, most) = ((-faces.x).atan2(-faces.z), LOOK.to_radians());
        let looks = Quat::from_rotation_y(round.clamp(-most, most) - round) * looks;
        let shoulders = |pose: &[(Quat, Vec3)]| {
            let world = model.world(pose);
            joint(&world, self.shoulders[1]) - joint(&world, self.shoulders[0])
        };
        let line = shoulders(pose);
        locomotion::turn(model, pose, &self.spine, Vec3::Y, line.z.atan2(line.x));
        let line = shoulders(pose);
        locomotion::turn(model, pose, &self.spine, Vec3::Z, -line.y.atan2(line.x));
        let world = model.world(pose);
        let back_to = looks * turn_of(&world, self.head).inverse();
        let (axis, angle) = if back_to.w < 0.0 { -back_to } else { back_to }.to_axis_angle();
        locomotion::turn(model, pose, &self.neck, axis, angle);
        for i in self.clavicles {
            reach::set_world_rot(model, pose, i, turn_of(&world, i));
        }
        let up = (joint(&world, self.clavicles[0]) + joint(&world, self.clavicles[1])) * 0.5 - joint(&world, self.spine[0]);
        let back = ((-up.z).atan2(up.y) - LEAN.to_radians()).max(0.0);
        locomotion::turn(model, pose, &self.spine[..1], Vec3::X, back);
        locomotion::turn(model, pose, &[self.head], Vec3::X, -back);
    }

    /// The legs, each bent by play_reach.rs `two_bone` so its foot is flat on the chair's floor: as far ahead of the hips as the chair has
    /// it (`Chair::feet`; drawn back as far as its toes would be in what is before them, and not taken further back with a body that sits
    /// back), a little out from them short of the console's side, the knees up and out. Gives the height of the chair's floor in the model's
    /// frame.
    fn bend(&self, model: &Character, how: &Sit, pose: &mut [(Quat, Vec3)]) -> f32 {
        let chair = &how.chair;
        let at = how.hips + self.hips(chair);
        let hips = joint(&model.world(pose), self.pelvis);
        let floor = hips.y - (at.y - chair.floor);
        for leg in &self.legs {
            for &(i, turn) in &leg.below {
                pose[i].0 = turn;
            }
            let hip = joint(&model.world(pose), leg.thigh);
            let ahead = (chair.feet + at.z - how.hips.z).min(at.z - chair.toes - leg.toes);
            let out = ((hip.x - hips.x).abs() + SPLAY_EACH).min((how.hips.x.abs() - chair.console).abs() - CONSOLE_GAP - leg.out);
            let ankle = Vec3::new(hips.x + leg.side * out, floor + leg.sole, hip.z - ahead);
            let knee = Vec3::new(leg.side * chair.knees, 1.0, 0.0).normalize();
            reach::two_bone(model, pose, Bones { clavicle: self.pelvis, upper: leg.thigh, fore: leg.calf, hand: leg.foot }, ankle, knee);
            reach::set_world_rot(model, pose, leg.foot, leg.flat);
        }
        floor
    }

    /// The hands where the chair has them (`on_wheel`, `on_thigh`, `on_stick`), each arm bent to it by play_reach.rs `two_bone`, the fingers
    /// with them. Using a medkit, as far as `how` has them there, the rest of the way from where the clip has them (`keep_in`): the wrist goes
    /// straight from the one to the other, over the seat's arm (`HANDS_LIFT`).
    fn hold(&self, model: &Character, how: &Sit, pose: &mut [(Quat, Vec3)]) {
        if how.hands < 1.0 {
            self.keep_in(model, how, pose);
        }
        if how.hands <= 0.0 {
            return;
        }
        let world = model.world(pose);
        let lift = Vec3::Y * HANDS_LIFT * 4.0 * how.hands * (1.0 - how.hands);
        // (a place in the vehicle, in the model's frame)
        let there = |p: Vec3| joint(&world, self.pelvis) + p - how.hips - self.hips(&how.chair);
        for hand in &self.hands {
            let mirror = Vec3::new(hand.side, 1.0, 1.0);
            let ((turn, wrist), fingers) = match how.chair.hands {
                Holds::Wheel => (hand.on_wheel(there(WHEEL_AT)), &hand.grip),
                Holds::Thighs => {
                    let leg = &self.legs[(hand.side > 0.0) as usize];
                    (hand.on_thigh(joint(&world, leg.thigh), joint(&world, leg.calf), leg.girth), &hand.rest)
                }
                Holds::Sticks => (hand.on_stick(there(cockpit::GRIP.0 * mirror), there(cockpit::GRIP.1 * mirror)), &hand.grip),
            };
            let (from, bent) = hand.bent(&world);
            let elbow = (how.chair.elbows * mirror).normalize();
            reach::two_bone(model, pose, hand.arm, from.lerp(wrist, how.hands) + lift, bent.lerp(elbow, how.hands));
            reach::set_world_rot(model, pose, hand.arm.hand, turn_of(&world, hand.arm.hand).slerp(turn, how.hands));
            for &(i, turn) in fingers {
                pose[i].0 = pose[i].0.slerp(turn, how.hands);
            }
        }
    }

    /// The hands as the clip has them, kept in the room before the cab's seat (`HANDS_OVER` and the rest): each moved back in by as far as
    /// any of its skin is out past a side of it, the elbow on the side the clip has it; both by the same from the dashboard or the wheel
    /// (`Chair::before`), so that what is between them stays there.
    fn keep_in(&self, model: &Character, how: &Sit, pose: &mut [(Quat, Vec3)]) {
        let Some(short) = how.chair.before else { return };
        let x = Vec3::X * how.hips.x.signum();
        let sides = [(Vec3::Y * HANDS_OVER, Vec3::Y), (x * HANDS_BETWEEN.0, x), (x * HANDS_BETWEEN.1, -x)];
        let world = model.world(pose);
        let in_cab = how.hips + self.hips(&how.chair) - joint(&world, self.pelvis);
        let out = |hand: &Hand, (at, inward): (Vec3, Vec3)| {
            hand.skin.iter().map(|&(b, p)| (at - in_cab - world[b].transform_point3(p)).dot(inward)).fold(0.0, f32::max)
        };
        let back = short.1 * self.hands.iter().map(|hand| out(hand, short)).fold(0.0, f32::max);
        for hand in &self.hands {
            let to = sides.iter().map(|&side| side.1 * out(hand, side)).fold(back, |a, b| a + b);
            if to != Vec3::ZERO {
                let (wrist, bent) = hand.bent(&world);
                reach::two_bone(model, pose, hand.arm, wrist + to, bent);
                reach::set_world_rot(model, pose, hand.arm.hand, turn_of(&world, hand.arm.hand));
            }
        }
    }
}

impl Hand {
    /// Where its wrist is in a pose, and which way its elbow is bent there (none of an arm held straight).
    fn bent(&self, world: &[Mat4]) -> (Vec3, Vec3) {
        let [shoulder, elbow, wrist] = [self.arm.upper, self.arm.fore, self.arm.hand].map(|b| joint(world, b));
        (wrist, (elbow - shoulder.midpoint(wrist)).normalize_or_zero())
    }

    /// The hand's turn whose fingers lie along `fingers` and whose palm faces `palm` (square to each other), in the model's frame.
    fn turned(fingers: Vec3, palm: Vec3) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(-fingers, palm.cross(-fingers), palm)).normalize()
    }

    /// The hand round the rim of the wheel whose middle is at `wheel`: its turn and its wrist's place. Its palm is on the rim's outer side,
    /// `HANDS_UP` round from the end of the wheel's middle line on its side, the fingers going past it to the wheel's far side and
    /// `FIST_TIP` up along it, the rim across the palm just short of the knuckles.
    fn on_wheel(&self, wheel: Vec3) -> (Quat, Vec3) {
        let (up, tip) = (HANDS_UP.to_radians(), FIST_TIP.to_radians());
        let out = Vec3::X * self.side * up.cos() + WHEEL_UP * up.sin();
        let along = WHEEL_UP * up.cos() - Vec3::X * self.side * up.sin();
        let turn = Hand::turned(-WHEEL_FACES * tip.cos() + along * tip.sin(), -out);
        let held = Vec3::new(self.knuckles.x * (1.0 - RIM_IN_FIST), self.knuckles.y, self.palm + RIM_HALF);
        (turn, wheel + out * WHEEL_RADIUS - turn * held)
    }

    /// The hand round the stick's grip from `foot` to `top`: its turn and its wrist's place. Its palm is on the grip's outer side, the thumb's
    /// side up, the fingers go ahead past it and round, `UP_THE_GRIP`, the grip across the palm just short of the knuckles, as the wheel's
    /// rim is.
    fn on_stick(&self, foot: Vec3, top: Vec3) -> (Quat, Vec3) {
        let along = (top - foot).normalize_or(Vec3::Y);
        let inward = Vec3::NEG_X * self.side;
        let palm = (inward - along * inward.dot(along)).normalize_or(inward);
        let turn = Hand::turned(palm.cross(along) * self.side, palm);
        let held = Vec3::new(self.knuckles.x * (1.0 - RIM_IN_FIST), self.knuckles.y, self.palm + cockpit::GRIP_SIZE.x / 2.0);
        (turn, foot.lerp(top, UP_THE_GRIP) - turn * held)
    }

    /// The hand laid on the thigh from `hip` to `knee`, `girth` through: its turn and its wrist's place. The fingers point to the knee, the
    /// palm is on the thigh's top.
    fn on_thigh(&self, hip: Vec3, knee: Vec3, girth: f32) -> (Quat, Vec3) {
        let (thigh, along) = ((knee - hip).length(), (knee - hip).normalize_or(Vec3::NEG_Z));
        let up = (Vec3::Y - along * along.y).normalize_or(Vec3::Y);
        let wrist = (thigh - SHORT_OF_KNEE * self.length).max(ON_THIGH_FROM * thigh);
        (Hand::turned(along, -up), hip + along * wrist + up * (girth + self.palm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::Geoset;

    /// The bones of the tests' body, each with its parent and its joint in the bind pose, where every bone's own frame is the model's (up
    /// +y, forward -z): a standing man, 1.0 m to the hips, his arms hanging, his hands' frames as the game's (fingers along -x, palms +z),
    /// a robe's chain of four down his front from over the waist to the shins, its hem on the last, and a cape from his shoulders.
    const BONES: [(&str, i32, [f32; 3]); 31] = [
        ("Bip01", -1, [0.0, 1.0, 0.0]), ("Bip01 Pelvis", 0, [0.0, 1.0, 0.0]), ("Bip01 Spine", 1, [0.0, 1.1, 0.0]), ("Bip01 Head", 2, [0.0, 1.6, 0.0]),
        ("Bip01 L Clavicle", 2, [-0.05, 1.5, 0.0]), ("Bip01 L UpperArm", 4, [-0.2, 1.5, 0.0]), ("Bip01 L Forearm", 5, [-0.2, 1.2, 0.0]),
        ("Bip01 L Hand", 6, [-0.2, 0.9, 0.0]), ("Bip01 L Finger0", 7, [-0.23, 0.87, 0.01]), ("Bip01 L Finger01", 8, [-0.25, 0.85, 0.02]),
        ("Bip01 L Finger1", 7, [-0.3, 0.9, 0.0]), ("Bip01 L Finger11", 10, [-0.34, 0.9, 0.0]),
        ("Bip01 R Clavicle", 2, [0.05, 1.5, 0.0]), ("Bip01 R UpperArm", 12, [0.2, 1.5, 0.0]), ("Bip01 R Forearm", 13, [0.2, 1.2, 0.0]),
        ("Bip01 R Hand", 14, [0.2, 0.9, 0.0]), ("Bip01 R Finger0", 15, [0.17, 0.93, 0.01]), ("Bip01 R Finger01", 16, [0.15, 0.95, 0.02]),
        ("Bip01 R Finger1", 15, [0.1, 0.9, 0.0]), ("Bip01 R Finger11", 18, [0.06, 0.9, 0.0]),
        ("Bip01 L Thigh", 1, [-0.1, 0.95, 0.0]), ("Bip01 L Calf", 20, [-0.1, 0.5, 0.0]), ("Bip01 L Foot", 21, [-0.1, 0.1, 0.0]),
        ("Bip01 R Thigh", 1, [0.1, 0.95, 0.0]), ("Bip01 R Calf", 23, [0.1, 0.5, 0.0]), ("Bip01 R Foot", 24, [0.1, 0.1, 0.0]),
        ("robe 0", 2, [0.0, 1.15, -0.1]), ("robe 1", 26, [0.0, 1.0, -0.12]), ("robe 2", 27, [0.0, 0.8, -0.12]), ("robe 3", 28, [0.0, 0.4, -0.12]),
        ("cape", 2, [0.0, 1.5, 0.12]),
    ];
    const HEAD: usize = 3;
    const ROBE: usize = 26;
    const CAPE: usize = 30;
    /// The cape's end from its bone: down to a hand's breadth under the hips, and out behind.
    const CAPE_END: Vec3 = Vec3::new(0.0, -0.6, 0.13);

    /// That body, its head's top `top` over its hips and its nose `nose` ahead of them, with a sole, a toe and an outer side to each foot, a
    /// palm and a fingertip to each hand, 0.18 m from the wrist, and a ring of skin round each thigh, 0.08 m through.
    fn man(top: f32, nose: f32) -> Character {
        let n = BONES.len();
        let at = |i: usize| Vec3::from(BONES[i].2);
        let parent: Vec<Option<usize>> = BONES.iter().map(|b| usize::try_from(b.1).ok()).collect();
        let mut skin: Vec<(usize, Vec3)> = vec![(HEAD, Vec3::new(0.0, 1.0 + top, 0.0)), (HEAD, Vec3::new(0.0, 1.7, -nose))];
        for (hand, thigh, foot, side) in [(7, 20, 22, -1.0), (15, 23, 25, 1.0)] {
            skin.extend([(foot, at(foot) + Vec3::new(0.0, -0.1, 0.0)), (foot, at(foot) + Vec3::new(0.0, -0.1, -0.2)), (foot, at(foot) + Vec3::new(side * 0.05, 0.0, 0.0))]);
            skin.extend([(hand, at(hand) + Vec3::new(-0.07, 0.0, 0.03)), (hand + 4, at(hand + 4) + Vec3::X * -0.04)]);
            skin.extend([Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| (thigh, at(thigh) - Vec3::Y * 0.3 + d * 0.08)));
        }
        skin.extend([(ROBE + 3, at(ROBE + 3) - Vec3::Y * 0.2), (CAPE, at(CAPE) + CAPE_END)]);
        let geoset = Geoset {
            positions: skin.iter().map(|(_, p)| p.to_array()).collect(), normals: vec![], uvs: vec![], joints: skin.iter().map(|&(b, _)| [b as u16, 0, 0, 0]).collect(),
            weights: vec![[1.0, 0.0, 0.0, 0.0]; skin.len()], indices: vec![], material: 0, indoor: false, frames: vec![],
        };
        Character {
            bones: BONES.iter().map(|b| h(b.0)).collect(), bind_rows: vec![Mat3::IDENTITY; n], bind_pos: (0..n).map(at).collect(),
            parent_point: (0..n).map(|i| at(i) - parent[i].map_or(Vec3::ZERO, at)).collect(), child_point: vec![Vec3::ZERO; n],
            inverse_bind: (0..n).map(|i| Mat4::from_translation(-at(i))).collect(), parent, geosets: vec![geoset], anims: vec![], face_anims: vec![],
            default_face: None, face: None, hardpoints: Default::default(), part_collision: vec![vec![]; n].into(), part_mass_centre: vec![None; n],
            part_spheres: vec![None; n], bounds: None,
        }
    }

    /// A man of common size measured for the cab, and his model.
    fn sitter() -> (Character, Sitter) {
        let model = man(0.95, 0.2);
        let s = Sitter::new(&model, &Game::empty(default()), &[]).expect("a whole Biped");
        (model, s)
    }

    /// What a step asks of the driver, or of the front passenger, sat.
    fn sat(driver: bool) -> Sit {
        let hips = Vec3::new(if driver { -SEAT_X } else { SEAT_X }, SEAT_HIPS, SEAT_Z);
        Sit { chair: Chair::of(if driver { Seat::Driver } else { Seat::Front }).expect("a chair"), hips, hands: 1.0 }
    }

    /// What it asks of the chopper's pilot.
    fn flying() -> Sit {
        Sit { chair: Chair::of(Seat::Pilot).expect("a chair"), hips: cockpit::HIPS, hands: 1.0 }
    }

    /// `s` sat as `how` asks, over `pose`: its bones in the vehicle's frame, where play_vehicle_seated.rs `place` puts them.
    fn seated(model: &Character, s: &Sitter, how: &Sit, mut pose: Vec<(Quat, Vec3)>) -> Vec<Mat4> {
        s.sit(model, how, &mut pose);
        let world = model.world(&pose);
        let root = Mat4::from_translation(how.hips + s.hips(&how.chair) - joint(&world, s.pelvis));
        world.iter().map(|w| root * *w).collect()
    }

    /// The driver's hands (`Hand::on_wheel`): each holds the rim on its own side, `HANDS_UP` over the wheel's middle line, its middle in the
    /// palm; the palms face the wheel's middle, the fingers go to its far side and close, and the elbows hang below the hands.
    #[test]
    fn the_driver_holds_the_wheel() {
        let (model, s) = sitter();
        let world = seated(&model, &s, &sat(true), model.bind_local());
        for hand in &s.hands {
            let held = Vec3::new(hand.knuckles.x * (1.0 - RIM_IN_FIST), hand.knuckles.y, hand.palm + RIM_HALF);
            let on = world[hand.arm.hand].transform_point3(held) - WHEEL_AT;
            assert!((on.length() - WHEEL_RADIUS).abs() < 1e-3 && on.dot(WHEEL_FACES).abs() < 1e-3, "off the rim: {on}");
            assert!((on.dot(WHEEL_UP) - WHEEL_RADIUS * HANDS_UP.to_radians().sin()).abs() < 1e-3 && on.x * hand.side > 0.0, "round the rim at {on}");
            let turn = turn_of(&world, hand.arm.hand);
            assert!((turn * Vec3::Z).dot(-on.normalize()) > 0.999 && (turn * Vec3::NEG_X).dot(-WHEEL_FACES) > 0.9);
            let elbow = joint(&world, hand.arm.fore);
            assert!(elbow.y < joint(&world, hand.arm.hand).y && elbow.x * hand.side > WHEEL_AT.x * hand.side, "the elbow at {elbow}");
            let finger = hand.grip.iter().find(|(i, _)| model.bones[*i] == h(if hand.side > 0.0 { "Bip01 R Finger1" } else { "Bip01 L Finger1" })).expect("a finger");
            let closed = turn * finger.1 * Vec3::NEG_X;
            assert!(closed.dot(-on.normalize()) > 0.85, "the fingers bend round the rim to the wheel's middle: {closed}");
        }
        assert_eq!(s.hands.len(), 2);
    }

    /// The feet (`Sitter::bend`): on the mat, flat, short of the toe board and of the console's side, in either seat; the knees up and ahead.
    #[test]
    fn feet_are_on_the_mats() {
        let (model, s) = sitter();
        for driver in [true, false] {
            let how = sat(driver);
            let world = seated(&model, &s, &how, model.bind_local());
            for leg in &s.legs {
                let (ankle, knee, hip) = (joint(&world, leg.foot), joint(&world, leg.calf), joint(&world, leg.thigh));
                assert!((ankle.y - 0.1 - SEAT_FLOOR).abs() < 1e-3, "the sole on the mat: {ankle}");
                assert!(ankle.z - 0.2 >= TOE_BOARD - 1e-3 && ankle.x.abs() - 0.05 > CONSOLE_SIDE, "{ankle}");
                assert!(knee.y > hip.y && knee.z < hip.z - 0.2 && (hip.z - ankle.z - if driver { DRIVER_FEET } else { FRONT_FEET }).abs() < 0.02, "{knee} {ankle}");
                assert!(turn_of(&world, leg.foot).angle_between(Quat::IDENTITY) < 1e-3);
            }
        }
    }

    /// The pilot (`Seat::Pilot`): each hand round its own stick's grip (`Hand::on_stick`), its middle in the palm, the palm toward the middle
    /// line, the fingers ahead and closing round it, the thumb's side up; the feet on the cabin's floor short of the pedals, between the
    /// consoles; and he sits where the seat is, a tall and a long head too: the canopy has room for both.
    #[test]
    fn the_pilot_holds_his_sticks() {
        let (model, s) = sitter();
        let world = seated(&model, &s, &flying(), model.bind_local());
        for hand in &s.hands {
            let mirror = Vec3::new(hand.side, 1.0, 1.0);
            let (foot, top) = (cockpit::GRIP.0 * mirror, cockpit::GRIP.1 * mirror);
            let held = Vec3::new(hand.knuckles.x * (1.0 - RIM_IN_FIST), hand.knuckles.y, hand.palm + cockpit::GRIP_SIZE.x / 2.0);
            assert!(world[hand.arm.hand].transform_point3(held).distance(foot.lerp(top, UP_THE_GRIP)) < 1e-3);
            let turn = turn_of(&world, hand.arm.hand);
            assert!((turn * Vec3::Z).dot(Vec3::NEG_X * hand.side) > 0.99 && (turn * Vec3::NEG_X).dot(Vec3::NEG_Z) > 0.99, "{turn}");
            assert!((turn * Vec3::Y * hand.side).dot((top - foot).normalize()) > 0.999);
            let finger = hand.grip.iter().find(|(i, _)| model.bones[*i] == h(if hand.side > 0.0 { "Bip01 R Finger1" } else { "Bip01 L Finger1" })).expect("a finger");
            assert!((turn * finger.1 * Vec3::NEG_X).dot(Vec3::NEG_X * hand.side) > 0.85);
        }
        for leg in &s.legs {
            let ankle = joint(&world, leg.foot);
            assert!((ankle.y - 0.1 - cockpit::FLOOR).abs() < 1e-3 && ankle.z - 0.2 >= cockpit::PEDALS - 1e-3 && ankle.x.abs() + 0.05 < cockpit::CONSOLES, "{ankle}");
            assert!((joint(&world, leg.calf).y - joint(&world, leg.thigh).y).abs() < 0.05, "the thigh about level");
        }
        let tall = Sitter::new(&man(1.19, 0.51), &Game::empty(default()), &[]).expect("a whole Biped");
        assert_eq!(tall.hips(&flying().chair), Vec3::ZERO);
    }

    /// The front passenger's hands (`Hand::on_thigh`): the palms on the thighs' tops, `Leg::girth` over the bone, the fingers to the knees and,
    /// straight, 15% of the hand's length past them.
    #[test]
    fn the_passenger_rests_its_hands_on_its_thighs() {
        let (model, s) = sitter();
        let world = seated(&model, &s, &sat(false), model.bind_local());
        for hand in &s.hands {
            let leg = &s.legs[(hand.side > 0.0) as usize];
            assert!((leg.girth - 0.08).abs() < 1e-3, "{}", leg.girth);
            let (hip, knee) = (joint(&world, leg.thigh), joint(&world, leg.calf));
            let along = (knee - hip).normalize();
            let from_hip = |x: f32| world[hand.arm.hand].transform_point3(Vec3::new(x, 0.0, hand.palm)) - hip;
            let (palm, tip) = (from_hip(hand.knuckles.x), from_hip(-hand.length).dot(along));
            assert!(((palm - along * palm.dot(along)).length() - leg.girth).abs() < 1e-3, "{palm}");
            assert!((hand.length - 0.18).abs() < 1e-3 && (tip - 0.45 - 0.15 * 0.18).abs() < 1e-3, "{} {tip}", hand.length);
            let turn = turn_of(&world, hand.arm.hand);
            assert!((turn * Vec3::NEG_X).dot(along) > 0.999 && (turn * Vec3::Z).y < -0.7);
        }
    }

    /// A hunched idle (its spine 30 degrees ahead) sits up to `LEAN` with its head looking as it did.
    #[test]
    fn a_hunched_back_sits_up() {
        let (model, s) = sitter();
        let mut hunched = model.bind_local();
        locomotion::turn(&model, &mut hunched, &s.spine, Vec3::X, -30f32.to_radians());
        let clip = model.world(&hunched);
        let world = seated(&model, &s, &sat(false), hunched);
        let up = (joint(&world, s.clavicles[0]) + joint(&world, s.clavicles[1])) * 0.5 - joint(&world, s.spine[0]);
        assert!(((-up.z).atan2(up.y).to_degrees() - LEAN).abs() < 0.1, "{up}");
        assert!(turn_of(&world, HEAD).angle_between(turn_of(&clip, HEAD)) < 1e-3);
    }

    /// The hips and the trunk stay still (`Sitter::settle`, `straighten`): an idle that twists and tips the pelvis, and the shoulders with it,
    /// leaves the feet, the knees and the hands on the thighs where they are and the shoulders square to the front and level, and only the
    /// head is turned as the idle has it, or as far as `LOOK`.
    #[test]
    fn an_idle_that_twists_sits_square() {
        let (model, s) = sitter();
        let mut twisted = model.bind_local();
        locomotion::turn(&model, &mut twisted, &[s.pelvis], Vec3::Y, 30f32.to_radians());
        locomotion::turn(&model, &mut twisted, &[s.pelvis], Vec3::Z, 8f32.to_radians());
        let clip = model.world(&twisted);
        let (still, now) = (seated(&model, &s, &sat(false), model.bind_local()), seated(&model, &s, &sat(false), twisted));
        for i in s.legs.iter().flat_map(|l| [l.thigh, l.calf, l.foot]).chain(s.hands.iter().map(|h| h.arm.hand)) {
            assert!(joint(&now, i).distance(joint(&still, i)) < 2e-3, "bone {i}: {} for {}", joint(&now, i), joint(&still, i));
        }
        let line = joint(&now, s.shoulders[1]) - joint(&now, s.shoulders[0]);
        assert!(line.normalize().dot(Vec3::X) > 0.9999, "the shoulders square: {line}");
        assert!(turn_of(&now, HEAD).angle_between(turn_of(&clip, HEAD)) < 1e-3);
        let mut round = model.bind_local();
        locomotion::turn(&model, &mut round, &s.spine, Vec3::Y, -90f32.to_radians());
        let round = turn_of(&seated(&model, &s, &sat(false), round), HEAD);
        assert!(round.angle_between(Quat::from_rotation_y(-LOOK.to_radians())) < 1e-3, "{round}");
    }

    /// The head's room (`HEAD_UP`, `HEAD_AHEAD`): a tall one sits lower, a long one further back, by what it is over; the rest where the seat is.
    #[test]
    fn a_tall_head_sits_lower_and_a_long_one_further_back() {
        let hips = |top: f32, nose: f32| Sitter::new(&man(top, nose), &Game::empty(default()), &[]).map(|s| s.hips(&sat(false).chair));
        let near = |a: Option<Vec3>, b: Vec3| a.is_some_and(|a| a.abs_diff_eq(b, 1e-3));
        assert!(near(hips(0.95, 0.2), Vec3::ZERO));
        assert!(near(hips(HEAD_UP + 0.13, 0.2), Vec3::new(0.0, -0.13, 0.0)));
        assert!(near(hips(0.95, HEAD_AHEAD + 0.04), Vec3::new(0.0, 0.0, 0.04)));
    }

    /// A robe (`Sitter::hang`, `drape`): what hangs of it from the waist, by its first bone there, is turned up to lie ahead, `DRAPE` of the
    /// way; one that swings back (by 60 degrees here) is turned up more, its hem just off the floor, and one that swings up as far less, its
    /// hem `HEM_UP` over where it hangs from. The bone over the waist stays.
    #[test]
    fn a_robe_lies_ahead_off_the_floor() {
        let (model, s) = sitter();
        assert_eq!(s.robe, vec![Cloth { bone: ROBE + 1, skin: vec![(ROBE + 3, Vec3::Y * -0.2)] }]);
        let hem = |world: &[Mat4]| world[ROBE + 3].transform_point3(Vec3::Y * -0.2);
        let world = seated(&model, &s, &sat(false), model.bind_local());
        let (from, end) = (joint(&world, ROBE + 1), hem(&world));
        assert!((((end - from).y).atan2((from - end).z).to_degrees() - (DRAPE - 90.0)).abs() < 2.0, "ahead: {from} {end}");
        for (by, height) in [(-60f32, SEAT_FLOOR + HEM), (60.0, from.y + HEM_UP)] {
            let mut swung = model.bind_local();
            locomotion::turn(&model, &mut swung, &[ROBE + 1], Vec3::X, by.to_radians());
            let world = seated(&model, &s, &sat(false), swung);
            assert!((hem(&world).y - height).abs() < 2e-3 && hem(&world).z < from.z, "{by}: {} for {height}", hem(&world));
            assert!(turn_of(&world, ROBE).angle_between(Quat::IDENTITY) < 1e-3);
        }
    }

    /// A cape (`Sitter::hang`, `tuck`): what hangs down the back is turned ahead till its end is `PADDING` behind the face of the seat's back,
    /// however far an idle swings it out; one that hangs ahead of that stays as it is.
    #[test]
    fn a_cape_hangs_before_the_seats_back() {
        let (model, s) = sitter();
        assert_eq!(s.cape, vec![Cloth { bone: CAPE, skin: vec![(CAPE, CAPE_END)] }]);
        let end = |swung: f32| {
            let mut pose = model.bind_local();
            locomotion::turn(&model, &mut pose, &[CAPE], Vec3::X, swung.to_radians());
            let world = seated(&model, &s, &sat(false), pose);
            ((world[CAPE].transform_point3(CAPE_END) - BACK_AT).dot(BACK_FACES), turn_of(&world, CAPE).angle_between(Quat::from_rotation_x(swung.to_radians())))
        };
        for swung in [0.0, -30.0] {
            assert!((end(swung).0 + PADDING).abs() < 1e-3, "{swung}: {:?}", end(swung));
        }
        assert!(end(25.0).0 > 0.0 && end(25.0).1 < 1e-3, "{:?}", end(25.0));
    }

    /// `model`'s bind pose, its arms hanging, with the upper arms turned up ahead by `upper` degrees and the forearms by `fore` more.
    fn arms(model: &Character, upper: f32, fore: f32) -> Vec<(Quat, Vec3)> {
        let mut pose = model.bind_local();
        for (i, by) in [(5, upper), (13, upper), (6, fore), (14, fore)] {
            locomotion::turn(model, &mut pose, &[i], Vec3::X, by.to_radians());
        }
        pose
    }

    /// The hands go between their place and the clip's (`Sit::hands`): at 0 the arms are the clip's, here raised before the chest, half way
    /// they are between; and on the way from the thighs to the hip, over the seat's arm, they are nowhere lower than at the lower end.
    #[test]
    fn the_hands_leave_the_thighs_for_the_clip() {
        let (model, s) = sitter();
        let hand = |hands: f32| joint(&seated(&model, &s, &Sit { hands, ..sat(false) }, arms(&model, 60.0, 60.0)), s.hands[0].arm.hand);
        let (clip, half, thigh) = (hand(0.0), hand(0.5), hand(1.0));
        let body = |v: Vec3| v - Vec3::new(SEAT_X, SEAT_HIPS, SEAT_Z);
        assert!(body(clip).abs_diff_eq(Vec3::new(0.2, 0.5, -0.52), 1e-2), "{clip}");
        assert!(half.distance(clip) > 0.05 && half.distance(thigh) > 0.05 && half.distance(clip) < thigh.distance(clip));
        let lowest = |hands: f32| {
            let world = seated(&model, &s, &Sit { hands, ..sat(false) }, arms(&model, 0.0, 0.0));
            s.hands[0].skin.iter().map(|&(b, p)| world[b].transform_point3(p).y).fold(f32::MAX, f32::min)
        };
        let ends = lowest(0.0).min(lowest(1.0));
        for way in [0.1, 0.3, 0.5, 0.7, 0.9].map(lowest) {
            assert!(way > ends - 1e-3, "{way} {ends}");
        }
    }

    /// A medkit's clip is a standing body's (`Sitter::keep_in`): with the arms held straight out, and hanging to take the item at the hip, no
    /// corner of a hand is past the room before either seat.
    #[test]
    fn a_medkits_hands_stay_before_the_seat() {
        let (model, s) = sitter();
        for up in [0.0, 90.0] {
            for driver in [true, false] {
                let world = seated(&model, &s, &Sit { hands: 0.0, ..sat(driver) }, arms(&model, up, 0.0));
                for at in s.hands.iter().flat_map(|hand| &hand.skin).map(|&(b, p)| world[b].transform_point3(p)) {
                    let beside = if driver { -at.x } else { at.x };
                    let short = if driver { (at - WHEEL_AT).dot(WHEEL_FACES) - HANDS_OFF_WHEEL } else { at.z - HANDS_SHORT };
                    assert!(at.y > HANDS_OVER - 1e-3 && beside > HANDS_BETWEEN.0 - 1e-3 && beside < HANDS_BETWEEN.1 + 1e-3 && short > -1e-3, "arms up {up}: {at}");
                }
            }
        }
    }
}
