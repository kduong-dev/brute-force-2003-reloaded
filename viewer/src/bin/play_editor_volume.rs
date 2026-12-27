//! The map editor's volume ground (#714, part 1 of the caves epic #653): rock beside the ground's
//! heights (play_editor_ground.rs `Shape`), which the Carve and Fill rock brushes dig caves into and
//! fill again, with a cave's mouth in a hillside and rock kept over it, that the squad walks into.
//! **Demo-own**: the game has no editor and no ground that changes, and its ground is a height field
//! (#653); the sizes, the rules and the look are the demo's.
//!
//!  - **The rock** (`Volume`, in the ground's `Shape`): a grid of samples (`Grid`) over the whole
//!    ground, from under its lowest height to over its highest (DEPTH_RANGE and MARGIN layers each
//!    way), STEP apart or the ground's spacing if finer (0.25 m on a 0.25 m ground), so a sample
//!    column stands on every one of the ground's vertices and the seam below is exact. A sample's
//!    value is rock over 0 and air at 0 or under, about how far it is into the rock (m). Where no
//!    brush has been a sample follows the heights: how far the ground's top is over it (`under_top`),
//!    so the rock is the ground's until it's carved; whole as the faces take it (`chunk_faces`), held
//!    within REACH steps either way as the brushes take it and keep what they make (`follows`). What
//!    the brushes changed is kept in chunks of SIDE^3 samples (`Samples`; NaN where a sample follows
//!    the heights), only those a brush has been in.
//!  - **Carve and Fill rock** (`brush`, play_editor_ground.rs's two brushes under "Caves"): a ball of
//!    the brush's radius round where it is (on the ground or the rock under the pointer, or a hook's
//!    point), each frame it's held: Carve takes the ball out of the rock (the rock's values as the
//!    stroke began and the ball's distance's, the least of the two), Fill rock puts it in (the
//!    greatest), the two blended over SMOOTH of the radius times the falloff (a smooth minimum, so a
//!    cave's mouth is rounded, none with no falloff), each sample moving at most the strength (m/s) a
//!    second toward that, so a stroke's balls come out of the rock at that speed, as one shape. Held
//!    still the brush takes its ball out and no more; the pointer's brush digs where it meets the rock,
//!    so held there it goes on deeper as the rock goes, and Fill rock builds toward the eye.
//!  - **The seam** (the product owner's aim: a round mouth in a hillside with the rock kept over it):
//!    the volume takes over whole cells of the ground (`Shape::taken`): a cell is the volume's once a
//!    brush has changed a sample on any column of its square, sides and corners included, and it
//!    isn't a hole (#692). There the volume's faces are drawn and met (`chunk_faces`: the cubes over
//!    taken cells alone), and the heights' two triangles are neither (arena.rs `take_cells`,
//!    play_editor_ground.rs `chunk_indices`, play_editor_paint.rs). On a side between a taken cell and
//!    one that isn't, no sample was changed (it's on the other cell's square too), so the samples
//!    there follow the heights and the rock's surface crosses that side along the heights' own edge,
//!    to rounding: down each sample column at the vertex's height (the ground's own vertex, or along
//!    its edge for a column between), and between them on the edge's straight line. The two meet with
//!    no gap and no overlap; the volume's corners along the edge are on it (T junctions, not gaps).
//!    The heights brushes leave a taken cell's corners alone (`Shape::frozen`), so the seam holds,
//!    and Cut leaves a taken cell whole (#692: a cave's rock has no hole); the rock is reshaped with
//!    Carve and Fill rock there. A hole's side of a taken cell is open as a hole's rim is (#692).
//!  - **Its faces** (`chunk_faces`, play_editor_cubes.rs's marching cubes): made a chunk at a time,
//!    SIDE cubes a side, so a brush's frame makes again only the chunks round the samples it changed
//!    (and every chunk over the cells it took or gave back), on THREADS threads when there are many
//!    (`each`: a big ball's frame; a big ball's samples too). Each chunk is drawn in the flat floor's
//!    material (the ground's checker, `FloorParts`): its texture laid on from above where a face
//!    faces up or down and wherever no brush changed a sample of its cube (the heights' own top round
//!    a mouth or over a tunnel, `RockFace`: as the ground's, `uv`), else from the side it faces most
//!    (FROM_ABOVE), in the same 2 m squares; lit by its samples' gradient, as smooth as the ground.
//!  - **Collision** (arena.rs `shape_volume`): each chunk's faces are terrain of the ground's material
//!    in the floor's arena, a body a chunk, met from the air's side alone (their winding), so a cave's
//!    floor is a floor, its walls walls and its ceiling a ceiling to the characters' sweep (arena.rs
//!    `WallSection`: a ceiling under the head stops a body), and the shots, the grenades (play_grenade.rs
//!    `into_rock`), the decals and the camera's wedge meet them as the ground. A character is put on a
//!    cave's floor where its place, or STEP_UP over it, is in the cave's air (play.rs `stand_y`, arena.rs
//!    `in_rock`), and a cave on a ground with a hole isn't the void (play_editor_edge.rs `deep_at`).
//!  - **Undo** (play_editor_select.rs's history): a stroke is a step (`Change::Rock`, the chunks it
//!    changed, before and after), and the ground made anew takes its rock with it (`Change::Remade`).
//!
//! **Not yet** (#653's other parts): its paint (part 3: a taken cell shows the checker, its paint not
//! drawn), its light and shadows inside (part 4: it's lit as the ground outside), the AI's routes
//! through it (part 5), and a map file keeping it (part 6: #188's file has the heights, the paint and
//! the holes; a saved map loses its rock). What a brush buries or leaves in the air stays where it is
//! (as a cut, #692).
//!
//! Test hooks: BF_EDITOR_GROUND's `carve` and `rock` words (play_editor_ground.rs `Op::read`), and
//! `brush,carve` / `brush,rock`. BF_TOOLS_LOG prints each stroke and step, BF_GROUND_LOG each frame of a
//! stroke (the samples it changed, the cells it took, its time) and what the volume's chunks and arena
//! took (their times: editor.md's "Its cost").

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::render::mesh::PrimitiveTopology;
use bevy::render::primitives::Aabb;
use bf_viewer::arena::GroundGrid;

use super::*;
use super::editor_cubes::{Block, Face};
use super::editor_ground::{join, Shape, Span, DEPTH_RANGE};

/// How far apart the volume's samples are at most (m): 0.5, or the ground's spacing where that's finer
/// (`Grid::of`). Half a metre is STEP_UP's step, a tunnel of 3 m six samples across and a body's 0.4 m
/// radius about one; a chunk of SIDE cubes is then 4 m a side, a brush's frame a few of them. A sample
/// column stands on each of the ground's vertices (its spacing is 0.25, 0.5, 1, 2 or 4 m, SPACINGS, each
/// a whole number of steps: on a 1 to 4 m ground 2 to 8 steps a cell, #693's bigger grounds), which the
/// seam needs (see the module's notes). The demo's choice: 0.25 m would be eight times the samples and
/// faces for what a character can't tell apart.
pub(super) const STEP: f32 = 0.5;

/// A chunk's side in cubes (and in samples it keeps, `Samples`): 8, 4 m at STEP. The demo's: what a
/// brush's frame makes again is a few chunks, each a mesh and an arena body.
pub(super) const SIDE: usize = 8;

/// A chunk's samples.
const SAMPLES: usize = SIDE * SIDE * SIDE;

/// How many layers of samples the grid keeps under the ground's lowest height and over its highest
/// (DEPTH_RANGE): 2, so its rock has a bottom and its air a top that no brush reaches (it changes no
/// sample on the grid's outer layers or columns, `brush`), and the rock is closed all round. The demo's.
const MARGIN: usize = 2;

/// How far (in steps) a sample's value reaches into the rock or the air as the brushes take it: they
/// take an unchanged sample's within that (`follows`) and keep theirs within it (`brush`). 4: deep rock
/// carves through in REACH steps over the strength (a second at the start's 2 m/s), and the samples'
/// gradient, which lights the rock, is taken over a step each way at the surface's corners
/// (play_editor_cubes.rs), so a changed sample's value is whole there up to about 70 degrees. The
/// faces take an unchanged sample's whole (`under_top`, #714's review): held, the heights' value on a
/// hillside steeper than 76 degrees (2 m in a step) was held between two sample columns, and the seam
/// and the faces there were off the heights' edge, by up to half a step on a tall cliff (a sample 2 m
/// into the rock beside one far over it: the crossing half way between them, not by the first). The
/// demo's.
const REACH: f32 = 4.0;

/// How far (in steps) outside the brush's ball and its blend a sample is changed (`brush`): 2, so the
/// samples a step either way of the new surface's corners, which its gradient (the lighting) is taken
/// from, are the ball's, and none further. Further out the ball's distance would only stand in for the
/// rock's own value: before #714's review the brush changed every sample the ball and its blend came
/// within REACH of (deep rock, held at REACH, took the ball's distance), which took cells and the
/// side-laid look out to 2 m round them; and on a steep hillside such a sample beside an unchanged one in
/// the air (the heights' value, straight down, more than the distance across) moves the face between them
/// off the hillside, by up to 12 cm across at 85 degrees. BAND makes that band about half as many faces
/// wide; nearest the mouth they move as much as before (viewer/docs/editor.md "Caves: the volume ground",
/// its limits). The demo's.
const BAND: f32 = 2.0;

/// The least change (m) a brush's frame makes to a sample that's kept (`brush`): less is none, so the
/// samples it only grazes don't take a cell over. The demo's.
const KEEP: f32 = 1e-4;

/// The share of the brush's radius its falloff blends the rock and the ball over (`brush`: the smooth
/// minimum's width is this times the radius times the falloff, FALLOFFS': 0.25 at the start's 50%).
/// The demo's: a cave's mouth rounded by about a quarter of its radius.
const SMOOTH: f32 = 0.5;

/// How much a face a brush made has to face up or down (its corners' normals' y, either way) to have
/// its texture laid on from above (`uv`), as the ground's is everywhere; a steeper one has it from the
/// side it faces most. (A face of the heights' own top, `RockFace::heights`, has it from above however
/// steep.) 0.35, 70 degrees from level: round a cave's mouth in a hillside up to that steep the faces
/// the brush reshaped have the hillside's look too, and only a cave's walls and the steepest faces are
/// laid on from the side. The first build's 0.5 showed the checker change round a mouth in a 61-degree
/// hillside, and a box of the hillside's own faces round it laid on from the side (#714's frames). The
/// demo's.
const FROM_ABOVE: f32 = 0.35;

/// A chunk's place, in chunks from the grid's least corner (x, y, z).
pub(super) type Key = (i32, i32, i32);

/// A chunk's samples (`Volume`): SIDE^3, x fastest, then z, then y (`Grid::chunk`); NaN where a sample
/// follows the heights. Shared between the ground and its steps' before and after until changed.
pub(super) type Samples = Arc<[f32; SAMPLES]>;

/// A box of samples (their places in the whole grid, least and greatest, both in): what a brush or a
/// step changed (`brush`, `put_back`), whose chunks are made again (`settle`).
pub(super) type Region = ([i32; 3], [i32; 3]);

/// The box holding both.
pub(super) fn join_region(a: Option<Region>, b: Region) -> Region {
    match a {
        Some((lo, hi)) => ([0, 1, 2].map(|i| lo[i].min(b.0[i])), [0, 1, 2].map(|i| hi[i].max(b.1[i]))),
        None => b,
    }
}

/// The volume's grid of samples over a ground (`of`): sample (0, 0, 0)'s place, how far apart they
/// are, how many of them a ground cell's side spans, and how many along x, y and z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    origin: Vec3,
    step: f32,
    per: usize,
    n: [usize; 3],
}

impl Grid {
    /// The grid over ground `g`: STEP apart, or `g`'s spacing where that's finer; its x and z the
    /// ground's own, a column on each vertex; from MARGIN steps under DEPTH_RANGE's least to MARGIN
    /// over its greatest.
    pub(super) fn of(g: &GroundGrid) -> Grid {
        let step = g.spacing.min(STEP);
        let per = (g.spacing / step).round().max(1.0) as usize;
        let side = g.cells as usize * per + 1;
        let rows = ((DEPTH_RANGE.1 - DEPTH_RANGE.0) / step).ceil() as usize + 2 * MARGIN + 1;
        let origin = Vec3::new(g.origin.x, GROUND + DEPTH_RANGE.0 - MARGIN as f32 * step, g.origin.y);
        Grid { origin, step, per, n: [side, rows, side] }
    }

    /// Sample `g`'s place in the world.
    fn at(&self, g: [i32; 3]) -> Vec3 {
        self.origin + Vec3::new(g[0] as f32, g[1] as f32, g[2] as f32) * self.step
    }

    /// `g` held to the grid.
    fn clamp(&self, g: [i32; 3]) -> [i32; 3] {
        [0, 1, 2].map(|i| g[i].clamp(0, self.n[i] as i32 - 1))
    }

    /// The chunk sample `g` is kept in and its place among the chunk's samples.
    fn chunk(g: [i32; 3]) -> (Key, usize) {
        let side = SIDE as i32;
        let k = g.map(|v| v.div_euclid(side));
        let l = g.map(|v| v.rem_euclid(side) as usize);
        ((k[0], k[1], k[2]), (l[1] * SIDE + l[2]) * SIDE + l[0])
    }

    /// How many chunks the grid has along x, y and z.
    fn chunks(&self) -> [i32; 3] {
        self.n.map(|n| n.div_ceil(SIDE) as i32)
    }

    /// The range of the ground's cells whose squares (columns `i per` to `(i + 1) per`, sides included)
    /// hold a column from `lo` to `hi` (both in), along one axis, held to the ground's `cells`.
    fn cells_round(&self, lo: i32, hi: i32, cells: usize) -> (usize, usize) {
        let per = self.per as i32;
        let first = ((lo + per - 1).div_euclid(per) - 1).max(0) as usize;
        let last = (hi.div_euclid(per)).clamp(0, cells as i32 - 1) as usize;
        (first, last)
    }
}

/// The volume ground's rock (see the module's notes): the samples the brushes changed, chunk by chunk
/// (`Samples`), and for each of the ground's cells whether one is on its square (`edited`, worked out
/// from them: `rescan`). Plain data, part of the ground's `Shape`; none, the rock is the ground's.
#[derive(Clone, Default)]
pub(super) struct Volume {
    chunks: HashMap<Key, Samples>,
    edited: Vec<bool>,
}

/// Two are the same rock when they keep the same samples, to the bit (NaN included): `edited` follows.
impl PartialEq for Volume {
    fn eq(&self, other: &Self) -> bool {
        self.chunks.len() == other.chunks.len()
            && self.chunks.iter().all(|(k, a)| other.chunks.get(k).is_some_and(|b| Arc::ptr_eq(a, b) || a.iter().zip(b.iter()).all(|(x, y)| x.to_bits() == y.to_bits())))
    }
}

/// How many chunks and cells, not every sample (a `Shape` in a test's failure, a step in a log).
impl std::fmt::Debug for Volume {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Volume {{ {} chunks, {} cells }}", self.chunks.len(), self.edited.iter().filter(|e| **e).count())
    }
}

impl Volume {
    /// Whether no brush has changed it: the ground is its heights alone.
    pub(super) fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    /// Whether a sample on ground cell `k`'s square (`j cells + i`) has been changed (`rescan`).
    pub(super) fn edited(&self, k: usize) -> bool {
        self.edited.get(k).copied().unwrap_or(false)
    }

    /// Its chunks as they are, for a stroke's before (`changes`): shared, not copied.
    pub(super) fn snapshot(&self) -> HashMap<Key, Samples> {
        self.chunks.clone()
    }

    /// The chunks that differ from `was` (a stroke's before): each as it was and as it is (None: it had
    /// none), in the chunks' order. Its step's (`Chunks`).
    pub(super) fn changes(&self, was: &HashMap<Key, Samples>) -> (Chunks, Chunks) {
        let keys: BTreeSet<Key> = was.keys().chain(self.chunks.keys()).copied().collect();
        let (mut before, mut after) = (vec![], vec![]);
        for k in keys {
            let (a, b) = (was.get(&k), self.chunks.get(&k));
            if a.zip(b).is_some_and(|(a, b)| Arc::ptr_eq(a, b)) {
                continue;
            }
            before.push((k, a.cloned()));
            after.push((k, b.cloned()));
        }
        (Chunks(before), Chunks(after))
    }

    /// Whether each cell of `ground` from the columns `lo` to `hi` (x, z, both in) round has a changed
    /// sample on its square, sides and corners included (`edited`); the box of cells whose flag changed,
    /// if any. With no flags yet for this ground, every cell's.
    fn rescan(&mut self, ground: &GroundGrid, grid: &Grid, lo: [i32; 2], hi: [i32; 2]) -> Option<Span> {
        let n = ground.cells as usize;
        if n == 0 {
            return None;
        }
        let (mut lo, mut hi) = (lo, hi);
        if self.edited.len() != n * n {
            self.edited = vec![false; n * n];
            (lo, hi) = ([0, 0], [grid.n[0] as i32 - 1, grid.n[2] as i32 - 1]);
        }
        let per = grid.per;
        let ((i0, i1), (j0, j1)) = (grid.cells_round(lo[0], hi[0], n), grid.cells_round(lo[1], hi[1], n));
        if i0 > i1 || j0 > j1 {
            return None;
        }
        // (which columns of those cells' squares have a changed sample)
        let (a0, a1, c0, c1) = ((i0 * per) as i32, ((i1 + 1) * per) as i32, (j0 * per) as i32, ((j1 + 1) * per) as i32);
        let w = (a1 - a0 + 1) as usize;
        let mut column = vec![false; w * (c1 - c0 + 1) as usize];
        let side = SIDE as i32;
        for (key, s) in &self.chunks {
            let (ka, kc) = (key.0 * side, key.2 * side);
            if ka > a1 || ka + side - 1 < a0 || kc > c1 || kc + side - 1 < c0 {
                continue;
            }
            for lz in 0..SIDE {
                for lx in 0..SIDE {
                    let (a, c) = (ka + lx as i32, kc + lz as i32);
                    if a < a0 || a > a1 || c < c0 || c > c1 {
                        continue;
                    }
                    if (0..SIDE).any(|ly| !s[(ly * SIDE + lz) * SIDE + lx].is_nan()) {
                        column[(c - c0) as usize * w + (a - a0) as usize] = true;
                    }
                }
            }
        }
        let mut changed: Option<Span> = None;
        for j in j0..=j1 {
            for i in i0..=i1 {
                let e = (0..=per).any(|dc| (0..=per).any(|da| column[((j - j0) * per + dc) * w + (i - i0) * per + da]));
                let k = j * n + i;
                if self.edited[k] != e {
                    self.edited[k] = e;
                    changed = Some(join(changed, ((i, j), (i, j))));
                }
            }
        }
        changed
    }
}

/// The chunks a step changed, each as it was or will be (None: none kept), in the chunks' order
/// (play_editor_ground.rs `Change::Rock`); how many, not every sample, in a log.
#[derive(Clone)]
pub(super) struct Chunks(pub(super) Vec<(Key, Option<Samples>)>);

impl std::fmt::Debug for Chunks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} chunks", self.0.len())
    }
}

/// The ground's height over sample column (a, c): its vertex's own where the column is on one, else
/// its triangles' (`GroundGrid::height_at`; on a cell's side, the side's straight line). A hole's
/// cells keep their heights (#692), which the rock round them follows.
fn column_height(shape: &Shape, grid: &Grid, a: i32, c: i32) -> f32 {
    let per = grid.per as i32;
    let side = shape.grid.side();
    if a % per == 0 && c % per == 0 {
        let (i, j) = ((a / per) as usize, (c / per) as usize);
        if i < side && j < side {
            return shape.heights[j * side + i];
        }
    }
    let p = grid.at([a, 0, c]);
    shape.grid.height_at(&shape.heights, &[], p.x, p.z).unwrap_or(GROUND)
}

/// Sample `g`'s value where no brush has changed it, as the faces take it (`chunk_faces`; see the
/// module's notes): how far the ground's top `h` over its column is over it (m), whole, so between two
/// such samples the faces cross a cube's edge on the heights' own straight line there, at any slope
/// (the seam), and their gradient is the heights' slope. A changed one's is its chunk's (`Samples`).
fn under_top(grid: &Grid, g: [i32; 3], h: f32) -> f32 {
    h - grid.at(g).y
}

/// Sample `g`'s value where no brush has changed it as the brushes take it (`brush`): `under_top` held
/// within REACH steps, so deep rock carves through in that many steps over the strength.
fn follows(grid: &Grid, g: [i32; 3], h: f32) -> f32 {
    let reach = REACH * grid.step;
    under_top(grid, g, h).clamp(-reach, reach)
}

/// The least of `a` and `b`, blended over `k` where they're within it of each other (a polynomial
/// smooth minimum); the plain least for no `k`.
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// What a frame of Carve or Fill rock does (`brush`): whether it fills, its radius (m), how far it
/// moves the rock's surface at most this frame (m: the strength times the frame's time) and its
/// falloff (play_editor_ground.rs FALLOFFS).
pub(super) struct Rule {
    pub(super) fill: bool,
    pub(super) radius: f32,
    pub(super) amount: f32,
    pub(super) falloff: f32,
}

/// What a frame of Carve or Fill rock changed: the box of samples, how many, and the box of the
/// ground's cells it took over or gave back (`Volume::rescan`), if any.
pub(super) struct Done {
    pub(super) samples: Option<Region>,
    pub(super) count: usize,
    pub(super) cells: Option<Span>,
}

/// A frame of Carve or Fill rock `rule` at `at` on `shape`'s rock (see the module's notes): each sample
/// within the ball's radius, its blend and BAND steps of it, but the grid's outer layers and columns, moved
/// toward the rock as the stroke began (`was`, its chunks then: `Volume::snapshot`) without the ball
/// (Carve) or with it (Fill rock), blended, by `amount` at most, and never back: a value goes down
/// (Carve) or up (Fill rock) alone. One it moves by KEEP or more is kept. Then the cells round what it
/// changed looked at again (`rescan`). The blend is with the rock as the stroke began, not as the last
/// frame left it: the smooth minimum is under the plain one where the two are near (by up to a
/// quarter of its width), so taken again each frame against the frame before's (#714's first build)
/// it ate on into the rock as the ball came near: a tunnel carved with a 1.9 m ball had its floor 0.2
/// m under the ball's (where Tex stood in it), and a chamber's 3 m ball carved in it 0.75 m (where a
/// grenade came to rest). The least over frames of a smooth minimum against the same rock is the
/// smooth minimum of the least, so a stroke's balls are blended with the rock once, as one shape.
pub(super) fn brush(shape: &mut Shape, was: &HashMap<Key, Samples>, at: Vec3, rule: &Rule) -> Done {
    let mut done = Done { samples: None, count: 0, cells: None };
    if shape.grid.cells == 0 || !at.is_finite() {
        return done;
    }
    let grid = Grid::of(&shape.grid);
    let (reach, band) = (REACH * grid.step, BAND * grid.step);
    let k = SMOOTH * rule.radius * rule.falloff;
    let far = rule.radius + band + k;
    let f = (at - grid.origin) / grid.step;
    let lo = [f.x, f.y, f.z].map(|v| (v - far / grid.step).floor() as i32);
    let hi = [f.x, f.y, f.z].map(|v| (v + far / grid.step).ceil() as i32);
    let lo = [0, 1, 2].map(|i| lo[i].max(1));
    let hi = [0, 1, 2].map(|i| hi[i].min(grid.n[i] as i32 - 2));
    if (0..3).any(|i| lo[i] > hi[i]) {
        return done;
    }
    // (the heights over the box's columns, once each)
    let w = (hi[0] - lo[0] + 1) as usize;
    let heights: Vec<f32> = (lo[2]..=hi[2]).flat_map(|c| (lo[0]..=hi[0]).map(move |a| (a, c))).map(|(a, c)| column_height(shape, &grid, a, c)).collect();
    // (a chunk at a time, on threads for a big ball (`each`): its samples as they are and as the stroke
    // began looked up once, and a chunk kept only where a sample of it changes; the chunks' changes, how
    // many and their box, then put in in the chunks' order)
    let side = SIDE as i32;
    let (klo, khi) = (lo.map(|v| v.div_euclid(side)), hi.map(|v| v.div_euclid(side)));
    let keys: Vec<Key> = (klo[2]..=khi[2]).flat_map(|kz| (klo[1]..=khi[1]).flat_map(move |ky| (klo[0]..=khi[0]).map(move |kx| (kx, ky, kz)))).collect();
    let rock = &shape.volume.chunks;
    let made = each(&keys, BRUSH_ALONE, |key| {
        let base = [key.0 * side, key.1 * side, key.2 * side];
        let (now, then) = (rock.get(&key), was.get(&key));
        let mut made: Option<(Box<[f32; SAMPLES]>, usize, Region)> = None;
        for c in base[2].max(lo[2])..=(base[2] + side - 1).min(hi[2]) {
            for a in base[0].max(lo[0])..=(base[0] + side - 1).min(hi[0]) {
                let h = heights[(c - lo[2]) as usize * w + (a - lo[0]) as usize];
                for b in base[1].max(lo[1])..=(base[1] + side - 1).min(hi[1]) {
                    let g = [a, b, c];
                    let p = grid.at(g);
                    // (past the blend and BAND steps, the ball is too far from a sample for it to be at the
                    // new surface's corners or in their gradient: it's left as it is, filling or carving)
                    let ball = p.distance(at) - rule.radius;
                    if ball - k > band {
                        continue;
                    }
                    let i = ((b - base[1]) as usize * SIDE + (c - base[2]) as usize) * SIDE + (a - base[0]) as usize;
                    let kept = |s: Option<&Samples>| s.map(|s| s[i]).filter(|v| !v.is_nan()).unwrap_or_else(|| follows(&grid, g, h));
                    let (old, first) = (kept(now), kept(then));
                    let new = if rule.fill {
                        old.max(-smooth_min(-first, ball, k)).min(old + rule.amount)
                    } else {
                        old.min(smooth_min(first, ball, k)).max(old - rule.amount)
                    }.clamp(-reach, reach);
                    if (new - old).abs() >= KEEP {
                        let m = made.get_or_insert_with(|| (Box::new(now.map_or([f32::NAN; SAMPLES], |s| **s)), 0, (g, g)));
                        m.0[i] = new;
                        m.1 += 1;
                        m.2 = join_region(Some(m.2), (g, g));
                    }
                }
            }
        }
        made
    });
    for (key, m) in keys.into_iter().zip(made) {
        if let Some((samples, count, region)) = m {
            shape.volume.chunks.insert(key, Arc::from(samples));
            done.count += count;
            done.samples = Some(join_region(done.samples, region));
        }
    }
    if let Some((lo, hi)) = done.samples {
        done.cells = shape.volume.rescan(&shape.grid, &grid, [lo[0], lo[2]], [hi[0], hi[2]]);
    }
    done
}

/// A step's chunks put in `shape`'s rock as `chunks` has them (`Change::Rock`'s before or after, an undo
/// or a redo): each kept, or taken out where it had none; what that changed, as `brush` says it.
pub(super) fn put_back(shape: &mut Shape, chunks: &Chunks) -> Done {
    let mut done = Done { samples: None, count: 0, cells: None };
    if shape.grid.cells == 0 {
        return done;
    }
    let grid = Grid::of(&shape.grid);
    let side = SIDE as i32;
    for (key, samples) in &chunks.0 {
        match samples {
            Some(s) => shape.volume.chunks.insert(*key, s.clone()),
            None => shape.volume.chunks.remove(key),
        };
        let lo = [key.0 * side, key.1 * side, key.2 * side];
        done.samples = Some(join_region(done.samples, (lo, lo.map(|v| v + side - 1))));
        done.count += 1;
    }
    if let Some((lo, hi)) = done.samples {
        let (lo, hi) = (grid.clamp(lo), grid.clamp(hi));
        done.cells = shape.volume.rescan(&shape.grid, &grid, [lo[0], lo[2]], [hi[0], hi[2]]);
    }
    done
}

/// A face of the rock (`chunk_faces`): its corners and normals (play_editor_cubes.rs `Face`), and
/// whether every sample of its cube follows the heights (no brush changed one: the ground's own top,
/// round a cave's mouth or over a tunnel), whose texture is laid on as the heights' is (`uv`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RockFace {
    pub(super) face: Face,
    pub(super) heights: bool,
}

/// The faces of chunk `key` of `shape`'s rock (see the module's notes): its cubes (SIDE a side from
/// `key` times SIDE, cut to the grid) over the ground's cells the volume has taken (`Shape::taken`),
/// by marching cubes (play_editor_cubes.rs `mesh`) over its samples and one more round them (from the
/// 27 chunks round it, looked up once), each with whether its cube's samples all follow the heights
/// (`RockFace`). None where it has no cube over a taken cell, with no changed sample in or round it
/// where the ground's heights over it are more than a step clear of it, and where its samples are all
/// rock or all air.
pub(super) fn chunk_faces(shape: &Shape, grid: &Grid, key: Key) -> Vec<RockFace> {
    let side = SIDE as i32;
    let base = [key.0 * side, key.1 * side, key.2 * side];
    let cubes = [0, 1, 2].map(|i| (base[i].max(0), (base[i] + side).min(grid.n[i] as i32 - 1)));
    if cubes.iter().any(|(lo, hi)| lo >= hi) {
        return vec![];
    }
    let n = shape.grid.cells as usize;
    let cell = |a: i32| (a as usize / grid.per).min(n - 1);
    let any_taken = (cubes[2].0..cubes[2].1).any(|c| (cubes[0].0..cubes[0].1).any(|a| shape.taken(cell(a), cell(c))));
    if !any_taken {
        return vec![];
    }
    // (the block: the chunk's cubes' corners and one more each way, for the gradient)
    let dims = [SIDE + 3; 3];
    let first = base.map(|v| v - 1);
    let heights: Vec<f32> = (0..dims[2]).flat_map(|rz| (0..dims[0]).map(move |rx| (rx, rz)))
        .map(|(rx, rz)| {
            let g = grid.clamp([first[0] + rx as i32, 0, first[2] + rz as i32]);
            column_height(shape, grid, g[0], g[2])
        }).collect();
    // (the chunks round it, dx fastest, then dy, then dz: the block's samples are in them)
    let near: Vec<Option<&Samples>> = (0..27).map(|n: i32| shape.volume.chunks.get(&(key.0 + n % 3 - 1, key.1 + n / 3 % 3 - 1, key.2 + n / 9 - 1))).collect();
    if near.iter().all(Option::is_none) {
        let (low, high) = heights.iter().fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        let (bottom, top) = (grid.at(grid.clamp(first)).y, grid.at(grid.clamp(first.map(|v| v + dims[0] as i32 - 1))).y);
        if low > top + grid.step || high < bottom - grid.step {
            return vec![];
        }
    }
    let mut values = vec![0.0f32; dims[0] * dims[1] * dims[2]];
    let mut changed = vec![false; values.len()];
    for ry in 0..dims[1] {
        for rz in 0..dims[2] {
            for rx in 0..dims[0] {
                // (a sample's chunk is this one or one beside it, the grid's own held to it)
                let g = grid.clamp([first[0] + rx as i32, first[1] + ry as i32, first[2] + rz as i32]);
                let (k, l) = Grid::chunk(g);
                let n = ((k.2 - key.2 + 1) * 9 + (k.1 - key.1 + 1) * 3 + (k.0 - key.0 + 1)) as usize;
                let h = heights[rz * dims[0] + rx];
                let at = Block::index(dims, [rx, ry, rz]);
                match near[n].map(|s| s[l]).filter(|v| !v.is_nan()) {
                    Some(v) => (values[at], changed[at]) = (v, true),
                    None => values[at] = under_top(grid, g, h),
                }
            }
        }
    }
    if values.iter().all(|v| *v > 0.0) || values.iter().all(|v| *v <= 0.0) {
        return vec![];
    }
    let range = |i: usize| (cubes[i].0 - first[i]) as usize..(cubes[i].1 - first[i]) as usize;
    let mut out = vec![];
    let corner = grid.at(first);
    super::editor_cubes::mesh(&Block { values: &values, dims }, [range(0), range(1), range(2)],
                              |rx, rz| shape.taken(cell(first[0] + rx as i32), cell(first[2] + rz as i32)),
                              |r| grid.at([first[0] + r[0] as i32, first[1] + r[1] as i32, first[2] + r[2] as i32]), &mut out);
    // (a face's cube: the one its middle is in, its corners on the cube's edges)
    out.into_iter().map(|face| {
        let mid = (face.v[0] + face.v[1] + face.v[2]) / 3.0;
        let r: [usize; 3] = ((mid - corner) / grid.step).floor().to_array().map(|v| v.max(0.0) as usize);
        let r = [0, 1, 2].map(|i| r[i].min(dims[i] - 2));
        let heights = (0..8).all(|c| !changed[Block::index(dims, [r[0] + (c & 1), r[1] + (c >> 1 & 1), r[2] + (c >> 2 & 1)])]);
        RockFace { face, heights }
    }).collect()
}

/// A face's texture coordinates (see the module's notes): from above, (x, z) across the flat floor's
/// plane as the ground's (play_editor_ground.rs `floor_uv`: FLOOR_SIZE from its least corner, which the
/// floor's material repeats in 2 m squares), where its cube's samples all follow the heights (the
/// ground's own top: laid on as the heights' beside it, however steep) or it faces up or down by
/// FROM_ABOVE or more; else (z, y) or (x, y) the same way, from the side it faces most. Which way it
/// faces is its corners' normals' (the samples' gradient), not its own: a thin face's own is any way,
/// and its neighbours' are much the same, so the change of side runs along whole rows of faces.
fn uv(f: &RockFace) -> [[f32; 2]; 3] {
    let n = (f.face.n[0] + f.face.n[1] + f.face.n[2]).normalize_or(Vec3::Y);
    let across = |a: f32, b: f32| [a / FLOOR_SIZE + 0.5, b / FLOOR_SIZE + 0.5];
    let above = f.heights || n.y.abs() >= FROM_ABOVE;
    f.face.v.map(|p| if above { across(p.x, p.z) } else if n.x.abs() >= n.z.abs() { across(p.z, p.y) } else { across(p.x, p.y) })
}

/// A chunk's mesh from its faces (each its own three corners, so a face's texture is laid on its own
/// way, `uv`), and its box.
fn chunk_mesh(faces: &[RockFace]) -> (Mesh, Aabb) {
    let (mut pos, mut nor, mut tex) = (Vec::with_capacity(faces.len() * 3), Vec::with_capacity(faces.len() * 3), Vec::with_capacity(faces.len() * 3));
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for f in faces {
        for (k, t) in uv(f).into_iter().enumerate() {
            let (v, n) = (f.face.v[k], f.face.n[k]);
            pos.push(v.to_array());
            nor.push(n.to_array());
            tex.push(t);
            (lo, hi) = (lo.min(v), hi.max(v));
        }
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, tex);
    (mesh, Aabb::from_min_max(lo, hi))
}

/// A drawn chunk of the rock: its entity and mesh, and the faces it has (`settle` makes again only
/// what changed).
struct Piece {
    entity: Entity,
    mesh: Handle<Mesh>,
    faces: Vec<RockFace>,
}

/// The rock's drawing (in play_editor_ground.rs's `Ground`): its chunks with faces.
#[derive(Default)]
pub(super) struct Drawn {
    pieces: HashMap<Key, Piece>,
}

/// What `settle` did: how many chunks it made again, how many faces they have, and how many changed in
/// the arena; and the time (ms) its faces took (`faces_of`) and the arena's change (`Arena::take_ground`,
/// `Arena::shape_volume`).
pub(super) struct Settled {
    pub(super) chunks: usize,
    pub(super) faces: usize,
    pub(super) met: usize,
    pub(super) faces_ms: f32,
    pub(super) arena_ms: f32,
}

/// How many threads at most share a big frame's chunks (`each`: their faces, `faces_of`, and a big
/// brush's samples, `brush`). The demo's: 8 of the 20 of the machine the numbers in editor.md's caves
/// section were taken on (an i5-13600KF).
const THREADS: usize = 8;

/// Up to how many chunks a frame's faces are made on this thread alone (`faces_of`): a small brush's
/// frame (a 2 m ball's is about 30 chunks) costs less than the threads' start. The demo's.
const ALONE: usize = 48;

/// Up to how many chunks a brush's frame goes through on this thread alone (`brush`): a chunk's
/// samples cost less than its faces (an 8 m ball's frame, about 220 chunks, took 0.6 ms). The demo's.
const BRUSH_ALONE: usize = 512;

/// `work` done on each of `keys`' chunks, its results in their order: on up to THREADS threads, each
/// taking the next chunk, when there are more than `alone` of them, else here. The same either way,
/// as `work` reads its chunk and the ones round it alone.
fn each<T: Send>(keys: &[Key], alone: usize, work: impl Fn(Key) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, THREADS);
    if keys.len() <= alone || threads == 1 {
        return keys.iter().map(|k| work(*k)).collect();
    }
    let next = AtomicUsize::new(0);
    let mut out: Vec<Option<T>> = (0..keys.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(key) = keys.get(i) else { break };
                mine.push((i, work(*key)));
            }
            mine
        })).collect();
        for w in workers {
            // (a worker that stopped stops this, as the work would have here)
            for (i, r) in w.join().unwrap_or_else(|e| std::panic::resume_unwind(e)) {
                out[i] = Some(r);
            }
        }
    });
    out.into_iter().map(|r| r.expect("every chunk taken by a worker")).collect()
}

/// The faces of each of `keys`' chunks (`chunk_faces`), in their order: on threads when there are more
/// than ALONE (a big brush's frame, the ground made anew), else here (`each`).
fn faces_of(shape: &Shape, grid: &Grid, keys: &[Key]) -> Vec<Vec<RockFace>> {
    each(keys, ALONE, |key| chunk_faces(shape, grid, key))
}

/// The chunks to make again (`settle`), in their order: every chunk over the cells of `cells` (whose
/// taken flags or heights changed: all its layers), and those round the samples of `samples` (the ones
/// whose cubes or gradient take them in).
fn chunks_over(grid: &Grid, cells: Option<Span>, samples: Option<Region>) -> BTreeSet<Key> {
    let mut keys = BTreeSet::new();
    let count = grid.chunks();
    let side = SIDE as i32;
    let per = grid.per as i32;
    let mut add = |lo: [i32; 3], hi: [i32; 3]| {
        let (lo, hi) = (lo.map(|v| v.div_euclid(side)), hi.map(|v| v.div_euclid(side)));
        for x in lo[0].max(0)..=hi[0].min(count[0] - 1) {
            for y in lo[1].max(0)..=hi[1].min(count[1] - 1) {
                for z in lo[2].max(0)..=hi[2].min(count[2] - 1) {
                    keys.insert((x, y, z));
                }
            }
        }
    };
    if let Some((lo, hi)) = cells {
        add([lo.0 as i32 * per - 1, 0, lo.1 as i32 * per - 1], [(hi.0 as i32 + 1) * per, grid.n[1] as i32, (hi.1 as i32 + 1) * per]);
    }
    if let Some((lo, hi)) = samples {
        add(lo.map(|v| v - 2), hi.map(|v| v + 1));
    }
    keys
}

/// The rock's arena and drawing (play_editor_ground.rs `draw_ground`, after the ground's): with the
/// ground made anew (`remade`), every chunk's drawing taken away, then, with rock, the cells it takes
/// taken in the arena (arena.rs `take_ground`) and every chunk over them made (`chunk_faces`); else the
/// cells of `cells` (whose holes or taken flags changed) taken or given back in the arena, and the
/// chunks over them, over the cells round the vertices of `heights` that are the volume's, and round
/// the samples of `samples` made again: each drawn, its drawing changed or taken away, and its faces
/// put in the arena (arena.rs `shape_volume`) where they changed. Drawn in `material` (the flat
/// floor's: none, not drawn). None if there was nothing to do.
#[allow(clippy::too_many_arguments)]
pub(super) fn settle(commands: &mut Commands, meshes: &mut Assets<Mesh>, material: Option<&Handle<StandardMaterial>>, drawn: &mut Drawn, shape: Option<&Shape>,
                     remade: bool, cells: Option<Span>, heights: Option<Span>, samples: Option<Region>) -> Option<Settled> {
    if remade {
        for (_, p) in drawn.pieces.drain() {
            commands.entity(p.entity).despawn();
        }
    }
    let shape = shape?;
    let n = shape.grid.cells as usize;
    if n == 0 || (shape.volume.is_empty() && drawn.pieces.is_empty() && !(cells.is_some() && world::arena().is_some_and(|a| a.has_volume()))) {
        return None;
    }
    if !remade && cells.is_none() && samples.is_none() && heights.is_none() {
        return None;
    }
    let grid = Grid::of(&shape.grid);
    let taken = shape.taken_flags();
    let cells = if remade {
        // (every cell the volume has taken)
        (0..n * n).filter(|&k| taken[k]).map(|k| ((k % n, k / n), (k % n, k / n))).reduce(|a, b| join(Some(a), b))
    } else {
        // (and the cells round the vertices whose heights changed that the volume has: a pool's dig there)
        let sculpted = heights.map(|(lo, hi)| ((lo.0.saturating_sub(1), lo.1.saturating_sub(1)), (hi.0.min(n - 1), hi.1.min(n - 1))))
            .filter(|&((i0, j0), (i1, j1))| (j0..=j1).any(|j| (i0..=i1).any(|i| taken[j * n + i])));
        match (cells, sculpted) {
            (Some(c), Some(s)) => Some(join(Some(c), s)),
            (c, s) => c.or(s),
        }
    };
    let mut done = Settled { chunks: 0, faces: 0, met: 0, faces_ms: 0.0, arena_ms: 0.0 };
    let clock = std::time::Instant::now();
    if let Some((lo, hi)) = cells {
        world::Arena::take_ground(&taken, lo, hi);
    }
    done.arena_ms = clock.elapsed().as_secs_f32() * 1000.0;
    let keys: Vec<Key> = chunks_over(&grid, cells, if remade { None } else { samples }).into_iter().collect();
    let clock = std::time::Instant::now();
    let made = faces_of(shape, &grid, &keys);
    done.faces_ms = clock.elapsed().as_secs_f32() * 1000.0;
    let mut met = vec![];
    for (key, faces) in keys.into_iter().zip(made) {
        done.chunks += 1;
        done.faces += faces.len();
        let old = drawn.pieces.get(&key);
        if old.is_none_or(|p| p.faces.len() != faces.len() || p.faces.iter().zip(&faces).any(|(a, b)| a.face.v != b.face.v)) && (old.is_some() || !faces.is_empty()) {
            met.push((key, faces.iter().map(|f| f.face.v).collect::<Vec<_>>()));
        }
        if old.is_some_and(|p| p.faces == faces) || (old.is_none() && faces.is_empty()) {
            continue;
        }
        match (drawn.pieces.get_mut(&key), faces.is_empty()) {
            (Some(_), true) => {
                if let Some(p) = drawn.pieces.remove(&key) {
                    commands.entity(p.entity).despawn();
                }
            }
            (Some(p), false) => {
                let (mesh, aabb) = chunk_mesh(&faces);
                if let Some(m) = meshes.get_mut(&p.mesh) {
                    *m = mesh;
                }
                commands.entity(p.entity).insert(aabb);
                p.faces = faces;
            }
            (None, _) => {
                let Some(material) = material else { continue };
                let (mesh, aabb) = chunk_mesh(&faces);
                let h = meshes.add(mesh);
                let entity = commands.spawn((Name::new("editor volume ground"), Mesh3d(h.clone()), MeshMaterial3d(material.clone()), Transform::IDENTITY, aabb)).id();
                drawn.pieces.insert(key, Piece { entity, mesh: h, faces });
            }
        }
    }
    done.met = met.len();
    if !met.is_empty() {
        let clock = std::time::Instant::now();
        world::Arena::shape_volume(&met);
        done.arena_ms += clock.elapsed().as_secs_f32() * 1000.0;
    }
    Some(done)
}

/// The rock brushes' mark (play_editor_ground.rs `ground_tool`, in place of the ground brushes' rings):
/// the ball the brush takes out or puts in, `radius` m round `at`, in `color`.
pub(super) fn mark(gizmos: &mut Gizmos, at: Vec3, radius: f32, color: Color) {
    gizmos.sphere(bevy::math::Isometry3d::from_translation(at), radius, color);
}

/// The lowest face of the rock over a body standing at `at` (x, z) with `radius` (#714): straight up
/// from `from` (a height in the cave's air, the body's middle), at its axis and at four points round
/// it, the first face each ray meets from the air's side within `reach` (`Arena::ray_rock`: a cave's
/// ceiling, an overhang's underside; a ray starting in the rock meets none), the lowest of them. What a
/// body's rise stops under (play.rs `under_rock`) and the follow camera's eye is held under
/// (play_camera.rs). None with no volume ground or no face met: the heights and the levels have no
/// ceiling the rise is held by, as before.
pub(super) fn ceiling_over(a: &world::Arena, at: Vec2, radius: f32, from: f32, reach: f32) -> Option<f32> {
    if !a.has_volume() || reach <= 0.0 {
        return None;
    }
    let round = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
    let points = if radius > 0.0 { &round[..] } else { &round[..1] };
    points.iter().filter_map(|d| a.ray_rock(Vec3::new(at.x + d.x * radius, from, at.y + d.y * radius), Vec3::Y, reach).map(|(t, _)| from + t))
        .reduce(f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat ground 16 m at 0.5 m (32 cells a side) with a hill `top` m high in a ring `r` m round
    /// its middle, sloping down to the floor over 2 m.
    fn hill(top: f32, r: f32) -> Shape {
        let mut s = Shape::flat(16.0, 0.5);
        let side = s.grid.side();
        for j in 1..side - 1 {
            for i in 1..side - 1 {
                let p = s.grid.point(i, j, 0.0);
                let d = Vec2::new(p.x, p.z).length();
                s.heights[j * side + i] = GROUND + top * ((r + 2.0 - d) / 2.0).clamp(0.0, 1.0);
            }
        }
        s
    }

    /// One stroke of Carve (or Fill rock) on `shape` along a line, `frames` frames of 0.5 m each.
    fn stroke(shape: &mut Shape, fill: bool, from: Vec3, to: Vec3, radius: f32, frames: usize) {
        let was = shape.volume.snapshot();
        for k in 0..=frames {
            let at = from.lerp(to, k as f32 / frames as f32);
            brush(shape, &was, at, &Rule { fill, radius, amount: 0.5, falloff: 0.5 });
        }
    }

    /// One stroke of Carve on `shape` along a line.
    fn carve(shape: &mut Shape, from: Vec3, to: Vec3, radius: f32, frames: usize) {
        stroke(shape, false, from, to, radius, frames);
    }

    /// Every face of every chunk of `shape`'s rock, and its arena (the flat floor's, ending at the
    /// ground, with the rock put in as `settle` puts it in the shared one).
    fn faces_and_arena(shape: &Shape) -> (Vec<RockFace>, world::Arena) {
        let grid = Grid::of(&shape.grid);
        let count = grid.chunks();
        let mut faces = vec![];
        let mut chunks = vec![];
        for x in 0..count[0] {
            for y in 0..count[1] {
                for z in 0..count[2] {
                    let f = chunk_faces(shape, &grid, (x, y, z));
                    chunks.push(((x, y, z), f.iter().map(|f| f.face.v).collect::<Vec<_>>()));
                    faces.extend(f);
                }
            }
        }
        let a = world::Arena::ending_at_ground(shape.grid, &shape.heights, GROUND).with_holes(&shape.holes).with_volume(&shape.taken_flags(), &chunks);
        (faces, a)
    }

    /// Carving takes over the cells round what it changed, and no more: a tunnel through a hill takes
    /// the cells its ball and blend reach, the hill's far side is the heights' still.
    #[test]
    fn carving_takes_the_cells_round_it() {
        let mut s = hill(4.0, 4.0);
        assert!(s.volume.is_empty() && !s.taken(16, 16));
        carve(&mut s, Vec3::new(-7.0, GROUND + 1.0, 0.0), Vec3::new(0.0, GROUND + 1.0, 0.0), 1.0, 20);
        assert!(!s.volume.is_empty());
        let (i, j) = s.grid.cell_at(-3.0, 0.0).unwrap();
        assert!(s.taken(i, j));
        let (i, j) = s.grid.cell_at(3.0, 6.0).unwrap();
        assert!(!s.taken(i, j), "far from the tunnel");
        // (the heights brushes leave a taken cell's corners alone)
        let (i, j) = s.grid.cell_at(-3.0, 0.0).unwrap();
        assert!(s.frozen(i, j) && s.frozen(i + 1, j + 1));
    }

    /// The open edges of `shape`'s rock (an edge of its faces no other face of it has, run the other way):
    /// each is on the side of a taken cell beside one that isn't, along x or z, with its ends on the
    /// heights' edge there (the seam: asserted); how many.
    fn seam(shape: &Shape) -> usize {
        let (faces, _) = faces_and_arena(shape);
        assert!(faces.len() > 200);
        let key = |p: Vec3| p.to_array().map(f32::to_bits);
        let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
        for f in &faces {
            for k in 0..3 {
                let (a, b) = (key(f.face.v[k]), key(f.face.v[(k + 1) % 3]));
                *edges.entry((a, b)).or_default() += 1;
                *edges.entry((b, a)).or_default() -= 1;
            }
        }
        let mut seam = 0;
        for ((a, b), count) in edges {
            if count <= 0 {
                continue;
            }
            // (an open edge: on a side of a taken cell, along x or z, at the heights' edge there)
            let (a, b) = (Vec3::from_array(a.map(f32::from_bits)), Vec3::from_array(b.map(f32::from_bits)));
            let mid = (a + b) * 0.5;
            let on = |v: f32, o: f32| ((v - o) / shape.grid.spacing).fract().abs() < 1e-3 || ((v - o) / shape.grid.spacing).fract().abs() > 1.0 - 1e-3;
            assert!(on(mid.x, shape.grid.origin.x) || on(mid.z, shape.grid.origin.y), "an open edge inside a cell: {a} {b}");
            for p in [a, b] {
                let h = shape.grid.height_at(&shape.heights, &[], p.x, p.z).unwrap();
                assert!((p.y - h).abs() < 1e-3, "an open edge off the heights' edge: {p} (the heights {h})");
            }
            seam += 1;
        }
        seam
    }

    /// The rock's faces close round it with the heights' cells round them: every edge of the volume's
    /// faces is another of its faces' (run the other way), or on the side of a taken cell beside one
    /// that isn't, where it lies on that cell's edge of the heights (the seam).
    #[test]
    fn the_seam_is_the_heights_edge() {
        let mut s = hill(4.0, 4.0);
        carve(&mut s, Vec3::new(-7.0, GROUND + 1.2, 0.0), Vec3::new(1.0, GROUND + 1.2, 0.0), 1.2, 24);
        assert!(seam(&s) > 10, "the volume meets the heights somewhere");
    }

    /// The same in a hillside steeper than 76 degrees (an 80-degree one, 12 m over 2 m: 3 m a step),
    /// where an unchanged sample's value held within REACH as the faces took it put the seam off the
    /// heights' edge (#714's review: the faces take it whole, `under_top`).
    #[test]
    fn the_seam_is_the_heights_edge_in_a_cliff() {
        let mut s = hill(12.0, 4.0);
        carve(&mut s, Vec3::new(-7.0, GROUND + 1.2, 0.0), Vec3::new(1.0, GROUND + 1.2, 0.0), 1.2, 24);
        assert!(seam(&s) > 10, "the volume meets the heights somewhere");
    }

    /// A tunnel carved through a hill: inside it there's a floor under a body and a ceiling over it
    /// (the arena's), its middle is air and the hill round it rock; Fill rock closes it again.
    #[test]
    fn a_tunnel_has_a_floor_and_a_ceiling() {
        let mut s = hill(6.0, 5.0);
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (_, a) = faces_and_arena(&s);
        let mid = Vec3::new(0.0, y, 0.0);
        assert!(a.over_volume(0.0, 0.0) && !a.in_rock(mid));
        // (0.7 m into its side: on the cells the volume took, BAND steps and the blend round the tunnel)
        assert!(a.in_rock(Vec3::new(0.0, y, 2.2)), "the tunnel's side is rock");
        assert!(a.in_rock(Vec3::new(0.0, GROUND + 4.0, 0.0)), "rock over it");
        let floor = a.floor_below(0.0, 0.0, y, world::Body::Character).expect("a floor in the tunnel").0;
        assert!(floor < y - 1.0 && floor > GROUND - 0.5, "{floor}");
        // (the ceiling: a ray up from the floor meets rock under the hill's top)
        let up = a.ray(Vec3::new(0.0, floor + 0.1, 0.0), Vec3::Y, 20.0).expect("a ceiling");
        assert!(floor + 0.1 + up < GROUND + 5.0, "{up}");
        assert!(a.ray_rock(Vec3::new(0.0, floor + 0.1, 0.0), Vec3::Y, 20.0).is_some());
        // (a body walking in from the side of the hill meets its rock; along the tunnel it doesn't)
        let along = a.move_body(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), 0.4, floor, floor + 1.8, 0.5, None, world::Mover::Player);
        assert!(along.x > 0.9, "{along}");
        let across = a.move_body(Vec2::new(0.0, 0.0), Vec2::new(0.0, 3.0), 0.4, floor, floor + 1.8, 0.5, None, world::Mover::Player);
        assert!(across.y < 1.6, "{across}");
        // (filled again: rock where the tunnel was)
        stroke(&mut s, true, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.8, 80);
        let (_, a) = faces_and_arena(&s);
        assert!(a.in_rock(mid), "filled");
    }

    /// #720: a made map's walk graph (play_made_nav.rs), made of the arena's faces, the rock's with them, goes through a
    /// tunnel: a ridge from one side of the ground to the other, too steep for a route (63 degrees), has no way over it, and one
    /// through it once a tunnel of 3 m is carved.
    #[test]
    fn a_route_goes_through_a_tunnel() {
        let mut s = Shape::flat(16.0, 0.5);
        let side = s.grid.side();
        for k in 0..side * side {
            let x = s.grid.point(k % side, k / side, 0.0).x;
            s.heights[k] = GROUND + 4.0 * ((4.0 - x.abs()) / 2.0).clamp(0.0, 1.0);
        }
        let way = |s: &Shape| {
            let (_, a) = faces_and_arena(s);
            let feet = [Vec3::new(-6.0, GROUND, 0.0), Vec3::new(6.0, GROUND, 0.0)];
            let (g, _) = super::super::made_nav::graph_of(&a, &[], &feet).expect("a graph");
            let [from, to] = feet.map(|f| g.made.as_ref().unwrap().point_at(f).expect("a point under it"));
            let found = g.search(bf_viewer::bf::nav::Start::Point(from), to, None)?;
            Some(found.path.iter().map(|&p| g.nodes[p as usize].at).collect::<Vec<_>>())
        };
        assert_eq!(way(&s), None, "over the ridge");
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let through = way(&s).expect("a way through it");
        assert!(through.iter().all(|p| p.y < GROUND + 1.0 && (p.x.abs() > 4.0 || p.z.abs() < 1.5)), "{through:?}");
    }

    /// A face whose cube has no sample a brush changed is the heights' own top, laid on as theirs is
    /// (`RockFace::heights`, `uv`): the hill's top over a tunnel is, the tunnel's walls aren't.
    #[test]
    fn the_top_over_a_tunnel_is_the_heights() {
        let mut s = hill(6.0, 5.0);
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (faces, _) = faces_and_arena(&s);
        let mid = |f: &&RockFace| (f.face.v[0] + f.face.v[1] + f.face.v[2]) / 3.0;
        let top: Vec<&RockFace> = faces.iter().filter(|f| mid(f).y > GROUND + 5.9 && mid(f).x.abs() < 3.0).collect();
        let tunnel: Vec<&RockFace> = faces.iter().filter(|f| mid(f).y < GROUND + 3.5 && mid(f).x.abs() < 3.0 && mid(f).z.abs() < 2.0).collect();
        assert!(top.len() > 20 && top.iter().all(|f| f.heights), "the top: {} faces", top.len());
        assert!(tunnel.len() > 20 && tunnel.iter().all(|f| !f.heights), "the tunnel: {} faces", tunnel.len());
    }

    /// A stroke takes out its balls and no more (#714's first build ate on into the rock, a smooth
    /// minimum taken each frame against the last): a tunnel's floor under a 1.5 m ball carved along it
    /// is the ball's bottom, to the samples' rounding, whether it took 40 frames or 160 (one too fast
    /// for the strength leaves rock: 0.5 m a frame takes 4 frames from deep rock); a ball held still
    /// for longer digs no deeper.
    #[test]
    fn a_stroke_takes_its_balls_out_and_no_more() {
        let y = GROUND + 2.0;
        for frames in [40, 160] {
            let mut s = hill(6.0, 5.0);
            carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, frames);
            let (_, a) = faces_and_arena(&s);
            let floor = a.floor_below(0.0, 0.0, y, world::Body::Character).expect("a floor in the tunnel").0;
            assert!((floor - (y - 1.5)).abs() < 0.05, "{frames} frames: the floor at {floor}, the ball's bottom at {}", y - 1.5);
        }
        let mut s = hill(6.0, 5.0);
        carve(&mut s, Vec3::new(0.0, y, 0.0), Vec3::new(0.0, y, 0.0), 1.5, 60);
        let (_, a) = faces_and_arena(&s);
        let floor = a.floor_below(0.0, 0.0, y, world::Body::Character).expect("a floor in the hollow").0;
        assert!((floor - (y - 1.5)).abs() < 0.05, "held: the floor at {floor}");
    }

    /// A big frame's faces made on threads (`faces_of`, more than ALONE chunks) are the ones made here
    /// one chunk after another, in the same order.
    #[test]
    fn faces_on_threads_are_the_same() {
        let mut s = hill(6.0, 5.0);
        carve(&mut s, Vec3::new(-6.0, GROUND + 2.0, 0.0), Vec3::new(6.0, GROUND + 2.0, 0.0), 2.5, 24);
        let grid = Grid::of(&s.grid);
        let count = grid.chunks();
        let keys: Vec<Key> = (0..count[0]).flat_map(|x| (0..count[1]).flat_map(move |y| (0..count[2]).map(move |z| (x, y, z)))).collect();
        assert!(keys.len() > ALONE);
        let one: Vec<Vec<RockFace>> = keys.iter().map(|k| chunk_faces(&s, &grid, *k)).collect();
        let many = faces_of(&s, &grid, &keys);
        assert!(one.iter().map(Vec::len).sum::<usize>() > 200);
        assert!(one == many);
    }

    /// Work shared out on threads (`each`, a big brush's frame) comes back in the chunks' order, as done
    /// here one after another.
    #[test]
    fn work_on_threads_comes_back_in_order() {
        let keys: Vec<Key> = (0..7).flat_map(|z| (0..5).flat_map(move |y| (0..9).map(move |x| (x, y, z)))).collect();
        let work = |k: Key| (k.0 * 100 + k.1 * 10 + k.2, vec![k.0; (k.1 + 1) as usize]);
        assert_eq!(each(&keys, 0, work), each(&keys, usize::MAX, work));
    }

    /// A stroke's step puts the rock back as it was and as it is, to the bit, with its cells.
    #[test]
    fn a_rock_stroke_is_undone_and_redone() {
        let mut s = hill(4.0, 4.0);
        let was = s.volume.snapshot();
        carve(&mut s, Vec3::new(-6.0, GROUND + 1.0, 0.0), Vec3::new(0.0, GROUND + 1.0, 0.0), 1.0, 12);
        let after = s.clone();
        let (before, now) = s.volume.changes(&was);
        assert!(!now.0.is_empty() && before.0.iter().all(|c| c.1.is_none()));
        put_back(&mut s, &before);
        assert!(s.volume.is_empty() && s.taken_flags().iter().all(|t| !t));
        put_back(&mut s, &now);
        assert_eq!(s.volume, after.volume);
        assert_eq!(s.taken_flags(), after.taken_flags());
    }

    /// A cell cut out (#692) isn't taken (a hole is nothing), and the rock next to it has no side there.
    #[test]
    fn a_hole_stays_a_hole() {
        let mut s = hill(4.0, 4.0);
        let (i, j) = s.grid.cell_at(-3.0, 0.0).unwrap();
        s.holes[j * s.grid.cells as usize + i] = true;
        carve(&mut s, Vec3::new(-6.0, GROUND + 1.0, 0.0), Vec3::new(0.0, GROUND + 1.0, 0.0), 1.0, 12);
        assert!(s.volume.edited(j * s.grid.cells as usize + i) && !s.taken(i, j) && !s.shown(i, j));
        let (i2, j2) = s.grid.cell_at(-2.0, 0.0).unwrap();
        assert!(s.taken(i2, j2) && !s.shown(i2, j2));
    }

    /// On a ground with a hole (#692) a cave isn't the void (play_editor_edge.rs `in_void`, `void_below`):
    /// a point in a tunnel's air is in the air under its ceiling by however little, one a little into its
    /// floor has the floor over it, one over its curved side too steep to stand on that face (not the
    /// hill's top over it), and one deep in the rock beside it is in the void. #714's review: the first
    /// build had a point within UNDER_GROUND under the ceiling in the void, and the hill's top for one
    /// over the curved side.
    #[test]
    fn a_cave_is_not_the_void() {
        use super::super::editor_edge::{in_void, void_below, VOID_FLOOR};
        let mut s = hill(6.0, 5.0);
        let (i, j) = s.grid.cell_at(7.6, 7.6).unwrap();
        s.holes[j * s.grid.cells as usize + i] = true;
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (_, a) = faces_and_arena(&s);
        assert!(a.holes() > 0 && a.over_volume(0.0, 0.0));
        let floor = a.floor_below(0.0, 0.0, y, world::Body::Thing).expect("the tunnel's floor").0;
        let ceiling = floor + 0.1 + a.ray_rock(Vec3::new(0.0, floor + 0.1, 0.0), Vec3::Y, 20.0).expect("its ceiling").0;
        assert!(ceiling > floor + 2.5, "{floor} {ceiling}");
        assert!(!in_void(&a, 0.0, 0.0, ceiling - 0.2), "under the ceiling");
        assert!(!in_void(&a, 0.0, 0.0, y));
        let v = void_below(&a, 0.0, 0.0, floor - 0.2).expect("a little into the floor");
        assert!((v - floor).abs() < 1e-3, "{v} {floor}");
        let side = void_below(&a, 0.0, 1.45, y).expect("over the curved side");
        assert!(side < y - 0.2 && side > y - 1.2, "{side} (the hill's top {})", a.ground(0.0, 1.45).unwrap());
        assert!(in_void(&a, 0.0, 3.5, y), "deep in the rock");
        assert_eq!(void_below(&a, 0.0, 3.5, y), Some(VOID_FLOOR));
    }

    /// What a body's rise and the follow camera's eye are held under (`ceiling_over`; play.rs `under_rock`,
    /// #714's test of a jump in a low tunnel): in a tunnel its ceiling over the axis, a little lower round
    /// the body (the tunnel's curve); none past the reach, and none with no volume ground.
    #[test]
    fn the_ceiling_over_a_body() {
        let mut s = hill(6.0, 5.0);
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (_, a) = faces_and_arena(&s);
        let floor = a.floor_below(0.0, 0.0, y, world::Body::Character).expect("the tunnel's floor").0;
        let axis = ceiling_over(&a, Vec2::ZERO, 0.0, floor + 1.0, 10.0).expect("the tunnel's ceiling");
        assert!((axis - (y + 1.5)).abs() < 0.1, "{axis}");
        let round = ceiling_over(&a, Vec2::ZERO, 0.4, floor + 1.0, 10.0).expect("round the body");
        assert!(round < axis - 0.01 && round > axis - 0.25, "{round} {axis}");
        assert_eq!(ceiling_over(&a, Vec2::ZERO, 0.4, floor + 1.0, axis - floor - 1.5), None, "out of reach");
        let (_, none) = faces_and_arena(&hill(6.0, 5.0));
        assert_eq!(ceiling_over(&none, Vec2::ZERO, 0.4, GROUND + 1.0, 10.0), None, "no volume ground");
    }

    /// #714's second review: a squad mate's formation place round a leader in a tunnel (play.rs
    /// `into_cave`) is brought into the tunnel from the rock's cells and from the hill past them; round
    /// a leader on the hill over the tunnel or at its foot, or with no rock, a place on the hill stays.
    #[test]
    fn a_place_round_a_leader_in_a_cave_is_in_it() {
        let mut s = hill(6.0, 5.0);
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (_, a) = faces_and_arena(&s);
        let floor = a.floor_below(0.0, 0.0, y, world::Body::Character).expect("the tunnel's floor").0;
        let (at, top) = (Vec3::new(0.0, floor, 0.0), floor + 1.0);
        // (where the rock's cells end off the axis, and a place on the hill past them, one in them)
        let far = (1..40).map(|k| k as f32 * 0.25).find(|z| !a.over_volume(0.0, *z)).expect("the rock's cells end");
        let (hillside, inner) = (far + 0.5, (far - 0.25).min(2.25));
        assert!(hillside < 5.0 && inner > 1.75, "{far}");
        let air = |q: Vec3| a.over_volume(q.x, q.z) && [top, top + STEP_UP].iter().any(|&h| !a.in_rock(Vec3::new(q.x, h, q.z)));
        for z in [hillside, inner] {
            let q = super::super::into_cave(&a, Vec3::new(0.0, 0.0, z), at, top);
            assert!(q.z < z - 0.5 && air(q), "{z}: {q}");
        }
        let stays = |a: &world::Arena, at: Vec3, z: f32| super::super::into_cave(a, Vec3::new(0.0, 0.0, z), at, at.y + 1.0) == Vec3::new(0.0, 0.0, z);
        let on_top = Vec3::new(0.0, a.ground(0.0, 0.0).unwrap(), 0.0);
        assert!(stays(&a, on_top, hillside) && stays(&a, on_top, inner), "the leader on the hill");
        let foot = Vec3::new(0.0, GROUND, -7.6);
        assert!(!a.over_volume(foot.x, foot.z) && stays(&a, foot, -hillside), "the leader at its foot");
        let (_, none) = faces_and_arena(&hill(6.0, 5.0));
        assert!(stays(&none, at, hillside), "no rock");
    }

    /// #714's second review: the follow camera's eye (play_camera.rs `held_under`) is held under a
    /// cave's ceiling where EYE_ROOM over it is in the rock (in the rock over a tunnel, or just under its
    /// ceiling), and left alone in the air: in the tunnel under its ceiling, and over the hill, where the
    /// ray from the character's height under it meets the tunnel's ceiling first.
    #[test]
    fn the_eye_is_held_under_the_rock_alone() {
        let mut s = hill(6.0, 5.0);
        let y = GROUND + 1.6;
        carve(&mut s, Vec3::new(-8.0, y, 0.0), Vec3::new(8.0, y, 0.0), 1.5, 40);
        let (_, a) = faces_and_arena(&s);
        let from = GROUND + 1.0;
        let ceiling = ceiling_over(&a, Vec2::ZERO, 0.0, from, 10.0).expect("the tunnel's ceiling");
        let held = |h: f32| super::super::camera::held_under(&a, Vec3::new(0.0, h, 0.0), from).y;
        for h in [ceiling + 0.2, ceiling - 0.05] {
            assert!(held(h) < ceiling - 0.05 && held(h) > ceiling - 0.5, "{h}: {}", held(h));
        }
        assert_eq!(held(ceiling - 1.0), ceiling - 1.0, "in the tunnel");
        let over = a.ground(0.0, 0.0).unwrap() + 0.5;
        assert!(over > ceiling + 2.0);
        assert_eq!(held(over), over, "over the hill");
    }
}
