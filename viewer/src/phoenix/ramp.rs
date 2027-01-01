//! The Phoenix's ramp (#1043): one leaf on a hinge at the front end of the opening in the cabin's floor, let down toward the tail between two
//! pistons. While it is shut it is the floor there, the plate under it is a part of the belly, and its lower third lies under the floor behind
//! the opening, in a shallow bed in the belly (`super::front::BED`). Its measures, its looks and how it is laid down are the design's that the
//! product owner accepted (#1043, rig.py), with three of its edges closed: its floor and the plate under it begin over the hinge's very middle,
//! not 3 and 5 cm behind it, the hinge's barrel is as long as the opening is wide, and the plate's rim slopes down with the toe, over which it
//! stood out by a centimetre.
//!
//! Its pieces are made once, as they lie while it is shut, and only turned (`parts`, `pose`), so that their pictures stay on them. A place on the
//! leaf is how far it is from the middle (x), along it from the hinge's axis, and over the middle of its thickness (m; `on`).
//!
//! What it stops and what holds people at it is a sheet along it and a few walls (`solid`, `walls`), without what is drawn on it.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::math::{Quat, Vec2, Vec3};
use bevy::transform::components::Transform;

use super::dress::{wound, Dress};
use super::front::{BELLY, OPENING};
use super::hull::{belly, GROUND};
use super::rooms::DECK;
use crate::ship_rooms::clip::{area, fan, Vertex};
use crate::ship_rooms::ramp::{half_round, lead_in, sides, Ramp};
use crate::ship_rooms::HOLLOW_METAL;

/// The most it is turned down (rad, 33 degrees), however low the ground lies: from level ground's 27 so much that its foot follows the
/// ground another 0.65 m down. Reloaded's own.
pub const MOST: f32 = 0.58;
/// The least at which people get up it (rad, 24 degrees): where the ground at its foot is 0.25 m higher than under the ship's feet. From 0.3
/// on, the belly behind the opening is in the way of a head on it (`super::tests`).
pub const LEAST: f32 = 0.424;

/// Half its thickness (m), which is the floor's: as thick is the hinge's barrel, so that no gap opens at it however far the leaf is turned.
const THICK: f32 = (DECK - BELLY) / 2.0;
/// The hinge's axis (y, z): in the middle of the floor's thickness, at the front end of the opening.
const HINGE: (f32, f32) = (BELLY + THICK, OPENING.1 + THICK);
/// How long the leaf is from there to its toe: its lower edge is on the ground then.
const LONG: f32 = 7.28;
/// Half its width. The opening leaves 2 cm either side.
const HALF: f32 = 0.80;
/// Where its floor, level with the cabin's as far as that, slopes down to its lower third, and where it has come down to that (along it).
const LIP: (f32, f32) = (4.79, 4.90);
/// How high its lower third is: 1 cm of air is left over the bars on it, in the bed.
const LOW: f32 = 0.008;
/// Its toe: where that begins to slope down (along it), and how high its end is.
const TOE: (f32, f32) = (LONG - 0.24, -0.042);
/// The steel bars across it that boots hold on, on its upper part and on its lower third: the first one's place along it, how many there are,
/// half their length and how high they are.
const BARS: [(f32, usize, f32, f32); 2] = [(0.42, 12, 0.70, 0.024), (5.12, 6, 0.74, 0.016)];
/// How far apart those are (m), and half their width on top and at the foot.
const BAR: (f32, f32, f32) = (0.36, 0.018, 0.03);
/// The beams along its sides: from where to where across it, how high they are over its floor, and where along it they begin, are at their full
/// height, begin to run out toward the foot and have run out.
const BEAM: ((f32, f32), f32, [f32; 4]) = ((0.735, 0.80), 0.13, [0.10, 0.30, 3.35, 4.62]);
/// The painted edge of its lower third: from where it goes on to the side (across), where it begins (along it), and how far it is over the floor.
const EDGE: (f32, f32, f32) = (0.745, 4.92, 0.004);
/// The plate under it: half its width, a hand's breadth more than what goes up through the opening, and how high its rim is. The bed has a ledge over
/// that, so that nobody sees past it.
const PLATE: (f32, f32) = (0.855, -0.03);
/// The hinge's knuckles: where each is across the ship, half its length, and how far it stands out of the barrel.
const KNUCKLES: ([f32; 5], f32, f32) = ([-0.62, -0.31, 0.0, 0.31, 0.62], 0.06, 0.01);
/// Where a piston holds the leaf: along it, and how high.
const LUG: (f32, f32) = (2.9, 0.225);
/// What its two pistons hang from, the posts beside the opening (`super::rooms`): how far from the middle a piston is (x), and where its upper end is
/// (y, z); and how long its cylinder is from there, and its rod from the lug.
pub(super) const PISTON: ((f32, f32, f32), f32, f32) = ((0.744, -2.30, -5.62), 2.02, 1.30);

/// How many times a metre the picture of the floor is on it: as on the cabin's (`walls::Look::new`), on which it goes on while the ramp is shut.
const GRATE: f32 = 0.5;
/// How many times a metre the stripes are on the slopes of its lip and its toe.
const STRIPES: f32 = 1.6;

/// What of the ramp moves as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Piece {
    /// the leaf, with all that is on it
    Leaf,
    /// the pistons' cylinders, which swing under their posts
    Cylinders,
    /// their rods, which the leaf draws out of those
    Rods,
}

/// What a part of it is drawn with (bf_play's play_phoenix.rs has the looks).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Coat {
    /// the belly's plates, on its underside
    Plates,
    /// the floors' picture
    Grate,
    /// yellow and black stripes, on its slopes and its edges
    Stripes,
    /// the bright strip with slots across it, on the sides of its beams
    Ribs,
    /// plain: its sides, the hinge and the cylinders
    Dark,
    /// plain: the bars, the lugs and the rods
    Steel,
    /// plain: the cylinders' collars
    Yellow,
}

impl Coat {
    /// The wreck's material that has its picture; None for the floors', which is the cabin's own (`super::rooms::Finish::Plate`), and for a plain one.
    pub fn material(self) -> Option<u32> {
        match self {
            Coat::Plates => Some(Dress::Plates.material()),
            Coat::Stripes => Some(Dress::Stripes.material()),
            Coat::Ribs => Some(Dress::Ribs.material()),
            _ => None,
        }
    }
}

/// What is drawn of it, each piece as it lies while the ramp is shut, to be seen from its front alone.
pub type Parts = BTreeMap<(Piece, Coat), Vec<[Vertex; 3]>>;

/// A place on the leaf, in the ship's frame, while it is shut: `x` from the middle, `along` it from the hinge, `up` over the middle of its thickness.
fn on(x: f32, along: f32, up: f32) -> Vec3 {
    Vec3::new(x, HINGE.0 + up, HINGE.1 + along)
}

/// Where the pistons' upper ends are, and where they hold the leaf while it is shut, both in the middle of the ship (x 0).
fn piston() -> (Vec3, Vec3) {
    let ((_, y, z), ..) = PISTON;
    (Vec3::new(0.0, y, z), on(0.0, LUG.0, LUG.1))
}

/// What puts a piece of it where it is when the ramp is turned `down`. The cylinders swing about their upper ends to point at the lugs, and the rods
/// go along with those as the cylinders point.
pub fn pose(piece: Piece, down: f32) -> Transform {
    // (turned so far about a line across the ship through `at`, which goes to `to`)
    let about = |at: Vec3, to: Vec3, turn: f32| {
        let turned = Quat::from_rotation_x(turn);
        Transform::from_translation(to - turned * at).with_rotation(turned)
    };
    let (hinge, (post, lug)) = (on(0.0, 0.0, 0.0), piston());
    let leaf = about(hinge, hinge, down);
    let now = leaf.transform_point(lug);
    let falls = |to: Vec3| (post.y - to.y).atan2(to.z - post.z);
    let swing = falls(now) - falls(lug);
    match piece {
        Piece::Leaf => leaf,
        Piece::Cylinders => about(post, post, swing),
        Piece::Rods => about(lug, now, swing),
    }
}

/// How far down it is, as a share of all the way, after the share `time` of the time that takes: away within a fifth of it, then at an even pace,
/// and over the last two fifths slower and slower, so that the foot is laid down. It is raised the same way backwards. The design's `ramp_ease`.
pub fn laid_down(time: f32) -> f32 {
    /// Over which share of the time it gains its pace, and over which it loses it.
    const PACE: (f32, f32) = (0.20, 0.42);
    let ((away, slow), time) = (PACE, time.clamp(0.0, 1.0));
    let pace = 1.0 / (1.0 - away / 2.0 - slow / 2.0);
    if time < away {
        pace * time * time / (2.0 * away)
    } else if time < 1.0 - slow {
        pace * (time - away / 2.0)
    } else {
        1.0 - pace * (1.0 - time).powi(2) / (2.0 * slow)
    }
}

/// The ramp's parts.
pub fn parts() -> Parts {
    let mut made = Made::default();
    made.floor();
    made.bars();
    made.beams();
    made.plate();
    made.hinge();
    made.pistons();
    made.0
}

/// The parts as they are put together.
#[derive(Default)]
struct Made(Parts);

impl Made {
    /// Adds a flat convex face that faces the way it leans to (`toward`), each of its corners where `lay` has it on the picture. One with no area is left out.
    fn face(&mut self, of: (Piece, Coat), corners: &[Vec3], toward: Vec3, lay: impl Fn(Vec3) -> Vec2) {
        if area(corners).length() < 1e-6 {
            return;
        }
        let (corners, normal) = wound(corners.to_vec(), |c| *c, toward);
        let corners: Vec<Vertex> = corners.into_iter().map(|at| Vertex { at, normal, uv: lay(at) }).collect();
        self.0.entry(of).or_default().extend(fan(&corners));
    }

    /// The same in a plain colour.
    fn plain(&mut self, of: (Piece, Coat), corners: &[Vec3], toward: Vec3) {
        self.face(of, corners, toward, |_| Vec2::ZERO);
    }

    /// Adds a round bar from `a` to `b`, `radius` thick, with so many `sides`, and its ends where they are to be seen. One that lies across the ship
    /// has a corner at the top, one that lies along it at the side.
    fn round(&mut self, of: (Piece, Coat), (a, b): (Vec3, Vec3), radius: f32, sides: usize, ends: bool) {
        let along = (b - a).normalize_or(Vec3::X);
        let first = if along.x.abs() > 0.5 { Vec3::Y } else { Vec3::X };
        let second = along.cross(first);
        let out = |k: usize| { let (sin, cos) = (k as f32 / sides as f32 * TAU).sin_cos(); first * cos + second * sin };
        for k in 0..sides {
            let (one, next) = (out(k), out(k + 1));
            let corner = |end: Vec3, normal: Vec3| Vertex { at: end + normal * radius, normal, uv: Vec2::ZERO };
            let strip = wound(vec![corner(a, one), corner(b, one), corner(b, next), corner(a, next)], |c| c.at, one + next).0;
            self.0.entry(of).or_default().extend(fan(&strip));
        }
        for (end, toward) in [(a, -along), (b, along)].into_iter().filter(|_| ends) {
            self.plain(of, &(0..sides).map(|k| end + out(k) * radius).collect::<Vec<_>>(), toward);
        }
    }

    /// What people walk on, with the painted edges of its lower third, and its sides down to the rim of the plate under it.
    fn floor(&mut self) {
        let dark = (Piece::Leaf, Coat::Dark);
        let (half, rim) = (HALF, |up: f32| up.min(PLATE.1));
        // (from the hinge to its end: how far along, how high, and what it is drawn with from there on; its toe goes down past the rim on its way)
        let past = TOE.0 + (LONG - TOE.0) * (LOW - PLATE.1) / (LOW - TOE.1);
        let top = [(0.0, THICK, Coat::Grate), (LIP.0, THICK, Coat::Stripes), (LIP.1, LOW, Coat::Grate), (TOE.0, LOW, Coat::Stripes), (past, PLATE.1, Coat::Stripes), (LONG, TOE.1, Coat::Dark)];
        for w in top.windows(2) {
            let ((a, up, coat), (b, to, _)) = (w[0], w[1]);
            let scale = if coat == Coat::Grate { GRATE } else { STRIPES };
            self.face((Piece::Leaf, coat), &[on(-half, a, up), on(half, a, up), on(half, b, to), on(-half, b, to)], Vec3::Y, |p| Vec2::new(p.x, -p.z) * scale);
            for side in [1.0, -1.0] {
                let (x, out) = (side * half, side * PLATE.0);
                self.plain(dark, &[on(x, a, up), on(x, b, to), on(x, b, rim(to)), on(x, a, rim(up))], Vec3::X * side);
                self.plain(dark, &[on(x, a, rim(up)), on(out, a, rim(up)), on(out, b, rim(to)), on(x, b, rim(to))], Vec3::Y);
                self.plain(dark, &[on(out, a, rim(up)), on(out, b, rim(to)), on(out, b, -THICK), on(out, a, -THICK)], Vec3::X * side);
            }
        }
        // (its end, and the front ends of the rim, beside the hinge)
        self.plain(dark, &[on(-PLATE.0, LONG, -THICK), on(PLATE.0, LONG, -THICK), on(PLATE.0, LONG, TOE.1), on(-PLATE.0, LONG, TOE.1)], Vec3::Z);
        let (inner, from, over) = EDGE;
        for side in [1.0, -1.0] {
            self.plain(dark, &[on(side * half, 0.0, -THICK), on(side * PLATE.0, 0.0, -THICK), on(side * PLATE.0, 0.0, PLATE.1), on(side * half, 0.0, PLATE.1)], Vec3::NEG_Z);
            let at = |x: f32, along: f32| on(side * x, along, LOW + over);
            self.face((Piece::Leaf, Coat::Stripes), &[at(inner, from), at(half, from), at(half, TOE.0), at(inner, TOE.0)], Vec3::Y, |p| Vec2::new((p.x.abs() - inner) / (half - inner) * 0.5, -p.z * 1.5));
        }
    }

    /// The bars across it: steel on top, dark in front and behind, where they slope down.
    fn bars(&mut self) {
        let (apart, top, foot) = BAR;
        for ((first, count, half, high), floor) in BARS.into_iter().zip([THICK, LOW]) {
            for along in (0..count).map(|k| first + apart * k as f32) {
                let at = |x: f32, by: f32| on(x * half, along + by, if by.abs() < foot { floor + high } else { floor });
                let across = |a: f32, b: f32| [at(-1.0, a), at(1.0, a), at(1.0, b), at(-1.0, b)];
                self.plain((Piece::Leaf, Coat::Steel), &across(-top, top), Vec3::Y);
                self.plain((Piece::Leaf, Coat::Dark), &across(-foot, -top), Vec3::new(0.0, 1.0, -1.0));
                self.plain((Piece::Leaf, Coat::Dark), &across(top, foot), Vec3::new(0.0, 1.0, 1.0));
                for side in [1.0, -1.0] {
                    self.plain((Piece::Leaf, Coat::Dark), &[-foot, -top, top, foot].map(|by| at(side, by)), Vec3::X * side);
                }
            }
        }
    }

    /// The beams along its sides, which run out toward the foot, striped on top and ribbed at the sides; and on each the two lugs that a piston holds it by.
    fn beams(&mut self) {
        let ((inner, outer), high, [from, full, falls, to]) = BEAM;
        let line = [(from, THICK), (full, THICK + high), (falls, THICK + high), (to, THICK)];
        for side in [1.0, -1.0] {
            for w in line.windows(2) {
                let ((a, up), (b, over)) = (w[0], w[1]);
                let top = [on(side * inner, a, up), on(side * outer, a, up), on(side * outer, b, over), on(side * inner, b, over)];
                self.face((Piece::Leaf, Coat::Stripes), &top, Vec3::Y, |p| Vec2::new((p.x - inner) / (outer - inner) * 0.5, -p.z * 1.5));
            }
            for (x, toward) in [(inner, -side), (outer, side)] {
                self.face((Piece::Leaf, Coat::Ribs), &line.map(|(along, up)| on(side * x, along, up)), Vec3::X * toward, |p| Vec2::new((p.y - DECK) / high * 0.9 + 0.05, -p.z * 0.9));
            }
            // (two plates, 24 mm thick and 15 cm long, either side of the piston's end)
            for x in [-0.045, 0.045].map(|off| side * PISTON.0.0 + off) {
                let (lo, hi) = (on(x - 0.012, LUG.0 - 0.075, THICK), on(x + 0.012, LUG.0 + 0.075, LUG.1 + 0.05));
                let steel = (Piece::Leaf, Coat::Steel);
                for (z, toward) in [(lo.z, Vec3::NEG_Z), (hi.z, Vec3::Z)] {
                    self.plain(steel, &[lo.with_z(z), hi.with_z(z).with_y(lo.y), hi.with_z(z), lo.with_z(z).with_y(hi.y)], toward);
                }
                for (x, toward) in [(lo.x, Vec3::NEG_X), (hi.x, Vec3::X)] {
                    self.plain(steel, &[lo.with_x(x), lo.with_x(x).with_z(hi.z), hi.with_x(x), hi.with_x(x).with_z(lo.z)], toward);
                }
                self.plain(steel, &[lo.with_y(hi.y), hi.with_z(lo.z), hi, hi.with_x(lo.x)], Vec3::Y);
            }
        }
    }

    /// The plate under it, of the belly's own plates with their picture as that has it there.
    fn plate(&mut self) {
        let (half, low) = (PLATE.0, -THICK);
        self.0.entry((Piece::Leaf, Coat::Plates)).or_default().extend(belly(&[on(0.0, 0.0, low), on(half, 0.0, low), on(half, LONG, low), on(0.0, LONG, low)]));
    }

    /// The hinge: its barrel from one side of the opening to the other, and the knuckles on that.
    fn hinge(&mut self) {
        let (dark, (places, half, out)) = ((Piece::Leaf, Coat::Dark), KNUCKLES);
        self.round(dark, (on(-OPENING.0, 0.0, 0.0), on(OPENING.0, 0.0, 0.0)), THICK, 24, false);
        for x in places {
            self.round(dark, (on(x - half, 0.0, 0.0), on(x + half, 0.0, 0.0)), THICK + out, 12, true);
        }
    }

    /// The two pistons: a cylinder with two collars on the pin of its post, and a rod on the one between the lugs.
    fn pistons(&mut self) {
        let ((x, ..), long, rod) = PISTON;
        let (post, lug) = piston();
        let way = (lug - post).normalize();
        for side in [1.0, -1.0] {
            let (top, end) = (post.with_x(side * x), lug.with_x(side * x));
            let across = |at: Vec3, from: f32, to: f32| (at + Vec3::X * side * from, at + Vec3::X * side * to);
            self.round((Piece::Cylinders, Coat::Dark), (top - way * 0.05, top + way * long), 0.042, 12, true);
            for (from, to) in [(0.10, 0.16), (long - 0.09, long + 0.012)] {
                self.round((Piece::Cylinders, Coat::Yellow), (top + way * from, top + way * to), 0.05, 12, true);
            }
            // (into the post, `super::rooms`)
            self.round((Piece::Cylinders, Coat::Steel), across(top, -0.03, 0.10), 0.032, 12, true);
            self.round((Piece::Rods, Coat::Steel), (end, end - way * rod), 0.024, 12, true);
            self.round((Piece::Rods, Coat::Dark), across(end, -0.046, 0.046), 0.042, 12, true);
        }
    }
}

/// The bottom edge of its toe, which rests on the ground, when it is turned `down`.
pub fn foot(down: f32) -> Vec3 {
    pose(Piece::Leaf, down).transform_point(on(0.0, LONG, -THICK))
}

/// A flat sheet along the ramp turned `down`, `half` wide each side, met from both sides.
fn sheet(down: f32, half: f32, (from, to): (f32, f32)) -> Vec<([Vec3; 3], u8)> {
    // (it bridges the round hinge, from the very front edge of the opening in the deck on)
    let floor = |x, a: f32| Vec3::new(x, DECK - a * down.sin(), OPENING.1 + a * down.cos());
    both_ways([floor(-half, from), floor(half, from), floor(half, to), floor(-half, to)])
}

/// A flat shape as what it stops, from both sides, with its world material.
fn both_ways(corners: [Vec3; 4]) -> Vec<([Vec3; 3], u8)> {
    fan(&corners).flat_map(|[a, b, c]| [[a, b, c], [a, c, b]]).map(|t| (t, HOLLOW_METAL)).collect()
}

/// What it stops when it is turned `down`, with its world material: its upper side alone, without the bars and the edges on it. While it is shut that is
/// the floor over the opening, and the plate under it is there too, as a part of the belly.
pub fn solid(down: f32) -> Vec<([Vec3; 3], u8)> {
    if down == 0.0 {
        let (half, end) = (PLATE.0, HINGE.1 + LONG);
        let plate = [(-half, OPENING.1), (half, OPENING.1), (half, end), (-half, end)].map(|(x, z)| Vec3::new(x, BELLY, z));
        return [sheet(0.0, OPENING.0, (0.0, OPENING.2 - OPENING.1)), both_ways(plate)].concat();
    }
    // (narrower than it is drawn: clear of its beams, and led onto the toe)
    [sheet(down, 0.77, (0.0, LONG / 2.0)), sheet(down, 0.68, (LONG / 2.0, LONG + 0.1))].concat()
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
    let half = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
    Ramp::of(&turned(solid(down)), GROUND, ship * half, rooms.map(half_round))
}
