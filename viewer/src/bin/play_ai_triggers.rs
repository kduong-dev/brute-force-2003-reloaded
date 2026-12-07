//! The ai-trigger's goal lists, run on a level character's brain (#428; viewer/docs/brain/scripted-goals.md,
//! viewer/docs/triggers/ai-triggers.md): a level's ai-trigger (h_e035e1e6, bf/triggers.rs `AiTrigger`) gives
//! the characters it names goals of the level designer's choosing, over whatever their brains are doing. Every
//! function cited is in viewer/docs/code-map/levels-and-triggers.md ("the ai-trigger") and ai.md; the reading
//! is todo/132-mutants/answers-374.md §1.3-§1.4, checked against the asm here, and take04 of todo/132-mutants.
//!
//!  - **The fire** (the handler 0x204a30 calls FUN_00203830 on OPERATE; `push`): for each of the trigger's
//!    objects (a spawn-trigger stands for its copy, 0x203897-0x2038a8) that has a brain: `locomotion`
//!    (h_f27d26c9) to brain+0x460 when not 0, brain+0x3c4 bit 1 from h_0886701d (0x20394f-0x20396c), the
//!    character's team from `alignment` when it differs (0x203972-0x2039a1, FUN_0004e030 dropping its
//!    contacts), with a `personality` the goal stack popped to its bottom and emptied and both event queues
//!    emptied (FUN_00039f00, FUN_00055b50, FUN_00015fe0 at 0x2039a6-0x2039c2), a squad type's command mode
//!    from `player-command` (FUN_00018040 at 0x203a3a), h_ed64ffe3's FUN_00039980 (the stack popped down to a record its exit
//!    event unlocked, which stays, locked again, or to the bottom: `pop_unlocked`) and then h_e4d873b1's
//!    FUN_00039f00 (down to the bottom, whatever is unlocked: 0x203b21-0x203b34); then each record of the list whose Type isn't 0, **from the last to
//!    the first**, becomes a goal record (0x203b9c-0x203ce4: the id at +0x5c, the record's object at +0x58,
//!    its world point at +0x14, the timeout at +0x8c, the exit event and its filter at +0x98 / +0x9c, +0x88
//!    bits 1, 2, 9, the record's place in the list + 1 in bits 3-7 and **bit 13 set**) pushed onto the
//!    brain's goal stack (FUN_00055d30 at 0x203ceb, then 0x203dde), so the first record is on top. The goal
//!    running is ended through the goal table (its +0x10, 0x2040ea-0x204110) and the top record started
//!    (+0, 0x204134-0x20415d); a start that refuses is popped and the next one down started (0x204163-
//!    0x2041cb), down to the goal that ran before. The push is FUN_00055d30, not FUN_00024540: no refusal
//!    for the running goal's class, and **the goal under keeps its +0x88 bits 17-19**, so it is started again
//!    when the last scripted goal pops (FUN_000377b0's pop, 0x37cf0-0x37df3): take04's Supermutant pounds
//!    again from under each GOAL_ATTACK_SM_GUTTERBALL.
//!  - **While they run** (FUN_0003abe0): no event is taken (the queue loop at 0x3b3bc-0x3b3e1 takes none
//!    while the running goal has +0x88 bit 13 and not bit 8), so the brain's own goals wait under them; a
//!    record's timeout (+0x8c, when not under 0 and +0x88 bit 1, which h_f1ab4905 clears) is counted down
//!    and the goal ended once under 0 (0x3ac9b-0x3ace8), sending GOAL_FINISHED (23, its id the record's
//!    place + 1) from the character (0x3ad36-0x3ad77; nothing in the data listens to it); an exit event
//!    (+0x98) asks FUN_0004c970 with its filter (+0x9c) about the brain's queue (`exit_test`, #450,
//!    play_event_filter.rs): reached, the goal ends as at a timeout (GOAL_FINISHED, the record popped), or with
//!    +0x88 bit 9 (h_142eee21, `unlocks`) it sets bit 8 instead (`Record::unlocked`): the record is no longer
//!    tested, its timeout no longer counted, and the goal machine takes events again (the queue loop's test,
//!    0x3b3bc-0x3b3e1: `Stack::holds` is false), the goal running on until something else replaces it, and only
//!    a timeout that falls in the same step ends it (0x3ace8-0x3ad2e).
//!  - **GOAL_ATTACK_SM_GUTTERBALL** (115; start 0x372e0, end 0x37310, update 0x37330: the goal holder's
//!    vtable 0x3a47b8 +0x5e8 / +0x5ec / +0x5f0; `gutter_start`, `gutter_update`): the start needs the Roller,
//!    FUN_000356b0(brain, index 4, group 3): an item of the inventory's group 3 at index 4 with a count; the
//!    update stands (the move zeroed), and with its timer (holder+0x34) running is done when it runs out;
//!    else it asks the inventory for the Roller (FUN_0014d680, then the request inv+0x1c0 / +0x1c4 = (3, 4))
//!    and once that is the current selection (inv+0x1b8 / +0x1bc, which the character's tick switches to
//!    the request when no item use holds the inventory, FUN_0014db60: one frame) uses it (FUN_00035770(3) ->
//!    FUN_00121170: IOU_PLACE_ON_GROUND, the type's OMT_PLACE_ITEM_HIGH overlay, ms_mutant's `gutter_ball`)
//!    and sets the timer to 1.0 s. So it lasts the selection's frame and 1 s. The overlay can't play while a
//!    MOTION that blocks overlays plays (the pound's `ground_pound` has block-overlay): then nothing is set
//!    down and the timer runs all the same (take04: one Roller, the first; none from the four GUTTERBALLs
//!    pushed over a pound).
//!  - **GOAL_ATTACK_SM_GROUNDSHAKE** (116) pushed by a script (e23's h_0e6d9487) runs as the brain's own
//!    (play_special_goals.rs `pound_start`, `pound_busy`).
//!  - **Every other goal** of the lists (25 more ids over the campaign's 591 ai-triggers: PURSUE, SURPRISE,
//!    IDLE at a point, ATTACK, HOME_POINT_SET, THROW_GRENADE at a point ...) isn't run by the demo: its start
//!    is taken as refused, so the record is popped and the next one tried (logged).
//!
//! The exit event (#450): 83 of the campaign's 803 records have one (counted from the levels' ai-triggers: EVT 4 on
//! 21, 20 on 19, 59 on 11, 15 on 8, 14 and 49 on 7; the filter h_08267484 on 68, h_fe4bc988 on 13, h_13cd5faa on 2),
//! none of them a goal the demo runs (IDLE, PATROL, PURSUE, SEER_PRAY, WORK_MOTION ...: their start is taken as
//! refused and the record popped at once), so no level's script shows it; `BF_TEST_AI_GOALS` puts one on a
//! GUTTERBALL or GROUNDSHAKE record. The queue it reads is play_event_filter.rs `Heap`: what the demo keeps of it
//! in pieces. An unlocked record (`unlocks`, 12 records) isn't replaced by the brain's own goals in the demo
//! (`think` stays on it while it runs): only `Stack::holds` lets a hit's reaction start.
//!
//! Not modelled: GOAL_FINISHED's send (no
//! listener); `event` (0 on all 591); h_ee4ba31f / h_f6b6639a (false on all 591); brain+0x3c4 bit 1
//! (h_0886701d false on 2 of the 591: the steering keeps its character stage); the hold mark the fire
//! leaves after a push (char+0x834 bits 0 and 1, FUN_00129530 at 0x2049c7-0x2049ee: the brain stays on, so
//! nothing changes for a character only the AI plays); brain+0x460 is kept (`Stack::locomotion`) for the
//! goals that would ask mode 0, which none the demo runs does. The Roller isn't drawn in the hand between
//! the overlay's reach and its let-go (play_grenade.rs `hold_grenade` draws the controlled character's only).
//!
//! Test hooks: BF_BRAIN_LOG=1 (the push and its settings, each start, refusal, use, timeout, exit test and pop,
//! the goal under ended and started again), BF_TRIGGER_LOG=1 (the trigger's OPERATE and whom it reaches),
//! BF_GOAL_WATCH=<s> (the goal reads ATTACK_SM_GUTTERBALL (scripted) ...), and
//! `BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]`: at s seconds the
//! level character whose brain is named `name` (contains, any case) gets that goal list pushed as an ai-trigger with
//! no settings of its own would push it (`BF_TRIGGER_FIRE` fires a level's own ai-trigger). `@<exit>` gives the goal
//! the exit event `exit` (an EVT_ number) with the filter `filter`: `ge` (h_08267484, the default: the front's priority
//! at least the exit event's), `gt`, `le`, `lt` (the other three compares), `same` (h_118bf2e7) or `none`
//! (h_fe4bc988: the queue holds the id); `unlock` sets the record's +0x88 bit 9. `BF_TEST_AI_GOALS=56,h_e4a66d22,115@49`
//! has e23's Supermutant's bowl end on a heard shot.

use bf_viewer::bf::character::Game;
use bf_viewer::bf::level::Level;
use bf_viewer::bf::nav::Graph;
use bf_viewer::bf::triggers::{AiTrigger, ScriptedGoal, EVENT_FILTER_NONE};

use super::*;

/// The hook's system: BF_TEST_AI_GOALS.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, goals_hook.after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
}

/// GOAL_ATTACK_SM_GUTTERBALL (the GOAL_ name table 0x3bcbb4: `0x40b8cc "GOAL_ATTACK_SM_GUTTERBALL", 115`).
pub const GOAL_ATTACK_SM_GUTTERBALL: i64 = 115;
/// GUTTERBALL's item, FUN_000356b0's arguments at 0x372e4-0x372f0 and 0x373a3-0x373af: the inventory's group
/// list 3 (EDX) at index 4 (ECX): an item type of `group-type` 3 with h_e5f51266 4, the Roller (h_fba7c475,
/// m09_b's h_15f9c51a).
const ROLLER_GROUP: i64 = 3;
const ROLLER_INDEX: i64 = 4;
/// GUTTERBALL's timer, set at the use (0x37414: FUN_000124f0 with 0x3f800000): done when it runs out.
const GUTTER_TIMER: f32 = 1.0;
/// FUN_0003abe0 counts a scripted goal's timeout down only over a frame longer than this ([0x3a4ffc],
/// FLT_EPSILON, compared at 0x3acbb).
const COUNTED_DT: f32 = 1.192_092_9e-7;

/// One goal record an ai-trigger pushed (see the module notes): its list record, the trigger that pushed it
/// and its place in the list, where its world point is, and its state on the stack.
#[derive(Clone, Debug)]
struct Record {
    /// the list record (the goal, its timeout, point, exit event and filter, object, flags)
    rec: ScriptedGoal,
    /// the trigger that pushed it (for the log) and the record's place in its list + 1 (+0x88 bits 3-7:
    /// GOAL_FINISHED's id)
    by: String,
    place: i64,
    /// its world point's place (+0x14 by FUN_00058b60), None for none or one not on the level
    point: Option<Vec3>,
    /// its start ran and took (a record pushed over is started when it comes to the top; one the pop of
    /// the record above it leaves on top is started again: +0x88 bits 17-19)
    started: bool,
    /// the time left of its timeout (+0x8c; the record's own: a restart leaves it)
    left: f32,
    /// GUTTERBALL's timer (holder+0x34): None while it isn't running
    timer: Option<f32>,
    /// its exit event unlocked it (+0x88 bit 8, set from bit 9: `ScriptedGoal::unlocks`): the goal machine takes events
    /// again and no longer tests its timeout or exit event
    unlocked: bool,
    /// what the last exit test read, for the log (one line when it changes): the queue's front priority and whether it
    /// holds the exit event's id
    seen: Option<(Option<f32>, bool)>,
}

/// A brain's scripted goals (`Goals::script`): the records the level's ai-triggers pushed on its goal stack
/// (brain+0x41c), the bottom first, over the brain's own goals; and the AI inventory's selection that
/// GOAL_ATTACK_SM_GUTTERBALL asks for.
#[derive(Clone, Debug, Default)]
pub struct Stack {
    goals: Vec<Record>,
    /// a record covers the brain's own goals: the one running had its end called (FUN_00203830 at
    /// 0x2040ea, the goal table's +0x10) and is started again when the last record pops (its +0x88 bits
    /// 17-19, which FUN_00055d30 leaves)
    covering: bool,
    /// a trigger popped the stack to its bottom (a `personality`, h_e4d873b1, h_ed64ffe3 with no record
    /// unlocked): the brain's own goals above its base are ended at its next step
    pop_own: bool,
    /// brain+0x460: the move mode a goal that asks mode 0 gets (FUN_0004d970), a trigger's h_f27d26c9
    pub locomotion: i64,
    /// the inventory's current selection (inv+0x1b8 / +0x1bc: (category, index)) and the request
    /// (+0x1c0 / +0x1c4), which the character's tick makes current (FUN_0014db60)
    selected: Option<(i64, i64)>,
    request: Option<(i64, i64)>,
}

/// What a frame of the scripted goals came to for `think`: whether the gun is up (the pound's skill motion
/// keeps the aim as the brain's own pound does; GUTTERBALL fires nothing and stands).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Busy {
    pub aim: bool,
}

impl Stack {
    /// Whether a scripted goal holds the character: one is started on top and its exit event hasn't
    /// unlocked it (+0x88 bit 13 without bit 8: the goal machine takes no event, FUN_0003abe0 at
    /// 0x3b3bc-0x3b3e1), so a hit's reaction waits (play_enemies.rs `step`).
    pub fn holds(&self) -> bool {
        self.goals.last().is_some_and(|r| r.started && !r.unlocked)
    }

    /// The scripted goal on top, for BF_GOAL_WATCH and the log.
    pub fn name(&self) -> Option<&'static str> {
        self.goals.last().map(|r| goal_name(r.rec.goal))
    }

    /// The AI inventory's current selection after an item use of `category` and `index` (play_throw.rs's
    /// grenade: FUN_00035740 asked for it and it was current when FUN_00035770 used it).
    pub fn used(&mut self, category: i64, index: i64) {
        self.selected = Some((category, index));
        self.request = Some((category, index));
    }
}

/// The GOAL_ table's names (0x3bcbb4) of the goals the campaign's ai-trigger lists hold, for the log.
fn goal_name(goal: i64) -> &'static str {
    match goal {
        1 => "GOAL_IDLE",
        4 => "GOAL_PATROL",
        7 => "GOAL_ATTACK",
        8 => "GOAL_ATTACK_VARY",
        10 => "GOAL_PURSUE",
        11 => "GOAL_INVESTIGATE",
        13 => "GOAL_INVESTIGATE_GUARD",
        14 => "GOAL_ATTACK_GUARD",
        16 => "GOAL_ALERT",
        19 => "GOAL_ATTACK_COVER",
        34 => "GOAL_FLEE",
        37 => "GOAL_TELEPORT",
        43 => "GOAL_ATTACK_GUARD_CROUCH",
        44 => "GOAL_THROW_GRENADE",
        46 => "GOAL_HOUND_ATTACK",
        58 => "GOAL_SEER_PRAY",
        64 => "GOAL_COWER",
        71 => "GOAL_WORK_MOTION",
        107 => "GOAL_ATTACK_FALLBACK",
        112 => "GOAL_TURN",
        113 => "GOAL_SURPRISE",
        GOAL_ATTACK_SM_GUTTERBALL => "GOAL_ATTACK_SM_GUTTERBALL",
        special_goals::GOAL_ATTACK_SM_GROUNDSHAKE => "GOAL_ATTACK_SM_GROUNDSHAKE",
        126 => "GOAL_ABORT_SPECIAL_USE",
        128 => "GOAL_HOME_POINT_SET",
        129 => "GOAL_HOME_POINT_CLEAR",
        130 => "GOAL_DORMANT_CHECK_DISABLE",
        _ => "a goal",
    }
}

/// Whether BF_BRAIN_LOG is set (the brains' log, which the scripted goals' lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// FUN_00203830 for one character `u` with a brain, of the ai-trigger `ai` named `by` (see the module
/// notes): the trigger's settings, then its list pushed onto the brain's goal stack, the first record on
/// top. The start of the top record (and the end of the goal it covers) is the brain's next step's (`run`):
/// one frame on, where the game's handler starts it at once; its first update comes in that step either
/// way. `level` gives the records' world points, `game` the character's type (a squad type's command mode).
pub fn push(u: &mut Player, ai: &AiTrigger, by: &str, level: &Level, game: &Game) {
    if u.brain.is_none() || u.dead {
        return;
    }
    let log = log_on();
    let label = u.brain.as_ref().map_or(String::new(), |b| b.label().to_string());
    let now = u.sim_time;
    // brain+0x460, the move mode of a goal that asks mode 0 (0x20393e-0x203949)
    if ai.locomotion != 0 {
        u.goals.script.locomotion = ai.locomotion;
    }
    // the team (0x203972-0x2039a1: the object's vtable +0x9c / +0xa0, then FUN_0004e030 drops the brain's
    // contacts and the queued event about one)
    if ai.alignment != -1 && i64::from(u.team) != ai.alignment {
        if log {
            println!("t={now:.2} brain {label}: {by} sets its team {} -> {} (its contacts dropped, FUN_0004e030)", u.team, ai.alignment);
        }
        u.team = ai.alignment.clamp(0, 9) as u8;
        u.sensor.clear();
    }
    // with a personality: the stack popped to its bottom and emptied, and both event queues emptied
    if ai.personality != 0 {
        if log {
            println!("t={now:.2} brain {label}: {by} has a personality (h_{:08x}): its goal stack popped to its bottom and its event queues emptied \
                      (FUN_00039f00, FUN_00055b50, FUN_00015fe0; the name itself isn't handed to the brain)", ai.personality);
        }
        pop_to_bottom(u);
        clear_events(u);
    }
    // a squad type's command mode (FUN_00018040 at 0x203a3a, for 0-3)
    if (0..=3).contains(&ai.command) && game.character_type(u.kind).is_some_and(|t| t.player_type) {
        if let Some(mode) = brain::Mode::from_index(ai.command as usize) {
            u.command.set_mode(mode, None);
            if log {
                println!("t={now:.2} brain {label}: {by} sets its command mode {}", mode.name());
            }
        }
    }
    if log && (ai.event != 0 || ai.hold || ai.release || !ai.avoid) {
        println!("t={now:.2} brain {label}: {by}'s event {}, hold {} / release {}, h_0886701d {}: not done by the demo", ai.event, ai.hold, ai.release, ai.avoid);
    }
    // h_ed64ffe3: FUN_00039980 (0x203b28), the stack popped from the top down to a record its exit event unlocked, which it
    // keeps, or to the bottom; then h_e4d873b1: FUN_00039f00 (0x203b34), down to the bottom whatever is unlocked (the records
    // are the top of the stack, the brain's own goals under them)
    if ai.pop_unlocked {
        let kept = pop_unlocked(u);
        if log {
            match kept {
                Some(goal) => println!("t={now:.2} brain {label}: {by} pops its goal stack down to the {} its exit event unlocked, which stays on top, locked again \
                                       (FUN_00039980 tests +0x88 bit 8 before each pop)", goal_name(goal)),
                None if !ai.pop_to_bottom => println!("t={now:.2} brain {label}: {by} pops its goal stack to its bottom (FUN_00039980: none of its scripted goals \
                                                      is unlocked)"),
                None => {}
            }
        }
    }
    if ai.pop_to_bottom {
        if log {
            println!("t={now:.2} brain {label}: {by} pops its goal stack to its bottom (FUN_00039f00)");
        }
        pop_to_bottom(u);
    }
    // the list, from its last record to its first (0x203b5c-0x203d7e): the first ends on top
    let point = |n: u32| (n != 0).then(|| level.objects.iter().find(|o| o.name == n)).flatten().map(|o| o.transform.w_axis.truncate());
    let st = &mut u.goals.script;
    // (the record on top before the push, a scripted one that ran: its end is called, 0x2040ea, and it is
    // started again when it comes back to the top)
    if let Some(top) = st.goals.last_mut() {
        top.started = false;
        top.timer = None;
    }
    let mut pushed = vec![];
    for (k, r) in ai.goals.iter().enumerate().rev().filter(|(_, r)| r.goal > 0) {
        st.goals.push(Record { rec: r.clone(), by: by.to_string(), place: k as i64 + 1, point: point(r.point), started: false, left: r.timeout,
                               timer: None, unlocked: false, seen: None });
        pushed.push(format!("{} {}{}{}", r.goal, goal_name(r.goal), if r.timeout >= 0.0 { format!(" timeout {}{}", r.timeout,
                    if r.untimed { " (not counted)" } else { "" }) } else { String::new() },
                    if r.point != 0 { format!(" at h_{:08x}", r.point) } else { String::new() }));
    }
    if log {
        pushed.reverse();
        println!("t={now:.2} brain {label}: {by} pushes its goal list over {}: {} (the first on top; {} on its stack)", u.goals.now_name(),
                 if pushed.is_empty() { "nothing".to_string() } else { pushed.join(", ") }, u.goals.script.goals.len());
    }
}

/// FUN_00039f00 (and FUN_00039980 with no record unlocked): the goal stack popped to its bottom. The
/// scripted records go, and the brain's own goals above its base are ended at its next step (`run`: the
/// pound's 116 among them, whose end does nothing; the attack goal is drawn again when the fight asks).
fn pop_to_bottom(u: &mut Player) {
    let st = &mut u.goals.script;
    st.goals.clear();
    st.pop_own = true;
    st.covering = false;
}

/// FUN_00039980 (h_ed64ffe3's, 0x203b28): the goal stack popped from the top while it holds two records or more, each record's
/// end called, **except that it tests the top record's +0x88 bit 8 before it pops it**: a record its exit event unlocked
/// (`Record::unlocked`) stays, its bit cleared (locked again), and nothing under it is touched, even when it is the top one
/// to begin with. With none unlocked it ends as FUN_00039f00 does (`pop_to_bottom`: the brain's own goals above its base
/// go too). Unlike a pop that ends a goal (`pop`), it marks no record to be started again. The goal of the record it stopped
/// at, None when it popped to the bottom.
fn pop_unlocked(u: &mut Player) -> Option<i64> {
    let st = &mut u.goals.script;
    while let Some(top) = st.goals.last_mut() {
        if top.unlocked {
            top.unlocked = false;
            return Some(top.rec.goal);
        }
        st.goals.pop();
    }
    st.pop_own = true;
    st.covering = false;
    None
}

/// FUN_00055b50 and FUN_00015fe0: the brain's event queues emptied: the events the demo keeps per module
/// (EVT_TGT_TOO_CLOSE's post, the throw's posts, a hit's event waiting for its reaction).
fn clear_events(u: &mut Player) {
    u.goals.fallback.clear_posted();
    u.goals.throw.fight_over();
    alarm::clear(u);
    alert::clear(u);
    u.enemy.pending = None;
    u.enemy.queued.clear();
}

/// One frame of the scripted goals of `m`, a level character with a brain (play_brain.rs `think`, before
/// any goal of its own): the inventory's selection switch, the brain's own goals ended when a record first
/// covers them or a trigger popped them, then the top record: started if it isn't (a refusal pops it, the
/// next one down is tried), its timeout counted (FUN_0003abe0), its update; a record done, failed or timed
/// out is popped and the one under it started again. `Some` while a record holds the character this
/// frame; `None` with none left, when the brain's own goal under them has been started again (the pound's
/// toggle sent anew: take04). `priority` (the brain's personality's) gives the priorities its exit events read
/// (`exit_test`).
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, cover: &mut cover::Cover, mut g: Option<&mut Graph>, kits: &[grenade::GrenadeKit], priority: event_filter::Priorities, label: &str,
           dt: f32) -> Option<Busy> {
    let log = log_on();
    // the inventory's update in the character's tick (FUN_0011caa0 -> FUN_0014cd10 -> FUN_0014db60): the
    // request becomes the current selection unless an item use holds the inventory (+0x1c8 bit 0, set by
    // FUN_00121170 and cleared by the use clip's events in FUN_00117660)
    {
        let held = inventory_held(m);
        let st = &mut m.goals.script;
        if st.request.is_some() && st.selected != st.request && !held {
            st.selected = st.request;
        }
    }
    if std::mem::take(&mut m.goals.script.pop_own) {
        if log {
            println!("t={:.2} brain {label}: its own goals popped to the base goal", m.sim_time);
        }
        end_own(m, cover, g.as_deref_mut(), label);
        m.goals.fallback.pound = false;
        m.goals.redraw_attack();
    }
    loop {
        let Some(top) = m.goals.script.goals.last().cloned() else { break };
        if !top.started {
            // the goal it covers ends first (0x2040ea-0x204110): the brain's own the first time a record covers them
            if !m.goals.script.covering {
                m.goals.script.covering = true;
                if log {
                    println!("t={:.2} brain {label}: {}'s scripted goals cover {}: its end", m.sim_time, top.by, m.goals.now_name());
                }
                end_own(m, cover, g.as_deref_mut(), label);
            }
            if start(m, &top, kits, label) {
                if let Some(r) = m.goals.script.goals.last_mut() {
                    r.started = true;
                }
            } else {
                // refused: popped, the next one down started (0x204163-0x2041cb)
                m.goals.script.goals.pop();
                continue;
            }
        }
        // the step's timeout and exit event (FUN_0003abe0 at 0x3ac9b-0x3ad2e), skipped once an exit event has unlocked the
        // record (+0x88 bit 8): the timeout is counted while +0x88 bit 1 (h_f1ab4905 clears it) and not under 0, the goal
        // ending once it is under 0; an exit event (+0x98) asks FUN_0004c970, which ends the goal as the timeout does or,
        // with +0x88 bit 9, unlocks it (bit 8) and leaves its end to a timeout that falls in the same step
        let (timed_out, exit) = if top.unlocked { (false, false) } else {
            let timed_out = {
                let Some(r) = m.goals.script.goals.last_mut() else { break };
                if !r.rec.untimed && r.left >= 0.0 && dt > COUNTED_DT {
                    r.left -= dt;
                    r.left < 0.0
                } else {
                    false
                }
            };
            (timed_out, top.rec.exit_event != 0 && exit_test(m, priority, label))
        };
        if exit && top.rec.unlocks {
            if let Some(r) = m.goals.script.goals.last_mut() {
                r.unlocked = true;
            }
            if log {
                println!("t={:.2} brain {label}: {} ({}) reached its exit event {}: it unlocks the goal (+0x88 bit 8): the goal machine takes events again, the goal runs on", m.sim_time, goal_name(top.rec.goal), top.by, event_filter::name(top.rec.exit_event));
            }
        }
        if timed_out || (exit && !top.rec.unlocks) {
            if log {
                if timed_out {
                    println!("t={:.2} brain {label}: {} ({}) timed out after {} s: GOAL_FINISHED {} from it (no trigger listens), popped",
                             m.sim_time, goal_name(top.rec.goal), top.by, top.rec.timeout, top.place);
                } else {
                    println!("t={:.2} brain {label}: {} ({}) reached its exit event {}: GOAL_FINISHED {} from it (no trigger listens), popped",
                             m.sim_time, goal_name(top.rec.goal), top.by, event_filter::name(top.rec.exit_event), top.place);
                }
            }
            pop(m);
            continue;
        }
        match update(m, kits, label, dt) {
            goals::Status::Running => {
                let aim = top.rec.goal == special_goals::GOAL_ATTACK_SM_GROUNDSHAKE && !skills::holds_still(m);
                return Some(Busy { aim });
            }
            status => {
                if log {
                    println!("t={:.2} brain {label}: {} ({}) {}: popped", m.sim_time, goal_name(top.rec.goal), top.by,
                             if status == goals::Status::Done { "done" } else { "failed" });
                }
                pop(m);
            }
        }
    }
    // none left: the goal they covered is started again (FUN_000377b0's pop, its bits 17-19)
    if std::mem::take(&mut m.goals.script.covering) {
        if log {
            println!("t={:.2} brain {label}: no scripted goal left: {} starts again", m.sim_time, m.goals.now_name());
        }
        fallback::restart_pound(m, label);
    }
    None
}

/// A record popped (done, failed or timed out: its end, 0x37310 for GUTTERBALL, its timer stopped); the one
/// under it, a record, is started again when it comes back to the top (+0x88 bits 17-19).
fn pop(m: &mut Player) {
    let st = &mut m.goals.script;
    st.goals.pop();
    if let Some(r) = st.goals.last_mut() {
        r.started = false;
        r.timer = None;
    }
}

/// A started record of `rec` on top of `u`'s stack, as a trigger's push and the brain's first step leave it, with no brain's own
/// goal covered: for the tests of the modules that run the stack (play_brain.rs `script_step`).
#[cfg(test)]
pub fn push_started(u: &mut Player, rec: ScriptedGoal) {
    let left = rec.timeout;
    u.goals.script.goals.push(Record { rec, by: "test".into(), place: 1, point: None, started: true, left, timer: None, unlocked: false, seen: None });
}

/// FUN_0004c970 for the record on top (the goal machine's test at 0x3ad0c): whether its exit event is reached, over the heap of
/// the brain with the priorities `priority` (play_event_filter.rs `Heap`: the demo's queues and what the rest of the brain
/// holds). BF_BRAIN_LOG prints what it read each time that changes (the front's priority, whether the heap holds the exit
/// event's id) and the answer.
fn exit_test(m: &mut Player, priority: event_filter::Priorities, label: &str) -> bool {
    let Some(top) = m.goals.script.goals.last().cloned() else { return false };
    let (exit, filter) = (top.rec.exit_event, top.rec.filter);
    let heap = event_filter::heap(m, priority);
    let (front, holds) = (heap.front(), heap.holds(exit));
    let reached = event_filter::exit_reached(priority, &heap, filter, exit);
    if log_on() && top.seen != Some((front, holds)) {
        let what = if filter == EVENT_FILTER_NONE || filter == event_filter::FILTER_SAME {
            format!("the queue {} the exit event's id", if holds { "holds" } else { "doesn't hold" })
        } else {
            format!("the queue's front {}, the exit event's {}", front.map_or("is none (empty)".to_string(), |f| format!("is {f}")),
                    priority(exit).map_or("none (no entry)".to_string(), |p| p.to_string()))
        };
        println!("t={:.2} brain {label}: {}'s exit event {} (filter h_{filter:08x}): {what}: {}", m.sim_time, goal_name(top.rec.goal), event_filter::name(exit),
                 if reached { "reached" } else { "not reached" });
    }
    if let Some(r) = m.goals.script.goals.last_mut() {
        r.seen = Some((front, holds));
    }
    reached
}

/// The end of the brain's own goal a record covers or a pop ends (the goal table's +0x10): the cover goal's
/// (0x2f900, DEBUG1's 0x36b50: its point let go, the crouch cleared), a walk away (ATTACK_FALLBACK's 0x316c0)
/// and the grenade throw's (0x35440) ended, the attack's approach and pursuit and the walk home given up and
/// their routes reset (each starts again when the scripted goals are gone), as `throw::begin` ends them. The
/// pound's end does nothing (0x2d5e40): its clip plays on and its goal stays to be started again
/// (`fallback::restart_pound`).
fn end_own(m: &mut Player, cover: &mut cover::Cover, mut g: Option<&mut Graph>, label: &str) {
    super::cover::end(cover, m, g.as_deref_mut());
    fallback::interrupted(m, g.as_deref_mut(), label, "a scripted goal");
    throw::interrupted(m, label);
    alarm::interrupted(m, label);
    alert::interrupted(m, label);
    // (GOAL_HIDE's end too: the route reset, the point let go, #453)
    hide::interrupted(m, g.as_deref_mut(), label);
    m.goals.took_over();
    if let Some(g) = g {
        routes::stop(m, g);
    }
    m.router.stop = None;
}

/// A record's start (the goal table's +0, 0x204134): GUTTERBALL's (0x372e0) and the pound's (0x37440); any
/// other goal the demo doesn't run is taken as refused (logged). Whether it took.
fn start(m: &mut Player, r: &Record, kits: &[grenade::GrenadeKit], label: &str) -> bool {
    let log = log_on();
    let now = m.sim_time;
    match r.rec.goal {
        GOAL_ATTACK_SM_GUTTERBALL => {
            let ok = roller(m, kits).is_some();
            if log {
                println!("t={now:.2} brain {label}: GOAL_ATTACK_SM_GUTTERBALL ({}) {}", r.by,
                         if ok { "starts: a Roller is in its inventory (group 3, index 4)" } else { "refused: no Roller in its inventory (FUN_000356b0)" });
            }
            ok
        }
        special_goals::GOAL_ATTACK_SM_GROUNDSHAKE => special_goals::pound_start(m, label),
        goal => {
            if log {
                println!("t={now:.2} brain {label}: {goal} {} ({}{}) isn't run by the demo: taken as refused, popped", goal_name(goal), r.by,
                         r.point.map_or(String::new(), |p| format!(", at ({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)));
            }
            false
        }
    }
}

/// One frame of the record on top: GUTTERBALL's update (0x37330) or the pound's run (0x374b0).
fn update(m: &mut Player, kits: &[grenade::GrenadeKit], label: &str, dt: f32) -> goals::Status {
    let Some(goal) = m.goals.script.goals.last().map(|r| r.rec.goal) else { return goals::Status::Done };
    match goal {
        GOAL_ATTACK_SM_GUTTERBALL => gutter_update(m, kits, label, dt),
        special_goals::GOAL_ATTACK_SM_GROUNDSHAKE => {
            // The pound's run (0x374b0) asks no mode of FUN_0004d970, so the pace record keeps its level
            // (#431's `stand_unasked`; #428/#431 reviews).
            goals::stand_unasked(m);
            if special_goals::pound_busy(m) { goals::Status::Running } else { goals::Status::Done }
        }
        _ => goals::Status::Done,
    }
}

/// FUN_000356b0(brain, ROLLER_INDEX, ROLLER_GROUP): the Roller among the character's items (its placement's
/// `<inventory>`, `throw::State::stock`), an item type of group 3 at index 4 with a count: its kit's index.
fn roller(m: &Player, kits: &[grenade::GrenadeKit]) -> Option<usize> {
    m.goals.throw.stock.iter().filter(|s| s.1 > 0)
        .find_map(|s| kits.iter().position(|k| k.def.name == s.0 && k.def.group_type == ROLLER_GROUP && k.def.item_index == ROLLER_INDEX))
}

/// Whether an item use holds the inventory (+0x1c8 bit 0: FUN_00121170 sets it, the use clip's events clear
/// it): a throw or a place under way, its release pending, a medkit in use.
fn inventory_held(m: &Player) -> bool {
    m.throwing.is_some() || m.pending_release.is_some() || m.using.is_some()
}

/// GOAL_ATTACK_SM_GUTTERBALL's update (0x37330; see the module notes): it stands; its timer running, done
/// when it runs out; else the Roller asked for, and used once it is the current selection, the timer then
/// 1 s.
fn gutter_update(m: &mut Player, kits: &[grenade::GrenadeKit], label: &str, dt: f32) -> goals::Status {
    // 0x37330 zeroes the move and has no call of FUN_0004d970 (none in 0x37330-0x37432): the pace record
    // keeps the mode last asked, #431's `stand_unasked` (#428 review).
    goals::stand_unasked(m);
    let timer = m.goals.script.goals.last().and_then(|r| r.timer);
    if let Some(left) = timer {
        let left = left - dt;
        if left <= 0.0 {
            // (run out: stopped, 2, 0x37360-0x3738c)
            if let Some(r) = m.goals.script.goals.last_mut() {
                r.timer = None;
            }
            return goals::Status::Done;
        }
        if let Some(r) = m.goals.script.goals.last_mut() {
            r.timer = Some(left);
        }
        return goals::Status::Running;
    }
    // (the route reset, FUN_0004e8f0 on holder+0x8f0: nothing walks meanwhile; the slot found again: none, 1)
    let Some(kit) = roller(m, kits) else { return goals::Status::Running };
    // FUN_0014d680(inv, 3, slot): usable, so the selection request (0x373d9-0x373e3)
    m.goals.script.request = Some((ROLLER_GROUP, ROLLER_INDEX));
    if m.goals.script.selected != Some((ROLLER_GROUP, ROLLER_INDEX)) {
        return goals::Status::Running;
    }
    // the use (FUN_00035770(3) -> FUN_00121170) and the timer, 1 s (0x3740b-0x3741b)
    use_roller(m, kit, kits, label);
    if let Some(r) = m.goals.script.goals.last_mut() {
        r.timer = Some(GUTTER_TIMER);
    }
    goals::Status::Running
}

/// Why the body refuses the place overlay now (OMT_PLACE_ITEM_HIGH: the overlay can't play over a MOTION
/// with block-overlay, nor over another overlay or a hit reaction), None when it takes it. ms_mutant's
/// `ground_pound`, the dodges, the throw, the stun and the knock-down block overlays; the idles, the walks,
/// the runs and `crouch_idle` don't (e23 `characters/ms_mutant.xml`). The demo's states: a skill's whole-body
/// motion (`skills::holds_still`: the pound), a hit reaction, a one-shot action (a dodge, a jump, the
/// stand-up), a once-played drive motion, or a throw, a place or a use under way.
fn place_refused(m: &Player) -> Option<&'static str> {
    if m.throwing.is_some() || m.pending_release.is_some() || m.using.is_some() {
        Some("an item use is under way")
    } else if skills::holds_still(m) {
        Some("its skill's motion blocks overlays (the pound's ground_pound: block-overlay)")
    } else if enemies::reacting(m) {
        Some("a hit reaction plays")
    } else if !matches!(m.action, Action::None | Action::Crouched) || m.enemy.motion.is_some_and(|p| p.once) {
        Some("a one-shot motion plays (a dodge, a jump, the stand-up)")
    } else {
        None
    }
}

/// The use of the Roller (FUN_00121170, IOU_PLACE_ON_GROUND): the character's type's place overlay
/// (OMT_PLACE_ITEM_HIGH, 35: ms_mutant's `gutter_ball`, the squad's `place_hi`; play.rs `place_clips`), the
/// Roller let go from the hand at its 19f8311b event as the AI's (`Player::ai_throw`: the Roller's side the
/// placer's, its seek point along the placer's facing, play_grenade.rs `launch_grenades`), the stack's count
/// down with it; when the body refuses the overlay nothing is set down and the count stays (the timer runs all
/// the same, `gutter_update`).
fn use_roller(m: &mut Player, kit: usize, kits: &[grenade::GrenadeKit], label: &str) {
    let now = m.sim_time;
    let log = log_on();
    m.goals.script.used(ROLLER_GROUP, ROLLER_INDEX);
    let slot = m.loaded.as_ref().map_or(0, |l| super::stance_of(l, m.weapon));
    let why = match m.loaded.as_ref() {
        Some(l) if l.place_clips[slot].is_none() => Some("its type has no place overlay (OMT_PLACE_ITEM_HIGH)"),
        Some(l) if l.throw_hand.is_none() => Some("no hand to set it down from"),
        Some(_) => place_refused(m),
        None => Some("no model"),
    };
    match why {
        None => {
            m.throwing = Some(Throw { power: 0.0, time: 0.0, slot, grabbed: false, released: false, kind: kit, place: true });
            m.ai_throw = true;
            let name = kits[kit].def.name;
            if let Some(s) = m.goals.throw.stock.iter_mut().find(|s| s.0 == name) {
                s.1 -= 1;
            }
            if log {
                let clip = m.loaded.as_ref().and_then(|l| l.place_clips[slot].as_ref()).map_or(0.0, |c| c.duration);
                println!("t={now:.2} brain {label}: GOAL_ATTACK_SM_GUTTERBALL uses its {} (IOU_PLACE_ON_GROUND): the place overlay plays ({clip:.2} s), {} left; \
                          the timer 1 s", kits[kit].def.label, m.goals.throw.stock.iter().find(|s| s.0 == name).map_or(0, |s| s.1));
            }
        }
        Some(why) => {
            if log {
                println!("t={now:.2} brain {label}: GOAL_ATTACK_SM_GUTTERBALL uses its {} but {why}: nothing is set down; the timer 1 s", kits[kit].def.label);
            }
        }
    }
}

/// BF_TEST_AI_GOALS's exit part, `<event>[/<filter>][/unlock]` (after a goal's `@`): the exit event's EVT_ number and its
/// filter, `ge` (h_08267484, the default), `gt` (h_1eab5bc9), `le` (h_13cd5faa), `lt` (h_fc443c28), `same` (h_118bf2e7) or `none`
/// (h_fe4bc988); `unlock` sets the record's bit 9. None for a spec it can't read.
fn exit_spec(spec: &str, rec: &mut ScriptedGoal) -> Option<()> {
    let mut words = spec.split('/');
    rec.exit_event = words.next()?.trim().parse().ok()?;
    rec.filter = event_filter::FILTER_AT_LEAST;
    for word in words {
        match word.trim().to_ascii_lowercase().as_str() {
            "ge" => rec.filter = event_filter::FILTER_AT_LEAST,
            "gt" => rec.filter = event_filter::FILTER_OVER,
            "le" => rec.filter = event_filter::FILTER_AT_MOST,
            "lt" => rec.filter = event_filter::FILTER_UNDER,
            "same" => rec.filter = event_filter::FILTER_SAME,
            "none" => rec.filter = EVENT_FILTER_NONE,
            "unlock" => rec.unlocks = true,
            _ => return None,
        }
    }
    Some(())
}

/// BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]: at s seconds (the controlled character's
/// clock) the level character whose brain is named `name` (`Brain::label`, contains, any case) gets the goal
/// list pushed (`push`) as an ai-trigger with no settings of its own would push it: each goal with its timeout
/// (-1, none, when not given), no world point. Each entry once.
fn goals_hook(player: Res<Player>, mut squad: ResMut<Squad>, map: Res<MapLevel>, game: Res<GameData>, mut done: Local<Vec<usize>>) {
    let Ok(spec) = std::env::var("BF_TEST_AI_GOALS") else { return };
    let Some(level) = map.0.as_ref() else { return };
    for (k, entry) in spec.split(';').map(str::trim).filter(|e| !e.is_empty()).enumerate() {
        if done.contains(&k) {
            continue;
        }
        let parts: Vec<&str> = entry.split(',').map(str::trim).collect();
        let (Some(at), Some(name)) = (parts.first().and_then(|s| s.parse::<f32>().ok()), parts.get(1)) else { continue };
        if player.sim_time < at {
            continue;
        }
        done.push(k);
        let goals: Vec<ScriptedGoal> = parts[2..].iter().filter_map(|g| {
            let (head, exit) = g.split_once('@').map_or((*g, None), |(a, b)| (a, Some(b)));
            let (id, timeout) = head.split_once(':').map_or((head, None), |(a, b)| (a, b.parse::<f32>().ok()));
            let mut rec = ScriptedGoal { goal: id.parse().ok()?, timeout: timeout.unwrap_or(-1.0), filter: EVENT_FILTER_NONE, ..Default::default() };
            if let Some(exit) = exit {
                exit_spec(exit, &mut rec)?;
            }
            Some(rec)
        }).collect();
        let ai = AiTrigger { command: -1, alignment: -1, avoid: true, goals, ..Default::default() };
        let want = name.to_ascii_lowercase();
        let Some(m) = squad.0.iter_mut().find(|m| m.brain.as_ref().is_some_and(|b| b.label().to_ascii_lowercase().contains(&want))) else {
            println!("BF_TEST_AI_GOALS: no level character's brain named {name}");
            continue;
        };
        push(m, &ai, "BF_TEST_AI_GOALS", level, &game.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level character with a brain-less goal stack: the records as `push` lays them.
    fn record(goal: i64, timeout: f32, untimed: bool, place: i64) -> Record {
        Record { rec: ScriptedGoal { goal, timeout, untimed, ..Default::default() }, by: "test".into(), place, point: None, started: false,
                 left: timeout, timer: None, unlocked: false, seen: None }
    }

    /// The numbers of the goal (the GOAL_ table 0x3bcbb4: 115) and its item (FUN_000356b0's 4 and 3), the
    /// timer (1.0 at 0x37414) and the step's frame floor (FLT_EPSILON at 0x3a4ffc).
    #[test]
    fn the_numbers_are_the_games() {
        assert_eq!(GOAL_ATTACK_SM_GUTTERBALL, 115);
        assert_eq!((ROLLER_GROUP, ROLLER_INDEX), (3, 4));
        assert_eq!(GUTTER_TIMER, 1.0);
        assert_eq!(COUNTED_DT, f32::EPSILON);
    }

    /// The list goes on the stack from its last record to its first, so the first is on top (0x203b5c-
    /// 0x203d7e then 0x203dc0-0x203de3), and a record of Type 0 is skipped (0x203b96).
    #[test]
    fn the_first_record_of_the_list_is_on_top() {
        let mut u = Player::new(3);
        let ai = AiTrigger { command: -1, alignment: -1, avoid: true, goals: vec![
            ScriptedGoal { goal: 1, timeout: 0.1, untimed: true, ..Default::default() },
            ScriptedGoal { goal: 112, timeout: -1.0, ..Default::default() },
            ScriptedGoal { goal: 0, timeout: -1.0, ..Default::default() },
            ScriptedGoal { goal: 44, timeout: 4.0, ..Default::default() },
        ], ..Default::default() };
        // (`push` wants a brain; the stack's order is what is tested, laid as `push` lays it)
        let st = &mut u.goals.script;
        for (k, r) in ai.goals.iter().enumerate().rev().filter(|(_, r)| r.goal > 0) {
            st.goals.push(record(r.goal, r.timeout, r.untimed, k as i64 + 1));
        }
        let order: Vec<(i64, i64)> = st.goals.iter().rev().map(|r| (r.rec.goal, r.place)).collect();
        assert_eq!(order, vec![(1, 1), (112, 2), (44, 4)]);
        assert_eq!(st.name(), Some("GOAL_IDLE"));
        assert!(!st.holds(), "pushed, not started yet");
    }

    /// A pop leaves the record under it to be started again (+0x88 bits 17-19), its own timeout as it was.
    #[test]
    fn a_pop_starts_the_record_under_again() {
        let mut u = Player::new(3);
        let st = &mut u.goals.script;
        st.goals.push(Record { started: true, left: 2.5, timer: Some(0.4), ..record(44, 4.0, false, 2) });
        st.goals.push(Record { started: true, ..record(115, -1.0, false, 1) });
        assert!(st.holds());
        pop(&mut u);
        let r = u.goals.script.goals.last().unwrap();
        assert_eq!((r.rec.goal, r.started, r.left, r.timer), (44, false, 2.5, None));
    }

    /// The hook's exit part: an EVT_ number with the data's usual filter (h_08267484) unless one is named, and the unlock word.
    #[test]
    fn the_hooks_exit_spec_reads() {
        let read = |spec: &str| {
            let mut r = ScriptedGoal::default();
            exit_spec(spec, &mut r).map(|_| (r.exit_event, r.filter, r.unlocks))
        };
        assert_eq!(read("49"), Some((49, event_filter::FILTER_AT_LEAST, false)));
        assert_eq!(read("20/gt/unlock"), Some((20, event_filter::FILTER_OVER, true)));
        assert_eq!(read("4/none"), Some((4, EVENT_FILTER_NONE, false)));
        assert_eq!(read("4/same"), Some((4, event_filter::FILTER_SAME, false)));
        assert_eq!(read("x"), None);
        assert_eq!(read("49/bogus"), None);
    }

    /// An unlocked record no longer holds the character (the goal machine takes events again), a started locked one does.
    #[test]
    fn an_unlocked_record_lets_events_through() {
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { started: true, ..record(115, -1.0, false, 1) });
        assert!(u.goals.script.holds());
        u.goals.script.goals.last_mut().unwrap().unlocked = true;
        assert!(!u.goals.script.holds());
    }

    /// FUN_00039980 tests the top record's lock bit before each pop: [A, B unlocked, C] is popped down to B, which stays, locked
    /// again; a stack whose top is unlocked loses nothing and is locked again; with none unlocked it goes to the bottom, the
    /// brain's own goals popped at its next step. FUN_00039f00 doesn't ask: it pops an unlocked record too.
    #[test]
    fn pop_unlocked_stops_at_an_unlocked_record() {
        let mut u = Player::new(3);
        u.goals.script.goals.push(record(1, -1.0, false, 3));
        u.goals.script.goals.push(Record { unlocked: true, ..record(115, -1.0, false, 2) });
        u.goals.script.goals.push(record(116, -1.0, false, 1));
        assert_eq!(pop_unlocked(&mut u), Some(115));
        let st = &u.goals.script;
        assert_eq!(st.goals.iter().map(|r| (r.rec.goal, r.unlocked)).collect::<Vec<_>>(), vec![(1, false), (115, false)], "the top popped, B kept and locked again");
        assert!(!st.pop_own, "the brain's own goals are left alone");
        // (the top one unlocked: nothing popped, its bit cleared)
        let mut u = Player::new(3);
        u.goals.script.goals.push(record(1, -1.0, false, 2));
        u.goals.script.goals.push(Record { unlocked: true, ..record(115, -1.0, false, 1) });
        assert_eq!(pop_unlocked(&mut u), Some(115));
        assert_eq!(u.goals.script.goals.iter().map(|r| (r.rec.goal, r.unlocked)).collect::<Vec<_>>(), vec![(1, false), (115, false)]);
        // (none unlocked: the bottom, as FUN_00039f00 goes)
        let mut u = Player::new(3);
        u.goals.script.goals.push(record(1, -1.0, false, 2));
        u.goals.script.goals.push(record(115, -1.0, false, 1));
        assert_eq!(pop_unlocked(&mut u), None);
        assert!(u.goals.script.goals.is_empty() && u.goals.script.pop_own);
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { unlocked: true, ..record(115, -1.0, false, 1) });
        pop_to_bottom(&mut u);
        assert!(u.goals.script.goals.is_empty(), "FUN_00039f00 pops an unlocked record too");
    }

    /// `default`'s priorities of the events the exit tests below ask about (personality.xml: EVT_BASE 3 at 1, EVT_ENEMY_SEEN 4 at
    /// 18, EVT_SOUND_WEAPON_FIRE 48 at 13, EVT_SOUND_ENEMY_NOISE 49 at 10, EVT_SOUND_QUIET_UNIDENTIFIED 52 at 9).
    fn default_table(event: i64) -> Option<f32> {
        match event {
            3 => Some(1.0),
            4 => Some(18.0),
            48 => Some(13.0),
            49 => Some(10.0),
            52 => Some(9.0),
            _ => None,
        }
    }

    /// A started record whose exit event is `event` with filter `filter` (a test goal that holds the character).
    fn exiting(event: i64, filter: u32) -> Record {
        Record { rec: ScriptedGoal { goal: 115, timeout: -1.0, exit_event: event, filter, ..Default::default() }, started: true, ..record(115, -1.0, false, 1) }
    }

    /// The exit test over the brain's heap (FUN_0004c970, #450's acceptance (b)): an exit on EVT_SOUND_ENEMY_NOISE (49 at 10,
    /// h_08267484) isn't reached by what the brain holds at rest (the base goal's 1) nor by a footstep (52 at 9) waiting in
    /// its inbox, and is by a heard shot (48 at 13); the id test (h_fe4bc988) wants the event itself.
    #[test]
    fn a_heard_shot_reaches_an_exit_on_49_and_a_footstep_does_not() {
        let from = Who::Squad(1);
        let mut u = Player::new(3);
        u.goals.script.goals.push(exiting(49, event_filter::FILTER_AT_LEAST));
        assert!(!exit_test(&mut u, &default_table, "test"), "nothing heard");
        alarm::hear(&mut u, 52, alarm::Subject::Contact(from), from);
        assert!(!exit_test(&mut u, &default_table, "test"), "a footstep: 9 under 10");
        alarm::hear(&mut u, 48, alarm::Subject::Contact(from), from);
        assert!(exit_test(&mut u, &default_table, "test"), "a heard shot: 13 over 10");
        // (the id test: the heap holds the footstep, so an exit on 52 with no filter is reached by it alone)
        let mut u = Player::new(3);
        u.goals.script.goals.push(exiting(52, EVENT_FILTER_NONE));
        assert!(!exit_test(&mut u, &default_table, "test"));
        alarm::hear(&mut u, 52, alarm::Subject::Contact(from), from);
        assert!(exit_test(&mut u, &default_table, "test"));
    }

    /// The selection the use reads: a request becomes current in the inventory's update unless an item use
    /// holds the inventory (FUN_0014db60 with +0x1c8 bit 0); `used` keeps the last item used as current.
    #[test]
    fn the_selection_switches_unless_an_item_use_holds_the_inventory() {
        let mut u = Player::new(3);
        assert!(!inventory_held(&u));
        u.goals.script.request = Some((3, 4));
        u.using = Some(0.0);
        assert!(inventory_held(&u));
        u.using = None;
        u.goals.script.used(2, 5);
        assert_eq!(u.goals.script.selected, Some((2, 5)));
    }
}
