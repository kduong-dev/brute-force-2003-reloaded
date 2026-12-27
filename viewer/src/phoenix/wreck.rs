//! The Phoenix brought down (#982, `super`): it is then the wreck that it was made from, the game's own mesh and surface, lying as those of
//! the levels do. Nothing that we put on the ship is on it: the front hull with the cockpit, the rooms, the ramp, the arms' ends, the guns,
//! the rocket pods and the jets go with the ship. bf_play's play_ship_wreck.rs puts the one in the place of the other.

use bevy::math::{Quat, Vec2, Vec3};
use bevy::transform::components::Transform;

use super::{hull, WRECK};
use crate::bf::props::{Props, Thing, Want};
use crate::ship_rooms::{stand, triangles, Sheet};

/// What the wreck stops: the surface of its archetype, from the levels that have it.
pub const SURFACE: Want = Want { thing: Thing::Surface(0x0951_5506), from: WRECK.from };

/// How it lies to the ground under it: its nose so many degrees down, its right side as many as the second, and the ship's origin so high
/// (m). As the wreck of e06 does, measured against the plane that passes nearest to the ground under that. (The two of e40 lie as steeply;
/// what is drawn as the ground under them has no floor to measure to.)
const LIES: (f32, f32, f32) = (25.0, 12.0, 0.4);
/// Where the ground is felt for that it leans with (x, z, in the ship's frame): under its side pods and beside its body, where it touches
/// that. Its tail is up in the air.
const FELT: [Vec3; 4] = [Vec3::new(-8.0, 0.0, -7.0), Vec3::new(8.0, 0.0, -7.0), Vec3::new(5.0, 0.0, 9.0), Vec3::new(-5.0, 0.0, 9.0)];

/// The wreck, in its mesh's own frame.
pub struct Wreck {
    /// what is drawn of it, by the game's material, as the levels draw it
    pub drawn: Vec<Sheet>,
    /// what it stops, with its world material
    pub solid: Vec<([Vec3; 3], u8)>,
}

impl Wreck {
    /// The wreck out of what was read for the ship (`WRECK`) and for this (`SURFACE`); None where one of them wasn't found.
    pub fn read(props: &Props) -> Option<Wreck> {
        let (Thing::Mesh(mesh), Thing::Surface(surface)) = (WRECK.thing, SURFACE.thing) else { return None };
        let geosets = props.meshes.get(&mesh)?;
        let mut drawn = crate::ship_rooms::sheets(geosets);
        triangles(geosets).into_iter().for_each(|t| drawn[t.geoset].tris.push(t.corners));
        Some(Wreck { drawn, solid: props.surfaces.get(&surface)?.clone() })
    }
}

/// Where the wreck lies of a ship that comes down at `at` (x, z), its nose toward `yaw` (rad, as `stand` has it): with that nose in the ground,
/// leaning with it.
pub fn lies(at: Vec2, yaw: f32, ground: impl Fn(Vec2) -> f32) -> Transform {
    let (nose, side, high) = LIES;
    let down = Quat::from_rotation_x(-nose.to_radians()) * Quat::from_rotation_z(-side.to_radians());
    stand(at, yaw, &FELT, -high, ground) * Transform::from_rotation(down) * hull::set_level()
}
