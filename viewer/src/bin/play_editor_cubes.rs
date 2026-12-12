//! Marching cubes for the map editor's volume ground (#714, play_editor_volume.rs): the surface between
//! a grid of samples' rock (a sample over 0) and air (0 or under), a cube of eight samples at a time.
//! **Demo-own**: the game has no editor and its ground is a height field (#653); the method is the
//! textbook one (Lorensen and Cline, 1987), its table made here rather than copied.
//!
//!  - **The table** (`table`, made once): for each of the 256 ways a cube's corners can be rock or air,
//!    the loops its surface makes, each the cube's edges it crosses in turn. They come from the cube's
//!    six faces: on a face, a segment between the midpoints of each two edges whose ends differ. A face
//!    with all four of its edges crossed (its rock corners across from each other) could be joined
//!    either way: its rock corners are kept apart and its air joined, the same rule on both sides of a
//!    face, so the cubes either side of it meet along the same segments and the surface has no crack.
//!    Each segment runs with the air on its left seen from outside the cube, so the segments link up
//!    into loops round the rock's corners, wound to face the air.
//!  - **A cube's faces** (`mesh`): each loop's corners are where the samples' line crosses 0 along its
//!    edges (`lerp`), three made into one triangle, four into two, more into a fan round their middle.
//!    A triangle's winding, (v1 - v0) x (v2 - v0), faces the air: the arena meets it from that side
//!    alone (arena.rs `Tri::volume`) and the floor's material draws that side alone. Its corners'
//!    normals are the samples' gradient there (central differences), so the rock is lit smooth. Only
//!    a face with two corners at one place is left out (a sample at 0 that three edges cross at):
//!    a sliver is kept, so the faces close round the rock to the bit; the arena leaves out what's
//!    thinner than its own test (arena.rs `volume_face`, under 1e-5 m across), which it can't face.
//!  - **Shared corners**: a corner on an edge two cubes share is reckoned from the same two samples in
//!    the same order whichever cube makes it (`mesh`'s `at` gives a sample's place by its index in the
//!    whole grid), so the two make it at the same place, to the bit: the chunks of
//!    play_editor_volume.rs meet with no crack.

use bevy::math::Vec3;
use std::sync::OnceLock;

/// A cube's edges, each the two corners it joins, the lower first (corner k is at (k & 1, k >> 1 & 1,
/// k >> 2 & 1) cells from the cube's least corner): the four along x, the four along y, the four along z.
pub(super) const EDGES: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

/// Corner `k`'s place in a cube (cells from its least corner).
fn corner(k: usize) -> [usize; 3] {
    [k & 1, k >> 1 & 1, k >> 2 & 1]
}

/// The surface's loops in a cube, by which of its corners are rock (`table`'s index, a bit a corner):
/// each loop the edges (`EDGES`) whose crossings are its corners, in turn, wound to face the air.
pub(super) type Loops = Vec<Vec<u8>>;

/// The table of loops (see the module's notes), made the first time it's asked for.
pub(super) fn table() -> &'static [Loops; 256] {
    static TABLE: OnceLock<[Loops; 256]> = OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(loops_of))
}

/// The edge joining corners `a` and `b` (`EDGES`' place).
fn edge(a: usize, b: usize) -> u8 {
    let pair = (a.min(b), a.max(b));
    EDGES.iter().position(|&e| e == pair).expect("two corners of one edge") as u8
}

/// The loops of a cube whose rock corners are the bits of `rock` (see the module's notes): each face's
/// segments, run with the air on their left seen from outside, linked edge to edge.
fn loops_of(rock: usize) -> Loops {
    let solid = |k: usize| rock >> k & 1 == 1;
    let at = |k: usize| corner(k).map(|c| c as f32);
    let mid = |e: u8| {
        let (a, b) = EDGES[e as usize];
        let (p, q) = (at(a), at(b));
        [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5, (p[2] + q[2]) * 0.5]
    };
    let mut next: [Option<u8>; 12] = [None; 12];
    for axis in 0..3 {
        for side in 0..2 {
            // (the face's corners round it in turn, and its outward normal)
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let c = |du: usize, dv: usize| (side << axis) | (du << u) | (dv << v);
            let ring = [c(0, 0), c(1, 0), c(1, 1), c(0, 1)];
            let mut normal = [0.0f32; 3];
            normal[axis] = if side == 1 { 1.0 } else { -1.0 };
            let edges: [u8; 4] = std::array::from_fn(|k| edge(ring[k], ring[(k + 1) % 4]));
            let crossed: Vec<usize> = (0..4).filter(|&k| solid(ring[k]) != solid(ring[(k + 1) % 4])).collect();
            let mut segments: Vec<(u8, u8, [f32; 3])> = vec![];
            match crossed.len() {
                2 => {
                    // (the air's side: the middle of the face's air corners)
                    let air: Vec<[f32; 3]> = ring.iter().filter(|&&k| !solid(k)).map(|&k| at(k)).collect();
                    let n = air.len() as f32;
                    let s = [0, 1, 2].map(|i| air.iter().map(|p| p[i]).sum::<f32>() / n);
                    segments.push((edges[crossed[0]], edges[crossed[1]], s));
                }
                4 => {
                    // (rock corners across from each other: each cut off by itself, the air joined
                    // through the face's middle)
                    let mut s = at(ring[0]);
                    s[u] = 0.5;
                    s[v] = 0.5;
                    for k in (0..4).filter(|&k| solid(ring[k])) {
                        segments.push((edges[(k + 3) % 4], edges[k], s));
                    }
                }
                _ => {}
            }
            for (a, b, s) in segments {
                // (from a to b with the air on its left seen from outside: ((b - a) x (s - a)) . normal > 0)
                let (p, q) = (mid(a), mid(b));
                let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                let w = [s[0] - p[0], s[1] - p[1], s[2] - p[2]];
                let cross = [d[1] * w[2] - d[2] * w[1], d[2] * w[0] - d[0] * w[2], d[0] * w[1] - d[1] * w[0]];
                let dot = cross[0] * normal[0] + cross[1] * normal[1] + cross[2] * normal[2];
                let (from, to) = if dot > 0.0 { (a, b) } else { (b, a) };
                debug_assert!(next[from as usize].is_none(), "edge {from} leaves twice in {rock:08b}");
                next[from as usize] = Some(to);
            }
        }
    }
    let mut out: Loops = vec![];
    let mut seen = [false; 12];
    for start in 0..12 {
        if seen[start] || next[start].is_none() {
            continue;
        }
        let mut lp = vec![];
        let mut e = start;
        while !seen[e] {
            seen[e] = true;
            lp.push(e as u8);
            e = next[e].expect("a closed loop") as usize;
        }
        out.push(lp);
    }
    out
}

/// A face of the surface (`mesh`): its corners' places and their normals (unit, toward the air).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Face {
    pub(super) v: [Vec3; 3],
    pub(super) n: [Vec3; 3],
}

/// A block of samples (`mesh`'s): `dims` along x, y and z, x fastest, then z, then y (`index`).
pub(super) struct Block<'a> {
    pub(super) values: &'a [f32],
    pub(super) dims: [usize; 3],
}

impl Block<'_> {
    /// Sample (x, y, z)'s place in `values`.
    pub(super) fn index(dims: [usize; 3], r: [usize; 3]) -> usize {
        (r[1] * dims[2] + r[2]) * dims[0] + r[0]
    }

    /// Sample `r`'s value.
    fn value(&self, r: [usize; 3]) -> f32 {
        self.values[Self::index(self.dims, r)]
    }

    /// The samples' gradient at `r` by central differences (one-sided at the block's sides), toward
    /// the rock.
    fn gradient(&self, r: [usize; 3]) -> Vec3 {
        let along = |axis: usize| {
            let (mut lo, mut hi) = (r, r);
            lo[axis] = r[axis].saturating_sub(1);
            hi[axis] = (r[axis] + 1).min(self.dims[axis] - 1);
            let span = (hi[axis] - lo[axis]).max(1) as f32;
            (self.value(hi) - self.value(lo)) / span
        };
        Vec3::new(along(0), along(1), along(2))
    }
}

/// How far from corner `a`'s value `va` toward `vb` the line between them crosses 0, as a share of
/// the way (0 to 1). One of them is rock (over 0), the other air.
fn lerp(va: f32, vb: f32) -> f32 {
    let d = va - vb;
    if d.abs() < 1e-12 { 0.5 } else { (va / d).clamp(0.0, 1.0) }
}

/// The surface's faces in the cubes of `block` whose least corners are in `cubes` (along x, y and z;
/// a cube's corners are its least corner and one more along each axis, and its normals take one more
/// round them, so the block holds those) and in a column `take` says yes to (x, z), into `out`. `at`
/// gives sample `r`'s place in the world: the same for a sample whichever block holds it (see the
/// module's notes).
pub(super) fn mesh(block: &Block, cubes: [std::ops::Range<usize>; 3], take: impl Fn(usize, usize) -> bool, at: impl Fn([usize; 3]) -> Vec3,
                   out: &mut Vec<Face>) {
    let table = table();
    for y in cubes[1].clone() {
        for z in cubes[2].clone() {
            for x in cubes[0].clone() {
                if !take(x, z) {
                    continue;
                }
                let r = [x, y, z];
                let place = |k: usize| {
                    let c = corner(k);
                    [r[0] + c[0], r[1] + c[1], r[2] + c[2]]
                };
                let rock = (0..8).fold(0usize, |m, k| m | ((block.value(place(k)) > 0.0) as usize) << k);
                if rock == 0 || rock == 255 {
                    continue;
                }
                // (each crossed edge's corner and normal, once)
                let mut made: [Option<(Vec3, Vec3)>; 12] = [None; 12];
                let mut cross = |e: u8| -> (Vec3, Vec3) {
                    *made[e as usize].get_or_insert_with(|| {
                        let (a, b) = EDGES[e as usize];
                        let (ra, rb) = (place(a), place(b));
                        let t = lerp(block.value(ra), block.value(rb));
                        let (pa, pb) = (at(ra), at(rb));
                        let g = block.gradient(ra).lerp(block.gradient(rb), t);
                        (pa + (pb - pa) * t, (-g).normalize_or(Vec3::Y))
                    })
                };
                for lp in &table[rock] {
                    let corners: Vec<(Vec3, Vec3)> = lp.iter().map(|&e| cross(e)).collect();
                    // (a face with two corners the same, a sample's own place three of its edges
                    // cross at, is left out: its three sides cancel each other, so the surface
                    // stays closed. A sliver isn't: its long sides are its neighbours')
                    let mut put = |a: (Vec3, Vec3), b: (Vec3, Vec3), c: (Vec3, Vec3)| {
                        if a.0 != b.0 && b.0 != c.0 && c.0 != a.0 {
                            out.push(Face { v: [a.0, b.0, c.0], n: [a.1, b.1, c.1] });
                        }
                    };
                    match corners.len() {
                        3 => put(corners[0], corners[1], corners[2]),
                        4 => {
                            put(corners[0], corners[1], corners[2]);
                            put(corners[0], corners[2], corners[3]);
                        }
                        m => {
                            // (a fan round the loop's middle: a loop of five or more corners may be
                            // bent, which a fan from one of its corners could fold over)
                            let mid = corners.iter().map(|c| c.0).sum::<Vec3>() / m as f32;
                            let up = corners.iter().map(|c| c.1).sum::<Vec3>().normalize_or(Vec3::Y);
                            for k in 0..m {
                                put((mid, up), corners[k], corners[(k + 1) % m]);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Each of the 256: every edge whose ends differ is in one loop once, no other is, and none is
    /// made for a cube all rock or all air.
    #[test]
    fn every_crossed_edge_is_in_one_loop() {
        for rock in 0..256usize {
            let loops = &table()[rock];
            let mut count = [0; 12];
            for lp in loops {
                assert!(lp.len() >= 3, "{rock:08b}: {lp:?}");
                for &e in lp {
                    count[e as usize] += 1;
                }
            }
            for (e, &(a, b)) in EDGES.iter().enumerate() {
                let crossed = (rock >> a & 1) != (rock >> b & 1);
                assert_eq!(count[e], crossed as usize, "{rock:08b} edge {e}");
            }
        }
    }

    /// One rock corner: one triangle round it, facing away from it (the air).
    #[test]
    fn a_lone_corner_is_faced_from_the_air() {
        for k in 0..8 {
            let values: Vec<f32> = (0..8).map(|c| if c == k { 1.0 } else { -1.0 }).collect();
            // (a block of the cube's eight corners alone: x fastest, then z, then y)
            let dims = [2, 2, 2];
            let mut block = vec![0.0; 8];
            for c in 0..8 {
                let p = corner(c);
                block[Block::index(dims, p)] = values[c];
            }
            let mut out = vec![];
            mesh(&Block { values: &block, dims }, [0..1, 0..1, 0..1], |_, _| true, |r| Vec3::new(r[0] as f32, r[1] as f32, r[2] as f32), &mut out);
            assert_eq!(out.len(), 1, "corner {k}");
            let f = out[0];
            let front = (f.v[1] - f.v[0]).cross(f.v[2] - f.v[0]);
            let c = corner(k).map(|c| c as f32);
            let toward = Vec3::from_array(c) - (f.v[0] + f.v[1] + f.v[2]) / 3.0;
            assert!(front.dot(toward) < 0.0, "corner {k}: {f:?}");
            assert!(f.n.iter().all(|n| n.dot(front) > 0.0), "corner {k}: its normals face the air too");
        }
    }

    /// A ball of rock in a block: its faces close round it (each edge two faces', run each way once,
    /// to the bit) and face out, and its corners are on the ball.
    #[test]
    fn a_ball_is_closed_and_faced_out() {
        let dims = [12, 12, 12];
        let centre = Vec3::splat(5.3);
        let mut values = vec![0.0; dims[0] * dims[1] * dims[2]];
        for y in 0..dims[1] {
            for z in 0..dims[2] {
                for x in 0..dims[0] {
                    values[Block::index(dims, [x, y, z])] = 3.7 - Vec3::new(x as f32, y as f32, z as f32).distance(centre);
                }
            }
        }
        let mut out = vec![];
        mesh(&Block { values: &values, dims }, [0..11, 0..11, 0..11], |_, _| true, |r| Vec3::new(r[0] as f32, r[1] as f32, r[2] as f32), &mut out);
        assert!(out.len() > 100);
        let key = |p: Vec3| p.to_array().map(f32::to_bits);
        let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
        for f in &out {
            for k in 0..3 {
                let (a, b) = (key(f.v[k]), key(f.v[(k + 1) % 3]));
                *edges.entry((a, b)).or_default() += 1;
                *edges.entry((b, a)).or_default() -= 1;
            }
            let front = (f.v[1] - f.v[0]).cross(f.v[2] - f.v[0]);
            let mid = (f.v[0] + f.v[1] + f.v[2]) / 3.0;
            assert!(front.dot(mid - centre) > 0.0, "{f:?}");
            for v in f.v {
                assert!((v.distance(centre) - 3.7).abs() < 0.2, "{v}");
            }
        }
        assert!(edges.values().all(|&n| n == 0), "an edge with no face across it");
    }
}
