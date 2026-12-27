//! Special uses (#145; todo/145-hawk-actions spec.md, leads.md §2, and todo/145-tex-disarm spec.md,
//! answers.md): the objects with reticule-action 6 (RACT_SPECIAL_USE) that a character with the
//! object's special action uses through a countdown, and that the controlled character orders the
//! squad member who has it to use. Hawk's System Bypass (SA_SYSTEM_BYPASS 1) on the consoles, and
//! Tex's disarm (SA_DISARM 3) on the armed Sentries (play_sentry.rs: every armed one is a 5 s disarm
//! target, 2 s for one a character set down), which shares all of it but his start motion (his
//! skill's +0x8c, 0x13d930: the low set on a mine), the walk's end (no use point on a mine: 1.0 m
//! and no snap), the gun's grab (e094eb7b) and the mine it ends on (disarmed, then picked up). Written
//! from default.xbe's code (the addresses are in the comments and in viewer/docs/code-map/) and
//! checked against the takes (todo/145-hawk-actions: take01 her own, take02 and take13 the order,
//! take04 and take05 the cancel, take14 a hit, take15 her death; todo/28-tutorial take20 and take09
//! Tex's three disarms).
//!
//!  - **The objects** (`bf::level::SpecialAction`): e05's console h_e2b59f15 and radar target
//!    h_0a86839d, e13's panel h_14908485 (120 s), m08_b's panel h_1ccbf2eb; all action 1, the high
//!    variant. The use tracker takes them as it takes a console (play_usables.rs).
//!  - **The prompt** (FUN_000aa600's RACT 6 cases, the text FUN_000aa3b0's; `Case`): the controlled
//!    character with the action: "Hold [X] to bypass  (Moderate)." (h_19b09427 "to %s %s." with the
//!    action word and the difficulty word, which has its own leading space: two spaces); else the
//!    first other living squad member with it: "Hold [X] to order Hawk to bypass  (Moderate)."
//!    (h_16899b66), or "console is in use." (h_08b11720, no glyph) once that member's use target is
//!    the object; nobody: no prompt and the ring red. During her own countdown "Hold [X] to cancel
//!    bypass." (h_f0a8fc00); from her use's start to the countdown none. The ring on the object is
//!    the in-use blue while her own use runs, red in the orderer's view (take13). No message for a
//!    refused hold ("Cannot use this skill", "Item in use": the code writes them, the takes never
//!    show one: spec §1 line 1). Who can (FUN_00121f10, FUN_00121f40) asks the member's skill too:
//!    Tex's +0x94 (0x13d8f0) refuses a mine his own squad set down, and his +0x80 (0x13d8d0) any
//!    disarm of an item, so nobody can order him to a mine: another member there gets the red ring
//!    and no prompt, and so does everyone at the squad's own mine (todo/145-tex-disarm answers Q1).
//!  - **The use** (FUN_00121860, then FUN_00120290 each frame; `SpecialUse`): X held 0.3 s, or the
//!    order's route ended. The walk to the object's use point (the run, full tilt, until within
//!    0.25 m; 1.0 m at an object without one, a mine), given up after 5 s or 0.9 s without moving;
//!    put on the point only at an object with one (FUN_0015a440); the turn to face the button (within
//!    0.025 rad: BEFORE_USE_OBJECT, 18, to the object's listeners); the start clip (the skill's +0x8c:
//!    Hawk's 0x13d230, MT 37 `bypass_start`; Tex's 0x13d930, MT 38 `disarm_hi_start` or, as on every
//!    armed mine, MT 39 `disarm_lo_start`; the gun stowed at its drop_weapon); at its end the
//!    countdown (special_action_start, 0x118d51) in the loop (`bypass_idle_hi`, `disarm_lo_idle`) for
//!    the object's time (5 s on three of the four consoles and on the level's mines); at 0 the
//!    object's +0x138 (0x122800): a console's USE_OBJECT (14) to the listeners (FUN_00158140), a
//!    mine's disarm first (0x14a3e0: `Player::disarmed`, play_sentry.rs `disarm`) and then its use
//!    sound and USE_OBJECT; and the end clip (`bypass_stop`, `disarm_lo_stop`), the gun back at its
//!    grab (Tex's e094eb7b, 0.70 s into his). A console stays usable; a disarmed mine is a pickup the
//!    walk-over takes (play_sentry.rs `take_disarmed`: "Sentry", PICKUP_OBJECT).
//!  - **The cancel** (FUN_00122870): X held 0.3 s while the countdown runs (the player controller's
//!    use branch, 0x134236: while a use runs it takes X and nothing else): ABORT_SPECIAL_USE (48) and
//!    the end clip (take04: the same `bypass_stop`, the gun back). Not before the countdown (take05),
//!    not for an orderer (take13).
//!  - **The order** (FUN_000a9710 without the action: GOAL_SPECIAL 25 on the member's brain; `Goal`,
//!    `think`): a route to the valid world point nearest the object, walked at the dash to within 2 m
//!    (FUN_00029f90), then the same use; the goal holds while it runs and ends with its countdown
//!    (back to the mode's goal). The orderer says its order line (ec753edd for a bypass) through the
//!    chatter gate.
//!  - **The ring** (the widget FUN_000c7660 / FUN_000c7b30; `ring_hud`): for up to two characters whose
//!    countdown runs and who live, the base ring h_05626ad2 and over it the segments of h_079bdeb6
//!    still lit, 64 x 64 at (52, 219), the action word over it; in every view (take02: Tex's).
//!  - **Hits and death** (take14, take15): a hit changes nothing; dead, the use freezes (no event, no
//!    end, the ring gone with the living test).
//!
//! Test hooks: the use and the order are X held (BF_TEST_USE) in front of the object as the
//! controlled character (BF_CHARACTER, BF_TEST_GOTO; Tex, the tutorial's controlled character, at its
//! three mines); BF_SPECIAL_LOG=1 logs the use's phases, its events, the countdown, the cancel and the
//! order's goal (=2 also each frame of the walk and the turn: the aim, how far off its point, the body
//! and its request); BF_SENTRY_LOG=1 the mine's disarm and pickup; BF_TRIGGER_LOG=1 shows the events
//! reach the level's triggers (e05's turret trigger: a controlled Hawk's USE_OBJECT gives the player
//! the turret, play_turret_control.rs, #476; an ordered Hawk's gives nobody anything; on the tutorial
//! a mine's USE_OBJECT opens its world points h_10ecb459, its PICKUP_OBJECT runs router446's "Use
//! Sentry Bombs to mine an area.").

use super::fonts::{record_text, Across, RecordText, BODY12};
use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use super::hud::{at, flipped, texture, HudImages, HudRoot};
use super::weapon_pickups::HOLD;
use super::*;
use bf_viewer::bf::character_type::CharacterType;
use bf_viewer::bf::nav::Graph;
use bf_viewer::bf::triggers::sig;

/// SA_SYSTEM_BYPASS (the SA_ table 0x3bec64: 0 NONE, 1 SYSTEM_BYPASS, 2 BARRIER_BASH, 3 DISARM, 4
/// SILENT_KILL): Hawk's special use, the one the four placements ask for.
pub const SA_SYSTEM_BYPASS: i64 = 1;
/// SA_BARRIER_BASH (the same table): Tex's skill starts it with MT 37 (0x13d930), but no type's
/// `<combat-skill>` list has it and no object asks for it.
const SA_BARRIER_BASH: i64 = 2;
/// SA_DISARM (the same table): Tex's special use (his `<combat-skill>` list "3"), the action every
/// armed Sentry has (0x147620 and FUN_00147570 write it at +0x110; play_sentry.rs).
pub const SA_DISARM: i64 = 3;
/// The action words by SA_ (the table 0x400c6c: h_1672f34c "none", h_0b9b6173 "bypass", h_03033757
/// "bash", h_e91c79bf "disarm", h_e0dbee1d "Silent Kill"): the prompt's A and the ring's label.
const ACTION_WORDS: [(u32, &str); 5] = [(0x1672_F34C, "none"), (0x0B9B_6173, "bypass"), (0x0303_3757, "bash"), (0xE91C_79BF, "disarm"),
                                        (0xE0DB_EE1D, "Silent Kill")];
/// The difficulty words of an object's time (FUN_000aa340: at or under 0, 2.5 (0x3a5044), 7.5
/// (0x3a5040) and 15 (0x3a500c) s; above, the last), each with its own leading space in the string
/// table: " (Very Easy)" h_f04ed2c0, " (Easy)" h_034dd808, " (Moderate)" h_08658e99, " (Hard)"
/// h_1bb20b3b, " (Very Hard)" h_e8b101f3.
const DIFFICULTY: [(f32, u32, &str); 4] = [(0.0, 0xF04E_D2C0, " (Very Easy)"), (2.5, 0x034D_D808, " (Easy)"), (7.5, 0x0865_8E99, " (Moderate)"),
                                           (15.0, 0x1BB2_0B3B, " (Hard)")];
const VERY_HARD: (u32, &str) = (0xE8B1_01F3, " (Very Hard)");
/// The prompt's formats (FUN_000aa600's RACT 6 cases, string table): h_19b09427 "to %s %s." (the
/// action word, the difficulty), h_16899b66 "to order %s to %s %s." (the member's name, the word,
/// the difficulty), h_08b11720 "%s is in use." (the object's name), h_f0a8fc00 "to cancel %s." (the
/// word).
const S_TO_ACT: u32 = 0x19B0_9427;
const S_TO_ORDER: u32 = 0x1689_9B66;
const S_IN_USE: u32 = 0x08B1_1720;
const S_TO_CANCEL: u32 = 0xF0A8_FC00;
/// The orderer's line by SA_ (FUN_000a9710 after the goal's push: bypass ec753edd, bash e004aa19,
/// disarm 0ef22611; tex_chatter.xml's h_ec753edd has the sound h_f524dcc5). Whether the takes' Tex
/// said it isn't settled (take13's chatter log has no gate call for it: spec §2.6, Q6); it goes
/// through the gate as any line.
const ORDER_LINES: [u32; 4] = [0, 0xEC75_3EDD, 0xE004_AA19, 0x0EF2_2611];
/// The walk's budget (s): FUN_00120290's +0x620, 5.0 (0x40a00000) as the walk starts, run down in
/// its phases 1-3; at 0 or below the use is given up (FUN_000c4f10: the links cleared, no event).
const WALK_BUDGET: f32 = 5.0;
/// Standing still in the walk (+0x624, 0.9 = 0x3f666666): run down while a frame's move is under
/// STILL_MOVE (its square, 0.001, in the game's 30 Hz frame: GAME_HZ); run out, the budget is set
/// to -dt and the use given up.
const STILL_TIME: f32 = 0.9;
const STILL_MOVE: f32 = 0.001;
const GAME_HZ: f32 = 30.0;
/// The walk's arrival radius (m, across, from the character's node: FUN_00120b60): 0.25 at an object
/// whose model has the use point h_ee389721 ([0x3a5028]), else 1.0 ([0x3a4f78]): a mine, whose model
/// h_075885e5 has only h_ea5e02f2, so the walk, the turn and the facing all go to its node
/// (todo/145-tex-disarm answers Q3).
const RADIUS_POINT: f32 = 0.25;
const RADIUS_PLAIN: f32 = 1.0;
/// The facing test (FUN_001209c0 on FUN_001209f0): the aim's flat forward (0x10fbf0) within this of
/// the flat way from the character to the button (rad) ends the arrival's phase (use kinds 4-6 skip
/// it); then BEFORE_USE_OBJECT, and the wait raised to at least the object's +0x150 (0 on the four).
const FACING: f32 = 0.025;
/// The wait before the start clip (+0x628, 0.25 from FUN_00121860, run down from the use's start).
const WAIT: f32 = 0.25;
/// The use's turn of the aim (FUN_0011caa0 at 0x11d0e6-0x11d6fc, every frame the character has a use
/// target, char+0x638, and the scope's re-aim isn't running): the yaw rate char+0x5f8 = the signed
/// angle from the aim's flat forward (0x10fbf0) to the flat way to FUN_00120ad0's point (the walk's
/// point in the walk, from the arrival the object's button: FUN_0015a480, its h_10f81d34 hardpoint) /
/// dt x AIM_SHARE ([0x3a4f74]), clamped to +- the type's turn-rate (type+0x2d0: h_1182c05d in degrees
/// a second, Hawk's 90), and 0 under AIM_LEAST rad/s ([0x3a4f94]); FUN_00119fa0 then turns the view
/// frame by char+0x7ec x that x dt. So the aim halves what it has left to turn each game frame, at
/// most the turn-rate under a player (todo/145 answers §4). The takes: the controlled ones' 1.14-1.54
/// rad from the arrival to the clip in 0.83-1.16 s, the ordered ones' 0.52-0.59 s.
const AIM_SHARE: f32 = 0.5;
const AIM_LEAST: f32 = 0.05;
/// char+0x7ec, the factor FUN_00119fa0 puts on the view's turn: 1.0 under a player (FUN_00018150); for
/// the AI of a type with the squad bit 200 / (its turn-rate in degrees), from the brain's set-up
/// (0x17699-0x176ab, [0x3a52dc] = 200): its view turns 200 degrees a second at most whatever the type
/// (play_avoid.rs VIEW_TURN_MAX). Only squad types have special actions.
const AI_VIEW_DEGREES: f32 = 200.0;
/// The turn-rate (degrees a second) of a type whose data gives none: Hawk's h_1182c05d. The demo's.
const TURN_RATE_DEFAULT: f32 = 90.0;
/// FUN_00119fa0's standing body follow (0x11a0fd-0x11a427), each frame she stands in the use (from the
/// arrival to the start clip; in the clips her motion isn't one it follows in, 0x11a0a7, so it asks for
/// nothing new, while the body's step goes on to its last request): the cosine of the body's flat
/// forward and the view's under the dead zone makes a request (FUN_0011e950) toward the view's yaw,
/// kept (+0x261 bit 4) until the cosine passes FOLLOW_DONE ([0x3a5300] 0.985, 10 degrees). The dead
/// zone: under a player DEAD_ZONE_PLAYER ([0x3a5304] 0.819, 35 degrees; 0.94 while the ready timer
/// char+0x7dc runs, which a use doesn't: the gun is stowed), for the AI FOLLOW_DONE (the player test is
/// the world's +0xbec record's +0x24 +0x14 bit 1, 0x11a1a5 / 0x11a291, as FUN_00112800's). The rate
/// (rad/s): a player's FOLLOW_PLAYER x the greater of the type's turn-rate and the view's rate
/// (FOLLOW_AWAY, [0x3a4fd0], with the view more than a right angle off the body), the AI's its
/// turn-rate (0x11a2ff); inside the dead zone while still kept, the view's rate, or the turn-rate with
/// the view still.
const DEAD_ZONE_PLAYER: f32 = 0.819;
const FOLLOW_DONE: f32 = 0.985;
const FOLLOW_PLAYER: f32 = 2.0;
const FOLLOW_AWAY: f32 = 4.0;
/// The body's turn step (0x11d7fb-0x11d8e0): the request's rate x k, k = the angle left x 2 / pi
/// ([0x3a552c]) held to BODY_EASE_LEAST ([0x3a51fc]) x char+0x7ec .. 1.0, no further than the angle:
/// the body slows in its last degrees.
const BODY_EASE_LEAST: f32 = 0.4;
/// The special use's motion types (the MT_ table): 37 SPECIAL_USE_A_START (Hawk's high start, and
/// Tex's for a bash), 38 SPECIAL_USE_B_START (Tex's `disarm_hi_start`), 39 SPECIAL_USE_C_START (the
/// low starts: Hawk's, Tex's `disarm_lo_start`), 41 SPECIAL_USE_IDLE (the loop, the start's
/// next-motion), 40 SPECIAL_USE_END.
const MT_A_START: i64 = 37;
const MT_B_START: i64 = 38;
const MT_C_START: i64 = 39;
const MT_END: i64 = 40;
/// The start variants, the first index of `Loaded::special_clips` (`clips`): the starts of MT_A_START,
/// MT_B_START and MT_C_START, each with the loop and the end its MOTION leads to.
const STARTS: [i64; 3] = [MT_A_START, MT_B_START, MT_C_START];
const VARIANT_A: usize = 0;
pub(super) const VARIANT_B: usize = 1;
const VARIANT_C: usize = 2;
/// special_action_start, fb1a31ca (name recovered by hashing): the start clip's event at its end
/// (`Sc_w1/w2_bypass_start` at 1.667 s, `Sc_w*_disarm_lo_start` at 1.13 s), whose handler 0x118d51
/// sets char+0x590, the countdown on.
const EV_SPECIAL_ACTION_START: u32 = 0xFB1A_31CA;
/// e094eb7b (name not recovered: todo/145-tex-disarm answers Q5): the end clip's gun-back grab in
/// Tex's `Sc_w*_disarm_lo_stop` (0.70 s) and `_hi_stop` (0.63 s), where Hawk's `bypass_stop` has
/// play.rs's EV_GRAB events. Its handler (FUN_00117660 at 0x1185c6) draws the slot the stow places'
/// state names (inv+0x1c8 bit 1: the one in hand before the use, inferred), as the switch's grabs do.
const EV_USE_GRAB: u32 = 0xE094_EB7B;
/// GOAL_SPECIAL's walk (FUN_00029f90): its route walked at 2.0 m (FUN_00026d80, nav::ARRIVE) at
/// the dash (FUN_0004d970 mode 4, held to the pace level and slowed near the route's end, as
/// MOVE_OUT's).
const GOAL_DASH: i32 = 4;
/// Without a level's points (the test map's floor), GOAL_SPECIAL walks straight to the use point to
/// within GOAL_NEAR m and starts the use there (the demo's: the game's goal ends at once with no
/// route, FUN_00029f90's empty route); and with a level's points but no route found for
/// GOAL_NO_ROUTE s it starts the use where it stands, whose own walk gives up when it can't get there.
const GOAL_NEAR: f32 = 2.0;
const GOAL_NO_ROUTE: f32 = 1.0;
/// The countdown ring (the widget FUN_000c7660 built from 0xb95d7, drawn by FUN_000c7b30): the base
/// ring h_05626ad2 and the fill ring h_079bdeb6 (both 64 x 64 in common), the quad 64 units with its
/// top left at RING_AT (take01 5.80 s, spec §2.7: the ring's opaque pixels at x 60-106, y 225-276
/// less the texture's margin 9 / 6).
const RING_BASE: u32 = 0x0562_6AD2;
const RING_FILL: u32 = 0x079B_DEB6;
const RING_AT: Vec2 = Vec2::new(52.0, 219.0);
const RING_SIZE: f32 = 64.0;
/// The second slot's step (units down): **a guess** from the widget's +0x38 field (-70; its layout
/// isn't read, and no take has two countdowns at once).
const RING_STEP: f32 = -70.0;
/// The label: the action word in the body font at 12 points, centred on the ring, in the hint lines'
/// C0 D7 FF over a shadow (play_hints.rs `TEXT_COLOUR`; the spec measures (193, 205, 235) on the
/// label against (191, 206, 241) on the prompt line in the same frame). take01 5.85 s: the word's
/// lit pixels span x 62.0-105.3 and y 212.0-225.3 (centre x 83.7), which the 12-point record gives
/// (the 10-point one's are 35 units wide, not 43); the top of its line at LABEL_AT's y (a fit to
/// those pixels).
const LABEL_AT: Vec2 = Vec2::new(84.0, 209.0);
const LABEL_COLOUR: [u8; 3] = [0xC0, 0xD7, 0xFF];

/// A special-use object as its user knows it (the fields FUN_00121860 and FUN_00120290 read): made by
/// play_usables.rs from the level's placement and its model's hardpoints, or from an armed Sentry
/// (`Object::mine`, play_sentry.rs).
#[derive(Clone, Debug)]
pub struct Object {
    /// its name (what its listeners and the level's triggers call it; 0 for one with none, a mine a
    /// character set down, which has no listeners)
    pub name: u32,
    /// its special action (+0x110, SA_) and time (+0x114, s), and the low variant (+0x71 bit 6)
    pub action: i64,
    pub time: f32,
    pub low: bool,
    /// the use point (FUN_0015a500: hardpoint h_ee389721) and the button (FUN_0015a480: h_10f81d34),
    /// world; each the position without its hardpoint. The order's route goes to the valid world
    /// point nearest the use point (FUN_000a9710 calls FUN_0015a500, then FUN_000ab260 on it)
    pub point: Vec3,
    pub button: Vec3,
    /// the walk's arrival radius (FUN_00120b60): RADIUS_POINT with the use point, else RADIUS_PLAIN
    pub radius: f32,
    /// the arrival puts the character on the use point (FUN_00120290 at 0x1205b5: the character's
    /// vtable +0x48 only when FUN_0015a440 finds h_ee389721 on the object): the consoles, not a mine
    pub snap: bool,
    /// its display name ("console", "Sentry"): the prompt's N
    pub label: String,
    /// an item's (object type 0x18, INVENTORY_GRENADE: an armed Sentry, play_sentry.rs): its grenade's
    /// entity, and whether its owner (+0x1e4, the one who set it down) is in the squad. None for a
    /// console or a panel
    pub item: Option<(Entity, bool)>,
}

impl Object {
    /// The object for the special action `special` of a placement whose name, origin, use point
    /// (`point`, its hardpoint's if it has one) and button are given.
    pub fn new(name: u32, special: &bf_viewer::bf::level::SpecialAction, origin: Vec3, point: Option<Vec3>, button: Vec3, label: &str) -> Object {
        Object { name, action: special.action, time: special.time, low: special.low, point: point.unwrap_or(origin), button,
                 radius: if point.is_some() { RADIUS_POINT } else { RADIUS_PLAIN }, snap: point.is_some(), label: label.to_string(), item: None }
    }

    /// An armed Sentry as a special-use object (0x147620 for the level's, FUN_00147570 for one a
    /// character sets down: +0x79 = 6, +0x110 = SA_DISARM, +0x114 its `time`, +0x71 bit 6 the low
    /// variant): the grenade `entity` named `name` (its placement's; 0 for one set down) at its node
    /// `at`, `squad` when its owner is in the squad, `label` its type's display name. Its model has no
    /// use point or button (h_075885e5: only h_ea5e02f2), so the reach, the walk, the turn and the
    /// facing all go to its node, at RADIUS_PLAIN and with no snap.
    pub fn mine(entity: Entity, name: u32, at: Vec3, time: f32, squad: bool, label: &str) -> Object {
        Object { name, action: SA_DISARM, time, low: true, point: at, button: at, radius: RADIUS_PLAIN, snap: false, label: label.to_string(),
                 item: Some((entity, squad)) }
    }

    /// Whether `other` is this object (char+0x640's test): the same grenade for an item, else the
    /// same name.
    pub fn same(&self, other: &Object) -> bool {
        self.item.map(|i| i.0) == other.item.map(|i| i.0) && self.name == other.name
    }
}

/// Where a special use is (FUN_00120290's phase char+0x604, then the clips).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// 1: the walk to the use point
    Walk,
    /// 2: arrived, turning to the button
    Arrived,
    /// 3: facing it, BEFORE_USE_OBJECT sent: the wait and the free-to-act test before the clip
    Ready,
    /// the start clip, seconds into it (MT 37, 38 or 39)
    Start(f32),
    /// the loop with the countdown (MT 41), seconds into the loop
    Count(f32),
    /// the end clip, seconds into it (MT 40): the links cleared, the use over but for the clip
    Stop(f32),
}

/// A special use under way on a character (char+0x640 and what FUN_00121860 sets, FUN_00120290's
/// phase, the countdown char+0x584 / +0x588 / +0x590), from its start to its end clip's end: kept on
/// the character (`Player::special`), so it goes on through a hand-over.
#[derive(Clone, Debug)]
pub struct SpecialUse {
    /// the object (+0x640)
    pub object: Object,
    phase: Phase,
    /// +0x620 (WALK_BUDGET), +0x624 (STILL_TIME), +0x628 (WAIT)
    budget: f32,
    still: f32,
    wait: f32,
    /// where the character stood last frame (+0x614..+0x61c), for the standing-still test
    last: Vec3,
    /// +0x584 / +0x588: the time left and the whole (the object's time)
    pub left: f32,
    pub total: f32,
    /// +0x590: the countdown runs
    pub counting: bool,
    /// the start's variant (`STARTS`: 0 MT 37, 1 MT 38, 2 the low MT 39) and the stance its clips are
    /// of (0 w1, 1 w2: the gun in hand as the clip starts)
    variant: usize,
    stance: usize,
    /// the aim's yaw (the view frame char+0x5bc, the demo's `Player::cam_yaw`), which the use turns
    /// toward its point from its start to the countdown's end (`turn_aim`), and this frame's yaw rate
    /// (char+0x5f8, before char+0x7ec)
    aim: f32,
    aim_rate: f32,
    /// the body's turn request (FUN_0011e950: char+0x4a0, the yaw it turns to, and char+0x5fc, its
    /// rate), with the least of the step's k (BODY_EASE_LEAST x char+0x7ec), which the body's step
    /// follows (`facing`); and whether FUN_00119fa0 still keeps it (+0x261 bit 4)
    body: Option<(f32, f32, f32)>,
    following: bool,
    /// how long X has been held (the player controller's +0x4c in its use branch, 0x134236): it
    /// accumulates while X is down, a cancel on the frame it passes HOLD with the countdown on
    x_held: f32,
}

impl SpecialUse {
    /// The use still has the object (its links: from the start to the countdown's end or the cancel,
    /// 0x122800 and FUN_00122870 clearing them): what the prompt's "in use" and the ring's in-use
    /// colour go by.
    pub fn linked(&self) -> bool {
        !matches!(self.phase, Phase::Stop(_))
    }

    /// Whether the countdown ring shows it (`ring_hud`): while its countdown runs (+0x590 set, +0x584
    /// and +0x588 not 0), and on the frame it ended (the end clip's first, `Phase::Stop` at 0), which
    /// the game's HUD still draws from the state before the characters' update.
    fn ringed(&self) -> bool {
        self.total > 0.0 && ((self.counting && self.left > 0.0) || self.phase == Phase::Stop(0.0))
    }
}

/// GOAL_SPECIAL (25) on an AI squad member's brain (FUN_000a9710's order: FUN_00024540 at priority 2;
/// its start 0x29e50 plans the route, its update FUN_00029f90 walks it), until the use it started ends
/// its countdown or is given up.
#[derive(Clone, Debug)]
pub struct Goal {
    pub object: Object,
    /// the route's end, the valid world point nearest the object's use point (FUN_000ab260 over the
    /// world's points with +0x28 bit 2): found on its first frame with the level's points; None
    /// without them. (The takes' route ends short of e05's: take13 0.6 m from h_ea8d3629, take02 0.8 m
    /// from h_f79d787b, 4-6 m from the console, the use's own walk running the rest; the demo's ends
    /// at the point nearest the use point, h_006c8c3e, 1.8 m from it. Why isn't read: todo/145 Q.)
    point: Option<Vec3>,
    /// its first frame has been run (the point looked for)
    started: bool,
    /// seconds standing with no route (GOAL_NO_ROUTE)
    stood: f32,
}

/// BF_SPECIAL_LOG is set.
fn log_on() -> bool {
    std::env::var("BF_SPECIAL_LOG").is_ok()
}

/// Whether `u`'s type has the special action `action`: its type's byte +0x294 + action, which the
/// type loader sets for each action of its `<combat-skill>`'s list (`SkillData::hazards`: Hawk's "1
/// 4", Tex's "3"). FUN_00121f10 asks its skill too (`can_use`).
pub fn has_action(u: &Player, action: i64) -> bool {
    action > 0 && u.skill.data.as_ref().is_some_and(|d| d.hazards.contains(&action))
}

/// `u`'s skill-set (CSKILL_), 0 for none.
fn skill_of(u: &Player) -> i64 {
    u.skill.data.as_ref().map_or(0, |d| d.skill_set)
}

/// The skill's +0x94(action, object) for a skill-set `skill`: Tex's 0x13d8f0 says no to SA_DISARM on
/// an item (object type 0x18) whose owner is in his squad (`item` Some(true)); every other skill's
/// (0x280040) yes.
fn skill_refuses(skill: i64, action: i64, item: Option<bool>) -> bool {
    skill == skills::CSKILL_TEX && action == SA_DISARM && item == Some(true)
}

/// The skill's +0x80(action, object), whether its character can be ordered to it (FUN_00121f40 at
/// 0x121fe8): Tex's 0x13d8d0 says no to SA_DISARM on any item (object type 0x18), so nobody orders
/// him to a mine (todo/145-tex-disarm answers Q1.5); Hawk's says yes to her bypass (take02, take13).
fn order_refused(skill: i64, action: i64, item: bool) -> bool {
    skill == skills::CSKILL_TEX && action == SA_DISARM && item
}

/// Whether `u` can use `object` itself (FUN_00121f10): the type's byte for its action
/// (`has_action`) and the skill's +0x94 (`skill_refuses`).
pub fn can_use(u: &Player, object: &Object) -> bool {
    has_action(u, object.action) && !skill_refuses(skill_of(u), object.action, object.item.map(|i| i.1))
}

/// Whether squad member `m` can be ordered to `object` (FUN_00121f40's test of each member): it can
/// use it (`can_use`) and its skill's +0x80 agrees (`order_refused`).
fn can_be_ordered(m: &Player, object: &Object) -> bool {
    can_use(m, object) && !order_refused(skill_of(m), object.action, object.item.is_some())
}

/// The start variant (`STARTS`) a skill-set `skill`'s +0x8c plays for action `action` on an object
/// with the low bit `low` (+0x71 bit 6), or None when it refuses (the use is then given up:
/// FUN_00120290 at 0x120905). Hawk's (0x13d230) takes action 1 only: MT 37 SPECIAL_USE_A_START, or 39
/// SPECIAL_USE_C_START with the bit. Tex's (0x13d930): action 2 MT 37; action 3 MT 38 (`disarm_hi_start`)
/// without the bit, MT 39 (`disarm_lo_start`) with it, which every armed Sentry has (0x147620,
/// FUN_00147570: the takes' three disarms all low, todo/145-tex-disarm spec §2.6). (Tex's 3 on an item
/// whose time is 0 is disarmed at once with no clip, 0x13d930 and 0x13d870: no mine has a time of 0.)
fn variant(skill: i64, action: i64, low: bool) -> Option<usize> {
    let pick = |high: usize| if low { VARIANT_C } else { high };
    match (skill, action) {
        (skills::CSKILL_HAWK, SA_SYSTEM_BYPASS) => Some(pick(VARIANT_A)),
        (skills::CSKILL_TEX, SA_BARRIER_BASH) => Some(VARIANT_A),
        (skills::CSKILL_TEX, SA_DISARM) => Some(pick(VARIANT_B)),
        _ => None,
    }
}

/// The start variant `u`'s skill plays for `object` (`variant`).
fn start_variant(u: &Player, object: &Object) -> Option<usize> {
    variant(skill_of(u), object.action, object.low)
}

/// The action word of SA_ `action` (the string table's, else its English).
fn action_word(action: i64, strings: &HashMap<u32, String>) -> String {
    let (id, fallback) = ACTION_WORDS.get(action.max(0) as usize).copied().unwrap_or(ACTION_WORDS[0]);
    strings.get(&id).cloned().unwrap_or_else(|| fallback.to_string())
}

/// The difficulty word of a time (FUN_000aa340), with its leading space.
fn difficulty_word(time: f32, strings: &HashMap<u32, String>) -> String {
    let (id, fallback) = DIFFICULTY.iter().find(|d| time <= d.0).map_or(VERY_HARD, |d| (d.1, d.2));
    strings.get(&id).cloned().unwrap_or_else(|| fallback.to_string())
}

/// What the use prompt shows for a special-use object (FUN_000aa600's RACT 6 cases, in their order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Case {
    /// the controlled character's own use of it under way: the cancel line while its countdown runs,
    /// no prompt before it
    Using { counting: bool },
    /// the controlled character has the action (FUN_00121f10)
    Own,
    /// the squad member at this place in the squad list has it and isn't on it (FUN_00121f40)
    Order(usize),
    /// that member's use target is already this object (member+0x640)
    InUse(usize),
    /// nobody can: no prompt (the widget hidden), the ring red
    Nobody,
}

/// The prompt's case for `object`, in view of the controlled character `player` and the rest `squad`
/// (their order: the squad list's, FUN_00121f40 takes the first).
pub fn case(player: &Player, squad: &[Player], object: &Object) -> Case {
    if let Some(s) = player.special.as_ref().filter(|s| s.linked() && s.object.same(object)) {
        return Case::Using { counting: s.counting };
    }
    if can_use(player, object) {
        return Case::Own;
    }
    // (the first other living member who can be ordered to it; one a human controls would be "Only
    // Hawk can ...": not in a single-player demo)
    match squad.iter().position(|m| m.in_squad() && !m.dead && !m.absent && can_be_ordered(m, object)) {
        Some(i) if squad[i].special.as_ref().is_some_and(|s| s.linked() && s.object.same(object)) => Case::InUse(i),
        Some(i) => Case::Order(i),
        None => Case::Nobody,
    }
}

/// The prompt line for `case` on `object` (FUN_000aa3b0's text: A the action word, C the member's
/// name, D the difficulty word, N the object's name), None for no prompt.
pub fn prompt(case: Case, object: &Object, squad: &[Player], game: &Game) -> Option<Prompt> {
    let text = |id: u32, fallback: &str| game.strings.get(&id).cloned().unwrap_or_else(|| fallback.to_string());
    let (word, hard) = (action_word(object.action, &game.strings), difficulty_word(object.time, &game.strings));
    match case {
        Case::Using { counting: true } => Some(Prompt::Special { glyph: true, text: text(S_TO_CANCEL, "to cancel %s.").replacen("%s", &word, 1) }),
        Case::Using { counting: false } | Case::Nobody => None,
        Case::Own => Some(Prompt::Special { glyph: true, text: text(S_TO_ACT, "to %s %s.").replacen("%s", &word, 1).replacen("%s", &hard, 1) }),
        Case::Order(i) => Some(Prompt::Special { glyph: true, text: text(S_TO_ORDER, "to order %s to %s %s.")
            .replacen("%s", &weapon_pickups::character_name(&squad[i], game), 1).replacen("%s", &word, 1).replacen("%s", &hard, 1) }),
        Case::InUse(_) => Some(Prompt::Special { glyph: false, text: text(S_IN_USE, "%s is in use.").replacen("%s", &object.label, 1) }),
    }
}

/// The object's ring colour for `case` (the ring's update 0xa9bf0): the in-use blue while the
/// controlled character's own use has it (char+0x640), red where nobody can or another member is on
/// it (take13: red in Tex's view from Hawk's use start to its end), else blue.
pub fn ring_colour(case: Case) -> RingColour {
    match case {
        Case::Using { .. } => RingColour::InUse,
        Case::Own | Case::Order(_) => RingColour::Usable,
        Case::InUse(_) | Case::Nobody => RingColour::Refused,
    }
}

/// The special use's start on `u` (FUN_00121860, from the object's vtable +0x140 when the hold
/// completes with the action, or GOAL_SPECIAL's route end): its links, the wait, the countdown's time
/// left and whole set from the object's, the countdown off; the walk starts on its next frame
/// (FUN_00120290's phase 0 -> 1). `held`: X is down (the hold that started it), so it doesn't count
/// as a cancel's hold.
pub fn start(u: &mut Player, object: Object, held: bool) {
    if log_on() {
        println!("t {:.2}: {}: special use of h_{:08x} ({:?}, action {}, {} s{}): walks to its use point ({:.2}, {:.2}), {} m from it",
                 u.sim_time, unit_name(u), object.name, object.label, object.action, object.time, if object.low { ", low" } else { "" }, object.point.x,
                 object.point.z, (object.point.xz() - u.position.xz()).length());
    }
    u.special = Some(SpecialUse { phase: Phase::Walk, budget: WALK_BUDGET, still: STILL_TIME, wait: WAIT, last: u.position, left: object.time,
                                  total: object.time, counting: false, variant: 0, stance: 0, aim: u.cam_yaw, aim_rate: 0.0, body: None, following: false,
                                  x_held: if held { HOLD } else { 0.0 }, object });
}

/// A trigger signal of `u`'s special use to its object's listeners, with `u` as the subject (FUN_001fe3d0's
/// {signal, iD 0, the user, data -1}): queued on the character (`Player::special_events`), not on the use,
/// so a use that ends in the frame it sends one (BEFORE_USE_OBJECT and a give-up, the skill's refusal)
/// still sends it; `send` hands them to the triggers. None from an object with no name (a mine a
/// character set down): no trigger lists it.
fn post(u: &mut Player, object: u32, signal: i64) {
    if object != 0 {
        u.special_events.push((object, signal));
    }
}

/// The order (FUN_000a9710 without the action): GOAL_SPECIAL on squad member `m` (its route planned on
/// the goal's first frame, `think`), and the orderer `by` says its order line. No hand-over.
pub fn order(by: &mut Player, m: &mut Player, object: Object) {
    if log_on() {
        println!("t {:.2}: {}: orders {} to use h_{:08x} ({:?}): GOAL_SPECIAL (25)", by.sim_time, unit_name(by), unit_name(m), object.name, object.label);
    }
    if let Some(&line) = ORDER_LINES.get(object.action.max(0) as usize).filter(|&&l| l != 0) {
        chatter::say(by, line);
    }
    // (a goal pushed over the mode's: the route the mode's goal walked is dropped at the next AI
    // update, where the graph is at hand, and the goal plans its own)
    m.router.stale = true;
    m.special_goal = Some(Goal { object, point: None, started: false, stood: 0.0 });
}

/// The flat angle between the yaw `yaw` and the way from `p` to `point` (FUN_001209f0 with FUN_00120ad0's
/// point: the button from the arrival on).
fn facing_error(p: &Player, point: Vec3, yaw: f32) -> f32 {
    wrap_angle(yaw_to(p, point) - yaw)
}

/// The yaw facing `point` from `p` (the demo's yaw: 0 faces -z); `p`'s own with the point under it.
fn yaw_to(p: &Player, point: Vec3) -> f32 {
    let d = point - p.position;
    if d.xz().length_squared() < 1e-6 { p.yaw } else { (-d.x).atan2(-d.z) }
}

/// The type's turn-rate (rad/s; type+0x2d0, h_1182c05d in degrees a second) of `l`'s character.
fn turn_rate(l: &Loaded, game: &Game) -> f32 {
    game.character_type(l.kind).map(|t| t.turn_rate).filter(|&r| r > 0.0).unwrap_or(TURN_RATE_DEFAULT).to_radians()
}

/// char+0x7ec for `p` (AI_VIEW_DEGREES): 1 under a player, else 200 / its turn-rate in degrees.
fn view_factor(p: &Player, rate: f32) -> f32 {
    if p.controlled { 1.0 } else { AI_VIEW_DEGREES / rate.to_degrees() }
}

/// The use's turn of the aim toward `point` over `dt` (see AIM_SHARE): in game frames (GAME_FRAME; the
/// demo's frame split into as many, at least one), each a rate of the angle left / the frame x
/// AIM_SHARE, held to the turn-rate `rate`, none under AIM_LEAST, the aim turned by char+0x7ec of it
/// (`view_factor`). The last frame's rate is kept for the body's follow.
fn turn_aim(s: &mut SpecialUse, p: &Player, point: Vec3, rate: f32, dt: f32) {
    let k = view_factor(p, rate);
    let n = (dt / GAME_FRAME).round().max(1.0);
    let h = dt / n;
    for _ in 0..n as usize {
        let r = (facing_error(p, point, s.aim) / GAME_FRAME * AIM_SHARE).clamp(-rate, rate);
        s.aim_rate = if r.abs() < AIM_LEAST { 0.0 } else { r };
        s.aim = wrap_angle(s.aim + k * s.aim_rate * h);
    }
}

/// FUN_00119fa0's standing follow of the body toward the aim, for a frame she stands in the use (see
/// DEAD_ZONE_PLAYER): its request made, kept or let go.
fn follow_aim(s: &mut SpecialUse, p: &Player, rate: f32) {
    let off = wrap_angle(s.aim - p.yaw);
    let cos = off.cos();
    if cos > FOLLOW_DONE {
        s.following = false;
    }
    let zone = if p.controlled { DEAD_ZONE_PLAYER } else { FOLLOW_DONE };
    let ask = if cos < zone {
        if p.controlled { rate.max(s.aim_rate.abs()) * if cos < 0.0 { FOLLOW_AWAY } else { FOLLOW_PLAYER } } else { rate }
    } else if s.following {
        if s.aim_rate != 0.0 { s.aim_rate.abs() } else { rate }
    } else {
        return;
    };
    s.following = true;
    s.body = Some((s.aim, ask, BODY_EASE_LEAST * view_factor(p, rate)));
}

/// Whether no overlay plays on `p` (FUN_00120290's +0x214 test before the start clip): a reload, a
/// switch, a throw, an item's use, a skill's toggle, a weapon pickup, a Power Blade swing
/// (play_power_blade.rs).
fn overlay_free(p: &Player) -> bool {
    p.reloading.is_none() && p.switching.is_none() && p.throwing.is_none() && p.using.is_none() && p.skill.toggling.is_none() && p.gun_use.is_none()
        && p.blade.is_none()
}

/// One frame of `p`'s special use, at the top of its step (play.rs `step_player`, before its input
/// is read): FUN_00120290's phases, the clips' events, the countdown (0x11a9ba), the end (0x122800)
/// and the cancel (FUN_00122870); the aim's turn toward the use's point and the standing body's
/// follow (FUN_0011caa0's turn, FUN_00119fa0: `turn_aim`, `follow_aim`); and while it runs the
/// character's input is the use's (the player controller's use branch takes the frame, 0x134236; the
/// script owns the move while 0x11e620 sees +0x604 set): the walk's move, else none, no fire, aim,
/// jump, crouch, switch, reload or item. A player taking the character drops its GOAL_SPECIAL (the
/// brain idles under a player).
pub fn step(p: &mut Player, l: &Loaded, game: &Game, dt: f32) {
    let log = log_on();
    if p.controlled && p.special_goal.take().is_some() && log {
        println!("t {:.2}: {}: GOAL_SPECIAL dropped: a player has the character", p.sim_time, unit_name(p));
    }
    let Some(mut s) = p.special.take() else { return };
    let (now, who) = (p.sim_time, if log { unit_name(p) } else { String::new() });
    let name = s.object.name;
    // the skill's +0x9c first, each frame the use has its object (0x1202b4): a no, Tex's with his
    // berserk on (0x13b980, true only while the skill is off), sends it to the reset branch
    // (0x12035f): its phase and countdown zeroed and its links emptied, so the use is over in that
    // frame, with no event (#647's rule for a pickup, play_weapon_pickups.rs `step`). Only before the
    // clip: the skill can't come on while the use has its object (`skills::use_in_progress` drops the
    // toggle), so this is a disarm held with the berserk already on, dropped in its first frame
    if matches!(s.phase, Phase::Walk | Phase::Arrived | Phase::Ready) && !skills::use_runs(p) {
        if log {
            println!("t {now:.2}: {who}: the use of h_{name:08x} is dropped: the skill's +0x9c says no (0x13b980: the skill is on)");
        }
        end_goal(p, name, log);
        return;
    }
    let rate = turn_rate(l, game);
    // X under a player: the cancel on the frame its hold passes HOLD with the countdown on
    let was = s.x_held;
    s.x_held = if p.controlled && p.use_held { s.x_held + dt } else { 0.0 };
    if s.counting && was < HOLD && s.x_held >= HOLD {
        // (FUN_00122870: +0x590 and +0x584 cleared, the links cleared, ABORT_SPECIAL_USE from the
        // object's side to its listeners; the motion the footage's END clip, take04)
        post(p, name, sig::ABORT_SPECIAL_USE);
        (s.counting, s.left) = (false, 0.0);
        s.phase = Phase::Stop(0.0);
        if log {
            println!("t {now:.2}: {who}: cancels the use of h_{name:08x}: ABORT_SPECIAL_USE (48), the end clip");
        }
        end_goal(p, name, log);
    }
    let mut walk: Option<Vec2> = None;
    match s.phase {
        Phase::Walk | Phase::Arrived | Phase::Ready => {
            s.budget -= dt;
            s.wait = (s.wait - dt).max(0.0);
            let moved = (p.position - s.last).length_squared();
            s.last = p.position;
            if s.phase == Phase::Walk && moved < STILL_MOVE * (dt * GAME_HZ).powi(2) {
                s.still -= dt;
                if s.still < 0.0 {
                    s.budget = -dt;
                }
            }
            if s.phase == Phase::Walk {
                let to = Vec2::new(s.object.point.x - p.position.x, s.object.point.z - p.position.z);
                if to.length_squared() > s.object.radius * s.object.radius {
                    walk = Some(to.normalize());
                } else {
                    // (0x120589: for use kinds 3 and 9 the character's vtable +0x48, 0x1158f0, with the
                    // walk's last point char+0x608, when the object has the use point h_ee389721
                    // (FUN_0015a440 at 0x1205b5): the position setter FUN_001154b0 puts her on it. The
                    // move command zeroed, FUN_0011e570, either way: at a mine Tex stops where his run
                    // eases out. The demo keeps the height: its feet follow the ground)
                    if s.object.snap {
                        (p.position.x, p.position.z) = (s.object.point.x, s.object.point.z);
                        s.last = p.position;
                    }
                    s.phase = Phase::Arrived;
                    if log {
                        println!("t {now:.2}: {who}: at the use point ({:.2} m off{}), turns to the button: the aim {:.2} rad off, the body {:.2}",
                                 to.length(), if s.object.snap { ", put on it" } else { ", no use point: stays" }, facing_error(p, s.object.button, s.aim),
                                 facing_error(p, s.object.button, p.yaw));
                    }
                }
            }
            if s.phase == Phase::Arrived && facing_error(p, s.object.button, s.aim).abs() < FACING {
                // (0x1207c4: BEFORE_USE_OBJECT {iD 0, the user, data -1}; the wait at least the
                // object's +0x150, 0 on these)
                post(p, name, sig::BEFORE_USE_OBJECT);
                s.phase = Phase::Ready;
                if log {
                    println!("t {now:.2}: {who}: the aim faces the button ({:.3} rad off; the body {:.2}): BEFORE_USE_OBJECT (18) to h_{name:08x}'s listeners",
                             facing_error(p, s.object.button, s.aim), facing_error(p, s.object.button, p.yaw));
                }
            }
            if s.phase == Phase::Ready && s.wait <= 0.0 && overlay_free(p) && skills::free_to_act(p) {
                match start_variant(p, &s.object) {
                    Some(v) => {
                        (s.variant, s.stance) = (v, stance_of(l, p.weapon));
                        s.phase = Phase::Start(0.0);
                        if log {
                            println!("t {now:.2}: {who}: the start clip (MT {}, {:.3} s; the body {:.2} rad off the button)", STARTS[v],
                                     clip_of(l, &s, 0).map_or(0.0, |c| c.duration), facing_error(p, s.object.button, p.yaw));
                        }
                    }
                    None => {
                        if log {
                            println!("t {now:.2}: {who}: the skill takes no special use of action {}: given up", s.object.action);
                        }
                        end_goal(p, name, log);
                        take_input(p, None);
                        return;
                    }
                }
            }
            if s.budget <= 0.0 && matches!(s.phase, Phase::Walk | Phase::Arrived | Phase::Ready) {
                if log {
                    println!("t {now:.2}: {who}: gives up the use of h_{name:08x} ({}): no event", if s.still < 0.0 { "0.9 s without moving" } else { "5 s" });
                }
                end_goal(p, name, log);
                take_input(p, None);
                return;
            }
        }
        Phase::Start(t) => {
            let d = clip_of(l, &s, 0).map_or(0.0, |c| c.duration);
            let t2 = t + dt;
            // drop_weapon (e2a3fff9 at 0.533 s in w1's, 0.433 s in w2's): the gun to its stow point
            if let Some(at) = clip_of(l, &s, 0).and_then(|c| c.event(EV_DROP_WEAPON)).filter(|&at| t < at && at <= t2) {
                p.holding = false;
                p.weapon_dirty = true;
                // (the weapon box lists both guns a moment, neither held: take01 4.6 s, 0.14 s after
                // the stow, to 6.4 s)
                p.hud_list = HUD_LIST_TIME;
                if log {
                    println!("t {now:.2}: {who}: stows the gun ({at:.3} s into the clip)");
                }
            }
            // special_action_start at the clip's end (0x118d51: +0x590 = 1 while a use target exists)
            let on = clip_of(l, &s, 0).and_then(|c| c.event(EV_SPECIAL_ACTION_START)).unwrap_or(d);
            if t < on && on <= t2 {
                s.counting = true;
                if log {
                    println!("t {now:.2}: {who}: special_action_start: the countdown of {:.1} s runs", s.left);
                }
            }
            s.phase = if t2 >= d { Phase::Count(0.0) } else { Phase::Start(t2) };
            if t2 >= d && !s.counting {
                // (a clip without the event: the countdown runs from its end)
                s.counting = true;
            }
        }
        Phase::Count(t) => {
            s.phase = Phase::Count(t + dt);
            if s.counting {
                s.left -= dt;
                if s.left <= 0.0 {
                    // (0x122800: the object's +0x138, FUN_00158140's USE_OBJECT with the user as the
                    // subject; MT 40; the links cleared. An item's +0x138, 0x14a3e0, first disarms an
                    // armed one, FUN_0014a170, and then plays its type's use sound at it before the
                    // USE_OBJECT: play_sentry.rs `disarm` takes it from `Player::disarmed`)
                    if let Some((e, _)) = s.object.item {
                        p.disarmed.push(e);
                    }
                    post(p, name, sig::USE_OBJECT);
                    (s.counting, s.left) = (false, 0.0);
                    s.phase = Phase::Stop(0.0);
                    if log {
                        println!("t {now:.2}: {who}: the countdown ends: {}USE_OBJECT (14) to h_{name:08x}'s listeners, the end clip",
                                 if s.object.item.is_some() { "the mine disarmed, " } else { "" });
                    }
                    end_goal(p, name, log);
                }
            }
        }
        Phase::Stop(t) => {
            let d = clip_of(l, &s, 2).map_or(0.0, |c| c.duration);
            let t2 = t + dt;
            // the grab (Hawk's fa48a9af in w1's at 0.90 s, e141f815 in w2's at 1.17 s; Tex's e094eb7b at
            // 0.70 s in `disarm_lo_stop`, 0.63 in `_hi_stop`): the gun back in hand
            if clip_of(l, &s, 2).and_then(|c| EV_GRAB.iter().chain([&EV_USE_GRAB]).find_map(|&e| c.event(e))).is_some_and(|at| t < at && at <= t2) {
                p.holding = true;
                p.weapon_dirty = true;
                // (the weapon box lists both a moment again, the gun in hand orange: take04 8.3 s)
                p.hud_list = HUD_LIST_TIME;
                if log {
                    println!("t {now:.2}: {who}: the gun back in hand ({:.3} s into the end clip, Sc_w{}_)", t2, s.stance + 1);
                }
            }
            if t2 >= d && t > 0.0 {
                if !p.holding {
                    p.holding = true;
                    p.weapon_dirty = true;
                }
                if log {
                    println!("t {now:.2}: {who}: the end clip is over: free");
                }
                take_input(p, None);
                return;
            }
            s.phase = Phase::Stop(t2);
        }
    }
    // the aim turned toward the use's point while the use has its object (char+0x638: the walk's point,
    // then the button, to the countdown's end), the body following it while she stands (from the arrival
    // to the start clip); the view is the aim (the takes' view swings round behind her to the console with
    // no stick moved, take01 2.9-5.8 s, and stays on it where it was already, take04's retry 13.0-15.7 s
    // with her body turned away; the player's look meanwhile is the use's, as the rest of the controller's
    // update is)
    if s.linked() {
        let point = if s.phase == Phase::Walk { s.object.point } else { s.object.button };
        turn_aim(&mut s, p, point, rate, dt);
        if matches!(s.phase, Phase::Arrived | Phase::Ready) {
            follow_aim(&mut s, p, rate);
        }
        p.cam_yaw = s.aim;
        if matches!(s.phase, Phase::Walk | Phase::Arrived) && std::env::var("BF_SPECIAL_LOG").is_ok_and(|v| v == "2") {
            println!("t {now:.2}: {who}: {}, the aim {:.3} ({:.3} rad off the {}, {:.2} rad/s), the body {:.3} (request {:?}), at ({:.2}, {:.2})",
                     if s.phase == Phase::Walk { "walking" } else { "turning" }, s.aim, facing_error(p, point, s.aim), if s.phase == Phase::Walk { "use point" } else { "button" },
                     s.aim_rate, p.yaw, s.body, p.position.x, p.position.z);
        }
    }
    take_input(p, walk);
    p.special = Some(s);
}

/// The clip of slot `slot` (0 the start, 1 the loop, 2 the end) of the use `s`'s variant and stance.
fn clip_of<'a>(l: &'a Loaded, s: &SpecialUse, slot: usize) -> Option<&'a OverlayClip> {
    l.special_clips[s.variant][s.stance][slot].as_ref()
}

/// The character's input while a use runs (see `step`): the walk's move toward `walk` (across, at
/// full tilt: FUN_0001fd40's unit move into char+0x5e8), else none.
fn take_input(p: &mut Player, walk: Option<Vec2>) {
    p.move_input = walk.map_or(Vec2::ZERO, |d| camera_input(p.cam_yaw, d));
    p.walk = false;
    p.sprint = false;
    p.jump_pressed = false;
    p.dodge_pressed = false;
    p.dodge_request = None;
    p.crouch_wanted = false;
    p.fire = false;
    p.aim = false;
    p.switch_pressed = false;
    p.reload_pressed = false;
    p.throw_held = false;
    p.item_use = false;
}

/// The use's links cleared (the countdown's end, the cancel, the walk given up) on the object `object`:
/// an ordered member's GOAL_SPECIAL to that object ends with them (FUN_00029f90 returns 2 once its route
/// is empty and +0x640 is 0), and its mode's goal draws again (the demo's: its follow from the start,
/// `Follow::restart`, and its route planned again; whether the game's follow goes on where it was under
/// the pushed goal isn't read). A goal to another object, an order given while this use ran, is the
/// newer one and stays: it walks on once this use is over.
fn end_goal(p: &mut Player, object: u32, log: bool) {
    if p.special_goal.as_ref().is_some_and(|g| g.object.name == object) {
        p.special_goal = None;
        // (the follow plans its own route again)
        p.router.stale = true;
        p.follow.restart();
        if log {
            println!("t {:.2}: {}: GOAL_SPECIAL done: back to its mode's goal", p.sim_time, unit_name(p));
        }
    }
}

/// The use's object gone while the use still has it (#145: a mine set off or shot during Tex's
/// disarm, play_sentry.rs `disarm`). In the countdown it's the code's: FUN_0011a840's tail, the
/// countdown's own, ends it when +0x640 is gone (0x11aa06, then 0x122800 with no object whose
/// +0x138 to call): no event, the end clip, as at a countdown's end. In the start clip, before
/// special_action_start sets +0x590, the demo does the same, **inferred**: that the tail runs
/// before +0x590 is set isn't established. Before the clip the use is given up as the walk's
/// timeout gives it up (the demo's: what FUN_00120290 does there with its object gone isn't read).
pub fn lost(p: &mut Player) {
    let log = log_on();
    let Some(s) = p.special.as_mut() else { return };
    let name = s.object.name;
    match s.phase {
        Phase::Walk | Phase::Arrived | Phase::Ready => p.special = None,
        Phase::Start(_) | Phase::Count(_) => {
            (s.counting, s.left) = (false, 0.0);
            s.phase = Phase::Stop(0.0);
        }
        Phase::Stop(_) => return,
    }
    if log {
        println!("t {:.2}: {}: the use's object h_{name:08x} is gone: {}", p.sim_time, unit_name(p),
                 if p.special.is_some() { "the end clip, no event" } else { "given up, no event" });
    }
    end_goal(p, name, log);
}

/// The way `p` turns during its use (play.rs `step_player`'s facing, which turns the body toward the
/// first at most the second rad/s): from the arrival on, the body's step toward its last request
/// (0x11d7fb: the request's rate x k, k the angle left x 2 / pi held to BODY_EASE_LEAST x char+0x7ec ..
/// 1), which `follow_aim` makes while she stands and the clips leave as it was: the takes' body still
/// turning as the start clip begins and ending its turn inside it. Held where it faces without one. None
/// in the walk (the run faces its way).
pub fn facing(p: &Player) -> Option<(f32, f32)> {
    let s = p.special.as_ref()?;
    if s.phase == Phase::Walk {
        return None;
    }
    let Some((want, rate, least)) = s.body else { return Some((p.yaw, 0.0)) };
    let left = wrap_angle(want - p.yaw).abs();
    Some((want, rate * (left * std::f32::consts::FRAC_2_PI).clamp(least.min(1.0), 1.0)))
}

/// The clip `p`'s use poses it with (play.rs `step_player`, laid over the whole body with its root as
/// the corpse eater's chain is): its variant, stance, slot (0 the start, 1 the loop, 2 the end), the
/// time into it and the blend (the start fades in from the stance over FADE, the MOTION's 0.2 s
/// transition; the loop and the end join where the clip before ended, their transition 0; the end
/// fades out to the stance).
pub fn posed(p: &Player, l: &Loaded) -> Option<(usize, usize, usize, f32, (f32, f32))> {
    let s = p.special.as_ref()?;
    let (slot, t, blend) = match s.phase {
        Phase::Start(t) => (0, t, (FADE, 0.0)),
        Phase::Count(t) => {
            let d = l.special_clips[s.variant][s.stance][1].as_ref().map_or(1.0, |c| c.duration.max(1e-3));
            (1, t % d, (0.0, 0.0))
        }
        Phase::Stop(t) => (2, t, (0.0, FADE)),
        _ => return None,
    };
    Some((s.variant, s.stance, slot, t, blend))
}

/// Whether `p`'s use holds its upper body (the gun's aim off, as for the other whole-body clips).
pub fn holds(p: &Player) -> bool {
    p.special.is_some()
}

/// A special use's clips for a character of type `ty` (#145): by the variant (`STARTS`: the start
/// MOTIONs of motion types 37, 38 and 39) and the stance (Sc_w1_ / Sc_w2_), the start, its next-motion
/// (the loop, MT 41) and that loop's transition for MT 40 (the end): Hawk's `bypass_start`,
/// `Sc_w_bypass_idle_hi` and `bypass_stop` (37), the low variant's `bypass_idle_lo` (39); Tex's
/// `disarm_hi_start`, `Sc_w_disarm_hi_idle`, `disarm_hi_stop` (38) and the low set's `disarm_lo_*`
/// (39). Only for a type with special actions (its `<combat-skill>` list: Hawk's and Tex's), whose
/// motion set has them, and for a type with the Phase (#206, play_phase.rs): the deathmatch Seers' MT 38
/// is their teleport, `teleport_start` -> `teleport_idle` -> `teleport_stop`, which their skill plays.
pub fn clips(model: &Character, game: &Game, ty: Option<&CharacterType>, feet: [usize; 2]) -> [[[Option<OverlayClip>; 3]; 2]; 3] {
    let none = || [[None, None, None], [None, None, None]];
    let wanted = |t: &&CharacterType| t.skill.as_ref().is_some_and(|s| !s.hazards.is_empty() || s.skill_set == phase::CSKILL_PHASE);
    let Some(ms) = ty.filter(wanted).and_then(|t| game.motion_sets.get(&t.motion_set)) else {
        return [none(), none(), none()];
    };
    let has = |c: u32| model.anims.iter().any(|a| a.name == c);
    let by_name = |n: u32| ms.motions.iter().find(|m| m.name == n && n != 0);
    STARTS.map(|mt| {
        let start = ms.motions.iter().find(|m| m.motion_type == mt);
        let idle = start.and_then(|m| by_name(m.next));
        let end = idle.and_then(|m| m.transitions.iter().find(|t| t.0 == MT_END)).and_then(|t| by_name(t.1));
        [1, 2].map(|stance| [start, idle, end].map(|m| m.and_then(|m| m.clip(0, false, stance, 0, has)).and_then(|n| overlay_clip(model, game, &n, feet))))
    })
}

/// GOAL_SPECIAL and a use under way in an AI squad member's frame (play_orders.rs `think`, before its
/// mode's goal): a use under way holds it (FUN_00029f90 returns 1 while +0x640 is set; the use's
/// step moves it), the goal walks its route (FUN_00029f90: at the dash to 2 m of the point, then the
/// object's +0x140 with the action, else the goal fails). True when either ran.
pub fn think(m: &mut Player, dt: f32, graph: Option<&mut Graph>) -> bool {
    if m.special.is_some() {
        orders::hold(m);
        return true;
    }
    let Some(mut goal) = m.special_goal.take() else { return false };
    let log = log_on();
    let mut graph = graph;
    if !goal.started {
        (goal.started, m.router.straight) = (true, None);
        // (FUN_000ab260 on FUN_0015a500's use point: the valid world point nearest it, in 3D)
        goal.point = graph.as_deref().and_then(|g| {
            g.nodes.iter().enumerate().filter(|(i, _)| g.valid(*i as u32)).min_by(|a, b| a.1.at.distance_squared(goal.object.point)
                .total_cmp(&b.1.at.distance_squared(goal.object.point))).map(|(_, n)| n.at)
        });
        if log {
            println!("t {:.2}: {}: GOAL_SPECIAL to h_{:08x}: {}", m.sim_time, unit_name(m), goal.object.name,
                     goal.point.map_or("no level points: straight to its use point".to_string(), |p| format!("a route to the world point at ({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)));
        }
    }
    let dist = m.position.xz().distance(goal.object.point.xz());
    // (straight at it without points, or where a made map's have no way to it, #720)
    let straight = if dist > GOAL_NEAR { routes::Way::Go { target: goal.object.point, along: dist } } else { routes::Way::There };
    let way = graph.as_deref_mut().zip(goal.point).and_then(|(g, p)| routes::move_out(m, g, Some(p))).unwrap_or(straight);
    let there = match way {
        routes::Way::There => true,
        routes::Way::Stand => {
            goal.stood += dt;
            goal.stood >= GOAL_NO_ROUTE
        }
        routes::Way::Go { .. } => false,
    };
    if there {
        // (the route's end: FUN_00121f10, then the object's +0x140, FUN_00121860)
        if can_use(m, &goal.object) {
            if log {
                println!("t {:.2}: {}: GOAL_SPECIAL's route ends ({:.1} m from the use point)", m.sim_time, unit_name(m), dist);
            }
            start(m, goal.object.clone(), false);
            m.special_goal = Some(goal);
        } else if log {
            println!("t {:.2}: {}: GOAL_SPECIAL fails: no action {}", m.sim_time, unit_name(m), goal.object.action);
        }
        orders::hold(m);
        return true;
    }
    let to = match way {
        routes::Way::Go { target, .. } => Some(target),
        _ => None,
    };
    m.special_goal = Some(goal);
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_request = None;
    m.still_time = 0.0;
    m.idle_pause = 0;
    m.idle_left = 0.0;
    m.crouch_wanted = false;
    // (its steering, pace and turn as MOVE_OUT's: play_orders.rs `move_out`; FUN_000255d0, then
    // FUN_0004d970 at the dash, held to the pace level and slowed near the route's end)
    let dir = to.map(|t| avoid::steer(m, t).0);
    m.router.asked = GOAL_DASH;
    match (graph.as_deref(), dir.is_some()) {
        (Some(g), true) if m.router.walking() => routes::pace_near(m, g),
        (_, true) => routes::pace_to(m, to.unwrap_or(m.position)),
        _ => {}
    }
    let asked = m.router.asked;
    let size = avoid::move_size(asked.min(m.router.cap));
    if let Some(d) = dir {
        avoid::view_turn(m, d, size, dt);
    }
    let way = dir.map_or(Vec2::ZERO, |d| avoid::move_turn(m, d, size, dt));
    if let Some(v) = m.router.avoid.view.filter(|v| v.turned) {
        m.cam_yaw = v.yaw;
    }
    m.cam_pitch = 0.0;
    m.face_yaw = Some(m.cam_yaw);
    m.aim = false;
    ai_fire(m, None);
    if to.is_none() || routes::shore(m, way, dt) {
        m.move_input = Vec2::ZERO;
        m.sprint = false;
        m.walk = false;
        m.router.asked = 1;
        m.router.avoid.stand();
    } else {
        m.move_input = camera_input(m.cam_yaw, way);
        routes::pace(m, asked);
    }
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
    true
}

/// The signals each character's use sent this frame (`Player::special_events`, `post`), to their
/// object's listeners with the character as the subject (FUN_001fe3d0's {signal, iD 0, the user, data
/// -1}); play_triggers.rs `run` delivers them next frame. BF_TRIGGER_LOG shows what they reach.
fn send(mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut events: ResMut<triggers::TriggerEvents>) {
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let subject = u.trigger_name;
        for (from, signal) in u.special_events.drain(..) {
            events.0.push(triggers::ObjectEvent { from, signal, subject, data: -1 });
        }
    }
}

/// A part of the countdown ring's widget (`ring_hud`): slot n's base ring, fill and label.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum RingPart {
    Slot(usize),
    Fill(usize),
    Label(usize),
}

/// The fill ring's texels as the game stores them (h_079bdeb6, bottom row first) and each slot's
/// fill image with the lit count it was last made for (`ring_hud`).
#[derive(Default)]
struct RingFill {
    texels: Option<(u32, u32, Vec<u8>)>,
    images: [Option<(Handle<Image>, usize)>; 2],
}

/// The countdown ring (the widget FUN_000c7660, its update 0xc7930 and draw FUN_000c7b30): for up to
/// two characters whose countdown runs (+0x590 set, +0x584 and +0x588 not 0) and who live, in the
/// controlled character first and then the squad's order, the base ring h_05626ad2 and over it the
/// fill ring h_079bdeb6 drawn with its +0x44 = 1 - left / total: a texel is lit where its grey (the
/// segment's code, 12 steps of about 20 from 21 to 247) is at least that times 255, white; so the
/// segments go one by one from the top clockwise and the last two left of the top go last (take01
/// 5.8-10.8 s: lit = ceil(12 x left / total)). The label is the action word of the character's target.
/// Made when a countdown first runs (none in a game without one), hidden with none running. Kept on the
/// frame the countdown ends (`SpecialUse::ringed`), its fill as the last frame left it: the game's HUD
/// takes the characters' state before their update, so its ring goes a frame after the end (take01's
/// label 0.05 s past it; the demo's went a frame before it). None when the HUD is off for the level
/// (`hud::HudOff`, taken as the level started, #510): the setting changing later in the level
/// neither makes the ring at its first countdown nor stops one that was made.
#[allow(clippy::too_many_arguments)]
fn ring_hud(mut commands: Commands, player: Res<Player>, squad: Res<Squad>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
            mut cache: ResMut<HudImages>, mut fill: Local<RingFill>, mut parts: Query<(Entity, &RingPart, &mut Visibility)>,
            mut nodes: Query<&mut ImageNode>, mut texts: Query<&mut RecordText>, off: Res<super::hud::HudOff>) {
    if off.0 {
        return;
    }
    let counting: Vec<&SpecialUse> = std::iter::once(&*player).chain(squad.0.iter())
        .filter(|u| !u.dead && !u.absent).filter_map(|u| u.special.as_ref()).filter(|s| s.ringed()).take(2).collect();
    if parts.is_empty() {
        if counting.is_empty() {
            return;
        }
        // the widget, made at the first countdown (its own HUD root: the editor hides it with the rest)
        let (base, fill_tex) = (texture(&mut game.0, &mut images, &mut cache, RING_BASE), game.0.texture_rgba(RING_FILL));
        fill.texels = fill_tex;
        fill.images = [None, None];
        let window = commands.spawn((HudRoot, Name::new("special-use ring"), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0),
                                                                                   height: Val::Percent(100.0), justify_content: JustifyContent::Center,
                                                                                   ..default() })).id();
        let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
        let shadow = Color::srgb_u8(10, 10, 10).with_alpha(1.0 - 0.5f32.powf(2.2));
        for n in 0..2 {
            let y = RING_AT.y + RING_STEP * n as f32;
            let slot = commands.spawn((RingPart::Slot(n), ChildOf(screen), Visibility::Hidden, at(RING_AT.x, y, RING_SIZE, RING_SIZE),
                                       flipped(base.clone().unwrap_or_default()))).id();
            let _ = slot;
            commands.spawn((RingPart::Fill(n), ChildOf(screen), Visibility::Hidden, at(RING_AT.x, y, RING_SIZE, RING_SIZE), flipped(Handle::default())));
            commands.spawn((RingPart::Label(n), ChildOf(screen), Visibility::Hidden,
                            record_text("", LABEL_AT.x, LABEL_AT.y + RING_STEP * n as f32, &BODY12,
                                        vec![Color::srgb_u8(LABEL_COLOUR[0], LABEL_COLOUR[1], LABEL_COLOUR[2])], Some(shadow), Across::Centre)));
        }
        // (the parts are drawn from the next frame)
        return;
    }
    let strings = &game.0.strings;
    for (e, part, mut vis) in &mut parts {
        let n = match *part { RingPart::Slot(n) | RingPart::Fill(n) | RingPart::Label(n) => n };
        let want = if counting.get(n).is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        let Some(s) = counting.get(n) else { continue };
        match *part {
            RingPart::Fill(_) => {
                // (the frame it ended: the fill the last frame drew)
                if !s.counting {
                    continue;
                }
                let Some((w, h, px)) = fill.texels.as_ref() else { continue };
                let (w, h) = (*w, *h);
                // the alpha test against 1 - left / total (FUN_000c7b30's +0x44)
                let cut = (1.0 - s.left / s.total).clamp(0.0, 1.0) * 255.0;
                let lit = px.chunks_exact(4).filter(|p| p[3] > 0 && p[0] as f32 >= cut).count();
                if fill.images[n].as_ref().is_some_and(|f| f.1 == lit) {
                    continue;
                }
                let texels: Vec<u8> = px.chunks_exact(4).flat_map(|p| if p[3] > 0 && p[0] as f32 >= cut { [255, 255, 255, p[3]] } else { [0, 0, 0, 0] }).collect();
                let image = Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                                       bevy::render::render_resource::TextureDimension::D2, texels,
                                       bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
                let handle = match fill.images[n].take() {
                    Some((h, _)) => {
                        if let Some(img) = images.get_mut(&h) {
                            *img = image;
                        }
                        h
                    }
                    None => images.add(image),
                };
                if let Ok(mut node) = nodes.get_mut(e) {
                    node.image = handle.clone();
                }
                fill.images[n] = Some((handle, lit));
            }
            RingPart::Label(_) => {
                if let Ok(mut t) = texts.get_mut(e) {
                    let word = action_word(s.object.action, strings);
                    if t.text != word {
                        t.text = word;
                    }
                }
            }
            RingPart::Slot(_) => {}
        }
    }
}

/// The schedule the special uses' and the Power Blade's systems run in (#145): right after `Update`
/// and before `PostUpdate` (bevy's `MainScheduleOrder`), so after the characters' step, as they ran in
/// `Update` after `update_player`. Added to `Update` they moved its other systems: bevy orders a
/// schedule's systems from its whole graph (each set taken out of the node list by a swap, the order
/// picked from the nodes' places), and the six of #145 put the bolts' hits after the chatter's update,
/// every hit reaction a frame later in a fight with neither the blade nor a bypass (e34's fight in fix
/// round 1: the chatter log one tick behind main's, the radar's bubble on two frames). In a schedule of
/// their own `Update`'s order is main's to the system (`BF_SCHEDULE_DUMP`, play_determinism.rs).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpecialUpdate;

/// The use's events to the triggers, the mines' disarms and their pickups (play_sentry.rs: a disarmed
/// mine is taken from the frame after its disarm, as the takes' pickup comes 0.05 s after the end clip,
/// take20 89.99 / 90.05 s) and the countdown ring, after the characters' step (in `SpecialUpdate`).
pub fn plugin(app: &mut App) {
    app.init_schedule(SpecialUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(Update, SpecialUpdate);
    app.add_systems(SpecialUpdate, (send, super::sentry::take_disarmed, super::sentry::disarm, ring_hud).chain().run_if(in_state(AppState::Playing)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The difficulty words' bounds (FUN_000aa340): at or under each.
    #[test]
    fn the_difficulty_word_goes_by_the_time() {
        let none = HashMap::new();
        assert_eq!(difficulty_word(0.0, &none), " (Very Easy)");
        assert_eq!(difficulty_word(2.5, &none), " (Easy)");
        assert_eq!(difficulty_word(5.0, &none), " (Moderate)");
        assert_eq!(difficulty_word(15.0, &none), " (Hard)");
        assert_eq!(difficulty_word(120.0, &none), " (Very Hard)");
    }

    /// The prompt's format makes the data's double space: "to %s %s." with " (Moderate)".
    #[test]
    fn the_own_prompt_has_two_spaces() {
        let none = HashMap::new();
        let text = "to %s %s.".replacen("%s", &action_word(SA_SYSTEM_BYPASS, &none), 1).replacen("%s", &difficulty_word(5.0, &none), 1);
        assert_eq!(text, "to bypass  (Moderate).");
    }

    /// Tex's prompt at a level's mine (5 s, take20 73.3 s: "Hold [X] to disarm  (Moderate).") and at one
    /// a character set down (2 s, FUN_00147570: " (Easy)").
    #[test]
    fn the_disarm_prompt_goes_by_the_mines_time() {
        let none = HashMap::new();
        let text = |time: f32| "to %s %s.".replacen("%s", &action_word(SA_DISARM, &none), 1).replacen("%s", &difficulty_word(time, &none), 1);
        assert_eq!(text(5.0), "to disarm  (Moderate).");
        assert_eq!(text(2.0), "to disarm  (Easy).");
    }

    /// The skills' +0x8c starts (0x13d230, 0x13d930): Hawk's bypass high or low, Tex's disarm MT 38 high
    /// and MT 39 low (every mine), his bash MT 37; nothing else.
    #[test]
    fn the_start_goes_by_the_skill_and_the_low_bit() {
        assert_eq!(variant(skills::CSKILL_HAWK, SA_SYSTEM_BYPASS, false), Some(VARIANT_A));
        assert_eq!(variant(skills::CSKILL_HAWK, SA_SYSTEM_BYPASS, true), Some(VARIANT_C));
        assert_eq!(variant(skills::CSKILL_TEX, SA_DISARM, false), Some(VARIANT_B));
        assert_eq!(variant(skills::CSKILL_TEX, SA_DISARM, true), Some(VARIANT_C));
        assert_eq!(variant(skills::CSKILL_TEX, SA_BARRIER_BASH, true), Some(VARIANT_A));
        assert_eq!(variant(skills::CSKILL_HAWK, SA_DISARM, true), None);
        assert_eq!(variant(skills::CSKILL_TEX, SA_SYSTEM_BYPASS, false), None);
        assert_eq!(STARTS[VARIANT_B], 38);
    }

    /// Tex's +0x94 (0x13d8f0) refuses only his squad's own mine; his +0x80 (0x13d8d0) any item's
    /// disarm, so nobody orders him to one; Hawk's bypass is ordered (take02, take13).
    #[test]
    fn tex_is_never_ordered_to_a_mine() {
        assert!(skill_refuses(skills::CSKILL_TEX, SA_DISARM, Some(true)));
        assert!(!skill_refuses(skills::CSKILL_TEX, SA_DISARM, Some(false)));
        assert!(!skill_refuses(skills::CSKILL_TEX, SA_DISARM, None));
        assert!(!skill_refuses(skills::CSKILL_HAWK, SA_SYSTEM_BYPASS, None));
        assert!(order_refused(skills::CSKILL_TEX, SA_DISARM, true));
        assert!(!order_refused(skills::CSKILL_TEX, SA_DISARM, false));
        assert!(!order_refused(skills::CSKILL_HAWK, SA_SYSTEM_BYPASS, false));
    }
}
