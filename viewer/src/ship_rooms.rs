//! What a ship of the game's with rooms of Reloaded's own inside is built with (#983): everything of the troop ship's
//! (`crate::troop_ship`, the first of them; the second is #982's, `crate::phoenix`) that another one can use as it is. No shape and
//! no picture of the game's is in the code: a ship is put together from the player's own files when it goes on a map.
//!
//! A ship's own module has its numbers: where its rooms are, what its hull's materials are called, the rows of its props and its
//! lamps. It puts them together in this order (`crate::troop_ship::Ship::build` does it so):
//!
//!  1. **The hull**: its drawn triangles (`triangles`), told apart by the welded pieces they belong to (`pieces`): which piece is
//!     the skin, which ones pass through a room. How wide the skin leaves it inside is a map (`skin::Skin`).
//!  2. **The rooms** (`walls::Walls`): outlines along the ship that follow that map (`walls::Loft`), the walls, floors, ceilings
//!     and ribs between them, whatever else is built of flat faces, what holds people, and the space all that takes up.
//!  3. **The cuts** (`clip::less_all`): the hull's drawn triangles and its collision, less that space.
//!  4. **The furniture** (`furniture::Stock`): the game's props by the ship's list, what each stops as the game has it, and walls
//!     that keep people off what stands.
//!  5. **On the map**: on its feet (`stand`); what stops everything as one body of the arena and what holds people alone as that
//!     body's blocker (`Arena::place_with_blocker`). By the body's number a jump is held under the ship's ceilings (`ceiling`; what
//!     goes off at one finds the floor under it so too, and at a leaning wall by `over_a_floor`), and a grenade and a muzzle on
//!     their side of its walls (`bounced`, `short_of`): on the levels nothing sweeps those.
//!  6. **Its ramp** (`ramp`), let down to the ground: what keeps people out of its sides and what leads them up it into the ship, both
//!     for that blocker, and for the AI the way round it, as it holds whoever walks under it.
//!  7. **Its engines** (`jets`): the flames, the glow and the dust of its jets for what it is doing, none while it is parked.
//!  8. **Its seats** (`seats`): who sits down in one of its chairs, and where he stands when he gets up again.
//!
//! What walks in the rooms is `body`: bf_play moves every character as one of that size.
//!
//! bf_play's play_ships.rs does the rest for all of them: it draws and lights them, and asks for those four and that way. What a ship
//! is checked with, a body sent everywhere, looks, shots and grenades, is `checks`.
//!
//! A ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_4;

use bevy::math::{IVec3, Quat, Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use crate::arena::{Arena, Body, FLOOR_NORMAL};
use crate::bf::character::Geoset;
use crate::bf::collision::MATERIAL_SLIDE;

pub mod body;
#[cfg(test)]
pub mod checks;
pub mod clip;
pub mod furniture;
pub mod jets;
pub mod kinds;
pub mod ramp;
pub mod seats;
pub mod skin;
pub mod walls;

use clip::Vertex;

/// The world material of the rooms' faces: HOLLOW_METAL (WMAT_HOLLOW_METAL, 2 in the name table at
/// 0x4082e4), as the hold's own.
pub const HOLLOW_METAL: u8 = 2;
/// The world material of the ships' windows: glass (WMAT_GLASS, 19 in that table), that people slide down as they do the hull round them.
/// All it changes in Reloaded is what is heard and seen when a shot or a hummer hits a pane: that is all a world material decides here
/// (`bf::audio::Surface`), and nobody stands on one.
pub const WINDOW_GLASS: u8 = 19 | MATERIAL_SLIDE;

/// How far a ship may lean with the ground under it (degrees) for its rooms to be right for whoever walks in them. The walls that
/// keep people off leaning ones and off the furniture have room for that much (`walls`, `furniture`), and the checks of both ships'
/// rooms go that far; the steepest place they were walked at leans 5.8. Reloaded's own.
pub const MOST_LEAN: f32 = 6.0;

/// The triangles one of the game's materials is drawn on, and whether its geoset is flagged for the
/// indoor light (`Geoset::indoor`).
#[derive(Clone, Debug)]
pub struct Sheet {
    pub material: u32,
    pub indoor: bool,
    pub tris: Vec<[Vertex; 3]>,
}

/// A drawn triangle of the hull's mesh: its corners, wound to face along their normals, and its geoset.
pub struct Triangle {
    pub corners: [Vertex; 3],
    pub geoset: usize,
}

impl Triangle {
    /// Whether all of it lies in the box.
    pub fn in_box(&self, (lo, hi): (Vec3, Vec3)) -> bool {
        self.corners.iter().all(|c| c.at.cmpge(lo).all() && c.at.cmple(hi).all())
    }
}

/// The triangles of `geosets`, each wound to face along its corners' normals (as level_scene.rs winds a
/// mesh it draws).
pub fn triangles(geosets: &[Geoset]) -> Vec<Triangle> {
    let mut out = vec![];
    for (geoset, g) in geosets.iter().enumerate() {
        let vertex = |i: u32| {
            let i = i as usize;
            Vertex { at: g.positions[i].into(), normal: g.normals.get(i).map_or(Vec3::Y, |&n| n.into()), uv: g.uvs.get(i).map_or(Vec2::ZERO, |&u| u.into()) }
        };
        for t in g.indices.chunks_exact(3) {
            let mut corners = [vertex(t[0]), vertex(t[1]), vertex(t[2])];
            let front = (corners[1].at - corners[0].at).cross(corners[2].at - corners[0].at);
            if front.dot(corners.iter().map(|c| c.normal).sum()) < 0.0 {
                corners.swap(1, 2);
            }
            out.push(Triangle { corners, geoset });
        }
    }
    out
}

/// Which welded piece of the mesh each triangle belongs to (a number per piece): two triangles are in one
/// when a chain of shared corners joins them, the same place to a part of a metre, `parts` of them in one (1000: to the millimetre).
pub fn pieces(tris: &[Triangle], parts: f32) -> Vec<usize> {
    let mut numbers: HashMap<IVec3, usize> = HashMap::new();
    let mut joined: Vec<usize> = vec![];
    /// The corner a chain of joined ones ends at, the way there made shorter for the next look.
    fn root(joined: &mut [usize], mut a: usize) -> usize {
        while joined[a] != a {
            joined[a] = joined[joined[a]];
            a = joined[a];
        }
        a
    }
    let corners: Vec<[usize; 3]> = tris.iter().map(|t| t.corners.map(|c| {
        let next = numbers.len();
        let n = *numbers.entry((c.at * parts).round().as_ivec3()).or_insert(next);
        if n == next {
            joined.push(n);
        }
        n
    })).collect();
    for [a, b, c] in &corners {
        for other in [b, c] {
            let (p, q) = (root(&mut joined, *a), root(&mut joined, *other));
            joined[q] = p;
        }
    }
    corners.iter().map(|c| root(&mut joined, c[0])).collect()
}

/// An empty sheet for each of `geosets`, in their order, for a ship to put its triangles in.
pub fn sheets(geosets: &[Geoset]) -> Vec<Sheet> {
    geosets.iter().map(|g| Sheet { material: g.material, indoor: g.indoor, tris: vec![] }).collect()
}

/// A lamp's light: where it shines from, its colour (linear light, 1 a texture as bright as it is, more for a
/// stronger one) and how far it reaches (m), falling off as the game's lamps do
/// (`level_scene::lamp_attenuation`).
#[derive(Clone, Copy, Debug)]
pub struct Lamp<R> {
    pub at: Vec3,
    pub colour: [f32; 3],
    pub range: f32,
    pub room: R,
}

/// Where a ship stands whose feet are at `feet` in its own frame, the ground `sole` high there (y): over `at` (x, z), turned
/// `yaw` (rad, counterclockwise from above; its nose toward -z at 0), leaning with the ground under it: with the plane that
/// passes nearest to `ground`'s heights under the feet (least squares). The levels' troop ships lean so too, about 4 degrees
/// with theirs.
pub fn stand(at: Vec2, yaw: f32, feet: &[Vec3], sole: f32, ground: impl Fn(Vec2) -> f32) -> Transform {
    let turned = Quat::from_rotation_y(yaw);
    let points: Vec<Vec3> = feet.iter().map(|f| {
        let p = turned * Vec3::new(f.x, 0.0, f.z);
        Vec3::new(f.x, ground(at + Vec2::new(p.x, p.z)), f.z)
    }).collect();
    let middle = points.iter().sum::<Vec3>() / points.len().max(1) as f32;
    let sum = |f: fn(Vec3) -> f32| points.iter().map(|&p| f(p - middle)).sum::<f32>();
    let (xx, xz, zz, xy, zy) = (sum(|d| d.x * d.x), sum(|d| d.x * d.z), sum(|d| d.z * d.z), sum(|d| d.x * d.y), sum(|d| d.z * d.y));
    let det = xx * zz - xz * xz;
    // (feet in a line, or none, hold it level)
    let (along_x, along_z) = if det > 1e-3 { ((xy * zz - zy * xz) / det, (zy * xx - xy * xz) / det) } else { (0.0, 0.0) };
    let height = middle.y - along_x * middle.x - along_z * middle.z;
    let rotation = turned * Quat::from_rotation_arc(Vec3::Y, Vec3::new(-along_x, 1.0, -along_z).normalize());
    Transform::from_translation(Vec3::new(at.x, height, at.y) - rotation * (Vec3::Y * sole)).with_rotation(rotation)
}

/// The lowest face of a ship (`ship`, its number in the arena: `Arena::place_with_blocker`) over a body of `radius` that goes from
/// `from` to `to` (x, z), its middle at height `mid`: straight up from there at its axis and at eight points round it, where it
/// is and where it goes, the first of the ship's faces each look meets within `reach`. (With four round it a lamp passed
/// between two of them, and the head that rose beside it was pushed out of it through the next wall; between eight nothing as wide
/// as that reaches in by more than 3 cm. Where it goes isn't enough: the move is swept from where it is, at the height it has
/// risen to, and whoever left from under a low face would start inside that.) A point with one of the faces in front of it, seen
/// from where the body is, is left out: the move isn't swept yet, and its look would go up inside what the body stands against
/// and meet the top of that from below (a jump beside the power plant ended in the air).
pub fn ceiling(a: &Arena, ship: u32, from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    /// A point this near a face (m) is left out too, as those of a body that touches a wall are.
    const CLOSE: f32 = 0.02;
    let middle = from.extend(mid).xzy();
    let open = |p: &Vec3| (*p - middle).try_normalize().is_none_or(|way| a.ray_of(middle, way, middle.distance(*p) + CLOSE, ship, Body::Player).is_none());
    let round = |at: Vec2| {
        let points = (0..8).filter(move |_| radius > 0.0).map(move |k| at + Vec2::from_angle(k as f32 * FRAC_PI_4) * radius);
        std::iter::once(at).chain(points).map(move |p| p.extend(mid).xzy())
    };
    // (the same place twice, of one that goes nowhere, is looked at once)
    round(to).chain(Some(from).filter(|f| *f != to).into_iter().flat_map(round)).filter(open)
        .filter_map(|p| a.ray_of(p, Vec3::Y, reach, ship, Body::Player)).map(|(up, _)| mid + up).reduce(f32::min)
}

/// The place next to `at` that has a floor of the ship's (`ship`, as `ceiling` has it) under it, at the same height, for what goes off
/// close to one of its leaning walls: straight down from there is the wall, too steep for a floor (`FLOOR_NORMAL`), and whoever
/// looks for the ground goes on through it, to what lies outside. It is moved off such a face, the way that faces, a little at a
/// time until a floor is the first thing under it. `at` itself over a floor, where nothing of the ship is under it, and where
/// moving finds none before the next wall: over the back of a round thing that stands at one.
pub fn over_a_floor(a: &Arena, ship: u32, at: Vec3) -> Vec3 {
    /// How far down the look goes: more than a room is high (the troop ship's engine room, 8.4 m).
    const DOWN: f32 = 15.0;
    /// How far it is moved at a time (m), and how often at the most: 3 m, more than a wall leans out over its foot (the troop
    /// ship's over its wells, 1.9 m).
    const STEPS: (f32, usize) = (0.1, 30);
    let mut over = at;
    for _ in 0..STEPS.1 {
        let steep = a.ray_of(over, Vec3::NEG_Y, DOWN, ship, Body::Thing).filter(|f| f.1.y < FLOOR_NORMAL);
        let Some(aside) = steep.map(|(_, n)| n.with_y(0.0).normalize_or_zero()) else { return over };
        if a.ray_of(over, aside, 2.0 * STEPS.0, ship, Body::Thing).is_some() {
            break;
        }
        over += aside * STEPS.0;
    }
    at
}

/// How far from `from` toward `to` a ball of `radius` (its middle) can go in the ship (`ship`, as `ceiling` has it): to `to`, or
/// until it touches the first face on its way, or not at all where it touches it already. Its middle stays on its side of
/// every wall so, however sharp the corner it flies into.
pub fn short_of(a: &Arena, ship: u32, from: Vec3, to: Vec3, radius: f32) -> Vec3 {
    let (Some(dir), far) = ((to - from).try_normalize(), from.distance(to)) else { return to };
    let Some((along, normal)) = a.ray_of(from, dir, far + radius, ship, Body::Thing) else { return to };
    let free = along - radius / normal.dot(-dir).max(1e-3);
    if free < far { from + dir * free.max(0.0) } else { to }
}

/// Where a ball of `radius` that moves from `from` to `to` (its middle) meets a face of the ship (`ship`, as `short_of`
/// has it), and that face's normal: the ball put its radius off the face, as bf_play's play_grenade.rs puts one on the
/// ground's slopes and in caves, or as far toward there as the next face lets it, in a corner (`short_of`).
pub fn bounced(a: &Arena, ship: u32, from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let dir = (to - from).try_normalize()?;
    let (along, normal) = a.ray_of(from, dir, from.distance(to) + radius, ship, Body::Thing)?;
    Some((short_of(a, ship, from, from + dir * along + normal * radius, radius), normal))
}

/// A collision material without its slide flag, for the game's own surfaces that people walk on in a ship: whoever moves on
/// one that has it is soon carried down it (bf_play's `slide`), as the troop ship's hold and ramp have it in the game.
pub fn no_slide(material: u8) -> u8 {
    material & !MATERIAL_SLIDE
}
