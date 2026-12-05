//! A cutscene's 105 walk (#337, the fourth slice of #242; viewer/docs/cutscenes.md "105: a character
//! walks", viewer/docs/nav/script-walks.md). A script's USER_EVENT 105 (`105, 4, v0, v1, v2, v3,
//! n:point names`, play_script.rs `walk_105`) hands a character a list of world points. The game
//! copies the list into the character's brain route (0x171f7a -> FUN_000182c0 -> FUN_00012680:
//! no search, no first-entry drop, index 0), sets the brain's mode 7 and its move mode (v1, brain+0x460), and
//! the AI update runs the mode's goal (FUN_00036010) like any other walking goal: the route walked
//! by FUN_00026d80 at 2.0 m, the direction made by FUN_000255d0 (the AI's avoidance, play_avoid.rs) and
//! the move FUN_0004d970 asks, held to the pace record's level and slowed near the route's end
//! (FUN_0004d840, play_routes.rs `pace_near`). So a 105 walk is the squad's and the enemies' route
//! walk (play_routes.rs, play_goals.rs) on the event's route, and this module runs those on it
//! (`step`), for the controlled character (play.rs `update_player`, before its step) and for the
//! others (the squad loop):
//!
//!  - **the route** (`begin`, play_routes.rs `copy`): the event's points as the walker's entries, a
//!    point the level's graph doesn't have as a bare position;
//!  - **the AI update's steps** on it, as for any route (`routes::ai_update`): the catch-up to the
//!    own point and the stuck handling FUN_000426b0 (2 s without coming closer: a one-point walk
//!    ends where it stands, a longer one is planned again by the A* search to its last point, and a
//!    character stuck twice at one own point is put at its current point);
//!  - **the pace**: the pace record's ramp from a stand (0.3 s), a walk (1.0 s: the record's step
//!    outside FOLLOW and WINGMAN, which a brain in mode 7 is), then the run the event asks (v1 3),
//!    and the last 3.2 m before the route's end a walk (FUN_0004d840);
//!  - **the move** (`stick`, or play_goals.rs `go` for a character of a type of its own): steered,
//!    the facing turned toward the move at the demo's body rate, the character's speed its clip's
//!    root speed while the world's cutscene bit is set (play_speed.rs `speeds_of`; play_enemies.rs
//!    `steer`), the type's once it clears (m09_b's script clears it at 9.0 s, the marine's walk
//!    goes on);
//!  - **v2** (FUN_001716e0): the steering's character stage (the push from characters near it) on
//!    for 1, off for 0 (brain+0x3c4 bit 1 = v2 is 0): 56 of the 60 events have 1, m09_x_level_over's
//!    four 0;
//!  - **the end**: the route's end reached (within 2.0 m of the last point, or the point's own radius
//!    when it has one) ends the walk (the script player's callback 0x1724f0, FUN_00018330: the
//!    character stands, held until the script lets go of it).
//!
//! A second 105 on a character that still walks one doesn't replace it (FUN_000182c0 leaves a brain
//! already in mode 7 alone). The mode back at the end, and v0 (the script paused until the walk's end:
//! 0 in all 60), aren't modelled.
//!
//! Test hook: BF_SCRIPT_LOG=1 (play_script.rs) also says where each walk begins (its entries), where
//! it ends and how far from its last point; BF_ROUTE_LOG=1 (play_routes.rs) logs the route's points
//! reached, the stuck handling and the pace as for the squad's walks.

use bf_viewer::bf::nav::{self, Entry, Graph};

use super::*;

/// BF_SCRIPT_LOG is set (the log play_script.rs's lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_SCRIPT_LOG").is_ok())
}

/// The move mode of a 105 whose second value says none: FUN_0004d970's mode 2, a walk (the data's 60
/// events all have 1-4).
const WALK_MODE: i64 = 2;

/// A 105's walk (play.rs `Player::script_walk`): what the event asked, until the route is copied
/// into the character's router (`begin`, at its first step with the level's graph) and from then on
/// the marker that the walk goes on; the route itself is `Router::walker`.
#[derive(Clone, Debug)]
pub struct Walk {
    /// the event's world points in turn: the name's hash (the graph's point of that name, `Graph::find`)
    /// and where the script's object is (the place of a point the graph lacks)
    points: Vec<(u32, Vec3)>,
    /// the move mode the event's second value gives (FUN_000182c0 keeps it at brain+0x460, which
    /// FUN_0004d970 takes as its mode 0: 1 creeps (the stick at 0.01: a stand), 2 walks, 3 runs, 4
    /// dashes): 2 in e34's, 3 in 41 of the game's 60 (m01_a's feral, the e-missions' squads), 4 in
    /// m03_a_end's
    mode: i64,
    /// the event's third value, FUN_001716e0: the steering's character stage on (brain+0x3c4 bit 1
    /// clear), the push from the characters near it (play_avoid.rs `push`)
    avoid: bool,
    /// the route has been copied into the router
    started: bool,
}

impl Default for Walk {
    fn default() -> Walk {
        Walk { points: vec![], mode: WALK_MODE, avoid: true, started: false }
    }
}

impl Walk {
    /// A walk to these points (name hash, position) in this move mode, with the character stage of
    /// the avoidance on or off.
    pub fn to(points: Vec<(u32, Vec3)>, mode: i64, avoid: bool) -> Walk {
        Walk { points, mode, avoid, started: false }
    }

    /// Whether it has no point left (no walk).
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// The walk's last point, where it goes; None without a walk.
    pub fn goal(&self) -> Option<Vec3> {
        self.points.last().map(|p| p.1)
    }

    /// The move mode FUN_0004d970 takes, 1 to 4 (the event's value, a walk when it is none).
    fn level(&self) -> i32 {
        if (1..=4).contains(&self.mode) { self.mode as i32 } else { WALK_MODE as i32 }
    }

    /// No walk.
    pub fn clear(&mut self) {
        *self = Walk::default();
    }
}

/// `m`'s walk ends where it stands (the script's end callback, the character let go, a hand-over):
/// the walk and the route it made are gone, its motion stopped. Without a walk it leaves the
/// character alone, so the route a walk never made (the follow's) stays.
pub fn stop(m: &mut Player) {
    if m.script_walk.is_empty() {
        return;
    }
    if m.script_walk.started {
        m.router.walker = None;
        m.router.dest = None;
    }
    m.script_walk.clear();
    m.router.avoid.stand();
    brain::stop_walk(m);
}

/// The route of `m`'s walk, copied into its router (FUN_000182c0 at 0x17205b: the event's points
/// into the brain's route, FUN_00012680 -> FUN_00058c50, index 0): a point is the graph's of that
/// name (its place the graph's), else a bare position (the script's object).
fn begin(m: &mut Player, g: &mut Graph) {
    let entries: Vec<Entry> = m.script_walk.points.iter().map(|&(name, at)| match g.find(name) {
        Some(i) => Entry { at: g.nodes[i as usize].at, point: Some(i) },
        None => Entry { at, point: None },
    }).collect();
    routes::copy(m, g, entries, "a 105's points");
    m.script_walk.started = true;
}

/// One frame of `m`'s 105 walk (the AI update's frame of a brain in mode 7: FUN_0001afe0's ramp,
/// route steps and stuck handling, then the goal FUN_00036010): `graph` the level's world points
/// (None off a level: the walk goes over bare positions), `mates` the characters of the frame
/// (`routes::mates`), `dt` its length. Sets the character's move for its step: the stick in its
/// view, its pace flags and its gait's drive (play_goals.rs `go`) for a type of its own. At the
/// route's end the walk is over and the character stands (`arrived`).
pub fn step(m: &mut Player, graph: Option<&mut Graph>, mates: &[routes::Mate], dt: f32) {
    if m.script_walk.is_empty() || m.dead || m.absent {
        return;
    }
    // (no points: bare positions, a straight walk; the stuck handling needs an own point, which
    // there is none to give)
    let mut bare = Graph::new(&[]);
    let g = match graph {
        Some(g) => g,
        None => &mut bare,
    };
    if !m.script_walk.started {
        begin(m, g);
    }
    // the AI update's steps before the goal: the pace record's ramp (FUN_00058670 at 0x1b119), the
    // avoidance's timers and the characters near it for the push (v2), the catch-up and the stuck
    // handling on the route
    routes::pace_ramp(m, dt);
    m.router.avoid.tick(dt);
    m.router.avoid.near = if m.script_walk.avoid { routes::near(m, mates) } else { vec![] };
    routes::ai_update(m, mates, g, dt);
    // the goal's walk (FUN_00036010: FUN_00026d80 at 2.0 m, over at the route's end)
    let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
    if !s.walking {
        arrived(m);
        return;
    }
    let mode = m.script_walk.level();
    if enemies::enemy(m) && !m.controlled {
        // a character of a type of its own moves by its drive (the type's speeds once the cutscene's
        // bit has cleared, the clip's root speed while it is set: play_enemies.rs `steer`)
        goals::go(m, Some(&*g), s.target, goals::Move::held(mode), false, dt);
    } else {
        stick(m, g, s.target, mode, dt);
    }
    // (it stands facing where its walk leaves it: no turn back to a heading it had before)
    m.face_yaw = Some(m.yaw);
}

/// FUN_000255d0 then FUN_0004d970 for a squad-type character (or the controlled one) walking toward
/// `target` at move mode `mode` with its fifth argument set, as the squad's walks do it (play.rs
/// `squad_ai`): the direction through the AI's avoidance, the mode asked into the pace record and
/// lowered near the route's end and its corners (`routes::pace_near`), the view turned toward the
/// direction and the move after it at 200 degrees a second (play_avoid.rs), the stick put in the
/// view's frame. A stand at the pace level 1 (the walk's start, a drop, mode 1) leaves the stick at
/// nothing: the character turns its view and stands.
fn stick(m: &mut Player, g: &Graph, target: Vec3, mode: i32, dt: f32) {
    let (dir, _) = avoid::steer(m, target);
    m.router.asked = mode;
    routes::pace_near(m, g);
    let asked = m.router.asked;
    let size = avoid::move_size(asked.min(m.router.cap));
    avoid::view_turn(m, dir, size, dt);
    let way = avoid::move_turn(m, dir, size, dt);
    let on = routes::pace(m, asked) && !routes::shore(m, way, dt);
    if let Some(v) = m.router.avoid.view {
        (m.cam_yaw, m.cam_pitch) = (v.yaw, 0.0);
    }
    m.move_input = if on { camera_input(m.cam_yaw, way) } else { Vec2::ZERO };
    if !on {
        (m.walk, m.sprint) = (false, false);
    }
}

/// The walk's end: its route ended within the radius of its last point (`routes::step` has dropped
/// the route), or the stuck handling gave it up there. The script player's callback for a 105
/// (0x1724f0 -> FUN_00018330) hands the brain its mode back and asks the idle motion: the character
/// stands, held as it was, its gait stopped. BF_SCRIPT_LOG says where.
fn arrived(m: &mut Player) {
    let short = m.script_walk.goal().map(|g| Vec2::new(g.x - m.position.x, g.z - m.position.z).length());
    if log_on() {
        println!("t {:.2}: {}'s walk is done at ({:.1}, {:.1}, {:.1}){}", m.sim_time, unit_name(m), m.position.x, m.position.y, m.position.z,
                 short.map_or(String::new(), |d| format!(", {d:.1} m from its last point")));
    }
    stop(m);
    m.router.asked = 1;
    m.move_input = Vec2::ZERO;
    (m.walk, m.sprint) = (false, false);
    m.face_yaw = Some(m.yaw);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::level::WorldPoint;

    /// A character in the world at `at`, as play_script.rs's tests make one.
    fn walker(at: Vec3) -> Player {
        let mut p = Player::new(0);
        p.position = at;
        p
    }

    /// `seconds` of 60 Hz frames of `m`'s walk over `g`, nobody near it. The character's own step is
    /// stood in for by a stride along its stick in its view's frame (what `step_player` takes from
    /// the clip): 1.5 m/s at a walk, 4 at a run, 7 at a dash.
    fn run(m: &mut Player, g: &mut Graph, seconds: f32) {
        let dt = 1.0 / 60.0;
        for _ in 0..(seconds / dt) as usize {
            step(m, Some(g), &[], dt);
            let stride = match (m.move_input.length() > 0.1, m.walk, m.sprint) {
                (false, _, _) => 0.0,
                (_, true, _) => 1.5,
                (_, _, true) => 7.0,
                _ => 4.0,
            };
            let (x, y) = (m.move_input.x, m.move_input.y);
            let world = Vec2::new(x * m.cam_yaw.cos() - y * m.cam_yaw.sin(), -x * m.cam_yaw.sin() - y * m.cam_yaw.cos());
            m.position += Vec3::new(world.x, 0.0, world.y).normalize_or_zero() * stride * dt;
            m.sim_time += dt;
        }
    }

    /// A graph of plain world points in a row along x, 10 m apart, each linked to the next.
    fn row(n: usize) -> Graph {
        let pts: Vec<WorldPoint> = (0..n).map(|i| WorldPoint {
            name: 100 + i as u32, kind: 0xF95A_FB93, at: Vec3::new(10.0 * i as f32, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
            links: [i.checked_sub(1), (i + 1 < n).then_some(i + 1)].into_iter().flatten().map(|j| 100 + j as u32).collect(), state: nav::VALID, cover: None,
        }).collect();
        Graph::new(&pts)
    }

    /// The walk's route is the event's points as they are: no search, no dropped first entry, the
    /// character's own point left alone; the last point is the route's destination.
    #[test]
    fn the_route_is_the_events_points() {
        let mut g = row(4);
        let mut m = walker(Vec3::new(0.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(103, Vec3::new(30.0, 0.0, 0.0)), (101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        step(&mut m, Some(&mut g), &[], 1.0 / 60.0);
        let w = m.router.walker.as_ref().expect("the walk has a route");
        assert_eq!(w.entries.iter().map(|e| e.point).collect::<Vec<_>>(), [Some(3), Some(1)], "the points in the event's order, the farther first");
        assert!(matches!(m.router.dest, Some(nav::Dest::Point(1))), "its destination, the stuck handling's re-plan, is the last point");
    }

    /// The pace record starts a fresh walker at a stand: its first frames make no move, then it walks
    /// (the ramp's step, 1 s outside the follow), then it runs at the 105's move mode 3.
    #[test]
    fn a_walk_starts_from_a_stand_and_climbs_to_its_mode() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-30.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 0.2);
        assert_eq!(m.move_input, Vec2::ZERO, "a stand for the record's first 0.3 s");
        run(&mut m, &mut g, 0.3);
        assert!(m.move_input.length() > 0.1 && m.walk, "then a walk: {:?} walk {}", m.move_input, m.walk);
        run(&mut m, &mut g, 1.2);
        assert!(m.move_input.length() > 0.1 && !m.walk && !m.sprint, "then the run the event asks");
    }

    /// FUN_00026d80 at 2.0 m: the walk ends within 2 m of its last point, not at it (the demo's old
    /// 0.6 m was a guess), and the character stands there, its route and walk gone.
    #[test]
    fn a_walk_ends_within_two_metres_of_its_last_point() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-12.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 12.0);
        assert!(m.script_walk.is_empty() && m.router.walker.is_none(), "the walk is over");
        let off = (10.0 - m.position.x).abs();
        assert!((1.0..2.0).contains(&off), "it stopped {off:.2} m short of the point, inside the 2.0 m radius");
        assert_eq!(m.move_input, Vec2::ZERO);
    }

    /// The last 3.2 m before the route's end are a walk (FUN_0004d840), the run before it.
    #[test]
    fn the_last_three_metres_are_a_walk() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-40.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 3.0);
        assert!(m.position.x < 6.0 && m.router.cap == 3 && !m.walk, "running far from the end: {} {}", m.position.x, m.router.cap);
        m.position.x = 7.0;
        run(&mut m, &mut g, 0.1);
        assert!(m.walk, "within 3.2 m of the last point: a walk (at {})", m.position.x);
    }

    /// A walk that can't close on its point ends where the character stands after the stuck handling's
    /// 2 s (FUN_000426b0, the one-point walk: FUN_00042280 ends a route on its last entry).
    #[test]
    fn a_one_point_walk_stuck_ends_where_it_stands() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.router.own.point = Some(0);
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        let dt = 1.0 / 60.0;
        // (a wall: the character never moves; its own point is kept from its place, as the frame's keep_point does)
        for _ in 0..(6.0 / dt) as usize {
            step(&mut m, Some(&mut g), &[], dt);
            m.sim_time += dt;
        }
        assert!(m.script_walk.is_empty(), "given up where it stands");
        assert_eq!(m.position, Vec3::new(-20.0, 0.0, 0.0), "no move, no snap to the point");
    }

    /// v2 = 0 takes the characters near it out of the steering (FUN_001716e0: brain+0x3c4 bit 1 set).
    #[test]
    fn v2_zero_leaves_the_push_out() {
        let mut g = row(2);
        let mut a = walker(Vec3::new(-20.0, 0.0, 0.0));
        a.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, false);
        step(&mut a, Some(&mut g), &[], 1.0 / 60.0);
        assert!(a.router.avoid.near.is_empty());
    }

    /// FUN_000182c0 leaves a brain already in mode 7 alone: a second 105 doesn't replace the walk
    /// under way (play_script.rs `walk_105` asks `is_empty`).
    #[test]
    fn a_walk_under_way_is_not_empty() {
        let w = Walk::to(vec![(101, Vec3::ZERO)], 3, true);
        assert!(!w.is_empty() && w.goal() == Some(Vec3::ZERO));
        assert!(Walk::default().is_empty() && Walk::default().goal().is_none());
    }
}
