//! The outside of the restored ship's cockpit (#982, `super`), which the wreck lacks: a square box before the front hull (`super::front`),
//! as wide as that, made like the boxes of the wreck's engines. A thick dark rim flares out round one band of windows, across the front
//! and back along both sides; behind its lip a bright reveal goes in to the glass; the wall under the windows is set back, with the guns on
//! it, and two low ridges lie on the roof. It is Reloaded's own, to the design that the product owner chose for it (#982's square cockpit,
//! "A2"); its pictures are the wreck's, laid on as the wreck's own engine boxes have them. What is inside is `super::rooms`.
//!
//! All of it is on the right side of the ship; the left side is its mirror image (`super::hull`). The ship's frame: x to the right, y up, z
//! to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::front::{BELLY, JOINT, OUTLINE};
use crate::ship_rooms::clip::{area, Vertex};

/// Half the box's width: the front hull's, whose sides and belly go on in the box's.
const HALF: f32 = OUTLINE[1].x;
/// The roof's height (y): 0.3 m over the front hull's.
pub const ROOF: f32 = 0.2;
/// Where the box's front edge is (z).
const FRONT: f32 = -10.6;
/// Where the wall under the windows is (z).
const CHIN: f32 = -10.3;

/// A line round the windows: across the front and back along both sides, over the glass and under it, and down behind it at the sides'
/// rear ends. The rim lies between the first of LINES and the second, its lip, and the reveal between that and the third, where the
/// glass is.
struct Line {
    /// how far outside the box it is (m), to the side and to the front
    out: f32,
    /// its height over the glass (y)
    top: f32,
    /// its height under it (y)
    foot: f32,
    /// where it goes down at the sides (z)
    rear: f32,
}

/// See `Line`. The design's.
const LINES: [Line; 3] = [
    Line { out: 0.0, top: ROOF, foot: -1.86, rear: JOINT },
    Line { out: 0.15, top: -0.3, foot: -1.36, rear: -6.9 },
    Line { out: -0.3, top: -0.46, foot: -1.22, rear: -7.05 },
];

impl Line {
    /// Its corner at the box's front, at height `y`.
    fn corner(&self, y: f32) -> Vec3 {
        Vec3::new(HALF + self.out, y, FRONT - self.out)
    }

    /// Its place in the middle of the front, at height `y`.
    fn middle(&self, y: f32) -> Vec3 {
        self.corner(y).with_x(0.0)
    }

    /// Its rear end at the side, at height `y`.
    fn end(&self, y: f32) -> Vec3 {
        self.corner(y).with_z(self.rear)
    }
}

/// The band of windows: how far from the middle the side ones are (x), where the front one is (z) and the side ones end (z), and between
/// which heights they are (y).
pub const BAND: (f32, f32, f32, (f32, f32)) = (HALF + LINES[2].out, FRONT - LINES[2].out, LINES[2].rear, (LINES[2].foot, LINES[2].top));

/// Which of the wreck's pictures a piece of the shell has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dress {
    /// the hull's plates (`super::hull::PLATES`)
    Plates,
    /// the dark panels of its engine boxes' rims (texture h_ff111bc0)
    Rim,
    /// the bright lip and the recess behind it (texture h_0b80260e)
    Reveal,
}

impl Dress {
    /// The wreck's material with that picture.
    pub fn material(self) -> u32 {
        match self {
            Dress::Plates => super::hull::PLATES,
            Dress::Rim => 0xF090_362B,
            Dress::Reveal => 0xF3D2_92F0,
        }
    }
}

/// How many times a metre the picture of the plates repeats on the wreck's engine boxes, measured on its side pod: on what stands upright
/// up it and along it, as it lies there a quarter turned, and on what lies flat.
const PLATE_SCALE: (Vec2, f32) = (Vec2::new(0.83, 0.53), 0.2);

/// A corner at `at` of a plate that faces `n`, its picture as on the engine boxes.
pub fn plated(at: Vec3, n: Vec3) -> Vertex {
    /// What faces up or down more than this (the sine of how far) counts as flat: the edges cut off the front hull, at 45 degrees, don't.
    const FLAT: f32 = 0.8;
    let (upright, flat) = PLATE_SCALE;
    let along = if n.x.abs() >= n.z.abs() { at.z } else { at.x };
    Vertex { at, normal: n, uv: if n.y.abs() > FLAT { Vec2::new(at.x, -at.z) * flat } else { Vec2::new(at.y, -along) * upright } }
}

/// These corners of a flat shape, each with what goes with it, wound so that it faces `toward` (a direction it leans to), the first one kept
/// first; and the way it faces.
pub fn wound<T>(mut corners: Vec<T>, at: impl Fn(&T) -> Vec3, toward: Vec3) -> (Vec<T>, Vec3) {
    let n = area(&corners.iter().map(at).collect::<Vec<_>>()).normalize_or_zero();
    if n.dot(toward) >= 0.0 {
        return (corners, n);
    }
    corners[1..].reverse();
    (corners, -n)
}

/// A flat piece of the shell.
pub type Piece = (Dress, Vec<Vertex>);

/// The rim (LINES 0 to 1) or the reveal (1 to 2), between line `k` and the next: the pieces over and under the windows, at the front and at the
/// side, and the one behind the side window.
fn frame(k: usize, dress: Dress) -> Vec<Piece> {
    /// Where across its picture (u) the rim has its outer edge and its lip, and how many times a metre the picture is on it along it. On
    /// the wreck's rims, 0.72 m wide, 0.45 of the picture is across them.
    const RIM: (f32, f32, f32) = (0.7, 1.08, 0.6);
    /// Where the lip is in the reveal's picture (v), how much of that goes by in a metre behind it, and about how long (m) a piece of the
    /// reveal is: each has the middle of the picture, up to 0.35 either side of it, as its sides are drawn round.
    const REVEAL: (f32, f32, f32, f32) = (0.99, 0.67, 2.0, 0.35);
    let (a, b) = (&LINES[k], &LINES[k + 1]);
    let mut strips = vec![];
    for (over, from, to) in [(1.0, a.top, b.top), (-1.0, a.foot, b.foot)] {
        // (each with the way it faces: outward, the rim away from the windows and the reveal toward their middle; and the axis it lies along)
        let away = if dress == Dress::Rim { over } else { -over };
        strips.push(([a.middle(from), a.corner(from), b.corner(to), b.middle(to)], Vec3::new(0.0, away, -0.3), Vec3::X));
        strips.push(([a.corner(from), a.end(from), b.end(to), b.corner(to)], Vec3::new(0.3, away, 0.0), Vec3::Z));
    }
    strips.push(([a.end(a.top), a.end(a.foot), b.end(b.foot), b.end(b.top)], if dress == Dress::Rim { Vec3::new(1.0, 0.0, 1.0) } else { Vec3::NEG_Z }, Vec3::Y));
    let mut out = vec![];
    for (strip, toward, along) in strips {
        let mut add = |corners: [(Vec3, Vec2); 4]| {
            let (corners, n) = wound(corners.to_vec(), |c| c.0, toward);
            out.push((dress, corners.into_iter().map(|(at, uv)| Vertex { at, normal: n, uv }).collect()));
        };
        if dress == Dress::Rim {
            let (edge, lip, scale) = RIM;
            let uv = [edge, edge, lip, lip];
            add(std::array::from_fn(|i| (strip[i], Vec2::new(uv[i], -strip[i].dot(along) * scale))));
            continue;
        }
        let ((lip, scale, piece, wide), long) = (REVEAL, strip[0].distance(strip[1]));
        let count = (long / piece).round().max(1.0);
        let (u, v) = (wide * (long / count / piece).min(1.0), lip - scale * strip[1].distance(strip[2]).min(strip[0].distance(strip[3])));
        for i in 0..count as usize {
            let [from, to] = [i, i + 1].map(|i| i as f32 / count);
            let at = |k: usize, l: usize, t: f32| strip[k].lerp(strip[l], t);
            add([(at(0, 1, from), Vec2::new(0.5 - u, lip)), (at(0, 1, to), Vec2::new(0.5 + u, lip)), (at(3, 2, to), Vec2::new(0.5 + u, v)), (at(3, 2, from), Vec2::new(0.5 - u, v))]);
        }
    }
    out
}

/// Its plates: the roof, the wall under the windows with the rim's underside before it, the sides under the rim, the belly, what is left at
/// the joint between its square outline and the front hull's, the ridges on the roof, and a block behind each pair of guns, which are open
/// behind.
fn plates() -> Vec<(Vec<Vec3>, Vec3)> {
    /// A ridge: how far from the middle (x), from where to where (z) it goes, half its width at both ends, and its crest: how far in from both
    /// ends, and how high over the roof (m).
    const RIDGE: (f32, [f32; 2], [f32; 2], [(f32, f32); 2]) = (1.25, [-10.15, -7.15], [0.46, 0.25], [(0.4, 0.33), (0.28, 0.18)]);
    /// The block behind the guns: from corner to corner.
    const BLOCK: (Vec3, Vec3) = (Vec3::new(1.98, -2.98, CHIN - 0.32), Vec3::new(2.86, -2.02, CHIN));
    let at = Vec3::new;
    let foot = LINES[0].foot;
    let [roof, top, bottom, belly] = OUTLINE;
    let mut out = vec![
        (vec![at(0.0, ROOF, FRONT), at(HALF, ROOF, FRONT), at(HALF, ROOF, JOINT), at(0.0, ROOF, JOINT)], Vec3::Y),
        (vec![at(0.0, foot, FRONT), at(HALF, foot, FRONT), at(HALF, foot, CHIN), at(0.0, foot, CHIN)], Vec3::NEG_Y),
        (vec![at(0.0, BELLY, CHIN), at(HALF, BELLY, CHIN), at(HALF, foot, CHIN), at(0.0, foot, CHIN)], Vec3::NEG_Z),
        (vec![at(HALF, BELLY, CHIN), at(HALF, BELLY, JOINT), at(HALF, foot, JOINT), at(HALF, foot, CHIN)], Vec3::X),
        (vec![at(0.0, BELLY, CHIN), at(HALF, BELLY, CHIN), at(HALF, BELLY, JOINT), at(0.0, BELLY, JOINT)], Vec3::NEG_Y),
        (vec![at(0.0, roof.y, JOINT), roof.extend(JOINT), at(roof.x, ROOF, JOINT), at(0.0, ROOF, JOINT)], Vec3::Z),
        (vec![roof.extend(JOINT), top.extend(JOINT), at(HALF, ROOF, JOINT), at(roof.x, ROOF, JOINT)], Vec3::Z),
        (vec![bottom.extend(JOINT), at(HALF, BELLY, JOINT), belly.extend(JOINT)], Vec3::Z),
    ];
    let (x, ends, half, crest) = RIDGE;
    let side = |k: usize, s: f32| at(x + s * half[k], ROOF - 0.01, ends[k]);
    let top = [at(x, ROOF + crest[0].1, ends[0] + crest[0].0), at(x, ROOF + crest[1].1, ends[1] - crest[1].0)];
    for s in [1.0, -1.0] {
        out.push((vec![side(0, s), top[0], top[1], side(1, s)], at(s, 1.0, 0.0)));
    }
    out.push((vec![side(0, -1.0), side(0, 1.0), top[0]], at(0.0, 1.0, -1.0)));
    out.push((vec![side(1, -1.0), side(1, 1.0), top[1]], at(0.0, 1.0, 1.0)));
    let (lo, hi) = BLOCK;
    for (x, toward) in [(lo.x, Vec3::NEG_X), (hi.x, Vec3::X)] {
        out.push((vec![at(x, lo.y, lo.z), at(x, hi.y, lo.z), at(x, hi.y, hi.z), at(x, lo.y, hi.z)], toward));
    }
    for (y, toward) in [(lo.y, Vec3::NEG_Y), (hi.y, Vec3::Y)] {
        out.push((vec![at(lo.x, y, lo.z), at(hi.x, y, lo.z), at(hi.x, y, hi.z), at(lo.x, y, hi.z)], toward));
    }
    out.push((vec![at(lo.x, lo.y, lo.z), at(hi.x, lo.y, lo.z), at(hi.x, hi.y, lo.z), at(lo.x, hi.y, lo.z)], Vec3::NEG_Z));
    out
}

/// The whole shell on the right side but for its glass.
pub fn shell() -> Vec<Piece> {
    let plate = |(corners, toward): (Vec<Vec3>, Vec3)| {
        let (corners, n) = wound(corners, |c| *c, toward);
        (Dress::Plates, corners.into_iter().map(|at| plated(at, n)).collect())
    };
    plates().into_iter().map(plate).chain(frame(0, Dress::Rim)).chain(frame(1, Dress::Reveal)).collect()
}

/// The panes on the right side: half of the front window, and the side one, which meet at the corner.
pub fn panes() -> [[Vec3; 4]; 2] {
    let ((x, front, rear, (low, high)), at) = (BAND, Vec3::new);
    [[at(0.0, low, front), at(x, low, front), at(x, high, front), at(0.0, high, front)], [at(x, low, front), at(x, low, rear), at(x, high, rear), at(x, high, front)]]
}
