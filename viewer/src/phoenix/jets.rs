//! The Phoenix's jets (#982, `super`): eight lift jets in its underside, each in a nozzle of our own in the wreck's pictures, and two flames in
//! the port at the tail of each of its engines. What they show, and when, is every ship's (`crate::ship_rooms::jets`). Places and sizes are
//! the drafts' that the product owner chose.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::dress::{plain, plate, Dress, Lay, Plate};
use crate::ale_fx::Factors;
use crate::ship_rooms::jets::{Jets, Nozzle, Of, Spot};

/// How far out the middles of its engines' ports are, and how high (x, y): each is 2.2 by 1.25 m, and its back wall is at z 20.97.
const PORT: Vec2 = Vec2::new(3.54, 1.5);
/// How far to each side of a port's middle its two flames are.
const APART: f32 = 0.55;

/// What glows in a port on this side of the ship (1 the right, -1 the left): the whole of its back wall.
const fn port(side: f32) -> Spot {
    Spot { at: Vec3::new(side * PORT.x, PORT.y, 20.99), size: Vec2::new(3.0, 1.9), white: 0.0, strong: 0.43 }
}

/// And in the mouth of the flame that is `out` farther out than the port's middle.
const fn mouth(side: f32, out: f32) -> Spot {
    Spot { at: Vec3::new(side * (PORT.x + out), PORT.y, 21.0), size: Vec2::new(1.15, 1.0), white: 0.5, strong: 0.53 }
}

/// Where the flame begins that is so far out on that side.
const fn flame(side: f32, out: f32) -> Vec3 {
    Vec3::new(side * (PORT.x + out), PORT.y, 21.05)
}

/// Its jets. The lift jets are two under each side pod, one a side on the flat shelf beside the keel, and one under each engine: the middle of
/// their push is 4.6 m behind the origin, about where the ship's own middle is. A main flame is half as wide as the game's effect, two to a
/// port; in steady flight it is as long as that is, 3.6 m past the engine, and at full thrust 8.3 m.
pub const JETS: Jets = Jets {
    lift: &[
        Nozzle { at: Vec3::new(8.45, -1.08, -4.60), radius: 0.45, top: -0.70 },
        Nozzle { at: Vec3::new(8.45, -1.04, -0.90), radius: 0.45, top: -0.70 },
        Nozzle { at: Vec3::new(4.10, -2.77, 3.80), radius: 0.42, top: -2.35 },
        Nozzle { at: Vec3::new(3.54, 0.13, 17.00), radius: 0.50, top: 0.42 },
    ],
    main: &[flame(1.0, -APART), flame(1.0, APART), flame(-1.0, -APART), flame(-1.0, APART)],
    cruise: Factors { wide: 0.50, long: 1.0, fast: 1.0, strong: 1.0 },
    full: Factors { wide: 0.56, long: 1.5, fast: 2.1, strong: 1.25 },
    spots: &[port(1.0), port(-1.0), mouth(1.0, -APART), mouth(1.0, APART), mouth(-1.0, -APART), mouth(-1.0, APART)],
    lamps: &[(Vec3::new(PORT.x, PORT.y, 21.75), 5.0), (Vec3::new(-PORT.x, PORT.y, 21.75), 5.0)],
};

/// The nozzles of the lift jets on the right side: a collar in the picture of the engine boxes' recesses, its lip and its vanes in that of
/// their bright frame, and the dark pipes in the throat.
pub(super) fn nozzles() -> Vec<Plate> {
    /// How many times a metre the pictures of the collar and of the throat are on it.
    const SCALE: f32 = 0.8;
    JETS.lift.iter().flat_map(Nozzle::shape).flat_map(|(of, corners, toward)| match of {
        Of::Collar => plate(Dress::Reveal, Lay::Flat(SCALE), &corners, toward),
        Of::Steel => plain(&corners, toward),
        Of::Dark => plate(Dress::Pipes, Lay::Flat(SCALE), &corners, toward),
    }).collect()
}
