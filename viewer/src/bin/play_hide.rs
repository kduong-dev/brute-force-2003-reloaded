//! GOAL_HIDE and GOAL_HIDE_SLOPPY (#453, part H of #26; viewer/docs/brain/hide.md): what a level character's brain does with
//! EVT_DEBUG1 (93, `default`'s "place holder for EVT_CANT_ATTACK") and with the first two goals of EVT_USER1 (the friend-death
//! entry's spawn, play_alarm.rs). Every function cited is in viewer/docs/code-map/ai.md, "AI"; the reading is
//! todo/453-hide/leads.md, checked against the asm of FUN_0002b5b0 (the start), 0x2b850 (the end) and FUN_0002b8b0 (the
//! update) in `decompiled/xbe/default.text.asm` (0x2b5b0-0x2bc84). No footage of it exists yet: todo/453-hide/shotlist.md is
//! the check to film afterwards, so the look of the dash and the hidden wait is the code's, not the footage's.
//!
//!  - **The event** (`post`): the attack goals post EVT_DEBUG1 (93, 0x5d) about their target when it is beyond the held gun's reach
//!    (FUN_00023d00: `vary::beyond_reach`) and can't be approached (FUN_00023ee0: `Goals::unreachable`, the 2 s mark of
//!    FUN_0002e800's refused route). Six sites: GOAL_ATTACK's start (0x2e755: after its route attempt, the goal goes on) and update
//!    (0x2edc0: the goal fails, so it is drawn again), ATTACK_VARY's start (0x2ccf2) and update (0x2d94f), ATTACK_GUARD's start
//!    (0x319cc) and update (0x31c17), which GUARD_CROUCH's start 0x31f90 (a jump) and update 0x31fc0 (it asks the crouch, then calls
//!    ATTACK_GUARD's) run too, the last two with no approachable test and only for a brain whose brain+0x3c4 bit 8 is clear (0x319b3,
//!    0x31c05: not a squad type, h_e78efbb2; `vary::Ctx::squad`, play_goals.rs `fight`, play_brain.rs `think`, `guard_update`). The post
//!    (FUN_00012320 -> FUN_0004dff0) calls the brain's message handler (0x3dce0, brain vtable +0x1c) at once, so the event is in its
//!    queue as the goal posts it; the goal machine takes it at its next FUN_0003abe0 (a failed goal's pop calls it again in the same
//!    step, 0x37e73). The demo takes it at the brain's next step (`alarm::hear`): a frame later.
//!  - **The answer** (`default`, personality.xml: event 93, priority 27, decay 86.86 = a one-shot, one goal, GOAL_HIDE weight 1;
//!    the Fire Hound's h_060e2458 and the Ugly's personalities have no entry of their own): the event joins the calls' queue
//!    (play_alarm.rs `arrive`) and is taken when nothing outranks 27 (GOAL_ALERT's 26, the fight's 18, PATH_TOWARD_HOME's 20.19
//!    all under it): the draw, the start (`start`), the running goal's end (FUN_0003b750: `alert::end_running`) and, once started,
//!    its record erased (FUN_00055c00). HIDE_SLOPPY (123) is the same goal with 30 degrees more on the filter's cone: EVT_USER1
//!    draws HIDE and HIDE_SLOPPY at weight 1 each (priority 15.1, the fight's 18 outranks it).
//!  - **The start** (FUN_0002b5b0, from 0x2b840 and 0x377a0 with the extra degrees 0 and 30.0): refused while the retry timer
//!    (brain+0x194) runs (0x2b5b9-0x2b5dc). The goal's event being 93 sets the flag brain+0x5a8 (`Goal::for_93`: it hides because it
//!    can't attack). The point is the first a flood from the own world point (FUN_000594a0, radius 40 m; 7 m in brain mode 3, which
//!    only a squad brain has) meets that the cover filter accepts (FUN_00020170 with 1.0 to 40 m, +0x244 bit 0 cleared, +0x248 =
//!    the extra degrees, +0x24c = the event's contact for 93, else 0 = every contact: `cover::accepts_hide`), a `<hide-point>`
//!    (kind 2) first, a `<cover-point>` (kind 10) when none. Not accepted: a point another brain (or this one's cover goal's) has
//!    claimed, the filter's claim flag being on (0x201df), nor one outside the home area; a cover point still obeys its set-valid and
//!    the blacklist, a hide point neither. Without a point or a route (FUN_000416a0) it fails: the retry timer is armed at 10 s
//!    (0x2b809) and nothing else happens (the event is dropped, the goal that ran goes on). Else the running goal is ended, the
//!    route started, the alert state brain+0x770 set to 3, the point claimed (brain+0x590) and the line e7eae392 asked.
//!  - **The update** (FUN_0002b8b0, `update`). State 0, the dash: the route walked at **0.4 m** (FUN_00026d80; the demo keeps the 0.4
//!    for the hiding place and walks the entries before it at the usual 2 m, a guess: `WALK_RADIUS`) at **mode 4**
//!    (FUN_0004d970 with 4, 1, 1), the gun left up; at its end the route is reset, QG_RESET_CAUTIOUS_IDLE_TIMER run (the awareness
//!    record's 4 s, `Sensor::cautious_start`), GOAL_IDLE started and the hidden timer armed at a random 20-38 s (FUN_00023900); state
//!    1. State 1, hidden: the timer ticked first. Hiding for 93, the event's contact being gone is done at once (the goal record's
//!    +0x28 object null, or its +0x70 bit 0); else, once the target's entry has been seen with its ray clear over **0.7 s** of this
//!    goal (the +0x14 clock, zeroed at the goal's start: `Goal::seen`), **ATTACK_GUARD's update** (the holder's +0xb0) is the goal's
//!    own: a non-squad brain with the target beyond the gun's reach posts 93 again and fails (the hide ends, the new 93 draws HIDE
//!    again a frame later: a new point, the claim of the old one let go); in reach it looks at the target, fires through the attack
//!    check at 34 degrees and stands (`guard_update`). A squad brain in mode 1 or 4 farther than 3.5 times its leash radius from
//!    its leader is done (a squad brain: not modelled). The timer out is done (2), whatever else; with no guard update running
//!    GOAL_IDLE's update stands it. State 2 (a goal record with an ordered point, +0x88 bit 13): a scripted goal's, not modelled.
//!  - **The end** (0x2b850, `end`): the route reset, the retry timer cleared (stopped: a goal that ran lets the next one start at
//!    once), the alert state set to 0, the claim let go. The goal machine pops the goal's own event first (FUN_000230d0: the 93 is
//!    consumed). The attack goal, erased under HIDE like ALERT's (`alert::end_running`), is drawn afresh from the still-queued
//!    EVT_ENEMY_SEEN when HIDE is done (`Out::Ended`, play_brain.rs `think`).
//!  - **Not modelled**: a squad brain's HIDE (the demo's squad AI runs no goal machine); the point given with the goal (a script's
//!    ordered point, record +0x14) and its state 2; the contact refresh at the dash's end (FUN_00057280 and FUN_00054950 with dt 0:
//!    a fresh ray from the head-to-head test the scan runs every step anyway); the chooser FUN_000239d0 / FUN_0004ad00 that picks the
//!    nearest contact with a clear muzzle line for the seen test, which the demo reads off the brain's target (the nearest seen);
//!    the post-flood refusal for a scripted record with a claimed point (+0x88 bit 2). A hit reaction or a higher event
//!    (INVESTIGATE_GUARD's USER9 at 99, the involuntary USER2 at 100) erases the goal like ALERT's (`erase`, inferred from the same
//!    rule: FUN_0003b750 ends the running goal when another starts over it); its event stays queued and draws it again from its
//!    start when nothing outranks it, unless the decay pass dropped it.
//!
//! Test hooks: `BF_BRAIN_LOG=1` or `BF_ALARM_LOG=1` print each post (with its site), the take, the start (the point, the route, or
//! why it was refused), the state changes and the end; `BF_COVER_LOG=2` also lists the search's candidates and why each is taken
//! or not; `BF_GOAL_WATCH` names the state; `BF_TEST_ALARM=<s>,<name>,cant` (play_alarm.rs) posts 93 to a level character about the
//! controlled one, to stage a hide without an unreachable fight; `BF_TEST_ALARM=<s>,<name>,death` draws EVT_USER1's HIDE;
//! `BF_TEST_REACH=<name>,<m>[;...]` (`test_hooks`) gives a character's gun a shorter reach in FUN_00023d00's test, so that the attack
//! goals' own posts happen against a target the real gun reaches (the e13 hounds).

use bf_viewer::bf::nav::{self, Dest, Graph};

use super::alert::Timer;
use super::goals::{self, Move};
use super::*;

/// EVT_DEBUG1 (93, 0x5d: the EVT_ name table 0x3bdb9c's DEBUG1, `default`'s "place holder for EVT_CANT_ATTACK"): what the attack
/// goals post when their target is out of the gun's reach and not approachable.
pub const EVT_CANT_ATTACK: i64 = 93;
/// GOAL_HIDE (5), from the GOAL_ name table 0x3bcbb4 and the goal table FUN_00012b40's record 0x140 (start 0x2b840, end 0x2b850,
/// update FUN_0002b8b0): `default`'s answer to 93 and USER1's first goal.
pub const GOAL_HIDE: i64 = 5;
/// GOAL_HIDE_SLOPPY (123): the same goal with the filter's extra 30 degrees (start 0x377a0; its end and update are HIDE's, through
/// thunks), USER1's second.
pub const GOAL_HIDE_SLOPPY: i64 = 123;
/// The extra degrees on the filter's cone for GOAL_HIDE_SLOPPY (30.0, 0x41f00000 pushed at 0x377a0), 0 for GOAL_HIDE (the argument of
/// FUN_0002b5b0, which the filter keeps at +0x248 and FUN_00026060 adds to half the point's fov-angle).
const SLOPPY_EXTRA: f32 = 30.0;
/// How long a start that found no point or no route locks the next one out (s): 10.0 (0x41200000, written to brain+0x198 and +0x1a0
/// at 0x2b809, the timer's time and its reload).
const RETRY: f32 = 10.0;
/// The nearest a hide point may be (m): 1.0 (0x3f800000 passed to FUN_00020170).
const MIN_RADIUS: f32 = 1.0;
/// The farthest (m), and the flood's radius: 40.0 (0x42200000 at 0x2b69b). In brain mode 3 hiding for 93 it is 7.0 (0x40e00000);
/// mode 3 is the squad's, which the demo's goal machine doesn't run.
const MAX_RADIUS: f32 = 40.0;
/// The dash's walk radius (m): FUN_00026d80's 0.4 (0x3ecccccd pushed at 0x2bad9), which the game passes for every entry of the
/// route. The demo keeps it for the route's last entry, the hiding place itself (`LAST_RADIUS`); for the entries before it
/// `WALK_RADIUS` is `nav::ARRIVE`, the radius of the demo's other walks: **a guess**, because the demo's steering (play_avoid.rs
/// `feelers`) holds a body 1-2 m off a wall line and its pass test (`nav::passed`, a radius under 1) needs the entry within 0.4 m of the
/// line it moved along, so a character walking along a wall never reaches the entry beside it and circles it until the stuck
/// handling gives the route up (measured on e13, the staged hide of h_0358e3fb: it passed the first entry 1.9 m off, for 18 s).
const WALK_RADIUS: f32 = nav::ARRIVE;
/// The dash's radius for the route's last entry, the hiding place (m): 0.4, the game's.
const LAST_RADIUS: f32 = 0.4;
/// The dash's mode: FUN_0004d970(brain, dt, 4, 1, 1) at 0x2bb3d-0x2bb44, held to the pace level and slowed near the route's end
/// (`Move::held`).
const DASH: i32 = 4;
/// How long it stays hidden (s): FUN_00023900(20.0, 38.0) (0x41a00000, 0x42180000 pushed at 0x2bbd5), a draw per hide.
const HIDDEN: (f32, f32) = (20.0, 38.0);
/// How long (s) the target must have been seen with a clear ray in this goal for the attack to be run from the hiding place: the
/// entry's +0x14 clock over 0.7 (the float at 0x3a5154, compared at 0x2b9a4).
const SEEN_FOR: f32 = 0.7;
/// The line the start asks (0x2b7e3: FUN_00140a60 with 0xe7eae392, the chatter files' line_tag of confed_marine_chatter,
/// mutant_chatter and terrorist_chatter, probability 90): "I'm taking cover", by the data's tag; the Fire Hound's set has none.
const SAY_HIDE: u32 = 0xE7EA_E392;

/// GOAL_HIDE while it runs: the goal (HIDE or HIDE_SLOPPY), the event that drew it and its priority (what outranks it erases it,
/// play_alarm.rs `run`), whether it hides because it can't attack (`Goal::for_93`, brain+0x5a8), its contact (the goal record's
/// +0x58: the event's: 93's target), the point (a node) and its kind (2 hide, 10 cover), the state (brain+0x594: 0 the dash, 1
/// hidden), the hidden timer (holder+0x558), the target's seen clock (the entry's +0x14) and the time since the start (the log's).
#[derive(Clone, Debug)]
struct Goal {
    id: i64,
    event: i64,
    priority: f32,
    for_93: bool,
    enemy: Option<Who>,
    point: u32,
    kind: u8,
    state: u8,
    hidden: Timer,
    seen: f32,
    time: f32,
}

/// A brain's GOAL_HIDE state (`Goals::hide`): the goal while it runs and the retry timer (brain+0x194, on the brain's timer list:
/// ticked at the top of every AI update, `tick`). The event that draws it joins play_alarm.rs's queue.
#[derive(Clone, Debug, Default)]
pub struct State {
    goal: Option<Goal>,
    retry: Timer,
    /// BF_TEST_REACH's value for this character (`test_hooks`): the reach FUN_00023d00's test takes for the held gun, whatever the gun's
    /// own is (`test_reach`). None: the gun's.
    reach: Option<f32>,
}

impl State {
    /// The goal's name and state for the watch and the log (BF_GOAL_WATCH, `Goals::now_name`).
    pub fn name(&self) -> Option<&'static str> {
        self.goal.as_ref().map(|g| match (g.id, g.state) {
            (GOAL_HIDE_SLOPPY, 0) => "HIDE_SLOPPY: dashes to its hiding place",
            (GOAL_HIDE_SLOPPY, _) => "HIDE_SLOPPY: hidden",
            (_, 0) => "HIDE: dashes to its hiding place",
            _ => "HIDE: hidden",
        })
    }

    /// The goal that runs (brain+0x44), GOAL_HIDE or GOAL_HIDE_SLOPPY, None when neither: the burst gate tells them apart
    /// (#569: HIDE is one of FUN_00024950's near goals, HIDE_SLOPPY isn't; play_brain.rs `think`).
    pub fn goal(&self) -> Option<i64> {
        self.goal.as_ref().map(|g| g.id)
    }
}

/// What a frame of `run` asks of the brain (play_brain.rs `think`, as play_alert.rs `Out`).
pub enum Out {
    /// no GOAL_HIDE runs: the brain's other goals go on
    Off,
    /// GOAL_HIDE holds the character this frame: where it faces (a position; None, the way it moves or faces), the target it fires
    /// at (the guard update's attack check), whether the gun is up
    Busy { face: Option<Vec3>, fire: Option<Vec3>, aim: bool },
    /// GOAL_HIDE is over this frame (done, or failed): the attack goal is drawn afresh by the caller from the still-queued
    /// EVT_ENEMY_SEEN, the frame going on to it
    Ended,
}

/// Whether BF_BRAIN_LOG or BF_ALARM_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok() || std::env::var("BF_ALARM_LOG").is_ok())
}

/// The world's ray as the route code asks it (FUN_0004ce30).
fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// A point's name and place for the log.
fn point_name(g: &Graph, p: u32) -> String {
    let n = &g.nodes[p as usize];
    format!("h_{:08x} ({:.1}, {:.1})", n.name, n.at.x, n.at.z)
}

/// EVT_DEBUG1 (93) about `enemy` (its node position, the hips, `hips`) for `m`'s own brain (the six posts of the attack goals, see
/// the module notes): `why` names the site, `label` the brain. It reaches the queue at the brain's next step, like any message
/// (`alarm::hear`: a post made again meanwhile refreshes the one queued). The log says how far the target is and how far the held
/// gun reaches (FUN_00023d00's two numbers).
pub fn post(m: &mut Player, enemy: Who, hips: Vec3, why: &str, label: &str) {
    if log_on() {
        let (apart, reach) = (hips.distance(missile::root_point(m)), vary::gun_reach(m));
        println!("t={:.2} brain {label}: posts EVT_DEBUG1 (93, CANT_ATTACK) about {enemy:?} {apart:.1} m off, its gun's reach {reach:.1} m ({why})", m.sim_time);
    }
    let me = m.who();
    alarm::hear(m, EVT_CANT_ATTACK, alarm::Subject::Contact(enemy), me);
}

/// BF_TEST_REACH's reach for `m`'s gun, when the hook names it (`test_hooks`): what FUN_00023d00's test takes for the held gun
/// (`vary::gun_reach`, the cover goal's `Ctx::reach`) instead of the gun's own. A test's edit of the gun, so that a target within the
/// real reach (the Fire Hounds' breath reaches 90 m, so e13's hounds at 12-34 m are within it) can be staged beyond it: the posts of
/// EVT_DEBUG1 then come from the attack goals themselves, their route budget refusing the approach as they do in the game.
pub fn test_reach(m: &Player) -> Option<f32> {
    m.goals.hide.reach
}

/// BF_TEST_REACH's edit for the tests of other modules: `reach` m for `m`'s held gun in FUN_00023d00's test (`test_reach`), None for
/// the gun's own (play_ai_triggers.rs's scripted GOAL_ATTACK, #655).
#[cfg(test)]
pub fn set_test_reach(m: &mut Player, reach: Option<f32>) {
    m.goals.hide.reach = reach;
}

/// BF_TEST_REACH=<name>,<m>[;...]: every frame, the level character whose brain is named `name` (contains, any case, as BF_BRAIN_LOG
/// names it; `h_` and the hash, or "Fire Hound") takes `m` metres for its held gun's reach in FUN_00023d00's test (`test_reach`).
/// Logged once each. Run at the start of play.rs `update_player` beside play_hearing.rs `test_hooks` (a function, not a system of its
/// own, so the schedule keeps the order it had without the module: #240's captures).
pub fn test_hooks(squad: &mut [Player]) {
    static CACHE: std::sync::OnceLock<Vec<hearing::Setting>> = std::sync::OnceLock::new();
    let list = CACHE.get_or_init(|| hearing::settings("BF_TEST_REACH"));
    if list.is_empty() {
        return;
    }
    for u in squad.iter_mut().filter(|u| !u.dead) {
        let Some(label) = u.brain.as_ref().map(|b| b.label().to_ascii_lowercase()) else { continue };
        let Some(s) = list.iter().find(|s| label.contains(&s.name)) else { continue };
        if u.goals.hide.reach != Some(s.value) {
            println!("t {:.2}: BF_TEST_REACH: {label} takes {} m for its held gun's reach", u.sim_time, s.value);
            u.goals.hide.reach = Some(s.value);
        }
    }
}

/// The retry timer's tick, at the top of the brain's AI update (play_brain.rs `think`: it is on the brain's timer list, registered at
/// 0x174aa, ticked whatever the goal, as GOAL_ALERT's timer B is).
pub fn tick(m: &mut Player, dt: f32) {
    m.goals.hide.retry.tick(dt);
}

/// The priority with which GOAL_HIDE holds `u`'s brain: its event's while the goal runs, None else (the damage events' and the
/// throw's drops: `goals::held`).
pub fn holds(u: &Player) -> Option<f32> {
    u.goals.hide.goal.as_ref().map(|g| g.priority)
}

/// Whether GOAL_HIDE runs on `u`'s brain.
pub fn running(u: &Player) -> bool {
    u.goals.hide.goal.is_some()
}

/// The goal's end (0x2b850), called when it is done, failed or ended by another: the route reset (FUN_0004e8f0), the retry timer
/// stopped (brain+0x19c = (old & 0xfa) | 2 with +0x198 and +0x1a0 zeroed), the alert state set to 0 (brain+0x770) and the point let
/// go (brain+0x590). `g` the level's points, for the route and the claim.
fn end(m: &mut Player, g: Option<&mut Graph>, goal: &Goal) {
    if let Some(g) = g {
        routes::stop(m, g);
        g.nodes[goal.point as usize].state &= !nav::CLAIMED;
    }
    m.goals.hide.retry.stop();
    m.sensor.set_alert(0);
}

/// GOAL_HIDE ended and erased under a goal of a higher event that started over it (FUN_0003b750 calls its end, FUN_00055c00 erases
/// the record: INVESTIGATE_GUARD's USER9 at 99, play_alarm.rs; a hit reaction's involuntary EVT_USER2 at 100; the fight's 18 over
/// EVT_USER1's 15.1): no resume. Its event, no longer its goal's, stays queued: a one-shot is dropped by the decay pass unless it is
/// the front, and then draws it again from its start. `why` and `label` are for the log.
pub fn erase(m: &mut Player, g: Option<&mut Graph>, label: &str, why: &str) {
    let Some(goal) = m.goals.hide.goal.take() else { return };
    end(m, g, &goal);
    alarm::disown_event(m);
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_HIDE erased ({why}): its event {} stays queued; it is not resumed", m.sim_time, goal.event);
    }
}

/// A scripted goal took the brain over (play_ai_triggers.rs `end_own`, which also empties the calls' queue): GOAL_HIDE's end is
/// called and the record goes with the stack's bottom.
pub fn interrupted(m: &mut Player, g: Option<&mut Graph>, label: &str) {
    let Some(goal) = m.goals.hide.goal.take() else { return };
    end(m, g, &goal);
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_HIDE ends: a scripted goal takes over", m.sim_time);
    }
}

/// A dead character's brain stops (play.rs, beside `cover::dead`): the goal's end lets its point go.
pub fn dead(m: &mut Player, g: Option<&mut Graph>) {
    if let Some(goal) = m.goals.hide.goal.take() {
        end(m, g, &goal);
    }
}

/// A start that found no point or no route (0x2b809): the retry timer armed at RETRY and the reason handed back.
fn fail(m: &mut Player, why: String) -> Result<(), String> {
    m.goals.hide.retry.arm(RETRY);
    Err(why)
}

/// GOAL_HIDE's (`goal` 5) or GOAL_HIDE_SLOPPY's (123) start (FUN_0002b5b0) for the event `event` about `subject` at `priority`, taken
/// from the queue by play_alarm.rs `take` (`learned` the contacts the event's quick goal ADD OBJ TO CONTACTS has just added, which the
/// demo's sensor takes in only after the frame's calls, `everyone` the frame's characters, `leash` the home area, `cover` the cover goals' state:
/// the blacklist, and the point the running cover goal holds, which the game's goal machine has let go before the start and the demo
/// lets go only once the start has found its route, `cover::accepts_hide`). Ok once the goal runs. An Err says why it refused:
/// the retry timer runs, or no point, or no route (then the timer is armed). The caller drops the event on a refusal and goes on
/// with the goal that ran.
#[allow(clippy::too_many_arguments)]
pub fn start(m: &mut Player, mut g: Option<&mut Graph>, cover: &mut cover::Cover, leash: &goals::Leash, goal: i64, event: i64, subject: alarm::Subject,
             priority: f32, learned: &[Who], everyone: &[follow::Lead], label: &str) -> Result<(), String> {
    // (0x2b5b9-0x2b5dc: bit 0 of brain+0x19c set and the time left, brain+0x198, over 0)
    if m.goals.hide.retry.live() {
        return Err(format!("its retry timer still runs ({:.1} s left: 0x2b5dc)", m.goals.hide.retry.left()));
    }
    let Some(g) = g.as_deref_mut() else { return Err("this map has no world points".into()) };
    let now = m.sim_time;
    // (0x2b5e6-0x2b625: the goal being drawn for event 93 sets brain+0x5a8)
    let for_93 = event == EVT_CANT_ATTACK;
    let enemy = match subject {
        alarm::Subject::Contact(w) => Some(w),
        _ => None,
    };
    let Some(own) = m.router.own.point else { return fail(m, "it has no own world point to flood from".into()) };
    // (0x2b680-0x2b6e2: the filter's enemy is the event's contact when hiding for 93, else it is 0: every contact the brain has)
    let hips_of = |w: Who| everyone.iter().find(|l| l.who == w).map(|l| l.hips);
    let enemies: Vec<Vec3> = match enemy.filter(|_| for_93).and_then(hips_of) {
        Some(h) => vec![h],
        None => {
            // (the event's quick goal ADD OBJ TO CONTACTS ran before the draw, FUN_0003b580: the contact it adds is one of them)
            let mut all: Vec<Who> = m.sensor.each().map(|(w, _)| w).collect();
            all.extend(learned.iter().filter(|w| !all.contains(w)).copied().collect::<Vec<_>>());
            all.into_iter().filter_map(hips_of).collect()
        }
    };
    let me = missile::root_point(m);
    let extra = if goal == GOAL_HIDE_SLOPPY { SLOPPY_EXTRA } else { 0.0 };
    let trace = cover::candidates_logged();
    // (the flood's kind 2, the hide points, then 10, the cover points: 0x2b6f5, 0x2b716)
    let found = [nav::kind::HIDE, nav::kind::COVER].into_iter().find_map(|kind| {
        let gr: &Graph = g;
        gr.flood(own, MAX_RADIUS, |p| cover::accepts_hide(gr, cover, p, kind, me, leash, &enemies, (MIN_RADIUS, MAX_RADIUS), extra, trace, label, now))
            .and_then(|path| path.last().copied()).map(|p| (kind, p))
    });
    let Some((kind, point)) = found else {
        return fail(m, format!("no hide point and no cover point within {MAX_RADIUS} m of {} the filter takes against {} enem{} (FUN_000594a0: 0x2b809)", point_name(g, own),
                               enemies.len(), if enemies.len() == 1 { "y" } else { "ies" }));
    };
    // (the route's test first: the demo ends the running goal only for a start that goes on; FUN_000416a0, 0x2b75d)
    if let Err(e) = g.plan(m.position, Some(own), Dest::Point(point), None, &ray) {
        return fail(m, format!("no route to {} ({e:?}: FUN_000416a0, 0x2b809)", point_name(g, point)));
    }
    // (a goal that is running ends: ALERT's record, an earlier HIDE (EVT_USER1's under a 93), the cover goal, the attack goal ...)
    if alert::running(m) {
        alert::erase(m, Some(&mut *g), label, "GOAL_HIDE's event outranks it");
    }
    if let Some(old) = m.goals.hide.goal.take() {
        end(m, Some(&mut *g), &old);
        alarm::disown_event(m);
    }
    // (`end_running` is GOAL_ALERT's, the fight's first goal, and holds the fight for its end: a hide drawn with no fight, no contact and
    // no contact learned this step holds none, or the next step's `fight_ended` would drop the route just started)
    let fighting = m.goals.attack.is_some() || m.goals.fight_held || m.sensor.known() > 0 || !learned.is_empty();
    let what = alert::end_running(m, Some(&mut *g), cover, label);
    m.goals.fight_held &= fighting;
    if let Err(e) = routes::plan(m, g, Dest::Point(point), "GOAL_HIDE") {
        return fail(m, format!("no route to {} ({e:?})", point_name(g, point)));
    }
    // (0x2b7a6-0x2b7e3: brain+0x770 = 3, the state 0, the claim moved to the new point, the line asked)
    m.sensor.set_alert(3);
    g.nodes[point as usize].state |= nav::CLAIMED;
    chatter::say_ai(m, SAY_HIDE);
    if log_on() {
        let n = &g.nodes[point as usize];
        let steps = m.router.walker.as_ref().map_or(0, |w| w.entries.len());
        println!("t={now:.2} brain {label}: {} starts (EVT {event} about {}, priority {priority}) over {what}, whose end is called: the {} {} {:.1} m off (3D), a route of {steps} entries, \
                  {} enem{} to hide from, the cone's extra {extra} degrees",
                 if goal == GOAL_HIDE_SLOPPY { "GOAL_HIDE_SLOPPY" } else { "GOAL_HIDE" }, enemy.map_or("no contact".to_string(), |w| format!("{w:?}")),
                 if kind == nav::kind::HIDE { "hide point" } else { "cover point" }, point_name(g, point), n.at.distance(me), enemies.len(),
                 if enemies.len() == 1 { "y" } else { "ies" });
    }
    m.goals.hide.goal = Some(Goal { id: goal, event, priority, for_93, enemy, point, kind, state: 0, hidden: Timer::default(), seen: 0.0, time: 0.0 });
    Ok(())
}

/// One frame of GOAL_HIDE for `m`'s brain (see the module notes), when its goal runs (started by play_alarm.rs `take`): a hit
/// reaction playing erases it (inferred, as ALERT's: the stun or knock-down was drawn over it), else the update runs. `target` the
/// brain's target, `fire` the hips it may fire at this frame (play_brain.rs `think`), `everyone` the frame's characters, `squad` whether
/// the brain is a squad brain (brain+0x3c4 bit 8: the type's h_e78efbb2), which ATTACK_GUARD's update, run from the hidden state, tests.
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, mut g: Option<&mut Graph>, target: Option<Who>, fire: Option<Vec3>, everyone: &[follow::Lead], squad: bool, label: &str, dt: f32) -> Out {
    if m.goals.hide.goal.is_none() {
        return Out::Off;
    }
    // (a hit reaction playing was drawn by an event over 27, the involuntary EVT_USER2 at 100: it erases the goal, which its
    // event draws again from its start once the reaction is over)
    if enemies::reaction_playing(m) {
        erase(m, g.as_deref_mut(), label, "a hit reaction drawn over 27 plays");
        return Out::Off;
    }
    let Some(mut goal) = m.goals.hide.goal.take() else { return Out::Off };
    match update(m, g.as_deref_mut(), &mut goal, target, fire, everyone, squad, label, dt) {
        Some(out) => {
            m.goals.hide.goal = Some(goal);
            out
        }
        None => {
            // (the goal's own event popped, FUN_000230d0 at 0x379ae; its end, 0x2b850)
            alarm::pop_own(m);
            end(m, g, &goal);
            goals::stand(m);
            Out::Ended
        }
    }
}

/// GOAL_HIDE's update (FUN_0002b8b0): `Some` while it runs (what the frame asks of the brain), None when it is over, done (2) or
/// failed (0), the reason logged.
#[allow(clippy::too_many_arguments)]
fn update(m: &mut Player, g: Option<&mut Graph>, goal: &mut Goal, target: Option<Who>, fire: Option<Vec3>, everyone: &[follow::Lead], squad: bool, label: &str,
          dt: f32) -> Option<Out> {
    goal.time += dt;
    // (the target's entry's +0x14: FUN_00054950 adds the step's time while the entry is seen, zeroes it after a step without,
    // and the goal's start zeroed it, 0x23f20)
    goal.seen = if target.and_then(|t| m.sensor.unseen(t)) == Some(0.0) { goal.seen + dt } else { 0.0 };
    match goal.state {
        0 => dash(m, g, goal, label, dt),
        _ => hidden(m, goal, target, fire, everyone, squad, label, dt),
    }
}

/// State 0 (0x2baa4-0x2bc00): the route walked at WALK_RADIUS, LAST_RADIUS for the hiding place (FUN_00026d80), the steering and the
/// move at DASH (even in the update that ends the walk, which then goes on to the end block); at the walk's end (or with no route)
/// the route is reset, the quick goal QG_RESET_CAUTIOUS_IDLE_TIMER run, GOAL_IDLE started and the hidden timer armed at a draw of
/// HIDDEN: state 1. A route another goal dropped meanwhile is planned again to the point, a point within LAST_RADIUS being the end
/// (the demo's: the game's state 0 takes an empty route for the walk's end).
fn dash(m: &mut Player, g: Option<&mut Graph>, goal: &mut Goal, label: &str, dt: f32) -> Option<Out> {
    let busy = || Some(Out::Busy { face: None, fire: None, aim: true });
    let Some(g) = g else {
        hide_here(m, goal, None, label);
        return busy();
    };
    let at = g.nodes[goal.point as usize].at;
    if !m.router.walking() {
        let off = m.position.xz().distance(at.xz());
        if off <= LAST_RADIUS || routes::plan(m, g, Dest::Point(goal.point), "GOAL_HIDE (again)").is_err() {
            hide_here(m, goal, Some(g), label);
            return busy();
        }
    }
    let s = routes::step(m, g, WALK_RADIUS, LAST_RADIUS);
    if !s.walking {
        hide_here(m, goal, Some(&mut *g), label);
    }
    // (the move in the update that ends the walk too, 0x2bb24-0x2bb44)
    goals::go(m, Some(&*g), s.target, Move::held(DASH), true, dt);
    busy()
}

/// The walk's end block (0x2bb55-0x2bc00): the route reset (FUN_0004e8f0), QG_RESET_CAUTIOUS_IDLE_TIMER (FUN_0003a4a0: the awareness
/// record's 4 s), GOAL_IDLE's start, the hidden timer armed (the draw of HIDDEN) and state 1. (Not modelled: the target's contact
/// refreshed from a ray at dt 0, 0x2bc02-0x2bc72.)
fn hide_here(m: &mut Player, goal: &mut Goal, g: Option<&mut Graph>, label: &str) {
    let mut off = None;
    if let Some(g) = g {
        off = Some((point_name(g, goal.point), m.position.xz().distance(g.nodes[goal.point as usize].at.xz())));
        routes::stop(m, g);
    }
    m.sensor.cautious_start();
    let t = cover::rand(m, HIDDEN);
    goal.hidden.arm(t);
    goal.state = 1;
    if log_on() {
        let (name, off) = off.unwrap_or(("its place".into(), 0.0));
        println!("t={:.2} brain {label}: GOAL_HIDE: at the {} {name}, {off:.2} m across ({:.1} s in): hidden for {t:.1} s", m.sim_time,
                 if goal.kind == nav::kind::HIDE { "hide point" } else { "cover point" }, goal.time);
    }
}

/// What state 1's tests came to (the update's local at [esp+0x18]): on (1), done (2) or failed (0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    On,
    Done,
    Failed,
}

/// State 1 (0x2b8fa-0x2ba97): the hidden timer ticked. Hiding for 93: the event's contact gone is done; the target seen over SEEN_FOR
/// of this goal runs ATTACK_GUARD's update (`guard_update`), whose result is the goal's. Then the timer: out is done, else with no
/// guard update running GOAL_IDLE's update (a stand asked).
#[allow(clippy::too_many_arguments)]
fn hidden(m: &mut Player, goal: &mut Goal, target: Option<Who>, fire: Option<Vec3>, everyone: &[follow::Lead], squad: bool, label: &str, dt: f32) -> Option<Out> {
    let log = log_on();
    goal.hidden.tick(dt);
    let mut verdict = Verdict::On;
    let mut guard: Option<Out> = None;
    if goal.for_93 {
        // (0x2b97a-0x2b989: the goal record's contact, +0x28, null or its +0x70 bit 0 set: done)
        let alive = goal.enemy.and_then(|w| everyone.iter().find(|l| l.who == w)).is_some_and(|l| l.alive);
        if !alive {
            verdict = Verdict::Done;
            if log {
                println!("t={:.2} brain {label}: GOAL_HIDE: the character it hides from is gone: done", m.sim_time);
            }
        } else if let Some((t, hips)) = target.and_then(|t| everyone.iter().find(|l| l.who == t).map(|l| (t, l.hips))).filter(|_| goal.seen > SEEN_FOR) {
            // (0x2b98f-0x2b9d7: the target's entry, its ray clear and its +0x14 clock over 0.7: ATTACK_GUARD's update, holder +0xb0)
            let (v, out) = guard_update(m, t, hips, fire, squad, label);
            (verdict, guard) = (v, out);
        }
    }
    // (0x2ba4f-0x2ba6b: the timer not running or run out: done, whatever the rest came to)
    if !goal.hidden.live() {
        if log && verdict != Verdict::Done {
            println!("t={:.2} brain {label}: GOAL_HIDE: its hidden time is out ({:.1} s in): done", m.sim_time, goal.time);
        }
        verdict = Verdict::Done;
    }
    if verdict != Verdict::On {
        return None;
    }
    match guard {
        Some(out) => Some(out),
        None => {
            // (GOAL_IDLE's update: a stand asked, FUN_000279d0)
            goals::stand(m);
            Some(Out::Busy { face: None, fire: None, aim: false })
        }
    }
}

/// ATTACK_GUARD's update as GOAL_HIDE's calls it (0x31b40: the 0x31bff-0x31c3c test, then 0x31c3c on): for a brain out of the squad (`squad`
/// false: brain+0x3c4 bit 8 clear, 0x31bff-0x31c08) whose target `who` (its node position `hips`) is beyond the held gun's reach it posts
/// EVT_DEBUG1 (93) again and fails (0x31c17); in reach, or for a squad brain whatever the reach, it looks at the target, runs the attack
/// check at GUARD_ANGLE (it fires only when its refusals pass, `fire` being the hips the brain may fire at this frame) and stands
/// (FUN_0004d970 mode 1). The verdict and what the frame asks of the brain.
fn guard_update(m: &mut Player, who: Who, hips: Vec3, fire: Option<Vec3>, squad: bool, label: &str) -> (Verdict, Option<Out>) {
    if let Some((apart, reach)) = vary::beyond_reach(m, hips).filter(|_| !squad) {
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_HIDE: seen over {SEEN_FOR} s by its target {apart:.1} m off, beyond its gun's reach {reach:.1} m: ATTACK_GUARD's update fails", m.sim_time);
        }
        post(m, who, hips, "ATTACK_GUARD's update (0x31c17), run by GOAL_HIDE's", label);
        return (Verdict::Failed, None);
    }
    goals::stand(m);
    (Verdict::On, Some(Out::Busy { face: Some(hips), fire, aim: true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hidden time is a draw of 20-38 s (FUN_00023900(20.0, 38.0): u in [0, 1) of the span), and its timer counts at the demo's
    /// fixed 1/15 s step: armed at 20 s it runs out on the 300th tick (or the next).
    #[test]
    fn the_hidden_timer_runs_out_after_its_draw() {
        let (a, b) = HIDDEN;
        for u in [0.0_f32, 0.5, 0.999] {
            let t = a + u * (b - a);
            assert!((20.0..38.0).contains(&t));
        }
        let mut x = Timer::default();
        x.arm(20.0);
        let dt = 1.0 / 15.0;
        let ticks = (1..1000).find(|_| {
            x.tick(dt);
            !x.live()
        });
        // (the f32 sum of 300 steps may come up a hair short of 20.0: the 300th tick or the next)
        assert!(matches!(ticks, Some(300 | 301)), "{ticks:?}");
    }

    /// The retry timer: armed by a failed start it refuses the next ones for RETRY s (a live timer), and the goal's end clears it
    /// (stopped, so not live), as 0x2b850 does.
    #[test]
    fn the_retry_timer_refuses_for_ten_seconds() {
        let mut t = Timer::default();
        assert!(!t.live(), "never armed: the start isn't refused");
        t.arm(RETRY);
        assert!(t.live());
        let dt = 1.0 / 15.0;
        for _ in 0..149 {
            t.tick(dt);
        }
        assert!(t.live(), "9.93 s in: still refused");
        t.tick(dt);
        t.tick(dt);
        assert!(!t.live(), "10 s in: free again");
        t.arm(RETRY);
        t.stop();
        assert!(!t.live(), "the end clears it");
    }
}
