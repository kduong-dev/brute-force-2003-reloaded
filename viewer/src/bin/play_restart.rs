//! The goals the demo runs over a character's attack goal, and the attack goal's start again when
//! they're over (#385's second round, #405; viewer/docs/brain/restarts.md;
//! todo/26-enemy-behaviour/answers-385.md §2 and §4). A goal run over the attack goal ends it, and the
//! goal machine starts it again when that goal is over: ATTACK_VARY's start drops the behaviours it held
//! and keeps the fire and pause timers, whose pause the AI update counts down into the fire timer
//! (FUN_000126f0, play_vary.rs `Vary::ai_step`; #385's third round), so it fires again within 2 s
//! (todo/385-vary-stand take02):
//!
//!  - **A goal pushed over the attack goal.** An event ranking above the attack goal's own
//!    EVT_ENEMY_SEEN (18) is taken (FUN_0003abe0's queue loop at 0x3b294-0x3b446: no comparison with
//!    the running goal, the heap's front is its highest event) and its goal drawn (FUN_0003b580).
//!    FUN_0003b750 first calls the running goal's end (0x3b7ad: ATTACK_VARY's FUN_0002e7b0, the route
//!    reset; DEBUG1's 0x36b50, the cover point let go too), then pushes the drawn goal and calls its
//!    start. When that goal is over, FUN_000377b0 starts the goal now on top again (0x37d85): every
//!    record's +0x88 bits 17-19 are set at its creation (FUN_000556e0), so the attack goal's start
//!    runs (DEBUG1's cover test first; ATTACK_VARY's drops its behaviours and keeps the fire and pause
//!    timers, FUN_0002c9d0).
//!  - **The goals pushed here:** EVT_SHOT_AT's (24, at 20.15: a shot passing close, play.rs, with an
//!    enemy known, play_brain.rs `attacked`; `default`'s GOAL_DODGE 1 : NOOP 9, NOOP consuming the
//!    event and pushing nothing, FUN_0003aa10) and the hit reactions (EVT_DAMAGE_HEAVY's GOAL_STUN /
//!    GOAL_KNOCKDOWN at 21, drawn and played by play_enemies.rs). ATTACK_FALLBACK (play_fallback.rs)
//!    and PATH_TOWARD_HOME (play_brain.rs `think`) end the attack goal and start it again by
//!    themselves.
//!  - **When EVT_SHOT_AT isn't taken:** while the cover goal holds (its hook keeps it, FUN_000313e0:
//!    the caller's `takes`), while a goal of a higher event runs (the fallback's TGT_TOO_CLOSE 20.17,
//!    PATH_TOWARD_HOME's PAST_HOME_AREA 20.19, a reaction's 21: those run before this in the frame), or
//!    while the dodge it pushed runs (the same event: only its copy is refreshed, FUN_00022e90). Its
//!    decay 86.86 marks a one-shot: the priority stays, and an event that isn't the queue's front at
//!    the AI step's end goes (FUN_0001b4b0's second pass; #388, #389).
//!  - GOAL_DODGE_RND (61, h_0bb586cf's SHOT_AT), whose start 0x406f0 isn't read, and any other goal an
//!    entry lists are taken as refused: struck out and the draw made again (FUN_00054bc0), which comes
//!    to the entry's NOOP.
//!
//! Test hooks: BF_BRAIN_LOG=1 prints each EVT_SHOT_AT draw, each goal pushed over the attack goal and
//! each start again (the test map's NPCs set to fight too).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::personality::{EVT_SHOT_AT, GOAL_NOOP, QG_CAUTIOUS};

use super::*;

/// GOAL_DODGE (59, the GOAL_ name table 0x3bcbb4): `default`'s EVT_SHOT_AT goal, started by GOAL_DODGE's
/// start 0x40420 (play_vary.rs `dodge_start`), its update the motion wait 0x37790.
const GOAL_DODGE: i64 = 59;
/// EVT_ENEMY_SEEN's priority in `default` (18, decay 0): the attack goal's own event, at the heap's
/// front while the attack goal runs, which an event must rank above to be taken (answers-385 §2.1).
const ATTACK_PRIORITY: f32 = 18.0;

/// The goal machine's state for the goals pushed over the attack goal (`Goals::pushed`).
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// EVT_SHOT_AT was posted since the fight's last frame (a near miss with an enemy known)
    posted: bool,
    /// the goal pushed over the attack goal, while it runs
    over: Option<Over>,
}

/// A goal pushed over the attack goal (see the module notes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Over {
    /// EVT_SHOT_AT's GOAL_DODGE: the dodge motion it sent (CT_DODGE_*: its MT)
    Dodge(i64),
    /// a hit reaction (GOAL_STUN or GOAL_KNOCKDOWN) playing its clip
    Reaction,
}

/// What a fight frame comes to under `run`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// nothing runs over the attack goal: the attack goal runs
    Off,
    /// a goal runs over the attack goal, which stands aside: its end is called this frame when
    /// `pushed`; the character stands without an attack check (no fire), playing `dodge` when there's
    /// one to send this frame
    Runs { pushed: bool, dodge: Option<i64> },
    /// the goal over it is over: the attack goal's start again (the caller's), then it runs this frame
    Popped,
}

/// Whether BF_BRAIN_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// A shot passed close to `m` and it knows an enemy (EVT_SHOT_AT; play_brain.rs `attacked`, when the
/// cover goal's hook doesn't keep it): the fight's next frame takes it (`run`).
pub fn shot_at(m: &mut Player) {
    m.goals.pushed.posted = true;
}

/// GOAL_ALERT holds `m`'s brain (26, #389, play_alert.rs): EVT_SHOT_AT posted meanwhile (20.15, the one-shot decay
/// 86.86) isn't the queue's front at the step's end and goes (FUN_0001b4b0's second pass): no dodge comes of it.
pub fn outranked(m: &mut Player) {
    m.goals.pushed.posted = false;
}

impl State {
    /// The goal running over the attack goal, if any (`Goals::now`, the watch).
    pub fn over(&self) -> Option<Over> {
        self.over
    }

    /// Whether EVT_SHOT_AT waits for the step that takes it (the tests').
    #[cfg(test)]
    pub fn posted(&self) -> bool {
        self.posted
    }
}

/// Whether EVT_SHOT_AT's GOAL_DODGE runs over `m`'s attack goal now: its motion plays, or its drive
/// waits to start it. The dodges (59-61) are of the goal class 0x30 (FUN_000560c0, with STUN,
/// KNOCKDOWN and DIVE), over which FUN_0003abe0's queue loop takes no event (0x3b3bc-0x3b3e1): the
/// events queued meanwhile wait for its end, as they wait out a hit reaction (`enemies::reacting`):
/// the grenade throw's (play_throw.rs `take`), EVT_TGT_TOO_CLOSE (play_fallback.rs `run`) and
/// EVT_PAST_HOME_AREA (play_brain.rs `think`).
pub fn dodging(m: &Player) -> bool {
    match m.goals.pushed.over {
        Some(Over::Dodge(mt)) => m.enemy.motion.is_some_and(|p| p.mt == mt) || m.enemy.drive.is_some_and(|d| d.mt == mt),
        _ => false,
    }
}

/// One fight frame of the goals over `m`'s attack goal (see the module notes), before the attack goal
/// runs: a reaction that started, or EVT_SHOT_AT drawn from personality `personality`'s entry when
/// `takes` (the cover goal's hook doesn't keep it), pushes its goal; one running goes on; one over
/// pops. `under` names the goal they go over in the log ("its attack goal"; a brain's GOAL_ATTACK_GUARD
/// on a turret runs them too, play_brain.rs, #540), `label` the character.
pub fn run(m: &mut Player, game: &Game, personality: u32, takes: bool, under: &str, label: &str) -> Out {
    let posted = std::mem::take(&mut m.goals.pushed.posted);
    let log = log_on();
    if let Some(out) = running(m, under, label) {
        return out;
    }
    if enemies::reaction_playing(m) {
        m.goals.pushed.over = Some(Over::Reaction);
        if log {
            println!("t={:.2} brain {label}: a hit reaction runs over {under}: its end (FUN_0003b750 at 0x3b7ad)", m.sim_time);
        }
        return Out::Runs { pushed: true, dodge: None };
    }
    if !posted || !takes {
        return Out::Off;
    }
    match shot_at_draw(m, game, personality, under, label) {
        Some(mt) => {
            m.goals.pushed.over = Some(Over::Dodge(mt));
            Out::Runs { pushed: true, dodge: Some(mt) }
        }
        None => Out::Off,
    }
}

/// The goal pushed over `m`'s attack goal (`under`, for the log), when one is: still running (`Out::Runs`)
/// or over (`Out::Popped`). None when nothing is over the attack goal.
fn running(m: &mut Player, under: &str, label: &str) -> Option<Out> {
    match m.goals.pushed.over? {
        Over::Reaction => {
            if enemies::reaction_playing(m) {
                return Some(Out::Runs { pushed: false, dodge: None });
            }
            Some(popped(m, "the hit reaction", under, label))
        }
        Over::Dodge(mt) => {
            // (GOAL_DODGE's update, the motion wait 0x37790: on while its motion plays, or its drive
            // waits to start it; a hit reaction cuts it short and runs over it in turn)
            if m.enemy.motion.is_some_and(|p| p.mt == mt) || m.enemy.drive.is_some_and(|d| d.mt == mt) {
                return Some(Out::Runs { pushed: false, dodge: None });
            }
            if enemies::reaction_playing(m) {
                m.goals.pushed.over = Some(Over::Reaction);
                return Some(Out::Runs { pushed: false, dodge: None });
            }
            Some(popped(m, "GOAL_DODGE", under, label))
        }
    }
}

/// The goal over `m`'s attack goal (`what`, and `under` the goal it was over, for the log) is over: the
/// attack goal starts again (FUN_000377b0 at 0x37d85, the record's +0x88 bits 17-19 set from its
/// creation, FUN_000556e0).
fn popped(m: &mut Player, what: &str, under: &str, label: &str) -> Out {
    m.goals.pushed.over = None;
    if log_on() {
        println!("t={:.2} brain {label}: {what} over: {under} starts again (FUN_000377b0 at 0x37d85)", m.sim_time);
    }
    Out::Popped
}

/// EVT_SHOT_AT taken (FUN_0003b580): personality `personality`'s entry drawn (FUN_00054c40), a goal
/// whose start refuses struck out and the draw made again (FUN_00054bc0). GOAL_DODGE's start
/// (play_vary.rs `dodge_start`: the type's MT_DODGE_LEFT / _RIGHT, the DODGE cooldown, a coin for the
/// side, the 5 m feelers) sends the dodge: its motion; NOOP consumes the event (FUN_0003aa10); every
/// goal refused drops it (FUN_00016150). The dodge's motion, None when none started. `under` names the
/// goal it goes over in the log.
fn shot_at_draw(m: &mut Player, game: &Game, personality: u32, under: &str, label: &str) -> Option<i64> {
    let log = log_on();
    let entry = game.personality_entry(personality, EVT_SHOT_AT).filter(|e| e.priority > ATTACK_PRIORITY)?;
    // (its quick goal QG_RESET_CAUTIOUS_IDLE_TIMER as the event is taken: `default`'s carries it, #389)
    if entry.has_quick(QG_CAUTIOUS) {
        m.sensor.cautious_start();
    }
    let t = game.character_type(m.kind);
    let has = |mt: i64| enemies::has_motion(game, t, mt);
    let dodges = has(cover::MT_DODGE_LEFT) || has(cover::MT_DODGE_RIGHT);
    let mut out: Vec<i64> = vec![];
    let mut why: Vec<String> = vec![];
    loop {
        let u = m.unit();
        let Some(goal) = entry.draw(u, &out) else { break };
        match goal {
            GOAL_NOOP => {
                if log {
                    println!("t={:.2} brain {label}: EVT_SHOT_AT (h_{personality:08x}'s {:?}): NOOP{}", m.sim_time, entry.goals,
                             if why.is_empty() { String::new() } else { format!(" ({})", why.join("; ")) });
                }
                return None;
            }
            GOAL_DODGE => match vary::dodge_start(m, dodges, false, false) {
                Ok((mt, _)) => {
                    vary::dodge_sent(m);
                    // (FUN_0003f0e0(0): stood up)
                    m.goals.vary.crouch = false;
                    if log {
                        println!("t={:.2} brain {label}: EVT_SHOT_AT (h_{personality:08x}'s {:?}): GOAL_DODGE ({}) over {under}: its end (FUN_0003b750 at 0x3b7ad)",
                                 m.sim_time, entry.goals, enemies::mt_name(mt));
                    }
                    return Some(mt);
                }
                Err(e) => why.push(format!("GOAL_DODGE refused: {e}")),
            },
            // (GOAL_DODGE_RND, 61, whose start 0x406f0 isn't read, and the rest: not modelled)
            g => why.push(format!("goal {g} not modelled")),
        }
        out.push(goal);
        if out.len() >= entry.goals.len() {
            break;
        }
    }
    if log {
        println!("t={:.2} brain {label}: EVT_SHOT_AT (h_{personality:08x}'s {:?}): dropped ({})", m.sim_time, entry.goals, why.join("; "));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shot passing close is taken once, on the fight's next frame, and only when the cover goal's
    /// hook doesn't keep it.
    #[test]
    fn the_shot_at_waits_for_the_fight_frame() {
        let mut m = Player::new(0);
        shot_at(&mut m);
        assert!(m.goals.pushed.posted);
        // (taken: the flag goes whatever the draw comes to)
        let posted = std::mem::take(&mut m.goals.pushed.posted);
        assert!(posted && !m.goals.pushed.posted);
        // (the fight's end drops what waits)
        shot_at(&mut m);
        m.goals.fight_over();
        assert!(!m.goals.pushed.posted && m.goals.pushed.over().is_none());
    }

    /// A reaction pushed over the attack goal pops once its clip no longer plays, so the attack goal
    /// starts again; with nothing over it, nothing runs.
    #[test]
    fn a_reaction_pops_into_a_restart() {
        let mut m = Player::new(0);
        assert_eq!(running(&mut m, "its attack goal", "test"), None);
        m.goals.pushed.over = Some(Over::Reaction);
        // (no clip playing: the reaction is over)
        assert_eq!(running(&mut m, "its attack goal", "test"), Some(Out::Popped));
        assert_eq!(m.goals.pushed.over(), None);
        assert_eq!(running(&mut m, "its attack goal", "test"), None);
    }

    /// While EVT_SHOT_AT's GOAL_DODGE runs (its drive waiting or its motion playing) no event is taken
    /// (the class 0x30, FUN_000560c0): `dodging` says so; a hit reaction over the attack goal is
    /// `enemies::reacting`'s, and nothing over it is neither.
    #[test]
    fn no_event_is_taken_over_the_dodge() {
        let mut m = Player::new(0);
        assert!(!dodging(&m), "nothing over the attack goal");
        m.goals.pushed.over = Some(Over::Dodge(cover::MT_DODGE_RIGHT));
        enemies::drive(&mut m, cover::MT_DODGE_RIGHT, None, true);
        assert!(dodging(&m), "the dodge's drive waits to start it");
        enemies::drive(&mut m, enemies::MT_WALK, None, true);
        assert!(!dodging(&m), "its motion over: the events are taken again");
        m.goals.pushed.over = Some(Over::Reaction);
        assert!(!dodging(&m));
    }

    /// The dodge pushed over the attack goal runs while its drive waits or its motion plays, and its
    /// end starts the attack goal again.
    #[test]
    fn the_dodge_runs_until_its_motion_ends() {
        let mut m = Player::new(0);
        m.goals.pushed.over = Some(Over::Dodge(cover::MT_DODGE_LEFT));
        enemies::drive(&mut m, cover::MT_DODGE_LEFT, None, true);
        assert_eq!(running(&mut m, "its attack goal", "test"), Some(Out::Runs { pushed: false, dodge: None }));
        // (another drive, a walk's, isn't the dodge's)
        enemies::drive(&mut m, enemies::MT_WALK, None, true);
        assert_eq!(running(&mut m, "its attack goal", "test"), Some(Out::Popped));
        assert_eq!(m.goals.pushed.over(), None);
    }
}
