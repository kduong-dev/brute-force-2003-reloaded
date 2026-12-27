//! The arms that hold the Phoenix's side pods (#982, `super`), completed. The wreck's arm is a shell with one open rim: its top, its ribbed
//! rear side and the rear third of its underside are there; its front side, the rest of its underside and, from its bend on to the hull, all
//! but a strip along its rear are not, and it ends short of the pod. Its end there still has the whole outline. So what is missing is that
//! outline carried on: along the arm to the bend, on to the hull, and into the pod's wall. Nothing is made up but the front side's face, which
//! repeats the rear one's ribs, and each picture goes on where the wreck's own strip ends. One arm a side, at the full width it has at the
//! pod: the product owner's choice of the drafts ("A2" of #982's gaps).
//!
//! All of it is on the right side of the ship; the left side is its mirror image (`super::hull`). The ship's frame: x to the right, y up, z
//! to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::dress::{plate, Dress, Lay, Plate};
use super::hull::Piece;

/// Where to look for the wreck's own corners round the arm at its bend: how far out (x), and their heights and places along the ship (y, z),
/// from the rear edge of its top forward over that, down its front, back under it and up its ribbed rear side. The fifth, at the foot of its
/// front, isn't there (`Arm::of` finds where it was).
pub(super) const BEND: (f32, [(f32, f32); 9]) = (3.9, [(-0.3, -0.7), (-0.3, -1.4), (-0.3, -2.2), (-0.3, -3.0), (-1.4, -3.0), (-1.9, -1.4), (-1.9, -0.7), (-1.4, -0.5), (-0.7, -0.5)]);
/// The same at its end, 0.3 m before the pod's wall, where all nine are.
pub(super) const END: (f32, [(f32, f32); 9]) = (6.1, [(1.0, -1.5), (1.0, -2.2), (1.0, -3.1), (1.0, -4.1), (0.3, -4.1), (0.1, -2.2), (0.1, -1.5), (0.3, -1.3), (0.8, -1.3)]);
/// And where what there is of it ends inside the hull: the strip of its top along the rear (its rear edge and its front one), and the
/// ribs' upper edge.
pub(super) const ROOT: [(f32, f32, f32); 3] = [(2.2, -0.6, -0.7), (2.2, -0.6, -1.3), (2.2, -0.9, -0.5)];

/// How far it goes (x): 5 cm into the front hull's side, with its top 4 cm into the slanted edge over that, and into the groove between the
/// ribs of the pod's wall.
const HULL: (f32, f32) = (2.9, 2.73);
const POD: f32 = 6.475;

/// The strips between the corners round it that aren't like the rest: its front side, the front of its underside, and its ribbed rear side.
/// The one number `i` is from corner `i` to the next.
const FRONT: usize = 3;
const UNDER: usize = 4;
const RIBS: usize = 7;
/// The way each strip faces, about.
const OUT: [Vec3; 9] = [Vec3::Y, Vec3::Y, Vec3::Y, Vec3::NEG_Z, Vec3::NEG_Y, Vec3::NEG_Y, Vec3::new(0.0, -0.4, 1.0), Vec3::Z, Vec3::new(0.0, 0.3, 1.0)];

/// The arm between its bend and its end: the corners round it at both, and each strip's picture with the places of its corners on that: at
/// the bend, this one and the next, and at the end.
struct Arm {
    bend: [Vec3; 9],
    end: [Vec3; 9],
    strips: [(Dress, [Vec2; 4]); 9],
}

/// The point at `x` of the line through `a` and `b` (`a` where that goes across the ship).
fn on(a: Vec3, b: Vec3, x: f32) -> Vec3 {
    if (b.x - a.x).abs() < 1e-3 { a } else { a.lerp(b, (x - a.x) / (b.x - a.x)) }
}

/// The point over or under (x, z) in the plane of three others.
fn in_plane([a, b, c]: [Vec3; 3], x: f32, z: f32) -> Vec3 {
    let n = (b - a).cross(c - a);
    let up = if n.y.abs() < 1e-3 { 0.0 } else { (n.x * (x - a.x) + n.z * (z - a.z)) / n.y };
    Vec3::new(x, a.y - up, z)
}

/// The place on a picture of a point on the line from `from` to `to`, past that: the two are at `places` on it, and it goes on at the
/// same rate.
fn carried(places: (Vec2, Vec2), from: Vec3, to: Vec3, at: Vec3) -> Vec2 {
    places.1 + (places.1 - places.0) * to.distance(at) / from.distance(to).max(0.01)
}

impl Arm {
    /// The wreck's arm, with what was lost at its bend.
    fn of(arm: &Piece, materials: &[u32]) -> Arm {
        let corners = |(x, round): (f32, [(f32, f32); 9])| round.map(|(y, z)| arm.nearest(Vec3::new(x, y, z)));
        let (mut bend, end) = (corners(BEND), corners(END));
        // (the underside is flat: its front corner is in the plane of what is left of it, under the top's)
        bend[UNDER] = in_plane([bend[UNDER + 1], end[UNDER + 1], end[UNDER]], bend[FRONT].x, bend[FRONT].z);
        let mut strips = std::array::from_fn(|i| {
            let corners = [bend[i], bend[(i + 1) % 9], end[i], end[(i + 1) % 9]];
            // (a wreck whose arm has other faces has plates there)
            arm.drawn(corners).map_or((Dress::Plates, corners.map(|c| Vec2::new(c.x, c.z - c.y) * 0.3)), |(geoset, places)| (Dress::of(materials[geoset]), places))
        });
        // the front of its underside: the picture of the rear goes on across it
        let (dress, [b0, b1, e0, e1]) = strips[UNDER + 1];
        let across = |places: (Vec2, Vec2), ring: &[Vec3; 9]| carried((places.1, places.0), ring[UNDER + 2], ring[UNDER + 1], ring[UNDER]);
        strips[UNDER] = (dress, [across((b0, b1), &bend), b0, across((e0, e1), &end), e0]);
        Arm { bend, end, strips }
    }

    /// Where the corners `i` and the next are on strip `i`'s picture at two points past the arm's end, on the lines along it, or, `back`, past its
    /// bend.
    fn past(&self, i: usize, [a, b]: [Vec3; 2], back: bool) -> [Vec2; 2] {
        let next = (i + 1) % 9;
        let (_, [b0, b1, e0, e1]) = self.strips[i];
        let ((from, to), places) = if back { ((&self.end, &self.bend), [(e0, b0), (e1, b1)]) } else { ((&self.bend, &self.end), [(b0, e0), (b1, e1)]) };
        [carried(places[0], from[i], to[i], a), carried(places[1], from[next], to[next], b)]
    }

    /// The front side at a place along the arm, between its upper and its lower corner there, `along` m from the bend toward the pod, with the
    /// ribs of the rear side at the end or, `inside` that, at the bend: as high as there, `on` further along their picture.
    fn front(&self, high: Vec3, low: Vec3, along: f32, inside: bool, on: Vec2) -> Cut {
        let ring = if inside { &self.bend } else { &self.end };
        let (_, [b0, b1, e0, e1]) = self.strips[RIBS];
        // (the rear side goes round from below: its second corner is the upper one)
        let places = if inside { [b1, b0] } else { [e1, e0] };
        Cut { high, low, ribs: ring[RIBS].distance(ring[RIBS + 1]), places: places.map(|p| p + on), along }
    }
}

/// The front side cut across at one place along the arm.
struct Cut {
    high: Vec3,
    low: Vec3,
    /// how high its strip of ribs is (m), in the middle between plates as the rear side's is between its two edges
    ribs: f32,
    /// where the upper and the lower edge of that are on its picture
    places: [Vec2; 2],
    /// how far from the bend it is (m)
    along: f32,
}

/// The front side between two places along the arm: the ribs, and the plates over and under them.
fn front(a: &Cut, b: &Cut) -> Vec<Plate> {
    /// How many times a metre the picture of the plates is on them, along the arm and across it, about as on the wreck's own edges beside the
    /// ribs; and where on it the upper and the lower plate begin.
    const SCALE: (Vec2, [f32; 2]) = (Vec2::new(0.35, 0.6), [0.1, 0.5]);
    let edges = |c: &Cut| {
        let share = ((1.0 - c.ribs / c.high.distance(c.low).max(0.01)) / 2.0).max(0.0);
        [c.high, c.high.lerp(c.low, share), c.high.lerp(c.low, 1.0 - share), c.low]
    };
    let (p, q) = (edges(a), edges(b));
    let strip = |k: usize| [p[k], p[k + 1], q[k + 1], q[k]];
    let plates = |k: usize, begins: f32| {
        let at = |c: &Cut, down: f32| Vec2::new(c.along * SCALE.0.x, -begins - down * SCALE.0.y);
        plate(Dress::Plates, Lay::At([at(a, 0.0), at(a, p[k].distance(p[k + 1])), at(b, q[k].distance(q[k + 1])), at(b, 0.0)]), &strip(k), OUT[FRONT])
    };
    [plates(0, SCALE.1[0]), plate(Dress::Ribs, Lay::At([a.places[0], a.places[1], b.places[1], b.places[0]]), &strip(1), OUT[FRONT]), plates(2, SCALE.1[1])].concat()
}

/// What the wreck's arm lacks, and the slit between it and the sharp front edge of the cross wing at the wreck's neck: out of the two pieces
/// and the materials of the wreck's geosets.
pub(super) fn completed(arm: &Piece, neck: &Piece, materials: &[u32]) -> Vec<Plate> {
    let whole = Arm::of(arm, materials);
    let Arm { bend, end, strips } = &whole;
    let mut out = vec![];
    // from the bend to its end
    let length = bend[FRONT].distance(end[FRONT]);
    let (at_bend, at_end) = (whole.front(bend[FRONT], bend[UNDER], 0.0, true, Vec2::ZERO), whole.front(end[FRONT], end[UNDER], length, false, Vec2::ZERO));
    out.extend(front(&at_bend, &at_end));
    let (dress, [b0, b1, e0, e1]) = strips[UNDER];
    out.extend(plate(dress, Lay::At([b0, b1, e1, e0]), &[bend[UNDER], bend[UNDER + 1], end[UNDER + 1], end[UNDER]], OUT[UNDER]));
    // from there into the pod, level as the wreck's own tongue there is
    let there = end.map(|p| p.with_x(POD));
    for i in (0..9).filter(|&i| i != FRONT) {
        let ((dress, [_, _, e0, e1]), next) = (strips[i], (i + 1) % 9);
        let [p0, p1] = whole.past(i, [there[i], there[next]], false);
        out.extend(plate(dress, Lay::At([e0, e1, p1, p0]), &[end[i], end[next], there[next], there[i]], OUT[i]));
    }
    let [rib_bend, rib_end] = [strips[RIBS].1[1], strips[RIBS].1[3]];
    let on_ribs = carried((rib_bend, rib_end), bend[RIBS + 1], end[RIBS + 1], there[RIBS + 1]) - rib_end;
    out.extend(front(&at_end, &whole.front(there[FRONT], there[UNDER], length + end[FRONT].distance(there[FRONT]), false, on_ribs)));
    out.extend(to_the_hull(&whole, arm, &at_bend));
    out.extend(to_the_cross_wing(&whole, arm, neck));
    out
}

/// From the bend to the hull: the strip along the rear of its top that the wreck has goes on forward to the whole width, its ribs go on down
/// to their full height, and its front and its underside close it.
fn to_the_hull(whole: &Arm, arm: &Piece, at_bend: &Cut) -> Vec<Plate> {
    /// How much steeper than the ribs' upper edge its underside goes in to the hull: the arm is 1.5 m high there.
    const STEEPER: f32 = 1.25;
    /// How far down the front hull's side the slanted edge over it ends, 4 cm under that (y): the front side goes on to there.
    const UNDER_THE_EDGE: f32 = -0.74;
    let Arm { bend, end: _, strips } = whole;
    let [_, r2, r9] = ROOT.map(|p| arm.nearest(Vec3::from(p)));
    let (wall, edge) = HULL;
    let mut out = vec![];
    // its underside and the ribs' lower edge: parallel to their upper edge, but steeper
    let (rib, slope) = (bend[RIBS + 1], (r9 - bend[RIBS + 1]) / (r9.x - bend[RIBS + 1].x).min(-0.1));
    let low = |i: usize| Vec3::new(wall, bend[i].y + slope.y * (wall - bend[i].x) * STEEPER, bend[i].z + slope.z * (wall - bend[i].x));
    let [g6, g7, g8] = [UNDER + 1, UNDER + 2, RIBS].map(low);
    // the ribs: the wreck has the half over the line from their inner upper corner to the bend's lower one
    let (_, [ribs_low, ribs_high, ..]) = strips[RIBS];
    let inner = arm.drawn([r9, bend[RIBS], rib]).map_or(ribs_high, |(_, places)| places[0]);
    let d = on(bend[RIBS], r9, wall);
    let d_place = ribs_low.lerp(inner, bend[RIBS].distance(d) / bend[RIBS].distance(r9).max(0.01));
    out.extend(plate(strips[RIBS].0, Lay::At([ribs_low, d_place, Vec2::new(ribs_low.x, d_place.y), Vec2::ZERO]), &[bend[RIBS], d, g8], OUT[RIBS]));
    for (i, corners) in [(UNDER + 1, [g6, g7]), (UNDER + 2, [g7, g8])] {
        let (dress, [b0, b1, ..]) = strips[i];
        let [p0, p1] = whole.past(i, corners, true);
        out.extend(plate(dress, Lay::At([b0, b1, p1, p0]), &[bend[i], bend[i + 1], corners[1], corners[0]], OUT[i]));
    }
    // its top, in the plane of the wreck's strip
    let h2 = on(bend[1], r2, edge);
    let [h3, h4] = [2, 3].map(|i| Vec3::new(edge, h2.y, bend[i].z + h2.z - bend[1].z));
    let (dress, [b0, b1, ..]) = strips[1];
    let [p0, p1] = whole.past(1, [h2, h3], true);
    out.extend(plate(dress, Lay::At([b0, b1, p1, p0]), &[bend[1], bend[2], h3, h2], OUT[1]));
    // (the grating along the front as that along the rear, which goes on in the wreck at another rate than out to the pod)
    let (dress, [b0, b1, ..]) = strips[2];
    let rear = arm.drawn([bend[0], bend[1], r2, arm.nearest(Vec3::from(ROOT[0]))]).map(|(_, places)| places[2] - places[1]);
    let on_it = rear.map_or(Vec2::new(0.0, 1.0), |all| all * bend[1].distance(h2) / bend[1].distance(r2).max(0.01));
    out.extend(plate(dress, Lay::At([b0, b1, b1 + on_it, b0 + on_it]), &[bend[2], bend[3], h4, h3], OUT[2]));
    // its front side, down the hull's side, and the three-cornered end of it under the slanted edge; and the front of its underside
    let top = on(bend[FRONT], h4, wall);
    let g5 = in_plane([bend[UNDER + 1], bend[UNDER], g6], wall, top.z);
    let ribs_on = (inner - ribs_high) * bend[UNDER].distance(g5) / rib.distance(r9).max(0.01);
    let at_hull = whole.front(top, g5, -bend[FRONT].distance(top), true, ribs_on);
    out.extend(front(at_bend, &at_hull));
    out.extend(plate(Dress::Plates, Lay::Flat(0.6), &[top, top.with_y(UNDER_THE_EDGE), h4], OUT[FRONT]));
    let (dress, [b0, b1, ..]) = strips[UNDER];
    let [p0, p1] = whole.past(UNDER, [g5, g6], true);
    out.extend(plate(dress, Lay::At([b0, b1, p1, p0]), &[bend[UNDER], bend[UNDER + 1], g6, g5], OUT[UNDER]));
    out
}

/// The slit between the arm's rear side and the front edge of the cross wing, which is sharp there: the wing's upper side goes on to the arm,
/// 2 cm into it, and so does its underside.
fn to_the_cross_wing(whole: &Arm, arm: &Piece, neck: &Piece) -> Vec<Plate> {
    /// The wing's front edge on the wreck's neck: about where its two ends are.
    const EDGE: [(f32, f32, f32); 2] = [(1.24, -0.5, -0.2), (4.6, -1.4, -0.4)];
    /// At which places along it (x): in the hull's side, at the arm's bend, and where it goes out from under the arm.
    const AT: [f32; 3] = [2.9, 3.94, 4.4];
    /// How far into the arm it goes (m), and how much lower it meets it than the edge is.
    const INTO: f32 = 0.02;
    /// Where the wing's sharp edge ends under the arm's rear side: out there (x) and how high (y).
    const LAST: (f32, f32) = (4.1, -1.285);
    /// The way from its edge to a place on its underside behind that.
    const BEHIND: Vec3 = Vec3::new(0.0, -0.081, 0.2);
    /// How far under the edge the underside meets the arm: at the hull and at the bend.
    const LOWER: [f32; 2] = [0.24, 0.1];
    let ends = EDGE.map(|p| neck.nearest(Vec3::from(p)));
    let [w1, w2, w3] = AT.map(|x| on(ends[0], ends[1], x));
    let (bend, r9) = (whole.bend[RIBS + 1], arm.nearest(Vec3::from(ROOT[2])));
    // (the arm's rear side, at a height of the wing's)
    let side = |x: f32, y: f32| Vec3::new(x, y, if x < bend.x { on(bend, r9, x) } else { on(whole.bend[RIBS], whole.end[RIBS], x) }.z - INTO);
    let [r1, r2] = [w1, w2].map(|w| side(w.x, w.y - INTO));
    let r3 = side(LAST.0, LAST.1);
    let (l1, l2) = (side(w1.x, w1.y - LOWER[0]), side(w2.x, w2.y - LOWER[1]));
    let [u1, u2] = [w1, w2].map(|w| w + BEHIND);
    [([w1, w2, r2, r1], Vec3::Y), ([w2, w3, r3, r2], Vec3::Y), ([l1, l2, u2, u1], Vec3::NEG_Y), ([l2, r3, w3, u2], Vec3::NEG_Y)].into_iter()
        .flat_map(|(corners, toward)| plate(Dress::Plates, Lay::Flat(0.3), &corners, toward)).collect()
}
