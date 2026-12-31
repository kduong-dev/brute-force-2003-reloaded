//! The Phoenix's single hinged boarding ramp and its two pistons (#1043, rig.py).
//! Ship coordinates are metres, x right, y up and z toward the tail.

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
/// The approved one-piece leaf in rig.py, including its low section under the aft floor.
const LONG: f32 = 7.28;
/// Half-width of the same leaf. The opening leaves 2 cm either side.
const HALF: f32 = 0.80;
/// Distance to the step down into the shallow recess behind the opening.
const LIP: f32 = 4.79;

/// The hinge is in the middle of the 10 cm deck at z -5.95 (#1043).
fn at(down: f32, x: f32, along: f32, up: f32) -> Vec3 {
    let (sin, cos) = down.sin_cos();
    Vec3::new(x, DECK - 0.05 - along * sin + (up + 0.05) * cos, -5.95 + along * cos + (up + 0.05) * sin)
}

/// The bottom edge of the toe rests on the ground.
pub fn foot(down: f32) -> Vec3 { at(down, 0., LONG, -0.1) }

/// Keep the plate texture aligned with the surrounding belly when closed.
pub fn underside(down: f32) -> Vec<[crate::ship_rooms::clip::Vertex; 3]> {
    let mut skin = Vec::new();
    for (a, b) in [(0., LIP), (LIP, LONG)] {
        let depth = if a == 0. { -0.1 } else { -0.108 };
        let points = [(-0.825, a), (0.825, a), (0.825, b), (-0.825, b)].map(|(x,z)| {
            let mut v = super::dress::plated(at(0., x, z, depth), Vec3::NEG_Y);
            v.at = at(down, x, z, depth);
            v.normal = Vec3::new(0., -down.cos(), -down.sin());
            v
        });
        skin.extend(fan(&points));
    }
    skin
}

/// The walking surface, tapered rails, tread bars and telescoping pistons of the single leaf.
pub fn faces(down: f32) -> Walls<Paint> {
    let look = |finish: Finish| Look::new((Room::Outside, finish)).hollow();
    let (plate, dark, hazard) = (look(Finish::Plate), look(Finish::Dark), look(Finish::Hazard));
    let mut out = Walls::default();
    let p = |x, z, up| at(down, x, z, up);
    for (a,b,y) in [(0., LIP, 0.), (LIP, LONG, -0.042)] {
        out.face(&[p(-HALF,a,y),p(HALF,a,y),p(HALF,b,y),p(-HALF,b,y)], Vec3::Y, plate);
        for s in [-1.,1.] {
            let x = s * HALF;
            out.face(&[p(x,a,y),p(x,a,-0.1),p(x,b,-0.1),p(x,b,y)], Vec3::X * s, dark);
        }
    }
    for (z, y, low) in [(0.,0.,-0.1),(LIP,0.,-0.042),(LONG,-0.042,-0.108)] {
        out.face(&[p(-HALF,z,y),p(HALF,z,y),p(HALF,z,low),p(-HALF,z,low)], if z == 0. { Vec3::NEG_Z } else { Vec3::Z }, plate);
    }
    for i in 1..18 {
        let a = LONG * i as f32 / 18.;
        let h = if a < LIP { 0.012 } else { -0.034 };
        out.bar(p(-0.7,a,h),p(0.7,a,h),(0.05,0.016),dark);
    }
    for s in [-1.,1.] {
        let x = s * 0.765;
        out.bar(p(x,0.,0.06),p(x,3.35,0.06),(0.065,0.13),hazard);
        out.bar(p(x,3.35,0.11),p(x,4.62,0.012),(0.065,0.035),hazard);
        out.bar(p(x,LIP,-0.035),p(x,LONG,-0.035),(0.065,0.012),hazard);
        let anchor = Vec3::new(s * 0.744,-2.30,-5.62);
        let lug = p(s * 0.744,2.9,0.175);
        let axis = (lug - anchor).normalize();
        out.bar(anchor, anchor + 2.02 * axis, (0.10,0.10), dark);
        out.bar(lug - 1.30 * axis, lug, (0.055,0.055), plate);
        out.bar(lug, p(s * 0.744,2.9,0.),(0.09,0.09),dark);
    }
    out
}

/// A flat sheet along the ramp turned `down`, `half` wide each side, met from both sides.
fn sheet(down: f32, half: f32, (from, to): (f32, f32)) -> Vec<([Vec3; 3], u8)> {
    // Bridge the round hinge to the exact front edge of the deck opening.
    let floor = |x, a: f32| Vec3::new(x, DECK - a * down.sin(), OPENING.1 + a * down.cos());
    let corners = [floor(-half, from), floor(half, from), floor(half, to), floor(-half, to)];
    fan(&corners).flat_map(|[a, b, c]| [[a, b, c], [a, c, b]]).map(|t| (t, HOLLOW_METAL)).collect()
}

/// What it stops when it is turned `down`, with its world material: its upper side alone, without the bars and the edges on it.
pub fn solid(down: f32) -> Vec<([Vec3; 3], u8)> {
    if down == 0. { return sheet(0., OPENING.0, (0., OPENING.2 - OPENING.1)); }
    // Keep the original walkable strip clear of the rails and lead it onto the toe.
    [sheet(down, 0.77, (0., LONG / 2.)), sheet(down, 0.68, (LONG / 2., LONG + 0.1))].concat()
}

/// These triangles in the ship's frame turned half round (`half_round`), in which the ramp goes down toward the nose.
fn turned(solid: Vec<([Vec3; 3], u8)>) -> Vec<([Vec3; 3], u8)> {
    solid.into_iter().map(|(t, material)| (t.map(half_round), material)).collect()
}

/// What it has for people alone when it is turned `down`: what keeps them out of its sides, under the edges of its lower half
/// (`ramp::sides`), and leads them up it through the opening (`ramp::lead_in`).
pub fn walls(down: f32) -> Vec<([Vec3; 3], u8)> {
    let low = turned(sheet(down, 0.68, (0.0, LONG + 0.1)));
    let (half, front, back) = OPENING;
    let edge = [back, front].map(|z| half_round(Vec3::new(-half, BELLY, z)));
    turned([sides(&low, GROUND), lead_in(&low, GROUND, edge)].concat())
}

/// What the AI has to know of it when the ship stands at `ship`, its ramp turned `down`; `rooms` are the corners of its rooms' faces.
pub fn way_round(down: f32, ship: Transform, rooms: impl Iterator<Item = Vec3>) -> Option<Ramp> {
    let half = Transform::from_rotation(bevy::math::Quat::from_rotation_y(std::f32::consts::PI));
    Ramp::of(&turned(solid(down)), GROUND, ship * half, rooms.map(half_round))
}
