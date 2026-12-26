//! The Phoenix's ramp (#982, `super`): two halves on a hinge at the front of the opening in the cabin's floor, let down toward the
//! tail until its foot is on the ground (`ship_rooms::ramp::turn`). Reloaded's own, to the design's measures: the wreck has none. It
//! doesn't move: the ship is parked with it down.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::Vec3;
use bevy::transform::components::Transform;

use super::front::{BELLY, OPENING};
use super::hull::GROUND;
use super::rooms::{Finish, Paint, Room, DECK};
use crate::ship_rooms::clip::fan;
use crate::ship_rooms::ramp::{half_round, lead_in, sides, Ramp};
use crate::ship_rooms::walls::{Look, Walls};
use crate::ship_rooms::HOLLOW_METAL;

/// The most it is turned down (rad, 33 degrees), however low the ground lies: from level ground's 27 so much that its foot follows the
/// ground another 0.65 m down. Reloaded's own.
pub const MOST: f32 = 0.58;
/// The least at which people get up it (rad, 24 degrees): where the ground at its foot is 0.25 m higher than under the ship's feet. From 0.3
/// on, the belly behind the opening is in the way of a head on it (`super::tests`).
pub const LEAST: f32 = 0.424;
/// How long it is (m): the design's, whose foot is 6.6 m behind its hinge.
const LONG: f32 = 7.44;
/// Where its lower half begins (m along it).
const MIDDLE: f32 = LONG / 2.0;
/// Half the width of its upper half and of its lower, which slides into that (m).
const HALVES: (f32, f32) = (0.77, 0.68);
/// How thick it is (m).
const THICK: f32 = 0.1;
/// How high over the ground its upper side ends (m): the lower edge of its foot is in the ground by less than its own thickness.
const OVER: f32 = 0.06;
/// How many parts each half is divided in by the bars across it.
const TREADS: usize = 9;
/// Where the struts hang (x, z), under the edge of the opening, and at how many metres along the ramp they hold it.
const STRUTS: ((f32, f32), f32) = ((0.8, -3.4), 2.6);

/// The place `x` across the ramp, `along` it from its hinge and `up` off its upper side, when it is turned `down`.
fn at(down: f32, x: f32, along: f32, up: f32) -> Vec3 {
    let (sin, cos) = down.sin_cos();
    Vec3::new(x, DECK - along * sin + up * cos, OPENING.1 + along * cos + up * sin)
}

/// Its foot when it is turned `down`: what is to meet the ground.
pub fn foot(down: f32) -> Vec3 {
    at(down, 0.0, LONG, 0.0) - Vec3::Y * OVER
}

/// The ramp as it is drawn when it is turned `down`: both halves with painted edges and bars across them, and the struts it hangs by.
pub fn faces(down: f32) -> Walls<Paint> {
    let look = |finish: Finish| Look::new((Room::Outside, finish)).hollow();
    let (plate, dark, hazard) = (look(Finish::Plate), look(Finish::Dark), look(Finish::Hazard));
    let mut out = Walls::default();
    let p = |x: f32, along: f32, up: f32| at(down, x, along, up);
    for (half, from, to) in [(HALVES.0, 0.0, MIDDLE), (HALVES.1, MIDDLE, LONG)] {
        out.bar(p(0.0, from, -THICK / 2.0), p(0.0, to, -THICK / 2.0), (2.0 * half, THICK), plate);
        for x in [half - 0.04, 0.04 - half] {
            out.bar(p(x, from, 0.03), p(x, to, 0.03), (0.08, 0.08), hazard);
        }
        for k in 1..TREADS {
            let along = from + (to - from) * k as f32 / TREADS as f32;
            out.bar(p(0.1 - half, along, 0.012), p(half - 0.1, along, 0.012), (0.05, 0.025), dark);
        }
    }
    let ((x, z), along) = STRUTS;
    for side in [1.0, -1.0] {
        let knee = p(side * OPENING.0, along, -0.03);
        out.bar(Vec3::new(side * x, BELLY + 0.05, z), knee, (0.07, 0.07), dark);
        out.bar(knee, p(side * HALVES.0, MIDDLE, -0.03), (0.05, 0.05), dark);
    }
    out
}

/// A flat sheet along the ramp turned `down`, `half` wide each side, met from both sides.
fn sheet(down: f32, half: f32, (from, to): (f32, f32)) -> Vec<([Vec3; 3], u8)> {
    let corners = [at(down, -half, from, 0.0), at(down, half, from, 0.0), at(down, half, to, 0.0), at(down, -half, to, 0.0)];
    fan(&corners).flat_map(|[a, b, c]| [[a, b, c], [a, c, b]]).map(|t| (t, HOLLOW_METAL)).collect()
}

/// What it stops when it is turned `down`, with its world material: its upper side alone, without the bars and the edges on it.
pub fn solid(down: f32) -> Vec<([Vec3; 3], u8)> {
    [sheet(down, HALVES.0, (0.0, MIDDLE)), sheet(down, HALVES.1, (MIDDLE, LONG))].concat()
}

/// These triangles in the ship's frame turned half round (`half_round`), in which the ramp goes down toward the nose.
fn turned(solid: Vec<([Vec3; 3], u8)>) -> Vec<([Vec3; 3], u8)> {
    solid.into_iter().map(|(t, material)| (t.map(half_round), material)).collect()
}

/// What it has for people alone when it is turned `down`: what keeps them out of its sides, under the edges of its lower half
/// (`ramp::sides`), and leads them up it through the opening (`ramp::lead_in`).
pub fn walls(down: f32) -> Vec<([Vec3; 3], u8)> {
    let low = turned(sheet(down, HALVES.1, (0.0, LONG)));
    let (half, front, back) = OPENING;
    let edge = [back, front].map(|z| half_round(Vec3::new(-half, BELLY, z)));
    turned([sides(&low, GROUND), lead_in(&low, GROUND, edge)].concat())
}

/// What the AI has to know of it when the ship stands at `ship`, its ramp turned `down`; `rooms` are the corners of its rooms' faces.
pub fn way_round(down: f32, ship: Transform, rooms: impl Iterator<Item = Vec3>) -> Option<Ramp> {
    let half = Transform::from_rotation(bevy::math::Quat::from_rotation_y(std::f32::consts::PI));
    Ramp::of(&turned(solid(down)), GROUND, ship * half, rooms.map(half_round))
}
