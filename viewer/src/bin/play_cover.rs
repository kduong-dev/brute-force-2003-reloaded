//! GOAL_ATTACK_COVER (19) and GOAL_DEBUG1's (120) cover-else-vary (#384, part A of #26;
//! viewer/docs/brain/cover.md "Cover"): a level character's brain fights from the level's
//! `<cover-point>`s as default.xbe's does. Every function cited is in viewer/docs/code-map/ai.md,
//! "AI"; the reading is todo/26-enemy-behaviour/leads.md §3, corrected where the code says
//! otherwise (brain/cover.md lists the corrections).
//!
//!  - **The pick** (ATTACK_COVER's start 0x2f8e0 = FUN_0002f270(brain, 0.75, 30, 0); `pick`): a
//!    target is needed, within the held gun's reach when it's seen (FUN_00023d00). A flood from the
//!    character's own world point through the links within 30 m (FUN_000594a0, `Graph::flood`)
//!    takes the first cover point the filter 0x26240 passes (`accepts`): valid, not claimed, not
//!    the point held, 0.75-30 m from the character's node position, the hips (3D, both bounds
//!    taken: 0x5e070; nothing exempts a point it stands by), inside its home area (FUN_00023630),
//!    its set-valid on, not on the brain's 10 s blacklist (brain+0x570, FUN_00048000) and, on the
//!    first pass of a brain out of the squad, not one of its last four points (brain+0x57c); then
//!    for every enemy it knows (FUN_00026060, their hips too) 5-50 m from it, not past it (the
//!    enemy nearer than the point within ~75 degrees of its bearing), and inside the point's cone
//!    (under fov-angle / 2 off its facing). No sight test. A route to it (FUN_000416a0), the point
//!    claimed, the re-pick timer 23 s (10 s with a squad record, FUN_0002f250).
//!  - **The walk** (FUN_0002fd40's first branch, `walk_to`): the route at 1 m an entry, 0.15 m
//!    the point; a run, the dash when the point is over 5 m off, the pick was over 13 m and the
//!    character under half its hit points; the look on the target unless dashing (brain+0x488),
//!    so it backs and side-steps to cover facing the enemy (`walk`, FUN_001195c0's pick), **firing
//!    at it** (the attack check at 20 degrees, 0x3139d; #385); the run lets the crouch go
//!    (FUN_0004d970). Arrived: the hold timer 1-2.5 s, state 1. The walk back from a peek (state 3)
//!    fires too, at 35 degrees of the look it has (0x30f38); the step out (4) doesn't.
//!  - **At the point** (`update`, the state brain+0x518): flanked (FUN_0002f960, an enemy seen
//!    outside the cone) ends it; 1 settles (the point on the recent list); 2 holds: the target seen
//!    within 8 m blacklists the point and fails it, a crouch where the point says (h_18ed19af), more
//!    than 0.9 m off the point fails it, a seen enemy is faced and fired at and keeps the hold timer
//!    full; after 10 s at the point (or the hold out) a re-pick with an enemy in sight or the
//!    re-pick timer out, else the peek: the pop-up (8) at a crouch point, the open fire (10) with
//!    no side, else a side (the target's, with both: where it was last seen once seen out there)
//!    and a dodge motion (6) or a step out (4,
//!    until 2 m from the point and clear of the cover in front), 5-7 s out firing (7), and back
//!    (3, or the opposite dodge 5). Only state 7 counts the peek timer down (0x30c94): the pop-up
//!    (8) and the crouched fire at a h_f9f3561f point (9) last until the character is flanked, as
//!    read.
//!  - **The hook** (FUN_000313e0, `hit`, `shot_at`, `takes`): the third hit in state 2 blows the
//!    cover (blacklisted, done); a hit or a shot at it cuts the peek short; it swallows the events
//!    it handles (the message handler 0x3dce0 returns at once when the goal's hook says 1).
//!  - **DEBUG1** (`debug1_start`, `fight`): its start (0x36a70) tries cover only when the brain is
//!    hurt below half or outnumbered (FUN_00036970 with the threat score FUN_0004a3a0 and its sum
//!    FUN_0004a280, `outnumbered`), else ATTACK_VARY, whose start refuses at the home area's edge with
//!    the target outward, and DEBUG1's with it (#385); the cover ended (done or failed), ATTACK_VARY
//!    (0x36b70), kept until DEBUG1's start runs again: a goal run over it ends (play_restart.rs), or
//!    the attack goal is drawn again. The update's own retry of cover from ATTACK_VARY, 5 s on, is dead
//!    as compiled (0x36c48-0x36c62 needs its timer's time left below zero, which the timer list's tick
//!    never leaves: answers-385 §2.3), so the demo has none (#385; before, it tried every frame).
//!
//! The pick calls for help (EVT_ALARM_CLOSE_RANGE, #388, play_alarm.rs) when its target is seen.
//!
//! What the demo leaves out (brain/cover.md "Cover", brain/not-done.md "Not done"): the squad's
//! broadcasts (EVT_ORDER_*: no level character has a squad record), the view's turn onto the look before the walk's first round
//! (FUN_0004dc10's angle: the demo's aim is on the target at once), the arrival's slow-down (FUN_0002fba0: only a walk
//! takes it, as for the follow), the facing the pick sets (char+0x1b4's +0x3c), the threat score's
//! Molotov runner and grenadier cases (the score doesn't read the quick goal the grenade throw
//! has since #386). A goal pushed on top restarts DEBUG1's start when it's popped (FUN_000377b0 at
//! 0x37d85): the grenade throw (play_throw.rs, #386) ends the cover goal when an event starts it,
//! so `fight` runs the start again once it's done, and a cover grenadier's own push (h_e1575d8d,
//! `Cover::throw_asked`: from the walk, state 7 and state 8) pauses the cover goal instead.
//!
//! Test hooks: BF_COVER_LOG=1 (each pick, the states, the peeks, the exits, DEBUG1's halves and
//! FUN_00036970's numbers; =2 also why each point the flood met was passed over, and a row every
//! half second of each cover goal: its state, timers, crouch, where it is and how far its target);
//! BF_TEST_TURN=<s>[,<r>] (at s, every level character with a brain within r m, 60 by default, of
//! the controlled character turns to face it: the takes' `!yaw` staging, todo/132 notes);
//! BF_TEST_PUT=<s>,<name>,<x>,<z>[,<heading>[,<hp>]][;...] (at s the level character whose brain is
//! named `name`, as BF_BRAIN_LOG names it, is put on the floor at x, z, given hp hit points when set:
//! the takes' `!place` and `hp`).

use std::collections::VecDeque;

use bf_viewer::bf::character::Game;
use bf_viewer::bf::level::CoverPoint;
use bf_viewer::bf::nav::{self, Dest, Graph};

use super::*;

/// The BF_TEST_TURN and BF_TEST_PUT hooks, between the frame's input and the characters' step.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (put_hook, turn_hook).chain().after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
}

/// The goals this module runs (the GOAL_ name table 0x3bcbb4): ATTACK_COVER, DEBUG1.
pub const GOAL_ATTACK_COVER: i64 = goals::GOAL_ATTACK_COVER;
pub const GOAL_DEBUG1: i64 = goals::GOAL_DEBUG1;
/// The events the hook FUN_000313e0 takes (the EVT_ name table 0x3bdb9c): DAMAGE_LIGHT 14,
/// COVER_BLOWN 16, TGT_ENTRENCHED 18, SHOT_AT 24, SHOT_BLOCKAGE 33, SHOT_BLOCKED_BY_FRIEND 34,
/// TGT_TOO_CLOSE 85 (its byte table 0x315a8 by event - 13).
pub const EVT_DAMAGE_LIGHT: i64 = 14;
const EVT_COVER_BLOWN: i64 = 16;
const EVT_TGT_ENTRENCHED: i64 = 18;
const EVT_SHOT_AT: i64 = 24;
const EVT_SHOT_BLOCKAGE: i64 = 33;
const EVT_SHOT_BLOCKED_BY_FRIEND: i64 = 34;
const EVT_TGT_TOO_CLOSE: i64 = 85;

/// ATTACK_COVER's start radii (0x2f8e0: FUN_0002f270(brain, 0.75, 30.0, 0); 0x3f400000,
/// 0x41f00000): the cover point within these of the character (3D, the filter 0x5e070), and the
/// flood within the farther of its own point (the filter's +0x110, FUN_000594a0).
const MIN_RADIUS: f32 = 0.75;
const MAX_RADIUS: f32 = 30.0;
/// The re-pick timer (FUN_0002f250: 23.0, 10.0 for a character with a squad record char+0x59c),
/// set by the pick (brain+0x55c) and when a re-pick finds nothing.
const REPICK: f32 = 23.0;
const REPICK_SQUAD: f32 = 10.0;
/// FUN_00026060: a point 5-50 m from each enemy (3D; 25 and 2500 squared, its +0x244 bit 0)...
const ENEMY_NEAR: f32 = 5.0;
const ENEMY_FAR: f32 = 50.0;
/// ... and not past it: rejected when the enemy is nearer than the point with the cosine of the
/// two bearings over this (0.25: within about 75.5 degrees).
const PAST_COS: f32 = 0.25;
/// ATTACK_COVER's state 1 pushes the point on the recent deque (brain+0x57c, FUN_000384a0) and
/// pops its oldest while it holds more than this (0x2ff85: `cmp [+0x54c], 4`).
const RECENT: usize = 4;
/// FUN_00048030 puts a point on the blacklist (brain+0x570) for this long (10.0, 0x41200000);
/// the AI update's FUN_00048080 counts it down by the frame's time and drops it at 0.
const BLACKLIST: f32 = 10.0;
/// The walk's radii (FUN_0002fd40 0x31133, 0x31185): 1.0 an entry, 0.15 for its last, the point.
const WALK_RADIUS: f32 = 1.0;
const LAST_RADIUS: f32 = 0.15;
/// The walk's attack check (0x31393: FUN_00024f80 at 20 degrees, 0x41a00000), and the walk back's
/// (state 3, 0x30f26: 35, 0x420c0000).
const WALK_FIRE: f32 = 20.0;
const BACK_FIRE: f32 = 35.0;
/// The walk's dash (0x310d1-0x310fe): the point over this across (25 = 5 m squared) ...
const DASH_FAR: f32 = 5.0;
/// ... the pick's distance (brain+0x540) over this ([0x3a53c4] = 13.0) ...
const DASH_PICK: f32 = 13.0;
/// ... and the character's hit points under this share (FUN_000238e0 < 0x32: percent).
const DASH_HP: i32 = 50;
/// FUN_0004d970's modes: a walk, a run, the dash.
const WALK: i32 = 2;
const RUN: i32 = 3;
const DASH: i32 = 4;
/// State 2: the target seen within this (3D; [0x3a5290] = 64, its square) blacklists the point
/// and fails the goal (0x300d5).
const TOO_NEAR: f32 = 8.0;
/// State 2: more than this across off the point (0.81, [0x3a5538], its square) fails it.
const OFF_POINT: f32 = 0.9;
/// State 2: the hold ends once the time at the point reaches this ([0x3a4fdc] = 10.0).
const AT_COVER: f32 = 10.0;
/// The hook: the third hit in state 2 blows the cover (0x314f1: `cmp eax, 3`).
const HITS: u32 = 3;
/// FUN_00047b40 / FUN_00047d40: a dodge when the point allows one and a draw is over this (70%)
/// ...
const DODGE_ROLL: f32 = 0.3;
/// ... a short one when a second draw is at most this (30% of those).
const SHORT_ROLL: f32 = 0.3;
/// FUN_00047f20: a dodge out that wasn't a short one is forgotten (walked back) when a draw is
/// under this (70%).
const FORGET_DODGE: f32 = 0.7;
/// State 4, the step: on while within this of the point (4.0, its square) ...
const STEP_POINT: f32 = 2.0;
/// ... or of where the step started (2.25, [0x3a53c0])...
const STEP_START: f32 = 1.5;
/// ... or while FUN_0004cab0's ray along the point's facing (15 m, 0x41700000) meets something
/// within this (5.0, 0x40a00000): the cover itself. The ray starts at the character's node
/// position, the hips (its vtable +0x40 at 0x308b6: `Ctx::hips`).
const PROBE: f32 = 5.0;
/// State 3, the walk back: done when the move passes within this of the point (FUN_00025870 at
/// 0.2, 0x3e4ccccd) ...
const BACK_RADIUS: f32 = 0.2;
/// ... at a walk within this (d^2 < 1.0, [0x3a4f78]).
const BACK_WALK: f32 = 1.0;
/// State 5: back at the point when within this after the dodge (0.04, [0x3a50c0], its square).
const RETURN_NEAR: f32 = 0.2;
/// State 7: with no clear ray to the target a peek timer over this (3.0, [0x39a848]) is cut to
/// ONE_MORE (1.0).
const OUT_CUT: f32 = 3.0;
const ONE_MORE: f32 = 1.0;
/// FUN_0002f960's extra field of view (degrees, 0x41f00000) when state 2 asks.
const FLANK_EXTRA: f32 = 30.0;
/// The random spans (FUN_00023900(a, b), s), by where each is drawn: the arrival's hold
/// (0x3123b), the pop-up's peek (0x303c3), the open fire's hold (0x3042b), the step's (FUN_00047b40),
/// the time out (states 4 and 6, 0x30a33, 0x30ac7), the walk back's hold (FUN_00047f20), the hold
/// after the walk back (0x30fcf), after the return dodge (0x30b86) or its walk (0x30b5a), after the
/// pop-up (0x3087e) and the open fire (0x30e09), the hook's peek cuts (0x3153d, 0x3148e).
const SETTLE: (f32, f32) = (1.0, 2.5);
const POPUP: (f32, f32) = (5.5, 6.0);
const OPEN: (f32, f32) = (3.0, 4.0);
const STEP: (f32, f32) = (1.0, 2.0);
const OUT: (f32, f32) = (5.0, 7.0);
const BACK: (f32, f32) = (0.0, 3.0);
const BACK_HOME: (f32, f32) = (2.0, 3.0);
const RETURN_HOME: (f32, f32) = (1.75, 2.5);
const POPUP_END: (f32, f32) = (1.0, 2.5);
/// The hold timer after a cover grenadier's pop-up throw (0x307ab: FUN_00023900(2.0, 3.0), the
/// pushes 0x40000000 and 0x40400000).
const GRENADIER_HOLD: (f32, f32) = (2.0, 3.0);
const OPEN_END: (f32, f32) = (0.0, 1.0);
const HIT_PEEK: (f32, f32) = (0.5, 1.0);
const SHOT_PEEK: (f32, f32) = (1.0, 2.0);
/// The hook's thresholds: a hit cuts a peek timer over 1 s, a shot at it one over 2 s; a shot at
/// it in state 2 keeps the hold timer at 1.5 s at least ([0x3a4f78], [0x3a5008], [0x3a4fb4]).
const HIT_PEEK_OVER: f32 = 1.0;
const SHOT_PEEK_OVER: f32 = 2.0;
const SHOT_HOLD: f32 = 1.5;
/// The dodge commands (the CT_ table 0x3bc9dc) and the motions the command handler 0x122040 plays
/// for them: CT_DODGE_LEFT (23) MT_DODGE_LEFT 15, _RIGHT (24) 16, CT_DODGE_SHORT_LEFT (33)
/// MT_DODGE_SHORT_LEFT 17, _RIGHT (34) 18 (its cases 0x122321-0x122357: by the names, nothing
/// mirrored; take06's Ugly's VARY dodge MT 18 moved it to its right).
pub const MT_DODGE_LEFT: i64 = 15;
pub const MT_DODGE_RIGHT: i64 = 16;
pub const MT_DODGE_SHORT_LEFT: i64 = 17;
pub const MT_DODGE_SHORT_RIGHT: i64 = 18;
/// The running side and back motions the view-facing walk plays (the MT_ table): MOVE_LEFT 26,
/// MOVE_LEFT_BACK 27, MOVE_LEFT_BACK_SLOW 28, MOVE_LEFT_SLOW 29, MOVE_RIGHT 30, MOVE_RIGHT_BACK 31,
/// MOVE_RIGHT_BACK_SLOW 32, MOVE_RIGHT_SLOW 33 (play_enemies.rs names the rest).
pub const MT_MOVE_LEFT: i64 = 26;
pub const MT_MOVE_LEFT_BACK: i64 = 27;
pub const MT_MOVE_RIGHT: i64 = 30;
pub const MT_MOVE_RIGHT_BACK: i64 = 31;
/// How far ahead along its way the walk's drive is aimed (play_goals.rs's CARROT, the demo's).
const CARROT: f32 = 5.0;
/// FUN_0004a3a0's threat bands (see `threat`): the rounds a second x damage x accuracy over 20, 10,
/// 5 (1.0, 0.5, 0.3, else 0.1); the Damage radius over 9, 6, 3, 0.01 m (x2.5, x2, x1.5, x1.25); the
/// gun's accuracy max under 80 (x2/3); bullet-type 2 (x1.25, the weapon data's +0x40); the
/// character's target the scorer (x1.5); the distance bands without a scope under 15 (x1.5, at
/// least 0.5), 15-35 (x1.1), over 50 (x0.75), with one over 60 (x1.5, at least 0.5), 15-35 (x0.75),
/// 35-60 (x1.1).
const THREAT_HITS: [(f32, f32); 3] = [(20.0, 1.0), (10.0, 0.5), (5.0, 0.3)];
const THREAT_LEAST: f32 = 0.1;
const THREAT_RADIUS: [(f32, f32); 4] = [(9.0, 2.5), (6.0, 2.0), (3.0, 1.5), (0.01, 1.25)];
const THREAT_ACCURACY: f32 = 80.0;
const THREAT_INACCURATE: f32 = 2.0 / 3.0;
const THREAT_LOBBED: i64 = 2;
const THREAT_LOB: f32 = 1.25;
const THREAT_MINE: f32 = 1.5;
const THREAT_NEAR: f32 = 15.0;
const THREAT_MID: f32 = 35.0;
const THREAT_FAR: f32 = 50.0;
const THREAT_SCOPED_FAR: f32 = 60.0;
const THREAT_CLOSE_LEAST: f32 = 0.5;
/// FUN_00036970: its own threat is scored at this distance (local_128 = 25.0), and it's
/// outnumbered when the target's is over twice it or the sum over its contacts over four times it.
const SELF_AT: f32 = 25.0;
const TARGET_OVER: f32 = 2.0;
const SUM_OVER: f32 = 4.0;
/// FUN_0004a280's filter 0x49bf0: a contact counts while seen with a clear ray or unseen under
/// 2.0 s ([0x3a5008]); its 3.5 s ([0x3a5340]) for a contact that dodges, is stunned, knocked down
/// or in cover isn't the demo's (no such goal on the player's side).
const SUM_UNSEEN: f32 = 2.0;
/// BF_TEST_TURN's reach when not given (m).
const TURN_REACH: f32 = 60.0;

/// brain+0x534's bits: 0 the cover blown (the hook's third hit, COVER_BLOWN without a new point:
/// the update's done), 1 / 2 a dodge out to the left / right, 3 / 4 a peek to the left / right
/// (FUN_00047b40 / FUN_00047d40), 5 the target seen while out (state 7), 7 the dodge out a short
/// one.
const BLOWN: u32 = 1 << 0;
const DODGED_LEFT: u32 = 1 << 1;
const DODGED_RIGHT: u32 = 1 << 2;
const PEEK_LEFT: u32 = 1 << 3;
const PEEK_RIGHT: u32 = 1 << 4;
const SEEN_OUT: u32 = 1 << 5;
const SHORT: u32 = 1 << 7;
/// brain+0x534 bit 8 (0x3132d: `or [brain+0x534], 0x100` after FUN_00024540 returned 1, 0x31308: the walk's
/// push of THROW_GRENADE was **accepted**, its start returning 1; the walk tests it at 0x312c8, so it
/// asks again every frame until then): a cover grenadier's walk has thrown. The cover pick clears it
/// (FUN_0002f270's found path, 0x2f635-0x2f641: `and ecx, 0xfffffeff`; the path through 0x2f7c8 clears
/// bit 0 only), so the start's pick and every re-pick lets the walk to the new point push once more
/// (`pick`).
const THROWN_WALK: u32 = 1 << 8;
/// What a cover grenadier's push of GOAL_THROW_GRENADE (FUN_00024540(brain, 0x2c, 1, the target, 0,
/// 1.3, 0)) asks of the brain (play_throw.rs `push`): from the walk to cover (0x312b9-0x31333: every
/// frame until the start accepts it, no cooldown reset), and from state 7 and state 8
/// (0x30c90-0x30d4b, 0x306f3-0x30789), which clear the throw's cooldown first (holder+0x24: left and
/// length 0, stopped) and stop the peek timer.
pub const THROW_LIFETIME: f32 = 1.3;

/// A brain's cover fields (brain+0x510..+0x58c: FUN_0002f270, FUN_0002fd40, FUN_000313e0), its
/// crouch (brain+0x3cc), and GOAL_DEBUG1's (holder+0x758..+0x768). Kept with the brain
/// (play_brain.rs `Brain::cover`).
#[derive(Clone, Debug, Default)]
pub struct Cover {
    /// the goal whose start ran (ATTACK_COVER or DEBUG1): None, its start runs at the fight's next
    /// frame (a fight begun, or taken up again after the walk home)
    pub goal: Option<i64>,
    /// brain+0x510: the cover point held (claimed, its +0x28 bit 0), by its node
    pub point: Option<u32>,
    /// brain+0x514: the hold timer (s left; the update takes the frame's time off it at the point)
    hold: f32,
    /// brain+0x518: the state, 0 the walk, 1-10 at the point (see the module notes)
    state: u8,
    /// brain+0x51c: the step's direction (the point's right, or against it)
    step: Vec3,
    /// brain+0x528: where the step started (None: not yet)
    start: Option<Vec3>,
    /// brain+0x534: the flags (BLOWN, DODGED_LEFT ...)
    flags: u32,
    /// brain+0x538: the hits taken in state 2
    hits: u32,
    /// brain+0x53c: the time at the point since state 1 (s)
    at_cover: f32,
    /// brain+0x540: the pick's distance across to its point (m)
    pick_dist: f32,
    /// brain+0x544 / +0x548: the pick's radii, the re-pick's again
    radii: (f32, f32),
    /// brain+0x54c: the peek timer (s left; None stopped). Only state 7 counts it down (0x30c94):
    /// the pop-up (8) reads it and never does
    peek: Option<f32>,
    /// brain+0x55c: the re-pick timer (s left; None stopped), counted down at the point
    repick: Option<f32>,
    /// brain+0x570: the blacklist, {point, s left} (FUN_00048030, FUN_00048080)
    blacklist: Vec<(u32, f32)>,
    /// brain+0x57c: the last points held, the oldest first (FUN_000384a0, FUN_00038470)
    recent: VecDeque<u32>,
    /// brain+0x3cc: the crouch asked (FUN_0003f0e0, for a type with an MT_CROUCH motion)
    crouched: bool,
    /// the dodge motion the states 5 and 6 wait for (0x37790, the motion wait): its MT, and
    /// whether it has started
    dodge: Option<(i64, bool)>,
    /// where the character was at state 3's last frame (FUN_00025870's from: the walk back's pass
    /// test)
    last: Option<Vec3>,
    /// GOAL_DEBUG1's: ATTACK_VARY's half runs (holder+0x758 = 1). (Its 5 s timer, holder+0x75c, set
    /// with it at 0x36adc / 0x36b1b, is read only by the update's dead retry: not kept, #385.)
    vary: bool,
    /// a cover grenadier's push of GOAL_THROW_GRENADE this frame (#386): `Some(true)` from state 7 or
    /// 8, which clear the throw's cooldown first, `Some(false)` from the walk, every frame until the
    /// start accepts it (`THROWN_WALK`, `thrown_on_walk`). The brain takes it after the frame's `fight`
    /// (play_brain.rs `think`, play_throw.rs `push`)
    pub throw_asked: Option<bool>,
}

impl Cover {
    /// The walk's push was accepted (0x3132d: brain+0x534 bit 8 set): it isn't asked again this walk.
    pub fn thrown_on_walk(&mut self) {
        self.flags |= THROWN_WALK;
    }

    /// Whether the cover goal runs now: ATTACK_COVER, or DEBUG1's cover half (the hook's test,
    /// DEBUG1's hook 0x36ca0 passing to ATTACK_COVER's while holder+0x758 is 0).
    pub fn holds(&self) -> bool {
        match self.goal {
            Some(GOAL_ATTACK_COVER) => true,
            Some(GOAL_DEBUG1) => !self.vary,
            _ => false,
        }
    }

    /// The frame's time on its own clock: the blacklist's (FUN_00048080, from the AI update 0x1b10d,
    /// every frame whatever the goal). (The DODGE cooldown, brain+0x104, is ATTACK_VARY's too:
    /// `vary::Vary::dodge_cool`, since #385.)
    pub fn tick(&mut self, dt: f32) {
        for b in self.blacklist.iter_mut() {
            b.1 -= dt;
        }
        self.blacklist.retain(|b| b.1 > 0.0);
    }
}

/// An enemy the brain knows (a kind-1 contact) as the cover goals see it (`Ctx`).
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    /// who
    pub who: Who,
    /// where it is now (its `Player::position`): the looks and the log
    pub at: Vec3,
    /// its node position, the hips (its vtable +0x40, 0x10fda0: the feet + the playing clip's
    /// root-height, play_missile.rs `root_point`): what the pick's enemy test (FUN_00026060), the
    /// flank test (FUN_0002f960), the 8 m rule and the threat score measure from
    pub hips: Vec3,
    /// its point for the world's sight ray (FUN_0004cea0: its head node, `brain::ray_point`, #244):
    /// what the flank test's sight ray ends at (`Sensor::sees_at`)
    pub head: Vec3,
    /// where it was last seen (its entry's +0x3c, the sensor's): the peek's side once it was seen
    /// out of cover (FUN_000237b0)
    pub last: Vec3,
    /// seen now (its entry's +0x80 bit 5) with the ray clear (bit 3: the demo's sight has both in
    /// one)
    pub seen: bool,
}

/// What the goals see of the fight this frame (think's, play_brain.rs).
pub struct Ctx<'a> {
    /// the brain's name for the log
    pub label: &'a str,
    /// its own node position, the hips (its vtable +0x40: `Contact::hips`), which the pick
    /// (FUN_0002f270 hands it to the filter's 0x5e070), the 8 m rule and the step's probe measure
    /// from
    pub hips: Vec3,
    /// the goal's target (the brain's)
    pub target: Option<Contact>,
    /// the enemies it knows (kind-1 contacts)
    pub contacts: Vec<Contact>,
    /// its home area (FUN_00023630)
    pub leash: &'a goals::Leash,
    /// a squad type's brain (brain+0x3c4 bit 8: no recent deque) and a squad record (char+0x59c:
    /// the re-pick at 10 s)
    pub squad_type: bool,
    pub squad_record: bool,
    /// its type's motions (type+0x1a8 bits 8, 13, 10, 11 from its MOTION table, FUN_00130c50): a
    /// crouch (MT 6), a crouch walk (MT 7), the dodges, the short dodges
    pub crouches: bool,
    pub crouch_walks: bool,
    pub dodges: bool,
    pub short_dodges: bool,
    /// its hit points' share (FUN_000238e0: char+0x54 x 100 / char+0x50, truncated)
    pub hp_share: i32,
    /// the held gun's reach (FUN_00023d00's FUN_0001a760, play_reticle.rs `reach`)
    pub reach: f32,
    /// FUN_00036970's verdict on the target (`outnumbered`), worked out by the caller, and its
    /// numbers for the log (its own threat at 25 m, its target's, the sum over its contacts)
    pub outnumbered: bool,
    pub numbers: [f32; 3],
    /// the cover grenadier bit, brain+0x464 bit 2 (h_e1575d8d, play_throw.rs `State::grenadier`):
    /// the walk, state 7 and state 8 push GOAL_THROW_GRENADE (#386) where the others fire
    pub grenadier: bool,
}

/// What the cover goal asks of the character this frame when it doesn't walk (think applies it):
/// the look (brain+0x488, a direction; None as it faces), fire at the target (FUN_00024f80 called),
/// crouched (brain+0x3cc), and a dodge motion to start (CT_DODGE_*: its MT).
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub look: Option<Vec3>,
    pub fire: bool,
    pub crouch: bool,
    pub dodge: Option<i64>,
}

/// One frame of the cover goals (`fight`): the character walked (firing as the `WalkFire` says: the
/// walk to the point and the walk back, #385; None, holding fire: the dash, the step out), stood as
/// `Frame` says, or ATTACK_VARY's turn (DEBUG1's other half: the caller runs play_goals.rs `fight`),
/// or the goal is over (ATTACK_COVER done or failed: the attack goal drawn again next frame).
pub enum Turn {
    Walked(Option<vary::WalkFire>),
    Stand(Frame),
    Vary,
    Over,
}

/// What a frame of the cover goal's update asked of the character (`update`): it walked (firing as
/// the `WalkFire` says, or holding fire), or it stood as the `Frame` says.
enum Did {
    Walked(Option<vary::WalkFire>),
    Stood(Frame),
}

/// Whether BF_COVER_LOG is set (1 the goal's events, 2 also the pick's candidates).
fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_COVER_LOG").ok().map_or(0, |v| v.parse().unwrap_or(1)))
}

/// Whether BF_COVER_LOG asks for the pick's candidates (level 2): GOAL_HIDE's search lists its own too (play_hide.rs).
pub fn candidates_logged() -> bool {
    log_level() >= 2
}

/// Whether goal `goal` is this module's (ATTACK_COVER, DEBUG1).
pub fn runs(goal: i64) -> bool {
    goal == GOAL_ATTACK_COVER || goal == GOAL_DEBUG1
}

/// FUN_00023900(a, b): a draw in [a, b) (the shared LCG 0x46cfd8; the demo's character draw). GOAL_HIDE's hidden time
/// is one (play_hide.rs).
pub fn rand(m: &mut Player, span: (f32, f32)) -> f32 {
    span.0 + m.unit() * (span.1 - span.0)
}

/// A point's name for the log.
fn label(g: &Graph, p: u32) -> String {
    let n = &g.nodes[p as usize];
    format!("h_{:08x} ({:.1}, {:.1})", n.name, n.at.x, n.at.z)
}

/// The start of goal `goal` when the attack draw takes it (FUN_00054c40's draw strikes out a goal
/// whose start refuses, FUN_00054bc0): ATTACK_COVER's (0x2f8e0, `pick`) or DEBUG1's (0x36a70,
/// `debug1_start`). True when it starts.
pub fn start(cv: &mut Cover, m: &mut Player, g: Option<&mut Graph>, goal: i64, ctx: &Ctx) -> bool {
    cv.goal = None;
    cv.vary = false;
    let Some(g) = g else {
        // (no level points: no cover; DEBUG1 goes to ATTACK_VARY, `debug1_start`)
        if goal == GOAL_DEBUG1 && ctx.target.is_some() && !vary_refused(m, ctx) {
            cv.goal = Some(goal);
            to_vary(cv, m, ctx, "no world points");
            return true;
        }
        return false;
    };
    let ok = match goal {
        GOAL_ATTACK_COVER => pick(cv, m, g, ctx, MIN_RADIUS, MAX_RADIUS, Pick::Start),
        GOAL_DEBUG1 => debug1_start(cv, m, g, ctx),
        _ => false,
    };
    if ok {
        cv.goal = Some(goal);
    } else if log_level() > 0 || log_on() {
        println!("t={:.2} brain {}: {} refused (its start: {})", m.sim_time, ctx.label, name(goal),
                 if goal == GOAL_ATTACK_COVER { "no cover point to be had" } else { "no target, or ATTACK_VARY's start refused at its home area's edge" });
    }
    ok
}

/// Whether ATTACK_VARY's start refuses for `m` (FUN_00024080(brain, target, 1.0) at 0x2cac2): at its
/// home area's edge with its target outward (play_goals.rs `Leash::at_edge`). DEBUG1's start refuses
/// with it when it doesn't take cover (#385; answers-385 §4: `default` then comes to its weight-0
/// ATTACK_GUARD_CROUCH).
fn vary_refused(m: &Player, ctx: &Ctx) -> bool {
    ctx.target.is_some_and(|t| ctx.leash.at_edge(m.position, t.at))
}

/// The goal's name for the log.
fn name(goal: i64) -> &'static str {
    match goal {
        GOAL_ATTACK_COVER => "GOAL_ATTACK_COVER",
        GOAL_DEBUG1 => "GOAL_DEBUG1",
        _ => "a goal",
    }
}

/// Whether BF_BRAIN_LOG is set (the brains' log: the goals' starts and ends go there too).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// GOAL_DEBUG1's start (0x36a70): no target, refused; FUN_00036970 (`Ctx::outnumbered`) says take
/// cover: ATTACK_COVER's start (`pick` at 0.75-30 m), holder+0x758 = 0; refused, or not
/// outnumbered: ATTACK_VARY's start (`to_vary`), which refuses at the home area's edge with the
/// target outward, and DEBUG1's start with it (`vary_refused`, #385). (Corrects todo/26 leads §3.5,
/// which read only the update: the start tries cover only for a brain under half its hit points or
/// outnumbered.) It runs at each start of the attack goal: the fight's first frame, the attack goal
/// drawn again, and a goal that ran over it ending (play_restart.rs).
fn debug1_start(cv: &mut Cover, m: &mut Player, g: &mut Graph, ctx: &Ctx) -> bool {
    if ctx.target.is_none() {
        return false;
    }
    if ctx.outnumbered && pick(cv, m, g, ctx, MIN_RADIUS, MAX_RADIUS, Pick::Start) {
        cv.vary = false;
        if log_level() > 0 || log_on() {
            println!("t={:.2} brain {}: GOAL_DEBUG1 starts in cover (FUN_00036970: hurt or outnumbered; {})", m.sim_time, ctx.label, threat_note(ctx));
        }
        return true;
    }
    if vary_refused(m, ctx) {
        return false;
    }
    to_vary(cv, m, ctx, if ctx.outnumbered { "no cover point to be had" } else { "not hurt or outnumbered (FUN_00036970)" });
    true
}

/// DEBUG1 turns to ATTACK_VARY (its start, the holder's +0x78: the demo's approach starts afresh,
/// play_goals.rs `fight`): holder+0x758 = 1. It stays there until DEBUG1's start runs again (see the
/// module notes: the update's retry of cover is dead).
fn to_vary(cv: &mut Cover, m: &mut Player, ctx: &Ctx, why: &str) {
    cv.vary = true;
    m.goals.fight_paused();
    if log_level() > 0 || log_on() {
        println!("t={:.2} brain {}: GOAL_DEBUG1 runs ATTACK_VARY ({why}; {})", m.sim_time, ctx.label, threat_note(ctx));
    }
}

/// FUN_00036970's numbers for the log: the hit points' share, its own threat at 25 m, its
/// target's, the sum over its contacts.
fn threat_note(ctx: &Ctx) -> String {
    let [mine, theirs, sum] = ctx.numbers;
    format!("hp {}%, its threat at 25 m {mine:.2}, its target's {theirs:.2}, the sum {sum:.2}", ctx.hp_share)
}

/// ATTACK_COVER's end (0x2f900; DEBUG1's end 0x36b50 calls it too): the route reset
/// (FUN_0004e8f0), the point unclaimed and brain+0x510 = 0. The look and the speed record it
/// clears are the frame's in the demo. (Nothing stands it up: the demo's other goals stand by
/// themselves, play_testtools.rs `npc_ai`.)
pub fn end(cv: &mut Cover, m: &mut Player, g: Option<&mut Graph>) {
    if let Some(g) = g {
        routes::stop(m, g);
        if let Some(p) = cv.point {
            g.nodes[p as usize].state &= !nav::CLAIMED;
        }
    }
    cv.point = None;
    cv.goal = None;
    cv.vary = false;
    cv.crouched = false;
    cv.dodge = None;
}

/// A dead character's brain stops: its goal's end lets the cover point go (`end`; the game's goal
/// machine ends the running goal as the brain is stopped, inferred: no point stays claimed by a body).
pub fn dead(m: &mut Player, g: Option<&mut Graph>) {
    let Some(mut b) = m.brain.take() else { return };
    if b.cover.point.is_some() {
        end(&mut b.cover, m, g);
    }
    m.brain = Some(b);
}

/// Who asks for a cover pick (the log's): a goal's start, or the re-pick from state 2
/// (FUN_0002f270's flag 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Start,
    Again,
}

/// FUN_0002f270(brain, `min`, `max`, flag) for `m` (see the module notes): the target's reach
/// test, the flood, the route, the claim, the re-pick timer. `why`: who asks (the log's). True when
/// it found a point and a route to it.
fn pick(cv: &mut Cover, m: &mut Player, g: &mut Graph, ctx: &Ctx, min: f32, max: f32, why: Pick) -> bool {
    let again = why == Pick::Again;
    cv.radii = (min, max);
    let log = log_level();
    let now = m.sim_time;
    // (a target is needed, 0x2f444; seen with a clear ray, the help call EVT_ALARM_CLOSE_RANGE goes out first,
    // 0x2f35c, and then it must be within the held gun's reach, FUN_00023d00, the two node positions apart,
    // FUN_0001a850, or the goal refuses)
    let Some(target) = ctx.target else { return false };
    let apart = target.hips.distance(ctx.hips);
    if target.seen {
        alarm::call(m, target.who, "the cover pick", ctx.label);
    }
    if target.seen && apart > ctx.reach {
        if log > 0 {
            println!("t={now:.2} brain {}: no cover pick: its target {apart:.1} m off is beyond its gun's reach {:.1} m (FUN_00023d00)", ctx.label, ctx.reach);
        }
        return false;
    }
    let Some(own) = m.router.own.point else { return false };
    // (the filter measures from the character's node position, the hips, which FUN_0002f270 takes
    // from its vtable +0x40 at 0x2f2d0, and the enemies' likewise: take08's Ugly beside h_eed0869f
    // is 0.70 m from it by its feet and 0.93 m by its standing hips, so it takes the point)
    let me = ctx.hips;
    let enemies: Vec<Vec3> = ctx.contacts.iter().map(|c| c.hips).collect();
    // (the flood from the own point, FUN_000594a0; a brain out of the squad passes over its last
    // points on the first pass, +0x244 bit 2, and floods again without that, 0x2f42e)
    let first = !ctx.squad_type;
    let mut found = None;
    for recent in [first, false] {
        let gr: &Graph = g;
        found = gr.flood(own, max, |p| accepts(gr, cv, p, me, ctx.leash, &enemies, min, max, recent, log >= 2, ctx.label, now)).and_then(|path| path.last().copied());
        if found.is_some() || !recent {
            break;
        }
    }
    let Some(p) = found else {
        if log > 0 {
            println!("t={now:.2} brain {}: no cover point {} {min}-{max} m from it facing its {} enem{}", ctx.label, if again { "to move to" } else { "found" },
                     enemies.len(), if enemies.len() == 1 { "y" } else { "ies" });
        }
        return false;
    };
    if routes::plan(m, g, Dest::Point(p), "ATTACK_COVER: to its cover point").is_err() {
        if log > 0 {
            println!("t={now:.2} brain {}: no route to the cover point {}", ctx.label, label(g, p));
        }
        return false;
    }
    let at_p = g.nodes[p as usize].at;
    cv.state = 0;
    cv.pick_dist = at_p.xz().distance(me.xz());
    // (the walk's throw flag is the pick's to clear: 0x2f635-0x2f641)
    cv.flags &= !(BLOWN | THROWN_WALK);
    if let Some(old) = cv.point {
        g.nodes[old as usize].state &= !nav::CLAIMED;
    }
    cv.point = Some(p);
    g.nodes[p as usize].state |= nav::CLAIMED;
    cv.repick = Some(if ctx.squad_record { REPICK_SQUAD } else { REPICK });
    if log > 0 || log_on() {
        let cp = g.nodes[p as usize].cover_point;
        println!("t={now:.2} brain {}: {} cover point {}, {:.1} m off ({} entries), {:.1} m from its target, fov {:.0}, bits {:02x} (FUN_0002f270)", ctx.label,
                 if again { "moves to the" } else { "takes the" }, label(g, p), cv.pick_dist, m.router.walker.as_ref().map_or(0, |w| w.entries.len()),
                 at_p.distance(target.hips), cp.map_or(0.0, |c| c.fov), cp.map_or(0, |c| c.flags));
    }
    true
}

/// The cover filter 0x26240 (with its inner test 0x5e070 and FUN_00026060 for each enemy) on point
/// `p` for a character whose node position (the hips) is `me`, against enemies at `enemies` (theirs):
/// see the module notes. The distance test is 3D and takes both bounds (0x5e070: min^2 <= d^2 <=
/// max^2); nothing exempts a point the character stands by. `recent`: the first pass's +0x244 bit 2.
#[allow(clippy::too_many_arguments)]
fn accepts(g: &Graph, cv: &Cover, p: u32, me: Vec3, leash: &goals::Leash, enemies: &[Vec3], min: f32, max: f32, recent: bool, log: bool, who: &str,
         now: f32) -> bool {
    let n = &g.nodes[p as usize];
    if n.kind != nav::kind::COVER {
        return false;
    }
    let why = (|| {
        let Some(cp) = n.cover_point else { return Some("no cover record".to_string()) };
        if n.state & nav::VALID == 0 {
            return Some("not valid".into());
        }
        if Some(p) == cv.point {
            return Some("the point it holds".into());
        }
        if n.state & nav::CLAIMED != 0 {
            return Some("claimed".into());
        }
        let d2 = n.at.distance_squared(me);
        if d2 < min * min || d2 > max * max {
            return Some(format!("{:.2} m off", d2.sqrt()));
        }
        if !leash.inside(n.at) {
            return Some("outside its home area".into());
        }
        if !n.cover {
            return Some("its set-valid off".into());
        }
        if cv.blacklist.iter().any(|b| b.0 == p) {
            return Some("blacklisted".into());
        }
        if recent && cv.recent.contains(&p) {
            return Some("one of its last four".into());
        }
        for &e in enemies {
            if let Some(why) = faces(&cp, n.at, me, e) {
                return Some(why);
            }
        }
        None
    })();
    if log {
        println!("t={now:.2} brain {who}: cover point h_{:08x} ({:.1}, {:.1}): {}", n.name, n.at.x, n.at.z, why.as_deref().unwrap_or("taken"));
    }
    why.is_none()
}

/// GOAL_HIDE's use of the cover filter 0x26240 (#453, play_hide.rs; FUN_0002b5b0 builds it with FUN_00020170(char,
/// its node position, `min`, `max`), then clears its +0x244 bit 0, sets +0x248 to `extra` and +0x24c to the enemy it
/// hides from, or 0 for every enemy it knows) on point `p`, a point of kind `kind` (the search tries the hide
/// points, 2, then the cover points, 10), for a character whose node position (the hips) is `me`, against `enemies`,
/// their node positions. As `accepts`, minus what the flags leave out: the sub-filter 0x5e070 (valid, not claimed:
/// FUN_00020170 sets its claim flag, 0x201df, and HIDE's start never clears it; `min` to `max` m off in 3D), the home
/// area, and for a cover point its set-valid and the brain's blacklist; no recent-points test (+0x244 bit 2) and no
/// centroid test (bit 1), and for each enemy FUN_00026060 without its 5-50 m test (bit 0 cleared) but with `extra`
/// degrees on the cone. A kind-2 point skips the set-valid, blacklist and recent tests (0x262de: they are the kind-10
/// block's). The game's goal machine calls the running goal's end before HIDE's start (FUN_0003b750), so the cover point
/// that goal held is free to the filter; the demo ends it only once the start has found a route (play_hide.rs `start`),
/// so the point it holds, `cv.point`, counts as free here. `log`: the reason on the log, with `who` and `now`.
#[allow(clippy::too_many_arguments)]
pub fn accepts_hide(g: &Graph, cv: &Cover, p: u32, kind: u8, me: Vec3, leash: &goals::Leash, enemies: &[Vec3], (min, max): (f32, f32), extra: f32, log: bool,
                    who: &str, now: f32) -> bool {
    let n = &g.nodes[p as usize];
    if n.kind != kind {
        return false;
    }
    let why = (|| {
        let Some(cp) = n.cover_point else { return Some("no oriented record".to_string()) };
        if n.state & nav::VALID == 0 {
            return Some("not valid".into());
        }
        if n.state & nav::CLAIMED != 0 && Some(p) != cv.point {
            return Some("claimed".into());
        }
        let d2 = n.at.distance_squared(me);
        if d2 < min * min || d2 > max * max {
            return Some(format!("{:.2} m off", d2.sqrt()));
        }
        if !leash.inside(n.at) {
            return Some("outside its home area".into());
        }
        if kind == nav::kind::COVER {
            if !n.cover {
                return Some("its set-valid off".into());
            }
            if cv.blacklist.iter().any(|b| b.0 == p) {
                return Some("blacklisted".into());
            }
        }
        for &e in enemies {
            if let Some(why) = faces_with(&cp, n.at, me, e, false, extra) {
                return Some(why);
            }
        }
        None
    })();
    if log {
        println!("t={now:.2} brain {who}: hide candidate h_{:08x} ({:.1}, {:.1}) kind {kind}: {}", n.name, n.at.x, n.at.z, why.as_deref().unwrap_or("taken"));
    }
    why.is_none()
}

/// FUN_00026060 for an enemy at `e`, the point `cp` at `at`, the character at `me` (both node
/// positions, the hips: their vtable +0x40): why the point won't do against that enemy, None when
/// it does (5-50 m from it, not past it, the enemy inside the cone, FUN_00023140: the angle between
/// the facing and the line to the enemy, 3D, under half the fov-angle).
fn faces(cp: &CoverPoint, at: Vec3, me: Vec3, e: Vec3) -> Option<String> {
    faces_with(cp, at, me, e, true, 0.0)
}

/// `faces` with the filter's two variables: `band`, its +0x244 bit 0, the 5-50 m test (the cover pick leaves it on,
/// GOAL_HIDE clears it), and `extra`, its +0x248, the degrees added to the cone's half-angle (0 for the cover pick,
/// GOAL_HIDE_SLOPPY's 30: 0x26060 reads `fov-angle` x 0.5 + the filter's +0x248). The past-the-enemy test has no
/// flag: it always runs.
fn faces_with(cp: &CoverPoint, at: Vec3, me: Vec3, e: Vec3, band: bool, extra: f32) -> Option<String> {
    if band {
        let d2 = at.distance_squared(e);
        if d2 > ENEMY_FAR * ENEMY_FAR || d2 < ENEMY_NEAR * ENEMY_NEAR {
            return Some(format!("{:.1} m from an enemy", d2.sqrt()));
        }
    }
    let a = at - me;
    let b = e - me;
    let (aa, bb) = (a.length_squared(), b.length_squared());
    if bb < aa && bb > 0.0 && aa > 0.0 && a.dot(b) / (aa * bb).sqrt() > PAST_COS {
        return Some("past an enemy".into());
    }
    let angle = cone_angle(cp, at, e);
    if angle >= cp.fov * 0.5 + extra {
        return Some(format!("an enemy {angle:.2} deg off its facing (cone {:.0})", cp.fov * 0.5 + extra));
    }
    None
}

/// FUN_00023140 with the arc cosine its callers take (degrees): the angle between point `cp`'s
/// facing and the line from `at` to `e` (3D; 0 for `e` on top of it).
fn cone_angle(cp: &CoverPoint, at: Vec3, e: Vec3) -> f32 {
    let to = e - at;
    if to.length_squared() <= 1.421_085_5e-14 {
        return 0.0;
    }
    cp.facing().dot(to.normalize()).clamp(-1.0, 1.0).acos().to_degrees()
}

/// FUN_0002f960(`extra`): whether an enemy the character sees (with FLANK_EXTRA more degrees of
/// field of view when `extra`: state 2's call) lies outside point `cp`'s cone (at or beyond half
/// the fov-angle off its facing; the enemy's node position, its vtable +0x40 at 0x2f9db). The
/// demo's sight test is play_brain.rs `Sensor::sees_at`, from the enemy's hips and head (the
/// sensor's own points since #244's fix round: it measured to a chest and cast an eye-to-chest ray).
fn flanked(m: &Player, cp: &CoverPoint, at: Vec3, ctx: &Ctx, extra: bool) -> Option<Who> {
    ctx.contacts.iter().find(|c| cone_angle(cp, at, c.hips) >= cp.fov * 0.5 && m.sensor.sees_at(m, c.hips, c.head, if extra { FLANK_EXTRA } else { 0.0 })).map(|c| c.who)
}

/// The cover goal's state to `s`, logged with `why`.
fn set(cv: &mut Cover, s: u8, ctx: &Ctx, now: f32, why: &str) {
    if log_level() > 0 && cv.state != s {
        println!("t={now:.2} brain {}: cover state {} -> {s} ({why})", ctx.label, cv.state);
    }
    if s == 3 {
        cv.last = None;
    }
    cv.state = s;
}

/// FUN_0003f0e0(`on`): the crouch asked, for a type with an MT_CROUCH motion (type+0x1a9 bit 0).
fn crouch(cv: &mut Cover, ctx: &Ctx, on: bool) {
    if ctx.crouches {
        cv.crouched = on;
    }
}

/// One frame of DEBUG1 or ATTACK_COVER for `m` against `foe` (see the module notes). For DEBUG1's
/// ATTACK_VARY half the caller runs play_goals.rs `fight` (`Turn::Vary`).
pub fn fight(cv: &mut Cover, m: &mut Player, g: Option<&mut Graph>, goal: i64, ctx: &Ctx, dt: f32) -> Turn {
    let mut g = g;
    // (a goal whose start hasn't run: the fight's first frame, or the fight taken up again after
    // the walk home)
    if cv.goal != Some(goal) && !start(cv, m, g.as_deref_mut(), goal, ctx) {
        return Turn::Over;
    }
    // (0x36c32-0x36c82: DEBUG1's ATTACK_VARY half runs ATTACK_VARY's update; its retry of cover there
    // is dead as compiled, see the module notes)
    if goal == GOAL_DEBUG1 && cv.vary {
        return Turn::Vary;
    }
    let Some(g) = g else { return Turn::Vary };
    let (status, did) = update(cv, m, g, ctx, dt);
    if log_level() >= 2 && (m.sim_time * 2.0).floor() != ((m.sim_time - dt) * 2.0).floor() {
        let d = ctx.target.map_or(-1.0, |t| t.at.distance(m.position));
        println!("cover t={:.2} {}: state {} point {} off {:.2} m hold {:.2} at {:.2} peek {:?} repick {:?} crouch {} action {:?} at ({:.2}, {:.2}) yaw {:.0} target {d:.1} m{}",
                 m.sim_time, ctx.label, cv.state, cv.point.map_or("-".to_string(), |p| label(g, p)),
                 cv.point.map_or(0.0, |p| g.nodes[p as usize].at.xz().distance(m.position.xz())), cv.hold, cv.at_cover, cv.peek.map(|t| (t * 100.0).round() / 100.0),
                 cv.repick.map(|t| t.round()), cv.crouched, m.action, m.position.x, m.position.z, m.yaw.to_degrees(),
                 if ctx.target.is_some_and(|t| t.seen) { " seen" } else { "" });
    }
    match status {
        goals::Status::Running => match did {
            Did::Stood(f) => Turn::Stand(f),
            Did::Walked(fire) => Turn::Walked(fire),
        },
        _ => {
            let done = status == goals::Status::Done;
            if log_level() > 0 || log_on() {
                println!("t={:.2} brain {}: ATTACK_COVER {} at {}", m.sim_time, ctx.label, if done { "done" } else { "failed" },
                         cv.point.map_or("-".to_string(), |p| label(g, p)));
            }
            if goal == GOAL_DEBUG1 {
                // (0x36bfa: the cover over, ATTACK_VARY's start, holder+0x758 = 1, its timer 5 s;
                // the cover's end isn't called, its point stays claimed until DEBUG1's end or the
                // next pick)
                cv.crouched = false;
                to_vary(cv, m, ctx, if done { "the cover done" } else { "the cover failed" });
                Turn::Vary
            } else {
                end(cv, m, Some(g));
                Turn::Over
            }
        }
    }
}

/// FUN_0002fd40, ATTACK_COVER's update: the walk while its route has entries (FUN_00012620 on
/// brain+0x930), else the state machine at the point. The status (running, done 2, failed 0) and
/// what the character does: walked (firing or not), or stood as the `Frame` says.
fn update(cv: &mut Cover, m: &mut Player, g: &mut Graph, ctx: &Ctx, dt: f32) -> (goals::Status, Did) {
    use goals::Status::{Done, Refused as Failed, Running};
    let none = || Did::Walked(None);
    if cv.flags & BLOWN != 0 {
        return (Done, none());
    }
    let Some(p) = cv.point else { return (Failed, none()) };
    if m.router.walking() {
        return walk_to(cv, m, g, p, ctx, dt);
    }
    let now = m.sim_time;
    let point = g.nodes[p as usize].at;
    let Some(cp) = g.nodes[p as usize].cover_point else { return (Failed, none()) };
    // (the re-pick timer, 0x2fe51)
    if let Some(t) = cv.repick.as_mut() {
        *t -= dt;
    }
    if cv.state == 0 {
        return (Failed, none());
    }
    if let Some(who) = flanked(m, &cp, point, ctx, cv.state == 2) {
        if log_level() > 0 {
            println!("t={now:.2} brain {}: flanked at its cover point by {who:?} (FUN_0002f960): stands, done", ctx.label);
        }
        crouch(cv, ctx, false);
        return (Done, none());
    }
    // (the look on the point's facing, 0x2feb8; the hold timer down, 0x2ff02)
    let mut f = Frame { look: Some(cp.facing()), ..default() };
    cv.hold -= dt;
    let me = m.position;
    let off = me.xz().distance(point.xz());
    match cv.state {
        1 | 2 => {
            if cv.state == 1 {
                // (settle, 0x2ff2f: the counters, the point on the recent deque)
                cv.at_cover = 0.0;
                cv.hits = 0;
                cv.start = None;
                if !ctx.squad_type {
                    cv.recent.push_back(p);
                    while cv.recent.len() > RECENT {
                        cv.recent.pop_front();
                    }
                }
                set(cv, 2, ctx, now, "at its cover point");
            }
            // (the target seen within 8 m, after the first frame: the point blacklisted, failed; the
            // two node positions apart, 3D, their vtable +0x40 at 0x30085 and 0x3008e)
            if cv.at_cover > 0.0 {
                if let Some(t) = ctx.target.filter(|t| t.seen && t.hips.distance(ctx.hips) < TOO_NEAR) {
                    blacklist(cv, p);
                    if log_level() > 0 {
                        println!("t={now:.2} brain {}: its target {:?} {:.1} m off at its cover point: blacklisted, failed", ctx.label, t.who, t.hips.distance(ctx.hips));
                    }
                    return (Failed, none());
                }
            }
            cv.at_cover += dt;
            let crouch_point = cp.flags & CoverPoint::CROUCH != 0 && ctx.crouches && cp.flags & CoverPoint::DODGE == 0;
            if crouch_point {
                crouch(cv, ctx, true);
                if cp.flags & CoverPoint::CROUCH_FIRE != 0 && matches!(m.action, Action::Crouched) {
                    set(cv, 9, ctx, now, "a crouch-fire point, crouched");
                }
            } else {
                if cp.flags & CoverPoint::CROUCH != 0 {
                    crouch(cv, ctx, true);
                }
                if off > OFF_POINT {
                    if log_level() > 0 {
                        println!("t={now:.2} brain {}: {off:.2} m off its cover point: failed", ctx.label);
                    }
                    return (Failed, none());
                }
            }
            // (FUN_0004ad00: the nearest enemy seen with a clear ray; faced, fired at 35 degrees,
            // the hold timer kept)
            let seen = ctx.contacts.iter().filter(|c| c.seen).min_by(|a, b| a.at.distance(me).total_cmp(&b.at.distance(me))).copied();
            if let Some(c) = seen {
                let to = c.at - me;
                f.look = Some(Vec3::new(to.x, 0.0, to.z));
                f.fire = true;
                cv.hold += dt;
            }
            if cv.hold > 0.0 && cv.at_cover < AT_COVER {
                f.crouch = cv.crouched;
                return (Running, Did::Stood(f));
            }
            // (a re-pick with an enemy in sight, or the re-pick timer out; none: the timer again)
            if seen.is_some() || cv.repick.is_some_and(|t| t <= 0.0) {
                let (lo, hi) = cv.radii;
                if pick(cv, m, g, ctx, lo, hi, Pick::Again) {
                    f.crouch = cv.crouched;
                    return (Running, Did::Stood(f));
                }
                cv.repick = Some(if ctx.squad_record { REPICK_SQUAD } else { REPICK });
            }
            // (the peek)
            if crouch_point {
                cv.peek = Some(rand(m, POPUP));
                set(cv, 8, ctx, now, "the pop-up");
            } else {
                let (left, right) = (cp.flags & CoverPoint::LEFT != 0, cp.flags & CoverPoint::RIGHT != 0);
                if !left && !right {
                    cv.step = Vec3::ZERO;
                    cv.hold = rand(m, OPEN);
                    set(cv, 10, ctx, now, "no side to peek: fires from the point");
                } else {
                    let go_left = match (left, right) {
                        (true, false) => true,
                        (false, true) => false,
                        _ => {
                            // (the target's side, 0x30473-0x305ec: its place (its vtable +0x40), or
                            // with +0x534 bit 5, seen out there last time, where it was last seen
                            // (FUN_000237b0: the entry's +0x3c, carried on by its velocity +0x4c x
                            // its time unseen +0x10, which the demo's sensor doesn't keep); then
                            // the dot of (that - the point) with the point's right across, at or
                            // under 0 the left. No target: a coin's +-2 x the right, from which
                            // the point's place is taken away all the same (0x3057b-0x3058e), so
                            // far from the world's origin the place decides, as read)
                            let to = match ctx.target {
                                Some(t) => if cv.flags & SEEN_OUT != 0 { t.last } else { t.at },
                                None => cp.right() * if m.unit() <= 0.5 { -2.0 } else { 2.0 },
                            } - point;
                            to.x * cp.right().x + to.z * cp.right().z <= 0.0
                        }
                    };
                    peek(cv, m, g, p, &cp, ctx, go_left);
                    crouch(cv, ctx, false);
                }
            }
            cv.flags &= !SEEN_OUT;
        }
        3 => {
            // (the walk back, 0x30e31: the look as it faces, straight to the point at a run, a walk
            // within 1 m, firing at the target within 35 degrees of the look, 0x30f38; done once it
            // passes within 0.2 m of it)
            let last = cv.last.replace(me).unwrap_or(me);
            if nav::passed(last.xz(), me.xz(), point.xz(), BACK_RADIUS) || off <= BACK_RADIUS {
                cv.last = None;
                cv.hold = rand(m, BACK_HOME);
                set(cv, 1, ctx, now, "back at its cover point");
                f.look = None;
                f.fire = true;
                f.crouch = cv.crouched;
                return (Running, Did::Stood(f));
            }
            let mode = if off * off < BACK_WALK { WALK } else { RUN };
            let view = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
            let fire = ctx.target.is_some();
            walk(cv, ctx, m, None, point, mode, Some(view), fire, dt);
            return (Running, Did::Walked(fire.then_some(vary::WalkFire { look: view, angle: BACK_FIRE, fire })));
        }
        4 => {
            // (the step out, 0x308b2: on while the cover is in front, within 5 m along the
            // point's facing from the hips, or within 2 m of the point or 1.5 m of where it
            // started; no attack check in this state)
            let behind = ray_hit(ctx.hips, cp.facing(), PROBE).is_some();
            let start = *cv.start.get_or_insert(me);
            if behind || off < STEP_POINT || me.xz().distance(start.xz()) < STEP_START {
                walk(cv, ctx, m, None, me + cv.step * CARROT, RUN, Some(cp.facing()), false, dt);
                return (Running, Did::Walked(None));
            }
            cv.hold = rand(m, OUT);
            cv.peek = Some(cv.hold);
            set(cv, 7, ctx, now, "stepped out");
        }
        5 | 6 => {
            // (the dodge motions' wait, 0x37790: on while the dodge plays)
            if dodging(cv, m) {
                return (Running, Did::Stood(f));
            }
            if cv.state == 6 {
                cv.peek = Some(rand(m, OUT));
                set(cv, 7, ctx, now, "dodged out");
            } else if off * off <= RETURN_NEAR * RETURN_NEAR {
                cv.hold = rand(m, RETURN_HOME);
                set(cv, 1, ctx, now, "dodged back to its cover point");
            } else {
                cv.hold = rand(m, BACK);
                set(cv, 3, ctx, now, "dodged back short of its cover point");
            }
        }
        7 => {
            // (out of cover, 0x30bb1)
            if let Some(t) = ctx.target {
                if t.seen {
                    cv.flags |= SEEN_OUT;
                } else if cv.flags & SEEN_OUT == 0 {
                    if cv.flags & SHORT != 0 {
                        // (a short dodge that showed it nothing: the point's bit 6, and the same
                        // side once more, 0x30bec)
                        g.nodes[p as usize].dodged = true;
                        cv.flags &= !(SEEN_OUT | SHORT);
                        if cv.flags & DODGED_RIGHT != 0 {
                            cv.flags &= !DODGED_RIGHT;
                            peek(cv, m, g, p, &cp, ctx, false);
                        } else if cv.flags & DODGED_LEFT != 0 {
                            cv.flags &= !DODGED_LEFT;
                            peek(cv, m, g, p, &cp, ctx, true);
                        }
                    } else if cv.peek.is_some_and(|t| t > OUT_CUT) {
                        // (the ray to the target cut: the demo's sight has the ray in "seen")
                        cv.peek = Some(ONE_MORE);
                    }
                }
            }
            if cv.state == 7 {
                if let Some(t) = cv.peek.as_mut() {
                    *t -= dt;
                }
                // (a cover grenadier pushes GOAL_THROW_GRENADE in place of its fire while the peek
                // timer runs (0x30cb7-0x30d4b: the throw's cooldown cleared first) and stops the
                // peek timer, so it goes back in this frame; the others fire at 35 degrees)
                if ctx.grenadier && ctx.target.is_some() && cv.peek.is_some_and(|t| t > 0.0) {
                    cv.throw_asked = Some(true);
                    cv.peek = Some(0.0);
                } else {
                    f.fire = true;
                }
                if cv.peek.is_none_or(|t| t <= 0.0) {
                    if let Some(who) = flanked(m, &cp, point, ctx, false) {
                        if log_level() > 0 {
                            println!("t={now:.2} brain {}: flanked out of cover by {who:?} (FUN_0002f960): stands, done", ctx.label);
                        }
                        crouch(cv, ctx, false);
                        return (Done, none());
                    }
                    back_in(cv, m, ctx);
                }
            }
        }
        8 => {
            // (the pop-up, 0x306bd: stood up, standing: fire at 25 degrees, face the target; the
            // peek timer isn't counted down here)
            crouch(cv, ctx, false);
            // (standing, 0x306ce: a cover grenadier with its peek timer running pushes the throw in
            // place of the fire, 0x306f3-0x30789, the throw's cooldown cleared first, and stops the
            // peek timer; then the hold timer 2-3 s and state 1, 0x307ab)
            let throws = matches!(m.action, Action::None) && ctx.grenadier && ctx.target.is_some() && cv.peek.is_some_and(|t| t > 0.0);
            if throws {
                cv.throw_asked = Some(true);
                cv.peek = Some(0.0);
                cv.hold = rand(m, GRENADIER_HOLD);
                set(cv, 1, ctx, now, "the pop-up's throw");
                f.crouch = cv.crouched;
                return (Running, Did::Stood(f));
            }
            if matches!(m.action, Action::None) {
                f.fire = true;
            }
            if let Some(t) = ctx.target {
                let to = t.at - me;
                f.look = Some(Vec3::new(to.x, 0.0, to.z));
            }
            if cv.peek.is_none_or(|t| t <= 0.0) {
                cv.hold = rand(m, POPUP_END);
                set(cv, 1, ctx, now, "the pop-up over");
            }
        }
        9 => {
            // (crouched fire, 0x30615: crouch, face the target, fire at 25 degrees; no way out
            // but the goal's exits)
            crouch(cv, ctx, true);
            if let Some(t) = ctx.target {
                let to = t.at - me;
                f.look = Some(Vec3::new(to.x, 0.0, to.z));
                f.fire = true;
            }
        }
        10 => {
            // (the open fire, 0x30ddd: fire at 25 degrees until the hold timer is out)
            f.fire = true;
            if cv.hold <= 0.0 {
                cv.hold = rand(m, OPEN_END);
                set(cv, 1, ctx, now, "the open fire over");
            }
        }
        _ => {}
    }
    // (a dodge just sent: its motion starts this frame, think applies it)
    if let Some((mt, false)) = cv.dodge {
        cv.dodge = Some((mt, true));
        f.dodge = Some(mt);
        f.look = None;
        f.fire = false;
    }
    f.crouch = cv.crouched;
    (Running, Did::Stood(f))
}

/// The walk to the cover point (FUN_0002fd40's first branch, see the module notes): arrived, the
/// hold timer and state 1 (the goal record's +0x88 bit 1); else the move, and unless dashing the
/// look on the target and the attack check at 20 degrees (0x31341-0x3139d: **it fires on its way**,
/// #385; the burst gate's cover branch keeps it firing, play_vary.rs `in_cover`). (A route that
/// fails at its start returns 1 with the move zeroed: the next frame is the state machine's, state
/// 0, failed.)
fn walk_to(cv: &mut Cover, m: &mut Player, g: &mut Graph, p: u32, ctx: &Ctx, dt: f32) -> (goals::Status, Did) {
    let point = g.nodes[p as usize].at;
    let far = point.xz().distance(m.position.xz());
    let dash = far > DASH_FAR && cv.pick_dist > DASH_PICK && ctx.hp_share < DASH_HP;
    let s = routes::step(m, g, WALK_RADIUS, LAST_RADIUS);
    if !s.walking {
        cv.hold = rand(m, SETTLE);
        set(cv, 1, ctx, m.sim_time, "arrived");
        return (goals::Status::Running, Did::Stood(Frame { crouch: cv.crouched, ..default() }));
    }
    let view = ctx.target.filter(|_| !dash).map(|t| t.at - m.position);
    walk(cv, ctx, m, Some(g), s.target, if dash { DASH } else { RUN }, view, view.is_some(), dt);
    // (a cover grenadier asks for its throw on the walk, 0x312b9-0x31333, every frame until the goal's start
    // accepts it: the push of a start that refuses is popped (FUN_00024540's mode 1) and the flag
    // THROWN_WALK is set only when it returns 1, `thrown_on_walk`, which the brain calls after the push)
    if ctx.grenadier && ctx.target.is_some() && cv.flags & THROWN_WALK == 0 {
        cv.throw_asked = Some(false);
    }
    (goals::Status::Running, Did::Walked(view.map(|v| vary::WalkFire { look: Vec3::new(v.x, 0.0, v.z), angle: WALK_FIRE, fire: true })))
}

/// FUN_0004d970(brain, the way to `target`, `mode`, 1, 1) with the look `view` (brain+0x488): the
/// crouch asked let go at a run or the dash, and at a walk for a type without MT_CROUCH_WALK
/// (0x4db45-0x4db66: FUN_0003f0e0(0) for a level over 2, or 2 without type+0x1a9 bit 5), so a
/// character crouched at one point doesn't crouch at the next for nothing; the steering
/// (play_avoid.rs `steer`), the pace near the route's end (`routes::pace_near`, with the level's
/// points) and its level, the turn (`avoid::move_turn`), and the drive (play_enemies.rs) in the
/// motion FUN_001195c0 picks for the move against the look (play_avoid.rs `pick`): a run (a walk,
/// the dash) along it, a side step or a back step with the body turned by the clip (MT_MOVE_LEFT /
/// _RIGHT, MT_BACKPEDAL, MT_MOVE_*_BACK; their walking _SLOW ones and MT_BACKSTEP at a walk), each
/// where the type has it, else the next one down (a running back motion to its walking one), else
/// straight on. No look: straight on, as play_goals.rs `go`. (A crouch kept at a walk is still the
/// demo's standing walk: think's walk lets the character's crouch go.) `fire`: the walk fires at the
/// target (the walk to the point and the walk back, #385): the drive keeps the aim and fire the brain
/// gives it (`Drive::fire`). A pick that backs off (FUN_001195c0's backward case) takes another 0.8
/// off the speed (`Drive::back`, FUN_0012cb40), as ATTACK_FALLBACK's walk.
#[allow(clippy::too_many_arguments)]
fn walk(cv: &mut Cover, ctx: &Ctx, m: &mut Player, g: Option<&Graph>, target: Vec3, mode: i32, view: Option<Vec3>, fire: bool, dt: f32) {
    let (dir, _) = avoid::steer(m, target);
    m.router.asked = mode;
    if let Some(g) = g {
        routes::pace_near(m, g);
    }
    let level = m.router.asked.min(m.router.cap);
    if level > WALK || (level == WALK && !ctx.crouch_walks) {
        crouch(cv, ctx, false);
    }
    let size = avoid::move_size(level);
    let way = avoid::move_turn(m, dir, size, dt);
    if level <= 1 || way.length_squared() < 1e-6 || routes::shore(m, way, dt) {
        brain::stop_walk(m);
        m.router.avoid.stand();
        return;
    }
    let dashing = level >= DASH && !routes::in_prism();
    let ahead = match level {
        WALK => enemies::MT_WALK,
        RUN => enemies::MT_RUN,
        _ if dashing => enemies::MT_DASH,
        _ => enemies::MT_RUN,
    };
    let walking = level == WALK;
    let mut back = false;
    let mt = match view.filter(|v| v.xz().length_squared() > 1e-6) {
        None => ahead,
        Some(v) => {
            let p = avoid::pick(avoid::yaw_of(v.xz()), m.yaw, avoid::yaw_of(way), true, dashing);
            back = !p.forward;
            pick_mt(p.motion, walking, ahead, m)
        }
    };
    // (a run the type's table lacks, the campaign Hunter Lord's: its walk, as its MOTIONs' transitions
    // send the request, play_goals.rs `run_stand_in`)
    let mt = goals::run_stand_in(m, fallback(m, mt, ahead));
    let goal = m.position.xz() + way.normalize_or_zero() * CARROT;
    if let Some(d) = m.enemy.drive.as_mut().filter(|d| d.mt == mt && d.ready) {
        d.goal = Some(goal);
        (d.fire, d.back) = (fire, back);
    } else if !enemies::reacting(m) {
        enemies::drive(m, mt, Some(goal), true);
        if let Some(d) = m.enemy.drive.as_mut() {
            (d.fire, d.back) = (fire, back);
        }
    }
}

/// FUN_001195c0's command for a pick `motion` as the cover walk maps it to the type's motion types:
/// forward the pace's own `ahead`; a side or back step the run's variant, or at a walk (`walking`) the
/// walking one; no command keeps the motion it has.
fn pick_mt(motion: avoid::Motion, walking: bool, ahead: i64, m: &Player) -> i64 {
    match motion {
        avoid::Motion::Run => ahead,
        avoid::Motion::Side { left } => match (left, walking) {
            (true, false) => MT_MOVE_LEFT,
            (false, false) => MT_MOVE_RIGHT,
            (true, true) => enemies::MT_MOVE_LEFT_SLOW,
            (false, true) => enemies::MT_MOVE_RIGHT_SLOW,
        },
        avoid::Motion::Back => if walking { enemies::MT_BACKSTEP } else { enemies::MT_BACKPEDAL },
        avoid::Motion::SideBack { left } => match (left, walking) {
            (true, false) => MT_MOVE_LEFT_BACK,
            (false, false) => MT_MOVE_RIGHT_BACK,
            (true, true) => enemies::MT_MOVE_LEFT_BACK_SLOW,
            (false, true) => enemies::MT_MOVE_RIGHT_BACK_SLOW,
        },
        avoid::Motion::Keep => m.enemy.drive.map_or(enemies::MT_BACKSTEP, |d| d.mt),
    }
}

/// The motion `mt` if `m`'s type has a clip for it, else the next one down (a running back or side
/// motion to its walking one, the back run to the back step), else `ahead`.
fn fallback(m: &Player, mt: i64, ahead: i64) -> i64 {
    let has = |mt: i64| m.loaded.as_ref().is_some_and(|l| l.motions.has(mt));
    let down = match mt {
        enemies::MT_BACKPEDAL => enemies::MT_BACKSTEP,
        MT_MOVE_LEFT_BACK => enemies::MT_MOVE_LEFT_BACK_SLOW,
        MT_MOVE_RIGHT_BACK => enemies::MT_MOVE_RIGHT_BACK_SLOW,
        MT_MOVE_LEFT => enemies::MT_MOVE_LEFT_SLOW,
        MT_MOVE_RIGHT => enemies::MT_MOVE_RIGHT_SLOW,
        _ => mt,
    };
    [mt, down].into_iter().find(|&t| has(t)).unwrap_or(ahead)
}

/// FUN_00047b40 (`left`) / FUN_00047d40 at point `cp` (node `p`): with the point's dodge and a draw
/// over 0.3, a short dodge on a second draw at most 0.3 (FUN_00040510: a type with the short
/// dodges, the point's bit 6 clear, not crouched) or else the dodge (FUN_00040280: a type with the
/// dodges, its cooldown out; its answer not looked at), state 6; otherwise the step out (state 4)
/// along the point's right (FUN_00047d40) or against it, the hold timer 1-2 s. The peek timer to
/// the hold timer when that's set (a dodge leaves the hold as it was), and the peek's side bit.
fn peek(cv: &mut Cover, m: &mut Player, g: &Graph, p: u32, cp: &CoverPoint, ctx: &Ctx, left: bool) {
    let now = m.sim_time;
    let side = if left { "left" } else { "right" };
    let mut dodged = false;
    if cp.flags & CoverPoint::DODGE != 0 && m.unit() > DODGE_ROLL {
        if m.unit() <= SHORT_ROLL {
            if ctx.short_dodges && !g.nodes[p as usize].dodged && !cv.crouched {
                send_dodge(cv, m, if left { MT_DODGE_SHORT_LEFT } else { MT_DODGE_SHORT_RIGHT });
                cv.flags |= SHORT | if left { DODGED_LEFT } else { DODGED_RIGHT };
                set(cv, 6, ctx, now, &format!("a short dodge {side}"));
                dodged = true;
            }
        } else if ctx.dodges {
            cv.flags = (cv.flags & !SHORT) | if left { DODGED_LEFT } else { DODGED_RIGHT };
            if m.goals.vary.dodge_cool <= 0.0 {
                send_dodge(cv, m, if left { MT_DODGE_LEFT } else { MT_DODGE_RIGHT });
            }
            set(cv, 6, ctx, now, &format!("a dodge {side}"));
            dodged = true;
        }
    }
    if !dodged {
        cv.step = if left { -cp.right() } else { cp.right() };
        cv.step.y = 0.0;
        cv.step = cv.step.normalize_or_zero();
        cv.start = None;
        cv.hold = rand(m, STEP);
        set(cv, 4, ctx, now, &format!("steps out {side}"));
    }
    if cv.hold > f32::EPSILON {
        cv.peek = Some(cv.hold);
    }
    cv.flags |= if left { PEEK_LEFT } else { PEEK_RIGHT };
}

/// FUN_00047f20, back in: a dodge out that wasn't a short one is forgotten 70% of the time; one
/// left sends the opposite dodge (state 5); else the walk back (state 3), the hold timer 0-3 s.
fn back_in(cv: &mut Cover, m: &mut Player, ctx: &Ctx) {
    let now = m.sim_time;
    if cv.flags & (DODGED_LEFT | DODGED_RIGHT) != 0 && cv.flags & SHORT == 0 && m.unit() < FORGET_DODGE {
        cv.flags &= !(DODGED_LEFT | DODGED_RIGHT);
    }
    let back = if cv.flags & DODGED_LEFT != 0 {
        cv.flags &= !DODGED_LEFT;
        Some(if cv.flags & SHORT != 0 { MT_DODGE_SHORT_RIGHT } else { MT_DODGE_RIGHT })
    } else if cv.flags & DODGED_RIGHT != 0 {
        cv.flags &= !DODGED_RIGHT;
        Some(if cv.flags & SHORT != 0 { MT_DODGE_SHORT_LEFT } else { MT_DODGE_LEFT })
    } else {
        None
    };
    if let Some(mt) = back {
        let short = matches!(mt, MT_DODGE_SHORT_LEFT | MT_DODGE_SHORT_RIGHT);
        let ok = if short { ctx.short_dodges && !cv.crouched } else { ctx.dodges && m.goals.vary.dodge_cool <= 0.0 };
        if ok {
            send_dodge(cv, m, mt);
            set(cv, 5, ctx, now, "dodges back");
            return;
        }
    }
    cv.hold = rand(m, BACK);
    set(cv, 3, ctx, now, "walks back");
}

/// FUN_00040280 / FUN_00040510's command: the dodge motion `mt` asked (brain+0x8b8; the motion
/// goal sends it: the demo's drive starts it this frame, `Frame::dodge`), and the cooldowns DODGE 3,
/// STUN 2, KNOCKDOWN 2 s (`vary::dodge_sent`: the DODGE one, brain+0x104, ATTACK_VARY's dodges wait
/// on too).
fn send_dodge(cv: &mut Cover, m: &mut Player, mt: i64) {
    cv.dodge = Some((mt, false));
    vary::dodge_sent(m);
}

/// A dodge the goal sent (`Frame::dodge`) that think couldn't start because a hit reaction plays
/// (play_enemies.rs `reacting`), logged at BF_COVER_LOG=1: the motion wait sees no dodge play and
/// the state goes on as if it had (the demo's: in the game a reaction is a goal of its own pushed
/// on top of the cover goal, which the demo's brain doesn't model).
pub fn dodge_dropped(m: &Player, label: &str, mt: i64) {
    if log_level() > 0 {
        println!("t={:.2} brain {label}: its dodge (MT {mt}) dropped: a hit reaction plays", m.sim_time);
    }
}

/// The motion wait (0x37790) for the dodge sent: true while it plays (asked this frame or the
/// last, or its motion on).
fn dodging(cv: &mut Cover, m: &Player) -> bool {
    match cv.dodge {
        Some((_, false)) => true,
        Some((mt, true)) => {
            let on = m.enemy.motion.is_some_and(|p| p.mt == mt) || m.enemy.drive.is_some_and(|d| d.mt == mt);
            if !on {
                cv.dodge = None;
            }
            on
        }
        None => false,
    }
}

/// FUN_00048030: point `p` on the blacklist for BLACKLIST s (its entry renewed if it's on it).
fn blacklist(cv: &mut Cover, p: u32) {
    match cv.blacklist.iter_mut().find(|b| b.0 == p) {
        Some(b) => b.1 = BLACKLIST,
        None => cv.blacklist.push((p, BLACKLIST)),
    }
}

/// The hook FUN_000313e0's EVT_DAMAGED case (a hit that reached the hit points): in state 2 the
/// hits are counted and the third blows the cover (the point blacklisted, the update done next
/// frame); in states 7-8 a peek timer over 1 s is cut to 0.5-1 s. (The handler takes the hit on
/// after: EVT_DAMAGED isn't one the hook keeps.)
pub fn hit(cv: &mut Cover, m: &mut Player, label: &str) {
    if !cv.holds() {
        return;
    }
    match cv.state {
        2 => {
            cv.hits += 1;
            if cv.hits >= HITS {
                cv.flags |= BLOWN;
                if let Some(p) = cv.point {
                    blacklist(cv, p);
                }
                if log_level() > 0 {
                    println!("t={:.2} brain {label}: hit {} times at its cover point: the cover blown, blacklisted", m.sim_time, cv.hits);
                }
            }
        }
        7 | 8 if cv.peek.is_some_and(|t| t > HIT_PEEK_OVER) => cv.peek = Some(rand(m, HIT_PEEK)),
        _ => {}
    }
}

/// The hook's EVT_SHOT_AT case (a shot passing close): in states 7-8 a peek timer over 2 s is cut
/// to 1-2 s; in state 2 the hold timer kept at 1.5 s at least. (The hook keeps the event: no dodge
/// is drawn for it while the cover goal runs.)
pub fn shot_at(cv: &mut Cover, m: &mut Player) {
    if !cv.holds() {
        return;
    }
    match cv.state {
        7 | 8 if cv.peek.is_some_and(|t| t > SHOT_PEEK_OVER) => cv.peek = Some(rand(m, SHOT_PEEK)),
        2 if cv.hold < SHOT_HOLD => cv.hold = SHOT_HOLD,
        _ => {}
    }
}

/// Whether the cover goal's hook keeps event `event` from the brain (FUN_000313e0 returns 1, and
/// the message handler 0x3dce0 returns at once, before its own cases and the personality's draw):
/// EVT_DAMAGE_LIGHT, EVT_COVER_BLOWN (a re-pick), EVT_SHOT_AT, the two shot blockages,
/// EVT_TGT_TOO_CLOSE, and EVT_TGT_ENTRENCHED but in states 3, 4, 7 and 8 (out of cover, where the
/// grenade may come). Every other event (EVT_DAMAGED among them) goes on to the handler. take07
/// bears it out: Tex put 1.8 m from the Ugly crouched at its cover point, TOO_CLOSE posted at 10.11 s
/// drew nothing, the next at 11.74 s (the cover failed at 8 m meanwhile) drew ATTACK_FALLBACK at
/// 11.86 s. For the events' posters of #26's other parts (the fallback's TOO_CLOSE, the grenades').
pub fn takes(cv: &Cover, event: i64) -> bool {
    if !cv.holds() {
        return false;
    }
    match event {
        EVT_DAMAGE_LIGHT | EVT_COVER_BLOWN | EVT_SHOT_AT | EVT_SHOT_BLOCKAGE | EVT_SHOT_BLOCKED_BY_FRIEND | EVT_TGT_TOO_CLOSE => true,
        EVT_TGT_ENTRENCHED => !matches!(cv.state, 3 | 4 | 7 | 8),
        _ => false,
    }
}

/// What FUN_0004a3a0 reads of a character, gathered for every character each frame (`profiles`):
/// who, its node position (the hips: its vtable +0x40, which the score's distance is taken between,
/// and the cover goals' `Contact::hips`), alive, its held gun's numbers (None without one), its
/// accuracy (FUN_00024ae0) and its brain's target (FUN_00049ca0), which its sense step brings up to
/// its pick as the brains' loop runs (`retarget`, #868).
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub who: Who,
    pub hips: Vec3,
    alive: bool,
    gun: Option<Gun>,
    accuracy: f32,
    target: Option<Who>,
}

/// A held gun's numbers for the threat score (the weapon data, the record at weapon+0x228): its
/// reach (FUN_00232520, play_reticle.rs `reach`), rounds a second (+0xcc the rate x +0xdc the
/// burst count when set), the Damage max (+0x18), radius (+0x24), its accuracy max (+8, an int,
/// percent), a zoom (+0x16c, h_efce7f77: "scoped") and its bullet-type (+0x40).
#[derive(Clone, Copy, Debug)]
struct Gun {
    reach: f32,
    rounds: f32,
    damage: f32,
    radius: f32,
    accuracy_max: f32,
    scoped: bool,
    bullet: i64,
}

/// Every character's `Profile` this frame: the controlled one first, then `squad` in order, with
/// the hips the frame's sight list has for each (`sight`, in the same order: `Seen::hips`, the one
/// source of the characters' hips, the AI's aim's and the sensor's among them). Taken at the frame's
/// start; each brain's target is then brought up to its pick by its sense step in the brains' loop
/// (`retarget`, #868), the rest kept.
pub fn profiles(player: &Player, squad: &[Player], game: &Game, n: i64, sight: &[Seen]) -> Vec<Profile> {
    let _part = frame_parts::Part::Goals.time();
    std::iter::once(player).chain(squad.iter()).zip(sight).map(|(u, s)| {
        let gun = u.loaded.as_ref().and_then(|l| l.weapons.get(u.weapon)).map(|w| {
            let d = &w.def;
            Gun {
                reach: reticle::reach(u, d),
                rounds: d.rate * d.shots.burst_count.max(1) as f32,
                damage: d.damage,
                radius: d.blast_radius,
                accuracy_max: d.shots.accuracy[1],
                scoped: d.zoom > 0.0,
                bullet: d.shots.bullet_type,
            }
        });
        debug_assert_eq!(s.who, u.who(), "the sight list is in the profiles' order");
        Profile { who: u.who(), hips: s.hips, alive: !u.dead && !u.absent, gun, accuracy: brain::accuracy_of(u, game, n), target: brain::target(u) }
    }).collect()
}

/// Puts `target`, the target the brain of `who` holds once its pick has run this frame (`brain::target`), in `who`'s
/// profile (`all[at]`, in `profiles`' order: the controlled character at 0, squad member k at k + 1). A brain's sense
/// step calls it right after its pick (play_brain.rs `sense`, from play.rs `update_player`'s loop), so the brains after
/// it in the loop read its new target in their threat scores (`threat`'s x1.5 for a contact whose target is the one
/// asking: the squad type's pick, and DEBUG1's take-cover test, `outnumbered`) and those before it have read the old,
/// as in the game (#868). The game's brains run one after another, each its whole AI update before the next:
/// FUN_000d9770 walks the world's controller list in its order and calls each brain's vtable +4 (the AI update,
/// FUN_0001afe0) at 0xd97b5, whose goal machine runs the pick (FUN_000377b0 at 0x37833); FUN_0004a3a0 reads the
/// contact's target as it stands then (FUN_00049ca0, brain+0xa0). **Reloaded's own:** the loop's order, the squad
/// list's (a deathmatch's bots by slot); the game's list is in the order its brains were set up (FUN_000de540 puts
/// each at the end), not traced for these characters, so which of two brains reads the other's pick of the frame is
/// Reloaded's. With every target read from the frame's start, two squad-type bots each between the other and a third
/// swapped targets every frame in step (mp3: Brutus and the Hunter Lord, 36 changes each in 2.4 s on main 10e1ec62):
/// each took the other while the other's target was it, and the third while it wasn't, so the two always read each
/// other's last pick. The rest of a profile stays the frame's start's: the places, as the game's brains read them
/// too (nothing moves a character during the brains' loop: inferred from the order of the calls, as no position write
/// was looked for; FUN_000d9770 runs at 0xd9b4f in the world update FUN_000d9a20, after the physics step, FUN_00169e20
/// at 0xd9ad4, and before the objects' ticks, FUN_000d9840 at 0xd9d0b), and the gun, whose change within a brain's
/// update isn't traced.
pub fn retarget(all: &mut [Profile], at: usize, who: Who, target: Option<Who>) {
    if let Some(p) = all.get_mut(at) {
        debug_assert_eq!(p.who, who, "the profiles are in the sight list's order");
        p.target = target;
    }
}
#[cfg(test)]
impl Profile {
    /// A profile for the tests of the modules that read the list (play_brain.rs: a bot's sense step, #868's review):
    /// `who` at `hips`, alive, holding the Ugly's gun at accuracy 0.3 (`the_threat_score`'s numbers), its brain's
    /// target `target`.
    pub(super) fn stub(who: Who, hips: Vec3, target: Option<Who>) -> Profile {
        let gun = Gun { reach: 80.0, rounds: 1.9, damage: 13.0, radius: 0.0, accuracy_max: 90.0, scoped: false, bullet: 0 };
        Profile { who, hips, alive: true, gun: Some(gun), accuracy: 0.3, target }
    }

    /// The target the profile holds, for the same tests.
    pub(super) fn target(&self) -> Option<Who> {
        self.target
    }
}

/// FUN_0004a3a0(brain, `u`, `d`): `u`'s threat as the brain of `me` sees it at `d` m (see the
/// constants): by its gun within its reach, the gun's blast, its accuracy max and bullet, x1.5 when
/// its target is `me`, then by the distance. 0 for one dead. The squad type's target pick reads it
/// too (0x49a70, play_brain.rs `pick`, #547).
pub(super) fn threat(u: &Profile, me: Who, d: f32) -> f32 {
    if !u.alive {
        return 0.0;
    }
    let mut v = 0.0;
    let mut scoped = false;
    if let Some(g) = u.gun {
        if d < g.reach {
            let x = u.accuracy * g.rounds * g.damage;
            v = THREAT_HITS.iter().find(|b| x > b.0).map_or(THREAT_LEAST, |b| b.1);
        }
        v *= THREAT_RADIUS.iter().find(|b| g.radius > b.0).map_or(1.0, |b| b.1);
        if g.accuracy_max < THREAT_ACCURACY {
            v *= THREAT_INACCURATE;
        }
        scoped = g.scoped;
        if g.bullet == THREAT_LOBBED {
            v *= THREAT_LOB;
        }
    }
    if u.target == Some(me) {
        v *= THREAT_MINE;
    }
    if scoped {
        if d > THREAT_SCOPED_FAR {
            return (v * THREAT_MINE).max(THREAT_CLOSE_LEAST);
        }
        if d <= THREAT_MID {
            return if d > THREAT_NEAR { v * 0.75 } else { v };
        }
    } else {
        if d < THREAT_NEAR {
            return (v * THREAT_MINE).max(THREAT_CLOSE_LEAST);
        }
        if d >= THREAT_MID {
            return if d > THREAT_FAR { v * 0.75 } else { v };
        }
    }
    v * 1.1
}

/// FUN_00036970(target) for `m` (its own `Profile` in `all`): under half its hit points, or its
/// target's threat (`threat` at its distance, the two node positions apart) over twice its own at
/// 25 m, or the sum over its contacts seen in the last 2 s (FUN_0004a280) over four times its own.
/// The verdict and the numbers (own, the target's, the sum; the sum -1 with none, as FUN_0004a280
/// starts it).
pub fn outnumbered(m: &Player, target: Option<Who>, all: &[Profile], contacts: &[(Who, f32)]) -> (bool, [f32; 3]) {
    let me = m.who();
    let find = |w: Who| all.iter().find(|p| p.who == w);
    let hips = find(me).map_or(m.position, |p| p.hips);
    let mine = find(me).map_or(0.0, |p| threat(p, me, SELF_AT));
    let theirs = target.and_then(find).map_or(0.0, |p| threat(p, me, p.hips.distance(hips)));
    let mut sum = -1.0_f32;
    for &(w, _) in contacts.iter().filter(|c| c.1 < SUM_UNSEEN) {
        if let Some(p) = find(w).filter(|p| p.alive) {
            sum = sum.max(0.0) + threat(p, me, p.hips.distance(hips));
        }
    }
    let hurt = m.max_health != 0.0 && m.health < m.max_health * 0.5;
    (hurt || theirs > TARGET_OVER * mine || sum > SUM_OVER * mine, [mine, theirs, sum])
}

/// BF_TEST_TURN=<s>[,<r>]: at time s (the controlled character's clock) every level character with a
/// brain within r m (TURN_REACH by default) of the controlled character turns to face it, at once,
/// as the takes' trainer turned the mutants (`!yaw`, char+0x434: todo/132-mutants notes, "turned to
/// face Tex at 1.0 s"), so its sensor can see him (60 degrees either way for the mutants). Once.
fn turn_hook(player: Res<Player>, mut squad: ResMut<Squad>, mut done: Local<bool>) {
    if *done {
        return;
    }
    let Some(v) = std::env::var("BF_TEST_TURN").ok() else { return };
    let mut parts = v.split(',').map(|x| x.trim().parse::<f32>().ok());
    let Some(at) = parts.next().flatten() else { return };
    let reach = parts.next().flatten().unwrap_or(TURN_REACH);
    if player.sim_time < at {
        return;
    }
    *done = true;
    for u in squad.0.iter_mut().filter(|u| u.brain.is_some() && !u.dead && !u.absent) {
        let to = player.position - u.position;
        if to.xz().length() > reach || to.xz().length_squared() < 1e-6 {
            continue;
        }
        u.yaw = (-to.x).atan2(-to.z);
        u.cam_yaw = u.yaw;
        u.face_yaw = Some(u.yaw);
        if let Some(n) = u.npc.as_mut() {
            n.face = u.yaw;
        }
        if log_level() > 0 || log_on() {
            println!("t={:.2} BF_TEST_TURN: {} turned to face the controlled character {:.1} m off", player.sim_time, unit_name(u), to.length());
        }
    }
}

/// One BF_TEST_PUT entry: when (s), whose brain (its log name), where (x, z), the heading
/// (degrees, the camera's yaw: 0 faces -z), its hit points (now and at most), done.
struct Put {
    at: f32,
    name: String,
    x: f32,
    z: f32,
    heading: Option<f32>,
    hp: Option<f32>,
    done: bool,
}

/// BF_TEST_PUT=<s>,<name>,<x>,<z>[,<heading>[,<hp>]][;...]: at time s (the controlled character's
/// clock) the level character whose brain is named `name` (BF_BRAIN_LOG's name: `h_eef1a370` for
/// e23's Ugly 83302960) is put on the floor at (x, z) (the first under 50 m above where it stands),
/// facing the heading (degrees; 0 faces -z, 90 -x; empty: as it faced), its route dropped, and given
/// `hp` hit points now and at most when that's set: the takes' trainer `!place` and `hp`
/// (todo/132-mutants notes, take06's Ugly at (-64.1, 46.8)). Each entry once; a bad one is logged
/// and skipped.
fn put_hook(player: Res<Player>, mut squad: ResMut<Squad>, mut nav: ResMut<super::nav::Nav>, mut puts: Local<Option<Vec<Put>>>) {
    let puts = puts.get_or_insert_with(|| {
        let Ok(v) = std::env::var("BF_TEST_PUT") else { return vec![] };
        v.split(';').map(str::trim).filter(|e| !e.is_empty()).filter_map(|e| {
            let parts: Vec<&str> = e.split(',').map(str::trim).collect();
            let num = |i: usize| parts.get(i).and_then(|x| x.parse::<f32>().ok());
            match (num(0), parts.get(1), num(2), num(3)) {
                (Some(at), Some(name), Some(x), Some(z)) => Some(Put { at, name: name.to_string(), x, z, heading: num(4), hp: num(5), done: false }),
                _ => {
                    println!("BF_TEST_PUT: \"{e}\" isn't <s>,<name>,<x>,<z>[,<heading>[,<hp>]]: skipped");
                    None
                }
            }
        }).collect()
    });
    let now = player.sim_time;
    for p in puts.iter_mut().filter(|p| !p.done && now >= p.at) {
        p.done = true;
        let Some(u) = squad.0.iter_mut().find(|u| u.brain.as_ref().is_some_and(|b| b.label() == p.name) && !u.dead) else {
            println!("BF_TEST_PUT: no level character named \"{}\": skipped", p.name);
            continue;
        };
        if let Some(g) = nav.graph.as_mut() {
            routes::stop(u, g);
        }
        brain::stop_walk(u);
        let feet = floor_y(p.x, p.z, u.position.y + 50.0, world::Mover::of(false).body());
        u.position = Vec3::new(p.x, feet - GROUND, p.z);
        u.prev_xz = Vec2::new(p.x, p.z);
        u.fall_from = feet;
        u.vy = 0.0;
        u.enemy.velocity = Vec3::ZERO;
        if let Some(h) = p.heading {
            u.yaw = h.to_radians();
            u.cam_yaw = u.yaw;
            u.face_yaw = Some(u.yaw);
            if let Some(n) = u.npc.as_mut() {
                n.face = u.yaw;
            }
        }
        if let Some(hp) = p.hp.filter(|&hp| hp > 0.0) {
            u.health = hp;
            u.max_health = hp;
        }
        println!("t {now:.2}: BF_TEST_PUT: {} put at ({:.1}, {feet:.1}, {:.1}) facing {:.0} deg, {:.0} of {:.0} hp", p.name, p.x, p.z, u.yaw.to_degrees(), u.health,
                 u.max_health);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::level::WorldPoint;

    /// e23's h_157fd721 (take06's cover point): its ORIENTATION, fov 100, enable-left, h_18ed19af,
    /// h_f9f3561f and enable-dodge.
    fn take06_point() -> CoverPoint {
        CoverPoint { orientation: [-0.900319, 0.0, -0.435231, 0.0, 1.0, 0.0, 0.435231, 0.0, -0.900319], fov: 100.0, fov_distance: 300.0, flags: 0x1d }
    }

    /// The facing and the right of take06's point: toward the road Tex stood on, the right a quarter
    /// clockwise from it seen from above.
    #[test]
    fn a_cover_points_facing_and_right() {
        let cp = take06_point();
        let f = cp.facing();
        assert!((f - Vec3::new(0.435231, 0.0, 0.900319)).length() < 1e-5);
        let r = cp.right();
        assert!((r - Vec3::new(-0.900319, 0.0, 0.435231)).length() < 1e-5);
        // (F x R points down: R is F's right with y up)
        assert!(f.cross(r).y < -0.99);
    }

    /// FUN_00026060 on take06's point with Tex where he stood (both at their hips, the feet of
    /// take06's watch + about 0.93 m): 13.7 m off, 13 degrees into the 50-degree half cone, the Ugly
    /// 9.5 m from the point on the far side: taken. Tex at 4 m from the point, past it, or outside
    /// its cone: not.
    #[test]
    fn the_enemy_test() {
        let cp = take06_point();
        let at = Vec3::new(-66.62, 20.09, 37.66);
        let ugly = Vec3::new(-64.12, 20.46, 46.83);
        let tex = Vec3::new(-63.59, 20.48, 51.01);
        assert_eq!(faces(&cp, at, ugly, tex), None);
        assert!(faces(&cp, at, ugly, at + Vec3::new(0.0, 0.0, 4.0)).is_some(), "under 5 m");
        // (an enemy nearer than the point, within 75 degrees of its bearing: past it)
        let me = Vec3::new(-66.0, 19.5, 60.0);
        assert!(faces(&cp, at, me, Vec3::new(-66.0, 19.5, 52.0)).unwrap().contains("past"));
        // (60 degrees off the facing: outside the 50-degree half cone)
        let side = at + Vec3::new(10.0, 0.0, -2.0);
        assert!(faces(&cp, at, ugly, side).unwrap().contains("off its facing"));
    }

    /// GOAL_HIDE's filter (#453: FUN_00026060 with the filter's +0x244 bit 0 cleared and +0x248 the extra degrees) against the cover
    /// pick's, on take06's point: no 5-50 m band on the enemy (one 4 m and one 60 m in front of the point pass where the pick refuses
    /// them), the cone grown by the extra (an enemy 60 degrees off the facing is outside the 50-degree half cone and inside the 80 of
    /// GOAL_HIDE_SLOPPY's extra 30), and the past-the-enemy test unchanged (it has no flag).
    #[test]
    fn the_hide_filter_has_no_band_and_a_wider_cone() {
        let cp = take06_point();
        let at = Vec3::new(-66.62, 20.09, 37.66);
        let f = cp.facing();
        let me = at - f * 3.0;
        assert!(faces(&cp, at, me, at + f * 4.0).unwrap().contains("from an enemy"), "the pick's band: under 5 m");
        assert_eq!(faces_with(&cp, at, me, at + f * 4.0, false, 0.0), None, "GOAL_HIDE has no band");
        assert!(faces(&cp, at, me, at + f * 60.0).unwrap().contains("from an enemy"), "the pick's band: over 50 m");
        assert_eq!(faces_with(&cp, at, me, at + f * 60.0, false, 0.0), None);
        let side = at + (f * 0.5 + cp.right() * 0.866_025_4) * 10.0;
        assert!(faces_with(&cp, at, me, side, false, 0.0).unwrap().contains("off its facing"), "60 degrees off, the cone's half is 50");
        assert_eq!(faces_with(&cp, at, me, side, false, 30.0), None, "HIDE_SLOPPY's cone is 80");
        // (an enemy nearer than the point on its bearing is past it, flag or no flag)
        let far_me = at + f * 17.0;
        assert!(faces_with(&cp, at, far_me, at + f * 4.0, false, 0.0).unwrap().contains("past"));
    }

    /// `accepts_hide` takes its kind of point only (the search tries the hide points, 2, then the cover points, 10), leaves out the
    /// set-valid test for a hide point (it is the cover points' block, 0x262d9), and refuses a claimed point unless it is the
    /// one the running cover goal holds (the game has ended that goal before HIDE's start).
    #[test]
    fn the_hide_search_takes_its_kind_and_skips_the_set_valid() {
        let cp = take06_point();
        let at = Vec3::new(-66.62, 20.09, 37.66);
        let f = cp.facing();
        let point = |name: u32, kind: u32| WorldPoint { name, kind, at, flags: 0xffff_0000, radius: -1.0, links: vec![], state: WorldPoint::VALID, cover: Some(cp) };
        let mut g = Graph::new(&[point(1, 0x1038_C10E), point(2, 0x126F_47A3)]);
        let (me, enemy, leash) = (at - f * 10.0, at + f * 20.0, goals::Leash::default());
        let mut cv = Cover::default();
        let takes = |g: &Graph, cv: &Cover, p: u32, kind: u8| accepts_hide(g, cv, p, kind, me, &leash, &[enemy], (1.0, 40.0), 0.0, false, "test", 0.0);
        assert!(takes(&g, &cv, 0, nav::kind::HIDE), "a hide point, as a hide point");
        assert!(!takes(&g, &cv, 0, nav::kind::COVER), "not as a cover point");
        assert!(takes(&g, &cv, 1, nav::kind::COVER) && !takes(&g, &cv, 1, nav::kind::HIDE));
        g.nodes[0].cover = false;
        g.nodes[1].cover = false;
        assert!(takes(&g, &cv, 0, nav::kind::HIDE), "the set-valid switch doesn't touch a hide point");
        assert!(!takes(&g, &cv, 1, nav::kind::COVER), "it does a cover point");
        g.nodes[0].state |= nav::CLAIMED;
        assert!(!takes(&g, &cv, 0, nav::kind::HIDE), "claimed by another");
        cv.point = Some(0);
        assert!(takes(&g, &cv, 0, nav::kind::HIDE), "the running cover goal's own point counts as free");
        // (1 to 40 m of the character, 3D)
        let near = Vec3::new(at.x, at.y, at.z) + f * 0.5;
        let close = |p: Vec3| accepts_hide(&g, &cv, 0, nav::kind::HIDE, p, &leash, &[enemy], (1.0, 40.0), 0.0, false, "test", 0.0);
        assert!(!close(near) && close(at - f * 1.5) && !close(at - f * 41.0));
    }

    /// FUN_0004a3a0's bands: the Ugly's gun (1.9 a second, 13, accuracy 0.3) scores 0.3, x1.1 at 25 m;
    /// a sharper gun within 15 m scores 1.5; anyone within 15 m scores 0.5 at least; a scoped gun 15-35
    /// m off x0.75.
    #[test]
    fn the_threat_score() {
        let me = Who::Npc(1, 1);
        let gun = Gun { reach: 80.0, rounds: 1.9, damage: 13.0, radius: 0.0, accuracy_max: 90.0, scoped: false, bullet: 0 };
        let ugly = Profile { who: me, hips: Vec3::ZERO, alive: true, gun: Some(gun), accuracy: 0.3, target: None };
        assert!((threat(&ugly, me, 25.0) - 0.33).abs() < 1e-5);
        let tex = Profile { who: Who::Squad(3), gun: Some(Gun { rounds: 8.0, damage: 12.0, ..gun }), accuracy: 0.6, ..ugly };
        assert!((threat(&tex, me, 4.2) - 1.5).abs() < 1e-5);
        assert!((threat(&tex, me, 18.9) - 1.1).abs() < 1e-5);
        let unarmed = Profile { gun: None, ..tex };
        assert_eq!(threat(&unarmed, me, 10.0), 0.5);
        assert_eq!(threat(&unarmed, me, 20.0), 0.0);
        let sniper = Profile { gun: Some(Gun { scoped: true, ..gun }), accuracy: 1.0, ..tex };
        assert!((threat(&sniper, me, 20.0) - 0.75).abs() < 1e-5);
        assert_eq!(threat(&Profile { alive: false, ..tex }, me, 4.0), 0.0);
    }

    /// #868, `retarget`: the threats a squad type's pick reads (0x49a70: the highest, strictly, from -1.0) follow the
    /// brains' order. Two bots B and H 40 m apart, a third, S, between them 20 m from each, all with the Ugly's gun: each
    /// scores the other 0.30 (x1 at 35-50 m), S 0.33 (x1.1 at 15-35 m) and the other 0.45 while the other's target is it
    /// (x1.5). From B on H and H on S: with every target read from the frame's start, each takes the other exactly while
    /// the other's target was it, so the two swap every frame in step (mp3's Brutus and the Hunter Lord at 133.2-135.6 s on
    /// main); with each one's pick put in its profile before the next one scores, B first, as Reloaded's loop takes them
    /// (its own order, the squad list's; the game's FUN_000d9770 walks its list in the brains' set-up order), both take S
    /// at the first frame and keep it. play_brain.rs `a_bots_sense_step_puts_its_pick_in_the_profiles` runs the same
    /// three through the sense step.
    #[test]
    fn the_brains_read_each_others_picks_in_their_order() {
        let gun = Gun { reach: 80.0, rounds: 1.9, damage: 13.0, radius: 0.0, accuracy_max: 90.0, scoped: false, bullet: 0 };
        let (b, h, s) = (Who::Npc(2, 0), Who::Npc(7, 0), Who::Npc(4, 0));
        let one = |who: Who, x: f32, target: Option<Who>| Profile { who, hips: Vec3::new(x, 0.0, 0.0), alive: true, gun: Some(gun), accuracy: 0.3, target };
        let start = vec![one(b, -20.0, Some(h)), one(h, 20.0, Some(s)), one(s, 0.0, None)];
        // (the pick of the brain at `at` over the other two, in the list's order, as `pick` asks `threat`)
        let pick = |all: &[Profile], at: usize| {
            let me = all[at].who;
            let mut best: Option<(Who, f32)> = None;
            for p in all.iter().filter(|p| p.who != me) {
                let t = threat(p, me, p.hips.distance(all[at].hips));
                if t > best.map_or(-1.0, |x| x.1) {
                    best = Some((p.who, t));
                }
            }
            best.map(|x| x.0)
        };
        assert!((threat(&start[1], b, 40.0) - 0.30).abs() < 1e-5 && (threat(&start[2], b, 20.0) - 0.33).abs() < 1e-5);
        assert!((threat(&start[0], h, 40.0) - 0.45).abs() < 1e-5, "B's target is H: x1.5");
        // (every target from the frame's start: the swap in step)
        let mut all = start.clone();
        let mut seen = vec![];
        for _ in 0..4 {
            let snapshot = all.clone();
            for at in 0..2 {
                all[at].target = pick(&snapshot, at);
            }
            seen.push((all[0].target, all[1].target));
        }
        assert_eq!(seen, vec![(Some(s), Some(b)), (Some(h), Some(s)), (Some(s), Some(b)), (Some(h), Some(s))]);
        // (each pick in its profile before the next brain scores)
        let mut all = start;
        let mut seen = vec![];
        for _ in 0..4 {
            for at in 0..2 {
                let (who, target) = (all[at].who, pick(&all, at));
                retarget(&mut all, at, who, target);
            }
            seen.push((all[0].target, all[1].target));
        }
        assert_eq!(seen, vec![(Some(s), Some(s)); 4]);
    }

    /// The pick's 0.75 m is 3D from the character's hips (0x5e070 on FUN_0002f270's vtable +0x40
    /// position) and takes its bound: take08's Ugly beside h_eed0869f (its watch's feet; the point
    /// from levels-e23.xml), 0.70 m from it by the feet, 0.93 m by the standing hips (the mutants'
    /// idle root-height 0.928): refused by the one, taken by the other; at exactly 0.75, taken.
    #[test]
    fn the_pick_measures_from_the_hips() {
        let cp = CoverPoint { orientation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], fov: 100.0, fov_distance: 300.0, flags: 0x15 };
        let graph = |at: Vec3| Graph::new(&[WorldPoint { name: 0xEED0_869F, kind: 0x126F_47A3, at, flags: 0xffff_0000, radius: -1.0, links: vec![], state: WorldPoint::VALID,
                                                         cover: Some(cp) }]);
        let (cv, leash) = (Cover::default(), goals::Leash::default());
        let takes = |g: &Graph, me: Vec3| accepts(g, &cv, 0, me, &leash, &[], MIN_RADIUS, MAX_RADIUS, false, false, "test", 0.0);
        let g = graph(Vec3::new(-63.479, 19.790, 46.884));
        let feet = Vec3::new(-64.122, 19.530, 46.829);
        assert!(!takes(&g, feet), "0.70 m from the feet");
        assert!(takes(&g, feet + Vec3::Y * 0.928), "0.93 m from the hips");
        // (a place whose numbers are exact in binary, so the distance is 0.75 to the last bit)
        let at = Vec3::new(-63.5, 19.75, 46.875);
        assert!(takes(&graph(at), at + Vec3::X * MIN_RADIUS), "the bound itself");
    }

    /// The hook keeps what FUN_000313e0 returns 1 for, and only while the cover goal runs.
    #[test]
    fn what_the_hook_keeps() {
        let mut cv = Cover { goal: Some(GOAL_ATTACK_COVER), state: 2, ..default() };
        assert!(takes(&cv, EVT_TGT_TOO_CLOSE) && takes(&cv, EVT_SHOT_AT) && takes(&cv, EVT_DAMAGE_LIGHT));
        assert!(takes(&cv, EVT_TGT_ENTRENCHED), "hidden at the point");
        cv.state = 7;
        assert!(!takes(&cv, EVT_TGT_ENTRENCHED), "out of cover");
        assert!(!takes(&cv, 13), "EVT_DAMAGED goes on");
        cv.goal = Some(GOAL_DEBUG1);
        cv.vary = true;
        assert!(!takes(&cv, EVT_TGT_TOO_CLOSE), "DEBUG1's ATTACK_VARY half");
    }

    /// The blacklist's 10 s (FUN_00048030's 10.0, FUN_00048080's count down).
    #[test]
    fn the_blacklist_runs_out() {
        let mut cv = Cover::default();
        blacklist(&mut cv, 7);
        cv.tick(9.9);
        assert_eq!(cv.blacklist.len(), 1);
        cv.tick(0.2);
        assert!(cv.blacklist.is_empty());
    }
}
