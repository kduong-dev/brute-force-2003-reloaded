//! The map editor's invisible walls in the arena (#700, bf_play's play_editor_walls.rs): upright
//! boxes that are nothing but collision, blockers as the levels' own are (`Tri::blocker`,
//! PID_BLOCKER, `<blocker physics-id="4" ...>`). Ipion's pair table (0x3c01e8, `Body`) pairs a
//! blocker with a character's phantom alone, so one holds the characters, the player's and the AI's,
//! and nothing else of the game's meets it: no shot, sight line, grenade, ragdoll or pickup, nor the
//! camera. Vehicles do by Reloaded's own rule, there being nobody who drives in the game: a body's
//! faces are a character's (bf_play's play_driving.rs, play_chopper.rs: `Body::Player`).
//!
//! **Nobody stands on one.** A wall is its four upright faces, with no top and no bottom, as the
//! levels' free-standing blockers are: the 195 of them on the game's maps (those that belong to no
//! object) are each an outline drawn upright, 2.0 to 52.3 m tall (half of them 8 m or more), with no
//! face closing the ring over it. A character high enough goes over the top and comes down on the
//! other side: the sweep meets a wall from `step` over the feet up (`Arena::move_body`, 0.5 m; the
//! game's from 0.4 m on the ground and 0.1 m in the air, FUN_00152d20).
//!
//! **One difference from the levels'.** Their faces come twinned, met from both sides
//! (`BodyShape`). These face out only: a level's ring is metres across and holds what's in it too,
//! where a wall is 0.2 m thick and a character put with its middle inside one (a wall set down on it
//! in edit mode) would be held between its faces. With no face looking in, nothing there holds it and
//! it walks out of either side.

use super::*;

/// How thick an invisible wall is (m), half of it either side of its line, and half of it past each
/// end of the line (`wall_size`): Reloaded's own. Thick enough that two walls sharing an end point
/// leave no gap on the outside of their corner whatever the angle (each covers the corner of the
/// other), thin enough to stand on a railing's line.
pub const WALL_THICKNESS: f32 = 0.2;

/// The size (m) of a wall whose line is `length` long, in its own frame: its line along x and
/// WALL_THICKNESS more (half past each end), its height up y, its thickness across z. What scales
/// `sides`' unit box, and the panel edit mode draws for it (play_editor_walls.rs).
pub fn wall_size(length: f32, height: f32) -> Vec3 {
    Vec3::new(length + WALL_THICKNESS, height, WALL_THICKNESS)
}

/// The faces of a wall in the frame its placement scales (`wall_size`): the four sides of a unit box,
/// x and z from -0.5 to 0.5 and y from 0 to 1, each two triangles that face out by their winding
/// ((v1 - v0) x (v2 - v0)). No top and no bottom (see the module's notes).
fn sides() -> [[Vec3; 3]; 8] {
    // (round the box so that a side's way on, crossed with up, is the way it faces)
    let ring = [Vec2::new(-0.5, 0.5), Vec2::new(0.5, 0.5), Vec2::new(0.5, -0.5), Vec2::new(-0.5, -0.5)];
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    std::array::from_fn(|k| {
        let (p, q) = (ring[k / 2], ring[(k / 2 + 1) % 4]);
        if k % 2 == 0 { [at(p, 0.0), at(q, 0.0), at(q, 1.0)] } else { [at(p, 0.0), at(q, 1.0), at(p, 1.0)] }
    })
}

impl Arena {
    /// Puts invisible walls into the current map's arena, each by its placement `at` (the transform
    /// of the unit box `sides`, its size in the scale: `wall_size`), and gives back each one's object
    /// number (`next_object`), which the map editor moves, resizes and deletes it by (`movable` at the
    /// same placement, `move_object`, `take_out`). The shared arena is read-only, so a copy takes its
    /// place (as `place`'s): one copy for them all, so a map file's few hundred walls cost what one
    /// does. On the flat test floor with no arena one of its ground at `ground` is made first. No
    /// walls: nothing done.
    pub fn place_walls(at: &[Mat4], ground: f32) -> Vec<u32> {
        if at.is_empty() {
            return vec![];
        }
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let (a, objects) = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate).with_walls(at);
        *slot = Some(Arc::new(a));
        objects
    }

    /// This arena with invisible walls added (`place_walls`): a body of `sides` each, a blocker of an
    /// object number of its own. `has_objects` stays as it was: what asks it looks for what a sight
    /// line or the crosshair can meet, which a wall never is.
    pub fn with_walls(mut self, at: &[Mat4]) -> (Arena, Vec<u32>) {
        let objects = at.iter().map(|at| {
            let object = self.next_object;
            self.next_object += 1;
            let first = self.tris.len();
            for t in sides() {
                self.add(t.map(|v| at.transform_point3(v)), false, None, 0);
            }
            for t in &mut self.tris[first..] {
                t.object = Some(object);
                t.blocker = true;
            }
            self.new_body(first);
            object
        }).collect();
        (self, objects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Quat;

    /// A wall's placement from its line's ends (x, z), its foot and its height, as
    /// play_editor_walls.rs makes one from a map file's.
    fn wall(from: Vec2, to: Vec2, foot: f32, height: f32) -> Mat4 {
        let (mid, d) = ((from + to) * 0.5, to - from);
        Mat4::from_scale_rotation_translation(wall_size(d.length(), height), Quat::from_rotation_y((-d.y).atan2(d.x)), Vec3::new(mid.x, foot, mid.y))
    }

    /// The flat floor at 0 with walls on it.
    fn with(walls: &[Mat4]) -> Arena {
        Arena::flat(0.0).with_walls(walls).0
    }

    /// A character's move with its feet at `feet`, 1.9 m tall and `radius` round, its wall test from
    /// 0.5 m up (STEP_UP), in steps of 0.1 m at most (a runner's 5 m/s at 60 fps is 0.08).
    fn run(a: &Arena, from: Vec2, to: Vec2, radius: f32, feet: f32, who: Mover) -> Vec2 {
        let steps = (from.distance(to) / 0.1).ceil().max(1.0);
        let step = (to - from) / steps;
        (0..steps as usize).fold(from, |at, _| a.move_body(at, at + step, radius, feet, feet + 1.9, 0.5, None, who))
    }

    /// #700: a wall is a level's blocker: it holds the player's character and the AI's from either
    /// side at their radius, whatever their size (Hawk's 0.3 m and a big one's 0.6), and is met by no
    /// shot, sight line, grenade, bone or pickup, nor the follow camera's wedge or the crosshair's ray,
    /// which is on the object behind it; the AI's feelers' ray meets it and calls it a blocker. Its top
    /// is nobody's floor.
    #[test]
    fn a_wall_holds_characters_and_nothing_else() {
        let a = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)]);
        for who in [Mover::Player, Mover::Ai] {
            for radius in [0.3, 0.4, 0.6] {
                for side in [1.0, -1.0] {
                    let end = run(&a, Vec2::new(1.0, 3.0 * side), Vec2::new(1.0, -3.0 * side), radius, 0.0, who);
                    assert!((end.y * side - (0.1 + radius)).abs() < 0.01 && (end.x - 1.0).abs() < 1e-3, "{who:?} {radius} {side}: {end:?}");
                }
            }
        }
        let (from, dir) = (Vec3::new(1.0, 1.0, 3.0), Vec3::NEG_Z);
        assert!(a.ray_shot(from, dir, 20.0, None).is_none() && a.ray_normal(from, dir, 20.0).is_none() && a.ray_shot_past(from, dir, 20.0, &[]).is_none());
        assert!(a.ray_shot_all(from, dir, 20.0).is_empty() && a.ray_melee(from, dir, 20.0).is_none() && a.ray_object(from, dir, 20.0).is_none());
        let post: Vec<([Vec3; 3], u8)> = sides().map(|t| (t, 0)).to_vec();
        let behind = a.duplicate().with_turret(&post, &[], Mat4::from_translation(Vec3::new(1.0, 0.0, -4.0)) * Mat4::from_scale(Vec3::new(1.0, 2.0, 1.0)), 9, 0);
        assert_eq!(behind.ray_object(from, dir, 20.0).map(|(t, o)| ((t * 10.0).round(), o)), Some((65.0, Some(9))));
        assert!(a.hull_triangles(&[from, from + Vec3::X, from + Vec3::Y, from + dir * 6.0]).is_empty());
        let beside = Vec2::new(1.0, 0.12);
        assert_eq!(a.push_out(beside, 0.1, 0.5, 0.7, 0.0, Body::Thing), beside);
        assert!(a.faces_near(Vec3::new(0.0, 0.5, -0.5), Vec3::new(1.0, 1.5, 0.5), Body::Thing).is_empty());
        // (a hummer's body asks for the faces a player's character meets)
        assert_eq!(a.faces_near(Vec3::new(0.0, 0.5, -0.5), Vec3::new(1.0, 1.5, 0.5), Body::Player).len(), 4);
        let feeler = a.ray_kind_normal(from, dir, 20.0).expect("a feeler meets it");
        assert!((feeler.0 - 2.9).abs() < 1e-3 && matches!(feeler.1, BodyKind::Blocker(Some(0))) && feeler.2.z > 0.99, "{feeler:?}");
        for body in [Body::Character, Body::Player, Body::Thing] {
            assert_eq!(a.floor_below(1.0, 0.0, 9.0, body).map(|f| f.0), Some(0.0), "{body:?}");
        }
    }

    /// #700: the crosshair's ray (`ray_object`) passes the blockers, as a shot's does: one of these walls, a
    /// level's of no object, a hinter's band, the one round an object it never colours, a bridge's say. The one
    /// round an object it can turn yellow over (`colour_blockers`) is the object to it, where the object's own
    /// collision has a gap too, as e34's missile rack has; a shot's ray passes that one as well. The object left
    /// out (`ray_object_past`), its blocker is too. A wall that has been moved is still passed.
    #[test]
    fn the_crosshair_passes_a_blocker_unless_it_colours_what_is_in_it() {
        let placed = |at: Vec3, size: Vec3| Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at);
        let mut a = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)]);
        for (z, hinter, object) in [(-2.0, false, None), (-3.0, true, None), (-4.0, false, Some(11))] {
            let (at, first) = (placed(Vec3::new(1.0, 0.0, z), Vec3::new(9.0, 5.0, 0.2)), a.tris.len());
            for t in sides() {
                a.add(t.map(|v| at.transform_point3(v)), false, None, 0);
            }
            for t in &mut a.tris[first..] {
                (t.blocker, t.hinter, t.object) = (true, hinter, object);
            }
            a.new_body(first);
        }
        // (object 9: two posts a metre either side of the ray, a blocker from z -7 to -9 round them; object 10 behind)
        let post = |x: f32| sides().map(|t| (t.map(|v| v + Vec3::X * x), 0));
        let posts: Vec<([Vec3; 3], u8)> = [post(-1.0), post(1.0)].concat();
        let round: Vec<([Vec3; 3], u8)> = sides().map(|t| (t.map(|v| v * Vec3::new(4.0, 1.0, 2.0)), 0)).to_vec();
        let at = placed(Vec3::new(1.0, 0.0, -8.0), Vec3::new(1.0, 3.0, 1.0));
        let mut a = a.with_turret(&posts, &[], at, 9, 0).with_blocker(&round, at, 9, Some(0))
            .with_turret(&post(0.0), &[], placed(Vec3::new(1.0, 0.0, -14.0), Vec3::new(1.0, 3.0, 1.0)), 10, 1);
        let on = |a: &Arena, x: f32, past: &[u32]| a.ray_object_past(Vec3::new(x, 1.0, 3.0), Vec3::NEG_Z, 30.0, past).map(|(t, o)| ((t * 100.0).round() / 100.0, o));
        let shot = |a: &Arena, x: f32| a.ray_shot(Vec3::new(x, 1.0, 3.0), Vec3::NEG_Z, 30.0, None).map(|h| ((h.t * 100.0).round() / 100.0, h.breakable));
        assert_eq!([on(&a, 1.0, &[]), on(&a, 2.0, &[]), on(&a, 4.0, &[])], [Some((16.5, Some(10))), Some((10.5, Some(9))), None]);
        a.colour_blockers(&HashSet::from([9]));
        assert_eq!([on(&a, 1.0, &[]), on(&a, 2.0, &[]), on(&a, 4.0, &[])], [Some((10.0, Some(9))), Some((10.0, Some(9))), None]);
        assert_eq!(on(&a, 1.0, &[9]), Some((16.5, Some(10))));
        assert_eq!([shot(&a, 1.0), shot(&a, 2.0), shot(&a, 4.0)], [Some((16.5, Some(1))), Some((10.5, Some(0))), None]);
        assert_eq!(a.movable(0, wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)), Ok(()));
        assert!(a.move_object(0, wall(Vec2::new(-5.0, -10.5), Vec2::new(5.0, -10.5), 0.0, 5.0)));
        assert_eq!([on(&a, 4.0, &[]), on(&a, 1.0, &[9])], [None, Some((16.5, Some(10)))]);
    }

    /// #700: which blockers count as the object they stand round (`colour_blockers`), of the objects the
    /// crosshair can turn yellow over: one close round the object's own collision, as a missile rack's is
    /// (0.77 m over it, 0.45 m to a side); not one that is all the collision its object has (m01_a's rope
    /// rail), nor one that stands well over it (m14_c's devices) or well to a side of it (e05's dish), where
    /// the crosshair is on the object's own collision. One round an object it never colours doesn't either.
    #[test]
    fn a_blocker_counts_as_its_object_close_round_it_alone() {
        let mut a = Arena::flat(0.0);
        // (object k, 10 m further along x than the last: a box 2 m wide and deep and 3 m high, and its blocker
        // `up` higher and `out` further to each side)
        let mut put = |object: u32, size: Vec3, blocker: bool| {
            let first = a.tris.len();
            for t in sides() {
                a.add(t.map(|v| Vec3::X * (10 * object) as f32 + v * size), false, None, 0);
            }
            for t in &mut a.tris[first..] {
                (t.object, t.blocker) = (Some(object), blocker);
            }
            a.new_body(first);
        };
        let own = Vec3::new(2.0, 3.0, 2.0);
        for (object, up, out) in [(1, 0.77, 0.45), (2, 0.77, 0.45), (3, 5.15, 0.06), (4, 0.0, 1.14), (5, 0.24, 0.43), (6, 0.95, 0.95)] {
            put(object, own + Vec3::new(2.0 * out, up, 2.0 * out), true);
            if object != 2 {
                put(object, own, false);
            }
        }
        a.colour_blockers(&HashSet::from([1, 2, 3, 4, 6]));
        // (looked at from 20 m off in the middle of its front, 1.5 m up: how far off it is, or nothing there)
        let seen = |object: u32| a.ray_object(Vec3::new((10 * object) as f32 + 0.1, 1.5, 20.0), Vec3::NEG_Z, 40.0).map(|(t, o)| ((t * 100.0).round() / 100.0, o));
        assert_eq!([1, 2, 3, 4, 5, 6].map(seen), [Some((18.55, Some(1))), None, Some((19.0, Some(3))), Some((19.0, Some(4))), Some((19.0, Some(5))), Some((18.05, Some(6)))]);
    }

    /// #700: walls that share an end point leave no way through at their corner, whatever the angle
    /// between them (every 10 degrees from 20 to 340) and wherever a body comes from: the smallest
    /// body the characters have (0.25 m here, under any of theirs) run at the corner from all round the
    /// inside never gets to the outside. And with their ends apart by more than its width it does.
    #[test]
    fn joined_walls_leave_no_gap() {
        let radius = 0.25;
        for deg in (20..=340).step_by(10) {
            // (one wall along +x from the origin, the other at `deg` from it: the inside is between them)
            let turn = (deg as f32).to_radians();
            let (u, v) = (Vec2::X, Vec2::new(turn.cos(), turn.sin()));
            let a = with(&[wall(u * 6.0, Vec2::ZERO, 0.0, 5.0), wall(Vec2::ZERO, v * 6.0, 0.0, 5.0)]);
            // (the way of a point round the corner, from the first wall)
            let way = |p: Vec2| p.y.atan2(p.x).rem_euclid(std::f32::consts::TAU);
            for k in 1..12 {
                let from = Vec2::from_angle(turn * k as f32 / 12.0) * 3.0;
                // (past the corner by 3 m, unless that's a wall in the way of the start itself)
                if a.wall_sections(from, from, radius, 0.0, 1.9, 0.5, None, Mover::Player).iter().any(|w| from.distance(w.closest(from).0) < radius) {
                    continue;
                }
                let end = run(&a, from, -from, radius, 0.0, Mover::Player);
                assert!(way(end) < turn, "{deg} degrees, from {from:?}: {end:?}");
            }
        }
        // (0.9 m between the ends of two walls on one line: their boxes stop 0.1 m past each, 0.7 m apart)
        let a = with(&[wall(Vec2::new(-6.0, 0.0), Vec2::new(-0.45, 0.0), 0.0, 5.0), wall(Vec2::new(0.45, 0.0), Vec2::new(6.0, 0.0), 0.0, 5.0)]);
        assert!(run(&a, Vec2::new(0.0, 3.0), Vec2::new(0.0, -3.0), radius, 0.0, Mover::Player).y < -2.99);
    }

    /// #700: a runner sliding along a wall made of several on one line goes as far as along a single
    /// one, over each joint: the ends that stand inside the next wall don't catch it.
    #[test]
    fn a_runner_slides_over_the_joints() {
        let one = with(&[wall(Vec2::new(-10.0, 0.0), Vec2::new(10.0, 0.0), 0.0, 5.0)]);
        let joints: Vec<Mat4> = (0..5).map(|k| -10.0 + 4.0 * k as f32).map(|x| wall(Vec2::new(x, 0.0), Vec2::new(x + 4.0, 0.0), 0.0, 5.0)).collect();
        let many = with(&joints);
        for radius in [0.3, 0.6] {
            for (from, to) in [(Vec2::new(-8.0, 1.0), Vec2::new(8.0, -15.0)), (Vec2::new(8.0, 1.0), Vec2::new(-8.0, -15.0)), (Vec2::new(-8.0, 0.8), Vec2::new(8.0, -1.0))] {
                let (a, b) = (run(&one, from, to, radius, 0.0, Mover::Player), run(&many, from, to, radius, 0.0, Mover::Player));
                assert!((a.x - b.x).abs() < 0.1 && b.y > 0.0, "radius {radius}: {a:?} along one, {b:?} along five");
                assert!((a.x - to.x).abs() < 0.2, "{a:?}");
            }
        }
    }

    /// #700: who is over a wall goes over it: feet more than 0.5 m under its top are held, higher ones
    /// aren't (a jump's 1.18 m over the ground clears a 1.6 m wall and not a 2 m one). A wall on a
    /// platform 46 m up holds who is on it and nobody on the ground under it, and one whose foot is up
    /// to half a metre over the floor leaves no way beneath.
    #[test]
    fn a_wall_holds_from_its_foot_to_its_top() {
        let across = |a: &Arena, feet: f32| run(a, Vec2::new(0.0, 3.0), Vec2::new(0.0, -3.0), 0.4, feet, Mover::Player).y < 0.0;
        let low = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 1.6)]);
        assert!(!across(&low, 0.0) && !across(&low, 1.05) && across(&low, 1.15) && across(&low, 1.18));
        let tall = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 2.0)]);
        assert!(!across(&tall, 1.18) && across(&tall, 1.55));
        let high = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 46.0, 5.0)]);
        assert!(!across(&high, 46.0) && !across(&high, 47.18) && across(&high, 0.0) && across(&high, 43.0));
        let raised = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.5, 5.0)]);
        assert!(!across(&raised, 0.0));
    }

    /// #700: a body whose middle is inside a wall (one set down on it) isn't held there: it walks out
    /// of either side.
    #[test]
    fn a_wall_set_on_a_body_lets_it_out() {
        let a = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)]);
        for side in [1.0, -1.0] {
            let end = run(&a, Vec2::new(0.0, 0.02 * side), Vec2::new(0.0, 2.0 * side), 0.4, 0.0, Mover::Player);
            assert!((end.y * side - 2.0).abs() < 0.5, "{end:?}");
        }
    }

    /// #700: a wall is moved, turned and made longer by its placement (`move_object`: its size is the
    /// placement's scale), and taken out for good; its neighbour stays. Each has a number of its own,
    /// past what was put in before, and `has_objects` stays false on a floor with walls alone.
    #[test]
    fn a_wall_moves_grows_and_goes() {
        let (from, to) = (Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0));
        let mut level = Arena::flat(0.0);
        level.next_object = 40;
        let rest = wall(from, to, 0.0, 5.0);
        let (a, objects) = level.with_walls(&[rest, wall(from + Vec2::Y * 20.0, to + Vec2::Y * 20.0, 0.0, 5.0)]);
        assert_eq!((objects, a.next_object, a.has_objects()), (vec![40, 41], 42, false));
        let across = |x: f32, z: f32| run(&a, Vec2::new(x, z + 2.0), Vec2::new(x, z - 2.0), 0.4, 0.0, Mover::Player).y < z;
        assert!(!across(1.5, 0.0) && across(4.0, 0.0));
        assert_eq!(a.movable(40, rest), Ok(()));
        // (6 m longer: held at 4 m too, at the same radius)
        assert!(a.move_object(40, wall(from * 2.5, to * 2.5, 0.0, 5.0)));
        assert!(!across(1.5, 0.0) && !across(4.0, 0.0) && across(6.0, 0.0));
        let held = run(&a, Vec2::new(4.0, 2.0), Vec2::new(4.0, -2.0), 0.4, 0.0, Mover::Player).y;
        assert!((held - 0.5).abs() < 0.01, "{held}");
        // (turned a quarter and moved 10 m along x: across x = 10 now, not z = 0)
        assert!(a.move_object(40, wall(Vec2::new(10.0, -2.0), Vec2::new(10.0, 2.0), 0.0, 5.0)));
        assert!(across(1.5, 0.0));
        assert!((run(&a, Vec2::new(8.0, 1.0), Vec2::new(12.0, 1.0), 0.4, 0.0, Mover::Player).x - 9.5).abs() < 0.01);
        // (lower: gone over from 1.2 m up)
        assert!(a.move_object(40, wall(Vec2::new(10.0, -2.0), Vec2::new(10.0, 2.0), 0.0, 1.0)));
        assert!(run(&a, Vec2::new(8.0, 1.0), Vec2::new(12.0, 1.0), 0.4, 1.2, Mover::Player).x > 11.99);
        assert!(a.take_out(40) && !a.take_out(40));
        assert!(run(&a, Vec2::new(8.0, 1.0), Vec2::new(12.0, 1.0), 0.4, 0.0, Mover::Player).x > 11.99);
        assert!(!across(1.5, 20.0));
        assert!(Arena::place_walls(&[], 0.0).is_empty());
    }

    /// #700 with #194 and #714: the walls stay as the map editor's ground is put in, sculpted and taken
    /// away under them: they're bodies of their own, whose triangles keep their places.
    #[test]
    fn walls_stay_as_the_ground_is_made_again() {
        let grid = GroundGrid { origin: Vec2::splat(-16.0), spacing: 2.0, cells: 16 };
        let flat = vec![0.0; grid.side() * grid.side()];
        let hill: Vec<f32> = (0..flat.len()).map(|k| if k % 3 == 0 { 0.4 } else { 0.0 }).collect();
        let a = with(&[wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)]);
        let held = |a: &Arena| (run(a, Vec2::new(1.0, 3.0), Vec2::new(1.0, -3.0), 0.4, 0.0, Mover::Ai).y - 0.5).abs() < 0.01;
        let a = a.with_ground(grid, &flat);
        assert!(held(&a));
        let a = a.without_ground().with_ground(grid, &hill);
        assert!(held(&a));
        let a = a.without_ground();
        assert!(held(&a) && held(&a.duplicate()));
        assert_eq!(a.movable(0, wall(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0), 0.0, 5.0)), Ok(()));
        assert!(held(&a.with_ground(grid, &hill)));
    }
}
