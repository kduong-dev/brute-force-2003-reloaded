//! The outside of the restored ship's cockpit (#982, `super`), which the wreck lacks: a square head on the front hull (`super::front`), whose
//! roof, sides and belly go straight on in it. Its front corners are cut off at 45 degrees and its underside rises to the nose. It is made
//! like the boxes of the wreck's engines: a thick dark rim round one band of windows, across the front, over the cut corners and back
//! along both sides; behind its lip a bright reveal goes in to the glass, with a post on each corner of that; the wall under the windows
//! is set back at the front, with the guns on it. It is Reloaded's own, to the design that the product owner chose for it (#982's square
//! cockpit, "A5"); its pictures are the wreck's, laid on as the wreck's own engine boxes have them. What is inside is `super::rooms`.
//!
//! All of it is on the right side of the ship; the left side is its mirror image (`super::hull`). The ship's frame: x to the right, y up, z
//! to the tail (the nose at -z), in metres.

use std::f32::consts::SQRT_2;

use bevy::math::{Vec2, Vec3};

use super::front::{BELLY, HALF, JOINT, ROOF};
use crate::ship_rooms::clip::{area, Vertex};

/// Where the rim's front edge is (z).
const FRONT: f32 = -10.8;
/// How much is cut off the front corners there, along the front as along the side (m).
const CUT: f32 = 1.0;

/// A line round the cockpit as one sees it from above: across the front, over the cut corner and back along the side.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// how far outside the rim's outer edge it is (m): at the front and on the cut, and at the side
    pub out: (f32, f32),
    /// the two heights it is at (y): under the windows and over them, or a wall's foot and its top
    pub high: (f32, f32),
    /// where it ends at the side (z)
    pub rear: f32,
}

/// The rim's outer edge: the hull's own sides and roof. The design's, as all the lines are.
const EDGE: Line = Line { out: (0.0, 0.0), high: (-1.64, ROOF), rear: JOINT };
/// The rim's lip, which stands out before it at the front and on the cut, and is flush with the hull at the side.
const LIP: Line = Line { out: (0.1, 0.0), high: (-1.26, -0.39), rear: -6.92 };
/// The windows' glass, behind the lip.
pub const GLASS: Line = Line { out: (-0.45, -0.45), high: (-1.17, -0.6), rear: -7.12 };
/// The wall under the windows: set back at the front and on the cut, and behind that the hull's own side; from the nose's underside up to the
/// rim.
const CHIN: Line = Line { out: (-0.4, 0.0), high: (-2.5, EDGE.high.0), rear: JOINT };

impl Line {
    /// Its corners on the right side at height `y`: the middle of the front, the cut's two ends, and its rear end.
    pub fn corners(&self, y: f32) -> [Vec3; 4] {
        // (all along the cut x - z is the same)
        let ((ahead, aside), cut) = (self.out, HALF - FRONT - CUT + self.out.0 * SQRT_2);
        let (front, side) = (FRONT - ahead, HALF + aside);
        [(0.0, front), (cut + front, front), (side, side - cut), (side, self.rear)].map(|(x, z)| Vec3::new(x, y, z))
    }
}

/// The ways the three stretches of a line look to outside: the front, the cut, the side.
pub const OUTWARD: [Vec3; 3] = [Vec3::NEG_Z, Vec3::new(1.0, 0.0, -1.0), Vec3::X];

/// The flat pieces between two lines' corners (`Line::corners`), one a stretch: each by its corners, two on `a` and two on `b`.
pub fn strips(a: [Vec3; 4], b: [Vec3; 4]) -> [[Vec3; 4]; 3] {
    std::array::from_fn(|k| [a[k], a[k + 1], b[k + 1], b[k]])
}

/// The posts on the two corners of the glass: half the width of one, along both sides of its corner (m), and from where to where it goes in (as
/// `Line::out`): from behind the lip to the glass on the outside, and on from there in the room nearly to the walls.
pub const POST: (f32, [f32; 3]) = (0.13, [-0.12, GLASS.out.0, -0.49]);

/// What the post on corner `k` of a line (`Line::corners`: 1 or 2) has at height `y`, `out` from the rim's edge: its end on the one side of the
/// corner, the corner, and its end on the other.
pub fn post(k: usize, out: f32, y: f32) -> [Vec3; 3] {
    let c = Line { out: (out, out), ..GLASS }.corners(y);
    [c[k] + (c[k - 1] - c[k]).normalize() * POST.0, c[k], c[k] + (c[k + 1] - c[k]).normalize() * POST.0]
}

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
    // (level along the plate, toward the tail, or across the ship to the right)
    let level = Vec3::new(-n.z, 0.0, n.x).normalize_or_zero();
    let along = at.dot(level) * if level.z < -0.01 || level.z < 0.01 && level.x < 0.0 { -1.0 } else { 1.0 };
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

/// A piece in one of the pictures of the rim and what is in it: its corners with their places on that, and a direction it leans to.
fn piece(dress: Dress, corners: [(Vec3, Vec2); 4], toward: Vec3) -> Piece {
    let (corners, n) = wound(corners.to_vec(), |c| c.0, toward);
    (dress, corners.into_iter().map(|(at, uv)| Vertex { at, normal: n, uv }).collect())
}

/// How many times a metre the rim's picture is on it along it, and on a post up it.
pub const RIM_SCALE: f32 = 0.6;

/// The rim (from EDGE to LIP) or the reveal (from LIP to GLASS), from the line `a` to the line `b`: the pieces over and under the windows, at
/// the front, on the cut and at the side, and the one behind the side window.
fn frame(a: &Line, b: &Line, dress: Dress) -> Vec<Piece> {
    /// Where across its picture (u) the rim's outer edge is, and how much of the picture lies across a metre of it. On the wreck's rims, 0.72 m
    /// wide, 0.45 of the picture is across them; these are narrower.
    const RIM: (f32, f32) = (0.7, 0.75);
    /// Where the lip and the glass are in the reveal's picture (v), about how long (m) a piece of the reveal is, and how far to both sides of the
    /// picture's middle one of that length goes: each has the middle of it, as the picture's sides are drawn round.
    const REVEAL: ((f32, f32), f32, f32) = ((0.99, 0.62), 2.0, 0.35);
    // (each with the way it faces: the rim to outside, the reveal toward the middle of the windows)
    let mut all = vec![];
    for (over, from, to) in [(1.0, a.high.1, b.high.1), (-1.0, a.high.0, b.high.0)] {
        let round = strips(a.corners(from), b.corners(to)).into_iter().zip(OUTWARD);
        all.extend(round.map(|(strip, out)| (strip, if dress == Dress::Rim { out } else { Vec3::NEG_Y * over })));
    }
    let end = |line: &Line, y: f32| line.corners(y)[3];
    all.push(([end(a, a.high.1), end(a, a.high.0), end(b, b.high.0), end(b, b.high.1)], if dress == Dress::Rim { Vec3::X } else { Vec3::NEG_Z }));
    all.into_iter().flat_map(|(strip, toward)| {
        let [from, to, ..] = strip;
        if dress == Dress::Rim {
            let way = (to - from).normalize();
            let wide = (strip[3] - from).reject_from_normalized(way).length();
            let u = [RIM.0, RIM.0, RIM.0 + RIM.1 * wide, RIM.0 + RIM.1 * wide];
            return vec![piece(dress, std::array::from_fn(|i| (strip[i], Vec2::new(u[i], -(strip[i] - from).dot(way) * RIM_SCALE))), toward)];
        }
        let ((lip, glass), long, wide) = REVEAL;
        let count = (from.distance(to) / long).round().max(1.0);
        let u = wide * (from.distance(to) / count / long).min(1.0);
        (0..count as usize).map(|i| {
            let [t0, t1] = [i, i + 1].map(|i| i as f32 / count);
            let (outer, inner) = (|t: f32| from.lerp(to, t), |t: f32| strip[3].lerp(strip[2], t));
            piece(dress, [(outer(t0), Vec2::new(0.5 - u, lip)), (outer(t1), Vec2::new(0.5 + u, lip)), (inner(t1), Vec2::new(0.5 + u, glass)), (inner(t0), Vec2::new(0.5 - u, glass))], toward)
        }).collect()
    }).collect()
}

/// The posts' outer parts, in the rim's picture: from behind the lip to the glass, their ends 3 cm into the reveal over and under them.
fn posts() -> Vec<Piece> {
    /// Where the two sides of a face of theirs are across the picture (u).
    const ACROSS: [f32; 2] = [0.8, 1.1];
    let [outer, glass, _] = POST.1;
    // (how high the reveal is there: it slopes from the lip to the glass)
    let high = |out: f32| { let t = out / GLASS.out.1; let at = |lip: f32, glass: f32| lip + (glass - lip) * t; [at(LIP.high.0, GLASS.high.0) - 0.03, at(LIP.high.1, GLASS.high.1) + 0.03] };
    let mut all = vec![];
    for k in [1, 2] {
        let [[low, top], [low_in, top_in]] = [outer, glass].map(|out| high(out).map(|y| post(k, out, y)));
        let mut face = |foot: [Vec3; 2], top: [Vec3; 2], toward: Vec3| {
            let at = |p: Vec3, u: f32| (p, Vec2::new(u, -p.y * RIM_SCALE));
            all.push(piece(Dress::Rim, [at(foot[0], ACROSS[0]), at(foot[1], ACROSS[1]), at(top[1], ACROSS[1]), at(top[0], ACROSS[0])], toward));
        };
        for i in 0..2 {
            face([low[i], low[i + 1]], [top[i], top[i + 1]], OUTWARD[k - 1 + i]);
        }
        for i in [0, 2] {
            face([low[i], low_in[i]], [top[i], top_in[i]], low[i] - low[1]);
        }
    }
    all
}

/// Its plates: the roof, the wall under the windows with the rim's underside before it, the belly and the slope from that up to the nose, a block
/// behind each pair of guns, and one over the nose leg, which stands under the slope.
fn plates() -> Vec<(Vec<Vec3>, Vec3)> {
    /// Where the underside begins to rise (z).
    const RISE: f32 = -7.3;
    /// The block behind the guns: between which places across (x), its front (z), and between which heights (y) it is. It goes 3 cm into the wall.
    const MOUNT: ((f32, f32), f32, (f32, f32)) = ((1.98, 2.86), -10.62, (-2.98, -2.02));
    /// The one over the nose leg: half its width, its front and its rear (z), and between which heights (y) it is.
    const HOUSING: (f32, (f32, f32), (f32, f32)) = (0.38, (-9.75, -8.88), (-3.22, -2.52));
    let at = Vec3::new;
    let ((nose, foot), front) = (CHIN.high, CHIN.corners(0.0)[0].z);
    let slope = |p: Vec3| p.with_y(BELLY + (nose - BELLY) * (RISE - p.z) / (RISE - front));
    let (roof, edge, wall, [middle, corner, side, _]) = (EDGE.corners(ROOF), EDGE.corners(foot), CHIN.corners(foot), CHIN.corners(0.0).map(slope));
    let [rise, rear] = [RISE, JOINT].map(|z| at(HALF, BELLY, z));
    let mut out = vec![
        ([&roof[..], &[roof[3].with_x(0.0)]].concat(), Vec3::Y),
        (vec![middle, corner, wall[1], wall[0]], OUTWARD[0]),
        (vec![corner, side, wall[2], wall[1]], OUTWARD[1]),
        (vec![side, rise, rear, wall[3], wall[2]], OUTWARD[2]),
        (vec![rise.with_x(0.0), rise, rear, rear.with_x(0.0)], Vec3::NEG_Y),
        (vec![middle, corner, side, rise, rise.with_x(0.0)], Vec3::NEG_Y),
    ];
    out.extend(strips(edge, wall).into_iter().take(2).map(|s| (s.to_vec(), Vec3::NEG_Y)));
    // (the blocks, by their corners seen from above; a side in the ship's middle is none)
    let mut block = |plan: [(f32, f32); 4], (low, high): (f32, f32)| {
        let [foot, top] = [low, high].map(|y| plan.map(|(x, z)| at(x, y, z)));
        let middle = foot.iter().sum::<Vec3>() / 4.0;
        for (i, j) in (0..4).map(|i| (i, (i + 1) % 4)).filter(|&(i, j)| foot[i].x + foot[j].x > 0.0) {
            out.push((vec![foot[i], foot[j], top[j], top[i]], (foot[i] + foot[j]) / 2.0 - middle));
        }
        out.extend([(foot.to_vec(), Vec3::NEG_Y), (top.to_vec(), Vec3::Y)]);
    };
    let ((x0, x1), z, high) = MOUNT;
    let into = |x: f32| x - (corner.x - corner.z) + 0.03;
    block([(x0, z), (x1, z), (x1, into(x1)), (x0, into(x0))], high);
    let (half, (z0, z1), high) = HOUSING;
    block([(0.0, z0), (half, z0), (half, z1), (0.0, z1)], high);
    out
}

/// The whole shell on the right side but for its glass.
pub fn shell() -> Vec<Piece> {
    let plate = |(corners, toward): (Vec<Vec3>, Vec3)| {
        let (corners, n) = wound(corners, |c| *c, toward);
        (Dress::Plates, corners.into_iter().map(|at| plated(at, n)).collect())
    };
    plates().into_iter().map(plate).chain(frame(&EDGE, &LIP, Dress::Rim)).chain(frame(&LIP, &GLASS, Dress::Reveal)).chain(posts()).collect()
}

/// The panes on the right side: half of the front window, the one on the cut and the side one, which meet at the posts.
pub fn panes() -> [[Vec3; 4]; 3] {
    let (low, high) = GLASS.high;
    strips(GLASS.corners(low), GLASS.corners(high))
}
