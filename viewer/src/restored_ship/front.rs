//! The restored ship's front hull (#982, `super`): the outside of the cabin, which the wreck lacks. It is Reloaded's own, a box with its
//! edges cut off that hangs under the wreck's neck: where its corners are, and the opening in its belly that the ramp lies in. Its edges run
//! out to square ones toward its front end, where it goes on in the cockpit (`super::cockpit`), as wide and as high. The measures are the
//! design's (#982's model, accepted by the product owner).
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use crate::ship_rooms::clip::Cell;

/// Half its width (m).
pub const HALF: f32 = 2.95;
/// The roof's height (y).
pub const ROOF: f32 = -0.1;
/// The belly's height (y).
pub const BELLY: f32 = -3.3;
/// The hull's outline across the ship: its corners on the right side (x, y) from the edge of its roof round to the edge of its belly. The
/// left side is their mirror image.
pub const OUTLINE: [Vec2; 4] = [Vec2::new(2.35, ROOF), Vec2::new(HALF, -0.7), Vec2::new(HALF, -2.85), Vec2::new(2.5, BELLY)];
/// Where that begins behind the cabin (z).
const REAR: f32 = -0.15;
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
