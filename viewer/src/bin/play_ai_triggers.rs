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
//!  - **GOAL_ATTACK** (7; start FUN_0002e490, update FUN_0002e9c0, end FUN_0002e7b0) with no record object
//!    (#655, m01_a's escort; `attack_start`, `walk_update`): a record of the ai-trigger's (+0x88 bit 13) starts in
//!    approach 3 (0x2e601-0x2e615), the route reset and, with a world point, a route to it (FUN_000416a0, FUN_00025730):
//!    no route leaves it in approach 3 with nothing to walk, so it stands (no refusal). The update walks the
//!    route at 2 m (FUN_00026d80, the point's own h_e6564e8a when over 0) **at a run, mode 3, whatever
//!    brain+0x460 holds** (`local_e4 = 3`, 0x2ebc2), held to the pace level and slowed near the end
//!    (FUN_0004d970(.., 3, 1, 1)); at the route's end it sets the record's +0x88 bit 1 (0x2ee8f-0x2eea7: its
//!    timeout counted from then) and stands in approach 2 (0x2eeb1). With no record object it takes the brain's
//!    own target (FUN_00049c60 / FUN_00049ca0, allowed by bit 13 alone): the look (brain+0x488) on it across and
//!    the attack check at 25 degrees (FUN_00024f80 at 0x2efce) on the route and standing, so it fires at a target
//!    it holds as it runs and as it stands. **Standing, it may leave the point for the target**: the update's top
//!    (0x2eae9-0x2eb47) has no bit-13 test, and in any approach but 3 and 1 it asks FUN_00023d00 whether the target
//!    is within the held gun's reach (`vary::beyond_reach`). Beyond it: approachable (FUN_00023ee0, `goals::approachable`:
//!    no unreachable mark running), approach 1 with the re-plan flags cleared (0x2eb20-0x2eb47), the brain's own
//!    approach (`goals::scripted_approach`: a budgeted route to the target, the dash beyond the stand-off, holding
//!    fire, back to approach 2 within its stop, the goal failing with no route or with the target gone, 0x2ebdd);
//!    not approachable, EVT_DEBUG1 (93, play_hide.rs `post`) and the goal fails (0x2edc0). Only approach 2's own
//!    test, the target beyond the stand-off, is skipped for bit 13 (0x2ef40-0x2ef63), so a target between the
//!    stand-off and the reach is fired at from the point. With no target (m01_a's militia at the Starport, take02)
//!    it stands on. m01_a's records (t 1, h_f1ab4905): the goal ends 1 s after the arrival.
//!  - **GOAL_ATTACK_VARY** (8; start FUN_0002c9d0, update FUN_0002d710) with no record object: the same start
//!    (state 3, the route to the point; FUN_00041660), the route walked at mode 3 with neither of FUN_0004d970's
//!    last two arguments (0x2e1d1: at its mode at once), the bit set at its end and state 2; there, with no
//!    record object and a state other than 3, its next update fails (0x2d7a4-0x2d7ae): the goal pops a frame after
//!    the arrival. No look, no fire (the attack check needs the record's object, LAB_0002de36).
//!  - **GOAL_IDLE** (1; start 0x272f0, update FUN_000279d0, end FUN_00027460) **at a point** (`idle_start`,
//!    `walk_update`): a route to the point, refused with none (0x27452; and with the record's bit 2 and the point's
//!    +0x28 bit 0, which no record of the data has); state 0 walks it at 2 m (the Starport point's 1.2) **at mode 0,
//!    brain+0x460** (0x27cd3: `Stack::locomotion`, the ai-trigger's h_f27d26c9, else the brain's init 3: a run;
//!    m01_a's colonists' 4: the dash), at its end the bit set and a stand; states 1-4 stand there (the turn to open
//!    space, FUN_00027540 with FUN_000337f0, and the step aside from one pushing within 1.5 m are not modelled, as
//!    in play_idle_vary.rs). It never fires, and never ends by itself: a timeout counts from the push without
//!    h_f1ab4905, from the arrival with it, and none never (m01_a's IDLE at the Starport lasts until the
//!    destroyer there removes the colonist). An IDLE with no point (state 3 then 1) isn't run: taken as refused.
//!    e05's two Red Hands' IDLEs (h_e0b6bc92, h_1fdb788b) have no timeout and exit events their personality gives no
//!    priority (35, 13), so FUN_0004c970 fails at 0x4ca30-0x4ca4c every step and they stand at their points for good,
//!    as in the game (todo/234-npc-squads/655-code-answers.md §1a): a target held and neither turned to nor fired at,
//!    as the update writes no look (brain+0x488) and runs no attack check (§1b). `Stack::checks_no_attack` keeps
//!    play.rs's stand-in of the check (`brain::fire_gate`) from raising the gun of a character on such a goal.
//!  - **GOAL_INVESTIGATE** (11; start 0x32890, update FUN_00032980 with CLOSE's 0x32b90, CLOSE's end 0x32b60) **at a
//!    point** with no record object (`investigate_start`, `investigate_update`; e05's six and m14_a's h_e17f409e): the
//!    calls' goal of play_alarm.rs started from the record (`alarm::scripted_start`): holder+0x5f8 = 3, the point the
//!    record's +0x14 (FUN_000329f0), refused outside the home area (FUN_00023630 at 0x328c4); GUARD's start (0x33ea0),
//!    whose turn a point 80 m off or more never gets, as a scripted record has no event copy (FUN_000125b0 at 0x34205);
//!    else CLOSE's start (0x32aa0: a route to the point, refused with none). CLOSE's update runs the route at mode 3
//!    (0x32c54) and returns 2 at its end: the record pops (its end resets the route) and the IDLE under it starts. It
//!    holds fire, the gun down. In e05 the demo's leash (100 m across for a spawn's -1 radii, where the game reads
//!    100000: #659) refuses h_1fdb788b's point 103.6 m off, and the IDLE's walk at locomotion 3 takes its Red Hand there
//!    instead (655-code-answers §1c).
//!  - **GOAL_ALERT** (16; start 0x2bc90, update FUN_0002bf60, end 0x28e70) with no record object (`alert_start`; e16's
//!    six, the campaign's only scripted ALERTs): play_alert.rs `scripted_start`, the record's point or else the alert
//!    point search (refused with none, 0x2bde6), a route to it (refused with none, 0x2be5c) and EVT_ALARM_LONG_RANGE
//!    posted at 40 m about nothing (0x2bea6), which a friend's INVESTIGATE refuses for want of a point (a guess: what
//!    the game's listeners do with a 38 with no subject wasn't traced, 655-code-answers §3); its update finds
//!    no contact entry for the record's null object and returns 2 before any state work (0x2bfdd-0x2bfed), so the record
//!    pops and the next one starts (655-code-answers §3). The game's update comes at the brain's next AI step after the
//!    push; the demo's in the frame it starts.
//!  - **GOAL_HOME_POINT_SET** (128, start 0x36cd0; `home_set`): the record's point becomes the brain's home
//!    (brain+0x1ec; +0x21c bits 0 and 1 cleared), both radii max(timeout, 4) when the timeout is over 0 (0x36d37-
//!    0x36da6); then with a home the leash test FUN_00023630 on the character's place, which **always passes, the
//!    bit having just been cleared**: bit 1 set (0x36dde), the leash on round the new home, and the EVT_RETURN_HOME
//!    post of its other branch (0x36dee-0x36e21) never reached. **GOAL_HOME_POINT_CLEAR** (129, 0x36e40;
//!    `home_clear`): no home, bit 0 cleared, both radii 9999999. **GOAL_DORMANT_CHECK_DISABLE** (130, FUN_00036930)
//!    and **ENABLE** (131, 0x36960) switch the dormancy check, which the demo doesn't have (#660): accepted, nothing
//!    to switch. All four are instant: the start returns 1, the update 2 (0x2814e0), so each pops as it starts.
//!  - **Every other goal** of the lists (PURSUE, SURPRISE, TURN, an IDLE with no point, an ATTACK with a record
//!    object, THROW_GRENADE at a point ...) isn't run by the demo: its start is taken as refused, so the record is
//!    popped and the next one tried (logged). A list that has such goals between its walks runs only the walks, back
//!    to back: e16's ATTACK_COVER holds (19, t 2 to 12) between its GOAL_ATTACKs to cover points (t 0: each ends the
//!    frame after its arrival) are skipped, so its enemies run from cover point to cover point with only the slow-down
//!    of each arrival between (about 0.6 s in the #655 tester's run).
//!
//! The exit event (#450): 83 of the campaign's 803 records have one (counted from the levels' ai-triggers: EVT 4 on
//! 21, 20 on 19, 59 on 11, 15 on 8, 14 and 49 on 7; the filter h_08267484 on 68, h_fe4bc988 on 13, h_13cd5faa on 2).
//! Since #655, 45 of them run: the 33 IDLEs at a point (e16's h_f87e6064, e23's h_eb529976, m02_a's two, 12 of m03_c's and
//! m05_d's two on EVT 4; m03_c's three on 15 and 10, e40's h_e0e7b077 on 20, m08_a's four on 15, m08_b's five on 14, e05's
//! two on 35 and 13), m05_b's ATTACK_VARY h_fc7cb6e1 (24), e05's five INVESTIGATEs (14, 15, 35) and e16's six ALERTs (15,
//! 20). The IDLEs but e16's, e23's and e05's have a timeout too, which mostly ends them first; e05's exit events have no
//! priority in their personality, so nothing ends those IDLEs, in the game as in the demo (655-code-answers §1a). The rest
//! (PATROL, PURSUE, SEER_PRAY, WORK_MOTION ...) aren't run: their start is taken as refused and the record popped at once;
//! `BF_TEST_AI_GOALS` puts an exit event on a GUTTERBALL or GROUNDSHAKE record. The queue it reads is play_event_filter.rs
//! `Heap`: what the demo keeps of it in pieces. An unlocked record (`unlocks`, 12 records) isn't replaced by the brain's own
//! goals in the demo (`think` stays on it while it runs): only `Stack::holds` lets a hit's reaction start.
//!
//! Not modelled: GOAL_FINISHED's send (no
//! listener); `event` (0 on all 591); h_ee4ba31f / h_f6b6639a (false on all 591); brain+0x3c4 bit 1
//! (h_0886701d false on 2 of the 591: the steering keeps its character stage); the hold mark the fire
//! leaves after a push (char+0x834 bits 0 and 1, FUN_00129530 at 0x2049c7-0x2049ee: the brain stays on, so
//! nothing changes for a character only the AI plays). The Roller isn't drawn in the hand between
//! the overlay's reach and its let-go (play_grenade.rs `hold_grenade` draws the controlled character's only).
//! The view turning toward GOAL_ATTACK's look at the type's rate (the attack check's reason 11 until it is within
//! 25 degrees): the walk keeps its gaze on the target at once, as ATTACK_VARY's walks do (play_vary.rs `WalkFire`).
//!
//! Test hooks: BF_BRAIN_LOG=1 (the push and its settings, each start, refusal, use, timeout, exit test and pop,
//! the goal under ended and started again; a walk's route, its end and where it stopped; a home set or cleared;
//! INVESTIGATE's turn or run and ALERT's post, with play_alarm.rs's lines on who heard it),
//! BF_TRIGGER_LOG=1 (the trigger's OPERATE and whom it reaches), BF_GOAL_WATCH=<s> (the goal reads
//! ATTACK_SM_GUTTERBALL (scripted), ATTACK (scripted), IDLE (scripted), INVESTIGATE (scripted) ...), and
//! `BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]`: at s seconds the
//! level character whose brain is named `name` (contains, any case) gets that goal list pushed as an ai-trigger with
//! no settings of its own would push it (`BF_TRIGGER_FIRE` fires a level's own ai-trigger). `@<exit>` gives the goal
//! the exit event `exit` (an EVT_ number) with the filter `filter`: `ge` (h_08267484, the default: the front's priority
//! at least the exit event's), `gt`, `le`, `lt` (the other three compares), `same` (h_118bf2e7) or `none`
//! (h_fe4bc988: the queue holds the id); `unlock` sets the record's +0x88 bit 9. `BF_TEST_AI_GOALS=56,h_e4a66d22,115@49`
//! has e23's Supermutant's bowl end on a heard shot.

use bf_viewer::bf::character::Game;
use bf_viewer::bf::level::Level;
use bf_viewer::bf::nav::{self, Dest, Graph};
use bf_viewer::bf::triggers::{AiTrigger, ScriptedGoal, EVENT_FILTER_NONE};

use super::goals::Move;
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
/// The goals of the GOAL_ name table (0x3bcbb4) an ai-trigger's list gives that the demo runs at a point or at once
/// (#655): GOAL_IDLE (1), GOAL_HOME_POINT_SET (128), GOAL_HOME_POINT_CLEAR (129), GOAL_DORMANT_CHECK_DISABLE (130) and
/// GOAL_DORMANT_CHECK_ENABLE (131). GOAL_ATTACK (7) and GOAL_ATTACK_VARY (8) are play_goals.rs's.
pub const GOAL_IDLE: i64 = 1;
const GOAL_HOME_POINT_SET: i64 = 128;
const GOAL_HOME_POINT_CLEAR: i64 = 129;
const GOAL_DORMANT_CHECK_DISABLE: i64 = 130;
const GOAL_DORMANT_CHECK_ENABLE: i64 = 131;
/// brain+0x460, the move mode a goal that asks mode 0 gets (FUN_0004d970), as the brain's init leaves it (0x175c4:
/// 3, the run) until an ai-trigger's h_f27d26c9 writes it (0x203949). take02 of todo/234-npc-squads reads 3 on m01_a's
/// colonists before their first order and on the ambush ferals, whose trigger gives none.
const LOCOMOTION_INIT: i64 = 3;
/// The move mode GOAL_ATTACK and ATTACK_VARY ask on their way to the point (FUN_0002e9c0's `local_e4 = 3` at
/// 0x2ebc2, 4 only in approach 1; FUN_0002d710's `local_198 = 3`, 4 only in its state 1): a run, whatever brain+0x460
/// holds. take01's colonists ran their second orders at 6.41-6.49 m/s, the colonist type's run (6.5), not its dash.
const ATTACK_RUN: i32 = 3;
/// The attack check's angle (FUN_00024f80's third argument, 0x41c80000 = 25 degrees: GOAL_ATTACK's at 0x2efce,
/// ATTACK_VARY's at 0x2e194): the target within it of the look is fired at.
const ATTACK_ANGLE: f32 = 25.0;
/// GOAL_HOME_POINT_SET's least radius: the record's timeout is taken with `maxss` against 0x40800000 (0x36d50,
/// 0x36d74) for both the radius across and the height span. m01_a's t 5 gives 5 (take02 reads 5.00 / 5.00).
const HOME_LEAST: f32 = 4.0;
/// GOAL_HOME_POINT_CLEAR's radii (0x4b18967f into brain+0x214 and +0x218 at 0x36e63-0x36e6b).
const HOME_CLEARED: f32 = 9_999_999.0;
/// How far ahead along the look (m) the demo's gaze point is put for `goals::go_facing`, which turns toward a point:
/// any distance gives the same way; the demo's (as play_goals.rs's REPOSITION_LOOK).
const LOOK_AHEAD: f32 = 10.0;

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
    /// +0x88 bit 1: the goal machine counts its timeout (FUN_0003abe0 at 0x3ac9d-0x3acb2). The fire sets it unless the
    /// list's record has h_f1ab4905 (`ScriptedGoal::untimed`, 0x203c83-0x203c97); GOAL_ATTACK's, ATTACK_VARY's and
    /// IDLE's walk sets it at the route's end (`walk_update`), so such a record's timeout counts from the arrival. The
    /// record's own: a restart leaves it
    counting: bool,
    /// where the walk of GOAL_ATTACK, ATTACK_VARY or IDLE to the record's point is (`Walk`); its start sets it again
    walk: Walk,
    /// GOAL_INVESTIGATE's goal while it runs (play_alarm.rs `Scripted`: its turn, then CLOSE's run to the point); its start
    /// sets it, None otherwise
    investigate: Option<alarm::Scripted>,
    /// GUTTERBALL's timer (holder+0x34): None while it isn't running
    timer: Option<f32>,
    /// its exit event unlocked it (+0x88 bit 8, set from bit 9: `ScriptedGoal::unlocks`): the goal machine takes events
    /// again and no longer tests its timeout or exit event
    unlocked: bool,
    /// what the last exit test read, for the log (one line when it changes): the queue's front priority and whether it
    /// holds the exit event's id
    seen: Option<(Option<f32>, bool)>,
}

/// Where a scripted goal that walks to its record's point is: GOAL_ATTACK's approach (brain+0x4e8: 3 on the route,
/// 2 after it, 1 after its target), ATTACK_VARY's state (the same field: 3, then 2), GOAL_IDLE's state (brain+0x5f0:
/// 0 on the route, then 3 and 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Walk {
    /// on the route to the point, or with none to walk (a start that found none: GOAL_ATTACK stands in approach 3)
    #[default]
    Route,
    /// the route's end reached: the record's +0x88 bit 1 set, it stands (GOAL_ATTACK's approach 2)
    There,
    /// GOAL_ATTACK's approach 1: after the brain's target, which its update's top found beyond the held gun's reach
    /// (0x2eaf4-0x2eb47; `walk_update`), until within its stop of it (then approach 2 again)
    Chase,
}

/// A brain's scripted goals (`Goals::script`): the records the level's ai-triggers pushed on its goal stack
/// (brain+0x41c), the bottom first, over the brain's own goals; and the AI inventory's selection that
/// GOAL_ATTACK_SM_GUTTERBALL asks for.
#[derive(Clone, Debug)]
pub struct Stack {
    goals: Vec<Record>,
    /// a record covers the brain's own goals: the one running had its end called (FUN_00203830 at
    /// 0x2040ea, the goal table's +0x10) and is started again when the last record pops (its +0x88 bits
    /// 17-19, which FUN_00055d30 leaves)
    covering: bool,
    /// a trigger popped the stack to its bottom (a `personality`, h_e4d873b1, h_ed64ffe3 with no record
    /// unlocked): the brain's own goals above its base are ended at its next step
    pop_own: bool,
    /// brain+0x460: the move mode a goal that asks mode 0 gets (FUN_0004d970: GOAL_IDLE's walk), a trigger's
    /// h_f27d26c9, LOCOMOTION_INIT until one gives it
    pub locomotion: i64,
    /// the inventory's current selection (inv+0x1b8 / +0x1bc: (category, index)) and the request
    /// (+0x1c0 / +0x1c4), which the character's tick makes current (FUN_0014db60)
    selected: Option<(i64, i64)>,
    request: Option<(i64, i64)>,
    /// a push covered a record whose walk had started: its end (GOAL_ATTACK's FUN_0002e7b0, IDLE's FUN_00027460:
    /// the route reset, FUN_0004e8f0) is the brain's next step's, which has the level's points
    stop_route: bool,
    /// the stuck handling's GOAL_ATTACK_GUARD runs over the record on top (FUN_00042620, play_goals.rs `stuck_guard`): the
    /// record waits under it and starts again when it is over (`run`)
    guarded: bool,
    /// the stuck handling's GOAL_ATTACK_GUARDs a push covered, the lowest first (`cover_guard`: FUN_00203830 puts its list on
    /// top of the guard's record, 0x2040ea): for each, how many records lie under it and its time left, not counted while it
    /// is covered (FUN_0003abe0 counts the top record's alone). When the records over one are all popped it is on top again
    /// and runs the rest of its time (`run`, `goals::guard_resume`)
    covered_guards: Vec<(usize, f32)>,
    /// a push covered the guard while it ran over a record (`cover_guard`): the guard's end, what the brain's own goals took up
    /// under it ended (`end_own`), is the brain's next step's, which has the level's points
    guard_end: bool,
}

impl Default for Stack {
    /// An empty stack, brain+0x460 as the brain's init leaves it (LOCOMOTION_INIT).
    fn default() -> Self {
        Stack { goals: vec![], covering: false, pop_own: false, locomotion: LOCOMOTION_INIT, selected: None, request: None, stop_route: false,
                guarded: false, covered_guards: vec![], guard_end: false }
    }
}

/// What a frame of the scripted goals came to for `think`: whether the gun is up (the pound's skill motion
/// keeps the aim as the brain's own pound does; GUTTERBALL fires nothing and stands; GOAL_ATTACK with a target),
/// the way it faces (a yaw, the demo's: None as it faces; GOAL_ATTACK's look on its target) and the hips it fires at
/// this frame (GOAL_ATTACK's attack check passed: None holds fire).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Busy {
    pub aim: bool,
    pub face: Option<f32>,
    pub fire: Option<Vec3>,
}

/// The brain's target as GOAL_ATTACK takes it with no record object (FUN_00049c60 / FUN_00049ca0, `Brain::target`):
/// the target (`goals::Foe`: where it is and its hips, its vtable +0x40 position, the frame's: the look runs to them,
/// seen or not; its own world point, which the chase's route goes to), the hips the attack check would fire at this
/// frame (play_brain.rs `think`'s `target`: seen, in its gun's reach, its muzzle line clear, `fire_gate`), and the
/// character's stand-off and near bound (FUN_00023e40, FUN_00023da0: `goals::standoff`, `goals::near_bound`), which
/// the chase's stop reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct Target {
    pub foe: Option<goals::Foe>,
    pub fire: Option<Vec3>,
    pub standoff: f32,
    pub near: f32,
}

impl Stack {
    /// Whether a scripted goal holds the character: one is started on top and its exit event hasn't
    /// unlocked it (+0x88 bit 13 without bit 8: the goal machine takes no event, FUN_0003abe0 at
    /// 0x3b3bc-0x3b3e1), so a hit's reaction waits (play_enemies.rs `step`).
    pub fn holds(&self) -> bool {
        self.goals.last().is_some_and(|r| r.started && !r.unlocked)
    }

    /// Whether the record on top is a goal whose update never runs the attack check (FUN_00024f80, called only from goal updates:
    /// GOAL_ATTACK's at 0x2efce, but not IDLE's FUN_000279d0, INVESTIGATE_CLOSE's 0x32b90, ATTACK_VARY's with no record object,
    /// which needs one at LAB_0002de36, nor ALERT's with none, which returns before 0x2c0c7; todo/234-npc-squads/655-code-answers.md
    /// §1b), so nothing raises its gun (FUN_00123ea0 at 0x2509c, inside the check): play.rs's sense step has the check's stand-in,
    /// `brain::fire_gate`, raise nothing for it, the target filtered by its muzzle line all the same (#655: e05's Red Hands raised
    /// their guns on their IDLE runs). Not while the stuck handling's ATTACK_GUARD runs over the record (play.rs reads
    /// `goals::stuck_guarding` for that).
    pub fn checks_no_attack(&self) -> bool {
        self.goals.last().is_some_and(|r| matches!(r.rec.goal, GOAL_IDLE | goals::GOAL_ATTACK_VARY | alarm::GOAL_INVESTIGATE | alert::GOAL_ALERT))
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
        GOAL_HOME_POINT_SET => "GOAL_HOME_POINT_SET",
        GOAL_HOME_POINT_CLEAR => "GOAL_HOME_POINT_CLEAR",
        GOAL_DORMANT_CHECK_DISABLE => "GOAL_DORMANT_CHECK_DISABLE",
        GOAL_DORMANT_CHECK_ENABLE => "GOAL_DORMANT_CHECK_ENABLE",
        _ => "a goal",
    }
}

/// Whether the scripted goal `goal` walks to its record's point (`walk_update`): GOAL_IDLE, GOAL_ATTACK, ATTACK_VARY.
fn walks(goal: i64) -> bool {
    matches!(goal, GOAL_IDLE | goals::GOAL_ATTACK | goals::GOAL_ATTACK_VARY)
}

/// Whether the end of the scripted goal `goal`, once started, resets the route (FUN_0004e8f0), so its pop and a push over it
/// stop the walk: the walks' (GOAL_ATTACK's FUN_0002e7b0, IDLE's FUN_00027460, ATTACK_VARY's), GOAL_INVESTIGATE's (CLOSE's end,
/// 0x32b60) and GOAL_ALERT's (0x28e70).
fn resets_route(goal: i64) -> bool {
    walks(goal) || matches!(goal, alarm::GOAL_INVESTIGATE | alert::GOAL_ALERT)
}

/// GOAL_HOME_POINT_SET's start (0x36cd0) on the brain's home record (brain+0x1ec, the leash `leash`): the record's
/// point `at` becomes the home (+0x1ec; None, a point not on the level, a null one) with brain+0x21c bits 0 and 1
/// cleared (0x36d1e, 0x36d2e); a `timeout` over 0 (the compare with 0.0 at 0x36d3d) sets both radii to
/// max(timeout, HOME_LEAST) (0x36d4a-0x36da6); then, with a home, FUN_00023630 on the character's place (0x36dd5),
/// which answers inside for a home record whose bit 1 is clear, as it just was: bit 1 is set (0x36dde) wherever the
/// character stands, and the EVT_RETURN_HOME post for one outside (0x36dee-0x36e21) is never reached. So the leash
/// holds round the new home from now on; a character outside it is the sense step's (EVT_PAST_HOME_AREA).
pub fn home_set(leash: &mut goals::Leash, at: Option<Vec3>, timeout: f32) {
    leash.at = at;
    leash.on = false;
    if timeout > 0.0 {
        let r = timeout.max(HOME_LEAST);
        (leash.radius, leash.height) = (r, r);
    }
    if at.is_some() {
        leash.on = true;
    }
}

/// GOAL_HOME_POINT_CLEAR's start (0x36e40) on the brain's home record (the leash `leash`): no home (+0x1ec = 0), bit 0
/// of +0x21c cleared (bit 1 left as it was: with no home FUN_00023630 answers inside all the same), both radii
/// HOME_CLEARED (0x36e63-0x36e6b).
pub fn home_clear(leash: &mut goals::Leash) {
    leash.at = None;
    (leash.radius, leash.height) = (HOME_CLEARED, HOME_CLEARED);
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
    // brain+0x460, the move mode of a goal that asks mode 0 (0x20393e-0x203949): GOAL_IDLE's walk
    if ai.locomotion != 0 {
        if log && u.goals.script.locomotion != ai.locomotion {
            println!("t={now:.2} brain {label}: {by} sets its move mode (brain+0x460) {} -> {}", u.goals.script.locomotion, ai.locomotion);
        }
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
    // (the stuck handling's ATTACK_GUARD on top: the list goes over it, `cover_guard`)
    if ai.goals.iter().any(|r| r.goal > 0) {
        cover_guard(u, by, &label);
    }
    // the list, from its last record to its first (0x203b5c-0x203d7e): the first ends on top
    let point = |n: u32| (n != 0).then(|| level.objects.iter().find(|o| o.name == n)).flatten().map(|o| o.transform.w_axis.truncate());
    let st = &mut u.goals.script;
    // (the record on top before the push, a scripted one that ran: its end is called, 0x2040ea, and it is
    // started again when it comes back to the top; a walk's, INVESTIGATE's and ALERT's end resets the route, at the brain's
    // next step)
    if let Some(top) = st.goals.last_mut() {
        if top.started && resets_route(top.rec.goal) {
            st.stop_route = true;
        }
        top.started = false;
        top.timer = None;
        top.investigate = None;
    }
    let mut pushed = vec![];
    for (k, r) in ai.goals.iter().enumerate().rev().filter(|(_, r)| r.goal > 0) {
        st.goals.push(Record { rec: r.clone(), by: by.to_string(), place: k as i64 + 1, point: point(r.point), started: false, left: r.timeout,
                               counting: !r.untimed, walk: Walk::Route, investigate: None, timer: None, unlocked: false, seen: None });
        pushed.push(format!("{} {}{}{}", r.goal, goal_name(r.goal), if r.timeout >= 0.0 { format!(" timeout {}{}", r.timeout,
                    match (r.untimed, walks(r.goal)) {
                        (true, true) => " (counted from its walk's end)",
                        (true, false) => " (not counted)",
                        _ => "",
                    }) } else { String::new() },
                    if r.point != 0 { format!(" at h_{:08x}", r.point) } else { String::new() }));
    }
    if log {
        pushed.reverse();
        println!("t={now:.2} brain {label}: {by} pushes its goal list over {}: {} (the first on top; {} on its stack)", u.goals.now_name(),
                 if pushed.is_empty() { "nothing".to_string() } else { pushed.join(", ") }, u.goals.script.goals.len());
    }
}

/// A push of `by`'s list (`label` the brain) while the stuck handling's GOAL_ATTACK_GUARD runs on top of `u`'s goal stack
/// (FUN_00042620's push, play_goals.rs `stuck_guard`), over its scripted records or its own goals: FUN_00203830 puts the list
/// on top of the guard's record and starts the new top at once, the guard's end called (0x2040ea), so the guard waits under
/// the list, its time not counted, and runs the rest of it once the list's records are all popped (`run`). Before #655's
/// third review the push's records waited for the guard's time to run out.
fn cover_guard(u: &mut Player, by: &str, label: &str) {
    if !goals::stuck_guarding(u) {
        return;
    }
    let left = goals::guard_cover(u);
    let now = u.sim_time;
    let st = &mut u.goals.script;
    st.covered_guards.push((st.goals.len(), left));
    // (over a record, the brain's own goals ran the guard: their end is the next step's, `run`)
    st.guard_end |= std::mem::take(&mut st.guarded);
    if log_on() {
        println!("t={now:.2} brain {label}: {by}'s list goes over the stuck handling's GOAL_ATTACK_GUARD ({left:.2} s left): its end (0x2040ea); \
                  it waits under the list, its time not counted, to run the rest after it");
    }
}

/// FUN_00039f00 (and FUN_00039980 with no record unlocked): the goal stack popped to its bottom. The
/// scripted records go, and the brain's own goals above its base are ended at its next step (`run`: the
/// pound's 116 among them, whose end does nothing; the attack goal is drawn again when the fight asks).
/// The stuck handling's ATTACK_GUARD goes with them at once, running or covered by a push (`cover_guard`), so that a list
/// the same trigger pushes after the pop doesn't cover it.
fn pop_to_bottom(u: &mut Player) {
    goals::guard_popped(u);
    let st = &mut u.goals.script;
    st.goals.clear();
    st.pop_own = true;
    st.covering = false;
    st.guarded = false;
    st.covered_guards.clear();
    st.guard_end = false;
}

/// FUN_00039980 (h_ed64ffe3's, 0x203b28): the goal stack popped from the top while it holds two records or more, each record's
/// end called, **except that it tests the top record's +0x88 bit 8 before it pops it**: a record its exit event unlocked
/// (`Record::unlocked`) stays, its bit cleared (locked again), and nothing under it is touched, even when it is the top one
/// to begin with. With none unlocked it ends as FUN_00039f00 does (`pop_to_bottom`: the brain's own goals above its base
/// go too). Unlike a pop that ends a goal (`pop`), it marks no record to be started again. The goal of the record it stopped
/// at, None when it popped to the bottom.
///
/// The stuck handling's ATTACK_GUARD is a record like the rest (FUN_00024540 sets no bit 8 on it): running on top, it is popped
/// first, so a record under it its exit event unlocked is what stays, and `run` ends what the brain's own goals took up under
/// the guard and starts the record again at the next step, as after a guard's time (the game marks it for no new start, its
/// end called at the guard's push: the demo's); a guard a push covered (`cover_guard`) goes as the pops reach it.
fn pop_unlocked(u: &mut Player) -> Option<i64> {
    goals::guard_popped(u);
    let st = &mut u.goals.script;
    loop {
        while st.covered_guards.last().is_some_and(|&(below, _)| below >= st.goals.len()) {
            st.covered_guards.pop();
        }
        let Some(top) = st.goals.last_mut() else { break };
        if top.unlocked {
            top.unlocked = false;
            return Some(top.rec.goal);
        }
        st.goals.pop();
    }
    st.pop_own = true;
    st.covering = false;
    st.guarded = false;
    st.guard_end = false;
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
/// (`exit_test`); `b` is the brain (its cover fields, its home record for HOME_POINT_SET and CLEAR, its name for the
/// log), `target` its target as GOAL_ATTACK takes it.
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, b: &mut brain::Brain, mut g: Option<&mut Graph>, kits: &[grenade::GrenadeKit], priority: event_filter::Priorities, target: Target,
           dt: f32) -> Option<Busy> {
    let log = log_on();
    let label = b.label().to_string();
    let label = label.as_str();
    // (the stop point the pace goes by, brain+0x1b4..0x1bc, zeroed by the AI update every step before the goals run,
    // FUN_0001afe0 at 0x1b2c5-0x1b2d1: a scripted GOAL_ATTACK's chase sets it again each frame it walks
    // (`goals::scripted_approach`), so one cut short by a timeout, a pop or a push leaves none behind for the walks
    // after it. Only while a scripted record is on the stack: the brain's own goals keep theirs as before)
    if !m.goals.script.goals.is_empty() {
        m.router.stop = None;
    }
    // (a walk a push covered: its end resets the route, FUN_0002e7b0 / FUN_00027460 at the push, the demo's now)
    if std::mem::take(&mut m.goals.script.stop_route) {
        if let Some(g) = g.as_deref_mut() {
            routes::stop(m, g);
        }
    }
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
        end_own(m, &mut b.cover, g.as_deref_mut(), label);
        m.goals.fallback.pound = false;
        m.goals.redraw_attack();
        // (the stuck handling's ATTACK_GUARD among them, a record over the base like the rest: #655)
        goals::guard_popped(m);
    }
    // the stuck handling's GOAL_ATTACK_GUARD pushed over the record on top (FUN_00042620, from FUN_000426b0 when the detour's
    // search finds nothing and the target was seen within the last second: play_routes.rs `stuck`, play_goals.rs `stuck_guard`;
    // a scripted record has no +0x88 bit 14 to refuse it, nor IDLE's class bit 5: todo/234-npc-squads/655-code-answers.md
    // §5.2): its 6 s run over the record as the brain's own guard does (play_brain.rs `think`: it stands turned to its target
    // and fires), and the record waits under it, its timeout not counted (only the top record's is, FUN_0003abe0) and its exit
    // event not read. When the guard is over the record starts again (+0x88 bits 17-19, as `pop` leaves the one under a popped
    // record: its walk planned anew, its timeout counted as before), what the brain's own goals took up under the guard ended
    // first, as at the push (`end_own`)
    if !m.goals.script.goals.is_empty() {
        if goals::stuck_guarding(m) {
            if !std::mem::replace(&mut m.goals.script.guarded, true) {
                if let Some(r) = m.goals.script.goals.last_mut() {
                    (r.started, r.timer, r.investigate) = (false, None, None);
                    if log {
                        println!("t={:.2} brain {label}: the stuck handling's GOAL_ATTACK_GUARD (FUN_00042620) runs over {} ({}): it waits under it, to \
                                  start again after", m.sim_time, goal_name(r.rec.goal), r.by);
                    }
                }
            }
            return None;
        }
        if std::mem::take(&mut m.goals.script.guarded) {
            if log {
                println!("t={:.2} brain {label}: the stuck handling's GOAL_ATTACK_GUARD is over: what its own goals took up under it ends, \
                          the scripted goal on top starts again", m.sim_time);
            }
            end_own(m, &mut b.cover, g.as_deref_mut(), label);
        }
    }
    // (a push's list over the guard that ran over a record, `cover_guard`: the guard's end, 0x2040ea)
    if std::mem::take(&mut m.goals.script.guard_end) {
        if log {
            println!("t={:.2} brain {label}: the stuck handling's GOAL_ATTACK_GUARD under the list: what its own goals took up under it ends", m.sim_time);
        }
        end_own(m, &mut b.cover, g.as_deref_mut(), label);
    }
    loop {
        // a guard a push covered (`cover_guard`), on top again once the records over it are all popped: started again (the pop's
        // +0x88 bits 17-19, FUN_000377b0) with the time it had left (`goals::guard_resume`), its start's call for help posted
        // again (0x31943, as at its push: `goals::stuck_guard`), over the record under it, which waits as under any guard, or
        // over the brain's own goals
        if let Some(&(below, left)) = m.goals.script.covered_guards.last() {
            if m.goals.script.goals.len() <= below {
                m.goals.script.covered_guards.pop();
                goals::guard_resume(m, left);
                if log {
                    println!("t={:.2} brain {label}: the stuck handling's GOAL_ATTACK_GUARD is on top again: it starts again, {left:.2} s left", m.sim_time);
                }
                if let Some(t) = b.target() {
                    alarm::call(m, t, "GOAL_ATTACK_GUARD's start again (the stuck handling's guard on top once more)", label);
                }
                match m.goals.script.goals.last_mut() {
                    Some(r) => {
                        (r.started, r.timer, r.investigate) = (false, None, None);
                        m.goals.script.guarded = true;
                        return None;
                    }
                    None => break,
                }
            }
        }
        let Some(top) = m.goals.script.goals.last().cloned() else { break };
        if !top.started {
            // the goal it covers ends first (0x2040ea-0x204110): the brain's own the first time a record covers them
            if !m.goals.script.covering {
                m.goals.script.covering = true;
                if log {
                    println!("t={:.2} brain {label}: {}'s scripted goals cover {}: its end", m.sim_time, top.by, m.goals.now_name());
                }
                end_own(m, &mut b.cover, g.as_deref_mut(), label);
            }
            if start(m, b, &top, g.as_deref_mut(), kits, label) {
                if let Some(r) = m.goals.script.goals.last_mut() {
                    r.started = true;
                    r.walk = Walk::Route;
                }
            } else {
                // refused: popped, the next one down started (0x204163-0x2041cb)
                m.goals.script.goals.pop();
                continue;
            }
        }
        // the step's timeout and exit event (FUN_0003abe0 at 0x3ac9b-0x3ad2e), skipped once an exit event has unlocked the
        // record (+0x88 bit 8): the timeout is counted while +0x88 bit 1 (`Record::counting`: h_f1ab4905 clears it, a
        // walk's end sets it) and not under 0, the goal ending once it is under 0; an exit event (+0x98) asks
        // FUN_0004c970, which ends the goal as the timeout does or, with +0x88 bit 9, unlocks it (bit 8) and leaves its end
        // to a timeout that falls in the same step
        let (timed_out, exit) = if top.unlocked { (false, false) } else {
            let timed_out = {
                let Some(r) = m.goals.script.goals.last_mut() else { break };
                if r.counting && r.left >= 0.0 && dt > COUNTED_DT {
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
                    println!("t={:.2} brain {label}: {} ({}) timed out after {} s{}: GOAL_FINISHED {} from it (no trigger listens), popped{}",
                             m.sim_time, goal_name(top.rec.goal), top.by, top.rec.timeout, if top.rec.untimed { " from its walk's end" } else { "" }, top.place,
                             at_point(m, &top));
                } else {
                    println!("t={:.2} brain {label}: {} ({}) reached its exit event {}: GOAL_FINISHED {} from it (no trigger listens), popped",
                             m.sim_time, goal_name(top.rec.goal), top.by, event_filter::name(top.rec.exit_event), top.place);
                }
            }
            pop(m, g.as_deref_mut());
            continue;
        }
        let (status, busy) = update(m, g.as_deref_mut(), kits, &target, label, dt);
        match status {
            goals::Status::Running => return Some(busy),
            status => {
                if log {
                    println!("t={:.2} brain {label}: {} ({}) {}: popped", m.sim_time, goal_name(top.rec.goal), top.by,
                             if status == goals::Status::Done { "done" } else { "failed" });
                }
                pop(m, g.as_deref_mut());
            }
        }
    }
    // none left: the goal they covered is started again (FUN_000377b0's pop, its bits 17-19)
    m.goals.script.guarded = false;
    if std::mem::take(&mut m.goals.script.covering) {
        if log {
            println!("t={:.2} brain {label}: no scripted goal left: {} starts again", m.sim_time, m.goals.now_name());
        }
        fallback::restart_pound(m, label);
    }
    None
}

/// A record popped (done, failed or timed out: its end, 0x37310 for GUTTERBALL, its timer stopped; a walk's,
/// GOAL_ATTACK's FUN_0002e7b0 and IDLE's FUN_00027460, INVESTIGATE's (CLOSE's 0x32b60) and ALERT's (0x28e70) reset the route,
/// FUN_0004e8f0, over the level's points `g`: `resets_route`); the one under it, a record, is started again when it comes
/// back to the top (+0x88 bits 17-19).
fn pop(m: &mut Player, g: Option<&mut Graph>) {
    let walked = m.goals.script.goals.last().is_some_and(|r| r.started && resets_route(r.rec.goal));
    let st = &mut m.goals.script;
    st.goals.pop();
    if let Some(r) = st.goals.last_mut() {
        r.started = false;
        r.timer = None;
        r.investigate = None;
    }
    if walked {
        if let Some(g) = g {
            routes::stop(m, g);
        }
    }
}

/// For the log of a walk's timeout: how far the character stands from the record's point (across), when it has one.
fn at_point(m: &Player, r: &Record) -> String {
    match r.point.filter(|_| walks(r.rec.goal)) {
        Some(p) => format!(" ({:.2} m from its point)", m.position.xz().distance(p.xz())),
        None => String::new(),
    }
}

/// A started record of `rec` on top of `u`'s stack, as a trigger's push and the brain's first step leave it, with no brain's own
/// goal covered: for the tests of the modules that run the stack (play_brain.rs `script_step`).
#[cfg(test)]
pub fn push_started(u: &mut Player, rec: ScriptedGoal) {
    let (left, counting) = (rec.timeout, !rec.untimed);
    u.goals.script.goals.push(Record { rec, by: "test".into(), place: 1, point: None, started: true, left, counting, walk: Walk::Route, investigate: None, timer: None,
                                       unlocked: false, seen: None });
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

/// A record's start (the goal table's +0, 0x204134): GUTTERBALL's (0x372e0), the pound's (0x37440), GOAL_ATTACK's and
/// ATTACK_VARY's with no record object (`attack_start`), GOAL_IDLE's at a point (`idle_start`), GOAL_INVESTIGATE's at a point
/// (`investigate_start`) and GOAL_ALERT's (`alert_start`), both with no record object, over the level's points `g`; and the
/// instant ones: HOME_POINT_SET's (0x36cd0) and CLEAR's (0x36e40) on the brain `b`'s home record (`Brain::home_point_set`,
/// `home_point_clear`), the dormancy check's two (FUN_00036930, 0x36960: the demo has no dormancy, #660, so nothing to
/// switch). Any other goal the demo doesn't run is taken as refused (logged). Whether it took.
fn start(m: &mut Player, b: &mut brain::Brain, r: &Record, g: Option<&mut Graph>, kits: &[grenade::GrenadeKit], label: &str) -> bool {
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
        goals::GOAL_ATTACK | goals::GOAL_ATTACK_VARY if r.rec.object == 0 => attack_start(m, r, g, label),
        GOAL_IDLE if r.point.is_some() => idle_start(m, r, g, label),
        alarm::GOAL_INVESTIGATE if r.rec.object == 0 && r.rec.point != 0 => investigate_start(m, b.leash(), r, g, label),
        alert::GOAL_ALERT if r.rec.object == 0 => alert_start(m, r, g, label),
        GOAL_HOME_POINT_SET => {
            let leash = b.home_point_set(r.rec.point, r.point, r.rec.timeout, g.as_deref());
            if log {
                let place = m.position.xz();
                println!("t={now:.2} brain {label}: GOAL_HOME_POINT_SET ({}): {}", r.by, match (r.point, leash.at) {
                    (Some(p), Some(h)) => format!("its home the point h_{:08x} ({:.1}, {:.1}, {:.1}), {} m across and {} m high{}, the leash on (0x36dde: \
                                                   FUN_00023630 passes with bit 1 just cleared, no EVT_RETURN_HOME); it stands {:.2} m from it", r.rec.point,
                                                  p.x, p.y, p.z, leash.radius, leash.height,
                                                  if r.rec.timeout > 0.0 { format!(" (max({}, {HOME_LEAST}))", r.rec.timeout) } else { " (its radii kept)".into() },
                                                  place.distance(h.xz())),
                    _ => format!("its point h_{:08x} isn't on the level: a null home, the leash off", r.rec.point),
                });
            }
            true
        }
        GOAL_HOME_POINT_CLEAR => {
            b.home_point_clear();
            if log {
                println!("t={now:.2} brain {label}: GOAL_HOME_POINT_CLEAR ({}): no home, its radii {HOME_CLEARED} (0x36e40)", r.by);
            }
            true
        }
        GOAL_DORMANT_CHECK_DISABLE | GOAL_DORMANT_CHECK_ENABLE => {
            if log {
                println!("t={now:.2} brain {label}: {} ({}) starts: the dormancy check {} (brain+0x794's +0xc), which the demo doesn't have (#660): nothing \
                          to switch", goal_name(r.rec.goal), r.by, if r.rec.goal == GOAL_DORMANT_CHECK_DISABLE { "off" } else { "on" });
            }
            true
        }
        goal => {
            if log {
                let why = match goal {
                    goals::GOAL_ATTACK | goals::GOAL_ATTACK_VARY | alert::GOAL_ALERT => " (with a record object, a target of its own: not run by the demo, #235)",
                    GOAL_IDLE => " (with no point: not run by the demo, #235)",
                    alarm::GOAL_INVESTIGATE => " (with a record object or no point: no record of the data has either; not run by the demo)",
                    _ => "",
                };
                println!("t={now:.2} brain {label}: {goal} {} ({}{}){why} isn't run by the demo: taken as refused, popped", goal_name(goal), r.by,
                         r.point.map_or(String::new(), |p| format!(", at ({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)));
            }
            false
        }
    }
}

/// GOAL_ATTACK's start (FUN_0002e490) or ATTACK_VARY's (FUN_0002c9d0) for the record `r`, one of the ai-trigger's with no
/// record object (see the module notes): the route reset (FUN_0004e8f0), approach (or state) 3 for its +0x88 bit 13
/// (0x2e601-0x2e615), and with a world point a route to it (FUN_000416a0 / FUN_00041660, then FUN_00025730(route, 1,
/// 0)). With none found the route is reset again and the approach stays 3, so it stands there, never arriving (its
/// timeout counted from the push only, `Record::counting`). Never refused. (Its call for help and ATTACK's line
/// 0f79cae7 want a record object or aren't said by the demo, #36.)
fn attack_start(m: &mut Player, r: &Record, g: Option<&mut Graph>, label: &str) -> bool {
    let name = goal_name(r.rec.goal);
    let why = match g {
        Some(g) => {
            routes::stop(m, g);
            match (r.rec.point != 0).then(|| g.find(r.rec.point)).flatten() {
                Some(p) => routes::plan(m, g, Dest::Point(p), name).err().map(|e| format!("no route to its point ({e:?})")),
                None if r.rec.point != 0 => Some(format!("its point h_{:08x} isn't one of the level's world points", r.rec.point)),
                None => Some("no point".to_string()),
            }
        }
        None => Some("no level points".to_string()),
    };
    if log_on() {
        match why {
            None => println!("t={:.2} brain {label}: {name} ({}) starts in {} 3 (the record's +0x88 bit 13): a route of {} entries to h_{:08x}{}, {:.1} m off; \
                              at a run (mode 3), {}", m.sim_time, r.by, if r.rec.goal == goals::GOAL_ATTACK { "approach" } else { "state" },
                             m.router.walker.as_ref().map_or(0, |w| w.entries.len()), r.rec.point,
                             r.point.map_or(String::new(), |p| format!(" ({:.1}, {:.1})", p.x, p.z)), r.point.map_or(0.0, |p| p.xz().distance(m.position.xz())),
                             if r.rec.goal == goals::GOAL_ATTACK { "held to the pace level; looks at and fires at the brain's target" } else { "at once; holds fire" }),
            Some(why) => println!("t={:.2} brain {label}: {name} ({}) starts in {} 3: {why}: it stands, never arriving", m.sim_time, r.by,
                                  if r.rec.goal == goals::GOAL_ATTACK { "approach" } else { "state" }),
        }
    }
    true
}

/// GOAL_IDLE's start (0x272f0) at the record `r`'s point: a route to it (FUN_000416a0 into brain+0x930, FUN_00025730(route,
/// 1, 0)) and state 0; none found, refused (0x27452). (A record with h_ebbd515f, bit 2, and a point with +0x28 bit 0 is
/// refused too: no record of the data has both.) Whether it took.
fn idle_start(m: &mut Player, r: &Record, g: Option<&mut Graph>, label: &str) -> bool {
    let why = match g {
        Some(g) => match g.find(r.rec.point) {
            Some(p) => routes::plan(m, g, Dest::Point(p), "GOAL_IDLE").err().map(|e| format!("no route to its point ({e:?})")),
            None => Some(format!("its point h_{:08x} isn't one of the level's world points", r.rec.point)),
        },
        None => Some("no level points".to_string()),
    };
    if log_on() {
        match &why {
            None => println!("t={:.2} brain {label}: GOAL_IDLE ({}) starts: a route of {} entries to h_{:08x}{}, {:.1} m off, at its move mode {} (brain+0x460); \
                              it stands there after", m.sim_time, r.by, m.router.walker.as_ref().map_or(0, |w| w.entries.len()), r.rec.point,
                             r.point.map_or(String::new(), |p| format!(" ({:.1}, {:.1})", p.x, p.z)), r.point.map_or(0.0, |p| p.xz().distance(m.position.xz())),
                             m.goals.script.locomotion),
            Some(why) => println!("t={:.2} brain {label}: GOAL_IDLE ({}) refused: {why} (0x27452)", m.sim_time, r.by),
        }
    }
    why.is_none()
}

/// GOAL_INVESTIGATE's start (0x32890) for the record `r`, an ai-trigger's at a world point with no object (#655; the data's seven:
/// e05's six, m14_a's h_e17f409e): play_alarm.rs `scripted_start` with the point's node, the brain's home area `leash` testing it
/// (FUN_00023630 at 0x328c4), GUARD's turn under 80 m, else CLOSE's route (a scripted record has no event copy: 655-code-answers
/// §1c). The goal kept in the record (`Record::investigate`). Whether it took.
fn investigate_start(m: &mut Player, leash: goals::Leash, r: &Record, g: Option<&mut Graph>, label: &str) -> bool {
    let started = match g {
        Some(g) => match g.find(r.rec.point) {
            Some(p) => alarm::scripted_start(m, g, &leash, p, label),
            None => Err(format!("its point h_{:08x} isn't one of the level's world points", r.rec.point)),
        },
        None => Err("no level points".to_string()),
    };
    let log = log_on();
    match started {
        Ok(goal) => {
            if log {
                println!("t={:.2} brain {label}: GOAL_INVESTIGATE ({}) starts at h_{:08x}{}, {:.1} m off: it {} (at mode 3, holder+0x5f8; a route of {} \
                          entries)", m.sim_time, r.by, r.rec.point, r.point.map_or(String::new(), |p| format!(" ({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)),
                         r.point.map_or(0.0, |p| p.distance(m.position)), goal.doing(), m.router.walker.as_ref().map_or(0, |w| w.entries.len()));
            }
            if let Some(top) = m.goals.script.goals.last_mut() {
                top.investigate = Some(goal);
            }
            true
        }
        Err(why) => {
            if log {
                println!("t={:.2} brain {label}: GOAL_INVESTIGATE ({}) refused: {why}", m.sim_time, r.by);
            }
            false
        }
    }
}

/// GOAL_ALERT's start (0x2bc90) for the record `r`, an ai-trigger's with no object (#655; e16's six): play_alert.rs
/// `scripted_start` at the record's world point, or, for a record with none (or one not on the level: +0x14 null), the alert
/// point search. Whether it took.
fn alert_start(m: &mut Player, r: &Record, g: Option<&mut Graph>, label: &str) -> bool {
    let started = match g {
        Some(g) => match r.point.map(|_| g.find(r.rec.point)) {
            Some(Some(p)) => alert::scripted_start(m, g, Some(p), label),
            Some(None) => Err(format!("its point h_{:08x} isn't one of the level's world points", r.rec.point)),
            None => alert::scripted_start(m, g, None, label),
        },
        None => Err("no level points".to_string()),
    };
    if let Err(why) = &started {
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_ALERT ({}) refused: {why}", m.sim_time, r.by);
        }
    }
    started.is_ok()
}

/// One frame of a scripted GOAL_INVESTIGATE (play_alarm.rs `scripted_update`, over the level's points `g`): its turn when it has
/// one, then CLOSE's run to the point at mode 3, done at the route's end (the record popped, its end resetting the route). It
/// holds fire, the gun down, and writes no look (0x32b90 only walks and moves), as the brain's own INVESTIGATE does in `think`.
fn investigate_update(m: &mut Player, g: Option<&mut Graph>, label: &str, dt: f32) -> (goals::Status, Busy) {
    let goal = m.goals.script.goals.last_mut().and_then(|r| r.investigate.take());
    let (Some(mut goal), Some(g)) = (goal, g) else { return (goals::Status::Refused, Busy::default()) };
    let status = alarm::scripted_update(m, g, &mut goal, label, dt);
    if status == goals::Status::Running {
        if let Some(r) = m.goals.script.goals.last_mut() {
            r.investigate = Some(goal);
        }
    }
    (status, Busy::default())
}

/// One frame of the record on top: GUTTERBALL's update (0x37330), the pound's run (0x374b0), a walk to the record's point
/// (`walk_update`, over the level's points `g`, `target` the brain's for GOAL_ATTACK), INVESTIGATE's (`investigate_update`),
/// ALERT's with no record object (done at once: play_alert.rs `scripted_update`), or an instant goal's (HOME_POINT_SET's
/// 0x2814e0 and the generic one: done). What it came to, and what `think` makes of a frame it runs.
fn update(m: &mut Player, g: Option<&mut Graph>, kits: &[grenade::GrenadeKit], target: &Target, label: &str, dt: f32) -> (goals::Status, Busy) {
    let Some(goal) = m.goals.script.goals.last().map(|r| r.rec.goal) else { return (goals::Status::Done, Busy::default()) };
    match goal {
        GOAL_ATTACK_SM_GUTTERBALL => (gutter_update(m, kits, label, dt), Busy::default()),
        special_goals::GOAL_ATTACK_SM_GROUNDSHAKE => {
            // The pound's run (0x374b0) asks no mode of FUN_0004d970, so the pace record keeps its level
            // (#431's `stand_unasked`; #428/#431 reviews).
            goals::stand_unasked(m);
            if special_goals::pound_busy(m) {
                (goals::Status::Running, Busy { aim: !skills::holds_still(m), ..Default::default() })
            } else {
                (goals::Status::Done, Busy::default())
            }
        }
        goal if walks(goal) => walk_update(m, g, goal, target, label, dt),
        alarm::GOAL_INVESTIGATE => investigate_update(m, g, label, dt),
        alert::GOAL_ALERT => (alert::scripted_update(m, label), Busy::default()),
        _ => (goals::Status::Done, Busy::default()),
    }
}

/// One frame of GOAL_ATTACK (FUN_0002e9c0), ATTACK_VARY (FUN_0002d710) or IDLE (FUN_000279d0), `goal`, walking to the
/// record's point over the level's points `g` (see the module notes). On the route: the walk at 2 m (FUN_00026d80, a
/// point's own radius over 0 instead), ATTACK at a run held to the pace level and slowed near the end (FUN_0004d970(..,
/// 3, 1, 1)), ATTACK_VARY at a run at once (.., 3, 0, 0), IDLE at brain+0x460 (.., 0, 1, 1); at its end the record's
/// +0x88 bit 1 (its timeout counted from then) and a stand. After it ATTACK and IDLE stand (a mode-1 move), ATTACK_VARY
/// fails (no record object). With no route to walk ATTACK and ATTACK_VARY stand (mode 3 asked with no direction is
/// FUN_0004d970's stand) and IDLE asks nothing (FUN_0017c5a0 0: `stand_unasked`). GOAL_ATTACK has its look on the brain's
/// target (`target`) across, the gun raised, and fires at it within ATTACK_ANGLE of the look (FUN_00024f80 at 0x2efce,
/// on the route and standing); the others hold fire, the gun down. Standing (approach 2), GOAL_ATTACK's update top
/// (0x2eaf4-0x2eb47) tests the target against the held gun's reach (FUN_00023d00, `vary::beyond_reach`) every frame:
/// beyond it, it goes after the target (approach 1, `goals::scripted_approach`: no look, no fire, back to approach 2
/// within its stop) when FUN_00023ee0 lets it (`goals::approachable`), else it posts EVT_DEBUG1 (93, `hide::post`) and
/// fails (0x2edc0). On the route (approach 3) and on the chase (1) that test isn't made.
fn walk_update(m: &mut Player, g: Option<&mut Graph>, goal: i64, target: &Target, label: &str, dt: f32) -> (goals::Status, Busy) {
    let Some(top) = m.goals.script.goals.last().cloned() else { return (goals::Status::Done, Busy::default()) };
    let mut g = g;
    // (GOAL_ATTACK's target: the brain's own, FUN_00049c60 / FUN_00049ca0, which its record with no object takes)
    let foe = target.foe.filter(|_| goal == goals::GOAL_ATTACK);
    let mut walk = top.walk;
    if goal == goals::GOAL_ATTACK {
        goals::tick_unreachable(m, dt);
        // the update's top (0x2eaf4-0x2eb47): standing, a target beyond the held gun's reach (FUN_00023d00 at 0x2eafb)
        // sends it after the target, approach 1 with the re-plan flags (0x2eb20-0x2eb47), when FUN_00023ee0 lets it
        // (0x2eb0f); else EVT_DEBUG1 (93) is posted and the update fails (0x2edc0-0x2edf0)
        if let Some(f) = foe.filter(|_| walk == Walk::There) {
            if let Some((apart, reach)) = vary::beyond_reach(m, f.hips) {
                if !goals::approachable(m) {
                    hide::post(m, f.who, f.hips, "a scripted GOAL_ATTACK's update (0x2edc0)", label);
                    if log_on() {
                        println!("t={:.2} brain {label}: GOAL_ATTACK ({}) fails: its target {apart:.1} m off, beyond its gun's reach {reach:.1} m, \
                                  unreachable (FUN_00023ee0)", m.sim_time, top.by);
                    }
                    return (goals::Status::Refused, Busy::default());
                }
                if log_on() {
                    println!("t={:.2} brain {label}: GOAL_ATTACK ({}): its target {apart:.1} m off, beyond its gun's reach {reach:.1} m: goes after it \
                              (approach 1, 0x2eb20)", m.sim_time, top.by);
                }
                goals::chase_begin(m);
                walk = Walk::Chase;
                if let Some(r) = m.goals.script.goals.last_mut() {
                    r.walk = Walk::Chase;
                }
            }
        }
        if walk == Walk::Chase {
            // (approach 1 with no target: the update fails, 0x2ebdd-0x2ebdf; the demo's too with no level points to route over)
            let (Some(f), Some(gr)) = (foe, g.as_deref_mut()) else {
                if log_on() {
                    println!("t={:.2} brain {label}: GOAL_ATTACK ({}) fails: its chase has no target (approach 1)", m.sim_time, top.by);
                }
                return (goals::Status::Refused, Busy::default());
            };
            match goals::scripted_approach(m, gr, &f, target.standoff, target.near, label, dt) {
                goals::Chase::Walks { ended } => {
                    if ended {
                        // (its route's end: +0x88 bit 1, 0x2f106; the stop point cleared, and the next frame plans again)
                        if let Some(r) = m.goals.script.goals.last_mut() {
                            r.counting = true;
                        }
                    }
                    // (holding fire, the gun raised, the aim the way it goes: `fight`'s approach)
                    return (goals::Status::Running, Busy { aim: !skills::holds_still(m), ..Default::default() });
                }
                goals::Chase::There => {
                    walk = Walk::There;
                    if let Some(r) = m.goals.script.goals.last_mut() {
                        r.walk = Walk::There;
                    }
                }
                goals::Chase::Failed => return (goals::Status::Refused, Busy::default()),
            }
        }
    }
    // GOAL_ATTACK's look (brain+0x488, the way to the target with its height zeroed, FUN_0001fd40) and its attack check
    let look = foe.map(|f| Vec3::new(f.hips.x - m.position.x, 0.0, f.hips.z - m.position.z)).filter(|l| l.length_squared() > 1e-6)
        .map(Vec3::normalize);
    let busy = Busy {
        aim: look.is_some(),
        face: look.map(|l| (-l.x).atan2(-l.z)),
        fire: look.and_then(|l| target.fire.filter(|t| vary::within(l, m.position, *t, ATTACK_ANGLE))),
    };
    if walk == Walk::There {
        goals::stand(m);
        if goal == goals::GOAL_ATTACK_VARY {
            // (state 2 with no record object: the update fails, 0x2d7a4-0x2d7ae)
            return (goals::Status::Refused, Busy::default());
        }
        return (goals::Status::Running, busy);
    }
    let Some(g) = g.filter(|_| m.router.walker.is_some()) else {
        if goal == GOAL_IDLE {
            goals::stand_unasked(m);
        } else {
            goals::stand(m);
        }
        return (goals::Status::Running, busy);
    };
    let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
    if !s.walking {
        // (the route's end: +0x88 bit 1, then ATTACK's approach 2 (0x2ee8f-0x2eeb1), ATTACK_VARY's state 2, IDLE's stand
        // along its facing and state 3)
        if let Some(r) = m.goals.script.goals.last_mut() {
            r.counting = true;
            r.walk = Walk::There;
        }
        if log_on() {
            println!("t={:.2} brain {label}: {} ({}) at its route's end{}: its timeout {} (+0x88 bit 1); it stands", m.sim_time, goal_name(goal), top.by,
                     at_point(m, &top), if top.left >= 0.0 { format!("counted from now, {:.2} s left", top.left) } else { "none".to_string() });
        }
        goals::stand(m);
        if goal == goals::GOAL_ATTACK_VARY {
            // (no look, no fire: its stand this frame, its failure the next)
            return (goals::Status::Running, Busy::default());
        }
        return (goals::Status::Running, busy);
    }
    let mv = match goal {
        goals::GOAL_ATTACK_VARY => Move { mode: ATTACK_RUN, clamp: false, near: false },
        GOAL_IDLE => Move::held(m.goals.script.locomotion as i32),
        _ => Move::held(ATTACK_RUN),
    };
    match look {
        Some(l) => goals::go_facing(m, Some(&*g), s.target, mv, Some(m.position + l * LOOK_AHEAD), true, dt),
        None => goals::go(m, Some(&*g), s.target, mv, false, dt),
    }
    (goals::Status::Running, busy)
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
                 left: timeout, counting: !untimed, walk: Walk::Route, investigate: None, timer: None, unlocked: false, seen: None }
    }

    /// The numbers of the goal (the GOAL_ table 0x3bcbb4: 115) and its item (FUN_000356b0's 4 and 3), the
    /// timer (1.0 at 0x37414) and the step's frame floor (FLT_EPSILON at 0x3a4ffc); #655's goals and constants
    /// (0x40800000, 0x4b18967f, 0x41c80000, brain+0x460's 3 at 0x175c4).
    #[test]
    fn the_numbers_are_the_games() {
        assert_eq!(GOAL_ATTACK_SM_GUTTERBALL, 115);
        assert_eq!((ROLLER_GROUP, ROLLER_INDEX), (3, 4));
        assert_eq!(GUTTER_TIMER, 1.0);
        assert_eq!(COUNTED_DT, f32::EPSILON);
        assert_eq!((GOAL_IDLE, goals::GOAL_ATTACK, goals::GOAL_ATTACK_VARY), (1, 7, 8));
        assert_eq!((GOAL_HOME_POINT_SET, GOAL_HOME_POINT_CLEAR, GOAL_DORMANT_CHECK_DISABLE, GOAL_DORMANT_CHECK_ENABLE), (128, 129, 130, 131));
        assert_eq!(HOME_LEAST, f32::from_bits(0x4080_0000));
        assert_eq!(HOME_CLEARED, f32::from_bits(0x4b18_967f));
        assert_eq!(ATTACK_ANGLE, f32::from_bits(0x41c8_0000));
        assert_eq!((ATTACK_RUN, LOCOMOTION_INIT), (3, 3));
        assert_eq!(Stack::default().locomotion, 3, "brain+0x460 before any trigger's");
    }

    /// GOAL_HOME_POINT_SET (0x36cd0): the point the home, the radii max(t, 4) for a timeout over 0 (m01_a's 5: take02's 5.00 /
    /// 5.00) and kept for none, the leash on round it wherever the character stands (FUN_00023630 passes with the bit just
    /// cleared), off for a null home; HOME_POINT_CLEAR (0x36e40): no home, 9999999.
    #[test]
    fn home_point_set_and_clear() {
        let mut leash = goals::Leash { on: false, at: None, radius: 100.0, height: 20.0 };
        let p = Vec3::new(69.73, 105.2, -28.9);
        home_set(&mut leash, Some(p), 5.0);
        assert_eq!((leash.on, leash.at, leash.radius, leash.height), (true, Some(p), 5.0, 5.0));
        assert!(!leash.inside(p + Vec3::new(6.0, 0.0, 0.0)), "outside the new area: the sense step's EVT_PAST_HOME_AREA, no post here");
        home_set(&mut leash, Some(p), 1.0);
        assert_eq!((leash.radius, leash.height), (4.0, 4.0), "e34's t 1: at least 4");
        home_set(&mut leash, Some(p), -1.0);
        assert_eq!((leash.radius, leash.height), (4.0, 4.0), "no timeout: the radii kept");
        home_set(&mut leash, None, 5.0);
        assert!(!leash.on && leash.at.is_none(), "a null home: bit 1 left clear");
        home_clear(&mut leash);
        assert_eq!((leash.at, leash.radius, leash.height), (None, HOME_CLEARED, HOME_CLEARED));
        assert!(leash.inside(Vec3::splat(1e4)), "no home: inside anywhere");
    }

    /// A record with h_f1ab4905 isn't counted until its walk ends (+0x88 bit 1 set at the route's end): m01_a's GOAL_ATTACK t 1
    /// stands on until it arrives, then lasts 1 s more (GOAL_FINISHED at the timeout); one without counts from the push.
    #[test]
    fn a_walks_timeout_counts_from_its_end() {
        let mut u = Player::new(3);
        let mut b = brain::Brain::bare(false);
        let dt = 0.25;
        u.goals.script.goals.push(Record { started: true, ..record(goals::GOAL_ATTACK, 1.0, true, 1) });
        for _ in 0..8 {
            assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), dt).is_some(), "on its way (no route here): not counted");
        }
        let r = u.goals.script.goals.last_mut().unwrap();
        (r.walk, r.counting) = (Walk::There, true);
        for _ in 0..4 {
            assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), dt).is_some(), "arrived: 1 s to stand");
        }
        assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), dt).is_none(), "the timeout under 0: popped");
        // (counted from the push without h_f1ab4905)
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { started: true, ..record(goals::GOAL_ATTACK, 1.0, false, 1) });
        for _ in 0..4 {
            assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), dt).is_some());
        }
        assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), dt).is_none());
    }

    /// ATTACK_VARY at a point with no record object fails on the update after its arrival (0x2d7a4-0x2d7ae: state 2, no
    /// object), so the records under it (HOME_POINT_SET, DORMANT_CHECK_DISABLE: instant) follow in the same step and the stack
    /// empties; GOAL_IDLE at its point stands on.
    #[test]
    fn attack_vary_fails_after_its_arrival_and_idle_stands_on() {
        let mut u = Player::new(3);
        let mut b = brain::Brain::bare(false);
        u.goals.script.goals.push(record(GOAL_DORMANT_CHECK_DISABLE, -1.0, false, 3));
        u.goals.script.goals.push(record(GOAL_HOME_POINT_SET, 5.0, false, 2));
        u.goals.script.goals.push(Record { started: true, walk: Walk::There, counting: true, ..record(goals::GOAL_ATTACK_VARY, 1.0, true, 1) });
        assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), 0.05).is_none(), "failed, and the two instant ones popped as they started");
        assert!(u.goals.script.goals.is_empty());
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { started: true, walk: Walk::There, counting: true, ..record(GOAL_IDLE, -1.0, true, 1) });
        for _ in 0..100 {
            assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), 0.5).is_some(), "no timeout: it never ends by itself");
        }
    }

    /// e13's IDLE walks (a timeout of 0.01 with h_f1ab4905, 655-code-answers §5.2) and the stuck handling (FUN_000426b0): a detour
    /// that ends the route (FUN_00042280, route+0x20: its next entry the last) is IDLE's arrival at its next update (FUN_00026d80
    /// returns 0), so +0x88 bit 1 is set and the 0.01 s runs out a step later; the stuck handling's ATTACK_GUARD pushed over the
    /// walk (FUN_00042620) has the brain's own goals run its time, the record waiting under it uncounted, and the record starts
    /// again after it, its route planned anew.
    #[test]
    fn idle_walk_and_the_stuck_handling() {
        use bf_viewer::bf::level::WorldPoint;
        let point = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                                                                   links: links.to_vec(), state: nav::VALID, cover: None };
        let mut g = Graph::new(&[point(1, 0.0, &[2]), point(2, 10.0, &[1, 3]), point(3, 20.0, &[2])]);
        let mut b = brain::Brain::bare(false);
        let idle = || Record { point: Some(Vec3::new(20.0, 0.0, 0.0)), rec: ScriptedGoal { goal: GOAL_IDLE, timeout: 0.01, untimed: true, point: 3, ..Default::default() },
                               ..record(GOAL_IDLE, 0.01, true, 1) };
        let fresh = || {
            let mut u = Player::new(3);
            u.position = Vec3::new(0.5, 0.0, 0.0);
            u.router.own.point = Some(0);
            u.goals.script.goals.push(idle());
            u
        };
        let mut u = fresh();
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some());
        assert!(u.router.walking() && u.goals.script.goals.last().is_some_and(|r| !r.counting), "on its way: not counted");
        // the detour stuck short of the entry before the last: the route done, the walk over
        u.router.walker.as_mut().unwrap().done = true;
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some(), "it stands");
        assert!(u.goals.script.goals.last().is_some_and(|r| r.counting && r.walk == Walk::There), "+0x88 bit 1: counted from now");
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_none(), "0.01 s out: popped");
        assert!(u.goals.script.goals.is_empty());
        // the stuck handling's ATTACK_GUARD over the walk (`routes::stuck` drops the route with the push)
        let mut u = fresh();
        run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).unwrap();
        goals::set_stuck_guard(&mut u, 6.0);
        u.router.drop_route(&mut g);
        for _ in 0..10 {
            assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_none(), "the guard runs: the brain's own goals");
        }
        assert!(u.goals.script.goals.last().is_some_and(|r| !r.started && !r.counting && r.left == 0.01), "waiting under it, uncounted");
        goals::set_stuck_guard(&mut u, 0.0);
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some(), "the guard over: it starts again");
        assert!(u.router.walking() && u.goals.script.goals.last().is_some_and(|r| r.started && !r.counting));
    }

    /// A push while the stuck handling's ATTACK_GUARD runs (#655's third review): FUN_00203830 puts the list on top of the guard's
    /// record and starts its first record at once (0x2040ea), so the list runs at the brain's next step while the guard's time
    /// waits under it, uncounted; when the list is popped the guard runs the rest of its time over the record under it, which
    /// starts again after it. Over the brain's own goals alone it comes back the same way, the stack empty. FUN_00039980
    /// (h_ed64ffe3's pop) pops a running guard before it tests the record under it, and a covered one as its pops reach it;
    /// FUN_00039f00 takes a covered one with the rest.
    #[test]
    fn a_push_over_the_stuck_guard() {
        let mut b = brain::Brain::bare(false);
        let dt = 0.25;
        // (an ATTACK with no timeout and no level points: it starts again with no route and stands)
        let under = || Record { started: true, walk: Walk::There, ..record(goals::GOAL_ATTACK, -1.0, false, 1) };
        let step = |u: &mut Player, b: &mut brain::Brain| run(u, b, None, &[], &default_table, Target::default(), dt);
        let mut u = Player::new(3);
        u.goals.script.goals.push(under());
        goals::set_stuck_guard(&mut u, 6.0);
        assert!(step(&mut u, &mut b).is_none(), "the guard runs over the record");
        // (the brain's own goals count the guard's time: 2 s of it gone)
        goals::set_stuck_guard(&mut u, 4.0);
        cover_guard(&mut u, "test", "test");
        u.goals.script.goals.push(record(goals::GOAL_ATTACK, 1.0, false, 1));
        assert!(!goals::stuck_guarding(&u), "covered: no guard runs");
        for _ in 0..4 {
            assert!(step(&mut u, &mut b).is_some(), "the list runs at once, the guard under it");
        }
        assert!(u.goals.script.goals.len() == 2 && u.goals.script.goals.last().is_some_and(|r| r.started && r.left < 0.01));
        assert!(step(&mut u, &mut b).is_none(), "its 1 s out: popped, the guard on top again");
        assert_eq!(goals::stuck_guard_left(&u), 4.0, "with the time it had left");
        assert!(u.goals.script.goals.len() == 1 && u.goals.script.goals.last().is_some_and(|r| !r.started), "the record waits under it");
        assert!(step(&mut u, &mut b).is_none(), "the guard runs");
        goals::set_stuck_guard(&mut u, 0.0);
        assert!(step(&mut u, &mut b).is_some(), "the guard over: the record starts again");
        assert!(u.goals.script.goals.last().is_some_and(|r| r.started));
        // over the brain's own goals: the list runs, then the guard again, the stack empty
        let mut u = Player::new(3);
        goals::set_stuck_guard(&mut u, 3.0);
        cover_guard(&mut u, "test", "test");
        u.goals.script.goals.push(record(goals::GOAL_ATTACK, 0.5, false, 1));
        assert!(step(&mut u, &mut b).is_some() && step(&mut u, &mut b).is_some());
        assert!(step(&mut u, &mut b).is_none() && u.goals.script.goals.is_empty());
        assert_eq!(goals::stuck_guard_left(&u), 3.0, "the guard back over the brain's own goals");
        // h_ed64ffe3's pop: a running guard goes first, the unlocked record under it stays and starts again
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { unlocked: true, ..under() });
        goals::set_stuck_guard(&mut u, 6.0);
        assert!(step(&mut u, &mut b).is_none());
        assert_eq!(pop_unlocked(&mut u), Some(goals::GOAL_ATTACK));
        assert!(!goals::stuck_guarding(&u) && u.goals.script.goals.last().is_some_and(|r| !r.unlocked));
        assert!(step(&mut u, &mut b).is_some(), "the record starts again");
        // ... and a covered one as the pops reach it
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { unlocked: true, ..under() });
        goals::set_stuck_guard(&mut u, 6.0);
        cover_guard(&mut u, "test", "test");
        u.goals.script.goals.push(record(goals::GOAL_ATTACK, 1.0, false, 1));
        assert_eq!(pop_unlocked(&mut u), Some(goals::GOAL_ATTACK));
        assert!(u.goals.script.goals.len() == 1 && u.goals.script.covered_guards.is_empty());
        assert!(step(&mut u, &mut b).is_some() && !goals::stuck_guarding(&u), "no guard comes back");
        // h_e4d873b1's pop to the bottom takes a covered one with the rest
        let mut u = Player::new(3);
        goals::set_stuck_guard(&mut u, 6.0);
        cover_guard(&mut u, "test", "test");
        u.goals.script.goals.push(record(goals::GOAL_ATTACK, 1.0, false, 1));
        pop_to_bottom(&mut u);
        assert!(u.goals.script.covered_guards.is_empty() && !goals::stuck_guarding(&u));
    }

    /// The brain's target as `think` hands it: standing at `at` (its own point the level point `point`, its hips 1 m up), the
    /// attack check passing when `fire`, the stand-off 10 m and the near bound 2 m (the stop 8 m short of it).
    fn target_at(at: Vec3, point: Option<u32>, fire: bool) -> Target {
        let hips = at + Vec3::Y;
        let foe = goals::Foe { who: Who::Squad(0), at, point, hips, blocked: 0.0, human: false };
        Target { foe: Some(foe), fire: fire.then_some(hips), standoff: 10.0, near: 2.0 }
    }

    /// GOAL_ATTACK with a target looks at it and fires at its hips when the attack check would (the look on it, so within
    /// 25 degrees), the gun up; with none it holds fire, the gun down. ATTACK_VARY and IDLE never fire.
    #[test]
    fn attack_fires_at_the_brains_target_and_the_others_dont() {
        let mut u = Player::new(3);
        let mut b = brain::Brain::bare(false);
        u.goals.script.goals.push(Record { started: true, walk: Walk::There, counting: true, ..record(goals::GOAL_ATTACK, 1.0, true, 1) });
        let at = u.position + Vec3::new(10.0, 0.0, 0.0);
        let hips = at + Vec3::Y;
        let busy = run(&mut u, &mut b, None, &[], &default_table, target_at(at, None, true), 0.05).unwrap();
        assert!(busy.aim && busy.fire == Some(hips));
        assert!(busy.face.is_some_and(|f| (f - (-1.0f32).atan2(0.0)).abs() < 1e-4), "faces +x: {:?}", busy.face);
        let busy = run(&mut u, &mut b, None, &[], &default_table, target_at(at, None, false), 0.05).unwrap();
        assert!(busy.aim && busy.fire.is_none(), "unseen: the gun up, no round");
        let busy = run(&mut u, &mut b, None, &[], &default_table, Target::default(), 0.05).unwrap();
        assert_eq!(busy, Busy::default());
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { started: true, walk: Walk::There, counting: true, ..record(GOAL_IDLE, -1.0, true, 1) });
        let busy = run(&mut u, &mut b, None, &[], &default_table, target_at(at, None, true), 0.05).unwrap();
        assert_eq!(busy, Busy::default(), "IDLE never calls the attack check");
    }

    /// GOAL_ATTACK standing at its point (approach 2) tests the brain's target against the held gun's reach at its update's top
    /// (FUN_00023d00 at 0x2eafb): within it, it stands and fires; beyond it and approachable (FUN_00023ee0), it goes after the
    /// target over the level's points (approach 1, 0x2eb20) holding fire, and stands and fires again within its stop (0x2ed9a);
    /// not approachable, it posts EVT_DEBUG1 (93) about it and fails (0x2edc0). No target, nothing of this: it stands on.
    #[test]
    fn attack_goes_after_a_target_beyond_its_reach() {
        use bf_viewer::bf::level::WorldPoint;
        let point = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                                                                   links: links.to_vec(), state: nav::VALID, cover: None };
        let mut g = Graph::new(&[point(1, 0.0, &[2]), point(2, 10.0, &[1, 3]), point(3, 20.0, &[2, 4]), point(4, 30.0, &[3])]);
        let mut b = brain::Brain::bare(false);
        let attack = || Record { started: true, walk: Walk::There, counting: true, ..record(goals::GOAL_ATTACK, 5.0, true, 1) };
        let mut u = Player::new(3);
        u.position = Vec3::new(0.5, 0.0, 0.0);
        u.router.own.point = Some(0);
        hide::set_test_reach(&mut u, Some(15.0));
        u.goals.script.goals.push(attack());
        let walk = |u: &Player| u.goals.script.goals.last().map(|r| r.walk);
        // within the reach (10 m): it stands and fires
        let busy = run(&mut u, &mut b, Some(&mut g), &[], &default_table, target_at(Vec3::new(10.5, 0.0, 0.0), Some(1), true), 0.05).unwrap();
        assert!(busy.fire.is_some() && walk(&u) == Some(Walk::There));
        // beyond it (29.5 m): after it, on a route to its own point, holding fire
        let far = target_at(Vec3::new(30.0, 0.0, 0.0), Some(3), true);
        let busy = run(&mut u, &mut b, Some(&mut g), &[], &default_table, far, 0.05).unwrap();
        assert_eq!(walk(&u), Some(Walk::Chase));
        assert!(busy.fire.is_none() && busy.face.is_none() && u.router.walking(), "{busy:?}");
        assert_eq!(u.router.walker.as_ref().and_then(|w| w.last()), Some(3));
        // within its stop (8 m): approach 2 again, the route reset; it fires
        u.position = Vec3::new(24.0, 0.0, 0.0);
        let busy = run(&mut u, &mut b, Some(&mut g), &[], &default_table, far, 0.05).unwrap();
        assert!(busy.fire.is_some() && walk(&u) == Some(Walk::There) && !u.router.walking());
        // the chase with its target gone fails (0x2ebdd-0x2ebdf)
        u.goals.script.goals.last_mut().unwrap().walk = Walk::Chase;
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_none());
        // beyond it and unreachable: EVT_DEBUG1 posted about it, the goal failed
        let mut u = Player::new(3);
        u.position = Vec3::new(0.5, 0.0, 0.0);
        hide::set_test_reach(&mut u, Some(15.0));
        u.goals.script.goals.push(attack());
        goals::mark_unreachable(&mut u);
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, far, 0.05).is_none());
        assert!(u.goals.script.goals.is_empty());
        assert_eq!(alarm::waiting(&u).iter().map(|w| w.0).collect::<Vec<_>>(), vec![hide::EVT_CANT_ATTACK]);
        // no target (m01_a's Starport guard): it stands on, whatever the reach
        let mut u = Player::new(3);
        hide::set_test_reach(&mut u, Some(15.0));
        u.goals.script.goals.push(attack());
        for _ in 0..40 {
            assert_eq!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05), Some(Busy::default()));
        }
        assert_eq!(walk(&u), Some(Walk::There));
        // a timeout in the middle of a chase: the record pops, and the chase's stop point goes with it (the AI update
        // zeroes brain+0x1b4 every step, 0x1b2c5-0x1b2d1), so the walks after it pace by their own routes
        let mut u = Player::new(3);
        u.position = Vec3::new(0.5, 0.0, 0.0);
        u.router.own.point = Some(0);
        hide::set_test_reach(&mut u, Some(15.0));
        u.goals.script.goals.push(attack());
        run(&mut u, &mut b, Some(&mut g), &[], &default_table, far, 0.05).unwrap();
        assert_eq!(walk(&u), Some(Walk::Chase));
        assert!(u.router.stop.is_some(), "the chase paces by its stop point");
        u.goals.script.goals.last_mut().unwrap().left = 0.01;
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, far, 0.05).is_none(), "timed out and popped");
        assert!(u.goals.script.goals.is_empty() && !u.router.walking());
        assert_eq!(u.router.stop, None, "no stop point left behind");
    }

    /// GOAL_INVESTIGATE at a point with no record object (e05's, #655): 80 m off or more GUARD's start has no turn for it (no event
    /// copy), so CLOSE's route to the point is walked, the gun down; a point outside the home area refuses it (FUN_00023630 at
    /// 0x328c4) and the next record starts in the same frame. GOAL_ALERT with no record object (e16's) posts EVT_ALARM_LONG_RANGE
    /// at 40 m about nothing at its start (0x2bea6) and is done at its first update (0x2bfdd-0x2bfed), the next record starting
    /// then; with no point of its own and no alert point within 80 m it is refused (0x2bde6), posting nothing.
    #[test]
    fn investigate_and_alert_with_no_record_object() {
        use bf_viewer::bf::level::WorldPoint;
        let point = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                                                                   links: links.to_vec(), state: nav::VALID, cover: None };
        let mut g = Graph::new(&[point(1, 0.0, &[2]), point(2, 40.0, &[1, 3]), point(3, 80.0, &[2, 4]), point(4, 120.0, &[3])]);
        let at = |goal: i64, name: u32| Record { point: (name != 0).then(|| Vec3::new((name - 1) as f32 * 40.0, 0.0, 0.0)),
                                                 rec: ScriptedGoal { goal, timeout: -1.0, point: name, ..Default::default() }, ..record(goal, -1.0, false, 1) };
        let fresh = || {
            let mut u = Player::new(3);
            u.position = Vec3::new(0.5, 0.0, 0.0);
            u.router.own.point = Some(0);
            u
        };
        // INVESTIGATE then IDLE at the point 119.5 m off: CLOSE's run to it
        let mut b = brain::Brain::bare(false);
        let mut u = fresh();
        u.goals.script.goals.push(at(GOAL_IDLE, 4));
        u.goals.script.goals.push(at(alarm::GOAL_INVESTIGATE, 4));
        assert_eq!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05), Some(Busy::default()), "the gun down, no fire");
        let top = u.goals.script.goals.last().unwrap();
        assert_eq!((top.rec.goal, top.investigate.as_ref().map(|i| i.doing())), (alarm::GOAL_INVESTIGATE, Some("runs to the point")));
        assert!(u.router.walking());
        assert_eq!(u.router.walker.as_ref().and_then(|w| w.last()), Some(3));
        // a home area 50 m across round the start: refused, IDLE starts at once
        b.home_point_set(0x99, Some(Vec3::ZERO), 50.0, None);
        let mut u = fresh();
        u.goals.script.goals.push(at(GOAL_IDLE, 4));
        u.goals.script.goals.push(at(alarm::GOAL_INVESTIGATE, 4));
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some());
        assert_eq!(u.goals.script.goals.iter().map(|r| (r.rec.goal, r.started)).collect::<Vec<_>>(), vec![(GOAL_IDLE, true)]);
        // ALERT on its own point, then ATTACK: the post, and ATTACK on its way in the same frame
        let mut b = brain::Brain::bare(false);
        let mut u = fresh();
        u.goals.script.goals.push(at(goals::GOAL_ATTACK, 4));
        u.goals.script.goals.push(at(alert::GOAL_ALERT, 1));
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some());
        assert_eq!(alarm::posted(&u), vec![(alarm::EVT_ALARM_LONG_RANGE, alarm::LONG_RADIUS, alarm::Subject::None)]);
        assert_eq!(u.goals.script.goals.iter().map(|r| (r.rec.goal, r.started)).collect::<Vec<_>>(), vec![(goals::GOAL_ATTACK, true)]);
        assert_eq!(u.router.walker.as_ref().and_then(|w| w.last()), Some(3));
        // ALERT with no point, and no alert point to find: refused, nothing posted
        let mut u = fresh();
        u.goals.script.goals.push(at(goals::GOAL_ATTACK, 4));
        u.goals.script.goals.push(at(alert::GOAL_ALERT, 0));
        assert!(run(&mut u, &mut b, Some(&mut g), &[], &default_table, Target::default(), 0.05).is_some());
        assert!(alarm::posted(&u).is_empty());
        assert_eq!(u.goals.script.goals.iter().map(|r| r.rec.goal).collect::<Vec<_>>(), vec![goals::GOAL_ATTACK]);
    }

    /// The goals the demo runs only in part are still refused: an ATTACK with a record object (a target of its own) and an
    /// IDLE with no point (#235); an IDLE at a point with no level points to route over is refused too (no route, 0x27452).
    #[test]
    fn the_rest_is_refused() {
        let mut u = Player::new(3);
        let mut b = brain::Brain::bare(false);
        let mut with_object = record(goals::GOAL_ATTACK, 3.0, false, 1);
        with_object.rec.object = 0x1234;
        u.goals.script.goals.push(with_object);
        u.goals.script.goals.push(record(GOAL_IDLE, 13.0, true, 1));
        assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), 0.05).is_none());
        assert!(u.goals.script.goals.is_empty());
        let mut u = Player::new(3);
        u.goals.script.goals.push(Record { point: Some(Vec3::ZERO), rec: ScriptedGoal { goal: GOAL_IDLE, timeout: 0.1, untimed: true, point: 0x99, ..Default::default() },
                                           ..record(GOAL_IDLE, 0.1, true, 1) });
        assert!(run(&mut u, &mut b, None, &[], &default_table, Target::default(), 0.05).is_none(), "no route: refused");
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
        pop(&mut u, None);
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
