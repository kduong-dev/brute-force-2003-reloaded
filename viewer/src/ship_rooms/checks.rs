//! What the ships' checks share (#983, #982; tests only): looks at what is drawn of a parked ship, a body that goes through it as
//! bf_play's characters do, on foot and in jumps, the search of everywhere it gets to, and the flight of a thrown grenade; and plates
//! for made-up ships, which need none of the game's files. Each ship's own checks say what is to be found there (`Site`).

use std::collections::{HashMap, HashSet};

use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use super::body::{GRAVITY, HEAD_ROOM, HEIGHT, LEDGE, LEDGE_DROP, RADIUS, STEP_UP, TAKE_OFF};
use super::clip::{area, fan, Vertex};
use super::furniture::Prop;
use super::kinds::CHAIR;
use super::seats::{Seat, Window, OPEN, REACH};
use super::{bounced, ceiling, over_a_floor, short_of, HOLLOW_METAL, WINDOW_GLASS};
use crate::arena::{Arena, Body, Mover};
use crate::bf::character::Geoset;
use crate::bf::collision::MATERIAL_ID;

/// A ship as the checks go through it. Every place is in its own frame.
pub trait Site: Sync {
    /// What it is called in what the checks say.
    fn name(&self) -> &str;
    /// The ship with all that is in it in an arena, leaning so (its frame turned about its origin, the ground level as ever), and its number
    /// there.
    fn leaning(&self, lean: Quat) -> (Arena, u32);
    /// Every triangle that is drawn of it, of its ramp and of what stands in it.
    fn drawn(&self) -> Vec<[Vec3; 3]>;
    /// How far (m) a place is inside its skin, or inside its rooms where that is what counts: less than nothing outside.
    fn inside(&self, p: Vec3) -> f32;
    /// Whether one whose feet are at `p` is in its rooms, not on the ground or low on the ramp.
    fn aboard(&self, p: Vec3) -> bool;
    /// Whether who jumps from `from` may come down on the ground, at `to`: out over the ramp.
    fn leaves(&self, from: Vec3, to: Vec3) -> bool;
    /// Whether a search goes on from `p` on the ground: on the ramp, or right by it.
    fn by_the_ramp(&self, p: Vec3) -> bool;
    /// Whether a look or a flight from `from` along `way`, `far` (m), goes through the ramp's opening.
    fn through_the_ramp(&self, from: Vec3, way: Vec3, far: f32) -> bool;
    /// How far one may fall (m) who steps off an edge at `p`; None where nobody is to come to one.
    fn drop(&self, p: Vec3) -> Option<f32>;
    /// Whether `p` is on top of a railing, which one can come down on in a jump, and nothing need be drawn under his feet.
    fn on_a_railing(&self, _p: Vec3) -> bool {
        false
    }
}

/// A geoset of triangles with corners of their own, each facing along its winding.
pub fn geoset(material: u32, tris: &[[Vec3; 3]]) -> Geoset {
    let normals = tris.iter().flat_map(|t| [area(t).normalize().to_array(); 3]).collect();
    Geoset { positions: tris.iter().flatten().map(|p| p.to_array()).collect(), normals, uvs: vec![[0.0; 2]; 3 * tris.len()], joints: vec![], weights: vec![],
             indices: (0..3 * tris.len() as u32).collect(), material, indoor: false, frames: vec![] }
}

/// A flat face as triangles that face `toward`.
pub fn plate(points: &[Vec3], toward: Vec3) -> Vec<[Vec3; 3]> {
    let out = area(points).dot(toward) >= 0.0;
    fan(points).map(|t| if out { t } else { [t[0], t[2], t[1]] }).collect()
}

/// Triangles as a collision surface has them: each with its twin facing the other way.
pub fn twinned(tris: &[[Vec3; 3]]) -> Vec<([Vec3; 3], u8)> {
    tris.iter().flat_map(|&t| [t, [t[0], t[2], t[1]]]).map(|t| (t, HOLLOW_METAL)).collect()
}

/// A closed pipe along a ship from `z.0` to `z.1` whose section is `section`: its corners on the right side from the bottom up,
/// mirrored on the left, with a plate across at both ends.
pub fn pipe(section: &[(f32, f32)], z: (f32, f32)) -> Vec<[Vec3; 3]> {
    let mirrored = section.iter().rev().map(|&(x, y)| (-x, y));
    let ring: Vec<(f32, f32)> = section.iter().copied().chain(mirrored).collect();
    let middle = ring.iter().map(|&(x, y)| Vec2::new(x, y)).sum::<Vec2>() / ring.len() as f32;
    let ends = [(z.0, Vec3::NEG_Z), (z.1, Vec3::Z)].into_iter().flat_map(|(z, out)| plate(&ring.iter().map(|&(x, y)| Vec3::new(x, y, z)).collect::<Vec<_>>(), out));
    let sides = (0..ring.len()).flat_map(|k| {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        plate(&[(a, z.0), (a, z.1), (b, z.1), (b, z.0)].map(|((x, y), z)| Vec3::new(x, y, z)), ((Vec2::new(a.0 + b.0, a.1 + b.1) / 2.0) - middle).extend(0.0))
    });
    ends.chain(sides).collect()
}

/// A shot at one of a ship's windows (`panes`) meets glass, from inside and from outside, and nothing else that stops one in the ship is
/// glass: `solid` is what does, and `a` the ship with it.
pub fn windows_are_glass(name: &str, a: &Arena, solid: &[([Vec3; 3], u8)], panes: &[[Vertex; 3]]) {
    let glass = WINDOW_GLASS & MATERIAL_ID;
    for pane in panes {
        let t = pane.map(|c| c.at);
        let (middle, out) = ((t[0] + t[1] + t[2]) / 3.0, area(&t).normalize());
        for way in [out, -out] {
            let met = a.ray_material(middle - way * 0.2, way, 0.4);
            assert!(met.is_some_and(|(far, material)| (far - 0.2).abs() < 0.01 && material == glass), "{name}: a shot at the window at {middle:.2} along {way:.2} meets {met:?}");
        }
    }
    assert_eq!(solid.iter().filter(|(_, material)| material & MATERIAL_ID == glass).count(), 2 * panes.len(), "{name}: what is glass");
}

/// How far along the ray from `o` along `d` it meets the triangle (m), and whether from its front.
pub fn meet(t: &[Vec3; 3], o: Vec3, d: Vec3) -> Option<(f32, bool)> {
    let (e, f) = (t[1] - t[0], t[2] - t[0]);
    let n = e.cross(f);
    let toward = n.dot(d);
    if toward.abs() < 1e-9 {
        return None;
    }
    let at = n.dot(t[0] - o) / toward;
    let p = o + d * at - t[0];
    let (u, v) = (p.cross(f).dot(n) / n.length_squared(), e.cross(p).dot(n) / n.length_squared());
    (at > 1e-4 && u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001).then_some((at, toward < 0.0))
}

/// `n` directions spread evenly over the sphere (a spiral).
pub fn ways(n: usize) -> impl Iterator<Item = Vec3> {
    (0..n).map(move |k| {
        let y = 1.0 - (2 * k + 1) as f32 / n as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), k as f32 * 2.399_963);
        Vec3::new(r * a.cos(), y, r * a.sin())
    })
}

/// Triangles by the square metres (x, z) they lie over: what a look straight up or down, or a short one, can meet.
pub fn by_square(tris: impl Iterator<Item = [Vec3; 3]>) -> HashMap<(i32, i32), Vec<[Vec3; 3]>> {
    let mut out: HashMap<_, Vec<_>> = HashMap::new();
    for t in tris {
        for square in squares(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
            out.entry(square).or_default().push(t);
        }
    }
    out
}

/// The square metres (x, z) a box from `lo` to `hi` lies over.
pub fn squares(lo: Vec3, hi: Vec3) -> impl Iterator<Item = (i32, i32)> {
    let (lo, hi) = (lo.floor().as_ivec3(), hi.floor().as_ivec3());
    (lo.x..=hi.x).flat_map(move |x| (lo.z..=hi.z).map(move |z| (x, z)))
}

/// How far a body goes at a time on foot (m): less than bf_play cuts a walk over the ground into (play.rs GROUND_STEP, 0.12).
pub const STRIDE: f32 = 0.085;

/// One stride of a body at `at` toward `to`, as bf_play's characters go: swept to the side against the walls
/// (`Arena::move_body`), its feet on the floor within a step, unless that raises it into a wall
/// (`Arena::clear`), or on one down to `drop` m lower. An error says where it fell farther or was in a solid.
pub fn stride(a: &Arena, at: Vec3, to: Vec2, drop: f32) -> Result<Vec3, String> {
    let here = at.xz();
    let next = a.move_body(here, here + (to - here).clamp_length_max(STRIDE), RADIUS, at.y, at.y + HEIGHT, STEP_UP, None, Mover::Player);
    let Some((y, ..)) = a.floor_at(next.x, next.y, at.y + STEP_UP, Mover::Player) else { return Err(format!("no floor at {next:.2}, from {at:.2}")) };
    if y < at.y - drop {
        return Err(format!("falls {:.2} m at {next:.2}, from {at:.2}", at.y - y));
    }
    let free = y <= at.y + 1e-3 || a.clear(next, RADIUS, y, y + HEIGHT, STEP_UP, Mover::Player);
    let at = if free { Vec3::new(next.x, y, next.y) } else { at };
    if a.inside_span(at.xz(), at.y + STEP_UP, at.y + HEIGHT).is_some() {
        return Err(format!("in a solid at {at:.2}"));
    }
    Ok(at)
}

/// A stride that goes down no farther than a step.
pub fn step(a: &Arena, at: Vec3, to: Vec2) -> Result<Vec3, String> {
    stride(a, at, to, STEP_UP)
}

/// Walks a body from `at` along `route` (x, z, and the floor it should stand on there), a `step` at a time.
/// An error says where it stuck, fell or stood wrong.
pub fn walk(a: &Arena, mut at: Vec3, route: &[(f32, f32, f32)]) -> Result<Vec3, String> {
    for &(x, z, floor) in route {
        let to = Vec2::new(x, z);
        let mut left = to.distance(at.xz());
        let mut slow = 0;
        while left > 0.05 {
            at = step(a, at, to)?;
            let now = to.distance(at.xz());
            slow = if now > left - STRIDE * 0.3 { slow + 1 } else { 0 };
            if slow > 12 {
                return Err(format!("stuck at {at:.2} on the way to ({x:.1}, {z:.1})"));
            }
            left = now;
        }
        if (at.y - floor).abs() > 0.06 {
            return Err(format!("stands at {at:.2}, not on {floor:.2}"));
        }
    }
    Ok(at)
}

/// The speed the squad's four run at when a player has them (m/s): their types' own, 7.8 or 7.9 (viewer/docs/play/ground-speed.md).
/// A body keeps it in the air, but for a hundredth every thirtieth of a second (play.rs AIR_DRAG), left out here.
pub const RUN: f32 = 7.8;
/// The speed of the fastest dash among them (m/s), Brutus's.
pub const DASH: f32 = 8.7;
/// A jump still on its way after this long (s) never comes to rest: down from the upper deck to the ground is 1.5.
pub const LONGEST: f32 = 10.0;

/// A jump: which way and how fast it goes over the ground (x, z, m/s), and in how many steps a second it is flown.
pub type Jump = (Vec2, f32);

/// Where a body in the air comes down that is at `at`, rising at `up` m/s, the floor it last had under it at height `floor`: moved
/// as play.rs moves one, its rise held under the ship's ceilings (`under_rock`), its drop not swept but ended by that floor, its
/// move swept level with its feet where they are by then, and out of what it overlaps there; the floor taken that is under its
/// middle, or within LEDGE of it, no higher than a step over its feet, and one more than a step lower fallen to. An error says
/// where there is none, or that it never comes to rest, with the last of its way.
pub fn aloft(a: &Arena, ship: u32, (mut at, mut up, mut floor): (Vec3, f32, f32), (way, rate): Jump) -> Result<Vec3, String> {
    let (dt, mut trail) = (1.0 / rate, vec![]);
    for _ in 0..(LONGEST / dt) as usize {
        let (to, mut feet) = (at.xz() + way * dt, at.y + (up - GRAVITY * dt / 2.0) * dt);
        up -= GRAVITY * dt;
        if feet > at.y {
            let (mid, top) = (at.y + HEIGHT / 2.0, HEIGHT + HEAD_ROOM);
            feet = feet.min(ceiling(a, ship, at.xz(), to, RADIUS, mid, feet + top - mid).unwrap_or(f32::MAX) - top).max(floor);
        }
        let landed = up < 0.0 && feet <= floor;
        if landed {
            (feet, up) = (floor, 0.0);
        }
        let next = a.move_body(at.xz(), to, RADIUS, feet, feet + HEIGHT, STEP_UP, None, Mover::Player);
        let under = a.floor_at(next.x, next.y, feet + STEP_UP, Mover::Player).or_else(|| a.floor_around(next.x, next.y, LEDGE, feet - LEDGE_DROP, feet + STEP_UP, Mover::Player));
        floor = under.ok_or_else(|| format!("no floor under {:.2} in the world", next.extend(feet).xzy()))?.0;
        at = next.extend(feet).xzy();
        if landed && feet - floor <= STEP_UP {
            return Ok(at.with_y(floor));
        }
        trail.push(at);
    }
    let last: Vec<String> = trail.iter().skip(trail.len().saturating_sub(8)).map(|p| format!("{p:.3}")).collect();
    Err(format!("still on its way after {LONGEST} s, in the world at {}", last.join(", ")))
}

/// Where a body that jumps at `from` comes down (`aloft`).
pub fn leap(a: &Arena, ship: u32, from: Vec3, jump: Jump) -> Result<Vec3, String> {
    aloft(a, ship, (from, TAKE_OFF, from.y), jump)
}

/// The eight ways a body is sent from a place (x, z), each 1 long.
pub fn eight_ways() -> impl Iterator<Item = Vec2> {
    (0..8).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4))
}

/// The jumps a search makes in the ship (`search`).
#[derive(Clone, Copy)]
pub struct Jumps {
    /// from every how many rows and lines of the places it reaches
    pub apart: i32,
    /// how fast over the ground (m/s) and in how many steps a second, each of them all eight ways
    pub flights: &'static [(f32, f32)],
}

impl Jumps {
    /// Every one made from a place.
    pub fn each(self) -> impl Iterator<Item = Jump> {
        // (a standing one goes no way)
        self.flights.iter().flat_map(|&(speed, rate)| eight_ways().take(if speed > 0.0 { 8 } else { 1 }).map(move |way| (way * speed, rate)))
    }
}

/// The jumps of the check that always runs: a run's, from every third row and line, in a capture's steps, the longest there are, and
/// in a usual screen's.
pub const SOME: Jumps = Jumps { apart: 3, flights: &[(RUN, 15.0), (RUN, 60.0)] };
/// The jumps on a slope: as SOME, but at 30 steps a second and not at 15, at which the walkway's steps are too steep there for a
/// run's (viewer/docs/maps/troop-ship.md, "Not done").
pub const SOME_ON_A_SLOPE: Jumps = Jumps { apart: 3, flights: &[(RUN, 30.0), (RUN, 60.0)] };
/// The jumps of the two long checks: from everywhere, standing, at a walk, at half a run, at a run and at a dash. No dash at 15 steps
/// a second, for the same reason.
pub const EVERY: Jumps = Jumps { apart: 1, flights: &[
    (0.0, 15.0), (0.0, 30.0), (0.0, 60.0), (2.4, 15.0), (2.4, 30.0), (2.4, 60.0), (4.8, 15.0), (4.8, 30.0), (4.8, 60.0),
    (RUN, 15.0), (RUN, 30.0), (RUN, 60.0), (DASH, 30.0), (DASH, 60.0),
] };

/// The frame of a ship that leans so many `degrees`, its side toward `down` (level) the lower one.
pub fn leaning(down: Vec3, degrees: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + down * degrees.to_radians().tan()).normalize())
}

/// One search of a ship (`search`).
#[derive(Clone, Copy)]
pub struct Search {
    /// how the ship leans: its frame in the world, turned about its origin
    pub lean: Quat,
    /// over which place it starts, in the ship's frame
    pub from: Vec3,
    /// how far it is sent each way from a place it has reached (m)
    pub reach: f32,
    /// the jumps it makes as well; None for one on foot alone
    pub jumps: Option<Jumps>,
}

/// What `f` makes of each of `all`, in their order, worked out side by side on as many threads as the PC has processors: a search's
/// jumps from one place, eight thousandths of a second each.
pub fn side_by_side<T: Copy + Sync, R: Send>(all: &[T], f: impl Fn(T) -> R + Sync) -> Vec<R> {
    let (each, f) = (all.len().div_ceil(std::thread::available_parallelism().map_or(1, |n| n.get())).max(1), &f);
    std::thread::scope(|threads| {
        let parts: Vec<_> = all.chunks(each).map(|part| threads.spawn(move || part.iter().map(|&t| f(t)).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|part| part.join().expect("a part of them")).collect()
    })
}

/// Sends a body eight ways from every place it reaches, a place each 0.2 m, on foot and in the jumps asked for. Gives back the
/// places in the ship where it was right, in the ship's frame, and what was wrong elsewhere: where it falls, stands in a solid, has nothing
/// drawn under its feet or something drawn through its middle, is outside the ship, or can't go back on foot; the first few with the
/// way it got there. From a wrong place it goes no further.
fn search(site: &impl Site, Search { lean, from, reach, jumps }: Search) -> (Vec<Vec3>, Vec<String>) {
    let (a, ship) = site.leaning(lean);
    // (a place in the ship's frame: what is drawn of it, its hull and its rooms are looked at there)
    let ours = |p: Vec3| lean.inverse() * p;
    // (every look is straight up or down)
    let over_ground = by_square(site.drawn().into_iter());
    let look = |from: Vec3, d: Vec3| over_ground.get(&(from.x.floor() as i32, from.z.floor() as i32)).into_iter().flatten()
        .filter_map(|t| meet(t, from + Vec3::Y * 0.6, d)).map(|m| m.0).fold(f32::MAX, f32::min);
    // (what is wrong with a body that stands at `p`, in the ship's frame)
    let faults = |p: Vec3| {
        let mut out = vec![];
        // (what is under the middle of its feet, or within their breadth of it)
        let under = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| look(p + d * 0.12, Vec3::NEG_Y) - 0.6);
        if under.iter().all(|u| u.abs() > 0.3) && !site.on_a_railing(p) {
            out.push(format!("the first drawn thing under it is {:.2} m under its feet", under[0]));
        }
        let over = look(p, Vec3::Y) + 0.6;
        if over < HEIGHT - 0.05 {
            out.push(format!("something drawn {over:.2} m over its feet"));
        }
        let inside = site.inside(p + Vec3::Y);
        if inside < RADIUS * 0.5 {
            out.push(format!("{inside:.2} m from the hull's skin"));
        }
        out
    };
    let place = |p: Vec3| ((p.x / 0.2).round() as i32, (p.z / 0.2).round() as i32, (p.y / 0.4).round() as i32);
    let aboard = |p: Vec3| site.aboard(ours(p));
    let start = lean * from;
    let start = start.with_y(a.floor_at(start.x, start.z, start.y + STEP_UP, Mover::Player).expect("a floor to start on").0);
    // (each place reached, with where it was first reached from and in which jump, and with every place it was reached from on foot)
    let (mut seen, mut before, mut left) = (HashMap::from([(place(start), (start, None))]), HashMap::<_, Vec<_>>::new(), vec![start]);
    let (mut reached, mut wrong) = (vec![], vec![]);
    let say = |wrong: &mut Vec<String>, seen: &HashMap<(i32, i32, i32), (Vec3, Option<Jump>)>, p: Vec3, what: String| {
        let mut what = format!("at {:.2} in the ship: {what}", ours(p));
        // (at once, as a long search may be stopped before its end)
        if wrong.len() < 20 {
            let mut to = p;
            for (from, jump) in (0..12).map_while(|_| { let last = seen.get(&place(to)).copied(); last.inspect(|l| to = l.0) }) {
                what += &jump.map_or(format!(", from {:.2}", ours(from)), |(way, rate)| format!(", in a jump of {way:.1} m/s, {rate} steps a second, from {:.2}", ours(from)));
            }
            println!("{}: {what}", site.name());
        }
        wrong.push(what);
    };
    while let Some(at) = left.pop() {
        let (here, stood) = (place(at), ours(at));
        let drop = site.drop(stood);
        // (over an edge it falls from right beside it, in a capture's steps: the longest there are before a wall under it holds it.
        // How far down it is there says nothing: in a ship that leans, what is straight under it is behind that wall)
        let go = |p: Vec3, to: Vec2| {
            let next = stride(&a, p, to, if drop.is_some() { f32::MAX } else { STEP_UP })?;
            if next.y >= p.y - STEP_UP {
                return Ok(next);
            }
            let down = aloft(&a, ship, (next.with_y(p.y), 0.0, next.y), (Vec2::ZERO, 15.0))?;
            if down.y < p.y - drop.unwrap_or(STEP_UP) { Err(format!("falls {:.2} m, to {:.2}", p.y - down.y, ours(down))) } else { Ok(down) }
        };
        let on_foot = eight_ways().map(|d| ((0..3).try_fold(at, |p, _| go(p, at.xz() + d * reach)), None));
        let jumps: Vec<Jump> = jumps.filter(|j| aboard(at) && here.0 % j.apart == 0 && here.1 % j.apart == 0).into_iter().flat_map(Jumps::each).collect();
        let in_the_air = side_by_side(&jumps, |jump| (leap(&a, ship, at, jump), Some(jump)));
        for (to, jump) in on_foot.chain(in_the_air) {
            // (a jump that leads to no place is named with what came of it)
            let told = |what: String| jump.map_or(what.clone(), |(way, rate)| format!("{what}, in a jump of {way:.1} m/s, {rate} steps a second; it had come there"));
            let p = match to {
                Ok(p) => p,
                Err(e) => {
                    if aboard(at) {
                        say(&mut wrong, &seen, at, told(e));
                    }
                    continue;
                }
            };
            let stands = ours(p);
            if !aboard(p) {
                // (who comes down there other than out over the ramp went through a wall or a floor)
                if aboard(at) && !site.leaves(stood, stands) {
                    say(&mut wrong, &seen, at, told(format!("it gets out of the ship, to {stands:.2}")));
                    continue;
                }
                if !site.by_the_ramp(stands) {
                    continue;
                }
            }
            if jump.is_none() {
                before.entry(place(p)).or_default().push(here);
            }
            if seen.contains_key(&place(p)) {
                continue;
            }
            seen.insert(place(p), (at, jump));
            assert!(seen.len() < 20_000, "{}: no end to the places a body gets to, the last {stands:.2}", site.name());
            if aboard(p) {
                let faults = faults(stands);
                if !faults.is_empty() {
                    faults.into_iter().for_each(|what| say(&mut wrong, &seen, p, what));
                    continue;
                }
                reached.push(p);
            }
            left.push(p);
        }
    }
    // (back from the start along every way it went on foot: where that doesn't lead, nobody gets out again, or only in a jump, and
    // whoever is held on all sides by walls he can't see won't try one)
    let (mut home, mut left) = (HashSet::from([place(start)]), vec![place(start)]);
    while let Some(p) = left.pop() {
        left.extend(before.get(&p).into_iter().flatten().filter(|q| home.insert(**q)));
    }
    for p in reached.iter().filter(|p| !home.contains(&place(**p))) {
        say(&mut wrong, &seen, *p, "no way back on foot".into());
    }
    (reached.into_iter().map(ours).collect(), wrong)
}

/// Searches a ship and says how it went (`search`): fails where anything was wrong. Which search it was, for what its ship's own checks have
/// to say of it, and the places it got to.
pub fn searched(site: &impl Site, how: Search) -> (String, Vec<Vec3>) {
    let which = format!("{}, from {:.2}{}{}", site.name(), how.from, if how.jumps.is_some() { " with jumps" } else { "" }, if how.lean == Quat::IDENTITY { "" } else { ", on a slope" });
    let (reached, wrong) = search(site, how);
    println!("{which}: {} places in the ship, {} wrong", reached.len(), wrong.len());
    assert!(wrong.is_empty(), "{which}: {} wrong, the first {}", wrong.len(), wrong[0]);
    (which, reached)
}

/// Every chair among a ship's `props` is one of its `seats`, and each of those has its chair, as large as the game's: who sits there is posed on
/// it as it is.
pub fn every_chair_is_a_seat<R>(name: &str, props: &[Prop<R>], seats: &[Seat]) {
    let chairs: Vec<_> = props.iter().filter(|p| p.kind == CHAIR).collect();
    for p in &chairs {
        assert!(seats.iter().any(|s| s.at == p.at && s.turn == p.turn) && p.scale == Vec3::ONE && p.roll == 0.0, "{name}: the chair at {:.2} is no seat", p.at);
    }
    assert_eq!(chairs.len(), seats.len(), "{name}: its chairs and its seats");
    for (k, s) in seats.iter().enumerate() {
        assert!(!seats[..k].iter().any(|t| t.name == s.name), "{name}: two seats are called {}", s.name);
    }
}

/// Each of a ship's `seats` can be got to on foot, sat down in and left again. Of the places a body gets to in the search `how`, one at least is near
/// enough to sit down from, and from each of those one gets up to where he was. Where others stand there and all round the seat, one after the other
/// as they get up, each is set down at a place of his own that a body gets to on foot as well, so none is held between things, and none where
/// another is (`Seat::beside`); and when there is no place left, he is told so. And what is drawn before the seat is as far from the hips as the
/// seat says (`Seat::toes`).
pub fn seats_are_right(site: &impl Site, seats: &[Seat], how: Search) {
    let (which, reached) = searched(site, how);
    let ((a, ship), frame) = (site.leaning(how.lean), Transform::from_rotation(how.lean));
    let world = |p: Vec3| frame.transform_point(p);
    let over_ground = by_square(site.drawn().into_iter());
    for s in seats {
        let near: Vec<Vec3> = reached.iter().copied().filter(|p| s.from(*p, REACH).is_some() && s.open(&a, &frame, p.xz())).collect();
        assert!(!near.is_empty(), "{which}: nobody gets to the seat {} at {:.2}", s.name, s.at);
        for p in &near {
            let up = s.beside(&a, ship, &frame, Some(*p), |_| false).unwrap_or_else(|| panic!("{which}: who sat down in {} from {p:.2} can't get up", s.name));
            // (right at a wall's corner he is put a step beside it)
            assert!(up.distance(world(*p)) < 0.5 || s.from(ours(&frame, up), REACH).is_some(), "{which}: who sat down in {} from {p:.2} gets up at {:.2}", s.name, ours(&frame, up));
        }
        let mut stood: Vec<Vec3> = vec![];
        while let Some(up) = s.beside(&a, ship, &frame, None, |p| stood.iter().any(|q| q.distance(p) < 2.0 * RADIUS)) {
            let here = ours(&frame, up);
            let nearest = reached.iter().map(|p| p.distance(here)).fold(f32::MAX, f32::min);
            assert!(nearest < 0.25, "{which}: who gets up from {} is put at {here:.2}, {nearest:.2} m from where anybody gets to on foot", s.name);
            assert!(eight_ways().any(|d| step(&a, up, up.xz() + d).is_ok_and(|p| p.distance(up) > STRIDE * 0.5)), "{which}: who gets up from {} is held at {here:.2}", s.name);
            stood.push(up);
            assert!(stood.len() < 40, "{which}: no end to the places round {}", s.name);
        }
        assert!(stood.len() > 1, "{which}: only {} can get up from {}", stood.len(), s.name);
        // (the first thing drawn ahead of the hips past the chair's own foot, as high as toes are and where the feet are: a stick between the
        // knees is in nobody's way)
        let place = s.place();
        let ahead = place.rotation * Vec3::NEG_Z;
        let feet = [-1.0, 1.0].into_iter().flat_map(|side| (2..=6).flat_map(move |i| (0..=6).map(move |k| (side * i as f32 * 0.05, 0.02 + k as f32 * 0.03))));
        let toes = feet.map(|(x, y)| {
            let from = place.transform_point(Vec3::new(x, y, 0.0)) + ahead * 0.35;
            let to = from + ahead * (OPEN - 0.35);
            squares(from.min(to), from.max(to)).filter_map(|q| over_ground.get(&q)).flatten().filter_map(|t| meet(t, from, ahead)).map(|m| m.0 + 0.35).fold(OPEN, f32::min)
        }).fold(OPEN, f32::min);
        println!("{which}: {}: {} places to sit down from; {} can get up one after the other, the first at {:.2}; {toes:.2} m before the toes, {:.2} said", s.name, near.len(), stood.len(), ours(&frame, stood[0]), s.toes);
        assert!(toes > s.toes - 0.001 && toes < s.toes + 0.03, "{which}: {toes:.2} m before the seat {} something is drawn, not {:.2}", s.name, s.toes);
    }
}

/// Who sits at a ship's controls, in `seat`, looks out through all of her `window` wherever his eyes are there (`Seat::eyes`): the first thing drawn in any
/// way through that is the glass, `panes`. So that is where the light of his HUD is, and nothing in the ship keeps the world ahead from him there.
pub fn sees_out(site: &impl Site, seat: &Seat, window: &Window, panes: &[[Vertex; 3]]) {
    /// how many looks, from side to side and from the sill up
    const LOOKS: (usize, usize) = (72, 24);
    let near = |t: &[Vec3; 3]| t[0].z.min(t[1].z).min(t[2].z) < seat.at.z && t[0].z.max(t[1].z).max(t[2].z) > window.foot.1.min(window.top.1) - 2.0;
    let (drawn, glass): (Vec<_>, Vec<_>) = (site.drawn().into_iter().filter(near).collect(), panes.iter().map(|t| t.map(|c| c.at)).collect());
    let first = |tris: &[[Vec3; 3]], from: Vec3, way: Vec3| tris.iter().filter_map(|t| meet(t, from, way)).map(|m| m.0).fold(f32::MAX, f32::min);
    for eye in seat.eyes() {
        let [low, high] = window.seen(eye);
        println!("{}: from {eye:.3} {} sees out from {:.1} to {:.1} degrees up and down, {:.1} and {:.1} to the sides", site.name(), seat.name, low.y.atan().to_degrees(),
                 high.y.atan().to_degrees(), low.x.atan().to_degrees(), high.x.atan().to_degrees());
        for (i, j) in (0..=LOOKS.0).flat_map(|i| (0..=LOOKS.1).map(move |j| (i, j))) {
            // (a hair inside its edges)
            let share = Vec2::new(i as f32 / LOOKS.0 as f32, j as f32 / LOOKS.1 as f32) * 0.99 + 0.005;
            let way = (low + (high - low) * share).extend(-1.0).normalize();
            let (met, out) = (first(&drawn, eye, way), first(&glass, eye, way));
            assert!(out < 20.0 && met > out - 0.01, "{}: from {eye:.2} along {way:.3} he meets something at {:.2}, not the glass", site.name(), eye + way * met.min(60.0));
        }
    }
}

/// A place of the world's in the frame of a ship at `frame`.
fn ours(frame: &Transform, p: Vec3) -> Vec3 {
    frame.compute_affine().inverse().transform_point3(p)
}

/// How many steps a second a grenade is flown in: a capture's, the longest there are, and a usual screen's.
const RATES: [f32; 2] = [15.0, 60.0];
/// The ball a thrown grenade is (m), as bf_play's play_grenade.rs flies it (`fly_grenades`): its GRENADE_RADIUS. The library can't
/// reach that file, so this number and those under it are copies, which nothing keeps the same.
const BALL: f32 = 0.06;
/// What pulls it down (m/s2): play_grenade.rs GRENADE_GRAVITY.
const PULL: f32 = 9.81;
/// The share of its speed it keeps along what it meets: play_grenade.rs GROUND_FRICTION.
const KEPT: f32 = 0.3;
/// The share of its speed into what it meets that it bounces back with: play_grenade.rs RESTITUTION.
const BACK: f32 = 0.35;
/// The speed under which it doesn't bounce back any more (m/s): play_grenade.rs REST_SPEED.
const REST: f32 = 0.4;
/// The fastest a player throws anything (m/s): a Frag as hard as he can, 25.6 (23 N s over its 0.9 kg, play_grenade.rs
/// `throw_velocity`), the way he runs, whose 7.8 it gets as well (play.rs, `carry`).
const THROW: f32 = 33.4;
/// How long a Frag flies before it goes off (s).
const FUSE: f32 = 1.5;

/// One step of a thrown grenade in the parked ship, `dt` s long, as `fly_grenades` has it: off the ship's faces
/// (`bounced`) or onto the floor under it, pushed out of the walls round it, and never through one (`short_of`).
fn fly(a: &Arena, ship: u32, at: Vec3, v: &mut Vec3, dt: f32) -> Vec3 {
    v.y -= PULL * dt;
    let mut to = at + *v * dt;
    let floor = a.floor_below(to.x, to.z, at.y, Body::Thing).map_or(f32::MIN, |f| f.0) + BALL;
    let met = bounced(a, ship, at, to, BALL).or_else(|| (to.y < floor).then(|| (to.with_y(floor), Vec3::Y)));
    if let Some((off, n)) = met {
        to = off;
        let into = v.dot(n);
        if into < 0.0 {
            *v = (*v - n * into) * KEPT + if -into * BACK < REST { Vec3::ZERO } else { n * -into * BACK };
        }
    }
    let out = a.push_out(to.xz(), BALL, to.y - BALL, to.y + BALL, 0.0, Body::Thing);
    let n = (out - to.xz()).normalize_or_zero();
    let into = v.xz().dot(n);
    if into < 0.0 {
        *v -= Vec3::new(n.x, 0.0, n.y) * into * 1.5;
    }
    short_of(a, ship, at, Vec3::new(out.x, to.y, out.y), BALL)
}

/// How many ways a grenade is thrown from each place (`grenades_stay_in`). In the troop ship, with 1,187 and 2,003 ways at 15
/// steps a second, and 701 at 30 and at 60, none was wrong either, in both ships.
const THROWS: usize = 60;
/// From how high over a grenade the ground its blast is put on is looked for (m), or from half way to a ceiling closer to
/// it: play_grenade.rs `blast`, play_ships.rs `under_the_deck`.
const LOOK: f32 = 0.5;

/// Throws grenades as hard as can be from each of `places` in a ship, whatever way: each stays in the ship, but for one that goes out by the
/// ramp's mouth, goes through none of `walls`, what is drawn solid of its rooms, and lies inside at the end. And wherever on its way it goes
/// off, the ground its blast is put on is the ship's floor under it, no lower than `lowest`: not over a ceiling it is close to, not outside
/// under a leaning wall, and not behind a wall from it. Fails where one doesn't.
pub fn grenades_stay_in(site: &impl Site, places: &[(f32, f32, f32)], walls: impl Iterator<Item = [Vec3; 3]>, lowest: f32) {
    let ((a, ship), name, walls) = (site.leaning(Quat::IDENTITY), site.name(), by_square(walls));
    // (whether one of them is on the straight way between two places)
    let crossed = |from: Vec3, to: Vec3| {
        let (way, far) = ((to - from).normalize_or_zero(), from.distance(to));
        squares(from.min(to), from.max(to)).filter_map(|s| walls.get(&s)).flatten().any(|t| meet(t, from, way).is_some_and(|m| m.0 < far))
    };
    let (mut out, mut close, mut leaning, mut wrong) = (0, 0, 0, vec![]);
    let throws = places.iter().flat_map(|&o| ways(THROWS).map(move |d| (Vec3::from(o), d))).flat_map(|(o, d)| RATES.map(|rate| (o, d, rate)));
    for (from, d, rate) in throws {
        let (mut at, mut v, mut by_the_ramp, mut through, mut low, mut lean, mut off) = (from, d * THROW, false, false, false, false, None);
        for _ in 0..(FUSE * rate) as usize {
            let to = fly(&a, ship, at, &mut v, 1.0 / rate);
            let (way, far) = ((to - at).normalize_or_zero(), at.distance(to));
            through = crossed(at, to);
            by_the_ramp = site.through_the_ramp(at, way, far);
            if through || by_the_ramp {
                break;
            }
            at = to;
            let beside = over_a_floor(&a, ship, at);
            let over = ceiling(&a, ship, beside.xz(), beside.xz(), BALL, beside.y, LOOK);
            let top = over.map_or(beside.y + LOOK, |c| (beside.y + c) * 0.5);
            low |= over.is_some();
            lean |= beside != at;
            let ground = a.floor_below(beside.x, beside.z, top, Body::Thing).map(|f| f.0);
            // (no floor of the rooms is lower than that; over the ramp they are open down to the ground outside)
            let right = site.through_the_ramp(beside, Vec3::NEG_Y, 20.0) || ground.is_some_and(|g| g > lowest - 0.01 && g <= beside.y);
            if !right || crossed(at, beside) {
                off = off.or(Some((at, beside, ground)));
            }
        }
        out += by_the_ramp as usize;
        close += low as usize;
        leaning += lean as usize;
        if let Some((at, beside, ground)) = off {
            wrong.push(format!("from {from:.1} toward {d:.2} at {rate} steps a second: at {at:.2} its blast would be put on the ground under {beside:.2}: {ground:.2?}"));
        }
        if !by_the_ramp && (through || site.inside(at) < -BALL) {
            wrong.push(format!("from {from:.1} toward {d:.2} at {rate} steps a second: {} at {at:.2}", if through { "through a wall" } else { "out of the hull" }));
        }
    }
    println!("{name}: {} grenades thrown, {out} out by the ramp, {close} close under a ceiling, {leaning} over a leaning wall, {} wrong", places.len() * THROWS * RATES.len(), wrong.len());
    assert!(wrong.is_empty(), "{name}: {} grenades, the first of them:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
}
