//! A ship's ramp let down to the ground, for whoever walks on the ground there (#983, `super`): how far it is let down (`turn`),
//! what keeps people out of its sides (`sides`), what leads them up it into the ship (`lead_in`), and the AI's way round it (`Ramp`).
//! Reloaded's own, as a ramp that comes down to the ground is (`crate::troop_ship::ramp_turn`). All of it is for a ramp let down toward
//! the ship's nose; for one that goes down toward the tail the ship's frame is turned half round (`half_round`).
//!
//! **Its sides.** The ramp's collision is a sheet, and the arena asks for the underside of a floor at the middle of a body (arena.rs
//! `WallSection`). Where the ramp is lower than that and higher than a step, 0.5 to 0.95 m over the ground, nothing of it held
//! whoever came from the side: he walked in, stood with the ramp through his middle, and a step farther up it threw him out under
//! the hull. Upright walls under its edges hold him.
//!
//! **The way in.** The ramp is wider than the opening it goes up through. Whoever came up it with a shoulder beyond that stood still
//! where his head was as high as the hull's underside: a step up that would raise his head into a face over him isn't made
//! (`Arena::clear`), and a face that lies flat is nothing to slide along. Upright walls over the ramp lead him in before that.
//!
//! **The AI's way.** The ramp slopes over whoever walks under the hull. Where it is as low as his head it holds him, and as he meets
//! it square on there is nothing to slide along. The AI can't see that coming: its feelers (bf_play's play_avoid.rs) are rays at the
//! height of the hips, which pass under the ramp there. Beside it they mislead: they meet its low part ahead of one who faces it and
//! turn him back whenever he turns toward the nose. On a level the routes' stuck rule gets him away from either after some seconds;
//! on a map without world points nothing did, and the squad ran on the spot under the ramp for as long as its leader stood in front
//! of the ship. So the AI's steering asks the ship for the way (bf_play's play_ships.rs `round_the_ramp`), and leaves the ramp
//! out of what the feelers meet (`Ramp::holds`). It is about the ground outside alone: of the rooms the AI knows no more than before.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use super::body::{HEAD_ROOM, HEIGHT, RADIUS, STEP_UP};
use super::clip::{fan, within, Half};
use super::walls::OVERHANG;
use super::HOLLOW_METAL;

/// As near as this (m) to a corner of the way he is at it, and goes on. As near to the box round the ramp what a feeler met is the
/// ramp. And so much room he has at least, at either side, where he goes up it. Reloaded's own.
const GIVE: f32 = 0.1;
/// How far (m) outside the place he keeps out of (`Ramp::taken`) the corners are that his way turns at, 0.9 m from the ramp's sides:
/// the AI turns in a curve, by 200 degrees a second at most (viewer/docs/nav/steering.md), and may cut one. Reloaded's own.
const ROOM: f32 = 0.5;
/// How long (m) the way is on which those who come up a ramp are led in (`lead_in`): from its very edge they go aside by 0.6 m on it.
/// On level ground the ramp is higher than a step where that begins: whoever walks onto its foot from the side does so in front of it.
/// Where the ground is higher than under the ship's feet he can come against its outer end. Reloaded's own.
const LEAD: f32 = 1.0;

/// How far a ramp is turned down (rad) for its foot to meet the ground: the least turn, up to `most`, that takes `foot` (its foot's
/// place at a turn) down to the height `ground` has there.
pub fn turn(foot: impl Fn(f32) -> Vec3, ground: impl Fn(Vec3) -> f32, most: f32) -> f32 {
    (0..100).map(|k| most * k as f32 / 100.0).find(|&turn| { let p = foot(turn); p.y <= ground(p) }).unwrap_or(most)
}

/// The place `p` as it is in a ship's frame turned half round, and the other way about. What is here is for a ramp let down toward the
/// nose; a ship whose ramp goes down toward its tail has it and what it asks for turned by this.
pub fn half_round(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, -p.z)
}

/// The box round `points`, by its least and its greatest corner; None without any.
fn boxed(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.map(|p| (p, p)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// The box round what of a ramp is from `low` to a body's height over the ground: its collision is `solid`, the ground `ground` high,
/// both in the ship's frame. None if nothing of it is.
fn low_part(solid: &[([Vec3; 3], u8)], ground: f32, low: f32) -> Option<(Vec3, Vec3)> {
    let part = [Half { n: Vec3::Y, d: ground + HEIGHT }, Half { n: Vec3::NEG_Y, d: -(ground + low) }];
    boxed(solid.iter().flat_map(|(t, _)| within(t, &part)))
}

/// The walls, for people alone, that keep them out of the sides of a ramp let down toward the ship's nose, with their world
/// material. The ramp's collision is `solid`, the ground `ground` high, both in the ship's frame. They stand upright under its two
/// edges, OVERHANG inside them (who steps off an edge and turns back at once would get in under it otherwise), met from both sides,
/// from its foot to where it is a body's height up. So they are below whoever is on the ramp, and he steps over them where it is no
/// higher than a step. They go that much into the ground, which isn't level on a map.
pub fn sides(solid: &[([Vec3; 3], u8)], ground: f32) -> Vec<([Vec3; 3], u8)> {
    let foot = ground - STEP_UP;
    low_part(solid, ground, -STEP_UP).into_iter().flat_map(|(lo, hi)| [lo.x + OVERHANG, hi.x - OVERHANG].map(|x| [(foot, lo.z), (foot, hi.z), (hi.y, hi.z), (lo.y, lo.z)].map(|(y, z)| Vec3::new(x, y, z))))
        .flat_map(|wall| both_ways(&wall)).collect()
}

/// The walls, for people alone, that lead those who come up a ramp in through the opening over it, with their world material. The
/// ramp's collision is `solid`, the ground `ground` high, and the hull's underside ends beside the opening on a line between the
/// two places `edge`, the one toward the nose first (on the right side; the left one is its mirror image): all in the ship's frame.
/// They stand upright, met from both sides: from a body's radius outside the ramp in to that line, LEAD long, up to where a head on
/// the ramp comes near the underside, and on along the line to its end. They begin HEAD_ROOM over the head of one who stands on the
/// ground, and along the line higher and higher, up to its end: over the ramp, and so out of the space under it, where people walk
/// and jump. Their outer part hangs over the ground beside the ramp. Whoever jumps close to the ramp there is pushed aside by it, by
/// his radius at the most, and where the ground is more than HEAD_ROOM higher than `ground` it holds whoever walks there.
pub fn lead_in(solid: &[([Vec3; 3], u8)], ground: f32, edge: [Vec3; 2]) -> Vec<([Vec3; 3], u8)> {
    let [nose, tail] = edge;
    let near = nose.y.min(tail.y) - HEAD_ROOM - HEIGHT;
    let low = |p: Vec3| p.with_y(ground + HEIGHT + HEAD_ROOM);
    low_part(solid, ground, near - ground).into_iter().flat_map(|(lo, hi)| {
        let inner = nose.lerp(tail, (lo.z - nose.z) / (tail.z - nose.z));
        let outer = Vec3::new(hi.x.max(-lo.x) + RADIUS, inner.y, lo.z - LEAD);
        let walls = [vec![low(outer), low(inner), inner, outer], vec![low(inner), tail, inner]];
        walls.into_iter().flat_map(|wall| [1.0, -1.0].map(|side| wall.iter().map(|p| p.with_x(side * p.x)).collect::<Vec<_>>()))
    }).flat_map(|wall| both_ways(&wall)).collect()
}

/// A flat wall that is met from both sides: its corners, in order round it, made into triangles with their world material.
fn both_ways(wall: &[Vec3]) -> Vec<([Vec3; 3], u8)> {
    fan(wall).chain(fan(wall).map(|[a, b, c]| [a, c, b])).map(|t| (t, HOLLOW_METAL)).collect()
}

/// A ramp let down from under a ship toward its nose, as the AI has to know it.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    /// the ship's frame in the world
    ship: Transform,
    /// how high the ground is in it (y)
    ground: f32,
    /// where the middle of a body on the ground can't be (x, z; the least and the greatest): under what of the ramp is between a
    /// step and a body's height up, and a body's radius round that
    taken: (Vec2, Vec2),
    /// where the ramp is a step up (z): from in front one gets that far, and on up it
    foot: f32,
    /// what the ship's rooms lie over, the same way
    rooms: (Vec2, Vec2),
    /// the box round the ramp
    whole: (Vec3, Vec3),
}

impl Ramp {
    /// The ramp with the collision `solid`, in the frame of a ship that stands at `ship`, the ground `ground` high there; the
    /// ship's `rooms` by the corners of their faces. None if nothing of it is in anybody's way.
    pub fn of(solid: &[([Vec3; 3], u8)], ground: f32, ship: Transform, rooms: impl Iterator<Item = Vec3>) -> Option<Ramp> {
        let (lo, hi) = low_part(solid, ground, STEP_UP)?;
        let (rooms, whole) = (boxed(rooms)?, boxed(solid.iter().flat_map(|(t, _)| *t))?);
        Some(Ramp { ship, ground, taken: (lo.xz() - RADIUS, hi.xz() + RADIUS), foot: lo.z, rooms: (rooms.0.xz(), rooms.1.xz()), whole })
    }

    /// Where one on the ground at `from` who walks to `goal` (his feet and that place, in the world) goes first, so that the ramp
    /// doesn't hold him: a place beside it, or straight to `goal`. To one who is over the ramp he goes as near as he gets on the
    /// ground, 1.9 m at most, or up it, whichever is nearer. None when the ground isn't where he goes: he is on the ramp or aboard,
    /// or comes to the ramp from in front and goes up it to one who is aboard.
    pub fn way(&self, from: Vec3, goal: Vec3) -> Option<Vec3> {
        let ours = self.ship.compute_affine().inverse();
        let (from, to) = (ours.transform_point3(from), ours.transform_point3(goal));
        let (lo, hi) = self.taken;
        let aboard = |p: Vec3| p.y > self.ground + STEP_UP && p.xz().cmpgt(self.rooms.0).all() && p.xz().cmplt(self.rooms.1).all();
        // (how far across he is where his straight way comes to where the ramp is a step high: all of him has to be on it, with some
        // room, or he'd come up beside the way in, against the hull)
        let across = from.x + (to.x - from.x) * (self.foot - from.z) / (to.z - from.z);
        let (left, right) = (lo.x + 2.0 * RADIUS + GIVE, hi.x - 2.0 * RADIUS - GIVE);
        let up = from.z < self.foot && across > left && across < right;
        if aboard(from) || (aboard(to) && up) {
            return None;
        }
        let next = round(from.xz(), self.near(to), self.taken);
        Some(if next == to.xz() { goal } else { self.ship.transform_point(next.extend(from.y).xzy()) })
    }

    /// Where one on the ground gets nearest to `to`, both in the ship's frame: beside the ramp where that is over it or under it. One over its
    /// lower half he comes to from in front, from where he goes on up it.
    fn near(&self, to: Vec3) -> Vec2 {
        let ((lo, hi), at) = (self.taken, to.xz());
        let behind_or_beside = (hi - at).min_element().min(at.x - lo.x);
        let before = inside(at, self.taken) && to.z - self.foot < behind_or_beside;
        edge(if before { at.with_y(lo.y) } else { at }, self.taken)
    }

    /// The same of a place in the world: where those who follow somebody at `goal` stand when he is in the rooms over the ramp, as near to
    /// him as they get, on the ground. `goal` itself where it isn't over the ramp.
    pub fn beside(&self, goal: Vec3) -> Vec3 {
        let to = self.ship.compute_affine().inverse().transform_point3(goal);
        let near = self.near(to);
        if near == to.xz() { goal } else { self.ship.transform_point(near.extend(self.ground).xzy()) }
    }

    /// How far `at` (in the world) is from the box round it (m).
    pub fn off(&self, at: Vec3) -> f32 {
        let at = self.ship.compute_affine().inverse().transform_point3(at);
        at.distance(at.clamp(self.whole.0, self.whole.1))
    }

    /// Whether what a feeler met at `at` (in the world) is the ramp: within a hand's breadth of the box round it. The walls over it
    /// (`lead_in`) are in that box too, but for their outer ends. That does no harm: the way round the ramp (`way`) leads round them
    /// as well.
    pub fn holds(&self, at: Vec3) -> bool {
        let at = self.ship.compute_affine().inverse().transform_point3(at);
        at.cmpge(self.whole.0 - GIVE).all() && at.cmple(self.whole.1 + GIVE).all()
    }
}

/// Whether `p` is in the rectangle from `lo` to `hi`, off its edge.
fn inside(p: Vec2, (lo, hi): (Vec2, Vec2)) -> bool {
    p.cmpgt(lo).all() && p.cmplt(hi).all()
}

/// The place at the edge of `place` that is nearest to `p` in it; `p` itself outside.
fn edge(p: Vec2, place: (Vec2, Vec2)) -> Vec2 {
    let (lo, hi) = place;
    let sides = [p.with_x(lo.x), p.with_x(hi.x), p.with_y(lo.y), p.with_y(hi.y)];
    sides.into_iter().filter(|_| inside(p, place)).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap_or(p)
}

/// Where one goes first on the shortest way from `from` to `to` that keeps out of the rectangle `place`: to `to`, or to a corner
/// ROOM outside it. A place in the rectangle stands for the nearest one at its edge.
fn round(from: Vec2, to: Vec2, place: (Vec2, Vec2)) -> Vec2 {
    let (lo, hi) = place;
    // (a straight way is in it while it is between its sides both ways at once)
    let clear = |a: Vec2, b: Vec2| {
        let (p, q) = ((lo - a) / (b - a), (hi - a) / (b - a));
        p.min(q).max_element().max(0.0) >= p.max(q).min_element().min(1.0)
    };
    let (from, to) = (edge(from, place), edge(to, place));
    if clear(from, to) {
        return to;
    }
    let corners = [(lo.x - ROOM, lo.y - ROOM), (hi.x + ROOM, lo.y - ROOM), (hi.x + ROOM, hi.y + ROOM), (lo.x - ROOM, hi.y + ROOM)].map(Vec2::from);
    // (how far it is from each corner: straight, or by the one next to it, or by the one next to that)
    let mut left = corners.map(|c| if clear(c, to) { c.distance(to) } else { f32::MAX });
    for (k, step) in (0..8).flat_map(|k| [(k % 4, 1), (k % 4, 3)]) {
        let next = (k + step) % 4;
        left[k] = left[k].min(corners[k].distance(corners[next]) + left[next]);
    }
    let far = |k: usize| from.distance(corners[k]) + left[k];
    (0..4).filter(|&k| from.distance(corners[k]) > GIVE && clear(from, corners[k])).min_by(|&a, &b| far(a).total_cmp(&far(b))).map_or(to, |k| corners[k])
}

#[cfg(test)]
mod tests {
    use bevy::math::{EulerRot, Quat};

    use super::*;

    /// A place to keep out of, 4 m by 4 (numbers of this test's own).
    const PLACE: (Vec2, Vec2) = (Vec2::new(-2.0, -12.0), Vec2::new(2.0, -8.0));

    /// The whole way `round` leads by, and how long it is.
    fn way(from: Vec2, to: Vec2) -> (Vec<Vec2>, f32) {
        let mut at = vec![from];
        while at[at.len() - 1] != to && at.len() < 9 {
            at.push(round(at[at.len() - 1], to, PLACE));
        }
        let long = at.windows(2).map(|w| w[0].distance(w[1])).sum();
        (at, long)
    }

    /// A way goes by the corners on its shorter side, and straight where nothing is in between.
    #[test]
    fn the_way_goes_by_the_nearer_side() {
        let (left, right) = ([Vec2::new(-2.5, -7.5), Vec2::new(-2.5, -12.5)], [Vec2::new(2.5, -7.5), Vec2::new(2.5, -12.5)]);
        for (x, corners) in [(-0.3, left), (0.3, right)] {
            // (from where one is held, half a hair in the place, to in front of it and back)
            let (from, to) = (Vec2::new(x, -8.01), Vec2::new(x, -22.0));
            assert_eq!(way(from, to).0, [from, corners[0], corners[1], to]);
            assert_eq!(way(to, from).0[..3], [to, corners[1], corners[0]]);
        }
        for (from, to) in [((0.0, -7.0), (0.0, 5.0)), ((3.0, -5.0), (3.0, -20.0)), ((-4.0, -12.4), (4.0, -12.4))] {
            assert_eq!(round(from.into(), to.into(), PLACE), Vec2::from(to), "nothing between {from:?} and {to:?}");
        }
    }

    /// From anywhere round the place to anywhere else round it the way comes to its end, never leads through the place, and is no
    /// longer than any other by the corners.
    #[test]
    fn the_way_keeps_out_and_is_the_shortest() {
        let grid = || (-4..=4).flat_map(|i| (-9..=-1).map(move |k| Vec2::new(i as f32 * 1.1, k as f32 * 1.7))).filter(|p| p.cmple(PLACE.0).any() || p.cmpge(PLACE.1).any());
        // (looked at every centimetre)
        let through = |a: Vec2, b: Vec2| (0..=(a.distance(b) * 100.0) as usize).map(|k| a.move_towards(b, k as f32 * 0.01)).any(|p| inside(p, (PLACE.0 + 1e-3, PLACE.1 - 1e-3)));
        let open = |way: &[Vec2]| way.windows(2).all(|w| !through(w[0], w[1]));
        let corners = [(-2.5, -12.5), (2.5, -12.5), (2.5, -7.5), (-2.5, -7.5)].map(Vec2::from);
        let mut most = 0;
        for (from, to) in grid().flat_map(|a| grid().map(move |b| (a, b))).filter(|(a, b)| a != b) {
            let (at, long) = way(from, to);
            assert_eq!(at.last(), Some(&to), "{from} to {to}: {at:.1?}");
            assert!(open(&at), "{from} to {to} goes through it: {at:.1?}");
            most = most.max(at.len() - 2);
            for (first, turn, many) in (0..4).flat_map(|k| [1, 3].into_iter().flat_map(move |turn| (1..=3).map(move |many| (k, turn, many)))) {
                let other: Vec<Vec2> = std::iter::once(from).chain((0..many).map(|n| corners[(first + n * turn) % 4])).chain([to]).collect();
                let its = other.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
                assert!(!open(&other) || its > long - 1e-3, "{from} to {to} is {long:.2} m by {at:.1?}, {its:.2} by {other:.1?}");
            }
        }
        assert_eq!(most, 2, "corners on the longest way");
    }

    /// A ramp 3 m wide of a ship that stands at `ship`: on the ground at z -13, 4 m up at -5, under rooms from the nose at -20 to
    /// 8 (numbers of this test's own). It is a step up at -12 and a body's height at -9.2.
    fn let_down(ship: Transform) -> Ramp {
        let [a, b, c, d] = [(-1.5, 0.0, -13.0), (1.5, 0.0, -13.0), (1.5, 4.0, -5.0), (-1.5, 4.0, -5.0)].map(Vec3::from);
        let rooms = [(-4.0, 5.0, -20.0), (4.0, 9.0, 8.0)].map(Vec3::from);
        Ramp::of(&[([a, b, c], 0), ([a, c, d], 0)], 0.0, ship, rooms.into_iter()).expect("a ramp in the way")
    }

    /// Who is on the ground is led round the ramp, wherever the ship stands and however it is turned; who is on it or aboard, or
    /// comes up it to one aboard, is left to go as he would.
    #[test]
    fn who_is_on_the_ground_is_led_round_the_ramp() {
        let cases = [
            ("from under the hull to in front", (0.1, 0.0, -4.0), (0.1, 0.0, -22.0), Some((2.4, -8.3))),
            ("from in front to under the hull", (0.1, 0.0, -15.0), (0.1, 0.0, 0.0), Some((2.4, -12.9))),
            ("from its foot to under the hull", (0.1, 0.4, -12.2), (0.1, 0.0, 0.0), Some((2.4, -12.9))),
            ("to one on a hill behind the ship", (0.1, 0.0, -15.0), (0.1, 6.0, 30.0), Some((2.4, -12.9))),
            ("to one in the rooms over the ramp", (0.1, 0.0, -4.0), (0.1, 5.0, -9.5), Some((0.1, -8.8))),
            ("to one over its lower half", (0.1, 0.0, -4.0), (0.1, 5.0, -10.5), Some((2.4, -8.3))),
            ("to him from beside its foot", (3.0, 0.0, -12.9), (0.1, 5.0, -10.5), Some((0.1, -12.4))),
            ("to him from in front of it", (0.1, 0.0, -12.4), (0.1, 5.0, -10.5), None),
            ("to one on its foot", (0.1, 0.0, -4.0), (0.1, 0.3, -12.4), Some((2.4, -8.3))),
            ("from beside it to one aboard", (3.0, 0.0, -11.0), (-3.0, 5.0, -11.0), Some((2.4, -12.9))),
            ("up it to one aboard", (0.1, 0.0, -15.0), (0.1, 5.0, 0.0), None),
            ("from half way up it", (0.1, 2.0, -9.0), (0.1, 0.0, 6.0), None),
            ("from the rooms", (0.1, 5.0, 0.0), (0.1, 0.0, -22.0), None),
            ("past it", (3.0, 0.0, -4.0), (3.0, 0.0, -22.0), Some((3.0, -22.0))),
        ];
        for ship in [Transform::IDENTITY, Transform::from_xyz(40.0, 3.0, -7.0).with_rotation(Quat::from_euler(EulerRot::YXZ, 2.2, 0.07, -0.05))] {
            let ramp = let_down(ship);
            for (what, from, to, first) in cases {
                let way = ramp.way(ship.transform_point(from.into()), ship.transform_point(to.into())).map(|p| ship.compute_affine().inverse().transform_point3(p));
                let wanted = first.map(|(x, z)| Vec3::new(x, from.1, z));
                assert_eq!(way.is_some(), wanted.is_some(), "{what}: {way:.2?}");
                assert!(way.zip(wanted).is_none_or(|(a, b)| a.distance(b) < 0.01), "{what}: {way:.2?}, not {wanted:.2?}");
            }
            // (those who follow one in the rooms over it stand on the ground behind it, or in front of its lower half; elsewhere it is his
            // own place)
            let beside = [((0.1, 5.0, -9.5), (0.1, 0.0, -8.8)), ((0.1, 5.0, -10.5), (0.1, 0.0, -12.4)), ((0.1, 5.0, 2.0), (0.1, 5.0, 2.0)), ((3.0, 0.3, -10.0), (3.0, 0.3, -10.0))];
            for (at, near) in beside.map(|(at, near)| (Vec3::from(at), Vec3::from(near))) {
                let found = ship.compute_affine().inverse().transform_point3(ramp.beside(ship.transform_point(at)));
                assert!(found.distance(near) < 0.01, "beside {at:.2}: {found:.2}");
            }
            // (what of it a feeler meets is the ramp; the ground in front of it and a leg beside it aren't)
            let places = [(0.0, 1.0, -11.0), (1.5, 0.9, -11.2), (-1.5, 3.9, -5.2), (0.0, 0.8, -14.0), (2.0, 0.8, -9.0)];
            assert_eq!(places.map(|p| ramp.holds(ship.transform_point(p.into()))), [true, true, true, false, false]);
            for (p, far) in places.into_iter().zip([0.0, 0.0, 0.0, 1.0, 0.5]) {
                assert!((ramp.off(ship.transform_point(p.into())) - far).abs() < 1e-3, "{p:?} is {far} m from it");
            }
        }
    }

    /// Whoever goes that way a little at a time, held at the place's edge as the ramp holds him, gets there and makes no detour:
    /// from a hair beside a corner too, and to where he'd go just inside the place's side.
    #[test]
    fn whoever_walks_it_gets_there() {
        let places = || [-4.4, -2.48, -1.95, -0.4, 0.0, 1.2, 1.95, 2.05, 2.57, 3.5].into_iter().flat_map(|x| [-16.0, -12.55, -11.95, -10.0, -8.05, -7.9, -7.52, -3.0].map(|z| Vec2::new(x, z)));
        for (from, to) in places().flat_map(|a| places().map(move |b| (a, b))).filter(|(a, _)| !inside(*a, PLACE)) {
            // (as long as the way by its corners, and one more for whoever starts at one)
            let (end, most) = (edge(to, PLACE), way(from, edge(to, PLACE)).1 + 1.0);
            for stride in [0.05, 0.47] {
                let (mut at, mut long) = (from, 0.0);
                while at.distance(end) > 0.02 {
                    let next = edge(at.move_towards(round(at, to, PLACE), stride), PLACE);
                    long += next.distance(at);
                    assert!(next != at && long < most, "from {from} to {to}, {stride} m at a time: at {next:.2} after {long:.1} m");
                    at = next;
                }
            }
        }
    }

    /// A place inside is gone to at its nearest edge, from any side.
    #[test]
    fn a_place_inside_is_gone_to_from_its_nearest_side() {
        for (to, edge) in [((0.5, -8.4), (0.5, -8.0)), ((0.5, -11.5), (0.5, -12.0)), ((-1.8, -10.0), (-2.0, -10.0))] {
            let from = Vec2::new(0.0, -5.0);
            let end = (0..4).fold(from, |at, _| round(at, to.into(), PLACE));
            assert_eq!(end, Vec2::from(edge), "from {from} to {to:?}");
        }
    }
}
