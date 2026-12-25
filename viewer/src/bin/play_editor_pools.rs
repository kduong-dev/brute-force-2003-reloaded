//! The map editor's pools (#186, of the map creation epic #190): pools of the levels' liquids poured on
//! the editor's ground (play_editor_ground.rs: the Ground tool's liquid rows and its pool buttons), each
//! a liquid volume as a level's liquids are, drawn with its liquid's own surface. Demo tooling, not the
//! game (which has no editor): the sizes, the defaults and the keys are the demo's; what a pool does to
//! whoever is in it is the game's, as the levels' liquids do it (play_liquids.rs).
//!
//!  - **The liquids** (bf/liquids.rs): each liquid type a level places (its `water-lava-flow-object`s),
//!    listed under "Liquids" in the Ground tool's list by its kind (the LT_ names: ocean water, swamp
//!    water, lava, toxic waste, sludge, chloride) and its level, with a picture of its surface's texture.
//!    Read from the archives on threads the first time the list is wanted, as the ground textures are
//!    (`liquids::scan_all`), once a session.
//!  - **Pouring** (play_editor_ground.rs `pour`): a liquid row picked, the left button dragged over the
//!    ground marks out a pool, the box from where it went down to where it came up (round: the ellipse
//!    in that box, the Round button's). Its surface is at the lowest point of the ground round its rim
//!    and its bed at the lowest under it (`rim_and_bed`), so a pit sculpted first is filled to its brim.
//!    Where the ground under it is flat (less than PIT under its rim) its basin is dug for it (`dig`):
//!    the ground's vertices inside it, a spacing or more in from its rim, are lowered to its bed, its
//!    depth (the Depth buttons', START_DEPTH at first) under the surface, and the cells round its rim
//!    slope down from it, under the surface. With no ground yet one is made first, as a stroke makes it.
//!    A pool stays a spacing in from the ground's edge. A click (a drag shorter than MIN_SIDE) picks the
//!    pool whose surface is under the pointer (`pool_at_ray`).
//!  - **The picked pool** (its outline drawn in the selection's yellow): Surface, Depth, Width and
//!    Length a step down and up (Surface over the bed it has, its depth going with it; Depth its bed
//!    under the surface it has), Round or square, Dig its basin (again, after a change) and Remove pool.
//!    Depth and Round with none picked set the next pool's. Each change is a step of the selection's
//!    history (play_editor_ground.rs `Change::Pools`, with the heights a dig moved), so are a pool poured
//!    and taken away; the ground's undo and redo take them back and forth.
//!  - **What it does** (`draw_pools`): each pool is a liquid of its type in the floor's arena
//!    (`Arena::set_pools`): a closed volume from its surface down to BELOW_BED under its bed, which the
//!    liquid queries read as they read a level liquid's (play_liquids.rs): a character's parts in it
//!    take its type's damage (lava 30 a second), splash, ring and wade with its effects and sounds, a
//!    grenade or a missile splashes going in, a shot splashes at its surface. The game has no swimming
//!    and no drowning (#152, take03: 2.9-3 m under the lava a character walks on, burning): a deep pool
//!    is walked through on its bed.
//!  - **The look**: its surface a flat outline at its height, a fan facing up (`surface_mesh`), drawn
//!    with its liquid's own materials, each a pass (level_scene.rs `liquid_materials`, as `spawn_level`
//!    draws a level's), made from its level's archive (read as a ground texture's is: play_editor_paint.rs
//!    `Painter`'s, one held at a time), its textures laid on as its level lays them (`LiquidKind::uv`,
//!    at world x and z), a water's ramp read at its level surface's height in its model
//!    (`LiquidKind::model_height`: opaque where its level's surface is, `water_opaque_at`), the lava's
//!    key colour the flat floor's key light's (play.rs FLOOR_KEY: BF_LavaMaterial's v0 is the world's
//!    key light, 0x41b478, level.rs `objects_key`). Casting no shadow, as the level liquids'.
//!  - **Its data** (#188's map file saves it, play_editor_maps.rs): `Pool` is plain data, the map's (it
//!    goes with the map, as the ground does); the liquid's key names its level and its type. A map
//!    file's pool is held to what the editor makes (`check`), and one whose liquid the list hasn't is
//!    taken off once the list is in (play_editor_ground.rs `Ground::drop_pools`: it would keep every
//!    pool out of the arena, `draw_pools`).
//!  - **Holes** (#692, the ground tool's Cut brush): a pool needs a bottom. None is poured over a cell
//!    cut out of the ground, a change of a pool's size or shape that would put it over one is undone,
//!    each saying how many cells are in the way (`bottomless`); Cut leaves the cells under a pool alone,
//!    and a map file's pool over a hole is left out. The ticket left the rule to the developer: the
//!    pool's volume (`volume`) is a box of liquid with no ground under its bed there, which nothing
//!    holds in.
//!
//! Its splashes, rings and sounds are played from the test map's libraries (play_testmap.rs's
//! archives), as a level's are from its own: every liquid of the list has all of its own there
//! (BF_TOOLS_LOG's list says so of each, "4 of 4 in the test map's"). Not done: a surface raised over
//! the ground round it floats, nothing drawn at its sides; a basin stays as dug when its pool is
//! reshaped, made round or taken away (the pour's undo fills it back; Dig its basin digs the new shape,
//! it fills nothing).
//!
//! Test hooks: BF_EDITOR_GROUND's `liquid`, `pour`, `pick`, `surface`, `depth`, `width`, `length`,
//! `round`, `dig` and `drain` (play_editor_ground.rs `Op::read`); BF_EDITOR_DRAG with the Ground tool
//! open drags a pool out, or with no move and 0 s clicks one picked, as the mouse does. BF_TOOLS_LOG
//! prints the list's arrival, each liquid's look as it's made and each pool's edit; BF_GROUND_LOG what
//! the pools' arena and drawing took (ms).

use std::collections::{HashMap, HashSet};
use std::sync::{mpsc::Receiver, Mutex};
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::pbr::NotShadowCaster;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bf_viewer::arena::PoolVolume;
use bf_viewer::bf::grounds::PICTURE_PX;
use bf_viewer::bf::liquids::LiquidKind;
use bf_viewer::level_scene::{liquid_materials, water_opaque_at, LiquidMaterial, LIQUID_WATER};

use super::*;
use super::editor_ground::{height_of, join, Ground, Shape, Span, DEPTH_RANGE};
use super::editor_paint::{poll, Painter};
use super::editor_screen::ListRow;
use super::testtools::{Panel, Tools, PICK_RANGE};
use super::thumbs::{picture_image, shrink, Thumb, SMALL_PX, THUMB_PX};

/// A pool's least side (m): a drag shorter than this either way is a click, which picks the pool under
/// the pointer; and the least the Width and Length buttons leave. The demo's.
pub(super) const MIN_SIDE: f32 = 0.5;
/// The Width and Length buttons' step (m: the pool grows or shrinks by it, half on each side). The demo's.
pub(super) const SIDE_STEP: f32 = 1.0;
/// The most a pool's side may be (m: the Width and Length buttons stop there, and `check` leaves a map
/// file's pool past it out): the biggest ground's (play_editor_ground.rs SIZES' last: 1024 m since #693,
/// 192 m before). The demo's.
pub(super) const MAX_SIDE: f32 = super::editor_ground::SIZES[super::editor_ground::SIZES.len() - 1];
/// The Surface buttons' step (m). The demo's.
pub(super) const SURFACE_STEP: f32 = 0.25;
/// A dug pool's depth (m, from its surface to its bed) at the start, the Depth buttons' step, and the
/// range. 1.5 m: a squad member (about 1.8 m tall) stands in it to the chest. The demo's.
pub(super) const START_DEPTH: f32 = 1.5;
pub(super) const DEPTH_STEP: f32 = 0.25;
pub(super) const POOL_DEPTHS: (f32, f32) = (0.25, 25.0);
/// How far under its bed a pool's volume reaches (m): a foot on the bed, or a part a little into it, is
/// still in the liquid (`Arena::liquid_inside` counts the volume's faces over a point), as the levels'
/// liquid volumes reach under their beds (sdm_e13's lake and the tutorial's pits are boxes under their
/// surfaces, #152). The demo's.
const BELOW_BED: f32 = 1.0;
/// How steep a dug basin's banks are (rise over run): 45 degrees, walked down into the pool and up out
/// of it (the game's characters walk up what's less steep than 65 degrees: play_editor_ground.rs's
/// notes, FLOOR_NORMAL). The demo's.
const BANK_SLOPE: f32 = 1.0;
/// How much lower than its rim the ground under a new pool has to be for the pool to fill it as it is
/// (m); less, and its basin is dug (`dig`). The demo's.
pub(super) const PIT: f32 = 0.25;
/// How many segments a round pool's outline has. The demo's.
const ROUND_SEGMENTS: usize = 32;
/// The most pools a map has. The demo's: each is a volume in the arena and a mesh a pass.
pub(super) const MAX_POOLS: usize = 32;
/// How far apart the points of a pool's rim are where the ground's height is read (m, `rim_and_bed`);
/// and the outline drawn on the ground (`outline_on_ground`). The demo's.
const SAMPLE_STEP: f32 = 0.25;
/// The pool's outline, while it's marked out (the ground brush's cyan, play_editor_ground.rs RING), and
/// the picked one's (the selection's yellow, play_testtools.rs HANG_MARK); how high over the ground or
/// the surface they're drawn (m). The demo's.
const DRAG_LINE: Color = Color::srgb(0.3, 0.85, 1.0);
const PICKED_LINE: Color = super::testtools::HANG_MARK;
const LINE_LIFT: f32 = 0.05;

/// A liquid of the list: the archive of the level that places it and its type's name (bf/liquids.rs
/// `LiquidKind::name`). What a pool names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct LiquidKey {
    pub(super) zone: String,
    pub(super) name: u32,
}

/// A pool (see the module's notes): its liquid, its box (x, z: its least and its greatest corner),
/// whether it's round (the ellipse in that box) or the box itself, its surface's height (m, the
/// world's) and its depth (m, from the surface to its bed). Plain data, for #188's file.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pool {
    pub(super) key: LiquidKey,
    pub(super) lo: Vec2,
    pub(super) hi: Vec2,
    pub(super) round: bool,
    pub(super) surface: f32,
    pub(super) depth: f32,
}

/// Why `p` isn't a pool the editor could have poured, if it isn't (#188: a map file's, before it's put
/// in place, play_editor_ground.rs `Ground::load`; the file holds MAX_POOLS at most): a box (or the
/// ellipse in it) MIN_SIDE to MAX_SIDE m a side, its surface within DEPTH_RANGE of the floor and its
/// depth over 0 and no more than DEPTH_RANGE spans (a pool poured over a pit is as deep as the pit,
/// `pour`; the Depth buttons keep to POOL_DEPTHS). Its liquid is checked once the list is in
/// (`Ground::drop_pools`). One pool's, so the file names it by its own place in its list (the check of
/// a list of one named every pool "pool 1": #188's review).
pub(super) fn check(p: &Pool) -> Result<(), String> {
    let side = p.hi - p.lo;
    if !(p.lo.is_finite() && p.hi.is_finite()) || side.min_element() < MIN_SIDE || side.max_element() > MAX_SIDE {
        return Err(format!("it's {:.2} x {:.2} m ({MIN_SIDE} to {MAX_SIDE} m a side)", side.x, side.y));
    }
    if !(GROUND + DEPTH_RANGE.0..=GROUND + DEPTH_RANGE.1).contains(&p.surface) {
        return Err(format!("its surface is at {} m (the ground is {} to {} m)", p.surface, GROUND + DEPTH_RANGE.0, GROUND + DEPTH_RANGE.1));
    }
    let deepest = DEPTH_RANGE.1 - DEPTH_RANGE.0;
    if !(p.depth > 0.0 && p.depth <= deepest) {
        return Err(format!("it's {} m deep (over 0, {deepest} at most)", p.depth));
    }
    Ok(())
}

impl Pool {
    /// Its outline round it in turn (x, z): the box's corners, or ROUND_SEGMENTS points on the ellipse
    /// in it.
    pub(super) fn outline(&self) -> Vec<Vec2> {
        if !self.round {
            return vec![self.lo, Vec2::new(self.hi.x, self.lo.y), self.hi, Vec2::new(self.lo.x, self.hi.y)];
        }
        let (mid, half) = ((self.lo + self.hi) * 0.5, (self.hi - self.lo) * 0.5);
        (0..ROUND_SEGMENTS).map(|k| {
            let a = k as f32 / ROUND_SEGMENTS as f32 * std::f32::consts::TAU;
            mid + Vec2::new(a.cos(), a.sin()) * half
        }).collect()
    }

    /// How far (x, z) `p` is in from its rim (m; less than 0 outside it): the box's nearest side, or for
    /// the ellipse (1 - its scaled radius there) x its lesser half-axis (a circle's own distance; along
    /// a long ellipse's longer axis less than the true one).
    pub(super) fn inside_by(&self, p: Vec2) -> f32 {
        let (mid, half) = ((self.lo + self.hi) * 0.5, (self.hi - self.lo) * 0.5);
        if !self.round {
            let d = half - (p - mid).abs();
            return d.min_element();
        }
        if half.min_element() <= 0.0 {
            return -1.0;
        }
        (1.0 - ((p - mid) / half).length()) * half.min_element()
    }

    /// Whether (x, z) `p` is in it `by` m or more from its rim (0: in it at all; `inside_by`).
    pub(super) fn holds(&self, p: Vec2, by: f32) -> bool {
        self.inside_by(p) >= by
    }

    /// Whether it's over any of the square from `lo` to `hi` (x, z: a cell of the ground, #692), more
    /// than touching it: the square's point nearest its middle is in it (nearest by the ellipse's own
    /// measure too, which stretches x and z apart, so the test is exact for both shapes).
    pub(super) fn over_cell(&self, lo: Vec2, hi: Vec2) -> bool {
        self.inside_by(((self.lo + self.hi) * 0.5).clamp(lo, hi)) > 0.0
    }

    /// Its bed's height (m): its depth under its surface.
    pub(super) fn bed(&self) -> f32 {
        self.surface - self.depth
    }

    /// Its volume as the arena takes it (`Arena::set_pools`): its outline, from its surface down to
    /// BELOW_BED under its bed, of `liquid`'s type.
    fn volume(&self, liquid: &LiquidKind) -> PoolVolume {
        PoolVolume { outline: self.outline(), top: self.surface, bottom: self.bed() - BELOW_BED, liquid: liquid.liquid }
    }

    /// It in words, for the messages: its liquid's kind, and its shape (`shape_words`).
    pub(super) fn describe(&self, pourer: &Pourer) -> String {
        format!("{}, {}", pourer.kind_word(&self.key), self.shape_words())
    }

    /// Its shape in words, short enough for a line of the panel's note: round or not, its size, its
    /// surface over the floor and its depth.
    pub(super) fn shape_words(&self) -> String {
        let size = self.hi - self.lo;
        format!("{}{:.1} x {:.1} m, surface {:+.2}, {:.2} m deep", if self.round { "round " } else { "" }, size.x, size.y, self.surface - GROUND, self.depth)
    }
}

/// Why `pool` can't be on `shape`, if it can't (#692): a pool needs a bottom, so none is over a cell cut
/// out of the ground (`Pool::over_cell`). The rule the product owner's ticket left to the editor:
/// pouring over a hole is refused, a pool's change that would put it over one is undone (both saying
/// this), Cut leaves the cells under a pool alone (play_editor_ground.rs `cut_brush`), and a map file's
/// pool over a hole is left out (play_editor_maps.rs). In words, for the status bar.
pub(super) fn bottomless(shape: &Shape, pool: &Pool) -> Option<String> {
    let grid = shape.grid;
    let (n, s) = (grid.cells as isize, grid.spacing);
    let cell = |v: f32, o: f32| ((v - o) / s).floor() as isize;
    let (i0, i1) = (cell(pool.lo.x, grid.origin.x).max(0), cell(pool.hi.x, grid.origin.x).min(n - 1));
    let (j0, j1) = (cell(pool.lo.y, grid.origin.y).max(0), cell(pool.hi.y, grid.origin.y).min(n - 1));
    let mut under = 0;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let lo = grid.origin + Vec2::new(i as f32, j as f32) * s;
            if shape.hole(i as usize, j as usize) && pool.over_cell(lo, lo + Vec2::splat(s)) {
                under += 1;
            }
        }
    }
    match under {
        0 => None,
        1 => Some("A pool needs a bottom: a cell under it is cut out (Fill it first)".into()),
        k => Some(format!("A pool needs a bottom: {k} cells under it are cut out (Fill them first)")),
    }
}

/// The ground round a pool and under it (`height_of`): the lowest point of its rim (read every
/// SAMPLE_STEP m round it) and the lowest of the ground in it (its vertices in the pool, or the rim's
/// if none is: the ground between its vertices is flat, so its lowest point in the pool is one of them
/// or on the rim).
pub(super) fn rim_and_bed(shape: Option<&Shape>, pool: &Pool) -> (f32, f32) {
    let outline = pool.outline();
    let mut rim = f32::MAX;
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let n = ((b - a).length() / SAMPLE_STEP).ceil().max(1.0) as usize;
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            rim = rim.min(height_of(shape, p.x, p.y));
        }
    }
    let mut bed = rim;
    if let Some(s) = shape {
        let side = s.grid.side();
        for (k, &h) in s.heights.iter().enumerate() {
            let p = s.grid.point(k % side, k / side, 0.0);
            if h < bed && pool.holds(Vec2::new(p.x, p.z), 0.0) {
                bed = h;
            }
        }
    }
    (rim, bed)
}

/// Digs `pool`'s basin into `shape` (see the module's notes): each of the ground's vertices in it, and
/// higher than its basin there, lowered to it: its banks running down at BANK_SLOPE from a spacing in
/// from its rim (the vertices nearer the rim, and the ground's edge, which the pool keeps off, stay, so
/// the cells across its rim stay at its surface's height) to its bed, no lower than the ground goes
/// (play_editor_ground.rs DEPTH_RANGE). The box of vertices it moved, if any.
pub(super) fn dig(shape: &mut Shape, pool: &Pool) -> Option<Span> {
    let grid = shape.grid;
    let side = grid.side();
    let bed = pool.bed().max(GROUND + DEPTH_RANGE.0);
    let mut span = None;
    for k in 0..shape.heights.len() {
        let (i, j) = (k % side, k / side);
        let p = grid.point(i, j, 0.0);
        let d = pool.inside_by(Vec2::new(p.x, p.z)) - grid.spacing;
        if d <= 0.0 {
            continue;
        }
        let basin = (pool.surface - d * BANK_SLOPE).max(bed);
        if shape.heights[k] > basin {
            shape.heights[k] = basin;
            span = Some(join(span, ((i, j), (i, j))));
        }
    }
    span
}

/// The pool whose surface the ray from `origin` along unit `dir` meets first, within PICK_RANGE.
pub(super) fn pool_at_ray(pools: &[Pool], origin: Vec3, dir: Vec3) -> Option<usize> {
    if dir.y.abs() < 1e-5 {
        return None;
    }
    pools.iter().enumerate().filter_map(|(i, p)| {
        let t = (p.surface - origin.y) / dir.y;
        let at = origin + dir * t;
        (t > 0.0 && t <= PICK_RANGE && p.holds(Vec2::new(at.x, at.z), 0.0)).then_some((i, t))
    }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// The last pool (the one drawn last, on top) that holds (x, z) `p`.
pub(super) fn pool_at(pools: &[Pool], p: Vec2) -> Option<usize> {
    pools.iter().rposition(|x| x.holds(p, 0.0))
}

/// The outline `points` (x, z, closed) drawn on the ground (`height_of`, LINE_LIFT over it), each side
/// broken every SAMPLE_STEP m so that it follows the ground.
pub(super) fn outline_on_ground(gizmos: &mut Gizmos, points: &[Vec2], shape: Option<&Shape>) {
    let mut line = vec![];
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let n = ((b - a).length() / SAMPLE_STEP).ceil().max(1.0) as usize;
        line.extend((0..n).map(|k| {
            let p = a.lerp(b, k as f32 / n as f32);
            Vec3::new(p.x, height_of(shape, p.x, p.y) + LINE_LIFT, p.y)
        }));
    }
    if let Some(&first) = line.first() {
        line.push(first);
    }
    gizmos.linestrip(line, DRAG_LINE);
}

/// The picked pool's outline, LINE_LIFT over its surface, and its corners' drop to its bed.
pub(super) fn outline_picked(gizmos: &mut Gizmos, pool: &Pool) {
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    let outline = pool.outline();
    let top = pool.surface + LINE_LIFT;
    gizmos.linestrip(outline.iter().chain(outline.first()).map(|&p| at(p, top)), PICKED_LINE);
    for p in pool.outline().into_iter().step_by(if pool.round { ROUND_SEGMENTS / 4 } else { 1 }) {
        gizmos.line(at(p, top), at(p, pool.bed()), PICKED_LINE);
    }
}

/// A pool's surface: its outline at its surface's height, a fan round its middle facing up, its
/// textures' uv from its liquid's plane (`LiquidKind::uv`, at world x and z), and for a water its ramp
/// coordinate, the second uv: its level surface's height in its model (as level_scene.rs `water_mesh`
/// keeps each vertex's own height).
fn surface_mesh(pool: &Pool, kind: &LiquidKind, water: bool) -> Mesh {
    let outline = pool.outline();
    let mid = (pool.lo + pool.hi) * 0.5;
    let points: Vec<Vec2> = std::iter::once(mid).chain(outline.iter().copied()).collect();
    let pos: Vec<[f32; 3]> = points.iter().map(|p| [p.x, pool.surface, p.y]).collect();
    let uv: Vec<[f32; 2]> = points.iter().map(|p| {
        let f = |k: usize| kind.uv[k][0] * p.x + kind.uv[k][1] * p.y + kind.uv[k][2];
        [f(0), f(1)]
    }).collect();
    let n = outline.len() as u32;
    let mut idx = vec![];
    for i in 0..n {
        let (a, b) = (outline[i as usize] - mid, outline[((i + 1) % n) as usize] - mid);
        // (facing up: (v1 - v0) x (v2 - v0) has y = a.z b.x - a.x b.z)
        if a.y * b.x - a.x * b.y > 0.0 { idx.extend([0, 1 + i, 1 + (i + 1) % n]) } else { idx.extend([0, 1 + (i + 1) % n, 1 + i]) }
    }
    let count = pos.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(idx));
    if water {
        m.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[kind.model_height, 0.0]; count]);
    }
    m
}

/// A liquid of the list: the first level of the levels' list that places it (its zone and title), the
/// liquid there, its row's picture, the other levels that place the same liquid (`same`), and how many
/// the levels place in all.
struct Entry {
    zone: String,
    title: String,
    kind: LiquidKind,
    thumb: Thumb,
    also: Vec<String>,
    placed: usize,
}

/// Whether two levels' liquids are the same to pour: the same surface material and the same type's
/// settings (what it does, its effects and its sounds), and, for a water (liquid-type 0 or 1, the LT_
/// names' waters), its surface at the same height in its model (its ramp's coordinate; a lava's height
/// changes nothing drawn).
fn same(a: &LiquidKind, b: &LiquidKind) -> bool {
    a.material == b.material && a.liquid == b.liquid && (a.liquid.kind > 1 || (a.model_height - b.model_height).abs() < 1e-3)
}

/// The scan's result: per level of the list (its zone and title) its liquids or why its archive
/// couldn't be read, and how long it took (s).
struct Scan(Vec<(String, String, Result<Vec<LiquidKind>, String>)>, f32);

/// A liquid's look: its materials, a pass each (`liquid_materials`), and whether it's a water (its
/// surface carries the ramp's coordinate).
struct Look {
    passes: Vec<Handle<LiquidMaterial>>,
    water: bool,
}

/// The pools' state: the liquids' list and their looks (the session's), and the pools as the arena and
/// the drawing last had them (the map's: `start_map` drops them).
#[derive(Resource, Default)]
pub(super) struct Pourer {
    /// the list's liquids, in the levels' list's order of their first level
    entries: Vec<Entry>,
    scan: Option<Mutex<Receiver<Scan>>>,
    scanned: bool,
    looks: HashMap<LiquidKey, Look>,
    /// the liquids whose look couldn't be made (not tried again this session)
    failed: HashSet<LiquidKey>,
    /// the pools as the arena last had them, and as they were drawn (with whether each had its look),
    /// and the drawn surfaces
    arena: Vec<Pool>,
    drawn: Vec<(Pool, bool)>,
    surfaces: Vec<Entity>,
}

impl Pourer {
    /// Whether the liquids' list is in.
    pub(super) fn scanned(&self) -> bool {
        self.scanned
    }

    /// How many liquids the list has (none before it's in).
    pub(super) fn count(&self) -> usize {
        self.entries.len()
    }

    /// The list's `i`-th liquid's key: its first level's and its type's there.
    pub(super) fn key(&self, i: usize) -> Option<LiquidKey> {
        self.entries.get(i).map(|e| LiquidKey { zone: e.zone.clone(), name: e.kind.name })
    }

    /// Where `key` is in the list.
    pub(super) fn entry_of(&self, key: &LiquidKey) -> Option<usize> {
        self.entries.iter().position(|e| e.zone == key.zone && e.kind.name == key.name)
    }

    /// `key`'s liquid in the list (None before the list is in).
    pub(super) fn kind_of(&self, key: &LiquidKey) -> Option<&LiquidKind> {
        self.entry_of(key).map(|i| &self.entries[i].kind)
    }

    /// `key`'s liquid's kind in words, and its level ("lava of sdm_e13").
    pub(super) fn kind_word(&self, key: &LiquidKey) -> String {
        match self.kind_of(key) {
            Some(k) => format!("{} of {}", k.kind_word(), key.zone),
            None => format!("{} h_{:08x}", key.zone, key.name),
        }
    }

    /// A liquid by a hook's words (play_editor_ground.rs `Op::Liquid`): `<n>` (the list's n-th, from 0),
    /// `h_<type>` (the one whose first level's type that is), or a kind's words (`lava`, `ocean water`,
    /// `toxic waste` ...), the first of that kind; `<level>:<kind>`, the first of that kind that level
    /// places.
    pub(super) fn find(&self, words: &str) -> Option<LiquidKey> {
        let (zone, what) = words.split_once(':').map_or((None, words.trim()), |(z, w)| (Some(z.trim()), w.trim()));
        let hash = what.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok());
        if let (None, None, Ok(n)) = (zone, hash, what.parse::<usize>()) {
            return self.key(n);
        }
        let i = self.entries.iter().position(|e| {
            zone.is_none_or(|z| std::iter::once(&e.zone).chain(&e.also).any(|x| x.eq_ignore_ascii_case(z))) && match hash {
                Some(x) => e.kind.name == x,
                None => e.kind.kind_word().eq_ignore_ascii_case(what),
            }
        })?;
        self.key(i)
    }

    /// The list's liquid rows (play_editor_ground.rs `rows`): under "Liquids", by their kind, their first
    /// level (and how many more place it), with their picture; their levels, titles and type to search
    /// by.
    pub(super) fn rows(&self) -> impl Iterator<Item = ListRow> + '_ {
        self.entries.iter().map(|e| {
            let mut label = e.kind.kind_word().to_string();
            label[..1].make_ascii_uppercase();
            let detail = match e.also.len() {
                0 => e.zone.clone(),
                n => format!("{} and {n} more", e.zone),
            };
            ListRow { label, category: "Liquids".into(), detail,
                      keys: format!("h_{:08x} {} {} {} placed {}", e.kind.name, e.title, e.also.join(" "), e.placed, e.kind.kind_word()), thumb: e.thumb.clone() }
        })
    }

    /// What's under way for the pools (the panel's note): the list coming in, the picked liquid's
    /// archive loading, or why it can't be drawn.
    pub(super) fn status(&self, pick: Option<&LiquidKey>, painter: &Painter) -> Option<String> {
        if !self.scanned {
            return self.scan.is_some().then(|| "listing every level's liquids...".into());
        }
        let key = pick.filter(|k| !self.looks.contains_key(*k))?;
        Some(if self.failed.contains(key) || painter.failed(&key.zone) {
            format!("no surface for {} (it couldn't be made)", self.kind_word(key))
        } else {
            format!("loading {}'s liquids...", key.zone)
        })
    }

    /// The archives the looks of `wanted` (the picked liquid, the pools') are made from that have none
    /// yet, in turn: play_editor_paint.rs `textures` reads them, one held at a time.
    pub(super) fn missing(&self, wanted: &[&LiquidKey]) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for k in wanted {
            if self.scanned && !self.looks.contains_key(*k) && !self.failed.contains(*k) && !out.contains(&k.zone) {
                out.push(k.zone.clone());
            }
        }
        out
    }
}

/// The pools' state, and their systems' place in the ground's schedule: play_editor_ground.rs
/// `plugin` puts `liquids` after the paint's textures and `draw_pools` after the ground's drawing.
pub fn plugin(app: &mut App) {
    app.init_resource::<Pourer>();
}

/// A map starts: the last map's pools went with it, their surfaces and their arena too (the list and
/// the looks stay: the session's). Called by play_editor.rs `start_map`.
pub(super) fn start_map(pourer: &mut Pourer) {
    pourer.arena.clear();
    pourer.drawn.clear();
    pourer.surfaces.clear();
}

/// The liquids each frame: the list's scan started the first time it's wanted (the Ground tool open, a
/// hook's liquid waiting for it, a liquid wanted) and taken in, each liquid's pictures made; then the
/// look of each liquid wanted (the pick, the pools': `Ground::wanted_liquids`) whose archive the paint
/// holds (play_editor_paint.rs `textures` reads it: `Pourer::missing`).
#[allow(clippy::too_many_arguments)]
pub(super) fn liquids(mut pourer: ResMut<Pourer>, ground: Res<Ground>, mut painter: ResMut<Painter>, tools: Res<Tools>, game: Res<GameData>,
                      mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<LiquidMaterial>>) {
    let p = &mut *pourer;
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let det = super::determinism::on();
    let wanted = ground.wanted_liquids();
    // the scan, the first time the list is wanted (in a repeating run, in this frame)
    if !p.scanned && p.scan.is_none() && (tools.panel == Panel::Ground || ground.waits_for_liquids() || !wanted.is_empty()) {
        let (tx, rx) = std::sync::mpsc::channel();
        let base = game.0.scenery_base();
        let zones: Vec<(String, String)> = super::testworld::level_list(&game.0).into_iter().filter(|e| e.zone != "flat").map(|e| (e.zone, e.title)).collect();
        let run = move || {
            let t = Instant::now();
            let names: Vec<String> = zones.iter().map(|z| z.0.clone()).collect();
            let found = bf_viewer::bf::liquids::scan_all(&base, &data_dir(), &names);
            let out = zones.into_iter().zip(found).map(|((zone, title), (_, r))| (zone, title, r)).collect();
            let _ = tx.send(Scan(out, t.elapsed().as_secs_f32()));
        };
        if det {
            run();
        } else {
            std::thread::spawn(run);
        }
        p.scan = Some(Mutex::new(rx));
    }
    if let Some(Scan(found, secs)) = p.scan.as_ref().and_then(|r| poll(r, || Scan(vec![], 0.0))) {
        p.scan = None;
        p.scanned = true;
        let (mut levels, mut types) = (0, 0);
        for (zone, title, r) in found {
            match r {
                Ok(list) if !list.is_empty() => {
                    (levels, types) = (levels + 1, types + list.len());
                    for mut k in list {
                        // (a liquid a level before placed too: that one's row)
                        if let Some(e) = p.entries.iter_mut().find(|e| same(&e.kind, &k)) {
                            if !e.also.contains(&zone) && e.zone != zone {
                                e.also.push(zone.clone());
                            }
                            e.placed += k.count;
                            continue;
                        }
                        // (its row's pictures: the grid's, and the list's made small from it)
                        let thumb = k.picture.take().map_or(Thumb::None, |pic| {
                            let small = shrink(&pic, PICTURE_PX, SMALL_PX);
                            let big = if PICTURE_PX == THUMB_PX { pic } else { shrink(&pic, PICTURE_PX, THUMB_PX) };
                            Thumb::Made { big: images.add(picture_image(big, THUMB_PX, RenderAssetUsages::RENDER_WORLD)),
                                          small: images.add(picture_image(small, SMALL_PX, RenderAssetUsages::RENDER_WORLD)) }
                        });
                        let placed = k.count;
                        p.entries.push(Entry { zone: zone.clone(), title: title.clone(), kind: k, thumb, also: vec![], placed });
                    }
                }
                Ok(_) => {}
                Err(e) => eprintln!("liquids: none from {zone}: {e}"),
            }
        }
        if log {
            for (i, e) in p.entries.iter().enumerate() {
                let x = &e.kind;
                // (what of its splashes, rings and sounds the test map's libraries have: play_liquids.rs
                // plays them from there, as a level's, and an id they haven't plays nothing)
                let ids = |v: &[u32]| v.iter().filter(|&&id| id != 0).count();
                let effects = x.liquid.effects.iter().filter(|&&id| id != 0 && game.0.effects.effects.contains_key(&id)).count();
                let sounds = x.liquid.sounds.iter().filter(|&&id| id != 0 && game.0.sounds.length(id).is_some()).count();
                println!("  liquid {i}: {} h_{:08x} {} ({} placed; also {:?}): material h_{:08x} texture h_{:08x}, model height {:.2}, damage {:?}, effects {:08x?} ({effects} of {} in the test map's), sounds {:08x?} ({sounds} of {} playable)",
                         e.zone, x.name, x.kind_word(), e.placed, e.also, x.material, x.texture, x.model_height, x.liquid.damage, x.liquid.effects,
                         ids(&x.liquid.effects), x.liquid.sounds, ids(&x.liquid.sounds));
            }
        }
        println!("test tools: liquids of {levels} levels, {types} liquid types, {} to pour, listed in {secs:.1} s", p.entries.len());
    }
    if !p.scanned {
        return;
    }
    // the looks of the liquids wanted whose archive the paint holds
    for key in wanted {
        if p.looks.contains_key(key) || p.failed.contains(key) {
            continue;
        }
        let Some(kind) = p.kind_of(key).cloned() else {
            println!("liquids: {} h_{:08x} isn't in the list", key.zone, key.name);
            p.failed.insert(key.clone());
            continue;
        };
        let Some(g) = painter.held_game(&key.zone) else { continue };
        let started = Instant::now();
        let water = g.material_type(kind.material) == LIQUID_WATER;
        let opaque = water && water_opaque_at(g, kind.material, kind.model_height);
        match liquid_materials(g, &mut images, &mut materials, &mut HashMap::new(), kind.material, opaque, super::FLOOR_KEY) {
            Some(passes) if !passes.is_empty() => {
                if log {
                    println!("liquids: {} h_{:08x}'s look made in {:.1} ms: {} pass{}, {}", key.zone, key.name, started.elapsed().as_secs_f32() * 1000.0,
                             passes.len(), if passes.len() == 1 { "" } else { "es" }, if water { if opaque { "water, opaque" } else { "water, see-through" } } else { "lava's class" });
                }
                p.looks.insert(key.clone(), Look { passes, water });
            }
            _ => {
                println!("liquids: no surface for {} h_{:08x} (material h_{:08x})", key.zone, key.name, kind.material);
                p.failed.insert(key.clone());
            }
        }
    }
}

/// The pools' arena and drawing, when they have changed (after the ground's, `draw_ground`): their
/// volumes in the floor's arena (`Arena::set_pools`), and their surfaces drawn anew (`surface_mesh`, a
/// mesh each with an entity a pass), each once its liquid's look is made.
pub(super) fn draw_pools(mut commands: Commands, ground: Res<Ground>, mut pourer: ResMut<Pourer>, mut meshes: ResMut<Assets<Mesh>>, player: Res<Player>) {
    let p = &mut *pourer;
    let pools = ground.pools();
    let looked: Vec<(Pool, bool)> = pools.iter().map(|x| (x.clone(), p.looks.contains_key(&x.key))).collect();
    // (a pool's volume needs its liquid's type: the list's)
    let typed = pools.iter().all(|x| p.kind_of(&x.key).is_some());
    let arena = p.arena != pools && typed;
    if !arena && p.drawn == looked {
        return;
    }
    let started = Instant::now();
    if arena {
        let volumes: Vec<PoolVolume> = pools.iter().filter_map(|x| p.kind_of(&x.key).map(|k| x.volume(k))).collect();
        world::Arena::set_pools(&volumes, GROUND);
        p.arena = pools.to_vec();
    }
    let at_arena = started.elapsed().as_secs_f32() * 1000.0;
    if p.drawn != looked {
        for e in p.surfaces.drain(..) {
            commands.entity(e).despawn();
        }
        for x in pools {
            let (Some(kind), Some(look)) = (p.kind_of(&x.key), p.looks.get(&x.key)) else { continue };
            let mesh = meshes.add(surface_mesh(x, kind, look.water));
            for pass in &look.passes {
                p.surfaces.push(commands.spawn((Name::new("editor pool"), Mesh3d(mesh.clone()), MeshMaterial3d(pass.clone()), Transform::IDENTITY,
                                                NotShadowCaster)).id());
            }
        }
        p.drawn = looked;
    }
    if std::env::var("BF_GROUND_LOG").is_ok() {
        println!("t {:.2}: pools: {} ({}): arena {at_arena:.2} ms, {} surfaces, {:.2} ms in all", player.sim_time, pools.len(),
                 if arena { "in the arena" } else { "drawn" }, p.surfaces.len(), started.elapsed().as_secs_f32() * 1000.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// A pool of nothing in particular from `lo` to `hi`, its surface at the floor's height.
    fn pool(lo: Vec2, hi: Vec2, round: bool, depth: f32) -> Pool {
        Pool { key: LiquidKey { zone: "test".into(), name: 1 }, lo, hi, round, surface: GROUND, depth }
    }

    /// A round pool's outline is on the ellipse in its box, and holds what's in the ellipse; a box's
    /// its corners. `holds` with a margin keeps off the rim by it.
    #[test]
    fn a_pools_outline_and_what_it_holds() {
        let square = pool(Vec2::new(-2.0, -1.0), Vec2::new(2.0, 1.0), false, 1.0);
        assert_eq!(square.outline().len(), 4);
        assert!(square.holds(Vec2::new(1.9, 0.9), 0.0) && !square.holds(Vec2::new(1.9, 0.9), 0.5) && !square.holds(Vec2::new(2.1, 0.0), 0.0));
        let round = Pool { round: true, ..square.clone() };
        let outline = round.outline();
        assert_eq!(outline.len(), ROUND_SEGMENTS);
        assert!(outline.iter().all(|p| ((p.x / 2.0).powi(2) + p.y.powi(2) - 1.0).abs() < 1e-4));
        assert!(round.holds(Vec2::ZERO, 0.5) && !round.holds(Vec2::new(1.9, 0.9), 0.0) && round.holds(Vec2::new(1.9, 0.0), 0.0));
        assert!(!round.holds(Vec2::new(1.9, 0.0), 0.5));
        assert!((square.inside_by(Vec2::new(1.5, 0.0)) - 0.5).abs() < 1e-6 && (round.inside_by(Vec2::new(0.0, 0.5)) - 0.5).abs() < 1e-6);
    }

    /// A new pool on flat ground digs its basin: from a spacing in from its rim its banks run down at
    /// BANK_SLOPE to its bed, the rim's vertices and those round it stay; dug again it moves nothing; its
    /// rim and bed read back as dug. Over a pit, `rim_and_bed` finds the pit's brim and bottom.
    #[test]
    fn a_pool_digs_its_basin_and_fills_a_pit() {
        let mut s = Shape::flat(16.0, 0.5);
        let p = pool(Vec2::new(-3.0, -3.0), Vec2::new(3.0, 3.0), false, 1.5);
        assert_eq!(rim_and_bed(Some(&s), &p), (GROUND, GROUND));
        let span = dig(&mut s, &p).expect("dug");
        // (vertex 16 a side is the middle, at 0; the rim at 10 and 22, 3 m out; the bank from 1 vertex in)
        assert_eq!(span, ((12, 12), (20, 20)));
        let side = s.grid.side();
        let at = |i: usize| s.heights[16 * side + i] - GROUND;
        assert_eq!([at(10), at(11), at(12), at(13), at(14), at(15), at(16)], [0.0, 0.0, -0.5, -1.0, -1.5, -1.5, -1.5]);
        assert!(dig(&mut s, &p).is_none());
        let (rim, bed) = rim_and_bed(Some(&s), &p);
        assert!((rim - GROUND).abs() < 1e-6 && (bed - (GROUND - 1.5)).abs() < 1e-6, "{rim} {bed}");
        // (a round pool a little wider over that pit: its rim on the flat round it, its bed the pit's)
        let wide = pool(Vec2::new(-4.5, -4.5), Vec2::new(4.5, 4.5), true, 1.0);
        let (rim, bed) = rim_and_bed(Some(&s), &wide);
        assert!((rim - GROUND).abs() < 1e-6 && (bed - (GROUND - 1.5)).abs() < 1e-6, "{rim} {bed}");
    }

    /// A pool under the pointer: the ray meets its surface in its outline; the nearest of two.
    #[test]
    fn a_click_picks_the_pool_whose_surface_it_meets() {
        let a = pool(Vec2::new(-2.0, -2.0), Vec2::new(2.0, 2.0), false, 1.0);
        let b = Pool { lo: Vec2::new(4.0, -1.0), hi: Vec2::new(6.0, 1.0), surface: GROUND + 1.0, ..a.clone() };
        let pools = [a, b];
        let eye = Vec3::new(0.0, GROUND + 10.0, 10.0);
        let toward = |p: Vec3| (p - eye).normalize();
        assert_eq!(pool_at_ray(&pools, eye, toward(Vec3::new(1.5, GROUND, 1.5))), Some(0));
        assert_eq!(pool_at_ray(&pools, eye, toward(Vec3::new(5.0, GROUND + 1.0, 0.0))), Some(1));
        assert_eq!(pool_at_ray(&pools, eye, toward(Vec3::new(3.0, GROUND, 0.0))), None);
        assert_eq!(pool_at(&pools, Vec2::new(5.5, 0.5)), Some(1));
    }

    /// A pool's surface faces up all over, at its height, with the ramp's coordinate for a water.
    #[test]
    fn a_pools_surface_faces_up() {
        let kind = LiquidKind { name: 1, liquid: Default::default(), material: 0, texture: 0, uv: [[0.25, 0.0, 0.0], [0.0, 0.25, 0.0]], miss: 0.0, model_height: 1.0,
                                count: 1, picture: None };
        for round in [false, true] {
            let p = pool(Vec2::new(-2.0, -1.0), Vec2::new(3.0, 1.0), round, 1.0);
            let m = surface_mesh(&p, &kind, true);
            let Some(VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("positions") };
            let Some(Indices::U32(idx)) = m.indices() else { panic!("indices") };
            assert_eq!(idx.len(), 3 * p.outline().len());
            for t in idx.chunks_exact(3) {
                let v: Vec<Vec3> = t.iter().map(|&i| Vec3::from(pos[i as usize])).collect();
                assert!((v[1] - v[0]).cross(v[2] - v[0]).y > 0.0, "{round}: {v:?}");
            }
            assert!(pos.iter().all(|v| v[1] == GROUND));
            assert!(m.attribute(Mesh::ATTRIBUTE_UV_1).is_some());
        }
    }
}
