//! The collision of a thing that is put into the arena more than once, under one number (#1016: a ship the map
//! editor placed, bf_play's play_ships.rs, which stands anew on its legs wherever it comes to rest). What else the
//! editor puts down is put in once and moved from there (`Arena::movable`): a copy of its triangles goes where it goes, and
//! every query near it looks through that one by one. That is right for a crate, and for a ship while it is dragged. But a
//! ship has up to 24,000 triangles, its ramp is turned to the ground under it, and people walk about in it. So where it comes to
//! rest its collision goes into the cells as any piece's does, and what it had there goes out of the arena for good, not
//! just out of the queries (`Arena::take_out`): a night of placing and undoing doesn't fill it.

use super::*;

impl Arena {
    /// Puts a thing's collision into the current map's arena, `tris` and `blocker` placed by `at` as `place_with_blocker` has
    /// them: under `object`, its number there, in place of what it had, moved or not; or under the next number, which is
    /// given back with the arena. On the flat test floor (no arena) an arena of its ground at `ground` is made first. In place when
    /// nothing else holds the shared arena (as between the frame's systems, `shape_ground`), else in a copy that takes its place.
    pub fn stand(tris: &[([Vec3; 3], u8)], blocker: &[([Vec3; 3], u8)], at: Mat4, object: Option<u32>, ground: f32) -> (Arc<Arena>, u32) {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let a = slot.take().map_or_else(|| Arena::flat(ground), |a| Arc::try_unwrap(a).unwrap_or_else(|a| a.duplicate()));
        let (a, object) = a.stood(tris, blocker, at, object);
        let a = Arc::new(a);
        *slot = Some(a.clone());
        (a, object)
    }

    /// `stand` on this arena.
    fn stood(mut self, tris: &[([Vec3; 3], u8)], blocker: &[([Vec3; 3], u8)], at: Mat4, object: Option<u32>) -> (Arena, u32) {
        if let Some(object) = object {
            self.strike_out(object);
        }
        // (a piece takes the next number: this one's own, and the one that is next goes on from where it was)
        let next = self.next_object;
        self.next_object = object.unwrap_or(next);
        let (mut a, object) = self.with_piece(tris, at);
        a.next_object = next.max(object + 1);
        (a.with_blocker(blocker, at, object, None), object)
    }

    /// Takes object `object`'s collision out of the current map's arena, its triangles with it, in place or in a copy as `stand`. False
    /// if it has none there.
    pub fn strike(object: u32) -> bool {
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let Some(shared) = slot.as_mut() else { return false };
        if let Some(a) = Arc::get_mut(shared) {
            return a.strike_out(object);
        }
        let mut a = shared.duplicate();
        let had = a.strike_out(object);
        *shared = Arc::new(a);
        had
    }

    /// `strike` on this arena: its bodies emptied (`empty_body`), and the copy that moves dropped. If nothing else moves or is taken
    /// out, the queries go by the cells alone again (`moves`).
    fn strike_out(&mut self, object: u32) -> bool {
        let bodies: Vec<u32> = (0..self.spans.len() as u32).filter(|&b| {
            let (first, end) = self.spans[b as usize];
            first < end && self.tris[first as usize].object == Some(object)
        }).collect();
        for &b in &bodies {
            self.empty_body(b);
            self.detached[b as usize] = AtomicBool::new(false);
        }
        let moving = self.moving.get_mut().unwrap_or_else(|e| e.into_inner());
        moving.retain(|m| m.object != object);
        let moves = !moving.is_empty() || self.detached.iter().any(|d| d.load(Ordering::Relaxed));
        self.moves = AtomicBool::new(moves);
        !bodies.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box's twelve triangles from `lo` to `hi`, each wound to face out, of world material 2.
    fn boxed(lo: Vec3, hi: Vec3) -> Vec<([Vec3; 3], u8)> {
        // (a corner by its number's bits: 1 the far x, 2 the far y, 4 the far z)
        let c = |k: usize| Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
        [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].into_iter()
            .flat_map(|q| [[c(q[0]), c(q[1]), c(q[2])], [c(q[0]), c(q[2]), c(q[3])]]).map(|t| (t, 2)).collect()
    }

    /// The height of the floor at (x, z) for a player and for a thing, which a blocker doesn't hold.
    fn floors(a: &Arena, x: f32, z: f32) -> (Option<f32>, Option<f32>) {
        let floor = |body| a.floor_below(x, z, 50.0, body).map(|f| f.0);
        (floor(Body::Player), floor(Body::Thing))
    }

    /// A thing that stands anew is met where it stands now and nowhere else, under the number it had, its blocker by people alone; and what
    /// was put in before it and after it, and the editor's ground, stay as they were. When it is struck out the arena is as big as before.
    #[test]
    fn a_thing_stands_anew_under_its_number() {
        let (thing, rail) = (boxed(Vec3::new(-2.0, 0.0, -3.0), Vec3::new(2.0, 1.0, 3.0)), boxed(Vec3::new(-2.0, 1.0, -3.0), Vec3::new(-1.0, 2.0, 3.0)));
        let piece = boxed(Vec3::splat(-1.0), Vec3::ONE);
        let at = |x: f32, z: f32| Mat4::from_translation(Vec3::new(x, 3.0, z));
        let grid = GroundGrid { origin: Vec2::splat(-64.0), spacing: 4.0, cells: 32 };
        let heights: Vec<f32> = (0..grid.side() * grid.side()).map(|k| (k % 7) as f32 * 0.25).collect();
        let (a, first) = Arena::flat(0.0).with_piece(&piece, at(20.0, 0.0));
        let (a, ship) = a.stood(&thing, &rail, at(0.0, 0.0), None);
        let (a, last) = a.with_ground(grid, &heights).with_piece(&piece, at(-20.0, 0.0));
        assert_eq!((first, ship, last, a.next_object), (0, 1, 2, 3));
        assert_eq!((floors(&a, 0.5, 0.5), floors(&a, -1.5, 0.5)), ((Some(4.0), Some(4.0)), (Some(5.0), Some(4.0))));
        let (size, others) = (a.stats().0, |a: &Arena| [floors(a, 20.0, 0.3), floors(a, -20.0, 0.3), floors(a, 41.0, 17.0), floors(a, -37.0, 9.0)]);
        let before = others(&a);
        assert_eq!(before[..2], [(Some(4.0), Some(4.0)); 2]);

        // (turned a quarter to the left, its left side is behind)
        let turned = Mat4::from_rotation_translation(bevy::math::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::new(8.0, 6.0, 8.0));
        let ground = floors(&a, 0.5, 0.5).0.map(|_| a.ground(0.5, 0.5)).expect("a floor");
        let (a, same) = a.stood(&thing, &rail, turned, Some(ship));
        assert_eq!((same, a.next_object, a.stats().0), (ship, 3, size));
        assert_eq!(floors(&a, 0.5, 0.5), (ground, ground), "it is still met where it stood");
        assert_eq!((floors(&a, 10.5, 8.5), floors(&a, 8.5, 9.5)), ((Some(7.0), Some(7.0)), (Some(8.0), Some(7.0))));
        assert_eq!(others(&a), before);

        let mut a = a;
        assert!(a.strike_out(ship) && !a.strike_out(ship), "struck out once");
        assert_eq!((a.stats().0, floors(&a, 10.5, 8.5).0), (size - thing.len() - rail.len(), a.ground(10.5, 8.5)));
        assert_eq!(others(&a), before);
    }

    /// One that was moved from where it stood is no longer looked for among what moves once it stands anew, and is met where it was put. One
    /// the editor took out before stays out.
    #[test]
    fn it_stands_still_again_after_a_move() {
        let thing = boxed(Vec3::new(-2.0, 0.0, -3.0), Vec3::new(2.0, 1.0, 3.0));
        let place = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        let (a, ship) = Arena::flat(0.0).stood(&thing, &[], place(0.0), None);
        a.movable(ship, place(0.0)).expect("movable");
        assert!(a.move_object(ship, place(10.0)) && a.has_moving());
        assert_eq!((floors(&a, 0.5, 0.5).0, floors(&a, 10.5, 0.5).0), (Some(0.0), Some(1.0)));
        let (a, _) = a.stood(&thing, &[], place(20.0), Some(ship));
        assert!(!a.has_moving() && a.moving_place(ship).is_none());
        assert_eq!([0.5, 10.5, 20.5].map(|x| floors(&a, x, 0.5).0), [Some(0.0), Some(0.0), Some(1.0)]);
        let (a, other) = a.with_piece(&thing, place(-10.0));
        assert!(a.take_out(other));
        let (a, _) = a.stood(&thing, &[], place(30.0), Some(ship));
        assert_eq!((a.has_moving(), floors(&a, -9.5, 0.5).0, floors(&a, 30.5, 0.5).0), (true, Some(0.0), Some(1.0)));
    }
}
