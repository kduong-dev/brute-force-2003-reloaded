//! Calling for help (#388, part F of #26; viewer/docs/brain/calling-for-help.md): what a level character's
//! brain tells the friends round it when it starts to fight or dies, and what a friend does with it. Every
//! function cited is in viewer/docs/code-map/ai.md, "AI"; the reading is todo/26-enemy-behaviour/leads.md §9,
//! corrected and completed from the asm (viewer/docs/brain/calling-for-help.md lists what changed), and checked
//! against todo/132-mutants take08, which shows the friends' answers but no call being made.
//!
//!  - **Who is told** (the friend filter, FUN_00023990 and its test 0x5de30, walked by FUN_0004d520; `deliver`):
//!    every other character, alive and in the world, whose team the origin's sensor does not call hostile
//!    (`damage::hostile`: its own side, and the neutrals), within the radius of the origin's node position
//!    (the hips: 3D, inclusive, the squared test FUN_0004beb0). The class test FUN_00162d00 lets every
//!    character through (it refuses an object whose type has +0xa8 bit 11, the inventory items). The post
//!    goes to the friend's brain (FUN_0004b8f0: the message handler 0x3dce0 -> the queue FUN_0003dbb0), so a
//!    character with no brain is told nothing: the squad's members and the test map's NPCs, whose personalities
//!    answer the alarms at -1 or have no entry for them.
//!  - **EVT_ALARM_CLOSE_RANGE (37) at 15 m** is posted by the start of every attack goal, first of all its acts
//!    (`call`): GOAL_ATTACK 0x2e538, ATTACK_VARY 0x2caf8 (after its home-edge refusal), ATTACK_GUARD (and
//!    GUARD_CROUCH, which starts it) 0x31943, ATTACK_SNIPE 0x35ca3, and the cover pick FUN_0002f270 at 0x2f35c
//!    when its target is seen with a clear ray (before the reach test that can refuse the goal): each needs a
//!    target with a contact entry. Its subject (FUN_00023b20's object slot) is **the entry's +0x48: the
//!    target's own world point as of the last time it was seen** (FUN_00054950 writes char+0x24c there each
//!    time it sees a character, FUN_00054810 at the entry's making), not the target: `note` keeps it. GOAL_ALERT's
//!    EVT_ALARM_LONG_RANGE (38, 40 m, a contact as its subject) is #389's and would use the same post.
//!  - **EVT_FRIEND_DEATH_NOISE (86) at 15 m** is posted by a character's brain when it dies and its killer is a
//!    character (the handler's death case, 0x3e670: FUN_00012320(0x56) with the killer as the contact), from the
//!    dead character's position (`died`, play.rs `take_hit`).
//!  - **What a friend does** (`run`, the receiving half of the goal machine FUN_0003abe0 / FUN_0003b580 as far as
//!    these events go). The call joins the brain's event queue (`arrive`: a call about the same thing refreshes the
//!    one queued, FUN_000161b0) with its personality entry's priority and decay (`Queued`): `default`'s 37 at 14.3
//!    -> GOAL_INVESTIGATE, 38 at 14.1 -> GOAL_INVESTIGATE, 86 at 12 -> NOOP spawning USER9 (77: INVESTIGATE_GUARD
//!    at 99), USER1 (69: HIDE 1 : HIDE_SLOPPY 1 : INVESTIGATE_GUARD 0 at 15.1, with the quick goal ADD OBJ TO
//!    CONTACTS) and RETURN_HOME (31); the guards' h_0bb586cf line answers 37 and 38 at -1 (never: below
//!    EVT_BASE's 1), 86 with INVESTIGATE_GUARD at 15 and spawns USER1 and RETURN_HOME. The front of the queue is
//!    taken when nothing outranks it (`outrank`: the fight's 18, PATH_TOWARD_HOME's 20.19, the base goal's 1,
//!    RETURN_HOME's 1.5, which the caller tells); **a call with the decay 86.86 that isn't the front when the AI
//!    step ends is removed** (FUN_0001b4b0's second pass), so a brain in a fight, or on its way home, never
//!    hears one, and USER1 of `default` is lost to USER9 above it. A draw whose goals all refuse drops the event.
//!  - **GOAL_INVESTIGATE (11)** (start 0x32890, update FUN_00032980; `start`, `update`): its point is the event's
//!    object (the goal record's +0x14, which FUN_00058b60 fills from it), else the record's contact's own world
//!    point (FUN_000329f0); it is **refused when the point lies outside the brain's home area** (FUN_00023630
//!    at 0x328c4), then INVESTIGATE_GUARD's start (0x33ea0; `guard_turn`) is tried: it returns 1 when the brain
//!    has to **turn**, and INVESTIGATE_CLOSE's start (0x32aa0) otherwise: a route to the point, which refuses the goal
//!    without one. The turn is GOAL_TURN's update (0x33c80: a walk, FUN_0004d970 mode 2, toward a place 10 m along the
//!    way, done once the facing is within acos 0.98 of it), then CLOSE's update (0x32b90): the route walked at 2 m
//!    at **mode 3, a run**, done at its end. INVESTIGATE_GUARD (13) alone, where USER9 and the guards' death noise
//!    send it, is the turn.
//!  - **Not modelled**: the look left and right (CT_LOOK_LEFT / RIGHT, GUARD's update states 0 and 1, which its start
//!    never leaves the state at: not reached as read), HIDE and HIDE_SLOPPY (struck out: #26 part H), the bark
//!    e4e3a0db the alarm's case plays, the quick goal h_17b8a295, a goal pushed over another (one slot here:
//!    the one under is not restarted after it), and the character's goal after it is done (nothing: the base
//!    goal's EVT_BASE draws again).
//!
//! Test hooks: `BF_ALARM_LOG=1` (or `BF_BRAIN_LOG=1`): each call with who it reached and who it didn't (and why:
//! hostile, no brain, too far, with the distances), what each friend does with it (the draw, its refusals, the
//! turn and the walk, the end); `BF_TEST_ALARM=<s>,<name>[,long|death][;...]`: at s seconds the level character
//! whose brain is named `name` posts EVT_ALARM_CLOSE_RANGE with the controlled character's own world point as its
//! subject, as its attack goal's start would (`long`: EVT_ALARM_LONG_RANGE at 40 m; `death`: EVT_FRIEND_DEATH_NOISE
//! with the controlled character as its killer).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::nav::{self, Dest, Graph};
use bf_viewer::bf::personality::{EventEntry, QG_ADD_CONTACT};

use super::goals::{self, Move};
use super::*;

/// The hooks' and the delivery's systems: BF_TEST_ALARM, and the posts of the frame's characters taken to the
/// friends round them once the characters have stepped (`deliver`; the friends take them at their next step,
/// which the game's brain, a frame behind or ahead of the poster in the world's list, does too).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, test_hook.after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
    app.add_systems(Update, deliver.after(update_player).run_if(in_state(AppState::Playing)));
}

/// The events (the EVT_ name table 0x3bdb9c): EVT_ALARM_CLOSE_RANGE 37, EVT_ALARM_LONG_RANGE 38,
/// EVT_FRIEND_DEATH_NOISE 86, and the ones its entry spawns, EVT_USER1 69, EVT_USER9 77, EVT_RETURN_HOME 31.
pub const EVT_ALARM_CLOSE_RANGE: i64 = 37;
pub const EVT_ALARM_LONG_RANGE: i64 = 38;
pub const EVT_FRIEND_DEATH_NOISE: i64 = 86;
const EVT_RETURN_HOME: i64 = 31;
/// The goals they draw (the GOAL_ name table 0x3bcbb4): GOAL_INVESTIGATE 11, GOAL_INVESTIGATE_GUARD 13, GOAL_NOOP
/// 86 (the draw that consumes the event), and the two the demo doesn't run, GOAL_HIDE 5 and GOAL_HIDE_SLOPPY 123.
pub const GOAL_INVESTIGATE: i64 = 11;
pub const GOAL_INVESTIGATE_GUARD: i64 = 13;
const GOAL_NOOP: i64 = 86;
/// How far the attack goals' posts reach (m): 0x41700000 at 0x2e58e, 0x2cb48, 0x3198e and 0x35ce3, and the death
/// noise's, pushed at 0x3e684 (15.0), against the radius GOAL_ALERT's LONG_RANGE has (0x42200000, 40.0: #389).
pub const CLOSE_RADIUS: f32 = 15.0;
pub const LONG_RADIUS: f32 = 40.0;
pub const DEATH_RADIUS: f32 = 15.0;
/// A personality entry's decay of exactly this (h_f167afaa 86.86, between 0x3a53a0 and 0x3a53a4) is no decay:
/// FUN_0001b4b0's second pass removes such an event from the queue when it isn't the front at the end of the AI
/// step.
const ONE_SHOT: f32 = 86.86;
/// How long a call waits for its friend's step (s): a character a script holds or a reaction floors takes no step
/// for a while, and the game's brain would have taken or dropped the call at its next one. The demo's guess.
const STALE: f32 = 0.5;
/// GOAL_INVESTIGATE_GUARD's start gates on the point's distance from the character's position record (the hips): over
/// FLT_EPSILON (0x3a4ffc: 1.19e-7) and at most 200 m (0x3a52dc), and it only looks for a route to turn toward when
/// the point is under 80 m (0x3a5240; the search is held to the same 80, DAT_004021a8 at 0x3416b).
const GUARD_NEAR: f32 = 1.192_092_9e-7;
const GUARD_FAR: f32 = 200.0;
const GUARD_ROUTE: f32 = 80.0;
/// The same start's memory of the last point it took (brain+0x65c; brain+0x658 is zeroed and nothing counts it up, so
/// it always reads "recent"): the new point is refused when it is over 1.4 (0x3a5530) times as far as that one, when it
/// lies within 0.4 (0x3a51fc) of that one's distance of it, or when its bearing is within 0.8 (0x3a5014) in cosine of
/// that one's (0x34014-0x34135).
const PREV_FAR: f32 = 1.4;
const PREV_NEAR: f32 = 0.4;
const PREV_COS: f32 = 0.8;
/// The turn's facing test (FUN_000339c0's 0x3f7ae148, 0.98) and how far ahead the turn's walk is aimed (FUN_000337f0's
/// one-entry route, 10 m along the way), and its mode (0x33e3e-0x33e4a: FUN_0004d970(.., 2, 1, 0), a walk held to the
/// pace level).
const FACING_COS: f32 = 0.98;
const TURN_AHEAD: f32 = 10.0;
const TURN_MODE: i32 = 2;
/// CLOSE's mode (0x32890: [holder+0x5f8] = 3; its update 0x32c4a passes it): a run, held to the pace level with the
/// pace near the route's end.
const CLOSE_MODE: i32 = 3;
/// How long the demo lets a turn go on before it gives it up (s): the game's GOAL_TURN has the route stuck handling
/// (FUN_000426b0, 2 s) behind it and no limit of its own that was read. A guess, against a body that can't turn.
const TURN_LIMIT: f32 = 3.0;

/// What an event is about: the event's object slot (FUN_00023b20: a world point, the node), its contact slot
/// (FUN_00012320: a character), or nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Subject {
    Point(u32),
    Contact(Who),
    None,
}

/// A call a brain made, for `deliver`: the event, how far it reaches, who made it, its side and where it stood
/// (its node position) when it did, and what it is about; `why` says what made it and `time` when, for the log.
#[derive(Clone, Debug)]
pub struct Post {
    event: i64,
    radius: f32,
    from: Who,
    team: u8,
    at: Vec3,
    subject: Subject,
    why: &'static str,
    /// the poster's clock when it posted (the log's)
    time: f32,
}

/// A call delivered to a brain and not taken yet: the event, what it is about, who made it and when it came.
#[derive(Clone, Copy, Debug)]
struct Call {
    event: i64,
    subject: Subject,
    from: Who,
    at: f32,
}

/// An event in the brain's queue (the heap at brain+0x404, FUN_0003d970): its personality entry's priority and
/// whether its decay is the one-shot 86.86, what it is about, and whether its goal runs (`own`: the event stays
/// queued while its goal does, and the pop takes it away).
#[derive(Clone, Copy, Debug)]
struct Queued {
    event: i64,
    priority: f32,
    one_shot: bool,
    subject: Subject,
    from: Who,
    own: bool,
}

/// What a goal is doing: turning toward the way to its point (INVESTIGATE_GUARD), or walking to it (CLOSE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Turn,
    Close,
}

/// GOAL_INVESTIGATE (11) or GOAL_INVESTIGATE_GUARD (13) while it runs: its id, its event's priority (what
/// outranks it pauses it), what that event was about, the point it goes to (its node) and the place it turns
/// toward, its phase and how long it has been in it, and whether something outranks it now (`paused`: the fight,
/// PATH_TOWARD_HOME; the record stays on the goal stack and its start runs again when it is on top).
#[derive(Clone, Debug)]
struct Goal {
    id: i64,
    priority: f32,
    subject: Subject,
    point: u32,
    face: Vec3,
    phase: Phase,
    time: f32,
    paused: bool,
}

/// A character's calling-for-help state (`Goals::alarm`): the calls it made this frame, the calls delivered to it
/// and its queue of them, the goal they drew, the point its INVESTIGATE_GUARD last took (brain+0x65c), and the
/// own world point of each contact as it was when last seen (the contact entry's +0x48).
#[derive(Clone, Debug, Default)]
pub struct State {
    out: Vec<Post>,
    inbox: Vec<Call>,
    queue: Vec<Queued>,
    goal: Option<Goal>,
    prev: Option<Vec3>,
    points: Vec<(Who, u32)>,
}

impl State {
    /// The goal the watch and the log name while it runs (BF_GOAL_WATCH, `Goals::now_name`).
    pub fn name(&self) -> Option<&'static str> {
        self.goal.as_ref().filter(|g| !g.paused).map(|g| match (g.id, g.phase) {
            (GOAL_INVESTIGATE_GUARD, _) => "INVESTIGATE_GUARD: turns",
            (_, Phase::Turn) => "INVESTIGATE: turns",
            (_, Phase::Close) => "INVESTIGATE: runs to the point",
        })
    }

    /// The target's own world point as of the last time the brain saw it (the contact entry's +0x48).
    fn point_of(&self, who: Who) -> Option<u32> {
        self.points.iter().find(|p| p.0 == who).map(|p| p.1)
    }
}

/// What a frame of `run` asks of the brain (play_brain.rs `think`): the character is held by a goal (it moved or
/// turned itself: the brain stands the view and returns), the characters it learned of from a call that carries
/// the quick goal ADD OBJ TO CONTACTS (its contacts, its next sense step), and EVT_RETURN_HOME's post.
#[derive(Default)]
pub struct Out {
    pub busy: bool,
    pub learned: Vec<Who>,
    pub go_home: bool,
}

/// Whether BF_ALARM_LOG or BF_BRAIN_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_ALARM_LOG").is_ok() || std::env::var("BF_BRAIN_LOG").is_ok())
}

/// The world's ray as the route code asks it (FUN_0004ce30): true when clear (play_goals.rs).
fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// A point's name for the log.
fn label(g: &Graph, p: u32) -> String {
    let n = &g.nodes[p as usize];
    format!("h_{:08x} ({:.1}, {:.1})", n.name, n.at.x, n.at.z)
}

/// The EVT_ name of the events this module handles, for the log.
fn event_name(event: i64) -> String {
    match event {
        EVT_ALARM_CLOSE_RANGE => "EVT_ALARM_CLOSE_RANGE (37)".into(),
        EVT_ALARM_LONG_RANGE => "EVT_ALARM_LONG_RANGE (38)".into(),
        EVT_FRIEND_DEATH_NOISE => "EVT_FRIEND_DEATH_NOISE (86)".into(),
        EVT_USER9 => "EVT_USER9 (77)".into(),
        EVT_USER1 => "EVT_USER1 (69)".into(),
        EVT_RETURN_HOME => "EVT_RETURN_HOME (31)".into(),
        n => format!("event {n}"),
    }
}
const EVT_USER1: i64 = 69;
const EVT_USER9: i64 = 77;

/// The priority of the highest event the rest of the brain holds queued, for `run`'s `outrank`: PATH_TOWARD_HOME's
/// EVT_PAST_HOME_AREA (84, 20.19), the fight's EVT_ENEMY_SEEN (4, 18: "constantly updated to be pri 18 if sight is
/// kept"), a walk home's EVT_RETURN_HOME (31, 1.5), else EVT_BASE's (3, 1.0): the `default` entries.
pub fn outrank(past_home: bool, fighting: bool, go_home: bool) -> f32 {
    if past_home {
        20.19
    } else if fighting {
        18.0
    } else if go_home {
        1.5
    } else {
        1.0
    }
}

/// What a subject is, for the log.
fn subject_name(g: Option<&Graph>, s: Subject) -> String {
    match (s, g) {
        (Subject::Point(p), Some(g)) => format!("the point {}", label(g, p)),
        (Subject::Point(p), None) => format!("a world point (node {p})"),
        (Subject::Contact(w), _) => format!("{w:?}"),
        (Subject::None, _) => "nothing".into(),
    }
}

/// Whether two sides' places are within `radius` of each other: FUN_0004beb0's squared test, inclusive as the
/// filter's wrapper has it (0x5def2: it returns "not farther").
fn within(a: Vec3, b: Vec3, radius: f32) -> bool {
    a.distance_squared(b) <= radius * radius
}

/// FUN_000337f0's facing test: the horizontal direction of `to` (FUN_0004c530: y zeroed and normalised; nothing to
/// turn to when it has no length) against the facing of a character at `yaw` (the demo's yaw 0 faces -z) at least
/// FACING_COS: no turn needed.
fn facing_ok(yaw: f32, to: Vec3) -> bool {
    let dir = Vec2::new(to.x, to.z);
    if dir.length_squared() < 1.192_092_9e-7 {
        return true;
    }
    Vec2::new(-yaw.sin(), -yaw.cos()).dot(dir.normalize()) >= FACING_COS
}

/// INVESTIGATE_GUARD's memory test (0x33f7c-0x34135): whether the point at `p` is refused by the one it last took,
/// `prev`, for a character whose position record is `me`: farther than PREV_FAR times as far as it, nearer it than
/// PREV_NEAR of its distance, or (when it is more than FLT_EPSILON off) on nearly the same bearing (PREV_COS).
fn guard_refuses(me: Vec3, p: Vec3, prev: Vec3) -> Option<&'static str> {
    let (d, dp) = (p.distance(me), prev.distance(me));
    if dp * PREV_FAR < d {
        return Some("it is over 1.4 times as far as the last point it turned to");
    }
    if (p - prev).length_squared() < (dp * PREV_NEAR) * (dp * PREV_NEAR) {
        return Some("it lies within 0.4 of the last point's distance of it");
    }
    if dp > GUARD_NEAR && ((p - me) / d).dot((prev - me) / dp) > PREV_COS {
        return Some("it is on nearly the same bearing as the last point it turned to");
    }
    None
}

/// FUN_000332c0's pick of the point to turn toward: the route's first point, or its second when the first is a door
/// (kind 6) or a jump's or landing's (26 and 27). (Its further test, FUN_000330b0, isn't read.)
fn first_waypoint(g: &Graph, entries: &[nav::Entry]) -> Option<Vec3> {
    let first = entries.first()?;
    let special = first.point.is_some_and(|p| {
        let k = g.nodes[p as usize].kind;
        k == nav::kind::DOOR || (nav::kind::JUMP..=nav::kind::LANDING).contains(&k)
    });
    Some(if special && entries.len() > 1 { entries[1].at } else { first.at })
}

/// Records, each frame, the own world point of every contact `m` sees now (`everyone`: the frame's characters): the
/// contact entry's +0x48 (FUN_00054950 writes char+0x24c there as it sees a character, FUN_00054810 as it makes the
/// entry), which the alarms carry as their subject.
pub fn note(m: &mut Player, everyone: &[follow::Lead]) {
    let seen: Vec<Who> = m.sensor.seen_now_who().collect();
    for who in seen {
        let Some(p) = everyone.iter().find(|l| l.who == who).and_then(|l| l.point) else { continue };
        match m.goals.alarm.points.iter_mut().find(|e| e.0 == who) {
            Some(e) => e.1 = p,
            None => m.goals.alarm.points.push((who, p)),
        }
    }
}

/// Posts `event` for the friends within `radius` of `m` (`deliver`): who made it, its side, where it stands, what it
/// is about. Logged with `why`, under the brain's name `label`.
fn post(m: &mut Player, event: i64, radius: f32, subject: Subject, why: &'static str, label: &str) {
    let at = missile::root_point(m);
    if log_on() {
        println!("t={:.2} brain {label}: calls for help, {} within {radius} m ({why}); it is about {}", m.sim_time, event_name(event), subject_name(None, subject));
    }
    m.goals.alarm.out.push(Post { event, radius, from: m.who(), team: m.team, at, subject, why, time: m.sim_time });
}

/// The start of an attack goal's first act (see the module notes): EVT_ALARM_CLOSE_RANGE at 15 m, with the own world
/// point of `target` as the contact entry kept it (none: the object slot empty, which a friend's INVESTIGATE
/// refuses for want of a point). `why` names the goal for the log, `label` the brain.
pub fn call(m: &mut Player, target: Who, why: &'static str, label: &str) {
    let subject = m.goals.alarm.point_of(target).map_or(Subject::None, Subject::Point);
    post(m, EVT_ALARM_CLOSE_RANGE, CLOSE_RADIUS, subject, why, label);
}

/// A character's death (play.rs `take_hit`): EVT_FRIEND_DEATH_NOISE at 15 m with its killer as the contact, when a
/// character killed it and it has a brain (0x3e64b-0x3e6ac: the killer must be an object with a sensor of type
/// 3, a character).
pub fn died(u: &mut Player, killer: Who) {
    if let Some(label) = u.brain.as_ref().map(|b| b.label().to_string()) {
        post(u, EVT_FRIEND_DEATH_NOISE, DEATH_RADIUS, Subject::Contact(killer), "its death", &label);
    }
}

/// The posts of the frame's characters taken to their friends (FUN_0004d520 over the world's two character lists
/// with the friend filter FUN_00023990 / 0x5de30 and each one's brain, FUN_0004b8f0): for every other character that
/// is alive and in the world, not hostile to the origin's team and within the radius of its hips, a call in its
/// brain's inbox. A friend with no brain gets nothing. Logged with who was reached and who wasn't, and why.
fn deliver(mut squad: ResMut<Squad>, nav: Res<super::nav::Nav>) {
    let mut posts: Vec<Post> = vec![];
    for u in squad.0.iter_mut() {
        posts.append(&mut u.goals.alarm.out);
    }
    if posts.is_empty() {
        return;
    }
    let hips: Vec<Vec3> = squad.0.iter().map(missile::root_point).collect();
    let log = log_on();
    for post in posts {
        let mut told = vec![];
        let mut missed = vec![];
        for (i, r) in squad.0.iter_mut().enumerate() {
            if r.who() == post.from || r.dead || r.absent {
                continue;
            }
            let d = hips[i].distance(post.at);
            let who = r.brain.as_ref().map_or_else(|| unit_name(r), |b| b.label().to_string());
            if damage::hostile(r.team, post.team) {
                if log && d <= post.radius * 2.0 {
                    missed.push(format!("{who} {d:.1} m (hostile)"));
                }
            } else if !within(hips[i], post.at, post.radius) {
                if log && d <= post.radius * 2.0 {
                    missed.push(format!("{who} {d:.1} m (too far)"));
                }
            } else if r.brain.as_ref().is_none_or(|b| b.follows()) {
                if log {
                    missed.push(format!("{who} {d:.1} m (no brain to hear it)"));
                }
            } else {
                r.goals.alarm.inbox.push(Call { event: post.event, subject: post.subject, from: post.from, at: r.sim_time });
                told.push(format!("{who} {d:.1} m"));
            }
        }
        if log {
            println!("t={:.2} {}: from ({:.1}, {:.1}) within {} m ({}), about {}: told {}{}", post.time, event_name(post.event), post.at.x, post.at.z, post.radius, post.why,
                     subject_name(nav.graph.as_ref(), post.subject),
                     if told.is_empty() { "nobody".to_string() } else { told.join(", ") },
                     if missed.is_empty() { String::new() } else { format!("; not: {}", missed.join(", ")) });
        }
    }
}

/// One frame of `m`'s calls (see the module notes): the calls delivered join its queue, the running goal is paused
/// or started again by what `outrank` is, the queue's front is taken when it outranks that, the one-shot events
/// that aren't the front are dropped, and the goal runs. `outrank`: the priority of the highest event the rest of
/// the brain holds queued (20.19 PATH_TOWARD_HOME's, 18 the fight's, 1.5 RETURN_HOME's, else 1: EVT_BASE's);
/// `leash` its home area, `everyone` the frame's characters, `g` the level's points (none: nothing to go to).
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, leash: &goals::Leash, outrank: f32, everyone: &[follow::Lead],
           label: &str, dt: f32) -> Out {
    let mut out = Out::default();
    let now = m.sim_time;
    let log = log_on();
    // the calls delivered since its last step join the queue
    let calls = std::mem::take(&mut m.goals.alarm.inbox);
    for c in calls {
        if now - c.at > STALE {
            if log {
                println!("t={now:.2} brain {label}: {} from {:?} reached it {:.1} s late: dropped", event_name(c.event), c.from, now - c.at);
            }
            continue;
        }
        arrive(&mut m.goals.alarm, game, personality, c, outrank, g.as_deref(), label, now);
    }
    m.goals.alarm.queue.sort_by(|a, b| b.priority.total_cmp(&a.priority));
    let reacting = enemies::reacting(m);
    // the running goal under a higher event waits, and starts again when nothing outranks it
    pause_or_resume(m, g.as_deref_mut(), leash, outrank, reacting, everyone, label);
    // the goal machine's take: the front of the queue when nothing outranks it, its own event excepted
    let front = m.goals.alarm.queue.first().copied().filter(|q| q.priority > outrank);
    if let Some(ev) = front.filter(|q| !q.own && !reacting) {
        take(m, g.as_deref_mut(), game, personality, leash, ev, everyone, &mut out, label);
    }
    // FUN_0001b4b0's second pass: a one-shot event that isn't the front is gone
    let dropped = decay(&mut m.goals.alarm.queue, outrank);
    if log {
        for event in dropped {
            println!("t={now:.2} brain {label}: {} dropped: a one-shot that isn't the front of its queue (FUN_0001b4b0; the rest of the brain holds {outrank})", event_name(event));
        }
    }
    // the goal
    if m.goals.alarm.goal.as_ref().is_some_and(|goal| !goal.paused) {
        let Some(mut goal) = m.goals.alarm.goal.take() else { return out };
        let status = match g.as_deref_mut() {
            Some(g) => update(m, g, &mut goal, label, dt),
            None => goals::Status::Refused,
        };
        if status == goals::Status::Running {
            out.busy = true;
            m.goals.alarm.goal = Some(goal);
        } else {
            if let Some(g) = g.as_deref_mut() {
                routes::stop(m, g);
            }
            goals::stand(m);
            m.goals.alarm.queue.retain(|q| !q.own);
            if log {
                println!("t={now:.2} brain {label}: {} {}", goal_name(&goal), if status == goals::Status::Done { "done: its event is popped" } else { "ends: it found no way to go on" });
            }
        }
    }
    out
}

/// FUN_0001b4b0's second pass over a queue sorted highest first: an event with the one-shot decay that isn't the
/// front is removed (its priority set to FLT_MAX and popped, FUN_00016030). The front is the queue's first event when it
/// outranks `outrank`, the highest event the rest of the brain holds (else that one is the heap's front and no queued
/// event is). The ids removed.
fn decay(queue: &mut Vec<Queued>, outrank: f32) -> Vec<i64> {
    let front = queue.first().filter(|q| q.priority > outrank).map(|q| (q.event, q.subject));
    let mut dropped = vec![];
    queue.retain(|q| {
        let keep = !q.one_shot || front == Some((q.event, q.subject));
        if !keep {
            dropped.push(q.event);
        }
        keep
    });
    dropped
}

/// The running goal waits when something outranks its event (`outrank` at or over its priority: the fight's 18, or
/// PATH_TOWARD_HOME's 20.19, taken over it: the goal's end ran and its record stays on the goal stack), and starts
/// again when nothing does (FUN_000377b0's restart of the goal under a popped one: its start is called again, so
/// the point is taken afresh and a refusal ends it).
fn pause_or_resume(m: &mut Player, mut g: Option<&mut Graph>, leash: &goals::Leash, outrank: f32, reacting: bool, everyone: &[follow::Lead], label: &str) {
    let Some(mut goal) = m.goals.alarm.goal.take() else { return };
    let (now, log) = (m.sim_time, log_on());
    let outranked = outrank >= goal.priority;
    if outranked && !goal.paused {
        goal.paused = true;
        if let Some(g) = g.as_deref_mut() {
            routes::stop(m, g);
        }
        if log {
            println!("t={now:.2} brain {label}: {} waits: something outranks its {} ({outrank}: the fight's 18, PATH_TOWARD_HOME's 20.19)", goal_name(&goal), goal.priority);
        }
    } else if !outranked && goal.paused && !reacting {
        match start(m, g.as_deref_mut(), leash, goal.id, goal.subject, everyone, label) {
            Ok((point, phase, face)) => {
                (goal.paused, goal.point, goal.phase, goal.face, goal.time) = (false, point, phase, face, 0.0);
                m.goals.calm_over();
                if log {
                    println!("t={now:.2} brain {label}: {} starts again: {}", goal_name(&goal), if phase == Phase::Turn { "it turns first" } else { "it runs to the point" });
                }
            }
            Err(why) => {
                if log {
                    println!("t={now:.2} brain {label}: {} doesn't start again: {why}", goal_name(&goal));
                }
                m.goals.alarm.queue.retain(|q| !q.own);
                return;
            }
        }
    }
    m.goals.alarm.goal = Some(goal);
}

/// The goal's name for the log.
fn goal_name(g: &Goal) -> &'static str {
    match g.id {
        GOAL_INVESTIGATE_GUARD => "GOAL_INVESTIGATE_GUARD",
        _ => "GOAL_INVESTIGATE",
    }
}

/// A call joins the queue (FUN_0003dbb0, FUN_0003d970): with its personality entry's priority and decay; an event
/// of the same id, and for a contact event the same contact, already queued is refreshed instead (FUN_000161b0,
/// FUN_0003d810). Without an entry the game queues it at 1.0 with the least decay and its goal is none: nothing
/// comes of it. A one-shot call that doesn't outrank what the brain holds is dropped at the step's end (`run`).
#[allow(clippy::too_many_arguments)]
fn arrive(st: &mut State, game: &Game, personality: u32, c: Call, outrank: f32, g: Option<&Graph>, label: &str, now: f32) {
    let log = log_on();
    let Some(entry) = game.personality_entry(personality, c.event) else {
        if log {
            println!("t={now:.2} brain {label}: {} from {:?}: no entry in personality h_{personality:08x}: no goal", event_name(c.event), c.from);
        }
        return;
    };
    let (priority, one_shot) = (entry.priority, (entry.h_f167afaa - ONE_SHOT).abs() < 1e-4);
    let same = |q: &Queued| q.event == c.event && (!matches!(c.subject, Subject::Contact(_)) || q.subject == c.subject);
    match st.queue.iter_mut().find(|q| same(q)) {
        Some(q) => {
            q.subject = c.subject;
            q.from = c.from;
        }
        None => st.queue.push(Queued { event: c.event, priority, one_shot, subject: c.subject, from: c.from, own: false }),
    }
    if log {
        println!("t={now:.2} brain {label}: {} from {:?} about {}: priority {priority} (decay {}) against {outrank}", event_name(c.event), c.from, subject_name(g, c.subject),
                 if one_shot { "none: a one-shot" } else { "0" });
    }
}

/// The goal machine takes `ev`, the front (FUN_0003b580): the entry's quick goals (ADD OBJ TO CONTACTS: the contact
/// the event carries is one of the brain's now, `Out::learned`), its spawn-events (posted to the brain's own queue
/// for its next step; EVT_RETURN_HOME at once as `Out::go_home`), then the draw (FUN_00054c40) with a goal whose
/// start refuses struck out (FUN_00054bc0): NOOP consumes the event, GOAL_INVESTIGATE and GOAL_INVESTIGATE_GUARD
/// start (`start`), any other goal (HIDE, HIDE_SLOPPY: #26 part H) is struck out as the demo has no start for it,
/// and with every goal refused the event is dropped. A goal that started ends the one that ran.
#[allow(clippy::too_many_arguments)]
fn take(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, leash: &goals::Leash, ev: Queued, everyone: &[follow::Lead], out: &mut Out, label: &str) {
    let Some(entry) = game.personality_entry(personality, ev.event) else { return };
    let (now, log) = (m.sim_time, log_on());
    let pop = |m: &mut Player| m.goals.alarm.queue.retain(|q| q.event != ev.event || q.subject != ev.subject);
    if entry.has_quick(QG_ADD_CONTACT) {
        if let Subject::Contact(w) = ev.subject {
            out.learned.push(w);
            if log {
                println!("t={now:.2} brain {label}: {} takes the quick goal ADD OBJ TO CONTACTS: {w:?} is one of its contacts", event_name(ev.event));
            }
        }
    }
    spawn(m, entry, &ev, out, label);
    let mut refused: Vec<i64> = vec![];
    loop {
        let u = m.random(1_000_000) as f32 / 1_000_000.0;
        let Some(goal) = entry.draw(u, &refused) else {
            if log {
                println!("t={now:.2} brain {label}: {} draws no goal that starts: the event is dropped", event_name(ev.event));
            }
            pop(m);
            return;
        };
        match goal {
            GOAL_NOOP => {
                if log {
                    println!("t={now:.2} brain {label}: {} draws GOAL_NOOP: consumed", event_name(ev.event));
                }
                pop(m);
                return;
            }
            GOAL_INVESTIGATE | GOAL_INVESTIGATE_GUARD => match start(m, g.as_deref_mut(), leash, goal, ev.subject, everyone, label) {
                Ok((point, phase, face)) => {
                    if let Some(old) = m.goals.alarm.goal.take() {
                        if log {
                            println!("t={now:.2} brain {label}: {} ends: the higher {} takes over", goal_name(&old), event_name(ev.event));
                        }
                        m.goals.alarm.queue.retain(|q| !q.own);
                    }
                    // (the base goal and the walk home are given up for it, as a fight's start does: they start again after)
                    m.goals.calm_over();
                    m.goals.alarm.goal = Some(Goal { id: goal, priority: ev.priority, subject: ev.subject, point, face, phase, time: 0.0, paused: false });
                    if let Some(q) = m.goals.alarm.queue.iter_mut().find(|q| q.event == ev.event && q.subject == ev.subject) {
                        q.own = true;
                    }
                    if log {
                        let name = if goal == GOAL_INVESTIGATE { "GOAL_INVESTIGATE" } else { "GOAL_INVESTIGATE_GUARD" };
                        println!("t={now:.2} brain {label}: {} draws {name} (priority {}): it {}", event_name(ev.event), ev.priority,
                                 if phase == Phase::Turn { "turns toward the way to the point first" } else { "runs to the point" });
                    }
                    return;
                }
                Err(why) => {
                    if log {
                        println!("t={now:.2} brain {label}: {} draws goal {goal}: refused, {why}", event_name(ev.event));
                    }
                    refused.push(goal);
                }
            },
            other => {
                if log {
                    println!("t={now:.2} brain {label}: {} draws goal {other}: not run by the demo (#26 part H), struck out", event_name(ev.event));
                }
                refused.push(other);
            }
        }
    }
}

/// An entry's spawn-events (FUN_0003a200): each is posted to the brain's own queue with a copy of the event, so it
/// arrives at the next step (the world's message queue, FUN_000e4190); the contact goes with it but for the events
/// whose table flag 0x10 clears it (EVT_RETURN_HOME, 31). EVT_RETURN_HOME is the brain's `go_home` at once: it
/// is taken when nothing else is, which is what the calm branch does with the flag.
fn spawn(m: &mut Player, entry: &EventEntry, ev: &Queued, out: &mut Out, label: &str) {
    let (now, log) = (m.sim_time, log_on());
    for &s in &entry.spawns {
        if s == EVT_RETURN_HOME {
            out.go_home = true;
        } else {
            m.goals.alarm.inbox.push(Call { event: s, subject: ev.subject, from: ev.from, at: now });
        }
        if log {
            println!("t={now:.2} brain {label}: {} spawns {}", event_name(ev.event), event_name(s));
        }
    }
}

/// GOAL_INVESTIGATE's start (0x32890) or GOAL_INVESTIGATE_GUARD's alone (0x33ea0) for `subject`, the goal's id `id`:
/// its point (FUN_000329f0: the object slot's, else the contact's own world point); GOAL_INVESTIGATE refuses a point
/// outside the home area (FUN_00023630); the turn (`guard_turn`), which INVESTIGATE_GUARD needs to start at all; else
/// INVESTIGATE_CLOSE's start (a route to the point, 0x32aa0). The point, the phase it starts in and the place it turns
/// toward; or why it refuses.
fn start(m: &mut Player, g: Option<&mut Graph>, leash: &goals::Leash, id: i64, subject: Subject, everyone: &[follow::Lead], label: &str) -> Result<(u32, Phase, Vec3), String> {
    let Some(g) = g else { return Err("this map has no world points".into()) };
    let point = match subject {
        Subject::Point(p) => Some(p),
        Subject::Contact(w) => everyone.iter().find(|l| l.who == w).and_then(|l| l.point),
        Subject::None => None,
    };
    let Some(point) = point else { return Err("the event carries no point, and its contact has none of its own (FUN_000329f0)".into()) };
    let at = g.nodes[point as usize].at;
    if id == GOAL_INVESTIGATE && !leash.inside(at) {
        return Err(format!("the point {} is outside its home area ({:.1} m across round {})", self::label(g, point), leash.radius,
                           leash.at.map_or("nowhere".into(), |h| format!("({:.1}, {:.1})", h.x, h.z))));
    }
    if let Some(face) = guard_turn(m, g, point, label) {
        return Ok((point, Phase::Turn, face));
    }
    if id == GOAL_INVESTIGATE_GUARD {
        return Err("it needs no turn (it faces the way already, or the point is one it turned to)".into());
    }
    close_start(m, g, point)?;
    Ok((point, Phase::Close, at))
}

/// INVESTIGATE_CLOSE's start (0x32aa0): a route from the character's place to the point (FUN_000416a0), started
/// (FUN_00025730); none refuses the goal. (It also sets brain+0x1d8 to 1.1, whose reader wasn't found.)
fn close_start(m: &mut Player, g: &mut Graph, point: u32) -> Result<(), String> {
    routes::plan(m, g, Dest::Point(point), "GOAL_INVESTIGATE_CLOSE").map_err(|e| format!("no route to {} ({e:?})", label(g, point)))
}

/// INVESTIGATE_GUARD's start (0x33ea0): whether the brain turns before it goes, and toward what. The point's distance
/// from the character's position record must be over FLT_EPSILON and at most 200 m; the memory of the last point it
/// took (`guard_refuses`); for a point under 80 m the memory takes it, a route is searched within 80 m
/// (FUN_00041660) and its first point (`first_waypoint`) is what it turns toward; a farther point, or none found,
/// turns toward the event's contact if it sees it (not modelled: none). FUN_000339c0 then asks FUN_000337f0
/// whether the facing is within acos 0.98 of the way (the horizontal bearing from the position record): 0 (no
/// turn) if it is, else the turn starts. The place to turn toward when a turn starts.
fn guard_turn(m: &mut Player, g: &Graph, point: u32, label: &str) -> Option<Vec3> {
    let (now, log) = (m.sim_time, log_on());
    let me = missile::root_point(m);
    let p = g.nodes[point as usize].at;
    let d = p.distance(me);
    if d < GUARD_NEAR || d > GUARD_FAR {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: the point is {d:.1} m off (1e-7 to 200 m): no turn");
        }
        return None;
    }
    if let Some(why) = m.goals.alarm.prev.and_then(|prev| guard_refuses(me, p, prev)) {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start refuses the point ({d:.1} m off): {why}: no turn");
        }
        return None;
    }
    if d >= GUARD_ROUTE {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: the point is {d:.1} m off (80 m and over: it turns to a seen contact, none here): no turn");
        }
        return None;
    }
    m.goals.alarm.prev = Some(p);
    let plan = g.plan(m.position, m.router.own.point, Dest::Point(point), Some(GUARD_ROUTE), &ray).ok();
    let Some(face) = plan.and_then(|(route, _)| first_waypoint(g, &route.entries)) else {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start finds no route within 80 m to turn along: no turn");
        }
        return None;
    };
    let to = face - me;
    if facing_ok(m.yaw, to) {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: it faces the way to the point already (within acos 0.98): no turn");
        }
        return None;
    }
    if log {
        println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: it turns toward ({:.1}, {:.1}), the first point of the way to {}", face.x, face.z, self::label(g, point));
    }
    Some(face)
}

/// One frame of the goal (GOAL_INVESTIGATE's update FUN_00032980, INVESTIGATE_GUARD's 0x34320 and CLOSE's
/// 0x32b90): the turn is GOAL_TURN's walk (0x33c80) toward a place 10 m along the way at mode 2, done once the body
/// faces it within acos 0.98 (or after TURN_LIMIT s), and INVESTIGATE then starts CLOSE (refused: the goal fails);
/// CLOSE walks its route at 2 m at the run and is done at its end. A route another goal dropped meanwhile is
/// planned again, the point reached within ARRIVE being the end.
fn update(m: &mut Player, g: &mut Graph, goal: &mut Goal, label: &str, dt: f32) -> goals::Status {
    let (now, log) = (m.sim_time, log_on());
    goal.time += dt;
    if goal.phase == Phase::Turn {
        let to = goal.face - missile::root_point(m);
        if !facing_ok(m.yaw, to) && goal.time < TURN_LIMIT {
            let way = Vec2::new(to.x, to.z).normalize_or_zero();
            let ahead = m.position + Vec3::new(way.x, 0.0, way.y) * TURN_AHEAD;
            goals::go(m, Some(g), ahead, Move { mode: TURN_MODE, clamp: true, near: false }, false, dt);
            return goals::Status::Running;
        }
        if log {
            println!("t={now:.2} brain {label}: {} has turned ({:.1} s{})", goal_name(goal), goal.time, if facing_ok(m.yaw, to) { "" } else { ": given up" });
        }
        if goal.id == GOAL_INVESTIGATE_GUARD {
            return goals::Status::Done;
        }
        match close_start(m, g, goal.point) {
            Ok(()) => (goal.phase, goal.time) = (Phase::Close, 0.0),
            Err(why) => {
                if log {
                    println!("t={now:.2} brain {label}: GOAL_INVESTIGATE: CLOSE's start refuses: {why}");
                }
                return goals::Status::Refused;
            }
        }
    }
    let at = g.nodes[goal.point as usize].at;
    if !m.router.walking() {
        if m.position.xz().distance(at.xz()) <= nav::ARRIVE {
            return goals::Status::Done;
        }
        if close_start(m, g, goal.point).is_err() {
            return goals::Status::Refused;
        }
    }
    let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
    if !s.walking {
        return goals::Status::Done;
    }
    goals::go(m, Some(g), s.target, Move::held(CLOSE_MODE), false, dt);
    goals::Status::Running
}

/// A scripted goal (play_ai_triggers.rs) takes the brain over: the goal and its queue go (the goal table's end,
/// the stack popped to its bottom).
pub fn interrupted(m: &mut Player, label: &str) {
    if let Some(goal) = m.goals.alarm.goal.take() {
        if log_on() {
            println!("t={:.2} brain {label}: {} ends: a scripted goal takes over", m.sim_time, goal_name(&goal));
        }
    }
    m.goals.alarm.queue.clear();
}

/// The brain's event queues emptied (FUN_00055b50, FUN_00015fe0: play_ai_triggers.rs `clear_events`): what the calls
/// queued goes.
pub fn clear(u: &mut Player) {
    u.goals.alarm.inbox.clear();
    u.goals.alarm.queue.clear();
}

/// BF_TEST_ALARM=<s>,<name>[,long|death][;<s>,<name>[,long|death]...]: at s seconds (the player's clock) the level
/// character whose brain is named `name` (`Brain::label`, as BF_BRAIN_LOG names it; contains, any case) posts
/// EVT_ALARM_CLOSE_RANGE at 15 m with the controlled character's own world point as its subject, as its attack
/// goal's start would (`call`); with `long`, EVT_ALARM_LONG_RANGE at 40 m with the controlled character as the
/// contact, as GOAL_ALERT's start does (#389); with `death`, EVT_FRIEND_DEATH_NOISE at 15 m with the controlled
/// character as its killer, as its death would, without the character dying: a call to stage at a moment of the
/// test's choosing, without a fight.
fn test_hook(player: Res<Player>, mut squad: ResMut<Squad>, mut done: Local<Vec<String>>) {
    let Ok(spec) = std::env::var("BF_TEST_ALARM") else { return };
    let now = player.sim_time;
    for entry in spec.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        let mut parts = entry.split(',').map(str::trim);
        let (Some(Ok(at)), Some(name)) = (parts.next().map(str::parse::<f32>), parts.next().map(str::to_ascii_lowercase)) else { continue };
        let kind = parts.next().unwrap_or("");
        if now < at || done.iter().any(|d| d == entry) {
            continue;
        }
        for m in squad.0.iter_mut().filter(|m| !m.dead && m.brain.as_ref().is_some_and(|b| !b.follows() && b.label().to_ascii_lowercase().contains(&name))) {
            let label = m.brain.as_ref().map(|b| b.label().to_string()).unwrap_or_default();
            match kind {
                "long" => post(m, EVT_ALARM_LONG_RANGE, LONG_RADIUS, Subject::Contact(player.who()), "BF_TEST_ALARM long", &label),
                "death" => post(m, EVT_FRIEND_DEATH_NOISE, DEATH_RADIUS, Subject::Contact(player.who()), "BF_TEST_ALARM death", &label),
                _ => {
                    let subject = player.router.own.point.map_or(Subject::None, Subject::Point);
                    post(m, EVT_ALARM_CLOSE_RANGE, CLOSE_RADIUS, subject, "BF_TEST_ALARM", &label);
                }
            }
        }
        done.push(entry.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The friend filter's distance is inclusive: a friend at exactly the radius is told, one a hair beyond isn't.
    #[test]
    fn the_radius_is_inclusive() {
        let o = Vec3::new(1.0, 2.0, 3.0);
        assert!(within(o, o + Vec3::new(15.0, 0.0, 0.0), CLOSE_RADIUS));
        assert!(!within(o, o + Vec3::new(15.01, 0.0, 0.0), CLOSE_RADIUS));
        // (3D: 9 and 12 across and 0 up make 15; 9, 12 and 1 up are over)
        assert!(within(o, o + Vec3::new(9.0, 0.0, 12.0), CLOSE_RADIUS));
        assert!(!within(o, o + Vec3::new(9.0, 1.0, 12.0), CLOSE_RADIUS));
    }

    /// FUN_000337f0's test: facing within acos 0.98 (11.5 degrees) of the way is no turn; a way with no length
    /// has nothing to turn to.
    #[test]
    fn a_turn_is_needed_past_eleven_and_a_half_degrees() {
        // (yaw 0 faces -z)
        assert!(facing_ok(0.0, Vec3::new(0.0, 5.0, -3.0)));
        assert!(facing_ok(0.0, Vec3::new(2.0, 0.0, -10.0)));
        assert!(!facing_ok(0.0, Vec3::new(2.5, 0.0, -10.0)));
        assert!(!facing_ok(0.0, Vec3::new(0.0, 0.0, 10.0)));
        assert!(facing_ok(1.0, Vec3::new(0.0, 3.0, 0.0)));
    }

    /// INVESTIGATE_GUARD's memory: a point far beyond the last one, one near it, or one on its bearing is refused;
    /// one across the other way is taken.
    #[test]
    fn the_guard_remembers_its_last_point() {
        let me = Vec3::ZERO;
        let prev = Vec3::new(0.0, 0.0, -20.0);
        assert!(guard_refuses(me, Vec3::new(0.0, 0.0, -29.0), prev).is_some(), "over 1.4 times as far");
        assert!(guard_refuses(me, Vec3::new(3.0, 0.0, -20.0), prev).is_some(), "within 0.4 of 20 m of it");
        assert!(guard_refuses(me, Vec3::new(14.0, 0.0, -20.0), prev).is_some(), "on a bearing within 0.8 in cosine");
        assert!(guard_refuses(me, Vec3::new(-20.0, 0.0, 0.0), prev).is_none(), "a different way");
        assert!(guard_refuses(me, Vec3::new(10.0, 0.0, 10.0), prev).is_none(), "nearer, and across");
    }

    /// An event for the queue tests: its id, priority and whether its decay is the one-shot 86.86.
    fn queued(event: i64, priority: f32, one_shot: bool) -> Queued {
        Queued { event, priority, one_shot, subject: Subject::Contact(Who::Squad(3)), from: Who::Squad(1), own: false }
    }

    /// FUN_0001b4b0's second pass: a one-shot call isn't kept under what outranks it (a fight's 18, a walk home's 20.19),
    /// and is kept as the front.
    #[test]
    fn a_one_shot_call_is_dropped_when_something_outranks_it() {
        let call = || vec![queued(EVT_ALARM_CLOSE_RANGE, 14.3, true)];
        let mut q = call();
        assert!(decay(&mut q, 1.0).is_empty() && q.len() == 1, "the base goal's 1 doesn't");
        let mut q = call();
        assert_eq!(decay(&mut q, 18.0), vec![EVT_ALARM_CLOSE_RANGE]);
        assert!(q.is_empty(), "the fight's 18 does");
        let mut q = call();
        assert_eq!(decay(&mut q, 20.19), vec![EVT_ALARM_CLOSE_RANGE]);
        // (a guard's -1 is under EVT_BASE's 1: never the front)
        let mut q = vec![queued(EVT_ALARM_CLOSE_RANGE, -1.0, true)];
        assert_eq!(decay(&mut q, 1.0), vec![EVT_ALARM_CLOSE_RANGE]);
    }

    /// `default`'s FRIEND_DEATH_NOISE spawns: USER9 (99, no decay) is the front, so USER1 (15.1, one-shot) is lost and
    /// RETURN_HOME (1.5, no decay) stays; with USER9 gone USER1 is the front and stays.
    #[test]
    fn a_friends_death_loses_user1_to_user9() {
        let mut q = vec![queued(EVT_USER9, 99.0, false), queued(EVT_USER1, 15.1, true), queued(EVT_RETURN_HOME, 1.5, false)];
        assert_eq!(decay(&mut q, 1.0), vec![EVT_USER1]);
        assert_eq!(q.iter().map(|e| e.event).collect::<Vec<_>>(), vec![EVT_USER9, EVT_RETURN_HOME]);
        let mut q = vec![queued(EVT_USER1, 15.1, true), queued(EVT_RETURN_HOME, 1.5, false)];
        assert!(decay(&mut q, 1.0).is_empty());
        // (the guards' USER1 has no decay: it stays under whatever is the front)
        let mut q = vec![queued(EVT_FRIEND_DEATH_NOISE, 15.0, false), queued(EVT_USER1, 15.1, false)];
        assert!(decay(&mut q, 1.0).is_empty());
    }

    /// A door's or a jump's first point is passed over for the second.
    #[test]
    fn the_turn_goes_by_the_second_point_after_a_door() {
        use bf_viewer::bf::nav::Entry;
        let entries = [Entry { at: Vec3::new(1.0, 0.0, 0.0), point: None }, Entry { at: Vec3::new(2.0, 0.0, 0.0), point: None }];
        let g = Graph::default();
        assert_eq!(first_waypoint(&g, &entries), Some(Vec3::new(1.0, 0.0, 0.0)));
        assert_eq!(first_waypoint(&g, &[]), None);
    }
}
