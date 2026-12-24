//! The troop ship with rooms inside (#983, its first part: the ship parked, its rooms walked through):
//! what Reloaded builds from the player's own files where `BF_TROOP_SHIP` parks one
//! (bf_play's play_troop_ship.rs). viewer/docs/maps/troop-ship.md has the whole of it.
//!
//!  - **The game's ship** is the compound archetype `SHIP` of e10 and sdm_e10: a hull with its legs down
//!    and a ramp on a hinge. Inside it has one space, the hold at the ramp: a corridor with a slope, a
//!    landing and an end wall that is a picture of a door. Its windscreen is painted on. The rooms
//!    here (a back room behind that door, galleries beside the hold, a gunner's room in the nose, stairs,
//!    a crew room and a cockpit) are Reloaded's own, designed for #983 and approved by the product
//!    owner; the parked ships of the levels stay as the game has them.
//!  - **What is taken from the player's files when the ship is built**: the hull's and the ramp's meshes
//!    and collision surfaces. The hull's skin gives the rooms' walls and ceilings their shape
//!    (`skin::Skin`), and none of the game's shape is kept in the code.
//!  - **What is done to the hull's mesh** (`Ship::build`), told apart by its welded pieces: the biggest
//!    is the skin, drawn whole but for the windscreen's middle plate, which becomes glass, with the
//!    skin round it drawn from inside as well. The piece the door's picture belongs to has the hold in it: its
//!    ceiling comes down to 8.66 m (the game's is at 9.42, over the upper deck's floor) and its door's
//!    two inner leaves slide behind the outer ones. Everything else that passes through a room (the
//!    tail boom's front end, the legs' arms, pipes: all hidden inside the skin) is cut away there
//!    (`clip`).
//!  - **Collision**: the game's own surfaces, cut the same way where they pass through a room (the hull's
//!    are coarser than its drawn skin and stand as much as half a metre inside it), the skin as it is drawn
//!    where the cockpit looks out (`OUTLOOK`), and the rooms' faces (`rooms`), all of it one body, open at the
//!    ramp; and a blocker beside it, for people alone: the rails, and upright walls where the hull's lean out
//!    (`rooms::Rooms::hold`) and round what stands in the rooms (`props`).
//!
//!  - **How it stands**: on its feet, as the levels' own do (`GROUND`), leaning with the ground under them
//!    (`stand`), its ramp turned down until its foot meets the ground (`ramp_turn`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_4;

use bevy::math::{IVec3, Quat, Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use crate::arena::{Arena, Body};
use crate::bf::character::{Game, Geoset};
use crate::bf::collision::MATERIAL_SLIDE;
use crate::bf::weapon::WeaponModel;

pub mod clip;
pub mod props;
pub mod rooms;
pub mod skin;
#[cfg(test)]
mod tests;

use clip::{fan, less, less_all, within, Cell, Half, Vertex};
use rooms::{Face, Rooms, Stops, DOOR, HOLD_END};
use skin::Skin;

/// The level whose archive the ship is read from: the smaller of the two that have it.
pub const SHIP_LEVEL: &str = "sdm_e10";
/// The ship's compound archetype: its hull (the part "root") and its ramp (`RAMP_PART`).
pub const SHIP: u32 = 0x1E50_B5E0;
/// The ramp's part, on a hinge under the hold's front (its joint's parent-point and axis are the file's).
pub const RAMP_PART: u32 = 0xEAD7_D953;
/// Where the ground is (y) when the ship stands on its feet: the undersides of its landing pads are at -0.94 in
/// its collision and those of its nose wheels at -0.98. Under the pads of the levels' four ships (e10's and
/// sdm_e10's) it is at -0.89, -0.78, -0.76 and -0.44 on the average, as uneven as it lies. Reloaded's own: the
/// feet less than a hand's breadth in the ground.
pub const GROUND: f32 = -0.9;
/// How far over the lowest corner of the hull's collision (m) a corner still belongs to what the ship stands on
/// (`feet`): its landing pads' undersides and its nose wheels', which are 4 cm apart.
const FOOT: f32 = 0.1;
/// The most the ramp is turned down (rad, 29 degrees), however low the ground lies. Reloaded's own.
const RAMP_MOST: f32 = 0.5;

/// The hull's materials that are told apart: the door's picture, the windscreen's two untextured
/// corners, and the painted side, which the windscreen's middle is drawn with.
const DOOR_PICTURE: u32 = 0x15CC_2D16;
const GLASS: u32 = 0xECC9_E978;
const PAINT: u32 = 0xEA6C_B22F;
/// The hull's materials the rooms are drawn with: the one of the hold's own walls (texture h_f2f22203) and
/// the one of the hull's trim (texture h_ff111bc0).
pub const WALL_MATERIAL: u32 = 0xF165_E395;
pub const TRIM_MATERIAL: u32 = 0xF3A6_5FC0;

/// The hold as the game has it: its walls 1.78 m from the middle, between the end over the ramp and the
/// end wall with the door, up to 9.42. A triangle of the door's piece that lies within these is the
/// hold's; the rest of the piece is the hull's underside.
const HOLD: (Vec3, Vec3) = (Vec3::new(-1.8, 2.2, -13.6), Vec3::new(1.8, 9.5, 2.8));
/// The hold's ceiling here (m): under the upper deck's floor.
pub const HOLD_CEILING: f32 = 8.66;
/// Where the windscreen's middle plate is: the painted triangles that lie within these.
const PANE: (Vec3, Vec3) = (Vec3::new(-2.1, 9.6, -15.0), Vec3::new(2.1, 11.0, -12.0));
/// The skin that is also drawn from inside, seen from the cockpit over its dash: what reaches over this
/// height and in front of this length.
const LINING: (f32, f32) = (8.4, -11.5);
/// Where the cockpit looks out: a box round its dash, its windscreen and the skin round it, inside of what LINING takes
/// in. The game's collision lies as much as half a metre inside the drawn skin there: part of it is cut away with the
/// cockpit, where a shot would fly out of the ship, and the rest would stop one in the air over the dash. In this box
/// what stops is the skin itself, as it is drawn (`solid`).
const OUTLOOK: (Vec3, Vec3) = (Vec3::new(-4.0, 9.35, -15.6), Vec3::new(4.0, 11.6, -12.0));
/// How far a leaf of the open door is slid aside (its own width less 2 cm) and back, behind the outer one.
const LEAF_SLID: Vec2 = Vec2::new(0.747, 0.05);
/// The world material of the rooms' faces: HOLLOW_METAL (WMAT_HOLLOW_METAL, 2 in the name table at
/// 0x4082e4), as the hold's own.
const HOLLOW_METAL: u8 = 2;

/// The triangles one of the game's materials is drawn on, and whether its geoset is flagged for the
/// indoor light (`Geoset::indoor`).
#[derive(Clone, Debug)]
pub struct Sheet {
    pub material: u32,
    pub indoor: bool,
    pub tris: Vec<[Vertex; 3]>,
}

/// The ship built: what is drawn, by what lights it, and what it collides with (corners in the ship's
/// frame, with their world material). The ramp isn't in it: it is the game's own, posed by its joint.
pub struct Ship {
    /// the game's hull seen from outside
    pub hull: Vec<Sheet>,
    /// the game's hold, its ceiling lowered and its door open
    pub hold: Vec<Sheet>,
    /// the skin round the windscreen from inside
    pub lining: Vec<Sheet>,
    /// the windscreen's middle plate
    pub pane: Vec<[Vertex; 3]>,
    /// the rooms
    pub faces: Vec<Face>,
    /// the whole ship's collision but the ramp's
    pub solid: Vec<([Vec3; 3], u8)>,
    /// what holds people alone (`rooms::Stops::People`): its rails and the like, a blocker as the levels' objects
    /// have
    pub blocker: Vec<([Vec3; 3], u8)>,
    /// how wide the hull is inside, which the rooms were shaped by
    pub skin: Skin,
}

/// A drawn triangle of the hull's mesh: its corners, wound to face along their normals, and its geoset.
struct Triangle {
    corners: [Vertex; 3],
    geoset: usize,
}

impl Triangle {
    /// Whether all of it lies in the box.
    fn in_box(&self, (lo, hi): (Vec3, Vec3)) -> bool {
        self.corners.iter().all(|c| c.at.cmpge(lo).all() && c.at.cmple(hi).all())
    }
}

/// The triangles of `geosets`, each wound to face along its corners' normals (as level_scene.rs winds a
/// mesh it draws).
fn triangles(geosets: &[Geoset]) -> Vec<Triangle> {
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
/// when a chain of shared corners joins them (the same place to the millimetre).
fn pieces(tris: &[Triangle]) -> Vec<usize> {
    let mut numbers: HashMap<IVec3, usize> = HashMap::new();
    let mut joined: Vec<usize> = vec![];
    fn root(joined: &mut [usize], mut a: usize) -> usize {
        while joined[a] != a {
            joined[a] = joined[joined[a]];
            a = joined[a];
        }
        a
    }
    let corners: Vec<[usize; 3]> = tris.iter().map(|t| t.corners.map(|c| {
        let next = numbers.len();
        let n = *numbers.entry((c.at * 1000.0).round().as_ivec3()).or_insert(next);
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

/// An empty sheet for each of `geosets`, in their order: what `Ship::build` puts the triangles in.
fn sheets(geosets: &[Geoset]) -> Vec<Sheet> {
    geosets.iter().map(|g| Sheet { material: g.material, indoor: g.indoor, tris: vec![] }).collect()
}

impl Ship {
    /// The ship from the hull's drawn geosets and its collision surface, both in the ship's frame. An error
    /// says what the mesh lacks: it isn't the troop ship's.
    pub fn build(geosets: &[Geoset], surface: &[([Vec3; 3], u8)]) -> Result<Ship, String> {
        let tris = triangles(geosets);
        let piece = pieces(&tris);
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        piece.iter().for_each(|&p| *sizes.entry(p).or_default() += 1);
        // (the biggest; of two as big the lower number, so it is the same one every time)
        let outer = sizes.iter().max_by_key(|(&p, &n)| (n, std::cmp::Reverse(p))).map(|(&p, _)| p).ok_or("the hull has no triangles")?;
        let material = |t: &Triangle| geosets[t.geoset].material;
        let hold_piece = tris.iter().zip(&piece).find(|(t, _)| material(t) == DOOR_PICTURE).map(|(_, &p)| p).ok_or("the hull has no door")?;
        let skin = Skin::of(&tris.iter().zip(&piece).filter(|(_, &p)| p == outer).map(|(t, _)| t.corners.map(|c| c.at)).collect::<Vec<_>>());
        let rooms = Rooms::of(&skin);
        let (mut hull, mut hold, mut lining, mut pane) = (sheets(geosets), sheets(geosets), sheets(geosets), vec![]);
        for (t, &p) in tris.iter().zip(&piece) {
            let put = |to: &mut Vec<Sheet>, shape: &[Vertex]| to[t.geoset].tris.extend(fan(shape));
            if p == hold_piece && t.in_box(HOLD) {
                hold_parts(&t.corners, material(t) == DOOR_PICTURE).iter().for_each(|s| put(&mut hold, s));
            } else if p != outer {
                less_all(&t.corners, &rooms.cells).iter().for_each(|s| put(&mut hull, s));
            } else if material(t) == GLASS || (material(t) == PAINT && t.in_box(PANE)) {
                pane.push(t.corners);
            } else {
                put(&mut hull, &t.corners);
                if t.corners.iter().any(|c| c.at.y > LINING.0) && t.corners.iter().any(|c| c.at.z < LINING.1) {
                    let [a, b, c] = t.corners.map(|c| Vertex { normal: -c.normal, ..c });
                    put(&mut lining, &[a, c, b]);
                }
            }
        }
        let drawn = |s: Vec<Sheet>| s.into_iter().filter(|s| !s.tris.is_empty()).collect();
        let blocker = rooms.solid(Stops::People).map(|t| (t, HOLLOW_METAL)).collect();
        let lining: Vec<Sheet> = drawn(lining);
        let outlook = lining.iter().flat_map(|s| &s.tris).chain(&pane).map(|t| t.map(|c| c.at));
        let solid = solid(surface, &rooms, outlook);
        Ok(Ship { hull: drawn(hull), hold: drawn(hold), lining, pane, solid, blocker, faces: rooms.faces, skin })
    }
}

/// A triangle of the hold as it is drawn here: the ceiling brought down to HOLD_CEILING, a wall cut off
/// there, and the door's picture (`door`) opened: its two inner leaves slid aside and back.
fn hold_parts(corners: &[Vertex; 3], door: bool) -> Vec<Vec<Vertex>> {
    if corners.iter().all(|c| c.at.y > HOLD_CEILING) {
        return vec![corners.map(|c| Vertex { at: c.at.with_y(HOLD_CEILING), ..c }).to_vec()];
    }
    let below = |d: f32| Half { n: Vec3::Y, d };
    let wall = within(corners, &[below(HOLD_CEILING)]);
    if wall.is_empty() || !door {
        return if wall.is_empty() { vec![] } else { vec![wall] };
    }
    let (half, _, top) = DOOR;
    let mut out = less(&wall, &door_way());
    for side in [1.0, -1.0] {
        let across = Vec3::X * side;
        let leaf = within(&wall, &[below(top), Half { n: -across, d: 0.0 }, Half { n: across, d: half }]);
        if !leaf.is_empty() {
            out.push(leaf.iter().map(|c| Vertex { at: c.at + across * LEAF_SLID.x + Vec3::Z * LEAF_SLID.y, ..*c }).collect());
        }
    }
    out
}

/// The ship as the player's files have it (`SHIP`): its model with the two parts told apart, and their
/// collision surfaces, each in its own part's frame.
pub struct Files {
    model: WeaponModel,
    hull: usize,
    ramp: usize,
    hull_surface: Vec<([Vec3; 3], u8)>,
    ramp_surface: Vec<([Vec3; 3], u8)>,
}

impl Files {
    /// The ship out of `game`, which holds a level that has it (`SHIP_LEVEL`). An error says what is missing.
    pub fn read(game: &Game) -> Result<Files, String> {
        let model = WeaponModel::load(game, SHIP)?;
        let ramp = model.parts.iter().position(|p| p.name == RAMP_PART).ok_or("the troop ship has no ramp")?;
        let hull = (0..model.parts.len()).find(|&i| i != ramp).ok_or("the troop ship has no hull")?;
        let surface = |i: usize| model.parts[i].physics.map(|p| game.collision(p)).filter(|s| !s.is_empty());
        let hull_surface = surface(hull).ok_or("the troop ship's hull has no collision")?;
        let ramp_surface = surface(ramp).ok_or("the troop ship's ramp has no collision")?;
        Ok(Files { model, hull, ramp, hull_surface, ramp_surface })
    }

    /// The ship with its rooms (`Ship::build`).
    pub fn build(&self) -> Result<Ship, String> {
        Ship::build(&self.model.parts[self.hull].geosets, &self.hull_surface)
    }

    /// What it stands on: the hull's collision corners at the undersides of its landing pads and its nose wheels.
    pub fn feet(&self) -> Vec<Vec3> {
        let corners = || self.hull_surface.iter().flat_map(|(t, _)| *t);
        let lowest = corners().map(|p| p.y).fold(f32::MAX, f32::min);
        corners().filter(|p| p.y < lowest + FOOT).collect()
    }

    /// The ramp's meshes, in its own frame.
    pub fn ramp_sheets(&self) -> Vec<Sheet> {
        let geosets = &self.model.parts[self.ramp].geosets;
        let mut out = sheets(geosets);
        triangles(geosets).into_iter().for_each(|t| out[t.geoset].tris.push(t.corners));
        out
    }

    /// The ramp's frame in the ship's when it is turned `down` (rad) on its hinge from where the file has it (closed).
    pub fn ramp_at(&self, down: f32) -> Transform {
        let (at, turn) = self.model.chain_pose(|part| if part == RAMP_PART { down } else { 0.0 })[self.ramp];
        Transform::from_translation(at).with_rotation(turn)
    }

    /// The ramp's collision in the ship's frame when it is turned `down`, without its slide flag (`no_slide`).
    pub fn ramp_solid(&self, down: f32) -> Vec<([Vec3; 3], u8)> {
        let at = self.ramp_at(down);
        self.ramp_surface.iter().map(|&(t, material)| (t.map(|p| at.transform_point(p)), no_slide(material))).collect()
    }

    /// The ramp's foot in the ship's frame when it is turned `down`: the lowest corner of its collision.
    pub fn ramp_foot(&self, down: f32) -> Vec3 {
        self.ramp_solid(down).into_iter().flat_map(|(t, _)| t).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(Vec3::ZERO)
    }
}

/// Where a ship stands whose feet are at `feet` in its own frame: over `at` (x, z), turned `yaw` (rad,
/// counterclockwise from above; its nose toward -z at 0), leaning with the ground under it. That is the plane
/// that passes nearest to `ground`'s heights under the feet (least squares), GROUND high in the ship's frame.
/// The levels' ships lean so too, about 4 degrees with theirs.
pub fn stand(at: Vec2, yaw: f32, feet: &[Vec3], ground: impl Fn(Vec2) -> f32) -> Transform {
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
    Transform::from_translation(Vec3::new(at.x, height, at.y) - rotation * (Vec3::Y * GROUND)).with_rotation(rotation)
}

/// How far the ramp is turned down (rad) for its foot to meet the ground: the least turn that takes `foot`
/// (its foot's place at a turn) down to the height `ground` has there. The game's own clip stops at 0.279 (16
/// degrees, viewer/docs/maps/doors-and-gates.md), where the foot hangs 0.4 to 1 m over the ground under the
/// levels' ships: nobody could walk up it. On level ground this comes to 0.39 (22 degrees).
pub fn ramp_turn(foot: impl Fn(f32) -> Vec3, ground: impl Fn(Vec3) -> f32) -> f32 {
    (0..100).map(|k| RAMP_MOST * k as f32 / 100.0).find(|&turn| { let p = foot(turn); p.y <= ground(p) }).unwrap_or(RAMP_MOST)
}

/// The lowest face of the ship (`ship`, its number in the arena: `Arena::with_piece`) over a body of `radius` that goes from
/// `from` to `to` (x, z), its middle at height `mid`: straight up from there at its axis and at eight points round it, the
/// first of the ship's faces each look meets within `reach`. (With four round it a lamp passed between two of them, and the
/// head that rose beside it was pushed out of it through the next wall; between eight nothing as wide as that reaches in by
/// more than 3 cm.) A point with one of the faces in front of it, seen from where the body is, is left out: the move isn't
/// swept yet, and its look would go up inside what the body stands against and meet the top of that from below (a jump beside
/// the power plant ended in the air).
pub fn ceiling(a: &Arena, ship: u32, from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    // (and one within 2 cm of a face, as those of a body that touches a wall are)
    const CLOSE: f32 = 0.02;
    let middle = from.extend(mid).xzy();
    let open = |p: &Vec3| (*p - middle).try_normalize().is_none_or(|way| a.ray_of(middle, way, middle.distance(*p) + CLOSE, ship, Body::Player).is_none());
    let round = (0..8).filter(|_| radius > 0.0).map(|k| Vec2::from_angle(k as f32 * FRAC_PI_4) * radius);
    std::iter::once(Vec2::ZERO).chain(round).map(|d| (to + d).extend(mid).xzy()).filter(open)
        .filter_map(|p| a.ray_of(p, Vec3::Y, reach, ship, Body::Player)).map(|(up, _)| mid + up).reduce(f32::min)
}

/// How far from `from` toward `to` a ball of `radius` (its middle) can go in the ship (`ship`, as `ceiling` has it): to `to`, or until it touches the first face on its way, or not at all where it touches it
/// already. Its middle stays on its side of every wall so, however sharp the corner it flies into.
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

/// A collision material without its slide flag. The hold's and the ramp's surfaces have it in the game, where
/// whoever moves on them is soon carried down them (bf_play's `slide`); what people walk through here
/// has none. The hull's outside keeps it: nobody stands on the roof.
pub fn no_slide(material: u8) -> u8 {
    material & !MATERIAL_SLIDE
}

/// The way through the open door, out of the end wall's picture.
fn door_way() -> Cell {
    let (half, _, top) = DOOR;
    Cell::of_box(Vec3::new(-half, 0.0, HOLD_END - 0.5), Vec3::new(half, top, HOLD_END + 0.5))
}

/// The ship's collision: the hull's own surface cut where it passes through a room (the hold's without its
/// slide flag, `no_slide`), the skin where the cockpit looks out as it is drawn (`outlook`, in place of the
/// game's in OUTLOOK), the hold's ceiling where it is here, and the rooms' solid faces.
fn solid(surface: &[([Vec3; 3], u8)], rooms: &Rooms, outlook: impl Iterator<Item = [Vec3; 3]>) -> Vec<([Vec3; 3], u8)> {
    let (lo, hi) = HOLD;
    let replaced = [Cell::of_box(lo.with_y(HOLD_CEILING), hi), Cell::of_box(OUTLOOK.0, OUTLOOK.1)];
    let both_ways = |t: [Vec3; 3]| [t, [t[0], t[2], t[1]]];
    let mut out: Vec<([Vec3; 3], u8)> = outlook.flat_map(both_ways).map(|t| (t, HOLLOW_METAL | MATERIAL_SLIDE)).collect();
    for (t, material) in surface {
        let held = t.iter().all(|p| p.cmpge(lo).all() && p.cmple(hi).all());
        let material = if held { no_slide(*material) } else { *material };
        for left in less_all(t, &replaced).iter().flat_map(|p| less_all(p, &rooms.cells)) {
            out.extend(fan(&left).map(|t| (t, material)));
        }
    }
    let ceiling = [(lo.x, lo.z), (hi.x, lo.z), (hi.x, hi.z), (lo.x, hi.z)].map(|(x, z)| Vec3::new(x, HOLD_CEILING, z));
    out.extend(fan(&ceiling).flat_map(both_ways).chain(rooms.solid(Stops::All)).map(|t| (t, HOLLOW_METAL)));
    out
}
