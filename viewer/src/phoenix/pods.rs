//! The Phoenix's rocket pods (#982, `super`): one on a short pylon under each side pod's arm, with four tubes in it and the nose of a
//! rocket in each. The product owner's choice of the drafts (the pods' place 2). Of our own plates in the wreck's pictures; the rockets are
//! the game's, off the missile rack that stands about on e34 and four other levels, from the player's own files. They don't fire yet.
//!
//! All of it is on the right side of the ship; the left side is its mirror image (`super::hull`). The ship's frame: x to the right, y up, z
//! to the tail (the nose at -z), in metres.

use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};

use super::dress::{octagon, plate, Dress, Lay, Plate};
use crate::bf::character::Geoset;
use crate::bf::props::{Thing, Want};
use crate::ship_rooms::clip::{within, Half, Vertex};
use crate::ship_rooms::triangles;

/// The mesh of the game's missile rack (its archetype is h_fbdcd828), four missiles on a stand, and the levels that have it; e34 is read for
/// the furniture too.
pub const RACK: Want = Want { thing: Thing::Mesh(0xFAB9_B8A0), from: &["e34", "e16", "m01_a", "e23", "sdm_e34"] };
/// The materials of a missile's two pictures on that: its body with its nose, and the end of its nozzle.
pub(super) const MISSILE: [u32; 2] = [0xF4EC_5BB6, 0x0D78_7738];
/// One of its missiles, which lie along the rack's x, their noses toward +x: what is no farther from its middle (y, z) than the radius is of
/// that missile and none other's. Its nose begins at the third number (x); to its tip it is 1.6 m.
pub(super) const ONE: (Vec2, f32, f32) = (Vec2::new(2.238, -0.835), 0.3, 1.214);

/// A pod's middle: how far out (x) and how high (y).
const MIDDLE: Vec2 = Vec2::new(4.72, -1.76);
/// From its mouth to its rear (z): the mouth, where the frame round that ends, and the band behind it; where it begins to grow narrower, and
/// its rear end.
pub(super) const LONG: [f32; 5] = [-4.70, -4.64, -4.44, -2.35, -1.95];
/// Half its width and what is cut off its edges (m), and the same at its rear end.
const WIDE: [(f32, f32); 2] = [(0.363, 0.099), (0.310, 0.079)];
/// A tube: how far its middle is from the pod's, to both sides and up and down, half its width, and how deep it is to be seen into (m).
const TUBE: (f32, f32, f32) = (0.155, 0.132, 0.211);
/// How large a missile is made (its nose 0.84 m long, its body as wide as the tube), and how far inside the tube's mouth its nose begins.
const SCALE: f32 = 0.528;
const INSIDE: f32 = 0.066;
/// The end of a rocket's nozzle in the pod's rear: how far from the pod's middle, to both sides and up and down, and how large it is made.
const NOZZLE: (f32, f32) = (0.133, 0.86);

/// The pod's section, at its mouth or at its rear end, at `z`.
fn section((half, cut): (f32, f32), z: f32) -> [Vec3; 8] {
    octagon(Vec2::splat(-half), Vec2::splat(half), cut).map(|p| (MIDDLE + p).extend(z))
}

/// The pod, its pylon and its empty tubes.
pub(super) fn pod() -> Vec<Plate> {
    /// The picture of the bright frame where it is plain: along its lower edge (v), and how much of it is along a plate.
    const PLAIN: (f32, f32) = (0.965, 0.4);
    /// How long a stretch of stripes one picture is (m).
    const STRIPES: f32 = 0.3;
    /// The pylon: half as thick as this, from where to where (z) it stands on the pod, and at its head, which is let 4 cm into the arm.
    const PYLON: (f32, [f32; 2], [f32; 2]) = (0.085, [-3.65, -2.55], [-3.20, -1.75]);
    let ([mouth, frame, band, narrows, rear], c) = (LONG, MIDDLE.extend(-3.1));
    let mut all = vec![];
    let mut side = |dress: Dress, lay: Lay, corners: [Vec3; 4]| {
        let out = corners.iter().sum::<Vec3>() / 4.0 - c;
        all.extend(plate(dress, lay, &corners, out.with_z(0.0)));
    };
    let (mut round, at) = (0.0, |z: f32| section(WIDE[0], z));
    for i in 0..8 {
        let next = (i + 1) % 8;
        let strip = |a: [Vec3; 8], b: [Vec3; 8]| [a[i], a[next], b[next], b[i]];
        // the frame round the mouth, the band of stripes, the sides (a framed panel on the wide ones, open toward the mouth), and the end
        side(Dress::Reveal, Lay::Flat(0.02), strip(at(mouth), at(frame)));
        let long = at(mouth)[i].distance(at(mouth)[next]);
        let (u0, u1, v) = (round / STRIPES, (round + long) / STRIPES, (band - frame) / STRIPES);
        side(Dress::Stripes, Lay::At([Vec2::new(u0, 0.0), Vec2::new(u1, 0.0), Vec2::new(u1, -v), Vec2::new(u0, -v)]), strip(at(frame), at(band)));
        round += long;
        let panel = Lay::At([(0.04, 0.02), (0.96, 0.02), (0.96, 0.98), (0.04, 0.98)].map(Vec2::from));
        let wide = long > 2.0 * WIDE[0].1;
        side(if wide { Dress::Reveal } else { Dress::Plates }, if wide { panel } else { Lay::Flat(0.45) }, strip(at(band), at(narrows)));
        side(Dress::Plates, Lay::Flat(0.45), strip(at(narrows), section(WIDE[1], rear)));
    }
    // its rear end, and the plate round the tubes' mouths: the bars between them, and from their square out to its edges
    let end = section(WIDE[1], rear);
    all.extend(plate(Dress::Pipes, Lay::Flat(1.2), &end, Vec3::Z));
    let plain = |all: &mut Vec<Plate>, corners: &[Vec3]| {
        let places = std::array::from_fn(|i| Vec2::new(0.3 + PLAIN.1 * i as f32 / corners.len() as f32, PLAIN.0));
        all.extend(plate(Dress::Reveal, Lay::At(places), corners, Vec3::NEG_Z));
    };
    let (step, half, deep) = TUBE;
    let (inner, outer) = (step - half, step + half);
    let on = |x: f32, y: f32| (MIDDLE + Vec2::new(x, y)).extend(mouth);
    let bar = |x: [f32; 2], y: [f32; 2]| [on(x[0], y[0]), on(x[1], y[0]), on(x[1], y[1]), on(x[0], y[1])];
    plain(&mut all, &bar([-inner, inner], [-outer, outer]));
    plain(&mut all, &bar([-outer, -inner], [-inner, inner]));
    plain(&mut all, &bar([inner, outer], [-inner, inner]));
    let edge = at(mouth);
    let near = |p: Vec3| on(outer.copysign(p.x - MIDDLE.x), outer.copysign(p.y - MIDDLE.y));
    for (p, q) in (0..8).map(|i| (edge[i], edge[(i + 1) % 8])) {
        plain(&mut all, &[p, q, near(q), near(p)]);
    }
    // the tubes: four walls, seen from within, and a bottom
    for tube in tubes() {
        let ring = |z: f32| [(-half, -half), (half, -half), (half, half), (-half, half)].map(|(x, y)| (tube + Vec2::new(x, y)).extend(z));
        let (front, back) = (ring(mouth), ring(mouth + deep));
        for i in 0..4 {
            let wall = [front[i], front[(i + 1) % 4], back[(i + 1) % 4], back[i]];
            let toward = tube.extend(0.0) - (wall.iter().sum::<Vec3>() / 4.0).with_z(0.0);
            all.extend(plate(Dress::Pipes, Lay::Flat(1.6), &wall, toward));
        }
        all.extend(plate(Dress::Pipes, Lay::Flat(1.6), &back, Vec3::NEG_Z));
    }
    // the pylon, up to the arm's underside
    let (thick, foot, head) = PYLON;
    let under = |x: f32, z: f32| -1.03 + 0.88 * (x - 4.75) - 0.13 * (z + 2.3);
    let plan = |z: [f32; 2]| [(-thick, z[0]), (thick, z[0]), (thick, z[1]), (-thick, z[1])].map(|(x, z)| (MIDDLE.x + x, z));
    let (low, high) = (plan(foot).map(|(x, z)| Vec3::new(x, MIDDLE.y + WIDE[0].0 - 0.01, z)), plan(head).map(|(x, z)| Vec3::new(x, under(x, z), z)));
    for (i, out) in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X].into_iter().enumerate() {
        let next = (i + 1) % 4;
        all.extend(plate(Dress::Plates, Lay::Flat(0.45), &[low[i], low[next], high[next], high[i]], out));
    }
    all
}

/// The middles of its four tubes (x, y).
pub(super) fn tubes() -> [Vec2; 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| MIDDLE + Vec2::new(x, y) * TUBE.0)
}

/// The rockets in its tubes, out of the rack's mesh: what is to be seen of each, its nose and its body as far as the tube is open, and the end
/// of its nozzle in the pod's rear. Each flat piece with its geoset.
pub(super) fn rockets(rack: &[Geoset]) -> Vec<(usize, Vec<Vertex>)> {
    let (middle, radius, nose) = ONE;
    // (the missile's own way to the ship's: its nose ahead, an eighth of a turn about itself, as its section stands on a corner there)
    let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4) * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let one = |of: u32| triangles(rack).into_iter().filter(|t| rack[t.geoset].material == of && t.corners.iter().all(|c| c.at.yz().distance(middle) < radius)).collect::<Vec<_>>();
    let mut all = vec![];
    let place = |c: &Vertex, from: f32, scale: f32, to: Vec3| Vertex { at: to + turn * (c.at - Vec3::new(from, middle.x, middle.y)) * scale, normal: turn * c.normal, uv: c.uv };
    // (what of it is behind the tube's bottom isn't there)
    let seen = Half { n: Vec3::NEG_X, d: (TUBE.2 - INSIDE) / SCALE - nose };
    for t in one(MISSILE[0]) {
        let shape = within(&t.corners, &[seen]);
        if shape.len() > 2 {
            all.extend(tubes().map(|tube| (t.geoset, shape.iter().map(|c| place(c, nose, SCALE, tube.extend(LONG[0] + INSIDE))).collect())));
        }
    }
    let end = one(MISSILE[1]);
    let from = end.first().map_or(0.0, |t| t.corners[0].at.x);
    for t in end {
        for tube in tubes() {
            let at = (MIDDLE + (tube - MIDDLE) / TUBE.0 * NOZZLE.0).extend(LONG[4] + 0.012);
            all.push((t.geoset, t.corners.iter().map(|c| place(c, from, NOZZLE.1, at)).collect()));
        }
    }
    all
}
