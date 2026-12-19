//! The AI's navigation on the map's level (#334, the first slice of #242;
//! viewer/docs/nav/README.md): the world-point graph (bf/nav.rs) made as the map starts, the
//! waypoint triggers' set-valid applied to it as they act (play_triggers.rs hands their OPERATEs
//! on, `WaypointSet`), and the test hooks. The AI squad's follow and Move To walk routes over it
//! since #335 (play_routes.rs); the enemies' goals (#336) and the script walks (#337) are the next
//! slices; the Move To cursor's filter reads the graph's valid bit (`Nav::valid`).
//!
//! On a deathmatch arena (mp1-mp8) the graph is patched as the map starts (#850, Reloaded's own:
//! `patch_arena`, `Graph::patch`): the game's AI never walks those points, there being none in a
//! deathmatch, and the data leaves start points and pieces off the big component (no start point
//! linked on mp2, mp3 and mp7, mp7 in 24 pieces); the patch links them in where `walkable` finds a
//! character can walk the link on the level's collision. mp4 has no walk graph to link into (#851).
//!
//! Test hooks:
//!  * BF_ROUTE_LOG=1: the graph at the map's start (its points, links, one-way links), on a
//!    deathmatch arena the patch (the components before and after, each link added, each point
//!    left off and why, the start points in the big component; =2 every link it refused too, =3
//!    also its test on the data's own links, each refused and a count by why), each
//!    waypoint trigger's change to a point, and for the BF_TEST_ROUTE walk each plan (from where,
//!    the character's own point, the destination, the route's points and their names, the
//!    entry dropped, the search's cost), the own point's changes, and each step of the walk that
//!    does something (a point reached, a corner held, a point skipped, the end).
//!  * BF_TEST_ROUTE=<x>,<z>[,<s>] or <h_xxxxxxxx>[,<s>]: the controlled character walks a route
//!    (radius 2 m, as the AI's callers pass) to the valid world point nearest (x, the floor
//!    there, z), or to the point of that name, from time s (default BF_TEST_GO_AT's, 1 s); with
//!    BF_TEST_GOTO's start standing still (its goal the start: the autopilot leaves the stick to
//!    the walk). It runs at the stick's full tilt (BF_TEST_WALK, BF_TEST_SPRINT as for
//!    BF_TEST_GOTO), walking while the corner rule holds it (the hook's choice, see
//!    `test_route`), straight at each steering target (the AI's avoidance, FUN_000255d0, isn't
//!    this slice's), and stops at the route's end. The camera faces the way it goes, or keeps
//!    BF_CAMERA_YAW's heading when that's set (with BF_CAMERA_PITCH / BF_CAMERA_DISTANCE a view
//!    from above). The level's prisms aren't read (FUN_0004cb60's records), so no radius is held
//!    to 1 m indoors.

use bf_viewer::bf::hash::h;
use bf_viewer::bf::nav::{self, Dest, Graph, NoRoute, OwnChange, OwnPoint, Route, Walker};

use super::*;

/// The graph's plugin: made as a map starts (after the level is placed), the waypoint triggers'
/// changes after their frame, the BF_TEST_ROUTE walk between the input and the character's step.
pub fn plugin(app: &mut App) {
    app.init_resource::<Nav>()
        .init_resource::<RouteTest>()
        .add_systems(OnEnter(AppState::Playing), start.after(setup))
        .add_systems(Update, (waypoints.after(triggers::run), test_route.after(waypoints).after(read_input).before(update_player))
            .run_if(in_state(AppState::Playing)));
}

/// The map's world-point graph (bf/nav.rs `Graph`), None off a level.
#[derive(Resource, Default)]
pub struct Nav {
    pub graph: Option<Graph>,
    /// BF_ROUTE_LOG is set
    pub log: bool,
}

impl Nav {
    /// Whether `Level::points`' point `i` has +0x28 bit 2 (`nav::VALID`): every point at the
    /// start (FUN_00059b60), then as the waypoint triggers set it. True without a graph.
    pub fn valid(&self, i: usize) -> bool {
        self.graph.as_ref().is_none_or(|g| g.valid(i as u32))
    }
}

/// A waypoint trigger's OPERATE (its handler 0x202c50 -> FUN_00202ba0), from play_triggers.rs:
/// the trigger (its name), its `world-point` (+0x44, by name), `set-valid` (+0x48) and
/// h_06d92de9 (+0x4c), -1 each for "leave it", and the time (s).
#[derive(Clone, Copy, Debug)]
pub struct WaypointSet {
    pub trigger: u32,
    pub point: u32,
    pub valid: i64,
    pub claim: i64,
    pub at: f32,
}

/// The world's ray as the route code asks it (`nav::Clear`, FUN_0004ce30): the arena's ray
/// (the terrain, the placed objects' collision, the blockers and hinters: its filter's +0x10c, 8,
/// leaves out PID 3 alone; liquids, open doors and characters aren't in it) from `a` to `b`,
/// none when they're more than `max` apart. BF_ROUTE_NO_HINTERS=1 (a diagnostic, #335, not the
/// game) leaves the hinters out, to see the routes without the hinter bands (nav/test-hooks.md,
/// e13; since #344 the members keep off them by their avoidance, play_avoid.rs, as the game's do):
/// the game's rays meet the hinters for everyone (FUN_000df0a0 tests every PID kind whose bit is
/// clear in the filter's +0x10c, 8: todo/344-ai-avoidance leads §7), so the routes it shows
/// aren't the game's.
pub fn clear(arena: Option<&world::Arena>, a: Vec3, b: Vec3, max: f32) -> bool {
    let d = b - a;
    let len = d.length();
    if len > max {
        return false;
    }
    if len < 1e-4 {
        return true;
    }
    // (BF_ROUTE_NO_HINTERS=1: the hinters left out, the diagnostic above)
    if no_hinters() {
        return arena.is_none_or(|w| w.ray_past_hinters(a, d / len, len).is_none());
    }
    arena.is_none_or(|w| w.ray(a, d / len, len).is_none())
}

/// BF_ROUTE_NO_HINTERS=1 (`clear`: a diagnostic against the game), read once.
fn no_hinters() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_ROUTE_NO_HINTERS").is_ok_and(|v| v != "0"))
}

/// A map starts: its graph from the level's points (`Level::points`), every point valid, and on
/// a deathmatch arena the patch's links (#850, `patch_arena`); the waypoint triggers' first
/// updates (FIRST_UPDATE, the level's start) set theirs in the first frame.
fn start(mut nav: ResMut<Nav>, map: Res<MapLevel>, mut test: ResMut<RouteTest>, current: Option<Res<CurrentMap>>, game: Option<Res<GameData>>,
         doors: Option<Res<Doors>>) {
    let log = std::env::var("BF_ROUTE_LOG").is_ok();
    let mut graph = map.0.as_ref().map(|l| Graph::new(&l.points));
    if log {
        if let Some(g) = &graph {
            log_graph(g, "route graph");
        }
    }
    // (a deathmatch arena by the game's level list, mp1-mp8: play_testworld.rs `arena`; the squad
    // deathmatch maps, the missions and Reloaded's own maps keep the data's graph)
    let arena = matches!((&current, &game), (Some(m), Some(d)) if testworld::arena(&d.0, &m.0));
    let objects: &[bf_viewer::bf::level::Placement] = map.0.as_ref().map_or(&[], |l| &l.objects);
    if let (true, Some(g)) = (arena, graph.as_mut()) {
        patch_arena(g, objects, doors.as_deref(), log);
    }
    *nav = Nav { graph, log };
    *test = RouteTest::default();
}

/// BF_ROUTE_LOG's line for a graph: its points, links, one-way links and no-skip points.
fn log_graph(g: &Graph, what: &str) {
    let links: usize = g.nodes.iter().map(|n| n.links.len()).sum();
    let one_way = g.nodes.iter().enumerate().map(|(i, n)| n.links.iter().filter(|&&k| !g.nodes[k as usize].links.contains(&(i as u32))).count()).sum::<usize>();
    let no_skip = g.nodes.iter().filter(|n| n.state & nav::NO_SKIP != 0).count();
    println!("{what}: {} points, {links} links ({one_way} one way), {no_skip} with h_ed6a7490 (no look-ahead skip)", g.nodes.len());
}

/// The patch's corridor (#850): its rays this high (m) over the floor, a little over a step
/// (STEP_UP, 0.5 m), so the riser of a step the walk may take isn't met as a wall; the data's world
/// points stand 0.4-0.5 m over theirs (nav/route.md), and the game's corridor rays go from point
/// to point. Reloaded's own.
const PATCH_LIFT: f32 = 0.6;
/// ...and one more ray along its middle this high (m) over the floors, under a character's head
/// (BODY_HEIGHT, 1.9 m): a rail or a beam a body can't pass under. Reloaded's own.
const PATCH_HEAD: f32 = 1.5;
/// A world point stands no more than this (m) over the floor under it to be linked: the data's
/// stand 0.4-0.5 m over theirs, up to 1.3 m on a slope (nav/route.md); one higher is in the air, no
/// place to walk to (mp8's grids at 19.4 m over its two pits, 3-9 m deep). A start point is taken
/// at its floor however high it stands, as the character that starts there lands on it (the mp
/// maps' stand 0.6-1.3 m over theirs; mp2's start_point6 2.2 m). Reloaded's own.
const PATCH_END_OVER: f32 = 2.0;

/// The patch's test of a link (#850, Reloaded's own: the game makes no links but its temporaries'):
/// whether a character can walk from point `from` to point `to` and back on the level's own
/// collision, or why not:
///  - a floor under each end (`Arena::floor_at` for the AI, from STEP_UP over the point), a world
///    point no more than PATCH_END_OVER over it;
///  - a floor every LEDGE_PROBE[0] (0.4 m) along the way, found from STEP_UP over the line
///    between the ends' floors: `floor_at` takes nothing steeper than 65 degrees (the game's
///    ground, cos 65 at 0x30c440), so that is the walkable slope; each within STEP_UP (0.5 m) of the
///    one before, no climb a character can't step and no drop (a drop one way is a climb back);
///  - none of those floors, nor the ones halfway between them, a slide surface steep enough to take
///    a character down it (`slides_down`): mp7's 19.4 m link up to its east raised floor
///    crossed a 61-degree lip of one at its foot, and the walk slid back off it for good;
///  - the corridor clear (`clear`: FUN_0004ce30's query, the terrain, the placed objects, the
///    blockers and the hinters) PATCH_LIFT over those floors, along the middle and a body's radius
///    either side (FUN_000410a0's two rays, at BODY_RADIUS as play_vehicle_boarding.rs's `leg_open`
///    asks them; the walk's own tests take 0.8 m and hold at a corner where that's blocked), and
///    along the middle at PATCH_HEAD: straight from end to end, and where that meets the terrain,
///    floor to floor along the way, so a hump of the ground isn't a wall;
///  - the AI's drop probe (play.rs `ledge_ahead`, FUN_00115b00's numbers) quiet at each of those
///    floors, both ways, wherever its three probes fall on the link;
///  - no step into a liquid that burns (play_liquids.rs `steps_into_burning`, the AI's), both ways;
///  - at an end with its own radius over 0.7 (most of the mp maps' start points: 0.75 or 1), the
///    walk's corner corridor on to the other end clear (`nav::held_for_good`), or a route through it
///    would be held there for good.
///
/// `objects` (the level's) name what a ray meets, for the log.
fn walkable(a: &world::Arena, objects: &[bf_viewer::bf::level::Placement], from: &nav::Node, to: &nav::Node) -> Result<(), String> {
    let floor = |x: f32, z: f32, top: f32| a.floor_at(x, z, top, world::Mover::Ai).map(|f| f.0);
    let (Some(fa), Some(fb)) = (floor(from.at.x, from.at.z, from.at.y + STEP_UP), floor(to.at.x, to.at.z, to.at.y + STEP_UP)) else {
        return Err("no floor under an end".into());
    };
    let over = |n: &nav::Node, f: f32| n.kind != nav::kind::START && n.at.y - f > PATCH_END_OVER;
    if over(from, fa) || over(to, fb) {
        return Err(format!("an end in the air ({:.1} and {:.1} m over their floors)", from.at.y - fa, to.at.y - fb));
    }
    // (the floors along the way, each within a step of the last; and no slide surface on the way,
    // looked for halfway between them too, as a lip of one can be short)
    let (start, across) = (from.at.xz(), to.at.xz() - from.at.xz());
    let n = (across.length() / LEDGE_PROBE[0]).ceil().max(1.0) as usize;
    let mut floors: Vec<(Vec2, f32)> = Vec::with_capacity(n + 1);
    for k in 0..=2 * n {
        let t = k as f32 / (2 * n) as f32;
        let at = start + across * t;
        let found = a.floor_at(at.x, at.y, fa + (fb - fa) * t + STEP_UP, world::Mover::Ai);
        if let Some((_, normal, _)) = found.filter(|f| world::Arena::slides(f.2) && slides_down(f.1)) {
            return Err(format!("a slide surface of {:.0} degrees on the way, at ({:.1}, {:.1})", normal.y.clamp(-1.0, 1.0).acos().to_degrees(), at.x, at.y));
        }
        if k % 2 == 1 {
            continue;
        }
        let Some((f, _, _)) = found else {
            return Err(format!("no floor on the way, at ({:.1}, {:.1})", at.x, at.y));
        };
        if let Some(&(_, last)) = floors.last().filter(|&&(_, last)| (f - last).abs() > STEP_UP) {
            return Err(format!("a {} of {:.1} m on the way, at ({:.1}, {:.1})", if f > last { "step" } else { "drop" }, (f - last).abs(), at.x, at.y));
        }
        floors.push((at, f));
    }
    // (the corridor: straight, then floor to floor where that meets the terrain)
    let side = Vec2::new(across.y, -across.x).normalize_or_zero() * BODY_RADIUS;
    let (off, up) = (Vec3::new(side.x, 0.0, side.y), Vec3::Y * (PATCH_HEAD - PATCH_LIFT));
    let blocked = |p: Vec3, q: Vec3| {
        [("its middle", p, q), ("its left side", p + off, q + off), ("its right side", p - off, q - off), ("its middle at head height", p + up, q + up)].into_iter()
            .find(|&(_, p, q)| !clear(Some(a), p, q, p.distance(q) + 0.1))
            .map(|(what, p, q)| (what, a.ray_kind(p, (q - p).normalize_or_zero(), p.distance(q))))
    };
    let lifted = |&(at, f): &(Vec2, f32)| Vec3::new(at.x, f + PATCH_LIFT, at.y);
    if let Some((what, hit)) = blocked(lifted(&floors[0]), lifted(&floors[n])) {
        if !matches!(hit, Some((_, world::BodyKind::Terrain))) {
            return Err(format!("the corridor is blocked: {what} meets {}", met(objects, hit)));
        }
        if let Some(((what, hit), at)) = floors.windows(2).find_map(|w| blocked(lifted(&w[0]), lifted(&w[1])).map(|b| (b, w[0].0))) {
            return Err(format!("the corridor is blocked: {what} meets {} (floor to floor, from ({:.1}, {:.1}))", met(objects, hit), at.x, at.y));
        }
    }
    // (the drop probe, its probes on the link: from the floors at least its reach short of the end
    // it walks to)
    let dir = across.normalize_or_zero();
    let (span, reach) = (across.length(), LEDGE_PROBE[LEDGE_PROBE.len() - 1]);
    for (i, &(at, feet)) in floors.iter().enumerate() {
        let s = span * i as f32 / n as f32;
        if (s + reach <= span + 1e-3 && ledge_ahead(a, at, dir, feet)) || (s >= reach - 1e-3 && ledge_ahead(a, at, -dir, feet)) {
            return Err(format!("the drop probe, at ({:.1}, {:.1})", at.x, at.y));
        }
    }
    if let Some(w) = floors.windows(2).find(|w| liquids::steps_into_burning(a, w[0].0, w[0].1, w[1].0) || liquids::steps_into_burning(a, w[1].0, w[1].1, w[0].0)) {
        return Err(format!("a liquid that burns, at ({:.1}, {:.1})", w[1].0.x, w[1].0.y));
    }
    // (an end with its own radius over 0.7, as most of the mp maps' start points have: the walk's
    // corner rule would hold a route there for good, `nav::held_for_good`)
    let ray = |p: Vec3, q: Vec3, max: f32| clear(Some(a), p, q, max);
    if let Some(end) = [(from, to), (to, from)].into_iter().find(|&(p, q)| nav::held_for_good(p, q, &ray)).map(|(p, _)| p) {
        return Err(format!("the corner rule would hold a walk for good at the end with its own radius {:.2} (FUN_00026a50's corridor, 0.8 m either side, \
                            is blocked)", end.radius));
    }
    Ok(())
}

/// Whether slide-flagged ground of normal `n` takes a character that walks on it down it (#850, the
/// patch's test), by play.rs `slide`'s rule (FUN_0012c020 / FUN_0012bc60): on such ground the
/// slide's amount grows while the character moves (at half rate at least, so the slide starts
/// within a quarter of a second); its first move is the push down the slope, (1 - n.y) x
/// SLIDE_PUSH along the ground, with SLIDE_DOWN down, and the slide ends at once when under
/// SLIDE_BLOCKED of that move goes across (FUN_0012bf40, a slide only pressing into the floor). So
/// flagged ground under some 22 degrees stops the slide as it starts, and steeper flagged ground
/// takes the character down it, its own move replaced. (The same frame's ease toward a second push,
/// SLIDE_EASE x dt, is left out: at 15 frames a second it brings the limit to 20 degrees.)
fn slides_down(n: Vec3) -> bool {
    let (c, s) = (n.y.clamp(-1.0, 1.0), (1.0 - n.y * n.y).max(0.0).sqrt());
    let push = (1.0 - c) * SLIDE_PUSH;
    let (across, down) = (push * c, push * s - SLIDE_DOWN);
    across >= SLIDE_BLOCKED * across.hypot(down)
}

/// What a ray of the patch's corridor met (`Arena::ray_kind`: how far along, and what), for its
/// log: the terrain, a placed object (its name and type, `Level::objects`), a blocker or a hinter
/// (of an object, if part of one).
fn met(objects: &[bf_viewer::bf::level::Placement], hit: Option<(f32, world::BodyKind)>) -> String {
    let name = |o: u32| objects.get(o as usize).map_or(format!("#{o}"), |o| format!("h_{:08x} (type h_{:08x})", o.name, o.kind));
    let Some((d, k)) = hit else { return "something".into() };
    let what = match k {
        world::BodyKind::Terrain => "the terrain".to_string(),
        world::BodyKind::Object(o) => format!("the object {}", name(o)),
        world::BodyKind::Blocker(o) => o.map_or("a blocker".to_string(), |o| format!("a blocker of {}", name(o))),
        world::BodyKind::Hinter(o) => o.map_or("a hinter".to_string(), |o| format!("a hinter of {}", name(o))),
        world::BodyKind::Other => "something".to_string(),
    };
    format!("{what} {d:.1} m along")
}

/// A deathmatch arena's graph patched (#850, `Graph::patch` with `walkable` on the level's
/// collision), and with BF_ROUTE_LOG what it did: the components before, each link added, what it
/// couldn't join and why, and the graph after (with BF_ROUTE_LOG=2 every link it refused too; with
/// =3 also the same test on the data's own links, which it leaves as they are).
/// The doors' leaves are open while it tests, and as they were after (`Doors`): the arena's doors
/// open as a match starts or as someone comes to them, and the map starts with them shut. Only
/// mp8 has any: ten open at FIRST_UPDATE (their anim-triggers' signal 13), four from the
/// plate-detectors before them (signals 50 and 42, through routers); two of the ten stand 1.6 m
/// from start_point6 and start_point7, eight in two rows of four (x -34.5 and x 25-29).
fn patch_arena(g: &mut Graph, objects: &[bf_viewer::bf::level::Placement], doors: Option<&Doors>, log: bool) {
    let Some(a) = world::arena() else { return };
    let was: Vec<bool> = doors.map_or(vec![], |d| d.list.iter().map(|s| s.open()).collect());
    for i in 0..was.len() {
        a.set_door_open(i, true);
    }
    // (BF_ROUTE_LOG=3: the same test on the data's own links, each one it refuses and a count by
    // why; they stay as they are)
    let level = std::env::var("BF_ROUTE_LOG").ok().map_or(0, |v| v.trim().parse().unwrap_or(1));
    if level >= 3 {
        let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
        let mut n = 0;
        for (i, node) in g.nodes.iter().enumerate() {
            for &k in &node.links {
                let other = &g.nodes[k as usize];
                if !nav::listed(node.kind) || !nav::listed(other.kind) {
                    continue;
                }
                n += 1;
                let why = walkable(&a, objects, node, other).err();
                if let Some(why) = &why {
                    println!("  data link {} -> {}: {:.1} m, {why}", point_label(g, i as u32), point_label(g, k), node.at.distance(other.at));
                }
                // (counted by the reason, its numbers and places left out)
                let key = why.map_or("walkable".to_string(), |w| w.split(|c: char| c.is_ascii_digit() || matches!(c, ',' | '(' | ':')).next().unwrap_or("").trim().to_string());
                *tally.entry(key).or_default() += 1;
            }
        }
        println!("route patch: the data's own links, one way each (left as they are): {n}, {tally:?}");
    }
    let clock = std::time::Instant::now();
    let p = g.patch(|from, to| walkable(&a, objects, from, to));
    for (i, &open) in was.iter().enumerate() {
        a.set_door_open(i, open);
    }
    let ms = clock.elapsed().as_secs_f64() * 1e3;
    if !log {
        return;
    }
    let sizes = |s: &[usize]| s.iter().take(8).map(|n| n.to_string()).collect::<Vec<_>>().join(", ") + if s.len() > 8 { ", ..." } else { "" };
    if p.skipped {
        println!("route patch (#850, Reloaded's own): no walk graph, its big component ({}) without a plain world point: nothing linked (#851)", sizes(&p.before));
        return;
    }
    println!("route patch (#850, Reloaded's own, the game's AI never walks a deathmatch arena): {} components before ({}), the big one {} points both ways; \
              {} links added both ways in {} rounds, {} refused, in {ms:.0} ms", p.before.len(), sizes(&p.before), p.big, p.links.len(), p.rounds, p.refusals.len());
    for l in &p.links {
        println!("  + {} <-> {}: {:.1} m, round {}", point_label(g, l.from), point_label(g, l.to), l.length, l.round);
    }
    if level >= 2 {
        for (from, to, d, why) in &p.refusals {
            let (from, to) = (*from, *to);
            println!("  - {} -> {}: {d:.1} m, {why}", point_label(g, from), point_label(g, to));
        }
    }
    for l in &p.left {
        let near = l.nearest.map_or("the big component has no point".to_string(), |(q, d)| format!("the big component's nearest {} at {d:.1} m", point_label(g, q)));
        let why = match &l.refused {
            Some((q, d, why)) => format!("its nearest link tried, to {} at {d:.1} m: {why}", point_label(g, *q)),
            None => format!("nothing of it within {} m", nav::PATCH_REACH),
        };
        println!("  left off: {} (kind {}): {near}; {why}", point_label(g, l.point), g.nodes[l.point as usize].kind);
    }
    log_graph(g, "route graph after the patch");
    let ((_, after), (strong, big)) = (g.components(), g.strong());
    let starts: Vec<usize> = (0..g.nodes.len()).filter(|&i| g.nodes[i].kind == nav::kind::START).collect();
    let off: Vec<String> = starts.iter().filter(|&&i| strong[i] != 0).map(|&i| point_label(g, i as u32)).collect();
    println!("route patch: {} components after ({}); the big one, a route both ways between any two of its points, {} points; {} of {} start points in it{}",
             after.len(), sizes(&after), big.first().copied().unwrap_or(0), starts.len() - off.len(), starts.len(),
             if off.is_empty() { String::new() } else { format!(", not {}", off.join(", ")) });
}

/// A point for the patch's log: a start point by its name (`start_point<n>`, the names the
/// deathmatch's slots take, 0x3f7ef0's, or the squad deathmatch's `start_point<team><member>`),
/// any other by its hash; and its place.
fn point_label(g: &Graph, i: u32) -> String {
    let n = &g.nodes[i as usize];
    let named = (n.kind == nav::kind::START).then(|| (0..100).map(|k| format!("start_point{k}")).chain((0..10).map(|k| format!("start_point0{k}")))
        .find(|s| h(s) == n.name)).flatten();
    let name = named.unwrap_or_else(|| format!("h_{:08x}", n.name));
    format!("{name} ({:.1}, {:.1}, {:.1})", n.at.x, n.at.y, n.at.z)
}

/// The waypoint triggers' OPERATEs this frame (play_triggers.rs `take_waypoints`), applied to the
/// graph (`Graph::waypoint`, FUN_00202ba0).
fn waypoints(mut nav: ResMut<Nav>, mut tr: ResMut<triggers::Triggers>) {
    let sets = tr.take_waypoints();
    let log = nav.log;
    let Some(g) = nav.graph.as_mut() else { return };
    for s in sets {
        let Some(i) = g.find(s.point) else {
            if log {
                println!("t {:.2}: waypoint trigger h_{:08x}: its world-point h_{:08x} is no point: nothing", s.at, s.trigger, s.point);
            }
            continue;
        };
        let what = g.waypoint(i, s.valid, s.claim);
        if log {
            let n = &g.nodes[i as usize];
            let did = match what {
                nav::Waypoint::None => "nothing (set-valid and h_06d92de9 -1)".to_string(),
                nav::Waypoint::Claim => format!("+0x28 bit 0 {}", s.claim != 0),
                nav::Waypoint::Valid(v) => format!("{} (+0x28 bit 2)", if v { "valid" } else { "invalid" }),
                nav::Waypoint::Cover(v) => format!("a cover point: its +0x64 bit 5 {v} (not the graph's)"),
                nav::Waypoint::Other(k) => format!("kind {k:#x}: its own flag, not kept"),
            };
            println!("t {:.2}: waypoint trigger h_{:08x} on point h_{:08x} (kind {}, at ({:.1}, {:.1}, {:.1})): {did}", s.at, s.trigger, n.name, n.kind,
                     n.at.x, n.at.y, n.at.z);
        }
    }
}

/// The BF_TEST_ROUTE walk's state: its destination (a point), the controlled character's own
/// point, the walk, where the character was at the last step.
#[derive(Resource, Default)]
pub struct RouteTest {
    /// the hook read: its destination (a point, once found) and when it sets off
    read: bool,
    goal: Option<Goal>,
    from: f32,
    own: Option<OwnPoint>,
    walker: Option<Walker>,
    last: Option<Vec3>,
    /// the corner the walk held at last step (the log tells each once)
    held: Option<u32>,
    /// the walk is over (its end, or no route)
    over: bool,
}

/// BF_TEST_ROUTE's destination: a position (the nearest valid point to it, found once the graph
/// is set) or a point by name.
#[derive(Clone, Copy, Debug)]
enum Goal {
    At(f32, f32),
    Named(u32),
}

/// The hook's value: (the destination, the time) or None.
fn route_hook() -> Option<(Goal, Option<f32>)> {
    let v = std::env::var("BF_TEST_ROUTE").ok()?;
    let parts: Vec<&str> = v.split(',').map(|x| x.trim()).collect();
    if let Some(hex) = parts.first().and_then(|p| p.strip_prefix("h_")) {
        let name = u32::from_str_radix(hex, 16).ok()?;
        return Some((Goal::Named(name), parts.get(1).and_then(|s| s.parse().ok())));
    }
    let n: Vec<f32> = parts.iter().filter_map(|x| x.parse().ok()).collect();
    (n.len() >= 2).then(|| (Goal::At(n[0], n[1]), n.get(2).copied()))
}

/// A point's name and place, for the log.
fn label(g: &Graph, i: Option<u32>) -> String {
    match i {
        Some(i) => {
            let n = &g.nodes[i as usize];
            format!("h_{:08x} ({:.1}, {:.1}, {:.1})", n.name, n.at.x, n.at.y, n.at.z)
        }
        None => "a position".into(),
    }
}

/// BF_TEST_ROUTE (see the module notes): the controlled character's own point kept
/// (`OwnPoint::update`, FUN_0014f860), a route planned from it once (`Graph::plan`, FUN_000416a0)
/// and started (`Walker::start`, FUN_00025730), then walked (`Walker::step`, FUN_00026d80 at 2 m)
/// with the stick held toward each steering target.
fn test_route(mut test: ResMut<RouteTest>, mut nav: ResMut<Nav>, mut player: ResMut<Player>, time: Res<Time>) {
    let t = &mut *test;
    if !t.read {
        t.read = true;
        if let Some((goal, at)) = route_hook() {
            t.goal = Some(goal);
            t.from = at.or_else(|| std::env::var("BF_TEST_GO_AT").ok().and_then(|v| v.parse().ok())).unwrap_or(1.0);
            t.own = Some(OwnPoint::spawned());
        }
    }
    let (Some(goal), Some(own)) = (t.goal, t.own.as_mut()) else { return };
    let log = nav.log;
    let Some(g) = nav.graph.as_mut() else { return };
    let p = &mut *player;
    let dt = frame_dt(&time);
    let arena = world::arena();
    let ray = |a: Vec3, b: Vec3, max: f32| clear(arena.as_deref(), a, b, max);
    let me = p.position;
    // the own point, every frame (the game's for every living character with a brain)
    let jumping = matches!(p.action, Action::JumpCrouch | Action::JumpLaunch | Action::JumpFall | Action::JumpLand);
    if let Some(c) = own.update(g, me, dt, jumping, &ray) {
        if log {
            let (how, i) = match c {
                OwnChange::Near(i) => ("the near walk", i),
                OwnChange::Deep(i) => ("the 6-link search", i),
                OwnChange::Wide(i) => ("the 10-link search", i),
                OwnChange::Far(i) => ("the nearest valid point (FUN_000ab260)", i),
            };
            println!("t {:.2}: route test: own point {} by {how}, the character at ({:.1}, {:.1}, {:.1})", p.sim_time, label(g, Some(i)), me.x, me.y, me.z);
        }
    }
    if t.over || p.sim_time < t.from || p.dead {
        return;
    }
    // planned once, as a goal's start does
    if t.walker.is_none() {
        let goal = match goal {
            Goal::Named(n) => g.find(n),
            Goal::At(x, z) => g.nearest_valid(Vec3::new(x, floor_y(x, z, me.y + 50.0, world::Body::Character), z)),
        };
        let Some(goal) = goal else {
            t.over = true;
            if log {
                println!("t {:.2}: route test: no destination point", p.sim_time);
            }
            return;
        };
        let clock = std::time::Instant::now();
        let plan = g.plan(me, own.point, Dest::Point(goal), None, &ray);
        let us = clock.elapsed().as_secs_f64() * 1e6;
        match plan {
            Ok((route, found)) => {
                if log {
                    log_route(g, &route, me, own.point, goal, p.sim_time, found.popped, found.met, us);
                }
                t.walker = Some(Walker::start(g, &route, false, own.point));
                t.last = Some(me);
            }
            Err(why) => {
                t.over = true;
                if log {
                    let why = match why {
                        NoRoute::NoStart => "the character has no world point",
                        NoRoute::NoGoal => "the destination has no point",
                        NoRoute::Unreachable => "unreachable (the heap ran dry)",
                    };
                    println!("t {:.2}: route test: no route from {} to {}: {why} ({us:.0} us)", p.sim_time, label(g, own.point), label(g, Some(goal)));
                }
                return;
            }
        }
    }
    let w = t.walker.as_mut().expect("planned above");
    let last = t.last.replace(me).unwrap_or(me);
    let next = usize::try_from(w.index).ok().and_then(|i| w.entries.get(i + 1)).map(|e| e.at);
    let step = w.step(g, me, last, false, nav::ARRIVE, &ray);
    if log {
        let at = format!("the character at ({:.1}, {:.1})", me.x, me.z);
        if let Some(c) = step.corner {
            // (once a corner: what its two rays meet, FUN_00026a50's)
            if t.held != Some(c) {
                let what = |a: Vec3, b: Vec3| arena.as_deref().and_then(|w| w.ray_kind(a, (b - a).normalize_or_zero(), a.distance(b)))
                    .map_or("clear".to_string(), |(d, k)| format!("{k:?} at {d:.2} m"));
                let (a, b) = (Vec3::new(me.x, g.nodes[c as usize].at.y + 0.08, me.z), next.unwrap_or(me) + Vec3::Y * 0.08);
                let side = Vec2::new(b.z - a.z, a.x - b.x).normalize_or_zero() * nav::CORRIDOR;
                let off = Vec3::new(side.x, 0.0, side.y);
                println!("t {:.2}: route test: corner at {}: its next leg blocked (left {} from {:.3} to {:.3}, right {}), held to {} m till it's clear ({at})",
                         p.sim_time, label(g, Some(c)), what(a + off, b + off), a + off, b + off, what(a - off, b - off), nav::CORNER_RADIUS);
            }
        }
        t.held = step.corner;
        if let Some((pt, kind)) = step.reached {
            println!("t {:.2}: route test: reached {} (kind {kind}) within {:.1} m ({at})", p.sim_time, label(g, pt), step.radius);
        }
        if let Some(s) = step.skipped {
            println!("t {:.2}: route test: skipped {}: the corridor on is clear", p.sim_time, label(g, Some(s)));
        }
        if !step.walking {
            println!("t {:.2}: route test: the route's end ({at})", p.sim_time);
        }
    }
    if !step.walking {
        t.over = true;
        p.move_input = Vec2::ZERO;
        return;
    }
    // held at a corner it walks (the hook's choice: the controlled character's run turns in a
    // circle of some 0.7 m, 6 m/s at TURN_RATE, and would go round a point with a 1 m radius of
    // its own instead of closing on it; the AI's own pace near a point, FUN_0004d840, isn't read)
    if w.corner.is_some() {
        p.walk = true;
        p.sprint = false;
    }
    // the stick toward the target, in the camera's frame (as the squad AI's: play.rs `squad_ai`)
    let to = Vec2::new(step.target.x - me.x, step.target.z - me.z);
    if to.length() < 1e-3 {
        return;
    }
    let d = to.normalize();
    p.cam_yaw = std::env::var("BF_CAMERA_YAW").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| (-d.x).atan2(-d.y));
    let fwd = Vec2::new(-p.cam_yaw.sin(), -p.cam_yaw.cos());
    let right = Vec2::new(p.cam_yaw.cos(), -p.cam_yaw.sin());
    p.move_input = Vec2::new(d.dot(right), d.dot(fwd));
}

/// BF_ROUTE_LOG's lines for a plan: from where, the own point, the goal, each entry, the dropped
/// first entry, the cost.
#[allow(clippy::too_many_arguments)]
fn log_route(g: &Graph, route: &Route, me: Vec3, own: Option<u32>, goal: u32, now: f32, popped: usize, met: usize, us: f64) {
    println!("t {now:.2}: route test: from ({:.1}, {:.1}, {:.1}), own point {}, to {}: {} entries{}; the search popped {popped} and met {met} of {} points in {us:.0} us",
             me.x, me.y, me.z, label(g, own), label(g, Some(goal)), route.entries.len(),
             route.dropped.map_or(String::new(), |d| format!(", the own point {} dropped (the corridor to the second clear)", label(g, Some(d)))),
             g.nodes.len());
    for (k, e) in route.entries.iter().enumerate() {
        let flags = e.point.map_or(String::new(), |p| {
            let n = &g.nodes[p as usize];
            format!(" kind {}{}{}", n.kind, if n.state & nav::NO_SKIP != 0 { " no-skip" } else { "" }, if n.radius > 0.0 { format!(" r {:.1}", n.radius) } else { String::new() })
        });
        println!("  {k:2}: {}{flags}", label(g, e.point));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ground of a slope `deg` degrees steep, its normal.
    fn slope(deg: f32) -> Vec3 {
        let r = deg.to_radians();
        Vec3::new(r.sin(), r.cos(), 0.0)
    }

    /// #850: flagged ground under some 22 degrees stops a slide as it starts (its first move is
    /// mostly down into the floor); steeper flagged ground takes a character down it, as mp7's
    /// 61-degree lip took the route test's character back off the slope up to its east raised floor.
    #[test]
    fn a_slide_surface_takes_a_walker_down_it_when_steep() {
        assert!(!slides_down(Vec3::Y));
        assert!(!slides_down(slope(15.0)));
        assert!(!slides_down(slope(21.0)));
        assert!(slides_down(slope(23.0)));
        assert!(slides_down(slope(36.0)));
        assert!(slides_down(slope(61.0)));
    }
}
