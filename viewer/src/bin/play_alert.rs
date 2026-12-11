//! GOAL_ALERT (#389, part G of #26; viewer/docs/brain/alert.md): what a brain of the alert personality h_e399930f
//! (e23's Ugly Mutant h_f4d2c7bd and its three spawn copies, e16's two militia) does once it has an enemy identified:
//! it aims a second at its enemy, runs to the nearest `<alert-point>`, stopping every two seconds of the run for its
//! `alert` overlay, and calls the friends round it, at 40 m as it starts and once there, at 15 m every three
//! seconds. Every function cited is in viewer/docs/code-map/ai.md, "AI"; the reading is todo/389-alert/answers.md
//! (Q1-Q9, the asm of 0x2bc90 / FUN_0002bf60 read whole), the footage todo/389-alert take01 and todo/132-mutants
//! take06 / take08, measured in todo/389-alert/spec.md.
//!
//!  - **The event** (play_brain.rs `first_known`): EVT_FIRST_ENEMY_KNOWN (88), posted once a brain's life (brain+0x3c4
//!    bit 5) by the scan when a contact is seen and identified (FUN_00044140 at 0x44346), or by the quick goal ADD OBJ TO
//!    CONTACTS when it adds a character (0x3a7e9). Identified is the contact entry's +0x80 bit 2 (FUN_00054f90): within
//!    15 m at once, beyond when the seen character's stealth less half its seconds of unbroken sight comes down to the
//!    watcher's perception (4.7 s of a standing Tex for an Ugly). h_e399930f's entry draws GOAL_ALERT (16) at **26**,
//!    decay 0; no other personality of the data has one. The event waits in the queue (`State::event`, `post`) until
//!    the goal machine takes it: at once, over anything under 26 (the attack goal's 18, PATH_TOWARD_HOME's 20.19, the
//!    calls' 14.x), but not over a dodge, a stun or a knock-down (class 0x30) nor a grenade throw (0x22: the caller's
//!    order), nor while a scripted goal holds the brain, nor behind an event over 26 still due (a hit's involuntary
//!    EVT_USER2 at 100, the front of the queue: `enemies::pending_over`). A hit or a near miss posts no 88 itself: its
//!    USER2 or USER9 is the front, so USER1's quick goal never runs (play_brain.rs `Brain::attacked`).
//!  - **The take** (FUN_0003b580, `take`): the draw (goal 16, weight 1), the running goal's end (FUN_0003b750: the
//!    attack goal's, DEBUG1's letting its cover point go, the fallback's, a walk home's), the start; once it started
//!    the goal machine erases the record under it (FUN_00055c00): **the attack goal isn't resumed but drawn afresh from
//!    the still-queued EVT_ENEMY_SEEN when ALERT is over** (`Out::Ended`, play_brain.rs `think`), a new cover pick
//!    whose first act is its call for help.
//!  - **The start** (0x2bc90, `start`): timers A (1.0 s), B (3.0 s) and C (2.0 s) armed; the alert point is the first
//!    `<alert-point>` (kind 9) a flood from the own world point meets within 80 m (FUN_000594a0 with the kind filter
//!    0x3a400c over FUN_00020100(0, 80.0, FLT_MAX): valid, within 80 m of the hips, 3D); **none refuses** (0x2bde6), and
//!    so does no route to it (FUN_000416a0, 0x2be5c); a scripted record's occupied point refuses too (0x2bdfc, record
//!    +0x88 bit 2: never an event-drawn one, so not modelled). A refusal drops the event, the goal that ran goes on, and
//!    bit 5 stays set: that brain never alerts again. Else the route is started (FUN_00025730) and **EVT_ALARM_LONG_RANGE
//!    is posted at 40 m with the enemy as its contact** (FUN_00012320 at 0x2bea6: play_alarm.rs's post).
//!  - **The update** (FUN_0002bf60, `update`): no target (FUN_00049ca0) or no contact entry for the goal's enemy: done
//!    at once. **Timer B**, on the brain's timer list (ticked at the top of every AI update, 0x1b0d7, `tick`), run out:
//!    armed again at 3.0 and **EVT_ALARM_CLOSE_RANGE at 15 m** with the world point the enemy was last seen at
//!    (FUN_00023b20, the entry's +0x48: play_alarm.rs `call`), in every state. Then the state (holder+0x56c):
//!    * **0**: A ticked; run out, state 1. Else the attack check at **25 degrees** (FUN_00024f80(brain, target, 25.0, 0):
//!      it raises the gun and fires only when its refusals pass, the angle between the view and the target among them)
//!      and the look override (brain+0x488) the unit vector to the target, which the steering turns the view to at the
//!      type's turn-rate x 1.8 (162 degrees a second for the Ugly). No move is asked (FUN_0004d970 isn't called): it
//!      stands, the pace record's mode asked left as it was; a crouch from the cover it held stays.
//!    * **1**: the gun down (char+0x7dc = 0), the look let go, C ticked; C run out: C stopped and the **alert motion**
//!      started (0x40770: CT_ALERT and the line `sound_alarm`, f0c2990c, for a type whose motion set has an overlay of
//!      motion-type 1). Then, with route entries, the walk (FUN_00026d80 at **2.0 m**, a point's own radius over it), the
//!      steering and the move at **mode 3, the run**, held to the pace level and slowed near the route's end
//!      (FUN_0004d970(brain, dir, 3, 1, 1)); the walk's end (within the radius of its last point) starts GOAL_IDLE and
//!      goes to state 2.
//!    * **2**: GOAL_IDLE's update (a stand asked, FUN_000279d0) until the current MOTION is an idle, none or stop one
//!      (FUN_00126ba0), then **EVT_ALARM_LONG_RANGE at 40 m with a bare position** (FUN_00023a80: the entry's last-seen
//!      position, +0x3c), which GOAL_INVESTIGATE can't use and refuses; state 3.
//!    * **3**: done once the alert motion's flag is clear.
//!    * **The tail, every state**: while the alert motion's flag is set its update runs (0x407e0): a stand asked last
//!      (FUN_0004d970 mode 1, so the pace level steps down a notch at a time and the walk's own move is held to it: **the
//!      stand**, 0.17 s a notch for an alerted brain, #434), and the command step: CT_ALERT asked until the `alert`
//!      overlay is the character's current one (CT_ALERT puts it in the pending slot, 0x122216; the character update
//!      starts it when no overlay plays), then done once it no longer is: C armed again at 2.0, the flag cleared.
//!  - **The end** (0x28e70): the route reset. The goal machine pops the goal's own event (FUN_000230d0: 88 is consumed),
//!    starts the base goal again and takes the queue's front with dt 0 (0x37e73): EVT_ENEMY_SEEN, a fresh attack goal,
//!    or PATH_TOWARD_HOME (20.19) when the run took it out of its home area.
//!  - **The scripted ALERT** (#655; e16's ai-triggers list goal 16 six times, none with a record object:
//!    `scripted_start`, `scripted_update`, run by play_ai_triggers.rs): the same start with the record's world point (else
//!    the alert point search, `alert_point`), its route started and EVT_ALARM_LONG_RANGE posted at 40 m with no subject
//!    (the record's object, none, 0x2bea6); its update asks the contact entry of the record's object, which a null key
//!    hasn't (FUN_000388b0), and returns 2 at once (0x2bfdd-0x2bfed): the record pops at its first update and its end resets
//!    the route. It never aims, runs or plays its motion.
//!  - **Not modelled**: the per-goal seen clocks the holder's vtable +4 zeroes at the start (0x23f20: their readers aren't the
//!    demo's), the snapshot a refused start restores (the demo calls no end before a start that will refuse, so the
//!    goal that ran simply goes on), the hook 0x2c400 (it copies a seen enemy's place to holder+0x570, which nothing reads).
//!
//! Test hooks: `BF_BRAIN_LOG=1` or `BF_ALARM_LOG=1` print the event's post (play_brain.rs), the take, the start (the
//! point, its route) or why it was refused, the goal ended under it, each state, each timer that runs out, the alert
//! motion and its overlay, the posts (play_alarm.rs's lines: who they reached), the end; `BF_GOAL_WATCH` names the
//! state; `BF_TEST_PERSONALITY=<name>,<h_personality>` (play_brain.rs) gives a brain another personality, for the
//! refusal (`BF_MAP=tutorial`: no alert point).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::nav::{self, Dest, Graph};

use super::goals::{self, Move};
use super::*;

/// EVT_FIRST_ENEMY_KNOWN (88, the EVT_ name table 0x3bdb9c): posted once a brain's life when its first enemy is
/// identified (play_brain.rs `first_known`).
pub const EVT_FIRST_ENEMY_KNOWN: i64 = 88;
/// GOAL_ALERT (16, the GOAL_ name table 0x3bcbb4): h_e399930f's goal for it (personality.xml line 518, weight 1), and the
/// goal of six records of e16's ai-triggers (play_ai_triggers.rs, `scripted_start`, #655).
pub const GOAL_ALERT: i64 = 16;
/// Timer A (holder+0x57c, 1.0 = 0x3f800000 at 0x2bcdb): state 0's length.
const AIM_TIME: f32 = 1.0;
/// Timer B (holder+0x58c, the brain's +0x5cc, 3.0 = 0x40400000 at 0x2bd05 and 0x2be7a, again at 0x2c00f): the
/// EVT_ALARM_CLOSE_RANGE cadence. take01: 2.990, 2.978, 2.999, 3.002 s by the app clock.
const CLOSE_EVERY: f32 = 3.0;
/// Timer C (holder+0x59c, 2.0 = 0x40000000 at 0x2bd28 and 0x2c3af): the walking time between two alert motions.
const WALK_TIME: f32 = 2.0;
/// The flood's reach for an alert point (m: FUN_00020100's 80.0, 0x42a00000 at 0x2bd90, 3D from the hips).
const POINT_REACH: f32 = 80.0;
/// The walk's radius (m: FUN_00026d80's 2.0, 0x40000000 pushed at 0x2c226; a point's own h_e6564e8a over it).
/// take06, take01 and take08 stop 1.71, 1.81 and 1.97 m off the point.
const ARRIVE: f32 = 2.0;
/// State 1's move: mode 3, the run (FUN_0004d970(brain, dir, 3, 1, 1) at 0x2c2c9).
const RUN: i32 = 3;
/// State 0's attack check angle (degrees: 25.0, 0x41c80000 at 0x2c0bd).
const AIM_ANGLE: f32 = 25.0;
/// The view's turn for a type without the squad bit (FUN_00019ed0: the type's turn-rate, type+0x2d0, x char+0x7ec, which
/// the brain's set-up makes 1.8 for such a type, 0x17737): the Ugly's 90 degrees a second x 1.8 = 162 (todo/389-alert
/// answers §7). State 0's look turns it from where the body faced to the enemy, and the attack check's 25 degrees are
/// measured against it; in state 1 it follows the move again at the same rate. The demo's body follows the view (the
/// stand's turn, play.rs `TURN_RATE`, is faster), and once a round is let through the aim goes onto the target.
const VIEW_FACTOR: f32 = 1.8;
/// The view's turn stops within this of the way it turns to (rad: 0x3a4fe0 = 0.0174533 at 0x1a009, a degree).
const VIEW_LEAST: f32 = 0.017_453_3;
/// The alert motion's overlay type, OMT_ALERT (1: CT_ALERT's overlay of motion-type 1, 0x122216; the motion
/// sets' `alert`, h_ef7f32dc).
pub const OMT_ALERT: i64 = 1;
/// The line the alert motion's start asks (0x407c5, through the gate FUN_00140a60): `sound_alarm` (h_f0c2990c, the name
/// recovered by hashing): probability 25, replay delay 90 s, priority 5 in mutant_chatter (e23's Ugly), not in
/// terrorist_chatter (e16's militia say nothing).
const SOUND_ALARM: u32 = 0xF0C2_990C;

/// What is left of a timer (s) that counts as run out: the game's tick tests 0, the demo's this hair over it, as the
/// f32 sum of its fixed 1/15 s steps falls short of a whole second (15 steps leave 7e-8 of 1.0, 45 leave as much of
/// 3.0: one step late without it).
const TIMER_SLACK: f32 = 1e-4;

/// A timer of the goal holder (each {vtable, time left, flags, reload}; the tick 0x124a0, FUN_000124f0 to arm it):
/// its time left, running (flags bit 0) and run out (bit 1). The tick does nothing to one not running or run out;
/// else it takes the step's time off and, at 0 or under, sets both bits. GOAL_HIDE's retry timer (brain+0x194) and its
/// hidden time (holder+0x558) are two more of the kind (play_hide.rs, #453).
#[derive(Clone, Copy, Debug, Default)]
pub struct Timer {
    left: f32,
    running: bool,
    out: bool,
}

impl Timer {
    /// FUN_000124f0(timer, `t`): `t` s left, running, not run out.
    pub fn arm(&mut self, t: f32) {
        (self.left, self.running, self.out) = (t, true, false);
    }

    /// The tick (0x124a0) by `dt` s: run out at 0 or under (TIMER_SLACK, the demo's).
    pub fn tick(&mut self, dt: f32) {
        if self.running && !self.out && self.left > 0.0 {
            self.left -= dt;
            if self.left <= TIMER_SLACK {
                self.out = true;
            }
        }
    }

    /// The update's test of a timer (0x2bff7, 0x2c0ab, 0x2c1c9): running and run out.
    pub fn ran_out(&self) -> bool {
        self.running && self.out
    }

    /// The time left (s): the value the tick counts down (0x2b5c2 reads it for HIDE's retry test).
    pub fn left(&self) -> f32 {
        self.left
    }

    /// Whether the timer still counts: running (flags bit 0) with time left over 0, the test HIDE's start makes of its
    /// retry timer (0x2b5c2-0x2b5dc: bit 0 set and the left time over [0x3a4f88] = 0.0) and its update of the hidden
    /// time (0x2ba4f-0x2ba69). The demo's run-out (TIMER_SLACK) ends it a hair before the f32 sum reaches 0.
    pub fn live(&self) -> bool {
        self.running && !self.out
    }

    /// C stopped as its run-out is taken (0x2c1dd-0x2c1ee): no time left, not running, run out.
    pub fn stop(&mut self) {
        (self.left, self.running, self.out) = (0.0, false, true);
    }
}

/// GOAL_ALERT while it runs: its enemy (the goal record's contact, +0x58: the event's), its alert point (a node of the
/// level's graph), the event's priority, its state (holder+0x56c), timers A and C (B is the brain's, `State::b`), the
/// alert motion's flag (holder+0x5ac) and whether its CT_ALERT has been answered by the overlay (the command record's
/// +0x8b4), the view's yaw while it is still turning from the enemy to the run's way (state 1's first steps,
/// FUN_00019ed0; None once it is on the way), and its time since the start (the log's).
#[derive(Clone, Debug)]
struct Goal {
    enemy: Who,
    point: u32,
    priority: f32,
    state: u8,
    a: Timer,
    c: Timer,
    motion: bool,
    sent: bool,
    view: Option<f32>,
    time: f32,
}

/// A brain's GOAL_ALERT state (`Goals::alert`): EVT_FIRST_ENEMY_KNOWN queued (its enemy and its entry's priority; decay
/// 0, so it stays until a goal takes it), the goal, timer B, and the `alert` overlay on the character (pending in its
/// slot, char+0x218, or playing, char+0x214: the time into its clip).
#[derive(Clone, Debug, Default)]
pub struct State {
    event: Option<(Who, f32)>,
    goal: Option<Goal>,
    b: Timer,
    pending: bool,
    overlay: Option<f32>,
}

impl State {
    /// The goal's name and state for the watch and the log (BF_GOAL_WATCH, `Goals::now_name`).
    pub fn name(&self) -> Option<&'static str> {
        self.goal.as_ref().map(|g| match g.state {
            0 => "ALERT: aims",
            1 if g.motion => "ALERT: stands for its alert motion",
            1 => "ALERT: runs to its alert point",
            2 => "ALERT: arrives",
            _ => "ALERT: ends its alert motion",
        })
    }

    /// The time into the `alert` overlay's clip while it plays (play.rs's pose lays `Loaded::alert_clips` over the body).
    pub fn overlay(&self) -> Option<f32> {
        self.overlay
    }
}

/// What a frame of `run` asks of the brain (play_brain.rs `think`).
pub enum Out {
    /// no GOAL_ALERT runs: the brain's other goals go on
    Off,
    /// GOAL_ALERT holds the character this frame: where it faces (a position; None, the way it moves or faces), the
    /// target it fires at (state 0's attack check), whether the gun is up
    Busy { face: Option<Vec3>, fire: Option<Vec3>, aim: bool },
    /// GOAL_ALERT ended this frame: the attack goal is drawn afresh by the caller from the still-queued
    /// EVT_ENEMY_SEEN (FUN_000377b0 at 0x37e73), the frame going on to it
    Ended,
}

/// Whether BF_BRAIN_LOG or BF_ALARM_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok() || std::env::var("BF_ALARM_LOG").is_ok())
}

/// A point's name and place for the log.
fn point_name(g: &Graph, p: u32) -> String {
    let n = &g.nodes[p as usize];
    format!("h_{:08x} ({:.1}, {:.1})", n.name, n.at.x, n.at.z)
}

/// EVT_FIRST_ENEMY_KNOWN for `m`'s brain about `enemy`, at its personality entry's `priority` (play_brain.rs
/// `first_known`): queued until the goal machine takes it (decay 0: it stays).
pub fn post(m: &mut Player, enemy: Who, priority: f32) {
    m.goals.alert.event = Some((enemy, priority));
}

/// The priority with which GOAL_ALERT holds `u`'s brain: its event's while the goal runs or the event waits to be taken,
/// None else. What outranks the rest (play_alarm.rs `outrank`, the throw's take, the damage events' reactions:
/// play_enemies.rs `step`).
pub fn holds(u: &Player) -> Option<f32> {
    let st = &u.goals.alert;
    st.goal.as_ref().map(|g| g.priority).or(st.event.map(|e| e.1))
}

/// Whether GOAL_ALERT runs on `u`'s brain.
pub fn running(u: &Player) -> bool {
    u.goals.alert.goal.is_some()
}

/// The `alert` overlay's clip length for `m`'s held weapon's stance (`Loaded::alert_clips`, play.rs: its type's motion
/// set's overlay of motion-type 1, `Sc_w1_alert` for the Ugly, 3.50 s); None without one (the type's motion set has no
/// such overlay: type+0x1a8 bit 1 clear, FUN_001314c0 at 0x1315c1; or its model has no such clip).
fn overlay_len(m: &Player) -> Option<f32> {
    let l = m.loaded.as_ref()?;
    l.alert_clips[stance_of(l, m.weapon)].as_ref().map(|c| c.duration)
}

/// Whether another overlay plays on `m` (char+0x214 taken: a reload, a throw, an item's use, a weapon switch, a skill's
/// toggle, a weapon pickup's), which a pending overlay waits for (the character update, 0x11a473-0x11a55f).
fn other_overlay(m: &Player) -> bool {
    m.reloading.is_some() || m.throwing.is_some() || m.using.is_some() || m.switching.is_some() || m.skill.toggling.is_some() || m.gun_use.is_some()
}

/// The frame's top for `m`'s brain (play_brain.rs `think`, before its goals): timer B on the brain's timer list
/// (0x1b0d7, every AI update, whatever the goal), and the `alert` overlay as the character update plays it: a pending
/// one started when no other overlay plays, a playing one run on and ended with its clip.
pub fn tick(m: &mut Player, label: &str, dt: f32) {
    let len = overlay_len(m);
    let busy = other_overlay(m);
    let now = m.sim_time;
    let st = &mut m.goals.alert;
    st.b.tick(dt);
    if let Some(t) = st.overlay.as_mut() {
        *t += dt;
        if len.is_none_or(|l| *t >= l) {
            st.overlay = None;
            if log_on() {
                println!("t={now:.2} brain {label}: its alert overlay is over");
            }
        }
    }
    if st.pending && st.overlay.is_none() && !busy {
        st.pending = false;
        st.overlay = Some(0.0);
        if log_on() {
            println!("t={now:.2} brain {label}: its alert overlay starts ({:.2} s)", len.unwrap_or(0.0));
        }
    }
}

/// A scripted goal took the brain over (play_ai_triggers.rs `end_own`, which resets the route): ALERT's end is called. A
/// covering record leaves ALERT's record under it (FUN_00055c00 erases nothing under a scripted top) and the goal machine
/// starts it again at the pop; a pop to the bottom (FUN_00039f00) takes the record but not its event (decay 0), which
/// draws it again. Either way ALERT comes back from its start once the scripted goals are gone: the demo keeps the event
/// queued and draws it again (`run`). A queue the script empties takes the event with it (`clear`).
pub fn interrupted(m: &mut Player, label: &str) {
    let Some(goal) = m.goals.alert.goal.take() else { return };
    m.goals.alert.pending = false;
    m.goals.alert.event.get_or_insert((goal.enemy, goal.priority));
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ALERT ends: a scripted goal takes over; its event stays queued, to start it again after", m.sim_time);
    }
}

/// The brain's event queues emptied (FUN_00055b50, FUN_00015fe0: play_ai_triggers.rs `clear_events`): a queued
/// EVT_FIRST_ENEMY_KNOWN goes, and brain+0x3c4 bit 5 stays set.
pub fn clear(u: &mut Player) {
    u.goals.alert.event = None;
}

/// GOAL_ALERT ended and erased under a goal of a higher event that started over it (FUN_0003b750 calls its end, 0x28e70:
/// the route reset; FUN_00055c00 erases the record: USER9's INVESTIGATE_GUARD at 99, play_alarm.rs; the involuntary
/// EVT_USER2's stun or knock-down at 100): no resume; its event, decay 0 and not consumed, stays queued and draws it again
/// from its start once nothing outranks it. `g` the level's points, for the route.
pub fn erase(m: &mut Player, g: Option<&mut Graph>, label: &str, why: &str) {
    let Some(goal) = m.goals.alert.goal.take() else { return };
    if let Some(g) = g {
        routes::stop(m, g);
    }
    m.goals.alert.pending = false;
    m.goals.alert.event.get_or_insert((goal.enemy, goal.priority));
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ALERT erased ({why}): its event stays queued, to draw it again from its start", m.sim_time);
    }
}

/// One frame of GOAL_ALERT for `m`'s brain (see the module notes): the queued event taken when nothing holds the goal
/// machine (a dodge, a stun or a knock-down: class 0x30; the caller runs this after a grenade throw's goal and a
/// scripted goal, which hold it too, have returned), the goal started (`take`) or its update run. `personality` draws
/// it, `cover` is the cover goals' state (the attack goal's end lets its point go), `target` the brain's target
/// (FUN_00049ca0), `fire` the hips it may fire at this frame (its sense step and the muzzle line's gate, play_brain.rs
/// `fire_gate`), `everyone` the frame's characters, `label` the brain's log name.
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, cover: &mut cover::Cover, target: Option<Who>, fire: Option<Vec3>,
           everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
    // (a hit reaction playing while it runs was drawn by an event over 26, the involuntary EVT_USER2 at 100: the damage
    // events under 26 go meanwhile, play_enemies.rs `step`. Started over ALERT, it erases it; ALERT's event draws it again
    // from its start once the reaction is over)
    if m.goals.alert.goal.is_some() && enemies::reaction_playing(m) {
        erase(m, g.as_deref_mut(), label, "a hit reaction drawn over 26 plays");
        return Out::Off;
    }
    if m.goals.alert.goal.is_none() {
        let Some((enemy, priority)) = m.goals.alert.event else { return Out::Off };
        // (a hit's event still due is only queued: a damage event under 26 isn't the front and goes at the step's end,
        // play_enemies.rs `step`, so ALERT is taken over it; one over 26, the involuntary EVT_USER2 at 100 of a hit on a
        // brain that knew no enemy, is the front and is taken first: ALERT waits for its stun or knock-down. A reaction
        // playing, or a dodge, holds the goal machine: class 0x30)
        if restart::dodging(m) || enemies::reaction_playing(m) || enemies::pending_over(m, game, priority) {
            return Out::Off;
        }
        if !take(m, g.as_deref_mut(), game, personality, cover, enemy, priority, label) {
            return Out::Off;
        }
    }
    let Some(mut goal) = m.goals.alert.goal.take() else { return Out::Off };
    let view_rate = game.character_type(m.kind).map_or(std::f32::consts::PI, |t| t.turn_rate.to_radians() * VIEW_FACTOR);
    let out = update(m, g.as_deref_mut(), &mut goal, target, fire, everyone, view_rate, label, dt);
    if let Out::Ended = out {
        // (the goal's own event popped, FUN_000230d0 at 0x379ae; its end, 0x28e70: the route reset)
        m.goals.alert.event = None;
        m.goals.alert.pending = false;
        if let Some(g) = g {
            routes::stop(m, g);
        }
        goals::stand(m);
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_ALERT done ({:.2} s): EVT_FIRST_ENEMY_KNOWN popped; the attack goal is drawn afresh (FUN_000377b0 at 0x37e73)",
                     m.sim_time, goal.time);
        }
    } else {
        m.goals.alert.goal = Some(goal);
    }
    out
}

/// The goal machine takes EVT_FIRST_ENEMY_KNOWN about `enemy` (FUN_0003b580): the entry's draw (FUN_00054c40, a refused
/// goal struck out: FUN_00054bc0), GOAL_ALERT's start (`start`) and, once it starts, the end of what ran (`end_running`).
/// Every goal refused drops the event (the snapshot puts the old goal back): false then.
#[allow(clippy::too_many_arguments)]
fn take(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, cover: &mut cover::Cover, enemy: Who, priority: f32, label: &str) -> bool {
    let log = log_on();
    let now = m.sim_time;
    let Some(entry) = game.personality_entry(personality, EVT_FIRST_ENEMY_KNOWN) else {
        m.goals.alert.event = None;
        return false;
    };
    let mut refused: Vec<i64> = vec![];
    loop {
        let u = m.random(1_000_000) as f32 / 1_000_000.0;
        let Some(goal) = entry.draw(u, &refused) else {
            m.goals.alert.event = None;
            if log {
                println!("t={now:.2} brain {label}: EVT_FIRST_ENEMY_KNOWN draws no goal that starts: the event is dropped (brain+0x3c4 bit 5 stays set: it won't alert again)");
            }
            return false;
        };
        if goal != GOAL_ALERT {
            if log {
                println!("t={now:.2} brain {label}: EVT_FIRST_ENEMY_KNOWN draws goal {goal}: not run by the demo, struck out");
            }
            refused.push(goal);
            continue;
        }
        match start(m, g.as_deref_mut(), cover, enemy, priority, label) {
            Ok(()) => return true,
            Err(why) => {
                if log {
                    println!("t={now:.2} brain {label}: GOAL_ALERT refused ({why}): nothing posted");
                }
                refused.push(goal);
            }
        }
    }
}

/// The running goal's end as GOAL_ALERT is pushed over it (FUN_0003b750 at 0x3b7ad; GOAL_HIDE's start, play_hide.rs, takes
/// it over the same goals), and its record erased once ALERT has started (FUN_00055c00): the cover goals' end (DEBUG1's 0x36b50, ATTACK_COVER's 0x2f900: the point let go, the route
/// reset; the crouch it asked stays, the character's), the fallback's walk, a walk home and the base goal's walk given
/// up, the attack goal and its state erased, to be drawn afresh (`Goals::attack_erased`: the stuck handling's
/// ATTACK_GUARD and the goals pushed over it with it; the fight held for its end, `Goals::fight_held`); a REPOSITION or
/// PURSUE erased the same way, its event left queued to draw it again after (`Goals::set_aside`, #547's review). An
/// INVESTIGATE was erased by the calls' own queue (play_alarm.rs `run`, ALERT's 26 outranking it). `what` names the goal
/// for the log.
pub fn end_running(m: &mut Player, mut g: Option<&mut Graph>, cover: &mut cover::Cover, label: &str) -> &'static str {
    let what = if m.goals.toward {
        "PATH_TOWARD_HOME"
    } else if m.goals.fallback.walk.is_some() {
        "ATTACK_FALLBACK"
    } else if m.goals.attack.is_some() {
        "the attack goal"
    } else if m.goals.pursuing() {
        "its REPOSITION or PURSUE"
    } else {
        "its base goal"
    };
    let crouch = m.crouch_wanted;
    cover::end(cover, m, g.as_deref_mut());
    fallback::interrupted(m, g.as_deref_mut(), label, "GOAL_ALERT");
    m.goals.took_over();
    m.goals.calm_over();
    // (the attack goal erased with its state, to be drawn afresh after ALERT; the fight held for its end, `fight_ended`,
    // whether an attack goal ran or ALERT is the fight's first goal)
    m.goals.attack_erased();
    m.router.stop = None;
    if let Some(g) = g {
        routes::stop(m, g);
    }
    m.crouch_wanted = crouch;
    what
}

/// GOAL_ALERT's start (0x2bc90) against `enemy`: timers A, B and C armed and the motion's flag cleared; the alert point,
/// the first kind-9 point a flood from the own world point meets, valid and within POINT_REACH of the hips (3D); a route
/// to it; then the running goal ended (`end_running`), the route started, B armed again and EVT_ALARM_LONG_RANGE posted at
/// 40 m with the enemy as its contact (0x2bea6). Why not, when it refuses: no point (0x2bde6), no route (0x2be5c).
fn start(m: &mut Player, g: Option<&mut Graph>, cover: &mut cover::Cover, enemy: Who, priority: f32, label: &str) -> Result<(), String> {
    let Some(g) = g else { return Err("this map has no world points".into()) };
    let Some(own) = m.router.own.point else { return Err("it has no own world point to flood from".into()) };
    let hips = missile::root_point(m);
    let point = alert_point(m, g)?;
    // (the route's test first: the demo ends the running goal only for a start that goes on)
    if let Err(e) = g.plan(m.position, Some(own), Dest::Point(point), None, &ray) {
        return Err(format!("no route to the alert point {} ({e:?}: FUN_000416a0, 0x2be5c)", point_name(g, point)));
    }
    let what = end_running(m, Some(&mut *g), cover, label);
    if let Err(e) = routes::plan(m, g, Dest::Point(point), "GOAL_ALERT") {
        return Err(format!("no route to the alert point {} ({e:?})", point_name(g, point)));
    }
    let (mut a, mut c) = (Timer::default(), Timer::default());
    a.arm(AIM_TIME);
    c.arm(WALK_TIME);
    m.goals.alert.b.arm(CLOSE_EVERY);
    let steps = m.router.walker.as_ref().map_or(0, |w| w.entries.len());
    if log_on() {
        let n = &g.nodes[point as usize];
        println!("t={:.2} brain {label}: GOAL_ALERT starts (EVT_FIRST_ENEMY_KNOWN about {enemy:?}, priority {priority}) over {what}, whose end is called: \
                  the alert point {} {:.1} m off (3D), a route of {steps} entries", m.sim_time, point_name(g, point), n.at.distance(hips));
    }
    m.goals.alert.goal = Some(Goal { enemy, point, priority, state: 0, a, c, motion: false, sent: false, view: None, time: 0.0 });
    alarm::long(m, alarm::Subject::Contact(enemy), "GOAL_ALERT's start", label);
    Ok(())
}

/// The alert point GOAL_ALERT's start takes when its record gives none (0x2bd8f-0x2bde6): the first kind-9 point a flood from
/// the own world point meets (FUN_000594a0 with the kind filter 0x3a400c over FUN_00020100(0, 80.0, FLT_MAX)), valid and within
/// POINT_REACH of the hips (3D). Why not, when there is none (0x2bde6).
fn alert_point(m: &Player, g: &Graph) -> Result<u32, String> {
    let Some(own) = m.router.own.point else { return Err("it has no own world point to flood from".into()) };
    let hips = missile::root_point(m);
    g.flood(own, POINT_REACH, |p| {
        let n = &g.nodes[p as usize];
        n.kind == nav::kind::ALERT && n.state & nav::VALID != 0 && n.at.distance_squared(hips) <= POINT_REACH * POINT_REACH
    }).and_then(|path| path.last().copied())
        .ok_or_else(|| format!("no alert point within {POINT_REACH} m (FUN_000594a0 from {}: 0x2bde6)", point_name(g, own)))
}

/// GOAL_ALERT's start (0x2bc90) for a record of a level's ai-trigger with no object (#655; e16's six are the campaign's only
/// scripted ALERTs, none with an object: todo/234-npc-squads/655-code-answers.md §3): its point the record's world point
/// `point` (+0x14, a node of `g`), or with none the alert point search of the brain's own (`alert_point`, refused with none,
/// 0x2bde6); a route to it, started (FUN_000416a0 at 0x2be55, FUN_00025730 at 0x2be6f; none refuses, 0x2be5c); timer B armed
/// (the brain's, `State::b`); and EVT_ALARM_LONG_RANGE posted at 40 m whatever else, its subject the record's object
/// (FUN_00012320 at 0x2bea6): none, so `Subject::None`, which a friend's GOAL_INVESTIGATE refuses for want of a point (what the
/// game's listeners draw from it wasn't traced: a guess, 655-code-answers §3). The goal
/// that ran isn't ended here (the push covered it: play_ai_triggers.rs `end_own`), and its goal state isn't kept: with no
/// record object its update ends it at once (`scripted_update`), before it reads timers A and C or the motion's flag. The
/// point taken, or why it refuses.
pub fn scripted_start(m: &mut Player, g: &mut Graph, point: Option<u32>, label: &str) -> Result<u32, String> {
    let point = match point {
        Some(p) => p,
        None => alert_point(m, g)?,
    };
    if let Err(e) = routes::plan(m, g, Dest::Point(point), "GOAL_ALERT (scripted)") {
        return Err(format!("no route to {} ({e:?}: FUN_000416a0, 0x2be5c)", point_name(g, point)));
    }
    m.goals.alert.b.arm(CLOSE_EVERY);
    if log_on() {
        let n = &g.nodes[point as usize];
        println!("t={:.2} brain {label}: GOAL_ALERT (scripted) starts: the point {} {:.1} m off (3D), a route of {} entries", m.sim_time, point_name(g, point),
                 n.at.distance(missile::root_point(m)), m.router.walker.as_ref().map_or(0, |w| w.entries.len()));
    }
    alarm::long(m, alarm::Subject::None, "a scripted GOAL_ALERT's start (0x2bea6)", label);
    Ok(point)
}

/// GOAL_ALERT's update (FUN_0002bf60) for a scripted record with no object: the contact entry of the record's object is asked
/// (FUN_000388b0 gives none for a null key, 0x388b6-0x3892f), so it returns 2 before any state work (0x2bfdd-0x2bfed): the
/// record is done at its first update, the brain's next AI step after the push, and its end resets the route (0x28e70: the
/// caller's pop). It never fires, looks or moves. Logged.
pub fn scripted_update(m: &Player, label: &str) -> goals::Status {
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ALERT (scripted): its record has no object, so no contact entry (FUN_000388b0): done at its first update \
                  (0x2bfdd-0x2bfed)", m.sim_time);
    }
    goals::Status::Done
}

/// The world's ray as the route code asks it (FUN_0004ce30).
fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// Whether `m`'s body is idle for state 2 (FUN_00126ba0: the current MOTION is MT_IDLE, MT_NONE or MT_STOP): no drive
/// walking it and no motion of its own playing but an idle one.
fn body_idle(m: &Player) -> bool {
    m.enemy.drive.is_none() && m.enemy.motion.is_none_or(|p| p.mt == enemies::MT_IDLE)
}

/// GOAL_ALERT's update (FUN_0002bf60) for `goal` (see the module notes): `Out::Busy` with the frame's face, fire and gun,
/// or `Out::Ended` when it is done. `view_rate`: how fast its view turns (rad/s, VIEW_FACTOR x the type's turn-rate).
#[allow(clippy::too_many_arguments)]
fn update(m: &mut Player, g: Option<&mut Graph>, goal: &mut Goal, target: Option<Who>, fire: Option<Vec3>, everyone: &[follow::Lead], view_rate: f32,
          label: &str, dt: f32) -> Out {
    let log = log_on();
    goal.time += dt;
    // (the events under 26 it outranks go meanwhile: EVT_SHOT_AT's one-shot, FUN_0001b4b0's second pass)
    restart::outranked(m);
    // no target, or no contact entry for its enemy: done at once (0x2bfe5, 0x2bfed)
    let Some(target) = target.filter(|_| m.sensor.knows(goal.enemy)) else {
        if log {
            println!("t={:.2} brain {label}: GOAL_ALERT: {} (0x2bfe5): done", m.sim_time, if m.sensor.knows(goal.enemy) { "no target" } else { "its enemy is no contact now" });
        }
        return Out::Ended;
    };
    // timer B: EVT_ALARM_CLOSE_RANGE at 15 m every 3.0 s, in every state (0x2bff7-0x2c06a)
    if m.goals.alert.b.ran_out() {
        m.goals.alert.b.arm(CLOSE_EVERY);
        alarm::call(m, goal.enemy, "GOAL_ALERT's timer B", label);
    }
    let foe = everyone.iter().find(|l| l.who == target).map(|l| l.hips);
    let mut out = Out::Busy { face: None, fire: None, aim: false };
    match goal.state {
        0 => {
            goal.a.tick(dt);
            if goal.a.ran_out() {
                goal.state = 1;
                // (the view as the look left it: it turns to the run's way from here)
                goal.view.get_or_insert(m.yaw);
                if log {
                    println!("t={:.2} brain {label}: GOAL_ALERT: timer A out ({:.2} s): state 1, the gun down, it runs to the alert point", m.sim_time, goal.time);
                }
                goals::stand_unasked(m);
            } else {
                // (no move asked, 0x2c08c-0x2c175: it stands, the pace record's mode asked left as it was. The look
                // override, brain+0x488, the unit vector to the target, which the steering turns the view to at
                // `view_rate`, FUN_00019ed0, from where the body faced; the attack check at 25 degrees of the view,
                // reason 11: no round until the view has come within them)
                goals::stand_unasked(m);
                let v = goal.view.get_or_insert(m.yaw);
                if let Some(h) = foe {
                    let to = h - m.position;
                    let d = wrap_angle(avoid::yaw_of(Vec2::new(to.x, to.z)) - *v);
                    if d.abs() > VIEW_LEAST {
                        *v = wrap_angle(*v + d.clamp(-view_rate * dt, view_rate * dt));
                    }
                }
                let look = Vec3::new(-v.sin(), 0.0, -v.cos());
                let shot = fire.filter(|t| vary::within(look, m.position, *t, AIM_ANGLE));
                out = Out::Busy { face: Some(m.position + look * 10.0), fire: shot, aim: true };
            }
        }
        1 => {
            // (the gun down, char+0x7dc = 0 at 0x2c18f; the look let go)
            m.fire_state.lower();
            m.crouch_wanted = false;
            goal.c.tick(dt);
            if goal.c.ran_out() {
                goal.c.stop();
                motion_start(m, goal, label);
            }
            out = walk(m, g, goal, view_rate, label, dt);
        }
        2 => {
            if body_idle(m) {
                // (the entry's last-seen position, +0x3c: a bare position, FUN_00023a80 at 0x2c2f2)
                let at = m.sensor.last_seen(goal.enemy).unwrap_or(Vec3::ZERO);
                alarm::long(m, alarm::Subject::Position(at), "GOAL_ALERT's state 2", label);
                goal.state = 3;
                if log {
                    println!("t={:.2} brain {label}: GOAL_ALERT: the body is idle: state 3", m.sim_time);
                }
            }
            // (GOAL_IDLE's update: a stand asked, FUN_000279d0 at 0x27a6e)
            goals::stand(m);
        }
        _ => {
            if !goal.motion {
                return Out::Ended;
            }
            goals::stand(m);
        }
    }
    // the tail, every state (0x2c36d-0x2c3c3): the alert motion's update while its flag is set
    if goal.motion {
        motion_update(m, goal, label);
    }
    out
}

/// State 1's walk (0x2c211-0x2c2d9): with route entries, the walk at ARRIVE and the run (`goals::go`, held to the pace
/// level, slowed near the end); its end, GOAL_IDLE's start and state 2. While the view is still turning from the enemy
/// to the run's way (`Goal::view`, at `view_rate`), the motion is picked against it (`goals::go_facing`: FUN_001195c0's
/// back and side steps, take01's BACKSTEP and MOVE_RIGHT_BACK_SLOW before its RUN). A route another goal dropped meanwhile
/// is planned again to the point, the point within ARRIVE being the end (the demo's: the game's state 1 stands with an
/// empty route).
fn walk(m: &mut Player, g: Option<&mut Graph>, goal: &mut Goal, view_rate: f32, label: &str, dt: f32) -> Out {
    let busy = Out::Busy { face: None, fire: None, aim: false };
    let Some(g) = g else {
        goal.state = 2;
        return busy;
    };
    let at = g.nodes[goal.point as usize].at;
    if !m.router.walking() {
        let off = m.position.xz().distance(at.xz());
        if off <= ARRIVE || routes::plan(m, g, Dest::Point(goal.point), "GOAL_ALERT (again)").is_err() {
            arrived(m, goal, off, label);
            goals::stand(m);
            return busy;
        }
    }
    let s = routes::step(m, g, ARRIVE, ARRIVE);
    if !s.walking {
        arrived(m, goal, m.position.xz().distance(at.xz()), label);
    }
    // (the view following the move again, FUN_00019ed0: turned at most `view_rate`, done within VIEW_LEAST)
    let way = s.target - m.position;
    let move_yaw = avoid::yaw_of(Vec2::new(way.x, way.z));
    goal.view = goal.view.and_then(|v| {
        let d = wrap_angle(move_yaw - v);
        (d.abs() > VIEW_LEAST).then(|| wrap_angle(v + d.clamp(-view_rate * dt, view_rate * dt)))
    });
    // (one last move at mode 3 in that update, 0x2c2c9)
    match goal.view {
        Some(v) => goals::go_facing(m, Some(g), s.target, Move::held(RUN), Some(m.position + Vec3::new(-v.sin(), 0.0, -v.cos()) * 10.0), false, dt),
        None => goals::go(m, Some(g), s.target, Move::held(RUN), false, dt),
    }
    busy
}

/// The walk's end (FUN_00026d80 answers 0): the goal record's +0x88 bit 1, GOAL_IDLE's start, state 2 (0x2c27d-0x2c2a2).
fn arrived(m: &Player, goal: &mut Goal, off: f32, label: &str) {
    goal.state = 2;
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ALERT: the walk's end, {off:.2} m across from the alert point ({:.2} s): state 2", m.sim_time, goal.time);
    }
}

/// The alert motion's start (GOAL_ALERT_MOTION, holder vtable +0x3b8 = 0x40770): for a type with the `alert` overlay
/// (`overlay_len`), the command record {CT_ALERT, selector 4, not sent} and the line `sound_alarm` asked, the flag set; any
/// other type, nothing (it never stands, and C is never armed again).
fn motion_start(m: &mut Player, goal: &mut Goal, label: &str) {
    let Some(len) = overlay_len(m) else {
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_ALERT: timer C out: its type has no alert overlay, no stand (0x40770 answers 0)", m.sim_time);
        }
        return;
    };
    goal.motion = true;
    goal.sent = false;
    chatter::say_ai(m, SOUND_ALARM);
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ALERT: timer C out ({:.2} s in): the alert motion (CT_ALERT, its alert overlay {len:.2} s), the line sound_alarm asked; it stands",
                 m.sim_time, goal.time);
    }
}

/// The alert motion's update (0x407e0) at the tail of every update while its flag is set: a stand asked last (FUN_0004d970
/// mode 1: the pace record's mode asked 1, which the ramp steps the level down to a notch at a time), then the command
/// step (0x3f140): CT_ALERT asked (the overlay to the pending slot when it's empty) until the overlay is current, then
/// done once it no longer is: C armed again at WALK_TIME, the flag cleared (0x2c3a6-0x2c3c3).
fn motion_update(m: &mut Player, goal: &mut Goal, label: &str) {
    m.router.asked = 1;
    let st = &mut m.goals.alert;
    let current = st.overlay.is_some();
    if !goal.sent {
        if current {
            goal.sent = true;
        } else {
            st.pending = true;
        }
        return;
    }
    if !current {
        goal.motion = false;
        goal.c.arm(WALK_TIME);
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_ALERT: the alert motion is done: timer C at {WALK_TIME} s, it walks on", m.sim_time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The goal's timers at the demo's fixed 1/15 s step: A's 1.0 s, B's 3.0 s and C's 2.0 s run out on their 15th,
    /// 45th and 30th tick (TIMER_SLACK: the f32 sum of 15 steps falls a hair short of 1.0); a stopped one doesn't tick.
    #[test]
    fn the_timers_run_out_on_their_step() {
        let dt = 1.0 / 15.0;
        for (t, n) in [(AIM_TIME, 15), (CLOSE_EVERY, 45), (WALK_TIME, 30)] {
            let mut x = Timer::default();
            x.arm(t);
            let ticks = (1..100).find(|_| {
                x.tick(dt);
                x.ran_out()
            });
            assert_eq!(ticks, Some(n), "{t} s");
        }
        let mut c = Timer::default();
        c.arm(WALK_TIME);
        c.stop();
        c.tick(10.0);
        assert!(!c.running && !c.ran_out(), "stopped: not running, not taken as run out");
    }
}
