//! The AI's navigation on the map's level (#334, the first slice of #242;
//! viewer/docs/nav/README.md): the world-point graph (bf/nav.rs) made as the map starts, the
//! waypoint triggers' set-valid applied to it as they act (play_triggers.rs hands their OPERATEs
//! on, `WaypointSet`), and the test hooks. The AI squad's follow and Move To walk routes over it
//! since #335 (play_routes.rs); the enemies' goals (#336) and the script walks (#337) are the next
//! slices; the Move To cursor's filter reads the graph's valid bit (`Nav::valid`).
//!
//! On a deathmatch arena (mp1-mp8) the graph is patched as the map starts (#850, Reloaded's own:
//! `patch_arena`, `Graph::prune`, `Graph::patch`): the game's AI never walks those points, there
//! being none in a deathmatch, some of the data's links can't be walked, and the data leaves start
//! points and pieces off the big component (no start point linked on mp2, mp3 and mp7, mp7 in 24
//! pieces). Reloaded's own walk points go in with their links where the ground has a way no
//! straight link between the data's points follows (`OWN_POINTS`: mp2's ramp), the data's links
//! that `walkable` refuses on the level's collision are left out, and the points off the big
//! component are linked in, each way on its own, where it finds a character can walk the link (and
//! its body gets there, `body_walk`, for the patch's links and Reloaded's own); pieces that can't
//! reach it are joined to each other. An arena whose data has no walk graph to link into (mp4, #851)
//! gets one made from its ground first, after the prune: a grid of points every GRID_SPACING m
//! flooded from its start points, its links tested as the patch's are (`ground_grid`,
//! `nav::walk_grid`), and its cover points are taken at the ground over or under them
//! (`point_floor`).
//!
//! Test hooks:
//!  * BF_ROUTE_LOG=1: the graph at the map's start (its points, links, one-way links), on a
//!    deathmatch arena the patch (each of the data's links it left out and why, with a count by
//!    why; Reloaded's own walk points; the components before and after, each link added, which ways
//!    and whether piece to piece, each point left off and why, the start points in the big component
//!    and the pieces the others are in; =2 every link it refused too), on an arena with no walk
//!    graph the walk grid (`log_grid`: its points and links, the tests and refusals by why, the
//!    landings with no way there, the points left out, the time; =3 each point and refusal too), each
//!    waypoint trigger's change to a point, and for the BF_TEST_ROUTE walk each plan (from where,
//!    the character's own point, the destination, the route's points and their names, the
//!    entry dropped, the search's cost), the own point's changes, and each step of the walk that
//!    does something (a point reached, a corner held, a point skipped, the end).
//!  * BF_TEST_ROUTE=<x>,<z>[,<s>[,<height>]] or <h_xxxxxxxx>[,<s>], and more such places after it, each
//!    after a `;`: the controlled character walks a route (radius 2 m, as the AI's callers pass) to the
//!    valid world point nearest (x, the floor there, z), or to the point of that name, from time s
//!    (default BF_TEST_GO_AT's, 1 s), then one to the next place from s seconds after it got there
//!    (default 0). The floor is the first under the height, where one is given (#720: a made map's
//!    floors one over another), else under 50 m over the character. With
//!    BF_TEST_GOTO's start standing still (its goal the start: the autopilot leaves the stick to
//!    the walk). It runs at the stick's full tilt (BF_TEST_WALK, BF_TEST_SPRINT as for
//!    BF_TEST_GOTO), walking while the corner rule holds it (the hook's choice, see
//!    `test_route`), straight at each steering target (the AI's avoidance, FUN_000255d0, isn't
//!    this slice's), and stops at the route's end. The camera faces the way it goes, or keeps
//!    BF_CAMERA_YAW's heading when that's set (with BF_CAMERA_PITCH / BF_CAMERA_DISTANCE a view
//!    from above). The level's prisms aren't read (FUN_0004cb60's records), so no radius is held
//!    to 1 m indoors. On a deathmatch arena, and on a made map (#720), it takes the bots' tests of the
//!    way on (play_routes.rs `bot_step`, #915, #920), told in the log as theirs are.
//!
//! A map made with the map editor has no points of its own: its graph is made from its collision once
//! it's loaded, and again at each start of play (#720, play_made_nav.rs, which asks `walkable` of its
//! links here, `made_link`).

use bf_viewer::bf::hash::h;
use bf_viewer::bf::level::WorldPoint;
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
/// a deathmatch arena patched (#850, `patch_arena`: the data's links a character can't walk left
/// out, the patch's own added); the waypoint triggers' first updates (FIRST_UPDATE, the level's
/// start) set theirs in the first frame.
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
    let level_triggers: &[bf_viewer::bf::triggers::Trigger] = map.0.as_ref().map_or(&[], |l| &l.triggers);
    if let (true, Some(g), Some(m)) = (arena, graph.as_mut(), &current) {
        patch_arena(g, &m.0, objects, level_triggers, doors.as_deref(), log);
    }
    *nav = Nav { graph, log };
    *test = RouteTest { arena, ..RouteTest::default() };
}

/// BF_ROUTE_LOG's line for a graph: its points, links, one-way links and no-skip points.
fn log_graph(g: &Graph, what: &str) {
    let links: usize = g.nodes.iter().map(|n| n.links.len()).sum();
    let one_way = g.nodes.iter().enumerate().map(|(i, n)| n.links.iter().filter(|&&k| !g.nodes[k as usize].links.contains(&(i as u32))).count()).sum::<usize>();
    let no_skip = g.nodes.iter().filter(|n| n.state & nav::NO_SKIP != 0).count();
    println!("{what}: {} points, {links} links ({one_way} one way), {no_skip} with h_ed6a7490 (no look-ahead skip)", g.nodes.len());
}

/// A link of one of Reloaded's own walk points (`OwnWalkPoint`), both ways: to a point of the level's,
/// by its name, or to one of the map's own points before it, by its number (from 1).
#[derive(Clone, Copy)]
enum OwnWalkLink {
    Level(u32),
    Own(usize),
}

/// One of Reloaded's own walk points (`OWN_POINTS`): where it is (x, the floor's y, z) and its links,
/// both ways (`OwnWalkLink`), Reloaded's own like the point.
struct OwnWalkPoint {
    at: [f32; 3],
    links: &'static [OwnWalkLink],
}

/// Reloaded's own walk points on the deathmatch arenas (#850), by map (the zone's name): where the
/// ground has a way a character walks and the data has no point on it or in line with it, so no
/// straight link from the data's points follows it. Placed from the level's floor grid
/// (`Arena::floor_at` every 0.5 m: Reloaded's own measure, not the game's data), each with the floor
/// there; `own_points` stands each PATCH_OWN_OVER over its floor. `patch_arena` adds them as plain
/// world points with their links, which the prune tests like the data's (with the body's walk,
/// `body_walk`, as Reloaded's own), and the patch links the pieces off the big component to them as
/// to the level's points.
/// - mp2: its plateau (y 42-43) meets the rest of the map only by a narrow ramp: a tongue of the
///   plateau from z 3.5 to 9, then down to y 36 at z 18 (34 degrees on average, 45 on its steepest
///   half metre), walkable from x -19.1 to -17.1 (at z 9.3 to 9.8 from x -18.6: a face drops to the
///   west of it, and the ground ends at x -16.6 to the east), with a crease of steep slivers on its
///   west side (no floor at x -19.1 to -20.1, z 14.3 to 16.3). The data joined the two only by links
///   between its pads' warp destinations and a chain through a rock, which the prune leaves out, and
///   the nearest of its points at the ramp's foot, h_07656217 (-19.8, 35.8, 20.7), is 21.2 m from the
///   nearest at its top, h_19b2adb7: four points down the ramp's middle, from the plateau's edge to
///   its foot, in a chain from h_19b2adb7. Linked by the patch instead, each to h_19b2adb7, the lower
///   two went along the ramp's west side, where the route test's character walking up was held and
///   slid off down the slope (3 of 6 walks up to start_point0).
/// - mp7 (#858): its west raised floor (y 36) is two pieces in the data, the south part (17 points,
///   z -9 to 36, with start_point5) and the north end (start_point1's, with the pad h_1d34e403 that
///   warps to the ground and back), and the floor between them has no point: every link the patch
///   tries across meets the spikes h_e3ed1157 and h_078984f4 (objects of type h_1176fd74, at x -50
///   to -49, z 37 to 40) or the slide surfaces of 54-62 degrees east of them. The south part has no
///   pad, so without a way on foot to the north end start_point5's bots had no route off it. The
///   route test's character (BF_TEST_GOTO, main's exe) walked from (-55, 36) toward (-50, 46) by
///   (-52.4, 41.9) and stood at (-50.1, 45.9) on the floor (y 35.5) west of the spikes, and from there
///   onto the pad; two points on that way, in a chain from h_1dd6e52b (-54.5, 36.2, 35.9), the south
///   part's northmost point.
///   A third (#944) by the pocket between the spikes and the rocks north of it, at (-49.3, 40.9), whose
///   one way out is east: the points nearest it, h_fda39a38 (-48.2, 36.0, 42.9) among them, are behind the
///   spike h_078984f4 (level object 135), and a bot in it pushed at the spike for up to 12.7 s. At
///   (-48.2, 40.2), 1.3 m from the pocket and nearer to it than those, linked to h_f4a4aaae (-42.2, 36.1,
///   42.9) past the spike: a body walks that link both ways with no wall touching it.
const OWN_POINTS: &[(&str, &[OwnWalkPoint])] = &[
    ("mp2", &[
        OwnWalkPoint { at: [-18.1, 42.6, 4.0], links: &[OwnWalkLink::Level(0x19B2_ADB7)] },
        OwnWalkPoint { at: [-17.9, 41.9, 9.0], links: &[OwnWalkLink::Own(1)] },
        OwnWalkPoint { at: [-18.1, 38.6, 13.5], links: &[OwnWalkLink::Own(2)] },
        OwnWalkPoint { at: [-18.6, 35.8, 18.0], links: &[OwnWalkLink::Own(3)] },
    ]),
    ("mp7", &[
        OwnWalkPoint { at: [-52.4, 35.5, 41.9], links: &[OwnWalkLink::Level(0x1DD6_E52B)] },
        OwnWalkPoint { at: [-50.1, 35.5, 45.9], links: &[OwnWalkLink::Own(1)] },
        OwnWalkPoint { at: [-48.2, 36.7, 40.2], links: &[OwnWalkLink::Level(0xF4A4_AAAE)] },
    ]),
];

/// How high (m) Reloaded's own walk points (`OWN_POINTS`) stand over their floors: the data's world
/// points stand 0.4-0.5 m over theirs (nav/route.md). Reloaded's own.
const PATCH_OWN_OVER: f32 = 0.45;

/// The +0x24 flags of Reloaded's own walk points (`own_points`): bit 14 (h_0bb771a2) alone, as
/// FUN_00059b60 leaves a point (it sets 14 and clears 12, 13 and 15) and as the seven arenas' level
/// files have them: h_09aeb0fa and h_1346678f false on every point, h_0bb771a2 true on all but
/// mp2's, mp3's and mp4's direction points (16); with the constructor's 0xffff over them (+0x26)
/// and no iD. Not bit 13 (h_09aeb0fa, `Router::own_hides`: 0.5 more stealth for whoever has the
/// point for its own, FUN_00054ec0), nor bit 15 (h_1346678f, which RETURN_HOME's start compares
/// with the home point's and MOVE_OUT's nearest point pick refuses: play_goals.rs `home`,
/// play_routes.rs `move_out`). The first version gave them bits 13 to 15.
const OWN_FLAGS: u32 = 0xffff_0000 | WorldPoint::BIT_14;

/// Reloaded's own walk points for `map` (`OWN_POINTS`): each a plain world point (h_f95afb93) named
/// `reloaded_<map>_<n>` (from 1), PATCH_OWN_OVER over its floor, valid, with no radius of its own,
/// its flags as every world and start point of the arenas' data has them (`OWN_FLAGS`), and its links by name, one
/// way as the level's are read (`patch_arena` adds the way back); and
/// its name. Each has `WorldPoint::NO_SKIP`, the bit the data's points get from a non-empty
/// h_ed6a7490 (175 of the tutorial's): the walk's look-ahead skip (FUN_00026d80, nav.rs
/// `Walker::step`) is never taken from or to one, so a walk keeps to the way they mark. Without it
/// the route test's character walking up to mp2's plateau skipped reloaded_mp2_3 from h_0e625281
/// (the corridor on, its rays, clear) and went straight up the 50-58 degree slope west of the ramp,
/// where its body was held and it stood for good; and from h_0ddcebf2 it skipped h_07656217 to
/// reloaded_mp2_4 across a crack in the collision at the ramp's foot (about (-20.0, 20.2), a hole
/// some 0.5 m deep it can't step out of: "a step up 0.13 m into a wall"). Reloaded's own.
fn own_points(map: &str) -> Vec<(String, WorldPoint)> {
    let flags = OWN_FLAGS;
    let own = |k: usize| format!("reloaded_{map}_{k}");
    OWN_POINTS.iter().filter(|(m, _)| *m == map).flat_map(|(_, at)| at.iter().enumerate()).map(|(k, p)| {
        let ([x, floor, z], name) = (p.at, own(k + 1));
        let links = p.links.iter().map(|l| match *l { OwnWalkLink::Level(n) => n, OwnWalkLink::Own(j) => h(&own(j)) }).collect();
        let at = Vec3::new(x, floor + PATCH_OWN_OVER, z);
        (name.clone(), WorldPoint { name: h(&name), kind: WORLD_POINT, at, flags, radius: -1.0, links, state: WorldPoint::VALID | WorldPoint::NO_SKIP, cover: None })
    }).collect()
}

/// A plain world point's type (h_ff8051ee's h_f95afb93, FUN_000ee070's kind 0: bf/nav.rs `kind_of`).
const WORLD_POINT: u32 = 0xF95A_FB93;

/// The spacing (m) of the walk grid an arena gets when its data has no walk graph (#851,
/// `ground_grid`: mp4): its points this far apart along x and z, each linked to the eight nodes round
/// it, 4.0 and 5.7 m off. The levels' own links are 3.5-7.3 m long at the median and under 5.4-12.2 m
/// for nine in ten, by level (#720's survey of every level), and a character keeps its own point
/// while within 5 m of it (FUN_0014f7a0, `OwnPoint::keep_near`): every place on the grid's ground is
/// within 2.8 m of a point. Reloaded's own.
const GRID_SPACING: f32 = 4.0;
/// The most points the walk grid makes (#851): a bound on the time it takes at the map's start, past
/// what mp4 needs (its terrain is 168 m a side, 1,849 nodes at GRID_SPACING, one floor each).
/// Reloaded's own.
const GRID_MOST: usize = 4096;

/// The narrowest capsule radius (m) a character type of the game has (type+0x1d4, objecttypes-common.xml: Flint's and
/// Hawk's 0.3, mp_flint's and mp_hawk's among them; the others' 0.35 to 0.5).
const NARROWEST_RADIUS: f32 = 0.3;
/// The ledge grace (m) the arenas' graph is patched and its grid made with (#870): the narrowest any character has
/// (`ledge_grace_of` NARROWEST_RADIUS, 0.24 m), so the tests don't pass a link on a grace only the wider characters have (a
/// wider one looks at other points round the body, so this is no proof that every bot's takes every link). At
/// the 0.32 m it was, the patch made mp2's link h_016fc5d2 -> h_fc0af493, on which a Hawk of 0.24 m is held
/// (viewer/docs/nav/ledge-stop.md). A bot's own tests of its way (`ground_way`, `body_way`, `body_on`, `body_link`) take
/// its own, `Player::ledge_grace`. A made map's graph (#720) is made with it too, and its drop probe goes over the cracks it reaches
/// over (play.rs CRACK). Reloaded's own: the game's AI never walks an arena.
pub(super) const GRAPH_GRACE: f32 = LEDGE_GRACE * NARROWEST_RADIUS;

/// The walk grid of a deathmatch arena whose data has no walk graph (#851, Reloaded's own: mp4, The
/// Bush, whose 25 points are start, cover and direction points; the game's AI never walks an arena,
/// and nothing in the game makes points while a level runs): `nav::walk_grid` over the terrain's
/// extent (`Arena::terrain_bounds`), a point every GRID_SPACING m, flooded from the start points'
/// floors (`point_floor`, where a character that starts on one lands), on the level's collision by
/// #850's rules: the ground followed to a node as the movement follows it (`follow`), each link
/// tested one way by the patch's test with the body's walk (`walkable`), a point standing
/// PATCH_OWN_OVER over its floor as Reloaded's own walk points do (`grid_node`). None without terrain.
fn ground_grid(a: &world::Arena, objects: &[bf_viewer::bf::level::Placement], g: &Graph) -> Option<nav::WalkGrid> {
    let bounds = a.terrain_bounds()?;
    let grace = GRAPH_GRACE;
    let seeds: Vec<(Vec2, f32)> = g.nodes.iter().filter(|n| n.kind == nav::kind::START).filter_map(|n| Some((n.at.xz(), point_floor(a, n, grace)?))).collect();
    Some(nav::walk_grid(GRID_SPACING, bounds, &seeds, STEP_UP, GRID_MOST,
                        |(from, f), to| follow(a, (from, f), to, f, grace, Floor::Under).ok().map(|(_, feet)| feet),
                        |(from, fa), (to, fb)| walkable(a, objects, &grid_node(from, fa), &grid_node(to, fb), true, Floor::Under)))
}

/// The state of the walk grid's points (#851, `push_grid`, `grid_node`): valid, with the no-skip bit
/// (`WorldPoint::NO_SKIP`, as Reloaded's own walk points have it, `own_points`), so the walk's
/// look-ahead skip (FUN_00026d80, nav.rs `Walker::step`: the next plain point taken at once when the
/// 0.8 m corridor from the character to the one after is clear) is never taken from or to one, so no
/// skip takes a walk off the links the grid tested. Without it the route test's walk from start_point12 to
/// start_point11 skipped the grid's point at (-24, -20) from the one at (-24, -16) (the corridor's
/// rays clear) and went straight at the boardwalk's ramp (object 117) near (-21, -21), where its body
/// was held for good: the four routes from start_point12 and start_point3 to start_point11 and
/// start_point15, of the 240 between start points (#851's review, at 30 and 60 fps), all four walked
/// with it. Reloaded's own.
const GRID_STATE: u32 = WorldPoint::VALID | WorldPoint::NO_SKIP;

/// A walk grid's place (#851, `ground_grid`) as a graph's node for the patch's test (`walkable`): a
/// plain world point PATCH_OWN_OVER over the floor `f` at `at`, valid with the no-skip bit
/// (`GRID_STATE`), with no radius of its own and the arenas' flags (`OWN_FLAGS`), as `push_grid` puts it
/// in the graph.
fn grid_node(at: Vec2, f: f32) -> nav::Node {
    nav::Node { name: 0, kind: nav::kind::WORLD, at: Vec3::new(at.x, f + PATCH_OWN_OVER, at.y), flags: OWN_FLAGS, radius: -1.0, links: vec![],
                state: GRID_STATE, cover: true, cover_point: None, dodged: false }
}

/// The walk grid's points put in the graph after the level's (#851, `ground_grid`): each a plain world
/// point (h_f95afb93) named `reloaded_<map>_grid_<n>` (from 1, in the grid's order), PATCH_OWN_OVER over
/// its floor, valid with the no-skip bit (`GRID_STATE`), with no radius of its own and the arenas' flags
/// (`OWN_FLAGS`), as Reloaded's own walk points (`own_points`), and the grid's links, one way each as it
/// tested them. The names, with their hashes, for the log.
fn push_grid(g: &mut Graph, map: &str, grid: &nav::WalkGrid) -> Vec<(u32, String)> {
    let first = g.nodes.len() as u32;
    let mut names = Vec::with_capacity(grid.points.len());
    for (k, p) in grid.points.iter().enumerate() {
        let name = format!("reloaded_{map}_grid_{}", k + 1);
        let at = Vec3::new(p.at.x, p.floor + PATCH_OWN_OVER, p.at.y);
        g.push(&WorldPoint { name: h(&name), kind: WORLD_POINT, at, flags: OWN_FLAGS, radius: -1.0, links: vec![], state: GRID_STATE, cover: None });
        names.push((h(&name), name));
    }
    for &(from, to) in &grid.links {
        g.nodes[(first + from) as usize].links.push(first + to);
    }
    names
}

/// A made map's point as a graph takes it (#720, play_made_nav.rs `graph_of`): a plain world point
/// (h_f95afb93) PATCH_OWN_OVER over its floor, named `reloaded_made_<x>_<z>_<n>` by its block's place
/// (4 m squares) and its number in it, so a point keeps its name while the ground in its block stays
/// as it is; valid, with no radius of its own and the arenas' flags (`OWN_FLAGS`), as the walk grid's
/// points (`push_grid`), but without their no-skip bit: here the walk's look-ahead skip (FUN_00026d80)
/// may pass one, as it passes a level's plain points, and loses the kinks of a point every 4 m. Everyone's
/// skips on a made graph are asked of the ground and of the body first (play_routes.rs `keep_skipped`,
/// #915, #920), which the grid's weren't when it was given the bit. Reloaded's own.
pub fn made_point(p: &bf_viewer::bf::walk_field::MadePoint) -> WorldPoint {
    let name = h(&format!("reloaded_made_{}_{}_{}", p.block.0, p.block.1, p.number));
    WorldPoint { name, kind: WORLD_POINT, at: p.at + Vec3::Y * PATCH_OWN_OVER, flags: OWN_FLAGS, radius: -1.0, links: vec![], state: WorldPoint::VALID, cover: None }
}

/// Whether a made map's link from the floor at `from` to the one at `to` can be walked, or why not (#720,
/// play_made_nav.rs `graph_of`): the arenas' patch's test of its own links (`walkable`, with the
/// body's walk).
pub fn made_link(a: &world::Arena, from: Vec3, to: Vec3) -> Result<(), String> {
    walkable(a, &[], &grid_node(from.xz(), from.y), &grid_node(to.xz(), to.y), true, Floor::Under)
}

/// The floor under a point (#850, the patch's test, `walkable`; #851's grid seeds, `ground_grid`):
/// `Arena::floor_at` for the AI from STEP_UP over the point, or where it finds none the lowest of the
/// ledge grace's ring round it (`grace`, `ring` m round); for a cover point with neither, the same from COVER_UNDER
/// over it (#851), so the ground over one that stands under it is its floor, while one with a floor
/// under it keeps that floor (one under a deck or a bridge isn't taken at the deck over it: #851's
/// review).
/// A made map's point stands PATCH_OWN_OVER over its floor (`made_point`), and has it as a character standing there does
/// (#720, `held_up`): where it stands over a crack between two pieces, their floor and not the crack's bottom.
fn point_floor(a: &world::Arena, n: &nav::Node, ring: f32) -> Option<f32> {
    if a.is_flat() {
        return held_up(a, n.at.xz(), n.at.y - PATCH_OWN_OVER, ring).map(|f| f.0);
    }
    let under = |top: f32| a.floor_at(n.at.x, n.at.z, top, world::Mover::Ai).or_else(|| grace(a, n.at.xz(), f32::MIN, top, ring)).map(|f| f.0);
    under(n.at.y + STEP_UP).or_else(|| if n.kind == nav::kind::COVER { under(n.at.y + COVER_UNDER) } else { None })
}

/// How far (m) under the ground a cover point may stand and still be taken at the ground over it by
/// the patch's test (#851, `point_floor`; and at its floor however high over it it stands, `walkable`).
/// Four of mp4's five cover points aren't on its ground: h_f3164234, h_e1182318 and h_e81f138e stand
/// 1.4, 1.4 and 3.1 m under the terrain there and h_fa1172a2 2.3 m over it (h_0c7b862d 0.2 m over),
/// as if placed for another ground; nothing walked to them, the game having no AI in a deathmatch.
/// ATTACK_COVER's walk to a cover point and its hold there measure it across (play_cover.rs `walk_to`,
/// OFF_POINT, FUN_0002fd40), so its height doesn't keep a character off it; without this the patch
/// linked one of the five. Reloaded's own.
const COVER_UNDER: f32 = 3.5;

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
/// maps' stand 0.6-1.3 m over theirs; mp2's start_point6 2.2 m), and since #851 a cover point at the
/// ground over or under it (COVER_UNDER: mp4's h_fa1172a2 stands 2.3 m over its floor). Reloaded's
/// own.
const PATCH_END_OVER: f32 = 2.0;

/// Whose floor a way is followed on (`follow`, `body_walk`), of the two the ground loop knows (play.rs `update_player`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Floor {
    /// everyone's but a deathmatch bot's, the route test's character's among them: the floor under the middle however far down, and the ledge
    /// grace's round it (`grace`) only where there is none. The links are tested and made on it (#850), so that character walks every one, and a bot's own
    /// tests of its way take it too (play_routes.rs `floor_to`). On a made map, where everyone the AI steers walks as a bot does (#720), the bots' (`held_up`)
    Under,
    /// a deathmatch bot's (#915, play.rs `bot_ground`): the ledge grace's before a fall too, so a crack narrower than that is walked over. For the ways round
    /// a teleporter pad's plate alone (#944), which only bots need: west of mp2's first pad, where the one way round its plate goes, the ground has a crack
    /// 0.1 to 0.2 m wide and up to 7.4 m deep. The grace's ring reaches past a rim as well, over a slope too steep to stand on, which the stop at an edge
    /// holds a bot at
    Bot,
}

impl Floor {
    /// The floor at `at` with the feet at `feet`, `ring` m the ledge grace: its height, normal and material (`Arena::floor_at`'s for the AI, from STEP_UP over the feet).
    fn at(self, a: &world::Arena, at: Vec2, feet: f32, ring: f32) -> Option<(f32, Vec3, u8)> {
        match self {
            Floor::Under => held_up(a, at, feet, ring),
            Floor::Bot => bot_ground(a, at.x, at.y, feet, ring, world::Mover::Ai),
        }
    }
}

/// The patch's test of a link (#850, Reloaded's own: the game makes no links but its temporaries'),
/// one way, as the search follows links: one of the data's (`Graph::prune` leaves out what it
/// refuses) or one the patch would add (`Graph::patch`, each way on its own): whether a character
/// can walk from point `from` to point `to` on the level's own collision, or why not:
///  - a floor under each end (`point_floor`: `Arena::floor_at` for the AI, from STEP_UP over the
///    point, and for a cover point where that finds nothing from COVER_UNDER; where it finds none, the lowest of the ledge grace's
///    ring round it, `grace`), a world point no more than PATCH_END_OVER over it;
///  - the ground walked from end to end (`walk`): no step up a character can't take, no drop it
///    doesn't walk off, no slide surface that takes it down;
///  - the corridor clear (`clear`: FUN_0004ce30's query, the terrain, the placed objects, the
///    blockers and the hinters) PATCH_LIFT over the walk's floors, along the middle and a body's
///    radius either side (FUN_000410a0's two rays, at BODY_RADIUS as play_vehicle_boarding.rs's
///    `leg_open` asks them; the walk's own tests take 0.8 m and hold at a corner where that's
///    blocked), and along the middle at PATCH_HEAD: straight from end to end, and where that meets
///    anything, floor to floor along the way, so a hump of the ground isn't a wall (nor a ramp's
///    bend: mp3's ramp up to its walkway at x -2, an object's, h_125580d1, which the route test's
///    character walked up from h_fc194cbe to h_f7168970 and the straight ray met 2.5 m along);
///  - the AI's drop probe (play.rs `ledge_ahead`, FUN_00115b00's numbers) quiet at each of those
///    floors, the way the link goes, where its three probes fall on the link;
///  - no step into a liquid that burns (play_liquids.rs `steps_into_burning`, the AI's);
///  - at `from`, if its own radius is over 0.7 (most of the mp maps' start points: 0.75 or 1), the
///    walk's corner corridor on to `to` clear (`nav::held_for_good`), or a route through it would be
///    held there for good;
///  - with `body` (the patch's links, the walk grid's and those of Reloaded's own walk points; the
///    prune tests the data's without it): the walker's body steered to `to` and moved as the movement
///    moves a character, its sweep against the walls and its step up clear of them, and no step up
///    bringing a wall within its radius (#986) (`body_walk`).
///
/// `objects` (the level's) name what a ray meets, for the log. `whose`: the floor the ground and the body are followed on.
fn walkable(a: &world::Arena, objects: &[bf_viewer::bf::level::Placement], from: &nav::Node, to: &nav::Node, body: bool, whose: Floor) -> Result<(), String> {
    let grace = GRAPH_GRACE;
    let (Some(fa), Some(fb)) = (point_floor(a, from, grace), point_floor(a, to, grace)) else {
        return Err("no floor under an end".into());
    };
    let over = |n: &nav::Node, f: f32| n.kind != nav::kind::START && n.kind != nav::kind::COVER && n.at.y - f > PATCH_END_OVER;
    if over(from, fa) || over(to, fb) {
        return Err(format!("an end in the air ({:.1} and {:.1} m over their floors)", from.at.y - fa, to.at.y - fb));
    }
    let floors = walk(a, (from.at.xz(), fa), (to.at.xz(), fb), grace, whose)?;
    let (n, across) = (floors.len() - 1, to.at.xz() - from.at.xz());
    // (the corridor: straight, then floor to floor where that meets anything)
    let side = Vec2::new(across.y, -across.x).normalize_or_zero() * BODY_RADIUS;
    let (off, up) = (Vec3::new(side.x, 0.0, side.y), Vec3::Y * (PATCH_HEAD - PATCH_LIFT));
    let blocked = |p: Vec3, q: Vec3| {
        [("its middle", p, q), ("its left side", p + off, q + off), ("its right side", p - off, q - off), ("its middle at head height", p + up, q + up)].into_iter()
            .find(|&(_, p, q)| !clear(Some(a), p, q, p.distance(q) + 0.1))
            .map(|(what, p, q)| (what, a.ray_kind(p, (q - p).normalize_or_zero(), p.distance(q))))
    };
    let lifted = |&(at, f): &(Vec2, f32)| Vec3::new(at.x, f + PATCH_LIFT, at.y);
    if blocked(lifted(&floors[0]), lifted(&floors[n])).is_some() {
        if let Some(((what, hit), at)) = floors.windows(2).find_map(|w| blocked(lifted(&w[0]), lifted(&w[1])).map(|b| (b, w[0].0))) {
            return Err(format!("the corridor is blocked: {what} meets {}, at ({:.1}, {:.1})", met(objects, hit), at.x, at.y));
        }
    }
    probes_quiet(a, &floors, across)?;
    // (a start with its own radius over 0.7, as most of the mp maps' start points have: the walk's
    // corner rule would hold a route there for good, `nav::held_for_good`)
    let ray = |p: Vec3, q: Vec3, max: f32| clear(Some(a), p, q, max);
    if nav::held_for_good(from, to, &ray) {
        return Err(format!("the corner rule would hold a walk for good at its start, with its own radius {:.2} (FUN_00026a50's corridor, 0.8 m \
                            either side, is blocked)", from.radius));
    }
    if body {
        body_walk(a, objects, (from.at.xz(), fa), (to.at.xz(), fb), grace, true, whose, None, RISES).1?;
    }
    Ok(())
}

/// The patch's ground tests of a way walked (#850, `walkable`; #915, `ground_way`) after the walk
/// itself (`walk`): along `floors` (the walk's, every LEDGE_PROBE[0] from end to end, `across` the
/// way), the AI's drop probe (play.rs `ledge_ahead`, FUN_00115b00's numbers) quiet at each floor
/// the way goes, where its three probes fall on the way (from the floors at least its reach short of
/// the end), and no step into a liquid that burns (play_liquids.rs `steps_into_burning`, the AI's).
fn probes_quiet(a: &world::Arena, floors: &[(Vec2, f32)], across: Vec2) -> Result<(), String> {
    let n = floors.len().saturating_sub(1).max(1);
    let dir = across.normalize_or_zero();
    let (span, reach) = (across.length(), LEDGE_PROBE[LEDGE_PROBE.len() - 1]);
    for (i, &(at, feet)) in floors.iter().enumerate() {
        let s = span * i as f32 / n as f32;
        if s + reach <= span + 1e-3 && ledge_ahead(a, at, dir, feet) {
            return Err(format!("the drop probe, at ({:.1}, {:.1})", at.x, at.y));
        }
    }
    if let Some(w) = floors.windows(2).find(|w| liquids::steps_into_burning(a, w[0].0, w[0].1, w[1].0)) {
        return Err(format!("a liquid that burns, at ({:.1}, {:.1})", w[1].0.x, w[1].0.y));
    }
    Ok(())
}

/// Whether a deathmatch bot standing at `from` (across) with its feet at `feet` can walk the straight
/// way on to the world point `to` on the level's ground, or why not (#915, Reloaded's own; asked by
/// play_routes.rs before the walk's look-ahead skip or its reach of a point, FUN_00026d80, or the
/// plan's first-entry drop, FUN_00041320, sends a bot straight on past a point). Each tests the
/// corridor on for walls alone (the rays at the points' height of FUN_000410a0 and, at a reach,
/// FUN_00026a50), which is the game's rule, and the game's AI never walks an arena's points (there is
/// none in its deathmatch): on main (546043a4) the skip took a bot on mp1's walkway from (8.0, -13.4)
/// past h_f130fd9b at its bend straight at h_e08025c4 (8.4, -5.5), over the walkway's edge, where the
/// drop stop held it 3 s (`BF_BOTS_SEED=2`, 152.27 s), and took mp6's Edward Kingman from h_1c669d53
/// past h_1092c3cb across the 59-degree slide surface the patch refused start_point3's link over, 6 m
/// down it (seed 2, 59.73 s); the drop took mp1's Ugly Mutant from beside its own point h_fc0b6b5c
/// straight at h_efb3465b, up a 0.6 m step onto the ramp's side, and it ran 15 m along the ramp's foot
/// (seed 1, 124.33 s). The test is the patch's of a link (`walkable`) from where the bot stands, less
/// what the walk tests itself (the corridor, and the corner rule at a start) and the ends' heights: a
/// floor under the point (`point_floor`), the ground walked from the feet to it (`walk`: no step up a
/// character can't take, no drop past LEDGE_PROBE_DROP, no slide surface that takes it down, the walk
/// ending on the point's floor) and the drop probe and the liquids along it (`probes_quiet`).
/// (#943) At its start they're asked from the feet, as the stop asks them there (play.rs's ground loop), and not
/// from the floor under its middle, which is lower where the ledge grace holds it up on a rim: mp2's Supermutant
/// (`BF_BOTS_SEED=8`) stood so on the plateau's edge at (11.5, 50.4), its feet at 45.5 and the ground under its middle at 43.3, sloping
/// down: a hop, and quiet probes, from down there, and a drop from up on the rim, where the stop held it 2.5 s.
/// (#944) `whose` floors the way goes along, here and in the body's walk (`body_on`): play_routes.rs `floor_to`.
pub fn ground_way(a: &world::Arena, from: Vec2, feet: f32, to: &nav::Node, grace: f32, whose: Floor) -> Result<(), String> {
    let fb = point_floor(a, to, grace).ok_or_else(|| "no floor under the point".to_string())?;
    let mut floors = walk(a, (from, feet), (to.at.xz(), fb), grace, whose)?;
    floors[0].1 = feet;
    probes_quiet(a, &floors, to.at.xz() - from)
}

/// `ground_way` with the walker's body moved along it as well (#915, Reloaded's own: `body_on`): whether a deathmatch
/// bot's body gets from where it stands, `from` with its feet at `feet`, to the point `to`, or why not. For the picks of a
/// bot's own point (play_routes.rs `walkable_point`, `unreachable_own`), which are rare, and since #920 the walk's
/// look-ahead skip, once a skip (`keep_skipped`, which asks the two apart, to tell which refused it), where the plan's
/// first-entry drop, at every plan, takes `ground_way` alone: on main (546043a4) mp2's Corporal Stout
/// (`BF_BOTS_SEED=1`) dashed into the steep slivers of a rock's collision at (-43.6, 43.1), its own point h_e0bf4ec7
/// behind the rock, and the ground under the rock walks.
pub fn body_way(a: &world::Arena, from: Vec2, feet: f32, to: &nav::Node, grace: f32, whose: Floor) -> Result<(), String> {
    ground_way(a, from, feet, to, grace, whose)?;
    body_on(a, from, feet, to, grace, whose).1
}

/// `body_way` to the place `to` that isn't a world point's (#943, play_routes.rs `leave_edge`): a character's, the bare position
/// a route to him can end at, or the one a walk steps off a teleporter pad to (`nav::Walker::target_now`). The floor is looked
/// for under the place as under a world point.
pub fn body_way_to(a: &world::Arena, from: Vec2, feet: f32, to: Vec3, grace: f32) -> Result<(), String> {
    // (#720: a made map's point has its floor right PATCH_OWN_OVER under it, `point_floor`, and a character's place GROUND under his hips)
    let floor = if a.is_flat() { to.y + GROUND } else { to.y - PATCH_OWN_OVER };
    body_way(a, from, feet, &grid_node(to.xz(), floor), grace, Floor::Under)
}

/// Whether a deathmatch bot's body gets onto the teleporter pad's plate `plate` from where it stands, `from` with its feet at `feet`, steered straight at `to`, the pad's entry in the
/// plate's middle, as the walk steers it there (#944, play_routes.rs `gets_onto`), or why not: `body_way`, but that the plate's box is the end of it and not the middle, which a wall may keep
/// it from. Inside the arch of mp8's pad at (-51.4, -25.8), 0.35 m of floor is left between the plate and the arch's north wall, with no way out but over the plate; from
/// (-49.2, -23.1) there that wall is on the way to the middle, and a body steered at it is on the plate's corner before.
pub fn body_onto(a: &world::Arena, from: Vec2, feet: f32, to: &nav::Node, plate: &nav::Plate, grace: f32, whose: Floor) -> Result<(), String> {
    ground_way(a, from, feet, to, grace, whose)?;
    let fb = point_floor(a, to, grace).ok_or_else(|| "no floor under the point".to_string())?;
    body_walk(a, &[], (from, feet), (to.at.xz(), fb), grace, false, whose, Some(plate), RISES).1
}

/// `body_way` to a place that is no point of the graph (#720, Reloaded's own), the floor at `to`: whether the last of a way off a
/// made map's graph can be walked straight (play_routes.rs `straight_to`, `off_graph`), over ground too steep for the graph which the
/// movement climbs (floors up to 65 degrees, CLIMBS).
pub fn way_to(a: &world::Arena, from: Vec2, feet: f32, to: Vec3, grace: f32) -> Result<(), String> {
    let to = grid_node(to.xz(), to.y);
    ground_way(a, from, feet, &to, grace, Floor::Under)?;
    let fb = point_floor(a, &to, grace).ok_or_else(|| "no floor under it".to_string())?;
    body_walk(a, &[], (from, feet), (to.at.xz(), fb), grace, false, Floor::Under, None, CLIMBS).1
}

/// `way_to` from a point of the graph, the floor under it.
pub fn way_from(a: &world::Arena, from: &nav::Node, to: Vec3, grace: f32) -> Result<(), String> {
    let feet = point_floor(a, from, grace).ok_or_else(|| "no floor under the point".to_string())?;
    way_to(a, from.at.xz(), feet, to, grace)
}

/// A deathmatch bot's body steered straight at the point `to` from where it stands, `from` with its feet at `feet`: how far
/// (m, in all) the walls held it short on the way, and whether it gets there, or why not: `body_walk` alone, the patch's
/// test of its own links less the rule on a step up near a wall (#986), so what the movement would do (`body_way`; #920,
/// play_routes.rs `hold_to_link`, asked as the walk turns at a point).
pub fn body_on(a: &world::Arena, from: Vec2, feet: f32, to: &nav::Node, grace: f32, whose: Floor) -> (f32, Result<(), String>) {
    match point_floor(a, to, grace) {
        Some(fb) => body_walk(a, &[], (from, feet), (to.at.xz(), fb), grace, false, whose, None, RISES),
        None => (0.0, Err("no floor under the point".to_string())),
    }
}

/// Whether a deathmatch bot's body gets from where it stands, `from` with its feet at `feet`, straight to each of the places `by` in turn, each on the
/// ground its way comes to (#944, play_routes.rs `round_plate`: the corners of a way round a teleporter pad's plate): the ground followed (`follow`)
/// and its body moved along it (`body_walk`), as `body_way` has them for a point. And each a place its body can stand at (`Arena::clear`): `body_walk` counts it as there
/// within nav::CORNER_RADIUS, but the walk goes for the place itself. mp7's Brutus, put behind the pad at (-5.8, -5.5), ran 2.5 s at the pillar a corner stood in.
pub fn body_by(a: &world::Arena, from: Vec2, feet: f32, by: &[Vec3], grace: f32) -> bool {
    let (mut at, mut feet) = (from, feet);
    by.iter().all(|p| {
        let Ok((_, floor)) = follow(a, (at, feet), p.xz(), feet, grace, Floor::Bot) else { return false };
        let there = a.clear(p.xz(), BODY_RADIUS, floor, floor + BODY_HEIGHT, STEP_UP, world::Mover::Ai)
            && body_walk(a, &[], (at, feet), (p.xz(), floor), grace, false, Floor::Bot, None, RISES).1.is_ok();
        (at, feet) = (p.xz(), floor);
        there
    })
}

/// `body_on` from the point `from` itself, the floor under it, to the point `to`: how far the walls held the body short on
/// the link between them, or None where it doesn't get there (#920, play_routes.rs `hold_to_link`). That walk is the
/// patch's test of the link less the rule on a step up near a wall (#986).
pub fn body_link(a: &world::Arena, from: &nav::Node, to: &nav::Node, grace: f32, whose: Floor) -> Option<f32> {
    let (short, there) = body_on(a, from.at.xz(), point_floor(a, from, grace)?, to, grace, whose);
    there.is_ok().then_some(short)
}

/// Whether a deathmatch bot with its feet at `feet` stands on the floor `f` (its height, normal and
/// material: `Arena::floor_at`'s) as on a slide surface that takes it down (#915, Reloaded's own: the
/// drop stop leaves such a bot alone, play.rs `update_player`, as it leaves anyone on a slide-flagged
/// floor, so the slide takes it down): the floor slide-flagged, steep enough that the slide's push
/// goes across (`slides_down`, the patch's test) and no more than a step under the feet. The stop's
/// rule for the others, any slide-flagged floor or a slide's amount building up, let bots off mp1's
/// south-west platform (its rim's floor is slide-flagged and flat, material 0x68: on main, 546043a4,
/// the Shadoon dodged off it at 139.93 s and the Feral Shaman backed off it at 147.13 s, 7 to 8 m
/// down) and off mp6's deck (`BF_BOTS_SEED=1`, 104.87 s: Corporal Stout's run took it onto a
/// 26-degree slide-flagged trim 0.8 m under the deck, and down 5.1 m), with the probe saying a drop.
/// Routes don't cross a slide surface (the patch refuses a link over one), so a bot on one is off its
/// way.
pub fn on_slide(f: (f32, Vec3, u8), feet: f32) -> bool {
    world::Arena::slides(f.2) && slides_down(f.1) && feet - f.0 <= STEP_UP
}

/// How far (m) the patch's test moves the walker's body in a step (`body_walk`): half LEDGE_PROBE[0],
/// the walk's own spacing (`walk`). Reloaded's own.
const PATCH_STEP: f32 = 0.2;

/// How much a made map's floor may rise or fall over each metre of what is left of the way where the walker's body gets there
/// (`body_walk`, #720): on a link of its graph what a floor of 45 degrees does, its steepest...
const RISES: f32 = 1.0;
/// ...and on the way to a place off the graph (`way_to`) what one of 65 degrees does, the steepest the movement climbs (the tangent
/// of the angle whose cosine is arena.rs FLOOR_NORMAL).
const CLIMBS: f32 = 2.1445;

/// Whether the walker's body gets from `from` to `to` (#850, the patch's test, `walkable`), or why it
/// doesn't, and before it how far (m, in all) the walls held its steps short till then (#920,
/// `body_on`). It's steered straight at `to` a PATCH_STEP at a time, as the route walk steers, and moved as the
/// movement moves a character: each step swept level against the walls (`Arena::move_body`, its
/// walls from STEP_UP over the feet to BODY_HEIGHT, as play.rs `walls` sweeps every character's move,
/// after FUN_00153810's sweep), the feet then put on the floor there (`Floor::at`, `whose`: the AI's
/// from STEP_UP over them, with the ledge grace), and a step up taken only where the body
/// rises clear of the walls (`Arena::clear`, play.rs's ground loop's hold, #285, which puts a
/// character back where it stood: the whole step held short). It gets there
/// within nav::CORNER_RADIUS (0.6 m, the least radius a walk takes a point at) on the far end's
/// floor (within STEP_UP of it); it doesn't get there when a step makes no headway (held), it walks
/// off more than LEDGE_PROBE_DROP (2.75 m, where the AI's drop probe stops it) or onto no floor, a
/// step up would raise it into a wall, or it hasn't arrived in three times the steps the way takes
/// (sliding along a wall). The walk's floors and its corridor's rays follow the straight line and
/// miss walls the body meets beside it: on mp2's ramp the route test's character was held by its
/// collision's steep slivers going up links the rest of the test passed (BF_HELD_LOG: "held ...
/// short ... by body 3 (object 44)", at (-18.9, 14.9) and (-19.5, 12.2)), and slid along them down
/// the slope to the west, where it stood for good. Reloaded's own: the game sweeps a capsule up the
/// slope with the move (FUN_0012cd10), and its routes have no such test.
///
/// The link tests ask one thing more (`keep_radius`, #986): no step up may bring a wall within the
/// body's whole radius, nearer than it was before the step (`Arena::rises_into`). The movement lets a
/// climbing body 5 cm into a wall (CLIMB_SLACK), and where a step up would put it further in, it
/// takes the whole step back: the level sweep didn't meet the wall, so nothing slides it past. mp4's
/// grid link from (12, -12) up the bank to (8, -8) goes under a blocker of object 54 whose face comes
/// down over the bank, at most 4.3 cm inside the body's radius on the link's own line (asked every
/// 2 cm by a temporary diagnostic, not in the repository) and 1.1 cm at the walk's own steps, within
/// that slack, so the link passed before this rule; a walker some 5 cm off the line was held there for
/// good, about (10.3, -10.3). The bots' own checks as they walk (`body_on`) don't ask this: they ask
/// what the movement would do.
///
/// They ask one thing in turn that the links don't (#943): a step the walls turned isn't taken where it goes at a drop, as
/// the stop at an edge takes it back (play.rs's ground loop, `bot_edge`), all but what that lets the body slide along
/// the edge (`ledge_slide`). The straight line's own probes are `probes_quiet`'s. Before (db880acb) mp6's Sgt. Gonzales
/// (`BF_BOTS_SEED=4`, from 101.00 s) dashed 1.5 s at the wall beside him on the walkway's edge at (27.6, 12.1), which turned
/// his steps out over it, till #869's rule put him on, and without this his way on read as walkable.
///
/// With `till`, a teleporter pad's plate, it's there as soon as it's on that (#944, `body_onto`), however far from `to`.
/// `rises`: RISES, or CLIMBS to a place off a made map's graph (#720).
fn body_walk(a: &world::Arena, objects: &[bf_viewer::bf::level::Placement], (from, fa): (Vec2, f32), (to, fb): (Vec2, f32), ring: f32, keep_radius: bool, whose: Floor,
             till: Option<&nav::Plate>, rises: f32) -> (f32, Result<(), String>) {
    let who = world::Mover::Ai;
    let (mut at, mut feet, mut short) = (from, fa, 0.0);
    let steps = 3 * (from.distance(to) / PATCH_STEP).ceil() as usize + 10;
    for _ in 0..steps {
        let left = to - at;
        if till.is_some_and(|plate| plate.holds(Vec3::new(at.x, feet - GROUND, at.y))) {
            return (short, Ok(()));
        }
        if left.length() <= nav::CORNER_RADIUS {
            // (#720: on a made map with what its floor may rise over what's left of the way, which `walk` followed to its end)
            let slope = if a.is_flat() { rises * left.length() } else { 0.0 };
            if (feet - fb).abs() > STEP_UP + slope {
                return (short, Err(format!("the body gets there {:.1} m {} the far end's floor", (feet - fb).abs(), if feet < fb { "under" } else { "over" })));
            }
            return (short, Ok(()));
        }
        let want = at + left.normalize() * left.length().min(PATCH_STEP);
        let mut next = a.move_body(at, want, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, None, who);
        let step = next - at;
        let edge = |dir: Vec2| bot_edge(a, at, dir, step.length(), feet, who);
        if !keep_radius && next.distance(want) > 1e-3 && step.length() > 1e-4 && edge(step.normalize()) {
            let Some(to) = ledge_slide(a, at, step, feet, who, edge) else {
                return (short + next.distance(want), Err(format!("the walls turn the body at a drop, at ({:.1}, {:.1})", at.x, at.y)));
            };
            next = to;
        }
        short += next.distance(want);
        if next.distance(at) < 0.1 * at.distance(want) {
            let by = a.holding(next, Some(want), BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, None, who);
            let by = by.first().map_or("nothing it touches".to_string(), |&b| body_label(objects, a.body_kind(b)));
            return (short, Err(format!("the body is held on the way by {by}, at ({:.1}, {:.1})", next.x, next.y)));
        }
        let Some((g, _, _)) = whose.at(a, next, feet, ring) else {
            return (short, Err(format!("the body walks onto no floor, at ({:.1}, {:.1})", next.x, next.y)));
        };
        if feet - g > LEDGE_PROBE_DROP {
            return (short, Err(format!("the body walks off a drop of {:.1} m, at ({:.1}, {:.1})", feet - g, next.x, next.y)));
        }
        if g > feet + 1e-3 && !a.clear(next, BODY_RADIUS, g, g + BODY_HEIGHT, STEP_UP, who) {
            return (short + next.distance(at), Err(format!("a step up {:.2} m would raise the body into a wall, at ({:.1}, {:.1})", g - feet, next.x, next.y)));
        }
        if g > feet + 1e-3 && keep_radius && a.rises_into((at, feet), (next, g), BODY_RADIUS, BODY_HEIGHT, STEP_UP, who) {
            return (short + next.distance(at), Err(format!("a step up {:.2} m would bring a wall within the body's radius, at ({:.1}, {:.1})", g - feet, next.x, next.y)));
        }
        (at, feet) = (next, g);
    }
    (short, Err(format!("the body doesn't get there: it slides along a wall, {:.1} m from it at ({:.1}, {:.1})", at.distance(to), at.x, at.y)))
}

/// The ground walked from `from` to `to` (#850, the patch's test, `walkable`), each a place and the
/// floor there, as the movement follows it: the floor every half LEDGE_PROBE[0] (0.2 m) found from
/// STEP_UP (0.5 m) over the feet (`Arena::floor_at` for the AI: nothing steeper than 65 degrees, the
/// game's ground, cos 65 at 0x30c440, so a slope up to that rises 0.43 m in a sample and is walked;
/// a ledge over STEP_UP isn't found from below), else the ledge grace's (`grace`), and no more than
/// LEDGE_PROBE_DROP (2.75 m) under the feet, the most the AI's drop probe walks off (FUN_00115b00's
/// numbers; a fall hurts only past 5 m, FALL_HURT): the way back up such a drop is another link,
/// which the test refuses. None a slide surface steep enough to take a character down it
/// (`slides_down`): mp7's 19.4 m link up to its east raised floor crossed a 61-degree lip of one at
/// its foot, and the walk slid back off it for good. The walk ends on the far end's floor, within
/// STEP_UP of it (not under a point on a rock or a walkway). Its floors every LEDGE_PROBE[0] (0.4 m),
/// from `from` to `to`, or why not. It follows the feet as the movement does, where the first
/// version looked for each floor from over the straight line between the ends' floors: that took a
/// floor under a walkway the walker would stay on, and refused a slope that bends, whose ground
/// rose over the line.
fn walk(a: &world::Arena, (from, fa): (Vec2, f32), (to, fb): (Vec2, f32), ring: f32, whose: Floor) -> Result<Vec<(Vec2, f32)>, String> {
    let (floors, feet) = follow(a, (from, fa), to, fa.max(fb), ring, whose)?;
    if (feet - fb).abs() > STEP_UP {
        return Err(format!("the walk ends {:.1} m {} the far end's floor", (feet - fb).abs(), if feet < fb { "under" } else { "over" }));
    }
    Ok(floors)
}

/// The ground followed from `from` (its floor `fa`) to `to` as the movement follows it (`walk`'s, #850:
/// a floor every 0.2 m from STEP_UP over the feet, with the ledge grace, `whose` (`Floor`), no drop past
/// LEDGE_PROBE_DROP, no slide surface that takes a walker down): the floors every LEDGE_PROBE[0], and
/// where the feet are at `to`, or why the ground has no way there. `high` is how high a floor met on
/// the way is looked for to tell a step from a drop, for the why (`walk`: the higher end's floor).
/// Since #851 the walk grid asks it where a walk from a point lands on the next node (`ground_grid`).
fn follow(a: &world::Arena, (from, fa): (Vec2, f32), to: Vec2, high: f32, ring: f32, whose: Floor) -> Result<(Vec<(Vec2, f32)>, f32), String> {
    let across = to - from;
    let n = (across.length() / LEDGE_PROBE[0]).ceil().max(1.0) as usize;
    let mut floors: Vec<(Vec2, f32)> = Vec::with_capacity(n + 1);
    let mut feet = fa;
    for k in 0..=2 * n {
        let at = from + across * (k as f32 / (2 * n) as f32);
        let top = feet + STEP_UP;
        let found = whose.at(a, at, feet, ring);
        let Some((f, normal, material)) = found.filter(|f| feet - f.0 <= LEDGE_PROBE_DROP) else {
            // (why: the ground more than a step up, a drop, or nothing)
            let high = a.floor_at(at.x, at.y, high + STEP_UP, world::Mover::Ai).map(|f| f.0).filter(|&g| g > top);
            return Err(match (high, found) {
                (Some(g), _) => format!("a step of {:.1} m on the way, at ({:.1}, {:.1})", g - feet, at.x, at.y),
                (None, Some((f, _, _))) => format!("a drop of {:.1} m on the way, at ({:.1}, {:.1})", feet - f, at.x, at.y),
                (None, None) => format!("no floor on the way, at ({:.1}, {:.1})", at.x, at.y),
            });
        };
        if world::Arena::slides(material) && slides_down(normal) {
            return Err(format!("a slide surface of {:.0} degrees on the way, at ({:.1}, {:.1})", normal.y.clamp(-1.0, 1.0).acos().to_degrees(), at.x, at.y));
        }
        feet = f;
        if k % 2 == 0 {
            floors.push((at, f));
        }
    }
    Ok((floors, feet))
}

/// The floor under a character the AI steers at `at` with its feet at `feet`, as the patch's test walks (`follow`,
/// `body_walk`, by `Floor::Under`): on a level `Arena::floor_at`'s from STEP_UP over the feet, else the ledge grace's (`grace`,
/// `ring` m); on a made map, as the ground loop has it there (#720), the grace's before a fall too (play.rs `bot_ground`).
fn held_up(a: &world::Arena, at: Vec2, feet: f32, ring: f32) -> Option<(f32, Vec3, u8)> {
    if a.is_flat() {
        return bot_ground(a, at.x, at.y, feet, ring, world::Mover::Ai);
    }
    let top = feet + STEP_UP;
    a.floor_at(at.x, at.y, top, world::Mover::Ai).or_else(|| grace(a, at, feet, top, ring))
}

/// The floor that holds a character up at `at` where `Arena::floor_at` finds none under its middle
/// (#850, the patch's test, `walkable`): the movement's ledge grace (play.rs, FUN_0012b950's capsule
/// of LEDGE_GRACE x the type's radius, `ring` m: a bot's own, or the graph's `GRAPH_GRACE`, #870), the
/// lowest floor no higher than `top` at eight points that far round it, no more than GRACE_DROP under `feet` (f32::MIN at an end, where no walk came from). The arenas'
/// ground has places `floor_at` finds nothing on, in lines, seams of its collision: on a 0.5 m grid
/// of mp2's ground, a row of four along z 26.3 at x -17.6 to -16.1 (the ground at 35.0-35.4 m round
/// it) and a diagonal one from (-34.1, 20.3) to (-31.6, 21.8). The test walks with the grace as
/// play.rs gives it to every character since #854 (the ground loop's `here` and `floor`), so a
/// character the AI steers walks a seam the test passes (viewer/docs/nav/ledge-stop.md).
fn grace(a: &world::Arena, at: Vec2, feet: f32, top: f32, ring: f32) -> Option<(f32, Vec3, u8)> {
    a.floor_around(at.x, at.y, ring, feet - GRACE_DROP, top, world::Mover::Ai)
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
pub fn slides_down(n: Vec3) -> bool {
    let (c, s) = (n.y.clamp(-1.0, 1.0), (1.0 - n.y * n.y).max(0.0).sqrt());
    let push = (1.0 - c) * SLIDE_PUSH;
    let (across, down) = (push * c, push * s - SLIDE_DOWN);
    across >= SLIDE_BLOCKED * across.hypot(down)
}

/// What a ray of the patch's corridor met (`Arena::ray_kind`: how far along, and what), for its
/// log: the terrain, a placed object (its name and type, `Level::objects`), a blocker or a hinter
/// (of an object, if part of one).
fn met(objects: &[bf_viewer::bf::level::Placement], hit: Option<(f32, world::BodyKind)>) -> String {
    let Some((d, k)) = hit else { return "something".into() };
    format!("{} {d:.1} m along", body_label(objects, k))
}

/// A collision body for the patch's log (`met`, `body_walk`): the terrain, a placed object (its
/// name and type, `Level::objects`), a blocker or a hinter (of an object, if part of one).
fn body_label(objects: &[bf_viewer::bf::level::Placement], k: world::BodyKind) -> String {
    let name = |o: u32| objects.get(o as usize).map_or(format!("#{o}"), |o| format!("h_{:08x} (type h_{:08x})", o.name, o.kind));
    match k {
        world::BodyKind::Terrain => "the terrain".to_string(),
        world::BodyKind::Object(o) => format!("the object {}", name(o)),
        world::BodyKind::Blocker(o) => o.map_or("a blocker".to_string(), |o| format!("a blocker of {}", name(o))),
        world::BodyKind::Hinter(o) => o.map_or("a hinter".to_string(), |o| format!("a hinter of {}", name(o))),
        world::BodyKind::Other => "something".to_string(),
    }
}

/// A teleporter pad's plate on a level (#858, `pad_plates`): its name, its transform, its box as the
/// walk sees it (`nav::Plate`: the transform turned back, the box's frame, and its half-extents grown
/// by a body's radius, BODY_RADIUS, the detectors' cylinder's: play_triggers.rs `inside`), and the
/// world-point its warp puts whoever steps on it at (by name).
struct PadPlate {
    name: u32,
    at: Mat4,
    plate: nav::Plate,
    to: u32,
}

impl PadPlate {
    /// Whether `p` is in the plate's box grown by a body's radius (`nav::Plate::holds`), where a
    /// character standing with its middle there is in the plate.
    fn holds(&self, p: Vec3) -> bool {
        self.plate.holds(p)
    }
}

/// Whether a plate detector's filter lets every character in (#858's review): what
/// play_triggers.rs `passes` (FUN_001fb980) gives for a character of any team, type or player: no
/// team asked for (-1), no squad, other or human player's test, no named objects or types, and not
/// "any character" turned over (h_115c7b01 with h_ebfd2b20, which lets none in). Every arena's pad
/// plates' filters are such (BF_ROUTE_LOG's pad lines say so of any that isn't).
fn lets_everyone_in(f: &bf_viewer::bf::triggers::Filter) -> bool {
    f.alignment == -1 && !f.squad_types && !f.other_types && !f.human && f.objects.is_empty() && f.object_types.is_empty() && !(f.characters && f.invert)
}

/// The teleporter pads among a level's triggers (#858): each plate detector (its own class, not a
/// damage plate) that sends to a subject relay without h_f49c30af (the binding undone after the
/// event, H_RELAY 0x201310) that sends to a warp-trigger answering ENTER_DETECTOR with OPERATE and
/// naming a world-point: the chain that warps whoever steps on the plate there (play_triggers.rs
/// `warp`, FUN_00200480; viewer/docs/triggers/subject-relays.md). Every arena's pads are such, two
/// to a pair (each plate's relay or a router also disables the pair's plate, which keeps its
/// occupant silently till it leaves: no warp back): mp1, mp2, mp6, mp7 and mp8 four or six, mp3
/// eight; mp4 has none. In the level's order; and since #858's review, apart, the chains whose
/// plate isn't on at the start or doesn't let every character in (`lets_everyone_in`), by name
/// with why: the walk graph has no pad for them (a bot may never be warped there). The data has
/// none such.
fn pad_plates(triggers: &[bf_viewer::bf::triggers::Trigger]) -> (Vec<PadPlate>, Vec<(u32, &'static str)>) {
    use bf_viewer::bf::triggers::{act, sig, Class, Volume, H_RELAY};
    let by: std::collections::HashMap<u32, &bf_viewer::bf::triggers::Trigger> = triggers.iter().map(|t| (t.name, t)).collect();
    let warp_point = |w: &bf_viewer::bf::triggers::Trigger| {
        (w.tag == h("warp-trigger") && w.entries.iter().any(|e| e.signal == sig::ENTER_DETECTOR && e.action == act::OPERATE))
            .then(|| w.element.attr(h("world-point")).and_then(|v| v.as_hash()).filter(|&n| n != h("") && n != 0)).flatten()
    };
    let mut left = vec![];
    let plates = triggers.iter().filter(|t| t.tag == h("plate-detector")).filter_map(|t| {
        let (Class::Detector { volume: Volume::Plate(size), filter, .. }, Some(at)) = (&t.class, t.transform) else { return None };
        let to = t.targets.iter().filter_map(|r| by.get(r)).filter(|r| r.tag == H_RELAY && matches!(r.class, Class::Relay { keep: false }))
            .flat_map(|r| r.targets.iter()).filter_map(|w| by.get(w)).find_map(|w| warp_point(w))?;
        let why = if !t.enabled { Some("its plate is off at the start") } else if !lets_everyone_in(filter) { Some("its plate's filter doesn't let every character in") } else { None };
        if let Some(why) = why {
            left.push((t.name, why));
            return None;
        }
        Some(PadPlate { name: t.name, at, plate: nav::Plate { inv: at.inverse(), half: *size + Vec3::splat(BODY_RADIUS) }, to })
    }).collect();
    (plates, left)
}

/// The graph's point on a pad's plate (#858): the point in the plate's box (`PadPlate::holds`)
/// nearest its middle, one of the level's (each arena's plates hold one each, a direction point
/// 0.5-1.9 m over the plate's floor, the landing of the pair's warp). None for a plate that holds
/// none.
fn pad_point(g: &Graph, plate: &PadPlate, level_points: usize) -> Option<u32> {
    let mid = plate.at.w_axis.truncate();
    (0..level_points.min(g.nodes.len())).filter(|&i| nav::joins(&g.nodes[i]) && plate.holds(g.nodes[i].at))
        .min_by(|&a, &b| g.nodes[a].at.distance(mid).total_cmp(&g.nodes[b].at.distance(mid))).map(|i| i as u32)
}

/// The pad's plate a link from `from` to `to` crosses (#858, Reloaded's own: the prune's and the
/// patch's test, before `walkable`): one that holds a place on the straight line between the two
/// points (`nav::Plate::crosses`, a look every nav::PLATE_STEP), other than the plates `from` and
/// `to` stand on (`own`: the plate of each pad's point, by name; the walks onto a pad and off it are
/// the graph's ways to its warp): a walk across it would be warped off the link. None for a link
/// that crosses none. (The walk's own lines from the character, the plan's first-entry drop and
/// the walk's skip and corner rule, are kept off the plates by `Graph::crosses_plate`.)
fn crossed_plate<'a>(plates: &'a [PadPlate], own: &std::collections::HashMap<u32, usize>, from: &nav::Node, to: &nav::Node) -> Option<&'a PadPlate> {
    let (a, b) = (own.get(&from.name).copied(), own.get(&to.name).copied());
    plates.iter().enumerate().filter(|&(k, _)| Some(k) != a && Some(k) != b).find(|(_, p)| p.plate.crosses(from.at, to.at)).map(|(_, p)| p)
}

/// A deathmatch arena's graph patched (#850): Reloaded's own walk points for `map` added with their
/// links both ways (`OWN_POINTS`), then `Graph::prune` and `Graph::patch`, each with `walkable` on the
/// level's collision: the prune's for the data's links without the body's walk (`body_walk`: with
/// it, it left out 10 more of the seven arenas' data links and kept every start point where it
/// was), for Reloaded's own links and the patch's with it; and with
/// BF_ROUTE_LOG what it did: each link it left out and why (a link left out both ways for one reason
/// on one line), with a count by why; the own points and their links; the components before, each
/// link added, which ways and whether between two pieces off the big component, what it couldn't
/// join and why, and the graph after (with BF_ROUTE_LOG=2 every link it refused too). The level's
/// data isn't changed, only this graph. Where the data has no walk graph for the patch to join
/// (`Graph::walk_graph`: mp4, #851), one is made from the ground after the prune and before the
/// patch (`ground_grid`, `push_grid`; its links tested as they're made, so the prune doesn't test
/// them again), and logged (`log_grid`). Since #858 the teleporter pads (`pad_plates`): the data's
/// links between two pads' points taken out before the prune (no walk), every link across a pad's
/// plate refused by the prune and the patch (`crossed_plate`), and the pads' entries and warps put
/// in after the patch (`Graph::add_pads`), which so joins the pieces on foot as it did before #858
/// and leaves the rest to the warps; logged (`log_pads`).
/// The doors' leaves are open while it tests, and as they were after (`Doors`): the arena's doors
/// open as a match starts or as someone comes to them, and the map starts with them shut. Only
/// mp8 has any: ten open at FIRST_UPDATE (their anim-triggers' signal 13), four from the
/// plate-detectors before them (signals 50 and 42, through routers); two of the ten stand 1.6 m
/// from start_point6 and start_point7, eight in two rows of four (x -34.5 and x 25-29).
fn patch_arena(g: &mut Graph, map: &str, objects: &[bf_viewer::bf::level::Placement], triggers: &[bf_viewer::bf::triggers::Trigger], doors: Option<&Doors>,
               log: bool) {
    let Some(a) = world::arena() else { return };
    let level = std::env::var("BF_ROUTE_LOG").ok().map_or(0, |v| v.trim().parse().unwrap_or(1));
    let sizes = |s: &[usize]| s.iter().take(8).map(|n| n.to_string()).collect::<Vec<_>>().join(", ") + if s.len() > 8 { ", ..." } else { "" };
    // (mp4: its data has no walk graph, so one is made from its ground after the prune, #851)
    let ground = !g.walk_graph();
    let was: Vec<bool> = doors.map_or(vec![], |d| d.list.iter().map(|s| s.open()).collect());
    for i in 0..was.len() {
        a.set_door_open(i, true);
    }
    let clock = std::time::Instant::now();
    let data = (g.nodes.iter().filter(|n| nav::joins(n)).map(|n| n.links.iter().filter(|&&k| nav::joins(&g.nodes[k as usize])).count()).sum::<usize>(),
                g.components().1);
    let level_points = g.nodes.len();
    let own: Vec<(String, u32)> = own_points(map).iter().map(|(name, p)| (name.clone(), g.push(p))).collect();
    // (their links both ways: `push` makes each one way, as the level's are read)
    for &(_, i) in &own {
        for j in g.nodes[i as usize].links.clone() {
            if !g.nodes[j as usize].links.contains(&i) {
                g.nodes[j as usize].links.push(i);
            }
        }
    }
    // (#858: the teleporter pads, their plates and points; the data's link from each pad's point to
    // where its warp goes taken out, no walk (the prune left them out as one before #858), and
    // whether the data had it kept: the pads go in after the patch, `Graph::add_pads`, with their
    // warps in its place)
    let (plates, not_pads) = pad_plates(triggers);
    let found: Vec<(usize, u32, u32)> = plates.iter().enumerate().filter_map(|(k, p)| Some((k, pad_point(g, p, level_points)?, g.find(p.to)?))).collect();
    let had: Vec<bool> = found.iter().map(|&(_, point, to)| {
        let links = &mut g.nodes[point as usize].links;
        let had = links.contains(&to);
        links.retain(|&k| k != to);
        had
    }).collect();
    // (the plate each pad's point stands on, by name, for the crossing test)
    let on_plate: std::collections::HashMap<u32, usize> = found.iter().map(|&(k, point, _)| (g.nodes[point as usize].name, k)).collect();
    let crossing = |from: &nav::Node, to: &nav::Node| crossed_plate(&plates, &on_plate, from, to)
        .map(|p| format!("a teleporter pad's plate on the way (h_{:08x}'s), which would warp the walker off the link (#858)", p.name));
    // (the data's links tested without the body's walk, Reloaded's own with it: `walkable`)
    let mine: std::collections::HashSet<u32> = own.iter().map(|&(_, i)| g.nodes[i as usize].name).collect();
    let dropped = g.prune(|from, to| match crossing(from, to) {
        Some(why) => Err(why),
        None => walkable(&a, objects, from, to, mine.contains(&from.name) || mine.contains(&to.name), Floor::Under),
    });
    let own_links: Vec<Vec<u32>> = own.iter().map(|&(_, i)| g.nodes[i as usize].links.clone()).collect();
    // (the walk grid, its links tested as it's made: after the prune, which would test them again)
    let grid_clock = std::time::Instant::now();
    let grid = ground.then(|| ground_grid(&a, objects, g)).flatten().map(|grid| {
        let first = g.nodes.len();
        let names = push_grid(g, map, &grid);
        (grid, names, first)
    });
    let grid_ms = grid_clock.elapsed().as_secs_f64() * 1e3;
    let p = g.patch(|from, to| match crossing(from, to) {
        Some(why) => Err(why),
        None => walkable(&a, objects, from, to, true, Floor::Under),
    });
    // (#858: the pads after the patch, which joins the pieces on foot alone, as before #858: each
    // pad's entry, named reloaded_<map>_pad_<n>, and every link into its point made its entry's)
    let pad_names: Vec<String> = (1..=found.len()).map(|n| format!("reloaded_{map}_pad_{n}")).collect();
    let pads = g.add_pads(&found.iter().zip(&pad_names).zip(&had)
        .map(|((&(k, point, to), name), &had)| nav::NewPad { point, to, name: h(name), had, plate: plates[k].plate }).collect::<Vec<_>>());
    // (#944: and the points beside a pad that only its plate joined, joined again on foot past it; a corner of the way stands on the ground
    // that goes on from the pad's own)
    let round_name = |n: usize| format!("reloaded_{map}_round_{n}");
    let middles: std::collections::HashMap<u32, (Vec2, f32)> = pads.iter()
        .filter_map(|p| Some((p.entry, (g.nodes[p.point as usize].at.xz(), point_floor(&a, &g.nodes[p.point as usize], GRAPH_GRACE)?)))).collect();
    let rounds = g.round_pads(|pad, at| {
        let &(middle, floor) = middles.get(&pad.entry)?;
        follow(&a, (middle, floor), at.xz(), floor, GRAPH_GRACE, Floor::Bot).ok().map(|(_, floor)| grid_node(at.xz(), floor))
    }, |n| h(&round_name(n)), |from, to| match crossing(from, to) {
        Some(why) => Err(why),
        None => walkable(&a, objects, from, to, true, Floor::Bot),
    });
    for (i, &open) in was.iter().enumerate() {
        a.set_door_open(i, open);
    }
    let ms = clock.elapsed().as_secs_f64() * 1e3;
    if !log {
        return;
    }
    // (the names of Reloaded's own points by hash, for the lines: the own walk points', the pads'
    // entries, the grid's)
    let names: std::collections::HashMap<u32, String> = own.iter().map(|(name, _)| (h(name), name.clone()))
        .chain(pad_names.iter().map(|name| (h(name), name.clone())))
        .chain((1..=4 * pads.len()).map(|n| (h(&round_name(n)), round_name(n))))
        .chain(grid.iter().flat_map(|(_, n, _)| n.iter().cloned())).collect();
    // (the data's links left out, counted by why, its numbers and places left out of the count
    // ("a drop of 3.1 m" counts as "a drop"); each on a line, a link left out both ways for one
    // reason on one)
    let mut why: std::collections::BTreeMap<&str, usize> = Default::default();
    for d in &dropped {
        let w = d.why.split(|c: char| c.is_ascii_digit() || matches!(c, ',' | '(' | ':')).next().unwrap_or("").trim();
        *why.entry(w.strip_suffix(" of").unwrap_or(w)).or_default() += 1;
    }
    let why: Vec<String> = why.iter().map(|(w, n)| format!("{n} {w}")).collect();
    println!("route patch (#850, Reloaded's own, the game's AI never walks a deathmatch arena): the data's {} links between its points, one way each ({} components: {}); \
              {} of them left out, as the walk test refuses them ({})", data.0, data.1.len(), sizes(&data.1), dropped.len(), why.join(", "));
    let gone: std::collections::HashMap<(u32, u32), &str> = dropped.iter().map(|d| ((d.from, d.to), d.why.as_str())).collect();
    let pair = |d: &nav::Dropped| gone.get(&(d.to, d.from)).is_some_and(|&w| w == d.why);
    for d in dropped.iter().filter(|d| !(pair(d) && d.to < d.from)) {
        println!("  x {} {} {}: {:.1} m, {}", point_label(g, d.from, &names), if pair(d) { "<->" } else { "->" }, point_label(g, d.to, &names), d.length, d.why);
    }
    if !own.is_empty() {
        // (each with its own links as the prune left them)
        let linked = |l: &[u32]| l.iter().map(|&j| point_label(g, j, &names).split(" (").next().unwrap_or("").to_string()).collect::<Vec<_>>().join(", ");
        println!("route patch: Reloaded's own walk points (OWN_POINTS, from the floor grid, not the game's), each with its links: {}",
                 own.iter().zip(&own_links).map(|(&(_, i), l)| format!("{} to {}", point_label(g, i, &names), linked(l))).collect::<Vec<_>>().join("; "));
    }
    if ground {
        log_grid(g, grid.as_ref().map(|(grid, _, first)| (grid, *first)), grid_ms, level, &names);
        if p.skipped {
            println!("route patch: no walk graph to join, nothing linked (no terrain to make one from)");
            return;
        }
    }
    let both = p.links.iter().filter(|l| l.out && l.back).count();
    let pieces = p.links.iter().filter(|l| l.pieces).count();
    println!("route patch: {} components then ({}), the big one {} points both ways; {} links added ({both} both ways, {} one way; {pieces} of them \
              between two pieces off the big one) in {} rounds, {} refused; in {ms:.0} ms in all{}",
             p.before.len(), sizes(&p.before), p.big, p.links.len(), p.links.len() - both, p.rounds, p.refusals.len(),
             if pads.is_empty() { "" } else { " (the teleporter pads go in after it, #858, and each link below into a pad's point then goes to the pad's entry)" });
    for l in &p.links {
        let way = match (l.out, l.back) { (true, true) => "<->", (true, false) => "->", _ => "<-" };
        println!("  + {} {way} {}: {:.1} m, round {}{}", point_label(g, l.from, &names), point_label(g, l.to, &names), l.length, l.round,
                 if l.pieces { ", piece to piece" } else { "" });
    }
    if level >= 2 {
        for (from, to, d, why) in &p.refusals {
            let (from, to) = (*from, *to);
            println!("  - {} -> {}: {d:.1} m, {why}", point_label(g, from, &names), point_label(g, to, &names));
        }
    }
    // (#858: what the patch left off and the pads' warps join, counted, not listed)
    let (now, _) = g.strong();
    let by_pads = p.left.iter().filter(|l| now[l.point as usize] == 0).count();
    if by_pads > 0 {
        println!("  left off by the patch but in the big component by the teleporter pads' warps (#858): {by_pads} points");
    }
    for l in p.left.iter().filter(|l| now[l.point as usize] != 0) {
        let near = l.nearest.map_or("the big component has no point".to_string(), |(q, d)| format!("the big component's nearest {} at {d:.1} m", point_label(g, q, &names)));
        let why = match &l.refused {
            Some((q, d, why, back)) => format!("its nearest link tried, {} {} at {d:.1} m: {why}", if *back { "from" } else { "to" }, point_label(g, *q, &names)),
            None => format!("nothing of it within {} m", nav::PATCH_REACH),
        };
        println!("  left off: {} (kind {}): {near}; {why}", point_label(g, l.point, &names), g.nodes[l.point as usize].kind);
    }
    log_pads(g, &plates, &not_pads, &found, &pads, &names);
    log_rounds(g, &rounds, &names);
    log_graph(g, "route graph after the patch");
    let ((_, after), (strong, big)) = (g.components(), g.strong());
    let starts: Vec<usize> = (0..g.nodes.len()).filter(|&i| g.nodes[i].kind == nav::kind::START).collect();
    // (the start points off it, by the strong piece each is in, the largest first)
    let mut by: std::collections::BTreeMap<u32, Vec<String>> = Default::default();
    for &i in starts.iter().filter(|&&i| strong[i] != 0) {
        by.entry(strong[i]).or_default().push(point_label(g, i as u32, &names));
    }
    let off: Vec<String> = by.iter().map(|(&c, s)| match big[c as usize] {
        1 => format!("{} on its own", s.join(", ")),
        n => format!("{} in a piece of {n}", s.join(", ")),
    }).collect();
    // (the cover points in it too, on a map that has any: mp4 alone of the arenas, #851)
    let covers: Vec<usize> = (0..g.nodes.len()).filter(|&i| g.nodes[i].kind == nav::kind::COVER).collect();
    let cover = if covers.is_empty() { String::new() } else {
        format!("; {} of {} cover points in it", covers.iter().filter(|&&i| strong[i] == 0).count(), covers.len())
    };
    println!("route patch: {} components after ({}); the big one, a route both ways between any two of its points, {} points; {} of {} start points in it{}{cover}",
             after.len(), sizes(&after), big.first().copied().unwrap_or(0), starts.len() - by.values().map(Vec::len).sum::<usize>(), starts.len(),
             if off.is_empty() { String::new() } else { format!("; off it, {}", off.join("; ")) });
}

/// BF_ROUTE_LOG's lines for the walk grid an arena with no walk graph gets (#851, `ground_grid`):
/// its points and links (both ways, one way), the links tested and refused (counted by why, as the
/// prune's are; "a step up" counts both its reasons as one, a step into a wall and one that brings a
/// wall within the body's radius, #986, which only BF_ROUTE_LOG=3's refusal lines tell apart), the
/// landings on a node that found no way there, the points left out, the time;
/// with BF_ROUTE_LOG=3 each point and the points it links to (after the patch, which links the
/// level's points to it), and each link refused, from and to as (x, the floor, z). None made: no
/// terrain. With it, the node its first point went in as (`push_grid`).
fn log_grid(g: &Graph, grid: Option<(&nav::WalkGrid, usize)>, ms: f64, level: u32, names: &std::collections::HashMap<u32, String>) {
    let Some((grid, first)) = grid else {
        println!("route grid (#851, Reloaded's own): no walk graph in the data, and no terrain to make one from");
        return;
    };
    let pairs: std::collections::HashSet<(u32, u32)> = grid.links.iter().copied().collect();
    let both = grid.links.iter().filter(|&&(a, b)| pairs.contains(&(b, a))).count();
    let mut why: std::collections::BTreeMap<&str, usize> = Default::default();
    for (_, _, w) in &grid.refusals {
        // ("the body is held on the way by the object h_17f22fd8 ..." counts as "... by the object")
        let w = w.split(" h_").next().unwrap_or("");
        let w = w.split(|c: char| c.is_ascii_digit() || matches!(c, ',' | '(' | ':')).next().unwrap_or("").trim();
        *why.entry(w.strip_suffix(" of").unwrap_or(w)).or_default() += 1;
    }
    let why: Vec<String> = why.iter().map(|(w, n)| format!("{n} {w}")).collect();
    let seeds = grid.points.iter().filter(|p| p.seed).count();
    println!("route grid (#851, Reloaded's own: the data has no walk graph): {} points every {GRID_SPACING} m on the ground, {seeds} of them the start points' \
              landings, {} links ({} both ways, {} one way); {} links tested, {} refused ({}); {} of {} landings on a node found no way there; {} points \
              left out (no way back, or no way on){}; in {ms:.0} ms",
             grid.points.len(), grid.links.len(), both / 2, grid.links.len() - both, grid.tests, grid.refusals.len(), why.join(", "), grid.no_way,
             grid.landings, grid.left_out, if grid.full { format!("; stopped at {GRID_MOST} points") } else { String::new() });
    if level >= 3 {
        // (from the node the first went in as: the patch adds links, no points, but the teleporter
        // pads' entries go in after, #858)
        for (k, p) in grid.points.iter().enumerate() {
            let i = (first + k) as u32;
            let to: Vec<String> = g.nodes[i as usize].links.iter().map(|&j| point_label(g, j, names).split(" (").next().unwrap_or("").to_string()).collect();
            println!("  g {}{}: to {}", point_label(g, i, names), if p.seed { ", a start point's landing" } else { "" }, to.join(", "));
        }
        for (from, to, why) in &grid.refusals {
            println!("  - ({:.1}, {:.1}, {:.1}) -> ({:.1}, {:.1}, {:.1}): {why}", from.x, from.y, from.z, to.x, to.y, to.z);
        }
    }
}

/// BF_ROUTE_LOG's lines for the teleporter pads (#858, `pad_plates`, `Graph::add_pads`), after the
/// patch: each plate with its point, its entry (Reloaded's own), where it warps to and how far, and
/// whether the data linked the two points (the entry's link then takes the place of the data's) or
/// the link is Reloaded's own; then the ways onto the pad (the links into its entry) and off it
/// (its point's links out). A plate that holds no point of the graph, whose warp's point isn't
/// one, or whose point another pad has, is said so; and a plate's chain `pad_plates` left out
/// (`not_pads`), with why.
fn log_pads(g: &Graph, plates: &[PadPlate], not_pads: &[(u32, &str)], found: &[(usize, u32, u32)], pads: &[nav::Pad],
            names: &std::collections::HashMap<u32, String>) {
    for (name, why) in not_pads {
        println!("route pads (#858): plate h_{name:08x} binds who steps on it to a warp, but it's no pad of the walk graph: {why}");
    }
    if plates.is_empty() {
        return;
    }
    let short = |i: u32| point_label(g, i, names).split(" (").next().unwrap_or("").to_string();
    println!("route pads (#858, Reloaded's own: the game's AI never walks an arena): {} teleporter pads of {} plates; a pad's point is reached by its pair's warp \
              alone, a way onto it goes to its entry, whose one link is its warp's", pads.len(), plates.len());
    for (k, plate) in plates.iter().enumerate() {
        // (by its point: a pad `add_pads` left out has none in `pads`)
        let f = found.iter().find(|f| f.0 == k);
        let Some(pad) = f.and_then(|f| pads.iter().find(|p| p.point == f.1)) else {
            let why = if f.is_some() { "its point is another pad's, or its warp's".to_string() }
                      else if g.find(plate.to).is_none() { format!("its warp's point h_{:08x} isn't a point of the graph", plate.to) }
                      else { "it holds no point of the graph".into() };
            println!("  pad h_{:08x}: none, {why}", plate.name);
            continue;
        };
        let (from, to) = (g.nodes[pad.point as usize].at, g.nodes[pad.to as usize].at);
        let onto: Vec<String> = (0..g.nodes.len() as u32).filter(|&i| g.nodes[i as usize].links.contains(&pad.entry)).map(short).collect();
        let off: Vec<String> = g.nodes[pad.point as usize].links.iter().map(|&i| short(i)).collect();
        // (#944: its box as a body's middle meets it, by its corners across)
        let corners: Vec<String> = pad.plate.corners(0.0).iter().map(|c| format!("({:.1}, {:.1})", c.x, c.z)).collect();
        println!("  pad h_{:08x}: its point {}, entry {}, warps to {} ({:.1} m, {}); onto it from {}; off it to {}; its plate {}", plate.name, point_label(g, pad.point, names),
                 short(pad.entry), point_label(g, pad.to, names), from.distance(to), if pad.data { "the data's link" } else { "a link of Reloaded's own" },
                 if onto.is_empty() { "nowhere".into() } else { onto.join(", ") }, if off.is_empty() { "nowhere".into() } else { off.join(", ") }, corners.join(" "));
    }
}

/// BF_ROUTE_LOG's lines for the ways round the teleporter pads' plates (#944, `Graph::round_pads`), after the pads': each two points beside a pad that
/// had no way between them on foot, or one far longer than over its plate, one way at a time: how long that was, and the way past the plate they have now, or
/// that there is none.
fn log_rounds(g: &Graph, rounds: &[nav::Round], names: &std::collections::HashMap<u32, String>) {
    let short = |i: u32| point_label(g, i, names).split(" (").next().unwrap_or("").to_string();
    for r in rounds {
        let was = r.was.map_or("no way on foot".to_string(), |d| format!("{d:.1} m on foot"));
        let now = r.by.as_ref().map_or("none that can be walked".to_string(), |by| {
            let way: Vec<Vec3> = std::iter::once(r.from).chain(by.iter().copied()).chain([r.to]).map(|i| g.nodes[i as usize].at).collect();
            let length: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
            format!("{length:.1} m {}", if by.is_empty() { "straight".into() } else { format!("by {}", by.iter().map(|&i| point_label(g, i, names)).collect::<Vec<_>>().join(", ")) })
        });
        println!("  past {}: {} -> {}: {was}; round its plate: {now} (#944)", short(r.pad), short(r.from), short(r.to));
    }
}

/// A point for the patch's log: a start point by its name (`start_point<n>`, the names the
/// deathmatch's slots take, 0x3f7ef0's, or the squad deathmatch's `start_point<team><member>`),
/// one of Reloaded's own by its name in `names` (by hash: the own walk points', `reloaded_<map>_<n>`,
/// `OWN_POINTS`, since #851 the walk grid's, `reloaded_<map>_grid_<n>`, and since #858 the pads'
/// entries, `reloaded_<map>_pad_<n>`, which keep their points' kind), any other by its hash;
/// and its place. A bot's roam names the start points it draws by it too, with no names of
/// Reloaded's own (#810, play_bot_hunt.rs `start_label`).
pub(super) fn point_label(g: &Graph, i: u32, names: &std::collections::HashMap<u32, String>) -> String {
    let n = &g.nodes[i as usize];
    let own = || names.get(&n.name).cloned();
    let named = (n.kind == nav::kind::START).then(|| (0..100).map(|k| format!("start_point{k}")).chain((0..10).map(|k| format!("start_point0{k}")))
        .find(|s| h(s) == n.name)).flatten().or_else(|| (n.kind == nav::kind::WORLD || g.pad_entry(i).is_some()).then(own).flatten());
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
    /// the hook read: its destinations, the one it walks to first, and when it sets off for that one
    read: bool,
    goals: std::collections::VecDeque<(Goal, Option<f32>)>,
    from: f32,
    own: Option<OwnPoint>,
    walker: Option<Walker>,
    last: Option<Vec3>,
    /// the walk is over (its end, or no route)
    over: bool,
    /// the map is a deathmatch arena, where the walk is a bot's (#920, play_routes.rs `bot_step`)
    arena: bool,
}

impl RouteTest {
    /// The map's graph is another now (#720: a made map's, made again): the walk starts over on it, by the
    /// bots' rules, as everyone walks a made graph.
    pub fn new_graph(&mut self) {
        *self = RouteTest { arena: true, ..RouteTest::default() };
    }
}

/// One of BF_TEST_ROUTE's destinations: a position (across, and the height its floor is looked for
/// under: the nearest valid point to it, found once the graph is set) or a point by name.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    At(f32, f32, Option<f32>),
    Named(u32),
}

/// The hook's value `v`: each destination and its time, up to the first that isn't one.
fn route_hook(v: &str) -> std::collections::VecDeque<(Goal, Option<f32>)> {
    v.split(';').map_while(|stop| {
        let parts: Vec<&str> = stop.split(',').map(|x| x.trim()).collect();
        let num = |i: usize| parts.get(i).and_then(|x| x.parse::<f32>().ok());
        if let Some(hex) = parts.first().and_then(|p| p.strip_prefix("h_")) {
            return Some((Goal::Named(u32::from_str_radix(hex, 16).ok()?), num(1)));
        }
        Some((Goal::At(num(0)?, num(1)?, num(3)), num(2)))
    }).collect()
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
/// with the stick held toward each steering target. On a deathmatch arena, whose points the game's AI
/// never walks and Reloaded's bots do, it's walked as they walk it, with their tests of the way on
/// (play_routes.rs `bot_step`). Till #920 it walked one by the game's step alone, without the test of a
/// skip's ground the bots have made since #915, and 21 of the 240 routes between mp3's start points were
/// held for good after a look-ahead skip up a step, 16 at object 50, (-34.6, -14.2), and 5 at (33.4,
/// 37.4): this walk's fault, not the bots'.
fn test_route(mut test: ResMut<RouteTest>, mut nav: ResMut<Nav>, mut player: ResMut<Player>, time: Res<Time>) {
    let t = &mut *test;
    if !t.read {
        t.read = true;
        t.goals = std::env::var("BF_TEST_ROUTE").map(|v| route_hook(&v)).unwrap_or_default();
        if let Some((_, at)) = t.goals.front() {
            t.from = at.or_else(|| std::env::var("BF_TEST_GO_AT").ok().and_then(|v| v.parse().ok())).unwrap_or(1.0);
            t.own = Some(OwnPoint::spawned());
        }
    }
    let (Some(goal), Some(own)) = (t.goals.front().map(|g| g.0), t.own.as_mut()) else { return };
    let log = nav.log;
    let Some(g) = nav.graph.as_mut() else { return };
    let p = &mut *player;
    let dt = frame_dt(&time);
    let arena = world::arena();
    let ray = |a: Vec3, b: Vec3, max: f32| clear(arena.as_deref(), a, b, max);
    let me = p.position;
    // the own point, every frame (the game's for every living character with a brain)
    let jumping = matches!(p.action, Action::JumpCrouch | Action::JumpLaunch | Action::JumpFall | Action::JumpLand);
    let grace = p.ledge_grace;
    if let Some(c) = own.update(g, me, dt, jumping, &ray, &|at, i| routes::walks(g, at, i, grace)) {
        if log {
            let (how, i) = match c {
                OwnChange::Near(i) => ("the near walk", Some(i)),
                OwnChange::Deep(i) => ("the 6-link search", Some(i)),
                OwnChange::Wide(i) => ("the 10-link search", Some(i)),
                OwnChange::Far(i) => ("the nearest valid point (FUN_000ab260)", Some(i)),
                OwnChange::Lost => ("the made map's (#720): none it can walk to", None),
            };
            println!("t {:.2}: route test: own point {} by {how}, the character at ({:.1}, {:.1}, {:.1})", p.sim_time,
                     i.map_or("none".to_string(), |i| label(g, Some(i))), me.x, me.y, me.z);
        }
    }
    if t.over || p.sim_time < t.from || p.dead {
        return;
    }
    // planned once, as a goal's start does
    if t.walker.is_none() {
        let goal = match goal {
            Goal::Named(n) => g.find(n),
            Goal::At(x, z, height) => {
                let floor = Vec3::new(x, floor_y(x, z, height.unwrap_or(me.y + 50.0), world::Body::Character), z);
                // (#720: a made map's point is the one of the ground under a character's hips there)
                g.nearest_valid(if g.made.is_some() { floor - Vec3::Y * GROUND } else { floor })
            }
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
    // (its corner point before the step, so the log tells each hold once: the corner rule's, #915's and #920's)
    let held = w.corner;
    let (step, taken) = match arena.as_deref().filter(|_| t.arena) {
        Some(a) => routes::bot_step(a, w, g, (me, last), p.ledge_grace, false, nav::ARRIVE, p.sim_time, &ray),
        None => (w.step(g, me, last, false, nav::ARRIVE, p.sim_time, &ray), routes::Taken::default()),
    };
    if log {
        let at = format!("the character at ({:.1}, {:.1})", me.x, me.z);
        for line in taken.told(g, held) {
            println!("t {:.2}: route test: {line} ({at})", p.sim_time);
        }
        if let Some(c) = step.corner.filter(|_| !taken.held()) {
            // (once a corner: what its two rays meet, FUN_00026a50's; a made map's walk asks its ground instead, #720)
            if held != Some(c) && g.made.is_some() {
                println!("t {:.2}: route test: corner at {}: the ground doesn't go on straight to the next point, held to {} m till it does ({at})",
                         p.sim_time, label(g, Some(c)), nav::CORNER_RADIUS);
            } else if held != Some(c) {
                let what = |a: Vec3, b: Vec3| arena.as_deref().and_then(|w| w.ray_kind(a, (b - a).normalize_or_zero(), a.distance(b)))
                    .map_or("clear".to_string(), |(d, k)| format!("{k:?} at {d:.2} m"));
                let (a, b) = (Vec3::new(me.x, g.nodes[c as usize].at.y + 0.08, me.z), next.unwrap_or(me) + Vec3::Y * 0.08);
                let side = Vec2::new(b.z - a.z, a.x - b.x).normalize_or_zero() * nav::CORRIDOR;
                let off = Vec3::new(side.x, 0.0, side.y);
                println!("t {:.2}: route test: corner at {}: its next leg blocked (left {} from {:.3} to {:.3}, right {}), held to {} m till it's clear ({at})",
                         p.sim_time, label(g, Some(c)), what(a + off, b + off), a + off, b + off, what(a - off, b - off), nav::CORNER_RADIUS);
            }
        }
        if let Some((pt, kind)) = step.reached {
            // (#858: a teleporter pad's entry is reached by its warp, not within the radius)
            let how = match pt.filter(|&i| g.pad_entry(i).is_some()) {
                Some(_) => routes::warp_how(g, step.ahead),
                None => format!("within {:.1} m", step.radius),
            };
            println!("t {:.2}: route test: reached {} (kind {kind}) {how} ({at})", p.sim_time, label(g, pt));
        }
        if let Some(s) = step.skipped {
            println!("t {:.2}: route test: skipped {}: the corridor on is clear", p.sim_time, label(g, Some(s)));
        }
        if let Some(turn) = step.pad {
            println!("t {:.2}: route test: {} ({at})", p.sim_time, routes::pad_turn(turn, label(g, w.current())));
        }
        if !step.walking {
            println!("t {:.2}: route test: the route's end ({at})", p.sim_time);
        }
    }
    if !step.walking {
        // (on to the next place, if there is one)
        t.goals.pop_front();
        t.walker = None;
        t.over = t.goals.is_empty();
        t.from = p.sim_time + t.goals.front().and_then(|g| g.1).unwrap_or(0.0);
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

    /// #850's review: Reloaded's own walk points carry the arenas' flags, bit 14 alone, so whoever
    /// has one for its own point gets no stealth from it (h_09aeb0fa, `Router::own_hides`) and
    /// RETURN_HOME and MOVE_OUT take it as a plain point (h_1346678f clear); valid, with the no-skip
    /// bit, no radius, each linked to a point of the level's or the one before it: mp2's four in a chain from h_19b2adb7,
    /// since #858 mp7's two from h_1dd6e52b, and since #944 its third from h_f4a4aaae; none on the other maps.
    #[test]
    fn reloaded_s_own_walk_points_have_the_arenas_flags() {
        for (map, links) in [("mp2", [Some(0x19B2_ADB7), None, None, None].as_slice()), ("mp7", [Some(0x1DD6_E52B), None, Some(0xF4A4_AAAE)].as_slice())] {
            let own = own_points(map);
            assert_eq!(own.len(), links.len());
            for (k, ((name, p), link)) in own.iter().zip(links).enumerate() {
                assert_eq!(name, &format!("reloaded_{map}_{}", k + 1));
                assert_eq!(p.flags, 0xffff_4000, "{name}: bit 14 alone, under the constructor's 0xffff");
                assert_eq!(p.flags & (WorldPoint::BIT_13 | WorldPoint::BIT_15), 0, "{name}: no stealth bit, no bit 15");
                assert_eq!(p.state, WorldPoint::VALID | WorldPoint::NO_SKIP);
                assert_eq!(p.radius, -1.0);
                assert_eq!(p.kind, WORLD_POINT);
                let to = link.unwrap_or_else(|| h(&format!("reloaded_{map}_{k}")));
                assert_eq!(p.links, vec![to], "{name}: linked to the level's point, or the one before it");
            }
        }
        assert!(own_points("mp1").is_empty() && own_points("sdm_e34").is_empty());
    }

    /// #858: a link whose straight line meets a teleporter pad's plate (its box grown by a body's
    /// radius, as the detectors' `inside` grows it) is refused, but for the plates its two ends
    /// stand on: a way off a pad's point, or onto it (its entry's once the pads are in).
    #[test]
    fn a_link_across_a_pad_s_plate_is_refused() {
        let at = Mat4::from_rotation_translation(Quat::from_rotation_y(0.5), Vec3::new(10.0, 0.0, 0.0));
        let plate = PadPlate { name: 0x0B18_C4C8, at, plate: nav::Plate { inv: at.inverse(), half: Vec3::new(0.75, 2.0, 0.75) + Vec3::splat(BODY_RADIUS) }, to: 0 };
        assert!(plate.holds(Vec3::new(10.0, 0.45, 0.0)) && plate.holds(Vec3::new(11.1, 0.45, 0.0)));
        assert!(!plate.holds(Vec3::new(11.8, 0.45, 0.0)) && !plate.holds(Vec3::new(10.0, 3.0, 0.0)), "beyond the radius; over the box");
        let node = |name: u32, x: f32, z: f32| nav::Node { name, kind: nav::kind::WORLD, at: Vec3::new(x, 0.45, z), flags: 0, radius: -1.0, links: vec![],
                                                          state: nav::VALID, cover: true, cover_point: None, dodged: false };
        let plates = [plate];
        let none = std::collections::HashMap::new();
        assert!(crossed_plate(&plates, &none, &node(1, 5.0, 0.3), &node(2, 15.0, -0.3)).is_some_and(|p| p.name == 0x0B18_C4C8), "across it");
        assert!(crossed_plate(&plates, &none, &node(1, 5.0, 2.0), &node(2, 15.0, 2.0)).is_none(), "2 m beside it");
        // (from the pad's own point, or onto its entry: its own plate isn't in the way)
        let own: std::collections::HashMap<u32, usize> = [(10, 0), (11, 0)].into();
        assert!(crossed_plate(&plates, &own, &node(10, 10.0, 0.0), &node(2, 15.0, 0.0)).is_none());
        assert!(crossed_plate(&plates, &own, &node(1, 5.0, 0.0), &node(11, 10.0, 0.0)).is_none());
        assert!(crossed_plate(&plates, &own, &node(1, 5.0, 0.0), &node(2, 15.0, 0.0)).is_some());
    }

    /// #851's review: the walk grid's points go in the graph as plain world points with the arenas'
    /// flags, PATCH_OWN_OVER over their floors, valid with the no-skip bit, so a walk that reaches one
    /// goes on to the next and doesn't skip it, though the corridor past it is clear; the same points
    /// without the bit would be skipped (the route test's walk from start_point12 at mp4's object 117).
    #[test]
    fn the_walk_grid_s_points_go_in_with_the_no_skip_bit() {
        let points = (0..3).map(|k| nav::GridPoint { node: (k, 0), at: Vec2::new(4.0 * k as f32, 0.0), floor: 1.0, seed: k == 0 }).collect();
        let grid = nav::WalkGrid { points, links: vec![(0, 1), (1, 0), (1, 2), (2, 1)], ..Default::default() };
        let mut g = Graph::default();
        let names = push_grid(&mut g, "mp4", &grid);
        assert_eq!(names.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(), ["reloaded_mp4_grid_1", "reloaded_mp4_grid_2", "reloaded_mp4_grid_3"]);
        for (k, n) in g.nodes.iter().enumerate() {
            assert_eq!((n.name, n.kind, n.flags, n.radius), (names[k].0, nav::kind::WORLD, OWN_FLAGS, -1.0));
            assert_eq!(n.state, WorldPoint::VALID | WorldPoint::NO_SKIP);
            assert_eq!(n.at, Vec3::new(4.0 * k as f32, 1.0 + PATCH_OWN_OVER, 0.0));
        }
        assert_eq!((g.nodes[0].links.as_slice(), g.nodes[1].links.as_slice(), g.nodes[2].links.as_slice()), ([1].as_slice(), [0, 2].as_slice(), [1].as_slice()));
        assert_eq!(grid_node(Vec2::new(4.0, 0.0), 1.0).state, g.nodes[1].state, "the patch's test takes them as they go in");
        // (a walk along the three, reaching the first with the corridor on clear: the index after
        // the next point, and that point skipped, only without the bit)
        let route = Route { entries: (0..3).map(|k| nav::Entry { at: g.nodes[k].at, point: Some(k as u32) }).collect(), dropped: None };
        let open = |_: Vec3, _: Vec3, _: f32| true;
        let reach_first = |g: &mut Graph| {
            let mut w = Walker::start(g, &route, false, None);
            let s = w.step(g, Vec3::new(1.5, 1.0, 0.0), Vec3::new(1.4, 1.0, 0.0), false, nav::ARRIVE, 0.0, &open);
            (s.reached, s.skipped, w.index)
        };
        assert_eq!(reach_first(&mut g), (Some((Some(0), nav::kind::WORLD)), None, 1));
        for n in &mut g.nodes {
            n.state &= !WorldPoint::NO_SKIP;
        }
        assert_eq!(reach_first(&mut g), (Some((Some(0), nav::kind::WORLD)), Some(1), 2), "without the bit the second is skipped");
    }

    /// #986: the link tests refuse a link whose walk up a slope brings its head under a face within the body's radius,
    /// though `clear` lets the walk take it: a ramp up 2 m in 8 from (0, 0) toward +x, and beside it a face 0.37 m off the
    /// walk, its foot 2.62 m up, which the raised head comes to from x 3 on. Not where the face is 0.42 m off, not on the
    /// way down, not in the bots' own check as they walk (`body_on`), and not without the body's walk (the prune's).
    #[test]
    fn a_link_up_under_a_face_within_the_body_s_radius_is_refused() {
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [([a, b, c], 0u8), ([a, c, d], 0u8)];
        let ramp = quad(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 2.0), Vec3::new(8.0, 2.0, 2.0), Vec3::new(8.0, 2.0, -2.0));
        // (the face looking back at the walk, -z)
        let face = |z: f32| quad(Vec3::new(3.0, 2.62, z), Vec3::new(3.0, 4.0, z), Vec3::new(5.0, 4.0, z), Vec3::new(5.0, 2.62, z));
        let arena = |z: f32| world::Arena::flat(0.0).with_piece(&[ramp, face(z)].concat(), Mat4::IDENTITY).0;
        let node = |x: f32, floor: f32| nav::Node { name: 0, kind: nav::kind::WORLD, at: Vec3::new(x, floor + PATCH_OWN_OVER, 0.0), flags: 0, radius: -1.0,
                                                   links: vec![], state: nav::VALID, cover: true, cover_point: None, dodged: false };
        let (low, high) = (node(0.0, 0.0), node(7.0, 1.75));
        let near = arena(0.37);
        let walkable = |a: &world::Arena, from: &nav::Node, to: &nav::Node, body: bool| walkable(a, &[], from, to, body, Floor::Under);
        assert_eq!(walkable(&near, &low, &high, false), Ok(()), "without the body's walk");
        assert!(walkable(&near, &low, &high, true).is_err_and(|why| why.contains("within the body's radius")), "up under it");
        assert_eq!(walkable(&near, &high, &low, true), Ok(()), "and down");
        assert_eq!(body_on(&near, low.at.xz(), 0.0, &high, GRAPH_GRACE, Floor::Under).1, Ok(()), "what the movement would do");
        assert_eq!(walkable(&arena(0.42), &low, &high, true), Ok(()), "farther than the radius");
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

    /// #915: `ground_way`, a deathmatch bot's test of the straight way on past a point (play_routes.rs `keep_skipped`,
    /// `keep_first`), on an L of walkway 3.5 m over the ground of the map editor's grid: along an arm it's walkable;
    /// straight across the bend, which the skip's corridor (walls alone) lets a walk take, it goes off the walkway's
    /// edge; from the ground up onto the walkway its face is too steep to stand on; a point with no floor under it (past
    /// the grid's edge, where the map ends) isn't walked to.
    #[test]
    fn a_way_on_across_a_walkway_s_bend_goes_off_its_edge() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        let on = |x: f32, z: f32| ((-6.0..=-2.0).contains(&x) && (-6.0..=6.0).contains(&z)) || ((-6.0..=6.0).contains(&x) && (2.0..=6.0).contains(&z));
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| {
            let (x, z) = ((k % grid.side()) as f32 - 8.0, (k / grid.side()) as f32 - 8.0);
            if on(x, z) { 3.5 } else { 0.0 }
        }).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let point = |x: f32, y: f32, z: f32| nav::Node { name: 0, kind: nav::kind::WORLD, at: Vec3::new(x, y, z), flags: 0xffff_4000, radius: -1.0, links: vec![],
                                                       state: nav::VALID, cover: true, cover_point: None, dodged: false };
        let (from, grace) = (Vec2::new(-4.0, -4.0), LEDGE_GRACE * BODY_RADIUS);
        assert_eq!(ground_way(&a, from, 3.5, &point(-4.0, 4.0, 4.0), grace, Floor::Under), Ok(()), "along the arm to the bend");
        assert_eq!(ground_way(&a, Vec2::new(-4.0, 4.0), 3.5, &point(4.0, 4.0, 4.0), grace, Floor::Under), Ok(()), "and from it along the other");
        let across = ground_way(&a, from, 3.5, &point(4.0, 4.0, 4.0), grace, Floor::Under);
        assert!(across.is_err(), "straight across the bend: {across:?}");
        let up = ground_way(&a, Vec2::new(0.0, -4.0), 0.0, &point(-4.0, 4.0, -4.0), grace, Floor::Under);
        assert!(up.is_err(), "up onto the walkway, its face too steep to stand on: {up:?}");
        assert_eq!(ground_way(&a, from, 3.5, &point(12.0, 0.5, -4.0), grace, Floor::Under), Err("no floor under the point".to_string()));
    }

    /// #943: a way on from a rim the ledge grace holds a bot up on, on mp2's shape: a 0.1 m grid of the map editor's ground at 0 up to x 0, then
    /// 2.3 m down and falling 0.6 m in each metre from there. From the floor under its middle the way down is walkable; from its feet on the rim, 2.4 m
    /// over that floor, the stop at an edge sees a drop and would hold it there, so it isn't.
    #[test]
    fn a_way_on_from_a_rim_is_tested_from_the_feet_on_it() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-3.2), spacing: 0.1, cells: 64 };
        let ground = |x: f32| if x > 0.05 { -2.3 - 0.6 * (x - 0.1) } else { 0.0 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.1 - 3.2)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let (from, to, grace) = (Vec2::new(0.2, 0.0), grid_node(Vec2::new(3.0, 0.0), ground(3.0)), LEDGE_GRACE * BODY_RADIUS);
        assert!(ledge_ahead(&a, from, Vec2::X, 0.0), "the stop holds it there");
        assert_eq!(ground_way(&a, from, ground(0.2), &to, grace, Floor::Under), Ok(()), "from the floor under its middle");
        assert_eq!(ground_way(&a, from, 0.0, &to, grace, Floor::Under), Err("the drop probe, at (0.2, 0.0)".to_string()), "from its feet on the rim");
    }

    /// #943: a bot's body on its way round the end of a slanting wall, 0.5 m from a deck's edge (the map editor's ground at 0
    /// from x 0 on, 5 m lower before it). There's floor enough to pass on, but the wall turns its steps out at the drop, where the stop at an edge
    /// takes them back, so it doesn't get there; with no drop beside it it does. The links' test goes on as it did. A slide surface down the
    /// drop, 59 degrees as mp6's, is the same to it (#942, play.rs `bot_edge`).
    #[test]
    fn a_wall_that_turns_a_bot_s_body_at_a_drop_holds_it() {
        use bf_viewer::{arena::GroundGrid, bf::collision::MATERIAL_SLIDE};
        let grid = GroundGrid { origin: Vec2::splat(-3.2), spacing: 0.1, cells: 64 };
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (p, p_up, q, q_up) = (v(0.5, 0.0, 1.2), v(0.5, 3.0, 1.2), v(3.0, 0.0, 0.0), v(3.0, 3.0, 0.0));
        let wall = [([p, p_up, q_up], 0u8), ([p, q_up, q], 0u8)];
        let arena = |drop: f32| {
            let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| if (k % grid.side()) as f32 * 0.1 - 3.2 < -0.05 { -drop } else { 0.0 }).collect();
            world::Arena::ending_at_ground(grid, &heights, 0.0).with_piece(&wall, Mat4::IDENTITY).0
        };
        let (from, to, grace) = (Vec2::new(1.0, -1.0), grid_node(Vec2::new(1.0, 3.0), 0.0), LEDGE_GRACE * BODY_RADIUS);
        let (deck, flat) = (arena(5.0), arena(0.0));
        assert_eq!(body_on(&flat, from, 0.0, &to, grace, Floor::Under).1, Ok(()), "round the wall's end");
        let held = body_on(&deck, from, 0.0, &to, grace, Floor::Under).1;
        assert!(held.as_ref().is_err_and(|why| why.contains("turn the body at a drop")), "beside the drop: {held:?}");
        assert_eq!(body_walk(&deck, &[], (from, 0.0), (to.at.xz(), 0.0), grace, true, Floor::Under, None, RISES).1, Ok(()), "the links' test");
        let (top, foot) = (|z: f32| v(0.0, 0.0, z), |z: f32| v(-3.0, -5.0, z));
        let bank = [([top(3.0), top(-3.0), foot(3.0)], MATERIAL_SLIDE), ([top(-3.0), foot(-3.0), foot(3.0)], MATERIAL_SLIDE)];
        let held = body_on(&deck.with_piece(&bank, Mat4::IDENTITY).0, from, 0.0, &to, grace, Floor::Under).1;
        assert!(held.as_ref().is_err_and(|why| why.contains("turn the body at a drop")), "beside a slide down it: {held:?}");
    }

    /// #944: a crack narrower than the ledge grace, as the one west of mp2's first pad (0.1 to 0.2 m wide, up to 7.4 m deep): a deathmatch bot walks over it on
    /// its rims (play.rs `bot_ground`), so the ways round a pad's plate go over it and so do a bot's tests of its way to their corners, on its own floor; the links' test
    /// doesn't, whose walker falls in. A gap wider than the grace stops them all. On a level: a made map's links are for everyone who walks there, all of them held up
    /// by that grace (#720, `held_up`).
    #[test]
    fn a_bot_s_way_goes_over_a_crack_and_a_link_doesn_t() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-3.2), spacing: 0.1, cells: 64 };
        // (the ground at 0 but for the points of the grid between `gap`'s ends, 4 m down, which the drop probe still sees; the faces between, over 65 degrees, are walls)
        let arena = |gap: (f32, f32)| {
            let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| if (gap.0..gap.1).contains(&((k % grid.side()) as f32 * 0.1 - 3.2)) { -4.0 } else { 0.0 }).collect();
            world::Arena::ending_at_ground(grid, &heights, 0.0).as_level()
        };
        let (from, to) = (grid_node(Vec2::new(-2.0, 0.0), 0.0), grid_node(Vec2::new(2.0, 0.0), 0.0));
        // (why each isn't one, if it isn't)
        let ways = |a: &world::Arena| [ground_way(a, from.at.xz(), 0.0, &to, GRAPH_GRACE, Floor::Bot).err(), body_way(a, from.at.xz(), 0.0, &to, GRAPH_GRACE, Floor::Bot).err(),
                                       (!body_by(a, from.at.xz(), 0.0, &[to.at], GRAPH_GRACE)).then(|| "held".to_string()), walkable(a, &[], &from, &to, true, Floor::Bot).err()];
        let link = |a: &world::Arena| walkable(a, &[], &from, &to, true, Floor::Under);
        let crack = arena((-0.15, 0.15));
        let (why, held) = (ways(&crack), link(&crack));
        assert!(why.iter().all(Option::is_none), "a bot's: {why:?}");
        assert!(held.as_ref().is_err_and(|why| why.contains("a drop of 4.0 m")), "a link's: {held:?}");
        assert!(body_on(&crack, from.at.xz(), 0.0, &to, GRAPH_GRACE, Floor::Under).1.is_err(), "a bot's body on the links' floor");
        let gap = arena((-0.05, 1.05));
        assert!(ways(&gap).iter().all(Option::is_some) && link(&gap).is_err(), "1 m wide");
        let flat = arena((9.0, 9.0));
        assert!(ways(&flat).iter().all(Option::is_none) && link(&flat).is_ok(), "none");
    }

    /// #944: `body_by`, a way by several places, each leg from where the one before ends: along both arms of a deck round its bend it's walked, not when a leg goes
    /// straight across the bend, off the deck's edge, nor when one leg's walk is stopped by a wall. Nor by a place in a pillar, as thin as it may be, that the body comes to within
    /// nav::CORNER_RADIUS of; beside it it is.
    #[test]
    fn a_way_by_corners_is_walked_leg_by_leg() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        let on = |x: f32, z: f32| ((-6.0..=-2.0).contains(&x) && (-6.0..=6.0).contains(&z)) || ((-6.0..=6.0).contains(&x) && (2.0..=6.0).contains(&z));
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| if on((k % grid.side()) as f32 - 8.0, (k / grid.side()) as f32 - 8.0) { 4.5 } else { 0.0 }).collect();
        let deck = || world::Arena::ending_at_ground(grid, &heights, 0.0);
        let v = |x: f32, z: f32| Vec3::new(x, 5.0, z);
        let by = |a: &world::Arena, places: &[Vec3]| body_by(a, Vec2::new(-4.0, -4.0), 4.5, places, GRAPH_GRACE);
        let open = deck();
        assert!(by(&open, &[v(-4.0, 4.0)]) && by(&open, &[v(-4.0, 4.0), v(4.0, 4.0)]) && by(&open, &[]));
        assert!(!by(&open, &[v(4.0, 4.0)]) && !by(&open, &[v(-4.0, 0.0), v(4.0, 4.0)]) && !by(&open, &[v(4.0, 4.0), v(-4.0, 4.0)]), "across the bend");
        // (its face toward the first arm)
        let (p, q) = (Vec3::new(1.0, 4.5, 7.0), Vec3::new(1.0, 4.5, 1.0));
        let wall = [([p, p + Vec3::Y * 3.0, q + Vec3::Y * 3.0], 0u8), ([p, q + Vec3::Y * 3.0, q], 0u8)];
        let walled = deck().with_piece(&wall, Mat4::IDENTITY).0;
        assert!(by(&walled, &[v(-4.0, 4.0)]) && !by(&walled, &[v(-4.0, 4.0), v(4.0, 4.0)]), "a wall across the second arm");
        // (0.2 m square at the first place, its faces outward)
        let at = [(-0.1, -0.1), (-0.1, 0.1), (0.1, 0.1), (0.1, -0.1)].map(|(x, z)| Vec3::new(x - 4.0, 4.5, z + 4.0));
        let pillar: Vec<([Vec3; 3], u8)> = (0..4).flat_map(|k| {
            let (p, q) = (at[k], at[(k + 1) % 4]);
            [([p, p + Vec3::Y * 3.0, q + Vec3::Y * 3.0], 0u8), ([p, q + Vec3::Y * 3.0, q], 0u8)]
        }).collect();
        let pillared = deck().with_piece(&pillar, Mat4::IDENTITY).0;
        let near = body_on(&pillared, Vec2::new(-4.0, -4.0), 4.5, &grid_node(Vec2::new(-4.0, 4.0), 4.5), GRAPH_GRACE, Floor::Bot).1;
        assert!(near.is_ok() && !by(&pillared, &[v(-4.0, 4.0)]) && by(&pillared, &[v(-4.0, 3.2)]), "a pillar at the bend: {near:?}");
    }

    /// #915: `on_slide`, where a deathmatch bot's drop probe is left off (play.rs `update_player`): a slide-flagged floor
    /// steep enough to take it down (`slides_down`) no more than a step under its feet. Not a flat flagged floor, mp1's
    /// platform rim's (material 0x68), nor one under the feet by more than a step (mp6's 26-degree trim 0.8 m under its
    /// deck, material 0x23, where the probe saw the drop), nor a steep floor without the flag.
    #[test]
    fn a_bot_s_drop_probe_is_off_only_on_a_slide_that_takes_it_down() {
        let flagged = bf_viewer::bf::collision::MATERIAL_SLIDE;
        assert!(on_slide((10.0, slope(40.0), flagged), 10.2));
        assert!(!on_slide((10.0, Vec3::Y, 0x68), 10.0), "mp1's flat rim");
        assert!(!on_slide((10.0, slope(26.0), 0x23), 10.8), "mp6's trim 0.8 m down");
        assert!(on_slide((10.0, slope(26.0), 0x23), 10.3), "the same trim stood on");
        assert!(!on_slide((10.0, slope(40.0), 0), 10.0), "no flag");
    }

    /// #720: BF_TEST_ROUTE's value: a place across, when it sets off and the height its floor is looked for under, or a point's
    /// name and its time, one after another; read up to the first that is neither.
    #[test]
    fn the_test_walk_s_stops_are_read() {
        let read = |v: &str| route_hook(v).into_iter().collect::<Vec<_>>();
        assert_eq!(read("-12.5,3"), [(Goal::At(-12.5, 3.0, None), None)]);
        assert_eq!(read("1, 2, 5"), [(Goal::At(1.0, 2.0, None), Some(5.0))]);
        assert_eq!(read("1,2,0,7.5;h_f7a8e5f7;h_12,3"), [(Goal::At(1.0, 2.0, Some(7.5)), Some(0.0)), (Goal::Named(0xf7a8_e5f7), None), (Goal::Named(0x12), Some(3.0))]);
        assert_eq!(read("1,2;nowhere;3,4"), [(Goal::At(1.0, 2.0, None), None)]);
        assert!(read("").is_empty() && read("h_xyz").is_empty());
    }

    /// #720: two slabs of a made map laid 0.3 m apart over a 7 m drop: whoever the AI steers is held up over the crack by the
    /// slabs' edges (`held_up`), and the exact test takes a link over it; not one over a gap of 1 m, nor off the slab's edge.
    #[test]
    fn a_made_map_s_slabs_hold_a_walk_over_the_crack_between_them() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-16.0), spacing: 1.0, cells: 32 };
        let slab = |x0: f32, x1: f32| {
            let at = |x: f32, z: f32| Vec3::new(x, 7.0, z);
            [([at(x0, -4.0), at(x0, 4.0), at(x1, 4.0)], 0u8), ([at(x0, -4.0), at(x1, 4.0), at(x1, -4.0)], 0u8)]
        };
        let over = |gap: f32| {
            let ground = world::Arena::ending_at_ground(grid, &vec![0.0; grid.side().pow(2)], 0.0);
            ground.with_piece(&slab(-8.0, 0.0), Mat4::IDENTITY).0.with_piece(&slab(gap, 8.0), Mat4::IDENTITY).0
        };
        let (from, to) = (Vec3::new(-3.0, 7.0, 0.0), Vec3::new(4.0, 7.0, 0.0));
        let a = over(0.3);
        assert!(a.floor_at(0.15, 0.0, 7.5, world::Mover::Ai).is_some_and(|f| f.0 == 0.0), "nothing under the crack's middle but the ground");
        assert_eq!(held_up(&a, Vec2::new(0.15, 0.0), 7.0, GRAPH_GRACE).map(|f| f.0), Some(7.0));
        assert_eq!(made_link(&a, from, to), Ok(()));
        assert_eq!(made_link(&a, to, from), Ok(()));
        let a = over(1.0);
        assert_eq!(held_up(&a, Vec2::new(0.5, 0.0), 7.0, GRAPH_GRACE).map(|f| f.0), Some(0.0), "down in the gap");
        assert!(made_link(&a, from, to).is_err() && made_link(&a, from, Vec3::new(-10.0, 0.0, 0.0)).is_err());
    }
}
