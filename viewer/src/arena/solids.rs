//! The collision of a thing made of many closed solids (#1022: Reloaded's own models, own_models.rs),
//! put into the arena beside the level's and the map editor's pieces. The game has no such thing: its
//! largest object is tens of metres across and a rock is one closed shape; the capital ship is 800 m
//! long and two thousand boxes and wedges that run into each other. What differs from a piece's
//! (`Arena::place`):
//!
//!  - **A body a solid** (`Tri::body`), all of one object number. Whether a point is in a rock is asked by
//!    counting the crossings of one body's faces (`Arena::inside`), which only holds for one closed shape:
//!    in two that overlap, taken as one body, a point in both counts as outside.
//!  - **The cells a triangle is really over** (`cells_under`), not all those of its box: a deck plate 290 m
//!    long that runs askew is in some 300 cells and its box in 15,000. For the ship that's 0.65 to 0.72
//!    million entries at any turn where the boxes make 0.91 million square to the axes and 2.4 at 45
//!    degrees, and each query looks through a third as many triangles.
//!  - **Standing still again after a move** (`stand_solids` with its number): a thing the editor moves has
//!    copies of its triangles that every query near it looks through one by one (`Moving`, made for a
//!    hummer's 588): too many here to leave so once it's let go.
//!  - **Triangles used again**: a thing the editor deletes leaves its triangles in the arena, met by nothing
//!    (`Arena::take_out`), and its undo puts another in. Here that one takes the triangles left behind, so
//!    a night of placing and undoing doesn't fill the arena.

use super::*;

/// How far (m) past a triangle, seen from above, the cells it's kept in go: half of what a ray goes on by
/// between the cells it looks in (`Arena::ray_tri_where`: half a cell), so that of the two places it looks
/// from on either side of where it crosses the triangle the nearer is in one of them. A box's cells are
/// generous enough without it, `cells_under`'s aren't.
const REACH: f32 = CELL * 0.25;

/// A thing's collision as closed solids, in its own frame.
#[derive(Clone, Debug, Default)]
pub struct Solids {
    /// every triangle's corners, a solid's after another's, each wound to face out of its solid
    tris: Vec<[Vec3; 3]>,
    /// where each solid's triangles end in `tris`
    ends: Vec<u32>,
    /// the game's world material of all of it
    material: u8,
}

impl Solids {
    /// The solids `tris` are, each the triangles that hang together by their corners (to the millimetre,
    /// as `shell` pairs them), in the order their first triangles come. Two that touch corner to corner
    /// are one: their faces are crossed as one closed shape's.
    pub fn of(tris: &[[Vec3; 3]], material: u8) -> Solids {
        /// The corner that stands for `i`'s solid.
        fn root(of: &mut [u32], mut i: u32) -> u32 {
            while of[i as usize] != i {
                of[i as usize] = of[of[i as usize] as usize];
                i = of[i as usize];
            }
            i
        }
        let mut corners: HashMap<bevy::math::IVec3, u32> = HashMap::new();
        let mut of: Vec<u32> = vec![];
        let mut first = Vec::with_capacity(tris.len());
        for t in tris {
            let c = t.map(|v| *corners.entry((v * 1000.0).round().as_ivec3()).or_insert_with(|| {
                of.push(of.len() as u32);
                of.len() as u32 - 1
            }));
            for other in [c[1], c[2]] {
                let (a, b) = (root(&mut of, c[0]), root(&mut of, other));
                of[a.max(b) as usize] = a.min(b);
            }
            first.push(c[0]);
        }
        let mut places: HashMap<u32, usize> = HashMap::new();
        let mut solids: Vec<Vec<[Vec3; 3]>> = vec![];
        for (t, c) in tris.iter().zip(first) {
            let at = *places.entry(root(&mut of, c)).or_insert_with(|| {
                solids.push(vec![]);
                solids.len() - 1
            });
            solids[at].push(*t);
        }
        let mut out = Solids { material, ..Default::default() };
        for s in solids {
            out.tris.extend(s);
            out.ends.push(out.tris.len() as u32);
        }
        out
    }

    /// How many triangles, and how many solids.
    pub fn size(&self) -> (usize, usize) {
        (self.tris.len(), self.ends.len())
    }

    /// Every triangle's corners, in its own frame.
    pub fn triangles(&self) -> &[[Vec3; 3]] {
        &self.tris
    }

    /// Each solid's triangles' places in `tris`.
    fn spans(&self) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        let starts = std::iter::once(0).chain(self.ends.iter().copied());
        starts.zip(&self.ends).map(|(a, &b)| a as usize..b as usize)
    }
}

/// The cells of the index within REACH of triangle `v` seen from above, each once: row by row, those its
/// part in the row reaches along x.
fn cells_under(v: &[Vec3; 3], mut each: impl FnMut((i32, i32))) {
    let (lo, hi) = (v[0].z.min(v[1].z).min(v[2].z), v[0].z.max(v[1].z).max(v[2].z));
    for row in cell(0.0, lo - REACH).1..=cell(0.0, hi + REACH).1 {
        let (near, far) = (row as f32 * CELL - REACH, (row + 1) as f32 * CELL + REACH);
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for k in 0..3 {
            let (a, b) = (v[k], v[(k + 1) % 3]);
            // (its corners in the row, and where its sides go in and out of it)
            if a.z >= near && a.z <= far {
                (x0, x1) = (x0.min(a.x), x1.max(a.x));
            }
            for line in [near, far] {
                if (a.z < line) != (b.z < line) {
                    let x = a.x + (b.x - a.x) * ((line - a.z) / (b.z - a.z));
                    (x0, x1) = (x0.min(x), x1.max(x));
                }
            }
        }
        if x0 <= x1 {
            for column in cell(x0 - REACH, 0.0).0..=cell(x1 + REACH, 0.0).0 {
                each((column, row));
            }
        }
    }
}

/// The cells some triangles are over (`cells_under`) and, cell by cell, which of them are over it: made
/// whole before it goes into the arena's index or comes out of it, so each cell's list is looked up once
/// and not once a triangle.
struct Cover {
    /// the first cell (its least x and z), and how many there are along x
    from: (i32, i32),
    wide: usize,
    /// where each cell's triangles end in `tris`, row by row
    ends: Vec<u32>,
    /// the triangles' places, a cell's in order
    tris: Vec<u32>,
}

impl Cover {
    /// The cells `tris` are over, the first triangle's place `first`.
    fn of(tris: &[Tri], first: u32) -> Cover {
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for v in tris.iter().flat_map(|t| t.v) {
            (lo, hi) = (lo.min(Vec2::new(v.x, v.z)), hi.max(Vec2::new(v.x, v.z)));
        }
        if tris.is_empty() {
            (lo, hi) = (Vec2::ZERO, Vec2::ZERO);
        }
        let (from, to) = (cell(lo.x - REACH, lo.y - REACH), cell(hi.x + REACH, hi.y + REACH));
        let (wide, deep) = ((to.0 - from.0 + 1) as usize, (to.1 - from.1 + 1) as usize);
        let at = |c: (i32, i32)| (c.1 - from.1) as usize * wide + (c.0 - from.0) as usize;
        // (counted first, then each triangle put in its cells' lists, which end up in order)
        let mut starts = vec![0u32; wide * deep + 1];
        for t in tris {
            cells_under(&t.v, |c| starts[at(c) + 1] += 1);
        }
        for k in 1..starts.len() {
            starts[k] += starts[k - 1];
        }
        let mut next = starts.clone();
        let mut listed = vec![0u32; *starts.last().unwrap_or(&0) as usize];
        for (i, t) in tris.iter().enumerate() {
            cells_under(&t.v, |c| {
                let n = &mut next[at(c)];
                listed[*n as usize] = first + i as u32;
                *n += 1;
            });
        }
        Cover { from, wide, ends: starts.split_off(1), tris: listed }
    }

    /// Each cell with a triangle over it, and those triangles.
    fn cells(&self) -> impl Iterator<Item = ((i32, i32), &[u32])> {
        let starts = std::iter::once(0).chain(self.ends.iter().copied());
        starts.zip(&self.ends).enumerate().filter(|(_, (a, b))| a < b).map(|(k, (a, &b))| {
            ((self.from.0 + (k % self.wide) as i32, self.from.1 + (k / self.wide) as i32), &self.tris[a as usize..b as usize])
        })
    }
}

impl Arena {
    /// Puts `solids`, placed by `at`, into the current map's arena: solid as a level's placed objects are,
    /// all of one object number, which is given back (#622: what the map editor's selection moves and
    /// deletes it by, `movable`, `take_out`). With `object`, the number these solids have there, they
    /// stand at `at` from now on instead of where they stood, after the editor moved them (`move_object`),
    /// and keep it. On the flat test floor (no arena) an arena of its ground at `ground` is made first. In
    /// place when nothing else holds the shared arena (as between the frame's systems, `shape_ground`),
    /// else in a copy that takes its place (as `place`'s).
    pub fn stand_solids(solids: &Solids, at: Mat4, object: Option<u32>, ground: f32) -> u32 {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let shared = slot.get_or_insert_with(|| Arc::new(Arena::flat(ground)));
        if let Some(a) = Arc::get_mut(shared) {
            return a.put_solids(solids, at, object);
        }
        let mut a = shared.duplicate();
        let object = a.put_solids(solids, at, object);
        *shared = Arc::new(a);
        object
    }

    /// `stand_solids` on this arena.
    fn put_solids(&mut self, solids: &Solids, at: Mat4, object: Option<u32>) -> u32 {
        let known = object.and_then(|o| Some((self.solids_of(o, solids)?, o)));
        let number = known.map_or(self.next_object, |k| k.1);
        let first = match known.map(|k| k.0).or_else(|| self.spare_solids(solids)) {
            // (in already: out of the cells they were in, and standing where they're put from now on)
            Some(body) => {
                let first = self.spans[body].0 as usize;
                self.uncover(first, first + solids.tris.len());
                for d in &self.detached[body..body + solids.ends.len()] {
                    d.store(false, Ordering::Relaxed);
                }
                self.moving.get_mut().unwrap_or_else(|e| e.into_inner()).retain(|m| m.object != number);
                for (t, v) in self.tris[first..].iter_mut().zip(&solids.tris) {
                    (t.material, t.object) = (solids.material, Some(number));
                    t.stand(v.map(|p| at.transform_point3(p)));
                }
                first
            }
            None => {
                let first = self.tris.len();
                for s in solids.spans() {
                    let from = self.tris.len();
                    for v in &solids.tris[s] {
                        let mut t = Tri { material: solids.material, object: Some(number), volume: false, ..Arena::blank(Vec3::ZERO, self.bodies) };
                        t.stand(v.map(|p| at.transform_point3(p)));
                        self.tris.push(t);
                    }
                    self.new_body(from);
                }
                self.has_objects |= self.tris.len() > first;
                first
            }
        };
        self.cover(first, first + solids.tris.len());
        self.next_object = self.next_object.max(number + 1);
        number
    }

    /// The first of the bodies `solids` are in this arena as object `object`, which `put_solids` put in one
    /// after another; none if that object isn't as many solids of these sizes.
    fn solids_of(&self, object: u32, solids: &Solids) -> Option<usize> {
        let body = self.spans.iter().position(|&(a, b)| a < b && self.tris[a as usize].object == Some(object))?;
        let spans = self.spans.get(body..body + solids.ends.len())?;
        spans.iter().zip(solids.spans()).all(|(&(a, b), s)| (b - a) as usize == s.len()).then_some(body)
    }

    /// The first of the bodies that `solids` left in this arena when the editor took them out
    /// (`take_out`: every one `detached`, and no copy that moves), if they did.
    fn spare_solids(&self, solids: &Solids) -> Option<usize> {
        let gone = |b: usize| self.detached[b].load(Ordering::Relaxed);
        let mut seen: HashSet<u32> = HashSet::new();
        (0..self.spans.len()).filter(|&b| gone(b)).find_map(|b| {
            let (a, end) = self.spans[b];
            let object = (a < end).then(|| self.tris[a as usize].object).flatten()?;
            if !seen.insert(object) || self.moving_place(object).is_some() {
                return None;
            }
            self.solids_of(object, solids).filter(|&body| (body..body + solids.ends.len()).all(gone))
        })
    }

    /// Triangles `first` to `end` put in the cells they're over (`Cover`), in their places in each cell's
    /// list (the triangles' order, which `unindex` and `empty_body` count on).
    fn cover(&mut self, first: usize, end: usize) {
        for (c, tris) in Cover::of(&self.tris[first..end], first as u32).cells() {
            let list = self.cells.entry(c).or_default();
            let at = list.partition_point(|&i| i < first as u32);
            list.splice(at..at, tris.iter().copied());
        }
    }

    /// Triangles `first` to `end` taken out of the cells `cover` put them in, where they are now.
    fn uncover(&mut self, first: usize, end: usize) {
        for (c, _) in Cover::of(&self.tris[first..end], first as u32).cells() {
            let Some(list) = self.cells.get_mut(&c) else { continue };
            let from = list.partition_point(|&i| i < first as u32);
            let to = list.partition_point(|&i| i < end as u32);
            list.drain(from..to);
            if list.is_empty() {
                self.cells.remove(&c);
            }
        }
    }
}

impl Tri {
    /// Its corners at `v`, and the ways it faces by them (as `Arena::add` makes them).
    fn stand(&mut self, v: [Vec3; 3]) {
        let front = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        (self.v, self.front, self.n) = (v, front, if front.y < 0.0 { -front } else { front });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own_models::{by_name, OwnModel};
    use bevy::math::Quat;

    /// A box's twelve triangles from `lo` to `hi`, each wound to face out.
    fn box_tris(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        // (a corner by its number's bits: 1 the far x, 2 the far y, 4 the far z)
        let c = |k: usize| Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
        [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].into_iter()
            .flat_map(|q| [[c(q[0]), c(q[1]), c(q[2])], [c(q[0]), c(q[2]), c(q[3])]]).collect()
    }

    /// A run of numbers from 0 to 1 that repeats (a small xorshift): the places the tests ask about.
    struct Dice(u32);

    impl Dice {
        fn roll(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            (self.0 >> 8) as f32 / (1 << 24) as f32
        }

        /// A place in the box `lo`..`hi`.
        fn within(&mut self, lo: Vec3, hi: Vec3) -> Vec3 {
            lo + (hi - lo) * Vec3::new(self.roll(), self.roll(), self.roll())
        }

        /// A way: evenly round, and up or down.
        fn way(&mut self) -> Vec3 {
            let (turn, y) = (self.roll() * std::f32::consts::TAU, self.roll() * 2.0 - 1.0);
            let flat = (1.0 - y * y).sqrt();
            Vec3::new(turn.cos() * flat, y, turn.sin() * flat)
        }
    }

    /// The capital ship (own_models.rs), what all this is for.
    fn ship() -> (&'static OwnModel, Solids) {
        let m = by_name("capital_ship").unwrap();
        (m, m.solids().unwrap())
    }

    /// The corners of the box `lo`..`hi` turned by `yaw` and moved to `at`, for `Arena::hull_triangles`.
    fn box_at(lo: Vec3, hi: Vec3, yaw: f32, at: Vec3) -> Vec<Vec3> {
        let place = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at);
        (0..8).map(|k| place.transform_point3(Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y },
                                                        if k & 4 == 0 { lo.z } else { hi.z }))).collect()
    }

    /// Two boxes apart and one that overlaps the first are three solids, whatever order their triangles
    /// come in; a triangle that shares a corner with one joins it.
    #[test]
    fn triangles_are_sorted_into_solids() {
        let (a, b, c) = (box_tris(Vec3::ZERO, Vec3::ONE), box_tris(Vec3::splat(5.0), Vec3::splat(6.0)), box_tris(Vec3::splat(0.5), Vec3::splat(1.5)));
        let mixed: Vec<[Vec3; 3]> = (0..12).flat_map(|i| [a[i], b[i], c[i]]).collect();
        let s = Solids::of(&mixed, 3);
        assert_eq!(s.size(), (36, 3));
        assert_eq!(s.tris, [a.clone(), b, c].concat());
        assert_eq!(s.spans().collect::<Vec<_>>(), [0..12, 12..24, 24..36]);
        let touching = [a, vec![[Vec3::ONE, Vec3::new(2.0, 1.0, 1.0), Vec3::new(1.0, 2.0, 1.0)]]].concat();
        assert_eq!(Solids::of(&touching, 3).size(), (13, 1));
        assert_eq!(Solids::of(&[], 3).size(), (0, 0));
    }

    /// A triangle's cells are the ones within REACH of it, and no others: every cell with a point of the
    /// triangle that near is among them, once, and every one of them comes within REACH (each way) of it.
    #[test]
    fn a_triangle_is_kept_in_the_cells_it_is_over() {
        let mut dice = Dice(7);
        for round in 0..200 {
            let size = if round % 2 == 0 { 3.0 } else { 40.0 };
            let v = [(); 3].map(|_| dice.within(Vec3::splat(-size), Vec3::splat(size)));
            let mut cells = vec![];
            cells_under(&v, |c| cells.push(c));
            let once: HashSet<(i32, i32)> = cells.iter().copied().collect();
            assert_eq!(once.len(), cells.len(), "a cell twice");
            let mut met: HashSet<(i32, i32)> = HashSet::new();
            for _ in 0..400 {
                let (a, b) = (dice.roll(), dice.roll());
                let (a, b) = if a + b > 1.0 { (1.0 - a, 1.0 - b) } else { (a, b) };
                let p = v[0] + (v[1] - v[0]) * a + (v[2] - v[0]) * b;
                for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 0.0)] {
                    met.insert(cell(p.x + dx * REACH * 0.999, p.z + dz * REACH * 0.999));
                }
            }
            assert!(met.is_subset(&once), "{v:?} is near {:?}", met.difference(&once).next());
            for c in once {
                // (the cell with REACH round it meets the triangle: a thin upright box and the triangle)
                let lo = Vec3::new(c.0 as f32 * CELL - REACH, -size, c.1 as f32 * CELL - REACH);
                let hull = box_at(lo - Vec3::splat(1e-2), lo + Vec3::new(CELL + 2.0 * REACH, 2.0 * size, CELL + 2.0 * REACH) + Vec3::splat(1e-2), 0.0, Vec3::ZERO);
                assert!(convex_meet(&hull, &v), "{v:?} is nowhere near cell {c:?}");
            }
        }
    }

    /// What an arena says at a thousand places in and round the box `lo`..`hi`: the floor under each, the
    /// first thing a ray from it meets, whether it's in a solid, whether a body there is pushed by a wall,
    /// and, where it isn't, where a character's step from there ends. In millimetres: two triangles that
    /// meet at a place give one answer whichever is looked at first. (Not where `push_out` leaves a body in
    /// a corner: it goes wall by wall, in the order the cells give them.)
    fn answers(a: &Arena, lo: Vec3, hi: Vec3) -> Vec<[Option<i32>; 6]> {
        let mm = |x: f32| (x * 1000.0).round() as i32;
        let mut dice = Dice(1022);
        (0..1000).map(|_| {
            let (p, way) = (dice.within(lo, hi), dice.way());
            let at = Vec2::new(p.x, p.z);
            let pushed = a.push_out(at, 0.4, p.y, p.y + 1.8, 0.5, Body::Character) != at;
            let step = (!pushed).then(|| a.move_body(at, at + Vec2::new(way.x, way.z) * 3.0, 0.4, p.y, p.y + 1.8, 0.5, None, Mover::Player));
            [a.floor_below(p.x, p.z, p.y, Body::Character).map(|f| mm(f.0)), a.ray(p, way, 300.0).map(mm), a.inside(p).map(|_| 1), Some(pushed as i32),
             step.map(|s| mm(s.x)), step.map(|s| mm(s.y))]
        }).collect()
    }

    /// The ship put in by `put_solids` is met as if every one of its triangles were looked at, by the
    /// queries that go through the cells: the same answers at a thousand places as from an arena that has
    /// each solid as a piece of its own, in all the cells of its triangles' boxes. Placed turned and in the
    /// air, beside another piece. Its index is a third as large there or less.
    #[test]
    fn the_ship_is_met_as_its_solids_are() {
        let (_, solids) = ship();
        let at = Mat4::from_rotation_translation(Quat::from_rotation_y(0.6), Vec3::new(30.0, 5.0, -20.0));
        let crate_ = box_tris(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 3.0, 2.0)).into_iter().map(|t| (t, 1)).collect::<Vec<_>>();
        let (mut a, _) = Arena::flat(0.0).with_piece(&crate_, Mat4::IDENTITY);
        let began = std::time::Instant::now();
        let object = a.put_solids(&solids, at, None);
        let put = began.elapsed().as_secs_f32() * 1000.0;
        assert_eq!((object, a.next_object, a.has_objects()), (1, 2, true));
        let (mut each, _) = Arena::flat(0.0).with_piece(&crate_, Mat4::IDENTITY);
        for s in solids.spans() {
            let tris: Vec<([Vec3; 3], u8)> = solids.tris[s].iter().map(|&t| (t, 3)).collect();
            each = each.with_piece(&tris, at).0;
        }
        assert_eq!(a.tris.len(), each.tris.len());
        assert!(a.solid_shell.iter().all(|&s| s), "a solid that isn't closed");
        let entries = |a: &Arena| a.cells.values().map(|c| c.len()).sum::<usize>();
        println!("put in in {put:.0} ms: {:?} triangles and solids, {} entries in {} cells, {} by the boxes", solids.size(), entries(&a), a.cells.len(), entries(&each));
        assert!(entries(&a) * 5 < entries(&each) * 2);
        let (lo, hi) = (Vec3::new(-400.0, -5.0, -330.0), Vec3::new(460.0, 165.0, 290.0));
        assert_eq!(answers(&a, lo, hi), answers(&each, lo, hi));
        // (among the rooms and round the bay, where most of the solids are)
        let mid = |x: f32, y: f32, z: f32| at.transform_point3(Vec3::new(x, y, z));
        let (lo, hi) = (mid(-55.0, 75.0, 0.0) - Vec3::new(50.0, 0.0, 50.0), mid(-55.0, 130.0, 0.0) + Vec3::new(50.0, 0.0, 50.0));
        assert_eq!(answers(&a, lo, hi), answers(&each, lo, hi));
    }

    /// Moved by the editor and stood still again, the ship is met where it went and no longer where it
    /// was, as one put in there to begin with, by the number it had; another thing's collision is left
    /// alone, and it can be moved again from there. One put in after it was deleted takes its triangles,
    /// wherever it's put, under a number of its own; one put in while it stands has its own.
    #[test]
    fn a_moved_ship_stands_still_again() {
        let (_, solids) = ship();
        let (from, to) = (Mat4::IDENTITY, Mat4::from_rotation_translation(Quat::from_rotation_y(2.0), Vec3::new(60.0, 15.0, 40.0)));
        let crate_ = box_tris(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 3.0, 2.0)).into_iter().map(|t| (t, 1)).collect::<Vec<_>>();
        let mut a = Arena::flat(0.0);
        let object = a.put_solids(&solids, from, None);
        let mut a = a.with_piece(&crate_, Mat4::IDENTITY).0;
        assert_eq!(a.movable(object, from), Ok(()));
        assert!(a.move_object(object, to));
        let (lo, hi) = (Vec3::new(-420.0, -5.0, -420.0), Vec3::new(480.0, 170.0, 480.0));
        let moving = answers(&a, lo, hi);
        let began = std::time::Instant::now();
        assert_eq!(a.put_solids(&solids, to, Some(object)), object);
        println!("stood still again in {:.0} ms", began.elapsed().as_secs_f32() * 1000.0);
        assert_eq!(a.moving_place(object), None);
        let mut fresh = Arena::flat(0.0);
        assert_eq!(fresh.put_solids(&solids, to, None), object);
        let fresh = fresh.with_piece(&crate_, Mat4::IDENTITY).0;
        assert_eq!((&a.cells, &a.spans, a.next_object), (&fresh.cells, &fresh.spans, fresh.next_object));
        assert_eq!(answers(&a, lo, hi), answers(&fresh, lo, hi));
        assert_eq!(moving, answers(&fresh, lo, hi), "met differently while it moved");
        // (moved again from where it stands, deleted, and the undo's put in: its triangles, a new number)
        assert_eq!(a.movable(object, to), Ok(()));
        assert!(a.move_object(object, from));
        assert_eq!(a.spare_solids(&solids), None, "taken from one that moves");
        assert!(a.take_out(object));
        assert_eq!(a.put_solids(&solids, to, None), object + 2);
        assert_eq!((&a.cells, a.tris.len(), a.next_object), (&fresh.cells, fresh.tris.len(), object + 3));
        assert_eq!(answers(&a, lo, hi), answers(&fresh, lo, hi));
        assert!(!a.take_out(object), "its old number is nothing's");
        // (a second beside it, given a number that isn't these solids': the piece keeps that)
        assert_eq!(a.put_solids(&solids, from, Some(object + 1)), object + 3);
        assert_eq!(a.tris.len(), fresh.tris.len() + solids.tris.len());
        assert!(a.ray_object(Vec3::new(0.0, 10.0, 0.0), Vec3::NEG_Y, 20.0).is_some_and(|h| h.1 == Some(object as usize + 1)));
    }

    /// The bay lets the game's troop ship through (#1022), whatever way it's turned: its outline seen from
    /// above, as high as it is, meets nothing of the ship from under its keel up to where the troop ship's
    /// feet are 5 m over the walkway, whose floor is 79.8 m over the keel (5 m under the file's origin,
    /// `capital_ship.py` FLOOR), with 3.5 m to spare all round. (It has 4.0 m, at 45 degrees off a
    /// jetty; with its feet 7 m over the walkway it's in the dome.)
    #[test]
    fn a_troop_ship_fits_through_the_bay() {
        /// The troop ship's outline seen from above (m: to the side, and to its tail), from its middle, and
        /// its height: h_1e50b5e0 of sdm_e10, its convex hull to 0.1 m outward.
        const OUTLINE: [(f32, f32); 9] = [(0.0, -26.9), (2.0, -24.7), (18.5, 13.9), (18.5, 20.6), (1.4, 26.9), (-1.4, 26.9), (-18.5, 20.6), (-18.5, 13.9), (-2.0, -24.7)];
        const HEIGHT: f32 = 19.8;
        let (_, solids) = ship();
        let mut a = Arena::flat(-1000.0);
        a.put_solids(&solids, Mat4::IDENTITY, None);
        // (the bay's axis: `capital_ship.py` BAY, 0.28 units aft)
        let axis = Vec3::new(-0.28 * 800.0 / 9.68, 0.0, 0.0);
        let met = |turn: usize, feet: f32, spare: f32| {
            let place = Mat4::from_rotation_translation(Quat::from_rotation_y(turn as f32 * 15f32.to_radians()), axis + Vec3::Y * feet);
            let hull: Vec<Vec3> = OUTLINE.iter().map(|&(x, z)| Vec2::new(x, z)).map(|p| p + p.normalize() * spare)
                .flat_map(|p| [0.0, HEIGHT].map(|y| place.transform_point3(Vec3::new(p.x, y, p.y)))).collect();
            a.hull_triangles(&hull).first().copied()
        };
        for turn in 0..24 {
            for feet in (-40..=84).step_by(2) {
                let feet = feet as f32;
                assert_eq!(met(turn, feet, 3.5), None, "turned {} degrees, its feet at {feet} m, it meets the ship", turn * 15);
            }
        }
        // (the test does meet the bay's wall, and the dome)
        assert!(met(0, 55.0, 20.0).is_some() && met(0, 87.0, 0.0).is_some());
    }
}
