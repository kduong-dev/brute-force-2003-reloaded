//! The level characters' goals on routes (#336, the third slice of #242;
//! viewer/docs/brain/goals-on-routes.md "Its goals on routes", nav/enemies-on-routes.md "The
//! enemies on routes"): the brains of the characters a level's spawn-triggers make walk their goals
//! over the level's world points (bf/nav.rs, the squad's route code in play_routes.rs) as
//! default.xbe's goals do, and a test map NPC set to fight closes in on its enemy as the attack
//! goals' approach does. Every function cited is in viewer/docs/code-map/ai.md, "AI"; the reading
//! is todo/242-ai-routes/leads.md §3-§5, with todo/132-mutants/leads.md §2 (the stand-off) and
//! todo/83-fire-breath/leads.md §2.
//!
//!  - **The route record** is the brain's one, brain+0x930 (`Router::walker`): the goal holder's
//!    +0x8f0, which RETURN_HOME, PATROL's first leg, PURSUE and the attack approach hand
//!    FUN_00026d80. So the AI update's route steps run on it whatever the goal (play_routes.rs
//!    `ai_update`: the catch-up FUN_00041ff0, the 2 s stuck handling FUN_000426b0 with, for a brain
//!    out of the squad, its GOAL_ATTACK_GUARD branch FUN_00042620, `stuck_guard`).
//!  - **GOAL_RETURN_HOME** (53, start 0x345d0, update FUN_00034690; `home`): a route to the home
//!    point, refused (brain+0x3c4 bit 11, for good) when the home point's +0x24 bit 15 differs from
//!    the own point's or there's no route; walked at 2 m at the spawn's `locomotion`; at its end the
//!    home area's leash goes on (brain+0x21c bit 1).
//!  - **GOAL_PATROL** (4, start FUN_0002af70, update FUN_0002b490; `patrol_start`, `patrol`): the
//!    chain as before (brain+0x958), and its first leg a route to the valid point FUN_0004c2e0
//!    finds visible within 20 m of the chain's current patrol point (`Graph::visible_near`); with
//!    none, or no route to it, the start refuses. The chain is walked once the leg is over, its ends
//!    by FUN_00026940 (`nav::ChainEnd`).
//!  - **The attack goals' approach** (GOAL_ATTACK 7: start FUN_0002e490, update FUN_0002e9c0;
//!    ATTACK_VARY 8: start FUN_0002c9d0, update FUN_0002d710; `fight`): approach 1, a route to the
//!    target's own point whose length is under a budget (FUN_0002e800: 2.5 x the distance under 10
//!    m, 2 under 25, 1.75 under 50, else 1.5, x1.2 over a 10 m height difference; the search held
//!    within it, DAT_004021a8), walked without firing (both updates jump from their walk to the
//!    move past their attack check FUN_00024f80: 0x2f0f6, 0x2e114) at the dash beyond the
//!    stand-off (FUN_00023e40: min(the type's h_150b4e02, the gun's reach)) and at a run inside it,
//!    re-planned every 4 s, until within (the near bound + 3 x the stand-off) / 4 of the target
//!    (26.25 m for the Red Hand, the hounds and most mutants), where it stands and fires (approach
//!    2) until the target is beyond the stand-off again. A route over its budget, or none, marks
//!    the target unreachable for 2 s (its contact's +0x80 bit 6, +0x84): it stands and fires
//!    meanwhile.
//!  - **GOAL_PURSUE** (10, start 0x2c630, update FUN_0002c730; `fight`): a route to the target's own
//!    point when the target is inside the home leash (FUN_00023630), dashed, planned again at its
//!    end, done as soon as a contact is seen.
//!  - **The home area** (`Leash`: the spawn-trigger's h_f63b86a2 / h_062fbaf0, at least 7 m, round
//!    the home point; on at home, or from the spawn without a home-point): outside it the sense step
//!    posts EVT_PAST_HOME_AREA (FUN_00044480), whose GOAL_PATH_TOWARD_HOME (106, 20.19, over
//!    EVT_ENEMY_SEEN's 18; `past_home`, `toward_home`) runs RETURN_HOME's route at a run, without
//!    firing, until it's more than 7 m inside (FUN_000347b0 with FUN_000235d0) or the route ends;
//!    ATTACK_VARY's approach stops within 1 m of the area's edge with its target outward
//!    (FUN_00024080, `Leash::at_edge`).
//!  - **What the demo's brain draws**: the attack goal is its personality's EVT_ENEMY_SEEN draw
//!    (FUN_00054c40, once a fight, and again when ATTACK_COVER ends), a goal whose start refuses
//!    struck out (FUN_00054bc0). ATTACK_COVER (19) and DEBUG1 (120) are play_cover.rs's (#384):
//!    DEBUG1's ATTACK_VARY half, and ATTACK_VARY drawn when the cover pick finds nothing, are this
//!    module's approach; past it ATTACK_VARY's state 2 and the behaviours it draws (the strafes,
//!    crouches, back-offs and dodges, firing in the windows of its fire behaviours) are
//!    play_vary.rs's (#385; `fight` hands its frame on as an `Act`). A test map NPC has no brain to
//!    hold a cover point: its ATTACK_COVER refuses, its DEBUG1 runs ATTACK_VARY. When the ray to the
//!    target has met something for LOST_SIGHT s (FUN_0002e330's EVT_TGT_LOST_SIGHT), or its muzzle
//!    line has been blocked as long (EVT_SHOT_BLOCKAGE), the event's draw runs for a personality
//!    whose entry lists GOAL_PURSUE: `default`'s GOAL_REPOSITION_LOS_TO_TGT 1 before GOAL_PURSUE 0
//!    (#385, `reposition_start`, `reposition_walk`: a step to a linked point with a clear line to the
//!    target, then the attack goal drawn again), GOAL_PURSUE when the reposition finds no point. The
//!    demo's brain has no GOTO, HIDE, SNIPE or SCOUT goal, and the only events that post a point are the
//!    calls for help (#388, play_alarm.rs: GOAL_INVESTIGATE runs to it), so GOAL_IDLE's start has none to
//!    route to.
//!  - **ATTACK_FALLBACK and MOVE_BACK** (#383, play_fallback.rs): over the attack goal, a walk away
//!    from a target that came within its too-close radius, by a route of the link walk
//!    (`Graph::away`), facing the target and firing at it (`go_facing`: the motion picked against the
//!    view toward it, `Drive::fire`, `Drive::back`).
//!  - **The move** (`go`): the steering target through the AI's avoidance (play_avoid.rs `steer`,
//!    FUN_000255d0), the pace near the route's points (FUN_0004d840, `routes::pace_near`), the move
//!    at the mode asked held to the pace level (FUN_0004d970) and turned at 200 degrees a second
//!    (FUN_00019af0); an enemy type moves by its type's speeds (play_enemies.rs's drive,
//!    FUN_0012c6c0: a walk, a run or the dash by the pace).
//!
//! The demo's stall guess (a walk given up after gaining under 0.1 m in 1 s) is gone: a walk that
//! can't be routed refuses its goal, as the game's starts do, and a stuck one is the stuck
//! handling's.
//!
//! Test hooks: BF_BRAIN_LOG=1 (each goal's start, refusal, end; the attack goal drawn; the approach's
//! budget and its stops; the pursuit; ATTACK_GUARD; the home area's size at the spawn, leaving it,
//! its edge); BF_ROUTE_LOG=1 (each route planned and walked,
//! play_routes.rs); BF_GOAL_WATCH=<s> (every s seconds of the game's clock, a row for each level
//! character and test map NPC set to fight: its goal, where it is, its own point, its route's entry,
//! its target and how far, the approach's state).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::level::{PatrolPoint, WorldPoint};
use bf_viewer::bf::nav::{self, ChainEnd, Dest, Entry, Graph, NoRoute, Walker};

use super::*;

/// The watch rows (BF_GOAL_WATCH), after the characters' step.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, watch.after(update_player).run_if(in_state(AppState::Playing)));
}

/// The goal numbers the demo's brains tell apart (the GOAL_ name table 0x3bcbb4): GOAL_ATTACK,
/// GOAL_ATTACK_VARY, GOAL_PURSUE, GOAL_ATTACK_COVER, GOAL_PATH_TOWARD_HOME, GOAL_DEBUG1, and the two goals
/// that stand and fire, GOAL_ATTACK_GUARD (14) and GOAL_ATTACK_GUARD_CROUCH (43).
pub const GOAL_ATTACK: i64 = 7;
pub const GOAL_ATTACK_VARY: i64 = 8;
pub const GOAL_ATTACK_GUARD: i64 = 14;
pub const GOAL_ATTACK_GUARD_CROUCH: i64 = 43;
pub const GOAL_PURSUE: i64 = 10;
pub const GOAL_ATTACK_COVER: i64 = 19;
/// GOAL_REPOSITION_LOS_TO_TGT (110, the GOAL_ name table 0x3bcbb4; start 0x2a1e0, end 0x2a330 ->
/// 0x45f70, update 0x2a340 -> FUN_0002a870, the goal holder's vtable 0x3a47b8 +0x178 / +0x17c / +0x180):
/// `default`'s EVT_TGT_LOST_SIGHT (17.5) and EVT_SHOT_BLOCKAGE (17.4) goal, weight 1 before
/// GOAL_PURSUE's 0 (personality.xml).
pub const GOAL_REPOSITION_LOS_TO_TGT: i64 = 110;
pub const GOAL_PATH_TOWARD_HOME: i64 = 106;
pub const GOAL_DEBUG1: i64 = 120;
/// EVT_ENEMY_SEEN (4), EVT_TGT_LOST_SIGHT (7) and EVT_PAST_HOME_AREA (84) (the EVT_ name table
/// 0x3bdb9c): the attack goal's entry (the target pick's post, FUN_0004a860: play_brain.rs `pick`),
/// the one whose goals follow a target lost from sight (FUN_0002e330's, from the pick's give-up), and
/// the one the sense step posts outside the home area (`default`'s and h_0bb586cf's:
/// PATH_TOWARD_HOME at 20.19).
pub const EVT_ENEMY_SEEN: i64 = 4;
pub(super) const EVT_TGT_LOST_SIGHT: i64 = 7;
const EVT_PAST_HOME_AREA: i64 = 84;
/// EVT_SHOT_BLOCKAGE (33, 0x21): FUN_0002e330's blocked muzzle line.
pub(super) const EVT_SHOT_BLOCKAGE: i64 = 33;
/// `default`'s priorities of EVT_TGT_LOST_SIGHT (17.5) and EVT_SHOT_BLOCKAGE (17.4) (personality.xml's
/// h_e146dc86, both with the decay 1): under EVT_ENEMY_SEEN's 18, so their goal is taken only once
/// the give-up has deleted that one (#547). What the calls' queue and a script's filter read of them
/// while they are queued (`lost_priority`).
const LOST_SIGHT_PRIORITY: f32 = 17.5;
const SHOT_BLOCKAGE_PRIORITY: f32 = 17.4;

/// The attack goals FUN_0002e330 runs in (its switch on the current goal's id, 0x2e381-0x2e393):
/// GOAL_ATTACK (7), ATTACK_VARY (8), ATTACK_GUARD (14), ATTACK_MOVE_STRAFE (51) and DEBUG1 (120).
/// Only in these does the lost-sight clock post EVT_TGT_LOST_SIGHT (7) or EVT_SHOT_BLOCKAGE (0x21);
/// ATTACK_COVER (19) and ATTACK_GUARD_CROUCH (43) have their own cover logic (#26's, #384's).
const SHOT_BLOCKAGE_GOALS: [i64; 5] = [7, 8, 14, 51, 120];

/// Whether `goal` is one FUN_0002e330 runs in (`SHOT_BLOCKAGE_GOALS`): where the target is given up
/// for a lost sight or a blocked shot.
pub fn shot_blockage_goal(goal: i64) -> bool {
    SHOT_BLOCKAGE_GOALS.contains(&goal)
}

/// The priority of `event` as `default` has it when it is EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE (the
/// heap's entry REPOSITION or PURSUE runs on: `LOST_SIGHT_PRIORITY`, `SHOT_BLOCKAGE_PRIORITY`), else
/// None (play_alarm.rs `rest`).
pub fn lost_priority(event: i64) -> Option<f32> {
    match event {
        EVT_TGT_LOST_SIGHT => Some(LOST_SIGHT_PRIORITY),
        EVT_SHOT_BLOCKAGE => Some(SHOT_BLOCKAGE_PRIORITY),
        _ => None,
    }
}

/// FUN_0002e800's budget: the route's length must be under the distance to the target times this
/// (under 10 m, 10-25, 25-50, beyond) ...
const BUDGET: [(f32, f32); 3] = [(10.0, 2.5), (25.0, 2.0), (50.0, 1.75)];
const BUDGET_FAR: f32 = 1.5;
/// ... and that x1.2 more when the two differ in height by over 10 m (both 0x2e8a1-0x2e8f9).
const BUDGET_HIGH: f32 = 10.0;
const BUDGET_HIGH_FACTOR: f32 = 1.2;
/// FUN_0002e800's timer at a route taken (FUN_000124f0(4.0), 0x40800000): the approach plans again
/// when it has run out, or its route is over (FUN_0002e9c0 at 0x2f02e-0x2f046: its +0x350 bits 0
/// and 1, FUN_00012620). A bot's close-in plans its route again on it too (play_bot_close.rs).
pub(super) const REPLAN: f32 = 4.0;
/// A route over the budget, or none: the target's contact entry +0x80 bit 6 with +0x84 = 2.0
/// (0x40000000, FUN_0002e490 / FUN_0002e9c0): FUN_00023ee0 refuses the approach meanwhile.
const UNREACHABLE: f32 = 2.0;
/// FUN_0002e9c0's stop short of the target: (FUN_00023da0 + 3 x FUN_00023e40) x 0.25.
const STOP_STANDOFF: f32 = 3.0;
const STOP_SHARE: f32 = 0.25;
/// The approach's modes (FUN_0004d970): the dash beyond the stand-off, a run inside it (local_e4 4
/// or 3, FUN_0002e9c0); PURSUE's dash (FUN_0002c730, mode 4).
const DASH: i32 = 4;
const RUN: i32 = 3;
/// FUN_00023e40 / FUN_00023da0: the gun's reach x0.8 / x0.4 when its Damage falloff mode (weapon
/// data +0x34) is 2, the squared falloff (the Bower 20's).
const FALLOFF_SQUARED: i64 = 2;
const STANDOFF_SQUARED: f32 = 0.8;
const NEAR_SQUARED: f32 = 0.4;
/// GOAL_PURSUE's end: a contact entry of kind 1 whose ray and muzzle line have both been clear at
/// least this long (s: the entry's +0x24 and +0x34, node+0x30 and +0x40, against 0.1, 0x3a4ff0;
/// FUN_0002c730 at 0x2c8a5-0x2c8c3: `Sensor::clear_for`). Before #547 the demo read them as "seen"
/// clocks.
pub(super) const PURSUE_SEEN: f32 = 0.1;
/// GOAL_REPOSITION_LOS_TO_TGT's point (FUN_0002a110): a link of the own point farther from the
/// character than this (its squared distance over 2.25, [0x3a53c0], compared at 0x2a196: 1.5 m)...
const REPOSITION_FAR: f32 = 1.5;
/// ... walked by its update (FUN_0002a870: FUN_00026d80 with 1.0, 0x3f800000, for its one entry; then FUN_000255d0 and
/// FUN_0004d970(brain, dir, 3, 1, 1): a run held to the pace level, slowed near its end).
const REPOSITION_RADIUS: f32 = 1.0;
const REPOSITION_MODE: i32 = 3;
/// FUN_00042620(1.0, 6.0), from the stuck handling (0x42820): the target seen within this (s) ...
const GUARD_SEEN: f32 = 1.0;
/// ... GOAL_ATTACK_GUARD pushed for this long (s).
const GUARD_TIME: f32 = 6.0;
/// The home area's leash (FUN_00018510): the spawn's h_f63b86a2 / h_062fbaf0 held at 7 at least
/// when both are given (not under 0), else the brain's constructor's 100 and 20 (0x166e7-0x166f1:
/// 0x42c80000, 0x41a00000).
const LEASH_MIN: f32 = 7.0;
const LEASH_RADIUS: f32 = 100.0;
const LEASH_HEIGHT: f32 = 20.0;
/// PATH_TOWARD_HOME's end (FUN_000347b0): done once FUN_000235d0 puts the character more than this
/// (m, 7.0) inside its home area. With e23's 7 m areas never: it walks to its route's end.
const HOME_DEEP: f32 = 7.0;
/// FUN_00024080's two numbers: the margin it refuses within (its third argument, 1.0 from
/// ATTACK_VARY's start and update) and the dot under which the target isn't homeward (0.3 at
/// 0x3a50b0, compared at 0x241b9).
const EDGE_MARGIN: f32 = 1.0;
const EDGE_DOT: f32 = 0.3;
/// PATH_TOWARD_HOME's mode (FUN_000347b0: FUN_0004d970 mode 3, a run, with both its last
/// arguments).
const HOME_RUN: i32 = 3;
/// How far ahead along its way (m) the demo's drive is aimed (play_enemies.rs `Drive::goal`): past
/// where the drive lets go (0.15 m + its slide, at most 1.4 m at a dash), so it never does while a
/// goal walks. The demo's.
const CARROT: f32 = 5.0;

/// A character's goals on routes (`Player::goals`): the state the brain keeps for them (see the
/// module notes).
#[derive(Clone, Debug, Default)]
pub struct Goals {
    /// GOAL_RETURN_HOME's (or PATH_TOWARD_HOME's) route is planned and walked (its start ran)
    home: bool,
    /// GOAL_PATH_TOWARD_HOME is on (`past_home`, `toward_home`)
    pub toward: bool,
    /// GOAL_PATROL's chain (the goal holder's +0x918, brain+0x958), walked once its first leg is
    /// over, and where the character was at its last step (FUN_00025870's from)
    pub chain: Option<Walker>,
    chain_last: Option<Vec3>,
    /// the attack goal drawn for this fight (EVT_ENEMY_SEEN's), None out of a fight
    pub attack: Option<i64>,
    /// the attack goal's approach (brain+0x4a8)
    approach: Approach,
    /// the approach's re-plan timer (s left, FUN_0002e800's 4 s)
    replan: f32,
    /// the target unreachable for so long (s: its contact's +0x80 bit 6 and +0x84)
    unreachable: f32,
    /// GOAL_PURSUE's state, or GOAL_REPOSITION_LOS_TO_TGT's: the goal the target pick's
    /// EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE drew (`draw_lost`, #547)
    pursuit: Pursuit,
    /// that goal's contact (its record's +0x58: the event's, the target the pick gave up) and
    /// event (7 or 0x21), queued from the goal's draw until the event goes (`end_chase`: the goal
    /// done or failed, FUN_000230d0 at 0x379ae; the pick's post, FUN_0004a860 at 0x4ab36-0x4ab3f;
    /// the contact gone; the fight's end). With `pursuit` Off it is set aside (`aside`): a goal
    /// that took the character over ended or erased the goal's record and not its event, which
    /// draws it again when the fight's turn comes back (#547's review)
    chase: Option<(Who, i64)>,
    /// REPOSITION's look (brain+0x488, the way across to look along): FUN_0002a870 sets it toward
    /// the brain's target, which the give-up has left at none, so it stays the way the attack goal
    /// last looked (the demo's: the way to the target as the goal starts)
    look: Vec3,
    /// GOAL_ATTACK_GUARD pushed by the stuck handling (FUN_00042620): s left
    guard: f32,
    /// the target and its distance last frame (BF_GOAL_WATCH)
    foe: Option<(Who, f32)>,
    /// EVT_TGT_TOO_CLOSE's re-arm timer and the walk away from a target that came too close,
    /// ATTACK_FALLBACK or MOVE_BACK (#383, play_fallback.rs)
    pub fallback: fallback::State,
    /// ATTACK_VARY's behaviours past its approach, the fire and pause timers the attack check's burst
    /// gate runs, the walk radius and the DODGE cooldown (#385, play_vary.rs)
    pub vary: vary::Vary,
    /// GOAL_IDLE_VARY's behaviours: the draw, its dwell timer, the 60 s lock (#620, play_idle_vary.rs)
    pub idle: idle_vary::IdleVary,
    /// a deathmatch bot's hunt and roam, which take its base goal's place once it has been calm a while (#810,
    /// play_bot_hunt.rs)
    pub hunt: bot_hunt::Hunt,
    /// a deathmatch bot's close-in: the walk to a target its fight can do nothing against, in the attack goal's place
    /// (#914, play_bot_close.rs)
    pub close: bot_close::CloseIn,
    /// the goals pushed over the attack goal (EVT_SHOT_AT's GOAL_DODGE, the hit reactions) and the
    /// attack goal's start again under them (#385, #405, play_restart.rs)
    pub pushed: restart::State,
    /// the grenade throw: its triggers' clocks (EVT_TGT_ENTRENCHED, EVT_TGT_IN_GROUP), its cooldown,
    /// its stock of grenades and the goal while it runs (#386, play_throw.rs)
    pub throw: throw::State,
    /// GOAL_ATTACK_MOLOTOV's step and its route's timer (#374, play_special_goals.rs)
    pub special: special_goals::State,
    /// the goals a level's ai-triggers pushed over the brain's own, and the AI inventory's selection
    /// (#428, play_ai_triggers.rs)
    pub script: ai_triggers::Stack,
    /// the calls for help it made and was told of, and the goal they drew (GOAL_INVESTIGATE, INVESTIGATE_GUARD:
    /// #388, play_alarm.rs)
    pub alarm: alarm::State,
    /// the noises it made this frame and its movement noise's timer (brain+0x9a4: #387, play_hearing.rs); what it
    /// hears joins `alarm`'s queue
    pub hearing: hearing::State,
    /// EVT_FIRST_ENEMY_KNOWN queued and the GOAL_ALERT it draws, its timer B and the `alert` overlay (#389,
    /// play_alert.rs)
    pub alert: alert::State,
    /// GOAL_HIDE and GOAL_HIDE_SLOPPY while they run, and the retry timer a start that found no point sets (#453,
    /// play_hide.rs); the event 93 that draws them joins `alarm`'s queue
    pub hide: hide::State,
    /// the attack goal of a fight that goes on was erased (`attack_erased`), by GOAL_ALERT (#389) or a deathmatch bot's
    /// close-in (#914, play_bot_close.rs): set from then until the fight's end (`fight_over`), through the fresh attack goal
    /// drawn after ALERT or the close-in, so that `fight_ended` (play_brain.rs) runs `fight_over` even when the fight ends with
    /// no attack goal drawn (no contact left during ALERT, on a walk home after it, or during the close-in's walk)
    pub fight_held: bool,
    /// the standing attack goal's start (ATTACK_GUARD, GUARD_CROUCH: 0x31943) has posted its call for help. The
    /// approaching goals' start is `approach` at `Start`, which posts as it runs; a standing goal has no approach, so
    /// this flag stands for it, cleared wherever the goal's start would run again (`fight_over`, `fight_paused`,
    /// `restart_attack`, `redraw_attack`, `stuck_guard`)
    called: bool,
}

/// The attack goal's approach (brain+0x4a8, FUN_0002e490 / FUN_0002e9c0): 0 not decided (the
/// goal's start to run), 1 the route to the target, 2 standing (the strafes and dodges of
/// ATTACK_VARY's state 2 are #26's). 3 (an event point's route, +0x88 bit 13) has no event in the
/// demo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Approach {
    #[default]
    Start,
    On,
    Standing,
}

/// GOAL_PURSUE (FUN_0002c730's brain+0x72c state 2, walking): not on, or walking; or
/// GOAL_REPOSITION_LOS_TO_TGT walking to its point (`Reposition`, #385), which the same events draw
/// first. A draw whose goals both refuse drops its event (FUN_00054bc0): `Off`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pursuit {
    #[default]
    Off,
    On,
    Reposition,
}

impl Goals {
    /// The goal it runs now, for the log and the watch: ATTACK_GUARD, PURSUE, the attack goal, a
    /// walk home, the patrol. (The stuck handling's ATTACK_GUARD over a scripted record is on top of it: #655)
    fn now(&self) -> &'static str {
        if let Some(n) = self.script.name().filter(|_| self.guard <= 0.0) {
            scripted_name(n)
        } else {
            self.now_name()
        }
    }

    /// The brain's own goal it runs now (`now` without the scripted goals over it), for the log: what an
    /// ai-trigger's push covers (play_ai_triggers.rs).
    pub fn now_name(&self) -> &'static str {
        if let Some(n) = self.alert.name() {
            n
        } else if let Some(n) = self.hide.name() {
            n
        } else if self.throw.running() {
            "THROW_GRENADE"
        } else if self.toward {
            "PATH_TOWARD_HOME"
        } else if self.fallback.pound {
            "ATTACK_SM_GROUNDSHAKE"
        } else if let Some(o) = self.pushed.over() {
            match o {
                restart::Over::Dodge(_) => "GOAL_DODGE (EVT_SHOT_AT)",
                restart::Over::Reaction => "a hit reaction",
            }
        } else if let Some(w) = self.fallback.walk {
            w.name()
        } else if self.special.running() {
            if self.special.busy() { "ATTACK_MOLOTOV (toggled)" } else { "ATTACK_MOLOTOV" }
        } else if self.guard > 0.0 {
            "ATTACK_GUARD (stuck)"
        } else if self.pursuit == Pursuit::On {
            "PURSUE"
        } else if self.pursuit == Pursuit::Reposition {
            "REPOSITION_LOS_TO_TGT"
        } else if let Some(n) = self.close.name() {
            // (#914: a deathmatch bot's in its attack goal's place)
            n
        } else if self.attack.is_some() {
            match self.approach {
                Approach::On => "attack: approach",
                // (ATTACK_VARY's states past its approach, play_vary.rs; GOAL_ATTACK's stand stays 2)
                Approach::Standing => match self.vary.state {
                    vary::State::Stand => "attack: stands",
                    vary::State::Crouch => "attack: crouches",
                    vary::State::Lateral => "attack: MOVE_LATERAL",
                    vary::State::Back => "attack: MOVE_BACK",
                    vary::State::Forward => "attack: runs forward",
                    vary::State::Dodge => "attack: DODGE",
                    vary::State::DodgeShort => "attack: DODGE_SHORT",
                },
                Approach::Start => "attack",
            }
        } else if let Some(n) = self.alarm.name() {
            n
        } else if self.home {
            "RETURN_HOME"
        } else if self.chain.is_some() {
            "PATROL"
        } else if let Some(n) = self.hunt.name() {
            // (#810: a deathmatch bot's in its base goal's place)
            n
        } else {
            "-"
        }
    }

    /// The fight is over (no contact left): the attack goal's and the pursuit's state dropped (the
    /// goals' ends reset the route, which the caller does: FUN_0002e7b0, GOAL_ATTACK's and
    /// ATTACK_VARY's, and 0x28e70, GOAL_PURSUE's).
    pub fn fight_over(&mut self) {
        self.attack = None;
        self.fight_held = false;
        self.approach = Approach::Start;
        self.called = false;
        self.pursuit = Pursuit::Off;
        self.chase = None;
        self.unreachable = 0.0;
        self.guard = 0.0;
        self.foe = None;
        self.fallback.fight_over();
        self.throw.fight_over();
        self.special.fight_over();
        // (nothing waits over the attack goal; a dodge or reaction still playing plays out)
        self.pushed = restart::State::default();
    }

    /// The attack goal's start again under a goal that ran over it (FUN_000377b0 at 0x37d85,
    /// play_restart.rs; an event's GOAL_THROW_GRENADE, play_throw.rs `finish`): its approach decided
    /// again and ATTACK_VARY's behaviours dropped by its start (`fight`, FUN_0002c9d0); a REPOSITION
    /// or PURSUE that ran is set aside with its event queued (`set_aside`), started again by
    /// play_brain.rs `think`; the goal drawn, its timers and the walk away from a target too close
    /// kept. The cover goals' start is the caller's (play_brain.rs: the end called as the goal was
    /// pushed lets `cover::fight` start them again).
    pub fn restart_attack(&mut self) {
        self.approach = Approach::Start;
        self.called = false;
        self.set_aside();
    }

    /// The attack goal is broken off for a while (PATH_TOWARD_HOME over it): its approach and the
    /// pursuit start again after (the goal's start runs again: a REPOSITION or PURSUE set aside with
    /// its event, `set_aside`), the goal drawn kept; a walk away from a target too close is over (its
    /// route is reset with the rest, the caller's).
    pub fn fight_paused(&mut self) {
        self.approach = Approach::Start;
        self.called = false;
        self.set_aside();
        self.fallback.walk = None;
        // (a Molotov Mutant's run that was cut off starts again; one that has sent its toggle never ends)
        if !self.special.busy() {
            self.special.fight_over();
        }
    }

    /// GOAL_THROW_GRENADE took the character over (play_throw.rs `begin`: an event's push calls the
    /// running goal's end first, FUN_0003b750): a walk home (GOAL_PATH_TOWARD_HOME, GOAL_RETURN_HOME's
    /// route) and the attack's approach and pursuit are given up and start again once the throw is
    /// done; the walk away from a target too close is the fallback's (`fallback::interrupted`).
    pub fn took_over(&mut self) {
        self.toward = false;
        self.home = false;
        self.fight_paused();
    }

    /// The target and its distance as the fallback's frame saw them (BF_GOAL_WATCH).
    pub fn note_foe(&mut self, who: Who, d: f32) {
        self.foe = Some((who, d));
    }

    /// The fallback is over and the personality's attack goal is drawn again (the game's goal
    /// machine draws EVT_ENEMY_SEEN's entry anew once the interrupting goal is done; F2b's Ugly
    /// went from ATTACK_FALLBACK to ATTACK_GUARD_CROUCH). A REPOSITION or PURSUE that ran is set
    /// aside with its event (`set_aside`): the callers whose goal's event went with it end it
    /// (`end_chase`).
    pub fn redraw_attack(&mut self) {
        self.attack = None;
        self.approach = Approach::Start;
        self.called = false;
        self.set_aside();
    }

    /// REPOSITION or PURSUE, if one runs, is set aside (#547's review): a goal pushed over it (a dodge, a hit reaction,
    /// the throw, a scripted goal: classes with bit 5 or a scripted record, which FUN_00055c00 leaves under them) has it
    /// started again when it pops (FUN_000377b0 at 0x37d85), and a goal drawn over it (PATH_TOWARD_HOME, GOAL_ALERT, a
    /// turret's ATTACK_GUARD: 106 and 16 class 0, 14 class 2, FUN_000560c0's table, which has 10 and 110 at 2) erases it,
    /// its event staying queued (decay 1, `default`'s h_f167afaa) to draw it afresh once nothing outranks it. Either
    /// way its event stays (`chase`), which play_brain.rs `think` draws again when the fight's turn comes back
    /// (`aside`, `draw_lost`: the entry's draw, the same goal for `default`'s REPOSITION 1 : PURSUE 0 while
    /// REPOSITION's start passes; a PURSUE started again after REPOSITION's refusal is the demo's draw, not traced
    /// further). Its walk is the caller's to stop with the route.
    fn set_aside(&mut self) {
        self.pursuit = Pursuit::Off;
    }

    /// The event REPOSITION or PURSUE runs on, or waits on set aside, is gone, and its goal with it (#547): the goal done or
    /// failed (its update's 2 or 0 pops its event, FUN_000230d0 at 0x379ae), the target pick's post (FUN_0004a860 deletes 7
    /// and 0x21, FUN_000395d0 at 0x4ab36 and 0x4ab3f), or its contact gone (PURSUE's update fails with its record's contact
    /// gone, FUN_0002c730; the demo's for REPOSITION too), the fight's end with it (play_brain.rs `fight_ended`).
    pub fn end_chase(&mut self) {
        self.pursuit = Pursuit::Off;
        self.chase = None;
    }

    /// The attack goal ended and erased under GOAL_ALERT (#389: FUN_0003b750 calls its end before ALERT's start,
    /// FUN_00055c00 erases its record after), or by a deathmatch bot's close-in, Reloaded's own (#914, play_bot_close.rs:
    /// a goal of its own in the attack goal's place): its own state goes as a fight's end takes it (the approach, the clocks
    /// of its lost sight and blocked line, the stuck handling's ATTACK_GUARD, the goals pushed over it, a walk away from a
    /// target too close), to be drawn afresh from EVT_ENEMY_SEEN when ALERT or the close-in is over; a REPOSITION or PURSUE
    /// that ran is erased the same way, its event left queued (`set_aside`, #547's review); the sense step's posts and
    /// clocks stay (the fight goes on), and `fight_held` keeps the fight's end to come (`fight_over`).
    pub fn attack_erased(&mut self) {
        self.redraw_attack();
        self.fight_held = true;
        self.unreachable = 0.0;
        self.guard = 0.0;
        self.foe = None;
        self.fallback.walk = None;
        if !self.special.busy() {
            self.special.fight_over();
        }
        self.pushed = restart::State::default();
    }

    /// The base goal is let go (a fight begins, a draw again, a script holds the character): the
    /// walk home's and the patrol's state dropped.
    pub fn calm_over(&mut self) {
        self.home = false;
        self.chain = None;
        self.chain_last = None;
    }

    /// GOAL_IDLE_VARY reset its route (a pause's set-up, the 60 s lock: FUN_0004e8f0 on brain+0x930, #620): a walk home RETURN_HOME
    /// ran as one of its behaviours is given up, its start to run again if the behaviour comes round.
    pub fn home_given_up(&mut self) {
        self.home = false;
    }

    /// Whether GOAL_REPOSITION_LOS_TO_TGT or GOAL_PURSUE runs: the goal of the target pick's
    /// EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE, which holds the fight while no EVT_ENEMY_SEEN is
    /// queued (#547, play_brain.rs `think`).
    pub fn pursuing(&self) -> bool {
        matches!(self.pursuit, Pursuit::On | Pursuit::Reposition)
    }

    /// The contact REPOSITION or PURSUE runs on (its record's +0x58, the event's: the target the pick
    /// gave up), while one runs.
    pub fn chasing(&self) -> Option<Who> {
        self.chase.filter(|_| self.pursuing()).map(|c| c.0)
    }

    /// The contact of the event a REPOSITION or PURSUE was drawn from, while that event is queued: its
    /// goal running or set aside (`chase`).
    pub fn chased(&self) -> Option<Who> {
        self.chase.map(|c| c.0)
    }

    /// The event REPOSITION or PURSUE was drawn from (7 or 0x21), queued while its goal runs or waits
    /// set aside: the heap's summary (play_alarm.rs `rest`) and the calls' `outrank` read it.
    pub fn chase_event(&self) -> Option<i64> {
        self.chase.map(|c| c.1)
    }

    /// The REPOSITION or PURSUE set aside by a goal that took the character over (`set_aside`): its
    /// contact and event, still queued, to be drawn again (play_brain.rs `think`, #547's review).
    pub fn aside(&self) -> Option<(Who, i64)> {
        self.chase.filter(|_| !self.pursuing())
    }

    /// Whether the goal on top is one of FUN_0002e330's cases (its switch on the record's goal id,
    /// the jump table at 0x2e41c: `SHOT_BLOCKAGE_GOALS`), so that the target pick's give-up test
    /// posts EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE (#547, play_brain.rs `pick`): the attack goal
    /// with nothing over it, the stuck handling's ATTACK_GUARD (14, FUN_00042620), or a turret's
    /// ATTACK_GUARD (14 as well, EVT_TURRET's: `turret_goal`, #540, play_turret_contacts.rs; its 18.5
    /// is over the attack goal's 18, so it is on top while it runs). Not under a scripted goal,
    /// GOAL_ALERT or GOAL_HIDE, a call's INVESTIGATE or INVESTIGATE_GUARD (11 and 13, which a call
    /// runs only over what it outranks: USER9's 99 over the fight), the throw, a walk home, the
    /// fallback or the pound, a dodge or a hit reaction, the Molotov run, nor in REPOSITION, PURSUE
    /// or a calm goal (the order `now_name` reads them in: the first that runs is the one on top). The stuck handling's
    /// ATTACK_GUARD pushed over a scripted record is on top of it (#655, play_ai_triggers.rs `run`).
    pub fn loses_sight(&self, turret_goal: bool) -> bool {
        if (self.script.name().is_some() && self.guard <= 0.0) || self.alert.name().is_some() || self.hide.name().is_some() || self.alarm.name().is_some()
            || self.throw.running() || self.toward || self.fallback.pound || self.pushed.over().is_some() || self.fallback.walk.is_some() {
            return false;
        }
        if turret_goal || self.guard > 0.0 {
            return true;
        }
        !self.special.running() && !self.pursuing() && self.attack.is_some_and(shot_blockage_goal)
    }

    /// REPOSITION (`pursue` false) or PURSUE has started for the event `event` about `who` (`draw_lost`).
    pub(super) fn chase_started(&mut self, pursue: bool, who: Who, event: i64) {
        self.pursuit = if pursue { Pursuit::On } else { Pursuit::Reposition };
        self.chase = Some((who, event));
    }
}

/// BF_GOAL_WATCH's name for a scripted goal on top (an ai-trigger's, play_ai_triggers.rs `Stack::name`):
/// the ones the demo runs by their GOAL_ names less the prefix, marked as the script's.
fn scripted_name(n: &'static str) -> &'static str {
    match n {
        "GOAL_ATTACK_SM_GUTTERBALL" => "ATTACK_SM_GUTTERBALL (scripted)",
        "GOAL_ATTACK_SM_GROUNDSHAKE" => "ATTACK_SM_GROUNDSHAKE (scripted)",
        // (#655: the walks to a record's point and INVESTIGATE's run to it; the instant goals and ALERT with no record object
        // pop in the frame they start and never show)
        "GOAL_ATTACK" => "ATTACK (scripted)",
        "GOAL_ATTACK_VARY" => "ATTACK_VARY (scripted)",
        "GOAL_IDLE" => "IDLE (scripted)",
        "GOAL_INVESTIGATE" => "INVESTIGATE (scripted)",
        _ => "a scripted goal",
    }
}

/// The home area's leash (FUN_00023630 on the record at brain+0x1ec): the home object (the home
/// point; for a spawn without a home-point its own world point as it was made, char+0x24c), the
/// radius across (+0x28, brain+0x214) and the height span (+0x2c, brain+0x218) round it, and
/// whether it holds (+0x30 bit 1, brain+0x21c bit 1: FUN_00018510 sets it for a spawn without a
/// home-point and clears it for one with, which RETURN_HOME's update sets again at home, 0x3472a).
#[derive(Clone, Copy, Debug)]
pub struct Leash {
    pub on: bool,
    pub at: Option<Vec3>,
    pub radius: f32,
    pub height: f32,
}

impl Default for Leash {
    /// The brain's constructor's (0x166e7-0x166fb): off, 100 m across, 20 m high.
    fn default() -> Self {
        Leash { on: false, at: None, radius: LEASH_RADIUS, height: LEASH_HEIGHT }
    }
}

impl Leash {
    /// A spawn's (FUN_00018510): the trigger's h_f63b86a2 and h_062fbaf0 (`radius`, `height`), each
    /// at least LEASH_MIN when neither is under 0, else the constructor's; on for a spawn without a
    /// home-point, off for one with.
    pub fn of(radius: f32, height: f32, home_point: bool) -> Leash {
        let given = radius >= 0.0 && height >= 0.0;
        Leash {
            on: !home_point,
            at: None,
            radius: if given { radius.max(LEASH_MIN) } else { LEASH_RADIUS },
            height: if given { height.max(LEASH_MIN) } else { LEASH_HEIGHT },
        }
    }

    /// FUN_00023630: whether position `p` lies inside the leash: always with no home or the bit
    /// clear; else under the home's height + half the span and over it less half the span, and
    /// within the radius across.
    pub fn inside(&self, p: Vec3) -> bool {
        let Some(h) = self.at.filter(|_| self.on) else { return true };
        if h.y + self.height * 0.5 <= p.y {
            return false;
        }
        h.y - self.height * 0.5 < p.y && p.xz().distance_squared(h.xz()) <= self.radius * self.radius
    }

    /// FUN_000235d0: how far inside the home area position `p` is (m): the lower of the whole
    /// height span less its height over the home (the span not halved, as FUN_00023630 halves it)
    /// and the radius less its distance across (FUN_00023540); FLT_MAX with no home or the bit
    /// clear. PATH_TOWARD_HOME is done over HOME_DEEP, ATTACK_VARY refuses under EDGE_MARGIN.
    pub fn margin(&self, p: Vec3) -> f32 {
        let Some(h) = self.at.filter(|_| self.on) else { return f32::MAX };
        (self.height - (p.y - h.y)).min(self.radius - p.xz().distance(h.xz()))
    }

    /// FUN_00024080(brain, target, 1.0): whether a character at `me` stands at its home area's edge
    /// (`margin` under EDGE_MARGIN) with target `t` not homeward (the dot of the way to the home,
    /// 3D and unit, with the way to the target, across and unit, under EDGE_DOT): ATTACK_VARY's
    /// start refuses (0x2cac2) and its update fails (0x2d866) then. False with no home or the bit
    /// clear (the margin FLT_MAX).
    pub fn at_edge(&self, me: Vec3, t: Vec3) -> bool {
        if self.margin(me) >= EDGE_MARGIN {
            return false;
        }
        let Some(h) = self.at else { return false };
        let to_t = Vec2::new(t.x - me.x, t.z - me.z).normalize_or_zero();
        let to_h = (h - me).normalize_or_zero();
        to_h.x * to_t.x + to_h.z * to_t.y < EDGE_DOT
    }
}

/// How a goal asks FUN_0004d970 to move: the mode (2 a walk, 3 a run, 4 the dash), whether the
/// pace level holds it (its fourth argument, `clamp`) and whether FUN_0004d840 slows it near its
/// way's end (its fifth, `near`). RETURN_HOME, PATROL, PURSUE and GOAL_ATTACK pass both; ATTACK_VARY's
/// approach neither (FUN_0002d710 at 0x2e1d1: `FUN_0004d970(brain, dir, mode, 0, 0)`), so it moves
/// at its mode at once.
#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub mode: i32,
    pub clamp: bool,
    pub near: bool,
}

impl Move {
    /// A goal's walk at `mode`, held to the pace level and slowed near its way's end.
    pub fn held(mode: i32) -> Move {
        Move { mode, clamp: true, near: true }
    }
}

/// The world's ray as the route code asks it (play_nav.rs `clear`, FUN_0004ce30).
fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// Whether BF_BRAIN_LOG is set (the brains' log, which the goals' lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// FUN_000255d0 then FUN_0004d970 for a level character walking a goal toward `target` (the walk's
/// steering target, brain+0x478) as `mv` asks: the direction through the AI's avoidance
/// (play_avoid.rs `steer`); the mode asked into the pace record ([brain+0x1a8]+4, which its level
/// climbs toward, play_routes.rs `pace_ramp`) and, with `mv.near`, lowered near the way's end or a
/// corner (FUN_0004d840: `routes::pace_near`, by the stop point brain+0x1b4 when the approach set
/// one, `Router::stop`; without the level's points by that alone, `pace_to`); the move at the mode,
/// held to the level with `mv.clamp`, turned at most 200 degrees a second (FUN_00019af0,
/// `avoid::move_turn`); not on into a liquid that burns (`routes::shore`, the routes' safety net).
/// The demo moves an enemy type by its drive (play_enemies.rs: FUN_0012c6c0, the type's speed for the
/// motion type, the body turned as the game's, `avoid::body_turn`), toward a point CARROT m along the move: a walk at
/// level 2, a run at 3, the dash at 4 (a run inside a prism, BF_TEST_PRISM); at level 1 (a stand,
/// the stick at 0.01: the pace record's start, a drop) it stands this frame, the mode asked kept so
/// the level climbs toward it. `ready`: the gun raised (the ready-script's clips: the fight's). (A
/// squad-type character's brain has no drive: its walk moves nothing, as before #336.)
///
/// An enemy's walk is picked against its own view (#444, `Aim::Own`): FUN_00019ed0 turns the view toward the steering
/// direction at the type's rate x char+0x7ec (`avoid::drive_view_turn`) whatever the goal, and FUN_001195c0 picks its
/// motion from the move against it (`fallback::picked_mt`: forward, a side step, backing off), so a walk whose first
/// step lies behind the way it faces backs off until its view has come round.
pub fn go(m: &mut Player, g: Option<&Graph>, target: Vec3, mv: Move, ready: bool, dt: f32) {
    walk(m, g, target, mv, Aim::Own, ready, dt);
}

/// `go` for a walk that keeps its gaze on `face` (a position: the fallback's target, play_fallback.rs)
/// and fires at it: the motion picked as the game's is, by the move against the view
/// (`fallback::facing_mt`: forward, a side step, or backing off, each at the walk or the run by the
/// pace; `ready`, the gun up, loosens the pick's straight test), and the drive leaves the aim and the fire the brain
/// gave it (`Drive::fire`). With `None` it is `go`.
#[allow(clippy::too_many_arguments)]
pub fn go_facing(m: &mut Player, g: Option<&Graph>, target: Vec3, mv: Move, face: Option<Vec3>, ready: bool, dt: f32) {
    walk(m, g, target, mv, face.map_or(Aim::Own, Aim::Face), ready, dt);
}

/// GOAL_TURN's walk (0x33c80, #387, #444): `go` while the turn route (brain+0x684) is set. The steering is toward `ahead`
/// (the route's last entry, 10 m along the way), which FUN_00019ed0 turns the view toward; but the move is straight
/// along the view (`avoid::along_view`: (0, 0, -|dir|), FUN_00019af0 not run), so the walk bends round with the view and
/// the body, whose request is the move's yaw, follows it. The pick is forward all through: the move is the view's own.
/// A direction the feelers made (a wall ahead) holds the walk, not the turn: the update asks FUN_000255d0 again without
/// them (0x33d9f) and stands this frame (FUN_0004d970 mode 1, 0x33e42), the view turning on toward the plain way.
/// A direction the character push made (its stage 2, in either call) ends the goal at once, with no move asked: the update
/// zeroes its output and answers 2 as it does once turned (0x33dc6, 0x33da4, 0x33dad). True then, for a deathmatch bot
/// (#951): the push turned its view off the way for as long as the others stood there, up to `alarm`'s TURN_LIMIT.
/// (Not modelled: that end for any other character, whose turn the push still steers, as before; and FUN_00033b00's stand
/// for a point with few links.)
pub fn go_turn(m: &mut Player, g: Option<&Graph>, ahead: Vec3, mv: Move, dt: f32) -> bool {
    walk(m, g, ahead, mv, Aim::Along, false, dt)
}

/// What a walk's view and move are made from (`walk`).
#[derive(Clone, Copy, Debug)]
enum Aim {
    /// the character's own view, turned toward the steering direction (FUN_00019ed0), the move FUN_00019af0's turn of it
    Own,
    /// a gaze point the walk keeps its view on (the fallback's target, GOAL_ALERT's look): the pick is against the way to it
    Face(Vec3),
    /// the turn route set: the move straight along the view (`go_turn`)
    Along,
}

/// `go`'s body (see there): `aim` says which view the motion is picked against and what the move is. True, and nothing asked of
/// the character, when a deathmatch bot's turn is over by the character push (`go_turn`).
fn walk(m: &mut Player, g: Option<&Graph>, target: Vec3, mv: Move, aim: Aim, ready: bool, dt: f32) -> bool {
    // (#944: a deathmatch bot's round a teleporter pad's plate that lies on its line and isn't its route's, `routes::round_plate`; a turn on the spot has no way to go)
    let target = g.filter(|_| !matches!(aim, Aim::Along)).map_or(target, |g| routes::round_plate(m, g, target));
    let (mut dir, mut stage) = avoid::steer(m, target);
    let mut mv = mv;
    if matches!(aim, Aim::Along) && stage == avoid::Stage::Feelers {
        // (GOAL_TURN's update, 0x33d76-0x33e46: a direction the feelers made is asked for again without them (the stage
        // mask 1), and the character stands this frame, the mode 1 (FUN_0004d970(.., 1, 1, 0)), its view turning toward
        // what the second call gives: the plain way to the turn route's place. So a wall ahead holds the walk, never the
        // turn)
        (dir, stage) = avoid::steer_without_feelers(m, target);
        mv.mode = 1;
    }
    if matches!(aim, Aim::Along) && stage == avoid::Stage::Push && routes::bot(m) {
        return true;
    }
    m.router.asked = mv.mode;
    if mv.near {
        match (g, m.router.stop) {
            (Some(g), _) => routes::pace_near(m, g),
            (None, Some(stop)) => routes::pace_to(m, stop),
            _ => {}
        }
    }
    let level = if mv.clamp { m.router.asked.min(m.router.cap) } else { m.router.asked };
    let size = avoid::move_size(level);
    // (an enemy's own view, FUN_00019ed0: turned toward the steering direction every frame it has one, even held at a
    // stand, where the stick is under the dead zone but the direction isn't zero; marked as the drive's, whose body the
    // gait leaves, play.rs `step_player`. A gaze point has its own)
    let view = (enemies::enemy(m) && !matches!(aim, Aim::Face(_))).then(|| avoid::drive_view_turn(m, dir, size, dt));
    let way = match (aim, view) {
        (Aim::Along, Some(v)) => avoid::along_view(m, v, dir, size),
        _ => avoid::move_turn(m, dir, size, dt),
    };
    let mt = match level {
        ..=1 => None,
        2 => Some(enemies::MT_WALK),
        3 => Some(enemies::MT_RUN),
        _ => Some(if routes::in_prism() { enemies::MT_RUN } else { enemies::MT_DASH }),
    };
    let (mt, back) = match (mt, aim, view) {
        (Some(by_pace), Aim::Face(f), _) => {
            let (mt, back) = fallback::facing_mt(m, by_pace, way, f, ready);
            (Some(mt), back)
        }
        (Some(by_pace), Aim::Own, Some(v)) if way != Vec2::ZERO => {
            let (mt, back) = fallback::picked_mt(m, by_pace, way, v, ready);
            (Some(mt), back)
        }
        (mt, _, _) => (mt, false),
    };
    if let Some(v) = m.router.avoid.view.as_mut().filter(|_| view.is_some()) {
        v.backing = back;
    }
    let mt = mt.map(|mt| run_stand_in(m, mt));
    let held = way.length_squared() < 1e-6 || routes::shore(m, way, dt);
    if turn_log_on() {
        turn_log(m, aim, level, way, mt.filter(|_| !held), back);
    }
    match mt.filter(|_| !held) {
        Some(mt) => drive(m, mt, way, ready, matches!(aim, Aim::Face(_)), back),
        None => {
            brain::stop_walk(m);
            // (held at a stand its view still turns: the next walk's pick is against where it has come to)
            if view.is_some() {
                m.router.avoid.hold();
            } else {
                m.router.avoid.stand();
            }
        }
    }
    false
}

/// Whether BF_TURN_LOG is set (`turn_log`).
fn turn_log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_TURN_LOG").is_ok_and(|v| v != "0"))
}

/// BF_TURN_LOG=1 (test hook, #444): each frame a level character's goal walks or holds it (`walk`), one line with what
/// FUN_00019ed0 and FUN_001195c0 made of it: the aim (its view, `Avoid::view`: `-` with none, a gaze point's walk), the body,
/// the move (the stick's yaw in the world, `-` for none), the pace level and the mode asked, the motion the pick came to
/// (`back`: the backward case, FUN_001195c0's char+0x800 = 0; `-` for a stand) and the speed its drive has. Degrees, the demo's
/// yaw (0 down -z, positive to the left); the take's watch logs have the game's `face` and `aim` (face = -yaw - 90).
fn turn_log(m: &Player, aim: Aim, level: i32, way: Vec2, mt: Option<i64>, back: bool) {
    let deg = |a: f32| format!("{:.1}", a.to_degrees());
    let view = match aim {
        Aim::Face(f) => Some(avoid::yaw_of(Vec2::new(f.x - m.position.x, f.z - m.position.z))),
        _ => m.router.avoid.view.map(|v| v.yaw),
    };
    println!("t={:.3} turn {}: {} level {level}/{} aim {} body {} move {} mt {}{} speed {:.2} at ({:.2}, {:.2})", m.sim_time, unit_name(m),
             match aim { Aim::Own => "own", Aim::Face(_) => "gaze", Aim::Along => "turn" }, m.router.asked, view.map_or("-".into(), deg), deg(m.yaw),
             if way == Vec2::ZERO { "-".into() } else { deg(avoid::yaw_of(way)) }, mt.map_or("-", enemies::mt_name), if back { " back" } else { "" },
             Vec2::new(m.enemy.velocity.x, m.enemy.velocity.z).length(), m.position.x, m.position.z);
}

/// `mt`, or MT_WALK for an MT_RUN that `m`'s MOTION table lacks. Of the data's motion sets only the
/// campaign Hunter Lord's ms_hunter_lord (m09_c, m14_d) has no MT_RUN (#385's scan of the decoded
/// sets), and its MOTIONs' transitions send a run request (motion-type 34) to its WALK MOTION
/// h_09f372a5, from every MOTION but its second dash (whose goes to the dash h_f57a4192, which the
/// demo doesn't follow): the game walks it where a run is asked (the motion request taking the
/// current motion's transition, FUN_0012eab0). Without this a drive in MT_RUN has no clip and is
/// dropped every frame, so a run asked of it (the approach's, ATTACK_VARY's RUN_LATERAL / RUN_BACK,
/// the fallback's, the cover walk's: play_cover.rs `walk`) never moved it.
pub fn run_stand_in(m: &Player, mt: i64) -> i64 {
    let has = |mt: i64| m.loaded.as_ref().is_some_and(|l| l.motions.has(mt));
    if mt == enemies::MT_RUN && !has(enemies::MT_RUN) && has(enemies::MT_WALK) { enemies::MT_WALK } else { mt }
}

/// The drive (play_enemies.rs) in motion type `mt` toward CARROT m along `way`: the drive it has
/// re-aimed when it's the same motion, else a new one, but not while a hit reaction is due or plays
/// (the walk waits for it). `fire`: it walks firing (`Drive::fire`); `back`: the pick was the backward
/// case (`Drive::back`).
fn drive(m: &mut Player, mt: i64, way: Vec2, ready: bool, fire: bool, back: bool) {
    let goal = m.position.xz() + way.normalize_or_zero() * CARROT;
    if let Some(d) = m.enemy.drive.as_mut().filter(|d| d.mt == mt && d.ready == ready) {
        d.goal = Some(goal);
        (d.fire, d.back) = (fire, back);
    } else if !enemies::reacting(m) {
        enemies::drive(m, mt, Some(goal), ready);
        if let Some(d) = m.enemy.drive.as_mut() {
            (d.fire, d.back) = (fire, back);
        }
    }
}

/// A goal stands this frame (FUN_0004d970 asked a stand, mode 1): its walk stops and nothing of its
/// move is kept for the next frame's turn (`let_go`).
pub fn stand(m: &mut Player) {
    brain::stop_walk(m);
    m.router.asked = 1;
    let_go(m);
}

/// A goal stands this frame **without a call of FUN_0004d970**: its update returns with the move output
/// it zeroed first and never asks for a mode (GOAL_THROW_GRENADE's selection, use and timer, 0x35490), so
/// the character stands and the pace record's mode asked stays what the last call wrote: its level goes on
/// climbing or falling toward that one (play_routes.rs `pace_ramp`), where `stand` has it fall to a stand a
/// notch at a time (#431). The walk stops and nothing of its move is kept for the next frame's turn, as in
/// `stand`.
pub fn stand_unasked(m: &mut Player) {
    brain::stop_walk(m);
    let_go(m);
}

/// A goal's stand for the steering record: no direction and no move kept for the next frame's turn, and the view
/// kept when a brain goal's walk turned it (`View::driven`, #444's third round). The view is the character's frame
/// (char+0x5bc), which no goal's end or stand resets (its writers are the set-up FUN_00110d30, the turn FUN_00119fa0
/// and the pitch FUN_0011e7c0): the AI update only turns it toward the direction the frame's goals gave
/// (FUN_00019ed0), so a goal that takes over in the same frame (the goal machine running the next one,
/// FUN_000377b0) walks against the view the last one left. Before, the stand let it go and the next
/// walk made a new one from the body: e34's Shrike Hound, whose RETURN_HOME is drawn again behind each INVESTIGATE
/// a weapon-fire noise starts and ends in a frame, backed off from a view re-made from its body, which a back step
/// keeps on the move's reverse, so its view swung back 45-65 degrees each time and the back step ran on. A frame no
/// walk turns the view still lets it go (`Avoid::tick`), as the demo's stand faces the body its own way. Another
/// walker's view (the stick's, `view_turn`) goes with the stand, as before.
fn let_go(m: &mut Player) {
    if m.router.avoid.view.is_some_and(|v| v.driven) {
        m.router.avoid.hold();
    } else {
        m.router.avoid.stand();
    }
}

/// What a goal's update returned: still on (1), over (2), or its start refused (0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Done,
    Refused,
}

/// GOAL_RETURN_HOME (`goal` its name for the log; PATH_TOWARD_HOME shares its start, `toward_home`)
/// for `m` (`label` its log name) to world point `home` (the graph's node) at
/// `mode` (FUN_00034690: 2, or the spawn's `locomotion`, the goal's +0x94, when over 2;
/// FUN_0004d970 takes +0x94 over any mode when it isn't 0, so locomotion 1 is a stand):
///  - the start (0x345d0), once: refused when `refused` (brain+0x3c4 bit 11, set by a refusal and
///    never cleared), when the own point's +0x24 bit 15 (h_1346678f) isn't the home point's, or when
///    no route is found (FUN_00041660 into brain+0x930); a refusal sets `refused`;
///  - the update (FUN_00034690): the route walked at 2 m (FUN_00026d80: the home point's own radius,
///    h_e6564e8a, when it has one), steered and moved (`go`, FUN_0004d970 with both its last
///    arguments); its end: done (the goal record's +0x88 bit 1), and the leash goes on (`Leash::on`,
///    brain+0x21c bit 1, 0x3472a); an empty route: done.
///
/// A mode of 1 doesn't move it: the route is walked only as far as it stands (within the radius of
/// its end: home), else the caller gives the walk up (the demo's, as before #336).
pub fn home(m: &mut Player, g: &mut Graph, home: u32, mode: i32, refused: &mut bool, label: &str, goal: &str, dt: f32) -> Status {
    if !m.goals.home {
        let bit15 = |p: u32| g.nodes[p as usize].flags & WorldPoint::BIT_15 != 0;
        let why = if *refused {
            Some("refused before (brain+0x3c4 bit 11)")
        } else if m.router.own.point.is_none_or(|o| bit15(o) != bit15(home)) {
            Some("its own point's h_1346678f isn't the home point's")
        } else if routes::plan(m, g, Dest::Point(home), goal).is_err() {
            Some("no route")
        } else {
            None
        };
        if let Some(why) = why {
            *refused = true;
            if log_on() {
                println!("t={:.2} brain {label}: {goal} refused: {why}; stays at ({:.1}, {:.1})", m.sim_time, m.position.x, m.position.z);
            }
            return Status::Refused;
        }
        m.goals.home = true;
        if log_on() {
            let n = &g.nodes[home as usize];
            println!("t={:.2} brain {label}: {goal}: a route of {} entries to h_{:08x} ({:.1}, {:.1}), {:.1} m along it", m.sim_time,
                     m.router.walker.as_ref().map_or(0, |w| w.entries.len()), n.name, n.at.x, n.at.z, m.router.walker.as_ref().map_or(0.0, |w| w.remaining(g, m.position)));
        }
    }
    if !m.router.walking() {
        m.goals.home = false;
        return Status::Done;
    }
    let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
    if !s.walking {
        m.goals.home = false;
        stand(m);
        return Status::Done;
    }
    if mode <= 1 {
        // (the stick at 0.01: it doesn't move, and the demo gives the walk up)
        m.goals.home = false;
        routes::stop(m, g);
        stand(m);
        return Status::Refused;
    }
    go(m, Some(g), s.target, Move::held(mode), false, dt);
    Status::Running
}

/// Whether `m`'s brain must take GOAL_PATH_TOWARD_HOME (106) now: EVT_PAST_HOME_AREA (84), which
/// the sense step posts each step for a brain out of the squad whose position is outside its home
/// area (FUN_00044480 at 0x444e7-0x4451f: FUN_00023630 false, brain+0x3c4 bits 8 and 11 clear;
/// `refused` is bit 11), draws it at 20.19 when its personality's entry has it (`homeward`), over
/// EVT_ENEMY_SEEN's 18 and the calm goals; once on it runs to its end (`toward_home`). Not when the
/// area's margin is over HOME_DEEP already (FUN_000235d0 takes the whole height span where
/// FUN_00023630 takes half: just over the top of a 20 m span the goal would end as it starts; the
/// demo leaves it off then).
pub fn past_home(m: &Player, leash: &Leash, refused: bool, homeward: bool) -> bool {
    m.goals.toward || (homeward && !refused && !leash.inside(m.position) && leash.margin(m.position) <= HOME_DEEP)
}

/// Whether personality `personality` answers EVT_PAST_HOME_AREA with GOAL_PATH_TOWARD_HOME: its
/// entry (`default`'s, which the Red Hand, the Shrikes and the mutants inherit, and h_0bb586cf's)
/// lists it; one with no entry lets the event go by.
pub fn homeward(game: &Game, personality: u32) -> bool {
    game.personality_entry(personality, EVT_PAST_HOME_AREA).is_some_and(|e| e.goals.iter().any(|g| g.0 == GOAL_PATH_TOWARD_HOME))
}

/// GOAL_PATH_TOWARD_HOME for `m` (`past_home` says when): RETURN_HOME's start (0x345d0: the route
/// to the home point `point`, refused by bit 11 or bit 15 or no route) and its own update
/// (FUN_000347b0): done once more than HOME_DEEP inside the home area (FUN_000235d0, `margin`), else
/// the route walked at 2 m at a run (FUN_0004d970 mode 3 with both its last arguments), done at its
/// end. It doesn't fire (it clears the view's override, brain+0x488, and calls no attack check): a
/// mutant moved or spawned far from its home walks home past the player (todo/132's F1 take, its
/// Uglys going PATH_TOWARD_HOME a few metres out; a teleported Ugly 33 m from home never fought).
pub fn toward_home(m: &mut Player, g: &mut Graph, point: u32, leash: &Leash, refused: &mut bool, label: &str, dt: f32) -> Status {
    if leash.margin(m.position) > HOME_DEEP {
        if m.goals.home {
            m.goals.home = false;
            routes::stop(m, g);
        }
        m.goals.toward = false;
        return Status::Done;
    }
    if !m.goals.toward && log_on() {
        println!("t={:.2} brain {label}: outside its home area ({:.1} m in): GOAL_PATH_TOWARD_HOME (EVT_PAST_HOME_AREA, 20.19)", m.sim_time, leash.margin(m.position));
    }
    m.goals.toward = true;
    let status = home(m, g, point, HOME_RUN, refused, label, "GOAL_PATH_TOWARD_HOME", dt);
    if status != Status::Running {
        m.goals.toward = false;
    }
    status
}

/// GOAL_PATROL's start (FUN_0002af70) for `m` at `here` (its position) over `patrols` (the level's
/// patrol points, world+0x1d0) and the graph: the patrol point nearest it (3D, FUN_000394b0), the
/// first head (`<patrol-first-point>`) of that point's iD, and the chain from the head along the
/// forward links until there are none or they come back to the head, its index at the nearest
/// point's place (the head's when that isn't on it); under two points it refuses. Then the first
/// leg: the valid point FUN_0004c2e0 finds visible within 20 m of the chain's current point
/// (`Graph::visible_near`), and a route to it (FUN_000416a0 into brain+0x930, started with
/// FUN_00025730(route, 1, 0)); with none, or no route, the start refuses (0x2b348, 0x2b425). The
/// chain (brain+0x958) is a walk of its patrol points (`Walker::chain`: turned round at an open end,
/// a loop's last point on to its start, FUN_00026940). Whether it started.
pub fn patrol_start(m: &mut Player, g: &mut Graph, patrols: &[PatrolPoint], label: &str) -> bool {
    let here = m.position;
    let log = log_on();
    let now = m.sim_time;
    let refuse = |why: String| {
        if log {
            println!("t={now:.2} brain {label}: GOAL_PATROL refused: {why}");
        }
        false
    };
    let Some(nearest) = patrols.iter().min_by(|a, b| a.at.distance(here).total_cmp(&b.at.distance(here))) else { return refuse("no patrol points".into()) };
    let Some(head) = patrols.iter().find(|p| p.head && p.group == nearest.group) else { return refuse(format!("no head of iD {}", nearest.group)) };
    let mut chain = vec![head];
    let mut next = head.forward;
    while let Some(p) = patrols.iter().find(|p| p.name == next && next != 0 && p.name != head.name) {
        if chain.len() > patrols.len() {
            break;
        }
        chain.push(p);
        next = p.forward;
    }
    if chain.len() < 2 {
        return refuse(format!("a chain of {} point", chain.len()));
    }
    let index = chain.iter().position(|p| p.name == nearest.name).unwrap_or(0);
    let at = chain[index].at;
    // (the first leg, FUN_0004c2e0 at the chain's current point)
    let Some(leg) = g.visible_near(at, &ray) else { return refuse(format!("no valid point in sight within 20 m of its patrol point ({:.1}, {:.1})", at.x, at.z)) };
    if routes::plan(m, g, Dest::Point(leg), "GOAL_PATROL's first leg").is_err() {
        let n = &g.nodes[leg as usize];
        return refuse(format!("no route to h_{:08x} ({:.1}, {:.1}), the point by its patrol point", n.name, n.at.x, n.at.z));
    }
    let last = chain[chain.len() - 1];
    let end = if last.forward != 0 && last.backward != 0 && head.forward != 0 && head.backward != 0 { ChainEnd::Loop } else { ChainEnd::TurnRound };
    let entries: Vec<Entry> = chain.iter().map(|p| Entry { at: p.at, point: g.find(p.name) }).collect();
    m.goals.chain = Some(Walker { entries, index: index as i32, best: f32::MAX, chain: Some(end), ..Default::default() });
    m.goals.chain_last = None;
    if log {
        let n = &g.nodes[leg as usize];
        println!("t={now:.2} brain {label}: patrols iD {} ({} points, from point {index}, ({:.1}, {:.1}), nearest of {} at {:.1} m; {end:?} at its ends); its first leg a \
                  route of {} entries to h_{:08x} ({:.1}, {:.1}), {:.1} m from the patrol point", head.group, chain.len(), at.x, at.z, patrols.len(),
                 nearest.at.distance(here), m.router.walker.as_ref().map_or(0, |w| w.entries.len()), n.name, n.at.x, n.at.z, n.at.distance(at));
    }
    true
}

/// GOAL_PATROL's update (FUN_0002b490): its first leg's route (brain+0x930) walked while it has
/// entries, then the chain (brain+0x958), each at 2 m (FUN_00026d80: a patrol point's own
/// h_e6564e8a above 0 instead, the four by the tutorial's gate 1 m); steered and moved at a walk
/// (`go`: FUN_0004d970 mode 2 with both its last arguments). A point's trigger-object would be sent
/// an event (FUN_00026940): none in the data the demo plays (logged, `patrols` the level's patrol
/// points). Whether it walks (held to a stand by the pace level or not).
pub fn patrol(m: &mut Player, g: &mut Graph, patrols: &[PatrolPoint], label: &str, dt: f32) -> bool {
    let mut target = None;
    if m.router.walking() {
        let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        if s.walking {
            target = Some(s.target);
        }
    }
    if target.is_none() {
        let me = m.position;
        let last = m.goals.chain_last.replace(me).unwrap_or(me);
        let Some(w) = m.goals.chain.as_mut() else { return false };
        let s = w.step(g, me, last, routes::in_prism(), nav::ARRIVE, m.sim_time, &ray);
        if log_on() {
            if let Some((Some(p), _)) = s.reached {
                let n = &g.nodes[p as usize];
                let trigger = patrols.iter().find(|q| q.name == n.name).map_or(0, |q| q.trigger);
                println!("t={:.2} brain {label}: reaches patrol point h_{:08x} ({:.1}, {:.1}) within {:.1} m{}{}", m.sim_time, n.name, n.at.x, n.at.z, s.radius,
                         match s.turned {
                             Some(ChainEnd::TurnRound) => ": the chain's end, turned round",
                             Some(ChainEnd::Loop) => ": the loop's end, on from its start",
                             None => "",
                         }, if trigger != 0 { format!("; its trigger-object h_{trigger:08x} not sent (#227)") } else { String::new() });
            }
        }
        if !s.walking {
            m.goals.chain = None;
            return false;
        }
        target = Some(s.target);
    }
    let Some(t) = target else { return false };
    go(m, Some(g), t, Move::held(2), false, dt);
    true
}

/// FUN_00023e40, the attack goals' stand-off for `m` (EAX the character: char+0x1b4 its sensor,
/// char+0x2e8 its inventory, as FUN_0001a7e0 reads them): its type's h_150b4e02 (the sensor's
/// getter at vtable +0xcc), held to the gun in hand's reach (FUN_00232520, play_reticle.rs `reach`;
/// x0.8 with its Damage falloff mode 2); without a gun the setting alone.
pub fn standoff(m: &Player, game: &Game) -> f32 {
    let setting = game.character_type(m.kind).map_or(0.0, |t| t.ai.standoff);
    held_reach(m, STANDOFF_SQUARED).map_or(setting, |r| setting.min(r))
}

/// FUN_00023da0, the near bound for `m` (EAX the character, as FUN_00023e40): its type's
/// h_e244891c (the sensor's getter at vtable +0xd4), held to the gun in hand's reach (x0.4 with its
/// Damage falloff mode 2).
pub fn near_bound(m: &Player, game: &Game) -> f32 {
    let setting = game.character_type(m.kind).map_or(0.0, |t| t.ai.near_bound);
    held_reach(m, NEAR_SQUARED).map_or(setting, |r| setting.min(r))
}

/// The gun in `m`'s hand's reach (FUN_00232520), x `squared` when its Damage falloff is mode 2;
/// None without a gun.
fn held_reach(m: &Player, squared: f32) -> Option<f32> {
    let def = &m.loaded.as_ref()?.weapons.get(m.weapon)?.def;
    let r = reticle::reach(m, def);
    Some(if def.shots.falloff == FALLOFF_SQUARED { r * squared } else { r })
}

/// FUN_0002e9c0's stop: how far short of its target the approach stops, (`near` + 3 x
/// `standoff`) / 4.
pub fn stop_short(standoff: f32, near: f32) -> f32 {
    (near + STOP_STANDOFF * standoff) * STOP_SHARE
}

/// FUN_0002e800's budget for a target `d` m away (3D) and `dy` m above or below: the radius the
/// search is held within (DAT_004021a8) and the route's length must be under.
pub fn budget(d: f32, dy: f32) -> f32 {
    let r = if dy.abs() > BUDGET_HIGH { d * BUDGET_HIGH_FACTOR } else { d };
    r * BUDGET.iter().find(|(under, _)| d < *under).map_or(BUDGET_FAR, |b| b.1)
}

/// What an attack goal's draw comes to in the demo (EVT_ENEMY_SEEN's goal, `draw_attack`): its
/// approach with the move held to the pace level and slowed near its stop (GOAL_ATTACK), or not
/// (ATTACK_VARY, and DEBUG1's ATTACK_VARY half: its cover half is play_cover.rs's); None for a goal
/// that stands (ATTACK_GUARD, ATTACK_GUARD_CROUCH; the goals of #26), or that `fight` hands over
/// before it asks (the Molotov Mutant's GOAL_ATTACK_MOLOTOV, play_special_goals.rs, #374).
pub fn approaches(goal: i64) -> Option<bool> {
    match goal {
        GOAL_ATTACK => Some(true),
        GOAL_ATTACK_VARY | GOAL_DEBUG1 => Some(false),
        _ => None,
    }
}

/// The attack goal personality `personality` draws for a fight (its EVT_ENEMY_SEEN entry,
/// FUN_00054c40 with `u` the draw): a goal whose start `refuses` (ATTACK_COVER's with no cover point
/// to be had, DEBUG1's without a target: play_cover.rs, #384) is struck out and the draw made again
/// (FUN_00054bc0; the demo draws again with the same `u`, the game with a fresh number), so
/// h_eed3a76a's ATTACK_COVER 1 : ATTACK_VARY 0 : ATTACK_GUARD_CROUCH 0 comes to ATTACK_VARY when
/// its pick finds nothing; None without an entry, or with every goal refused.
pub fn draw_attack(game: &Game, personality: u32, u: f32, mut refuses: impl FnMut(i64) -> bool) -> Option<i64> {
    let e = game.personality_entry(personality, EVT_ENEMY_SEEN)?;
    let mut out = vec![];
    while let Some(g) = e.draw(u, &out) {
        if !refuses(g) {
            return Some(g);
        }
        out.push(g);
    }
    None
}

/// The target as the attack goals, REPOSITION and PURSUE look at it: who, where it is now (its
/// position: the goals read the target object's, vtable +0x40, not where it was last seen), its own
/// world point (char+0x24c: a character's place routes there, FUN_0011dfa0) and how long `m`'s
/// muzzle line to it has been blocked (its contact's +0x38, for the log). (FUN_0002e330's clocks and
/// the target's own state they read are the target pick's since #547: play_brain.rs `pick`.)
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub who: Who,
    pub at: Vec3,
    pub point: Option<u32>,
    /// its node position, the hips (its vtable +0x40): FUN_0004cbc0's line ends there (play_vary.rs)
    pub hips: Vec3,
    /// the muzzle-blocked clock of its contact entry (`Sensor::blocked`, FUN_00054950's +0x38)
    pub blocked: f32,
    /// a human controls the target (FUN_00112800): the grenade goal's EVT_TGT_ENTRENCHED looks at the
    /// own world point of such a target (play_throw.rs `Sense`)
    pub human: bool,
}

impl Foe {
    /// `who`, `m`'s contact, from the frame's characters `everyone` (play.rs: each at the frame's
    /// start); None when it isn't one of them or isn't a contact.
    pub fn of(m: &Player, who: Who, everyone: &[follow::Lead]) -> Option<Foe> {
        let l = everyone.iter().find(|l| l.who == who)?;
        Some(Foe { who, at: l.at, point: l.point, hips: l.hips, blocked: m.sensor.blocked(who)?, human: l.human })
    }
}

/// What a frame of the fight comes to for the caller (`fight`; play_brain.rs `think`, `npc_fight`).
#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// it walks holding fire (the approach, the pursuit): the gun raised, the aim the way it goes
    Walks,
    /// it walks firing at its target as the `WalkFire` says (ATTACK_VARY's moves, play_vary.rs)
    WalksFiring(vary::WalkFire),
    /// it stands and fires at what it sees, facing its target (GOAL_ATTACK's stand, a goal that
    /// stands)
    Stands,
    /// it stands as the frame says (ATTACK_VARY's stand, crouch and dodges, play_vary.rs: its look,
    /// whether it fires, its crouch, a dodge to start)
    Frame(cover::Frame),
    /// the attack goal failed (#385), or REPOSITION or PURSUE is over: its end, and the heap's front
    /// taken (FUN_000377b0's pop: the goal's own event popped, FUN_000230d0 at 0x379ae, the target pick
    /// run again when that event was EVT_ENEMY_SEEN and the queue taken at once, 0x37e3d-0x37e73; the
    /// demo's take comes the next frame): the personality's EVT_ENEMY_SEEN entry drawn again while one is
    /// queued, else the base goal (#547, play_brain.rs `think`). ATTACK_VARY at its home area's edge
    /// with the target outward, REPOSITION at its point, PURSUE done or its start refused again; the
    /// target beyond the held gun's reach and not approachable, EVT_DEBUG1 (93) posted (#453); it
    /// stands this frame
    Failed,
}

/// One frame of `m`'s fight, the attack goal `goal` against `foe` (its target), over the level's
/// points `g` (None: the test map's floor, where the approach walks straight at the target, the
/// demo's; so do it and the pursuit where a made map's have no way to it, #720, `routes::toward`):
/// GOAL_REPOSITION_LOS_TO_TGT or GOAL_PURSUE while one runs (the goal the target pick's
/// EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE drew, `draw_lost`: `foe` is its contact then, and `goal` is
/// none), else the attack goal's approach (see the module notes), and past the approach ATTACK_VARY's
/// behaviours (play_vary.rs, `vx` what they read of the character). `standoff` and `near` are
/// FUN_00023e40's and FUN_00023da0's; `leash` the home area's. What it comes to (`Act`): the approach
/// and the pursuit walk holding fire, ATTACK_VARY's moves walk firing, the rest stands. (The lost
/// target's events are the target pick's since #547, play_brain.rs `pick`: FUN_0002e330 runs from
/// FUN_0004a780.)
#[allow(clippy::too_many_arguments)]
pub fn fight(m: &mut Player, g: Option<&mut Graph>, goal: i64, foe: Foe, leash: &Leash, standoff: f32, near: f32, label: &str, vx: &vary::Ctx, dt: f32)
             -> Act {
    let mut g = g;
    // GOAL_ATTACK_MOLOTOV (#374, play_special_goals.rs): its own route walk and toggle, not the attack goals'
    // approach (no stand-off, no fire, no pursuit: FUN_000370b0 is not FUN_0002e9c0)
    // (its run walks firing nothing, or stands busy after the toggle; a refused start stands and fires)
    if goal == special_goals::GOAL_ATTACK_MOLOTOV && special_goals::has_molotov_skill(m) {
        return if special_goals::molotov(m, g, foe, leash, label, dt) { Act::Walks } else { Act::Stands };
    }
    let gs = &mut m.goals;
    gs.unreachable = (gs.unreachable - dt).max(0.0);
    let d = foe.at.distance(m.position);
    m.goals.foe = Some((foe.who, d));
    let log = log_on();
    if m.goals.pursuit == Pursuit::Reposition {
        return reposition_walk(m, g, &foe, label, dt);
    }
    if m.goals.pursuit == Pursuit::On {
        // (done once a contact entry's ray and muzzle line have both been clear PURSUE_SEEN s, 0x2c886-0x2c8c3: the
        // pick's post ends it first for a contact that was ever seen, as both bits set make it take that one back
        // (#547, play_brain.rs `pick`); this end is one never seen, told of. Either way the heap's front is taken:
        // EVT_ENEMY_SEEN's attack goal while one is queued, else the base goal)
        if m.sensor.clear_for(PURSUE_SEEN) {
            if log {
                println!("t={:.2} brain {label}: GOAL_PURSUE done: a contact's ray and muzzle line clear {PURSUE_SEEN} s (FUN_0002c730)", m.sim_time);
            }
            // (done: its event popped with it, FUN_000230d0)
            m.goals.end_chase();
            if let Some(g) = g.as_deref_mut() {
                routes::stop(m, g);
            }
            return Act::Failed;
        }
        let way = routes::toward(m, g, foe.at, foe.point);
        return if pursue_walk(m, way, &foe, leash, label, dt) { Act::Walks } else { Act::Failed };
    }
    let Some(clamp) = approaches(goal) else {
        m.router.stop = None;
        // (the standing goals' start posts the call for help first of all, ATTACK_GUARD and GUARD_CROUCH at 0x31943: once
        // each time the goal starts, the approaching goals' being `Approach::Start` below; play_alarm.rs)
        if matches!(goal, GOAL_ATTACK_GUARD | GOAL_ATTACK_GUARD_CROUCH) {
            // (a squad brain, brain+0x3c4 bit 8 (a type with h_e78efbb2, `vary::Ctx::squad`), tests neither: 0x319b3, 0x31c05)
            let beyond = vary::guard_posts(vx.hides, vx.squad, vx.apart, vx.reach);
            if !m.goals.called {
                m.goals.called = true;
                alarm::call(m, foe.who, "GOAL_ATTACK_GUARD's start", label);
                // (0x319bb-0x319cc: not a squad brain and the target beyond the held gun's reach: EVT_DEBUG1 (93, `default`'s
                // CANT_ATTACK, answered with GOAL_HIDE: play_hide.rs, #453); the start goes on)
                if beyond {
                    hide::post(m, foe.who, foe.hips, "ATTACK_GUARD's start (0x319cc)", label);
                }
            }
            // (its update, 0x31bff-0x31c3c: with a target, not a squad brain and the target beyond the gun's reach, it posts 93
            // again and fails: the attack goal is drawn again)
            if beyond {
                hide::post(m, foe.who, foe.hips, "ATTACK_GUARD's update (0x31c17)", label);
                return Act::Failed;
            }
        }
        return Act::Stands;
    };
    let stop = stop_short(standoff, near);
    // (ATTACK_VARY at its home area's edge with the target outward, FUN_00024080 with 1.0: its start
    // refuses there (0x2cac2) and its update fails before its states (0x2d866), so the attack goal is
    // drawn again: the personality's next goal, `default`'s and h_eed3a76a's ATTACK_GUARD_CROUCH, when
    // no cover is taken (play_brain.rs, play_cover.rs `debug1_start`); #385. GOAL_ATTACK, `clamp`, has no
    // such test)
    if !clamp && leash.at_edge(m.position, foe.at) {
        if log {
            println!("t={:.2} brain {label}: at its home area's edge ({:.1} m in), its target outward: ATTACK_VARY fails (FUN_00024080): its attack goal drawn again",
                     m.sim_time, leash.margin(m.position));
        }
        if let Some(g) = g.as_deref_mut() {
            routes::stop(m, g);
        }
        m.router.stop = None;
        return Act::Failed;
    }
    if m.goals.approach == Approach::Start {
        // (the goal's start's first act: the call for help, EVT_ALARM_CLOSE_RANGE at 15 m, with a target that has a
        // contact entry: GOAL_ATTACK 0x2e538 before anything; ATTACK_VARY 0x2caf8 once it hasn't refused at its
        // home area's edge, 0x2cac2, which returned above: play_alarm.rs)
        alarm::call(m, foe.who, if clamp { "GOAL_ATTACK's start" } else { "GOAL_ATTACK_VARY's start" }, label);
        // (the goal's start: approach 1 when FUN_00023ee0 lets it and the budgeted route is found;
        // a route over the budget, or none, marks the target unreachable at once, its contact's
        // +0x80 bit 6 with +0x84 2 s: FUN_0002e490 at 0x2e70e, FUN_0002c9d0 at 0x2cc9f; so no
        // search again meanwhile. ATTACK_VARY's start also drops the behaviours it held, holder+0x4ac
        // / +0x4b0: play_vary.rs)
        if !clamp {
            m.goals.vary.start();
        }
        let open = m.goals.unreachable <= 0.0;
        let way = routes::toward(m, g.as_deref_mut(), foe.at, foe.point);
        m.goals.approach = if open && approach_route(m, way, &foe, label) {
            Approach::On
        } else {
            if open {
                m.goals.unreachable = UNREACHABLE;
            }
            Approach::Standing
        };
        // (0x2e72f-0x2e755, 0x2ccc0-0x2ccf2: after the route attempt, the target beyond the held gun's reach and not
        // approachable (FUN_00023ee0: the mark just set, or the one still running): EVT_DEBUG1 (93) is posted, `default`'s
        // CANT_ATTACK, answered with GOAL_HIDE (play_hide.rs, #453); the start goes on)
        if vx.hides && m.goals.approach == Approach::Standing && m.goals.unreachable > 0.0 && vx.apart > vx.reach {
            hide::post(m, foe.who, foe.hips, if clamp { "GOAL_ATTACK's start (0x2e755)" } else { "ATTACK_VARY's start (0x2ccf2)" }, label);
        }
    }
    if m.goals.approach == Approach::On {
        if d >= stop {
            // (#720: straight at it, as without points, where a made map's have no way to it)
            let mut g = routes::toward(m, g.as_deref_mut(), foe.at, foe.point);
            let mode = if standoff < d { DASH } else { RUN };
            m.goals.replan -= dt;
            let walking = g.is_none() || m.router.walking();
            if (m.goals.replan <= 0.0 || !walking) && !approach_route(m, g.as_deref_mut(), &foe, label) {
                m.goals.unreachable = UNREACHABLE;
            }
            let walking = g.is_none() || m.router.walking();
            if walking {
                // brain+0x1b4: the stop point the pace goes by (FUN_0004d840)
                let to = foe.at - m.position;
                m.router.stop = Some(foe.at - to.normalize_or_zero() * stop);
                let target = match g.as_deref_mut() {
                    Some(g) => {
                        let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
                        if !s.walking {
                            // (its end: the goal done, +0x88 bit 1; its start again next frame)
                            m.goals.approach = Approach::Start;
                            m.router.stop = None;
                        }
                        s.target
                    }
                    None => foe.at,
                };
                let mv = Move { mode, clamp, near: clamp };
                go(m, g.as_deref(), target, mv, true, dt);
                return Act::Walks;
            }
            // (no route: the update fails, 0x2f084 / 0x2f0a4, and the goal's start again finds the
            // target unreachable: it stands)
            if log {
                println!("t={:.2} brain {label}: the approach has no route: stands, the target unreachable {UNREACHABLE} s", m.sim_time);
            }
            m.goals.approach = Approach::Standing;
        } else {
            if log {
                println!("t={:.2} brain {label}: the approach stops {d:.1} m from its target (under {stop:.2} m): stands and fires", m.sim_time);
            }
            if let Some(g) = g.as_deref_mut() {
                routes::stop(m, g);
            }
            m.goals.approach = Approach::Standing;
        }
    }
    m.router.stop = None;
    if clamp {
        // GOAL_ATTACK's update at its top (0x2eafb-0x2edc0), in every state but the approach (1) and an event point's route
        // (3): the target beyond the held gun's reach and not approachable posts EVT_DEBUG1 (93) and fails; the goal is
        // drawn again (play_hide.rs, #453). Approachable, the approach starts again (below)
        if vx.hides && m.goals.unreachable > 0.0 && vx.apart > vx.reach {
            hide::post(m, foe.who, foe.hips, "GOAL_ATTACK's update (0x2edc0)", label);
            return Act::Failed;
        }
        // GOAL_ATTACK's approach 2: on again once the target is beyond the stand-off and reachable
        // (0x2ef63; also when it's beyond the held gun's reach, FUN_00023d00, which the stand-off
        // covers: it's at most that reach)
        if m.goals.unreachable <= 0.0 && standoff < d {
            if log {
                println!("t={:.2} brain {label}: its target {d:.1} m off, beyond its stand-off {standoff:.1} m: approaches", m.sim_time);
            }
            m.goals.approach = Approach::On;
        }
        return Act::Stands;
    }
    // ATTACK_VARY's state 2 and the behaviours it draws (play_vary.rs), the approach again from
    // there (state 2 with nothing due and the target beyond the stand-off, 0x2ddfa-0x2de2d, or any
    // state with it beyond the gun's reach, 0x2d807-0x2d81b)
    match vary::update(m, g.as_deref_mut(), goal, &foe, vx, standoff, m.goals.unreachable > 0.0, dt) {
        vary::Out::Approach => {
            if log {
                println!("t={:.2} brain {label}: its target {d:.1} m off (its stand-off {standoff:.1} m): approaches again", m.sim_time);
            }
            m.goals.approach = Approach::On;
            Act::Stands
        }
        vary::Out::Walk(w) => Act::WalksFiring(w),
        vary::Out::Stand(f) => Act::Frame(f),
        // (beyond the held gun's reach and not approachable: 93 posted by the update, 0x2d94f, and the goal failed)
        vary::Out::Failed => {
            if let Some(g) = g.as_deref_mut() {
                routes::stop(m, g);
            }
            Act::Failed
        }
    }
}

/// GOAL_REPOSITION_LOS_TO_TGT's start (0x2a1e0) for `m` against `foe` (the goal's target, alive with a
/// contact entry): FUN_0002a110 on the own point (char+0x24c), the first of its links (its list at
/// +0x30, in order) whose point is valid (+0x28 bit 2), farther than REPOSITION_FAR from the
/// character's node position (its vtable +0x40: the hips) and with a clear line to the target from it
/// (FUN_0004cbc0, `vary::clear_from`); found, the route reset (FUN_0004e8f0) and a one-entry route to
/// it walked (FUN_00058b60, FUN_00038320, FUN_00025730(route, 1, 0)), 1; none, 0 (0x2a322: the draw
/// comes to GOAL_PURSUE). Whether it started. **Nothing here tests the muzzle line**: the pick has no
/// memory of earlier picks and only the sight ray (FUN_0004cbc0, characters left out) is asked, so a
/// point whose muzzle line is still blocked is taken, and an attack goal whose approach then walks the
/// character back to its stop (26.25 m, FUN_0002d710's state 1) loops (#452: e34's Heavies on their
/// ledge, `viewer/docs/brain/vary.md` "REPOSITION can loop"). The game's pick does the same, so the point
/// isn't made smarter here; the attack goal is drawn again only once the target pick takes the contact
/// back (a clear ray and muzzle line: FUN_0004ab70, FUN_0004a860's EVT_ENEMY_SEEN, #547), so a point whose
/// line never clears holds the character there with no target (`reposition_walk`). The look the walk
/// keeps is taken here (`Goals::look`: the way to the target across, as the attack goal last set it).
fn reposition_start(m: &mut Player, g: &mut Graph, foe: &Foe, label: &str) -> bool {
    let Some(own) = m.router.own.point.filter(|&p| (p as usize) < g.nodes.len()) else { return false };
    let hips = missile::root_point(m);
    let point = g.nodes[own as usize].links.iter().copied().find(|&k| {
        let n = &g.nodes[k as usize];
        // (#944: never a teleporter pad's entry, on an arena: a step onto its plate is a warp across the map)
        n.state & nav::VALID != 0 && !g.pad_node(k) && n.at.distance_squared(hips) > REPOSITION_FAR * REPOSITION_FAR && vary::clear_from(m, Some(&*g), n.at, foe)
    });
    let log = log_on();
    let Some(p) = point else {
        if log {
            println!("t={:.2} brain {label}: GOAL_REPOSITION_LOS_TO_TGT refused: no link of its point {} over {REPOSITION_FAR} m off with a clear line to its target (FUN_0002a110)",
                     m.sim_time, routes::label(g, Some(own)));
        }
        return false;
    };
    let at = g.nodes[p as usize].at;
    if log {
        println!("t={:.2} brain {label}: GOAL_REPOSITION_LOS_TO_TGT: to its point's link {}, {:.1} m off, a clear line to its target (FUN_0002a1e0)",
                 m.sim_time, routes::label(g, Some(p)), at.distance(hips));
    }
    routes::stop(m, g);
    routes::start(m, g, vec![Entry { at, point: Some(p) }], "GOAL_REPOSITION_LOS_TO_TGT");
    m.goals.look = Vec3::new(foe.at.x - m.position.x, 0.0, foe.at.z - m.position.z).normalize_or_zero();
    true
}

/// GOAL_REPOSITION_LOS_TO_TGT's update (FUN_0002a870) for `m`, walking from its contact `foe`'s give-up:
/// the look (brain+0x488) is set toward the brain's target only while it has one (FUN_00049ca0 at
/// 0x2a88e), and the give-up has left it none (a target taken back ends the goal, #547), so the walk
/// keeps the look it had (`Goals::look`); the route walked at REPOSITION_RADIUS (FUN_00026d80), steered
/// and moved at a run facing along that look (`go_facing`: the motion picked against it); no attack
/// check, so no fire. At the route's end it is done (2: the record's +0x88 bit 1, the route reset; its
/// end 0x45f70 resets the route and the look) and its event popped: the heap's front is taken
/// (`Act::Failed`), the attack goal again only when the target pick has posted a fresh EVT_ENEMY_SEEN
/// meanwhile (its post deletes the event, so REPOSITION ends with it as soon as the line clears:
/// play_brain.rs `think`), else the base goal, which holds the character there with no target while
/// the line stays cut (#547). take01 and take02 of todo/385-vary-stand show goal 110 for 0.5-0.6 s and
/// 0.5 m, then ATTACK_COVER, the ledge Ugly's first draw.
fn reposition_walk(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, label: &str, dt: f32) -> Act {
    let look = m.goals.look;
    if let Some(g) = g {
        if m.router.walking() {
            let s = routes::step(m, g, REPOSITION_RADIUS, REPOSITION_RADIUS);
            if s.walking {
                let face = (look.length_squared() > 1e-6).then(|| m.position + look * REPOSITION_LOOK);
                go_facing(m, Some(&*g), s.target, Move::held(REPOSITION_MODE), face, true, dt);
                return Act::WalksFiring(vary::WalkFire { look, angle: 0.0, fire: false });
            }
        }
        routes::stop(m, g);
    }
    if log_on() {
        // (#452: the point was picked for its sight ray alone, FUN_0002a110 tests no muzzle line, so what
        // the pick left is printed: how far the target is, since the attack goal drawn when the pick takes it
        // back starts with the approach whatever the distance (FUN_0002c9d0) and walks the character back to
        // its stop (26.25 m), and the muzzle-blocked clock (+0x38, 0 on a frame the line is clear; where the
        // line grazes a bump it flickers, so this one frame is a sample of it, not its state)
        println!("t={:.2} brain {label}: GOAL_REPOSITION_LOS_TO_TGT done at ({:.1}, {:.1}), {:.1} m from its target, its muzzle-blocked clock {:.1} s: its event \
                  popped, the heap's front taken (the base goal, no EVT_ENEMY_SEEN being queued)",
                 m.sim_time, m.position.x, m.position.z, foe.at.distance(m.position), foe.blocked);
    }
    m.goals.end_chase();
    Act::Failed
}

/// How far ahead along REPOSITION's look (m) the demo's facing point is put for `go_facing`, which
/// turns toward a point: any distance gives the same way; the demo's.
const REPOSITION_LOOK: f32 = 10.0;

/// The goal machine takes the target pick's EVT_TGT_LOST_SIGHT (7) or EVT_SHOT_BLOCKAGE (0x21), `event`,
/// about `foe` (FUN_0002e330's post from the give-up, play_brain.rs `pick`, #547): `default`'s 17.5 and
/// 17.4 are under EVT_ENEMY_SEEN's 18, which the give-up has just deleted, so the event is the heap's
/// front. Its entry's draw (FUN_00054c40, `u` the draw: `default`'s GOAL_REPOSITION_LOS_TO_TGT 1 :
/// GOAL_PURSUE 0), a goal whose start refuses struck out and the draw made again (FUN_00054bc0, with the
/// same `u` as `draw_attack`'s); a goal the demo doesn't run, or every goal refused, or no entry
/// (FUN_0003dbb0 queues it at 1e-7 with no goal), and nothing runs from it: the goal machine takes the
/// front after it, the base goal (play_brain.rs `think`). Whether REPOSITION or PURSUE started.
#[allow(clippy::too_many_arguments)]
pub fn draw_lost(m: &mut Player, g: Option<&mut Graph>, game: &Game, personality: u32, event: i64, foe: &Foe, leash: &Leash, label: &str) -> bool {
    let mut g = g;
    let log = log_on();
    let Some(e) = game.personality_entry(personality, event) else {
        if log {
            println!("t={:.2} brain {label}: event {event} has no entry in personality h_{personality:08x}: nothing drawn (FUN_0003dbb0)", m.sim_time);
        }
        return false;
    };
    let u = m.unit();
    let mut out = vec![];
    while let Some(goal) = e.draw(u, &out) {
        let started = match goal {
            GOAL_REPOSITION_LOS_TO_TGT => g.as_deref_mut().is_some_and(|g| reposition_start(m, g, foe, label)),
            GOAL_PURSUE => {
                let way = routes::toward(m, g.as_deref_mut(), foe.at, foe.point);
                pursue_start(m, way, foe, leash, label)
            }
            _ => false,
        };
        if started {
            m.router.stop = None;
            m.goals.chase_started(goal == GOAL_PURSUE, foe.who, event);
            return true;
        }
        out.push(goal);
    }
    if log {
        println!("t={:.2} brain {label}: event {event}'s draw {:?} all refused (FUN_00054bc0): the event dropped", m.sim_time, e.goals);
    }
    false
}

/// FUN_0002e800 for `m`'s approach to `foe`: a route to its place (its own point) found within the
/// budget's radius (`budget`, DAT_004021a8 for the one search) and shorter than it (FUN_00023460,
/// `Graph::route_length`): started, the re-plan timer at REPLAN; else none (a route found over the
/// budget dropped). On the test map's floor (no points) the demo's straight approach always has
/// its way. Whether it has its route.
fn approach_route(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, label: &str) -> bool {
    m.goals.replan = REPLAN;
    let Some(g) = g else { return true };
    let d = foe.at.distance(m.position);
    let r = budget(d, m.position.y - foe.at.y);
    let log = log_on();
    let to = Dest::Character { at: foe.at, point: foe.point };
    // (#933: none for a deathmatch bot held on the straight way to it from here, `no_way`)
    let plan = match routes::no_way(m, to) {
        true => Err(NoRoute::Unreachable),
        false => routes::plan_within(m, g, to, "GOAL_ATTACK's approach", Some(r)),
    };
    match plan {
        Ok(route) => {
            let len = g.route_length(&route.entries);
            if len < r {
                if log {
                    println!("t={:.2} brain {label}: approaches its target {d:.1} m off: a route of {} entries, {len:.1} m, under its budget {r:.1} m", m.sim_time,
                             route.entries.len());
                }
                return true;
            }
            if log {
                println!("t={:.2} brain {label}: its target {d:.1} m off: the route, {len:.1} m, is over its budget {r:.1} m: the target unreachable {UNREACHABLE} s",
                         m.sim_time);
            }
            routes::stop(m, g);
            false
        }
        Err(e) => {
            if log {
                println!("t={:.2} brain {label}: its target {d:.1} m off: no route within its budget {r:.1} m ({e:?}): the target unreachable {UNREACHABLE} s",
                         m.sim_time);
            }
            false
        }
    }
}

/// FUN_00023ee0 for the brain's target: whether an approach may go to it, its contact's unreachable mark (+0x80 bit 6,
/// FUN_0002e800's) not running (the character's +0x59c is 0 for a level character). `fight`'s own test, for the
/// scripted GOAL_ATTACK's update top (play_ai_triggers.rs, #655).
pub fn approachable(m: &Player) -> bool {
    m.goals.unreachable <= 0.0
}

/// The target marked unreachable for UNREACHABLE s, as a route over the budget marks it (0x2f061), for the tests of the
/// scripted GOAL_ATTACK (play_ai_triggers.rs, #655).
#[cfg(test)]
pub fn mark_unreachable(m: &mut Player) {
    m.goals.unreachable = UNREACHABLE;
}

/// What a frame of a scripted GOAL_ATTACK's approach 1 came to (`scripted_approach`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chase {
    /// it walks its route toward the target, holding fire; `ended` the route's end this frame (the record's +0x88 bit 1,
    /// 0x2f106, the caller's)
    Walks { ended: bool },
    /// within its stop of the target: the route reset and approach 2 (0x2ed8d-0x2ed9a), so it stands, looks and may fire
    There,
    /// no route to the target (none found, or one over the budget: the target marked unreachable): the update fails
    /// (0x2f084 / 0x2f0a4)
    Failed,
}

/// A scripted GOAL_ATTACK's step to approach 1 at its update's top (0x2eb20-0x2eb47, #655): the re-plan timer and flags
/// cleared (+0x34c, +0x354, +0x350's bits), so its first frame plans a route at once (`scripted_approach`); and the
/// unreachable mark's clock (`fight` ticks it for the brain's own goal), which the scripted one ticks over each of its
/// frames.
pub fn chase_begin(m: &mut Player) {
    m.goals.replan = 0.0;
}

/// The unreachable mark's clock for a frame `dt` of a scripted GOAL_ATTACK (the contact's +0x84, which `fight` ticks for
/// the brain's own attack goal; the two never run in the same frame).
pub fn tick_unreachable(m: &mut Player, dt: f32) {
    m.goals.unreachable = (m.goals.unreachable - dt).max(0.0);
}

/// One frame of approach 1 (FUN_0002e9c0's loop, 0x2ebd0-0x2f120) for a GOAL_ATTACK an ai-trigger pushed (#655,
/// play_ai_triggers.rs `walk_update`), sent after the brain's target `foe` by the update's top once that is beyond the
/// held gun's reach: `fight`'s approach for the brain's own goal, over the level's points `g`. Its stop is (`near` + 3 x
/// `standoff`) / 4 short of the target (0x2ebe7-0x2ec21; FUN_00023da0's and FUN_00023e40's); beyond it the walk plans a
/// budgeted route to the target when the 4 s timer has run out or the route is over (0x2f02e-0x2f058, `approach_route`;
/// none, or one over the budget, marks the target unreachable 2 s, 0x2f061), fails with no route (0x2f084 / 0x2f0a4),
/// and walks it at 2 m (FUN_00026d80 at 0x2f0b9) at the dash beyond the stand-off and a run inside it (0x2f012-0x2f022),
/// held to the pace level and slowed near its stop point (brain+0x1b4), holding fire (0x2f0f6: past the attack check).
/// Within the stop the route is reset and the approach is 2. Unlike the brain's own approach, a route's end doesn't
/// start the goal again (the record stays on its stack): it sets the record's +0x88 bit 1 and clears the stop point
/// (0x2f101-0x2f120), and the next frame plans again, as `fight`'s does after its restart.
pub fn scripted_approach(m: &mut Player, g: &mut Graph, foe: &Foe, standoff: f32, near: f32, label: &str, dt: f32) -> Chase {
    let d = foe.at.distance(m.position);
    let stop = stop_short(standoff, near);
    if d <= stop {
        if log_on() {
            println!("t={:.2} brain {label}: the scripted approach stops {d:.1} m from its target (under {stop:.2} m): stands and fires (approach 2)",
                     m.sim_time);
        }
        routes::stop(m, g);
        m.router.stop = None;
        return Chase::There;
    }
    let mode = if standoff < d { DASH } else { RUN };
    m.goals.replan -= dt;
    if (m.goals.replan <= 0.0 || !m.router.walking()) && !approach_route(m, Some(&mut *g), foe, label) {
        m.goals.unreachable = UNREACHABLE;
    }
    if !m.router.walking() {
        if log_on() {
            println!("t={:.2} brain {label}: the scripted approach has no route to its target: the goal fails (0x2f084)", m.sim_time);
        }
        m.router.stop = None;
        return Chase::Failed;
    }
    let to = foe.at - m.position;
    m.router.stop = Some(foe.at - to.normalize_or_zero() * stop);
    let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
    if !s.walking {
        m.router.stop = None;
    }
    go(m, Some(&*g), s.target, Move::held(mode), true, dt);
    Chase::Walks { ended: !s.walking }
}

/// GOAL_PURSUE's start (0x2c630) for `m` after `foe`: refused when the target lies outside the
/// home leash (FUN_00023630, `Leash::inside`) or has no route to its place (FUN_0011dfa0's: its own
/// point; FUN_00041660 into brain+0x930); else started (FUN_00025730(route, 1, 1), the state 2).
/// The pursuer's line e072476b (5%) isn't said (the mutants' and the Red Hand's chatter: #36's).
/// On the test map's floor the demo's straight walk always starts.
pub fn pursue_start(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, leash: &Leash, label: &str) -> bool {
    let log = log_on();
    if !leash.inside(foe.at) {
        if log {
            println!("t={:.2} brain {label}: GOAL_PURSUE refused: its target ({:.1}, {:.1}) is outside its home area", m.sim_time, foe.at.x, foe.at.z);
        }
        return false;
    }
    let Some(g) = g else { return true };
    let to = Dest::Character { at: foe.at, point: foe.point };
    // (#933: refused a deathmatch bot held on the straight way to it from here, `no_way`)
    let ok = !routes::no_way(m, to) && routes::plan(m, g, to, "GOAL_PURSUE").is_ok();
    if log {
        println!("t={:.2} brain {label}: GOAL_PURSUE {}", m.sim_time,
                 if ok { format!("after its target, {:.1} m along the route", m.router.walker.as_ref().map_or(0.0, |w| w.remaining(g, m.position))) } else { "refused: no route".into() });
    }
    ok
}

/// GOAL_PURSUE's update (FUN_0002c730, state 2): the route walked at 2 m; at its end the start again
/// (a fresh route to where the target is now), which refused ends the goal (it fails, 0); moved at
/// the dash (`go`, FUN_0004d970 mode 4 with both its last arguments), the gun raised. True while it
/// walks (held to a stand by the pace level or not); false when the start again refused (`fight`'s
/// `Act::Failed`: its event popped and the heap's front taken, #547).
fn pursue_walk(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, leash: &Leash, label: &str, dt: f32) -> bool {
    let mut g = g;
    let target = match g.as_deref_mut() {
        Some(gr) => {
            let mut s = routes::step(m, gr, nav::ARRIVE, nav::ARRIVE);
            if !s.walking {
                if !pursue_start(m, Some(gr), foe, leash, label) {
                    // (the start again refused: the goal fails, 0x2c855-0x2c86f, and its event is popped)
                    m.goals.end_chase();
                    stand(m);
                    return false;
                }
                s = routes::step(m, gr, nav::ARRIVE, nav::ARRIVE);
            }
            s.target
        }
        None => foe.at,
    };
    go(m, g.as_deref(), target, Move::held(DASH), true, dt);
    true
}

/// FUN_00042620(GUARD_SEEN, GUARD_TIME) from the stuck handling (play_routes.rs `stuck`, after a
/// detour that found nothing): for a brain out of the squad (brain+0x3c4 bit 8 clear: not a
/// follower) whose target's contact was seen now or within GUARD_SEEN s, GOAL_ATTACK_GUARD (14) is
/// pushed with a timeout of GUARD_TIME s by FUN_00024540 in its mode 2 (`push 2` at 0x42663: the
/// goal on top ended and the new record started at once, a refusal popped), and the pushed guard's
/// record gets +0x88 bit 1 (0x42672-0x42697: FUN_00024540 builds it without, so its timeout is
/// counted from the push); the stuck clock brain+0x94c goes to -(GUARD_TIME + 5) (0x42699), which
/// FUN_000426b0 sets back to 0 at its next step with no route walked (the route list empty or the
/// pace level under 2: the demo's walker clock goes with the dropped route). It stands and fires meanwhile (ATTACK_GUARD's
/// update with no route, FUN_00031b40), its attack goal started again after. True when pushed (the
/// caller drops the route with the goal). Not while
/// GOAL_ALERT or GOAL_HIDE runs (#389, #453): the game would push it over them, their end called (mode 2), and start them
/// again after it, whose aftermath (the event consumed or drawn again) isn't traced; the demo re-routes their walks (the
/// caller's `reroute`), so no guard outlives them
/// into the fight after. Over an ai-trigger's walking record too (#655: a scripted record has no +0x88 bit 14 to refuse the
/// push, nor IDLE's class bit 5; todo/234-npc-squads/655-code-answers.md §5.2): play_ai_triggers.rs `run` lets the guard run its
/// time over the record and starts the record again after it.
pub fn stuck_guard(m: &mut Player) -> bool {
    if !m.brain.as_ref().is_some_and(|b| !b.follows()) || alert::running(m) || hide::running(m) {
        return false;
    }
    let Some(target) = brain::target(m) else { return false };
    let Some(unseen) = m.sensor.unseen(target) else { return false };
    if unseen >= GUARD_SEEN {
        return false;
    }
    m.goals.guard = GUARD_TIME;
    m.goals.approach = Approach::Start;
    m.goals.called = false;
    // (the goal it ran ends: FUN_00024540's mode 2 calls its end. A REPOSITION or PURSUE set aside under the attack goal
    // ends for good with its event here, the demo's since #547; it hasn't a target while one runs, so the goal is the
    // attack goal)
    m.goals.end_chase();
    m.router.stop = None;
    if log_on() {
        println!("t={:.2} {}: stuck with its target seen {unseen:.1} s ago: GOAL_ATTACK_GUARD for {GUARD_TIME} s (FUN_00042620)", m.sim_time, unit_name(m));
    }
    // (the pushed ATTACK_GUARD's start posts the call for help, 0x31943, as any attack goal's does: play_alarm.rs)
    let label = m.brain.as_ref().map(|b| b.label().to_string()).unwrap_or_default();
    alarm::call(m, target, "GOAL_ATTACK_GUARD's start (the stuck handling's push)", &label);
    true
}

/// The priority with which a goal of `u`'s brain holds the goal machine over the events under it (the damage events', the grenade
/// throw's, `enemies::step`, play_throw.rs `take`): GOAL_ALERT's (26, its event queued or its goal running: #389) or
/// GOAL_HIDE's (its event's 27 or 15.1 while it runs: #453), the higher. None when neither.
pub fn held(u: &Player) -> Option<f32> {
    match (alert::holds(u), hide::holds(u)) {
        (Some(a), Some(h)) => Some(a.max(h)),
        (a, h) => a.or(h),
    }
}

/// The goal `held` speaks of, for the log: GOAL_HIDE when it holds at least as high as ALERT does, else GOAL_ALERT.
pub fn held_name(u: &Player) -> &'static str {
    if hide::holds(u).is_some_and(|h| alert::holds(u).is_none_or(|a| h >= a)) { "GOAL_HIDE" } else { "GOAL_ALERT" }
}

/// Whether the stuck handling's GOAL_ATTACK_GUARD (`stuck_guard`, FUN_00042620) runs on `m` now: over the brain's own goals, or
/// over an ai-trigger's record, which waits under it and starts again after it (#655, play_ai_triggers.rs `run`).
pub fn stuck_guarding(m: &Player) -> bool {
    m.goals.guard > 0.0
}

/// The stuck handling's ATTACK_GUARD put on `m` with `s` s left, as `stuck_guard` leaves it: for the tests of the modules it
/// runs over (play_ai_triggers.rs).
#[cfg(test)]
pub fn set_stuck_guard(m: &mut Player, s: f32) {
    m.goals.guard = s;
}

/// The time the stuck handling's ATTACK_GUARD on `m` has left (0 with none running), for the same tests.
#[cfg(test)]
pub fn stuck_guard_left(m: &Player) -> f32 {
    m.goals.guard
}

/// GOAL_PURSUE put on `m` as walking, as the target pick's give-up draws it (`draw_lost`): for the tests of the goals it
/// ends (play_bot_close.rs, #914).
#[cfg(test)]
pub fn set_pursuing(m: &mut Player) {
    m.goals.pursuit = Pursuit::On;
}

/// The stuck handling's ATTACK_GUARD taken off the goal stack (FUN_00039f00's pop to the bottom, an ai-trigger's h_e4d873b1 or
/// personality, and FUN_00039980's pop, h_ed64ffe3's, which takes it first: play_ai_triggers.rs `pop_to_bottom`,
/// `pop_unlocked`, `run`, #655): no time left, nothing to start again.
pub fn guard_popped(m: &mut Player) {
    m.goals.guard = 0.0;
}

/// The stuck handling's ATTACK_GUARD covered by an ai-trigger's push (FUN_00203830 puts the list on top of the guard's record,
/// 0x2040ea: play_ai_triggers.rs `cover_guard`, #655): its time left, which waits uncounted under the list (FUN_0003abe0
/// counts the top record's alone); no guard runs meanwhile.
pub fn guard_cover(m: &mut Player) -> f32 {
    std::mem::take(&mut m.goals.guard)
}

/// The stuck handling's ATTACK_GUARD on top of the goal stack again with `left` s of its time (#655): the list a push put over
/// it (`guard_cover`) is all popped, so it is started again (the pop's +0x88 bits 17-19, FUN_000377b0) and its timeout counted
/// on from where the push left it. As at its push (`stuck_guard`) the attack goal under it starts afresh after it; its start's
/// call for help (0x31943) is the caller's, which has the brain (play_ai_triggers.rs `run`).
pub fn guard_resume(m: &mut Player, left: f32) {
    m.goals.guard = left;
    m.goals.approach = Approach::Start;
    m.goals.called = false;
    m.router.stop = None;
}

/// ATTACK_GUARD's time for a frame of `dt` s (`stuck_guard`): true while it stands guard.
pub fn guarding(m: &mut Player, dt: f32) -> bool {
    if m.goals.guard <= 0.0 {
        return false;
    }
    m.goals.guard = (m.goals.guard - dt).max(0.0);
    true
}

/// The stuck handling's ATTACK_GUARD fails (its update posts EVT_DEBUG1 for a target beyond the held gun's reach and returns
/// failed, 0x31c17: play_hide.rs, #453): its time is cut short, so the attack goal that ran under it starts again next frame.
pub fn guard_failed(m: &mut Player) {
    m.goals.guard = 0.0;
}

/// One frame of a test map NPC set to fight (no brain, `npc_ai` its stand and fire): its
/// personality's attack goal (`draw_attack`, drawn once its first contact is known) closing in on
/// the contact it goes after (`Sensor::nearest`, its place now from `everyone`) as the brains'
/// approach does: straight on the test map's floor (no world points: the demo's; the game's
/// characters always have their route), by routes where the map has points. No pursuit, no leash:
/// the NPC has neither a brain nor a home. Over the attack goal, EVT_TGT_TOO_CLOSE's ATTACK_FALLBACK
/// (#383, play_fallback.rs); past the approach, ATTACK_VARY's behaviours (#385, play_vary.rs:
/// `can_fire` says the NPC has a target to fire at this frame, the burst gate's condition). What the
/// caller does with it: `NpcMove`.
///
/// **EVT_TURRET's GOAL_ATTACK_GUARD on a hostile turret (#619)** runs for the NPC as it runs for a level
/// character's brain (play_brain.rs `think`, `calm`; play_turret_contacts.rs): the sense step has made the turret
/// a contact and queued the event already (`update_player`), and the goal answers it by the personality the game's brain
/// would run (`npc_turret_personality`: a squad type's FOLLOW, any other type's FREEWILL; 126 of the 128 types have an entry
/// for it), where the attack goal and the goals over it keep the NPC's FREEWILL (`npc_personality`). In the
/// brains' order: the fall-back (20.17), the dodge (20.15) and the hit reactions (20.2) go over it, it (18.5) goes
/// over the attack goal (18), which waits under it and starts again once the turret is gone; with no contact to
/// fight (no character known, or none it can use) the goals over it run while the NPC holds a turret
/// (`turret_contacts::holds`) and the goal runs on the calm path (`npc_calm`). **A dummy has no goals**: it never
/// fires, at a turret either (#364's rule: the turret pass still makes the contact and posts the event, nothing
/// answers it, and a goal it ran as a fighter ends).
pub fn npc_fight(m: &mut Player, game: &Game, everyone: &[follow::Lead], g: Option<&mut Graph>, can_fire: bool, dt: f32) -> NpcMove {
    let mut g = g;
    // (ATTACK_VARY's timers as a brain's AI update runs them, every frame whatever the goal: the DODGE
    // cooldown and FUN_000126f0's pause tick, play_vary.rs)
    let label = unit_name(m);
    vary::ai_step(m, game, &label, dt);
    // (its personality: the placement's, else its type's; play_enemies.rs `spawned` sets it as the
    // model loads, which may come after its first contact)
    let personality = npc_personality(m, game);
    let fights = m.npc.is_some_and(|n| n.fight);
    if !fights || m.sensor.known() == 0 {
        if m.goals.attack.is_some() {
            m.goals.fight_over();
            m.router.stop = None;
            if let Some(g) = g.as_deref_mut() {
                routes::stop(m, g);
            }
            stand_npc(m);
        }
        if !fights {
            turret_contacts::let_go(m);
            return NpcMove::Stands;
        }
        return npc_calm(m, game, g, personality, &label, dt).unwrap_or(NpcMove::Stands);
    }
    if m.goals.attack.is_none() {
        let u = m.random(1_000_000) as f32 / 1_000_000.0;
        // (an NPC has no brain to hold a cover point: ATTACK_COVER's start refuses; DEBUG1 runs
        // ATTACK_VARY, as with no cover point, play_cover.rs)
        let goal = draw_attack(game, personality, u, |g| g == GOAL_ATTACK_COVER).unwrap_or(0);
        if log_on() {
            println!("t={:.2} brain {label}: its attack goal {goal} (personality h_{personality:08x}'s EVT_ENEMY_SEEN; no cover for an NPC){}", m.sim_time,
                     if goal == special_goals::GOAL_ATTACK_MOLOTOV && special_goals::has_molotov_skill(m) { ": runs at its target (play_special_goals.rs)" }
                     else if approaches(goal).is_some() { ": approaches" } else { ": stands" });
        }
        m.goals.attack = Some(goal);
    }
    let goal = m.goals.attack.unwrap_or(0);
    let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
    let Some(foe) = m.sensor.nearest(eye).and_then(|w| Foe::of(m, w, everyone)) else {
        // (a contact it can't use, gone from the world: nothing to fight, the turret's goals as on the calm path, #619)
        return npc_calm(m, game, g, personality, &label, dt).unwrap_or_else(|| {
            stand_npc(m);
            NpcMove::Stands
        });
    };
    // (EVT_TGT_TOO_CLOSE and ATTACK_FALLBACK: it backs away from a target within its too-close
    // radius, firing, its look on the target; no cover goals to hold the event or to end: no brain)
    match fallback::run(m, g.as_deref_mut(), game, personality, Some(foe), everyone, &label, None, dt) {
        fallback::Out::Walking { look: Some(look) } => {
            let to = look - m.position;
            if let Some(n) = m.npc.as_mut() {
                n.face = (-to.x).atan2(-to.z);
            }
            return NpcMove::Falls;
        }
        // (GOAL_ATTACK_SM_GROUNDSHAKE, #374: the pound's clip holds it where it stands; it fires nothing)
        fallback::Out::Special => {
            stand_npc(m);
            return NpcMove::Walks;
        }
        _ => {}
    }
    let yaw_of = |l: Vec3| (-l.x).atan2(-l.z);
    // (the goals run over its attack goal, play_restart.rs: EVT_SHOT_AT's GOAL_DODGE and the hit
    // reactions; no cover goal to keep the event. Under one the attack goal stands aside, its route
    // reset as it was pushed, and its start runs again when it's over; over a turret's ATTACK_GUARD
    // they run the same, #619)
    match restart::run(m, game, personality, true, brain::pushed_over(m, "its attack goal"), &label) {
        restart::Out::Off => {}
        restart::Out::Runs { pushed, dodge } => {
            if pushed {
                m.router.stop = None;
                if let Some(g) = g.as_deref_mut() {
                    routes::stop(m, g);
                }
            }
            vary::stand_keeping_dodge(m, stand_npc);
            let look = foe.at - m.position;
            if let Some(n) = m.npc.as_mut() {
                n.face = yaw_of(look);
            }
            return NpcMove::Frame(cover::Frame { look: Some(look), fire: false, crouch: false, dodge });
        }
        restart::Out::Popped => m.goals.restart_attack(),
    }
    // GOAL_ATTACK_GUARD on a turret (#619, play_turret_contacts.rs): EVT_TURRET's 18.5, under the fall-back, the dodge and the
    // hit reactions above (20.17, 20.15, 20.2), over the attack goal, which waits under it and starts again after it: the
    // brains' place for it (play_brain.rs `think`)
    if let Some(turret) = npc_turret(m, game, g.as_deref_mut(), &label, dt) {
        return turret;
    }
    let (standoff, near) = (standoff(m, game), near_bound(m, game));
    // (no brain to answer EVT_DEBUG1: its attack goals post and fail nothing, as before #453)
    let vx = vary::Ctx { hides: false, ..vary::ctx(m, game, personality, can_fire, &foe, &label) };
    match fight(m, g, goal, foe, &Leash::default(), standoff, near, &label, &vx, dt) {
        Act::Walks => {
            // (its aim the way it goes while it moves: `npc_ai` turns its "camera" to `Npc::face`)
            if let Some(n) = m.npc.as_mut() {
                n.face = m.yaw;
            }
            NpcMove::Walks
        }
        Act::WalksFiring(w) => {
            if let Some(n) = m.npc.as_mut() {
                n.face = yaw_of(w.look);
            }
            NpcMove::WalksFiring(w)
        }
        Act::Stands => {
            stand_npc(m);
            NpcMove::Stands
        }
        Act::Frame(f) => {
            vary::stand_keeping_dodge(m, stand_npc);
            if let (Some(n), Some(l)) = (m.npc.as_mut(), f.look.filter(|l| l.xz().length_squared() > 1e-6)) {
                n.face = yaw_of(l);
            }
            NpcMove::Frame(f)
        }
        // (its attack goal failed: drawn again next frame, as the fight's first; an NPC has no home
        // area and doesn't pursue, so this doesn't come yet)
        Act::Failed => {
            m.goals.redraw_attack();
            stand_npc(m);
            NpcMove::Stands
        }
    }
}

/// A test map NPC's FREEWILL personality (the one `npc_fight` draws its attack goal and the goals over it from): the
/// placement's, else its type's `personality-freewill` (`TypeAi::personalities[0]`); 0 when it has neither.
/// `play_enemies.rs` `spawned` sets the placement's or the type's as the model loads, which may come after the NPC's first
/// contact. EVT_TURRET's goal is drawn from `npc_turret_personality` instead.
pub fn npc_personality(m: &Player, game: &Game) -> u32 {
    Some(m.enemy.personality).filter(|&p| p != 0).or(game.character_type(m.kind).map(|t| t.ai.personalities[0])).unwrap_or(0)
}

/// The personality EVT_TURRET's GOAL_ATTACK_GUARD is drawn from for the test map NPC `m` (#619, by the game's rule: a fresh
/// brain runs FOLLOW for a squad type, type+0x1a8 bit 0, `CharacterType::player_type`, and FREEWILL for any other,
/// FUN_00016ff0, code-map ai.md), standing or following (play_orders.rs `turret_personality`): a squad type's FOLLOW
/// personality, any other type's FREEWILL one (`npc_personality`). The 47 squad types are exactly the types that name a
/// FOLLOW personality (all h_169b2725, which has the entry): the squad's four, the marines, McTavish, the friendly colonists
/// and the multiplayer types, six of which have FREEWILL personalities (h_066f2bf6, h_115ad7f3, h_145901da) that aren't in
/// personality.xml and so have no entry for it (most of the others name h_1c0afb07 or h_f0330ad7, which do). A squad type
/// that named none would take its FREEWILL one. The attack goal and the goals over it (the dodge, the hit reactions) keep
/// the NPC's FREEWILL, as before #619.
pub fn npc_turret_personality(m: &Player, game: &Game) -> u32 {
    game.character_type(m.kind)
        .filter(|t| t.player_type)
        .map(|t| t.ai.personalities[brain::Mode::Follow.index()])
        .filter(|&p| p != 0)
        .unwrap_or_else(|| npc_personality(m, game))
}

/// GOAL_ATTACK_GUARD on a turret for the test map NPC `m` this frame (#619; the brains' `turret_goal`, play_brain.rs, and
/// play_turret_contacts.rs `think`: the event's goal, its start, update and end), drawn from `npc_turret_personality`,
/// `label` its name for the log: its move when the goal has the frame, None when it doesn't run. The goal's start gives up
/// what ran before as an event's push does (FUN_0003b750, as the brains' do): the calm goals' walk, the attack goal's
/// approach and pursuit (to start again after it, `Goals::fight_paused`), the route. Each frame it stands (FUN_0004d970 mode
/// 1), turned the look's way (`Npc::face`, which the NPC's stand turns it to), the gun up, and fires at the turret's sphere
/// centre when the attack check passes, with no miss (FUN_00024f80 at 0x253e5-0x25447: no aim). A squad type is spared the
/// gun's reach test (its brain+0x3c4 bit 8, `CharacterType::player_type`), as `squad_goal`'s members are.
fn npc_turret(m: &mut Player, game: &Game, g: Option<&mut Graph>, label: &str, dt: f32) -> Option<NpcMove> {
    let squad_type = game.character_type(m.kind).is_some_and(|t| t.player_type);
    let personality = npc_turret_personality(m, game);
    let act = turret_contacts::think(m, personality, game, squad_type, Some(label), dt)?;
    if act.started {
        m.goals.calm_over();
        m.goals.fight_paused();
        m.router.stop = None;
        if let Some(g) = g {
            routes::stop(m, g);
        }
    }
    stand_npc(m);
    if let Some(n) = m.npc.as_mut() {
        n.face = act.yaw;
    }
    Some(NpcMove::Turret { fire: act.fire, aim: true, dodge: None })
}

/// A test map NPC set to fight with nothing to fight (no contact it knows, or none it can use: `npc_fight`) while a turret
/// may be its business (#619; the brains' calm path, play_brain.rs `calm`): while its AI holds a turret
/// (`turret_contacts::holds`: a contact, its event or the goal) the goals pushed over a goal run over it as over the
/// attack goal in a fight (play_restart.rs: a near miss's EVT_SHOT_AT is taken at the next step, a hit reaction stands the
/// goal aside, no attack check and no fire under them; the goal takes up where it stood when they're over), then the goal
/// itself (`npc_turret`). None when neither has the frame: the caller's calm stands.
fn npc_calm(m: &mut Player, game: &Game, g: Option<&mut Graph>, personality: u32, label: &str, dt: f32) -> Option<NpcMove> {
    let mut g = g;
    if turret_contacts::holds(m) {
        if let restart::Out::Runs { pushed, dodge } = restart::run(m, game, personality, true, brain::pushed_over(m, "its calm goal"), label) {
            if pushed {
                m.goals.calm_over();
                m.router.stop = None;
                if let Some(g) = g.as_deref_mut() {
                    routes::stop(m, g);
                }
            }
            vary::stand_keeping_dodge(m, stand_npc);
            // (no attack check under it: no fire; the gun stays up while the goal holds, the look where the goal left it)
            let look = turret_contacts::look(m);
            let face = look.unwrap_or(m.yaw);
            if let Some(n) = m.npc.as_mut() {
                n.face = face;
            }
            return Some(NpcMove::Turret { fire: None, aim: look.is_some(), dodge });
        }
    }
    npc_turret(m, game, g, label, dt)
}

/// What a test map NPC's fight comes to this frame (`npc_fight`): it stands and fires at what it sees,
/// walks without firing (the attack's approach), walks away from a target that came too close
/// firing at it (ATTACK_FALLBACK, play_fallback.rs), walks firing (ATTACK_VARY's moves, play_vary.rs),
/// stands as ATTACK_VARY's frame says (its fire, crouch and dodge) or stands on EVT_TURRET's
/// GOAL_ATTACK_GUARD (#619, `Turret`).
#[derive(Clone, Copy, Debug)]
pub enum NpcMove {
    Stands,
    Walks,
    Falls,
    WalksFiring(vary::WalkFire),
    Frame(cover::Frame),
    /// GOAL_ATTACK_GUARD on a turret, or a goal over it: the NPC stands turned the way `Npc::face` says (set), the gun up when
    /// `aim`, firing at `fire` (the turret's sphere centre, only when the attack check passes: not a character's hips, so not
    /// the glance's target) and starting `dodge`, the motion of a GOAL_DODGE over the goal, unless a hit reaction plays
    Turret { fire: Option<Vec3>, aim: bool, dodge: Option<i64> },
}

/// A test map NPC's goal stands: its walk stops and it faces the way it is (`Npc::face`, which its
/// stand turns it to).
fn stand_npc(m: &mut Player) {
    if m.enemy.drive.is_some() {
        if let Some(n) = m.npc.as_mut() {
            n.face = m.yaw;
        }
    }
    stand(m);
}

/// BF_GOAL_WATCH=<s>: every s seconds of the controlled character's clock, a row for each level
/// character (with a brain, not following) and each test map NPC set to fight: its goal (`Goals`, or
/// EVT_TURRET's GOAL_ATTACK_GUARD on a turret while it has the frame, which isn't one of them: #540,
/// play_turret_contacts.rs `watch_target`), where it is, its own point, its route's entry and length,
/// its target and how far (for the turret goal its turret, from the root node to the turret's
/// origin; for a deathmatch bot's hunt its hunt's, #810), its pace level.
fn watch(player: Res<Player>, squad: Res<Squad>, nav: Res<super::nav::Nav>, mut next: Local<f32>) {
    let Some(every) = std::env::var("BF_GOAL_WATCH").ok().and_then(|v| v.parse::<f32>().ok()).filter(|&v| v > 0.0) else { return };
    let now = player.sim_time;
    if now < *next {
        return;
    }
    *next = (now / every).floor() * every + every;
    for m in squad.0.iter().filter(|m| !m.dead && !m.absent) {
        let brainy = m.brain.as_ref().is_some_and(|b| !b.follows());
        if !(brainy || m.npc.is_some_and(|n| n.fight && m.brain.is_none())) {
            continue;
        }
        let own = m.router.own.point.zip(nav.graph.as_ref()).map_or("-".to_string(), |(p, g)| format!("h_{:08x}", g.nodes[p as usize].name));
        let route = m.router.walker.as_ref().filter(|w| w.walking()).map_or("-".to_string(), |w| format!("{}/{}", w.index, w.entries.len()));
        // (#540: EVT_TURRET's GOAL_ATTACK_GUARD while it has the frame, its target the turret)
        let turret = turret_contacts::watch_target(m);
        let goal = if turret.is_some() { "ATTACK_GUARD (a turret, EVT_TURRET)" } else { m.goals.now() };
        // (#810: a deathmatch bot's hunt shows its target)
        let foe = turret.map_or_else(|| m.goals.hunt.watch().or(m.goals.foe).map_or("-".to_string(), |(w, d)| format!("{w:?} {d:.1} m")),
                                     |(name, d)| format!("turret h_{name:08x} {d:.1} m"));
        let motion = m.enemy.motion.map_or("-", |p| enemies::mt_name(p.mt));
        // (the drive's motion, the walk or run a goal's move asks: play_enemies.rs `Drive`)
        let drive = m.enemy.drive.map_or("-", |d| enemies::mt_name(d.mt));
        println!("watch t={now:.2} {}: {} at ({:.2}, {:.2}, {:.2}) facing {:.0} own {own} route {route} target {foe} pace {} asked {} speed {:.2} motion {motion} drive {drive} alert {}", unit_name(m), goal, m.position.x, m.position.y, m.position.z, m.yaw.to_degrees(), m.router.cap, m.router.asked,
                 m.enemy.velocity.length(), m.sensor.alert_state());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_0002e800's budget by the distance (and x1.2 over a 10 m height difference).
    #[test]
    fn the_approach_budget() {
        assert_eq!(budget(8.0, 0.0), 20.0, "x2.5 under 10 m");
        assert_eq!(budget(10.0, 0.0), 20.0, "x2 from 10 m");
        assert_eq!(budget(30.0, 0.0), 52.5, "x1.75 from 25 m");
        assert_eq!(budget(50.0, 0.0), 75.0, "x1.5 from 50 m");
        assert!((budget(30.0, -12.0) - 63.0).abs() < 1e-4, "x1.2 more 12 m below");
        assert_eq!(budget(30.0, 10.0), 52.5, "not at 10 m exactly");
    }

    /// #389's review: the attack goal erased under GOAL_ALERT takes its own state with it (the stuck
    /// handling's ATTACK_GUARD) and holds the fight, whose end `fight_over` still clears (`fight_ended`
    /// runs it while `fight_held` is set and no attack goal is drawn). A PURSUE erased with it leaves its
    /// event queued, to be drawn again after ALERT (#547's review), until the fight's end.
    #[test]
    fn an_attack_erased_under_alert_holds_the_fight() {
        let mut g = Goals { guard: 2.5, ..Goals::default() };
        g.chase_started(true, Who::Squad(0), EVT_TGT_LOST_SIGHT);
        assert_eq!((g.chasing(), g.chase_event()), (Some(Who::Squad(0)), Some(EVT_TGT_LOST_SIGHT)));
        g.attack_erased();
        assert!(g.fight_held && g.attack.is_none(), "the fight held, no attack goal");
        assert_eq!(g.guard, 0.0, "no ATTACK_GUARD outlives it");
        assert!(!g.pursuing() && g.chasing().is_none(), "the pursuit erased");
        assert_eq!((g.aside(), g.chase_event()), (Some((Who::Squad(0), EVT_TGT_LOST_SIGHT)), Some(EVT_TGT_LOST_SIGHT)), "its event still queued");
        g.fight_over();
        assert!(!g.fight_held && g.chase_event().is_none(), "the fight's end lets both go");
    }

    /// #547's review: REPOSITION or PURSUE is set aside, its event kept, by whatever takes the character over (a goal pushed
    /// over it and popped, `restart_attack`; a walk home, a turret's ATTACK_GUARD, the fallback, `fight_paused`; the throw or a
    /// script, `took_over`; a fresh draw of the attack goal, `redraw_attack`), and ends with its event (`end_chase`).
    #[test]
    fn a_pursuit_taken_over_keeps_its_event() {
        let who = Who::Squad(1);
        let takers: [fn(&mut Goals); 4] = [Goals::restart_attack, Goals::fight_paused, Goals::took_over, Goals::redraw_attack];
        for (k, take) in takers.into_iter().enumerate() {
            let mut g = Goals::default();
            g.chase_started(k % 2 == 0, who, EVT_SHOT_BLOCKAGE);
            assert!(g.pursuing() && g.aside().is_none());
            take(&mut g);
            assert!(!g.pursuing() && g.chasing().is_none(), "taker {k}: its goal no longer runs");
            assert_eq!((g.aside(), g.chased(), g.chase_event()), (Some((who, EVT_SHOT_BLOCKAGE)), Some(who), Some(EVT_SHOT_BLOCKAGE)), "taker {k}: its event stays");
            g.end_chase();
            assert_eq!((g.aside(), g.chase_event()), (None, None), "taker {k}: the event gone, the goal with it");
        }
    }

    /// A deathmatch bot held on the straight way to its target, which has its own world point (#933, play_routes.rs
    /// `walk_held`): GOAL_PURSUE is refused and the approach finds no route while the bot is still there, instead of the
    /// same way again. With the target 2 m from where that way went, or on another point, both plan.
    #[test]
    fn a_way_a_bot_was_held_on_is_no_route() {
        let p = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0, links: links.to_vec(),
                                                                state: nav::VALID, cover: None };
        let mut g = Graph::new(&[p(1, 0.0, &[2]), p(2, 10.0, &[1])]);
        let foe = |x: f32, point: u32| {
            let at = Vec3::new(x, 0.0, 0.0);
            Foe { who: Who::Npc(2, 0), at, point: Some(point), hips: at, blocked: 0.0, human: false }
        };
        let area = Leash { at: None, ..Leash::of(-1.0, -1.0, false) };
        // GOAL_PURSUE's start and the approach's route, for a bot on point 1, held there on its way 3 m along the line or not
        let mut goes = |held: bool, f: Foe| {
            let mut m = Player::new(2);
            m.router.own.point = Some(0);
            if held {
                routes::mark_no_way(&mut m, Vec3::X * 3.0);
            }
            let pursues = pursue_start(&mut m, Some(&mut g), &f, &area, "test");
            routes::stop(&mut m, &mut g);
            (pursues, approach_route(&mut m, Some(&mut g), &f, "test"))
        };
        assert_eq!(goes(false, foe(3.0, 0)), (true, true), "not held: the straight way");
        assert_eq!(goes(true, foe(3.0, 0)), (false, false), "held on it: no route");
        assert_eq!(goes(true, foe(-3.0, 0)), (true, true), "he's on the bot's other side now: another way");
        assert_eq!(goes(true, foe(9.0, 1)), (true, true), "another point's: along the links");
    }

    /// #944: GOAL_REPOSITION_LOS_TO_TGT's step to a point linked to the bot's own never takes a teleporter pad's entry, the first of its links here: its plate is a warp across the
    /// map and no step aside. The next link that will do is taken, and with none the goal is refused.
    #[test]
    fn a_step_aside_isn_t_onto_a_teleporter_pad() {
        let p = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0, links: links.to_vec(),
                                                                state: nav::VALID, cover: None };
        // (its hips level with the bot's, on the test floor between the pillars)
        let at = Vec3::new(3.0, 0.0, 6.0);
        let foe = Foe { who: Who::Npc(2, 0), at, point: None, hips: at, blocked: 0.0, human: false };
        for (links, next) in [([10, 3].as_slice(), Some(3)), (&[10], None)] {
            let mut g = Graph::new(&[p(1, 0.0, links), p(10, 5.0, &[1]), p(20, 90.0, &[]), p(3, -5.0, &[1])]);
            let plate = nav::Plate { inv: Mat4::from_translation(Vec3::X * 5.0).inverse(), half: Vec3::new(1.15, 2.4, 1.15) };
            let entry = g.add_pads(&[nav::NewPad { point: 1, to: 2, name: 0xA0, had: false, plate }])[0].entry;
            assert_eq!(g.nodes[0].links.first(), Some(&entry), "the pad's entry in its point's place");
            let mut m = Player::new(2);
            m.router.own.point = Some(0);
            assert_eq!(reposition_start(&mut m, &mut g, &foe, "test"), next.is_some());
            let to = m.router.walker.as_ref().and_then(|w| w.entries.last()?.point).map(|p| g.nodes[p as usize].name);
            assert_eq!(to, next);
        }
    }

    /// FUN_0002e9c0's stop: (the near bound + 3 x the stand-off) / 4 (the Red Hand's and the
    /// mutants' 15 and 30: 26.25 m; the Supermutant's 6 and 12: 10.5 m).
    #[test]
    fn the_approach_stops_short() {
        assert_eq!(stop_short(30.0, 15.0), 26.25);
        assert_eq!(stop_short(12.0, 6.0), 10.5);
    }

    /// FUN_00023630: no home or the bit clear, anywhere; else inside the radius across and the
    /// height span round the home, its top excluded and its bottom too.
    #[test]
    fn the_home_leash() {
        let off = Leash { at: Some(Vec3::ZERO), ..Leash::of(10.0, 8.0, true) };
        assert!(off.inside(Vec3::new(500.0, 0.0, 0.0)), "a home-point spawn's leash is off");
        let on = Leash { at: Some(Vec3::ZERO), ..Leash::of(10.0, 8.0, false) };
        assert!(on.inside(Vec3::new(9.0, 3.9, 0.0)));
        assert!(!on.inside(Vec3::new(10.5, 0.0, 0.0)), "beyond the radius");
        assert!(!on.inside(Vec3::new(0.0, 4.0, 0.0)), "at the top of the span");
        assert!(!on.inside(Vec3::new(0.0, -4.0, 0.0)), "at its bottom");
        let small = Leash::of(3.0, 0.0, false);
        assert_eq!((small.radius, small.height), (7.0, 7.0), "held at 7 m at least");
        let none = Leash::of(-1.0, -1.0, false);
        assert_eq!((none.radius, none.height), (100.0, 20.0), "the constructor's when not given");
        assert!(Leash { at: None, ..none }.inside(Vec3::splat(1e4)), "no home: anywhere");
    }

    /// A goal that returns with its move zeroed and no call of FUN_0004d970 (GOAL_THROW_GRENADE's
    /// selection, use and timer) leaves the pace record's mode asked as the last call wrote it; one that asks
    /// for a stand (`stand`) writes 1 (#431).
    #[test]
    fn a_stand_that_asks_nothing_keeps_the_mode_asked() {
        let mut m = Player::new(2);
        m.router.asked = 4;
        stand_unasked(&mut m);
        assert_eq!(m.router.asked, 4);
        m.router.asked = 2;
        stand_unasked(&mut m);
        assert_eq!(m.router.asked, 2);
        stand(&mut m);
        assert_eq!(m.router.asked, 1);
    }

    /// #444's third round: a goal's stand keeps the view a brain goal's walk turned, so a goal that takes over in the same
    /// frame walks against the view the last one left (e34's Shrike Hound, RETURN_HOME behind each INVESTIGATE); a frame
    /// no walk turns it lets it go at the next frame's tick; a stick walker's view goes with the stand.
    #[test]
    fn a_goals_stand_keeps_a_brain_walks_view() {
        let dt = 1.0 / 30.0;
        let mut m = Player::new(2);
        avoid::drive_view_turn(&mut m, Vec2::X, 1.0, dt);
        let turned = m.router.avoid.view.expect("the walk's view");
        stand(&mut m);
        assert_eq!(m.router.avoid.view, Some(turned), "kept through the goal's stand");
        avoid::drive_view_turn(&mut m, Vec2::X, 1.0, dt);
        let on = m.router.avoid.view.expect("the next goal's walk");
        assert!(wrap_angle(on.yaw - turned.yaw).abs() > 0.0 && on.rate * turned.rate > 0.0, "turned on from where it was");
        m.router.avoid.tick(dt);
        stand_unasked(&mut m);
        assert!(m.router.avoid.view.is_some(), "a stand after a frame's walk keeps it");
        m.router.avoid.tick(dt);
        assert_eq!(m.router.avoid.view, None, "a frame no walk turned it lets it go");
        avoid::view_turn(&mut m, Vec2::X, 1.0, dt);
        stand(&mut m);
        assert_eq!(m.router.avoid.view, None, "the stick's view goes with the stand");
    }

    /// FUN_000235d0: the margin inside the home area is the lower of the whole span less the
    /// height over the home and the radius less the distance across; FLT_MAX with the leash off.
    /// FUN_00024080: at the edge (under 1 m in, or outside) with the target outward, not homeward.
    #[test]
    fn the_home_areas_margin_and_edge() {
        let area = Leash { at: Some(Vec3::ZERO), ..Leash::of(7.0, 7.0, false) };
        assert_eq!(area.margin(Vec3::new(3.0, 0.0, 0.0)), 4.0, "4 m in across");
        assert_eq!(area.margin(Vec3::new(1.0, 5.0, 0.0)), 2.0, "the height: 7 less 5");
        assert!(area.margin(Vec3::new(9.0, 0.0, 0.0)) < 0.0, "outside");
        assert_eq!(Leash { on: false, ..area }.margin(Vec3::new(50.0, 0.0, 0.0)), f32::MAX, "off");
        let me = Vec3::new(6.5, 0.0, 0.0);
        assert!(area.at_edge(me, Vec3::new(30.0, 0.0, 0.0)), "0.5 m in, the target outward");
        assert!(!area.at_edge(me, Vec3::new(-30.0, 0.0, 0.0)), "the target homeward");
        assert!(!area.at_edge(Vec3::new(3.0, 0.0, 0.0), Vec3::new(30.0, 0.0, 0.0)), "4 m in");
        assert!(!Leash { on: false, ..area }.at_edge(me, Vec3::new(30.0, 0.0, 0.0)), "the leash off");
    }

    /// Which drawn goals approach, and how their move is held: GOAL_ATTACK by the pace level and
    /// near its stop, ATTACK_VARY (and DEBUG1's) at its mode at once; the guards stand.
    #[test]
    fn which_goals_approach() {
        assert_eq!(approaches(GOAL_ATTACK), Some(true));
        assert_eq!(approaches(GOAL_ATTACK_VARY), Some(false));
        assert_eq!(approaches(GOAL_DEBUG1), Some(false));
        // (GOAL_ATTACK_GUARD 14, ATTACK_GUARD_CROUCH 43)
        assert_eq!(approaches(14), None);
        assert_eq!(approaches(43), None);
    }

    /// FUN_0002e330's switch on the goal on top (#547; its clocks are play_brain.rs `lost_event`'s): its
    /// five goals with nothing over them (ATTACK_COVER and ATTACK_GUARD_CROUCH aren't among them), the
    /// stuck handling's ATTACK_GUARD over any attack goal, a turret's ATTACK_GUARD (14 too, #547's review),
    /// and none while REPOSITION or PURSUE runs, under a call's INVESTIGATE_GUARD (13, not in the switch)
    /// or with no attack goal.
    #[test]
    fn the_lost_target_events_need_the_goal() {
        for goal in [GOAL_ATTACK, GOAL_ATTACK_VARY, 14, 51, GOAL_DEBUG1] {
            assert!(Goals { attack: Some(goal), ..Goals::default() }.loses_sight(false), "goal {goal}");
        }
        assert!(!Goals { attack: Some(GOAL_ATTACK_COVER), ..Goals::default() }.loses_sight(false), "ATTACK_COVER runs its own logic");
        assert!(!Goals { attack: Some(43), ..Goals::default() }.loses_sight(false), "ATTACK_GUARD_CROUCH too");
        assert!(Goals { attack: Some(43), guard: 1.0, ..Goals::default() }.loses_sight(false), "the stuck handling's ATTACK_GUARD on top");
        assert!(Goals { attack: Some(GOAL_ATTACK_COVER), ..Goals::default() }.loses_sight(true), "a turret's ATTACK_GUARD on top");
        assert!(!Goals::default().loses_sight(false), "a calm goal");
        assert!(!Goals { pursuit: Pursuit::Reposition, ..Goals::default() }.loses_sight(false), "REPOSITION");
        assert!(!Goals { attack: Some(GOAL_ATTACK), toward: true, ..Goals::default() }.loses_sight(true), "a walk home over the attack goal");
        let guard = Goals { attack: Some(GOAL_ATTACK_VARY), alarm: alarm::State::guarding(), ..Goals::default() };
        assert!(!guard.loses_sight(false), "a call's INVESTIGATE_GUARD (USER9's 99) over the attack goal");
        assert_eq!((lost_priority(EVT_TGT_LOST_SIGHT), lost_priority(EVT_SHOT_BLOCKAGE), lost_priority(EVT_ENEMY_SEEN)), (Some(17.5), Some(17.4), None));
    }

    /// A test map NPC on the enemies' side, set to fight or a dummy (`fights`), whose personality has `default`'s entries
    /// for EVT_TURRET (95 at 18.5, GOAL_ATTACK_GUARD alone), EVT_SHOT_AT (24 at 20.15, GOAL_DODGE 1 : NOOP 9) and
    /// EVT_ENEMY_SEEN (4 at 18, GOAL_ATTACK; personality.xml), and a list holding a turret of the squad's side 10 m ahead of
    /// it, the pair's ray and its muzzle corridor clear (#619). No type: no dodge motion (GOAL_DODGE is refused, its NOOP
    /// drawn), no gun reach test (no gun), no fall-back (a squad slot's character is no type of its own).
    fn npc_by_a_turret(fights: bool) -> (Player, Game, turret_contacts::TurretList) {
        use bf_viewer::bf::personality::{EventEntry, Personality, GOAL_NOOP};
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let p = 0x0bb5_86cf;
        game.personalities.insert(p, Personality { parent: 0, events: vec![
            EventEntry { event: turret_contacts::EVT_TURRET, priority: 18.5, goals: vec![(GOAL_ATTACK_GUARD, 1.0)], ..Default::default() },
            EventEntry { event: personality::EVT_SHOT_AT, priority: 20.15, goals: vec![(59, 1.0), (GOAL_NOOP, 9.0)], ..Default::default() },
            EventEntry { event: EVT_ENEMY_SEEN, priority: 18.0, goals: vec![(GOAL_ATTACK, 1.0)], ..Default::default() },
        ] });
        let mut m = Player::new(3);
        m.team = 1;
        m.npc = Some(testtools::Npc { id: 7, fight: fights, face: 0.0, follow: false });
        m.enemy.personality = p;
        let origin = Vec3::new(0.0, GROUND, -10.0);
        let mut list = turret_contacts::TurretList::default();
        list.turrets.push(turret_contacts::Listed { object: 4, name: 0xe6c3_2f56, team: 0, origin, centre: origin + Vec3::Y });
        list.pairs.insert((4, m.who()), turret_contacts::PairBits { ray: true, muzzle: true });
        (m, game, list)
    }

    /// One frame of `m` the way `update_player` runs it: the sense step's turret pass, then `npc_fight`.
    fn npc_step(m: &mut Player, game: &Game, list: &turret_contacts::TurretList, everyone: &[follow::Lead]) -> NpcMove {
        let dt = 1.0 / 15.0;
        turret_contacts::sense(m, list, dt);
        npc_fight(m, game, everyone, None, false, dt)
    }

    /// #619: a standing NPC set to fight answers a hostile turret on its calm path, as the level brains do
    /// (`play_brain.rs`'s `the_goals_over_the_turret_goal_run_on_the_calm_path`): the goal starts at the first step, the NPC
    /// stands turned to the turret with the gun up, firing when the attack check passes; a near miss's EVT_SHOT_AT is taken
    /// at its next step; a hit reaction stands the goal aside (no attack check, no fire, the gun up, the look where the goal
    /// left it) and it has the frame again once the reaction is over.
    #[test]
    fn an_npc_set_to_fight_answers_a_turret_and_the_goals_over_it_run() {
        let (mut m, game, list) = npc_by_a_turret(true);
        let mv = npc_step(&mut m, &game, &list, &[]);
        assert!(matches!(mv, NpcMove::Turret { fire: Some(_), aim: true, dodge: None }), "the goal starts and fires: {mv:?}");
        assert!(turret_contacts::watch_target(&m).is_some(), "ATTACK_GUARD has the frame");
        assert_eq!(m.npc.map(|n| n.face), Some(0.0), "stood turned to the turret, dead ahead");
        // (a near miss: the NPC knows an enemy by the turret alone, so `attacked` posts EVT_SHOT_AT, taken at the next step, over
        // the goal's 18.5; GOAL_DODGE refused, NOOP drawn)
        brain::attacked(&mut m, Player::new(0).who(), false);
        assert!(m.goals.pushed.posted(), "a turret contact with its ray clear is an enemy known: EVT_SHOT_AT is posted");
        npc_step(&mut m, &game, &list, &[]);
        assert!(!m.goals.pushed.posted(), "EVT_SHOT_AT is taken at the next step");
        assert!(turret_contacts::watch_target(&m).is_some(), "its NOOP: the goal goes on");
        // (a hit reaction: the goal stands aside)
        m.enemy.motion = Some(enemies::Playing { mt: enemies::MT_KNOCKDOWN, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
        let mv = npc_step(&mut m, &game, &list, &[]);
        assert!(matches!(mv, NpcMove::Turret { fire: None, aim: true, dodge: None }), "no fire under the reaction: {mv:?}");
        assert_eq!(m.goals.pushed.over(), Some(restart::Over::Reaction), "a hit reaction is pushed over the goal");
        assert!(turret_contacts::watch_target(&m).is_none(), "the goal hasn't the frame under it");
        m.enemy.motion = None;
        let mv = npc_step(&mut m, &game, &list, &[]);
        assert_eq!(m.goals.pushed.over(), None, "the reaction over: popped");
        assert!(matches!(mv, NpcMove::Turret { fire: Some(_), .. }), "the goal fires again: {mv:?}");
        assert!(turret_contacts::watch_target(&m).is_some(), "the goal has the frame again");
        // (the turret gone: the goal ends, the NPC stands as it did)
        let mv = npc_step(&mut m, &game, &turret_contacts::TurretList::default(), &[]);
        assert!(matches!(mv, NpcMove::Stands), "{mv:?}");
        assert!(turret_contacts::watch_target(&m).is_none() && !turret_contacts::holds(&m), "nothing left of the goal");
    }

    /// #619: in a fight the turret's goal stands over the attack goal (18.5 over 18), which is drawn, kept and starts again once
    /// the turret is gone, the brains' order (play_brain.rs `think`).
    #[test]
    fn a_turret_goal_stands_over_an_npcs_attack_goal() {
        let (mut m, game, list) = npc_by_a_turret(true);
        // (it knows a character 10 m to its side: a fight)
        let mut tex = Player::new(0);
        tex.position = Vec3::new(10.0, 0.0, 0.0);
        m.sensor.remember(tex.who(), missile::root_point(&tex));
        let everyone = [follow::Lead::of(&tex)];
        let mv = npc_step(&mut m, &game, &list, &everyone);
        assert!(matches!(mv, NpcMove::Turret { fire: Some(_), aim: true, .. }), "the turret first: {mv:?}");
        assert_eq!(m.goals.attack, Some(GOAL_ATTACK), "its attack goal drawn, waiting under it");
        assert!(turret_contacts::watch_target(&m).is_some());
        // (the attack goal starts again once the turret is gone: its approach is decided afresh)
        let mv = npc_step(&mut m, &game, &turret_contacts::TurretList::default(), &everyone);
        assert!(!matches!(mv, NpcMove::Turret { .. }), "the attack goal runs: {mv:?}");
        assert_eq!(m.goals.attack, Some(GOAL_ATTACK));
        assert!(turret_contacts::watch_target(&m).is_none());
    }

    /// #619: a dummy never fires, a turret no exception (#364's rule): the turret pass still makes the contact and posts the
    /// event, and nothing answers it; a fighter made a dummy has its goal end, and set to fight again it draws the goal afresh.
    #[test]
    fn a_dummy_holds_fire_at_a_turret() {
        let (mut d, game, list) = npc_by_a_turret(false);
        for _ in 0..5 {
            let mv = npc_step(&mut d, &game, &list, &[]);
            assert!(matches!(mv, NpcMove::Stands), "{mv:?}");
        }
        assert!(turret_contacts::holds(&d), "the contact and the event are the sense step's");
        assert!(turret_contacts::watch_target(&d).is_none() && turret_contacts::goal_priority(&d).is_none(), "no goal");
        // (a fighter made a dummy while its goal runs)
        let (mut m, game, list) = npc_by_a_turret(true);
        npc_step(&mut m, &game, &list, &[]);
        assert!(turret_contacts::goal_priority(&m).is_some());
        let npc = m.npc.expect("an NPC");
        m.npc = Some(testtools::Npc { fight: false, ..npc });
        let mv = npc_step(&mut m, &game, &list, &[]);
        assert!(matches!(mv, NpcMove::Stands), "{mv:?}");
        assert!(turret_contacts::goal_priority(&m).is_none(), "its goal ended");
        // (set to fight again: the event still queued draws the goal)
        m.npc = Some(npc);
        let mv = npc_step(&mut m, &game, &list, &[]);
        assert!(matches!(mv, NpcMove::Turret { .. }), "{mv:?}");
        assert!(turret_contacts::goal_priority(&m).is_some());
    }

    /// #619's review: EVT_TURRET's goal is drawn from the personality the game's brain would run (FUN_00016ff0), for a standing
    /// NPC as for a following one: a squad type's FOLLOW, any other type's FREEWILL. A squad type whose FREEWILL has no entry for
    /// the event (the multiplayer marines', h_066f2bf6) answers by FOLLOW's all the same; a type that isn't one and whose FREEWILL
    /// has none (m01_a's h_05578f70, m04_a's h_13ee9801) has no goal.
    #[test]
    fn a_standing_npc_answers_a_turret_by_follow_if_a_squad_type_else_freewill() {
        use bf_viewer::bf::character_type::{CharacterType, TypeAi};
        use bf_viewer::bf::personality::Personality;
        let (_, mut game, mut list) = npc_by_a_turret(true);
        // (`npc_by_a_turret`'s personality has the entry; a second, empty one stands for a FREEWILL that has none)
        let (with_entry, empty) = (0x0bb5_86cf, 0x0bb5_86d0);
        game.personalities.insert(empty, Personality { parent: 0, events: vec![] });
        let ai = |squad: bool| CharacterType { player_type: squad, ai: TypeAi { personalities: [empty, with_entry, 0, 0, 0, 0], ..Default::default() }, ..Default::default() };
        let (squad, other) = (0x0abc_def2, 0x0abc_def3);
        game.character_types.insert(squad, ai(true));
        game.character_types.insert(other, ai(false));
        for (kind, answers) in [(squad, true), (other, false)] {
            let (mut m, _, _) = npc_by_a_turret(true);
            // (the placement gives no personality: the type's FREEWILL is the NPC's own; the pair's key names the NPC by its type)
            m.enemy.personality = 0;
            m.kind = kind;
            list.pairs.insert((4, m.who()), turret_contacts::PairBits { ray: true, muzzle: true });
            let mv = npc_step(&mut m, &game, &list, &[]);
            assert_eq!(matches!(mv, NpcMove::Turret { fire: Some(_), aim: true, .. }), answers, "kind {kind:#x}: {mv:?}");
            assert_eq!(turret_contacts::goal_priority(&m).is_some(), answers, "kind {kind:#x}: its goal");
        }
    }

    /// #619's review: a test map NPC set to fight knows an enemy by a turret contact with its ray clear, as a brain does (the
    /// contact walk counts a kind-5 entry with its ray bit as it counts a character, FUN_000447b0): `enemies::knows_an_enemy` is
    /// what the damage handler reads, so a turret's bolt on it is EVT_DAMAGE_LIGHT or _HEAVY, not EVT_DAMAGED_NO_ENEMIES's stun or
    /// knock-down, and a near miss on it is EVT_SHOT_AT for its goal machine (`brain::attacked`). A dummy keeps no enemy.
    #[test]
    fn an_npc_set_to_fight_knows_an_enemy_by_a_turret_with_its_ray_clear() {
        let (mut m, game, list) = npc_by_a_turret(true);
        assert!(!enemies::knows_an_enemy(&m), "no contact yet");
        npc_step(&mut m, &game, &list, &[]);
        assert_eq!(m.sensor.known(), 0, "no character in contact: the turret alone");
        assert!(enemies::knows_an_enemy(&m), "a turret with its ray clear is an enemy known");
        brain::attacked(&mut m, Player::new(0).who(), false);
        assert!(m.goals.pushed.posted(), "a near miss is EVT_SHOT_AT");
        // (a dummy: the same contact, no enemy known, and a near miss tells it nothing)
        let (mut d, game, list) = npc_by_a_turret(false);
        npc_step(&mut d, &game, &list, &[]);
        assert!(turret_contacts::holds(&d), "its contact is the sense step's");
        assert!(!enemies::knows_an_enemy(&d), "a dummy keeps no enemy");
        brain::attacked(&mut d, Player::new(0).who(), false);
        assert!(!d.goals.pushed.posted(), "no EVT_SHOT_AT for a dummy");
    }
}
