//! The walk graph of a map made with the map editor (#720, Reloaded's own;
//! viewer/docs/nav/made-maps.md). The game's AI walks the world points its levels' data place, and a
//! made map has none: there the squad, the NPCs and the bots had no routes and walked straight at where
//! they were going. This module has bf/walk_field.rs make a graph from the map's finished collision
//! and puts it in `nav::Nav`, where everything that walks a level's graph finds it.
//!
//!  - **When**: once a map file's last piece is in (play_editor_maps.rs `MapFiles::loads`), on a thread
//!    of its own so the load takes no longer (at once in a run made to repeat, `determinism::on`), and
//!    again at each start of play from the map editor (F5, `at_play`), before the first frame of it, from
//!    the map as it is then. Never on one of the game's levels, which keep their own points, nor on
//!    the flat test floor with nothing on it; nor with something more than 16 km from the map's middle
//!    (walk_field.rs MOST_FAR), which a line says: there everyone walks straight, as without a graph.
//!  - **From what** (`graph_of`): the collision a character meets (`Arena::faces_near_except`): the
//!    ground, the placed pieces, shut doors, blockers; not the hummers, which drive off
//!    (`vehicle_objects`). Floors up to 45 degrees (`walked_on`); not into a liquid that burns nor along its
//!    shore (SHORE), nor into one deeper than DEEP (`keep_out`).
//!  - **From where** (`seeds`): every character in the world, and the pickups, turrets, breakables and
//!    vehicles placed on the map: the ground joined to them gets points, and where all of it is small
//!    against the map's largest ground, that too, for whoever comes there later.
//!
//! What walks the graph is play_routes.rs, with the tests of the ground a deathmatch bot's walk takes
//! (`routes::bot`), as the points of a made map no more see a hole or a liquid than an arena's do. Who has no
//! way on foot to any of its points, or none to where it is going, walks straight as without a graph
//! (`routes::graph_for`, `toward`, `move_out`).
//!
//! Test hooks:
//!  * BF_ROUTE_LOG=1 (play_nav.rs): what each making found, how big the graph is and how long each step
//!    took, and who or what stands on none of its ground; =2 each link the exact test refused and why.
//!    A map none can be made for, or whose graph has no point, says so without it.
//!  * BF_ROUTE_SURVEY=<file.json>: at each making, the places the file lists (`places`: its `bases` and
//!    `points`) looked up on the graph, which of them are linked, and how long the ways between are.

use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::nav::{Dest, Graph};
use bf_viewer::bf::walk_field::{self, Ground, Making, Report, TILE_SIDE};
use bf_viewer::json;

use super::editor::{EditorMode, InArena, Placements, Thing};
use super::nav::{Nav, RouteTest};
use super::testtools::Kind;
use super::*;

/// The steepest floor the graph goes over (its normal's y): cos 45. The movement climbs up to 65
/// degrees (arena.rs FLOOR_NORMAL), but holds a dash up a slope that rises more than a step in a frame
/// (play.rs STEP_UP: at 15 frames a second from 45 degrees on). Reloaded's own (#720's leads: floors of
/// 45 to 65 degrees join nothing on the large maps that isn't joined without them).
const WALKED: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The deepest water a route goes through (m, from its surface to the ground): what a character wades with
/// its head out. The game's levels have world points in ponds a character wades (play_liquids.rs
/// `burning_ahead`), none in deep ones. Reloaded's own (the product owner's ticket, #720).
const DEEP: f32 = 1.0;
/// How far under its feet (m) a character's parts reach into a liquid (play_liquids.rs PART_REACH).
const REACH: f32 = 0.15;
/// How far (m) a route keeps from a liquid that burns, along the ground that goes on from it. The levels' own world
/// points keep as far: of the 591 on 14 levels with such ground within 4 m, 1 in 100 is nearer than this to it, and of
/// the 1,036 links that come within 3 m of it 4 in 100. Nearer, one that ran a little wide of a corner stood at a
/// lava pool's edge until its leader came back, the lava right before it on its way (play_liquids.rs `burning_ahead`).
const SHORE: f32 = 1.0;
/// The most tiles of ground looked through (32 m squares: 4 km^2), the nearest a seed first: the largest
/// ground CREATE LEVEL makes is 1,024 of them. A bound on the time a piece lost far away can cost (how far
/// away one may be is bf/walk_field.rs MOST_FAR). Reloaded's own.
const MOST_TILES: usize = 4096;

/// The made graph's schedule: after the map files' (`MapsUpdate`, where a load ends), outside `Update` (a
/// system added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct MadeNavUpdate;

/// What a making gives (`graph_of`): the graph and what it did, or why there is none.
type MadeGraph = Result<(Graph, Report), String>;

/// The making of the map's graph: the map files loaded that it has seen (`MapFiles::loads`), and one under
/// way on its thread, with the map (the session's count) it is for.
#[derive(Resource, Default)]
struct MadeNav {
    loads: usize,
    making: Option<(usize, Mutex<Receiver<MadeGraph>>)>,
}

/// The graph's plugin: its schedule after the map files' (added after theirs), and the making at a start
/// of play.
pub fn plugin(app: &mut App) {
    app.init_schedule(MadeNavUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_maps::MapsUpdate, MadeNavUpdate);
    app.init_resource::<MadeNav>()
        .add_systems(MadeNavUpdate, after_load.run_if(super::testtools::active))
        .add_systems(OnEnter(EditorMode::Play), at_play.after(super::editor::to_play).run_if(super::testtools::active));
}

/// What a making reads of the map.
#[derive(bevy::ecs::system::SystemParam)]
struct Map<'w, 's> {
    level: Res<'w, MapLevel>,
    placements: Res<'w, Placements>,
    placed: Query<'w, 's, &'static InArena>,
}

impl Map<'_, '_> {
    /// The map's collision, where a graph is made of it: a map with no level's points of its own, with
    /// something on it.
    fn arena(&self) -> Option<Arc<world::Arena>> {
        world::arena().filter(|_| self.level.0.is_none())
    }

    /// The places the ground is looked for from (feet, or an object's lowest point): the characters in the
    /// world, and the pickups, turrets, breakables and vehicles on the map. Not an effect, which may
    /// hang anywhere, nor a piece of scenery.
    fn seeds(&self, player: &Player, squad: &Squad) -> Vec<Vec3> {
        let people = std::iter::once(player).chain(&squad.0).filter(|u| !u.dead && !u.absent && !u.stand_in).map(|u| u.position + Vec3::Y * GROUND);
        let things = self.placements.list.iter().filter(|p| matches!(p.thing, Thing::Object { kind, .. } if !kind.is_effect())).map(|p| p.at);
        people.chain(things).collect()
    }

    /// The hummers' collision (their objects' numbers in the arena, play_placed_vehicles.rs).
    fn vehicle_objects(&self) -> Vec<u32> {
        self.placements.list.iter().filter(|p| matches!(p.thing, Thing::Object { kind: Kind::Vehicle(_), .. }))
            .filter_map(|p| self.placed.get(p.entity?).ok()).map(|i| i.object).collect()
    }
}

/// Once a map file is loaded, its graph made: at once in a run made to repeat (a capture's frames may not
/// hang on how long a thread takes), else on a thread, and put in when it's done if the map is still the
/// same. A start of play makes its own and drops one under way.
fn after_load(mut making: ResMut<MadeNav>, files: Res<super::editor_maps::MapFiles>, session: Res<super::testtools::Session>, map: Map,
              mut nav: ResMut<Nav>, mut test: ResMut<RouteTest>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    if making.making.as_ref().is_some_and(|m| m.0 != session.maps) {
        making.making = None;
    }
    if making.loads != files.loads() {
        making.loads = files.loads();
        if let Some(arena) = map.arena() {
            let (seeds, vehicles) = (map.seeds(&player, &squad), map.vehicle_objects());
            if determinism::on() {
                put_in(graph_of(&arena, &vehicles, &seeds), "its last piece is in", &mut nav, &mut test, &mut player, &mut squad);
            } else {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    // (nobody waits for it any more once the map has changed)
                    let _ = tx.send(graph_of(&arena, &vehicles, &seeds));
                });
                making.making = Some((session.maps, Mutex::new(rx)));
            }
        }
    }
    let done = making.making.as_ref().and_then(|(_, rx)| rx.lock().unwrap_or_else(|e| e.into_inner()).try_recv().ok());
    if let Some(made) = done {
        making.making = None;
        put_in(made, "its last piece is in", &mut nav, &mut test, &mut player, &mut squad);
    }
}

/// Play started from the map editor (after `editor::to_play`, which puts the squad on the map): the graph made
/// anew before the first frame of it, from the map as it was changed.
fn at_play(mut making: ResMut<MadeNav>, map: Map, mut nav: ResMut<Nav>, mut test: ResMut<RouteTest>, mut player: ResMut<Player>,
           mut squad: ResMut<Squad>) {
    let Some(arena) = map.arena() else { return };
    making.making = None;
    let made = graph_of(&arena, &map.vehicle_objects(), &map.seeds(&player, &squad));
    put_in(made, "play starts", &mut nav, &mut test, &mut player, &mut squad);
}

/// A made graph put in as the map's: the characters' routes on the one before dropped (`routes::new_graph`:
/// their points are numbers in it), the test walk's too, which walks a made graph as the bots do; and
/// the log and the survey. Where none could be made the map has none, and a line says why; one with no
/// point in it says so too, as everyone walks straight on it.
fn put_in(made: MadeGraph, when: &str, nav: &mut Nav, test: &mut RouteTest, player: &mut Player, squad: &mut Squad) {
    for u in std::iter::once(player).chain(squad.0.iter_mut()) {
        routes::new_graph(u, nav.graph.as_mut());
    }
    test.new_graph();
    nav.graph = match made {
        Ok((graph, report)) => {
            if graph.nodes.is_empty() {
                println!("made graph ({when}): no point in it: {} tiles of the map have {} floors to walk on", report.tiles, report.floors);
            }
            if nav.log {
                log_report(&graph, &report, when);
            }
            if let Ok(file) = std::env::var("BF_ROUTE_SURVEY") {
                survey(&graph, &file);
            }
            Some(graph)
        }
        Err(why) => {
            println!("made graph ({when}): none for this map: {why}");
            None
        }
    };
}

/// Whether the graph goes over a face: a floor up to WALKED steep, no blocker's (a character stands on one
/// only where it fell on it), and none that takes whoever walks on it down it (play_nav.rs `slides_down`).
fn walked_on(f: &world::Face) -> bool {
    f.n.y >= WALKED && !f.blocker && !(f.slides && super::nav::slides_down(f.n))
}

/// Whether a character with its feet at `feet` is where no route goes, and how far (m) from there none goes
/// either: in a liquid that burns it (play_liquids.rs `burns_at`, at the feet and as far under them as its
/// parts reach), SHORE; in one deeper than DEEP, up to its edge.
fn keep_out(a: &world::Arena, feet: Vec3) -> Option<f32> {
    let deep = |p: Vec3| a.liquid_inside(p).is_some_and(|(_, surface, _)| surface - feet.y > DEEP);
    if liquids::burns_at(a, feet) || liquids::burns_at(a, feet - Vec3::Y * REACH) {
        return Some(SHORE);
    }
    deep(feet + Vec3::Y * DEEP * 0.5).then_some(0.0)
}

/// The tiles of ground to look through: those with collision over them; on the flat floor, whose ground goes
/// on without end, the ones round them and round the seeds too. The nearest a seed first when there are
/// more than MOST_TILES, then in order.
fn tiles_of(a: &world::Arena, seeds: &[Vec3]) -> Vec<(i32, i32)> {
    let mut tiles = a.squares(TILE_SIDE);
    if a.is_flat() && a.edge().is_none() {
        let seeded = seeds.iter().map(|s| ((s.x / TILE_SIDE).floor() as i32, (s.z / TILE_SIDE).floor() as i32));
        let of: Vec<(i32, i32)> = tiles.iter().copied().chain(seeded).collect();
        tiles.extend(of.iter().flat_map(|&(x, z)| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (x.saturating_add(i), z.saturating_add(j))))));
    }
    let mut tiles: Vec<(i32, i32)> = tiles.into_iter().collect();
    if tiles.len() > MOST_TILES {
        let far = |t: &(i32, i32)| {
            let middle = (Vec2::new(t.0 as f32, t.1 as f32) + 0.5) * TILE_SIDE;
            seeds.iter().map(|s| s.xz().distance_squared(middle)).fold(f32::MAX, f32::min)
        };
        tiles.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
        tiles.truncate(MOST_TILES);
        tiles.sort_unstable();
    }
    tiles
}

/// The walk graph of the map whose collision is `a`, without the objects `vehicles`, for whoever is at
/// `seeds` (`walk_field::make`): its points named by their blocks' places (`nav::made_point`), linked both
/// ways, with the field they came from. Or why there is none: something lies too far off.
pub(super) fn graph_of(a: &world::Arena, vehicles: &[u32], seeds: &[Vec3]) -> MadeGraph {
    let ground = Ground {
        faces: &|lo, hi| a.faces_near_except(lo, hi, world::Body::Character, vehicles),
        floor: &walked_on,
        keep_out: &|feet| keep_out(a, feet),
        walks: &|from, to| super::nav::made_link(a, from, to),
    };
    let Making { points, links, made, report } = walk_field::make(&ground, &tiles_of(a, seeds), seeds)?;
    let mut g = Graph::default();
    for p in &points {
        g.push(&super::nav::made_point(p));
    }
    for (node, to) in g.nodes.iter_mut().zip(links) {
        node.links = to;
    }
    g.made = Some(Arc::new(made));
    Ok((g, report))
}

/// How many of the places no floor was found at a making's line lists.
const TOLD_OFF: usize = 8;

/// BF_ROUTE_LOG's lines for a making.
fn log_report(g: &Graph, r: &Report, when: &str) {
    let links: usize = g.nodes.iter().map(|n| n.links.len()).sum();
    let (_, sizes) = g.strong();
    println!("made graph ({when}): {} points, {links} links, {} pieces of them{}", g.nodes.len(), sizes.len(),
             if sizes.is_empty() { String::new() } else { format!(" ({} points the largest)", sizes[0]) });
    println!("  the ground: {} tiles, {} floors, {} pieces; {} of {} seeds on it ({} on a top of their own: beside it), joined to {} pieces ({:.2} ha){}", r.tiles, r.floors,
             r.pieces, r.seeds.0, r.seeds.1, r.tops, r.reached, r.area / 1e4, if r.alone { " with the largest ground, which none is on" } else { "" });
    if !r.off.is_empty() {
        let places: Vec<String> = r.off.iter().take(TOLD_OFF).map(|p| format!("({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)).collect();
        println!("  seeds on no floor of it: {}{}", places.join(", "), if r.off.len() > TOLD_OFF { format!(" and {} more", r.off.len() - TOLD_OFF) } else { String::new() });
    }
    println!("  the links: {} straight ways of {}; {} asked of the exact test, {} refused; {} pairs apart, {} joined over {} points at their borders; {} pieces ({:.0} m2) cut off",
             r.ways.1, r.ways.0, r.tested, r.refused.len(), r.apart, r.joined, r.corners, r.cut_off.0, r.cut_off.1);
    let total: f32 = r.times.iter().map(|t| t.1).sum();
    println!("  took {total:.3} s: {}", r.times.iter().map(|(what, s)| format!("{what} {s:.3}")).collect::<Vec<_>>().join(", "));
    if routes::log_level() >= 2 {
        for (a, b, why) in &r.refused {
            println!("  refused: ({:.2}, {:.2}, {:.2}) to ({:.2}, {:.2}, {:.2}): {why}", a.x, a.y, a.z, b.x, b.y, b.z);
        }
    }
}

/// The places a survey's file, `text`, lists: each of its `bases` (`side`, `at`) and `points` (`point`, `stand` or else
/// `centre`), by a short name, on its floor. The files are the large maps' (todo/900-large-maps); a `home`
/// (`side`, `at`) and a `capture` (`name`, `at`) are read too.
fn places(text: &str) -> Result<Vec<(String, Vec3)>, String> {
    let top = json::parse(text).map_err(|e| format!("isn't JSON at line {}: {}", e.line, e.what))?;
    let at = |v: &json::Value| v.items().and_then(|c| Some(Vec3::new(c.first()?.as_f32()?, c.get(1)?.as_f32()?, c.get(2)?.as_f32()?)));
    let mut out = vec![];
    for (list, name) in [("bases", "side"), ("home", "side"), ("points", "point"), ("capture", "name")] {
        for v in top.get(list).and_then(|l| l.items()).unwrap_or(&[]) {
            let Some(place) = ["stand", "at", "centre"].iter().find_map(|k| v.get(k).and_then(at)) else { continue };
            let what = v.get(name).map_or(String::new(), |n| n.as_str().map_or_else(|| n.as_u32().map_or(String::new(), |n| n.to_string()), str::to_string));
            out.push((if name == "side" { format!("base {what}") } else { what }, place));
        }
    }
    Ok(out)
}

/// How far (m) over a survey's place its floor may be: the files give some of them the height of the ground
/// under a pad that was put on it since (Temple Bay's A and D, 0.67 m). Reloaded's own.
const PLACE_UNDER: f32 = 1.0;

/// BF_ROUTE_SURVEY's lines: each place's point on the graph, and for every two places the way between them
/// each way round, its length over its points and how many points the search looked at, or that there is
/// none.
fn survey(g: &Graph, file: &str) {
    let places = match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|text| places(&text)) {
        Ok(p) => p,
        Err(why) => return println!("route survey: {file}: {why}"),
    };
    let near: Vec<Option<u32>> = places.iter().map(|(_, at)| g.made.as_ref().and_then(|m| m.points_round(*at + Vec3::Y * PLACE_UNDER, 3.0).first().map(|p| p.0))).collect();
    let (piece, _) = g.strong();
    for ((name, at), p) in places.iter().zip(&near) {
        match p {
            Some(p) => println!("route survey: {name} ({:.1}, {:.1}, {:.1}): point h_{:08x}, in piece {} of the graph", at.x, at.y, at.z, g.nodes[*p as usize].name, piece[*p as usize]),
            None => println!("route survey: {name} ({:.1}, {:.1}, {:.1}): no point within 3 m", at.x, at.y, at.z),
        }
    }
    let (mut linked, mut all) = (0, 0);
    for i in 0..places.len() {
        for j in i + 1..places.len() {
            let way = |from: usize, to: usize| {
                let (p, q) = (near[from]?, near[to]?);
                let clock = std::time::Instant::now();
                let (route, found) = g.plan(g.nodes[p as usize].at, Some(p), Dest::Point(q), None, &|_, _, _| false).ok()?;
                Some(format!("{:.0} m, {} points ({} looked at, {:.1} ms)", g.route_length(&route.entries), route.entries.len(), found.popped, clock.elapsed().as_secs_f32() * 1e3))
            };
            let (there, back) = (way(i, j), way(j, i));
            all += 1;
            linked += (there.is_some() && back.is_some()) as usize;
            let told = |w: Option<String>| w.unwrap_or_else(|| "no way".into());
            println!("route survey: {} to {}: {}; back {}", places[i].0, places[j].0, told(there), told(back));
        }
    }
    println!("route survey: {linked} of {all} pairs of places linked both ways");
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::arena::{GroundGrid, PoolVolume};
    use bf_viewer::bf::character::LiquidType;

    /// A map made with CREATE LEVEL: ground from -32 to 32 m along x and z on a 1 m grid, as high as `height` says.
    fn map(height: impl Fn(f32, f32) -> f32) -> world::Arena {
        let grid = GroundGrid { origin: Vec2::splat(-32.0), spacing: 1.0, cells: 64 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| height((k % grid.side()) as f32 - 32.0, (k / grid.side()) as f32 - 32.0)).collect();
        world::Arena::ending_at_ground(grid, &heights, 0.0)
    }

    /// A wall 3 m high and 0.3 m thick from `a` to `b` (x, z), standing on the ground at 0: its four sides and its top.
    fn wall(a: Vec2, b: Vec2) -> Vec<([Vec3; 3], u8)> {
        let (along, side) = ((b - a).normalize() * 0.15, (b - a).normalize().perp() * 0.15);
        let c = [a - along - side, b + along - side, b + along + side, a - along + side];
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        let mut out: Vec<[Vec3; 3]> = (0..4).flat_map(|k| {
            let (p, q) = (c[k], c[(k + 1) % 4]);
            [[at(p, 0.0), at(q, 3.0), at(q, 0.0)], [at(p, 0.0), at(p, 3.0), at(q, 3.0)]]
        }).collect();
        out.extend([[at(c[0], 3.0), at(c[2], 3.0), at(c[1], 3.0)], [at(c[0], 3.0), at(c[3], 3.0), at(c[2], 3.0)]]);
        out.into_iter().map(|t| (t, 0)).collect()
    }

    /// A pool of `liquid`, `half` m either way of the middle, its surface at `top`, down through the ground.
    fn pool(half: f32, top: f32, liquid: LiquidType) -> PoolVolume {
        PoolVolume { outline: vec![Vec2::new(-half, -half), Vec2::new(half, -half), Vec2::new(half, half), Vec2::new(-half, half)], top, bottom: -3.0, liquid }
    }

    /// The way over `a`'s made graph from (x, z) `from` to `to`, on the ground at 0: its points' places on the ground
    /// (the route's, its own point first), each leg one the exact test takes. None with no way.
    fn way(a: &world::Arena, from: Vec2, to: Vec2) -> Option<Vec<Vec3>> {
        let at = |p: Vec2| Vec3::new(p.x, 0.0, p.y);
        let (g, _) = graph_of(a, &[], &[at(from)]).expect("a graph");
        let own = g.made.as_ref()?.point_at(at(from))?;
        let goal = g.nearest_valid(at(to) - Vec3::Y * GROUND).filter(|&p| g.nodes[p as usize].at.xz().distance(to) < 4.0)?;
        let found = g.search(bf_viewer::bf::nav::Start::Point(own), goal, None)?;
        let places: Vec<Vec3> = found.path.iter().map(|&p| g.nodes[p as usize].at - Vec3::Y * 0.45).collect();
        for w in places.windows(2) {
            assert_eq!(super::super::nav::made_link(a, w[0], w[1]), Ok(()), "from {} to {}", w[0], w[1]);
        }
        Some(places)
    }

    /// Every 0.1 m of a way's legs.
    fn along(way: &[Vec3]) -> impl Iterator<Item = Vec3> + '_ {
        way.windows(2).flat_map(|w| {
            let n = (w[0].distance(w[1]) / 0.1).ceil().max(1.0) as usize;
            (0..=n).map(move |k| w[0].lerp(w[1], k as f32 / n as f32))
        })
    }

    /// #720's first map: a ridge 30 m long, steeper than 65 degrees (4 m up over 1 m, 76), across the straight way: gone
    /// round, over neither the ridge nor a point on it. With the ridge under 45 degrees the way goes over it.
    #[test]
    fn a_ridge_is_walked_round() {
        let (from, to) = (Vec2::new(-10.0, 0.0), Vec2::new(10.0, 0.0));
        let steep = way(&map(|x, z| if x == 0.0 && z.abs() <= 15.0 { 4.0 } else { 0.0 }), from, to).expect("a way");
        assert!(along(&steep).all(|p| p.x.abs() > 1.0 || p.z.abs() > 15.0), "{steep:?}");
        let hill = way(&map(|x, z| if z.abs() <= 25.0 { (4.0 - x.abs()).max(0.0) * 0.8 } else { 0.0 }), from, to).expect("a way");
        assert!(hill.iter().any(|p| p.y > 1.0) && hill.iter().all(|p| p.z.abs() < 8.0), "over a hill of 39 degrees: {hill:?}");
    }

    /// The second: a hole 20 m across cut in the ground (#692), nothing under it: gone round.
    #[test]
    fn a_hole_is_walked_round() {
        let hole = |x: f32, z: f32| Vec2::new(x, z).length() < 10.0;
        let holes: Vec<bool> = (0..64 * 64).map(|k| hole((k % 64) as f32 - 31.5, (k / 64) as f32 - 31.5)).collect();
        let round = way(&map(|_, _| 0.0).with_holes(&holes), Vec2::new(-15.0, 0.0), Vec2::new(15.0, 0.0)).expect("a way");
        assert!(along(&round).all(|p| p.xz().length() > 9.0), "{round:?}");
    }

    /// The third: a building of four walls, 10 m a side, with a doorway 1.4 m wide in the far one: into it by the doorway,
    /// from one side of it to the other round it, and with the doorway walled up no way in.
    #[test]
    fn a_building_is_entered_by_its_doorway() {
        let (nw, ne, se, sw) = (Vec2::new(-5.0, -5.0), Vec2::new(5.0, -5.0), Vec2::new(5.0, 5.0), Vec2::new(-5.0, 5.0));
        let building = |shut: bool| {
            let mut walls = vec![wall(nw, ne), wall(ne, se), wall(sw, nw), wall(se, Vec2::new(0.85, 5.0)), wall(Vec2::new(-0.85, 5.0), sw)];
            if shut {
                walls.push(wall(Vec2::new(-0.85, 5.0), Vec2::new(0.85, 5.0)));
            }
            walls.iter().fold(map(|_, _| 0.0), |a, w| a.with_piece(w, Mat4::IDENTITY).0)
        };
        let inside = |p: Vec3| p.x.abs() < 5.0 && p.z.abs() < 5.0;
        let a = building(false);
        let entry = way(&a, Vec2::new(0.0, -12.0), Vec2::ZERO).expect("a way in");
        let door = along(&entry).find(|&p| inside(p)).expect("it goes in");
        assert!(door.z > 4.5 && door.x.abs() < 0.7, "in at {door}, not by the doorway");
        let past = way(&a, Vec2::new(-12.0, 0.0), Vec2::new(12.0, 0.0)).expect("a way past");
        assert!(!along(&past).any(inside), "round it: {past:?}");
        assert!(way(&building(true), Vec2::new(0.0, -12.0), Vec2::ZERO).is_none(), "no way through a wall");
    }

    /// The fourth: a pool 12 m across. Lava is gone round however shallow; water of 0.6 m walked through and water of 1.5 m
    /// gone round (DEEP).
    #[test]
    fn lava_and_deep_water_are_walked_round() {
        let lava = LiquidType { kind: 2, damage: [50.0, 50.0, 30.0], ..Default::default() };
        let water = LiquidType { kind: 1, ..Default::default() };
        let over = |top: f32, liquid: LiquidType| {
            way(&map(|_, _| 0.0).with_pools(&[pool(6.0, top, liquid)]), Vec2::new(-12.0, 0.0), Vec2::new(12.0, 0.0)).expect("a way")
        };
        let inside = |p: Vec3| p.x.abs() < 6.0 && p.z.abs() < 6.0;
        assert!(!along(&over(0.1, lava)).any(inside), "lava");
        assert!(along(&over(0.6, water)).any(inside), "shallow water");
        assert!(!along(&over(1.5, water)).any(inside), "deep water");
    }

    /// The floors the graph goes over (`walked_on`): up to 45 degrees; no blocker's; no slide surface that takes a
    /// character down it.
    #[test]
    fn steep_floors_blockers_and_slides_are_left_out() {
        let face = |deg: f32| {
            let r = deg.to_radians();
            world::Face { v: [Vec3::ZERO; 3], n: Vec3::new(r.sin(), r.cos(), 0.0), two_sided: false, blocker: false, material: 0, slides: false }
        };
        assert!(walked_on(&face(0.0)) && walked_on(&face(44.5)) && !walked_on(&face(45.5)) && !walked_on(&face(180.0)));
        assert!(!walked_on(&world::Face { blocker: true, ..face(0.0) }));
        assert!(!walked_on(&world::Face { slides: true, ..face(30.0) }) && walked_on(&world::Face { slides: true, ..face(5.0) }));
    }

    /// The ground looked through: a map's own tiles where it ends at its ground's edge, those its edge lies on with them; on
    /// the flat floor, which goes on without end, those round what's on it and round the seeds.
    #[test]
    fn the_tiles_looked_through_are_the_map_s() {
        let seed = [Vec3::new(100.0, 0.0, 5.0)];
        let round = |x: i32, z: i32| (x - 1..=x + 1).flat_map(|x| (z - 1..=z + 1).map(move |z| (x, z))).collect::<Vec<_>>();
        assert_eq!(tiles_of(&map(|_, _| 0.0), &seed), round(0, 0));
        assert_eq!(tiles_of(&world::Arena::flat(0.0), &seed), round(3, 0));
    }

    /// One who is lost as far off as a number goes on the flat floor leaves the map without a graph, and says so (`walk_field::make`).
    #[test]
    fn one_lost_far_off_leaves_no_graph() {
        let a = world::Arena::flat(0.0);
        for x in [300_000.0, -1e30, f32::MAX] {
            assert!(graph_of(&a, &[], &[Vec3::ZERO, Vec3::new(x, 0.0, 0.0)]).is_err_and(|why| why.ends_with("more than 16 km from its middle")), "{x}");
        }
        assert!(graph_of(&a, &[], &[Vec3::ZERO]).is_ok());
    }

    /// With a piece 300 km off there is no graph; once the editor has taken the piece out again there is the one there was before
    /// it (`Arena::squares`: its triangles stay in the arena's index).
    #[test]
    fn the_graph_is_back_once_a_far_piece_is_gone() {
        let a = map(|_, _| 0.0);
        let points = |a: &world::Arena| graph_of(a, &[], &[Vec3::ZERO]).map(|(g, _)| g.nodes.iter().map(|n| (n.name, n.at)).collect::<Vec<_>>());
        let before = points(&a);
        assert!(before.as_ref().is_ok_and(|p| p.len() > 200));
        let (a, piece) = a.with_piece(&wall(Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0)), Mat4::from_translation(Vec3::X * 3e5));
        assert!(points(&a).is_err_and(|why| why.ends_with("more than 16 km from its middle")));
        assert!(a.take_out(piece));
        assert_eq!(points(&a), before);
    }

    /// The places in a survey's file: the bases and the points, `stand` before `centre`, and a file's `home` and
    /// `capture`; what it can't read is said, not skipped over.
    #[test]
    fn a_survey_reads_the_places_of_a_file() {
        let read = places(r#"{"bases": [{"side": 1, "at": [1, 2, 3]}], "points": [{"point": "A", "centre": [9, 9, 9], "stand": [4, 5.5, 6]}, {"point": "B"}]}"#);
        assert_eq!(read, Ok(vec![("base 1".to_string(), Vec3::new(1.0, 2.0, 3.0)), ("A".to_string(), Vec3::new(4.0, 5.5, 6.0))]));
        let read = places(r#"{"home": [{"side": "red", "at": [0, 1, 0]}], "capture": [{"name": "mast", "at": [7, 8, 9]}]}"#);
        assert_eq!(read, Ok(vec![("base red".to_string(), Vec3::Y), ("mast".to_string(), Vec3::new(7.0, 8.0, 9.0))]));
        assert!(places("{").is_err());
    }

    /// A turn its pace can't make is walked (#720, play_routes.rs `walk_turn`): one that dashes along a wall and turns 59 degrees
    /// for a place through a doorway 1.6 m wide, 1.2 m before it, whose dash would take it past; not where the doorway is
    /// 6 m wide, nor on open ground, nor at a walk already.
    #[test]
    fn a_turn_wider_than_the_ground_is_walked() {
        use bf_viewer::bf::nav::{Entry, Route, Walker};
        let door = |half: f32| [(-16.0, -half - 0.15), (half + 0.15, 16.0)].iter().flat_map(|&(a, b)| wall(Vec2::new(a, -2.0), Vec2::new(b, -2.0))).collect::<Vec<_>>();
        let level = |walls: &[([Vec3; 3], u8)], speed: f32, level: i32| {
            let a = map(|_, _| 0.0).with_piece(walls, Mat4::IDENTITY).0;
            let (from, to) = (Vec3::new(-1.2, 0.0, 0.0), Vec3::new(1.2, 0.0, -4.0));
            let (mut g, _) = graph_of(&a, &[], &[from, to]).expect("a graph");
            let route = Route { entries: vec![Entry { at: to - Vec3::Y * GROUND, point: None }], ..Default::default() };
            let mut m = Player::new(2);
            (m.position, m.last_velocity) = (from - Vec3::Y * GROUND, Vec3::X * speed);
            m.router.walker = Some(Walker::start(&mut g, &route, false, None));
            (m.router.cap, m.router.avoid.moved_was, m.router.avoid.dir_was) = (level, Vec2::X, Vec2::X);
            routes::walk_turn(&mut m, &g);
            m.router.cap
        };
        assert_eq!(level(&door(0.8), 8.5, 4), 2, "past the doorway at a dash");
        assert_eq!(level(&door(3.0), 8.5, 4), 4, "through a wide one");
        assert_eq!(level(&[], 8.5, 4), 4, "on open ground");
        assert_eq!(level(&door(0.8), 1.9, 2), 2, "at a walk");
    }

    /// What the feelers meet on a made map (#720, play_avoid.rs `meets`): a wall and a vehicle and a ramp, at whose foot the ray
    /// comes in under the slope. With the way open over the ground the wall, which has none under it, isn't met; the
    /// vehicle, which the graph leaves out, is. A ramp's face is ground there, and an object on a level.
    #[test]
    fn the_feelers_leave_the_walls_to_the_route() {
        use avoid::Met;
        let ramp = [([Vec3::new(-4.0, 0.0, 8.0), Vec3::new(4.0, 4.0, 12.0), Vec3::new(4.0, 0.0, 8.0)], 0), ([Vec3::new(-4.0, 0.0, 8.0), Vec3::new(-4.0, 4.0, 12.0), Vec3::new(4.0, 4.0, 12.0)], 0)];
        let (a, _) = map(|_, _| 0.0).with_piece(&wall(Vec2::new(-4.0, -4.0), Vec2::new(4.0, -4.0)), Mat4::IDENTITY);
        let (a, vehicle) = a.with_piece(&wall(Vec2::new(4.0, -4.0), Vec2::new(4.0, 4.0)), Mat4::IDENTITY);
        let (a, _) = a.with_piece(&ramp.map(|(v, m): ([Vec3; 3], u8)| (v.map(|p| p * Vec3::new(1.0, 0.7, 1.0)), m)), Mat4::IDENTITY);
        let (g, _) = graph_of(&a, &[vehicle], &[Vec3::ZERO]).expect("a graph");
        let meets = |a: &world::Arena, made: bool, d: Vec3| avoid::meets(a, g.made.as_deref().filter(|_| made), Vec3::Y * 0.8, d, 20.0).map(|h| h.met);
        assert_eq!([Vec3::NEG_Z, Vec3::X].map(|d| meets(&a, true, d)), [None, Some(Met::Object)]);
        assert_eq!([Vec3::NEG_Z, Vec3::X].map(|d| meets(&a, false, d)), [Some(Met::Object); 2]);
        assert_eq!([true, false].map(|made| meets(&a, made, Vec3::Z)), [None, Some(Met::Terrain)]);
        assert_eq!(meets(&a.as_level(), false, Vec3::Z), Some(Met::Object));
    }

    /// The steering keeps to a made map's ground (#720, play_avoid.rs `keeps_ground`, `ground_shown`): from the top of a bank
    /// of 63 degrees no steer over its edge is taken, one along it or up the slope of 40 degrees behind it is; from a step down
    /// the bank only the one back up. There the feelers go by the ground, as where the way is open over it, and not across
    /// the bank. On a level they steer as they like, and so does one with no point of its own on the ground.
    #[test]
    fn the_steering_keeps_to_the_ground() {
        let a = map(|x, _| if x > 4.0 { -2.0 * (x - 4.0).min(4.0) } else { (-x).clamp(0.0, 8.0) * 0.84 });
        let (g, _) = graph_of(&a, &[], &[Vec3::new(2.0, 0.0, 0.0)]).expect("a graph");
        let at = |made: bool, x: f32, y: f32| {
            let mut m = Player::new(2);
            m.router.made = g.made.clone().filter(|_| made);
            m.router.own.point = Some(0);
            m.position = Vec3::new(x, y, 0.0) - Vec3::Y * GROUND;
            m
        };
        let taken = |m: Player| [Vec2::X, Vec2::Y, Vec2::NEG_X].map(|d| avoid::keeps_ground(&m, d * 0.7));
        assert_eq!(taken(at(true, 3.2, 0.0)), [false, true, true], "at the edge");
        assert_eq!(taken(at(true, -3.0, 2.5)), [true; 3], "on the slope");
        assert_eq!(taken(at(true, 4.4, -0.8)), [false, false, true], "a step down the bank");
        assert_eq!(taken(at(false, 3.2, 0.0)), [true; 3], "on a level");
        let shown = |m: Player, x: f32, y: f32| avoid::ground_shown(&m, Vec3::new(x, y, 0.0)).is_some();
        assert!(shown(at(true, 3.2, 0.0), -2.0, 1.7) && shown(at(true, 4.4, -0.8), -2.0, 1.7));
        assert!(!shown(at(true, 3.2, 0.0), 10.0, -8.0) && !shown(at(false, 3.2, 0.0), -2.0, 1.7));
        let lost = |x: f32, y: f32| {
            let mut m = at(true, x, y);
            m.router.own.point = None;
            m
        };
        assert!(taken(lost(4.4, -0.8)) == [true; 3] && !shown(lost(4.4, -0.8), -2.0, 1.7));
    }

    /// A dash down a ramp of 44 degrees in a frame of 15 a second, 0.57 m, ends more than a step under the feet: they are brought
    /// down along it (#720, play.rs `bot_descend`). Off a wall 3 m high they are left as they are, for the fall; on level ground too.
    #[test]
    fn a_ramp_is_no_ledge_in_a_slow_frame() {
        let a = map(|x, _| -x.clamp(0.0, 8.0) * 0.96).with_piece(&wall(Vec2::new(-5.0, -4.0), Vec2::new(-5.0, 4.0)), Mat4::IDENTITY).0;
        let feet = |x: f32, y: f32| {
            let mut m = Player::new(2);
            (m.prev_xz, m.position) = (Vec2::new(x, 0.0), Vec3::new(x + 0.57, y - GROUND, 0.0));
            bot_descend(&a, &m, y)
        };
        assert!((feet(2.0, -1.92) - -2.57 * 0.96).abs() < 0.01, "down the ramp: {}", feet(2.0, -1.92));
        assert_eq!([feet(-5.0, 3.0), feet(-3.0, 0.0)], [3.0, 0.0]);
    }
}
