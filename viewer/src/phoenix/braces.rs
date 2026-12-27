//! What holds the Phoenix's pieces together (#982, `super`): the wreck's lie apart, its engines and its side pods hang in the air beside it,
//! and one looks through between them. Every gap is braced or closed here with plates of our own in the wreck's pictures: the product owner's
//! choice of the drafts ("A, braced", without its second brace; the side pods' arms are `super::arm`). Where a plate meets a corner of the
//! wreck's or of the front hull it is given that; the rest is the draft's numbers, places inside the pieces that a brace goes into.
//!
//! All of it is on the right side of the ship; the left side is its mirror image (`super::hull`). The ship's frame: x to the right, y up, z
//! to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::dress::{octagon, plate, skin, Dress, Lay, Plate};

/// The corners of the wreck's pieces, and of the side pod's front, that the plates here meet.
pub(super) struct Meets {
    /// the front edge of the side pod's four walls, and the rear edge of the front that stands 15 cm before it (`super::hull::INTAKE`): the
    /// upper corner at the hull's side, the outer upper one, the outer lower one, and the one under the first
    pub pod: [Vec3; 4],
    pub front: [Vec3; 4],
    /// the edge of the winglet's skin toward the side pod, from its rear to its front: over the winglet and under it
    pub winglet: [[Vec3; 4]; 2],
    /// the body's front beside the front hull: the upper and the lower corner of its flank, and the front corner of the plate over its keel
    pub flank: [Vec3; 3],
}

/// All of them.
pub(super) fn braces(meets: &Meets) -> Vec<Plate> {
    [collar(meets), notch(meets), joint(meets), beams(), armour(), mount()].concat()
}

/// The side pod's walls go on to the front that stands before them.
fn collar(meets: &Meets) -> Vec<Plate> {
    skin(&[meets.pod, meets.front], |_, _, _| Some((Dress::Plates, Lay::Boxes)))
}

/// The notch behind the front hull, under the cross wing, where one looked in between that and the body: the hull's side goes on to the
/// body's flank, a floor closes it from below, and a plate the three-cornered hole beside the front of the keel.
fn notch(meets: &Meets) -> Vec<Plate> {
    /// Where it begins at the front hull's rear edge, 4 cm inside its side: its upper and its lower corner.
    const HULL: [Vec3; 2] = [Vec3::new(2.91, -0.95, -0.03), Vec3::new(2.91, -2.35, -0.16)];
    /// The floor's inner edge, from the front hull to the body: between the hold's outside (`super::hull::tube`, 1.64 m from the middle there)
    /// and the wall of the way into it (1.5), so that it is seen from neither side of those.
    const FLOOR: [Vec3; 2] = [Vec3::new(1.57, -2.35, -0.16), Vec3::new(1.57, -1.80, 0.56)];
    let ([upper, lower], [front, back], [high, low, keel]) = (HULL, FLOOR, meets.flank);
    [([upper, lower, low], Lay::Flat(0.3), Vec3::X), ([upper, low, high], Lay::Flat(0.3), Vec3::X), ([lower, front, back], Lay::Deck(0.21), Vec3::NEG_Y),
     ([lower, back, low], Lay::Deck(0.21), Vec3::NEG_Y), ([high, low, keel], Lay::Flat(0.3), Vec3::new(1.0, 0.0, -0.5))].into_iter()
        .flat_map(|(corners, lay, toward)| plate(Dress::Plates, lay, &corners, toward)).collect()
}

/// The winglet at the side pod's outer side hangs on two tongues, with daylight before, between and behind them: a joint all along it, a
/// flange on the pod's wall and from that a dark cuff out to the winglet's skin.
fn joint(meets: &Meets) -> Vec<Plate> {
    /// The flange: from inside the pod's wall outward (x), and its corners there from the rear to the front (z) and from its lower to its
    /// upper edge (y).
    const FLANGE: ([f32; 2], [f32; 4], [f32; 2]) = ([9.97, 10.09], [0.56, -0.8, -4.6, -6.97], [0.64, 1.47]);
    /// The cuff's lip, 6 cm out over the edge of the winglet's skin and so far proud of that, and its inner edge farther out, under the skin:
    /// how far out and how far proud each is (m), and where its rear and its front end are (z).
    const LIP: [(f32, f32, [f32; 2]); 2] = [(0.06, 0.055, [0.47, -6.77]), (0.12, -0.03, [0.34, -6.62])];
    /// The places on the picture of the engine boxes' rims (u) of the cuff's two edges, and how many times a metre it repeats along them.
    const CUFF: ([f32; 2], f32) = ([0.55, 0.97], 0.6);
    // (rings along the ship: over the winglet from its rear to its front, and back under it)
    let round = |over: [Vec3; 4], under: [Vec3; 4]| -> [Vec3; 8] { std::array::from_fn(|i| if i < 4 { over[i] } else { under[7 - i] }) };
    let (out, z, [low, high]) = FLANGE;
    let flange = out.map(|x| round(z.map(|z| Vec3::new(x, high, z)), z.map(|z| Vec3::new(x, low, z))));
    let lip = LIP.map(|(out, proud, [rear, front])| {
        let edge = |line: [Vec3; 4], up: f32| std::array::from_fn(|i| { let p = line[i] + Vec3::new(out, up, 0.0); match i { 0 => p.with_z(rear), 3 => p.with_z(front), _ => p } });
        let [over, under] = meets.winglet;
        round(edge(over, proud), edge(under, -proud))
    });
    skin(&[flange[0], flange[1], lip[0], lip[1]], |span, side, strip| Some(match (span, side) {
        (1, 3 | 7) => (Dress::Plates, Lay::Flat(0.6)),
        (1, _) => {
            let along = (strip[1] - strip[0]).normalize_or_zero();
            let along = if along.z < 0.0 { -along } else { along };
            let at = |i: usize| Vec2::new(CUFF.0[i / 2], -strip[i].dot(along) * CUFF.1);
            (Dress::Rim, Lay::At([at(0), at(1), at(2), at(3)]))
        }
        _ => (Dress::Plates, Lay::Flat(0.4)),
    }))
}

/// Two beams across from the tail beam to the rear engine, the front one to the engine's side and the rear one to the plate on that. Each is
/// thin in the middle, with ribs on its front and its rear, and thick where it goes into what it holds.
fn beams() -> Vec<Plate> {
    /// A beam: where across the ship (x) it begins in the tail beam, is thick to, is thin from and to, and is thick again from and to, in the
    /// engine; and how far it goes there along the ship and up, from the least corner (z, y) to the greatest: at the tail beam, in the
    /// middle, and at the engine.
    struct Beam([f32; 6], [(Vec2, Vec2); 3]);
    const BEAMS: [Beam; 2] = [
        Beam([0.36, 0.56, 0.70, 1.06, 1.22, 1.42], [(Vec2::new(12.98, 0.42), Vec2::new(14.06, 1.62)), (Vec2::new(13.18, 0.70), Vec2::new(13.88, 1.40)), (Vec2::new(13.06, 0.46), Vec2::new(14.04, 1.72))]),
        Beam([0.32, 0.52, 0.58, 0.78, 0.84, 1.02], [(Vec2::new(17.95, 0.62), Vec2::new(19.35, 1.62)), (Vec2::new(18.20, 0.80), Vec2::new(19.10, 1.48)), (Vec2::new(17.98, 0.80), Vec2::new(19.32, 1.94))]),
    ];
    /// How much is cut off a beam's edges where it is thick and where it is thin (m).
    const CUT: [f32; 2] = [0.14, 0.1];
    /// How the picture of the ribs lies on a beam: how many of its widths a metre along that, where its middle is across it (v), and how much of
    /// it a metre is there. As large as on the wreck's own deck; three slots, and none of its bolts.
    const RIBS: (f32, f32, f32) = (0.9, 0.77, 0.42);
    BEAMS.iter().flat_map(|Beam(x, sizes)| {
        let ring = |i: usize| octagon(sizes[i / 2].0, sizes[i / 2].1, CUT[(i / 2) % 2]).map(|p| Vec3::new(x[i], p.y, p.x));
        let (long, high) = (x[3] - x[2], sizes[1].1.y - sizes[1].0.y - 2.0 * CUT[1]);
        skin(&[0, 1, 2, 3, 4, 5].map(ring), |span, side, _| Some(if span == 2 && matches!(side, 1 | 5) {
            let (u, v) = (long * RIBS.0 / 2.0, high * RIBS.2 / 2.0);
            (Dress::Ribs, Lay::At([(-u, v), (-u, -v), (u, -v), (u, v)].map(|(du, dv)| Vec2::new(0.5 + du, RIBS.1 + dv))))
        } else {
            (Dress::Plates, Lay::Flat(0.45))
        }))
    }).collect()
}

/// The slit between the body's side and the armour that hangs before it, 0.6 m wide and open from above and below: a cover a hand's breadth
/// under the armour's edge, a web down at each of its ends, and what is to be seen of its underside there.
fn armour() -> Vec<Plate> {
    /// Its places from the front to the rear: in the body's side (z, x, y), and how far along the ship it is at the armour (z).
    const PLACES: [((f32, f32, f32), f32); 4] = [((4.0, 4.34, -0.24), 2.95), ((7.5, 3.8, -0.52), 7.4), ((11.3, 3.33, -0.84), 11.2), ((12.02, 3.16, -0.98), 11.9)];
    /// The armour's inner side there: how far out (x) and how high the cover meets it (y), at z 2, and how much farther in and lower a metre on to
    /// the tail.
    const SIDE: (Vec2, Vec2) = (Vec2::new(5.57, -0.234), Vec2::new(0.1354, 0.0722));
    /// How far down the webs go (y), and where the two pieces of the underside end toward each other (the front one's edge and the rear one's:
    /// outer, inner). Between them the skid leg has room to fold up into the body (z 9.4 to 11.5; #1043).
    const LOW: (f32, [[Vec3; 2]; 2]) = (-2.36, [[Vec3::new(5.2, -2.27, 4.9), Vec3::new(4.2, -2.3, 4.9)], [Vec3::new(4.27, -2.28, 11.5), Vec3::new(3.22, -2.38, 11.5)]]);
    let rings = PLACES.map(|((z, x, y), out)| {
        let side = SIDE.0 - SIDE.1 * (out - 2.0);
        [Vec3::new(x, y, z), Vec3::new(side.x, side.y, out), Vec3::new(side.x, LOW.0, out), Vec3::new(x - 0.05, LOW.0, z)]
    });
    let mut all = skin(&rings, |_, side, _| (side == 0).then_some((Dress::Plates, Lay::Deck(0.3))));
    for (ring, under, toward) in [(rings[0], LOW.1[0], Vec3::NEG_Z), (rings[3], LOW.1[1], Vec3::Z)] {
        all.extend(plate(Dress::Plates, Lay::Flat(0.3), &ring, toward));
        all.extend(plate(Dress::Plates, Lay::Deck(0.3), &[ring[3], ring[2], under[0], under[1]], Vec3::NEG_Y));
    }
    all
}

/// The mount under the rear engine: up from the body's rear, leaning out toward the middle of the engine, with a flange under that.
fn mount() -> Vec<Plate> {
    /// Its corners inside the body's rear, round it as `octagon` goes: seen from above, x and z.
    const FOOT: [Vec3; 8] = [Vec3::new(2.55, -1.95, 12.66), Vec3::new(2.72, -1.85, 12.66), Vec3::new(2.72, -0.98, 11.95), Vec3::new(2.55, -0.9, 11.9), Vec3::new(1.75, -0.9, 11.9), Vec3::new(1.58, -0.98, 11.95),
                             Vec3::new(1.58, -1.85, 12.66), Vec3::new(1.75, -1.95, 12.66)];
    /// Up from there: how high (y), from where to where across the ship (x), how much is cut off its edges, and how much longer it is along the
    /// ship at each end than the post is (m): the post's top, and the flange's lower and upper edge, which is inside the engine.
    const UP: [(f32, [f32; 2], f32, f32); 3] = [(0.02, [1.86, 3.16], 0.17, 0.0), (0.13, [1.74, 3.28], 0.2, 0.12), (0.34, [1.74, 3.28], 0.2, 0.12)];
    // (its front and its rear lean back as the body's rear does)
    let ring = |(y, [x0, x1], cut, more): (f32, [f32; 2], f32, f32)| {
        let (front, rear) = (11.9 + (y + 0.9) / 0.886 - more, 12.6 + (y + 2.0) / 0.787 + more);
        octagon(Vec2::new(x0, front), Vec2::new(x1, rear), cut).map(|p| Vec3::new(p.x, y, p.y))
    };
    let [post, low, high] = UP.map(ring);
    skin(&[FOOT, post, low, high], |_, _, _| Some((Dress::Plates, Lay::Flat(0.45))))
}
