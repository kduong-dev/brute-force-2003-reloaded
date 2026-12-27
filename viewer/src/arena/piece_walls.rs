//! The walls that come with the pieces the map editor puts down (#1042, bf_play's
//! play_editor_piece_walls.rs): a rope rail, a deck's rail or a plank ramp's sides hold people on a made
//! map as they do in the levels, where most of what holds them isn't the thing they see.
//!
//! **What a level has.** 2,573 of the 2,952 blockers of the 54 levels (`<blocker physics-id=...>`) name an
//! object (`object-instance`), and stand for a wall round it: all of them PID_BLOCKER, one to an object,
//! at the object's own transform to the last digit. Each one's shape is the surface its object's archetype
//! names (`Game::archetype_blocker`: `<h_01fcdabb h_051ac63e=...>`, which FUN_0023f960 reads into the
//! archetype's record at +0x28). 160 types of object have one, always the same, and every placement of
//! those types has it. So a placed piece's wall needs nothing of the map's: it is its archetype's surface
//! at the piece's own transform.
//!
//! **What one does** is what a level's does (`Body`, `Tri::blocker`): it holds the characters, the
//! player's and the AI's, and Reloaded's vehicles; shots, sight lines, grenades, ragdolls, pickups and the
//! camera pass. The crosshair's ray passes it: only a level's own are marked as the object they stand round
//! (`colour_blockers`).
//!
//! **It belongs to the piece.** It is a body of its own under the piece's object number, so what moves the
//! piece's collision or takes it out (`movable`, `move_object`, `take_out`) does the same to the wall. A
//! piece with no collision of its own (the rope rails h_0f758609 and h_0834c24b, whose posts and rope are
//! drawn and no more) takes a number for its wall alone. A breakable one's goes when it breaks, as a
//! level's does (`Tri::piece`). And one can be switched off (`switch_wall`), where a made map wants a way
//! through that the piece's level hasn't: Reloaded's own, as the game has no editor.

use bevy::math::IVec2;

use super::*;

/// How many walls that stand round one another somebody is put out of at once (`Arena::out_of_piece_wall`): more
/// than have a reason to. Reloaded's own.
const WALLS_LEFT: usize = 8;
/// How many of the places outside a wall are tried for one that is free, the nearest first
/// (`Arena::past_piece_wall`): for a body 0.4 m round they cover 640 square metres. Reloaded's own.
const PLACES_TRIED: usize = 4000;

/// The wall of a piece that has been put down (`Arena::place_piece_walls`).
pub struct PieceWall<'a> {
    /// its triangles in the piece's frame, with their material (`Game::archetype_blocker`'s surface,
    /// `Game::collision`)
    pub tris: &'a [([Vec3; 3], u8)],
    /// where the piece stands: what its own collision was put in at, so the two move together
    pub at: Mat4,
    /// the number the piece's own collision is under, or None for a piece that has none
    pub object: Option<u32>,
    /// the piece's number in the scenery's list, if it breaks
    pub breakable: Option<usize>,
    /// whether it's switched off
    pub off: bool,
}

impl Arena {
    /// Puts the walls of pieces that have been put down into the current map's arena, and gives back the
    /// object number each is under, in the order given: the piece's own, or for a piece without
    /// collision the next one (`next_object`). The shared arena is read-only, so a copy takes its place
    /// (as `place`'s): one copy for them all, as it takes 20 to 50 ms on a large made map. On the flat
    /// test floor with no arena one of its ground at `ground` is made first. No walls: nothing done.
    pub fn place_piece_walls(walls: &[PieceWall], ground: f32) -> Vec<u32> {
        if walls.is_empty() {
            return vec![];
        }
        let mut slot = ARENA.write().unwrap_or_else(|e| e.into_inner());
        let (a, objects) = slot.as_deref().map_or_else(|| Arena::flat(ground), Arena::duplicate).with_piece_walls(walls);
        *slot = Some(Arc::new(a));
        objects
    }

    /// This arena with the walls of placed pieces added (`place_piece_walls`), a body each. A piece that has
    /// been moved since its own collision was put in (`movable`, which copied the bodies it had then) is made
    /// movable again with its wall and put where it was, so the wall is where the piece is.
    pub fn with_piece_walls(mut self, walls: &[PieceWall]) -> (Arena, Vec<u32>) {
        let mut objects = vec![];
        for w in walls {
            let moved = w.object.and_then(|o| self.moving_place(o));
            let object = w.object.unwrap_or(self.next_object);
            self.next_object = self.next_object.max(object + 1);
            if let Some(b) = w.breakable {
                self.number_breakables(b);
            }
            let body = self.bodies;
            self = self.with_blocker(w.tris, w.at, object, w.breakable);
            if self.bodies > body {
                self.wall_off[body as usize].store(w.off, Ordering::Relaxed);
                self.piece_walls.push(body);
            }
            if let Some(to) = moved {
                self.put_back(object);
                if self.movable(object, w.at).is_ok() {
                    self.move_object(object, to);
                }
            }
            objects.push(object);
        }
        (self, objects)
    }

    /// Switches the wall of placed piece `object` on or off, wherever the piece is now. The arena isn't
    /// copied: a flag of the wall's body is set, which every query reads (`live`). False if it has none
    /// here.
    pub fn switch_wall(&self, object: u32, on: bool) -> bool {
        let mut found = false;
        for &body in self.piece_walls.iter().filter(|&&b| self.body_object(b) == Some(object)) {
            self.wall_off[body as usize].store(!on, Ordering::Relaxed);
            found = true;
        }
        found
    }

    /// Someone standing at `at` (`radius` round, from `feet` to `head`, over a `step`) whom a placed piece's wall
    /// shuts in on every side, put beside it (`past_piece_wall`), and from there out of the next that does, where
    /// pieces stand in one another (WALLS_LEFT). None if no wall does, or there is no place beside it (a tower's
    /// top is walled in so that whoever is up there keeps to it). Reloaded's own, for what no level has: the piece
    /// was put down over them, or the map editor's play starts where the pointer is on a piece, between it and
    /// the wall that goes all round it (`outside`). Each wall is asked alone: a pen made of four rails is the map
    /// maker's.
    pub fn out_of_piece_wall(&self, at: Vec2, radius: f32, feet: f32, head: f32, step: f32, who: Mover) -> Option<Moved> {
        if self.piece_walls.is_empty() {
            return None;
        }
        let mut here = (self.push_out(at, radius, feet, head, step, who.body()), feet);
        let mut out = None;
        for _ in 0..WALLS_LEFT {
            let next = self.piece_walls.iter().find_map(|&body| self.past_piece_wall(body, here.0, radius, here.1, head - feet, step, who));
            let Some((at, floor)) = next else { break };
            here = (at, floor);
            out = Some(Moved { at, floor: Some(floor) });
        }
        out
    }

    /// Where somebody at `at` (`radius` round, `tall` over their `feet`) is put whom the wall of body `body` shuts
    /// in (`outside`), and the height of the floor there: the nearest place beside it that they could be standing
    /// at but for the wall. So the straight way there, at the heights their body has, meets nothing that is solid
    /// for them but that wall and its piece's own collision: not a building's side, a rock's, a hand-placed wall or
    /// another piece's, which are all to hold them still, nor a hillside. The place itself is in no solid
    /// (`inside_span`) and clear of the walls round it, its floor no further above or below their feet than they
    /// are tall. None if the wall doesn't shut them in, or of the places tried (PLACES_TRIED) none is so.
    #[allow(clippy::too_many_arguments)]
    fn past_piece_wall(&self, body: u32, at: Vec2, radius: f32, feet: f32, tall: f32, step: f32, who: Mover) -> Option<(Vec2, f32)> {
        let (head, mid) = (feet + tall, feet + tall * 0.5);
        let section = |t: &Tri| WallSection::of(t, feet + step, head, feet, mid);
        let walls: Vec<WallSection> = self.faces_of(body).iter().filter(|t| t.n.y < FLOOR_NORMAL).filter_map(section).collect();
        let mut places = outside(&walls, at, radius)?;
        places.truncate(PLACES_TRIED);
        let own = self.body_object(body);
        let (lo, hi) = places.iter().fold((at, at), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let mut others: Vec<InWay> = vec![];
        self.each_wall(lo, hi, radius, None, who, |t| if own.is_none() || t.object != own {
            others.extend(section(t).and_then(|w| InWay::of(w, at, radius)));
        });
        places.into_iter().find_map(|p| {
            if others.iter().any(|w| w.stops(at, p)) {
                return None;
            }
            let floor = self.floor_below(p.x, p.y, head, who.body())?.0;
            // (a slope that isn't steep enough to be a wall, a hill's, is met by the line from chest to chest)
            let way = Vec3::new(p.x - at.x, floor - feet, p.y - at.y);
            let through = |t: &Tri| who.body().meets(t) && (own.is_none() || t.object != own);
            let free = (floor - feet).abs() <= tall && self.inside_span(p, floor + step, floor + tall).is_none()
                && self.clear(p, radius, floor, floor + tall, step, who)
                && self.ray_tri_where(Vec3::new(at.x, mid, at.y), way.normalize_or_zero(), way.length(), through).is_none();
            free.then_some((p, floor))
        })
    }
}

/// A wall that may stand between somebody and the places beside a piece (`Arena::past_piece_wall`).
struct InWay {
    wall: WallSection,
    /// how near (m) they may come to it: as near as `Arena::clear` lets a body stand to a wall, or as they are
    near: f32,
    /// what it takes up seen from above, `near` round it
    lo: Vec2,
    hi: Vec2,
}

impl InWay {
    /// Wall `w` for somebody of `radius` at `at`; None for one they stand in (a slab at the height of their
    /// chest): it is round them whichever way they go.
    fn of(w: WallSection, at: Vec2, radius: f32) -> Option<InWay> {
        let near = (radius - CLIMB_SLACK).min(at.distance(w.closest(at).0) * 0.99);
        let (lo, hi) = bounds(&w.corners[..w.count]);
        (near > 1e-3).then(|| InWay { wall: w, near, lo: lo - near, hi: hi + near })
    }

    /// Whether it is in the way of somebody who goes straight from `at` to `to`, whichever side it faces.
    fn stops(&self, at: Vec2, to: Vec2) -> bool {
        let far = at.max(to).cmplt(self.lo).any() || at.min(to).cmpgt(self.hi).any();
        !far && self.wall.meets(at, (to - at).normalize_or_zero(), self.near).is_some_and(|s| s <= at.distance(to))
    }
}

/// The least and greatest corner of `c`.
fn bounds(c: &[Vec2]) -> (Vec2, Vec2) {
    c.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)))
}

/// The places outside the wall of sections `walls`, the nearest to `at` first, if it shuts in a body of `radius`
/// at `at` (`Arena::past_piece_wall`): on a lattice of a radius' step over the wall and what's round it, those
/// that can be walked to from its corner, step by step, none of them nearer to the wall than three quarters of a
/// radius. A step can't cross the wall (it would have to be one and a half radii long), and a way through one
/// two and a half wide is always found. `at` is outside if one of them is within one and a half radii of it and it
/// is no nearer to the wall than they are.
fn outside(walls: &[WallSection], at: Vec2, radius: f32) -> Option<Vec<Vec2>> {
    let boxes: Vec<(Vec2, Vec2)> = walls.iter().map(|w| bounds(&w.corners[..w.count])).collect();
    let (lo, hi) = boxes.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), b| (lo.min(b.0), hi.max(b.1)));
    if walls.is_empty() || at.cmplt(lo).any() || at.cmpgt(hi).any() {
        return None;
    }
    let near = |p: Vec2, w: &WallSection| p.distance(w.closest(p).0) < 0.75 * radius;
    let corner = lo - 3.0 * radius;
    let size = ((hi - corner) / radius).ceil().as_ivec2() + 4;
    let place = |c: IVec2| corner + c.as_vec2() * radius;
    let index = |c: IVec2| (c.y * size.x + c.x) as usize;
    // (the places too near the wall, and then those that have been walked to)
    let mut met = vec![false; (size.x * size.y) as usize];
    for (w, b) in walls.iter().zip(&boxes) {
        let (from, to) = (((b.0 - corner) / radius).floor().as_ivec2() - 1, ((b.1 - corner) / radius).ceil().as_ivec2() + 1);
        for c in (from.y..=to.y).flat_map(|y| (from.x..=to.x).map(move |x| IVec2::new(x, y))) {
            met[index(c)] |= near(place(c), w);
        }
    }
    let mut walked = vec![IVec2::ZERO];
    met[0] = true;
    let mut next = 0;
    while let Some(&c) = walked.get(next) {
        next += 1;
        for n in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y].map(|d| c + d) {
            if n.cmpge(IVec2::ZERO).all() && n.cmplt(size).all() && !std::mem::replace(&mut met[index(n)], true) {
                walked.push(n);
            }
        }
    }
    let mut places: Vec<Vec2> = walked.into_iter().map(place).collect();
    places.sort_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
    (places[0].distance(at) > 1.5 * radius || walls.iter().any(|w| near(at, w))).then_some(places)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::archive::Archive;
    use crate::bf::bxml::SchemaSet;
    use bevy::math::{Quat, Vec3Swizzles};
    use std::path::PathBuf;

    /// m01_a's rope rail, e06's deck rail and plank ramp, and a straight length of m01_a's bridge, whose own
    /// collision and walls the last test walks on.
    const ROPE_RAIL: u32 = 0x0f75_8609;
    const DECK_RAIL: u32 = 0xf482_6516;
    const RAMP: u32 = 0xf635_c165;
    const BRIDGE: u32 = 0x069d_c84a;

    /// A box from `lo` to `hi`, its faces wound to face out, as a piece's collision.
    fn boxed(lo: Vec3, hi: Vec3) -> Vec<([Vec3; 3], u8)> {
        let c = |k: u8| Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
        // (each side's corners, round it as seen from outside)
        [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].into_iter()
            .flat_map(|[a, b, d, e]| [([c(a), c(b), c(d)], 0), ([c(a), c(d), c(e)], 0)]).collect()
    }

    /// A rail's wall as the levels' are, each face twice, once for either side: 7 m long, 0.24 m thick and
    /// 4.8 m high, a metre off its origin, as the rope rail's is.
    fn rail() -> Vec<([Vec3; 3], u8)> {
        boxed(Vec3::new(-3.5, -0.8, -1.17), Vec3::new(3.5, 4.0, -0.93)).into_iter()
            .flat_map(|(t, m)| [(t, m), ([t[0], t[2], t[1]], m)]).collect()
    }

    /// A piece's wall to put in, switched on.
    fn wall<'a>(tris: &'a [([Vec3; 3], u8)], at: Mat4, object: Option<u32>, breakable: Option<usize>) -> PieceWall<'a> {
        PieceWall { tris, at, object, breakable, off: false }
    }

    /// A character walked from `from` to `to` (x, z), `radius` round and 1.9 m tall, in steps of 0.08 m (a
    /// runner's at 60 frames a second), its feet on the floor it comes to, up 0.5 m at most: where they end.
    fn walk(a: &Arena, from: Vec2, to: Vec2, radius: f32, feet: f32, who: Mover) -> Vec3 {
        let steps = (from.distance(to) / 0.08).ceil().max(1.0);
        let step = (to - from) / steps;
        (0..steps as usize).fold(Vec3::new(from.x, feet, from.y), |p, _| {
            let at = a.move_body(p.xz(), p.xz() + step, radius, p.y, p.y + 1.9, 0.5, None, who);
            Vec3::new(at.x, a.floor_below(at.x, at.y, p.y + 0.5, who.body()).map_or(p.y, |f| f.0), at.y)
        })
    }

    /// Where a walk across the middle of a rail from its side `side` (z) ends, over from its origin at `x`.
    fn across(a: &Arena, x: f32, side: f32, radius: f32, who: Mover) -> f32 {
        walk(a, Vec2::new(x, -1.05 + 3.0 * side), Vec2::new(x, -1.05 - 3.0 * side), radius, 0.0, who).z
    }

    /// #1042: a piece's wall is a level's blocker. It holds the player's character and the AI's from either
    /// side, whatever their size, and nothing else meets it: a shot, a sight line, a blow, a grenade or a
    /// pickup, the camera's wedge, the crosshair's ray. A vehicle's body does (Reloaded's rule), and the AI's
    /// feelers. A thing stands on the floor under it, as in a level.
    #[test]
    fn a_pieces_wall_holds_characters_and_nothing_else() {
        let (a, objects) = Arena::flat(0.0).with_piece_walls(&[wall(&rail(), Mat4::IDENTITY, None, None)]);
        assert_eq!(objects, [0]);
        for who in [Mover::Player, Mover::Ai] {
            for radius in [0.3, 0.4, 0.6] {
                let (near, far) = (across(&a, 1.0, 1.0, radius, who), across(&a, 1.0, -1.0, radius, who));
                assert!((near - (-0.93 + radius)).abs() < 0.01 && (far - (-1.17 - radius)).abs() < 0.01, "{who:?} {radius}: {near} {far}");
            }
        }
        let (from, dir) = (Vec3::new(1.0, 1.0, 3.0), Vec3::NEG_Z);
        assert!(a.ray_shot(from, dir, 20.0, None).is_none() && a.ray_normal(from, dir, 20.0).is_none() && a.ray_shot_past(from, dir, 20.0, &[]).is_none());
        assert!(a.ray_shot_all(from, dir, 20.0).is_empty() && a.ray_melee(from, dir, 20.0).is_none() && a.ray_object(from, dir, 20.0).is_none());
        assert!(a.hull_triangles(&[from, from + Vec3::X, from + Vec3::Y, from + dir * 6.0]).is_empty());
        let beside = Vec2::new(1.0, -0.9);
        assert_eq!(a.push_out(beside, 0.1, 0.5, 0.7, 0.0, Body::Thing), beside);
        let near = (Vec3::new(0.0, 0.5, -1.5), Vec3::new(1.0, 1.5, -0.5));
        assert!(a.faces_near(near.0, near.1, Body::Thing).is_empty() && !a.faces_near(near.0, near.1, Body::Player).is_empty());
        assert!(matches!(a.ray_kind_normal(from, dir, 20.0), Some((_, BodyKind::Blocker(Some(0)), _))));
        assert_eq!(a.floor_below(1.0, -1.05, 9.0, Body::Thing).map(|f| f.0), Some(0.0));
        assert!((a.floor_below(1.0, -1.05, 9.0, Body::Player).unwrap().0 - 4.0).abs() < 1e-4);
    }

    /// The walls go in in their order, each under its piece's own number, and a piece without collision (a
    /// rope rail) under the next; what is put down after them is numbered past them. A wall goes where its
    /// piece goes (`movable`, `move_object` by its number), turned and moved, and goes with it; its neighbour
    /// stays. A number is asked with none to put in: nothing done.
    #[test]
    fn a_wall_goes_where_its_piece_goes() {
        let post = boxed(Vec3::new(-0.2, 0.0, -1.2), Vec3::new(0.2, 1.0, -0.9));
        let far = Mat4::from_translation(Vec3::new(0.0, 0.0, 20.0));
        let (a, own) = Arena::flat(0.0).with_piece(&post, Mat4::IDENTITY);
        let (a, objects) = a.with_piece_walls(&[wall(&rail(), Mat4::IDENTITY, Some(own), None), wall(&rail(), far, None, None)]);
        assert_eq!((own, objects), (0, vec![0, 1]));
        assert_eq!(a.duplicate().with_piece(&post, far).1, 2);
        let held = |a: &Arena, x: f32| across(a, x, 1.0, 0.4, Mover::Player) > -1.05;
        assert!(held(&a, 3.0) && !held(&a, 4.2));
        assert_eq!(a.movable(own, Mat4::IDENTITY), Ok(()));
        // (10 m along x and a quarter round: its line, a metre off along -z, is a metre off along -x now)
        assert!(a.move_object(own, Mat4::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::X * 10.0)));
        assert!(!held(&a, 3.0));
        let west = |a: &Arena| walk(a, Vec2::new(6.0, 3.0), Vec2::new(12.0, 3.0), 0.4, 0.0, Mover::Player).x;
        assert!((west(&a) - (10.0 - 1.17 - 0.4)).abs() < 0.01, "{}", west(&a));
        assert!((west(&a.duplicate()) - west(&a)).abs() < 1e-4);
        assert!(a.take_out(own) && west(&a) > 11.9);
        let other = walk(&a, Vec2::new(1.0, 22.0), Vec2::new(1.0, 16.0), 0.4, 0.0, Mover::Player).z;
        assert!((other - (20.0 - 0.93 + 0.4)).abs() < 0.01, "{other}");
        assert!(Arena::place_piece_walls(&[], 0.0).is_empty());
    }

    /// A piece that was moved between its own collision and its wall going in has the wall where it is, both
    /// under the same number, and where it's moved next.
    #[test]
    fn a_wall_that_comes_after_a_move_is_put_where_the_piece_is() {
        let post = boxed(Vec3::new(-0.2, 0.0, -1.2), Vec3::new(0.2, 1.0, -0.9));
        let (a, own) = Arena::flat(0.0).with_piece(&post, Mat4::IDENTITY);
        assert_eq!(a.movable(own, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(own, Mat4::from_translation(Vec3::X * 30.0)));
        let (a, _) = a.with_piece_walls(&[wall(&rail(), Mat4::IDENTITY, Some(own), None)]);
        let held = |x: f32| across(&a, x, 1.0, 0.4, Mover::Player) > -1.05;
        assert!(!held(0.0) && !held(3.0) && held(27.0) && held(33.0) && !held(34.2));
        // (its own collision with it: a shot at the post)
        let shot = |x: f32| a.ray_shot(Vec3::new(x, 0.5, 3.0), Vec3::NEG_Z, 20.0, None).is_some();
        assert!(!shot(0.0) && shot(30.0) && !shot(32.0));
        assert!(a.move_object(own, Mat4::from_translation(Vec3::X * -30.0)));
        assert!(!held(33.0) && held(-27.0) && shot(-30.0));
    }

    /// Switched off a wall holds nobody, where it was put in and where its piece has been moved to, and on
    /// again it does; one that is off as it goes in is off. The flag goes with a copy of the arena. The
    /// piece's own collision, and another's wall, are as they were. A number with no wall has no switch.
    #[test]
    fn a_wall_is_switched_off_and_on() {
        let post = boxed(Vec3::new(-0.2, 0.0, -1.2), Vec3::new(0.2, 1.0, -0.9));
        let (a, own) = Arena::flat(0.0).with_piece(&post, Mat4::IDENTITY);
        let at = |x: f32| Mat4::from_translation(Vec3::X * x);
        let (a, bare) = a.with_piece(&post, at(40.0));
        let rails = rail();
        let off = PieceWall { off: true, ..wall(&rails, at(60.0), None, None) };
        let (a, objects) = a.with_piece_walls(&[wall(&rails, Mat4::IDENTITY, Some(own), None), wall(&rails, at(20.0), None, None), off]);
        assert_eq!(objects, [own, 2, 3]);
        let held = |a: &Arena, x: f32| across(a, x, 1.0, 0.4, Mover::Ai) > -1.05;
        assert_eq!([2.0, 22.0, 62.0].map(|x| held(&a, x)), [true, true, false]);
        assert!(a.switch_wall(own, false) && a.switch_wall(3, true) && !a.switch_wall(bare, false) && !a.switch_wall(77, false));
        assert_eq!([2.0, 22.0, 62.0].map(|x| held(&a, x)), [false, true, true]);
        assert!(held(&a, 0.0) && a.ray_kind_normal(Vec3::new(2.0, 1.5, 3.0), Vec3::NEG_Z, 20.0).is_none(), "the post is still there, the wall isn't");
        let copy = a.duplicate();
        assert_eq!([2.0, 22.0, 62.0].map(|x| held(&copy, x)), [false, true, true]);
        // (moved while it's off, and switched on where it is)
        assert_eq!(a.movable(own, Mat4::IDENTITY), Ok(()));
        assert!(a.move_object(own, at(-20.0)) && !held(&a, -18.0) && held(&a, -20.0));
        assert!(a.switch_wall(own, true) && held(&a, -18.0) && !held(&a, 2.0));
        assert!(a.switch_wall(own, false) && !held(&a, -18.0) && !held(&a.duplicate(), -18.0));
    }

    /// A breakable piece's wall goes when the piece breaks, as a level's does, moved or not. Its flags are made
    /// up to its number in the scenery's list; its own collision isn't made the breakable's by it (a level's
    /// rack is broken by its hit points, and nothing asks which breakable a wall is).
    #[test]
    fn a_breakable_pieces_wall_goes_when_it_breaks() {
        let rails = rail();
        let far = Mat4::from_translation(Vec3::X * 20.0);
        let (a, _) = Arena::flat(0.0).with_piece_walls(&[wall(&rails, Mat4::IDENTITY, None, Some(3)), wall(&rails, far, None, Some(4))]);
        let held = |x: f32| across(&a, x, 1.0, 0.4, Mover::Player) > -1.05;
        assert_eq!((held(1.0), held(21.0), a.breakable(0), a.breakable(1)), (true, true, None, None));
        assert!(a.movable(1, far).is_ok() && a.move_object(1, Mat4::from_translation(Vec3::X * 40.0)) && held(41.0));
        a.set_broken(3, true);
        assert_eq!((held(1.0), held(41.0)), (false, true));
        a.set_broken(4, true);
        assert!(!held(41.0));
        // (whole again, as the editor's ground gives a broken one back: its wall too)
        a.set_broken(3, false);
        assert!(held(1.0));
    }

    /// The game's data folder and common's schemas, if they're there (BF_DATA_DIR, else ../Brute Force/data):
    /// the two tests below pass without them.
    fn data() -> Option<(PathBuf, SchemaSet)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        Some((dir, schemas))
    }

    /// The game's own pieces: a rope rail and a deck's rail hold a small and a big body from either side, a
    /// metre off its origin the one, on it the other; a plank ramp and a straight length of bridge hold one
    /// that goes over their sides, and let it walk on at one end and off at the other, both ways. What they
    /// walk on is the piece's own collision (the rope rail has none).
    #[test]
    fn the_games_rails_ramp_and_bridge_hold_and_stay_open() {
        let Some((dir, schemas)) = data() else { return };
        let placed = |zone: &str, archetype: u32, up: f32| {
            let mut g = Game::empty(schemas.clone());
            g.load_scenery(&dir, zone).unwrap();
            let own: Vec<([Vec3; 3], u8)> = physics_tris(&g, archetype).into_iter().map(|(t, _, m)| (t, m)).collect();
            let tris = g.collision(g.archetype_blocker(archetype).expect("it has a wall"));
            let (at, floor) = (Mat4::from_translation(Vec3::Y * up), Arena::flat(0.0));
            let (a, object) = if own.is_empty() { (floor, None) } else { let (a, o) = floor.with_piece(&own, at); (a, Some(o)) };
            a.with_piece_walls(&[wall(&tris, at, object, None)]).0
        };
        let (rope, deck) = (placed("m01_a", ROPE_RAIL, 0.0), placed("e06", DECK_RAIL, 1.15));
        // (the ramp's foot on the ground, its top 2.5 m up; the bridge's deck from 3.4 m down to 1.8 m)
        let (ramp, bridge) = (placed("e06", RAMP, 1.5), placed("m01_a", BRIDGE, 3.0));
        let floor = |a: &Arena, x: f32| a.floor_below(x, 0.0, 9.0, Body::Thing).unwrap().0;
        for (radius, who) in [0.3, 0.4, 0.6].into_iter().flat_map(|r| [(r, Mover::Player), (r, Mover::Ai)]) {
            let go = |a: &Arena, from: (f32, f32), to: (f32, f32), feet: f32| walk(a, from.into(), to.into(), radius, feet, who);
            for (a, x, near, far) in [(&rope, -3.0, -0.93, -1.17), (&rope, 0.0, -0.93, -1.17), (&rope, 3.0, -0.93, -1.17),
                                      (&deck, -2.0, 0.14, -0.15), (&deck, 0.0, 0.24, -0.24), (&deck, 2.0, 0.14, -0.15)] {
                let (one, other) = (go(a, (x, 3.0), (x, -4.0), 0.0).z, go(a, (x, -4.0), (x, 3.0), 0.0).z);
                assert!((one - (near + radius)).abs() < 0.01 && (other - (far - radius)).abs() < 0.01, "{radius} at {x}: {one} {other}");
            }
            // (the bridge widens towards its -x end, where one who goes for a side slides along it and off)
            for (a, x, side) in [(&ramp, -2.0, 2.49), (&ramp, 0.0, 2.49), (&ramp, 2.0, 2.49), (&bridge, 0.0, 2.71), (&bridge, 3.0, 2.6)] {
                let feet = floor(a, x);
                assert!(feet > 0.25, "it's on the piece: {feet}");
                for s in [1.0, -1.0] {
                    let end = go(a, (x, 0.0), (x, 6.0 * s), feet);
                    assert!((end.z * s - (side - radius)).abs() < 0.05 && end.y > 0.25, "{radius} at {x}: {end}");
                }
            }
            // (from the ramp's foot up over it and off its top, and from its top down)
            assert!(go(&ramp, (-8.0, 0.0), (2.4, 0.0), 0.0).distance(Vec3::new(2.4, floor(&ramp, 2.4), 0.0)) < 0.05);
            assert!(go(&ramp, (-8.0, 0.0), (8.0, 0.0), 0.0).x > 7.9 && go(&ramp, (2.4, 0.0), (-8.0, 0.0), floor(&ramp, 2.4)).x < -7.9);
            assert!(go(&bridge, (0.0, 0.0), (6.0, 0.0), floor(&bridge, 0.0)).x > 5.9 && go(&bridge, (0.0, 0.0), (-6.0, 0.0), floor(&bridge, 0.0)).x < -5.9);
        }
    }

    /// A wall all round, as many pieces have one: four upright sheets 4 m high, each face twice, `half` its size
    /// either way from the origin, with a way through `gap` wide in the middle of its +z side.
    fn ring(half: Vec2, gap: f32) -> Vec<([Vec3; 3], u8)> {
        let c = [Vec2::new(gap * 0.5, half.y), half, Vec2::new(half.x, -half.y), -half, Vec2::new(-half.x, half.y), Vec2::new(-gap * 0.5, half.y)];
        c.windows(2).flat_map(|e| {
            let [a, b] = [e[0], e[1]].map(|p| Vec3::new(p.x, 0.0, p.y));
            let up = Vec3::Y * 4.0;
            [[a, b, b + up], [a, b + up, a + up]]
        }).flat_map(|t| [(t, 0), ([t[0], t[2], t[1]], 0)]).collect()
    }

    /// Someone whom a piece's wall shuts in is put beside it, on the nearest side: from the middle of a wall all
    /// round, from beside or in one of its sides, or down off a base a metre high. Not one who is outside it or
    /// can walk out of it, nor one who stands on a top with the ground far below, is shut in by four pieces
    /// together, or by a wall that's switched off or no piece's. Where the piece has been moved to, it is there.
    /// Nobody is put past anything else solid, into it, or into another piece's wall (#1042's review: a wall
    /// 0.2 m from the ring had the one behind it put on its far side), and one in two walls comes out of both.
    #[test]
    fn whoever_a_wall_shuts_in_is_put_beside_it() {
        let place = |x: f32| Mat4::from_translation(Vec3::X * x);
        let half = Vec2::new(2.8, 1.25);
        let (closed, open) = (ring(half, 0.0), ring(half, 1.0));
        let with = |a: Arena, tris: &[([Vec3; 3], u8)]| a.with_piece_walls(&[wall(tris, place(20.0), None, None)]).0;
        let out = |a: &Arena, x: f32, z: f32, feet: f32| a.out_of_piece_wall(Vec2::new(x, z), 0.4, feet, feet + 1.9, 0.5, Mover::Ai);
        let a = with(Arena::flat(0.0), &closed);
        for (x, z, most) in [(20.0, 0.0, 2.1), (20.0, 0.8, 1.3), (17.7, 0.4, 1.8), (22.7, 0.0, 1.0), (21.0, -1.2, 1.0)] {
            let m = out(&a, x, z, 0.0).unwrap_or_else(|| panic!("shut in at {x} {z}"));
            let (p, q) = (m.at - Vec2::X * 20.0, (m.at - Vec2::X * 20.0).abs() - half);
            assert!(q.max_element() > 0.29 && m.floor == Some(0.0) && m.at.distance(Vec2::new(x, z)) < most, "{x} {z}: {p}");
            assert_eq!(out(&a, m.at.x, m.at.y, 0.0), None);
        }
        assert!([(20.0, 1.7), (20.0, 1.5), (24.0, 0.0), (0.0, 0.0)].iter().all(|&(x, z)| out(&a, x, z, 0.0).is_none()));
        assert_eq!(out(&with(Arena::flat(0.0), &open), 20.0, -0.5, 0.0), None);
        // (on the piece: a base a metre high, and a top six metres up with its rail round it)
        let on = |high: f32| {
            let (a, own) = Arena::flat(0.0).with_piece(&boxed(Vec3::new(-2.5, 0.0, -1.0), Vec3::new(2.5, high, 1.0)), place(20.0));
            let up: Vec<_> = closed.iter().map(|(t, m)| (t.map(|v| v + Vec3::Y * (high - 1.0)), *m)).collect();
            a.with_piece_walls(&[wall(&up, place(20.0), Some(own), None)]).0
        };
        assert_eq!(out(&on(1.0), 20.0, 0.0, 1.0).and_then(|m| m.floor), Some(0.0));
        assert_eq!(out(&on(6.0), 20.0, 0.0, 6.0), None);
        // (moved, off, and what isn't a piece's or isn't one alone)
        assert!(a.movable(0, place(20.0)).is_ok() && a.move_object(0, place(-20.0)));
        assert!(out(&a, 20.0, 0.0, 0.0).is_none() && out(&a, -20.0, 0.0, 0.0).is_some());
        assert!(a.switch_wall(0, false) && out(&a, -20.0, 0.0, 0.0).is_none());
        assert_eq!(out(&Arena::flat(0.0).with_blocker(&closed, place(20.0), 0, None), 20.0, 0.0, 0.0), None);
        let sides: Vec<_> = closed.chunks(4).map(|side| wall(side, place(20.0), None, None)).collect();
        assert_eq!(sides.len(), 5);
        assert_eq!(out(&Arena::flat(0.0).with_piece_walls(&sides).0, 20.0, 0.0, 0.0), None);
        // (beside a building's side, a rock or a hand-placed wall: on the near side of each, not in it)
        let block = |x: (f32, f32), z: (f32, f32)| boxed(Vec3::new(x.0, 0.0, z.0), Vec3::new(x.1, 4.0, z.1));
        let building = |a: Arena, x: (f32, f32), z: (f32, f32)| a.with_piece(&block(x, z), Mat4::IDENTITY).0;
        for a in [building(Arena::flat(0.0), (23.0, 23.2), (-6.0, 6.0)), building(Arena::flat(0.0), (23.0, 30.0), (-6.0, 6.0)),
                  Arena::flat(0.0).with_blocker(&block((23.0, 23.2), (-6.0, 6.0)), Mat4::IDENTITY, 7, None)] {
            let m = out(&with(a, &closed), 22.7, 0.0, 0.0).expect("there is room beside it");
            assert!(m.at.x <= 22.65 && m.at.y.abs() >= 1.55 && m.at.distance(Vec2::new(22.7, 0.0)) < 1.9, "{:?}", m.at);
        }
        // (with every side built up but the one 8 m off: there, unless that is under a hill's slope or in a wall too)
        let long = ring(Vec2::new(8.0, 1.25), 0.0);
        let shut = |a: Arena| [((11.5, 11.7), (-1.6, 1.6)), ((11.5, 32.0), (1.4, 1.6)), ((11.5, 32.0), (-1.6, -1.4))].into_iter()
            .fold(a, |a, (x, z)| building(a, x, z));
        let m = out(&with(shut(Arena::flat(0.0)), &long), 21.0, 0.0, 0.0).expect("its far end is open");
        assert!(m.at.x > 28.29 && m.at.x < 29.2 && m.at.y.abs() < 1.0, "{:?}", m.at);
        let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a0, b0, c0, a1, b1, c1) = (c(23.0, 0.0, -1.3), c(33.0, 0.0, -1.3), c(33.0, 5.0, -1.3), c(23.0, 0.0, 1.3), c(33.0, 0.0, 1.3), c(33.0, 5.0, 1.3));
        let hill: Vec<_> = [[a0, c0, b0], [a1, b1, c1], [a0, b0, b1], [a0, b1, a1], [b0, c0, c1], [b0, c1, b1], [a0, c1, c0], [a0, a1, c1]].map(|t| (t, 0)).into();
        assert_eq!(out(&with(shut(Arena::flat(0.0)).with_piece(&hill, Mat4::IDENTITY).0, &long), 21.0, 0.0, 0.0), None);
        assert_eq!(out(&with(shut(building(Arena::flat(0.0), (28.1, 28.2), (-1.6, 1.6))), &long), 21.0, 0.0, 0.0), None);
        // (one wall in another, whichever was put in first; the outer one a tower's top, they stay on it)
        let (small, round) = (ring(Vec2::splat(1.0), 0.0), ring(Vec2::splat(3.0), 0.0));
        for (one, other) in [(&small, &round), (&round, &small)] {
            let a = Arena::flat(0.0).with_piece_walls(&[wall(one, place(20.0), None, None), wall(other, place(20.0), None, None)]).0;
            let m = out(&a, 20.0, 0.0, 0.0).expect("both leave room beside them");
            assert!((m.at - Vec2::X * 20.0).abs().max_element() > 3.29 && m.at.distance(Vec2::X * 20.0) < 5.0, "{:?}", m.at);
        }
        let up = |tris: &[([Vec3; 3], u8)]| -> Vec<([Vec3; 3], u8)> { tris.iter().map(|(t, m)| (t.map(|v| v + Vec3::Y * 6.0), *m)).collect() };
        let (small, round) = (up(&small), up(&round));
        let (a, own) = Arena::flat(0.0).with_piece(&boxed(c(-2.9, 0.0, -2.9), c(2.9, 6.0, 2.9)), place(20.0));
        let a = a.with_piece_walls(&[wall(&round, place(20.0), Some(own), None), wall(&small, place(20.0), None, None)]).0;
        let m = out(&a, 20.0, 0.0, 6.0).expect("out of the small one");
        assert!(m.floor == Some(6.0) && (1.29..2.71).contains(&(m.at - Vec2::X * 20.0).abs().max_element()), "{:?}", m.at);
    }

    /// The levels' own: every blocker of e06 and m01_a that names an object is the surface its object's
    /// archetype names, at the object's own transform, so a piece's wall put in at that transform is the
    /// level's to the last digit. (All 54 levels' 2,573 were compared so by their files, #1042.)
    #[test]
    fn a_pieces_wall_is_the_levels_own() {
        let Some((dir, _)) = data() else { return };
        let mut g = Game::load(&dir).unwrap();
        for (zone, count) in [("e06", 84), ("m01_a", 189)] {
            g.load_level(&dir, zone).unwrap();
            let level = Level::load(&g).unwrap();
            let by_name: HashMap<u32, usize> = level.objects.iter().enumerate().filter(|(_, o)| o.name != 0).map(|(i, o)| (o.name, i)).collect();
            let owned: Vec<_> = level.blockers.iter().filter(|b| b.2 != 0 && b.2 != h("")).collect();
            assert_eq!(owned.len(), count, "{zone}");
            for (surface, at, owner, _) in owned {
                let o = &level.objects[by_name[owner]];
                assert_eq!((o.archetype.and_then(|k| g.archetype_blocker(k)), o.transform), (Some(*surface), *at), "{zone} h_{owner:08x}");
            }
        }
    }
}
