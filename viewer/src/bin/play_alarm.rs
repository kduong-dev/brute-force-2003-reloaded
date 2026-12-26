//! Calling for help (#388, part F of #26; viewer/docs/brain/calling-for-help.md): what a level character's
//! brain tells the friends round it when it starts to fight or dies, and what a friend does with it. Every
//! function cited is in viewer/docs/code-map/ai.md, "AI"; the reading is todo/26-enemy-behaviour/leads.md §9,
//! corrected and completed from the asm (viewer/docs/brain/calling-for-help.md lists what changed). The footage
//! that shows it: todo/385-vary-stand take03 (an Ugly's DEBUG1 start at gt 18.835, the idle Ugly 4.1 m from it
//! going INVESTIGATE at gt 18.956 and back to DEBUG1 later, never three goals on its stack), todo/132-mutants
//! take08 (an idle Molotov Mutant 7.8 m and an Ugly 13.9 m from an attack start answer in the same sample; the
//! 9 m home areas refuse), todo/389-alert take01 (the breakpoint at 0x4d520, FUN_0004d520's walk of the friends,
//! hit with each post) and todo/387-hearing take04 (INVESTIGATE's turn, then PATH_TOWARD_HOME erasing it).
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
//!    target with a contact entry, and each start of the goal posts, so the goal's start run again (after
//!    PATH_TOWARD_HOME, a throw, the stuck handling's ATTACK_GUARD) posts again (`Goals::called`, play_goals.rs).
//!    Its subject (FUN_00023b20's object slot) is **the entry's +0x48: the target's own world point**, written
//!    when the entry is made, seen or not (FUN_00054810), and each time the target is seen (FUN_00054950 writes
//!    char+0x24c there), not the target: `note` keeps it. GOAL_ALERT (#389, play_alert.rs) posts through the same
//!    `post`: EVT_ALARM_LONG_RANGE (38, 40 m) at its start with the enemy as the contact (`long`), CLOSE_RANGE every
//!    3 s with the entry's point (`call`), and LONG_RANGE again at its end with a bare position (`Subject::Position`),
//!    which no listener can go to.
//!  - **EVT_FRIEND_DEATH_NOISE (86) at 15 m** is posted by a character's brain when it dies and its killer is a
//!    character (the handler's death case, 0x3e670: FUN_00012320(0x56) with the killer as the contact), from the
//!    dead character's position (`died`, play.rs `take_hit`).
//!  - **What a friend does** (`run`, the receiving half of the goal machine FUN_0003abe0 / FUN_0003b580 as far as
//!    these events go). The call joins the brain's event queue (`arrive`: a call about the same thing refreshes the
//!    one queued, FUN_000161b0) with its personality entry's priority and decay (`Queued`): `default`'s 37 at 14.3
//!    -> GOAL_INVESTIGATE, 38 at 14.1 -> GOAL_INVESTIGATE, 86 at 12 -> NOOP spawning USER9 (77: INVESTIGATE_GUARD
//!    at 99), USER1 (69: HIDE 1 : HIDE_SLOPPY 1 : INVESTIGATE_GUARD 0 at 15.1, with the quick goal ADD OBJ TO
//!    CONTACTS) and RETURN_HOME (31); the guards' h_0bb586cf line answers 37 and 38 at -1 (never: below
//!    EVT_BASE's 1), 86 with INVESTIGATE_GUARD at 15 and spawns USER1 and RETURN_HOME. EVT_DEBUG1 (93, 27 and the same
//!    one-shot decay: GOAL_HIDE, play_hide.rs, #453) comes from the brain's own attack goals through `hear`, and its HIDE
//!    and USER1's HIDE and HIDE_SLOPPY run in play_hide.rs, started here (`take`). The front of the queue is
//!    taken when nothing outranks it (`outrank`: GOAL_ALERT's 26, the fight's 18, PATH_TOWARD_HOME's 20.19, the base
//!    goal's 1, RETURN_HOME's 1.5, which the caller tells) nor holds the goal machine (a hit reaction, a dodge: the class
//!    0x30); **a call with the decay 86.86 that isn't the front when the AI
//!    step ends is removed** (FUN_0001b4b0's second pass), so a brain in a fight, or on its way home, never
//!    hears one, and USER1 of `default` is lost to USER9 above it. A draw whose goals all refuse drops the event.
//!  - **What a brain hears** (#387, play_hearing.rs) joins the same queue through `hear`: a gun's round
//!    (EVT_SOUND_WEAPON_FIRE, 48: `default`'s GOAL_INVESTIGATE at 13), a character's moves (EVT_SOUND_QUIET_UNIDENTIFIED,
//!    52: INVESTIGATE_GUARD at 9) and a grenade's blast (EVT_GRENADE_EXPLODED, 9: NOOP at 16.5, which learns the thrower
//!    and spawns EVT_USER0's GOAL_PURSUE, struck out here); a heard shot it holds as its queue's front makes the brain ask
//!    the line e36f9a08 at the delivery (the handler's 48 case, `heard_shot`).
//!  - **A goal that is outranked is erased, it doesn't wait** (`erase`): once an event's goal has started, FUN_0003b580
//!    calls FUN_00055c00 on the goal stack (0x3b71a-0x3b72d), which erases every record between the base goal and
//!    the new top (FUN_00055da0) except the one EVT_BASE drew, and nothing at all when the new top's record has
//!    +0x88 bits 13-14 or its class (FUN_000560c0's table) has bit 0x20. INVESTIGATE, INVESTIGATE_GUARD, ALERT and
//!    PATH_TOWARD_HOME are class 0, the attack goals 2, THROW_GRENADE 0x22 (it keeps what is under it), the
//!    dodges, stun and knockdown 0x30. So the fight's attack goal, or PATH_TOWARD_HOME, taking over a running
//!    INVESTIGATE ends it for good (it is not started again), and so does a higher event's goal. Its event stays in
//!    the queue, no longer its goal's (`disown`): a one-shot is then dropped by the decay pass, one without decay
//!    (USER9, the guards' 86 at 15) waits there to be drawn again. 385's take03 `_18` is INVESTIGATE with two goals
//!    on its stack and DEBUG1 with two after it, never three; 387's take04 INVESTIGATE, PATH_TOWARD_HOME, IDLE_VARY.
//!  - **GOAL_INVESTIGATE (11)** (start 0x32890, update FUN_00032980; `start`, `update`): its point is the event's
//!    object (the goal record's +0x14, which FUN_00058b60 fills from it: fixed for the goal's life), else the record's
//!    contact's own world point as it is at the call (FUN_000329f0, `point_of`); it is **refused when the point lies
//!    outside the brain's home area** (FUN_00023630 at 0x328c4: this goal's start only), then INVESTIGATE_GUARD's start
//!    (0x33ea0; `guard_turn`) is tried: it returns 1 when the brain has to **turn**, and INVESTIGATE_CLOSE's start
//!    (0x32aa0) otherwise: it asks FUN_000329f0 again (0x32ad5, no leash test) and plans a route to the point, which
//!    refuses the goal without one. The turn is set up by FUN_000339c0 / FUN_000337f0, which reset the goal's route
//!    (FUN_0004e8f0), store the horizontal way to the first point of the route (brain+0x664) with the cosine (0.98,
//!    brain+0x67c) and build a one-entry route to the place 10 m along that way from where the character stands,
//!    **once**; GOAL_TURN's update (0x33c80) steers toward it (FUN_0004d970 mode 2) and is done once **the aim frame**
//!    (0x10fbf0, char+0x5bc) is within acos 0.98 of the stored way (or at once when the steering's character push acts,
//!    0x33dad: a deathmatch bot's alone, #951): the AI update's FUN_00019ed0 turns that frame toward the steering at the view's rate and, the
//!    turn route being set, walks the character forward along it (#387, `update`: todo/387-hearing's turns of 161-173
//!    degrees in 1.18-1.29 s). It has **no time limit** (todo/387-hearing answers §3: `TURN_LIMIT` is the demo's own
//!    guard). Then CLOSE starts, the point asked
//!    again (a contact's own point as it has moved to meanwhile: `update`), and its update (0x32b90) walks the route at
//!    2 m at **mode 3, a run**, done at its end, never planned again. INVESTIGATE_GUARD (13) alone, where USER9 and the
//!    guards' death noise send it, is the turn.
//!  - **The scripted INVESTIGATE** (#655; `scripted_start`, `scripted_update`, run by play_ai_triggers.rs): a trigger's
//!    goal record with a point and no object (e05's six, m14_a's h_e17f409e: the campaign's all) takes the same start and
//!    update, its point the record's +0x14, its subject that point. Its point is a level point, so the leash test
//!    and GUARD's turn apply as for an event's; GUARD's turn is never set up 80 m or more off (FUN_000125b0 at
//!    0x34205, with no event to copy), so a far point goes straight to CLOSE's run (todo/234-npc-squads
//!    655-code-answers.md §1c). The trigger's stack pops it at the run's end; CLOSE's end (0x32b60) resets the route
//!    there and at an erase.
//!  - **Not modelled**: the look left and right (CT_LOOK_LEFT / RIGHT, GUARD's update states 0 and 1, which its start
//!    never leaves the state at: not reached as read), the bark
//!    e4e3a0db the alarm's case plays, the quick goal h_17b8a295's cautious idle (its 4 s of perception are #389's), the
//!    turn walk's speed factor by how far the facing
//!    is from the way (0x33dd8-0x33e2f: 0.6 under -0.6, 0.4 under 0, 0.2 under 0.7, else 0, stored at +0x860; todo/387's
//!    takes walk at 2.0-2.1 m/s throughout, so it isn't applied), a turn made standing (FUN_00033b00: a point with at most
//!    one link, or two opposed), the turn's end by the steering's character push, the goal that stays under a THROW or a
//!    dodge (class bit 0x20: nothing is erased under them, so an INVESTIGATE shot at while it runs would start again
//!    after EVT_SHOT_AT's dodge; the demo's INVESTIGATE runs on through a shot, `think` returns before the dodge), and the
//!    character's goal after it is done (nothing: the base goal's EVT_BASE draws again).
//!
//! Test hooks: `BF_ALARM_LOG=1` (or `BF_BRAIN_LOG=1`): each call with who it reached and who it didn't (and why:
//! hostile, no brain, too far, with the distances), what each friend does with it (the draw, its refusals, the
//! turn and the walk, the end); `BF_TEST_ALARM=<s>,<name>[,long|death|cant][;...]`: at s seconds the level character
//! whose brain is named `name` posts EVT_ALARM_CLOSE_RANGE with the controlled character's own world point as its
//! subject, as its attack goal's start would (`long`: EVT_ALARM_LONG_RANGE at 40 m; `death`: EVT_FRIEND_DEATH_NOISE
//! with the controlled character as its killer; `cant`: EVT_DEBUG1 (93, GOAL_HIDE's, play_hide.rs) about the controlled
//! character, to its own brain, as its attack goals post it for an unreachable target).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::nav::{self, Dest, Graph};
use bf_viewer::bf::personality::{EventEntry, QG_ADD_CONTACT, QG_CAUTIOUS};

use super::goals::{self, Move};
use super::*;

/// The events (the EVT_ name table 0x3bdb9c): EVT_ALARM_CLOSE_RANGE 37, EVT_ALARM_LONG_RANGE 38,
/// EVT_FRIEND_DEATH_NOISE 86, and the ones its entry spawns, EVT_USER1 69, EVT_USER9 77, EVT_RETURN_HOME 31.
pub const EVT_ALARM_CLOSE_RANGE: i64 = 37;
/// EVT_ALARM_LONG_RANGE (38): GOAL_ALERT's long-range shout, at `LONG_RADIUS` (#389).
pub const EVT_ALARM_LONG_RANGE: i64 = 38;
/// EVT_FRIEND_DEATH_NOISE (86): a character's death, told to the friends at `DEATH_RADIUS`.
pub const EVT_FRIEND_DEATH_NOISE: i64 = 86;
/// EVT_RETURN_HOME (31): the walk home the friend-death entry spawns (its priority 1.5, no decay).
const EVT_RETURN_HOME: i64 = 31;
/// EVT_USER1 (69): the second of the friend-death entry's spawns (`default`: HIDE : HIDE_SLOPPY : INVESTIGATE_GUARD
/// at 15.1 with the one-shot decay and the quick goal ADD OBJ TO CONTACTS; the guards: no decay), from the name
/// table 0x3bdb9c and the personality data (personality.xml).
const EVT_USER1: i64 = 69;
/// EVT_USER9 (77): the first of the friend-death entry's spawns (INVESTIGATE_GUARD at 99, no decay), likewise.
const EVT_USER9: i64 = 77;
/// EVT_USER0 (68): what `default`'s EVT_GRENADE_EXPLODED spawns, "pursue contact" (GOAL_PURSUE at 17, decay 0.02:
/// personality.xml), struck out here (#387, play_hearing.rs `blast`).
const EVT_USER0: i64 = 68;
/// The goals they draw (the GOAL_ name table 0x3bcbb4): GOAL_INVESTIGATE 11, GOAL_INVESTIGATE_GUARD 13, GOAL_NOOP
/// 86 (the draw that consumes the event), and USER1's first two, GOAL_HIDE 5 and GOAL_HIDE_SLOPPY 123 (play_hide.rs,
/// #453: started by `take`).
pub const GOAL_INVESTIGATE: i64 = 11;
/// GOAL_INVESTIGATE_GUARD (13): the turn toward the way to a point (USER9's goal, and INVESTIGATE's first act).
pub const GOAL_INVESTIGATE_GUARD: i64 = 13;
/// GOAL_NOOP (86): the goal that consumes the event it is drawn for.
const GOAL_NOOP: i64 = 86;
/// GOAL_TURN (112) and GOAL_FOLLOW_HOLD_BACK (132), from the same table: what h_fee60d0c and h_e9b4c523 draw for
/// the heard events 48 and 52 (personality.xml: the squad's follow personality h_169b2725 inherits h_e9b4c523's,
/// whose brain the demo doesn't run; m14's placements name h_fee60d0c), which the demo doesn't run either: struck
/// out (#387).
const GOAL_TURN: i64 = 112;
const GOAL_FOLLOW_HOLD_BACK: i64 = 132;
/// GOAL_PURSUE (10), the same table: EVT_USER0's goal (#387's grenade, take20), struck out as the demo's pursuit is the
/// fight's (play_goals.rs).
const GOAL_PURSUE: i64 = 10;
/// How far the attack goals' posts reach (m): 0x41700000 at 0x2e58e, 0x2cb48, 0x3198e and 0x35ce3, and the death
/// noise's, pushed at 0x3e684 (15.0), against the radius GOAL_ALERT's LONG_RANGE has (0x42200000, 40.0: #389).
pub const CLOSE_RADIUS: f32 = 15.0;
/// EVT_ALARM_LONG_RANGE's radius (m), 0x42200000 (40.0).
pub const LONG_RADIUS: f32 = 40.0;
/// EVT_FRIEND_DEATH_NOISE's radius (m), the death case's push at 0x3e684 (15.0).
pub const DEATH_RADIUS: f32 = 15.0;
/// A personality entry's decay of exactly this (h_f167afaa 86.86, between 0x3a53a0 and 0x3a53a4) is no decay:
/// FUN_0001b4b0's second pass removes such an event from the queue when it isn't the front at the end of the AI
/// step.
pub const ONE_SHOT: f32 = 86.86;
/// How long a delivered call may wait for its friend's step (s of the friend's own clock, stamped when it came) before
/// the demo drops it. The game's queue takes the event at the brain's next step, and a one-shot it didn't take there
/// is removed by that step's end (FUN_0001b4b0); a character held by a script or floored by a hit reaction takes no
/// step meanwhile, which the demo reads as having dropped it. 0.5 s is the demo's guess for "the next step".
const STALE: f32 = 0.5;
/// GOAL_INVESTIGATE_GUARD's start gates on the point's distance from the character's position record (the hips): over
/// FLT_EPSILON (0x3a4ffc: 1.19e-7) and at most 200 m (0x3a52dc), and it only looks for a route to turn toward when
/// the point is under 80 m (0x3a5240; the search is held to the same 80, DAT_004021a8 at 0x3416b).
const GUARD_NEAR: f32 = 1.192_092_9e-7;
/// The farthest point INVESTIGATE_GUARD's start takes (m, 0x3a52dc).
const GUARD_FAR: f32 = 200.0;
/// The route search's radius, and the distance under which it is made at all (m, 0x3a5240 and DAT_004021a8).
const GUARD_ROUTE: f32 = 80.0;
/// The same start's memory of the last point it took (brain+0x65c; brain+0x658 is its clock: 999999.0 from the
/// brain's constructor, 0x16a7b, set to 0 whenever a facing point is found, 0x3427e, **and counted up with the game's
/// time**: todo/387-hearing take08 / take09 read it at 1.19 at the turn's end, 2.91 at CLOSE's, 8.14 at a second
/// shot 8 s later, 1000048.75 never set; the memory is read while it is under MEMORY_FOR, `State::found`): the new
/// point is refused when it is over 1.4 (0x3a5530) times as far as that one, when it lies within 0.4 (0x3a51fc) of
/// that one's distance of it, or when its horizontal bearing is within 0.8 (0x3a5014) in cosine of that one's
/// (0x34014-0x34135). So it holds a second call off for a second only: take09's second shot from the same spot, 8 s
/// after the first (bearing 119 degrees against 111), turned the Ugly again.
const PREV_FAR: f32 = 1.4;
/// How long after a facing point the memory is read (s): the clock brain+0x658 against 1.0 (0x3a4f78).
const MEMORY_FOR: f32 = 1.0;
/// The memory's nearness test, 0.4 (0x3a51fc): see `PREV_FAR`.
const PREV_NEAR: f32 = 0.4;
/// The memory's bearing test, 0.8 (0x3a5014): see `PREV_FAR`.
const PREV_COS: f32 = 0.8;
/// The turn's facing test: the cosine FUN_000339c0 passes FUN_000337f0 (0x3f7ae148, 0.98), which GOAL_TURN's update
/// compares the facing's dot with the stored way against (brain+0x67c).
const FACING_COS: f32 = 0.98;
/// How far along the way (m) the turn's one-entry route is aimed, 10.0 (0x41200000 at 0x338d5).
const TURN_AHEAD: f32 = 10.0;
/// The turn's move mode: 2, a walk held to the pace level (FUN_0004d970(.., 2, 1, 0) at 0x33e3e-0x33e4a).
const TURN_MODE: i32 = 2;
/// CLOSE's mode (0x32890: [holder+0x5f8] = 3; its update 0x32c4a passes it): a run, held to the pace level with the
/// pace near the route's end.
const CLOSE_MODE: i32 = 3;
/// How long the demo lets a turn go on before it gives it up (s). **The demo's own guard, not the game's**: GOAL_TURN's
/// update (0x33c80) has no timer, the 0.4 s one INVESTIGATE_GUARD's start sets is read only in a state that never runs,
/// and the route stuck handling (FUN_000426b0) watches another route (todo/387-hearing answers §3; D1 of its spec: take05's
/// 1.2 s is a turn that finished, not a limit). It is only against a view that can't come round at all: the aim frame
/// turns at its view's rate (162-200 degrees a second, `Avoid::view`), so 180 degrees take about 1.2 s.
const TURN_LIMIT: f32 = 5.0;

/// The line the handler's EVT_SOUND_WEAPON_FIRE case asks of a brain that has an entry for the shot it heard and has it
/// at its queue's front (0xe36f9a08 at 0x3df15, FUN_00140a60 at 0x3df26: "I hear gunfire", todo/36; the e23 Ugly's
/// mutant_chatter says it, todo/387-hearing take07-09).
const LINE_HEARD_SHOT: u32 = 0xE36F_9A08;

/// What an event is about: the event's object slot (FUN_00023b20: a world point, the node), its contact slot
/// (FUN_00012320: a character), or nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Subject {
    /// the object slot: a world point (its node index)
    Point(u32),
    /// the contact slot: a character
    Contact(Who),
    /// the position slot alone (FUN_00023a80: kind 1, no contact, no object): GOAL_ALERT's state-2 post (#389), which
    /// no listener can go to (FUN_000329f0 finds no point for it: GOAL_INVESTIGATE refuses)
    Position(Vec3),
    /// neither slot was filled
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

/// A call delivered to a brain and not taken yet: the event, what it is about, who made it and when it came (the
/// receiver's clock).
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

/// GOAL_INVESTIGATE (11) or GOAL_INVESTIGATE_GUARD (13) while it runs: its id, its event's priority (what outranks
/// it erases it, `run`), what that event was about (CLOSE asks for its point again when the turn is done), the point it
/// goes to (its node) and how long it has been in its phase. For a turn, the horizontal way it faces (FUN_000337f0
/// stores it at brain+0x664) and the place its walk is aimed at, 10 m along it from where the character stood when
/// the turn began: both fixed then. (The aim frame the turn's test reads is the character's own view, `Avoid::view`: the one
/// FUN_00019ed0 turns for every walk, which CLOSE's pick reads after the turn, #444.)
#[derive(Clone, Debug)]
struct Goal {
    id: i64,
    priority: f32,
    subject: Subject,
    point: u32,
    way: Vec2,
    ahead: Vec3,
    phase: Phase,
    time: f32,
}

/// What a goal's start made of its event (`start`): the point it goes to, the phase it starts in and, for a turn, the
/// way it faces and the place it walks toward.
struct Started {
    point: u32,
    phase: Phase,
    way: Vec2,
    ahead: Vec3,
}

/// A character's calling-for-help state (`Goals::alarm`): the calls it made this frame, the calls delivered to it
/// and its queue of them, the goal they drew, INVESTIGATE_GUARD's memory (the point it last took, brain+0x65c, and
/// whether its clock has been set, brain+0x658) and the own world point of each contact (the entry's +0x48).
#[derive(Clone, Debug, Default)]
pub struct State {
    out: Vec<Post>,
    inbox: Vec<Call>,
    queue: Vec<Queued>,
    /// what the rest of the brain's event heap holds besides `queue`, as `think` last told `run` (`note_rest`): the base
    /// goal's EVT_BASE, the fight's EVT_ENEMY_SEEN, EVT_PAST_HOME_AREA, EVT_RETURN_HOME, GOAL_ALERT's event, each with its
    /// priority (`rest`). Empty before the brain's first step. What a level script's filter reads (#450, play_event_filter.rs)
    rest: Vec<(i64, f32)>,
    /// the events the brain's message handler (0x3dce0) relayed to the event-triggers listening to its character since the
    /// frame's `ai_events` took them (#450): the number of each event it was handed, in the order it came (`relay`,
    /// `take_relayed`)
    relayed: Vec<i64>,
    goal: Option<Goal>,
    /// the point INVESTIGATE_GUARD's start last took (brain+0x65c), stored once the new point passed its tests and is
    /// under 80 m off (0x34161)
    prev: Option<Vec3>,
    /// when (the brain's clock) a facing point was last found: brain+0x658 set to 0 then (0x3427e), counting up
    /// since; the memory is read while that is under MEMORY_FOR. None before the first (999999.0 from the
    /// constructor, 0x16a7b). A start the draw then refuses leaves both as they were (FUN_0003b750 restores the
    /// brain's state it saved, 0x3ba61: take13's GUARD that needed no turn kept no memory)
    found: Option<f32>,
    /// the own world point of each contact (its entry's +0x48: `note`); None while its character has none
    points: Vec<(Who, Option<u32>)>,
}

impl State {
    /// The goal the watch and the log name while it runs (BF_GOAL_WATCH, `Goals::now_name`).
    pub fn name(&self) -> Option<&'static str> {
        self.goal.as_ref().map(|g| match (g.id, g.phase) {
            (GOAL_INVESTIGATE_GUARD, _) => "INVESTIGATE_GUARD: turns",
            (_, Phase::Turn) => "INVESTIGATE: turns",
            (_, Phase::Close) => "INVESTIGATE: runs to the point",
        })
    }

    /// Whether the goal that runs is a look-around that only turns, GOAL_INVESTIGATE_GUARD (13), and not GOAL_INVESTIGATE,
    /// which walks on after its turn: what a deathmatch bot's hunt waits under (play_bot_hunt.rs `look`, #913, every bot
    /// type's since #937). A GOAL_INVESTIGATE to the character's own world point, `own`, is one too (#951): it is there already,
    /// so the turn toward the point and a step or two are all there is to it.
    pub fn looks_around(&self, own: Option<u32>) -> bool {
        self.goal.as_ref().is_some_and(|g| g.id == GOAL_INVESTIGATE_GUARD || own == Some(g.point))
    }

    /// The target's own world point as the brain's contact entry has it (the entry's +0x48), if it has one.
    fn point_of(&self, who: Who) -> Option<u32> {
        self.points.iter().find(|p| p.0 == who).and_then(|p| p.1)
    }
}

#[cfg(test)]
impl State {
    /// A state whose goal is USER9's INVESTIGATE_GUARD (at 99, `default`'s), turning: for the tests of the modules that
    /// ask what goal is on top (play_goals.rs `Goals::loses_sight`).
    pub fn guarding() -> State {
        let goal = Goal { id: GOAL_INVESTIGATE_GUARD, priority: 99.0, subject: Subject::Point(0), point: 0, way: Vec2::X, ahead: Vec3::ZERO,
                          phase: Phase::Turn, time: 0.0 };
        State { goal: Some(goal), ..State::default() }
    }

    /// A state whose goal is a heard shot's GOAL_INVESTIGATE (at 13, `default`'s) to world point `point`, in its turn or, `walking`,
    /// its run there: for the tests of what a deathmatch bot's hunt counts (play_bot_hunt.rs `look`, #937).
    pub fn investigating(walking: bool, point: u32) -> State {
        let phase = if walking { Phase::Close } else { Phase::Turn };
        let goal = Goal { id: GOAL_INVESTIGATE, priority: 13.0, subject: Subject::Point(point), point, way: Vec2::X, ahead: Vec3::ZERO,
                          phase, time: 0.0 };
        State { goal: Some(goal), ..State::default() }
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

/// The EVT_ name of the events this module handles, for the log: the calls, their spawns and the noises a brain
/// hears (#387, play_hearing.rs).
fn event_name(event: i64) -> String {
    match event {
        EVT_ALARM_CLOSE_RANGE => "EVT_ALARM_CLOSE_RANGE (37)".into(),
        EVT_ALARM_LONG_RANGE => "EVT_ALARM_LONG_RANGE (38)".into(),
        EVT_FRIEND_DEATH_NOISE => "EVT_FRIEND_DEATH_NOISE (86)".into(),
        hide::EVT_CANT_ATTACK => "EVT_DEBUG1 (93, CANT_ATTACK)".into(),
        EVT_USER9 => "EVT_USER9 (77)".into(),
        EVT_USER1 => "EVT_USER1 (69)".into(),
        EVT_RETURN_HOME => "EVT_RETURN_HOME (31)".into(),
        hearing::EVT_SOUND_WEAPON_FIRE => "EVT_SOUND_WEAPON_FIRE (48)".into(),
        hearing::EVT_SOUND_QUIET_UNIDENTIFIED => "EVT_SOUND_QUIET_UNIDENTIFIED (52)".into(),
        hearing::EVT_GRENADE_EXPLODED => "EVT_GRENADE_EXPLODED (9)".into(),
        EVT_USER0 => "EVT_USER0 (68)".into(),
        n => format!("event {n}"),
    }
}

/// EVT_BASE (3, the EVT_ name table 0x3bdb9c): the event every brain's base goal draws from, which stays in its heap while
/// the goal runs (the base goal never pops): `default`'s entry at priority 1.
pub const EVT_BASE: i64 = 3;
/// EVT_PAST_HOME_AREA (84): GOAL_PATH_TOWARD_HOME's event (play_goals.rs), `default`'s entry at 20.19.
const EVT_PAST_HOME_AREA: i64 = 84;

/// The events the rest of the brain holds in its heap besides the calls' queue, each with its priority: GOAL_ALERT's
/// EVT_FIRST_ENEMY_KNOWN while it runs or waits to be taken (`alert`: h_e399930f's 26, #389, play_alert.rs `holds`),
/// PATH_TOWARD_HOME's EVT_PAST_HOME_AREA (84, 20.19), the fight's event (`fight`): the target pick's EVT_ENEMY_SEEN (4, 18:
/// "constantly updated to be pri 18 if sight is kept"), or after its give-up the EVT_TGT_LOST_SIGHT (7, 17.5) or
/// EVT_SHOT_BLOCKAGE (0x21, 17.4) a REPOSITION or PURSUE runs on (#547, play_brain.rs `pick`: one at a time, as each
/// deletes the others), a walk home's EVT_RETURN_HOME (31, 1.5), and always EVT_BASE's (3, 1.0): the `default` entries.
/// The highest is `outrank`; what a level script's filter reads of the brain (#450, play_event_filter.rs) is all of them.
///
/// The numbers are `default`'s, which the personalities the demo's brains run inherit. Four personalities of personality.xml,
/// h_fe5891f4, h_e4c8ead4 (a child of the first), h_0e14e1d0 and h_e2a70520, have one entry of their own, EVT_BASE at 14, and
/// none for EVT_ENEMY_SEEN 4, 20, 48 or 49 (their parent h_176f6cd1 isn't defined): no character of the decoded data names
/// them, and a script's filter or exit event on 4, 20, 48 or 49 reads -1 for them and fails, so the 1.0 here is read by none of
/// them (the call queue's `outrank` would be 14 for one).
pub fn rest(alert: Option<f32>, past_home: bool, fight: Option<i64>, go_home: bool) -> Vec<(i64, f32)> {
    let mut held = vec![(EVT_BASE, 1.0)];
    if go_home {
        held.push((EVT_RETURN_HOME, 1.5));
    }
    match fight {
        Some(goals::EVT_ENEMY_SEEN) => held.push((goals::EVT_ENEMY_SEEN, 18.0)),
        Some(e) => held.extend(goals::lost_priority(e).map(|p| (e, p))),
        None => {}
    }
    if past_home {
        held.push((EVT_PAST_HOME_AREA, 20.19));
    }
    if let Some(a) = alert {
        held.push((alert::EVT_FIRST_ENEMY_KNOWN, a));
    }
    held
}

/// The priority of the highest event the rest of the brain holds queued, for `run`'s `outrank` (`rest`'s highest).
pub fn outrank(alert: Option<f32>, past_home: bool, fight: Option<i64>, go_home: bool) -> f32 {
    rest(alert, past_home, fight, go_home).iter().fold(0.0, |top, r| top.max(r.1))
}

/// Keeps what the rest of the brain holds as `think` sees it this step (`rest`), for a level script's filter to read
/// (`held`).
pub fn note_rest(m: &mut Player, alert: Option<f32>, past_home: bool, fight: Option<i64>, go_home: bool) {
    m.goals.alarm.rest = rest(alert, past_home, fight, go_home);
}

/// The events `u`'s brain's heap holds as the demo keeps them, with their priorities (the brain's personality's entries,
/// `priority`, FUN_0003a990): the calls queued, the ones delivered and waiting to join them (the game's handler has queued
/// them at the delivery), and the rest of the brain (`rest`: EVT_BASE alone before its first step). What FUN_0004c800 and
/// FUN_0004c970 read of the queue (#450, play_event_filter.rs).
pub fn held(u: &Player, priority: event_filter::Priorities) -> Vec<(i64, f32)> {
    let st = &u.goals.alarm;
    let mut held: Vec<(i64, f32)> = st.queue.iter().map(|q| (q.event, q.priority)).collect();
    held.extend(st.inbox.iter().filter_map(|c| priority(c.event).map(|p| (c.event, p))));
    if st.rest.is_empty() {
        held.push((EVT_BASE, 1.0));
    } else {
        held.extend(st.rest.iter().copied());
    }
    held
}

/// The message handler relays `event` to the event-triggers listening to `u`'s character (0x3dd57-0x3dd80: FUN_001fe440,
/// before the mode test and before the event is queued): kept here until the frame's `ai_events` (play_hints.rs) hands
/// it to them. Called wherever the demo hands a brain an event (a call, a heard noise, an entry's spawn, the damage
/// events, EVT_FIRST_ENEMY_KNOWN, EVT_TURRET's post about a hostile turret: #568), under the demo's own delivery conditions: the game relays at the handler's head, whoever
/// the event is for and whatever the brain does with it, and leaves before the relay only in a deathmatch and for a brain whose
/// +0x794 flag is set (play_event_filter.rs). A level without triggers drops them at once.
pub fn relay(u: &mut Player, event: i64) {
    u.goals.alarm.relayed.push(event);
}

/// The events relayed since the last call, in order (`relay`).
pub fn take_relayed(u: &mut Player) -> Vec<i64> {
    std::mem::take(&mut u.goals.alarm.relayed)
}

/// What a subject is, for the log.
fn subject_name(g: Option<&Graph>, s: Subject) -> String {
    match (s, g) {
        (Subject::Point(p), Some(g)) => format!("the point {}", label(g, p)),
        (Subject::Point(p), None) => format!("a world point (node {p})"),
        (Subject::Contact(w), _) => format!("{w:?}"),
        (Subject::Position(p), _) => format!("a bare position ({:.1}, {:.1})", p.x, p.z),
        (Subject::None, _) => "nothing".into(),
    }
}

/// Whether two sides' places are within `radius` of each other: FUN_0004beb0's squared test, inclusive as the
/// filter's wrapper has it (0x5def2: it returns "not farther").
fn within(a: Vec3, b: Vec3, radius: f32) -> bool {
    a.distance_squared(b) <= radius * radius
}

/// The facing FUN_000337f0 and GOAL_TURN's update test (the +0x1b4 object's vtable +0x30, 0x10fbf0: the aim frame
/// char+0x5bc's forward, flattened), as the demo keeps it: the character's view while its steering keeps one
/// (`Avoid::view`, play_avoid.rs, which FUN_00019ed0 turns: a route walker's, and since #444 a level character's whenever a
/// walk of its goals steered it last frame), else the body's facing (a standing AI's body follows its view, FUN_00119fa0). #387.
fn aim_yaw(m: &Player) -> f32 {
    m.router.avoid.view.map_or(m.yaw, |v| v.yaw)
}

/// FUN_000337f0's facing test: the horizontal direction of `to` (FUN_0004c530: y zeroed and normalised; nothing to
/// turn to when it has no length) against the facing of a character at `yaw` (the demo's yaw 0 faces -z): over
/// FACING_COS, no turn needed (0x33845: the turn starts when the dot is at most it).
fn facing_ok(yaw: f32, to: Vec3) -> bool {
    let dir = Vec2::new(to.x, to.z);
    if dir.length_squared() < 1.192_092_9e-7 {
        return true;
    }
    Vec2::new(-yaw.sin(), -yaw.cos()).dot(dir.normalize()) > FACING_COS
}

/// INVESTIGATE_GUARD's memory test (0x33f7c-0x34135): whether the point at `p` is refused by the one it last took,
/// `prev`, for a character whose position record is `me`: farther than PREV_FAR times as far as it, nearer it than
/// PREV_NEAR of its distance, or (when it is more than FLT_EPSILON off) on nearly the same bearing (PREV_COS), the
/// bearings taken horizontally (0x34099-0x34135 normalise the two directions by their xz length and drop the
/// height: y times 0.0 before the dot; a direction straight up or down has nothing to compare, the dot being NaN
/// there, so it passes).
fn guard_refuses(me: Vec3, p: Vec3, prev: Vec3) -> Option<&'static str> {
    let (d, dp) = (p.distance(me), prev.distance(me));
    if dp * PREV_FAR < d {
        return Some("it is over 1.4 times as far as the last point it turned to");
    }
    if (p - prev).length_squared() < (dp * PREV_NEAR) * (dp * PREV_NEAR) {
        return Some("it lies within 0.4 of the last point's distance of it");
    }
    if dp > GUARD_NEAR {
        let (to, to_prev) = (Vec2::new(p.x - me.x, p.z - me.z).normalize_or_zero(), Vec2::new(prev.x - me.x, prev.z - me.z).normalize_or_zero());
        if to.dot(to_prev) > PREV_COS {
            return Some("it is on nearly the same bearing as the last point it turned to");
        }
    }
    None
}

/// Whether INVESTIGATE_GUARD's start reads its memory at `now`, the last facing point found at `found` (the brain's
/// clock): its clock brain+0x658 under MEMORY_FOR (0x33f8a), counting up from that point (0x3427e); never before the
/// first (999999.0).
fn remembers(found: Option<f32>, now: f32) -> bool {
    found.is_some_and(|at| now - at < MEMORY_FOR)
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

/// Keeps, each frame, the own world point of every contact `m` has (`everyone`: the frame's characters): the
/// contact entry's +0x48, which the alarms carry as their subject. The entry's making writes it, seen or not
/// (FUN_00054810, from FUN_00039880: a shot from behind makes a contact the brain hasn't seen), and each look at the
/// character writes char+0x24c there again (FUN_00054950). A contact forgotten takes its entry with it, so one made
/// again gets its present point and not the old one.
pub fn note(m: &mut Player, everyone: &[follow::Lead]) {
    let known: Vec<(Who, bool)> = m.sensor.each().map(|(who, unseen)| (who, unseen == 0.0)).collect();
    let points = &mut m.goals.alarm.points;
    points.retain(|e| known.iter().any(|k| k.0 == e.0));
    for (who, seen) in known {
        let now = everyone.iter().find(|l| l.who == who).and_then(|l| l.point);
        match points.iter_mut().find(|e| e.0 == who) {
            // (an entry made while its character had no point of the demo's is filled in once it has)
            Some(e) => {
                if seen || e.1.is_none() {
                    e.1 = now.or(e.1);
                }
            }
            None => points.push((who, now)),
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

/// EVT_ALARM_LONG_RANGE at 40 m (LONG_RADIUS) about `subject` (GOAL_ALERT's two posts, #389, play_alert.rs: its start's
/// with the enemy as the contact, FUN_00012320 at 0x2bea6; its state 2's with a bare position, FUN_00023a80 at 0x2c2f2).
/// `why` names the post for the log, `label` the brain.
pub fn long(m: &mut Player, subject: Subject, why: &'static str, label: &str) {
    post(m, EVT_ALARM_LONG_RANGE, LONG_RADIUS, subject, why, label);
}

/// An event `r`'s brain was handed by play_hearing.rs (#387): a noise it heard by the hearing rule (`deliver`:
/// EVT_SOUND_WEAPON_FIRE or EVT_SOUND_QUIET_UNIDENTIFIED, about the source as the contact or a shooter's target) or a
/// grenade's EVT_GRENADE_EXPLODED (9) its case queues (`blast`: about the thrower), made by `from`, in its brain's
/// inbox (FUN_0004b8f0), taken at its next step as a call is.
pub fn hear(r: &mut Player, event: i64, subject: Subject, from: Who) {
    r.goals.alarm.inbox.push(Call { event, subject, from, at: r.sim_time });
    relay(r, event);
}

/// The events waiting in `r`'s brain's inbox, in the order they came, and what each is about (the tests of
/// play_hearing.rs).
#[cfg(test)]
pub fn waiting(r: &Player) -> Vec<(i64, Subject)> {
    r.goals.alarm.inbox.iter().map(|c| (c.event, c.subject)).collect()
}

/// The calls `m`'s brain made and `deliver` hasn't taken yet: each event, how far it reaches and what it is about (the tests of
/// play_ai_triggers.rs: a scripted GOAL_ALERT's start, #655).
#[cfg(test)]
pub fn posted(m: &Player) -> Vec<(i64, f32, Subject)> {
    m.goals.alarm.out.iter().map(|p| (p.event, p.radius, p.subject)).collect()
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
/// brain's inbox (it takes it at its next step, as the game's brain, a frame behind or ahead of the poster in the
/// world's list, does). A friend with no brain gets nothing. Logged with who was reached and who wasn't, and why;
/// `graph` names the points. Run once a frame at the end of play.rs `update_player`, after every brain has stepped.
pub fn deliver(squad: &mut [Player], graph: Option<&Graph>) {
    let _part = frame_parts::Part::Senses.time();
    let mut posts: Vec<Post> = vec![];
    for u in squad.iter_mut() {
        posts.append(&mut u.goals.alarm.out);
    }
    if posts.is_empty() {
        return;
    }
    let hips: Vec<Vec3> = squad.iter().map(missile::root_point).collect();
    let log = log_on();
    for post in posts {
        let mut told = vec![];
        let mut missed = vec![];
        for (i, r) in squad.iter_mut().enumerate() {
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
                relay(r, post.event);
                told.push(format!("{who} {d:.1} m"));
            }
        }
        if log {
            println!("t={:.2} {}: from ({:.1}, {:.1}) within {} m ({}), about {}: told {}{}", post.time, event_name(post.event), post.at.x, post.at.z, post.radius, post.why,
                     subject_name(graph, post.subject),
                     if told.is_empty() { "nobody".to_string() } else { told.join(", ") },
                     if missed.is_empty() { String::new() } else { format!("; not: {}", missed.join(", ")) });
        }
    }
}

/// One frame of `m`'s calls (see the module notes): the calls delivered join its queue, the running goal is erased
/// when something outranks it, the queue's front is taken when it outranks that, the one-shot events that aren't the
/// front are dropped, and the goal runs. `outrank`: the priority of the highest event the rest of the brain holds
/// queued (20.19 PATH_TOWARD_HOME's, 18 the fight's, 1.5 RETURN_HOME's, else 1: EVT_BASE's); `leash` its home area,
/// `cover` the cover goals' state (GOAL_HIDE's start ends the goal that ran and reads the blacklist), `everyone` the frame's
/// characters, `g` the level's points (none: nothing to go to).
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, leash: &goals::Leash, cover: &mut cover::Cover, outrank: f32,
           everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
    let mut out = Out::default();
    let now = m.sim_time;
    let log = log_on();
    // the calls delivered since its last step join the queue
    let calls = std::mem::take(&mut m.goals.alarm.inbox);
    // (a heard shot's line is asked once a step: a grenade's re-posts reach a brain once for each hostile brain near the
    // blast, all in one frame, and take20's Ugly barked once. The game's 48 case asks at every delivery while a 48 is
    // the queue's front (0x3defb-0x3df03, no once-a-step guard), but every e36f9a08 block has replay-delay 60, so the
    // gate refuses the repeats; one ask a step differs only in its rolls for a set whose probability is under 100
    // (the squad's and the marines', whose brains take no events in the demo): viewer/docs/brain/hearing.md)
    let mut asked = false;
    for c in calls {
        if now - c.at > STALE {
            if log {
                println!("t={now:.2} brain {label}: {} from {:?} reached it {:.1} s late: dropped", event_name(c.event), c.from, now - c.at);
            }
            continue;
        }
        if arrive(&mut m.goals.alarm, game, personality, c, outrank, g.as_deref(), label, now) && !asked && heard_shot(&m.goals.alarm.queue, &c, outrank) {
            // (the handler's 48 case asks the line at the delivery, before any take: FUN_00140a60 at 0x3df26; the speaker's
            // chatter set decides, play_chatter.rs. todo/387-hearing take08: "line made", the Ugly's h_082a74f2 played)
            asked = true;
            chatter::say_ai(m, LINE_HEARD_SHOT);
            if log {
                println!("t={now:.2} brain {label}: EVT_SOUND_WEAPON_FIRE is its queue's front: asks the line e36f9a08 (the handler's 48 case)");
            }
        }
    }
    m.goals.alarm.queue.sort_by(|a, b| b.priority.total_cmp(&a.priority));
    // (the goal machine takes no event over a goal of the class 0x30: a hit reaction, or EVT_SHOT_AT's dodge, `restart::dodging`;
    // the queue loop at 0x3b3bc-0x3b3e1)
    let reacting = enemies::reacting(m) || restart::dodging(m);
    // the running goal an event outranks is erased, with no resume (FUN_0003b580 -> FUN_00055c00): the goal that took
    // over, the fight's attack goal or PATH_TOWARD_HOME, is the caller's
    if m.goals.alarm.goal.as_ref().is_some_and(|goal| outrank >= goal.priority) {
        if let Some(g) = g.as_deref_mut() {
            routes::stop(m, g);
        }
        erase(m, &format!("something outranks it ({outrank}: the fight's 18, PATH_TOWARD_HOME's 20.19, GOAL_ALERT's 26)"), label);
    }
    // (the same for GOAL_HIDE, play_hide.rs: EVT_USER1's at 15.1 is under the fight's 18; a 93's at 27 is over everything the brain holds)
    if hide::holds(m).is_some_and(|p| outrank >= p) {
        hide::erase(m, g.as_deref_mut(), label, &format!("something outranks it ({outrank})"));
    }
    // the goal machine's take: the front of the queue when nothing outranks it, its own event excepted
    let front = m.goals.alarm.queue.first().copied().filter(|q| q.priority > outrank);
    if let Some(ev) = front.filter(|q| !q.own && !reacting) {
        take(m, g.as_deref_mut(), game, personality, leash, cover, ev, everyone, &mut out, label);
    }
    // FUN_0001b4b0's second pass: a one-shot event that isn't the front is gone
    let dropped = decay(&mut m.goals.alarm.queue, outrank);
    if log {
        for event in dropped {
            println!("t={now:.2} brain {label}: {} dropped: a one-shot that isn't the front of its queue (FUN_0001b4b0; the rest of the brain holds {outrank})", event_name(event));
        }
    }
    // the goal
    let Some(mut goal) = m.goals.alarm.goal.take() else { return out };
    let status = match g.as_deref_mut() {
        Some(g) => update(m, g, &mut goal, everyone, label, dt),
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
        // (a plain goal's pop, FUN_000377b0, first takes its own event off the queue, FUN_000230d0 at 0x379ae: done or failed)
        m.goals.alarm.queue.retain(|q| !q.own);
        if log {
            println!("t={now:.2} brain {label}: {} {}", goal_name(&goal), if status == goals::Status::Done { "done: its event is popped" } else { "ends: it found no way to go on" });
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

/// The queue after its running goal was erased: the event stays, no longer its goal's (`own` cleared). FUN_00055da0
/// erases the goal's record and not its event, so the one-shot is gone with the next decay pass and one without
/// decay is drawn again when nothing outranks it.
fn disown(queue: &mut [Queued]) {
    for q in queue.iter_mut() {
        q.own = false;
    }
}

/// The goal that took the queue's front ended: its own event popped (FUN_000230d0 at 0x379ae), a goal of play_hide.rs's (#453).
pub fn pop_own(m: &mut Player) {
    m.goals.alarm.queue.retain(|q| !q.own);
}

/// A goal of play_hide.rs's was erased: its event stays queued, no longer its goal's (`disown`).
pub fn disown_event(m: &mut Player) {
    disown(&mut m.goals.alarm.queue);
}

/// The running goal is erased (FUN_00055c00 -> FUN_00055da0: another goal started over it, or the fight or the walk home
/// outranks its event; see the module notes): no resume, its event stays queued without it (`disown`). `why` and `label`
/// are for the log. The caller stops its route when the other goal doesn't start a route of its own.
fn erase(m: &mut Player, why: &str, label: &str) {
    let Some(goal) = m.goals.alarm.goal.take() else { return };
    disown(&mut m.goals.alarm.queue);
    if log_on() {
        println!("t={:.2} brain {label}: {} erased (priority {}): {why}; it is not started again", m.sim_time, goal_name(&goal), goal.priority);
    }
}

/// The noises and the friends' calls waiting for `m`'s brain (a shot's 48, a footstep's 52, EVT_ALARM_CLOSE_RANGE and _LONG_RANGE, 37 and 38) that are
/// about one of `known`, the character itself or his own world point (`everyone`, the frame's characters), are gone before its step takes them. For a
/// deathmatch bot (play_brain.rs `think`), whose hunt knows of those (play_bot_hunt.rs `known`, #951, Reloaded's own). `label` for the log.
pub fn pass_over(m: &mut Player, known: &[Who], everyone: &[follow::Lead], label: &str) {
    if known.is_empty() {
        return;
    }
    let now = m.sim_time;
    m.goals.alarm.inbox.retain(|c| {
        let noise = matches!(c.event, hearing::EVT_SOUND_WEAPON_FIRE | hearing::EVT_SOUND_QUIET_UNIDENTIFIED | EVT_ALARM_CLOSE_RANGE | EVT_ALARM_LONG_RANGE);
        let about = match c.subject {
            Subject::Contact(who) => known.iter().copied().find(|&k| k == who),
            Subject::Point(p) => everyone.iter().find(|l| l.point == Some(p) && known.contains(&l.who)).map(|l| l.who),
            _ => None,
        };
        let Some(who) = about.filter(|_| noise) else { return true };
        if log_on() {
            println!("t={now:.2} brain {label}: {} from {:?} passed over: its hunt knows of {who:?} (#951, Reloaded's own)", event_name(c.event), c.from);
        }
        false
    });
}

/// A look-around `m` is in (`State::looks_around`), if any, is over at once: its route reset and its own event popped, as when it has turned (`run`),
/// so it isn't drawn again. For a deathmatch bot that has just been hurt (#951, Reloaded's own: play_brain.rs `think`), as one is over the fight:
/// EVT_USER9's at 99, for a friend's death. `label` for the log.
pub fn end_look(m: &mut Player, g: Option<&mut Graph>, label: &str) {
    if !m.goals.alarm.looks_around(m.router.own.point) {
        return;
    }
    m.goals.alarm.goal = None;
    m.goals.alarm.queue.retain(|q| !q.own);
    if let Some(g) = g {
        routes::stop(m, g);
    }
    goals::stand(m);
    if log_on() {
        println!("t={:.2} brain {label}: its look-around ends unfinished, its event popped: it is hurt (#951, Reloaded's own)", m.sim_time);
    }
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
/// FUN_0003d810). Without an entry the game queues it at the priority 1e-7 with the decay 1.0 (FUN_0003dbb0 writes
/// those, +0x2c and +0x30, and answers 0) and its goal is none: nothing comes of it, and the demo doesn't queue it.
/// A one-shot call that doesn't outrank what the brain holds is dropped at the step's end (`run`). Whether the brain
/// has an entry for it (FUN_0003dbb0's answer, which the handler's cases read: `heard_shot`).
#[allow(clippy::too_many_arguments)]
fn arrive(st: &mut State, game: &Game, personality: u32, c: Call, outrank: f32, g: Option<&Graph>, label: &str, now: f32) -> bool {
    let log = log_on();
    let Some(entry) = game.personality_entry(personality, c.event) else {
        if log {
            println!("t={now:.2} brain {label}: {} from {:?}: no entry in personality h_{personality:08x}: no goal", event_name(c.event), c.from);
        }
        return false;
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
    true
}

/// Whether a heard shot `c` the brain has an entry for is the front of its queue right after it joined (the handler's
/// EVT_SOUND_WEAPON_FIRE case, 0x3dedb: FUN_0003dca0 answered 1 and the front record, FUN_0001ba10 on brain+0x408, is
/// this event, 0x3df00): its brain then asks its line LINE_HEARD_SHOT (`run`). The front is the queue's highest when it
/// outranks `outrank`, what the rest of the brain holds (`decay`'s rule): a brain fighting or walking back says nothing.
fn heard_shot(queue: &[Queued], c: &Call, outrank: f32) -> bool {
    c.event == hearing::EVT_SOUND_WEAPON_FIRE
        && queue.iter().max_by(|a, b| a.priority.total_cmp(&b.priority))
            .is_some_and(|q| q.priority > outrank && q.event == c.event && q.subject == c.subject)
}

/// The goal machine takes `ev`, the front (FUN_0003b580): the entry's quick goals (ADD OBJ TO CONTACTS: the contact
/// the event carries is one of the brain's now, `Out::learned`), its spawn-events (posted to the brain's own queue
/// for its next step; EVT_RETURN_HOME at once as `Out::go_home`), then the draw (FUN_00054c40) with a goal whose
/// start refuses struck out (FUN_00054bc0): NOOP consumes the event, GOAL_INVESTIGATE and GOAL_INVESTIGATE_GUARD
/// start (`start`), GOAL_HIDE and GOAL_HIDE_SLOPPY start in play_hide.rs (#453: EVT_DEBUG1's and USER1's), any other
/// goal is struck out as the demo has no start for it, and with every goal refused the event is dropped. A goal that
/// started erases the one that ran (`erase`; a running GOAL_HIDE or GOAL_ALERT too).
#[allow(clippy::too_many_arguments)]
fn take(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, leash: &goals::Leash, cover: &mut cover::Cover, ev: Queued, everyone: &[follow::Lead],
        out: &mut Out, label: &str) {
    let Some(entry) = game.personality_entry(personality, ev.event) else { return };
    let (now, log) = (m.sim_time, log_on());
    let pop = |m: &mut Player| m.goals.alarm.queue.retain(|q| q.event != ev.event || q.subject != ev.subject);
    // (QG_RESET_CAUTIOUS_IDLE_TIMER: the 4 s of the perception's 0.25 more, #389; `default`'s USER1 carries it)
    if entry.has_quick(QG_CAUTIOUS) {
        m.sensor.cautious_start();
    }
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
            // (the brain's state is saved before the start and put back when it refuses, FUN_0003b750 at 0x3ba61: the
            // GUARD memory a refused start wrote with it, take13)
            GOAL_INVESTIGATE | GOAL_INVESTIGATE_GUARD => match (m.goals.alarm.prev, m.goals.alarm.found, start(m, g.as_deref_mut(), leash, goal, ev.subject, everyone, label)) {
                (_, _, Ok(s)) => {
                    // (the goal under it is erased, not paused: its route was replaced by the new goal's own, or stopped by the turn)
                    erase(m, &format!("the higher {} takes over", event_name(ev.event)), label);
                    // (a running GOAL_HIDE (play_hide.rs) is ended and erased the same way)
                    hide::erase(m, g.as_deref_mut(), label, &format!("the higher {} takes over", event_name(ev.event)));
                    // (the base goal and the walk home are given up for it, as a fight's start does: they start again after)
                    m.goals.calm_over();
                    m.goals.alarm.goal = Some(Goal { id: goal, priority: ev.priority, subject: ev.subject, point: s.point, way: s.way, ahead: s.ahead, phase: s.phase, time: 0.0 });
                    if let Some(q) = m.goals.alarm.queue.iter_mut().find(|q| q.event == ev.event && q.subject == ev.subject) {
                        q.own = true;
                    }
                    if log {
                        let name = if goal == GOAL_INVESTIGATE { "GOAL_INVESTIGATE" } else { "GOAL_INVESTIGATE_GUARD" };
                        println!("t={now:.2} brain {label}: {} draws {name} (priority {}): it {}", event_name(ev.event), ev.priority,
                                 if s.phase == Phase::Turn { "turns toward the way to the point first" } else { "runs to the point" });
                    }
                    return;
                }
                (prev, found, Err(why)) => {
                    (m.goals.alarm.prev, m.goals.alarm.found) = (prev, found);
                    if log {
                        println!("t={now:.2} brain {label}: {} draws goal {goal}: refused, {why}", event_name(ev.event));
                    }
                    refused.push(goal);
                }
            },
            // (GOAL_HIDE's and GOAL_HIDE_SLOPPY's start, play_hide.rs: it ends the goals it runs over itself, and sets the retry
            // timer when it finds no point or no route)
            hide::GOAL_HIDE | hide::GOAL_HIDE_SLOPPY => match hide::start(m, g.as_deref_mut(), cover, leash, goal, ev.event, ev.subject, ev.priority, &out.learned, everyone, label) {
                Ok(()) => {
                    // (the INVESTIGATE goal under it is erased too: its route was replaced by HIDE's)
                    erase(m, "GOAL_HIDE's event outranks it", label);
                    if let Some(q) = m.goals.alarm.queue.iter_mut().find(|q| q.event == ev.event && q.subject == ev.subject) {
                        q.own = true;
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
                    let (name, whose) = match other {
                        GOAL_TURN => ("GOAL_TURN", ""),
                        GOAL_PURSUE => ("GOAL_PURSUE", " (a contact the event made is fought, pursued, by play_goals.rs)"),
                        GOAL_FOLLOW_HOLD_BACK => ("GOAL_FOLLOW_HOLD_BACK", ""),
                        _ => ("a goal", ""),
                    };
                    println!("t={now:.2} brain {label}: {} draws {name} ({other}): not run by the demo{whose}, struck out", event_name(ev.event));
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
        // (the posted event reaches the brain's own handler either way: the relay to the scripts, #450)
        relay(m, s);
        if log {
            println!("t={now:.2} brain {label}: {} spawns {}", event_name(ev.event), event_name(s));
        }
    }
}

/// The point `subject` names at this call (FUN_000329f0): the object slot's world point when the event carried one
/// (the alarms': the goal record's +0x14, fixed for the goal's life), else the contact's own world point as it is now
/// (char+0x24c, read at each call: the goal record's contact slot, for an event whose kind isn't 0); none for neither.
fn subject_point(subject: Subject, everyone: &[follow::Lead]) -> Option<u32> {
    match subject {
        Subject::Point(p) => Some(p),
        Subject::Contact(w) => everyone.iter().find(|l| l.who == w).and_then(|l| l.point),
        // (a position event's record has no point and no contact: the getter answers 0, #389)
        Subject::Position(_) | Subject::None => None,
    }
}

/// GOAL_INVESTIGATE's start (0x32890) or GOAL_INVESTIGATE_GUARD's alone (0x33ea0) for `subject`, the goal's id `id`:
/// its point (`subject_point`); GOAL_INVESTIGATE refuses a point outside the home area (FUN_00023630: this goal's start
/// alone, neither GUARD's nor CLOSE's has the test); the turn (`guard_turn`), which INVESTIGATE_GUARD needs to start at
/// all (it resets the goal's route first, FUN_0004e8f0 in FUN_000337f0: the route the patrol or the walk home left is
/// stopped); else INVESTIGATE_CLOSE's start (a route to the point, 0x32aa0). What it made of the event, or why it
/// refuses.
fn start(m: &mut Player, g: Option<&mut Graph>, leash: &goals::Leash, id: i64, subject: Subject, everyone: &[follow::Lead], label: &str) -> Result<Started, String> {
    let Some(g) = g else { return Err("this map has no world points".into()) };
    let Some(point) = subject_point(subject, everyone) else { return Err("the event carries no point, and its contact has none of its own (FUN_000329f0)".into()) };
    let at = g.nodes[point as usize].at;
    if id == GOAL_INVESTIGATE && !leash.inside(at) {
        return Err(format!("the point {} is outside its home area ({:.1} m across round {})", self::label(g, point), leash.radius,
                           leash.at.map_or("nowhere".into(), |h| format!("({:.1}, {:.1})", h.x, h.z))));
    }
    if let Some((way, ahead)) = guard_turn(m, g, point, label) {
        routes::stop(m, g);
        return Ok(Started { point, phase: Phase::Turn, way, ahead });
    }
    if id == GOAL_INVESTIGATE_GUARD {
        return Err("it needs no turn (it faces the way already, or the point is one it turned to)".into());
    }
    close_start(m, g, point)?;
    Ok(Started { point, phase: Phase::Close, way: Vec2::ZERO, ahead: at })
}

/// INVESTIGATE_CLOSE's start (0x32aa0): a route from the character's place to the point (FUN_000416a0), started
/// (FUN_00025730); none refuses the goal. (It also sets brain+0x1d8 to 1.1, 0x32b35, its end 1.0 again, 0x32b7c: the
/// sight factor FUN_000481c0 reads, 1.15 for every candidate while it runs; not modelled, #389's review.)
fn close_start(m: &mut Player, g: &mut Graph, point: u32) -> Result<(), String> {
    routes::plan(m, g, Dest::Point(point), "GOAL_INVESTIGATE_CLOSE").map_err(|e| format!("no route to {} ({e:?})", label(g, point)))
}

/// INVESTIGATE_GUARD's start (0x33ea0): whether the brain turns before it goes, and how. The point's distance from
/// the character's position record must be over FLT_EPSILON and at most 200 m; the memory of the last point it
/// took (`guard_refuses`, read within MEMORY_FOR of the last facing point, `State::found`); for a point under 80 m the
/// memory takes it, a route is searched within 80 m (FUN_00041660) and its first point (`first_waypoint`) is what
/// it turns toward (finding one sets the memory's clock); a farther point, or none found, turns toward the event's
/// contact if it sees it (not modelled: none). FUN_000339c0 then asks FUN_000337f0 whether the facing is within acos
/// 0.98 of the way (the horizontal bearing from the position record): 0 (no turn) if it is, else the turn starts:
/// the horizontal way (stored) and the place 10 m along it from the character's position (the route's one entry),
/// both fixed now. None for no turn.
fn guard_turn(m: &mut Player, g: &Graph, point: u32, label: &str) -> Option<(Vec2, Vec3)> {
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
    let remembered = m.goals.alarm.prev.filter(|_| remembers(m.goals.alarm.found, now));
    if let Some(why) = remembered.and_then(|prev| guard_refuses(me, p, prev)) {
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
    m.goals.alarm.found = Some(now);
    let to = face - me;
    if facing_ok(aim_yaw(m), to) {
        if log {
            println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: it faces the way to the point already (within acos 0.98): no turn");
        }
        return None;
    }
    if log {
        println!("t={now:.2} brain {label}: INVESTIGATE_GUARD's start: it turns toward ({:.1}, {:.1}), the first point of the way to {}", face.x, face.z, self::label(g, point));
    }
    let way = Vec2::new(to.x, to.z).normalize_or_zero();
    Some((way, m.position + Vec3::new(way.x, 0.0, way.y) * TURN_AHEAD))
}

/// One frame of the goal (GOAL_INVESTIGATE's update FUN_00032980, INVESTIGATE_GUARD's 0x34320 and CLOSE's
/// 0x32b90): the turn is GOAL_TURN's (0x33c80), done once the aim frame faces the stored way within acos 0.98 (the
/// facing it tests is the +0x1b4 object's vtable +0x30, 0x10fbf0: the aim frame char+0x5bc, not the body), or at once
/// when the character push steers it, a deathmatch bot's (`goals::go_turn`, 0x33dad, #951), or after
/// TURN_LIMIT s (the demo's own guard). Until then it steers toward the place 10 m along the way, fixed when it
/// began, at mode 2; the AI update's FUN_00019ed0 turns the aim frame toward that steering at the view's rate and,
/// the turn route at brain+0x684 being set, moves the character forward along the aim frame (char+0x5e8 = (0, 0,
/// -|dir|)) instead of FUN_00019af0's turned move: so the walk bends round with the view and the test ends it with
/// the view, whatever the body (take04: 1.14 s from INVESTIGATE's first row to CLOSE's first step, 1.6 m from where it
/// stood; its 0.86 s is the body's rows: `goals::go_turn`; the body follows its move as the game's does, FUN_001195c0's
/// request and the step at 0x11d7fb, `steer`, #444).
/// INVESTIGATE then starts
/// CLOSE: its start asks for the point again (0x32ad5: `subject_point`, a contact's own point as it is now, no
/// leash test) and plans the route to it, refused (no point, no route): the goal fails; CLOSE walks its route at 2 m
/// at the run and is done at its end, without planning it again. A route another goal dropped meanwhile is planned
/// again to the point CLOSE took, the point reached within ARRIVE being the end (the demo's).
///
/// **The frame the facing test passes commands no move** (#444): GOAL_TURN's update returns 2 there without calling
/// FUN_000255d0 or FUN_0004d970 (0x33d22), GUARD's update takes CLOSE's start in that same frame (0x32aa0: the route
/// planned and started, nothing walked), and CLOSE's update walks from the next. So the steering direction the AI
/// update kept (brain+0x1cc, 0x1b3fb) is empty when CLOSE first walks, and FUN_00019af0 takes its direction as it is
/// (its last direction's square under 0.1): the move snaps to the route's first leg, however far from the view that
/// is, and the pick against the view that the turn left makes the first steps a back step when the leg lies behind it
/// (take04's BACKSTEP and MOVE_RIGHT_BACK_SLOW, take09 shot 2's). The view is kept as the turn left it (FUN_00019ed0 with a
/// zero direction turns nothing: `Avoid::keep_view`).
fn update(m: &mut Player, g: &mut Graph, goal: &mut Goal, everyone: &[follow::Lead], label: &str, dt: f32) -> goals::Status {
    let (now, log) = (m.sim_time, log_on());
    goal.time += dt;
    if goal.phase == Phase::Turn {
        let way = Vec3::new(goal.way.x, 0.0, goal.way.y);
        let facing = aim_yaw(m);
        let mut pushed = false;
        if !facing_ok(facing, way) && goal.time < TURN_LIMIT {
            // (the steering toward the turn route's place, then the AI update's view turn, the move along the view and the
            // body after it)
            pushed = goals::go_turn(m, Some(g), goal.ahead, Move { mode: TURN_MODE, clamp: true, near: false }, dt);
            if !pushed {
                return goals::Status::Running;
            }
        }
        if log {
            println!("t={now:.2} brain {label}: {} has turned ({:.1} s{}; the body {:.0} degrees off the way)", goal_name(goal), goal.time,
                     if pushed { ": over, pushed off a character by it (0x33dad)" } else if facing_ok(facing, way) { "" } else { ": given up (the demo's guard)" },
                     Vec2::new(-m.yaw.sin(), -m.yaw.cos()).angle_to(goal.way).to_degrees().abs());
        }
        if goal.id == GOAL_INVESTIGATE_GUARD {
            return goals::Status::Done;
        }
        let Some(point) = subject_point(goal.subject, everyone) else {
            if log {
                println!("t={now:.2} brain {label}: GOAL_INVESTIGATE: CLOSE's start refuses: the event carries no point, and its contact has none of its own (FUN_000329f0)");
            }
            return goals::Status::Refused;
        };
        if log && point != goal.point {
            println!("t={now:.2} brain {label}: CLOSE's start asks for the point again (0x32ad5): {} now, {} when the goal began", self::label(g, point), self::label(g, goal.point));
        }
        goal.point = point;
        match close_start(m, g, point) {
            Ok(()) => (goal.phase, goal.time) = (Phase::Close, 0.0),
            Err(why) => {
                if log {
                    println!("t={now:.2} brain {label}: GOAL_INVESTIGATE: CLOSE's start refuses: {why}");
                }
                return goals::Status::Refused;
            }
        }
        // (the frame the test passed asks for no move; the view stays as the turn left it)
        m.router.avoid.keep_view();
        return goals::Status::Running;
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

/// GOAL_INVESTIGATE pushed by a level's ai-trigger (#655, play_ai_triggers.rs): a record with a world point and no object, run
/// from the brain's goal stack rather than drawn from the calls' queue. The same goal as an event's (`Goal`), with no event:
/// its point is the record's +0x14 (FUN_000329f0 reads it as the object slot), and nothing outranks or erases it while it runs
/// (the goal machine takes no event over a record with +0x88 bit 13, 0x3b3bc-0x3b3e1).
#[derive(Clone, Debug)]
pub struct Scripted(Goal);

impl Scripted {
    /// What it is doing, for the log: turning first (GUARD's start found a way to turn to) or running to the point (CLOSE).
    pub fn doing(&self) -> &'static str {
        match self.0.phase {
            Phase::Turn => "turns toward the way to the point first",
            Phase::Close => "runs to the point",
        }
    }
}

/// GOAL_INVESTIGATE's start (0x32890) for a level's ai-trigger record whose world point is `point` (a node of `g`; #655): the
/// start of an event's goal (`start`) with that point in the object slot. Refused when the point lies outside the brain's home
/// area `leash` (FUN_00023630 at 0x328c4); then GUARD's start (0x33ea0, `guard_turn`), whose turn a point 80 m off or more never
/// gets, as a scripted record has no event copy for the seen contact it would turn to (FUN_000125b0 gives 0 for a record with
/// bit 13 and +0x19 clear, 0x34205; todo/234-npc-squads/655-code-answers.md §1c); else CLOSE's start (0x32aa0), a route to the
/// point, none refusing it. The goal, or why it refuses. (The priority isn't one: no event drew it.)
pub fn scripted_start(m: &mut Player, g: &mut Graph, leash: &goals::Leash, point: u32, label: &str) -> Result<Scripted, String> {
    let subject = Subject::Point(point);
    let s = start(m, Some(g), leash, GOAL_INVESTIGATE, subject, &[], label)?;
    Ok(Scripted(Goal { id: GOAL_INVESTIGATE, priority: 0.0, subject, point: s.point, way: s.way, ahead: s.ahead, phase: s.phase, time: 0.0 }))
}

/// One frame of a scripted GOAL_INVESTIGATE (`update`): the turn when it has one, then CLOSE's run to the point at mode 3
/// (holder+0x5f8, which the start sets to 3 at 0x32890 and CLOSE's update hands FUN_0004d970 at 0x32c54), done at the route's
/// end (0x32b90 returns 2 there).
pub fn scripted_update(m: &mut Player, g: &mut Graph, goal: &mut Scripted, label: &str, dt: f32) -> goals::Status {
    update(m, g, &mut goal.0, &[], label, dt)
}

/// A scripted goal (play_ai_triggers.rs) takes the brain over: the goal and its queue go (the goal table's end,
/// the stack popped to its bottom). Not done: a covering record isn't a pop, and FUN_00055c00 erases nothing under a
/// scripted top, so in the game INVESTIGATE's record stays under it and the goal machine starts it again at the pop;
/// the demo drops it here, where GOAL_ALERT keeps its event to start again (`alert::interrupted`, #389's review).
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

/// The `BF_TEST_ALARM` entries already posted, by their text (`test_hook`).
static HOOK_DONE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// BF_TEST_ALARM=<s>,<name>[,long|death|cant][;<s>,<name>[,long|death|cant]...]: at s seconds (the player's clock) the level
/// character whose brain is named `name` (`Brain::label`, as BF_BRAIN_LOG names it; contains, any case) posts
/// EVT_ALARM_CLOSE_RANGE at 15 m with the controlled character's own world point as its subject, as its attack
/// goal's start would (`call`); with `long`, EVT_ALARM_LONG_RANGE at 40 m with the controlled character as the
/// contact, as GOAL_ALERT's start does (#389); with `death`, EVT_FRIEND_DEATH_NOISE at 15 m with the controlled
/// character as its killer, as its death would, without the character dying; with `cant`, EVT_DEBUG1 (93) to its own
/// brain about the controlled character (play_hide.rs `post`, #453), as the attack goals post it for a target out of
/// reach: a call to stage at a moment of the test's choosing, without a fight. Run at the start of play.rs `update_player`, before the characters step.
pub fn test_hook(player: &Player, squad: &mut [Player]) {
    let Ok(spec) = std::env::var("BF_TEST_ALARM") else { return };
    let Ok(mut done) = HOOK_DONE.lock() else { return };
    let now = player.sim_time;
    for entry in spec.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        let mut parts = entry.split(',').map(str::trim);
        let (Some(Ok(at)), Some(name)) = (parts.next().map(str::parse::<f32>), parts.next().map(str::to_ascii_lowercase)) else { continue };
        let kind = parts.next().unwrap_or("");
        if now < at || done.iter().any(|d| d == entry) {
            continue;
        }
        for m in squad.iter_mut().filter(|m| !m.dead && m.brain.as_ref().is_some_and(|b| !b.follows() && b.label().to_ascii_lowercase().contains(&name))) {
            let label = m.brain.as_ref().map(|b| b.label().to_string()).unwrap_or_default();
            match kind {
                "long" => post(m, EVT_ALARM_LONG_RANGE, LONG_RADIUS, Subject::Contact(player.who()), "BF_TEST_ALARM long", &label),
                "death" => post(m, EVT_FRIEND_DEATH_NOISE, DEATH_RADIUS, Subject::Contact(player.who()), "BF_TEST_ALARM death", &label),
                "cant" => hide::post(m, player.who(), missile::root_point(player), "BF_TEST_ALARM cant", &label),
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
    use bf_viewer::bf::level::WorldPoint;
    use bf_viewer::bf::nav::{Entry, Node};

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

    /// The bearing test is horizontal (0x34099-0x34135): a point on the same horizontal bearing as the last one
    /// but far above it is refused, though its 3D bearing is nowhere near (cosine 0.51), and one straight above the
    /// character, with no horizontal bearing, passes.
    #[test]
    fn the_memorys_bearing_is_horizontal() {
        let me = Vec3::ZERO;
        let prev = Vec3::new(0.0, 0.0, -20.0);
        let above = Vec3::new(0.0, 17.0, -10.0);
        assert!(((above - me).normalize().dot((prev - me).normalize()) - 0.51).abs() < 0.01, "the 3D cosine is 0.51");
        assert_eq!(guard_refuses(me, above, prev), Some("it is on nearly the same bearing as the last point it turned to"));
        assert!(guard_refuses(me, Vec3::new(0.0, 12.0, 0.0), prev).is_none(), "straight up has no bearing");
    }

    /// What the rest of the brain holds (the `default` entries): EVT_BASE always, and the walk home's, the fight's,
    /// PATH_TOWARD_HOME's and GOAL_ALERT's events with their priorities; `outrank` is the highest of them (what it was before
    /// #450 listed them: 1, 1.5, 18, 20.19, GOAL_ALERT's own). The fight's is the pick's EVT_ENEMY_SEEN, or the lost target's
    /// event a REPOSITION or PURSUE runs on after the give-up (#547).
    #[test]
    fn the_rest_of_the_brain_is_listed_with_its_priorities() {
        let seen = Some(goals::EVT_ENEMY_SEEN);
        assert_eq!(rest(None, false, None, false), vec![(EVT_BASE, 1.0)]);
        assert_eq!(rest(None, false, None, true), vec![(EVT_BASE, 1.0), (EVT_RETURN_HOME, 1.5)]);
        assert_eq!(rest(None, false, seen, false), vec![(EVT_BASE, 1.0), (goals::EVT_ENEMY_SEEN, 18.0)]);
        assert_eq!(rest(None, false, Some(goals::EVT_TGT_LOST_SIGHT), false), vec![(EVT_BASE, 1.0), (goals::EVT_TGT_LOST_SIGHT, 17.5)]);
        assert_eq!(rest(Some(26.0), true, seen, true).len(), 5);
        assert_eq!(outrank(None, false, None, false), 1.0);
        assert_eq!(outrank(None, false, None, true), 1.5);
        assert_eq!(outrank(None, false, seen, true), 18.0);
        assert_eq!(outrank(None, false, Some(goals::EVT_SHOT_BLOCKAGE), true), 17.4);
        assert_eq!(outrank(None, true, seen, true), 20.19);
        assert_eq!(outrank(Some(26.0), false, None, false), 26.0);
    }

    /// The brain's handler hands each message to the event-triggers as it takes it (0x3dd57-0x3dd80): a heard noise is
    /// relayed as it joins the inbox, the relays are kept in the order they came and taken once.
    #[test]
    fn a_heard_noise_is_relayed_once() {
        let mut u = Player::new(3);
        hear(&mut u, 48, Subject::Contact(Who::Squad(3)), Who::Squad(3));
        relay(&mut u, 52);
        assert_eq!(waiting(&u).len(), 1, "the noise joined the inbox");
        assert_eq!(take_relayed(&mut u), vec![48, 52]);
        assert!(take_relayed(&mut u).is_empty());
    }

    /// #951: the noises and the calls about whom a deathmatch bot's hunt knows of, himself or the world point he has as his own, are passed over. The same
    /// about anyone else or no one, and any other event about him, a friend's death by his hand, wait on; so does everything when it knows of nobody.
    #[test]
    fn what_a_bot_hears_of_whom_it_knows_of_is_passed_over() {
        // (him it knows of, whose own point is 4, and another at 5)
        let everyone = [(2, 4), (3, 5)].map(|(id, point)| {
            let mut u = Player::new(3);
            u.npc = Some(testtools::Npc { id, fight: true, face: 0.0, follow: false });
            u.router.own.point = Some(point);
            follow::Lead::of(&u)
        });
        let [him, other] = everyone.map(|l| l.who);
        let (shot, step) = (hearing::EVT_SOUND_WEAPON_FIRE, hearing::EVT_SOUND_QUIET_UNIDENTIFIED);
        let gone = [(shot, Subject::Contact(him)), (step, Subject::Contact(him)), (EVT_ALARM_CLOSE_RANGE, Subject::Point(4)),
                    (EVT_ALARM_LONG_RANGE, Subject::Contact(him))];
        let kept = [(shot, Subject::Contact(other)), (step, Subject::Contact(other)), (EVT_ALARM_CLOSE_RANGE, Subject::Point(5)),
                    (EVT_ALARM_CLOSE_RANGE, Subject::Point(6)), (EVT_ALARM_LONG_RANGE, Subject::Position(Vec3::ZERO)),
                    (EVT_FRIEND_DEATH_NOISE, Subject::Contact(him))];
        let mut m = Player::new(3);
        for (event, subject) in [&gone[..], &kept[..]].concat() {
            hear(&mut m, event, subject, other);
        }
        pass_over(&mut m, &[], &everyone, "test");
        assert_eq!(waiting(&m), [&gone[..], &kept[..]].concat(), "it knows of nobody");
        pass_over(&mut m, &[him], &everyone, "test");
        assert_eq!(waiting(&m), kept, "it knows of him");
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

    /// A goal that is erased leaves its event queued without it (FUN_00055da0 erases the record, not the event): with
    /// the fight over it (18), a call's one-shot is dropped by the next decay pass and the guards' 86 at 15 (no decay)
    /// stays, to be drawn again when the fight is over.
    #[test]
    fn an_erased_goals_event_stays_queued_without_it() {
        let own = |q: Queued| Queued { own: true, ..q };
        let mut q = vec![own(queued(EVT_ALARM_CLOSE_RANGE, 14.3, true))];
        disown(&mut q);
        assert!(!q[0].own);
        assert_eq!(decay(&mut q, 18.0), vec![EVT_ALARM_CLOSE_RANGE]);
        assert!(q.is_empty(), "the one-shot is gone");
        let mut q = vec![own(queued(EVT_FRIEND_DEATH_NOISE, 15.0, false))];
        disown(&mut q);
        assert!(decay(&mut q, 18.0).is_empty(), "no decay: it stays");
        assert_eq!(q.len(), 1);
        assert!(!q[0].own, "and is no goal's, so the draw takes it again once nothing outranks it");
    }

    /// `outrank` (#389): GOAL_ALERT's 26 over the fight's 18 and the walk home's 20.19 while it runs or waits; without
    /// it the rest as before.
    #[test]
    fn alert_outranks_the_fight_and_the_walk_home() {
        let seen = Some(goals::EVT_ENEMY_SEEN);
        assert_eq!(outrank(None, true, seen, true), 20.19);
        assert_eq!(outrank(None, false, seen, false), 18.0);
        assert_eq!(outrank(Some(26.0), true, seen, false), 26.0);
        assert_eq!(outrank(Some(26.0), false, None, false), 26.0);
    }

    /// GOAL_ALERT's state-2 post carries a bare position (FUN_00023a80): no point for GOAL_INVESTIGATE (FUN_000329f0
    /// answers 0), which refuses it.
    #[test]
    fn a_bare_position_gives_no_point() {
        assert_eq!(subject_point(Subject::Position(Vec3::new(1.0, 2.0, 3.0)), &[]), None);
        assert_eq!(subject_point(Subject::Point(7), &[]), Some(7));
    }

    /// The memory is read within a second of the last facing point only (todo/387: take13 / take15's footstep 0.5 s on
    /// refused, take09's second shot 8 s on turned again), and never before the first.
    #[test]
    fn the_guards_memory_lasts_a_second() {
        assert!(!remembers(None, 100.0));
        assert!(remembers(Some(10.0), 10.52));
        assert!(!remembers(Some(10.0), 11.0));
        assert!(!remembers(Some(10.0), 18.14));
    }

    /// The handler's 48 case asks its line only for a shot at its queue's front, over what the rest of the brain holds:
    /// an idle brain (1) says it, one fighting (18) or investigating a call (14.3 queued) doesn't.
    #[test]
    fn the_heard_shots_line_needs_the_front() {
        let shot = Call { event: hearing::EVT_SOUND_WEAPON_FIRE, subject: Subject::Contact(Who::Squad(3)), from: Who::Squad(3), at: 0.0 };
        let queued = |event: i64, priority: f32| Queued { event, priority, one_shot: true, subject: Subject::Contact(Who::Squad(3)), from: Who::Squad(3), own: false };
        assert!(heard_shot(&[queued(hearing::EVT_SOUND_WEAPON_FIRE, 13.0)], &shot, 1.0));
        assert!(!heard_shot(&[queued(hearing::EVT_SOUND_WEAPON_FIRE, 13.0)], &shot, 18.0));
        assert!(!heard_shot(&[queued(EVT_ALARM_CLOSE_RANGE, 14.3), queued(hearing::EVT_SOUND_WEAPON_FIRE, 13.0)], &shot, 1.0));
        let step = Call { event: hearing::EVT_SOUND_QUIET_UNIDENTIFIED, ..shot };
        assert!(!heard_shot(&[queued(hearing::EVT_SOUND_QUIET_UNIDENTIFIED, 9.0)], &step, 1.0), "a footstep asks nothing");
    }

    /// The turn's aim frame at the e23 Ugly's view rate (1.8 x its 90 degrees a second: `Sensor::view_rate`), from a stand,
    /// at the capture's 15 fps: 170 degrees come within acos 0.98 in about 1.2 s, as the takes' 161-173 in 1.18-1.29 s
    /// (todo/387 take05, take08-12), and 97 in about 0.8 (take07's 0.79).
    #[test]
    fn the_turn_takes_the_takes_time() {
        let time_for = |degrees: f32| {
            let way = Vec2::new(-(degrees.to_radians()).sin(), -(degrees.to_radians()).cos());
            let mut v = avoid::View::default();
            let (dt, mut t) = (1.0 / 15.0, 0.0);
            while !facing_ok(v.yaw, Vec3::new(way.x, 0.0, way.y)) && t < 5.0 {
                v.turn_at(way, avoid::move_size(TURN_MODE), dt, 90f32.to_radians() * 1.8);
                t += dt;
            }
            t
        };
        let (t170, t97) = (time_for(170.0), time_for(97.0));
        assert!((1.05..1.35).contains(&t170), "{t170}");
        assert!((0.6..0.95).contains(&t97), "{t97}");
    }

    /// #951: a deathmatch bot's turn is over in the frame the character push steers it, as the game's is (0x33dad): someone within 1.5 m of it and ahead.
    /// A look-around is done with that, and GOAL_INVESTIGATE runs on to its point. With no one there, or only behind it, it turns on; so does any other
    /// character's turn, whoever is there.
    #[test]
    fn a_bots_turn_is_over_where_someone_pushes_it() {
        // (it faces -z at the origin, the way it is to turn to is +x)
        let (ahead, behind) = (Vec3::new(0.3, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.2));
        for (bot, near, over) in [(true, vec![ahead], true), (true, vec![], false), (true, vec![behind], false), (false, vec![ahead], false)] {
            for id in [GOAL_INVESTIGATE_GUARD, GOAL_INVESTIGATE] {
                let mut m = Player::new(3);
                m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
                (m.router.bot, m.router.own.point) = (bot, Some(0));
                m.router.avoid.near = near.clone();
                let mut g = Graph::new(&[world_point(1, 0.0, &[2]), world_point(2, 10.0, &[1])]);
                let mut goal = Goal { id, priority: 13.0, subject: Subject::Point(1), point: 1, way: Vec2::X, ahead: Vec3::X * TURN_AHEAD, phase: Phase::Turn, time: 0.0 };
                let status = update(&mut m, &mut g, &mut goal, &[], "test", 1.0 / 15.0);
                let what = format!("a bot: {bot}, others at {near:?}, goal {id}");
                if !over {
                    assert_eq!((status, goal.phase == Phase::Turn), (goals::Status::Running, true), "{what}: it turns on");
                } else if id == GOAL_INVESTIGATE_GUARD {
                    assert_eq!(status, goals::Status::Done, "{what}");
                } else {
                    assert_eq!((status, goal.phase == Phase::Close, m.router.walking()), (goals::Status::Running, true, true), "{what}: it runs to the point");
                }
            }
        }
    }

    /// A plain world point named `name` at (`x`, 0, 0), linked to those named.
    fn world_point(name: u32, x: f32, links: &[u32]) -> WorldPoint {
        WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0, links: links.to_vec(), state: nav::VALID, cover: None }
    }

    /// A graph of points of the kinds given, one each, at x = 0, 1, 2...
    fn points(kinds: &[u8]) -> Graph {
        let mut g = Graph::default();
        for (i, &kind) in kinds.iter().enumerate() {
            g.nodes.push(Node { name: i as u32, kind, at: Vec3::new(i as f32, 0.0, 0.0), flags: 0, radius: -1.0, links: vec![], state: 0, cover: true, cover_point: None, dodged: false });
        }
        g
    }

    /// FUN_000332c0: a route's first point is passed over for the second when it is a door (kind 6) or a jump's or
    /// landing's (26, 27), never for a plain point, a landing the jump leads to (28) or a route of one entry.
    #[test]
    fn the_turn_goes_by_the_second_point_after_a_door() {
        let entries = [Entry { at: Vec3::new(10.0, 0.0, 0.0), point: Some(0) }, Entry { at: Vec3::new(20.0, 0.0, 0.0), point: Some(1) }];
        let (first, second) = (Some(Vec3::new(10.0, 0.0, 0.0)), Some(Vec3::new(20.0, 0.0, 0.0)));
        assert_eq!(first_waypoint(&points(&[nav::kind::WORLD, nav::kind::WORLD]), &entries), first);
        assert_eq!(first_waypoint(&points(&[nav::kind::DOOR, nav::kind::WORLD]), &entries), second, "a door");
        assert_eq!(first_waypoint(&points(&[nav::kind::JUMP, nav::kind::WORLD]), &entries), second, "a jump's take-off");
        assert_eq!(first_waypoint(&points(&[nav::kind::LANDING, nav::kind::WORLD]), &entries), second, "a landing");
        assert_eq!(first_waypoint(&points(&[nav::kind::LANDING_2, nav::kind::WORLD]), &entries), first, "the landing a jump leads to");
        assert_eq!(first_waypoint(&points(&[nav::kind::DOOR]), &entries[..1]), first, "a door with nothing after it");
        assert_eq!(first_waypoint(&points(&[]), &[Entry { at: Vec3::X, point: None }]), Some(Vec3::X), "an entry that is no point");
        assert_eq!(first_waypoint(&points(&[]), &[]), None);
    }
}
