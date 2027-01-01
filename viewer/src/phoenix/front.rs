//! The Phoenix's front hull (#982, `super`): the outside of the cabin, which the wreck lacks. It is Reloaded's own, a box with its
//! edges cut off that hangs under the wreck's neck: where its corners are, and the opening in its belly that the ramp lies in, with the bed
//! for the ramp's lower end behind it (#1043). Its edges run out to square ones toward its front end, where it goes on in the cockpit
//! (`super::cockpit`), as wide and as high. The measures are the design's (#982's model, accepted by the product owner).
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::dress::{plate, Dress, Lay, Plate};
use crate::ship_rooms::clip::{Cell, Vertex};

/// Half its width (m).
pub const HALF: f32 = 2.95;
/// The roof's height (y).
pub const ROOF: f32 = -0.1;
/// The belly's height (y).
pub const BELLY: f32 = -3.3;
/// The hull's outline across the ship: its corners on the right side (x, y) from the edge of its roof round to the edge of its belly. The
/// left side is their mirror image.
pub const OUTLINE: [Vec2; 4] = [Vec2::new(2.35, ROOF), Vec2::new(HALF, -0.7), Vec2::new(HALF, -2.85), Vec2::new(2.5, BELLY)];
/// Where that begins behind the cabin (z): the belly goes on from there as the hold's underside (`super::hull`), with its picture a little larger.
pub(super) const REAR: f32 = -0.15;
/// Where the edges cut off begin to run out (z): each narrows from there to a point at the joint.
const RUNS_OUT: f32 = -4.9;
/// Where the hull ends and the cockpit begins (z), both square there.
pub const JOINT: f32 = -6.5;
/// The hull's back end, over the wreck's own front: its corners on the right side, from the middle of the roof round to the middle of
/// its foot. It leans, and from its foot the hull goes on down to the outline's belly.
pub const BACK: [Vec3; 6] = [Vec3::new(0.0, -0.1, 0.05), Vec3::new(2.35, -0.1, 0.05), Vec3::new(2.95, -0.7, 0.05), Vec3::new(2.81, -1.25, 0.1), Vec3::new(2.4, -1.95, 0.4), Vec3::new(0.0, -1.95, 0.4)];

/// The opening in the belly that the ramp goes up through: half its width, and from where to where it goes (z). The design's ends at
/// -1.4: whoever comes up the ramp there has the belly 2.24 m over his feet, and the Hunter Lord is 2.36 m high.
pub const OPENING: (f32, f32, f32) = (0.82, -6.0, -1.1);
/// The bed in the belly that the shut ramp lies in (#1043, the design's): round the opening, and on behind it, where the ramp's lower third goes in
/// under the floor. Half its width, 5 cm more than the opening's; where it ends (z); how high its ledge beside the opening is (y), which the rim of
/// the plate under the ramp comes up to; and its ceiling behind that, 1.6 cm under the floor.
pub const BED: (f32, f32, f32, f32) = (0.87, 1.39, -3.275, -3.216);

/// The outline's corners at `z`, from the middle of the roof round to the middle of the belly.
fn round(z: f32) -> [Vec3; 6] {
    let [roof, top, bottom, belly] = OUTLINE.map(|p| p.extend(z));
    [roof.with_x(0.0), roof, top, bottom, belly, belly.with_x(0.0)]
}

/// The same at the joint, where the two corners of an edge are one.
fn square() -> [Vec3; 6] {
    let [roof, belly] = [ROOF, BELLY].map(|y| Vec3::new(HALF, y, JOINT));
    [roof.with_x(0.0), roof, roof, belly, belly, belly.with_x(0.0)]
}

/// The hull's flat faces on the right side, each by its corners in order round it, and the way it leans to outside.
pub fn faces() -> Vec<(Vec<Vec3>, Vec3)> {
    let rings = [BACK, round(REAR), round(RUNS_OUT), square()];
    // (what a face is on: the roof, the edge cut off there, the side, the other edge, the belly)
    let out = [Vec3::Y, Vec3::new(1.0, 1.0, 0.0), Vec3::X, Vec3::new(1.0, -1.0, 0.0), Vec3::NEG_Y];
    let face = |a: &[Vec3; 6], b: &[Vec3; 6], i: usize| {
        let mut face = vec![a[i], b[i], b[i + 1], a[i + 1]];
        face.dedup();
        (face, out[i])
    };
    rings.windows(2).flat_map(|w| (0..5).map(|i| face(&w[0], &w[1], i)).collect::<Vec<_>>()).collect()
}

/// The space of the opening, through the belly and the cabin's floor over it.
pub fn opening() -> Cell {
    let (half, front, back) = OPENING;
    Cell::of_box(Vec3::new(-half, BELLY - 0.1, front), Vec3::new(half, BELLY + 0.3, back))
}

/// The space of the bed, out of the belly. It ends under the floors, 1 cm from them.
pub(super) fn bed() -> Cell {
    let ((_, front, _), (wide, end, _, high)) = (OPENING, BED);
    Cell::of_box(Vec3::new(-wide, BELLY - 0.06, front), Vec3::new(wide, high + 0.006, end))
}

/// What the bed is lined with, on the right side: its edge, its ledge and its ends, all dark, and behind the opening its sides and its ceiling, which
/// has the picture of dark pipes, as large as in the design. The edge and the ledge are what the gap round the shut ramp shows, 1.5 cm wide: a dark
/// seam, of the darkest spot of the rims' picture, its middle, and lit as the belly beside it is. (The sun would light the edge that faces it, as
/// nothing stops it over the gap.)
pub(super) fn lined() -> Vec<Plate> {
    let ((half, front, back), (wide, end, ledge, high)) = (OPENING, BED);
    let at = Vec3::new;
    let dark = |corners: [Vec3; 4], toward: Vec3| plate(Dress::Rim, Lay::Flat(0.8), &corners, toward);
    let seam = |corners: [Vec3; 4], toward: Vec3| -> Vec<Plate> {
        let shaded = |c: Vertex| Vertex { normal: Vec3::NEG_Y, ..c };
        plate(Dress::Rim, Lay::At([Vec2::splat(0.5); 4]), &corners, toward).into_iter().map(|(dress, shape)| (dress, shape.into_iter().map(shaded).collect())).collect()
    };
    let ceiling = [at(0.0, high, back), at(half, high, back), at(half, high, end), at(0.0, high, end)];
    [
        seam([at(wide, BELLY, front), at(wide, ledge, front), at(wide, ledge, end), at(wide, BELLY, end)], Vec3::NEG_X),
        seam([at(half, ledge, front), at(wide, ledge, front), at(wide, ledge, end), at(half, ledge, end)], Vec3::NEG_Y),
        dark([at(half, BELLY, front), at(wide, BELLY, front), at(wide, ledge, front), at(half, ledge, front)], Vec3::Z),
        dark([at(half, ledge, back), at(half, high, back), at(half, high, end), at(half, ledge, end)], Vec3::NEG_X),
        dark([at(0.0, BELLY, end), at(wide, BELLY, end), at(wide, high, end), at(0.0, high, end)], Vec3::NEG_Z),
        plate(Dress::Pipes, Lay::At(ceiling.map(|p| Vec2::new(p.x * 0.6, -p.z * 0.8))), &ceiling, Vec3::NEG_Y),
    ].concat()
}
