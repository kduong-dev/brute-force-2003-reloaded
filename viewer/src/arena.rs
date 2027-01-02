//! A level as solid ground and walls, indexed by 2 m cell: the game's own collision surfaces
//! (objects-<lvl>.ipn, see bf::collision) of the terrain blocks, the invisible blockers (a hinter
//! among them a wall to the AI's characters alone, `Mover`, #292; a blocker of either kind meets
//! a character's body and nothing else: grenades, ragdolls, pickups, missiles, shots and decals
//! pass through, `Body`, #298) and the placed objects' parts (door leaves switch off while
//! open). Each triangle keeps its material:
//! the world-material id, the slide flag and the indoor flag; and the placed object it's part
//! of, if any (what the crosshair's centre ray is on, `ray_object`; whether the floor is indoors,
//! `floor_kind`). A level without collision data falls back to the
//! drawn triangles (cut-outs left out). Used to stand characters on the ground (or on objects'
//! floors), sweep their moves against the walls and take them out of a rock (`move_body`,
//! `out_of_rock`, #285), push other bodies out of walls, cast shots, settle pickups and keep the
//! follow camera out of walls (`hull_triangles`, `convex_meet`: its wedge, play_camera.rs).
//!
//! A triangle faces the way its winding does (`Tri::front`), and the game meets it from that side
//! only; most of the data's come twinned, so they block both ways (`BodyShape`, #285), but for a
//! rock's faces that face into it (`Tri::inner`), which are neither floors nor walls.
//!
//! Liquids (lava, sludge, toxic waste, water: placed objects of class h_04366a6a) have a
//! collision volume under their surface (a box for most); it isn't solid: characters wade and
//! sink through it to the bed. `liquid_at` tells how deep under a surface a point is, and
//! `liquid_inside` whether it's in a liquid's volume (#152). A liquid made movable (#625: the map
//! editor's selection moves one) is read from its copy where it is now (`Arena::liquid_tris`).
//!
//! Pickups (weapon / inventory objects and items) are placed at their spawn height in the level
//! file (the game lets them fall); `settle_pickups` drops them onto the surface below.
//!
//! Breakable objects (game objects with hit points, `Game::shootable`, #263: those with a debris
//! list, `Game::breakable`, break) are numbered in level object order: shots on their collision
//! find them (`ray_breakable`), their own triangles and their level blocker (`<blocker
//! object-instance>`) block until they're broken (`set_broken`), and the game objects they leave
//! behind (the missile rack's stand) are put in from the start, blocking only once they're
//! broken. One without a debris list dies (`set_dead`) and stays as it is. The turrets
//! (`turret-object`, #475) are numbered with them. Every object's parts are placed through their
//! whole joint chains (`WeaponModel::load`, #483: one level deep, the human turret's barrels stood
//! 1 m low, m09_b's AA gun's 5.4 m too far along -z and m08_b's dish's skin and struts 17 m low).
//!
//! A spawn-trigger's template (its h_1299668b) isn't in the world: the trigger takes it out as it
//! links (FUN_000dfe90), so it adds nothing here. (The tutorial's Tex template put a surface
//! 1.7 m above the ground where his spawn stands him, #220.) Nor does any character placement
//! (`character-object`): a character's body is its own physics object, not part of the static
//! collision (#230; m09_a's squad started on their own placements' bodies, 0.8-1.3 m up, and
//! stepped off them, and e34's enemies left surfaces where they stood).
//!
//! The test tools' scenery (#185, play_testscenery.rs) joins the map's collision as it's placed
//! (`Arena::place`): a piece's own triangles, solid like a placed object's, under an object number
//! of its own past the level's (#622, as the editor's turrets and stands have), which the map
//! editor moves it by and takes it out by when it's deleted (`movable`, `take_out`). The flat test
//! floor has no arena until then; placing a solid one gives it an arena of its flat ground
//! (`Arena::flat`, a plane at the floor's height everywhere, counted as terrain) with the pieces
//! on it.
//!
//! A placed object can move as the game runs (#553, `Arena::movable`, `Arena::move_object`; the
//! vehicles' machinery, #552): its bodies (its parts', its level blocker's, a breakable one's
//! remains) leave the static index, which isn't rebuilt (their triangles stay in it, left out by
//! `solid`), and copies of them follow the transform set each frame (`Moving`). Every query looks
//! through those copies beside the static triangles, so the object's walls, floors, blocker and
//! shootable faces are where it is drawn; a character standing on it is carried by its move
//! (`carry`, the game's platform carry). Nothing moves until something asks: a map where nothing
//! moves runs the queries it ran before, but for a relaxed load of the `moves` flag for each
//! static triangle a query tests (`solid`) and one for its moving pass (`movers`).

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard};

/// How finely a shot's path is looked along for a liquid's surface (m).
const LIQUID_STEP: f32 = 0.25;
/// How much farther (m) than the first face a ray meets a face met from its front may be and
/// still count as the one struck (`Arena::ray_material`): the twins' distances differ by their
/// rounding only. The demo's.
const FRONT_SLACK: f32 = 0.01;

use bevy::math::{Mat4, Vec2, Vec3};
use bevy::transform::components::Transform;

use crate::bf::character::{Game, LiquidType, H_LIQUID_OBJECT, OBJECT_GAME};
use crate::bf::collision::{MATERIAL_ID, MATERIAL_SLIDE};
use crate::bf::hash::h;
use crate::bf::level::{Level, HINTER_PID};
use crate::bf::weapon::WeaponModel;
use crate::level_scene::{visible, CUTOUT_TYPES};

const CELL: f32 = 2.0;
/// Surfaces at least this level (normal y) are floors; steeper ones are walls. The game counts
/// a contact as ground within 65 degrees of up (cos 65, set up at 0x30c440 in default.xbe).
pub const FLOOR_NORMAL: f32 = 0.422_618_26;
/// A terrain triangle whose normal's y is under this is taken as upright (a wall face, not
/// ground to fall down: `slope_below`): about 87 degrees. The demo's.
const SLOPE_UPRIGHT: f32 = 0.05;
/// Pickup element: weapon and inventory objects, and the level's item spawns (h_1d1d4f05).
const PICKUP_ITEM: u32 = 0x1D1D_4F05;

#[derive(Clone, Copy)]
struct Tri {
    v: [Vec3; 3],
    /// facing up (floors), or sideways for walls
    n: Vec3,
    /// the way it faces by its winding, (v1 - v0) x (v2 - v0) (unit): its front, the one side the
    /// game's sweep meets it from (FUN_001516c0 makes the normal so, FUN_00152d20 leaves out a
    /// triangle whose plane has the body behind it). A lone triangle of Ipion's data comes with a
    /// twin facing the other way (`BodyShape`), so most faces block from both sides
    front: Vec3,
    /// met from either side whatever its winding: the drawn triangles of a level without
    /// collision data (`model_tris`), whose winding is the renderer's
    two_sided: bool,
    /// the second of a twin pair (the same corners wound the other way, `BodyShape`): left out
    /// where crossings of a body's surface are counted (`Arena::inside`), so a face counts once
    duplicate: bool,
    /// facing into its own body's solid (`Arena::new_body`, #285): the twin of a rock's face that
    /// faces in, as the twin of its underside faces up inside it. Neither a floor nor a wall: the
    /// game's sweep never lets a body into a rock to meet one from its front (FUN_00153810), and
    /// the demo's met one put a body in a rock (stood on, at a rock's foot) or held it there
    inner: bool,
    /// the twin facing down of a floor that is stood on (its twin faces up and isn't `inner`):
    /// it faces into the ground under the floor. Its plane is tested at the body's middle, as a
    /// ceiling's (`WallSection::base`, the demo's rule)
    floor_back: bool,
    terrain: bool,
    /// collision material: world-material id (low 5 bits), MATERIAL_SLIDE and MATERIAL_INDOOR
    material: u8,
    /// a door leaf's: the door's index (its triangles don't count while it's open)
    door: Option<u32>,
    /// a liquid's surface (index into `liquids`): not solid
    liquid: Option<u32>,
    /// a breakable object's (its index, see `breakable`) and whether it blocks once broken (what
    /// it leaves behind) or until then (the object itself)
    piece: Option<(u32, bool)>,
    /// the placed object it's part of (its index in `Level::objects`; past them, a piece, turret or
    /// stand the map editor put down, `next_object`): its own parts' triangles and its level
    /// blocker's (`<blocker object-instance>`); None for the terrain, a blocker of no object and
    /// what a broken object leaves behind (`ray_object`)
    object: Option<u32>,
    /// one of a level's blockers (`<blocker physics-id ...>`, the invisible walls round its
    /// objects): only a character's body meets it (`Body`, #298); the follow camera's wedge and
    /// the shots pass through it (`hull_triangles`, `ray_shot`)
    blocker: bool,
    /// a blocker of physics-id 6 (PID_HINTER, `bf::level::HINTER_PID`, #292): a wall to the
    /// characters the AI moves, not to one a player controls (FUN_0012cd10's sweep filter), so
    /// it's met only when the query asks for it (`Mover::Ai`). sdm_e13's band round its lava
    /// shore is one: it held the player at the shore
    hinter: bool,
    /// the physics body it stands for (`Arena::ray_shot`): one per terrain block, per placed
    /// object, per blocker, per broken object's remains and per piece the test tools put down.
    /// A single-hit query meets a body once, at its nearest face; the multi-hit ray meets each
    /// face it crosses (`Arena::ray_shot_all`, #287); and a bolt that passes through an object
    /// leaves that body out of its next sweep (FUN_00225440's +0x40)
    body: u32,
    /// the map editor's volume ground's (#714, bf_play's play_editor_volume.rs `Arena::shape_volume`):
    /// terrain met from its front alone, which faces the air, ceilings and overhangs among it
    volume: bool,
}

/// What a shot's ray met in the world (`Arena::ray_shot`): how far along, the struck triangle's
/// normal (facing back along the ray), its world material (`ray_material`'s), whether it's the
/// terrain (the static world: the ray result's kind 1, FUN_000dd8e0 for a body of PID 2,
/// TERRAIN) or an object's body (kind 2, PID 0: every placed object's parts, a broken object's
/// remains, the test tools' pieces), its body (`Tri::body`) and the breakable object it is, if
/// it's one.
#[derive(Clone, Copy, Debug)]
pub struct ShotHit {
    pub t: f32,
    pub normal: Vec3,
    pub material: u8,
    pub terrain: bool,
    pub body: u32,
    pub breakable: Option<usize>,
}

pub struct Arena {
    cells: HashMap<(i32, i32), Vec<u32>>,
    tris: Vec<Tri>,
    /// the level's start points (position, facing yaw): a character placed on one faces down its
    /// `<ORIENTATION>`'s -z, the frame's third column negated, as the place call turns it
    /// (FUN_001159c0: its look point 100 m along minus char+0x5c4 / +0x5d0 / +0x5dc, read at
    /// 0x115a15, 0x115a07 and 0x1159f9; the decompiler's +0x5e8 / +0x5f4 / +0x600 are off; the cover
    /// points' facing and the spawn-triggers' are the same, bf/level.rs `CoverPoint::facing`,
    /// play_triggers.rs `yaw_of`). Before #852's test round this took +z, so every character
    /// started on a start point turned half round. todo/dm-bots' takes show the -z yaw's views:
    /// D1 mp1's two starts looking down their corridors to the carved walls at +x, F1b mp4's the
    /// hill and the bush, S1 sdm_e34's start_point00 the rocky path to the ruin (menu.md's record)
    pub starts: Vec<(Vec3, f32)>,
    /// each start point's name (`Placement::name`), in `starts`' order: what the game looks a
    /// start point up by (FUN_0008b130), a squad deathmatch's team points among them
    /// (`start_point<team><member>`, FUN_000884b0: play_bots.rs `TEAM_POINTS`)
    pub start_names: Vec<u32>,
    /// doors in level object order (as `level_scene::spawn_level` returns them): open or not
    doors: Vec<AtomicBool>,
    /// the placed liquids' types
    liquids: Vec<LiquidType>,
    /// breakable objects, in level object order: broken or not
    broken: Vec<AtomicBool>,
    /// breakable objects, in level object order: dead or not (their hit points run out: broken
    /// for one with a debris list, still standing for one without, #263)
    dead: Vec<AtomicBool>,
    /// breakable objects, in level object order: taken out of the world or not (the end of a
    /// break's countdown, FUN_0015ae30 -> FUN_000db3e0, or a destroyer-trigger, #308): what
    /// the effects and lamps hung on an object go with
    gone: Vec<AtomicBool>,
    /// level object index -> its breakable index
    breakable_of: HashMap<usize, u32>,
    /// the flat test floor's ground: a plane at this height under every point, terrain (an
    /// arena made for the flat floor when the test tools put scenery on it, `Arena::flat`); not
    /// where the map editor's ground is (`flat_at`), nor anywhere on a map that ends at its ground
    /// (`plane`, #674)
    flat: Option<f32>,
    /// the bodies numbered so far (`Tri::body`); the flat floor's ground is body FLAT_BODY
    bodies: u32,
    /// each body's triangles (a range of `tris`: a body's are added together, `new_body`)
    spans: Vec<(u32, u32)>,
    /// each body: whether its faces close round a solid (`shell`), so that a point can be inside
    /// it (`inside`): no edge left open, a twin pair counted once, and no door leaf or liquid
    /// among them (part of it would come and go). #285: e34's, e40's and the tutorial's rocks
    solid_shell: Vec<bool>,
    /// whether any triangle belongs to a placed object (`Tri::object`): a level's objects (found
    /// once, at the end of `new`) or what the map editor put on the flat floor, a turret
    /// (`with_turret`) or a piece of scenery with collision (`with_piece`, #622). A flag, since
    /// `has_objects` is asked every frame (the crosshair's ray) and by each sight ray (#538's review).
    has_objects: bool,
    /// the object number the next thing put in takes (`place`, `place_turret`, #622): past every
    /// level object's (`new` starts it at the level's count; the flat floor's at 0), so the map
    /// editor's pieces, turrets and stands each have one of their own that nothing of the level's
    /// is taken for, and #553's moves find their bodies by it (`movable`)
    next_object: u32,
    /// per body (`Tri::body`): taken out of the static index because its object moves (#553,
    /// `movable`) or is gone for good (`take_out`, #622): its triangles there are left out
    /// (`solid`), its copies in `moving`, if any, stand in
    detached: Vec<AtomicBool>,
    /// whether any object moves (`moving` has one) or has been taken out (`take_out`): only then
    /// does a query look at `detached` and through `moving`, so a map where nothing moves pays this
    /// flag's load, for each static triangle a query tests (`solid`) and once for its moving pass
    /// (`movers`)
    moves: AtomicBool,
    /// the placed objects that move (#553, `Moving`), each with its triangles where it is now
    moving: RwLock<Vec<Moving>>,
    /// the map editor's ground on the flat test floor (#194, `GroundGrid`), with its first triangle
    /// and its body: the flat floor's plane isn't under it (`flat_at`)
    ground: Option<(GroundGrid, u32, u32)>,
    /// the cells of the map editor's ground cut out of it (#692, bf_play's Cut brush): a flag a cell,
    /// cell (i, j) at `j cells + i` (`cells^2` of them with a ground, none without), and how many are
    /// set. A hole's two triangles stay in `tris` at their places (`reshape_ground` finds a cell's
    /// there) but are out of the cells' index (`cells`), so no query meets them: nothing stands on,
    /// comes down on or is shot at a hole, and nothing is under it (`over_hole`, `over_void`)
    ground_holes: Vec<bool>,
    holes: u32,
    /// the cells of the map editor's ground its volume ground has taken over (#714, bf_play's
    /// play_editor_volume.rs): a flag a cell, as `ground_holes`, and how many are set. Their two
    /// triangles are out of the index as a hole's are (a cell's are met where it's neither a hole nor
    /// taken, `cut_cells`, `take_cells`), but there's ground there: the volume's faces (`volume`)
    /// draw and meet it, so it isn't the void (`over_hole` and `over_void` don't count it)
    ground_taken: Vec<bool>,
    taken: u32,
    /// the volume ground's faces (#714, `shape_volume`), chunk by chunk (by the chunk's place, in
    /// chunks of bf_play's play_editor_volume.rs): each chunk's slots in `tris` (`Slots`), a body of
    /// their own
    volume: HashMap<(i32, i32, i32), Slots>,
    /// whether the map ends where the map editor's ground does (#674): a map made with the editor's
    /// CREATE LEVEL (bf_play's bare floor, #309) is its ground and nothing round it, so the flat
    /// floor's plane is nowhere (`plane`): past the ground's edge nothing is met, stood on or come
    /// down on, and what goes over it falls (`edge`, `past_edge`). Set by `set_ground`, and only
    /// with a ground
    ends_at_ground: bool,
    /// the map editor's pools on the flat test floor (#186, `PoolVolume`): the place of the first
    /// one's liquid in `liquids` (theirs are the last) and their bodies, one each
    pools: Option<(u32, Vec<u32>)>,
}

/// A chunk of the map editor's volume ground (#714, bf_play's play_editor_volume.rs) in the arena's
/// triangles (`Arena::shape_volume`): its body (its span, `Arena::spans`, the faces it has now, from
/// `first`) and how many slots of `tris` from `first` it holds, `cap`: those past its span hold
/// nothing (`Arena::blank`: out of the index, not terrain), room for a remesh that grows, so a
/// stroke's frame writes a chunk's faces where they were and the other triangles keep their places.
/// A remesh that outgrows them takes new slots at the end, and leaves the old ones blank.
#[derive(Clone, Copy, Debug)]
struct Slots {
    body: u32,
    first: u32,
    cap: u32,
}

/// A pool of the map editor's (#186, bf_play's play_editor_pools.rs) as the arena takes it: a liquid
/// of the levels' kinds in a volume of its own, closed as every level liquid's collision is
/// (`Arena::liquid_inside`): its outline round it in turn (x, z; convex), from its surface's height
/// `top` down to `bottom`, and its liquid's type.
#[derive(Clone, Debug)]
pub struct PoolVolume {
    pub outline: Vec<Vec2>,
    pub top: f32,
    pub bottom: f32,
    pub liquid: LiquidType,
}

impl PoolVolume {
    /// Its faces: the top and the bottom each a fan round the outline's middle, a side a quad of
    /// two triangles an edge of the outline. Closed: each edge is two faces'.
    fn faces(&self) -> Vec<[Vec3; 3]> {
        let n = self.outline.len();
        let mid = self.outline.iter().copied().sum::<Vec2>() / n.max(1) as f32;
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        let mut out = Vec::with_capacity(4 * n);
        for i in 0..n {
            let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
            out.push([at(mid, self.top), at(a, self.top), at(b, self.top)]);
            out.push([at(mid, self.bottom), at(b, self.bottom), at(a, self.bottom)]);
            out.push([at(a, self.bottom), at(b, self.bottom), at(b, self.top)]);
            out.push([at(a, self.bottom), at(b, self.top), at(a, self.top)]);
        }
        out
    }
}

/// The map editor's ground (#194, bf_play's play_editor_ground.rs): a square grid of heights on the
/// flat test floor, `cells` a side `spacing` m apart, its least corner (x, z) at `origin`; its
/// heights row by row along x, the rows along z (`(cells + 1)^2` of them, vertex (i, j) at
/// `j (cells + 1) + i`). Its collision is terrain (`Tri::terrain`), one body, as a level's terrain
/// block is: two triangles a cell, facing up by their winding (`cell_tris`), added cell by cell
/// along x then z, so cell (i, j)'s are at `first + 2 (j cells + i)` and are made again in place as
/// it's sculpted (`Arena::shape_ground`). One-sided, where a level's terrain comes twinned: nothing
/// stands under it, and its slopes steeper than 65 degrees are met from the low side (a wall) and
/// left from the high side (a drop), as a level's are. The flat floor's plane isn't under it
/// (`Arena::flat_at`); the editor holds its edge at the plane's height, so the two meet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundGrid {
    pub origin: Vec2,
    pub spacing: f32,
    pub cells: u32,
}

/// The world material of the map editor's ground's triangles (#194): the flat floor's, 0, without
/// the slide flag (MATERIAL_SLIDE), so the 50-degree slide of slide-flagged terrain doesn't start on
/// it; the 65-degree wall (FLOOR_NORMAL) and the 0.5 m step do. The demo's: no data says which of
/// the levels' terrain triangles carry the flag (e34's 10462 of its 15480).
const GROUND_MATERIAL: u8 = 0;

impl GroundGrid {
    /// How many vertices a side: `cells + 1`.
    pub fn side(&self) -> usize {
        self.cells as usize + 1
    }

    /// Its extent seen from above: its least and its greatest (x, z).
    pub fn bounds(&self) -> (Vec2, Vec2) {
        (self.origin, self.origin + Vec2::splat(self.spacing * self.cells as f32))
    }

    /// Whether (x, z) is inside it, not on its edge (where the flat floor's plane meets it at its
    /// own height).
    pub fn covers(&self, x: f32, z: f32) -> bool {
        let (lo, hi) = self.bounds();
        x > lo.x && x < hi.x && z > lo.y && z < hi.y
    }

    /// Vertex (i, j) at height `y`.
    pub fn point(&self, i: usize, j: usize, y: f32) -> Vec3 {
        Vec3::new(self.origin.x + i as f32 * self.spacing, y, self.origin.y + j as f32 * self.spacing)
    }

    /// Cell (i, j)'s two triangles from `heights`: corners (i, j), (i, j+1), (i+1, j) and (i+1, j),
    /// (i, j+1), (i+1, j+1), each facing up by its winding ((v1 - v0) x (v2 - v0)); the drawn mesh
    /// splits its cells the same way (play_editor_ground.rs).
    pub fn cell_tris(&self, heights: &[f32], i: usize, j: usize) -> [[Vec3; 3]; 2] {
        let s = self.side();
        let p = |i: usize, j: usize| self.point(i, j, heights[j * s + i]);
        [[p(i, j), p(i, j + 1), p(i + 1, j)], [p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)]]
    }

    /// The cell (x, z) is in, if it's on the grid (its edge too): its floor along each axis, the last
    /// cell's on the far edge. None on a grid of no cells.
    pub fn cell_at(&self, x: f32, z: f32) -> Option<(usize, usize)> {
        let (lo, hi) = self.bounds();
        if self.cells == 0 || x < lo.x || x > hi.x || z < lo.y || z > hi.y {
            return None;
        }
        let n = self.cells as usize;
        let (fx, fz) = ((x - self.origin.x) / self.spacing, (z - self.origin.y) / self.spacing);
        Some(((fx.floor() as usize).min(n - 1), (fz.floor() as usize).min(n - 1)))
    }

    /// The ground's height at (x, z) by `heights`, on the plane of the triangle under it
    /// (`cell_tris`'s), if (x, z) is on the grid: what its collision gives there. None on a grid of
    /// no cells, which has no surface (the editor never makes one and #188's map file loader refuses
    /// one, bf_play's play_editor_ground.rs `check`; the cell's place below took one away from none),
    /// and over a hole (#692: `holes`, a flag a cell, `j cells + i`, its cell one; an empty list, no
    /// holes), which has none either (`Arena::over_hole`).
    pub fn height_at(&self, heights: &[f32], holes: &[bool], x: f32, z: f32) -> Option<f32> {
        let (i, j) = self.cell_at(x, z)?;
        let n = self.cells as usize;
        if holes.get(j * n + i).copied().unwrap_or(false) {
            return None;
        }
        let fx = (x - self.origin.x) / self.spacing;
        let fz = (z - self.origin.y) / self.spacing;
        let (u, v) = (fx - i as f32, fz - j as f32);
        let s = self.side();
        let h = |i: usize, j: usize| heights[j * s + i];
        Some(if u + v <= 1.0 {
            h(i, j) + u * (h(i + 1, j) - h(i, j)) + v * (h(i, j + 1) - h(i, j))
        } else {
            h(i + 1, j + 1) + (1.0 - u) * (h(i, j + 1) - h(i + 1, j + 1)) + (1.0 - v) * (h(i + 1, j) - h(i + 1, j + 1))
        })
    }
}

/// How far (m) outside a moving object's box (`Moving::lo`, `hi`) a query still looks at its
/// triangles: past the rounding of their corners and the slack `height_on` gives a floor's edge
/// (1e-4 of a triangle's size). The demo's.
const MOVING_SLACK: f32 = 0.05;

/// A placed object whose collision follows it as it moves (#553, `Arena::movable`): its bodies
/// (its parts', its level blocker's, `<blocker object-instance>`, and a breakable one's remains)
/// copied out of the static index (where `Arena::detached` leaves them out) and moved from where
/// the arena put them (`rest`, the object's placement in the level) to where the object is now
/// (`at`). Every query looks through these copies beside the static triangles, with the same
/// tests, so the object is solid, stood on, met by the AI's sweep and shot where it's drawn
/// (bf_play's play_moving.rs). The game moves no type-2 object by itself (FUN_001590a0 keeps types
/// 2, 0x1a and 0x1f off the world's list of moving objects), and its queries take every
/// collidable object in its current pose (the camera's wedge, todo/126 answers.md Q8): this is
/// the demo's, for the vehicles (#552) and whatever else sets an object's transform as it runs.
#[derive(Clone)]
struct Moving {
    /// the placed object: its index in `Level::objects`, or past them what the map editor put down
    /// (a scenery piece, `Arena::place`, #622; a turret or a stand, `Arena::place_turret`, #623)
    object: u32,
    /// its breakable number (`Arena::breakable`), if it has hit points: once that is broken
    /// (`Arena::set_broken`) it moves no more (`Arena::move_object`), so what it leaves behind
    /// stays where it broke
    breakable: Option<usize>,
    /// its bodies (`Tri::body`)
    bodies: Vec<u32>,
    /// whether they're a liquid's (`Tri::liquid`, #625): the liquid queries look through its copies
    /// (`Arena::liquid_tris`), the others pass its faces by as they pass a liquid's in the static
    /// index (`Arena::live`)
    liquid: bool,
    /// its placement when the arena put its triangles in: the level's, or where the map editor put
    /// it down
    rest: Mat4,
    /// its triangles as the arena put them in (at `rest`), with their flags
    base: Vec<Tri>,
    /// the twin pairs among them (places in `base`, `shell`): which of a pair is the back of a
    /// floor stood on (`Tri::floor_back`) is asked again after a move that tilts it
    twins: Vec<(u32, u32)>,
    /// its placement now
    at: Mat4,
    /// its position before its last move and whether it has moved since `Arena::settle_moves`:
    /// the platform's saved position (+0x1b0..+0x1b8, which FUN_0010ff50 reads) and its +0x1bc
    /// bit 1, which its position setters keep and its update clears (`Arena::move_object`)
    old: Vec3,
    moved: bool,
    /// its triangles where it is now (`place`), and their box
    tris: Vec<Tri>,
    lo: Vec3,
    hi: Vec3,
}

impl Moving {
    /// Its triangles put where `at` has it: `base` itself while it's where the arena put it (so
    /// an object made movable and not moved is met exactly as before), else moved by `at` x
    /// `rest`'s inverse, their normals made again from their corners (`Tri::front`, `Tri::n`, as
    /// `Arena::add` makes them) and, of each twin pair, the back of a floor stood on
    /// (`Tri::floor_back`, as `Arena::new_body` finds it: a tilt changes which faces look up). And
    /// their box.
    fn place(&mut self) {
        if self.at == self.rest {
            self.tris.clone_from(&self.base);
        } else {
            let by = self.at * self.rest.inverse();
            self.tris.clear();
            for b in &self.base {
                let v = b.v.map(|p| by.transform_point3(p));
                let front = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(b.front);
                self.tris.push(Tri { v, front, n: if front.y < 0.0 { -front } else { front }, floor_back: false, ..*b });
            }
            for &(a, b) in &self.twins {
                for (down, up) in [(a as usize, b as usize), (b as usize, a as usize)] {
                    if self.tris[up].front.y >= FLOOR_NORMAL && !self.tris[up].inner {
                        self.tris[down].floor_back = true;
                    }
                }
            }
        }
        (self.lo, self.hi) = self.tris.iter().flat_map(|t| t.v).fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(v), h.max(v)));
    }

    /// Whether its box, seen from above, meets the box (x, z) `lo`..`hi` (MOVING_SLACK wider).
    fn near(&self, lo: Vec2, hi: Vec2) -> bool {
        lo.x <= self.hi.x + MOVING_SLACK && hi.x >= self.lo.x - MOVING_SLACK && lo.y <= self.hi.z + MOVING_SLACK && hi.y >= self.lo.z - MOVING_SLACK
    }

    /// Whether its box meets the box `lo`..`hi` (MOVING_SLACK wider).
    fn meets(&self, lo: Vec3, hi: Vec3) -> bool {
        lo.cmple(self.hi + Vec3::splat(MOVING_SLACK)).all() && hi.cmpge(self.lo - Vec3::splat(MOVING_SLACK)).all()
    }

    /// Whether a ray from `origin` along `dir` passes through its box (MOVING_SLACK wider) within
    /// `max` (the slab test).
    fn on_ray(&self, origin: Vec3, dir: Vec3, max: f32) -> bool {
        let (lo, hi) = (self.lo - Vec3::splat(MOVING_SLACK), self.hi + Vec3::splat(MOVING_SLACK));
        let (mut near, mut far) = (0.0f32, max);
        for k in 0..3 {
            if dir[k].abs() < 1e-9 {
                if origin[k] < lo[k] || origin[k] > hi[k] {
                    return false;
                }
                continue;
            }
            let (a, b) = ((lo[k] - origin[k]) / dir[k], (hi[k] - origin[k]) / dir[k]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return false;
            }
        }
        true
    }
}

/// The flat test floor's ground's body (`Tri::body`, `Arena::ray_shot`): numbered past any a map
/// would use.
pub const FLAT_BODY: u32 = u32::MAX;

/// A face of the level a ragdoll's body meets (`Arena::faces_near`, #259), or a vehicle's body and
/// wheels (`Arena::faces_near_except`, #555): its corners, the way it faces (its front by its
/// winding, unit) and whether it's met from either side (a drawn triangle of a level without
/// collision data, `Tri::two_sided`); whether it's one of the level's blockers (`Tri::blocker`: the
/// wheels of bf_play's play_driving.rs roll on what a shot meets, not on a blocker's top), its
/// world-material id (`Tri::material`'s low bits, MATERIAL_ID; 0 for the flat floor's ground), and
/// the door whose leaf it is, by its number for `Arena::set_door_open` (`Tri::door`): a body a placed
/// door has shut on lies through that door's (#725, play_ragdoll.rs `Ragdoll::through`).
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub v: [Vec3; 3],
    pub n: Vec3,
    pub two_sided: bool,
    pub blocker: bool,
    pub material: u8,
    pub door: Option<u32>,
}

/// Who a character's sweep moves (`Arena::move_body`, `Arena::clear`, #292): FUN_0012cd10 builds
/// the sweep's filter and passes by it (0x12d113-0x12d1c5). Its filter leaves out the bodies of
/// the PID kinds 1, 3, 5, 6 and 7 (+0x10c = 0xea) and the objects of types 17, 19, 20, 22 and 24
/// (+0x110 = 0x15a0000: effects, inventory items, weapons, liquids, grenades); for a character no
/// player controls it takes the hinters (kind 6) back in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mover {
    /// a character a player controls (the world's +0xbec player record's +0x24 flag 2,
    /// FUN_00112800's test; bf_play's `Player::controlled`): the level's hinters (`Tri::hinter`)
    /// don't hold it, and its move is swept in 4 passes (0x3c05dc)
    Player,
    /// one the AI moves (a follower, an enemy, another member's cutscene walk; the controlled
    /// character's own cutscene walk stays `Player`, whether or not the game's hold clears the
    /// player slot's flag): the hinters hold it (unless its brain's +0x3c4 has bit 12, set while
    /// its route jumps between world points, FUN_00026520: the demo's squad walks routes since
    /// #335, but takes no jumps), and it's swept in 3 passes (0x12d183)
    Ai,
}

impl Mover {
    /// The controlled character's or the AI's (bf_play's `Player::controlled`).
    pub fn of(controlled: bool) -> Mover {
        if controlled { Mover::Player } else { Mover::Ai }
    }

    /// How many times its move is swept on after it meets a wall (`Arena::move_body`):
    /// FUN_00153810's passes, its context's +0xb4: 4 for a character a player controls
    /// (0x3c05dc, 0x12d1b3), 3 for the AI's (0x12d183). What's left after the last is dropped.
    fn passes(self) -> usize {
        match self {
            Mover::Player => 4,
            Mover::Ai => 3,
        }
    }

    /// Whether a wall of this triangle holds it: a hinter only the AI.
    fn meets(self, t: &Tri) -> bool {
        !t.hinter || self == Mover::Ai
    }

    /// The body its floor queries are for (`Body`): a character the AI moves is a plain
    /// `Body::Character`, one a player controls a `Body::Player` (no hinter under its feet, #341).
    pub fn body(self) -> Body {
        match self {
            Mover::Player => Body::Player,
            Mover::Ai => Body::Character,
        }
    }
}

/// Whose body a floor or wall query is for, as the level's invisible blockers (`Tri::blocker`:
/// the bodies of PID_BLOCKER and PID_HINTER, a hinter among them) take it (#298). Ipion's pair
/// table at 0x3c01e8 (FUN_00169ab0: a byte per pair of PID kinds, 0 never collide) pairs
/// PID_BLOCKER (4) and PID_HINTER (6) with PID_CHARACTER_PHANTOM (10) alone, and the one sweep
/// whose filter takes them in is a character's (FUN_0012cd10, `Mover`); the weapons' world query
/// leaves them out (FUN_000df0a0 with 0xfffffff8, `ray_shot`). Before #298 every query met them:
/// a grenade bounced off an out-of-bounds wall, a ragdoll was pushed off a hinter's band, and a
/// pickup could come to rest on a blocker's top.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    /// a character the AI moves: its sweep (`move_body`, `Mover::Ai`) and the floors that stand
    /// it, the blockers' and the hinters' among them (181 of the data's 184 hinters are upright
    /// bands with no floor, #292; the other three, m02_b's body 89 and m09_a's 39 and m09_x's 49,
    /// have faces that look up or are steep, which count as any blocker's, #338); and a
    /// character's place before it's in the world. (The demo's ragdoll of a character knocked down
    /// was this kind too, so that it stood up where its pelvis lay; the knock-down is gone, #471:
    /// a ragdoll is a dead body, `Thing`.)
    Character,
    /// a character a player controls (`Mover::Player`): the blockers' floors and walls as a
    /// `Character`'s, but never a hinter's. The game's sweep filter for the player leaves PID kind
    /// 6 out (FUN_0012cd10, `Mover`) and Ipion's pair table pairs PID_HINTER with the character
    /// phantom alone, so the player doesn't stand on a hinter's face that looks up (#341).
    Player,
    /// anything else: a grenade, a corpse's ragdoll bodies (PID_BONE), a pickup or a lying gun, a
    /// missile, a casing, a decal laid on a surface: whatever its kind, it isn't
    /// PID_CHARACTER_PHANTOM, so no blocker meets it
    Thing,
}

impl Body {
    /// Whether a query for this body meets triangle `t`: a blocker's (a hinter's among them) only
    /// a character's, and a hinter's only one the AI moves (#341).
    fn meets(self, t: &Tri) -> bool {
        match self {
            Body::Character => true,
            Body::Player => !t.hinter,
            Body::Thing => !t.blocker,
        }
    }
}

/// A move goes into a contact when its direction's dot product with the contact's normal is
/// under this (FUN_00152d20: the move's direction normalised by FUN_00039410, against the
/// contact's +0x30, with 0x3c0280, -0.01): a wall it grazes or leaves doesn't hold it.
const SWEEP_ENTERS: f32 = -0.01;
/// How far short of a wall (m) a swept body stops, so the next pass starts clear of it: the
/// demo's. (The game's stop is coarser: FUN_00152f20 steps the move in halves, its context's
/// +0xbc 2, each half tested from the pass's start, and keeps the last free one.)
const SWEEP_SKIN: f32 = 0.002;
/// Within this (m) beyond its radius a body touches a wall at a pass's start (`move_body`), so
/// the wall it stopped at last pass (SWEEP_SKIN short) still holds the rest of the move: the
/// demo's.
const SWEEP_TOUCH: f32 = 0.004;
/// A triangle whose normal's y, by its winding, is at or under this faces down: a ceiling, cos
/// 130 degrees (0x46d2f4, set up from the double 0x3a5550 at 0x30c450); between it and
/// FLOOR_NORMAL a triangle is steep (FUN_00152d20, 0x152d62-0x152d6f). The game tests a steep
/// triangle's plane at the body's base and any other's at its middle (`WallSection::base`).
/// The demo also tests the twin facing down of a floor that's stood on (`Tri::floor_back`) at
/// the middle: by the game's split that twin of a 50-65 degree slope is steep, and where the
/// slope eases ahead its plane is over the feet of a body walking up to the junction, so the
/// sweep met it there and held the body (#285's review: a 60-degree slope easing to 53, held at
/// the junction less its radius). The middle is over that plane. A rock's underside, whose twin
/// facing up is inside the rock (`Tri::inner`), keeps the game's split.
const CEILING_NORMAL: f32 = -0.642_787_6;
/// How far in front of a wall's plane (m) the body's point must be for the wall to meet it
/// (`WallSection::faces`): the demo's. The game asks only that it isn't behind (FUN_00152d20),
/// but its response leaves a body 1 mm off the ground it stands on (FUN_00151170 adds 0.001 m
/// along a ground-like contact's normal), behind the twin of that ground facing down into it.
/// The demo stands the feet on the ground's plane, where without the margin the rounding decided
/// whether that twin (steep by the game's split on a slope over 50 degrees) was met.
const PLANE_MARGIN: f32 = 0.01;
/// How far in front of a face (m) `Arena::new_body` asks whether a point is in the face's own
/// solid (`Tri::inner`): the demo's, well clear of the rounding of a rock's corners (welded to
/// the millimetre, `shell`) and well inside its thinnest part.
const INNER_OFFSET: f32 = 0.005;
/// Where on a face (barycentric weights of its corners) `Arena::new_body` asks it (`Tri::inner`):
/// its middle and two points off it, so one vertical line that runs down another face's edge
/// (crossings counted twice, `inside`) doesn't decide alone. The demo's.
const INNER_PROBES: [[f32; 3]; 3] = [[1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0], [0.6, 0.2, 0.2], [0.2, 0.6, 0.2]];
/// How far (m) a step up may take a body into a wall beside it (`Arena::clear`): the demo's. The
/// sweep leaves a body touching a wall it walks along, and where the wall leans over the slope a
/// rise of a few centimetres brings its part over the step inside the radius: without slack the
/// climb was refused at each step (#285's test, sdm_e34's outcrop h_f5270370 at (31.0, 45.4): held
/// at a 2 cm rise). The next frame's sweep pushes the overlap out (`move_body`).
const CLIMB_SLACK: f32 = 0.05;
/// How much nearer (m) the walls must be after a step up than before it for the step to have brought them nearer
/// (`Arena::rises_into`, #986): float noise on the distance to a wall the step leaves where it was, not a size of the game's.
/// Reloaded's own.
const RISE_NEARER: f32 = 1e-4;
/// How many ways out of a rock `Arena::escape` tries, evenly round: the demo's.
const ESCAPE_WAYS: usize = 32;
/// How far (m) beyond its radius past a rock's surface `Arena::escape` puts a body: the demo's.
const ESCAPE_CLEAR: f32 = 0.02;

/// What a collision body is (`Arena::body_kind`, for BF_HELD_LOG, #292): the terrain, one of the
/// level's blockers or hinters (with the placed object it belongs to, its index in
/// `Level::objects`, if any), a placed object's parts, or something else (a broken object's
/// remains, a test tool's piece).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BodyKind {
    Terrain,
    Blocker(Option<u32>),
    Hinter(Option<u32>),
    Object(u32),
    Other,
}

/// Where a body taken out of a rock goes (`Arena::escape`): its place (x, z) and the floor there
/// (the highest under its head; None for none), which its feet go on.
#[derive(Debug, PartialEq)]
pub struct Moved {
    pub at: Vec2,
    pub floor: Option<f32>,
}

/// What a body's collision triangles make (`Arena::survey`, #285): how many, their bounds, and
/// whether they close round a volume. Corners are welded to the millimetre. A triangle with a twin
/// (the same corners wound the other way) faces both ways: Ipion keeps a lone triangle as a flat
/// ledge of its two sides, and the terrain's, the blockers' and most placed objects' faces come
/// so. Closed: the faces (a twin pair counted once) leave no edge open (used by one face).
/// Wound against its neighbour: an edge whose two faces, without twins, run along it the same
/// way. The volume is signed by the winding ((v1 - v0) x (v2 - v0) out: positive), the sum over
/// the triangles of the tetrahedra they make with the bounds' centre: 0 for a twinned body.
pub struct BodyShape {
    pub body: u32,
    pub terrain: bool,
    pub blocker: bool,
    /// a blocker the player's character doesn't meet (`Tri::hinter`, #292)
    pub hinter: bool,
    /// its triangles by the way they face (their winding): floors (normal y at least
    /// FLOOR_NORMAL), steep faces looking up (SLOPE_UPRIGHT to FLOOR_NORMAL), upright ones (within
    /// SLOPE_UPRIGHT of level) and those facing down (#292's survey of the hinters)
    pub facing: [usize; 4],
    /// a liquid's surface (not solid) or a door's leaves (not solid while open)
    pub liquid: bool,
    pub door: bool,
    /// the placed object it's part of (its number, `Tri::object`: its index in `Level::objects`, or
    /// past them what the map editor put down), if any
    pub object: Option<u32>,
    pub triangles: usize,
    pub lo: Vec3,
    pub hi: Vec3,
    /// edges used by a single face (a twin pair counted once)
    pub open_edges: usize,
    /// edges used by more than two faces (a twin pair counted once)
    pub shared_edges: usize,
    /// of the untwinned faces' edges, those whose two faces run along them the same way
    pub flipped_edges: usize,
    /// triangles with a twin
    pub twins: usize,
    /// triangles facing into the body's own solid (`Tri::inner`)
    pub inner: usize,
    /// m^3, by the winding
    pub volume: f32,
    /// every corner on or behind every triangle's plane (within 1 cm), by the winding (not tried
    /// over 2000 triangles)
    pub convex: bool,
}

impl BodyShape {
    fn of(body: u32, tris: &[&Tri]) -> BodyShape {
        type Key = bevy::math::IVec3;
        let key = |v: Vec3| (v * 1000.0).round().as_ivec3();
        let (lo, hi) = tris.iter().flat_map(|t| t.v).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(l, h), v| (l.min(v), h.max(v)));
        let mid = (lo + hi) * 0.5;
        // (each face by its corners from its least, keeping the winding: a twin is the same
        // corners the other way round)
        let mut faces: HashMap<[Key; 3], u32> = HashMap::new();
        let mut volume = 0.0;
        for t in tris {
            let k = t.v.map(key);
            let first = (0..3).min_by_key(|&i| k[i].to_array()).unwrap_or(0);
            *faces.entry([k[first], k[(first + 1) % 3], k[(first + 2) % 3]]).or_default() += 1;
            let (a, b, c) = (t.v[0] - mid, t.v[1] - mid, t.v[2] - mid);
            volume += a.dot(b.cross(c)) / 6.0;
        }
        let twinned = |f: &[Key; 3]| faces.contains_key(&[f[0], f[2], f[1]]);
        let twins = faces.iter().filter(|(f, _)| twinned(f)).map(|(_, &n)| n as usize).sum();
        // (each undirected edge of the faces, a twin pair once: how many faces use it, and of the
        // untwinned how often each way)
        let mut edges: HashMap<(Key, Key), (u32, u32, u32)> = HashMap::new();
        for f in faces.keys() {
            let lone = !twinned(f);
            if !lone && f[1].to_array() > f[2].to_array() {
                continue;
            }
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                let forward = a.to_array() < b.to_array();
                let e = edges.entry(if forward { (a, b) } else { (b, a) }).or_default();
                e.0 += 1;
                if lone && forward { e.1 += 1 } else if lone { e.2 += 1 }
            }
        }
        let open_edges = edges.values().filter(|e| e.0 == 1).count();
        let shared_edges = edges.values().filter(|e| e.0 > 2).count();
        let flipped_edges = edges.values().filter(|e| e.1 > 1 || e.2 > 1).count();
        let corners: Vec<Vec3> = tris.iter().flat_map(|t| t.v).collect();
        // (not tried on big ones, the terrain's blocks: never convex)
        let convex = tris.len() <= 2000 && tris.iter().all(|t| {
            let n = (t.v[1] - t.v[0]).cross(t.v[2] - t.v[0]).normalize_or_zero();
            corners.iter().all(|&p| (p - t.v[0]).dot(n) <= 0.01)
        });
        let mut facing = [0; 4];
        for t in tris {
            let y = t.front.y;
            facing[if y >= FLOOR_NORMAL { 0 } else if y >= SLOPE_UPRIGHT { 1 } else if y > -SLOPE_UPRIGHT { 2 } else { 3 }] += 1;
        }
        BodyShape { body, terrain: tris.iter().any(|t| t.terrain), blocker: tris.iter().any(|t| t.blocker), hinter: tris.iter().any(|t| t.hinter), facing,
                    liquid: tris.iter().any(|t| t.liquid.is_some()),
                    door: tris.iter().any(|t| t.door.is_some()), object: tris.iter().find_map(|t| t.object),
                    triangles: tris.len(), lo, hi, open_edges, shared_edges, flipped_edges, twins, inner: tris.iter().filter(|t| t.inner).count(),
                    volume, convex }
    }
}

/// The current map's arena. A new map installs its own (bf_play loads maps one after another
/// in one window), and the old one is freed once nothing holds it (it was leaked, several MB a
/// map: the test tools' level switch made that add up, #116).
static ARENA: RwLock<Option<Arc<Arena>>> = RwLock::new(None);

/// The current map's arena, if it has one (a handle: hold it no longer than the frame).
pub fn arena() -> Option<Arc<Arena>> {
    ARENA.read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

/// Why a placed object can't be made movable (`Arena::movable`, #553). (A liquid could not be
/// before #625, whose queries read its copy now: `Arena::liquid_tris`.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmovable {
    /// it has no collision in the arena (its model alone can move)
    NoCollision,
}

/// Whether triangle `t`'s box, seen from above, meets the box (x, z) `lo`..`hi`: which of a
/// moving object's triangles a query over that box takes (#553; the static index takes those of
/// the cells the box covers).
fn tri_near(t: &Tri, lo: Vec2, hi: Vec2) -> bool {
    let (x0, x1) = (t.v[0].x.min(t.v[1].x).min(t.v[2].x), t.v[0].x.max(t.v[1].x).max(t.v[2].x));
    let (z0, z1) = (t.v[0].z.min(t.v[1].z).min(t.v[2].z), t.v[0].z.max(t.v[1].z).max(t.v[2].z));
    x0 <= hi.x && x1 >= lo.x && z0 <= hi.y && z1 >= lo.y
}

fn is_pickup(tag: u32) -> bool {
    tag == h("inventory-object") || tag == h("weapon-object") || tag == PICKUP_ITEM
}

/// Closest point on triangle `t` to `p` (Ericson, Real-Time Collision Detection 5.1.5).
fn closest_on_tri(p: Vec3, t: &[Vec3; 3]) -> Vec3 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return a + ab * (d1 / (d1 - d3)); }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return a + ac * (d2 / (d2 - d6)); }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// A wall (a triangle that isn't a floor, `Arena::wall_sections`) cut to the heights of a body's
/// wall test and seen from above (`Arena::move_body`, #285): the corners (x, z) of its part
/// between the heights, in order round it (a convex polygon of up to five; a segment or a point
/// for one seen edge on). The game sweeps a vertical cylinder against the whole triangle
/// (FUN_00167a80: GJK with the cylinder's rim as its support, FUN_001678a0 / FUN_00167810); the
/// cylinder meets the triangle where its circle meets this section, so the demo's sweep is a
/// circle's against it, in two dimensions.
struct WallSection {
    corners: [Vec2; 6],
    count: usize,
    /// which edges (corner k to k + 1) the heights cut across the triangle's face, not along one
    /// of its own edges: a body against one meets the face (`closest`)
    cut: [bool; 6],
    /// the triangle's normal by its winding and a corner: its plane, which side meets it
    /// (`faces`) and the way a face contact pushes (`normal`); and whether it's met from either
    /// side (`Tri::two_sided`)
    front: Vec3,
    corner: Vec3,
    two_sided: bool,
    /// the height of the body's axis its plane is tested at: the feet for a steep triangle, the
    /// body's middle for a ceiling (FUN_00152d20 raises the point by half the height for a
    /// triangle that isn't steep) and for the twin facing down of a floor that's stood on
    /// (`Tri::floor_back`, CEILING_NORMAL: the demo's)
    base: f32,
    /// a second height it's tested at, the body's middle, for a steep face of a rock (not the
    /// terrain's): met when either is in front (the demo's). A body on a rock's flank
    /// (`Arena::flank_below`, #285) has its feet on the face's plane, so at the feet alone the
    /// face over the step was left out, and the body slid down the flank with its middle over the
    /// rock, past its widest part and under it (#285's test of falls onto sdm_e34's boulder); met,
    /// the face pushes it off (`move_body`)
    also: Option<f32>,
    /// the triangle's body (`Tri::body`), for the log of what holds a character
    /// (`Arena::holding`, #292)
    body: u32,
}

impl WallSection {
    /// Triangle `t` between the heights lo and hi, if any of it is, for a body with its feet at
    /// `feet` and its middle at `mid`.
    fn of(t: &Tri, lo: f32, hi: f32, feet: f32, mid: f32) -> Option<WallSection> {
        // (Sutherland-Hodgman: above lo, then below hi; up to five corners, each with the height
        // it was cut at, if any: 1 lo, 2 hi)
        let clip = |poly: &[(Vec3, u8)], y: f32, above: bool, tag: u8| -> ([(Vec3, u8); 6], usize) {
            let inside = |p: Vec3| if above { p.y >= y } else { p.y <= y };
            let (mut out, mut m) = ([(Vec3::ZERO, 0u8); 6], 0);
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if inside(a.0) && m < 6 {
                    out[m] = a;
                    m += 1;
                }
                if inside(a.0) != inside(b.0) && m < 6 {
                    out[m] = (a.0 + (b.0 - a.0) * ((y - a.0.y) / (b.0.y - a.0.y)), tag);
                    m += 1;
                }
            }
            (out, m)
        };
        let (low, n) = clip(&t.v.map(|v| (v, 0)), lo, true, 1);
        let (both, n) = clip(&low[..n], hi, false, 2);
        if n == 0 {
            return None;
        }
        let mut corners = [Vec2::ZERO; 6];
        let mut tags = [0u8; 6];
        let mut count = 0;
        for &(p, tag) in &both[..n] {
            let q = Vec2::new(p.x, p.z);
            if count > 0 && corners[count - 1].distance_squared(q) <= 1e-10 {
                tags[count - 1] |= tag;
                continue;
            }
            corners[count] = q;
            tags[count] = tag;
            count += 1;
        }
        if count > 1 && corners[0].distance_squared(corners[count - 1]) <= 1e-10 {
            tags[0] |= tags[count - 1];
            count -= 1;
        }
        let cut = std::array::from_fn(|k| k < count && tags[k] & tags[(k + 1) % count] != 0);
        let steep = t.two_sided || (t.front.y > CEILING_NORMAL && !t.floor_back);
        let base = if steep { feet } else { mid };
        let also = (steep && !t.two_sided && !t.terrain).then_some(mid);
        Some(WallSection { corners, count, cut, front: t.front, corner: t.v[0], two_sided: t.two_sided, base, also, body: t.body })
    }

    /// Whether a body at `at` meets the wall: from its front (FUN_00152d20 leaves out a triangle
    /// whose plane, by the winding, has the body's point, `base`, behind it), more than
    /// PLANE_MARGIN in front (or at the `also` height); or either way for a drawn triangle.
    fn faces(&self, at: Vec2) -> bool {
        let in_front = |y: f32| (Vec3::new(at.x, y, at.y) - self.corner).dot(self.front) > PLANE_MARGIN;
        self.two_sided || in_front(self.base) || self.also.is_some_and(in_front)
    }

    /// Whether `p` is inside the section seen from above (a sliver never is).
    fn contains(&self, p: Vec2) -> bool {
        let c = &self.corners[..self.count];
        if c.len() < 3 {
            return false;
        }
        let area: f32 = (0..c.len()).map(|k| c[k].perp_dot(c[(k + 1) % c.len()])).sum();
        if area.abs() < 1e-6 {
            return false;
        }
        (0..c.len()).all(|k| (c[(k + 1) % c.len()] - c[k]).perp_dot(p - c[k]) * area.signum() >= 0.0)
    }

    /// The section's point nearest `p`, and whether that's a contact with the triangle's face
    /// (`p` over the section, or nearest a cut edge between its ends) rather than with one of its
    /// edges or corners (FUN_00150a10 tells the kinds apart by the contact point's distance from
    /// the edges).
    fn closest(&self, p: Vec2) -> (Vec2, bool) {
        let c = &self.corners[..self.count];
        if c.len() == 1 {
            return (c[0], false);
        }
        if self.contains(p) {
            return (p, true);
        }
        let mut best = (f32::MAX, c[0], false);
        let edges = if c.len() == 2 { 1 } else { c.len() };
        for k in 0..edges {
            let (a, b) = (c[k], c[(k + 1) % c.len()]);
            let q = closest_on_segment(p, a, b);
            if p.distance_squared(q) < best.0 {
                let inner = q.distance_squared(a) > 1e-8 && q.distance_squared(b) > 1e-8;
                best = (p.distance_squared(q), q, self.cut[k] && inner);
            }
        }
        (best.1, best.2)
    }

    /// The way a contact with the section pushes a body whose axis is at `p`, its nearest point
    /// `q` on it (`closest`): a face contact along the triangle's normal across (FUN_00150a10
    /// takes a steep face's contact normal across; for one met from either side, the side the
    /// body's point, `base`, is on), an edge or corner contact away from it across. None for a
    /// face lying flat (the game's bump on the head) or one facing away from the body: the twin
    /// facing into a slope it's on, met where a bump in the ground has its feet in front of it.
    fn normal(&self, p: Vec2, q: Vec2, face: bool) -> Vec2 {
        let across = Vec2::new(self.front.x, self.front.z);
        let across = if self.two_sided && (Vec3::new(p.x, self.base, p.y) - self.corner).dot(self.front) < 0.0 { -across } else { across };
        let on = p.distance_squared(q) <= 1e-10;
        if face || on {
            let n = if across.length() > 0.05 { across.normalize() } else { Vec2::ZERO };
            return if !on && (p - q).dot(n) < 0.0 { Vec2::ZERO } else { n };
        }
        (p - q).normalize()
    }

    /// How far (m) from the section a body of `radius` at `at` stands, where the wall is in its way
    /// (`Arena::clear`): met from its front (`faces`), more than CLIMB_SLACK within the radius and
    /// pushing the body (`normal`). None where it isn't.
    fn in_way(&self, at: Vec2, radius: f32) -> Option<f32> {
        let (q, face) = self.closest(at);
        let d = at.distance(q);
        (self.faces(at) && d < radius - CLIMB_SLACK && self.normal(at, q, face) != Vec2::ZERO).then_some(d)
    }

    /// How far along unit `u` a circle of radius `r` from `a` (clear of the section) goes before
    /// it meets the section, if it does.
    fn meets(&self, a: Vec2, u: Vec2, r: f32) -> Option<f32> {
        let c = &self.corners[..self.count];
        let edges = if c.len() <= 2 { 1 } else { c.len() };
        (0..edges).filter_map(|k| circle_meets_segment(a, u, c[k], c[(k + 1) % c.len()], r)).reduce(f32::min)
    }
}

/// The point of segment a..b nearest `p` (a point when they're the same).
fn closest_on_segment(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let d = b - a;
    let l = d.length_squared();
    if l < 1e-12 {
        return a;
    }
    a + d * ((p - a).dot(d) / l).clamp(0.0, 1.0)
}

/// How far along unit `u` a circle of radius `r` from `a`, clear of segment e0..e1 (more than
/// `r` from it), goes before it touches it: the first of its end points' circles and the band
/// along it.
fn circle_meets_segment(a: Vec2, u: Vec2, e0: Vec2, e1: Vec2, r: f32) -> Option<f32> {
    let end = |c: Vec2| {
        let m = a - c;
        let (b, k) = (m.dot(u), m.length_squared() - r * r);
        let disc = b * b - k;
        (k > 0.0 && b < 0.0 && disc >= 0.0).then(|| -b - disc.sqrt())
    };
    let mut best = [end(e0), end(e1)].into_iter().flatten().reduce(f32::min);
    let d = e1 - e0;
    let l = d.length_squared();
    if l > 1e-12 {
        let n = Vec2::new(-d.y, d.x) / l.sqrt();
        let (h, v) = ((a - e0).dot(n), u.dot(n));
        let s = if h > r && v < 0.0 { Some((h - r) / -v) } else if h < -r && v > 0.0 { Some((-r - h) / v) } else { None };
        if let Some(s) = s.filter(|&s| (0.0..=1.0).contains(&((a + u * s - e0).dot(d) / l))) {
            best = Some(best.map_or(s, |b| b.min(s)));
        }
    }
    best
}

/// Move `m` with its part into each of the walls `normals` (across, unit) taken out, as the
/// game's response takes the move out of every plane it touches (FUN_00150f90 builds the
/// system, FUN_00168950 solves it, FUN_00151170 adds the impulses along the normals: no
/// friction). Projected in turn a few times; one still going into a wall (a corner it's pressed
/// into) stops.
fn slide_off(m: Vec2, normals: &[Vec2]) -> Vec2 {
    let mut m = m;
    for _ in 0..4 {
        let mut changed = false;
        for n in normals {
            let into = m.dot(*n);
            if into < 0.0 {
                m -= *n * into;
                changed = true;
            }
        }
        if !changed {
            return m;
        }
    }
    if normals.iter().any(|n| m.dot(*n) < -1e-5) { Vec2::ZERO } else { m }
}

/// A body's triangles as a surface (#285): whether it closes (every edge of its faces, a twin
/// pair counted once, used an even number of times: no edge left open), and its twin pairs (the
/// same corners, to the millimetre, wound the other way: the first's place in `tris`, then the
/// second's). Ipion keeps a lone triangle as a flat ledge of its two sides, so a twinned face is
/// one face of the surface (`BodyShape`).
fn shell(tris: &[Tri]) -> (bool, Vec<(usize, usize)>) {
    type Key = bevy::math::IVec3;
    let key = |v: Vec3| (v * 1000.0).round().as_ivec3();
    // (each face's unpaired triangles so far)
    let mut seen: HashMap<[Key; 3], Vec<usize>> = HashMap::new();
    let mut twins = vec![];
    let mut edges: HashMap<(Key, Key), u32> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let k = t.v.map(key);
        let first = (0..3).min_by_key(|&j| k[j].to_array()).unwrap_or(0);
        let face = [k[first], k[(first + 1) % 3], k[(first + 2) % 3]];
        // (its twin seen already, and not yet paired: this one is the second)
        let back = [face[0], face[2], face[1]];
        if let Some(j) = seen.get_mut(&back).and_then(|v| v.pop()) {
            twins.push((j, i));
            continue;
        }
        seen.entry(face).or_default().push(i);
        for j in 0..3 {
            let (a, b) = (face[j], face[(j + 1) % 3]);
            *edges.entry(if a.to_array() < b.to_array() { (a, b) } else { (b, a) }).or_default() += 1;
        }
    }
    (edges.values().all(|n| n % 2 == 0), twins)
}

/// How many rounds `convex_meet` takes before it calls the pair apart: FUN_00167c40 counts its
/// rounds from 1 and gives up past 100 (0x167dc0), a miss.
const GJK_ROUNDS: u32 = 100;

/// FUN_00167c40's closeness: a search vector (the simplex's point nearest the origin) of squared
/// length at or under this (0x3c0278, 0.0011: about 0.033 m) counts as a meeting. So a wedge that
/// comes within a few centimetres of a triangle can meet it (#275), but only when the search gets
/// that close before it finds a separating direction; nothing makes it a fixed margin.
const GJK_CLOSE_SQ: f32 = 0.0011;

/// Whether the convex hull of the points `a` (the follow camera's wedge, play_camera.rs) meets
/// the triangle `b`, as the game's FUN_00167c40 tests it (#275): GJK on the triangle less the hull
/// with the Johnson sub-algorithm (FUN_00166c60) for the simplex's point nearest the origin, in
/// f32 as the game. The search vector starts at the triangle's first corner less the hull's
/// first point; each round takes the triangle's support point against it and the hull's along it
/// (FUN_00167750, FUN_00167920); a new point that doesn't get past the origin is a miss, so is a
/// simplex the sub-algorithm can't resolve and a 101st round; four points round the origin are a
/// meeting, and so is a search vector within GJK_CLOSE_SQ. The points are taken relative to `a`'s
/// first, so the sums stay small where the world's coordinates are large (the game works in the
/// world's; the order of the arithmetic is otherwise the same).
pub fn convex_meet(a: &[Vec3], b: &[Vec3]) -> bool {
    let (Some(&o), Some(&b0)) = (a.first(), b.first()) else { return false };
    // the support points: the triangle's farthest along `d` (FUN_00167750) and the hull's
    // (FUN_00167920), the first of the farthest on a tie
    let far = |s: &[Vec3], d: Vec3| {
        let mut best = s[0] - o;
        let mut at = best.dot(d);
        for &p in &s[1..] {
            let q = p - o;
            if q.dot(d) > at {
                (best, at) = (q, q.dot(d));
            }
        }
        best
    };
    let mut gjk = Johnson::default();
    let mut v = b0 - o;
    let mut last = 0;
    for round in 1..=GJK_ROUNDS {
        let w = far(b, -v) - far(a, v);
        if w.dot(v) > 0.0 {
            return false;
        }
        match gjk.add(last, w) {
            Some(nearest) => v = nearest,
            None => return false,
        }
        if gjk.bits == 0xf {
            return true;
        }
        // the next free slot after the last, round the four
        loop {
            last = (last + 1) & 3;
            if gjk.bits & (1 << last) == 0 {
                break;
            }
        }
        if round == GJK_ROUNDS {
            return false;
        }
        if v.length_squared() <= GJK_CLOSE_SQ {
            return true;
        }
    }
    false
}

/// The simplex of up to four points of a GJK search and Johnson's sub-algorithm for its point
/// nearest the origin (FUN_00166c60, as in van den Bergen's GJK): the dot products of the points
/// (`dot`), the determinants of every subset (`det[subset][point]`), the points in use (`bits`).
#[derive(Default)]
struct Johnson {
    /// the points, by slot
    y: [Vec3; 4],
    /// y[i] . y[j]
    dot: [[f32; 4]; 4],
    /// the sub-algorithm's determinant of each subset (bit mask) for each of its points
    det: [[f32; 4]; 16],
    /// the slots of the simplex in use
    bits: u32,
}

impl Johnson {
    /// Puts `w` in slot `last` (not in use) and finds the smallest subset with it whose nearest
    /// point to the origin lies inside it (FUN_00166ad0's test), which becomes the simplex: that
    /// point (FUN_00166b30, the determinants' weights), or None when no subset passes.
    fn add(&mut self, last: usize, w: Vec3) -> Option<Vec3> {
        let last_bit = 1u32 << last;
        self.y[last] = w;
        for i in 0..4 {
            if self.bits & (1 << i) != 0 {
                let d = self.y[i].dot(w);
                self.dot[i][last] = d;
                self.dot[last][i] = d;
            }
        }
        self.dot[last][last] = w.dot(w);
        self.dets(last, last_bit);
        let mut s = self.bits;
        while s != 0 {
            if s & self.bits == s && self.valid(s | last_bit, last_bit) {
                self.bits = s | last_bit;
                return Some(self.point(self.bits));
            }
            s -= 1;
        }
        if self.valid(last_bit, last_bit) {
            self.bits = last_bit;
            return Some(w);
        }
        None
    }

    /// The determinants of the subsets that hold the new point `last` (the old ones stand).
    fn dets(&mut self, last: usize, last_bit: u32) {
        let (dp, det) = (&self.dot, &mut self.det);
        det[last_bit as usize][last] = 1.0;
        for j in 0..4 {
            let bj = 1u32 << j;
            if self.bits & bj == 0 {
                continue;
            }
            let s2 = (bj | last_bit) as usize;
            det[s2][j] = dp[last][last] - dp[last][j];
            det[s2][last] = dp[j][j] - dp[j][last];
            for k in 0..j {
                let bk = 1u32 << k;
                if self.bits & bk == 0 {
                    continue;
                }
                let s3 = (bk | s2 as u32) as usize;
                let (kj, kl, jl) = ((bk | bj) as usize, (bk | last_bit) as usize, s2);
                det[s3][k] = det[jl][j] * (dp[j][j] - dp[j][k]) + det[jl][last] * (dp[last][j] - dp[last][k]);
                det[s3][j] = det[kl][k] * (dp[k][k] - dp[k][j]) + det[kl][last] * (dp[last][k] - dp[last][j]);
                det[s3][last] = det[kj][k] * (dp[k][k] - dp[k][last]) + det[kj][j] * (dp[j][k] - dp[j][last]);
            }
        }
        if self.bits | last_bit == 0xf {
            det[15][0] = det[14][1] * (dp[1][1] - dp[1][0]) + det[14][2] * (dp[2][1] - dp[2][0]) + det[14][3] * (dp[3][1] - dp[3][0]);
            det[15][1] = det[13][0] * (dp[0][0] - dp[0][1]) + det[13][2] * (dp[2][0] - dp[2][1]) + det[13][3] * (dp[3][0] - dp[3][1]);
            det[15][2] = det[11][0] * (dp[0][0] - dp[0][2]) + det[11][1] * (dp[1][0] - dp[1][2]) + det[11][3] * (dp[3][0] - dp[3][2]);
            det[15][3] = det[7][0] * (dp[0][0] - dp[0][3]) + det[7][1] * (dp[1][0] - dp[1][3]) + det[7][2] * (dp[2][0] - dp[2][3]);
        }
    }

    /// FUN_00166ad0: whether subset `s`'s nearest point lies inside it: every one of its points'
    /// determinants above 0, and none of the other points in play (the simplex and the new one)
    /// with a positive determinant in `s` with it.
    fn valid(&self, s: u32, last_bit: u32) -> bool {
        (0..4).all(|i| {
            let bit = 1u32 << i;
            if (self.bits | last_bit) & bit == 0 {
                true
            } else if s & bit != 0 {
                self.det[s as usize][i] > 0.0
            } else {
                self.det[(s | bit) as usize][i] <= 0.0
            }
        })
    }

    /// FUN_00166b30: the point of subset `s` nearest the origin, its points weighted by their
    /// determinants.
    fn point(&self, s: u32) -> Vec3 {
        let (mut sum, mut p) = (0.0, Vec3::ZERO);
        for i in 0..4 {
            if s & (1 << i) != 0 {
                sum += self.det[s as usize][i];
                p += self.y[i] * self.det[s as usize][i];
            }
        }
        p / sum
    }
}

impl Arena {
    fn new(game: &Game, level: &Level) -> Arena {
        let mut a = Arena::flat(0.0);
        a.flat = None;
        // breakable objects (with hit points, #263), numbered in level object order (and by name,
        // for their blockers)
        let mut by_name: HashMap<u32, u32> = HashMap::new();
        for (i, o) in level.objects.iter().enumerate() {
            if o.archetype.is_some() && !is_pickup(o.tag) && game.shootable(o.kind).is_some() {
                let b = a.broken.len() as u32;
                a.broken.push(AtomicBool::new(false));
                a.dead.push(AtomicBool::new(false));
                a.gone.push(AtomicBool::new(false));
                a.breakable_of.insert(i, b);
                if o.name != 0 {
                    by_name.insert(o.name, b);
                }
            }
        }
        // the game's collision: terrain blocks (world frame) and invisible blockers
        let physics = !level.terrain_collision.is_empty();
        for &s in &level.terrain_collision {
            let first = a.tris.len();
            for (t, m) in game.collision(s) {
                a.add(t, true, None, m);
            }
            a.new_body(first);
        }
        // (every named object by name, for the blockers that belong to one)
        let object_of: HashMap<u32, u32> = level.objects.iter().enumerate().filter(|(_, o)| o.name != 0).map(|(i, o)| (o.name, i as u32)).collect();
        for (s, at, owner, kind) in &level.blockers {
            let first = a.tris.len();
            for (t, m) in game.collision(*s) {
                a.add(t.map(|v| at.transform_point3(v)), false, None, m);
            }
            let piece = by_name.get(owner).map(|&b| (b, false));
            let object = object_of.get(owner).copied().filter(|_| *owner != 0);
            for t in &mut a.tris[first..] {
                t.piece = piece;
                t.object = object;
                t.blocker = true;
                t.hinter = *kind == HINTER_PID;
            }
            a.new_body(first);
        }
        if !physics {
            if let Some((g, _)) = level.terrain.first() {
                let first = a.tris.len();
                for t in g.indices.chunks_exact(3) {
                    a.add([0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize])), true, None, 0);
                }
                // (drawn triangles: met from either side)
                for t in &mut a.tris[first..] {
                    t.two_sided = true;
                }
                a.new_body(first);
            }
        }
        let mut solid: HashMap<u32, Vec<([Vec3; 3], bool, u8)>> = HashMap::new();
        // (per archetype: its parts on transform joints and hinges that its clips move; an
        // object of it is a door when an anim-trigger plays it once, and one that turns when it
        // loops it: level_scene `animates`)
        let mut animated: HashMap<u32, HashMap<u32, crate::level_scene::Animated>> = HashMap::new();
        let played = crate::level_scene::Played::of(level);
        // (the spawn-triggers' templates: out of the world until spawned, FUN_000dfe90)
        let templates = level.spawn_templates();
        for (i, o) in level.objects.iter().enumerate() {
            if o.tag == h("start-point") {
                let p = o.transform.w_axis.truncate();
                // (facing down its -z: `starts`)
                let f = -o.transform.z_axis.truncate();
                a.starts.push((p, (-f.x).atan2(-f.z)));
                a.start_names.push(o.name);
            }
            let Some(arch) = o.archetype else { continue };
            // (a character's body is its own physics object, not the level's collision: #230,
            // m09_a's squad stood on their own placements' bodies and stepped off them)
            if is_pickup(o.tag) || templates.contains(&o.name) || o.tag == h("character-object") {
                continue;
            }
            let tris = solid.entry(arch).or_insert_with(|| object_tris(game, arch, physics));
            // doors in level_scene's order: any object with a sliding leaf part, or with parts
            // its clips move that an anim-trigger plays, once or looped (`spawn_level`'s test)
            let has_leaf = WeaponModel::load(game, arch).is_ok_and(|m| m.parts.iter().any(|p| p.slide_axis.is_some()));
            let moving = animated.entry(arch).or_insert_with(|| crate::level_scene::animated_parts(game, arch));
            let door = (has_leaf || crate::level_scene::animates(moving, &played, o.name)).then(|| {
                a.doors.push(AtomicBool::new(false));
                a.doors.len() as u32 - 1
            });
            // (#486: a prop that only loops (m09's blade doors' axes, the fans) is in the list so
            // that the numbers line up, but it never opens and none of its triangles takes the
            // flag: its moving part's shape (the blade door's hub plate) stays as placed, solid
            // at every angle, and its body stays a solid shell as it was, `new_body`)
            let loops_only = !has_leaf && played.only_loops(o.name);
            let liquid = (o.tag == H_LIQUID_OBJECT).then(|| {
                a.liquids.push(game.liquids.get(&o.kind).copied().unwrap_or_default());
                a.liquids.len() as u32 - 1
            });
            let first = a.tris.len();
            for (t, leaf, m) in tris.iter() {
                let w = t.map(|v| o.transform.transform_point3(v));
                a.add(w, false, door.filter(|_| *leaf && !loops_only), *m);
            }
            let piece = a.breakable_of.get(&i).copied();
            for t in &mut a.tris[first..] {
                t.liquid = liquid;
                t.piece = piece.map(|b| (b, false));
                t.object = Some(i as u32);
                t.two_sided = !physics;
            }
            a.new_body(first);
            // what a breakable one leaves behind (its debris list's game objects: the missile
            // rack's stand), blocking once it's broken
            if let Some(b) = piece {
                for arch in remains_of(game, o.kind) {
                    let first = a.tris.len();
                    let tris = if physics { physics_tris(game, arch) } else { model_tris(game, arch) };
                    for (t, _, m) in tris {
                        a.add(t.map(|v| o.transform.transform_point3(v)), false, None, m);
                    }
                    for t in &mut a.tris[first..] {
                        t.piece = Some((b, true));
                        t.two_sided = !physics;
                    }
                    a.new_body(first);
                }
            }
            if liquid.is_some() && std::env::var("BF_LIQUID_LOG").is_ok() {
                let ys = a.tris[first..].iter().flat_map(|t| t.v.map(|v| v.y));
                let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
                eprintln!("liquid collision h_{:08x} at {:.1}: {} triangles, y {lo:.2} .. {hi:.2} ({})", o.kind, o.transform.w_axis.truncate(),
                          a.tris.len() - first, if physics { "physics mesh" } else { "model" });
            }
        }
        a.mark_objects();
        a.next_object = level.objects.len() as u32;
        a
    }

    fn add(&mut self, v: [Vec3; 3], terrain: bool, door: Option<u32>, material: u8) {
        let n = (v[1] - v[0]).cross(v[2] - v[0]);
        if n.length_squared() < 1e-10 {
            return;
        }
        // facing up: collision triangles' winding varies; floors are what's under the feet
        // (`front` keeps the winding)
        let front = n.normalize();
        let n = if front.y < 0.0 { -front } else { front };
        let i = self.tris.len() as u32;
        self.tris.push(Tri { v, n, front, two_sided: false, duplicate: false, inner: false, floor_back: false, terrain, material, door, liquid: None, piece: None,
                             object: None, blocker: false, hinter: false, body: self.bodies, volume: false });
        let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
        let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        for x in c0.0..=c1.0 {
            for z in c0.1..=c1.1 {
                self.cells.entry((x, z)).or_default().push(i);
            }
        }
    }

    /// The triangles added since `first` are one physics body (`Tri::body`): they keep the
    /// number they were added with, and the next body takes the next. Its twins are marked
    /// (`Tri::duplicate`), whether it closes round a solid kept (`solid_shell`), then of each twin
    /// pair the one facing into that solid (`Tri::inner`: a point INNER_OFFSET in front of it is
    /// in the solid, `in_body`, at two of the three INNER_PROBES, and not so for its twin), and the
    /// twins facing down of its floors that are stood on (`Tri::floor_back`).
    fn new_body(&mut self, first: usize) {
        for t in &mut self.tris[first..] {
            t.body = self.bodies;
        }
        let (closed, twins) = shell(&self.tris[first..]);
        for &(_, i) in &twins {
            self.tris[first + i].duplicate = true;
        }
        let moving = self.tris[first..].iter().any(|t| t.door.is_some() || t.liquid.is_some());
        self.spans.push((first as u32, self.tris.len() as u32));
        self.detached.push(AtomicBool::new(false));
        let solid = closed && !moving && self.tris.len() > first;
        self.solid_shell.push(solid);
        if solid {
            // (of each twin pair, the one facing in; a pair that tests in both ways or neither,
            // a thin or doubled part, keeps both, as a lone face its own)
            let body = self.bodies;
            let faces_in = |t: &Tri| !t.two_sided && INNER_PROBES.iter().filter(|w| {
                let p = t.v[0] * w[0] + t.v[1] * w[1] + t.v[2] * w[2] + t.front * INNER_OFFSET;
                self.in_body(p, body)
            }).count() >= 2;
            let inner: Vec<usize> = twins.iter().filter_map(|&(a, b)| {
                let (a, b) = (first + a, first + b);
                match (faces_in(&self.tris[a]), faces_in(&self.tris[b])) {
                    (true, false) => Some(a),
                    (false, true) => Some(b),
                    _ => None,
                }
            }).collect();
            for i in inner {
                self.tris[i].inner = true;
            }
        }
        for (a, b) in twins {
            let (a, b) = (first + a, first + b);
            for (down, up) in [(a, b), (b, a)] {
                let floor = &self.tris[up];
                if floor.front.y >= FLOOR_NORMAL && !floor.inner {
                    self.tris[down].floor_back = true;
                }
            }
        }
        self.bodies += 1;
    }

    /// Whether `at` is in body `body`'s solid: the vertical lines below and above it each cross
    /// its surface (its faces, a twin pair once) an odd number of times (`inside`, for one body,
    /// whatever is open or broken).
    fn in_body(&self, at: Vec3, body: u32) -> bool {
        let (mut below, mut above) = (0u32, 0u32);
        for &i in self.near(at.x, at.z) {
            let t = &self.tris[i as usize];
            if t.body != body || t.duplicate {
                continue;
            }
            if let Some(y) = Self::height_on(t, at.x, at.z) {
                if y < at.y { below += 1 } else { above += 1 }
            }
        }
        below % 2 == 1 && above % 2 == 1
    }

    /// Build the level's arena and make it the shared one (replacing the last map's).
    pub fn install(game: &Game, level: &Level) -> Arc<Arena> {
        let a = Arc::new(Arena::new(game, level));
        *ARENA.write().unwrap_or_else(|e| e.into_inner()) = Some(a.clone());
        a
    }

    /// No map: the flat test floor.
    pub fn uninstall() {
        *ARENA.write().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// The flat test floor as an arena: nothing but its ground, a plane at `ground` under every
    /// point (see `flat`).
    pub fn flat(ground: f32) -> Arena {
        Arena { cells: HashMap::new(), tris: vec![], starts: vec![], start_names: vec![], doors: vec![], liquids: vec![], broken: vec![], dead: vec![], gone: vec![],
                breakable_of: HashMap::new(), flat: Some(ground), bodies: 0, spans: vec![], solid_shell: vec![], has_objects: false, next_object: 0,
                detached: vec![], moves: AtomicBool::new(false), moving: RwLock::new(vec![]), ground: None, ground_holes: vec![], holes: 0, ground_taken: vec![],
                taken: 0, volume: HashMap::new(), ends_at_ground: false, pools: None }
    }

    /// Whether this is the flat test floor's arena (`Arena::flat`): what the flat floor has of its
    /// own (its pillars, the boxes of the breakables the test tools put down) isn't in it.
    pub fn is_flat(&self) -> bool {
        self.flat.is_some()
    }

    /// A copy of this arena (its doors' and breakables' state as they are now, and its moving
    /// objects where they are now).
    fn duplicate(&self) -> Arena {
        let flags = |v: &[AtomicBool]| v.iter().map(|b| AtomicBool::new(b.load(Ordering::Relaxed))).collect();
        let moving = self.moving.read().unwrap_or_else(|e| e.into_inner()).clone();
        Arena { cells: self.cells.clone(), tris: self.tris.clone(), starts: self.starts.clone(), start_names: self.start_names.clone(), doors: flags(&self.doors), liquids: self.liquids.clone(),
                broken: flags(&self.broken), dead: flags(&self.dead), gone: flags(&self.gone), breakable_of: self.breakable_of.clone(), flat: self.flat, bodies: self.bodies,
                spans: self.spans.clone(), solid_shell: self.solid_shell.clone(), has_objects: self.has_objects, next_object: self.next_object,
                detached: flags(&self.detached),
                moves: AtomicBool::new(self.moves.load(Ordering::Relaxed)), moving: RwLock::new(moving), ground: self.ground,
                ground_holes: self.ground_holes.clone(), holes: self.holes, ground_taken: self.ground_taken.clone(), taken: self.taken,
                volume: self.volume.clone(), ends_at_ground: self.ends_at_ground, pools: self.pools.clone() }
    }

    /// Puts the map editor's ground into the current map's arena (#194): `grid` with its `heights`
    /// (`GroundGrid`), or none, the last one taken out first (`without_ground`). The flat test
    /// floor's alone: with no arena, one of its flat ground at `flat` is made first (as `place`
    /// makes one); a map's own arena is left as it is (None: its terrain isn't the editor's), and
    /// so is no arena when there's no ground to put in. The shared arena is read-only, so a copy
    /// takes its place (as `place`'s). With `ends` (a map made with the editor's CREATE LEVEL, #674)
    /// the map ends at the ground's edge, the flat floor's plane gone (`ends_at_ground`); with no
    /// ground the plane is whole again whatever `ends` says. The ground's holes (#692) come with it:
    /// a flag a cell (`ground_holes`), or none.
    pub fn set_ground(grid: Option<(GroundGrid, &[f32], &[bool])>, flat: f32, ends: bool) -> Option<Arc<Arena>> {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        if slot.as_deref().is_some_and(|a| !a.is_flat()) || (slot.is_none() && grid.is_none()) {
            return None;
        }
        let a = slot.as_deref().map_or_else(|| Arena::flat(flat), Arena::duplicate).without_ground();
        let mut a = match grid {
            Some((grid, heights, holes)) => {
                let mut a = a.with_ground(grid, heights);
                a.cut_cells(holes, (0, 0), (grid.cells as usize, grid.cells as usize));
                a
            }
            None => a,
        };
        a.ends_at_ground = ends && a.ground.is_some();
        let a = Arc::new(a);
        *slot = Some(a.clone());
        Some(a)
    }

    /// The arena `set_ground` makes for a map made with CREATE LEVEL (#674: the flat test floor at
    /// `flat` with the map editor's ground `grid` of `heights` in it, ending at the ground's edge),
    /// not put in as the current map's. For the demo's tests of what the edge does (bf_play's
    /// play_editor_edge.rs: a rider thrown out of a hummer over it, #662), which a shared arena put
    /// in would leak into the tests running beside them.
    pub fn ending_at_ground(grid: GroundGrid, heights: &[f32], flat: f32) -> Arena {
        let mut a = Arena::flat(flat).with_ground(grid, heights);
        a.ends_at_ground = true;
        a
    }

    /// This arena with its map editor's ground's `holes` cut (#692: a flag a cell, `j cells + i`, as
    /// `set_ground` takes them, `cut_cells` over the whole ground), not put in as the current map's:
    /// for the demo's tests of what a hole does with `ending_at_ground`'s arena (bf_play's
    /// play_editor_edge.rs: where one dead under the ground beside a hole is brought back onto it).
    /// Nothing with no ground.
    pub fn with_holes(mut self, holes: &[bool]) -> Arena {
        if let Some((grid, ..)) = self.ground {
            let n = grid.cells as usize;
            self.cut_cells(holes, (0, 0), (n, n));
        }
        self
    }

    /// This arena with the map editor's ground `grid` of `heights` added (`set_ground`): its
    /// triangles cell by cell (`GroundGrid::cell_tris`), terrain of GROUND_MATERIAL, one body.
    fn with_ground(mut self, grid: GroundGrid, heights: &[f32]) -> Arena {
        let first = self.tris.len();
        for j in 0..grid.cells as usize {
            for i in 0..grid.cells as usize {
                for t in grid.cell_tris(heights, i, j) {
                    self.add(t, true, None, GROUND_MATERIAL);
                }
            }
        }
        // (a cell's triangles are never degenerate, so `add` skips none: the cells' places hold)
        debug_assert_eq!(self.tris.len() - first, 2 * (grid.cells as usize).pow(2));
        self.new_body(first);
        self.ground = Some((grid, first as u32, self.bodies - 1));
        // (no holes yet: every cell's triangles are in the index; `cut_cells` takes the holes' out, and
        // `take_cells` the cells the volume ground takes over, #714)
        (self.ground_holes, self.holes) = (vec![false; (grid.cells as usize).pow(2)], 0);
        (self.ground_taken, self.taken) = (vec![false; (grid.cells as usize).pow(2)], 0);
        self
    }

    /// This arena without the map editor's ground (`set_ground`): its body emptied (`empty_body`),
    /// its holes with it (#692), and its volume ground (#714, `drop_volume`) and the cells it took.
    fn without_ground(mut self) -> Arena {
        self.drop_volume();
        if let Some((_, _, body)) = self.ground.take() {
            self.empty_body(body);
        }
        (self.ground_holes, self.holes) = (vec![], 0);
        (self.ground_taken, self.taken) = (vec![], 0);
        self
    }

    /// The map editor's ground's holes (#692) as `holes` has them (a flag a cell, `j cells + i`; none,
    /// or a list of another length: no holes) over its cells from `lo` to `hi` (i, j, both in): each
    /// cell whose flag changes has its two triangles taken out of the cells' index (a hole) or put back
    /// in it (`unindex`, `index`), so no query meets a hole's. A cell the volume ground has taken
    /// (#714, `take_cells`) stays out of the index either way. Nothing with no ground.
    fn cut_cells(&mut self, holes: &[bool], lo: (usize, usize), hi: (usize, usize)) {
        let Some((grid, ..)) = self.ground.filter(|g| g.0.cells > 0) else { return };
        let n = grid.cells as usize;
        let want = |k: usize| holes.len() == n * n && holes[k];
        for j in lo.1..=hi.1.min(n - 1) {
            for i in lo.0..=hi.0.min(n - 1) {
                let k = j * n + i;
                let cut = want(k);
                if self.ground_holes[k] == cut {
                    continue;
                }
                let was = self.cell_met(k);
                self.ground_holes[k] = cut;
                self.holes = if cut { self.holes + 1 } else { self.holes - 1 };
                self.meet_cell(k, was);
            }
        }
    }

    /// The cells of the map editor's ground its volume ground has taken over (#714, bf_play's
    /// play_editor_volume.rs) as `taken` has them (a flag a cell, as `cut_cells`' holes) over its cells
    /// from `lo` to `hi` (i, j, both in): each cell whose flag changes has its two triangles taken out
    /// of the cells' index or put back in it, as a hole's (`cut_cells`), so the volume's faces alone
    /// draw and meet the ground there. Nothing with no ground.
    fn take_cells(&mut self, taken: &[bool], lo: (usize, usize), hi: (usize, usize)) {
        let Some((grid, ..)) = self.ground.filter(|g| g.0.cells > 0) else { return };
        let n = grid.cells as usize;
        let want = |k: usize| taken.len() == n * n && taken[k];
        for j in lo.1..=hi.1.min(n - 1) {
            for i in lo.0..=hi.0.min(n - 1) {
                let k = j * n + i;
                let take = want(k);
                if self.ground_taken[k] == take {
                    continue;
                }
                let was = self.cell_met(k);
                self.ground_taken[k] = take;
                self.taken = if take { self.taken + 1 } else { self.taken - 1 };
                self.meet_cell(k, was);
            }
        }
    }

    /// Whether cell `k` (`j cells + i`) of the map editor's ground has its two triangles in the cells'
    /// index: neither a hole (#692) nor taken by the volume ground (#714).
    fn cell_met(&self, k: usize) -> bool {
        !self.ground_holes[k] && !self.ground_taken.get(k).copied().unwrap_or(false)
    }

    /// Cell `k`'s two triangles put in the cells' index or taken out of it as its flags now say
    /// (`cell_met`), if that has changed from `was`.
    fn meet_cell(&mut self, k: usize, was: bool) {
        let Some((_, first, _)) = self.ground else { return };
        let now = self.cell_met(k);
        if now == was {
            return;
        }
        for t in [first as usize + 2 * k, first as usize + 2 * k + 1] {
            if now { self.index(t) } else { self.unindex(t) }
        }
    }

    /// The cells of the index (`cells`) triangle `t` is in: those its box seen from above meets, as
    /// `add` puts it in them.
    fn index_cells(&self, t: usize) -> impl Iterator<Item = (i32, i32)> {
        let v = self.tris[t].v;
        let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
        let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        (c0.0..=c1.0).flat_map(move |x| (c0.1..=c1.1).map(move |z| (x, z)))
    }

    /// Triangle `t` taken out of the cells' index (`cut_cells`, #692): it stays in `tris`, met by no
    /// query. Each cell's list is in the triangles' order (`add` pushes them in turn, `empty_body`
    /// keeps the order), so it's found by halving.
    fn unindex(&mut self, t: usize) {
        let keys: Vec<(i32, i32)> = self.index_cells(t).collect();
        for c in keys {
            if let Some(list) = self.cells.get_mut(&c) {
                if let Ok(p) = list.binary_search(&(t as u32)) {
                    list.remove(p);
                }
                if list.is_empty() {
                    self.cells.remove(&c);
                }
            }
        }
    }

    /// Triangle `t` put back in the cells' index (`cut_cells`, #692), in its place in each cell's list
    /// (the triangles' order), so the lists are as `add` made them.
    fn index(&mut self, t: usize) {
        let keys: Vec<(i32, i32)> = self.index_cells(t).collect();
        for c in keys {
            let list = self.cells.entry(c).or_default();
            if let Err(p) = list.binary_search(&(t as u32)) {
                list.insert(p, t as u32);
            }
        }
    }

    /// Body `body`'s triangles taken out of the list and the cells, the ones after them moved down (the
    /// spans of their bodies, the map editor's ground's first triangle, `ground`, and its volume
    /// ground's slots, `volume`, #714); the body keeps its number with no triangles. The map editor's ground and pools (#194, #186), which nothing else
    /// numbers by their triangles' places.
    fn empty_body(&mut self, body: u32) {
        let (first, end) = self.spans[body as usize];
        let n = end - first;
        if n == 0 {
            return;
        }
        self.tris.drain(first as usize..end as usize);
        for list in self.cells.values_mut() {
            list.retain(|&i| i < first || i >= end);
            for i in list.iter_mut().filter(|i| **i >= end) {
                *i -= n;
            }
        }
        self.cells.retain(|_, list| !list.is_empty());
        for s in self.spans.iter_mut().filter(|s| s.0 >= end) {
            (s.0, s.1) = (s.0 - n, s.1 - n);
        }
        self.spans[body as usize] = (first, first);
        if let Some(g) = self.ground.as_mut().filter(|g| g.1 >= end) {
            g.1 -= n;
        }
        // (the volume ground's slots after it, #714)
        for s in self.volume.values_mut().filter(|s| s.first >= end) {
            s.first -= n;
        }
    }

    /// Puts the map editor's pools (#186, `PoolVolume`) into the current map's arena, in place of the
    /// last ones (`without_pools`): each its liquid's type among the liquids (after the arena's own,
    /// which the flat floor has none of) and its volume a body of its own (`with_pools`), which the
    /// liquid queries read as they do a level liquid's (`liquid_inside`, `liquid_at`, `liquid_below`).
    /// The flat test floor's alone, as `set_ground`: with no arena, one of its flat ground at `flat`
    /// is made first; a map's own arena is left as it is (None), and so is no arena when there are no
    /// pools to put in. A copy takes the shared arena's place (as `place`'s).
    pub fn set_pools(pools: &[PoolVolume], flat: f32) -> Option<Arc<Arena>> {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        if slot.as_deref().is_some_and(|a| !a.is_flat()) || (slot.is_none() && pools.is_empty()) {
            return None;
        }
        let a = slot.as_deref().map_or_else(|| Arena::flat(flat), Arena::duplicate).without_pools().with_pools(pools);
        let a = Arc::new(a);
        *slot = Some(a.clone());
        Some(a)
    }

    /// This arena with `pools` added (`set_pools`; play.rs's test of a slide into one, #942): each one's liquid type at the end of
    /// `liquids`, its faces (`PoolVolume::faces`) a body of their own, liquid, not terrain.
    pub fn with_pools(mut self, pools: &[PoolVolume]) -> Arena {
        if pools.is_empty() {
            return self;
        }
        let first_liquid = self.liquids.len() as u32;
        let mut bodies = vec![];
        for p in pools {
            self.liquids.push(p.liquid);
            let l = self.liquids.len() as u32 - 1;
            let first = self.tris.len();
            for f in p.faces() {
                self.add(f, false, None, 0);
            }
            for t in &mut self.tris[first..] {
                t.liquid = Some(l);
            }
            self.new_body(first);
            bodies.push(self.bodies - 1);
        }
        self.pools = Some((first_liquid, bodies));
        self
    }

    /// This arena without the map editor's pools (`set_pools`): their bodies emptied (`empty_body`)
    /// and their liquids' types taken off the end of `liquids`.
    fn without_pools(mut self) -> Arena {
        let Some((first_liquid, bodies)) = self.pools.take() else { return self };
        for b in bodies {
            self.empty_body(b);
        }
        self.liquids.truncate(first_liquid as usize);
        self
    }

    /// The map editor's pools in this arena (#186): how many.
    pub fn pool_count(&self) -> usize {
        self.pools.as_ref().map_or(0, |p| p.1.len())
    }

    /// The map editor's ground's heights changed over its vertices from `lo` to `hi` (i, j; #194):
    /// the triangles of the cells round them made again from `heights` (corners, normals). In place
    /// when nothing else holds the shared arena (as between the frame's systems, where the editor's
    /// schedule runs), else in a copy that takes its place (as `place`'s); the triangles stay in their
    /// cells (their x and z don't change). False with no ground.
    pub fn shape_ground(heights: &[f32], lo: (usize, usize), hi: (usize, usize)) -> bool {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let Some(shared) = slot.as_mut().filter(|a| a.ground.is_some()) else { return false };
        match Arc::get_mut(shared) {
            Some(a) => a.reshape_ground(heights, lo, hi),
            None => {
                let mut a = shared.duplicate();
                a.reshape_ground(heights, lo, hi);
                *shared = Arc::new(a);
            }
        }
        true
    }

    /// `shape_ground`'s work on this arena. Nothing on a grid of no cells (which has no triangles;
    /// its last cell's place below would be none, as `GroundGrid::height_at`'s).
    fn reshape_ground(&mut self, heights: &[f32], lo: (usize, usize), hi: (usize, usize)) {
        let Some((grid, first, _)) = self.ground.filter(|g| g.0.cells > 0) else { return };
        let n = grid.cells as usize;
        // (the cells with a changed corner: a vertex's are those either side of it)
        for j in lo.1.saturating_sub(1)..=hi.1.min(n - 1) {
            for i in lo.0.saturating_sub(1)..=hi.0.min(n - 1) {
                let k = first as usize + 2 * (j * n + i);
                for (t, v) in self.tris[k..k + 2].iter_mut().zip(grid.cell_tris(heights, i, j)) {
                    let front = (v[1] - v[0]).cross(v[2] - v[0]).normalize();
                    (t.v, t.front, t.n) = (v, front, front);
                }
            }
        }
    }

    /// The map editor's ground's holes changed over its cells from `lo` to `hi` (i, j; #692, bf_play's
    /// Cut and Fill brushes): `holes` (a flag a cell, `j cells + i`) taken there (`cut_cells`). In place
    /// when nothing else holds the shared arena, else in a copy that takes its place, as
    /// `shape_ground`. False with no ground.
    pub fn cut_ground(holes: &[bool], lo: (usize, usize), hi: (usize, usize)) -> bool {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let Some(shared) = slot.as_mut().filter(|a| a.ground.is_some()) else { return false };
        match Arc::get_mut(shared) {
            Some(a) => a.cut_cells(holes, lo, hi),
            None => {
                let mut a = shared.duplicate();
                a.cut_cells(holes, lo, hi);
                *shared = Arc::new(a);
            }
        }
        true
    }

    /// The cells of the map editor's ground its volume ground has taken over changed over its cells
    /// from `lo` to `hi` (i, j; #714, bf_play's play_editor_volume.rs): `taken` (a flag a cell, `j cells
    /// + i`) taken there (`take_cells`). In place when nothing else holds the shared arena, else in a
    /// copy that takes its place, as `shape_ground`. False with no ground.
    pub fn take_ground(taken: &[bool], lo: (usize, usize), hi: (usize, usize)) -> bool {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let Some(shared) = slot.as_mut().filter(|a| a.ground.is_some()) else { return false };
        match Arc::get_mut(shared) {
            Some(a) => a.take_cells(taken, lo, hi),
            None => {
                let mut a = shared.duplicate();
                a.take_cells(taken, lo, hi);
                *shared = Arc::new(a);
            }
        }
        true
    }

    /// The volume ground's chunks in `chunks` made again (#714, bf_play's play_editor_volume.rs): each
    /// chunk's faces (by its place, in chunks) in place of the ones it had (`put_volume`), none for one
    /// left with none. In place when nothing else holds the shared arena, else in a copy that takes its
    /// place, as `shape_ground`. False with no ground (the volume is the ground's).
    pub fn shape_volume(chunks: &[((i32, i32, i32), Vec<[Vec3; 3]>)]) -> bool {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let Some(shared) = slot.as_mut().filter(|a| a.ground.is_some()) else { return false };
        match Arc::get_mut(shared) {
            Some(a) => chunks.iter().for_each(|(key, faces)| a.put_volume(*key, faces)),
            None => {
                let mut a = shared.duplicate();
                chunks.iter().for_each(|(key, faces)| a.put_volume(*key, faces));
                *shared = Arc::new(a);
            }
        }
        true
    }

    /// This arena with the map editor's ground's cells `taken` by its volume ground and the volume's
    /// `chunks` put in (#714: `take_cells` over the whole ground, then `put_volume`, as `take_ground`
    /// and `shape_volume` do to the shared arena), not put in as the current map's: for the demo's
    /// tests of the volume ground (bf_play's play_editor_volume.rs) with `ending_at_ground`'s arena.
    /// Nothing with no ground.
    pub fn with_volume(mut self, taken: &[bool], chunks: &[((i32, i32, i32), Vec<[Vec3; 3]>)]) -> Arena {
        if let Some((grid, ..)) = self.ground {
            let n = grid.cells as usize;
            self.take_cells(taken, (0, 0), (n, n));
            chunks.iter().for_each(|(key, faces)| self.put_volume(*key, faces));
        }
        self
    }

    /// A slot of the volume ground's that holds nothing (#714, `Slots`): a triangle of no size at `at`,
    /// not terrain, out of the index, of chunk body `body`.
    fn blank(at: Vec3, body: u32) -> Tri {
        Tri { v: [at; 3], n: Vec3::Y, front: Vec3::Y, two_sided: false, duplicate: false, inner: false, floor_back: false, terrain: false,
              material: GROUND_MATERIAL, door: None, liquid: None, piece: None, object: None, blocker: false, hinter: false, body, volume: true }
    }

    /// A face of the volume ground (#714) as the arena keeps it: terrain of the editor's ground's
    /// material (GROUND_MATERIAL), met from its front alone (`Tri::volume`: its winding faces the air,
    /// bf_play's play_editor_cubes.rs), of chunk body `body`; with `add`'s test for one of no size,
    /// which it leaves out (None): a sliver the drawing keeps (under 1e-5 m across, whose front can't
    /// be told) isn't met.
    fn volume_face(v: [Vec3; 3], body: u32) -> Option<Tri> {
        let n = (v[1] - v[0]).cross(v[2] - v[0]);
        if n.length_squared() < 1e-10 {
            return None;
        }
        let front = n.normalize();
        let n = if front.y < 0.0 { -front } else { front };
        Some(Tri { v, n, front, two_sided: false, duplicate: false, inner: false, floor_back: false, terrain: true, material: GROUND_MATERIAL, door: None,
                   liquid: None, piece: None, object: None, blocker: false, hinter: false, body, volume: true })
    }

    /// The volume ground's chunk `key` with `faces` in place of the faces it had (#714, `Slots`): its
    /// old ones out of the index; its new ones written into its slots, or with too many for them into
    /// new slots at the end (half as many again and 16 more, so a stroke's next frames fit), its old
    /// ones left blank; then in the index, the rest of its slots blank. A chunk new to it takes a body
    /// of its own (not a solid one: its faces close round nothing by themselves). Each cell's list of
    /// the index stays in the triangles' order (`index` puts a face in its place).
    fn put_volume(&mut self, key: (i32, i32, i32), faces: &[[Vec3; 3]]) {
        let slots = match self.volume.get(&key).copied() {
            Some(s) => s,
            None if faces.is_empty() => return,
            None => {
                let body = self.bodies;
                self.bodies += 1;
                let at = self.tris.len() as u32;
                self.spans.push((at, at));
                self.detached.push(AtomicBool::new(false));
                self.solid_shell.push(false);
                Slots { body, first: at, cap: 0 }
            }
        };
        let (first, end) = self.spans[slots.body as usize];
        for t in first..end {
            self.unindex(t as usize);
        }
        let made: Vec<Tri> = faces.iter().filter_map(|v| Self::volume_face(*v, slots.body)).collect();
        let at = faces.first().map_or(Vec3::ZERO, |f| f[0]);
        let mut s = slots;
        let n = made.len() as u32;
        if n > s.cap {
            // (its old slots blank, new ones at the end)
            for t in &mut self.tris[s.first as usize..(s.first + s.cap) as usize] {
                *t = Self::blank(at, s.body);
            }
            s.cap = n + n / 2 + 16;
            s.first = self.tris.len() as u32;
            self.tris.extend((0..s.cap).map(|_| Self::blank(at, s.body)));
        }
        for (k, t) in made.into_iter().enumerate() {
            self.tris[s.first as usize + k] = t;
        }
        for t in &mut self.tris[(s.first + n) as usize..(s.first + s.cap) as usize] {
            *t = Self::blank(at, s.body);
        }
        self.spans[s.body as usize] = (s.first, s.first + n);
        for t in s.first..s.first + n {
            self.index(t as usize);
        }
        self.volume.insert(key, s);
    }

    /// This arena without the map editor's volume ground (#714, `without_ground`): every triangle of
    /// its (`Tri::volume`: its faces and its slots, blank or not) taken out of the list and the cells
    /// in one pass, the others moved down in their order (the spans of their bodies, the ground's first
    /// triangle); its chunks' bodies keep their numbers with no triangles. Nothing with none.
    fn drop_volume(&mut self) {
        if self.volume.is_empty() {
            return;
        }
        // (how many are kept before each place, and past the last)
        let mut before = Vec::with_capacity(self.tris.len() + 1);
        let mut kept = 0u32;
        for t in &self.tris {
            before.push(kept);
            kept += !t.volume as u32;
        }
        before.push(kept);
        let gone: Vec<bool> = self.tris.iter().map(|t| t.volume).collect();
        self.tris.retain(|t| !t.volume);
        for list in self.cells.values_mut() {
            list.retain(|&i| !gone[i as usize]);
            for i in list.iter_mut() {
                *i = before[*i as usize];
            }
        }
        self.cells.retain(|_, list| !list.is_empty());
        for s in self.spans.iter_mut() {
            *s = (before[s.0 as usize], before[s.1 as usize]);
        }
        if let Some(g) = self.ground.as_mut() {
            g.1 = before[g.1 as usize];
        }
        self.volume.clear();
    }

    /// Whether the arena has any of the map editor's volume ground (#714): a cell it has taken over.
    /// What play_grenade.rs asks before its sweep against the volume's faces (`ray_rock`), so a map
    /// with none pays nothing more.
    pub fn has_volume(&self) -> bool {
        self.taken > 0
    }

    /// Whether (x, z) is over a cell of the map editor's ground its volume ground has taken over (#714:
    /// `ground_taken`), where its faces are the ground (`in_rock` tells its rock from its caves).
    pub fn over_volume(&self, x: f32, z: f32) -> bool {
        self.taken > 0
            && self.ground.and_then(|(g, ..)| g.cell_at(x, z).map(|(i, j)| j * g.cells as usize + i)).is_some_and(|k| self.ground_taken[k])
    }

    /// Whether `at` is in the rock of the map editor's volume ground (#714), over a cell it has taken
    /// (`over_volume`): the nearest of its faces straight over `at` faces up, the top of rock `at` is
    /// under; facing down (a cave's ceiling, an overhang's underside) or none over it, `at` is in the
    /// air. The faces are wound to face the air (bf_play's play_editor_cubes.rs) and close round the
    /// rock, so the first one up says which side it's on. False anywhere else.
    pub fn in_rock(&self, at: Vec3) -> bool {
        if !self.over_volume(at.x, at.z) {
            return false;
        }
        let mut best: Option<(f32, f32)> = None;
        for &i in self.near(at.x, at.z) {
            let t = &self.tris[i as usize];
            if !t.volume {
                continue;
            }
            if let Some(y) = Self::height_on(t, at.x, at.z).filter(|y| *y > at.y) {
                if best.is_none_or(|(b, _)| y < b) {
                    best = Some((y, t.front.y));
                }
            }
        }
        best.is_some_and(|(_, up)| up > 0.0)
    }

    /// How far along the ray from `origin` along unit `dir` it meets a face of the map editor's volume
    /// ground (#714) from its front (by its winding: the air's side), within `max`, and that face's
    /// normal (its front, facing back along the ray). A grenade's sweep in a cave (bf_play's
    /// play_grenade.rs `into_rock`): its walls, its ceiling, an overhang's underside, which its floor's
    /// check doesn't look for, and its floor too, which that check misses where it rises over the
    /// grenade's height within a step (a chamber's bowl met from its middle: the check looks under that
    /// height alone). None with no volume, and where the flat floor's plane is met first (past the
    /// ground, where no volume is).
    pub fn ray_rock(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, Vec3)> {
        if !self.has_volume() {
            return None;
        }
        self.ray_tri_where(origin, dir, max, |t| t.volume && t.front.dot(dir) < 0.0).and_then(|(d, t)| t.map(|t| (d, t.front)))
    }

    /// The volume ground's chunks with faces in the arena and how many faces they have in all (#714),
    /// for the log (bf_play's BF_GROUND_LOG).
    pub fn volume_counts(&self) -> (usize, usize) {
        let faces = |s: &Slots| (self.spans[s.body as usize].1 - self.spans[s.body as usize].0) as usize;
        (self.volume.values().filter(|s| faces(s) > 0).count(), self.volume.values().map(faces).sum())
    }

    /// The map editor's ground (#194), if the arena has one.
    pub fn ground_grid(&self) -> Option<GroundGrid> {
        self.ground.map(|g| g.0)
    }

    /// How many of the map editor's ground's cells are holes (#692).
    pub fn holes(&self) -> usize {
        self.holes as usize
    }

    /// How many of the map editor's ground's cells its volume ground has taken over (#714, `take_cells`).
    pub fn taken(&self) -> usize {
        self.taken as usize
    }

    /// Whether (x, z) is over a hole in the map editor's ground (#692: a cell cut out, `ground_holes`),
    /// where nothing is: the cell it's in (`GroundGrid::cell_at`) is one.
    pub fn over_hole(&self, x: f32, z: f32) -> bool {
        self.holes > 0 && self.ground.and_then(|(g, ..)| g.cell_at(x, z)).is_some_and(|(i, j)| self.hole(i as isize, j as isize))
    }

    /// Whether cell (i, j) of the map editor's ground is a hole (#692); not one off the grid.
    fn hole(&self, i: isize, j: isize) -> bool {
        let n = self.ground.map_or(0, |g| g.0.cells as isize);
        i >= 0 && j >= 0 && i < n && j < n && self.ground_holes[(j * n + i) as usize]
    }

    /// Whether nothing is under (x, z): past the edge of a map that ends at its ground (#674,
    /// `past_edge`), or over a hole in its ground (#692, `over_hole`, on any map with the editor's
    /// ground). What falls there falls on (bf_play's play_editor_edge.rs).
    pub fn over_void(&self, x: f32, z: f32) -> bool {
        self.past_edge(x, z) || self.over_hole(x, z)
    }

    /// Whether the map has anywhere with nothing under it (`over_void`): it ends at its ground (#674,
    /// `edge`), or its ground has a hole (#692). Where bf_play's play_editor_edge.rs takes what has
    /// fallen far enough out of the world.
    pub fn has_void(&self) -> bool {
        self.edge().is_some() || self.holes > 0
    }

    /// Whether a place at (x, z) `inset` m or more from the void (`over_void`) is clear of it (#692):
    /// no hole of the map editor's ground within `inset` of it (a hole's cell, its square seen from
    /// above) and, on a map that ends at its ground, that far in from its edge. What bf_play's
    /// play_editor_edge.rs `onto_ground` brings a character onto.
    pub fn clear_of_void(&self, at: Vec2, inset: f32) -> bool {
        let Some((grid, ..)) = self.ground else { return true };
        if self.ends_at_ground {
            let (lo, hi) = grid.bounds();
            if (at - lo).min_element() < inset || (hi - at).min_element() < inset {
                return false;
            }
        }
        if self.holes == 0 {
            return true;
        }
        let s = grid.spacing;
        let (fi, fj) = ((at.x - grid.origin.x) / s, (at.y - grid.origin.y) / s);
        let r = inset / s;
        for j in (fj - r).floor() as isize - 1..=(fj + r).floor() as isize + 1 {
            for i in (fi - r).floor() as isize - 1..=(fi + r).floor() as isize + 1 {
                if !self.hole(i, j) {
                    continue;
                }
                let lo = grid.origin + Vec2::new(i as f32, j as f32) * s;
                if at.clamp(lo, lo + Vec2::splat(s)).distance(at) < inset {
                    return false;
                }
            }
        }
        true
    }

    /// The middle of the cell of the map editor's ground nearest `at` that is clear of the void by
    /// `inset` (`clear_of_void`, #692): searched outward from the cell `at` is in (or the grid's
    /// nearest), a ring of cells at a time, until a ring can't hold one nearer than the best found.
    /// None with no ground, or none clear (a ground cut away whole).
    pub fn nearest_clear(&self, at: Vec2, inset: f32) -> Option<Vec2> {
        let (grid, ..) = self.ground?;
        let n = grid.cells as isize;
        if n == 0 {
            return None;
        }
        let s = grid.spacing;
        let at_cell = |x: f32, o: f32| (((x - o) / s).floor() as isize).clamp(0, n - 1);
        let (ci, cj) = (at_cell(at.x, grid.origin.x), at_cell(at.y, grid.origin.y));
        let mut best: Option<(f32, Vec2)> = None;
        for k in 0..n {
            if best.is_some_and(|(d, _)| (k as f32 - 1.0) * s > d) {
                break;
            }
            for j in (cj - k).max(0)..=(cj + k).min(n - 1) {
                for i in (ci - k).max(0)..=(ci + k).min(n - 1) {
                    // (the ring k cells out only)
                    if (i - ci).abs().max((j - cj).abs()) != k {
                        continue;
                    }
                    let mid = grid.origin + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * s;
                    let d = mid.distance(at);
                    if best.is_none_or(|(b, _)| d < b) && !self.hole(i, j) && self.clear_of_void(mid, inset) {
                        best = Some((d, mid));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The flat test floor's plane at (x, z) (its height), if the arena is the flat floor's, its
    /// plane goes on past the map editor's ground (`plane`) and the ground (#194) isn't there.
    fn flat_at(&self, x: f32, z: f32) -> Option<f32> {
        self.plane().filter(|_| !self.ground.is_some_and(|(g, ..)| g.covers(x, z)))
    }

    /// The flat test floor's plane's height, if the arena is the flat floor's and has its plane: none
    /// on a map that ends at the map editor's ground (`ends_at_ground`, #674), where the plane is
    /// neither drawn (bf_play's play_editor_ground.rs `draw_ground`) nor met.
    fn plane(&self) -> Option<f32> {
        self.flat.filter(|_| !self.ends_at_ground)
    }

    /// Where a map that ends at the map editor's ground (#674, `ends_at_ground`) ends: its ground's
    /// least and greatest (x, z) (`GroundGrid::bounds`). None on any other map, whose floor's plane
    /// or level collision goes on.
    pub fn edge(&self) -> Option<(Vec2, Vec2)> {
        self.ground.filter(|_| self.ends_at_ground).map(|(g, ..)| g.bounds())
    }

    /// Whether (x, z) is past the edge of a map that ends at its ground (`edge`): outside the ground
    /// seen from above, where nothing is under it. False on any other map, and on the edge itself.
    pub fn past_edge(&self, x: f32, z: f32) -> bool {
        self.edge().is_some_and(|(lo, hi)| x < lo.x || x > hi.x || z < lo.y || z > hi.y)
    }

    /// The flat floor's plane at height `g` round the box `lo`..`hi` (seen from above), as faces
    /// for `hull_triangles_except` and `faces_near`: one triangle round it (its corner a metre short
    /// of the box's least, its legs three times the box's size and a metre along x and z), wound
    /// the way `up` says ((v1 - v0) x (v2 - v0) up or down); where the map editor's ground (#194)
    /// meets the box a metre wider, the plane's parts of that box outside the ground instead (two
    /// triangles each, up to four).
    fn flat_faces(&self, g: f32, lo: Vec3, hi: Vec3, up: bool) -> Vec<[Vec3; 3]> {
        let wound = |a: Vec3, b: Vec3, c: Vec3| if up { [a, c, b] } else { [a, b, c] };
        let (blo, bhi) = (Vec2::new(lo.x, lo.z) - Vec2::ONE, Vec2::new(hi.x, hi.z) + Vec2::ONE);
        let ground = self.ground.map(|(grid, ..)| grid.bounds()).filter(|(glo, ghi)| glo.x < bhi.x && ghi.x > blo.x && glo.y < bhi.y && ghi.y > blo.y);
        let Some((glo, ghi)) = ground else {
            let size = (hi - lo).max_element() + 1.0;
            let corner = Vec3::new(lo.x - 1.0, g, lo.z - 1.0);
            return vec![wound(corner, corner + Vec3::X * size * 3.0, corner + Vec3::Z * size * 3.0)];
        };
        let (x0, x1) = (glo.x.max(blo.x), ghi.x.min(bhi.x));
        let parts = [(blo.x, blo.y, glo.x, bhi.y), (ghi.x, blo.y, bhi.x, bhi.y), (x0, blo.y, x1, glo.y), (x0, ghi.y, x1, bhi.y)];
        let mut out = vec![];
        for (ax, az, bx, bz) in parts.into_iter().map(|(ax, az, bx, bz)| (ax.max(blo.x), az.max(blo.y), bx.min(bhi.x), bz.min(bhi.y))) {
            if bx > ax && bz > az {
                let p = |x: f32, z: f32| Vec3::new(x, g, z);
                out.push(wound(p(ax, az), p(bx, az), p(ax, bz)));
                out.push(wound(p(bx, az), p(bx, bz), p(ax, bz)));
            }
        }
        out
    }

    /// Puts a placed object's collision into the current map's arena (the test tools' scenery,
    /// #185): `tris` (corners in the object's own frame, `physics_tris`, and their material)
    /// placed by `at`, solid as a level's placed objects are, under an object number of its own
    /// (`next_object`, #622: none of the level's), which is given back with the arena: the map
    /// editor's selection moves and deletes the piece's collision by it (`movable`, `take_out`). On
    /// the flat test floor (no arena) an arena of its ground at `ground` is made first. The shared
    /// arena is read-only, so a copy with the triangles added takes its place: whoever holds the
    /// old one this frame keeps it until they let it go.
    pub fn place(tris: &[([Vec3; 3], u8)], at: Mat4, ground: f32) -> (Arc<Arena>, u32) {
        Arena::place_with_blocker(tris, &[], at, ground)
    }

    /// `place` for an object that has a blocker of its own as well, as most of a level's have (`place_vehicle`): `blocker`,
    /// in the object's frame too, holds characters and lets shots, grenades and the camera by (`Tri::blocker`). The
    /// troop ship's rooms have one for their rails (#983, `crate::troop_ship`).
    pub fn place_with_blocker(tris: &[([Vec3; 3], u8)], blocker: &[([Vec3; 3], u8)], at: Mat4, ground: f32) -> (Arc<Arena>, u32) {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let (a, object) = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate).with_piece(tris, at);
        let a = Arc::new(a.with_blocker(blocker, at, object, None));
        *slot = Some(a.clone());
        (a, object)
    }

    /// `place` for several pieces at once (#725, the switches of the doors the map editor places): the arena is
    /// copied once for the lot. On a large made map a copy takes 20 to 50 ms, and one for each of sixty switches
    /// stood the game still for more than a second. Each piece's object number, or None for one without triangles.
    pub fn place_all(pieces: &[(&[([Vec3; 3], u8)], Mat4)], ground: f32) -> Vec<Option<u32>> {
        if pieces.iter().all(|p| p.0.is_empty()) {
            return vec![None; pieces.len()];
        }
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let (a, objects) = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate).with_pieces(pieces);
        *slot = Some(Arc::new(a));
        objects
    }

    /// This arena with several placed pieces' collision added (`with_piece`), each under a number of its own; None,
    /// and no number taken, for one without triangles.
    pub fn with_pieces(self, pieces: &[(&[([Vec3; 3], u8)], Mat4)]) -> (Arena, Vec<Option<u32>>) {
        pieces.iter().fold((self, vec![]), |(a, mut objects), &(tris, at)| {
            if tris.is_empty() {
                objects.push(None);
                return (a, objects);
            }
            let (a, object) = a.with_piece(tris, at);
            objects.push(Some(object));
            (a, objects)
        })
    }

    /// This arena with a placed piece's collision added (`place`): one body, its triangles placed by
    /// `at`, all of the next object number (`next_object`), which is given back.
    pub fn with_piece(mut self, tris: &[([Vec3; 3], u8)], at: Mat4) -> (Arena, u32) {
        let object = self.next_object;
        self.next_object += 1;
        let first = self.tris.len();
        for (t, m) in tris {
            self.add(t.map(|v| at.transform_point3(v)), false, None, *m);
        }
        for t in &mut self.tris[first..] {
            t.object = Some(object);
        }
        self.has_objects |= self.tris.len() > first;
        self.new_body(first);
        (self, object)
    }

    /// Puts a turret the map editor placed (#538), or a stand (#614: `remains` empty, no wreck), into the
    /// current map's arena, as the level's own turrets and static objects with hit points are in it (`Arena::new`: a placed object that has hit points is a breakable one):
    /// its collision `tris` (corners in its own frame, `physics_tris`, and their material) placed
    /// by `at`, belonging to a placed object numbered past every level object's (`next_object`,
    /// given back with the arena: what `ray_object`, `body_object` and the turret's own sight ray
    /// name it by, and what the map editor's selection moves it by, #622) and to breakable
    /// `number` (its place in the scenery's list, so `breakable`, `is_dead`, `set_broken` and the
    /// shots' `ray_breakable` find it) while it stands, and what it leaves behind, one body each
    /// of `remains` (its debris list's game objects: the wreck), blocking once it is broken. The
    /// breakables' flags are made up to `number` (the ones in between belong to the breakables the
    /// editor put down without collision, `scenery::LateBreakable`, which `Arena` knows nothing of).
    /// A copy takes the shared arena's place, as `place` does; on the flat test floor an arena of
    /// its ground at `ground` is made first.
    pub fn place_turret(tris: &[([Vec3; 3], u8)], remains: &[Vec<([Vec3; 3], u8)>], at: Mat4, ground: f32, number: usize) -> (Arc<Arena>, u32) {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let a = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate);
        let object = a.next_object;
        let a = Arc::new(a.with_turret(tris, remains, at, object, number));
        *slot = Some(a.clone());
        (a, object)
    }

    /// This arena with a turret's collision added (`place_turret`) under object number `object`
    /// (the next ones are past it).
    fn with_turret(mut self, tris: &[([Vec3; 3], u8)], remains: &[Vec<([Vec3; 3], u8)>], at: Mat4, object: u32, number: usize) -> Arena {
        self.next_object = self.next_object.max(object + 1);
        while self.broken.len() <= number {
            self.broken.push(AtomicBool::new(false));
            self.dead.push(AtomicBool::new(false));
            self.gone.push(AtomicBool::new(false));
        }
        self.breakable_of.insert(object as usize, number as u32);
        let first = self.tris.len();
        for (t, m) in tris {
            self.add(t.map(|v| at.transform_point3(v)), false, None, *m);
        }
        for t in &mut self.tris[first..] {
            t.piece = Some((number as u32, false));
            t.object = Some(object);
        }
        // (a turret whose model has no collision puts nothing here: then no triangle is an object's)
        self.has_objects |= self.tris.len() > first;
        self.new_body(first);
        for wreck in remains {
            let first = self.tris.len();
            for (t, m) in wreck {
                self.add(t.map(|v| at.transform_point3(v)), false, None, *m);
            }
            for t in &mut self.tris[first..] {
                t.piece = Some((number as u32, true));
            }
            self.new_body(first);
        }
        self
    }

    /// Puts a hummer the map editor placed (#662) into the current map's arena as a level has its own
    /// (`Arena::new`): its collision `tris` placed by `at` as `place_turret` puts a turret's (no wreck: the
    /// hummer's type has no debris list), and its blocker `blocker` (the archetype's blocker surface,
    /// `Game::archetype_blocker`, in its own frame) at the same transform, as every level places one
    /// with each of its placements (a `<blocker physics-id="4" object-instance=..>`, PID_BLOCKER, at its
    /// owner's transform): a wall characters meet and shots don't (`Tri::blocker`), belonging to the same
    /// object number and breakable `number`, so `movable`, `move_object` and `take_out` take it along
    /// with the collision. The object number is given back with the arena; a copy takes the shared
    /// arena's place, as `place` does; on the flat test floor an arena of its ground at `ground` is made
    /// first.
    pub fn place_vehicle(tris: &[([Vec3; 3], u8)], blocker: &[([Vec3; 3], u8)], at: Mat4, ground: f32, number: usize) -> (Arc<Arena>, u32) {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let a = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate);
        let object = a.next_object;
        let a = Arc::new(a.with_turret(tris, &[], at, object, number).with_blocker(blocker, at, object, Some(number)));
        *slot = Some(a.clone());
        (a, object)
    }

    /// This arena with a placed object's blocker added (`place_vehicle`, `place_with_blocker`): one body, `tris`
    /// placed by `at`, each a blocker (`Tri::blocker`, not a hinter) of object `object` and breakable `number` (if it
    /// is one), as `Arena::new` takes a level's blocker that names its owner. None (an archetype without one):
    /// nothing added.
    pub(crate) fn with_blocker(mut self, tris: &[([Vec3; 3], u8)], at: Mat4, object: u32, number: Option<usize>) -> Arena {
        if tris.is_empty() {
            return self;
        }
        let first = self.tris.len();
        for (t, m) in tris {
            self.add(t.map(|v| at.transform_point3(v)), false, None, *m);
        }
        for t in &mut self.tris[first..] {
            t.piece = number.map(|n| (n as u32, false));
            t.object = Some(object);
            t.blocker = true;
        }
        self.has_objects |= self.tris.len() > first;
        self.new_body(first);
        self
    }

    /// Puts the doors the map editor placed that work (#725) into the current map's arena, as `place` puts
    /// a piece that stands still, but any number of them at once: the arena is copied once for the lot. A
    /// copy takes 25 to 55 ms on a made map of 420,000 to 450,000 triangles, and such a map has dozens of
    /// doors that are ready in the same frame. Each is its triangles (`DoorTris`, corners in its own
    /// frame, and their material) and where it stands, added as `with_door` adds one, in the order given.
    /// Gives back each one's object number and its leaves' two flags, in that order too. With no door
    /// nothing is copied and no arena is made. The arena is locked while `doors` is read, so it mustn't
    /// ask for the shared arena itself.
    pub fn place_doors<'a>(doors: impl IntoIterator<Item = (&'a DoorTris, Mat4)>, ground: f32) -> Vec<(u32, [usize; 2])> {
        Arena::put_doors(&mut ARENA.write().unwrap_or_else(|e| e.into_inner()), doors, ground)
    }

    /// `place_doors` into `slot`, the shared arena's place (`ARENA`'s; the tests' own).
    fn put_doors<'a>(slot: &mut Option<Arc<Arena>>, doors: impl IntoIterator<Item = (&'a DoorTris, Mat4)>, ground: f32) -> Vec<(u32, [usize; 2])> {
        let mut doors = doors.into_iter().peekable();
        if doors.peek().is_none() {
            return vec![];
        }
        let mut a = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate);
        let mut put = vec![];
        for (tris, at) in doors {
            let (object, flags);
            (a, object, flags) = a.with_door(tris, at);
            put.push((object, flags));
        }
        *slot = Some(Arc::new(a));
        put
    }

    /// This arena with a placed door's collision added (`place_doors`), its triangles placed by `at`, all of
    /// the next object number (`next_object`), which is given back. `tris`' three parts are a body each: what
    /// of it stays put (its frame, and a leaf that doesn't work), its working leaves shut, and the same leaves
    /// standing open. The last two are a door's leaves (`Tri::door`) with a flag each of their own, past the
    /// level's doors' and those placed before: given back too, in that order, for `set_door_open` to take the
    /// leaves out where they aren't. The door starts shut. A level's door blocks nowhere once open; here its
    /// open leaves can block too (the dropship's ramp is walked on, the hut's doors stand out from it), as in
    /// a placed one that stays open (#1001).
    pub fn with_door(mut self, tris: &DoorTris, at: Mat4) -> (Arena, u32, [usize; 2]) {
        let object = self.next_object;
        self.next_object += 1;
        let flags = [self.doors.len(), self.doors.len() + 1];
        self.doors.extend([AtomicBool::new(false), AtomicBool::new(true)]);
        let before = self.tris.len();
        for (part, flag) in [(&tris.still, None), (&tris.shut, Some(flags[0] as u32)), (&tris.open, Some(flags[1] as u32))] {
            let first = self.tris.len();
            for (t, m) in part {
                self.add(t.map(|v| at.transform_point3(v)), false, flag, *m);
            }
            if self.tris.len() == first {
                continue;
            }
            for t in &mut self.tris[first..] {
                t.object = Some(object);
            }
            self.new_body(first);
        }
        self.has_objects |= self.tris.len() > before;
        (self, object, flags)
    }

    /// Whether any of the arena's triangles belongs to a placed object (`Tri::object`): a level's
    /// objects, or what the editor put on the flat floor, its turrets (`place_turret`) and its pieces
    /// of scenery (`place`, #622). The flat floor's arena otherwise holds only its ground, which
    /// belongs to none, so what looks at objects by the arena (the turrets' sight, the crosshair)
    /// uses it only when it has some. A flag (`Arena::has_objects`), not a scan of the triangles: it is asked every
    /// frame.
    pub fn has_objects(&self) -> bool {
        self.has_objects
    }

    /// How many placed objects the arena has numbered: the level's, and one more with each thing put
    /// down on it (`place` and the like), so it tells whether anything has been since (#725: where a
    /// door's switch looks for its wall again).
    pub fn objects(&self) -> u32 {
        self.next_object
    }

    /// Finds out whether any triangle belongs to a placed object (`Tri::object`) and keeps it for
    /// `has_objects`: once, as `new` ends. (`with_turret` sets it as it adds a turret's.)
    fn mark_objects(&mut self) {
        self.has_objects = self.tris.iter().any(|t| t.object.is_some());
    }

    fn near(&self, x: f32, z: f32) -> &[u32] {
        self.cells.get(&cell(x, z)).map_or(&[], |v| v.as_slice())
    }

    /// Open or close door `i` (its leaves stop or start blocking).
    pub fn set_door_open(&self, i: usize, open: bool) {
        if let Some(d) = self.doors.get(i) {
            d.store(open, Ordering::Relaxed);
        }
    }

    /// A triangle of the static index that blocks now (`live`), and isn't one of a body taken out
    /// of the index because its object moves (`detached`, #553: its copy in `moving` stands in).
    fn solid(&self, t: &Tri) -> bool {
        self.live(t) && !(self.moves.load(Ordering::Relaxed) && self.detached.get(t.body as usize).is_some_and(|d| d.load(Ordering::Relaxed)))
    }

    /// A triangle that blocks now (not an open door's leaf, nor a broken object's, nor the
    /// remains of one not broken yet), wherever it is: a moving object's copies are asked this.
    fn live(&self, t: &Tri) -> bool {
        t.liquid.is_none() && t.door.is_none_or(|d| !self.doors[d as usize].load(Ordering::Relaxed))
            && t.piece.is_none_or(|(b, after)| self.broken[b as usize].load(Ordering::Relaxed) == after)
    }

    /// The moving objects (#553, `Moving`) as they are now, while any is: a read of them for one
    /// query, let go before it asks another (the lock is never taken twice on one thread).
    fn movers(&self) -> Option<RwLockReadGuard<'_, Vec<Moving>>> {
        self.moves.load(Ordering::Relaxed).then(|| self.moving.read().unwrap_or_else(|e| e.into_inner()))
    }

    /// Whether any placed object moves (#553): what a caller asks before a query only a moving
    /// object answers (play.rs's carry, `carry`).
    pub fn has_moving(&self) -> bool {
        self.moves.load(Ordering::Relaxed)
    }

    /// Makes placed object `object` movable (#553): its index in `Level::objects` (or, past them,
    /// what the map editor put down: a scenery piece, a turret, a stand, #622, #623), its triangles
    /// put in at `rest` (its placement: the level's transform for it, or where the editor put it).
    /// Its bodies, those of its own triangles and of its level blocker
    /// (`Tri::object`) and, for a breakable one, what it leaves behind (`Tri::piece`), are copied
    /// out (`Moving`) and left out of the static index from now on (`detached`); the copies stand
    /// where the arena had them until `move_object` moves them, so the object is met exactly as
    /// before until then. A liquid's volume goes with its copies too (#625): the liquid queries
    /// read them where it is (`liquid_tris`). Ok once it's movable (an object already is: Ok
    /// again); not for one with no collision (`Unmovable`), nor one taken out (`take_out`: its
    /// bodies are detached with no copy).
    /// The static index isn't rebuilt and the arena isn't copied (`place`'s 7-12 ms): only the flags
    /// change.
    pub fn movable(&self, object: u32, rest: Mat4) -> Result<(), Unmovable> {
        if self.moving.read().unwrap_or_else(|e| e.into_inner()).iter().any(|o| o.object == object) {
            return Ok(());
        }
        let breakable = self.breakable(object as usize);
        // (a body detached with no copy of its object's is one taken out for good, `take_out`)
        let bodies: Vec<u32> = (0..self.spans.len() as u32).filter(|&b| {
            let (first, end) = self.spans[b as usize];
            !self.detached[b as usize].load(Ordering::Relaxed) && self.tris[first as usize..end as usize].first()
                .is_some_and(|t| t.object == Some(object) || breakable.is_some_and(|b| t.piece.is_some_and(|p| p.0 as usize == b)))
        }).collect();
        let span = |b: u32| {
            let (first, end) = self.spans[b as usize];
            &self.tris[first as usize..end as usize]
        };
        if bodies.is_empty() {
            return Err(Unmovable::NoCollision);
        }
        let liquid = bodies.iter().any(|&b| span(b).iter().any(|t| t.liquid.is_some()));
        let (mut base, mut twins) = (vec![], vec![]);
        for &b in &bodies {
            let at = base.len() as u32;
            twins.extend(shell(span(b)).1.into_iter().map(|(x, y)| (at + x as u32, at + y as u32)));
            base.extend_from_slice(span(b));
        }
        let mut o = Moving { object, breakable, bodies, liquid, rest, base, twins, at: rest, old: rest.w_axis.truncate(), moved: false, tris: vec![],
                             lo: Vec3::ZERO, hi: Vec3::ZERO };
        o.place();
        let mut moving = self.moving.write().unwrap_or_else(|e| e.into_inner());
        for &b in &o.bodies {
            self.detached[b as usize].store(true, Ordering::Relaxed);
        }
        moving.push(o);
        self.moves.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Moves placed object `object` (made movable, `movable`) to `to`, its placement (as a level
    /// gives one), with its collision, its blocker and its shootable faces (#553); false if it
    /// isn't movable. As a platform's position setters do (its vtable +0x38 0x15f360 and +0x44
    /// 0x15f400): its position before the move is kept (+0x1b0..+0x1b8), what `carry` measures
    /// the move from, and it's marked moved (+0x1bc bit 1) until `settle_moves`. A move to where
    /// it is changes nothing but those. Its copies are moved, the static index left alone: a few
    /// microseconds for the hummer's 588 triangles. A broken object (`set_broken`) isn't moved, so
    /// what it leaves behind stays where it broke, as the drawn remains do (bf_play's
    /// play_scenery.rs makes them where the object was): in the game they're a new object of their
    /// own, made from its debris list as it breaks (FUN_00157260), and the broken one is taken out
    /// of the world once its countdown ends (FUN_0015ae30 -> FUN_000db3e0). True still: it's
    /// movable.
    pub fn move_object(&self, object: u32, to: Mat4) -> bool {
        if !self.moves.load(Ordering::Relaxed) {
            return false;
        }
        let mut moving = self.moving.write().unwrap_or_else(|e| e.into_inner());
        let Some(o) = moving.iter_mut().find(|o| o.object == object) else { return false };
        if o.breakable.is_some_and(|b| self.is_broken(b)) {
            return true;
        }
        o.old = o.at.w_axis.truncate();
        o.moved = true;
        if o.at != to {
            o.at = to;
            o.place();
        }
        true
    }

    /// Placed object `object`'s collision taken out of the arena for good (#622: a piece, turret or
    /// stand the map editor's selection deleted, whose undo puts a new one in under a new number):
    /// its bodies, found as `movable` finds them, are left out of the static index (`detached`) and
    /// its copies, if it moved, dropped, so no query meets it anywhere. The static index isn't
    /// rebuilt nor the arena copied, as for a move. False if it has no collision here (none, or
    /// taken out already).
    pub fn take_out(&self, object: u32) -> bool {
        let breakable = self.breakable(object as usize);
        let mut moving = self.moving.write().unwrap_or_else(|e| e.into_inner());
        let had = moving.len();
        moving.retain(|o| o.object != object);
        let mut found = moving.len() < had;
        for (b, &(first, end)) in self.spans.iter().enumerate() {
            let mine = self.tris[first as usize..end as usize].first()
                .is_some_and(|t| t.object == Some(object) || breakable.is_some_and(|b| t.piece.is_some_and(|p| p.0 as usize == b)));
            if mine && !self.detached[b].swap(true, Ordering::Relaxed) {
                found = true;
            }
        }
        // (the detached bodies are left out only while this is set: `solid`)
        if found {
            self.moves.store(true, Ordering::Relaxed);
        }
        found
    }

    /// Placed object `object`'s collision back where its placement put it (#800: bf_play's squad
    /// deathmatch puts the map's hummers back at a new round, play_round_hummers.rs): its copies,
    /// if it moved, dropped, and its bodies, found as `movable` finds them, back in the static
    /// index (`detached` cleared), whether it was made movable or taken out (`take_out`: a hummer
    /// swapped for its wreck). `movable` makes it movable again from there. The static index isn't
    /// rebuilt nor the arena copied, as for a move. False if it has no collision here.
    pub fn put_back(&self, object: u32) -> bool {
        let breakable = self.breakable(object as usize);
        let mut moving = self.moving.write().unwrap_or_else(|e| e.into_inner());
        moving.retain(|o| o.object != object);
        let mut found = false;
        for (b, &(first, end)) in self.spans.iter().enumerate() {
            let mine = self.tris[first as usize..end as usize].first()
                .is_some_and(|t| t.object == Some(object) || breakable.is_some_and(|b| t.piece.is_some_and(|p| p.0 as usize == b)));
            if mine {
                self.detached[b].store(false, Ordering::Relaxed);
                found = true;
            }
        }
        found
    }

    /// Breakable `b` whole again (#800, with `put_back`): no longer dead, broken or gone
    /// (`set_dead`, `set_broken`, `set_gone`), so it blocks, is shot and stands as at the map's
    /// start.
    pub fn mend(&self, b: usize) {
        for flags in [&self.dead, &self.broken, &self.gone] {
            if let Some(x) = flags.get(b) {
                x.store(false, Ordering::Relaxed);
            }
        }
    }

    /// Where movable object `object` is now (`move_object`), if it's movable.
    pub fn moving_place(&self, object: u32) -> Option<Mat4> {
        self.movers()?.iter().find(|o| o.object == object).map(|o| o.at)
    }

    /// Where the object that is breakable `b` is now, if it's movable (`move_object`): what a shot
    /// that meets it keeps with its hit, so its hole, laid a few frames later, is laid on the face
    /// the shot met wherever that has gone since (bf_play's play_fx.rs `tie_decals`).
    pub fn breakable_place(&self, b: usize) -> Option<Mat4> {
        self.movers()?.iter().find(|o| o.breakable == Some(b)).map(|o| o.at)
    }

    /// The moving objects brought up to date for the frame (#553), as a platform's update does
    /// (its vtable +0x6c, 0x15f4a0, which FUN_00156290 runs once a frame, before the carry reads
    /// the platform): one not moved since the last call has its position before its last move set
    /// to where it is (it carries nothing, `carry`), and every one's moved mark is cleared. Called
    /// once a frame before the characters are carried (play.rs `update_player`).
    pub fn settle_moves(&self) {
        if !self.moves.load(Ordering::Relaxed) {
            return;
        }
        for o in self.moving.write().unwrap_or_else(|e| e.into_inner()).iter_mut() {
            if !o.moved {
                o.old = o.at.w_axis.truncate();
            }
            o.moved = false;
        }
    }

    /// The move a character standing at (x, z), its feet under `top`, is carried by this frame
    /// (#553): where its floor (`floor_at`'s) is a moving object's face, the change in x and z of
    /// that object's position since before its last move (`move_object`, `settle_moves`), unless
    /// it's nothing. The character update's carry on a platform (FUN_0011caa0, 0x11da43-0x11daeb,
    /// after the physics step FUN_0012cd10): with its ground object (char+0x448) of type 0x1a
    /// (OT_PLATFORM), the platform is brought up to date (FUN_00156290), its position less the one
    /// FUN_0010ff50 gives (before its last move) is taken in x and z, and when the square of that
    /// is over 0 the character is set there by (dx, 0, dz) (its vtable +0x48): no turn and no
    /// height. The game carries on its platforms alone, which nothing in the data moves (the m05
    /// elevators, #236). Reloaded carries on any object that moves, its own choice: the mover-triggers
    /// move type-2 objects (m02's bridges, objecttypes-m02_a.xml h_012509b5; #747), which the game
    /// doesn't carry on, but each one in the data that runs goes straight up or down, where the carry
    /// is nothing (m07_b's spinner, which would turn, has only OPERATE).
    pub fn carry(&self, x: f32, z: f32, top: f32, who: Mover) -> Option<Vec2> {
        if !self.moves.load(Ordering::Relaxed) {
            return None;
        }
        let body = self.floor_tri(x, z, top, who.body())?.1?.body;
        let moving = self.movers()?;
        let o = moving.iter().find(|o| o.bodies.contains(&body))?;
        let d = Vec2::new(o.at.w_axis.x - o.old.x, o.at.w_axis.z - o.old.z);
        (d.length_squared() > 0.0).then_some(d)
    }

    /// Body `body`'s faces that block now (`live`, not a twin's second), wherever it is: a moving
    /// object's copies (#553) or the static index's.
    fn faces_of(&self, body: u32) -> Vec<Tri> {
        if let Some(moving) = self.movers() {
            if let Some(o) = moving.iter().find(|o| o.bodies.contains(&body)) {
                return o.tris.iter().filter(|t| t.body == body && !t.duplicate && self.live(t)).copied().collect();
            }
        }
        let Some(&(first, end)) = self.spans.get(body as usize) else { return vec![] };
        self.tris[first as usize..end as usize].iter().filter(|t| !t.duplicate && self.solid(t)).copied().collect()
    }

    /// The breakable index of level object `object` (its place in `Level::objects`), if it has hit
    /// points (`Game::shootable`; whether it breaks is `Game::breakable`'s).
    pub fn breakable(&self, object: usize) -> Option<usize> {
        self.breakable_of.get(&object).map(|&b| b as usize)
    }

    /// The box round each breakable object's own collision, by its breakable number (`breakable`): the least and
    /// greatest corner of its triangles that block now (`solid`: its own parts' and its level blocker's, `Tri::piece`
    /// (b, false), not a liquid; one broken, or taken out of the static index because it moves, #553, has none, and
    /// what it leaves behind isn't it). What bf_play's play_vehicle_impacts.rs (#557) tests a driven hummer's body
    /// against to break what it runs into. The boxes are where the level put the objects, taken once: an object that
    /// moves afterwards (`breakable_place` is Some: a hummer's cargo, one the map editor has moved) has a stale box, so
    /// the caller leaves those out rather than ram them where they were. One more pass over the triangles, a few
    /// milliseconds on the biggest level.
    pub fn breakable_boxes(&self) -> HashMap<usize, (Vec3, Vec3)> {
        let mut out: HashMap<usize, (Vec3, Vec3)> = HashMap::new();
        for t in self.tris.iter().filter(|t| t.liquid.is_none() && t.piece.is_some_and(|p| !p.1) && self.solid(t)) {
            let Some((b, _)) = t.piece else { continue };
            let (lo, hi) = (t.v[0].min(t.v[1]).min(t.v[2]), t.v[0].max(t.v[1]).max(t.v[2]));
            out.entry(b as usize).and_modify(|e| *e = (e.0.min(lo), e.1.max(hi))).or_insert((lo, hi));
        }
        out
    }

    /// Break breakable `b` (or mend it): its own triangles and blocker stop blocking, what it
    /// leaves behind starts.
    pub fn set_broken(&self, b: usize, broken: bool) {
        if let Some(x) = self.broken.get(b) {
            x.store(broken, Ordering::Relaxed);
        }
    }

    /// Whether breakable `b` is broken (the trigger runtime's DESTROYED from a level object,
    /// play_triggers.rs).
    pub fn is_broken(&self, b: usize) -> bool {
        self.broken.get(b).is_some_and(|x| x.load(Ordering::Relaxed))
    }

    /// Breakable `b`'s hit points have run out (play_scenery.rs): the trigger runtime sends its
    /// DESTROYED (FUN_00157260), whether it breaks or stays (#263).
    pub fn set_dead(&self, b: usize) {
        if let Some(x) = self.dead.get(b) {
            x.store(true, Ordering::Relaxed);
        }
    }

    /// Whether breakable `b` has died (`set_dead`).
    pub fn is_dead(&self, b: usize) -> bool {
        self.dead.get(b).is_some_and(|x| x.load(Ordering::Relaxed))
    }

    /// Breakable `b` is taken out of the world (#308): its break's countdown is out
    /// (play_scenery.rs, FUN_0015ae30 -> FUN_000db3e0) or a destroyer-trigger took it away
    /// (play_triggers.rs). The effects and lamps hung on it go on that frame (play_placed_fx.rs,
    /// play_lamps.rs): `Arena::set_broken` is earlier, its collision going at the break.
    pub fn set_gone(&self, b: usize) {
        if let Some(x) = self.gone.get(b) {
            x.store(true, Ordering::Relaxed);
        }
    }

    /// Whether breakable `b` has been taken out of the world (`set_gone`).
    pub fn is_gone(&self, b: usize) -> bool {
        self.gone.get(b).is_some_and(|x| x.load(Ordering::Relaxed))
    }

    /// The liquids' triangles that may lie over or under (x, z), where each liquid is now, to `f`:
    /// the static index's, but for a body taken out of it because its liquid moves (`detached`,
    /// #625), and the copies of a moving liquid (`Moving::liquid`) whose box is over (x, z). What the
    /// liquid queries read (`liquid_at`, `liquid_inside`, `liquid_below`), so a liquid the map
    /// editor's selection has moved is waded, sunk in, splashed and shot through where it is, and
    /// nowhere at its old place. While nothing moves (`movers`: none) they read the static index
    /// alone, as before #625.
    fn liquid_tris(&self, x: f32, z: f32, mut f: impl FnMut(&Tri)) {
        let moves = self.moves.load(Ordering::Relaxed);
        for &i in self.near(x, z) {
            let t = &self.tris[i as usize];
            if t.liquid.is_some() && !(moves && self.detached.get(t.body as usize).is_some_and(|d| d.load(Ordering::Relaxed))) {
                f(t);
            }
        }
        if let Some(moving) = self.movers() {
            let p = Vec2::new(x, z);
            for o in moving.iter().filter(|o| o.liquid && o.near(p, p)) {
                o.tris.iter().filter(|t| t.liquid.is_some()).for_each(&mut f);
            }
        }
    }

    /// The liquid at (x, z) whose surface is above `feet`: its surface height and type.
    pub fn liquid_at(&self, x: f32, z: f32, feet: f32) -> Option<(f32, LiquidType)> {
        let mut best: Option<(f32, LiquidType)> = None;
        self.liquid_tris(x, z, |t| {
            let Some(l) = t.liquid else { return };
            if let Some(y) = Self::height_on(t, x, z).filter(|y| *y > feet) {
                if best.is_none_or(|(b, _)| y > b) {
                    best = Some((y, self.liquids[l as usize]));
                }
            }
        });
        best
    }

    /// Liquid `l`'s type (its index among the level's liquids, as `liquid_inside` gives it).
    pub fn liquid(&self, l: u32) -> Option<LiquidType> {
        self.liquids.get(l as usize).copied()
    }

    /// The liquid whose collision holds `p`: its index among the level's liquids, its surface over
    /// `p` (the highest of its triangles above) and its type (#152). The liquid's body is a
    /// phantom of its whole collision (FUN_002218e0), a closed volume (sdm_e13's lava and the
    /// tutorial's pits a box under the surface, sdm_m03's sludge too; sdm_e10's pond a 40-triangle
    /// volume; the e40 ocean's 420 triangles 210 faces, each with its twin, as the e40 lava flow's,
    /// m02_a's lava's and e05's water's: every liquid of the 19 maps that have one closes, by
    /// BF_FIND_BODIES), so a point is in it when an odd number of its faces lie above it, however
    /// deep; for a liquid whose collision is a lone sheet (sdm_m07's lava quads, which have no
    /// physics mesh) that's anywhere under it. Each face is counted once: a twin pair's second
    /// left out (`Tri::duplicate`; counted, a twinned liquid held nobody), and a point on an edge
    /// or a corner its triangles share over one of them alone (`over_once`).
    pub fn liquid_inside(&self, p: Vec3) -> Option<(u32, f32, LiquidType)> {
        // (each liquid's triangles above p, and the highest)
        let mut above: Vec<(u32, u32, f32)> = vec![];
        self.liquid_tris(p.x, p.z, |t| {
            let Some(l) = t.liquid.filter(|_| !t.duplicate) else { return };
            let Some(y) = Self::over_once(t, p.x, p.z).filter(|y| *y > p.y) else { return };
            match above.iter_mut().find(|a| a.0 == l) {
                Some(a) => {
                    a.1 += 1;
                    a.2 = a.2.max(y);
                }
                None => above.push((l, 1, y)),
            }
        });
        above.into_iter().find(|a| a.1 % 2 == 1).map(|(l, _, y)| (l, y, self.liquids[l as usize]))
    }

    /// Where a ray straight down from (x, `top`, z) first meets liquid `l`'s collision within
    /// `length` m (strictly nearer), its height: FUN_00222480's surface ray (#5), cast from the top
    /// of a part's or object's bounding sphere 2r down against that liquid alone (vtable +0x108),
    /// for its splash and its rings. A sphere wholly under the surface finds nothing (unless the
    /// volume's floor is within its reach), as one wholly over it.
    pub fn liquid_below(&self, l: u32, x: f32, z: f32, top: f32, length: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        self.liquid_tris(x, z, |t| {
            if let Some(y) = Self::height_on(t, x, z).filter(|&y| t.liquid == Some(l) && y <= top && top - y < length) {
                best = Some(best.map_or(y, |b| b.max(y)));
            }
        });
        best
    }

    /// Where the line from `from` to `to` first goes into a liquid (through its surface, from
    /// above), and the liquid: sampled every LIQUID_STEP m.
    pub fn liquid_crossing(&self, from: Vec3, to: Vec3) -> Option<(Vec3, LiquidType)> {
        let length = from.distance(to);
        let dir = (to - from).normalize_or_zero();
        if self.liquid_at(from.x, from.z, from.y).is_some() {
            return None;
        }
        let steps = (length / LIQUID_STEP).ceil() as usize;
        (1..=steps).find_map(|i| {
            let p = from + dir * (i as f32 * LIQUID_STEP).min(length);
            self.liquid_at(p.x, p.z, p.y).map(|(y, l)| (Vec3::new(p.x, y, p.z), l))
        })
    }

    /// Height of triangle `t` at (x, z) when (x, z) is over it by a half-open rule, for counting
    /// where a vertical line crosses a closed surface (`liquid_inside`). No slack, and a point on
    /// an edge or a corner that triangles share is over one of them alone: each edge is reckoned
    /// from its lesser corner (by x, then z) to the greater, so the triangles on its two sides
    /// work out the same number for it, bit for bit, and a point on it goes with the triangle on
    /// its left, as if it lay a hair further toward +z (and a hair less toward -x). Two faces
    /// folded over the same side of an edge (a pool's top and its bank at the rim) take its points
    /// both or neither, which a crossing count reads right: the line only touches the surface
    /// there. `height_on`'s slack of 1e-4 of a triangle's size counted both triangles of a split
    /// face near their diagonal, an even count read as out: some 4 cm either side of the diagonal
    /// of sdm_e13's lava top (512 m square), where a part crossing it went out and in (a whole
    /// entry hit).
    fn over_once(t: &Tri, x: f32, z: f32) -> Option<f32> {
        let p = Vec2::new(x, z);
        let c = t.v.map(|v| Vec2::new(v.x, v.z));
        for i in 0..3 {
            let (a, b, third) = (c[i], c[(i + 1) % 3], c[(i + 2) % 3]);
            let (from, to) = if (a.x, a.y) <= (b.x, b.y) { (a, b) } else { (b, a) };
            let side = (to - from).perp_dot(third - from);
            if side == 0.0 {
                return None;
            }
            let e = (to - from).perp_dot(p - from);
            if (e == 0.0 && side < 0.0) || (e != 0.0 && (e > 0.0) != (side > 0.0)) {
                return None;
            }
        }
        let d = (c[1] - c[0]).perp_dot(c[2] - c[0]);
        let u = (p - c[0]).perp_dot(c[2] - c[0]) / d;
        let v = (c[1] - c[0]).perp_dot(p - c[0]) / d;
        Some(t.v[0].y + (t.v[1].y - t.v[0].y) * u + (t.v[2].y - t.v[0].y) * v)
    }

    /// Height of triangle `t` at (x, z), if (x, z) is over it (`height_over`).
    fn height_on(t: &Tri, x: f32, z: f32) -> Option<f32> {
        height_over(&t.v, x, z)
    }

    /// The terrain's height at (x, z), if there is terrain there (the flat floor's ground
    /// everywhere).
    pub fn ground(&self, x: f32, z: f32) -> Option<f32> {
        self.near(x, z).iter().map(|&i| &self.tris[i as usize]).filter(|t| t.terrain)
            .filter_map(|t| Self::height_on(t, x, z)).chain(self.flat_at(x, z)).reduce(f32::max)
    }

    /// The highest floor at (x, z) no higher than `top` for `body`: terrain or an object's surface
    /// no steeper than 65 degrees, with its normal; a blocker's top is a floor to a character
    /// alone (`Body`, #298).
    pub fn floor_below(&self, x: f32, z: f32, top: f32, body: Body) -> Option<(f32, Vec3)> {
        self.floor_tri(x, z, top, body).map(|(y, t)| t.map_or((y, Vec3::Y), |t| (y, t.n)))
    }

    /// `floor_below` without the faces of the placed objects `own` (their numbers: an index in
    /// `Level::objects`, or past them what the map editor put down, as `hull_triangles_except` leaves
    /// one out: its own parts' and its level blocker's, made movable or not, #553): the floor under an
    /// object its own floors aren't. The map editor's selection (bf_play's play_editor_select.rs,
    /// #187) stands a level object it moves on the floor under it so: looked for from over the
    /// object's foot, its own top, a step up for a thin one, would hold it up. Several, for a turret
    /// and the stand it's on, moved as one (#623).
    pub fn floor_below_except(&self, x: f32, z: f32, top: f32, body: Body, own: &[u32]) -> Option<(f32, Vec3)> {
        self.floor_tri_except(x, z, top, body, own).map(|(y, t)| t.map_or((y, Vec3::Y), |t| (y, t.n)))
    }

    /// The highest floor at (x, z) no higher than `top` for `body` that stands still: `floor_below`'s
    /// without those of the movable objects (`Moving`, #553) that moved this frame or the last
    /// (`move_object`, `settle_moves`). What says whether someone over the void of the map editor's
    /// ground (`over_void`) stands on something there (#1022, bf_play's play_editor_edge.rs
    /// `over_nothing`): the hummer that goes over the edge is no floor to those falling with it, and a
    /// piece the editor has moved is one again two frames after its last move. Nothing at or under
    /// `under` (bf_play's world floor, `driving::OUT_OF_WORLD`) counts either, nor any floor of an object
    /// whose origin is under it: a hummer that fell out of the world stops just under it, its roof maybe
    /// over it, and keeps its collision (#1045).
    pub fn still_floor_below(&self, x: f32, z: f32, top: f32, body: Body, under: f32) -> Option<f32> {
        // (the numbers first: the query below reads the moving objects itself)
        let gone: Vec<u32> = self.movers().map_or(vec![], |m| {
            m.iter().filter(|o| o.moved || o.old != o.at.w_axis.truncate() || o.at.w_axis.y < under).map(|o| o.object).collect()
        });
        self.floor_below_except(x, z, top, body, &gone).map(|f| f.0).filter(|&y| y > under)
    }

    /// The breakable object (its index, see `breakable`) whose surface is the floor a thing finds
    /// at (x, z) no higher than `top` (`floor_below` for `Body::Thing`), while it's whole (its own
    /// triangles, not what it leaves behind): what a decal laid on the ground there lies on
    /// (play_fx.rs, #301).
    pub fn floor_breakable(&self, x: f32, z: f32, top: f32) -> Option<usize> {
        self.floor_tri(x, z, top, Body::Thing).and_then(|(_, t)| t?.piece.filter(|p| !p.1).map(|p| p.0 as usize))
    }

    /// Where there's no floor (`floor_below`), the terrain under (x, z) no higher than `top` that
    /// is too steep to stand on (steeper than 65 degrees, not upright), with its normal: the
    /// terrain is a height field, so a pit's wall or a cliff's face is still the ground there,
    /// which a character falls onto and slides down (#264: the tutorial's lava pit's north wall is
    /// 66 degrees, normal y 0.40, with no floor under it; take08's Tex runs off its rim in
    /// JUMP_FALL, MT 21, and comes down it into the lava). The highest such triangle.
    pub fn slope_below(&self, x: f32, z: f32, top: f32) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for &i in self.near(x, z) {
            let t = &self.tris[i as usize];
            // (a face of the map editor's volume ground facing down, #714, an overhang's underside, is no
            // slope: its rock is over it)
            if !t.terrain || t.n.y >= FLOOR_NORMAL || t.n.y < SLOPE_UPRIGHT || !self.solid(t) || (t.volume && t.front.y < 0.0) {
                continue;
            }
            if let Some(y) = Self::height_on(t, x, z).filter(|y| *y <= top) {
                if best.is_none_or(|(b, _)| y > b) {
                    best = Some((y, t.n));
                }
            }
        }
        best
    }

    /// A rock's flank under (x, z) no higher than `top` (#285): the highest face of a placed
    /// object or blocker too steep to stand on that faces up and out by its winding (normal y
    /// from SLOPE_UPRIGHT to FLOOR_NORMAL), with that normal; not one facing into the rock
    /// (`Tri::inner`). A body falling with its middle over a rock's steep side met no floor there
    /// and fell on through the rock to the floor under it, to be taken out of it at the bottom
    /// (`escape`: half a metre or more at once, #285's test of falls onto sdm_e34's boulder);
    /// the game's sweep meets the body with the face and moves it off along it. The demo stands
    /// it on the face as on terrain too steep to stand on (play.rs `slide_on_face`, #264), and
    /// the face's part over the step pushes it off (`move_body`). A hinter's steep face is the
    /// AI's alone (`Mover::meets`, #341: m02_b's body 89 has 28 of them).
    pub fn flank_below(&self, x: f32, z: f32, top: f32, who: Mover) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        let mut flank = |t: &Tri| {
            if t.terrain || t.two_sided || t.inner || t.front.y >= FLOOR_NORMAL || t.front.y < SLOPE_UPRIGHT || !who.meets(t) {
                return;
            }
            if let Some(y) = Self::height_on(t, x, z).filter(|y| *y <= top) {
                if best.is_none_or(|(b, _)| y > b) {
                    best = Some((y, t.front));
                }
            }
        };
        for &i in self.near(x, z) {
            let t = &self.tris[i as usize];
            if self.solid(t) {
                flank(t);
            }
        }
        // (the moving objects where they are now, #553)
        if let Some(moving) = self.movers() {
            let p = Vec2::new(x, z);
            for t in moving.iter().filter(|o| o.near(p, p)).flat_map(|o| &o.tris) {
                if self.live(t) {
                    flank(t);
                }
            }
        }
        best
    }

    /// The lowest floor between `low` and `top` under any of eight points `radius` m round (x, z)
    /// (each point's highest floor no higher than `top`), with its normal and material: what a
    /// body that wide rests on where the ground under its middle is too steep to stand on (a
    /// sliver of steep ground beside a floor, a rim it's half over: #264). The lowest, as the
    /// game's ground contact is the lowest-lying of its contacts (FUN_00153410).
    pub fn floor_around(&self, x: f32, z: f32, radius: f32, low: f32, top: f32, who: Mover) -> Option<(f32, Vec3, u8)> {
        (0..8).filter_map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            self.floor_at(x + radius * a.cos(), z + radius * a.sin(), top, who).filter(|f| f.0 >= low)
        }).reduce(|a, b| if b.0 < a.0 { b } else { a })
    }

    /// A character's floor (`floor_below` for the mover's body, `Mover::body`) with its collision
    /// material (world-material id | MATERIAL_SLIDE). The flat floor's ground is level, of
    /// material 0. A hinter's top is a floor to the AI's characters, not to the player's (#341).
    pub fn floor_at(&self, x: f32, z: f32, top: f32, who: Mover) -> Option<(f32, Vec3, u8)> {
        self.floor_tri(x, z, top, who.body()).map(|(y, t)| t.map_or((y, Vec3::Y, 0), |t| (y, t.n, t.material)))
    }

    /// The floor `floor_at` finds as a character's ground record keeps it (FUN_0012dab0): its
    /// collision material, whether it's the terrain's, and the level object it's part of (an
    /// index into `Level::objects`). The flat floor counts as terrain, of material 0.
    pub fn floor_kind(&self, x: f32, z: f32, top: f32, who: Mover) -> Option<(u8, bool, Option<u32>)> {
        self.floor_tri(x, z, top, who.body()).map(|(_, t)| t.map_or((0, true, None), |t| (t.material, t.terrain, t.object)))
    }

    /// The highest floor at (x, z) no higher than `top` for `body` and its triangle (None: the
    /// flat floor). A floor faces up by its winding (#285): the game meets a triangle only from
    /// its front (FUN_00152d20), so one wound down (the underside of a rock that isn't twinned)
    /// holds no one up, and of a twin pair the floor is the one facing up, which carries the
    /// material and the slide flag (`ray_material`; with both, a rounding tie picked either:
    /// e40's canyon rim at (-54.23, 84.80), its twin facing down 4 µm higher, material 0). One
    /// facing up into its own body's solid (`Tri::inner`: the twin of a rock's underside) isn't a
    /// floor: stood on, it took a body walking at a rock's foot into the rock. A drawn triangle of
    /// a level without collision data faces either way. A blocker's is a character's alone
    /// (`Body`). A moving object's face is met where the object is now (#553), and is given as a
    /// copy.
    fn floor_tri(&self, x: f32, z: f32, top: f32, body: Body) -> Option<(f32, Option<Tri>)> {
        self.floor_tri_except(x, z, top, body, &[])
    }

    /// `floor_tri` without the faces of the placed objects `own` (`floor_below_except`).
    fn floor_tri_except(&self, x: f32, z: f32, top: f32, body: Body, own: &[u32]) -> Option<(f32, Option<Tri>)> {
        let mut best: Option<(f32, Option<Tri>)> = self.flat_at(x, z).filter(|&g| g <= top).map(|g| (g, None));
        let mut floor = |t: &Tri| {
            let up = if t.two_sided { t.n.y } else { t.front.y };
            if up < FLOOR_NORMAL || t.inner || !body.meets(t) || t.object.is_some_and(|o| own.contains(&o)) {
                return;
            }
            if let Some(y) = Self::height_on(t, x, z).filter(|y| *y <= top) {
                if best.is_none_or(|(b, _)| y > b) {
                    best = Some((y, Some(*t)));
                }
            }
        };
        for &i in self.near(x, z) {
            let t = &self.tris[i as usize];
            if self.solid(t) {
                floor(t);
            }
        }
        if let Some(moving) = self.movers() {
            let p = Vec2::new(x, z);
            for t in moving.iter().filter(|o| o.near(p, p)).flat_map(|o| &o.tris) {
                if self.live(t) {
                    floor(t);
                }
            }
        }
        best
    }

    /// How many triangles of each world-material id (MATERIAL_ID) the terrain has and the rest
    /// (the placed objects' and blockers'), by id, for the log (BF_SHOT_LOG: what a shot's hit
    /// takes its sounds and debris from, play.rs `world_hit`).
    pub fn material_counts(&self) -> Vec<(u8, usize, usize)> {
        let mut out: Vec<(u8, usize, usize)> = vec![];
        for t in &self.tris {
            let id = t.material & MATERIAL_ID;
            match out.iter_mut().find(|e| e.0 == id) {
                Some(e) => if t.terrain { e.1 += 1 } else { e.2 += 1 },
                None => out.push((id, t.terrain as usize, !t.terrain as usize)),
            }
        }
        out.sort();
        out
    }

    /// The body whose solid `at` is in, if any (#285): a body that closes round a solid
    /// (`solid_shell`: a rock) has its surface crossed an odd number of times by the vertical line
    /// below `at` and by the one above it (each face once, `Tri::duplicate`; two lines, so a
    /// crossing counted twice on an edge two faces share makes them disagree, and that counts as
    /// outside). Only solid faces count. The game doesn't ask this: its sweep never lets a body
    /// in (FUN_00153810).
    pub fn inside(&self, at: Vec3) -> Option<u32> {
        let mut crossings: HashMap<u32, (u32, u32)> = HashMap::new();
        let mut cross = |t: &Tri| {
            if let Some(y) = Self::height_on(t, at.x, at.z) {
                let c = crossings.entry(t.body).or_default();
                if y < at.y { c.0 += 1 } else { c.1 += 1 }
            }
        };
        for &i in self.near(at.x, at.z) {
            let t = &self.tris[i as usize];
            if t.duplicate || !self.solid_shell[t.body as usize] || !self.solid(t) {
                continue;
            }
            cross(t);
        }
        // (the moving objects where they are now, #553)
        if let Some(moving) = self.movers() {
            let p = Vec2::new(at.x, at.z);
            for t in moving.iter().filter(|o| o.near(p, p)).flat_map(|o| &o.tris) {
                if !t.duplicate && self.solid_shell[t.body as usize] && self.live(t) {
                    cross(t);
                }
            }
        }
        crossings.into_iter().filter(|(_, (below, above))| below % 2 == 1 && above % 2 == 1).map(|(b, _)| b).min()
    }

    /// The placed object body `body` is part of (its number, `Tri::object`: its index in
    /// `Level::objects`, or past them the map editor's), if any: for the log (BF_INSIDE_LOG).
    pub fn body_object(&self, body: u32) -> Option<u32> {
        let (first, end) = *self.spans.get(body as usize)?;
        self.tris[first as usize..end as usize].iter().find_map(|t| t.object)
    }

    /// Body `body`'s triangles: their corners and the way each faces by its winding (`Tri::front`),
    /// for the survey (play.rs BF_FIND_BODIES=b<n>, #292).
    pub fn body_triangles(&self, body: u32) -> Vec<([Vec3; 3], Vec3)> {
        let Some(&(first, end)) = self.spans.get(body as usize) else { return vec![] };
        self.tris[first as usize..end as usize].iter().map(|t| (t.v, t.front)).collect()
    }

    /// Every body's shape (`BodyShape`), for the survey (play.rs BF_FIND_BODIES, #285).
    pub fn survey(&self) -> Vec<BodyShape> {
        let mut by_body: HashMap<u32, Vec<&Tri>> = HashMap::new();
        for t in &self.tris {
            by_body.entry(t.body).or_default().push(t);
        }
        let mut out: Vec<BodyShape> = by_body.into_iter().map(|(body, tris)| BodyShape::of(body, &tris)).collect();
        out.sort_by_key(|s| s.body);
        out
    }

    /// (triangles, of them terrain, slide-flagged, door leaves), for the log.
    pub fn stats(&self) -> (usize, usize, usize, usize) {
        let n = |f: &dyn Fn(&Tri) -> bool| self.tris.iter().filter(|t| f(t)).count();
        (self.tris.len(), n(&|t| t.terrain), n(&|t| Self::slides(t.material)), n(&|t| t.door.is_some()))
    }

    /// Whether a floor material is one characters slide down (when steep enough).
    pub fn slides(material: u8) -> bool {
        material & MATERIAL_SLIDE != 0
    }

    /// Push a body (radius `radius`, standing from `feet` to `head`) out of the walls: spheres
    /// at a few heights against the steep triangles near it. Returns the corrected (x, z). For
    /// what isn't a character (a grenade, a ragdoll's bones: `Body::Thing`, which the level's
    /// blockers don't hold, #298) and a character's place before it's in the world (the squad's
    /// spawn, `Body::Character`); a character's own moves are swept (`move_body`).
    pub fn push_out(&self, p: Vec2, radius: f32, feet: f32, head: f32, step: f32, body: Body) -> Vec2 {
        let mut p = p;
        let lo = feet + step;
        let n = 3;
        // (a wall's push on the body at p)
        let push = |t: &Tri, p: &mut Vec2| {
            if t.n.y.abs() >= FLOOR_NORMAL || !body.meets(t) {
                return;
            }
            let ty = (t.v[0].y.min(t.v[1].y).min(t.v[2].y), t.v[0].y.max(t.v[1].y).max(t.v[2].y));
            if ty.1 < lo || ty.0 > head {
                return;
            }
            for k in 0..n {
                let y = lo + (head - lo) * (k as f32 + 0.5) / n as f32;
                let c = Vec3::new(p.x, y, p.y);
                let q = closest_on_tri(c, &t.v);
                let d = Vec2::new(c.x - q.x, c.z - q.z);
                if (q.y - y).abs() < radius && d.length() < radius {
                    let dir = if d.length() > 1e-4 { d.normalize() } else { Vec2::new(t.n.x, t.n.z).normalize_or(Vec2::X) };
                    *p += dir * (radius - d.length());
                }
            }
        };
        for _ in 0..2 {
            let mut seen = HashSet::new();
            for dx in -1..=1 {
                for dz in -1..=1 {
                    for &i in self.near(p.x + dx as f32 * CELL, p.y + dz as f32 * CELL) {
                        if !seen.insert(i) {
                            continue;
                        }
                        let t = &self.tris[i as usize];
                        if self.solid(t) {
                            push(t, &mut p);
                        }
                    }
                }
            }
            // (the moving objects where they are now, #553: those within the cells round p)
            if let Some(moving) = self.movers() {
                let reach = Vec2::splat(2.0 * CELL);
                let (lo, hi) = (p - reach, p + reach);
                for o in moving.iter().filter(|o| o.near(lo, hi)) {
                    for t in o.tris.iter().filter(|t| tri_near(t, lo, hi) && self.live(t)) {
                        push(t, &mut p);
                    }
                }
            }
        }
        p
    }

    /// A character's move this frame, from `from` to `to` (x, z), its body a vertical cylinder of
    /// `radius` from `step` over its `feet` to its `head`, as the game's sweep moves one
    /// (FUN_00153810, #285); where it ends:
    /// - the move swept against the walls (`WallSection`: what isn't a floor, by its winding,
    ///   between the cylinder's heights), as FUN_00152f20 sweeps the whole body along it: it stops
    ///   at the first one it goes into (SWEEP_ENTERS) before it passes through, however fast it
    ///   goes, and what's left of the move has its part into the wall taken out (FUN_00150f90 /
    ///   FUN_00168950 / FUN_00151170: no friction), up to the mover's passes (`Mover::passes`); a
    ///   wall it already touches that the move goes into does the same at once (FUN_00152f20
    ///   makes no progress while one is met). A wall the body is behind where the move starts is
    ///   left out, as the game leaves out a triangle whose plane has the body behind it
    ///   (FUN_00152d20; the demo tells once, at the start: its move is level, with the feet where
    ///   they were, so along a slope they'd fall behind the plane of the ground ahead); Ipion's
    ///   twinned faces are met from both sides, but for a rock's faces that face into it
    ///   (`Tri::inner`);
    /// - then out of any wall it overlaps (a door shut on it), met from its front, as `push_out`
    ///   did before (the game pushes nothing out: its sweep only stops a move), by its radius at
    ///   most, unless that would put it in a rock (`inside_span`).
    ///
    /// A body sliding down a steep terrain face of normal `face` (#264) isn't held or pushed by
    /// the terrain's steep triangles that face the same way (their across normal within 90
    /// degrees of the face's): they're what it slides on. The game raises the cylinder's bottom
    /// for a steep triangle only, 0.4 m on the ground and 0.1 m in the air, and meets any other
    /// with the whole cylinder (FUN_00152d20); the demo cuts every wall at `step` over the feet
    /// (STEP_UP, 0.5 m), so a ceiling lower than that over the feet isn't met. A body already in
    /// a rock is `out_of_rock`'s. `who` moves (`Mover`): the level's hinters hold only the AI's
    /// characters (#292).
    #[allow(clippy::too_many_arguments)]
    pub fn move_body(&self, from: Vec2, to: Vec2, radius: f32, feet: f32, head: f32, step: f32, face: Option<Vec3>, who: Mover) -> Vec2 {
        let lo = feet + step;
        let walls: Vec<WallSection> = self.wall_sections(from, to, radius, feet, head, step, face, who).into_iter().filter(|w| w.faces(from)).collect();
        let mut at = from;
        let mut rest = to - from;
        // (the wall it stopped at last pass)
        let mut held: Option<Vec2> = None;
        for _ in 0..who.passes() {
            if rest.length() < 1e-5 {
                break;
            }
            let u = rest.normalize();
            let mut touching: Vec<Vec2> = held.into_iter().filter(|n| u.dot(*n) < SWEEP_ENTERS).collect();
            for w in &walls {
                let (q, face) = w.closest(at);
                if at.distance(q) < radius + SWEEP_TOUCH {
                    let n = w.normal(at, q, face);
                    if u.dot(n) < SWEEP_ENTERS {
                        touching.push(n);
                    }
                }
            }
            if !touching.is_empty() {
                rest = slide_off(rest, &touching);
                if rest.length() < 1e-5 {
                    break;
                }
            }
            let len = rest.length();
            let u = rest / len;
            // the first wall the body meets on the way that the move goes into
            let mut first: Option<(f32, Vec2)> = None;
            for w in &walls {
                if at.distance(w.closest(at).0) < radius {
                    continue;
                }
                let Some(s) = w.meets(at, u, radius).filter(|&s| s <= len) else { continue };
                let p = at + u * s;
                let (q, face) = w.closest(p);
                let n = w.normal(p, q, face);
                if u.dot(n) < SWEEP_ENTERS && first.is_none_or(|f| s < f.0) {
                    first = Some((s, n));
                }
            }
            match first {
                None => {
                    at += rest;
                    rest = Vec2::ZERO;
                }
                Some((s, n)) => {
                    let go = (s - SWEEP_SKIN).max(0.0);
                    at += u * go;
                    rest = u * (len - go);
                    held = Some(n);
                }
            }
        }
        // out of what it overlaps, from the front, no further than its radius however many walls
        // it overlaps (unless that puts it in a rock)
        let swept = at;
        for _ in 0..2 {
            for w in &walls {
                let (q, face) = w.closest(at);
                let d = at.distance(q);
                if d < radius {
                    at += w.normal(at, q, face) * (radius - d);
                }
            }
        }
        let pushed = at - swept;
        if pushed.length() > radius {
            at = swept + pushed.normalize() * radius;
        }
        if at != swept && self.inside_span(at, lo, head).is_some() && self.inside_span(swept, lo, head).is_none() {
            at = swept;
        }
        at
    }

    /// A body standing at `at` with its feet at `feet` whose span from `step` over them to its
    /// `head` is in a rock's solid (`inside_span`: put there by a spawn, a test teleport, or a
    /// fall's drop, which isn't swept, past a rock's side it slid off under the rock's widest part)
    /// taken out of it (`escape`), if it is (#285).
    pub fn out_of_rock(&self, at: Vec2, radius: f32, feet: f32, head: f32, step: f32, who: Mover) -> Option<Moved> {
        let lo = feet + step;
        self.inside_span(at, lo, head).map(|body| self.escape(at, body, radius, feet, lo, head, who))
    }

    /// The walls near a move from `from` to `to` (`move_body`) cut to the heights lo..hi
    /// (`WallSection`): the solid triangles that aren't a floor by their winding (normal y under
    /// FLOOR_NORMAL: the steep ones, and the ceilings, normal y at or under cos 130, which the game
    /// meets with the whole cylinder, FUN_00152d20, and whose edge stops a move across,
    /// FUN_00150a10: a rock's underside over the step is in the way), a drawn triangle of a level
    /// without collision data steep either way up; not one facing into its own rock (`Tri::inner`)
    /// nor the face a body slides down (`face`, #264), nor a hinter's when the player's character
    /// moves (`Mover::meets`, #292). The heights: from `step` over the `feet` to the `head`;
    /// what's under the step is the floors' to step onto.
    #[allow(clippy::too_many_arguments)]
    fn wall_sections(&self, from: Vec2, to: Vec2, radius: f32, feet: f32, head: f32, step: f32, face: Option<Vec3>, who: Mover) -> Vec<WallSection> {
        let (lo, mid) = (feet + step, (feet + head) * 0.5);
        let mut out = vec![];
        self.each_wall(from, to, radius, face, who, |t| out.extend(WallSection::of(t, lo, head, feet, mid)));
        out
    }

    /// The wall triangles near a move from `from` to `to`, whatever their heights
    /// (`wall_sections`'s, which cuts them, and says which they are), each given to `each`.
    fn each_wall(&self, from: Vec2, to: Vec2, radius: f32, face: Option<Vec3>, who: Mover, mut each: impl FnMut(&Tri)) {
        let reach = radius + SWEEP_TOUCH + 0.01;
        let (a, b) = (from.min(to) - Vec2::splat(reach), from.max(to) + Vec2::splat(reach));
        let (c0, c1) = (cell(a.x, a.y), cell(b.x, b.y));
        let mut seen = HashSet::new();
        let mut wall = |t: &Tri| {
            let wall = if t.two_sided { t.n.y < FLOOR_NORMAL } else { t.front.y < FLOOR_NORMAL };
            if wall && !t.inner && who.meets(t) && !face.is_some_and(|f| t.terrain && t.n.x * f.x + t.n.z * f.z > 0.0) {
                each(t);
            }
        };
        for x in c0.0..=c1.0 {
            for z in c0.1..=c1.1 {
                for &i in self.cells.get(&(x, z)).map_or(&[][..], |v| v.as_slice()) {
                    if !seen.insert(i) {
                        continue;
                    }
                    let t = &self.tris[i as usize];
                    if self.solid(t) {
                        wall(t);
                    }
                }
            }
        }
        // (the moving objects where they are now, #553: their walls and blockers met where they
        // stand this frame)
        if let Some(moving) = self.movers() {
            for o in moving.iter().filter(|o| o.near(a, b)) {
                for t in o.tris.iter().filter(|t| tri_near(t, a, b) && self.live(t)) {
                    wall(t);
                }
            }
        }
    }

    /// Whether a body standing at `at` with its feet at `feet` has no wall more than CLIMB_SLACK
    /// within `radius` of it between `step` over its feet and its `head` (`move_body`'s walls, met
    /// from their front and pushing it, `WallSection::normal`): where a step up may raise it
    /// (#285). The game's sweep moves a body up a slope with its move (FUN_0012cd10 projects the
    /// move on the ground's normal before FUN_00153810), so a rock overhanging the slope stops it;
    /// the demo raises the feet to the floor after the move (play.rs), and asks this first. `who`
    /// moves (`Mover`: a hinter's wall isn't the player's, #292).
    pub fn clear(&self, at: Vec2, radius: f32, feet: f32, head: f32, step: f32, who: Mover) -> bool {
        self.wall_sections(at, at, radius, feet, head, step, None, who).iter().all(|w| w.in_way(at, radius).is_none())
    }

    /// Whether a step from where a body stands, `from` (its middle across and its feet's height),
    /// to `to` (the same) takes it no deeper into any wall (#919): each wall in its way at `to`
    /// (`clear`'s) is one it was in already, that the step leads out of or along, no nearer to it
    /// than it was by more than SWEEP_ENTERS of the step's length. A wall that wasn't at the body's
    /// heights where it stood is one it goes into. `height` the body's, `step` and `who` as
    /// `clear` takes them.
    ///
    /// The measure is how far the body's middle is from the wall's section, and it's no distance
    /// from it anywhere under a wall that leans over it: with the middle there at both places any
    /// step passes, one further in too. That doesn't come up at mp4's start_point6, the one start
    /// point in a wall on the game's 51 maps: its middle is under the wall at the point alone, and
    /// the three steps let go there end 0.06, 0.16 and 0.26 m from it.
    ///
    /// The game has no test of a step up: its sweep (FUN_00153810) moves the body up the ground
    /// with its move and stops it only at a contact the move goes into (FUN_00152d20: the move's
    /// direction . the contact's normal under -0.01, SWEEP_ENTERS), so a body in a wall where its
    /// move starts walks out of it. `clear` alone asks how near the walls are after the step,
    /// whichever way it went. For a character its start point put in a wall (bf_play's
    /// `Player::start_wall`), not for everyone: a body going along a wall can be in it by more than
    /// CLIMB_SLACK, and where `clear` holds it a rule that let every such step go took it on, up banks
    /// it can't get up now (on mp4 a run from (-45.5, 72.0) held at 21.9 m up ended at 26.8 m).
    pub fn no_deeper(&self, from: Vec3, to: Vec3, radius: f32, height: f32, step: f32, who: Mover) -> bool {
        let (was, at) = (Vec2::new(from.x, from.z), Vec2::new(to.x, to.z));
        let cut = |t: &Tri, feet: f32| WallSection::of(t, feet + step, feet + height, feet, feet + height * 0.5);
        let enters = SWEEP_ENTERS * from.distance(to);
        let mut deeper = false;
        self.each_wall(at, at, radius, None, who, |t| {
            if let Some(d) = cut(t, to.y).and_then(|w| w.in_way(at, radius)) {
                deeper |= cut(t, from.y).is_none_or(|w| d - was.distance(w.closest(was).0) < enters);
            }
        });
        !deeper
    }

    /// Whether the step from `from` (where the body stood and its feet's height) up to `to` brings the walls nearer than they
    /// were and within `radius`, the body's whole radius, none of the CLIMB_SLACK that `clear` lets it in (#986). The movement
    /// sweeps the step level at the feet it starts from (`move_body`) and, where `clear` refuses the raise, takes the whole step
    /// back: a face that only the raised body meets (an overhang, or one slanting down over a slope) stops it once it is more
    /// than the slack into it, with nothing to slide along, as long as it steps that way. For the deathmatch arenas' link test
    /// (bf_play's play_nav.rs `body_walk`), not the movement, which asks `clear`. A wall left no nearer by the step, as one
    /// beside the way or the one a walk out of a wall at its start point leaves (#919), isn't one. `height` the body's, `step`
    /// and `who` as `clear` takes them.
    pub fn rises_into(&self, (from, feet): (Vec2, f32), (to, raised): (Vec2, f32), radius: f32, height: f32, step: f32, who: Mover) -> bool {
        // (the nearest wall in the way of a body standing at `at` with its feet at `feet`, or `radius` where none is within it)
        let nearest = |at: Vec2, feet: f32| {
            let mut near = radius;
            self.each_wall(at, at, radius, None, who, |t| {
                let cut = WallSection::of(t, feet + step, feet + height, feet, feet + height * 0.5);
                if let Some(d) = cut.and_then(|w| w.in_way(at, radius + CLIMB_SLACK)) {
                    near = near.min(d);
                }
            });
            near
        };
        // (most steps end clear of the whole radius, and then what was round the body before isn't asked)
        let after = nearest(to, raised);
        after < radius - RISE_NEARER && after < nearest(from, feet) - RISE_NEARER
    }

    /// The bodies (`Tri::body`) whose walls hold a body standing at `at` (as `move_body` meets
    /// them, by `who`, with the steep `face` it slides down left out) from going on toward
    /// `toward`: those within its radius (and SWEEP_TOUCH) of it, met from their front, that a move
    /// that way goes into (SWEEP_ENTERS), each once; with no `toward`, every wall it touches. For
    /// the logs (bf_play's BF_HELD_LOG and BF_FIND_HOLES, #292).
    #[allow(clippy::too_many_arguments)]
    pub fn holding(&self, at: Vec2, toward: Option<Vec2>, radius: f32, feet: f32, head: f32, step: f32, face: Option<Vec3>, who: Mover) -> Vec<u32> {
        let mut out: Vec<u32> = vec![];
        for w in self.wall_sections(at, at, radius, feet, head, step, face, who) {
            let (q, contact) = w.closest(at);
            let into = toward.is_none_or(|t| (t - at).normalize_or_zero().dot(w.normal(at, q, contact)) < SWEEP_ENTERS);
            if w.faces(at) && at.distance(q) < radius + SWEEP_TOUCH && into && !out.contains(&w.body) {
                out.push(w.body);
            }
        }
        out
    }

    /// The terrain's extent seen from above (its least and greatest x and z), if it has any.
    pub fn terrain_bounds(&self) -> Option<(Vec2, Vec2)> {
        self.tris.iter().filter(|t| t.terrain).flat_map(|t| t.v).map(|v| Vec2::new(v.x, v.z))
            .fold(None, |b: Option<(Vec2, Vec2)>, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))
    }

    /// What body `body` is (`Tri::body`), for the logs (BF_HELD_LOG, #292): the terrain, a
    /// blocker, a hinter (`Tri::hinter`), a placed object's (its number, `Tri::object`: the level's,
    /// or since #622 what the map editor put down, a scenery piece among them) or something else (a
    /// broken object's remains).
    pub fn body_kind(&self, body: u32) -> BodyKind {
        let Some(&(first, end)) = self.spans.get(body as usize) else { return BodyKind::Other };
        let Some(t) = self.tris[first as usize..end as usize].first() else { return BodyKind::Other };
        match (t.terrain, t.hinter, t.blocker, t.object) {
            (true, ..) => BodyKind::Terrain,
            (_, true, ..) => BodyKind::Hinter(t.object),
            (_, _, true, _) => BodyKind::Blocker(t.object),
            (.., Some(o)) => BodyKind::Object(o),
            _ => BodyKind::Other,
        }
    }

    /// The rock body (`inside`) a body standing at `at` has its span lo..hi in: tried at its
    /// bottom, middle and top.
    pub fn inside_span(&self, at: Vec2, lo: f32, hi: f32) -> Option<u32> {
        [lo, (lo + hi) * 0.5, hi].into_iter().find_map(|y| self.inside(Vec3::new(at.x, y, at.y)))
    }

    /// A body at `at` whose span lo..hi is in rock `body` (`inside_span`) taken out to the nearest
    /// place round it clear of it (#285: "pushed out to the nearest outside point"): of
    /// ESCAPE_WAYS ways evenly round, the one where the rock's surface is nearest, measured at each
    /// height of the span that's inside it and taken at the farthest of those, then its radius
    /// and ESCAPE_CLEAR beyond. A place in another rock, or whose floor (the highest under its
    /// head) is further from its feet than its head is, comes after one without. Its feet go on
    /// that floor (`Moved::floor`). The demo's: the game never has a body inside (its sweep
    /// doesn't let one in, FUN_00153810).
    pub fn escape(&self, at: Vec2, body: u32, radius: f32, feet: f32, lo: f32, hi: f32, who: Mover) -> Moved {
        let heights: Vec<f32> = [lo, (lo + hi) * 0.5, hi].into_iter().filter(|&y| self.inside(Vec3::new(at.x, y, at.y)) == Some(body)).collect();
        // (where the body is now: a moving object's, #553, where it has moved to)
        let faces = self.faces_of(body);
        // (rank: in a rock or with no floor near: after; then the distance)
        let mut best: Option<((bool, f32), Vec2, Option<f32>)> = None;
        for k in 0..ESCAPE_WAYS {
            let a = k as f32 * std::f32::consts::TAU / ESCAPE_WAYS as f32;
            let d = Vec2::new(a.cos(), a.sin());
            let out = heights.iter().map(|&y| {
                let o = Vec3::new(at.x, y, at.y);
                faces.iter().filter_map(|t| ray_triangle(&t.v, o, Vec3::new(d.x, 0.0, d.y)).filter(|&s| s > 1e-4)).fold(f32::MAX, f32::min)
            }).fold(0.0, f32::max);
            if out == f32::MAX {
                continue;
            }
            let p = at + d * (out + radius + ESCAPE_CLEAR);
            let floor = self.floor_below(p.x, p.y, hi, who.body()).map(|f| f.0);
            let stuck = self.inside_span(p, lo, hi).is_some() || floor.is_none_or(|g| (g - feet).abs() > hi - feet);
            if best.is_none_or(|(r, _, _)| (stuck, out) < r) {
                best = Some(((stuck, out), p, floor));
            }
        }
        match best {
            Some((_, p, floor)) => Moved { at: p, floor },
            None => Moved { at, floor: Some(feet) },
        }
    }

    /// Distance along a ray to the terrain, an object or one of the level's blockers, if within
    /// `max`: the AI's ledge probe (a character's, which meets them) and the cameras' rays. What a
    /// shot, a missile or a decal meets leaves the blockers out (`ray_normal`, `ray_material`,
    /// `ray_breakable`, `ray_shot`: `Body`, #298), and so does an AI's sight line (#244: its
    /// filter's mask 0x158 skips PID kinds 3, 4, 6 and 8: `ray_shot` through play_roller.rs's
    /// `clear`).
    pub fn ray(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        self.ray_tri(origin, dir, max).map(|(t, _)| t)
    }

    /// Where a shot's, a missile's or a decal's ray meets the world within `max`: the terrain or
    /// an object, not the level's blockers (`Body::Thing`, #298: a missile is one of Ipion's
    /// bodies, which the pair table keeps off them; an instant ray's filter, 0xfffffff8, leaves
    /// them out), with the hit triangle's normal turned to face back along the ray (where a bullet
    /// hole lies, play_shots.rs); the flat floor's ground faces up.
    pub fn ray_normal(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, Vec3)> {
        self.ray_normal_past(origin, dir, max, &[])
    }

    /// `ray_normal` with the triangles of the placed objects `objects` (`Tri::object`) left out too, as `ray_shot_past`: where an AI's
    /// instant shot aimed at a rider in the player's hummer meets the world (#561, bf_play's play_vehicle_ai.rs `shot_passes`: it passes
    /// that hummer and its cargo, so it reaches the rider's body in its seat). With no object it is `ray_normal`.
    pub fn ray_normal_past(&self, origin: Vec3, dir: Vec3, max: f32, objects: &[u32]) -> Option<(f32, Vec3)> {
        self.ray_tri_where(origin, dir, max, |t| Body::Thing.meets(t) && !t.object.is_some_and(|o| objects.contains(&o))).map(|(t, i)| {
            let Some(i) = i else { return (t, Vec3::Y) };
            let v = &i.v;
            let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
            (t, if n.dot(dir) > 0.0 { -n } else { n })
        })
    }

    /// `ray_normal`'s hit (a shot's: the level's blockers left out), with the world-material id
    /// (the collision material's low bits, MATERIAL_ID) of the triangle met from its front: what a
    /// shot's hit takes its effect, debris and sounds from (FUN_0022cd80, FUN_0022b5b0: the hit
    /// record's +0x54). The terrain's triangles come in twins with the same corners: the one
    /// facing up by its winding ((v1 - v0) x (v2 - v0)) carries the material and the flags, its
    /// back 0 and none (e34: all 15480 pairs DIRT 5 over 0, the slide flag on 10462 of the fronts;
    /// e40's 20278 the same), and the ray, testing both sides, met either. A face met from its
    /// front within FRONT_SLACK of the first face met is taken; else that first face (a lone
    /// triangle wound the other way). The flat floor's ground is material 0.
    pub fn ray_material(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, u8)> {
        let id = |i: Option<Tri>| i.map_or(0, |i| i.material & MATERIAL_ID);
        let thing = |t: &Tri| Body::Thing.meets(t);
        let first = self.ray_tri_where(origin, dir, max, thing)?;
        let front = self.ray_tri_where(origin, dir, max, |t| thing(t) && (t.v[1] - t.v[0]).cross(t.v[2] - t.v[0]).dot(dir) < 0.0)
            .filter(|(t, _)| *t <= first.0 + FRONT_SLACK);
        Some(front.map_or((first.0, id(first.1)), |(t, i)| (t, id(i))))
    }

    /// `ray_normal`'s hit (a shot's, a missile's or a decal's: the level's blockers left out,
    /// #298), with the breakable object it meets first (its index, see `breakable`), if the
    /// nearest thing on the ray is one. A breakable's own level blocker (`<blocker
    /// object-instance>`) no longer stands for it: a shot strikes the object's own collision.
    pub fn ray_breakable(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, Option<usize>)> {
        self.ray_tri_where(origin, dir, max, |t| Body::Thing.meets(t))
            .map(|(t, i)| (t, i.and_then(|i| i.piece.filter(|p| !p.1).map(|p| p.0 as usize))))
    }

    /// What a melee sweep's cast meets of the world within `max` (#145, bf_play's
    /// play_power_blade.rs): the placed objects' faces, not the terrain and not the level's
    /// blockers. FUN_00123850 casts FUN_000ddd10 with the filter vtable 0x39dbdc, whose +0x10c mask
    /// 0xfffffffc keeps the PID_ list's kinds 0 and 1 (the objects' bodies and the bones: `ray_shot`'s
    /// filter, 0xfffffff8, without the terrain's 2), so a cast stops at a wall or a crate and passes
    /// through the ground. The flat floor's ground isn't met either.
    pub fn ray_melee(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| !t.blocker && !t.terrain).and_then(|(t, i)| i.map(|_| t))
    }

    /// `ray` with the level's hinters left out (the blockers kept).
    pub fn ray_past_hinters(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| !t.hinter).map(|(t, _)| t)
    }

    /// `ray` with the triangles of placed object `object` (`Tri::object`) left out, everything
    /// else kept, the level's blockers and hinters among it: the line a usable object's use check
    /// casts (play_usables.rs `Usable::sees`, #538's review), which for a turret the map editor
    /// placed starts inside the turret's own collision and passes it, as a console's, which stands in
    /// no collision, meets the level's alone.
    pub fn ray_past_object(&self, origin: Vec3, dir: Vec3, max: f32, object: u32) -> Option<f32> {
        self.ray_past_objects(origin, dir, max, &[object])
    }

    /// How far points fixed to a craft's hull get along their ways (`paths`, from and to) before a face stands in one: the share of the way
    /// that all of them can go, None if they all go the whole of it (#983). The craft's own placed object `skip` doesn't count, and a face
    /// counts only for a point that starts on its front: a solid is met from outside, and what the hull is in already doesn't hold it there.
    /// A floor is touched (`FLOOR_NORMAL`), anything else kept HULL_GAP off. The level's blockers, which are invisible, don't count:
    /// they hold characters alone (`Body`, #298), and a ship resting on one would hang in the air.
    pub fn hull_stop(&self, paths: &[(Vec3, Vec3)], skip: u32) -> Option<f32> {
        if paths.is_empty() {
            return None;
        }
        let round = Vec3::splat(HULL_GAP);
        let (lo, hi) = paths.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &(a, b)| (lo.min(a).min(b), hi.max(a).max(b)));
        let (lo, hi) = (lo - round, hi + round);
        let meets = |t: &Tri| {
            let (a, b) = (t.v[0].min(t.v[1]).min(t.v[2]), t.v[0].max(t.v[1]).max(t.v[2]));
            a.cmple(hi).all() && b.cmpge(lo).all()
        };
        let wanted = |t: &Tri| t.object != Some(skip) && !t.inner && !t.blocker && meets(t);
        // the faces within the box round all the ways, by the cells that they lie in, so that each way is tried against those beside it
        let mut faces: Vec<Tri> = vec![];
        let mut seen = HashSet::new();
        let (from, to) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        for x in from.0..=to.0 {
            for z in from.1..=to.1 {
                for &i in self.cells.get(&(x, z)).map_or(&[][..], Vec::as_slice) {
                    if seen.insert(i) && self.solid(&self.tris[i as usize]) && wanted(&self.tris[i as usize]) {
                        faces.push(self.tris[i as usize]);
                    }
                }
            }
        }
        if let Some(moving) = self.movers() {
            for o in moving.iter().filter(|o| o.meets(lo, hi)) {
                faces.extend(o.tris.iter().filter(|t| self.live(t) && wanted(t)).copied());
            }
        }
        let mut near: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, t) in faces.iter().enumerate() {
            let (a, b) = (t.v[0].min(t.v[1]).min(t.v[2]), t.v[0].max(t.v[1]).max(t.v[2]));
            let (a, b) = (cell(a.x.max(lo.x), a.z.max(lo.z)), cell(b.x.min(hi.x), b.z.min(hi.z)));
            for x in a.0..=b.0 {
                for z in a.1..=b.1 {
                    near.entry((x, z)).or_default().push(i as u32);
                }
            }
        }
        // (the flat test floor is no face of the index's)
        let floor = self.plane();
        let mut least: Option<f32> = None;
        for &(from, to) in paths {
            let mut share = floor.filter(|&g| from.y >= g - 0.01 && to.y < g - 0.002).map(|g| ((from.y - g) / (from.y - to.y)).max(0.));
            let (a, b) = (cell(from.x.min(to.x) - HULL_GAP, from.z.min(to.z) - HULL_GAP), cell(from.x.max(to.x) + HULL_GAP, from.z.max(to.z) + HULL_GAP));
            for x in a.0..=b.0 {
                for z in a.1..=b.1 {
                    for &i in near.get(&(x, z)).map_or(&[][..], Vec::as_slice) {
                        if let Some(met) = hull_meets(&faces[i as usize], from, to) {
                            share = Some(share.map_or(met, |s| s.min(met)));
                        }
                    }
                }
            }
            least = match (least, share) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        least
    }

    /// `ray_past_object` for several placed objects at once (#614): a turret the map editor put on
    /// its stand has its use point at the stand's foot, inside the stand's collision as well as the
    /// turret's own, so its use check passes both.
    pub fn ray_past_objects(&self, origin: Vec3, dir: Vec3, max: f32, objects: &[u32]) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| !t.object.is_some_and(|o| objects.contains(&o))).map(|(t, _)| t)
    }

    /// `ray_past_object` for a point that may be in the ground, as a low wing's is when a ship stands leaning on a slope: where terrain
    /// lies straight over `origin` (within 30 m, Reloaded's own), the terrain is left out of the ray, so the point can come up out of it.
    /// What bf_play's play_ship_flight.rs sweeps a ship with while it comes upright off a slope (#983).
    pub fn ray_out_of_ground(&self, origin: Vec3, dir: Vec3, max: f32, object: u32) -> Option<f32> {
        let under = self.ray_tri_where(origin, Vec3::Y, 30.0, |t| t.terrain).is_some();
        self.ray_tri_where(origin, dir, max, |t| t.object != Some(object) && !(under && t.terrain)).map(|(t, _)| t)
    }

    /// How far along the ray the nearest face one can see is: `ray_past_objects` with the level's
    /// blockers and hinters, which are invisible walls, left out too. What a switch the map editor hangs
    /// beside a door looks for its wall with (#725, bf_play's play_door_switches.rs).
    pub fn ray_wall(&self, origin: Vec3, dir: Vec3, max: f32, objects: &[u32]) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| !t.blocker && !t.hinter && !t.object.is_some_and(|o| objects.contains(&o))).map(|(t, _)| t)
    }

    /// `ray_object` with the triangles of the placed objects `objects` (`Tri::object`) left out, as `ray_past_objects`: what the
    /// crosshair's centre ray is on past the hummer the player rides (#630, play_reticle.rs `under_ray`: the view hangs outside
    /// the hull, which on foot has no counterpart, the body being no placed object). With no object it is `ray_object`.
    pub fn ray_object_past(&self, origin: Vec3, dir: Vec3, max: f32, objects: &[u32]) -> Option<(f32, Option<usize>)> {
        self.ray_tri_where(origin, dir, max, |t| !t.object.is_some_and(|o| objects.contains(&o)))
            .map(|(t, i)| (t, i.and_then(|i| i.object.map(|o| o as usize))))
    }

    /// The level's blocker and hinter triangles with a corner within the box (x, z) `lo`..`hi`,
    /// with what each is (`body_kind`): bf_level's BF_ROUTE_FACES, to map them round a route.
    pub fn faces_in(&self, lo: Vec2, hi: Vec2) -> Vec<(BodyKind, [Vec3; 3])> {
        // (a moving object's blocker, #553, is its own, `Tri::object`: never one of these)
        self.tris.iter().filter(|t| self.solid(t) && !t.terrain && t.object.is_none())
            .filter(|t| t.v.iter().any(|v| v.x >= lo.x && v.x <= hi.x && v.z >= lo.y && v.z <= hi.y))
            .map(|t| (self.body_kind(t.body), t.v)).filter(|(k, _)| matches!(k, BodyKind::Hinter(_) | BodyKind::Blocker(_))).collect()
    }

    /// Every solid triangle a ray crosses within `max`, nearest first: its distance, what it is
    /// (`body_kind`) and which way it faces the ray (its winding's normal, (v1 - v0) x (v2 - v0),
    /// dotted with the ray's direction: under 0 met from its front). bf_level's BF_ROUTE_PROBE.
    pub fn ray_crossings(&self, origin: Vec3, dir: Vec3, max: f32) -> Vec<(f32, BodyKind, f32)> {
        let mut out = vec![];
        let mut seen = HashSet::new();
        let flat = Vec2::new(dir.x, dir.z).length();
        let step = if flat > 1e-4 { (CELL * 0.5 / flat).min(max) } else { max };
        let mut t = 0.0;
        loop {
            let p = origin + dir * t;
            for &i in self.near(p.x, p.z) {
                if !seen.insert(i) {
                    continue;
                }
                let tri = &self.tris[i as usize];
                if !self.solid(tri) {
                    continue;
                }
                if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d < max) {
                    let n = (tri.v[1] - tri.v[0]).cross(tri.v[2] - tri.v[0]).normalize_or_zero();
                    out.push((d, self.body_kind(tri.body), n.dot(dir)));
                }
            }
            if t >= max {
                break;
            }
            t = (t + step).min(max);
        }
        // (the moving objects where they are now, #553)
        let moving: Vec<Tri> = self.movers().map_or(vec![], |m| m.iter().filter(|o| o.on_ray(origin, dir, max))
            .flat_map(|o| o.tris.iter().filter(|t| self.live(t)).copied()).collect());
        for tri in &moving {
            if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d < max) {
                let n = (tri.v[1] - tri.v[0]).cross(tri.v[2] - tri.v[0]).normalize_or_zero();
                out.push((d, self.body_kind(tri.body), n.dot(dir)));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// `ray`, with what it meets first (`body_kind`; the flat floor's ground is `Terrain`): what
    /// stops a route's corridor ray (#334), for bf_play's BF_ROUTE_LOG and bf_level's
    /// BF_ROUTE_RAYS / BF_ROUTE_PROBE.
    pub fn ray_kind(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, BodyKind)> {
        self.ray_tri(origin, dir, max).map(|(t, i)| (t, i.map_or(BodyKind::Terrain, |i| self.body_kind(i.body))))
    }

    /// `ray_kind`, with the met triangle's normal turned to face back along the ray (the flat
    /// floor's ground: up): what the AI's feelers meet (#344, bf_play's play_avoid.rs). FUN_00018c40
    /// casts FUN_000ddd10 with the corridor ray's filter (the terrain, the placed objects, the
    /// blockers and the hinters; no characters, items or liquids) and reads the hit record's kind
    /// and normal: a terrain hit whose normal's y is over 0.7 is walkable ground, not a block.
    pub fn ray_kind_normal(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, BodyKind, Vec3)> {
        self.ray_tri(origin, dir, max).map(|(t, i)| match i {
            None => (t, BodyKind::Terrain, Vec3::Y),
            Some(i) => {
                let v = &i.v;
                let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
                (t, self.body_kind(i.body), if n.dot(dir) > 0.0 { -n } else { n })
            }
        })
    }

    /// `ray`, with the placed object it meets first (its number, `Tri::object`: an index in
    /// `Level::objects`, or past them the map editor's), if the nearest thing on the ray is part of
    /// one: what the crosshair's centre ray is on (play_reticle.rs).
    pub fn ray_object(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, Option<usize>)> {
        self.ray_tri(origin, dir, max).map(|(t, i)| (t, i.and_then(|i| i.object.map(|o| o as usize))))
    }

    /// How far along a ray `body` first meets placed object `object` (its number, `Tri::object`; one that doesn't move), if
    /// within `max`, and that face's normal, turned to face back along the ray; the other objects and the terrain are left
    /// out. What of a ship with rooms is over a character in them, and what of it a grenade flies into (#983, bf_play's
    /// play_ships.rs). It is for short looks, as it goes through every cell of the grid under the ray's box: the walk
    /// of the other rays (`ray_tri_where`) looks at a place each metre and can miss a wall in a cell it cuts the corner of.
    pub fn ray_of(&self, origin: Vec3, dir: Vec3, max: f32, object: u32, body: Body) -> Option<(f32, Vec3)> {
        let end = origin + dir * max;
        let (lo, hi) = (origin.min(end), origin.max(end));
        let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        let cells = (c0.0..=c1.0).flat_map(|x| (c0.1..=c1.1).map(move |z| (x, z)));
        cells.filter_map(|c| self.cells.get(&c)).flatten().map(|&i| &self.tris[i as usize])
            .filter(|t| t.object == Some(object) && body.meets(t) && self.solid(t))
            .filter_map(|t| ray_triangle(&t.v, origin, dir).filter(|d| (1e-4..max).contains(d)).map(|d| (d, t.front)))
            .min_by(|a, b| a.0.total_cmp(&b.0)).map(|(d, front)| (d, if front.dot(dir) > 0.0 { -front } else { front }))
    }

    /// Distance along a ray to the terrain alone (no objects or blockers), if within `max`: the
    /// sight test of the game's target search, whose world query (FUN_000df0a0 with the flags
    /// 0xfffffffa that FUN_002237c0 sets) takes the terrain and some dynamic objects but none of
    /// the level's placed geometry.
    pub fn ray_terrain(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| t.terrain).map(|(t, _)| t)
    }

    /// How far along a ray the first thing `ray_shot` would meet is, within `max`, with the
    /// triangles of the placed objects `objects` (`Tri::object`) left out too: the blockers out, as
    /// the sight ray's filter has them (play_roller.rs `clear`), and the objects of the ray's ends.
    /// The AI's sight ray and muzzle corridor to the driver of the player's hummer (#558, bf_play's
    /// play_vehicle_ai.rs) pass that hummer and its cargo, as the game's pair ray has the objects of
    /// both its ends on its exclusion list (FUN_0004cfd0 puts them there, FUN_000df0a0 skips them).
    pub fn ray_shot_past(&self, origin: Vec3, dir: Vec3, max: f32, objects: &[u32]) -> Option<f32> {
        self.ray_tri_where(origin, dir, max, |t| !t.blocker && !t.object.is_some_and(|o| objects.contains(&o))).map(|(t, _)| t)
    }

    /// What a shot's ray meets first within `max` (`ShotHit`), as a weapon's world query takes
    /// the world: the filter a bolt's sweep (FUN_00225440) and an instant ray (FUN_00230040,
    /// FUN_00230400) cast with (vtable 0x394848) leaves out every body kind but the PID_ list's 0,
    /// 1 and 2 (its +0x10c mask 0xfffffff8: FUN_000df0a0 tests the objects' bodies, the bones
    /// and the terrain, and skips the blockers' list, kinds 4, 6 and 8), so the level's
    /// invisible blockers aren't met; nor is body `skip` (the object a bolt last passed through,
    /// its +0x40).
    pub fn ray_shot(&self, origin: Vec3, dir: Vec3, max: f32, skip: Option<u32>) -> Option<ShotHit> {
        self.ray_shot_hit_past(origin, dir, max, skip, &[])
    }

    /// `ray_shot` with the triangles of the placed objects `objects` (`Tri::object`) left out too, as `ray_shot_past`: what the sweeps of
    /// a bolt an AI fired at a rider in the player's hummer meet (#561, bf_play's play_bolts.rs `sweep`: it passes that hummer and its
    /// cargo, so it reaches the rider's body in its seat). With no object it is `ray_shot`.
    pub fn ray_shot_hit_past(&self, origin: Vec3, dir: Vec3, max: f32, skip: Option<u32>, objects: &[u32]) -> Option<ShotHit> {
        let keep = |t: &Tri| !t.blocker && Some(t.body) != skip && !t.object.is_some_and(|o| objects.contains(&o));
        let (t, i) = self.ray_tri_where(origin, dir, max, keep)?;
        let Some(i) = i else {
            // (the flat floor's ground)
            return (skip != Some(FLAT_BODY)).then_some(ShotHit { t, normal: Vec3::Y, material: 0, terrain: true, body: FLAT_BODY, breakable: None });
        };
        let tri = i;
        let n = (tri.v[1] - tri.v[0]).cross(tri.v[2] - tri.v[0]).normalize_or(Vec3::Y);
        // (the material by `ray_material`'s rule: of a face met from its front within FRONT_SLACK)
        let front = self.ray_tri_where(origin, dir, (t + FRONT_SLACK).min(max), |x| keep(x) && (x.v[1] - x.v[0]).cross(x.v[2] - x.v[0]).dot(dir) < 0.0)
            .and_then(|(_, j)| j).unwrap_or(i);
        Some(ShotHit { t, normal: if n.dot(dir) > 0.0 { -n } else { n }, material: front.material & MATERIAL_ID, terrain: tri.terrain,
                       body: tri.body, breakable: tri.piece.filter(|p| !p.1).map(|p| p.0 as usize) })
    }

    /// Every crossing of a body's surface a shot's ray makes within `max`, nearest first
    /// (`ShotHit`, by `ray_shot`'s filter): the multi-hit ray of an instant ray that passes through
    /// what it hits (FUN_00230400 casts FUN_000dd8e0 with its list). That query's collector
    /// (vtable 0x39efc8, its hit method 0x2b7af0) keeps every hit the ray caster hands it, up to
    /// 256, each in a table keyed by the record itself (FUN_002b8ea0): nothing merges the hits of
    /// one body. So a closed object is met twice, where the ray goes in and where it comes out
    /// (#287: the Rail RVR's ray takes two hits off the supply crate in take02, the base gate's
    /// leaf in take01 and take03, and the objects behind the Heavy in take05; the Rail CLVR's off
    /// the object behind the Shrike in take17), and the terrain's floor once (take04). That the
    /// caster reports each face it crosses is read from those takes: the faces come as Ipion's
    /// flat ledges (`Tri::front`), not traced inside the caster. A face's twin (the same corners
    /// wound the other way, met at the same distance) and an edge two faces share are one
    /// crossing: of crossings of a body within FRONT_SLACK of each other the first is kept, with
    /// the material of the one met from its front (`ray_material`'s twins). Its filter leaves the
    /// liquids out too (its +0x110, 0x400000: object type 22), as `solid` does every query's.
    pub fn ray_shot_all(&self, origin: Vec3, dir: Vec3, max: f32) -> Vec<ShotHit> {
        // every face the ray crosses: (how far along, the triangle)
        let mut crossings: Vec<(f32, Tri)> = vec![];
        let mut seen = HashSet::new();
        let flat = Vec2::new(dir.x, dir.z).length();
        let step = if flat > 1e-4 { (CELL * 0.5 / flat).min(max) } else { max };
        let mut t = 0.0;
        loop {
            let p = origin + dir * t;
            for &i in self.near(p.x, p.z) {
                if !seen.insert(i) {
                    continue;
                }
                let tri = &self.tris[i as usize];
                if !self.solid(tri) || tri.blocker {
                    continue;
                }
                if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d <= max) {
                    crossings.push((d, *tri));
                }
            }
            if t >= max {
                break;
            }
            t = (t + step).min(max);
        }
        // (the moving objects where they are now, #553)
        if let Some(moving) = self.movers() {
            for o in moving.iter().filter(|o| o.on_ray(origin, dir, max)) {
                for tri in o.tris.iter().filter(|t| self.live(t) && !t.blocker) {
                    if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d <= max) {
                        crossings.push((d, *tri));
                    }
                }
            }
        }
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let front = |j: &Tri| (j.v[1] - j.v[0]).cross(j.v[2] - j.v[0]).dot(dir) < 0.0;
        // one crossing per twin pair or shared edge: (how far along, the triangle it takes its
        // material from)
        let mut kept: Vec<(f32, Tri)> = vec![];
        for (d, i) in crossings {
            let body = i.body;
            let twin = kept.iter_mut().rev().take_while(|k| d - k.0 <= FRONT_SLACK).find(|k| k.1.body == body);
            match twin {
                // (the face met from its front carries the material and the flags)
                Some(k) => {
                    if front(&i) && !front(&k.1) {
                        k.1 = i;
                    }
                }
                None => kept.push((d, i)),
            }
        }
        let mut out: Vec<ShotHit> = kept.into_iter().map(|(t, i)| {
            let tri = &i;
            let n = (tri.v[1] - tri.v[0]).cross(tri.v[2] - tri.v[0]).normalize_or(Vec3::Y);
            ShotHit { t, normal: if n.dot(dir) > 0.0 { -n } else { n }, material: tri.material & MATERIAL_ID, terrain: tri.terrain, body: tri.body,
                      breakable: tri.piece.filter(|p| !p.1).map(|p| p.0 as usize) }
        }).collect();
        // (the flat floor's ground, met from above, but where the map editor's ground is: #194; none
        // on a map that ends at its ground, #674: `plane`)
        if let Some(g) = self.plane().filter(|_| dir.y < -1e-4) {
            let d = (g - origin.y) / dir.y;
            let at = origin + dir * d;
            if d > 1e-3 && d <= max && self.flat_at(at.x, at.z).is_some() {
                out.push(ShotHit { t: d, normal: Vec3::Y, material: 0, terrain: true, body: FLAT_BODY, breakable: None });
            }
        }
        out.sort_by(|a, b| a.t.total_cmp(&b.t));
        out
    }

    /// The solid triangles that meet the convex hull of `points` (`convex_meet`), and the flat
    /// floor's ground under them where the hull reaches down to it (a triangle of it round the
    /// hull): the follow camera's wedge test (play_camera.rs), where FUN_00152a50 gathers the
    /// world's triangles round the wedge (its query mode 1: FUN_001516c0 keeps a leaf's triangle
    /// when FUN_00167c40 says it meets the wedge) from the static mesh and the collidable objects
    /// in their current pose, not characters or weapons (FUN_0006ef40's mask, the filter 0x6efb0:
    /// todo/126 answers.md Q8). The level's blockers aren't met: the takes' camera passes the
    /// hangar's on e34 (take17: 1.902 m at +0.061, where its blocker 1.2 m behind Tex would leave
    /// 0.4) and the fence's at the range spot; which class keeps them out isn't traced (one of the
    /// mask's types 15 / 19 / 24, or no collidable flag: a guess).
    pub fn hull_triangles(&self, points: &[Vec3]) -> Vec<[Vec3; 3]> {
        self.hull_triangles_except(points, None)
    }

    /// `hull_triangles` without the triangles of placed object `own` (its index in
    /// `Level::objects`): the camera's own target's. FUN_000718f0 hands the query the camera's
    /// target (cam+0x148, at 0x71af6) and FUN_0006ef40 keeps its scene node (+0x118); the filter
    /// 0x6efb0 drops every object of that node. A character's camera never meets its character
    /// (characters aren't met at all); a turret's view (play_turret_control.rs, #476) would meet
    /// the turret's own dome round its pivot without it. What a breakable `own` leaves behind is
    /// left out too: the collision here has it from the death on (`set_broken`), where the game's
    /// wreck is a new object the frame after (the break, FUN_0015af20), when the turret and its
    /// view are gone; met in the death's frame it pulled the view in to 1.25 m for that frame.
    pub fn hull_triangles_except(&self, points: &[Vec3], own: Option<usize>) -> Vec<[Vec3; 3]> {
        match own {
            Some(o) => self.hull_triangles_except_all(points, &[o as u32]),
            None => self.hull_triangles_except_all(points, &[]),
        }
    }

    /// `hull_triangles_except` without the triangles of any of the placed objects `own` (their indices in `Level::objects`), and
    /// what each leaves behind if it's breakable: a driven hummer's view (bf_play's play_vehicle_camera.rs, #556), whose wedge
    /// meets neither the hummer's own hull nor what stands inside it (the fuel cans in mp8's `fv_hummer_0` bed pulled the view
    /// into the hull: `Arena::objects_within`, the cargo play_driving.rs's body leaves out of its contacts).
    pub fn hull_triangles_except_all(&self, points: &[Vec3], own: &[u32]) -> Vec<[Vec3; 3]> {
        let remains: Vec<(u32, bool)> = own.iter().filter_map(|&o| self.breakable_of.get(&(o as usize)).map(|&b| (b, true))).collect();
        let Some(&first) = points.first() else { return vec![] };
        let (lo, hi) = points.iter().fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let mut out = vec![];
        if let Some(g) = self.plane().filter(|&g| lo.y <= g) {
            for ground in self.flat_faces(g, lo, hi, false) {
                if convex_meet(points, &ground) {
                    out.push(ground);
                }
            }
        }
        let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        let mut seen = HashSet::new();
        let mut meet = |t: &Tri| {
            if t.blocker || t.object.is_some_and(|o| own.contains(&o)) || t.piece.is_some_and(|p| remains.contains(&p)) {
                return;
            }
            let (tlo, thi) = (t.v[0].min(t.v[1]).min(t.v[2]), t.v[0].max(t.v[1]).max(t.v[2]));
            if tlo.cmpgt(hi).any() || thi.cmplt(lo).any() {
                return;
            }
            if convex_meet(points, &t.v) {
                out.push(t.v);
            }
        };
        for x in c0.0..=c1.0 {
            for z in c0.1..=c1.1 {
                for &i in self.cells.get(&(x, z)).map_or(&[][..], |v| v.as_slice()) {
                    if !seen.insert(i) {
                        continue;
                    }
                    let t = &self.tris[i as usize];
                    if self.solid(t) {
                        meet(t);
                    }
                }
            }
        }
        // (the moving objects in their current pose, #553, as the game's query takes every
        // collidable object)
        if let Some(moving) = self.movers() {
            for o in moving.iter().filter(|o| o.meets(lo, hi)) {
                for t in o.tris.iter().filter(|t| self.live(t)) {
                    meet(t);
                }
            }
        }
        out
    }

    /// The solid faces whose box meets `lo`..`hi` that `body` meets: what a ragdoll's bodies rest
    /// on and lean against (#259, play_ragdoll.rs). The terrain and the placed objects' parts;
    /// the level's blockers (a hinter among them) only for a character's body (`Body::Character`),
    /// not a corpse's (`Body::Thing`: its bodies are
    /// PID_BONE, which Ipion's pair table at 0x3c01e8 keeps off them, #298); never a liquid, an
    /// open door's leaf, a broken object's (`solid`), nor a face of a rock that faces into it
    /// (`Tri::inner`). Each by its front (`Tri::front`); a drawn triangle of a level without
    /// collision data faces either way (`Face::two_sided`). With the flat floor, its ground under
    /// the box as a face round it.
    pub fn faces_near(&self, lo: Vec3, hi: Vec3, body: Body) -> Vec<Face> {
        self.faces_near_except(lo, hi, body, &[])
    }

    /// `faces_near` without the faces of the placed objects `own` (their numbers, `Tri::object`: an
    /// index in `Level::objects` or the map editor's past them; their own parts' and their level
    /// blockers', made movable or not, and what each leaves behind if it's breakable, as
    /// `hull_triangles_except` leaves its target out): what a driven hummer's body and wheels meet
    /// (bf_play's play_driving.rs, #555), whose own collision and its cargo's (`objects_within`) move
    /// with it and would otherwise hold it where it stands.
    pub fn faces_near_except(&self, lo: Vec3, hi: Vec3, body: Body, own: &[u32]) -> Vec<Face> {
        let remains: Vec<(u32, bool)> = own.iter().filter_map(|o| self.breakable_of.get(&(*o as usize)).map(|&b| (b, true))).collect();
        let mut out = vec![];
        if let Some(g) = self.plane().filter(|&g| lo.y <= g) {
            out.extend(self.flat_faces(g, lo, hi, true).into_iter().map(|v| Face { v, n: Vec3::Y, two_sided: false, blocker: false, material: 0, door: None }));
        }
        let (c0, c1) = (cell(lo.x, lo.z), cell(hi.x, hi.z));
        let mut seen = HashSet::new();
        let mut face = |t: &Tri| {
            if t.inner || !body.meets(t) || t.object.is_some_and(|o| own.contains(&o)) || t.piece.is_some_and(|p| remains.contains(&p)) {
                return;
            }
            let (tlo, thi) = (t.v[0].min(t.v[1]).min(t.v[2]), t.v[0].max(t.v[1]).max(t.v[2]));
            if tlo.cmpgt(hi).any() || thi.cmplt(lo).any() {
                return;
            }
            out.push(Face { v: t.v, n: if t.two_sided { t.n } else { t.front }, two_sided: t.two_sided, blocker: t.blocker, material: t.material & MATERIAL_ID, door: t.door });
        };
        for x in c0.0..=c1.0 {
            for z in c0.1..=c1.1 {
                for &i in self.cells.get(&(x, z)).map_or(&[][..], |v| v.as_slice()) {
                    if !seen.insert(i) {
                        continue;
                    }
                    let t = &self.tris[i as usize];
                    if self.solid(t) {
                        face(t);
                    }
                }
            }
        }
        // (the moving objects where they are now, #553)
        if let Some(moving) = self.movers() {
            for o in moving.iter().filter(|o| o.meets(lo, hi)) {
                for t in o.tris.iter().filter(|t| self.live(t)) {
                    face(t);
                }
            }
        }
        out
    }

    /// The placed objects other than `own` whose collision lies wholly inside the box `lo`..`hi` of
    /// the frame `place` (`slack` m wider each way), where each is now (a moving one's copies, #553):
    /// every triangle of its own parts and its level blocker (`Tri::object`), whole or broken, and
    /// none a liquid's. Their numbers (`Tri::object`): an index in `Level::objects`, or past them
    /// what the map editor put down (a scenery piece, a turret, a stand: #622, #623). What stands
    /// inside a hummer at its first drive (bf_play's play_driving.rs, #555: a barrel or fuel cans in
    /// its bed, which its body's contacts would otherwise meet from inside; it carries the level's
    /// alone, `Car::board`). In the order of their numbers.
    pub fn objects_within(&self, place: Mat4, lo: Vec3, hi: Vec3, slack: f32, own: u32) -> Vec<u32> {
        let to_box = place.inverse();
        let (lo, hi) = (lo - Vec3::splat(slack), hi + Vec3::splat(slack));
        let inside = |t: &Tri| t.v.iter().all(|p| {
            let q = to_box.transform_point3(*p);
            q.cmpge(lo).all() && q.cmple(hi).all()
        });
        // (the box's corners in the world, and the box round them: where the cells and the moving objects are looked through)
        let (wlo, whi) = (0..8).map(|k| place.transform_point3(Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y },
                                                                         if k & 4 == 0 { lo.z } else { hi.z })))
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), c| (l.min(c), h.max(c)));
        let moving = self.movers();
        let detached = |t: &Tri| self.moves.load(Ordering::Relaxed) && self.detached.get(t.body as usize).is_some_and(|d| d.load(Ordering::Relaxed));
        // (each object with a triangle inside: the static index's where its own isn't moving, a moving one's copies)
        let mut found = std::collections::BTreeSet::new();
        let (c0, c1) = (cell(wlo.x, wlo.z), cell(whi.x, whi.z));
        for x in c0.0..=c1.0 {
            for z in c0.1..=c1.1 {
                for &i in self.cells.get(&(x, z)).map_or(&[][..], |v| v.as_slice()) {
                    let t = &self.tris[i as usize];
                    if let Some(o) = t.object.filter(|&o| o != own && !found.contains(&o)) {
                        if !detached(t) && inside(t) {
                            found.insert(o);
                        }
                    }
                }
            }
        }
        for m in moving.iter().flat_map(|m| m.iter()).filter(|m| m.object != own && m.meets(wlo, whi)) {
            if m.tris.iter().any(|t| t.object == Some(m.object) && inside(t)) {
                found.insert(m.object);
            }
        }
        // (and every triangle of it inside)
        found.into_iter().filter(|&o| {
            let tris: Vec<&Tri> = match moving.as_ref().and_then(|m| m.iter().find(|m| m.object == o)) {
                Some(m) => m.tris.iter().filter(|t| t.object == Some(o)).collect(),
                None => self.spans.iter().map(|&(a, b)| &self.tris[a as usize..b as usize]).filter(|s| s.first().is_some_and(|t| t.object == Some(o)))
                    .flatten().collect(),
            };
            !tris.is_empty() && tris.iter().all(|t| t.liquid.is_none() && inside(t))
        }).collect()
    }

    /// `ray`, with (a copy of) the triangle hit (None: the flat floor's ground).
    fn ray_tri(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, Option<Tri>)> {
        self.ray_tri_where(origin, dir, max, |_| true)
    }

    /// `ray_tri` against the solid triangles `keep` takes, and the flat floor's ground (terrain,
    /// which every `keep` here takes) met from above, as the flat floor's own rays meet it
    /// (play.rs `ray_hit`); and the moving objects' where they are now (#553), after the static
    /// index's (one of theirs is the hit only when it's nearer). The triangle hit is given as a
    /// copy.
    fn ray_tri_where(&self, origin: Vec3, dir: Vec3, max: f32, keep: impl Fn(&Tri) -> bool) -> Option<(f32, Option<Tri>)> {
        let mut best = max;
        let mut hit = None;
        if let Some(g) = self.plane().filter(|_| dir.y < -1e-4) {
            let d = (g - origin.y) / dir.y;
            let at = origin + dir * d;
            if d > 1e-3 && d < best && self.flat_at(at.x, at.z).is_some() {
                best = d;
                hit = Some(None);
            }
        }
        let mut seen = HashSet::new();
        let flat = Vec2::new(dir.x, dir.z).length();
        let step = if flat > 1e-4 { (CELL * 0.5 / flat).min(max) } else { max };
        let mut t = 0.0;
        loop {
            let p = origin + dir * t;
            for &i in self.near(p.x, p.z) {
                if !seen.insert(i) {
                    continue;
                }
                let tri = &self.tris[i as usize];
                if !self.solid(tri) || !keep(tri) {
                    continue;
                }
                if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d < best) {
                    best = d;
                    hit = Some(Some(*tri));
                }
            }
            if t >= best || t >= max {
                break;
            }
            t = (t + step).min(max);
        }
        if let Some(moving) = self.movers() {
            for o in moving.iter() {
                if !o.on_ray(origin, dir, best) {
                    continue;
                }
                for tri in o.tris.iter().filter(|t| self.live(t) && keep(t)) {
                    if let Some(d) = ray_triangle(&tri.v, origin, dir).filter(|&d| d > 1e-3 && d < best) {
                        best = d;
                        hit = Some(Some(*tri));
                    }
                }
            }
        }
        hit.map(|i| (best, i))
    }

    /// Drop the level's pickups onto the floor below them (their mesh's bottom on it): a thing's
    /// floor, not a blocker's top (`Body::Thing`, #298).
    pub fn settle_pickups(&self, game: &Game, level: &mut Level) {
        let mut bottoms: HashMap<u32, f32> = HashMap::new();
        for o in level.objects.iter_mut().filter(|o| is_pickup(o.tag)) {
            let Some(arch) = o.archetype else { continue };
            let bottom = *bottoms.entry(arch).or_insert_with(|| {
                model_tris(game, arch).iter().flat_map(|(t, _, _)| t).map(|v| v.y).fold(f32::MAX, f32::min)
            });
            if bottom == f32::MAX {
                continue;
            }
            let at = o.transform.w_axis;
            if let Some((y, _)) = self.floor_below(at.x, at.z, at.y + 0.5, Body::Thing) {
                o.transform.w_axis.y = y - bottom * o.transform.y_axis.y;
            }
        }
    }
}

/// How far a hull's point keeps off a face that is no floor (m, `Arena::hull_stop`). Reloaded's own.
const HULL_GAP: f32 = 0.01;

/// The share of its way from `from` to `to` that a hull's point goes before it meets the face `t` from its front (`Arena::hull_stop`):
/// None where it doesn't.
fn hull_meets(t: &Tri, from: Vec3, to: Vec3) -> Option<f32> {
    let mut n = t.front;
    let mut before = (from - t.v[0]).dot(n);
    if t.two_sided && before < 0.0 {
        (n, before) = (-n, -before);
    }
    let after = (to - t.v[0]).dot(n);
    // (a floor is rested on; what a hull has come down on may be under it by a hair)
    let keep = if n.y >= FLOOR_NORMAL { -0.002 } else { HULL_GAP };
    if before < -0.01 || after >= before || after >= keep {
        return None;
    }
    // where the way, carried on to the face's plane, crosses it: in the face, or it passes by
    ray_triangle(&t.v, from, to - from)?;
    Some(((before - keep.max(0.0)) / (before - after)).clamp(0.0, 1.0))
}

/// Where a ray (from `origin` along unit `dir`) crosses triangle `v`, met from either side
/// (Moller-Trumbore): how far along, if it does. A door's rig asks its frame with it too (door_rig.rs).
pub(crate) fn ray_triangle(v: &[Vec3; 3], origin: Vec3, dir: Vec3) -> Option<f32> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let pv = dir.cross(e2);
    let det = e1.dot(pv);
    if det.abs() < 1e-9 {
        return None;
    }
    let tv = origin - v[0];
    let u = tv.dot(pv) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = tv.cross(e1);
    let w = dir.dot(qv) / det;
    if w < 0.0 || u + w > 1.0 {
        return None;
    }
    Some(e2.dot(qv) / det)
}

/// The height at (x, z) of the triangle of corners `v`, if (x, z) is over it (with a little slack,
/// 1e-4 of its size: a floor's edge holds a foot on it). The arena's floor queries
/// (`Arena::height_on`), and the scenery scan's look for a door's floor (bf/pieces.rs, #1001).
pub(crate) fn height_over(v: &[Vec3; 3], x: f32, z: f32) -> Option<f32> {
    let p = Vec2::new(x, z);
    let [a, b, c] = v.map(|v| Vec2::new(v.x, v.z));
    let d = (b - a).perp_dot(c - a);
    if d.abs() < 1e-8 {
        return None;
    }
    let s = (p - a).perp_dot(c - a) / d;
    let t = (b - a).perp_dot(p - a) / d;
    (s >= -1e-4 && t >= -1e-4 && s + t <= 1.0001).then(|| v[0].y + (v[1].y - v[0].y) * s + (v[2].y - v[0].y) * t)
}

/// A placed object's triangles in its own frame (`physics_tris`, or `model_tris` on a level
/// without collision data), its parts placed through their whole joint chains at rest as
/// `WeaponModel::load` places them (a turret's, #475; the AA gun's and the dish's, #483).
fn object_tris(game: &Game, arch: u32, physics: bool) -> Vec<([Vec3; 3], bool, u8)> {
    let Ok(m) = WeaponModel::load(game, arch) else { return vec![] };
    if physics { model_physics(game, arch, &m) } else { model_drawn(game, arch, &m) }
}

/// The models a breakable placed object of type `kind` leaves behind when it breaks (the archetypes
/// of the game objects in its debris list: the missile rack's stand, a destroyed turret's wreck),
/// whose collision blocks once it is broken (`Arena::new`, and `Arena::place_turret` for the turrets
/// the map editor places, #538).
pub fn remains_of(game: &Game, kind: u32) -> Vec<u32> {
    let kinds: Vec<u32> = game.breakable(kind).map(|t| t.debris.iter().map(|d| d.kind)
        .filter(|k| game.object_types.get(k).is_some_and(|t| t.object_type == OBJECT_GAME)).collect()).unwrap_or_default();
    kinds.into_iter().filter_map(|k| game.object_meshes.get(&k).copied()).collect()
}

/// An archetype's collision triangles in its own frame (each part's surface, placed as the
/// part), flagged if they belong to a part that moves as a door leaf (`leaf_parts`), with their
/// material.
pub fn physics_tris(game: &Game, arch: u32) -> Vec<([Vec3; 3], bool, u8)> {
    posed_physics_tris(game, arch, &[])
}

/// `physics_tris` with each part that `pose` names standing where it puts it (#1001: a door open,
/// `level_scene::open_pose`; the part's surface moves with its drawn place).
pub fn posed_physics_tris(game: &Game, arch: u32, pose: &[(u32, Transform)]) -> Vec<([Vec3; 3], bool, u8)> {
    let Ok(mut m) = WeaponModel::load(game, arch) else { return vec![] };
    for p in &mut m.parts {
        if let Some((_, at)) = pose.iter().find(|(name, _)| *name == p.name) {
            (p.offset, p.rotation) = (at.translation, at.rotation);
        }
    }
    model_physics(game, arch, &m)
}

/// One part of an archetype's collision (`part_tris`): the part's name (`ObjectPart::name`), its place
/// at rest in the object's frame, and its triangles in its own, each with its material.
#[derive(Clone, Debug)]
pub struct PartTris {
    pub name: u32,
    pub rest: Transform,
    pub tris: Vec<([Vec3; 3], u8)>,
}

impl PartTris {
    /// Its triangles with the part standing at `at` in the object's frame.
    fn placed(&self, at: &Transform) -> impl Iterator<Item = ([Vec3; 3], u8)> + '_ {
        let place = at.compute_matrix();
        self.tris.iter().map(move |(t, m)| (t.map(|v| place.transform_point3(v)), *m))
    }
}

/// An archetype's collision part by part (#725): what a placed door's is made of whichever way it stands
/// (`stood`) or works (`DoorTris::of`). The parts without a collision surface are left out.
pub fn part_tris(game: &Game, arch: u32) -> Vec<PartTris> {
    let Ok(m) = WeaponModel::load_bare(game, arch) else { return vec![] };
    m.parts.iter().filter_map(|p| Some(PartTris { name: p.name, rest: Transform::from_translation(p.offset).with_rotation(p.rotation),
                                                  tris: game.collision(p.physics?) })).collect()
}

/// `parts`' triangles in the object's frame with each part that `pose` names standing where it puts it
/// (#1001: a door open) and the rest where they are at rest.
pub fn stood(parts: &[PartTris], pose: &[(u32, Transform)]) -> Vec<([Vec3; 3], u8)> {
    parts.iter().flat_map(|p| p.placed(pose.iter().find(|(name, _)| *name == p.name).map_or(&p.rest, |(_, at)| at))).collect()
}

/// A placed door's collision in its own frame, by what becomes of it as the door works (#725,
/// `Arena::with_door`), each triangle with its material.
#[derive(Clone, Debug, Default)]
pub struct DoorTris {
    /// what stays put: its frame, and the leaves that don't work
    pub still: Vec<([Vec3; 3], u8)>,
    /// the leaves that work, shut, and the same where they stand open
    pub shut: Vec<([Vec3; 3], u8)>,
    pub open: Vec<([Vec3; 3], u8)>,
}

impl DoorTris {
    /// `parts` as a door's whose leaves that work are those `open` names, each with its place in the
    /// door's frame when it stands open (`door_rig::DoorRig::open`).
    pub fn of(parts: &[PartTris], open: &[(u32, Transform)]) -> DoorTris {
        let mut out = DoorTris::default();
        for p in parts {
            match open.iter().find(|(name, _)| *name == p.name) {
                Some((_, at)) => {
                    out.shut.extend(p.placed(&p.rest));
                    out.open.extend(p.placed(at));
                }
                None => out.still.extend(p.placed(&p.rest)),
            }
        }
        out
    }

    /// How many triangles it has, those of its working leaves counted once.
    pub fn count(&self) -> usize {
        self.still.len() + self.shut.len()
    }
}

/// `physics_tris` of archetype `arch`'s model `m`, its parts placed as `m` has them.
fn model_physics(game: &Game, arch: u32, m: &WeaponModel) -> Vec<([Vec3; 3], bool, u8)> {
    let leaves = leaf_parts(m, &crate::level_scene::animated_parts(game, arch));
    let mut out = vec![];
    for (p, &leaf) in m.parts.iter().zip(&leaves) {
        let Some(s) = p.physics else { continue };
        let place = Mat4::from_rotation_translation(p.rotation, p.offset);
        for (t, mat) in game.collision(s) {
            out.push((t.map(|v| place.transform_point3(v)), leaf, mat));
        }
    }
    out
}

/// An archetype's drawn triangles in its own frame (cut-out and undrawn materials left out),
/// for levels without collision data, flagged if they belong to a part that moves as a door leaf
/// (`leaf_parts`).
fn model_tris(game: &Game, arch: u32) -> Vec<([Vec3; 3], bool, u8)> {
    WeaponModel::load(game, arch).map_or(vec![], |m| model_drawn(game, arch, &m))
}

/// `model_tris` of archetype `arch`'s model `m`, its parts placed as `m` has them.
fn model_drawn(game: &Game, arch: u32, m: &WeaponModel) -> Vec<([Vec3; 3], bool, u8)> {
    let leaves = leaf_parts(m, &crate::level_scene::animated_parts(game, arch));
    let mut out = vec![];
    for (p, &leaf) in m.parts.iter().zip(&leaves) {
        let place = Mat4::from_rotation_translation(p.rotation, p.offset);
        for g in p.geosets.iter().filter(|g| !CUTOUT_TYPES.contains(&game.material_type(g.material)) && visible(game, g)) {
            for t in g.indices.chunks_exact(3) {
                out.push(([0, 1, 2].map(|k| place.transform_point3(Vec3::from(g.positions[t[k] as usize]))), leaf, 0));
            }
        }
    }
    out
}

/// Whether each part of `m` moves as a door's leaf (in `parts`' order): a sliding one, or one its
/// archetype's clips move on a transform joint or a hinge (`moving`: level_scene
/// `animated_parts`), that hangs from the model's frame (`WeaponModel::on_root`: the root part, or
/// a part on it). Its triangles stop blocking while its door is open (an object that isn't a door
/// has no door to open).
///
/// A part further down the tree (m09_b's AA gun's gun and body, on its mount; the dish's skin and
/// struts h_ec5d3ae0, on its ribs) never is one, as when the demo didn't animate them: a door's
/// triangles are on or off as a whole, and the arena has no collision that follows a clip's part
/// (the turrets' neither, #477), so what hangs from a part keeps blocking where it rests.
/// Otherwise the AA gun's gun h_e93910c4, the part the clip its anim-trigger plays moves (the
/// body, h_087442f6, is named by no clip, and the mount's clip is never played), would be a leaf
/// whose triangles stop blocking for good once the recoil had run past 0.6 of the clip, the tube
/// back at rest (#483).
fn leaf_parts(m: &WeaponModel, moving: &HashMap<u32, crate::level_scene::Animated>) -> Vec<bool> {
    m.on_root().into_iter().zip(&m.parts).map(|(on_root, p)| on_root && (p.slide_axis.is_some() || moving.contains_key(&p.name))).collect()
}

/// The collision of a thing that is put in anew where it comes to rest: the map editor's ships (#1016).
mod anew;

#[cfg(test)]
mod tests {
    use super::*;

    /// A hull's points stop short of a wall that they come to from its front and rest on a floor they come down on; what they are behind
    /// doesn't hold them, and their own object doesn't count (#983).
    #[test]
    fn a_hull_stops_at_what_it_meets() {
        // a wall at x = 5 that faces -x, and a top of something at y = 2 that faces up
        let wall = ([Vec3::new(5., 0., -5.), Vec3::new(5., 0., 5.), Vec3::new(5., 5., 5.)], 2u8);
        let top = ([Vec3::new(-9., 2., -2.), Vec3::new(-7., 2., 2.), Vec3::new(-7., 2., -2.)], 2u8);
        let (a, piece) = Arena::flat(0.).with_piece(&[wall, top], Mat4::IDENTITY);
        let stop = |from: Vec3, to: Vec3, skip: u32| a.hull_stop(&[(from, to)], skip);
        let on = stop(Vec3::new(0., 1., 2.), Vec3::new(10., 1., 2.), u32::MAX).unwrap();
        assert!((on - 0.499).abs() < 1e-4, "{on}");
        assert_eq!(stop(Vec3::new(10., 1., 2.), Vec3::new(0., 1., 2.), u32::MAX), None);
        assert_eq!(stop(Vec3::new(0., 1., 2.), Vec3::new(10., 1., 2.), piece), None);
        let down = stop(Vec3::new(-7.5, 5., 0.), Vec3::new(-7.5, 0.5, 0.), u32::MAX).unwrap();
        assert!((down - 3. / 4.5).abs() < 1e-4, "{down}");
        // (resting on it, it goes on nowhere; and the flat floor holds it as any floor)
        assert_eq!(stop(Vec3::new(-7.5, 2., 0.), Vec3::new(-7.5, 1., 0.), u32::MAX), Some(0.));
        assert_eq!(stop(Vec3::new(-7.5, 2., 0.), Vec3::new(-7.5, 3., 0.), u32::MAX), None);
        assert_eq!(stop(Vec3::new(0., 1., 0.), Vec3::new(0., -1., 0.), u32::MAX), Some(0.5));
        // an invisible wall in front of the wall at x = 5 holds nothing of a hull's
        let mut a = a;
        a.add([Vec3::new(3., 0., -5.), Vec3::new(3., 0., 5.), Vec3::new(3., 5., 5.)], false, None, 2);
        a.tris.last_mut().unwrap().blocker = true;
        let on = a.hull_stop(&[(Vec3::new(0., 1., 2.), Vec3::new(10., 1., 2.))], u32::MAX).unwrap();
        assert!((on - 0.499).abs() < 1e-4, "{on}");
    }

    /// A box's twelve triangles from `lo` to `hi`, each wound to face out ((v1 - v0) x (v2 - v0)
    /// away from its middle).
    fn box_tris(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: bool, y: bool, z: bool| Vec3::new(if x { hi.x } else { lo.x }, if y { hi.y } else { lo.y }, if z { hi.z } else { lo.z });
        let quads = [
            [c(false, false, false), c(false, true, false), c(false, true, true), c(false, false, true)],
            [c(true, false, false), c(true, true, false), c(true, true, true), c(true, false, true)],
            [c(false, false, false), c(true, false, false), c(true, false, true), c(false, false, true)],
            [c(false, true, false), c(true, true, false), c(true, true, true), c(false, true, true)],
            [c(false, false, false), c(true, false, false), c(true, true, false), c(false, true, false)],
            [c(false, false, true), c(true, false, true), c(true, true, true), c(false, true, true)],
        ];
        let mid = (lo + hi) * 0.5;
        let mut out = vec![];
        for q in quads {
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                let centre = (t[0] + t[1] + t[2]) / 3.0;
                out.push(if n.dot(centre - mid) > 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        }
        out
    }

    /// The flat floor at 0 with one body of `tris` on it (twinned: each also wound the other way,
    /// as Ipion's lone triangles come).
    fn arena_with(tris: &[[Vec3; 3]], twinned: bool) -> Arena {
        let mut a = Arena::flat(0.0);
        for t in tris {
            a.add(*t, false, None, 0);
            if twinned {
                a.add([t[0], t[2], t[1]], false, None, 0);
            }
        }
        a.new_body(0);
        a
    }

    /// The flat floor at 0 with a liquid (a lava type, rate 30) of `tris`, one body (twinned: each
    /// also wound the other way, as the e40 ocean's 420 triangles and the e40, m02_a and e05
    /// liquids' come).
    fn arena_with_liquid(tris: &[[Vec3; 3]], twinned: bool) -> Arena {
        let mut a = Arena::flat(0.0);
        a.liquids.push(LiquidType { kind: 2, damage: [50.0, 50.0, 30.0], ..Default::default() });
        for t in tris {
            a.add(*t, false, None, 0);
            if twinned {
                a.add([t[0], t[2], t[1]], false, None, 0);
            }
        }
        for t in &mut a.tris {
            t.liquid = Some(0);
        }
        a.new_body(0);
        a
    }

    /// #152: a point in a liquid's box is in it however near the diagonal its top and bottom are
    /// split along (box_tris splits each face from its first corner to its third: x = z here),
    /// on it too; one under the box or over it isn't; twinned, each face counts once. The same a
    /// few centimetres off the diagonal of a box the size of sdm_e13's lava (512 m square) and of
    /// one a kilometre across (the e40 ocean's size), inside `height_on`'s slack, where a part read
    /// out.
    #[test]
    fn a_liquid_holds_a_point_on_its_diagonal() {
        for twinned in [false, true] {
            let a = arena_with_liquid(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), twinned);
            for (x, z) in [(0.3, 0.3), (0.3, 0.300_05), (0.300_05, 0.3), (-0.7, -0.7), (0.0, 0.0), (0.5, -0.2)] {
                assert!(a.liquid_inside(Vec3::new(x, 1.0, z)).is_some_and(|l| l.0 == 0 && (l.1 - 2.0).abs() < 1e-5), "in at {x}, {z} ({twinned})");
                assert!(a.liquid_inside(Vec3::new(x, -0.5, z)).is_none(), "under at {x}, {z} ({twinned})");
                assert!(a.liquid_inside(Vec3::new(x, 2.5, z)).is_none(), "over at {x}, {z} ({twinned})");
            }
        }
        let singe = arena_with_liquid(&box_tris(Vec3::new(-256.0, 12.94, -256.0), Vec3::new(256.0, 23.89, 256.0)), false);
        let big = arena_with_liquid(&box_tris(Vec3::new(-543.0, 12.94, -543.0), Vec3::new(543.0, 23.89, 543.0)), false);
        for (x, z) in [(10.0, 10.03), (10.03, 10.0), (-20.0, -20.0), (200.0, 199.97)] {
            assert!(singe.liquid_inside(Vec3::new(x, 23.5, z)).is_some(), "in at {x}, {z}");
            assert!(big.liquid_inside(Vec3::new(x, 23.5, z)).is_some(), "in at {x}, {z}");
            assert!(singe.liquid_inside(Vec3::new(x, 12.5, z)).is_none(), "under at {x}, {z}");
        }
    }

    /// #152 (`over_once`): of a fan of six triangles round a corner, each point within it is over
    /// one triangle: at the shared corner, on the spokes, between them.
    #[test]
    fn a_point_is_over_one_triangle_of_a_fan() {
        let ring: Vec<Vec3> = (0..6).map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 6.0;
            Vec3::new(3.0 * a.cos(), 1.0, 3.0 * a.sin())
        }).collect();
        let mut a = Arena::flat(0.0);
        for k in 0..6 {
            a.add([Vec3::new(0.0, 1.0, 0.0), ring[k], ring[(k + 1) % 6]], false, None, 0);
        }
        let mut points = vec![Vec2::ZERO, Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)];
        points.extend(ring.iter().map(|r| Vec2::new(r.x, r.z) * 0.5));
        points.extend((0..40).map(|k| Vec2::new((k as f32 * 0.37).sin(), (k as f32 * 0.61).cos()) * 1.5));
        for p in points {
            let n = a.tris.iter().filter(|t| Arena::over_once(t, p.x, p.y).is_some()).count();
            assert_eq!(n, 1, "{p:?}");
        }
    }

    /// A character's move on the flat floor: radius 0.4, 1.9 m tall, its wall test from 0.5 m up;
    /// the AI's (3 passes, as the tests before #292 swept every body).
    fn go(a: &Arena, from: Vec2, to: Vec2) -> Vec2 {
        a.move_body(from, to, 0.4, 0.0, 1.9, 0.5, None, Mover::Ai)
    }

    /// #285: a 2 m rock (a twinned box) holds a body out however fast it comes at it: in one 5 m
    /// move or in steps, it stops 0.4 m (its radius) short of the face; a move along the face
    /// isn't held, and one at it slantwise slides along it.
    #[test]
    fn a_rock_holds_a_body_out() {
        let a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
        assert!(a.solid_shell[0]);
        let m = go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1));
        assert!((m.x - -1.4).abs() < 0.01 && (m.y - 0.1).abs() < 1e-4, "{m:?}");
        let mut at = Vec2::new(-5.0, 0.3);
        for _ in 0..20 {
            at = go(&a, at, at + Vec2::new(0.6, 0.0));
            assert!(at.x <= -1.39, "{at:?}");
        }
        let along = go(&a, Vec2::new(-1.41, -3.0), Vec2::new(-1.41, 3.0));
        assert!(along.distance(Vec2::new(-1.41, 3.0)) < 1e-4, "{along:?}");
        let slant = go(&a, Vec2::new(-3.0, -2.0), Vec2::new(0.0, 1.0));
        assert!((slant.x - -1.4).abs() < 0.01 && slant.y > -0.5, "{slant:?}");
    }

    /// #292: a hinter (a blocker of physics-id 6: a twinned upright band, as sdm_e13's round its
    /// lava) holds the AI's characters and not the player's (FUN_0012cd10's sweep filter): a move
    /// at it stops the AI's 0.4 m short of it and takes the player's through; a step beside it is
    /// clear for the player and not for the AI (`clear`); what holds the AI is the hinter's body
    /// (`holding`, `body_kind`). A blocker of physics-id 4 holds both.
    #[test]
    fn a_hinter_holds_the_ai_alone() {
        let band = [[Vec3::new(0.0, -2.0, -3.0), Vec3::new(0.0, -2.0, 3.0), Vec3::new(0.0, 10.0, 3.0)],
                    [Vec3::new(0.0, -2.0, -3.0), Vec3::new(0.0, 10.0, 3.0), Vec3::new(0.0, 10.0, -3.0)]];
        for hinter in [true, false] {
            let mut a = arena_with(&band, true);
            for t in &mut a.tris {
                t.blocker = true;
                t.hinter = hinter;
            }
            assert!(!a.solid_shell[0]);
            let (from, to) = (Vec2::new(-3.0, 0.5), Vec2::new(3.0, 0.5));
            let ai = a.move_body(from, to, 0.4, 0.0, 1.9, 0.5, None, Mover::Ai);
            assert!((ai.x - -0.4).abs() < 0.01, "{ai:?}");
            let player = a.move_body(from, to, 0.4, 0.0, 1.9, 0.5, None, Mover::Player);
            if hinter {
                assert!(player.distance(to) < 1e-4, "{player:?}");
            } else {
                assert!((player.x - -0.4).abs() < 0.01, "{player:?}");
            }
            let beside = Vec2::new(-0.2, 0.5);
            assert_eq!(a.clear(beside, 0.4, 0.0, 1.9, 0.5, Mover::Player), hinter);
            assert!(!a.clear(beside, 0.4, 0.0, 1.9, 0.5, Mover::Ai));
            assert_eq!(a.holding(ai, Some(to), 0.4, 0.0, 1.9, 0.5, None, Mover::Ai), vec![0]);
            assert_eq!(a.holding(ai, Some(to), 0.4, 0.0, 1.9, 0.5, None, Mover::Player).is_empty(), hinter);
            assert!(a.holding(ai, Some(from), 0.4, 0.0, 1.9, 0.5, None, Mover::Ai).is_empty());
            assert_eq!(a.body_kind(0), if hinter { BodyKind::Hinter(None) } else { BodyKind::Blocker(None) });
        }
    }

    /// #285: a point inside the rock's solid is inside it (`inside`), one beside it or over it
    /// isn't; a body put inside is taken out to the nearest side, past its radius, its feet on
    /// the floor there; one outside is left alone.
    #[test]
    fn a_body_inside_a_rock_is_taken_out() {
        let a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
        assert_eq!(a.inside(Vec3::new(0.2, 0.7, 0.1)), Some(0));
        assert_eq!(a.inside(Vec3::new(1.3, 0.7, 0.1)), None);
        assert_eq!(a.inside(Vec3::new(0.2, 2.5, 0.1)), None);
        let m = a.out_of_rock(Vec2::new(0.2, 0.1), 0.4, 0.0, 1.9, 0.5, Mover::Ai).expect("in the rock");
        assert_eq!(m.floor, Some(0.0));
        assert!((m.at.x - 1.42).abs() < 0.01 && (m.at.y - 0.1).abs() < 0.01, "{:?}", m.at);
        assert!(a.inside_span(m.at, 0.5, 1.9).is_none());
        assert_eq!(a.out_of_rock(Vec2::new(-3.0, 0.1), 0.4, 0.0, 1.9, 0.5, Mover::Ai), None);
    }

    /// #285's test: the faces of a twinned rock that face into it (`Tri::inner`) are neither
    /// floors nor walls. A box over the ground from 0.2 m to 2 m: its bottom's twin facing up is
    /// inside it, under the step from the ground, and isn't stood on (it was: a body walking at a
    /// rock's foot went in onto it); its top is. Half its triangles face in.
    #[test]
    fn a_rock_faces_in_are_left_out() {
        let a = arena_with(&box_tris(Vec3::new(-1.0, 0.2, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
        assert_eq!(a.tris.iter().filter(|t| t.inner).count(), 12);
        assert_eq!(a.floor_below(0.5, 0.1, 0.5, Body::Character).map(|f| f.0), Some(0.0));
        assert_eq!(a.floor_below(0.5, 0.1, 2.4, Body::Character).map(|f| f.0), Some(2.0));
        assert!(a.tris.iter().filter(|t| t.inner).all(|t| t.front.dot((t.v[0] + t.v[1] + t.v[2]) / 3.0 - Vec3::new(0.0, 1.1, 0.0)) < 0.0));
        let m = go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1));
        assert!((m.x - -1.4).abs() < 0.01, "{m:?}");
    }

    /// #285: a lone triangle (not twinned) is met from its front only (FUN_00152d20): a wall
    /// facing -x holds a body coming from -x and lets one through from behind. A box wound to
    /// face out isn't stood on from inside (its bottom faces down), but is on its top.
    #[test]
    fn a_lone_face_is_met_from_its_front() {
        let wall = [[Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 3.0, 2.0)],
                    [Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 3.0, 2.0), Vec3::new(0.0, 3.0, -2.0)]];
        let a = arena_with(&wall, false);
        assert!(a.tris.iter().all(|t| t.front.x < -0.99));
        assert!((go(&a, Vec2::new(-3.0, 0.0), Vec2::new(3.0, 0.0)).x - -0.4).abs() < 0.01);
        assert!(go(&a, Vec2::new(3.0, 0.0), Vec2::new(-3.0, 0.0)).distance(Vec2::new(-3.0, 0.0)) < 1e-4);
        let b = arena_with(&box_tris(Vec3::new(-1.0, 0.5, -1.0), Vec3::new(1.0, 1.0, 1.0)), false);
        assert_eq!(b.floor_below(0.2, 0.1, 0.8, Body::Character).map(|f| f.0), Some(0.0));
        assert_eq!(b.floor_below(0.2, 0.1, 1.2, Body::Character).map(|f| f.0), Some(1.0));
    }

    /// #301: a decal laid on a whole breakable object's top lies on it (`floor_breakable`), on the
    /// ground once it's broken; a decal's ray back to its face finds it (`ray_breakable`); its
    /// level blocker's top (a box 0.1 m over it) is no decal's floor.
    #[test]
    fn a_decal_lies_on_a_whole_breakable() {
        let mut a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0)), true);
        let first = a.tris.len();
        for t in box_tris(Vec3::new(-1.1, 0.0, -1.1), Vec3::new(1.1, 1.1, 1.1)) {
            a.add(t, false, None, 0);
            a.add([t[0], t[2], t[1]], false, None, 0);
        }
        a.new_body(first);
        a.broken.push(AtomicBool::new(false));
        a.dead.push(AtomicBool::new(false));
        a.gone.push(AtomicBool::new(false));
        for t in &mut a.tris {
            t.piece = Some((0, false));
            t.blocker = t.body == 1;
        }
        assert_eq!(a.floor_breakable(0.3, 0.2, 1.5), Some(0));
        assert_eq!(a.floor_below(0.3, 0.2, 1.5, Body::Thing).map(|f| f.0), Some(1.0));
        assert_eq!(a.ray_breakable(Vec3::new(-1.05, 0.5, 0.2), Vec3::X, 0.1).and_then(|(_, b)| b), Some(0));
        a.set_broken(0, true);
        assert_eq!(a.floor_breakable(0.3, 0.2, 1.5), None);
        assert_eq!(a.floor_below(0.3, 0.2, 1.5, Body::Thing).map(|f| f.0), Some(0.0));
    }

    /// #557: the box round a breakable's collision (`breakable_boxes`) is its own triangles' and its blocker's,
    /// by its breakable number; one that is broken has none (what it leaves behind isn't it), and neither has a
    /// body taken out of the static index because its object moves (#553).
    #[test]
    fn a_breakables_box_is_its_collisions() {
        let mut a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0)), true);
        let first = a.tris.len();
        for t in box_tris(Vec3::new(-1.1, 0.0, -1.1), Vec3::new(1.1, 1.1, 1.1)) {
            a.add(t, false, None, 0);
            a.add([t[0], t[2], t[1]], false, None, 0);
        }
        a.new_body(first);
        a.broken.push(AtomicBool::new(false));
        a.dead.push(AtomicBool::new(false));
        a.gone.push(AtomicBool::new(false));
        for t in &mut a.tris {
            t.piece = Some((0, false));
            t.blocker = t.body == 1;
        }
        let boxes = a.breakable_boxes();
        assert_eq!(boxes.len(), 1);
        let (lo, hi) = boxes[&0];
        assert!((lo - Vec3::new(-1.1, 0.0, -1.1)).length() < 1e-5 && (hi - Vec3::new(1.1, 1.1, 1.1)).length() < 1e-5, "{lo:?} {hi:?}");
        // (broken: its own triangles stop blocking, what it leaves behind isn't in it)
        a.set_broken(0, true);
        assert!(a.breakable_boxes().is_empty());
    }

    /// #308: a breakable taken out of the world (`set_gone`: the end of its break, or a
    /// destroyer's removal) is told apart from one that is only broken (`set_broken`, its
    /// collision going at the start of the break); one no breakable has is never gone, and a copy
    /// keeps what was set.
    #[test]
    fn a_breakable_is_gone_apart_from_broken() {
        let mut a = Arena::flat(0.0);
        for _ in 0..2 {
            a.broken.push(AtomicBool::new(false));
            a.dead.push(AtomicBool::new(false));
            a.gone.push(AtomicBool::new(false));
        }
        a.set_broken(0, true);
        assert!(a.is_broken(0) && !a.is_gone(0));
        a.set_gone(0);
        assert!(a.is_gone(0) && !a.is_gone(1));
        a.set_gone(7);
        assert!(!a.is_gone(7));
        let copy = a.duplicate();
        assert!(copy.is_gone(0) && !copy.is_gone(1));
    }

    /// #538: a turret the map editor puts on the flat floor (`with_turret`) stands as a level's does.
    /// Its breakable number's flags are made, up to the number (the breakables the editor put down
    /// without collision before it, which the arena doesn't know, are in between); `breakable` finds
    /// it by its object number; a shot's ray (`ray_breakable`) meets it as that breakable and the
    /// crosshair's (`ray_object`) as that object; and what it leaves behind (its wreck, a smaller box)
    /// blocks only once it is broken, and is no breakable's hit. A turret in a level's arena
    /// (`duplicate`) keeps what was already there.
    #[test]
    fn a_placed_turret_stands_as_a_levels_does() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        let base = boxed(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5));
        let wreck = boxed(Vec3::new(-0.3, 0.0, -0.3), Vec3::new(0.3, 0.4, 0.3));
        let a = Arena::flat(0.0).with_turret(&base, &[wreck], Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)), 7, 3);
        assert_eq!((a.broken.len(), a.dead.len(), a.gone.len()), (4, 4, 4));
        assert_eq!(a.breakable(7), Some(3));
        assert!(a.has_objects() && !Arena::flat(0.0).has_objects());
        // (the flag is the arena's own, kept by a copy; a turret whose model has no collision adds no
        // object's triangle, so it sets none, and a triangle that belongs to no object, the scenery's,
        // sets none either; `mark_objects` finds the level arena's)
        assert!(a.duplicate().has_objects());
        assert!(!Arena::flat(0.0).with_turret(&[], &[], Mat4::IDENTITY, 9, 0).has_objects());
        let mut plain = arena_with(&box_tris(Vec3::splat(-0.5), Vec3::splat(0.5)), false);
        plain.mark_objects();
        assert!(!plain.has_objects());
        plain.tris[0].object = Some(3);
        plain.mark_objects();
        assert!(plain.has_objects());
        // along x at 1 m up from 8 m: the standing turret's side, 0.5 m either side of its middle
        let from = Vec3::new(8.0, 1.0, 0.0);
        let (t, hit) = a.ray_breakable(from, Vec3::X, 5.0).expect("it is met");
        assert!((t - 1.5).abs() < 1e-3 && hit == Some(3), "{t} {hit:?}");
        assert_eq!(a.ray_object(from, Vec3::X, 5.0).map(|h| h.1), Some(Some(7)));
        // broken: the base stops blocking and the wreck (0.3 m either side, 0.4 m high) starts, which
        // is no breakable's: a ray over it passes, one along it meets it
        a.set_broken(3, true);
        assert!(a.ray_breakable(from, Vec3::X, 5.0).is_none());
        let (t, hit) = a.ray_breakable(Vec3::new(8.0, 0.2, 0.0), Vec3::X, 5.0).expect("the wreck is met");
        assert!((t - 1.7).abs() < 1e-3 && hit.is_none(), "{t} {hit:?}");
        // a copy (another turret put down) keeps the flags as they are, and its number's too
        let b = a.duplicate().with_turret(&base, &[], Mat4::from_translation(Vec3::new(-10.0, 0.0, 0.0)), 8, 5);
        assert!(b.is_broken(3) && !b.is_broken(5));
        assert_eq!((b.breakable(7), b.breakable(8), b.broken.len()), (Some(3), Some(5), 6));
    }

    /// #662: a hummer the map editor puts down (`place_vehicle`: `with_turret` with no wreck, then
    /// `with_blocker`) has its blocker as a level's has it: a wall the characters meet that the shots
    /// pass (a 3 m box round the 2 m one), of the same object and breakable, so moving the object moves
    /// both and taking it out takes both. An archetype without a blocker adds no body.
    #[test]
    fn a_placed_vehicle_has_its_blocker() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        let solid = boxed(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
        let blocker = boxed(Vec3::new(-1.5, 0.0, -1.5), Vec3::new(1.5, 3.0, 1.5));
        let at = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        let a = Arena::flat(0.0).with_turret(&solid, &[], at, 7, 2).with_blocker(&blocker, at, 7, Some(2));
        assert_eq!((a.breakable(7), a.next_object), (Some(2), 8));
        assert!(a.tris.iter().filter(|t| t.blocker).all(|t| t.object == Some(7) && t.piece == Some((2, false)) && !t.hinter));
        assert_eq!(a.tris.iter().filter(|t| t.blocker).count(), blocker.len());
        // (a shot meets the collision's face at x = 9, not the blocker's at 8.5; a body is held 0.4 m short of the blocker)
        let hit = a.ray_shot(Vec3::new(5.0, 1.0, 0.0), Vec3::X, 10.0, None).expect("the collision is met");
        assert!((hit.t - 4.0).abs() < 1e-3 && hit.breakable == Some(2), "{}", hit.t);
        let held = go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1));
        assert!((held.x - 8.1).abs() < 0.01, "{held:?}");
        // (moved 10 m along x, the blocker with it; taken out, both gone)
        assert_eq!(a.movable(7, at), Ok(()));
        assert!(a.move_object(7, Mat4::from_translation(Vec3::new(20.0, 0.0, 0.0))));
        assert!(go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1)).distance(Vec2::new(10.0, 0.1)) < 1e-4);
        assert!((go(&a, Vec2::new(15.0, 0.1), Vec2::new(20.0, 0.1)).x - 18.1).abs() < 0.01);
        assert!(a.take_out(7));
        assert!(go(&a, Vec2::new(15.0, 0.1), Vec2::new(20.0, 0.1)).distance(Vec2::new(20.0, 0.1)) < 1e-4);
        // (no blocker: no body more than the collision's)
        let plain = Arena::flat(0.0).with_turret(&solid, &[], at, 7, 2);
        assert_eq!(plain.with_blocker(&[], at, 7, Some(2)).spans.len(), 1);
    }

    /// #983: a look at one placed object (`ray_of`) meets its wall in a cell of the grid the look only cuts the corner of,
    /// where the other rays' walk, a look into the grid each metre, goes by it; it gives the side of the wall that faces
    /// back along it, and leaves out other objects before it and, for a thing, a blocker.
    #[test]
    fn a_look_at_one_object_meets_its_walls() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        // (in the cell from 2 to 4 m along both ways; the look goes from the one beside it to the next, past its corner)
        let wall = boxed(Vec3::new(3.88, 0.0, 2.1), Vec3::new(3.92, 2.0, 3.9));
        let (a, other) = Arena::flat(0.0).with_piece(&boxed(Vec3::new(3.6, 0.0, 1.0), Vec3::new(3.65, 2.0, 3.0)), Mat4::IDENTITY);
        let (a, object) = a.with_piece(&wall, Mat4::IDENTITY);
        let a = a.with_blocker(&boxed(Vec3::new(3.7, 0.0, 1.0), Vec3::new(3.75, 2.0, 3.0)), Mat4::IDENTITY, object, None);
        let (from, to) = (Vec3::new(3.5, 1.0, 1.95), Vec3::new(4.1, 1.0, 2.55));
        let look = |object, body| a.ray_of(from, (to - from).normalize(), from.distance(to), object, body);
        let near = |hit: Option<(f32, Vec3)>, x: f32| hit.is_some_and(|(t, n)| (t - (x - 3.5) * 2f32.sqrt()).abs() < 1e-3 && n.distance(Vec3::NEG_X) < 1e-3);
        assert!(near(look(object, Body::Thing), 3.88), "{:?}", look(object, Body::Thing));
        assert!(near(look(object, Body::Player), 3.7) && near(look(other, Body::Thing), 3.6));
    }

    /// #538's review: a placed turret's use check (`Usable::sees`) casts `ray_past_object` from its
    /// use point, which is inside the turret's own collision. That collision is passed; everything
    /// else `ray` meets is kept: a level's blocker (which a shot's ray, `ray_shot`, leaves out and a
    /// console's use check, `ray`, stops at), and another placed object's triangles. Where none of the
    /// object's triangles lie on the ray it is `ray`.
    #[test]
    fn a_use_check_passes_the_placed_turret_and_stops_at_a_blocker() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        // the turret (object 7) at x = 10, a level blocker's wall 9.9 m further, and another object
        // (8) behind the wall
        let mut a = Arena::flat(0.0).with_turret(&boxed(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), &[],
                                                  Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)), 7, 0);
        let first = a.tris.len();
        for t in box_tris(Vec3::new(19.9, 0.0, -3.0), Vec3::new(20.1, 4.0, 3.0)) {
            a.add(t, false, None, 0);
        }
        a.new_body(first);
        for t in &mut a.tris[first..] {
            t.blocker = true;
        }
        let a = a.with_turret(&boxed(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), &[], Mat4::from_translation(Vec3::new(30.0, 0.0, 0.0)), 8, 1);
        let from = Vec3::new(10.0, 1.0, 0.0);
        let at = |t: Option<f32>| t.expect("it meets something");
        // `ray` meets the turret's own wall first; past object 7 it meets the blocker's near face
        assert!((at(a.ray(from, Vec3::X, 40.0)) - 0.5).abs() < 1e-3);
        assert!((at(a.ray_past_object(from, Vec3::X, 40.0, 7)) - 9.9).abs() < 1e-3);
        // and with the blocker too far to be met the line is clear (the check's `is_none`)
        assert!(a.ray_past_object(from, Vec3::X, 9.0, 7).is_none());
        // another object's triangles are kept: skipping object 8 leaves the turret's wall in the way
        assert!((at(a.ray_past_object(from, Vec3::X, 40.0, 8)) - 0.5).abs() < 1e-3);
        // a ray from outside, along no triangle of the object's: `ray`'s answer
        let out = Vec3::new(12.0, 1.0, 0.0);
        assert_eq!(a.ray_past_object(out, Vec3::X, 40.0, 7), a.ray(out, Vec3::X, 40.0));
        assert_eq!(a.ray_past_object(out, Vec3::X, 40.0, 99), a.ray(out, Vec3::X, 40.0));
        // from inside, away from the blocker and the other object: nothing is in the way
        assert!(a.ray_past_object(from, Vec3::NEG_X, 8.0, 7).is_none());
    }

    /// #630: the centre ray's object lookup passes the ridden hummer's objects and names the next thing it meets.
    #[test]
    fn the_centre_ray_can_pass_a_placed_object() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        let at = |x: f32, object: u32, n: usize, a: Arena| a.with_turret(&boxed(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), &[],
                                                                        Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), object, n);
        let a = at(10.0, 8, 1, at(5.0, 7, 0, Arena::flat(0.0)));
        let from = Vec3::new(0.0, 1.0, 0.0);
        let first = |o: &[u32]| a.ray_object_past(from, Vec3::X, 40.0, o).map(|(t, o)| ((t * 2.0).round() / 2.0, o));
        assert_eq!(first(&[]), Some((4.5, Some(7))));
        assert_eq!(first(&[7]), Some((9.5, Some(8))));
        assert_eq!(first(&[7, 8]), None);
        assert_eq!(a.ray_object_past(from, Vec3::X, 40.0, &[]), a.ray_object(from, Vec3::X, 40.0));
    }

    /// #614: a use line from the foot of a turret's stand starts inside the stand's collision and the
    /// turret's own (two objects), and passes both; a third object's triangles still stop it.
    #[test]
    fn a_use_check_can_pass_two_placed_objects() {
        let boxed = |lo: Vec3, hi: Vec3| -> Vec<([Vec3; 3], u8)> { box_tris(lo, hi).into_iter().map(|t| (t, 0)).collect() };
        let at = |x: f32, object: u32, n: usize, a: Arena| a.with_turret(&boxed(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), &[],
                                                                        Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), object, n);
        let a = at(10.0, 9, 2, at(5.0, 8, 1, at(0.0, 7, 0, Arena::flat(0.0))));
        let from = Vec3::new(0.0, 1.0, 0.0);
        // past 7 alone: the box at 5 is met; past 7 and 8 alone: the one at 10; past all three: nothing
        assert!((a.ray_past_object(from, Vec3::X, 40.0, 7).unwrap() - 4.5).abs() < 1e-3);
        assert!((a.ray_past_objects(from, Vec3::X, 40.0, &[7, 8]).unwrap() - 9.5).abs() < 1e-3);
        assert!(a.ray_past_objects(from, Vec3::X, 40.0, &[7, 8, 9]).is_none());
        assert_eq!(a.ray_past_objects(from, Vec3::X, 40.0, &[]), a.ray(from, Vec3::X, 40.0));
    }

    /// #298: a level blocker (a twinned box, as the blockers round the levels' objects come) and a
    /// hinter meet a character's body and nothing else (Ipion's pair table at 0x3c01e8 pairs
    /// PID_BLOCKER and PID_HINTER with PID_CHARACTER_PHANTOM alone): its top is a character's floor
    /// and not a thing's, which comes down on the ground under it; its walls push a character's
    /// spawn out and leave a grenade or a bone where it is; a shot's, a missile's or a decal's ray
    /// goes through it to what's behind (`ray_normal`, `ray_material`, `ray_breakable`), where the
    /// characters' probes and the sight lines (`ray`) still stop at it. A plain object's box (no
    /// blocker) holds both.
    #[test]
    fn a_blocker_meets_characters_alone() {
        for (blocker, hinter) in [(true, false), (true, true), (false, false)] {
            let mut a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
            // (a wall behind it, an object's, at x 4)
            let first = a.tris.len();
            for t in box_tris(Vec3::new(4.0, 0.0, -2.0), Vec3::new(4.5, 3.0, 2.0)) {
                a.add(t, false, None, 0);
                a.add([t[0], t[2], t[1]], false, None, 0);
            }
            a.new_body(first);
            for t in a.tris.iter_mut().filter(|t| t.body == 0) {
                t.blocker = blocker;
                t.hinter = hinter;
            }
            let kind = format!("blocker {blocker}, hinter {hinter}");
            assert_eq!(a.floor_below(0.3, 0.2, 2.5, Body::Character).map(|f| f.0), Some(2.0), "{kind}");
            assert_eq!(a.floor_below(0.3, 0.2, 2.5, Body::Thing).map(|f| f.0), Some(if blocker { 0.0 } else { 2.0 }), "{kind}");
            assert_eq!(a.floor_at(0.3, 0.2, 2.5, Mover::Ai).map(|f| f.0), Some(2.0), "{kind}");
            // (#341: the player's floor leaves a hinter's top out, a blocker's stays)
            let player = if hinter { 0.0 } else { 2.0 };
            assert_eq!(a.floor_at(0.3, 0.2, 2.5, Mover::Player).map(|f| f.0), Some(player), "{kind}");
            assert_eq!(a.floor_below(0.3, 0.2, 2.5, Body::Player).map(|f| f.0), Some(player), "{kind}");
            let beside = Vec2::new(-1.05, 0.0);
            let out = a.push_out(beside, 0.1, 0.5, 0.7, 0.0, Body::Character);
            assert!((out.x - -1.1).abs() < 1e-3, "{kind}: {out:?}");
            let thing = a.push_out(beside, 0.1, 0.5, 0.7, 0.0, Body::Thing);
            assert_eq!(thing == beside, blocker, "{kind}: {thing:?}");
            // (from x -3 along +x at 1 m: the box's face at -1, the wall's at 4)
            let (from, dir) = (Vec3::new(-3.0, 1.0, 0.3), Vec3::X);
            assert!(a.ray(from, dir, 20.0).is_some_and(|t| (t - 2.0).abs() < 1e-3), "{kind}");
            let want = if blocker { 7.0 } else { 2.0 };
            assert!(a.ray_normal(from, dir, 20.0).is_some_and(|(t, n)| (t - want).abs() < 1e-3 && n.x < -0.99), "{kind}");
            assert!(a.ray_material(from, dir, 20.0).is_some_and(|(t, _)| (t - want).abs() < 1e-3), "{kind}");
            assert!(a.ray_breakable(from, dir, 20.0).is_some_and(|(t, b)| (t - want).abs() < 1e-3 && b.is_none()), "{kind}");
            // (a character's sweep, as #292 left it: the blocker holds both, a hinter the AI alone)
            let held = |who| a.move_body(Vec2::new(-3.0, 0.3), Vec2::new(0.0, 0.3), 0.4, 0.0, 1.9, 0.5, None, who).x < -1.3;
            assert!(held(Mover::Ai), "{kind}");
            assert_eq!(held(Mover::Player), !hinter, "{kind}");
        }
    }

    /// #259 with #298: the faces a ragdoll's bodies meet (`faces_near`): a corpse's (`Body::Thing`)
    /// leaves a blocker's and a hinter's out, so its pieces pass through them, a character's
    /// (`Body::Character`: the demo's old knock-down ragdoll, which stood up where it lay, was one) keeps
    /// them; an object's box (no blocker) is met by both.
    #[test]
    fn ragdoll_faces_leave_blockers_to_characters() {
        for (blocker, hinter) in [(true, false), (true, true), (false, false)] {
            let mut a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
            for t in a.tris.iter_mut() {
                t.blocker = blocker;
                t.hinter = hinter;
            }
            // (a ragdoll's box round the box's -x wall)
            let (lo, hi) = (Vec3::new(-1.5, 0.5, -0.5), Vec3::new(-0.5, 1.5, 0.5));
            let wall = |body: Body| a.faces_near(lo, hi, body).iter().filter(|f| f.v.iter().all(|v| (v.x + 1.0).abs() < 1e-4)).count();
            let kind = format!("blocker {blocker}, hinter {hinter}");
            assert!(wall(Body::Character) > 0, "{kind}");
            assert_eq!(wall(Body::Thing) > 0, !blocker, "{kind}");
            // (the flat ground under the box is everyone's)
            assert!(a.faces_near(lo - Vec3::Y, hi, Body::Thing).iter().any(|f| f.n.y > 0.99 && f.v[0].y == 0.0), "{kind}");
        }
    }

    /// A rock under the step (0.5 m over the feet here) isn't a wall: the floor's to step up onto
    /// it. The underside of an overhang is a wall to a body under it: one wound down 57 degrees
    /// from flat (its normal's y between cos 130 and cos 65: steep, tested at the feet) stops a
    /// body walking at it where it reaches the body's height, 0.6 m out from its foot; so does one
    /// leaning 15 degrees out past upright, and a flat one (a ceiling) 1.2 m up.
    #[test]
    fn low_rocks_and_overhangs() {
        let a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.3, 1.0)), true);
        assert!(go(&a, Vec2::new(-3.0, 0.0), Vec2::new(0.0, 0.0)).distance(Vec2::ZERO) < 1e-4);
        // (from x 0 at 1 m up to x -1 at 2.52 m up, over the whole of z -2..2)
        let (p, q, r, s) = (Vec3::new(0.0, 1.0, -2.0), Vec3::new(-1.0, 2.518, -2.0), Vec3::new(-1.0, 2.518, 2.0), Vec3::new(0.0, 1.0, 2.0));
        let b = arena_with(&[[p, r, q], [p, s, r]], false);
        let n = b.tris[0].front;
        assert!(n.y < -FLOOR_NORMAL && n.y > CEILING_NORMAL && n.x < 0.0 && !b.tris[0].floor_back, "{n:?}");
        let stop = go(&b, Vec2::new(-3.0, 0.0), Vec2::new(0.5, 0.0)).x;
        assert!((stop - (-0.9 / 1.518 - 0.4)).abs() < 0.01, "{stop}");
        // (from x 0 at the ground to x -0.8 at 3 m up: 15 degrees past upright)
        let lean = 15f32.to_radians().tan() * 3.0;
        let (p, q, r, s) = (Vec3::new(0.0, 0.0, -2.0), Vec3::new(-lean, 3.0, -2.0), Vec3::new(-lean, 3.0, 2.0), Vec3::new(0.0, 0.0, 2.0));
        let c = arena_with(&[[p, r, q], [p, s, r]], false);
        let n = c.tris[0].front;
        assert!(n.y < 0.0 && n.y > CEILING_NORMAL && n.x < 0.0, "{n:?}");
        let stop = go(&c, Vec2::new(-3.0, 0.0), Vec2::new(0.5, 0.0)).x;
        assert!((stop - (-lean * 1.9 / 3.0 - 0.4)).abs() < 0.01, "{stop}");
        // (a flat underside alone, facing down, x 0..2 at 1.2 m)
        let (p, q, r, s) = (Vec3::new(0.0, 1.2, -2.0), Vec3::new(2.0, 1.2, -2.0), Vec3::new(2.0, 1.2, 2.0), Vec3::new(0.0, 1.2, 2.0));
        let ceiling = arena_with(&[[p, q, r], [p, r, s]], false);
        assert!(ceiling.tris.iter().all(|t| t.front.y < -0.99));
        assert!((go(&ceiling, Vec2::new(-3.0, 0.0), Vec2::new(1.0, 0.0)).x - -0.4).abs() < 0.01);
    }

    /// #919: `no_deeper`, a step of a body that is in a wall. Under a wall leaning out over it by 15
    /// degrees (from x 0 at the ground to x -0.8 at 3 m up, facing west), its head 0.09 m from it at
    /// x -0.6: a step up to the west leads out of it, though `clear` finds the wall in its way there
    /// still; one to the east, or straight up under it, takes it deeper, as a step into it from clear
    /// of it does, and one into another wall or under an edge that was over its head.
    #[test]
    fn a_step_up_out_of_a_wall_goes_no_deeper() {
        let lean = 15f32.to_radians().tan() * 3.0;
        let (p, q, r, s) = (Vec3::new(0.0, 0.0, -2.0), Vec3::new(-lean, 3.0, -2.0), Vec3::new(-lean, 3.0, 2.0), Vec3::new(0.0, 0.0, 2.0));
        let wall = vec![[p, r, q], [p, s, r]];
        let asked = |a: &Arena, from: (f32, f32), to: (f32, f32)| {
            let at = |(x, y): (f32, f32)| Vec3::new(x, y, 0.0);
            (a.clear(Vec2::new(to.0, 0.0), 0.4, to.1, to.1 + 1.9, 0.5, Mover::Player), a.no_deeper(at(from), at(to), 0.4, 1.9, 0.5, Mover::Player))
        };
        let a = arena_with(&wall, false);
        assert_eq!(asked(&a, (-0.6, 0.0), (-0.72, 0.02)), (false, true), "out of it");
        assert_eq!(asked(&a, (-0.6, 0.0), (-0.55, 0.02)), (false, false), "further in");
        assert_eq!(asked(&a, (-0.6, 0.0), (-0.6, 0.1)), (false, false), "straight up, the wall leaning over it");
        assert_eq!(asked(&a, (-1.2, 0.0), (-0.8, 0.1)), (false, false), "into it from clear of it");
        assert_eq!(asked(&a, (-0.6, 0.0), (-1.0, 0.1)), (true, true), "clear of it");
        // (its middle under the wall at both, whose section at its heights is x -0.51..-0.13: no distance from it at
        // either, so any step passes, this one further in; `no_deeper`'s doc says why that doesn't come up)
        assert_eq!(asked(&a, (-0.3, 0.0), (-0.2, 0.02)), (false, true), "its middle under the wall at both");
        // (a second wall to the west, its face at x -1.0)
        let mut two = wall.clone();
        two.extend(box_tris(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(-1.0, 3.0, 2.0)));
        assert_eq!(asked(&arena_with(&two, false), (-0.6, 0.0), (-0.72, 0.02)), (false, false), "out of one into another");
        // (a beam 1.95 m up, 0.05 m over its head where it stood)
        let beam = arena_with(&box_tris(Vec3::new(-0.3, 1.95, -2.0), Vec3::new(0.3, 2.5, 2.0)), false);
        assert_eq!(asked(&beam, (-0.5, 0.0), (-0.55, 0.0)), (true, true), "under the beam's height");
        assert_eq!(asked(&beam, (-0.5, 0.0), (-0.55, 0.1)), (false, false), "up beside it, away from it or not");
    }

    /// #986: `rises_into`, a step up that brings a wall within a body's whole radius, nearer than it was before the step: a
    /// face whose foot is 2.0 m up, just over the head (1.9 m) of a body standing at feet 0, 0.36 m off its middle, where
    /// `clear` lets a body in it by the CLIMB_SLACK. Not one farther than the radius, not one there as near before as after
    /// (a wall beside the way) and not one the step leaves.
    #[test]
    fn a_step_up_under_a_face_brings_it_within_the_radius() {
        let face = |x: f32| arena_with(&box_tris(Vec3::new(x, 2.0, -1.0), Vec3::new(x + 1.0, 3.0, 1.0)), false);
        let rises = |a: &Arena, from: f32| a.rises_into((Vec2::new(from, 0.0), 0.0), (Vec2::ZERO, 0.2), 0.4, 1.9, 0.5, Mover::Ai);
        let near = face(0.36);
        assert!(near.clear(Vec2::ZERO, 0.4, 0.2, 2.1, 0.5, Mover::Ai), "clear lets it, within CLIMB_SLACK");
        assert!(rises(&near, -0.2), "the raised head meets the face's foot, 0.36 m off");
        assert!(rises(&near, 0.0), "stepping up where it stands, under nothing before");
        assert!(!rises(&face(0.41), -0.2), "farther than the radius");
        let beside = arena_with(&box_tris(Vec3::new(0.36, 0.0, -1.0), Vec3::new(1.36, 3.0, 1.0)), false);
        assert!(!rises(&beside, 0.0), "as near before the step as after it");
        assert!(!rises(&beside, 0.02), "walking away from a wall it was nearer to");
    }

    /// A twinned slope rising along x over z -2..2 from x 0 at the ground, in parts: each part's
    /// end x and its angle (degrees). With the height of the ground at x.
    fn slope(parts: &[(f32, f32)]) -> (Arena, impl Fn(f32) -> f32) {
        let mut tris = vec![];
        let (mut x0, mut y0) = (0.0, 0.0);
        let mut heights = vec![];
        for &(x1, deg) in parts {
            let y1 = y0 + (x1 - x0) * deg.to_radians().tan();
            let (p, q) = (Vec3::new(x0, y0, -2.0), Vec3::new(x1, y1, -2.0));
            let z = Vec3::Z * 4.0;
            tris.extend([[p, q + z, q], [p, p + z, q + z]]);
            heights.push((x0, y0, x1, y1));
            (x0, y0) = (x1, y1);
        }
        let height = move |x: f32| heights.iter().find(|h| x <= h.2).or(heights.last()).map_or(0.0, |h| h.1 + (x - h.0) * (h.3 - h.1) / (h.2 - h.0));
        (arena_with(&tris, true), height)
    }

    /// A body walked up `a` from x `from` in 0.15 m moves, its feet on the slope at each start:
    /// where it ends after `moves`.
    fn walk_up(a: &Arena, height: &dyn Fn(f32) -> f32, from: f32, moves: usize) -> f32 {
        let mut x = from;
        for _ in 0..moves {
            let feet = height(x);
            x = a.move_body(Vec2::new(x, 0.0), Vec2::new(x + 0.15, 0.0), 0.4, feet, feet + 1.9, 0.5, None, Mover::Ai).x;
        }
        x
    }

    /// A body standing on a 55-degree slope (twinned, as the terrain comes) walks on up it: the
    /// twin facing down into the ground has the feet on its plane, and isn't met (PLANE_MARGIN).
    /// Nor where the slope eases ahead, 60 degrees to 53 or 55 to 52 to 45 (#285's review: held at
    /// the junction less its radius when such a twin was tested at the feet, as the game's split
    /// has it): the twins facing into the ground are the backs of floors stood on
    /// (`Tri::floor_back`), tested at the body's middle, which is over their plane.
    #[test]
    fn up_a_twinned_slope() {
        let (a, height) = slope(&[(3.0, 55.0)]);
        let feet = height(0.5);
        let to = a.move_body(Vec2::new(0.5, 0.0), Vec2::new(0.8, 0.0), 0.4, feet, feet + 1.9, 0.5, None, Mover::Ai);
        assert!(to.distance(Vec2::new(0.8, 0.0)) < 1e-4, "{to:?}");
        let (eases, height) = slope(&[(1.0, 60.0), (3.0, 53.0)]);
        let feet = height(0.8);
        assert!(eases.tris.iter().any(|t| t.front.y < -0.6 && (Vec3::new(0.8, feet, 0.0) - t.v[0]).dot(t.front) > PLANE_MARGIN));
        let to = eases.move_body(Vec2::new(0.8, 0.0), Vec2::new(1.0, 0.0), 0.4, feet, feet + 1.9, 0.5, None, Mover::Ai);
        assert!(to.distance(Vec2::new(1.0, 0.0)) < 1e-4, "{to:?}");
        let up = walk_up(&eases, &height, 0.3, 10);
        assert!((up - 1.8).abs() < 1e-3, "{up}");
        let (flank, height) = slope(&[(1.0, 55.0), (2.0, 52.0), (4.0, 45.0)]);
        let up = walk_up(&flank, &height, 0.3, 20);
        assert!((up - 3.3).abs() < 1e-3, "{up}");
    }

    /// The response (FUN_00150f90 / FUN_00168950 / FUN_00151170): the part into a wall is taken
    /// out, the rest kept; pressed into a corner, nothing's left.
    #[test]
    fn slide_off_walls() {
        let m = slide_off(Vec2::new(1.0, 1.0), &[Vec2::new(-1.0, 0.0)]);
        assert!(m.distance(Vec2::new(0.0, 1.0)) < 1e-6);
        assert_eq!(slide_off(Vec2::new(1.0, 1.0), &[Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)]), Vec2::ZERO);
        assert!(slide_off(Vec2::new(-1.0, 1.0), &[Vec2::new(-1.0, 0.0)]).distance(Vec2::new(-1.0, 1.0)) < 1e-6);
    }

    /// #287: the multi-hit ray (`ray_shot_all`) meets a closed box twice, where it goes in and
    /// where it comes out, twinned or not (a twin pair is one crossing), each with its normal
    /// turned back along the ray; along the diagonal two of a face's triangles share it meets the
    /// face once; started inside the box, once; the flat floor's ground, met from above, once.
    #[test]
    fn the_multi_hit_ray_meets_a_box_where_it_goes_in_and_comes_out() {
        for twinned in [false, true] {
            let a = arena_with(&box_tris(Vec3::new(4.0, 0.0, -1.0), Vec3::new(6.0, 2.0, 1.0)), twinned);
            // (box_tris splits each face from its first corner to its third: at y 1, z 0 the ray
            // runs through the diagonal of the faces at x 4 and x 6)
            for start in [Vec3::new(0.0, 1.0, 0.3), Vec3::new(0.0, 1.0, 0.0)] {
                let hits = a.ray_shot_all(start, Vec3::X, 20.0);
                let ts: Vec<f32> = hits.iter().map(|h| h.t).collect();
                assert_eq!(hits.len(), 2, "{ts:?} from {start} ({twinned})");
                assert!((ts[0] - 4.0).abs() < 1e-4 && (ts[1] - 6.0).abs() < 1e-4, "{ts:?} ({twinned})");
                assert!(hits.iter().all(|h| h.normal.dot(Vec3::X) < -0.99 && h.body == 0 && !h.terrain), "{twinned}");
            }
            let inside = a.ray_shot_all(Vec3::new(5.0, 1.0, 0.3), Vec3::X, 20.0);
            assert_eq!(inside.len(), 1, "{twinned}");
            assert!((inside[0].t - 1.0).abs() < 1e-4);
        }
        let ground = Arena::flat(0.0).ray_shot_all(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.6, -0.8, 0.0), 20.0);
        assert_eq!(ground.len(), 1);
        assert!(ground[0].terrain && (ground[0].t - 2.5).abs() < 1e-4);
    }

    /// The parts of a model of m09_b's AA gun's shape (#483): the root, a mount on a hinge on the
    /// root, a gun on a transform joint and a body on a fixed one, both on the mount, and a door
    /// leaf sliding on the root.
    fn aa_gun_parts() -> WeaponModel {
        use crate::bf::weapon::{PartJoint, WeaponPart, FIXED_JOINT, HINGE_JOINT, SLIDING_JOINT, TRANSFORM_JOINT};
        let on = |kind: u32, parent: u32| Some(PartJoint { kind, parent, parent_point: Vec3::ZERO, child_point: Vec3::ZERO, orientation: bevy::math::Quat::IDENTITY,
                                                           axis: Vec3::Y, limits: (f32::MIN, f32::MAX) });
        let part = |name: u32, joint: Option<PartJoint>, slide: bool| WeaponPart {
            name, physics: None, geosets: vec![], offset: Vec3::ZERO, rotation: bevy::math::Quat::IDENTITY, spin_axis: None,
            slide_axis: slide.then_some(Vec3::X), joint, sphere: None,
        };
        WeaponModel {
            parts: vec![
                part(h("root"), None, false),
                part(1, on(HINGE_JOINT, h("root")), false),
                part(2, on(TRANSFORM_JOINT, 1), false),
                part(3, on(FIXED_JOINT, 1), false),
                part(4, on(SLIDING_JOINT, h("root")), true),
            ],
            hardpoints: HashMap::new(),
        }
    }

    /// A door's leaves are the parts on the root that slide or that a clip moves; a part further
    /// down the tree keeps blocking where it rests, moved by a clip or not, and a model of parts
    /// on the root alone (every door and gate in the data) flags the same parts it always did.
    #[test]
    fn only_the_parts_on_the_root_are_door_leaves() {
        use crate::level_scene::{AnimKeys, Animated};
        let m = aa_gun_parts();
        let moves = |name: u32| {
            let joint = m.parts.iter().find(|p| p.name == name).and_then(|p| p.joint).unwrap();
            (name, Animated { joint, keys: AnimKeys::Xform(vec![]), clip: 7 })
        };
        // (the AA gun's anim-trigger plays the gun's clip, and the mount has a clip nobody plays)
        let moving: HashMap<u32, Animated> = [moves(1), moves(2)].into_iter().collect();
        assert_eq!(leaf_parts(&m, &moving), vec![false, true, false, false, true]);
        // (nothing moves: only the sliding part is a leaf)
        assert_eq!(leaf_parts(&m, &HashMap::new()), vec![false, false, false, false, true]);
        // (a model without its root part among its parts: the mount hangs from the model's
        // frame, and what hangs from the mount is still down the tree)
        let mut flat = aa_gun_parts();
        flat.parts.remove(0);
        assert_eq!(leaf_parts(&flat, &moving), vec![true, false, false, true]);
    }

    /// The flat floor at 0 with a 2 m box (-1..1, 0..2, -1..1, twinned) that is placed object 0,
    /// breakable 0 (`Tri::piece`), for the moving-object tests (#553).
    fn arena_with_object() -> Arena {
        let mut a = arena_with(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)), true);
        for t in &mut a.tris {
            t.object = Some(0);
            t.piece = Some((0, false));
        }
        a.has_objects = true;
        a.breakable_of.insert(0, 0);
        a.broken.push(AtomicBool::new(false));
        a.dead.push(AtomicBool::new(false));
        a.gone.push(AtomicBool::new(false));
        a
    }

    /// #553: a placed object made movable and not moved is met as before (its copies are its
    /// triangles as they were); moved 10 m along x it's met where it is and not where it was: a
    /// body's sweep stops at its new side and passes its old place, its top is a floor there and
    /// not here, a point in it is inside it, a ray down meets it (the crosshair's object, a
    /// shot's breakable and body), the camera's hull and a ragdoll's box meet its faces. Broken,
    /// its copies stop blocking as its own triangles do. Moved back, its copies are its own
    /// triangles again.
    #[test]
    fn a_moved_object_is_met_where_it_is() {
        let a = arena_with_object();
        assert!(!a.has_moving());
        assert!(!a.move_object(0, Mat4::IDENTITY), "not movable yet");
        assert_eq!(a.movable(5, Mat4::IDENTITY), Err(Unmovable::NoCollision), "no such object");
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        assert_eq!(a.breakable_place(0), Some(Mat4::IDENTITY));
        assert!(a.has_moving());
        // (not moved: met as the rock is, `a_rock_holds_a_body_out`)
        let m = go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1));
        assert!((m.x - -1.4).abs() < 0.01, "{m:?}");
        assert_eq!(a.inside(Vec3::new(0.2, 0.7, 0.1)), Some(0));
        assert!(a.floor_at(0.0, 0.0, 3.0, Mover::Ai).is_some_and(|f| (f.0 - 2.0).abs() < 1e-4));
        let there = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        assert!(a.move_object(0, there));
        assert_eq!(a.moving_place(0), Some(there));
        assert_eq!(a.breakable_place(0), Some(there));
        assert_eq!(a.breakable_place(1), None);
        // (the old place is open, the new one holds)
        let old = go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1));
        assert!(old.distance(Vec2::new(0.0, 0.1)) < 1e-4, "{old:?}");
        let new = go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1));
        assert!((new.x - 8.6).abs() < 0.01 && (new.y - 0.1).abs() < 1e-4, "{new:?}");
        assert!(a.clear(Vec2::new(0.0, 0.0), 0.4, 0.0, 1.9, 0.5, Mover::Ai));
        assert!(!a.clear(Vec2::new(8.7, 0.0), 0.4, 0.0, 1.9, 0.5, Mover::Ai));
        assert!(a.floor_at(10.0, 0.0, 3.0, Mover::Ai).is_some_and(|f| (f.0 - 2.0).abs() < 1e-4));
        assert!(a.floor_at(0.0, 0.0, 3.0, Mover::Ai).is_some_and(|f| f.0.abs() < 1e-4));
        assert_eq!(a.inside(Vec3::new(10.2, 0.7, 0.1)), Some(0));
        assert_eq!(a.inside(Vec3::new(0.2, 0.7, 0.1)), None);
        // (a body left in it where it came is taken out of it, `escape`)
        let out = a.escape(Vec2::new(10.6, 0.1), 0, 0.4, 0.0, 0.0, 1.9, Mover::Ai);
        assert!(out.at.x > 11.39, "{:?}", out.at);
        // (rays: the crosshair's, a shot's)
        let down = Vec3::NEG_Y;
        assert_eq!(a.ray_object(Vec3::new(10.0, 5.0, 0.0), down, 10.0).map(|h| ((h.0 * 1e3).round(), h.1)), Some((3000.0, Some(0))));
        assert_eq!(a.ray_object(Vec3::new(0.0, 5.0, 0.0), down, 10.0).map(|h| ((h.0 * 1e3).round(), h.1)), Some((5000.0, None)));
        assert_eq!(a.ray_breakable(Vec3::new(10.0, 5.0, 0.0), down, 10.0).and_then(|h| h.1), Some(0));
        let shot = a.ray_shot(Vec3::new(5.0, 1.0, 0.2), Vec3::X, 20.0, None).unwrap();
        assert!((shot.t - 4.0).abs() < 1e-4 && shot.body == 0 && shot.breakable == Some(0) && shot.normal.x < -0.99, "{shot:?}");
        assert_eq!(a.ray_shot_all(Vec3::new(5.0, 1.0, 0.2), Vec3::X, 20.0).iter().filter(|h| h.body == 0).count(), 2);
        assert!(a.ray_shot_all(Vec3::new(-5.0, 1.0, 0.2), Vec3::X, 9.0).iter().all(|h| h.body != 0));
        // (the camera's hull, a ragdoll's box)
        let hull = |x: f32| [Vec3::new(x - 1.5, 0.5, -0.2), Vec3::new(x - 1.5, 1.5, 0.2), Vec3::new(x - 0.5, 1.0, 0.0)];
        assert!(!a.hull_triangles(&hull(10.0)).is_empty());
        assert!(a.hull_triangles(&hull(0.0)).is_empty());
        assert!(!a.faces_near(Vec3::new(8.5, 0.5, -0.5), Vec3::new(9.5, 1.5, 0.5), Body::Thing).is_empty());
        assert!(a.faces_near(Vec3::new(-1.5, 0.5, -0.5), Vec3::new(-0.5, 1.5, 0.5), Body::Thing).is_empty());
        // (broken: its copies stop blocking too)
        a.set_broken(0, true);
        assert!(go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1)).distance(Vec2::new(10.0, 0.1)) < 1e-4);
        assert_eq!(a.ray_object(Vec3::new(10.0, 5.0, 0.0), down, 10.0).and_then(|h| h.1), None);
        a.set_broken(0, false);
        // (back where it was: its own triangles again)
        assert!(a.move_object(0, Mat4::IDENTITY));
        let moving = a.moving.read().unwrap();
        assert!(moving[0].tris.iter().zip(&moving[0].base).all(|(t, b)| t.v == b.v && t.front == b.front && t.floor_back == b.floor_back));
    }

    /// #187: a placed object's top is no floor to itself (`floor_below_except`), made movable or
    /// not and wherever it's moved: under it is the flat floor. To anything else (no object left
    /// out, or another one) its top is the floor there, as `floor_below` finds it.
    #[test]
    fn an_object_is_no_floor_to_itself() {
        let a = arena_with_object();
        let floor = |a: &Arena, x: f32, own: &[u32]| a.floor_below_except(x, 0.1, 3.0, Body::Thing, own).map(|f| f.0);
        assert_eq!(floor(&a, 0.2, &[]), Some(2.0));
        assert_eq!(floor(&a, 0.2, &[1]), Some(2.0));
        assert_eq!(floor(&a, 0.2, &[0]), Some(0.0));
        assert_eq!(floor(&a, 0.2, &[1, 0]), Some(0.0));
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        assert_eq!(floor(&a, 0.2, &[]), Some(2.0));
        assert_eq!(floor(&a, 0.2, &[0]), Some(0.0));
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0))));
        assert_eq!(floor(&a, 10.2, &[]), Some(2.0));
        assert_eq!(floor(&a, 10.2, &[0]), Some(0.0));
        assert_eq!(floor(&a, 0.2, &[]), Some(0.0));
    }

    /// #622: a piece of scenery put in (`with_piece`) takes the next object number, past the level's
    /// (`next_object`), and a turret put in after it the one after (`place_turret`'s count); its
    /// top is a floor to everything but itself. Made movable where it was put and moved 10 m along x,
    /// it holds a body at its side there and not here. Taken out (`take_out`), it's met nowhere, and
    /// can't be made movable or taken out again. A piece with no collision sets no object flag.
    #[test]
    fn a_placed_piece_moves_and_goes() {
        let boxed: Vec<([Vec3; 3], u8)> = box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)).into_iter().map(|t| (t, 0)).collect();
        let mut level = Arena::flat(0.0);
        level.next_object = 40;
        let (a, object) = level.with_piece(&boxed, Mat4::IDENTITY);
        assert_eq!((object, a.next_object), (40, 41));
        assert!(a.has_objects() && !Arena::flat(0.0).with_piece(&[], Mat4::IDENTITY).0.has_objects());
        let t = a.duplicate();
        let turret = t.next_object;
        assert_eq!((turret, t.with_turret(&boxed, &[], Mat4::IDENTITY, turret, 0).next_object), (41, 42));
        let floor = |a: &Arena, x: f32, own: &[u32]| a.floor_below_except(x, 0.1, 3.0, Body::Thing, own).map(|f| f.0);
        assert_eq!((floor(&a, 0.2, &[]), floor(&a, 0.2, &[40])), (Some(2.0), Some(0.0)));
        // (moved: held at its new side, free at its old place)
        assert_eq!(a.movable(40, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(40, Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0))));
        assert!(go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).distance(Vec2::new(0.0, 0.1)) < 1e-4);
        assert!((go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1)).x - 8.6).abs() < 0.01);
        // (taken out: met nowhere, for good)
        assert!(a.take_out(40));
        assert!(go(&a, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1)).distance(Vec2::new(10.0, 0.1)) < 1e-4);
        assert!(go(&a, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).distance(Vec2::new(0.0, 0.1)) < 1e-4);
        assert_eq!((floor(&a, 10.2, &[]), floor(&a, 0.2, &[])), (Some(0.0), Some(0.0)));
        assert_eq!(a.ray_object(Vec3::new(10.0, 5.0, 0.0), Vec3::NEG_Y, 10.0).and_then(|h| h.1), None);
        assert_eq!(a.movable(40, Mat4::IDENTITY), Err(Unmovable::NoCollision));
        assert!(!a.take_out(40));
        // (one never moved is taken out from where it was put)
        let (b, object) = Arena::flat(0.0).with_piece(&boxed, Mat4::IDENTITY);
        assert!(!go(&b, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).abs_diff_eq(Vec2::new(0.0, 0.1), 1e-4));
        assert!(b.take_out(object));
        assert!(go(&b, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).distance(Vec2::new(0.0, 0.1)) < 1e-4);
    }

    /// #725: several pieces put in at once (`with_pieces`) are what they are put in one after the other: each solid
    /// where it stands, under the next number, and one without triangles leaves the arena and the numbers as they are.
    #[test]
    fn several_pieces_at_once_are_each_a_piece() {
        let wall: Vec<([Vec3; 3], u8)> = box_tris(Vec3::new(-0.5, 0.0, -2.0), Vec3::new(0.5, 3.0, 2.0)).into_iter().map(|t| (t, 7)).collect();
        let at = |z: f32| Mat4::from_translation(Vec3::new(0.0, 0.0, z));
        let mut level = Arena::flat(0.0);
        level.next_object = 40;
        let (a, objects) = level.with_pieces(&[(&wall, at(0.0)), (&[], at(10.0)), (&wall, at(20.0))]);
        assert_eq!((objects, a.objects()), (vec![Some(40), None, Some(41)], 42));
        let met = |a: &Arena, z: f32| a.ray_past_objects(Vec3::new(-5.0, 1.0, z), Vec3::X, 10.0, &[]);
        assert_eq!([0.0, 10.0, 20.0].map(|z| met(&a, z)), [Some(4.5), None, Some(4.5)]);
        // (each by its own number)
        assert_eq!(a.ray_past_objects(Vec3::new(-5.0, 1.0, 20.0), Vec3::X, 10.0, &[41]), None);
        assert!(a.take_out(40));
        assert_eq!([0.0, 20.0].map(|z| met(&a, z)), [None, Some(4.5)]);
        let (b, objects) = Arena::flat(0.0).with_pieces(&[]);
        assert_eq!((objects, b.objects()), (vec![], 0));
    }

    /// #725: a placed door that works (`with_door`) takes the next object number and two door flags past
    /// the level's (`Arena::doors`), so a level door's flag leaves it alone. Its frame always blocks. Its
    /// leaves block walkers and shots where they stand shut; opened (`set_door_open` of its first flag)
    /// the way through is free, for both; its second flag let go, the leaves block where they stand open.
    /// Moved, all of it goes along, open or shut as it is; taken out, none of it is met.
    #[test]
    fn a_placed_door_opens_and_shuts() {
        let boxed = |lo: [f32; 3], hi: [f32; 3]| -> Vec<([Vec3; 3], u8)> { box_tris(lo.into(), hi.into()).into_iter().map(|t| (t, 0)).collect() };
        // (a wall along z with a 4 m gap, a leaf that shuts it and stands 6 m further along when open)
        let mut still = boxed([-0.5, 0.0, 2.0], [0.5, 3.0, 5.0]);
        still.extend(boxed([-0.5, 0.0, -5.0], [0.5, 3.0, -2.0]));
        let tris = DoorTris { still, shut: boxed([-0.1, 0.0, -2.0], [0.1, 3.0, 2.0]), open: boxed([-0.1, 0.0, 6.0], [0.1, 3.0, 10.0]) };
        assert_eq!(tris.count(), 36);
        let mut level = Arena::flat(0.0);
        (level.next_object, level.doors) = (40, vec![AtomicBool::new(false)]);
        let (a, object, flags) = level.with_door(&tris, Mat4::IDENTITY);
        assert_eq!((object, a.next_object, flags, a.doors.len()), (40, 41, [1, 2], 3));
        let through = |a: &Arena, z: f32| go(a, Vec2::new(-5.0, z), Vec2::new(5.0, z)).x > 4.9;
        let shot = |a: &Arena, z: f32| a.ray_shot(Vec3::new(-5.0, 1.0, z), Vec3::X, 10.0, None).is_none();
        // (what a thing goes through on its way across the leaf: `ray_normal`, which #917 asks for a grenade's step)
        let step = |a: &Arena, z: f32| a.ray_normal(Vec3::new(-0.9, 1.0, z), Vec3::X, 1.7).map(|(t, n)| ((t * 1e3).round() / 1e3, n));
        let met = Some((0.8, Vec3::NEG_X));
        assert_eq!((step(&a, 0.1), step(&a, 8.0)), (met, None));
        assert!(!through(&a, 0.1) && !shot(&a, 0.1) && !through(&a, 3.5) && through(&a, 8.0) && shot(&a, 8.0));
        // (the faces a body meets say whose leaf they are, and the frame's none's)
        let doors = |z: f32| {
            let near = a.faces_near(Vec3::new(-0.6, 0.5, z), Vec3::new(0.6, 1.5, z + 0.2), Body::Thing);
            (!near.is_empty(), near.iter().filter_map(|f| f.door).collect::<HashSet<u32>>())
        };
        assert_eq!((doors(0.1), doors(3.5)), ((true, HashSet::from([flags[0] as u32])), (true, HashSet::new())));
        // (a level door's flag is another's)
        a.set_door_open(0, true);
        assert!(!through(&a, 0.1));
        a.set_door_open(flags[0], true);
        assert!(through(&a, 0.1) && shot(&a, 0.1) && !through(&a, 3.5) && through(&a, 8.0));
        assert_eq!((step(&a, 0.1), step(&a, 8.0)), (None, None));
        a.set_door_open(flags[1], false);
        assert!(!through(&a, 8.0) && !shot(&a, 8.0) && through(&a, 0.1));
        assert_eq!((step(&a, 0.1), step(&a, 8.0)), (None, met));
        // (moved 20 m along z, open; then shut there)
        assert_eq!(a.movable(object, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(object, Mat4::from_translation(Vec3::new(0.0, 0.0, 20.0))));
        assert!(through(&a, 3.5) && through(&a, 20.1) && !through(&a, 23.5) && !through(&a, 28.0));
        a.set_door_open(flags[1], true);
        a.set_door_open(flags[0], false);
        assert!(!through(&a, 20.1) && !shot(&a, 20.1) && through(&a, 28.0));
        // (a copy of the arena, as the next thing placed makes one, has its doors as they are)
        let b = a.duplicate();
        assert!(!through(&b, 20.1) && through(&b, 28.0));
        assert!(b.take_out(object));
        assert!([3.5, 8.0, 20.1, 23.5].iter().all(|&z| through(&b, z) && shot(&b, z)));
    }

    /// #725: doors that work put into the shared arena together (`place_doors`, on a slot of the test's own)
    /// leave it as one at a time does: every triangle, cell and body, the object numbers and the flags, on
    /// the flat floor with no arena yet and on one that has a wall and a door of a level's. One without
    /// collision takes a number and two flags like the rest. Each keeps its own leaves: one that opens lets
    /// through and blocks where its leaves stand open, and the others stay shut. With no door nothing is
    /// made, and the arena the slot had stays as it was for whoever holds it.
    #[test]
    fn doors_put_in_together_are_as_one_at_a_time() {
        let boxed = |lo: [f32; 3], hi: [f32; 3]| -> Vec<([Vec3; 3], u8)> { box_tris(lo.into(), hi.into()).into_iter().map(|t| (t, 3)).collect() };
        // (a post, a leaf that shuts the 4 m beside it and stands 5 m further along when open; and one with leaves alone)
        let gate = DoorTris { still: boxed([-0.5, 0.0, 2.0], [0.5, 3.0, 3.0]), shut: boxed([-0.1, 0.0, -2.0], [0.1, 3.0, 2.0]),
                              open: boxed([-0.1, 0.0, 3.0], [0.1, 3.0, 7.0]) };
        let bare = DoorTris { still: vec![], ..gate.clone() };
        let at = |z: f32| Mat4::from_translation(Vec3::new(0.0, 0.0, z));
        let doors = [(&gate, at(0.0)), (&bare, at(20.0)), (&DoorTris::default(), at(30.0)), (&gate, at(40.0) * Mat4::from_rotation_y(std::f32::consts::PI))];
        let level = || {
            let mut a = arena_with(&box_tris(Vec3::new(-0.5, 0.0, -30.0), Vec3::new(0.5, 3.0, -20.0)), false);
            (a.next_object, a.doors) = (40, vec![AtomicBool::new(true)]);
            a
        };
        // (what an arena holds, in words: a triangle has no equality of its own)
        let held = |a: &Arena| {
            let mut cells: Vec<_> = a.cells.iter().map(|(k, v)| (format!("{k:?}"), v.clone())).collect();
            cells.sort();
            let flags: Vec<bool> = a.doors.iter().map(|d| d.load(Ordering::Relaxed)).collect();
            (a.tris.iter().map(|t| format!("{:?} {:?} {:?} {} {}", t.v, t.object, t.door, t.body, t.material)).collect::<Vec<_>>(), cells, flags,
             (a.bodies, a.spans.clone(), a.solid_shell.clone(), a.next_object, a.has_objects))
        };
        for start in [None, Some(Arc::new(level()))] {
            let (mut one, mut all) = (start.clone(), start.clone());
            let each: Vec<_> = doors.iter().map(|&d| Arena::put_doors(&mut one, [d], 0.0)[0]).collect();
            assert_eq!(Arena::put_doors(&mut all, doors, 0.0), each);
            let (one, all) = (one.expect("made"), all.expect("made"));
            assert_eq!(held(&one), held(&all));
            let (first, flag) = if start.is_some() { (40, 1) } else { (0, 0) };
            assert_eq!(each, (0..4).map(|i| (first + i as u32, [flag + 2 * i, flag + 2 * i + 1])).collect::<Vec<_>>());
            // (the second alone opens; then its open leaf blocks too)
            let through = |z: f32| go(&all, Vec2::new(-5.0, z), Vec2::new(5.0, z)).x > 4.9;
            let ways = || [0.1, 20.1, 40.1].map(through);
            assert_eq!((ways(), through(25.0)), ([false; 3], true));
            all.set_door_open(each[1].1[0], true);
            assert_eq!((ways(), through(25.0)), ([false, true, false], true));
            all.set_door_open(each[1].1[1], false);
            assert_eq!((ways(), through(25.0), through(5.0)), ([false, true, false], false, true));
            if let Some(start) = &start {
                assert_eq!(held(start), held(&level()));
            }
            // (none more: the very same arena stays in its place)
            let mut same = Some(all.clone());
            assert!(Arena::put_doors(&mut same, [], 0.0).is_empty() && Arc::ptr_eq(&same.unwrap(), &all));
        }
        let mut none = None;
        assert!(Arena::put_doors(&mut none, [], 0.0).is_empty() && none.is_none());
    }

    /// #553: an object turned as it moves is met in its new pose: a 4 x 1 m bar along x turned a
    /// quarter about y lies along z, so a walk along x 1.5 m off its middle, which passed it, is
    /// stopped, and its top is a floor there; its top's twin facing down stays the back of a
    /// floor (`Tri::floor_back`).
    #[test]
    fn a_turned_object_is_met_in_its_new_pose() {
        let mut a = arena_with(&box_tris(Vec3::new(-2.0, 0.0, -0.5), Vec3::new(2.0, 1.0, 0.5)), true);
        for t in &mut a.tris {
            t.object = Some(0);
        }
        let before = go(&a, Vec2::new(-5.0, 1.5), Vec2::new(5.0, 1.5));
        assert!(before.distance(Vec2::new(5.0, 1.5)) < 1e-4, "{before:?}");
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(0, Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2)));
        let after = go(&a, Vec2::new(-5.0, 1.5), Vec2::new(5.0, 1.5));
        assert!((after.x - -0.9).abs() < 0.01, "{after:?}");
        assert!(a.floor_at(0.0, 1.5, 2.0, Mover::Ai).is_some_and(|f| (f.0 - 1.0).abs() < 1e-4));
        let moving = a.moving.read().unwrap();
        let backs = moving[0].tris.iter().filter(|t| t.floor_back).count();
        assert_eq!(backs, moving[0].base.iter().filter(|t| t.floor_back).count());
        assert!(backs > 0);
    }

    /// #553: a broken object moves no more: what it leaves behind (`Tri::piece` (b, true): a low
    /// slab under its 2 m box) stays where it broke, as its drawn remains do (play_scenery.rs makes
    /// them where it was), and carries nothing; mended, it moves again.
    #[test]
    fn a_broken_object_leaves_its_remains_where_it_broke() {
        let mut a = Arena::flat(0.0);
        for hi in [Vec3::new(1.0, 2.0, 1.0), Vec3::new(1.0, 0.5, 1.0)] {
            let first = a.tris.len();
            for t in box_tris(Vec3::new(-1.0, 0.0, -1.0), hi) {
                a.add(t, false, None, 0);
                a.add([t[0], t[2], t[1]], false, None, 0);
            }
            a.new_body(first);
        }
        let remains = a.spans[1].0 as usize;
        for (i, t) in a.tris.iter_mut().enumerate() {
            t.object = (i < remains).then_some(0);
            t.piece = Some((0, i >= remains));
        }
        a.has_objects = true;
        a.breakable_of.insert(0, 0);
        a.broken.push(AtomicBool::new(false));
        a.dead.push(AtomicBool::new(false));
        a.gone.push(AtomicBool::new(false));
        let top = |a: &Arena, x: f32| a.floor_at(x, 0.0, 3.0, Mover::Ai).map(|f| (f.0 * 1e3).round() / 1e3);
        let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(0, at(10.0)));
        assert_eq!(top(&a, 10.0), Some(2.0));
        // (broken where it stands: its remains' top there)
        a.set_broken(0, true);
        assert_eq!(top(&a, 10.0), Some(0.5));
        // (moved on: it stays, and what stands on it isn't carried)
        a.settle_moves();
        assert!(a.move_object(0, at(20.0)));
        a.settle_moves();
        assert_eq!((top(&a, 10.0), top(&a, 20.0)), (Some(0.5), Some(0.0)));
        assert_eq!(a.moving_place(0), Some(at(10.0)));
        assert_eq!(a.carry(10.0, 0.0, 1.0, Mover::Ai), None);
        // (mended: it moves again)
        a.set_broken(0, false);
        assert!(a.move_object(0, at(20.0)));
        assert_eq!((top(&a, 10.0), top(&a, 20.0)), (Some(0.0), Some(2.0)));
    }

    /// #625: a liquid made movable is where it's moved: a point in its box, its surface over a
    /// point and its surface ray are found there (its twins counted once, as in the static index)
    /// and not where it was; its top blocks nothing there either (the floor under it is the flat
    /// floor's); moved back, it's as the level had it. Turned 90 degrees about its origin, a box
    /// beside the origin is found where it swung to (x 2..4 to z -4..-2) and not where it stood.
    #[test]
    fn a_moved_liquid_is_waded_where_it_is() {
        for twinned in [false, true] {
            let mut l = arena_with_liquid(&box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0)), twinned);
            for t in &mut l.tris {
                t.object = Some(0);
            }
            let found = |l: &Arena, x: f32| {
                (l.liquid_inside(Vec3::new(x, 0.5, 0.2)).map(|f| (f.0, (f.1 * 1e3).round() / 1e3)),
                 l.liquid_at(x, 0.2, 0.5).map(|f| (f.0 * 1e3).round() / 1e3),
                 l.liquid_below(0, x, 0.2, 1.5, 2.0).map(|y| (y * 1e3).round() / 1e3))
            };
            let here = (Some((0, 1.0)), Some(1.0), Some(1.0));
            assert_eq!((found(&l, 0.0), found(&l, 10.0)), (here, (None, None, None)), "{twinned}");
            assert_eq!(l.movable(0, Mat4::IDENTITY), Ok(()));
            assert_eq!((found(&l, 0.0), found(&l, 10.0)), (here, (None, None, None)), "made movable, {twinned}");
            assert!(l.move_object(0, Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0))));
            assert_eq!((found(&l, 0.0), found(&l, 10.0)), ((None, None, None), here), "moved, {twinned}");
            assert_eq!(l.floor_at(10.0, 0.2, 1.5, Mover::Ai).map(|f| (f.0 * 1e3).round() / 1e3), Some(0.0), "{twinned}");
            assert!(l.move_object(0, Mat4::IDENTITY));
            assert_eq!((found(&l, 0.0), found(&l, 10.0)), (here, (None, None, None)), "back, {twinned}");
        }
        // (turned: rotation_y(90 degrees) takes (x, z) to (z, -x), so (3, 0.2) to (0.2, -3))
        let mut l = arena_with_liquid(&box_tris(Vec3::new(2.0, 0.0, -1.0), Vec3::new(4.0, 1.0, 1.0)), true);
        for t in &mut l.tris {
            t.object = Some(0);
        }
        let inside = |l: &Arena, x: f32, z: f32| (l.liquid_inside(Vec3::new(x, 0.5, z)).is_some(), l.liquid_at(x, z, 0.5).is_some());
        assert_eq!((inside(&l, 3.0, 0.2), inside(&l, 0.2, -3.0)), ((true, true), (false, false)));
        assert_eq!(l.movable(0, Mat4::IDENTITY), Ok(()));
        assert!(l.move_object(0, Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2)));
        assert_eq!((inside(&l, 3.0, 0.2), inside(&l, 0.2, -3.0)), ((false, false), (true, true)), "turned");
    }

    /// #555: what stands wholly inside a box of a frame (`objects_within`), a hummer's cargo: the 2 m
    /// box object (-1..1, 0..2, -1..1) is inside a box round it, turned or not, and is found where it
    /// has moved to; not in a box it sticks out of (unless the slack takes it in), nor when it is the
    /// box's own object. The faces round it leave it out with the box's own (`faces_near_except`).
    #[test]
    fn what_stands_inside_a_box_is_found() {
        let a = arena_with_object();
        let (lo, hi) = (Vec3::new(-2.0, -0.5, -3.0), Vec3::new(2.0, 2.5, 3.0));
        assert_eq!(a.objects_within(Mat4::IDENTITY, lo, hi, 0.0, 7), vec![0]);
        assert_eq!(a.objects_within(Mat4::from_rotation_y(0.7), lo, hi, 0.0, 7), vec![0]);
        assert!(a.objects_within(Mat4::IDENTITY, lo, hi, 0.0, 0).is_empty());
        let low = Vec3::new(2.0, 1.5, 3.0);
        assert!(a.objects_within(Mat4::IDENTITY, lo, low, 0.0, 7).is_empty());
        assert_eq!(a.objects_within(Mat4::IDENTITY, lo, low, 0.6, 7), vec![0]);
        // (moved, it's found where it is and not where it was)
        let there = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(0, there));
        assert!(a.objects_within(Mat4::IDENTITY, lo, hi, 0.0, 7).is_empty());
        assert_eq!(a.objects_within(there, lo, hi, 0.0, 7), vec![0]);
        // (left out of the faces met, with another)
        let near = |own: &[u32]| a.faces_near_except(Vec3::new(8.5, 0.5, -0.5), Vec3::new(9.5, 1.5, 0.5), Body::Thing, own).len();
        assert!(near(&[]) > 0);
        assert!(near(&[3]) > 0);
        assert_eq!(near(&[3, 0]), 0);
    }

    /// #553: what a character standing on a moving object is carried by (`carry`), as the game's
    /// platform carry reads it (FUN_0011caa0 with FUN_00156290 / 0x15f4a0 and FUN_0010ff50): the
    /// object's last move in x and z, while it moved since the last `settle_moves`; nothing once a
    /// frame passes without a move, nothing for a move in place or up and down, and nothing
    /// off its top.
    #[test]
    fn a_character_on_a_moving_object_is_carried() {
        let a = arena_with_object();
        assert_eq!(a.carry(0.0, 0.0, 2.5, Mover::Ai), None);
        assert_eq!(a.movable(0, Mat4::IDENTITY), Ok(()));
        a.settle_moves();
        assert_eq!(a.carry(0.0, 0.0, 2.5, Mover::Ai), None);
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(0.25, 0.0, -0.1))));
        a.settle_moves();
        let d = a.carry(0.25, 0.0, 2.5, Mover::Ai).unwrap();
        assert!(d.distance(Vec2::new(0.25, -0.1)) < 1e-6, "{d:?}");
        // (off its top: on the flat floor)
        assert_eq!(a.carry(5.0, 0.0, 2.5, Mover::Ai), None);
        // (a frame with no move: nothing)
        a.settle_moves();
        assert_eq!(a.carry(0.25, 0.0, 2.5, Mover::Ai), None);
        // (two moves in a frame: the last one's)
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(0.5, 0.0, -0.1))));
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(0.6, 0.0, -0.1))));
        a.settle_moves();
        assert!(a.carry(0.6, 0.0, 2.5, Mover::Ai).unwrap().distance(Vec2::new(0.1, 0.0)) < 1e-6);
        // (a move up: no carry)
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(0.6, 0.5, -0.1))));
        a.settle_moves();
        assert_eq!(a.carry(0.6, 0.0, 3.0, Mover::Ai), None);
        // (a move in place: nothing)
        assert!(a.move_object(0, Mat4::from_translation(Vec3::new(0.6, 0.5, -0.1))));
        a.settle_moves();
        assert_eq!(a.carry(0.6, 0.0, 3.0, Mover::Ai), None);
    }

    /// The flat floor at 0 with the map editor's ground (#194): 16 cells of 0.5 m a side from
    /// (-4, -4), its heights `f(x, z)` (its edge held at 0, as the editor holds it).
    fn arena_with_ground(f: impl Fn(f32, f32) -> f32) -> (Arena, GroundGrid, Vec<f32>) {
        let grid = GroundGrid { origin: Vec2::splat(-4.0), spacing: 0.5, cells: 16 };
        let s = grid.side();
        let heights: Vec<f32> = (0..s * s).map(|k| {
            let (i, j) = (k % s, k / s);
            let p = grid.point(i, j, 0.0);
            if i == 0 || j == 0 || i == s - 1 || j == s - 1 { 0.0 } else { f(p.x, p.z) }
        }).collect();
        (Arena::flat(0.0).with_ground(grid, &heights), grid, heights)
    }

    /// #194: the editor's ground is the terrain where it is, and the flat floor's plane isn't
    /// there: a pit 2 m deep is stood in and shot into (a ray from above meets its bottom, not the
    /// plane over it), its height the triangles' (`GroundGrid::height_at` agrees with the floor);
    /// past its edge the plane is the ground again. The camera's and the ragdolls' faces of the
    /// plane leave the ground out (`flat_faces`).
    #[test]
    fn the_editors_ground_takes_the_floors_place() {
        let (a, grid, heights) = arena_with_ground(|x, z| -2.0 * (1.0 - (x * x + z * z) / 9.0).max(0.0));
        assert!((a.ground(0.0, 0.0).unwrap() + 2.0).abs() < 1e-4);
        assert_eq!(a.ground(6.0, 0.0), Some(0.0));
        for (x, z) in [(0.3, -0.7), (1.1, 0.4), (-2.2, 1.3)] {
            let floor = a.floor_below(x, z, 5.0, Body::Character).unwrap().0;
            assert!((floor - grid.height_at(&heights, &[], x, z).unwrap()).abs() < 1e-4, "{x}, {z}: {floor}");
        }
        let down = a.ray(Vec3::new(0.0, 10.0, 0.0), Vec3::NEG_Y, 50.0).unwrap();
        assert!((down - 12.0).abs() < 1e-3, "{down}");
        let shot = a.ray_shot(Vec3::new(0.0, 10.0, 0.0), Vec3::NEG_Y, 50.0, None).unwrap();
        assert!(shot.terrain && shot.body != FLAT_BODY);
        assert_eq!(a.ray_shot_all(Vec3::new(0.2, 10.0, 0.1), Vec3::NEG_Y, 50.0).len(), 1);
        assert!((a.ray(Vec3::new(6.0, 10.0, 0.0), Vec3::NEG_Y, 50.0).unwrap() - 10.0).abs() < 1e-4);
        // (the plane round a box over the pit's edge: its part outside the ground, x 4..6, wound as
        // asked; round a box away from it, the one triangle it always was)
        let (lo, hi) = (Vec3::new(3.0, -1.0, -1.0), Vec3::new(5.0, 1.0, 1.0));
        for up in [true, false] {
            let parts = a.flat_faces(0.0, lo, hi, up);
            assert_eq!(parts.len(), 2);
            for v in &parts {
                let mid = (v[0] + v[1] + v[2]) / 3.0;
                assert!(!grid.covers(mid.x, mid.z) && v.iter().all(|p| p.x >= 4.0 && p.x <= 6.0), "{v:?}");
                assert_eq!((v[1] - v[0]).cross(v[2] - v[0]).y > 0.0, up);
            }
        }
        let away = (Vec3::new(10.0, -1.0, 10.0), Vec3::new(11.0, 1.0, 12.0));
        assert_eq!(a.flat_faces(0.0, away.0, away.1, true), Arena::flat(0.0).flat_faces(0.0, away.0, away.1, true));
        assert!(a.faces_near(lo, hi, Body::Thing).iter().filter(|f| f.v.iter().all(|v| v.y == 0.0)).all(|f| f.n == Vec3::Y));
    }

    /// #674: on a map that ends at the editor's ground (`ends_at_ground`) the ground is the floor as
    /// before, and past its edge there's nothing: no floor for a character or a thing, no terrain, no
    /// ray's hit, none of the plane's faces for the camera's wedge or a ragdoll. The edge is the
    /// ground's (`edge`, `past_edge`: not on the edge itself). Without the flag the plane goes on
    /// round the ground as before.
    #[test]
    fn a_map_that_ends_at_its_ground_has_nothing_past_it() {
        let (mut a, grid, _) = arena_with_ground(|_, _| 0.0);
        assert_eq!(a.edge(), None);
        assert!(!a.past_edge(6.0, 0.0));
        assert_eq!(a.floor_below(6.0, 0.0, 5.0, Body::Character).map(|f| f.0), Some(0.0));
        a.ends_at_ground = true;
        assert_eq!(a.edge(), Some(grid.bounds()));
        assert!(a.past_edge(6.0, 0.0) && a.past_edge(0.0, -4.5));
        assert!(!a.past_edge(0.0, 0.0) && !a.past_edge(4.0, 4.0) && !a.past_edge(-4.0, 1.0));
        assert_eq!(a.floor_below(0.0, 0.0, 5.0, Body::Character).map(|f| f.0), Some(0.0));
        assert!(a.floor_below(6.0, 0.0, 5.0, Body::Character).is_none());
        assert!(a.floor_below(6.0, 0.0, 5.0, Body::Thing).is_none());
        assert_eq!(a.ground(6.0, 0.0), None);
        assert!(a.ray(Vec3::new(6.0, 10.0, 0.0), Vec3::NEG_Y, 50.0).is_none());
        assert!(a.ray_shot(Vec3::new(6.0, 10.0, 0.0), Vec3::NEG_Y, 50.0, None).is_none());
        assert!(a.ray_shot_all(Vec3::new(6.0, 10.0, 0.0), Vec3::NEG_Y, 50.0).is_empty());
        assert!((a.ray(Vec3::new(1.0, 10.0, 0.0), Vec3::NEG_Y, 50.0).unwrap() - 10.0).abs() < 1e-4);
        let (lo, hi) = (Vec3::new(5.0, -1.0, -1.0), Vec3::new(6.0, 1.0, 1.0));
        assert!(a.faces_near(lo, hi, Body::Thing).is_empty());
        assert!(a.hull_triangles_except_all(&[lo, hi, Vec3::new(5.0, 1.0, 1.0), Vec3::new(6.0, -1.0, -1.0)], &[]).is_empty());
        // (a copy keeps it, as every change to the shared arena makes one: `duplicate`)
        assert!(a.duplicate().past_edge(6.0, 0.0));
    }

    /// #194: on the editor's ground a body walks up a 30-degree slope and is held at the foot of a
    /// 70-degree one (a wall past the 0.5 m step), as on a level's terrain; sculpted again in place
    /// (`reshape_ground`) the steep one goes and the way is clear.
    #[test]
    fn the_editors_ground_holds_a_body_by_its_slopes() {
        let ramp = |deg: f32| move |x: f32, _z: f32| ((x + 2.0).max(0.0) * deg.to_radians().tan()).min(3.0);
        let (gentle, grid, heights) = arena_with_ground(ramp(30.0));
        let height = |x: f32| grid.height_at(&heights, &[], x, 0.0).unwrap();
        let up = walk_up(&gentle, &height, -3.0, 20);
        assert!(up.abs() < 1e-3, "{up}");
        let (mut steep, grid, mut heights) = arena_with_ground(ramp(70.0));
        let height = |x: f32| grid.height_at(&heights, &[], x, 0.0).unwrap();
        let held = walk_up(&steep, &height, -3.5, 20);
        assert!(held < -2.0 + 0.2 && held > -2.0 - 0.5, "{held}");
        // (sculpted flat: the triangles made again where they are)
        heights.iter_mut().for_each(|h| *h = 0.0);
        steep.reshape_ground(&heights, (0, 0), (grid.cells as usize, grid.cells as usize));
        assert!(steep.tris.iter().filter(|t| t.terrain).all(|t| t.front.y > 0.999 && t.v.iter().all(|v| v.y == 0.0)));
        let height = |_x: f32| 0.0;
        assert!((walk_up(&steep, &height, -3.5, 20) - -0.5).abs() < 1e-3);
    }

    /// #194: a new ground in place of the last (`without_ground`) leaves the arena's other bodies'
    /// triangles where they were in their cells and spans: a box put on after the ground is still met.
    #[test]
    fn a_new_ground_keeps_what_came_after_the_last() {
        let (mut a, grid, heights) = arena_with_ground(|_, _| 1.0);
        let first = a.tris.len();
        for t in box_tris(Vec3::new(5.0, 0.0, -1.0), Vec3::new(7.0, 2.0, 1.0)) {
            a.add(t, false, None, 0);
        }
        a.new_body(first);
        let over = Vec3::new(0.0, 1.5, 0.0);
        assert!((a.ray(over, Vec3::X, 20.0).unwrap() - 5.0).abs() < 1e-5);
        let a = a.without_ground();
        assert!(a.ground_grid().is_none() && a.tris.iter().all(|t| !t.terrain));
        assert!((a.ray(over, Vec3::X, 20.0).unwrap() - 5.0).abs() < 1e-5);
        assert_eq!(a.ground(0.0, 0.0), Some(0.0));
        let a = a.with_ground(grid, &heights);
        assert!((a.ground(0.0, 0.0).unwrap() - 1.0).abs() < 1e-5);
        assert!((a.ray(over, Vec3::X, 20.0).unwrap() - 5.0).abs() < 1e-5);
    }

    /// #194 with #622: a piece put on the map editor's ground and moved (`movable`, `move_object`)
    /// keeps its place when the ground is made anew (`without_ground`, then `with_ground` with other
    /// heights, as `set_ground` does for New ground or the undo of one): the ground's body is emptied
    /// and the piece's triangles move down the list under it, its moving copy stays. That copy still
    /// holds a body at its side where it was moved and none at its old place, its top is still a floor
    /// there, it moves on from there, and the ground is the new one.
    #[test]
    fn a_moved_piece_holds_over_a_ground_made_anew() {
        let boxed: Vec<([Vec3; 3], u8)> = box_tris(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0)).into_iter().map(|t| (t, 0)).collect();
        let (a, grid, _) = arena_with_ground(|_, _| 0.0);
        let (a, object) = a.with_piece(&boxed, Mat4::IDENTITY);
        assert_eq!(a.movable(object, Mat4::IDENTITY), Ok(()));
        let moved = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        assert!(a.move_object(object, moved));
        // (made anew: flat along the walks below, 0.2 m up from z 3 to its far edge)
        let s = grid.side();
        let heights: Vec<f32> = (0..s * s).map(|k| if k / s >= 14 && k / s < s - 1 && k % s > 0 && k % s < s - 1 { 0.2 } else { 0.0 }).collect();
        let b = a.duplicate().without_ground().with_ground(grid, &heights);
        assert!((b.ground(0.0, 3.25).unwrap() - 0.2).abs() < 1e-5);
        assert_eq!(b.moving_place(object), Some(moved));
        assert!(go(&b, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).distance(Vec2::new(0.0, 0.1)) < 1e-4);
        assert!((go(&b, Vec2::new(5.0, 0.1), Vec2::new(10.0, 0.1)).x - 8.6).abs() < 0.01);
        let floor = |a: &Arena, x: f32| a.floor_below_except(x, 0.1, 3.0, Body::Thing, &[]).map(|f| f.0);
        assert_eq!((floor(&b, 10.2), floor(&b, 0.2)), (Some(2.0), Some(0.0)));
        // (moved on, back onto the ground: held there again, its top a floor there)
        assert!(b.move_object(object, Mat4::IDENTITY));
        assert!((go(&b, Vec2::new(-5.0, 0.1), Vec2::new(0.0, 0.1)).x - -1.4).abs() < 0.01);
        assert_eq!((floor(&b, 0.2), floor(&b, 10.2)), (Some(2.0), Some(0.0)));
    }

    /// #692: a cell of the editor's ground cut out is nothing: no floor for a character or a thing, no
    /// terrain, no ray's or shot's hit, no faces (the flat floor's plane isn't under the ground, so
    /// nothing is under a hole); round it all is as it was. Over it is the void (`over_void`,
    /// `has_void`, not `past_edge`), and a place is brought clear of it (`clear_of_void`,
    /// `nearest_clear`). A copy keeps the holes; put back, the cells are met again and the index is
    /// as `add` made it. `GroundGrid::height_at` has no height over a hole.
    #[test]
    fn a_hole_in_the_ground_is_nothing() {
        let (mut a, grid, heights) = arena_with_ground(|_, _| 0.0);
        let index = a.cells.clone();
        let n = grid.cells as usize;
        // (cells 7 and 8 along x and z: x and z from -0.5 to 0.5)
        let mut holes = vec![false; n * n];
        for (i, j) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            holes[j * n + i] = true;
        }
        a.cut_cells(&holes, (0, 0), (n - 1, n - 1));
        assert_eq!(a.holes(), 4);
        assert!(a.over_hole(0.0, 0.0) && a.over_hole(-0.4, 0.4) && !a.over_hole(0.6, 0.0) && !a.over_hole(6.0, 0.0));
        assert!(a.over_void(0.0, 0.0) && a.has_void() && !a.past_edge(0.0, 0.0) && !a.over_void(0.6, 0.0));
        assert!(a.floor_below(0.0, 0.0, 5.0, Body::Character).is_none() && a.floor_below(0.2, -0.3, 5.0, Body::Thing).is_none());
        assert_eq!(a.ground(0.0, 0.0), None);
        assert!(a.ray(Vec3::new(0.1, 10.0, 0.1), Vec3::NEG_Y, 50.0).is_none());
        assert!(a.ray_shot_all(Vec3::new(0.1, 10.0, 0.1), Vec3::NEG_Y, 50.0).is_empty());
        assert!(a.faces_near(Vec3::new(-0.4, -1.0, -0.4), Vec3::new(0.4, 1.0, 0.4), Body::Thing).is_empty());
        assert_eq!(grid.height_at(&heights, &holes, 0.0, 0.0), None);
        assert_eq!(grid.height_at(&heights, &holes, 0.7, 0.0), Some(0.0));
        assert_eq!(a.floor_below(0.7, 0.0, 5.0, Body::Character).map(|f| f.0), Some(0.0));
        assert!((a.ray(Vec3::new(0.7, 10.0, 0.0), Vec3::NEG_Y, 50.0).unwrap() - 10.0).abs() < 1e-4);
        assert_eq!(a.floor_below(6.0, 0.0, 5.0, Body::Character).map(|f| f.0), Some(0.0));
        assert!(!a.clear_of_void(Vec2::ZERO, 1.0) && !a.clear_of_void(Vec2::new(1.2, 0.0), 1.0) && a.clear_of_void(Vec2::new(1.6, 0.0), 1.0));
        let to = a.nearest_clear(Vec2::new(0.1, 0.0), 1.0).expect("somewhere clear");
        assert!(a.clear_of_void(to, 1.0) && to.distance(Vec2::new(0.1, 0.0)) < 1.8, "{to}");
        assert!(a.duplicate().over_hole(0.0, 0.0) && a.duplicate().holes() == 4);
        a.cut_cells(&vec![false; n * n], (7, 7), (8, 8));
        assert_eq!(a.holes(), 0);
        assert!(a.cells == index && !a.has_void());
        assert_eq!(a.floor_below(0.0, 0.0, 5.0, Body::Character).map(|f| f.0), Some(0.0));
    }

    /// #194's review: a grid of no cells (the editor makes none; #188's loader refuses one) has no
    /// surface: `height_at` gives none (its cell's place was taken one away from none, a panic), the
    /// arena keeps the flat floor's plane there and its reshaping passes it by.
    #[test]
    fn a_ground_of_no_cells_has_no_surface() {
        let grid = GroundGrid { origin: Vec2::ZERO, spacing: 0.5, cells: 0 };
        assert_eq!(grid.height_at(&[1.0], &[], 0.0, 0.0), None);
        let mut a = Arena::flat(0.0).with_ground(grid, &[1.0]);
        a.reshape_ground(&[2.0], (0, 0), (0, 0));
        assert_eq!((a.ground(0.0, 0.0), a.ground(3.0, 3.0)), (Some(0.0), Some(0.0)));
    }

    /// #983: a point under the ground, coming up out of it, isn't stopped by the ground it is in, only by what else is over it;
    /// going down onto the ground from above it is met as `ray_past_object` meets it.
    #[test]
    fn a_point_in_the_ground_comes_out_of_it() {
        let mut a = Arena::flat(-10.0);
        let sheet = |y: f32| [Vec3::new(-4.0, y, -4.0), Vec3::new(4.0, y, -4.0), Vec3::new(0.0, y, 4.0)];
        a.add(sheet(0.0), true, None, 0); // the ground
        a.add(sheet(3.0), false, None, 0); // something over it
        a.new_body(0);
        let at = |y: f32| Vec3::new(0.0, y, 0.0);
        let met = |d: Option<f32>, want: f32| assert!(d.is_some_and(|d| (d - want).abs() < 1e-4), "{d:?}, not {want}");
        met(a.ray_past_object(at(-2.0), Vec3::Y, 10.0, 7), 2.0);
        met(a.ray_out_of_ground(at(-2.0), Vec3::Y, 10.0, 7), 5.0);
        met(a.ray_out_of_ground(at(2.0), Vec3::NEG_Y, 10.0, 7), 2.0);
    }

    /// #186: the map editor's pools are liquids as a level's are: in a pool's volume a point is in its
    /// liquid (its own index, its type, its surface over it), over or under it or beside it not; the
    /// surface ray meets its top; nothing solid stops at it. Put in again (`without_pools` then
    /// `with_pools`) in place of the last ones, and with the ground made anew between, the pools and
    /// the ground still answer where they are, and the ground's triangles are still found by place
    /// (`reshape_ground`).
    #[test]
    fn the_editors_pools_are_liquids() {
        let lava = LiquidType { kind: 2, damage: [50.0, 50.0, 30.0], ..Default::default() };
        let water = LiquidType { kind: 1, ..Default::default() };
        let square = |x: f32, z: f32, r: f32| vec![Vec2::new(x - r, z - r), Vec2::new(x + r, z - r), Vec2::new(x + r, z + r), Vec2::new(x - r, z + r)];
        let round: Vec<Vec2> = (0..24).map(|k| Vec2::new(2.0, -2.0) + Vec2::from_angle(k as f32 / 24.0 * std::f32::consts::TAU) * 1.5).collect();
        let pools = [PoolVolume { outline: square(-2.0, 0.0, 1.0), top: -0.5, bottom: -2.5, liquid: lava },
                     PoolVolume { outline: round, top: 0.0, bottom: -1.0, liquid: water }];
        let (a, grid, mut heights) = arena_with_ground(|_, _| -2.0);
        let check = |a: &Arena| {
            let (l, top, t) = a.liquid_inside(Vec3::new(-2.3, -1.0, 0.4)).expect("in the lava");
            assert!((top + 0.5).abs() < 1e-5 && t.kind == 2 && a.liquid(l).is_some_and(|x| x.kind == 2));
            assert!(a.liquid_inside(Vec3::new(-2.0, 0.0, 0.0)).is_none() && a.liquid_inside(Vec3::new(-2.0, -3.0, 0.0)).is_none());
            assert!(a.liquid_inside(Vec3::new(-0.5, -1.0, 0.0)).is_none());
            let (w, _, t) = a.liquid_inside(Vec3::new(2.5, -0.3, -1.0)).expect("in the water");
            assert!(t.kind == 1 && w != l);
            assert!(a.liquid_inside(Vec3::new(2.0 + 1.6, -0.3, -2.0)).is_none());
            assert!((a.liquid_below(l, -2.0, 0.0, 0.0, 1.0).unwrap() + 0.5).abs() < 1e-5);
            assert!((a.ray(Vec3::new(-2.0, 5.0, 0.0), Vec3::NEG_Y, 20.0).unwrap() - 7.0).abs() < 1e-4);
        };
        let a = a.with_pools(&pools);
        check(&a);
        assert_eq!(a.pool_count(), 2);
        let a = a.without_pools().with_pools(&pools);
        check(&a);
        assert_eq!(a.liquids.len(), 2);
        let mut a = a.without_ground().with_ground(grid, &heights);
        check(&a);
        heights.iter_mut().for_each(|h| *h = -1.0);
        a.reshape_ground(&heights, (1, 1), (grid.cells as usize - 1, grid.cells as usize - 1));
        assert!((a.ground(0.0, 0.0).unwrap() + 1.0).abs() < 1e-5);
        let a = a.without_pools();
        assert!(a.liquid_inside(Vec3::new(-2.3, -1.0, 0.4)).is_none() && a.liquids.is_empty() && a.tris.iter().all(|t| t.liquid.is_none()));
        assert!((a.ground(0.0, 0.0).unwrap() + 1.0).abs() < 1e-5);
    }
}
