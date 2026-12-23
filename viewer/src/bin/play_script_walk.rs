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
//!    root speed times char+0x720 while the world's cutscene bit is set (play_speed.rs
//!    `cutscene_factor`; play_enemies.rs `steer`), the type's once it clears (m09_b's script clears
//!    it at 9.0 s, the marine's walk goes on);
//!  - **char+0x720** (`speed_factor`, #499): FUN_00048270, which the AI update runs after the goal
//!    in every brain mode (0x1b3cd), mode 7 included: for a squad brain the follow's speed record as
//!    the 105 found it (the 105 doesn't end the follow), 1.25 at the run or the dash the event asks
//!    and 1.0 at the walk and the stand of the pace record's ramp and in the last 3.2 m; 1.0 for the
//!    character a player controls (its record is off) and for a brain that isn't a squad's;
//!  - **v2** (FUN_001716e0): the steering's character stage (the push from characters near it) on
//!    for 1, off for 0 (brain+0x3c4 bit 1 = v2 is 0): 56 of the 60 events have 1, m09_x_level_over's
//!    four 0;
//!  - **the end**: the route's end reached (within 2.0 m of the last point, or the point's own radius
//!    when it has one) ends the walk (the script player's callback 0x1724f0, FUN_00018330: the
//!    character stands, held until the script lets go of it);
//!  - **the cut** (`cut`, #500): a 119's hold (v0 without v1, or v9 without v10: FUN_00129470 at
//!    0x17206d) on a character whose walk is still going switches its brain off (FUN_00129530), and
//!    nothing moves it any more: the walk ends where the character stands, with no arrival. 13 of the
//!    60 walks are behind such a hold, in four scripts: m09_x_intro, m09_x_level_over and
//!    m09_b_zone_out (four each) and m01_a_intro's feral (105 at 18.839 s, hold at 28.354 s, his
//!    walk done by then).
//!
//! **The demo's stopgap, not the game's** (`Lines`, `begin`, `straight`): a route with a jump's point
//! in it (kind 0x1a, 0x1b or 0x1c: m03_a_end's four) is walked in straight lines, as the demo walked
//! every 105 before #337 (a point reached within 0.6 m, or given up after 1 s without coming 0.1 m
//! closer), and so is the rest of a walk whose stuck handling finds no route round what stops it. The
//! game's walk goes off the edge at a 0x1b point whose next is a 0x1c one (FUN_000267b0 sets
//! brain+0x3c4 bit 12, the hinters let through); the demo has no such pass and holds an AI-steered
//! walker at a ledge (play.rs `ledge_ahead`), so the route walk left m03_a_end's Tex standing 2 m under
//! a landing point it never came within 0.6 m of, and he never reached his last one. Gone when the
//! ledge pass is (a follow-up ticket).
//!
//! A second 105 on a character that still walks one: the game's 0x171f7a runs all of it again except
//! FUN_000182c0's copy of the route (a brain already in mode 7 is left alone): v3 (FUN_000120d0), v2
//! (FUN_001716e0), v1's store at brain+0x460, FUN_001294a0 and FUN_00174dc0 and a new callback triple
//! (FUN_00171710) all happen again. The demo keeps the first walk with its mode and v2 (play_script.rs
//! `walk_105`): its own choice, which no script of the data tests (none sends a 105 to a character
//! whose walk is under way). The mode back at the end, and v0 (the script paused until the walk's
//! end: 0 in all 60), aren't modelled.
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

/// The move mode of a 105 whose second value says none (0, or a value out of 1-4): a walk,
/// FUN_0004d970's mode 2. The demo's choice: the game stores v1 at brain+0x460 as it is, and
/// brain init (FUN_00016ff0) sets that field to 3, so a v1 of 0 would leave the walk at whatever
/// the brain had. The data's 60 events all have 1-4, so nothing reaches it.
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
    /// the demo's stopgap (not the game's): the points walked in straight lines instead of the route,
    /// from the start for a route with a jump's point (`begin`), or the rest of the walk once the stuck
    /// handling's detour found no route (`straight`); None while the route walk goes on
    lines: Option<Lines>,
}

/// The demo's stopgap walk (see the module notes): the points left, in turn, and for the first the
/// closest the walker has come and how long since it last came LINE_PROGRESS closer. The straight
/// walk the demo gave every 105 before #337 (play_script.rs `held_step` on main, b918e84), kept for
/// the walks the route handling can't carry on. Not the game's.
#[derive(Clone, Debug)]
struct Lines {
    /// the points left, the first the one it walks to
    points: Vec<Vec3>,
    /// the closest (m, in the plane) it has come to the first
    best: f32,
    /// how long (s) since it last came LINE_PROGRESS closer
    stalled: f32,
}

impl Lines {
    /// A straight walk to these points, none reached yet.
    fn to(points: Vec<Vec3>) -> Lines {
        Lines { points, best: f32::INFINITY, stalled: 0.0 }
    }
}

/// A stopgap walker has reached its point within this (m, in the plane): the straight walk's number
/// before #337 (main's WALK_ARRIVE, a guess: the game's arrival is the route's 2.0 m).
const LINE_ARRIVE: f32 = 0.6;
/// A stopgap walker that hasn't come LINE_PROGRESS m closer to its point for LINE_STALL s is taken as
/// blocked and gives that point up (on to the next, or it stands): main's WALK_PROGRESS and WALK_STALL,
/// guesses of the straight walk (m09_a's startup sent Brutus to cover_point413 through a wall).
const LINE_PROGRESS: f32 = 0.1;
const LINE_STALL: f32 = 1.0;

impl Default for Walk {
    fn default() -> Walk {
        Walk { points: vec![], mode: WALK_MODE, avoid: true, started: false, lines: None }
    }
}

impl Walk {
    /// A walk to these points (name hash, position) in this move mode, with the character stage of
    /// the avoidance on or off.
    pub fn to(points: Vec<(u32, Vec3)>, mode: i64, avoid: bool) -> Walk {
        Walk { points, mode, avoid, started: false, lines: None }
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
///
/// The route's walker is dropped without `Walker::reset` (the graph isn't at hand here, as at the
/// hand-over that calls this): the `AVOID` bits on its entries' points are the friend-in-the-way
/// search's, which `routes::blocker` puts back when it is done, and a route a stuck re-plan made
/// has marked its last point `DESTINATION`, which stays set; the demo never reads that bit
/// (bf/nav.rs only sets and clears it), so nothing shows.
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
    // (no walk, no AI update's factor: the next AI frame sets its own, `squad_ai`)
    m.speed_boost = 1.0;
}

/// FUN_00048270's char+0x720 for `m` walking a 105 (the AI update's call after the goal, 0x1b3cd,
/// which mode 7 reaches too): the follow's speed record as it stands (`Follow::record`: the 105
/// changes the brain's mode, FUN_000182c0 sets brain+0x58 = 7, and not its goal, so the follow isn't
/// ended and its record stays as its last update left it, 1.25 and on unless its state 0 or 5 turned
/// it off) handed on at the pace level the walk's record is at now (`Router::cap`, after the AI
/// update's ramp and the goal's slow-down near the route's end: a run or a dash takes the factor, a
/// walk or a stand 1.0, `speed::record_boost`). 1.0 for the character a player controls (FUN_00018150
/// put its record off when the player took it, 0x181d3, and the brain's off update keeps char+0x720
/// at 1.0, 0x1a2a5) and for a type of its own (`enemies::enemy`: the demo's stand-in for a brain that
/// isn't a squad's). The game's test is the squad-brain bit, brain+0x3c4 bit 8, which FUN_00016ff0 sets
/// for a type with h_e78efbb2: the record's enable byte is set only in FUN_00017b60's squad branch,
/// 0x17d41, and FUN_00048270 returns at once without it, so the ferals and the colonists keep the
/// movement reset's 1.0, 0x12b61a. The confed marines of e01, e05, m01_a and the tutorial have
/// h_e78efbb2 true: they are squad brains in the game, and the stand-in gives them 1.0 whatever their
/// record holds.
///
/// Checked against m09_a's squad in the game (todo/m09-axe-doors log04 / log05: runs of 5.9, 5.4 and
/// 6.1 m/s for Tex, Flint and Hawk, 4.5 for Brutus, the player's; the clips' roots 4.81, 4.35, 5.03
/// and 4.55 m/s) and m09_x_intro (take03's callbacks, Tex 5.771 s and Flint 8.624 s).
fn speed_factor(m: &Player) -> f32 {
    if m.controlled || enemies::enemy(m) {
        return 1.0;
    }
    speed::record_boost(m.router.cap, m.follow.record, m.router.avoid.boost_off)
}

/// A squad member a script takes before its follow's first update has run in the demo has the speed
/// record that update leaves: 1.25 and on (FUN_00020b10, 0x20ece-0x20edb: every update, before the
/// state machine, whatever the state, and only state 0 within d1 and state 5 take it off, which a
/// member standing in formation with its leader near doesn't reach). In the game the brain loop runs
/// before the script manager in each world update (FUN_000d9770 at 0xd9b4f, FUN_00174270 at
/// 0xd9d18), so a squad member's first AI update is made before the first script event that reaches
/// it (m09_a's placed squad, held by the 119s of the script's first tick; m09_x's spawn copies, bound
/// a tick after the 119s at 0.0 miss them, then followed until their 105s). The demo's frame runs the
/// triggers and the script first and the AI after (`update_player`), and in m09_a and m09_x_intro
/// its 119s at 0.0 hold the members before the follow has ever run, so its record would be none and
/// the walk's factor 1.0 where the game's is 1.25 (take03's callbacks, m09_a's runs). Only for a
/// member in the follow's modes (FOLLOW and WINGMAN have the follow as their base goal; the
/// others' record, GUARD's and MOVE_OUT's, isn't the follow's to set), and never for a character a
/// player controls.
fn follow_ran(m: &mut Player) {
    let follows = matches!(m.command.mode, brain::Mode::Follow | brain::Mode::Wingman);
    if m.follow.has_run() || m.controlled || enemies::enemy(m) || !m.in_squad() || !follows {
        return;
    }
    if log_on() {
        println!("t {:.2}: {}: its follow hasn't run before the script took it (the demo's frame runs the script first): its speed record as the game's first AI update leaves it, {} and on",
                 m.sim_time, unit_name(m), speed::FOLLOW_BOOST);
    }
    m.follow.record = Some(speed::FOLLOW_BOOST);
}

/// The route of `m`'s walk, copied into its router (FUN_000182c0 at 0x17205b: the event's points
/// into the brain's route, FUN_00012680 -> FUN_00058c50, index 0): a point is the graph's of that
/// name (its place the graph's), else a bare position (the script's object).
///
/// A goal reset still pending on the router (`Router::stale`: a mode change or a hand-over, see
/// `orders::taken`) is carried out first, the old route dropped: `routes::ai_update` is what reads
/// it, and it runs in `step` after this, so the walk's own new route would be the one dropped (the
/// controlled character's walk ended at its first frame: #337's review, switch to a member then
/// m09_x_level_over). The router's own stop position (`Router::stop`, brain+0x1b4) goes too: the
/// AI update zeroes it every step of the game's brain (FUN_0001afe0 at 0x1b2c5-0x1b2d1, before
/// the goal runs), and nothing sets it in mode 7.
///
/// A route with a jump's point in it isn't copied at all: the demo's stopgap walks it in straight
/// lines (`Lines`, the module notes), as it did before #337.
fn begin(m: &mut Player, g: &mut Graph) {
    if std::mem::take(&mut m.router.stale) {
        m.router.drop_route(g);
    }
    m.router.stop = None;
    m.script_walk.started = true;
    // (the speed record the game's first AI update would have left, `follow_ran`)
    follow_ran(m);
    let entries: Vec<Entry> = m.script_walk.points.iter().map(|&(name, at)| match g.find(name) {
        Some(i) => Entry { at: g.nodes[i as usize].at, point: Some(i) },
        None => Entry { at, point: None },
    }).collect();
    if let Some(p) = entries.iter().filter_map(|e| e.point).find(|&p| jumps(g.nodes[p as usize].kind)) {
        if log_on() {
            println!("t {:.2}: {}: its route has a jump's point, {} (kind 0x{:x}), which the demo has no pass for: the demo's stopgap, not the game's: its {} points in straight lines",
                     m.sim_time, unit_name(m), routes::label(g, Some(p)), g.nodes[p as usize].kind, entries.len());
        }
        m.script_walk.lines = Some(Lines::to(m.script_walk.points.iter().map(|p| p.1).collect()));
        return;
    }
    routes::copy(m, g, entries, "a 105's points");
}

/// Whether a point of kind `kind` is a jump's (`nav::kind::JUMP`, `LANDING`, `LANDING_2`: FUN_00026520
/// and FUN_000267b0 take a walker off a ledge over them, which the demo's route walk can't do, see the
/// module notes).
fn jumps(kind: u8) -> bool {
    (nav::kind::JUMP..=nav::kind::LANDING_2).contains(&kind)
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
    // (the demo's stopgap, not the game's: the route given up, the points left in straight lines)
    if m.script_walk.lines.is_some() {
        line_step(m, dt);
        return;
    }
    // the AI update's steps before the goal: the pace record's ramp (FUN_00058670 at 0x1b119), the
    // avoidance's timers and the characters near it for the push (v2), the catch-up and the stuck
    // handling on the route
    routes::pace_ramp(m, dt);
    m.router.avoid.tick(dt);
    m.router.avoid.near = if m.script_walk.avoid { routes::near(m, mates) } else { vec![] };
    routes::ai_update(m, mates, g, dt);
    // (the stuck handling gave the route up for the stopgap: its straight walk goes on from here)
    if m.script_walk.lines.is_some() {
        line_step(m, dt);
        return;
    }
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
    // char+0x720, after the goal (FUN_00048270 at 0x1b3cd): the cutscene's move by the clip's root
    // takes it (play.rs `step_player`), and so does the type's run outside one (`speeds_of`)
    m.speed_boost = speed_factor(m);
    // (it stands facing where its walk leaves it: no turn back to a heading it had before)
    m.face_yaw = Some(m.yaw);
}

/// The demo's stopgap, not the game's: the stuck handling's detour (play_routes.rs `stuck`, FUN_00042280)
/// found no route for `m`'s 105 walk, so the route is given up and the points it had left (its current
/// entry on) are walked in straight lines (`line_step`), as the demo walked every 105 before #337.
/// What it stands in for: the game's walk goes over the jump and the drop of its route on the
/// 0x1a / 0x1b / 0x1c points (FUN_00026520, FUN_000267b0: at a 0x1b point whose next is a 0x1c one
/// it sets brain+0x3c4 bit 12, which lets the walker off the edge); the demo has no such pass, and its
/// AI-steered walkers are held at a ledge (play.rs `ledge_ahead`), so m03_a_end's Tex came down
/// beside the landing point (2 m under it, out of its 2.0 m), found nothing for the detour to search,
/// and stood there until the script's end (#337, the tester's check). A follow-up ticket gives the
/// walk its ledge pass; this goes with it. True when it took over (the stuck handling returns).
pub(super) fn straight(m: &mut Player, g: &mut Graph) -> bool {
    let Some(w) = m.router.walker.as_ref() else { return false };
    let rest: Vec<Vec3> = (w.index.max(0)..w.entries.len() as i32).filter_map(|i| w.entry_at(g, i)).collect();
    if rest.is_empty() {
        return false;
    }
    if log_on() {
        println!("t {:.2}: {}: no route round what stops its walk (the detour found none): the demo's stopgap, not the game's: its {} points left in straight lines",
                 m.sim_time, unit_name(m), rest.len());
    }
    m.script_walk.lines = Some(Lines { points: rest, best: f32::INFINITY, stalled: 0.0 });
    m.router.drop_route(g);
    true
}

/// One frame of the stopgap walk (`straight`): main's straight walk (play_script.rs `held_step` before #337).
/// The character faces its first point left and walks at it at the event's move mode (1 and 2 a walk, 3 a
/// run, 4 a dash), the stick straight ahead; a point reached (within LINE_ARRIVE in the plane) or given up
/// (LINE_STALL s without coming LINE_PROGRESS closer) is dropped for the next, and after the last the walk
/// is over (`arrived`: the character stands, as at the route's end). Its steering state and its brain's
/// walk are the held character's: none (`Avoid::stand`, `brain::held`, as main's squad loop did).
fn line_step(m: &mut Player, dt: f32) {
    let (mode, who, now) = (m.script_walk.mode, unit_name(m), m.sim_time);
    m.router.avoid.stand();
    brain::held(m);
    // (the speed record's factor isn't the stopgap's: it keeps main's walks, whose speed is the clip's root)
    m.speed_boost = 1.0;
    while let Some(lines) = m.script_walk.lines.as_mut() {
        let Some(&goal) = lines.points.first() else { break };
        let to = Vec2::new(goal.x - m.position.x, goal.z - m.position.z);
        let d = to.length();
        if d < lines.best - LINE_PROGRESS {
            (lines.best, lines.stalled) = (d, 0.0);
        } else {
            lines.stalled += dt;
        }
        if d > LINE_ARRIVE && lines.stalled < LINE_STALL {
            m.cam_yaw = (-to.x).atan2(-to.y);
            m.face_yaw = Some(m.cam_yaw);
            m.move_input = Vec2::new(0.0, 1.0);
            (m.walk, m.sprint) = (mode < 3, mode >= 4);
            return;
        }
        if d > LINE_ARRIVE && log_on() {
            println!("t {now:.2}: {who}: the stopgap's walk is stuck {d:.1} m short of its point: given up");
        }
        lines.points.remove(0);
        (lines.best, lines.stalled) = (f32::INFINITY, 0.0);
    }
    arrived(m);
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
    // (the view's yaw is the AI's; its pitch 0 is a guess carried over from the squad's walk, play.rs
    // `squad_ai`: no footage of a 105 walker checks where its aim points)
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
    let short = distance_short(m);
    if log_on() {
        println!("t {:.2}: {}'s walk is done at ({:.1}, {:.1}, {:.1}){}", m.sim_time, unit_name(m), m.position.x, m.position.y, m.position.z,
                 short.map_or(String::new(), |d| format!(", {d:.1} m from its last point")));
    }
    stop(m);
    stand(m);
}

/// How far (m, in the plane) `m` is from its walk's last point; None without a walk.
fn distance_short(m: &Player) -> Option<f32> {
    m.script_walk.goal().map(|g| Vec2::new(g.x - m.position.x, g.z - m.position.z).length())
}

/// `m` stands: the stick and the gait of its walk put to idle (the move asked a stand, no walk or
/// sprint flag) and its facing kept as it is, the idle motion the callback of a walk's end asks
/// (FUN_00018330) and a hold's brain-off method sends (0x1a390, `cut`).
fn stand(m: &mut Player) {
    m.router.asked = 1;
    m.move_input = Vec2::ZERO;
    (m.walk, m.sprint) = (false, false);
    m.face_yaw = Some(m.yaw);
}

/// A 119's hold on a character whose 105 walk is under way (#500): the walk is cut where the character
/// stands. Returns how far (m, in the plane) it is short of the walk's last point, or None when it has no
/// walk (the hold finds it standing: nothing to cut).
///
/// **What the game does** (the 119 handler 0x17206d, 0x17214b-0x172168): a 119 with v0 and not v1, or v9
/// and not v10, calls FUN_00129470 on the character. A 105 handed it to the script's movement with
/// char+0x834 bits 0 and 1 set (FUN_001294a0), and FUN_00129470 on a character with bit 1 set clears
/// it, sets bit 0 and applies the flags (FUN_00129530): the brain's switch-off, brain+0x14 bit 1
/// cleared and its method 0x1a390 (the move it asked zeroed, the character's command 0: MT_IDLE). The
/// brain loop then runs the brain's off update (0x1a220) in place of the AI update, so nothing steps
/// the route any more, and FUN_0012cb40 moves a character whose brain is off by **zero**: 0x12ccbe in
/// scripted play (the velocity char+0x470 / +0x478 zeroed too), 0x12cb74 outside it, which is
/// m09_x_level_over's case (no 122; the velocity is left there, and whether any of it shows is
/// unread). It doesn't glide: the legs' clips crossfade to the idle's, the body stays where it was.
/// The brain keeps its mode 7 and its route, which the same scripts' later 119s with v0 and v1
/// (FUN_001294a0: the brain back on) would walk on from, and the 105's end callback isn't run by the
/// hold: it comes with the script's end (0x1724f0 -> FUN_00018330). A 119 with v0 and v1 alone doesn't
/// cut, and one that releases as well (v9 with v10, last: FUN_001294c0, the brain back on) doesn't
/// either (`flags_119`).
///
/// **What the demo does**: `stop` (the walk, the route's walker and destination, the avoidance, the
/// brain's walk), the stick and the gait to idle as at an arrival (`stand`), no arrival (the walk's
/// end callback is the script's end pass: play_script.rs `end_pass`), and the clips the character is
/// playing played in place from now on: the demo moves a character by its clips' root motion, and
/// the run it was in fades out over FADE = 0.2 s with its weight, which would carry the body on
/// another 0.1 s of its speed (0.45-0.6 m), where the game moves it not at all (the layers' `in_place`
/// flag, which a 104's clip has too: root moving nothing, play.rs `step_player`; not `script`, the
/// 104's own clip's easing, so a cut leaves a character's clips no 104's). Not modelled: the later
/// 119s' resume of the walk (m09_x_intro's at 12.0 s, 0.04 s before the script's end: the tap has the
/// characters 0.3 m on at the end burst); the brain's mode 7 and route are gone with the walk.
///
/// Checked against take03's tap (todo/232-campaign-cutscenes `take03-m09x-intro-and-m09b-startup.script.log`:
/// the character's place at each event's hit): Brutus (94.4, -97.1) at his 8.0 s hold and Hawk
/// (94.4, -101.6) at his 10.0 s one, 5.05 and 4.32 m short of their last points (wpoint481 at (94.02,
/// -92.06), wpoint1001 at (98.61, -102.58)). The demo's cuts (m09_x_intro, `BF_CHARACTER=brutus`): Brutus
/// at (94.2, -97.1), 5.1 m short, and Hawk at (94.5, -101.5), 4.3 m short, both within 0.2 m of the tap's
/// places (nav/script-walks.md "Verified (#500)").
pub fn cut(m: &mut Player) -> Option<f32> {
    let short = distance_short(m)?;
    stop(m);
    stand(m);
    for layer in &mut m.layers {
        layer.in_place = true;
    }
    Some(short)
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

    /// v2 (FUN_001716e0: brain+0x3c4 bit 1 = v2 is 0) decides whether a character near the walker
    /// pushes it: with 1 a mate 1 m ahead of it is in the steering's push stage (it is the stage that
    /// makes the direction), with 0 it isn't (the plain direction to the route's point). The check
    /// is on the walker's own frame, with the mate in reach (the first version of this test gave it
    /// none, so it proved nothing).
    #[test]
    fn v2_decides_whether_a_mate_pushes_the_walker() {
        let mut g = row(2);
        let mut seen = vec![];
        for v2 in [true, false] {
            let mut a = walker(Vec3::new(-20.0, 0.0, 0.0));
            a.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, v2);
            // (the mate 1 m ahead of where the walker faces: yaw 0 faces -z, so 1 m toward -z)
            let mut b = Player::new(1);
            b.position = a.position + Vec3::new(0.2, 0.0, -1.0);
            let mates = routes::mates(&a, &[b]);
            step(&mut a, Some(&mut g), &mates, 1.0 / 60.0);
            let (_, stage) = avoid::steer(&mut a, Vec3::new(10.0, 0.0, 0.0));
            seen.push((a.router.avoid.near.len(), stage));
        }
        assert_eq!(seen, [(1, avoid::Stage::Push), (0, avoid::Stage::Plain)], "v2 = 1 then v2 = 0");
    }

    /// A goal reset still pending on the router (`Router::stale`: what `orders::taken` sets when
    /// control passes to a character) is carried out before the walk's route is copied, not after it:
    /// the walk is under way after its first step. Before the fix `routes::ai_update` took the flag
    /// after `begin` and dropped the route the walk had just made, so the controlled character's
    /// walk ended at its first frame (#337's review: switch to a member, then m09_x_level_over).
    #[test]
    fn a_pending_goal_reset_doesnt_end_the_walk() {
        let mut g = row(3);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.router.stale = true;
        m.script_walk = Walk::to(vec![(102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        step(&mut m, Some(&mut g), &[], 1.0 / 60.0);
        assert!(!m.script_walk.is_empty() && m.router.walking(), "the walk is under way after its first step");
        assert!(!m.router.stale, "and the reset has been carried out");
    }

    /// The router's own stop position (brain+0x1b4) is cleared as the walk begins: the game's AI
    /// update zeroes it every step (FUN_0001afe0 at 0x1b2c5-0x1b2d1), so a goal's stop point from before
    /// the cutscene doesn't hold the walk's pace.
    #[test]
    fn a_walk_begins_with_no_stop_position() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.router.stop = Some(Vec3::new(-19.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        step(&mut m, Some(&mut g), &[], 1.0 / 60.0);
        assert!(m.router.stop.is_none());
    }

    /// A graph of plain world points in a row (as `row`) whose point `jump` is of the type `ty`.
    fn row_with(n: usize, jump: usize, ty: u32) -> Graph {
        let pts: Vec<WorldPoint> = (0..n).map(|i| WorldPoint {
            name: 100 + i as u32, kind: if i == jump { ty } else { 0xF95A_FB93 }, at: Vec3::new(10.0 * i as f32, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
            links: [i.checked_sub(1), (i + 1 < n).then_some(i + 1)].into_iter().flatten().map(|j| 100 + j as u32).collect(), state: nav::VALID, cover: None,
        }).collect();
        Graph::new(&pts)
    }

    /// The demo's stopgap (not the game's), by the route: a jump's point on the event's points (a
    /// 0x1c landing here, as m03_a_end's four walks have) gives no route and the points in straight
    /// lines (`Lines`: arrival 0.6 m, as the demo's straight walk was before #337); the others get the route.
    #[test]
    fn a_route_with_a_jumps_point_goes_in_straight_lines() {
        let mut g = row_with(3, 1, 0x085B_36D2);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0)), (102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 0.1);
        assert!(m.script_walk.lines.is_some() && m.router.walker.is_none(), "straight lines, no route");
        run(&mut m, &mut g, 12.0);
        assert!(m.script_walk.is_empty(), "the walk is over");
        let off = (20.0 - m.position.x).abs();
        assert!(off < 0.8, "it came within the straight walk's 0.6 m of its last point (its stride's step on): {off:.2} m short");
        let mut g = row(3);
        let mut other = walker(Vec3::new(-20.0, 0.0, 0.0));
        other.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0)), (102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        run(&mut other, &mut g, 0.1);
        assert!(other.script_walk.lines.is_none() && other.router.walker.is_some(), "no jump's point: the route walk");
    }

    /// The stopgap's stall rule (the demo's straight walk before #337): a point it can't come
    /// 0.1 m closer to for a second is given up for the next, and after the last the walk is over.
    #[test]
    fn a_straight_walk_gives_up_a_point_it_cannot_close_on() {
        let mut g = row_with(3, 1, 0x085B_36D2);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0)), (102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        let dt = 1.0 / 60.0;
        // (a wall: it never moves)
        for _ in 0..(0.5 / dt) as usize {
            step(&mut m, Some(&mut g), &[], dt);
        }
        assert_eq!(m.script_walk.lines.as_ref().map(|l| l.points.len()), Some(2), "both points left after half a second");
        for _ in 0..(0.7 / dt) as usize {
            step(&mut m, Some(&mut g), &[], dt);
        }
        assert_eq!(m.script_walk.lines.as_ref().map(|l| l.points.len()), Some(1), "the first given up after a second stalled");
        for _ in 0..(1.2 / dt) as usize {
            step(&mut m, Some(&mut g), &[], dt);
        }
        assert!(m.script_walk.is_empty(), "the second too: the walk is over, where it stands");
    }

    /// The stopgap by the stuck handling (the module notes): where the detour finds no route round what
    /// stops a walk (here the walker's own point, the current entry and the next are taken out of one
    /// search and the row has no other way), the rest of the points are walked in straight lines
    /// instead of the game's re-route, and the walk ends at the last of them.
    #[test]
    fn a_detour_with_no_route_goes_on_in_straight_lines() {
        let mut g = row(3);
        let mut m = walker(Vec3::new(-20.0, 0.0, 0.0));
        m.router.own.point = Some(0);
        m.script_walk = Walk::to(vec![(100, Vec3::new(0.0, 0.0, 0.0)), (101, Vec3::new(10.0, 0.0, 0.0)), (102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        let dt = 1.0 / 60.0;
        // (a wall for the stuck rule's 2 s, after the pace record's 0.3 s stand: the character never moves)
        for _ in 0..(6.0 / dt) as usize {
            step(&mut m, Some(&mut g), &[], dt);
            m.sim_time += dt;
            if m.script_walk.lines.is_some() {
                break;
            }
        }
        assert!(m.script_walk.lines.is_some() && m.router.walker.is_none(), "the route given up for straight lines");
        assert!((2.0..3.0).contains(&m.sim_time), "after the stuck rule's 2 s: {:.2}", m.sim_time);
        assert_eq!(m.script_walk.lines.as_ref().map(|l| l.points.len()), Some(3), "all three points left");
        m.router.own.point = None;
        run(&mut m, &mut g, 14.0);
        assert!(m.script_walk.is_empty(), "the walk is over at the last of them");
        assert!((20.0 - m.position.x).abs() < 0.8, "at the last point: {}", m.position.x);
    }

    /// char+0x720 of a squad member's 105 walk (#499, FUN_00048270 at 0x1b3cd): the follow's record, 1.25 and on,
    /// as the 105 found it, taken at the run the event asks, not at the stand and the walk of the pace record's
    /// ramp (0.3 s, then 1.0 s) nor in the last 3.2 m, where the walk drops back to one; and given back by `stop`.
    #[test]
    fn a_squad_walker_runs_at_the_follows_record() {
        let mut g = row(2);
        let mut m = walker(Vec3::new(-60.0, 0.0, 0.0));
        m.follow.record = Some(speed::FOLLOW_BOOST);
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 0.2);
        assert_eq!((m.router.cap, m.speed_boost), (1, 1.0), "the stand takes no factor");
        run(&mut m, &mut g, 0.5);
        assert_eq!((m.router.cap, m.speed_boost), (2, 1.0), "nor the walk");
        run(&mut m, &mut g, 1.2);
        assert_eq!((m.router.cap, m.speed_boost), (3, speed::FOLLOW_BOOST), "the run takes the record");
        m.position.x = 7.0;
        run(&mut m, &mut g, 0.1);
        assert_eq!(m.speed_boost, 1.0, "within 3.2 m of the last point it walks, and the factor goes");
        m.speed_boost = speed::FOLLOW_BOOST;
        stop(&mut m);
        assert_eq!(m.speed_boost, 1.0, "no walk, no AI update's factor");
    }

    /// Who has no factor (#499): the character a player controls (FUN_00018150 put its record off,
    /// 0x181d3), a brain that isn't a squad's (the record's enable byte, FUN_00017b60 at 0x17d41), a record
    /// the follow turned off (state 0 within d1, state 5) and one the feelers' timer holds off (FUN_00018c40).
    #[test]
    fn the_controlled_the_types_of_their_own_and_a_record_off_have_no_factor() {
        let at_a_run = |edit: fn(&mut Player)| {
            let mut m = walker(Vec3::ZERO);
            m.follow.record = Some(speed::FOLLOW_BOOST);
            m.router.cap = 3;
            edit(&mut m);
            speed_factor(&m)
        };
        assert_eq!(at_a_run(|_| {}), speed::FOLLOW_BOOST, "an AI squad member at a run");
        assert_eq!(at_a_run(|m| m.controlled = true), 1.0, "the one a player controls");
        assert_eq!(at_a_run(|m| m.kind = 0x0120_8936), 1.0, "a feral colonist, a type of its own");
        assert_eq!(at_a_run(|m| m.follow.record = None), 1.0, "its follow took the record off");
        assert_eq!(at_a_run(|m| m.router.avoid.boost_off = 1.0), 1.0, "a feeler's hit holds it off");
    }

    /// A squad member in the follow's modes whose follow hasn't run before its script took it has the record
    /// that first update leaves (`follow_ran`, #499); a member in another mode, the character a player
    /// controls and a type of its own don't.
    #[test]
    fn a_member_taken_before_its_follow_ran_has_the_first_updates_record() {
        let mut m = walker(Vec3::ZERO);
        assert_eq!(m.command.mode, brain::Mode::Follow, "the squad's start mode");
        follow_ran(&mut m);
        assert_eq!(m.follow.record, Some(speed::FOLLOW_BOOST));
        let mut wing = walker(Vec3::ZERO);
        wing.command.mode = brain::Mode::Wingman;
        follow_ran(&mut wing);
        assert_eq!(wing.follow.record, Some(speed::FOLLOW_BOOST), "WINGMAN's base goal is the follow too");
        let others: [fn(&mut Player); 4] = [|m| m.command.mode = brain::Mode::Guard, |m| m.command.mode = brain::Mode::MoveOut,
                                            |m| m.controlled = true, |m| m.kind = 0x0120_8936];
        for edit in others {
            let mut m = walker(Vec3::ZERO);
            edit(&mut m);
            follow_ran(&mut m);
            assert_eq!(m.follow.record, None);
        }
    }

    /// A second 105 on a character that walks one leaves the first walk as it is (the demo's choice,
    /// see the module notes: the game runs v1, v2 and v3 again and only FUN_000182c0's copy of the
    /// route is skipped; no script of the data sends one); play_script.rs `walk_105` asks `is_empty`.
    #[test]
    fn a_walk_under_way_is_not_empty() {
        let w = Walk::to(vec![(101, Vec3::ZERO)], 3, true);
        assert!(!w.is_empty() && w.goal() == Some(Vec3::ZERO));
        assert!(Walk::default().is_empty() && Walk::default().goal().is_none());
    }

    /// One crossfade layer of a gait clip, as the character stack has it while it runs (play.rs
    /// `step_player`: root motion on, `script` off).
    fn gait_layer(clip: usize, weight: f32) -> Layer {
        Layer { clip, time: 0.3, weight, once: false, rate: 1.0, fade: 0.2, script: false, in_place: false, kind: None, sway: None }
    }

    /// A 119's hold on a runner (#500, FUN_00129470 -> FUN_00129530: the brain off, nothing moves it):
    /// the walk, its route and its stick are gone where the character stands, `cut` says how far short
    /// of its last point that is, and every clip it plays goes in place from now on (the layers' `in_place`
    /// flag, so the run fading out over 0.2 s doesn't carry the body on; `script`, a 104's own clip, is left
    /// alone). Nothing steps it afterwards.
    #[test]
    fn a_hold_cuts_a_running_walk_where_it_stands() {
        let mut g = row(3);
        let mut m = walker(Vec3::new(-30.0, 0.0, 0.0));
        m.script_walk = Walk::to(vec![(102, Vec3::new(20.0, 0.0, 0.0))], 3, true);
        run(&mut m, &mut g, 3.0);
        assert!(m.move_input.length() > 0.1 && m.router.walker.is_some(), "running its walk: {:?}", m.move_input);
        m.layers = vec![gait_layer(7, 0.3), gait_layer(9, 0.7)];
        let at = m.position;
        let short = cut(&mut m).expect("a walk under way is cut");
        assert!((short - (20.0 - at.x).abs()).abs() < 1e-4, "how far short of the last point: {short} for {at:?}");
        assert!(m.script_walk.is_empty() && m.router.walker.is_none() && m.router.dest.is_none(), "no walk, route or destination");
        assert_eq!((m.move_input, m.walk, m.sprint), (Vec2::ZERO, false, false), "the stick and the gait at idle");
        assert_eq!(m.face_yaw, Some(m.yaw), "facing as it is");
        assert!(m.layers.iter().all(|l| l.in_place && !l.script), "its clips played in place from now on, none of them a 104's");
        run(&mut m, &mut g, 2.0);
        assert_eq!(m.position, at, "nothing moves it again");
    }

    /// A clip a cut played in place that is asked for again as the top layer (a walk cut and let go in the same
    /// frame, its run wanted on: play.rs `step_player` makes no new layer for it) has its root back, so the body
    /// moves again; a 104's clip stays in place.
    #[test]
    fn a_cut_clip_wanted_again_moves_the_body_again() {
        let mut m = walker(Vec3::ZERO);
        m.script_walk = Walk::to(vec![(101, Vec3::new(10.0, 0.0, 0.0))], 3, true);
        m.layers = vec![gait_layer(7, 1.0)];
        cut(&mut m).expect("a walk under way is cut");
        assert!(m.layers[0].in_place);
        m.layers[0].wanted_again();
        assert!(!m.layers[0].in_place, "the run asked for again has its root back");
        let mut a_104s = Layer { script: true, in_place: true, ..gait_layer(9, 1.0) };
        a_104s.wanted_again();
        assert!(a_104s.in_place, "a 104's clip stays in place");
    }

    /// A hold on a character with no walk (one that arrived, one still standing in its 0.0 hold, a walk the
    /// cut took already) finds nothing to cut: no distance, and its clips and its stick are left alone.
    #[test]
    fn a_hold_with_no_walk_cuts_nothing() {
        let mut m = walker(Vec3::new(1.0, 0.0, 2.0));
        m.layers = vec![gait_layer(7, 1.0)];
        m.move_input = Vec2::new(0.0, 1.0);
        assert!(cut(&mut m).is_none(), "no walk: nothing to cut");
        assert!(!m.layers[0].in_place, "its clip keeps its root motion");
        assert_eq!(m.move_input, Vec2::new(0.0, 1.0), "the stick is not the walk's to put down");
    }
}
