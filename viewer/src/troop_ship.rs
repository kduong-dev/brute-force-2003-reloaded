//! The troop ship with rooms inside (#983, its first part: the ship parked, its rooms walked through):
//! what Reloaded builds from the player's own files where `BF_TROOP_SHIP` parks one
//! (bf_play's play_troop_ship.rs). viewer/docs/maps/troop-ship.md has the whole of it. What of it another ship can use is in
//! `crate::ship_rooms`; what is this ship's alone is here.
//!
//!  - **The game's ship** is the compound archetype `SHIP` of e10 and sdm_e10: a hull with its legs down
//!    and a ramp on a hinge. Inside it has one space, the hold at the ramp: a corridor with a slope, a
//!    landing and an end wall that is a picture of a door. Its windscreen is painted on. The rooms
//!    here (a back room and an engine room behind that door, galleries beside the hold, a gunner's room in the nose, stairs,
//!    a crew room with a balcony over the engine room, and a cockpit) are Reloaded's own, designed for #983 and approved by the
//!    product owner; the parked ships of the levels stay as the game has them.
//!  - **What is taken from the player's files when the ship is built**: the hull's and the ramp's meshes
//!    and collision surfaces. The hull's skin gives the rooms' walls and ceilings their shape
//!    (`Skin`), and none of the game's shape is kept in the code.
//!  - **What is done to the hull's mesh** (`Ship::build`), told apart by its welded pieces: the biggest
//!    is the skin, all of the ship but its tail, drawn whole but for the windscreen's middle plate, which becomes glass, with the
//!    skin round it drawn from inside as well. The piece the door's picture belongs to has the hold in it: its
//!    ceiling comes down under the upper deck's floor (`rooms::hold_ceilings`; the game's is at 9.42) and its door's
//!    two inner leaves slide behind the outer ones. Two more pieces go on behind the skin's stern plate, their front ends inside it
//!    (`Hull`). Whatever passes through a room (those front ends, the stern plate, the legs' arms, pipes: all hidden inside the
//!    hull) is cut away there (`clip`).
//!  - **Collision**: the game's own surfaces, cut the same way where they pass through a room (the hull's
//!    are coarser than its drawn skin and stand as much as half a metre inside it), the skin as it is drawn
//!    where the cockpit looks out (`OUTLOOK`), and the rooms' faces (`rooms`), all of it one body, open at the
//!    ramp; and a blocker beside it, for people alone: the rails, and upright walls where the hull's lean out
//!    (`Walls::hold`) and round what stands in the rooms (`props`).
//!
//!  - **How it stands**: on its feet, as the levels' own do (`GROUND`), leaning with the ground under them
//!    (`stand`), its ramp turned down until its foot meets the ground (`ramp_turn`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use std::collections::HashMap;

use bevy::math::{Vec2, Vec3};
use bevy::transform::components::Transform;

use crate::bf::character::{Game, Geoset};
use crate::bf::collision::MATERIAL_SLIDE;
use crate::bf::weapon::WeaponModel;
use crate::ship_rooms::clip::{area, fan, less, less_all, within, Cell, Half, Vertex};
use crate::ship_rooms::ramp::{lead_in, sides, turn, Ramp};
use crate::ship_rooms::seats::Window;
use crate::ship_rooms::skin::{Places, Skin, Stretches};
use crate::ship_rooms::walls::{Face, Stops};
use crate::ship_rooms::{no_slide, pieces, sheets, triangles, Sheet, Triangle, HOLLOW_METAL, WINDOW_GLASS};

pub mod engine_room;
pub mod props;
pub mod rooms;
#[cfg(test)]
mod tests;

use rooms::{hold_ceilings, Paint, Rooms, DOOR, HOLD_END, HOLD_STEP};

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
/// The least the ramp is turned down (rad) for people to get up it, as far as it is checked (`tests`): 16 degrees, where the game's own clip
/// stops (`ramp_turn`). And the most, 29 degrees, however low the ground lies. Reloaded's own.
pub const RAMP_TURNS: (f32, f32) = (0.279, 0.5);
/// Where the hull's underside ends beside the opening that the ramp goes up through, on the right side: toward the nose and toward the
/// tail. On the left side it is the same, mirrored. Two corners of the hull's collision surface, and the straight edge between them of
/// one long flat face: toward the nose the opening is narrower than the hold, whose walls are 1.78 m from the middle all along.
const BELLY_EDGE: [Vec3; 2] = [Vec3::new(1.25, 2.23, -22.13), Vec3::new(1.78, 2.36, -4.9)];

/// The hull's material with the picture of the door on it: the hold's end wall.
const DOOR_PICTURE: u32 = 0x15CC_2D16;
/// The hull's material without a picture, which the windscreen's two corners have.
const GLASS: u32 = 0xECC9_E978;
/// The hull's material with the painted side on it, which the windscreen's middle is drawn with.
const PAINT: u32 = 0xEA6C_B22F;
/// The material of the hold's own walls (texture h_f2f22203), which the rooms' walls and floors have too.
pub const WALL_MATERIAL: u32 = 0xF165_E395;
/// The material of the hull's trim (texture h_ff111bc0), which the rooms' has too.
pub const TRIM_MATERIAL: u32 = 0xF3A6_5FC0;

/// The hold as the game has it: its walls 1.78 m from the middle, between the end over the ramp and the
/// end wall with the door, up to 9.42. A triangle of the door's piece that lies within these is the
/// hold's; the rest of the piece is the hull's underside.
const HOLD: (Vec3, Vec3) = (Vec3::new(-1.8, 2.2, -13.6), Vec3::new(1.8, 9.5, 2.8));
/// Where the windscreen's middle plate is: the painted triangles that lie within these.
const PANE: (Vec3, Vec3) = (Vec3::new(-2.1, 9.6, -15.0), Vec3::new(2.1, 11.0, -12.0));
/// What the pilot looks out through: that plate, from the front corners of its foot to the front edge of the cockpit's ceiling, which is before its top, and
/// as far to the sides as its upper corners are. Measured on the ship as it is drawn, which `tests` does again.
pub const WINDOW: Window = Window { foot: (9.7, -14.6), top: (10.55, -12.05), side: (0.85, -12.05) };
/// The skin that is also drawn from inside, seen from the cockpit over its dash: what reaches over this
/// height and in front of this length.
const LINING: (f32, f32) = (8.4, -11.5);
/// Where the cockpit looks out: a box round its dash, its windscreen and the skin round it, inside of what LINING takes
/// in. The game's collision lies as much as half a metre inside the drawn skin there: part of it is cut away with the
/// cockpit, where a shot would fly out of the ship, and the rest would stop one in the air over the dash. In this box
/// what stops is the skin itself, as it is drawn (`solid`).
const OUTLOOK: (Vec3, Vec3) = (Vec3::new(-4.0, 9.35, -15.6), Vec3::new(4.0, 11.6, -12.0));
/// At which heights the hull's skin is measured inside (`Skin::of`): the first (m), the step, how many. From under the main deck to
/// over the roof (it spans 2.3 to 12.3). Reloaded's own.
const HEIGHTS: Places = (2.5, 0.05, 201);
/// At which lengths, the same way: from the nose's tip to where the skin is last whole from the deck to the roof (its stern's plate
/// leans from 7.0 at the roof to 7.35 at the deck). Reloaded's own.
const LENGTHS: Places = (-24.0, 0.1, 311);
/// The same behind that, where the lower stern and the tail boom make the hull: to where the lower stern has its sides from the floor
/// up (its rear wall climbs to 10.82, 6.3 to 6.6 up under the boom, `engine_room::REAR`).
const STERN: Places = (7.1, 0.1, 39);
/// The same behind that, where the boom alone does: over the engine's bed (`engine_room::BED`).
const TAIL: Places = (10.7, 0.1, 39);
/// How far out on both sides (m) a piece reaches that makes the hull there. The others that go back past the skin's end, pipes and
/// fins, stand on one side of the middle or reach out less.
const SIDES: f32 = 2.0;
/// The biggest piece's triangles that lie wholly behind this (z) are its stern plate and the end of its roof, inside the other two:
/// they are cut away in the rooms as all else is.
const STERN_PLATE: f32 = 6.95;
/// Where the wall across the tail boom stands that closes it behind the main engine (z): 5 cm behind the end of its bed's own.
const TAIL_WALL: f32 = engine_room::BED.1 + 0.05;
/// How far a leaf of the open door is slid aside (its own width less 2 cm) and back, behind the outer one.
pub const LEAF_SLID: Vec2 = Vec2::new(0.747, 0.05);

/// The ship built: what is drawn, by what lights it, and what it collides with (corners in the ship's
/// frame, with their world material). The ramp isn't in it: it is the game's own, posed by its joint.
pub struct Ship {
    /// the game's hull seen from outside
    pub hull: Vec<Sheet>,
    /// the game's hold, its ceiling lowered and its door open
    pub hold: Vec<Sheet>,
    /// The two halves of the original door picture at the seam, positive x first (#1043).
    pub leaves: [Vec<Sheet>; 2],
    /// the skin round the windscreen from inside
    pub lining: Vec<Sheet>,
    /// the windscreen's middle plate
    pub pane: Vec<[Vertex; 3]>,
    /// the rooms
    pub faces: Vec<Face<Paint>>,
    /// the whole ship's collision but the ramp's
    pub solid: Vec<([Vec3; 3], u8)>,
    /// what holds people alone (`Stops::People`): its rails and the like, a blocker as the levels' objects
    /// have
    pub blocker: Vec<([Vec3; 3], u8)>,
    /// how wide the hull is inside, which the rooms were shaped by
    pub skin: Stretches,
}

/// The welded pieces of the hull's mesh that make its outside where the rooms are (`pieces`' numbers), told apart by their size and
/// where they are, as the mesh names none.
struct Hull {
    /// the biggest, the skin of all the ship but its tail
    body: usize,
    /// behind it, from the belly up to 10.7 m: the lower stern
    stern: usize,
    /// over that and out behind it: the tail boom
    boom: usize,
}

impl Hull {
    /// The three among the pieces (`piece`) of `tris`. An error says what is missing.
    fn of(tris: &[Triangle], piece: &[usize]) -> Result<Hull, String> {
        let mut found: HashMap<usize, (usize, Vec3, Vec3)> = HashMap::new();
        for (t, &p) in tris.iter().zip(piece) {
            let (n, lo, hi) = found.entry(p).or_insert((0, Vec3::MAX, Vec3::MIN));
            *n += 1;
            t.corners.iter().for_each(|c| (*lo, *hi) = (lo.min(c.at), hi.max(c.at)));
        }
        // (the biggest; of two as big the lower number, so it is the same one every time)
        let body = found.iter().max_by_key(|(&p, f)| (f.0, std::cmp::Reverse(p))).map(|(&p, _)| p).ok_or("the hull has no triangles")?;
        let end = LENGTHS.0 + LENGTHS.1 * (LENGTHS.2 - 1) as f32;
        let mut behind: Vec<(f32, usize)> = found.iter().filter(|(&p, (_, lo, hi))| p != body && lo.z < end && hi.z > end && lo.x < -SIDES && hi.x > SIDES).map(|(&p, f)| (f.2.z, p)).collect();
        behind.sort_by(|a, b| a.0.total_cmp(&b.0));
        match behind[..] {
            [(_, stern), (_, boom)] => Ok(Hull { body, stern, boom }),
            _ => Err(format!("the hull goes on behind its skin in {} pieces, not in 2", behind.len())),
        }
    }

    /// How wide the ship is inside, in its three stretches. (In the two behind, each of the pieces has the other's end inside it, which
    /// the rooms cut away.)
    fn skin(&self, tris: &[Triangle], piece: &[usize]) -> Stretches {
        let of = |wanted: &[usize], lengths: Places| {
            Skin::of(&tris.iter().zip(piece).filter(|(_, p)| wanted.contains(p)).map(|(t, _)| t.corners.map(|c| c.at)).collect::<Vec<_>>(), HEIGHTS, lengths)
        };
        Stretches(vec![of(&[self.body], LENGTHS), of(&[self.stern, self.boom], STERN).whole(), of(&[self.boom], TAIL).whole()])
    }
}

impl Ship {
    /// The ship from the hull's drawn geosets and its collision surface, both in the ship's frame. An error
    /// says what the mesh lacks: it isn't the troop ship's.
    pub fn build(geosets: &[Geoset], surface: &[([Vec3; 3], u8)]) -> Result<Ship, String> {
        let tris = triangles(geosets);
        let piece = pieces(&tris, 1000.0);
        let pieces = Hull::of(&tris, &piece)?;
        let material = |t: &Triangle| geosets[t.geoset].material;
        let hold_piece = tris.iter().zip(&piece).find(|(t, _)| material(t) == DOOR_PICTURE).map(|(_, &p)| p).ok_or("the hull has no door")?;
        let skin = pieces.skin(&tris, &piece);
        let rooms = Rooms::of(&skin);
        let (mut hull, mut hold, mut lining, mut pane) = (sheets(geosets), sheets(geosets), sheets(geosets), vec![]);
        let mut leaves = [sheets(geosets), sheets(geosets)];
        for (t, &p) in tris.iter().zip(&piece) {
            let put = |to: &mut Vec<Sheet>, shape: &[Vertex]| to[t.geoset].tris.extend(fan(shape));
            if p == hold_piece && t.in_box(HOLD) {
                hold_parts(&t.corners, material(t) == DOOR_PICTURE, |i, leaf| put(&mut leaves[i], leaf)).iter().for_each(|s| put(&mut hold, s));
            } else if p != pieces.body || t.corners.iter().all(|c| c.at.z > STERN_PLATE) {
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
        for (geoset, t) in tail_wall(tris.iter().zip(&piece).filter(|(_, &p)| p == pieces.boom).map(|(t, _)| t)) {
            hull[geoset].tris.push(t);
        }
        let drawn = |s: Vec<Sheet>| s.into_iter().filter(|s| !s.tris.is_empty()).collect();
        let blocker = rooms.solid(Stops::People).map(|t| (t, HOLLOW_METAL)).collect();
        let lining: Vec<Sheet> = drawn(lining);
        let skin_there = lining.iter().flat_map(|s| &s.tris).map(|t| (t, HOLLOW_METAL | MATERIAL_SLIDE));
        let outlook = skin_there.chain(pane.iter().map(|t| (t, WINDOW_GLASS))).map(|(t, material)| (t.map(|c| c.at), material));
        let solid = solid(surface, &rooms, outlook);
        Ok(Ship { hull: drawn(hull), hold: drawn(hold), leaves: leaves.map(drawn), lining, pane, solid, blocker, faces: rooms.faces, skin })
    }

    /// What the AI has to know of its ramp when the ship stands at `at` and the ramp's collision is `solid` there
    /// (`Files::ramp_solid`).
    pub fn ramp(&self, solid: &[([Vec3; 3], u8)], at: Transform) -> Option<Ramp> {
        Ramp::of(solid, GROUND, at, self.faces.iter().flat_map(|f| &f.points).copied())
    }
}

/// The wall across the tail boom behind the main engine, seen from the tail, by the geoset that each of its triangles is drawn with:
/// the boom is open underneath at its rear end, and what stood in the way of a look in there is cut away with the rooms. From the
/// boom's middle out to its skin (`boom`, the piece's triangles) all round, and with that one's own picture, 0.35 times a metre as
/// the rooms' big walls have theirs.
fn tail_wall<'a>(boom: impl Iterator<Item = &'a Triangle>) -> Vec<(usize, [Vertex; 3])> {
    let cut = |t: &Triangle| {
        // (where its sides pass the wall's plane: two of them, or none)
        let sides = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (t.corners[a].at, t.corners[b].at));
        let mut met = sides.into_iter().filter(|(a, b)| (a.z < TAIL_WALL) != (b.z < TAIL_WALL)).map(|(a, b)| a.lerp(b, (TAIL_WALL - a.z) / (b.z - a.z)));
        Some((t.geoset, met.next()?, met.next()?))
    };
    let edge: Vec<(usize, Vec3, Vec3)> = boom.filter_map(cut).collect();
    let middle = edge.iter().map(|e| (e.1 + e.2) / 2.0).sum::<Vec3>() / edge.len().max(1) as f32;
    let corner = |at: Vec3| Vertex { at, normal: Vec3::Z, uv: Vec2::new(at.x, -at.y) * 0.35 };
    edge.into_iter().map(|(geoset, a, b)| {
        let (a, b) = if (a - middle).cross(b - middle).z > 0.0 { (a, b) } else { (b, a) };
        (geoset, [middle, a, b].map(corner))
    }).collect()
}

/// A triangle of the hold as it is drawn here: the ceiling brought down to the two heights it has here (`hold_ceilings`), a wall cut off
/// there. Keep the two moving halves of the door picture separate from the fixed surround.
fn hold_parts(corners: &[Vertex; 3], door: bool, mut save: impl FnMut(usize, &[Vertex])) -> Vec<Vec<Vertex>> {
    let ([high, low], below) = (hold_ceilings(), |d: f32| Half { n: Vec3::Y, d });
    let mut out = vec![];
    for (ceiling, part) in [(high, Half { n: Vec3::Z, d: HOLD_STEP }), (low, Half { n: Vec3::NEG_Z, d: -HOLD_STEP })] {
        let part = within(corners, &[part]);
        // (all of it over the ceiling is the game's own, but for what a wall has left up there, which is flat then)
        let shape = if part.iter().all(|c| c.at.y > ceiling) { part.iter().map(|c| Vertex { at: c.at.with_y(ceiling), ..*c }).collect() } else { within(&part, &[below(ceiling)]) };
        if shape.len() > 2 && area(&shape).length() > 1e-5 {
            out.push(shape);
        }
    }
    if !door {
        return out;
    }
    // (the door is all behind the step)
    let (half, _, top) = DOOR;
    out.into_iter().flat_map(|wall| {
        for (i, side) in [1.0, -1.0].into_iter().enumerate() {
            let across = Vec3::X * side;
            let leaf = within(&wall, &[below(top), Half { n: -across, d: 0.0 }, Half { n: across, d: half }]);
            if leaf.len() >= 3 { save(i, &leaf); }
        }
        less(&wall, &door_way())
    }).collect()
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

/// What the ramp has for people alone when its collision is `ramp` (`Files::ramp_solid`), in the ship's frame: what keeps them out of
/// its sides (`ramp::sides`) and leads them up it into the hold (`ramp::lead_in`).
pub fn ramp_walls(ramp: &[([Vec3; 3], u8)]) -> Vec<([Vec3; 3], u8)> {
    [sides(ramp, GROUND), lead_in(ramp, GROUND, BELLY_EDGE)].concat()
}

/// How far the ramp is turned down (rad) for its foot to meet the ground: the least turn that takes `foot`
/// (its foot's place at a turn) down to the height `ground` has there. The game's own clip stops at 0.279 (16
/// degrees, viewer/docs/maps/doors-and-gates.md), where the foot hangs 0.4 to 1 m over the ground under the
/// levels' ships: nobody could walk up it. On level ground this comes to 0.39 (22 degrees).
pub fn ramp_turn(foot: impl Fn(f32) -> Vec3, ground: impl Fn(Vec3) -> f32) -> f32 {
    turn(foot, ground, RAMP_TURNS.1)
}

/// The way through the open door, out of the end wall's picture.
fn door_way() -> Cell {
    let (half, _, top) = DOOR;
    Cell::of_box(Vec3::new(-half, 0.0, HOLD_END - 0.5), Vec3::new(half, top, HOLD_END + 0.5))
}

/// The ship's collision: the hull's own surface cut where it passes through a room (the hold's without its
/// slide flag, `no_slide`; the hull's outside keeps it: nobody stands on the roof), the skin and the windscreen where the
/// cockpit looks out as they are drawn (`outlook`, in place of the game's in OUTLOOK), the hold's ceiling at the two heights
/// it has here, and the rooms' solid faces.
fn solid(surface: &[([Vec3; 3], u8)], rooms: &Rooms, outlook: impl Iterator<Item = ([Vec3; 3], u8)>) -> Vec<([Vec3; 3], u8)> {
    let (lo, hi) = HOLD;
    // (from the hold's front to the step in its ceiling, and from there to its end)
    let [front, back] = hold_ceilings().map(|y| (lo.with_y(y), hi));
    let ceilings = [(front.0, front.1.with_z(HOLD_STEP)), (back.0.with_z(HOLD_STEP), back.1)];
    let replaced = [ceilings[0], ceilings[1], OUTLOOK].map(|(lo, hi)| Cell::of_box(lo, hi));
    let both_ways = |t: [Vec3; 3]| [t, [t[0], t[2], t[1]]];
    let mut out: Vec<([Vec3; 3], u8)> = outlook.flat_map(|(t, material)| both_ways(t).map(|t| (t, material))).collect();
    for (t, material) in surface {
        let held = t.iter().all(|p| p.cmpge(lo).all() && p.cmple(hi).all());
        let material = if held { no_slide(*material) } else { *material };
        for left in less_all(t, &replaced).iter().flat_map(|p| less_all(p, &rooms.cells)) {
            out.extend(fan(&left).map(|t| (t, material)));
        }
    }
    for (lo, hi) in ceilings {
        let ceiling = [lo, lo.with_x(hi.x), hi.with_y(lo.y), lo.with_z(hi.z)];
        out.extend(fan(&ceiling).flat_map(both_ways).map(|t| (t, HOLLOW_METAL)));
    }
    out.extend(rooms.solid(Stops::All).map(|t| (t, HOLLOW_METAL)));
    out
}
