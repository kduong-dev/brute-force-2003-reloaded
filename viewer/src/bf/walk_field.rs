//! A walk graph made from a map's own collision (#720, Reloaded's own;
//! viewer/docs/nav/made-maps.md). The game's AI walks the world points its levels' data place by
//! hand (bf/nav.rs), and nothing in the game makes points; a map made with the map editor has none,
//! so whoever the AI moves there walked straight at where they were going and stood at the first
//! wall. Here the map's finished collision is looked through once and gives the points and their
//! links, which the same search and the same walk then use.
//!
//!  - **The scan** (`scan`): the ground in columns CELL m on a side, every floor of a column kept (a
//!    bridge and the way under it, each floor of a building), where a body can stand on it: nothing in
//!    its way from a step over its feet to its head, within its radius all round (the walls the
//!    movement meets, `Arena::move_body`), and no liquid to keep out of, nor the shore of one to keep a way
//!    off (`dry`). A tile of columns at a time, on up to eight threads (`nav::each`).
//!  - **The joins** (`Field::step`): neighbouring columns' floors no more than a step apart are one
//!    ground.
//!  - **The pieces** (`cut_up`): in each block of 4 m the floors that are joined within the block make a
//!    piece, cut up further until every place of a piece has a straight way to the piece's point, its
//!    floor nearest the middle with room round it. One point a piece.
//!  - **The flood**: the pieces joined to one a seed stands on (a character, a pickup, where play
//!    starts), or beside when it's on a top of its own (TOP), and the largest ground there is where all of those are small against
//!    it (SMALL); the rest, roofs, the tops of rocks and the ground inside them, get no points.
//!  - **The links**: pieces that touch, and pieces at two blocks' common corner, where the straight way
//!    from point to point can be walked; two that touch and are still more than HOPS links apart are
//!    joined over a point on their border. A link that passes near a wall, an edge or a step is asked
//!    of the caller's exact test (`Ground::walks`, the movement itself), and one it refuses is left out.
//!  - **What is kept** (`Made`): the field and the point of each of its floors, so a character's own
//!    point is the one of the floor under its feet and not the nearest through a wall.
//!
//! The threads (`nav::each`) take the work in any order and give it back in one, so a map gives the
//! same graph every time (#240). Doors as they stand when it is made; the liquids, the drawn world's
//! faces and the collision are the arena's (`Arena::faces_near_except`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::time::Instant;

use bevy::math::{Vec2, Vec3};

use super::nav::{each, GRID_ALONE};
use crate::arena::{Face, FLOOR_NORMAL};

/// A column's side (m): a little over the body's radius (0.4 m, bf_play's play.rs BODY_RADIUS), so of
/// two neighbouring columns with a wall between them, however thin, one's middle is too near it to
/// stand on, and no way leads through a wall. Reloaded's own (#720's leads).
pub const CELL: f32 = 0.5;
/// A tile's side in columns: what one thread looks through at a time. Reloaded's own.
const TILE: i32 = 64;
/// A tile's side (m).
pub const TILE_SIDE: f32 = TILE as f32 * CELL;
/// The columns of a tile.
const COLS: usize = (TILE * TILE) as usize;
/// The fewest tiles that are worked on by threads (`nav::each`); one alone is done by the caller's. A tile takes about 2 ms (a
/// map 196 m a side, 49 tiles: 103 ms on one thread for the scan and the pieces, 24 on eight), and starting two threads and
/// waiting for them 0.2 (measured on this machine's i5-13600KF). Reloaded's own.
const TILES_LEAST: usize = 2;
/// How far from the map's middle (tiles, along x and along z: 16 km) the ground looked through may lie. The field keeps a
/// number for every tile of the rectangle round them all (`Field::tiles`): 4 MB at this bound, a gigabyte for two pieces
/// 500 km apart along both. A map file's places are within 10 km of the middle (bf_play's play_editor_maps.rs MAX_REACH);
/// past that lies only what a test hook or the editor itself put there. Reloaded's own.
const MOST_FAR: i32 = 512;
/// A block's side in columns: 4 m, the spacing of mp4's walk grid (bf_play's play_nav.rs
/// GRID_SPACING, #851): the levels' own links are 3.5-7.3 m long at the median, and a character keeps
/// its own point while within 5 m of it. A whole number of them make a tile. Reloaded's own.
const BLOCK: i32 = 8;
/// The most two joined floors of neighbouring columns differ in height (m): the movement's step up
/// (play.rs STEP_UP, 0.5 m), which is also what a slope of 45 degrees rises over a column, with 5 cm to
/// spare for the rounding of a slope's heights. Reloaded's own.
const JOIN: f32 = 0.55;
/// Two faces over a column's middle this close in height (m) are one floor, the upper the one stood
/// on: a plate or a mat lying on a floor, a floor's own underside. Reloaded's own.
const SAME: f32 = 0.2;
/// The height (m) over its feet a body needs free: play.rs BODY_HEIGHT (1.9 m) and 10 cm to spare for
/// a floor that rises between two columns. Reloaded's own.
const HEAD: f32 = 2.0;
/// The height (m) over its feet a body meets walls from, one just so high among them: what the movement steps onto (play.rs
/// STEP_UP, at which `Arena::move_body` cuts the walls, arena.rs `WallSection::of`).
const STEP: f32 = 0.5;
/// The body's radius (m, play.rs BODY_RADIUS): a wall nearer a column's middle leaves no room there. How near it is is measured
/// as the movement does (`Poly::within`): an octagon round the body, 3 cm too wide at its corners, shut a ledge of Shrike
/// Landing that is one column wide, the only way up to 0.43 ha.
const BODY: f32 = 0.4;
/// A floor's edge may miss a column's middle by this much (m) and the column still have the floor: two
/// placed pieces laid edge to edge leave a crack, which the movement's ledge grace (play.rs
/// LEDGE_GRACE: the floors within 0.24 to 0.4 m of a character's middle, by its type, #870) carries it over. One wholly
/// between two columns' middles isn't seen at all, so the widest a way goes over is a column and twice this, 0.6 m. The
/// narrowest's grace and the drop probe's rule for cracks go over 0.44 m (play.rs CRACK): at a wider one that isn't seen
/// here the probe stops the walk. Reloaded's own.
const SEAM: f32 = 0.05;
/// A floor whose edge only comes near a column's middle (SEAM) isn't the column's where a steep face
/// meets it within this height of the floor (m): it's the foot or the top of a bank. Reloaded's own.
const SEAM_NEAR: f32 = 0.3;
/// Farther up and down than any map goes (m): the box a tile's faces are asked for.
const FAR: f32 = 1e6;
/// No floor, piece or point.
const NONE: u32 = u32::MAX;
/// The most rings of columns round a floor looked at for its room (`rooms`). Reloaded's own.
const ROOM_MOST: u8 = 3;
/// What a ring of room is worth (m^2) against the distance to a piece's middle (squared) in the pick of
/// its point (`cut_up`): a point goes up to a metre off the middle to stand a column further from a
/// wall or an edge. Reloaded's own.
const ROOM_WORTH: f32 = 1.0;
/// A floor is easy going where all eight columns round it are floors too, each no more than this much
/// (m) higher or lower a column across (42 degrees): a link over easy floors alone passes no wall, edge
/// or step the exact test could refuse, and isn't asked of it. Reloaded's own (viewer/docs/nav/made-maps.md
/// "The exact test" has the check over every link of the large maps).
const EASY: f32 = 0.45;
/// Two pieces that touch and have no straight way from point to point are joined over a point on their
/// border when they are more than this many links apart: a route goes round by a neighbour else.
/// Reloaded's own (#720's leads).
const HOPS: usize = 3;
/// The places of a border tried for such a point, the ones with the most room first. Reloaded's own.
const TRIES: usize = 8;
/// How far across, up and down (m) from a seed its floor is looked for: a pickup may lie against a
/// wall, and a vehicle's place is its middle. Reloaded's own.
const SEED_REACH: f32 = 3.0;
const SEED_UP: f32 = 1.0;
const SEED_DOWN: f32 = 3.0;
/// A seed's floor joined to less ground than this (m^2) is a top of its own, a turret's, a crate's or that of the crate a pickup
/// lies on: the seed counts for the nearest floor joined to more, where it has one in reach (`make`), and the top gets no
/// point, which no way would lead to. Who gets up there has the point of the ground beside it, and so has a route to them.
/// 2 m a side, whose middle one beside it reaches. Reloaded's own (Cold Drift: five asteroids with a turret on each had a
/// point on the turret and none on the ground).
const TOP: f32 = 4.0;
/// The ground joined to all the seeds is small where it's less than this part of the largest there is, a tower's top against the land
/// round it: then the largest has points too, for who is put down on it later, or comes down to it (`make`). Else the largest is
/// mostly one nobody gets to: the land that Broken Spire's canyon is cut into, 1.6 times the canyon's own ground, took its graph from
/// 9,164 points to 21,164 and its making from 0.9 to 1.3 s. Reloaded's own.
const SMALL: f32 = 0.25;
/// How far (m) under a character's feet its floor may be (a jump, a fall, a drop it has just run off:
/// the most the AI's drop probe walks off, play.rs LEDGE_PROBE_DROP) and over them (a step).
const UNDER: f32 = 2.75;
const OVER: f32 = 0.6;

/// What the generator asks of a map (bf_play's play_made_nav.rs answers from its arena); all of it
/// from any thread.
pub struct Ground<'a> {
    /// the solid faces whose box meets the box between the two corners (`Arena::faces_near_except`)
    pub faces: &'a (dyn Fn(Vec3, Vec3) -> Vec<Face> + Sync),
    /// whether a character walks on the face (it faces up, isn't too steep, takes no one down it)
    pub floor: &'a (dyn Fn(&Face) -> bool + Sync),
    /// whether a character standing with its feet there is somewhere to keep out of (a deep or a
    /// deadly liquid), and how far (m) from it to keep on the ground that goes on from there (0: up to its
    /// edge)
    pub keep_out: &'a (dyn Fn(Vec3) -> Option<f32> + Sync),
    /// whether a body gets from one place to another, each on its floor, in a straight line, or why not
    pub walks: &'a (dyn Fn(Vec3, Vec3) -> Result<(), String> + Sync),
}

/// What the vertical line through a column's middle meets (`scan`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Met {
    /// a face no one walks on: steep, facing down, a blocker's
    Other,
    /// a floor whose edge comes within SEAM of the middle
    Seam,
    /// a floor
    Floor,
}

/// A convex polygon of a face cut to the space round a column (`Poly::cut`): a triangle has 3
/// corners, and each of the eight sides, the bottom and the top of the space cut to adds one at most.
#[derive(Clone, Copy)]
struct Poly {
    v: [Vec3; 13],
    n: usize,
}

impl Poly {
    /// A face's triangle.
    fn of(v: &[Vec3; 3]) -> Poly {
        let mut p = Poly { v: [Vec3::ZERO; 13], n: 3 };
        p.v[..3].copy_from_slice(v);
        p
    }

    /// The part of it on the side of the upright plane `n` . (x, z) + `d` = 0 that `n` points to.
    fn cut(&self, n: Vec2, d: f32) -> Poly {
        self.part(|p| n.x * p.x + n.y * p.z + d)
    }

    /// The part of it at the heights from `lo` to `hi`, both among them.
    fn between(&self, lo: f32, hi: f32) -> Poly {
        self.part(|p| p.y - lo).part(|p| hi - p.y)
    }

    /// The part of it where `side`, a plane's, isn't under 0.
    fn part(&self, side: impl Fn(Vec3) -> f32) -> Poly {
        let mut out = Poly { v: [Vec3::ZERO; 13], n: 0 };
        for i in 0..self.n {
            let (p, q) = (self.v[i], self.v[(i + 1) % self.n]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp < 0.0 && sq > 0.0) || (sp > 0.0 && sq < 0.0) {
                out.push(p + (q - p) * (sp / (sp - sq)));
            }
        }
        out
    }

    /// One corner more.
    fn push(&mut self, p: Vec3) {
        if self.n < self.v.len() {
            self.v[self.n] = p;
            self.n += 1;
        }
    }

    /// Its least and greatest height.
    fn heights(&self) -> (f32, f32) {
        self.v[..self.n].iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)))
    }

    /// Whether any of it is nearer than `r` across to the upright line through `c` (x, z): the measure the movement takes of a
    /// wall cut to the body's heights (arena.rs `WallSection::closest`).
    fn within(&self, c: Vec2, r: f32) -> bool {
        let at = |i: usize| Vec2::new(self.v[i % self.n].x, self.v[i % self.n].z) - c;
        // (the line goes through it where every edge has it on the same side)
        let (mut left, mut right) = (false, false);
        for i in 0..self.n {
            let (p, q) = (at(i), at(i + 1));
            let edge = q - p;
            let near = p + edge * (-p.dot(edge) / edge.length_squared().max(1e-12)).clamp(0.0, 1.0);
            if near.length_squared() < r * r {
                return true;
            }
            let side = edge.perp_dot(p);
            left |= side > 0.0;
            right |= side < 0.0;
        }
        left != right
    }
}

/// The columns of a tile whose middle lies between `lo` and `hi` (m from the tile's edge), if any.
fn middles(lo: f32, hi: f32) -> Range<i32> {
    let i0 = (lo / CELL - 0.5).ceil().max(0.0) as i32;
    let i1 = (hi / CELL - 0.5).floor().min((TILE - 1) as f32) as i32;
    i0..(i1 + 1).max(i0)
}

/// The middle of a tile's column or row `i` (m from the tile's edge).
fn middle(i: i32) -> f32 {
    (i as f32 + 0.5) * CELL
}

/// Gives `each` the columns of a tile whose middle the face `v` (its corners from the tile's) is over,
/// seen from above, with the face's height there; with a `slack` those too whose middle its edge
/// misses by no more than that (m; the height is the face's plane's, kept within the face's own), told
/// apart by the last argument. An upright face is over none.
fn over_middles(v: &[Vec3; 3], slack: f32, mut each: impl FnMut(usize, f32, bool)) {
    // (`Arena::floor_at`'s own slack, a triangle's edge holds a foot on it)
    const ON: f32 = 1e-4;
    let c = v.map(|p| Vec2::new(p.x, p.z));
    let d = (c[1] - c[0]).perp_dot(c[2] - c[0]);
    if d.abs() < 1e-8 {
        return;
    }
    let (lo, hi) = (c[0].min(c[1]).min(c[2]) - Vec2::splat(slack), c[0].max(c[1]).max(c[2]) + Vec2::splat(slack));
    let (ylo, yhi) = Poly::of(v).heights();
    // (each edge's unit normal into the face, and its place along it)
    let edges = [0, 1, 2].map(|i| {
        let (a, b) = (c[i], c[(i + 1) % 3]);
        let e = (b - a).normalize_or_zero() * d.signum();
        let n = Vec2::new(-e.y, e.x);
        (n, n.dot(a))
    });
    for j in middles(lo.y, hi.y) {
        for i in middles(lo.x, hi.x) {
            let p = Vec2::new(middle(i), middle(j));
            let inside = edges.iter().map(|(n, at)| n.dot(p) - at).fold(f32::MAX, f32::min);
            if inside < -slack.max(ON) {
                continue;
            }
            let u = (p - c[0]).perp_dot(c[2] - c[0]) / d;
            let w = (c[1] - c[0]).perp_dot(p - c[0]) / d;
            let y = v[0].y + (v[1].y - v[0].y) * u + (v[2].y - v[0].y) * w;
            each((j * TILE + i) as usize, y.clamp(ylo, yhi), inside >= -ON);
        }
    }
}

/// Marks in `shut` the floors of `floors` (each its height; column `c`'s are `first[c]..first[c + 1]`)
/// on whose column's middle a body can't stand for the wall `v` (its corners from the tile's): some of
/// it within the body's radius of the middle, at a height between a step over the floor and the head
/// (STEP, HEAD). What an octagon round the body has of the wall is asked first, once for all the floors
/// of the column.
fn shut_by(v: &[Vec3; 3], floors: &[f32], first: &[u32], shut: &mut [bool]) {
    let whole = Poly::of(v);
    let (ylo, yhi) = whole.heights();
    let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
    let meets = |f: f32, lo: f32, hi: f32| f + STEP <= hi && f + HEAD > lo;
    let slant = BODY * std::f32::consts::SQRT_2;
    for j in middles(lo.z - BODY, hi.z + BODY) {
        let z = middle(j);
        let mut strip: Option<Poly> = None;
        for i in middles(lo.x - BODY, hi.x + BODY) {
            let c = (j * TILE + i) as usize;
            let here = first[c] as usize..first[c + 1] as usize;
            if !here.clone().any(|k| !shut[k] && meets(floors[k], ylo, yhi)) {
                continue;
            }
            let strip = strip.get_or_insert_with(|| whole.cut(Vec2::Y, BODY - z).cut(Vec2::NEG_Y, BODY + z));
            if strip.n == 0 {
                break;
            }
            let x = middle(i);
            let mut p = strip.cut(Vec2::X, BODY - x).cut(Vec2::NEG_X, BODY + x);
            for n in [Vec2::ONE, Vec2::NEG_ONE, Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0)] {
                if p.n == 0 {
                    break;
                }
                p = p.cut(n, slant - n.dot(Vec2::new(x, z)));
            }
            if p.n == 0 {
                continue;
            }
            let (plo, phi) = p.heights();
            for k in here {
                let f = floors[k];
                shut[k] = shut[k] || (meets(f, plo, phi) && p.between(f + STEP, f + HEAD).within(Vec2::new(x, z), BODY));
            }
        }
    }
}

/// A tile looked through (`scan`): how many floors each of its columns has, and their heights, column by
/// column (rows of x along z), each column's from the lowest up; and by floor how far to keep off it: 0 for
/// one to stand on, else one more than the rings of columns round it that go with it (`dry`). (A map file's pieces
/// may lie 10 km up or down, and a column's floors are 2 m apart: some ten thousand of them at most.)
struct Scanned {
    count: Vec<u16>,
    y: Vec<f32>,
    off: Vec<u8>,
}

/// The floors a body can stand on in the tile (`tx`, `tz`), at each column's middle:
///  - the vertical line through it meets a floor (`Ground::floor`) and then nothing from SAME to HEAD over
///    it (a crate's top over the floor under the crate, the underside of a stair, a rock's flank); of
///    two within SAME the upper. One that only comes near the line (SEAM) counts where the line meets no
///    floor within a step of it (JOIN): the crack's own bottom is what a character stands on there;
///  - no wall (what isn't a floor to the movement: steeper than 65 degrees, or facing down) within the
///    body's radius between a step over it and its head (`shut_by`);
///  - it's nowhere to keep out of (`Ground::keep_out`); one to keep a way off is told by its rings, for `dry`.
fn scan(g: &Ground, (tx, tz): (i32, i32)) -> Scanned {
    let corner = Vec3::new(tx as f32 * TILE_SIDE, 0.0, tz as f32 * TILE_SIDE);
    let faces = (g.faces)(corner - Vec3::new(BODY, FAR, BODY), corner + Vec3::new(TILE_SIDE + BODY, FAR, TILE_SIDE + BODY));
    let local: Vec<[Vec3; 3]> = faces.iter().map(|f| f.v.map(|p| p - corner)).collect();
    let mut hits: Vec<(u16, f32, Met)> = vec![];
    for (f, v) in faces.iter().zip(&local) {
        let floor = (g.floor)(f);
        over_middles(v, if floor { SEAM } else { 0.0 }, |c, y, on| {
            hits.push((c as u16, y, if !floor { Met::Other } else if on { Met::Floor } else { Met::Seam }));
        });
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut first = Vec::with_capacity(COLS + 1);
    let mut floors: Vec<f32> = vec![];
    let mut k = 0;
    for c in 0..COLS {
        first.push(floors.len() as u32);
        let end = k + hits[k..].iter().take_while(|h| h.0 as usize == c).count();
        let column = &hits[k..end];
        k = end;
        for (i, &(_, y, met)) in column.iter().enumerate() {
            let beside = |h: &(u16, f32, Met)| match h.2 {
                Met::Floor => (h.1 - y).abs() <= JOIN,
                Met::Other => (h.1 - y).abs() <= SEAM_NEAR,
                Met::Seam => false,
            };
            if met == Met::Other || (met == Met::Seam && column.iter().any(beside)) {
                continue;
            }
            // (a floor whose edge is near the line is over another such, not over one the line meets)
            let over = |h: &(u16, f32, Met)| {
                let up = h.1 - y;
                if up <= SAME { h.2 == met || h.2 == Met::Floor } else { up < HEAD && (h.2 != Met::Seam || met == Met::Seam) }
            };
            if !column[i + 1..].iter().any(over) {
                floors.push(y);
            }
        }
    }
    first.push(floors.len() as u32);
    let mut shut = vec![false; floors.len()];
    for (f, v) in faces.iter().zip(&local) {
        if f.n.y < FLOOR_NORMAL {
            shut_by(v, &floors, &first, &mut shut);
        }
    }
    let mut out = Scanned { count: vec![0; COLS], y: vec![], off: vec![] };
    for c in 0..COLS {
        let (x, z) = (corner.x + middle(c as i32 % TILE), corner.z + middle(c as i32 / TILE));
        for k in first[c] as usize..first[c + 1] as usize {
            if shut[k] {
                continue;
            }
            let off = match (g.keep_out)(Vec3::new(x, floors[k], z)).map(|far| (far / CELL).ceil() as u8) {
                None => 0,
                Some(0) => continue,
                Some(rings) => rings + 1,
            };
            out.count[c] += 1;
            out.y.push(floors[k]);
            out.off.push(off);
        }
    }
    out
}

/// A map's ground as a body stands on it (`scan`): the floors of the tiles looked through, numbered tile
/// by tile, column by column, from the lowest up. A column is told by its place on the world's grid
/// (column (0, 0) from the world's origin to CELL along x and z).
pub struct Field {
    /// the least tile, and how many tiles the rectangle round them all is along x and z
    lo: (i32, i32),
    size: (i32, i32),
    /// the rectangle's tiles: each one's number among those looked through, or NONE
    tiles: Vec<u32>,
    /// the tiles looked through
    at: Vec<(i32, i32)>,
    /// each column's first floor (tile by tile), and one past the last's
    start: Vec<u32>,
    /// each floor's height and its column (its place in `start`)
    y: Vec<f32>,
    col: Vec<u32>,
}

impl Field {
    /// The scanned tiles put together.
    fn of(at: Vec<(i32, i32)>, scanned: Vec<Scanned>) -> Field {
        let lo = at.iter().fold((i32::MAX, i32::MAX), |l, t| (l.0.min(t.0), l.1.min(t.1)));
        let hi = at.iter().fold((i32::MIN, i32::MIN), |h, t| (h.0.max(t.0), h.1.max(t.1)));
        let size = if at.is_empty() { (0, 0) } else { (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1) };
        let mut tiles = vec![NONE; (size.0 * size.1) as usize];
        for (k, t) in at.iter().enumerate() {
            tiles[((t.1 - lo.1) * size.0 + t.0 - lo.0) as usize] = k as u32;
        }
        let n = scanned.iter().map(|s| s.y.len()).sum();
        let (mut start, mut y, mut col) = (Vec::with_capacity(at.len() * COLS + 1), Vec::with_capacity(n), Vec::with_capacity(n));
        for s in scanned {
            let mut next = y.len() as u32;
            for count in s.count {
                col.extend((0..count).map(|_| start.len() as u32));
                start.push(next);
                next += count as u32;
            }
            y.extend(s.y);
        }
        start.push(y.len() as u32);
        Field { lo, size, tiles, at, start, y, col }
    }

    /// The field without the floors to keep off (`off`, by floor: 0 for one to stand on, else one more than the rings
    /// of columns round it that go with it, `Scanned::off`) and those joined to one within its rings: the shore of a
    /// liquid that burns, which whoever runs a little wide of its way would be in.
    fn dry(self, mut off: Vec<u8>) -> Field {
        const ROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        let mut ring: Vec<u32> = (0..off.len() as u32).filter(|&f| off[f as usize] > 0).collect();
        if ring.is_empty() {
            return self;
        }
        while !ring.is_empty() {
            let mut next = vec![];
            for f in ring {
                let left = off[f as usize] - 1;
                for d in ROUND {
                    let to = if d.0 == 0 || d.1 == 0 { self.step(f, d) } else { self.step_across(f, d) };
                    if let Some(g) = to.filter(|&g| off[g as usize] < left) {
                        off[g as usize] = left;
                        next.push(g);
                    }
                }
            }
            ring = next;
        }
        let (mut start, mut y, mut col) = (Vec::with_capacity(self.start.len()), vec![], vec![]);
        for c in 0..self.start.len() - 1 {
            start.push(y.len() as u32);
            for f in (self.start[c]..self.start[c + 1]).filter(|&f| off[f as usize] == 0) {
                y.push(self.y[f as usize]);
                col.push(c as u32);
            }
        }
        start.push(y.len() as u32);
        Field { start, y, col, ..self }
    }

    /// How many floors it has.
    pub fn len(&self) -> usize {
        self.y.len()
    }

    /// Whether it has no floor at all.
    pub fn is_empty(&self) -> bool {
        self.y.is_empty()
    }

    /// The place in `start` of the column at (`x`, `z`) on the grid, if its tile was looked through.
    fn column(&self, (x, z): (i32, i32)) -> Option<usize> {
        let (i, j) = (x.div_euclid(TILE) - self.lo.0, z.div_euclid(TILE) - self.lo.1);
        if i < 0 || j < 0 || i >= self.size.0 || j >= self.size.1 {
            return None;
        }
        let t = self.tiles[(j * self.size.0 + i) as usize];
        (t != NONE).then(|| t as usize * COLS + (z.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize)
    }

    /// The floors of the column at (`x`, `z`) on the grid, from the lowest up.
    fn floors(&self, at: (i32, i32)) -> Range<u32> {
        self.column(at).map_or(0..0, |c| self.start[c]..self.start[c + 1])
    }

    /// Where on the grid floor `f`'s column is.
    fn cell(&self, f: u32) -> (i32, i32) {
        let c = self.col[f as usize] as usize;
        let (t, c) = (self.at[c / COLS], (c % COLS) as i32);
        (t.0 * TILE + c % TILE, t.1 * TILE + c / TILE)
    }

    /// The place of floor `f`: its column's middle, at its height.
    pub fn place(&self, f: u32) -> Vec3 {
        let (x, z) = self.cell(f);
        Vec3::new(middle(x), self.y[f as usize], middle(z))
    }

    /// The floor of the column a step (`dx`, `dz`) along x or z from floor `f`'s that `f` is joined to:
    /// no more than JOIN higher or lower. A column's floors have a body's height between them, so
    /// there's one at most.
    fn step(&self, f: u32, (dx, dz): (i32, i32)) -> Option<u32> {
        let (x, z) = self.cell(f);
        let y = self.y[f as usize];
        self.floors((x + dx, z + dz)).find(|&g| (self.y[g as usize] - y).abs() <= JOIN)
    }

    /// The floor of the column a step along x and one along z from floor `f`'s, joined to `f` through
    /// either of the two columns between them.
    fn step_across(&self, f: u32, (dx, dz): (i32, i32)) -> Option<u32> {
        self.step(f, (dx, 0)).and_then(|g| self.step(g, (0, dz))).or_else(|| self.step(f, (0, dz)).and_then(|g| self.step(g, (dx, 0))))
    }

    /// Walks the straight way from floor `a`'s middle to floor `b`'s, each column it passes a step from the
    /// last (a corner it passes exactly, over either side), giving `each` the floors on the way, both ends
    /// among them; false where a step is missing, where `each` says no, or where it ends on another
    /// floor of `b`'s column. The same columns either way round, whole numbers alone.
    fn along(&self, a: u32, b: u32, mut each: impl FnMut(u32) -> bool) -> bool {
        let (from, to) = (self.cell(a), self.cell(b));
        let (dx, dz) = (to.0 - from.0, to.1 - from.1);
        let (sx, sz) = (dx.signum(), dz.signum());
        let (nx, nz) = (dx.abs() as i64, dz.abs() as i64);
        let (mut i, mut j, mut f) = (0i64, 0i64, a);
        if !each(f) {
            return false;
        }
        while i < nx || j < nz {
            // (which of the next column's near edge along x and along z the way comes to first)
            let next = match ((1 + 2 * i) * nz).cmp(&((1 + 2 * j) * nx)) {
                std::cmp::Ordering::Equal => {
                    (i, j) = (i + 1, j + 1);
                    self.step_across(f, (sx, sz))
                }
                std::cmp::Ordering::Less => {
                    i += 1;
                    self.step(f, (sx, 0))
                }
                std::cmp::Ordering::Greater => {
                    j += 1;
                    self.step(f, (0, sz))
                }
            };
            let Some(g) = next.filter(|&g| each(g)) else { return false };
            f = g;
        }
        f == b
    }

    /// Whether the straight way from floor `a` to floor `b` can be walked on the field (`along`).
    pub fn line(&self, a: u32, b: u32) -> bool {
        self.along(a, b, |_| true)
    }

    /// The floors within `reach` m (across) of the place `at` whose height is from `down` under it to `up`
    /// over it, the nearest across first and of one column's the highest (the one `at` is on, not the next one
    /// down), each with its distance across (from `at` itself to its column's middle).
    fn round(&self, at: Vec3, reach: f32, down: f32, up: f32) -> Vec<(f32, u32)> {
        let grid = |v: f32| (v / CELL).floor() as i32;
        let mut out = vec![];
        for z in grid(at.z - reach)..=grid(at.z + reach) {
            for x in grid(at.x - reach)..=grid(at.x + reach) {
                let d = Vec2::new(middle(x) - at.x, middle(z) - at.z).length();
                if d <= reach {
                    out.extend(self.floors((x, z)).filter(|&f| (at.y - down..=at.y + up).contains(&self.y[f as usize])).map(|f| (d, f)));
                }
            }
        }
        let col = |f: u32| self.col[f as usize];
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(col(a.1).cmp(&col(b.1))).then(b.1.cmp(&a.1)));
        out
    }

    /// The floor a character with its feet at `feet` is over: its column's highest from UNDER under the
    /// feet to OVER over them.
    pub fn under(&self, feet: Vec3) -> Option<u32> {
        let grid = |v: f32| (v / CELL).floor() as i32;
        self.floors((grid(feet.x), grid(feet.z))).rev().find(|&f| (feet.y - UNDER..=feet.y + OVER).contains(&self.y[f as usize]))
    }
}

/// The room round each floor of `field`: how many rings of columns round it are all floors joined to the
/// ring within (ROOM_MOST at most), and whether it's easy going (EASY); by floor.
fn rooms(field: &Field) -> (Vec<u8>, Vec<bool>) {
    const ROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    const CORNERS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let tiles = field.at.len();
    let of = |t: usize| field.start[t * COLS]..field.start[(t + 1) * COLS];
    let first: Vec<Vec<(u8, bool)>> = each(tiles, TILES_LEAST, |t| of(t).map(|f| {
        let y = field.y[f as usize];
        let mut easy = true;
        let whole = ROUND.iter().map(|&d| (field.step(f, d), 1.0)).chain(CORNERS.iter().map(|&d| (field.step_across(f, d), std::f32::consts::SQRT_2))).all(|(g, far)| {
            easy &= g.is_some_and(|g| (field.y[g as usize] - y).abs() <= EASY * far);
            g.is_some()
        });
        (whole as u8, whole && easy)
    }).collect());
    let easy = first.iter().flatten().map(|f| f.1).collect();
    let mut room: Vec<u8> = first.iter().flatten().map(|f| f.0).collect();
    for ring in 1..ROOM_MOST {
        let was = &room;
        let next: Vec<Vec<u8>> = each(tiles, TILES_LEAST, |t| of(t).map(|f| {
            let on = was[f as usize] == ring && ROUND.iter().map(|&d| field.step(f, d)).chain(CORNERS.iter().map(|&d| field.step_across(f, d)))
                .all(|g| g.is_some_and(|g| was[g as usize] >= ring));
            was[f as usize] + on as u8
        }).collect());
        room = next.concat();
    }
    (room, easy)
}

/// The parts of `floors` (of one block, in the field's order) that are joined within them, each in that
/// order, the one with the first floor first.
fn parts(field: &Field, floors: &[u32]) -> Vec<Vec<u32>> {
    let mut part = vec![usize::MAX; floors.len()];
    let mut out: Vec<Vec<u32>> = vec![];
    for i in 0..floors.len() {
        if part[i] != usize::MAX {
            continue;
        }
        let p = out.len();
        part[i] = p;
        let mut open = vec![i];
        while let Some(k) = open.pop() {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(n) = field.step(floors[k], d).and_then(|g| floors.binary_search(&g).ok()).filter(|&n| part[n] == usize::MAX) {
                    part[n] = p;
                    open.push(n);
                }
            }
        }
        out.push(floors.iter().zip(&part).filter(|(_, &q)| q == p).map(|(&f, _)| f).collect());
    }
    out
}

/// The pieces of tile `t`'s blocks, each its floors with its point first: a block's floors joined within
/// it are a piece, its point the floor nearest their middle, room counting (ROOM_WORTH); the floors
/// with no straight way to the point (`Field::line`: round a corner, or on the stair beside it) are taken
/// out and make pieces of their own the same way. So whoever stands on a piece can walk straight to
/// its point.
fn cut_up(field: &Field, room: &[u8], t: usize) -> Vec<Vec<u32>> {
    let mut out = vec![];
    for block in 0..(TILE / BLOCK) * (TILE / BLOCK) {
        let (bx, bz) = (block % (TILE / BLOCK), block / (TILE / BLOCK));
        let floors: Vec<u32> = (0..BLOCK * BLOCK).flat_map(|k| {
            let c = t * COLS + ((bz * BLOCK + k / BLOCK) * TILE + bx * BLOCK + k % BLOCK) as usize;
            field.start[c]..field.start[c + 1]
        }).collect();
        let mut left = parts(field, &floors);
        left.reverse();
        while let Some(part) = left.pop() {
            let mean = part.iter().map(|&f| field.place(f)).sum::<Vec3>() / part.len() as f32;
            let cost = |f: u32| field.place(f).distance_squared(mean) + ROOM_WORTH * (ROOM_MOST - room[f as usize]) as f32;
            let Some(point) = part.iter().copied().min_by(|&a, &b| cost(a).total_cmp(&cost(b))) else { continue };
            let (mut piece, mut rest) = (vec![point], vec![]);
            for f in part.into_iter().filter(|&f| f != point) {
                if field.line(point, f) { piece.push(f) } else { rest.push(f) }
            }
            left.extend(parts(field, &rest).into_iter().rev());
            out.push(piece);
        }
    }
    out
}

/// A point the generator made: where it stands (on its floor), the block it's in (4 m squares of the
/// world's grid) and its number among the block's, for a name that stays the same while the ground there
/// does, whatever changes elsewhere; and the room round it (m): how far every way the floor goes on, half
/// its own column and a column a ring (`rooms`), 1.75 at most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MadePoint {
    pub at: Vec3,
    pub block: (i32, i32),
    pub number: u32,
    pub room: f32,
}

/// What making a graph did and how long it took, for the log (BF_ROUTE_LOG).
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// tiles looked through, floors found, pieces of them
    pub tiles: usize,
    pub floors: usize,
    pub pieces: usize,
    /// the seeds that stand on a floor, of how many, and where the others are; those on a top of their own (TOP), which count for
    /// the ground beside it; whether the largest ground has points with no seed on it (SMALL); and the pieces and the ground (m^2)
    /// joined to them all
    pub seeds: (usize, usize),
    pub off: Vec<Vec3>,
    pub tops: usize,
    pub alone: bool,
    pub reached: usize,
    pub area: f32,
    /// straight ways between points looked at and found
    pub ways: (usize, usize),
    /// links asked of the exact test (each both ways) and refused, with where and why
    pub tested: usize,
    pub refused: Vec<(Vec3, Vec3, String)>,
    /// pairs of pieces that touch and were more than HOPS links apart, those joined over a border point,
    /// and the points added for them
    pub apart: usize,
    pub joined: usize,
    pub corners: usize,
    /// pieces joined to a seed's on the field that no link leads to, and their ground (m^2)
    pub cut_off: (usize, f32),
    /// each step's name and how long it took (s), in order
    pub times: Vec<(&'static str, f32)>,
}

/// The field a made graph came from and what it says of a place, kept with the graph (`nav::Graph::made`).
pub struct Made {
    pub field: Field,
    /// each floor's point (its place among the graph's), NONE where it has none
    point: Vec<u32>,
    /// the graph's strong components (`Graph::strong`'s), worked out once: its links never change
    pub strong: (Vec<u32>, Vec<usize>),
    /// the room round each point (m, `MadePoint::room`)
    pub room: Vec<f32>,
}

impl std::fmt::Debug for Made {
    /// Its size alone: a large map's has over a million floors.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Made {{ {} floors, {} points }}", self.field.len(), self.room.len())
    }
}

impl Made {
    /// The point of the floor a character with its feet at `feet` stands on (`Field::under`): one it has a
    /// straight way to. None off the field: against a wall, on a crate, in the air over a drop.
    pub fn point_at(&self, feet: Vec3) -> Option<u32> {
        self.field.under(feet).map(|f| self.point[f as usize]).filter(|&p| p != NONE)
    }

    /// Floor `f`'s point, if it has one.
    pub fn point_of(&self, f: u32) -> Option<u32> {
        self.point.get(f as usize).copied().filter(|&p| p != NONE)
    }

    /// The points of the floors within `reach` m (across) of `feet`, the nearest floor first, each once
    /// with that floor's place: where one off the field looks for its point.
    pub fn points_round(&self, feet: Vec3, reach: f32) -> Vec<(u32, Vec3)> {
        let mut out: Vec<(u32, Vec3)> = vec![];
        for (_, f) in self.field.round(feet, reach, UNDER, OVER) {
            let p = self.point[f as usize];
            if p != NONE && !out.iter().any(|o| o.0 == p) {
                out.push((p, self.field.place(f)));
            }
        }
        out
    }

    /// Whether one with its feet at `feet` is off the points' ground and farther than `reach` m (across) from any of it
    /// (`points_round`): on the top of a hill too steep for the graph, say, but not against a wall or on a crate.
    pub fn far_off(&self, feet: Vec3, reach: f32) -> bool {
        self.point_at(feet).is_none() && self.points_round(feet, reach).is_empty()
    }

    /// Whether there is a floor under the place `at`, no more than UNDER and OVER down: whatever a ray met there stands on
    /// ground the field takes for free, a vehicle left out of it, say, where a wall, a rock or a bank has none under it.
    pub fn free(&self, at: Vec3) -> bool {
        self.field.under(at - Vec3::Y * OVER).is_some()
    }

    /// Whether the straight way between two places can be walked on the field, each the feet of one who
    /// stands there; false where either is off it.
    pub fn line(&self, from: Vec3, to: Vec3) -> bool {
        self.field.under(from).zip(self.field.under(to)).is_some_and(|(a, b)| self.field.line(a, b))
    }
}

/// A graph as the generator gives it: its points and its links (each both ways, by the points' places in
/// `points`, in order), the field to keep and the report.
pub struct Making {
    pub points: Vec<MadePoint>,
    pub links: Vec<Vec<u32>>,
    pub made: Made,
    pub report: Report,
}

/// Why no graph is made of the `tiles`: the first of them that lies past MOST_FAR, if one does.
fn too_far(tiles: &[(i32, i32)]) -> Option<String> {
    let near = -MOST_FAR..MOST_FAR;
    let &(x, z) = tiles.iter().find(|t| !near.contains(&t.0) || !near.contains(&t.1))?;
    let m = |t: i32| t as f32 * TILE_SIDE;
    Some(format!("something on it is at about ({:.0}, {:.0}), more than {:.0} km from its middle", m(x), m(z), m(MOST_FAR) / 1000.0))
}

/// A walk graph made from the ground `g` of the tiles `tiles` (squares of TILE_SIDE m, `Arena::squares`'
/// numbering; each once), for whoever is at the `seeds`, or comes to the largest ground (see the module's notes); or why
/// there's none, when one of the tiles is too far off (`too_far`).
pub fn make(g: &Ground, tiles: &[(i32, i32)], seeds: &[Vec3]) -> Result<Making, String> {
    if let Some(why) = too_far(tiles) {
        return Err(why);
    }
    let mut report = Report { tiles: tiles.len(), ..Default::default() };
    let mut clock = Instant::now();
    let mut lap = |report: &mut Report, what: &'static str| {
        report.times.push((what, clock.elapsed().as_secs_f32()));
        clock = Instant::now();
    };
    let mut scanned = each(tiles.len(), TILES_LEAST, |t| scan(g, tiles[t]));
    let off = scanned.iter_mut().flat_map(|s| std::mem::take(&mut s.off)).collect();
    let field = Field::of(tiles.to_vec(), scanned).dry(off);
    report.floors = field.len();
    lap(&mut report, "scan");

    let (room, easy) = rooms(&field);
    // (each piece's floors one after another, its point first)
    let (mut floors, mut start, mut of) = (Vec::with_capacity(field.len()), vec![0u32], vec![NONE; field.len()]);
    for piece in each(tiles.len(), TILES_LEAST, |t| cut_up(&field, &room, t)).into_iter().flatten() {
        for &f in &piece {
            of[f as usize] = start.len() as u32 - 1;
        }
        floors.extend(piece);
        start.push(floors.len() as u32);
    }
    let pieces = start.len() - 1;
    let point = |p: u32| floors[start[p as usize] as usize];
    let floors_of = |p: u32| &floors[start[p as usize] as usize..start[p as usize + 1] as usize];
    report.pieces = pieces;
    lap(&mut report, "pieces");

    // (the pieces that touch: two joined floors, each of its own)
    let mut touching: Vec<(u32, u32)> = each(tiles.len(), TILES_LEAST, |t| {
        let mut out: Vec<(u32, u32)> = (field.start[t * COLS]..field.start[(t + 1) * COLS]).flat_map(|f| {
            [(1, 0), (0, 1)].into_iter().map(move |d| (f, d))
        }).filter_map(|(f, d)| {
            let (a, b) = (of[f as usize], of[field.step(f, d)? as usize]);
            (a != b).then_some((a.min(b), a.max(b)))
        }).collect();
        out.sort_unstable();
        out.dedup();
        out
    }).concat();
    touching.sort_unstable();
    touching.dedup();
    let beside = neighbours(pieces, &touching);
    let area = |p: u32| (start[p as usize + 1] - start[p as usize]) as f32 * CELL * CELL;
    // (whether the ground joined to a piece is more than a top of its own, TOP)
    let wide = |p: u32| {
        let (mut seen, mut next, mut ground) = (vec![p], 0, area(p));
        while ground < TOP && next < seen.len() {
            for &q in &beside[seen[next] as usize] {
                if !seen.contains(&q) {
                    seen.push(q);
                    ground += area(q);
                }
            }
            next += 1;
        }
        ground >= TOP
    };
    // (the flood from the seeds)
    let mut reached = vec![false; pieces];
    let mut seeded: Vec<u32> = vec![];
    report.seeds.1 = seeds.len();
    for &s in seeds {
        let round: Vec<u32> = field.round(s, SEED_REACH, SEED_DOWN, SEED_UP).iter().map(|&(_, f)| of[f as usize]).collect();
        let Some(&nearest) = round.first() else {
            report.off.push(s);
            continue;
        };
        let p = round.iter().copied().find(|&p| wide(p)).unwrap_or(nearest);
        report.seeds.0 += 1;
        report.tops += (p != nearest) as usize;
        seeded.push(p);
    }
    flood(&beside, &seeded, &mut reached);
    let ground = |reached: &[bool]| (0..pieces as u32).filter(|&p| reached[p as usize]).map(area).sum::<f32>();
    report.area = ground(&reached);
    // (and from the largest ground: one who started on a tower's top alone had a graph of that top and no more, and whoever was put down on the
    // land round it none)
    if let Some((_, p)) = largest(&beside, area).filter(|&(most, p)| !reached[p as usize] && report.area < SMALL * most) {
        report.alone = true;
        flood(&beside, &[p], &mut reached);
        report.area = ground(&reached);
    }
    report.reached = reached.iter().filter(|&&r| r).count();
    lap(&mut report, "flood");

    // (the straight ways between the points of pieces that touch, and of those at a common corner of two
    // blocks with a piece between them that touches both)
    let block = |p: u32| {
        let (x, z) = field.cell(point(p));
        (x.div_euclid(BLOCK), z.div_euclid(BLOCK))
    };
    touching.retain(|&(a, _)| reached[a as usize]);
    let touches: HashSet<(u32, u32)> = touching.iter().copied().collect();
    let mut pairs = touching.clone();
    pairs.extend(each(pieces, GRID_ALONE, |a| {
        let a = a as u32;
        let mut out = vec![];
        if reached[a as usize] {
            let at = block(a);
            for &b in &beside[a as usize] {
                for &c in beside[b as usize].iter().filter(|&&c| c > a && !touches.contains(&(a, c))) {
                    let to = block(c);
                    if (to.0 - at.0).abs() == 1 && (to.1 - at.1).abs() == 1 {
                        out.push((a, c));
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }).concat());
    // (whether the exact test has a link to look at, and what it says: both ways or none)
    let goes = |a: u32, b: u32| -> Option<Result<bool, String>> {
        let mut plain = true;
        if !field.along(a, b, |f| {
            plain &= easy[f as usize];
            true
        }) {
            return None;
        }
        if plain {
            return Some(Ok(false));
        }
        let (p, q) = (field.place(a), field.place(b));
        Some((g.walks)(p, q).and_then(|()| (g.walks)(q, p)).map(|()| true))
    };
    let ways = each(pairs.len(), GRID_ALONE, |k| goes(point(pairs[k].0), point(pairs[k].1)));
    let mut links: Vec<(u32, u32)> = vec![];
    report.ways.0 = pairs.len();
    for (&(a, b), way) in pairs.iter().zip(ways) {
        let Some(way) = way else { continue };
        report.ways.1 += 1;
        match way {
            Ok(tested) => {
                report.tested += tested as usize;
                links.push((a, b));
            }
            Err(why) => {
                report.tested += 1;
                report.refused.push((field.place(point(a)), field.place(point(b)), why));
            }
        }
    }
    lap(&mut report, "links");

    // (two that touch and are still more than HOPS links apart: over a point on their border)
    let linked = neighbours(pieces, &links);
    let near = |a: u32, b: u32| {
        let (mut seen, mut ring) = (vec![a], vec![a]);
        for _ in 0..HOPS {
            let mut next = vec![];
            for &p in &ring {
                for &q in &linked[p as usize] {
                    if q == b {
                        return true;
                    }
                    if !seen.contains(&q) {
                        seen.push(q);
                        next.push(q);
                    }
                }
            }
            ring = next;
        }
        false
    };
    let over = each(touching.len(), GRID_ALONE, |k| {
        let (a, b) = touching[k];
        (!near(a, b)).then(|| {
            let mut border: Vec<(u32, u32)> = floors_of(a).iter().flat_map(|&f| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |d| (f, d))
            }).filter_map(|(f, d)| Some((f, field.step(f, d).filter(|&n| of[n as usize] == b)?))).collect();
            let (pa, pb) = (point(a), point(b));
            let long = |&(x, y): &(u32, u32)| field.place(pa).distance(field.place(x)) + field.place(y).distance(field.place(pb));
            border.sort_by(|x, y| {
                let space = |v: &(u32, u32)| room[v.0 as usize] + room[v.1 as usize];
                space(y).cmp(&space(x)).then(long(x).total_cmp(&long(y))).then(x.cmp(y))
            });
            let ok = |x: u32, y: u32| x == y || matches!(goes(x, y), Some(Ok(_)));
            border.into_iter().take(TRIES).find_map(|(x, y)| {
                if ok(pa, x) && ok(x, pb) {
                    Some(vec![x])
                } else if ok(pa, y) && ok(y, pb) {
                    Some(vec![y])
                } else if ok(pa, x) && ok(x, y) && ok(y, pb) {
                    Some(vec![x, y])
                } else {
                    None
                }
            })
        })
    });
    // (the nodes: the pieces, then the border's points, each floor's once)
    let mut stands: Vec<u32> = (0..pieces as u32).map(point).collect();
    let mut on: HashMap<u32, u32> = stands.iter().enumerate().map(|(p, &f)| (f, p as u32)).collect();
    for (&(a, b), way) in touching.iter().zip(over) {
        let Some(way) = way else { continue };
        report.apart += 1;
        let Some(way) = way else { continue };
        report.joined += 1;
        let mut last = a;
        for f in way {
            let k = *on.entry(f).or_insert_with(|| {
                stands.push(f);
                stands.len() as u32 - 1
            });
            if k != last {
                links.push((last.min(k), last.max(k)));
            }
            last = k;
        }
        if last != b {
            links.push((last.min(b), last.max(b)));
        }
    }
    links.sort_unstable();
    links.dedup();
    lap(&mut report, "borders");

    // (what a route from a seed can use, and with the largest ground the largest part of it all that is linked)
    let linked = neighbours(stands.len(), &links);
    let mut kept = vec![false; stands.len()];
    let most = largest(&linked, |k| if (k as usize) < pieces && reached[k as usize] { area(k) } else { 0.0 });
    seeded.extend(most.filter(|_| report.alone).map(|(_, p)| p));
    flood(&linked, &seeded, &mut kept);
    let lost: Vec<u32> = (0..pieces as u32).filter(|&p| reached[p as usize] && !kept[p as usize]).collect();
    report.cut_off = (lost.len(), lost.iter().fold(0.0, |sum, &p| sum + area(p)));
    // (in the order of their blocks, a block's pieces before its border's points)
    let mut order: Vec<u32> = (0..stands.len() as u32).filter(|&k| kept[k as usize]).collect();
    let block = |k: u32| {
        let (x, z) = field.cell(stands[k as usize]);
        (x.div_euclid(BLOCK), z.div_euclid(BLOCK))
    };
    order.sort_by_key(|&k| {
        let (x, z) = block(k);
        (z, x, k)
    });
    let mut index = vec![NONE; stands.len()];
    let mut numbers: BTreeMap<(i32, i32), u32> = BTreeMap::new();
    let mut points = Vec::with_capacity(order.len());
    for (n, &k) in order.iter().enumerate() {
        index[k as usize] = n as u32;
        let f = stands[k as usize];
        let number = numbers.entry(block(k)).or_default();
        *number += 1;
        points.push(MadePoint { at: field.place(f), block: block(k), number: *number, room: (0.5 + room[f as usize] as f32) * CELL });
    }
    report.corners = order.iter().filter(|&&k| k as usize >= pieces).count();
    let links: Vec<Vec<u32>> = order.iter().map(|&k| {
        let mut to: Vec<u32> = linked[k as usize].iter().map(|&q| index[q as usize]).filter(|&q| q != NONE).collect();
        to.sort_unstable();
        to
    }).collect();
    let point: Vec<u32> = of.iter().map(|&p| index[p as usize]).collect();
    let strong = super::nav::strong_of(points.len(), |v| &links[v]);
    lap(&mut report, "graph");
    let made = Made { point, strong, room: points.iter().map(|p| p.room).collect(), field };
    Ok(Making { points, links, made, report })
}

/// Marks in `met` the things `from` and all they are joined to by `beside` (each thing's neighbours).
fn flood(beside: &[Vec<u32>], from: &[u32], met: &mut [bool]) {
    let mut open: Vec<u32> = from.iter().copied().filter(|&p| !std::mem::replace(&mut met[p as usize], true)).collect();
    while let Some(p) = open.pop() {
        for &q in &beside[p as usize] {
            if !std::mem::replace(&mut met[q as usize], true) {
                open.push(q);
            }
        }
    }
}

/// Of the things joined together by `beside` those with the most of `area` (m^2) in all: how much it is, and the first of them. The
/// first such of two alike, None of none.
fn largest(beside: &[Vec<u32>], area: impl Fn(u32) -> f32) -> Option<(f32, u32)> {
    let mut met = vec![false; beside.len()];
    let mut best: Option<(f32, u32)> = None;
    for first in 0..beside.len() as u32 {
        if std::mem::replace(&mut met[first as usize], true) {
            continue;
        }
        let (mut open, mut sum) = (vec![first], 0.0);
        while let Some(p) = open.pop() {
            sum += area(p);
            for &q in &beside[p as usize] {
                if !std::mem::replace(&mut met[q as usize], true) {
                    open.push(q);
                }
            }
        }
        if best.is_none_or(|b| sum > b.0) {
            best = Some((sum, first));
        }
    }
    best
}

/// Each of `n` things' neighbours by `pairs`, both ways, in the pairs' order.
fn neighbours(n: usize, pairs: &[(u32, u32)]) -> Vec<Vec<u32>> {
    let mut out = vec![vec![]; n];
    for &(a, b) in pairs {
        out[a as usize].push(b);
        out[b as usize].push(a);
    }
    out
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::arena::{Arena, Body, GroundGrid, Mover};
    use bevy::math::Mat4;

    /// The movement's own step up (m, bf_play's play.rs STEP_UP), and the height of the body it moves (BODY_HEIGHT).
    const STEP_UP: f32 = 0.5;
    const BODY_HEIGHT: f32 = 1.9;

    /// The map editor's ground from -16 to 16 m along x and z on a 1 m grid, as high as `height` says; the
    /// map ends at its edge.
    fn ground(height: impl Fn(f32, f32) -> f32) -> Arena {
        let grid = GroundGrid { origin: Vec2::splat(-16.0), spacing: 1.0, cells: 32 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| height((k % grid.side()) as f32 - 16.0, (k / grid.side()) as f32 - 16.0)).collect();
        Arena::ending_at_ground(grid, &heights, 0.0)
    }

    /// A plate from `lo` to `hi` (its corners' least and greatest place, the ones of `lo.x` at `lo.y`, of `hi.x`
    /// at `hi.y`): a floor facing up, and the same facing down 0.2 m under it.
    pub(crate) fn plate(lo: Vec3, hi: Vec3) -> Vec<([Vec3; 3], u8)> {
        let down = Vec3::NEG_Y * 0.2;
        let (a, b, c, d) = (lo, Vec3::new(lo.x, lo.y, hi.z), hi, Vec3::new(hi.x, hi.y, lo.z));
        [[a, b, c], [a, c, d], [a + down, c + down, b + down], [a + down, d + down, c + down]].map(|t| (t, 0)).to_vec()
    }

    /// A post on the ground at 0, `side` m along and across and `high` m high, its middle at `at` (x, z), turned by `yaw`: its four
    /// sides and its top.
    fn post(at: Vec2, side: Vec2, high: f32, yaw: f32) -> Vec<([Vec3; 3], u8)> {
        let c = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, z)| at + Vec2::from_angle(yaw).rotate(Vec2::new(x, z) * side));
        let p = |k: usize, y: f32| Vec3::new(c[k % 4].x, y, c[k % 4].y);
        let sides = (0..4).flat_map(|k| [[p(k, 0.0), p(k + 1, high), p(k + 1, 0.0)], [p(k, 0.0), p(k, high), p(k + 1, high)]]);
        sides.chain([[p(0, high), p(2, high), p(1, high)], [p(0, high), p(3, high), p(2, high)]]).map(|t| (t, 0)).collect()
    }

    /// Nothing but `pieces` over nothing: the ground a square far off.
    fn hanging(pieces: &[Vec<([Vec3; 3], u8)>]) -> Arena {
        let grid = GroundGrid { origin: Vec2::splat(500.0), spacing: 1.0, cells: 1 };
        pieces.iter().fold(Arena::ending_at_ground(grid, &[0.0; 4], 0.0), |a, p| a.with_piece(p, Mat4::IDENTITY).0)
    }

    /// The graph of `a` for one at each of the `seeds`: floors up to 45 degrees, nothing to keep out of, and an
    /// exact test that refuses nothing.
    pub(crate) fn make_of(a: &Arena, seeds: &[Vec3]) -> Making {
        make_dry(a, seeds, &|_| None)
    }

    /// The same with somewhere to keep out of (`Ground::keep_out`).
    fn make_dry(a: &Arena, seeds: &[Vec3], keep_out: &(dyn Fn(Vec3) -> Option<f32> + Sync)) -> Making {
        let g = Ground {
            faces: &|lo, hi| a.faces_near_except(lo, hi, Body::Character, &[]),
            floor: &|f| f.n.y >= std::f32::consts::FRAC_1_SQRT_2,
            keep_out,
            walks: &|_, _| Ok(()),
        };
        make(&g, &a.squares(TILE_SIDE).into_iter().collect::<Vec<_>>(), seeds).expect("a graph")
    }

    /// Two floors one over the other, joined by a ramp: the ground, and a plate 3 m over its middle, 8 m a side,
    /// with a ramp of 27 degrees from its east edge down to the ground at x 10.
    pub(crate) fn two_floors() -> Arena {
        let floor = plate(Vec3::new(-4.0, 3.0, -4.0), Vec3::new(4.0, 3.0, 4.0));
        let ramp = plate(Vec3::new(4.0, 3.0, -2.0), Vec3::new(10.0, 0.0, 2.0));
        ground(|_, _| 0.0).with_piece(&floor, Mat4::IDENTITY).0.with_piece(&ramp, Mat4::IDENTITY).0
    }

    /// The links of `m`, once each, as their two ends.
    fn ends(m: &Making) -> Vec<(Vec3, Vec3)> {
        m.links.iter().enumerate().flat_map(|(a, to)| to.iter().filter(move |&&b| b as usize > a).map(move |&b| (a, b as usize)))
            .map(|(a, b)| (m.points[a].at, m.points[b].at)).collect()
    }

    /// Open ground has a point a block, within a metre of its middle, with all the room there is where the edge
    /// isn't near; each linked to its eight neighbours, both ways, in one piece. The seed's distance to the
    /// ground doesn't matter up to a pickup's.
    #[test]
    fn open_ground_has_a_point_a_block() {
        let m = make_of(&ground(|_, _| 0.0), &[Vec3::new(0.3, 0.8, 0.3)]);
        assert_eq!((m.points.len(), m.report.floors, m.report.seeds), (64, 64 * 64, (1, 1)));
        for p in &m.points {
            let middle = Vec2::new(p.block.0 as f32 + 0.5, p.block.1 as f32 + 0.5) * 4.0;
            assert!(p.at.y == 0.0 && p.at.x.abs().max(p.at.z.abs()) < 16.0 && Vec2::new(p.at.x, p.at.z).distance(middle) < 1.0, "{p:?}");
            assert_eq!((p.number, p.room), (1, 1.75), "{p:?}");
        }
        // (8 rows of 7 links along x, as many along z, and two across each of the 49 inner corners)
        assert_eq!(m.links.iter().map(Vec::len).sum::<usize>(), 2 * (56 + 56 + 98));
        assert!(m.links.iter().enumerate().all(|(a, to)| to.iter().all(|&b| m.links[b as usize].contains(&(a as u32)))), "both ways");
        assert_eq!(m.made.strong.1, [64]);
        assert_eq!(m.report.tested, 0, "nothing near an edge to ask the exact test");
    }

    /// The same map gives the same graph, whatever order the threads take it in (#240).
    #[test]
    fn a_map_gives_the_same_graph_every_time() {
        let a = two_floors();
        let (m, n) = (make_of(&a, &[Vec3::ZERO]), make_of(&a, &[Vec3::ZERO]));
        assert!(m.points == n.points && m.links == n.links && m.made.point == n.made.point);
    }

    /// A ridge too steep to climb (4 m up over 1 m, 76 degrees) across the middle: no link goes over it, no line of
    /// the field does, and the two sides are joined round its ends; a point keeps its block and number.
    #[test]
    fn a_ridge_is_gone_round() {
        let m = make_of(&ground(|x, z| if x == 0.0 && z.abs() <= 12.0 { 4.0 } else { 0.0 }), &[Vec3::new(-8.0, 0.0, 0.0)]);
        assert_eq!(m.made.strong.1.len(), 1, "one piece");
        for (p, q) in ends(&m).into_iter().filter(|(p, q)| p.x * q.x < 0.0) {
            let z = p.z + (q.z - p.z) * p.x / (p.x - q.x);
            assert!(z.abs() > 12.0, "over the ridge from {p} to {q}");
        }
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        assert!(!m.made.line(at(-6.0, 0.0), at(6.0, 0.0)) && m.made.line(at(-6.0, 0.0), at(-6.0, 12.0)) && m.made.line(at(-6.0, 14.7), at(6.0, 14.7)));
        assert!(m.made.point_at(at(0.0, 0.0)).is_none() && m.made.point_at(at(-6.0, 0.0)).is_some());
        let open = make_of(&ground(|_, _| 0.0), &[Vec3::ZERO]);
        let far = |m: &Making| m.points.iter().filter(|p| p.block.0 < -2).map(|p| (p.block, p.number, p.at)).collect::<Vec<_>>();
        assert_eq!(far(&m), far(&open), "the ground away from it as it was");
    }

    /// A wall shuts the columns the movement can't stand on (`shut_by`): among 60 posts of any size, turn and height round a
    /// step's on level ground, a column has its floor just where a body on its middle touches none of their walls as the
    /// movement meets them (`Arena::holding`). One that touches or misses by less than a centimetre isn't asked, nor one over
    /// a post or with its middle in a post's wall, which the movement doesn't meet from there and no one gets to.
    #[test]
    fn a_floor_is_where_the_movement_meets_no_wall() {
        let mut state = 7u32;
        let mut any = |lo: f32, hi: f32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            lo + (hi - lo) * (state >> 8) as f32 / (1 << 24) as f32
        };
        let posts: Vec<(Vec2, Vec2, f32, f32)> = (0..60).map(|_| {
            (Vec2::new(any(-15.0, 15.0), any(-15.0, 15.0)), Vec2::new(any(0.1, 2.5), any(0.1, 2.5)), any(0.3, 0.8), any(0.0, 3.0))
        }).collect();
        let a = posts.iter().fold(ground(|_, _| 0.0), |a, &(at, side, high, yaw)| a.with_piece(&post(at, side, high, yaw), Mat4::IDENTITY).0);
        let m = make_of(&a, &[Vec3::ZERO]);
        let (mut free, mut held) = (0, 0);
        for (x, z) in (-32..32).flat_map(|x| (-32..32).map(move |z| (x, z))) {
            let p = Vec2::new(middle(x), middle(z));
            let touches = |r: f32| !a.holding(p, None, r, 0.0, BODY_HEIGHT, STEP_UP, None, Mover::Ai).is_empty();
            let in_one = posts.iter().any(|&(at, side, _, yaw)| (Vec2::from_angle(-yaw).rotate(p - at).abs() - side / 2.0).max_element() < 0.02);
            if in_one || touches(BODY) != touches(BODY - 0.01) {
                continue;
            }
            assert_eq!(m.made.field.floors((x, z)).any(|f| m.made.field.y[f as usize] == 0.0), !touches(BODY), "at {p}");
            *if touches(BODY) { &mut held } else { &mut free } += 1;
        }
        assert!(free > 2000 && held > 200, "{free} to stand on, {held} not");
    }

    /// A low wall across the way is stepped over by the movement while it's under its step and holds it from there on, and the
    /// field says the same of it (STEP), at every centimetre from 0.4 to 0.6 m: no way leads over one a body stands before.
    #[test]
    fn a_low_wall_is_one_from_the_movement_s_step_on() {
        for cm in 40..=60 {
            let high = cm as f32 / 100.0;
            let a = ground(|_, _| 0.0).with_piece(&post(Vec2::new(0.5, 0.0), Vec2::new(0.1, 40.0), high, 0.0), Mat4::IDENTITY).0;
            let m = make_of(&a, &[Vec3::new(-6.0, 0.0, 0.0)]);
            let (from, to) = (Vec2::new(-2.0, 0.3), Vec2::new(3.0, 0.3));
            let over = a.move_body(from, to, BODY, 0.0, BODY_HEIGHT, STEP_UP, None, Mover::Ai).distance(to) < 0.01;
            assert_eq!(over, cm < 50, "the movement over {high} m");
            assert_eq!(m.made.line(Vec3::new(from.x, 0.0, from.y), Vec3::new(to.x, 0.0, to.y)), over, "the field over {high} m");
            assert_eq!(m.points.iter().any(|p| p.at.x > 1.0), over, "points past {high} m");
        }
    }

    /// A map's tiles are looked through on threads, however few there are, and one alone by the caller's (TILES_LEAST): F5
    /// waits for them on the game's own, which did all of them on a map of up to 63.
    #[test]
    fn the_tiles_are_looked_through_on_threads() {
        let a = ground(|_, _| 0.0);
        let here = std::thread::current().id();
        let looked_here = |tiles: &[(i32, i32)]| {
            let by = std::sync::Mutex::new(HashSet::new());
            let faces = |lo: Vec3, hi: Vec3| {
                by.lock().unwrap().insert(std::thread::current().id());
                a.faces_near_except(lo, hi, Body::Character, &[])
            };
            make(&Ground { faces: &faces, floor: &|_| true, keep_out: &|_| None, walks: &|_, _| Ok(()) }, tiles, &[Vec3::ZERO]).expect("a graph");
            by.into_inner().unwrap().contains(&here)
        };
        assert!(looked_here(&[(0, 0)]), "one alone");
        let one_core = std::thread::available_parallelism().is_ok_and(|n| n.get() == 1);
        assert_eq!(looked_here(&[(-1, -1), (0, -1), (-1, 0), (0, 0)]), one_core, "four");
    }

    /// With a piece hundreds of km from the map's middle there is no graph and a word of where the piece is (MOST_FAR), without a
    /// tile being looked through; with one as far off as a map file can put it, 10 km along x and z, there is.
    #[test]
    fn a_piece_too_far_off_leaves_no_graph() {
        let made = |far: f32| {
            let a = hanging(&[plate(Vec3::new(-4.0, 0.0, -4.0), Vec3::new(4.0, 0.0, 4.0)), plate(Vec3::new(far, 0.0, far), Vec3::new(far + 8.0, 0.0, far + 8.0))]);
            let looked = std::sync::atomic::AtomicUsize::new(0);
            let faces = |lo: Vec3, hi: Vec3| {
                looked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                a.faces_near_except(lo, hi, Body::Character, &[])
            };
            let g = Ground { faces: &faces, floor: &|f| f.n.y > 0.7, keep_out: &|_| None, walks: &|_, _| Ok(()) };
            let made = make(&g, &a.squares(TILE_SIDE).into_iter().collect::<Vec<_>>(), &[Vec3::ZERO]);
            (made.map(|m| m.points.len()), looked.into_inner())
        };
        let (near, looked) = made(10_000.0);
        assert!(near.is_ok_and(|points| points > 0) && looked > 0);
        assert_eq!(made(300_010.0), (Err("something on it is at about (300000, 300000), more than 16 km from its middle".into()), 0));
    }

    /// A hole cut in the ground (#692) has no floor: no point in it and no link over it.
    #[test]
    fn a_hole_is_gone_round() {
        let hole = |x: f32, z: f32| x.abs() < 6.0 && z.abs() < 6.0;
        let holes: Vec<bool> = (0..32 * 32).map(|k| hole((k % 32) as f32 - 15.5, (k / 32) as f32 - 15.5)).collect();
        let m = make_of(&ground(|_, _| 0.0).with_holes(&holes), &[Vec3::new(-10.0, 0.0, 0.0)]);
        assert_eq!(m.made.strong.1.len(), 1);
        assert!(m.points.iter().all(|p| !hole(p.at.x, p.at.z)));
        for (p, q) in ends(&m) {
            assert!((0..=20).map(|k| p.lerp(q, k as f32 / 20.0)).all(|v| !hole(v.x, v.z)), "over the hole from {p} to {q}");
        }
    }

    /// Ground to keep out of: with nothing to keep off it, the floor goes on up to its edge; with a metre, two columns
    /// round it have none either, over the block's and the tile's edges too, but a floor that isn't joined to it has, a
    /// plate over it and the ground past a step of 1 m.
    #[test]
    fn a_shore_is_kept_off() {
        // (a pool from -6 to 6 along x and -2 to 2 along z, the ground a metre higher from x 6 on)
        let pool = |p: Vec3| p.y < 0.5 && p.x.abs() < 6.0 && p.z.abs() < 2.0;
        let a = ground(|x, _| if x > 6.0 { 1.0 } else { 0.0 }).with_piece(&plate(Vec3::new(-4.0, 3.0, -4.0), Vec3::new(4.0, 3.0, 4.0)), Mat4::IDENTITY).0;
        let floors = |far: f32| {
            let m = make_dry(&a, &[Vec3::new(-10.0, 0.0, 0.0), Vec3::new(0.0, 3.0, 0.0)], &|p| pool(p).then_some(far));
            // (whether there's ground at the place, and a point for whoever stands there)
            move |x: f32, y: f32, z: f32| {
                let at = Vec3::new(x, y, z);
                let floor = m.made.field.under(at);
                assert_eq!(floor.is_some(), m.made.point_at(at).is_some(), "{at}");
                floor.is_some()
            }
        };
        let to = floors(0.0);
        assert!(!to(0.25, 0.0, 1.75) && to(0.25, 0.0, 2.25) && !to(-5.75, 0.0, 0.25) && to(-6.25, 0.0, 0.25), "up to its edge");
        let off = floors(1.0);
        assert!(!off(0.25, 0.0, 2.25) && !off(0.25, 0.0, 2.75) && off(0.25, 0.0, 3.25), "a metre off it");
        assert!(!off(-6.75, 0.0, 0.25) && off(-7.25, 0.0, 0.25) && !off(-6.75, 0.0, 2.75) && off(-7.25, 0.0, 3.25), "round its corner too");
        assert!(off(0.25, 3.0, 0.25), "the plate over it");
        assert!(off(7.25, 1.0, 0.25), "past the step");
    }

    /// Two floors one over the other are two grounds: each place has its own floor's point, whichever is nearer,
    /// and they are linked by the ramp alone. Under the ramp's low end no one stands.
    #[test]
    fn floors_one_over_the_other_are_apart() {
        let m = make_of(&two_floors(), &[Vec3::new(-10.0, 0.0, 0.0)]);
        assert_eq!(m.made.strong.1.len(), 1, "the ramp joins them");
        let (low, high) = (m.made.point_at(Vec3::new(0.3, 0.0, 0.3)).unwrap(), m.made.point_at(Vec3::new(0.3, 3.0, 0.3)).unwrap());
        assert_eq!((m.points[low as usize].at.y, m.points[high as usize].at.y), (0.0, 3.0));
        assert_eq!(m.made.point_at(Vec3::new(0.3, 2.7, 0.3)), Some(high), "a step under it");
        assert_eq!(m.made.point_at(Vec3::new(0.3, 2.0, 0.3)), Some(low), "falling from it");
        assert!(ends(&m).iter().all(|(p, q)| (p.y - q.y).abs() < 3.0), "no link from floor to floor");
        assert!(!m.made.line(Vec3::new(0.3, 0.0, 0.3), Vec3::new(0.3, 3.0, 0.3)), "nor a line, over the same place");
        assert_eq!(m.made.field.under(Vec3::new(8.75, 0.6, 0.3)).map(|f| m.made.field.place(f).y), Some(0.625), "on the ramp");
        assert_eq!(m.made.field.under(Vec3::new(8.75, 0.0, 0.3)), None, "no one stands under its low end");
        // (round a place: the floors no farther under it than a character falls, the nearest first)
        let round = m.made.points_round(Vec3::new(4.8, 0.0, 3.0), 1.5);
        assert!(!round.is_empty() && round.iter().all(|(_, at)| at.y <= 0.6), "{round:?}");
    }

    /// Two plates laid edge to edge over nothing: a crack of 8 cm is gone over wherever it lies, one of 15 cm between
    /// two columns' middles too; a gap of 1 m isn't, and the far plate, with no one on it, has no points.
    #[test]
    fn a_crack_is_gone_over_and_a_gap_is_not() {
        let joined = |x0: f32, x1: f32| {
            let a = hanging(&[plate(Vec3::new(-8.0, 0.0, -4.0), Vec3::new(x0, 0.0, 4.0)), plate(Vec3::new(x1, 0.0, -4.0), Vec3::new(8.0, 0.0, 4.0))]);
            make_of(&a, &[Vec3::new(-6.0, 0.0, 0.0)]).points.iter().any(|p| p.at.x > 4.0)
        };
        assert!(joined(0.21, 0.29), "8 cm over a column's middle");
        assert!(joined(0.05, 0.20), "15 cm between two");
        assert!(!joined(0.0, 1.0), "1 m");
    }

    /// A body needs its height free: under a plate whose underside is 1.7 m up there's no floor, under one 2.3 m up
    /// there is; and a mat lying on the ground, its top 5 cm over it, is one floor with it, the top.
    #[test]
    fn a_body_needs_its_height_free() {
        let floors = |y: f32| {
            let over = plate(Vec3::new(-4.0, y, -4.0), Vec3::new(4.0, y, 4.0));
            let m = make_of(&ground(|_, _| 0.0).with_piece(&over, Mat4::IDENTITY).0, &[Vec3::new(-10.0, 0.0, 0.0)]);
            m.made.field.floors((0, 0)).map(|f| m.made.field.y[f as usize]).collect::<Vec<_>>()
        };
        assert_eq!(floors(1.9), [1.9]);
        assert_eq!(floors(2.5), [0.0, 2.5]);
        assert_eq!(floors(0.05), [0.05]);
    }

    /// A tower of 300 plates, 2.5 m apart: each of a column's floors is kept, more of them than a byte counts, and the one
    /// someone stands on is told from the next one down: the points go where the seed is, and one just off the plates' edge
    /// has its own plate's first.
    #[test]
    fn a_tower_keeps_every_floor() {
        let at = |x: f32, k: usize, z: f32| Vec3::new(x, 2.5 * k as f32, z);
        let a = hanging(&[(0..300).flat_map(|k| plate(at(-2.0, k, -2.0), at(2.0, k, 2.0))).collect()]);
        let m = make_of(&a, &[at(0.0, 299, 0.0)]);
        // (and the 4 columns of the ground far off)
        assert_eq!((m.report.floors, m.made.field.floors((0, 0)).count()), (300 * 64 + 4, 300));
        for k in 0..300 {
            assert_eq!(m.made.field.under(at(0.3, k, 0.3)).map(|f| m.made.field.place(f)), Some(at(0.25, k, 0.25)));
        }
        let top = at(0.0, 299, 0.0).y;
        assert!(!m.points.is_empty() && m.points.iter().all(|p| p.at.y == top), "points on the seed's plate alone");
        let m = make_of(&a, &[at(0.0, 298, 0.0), at(0.0, 299, 0.0)]);
        let round = m.made.points_round(at(2.2, 299, 0.3), 1.5);
        assert!(round[0].1.y == top && round.iter().any(|r| r.1.y < top), "{round:?}");
    }

    /// Roofs and mountain tops no seed is joined to get no points, though they be larger than the seeds' ground (SMALL); with a seed on
    /// one it does.
    #[test]
    fn only_the_seeds_ground_has_points() {
        let a = hanging(&[plate(Vec3::new(-8.0, 0.0, -4.0), Vec3::new(-2.0, 0.0, 4.0)), plate(Vec3::new(2.0, 5.0, -8.0), Vec3::new(13.0, 5.0, 8.0))]);
        let (low, high) = (Vec3::new(-5.0, 0.0, 0.0), Vec3::new(8.0, 5.0, 0.0));
        let m = make_of(&a, &[low]);
        assert!(!m.points.is_empty() && m.points.iter().all(|p| p.at.y == 0.0) && !m.report.alone);
        assert_eq!(m.made.point_at(high), None);
        let m = make_of(&a, &[low, high]);
        assert_eq!(m.made.strong.1.len(), 2, "a piece each");
        assert!(m.made.point_at(high).is_some() && m.made.point_at(low).is_some());
    }

    /// The largest ground of a map has points with nobody on it as the graph is made where the ground of those there are is small against
    /// it (#720, SMALL): with one on a tower's top alone, who had a graph of that top, and with one on no ground at all. The
    /// report says so, and where who is on none stands. A roof smaller than it has none still.
    #[test]
    fn the_largest_ground_has_points_with_nobody_on_it() {
        let over = |x: f32, y: f32, half: f32| plate(Vec3::new(x - half, y, -half), Vec3::new(x + half, y, half));
        let a = hanging(&[over(0.0, 0.0, 12.0), over(0.0, 30.0, 4.0), over(20.0, 10.0, 4.0)]);
        let (ground, top, roof) = (Vec3::new(8.0, 0.0, 8.0), Vec3::new(0.0, 30.0, 0.0), Vec3::new(20.0, 10.0, 0.0));
        let points = |m: &Making| [ground, top, roof].map(|p| m.made.point_at(p).is_some());
        let m = make_of(&a, &[top]);
        assert_eq!((points(&m), m.report.alone, m.made.strong.1.len()), ([true, true, false], true, 2));
        assert_ne!(m.made.strong.0[m.made.point_at(ground).unwrap() as usize], m.made.strong.0[m.made.point_at(top).unwrap() as usize], "apart");
        let m = make_of(&a, &[ground]);
        assert_eq!((points(&m), m.report.alone, m.report.off.len()), ([true, false, false], false, 0));
        let lost = Vec3::new(60.0, 0.0, 0.0);
        let m = make_of(&a, &[lost]);
        assert_eq!((points(&m), m.report.alone, m.report.seeds, m.report.off), ([true, false, false], true, (0, 1), vec![lost]));
    }

    /// A seed on a top of its own, a crate's 1.2 m a side and 0.9 m high, someone standing on it or its own lowest point on the ground
    /// under it: the ground beside it has the points and the top none (TOP). Over nothing, with no other ground, the top keeps its
    /// point, and one 4 m a side is a ground of its own.
    #[test]
    fn a_seed_on_a_crate_counts_for_the_ground_beside_it() {
        // (the crate in the middle of a block, from 0 to 4 m)
        let top = |half: f32| plate(Vec3::new(2.0 - half, 0.9, 2.0 - half), Vec3::new(2.0 + half, 0.9, 2.0 + half));
        let floor = plate(Vec3::new(-8.0, 0.0, -8.0), Vec3::new(8.0, 0.0, 8.0));
        let on = Vec3::new(2.0, 0.9, 2.0);
        let a = hanging(&[floor.clone(), top(0.6)]);
        for seed in [on, on.with_y(0.0)] {
            let m = make_of(&a, &[seed]);
            assert!(!m.points.is_empty() && m.points.iter().all(|p| p.at.y == 0.0), "{seed}: {:?}", m.points);
            assert_eq!((m.report.seeds, m.report.tops, m.made.strong.1.len(), m.made.point_at(on)), ((1, 1), 1, 1, None));
            assert!(m.made.points_round(on, 1.5).first().is_some_and(|p| p.1.y == 0.0), "who gets up there has the ground's");
        }
        let alone = make_of(&hanging(&[top(0.6)]), &[on]);
        assert!(alone.points.len() == 1 && alone.report.tops == 0);
        let wide = make_of(&hanging(&[floor, top(2.0)]), &[on]);
        assert!(wide.points.iter().any(|p| p.at.y == 0.9) && wide.report.tops == 0 && wide.report.alone, "and the floor's, the largest there");
    }

    /// A link the exact test refuses is left out, and the report says where and why: a plank 1 m wide from one
    /// platform to another, near its edges all the way, so each link along it is asked of the test. Refused, the far
    /// platform is cut off: no points, its ground counted.
    #[test]
    fn a_refused_link_is_left_out() {
        let over = |x0: f32, x1: f32, half: f32| plate(Vec3::new(x0, 0.0, -half), Vec3::new(x1, 0.0, half));
        let a = hanging(&[over(-8.0, -2.0, 4.0), over(-2.0, 2.0, 0.5), over(2.0, 8.0, 4.0)]);
        let on_plank = |p: Vec3| p.x.abs() < 2.0;
        let making = |refuse: bool| {
            let g = Ground {
                faces: &|lo, hi| a.faces_near_except(lo, hi, Body::Character, &[]),
                floor: &|f| f.n.y >= std::f32::consts::FRAC_1_SQRT_2,
                keep_out: &|_| None,
                walks: &move |p, q| if refuse && (on_plank(p) || on_plank(q)) { Err("too narrow".into()) } else { Ok(()) },
            };
            make(&g, &a.squares(TILE_SIDE).into_iter().collect::<Vec<_>>(), &[Vec3::new(-6.0, 0.0, 0.0)]).expect("a graph")
        };
        let far = |m: &Making| m.points.iter().filter(|p| p.at.x > 2.0).count();
        let m = making(false);
        assert!(far(&m) > 0 && m.report.tested > 0 && m.report.refused.is_empty() && m.report.cut_off == (0, 0.0), "{:?}", m.report);
        let m = making(true);
        assert!(!m.report.refused.is_empty() && m.report.refused.iter().all(|(p, q, why)| (on_plank(*p) || on_plank(*q)) && why == "too narrow"));
        assert!(far(&m) == 0 && m.report.cut_off.1 >= 48.0, "{:?}", m.report);
        assert!(ends(&m).iter().all(|(p, q)| !on_plank(*p) && !on_plank(*q)));
    }
}
