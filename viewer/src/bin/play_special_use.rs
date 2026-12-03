//! Special uses (#145, Hawk's half; todo/145-hawk-actions spec.md, leads.md §2): the objects with
//! reticule-action 6 (RACT_SPECIAL_USE) that a character with the object's special action uses
//! through a countdown, and that the controlled character orders the squad member who has it to
//! use. Hawk's System Bypass (SA_SYSTEM_BYPASS 1) is the one built; Tex's disarm (SA_DISARM 3)
//! shares all of it but his start motion (his skill's +0x8c, 0x13d930) and the mine it ends on. Written
//! from default.xbe's code (the addresses are in the comments and in viewer/docs/code-map/) and
//! checked against the takes (todo/145-hawk-actions: take01 her own, take02 and take13 the order,
//! take04 and take05 the cancel, take14 a hit, take15 her death).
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
//!    show one: spec §1 line 1).
//!  - **The use** (FUN_00121860, then FUN_00120290 each frame; `SpecialUse`): X held 0.3 s, or the
//!    order's route ended. The walk to the object's use point (the run, full tilt, until within
//!    0.25 m), given up after 5 s or 0.9 s without moving; the turn to face the button (within 0.025
//!    rad: BEFORE_USE_OBJECT, 18, to the object's listeners); the start clip (Hawk's skill's +0x8c,
//!    0x13d230: MT 37 `bypass_start`, the gun stowed at its drop_weapon); at its end the countdown
//!    (special_action_start, 0x118d51) in the loop `bypass_idle_hi` for the object's time (5 s on
//!    three of the four); at 0 USE_OBJECT (14) to the listeners (0x122800, FUN_00158140) and the end
//!    clip `bypass_stop`, the gun back at its grab. The object stays usable.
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
//! controlled character (BF_CHARACTER, BF_TEST_GOTO); BF_SPECIAL_LOG=1 logs the use's phases, its
//! events, the countdown, the cancel and the order's goal (=2 also each frame of the walk and the turn:
//! the aim, how far off its point, the body and its request); BF_TRIGGER_LOG=1 shows the events reach
//! the level's triggers (e05's turret trigger: logged only, #233).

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
/// The walk's arrival radius (m, across: FUN_00120b60): 0.25 at an object whose model has the use
/// point (FUN_0015a0d0), else 1.0.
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
/// The special use's motion types (the MT_ table): 37 SPECIAL_USE_A_START (Hawk's high start), 39
/// SPECIAL_USE_C_START (her low start), 41 SPECIAL_USE_IDLE (the loop), 40 SPECIAL_USE_END.
const MT_A_START: i64 = 37;
const MT_C_START: i64 = 39;
const MT_END: i64 = 40;
/// special_action_start, fb1a31ca (name recovered by hashing): the start clip's event at its end
/// (`Sc_w1/w2_bypass_start` at 1.667 s), whose handler 0x118d51 sets char+0x590, the countdown on.
const EV_SPECIAL_ACTION_START: u32 = 0xFB1A_31CA;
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
/// play_usables.rs from the level's placement and its model's hardpoints.
#[derive(Clone, Debug)]
pub struct Object {
    /// its name (what its listeners and the level's triggers call it)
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
    /// its display name ("console"): the prompt's N
    pub label: String,
}

impl Object {
    /// The object for the special action `special` of a placement whose name, origin, use point
    /// (`point`, its hardpoint's if it has one) and button are given.
    pub fn new(name: u32, special: &bf_viewer::bf::level::SpecialAction, origin: Vec3, point: Option<Vec3>, button: Vec3, label: &str) -> Object {
        Object { name, action: special.action, time: special.time, low: special.low, point: point.unwrap_or(origin), button,
                 radius: if point.is_some() { RADIUS_POINT } else { RADIUS_PLAIN }, label: label.to_string() }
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
    /// the start clip, seconds into it (MT 37 / 39)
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
    /// the start's variant (0 the high MT 37, 1 the low MT 39) and the stance its clips are of (0
    /// w1, 1 w2: the gun in hand as the clip starts)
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

/// Whether `u` has the special action `action` (FUN_00121f10): its type's byte +0x294 + action, which
/// the type loader sets for each action of its `<combat-skill>`'s list (`SkillData::hazards`: Hawk's
/// "1 4", Tex's "3"), and its skill's +0x94 (Hawk's 0x280040, Tex's 0x13d8f0: read as yes).
pub fn has_action(u: &Player, action: i64) -> bool {
    action > 0 && u.skill.data.as_ref().is_some_and(|d| d.hazards.contains(&action))
}

/// The start clip's variant the skill's +0x8c plays for `object`, or None when it refuses (the use
/// is then given up: FUN_00120290 at 0x120905). Hawk's (0x13d230) takes action 1 only: MT 37
/// SPECIAL_USE_A_START, or 39 SPECIAL_USE_C_START for the low variant. Tex's (0x13d930: the bash's
/// 37, the disarm's 38 / 39) isn't built: his half of #145.
fn start_variant(u: &Player, object: &Object) -> Option<usize> {
    let skill = u.skill.data.as_ref().map(|d| d.skill_set)?;
    (skill == skills::CSKILL_HAWK && object.action == SA_SYSTEM_BYPASS).then_some(object.low as usize)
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

/// The prompt's case for the object `name` of action `action`, in view of the controlled character
/// `player` and the rest `squad` (their order: the squad list's, FUN_00121f40 takes the first).
pub fn case(player: &Player, squad: &[Player], name: u32, action: i64) -> Case {
    if let Some(s) = player.special.as_ref().filter(|s| s.linked() && s.object.name == name) {
        return Case::Using { counting: s.counting };
    }
    if has_action(player, action) {
        return Case::Own;
    }
    // (the first other living member with it; one a human controls would be "Only Hawk can ...": not
    // in a single-player demo)
    match squad.iter().position(|m| m.in_squad() && !m.dead && !m.absent && has_action(m, action)) {
        Some(i) if squad[i].special.as_ref().is_some_and(|s| s.linked() && s.object.name == name) => Case::InUse(i),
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
/// still sends it; `send` hands them to the triggers.
fn post(u: &mut Player, object: u32, signal: i64) {
    u.special_events.push((object, signal));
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
                    // walk's last point char+0x608: the position setter FUN_001154b0 puts her on it; the
                    // move command zeroed, FUN_0011e570. The demo keeps her height: its feet follow the
                    // ground)
                    (p.position.x, p.position.z) = (s.object.point.x, s.object.point.z);
                    s.last = p.position;
                    s.phase = Phase::Arrived;
                    if log {
                        println!("t {now:.2}: {who}: at the use point ({:.2} m off, put on it), turns to the button: the aim {:.2} rad off, the body {:.2}",
                                 to.length(), facing_error(p, s.object.button, s.aim), facing_error(p, s.object.button, p.yaw));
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
                            println!("t {now:.2}: {who}: the start clip (MT {}, {:.3} s; the body {:.2} rad off the button)", if v == 1 { MT_C_START } else { MT_A_START },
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
                    // subject; MT 40; the links cleared)
                    post(p, name, sig::USE_OBJECT);
                    (s.counting, s.left) = (false, 0.0);
                    s.phase = Phase::Stop(0.0);
                    if log {
                        println!("t {now:.2}: {who}: the countdown ends: USE_OBJECT (14) to h_{name:08x}'s listeners, the end clip");
                    }
                    end_goal(p, name, log);
                }
            }
        }
        Phase::Stop(t) => {
            let d = clip_of(l, &s, 2).map_or(0.0, |c| c.duration);
            let t2 = t + dt;
            // the grab (fa48a9af in w1's at 0.90 s, e141f815 in w2's at 1.17 s): the gun back in hand
            if clip_of(l, &s, 2).and_then(|c| EV_GRAB.iter().find_map(|&e| c.event(e))).is_some_and(|at| t < at && at <= t2) {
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

/// A knock-down during a use (play.rs's ragdoll knock: a shove, a charge, an energy blast; a hit's
/// own knock-down doesn't come during a use, take14): the use ends there with no event, its links
/// cleared (FUN_000c4f10's end, as the knock-down ends a weapon pickup), the gun back in the hand if
/// the start clip had stowed it, an order's goal over. The demo's choice: the game's knock-down
/// during a special use isn't traced nor filmed.
pub fn knocked(u: &mut Player) {
    let Some(name) = u.special.take().map(|s| s.object.name) else { return };
    let log = log_on();
    if !u.holding {
        u.holding = true;
        u.weapon_dirty = true;
    }
    if log {
        println!("t {:.2}: {}: knocked down: the special use ends, no event", u.sim_time, unit_name(u));
    }
    end_goal(u, name, log);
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

/// A special use's clips for a character of type `ty` (#145): by the variant (the start MOTIONs of
/// motion types 37 and 39) and the stance (Sc_w1_ / Sc_w2_), the start, its next-motion (the loop,
/// MT 41) and that loop's transition for MT 40 (the end): Hawk's `bypass_start`, `Sc_w_bypass_idle_hi`
/// and `bypass_stop`, the low variant's `bypass_idle_lo`. Only for a type with special actions (its
/// `<combat-skill>` list: Hawk's and Tex's), whose motion set has them.
pub fn clips(model: &Character, game: &Game, ty: Option<&CharacterType>, feet: [usize; 2]) -> [[[Option<OverlayClip>; 3]; 2]; 2] {
    let none = || [[None, None, None], [None, None, None]];
    let Some(ms) = ty.filter(|t| t.skill.as_ref().is_some_and(|s| !s.hazards.is_empty())).and_then(|t| game.motion_sets.get(&t.motion_set)) else {
        return [none(), none()];
    };
    let has = |c: u32| model.anims.iter().any(|a| a.name == c);
    let by_name = |n: u32| ms.motions.iter().find(|m| m.name == n && n != 0);
    [MT_A_START, MT_C_START].map(|mt| {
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
        orders::hold(m, dt);
        return true;
    }
    let Some(mut goal) = m.special_goal.take() else { return false };
    let log = log_on();
    let mut graph = graph;
    if !goal.started {
        goal.started = true;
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
    let way = match (graph.as_deref_mut(), goal.point) {
        (Some(g), Some(p)) => routes::move_out(m, g, Some(p)),
        _ if dist > GOAL_NEAR => routes::Way::Go { target: goal.object.point, along: dist },
        _ => routes::Way::There,
    };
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
        if has_action(m, goal.object.action) {
            if log {
                println!("t {:.2}: {}: GOAL_SPECIAL's route ends ({:.1} m from the use point)", m.sim_time, unit_name(m), dist);
            }
            start(m, goal.object.clone(), false);
            m.special_goal = Some(goal);
        } else if log {
            println!("t {:.2}: {}: GOAL_SPECIAL fails: no action {}", m.sim_time, unit_name(m), goal.object.action);
        }
        orders::hold(m, dt);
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
    ai_fire(m, None, dt);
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
/// label 0.05 s past it; the demo's went a frame before it).
#[allow(clippy::too_many_arguments)]
fn ring_hud(mut commands: Commands, player: Res<Player>, squad: Res<Squad>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
            mut cache: ResMut<HudImages>, mut fill: Local<RingFill>, mut parts: Query<(Entity, &RingPart, &mut Visibility)>,
            mut nodes: Query<&mut ImageNode>, mut texts: Query<&mut RecordText>) {
    if std::env::var("BF_NO_HUD").is_ok() {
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

/// The use's events to the triggers and the countdown ring, after the characters' step (in
/// `SpecialUpdate`).
pub fn plugin(app: &mut App) {
    app.init_schedule(SpecialUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(Update, SpecialUpdate);
    app.add_systems(SpecialUpdate, (send, ring_hud).chain().run_if(in_state(AppState::Playing)));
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
}
