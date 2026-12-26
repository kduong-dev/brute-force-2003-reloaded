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
//!    the flat test floor with nothing on it.
//!  - **From what** (`graph_of`): the collision a character meets (`Arena::faces_near_except`): the
//!    ground, the placed pieces, shut doors, blockers; not the hummers, which drive off
//!    (`vehicle_objects`). Floors up to 45 degrees (`walked_on`); not into a liquid that burns or one deeper
//!    than DEEP (`keep_out`).
//!  - **From where** (`seeds`): every character in the world, and the pickups, turrets and vehicles
//!    placed on the map: the ground joined to them gets points.
//!
//! What walks the graph is play_routes.rs, with the tests of the ground a deathmatch bot's walk takes
//! (`routes::bot`), as the points of a made map no more see a hole or a liquid than an arena's do.
//!
//! Test hooks:
//!  * BF_ROUTE_LOG=1 (play_nav.rs): what each making found, how big the graph is and how long each step
//!    took; =2 each link the exact test refused and why.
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
/// The most tiles of ground looked through (32 m squares: 4 km^2), the nearest a seed first: the largest
/// ground CREATE LEVEL makes is 1,024 of them. A bound on the time a piece lost far away can cost.
/// Reloaded's own.
const MOST_TILES: usize = 4096;

/// The made graph's schedule: after the map files' (`MapsUpdate`, where a load ends), outside `Update` (a
/// system added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct MadeNavUpdate;

/// The making of the map's graph: the map files loaded that it has seen (`MapFiles::loads`), and one under
/// way on its thread, with the map (the session's count) it is for.
#[derive(Resource, Default)]
struct MadeNav {
    loads: usize,
    making: Option<(usize, Mutex<Receiver<(Graph, Report)>>)>,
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
                let (graph, report) = graph_of(&arena, &vehicles, &seeds);
                put_in(graph, &report, "its last piece is in", &mut nav, &mut test, &mut player, &mut squad);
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
    if let Some((graph, report)) = done {
        making.making = None;
        put_in(graph, &report, "its last piece is in", &mut nav, &mut test, &mut player, &mut squad);
    }
}

/// Play started from the map editor (after `editor::to_play`, which puts the squad on the map): the graph made
/// anew before the first frame of it, from the map as it was changed.
fn at_play(mut making: ResMut<MadeNav>, map: Map, mut nav: ResMut<Nav>, mut test: ResMut<RouteTest>, mut player: ResMut<Player>,
           mut squad: ResMut<Squad>) {
    let Some(arena) = map.arena() else { return };
    making.making = None;
    let (graph, report) = graph_of(&arena, &map.vehicle_objects(), &map.seeds(&player, &squad));
    put_in(graph, &report, "play starts", &mut nav, &mut test, &mut player, &mut squad);
}

/// A made graph put in as the map's: the characters' routes on the one before dropped (`routes::new_graph`:
/// their points are numbers in it), the test walk's too, which walks a made graph as the bots do; and
/// the log and the survey.
fn put_in(graph: Graph, report: &Report, when: &str, nav: &mut Nav, test: &mut RouteTest, player: &mut Player, squad: &mut Squad) {
    for u in std::iter::once(player).chain(squad.0.iter_mut()) {
        routes::new_graph(u, nav.graph.as_mut());
    }
    test.new_graph();
    if nav.log {
        log_report(&graph, report, when);
    }
    if let Ok(file) = std::env::var("BF_ROUTE_SURVEY") {
        survey(&graph, &file);
    }
    nav.graph = Some(graph);
}

/// Whether the graph goes over a face: a floor up to WALKED steep, no blocker's (a character stands on one
/// only where it fell on it), and none that takes whoever walks on it down it (play_nav.rs `slides_down`).
fn walked_on(f: &world::Face) -> bool {
    f.n.y >= WALKED && !f.blocker && !(f.slides && super::nav::slides_down(f.n))
}

/// Whether a character with its feet at `feet` is where no route goes: in a liquid that burns it
/// (play_liquids.rs `burns_at`, at the feet and as far under them as its parts reach), or in one deeper
/// than DEEP.
fn keep_out(a: &world::Arena, feet: Vec3) -> bool {
    let deep = |p: Vec3| a.liquid_inside(p).is_some_and(|(_, surface, _)| surface - feet.y > DEEP);
    liquids::burns_at(a, feet) || liquids::burns_at(a, feet - Vec3::Y * REACH) || deep(feet + Vec3::Y * DEEP * 0.5)
}

/// The tiles of ground to look through: those with collision over them; on the flat floor, whose ground goes
/// on without end, the ones round them and round the seeds too. The nearest a seed first when there are
/// more than MOST_TILES, then in order.
fn tiles_of(a: &world::Arena, seeds: &[Vec3]) -> Vec<(i32, i32)> {
    let mut tiles = a.squares(TILE_SIDE);
    if a.is_flat() && a.edge().is_none() {
        let seeded = seeds.iter().map(|s| ((s.x / TILE_SIDE).floor() as i32, (s.z / TILE_SIDE).floor() as i32));
        let of: Vec<(i32, i32)> = tiles.iter().copied().chain(seeded).collect();
        tiles.extend(of.iter().flat_map(|&(x, z)| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (x + i, z + j)))));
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
/// ways, with the field they came from.
fn graph_of(a: &world::Arena, vehicles: &[u32], seeds: &[Vec3]) -> (Graph, Report) {
    let ground = Ground {
        faces: &|lo, hi| a.faces_near_except(lo, hi, world::Body::Character, vehicles),
        floor: &walked_on,
        keep_out: &|feet| keep_out(a, feet),
        walks: &|from, to| super::nav::made_link(a, from, to),
    };
    let Making { points, links, made, report } = walk_field::make(&ground, &tiles_of(a, seeds), seeds);
    let mut g = Graph::default();
    for p in &points {
        g.push(&super::nav::made_point(p));
    }
    for (node, to) in g.nodes.iter_mut().zip(links) {
        node.links = to;
    }
    g.made = Some(Arc::new(made));
    (g, report)
}

/// BF_ROUTE_LOG's lines for a making.
fn log_report(g: &Graph, r: &Report, when: &str) {
    let links: usize = g.nodes.iter().map(|n| n.links.len()).sum();
    let (_, sizes) = g.strong();
    println!("made graph ({when}): {} points, {links} links, {} pieces of them{}", g.nodes.len(), sizes.len(),
             if sizes.is_empty() { String::new() } else { format!(" ({} points the largest)", sizes[0]) });
    println!("  the ground: {} tiles, {} floors, {} pieces; {} of {} seeds on it, joined to {} pieces ({:.2} ha)", r.tiles, r.floors, r.pieces, r.seeds.0, r.seeds.1,
             r.reached, r.area / 1e4);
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

/// The places a survey's file lists: each of its `bases` (`side`, `at`) and `points` (`point`, `stand` or else
/// `centre`), by a short name, on its floor. The files are the large maps' (todo/900-large-maps); a `home`
/// (`side`, `at`) and a `capture` (`name`, `at`) are read too.
fn places(file: &str) -> Result<Vec<(String, Vec3)>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let top = json::parse(&text).map_err(|e| format!("{file} isn't JSON at line {}: {}", e.line, e.what))?;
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
    let places = match places(file) {
        Ok(p) => p,
        Err(why) => return println!("route survey: {why}"),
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
