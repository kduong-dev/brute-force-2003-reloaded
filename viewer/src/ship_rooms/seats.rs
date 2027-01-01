//! The seats in a ship's rooms (#982, #983): where somebody can sit down, where his hips are then, and where he stands when he gets up again.
//! Every chair that stands in a ship (`super::kinds::CHAIR`) is a seat, and nothing else is: a bunk isn't one. A ship's own module has the list
//! of its seats (`crate::phoenix::props::SEATS`, `crate::troop_ship::props::SEATS`), and its furniture is put down by that, so a chair that is
//! moved there takes its seat along. Who sits in one, and how he is drawn, is bf_play's play_ship_seats.rs.
//!
//! **Nothing of it is the game's**: nobody sits down in it. The chair is the one in the chopper's cockpit (#985), and how a body sits on it was
//! fitted there (bf_play's play_cockpit_design.rs); the rest is Reloaded's own.
//!
//! A seat's own frame: its origin on the deck, under the hips of who sits there; -z the way the chair faces, y up (metres). What is said "in the
//! ship's frame" is in the ship's (`super`).

use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use super::body::{HEIGHT, RADIUS, STEP_UP};
use crate::arena::{Arena, Mover};

/// A seat: a chair as it stands in a ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// what it is called, in the log and in the docs (viewer/docs/maps/phoenix.md and troop-ship.md have both lists)
    pub name: &'static str,
    /// where the middle of the chair's foot stands, on its deck (the ship's frame)
    pub at: Vec3,
    /// how far the chair is turned, as a prop is (`super::furniture::Prop::turn`, degrees): at 90 it faces the nose
    pub turn: f32,
    /// how far ahead of the hips the first thing is that toes would be in (m), or OPEN: measured on the furniture as it is drawn, which
    /// `super::checks::seats_are_right` does again
    pub toes: f32,
}

/// How far ahead of the hips (m) is looked for something in the toes' way: farther than anybody's reach there (0.45 to 0.78 with the ankles
/// half a metre ahead: bf_play's play_vehicle_cab_pose.rs).
pub const OPEN: f32 = 0.95;
/// Where the hips of who sits on the chair are: how high over its deck, and how far ahead of the middle of its foot (m). The chopper pilot's
/// (play_cockpit_design.rs `HIPS`, `SEAT`).
pub const HIPS: (f32, f32) = (0.64, 0.11);
/// The front of the chair's back in the seat's own frame: its middle and the way it faces (play_cockpit_design.rs `BACK_AT`, `BACK_FACES`, which
/// are measured on the chair).
pub const BACK: (Vec3, Vec3) = (Vec3::new(0.0, 0.98, HIPS.1 + 0.2165), Vec3::new(0.0, 0.283, -0.959_1));

/// Where the eyes are of who sits right at a ship's windscreen, as he looks straight ahead: how high over his deck, and how far ahead of his hips (m), each
/// from the least to the most. bf_play holds everybody's own within that there (play_vehicle_eyes.rs `WINDSCREEN`, which says what it was fitted to).
pub const EYES: ((f32, f32), (f32, f32)) = ((1.45, 1.52), (0.1, 0.4));

/// How near to a seat (m, over the deck from the middle of the chair's foot) one sits down in it: an arm's length from the side of the chair
/// that one walks up to, which holds his middle 0.8 m off. Reloaded's own.
pub const REACH: f32 = 1.25;
/// How much higher or lower than its deck he may stand for that (m): in the Phoenix one gets to the pilots' seats only as far as the step behind
/// them, 0.3 m under their deck.
pub const STEPS: f32 = 0.6;
/// How high over the deck (m) a line goes from a seat to whoever wants to sit there, or to where who gets up would stand, and meets no wall: over
/// the chair's back (1.32) and under every ceiling. Reloaded's own.
pub const OVER: f32 = 1.45;
/// Where a place is looked for to stand for who gets up (`Seat::beside`): how far from the middle of the chair's foot (m), and how far round from
/// the way it faces (degrees, to either side): the nearest first, and of those the ones beside the chair. Reloaded's own.
const AWAY: [f32; 9] = [0.8, 0.9, 1.0, 1.1, 1.2, 1.35, 1.5, 1.65, 1.8];
/// See `AWAY`.
const ROUND: [f32; 9] = [90.0, 110.0, 70.0, 130.0, 150.0, 180.0, 50.0, 30.0, 0.0];
/// How far (m) from every wall one is set down beyond his own breadth: what `Arena::clear` lets a body be in one.
const SLACK: f32 = 0.05;

/// What one looks out through at a ship's windscreen: how high its foot and its top are and how far from the middle its sides, each with how far along the
/// ship that is (m; the ship's frame).
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub foot: (f32, f32),
    pub top: (f32, f32),
    pub side: (f32, f32),
}

impl Window {
    /// How much of the view ahead it shows from `eye`: from its lower left to its upper right corner, each so far to the right of straight ahead and over it
    /// (tangents of the angles).
    pub fn seen(&self, eye: Vec3) -> [Vec2; 2] {
        let off = |v: f32, z: f32, from: f32| (v - from) / (eye.z - z);
        let (side, z) = self.side;
        [(-side, self.foot), (side, self.top)].map(|(x, (y, far))| Vec2::new(off(x, z, eye.x), off(y, far, eye.y)))
    }
}

impl Seat {
    /// A seat with nothing before its toes: see the fields.
    pub const fn new(name: &'static str, (x, y, z): (f32, f32, f32), turn: f32) -> Seat {
        Seat { name, at: Vec3::new(x, y, z), turn, toes: OPEN }
    }

    /// The same with something `toes` ahead of the hips.
    pub const fn toes(self, toes: f32) -> Seat {
        Seat { toes, ..self }
    }

    /// How far round from the nose one looks who sits there (radians, as a character's heading: to the left from above).
    pub fn facing(&self) -> f32 {
        (self.turn - 90.0).to_radians()
    }

    /// The seat's own frame (the module notes) in the ship's.
    pub fn place(&self) -> Transform {
        let turn = Quat::from_rotation_y(self.facing());
        Transform { translation: self.at + turn * (Vec3::NEG_Z * HIPS.1), rotation: turn, scale: Vec3::ONE }
    }

    /// Where the eyes may be of who sits here right at the windscreen (`EYES`; the ship's frame): the four ends of that.
    pub fn eyes(&self) -> [Vec3; 4] {
        let (up, ahead) = EYES;
        [(up.0, ahead.0), (up.0, ahead.1), (up.1, ahead.0), (up.1, ahead.1)].map(|(y, z)| self.place().transform_point(Vec3::new(0.0, y, -z)))
    }

    /// How far (m, over the deck) one is from the seat whose feet are at `feet` in the ship's frame; None if he is too far from it to sit down there
    /// (`reach`), or not on its deck.
    pub fn from(&self, feet: Vec3, reach: f32) -> Option<f32> {
        let far = feet.xz().distance(self.at.xz());
        (far <= reach && (feet.y - self.at.y).abs() <= STEPS).then_some(far)
    }

    /// Whether nothing solid is between the seat, in the ship at `frame`, and one who stands at `at` (x, z, the ship's frame): no wall, and nothing
    /// that is higher than the chairs (OVER). What only holds people doesn't count, as the walls round the chair itself do that.
    pub fn open(&self, arena: &Arena, frame: &Transform, at: Vec2) -> bool {
        let [from, to] = [self.at.xz(), at].map(|p| frame.transform_point(p.extend(self.at.y + OVER).xzy()));
        let way = to - from;
        arena.ray_normal(from, way.normalize_or_zero(), way.length()).is_none()
    }

    /// Where the feet of one are (the world's) who stands at `at` (x, z, the ship's frame) beside the seat, in the ship that is `ship` in the arena and
    /// at `frame`: on a floor of the ship's own, a step from the seat's deck at the most, in no wall and in nothing else (no step or chair that is higher
    /// than his feet, which he would stand in), and with nothing between him and the seat. None if he can't stand there.
    pub fn stands(&self, arena: &Arena, ship: u32, frame: &Transform, at: Vec2) -> Option<Vec3> {
        let over = frame.transform_point(at.extend(self.at.y).xzy());
        let (x, z, top) = (over.x, over.z, over.y + STEP_UP);
        let (feet, ..) = arena.floor_at(x, z, top, Mover::Player)?;
        let (.., object) = arena.floor_kind(x, z, top, Mover::Player)?;
        let feet = Vec3::new(x, feet, z);
        let right = object == Some(ship) && over.y - feet.y <= STEP_UP
            && arena.clear(feet.xz(), RADIUS + SLACK, feet.y, feet.y + HEIGHT, STEP_UP, Mover::Player)
            && arena.inside_span(feet.xz(), feet.y + STEP_UP, feet.y + HEIGHT).is_none()
            && arena.floor_at(x, z, feet.y + HEIGHT, Mover::Player).is_some_and(|f| f.0 - feet.y < SLACK)
            && self.open(arena, frame, at);
        right.then_some(feet)
    }

    /// Where who gets up from the seat stands (his feet, the world's), in the ship that is `ship` in the arena and at `frame`: where he was when he sat
    /// down, `from` (the ship's frame), or else the nearest place round the chair (`AWAY`, `ROUND`), the first that he can stand at (`stands`) and that
    /// isn't `taken`. None where there is none: he stays in his seat.
    pub fn beside(&self, arena: &Arena, ship: u32, frame: &Transform, from: Option<Vec3>, taken: impl Fn(Vec3) -> bool) -> Option<Vec3> {
        let round = AWAY.into_iter().flat_map(|far| ROUND.into_iter().flat_map(move |angle| [angle, -angle].map(|a| (far, a))));
        let round = round.map(|(far, angle)| {
            let way = Quat::from_rotation_y(self.facing() + angle.to_radians()) * Vec3::NEG_Z;
            (self.at + way * far).xz()
        });
        from.map(|p| p.xz()).into_iter().chain(round).find_map(|at| self.stands(arena, ship, frame, at).filter(|&feet| !taken(feet)))
    }
}
