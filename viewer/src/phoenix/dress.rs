//! The wreck's pictures on the plates that Reloaded makes for the Phoenix (#982, `super`): which of them there are, how one lies on a
//! plate, and the skins that are put together of such plates. All that is ours on the outside has them (the front hull, the cockpit, the
//! arms, what closes the gaps between the wreck's pieces), so that it looks as the rest of the ship does. Each is one of the materials of
//! the wreck's own mesh; nothing of them is kept in the code but their names.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use crate::ship_rooms::clip::{area, Vertex};

/// Which of the wreck's pictures a plate has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dress {
    /// the hull's plates (`super::hull::PLATES`)
    Plates,
    /// the dark panels of its engine boxes' rims (texture h_ff111bc0)
    Rim,
    /// the bright lip and the recess behind it (texture h_0b80260e)
    Reveal,
    /// the bright strip with slots across it, on its decks and its arm's side (texture h_fc3bfca2)
    Ribs,
    /// the dark grating between two rusty rails, on its arm's top (texture h_04ddac7a)
    Grate,
    /// dark pipes and boxes, deep in its engine boxes (texture h_09df6c0c)
    Pipes,
    /// yellow and black stripes (texture h_e0fbed48)
    Stripes,
}

impl Dress {
    /// All of them.
    const ALL: [Dress; 7] = [Dress::Plates, Dress::Rim, Dress::Reveal, Dress::Ribs, Dress::Grate, Dress::Pipes, Dress::Stripes];

    /// The wreck's material with that picture.
    pub fn material(self) -> u32 {
        match self {
            Dress::Plates => super::hull::PLATES,
            Dress::Rim => 0xF090_362B,
            Dress::Reveal => 0xF3D2_92F0,
            Dress::Ribs => 0x06FA_C2A4,
            Dress::Grate => 0x1361_371F,
            Dress::Pipes => 0x0774_3F08,
            Dress::Stripes => 0x0302_2E67,
        }
    }

    /// The picture of one of the wreck's materials; the plates for one that isn't among them.
    pub fn of(material: u32) -> Dress {
        Dress::ALL.into_iter().find(|d| d.material() == material).unwrap_or(Dress::Plates)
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
    Vertex { at, normal: n, uv: if n.y.abs() > FLAT { Vec2::new(at.x, -at.z) * flat } else { Vec2::new(at.y, -at.dot(level(n))) * upright } }
}

/// The way along a plate that faces `n`: level, toward the tail, or across the ship to the right.
fn level(n: Vec3) -> Vec3 {
    let level = Vec3::new(-n.z, 0.0, n.x).normalize_or_zero();
    if level.z < -0.01 || level.z < 0.01 && level.x < 0.0 { -level } else { level }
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

/// A flat plate of our own: its picture, and its corners.
pub type Plate = (Dress, Vec<Vertex>);

/// How a picture lies on a plate.
#[derive(Clone, Copy, Debug)]
pub enum Lay {
    /// as the plates lie on the wreck's engine boxes (`plated`)
    Boxes,
    /// flat on it, so many times a metre both ways: level along it, and up it
    Flat(f32),
    /// as on the wreck's own decks, so many times a metre: across the ship, and along it
    Deck(f32),
    /// every corner of it, in their order, at a place of its own on the picture
    At([Vec2; 4]),
}

impl Lay {
    /// Where on the picture the corner number `i` of a plate is, which is at `at` and faces `n`.
    fn place(self, i: usize, at: Vec3, n: Vec3) -> Vec2 {
        /// What faces up or down more than this lies as good as level: there is no way up it.
        const LEVEL: f32 = 0.985;
        match self {
            Lay::Boxes => plated(at, n).uv,
            Lay::Flat(scale) if n.y.abs() > LEVEL => Vec2::new(at.z, -at.x) * scale,
            Lay::Flat(scale) => {
                let along = level(n);
                let up = n.cross(along);
                Vec2::new(at.dot(along), at.dot(up) * up.y.signum()) * scale
            }
            Lay::Deck(scale) => Vec2::new(at.x, -at.z) * scale,
            Lay::At(places) => places[i.min(3)],
        }
    }
}

/// The plate with these corners, three or four of them (or more in one plane), facing the way it leans to (`toward`). Two where four corners
/// aren't in one plane, cut along the shorter way across; none where they are in one line.
pub fn plate(dress: Dress, lay: Lay, corners: &[Vec3], toward: Vec3) -> Vec<Plate> {
    /// Corners nearer to each other than this (m) are one.
    const ONE: f32 = 1e-4;
    /// How far the fourth corner may be off the plane of the others for one plate (m).
    const FLAT: f32 = 0.004;
    /// Where two halves are bent more than this (the cosine between the ways they face) each has the picture laid on for itself.
    const BENT: f32 = 0.8;
    let count = corners.len();
    let faces = |of: &[usize]| area(&of.iter().map(|&i| corners[i]).collect::<Vec<_>>());
    let whole: Vec<usize> = (0..count).filter(|&i| corners[i].distance(corners[(i + count - 1) % count]) > ONE).collect();
    let n = faces(&whole).normalize_or_zero();
    let halves = match whole[..] {
        [a, b, c, d] if (corners[d] - corners[a]).dot(faces(&[a, b, c]).normalize_or_zero()).abs() > FLAT => {
            if corners[a].distance(corners[c]) <= corners[b].distance(corners[d]) { vec![vec![a, b, c], vec![a, c, d]] } else { vec![vec![b, c, d], vec![b, d, a]] }
        }
        _ => vec![whole],
    };
    let way = |half: &[usize]| faces(half).normalize_or_zero();
    let bent = halves.len() > 1 && way(&halves[0]).dot(way(&halves[1])) < BENT;
    let front = if n.dot(toward) < 0.0 { -1.0 } else { 1.0 };
    halves.into_iter().filter(|half| faces(half).length() > ONE * ONE).map(|half| {
        let normal = way(&half) * front;
        let mut plate: Vec<Vertex> = half.iter().map(|&i| Vertex { at: corners[i], normal, uv: lay.place(i, corners[i], if bent { normal } else { n }) }).collect();
        if front < 0.0 {
            plate[1..].reverse();
        }
        (dress, plate)
    }).collect()
}

/// The same in bright steel: the picture of the bright lip (`Dress::Reveal`) where it is plain, along its lower edge.
pub fn plain(corners: &[Vec3], toward: Vec3) -> Vec<Plate> {
    /// How far along the picture the first corner is and how much of that a plate is long, and how far down it the plain edge is.
    const EDGE: ((f32, f32), f32) = ((0.3, 0.4), 0.965);
    let ((from, long), v) = EDGE;
    plate(Dress::Reveal, Lay::At(std::array::from_fn(|i| Vec2::new(from + long * i as f32 / corners.len() as f32, v))), corners, toward)
}

/// A skin over rings of corners that all run round the same way, facing away from their middles. `style` says how each strip of it is
/// dressed, by its span (from which ring to the next), its side (from which corner to the next) and its corners, two on the first ring and
/// two on the next; one without a dress is left out.
pub fn skin<const N: usize>(rings: &[[Vec3; N]], style: impl Fn(usize, usize, [Vec3; 4]) -> Option<(Dress, Lay)>) -> Vec<Plate> {
    let middle = |ring: &[Vec3; N]| ring.iter().sum::<Vec3>() / N as f32;
    rings.windows(2).enumerate().flat_map(|(span, w)| {
        let (from, to) = (middle(&w[0]), middle(&w[1]));
        let along = (to - from).normalize_or_zero();
        (0..N).filter_map(|side| {
            let next = (side + 1) % N;
            let strip = [w[0][side], w[0][next], w[1][next], w[1][side]];
            let (dress, lay) = style(span, side, strip)?;
            let out = strip.iter().sum::<Vec3>() / 4.0 - (from + to) / 2.0;
            Some(plate(dress, lay, &strip, out - along * out.dot(along)))
        }).flatten().collect::<Vec<_>>()
    }).collect()
}

/// The corners of a rectangle from `lo` to `hi` with `cut` taken off each of them along both sides: from the far end of its upper side on, down
/// the far side, and round.
pub fn octagon(lo: Vec2, hi: Vec2, cut: f32) -> [Vec2; 8] {
    [(hi.x - cut, hi.y), (hi.x, hi.y - cut), (hi.x, lo.y + cut), (hi.x - cut, lo.y), (lo.x + cut, lo.y), (lo.x, lo.y + cut), (lo.x, hi.y - cut), (lo.x + cut, hi.y)].map(Vec2::from)
}
