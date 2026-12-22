//! GOAL_ATTACK_VARY's behaviours (#385, part C of #26; viewer/docs/brain/vary.md "ATTACK_VARY's
//! behaviours"): what ATTACK_VARY (8), and GOAL_DEBUG1's (120) ATTACK_VARY half, do once their
//! approach has stopped: the update FUN_0002d710's states 2 and 5-10, the draws FUN_0002ce60 /
//! FUN_0002cd20 / FUN_0002ced0, and the attack check's burst gate FUN_00024950 that drives them.
//! Every function cited is in viewer/docs/code-map/ai.md, "AI"; the reading is
//! todo/26-enemy-behaviour/leads.md §4, corrected where the code says otherwise (vary.md lists the
//! corrections).
//!
//!  - **The burst gate** (#569; FUN_00024950, the attack check FUN_00024f80's reason 6, `burst_gate`, `fires`): every AI
//!    character's fire goes through it, once its check gets past reasons 1, 2, 0 (the skill's hold), 4 (the muzzle
//!    corridor) and 5 (allow_combat); a refusal lowers the gun (char+0x7dc = 0, 0x25138) and holds its fire. By its
//!    branches, in order: a squad brain (brain+0x3c4 bit 8: a type with h_e78efbb2) in GUARD (mode 3) fires, the timers
//!    as they are; the goals 5, 7, 14, 15 and 43 (HIDE, ATTACK, ATTACK_GUARD, ATTACK_GUARD_AND_COVER, ATTACK_GUARD_CROUCH:
//!    the byte table 0x24aac) fire with the target strictly within 60 m (3600.0 at [0x3a5294] on the squared 3D distance
//!    root node to root node), the timers as they are; ATTACK_COVER and DEBUG1's cover half run the cover branch; every
//!    other goal, and those five beyond 60 m, the timer branch, below. Before #569 every goal but ATTACK_VARY fired in
//!    play.rs `ai_fire`'s random bursts of Reloaded's own, and ATTACK_VARY had them inside its windows. Reloaded's squad
//!    runs no attack goals (play_orders.rs runs its follow, hold and walk by mode), so it asks the gate by the goal its
//!    mode's EVT_ENEMY_SEEN entry would draw (`stand_in`, Reloaded's own: Stand Ground's 15, always; Move To's
//!    ATTACK_MOVE_OUT, the type's own 3 s / 2 s; Cover Me's ATTACK_VARY and Fire At Will's DEBUG1 vary half, their
//!    windows drawn from the mode's EVT_ATTACK_DATA_FIRE_TRUE with no behaviour played, every pause the type's 2 s);
//!    the hummer's riders, the game having none, ask the timer branch on the type's values whatever their mode
//!    (`rider_fires`, the product owner's decision of 2026-12-20).
//!  - **The fire and pause timers** (brain+0x398 and +0x3a8, two brain timers of vtable 0x3a4024;
//!    `Vary::fire`, `Vary::pause`). In ATTACK_COVER (and DEBUG1's cover half) the gate sets the fire timer to the
//!    type's h_03a79b6a (2 s on the Red Hand and the mutants), stops the pause timer and fires
//!    (its cover branch); ATTACK_FALLBACK's update sets the fire timer to 1 s and stops the pause timer
//!    every frame (`falling_back`); in the timer branch (ATTACK_VARY among them) the gate counts the fire timer down by the frame's
//!    time and fires while it runs, and when it runs out stops it and starts the pause timer at the
//!    type's h_11300061 (2 s). **The AI update counts the pause timer down** every frame
//!    before the goals run, whatever the goal (FUN_000126f0 at 0x1b258, `Vary::ai_step`; the timer is
//!    handed to it as brain+0x398 + 0x10, which is why the first reading of the timer's writers missed
//!    it): once it has run out it is stopped and the fire timer started at the type's h_03a79b6a, so a
//!    pause lasts its seconds and the fire comes back by itself (todo/385-vary-stand: a write
//!    watchpoint on brain+0x3ac hit the tick from 0x1b25d, and every watch shows the pause counting
//!    down and the fire timer at 2.00 when it ends). The brain's init starts the pause timer at
//!    h_03a79b6a (FUN_00016ff0 at 0x1751e, `Vary::ready`), so 2 s after its spawn the fire timer runs
//!    and a fight's first draw is a fire one (take01: CROUCH, fire-true). The gate alone counts the
//!    fire timer down: while the attack check refuses before it (its reason 4, the muzzle line blocked)
//!    the fire timer stands still and nothing is due, the one hold the takes show (take01 11.6-15.2 s,
//!    take02 8.8-13.5 s), which EVT_SHOT_BLOCKAGE ends 3.75 s on (play_goals.rs `fight`).
//!  - **The draw** (FUN_0002ce60, `due`): with no fire behaviour held (brain+0x4ec 0) and the fire
//!    timer running, EVT_ATTACK_DATA_FIRE_TRUE (61) is due (the fire-false behaviour dropped); else
//!    with no pause behaviour held (+0x4f0 0) and the pause timer running, EVT_ATTACK_DATA_FIRE_FALSE
//!    (62) (the fire behaviour dropped). The set-up (FUN_0002ced0 with FUN_0002cd20, `set_up`): the
//!    personality's entry for the event, its goals drawn by weight (FUN_00054c40), the drawn goal's
//!    seconds (the entry's quick goal h_ed46a645 for it, FUN_0003a920) into the timer that runs, the
//!    character stood up; then the goal's start, and one that refuses is struck out and the draw made
//!    again, down to the entry's first weight-0 goal (FUN_00054c40's fallback, `EventEntry::draw`; #569).
//!    With nothing left the draw answers 0, STAND_STILL, and FUN_0003a920 asked for goal 0 gives the
//!    entry's first quick goal's seconds (#569: until then the last goal's stayed; take01's fire-false
//!    STAND of 1 s at 47.1 s is `default`'s first, DODGE_SHORT's 1 s). `default`'s, which every enemy's personality
//!    inherits: FIRE_TRUE STAND_STILL 2 (2 s), CROUCH 1 (5 s), RUN_LATERAL 3 (4 s); FIRE_FALSE
//!    DODGE_SHORT 2 (1 s), RUN_LATERAL 2 (2 s). So an enemy fires for the 2, 5 or 4 s its fire
//!    behaviour runs, standing, crouched or strafing, holds fire through the 1 or 2 s of its pause
//!    behaviour, a short dodge or a strafe, and fires again when the pause runs out (the fire timer at
//!    h_03a79b6a, then the fire draw's seconds): take01's cycle, CROUCH 5 s, DODGE_SHORT 1 s, STAND 2
//!    s, ... (A dodge whose motion ends before its pause does starts the fire timer at 1 s, 0x2d9ce.)
//!  - **The behaviours** (the goal record's +0x94 is the pace: 3 a run, 2 a walk, 0 none):
//!    STAND_STILL (89) stands (state 2); CROUCH (95) crouches (state 7, FUN_0003f0e0(1)); RUN /
//!    WALK_LATERAL (90 / 92) MOVE_LATERAL's start 0x297e0: a coin for the side, the body's right or
//!    left (its transform's first column), and the link walk of `Graph::away` (cos 0.6, legs passed
//!    until they are over 3 m, the lateral length brain+0x4f4 the draw sets: one or two of the level's
//!    legs, 2.6 to 7.3 m in the takes, `LATERAL_LENGTH`) walked at the walk radius brain+0x4f8 (0.6 from the
//!    draw on: nothing puts the constructor's 1.5 back, so ATTACK_FALLBACK's walk takes 0.6 after it
//!    too) (state 5); RUN / WALK_BACK (91 / 93) MOVE_BACK's start (FUN_00029a00: the backward axis,
//!    7 m) (state 6); DODGE (94) GOAL_DODGE's start 0x40420 and DODGE_SHORT (96) 0x40630: a type
//!    with the motions (MT_DODGE_LEFT / _RIGHT, MT_DODGE_SHORT_*), the DODGE cooldown off (and not
//!    crouched for the short one), a coin for the side, the 5 m feelers along it (FUN_0003fff0: the
//!    other side when blocked, none with both), CT_DODGE_* (FUN_00040280 / FUN_00040510) and the
//!    stand (states 9 / 10, the motion wait 0x37790); RUN_FORWARD (124) a route to the target (state
//!    8). Each move but the stands is taken only when its end has a clear line to the target
//!    (FUN_0004cbc0: from the end's place at the character's height over its own point to the
//!    target's hips).
//!  - **The moves fire** (FUN_0002d710's tail, LAB_0002de36): in every state but the approach the
//!    look is the target (brain+0x488, across) and the attack check is called at 25 degrees, so the
//!    strafes, the back-offs and the forward run fire as they go while the fire timer runs; the move
//!    is FUN_0004d970 at the pace (a run for the RUN_ draws), neither held to the pace level nor slowed
//!    near its end. The approach (state 1) alone holds fire (#336, play_goals.rs).
//!  - **Back to the approach**: in state 2 with no draw due, a target beyond the stand-off whose
//!    approach may go (FUN_00023ee0) starts the approach again (standing up); in any state a target
//!    beyond the held gun's reach (FUN_00023d00) does.
//!
//! Test hooks: BF_AI_LOG=1 (#569: the burst gate's answer and branch each time either changes, with the goal it was asked
//! for and the timers; a pause's end; the squad's stand-in draws; =2 also a row for every frame the gate is asked, its
//! answer and both timers); BF_VARY_LOG=1 (the draws: the event, the goal, its
//! seconds, what was struck out and why; the states; the timers at a dodge's end, a burst's and a pause's; =2 also a row
//! every half second: the state, the behaviours held, the timers, the pace, the crouch, where it is and its target);
//! BF_TEST_VARY=<goal>[,<goal>...] (every draw tries these goals first, in order, through their
//! starts, whatever the entry's weights: to see a behaviour the data draws rarely or never, DODGE
//! (94) or RUN_BACK (91)).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::character_type::TypeAi;
use bf_viewer::bf::nav::{Dest, Graph, Place};

use super::goals::{Foe, Move};
use super::*;

/// EVT_ATTACK_DATA_FIRE_TRUE (61) and _FIRE_FALSE (62) (the EVT_ name table 0x3bdb9c; FUN_0002ce60's
/// 0x3d / 0x3e).
pub const EVT_ATTACK_DATA_FIRE_TRUE: i64 = 61;
pub const EVT_ATTACK_DATA_FIRE_FALSE: i64 = 62;
/// The ATTACK_DATA_* goals the draws return (the GOAL_ name table 0x3bcbb4; no code of their own:
/// FUN_0002ced0's switch): STAND_STILL, RUN_LATERAL, RUN_BACK, WALK_LATERAL, WALK_BACK, DODGE,
/// CROUCH, DODGE_SHORT, RUN_FORWARD.
const STAND_STILL: i64 = 89;
const RUN_LATERAL: i64 = 90;
const RUN_BACK: i64 = 91;
const WALK_LATERAL: i64 = 92;
const WALK_BACK: i64 = 93;
const DODGE: i64 = 94;
const CROUCH: i64 = 95;
const DODGE_SHORT: i64 = 96;
const RUN_FORWARD: i64 = 124;
/// FUN_000124f0's least time ([0x3a4ffc], 1.1920929e-07): a time at or under it sets nothing (GOAL_IDLE_VARY's draw tests its
/// seconds against it too, FUN_00027ed0 at 0x28090, #620).
pub const TIMER_LEAST: f32 = 1.192_092_9e-7;
/// The lateral and back draws (0x2d155, 0x2d468): the lateral walk's length brain+0x4f4 = 3.0
/// (0x40400000) and the walk updates' arrival radius brain+0x4f8 = 0.6 (0x3f19999a). The link walk
/// passes whole legs until they are over the length (`Graph::away`), so a run is as long as the level's
/// points make it: todo/385-vary-stand's runs that ran out were 6.0 m (take01, 48.1-51.5 s), 4.3 and
/// 7.3 m (take03), 5.8 m (take06), 3.1 m (take09) and 2.6 m (take05); the demo's on take01's ground
/// 6.2 m, on the tutorial's 2 to 6 m.
const LATERAL_LENGTH: f32 = 3.0;
const VARY_RADIUS: f32 = 0.6;
/// The brain constructor's (0x16916-0x16954): brain+0x4f4 = 7.0, +0x4f8 = 1.5.
const INIT_LENGTH: f32 = 7.0;
const INIT_RADIUS: f32 = 1.5;
/// MOVE_LATERAL's start and the dodges' (0x297e0, 0x40420, 0x40630): a coin against 0.5
/// ([0x3a4f74]); MOVE_LATERAL's and MOVE_BACK's link walk within cos 0.6 (0x3f19999a) of the side.
const COIN: f32 = 0.5;
const LINK_COS: f32 = 0.6;
/// MOVE_BACK's walk (FUN_00029a00: 7.0, 0x40e00000).
const BACK_LENGTH: f32 = 7.0;
/// RUN_FORWARD's walk (FUN_0002d710's state 8: FUN_00026d80 at 2.0, 0x40000000).
const FORWARD_RADIUS: f32 = 2.0;
/// FUN_0002d710's attack check (0x2e194: FUN_00024f80 at 25 degrees, 0x41c80000).
pub const FIRE_ANGLE: f32 = 25.0;
/// The dodges' feelers (FUN_0003fff0): FUN_00018c40 with the forced length brain+0x364, 5.0 from the
/// brain's init (0x170e2-0x170e7), on each of its three rays; the dodge's place that far along the side.
const DODGE_REACH: f32 = 5.0;
/// FUN_00040280 / FUN_00040510's cooldowns (s): the DODGE one (brain+0x104), which the dodges' starts
/// wait out, and STUN 2, KNOCKDOWN 2 (play_enemies.rs's, [knock-down, stun]).
pub const DODGE_COOL: f32 = 3.0;
const DODGE_REACTION_COOL: [f32; 2] = [2.0, 2.0];
/// A dodge's end in ATTACK_VARY (0x2d9fe / 0x2da51): the other timer started at 1.0 s.
const AFTER_DODGE: f32 = 1.0;
/// ATTACK_FALLBACK's update (0x317ce): the fire timer set to 1.0 s every frame.
const FALLBACK_FIRE: f32 = 1.0;
/// The goals FUN_00024950 lets fire with the target within 60 m, the timers left as they are (#569): its byte table at
/// 0x24aac, indexed by the goal less 5, is 0 at 5, 7, 14, 15 and 43 alone, into the two-entry jump table 0x24aa4 (0x24a9b
/// fires, 0x249bf goes on): GOAL_HIDE, GOAL_ATTACK, ATTACK_GUARD, ATTACK_GUARD_AND_COVER and ATTACK_GUARD_CROUCH (todo/569
/// leads §1.2).
const NEAR_GOALS: [i64; 5] = [hide::GOAL_HIDE, goals::GOAL_ATTACK, goals::GOAL_ATTACK_GUARD, GOAL_ATTACK_GUARD_AND_COVER, goals::GOAL_ATTACK_GUARD_CROUCH];
/// That rule's 60 m, squared: [0x3a5294] = 3600.0, which has no other reader; the compare is strict (`fcomp`, `test ah,
/// 5`, `jp`), on the squared 3D distance between the target's and the character's own vtable +0x40 node positions (the
/// root nodes, the hips: 0x24fc5-0x25012).
const NEAR_SQUARED: f32 = 3600.0;
/// GOAL_ATTACK_GUARD_AND_COVER (15, the GOAL_ name table 0x3bcbb4; its start, end and update 0x31e70 / 0x31ec0 / 0x31f00):
/// Stand Ground's EVT_ENEMY_SEEN goal (personality h_155e52d6's only one), the squad's stand-in in GUARD (`stand_in`).
pub const GOAL_ATTACK_GUARD_AND_COVER: i64 = 15;
/// GOAL_ATTACK_MOVE_OUT (54, the GOAL_ name table): Move To's EVT_ENEMY_SEEN goal (personality h_0f69b8b2's only one), in
/// the gate's timer branch on the type's own values; the squad's stand-in in MOVE_OUT (`stand_in`).
pub const GOAL_ATTACK_MOVE_OUT: i64 = 54;
/// FUN_0004cbc0's ray: 0.05 m longer than the way. (play_vehicle_ai.rs `SEAT_END` allows for it: the line to the driver of the
/// player's hummer ends this far past his seat's hips, #558.)
pub(super) const LINE_MORE: f32 = 0.05;
/// How many times a frame the state machine may go round (FUN_0002d710 loops its switch while a state
/// changes; the demo's bound).
const ROUNDS: usize = 8;
/// The dodge motions (the cover's, play_cover.rs: the command handler's cases 0x122321-0x122357).
const MT_DODGE_LEFT: i64 = cover::MT_DODGE_LEFT;
const MT_DODGE_RIGHT: i64 = cover::MT_DODGE_RIGHT;
const MT_DODGE_SHORT_LEFT: i64 = cover::MT_DODGE_SHORT_LEFT;
const MT_DODGE_SHORT_RIGHT: i64 = cover::MT_DODGE_SHORT_RIGHT;

/// A brain timer (vtable 0x3a4024): FUN_000124f0 sets it (its time and length, bit 0 on, bits 1-2
/// off), its tick 0x124a0 counts it down by the time it's given (bit 1 at 0: run out, bit 0 left
/// on), `& 0xfa | 2` stops it (bit 0 off, bit 1 on, the time and length zeroed).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timer {
    /// bit 0: running
    on: bool,
    /// bit 1: run out (or stopped)
    out: bool,
    /// +4: the time left (s)
    left: f32,
}

impl Timer {
    /// FUN_000124f0(`t`): running with `t` s left; nothing for a time at or under TIMER_LEAST.
    pub fn set(&mut self, t: f32) {
        if t > TIMER_LEAST {
            *self = Timer { on: true, out: false, left: t };
        }
    }

    /// `& 0xfa | 2`, the time zeroed.
    pub fn stop(&mut self) {
        *self = Timer { on: false, out: true, left: 0.0 };
    }

    /// The tick 0x124a0 by `dt`: a running timer with time left counts down, and at 0 or under is
    /// run out.
    pub fn tick(&mut self, dt: f32) {
        if self.on && !self.out && self.left > 0.0 {
            self.left -= dt;
            if self.left <= 0.0 {
                self.left = 0.0;
                self.out = true;
            }
        }
    }

    /// Running with time left (FUN_0002ce60's test, bit 0 and the time not 0; the dodge's end's,
    /// 0x2d9ce-0x2da39, the same; GOAL_IDLE_VARY's draw FUN_00027ed0 tests its dwell timer the same way, #620).
    pub fn live(&self) -> bool {
        self.on && self.left != 0.0
    }

    /// The time left (s), for the logs.
    pub fn left(&self) -> f32 {
        self.left
    }
}

/// ATTACK_VARY's state past the approach (holder+0x4a8, which is brain+0x4e8: FUN_0002d710's
/// switch reads `[holder+0x4a8]` at 0x2d92b; todo/385-vary-stand's watch reads 1, 2, 5, 7 and 10
/// there while brain+0x4a8 stays 0): 2 STAND, 5 MOVE_LATERAL, 6 MOVE_BACK, 7 CROUCH, 8 the forward
/// run, 9 DODGE, 10 DODGE_SHORT. (1, the approach, is play_goals.rs's; 3, a walk to an ordered point,
/// has no order in the demo.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Stand,
    Lateral,
    Back,
    Crouch,
    Forward,
    Dodge,
    DodgeShort,
}

impl State {
    /// brain+0x4e8's number, for the log.
    fn number(self) -> u8 {
        match self {
            State::Stand => 2,
            State::Lateral => 5,
            State::Back => 6,
            State::Crouch => 7,
            State::Forward => 8,
            State::Dodge => 9,
            State::DodgeShort => 10,
        }
    }
}

/// A character's ATTACK_VARY fields (`Goals::vary`; on a level character's brain they are brain+0x398
/// .. +0x3b4, +0x4e8 .. +0x4f8, +0x104, +0x3cc and the goal record's +0x94; a test map NPC keeps them
/// too, having no brain, as it keeps its other goals' state, and runs the AI update's part on them,
/// `ai_step`, as a brain does).
#[derive(Clone, Debug)]
pub struct Vary {
    /// brain+0x4e8 past the approach
    pub state: State,
    /// brain+0x4ec / +0x4f0: the fire and pause behaviours held (an ATTACK_DATA_* goal; 0 none)
    fire_true: i64,
    fire_false: i64,
    /// brain+0x398: the fire timer, counted down by the burst gate (`burst_gate`) alone
    pub fire: Timer,
    /// brain+0x3a8: the pause timer, counted down by the AI update (FUN_000126f0, `ai_step`)
    pub pause: Timer,
    /// brain+0x4f8: the arrival radius of the walk update 0x29920 (MOVE_LATERAL's, MOVE_BACK's and
    /// ATTACK_FALLBACK's walk: play_fallback.rs reads it)
    pub walk_radius: f32,
    /// brain+0x4f4: MOVE_LATERAL's walk length
    lateral: f32,
    /// the goal record's +0x94: the pace FUN_0004d970 moves at instead of the mode asked when it isn't
    /// 0 (3 a run, 2 a walk)
    pace: i32,
    /// brain+0x3cc as ATTACK_VARY asks it (FUN_0003f0e0): crouched
    pub crouch: bool,
    /// the dodge sent (its motion type) and whether its motion has started: the motion wait 0x37790
    dodge: Option<(i64, bool)>,
    /// brain+0x104: the DODGE cooldown (s left; the cover's peeks wait on it too, play_cover.rs)
    pub dodge_cool: f32,
    /// the demo's straight walk's end on a floor without world points (the test map's NPCs)
    end: Option<Vec3>,
    /// the brain's init has run on the timers (FUN_00016ff0 at 0x174fd: the pause timer at the
    /// type's h_03a79b6a)
    init: bool,
    /// BF_VARY_LOG has said what the character's type can do (once)
    told: bool,
    /// the squad's stand-in for its attack goal (`stand_in`, Reloaded's own: the squad runs no attack goals): running since
    /// the command's mode change stamped this (`Command::joined`; a mode change empties the goal stack, FUN_00018040, and
    /// the next EVT_ENEMY_SEEN starts the goal again), None out of a fight
    fight: Option<u64>,
    /// the burst gate's last answer BF_AI_LOG printed (its branch and whether it fired)
    said: Option<(Branch, bool)>,
}

impl Default for Vary {
    /// A fresh brain's (the constructor FUN_000163f0 and the init): standing, nothing held, both
    /// timers stopped (the pause timer is started from the type at the first use, `ready`), the walk
    /// radius 1.5 and the lateral length 7.
    fn default() -> Self {
        Vary { state: State::Stand, fire_true: 0, fire_false: 0, fire: Timer { out: true, ..Timer::default() }, pause: Timer { out: true, ..Timer::default() },
               walk_radius: INIT_RADIUS, lateral: INIT_LENGTH, pace: 0, crouch: false, dodge: None, dodge_cool: 0.0, end: None, init: false, told: false,
               fight: None, said: None }
    }
}

impl Vary {
    /// The brain's init on the timers, once (FUN_00016ff0 at 0x174fd-0x1753c: the AI settings' +0x80
    /// into brain+0x3ac / +0x3b4, bit 0 of +0x3b0 set, at 0x1751e-0x17536): the pause timer running at
    /// the type's h_03a79b6a (`TypeAi::fire_time`, when over FUN_000124f0's least).
    fn ready(&mut self, ai: Option<&TypeAi>) {
        if !self.init {
            self.init = true;
            self.pause.set(ai.map_or(0.0, |a| a.fire_time));
        }
    }

    /// The AI update's part on these fields, each frame before any goal runs, whatever the goal
    /// (FUN_0001afe0): the brain's init once (`ready`), the DODGE cooldown (brain+0x104, on the
    /// brain's timer list, ticked at 0x1b0d7), and FUN_000126f0(dt, the AI settings' +0x80) at 0x1b258
    /// (EDI brain+0x398, the pause timer its +0x10): the pause timer counted down by `dt` (its vtable
    /// slot 0, the tick 0x124a0, at 0x126fe) and, when it has run out (bits 0 and 1 of +0x3b0,
    /// 0x12700-0x1270f), stopped (`& 0xfa | 2`, its time and length zeroed, 0x12711-0x1272c) and the
    /// fire timer started at the type's h_03a79b6a (FUN_000124f0's least applies, 0x12734-0x12749).
    /// True when the pause ran out this frame.
    pub fn ai_step(&mut self, ai: Option<&TypeAi>, dt: f32) -> bool {
        self.ready(ai);
        self.dodge_cool = (self.dodge_cool - dt).max(0.0);
        self.pause.tick(dt);
        if self.pause.on && self.pause.out {
            self.pause.stop();
            self.fire.set(ai.map_or(0.0, |a| a.fire_time));
            return true;
        }
        false
    }

    /// ATTACK_VARY's start (FUN_0002c9d0): the behaviours held dropped (holder+0x4ac / +0x4b0), the
    /// state left to the approach's decision (brain+0x4a8; play_goals.rs), the demo's walk and dodge
    /// with it. The timers, the walk radius, the pace and the crouch are the brain's and stay.
    pub fn start(&mut self) {
        self.fire_true = 0;
        self.fire_false = 0;
        self.state = State::Stand;
        self.dodge = None;
        self.end = None;
    }

    /// The squad's stand-in attack goal ends (`stand_in`): its behaviours dropped, and the next fight starts it afresh (a
    /// window drawn again). The hand-over's, for the one taken and the one left (play.rs `squad_control`), where `ai_fire`'s
    /// burst was reset before #569: the one taken runs no AI meanwhile, and the one left takes its fight up from its start.
    /// The timers are the brain's and stay.
    pub fn fight_over(&mut self) {
        self.fight = None;
        self.start();
    }

    /// FUN_0002ce60: which draw is due (see the module notes), dropping the other kind's behaviour.
    fn due(&mut self) -> Option<i64> {
        if self.fire_true == 0 && self.fire.live() {
            self.fire_false = 0;
            return Some(EVT_ATTACK_DATA_FIRE_TRUE);
        }
        if self.fire_false == 0 && self.pause.live() {
            self.fire_true = 0;
            return Some(EVT_ATTACK_DATA_FIRE_FALSE);
        }
        None
    }
}

/// How a walking goal fires this frame (FUN_00024f80 from its update): at its target when `fire`,
/// with the look `look` (brain+0x488: a direction across), the target within `angle` degrees of it
/// (the attack check's reason 11, FUN_0004dc10). ATTACK_COVER's walk to its point (20 degrees, the
/// look on the target) and back (35, the look as it faces), ATTACK_VARY's moves (25, on the target).
#[derive(Clone, Copy, Debug)]
pub struct WalkFire {
    pub look: Vec3,
    pub angle: f32,
    pub fire: bool,
}

/// What a frame of ATTACK_VARY past its approach comes to (`update`; play_goals.rs `fight` hands it
/// on): a walk firing as it goes, a stand as the frame says, the approach again, or the goal failed
/// (its target beyond the held gun's reach and not approachable: EVT_DEBUG1 (93) posted, #453).
pub enum Out {
    Walk(WalkFire),
    Stand(cover::Frame),
    Approach,
    Failed,
}

/// What ATTACK_VARY reads of the character's brain and type this frame (`update`; play_brain.rs
/// `think`, play_goals.rs `npc_fight`).
pub struct Ctx<'a> {
    /// the brain's name for the log
    pub label: &'a str,
    pub game: &'a Game,
    /// the personality its draws come from (the brain's, or the NPC's)
    pub personality: u32,
    /// the attack check gets as far as the burst gate this frame (FUN_00024f80 past its reasons 1, 2,
    /// 0, 4 and 5: the demo's fire candidate, the target seen in range with its muzzle corridor clear)
    pub can_fire: bool,
    /// the held gun's reach (FUN_00023d00's FUN_0001a760: play_reticle.rs `reach`)
    pub reach: f32,
    /// FUN_00023d00's distance: the two node positions (the hips) apart
    pub apart: f32,
    /// the character has a brain that answers EVT_DEBUG1 (93): a level character's (`ctx`, play_brain.rs `think`). A test map NPC
    /// (play_goals.rs `npc_fight`, no brain, no goal machine) sets it false, and its attack goals post and fail nothing for a
    /// target beyond its gun's reach, as before #453
    pub hides: bool,
    /// the brain is a squad brain (brain+0x3c4 bit 8: FUN_00016ff0 sets it for a type with h_e78efbb2, `CharacterType::player_type`,
    /// whichever side it is on). ATTACK_GUARD's and GUARD_CROUCH's start and update post EVT_DEBUG1 (93) only without it (0x319b3,
    /// 0x31c05: `test ah, 1` on brain+0x3c4); GOAL_ATTACK's and ATTACK_VARY's posts test no such bit
    pub squad: bool,
    /// its type's motions (type+0x1a8 bits 8, 10, 11 from its MOTION table, FUN_00130c50): a crouch
    /// (MT 6), the dodges (MT 15 / 16), the short dodges (MT 17 / 18)
    pub crouches: bool,
    pub dodges: bool,
    pub short_dodges: bool,
}

/// The held gun's reach for FUN_00023d00 (FUN_0001a760: `reticle::reach` of the weapon in hand, or BF_TEST_REACH's value when the hook
/// names this character: play_hide.rs `test_reach`). **The demo's choice, not the game's:** a character with no gun in the demo's hand
/// (its model not loaded yet, or no weapon built for it) has no reach to test (`f32::MAX`: the target is always within, so nothing
/// posts 93 for it). The game's FUN_00023d00 answers "not within" (0) when both hand slots (FUN_0001a7e0's two items) are empty
/// (0x23d16-0x23d36), which would make every target of a character with empty hands beyond its reach. The data has no fighter in that case:
/// of its 542 placements five have no weapon of their own, Brutus's at m01_a (a NEUTRAL, with no enemy to attack) and four Shadoon heads
/// (h_115268fc, hp 2, speed 0, scenery), so the gap shows nowhere the demo plays. The game also reads both hand slots (within when either
/// gun reaches the target; a player type counts the second only while it has ammo, FUN_00023cd0), where the demo reads the one gun in hand.
/// (FUN_0001a760's other two clauses are not modelled: 50.0 for a flagged call of FUN_0001a850 that FUN_00023d00
/// never makes, and 0.0 for a gun of damage falloff mode 2 whose damage at the distance, amount x (1 - d / reach)^2, is under 1.0: the
/// squad's Bower 20 is the only such gun in the data, h_fb124e6c, and no level character holds it.)
pub fn gun_reach(m: &Player) -> f32 {
    hide::test_reach(m).unwrap_or_else(|| m.loaded.as_ref().and_then(|l| l.weapons.get(m.weapon)).map_or(f32::MAX, |w| reticle::reach(m, &w.def)))
}

/// FUN_00023d00's verdict on a target whose node position (the hips) is `hips`, for the held gun: `Some((apart, reach))`
/// when it is beyond it (the two node positions `apart` m off, over the gun's `reach`, `gun_reach`: the test
/// of `Ctx::apart` and `Ctx::reach`; the game's FUN_0001a850 says "within" when the reach is at least the distance,
/// 0x1a8f0-0x1a8ff), None when it is within it. A character with no gun in the demo's hand has no reach test and the target
/// is always within (`gun_reach`: the demo's choice). The posts of event 93 (play_hide.rs) read it.
pub fn beyond_reach(m: &Player, hips: Vec3) -> Option<(f32, f32)> {
    let reach = gun_reach(m);
    let apart = hips.distance(missile::root_point(m));
    (apart > reach).then_some((apart, reach))
}

/// Whether ATTACK_GUARD's start and update (GUARD_CROUCH's calls the start) post EVT_DEBUG1 (93) about a target `apart` m off for a gun
/// of `reach`: the brain's +0x3c4 bit 8 clear (`squad` false: 0x319b3, 0x31c05) and the target strictly beyond the reach (FUN_00023d00:
/// within when the reach is at least the distance, 0x1a8f0-0x1a8ff). The two goals have no approachable test. `hides` is the demo's own
/// gate: the level characters' (`Ctx::hides`), which the test-map NPCs don't have. play_goals.rs `fight`.
pub fn guard_posts(hides: bool, squad: bool, apart: f32, reach: f32) -> bool {
    hides && !squad && apart > reach
}

/// `Ctx` for `m` (`label` its name for the log) against `foe` with personality `personality`:
/// its type's motions (enemies::has_motion, the flags FUN_00130c50 sets from the MOTION table), its
/// held gun's reach (none in hand yet: no reach test) and the two hips apart.
pub fn ctx<'a>(m: &Player, game: &'a Game, personality: u32, can_fire: bool, foe: &Foe, label: &'a str) -> Ctx<'a> {
    let t = game.character_type(m.kind);
    let has = |mt: i64| enemies::has_motion(game, t, mt);
    let reach = gun_reach(m);
    Ctx {
        label,
        game,
        personality,
        can_fire,
        reach,
        apart: foe.hips.distance(missile::root_point(m)),
        hides: true,
        squad: t.is_some_and(|t| t.player_type),
        crouches: has(enemies::MT_CROUCH),
        dodges: has(MT_DODGE_LEFT) || has(MT_DODGE_RIGHT),
        short_dodges: has(MT_DODGE_SHORT_LEFT) || has(MT_DODGE_SHORT_RIGHT),
    }
}

/// Whether BF_VARY_LOG is set (1 the draws and states, 2 also the half-second rows).
fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_VARY_LOG").ok().map_or(0, |v| v.parse().unwrap_or(1)))
}

/// BF_TEST_VARY=<goal>[,<goal>...]: the goals every draw tries first, in order (see the module notes).
fn forced() -> &'static [i64] {
    static GOALS: std::sync::OnceLock<Vec<i64>> = std::sync::OnceLock::new();
    GOALS.get_or_init(|| std::env::var("BF_TEST_VARY").ok().map(|v| v.split(',').filter_map(|g| g.trim().parse().ok()).collect()).unwrap_or_default())
}

/// A behaviour's name for the log.
fn name(goal: i64) -> &'static str {
    match goal {
        STAND_STILL => "STAND_STILL",
        RUN_LATERAL => "RUN_LATERAL",
        RUN_BACK => "RUN_BACK",
        WALK_LATERAL => "WALK_LATERAL",
        WALK_BACK => "WALK_BACK",
        DODGE => "DODGE",
        CROUCH => "CROUCH",
        DODGE_SHORT => "DODGE_SHORT",
        RUN_FORWARD => "RUN_FORWARD",
        0 => "none",
        _ => "an ATTACK_DATA goal",
    }
}

/// BF_AI_LOG's level (#569: the burst gate's answers, among the AI's other lines, play.rs's idle pauses and dodges): 0 off,
/// 1 the gate's changes, 2 also a row for every frame the gate is asked.
fn ai_log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_AI_LOG").ok().map_or(0, |v| v.parse().unwrap_or(1)))
}

/// Whether BF_AI_LOG is set (`ai_log_level`).
fn ai_log() -> bool {
    ai_log_level() > 0
}

/// The AI update's part on `m`'s ATTACK_VARY fields this frame (`Vary::ai_step`: the init, the DODGE
/// cooldown, FUN_000126f0's pause tick), its type's `<ai>` from `game`; the pause's end logged at
/// BF_VARY_LOG and BF_AI_LOG (`label` names it). Every frame before any goal runs, for every AI character (#569: the
/// burst gate's pause counts every AI frame, whatever the goal, and its end alone starts the fire again): play_brain.rs
/// `think` for a level character's brain, play_goals.rs `npc_fight` for a test map NPC, play.rs `update_player` for the
/// squad's four (in place of play_squad_hit.rs's DODGE cooldown tick, which this runs), a test map NPC that follows,
/// a hummer's rider with a brain or none of the four's, and anyone on a script's 105 walk (its brain on, in mode 7). Not
/// through a script's hold with no walk (a 119's, FUN_00129470), which switches the brain off (FUN_00129530): no AI
/// update runs, so the pause waits.
pub fn ai_step(m: &mut Player, game: &Game, label: &str, dt: f32) {
    let ai = game.character_type(m.kind).map(|t| &t.ai);
    if m.goals.vary.ai_step(ai, dt) {
        let fire = ai.map_or(0.0, |a| a.fire_time);
        if log_level() > 0 {
            println!("t={:.2} brain {label}: ATTACK_VARY's pause timer out: the fire timer at {fire} s (FUN_000126f0 at 0x1b258)", m.sim_time);
        }
        if ai_log() {
            println!("t={:.2} {label}: the burst gate's pause is out: the fire timer at the type's {fire} s (FUN_000126f0 at 0x1b258)", m.sim_time);
        }
    }
}

/// Which of FUN_00024950's branches answered (#569; see the module notes), for its log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    /// a squad brain (brain+0x3c4 bit 8) in GUARD: fires, the timers as they are
    Guard,
    /// one of `NEAR_GOALS` with the target strictly within 60 m: fires, the timers as they are
    Near,
    /// ATTACK_COVER, or DEBUG1's cover half (brain+0x798 = 0): the fire timer at the type's h_03a79b6a, the pause stopped;
    /// fires
    Cover,
    /// any other goal (ATTACK_VARY, DEBUG1's vary half, ALERT, ATTACK_FALLBACK, ATTACK_MOVE_OUT ...) and the near goals
    /// beyond 60 m: the fire timer counted down, its end starting the pause at the type's h_11300061; fires while the fire
    /// timer runs (bit 0 of brain+0x3a0, 0x24a8e)
    Timer,
}

impl Branch {
    /// Its words in the log.
    fn words(self) -> &'static str {
        match self {
            Branch::Guard => "a squad brain in GUARD fires always",
            Branch::Near => "the goal fires always within 60 m",
            Branch::Cover => "the cover branch",
            Branch::Timer => "the timer branch",
        }
    }
}

/// What the attack check asks the burst gate with (#569): the goal that runs (brain+0x44), and for GOAL_DEBUG1 (120) which
/// half (brain+0x798: 0 the cover half, ATTACK_COVER's update; 1 the vary half, ATTACK_VARY's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub goal: i64,
    pub cover_half: bool,
}

impl Ask {
    /// The goal `goal`, DEBUG1 in its vary half.
    pub fn goal(goal: i64) -> Ask {
        Ask { goal, cover_half: false }
    }

    /// The cover goals' ask: ATTACK_COVER, or DEBUG1 in its cover half (play_brain.rs `think`, while play_cover.rs runs
    /// either).
    pub fn cover(goal: i64) -> Ask {
        Ask { goal, cover_half: true }
    }
}

/// FUN_00024950 (#569, the function read whole: todo/569-ai-burst-gate leads §1.2, §1.5; see the module notes) on
/// timers `v`: whether the attack check fires this frame, and the branch that said so. `ask` the goal that runs; `guard`
/// a squad brain in GUARD (brain+0x3c4 bit 8 and mode 3); `apart_sq` the squared 3D distance from the character's root
/// node to the target's; `ai` its type's `<ai>` (h_03a79b6a the fire time, h_11300061 the pause time, the AI settings'
/// +0x80 / +0x84; none: 0, which FUN_000124f0 doesn't set); `dt` the frame's time (brain+0x440). It reads no weapon field,
/// no difficulty and no random number. Called only on frames whose check gets as far as it (play.rs `update_player`
/// settles reasons 0 and 4, play_orders.rs `gate` 5).
pub fn burst_gate(v: &mut Vary, ask: Ask, guard: bool, apart_sq: f32, ai: Option<&TypeAi>, dt: f32) -> (bool, Branch) {
    if guard {
        return (true, Branch::Guard);
    }
    if NEAR_GOALS.contains(&ask.goal) && apart_sq < NEAR_SQUARED {
        return (true, Branch::Near);
    }
    if ask.goal == goals::GOAL_ATTACK_COVER || (ask.goal == goals::GOAL_DEBUG1 && ask.cover_half) {
        // (the fire timer restarted from the settings' +0x80, brain+0x39c / +0x3a4, and the pause stopped)
        v.fire.set(ai.map_or(0.0, |a| a.fire_time));
        v.pause.stop();
        return (true, Branch::Cover);
    }
    // (the fire timer's vtable slot 0, the tick 0x124a0, with brain+0x440 at 0x24a51; run out, it is stopped and the pause
    // started at the settings' +0x84, `lea ecx, [esi+0x3a8]` at 0x24a83)
    v.fire.tick(dt);
    if v.fire.on && v.fire.out {
        v.fire.stop();
        v.pause.set(ai.map_or(0.0, |a| a.pause_time));
    }
    (v.fire.on, Branch::Timer)
}

/// The burst gate for `m` at a target whose root node (its hips, the vtable +0x40 position) is `at` (#569, `burst_gate`):
/// a squad brain in GUARD is a squad type's character (h_e78efbb2, `CharacterType::player_type`: FUN_00016ff0 sets
/// brain+0x3c4 bit 8 for it, whichever side it is on) whose command mode is GUARD. A refusal lowers the gun (char+0x7dc =
/// 0, 0x25138-0x2514f: `FireState::lower`, so the next window's first round waits the raise's in-time, play.rs
/// `ai_fire`); a shot let through tops a non-squad brain's recharging gun up (0x25219-0x25243, play_ammo.rs `top_up`).
/// Whether it fires; BF_AI_LOG prints each change of answer or branch, `label` naming it.
pub fn fires(m: &mut Player, game: &Game, ask: Ask, at: Vec3, dt: f32, label: &str) -> bool {
    let guard = game.character_type(m.kind).is_some_and(|t| t.player_type) && m.command.mode == brain::Mode::Guard;
    answer(m, game, ask, guard, at, dt, label)
}

/// `fires` with the GUARD rule given (`guard`): the gate itself, its lowered gun or its top-up, and its log.
fn answer(m: &mut Player, game: &Game, ask: Ask, guard: bool, at: Vec3, dt: f32, label: &str) -> bool {
    let ai = game.character_type(m.kind).map(|t| &t.ai);
    let apart_sq = at.distance_squared(missile::root_point(m));
    let (fire, branch) = burst_gate(&mut m.goals.vary, ask, guard, apart_sq, ai, dt);
    if fire {
        // past the gate: a non-squad brain's recharging gun topped up to its clip size (0x25219-0x25243, play_ammo.rs
        // `top_up`), so an enemy firing on and on never runs it dry
        let squad = game.character_type(m.kind).is_some_and(|t| t.player_type);
        ammo::top_up(m, squad);
    } else {
        m.fire_state.lower();
    }
    if ai_log_level() > 1 {
        let v = &m.goals.vary;
        println!("t={:.2} {label}: gate goal {} {:?} {} fire {:.2}{} pause {:.2}{}", m.sim_time, ask.goal, branch, if fire { "fires" } else { "holds" },
                 v.fire.left, if v.fire.on { "" } else { " off" }, v.pause.left, if v.pause.on { "" } else { " off" });
    }
    if ai_log() && m.goals.vary.said != Some((branch, fire)) {
        m.goals.vary.said = Some((branch, fire));
        let v = &m.goals.vary;
        let timers = match branch {
            Branch::Timer if fire => format!("the fire timer {:.2} s left", v.fire.left),
            Branch::Timer => format!("the fire timer out, the pause {:.2} s left", v.pause.left),
            Branch::Cover => format!("the fire timer at the type's {:.2} s, the pause stopped", v.fire.left),
            _ => format!("the timers as they are: fire {:.2} s{}, pause {:.2} s{}", v.fire.left, if v.fire.on { "" } else { " (off)" }, v.pause.left,
                         if v.pause.on { "" } else { " (off)" }),
        };
        println!("t={:.2} {label}: the burst gate (FUN_00024950) for goal {}{}, {:.1} m: {}: {}; {timers}", m.sim_time, ask.goal,
                 if ask.goal == goals::GOAL_DEBUG1 { if ask.cover_half { " (its cover half)" } else { " (its vary half)" } } else { "" },
                 apart_sq.sqrt(), branch.words(), if fire { "fires" } else { "holds its fire, the gun lowered" });
    }
    fire
}

/// `fires` on a target that may not be there: `(fire, turn)`, the target to fire at when the gate lets it through, else
/// the one it refused, which the character keeps turned to (a refusal turns the gun's aim onto a target within the
/// check's angle + 10 degrees, FUN_0004dd70 at 0x25159-0x25183). (None, None) with no target: no check, the timers as
/// they are.
pub fn gated(m: &mut Player, game: &Game, ask: Ask, target: Option<Vec3>, dt: f32, label: &str) -> (Option<Vec3>, Option<Vec3>) {
    match target {
        Some(t) if fires(m, game, ask, t, dt, label) => (Some(t), None),
        Some(t) => (None, Some(t)),
        None => (None, None),
    }
}

/// The goal the squad's stand-in asks the gate with in `mode` (#569, Reloaded's own: the squad runs no attack goals, so it
/// asks by the goal its mode's personality's EVT_ENEMY_SEEN entry would draw, `personality_of`'s for the four), and
/// whether its windows are drawn (`stand_in_draws`):
///  - GUARD: ATTACK_GUARD_AND_COVER (15), the guard personality h_155e52d6's one goal; a squad brain fires always there
///    (todo/569 take02: no refusal in three members over 21-23 s);
///  - MOVE_OUT: ATTACK_MOVE_OUT (54), h_0f69b8b2's one goal, the timer branch on the type's own 3 s / 2 s, no draws (take08);
///  - FOLLOW (Cover Me): ATTACK_VARY (8): h_169b2725 draws ATTACK_COVER 1 : ATTACK_VARY 0, and FOLLOW clears allow_cover
///    (FUN_00018000), so ATTACK_COVER's start refuses and the fallback is ATTACK_VARY (take03); windows drawn from FOLLOW's
///    fire-true entry (STAND_STILL 3 s weight 3, CROUCH 5 s weight 1). The squad's ATTACK_COVER, a fresh squad's (allow_cover
///    set by the constructor) with a cover point, is #384's;
///  - WINGMAN (Fire At Will): DEBUG1 (120) in its vary half: h_ea20a17d draws DEBUG1 1 : ATTACK_GUARD 0, and what sets
///    brain+0x798 isn't read (take01 and take05 show the vary half throughout); windows drawn from WINGMAN's (STAND_STILL 2
///    s, RUN_LATERAL 4 s, weight 2 each: the takes' 16 of 2 s and 15 of 4 s, the product owner's decision of 2026-12-20);
///  - FREEWILL (a squad brain's set_mode makes it WINGMAN; a test map NPC's default is FOLLOW): as WINGMAN, DEBUG1 being
///    the freewill personalities' fight;
///  - FORMATION: h_16334a37 has no EVT_ENEMY_SEEN entry, so the game's member would start no attack goal and never reach
///    the check; Reloaded's own keeps it firing, on the timer branch with the type's own values (goal 0).
fn stand_in_ask(mode: brain::Mode) -> (Ask, bool) {
    match mode {
        brain::Mode::Guard => (Ask::goal(GOAL_ATTACK_GUARD_AND_COVER), false),
        brain::Mode::MoveOut => (Ask::goal(GOAL_ATTACK_MOVE_OUT), false),
        brain::Mode::Follow => (Ask::goal(goals::GOAL_ATTACK_VARY), true),
        brain::Mode::Wingman | brain::Mode::Freewill => (Ask::goal(goals::GOAL_DEBUG1), true),
        brain::Mode::Formation => (Ask::goal(0), false),
    }
}

/// The squad's stand-in for the attack goal its mode would run (#569, Reloaded's own; `stand_in_ask`): an AI squad member
/// with no attack goal of its own (the four, a joined member, a test map NPC that follows: play_orders.rs runs their follow,
/// hold and walk by mode, in place of the goals the game's squad brain draws). While its sensor knows a contact (the game's
/// EVT_ENEMY_SEEN keeps its attack goal running, whatever it sees: its draws go on while the check refuses before the gate)
/// the goal runs: started afresh at a fight's start and at a mode change (`Command::joined`'s stamp: FUN_00018040 empties
/// the goal stack, and the goal's start drops the behaviours held, FUN_0002c9d0), its windows drawn in the modes that draw
/// them (`stand_in_draws`), and `target` asked of the gate (`fires`). `target`: the hips it may fire at, past the skill's
/// hold, the muzzle corridor and allow_combat (the check's reasons 0, 4 and 5); `toward`: where it turns with nothing to
/// fire at. They come back as the gate leaves them: a refused target is turned to (`toward`), not fired at.
pub fn stand_in(m: &mut Player, game: &Game, target: Option<Vec3>, toward: Option<Vec3>, label: &str, dt: f32) -> (Option<Vec3>, Option<Vec3>) {
    if m.sensor.known() == 0 && target.is_none() {
        m.goals.vary.fight = None;
        return (target, toward);
    }
    let stamp = m.command.joined;
    if m.goals.vary.fight != Some(stamp) {
        m.goals.vary.fight = Some(stamp);
        m.goals.vary.start();
    }
    let (ask, draws) = stand_in_ask(m.command.mode);
    if draws {
        stand_in_draws(m, game, orders::personality_of(m, game), label);
    }
    match gated(m, game, ask, target, dt, label) {
        (Some(t), _) => (Some(t), toward),
        (None, Some(t)) => (None, Some(t)),
        (None, None) => (None, toward),
    }
}

/// The stand-in's draws (`stand_in`; FUN_0002ce60's, `Vary::due`): with no fire behaviour held and the fire timer running,
/// EVT_ATTACK_DATA_FIRE_TRUE's goal drawn from the mode's personality `personality` (FUN_00054c40, `EventEntry::draw`) and
/// its seconds put into the timer that runs (FUN_0002cd20 with FUN_0003a920, `EventEntry::quick_value`): the window's
/// length, as ATTACK_VARY's set-up has it (`set_up`), but **no behaviour played** (no crouch, strafe or dodge: Reloaded's
/// squad keeps its follow, its hold or its walk through the window). With no pause behaviour held and the pause running, no
/// draw: every pause is the type's h_11300061, 2 s on the four (the product owner's decision of 2026-12-20: the game's
/// FOLLOW and WINGMAN pauses are 2 s but for DODGE's 3 s, which the dodge's end cuts to 1.3-1.8 s in the takes, and a
/// stand-in has no dodge), and the gun lowered as the fire-false set-up lowers it (char+0x7dc = 0, 0x2cfa9). `label`
/// names it in BF_AI_LOG.
fn stand_in_draws(m: &mut Player, game: &Game, personality: u32, label: &str) {
    let Some(event) = m.goals.vary.due() else { return };
    if event != EVT_ATTACK_DATA_FIRE_TRUE {
        m.goals.vary.fire_false = STAND_STILL;
        m.fire_state.lower();
        return;
    }
    let entry = game.personality_entry(personality, event);
    let goal = match entry {
        None => STAND_STILL,
        Some(e) => {
            let u = m.unit();
            e.draw(u, &[]).unwrap_or(0)
        }
    };
    let seconds = entry.and_then(|e| e.quick_value(goal));
    let v = &mut m.goals.vary;
    if let Some(s) = seconds {
        if v.fire.live() {
            v.fire.set(s);
        } else if v.pause.live() {
            v.pause.set(s);
        }
    }
    v.fire_true = if goal == 0 { STAND_STILL } else { goal };
    if ai_log() {
        println!("t={:.2} {label}: the squad's stand-in draws {} (personality h_{personality:08x}'s EVT_ATTACK_DATA_FIRE_TRUE{}): the window {:.2} s, \
                  no behaviour played", m.sim_time, name(goal), seconds.map_or(String::new(), |s| format!(", {s} s")), m.goals.vary.fire.left);
    }
}

/// The burst gate for a hummer's AI rider at `at` (#569, `fires`): the game has no riders (play_vehicle_gunners.rs's notes),
/// so **Reloaded's own**, the product owner's decision of 2026-12-20: the timer branch on its type's own values (3 s on, 2
/// s off for the four) whatever its command mode, with no draws and no GUARD rule. The pause counts every frame
/// (`ai_step`, play.rs `update_player`). Whether it fires; `label` names it in BF_AI_LOG.
pub fn rider_fires(m: &mut Player, game: &Game, at: Vec3, dt: f32, label: &str) -> bool {
    m.goals.vary.fight = None;
    answer(m, game, Ask::goal(0), false, at, dt, label)
}

/// ATTACK_FALLBACK's update (0x317a8-0x317ce), each frame before its attack check: the pause timer
/// stopped and zeroed, the fire timer at 1 s (play_fallback.rs `run`). The gate then fires (the
/// fire timer can't run out under it).
pub fn falling_back(m: &mut Player) {
    let v = &mut m.goals.vary;
    v.pause.stop();
    v.fire.set(FALLBACK_FIRE);
}

/// The dodge commands' cooldowns as FUN_00040280 / FUN_00040510 set them: DODGE 3 s (brain+0x104),
/// STUN and KNOCKDOWN 2 s (their DIVE one isn't the demo's; EVT_DEBUG2 to friends within 25 m, which
/// no personality lists, isn't posted). The cover's peeks send their dodges through it too.
pub fn dodge_sent(m: &mut Player) {
    m.goals.vary.dodge_cool = DODGE_COOL;
    m.enemy.cooldowns = DODGE_REACTION_COOL;
}

/// The body's right (its transform's first column, MOVE_LATERAL's side at 0x297f9-0x29808): (cos yaw,
/// 0, -sin yaw) for the demo's yaw (0 facing -z).
fn right_of(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

/// MOVE_LATERAL's start (0x297e0) for a goal that has no target to look at (GOAL_IDLE_VARY's WALK_RANDOM and
/// WALK_LOOK, #620: no clear-line test, which is ATTACK_VARY's own, `start`): the route reset, a coin
/// (`coin`, a draw in 0..1: under 0.5 the body's right, else its left), and the link walk of `Graph::away`
/// (cos 0.6, legs passed until they are over the brain's lateral length, `Vary::lateral`: 7 m on a fresh brain,
/// 3 m once an ATTACK_VARY lateral draw has set it) started as the route (FUN_00025730(route, 1, 1)), the
/// move's heading memory dropped (brain+0x3c4 bit 14, FUN_00019af0). The walk's end on success, or why it
/// refused (no link passes the cone). The walk's arrival radius is `Vary::walk_radius`, which the caller reads.
pub fn lateral_start(m: &mut Player, g: &mut Graph, coin: f32) -> Result<Vec3, String> {
    routes::stop(m, g);
    let right = right_of(m.yaw);
    let dir = if coin < COIN { right } else { -right };
    let length = m.goals.vary.lateral;
    let place = Place::character(m.position, m.router.own.point);
    let Some(entries) = g.away(place, dir, LINK_COS, length, None) else {
        return Err(format!("MOVE_LATERAL: no link walk of {length} m within {LINK_COS} of ({:.2}, {:.2})", dir.x, dir.z));
    };
    let Some(end) = entries.last().map(|e| e.at) else { return Err("MOVE_LATERAL: an empty route".into()) };
    routes::start(m, g, entries, "MOVE_LATERAL (idle)");
    m.router.avoid.dir_was = Vec2::ZERO;
    m.router.avoid.dir_now = Vec2::ZERO;
    Ok(end)
}

/// The direction across from `from` to `to`, unit (zero for a point on top of it).
fn across(from: Vec3, to: Vec3) -> Vec3 {
    Vec3::new(to.x - from.x, 0.0, to.z - from.z).normalize_or_zero()
}

/// FUN_0004cbc0(target) from the place `at` for `m`: the world's sight ray (mask 0x415a1018, play_brain.rs
/// `line_of_sight`) from `at` raised by the character's height over its own point (its hips' over the
/// floor point under it; the place's own height when it has no point) to the target's hips, 0.05 m
/// longer than the way. Whether it's clear.
pub fn clear_from(m: &Player, g: Option<&Graph>, at: Vec3, foe: &Foe) -> bool {
    let hips = missile::root_point(m);
    let floor = g.zip(m.router.own.point).map_or(m.position.y, |(g, p)| g.nodes[p as usize].at.y);
    let from = at + Vec3::Y * (hips.y - floor);
    let way = foe.hips - from;
    let len = way.length();
    len <= LINE_MORE || brain::line_of_sight(from, foe.hips + way / len * LINE_MORE)
}

/// One frame of ATTACK_VARY past its approach for `m` against `foe` (see the module notes), over the
/// level's points `g` (None: the test map's floor, where the walks go straight): the draws due, the
/// state's behaviour, then the attack check's burst gate (`fires`, asked with `goal`: ATTACK_VARY's 8 or DEBUG1's 120 in
/// its vary half, both in its timer branch but for a squad brain in GUARD). `standoff` is FUN_00023e40's,
/// `unreachable` FUN_00023ee0's refusal (the target marked unreachable, play_goals.rs).
#[allow(clippy::too_many_arguments)]
pub fn update(m: &mut Player, g: Option<&mut Graph>, goal: i64, foe: &Foe, cx: &Ctx, standoff: f32, unreachable: bool, dt: f32) -> Out {
    let mut g = g;
    let ai = cx.game.character_type(m.kind).map(|t| &t.ai);
    if !m.goals.vary.told && log_level() > 0 {
        m.goals.vary.told = true;
        println!("t={:.2} brain {}: ATTACK_VARY's behaviours: personality h_{:08x}, the type's motions: MT_CROUCH {}, MT_DODGE_LEFT / _RIGHT {}, MT_DODGE_SHORT_* {}; \
                  the fire and pause times (h_03a79b6a, h_11300061) {} / {} s", m.sim_time, cx.label, cx.personality, cx.crouches, cx.dodges, cx.short_dodges,
                 ai.map_or(0.0, |a| a.fire_time), ai.map_or(0.0, |a| a.pause_time));
    }
    let d = foe.at.distance(m.position);
    // (0x2d807-0x2d81b: in every state but the approach, a target beyond the held gun's reach starts
    // the approach again when it may go; else the goal fails, after it posts EVT_DEBUG1 (93, 0x2d94f),
    // which `default` answers with GOAL_HIDE: play_hide.rs, #453)
    if cx.apart > cx.reach {
        if !unreachable {
            stand_up(m, cx, "its target beyond its gun's reach");
            return Out::Approach;
        }
        if cx.hides {
            hide::post(m, foe.who, foe.hips, "ATTACK_VARY's update (0x2d94f)", cx.label);
            return Out::Failed;
        }
    }
    let mut moved: Option<Vec3> = None;
    for _ in 0..ROUNDS {
        let state = m.goals.vary.state;
        match state {
            State::Stand | State::Crouch => {
                if state == State::Crouch && cx.crouches {
                    m.goals.vary.crouch = true;
                }
                // (an ordered goal, +0x88 bit 13, fires and stands: no order in the demo)
                match m.goals.vary.due() {
                    Some(e) => redraw(m, g.as_deref_mut(), cx, foe, e),
                    None => {
                        if !unreachable && standoff < d {
                            stand_up(m, cx, &format!("its target {d:.1} m off, beyond its stand-off {standoff:.1} m"));
                            return Out::Approach;
                        }
                        break;
                    }
                }
            }
            State::Lateral | State::Back | State::Forward => {
                if let Some(e) = m.goals.vary.due() {
                    redraw(m, g.as_deref_mut(), cx, foe, e);
                    continue;
                }
                let radius = if state == State::Forward { FORWARD_RADIUS } else { m.goals.vary.walk_radius };
                match walk(m, g.as_deref_mut(), foe, radius, dt) {
                    Some(target) => {
                        moved = Some(target);
                        break;
                    }
                    None => set_state(m, State::Stand, cx),
                }
            }
            State::Dodge | State::DodgeShort => {
                if let Some(e) = m.goals.vary.due() {
                    redraw(m, g.as_deref_mut(), cx, foe, e);
                    continue;
                }
                if dodging(m) {
                    break;
                }
                // (the motion over, 0x2d9ca-0x2da5a: a pause running is stopped and the fire timer
                // started at 1 s, else a fire running is stopped and the pause started at 1 s; then the
                // same state again: the draw that's due now)
                let v = &mut m.goals.vary;
                let what = if v.pause.live() {
                    v.pause.stop();
                    v.fire.set(AFTER_DODGE);
                    "the pause stopped, the fire timer at 1 s"
                } else if v.fire.live() {
                    v.fire.stop();
                    v.pause.set(AFTER_DODGE);
                    "the fire timer stopped, the pause at 1 s"
                } else {
                    break;
                };
                if log_level() > 0 {
                    println!("t={:.2} brain {}: ATTACK_VARY's dodge over: {what} (0x2d9ca)", m.sim_time, cx.label);
                }
            }
        }
    }
    // (LAB_0002de36: the look on the target across, FUN_00024f80 at 25 degrees: the gate counts the
    // fire timer and says whether it fires; held, the gun is lowered, char+0x7dc = 0)
    let look = across(m.position, foe.at);
    let was_on = m.goals.vary.fire.on;
    let fire = cx.can_fire && fires(m, cx.game, Ask::goal(goal), foe.hips, dt, cx.label);
    if cx.can_fire && was_on && !m.goals.vary.fire.on && log_level() > 0 {
        println!("t={:.2} brain {}: ATTACK_VARY's fire timer out: holds fire, the pause timer at {} s (FUN_00024950)", m.sim_time, cx.label,
                 ai.map_or(0.0, |a| a.pause_time));
    }
    if log_level() >= 2 && (m.sim_time * 2.0).floor() != ((m.sim_time - dt) * 2.0).floor() {
        let v = &m.goals.vary;
        println!("vary t={:.2} {}: state {} fire-true {} fire-false {} fire timer {:?} pause {:?} pace {} crouch {} {} at ({:.2}, {:.2}) target {d:.1} m{}", m.sim_time, cx.label,
                 v.state.number(), name(v.fire_true), name(v.fire_false), (v.fire.on, (v.fire.left * 100.0).round() / 100.0), (v.pause.on, v.pause.left), v.pace, v.crouch,
                 if fire { "fires" } else { "holds" }, m.position.x, m.position.z, if moved.is_some() { " walking" } else { "" });
    }
    if moved.is_some() {
        return Out::Walk(WalkFire { look, angle: FIRE_ANGLE, fire });
    }
    let mut f = cover::Frame { look: Some(look), fire, crouch: m.goals.vary.crouch, dodge: None };
    // (a dodge just sent: its motion starts this frame, the caller plays it)
    if let Some((mt, false)) = m.goals.vary.dodge {
        m.goals.vary.dodge = Some((mt, true));
        f.dodge = Some(mt);
        f.look = None;
        f.fire = false;
    }
    stand_keeping_dodge(m, goals::stand);
    Out::Stand(f)
}

/// `stand` (a goal's stand: the walk let go, `brain::stop_walk`) for `m`, the drive of a dodge kept
/// (MT_DODGE_LEFT to MT_DODGE_SHORT_RIGHT: the one ATTACK_VARY sent, or EVT_SHOT_AT's GOAL_DODGE,
/// play_restart.rs): its motion starts in the body's step, which a test map NPC whose model came in
/// after the frame that sent it hasn't had yet (the stand would drop it first and the motion wait,
/// `dodging`, see the dodge over without its clip). A dodge's drive goes with its clip's end
/// (play_enemies.rs `step`). Also `goals::npc_fight`'s.
pub fn stand_keeping_dodge(m: &mut Player, stand: impl FnOnce(&mut Player)) {
    let kept = m.enemy.drive.filter(|d| (MT_DODGE_LEFT..=MT_DODGE_SHORT_RIGHT).contains(&d.mt));
    stand(m);
    if kept.is_some() {
        m.enemy.drive = kept;
    }
}

/// The state set (brain+0x4e8), logged.
fn set_state(m: &mut Player, s: State, cx: &Ctx) {
    let v = &mut m.goals.vary;
    if v.state != s && log_level() > 0 {
        println!("t={:.2} brain {}: ATTACK_VARY state {} -> {}", m.sim_time, cx.label, v.state.number(), s.number());
    }
    v.state = s;
}

/// A draw due (`event`, FUN_0002ce60's) set up and its state taken (FUN_0002ced0's answer into
/// brain+0x4e8, 0x2da7a).
fn redraw(m: &mut Player, g: Option<&mut Graph>, cx: &Ctx, foe: &Foe, event: i64) {
    let s = set_up(m, g, cx, foe, event);
    set_state(m, s, cx);
}

/// The approach again (state 1, FUN_0003f0e0(0): stood up), logged.
fn stand_up(m: &mut Player, cx: &Ctx, why: &str) {
    m.goals.vary.crouch = false;
    m.goals.vary.state = State::Stand;
    if log_level() > 0 {
        println!("t={:.2} brain {}: ATTACK_VARY approaches again: {why}", m.sim_time, cx.label);
    }
}

/// FUN_0002ced0(brain, `event`) with FUN_0002cd20 (see the module notes): the draw, the behaviour
/// held, its seconds into the timer that runs, the stand-up, the goal's start; refused, struck out
/// and drawn again; the state it comes to.
fn set_up(m: &mut Player, mut g: Option<&mut Graph>, cx: &Ctx, foe: &Foe, event: i64) -> State {
    let entry = cx.game.personality_entry(cx.personality, event);
    let mut refused: Vec<i64> = vec![];
    let mut forced: Vec<i64> = forced().to_vec();
    let log = log_level() > 0;
    loop {
        // (FUN_0002cd20: no entry, STAND_STILL; else the draw by weight, FUN_00054c40, and the drawn
        // goal's seconds, FUN_0003a920, into the timer that runs: the fire timer when it does, else the
        // pause timer when it does; with everything struck out the draw's 0 takes the entry's first
        // quick goal's seconds, `EventEntry::quick_value`. BF_TEST_VARY's goals first)
        let goal = if !forced.is_empty() {
            forced.remove(0)
        } else {
            match entry {
                None => STAND_STILL,
                Some(e) => {
                    let u = m.unit();
                    e.draw(u, &refused).unwrap_or(0)
                }
            }
        };
        let seconds = entry.and_then(|e| e.quick_value(goal));
        {
            let v = &mut m.goals.vary;
            if let Some(s) = seconds {
                if v.fire.live() {
                    v.fire.set(s);
                } else if v.pause.live() {
                    v.pause.set(s);
                }
            }
        }
        let goal = if goal == 0 { STAND_STILL } else { goal };
        let fire_true = event == EVT_ATTACK_DATA_FIRE_TRUE;
        if fire_true {
            m.goals.vary.fire_true = goal;
        } else {
            // (the fire-false draw lowers the gun: char+0x7dc = 0, 0x2cfa9)
            m.goals.vary.fire_false = goal;
            m.fire_state.lower();
        }
        // (a type with a crouch is stood up first: brain+0x3cc = 0, 0x2d022-0x2d04f)
        if cx.crouches {
            m.goals.vary.crouch = false;
        }
        let (taken, why) = start(m, g.as_deref_mut(), cx, foe, goal);
        if log {
            println!("t={:.2} brain {}: ATTACK_VARY draws {} ({}{}): {}{}", m.sim_time, cx.label, name(goal), if fire_true { "EVT_ATTACK_DATA_FIRE_TRUE" } else { "EVT_ATTACK_DATA_FIRE_FALSE" },
                     seconds.map_or(String::new(), |s| format!(", {s} s")), match taken { Some(s) => format!("state {}", s.number()), None => format!("refused ({why})") },
                     if fire_true { "; the line 0f79cae7 not said (#36)" } else { "" });
        }
        if let Some(s) = taken {
            return s;
        }
        // (refused: the route reset, FUN_0004e8f0, the goal struck out, FUN_001611d0, and the draw
        // again: 0x2d518)
        if let Some(gr) = g.as_deref_mut() {
            routes::stop(m, gr);
        }
        refused.push(goal);
    }
}

/// The start of behaviour `goal` (FUN_0002ced0's switch): the state it comes to, or None with why it
/// refused (see the module notes).
fn start(m: &mut Player, g: Option<&mut Graph>, cx: &Ctx, foe: &Foe, goal: i64) -> (Option<State>, String) {
    let mut g = g;
    match goal {
        STAND_STILL | CROUCH => {
            if let Some(gr) = g.as_deref_mut() {
                routes::stop(m, gr);
            }
            m.goals.vary.pace = 0;
            (Some(if goal == CROUCH { State::Crouch } else { State::Stand }), String::new())
        }
        RUN_LATERAL | WALK_LATERAL | RUN_BACK | WALK_BACK => {
            let v = &mut m.goals.vary;
            v.pace = if matches!(goal, RUN_LATERAL | RUN_BACK) { 3 } else { 2 };
            v.lateral = LATERAL_LENGTH;
            v.walk_radius = VARY_RADIUS;
            if let Some(gr) = g.as_deref_mut() {
                routes::stop(m, gr);
            }
            let lateral = matches!(goal, RUN_LATERAL | WALK_LATERAL);
            // (MOVE_LATERAL's start 0x297e0: a coin for the body's right or its left; MOVE_BACK's,
            // FUN_00029a00: the backward axis, the third column of its transform)
            let (dir, length) = if lateral {
                let r = right_of(m.yaw);
                (if m.unit() < COIN { r } else { -r }, m.goals.vary.lateral)
            } else {
                (Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()), BACK_LENGTH)
            };
            let what = if lateral { "MOVE_LATERAL" } else { "MOVE_BACK" };
            let end = match g.as_deref_mut() {
                Some(gr) => {
                    let place = Place::character(m.position, m.router.own.point);
                    match gr.away(place, dir, LINK_COS, length, None) {
                        Some(entries) => {
                            let end = entries.last().map(|e| e.at);
                            routes::start(m, gr, entries, what);
                            end
                        }
                        None => return (None, format!("{what}: no link walk of {length} m within {LINK_COS} of ({:.2}, {:.2})", dir.x, dir.z)),
                    }
                }
                // (the floor of the test map has no points: the demo's straight walk, out to its end
                // past the walk radius, so it covers the whole length as the fallback's straight walk
                // does; a level's link walk passes whole legs, longer as a rule, above)
                None => {
                    let end = m.position + dir * (length + m.goals.vary.walk_radius);
                    m.goals.vary.end = Some(end);
                    Some(end)
                }
            };
            let Some(end) = end else { return (None, format!("{what}: an empty route")) };
            // (FUN_0004cbc0 from the route's last point: its end must see the target)
            if !clear_from(m, g.as_deref(), end, foe) {
                m.goals.vary.end = None;
                return (None, format!("{what}: no clear line from ({:.1}, {:.1}) to the target", end.x, end.z));
            }
            // (brain+0x3c4 bit 14: the move's heading memory dropped, FUN_00019af0; FUN_00025730(route,
            // 1, 1))
            m.router.avoid.dir_was = Vec2::ZERO;
            m.router.avoid.dir_now = Vec2::ZERO;
            (Some(if lateral { State::Lateral } else { State::Back }), String::new())
        }
        DODGE | DODGE_SHORT => {
            let short = goal == DODGE_SHORT;
            let (mt, at) = match dodge_start(m, cx.dodges, cx.short_dodges, short) {
                Ok(d) => d,
                Err(why) => return (None, why),
            };
            // (FUN_0004cbc0 from the dodge's place, brain+0x7c0)
            if !clear_from(m, g.as_deref(), at, foe) {
                return (None, format!("no clear line from its place ({:.1}, {:.1}) to the target", at.x, at.z));
            }
            m.goals.vary.dodge = Some((mt, false));
            dodge_sent(m);
            // (FUN_0003f0e0(0): stood up)
            m.goals.vary.crouch = false;
            (Some(if short { State::DodgeShort } else { State::Dodge }), String::new())
        }
        RUN_FORWARD => {
            m.goals.vary.pace = 3;
            // (0x2d2f6-0x2d356, 0x2d5dc: a route to the character target of more than one entry, its second
            // with a point, the line clear; FUN_00025730(route, 1, 1))
            match g.as_deref_mut() {
                Some(gr) => {
                    if routes::plan(m, gr, Dest::Character { at: foe.at, point: foe.point }, "RUN_FORWARD").is_err() {
                        return (None, "no route to the target".into());
                    }
                    let w = m.router.walker.as_ref();
                    let ok = w.is_some_and(|w| w.entries.len() > 1 && w.entries[1].point.is_some());
                    let end = w.and_then(|w| w.entries.last()).map(|e| e.at);
                    if !ok || end.is_none_or(|e| !clear_from(m, Some(&*gr), e, foe)) {
                        routes::stop(m, gr);
                        return (None, "a route of one entry, or no clear line from its end".into());
                    }
                }
                None => m.goals.vary.end = Some(foe.at),
            }
            (Some(State::Forward), String::new())
        }
        // (the switch's default, 125 RUN_ANY among them: state 2, nothing reset)
        _ => (Some(State::Stand), String::new()),
    }
}

/// GOAL_DODGE's start (0x40420) for `m`, or GOAL_DODGE_SHORT's (0x40630) when `short`, up to its
/// command: the type's motions (`dodges` MT_DODGE_LEFT / _RIGHT, `short_dodges` MT_DODGE_SHORT_*:
/// type+0x1a8 bits 10 and 11), the DODGE cooldown (brain+0x104) not running, not crouched for the
/// short one (brain+0x3cc); a coin for the side (0x40464-0x404a4, 0x40678-0x40692: right over 0.5),
/// and FUN_0003fff0's feelers 5 m along it, the other side when blocked, none when both are. The motion
/// it sends (CT_DODGE_*: its MT) and its place, brain+0x7c0: the character's node position (its
/// vtable +0x40, the hips: `missile::root_point`) plus the side times brain+0x364 (5 m) times the view
/// frame's first column (FUN_0003fff0's last lines; #385's review, finding 2: the feet before). The
/// caller sends it (`dodge_sent`): ATTACK_VARY's set-up after its clear-line test from the place, and
/// EVT_SHOT_AT's GOAL_DODGE as it is (play_restart.rs).
pub fn dodge_start(m: &mut Player, dodges: bool, short_dodges: bool, short: bool) -> Result<(i64, Vec3), String> {
    dodge_start_facing(m, m.cam_yaw, dodges, short_dodges, short)
}

/// `dodge_start` with the frame its sides are read in given: `yaw`, the view frame's facing (the enemies' is their
/// `cam_yaw`, which is their facing; an AI squad member's `cam_yaw` is its leader's camera or its walking view,
/// so play_squad_hit.rs gives its body's `yaw`, the frame its clip's left and right are in; #471's review).
pub fn dodge_start_facing(m: &mut Player, yaw: f32, dodges: bool, short_dodges: bool, short: bool) -> Result<(i64, Vec3), String> {
    if !(if short { short_dodges } else { dodges }) {
        return Err(format!("the type has no {} motion", if short { "MT_DODGE_SHORT" } else { "MT_DODGE" }));
    }
    if m.goals.vary.dodge_cool > 0.0 {
        return Err(format!("the DODGE cooldown, {:.1} s left", m.goals.vary.dodge_cool));
    }
    if short && m.goals.vary.crouch {
        return Err("crouched".into());
    }
    let mut side = if m.unit() > COIN { 1.0 } else { -1.0 };
    let right = right_of(yaw);
    let mut tries = 0;
    while tries < 2 && blocked(m, right * side) {
        side = -side;
        tries += 1;
    }
    if tries == 2 {
        return Err("both sides blocked within 5 m (FUN_0003fff0)".into());
    }
    let at = missile::root_point(m) + right * side * DODGE_REACH;
    let mt = match (short, side > 0.0) {
        (false, true) => MT_DODGE_RIGHT,
        (false, false) => MT_DODGE_LEFT,
        (true, true) => MT_DODGE_SHORT_RIGHT,
        (true, false) => MT_DODGE_SHORT_LEFT,
    };
    Ok((mt, at))
}

/// FUN_0003fff0's feelers for `m` along `dir` (unit, across): FUN_00018c40 with the forced length
/// DODGE_REACH on its three rays (play_avoid.rs `FEELERS`' angles about the heading) from the hips 0.25
/// m lower and 0.5 m back, against the arena (a hit on walkable terrain isn't a block). Off, so clear,
/// at the pace level 1 (a stand: 0x18c40's first test) or while the feelers are off (brain+0x924).
fn blocked(m: &Player, dir: Vec3) -> bool {
    if m.router.cap <= 1 || m.router.avoid.feelers_off > 0.0 {
        return false;
    }
    let Some(arena) = world::arena() else { return false };
    avoid::forced_blocked(&arena, m.position, Vec2::new(dir.x, dir.z), DODGE_REACH)
}

/// The walk of states 5, 6 and 8 for `m`: the route walked at `radius` (the walk update 0x29920,
/// FUN_00026d80; state 8's at 2 m), steered and moved (FUN_000255d0, FUN_0004d970) at the pace (a run
/// at 3, a walk at 2; MOVE_LATERAL's own 3 when it is 0), neither held to the pace level nor slowed
/// near its end (FUN_0002d710's last call wins, 0x2e1d1), the look on the target (`goals::go_facing`:
/// the motion picked against it, the drive firing). On a floor without world points the demo's
/// straight walk to its end. The steering target while it walks; None at its end (the update's 2).
fn walk(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, radius: f32, dt: f32) -> Option<Vec3> {
    let pace = m.goals.vary.pace;
    let mv = Move { mode: if pace != 0 { pace } else { 3 }, clamp: false, near: false };
    // (the run lets the crouch go, FUN_0004d970 at 0x4db45)
    if mv.mode > 2 {
        m.goals.vary.crouch = false;
    }
    match g {
        Some(g) => {
            if !m.router.walking() {
                return None;
            }
            let s = routes::step(m, g, radius, radius);
            if !s.walking {
                return None;
            }
            goals::go_facing(m, Some(&*g), s.target, mv, Some(foe.at), true, dt);
            Some(s.target)
        }
        None => {
            let end = m.goals.vary.end?;
            if m.position.xz().distance(end.xz()) <= radius {
                m.goals.vary.end = None;
                return None;
            }
            goals::go_facing(m, None, end, mv, Some(foe.at), true, dt);
            Some(end)
        }
    }
}

/// The motion wait (0x37790) for the dodge ATTACK_VARY sent: true while it plays (sent this frame or
/// the last, or its motion on).
fn dodging(m: &mut Player) -> bool {
    match m.goals.vary.dodge {
        Some((_, false)) => true,
        Some((mt, true)) => {
            let on = m.enemy.motion.is_some_and(|p| p.mt == mt) || m.enemy.drive.is_some_and(|d| d.mt == mt);
            if !on {
                m.goals.vary.dodge = None;
            }
            on
        }
        None => false,
    }
}

/// Whether the angle between the look `look` (across) and the way to `to` from `from` is under
/// `angle` degrees (FUN_0004dc10's test on the gun's aim, which follows the look): the walk's fire.
pub fn within(look: Vec3, from: Vec3, to: Vec3, angle: f32) -> bool {
    let a = across(Vec3::ZERO, look);
    let b = across(from, to);
    if a == Vec3::ZERO || b == Vec3::ZERO {
        return true;
    }
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees() < angle
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gate's timer branch for ATTACK_VARY (no GUARD rule; the distance is no matter there): whether it fires.
    fn timer(v: &mut Vary, ai: &TypeAi, dt: f32) -> bool {
        let (fire, branch) = burst_gate(v, Ask::goal(goals::GOAL_ATTACK_VARY), false, 0.0, Some(ai), dt);
        assert_eq!(branch, Branch::Timer);
        fire
    }

    /// #569: FUN_00024950's branches in their order. A squad brain in GUARD fires, its timers as they are, whatever the
    /// goal and the distance; the five near goals fire within 60 m, their timers as they are; ATTACK_COVER and DEBUG1's
    /// cover half restart the fire timer from h_03a79b6a and stop the pause; DEBUG1's vary half and every other goal take the
    /// timer branch.
    #[test]
    fn the_gate_by_its_branches() {
        let ai = TypeAi { fire_time: 3.0, pause_time: 2.0, ..Default::default() };
        let near = 25.0f32 * 25.0;
        // (a pause running, the fire timer out: as a window's end leaves them)
        let paused = || {
            let mut v = Vary { init: true, ..Vary::default() };
            v.fire.stop();
            v.pause.set(2.0);
            v
        };
        let mut v = paused();
        assert_eq!(burst_gate(&mut v, Ask::goal(GOAL_ATTACK_GUARD_AND_COVER), true, 1.0e6, Some(&ai), 0.1), (true, Branch::Guard));
        assert_eq!(burst_gate(&mut v, Ask::goal(GOAL_ATTACK_MOVE_OUT), true, near, Some(&ai), 0.1), (true, Branch::Guard), "GUARD whatever the goal");
        assert!(v.pause.live() && v.pause.left == 2.0 && !v.fire.on, "the GUARD rule leaves the timers as they are");
        for goal in NEAR_GOALS {
            let mut v = paused();
            assert_eq!(burst_gate(&mut v, Ask::goal(goal), false, near, Some(&ai), 0.1), (true, Branch::Near), "goal {goal}");
            assert!(v.pause.left == 2.0 && !v.fire.on, "the near rule leaves the timers as they are: goal {goal}");
        }
        for ask in [Ask::goal(goals::GOAL_ATTACK_COVER), Ask::cover(goals::GOAL_DEBUG1)] {
            let mut v = paused();
            assert_eq!(burst_gate(&mut v, ask, false, near, Some(&ai), 0.1), (true, Branch::Cover), "{ask:?}");
            assert!(v.fire.live() && v.fire.left == 3.0 && !v.pause.on, "the fire timer at h_03a79b6a, the pause stopped: {ask:?}");
        }
        for goal in [goals::GOAL_ATTACK_VARY, goals::GOAL_DEBUG1, GOAL_ATTACK_MOVE_OUT, alert::GOAL_ALERT, fallback::GOAL_ATTACK_FALLBACK, 0] {
            let mut v = paused();
            assert_eq!(burst_gate(&mut v, Ask::goal(goal), false, near, Some(&ai), 0.1), (false, Branch::Timer), "goal {goal}: holds through the pause");
        }
        // (the timer branch's window, on the type's own values: the pause counted out by the AI update, `ai_step`)
        let mut v = paused();
        while !v.ai_step(Some(&ai), 0.1) {}
        assert!(v.fire.live() && v.fire.left == 3.0, "the pause out: the fire timer at the type's 3 s");
        let mut on = 0.0f32;
        while burst_gate(&mut v, Ask::goal(GOAL_ATTACK_MOVE_OUT), false, near, Some(&ai), 0.1).0 {
            on += 0.1;
            assert!(on < 3.5);
        }
        assert!((2.85..3.05).contains(&on), "a 3 s window of 0.1 s frames: 29 or 30 fire, the next runs it out: {on}");
        assert!(v.pause.live() && v.pause.left == 2.0, "the pause at the type's 2 s");
    }

    /// #569: the 60 m rule is strict and in 3D, root to root: 59.9 m fires always, exactly 60.0 m and a 59 m ground
    /// distance with 11 m of height (60.02 m) take the timer branch.
    #[test]
    fn the_60_m_rule_is_strict_and_in_3d() {
        let ai = TypeAi { fire_time: 2.0, pause_time: 2.0, ..Default::default() };
        let ask = Ask::goal(goals::GOAL_ATTACK);
        let paused = || {
            let mut v = Vary { init: true, ..Vary::default() };
            v.fire.stop();
            v.pause.set(2.0);
            v
        };
        let sq = |d: Vec3| d.length_squared();
        assert_eq!(burst_gate(&mut paused(), ask, false, sq(Vec3::new(59.9, 0.0, 0.0)), Some(&ai), 0.1), (true, Branch::Near));
        assert_eq!(burst_gate(&mut paused(), ask, false, sq(Vec3::new(60.0, 0.0, 0.0)), Some(&ai), 0.1), (false, Branch::Timer), "exactly 60 m: not under");
        assert_eq!(burst_gate(&mut paused(), ask, false, sq(Vec3::new(59.0, 11.0, 0.0)), Some(&ai), 0.1), (false, Branch::Timer),
                   "59 m on the ground, 11 m up: over 60 m in 3D");
        assert_eq!(burst_gate(&mut paused(), ask, false, sq(Vec3::new(35.0, 0.0, 48.0)), Some(&ai), 0.1), (true, Branch::Near), "59.4 m across");
    }

    /// #569: the squad's stand-in asks by its mode: Stand Ground the guard personality's goal 15, Move To ATTACK_MOVE_OUT with
    /// no draws, Cover Me ATTACK_VARY and Fire At Will DEBUG1's vary half with their windows drawn; Formation has no fight goal
    /// in the data and keeps the timer branch (Reloaded's own).
    #[test]
    fn the_stand_in_asks_by_mode() {
        use brain::Mode;
        assert_eq!(stand_in_ask(Mode::Guard), (Ask::goal(15), false));
        assert_eq!(stand_in_ask(Mode::MoveOut), (Ask::goal(54), false));
        assert_eq!(stand_in_ask(Mode::Follow), (Ask::goal(8), true));
        assert_eq!(stand_in_ask(Mode::Wingman), (Ask { goal: 120, cover_half: false }, true));
        assert_eq!(stand_in_ask(Mode::Formation), (Ask::goal(0), false));
    }

    /// #569: the hand-over (play.rs `squad_control`) ends the stand-in fight of the one taken and the one left
    /// (`Vary::fight_over`, where `ai_fire`'s burst was reset before): the fight and its held draws dropped, so the next
    /// fight starts the goal afresh and draws its window again; the burst gate's timers are the brain's and stay.
    #[test]
    fn the_hand_over_ends_the_stand_in_fight() {
        let mut v = Vary { init: true, fight: Some(3), fire_true: RUN_LATERAL, state: State::Lateral, ..Vary::default() };
        v.fire.set(2.5);
        v.fight_over();
        assert!(v.fight.is_none() && v.fire_true == 0 && v.fire_false == 0 && v.state == State::Stand, "{v:?}");
        assert!(v.fire.live() && v.fire.left == 2.5 && !v.pause.on, "the timers as they were: {v:?}");
    }

    /// The timer as the code has it: FUN_000124f0 ignores a time at or under its least; the tick runs
    /// out at 0 (bit 0 left on), `& 0xfa | 2` stops it; FUN_0002ce60's test wants bit 0 and time left.
    #[test]
    fn the_brain_timer() {
        let mut t = Timer::default();
        t.set(0.0);
        assert!(!t.live(), "no time: not set");
        t.set(2.0);
        assert!(t.live());
        t.tick(1.5);
        assert!(t.live() && !t.out);
        t.tick(0.6);
        assert!(t.on && t.out && !t.live(), "run out: on, out, no time left");
        t.stop();
        assert!(!t.on && t.out);
    }

    /// The handshake of FUN_0002ce60 with the gate FUN_00024950 and the AI update's FUN_000126f0
    /// (todo/385-vary-stand take01): a fresh brain's pause timer (its init, h_03a79b6a) runs out 2 s on
    /// into the fire timer at h_03a79b6a, so a fight begun later draws a fire behaviour first (take01's
    /// CROUCH); the fire timer counted out by the gate starts the pause at h_11300061 and a fire-false
    /// draw is due, whose seconds go into the pause; the pause counted out by the AI update starts the
    /// fire timer again, and a fire-true draw is due.
    #[test]
    fn the_draws_follow_the_timers() {
        let ai = TypeAi { fire_time: 2.0, pause_time: 2.0, ..Default::default() };
        let mut v = Vary::default();
        assert!(!v.ai_step(Some(&ai), 0.1), "the init: the pause timer starts");
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_FALSE), "a fight in the init's first 2 s draws a pause behaviour first");
        for _ in 0..18 {
            assert!(!v.ai_step(Some(&ai), 0.1));
        }
        assert!(v.ai_step(Some(&ai), 0.11), "the init's pause runs out at 2 s");
        assert!(!v.pause.on && v.fire.live() && v.fire.left == 2.0, "the fire timer at h_03a79b6a, the pause stopped");
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_TRUE), "a fight begun later draws a fire behaviour first");
        // (the gate alone counts the fire timer: the AI update leaves it)
        for _ in 0..50 {
            v.ai_step(Some(&ai), 0.1);
        }
        assert_eq!(v.fire.left, 2.0, "nothing but the gate counts the fire timer down");
        v.fire_true = CROUCH;
        v.fire.set(5.0);
        for _ in 0..49 {
            assert!(timer(&mut v, &ai, 0.1), "fires while the fire timer runs");
        }
        assert!(!timer(&mut v, &ai, 0.11), "run out: holds");
        assert!(v.pause.live(), "the pause started");
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_FALSE));
        assert_eq!(v.fire_true, 0, "the other kind's behaviour dropped");
        // (DODGE_SHORT drawn: its 1 s into the pause, which runs)
        v.fire_false = DODGE_SHORT;
        v.pause.set(1.0);
        assert_eq!(v.due(), None, "a pause behaviour held");
        for _ in 0..9 {
            assert!(!v.ai_step(Some(&ai), 0.1));
            assert!(!timer(&mut v, &ai, 0.1), "holds fire through the pause");
        }
        assert!(v.ai_step(Some(&ai), 0.11), "the pause runs out after its 1 s");
        assert!(v.fire.live() && !v.pause.on);
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_TRUE), "a fire behaviour drawn again");
        assert_eq!(v.fire_false, 0);
        assert!(timer(&mut v, &ai, 0.1), "and it fires");
    }

    /// A pause behaviour that isn't a dodge (a strafe drawn fire-false) doesn't leave the character
    /// standing for good: the pause runs its 2 s and the fire timer starts again (take03's `_2`, 67.4 to
    /// 69.5 s: RUN_LATERAL fire-false, then STAND fire-true with the fire timer at 1.87).
    #[test]
    fn a_strafe_in_the_pause_ends_in_fire() {
        let ai = TypeAi { fire_time: 2.0, pause_time: 2.0, ..Default::default() };
        let mut v = Vary::default();
        v.ready(Some(&ai));
        v.pause.stop();
        v.fire.stop();
        v.pause.set(2.0);
        v.fire_false = RUN_LATERAL;
        let mut t = 0.0f32;
        while !v.ai_step(Some(&ai), 1.0 / 30.0) {
            t += 1.0 / 30.0;
            assert!(t < 2.1, "the pause runs out");
        }
        assert!((t - 2.0).abs() < 0.05, "after its 2 s: {t}");
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_TRUE));
    }

    /// The cover's gate and the fallback's update both stop the pause and run the fire timer, so
    /// ATTACK_VARY after them draws a fire-true behaviour.
    #[test]
    fn cover_and_fallback_start_the_fire() {
        let ai = TypeAi { fire_time: 2.0, pause_time: 2.0, ..Default::default() };
        let mut v = Vary::default();
        v.ready(Some(&ai));
        v.fire.set(ai.fire_time);
        v.pause.stop();
        v.start();
        assert_eq!(v.due(), Some(EVT_ATTACK_DATA_FIRE_TRUE));
    }

    /// The body's right in the demo's yaw: facing -z (yaw 0) the right is +x; facing -x (90) it is -z.
    #[test]
    fn the_bodys_right() {
        assert!((right_of(0.0) - Vec3::X).length() < 1e-6);
        assert!((right_of(std::f32::consts::FRAC_PI_2) - Vec3::NEG_Z).length() < 1e-6);
    }

    /// The walk's fire angle: under it, not at it.
    #[test]
    fn the_walk_fires_within_its_angle() {
        let look = Vec3::NEG_Z;
        assert!(within(look, Vec3::ZERO, Vec3::new(0.0, 0.0, -10.0), 20.0));
        assert!(within(look, Vec3::ZERO, Vec3::new(3.0, 5.0, -10.0), 20.0), "across only");
        assert!(!within(look, Vec3::ZERO, Vec3::new(10.0, 0.0, -10.0), 35.0), "45 degrees off");
        assert!(within(look, Vec3::ZERO, Vec3::new(10.0, 0.0, -10.0), 46.0));
    }

    /// ATTACK_GUARD's post of event 93 (#453's review): a brain out of the squad, the target strictly beyond the gun's reach (at the reach
    /// it is within: FUN_0001a850's "reach at least the distance"); a squad type's brain (brain+0x3c4 bit 8) never, nor a test-map NPC.
    #[test]
    fn the_guard_goals_post_only_beyond_the_reach_and_out_of_the_squad() {
        assert!(guard_posts(true, false, 40.01, 40.0));
        assert!(!guard_posts(true, false, 40.0, 40.0), "at the reach is within");
        assert!(!guard_posts(true, false, 12.0, 40.0));
        assert!(!guard_posts(true, true, 90.0, 40.0), "a squad type's brain tests no reach there (0x319b3, 0x31c05)");
        assert!(!guard_posts(false, false, 90.0, 40.0), "a test-map NPC has no hide");
    }
}
