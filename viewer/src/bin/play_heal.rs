//! AI squad members heal themselves with the squad's medkits (#329; viewer/docs/squad/heal.md; todo/329-ai-heal:
//! leads.md, spec.md, the takes and their notes.md). Every function cited has a row in viewer/docs/code-map/
//! (ai.md, other.md, characters-and-motion.md, hud.md). A brainless AI squad member's frame runs it from play.rs
//! `update_player` (`frame`), in the AI update's order (FUN_0001afe0): the poll, the hook, the goal machine.
//!
//!  - **The poll** (FUN_0001ab90 at 0x1b173, every command mode, squad brains only, so never the controlled
//!    character, whose brain's AI update doesn't run): a timer (brain+0x378) that, run out, restarts at 0.5 s and
//!    checks `trunc(hp x 100 / max) < <ai h_1a6e5c6e>` (50 on the four: hp under half its maximum), posting
//!    EVT_HEALTH_LOW (5) unless one is queued already. Nothing else holds it back: still under half after a heal,
//!    it posts again at the next check (`poll`). A new brain's timer stands stopped (its constructor FUN_000163f0,
//!    0x1674c-0x1676a) and the poll starts a stopped timer as it does a run-out one, so the first AI frame checks.
//!  - **The draw** (the goal machine, FUN_000377b0 through FUN_0003b750): the mode's personality's entry for event 5
//!    (FOLLOW h_169b2725 GOAL_HEAL_SAFE 39 at 23, WINGMAN h_ea20a17d GOAL_HEAL 20 at 23, GUARD h_155e52d6 39 at 21 with
//!    QG_ALLOW_COMBAT and QG_ALLOW_COVER, MOVE_OUT h_0f69b8b2 GOAL_NOOP with QG_HEAL at 23). The drawn goal ends the
//!    running one first: the follow's end stands a kneeling member up (FOLLOW, WINGMAN); GUARD's idle asks no stand,
//!    so a guard heals kneeling; MOVE_OUT's NOOP ends nothing and QG_HEAL calls the start itself, so the walk goes on
//!    (`machine`).
//!  - **The start** (0x348d0, `start`): the first category-5 stack of the squad's store with **2 or more** (the
//!    80-point Medkit (5, 0) before the 60-point (5, 2)): the AI never spends a stack's last medkit. The member's
//!    selection becomes that stack. A skill whose +0x114 says so (Tex's berserk, Flint's targeting, on) has
//!    GOAL_TOGGLE_COMBAT_SKILL pushed over the heal goal first: GOAL_HEAL_SAFE (class 0) lets it, so the member holds
//!    still through the toggle and the use under it (`Heal::goal`); GOAL_HEAL (class 0x20) refuses any push over
//!    itself, so its start fails (WINGMAN, the menu's Medkit). Else the use is armed (`Heal::pending`) and the goal
//!    pops at once (its update answers 2 with the pending bit set), the follow starting again.
//!  - **The use** (the hook FUN_000481a0 at 0x1b32e, every mode, while armed; FUN_000480f0, `use_step`): the
//!    player's own item use (FUN_00121170) tried every AI frame until it takes, refused while another use is under
//!    way, a gun is in the second hand, the stack is empty, an overlay plays, the 2-frame lock after an overlay
//!    holds, the member is dead, a dodge or a dive (motions that block overlays) plays or is asked, a posture change
//!    plays, its skill says it isn't free, or it isn't hurt (`refusal`). Armed with no stack recorded (a start
//!    refused after the arming), it waits for a selection that never comes.
//!    Taken, the stack's count drops at once, in the squad's one store, and the use_item clip plays (play.rs
//!    `step_player`): the heal, the medkit sound and the "healed" line at its 0a6e8f79, the medkit let go at its
//!    19f8311b (play_pickups.rs `medkit_used`). Armed, the use waits for as long as it's refused: a Squad Command
//!    menu's Medkit to a member at full health heals it at its first damage of any size.
//!  - **The menu's Medkit** (FUN_000c1280 at 0xc156f: GOAL_HEAL pushed in FUN_00024540's mode 2, `order`): the
//!    running goal's end and GOAL_HEAL's start at once, with no health threshold and no order line; accepted or
//!    refused the follow starts again (a kneeling member stands up).
//!
//! **The demo's** (called so where they're made): the 2-frame lock is kept as a time (LOCK_TIME) after the use_item
//! overlay alone; the follow's restart starts the demo's idle over (KNEEL_AFTER and its jitter, play.rs `squad_ai`),
//! where the game draws the idle pause again at once (todo/329 leads Q2, a follow-up: the kneel 0.1-0.3 s after a
//! heal, 4 times in 9 in FOLLOW); the SDM squads' GOAL_ATTACK_SM_GUTTERBALL draw isn't in the demo (struck out, as
//! its refused start would be).
//!
//! **The hand-over** (todo/329 leads, Follow-up 2): nothing runs for the controlled character but its poll's timer
//! (`off_update`); the heal record is left alone, a use under way heals the character it plays on, under the player
//! or not (`taken`, `released`); a death cuts a use (`dead`).
//!
//! Test hooks: `BF_TEST_SQUAD_HP=<who>,<hp>[/<max>],<s>[;...]` sets a squad character's hit points (and maximum)
//! with no hit (`test_hooks`); `BF_HEAL_LOG=1` logs each post, draw, start, toggle push, use (accepted, or refused
//! and why: each reason as it changes), overlay end and pending change, with play_pickups.rs's heal and let-go;
//! `BF_HEAL_LOG=2` each of the poll's checks too; `BF_HEAL_LOG=3` a row a frame for each AI member as well (`watch`).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::personality::{EVT_HEALTH_LOW, GOAL_HEAL, GOAL_HEAL_SAFE, GOAL_NOOP, QG_ALLOW_COMBAT, QG_ALLOW_COVER, QG_HEAL};

use super::ai_triggers::GOAL_ATTACK_SM_GUTTERBALL;
use super::inventory::{item_info, IFSET_GENERIC_HEALING, IG_HEAL};
use super::*;
use brain::Mode;

/// The poll's period (s): FUN_0001ab90 restarts its timer brain+0x378 at 0.5 (0x3f000000 into its +4 and +0xc,
/// 0x1abf2-0x1ac04) each time it has run out. todo/329 take02: 11 posts while the start was refused, 494-514 ms
/// apart on the game's clock, mean 507.
const POLL_PERIOD: f32 = 0.5;

/// The lock after the use_item overlay ends (s): FUN_00117480 sets char+0x225 to 2 and the character's tick counts
/// it down a frame at a time (0x11a81d); FUN_00117210 refuses an item use while it's set. Two of the game's frames
/// (about 33 ms each on the takes' clock), kept as a time so the demo's frame rate doesn't stretch it. take14: a post
/// ~30 ms after overlay 1's end was refused with the lock at 1. (The demo's: the game sets it after any overlay's
/// cut; here only the use_item overlay's end sets it, the one a second heal waits on.)
const LOCK_TIME: f32 = 2.0 / 30.0;

/// The heal's state on a squad member's brain (`Command::heal`): the poll's timer and its event, the heal record
/// (brain+0x890 / +0x892) and the heal goal while its toggle path keeps it on top.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heal {
    /// the poll's timer (brain+0x378): its time left (s), None while it isn't running. A new brain's stands stopped
    /// (the constructor FUN_000163f0 zeroes its times and clears its running bit, 0x1674c-0x1676a) and FUN_0001ab90
    /// starts a stopped timer as it does a run-out one, so the first AI frame checks
    poll: Option<f32>,
    /// EVT_HEALTH_LOW (5) is in the brain's event heap (FUN_000161b0's search): from the post until the event is
    /// consumed (the heal goal's pop, a refused start's drop, MOVE_OUT's NOOP) or the queues are emptied (a mode
    /// change)
    pub queued: bool,
    /// brain+0x890: the stack the start found (None for its -1)
    pub stack: Option<Item>,
    /// that stack's index in category 5 (h_e5f51266: 0 the Medkit, 2 the 60-point one), for the log
    index: i64,
    /// brain+0x892's low 13 bits: its type's heal (h_0a811e94), which the start requires above 0
    pub amount: f32,
    /// brain+0x892 bit 14: the use has started (FUN_000480f0's use_item taken)
    pub started: bool,
    /// brain+0x892 bit 15: the use is pending; the hook tries it every AI frame while it's set
    pub pending: bool,
    /// the heal goal on top of the goal stack while its toggle path keeps it there (`start`): GOAL_TOGGLE_COMBAT_SKILL
    /// pushed over it, then its own update doing the use. Only GOAL_HEAL_SAFE (39) gets here: GOAL_HEAL (20) refuses
    /// the push over itself, and QG_HEAL pushes the toggle over the running goal with no heal goal under it. None
    /// otherwise (the event path's goal pops the frame it's drawn)
    pub goal: Option<i64>,
    /// the use_item overlay was playing at the last AI frame (its end starts the lock)
    overlay: bool,
    /// the lock's time left (s, LOCK_TIME)
    lock: f32,
    /// the use's last refusal logged (BF_HEAL_LOG says each as it changes)
    told: Option<Refusal>,
    /// the queued event waits behind the running goal's own (logged once, as it starts to)
    waits: bool,
}

impl Heal {
    /// A mode change (FUN_00018040: the goal stack and the event queues emptied, play_brain.rs `Command::set_mode`):
    /// the heal goal and its event go. The heal record isn't the goal's (brain+0x890, which only the start, the use
    /// step, QG_HEAL, the snapshot and the constructor write): an armed use stays armed.
    pub fn mode_changed(&mut self) {
        self.goal = None;
        self.queued = false;
    }
}

/// Why the use was refused (FUN_00121170's gate FUN_001210c0, its FUN_00117210 and the item's "can use" 0x147070, in
/// their order; and FUN_000480f0's wait for the selection), for the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    /// the record holds no stack (its index -1: a start that emptied it and refused after the use was armed, as the
    /// menu's Medkit with no stack of 2 or more over an armed use): FUN_000480f0 waits for the selection to show
    /// (5, -1), which it never does, answering 1, so the pending bit stays until a start writes the record again
    NoStack,
    /// the shown selection isn't the stack yet (FUN_000480f0 waits on inv+0x1b8 / +0x1bc)
    Selection,
    /// char+0x7e8: a use under way
    Using,
    /// a gun in the second hand (Tex's berserk)
    SecondGun,
    /// the stack's count is 0 (its test is `> 0`)
    Empty,
    /// an overlay in the slot char+0x214 (a reload, a switch, a throw, a skill's toggle, a weapon pickup, a blade
    /// swing, an alert, a special use: the demo's list), or the skill's overlay filter refusing it (Tex's berserk)
    Overlay,
    /// FUN_00117210: char+0x225, the lock after an overlay (LOCK_TIME)
    Lock,
    /// FUN_00117210: dead
    Dead,
    /// FUN_00117210: the current or queued MOTION has block-overlay (MOTION+0x252 bit 1: FUN_00130c50 packs the motion
    /// record's +0x8d into it at 0x1312b6-0x1312cd, which FUN_001953a0 stores from the `<MOTION>`'s h_0972789f at
    /// 0x1954ab). In the four's sets (common/characters/ms_*.xml): the dodges (MT 15, 16), the dive (13) and the
    /// grenade throw (42) in all four, Hawk's bypass (37-41), Tex's disarm (38-41) and berserk motions (`Sc_w1_bz_*`),
    /// Flint's sniper motions (`Sc_w1_sniper_idle`, `Sc_w1_sn_*`, `Sc_w1_rp_crouch_idle`, `Sc_w1_cr_*`), and Hawk's,
    /// Brutus's and Flint's posture changes (MT_TRANSITION as well). The demo's are the dodge and the dive
    /// (`Action::Dodge`, `Action::Dive`, or one asked: `Player::dodge_request`, `Player::dive_from`); its throws,
    /// bypass and disarm are overlays and specials (`Overlay`), the berserk set is the skill's overlay filter
    /// (`Overlay`), the sniper set the skill's +0x14 (`Skill`)
    BlocksOverlays,
    /// FUN_00117210: the current or queued MOTION is MT_TRANSITION (0x2e, a posture change: `Action::Crouching`,
    /// `Rising`)
    Transition,
    /// FUN_00117210: the skill's +0x14 says it isn't free (Flint's targeting)
    Skill,
    /// 0x147070: not hurt (its "No need to heal" goes to a view, which an AI member hasn't)
    NotHurt,
}

impl Refusal {
    /// The log's words for it.
    fn why(self) -> &'static str {
        match self {
            Refusal::NoStack => "no stack in the record (-1): the selection never shows it, the pending bit stays",
            Refusal::Selection => "the selection isn't the stack yet",
            Refusal::Using => "a use under way (char+0x7e8)",
            Refusal::SecondGun => "a gun in the second hand",
            Refusal::Empty => "the stack is empty",
            Refusal::Overlay => "an overlay plays (char+0x214)",
            Refusal::Lock => "the lock after an overlay (char+0x225)",
            Refusal::Dead => "dead",
            Refusal::BlocksOverlays => "a dodge or a dive plays or is asked (block-overlay)",
            Refusal::Transition => "a posture change (MT_TRANSITION)",
            Refusal::Skill => "the skill says it isn't free",
            Refusal::NotHurt => "not hurt (0x147070)",
        }
    }
}

/// What the start did (0x348d0's result and the bits it set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    /// it returned 0 (why)
    Refused(&'static str),
    /// it returned 1 with the use armed (bit 15)
    Pending,
    /// it returned the toggle push's 1: GOAL_TOGGLE_COMBAT_SKILL over the heal goal, bit 15 clear
    Toggled,
}

/// BF_HEAL_LOG's level: 0 off, 1 the heal's steps, 2 also each of the poll's checks that doesn't post, 3 also a
/// row a frame for each AI member (`watch`).
fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_HEAL_LOG").map_or(0, |v| v.trim().parse::<u8>().unwrap_or(1)))
}

/// Whether BF_HEAL_LOG is set.
fn log_on() -> bool {
    log_level() > 0
}

/// A log line for `u`, at its clock.
fn log(u: &Player, what: std::fmt::Arguments) {
    if log_on() {
        println!("t={:.3} heal {}: {what}", u.sim_time, unit_name(u));
    }
}

/// The poll's share (FUN_0001ab90: `cvttss2si` of hp x 100.0 / max, 0x3a4fec): truncated toward zero, so 49.9%
/// is 49. None for a character without a maximum.
fn share(hp: f32, max: f32) -> Option<i32> {
    (max > 0.0).then(|| (hp * 100.0 / max) as i32)
}

/// Whether the poll posts at `share` against the type's threshold (FUN_0001ab90: it posts when the threshold is
/// above the share, `fcomp` then `test ah, 0x41`): 32 of Hawk's 65 (49%) posts at 50, 33 (50%) doesn't.
fn under(threshold: i64, share: i32) -> bool {
    (threshold as f32) > share as f32
}

/// The low-health poll (FUN_0001ab90) for AI squad member `m`, `dt` after its last AI frame: its timer counted down
/// (a running timer with time left: nothing); stopped or run out, it restarts at POLL_PERIOD and the test runs
/// against `threshold`, the type's `<ai h_1a6e5c6e>` (`TypeAi::low_health`). Under it, EVT_HEALTH_LOW is posted
/// unless one is queued (`Heal::queued`). True when it posts.
fn poll(m: &mut Player, threshold: i64, dt: f32) -> bool {
    if let Some(t) = m.command.heal.poll.as_mut() {
        *t -= dt;
        if *t > 0.0 {
            return false;
        }
    }
    m.command.heal.poll = Some(POLL_PERIOD);
    let Some(share) = share(m.health, m.max_health) else { return false };
    if !under(threshold, share) {
        if log_level() > 1 {
            log(m, format_args!("the poll checks: hp {:.0}/{:.0}, {share}% isn't under {threshold}%", m.health, m.max_health));
        }
        return false;
    }
    if m.command.heal.queued {
        if log_level() > 1 {
            log(m, format_args!("the poll checks: {share}% under {threshold}%, EVT_HEALTH_LOW queued already"));
        }
        return false;
    }
    m.command.heal.queued = true;
    m.command.heal.waits = false;
    log(m, format_args!("EVT_HEALTH_LOW posted: hp {:.0}/{:.0}, {share}% under {threshold}%", m.health, m.max_health));
    true
}

/// The squad store's first healing stack the start takes (0x348d0's walk of category 5, `[inv+0x1b4]+0x58`, from
/// index 0): its count 2 or more (`cmp word [esi+0x1a], 1; jle`, 0x3495d), its type IFSET_GENERIC_HEALING with a
/// heal above 0 (data+0x18). The store is the controlled character's (`store`: the Medkit (5, 0) is its `medkits`,
/// the other category-5 stacks are in its `others`, play_inventory.rs). The stack, its index, its heal.
fn find_stack(store: &Player, game: &Game) -> Option<(Item, i64, f32)> {
    let heal = |kind: u32| game.items.get(&kind).filter(|t| t.function == IFSET_GENERIC_HEALING && t.health > 0.0).map(|t| t.health);
    let mut stacks: Vec<(i64, Item, i64, u32)> = vec![];
    if store.medkit_kind != 0 {
        let index = item_info(game, store.medkit_kind).map_or(0, |i| i.index);
        stacks.push((index, Item::Medkit, store.medkits, store.medkit_kind));
    }
    for c in &store.others {
        if let Some(i) = item_info(game, c.kind).filter(|i| i.group == IG_HEAL) {
            stacks.push((i.index, Item::Other(c.kind), c.count, c.kind));
        }
    }
    // (the category's vector, by index)
    stacks.sort_by_key(|s| s.0);
    stacks.into_iter().find_map(|(index, item, count, kind)| (count >= 2).then(|| heal(kind)).flatten().map(|h| (item, index, h)))
}

/// Whether `m`'s motion set has an OMT_USE_ITEM overlay (type+0x1a8 bit 2, FUN_001314c0), which the start requires:
/// a use_item clip for one of its stances (play.rs `Loaded::use_clips`, the four's `Sc_w1_use_item` /
/// `Sc_w2_use_item`).
fn has_use_item(m: &Player) -> bool {
    m.loaded.as_ref().is_some_and(|l| l.use_clips.iter().any(|c| c.is_some()))
}

/// GOAL_HEAL's start (0x348d0, the goal holder's vtable +0x138; also QG_HEAL's and the menu's) for `m`, the goal on
/// top of its stack `on_top` (GOAL_HEAL or GOAL_HEAL_SAFE; None for QG_HEAL, which pushes nothing): the use_item
/// overlay required; the use's started bit cleared and the record emptied; the store's first healing stack of 2 or
/// more (`find_stack`) recorded with its heal, none refusing; the member's wanted selection made that stack (inv+0x1c0
/// / +0x1c4 by FUN_0014d680, 0x349ef-0x34a02, before the skill's test: it stays when the start fails after). Then
/// the skill's +0x114 (`skills::heal_toggles`): true, the top record's bits 17-19 cleared and GOAL_TOGGLE_COMBAT_SKILL
/// pushed over it in mode 1 (`FUN_00024540(brain, 127, 1, 0, 0, 1.3, 0)`, 0x34a1a-0x34a4b), the start returning the
/// push's answer, the pending bit left clear; FUN_00024540 refuses any push while the record on top is of a class
/// with bit 0x20 (0x24598): GOAL_HEAL's own, so a skill-on member's GOAL_HEAL never heals (todo/329 leads Q1, take15).
/// False, the pending bit set and 1 (0x34a61). `now`: the log's clock.
fn start(m: &mut Player, store: &Player, game: &Game, on_top: Option<i64>, now: f32) -> Start {
    if !has_use_item(m) {
        return Start::Refused("no use_item overlay in its motion set");
    }
    let h = &mut m.command.heal;
    h.started = false;
    h.stack = None;
    h.index = -1;
    let Some((stack, index, amount)) = find_stack(store, game) else { return Start::Refused("no healing stack of 2 or more") };
    (h.stack, h.index, h.amount) = (Some(stack), index, amount);
    m.item = Some(stack);
    if skills::heal_toggles(m) {
        if on_top == Some(GOAL_HEAL) {
            return Start::Refused("its skill is on, and GOAL_HEAL (class 0x20) on top refuses GOAL_TOGGLE_COMBAT_SKILL's push");
        }
        if !orders::toggle_ability(m, now) {
            return Start::Refused("its skill is on, and GOAL_TOGGLE_COMBAT_SKILL refused");
        }
        return Start::Toggled;
    }
    m.command.heal.pending = true;
    Start::Pending
}

/// The running goal's end as a heal goal is drawn over it (FUN_0003b750) or the menu pushes its own (FUN_00024540's
/// mode 2, FUN_00022f70), and its start again as that goal pops or is refused (FUN_000377b0 at 0x37d85, FUN_0001d470
/// with the goal table's start: the follow's record keeps its bits 17-19), by `m`'s mode:
///  - FOLLOW and WINGMAN, the follow (FUN_00020a10, then FUN_000208e0): its route reset, the posture asked to stand
///    (0x3f0e0 with 0), its claimed point released, and its start: state 2, a 0.3 s stand (play_follow.rs
///    `Follow::restart`; take08's Hawk slid ~0.4 m to a stop). The demo's idle starts over with it (`still_time`:
///    the kneel KNEEL_AFTER and a jitter on, play.rs `squad_ai`), where the game draws the idle pause again at
///    once (todo/329 leads Q2: a follow-up);
///  - GUARD, GOAL_IDLE_VARY (0x27ea0 -> 0x27460): no stand asked, its only pause PAUSE_CROUCH again, so a kneeling
///    guard stays down (take07): nothing changes;
///  - MOVE_OUT, the walk: its route made again (the demo's guess: GOAL_MOVE_OUT's end isn't read; its start 0x45d00
///    plans the route to its point).
fn restart_goal(m: &mut Player) {
    match m.command.mode {
        Mode::Guard => {}
        Mode::MoveOut => m.router.stale = true,
        _ => {
            m.router.stale = true;
            m.follow.restart();
            m.crouch_wanted = false;
            m.still_time = 0.0;
            m.idle_pause = 0;
            m.idle_left = 0.0;
        }
    }
}

/// Whether a goal of class 0x20 ("uninterruptible") runs on `m`: a dodge (GOAL_DODGE, class 0x30) or a dive
/// (GOAL_DIVE), asked or playing (`blocking_motion`, `blocking_motion_asked`: the demo has no goal record for
/// either, so their motions stand for them). The goal machine takes no event over one (the event stays queued), and
/// FUN_00024540 refuses a push over one (0x2456e-0x245ad: the menu's Medkit is refused before it ends anything).
/// THROW_GRENADE, STUN and KNOCKDOWN are the others, none of them a squad member's in the demo.
fn uninterruptible(m: &Player) -> bool {
    blocking_motion(m) || blocking_motion_asked(m)
}

/// One AI frame of the heal for AI squad member `m` (play.rs `update_player`, before its command's other events and
/// its goal), `dt` after the last: in the AI update's order (FUN_0001afe0) the poll (0x1b173), the hook (0x1b32e) and
/// the goal machine's part (0x1b365, `machine`: only with `goals`, false while a script holds the member, whose brain
/// runs no goal machine in mode 7, 0x1b36c; the poll still posts then and the hook still uses). `store`: the
/// controlled character, who holds the squad's store (play_inventory.rs). Nothing while the game's clock stands (a
/// menu: the AI doesn't run under a pause).
pub fn frame(m: &mut Player, store: &mut Player, game: &Game, dt: f32, goals: bool) {
    if dt <= 0.0 || m.dead {
        return;
    }
    // (the lock: set as the use_item overlay ends, counted down after; the demo's, see LOCK_TIME)
    let playing = m.using.is_some() && !m.use_face;
    let h = &mut m.command.heal;
    if h.overlay && !playing {
        h.lock = LOCK_TIME;
    } else {
        h.lock = (h.lock - dt).max(0.0);
    }
    h.overlay = playing;
    let threshold = game.character_type(m.kind).map_or(0, |t| t.ai.low_health);
    poll(m, threshold, dt);
    hook(m, store);
    if goals {
        machine(m, store, game);
    }
    if log_level() > 2 {
        watch(m, store, game);
    }
}

/// BF_HEAL_LOG=3: a row a frame for `m` after its AI frame, the takes' watch log's (todo/329 notes.md): its hit
/// points, its action and gait, where it is and how fast it moves, the use (its time, the medkit in the hand), the
/// record's bits, the heal goal, the lock, the selection and the store's two healing stacks.
fn watch(m: &Player, store: &Player, game: &Game) {
    let h = &m.command.heal;
    let medkit60 = store.others.iter().find(|c| item_info(game, c.kind).is_some_and(|i| i.group == IG_HEAL)).map(|c| c.count);
    log(m, format_args!("watch: hp {:.0}/{:.0} {:?} {:?} at ({:.2}, {:.2}) speed {:.2} | use {:?} hand {} | rec {} P {} S {} goal {:?} queued {} lock {:.3} | sel {:?} | store {} / {:?}",
                        m.health, m.max_health, m.action, m.gait, m.position.x, m.position.z, m.last_velocity.xz().length(), m.using.map(|t| (t * 1000.0).round() / 1000.0),
                        m.item_in_hand as u8, h.index, h.pending as u8, h.started as u8, h.goal, h.queued as u8, h.lock, m.item, store.medkits, medkit60));
}

/// The medkit hook (FUN_000481a0, the AI update at 0x1b32e, every mode): while the use is pending, the use step
/// (FUN_000480f0); done, the pending bit clears.
fn hook(m: &mut Player, store: &mut Player) {
    if !m.command.heal.pending {
        return;
    }
    if use_step(m, store) {
        m.command.heal.pending = false;
        log(m, format_args!("the use_item overlay is over: the use is done, pending cleared"));
    }
}

/// FUN_000480f0, the use step (from the hook while pending; from the heal goal's update on its toggle path): until
/// the use has started, it waits for the stack's selection shown and tries the item use (`refusal`), taking it
/// (`accept`: bit 14 set) or not (bit 14 cleared), running either way, so a refused use is tried again next frame
/// with no limit (0x4814c-0x48173); started, it runs while the overlay slot holds the USE_ITEM overlay
/// (`Player::using`), then is done (0x48176-0x4818e). True when done. A record with no stack (index -1: a start
/// that emptied it and refused, the menu's Medkit over an armed use) waits like a selection that isn't shown, so
/// the pending bit stays (`Refusal::NoStack`).
fn use_step(m: &mut Player, store: &mut Player) -> bool {
    let h = m.command.heal;
    if h.started {
        return !(m.using.is_some() && !m.use_face);
    }
    let taken = match h.stack {
        None => Err(Refusal::NoStack),
        Some(stack) if m.item != Some(stack) => Err(Refusal::Selection),
        Some(stack) => refusal(m, store, stack).map_or(Ok(stack), Err),
    };
    match taken {
        Err(r) => {
            m.command.heal.started = false;
            if m.command.heal.told != Some(r) {
                m.command.heal.told = Some(r);
                log(m, format_args!("the use refused: {}", r.why()));
            }
        }
        Ok(stack) => {
            accept(m, store, stack);
            m.command.heal.started = true;
            m.command.heal.told = None;
        }
    }
    false
}

/// Whether `m` plays a MOTION with block-overlay (`Refusal::BlocksOverlays`): a dodge or a dive. The squad's weapon poll asks it
/// too (play_gun_poll.rs, #931: the same FUN_00117210).
pub(super) fn blocking_motion(m: &Player) -> bool {
    matches!(m.action, Action::Dodge { .. } | Action::Dive)
}

/// Whether `m` has a MOTION with block-overlay asked, not yet playing: a dodge its brain chose (play_squad_hit.rs,
/// `Player::dodge_request`) or a dive from a grenade that landed close (play_grenade.rs, `Player::dive_from`).
pub(super) fn blocking_motion_asked(m: &Player) -> bool {
    m.dodge_request.is_some() || m.dive_from.is_some()
}

/// Why the item use of `stack` (FUN_00121170 for an IOU_USE_IN_HAND item) is refused for `m` now, the squad's store
/// held by `store`: FUN_001210c0's tests in order (a use under way, a gun in the second hand, the stack's count above
/// 0), then FUN_00117210's (0x117210-0x11726b): the overlay slot char+0x214 empty, the lock char+0x225 clear, alive
/// (+0x70 bit 0), the current MOTION (char+0x1fc) and then the queued one (+0x200) each neither with block-overlay
/// (+0x252 bit 1) nor MT_TRANSITION (0x2e), the skill's +0x14; then the healing set's "can use" 0x147070 (hurt).
/// None when it's taken.
fn refusal(m: &Player, store: &Player, stack: Item) -> Option<Refusal> {
    let busy = m.reloading.is_some() || m.switching.is_some() || m.throwing.is_some() || m.skill.toggling.is_some() || m.gun_use.is_some()
        || m.blade.is_some() || m.special.is_some() || m.goals.alert.overlay().is_some() || skills::overlays_blocked(m);
    if m.using.is_some() {
        Some(Refusal::Using)
    } else if m.second.is_some() {
        Some(Refusal::SecondGun)
    } else if item_count(store, stack) <= 0 {
        Some(Refusal::Empty)
    } else if busy {
        Some(Refusal::Overlay)
    } else if m.command.heal.lock > 0.0 {
        Some(Refusal::Lock)
    } else if m.dead {
        Some(Refusal::Dead)
    } else if blocking_motion(m) {
        Some(Refusal::BlocksOverlays)
    } else if matches!(m.action, Action::Crouching | Action::Rising) {
        Some(Refusal::Transition)
    } else if blocking_motion_asked(m) {
        Some(Refusal::BlocksOverlays)
    } else if !skills::lets_act(m) {
        Some(Refusal::Skill)
    } else if m.health >= m.max_health {
        Some(Refusal::NotHurt)
    } else {
        None
    }
}

/// The item use taken (FUN_00121170's IOU_USE_IN_HAND case, 0x12155d-0x12159f): the use_item overlay queued (the
/// clip `step_player` plays: `Player::using`), the item into the hand holder and the stack's count down at once in
/// the squad's store (FUN_0014abc0; take01: Medkit 3 -> 2 in the use's frame, not at the heal), then the skill's
/// +0x104 (Hawk's 5 stamina while stealthed, `skills::used_item`; GOAL_HEAL doesn't switch her stealth off).
fn accept(m: &mut Player, store: &mut Player, stack: Item) {
    m.using = Some(0.0);
    m.use_face = false;
    m.use_stack = stack;
    match stack {
        Item::Other(k) => {
            if let Some(c) = store.others.iter_mut().find(|c| c.kind == k) {
                c.count -= 1;
            }
        }
        _ => store.medkits -= 1,
    }
    skills::used_item(m, skills::IOU_USE_IN_HAND);
    log(m, format_args!("the use taken: stack (5, {}) {} -> {}, hp {:.0}/{:.0}; the heal waits for the clip's 0a6e8f79", m.command.heal.index,
                        item_count(store, stack) + 1, item_count(store, stack), m.health, m.max_health));
}

/// The goal machine's part of the heal for `m` (FUN_000377b0), after the hook: GOAL_TOGGLE_COMBAT_SKILL on top runs
/// alone and takes no event (its pushed record has +0x88 bit 13: play_orders.rs `toggle_goal`); the heal goal on top
/// (its toggle path) runs its update (0x34a80: done at once while pending, else the use step) and pops when done,
/// its event consumed (FUN_000230d0 at 0x379ae) and the goal under it started again; else a queued EVT_HEALTH_LOW is
/// taken, unless a dodge or a dive runs (`uninterruptible`), through the mode's personality (`draw`).
fn machine(m: &mut Player, store: &mut Player, game: &Game) {
    if m.command.toggle.is_some() {
        return;
    }
    if let Some(goal) = m.command.heal.goal {
        let done = m.command.heal.pending || use_step(m, store);
        if done {
            m.command.heal.goal = None;
            m.command.heal.queued = false;
            restart_goal(m);
            log(m, format_args!("goal {goal} done: popped, EVT_HEALTH_LOW consumed, {} starts again", base_name(m)));
        }
        return;
    }
    if m.command.heal.queued && !uninterruptible(m) {
        draw(m, store, game);
    }
}

/// The goal under the heal's, for the log.
fn base_name(m: &Player) -> &'static str {
    match m.command.mode {
        Mode::Guard => "GOAL_IDLE_VARY",
        Mode::MoveOut => "GOAL_MOVE_OUT",
        _ => "the follow",
    }
}

/// EVT_HEALTH_LOW taken through `m`'s mode's personality (play_orders.rs `personality_of`; FUN_0003b750): no entry
/// (none, or off) drops it; one that doesn't rank above the running goal's own event (play_squad_hit.rs `floor`)
/// leaves it queued behind that one, as the event heap's front is taken (todo/329 leads). The entry's quick goals as it's taken
/// (FUN_0003a4a0: GUARD's allow_combat for 10 s and allow_cover, take07's a0 -> a3 at the draw). Its goal: GOAL_NOOP
/// (MOVE_OUT's) consumes the event, its QG_HEAL calling the start itself, the pending bit set when it takes (0x3a524)
/// and cleared when it refuses (0x3a534), nothing pushed and nothing ended (take12: g72 throughout); GOAL_HEAL or
/// GOAL_HEAL_SAFE is pushed and started (`start`) over the running goal, ended first: refused, the snapshot made
/// before the end is restored and the event dropped, so nothing shows (take02: 11 refused draws, no clip, no
/// posture change); taken, its update answers done at once with the pending bit set (the use left to the hook,
/// from the next frame), it pops and the goal under it starts again (`restart_goal`); on its toggle path it stays on
/// top (`Heal::goal`), its event queued, until its own use step is done. The SDM squads' GOAL_ATTACK_SM_GUTTERBALL
/// (h_f1f9fd24's 1 in 5) isn't in the demo: struck out, as its start refuses without the store's (3, 4) Roller stack.
fn draw(m: &mut Player, store: &mut Player, game: &Game) {
    let p = orders::personality_of(m, game);
    let now = m.sim_time;
    let Some(entry) = game.personality_entry(p, EVT_HEALTH_LOW).filter(|e| e.priority > 0.0) else {
        m.command.heal.queued = false;
        log(m, format_args!("EVT_HEALTH_LOW dropped: personality h_{p:08x} ({}) has no entry for it", m.command.mode.name()));
        return;
    };
    if !squad_hit::taken(entry, squad_hit::floor(m)) {
        // (it waits behind the running goal's own event, which stays at the heap's front: todo/329 leads, "what can
        // come first". In the personalities that is GUARD's 21 behind the grenade throw's EVT_TGT_IN_GROUP 21.75 and
        // EVT_TGT_ENTRENCHED 21.5, and every mode's behind EVT_GRENADE_NEAR's 28 and event 93's 27 (none in MOVE_OUT);
        // the fight's EVT_ENEMY_SEEN 18 and the damage events' 20-20.3 rank under every heal entry. Of those goals
        // the demo squad has the dive alone, which `uninterruptible` holds the event behind, so with play_squad_hit.rs's
        // floors (the fight's 18, a turret's 18.5) the event is always taken here)
        if !m.command.heal.waits {
            m.command.heal.waits = true;
            log(m, format_args!("EVT_HEALTH_LOW waits: its {} doesn't rank above the running goal's {}", entry.priority, squad_hit::floor(m)));
        }
        return;
    }
    m.command.heal.waits = false;
    let allow = m.command.allow;
    if entry.has_quick(QG_ALLOW_COMBAT) {
        m.command.grant_combat();
    }
    if entry.has_quick(QG_ALLOW_COVER) {
        m.command.allow_cover();
    }
    // (the roll only where a choice is left: every squad entry has one goal once GUTTERBALL is struck out)
    let out = [GOAL_ATTACK_SM_GUTTERBALL];
    let roll = if entry.goals.iter().filter(|g| !out.contains(&g.0)).count() > 1 { m.unit() } else { 0.0 };
    let goal = entry.draw(roll, &out);
    match goal {
        Some(goal @ (GOAL_HEAL | GOAL_HEAL_SAFE)) => {
            // (the snapshot FUN_0003b750 makes before the running goal's end: FUN_00048360's copy of brain+0x890..+0x898)
            let snapshot = m.command.heal;
            let s = start(m, store, game, Some(goal), now);
            match s {
                Start::Refused(why) => {
                    // (FUN_00048da0 puts it back; the selection, on the inventory, stays)
                    let h = &mut m.command.heal;
                    (h.stack, h.index, h.amount, h.started, h.pending) = (snapshot.stack, snapshot.index, snapshot.amount, snapshot.started, snapshot.pending);
                    h.queued = false;
                    log(m, format_args!("goal {goal} drawn (h_{p:08x}, {}, allow {allow:x} -> {:x}): its start refused ({why}): the event dropped, nothing changes",
                                        m.command.mode.name(), m.command.allow));
                }
                Start::Pending => {
                    m.command.heal.queued = false;
                    restart_goal(m);
                    log(m, format_args!("goal {goal} drawn (h_{p:08x}, {}, allow {allow:x} -> {:x}): its start takes stack (5, {}) for {:.0}, pending set; it pops, {} starts again",
                                        m.command.mode.name(), m.command.allow, m.command.heal.index, m.command.heal.amount, base_name(m)));
                }
                Start::Toggled => {
                    m.command.heal.goal = Some(goal);
                    restart_goal(m);
                    log(m, format_args!("goal {goal} drawn (h_{p:08x}, {}, allow {allow:x} -> {:x}): its start takes stack (5, {}) for {:.0} and pushes GOAL_TOGGLE_COMBAT_SKILL over it",
                                        m.command.mode.name(), m.command.allow, m.command.heal.index, m.command.heal.amount));
                }
            }
        }
        _ => {
            m.command.heal.queued = false;
            if entry.has_quick(QG_HEAL) {
                let s = start(m, store, game, None, now);
                m.command.heal.pending = !matches!(s, Start::Refused(_));
                log(m, format_args!("{} drawn with QG_HEAL (h_{p:08x}, {}): {}", if goal == Some(GOAL_NOOP) { "GOAL_NOOP" } else { "no goal" }, m.command.mode.name(),
                                    match s {
                                        Start::Refused(why) => format!("the start refused ({why}), pending cleared"),
                                        Start::Pending => format!("the start takes stack (5, {}) for {:.0}, pending set", m.command.heal.index, m.command.heal.amount),
                                        Start::Toggled => format!("the start takes stack (5, {}) for {:.0} and pushes GOAL_TOGGLE_COMBAT_SKILL, pending set",
                                                                  m.command.heal.index, m.command.heal.amount),
                                    }));
            } else {
                log(m, format_args!("EVT_HEALTH_LOW drew {goal:?} (h_{p:08x}, {}): nothing", m.command.mode.name()));
            }
        }
    }
}

/// Whether the heal goal is on top of `m`'s goal stack (its toggle path: `Heal::goal`), with no GOAL_TOGGLE_COMBAT_SKILL
/// over it: it neither moves nor fires, so the member holds where it is (play_orders.rs `think`, `hold`), kneeling
/// still if it knelt (take13: Tex still for ~2.2 s through the toggle and the use).
pub fn holds(m: &Player) -> bool {
    m.command.heal.goal.is_some() && m.command.toggle.is_none()
}

/// The Squad Command menu's Medkit to AI member `u` (FUN_000c1280 at 0xc156f: `FUN_00024540(brain, 20, 2, 0, 0, -1.0,
/// 0)`), the game paused under the menu (the AI runs again as it closes), the squad's store held by `store`: refused
/// at once, with nothing ended, while a goal of class 0x20 runs (`uninterruptible`: 0x2456e-0x245ad); else, in mode 2,
/// the running goal's end and GOAL_HEAL's start (`start`) with no health threshold and no order line (the flag at
/// [esp+0x2b] cleared: the line after the loop is for orders 0-3). Taken, the use is armed (at full health it stays
/// armed, the use refused as not hurt, until the first damage: take03); refused (no stack of 2 or more, take10; a skill
/// on, take15: GOAL_HEAL can't push the toggle over itself, the selection made the stack all the same), the record is
/// popped. Either way the goal under it starts again (`restart_goal`: the follow ended and started, twice for a
/// refusal, which shows as once; take10's kneeling Hawk stood up). The dead and those out of the world take none (the
/// selection refuses them). True when the use is armed. Its log lines carry the member's game clock (`sim_time`,
/// held while the menu is open) like the rest of BF_HEAL_LOG, where the menu's own lines carry the menu's clock.
pub fn order(u: &mut Player, store: &mut Player, game: &Game) -> bool {
    if u.dead || u.absent || !u.in_squad() {
        return false;
    }
    let now = u.sim_time;
    if uninterruptible(u) {
        if log_on() {
            println!("t={now:.3} heal {}: the menu's Medkit refused: a dodge or a dive runs (class 0x20), nothing ended", unit_name(u));
        }
        return false;
    }
    let s = start(u, store, game, Some(GOAL_HEAL), now);
    restart_goal(u);
    if log_on() {
        let what = match s {
            Start::Refused(why) => format!("GOAL_HEAL's start refused ({why}), the record popped; {} starts again", base_name(u)),
            _ => format!("GOAL_HEAL takes stack (5, {}) for {:.0}, pending set (hp {:.0}/{:.0}); it pops as the game runs again, {} starts again",
                         u.command.heal.index, u.command.heal.amount, u.health, u.max_health, base_name(u)),
        };
        println!("t={now:.3} heal {}: the menu's Medkit: {what}; selection {:?}", unit_name(u), u.item);
    }
    s == Start::Pending
}

/// Control passed to `u` (play_orders.rs `taken`, FUN_0008a720 -> FUN_00018150: the taken brain's goals popped): the
/// heal goal goes. Nothing on the hand-over's path writes the heal record (todo/329 leads, Follow-up 2 answer 3):
/// under the player the brain is off, so the hook doesn't run and the pending and started bits stay as they were,
/// and a use under way plays on and heals the character, the player's now (play_pickups.rs `medkit_used`).
pub fn taken(u: &mut Player) {
    u.command.heal.goal = None;
}

/// Control left `u` (play_orders.rs `released`; FUN_00018150's first part resets the goals and the event list of the
/// brain let go, 0x1817b-0x18197): no heal goal, no EVT_HEALTH_LOW queued from before. The record stays: at its first
/// AI frame a use that started has its pending bit cleared once the overlay is over, and one armed but not started
/// waits for the stack's selection, which the hand-over replaced with the old character's (FUN_000c8fa0), so it lies
/// dormant until a start makes the record and the selection again (answer 3).
pub fn released(u: &mut Player) {
    u.command.heal.goal = None;
    u.command.heal.queued = false;
}

/// The brain's off update for the controlled character `u` (0x1a220, while the player has it: 0x1a28e-0x1a29b ticks
/// the brain's timer list, for a living squad member), `dt` on: the poll's timer runs down, so the member the player
/// leaves checks on its first AI frame. Nothing else of the heal runs under the player: no poll, no hook, no draw
/// (answer 1: the poll's one caller is the AI update; the damage handler's post skips squad brains).
pub fn off_update(u: &mut Player, dt: f32) {
    if u.dead {
        return;
    }
    if let Some(t) = u.command.heal.poll.as_mut() {
        *t -= dt;
    }
}

/// A dead squad member (play.rs `update_player`, whose AI and step pass the dead over): the set dead FUN_00112830 cuts
/// both overlay slots at once (FUN_00117480, 0x1128be-0x1128d9), so a use under way ends there, with no heal if its
/// 0a6e8f79 hadn't come (the medkit spent at its start) and nothing in the hand. The record stays, unread: the AI
/// update returns before the poll and the hook for the dead (0x1b021-0x1b058; answer 5).
pub fn dead(u: &mut Player) {
    if u.using.take().is_some() {
        u.item_in_hand = false;
        u.item_used = false;
        u.item_let_go = false;
        log(u, format_args!("dead: its use cut"));
    }
}

/// BF_TEST_SQUAD_HP's entries done on this map, a bit each (`test_hooks`); emptied as a map starts (`new_map`).
static DONE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A map starts (play.rs `begin_play`): BF_TEST_SQUAD_HP's entries run again, on the new map's clock.
pub fn new_map() {
    DONE.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// BF_TEST_SQUAD_HP=<who>,<hp>[/<max>],<s>[;...]: at <s> s of the controlled character's clock, squad character
/// <who> (its name, brutus / flint / hawk / tex, or its number 0-3; the controlled one too) has its hit points set to
/// <hp> (and its maximum to <max>), with no hit: no damage event, no hurt line, no reaction (the takes' `!hp`, todo/329
/// notes.md). Each entry once a map (`new_map`). From play.rs `update_player`, before the characters step.
pub fn test_hooks(player: &mut Player, squad: &mut [Player]) {
    let Ok(v) = std::env::var("BF_TEST_SQUAD_HP") else { return };
    let t = player.sim_time;
    for (n, entry) in v.split(';').map(str::trim).filter(|e| !e.is_empty()).enumerate().take(64) {
        let bit = 1u64 << n;
        if DONE.load(std::sync::atomic::Ordering::Relaxed) & bit != 0 {
            continue;
        }
        let mut it = entry.split(',').map(str::trim);
        let who = it.next().and_then(|c| c.parse::<usize>().ok().or_else(|| CHARACTERS.iter().position(|x| !x.is_empty() && x.eq_ignore_ascii_case(c))));
        let (hp, max) = match it.next().map(|v| v.split_once('/').map_or((v, None), |(a, b)| (a, Some(b)))) {
            Some((a, b)) => (a.trim().parse::<f32>().ok(), b.and_then(|b| b.trim().parse::<f32>().ok())),
            None => (None, None),
        };
        let at = it.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
        let (Some(c), Some(hp)) = (who, hp) else {
            if DONE.fetch_or(bit, std::sync::atomic::Ordering::Relaxed) & bit == 0 {
                println!("BF_TEST_SQUAD_HP: \"{entry}\" isn't <who>,<hp>[/<max>],<s>: skipped");
            }
            continue;
        };
        if t < at {
            continue;
        }
        DONE.fetch_or(bit, std::sync::atomic::Ordering::Relaxed);
        let u = if player.character == c && player.in_squad() { Some(&mut *player) } else { squad.iter_mut().find(|m| m.character == c && m.in_squad()) };
        let Some(u) = u.filter(|u| !u.dead) else { continue };
        if let Some(max) = max.filter(|&x| x > 0.0) {
            u.max_health = max;
        }
        u.health = hp.clamp(0.0, u.max_health);
        if log_on() {
            println!("t={t:.3} heal {}: BF_TEST_SQUAD_HP sets hp {:.0}/{:.0} ({}%)", unit_name(u), u.health, u.max_health,
                     share(u.health, u.max_health).unwrap_or(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The poll's test (FUN_0001ab90): the truncated share against the threshold, strictly under; Hawk (65) posts at
    /// 32, not at 33; Tex (115) at 57, not at 58; Brutus (105) at 52, not 53; Flint (90) at 44, not 45 (spec 2).
    #[test]
    fn the_poll_posts_under_half() {
        for (max, last) in [(65.0, 32.0), (115.0, 57.0), (105.0, 52.0), (90.0, 44.0)] {
            assert!(under(50, share(last, max).unwrap()), "{last}/{max}");
            assert!(!under(50, share(last + 1.0, max).unwrap()), "{}/{max}", last + 1.0);
        }
        // exactly half, and a fraction under it (49.9% truncates to 49)
        assert!(!under(50, share(50.0, 100.0).unwrap()));
        assert!(under(50, share(49.9, 100.0).unwrap()));
        // a type without the setting never posts; no maximum, no share
        assert!(!under(0, 0));
        assert_eq!(share(10.0, 0.0), None);
    }

    /// The poll's rhythm (`poll`): a new brain's stopped timer checks at the first AI frame, then every POLL_PERIOD of
    /// AI frames (8 of the capture's 1/15 s steps: the countdown reaches 0 on the eighth); no second post while one is
    /// queued, and none at half health or more.
    #[test]
    fn the_poll_checks_every_half_second() {
        let dt = 1.0 / 15.0;
        let mut m = Player::new(2);
        (m.health, m.max_health) = (20.0, 65.0);
        // each post taken at once (the event consumed): a post at every check
        let posts: Vec<usize> = (0..40).filter(|_| {
            let posted = poll(&mut m, 50, dt);
            m.command.heal.queued = false;
            posted
        }).collect();
        assert_eq!(posts, vec![0, 8, 16, 24, 32]);
        // the event left queued: the first check posts, the others find it queued
        let mut m = Player::new(2);
        (m.health, m.max_health) = (20.0, 65.0);
        assert_eq!((0..40).filter(|_| poll(&mut m, 50, dt)).count(), 1);
        // 33 of 65 (50%) isn't under 50: checks, no post
        let mut m = Player::new(2);
        (m.health, m.max_health) = (33.0, 65.0);
        assert_eq!((0..40).filter(|_| poll(&mut m, 50, dt)).count(), 0);
        assert!(m.command.heal.poll.is_some());
    }

    /// The lock and the capture's step: two of the game's frames are one 1/15 s step exactly, so the lock refuses the
    /// use at the frame the overlay's end is seen and not at the next.
    #[test]
    fn the_lock_is_one_capture_step() {
        let dt: f32 = 1.0 / 15.0;
        assert!(LOCK_TIME > 0.0);
        assert!((LOCK_TIME - dt).max(0.0) <= 0.0);
    }
}
