//! The Phoenix's guns (#982, `super`): the two-barrelled sentry gun of the human bases (the turret h_13e090b2 of e05, e16 and m08_b, its
//! model the compound h_ee8ee849), hung upside down under the nose in a housing of our own. The product owner's choice of the drafts ("B" of
//! the chin turret, with both barrels side by side as the game has them).
//!
//! It neither turns nor fires yet. But it is a part of its own, in the pieces that move against each other (`Joint`), each about the point it
//! turns on, so that it can: `placed` says where each is when the turret is turned and its guns are tilted. Everything of it comes from the
//! player's own files, its collision too: the game's own surfaces of these parts, coarser than what is drawn of them.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres. The game's turret has its foot at the origin of its own,
//! its barrels toward +z.

use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;

use super::cockpit::EDGE;
use super::dress::{plate, Dress, Lay, Plate};
use crate::bf::character::Geoset;
use crate::bf::props::{Props, Thing, Want};
use crate::ship_rooms::clip::Vertex;
use crate::ship_rooms::{sheets, triangles, Sheet};

/// A piece of the turret that moves against the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// the ring it hangs by, which stands still
    Ring,
    /// the yoke, which turns in the ring
    Yoke,
    /// the two guns on their cradle, which tilt in the yoke
    Guns,
}

impl Joint {
    /// All of them, from the one that holds the next.
    pub const ALL: [Joint; 3] = [Joint::Ring, Joint::Yoke, Joint::Guns];

    /// What it is called in the game's list of entities.
    pub fn name(self) -> &'static str {
        match self {
            Joint::Ring => "turret ring",
            Joint::Yoke => "turret yoke",
            Joint::Guns => "turret guns",
        }
    }
}

/// One of the four meshes the game's turret is put together from.
struct Part {
    mesh: u32,
    /// its archetype, for the collision surface that it names
    archetype: u32,
    of: Joint,
    /// how high over the point its piece turns on its own frame's origin is (m, in the game's turret, which stands upright): by the joints of
    /// the compound h_ee8ee849
    up: f32,
}

/// Its parts, in the order the compound has them: the ring, the yoke, the cradle and the guns.
const PARTS: [Part; 4] = [
    Part { mesh: 0x0500_DB2E, archetype: 0x006C_23B7, of: Joint::Ring, up: 0.0 },
    Part { mesh: 0xF70B_7CF7, archetype: 0xF93C_C7EB, of: Joint::Yoke, up: 0.0 },
    Part { mesh: 0x0D61_76E1, archetype: 0x063D_3F59, of: Joint::Guns, up: 0.0 },
    Part { mesh: 0x17EF_9367, archetype: 0x001E_9C2F, of: Joint::Guns, up: -AXLE },
];
/// The levels that have all of them; m08_b is read for the furniture too.
const LEVELS: &[&str] = &["m08_b", "e16", "e05", "m03_b"];

/// Where it hangs: the middle of its ring, on the underside of its housing, before the nose's face.
pub const PIVOT: Vec3 = Vec3::new(0.0, -2.36, -10.98);
/// How far under that its guns' axle is (m): as far as it is over the ring's foot in the game (the joint of the cradle, h_1975f964).
pub const AXLE: f32 = 1.0;
/// How far it can turn to each side (degrees). The game's own goes all round, but this one has the ship behind it. The product owner's, as
/// `TILT` is; it is clear of the ship and its legs all the way (a test here).
pub const TURN: f32 = 90.0;
/// How far down and how far up its guns can tilt (degrees). On its stand in the game it is 23.3 and 19.8.
pub const TILT: (f32, f32) = (-60.0, 15.0);

/// One of its pieces, all of it in the piece's own frame (`placed`).
pub struct Piece {
    pub joint: Joint,
    /// what is drawn of it, by the game's material
    pub drawn: Vec<Sheet>,
    /// what it stops, with the game's world materials
    solid: Vec<([Vec3; 3], u8)>,
}

/// The ship's guns.
pub struct Turret {
    pub pieces: Vec<Piece>,
}

/// What has to be read for it.
pub fn wants() -> impl Iterator<Item = Want> {
    PARTS.iter().flat_map(|p| [Thing::Mesh(p.mesh), Thing::Surface(p.archetype)]).map(|thing| Want { thing, from: LEVELS })
}

/// Where a piece is in the ship when the turret is turned `turn` to the right and its guns are tilted `tilt` up (degrees), as far as it goes:
/// its frame's origin is the point it turns on, x to the right, y up, the barrels toward -z.
pub fn placed(piece: Joint, turn: f32, tilt: f32) -> Transform {
    let turned = Transform::from_translation(PIVOT).with_rotation(Quat::from_rotation_y(-turn.clamp(-TURN, TURN).to_radians()));
    match piece {
        Joint::Ring => Transform::from_translation(PIVOT),
        Joint::Yoke => turned,
        Joint::Guns => turned * Transform::from_translation(Vec3::NEG_Y * AXLE).with_rotation(Quat::from_rotation_x(tilt.clamp(TILT.0, TILT.1).to_radians())),
    }
}

/// A place or a direction of the game's turret as it hangs: upside down, half a turn about the way across the ship, its barrels ahead.
fn hung(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.y, -p.z)
}

impl Turret {
    /// The turret out of what was read for it (`wants`); an error says what is missing.
    pub fn read(props: &Props) -> Result<Turret, String> {
        let why = |thing: Thing| props.missing.iter().find(|(t, _)| *t == thing).map_or_else(|| format!("{thing} was not read"), |(_, why)| why.clone());
        let mut parts = vec![];
        for p in &PARTS {
            let mesh = props.meshes.get(&p.mesh).ok_or_else(|| why(Thing::Mesh(p.mesh)))?;
            let surface = props.surfaces.get(&p.archetype).ok_or_else(|| why(Thing::Surface(p.archetype)))?;
            parts.push((&mesh[..], &surface[..]));
        }
        Ok(Turret::build(&parts))
    }

    /// The turret from the drawn geosets of its parts and their collision surfaces, in the order of `PARTS`.
    pub fn build(parts: &[(&[Geoset], &[([Vec3; 3], u8)])]) -> Turret {
        let pieces = Joint::ALL.map(|joint| {
            let mut piece = Piece { joint, drawn: vec![], solid: vec![] };
            for (part, (geosets, surface)) in PARTS.iter().zip(parts).filter(|(part, _)| part.of == joint) {
                let at = |p: Vec3| hung(p + Vec3::Y * part.up);
                let mut drawn = sheets(geosets);
                for t in triangles(geosets) {
                    drawn[t.geoset].tris.push(t.corners.map(|c| Vertex { at: at(c.at), normal: hung(c.normal), uv: c.uv }));
                }
                piece.drawn.append(&mut drawn);
                piece.solid.extend(surface.iter().map(|(t, material)| (t.map(at), *material)));
            }
            piece
        });
        Turret { pieces: pieces.into() }
    }

    /// What it stops when it is turned and tilted so (`placed`), in the ship's frame.
    pub fn solid(&self, turn: f32, tilt: f32) -> Vec<([Vec3; 3], u8)> {
        self.pieces.iter().flat_map(|p| {
            let at = placed(p.joint, turn, tilt);
            p.solid.iter().map(move |(t, material)| (t.map(|c| at.transform_point(c)), *material))
        }).collect()
    }
}

/// The housing it hangs in: a wedge that goes on from the nose's face, under the windows' rim, round the ring, in the wreck's plates with a
/// bright band along its lower edge. On the right side of the ship; the left side is its mirror image.
pub(super) fn housing() -> Vec<Plate> {
    /// Its corners from the nose's face forward (x, z), 5 mm into that: at its upper edge, along the band's upper edge, and along the
    /// underside.
    const PLAN: [[(f32, f32); 3]; 3] = [[(1.22, -10.395), (1.12, -10.86), (0.60, -10.86)], [(1.22, -10.395), (1.10, -11.30), (0.62, -11.86)], [(1.19, -10.395), (1.05, -11.27), (0.59, -11.81)]];
    /// How high those are (y): the upper edge 1.5 cm under the rim's, and the band's 6 cm under where the pilots look out over that, so that they don't
    /// see it. (With the lower windows of the design these were at -1.655 and -2.02.)
    const HIGH: [f32; 3] = [EDGE.high.0 - 0.015, -2.12, PIVOT.y];
    /// How many times a metre the picture of the plates is on it, and that of the band.
    const SCALE: (f32, f32) = (0.42, 0.8);
    /// The way its side, its cut corner and its front face, about: over the band, where they lean back, and at the band.
    const OUT: [[Vec3; 3]; 2] = [[Vec3::new(1.0, 0.4, 0.0), Vec3::new(0.6, 0.6, -0.8), Vec3::new(0.0, 0.6, -0.8)], [Vec3::X, Vec3::new(0.7, 0.0, -0.7), Vec3::NEG_Z]];
    // (each line on round to the ship's middle)
    let lines: [[Vec3; 4]; 3] = std::array::from_fn(|l| std::array::from_fn(|i| { let (x, z) = PLAN[l][i.min(2)]; Vec3::new(if i < 3 { x } else { 0.0 }, HIGH[l], z) }));
    let mut all = vec![];
    for (l, (dress, scale)) in [(Dress::Plates, SCALE.0), (Dress::Reveal, SCALE.1)].into_iter().enumerate() {
        for i in 0..3 {
            all.extend(plate(dress, Lay::Flat(scale), &[lines[l][i], lines[l][i + 1], lines[l + 1][i + 1], lines[l + 1][i]], OUT[l][i]));
        }
    }
    let [side, corner, front, middle] = lines[2];
    all.extend(plate(Dress::Plates, Lay::Flat(SCALE.0), &[side, corner, front, middle, side.with_x(0.0)], Vec3::NEG_Y));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Turned to the right and tilted up, the barrels point there: from the axle, which stays under the ring's middle.
    #[test]
    fn it_turns_right_and_tilts_up() {
        let axle = PIVOT - Vec3::Y * AXLE;
        for (turn, tilt) in [(0.0, 0.0), (90.0, 0.0), (-45.0, 15.0), (30.0, -60.0)] {
            let guns = placed(Joint::Guns, turn, tilt);
            assert!(guns.translation.abs_diff_eq(axle, 1e-5), "{turn} {tilt}: the axle is at {}", guns.translation);
            let ahead = guns.rotation * Vec3::NEG_Z;
            let (turn, tilt) = (turn.to_radians(), tilt.to_radians());
            assert!(ahead.abs_diff_eq(Vec3::new(turn.sin() * tilt.cos(), tilt.sin(), -turn.cos() * tilt.cos()), 1e-5), "{turn} {tilt}: ahead is {ahead}");
        }
        // (no farther than it goes)
        assert_eq!(placed(Joint::Guns, 200.0, 80.0), placed(Joint::Guns, TURN, TILT.1));
    }
}
