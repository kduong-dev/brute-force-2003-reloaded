//! The brains of the characters the level's triggers spawn (#227, the tutorial's step 8 of #28;
//! viewer/docs/enemies.md, "The level's characters"): what such a character does on its own, read
//! from default.xbe's AI (the brain at char+0x830 and its goal machine FUN_000377b0; every
//! function cited is in viewer/docs/code-map/ai.md, "AI"). The squad's own AI (play.rs `squad_ai`)
//! and the test map's NPCs (play_testtools.rs `npc_ai`) have no brain, but see by the same sensor
//! (`Sensor`, `glance`; #197). A deathmatch's bots (play_bots.rs) have one since #854 (`bot`: a
//! squad type's set-up in FREEWILL with no home, the product owner's call of 2026-12-20; Reloaded's own
//! use of the brain, as the game's deathmatch runs no AI).
//!
//!  - **The spawn** gives the brain its home (FUN_000dfd90 -> FUN_00017b60, then FUN_002096e0 ->
//!    FUN_00018510): the spawn-trigger's `home-point`; without one, its world point h_131de144,
//!    kept when it's within 5 m of where the copy stands (FUN_0014f7a0; the game picks a nav
//!    point near the copy otherwise, the demo the copy's own spot). With a home-point the brain is
//!    sent home at once (FUN_00018510 posts EVT_RETURN_HOME, 31): GOAL_RETURN_HOME (its update
//!    FUN_00034690) goes there by a route (#336, play_goals.rs `home`) at the pace of the
//!    trigger's `locomotion` (`home_mode`), done within the point's own h_e6564e8a when it has
//!    one, else 2 m (FUN_00026d80). The opening's wall sentry, TUTORIAL_terrorist_5, walks 10.5 m
//!    west along the walkway to wpoint1493 (radius 1) through the opening's first shot (take03).
//!    The trigger's h_f63b86a2 / h_062fbaf0 give its home area (`goals::Leash`, #336), which
//!    holds from the spawn without a home-point and once home with one.
//!  - **The base goal**: what its personality's EVT_BASE entry draws (FUN_00054c40) when nothing
//!    else is on. GOAL_PATROL for h_e176c6ce, the first patrol's two (TUTORIAL_terrorist_2 and
//!    _18) and the base's TUTORIAL_terrorist_6; GOAL_IDLE_VARY for the Red Hand's other
//!    personalities, which cycle their pauses, cautious looks, crouches and random walks home
//!    (#620, play_idle_vary.rs; the idle MOTION they stand in, play_idle_pick.rs); GOAL_WINGMAN_FOLLOW for a squad-type character on the player's
//!    side (the V-squad's Confed marines, through their wingman personality h_ebe6044c): the squad
//!    AI's follow (play.rs `squad_ai`: the game's states since #331, play_follow.rs; in FOLLOW, the
//!    controlled character their leader, as they join no list of the formation). A goal whose
//!    start refuses (a patrol with no route) is struck out and the draw repeated (FUN_00054bc0).
//!  - **Patrol** (GOAL_PATROL: start FUN_0002af70, update FUN_0002b490, the walk FUN_00026d80, a
//!    point reached FUN_00026940; play_goals.rs `patrol_start`, `patrol` since #336, its first leg
//!    a route to a world point near the chain): the route is the chain of the patrol point nearest the
//!    character (3D, FUN_000394b0): the first head (`<patrol-first-point>`) of that point's iD,
//!    then its forward links until there are none or they come back to the head; it starts at the
//!    nearest point's place on it (the head when that isn't on it) and refuses a route under two
//!    points. It walks there (FUN_0004d970 mode 2: the stick at half, a full walk by
//!    FUN_0012c6c0, the relaxed walk clip, the type's turn-rate), each point reached within 2 m
//!    across (FUN_0002b490 passes 2.0; a point's own h_e6564e8a above 0 instead), then the next;
//!    at a point with no forward or no backward link (an end of the chain) the route is turned
//!    round (FUN_00023320 -> FUN_00038d30) and it walks back. A chain whose last point links on to
//!    the head is walked round and round (FUN_00012650); the tutorial's two are open, walked to
//!    and fro. A point's trigger-object would get an event as it's reached (none in the data the
//!    demo plays: logged).
//!  - **Sight** (the sensor FUN_0004d140 with its fov test 0x3d300, the scan FUN_00044140, the
//!    contact clock FUN_00054950; todo/197-ai-sight/answer.md): a hostile is seen within its
//!    sight distance (the placement's `vision` when its h_11cddd9f says so, else its type's
//!    vision-range: 75 m for the Red Hand, 80 the marines) x 1.15 once it's a contact
//!    (FUN_000481c0) x its visibility, within the placement's field-of-view of the way it looks
//!    (60 degrees either way for the Red Hand, 90 the marines: its aim while it fires, else its
//!    facing), and with the world's ray between the two characters' head nodes clear (the pair
//!    table's, FUN_00057a30 -> FUN_0004cfd0 between the FUN_0004cea0 points: `ray_point`,
//!    `line_of_sight`, #244; it meets the terrain and the placed objects, never the blockers and
//!    hinters, #340; the table tests a pair every 0.08 to 5 s and keeps its answer between: a
//!    deathmatch bot reads that table, #928, play_pair_table.rs; every other brain casts its own
//!    ray each frame, Reloaded's own until #564). The gun's range plays no part in it (`Sensor`). A
//!    new sighting becomes a contact; a contact unseen 15 s is forgotten (FUN_00054950), and one
//!    whose stealth visibility is 0.2 or under at once (FUN_00044140). The target is the contact
//!    it fires at, the game's target pick each step (`pick`, #547: FUN_0004a860): the nearest
//!    contact whose sight ray and muzzle line are both clear (a squad type's, the most threatening
//!    one identified), else the one it had, given up once its ray has been blocked 3.75 s
//!    (EVT_TGT_LOST_SIGHT), its muzzle line as long (EVT_SHOT_BLOCKAGE; 1.5 s each for a target in
//!    cover or dodging, FUN_0002e330) or it has been unseen 10 s (FUN_0004a780); a target given up
//!    stays so until a contact's lines clear. The squad's AI and the test map's NPCs see by the
//!    same rule (`glance`): their contacts are forgotten as the brain's, one who hits them is a
//!    contact at once (the stand-in for a wingman's GOAL_INVESTIGATE_GUARD), the squad tells
//!    each other of its targets (`broadcast`, FUN_00045090), and with nothing to fire at they
//!    turn to the last place of one seen in the last 3.75 s, gun up (the goals after it: #26).
//!  - **Alert**: with a target picked it stops its walk and fights (the pick posts EVT_ENEMY_SEEN
//!    about it, whose personality entry draws an attack goal: GOAL_DEBUG1 for `default`'s line, ATTACK_GUARD /
//!    ATTACK_COVER for the others): it faces the target and fires at it while it's seen and
//!    within the gun's reach (play.rs `ai_fire`), the gun raised; unseen, it faces the target's
//!    last place (the demo's turn toward a known contact, `Sensor::toward`: FUN_0002f960, once
//!    named here, is ATTACK_COVER's flank test). It fires only with a clear
//!    **muzzle corridor** (#244, the pair table's second bit, FUN_00057360 through FUN_00057570:
//!    from its gun's muzzle to the target's head node, else to its hips; the terrain, the placed
//!    objects' collision and a *third character* in it block, the blockers, hinters and
//!    projectiles don't; `muzzle_line`, `fire_gate`): else the attack check refuses with reason 4
//!    (FUN_00024f80 at 0x250a1), after it has raised the gun, so the AI turns to the target, gun
//!    up, and holds fire. A terrorist behind its buddy holds fire until one of them moves, where
//!    the head-to-head sight ray alone (which leaves characters out, FUN_00057730) would have it
//!    fire into the buddy. The corridor held blocked for 3.75 s posts EVT_SHOT_BLOCKAGE, the ray
//!    as long EVT_TGT_LOST_SIGHT (the pick's give-up, FUN_0002e330): the attack goal ends with its
//!    EVT_ENEMY_SEEN, and `default`'s draw (REPOSITION_LOS_TO_TGT, else GOAL_PURSUE) follows; with
//!    no contact's lines clear after it, it goes back to its base goal while it knows them (#547).
//!    Its attack goal's approach to its stand-off and its pursuit of a target lost from sight walk routes (#336, play_goals.rs
//!    `fight`); its other moves (strafes, cover, and the game's EVT_SHOT_BLOCKED_BY_FRIEND
//!    reposition: the attack goals' draws) are #26's. Outside its home area it walks back
//!    (GOAL_PATH_TOWARD_HOME, over the fight). Once it knows no contact, or holds no target, it goes back to its base
//!    goal (a patrol from the point nearest it), home first if a shot sent it there.
//!  - **Shot, or shot at, while it knows no enemy**: EVT_DAMAGED_NO_ENEMIES (a hit, 0x3e756) or
//!    EVT_SHOT_AT_NO_ENEMIES (a shot passing close) posts, by `default`'s spawn-events, EVT_USER2
//!    (100: the stun or knock-down) or EVT_USER9 (99: INVESTIGATE_GUARD), EVT_USER1 and
//!    EVT_RETURN_HOME among others. EVT_USER1's quick goal h_f765fc45 would add the shooter to its
//!    contacts ("QUICK GOAL!!! QG ADD OBJ TO CONTACTS being set here", the data's note on every Red
//!    Hand line), but USER2 or USER9 is the queue's front, so USER1 (15.1, a one-shot) goes at the
//!    AI step's end and its quick goal never runs (FUN_0001b4b0; #389's review). The demo's
//!    stand-in: its next sense step makes the shooter a contact, seen or not (`Brain::attacked`,
//!    `sense`); it is identified, and posts EVT_FIRST_ENEMY_KNOWN, once the scan sees it. So a shot
//!    terrorist turns on its shooter, and after the fight goes home. (A brain that knows
//!    an enemy registers the one who hits it itself, at 0x3ea02; a near miss tells it nothing then.)
//!    The player's shots and the AI's alike; a hit from its own side posts none of it (0x3e8fc). Its
//!    hit reaction is play_enemies.rs's.
//!  - **Aim** (FUN_00024f80's FUN_00024c00, with FUN_00024ae0): each time it fires at a character
//!    the aim is on its hips (the root node's place, the vtable +0x40 point, 0x25391; about 1 m
//!    over the feet, `missile::root_point`) with the probability of its accuracy, else off it by
//!    `up` turned about the line of fire by up to 45 degrees either way, 1 m long (1.2 m when it points up
//!    more than 0.7, as for a level shot it always does: a miss goes over the head), shrunk by the
//!    distance under 10 m. The accuracy is the placement's h_072837bb (with h_ec5337fb) or the
//!    type's h_12a04758, in percent, plus 0.05 a difficulty step (halved above 0), held within
//!    half and one and a half of itself and at most 1: the Red Hand's 25 is 0.125 on STANDARD. A
//!    character of a squad a player controls takes no difficulty step: the marines' 60 is 0.6.
//!    The gun's own spread takes the placement's bonus too (play_shots.rs).
//!    A gun whose round falls (the iKhan-GPL's, the campaign hounds' balls) has the aim raised on top
//!    of it, unless the character's type is a squad type (FUN_00024c00's bit 13, set by FUN_00017f80
//!    only with the brain's bit 8 clear), and the shot is held within 1.5 x its blast's radius for
//!    every brain (FUN_00024f80's refusal: play_missile.rs `aim_raise`, `raises`, `lob_holds`, #83).
//!  - **Too close** (#383, play_fallback.rs): a contact seen within its too-close radius (3 m for
//!    the Red Hand and the mutants) posts EVT_TGT_TOO_CLOSE, whose personality entry draws
//!    ATTACK_FALLBACK over the attack goal: it walks 7 m of links away from the target facing it
//!    and firing, and is done 5 m beyond the radius.
//!  - **Calling for help** (#388, play_alarm.rs): an attack goal's start (and each time the demo starts it
//!    again) posts EVT_ALARM_CLOSE_RANGE to the friends within 15 m, whose idle or patrolling brains answer with
//!    GOAL_INVESTIGATE (a run to the point its target stood at, inside their home area); a character's death
//!    names its killer to them (EVT_FRIEND_DEATH_NOISE). A brain in a fight never hears one, and the fight's attack goal
//!    erases an INVESTIGATE it was running (the goal machine erases the record under a goal that took over).
//!
//!  - **The command mode** (`Command`, #318): every character's brain has one (brain+0x58, the
//!    PCMD_ enum, name table 0x3bd210), which picks its personality from its type's `<ai>` and
//!    what its base goal does. The squad starts in FOLLOW with combat and cover allowed (the
//!    constructor 0x16ff0); the Squad Command menu's orders and the hand-over change it
//!    (play_orders.rs, which runs what each mode does for the squad's AI). The menu's Toggle
//!    Ability pushes GOAL_TOGGLE_COMBAT_SKILL over it instead (`Command::toggle`, #333). A level
//!    character that joined the squad (#265, the V-squad's marines) takes the orders since #643: its
//!    command's events, grants and fire hold are the four's (play_orders.rs `update`, `gate`), and
//!    in GUARD and MOVE_OUT its follower branch runs their hold and walk (`orders::order_goal`) in
//!    place of the follow; in FOLLOW and WINGMAN it follows as above, at the mode's distances.
//!
//! Test hooks: `BF_BRAIN_LOG=1` (each brain at its spawn, its goals, routes and points reached,
//! its contacts found, lost and forgotten, who shot at it, and the muzzle corridor to each contact
//! each time it changes: the head's and the hips', the attack check's reason 4; since #547 the target
//! pick's give-ups with their EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE, its targets and its EVT_ENEMY_SEEN
//! posts, and the goals those end); `BF_SIGHT_LOG=1` (the squad's and the NPCs' contacts, and their muzzle
//! corridors the same way); `BF_GOAL_WATCH=<s>` (play_goals.rs:
//! each brain's goal, place and target every s seconds); `BF_TEST_AIM_HOSTILE=<s>` (from that
//! time the controlled character aims at the nearest hostile it can see and fires: the takes' aim
//! helper, to stage a fight); `BF_TEST_MUZZLE_CUT=<name>,<s>` (#547, `test_hooks`: a brain's muzzle
//! line cut from s seconds on, a spot whose line never clears); `BF_IDLE_LOG=1|2|3` and `BF_TEST_IDLE=<behaviour>[,...]`
//! (#620: the calm enemy's idle behaviours and the idle MOTION it stands in, play_idle_vary.rs).

use super::*;
use bf_viewer::bf::character_type::{CharacterType, Placement, PlacementAi};
use bf_viewer::bf::level::PatrolPoint;
use bf_viewer::bf::personality;
use bf_viewer::bf::triggers::{Class, Trigger};

/// EVT_BASE (3, the EVT_ name table 0x3bdb9c): the event every brain has, whose personality
/// entry is its base goal.
const EVT_BASE: i64 = 3;
/// The base goals this module runs (the GOAL_ name table 0x3bcbb4): GOAL_IDLE_VARY (2),
/// GOAL_PATROL (4), GOAL_WINGMAN_FOLLOW (75).
const GOAL_IDLE_VARY: i64 = 2;
const GOAL_PATROL: i64 = 4;
const GOAL_WINGMAN_FOLLOW: i64 = 75;
/// A contact is seen this much farther (FUN_000481c0: 1.15, 0x3f933333, when the brain has it in
/// its contact map already, or is alerted: a turret's pair-table ray is cast on it too,
/// play_turret_ai.rs).
pub(super) const ENGAGED: f32 = 1.15;
/// FUN_0002e330's T (s; 3.75 = 0x40700000): the target pick gives its target up once its sight ray
/// (EVT_TGT_LOST_SIGHT) or its muzzle line (EVT_SHOT_BLOCKAGE) has been blocked longer than this, in
/// the goals the function runs in (`pick`, `lost_event`, #547), and draws REPOSITION or GOAL_PURSUE
/// (play_goals.rs). The squad's AI and the test map's NPCs (`glance`) turn to a contact unseen
/// under it (`Sensor::toward`), their own stand-in.
pub(super) const LOST_SIGHT: f32 = 3.75;
/// FUN_0002e330's T when the contact's own brain is in a goal FUN_0002e2e0 names (a dodge, a stun,
/// a knock-down, ATTACK_COVER, DEBUG1's cover half: 0x2e35d-0x2e36e, 1.5 = 0x3fc00000): the target
/// in cover or dodging is lost, or its shot blocked, in this long (s) instead of LOST_SIGHT.
pub(super) const QUICK_SIGHT: f32 = 1.5;

/// FUN_0002e330's T for a contact whose brain is `quick` (`quick`): QUICK_SIGHT, else LOST_SIGHT.
/// It times both of the function's clocks, the ray's (EVT_TGT_LOST_SIGHT) and the muzzle line's
/// (EVT_SHOT_BLOCKAGE).
pub(super) fn sight_time(quick: bool) -> f32 {
    if quick { QUICK_SIGHT } else { LOST_SIGHT }
}

/// FUN_0002e2e0 for character `u`: whether its brain's current goal is one that shortens the
/// lost-sight clocks of whoever has it as a target (`sight_time`): ATTACK_COVER, or DEBUG1 with
/// brain+0x798 = 0, its cover half (`Cover::holds`, play_cover.rs, #384), a stun or a knock-down
/// (`enemies::reacting`) or a dodge playing (MT_DODGE_LEFT to MT_DODGE_SHORT_RIGHT, 15-18). Only
/// a level character's brain has such a goal here: the squad's and a player's characters are
/// false, the squad's dodges and falls not being brain goals in the demo (#26).
pub fn quick(u: &Player) -> bool {
    let dodging = |mt: i64| (cover::MT_DODGE_LEFT..=cover::MT_DODGE_SHORT_RIGHT).contains(&mt);
    u.brain.as_ref().is_some_and(|b| b.cover.holds())
        || enemies::reacting(u)
        || u.enemy.motion.is_some_and(|p| dodging(p.mt))
        || u.enemy.drive.is_some_and(|d| dodging(d.mt))
}
/// How long (s) in a row a deathmatch bot has to have seen whoever hurt it with one of its lines to him cut, its muzzle line to him clear, before its
/// target pick takes him (`Contact::must_see`), and how long both lines have to have been clear for one it took as he hurt it to stay its target when one
/// of them is cut (`sense`, `pick`). Reloaded's own (#951), a fit. Beside a corner the lines come clear for a frame or two at a time, with the
/// gun's sway or a step: a bot that stopped to fight on such a frame stood there with its line cut, its few rounds going into the corner. In 44 runs of
/// a bot hurt behind mp8's cover or mp1's wall (eleven types, at 15 fps: viewer/docs/brain/bots.md) 21.7% of the rounds stopped short of 70% of the way
/// to him where the first clear frame was enough, 4.7% with 0.2 s and 4.5% with 0.4 s, the first damage came 11.7, 8.3 and 8.5 s after the hit on
/// average, and in the 30 s after it he was hurt 1,184, 1,367 and 1,449 times. So that there is a wait counts, not its exact length.
const LINES_HOLD: f32 = 0.4;
/// A contact alive and unseen this long (s) is forgotten (FUN_00054950 returns 0 at 15 s).
pub(crate) const FORGET: f32 = 15.0;
/// A contact whose stealth visibility (its char+0x15c) is this or under is forgotten at once
/// (FUN_00044140, 0x3a4f90).
const STEALTH_FORGET: f32 = 0.2;
/// A walk's point is reached within this (m, across: FUN_00026d80 tests x and z): the 2.0
/// (0x40000000) GOAL_PATROL's update (FUN_0002b490) and GOAL_RETURN_HOME's (FUN_00034690) pass. The
/// walks are routes since #336 (play_goals.rs, `nav::ARRIVE`); this is the spawn log's.
const ARRIVE: f32 = 2.0;
/// The h_131de144 point is the home only within this of the character (m; FUN_0014f7a0 tests 25,
/// its square), else the game takes a nav point near it.
const HOME_NEAR: f32 = 5.0;
/// GOAL_RETURN_HOME's mode from its +0x94, the spawn-trigger's `locomotion` (h_f27d26c9):
/// FUN_00034690 asks FUN_0004d970 for that speed mode when it's over 2, else for mode 2, and
/// FUN_0004d970 takes the goal's own +0x94 instead whenever it isn't 0. Mode 1 scales the stick
/// to 0.01 (no step: it stays where it is), 2 halves it (a walk), 3 a run, 4 the dash
/// (FUN_00047a40(1); a run with brain+0x3c4 bit 10, BF_TEST_PRISM).
fn home_mode(locomotion: i64) -> i32 {
    match locomotion {
        1 => 1,
        3 => 3,
        g if g >= 4 => 4,
        _ => 2,
    }
}
/// FUN_00024c00: a miss turns `up` about the line of fire by up to this either way (degrees:
/// FUN_00023900(-0.785, 0.785) x 57.2958), is MISS_LONG m long, MISS_HIGH when its y is over
/// MISS_UP, and shrinks by the distance under MISS_NEAR m (x d / 10).
const MISS_ANGLE: f32 = 45.0;
const MISS_LONG: f32 = 1.0;
const MISS_HIGH: f32 = 1.2;
const MISS_UP: f32 = 0.7;
const MISS_NEAR: f32 = 10.0;
/// FUN_00024ae0: the accuracy moves 0.05 a difficulty step (halved above 0), within half and one
/// and a half of itself, at most 1.
const ACCURACY_STEP: f32 = 0.05;

/// A brain's command mode (brain+0x58: the PCMD_ name table 0x3bd210, 12-byte records after the
/// GOAL_ table; -1 INVALID, 6 BASE_MAX / IDLE and 7 SCRIPT_GOAL aren't kept here: the trainer's
/// freeze and the scripts' own goal). Which personality of the type's `<ai>` the brain runs is
/// the mode's (`TypeAi::personalities` in this order). The Squad Command menu's orders
/// (FUN_000c1280): Stand Ground GUARD, Fire At Will WINGMAN, Cover Me FOLLOW, Move To MOVE_OUT.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    Freewill,
    /// the squad's start (the brain's constructor, 0x17734)
    #[default]
    Follow,
    Formation,
    Guard,
    Wingman,
    MoveOut,
}

impl Mode {
    /// The mode of PCMD_ number `n`.
    pub fn from_index(n: usize) -> Option<Mode> {
        [Mode::Freewill, Mode::Follow, Mode::Formation, Mode::Guard, Mode::Wingman, Mode::MoveOut].get(n).copied()
    }

    /// Its PCMD_ number: brain+0x58's value, and the place of its personality in the type's list.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Its name in the table (the takes' watch logs print the number).
    pub fn name(self) -> &'static str {
        ["FREEWILL", "FOLLOW", "FORMATION", "GUARD", "WINGMAN", "MOVE_OUT"][self.index()]
    }
}

/// The allow flags (brain+0x464): bit 0 allow_combat, which the attack check needs to fire
/// (FUN_00024f80 refuses at 0x250c5 without it, unless the current goal is flagged, FUN_00022e20:
/// none of the squad's), and bit 1 allow_cover (GOAL_ATTACK_COVER's and the cover goals' starts).
pub const ALLOW_COMBAT: u8 = 1;
pub const ALLOW_COVER: u8 = 2;
/// How long an event's grant of combat lasts (s): the quick goal h_f0233972 starts the timer at
/// brain+0x468 with 10.0 (0x41200000 at 0x3a74b: FUN_000124f0 sets its time left +0x46c and its
/// length +0x474, and +0x470 bit 0, running), and the attack check starts it again with 10.0 at
/// each shot while it runs (0x254ae-0x254cf: its time left over 0, 0x3a4f88). Take12: granted at
/// 14.41 s, Tex's burst to 15.6 s, cleared at 29.06-29.16 s (the watch log's game clock: 11.6 s
/// after the grant).
pub const GRANT_TIME: f32 = 10.0;

/// A brain's command state (#318): its mode (brain+0x58), allow flags (+0x464) and their grant's
/// timer (+0x468), and the Move To point (+0x8ac). Every character carries one; the squad's AI
/// runs by it (play_orders.rs), and so does a level character that joined the squad (#643: its
/// mode, flags and grants as the four's, its brain's follower branch holding and moving out by the
/// mode, `think`); the other level characters' brains don't read it (they keep their own
/// personality, `Brain`). Not touched while a player controls the character: its brain idles
/// and keeps its mode for when control passes on (FUN_00018230 keeps it and sets the allow flags
/// by it again, `released`; FUN_000c8e80 resets only MOVE_OUT, play_orders.rs).
#[derive(Clone, Debug)]
pub struct Command {
    /// the mode
    pub mode: Mode,
    /// the allow flags (ALLOW_COMBAT, ALLOW_COVER)
    pub allow: u8,
    /// the grant's time left (s), None while its timer is stopped
    pub grant: Option<f32>,
    /// MOVE_OUT's point (brain+0x8ac; the demo's: the order's x, z on the floor)
    pub point: Option<Vec3>,
    /// the events posted to it since its last update (bit n: EVT_ n), its share of the brain's
    /// event queue (+0x404): play_orders.rs `update` takes them through its personality
    pub events: u64,
    /// time in its mode (s): GUARD's kneel waits on it (play_orders.rs)
    pub since: f32,
    /// MOVE_OUT's walk: the nearest it has come to the point (m) and how long it hasn't come
    /// closer (the demo's stall rule, play_orders.rs `move_out`)
    pub best: f32,
    pub stalled: f32,
    /// the character's rounds fired (`Player::shots_fired`) when last looked at: a change is a
    /// round fired since (the demo's bookkeeping for play_orders.rs `mate_firing`)
    pub rounds: u32,
    /// GOAL_TOGGLE_COMBAT_SKILL (127) on top of its goal stack, the Squad Command menu's Toggle
    /// Ability (FUN_000c1280 pushes it, play_orders.rs `toggle_ability`), with the skill's state
    /// its start kept (brain+0x3c4 bit 6, 0x36e80); None with no such goal. Its update sends the
    /// toggle until that state has changed (play_orders.rs `toggle_goal`)
    pub toggle: Option<bool>,
    /// The medkit heal (#329, play_heal.rs): the low-health poll's timer (brain+0x378), EVT_HEALTH_LOW queued, the
    /// heal record (brain+0x890 / +0x892: the stack, the amount, the use started and the use pending) and GOAL_HEAL
    /// on top of the goal stack while its toggle path runs
    pub heal: heal::Heal,
    /// The weapon poll (#931, play_gun_poll.rs): its timer (brain+0x374) and the switch asked for (brain+0x904 bit 0). A mode
    /// change and a hand-over leave both (FUN_00018040, FUN_00018150, FUN_00018230)
    pub guns: gun_poll::GunPoll,
    /// brain+0x3c4 bit 0: the walk line, "on my way" (1ecaeb98), has been said for this order.
    /// FUN_00021b70 (state 9 of the wingman follow) says it once and sets the bit; WINGMAN's mode
    /// change and its allow flags (FUN_00018040, FUN_00018000) clear it, and so does
    /// EVT_LEADER_KILLED (not modelled). The brain's constructor clears it (FUN_00016ff0 at
    /// 0x175ce: `and edx, 0xfffff7c2` on +0x3c4, nothing sets it before), so the demo starts it
    /// clear (`Command::default`). State 9 needs the member's route point (brain+0x6f4), which
    /// FUN_00020b10 zeroes every update in FOLLOW (0x20ddd-0x20de3), so only Fire At Will (mode 4)
    /// reaches it: a fresh brain, in FOLLOW, says nothing on its first walk (#343); `start_walk`.
    pub walk_said: bool,
    /// When it last joined its mode's follow list (the squad's formation record, play_follow.rs
    /// `Formation`): FUN_00018040's end and FUN_00018230 add the member by its mode
    /// (FUN_0005e8b0). A count of those calls in the order they're made (`next_join`), 0 for a fresh
    /// brain, which is in no list: the spawn's set-up (FUN_00017b60) finds no controlled member to
    /// measure from and adds none (`Formation`)
    pub joined: u64,
}

/// The joins to the follow lists so far (`Command::joined`): the order mode changes are made in
/// decides the lists' (FUN_000c1280 gives an order to the selected members in the squad list's
/// slot order, play_squad_menu.rs `SLOT_ORDER`).
static JOINS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The next join's stamp (`Command::joined`).
fn next_join() -> u64 {
    JOINS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

impl Default for Command {
    /// A fresh brain's (the constructor FUN_00016ff0, 0x16ff0-0x17734): mode FOLLOW for a squad
    /// type (6 first, then 1 when the type's +0x1a8 bit 0 is set: the four and the marines; others
    /// get FREEWILL, but only the squad runs by this), and allow_combat and allow_cover set by the
    /// constructor's own `| 3` at its start, not by FUN_00018000 (which would clear them for
    /// FOLLOW): every take's fresh e34 start reads mode 1, allow a3, and take11's members fight at
    /// once from it. The grant's timer stopped, no goal pushed, and the walk line's bit 0 clear
    /// (`walk_said`): the takes' snapshots were taken mid-play with the squad past its first walk,
    /// none said it before an order (#33 take04: a 40 m follow walk, no line); the walk line is
    /// Fire At Will's alone (`walk_said`, #343), so a fresh start's walks say nothing.
    fn default() -> Self {
        Command { mode: Mode::Follow, allow: ALLOW_COMBAT | ALLOW_COVER, grant: None, point: None, events: 0, since: 0.0, best: f32::MAX, stalled: 0.0, rounds: 0,
                  toggle: None, heal: heal::Heal::default(), guns: gun_poll::GunPoll::default(), walk_said: false, joined: 0 }
    }
}

impl Command {
    /// The mode change (FUN_00018040, inlined at its other sites; mode in EAX): skipped when the
    /// brain is in `mode` already, but for MOVE_OUT, which takes the new point. FREEWILL becomes
    /// WINGMAN for a squad brain (+0x3c4 bit 8, every brain this runs for); WINGMAN stops the
    /// grant's timer (+0x46c / +0x474 zeroed, +0x470 = (& 0xfa) | 2); MOVE_OUT stores the point.
    /// Then the allow flags by the new mode (FUN_00018000), and the goal stack and event queues
    /// emptied and the base goal drawn again (FUN_00039f00, FUN_00055b50, FUN_00015fe0,
    /// FUN_0001a4e0: here its walk and pause start over, play_orders.rs `order`; a Toggle
    /// Ability's goal still on the stack goes with it), and the member added to its mode's follow
    /// list (FUN_0005e8b0, `joined`). True when it changed.
    pub fn set_mode(&mut self, mode: Mode, point: Option<Vec3>) -> bool {
        if self.mode == mode && mode != Mode::MoveOut {
            return false;
        }
        let mode = if mode == Mode::Freewill { Mode::Wingman } else { mode };
        if mode == Mode::Wingman {
            self.grant = None;
        }
        if mode == Mode::MoveOut {
            self.point = point;
        }
        self.mode = mode;
        self.allow_by_mode();
        self.events = 0;
        self.since = 0.0;
        self.best = f32::MAX;
        self.stalled = 0.0;
        self.toggle = None;
        // (the heal goal and its event go with the goal stack and the event queues; the heal record at brain+0x890
        // isn't the goal's and stays, an armed use with it: play_heal.rs `Heal::mode_changed`)
        self.heal.mode_changed();
        self.joined = next_join();
        true
    }

    /// The allow flags by the mode (FUN_00018000): FREEWILL and WINGMAN set allow_combat and
    /// allow_cover (and clear +0x3c4 bit 0, `walk_said`); FOLLOW, GUARD and MOVE_OUT clear them;
    /// FORMATION leaves them.
    fn allow_by_mode(&mut self) {
        match self.mode {
            Mode::Freewill | Mode::Wingman => {
                self.allow |= ALLOW_COMBAT | ALLOW_COVER;
                self.walk_said = false;
            }
            Mode::Follow | Mode::Guard | Mode::MoveOut => self.allow &= !(ALLOW_COMBAT | ALLOW_COVER),
            Mode::Formation => {}
        }
    }

    /// Control passing on from its character (FUN_0008a720 -> FUN_00018230): the mode kept, and for
    /// a squad brain the allow flags set by it again (FUN_00018000 at FUN_00018230's end): one left
    /// in FOLLOW, GUARD or MOVE_OUT holds fire until an event allows it. #33 take02: Tex's a3 went
    /// a0 at the hand-over to Hawk (2.96 s), Hawk's a3 a0 when she was left in turn (6.47 s). The
    /// events posted while it was controlled are dropped with it (its brain idled: the last
    /// frame's would otherwise grant combat a frame after the reset). It joins its mode's follow
    /// list again (FUN_00018230's FUN_0005e8b0, at 0x1829f; the player taking it took it out,
    /// FUN_00018150's FUN_0005e600).
    pub fn released(&mut self) {
        self.allow_by_mode();
        self.events = 0;
        self.joined = next_join();
    }

    /// The quick goal h_f0233972 (FUN_0003a4a0 at 0x3a744): allow_combat set and the grant's timer
    /// started at GRANT_TIME.
    pub fn grant_combat(&mut self) {
        self.allow |= ALLOW_COMBAT;
        self.grant = Some(GRANT_TIME);
    }

    /// The quick goal h_ea874132 (0x3a64e): allow_cover set (no timer).
    pub fn allow_cover(&mut self) {
        self.allow |= ALLOW_COVER;
    }

    /// FUN_000435f0's grant for a hostile turret whose ray is clear (#540, play_turret_contacts.rs `sense`):
    /// allow_combat set (brain+0x464 |= 1) with no timer, a running grant left to run (its run-out clears the bit,
    /// which the next step sets again).
    pub fn allow_combat(&mut self) {
        self.allow |= ALLOW_COMBAT;
    }

    /// Its own shot (the attack check's tail, 0x254ae): a running grant starts again at GRANT_TIME.
    pub fn fired(&mut self) {
        if self.grant.is_some_and(|t| t > 0.0) {
            self.grant = Some(GRANT_TIME);
        }
    }

    /// The member walks to its route point (FUN_00021b70, the wingman follow's state 9, the gate
    /// call at 0x21cba: `if bit 0 clear { set it; say 1ecaeb98 }`): true the first time since the
    /// bit was cleared, in WINGMAN only, when the line is to be said (through the gate: 75%, a 20 s
    /// replay delay, priority 2). In any other mode the machine can't reach state 9 (FOLLOW's
    /// FUN_00020b10 zeroes the route point brain+0x6f4 every update, 0x20ddd-0x20de3), so it says
    /// nothing and leaves the bit (#343). Only the first entry of WINGMAN's list gets a route point
    /// (FUN_0001adf0 -> FUN_0005ea10): play_follow.rs `walk_line` asks it for that one (#331).
    pub fn start_walk(&mut self) -> bool {
        self.mode == Mode::Wingman && !std::mem::replace(&mut self.walk_said, true)
    }

    /// Whether it may fire (allow_combat, FUN_00024f80's test at 0x250c5).
    pub fn may_fire(&self) -> bool {
        self.allow & ALLOW_COMBAT != 0
    }

    /// Queue event `event` (EVT_ n, under 64) for its next update.
    pub fn post(&mut self, event: i64) {
        if (0..64).contains(&event) {
            self.events |= 1 << event;
        }
    }

    /// One frame (`dt` s) of its clocks: the time in its mode, and the grant's timer, which run
    /// out clears allow_combat outside WINGMAN (the AI update FUN_0001afe0, 0x1b1ff-0x1b235: a
    /// squad brain not in mode 4 whose +0x470 has bits 0 and 1, running and run out). True when
    /// the grant ran out this frame.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.since += dt;
        let Some(t) = self.grant else { return false };
        let t = t - dt;
        if t > 0.0 {
            self.grant = Some(t);
            return false;
        }
        self.grant = None;
        if self.mode != Mode::Wingman {
            self.allow &= !ALLOW_COMBAT;
        }
        true
    }
}

/// The brains run inside play.rs's `update_player` (`sense`, `think`, `attacked`, `held`); the
/// plugin adds the aim helper hook, between the frame's input and the characters' step.
pub fn plugin(app: &mut App) {
    // (after the other input hooks, the free camera's input gate before them: it wins over
    // BF_TEST_TRIGGER's fire, and drives the character under the free camera too)
    app.add_systems(Update, aim_hostile.after(read_input).after(ammo::test_trigger).before(update_player).run_if(in_state(AppState::Playing)));
}

/// A level character's brain (`Player::brain`): see the module notes. Its goals' walks and their
/// state are play_goals.rs's (`Player::goals`, #336).
pub struct Brain {
    /// its name for the log (the spawn's copy name)
    label: String,
    /// its personality: the placement's wingman one for a follower, else its freewill one
    personality: u32,
    /// its home (brain+0x1ec): where (the log's: the walk home is a route to the home's point, which
    /// ends within that point's own radius, else 2 m), whether it heads there first (an
    /// EVT_RETURN_HOME waiting: the spawn's home-point, or a shot while it knew no enemy), and at
    /// what mode (`home_mode`: 1 stays)
    home: Option<Vec3>,
    go_home: bool,
    home_mode: i32,
    /// the home's world point: its name (the trigger's home-point, else its h_131de144 point when
    /// within HOME_NEAR of the copy; 0 for neither: the copy's own world point then, char+0x24c as
    /// FUN_00018510 takes it), and its node in the level's graph once found (`home_node`)
    home_name: u32,
    home_node: Option<u32>,
    /// a null home (brain+0x1ec's +0 = 0): GOAL_HOME_POINT_CLEAR's (0x36e40), or a HOME_POINT_SET whose point isn't on the
    /// level (#655, play_ai_triggers.rs). `home_node` finds none then, where it would take the copy's own point
    home_gone: bool,
    /// brain+0x3c4 bit 11: GOAL_RETURN_HOME's start refused once (0x3466d), and refuses since
    home_refused: bool,
    /// The brain's last GOAL_RETURN_HOME ended in a walk given up at `locomotion` 1 (`goals::home`: mode 1 is the stick at 0.01, a stand,
    /// which never reaches home, FUN_0004d970 reading the goal's +0x94), the brain off its home: in the game that goal never ends and
    /// GOAL_IDLE_VARY under it never runs, so `calm` stands instead of running it (#620). The spawn's RETURN_HOME sets it, and so does any
    /// later one given up at mode 1 (a shot's EVT_RETURN_HOME, given the spawn's `home_mode` as #336 reads it); a RETURN_HOME that ends another way
    /// clears it: one that starts at home (done, the leash holds) or is refused (`home_refused`, which falls through to the idle, as the
    /// game's refused goal does). Nothing else ends it: a guess, as a fight's end may end the goal in the game (an empty route).
    home_stands: bool,
    /// the home area's leash (brain+0x1ec's record: FUN_00023630), which GOAL_PURSUE's start tests
    /// the target with and the sense step the character (EVT_PAST_HOME_AREA: play_goals.rs
    /// `past_home`)
    leash: goals::Leash,
    /// the base goal drawn from EVT_BASE (None: not drawn yet), and the goals refused
    base: Option<i64>,
    refused: Vec<i64>,
    /// a squad-type character on the player's side: follows the leader
    follows: bool,
    /// its accuracy in percent (FUN_00024ae0's before the difficulty), and its gun's spread bonus
    /// (FUN_00222b30)
    accuracy: f32,
    pub gun_bonus: f32,
    /// the contact it fires at (brain+0xa0, the target pick's, `pick`; the hostiles it knows are its
    /// character's, `Player::sensor`): none while every contact's ray or muzzle line is cut after a
    /// give-up (#547)
    target: Option<Who>,
    /// the contact the EVT_ENEMY_SEEN in its heap is about (FUN_0004a860's post, `pick`; at most one:
    /// a post deletes the others, FUN_000395d0(4)), None while none is queued: the give-up deleted it
    /// (FUN_0003d920), or its attack goal failed with the target gone. The attack goal runs on it, the
    /// calls and the scripts' filters read it (#547)
    seen_about: Option<Who>,
    /// a post of the pick's not yet taken by `think`: the running attack goal ends and is drawn again,
    /// a REPOSITION or PURSUE ends (its event deleted, FUN_000395d0 at 0x4ab36 and 0x4ab3f)
    posted: Option<Who>,
    /// FUN_0002e330's EVT_TGT_LOST_SIGHT (7) or EVT_SHOT_BLOCKAGE (0x21) from the pick's give-up, about
    /// the target given up, waiting for `think`'s goal machine to draw its goal (`goals::draw_lost`); a
    /// post deletes it
    lost: Option<(i64, Who)>,
    /// who shot at it since the last frame (registered by the next `sense`). It posts no EVT_FIRST_ENEMY_KNOWN itself
    /// (#389): a hit on a brain that knew no enemy posts EVT_DAMAGED_NO_ENEMIES only (0x3e8e4-0x3e95c), whose USER2
    /// (100) is the queue's front, as a near miss's USER9 (99) is, so EVT_USER1 (15.1, one-shot) goes at the step's
    /// end and its quick goal ADD OBJ TO CONTACTS never runs. The contact the demo registers (its stand-in for the
    /// shooter learned) is identified by the next sense steps and posts the event as the scan does, once seen
    attacked: Option<Who>,
    /// who hurt it since the last frame, a deathmatch bot's alone (`hit_by`, #951): the world's pair table casts its pair with each
    /// before the next `sense` (play_pair_table.rs), which makes each one a contact it has identified
    hit_by: Vec<Who>,
    /// the characters a call for help told it of since the last frame, which a quick goal made contacts
    /// (ADD OBJ TO CONTACTS: a friend's death names its killer, play_alarm.rs), registered by the next `sense`
    learned: Vec<Who>,
    /// its cover fields and GOAL_DEBUG1's (brain+0x510.., holder+0x758..: play_cover.rs, #384)
    pub cover: cover::Cover,
    /// brain+0x3c4 bit 5: EVT_FIRST_ENEMY_KNOWN has been posted (`first_known`, the scan at 0x4438e and the
    /// quick goal ADD OBJ TO CONTACTS at 0x3a7d9 set it; only the brain's init clears it, 0x175ce): once a life,
    /// whatever its goal made of it (#389)
    first_known: bool,
    /// a deathmatch bot's brain (#810, `bot`; Reloaded's own, as the bot's brain is): its base goal gives way to the hunt
    /// and the roam once it has been calm a while (play_bot_hunt.rs), GOAL_IDLE_VARY's 60 s lock is off for it, and a fight
    /// that can do nothing gives way to the close-in (play_bot_close.rs, #914). Nothing marked a bot before (`home_gone` is
    /// GOAL_HOME_POINT_CLEAR's too)
    bot: bool,
}

/// A contact (an entry of the brain's map brain+0x358: kind 1, a living enemy character): who,
/// how long it's been unseen (+0x18), where it was last seen (+0x3c), its muzzle line (the
/// attack check's second pair bit, `Muzzle`), whether the brain has it identified (#389), and
/// the bits and clocks the target pick reads (#547: bit 0, the ray's bit 3, +0x24 and +0x28, the
/// muzzle line's +0x34 and +0x38).
#[derive(Clone, Copy, Debug)]
struct Contact {
    who: Who,
    unseen: f32,
    last: Vec3,
    /// the entry's +0xc: how long (s) it has been seen without a break (FUN_00054950, from the map update
    /// FUN_000447b0 at 0x44e0c after the scan: + the AI step's time while the entry's bit 5 is set, the sensor
    /// accepting it and the head-to-head ray clear, 0 after a step without). The clock the identification reads
    /// (`identifies`); a goal's start doesn't touch it (0x23f20 zeroes +0x14 / +0x18, not +0xc)
    sight: f32,
    /// the entry's +0x80 bit 2, "identified" (FUN_00054f90 from FUN_00043000 at 0x4315e, `identifies`): set
    /// once and never cleared while the entry lives. The alert state follows it (`Sensor::alert_step`), and its
    /// first one seen posts EVT_FIRST_ENEMY_KNOWN (`sense`)
    identified: bool,
    /// the entry's +0x80 bit 0: set at a step it is seen (bit 5; FUN_00054950 at its tail, 0x54b5f-0x54b6c) and
    /// never cleared while the entry lives. A contact only told of (a call's quick goal, a squadmate's broadcast)
    /// has it clear until the scan sees it: the non-squad target pick passes such a one over (0x49b96, `pick`;
    /// #547)
    marked: bool,
    /// the entry's +0x80 bit 3: the head-to-head sight ray to it clear at this step's look (FUN_00043000's record
    /// [4], the pair table's ray bit, asked only of a contact in reach and whatever way the character faces: 0 out
    /// of reach). Bit 5 ("seen") is this and the sensor's yes (the field of view) together. The target pick reads
    /// it (FUN_0004a780, 0x49b9c, 0x49aaf: #547)
    ray: bool,
    /// the entry's +0x28: how long (s) `ray` has been false in a row (FUN_00054950: +0x20 and +0x28 count while
    /// it is, both 0 once it is set). FUN_0002e330 posts EVT_TGT_LOST_SIGHT past T (0x2e39a)
    dark: f32,
    /// the entry's +0x24: how long (s) `ray` has been true in a row (+0x1c and +0x24 count while it is):
    /// GOAL_PURSUE's end reads it (FUN_0002c730, node+0x30)
    lit: f32,
    /// the pair table's bit for "my muzzle line to it is clear" (entry+0x14 bit 1 or 2,
    /// FUN_00057570): renewed only on a frame the head-to-head ray is clear, else kept
    /// (FUN_00057730 leaves the direction bits alone with the ray blocked)
    pair: bool,
    /// the contact entry's bit 4 (+0x80): the pair's bit while the contact is in reach, clear out
    /// of it (FUN_00043000 leaves the record's [5] at 0 then). The attack check's reason 4
    /// (FUN_00024f80 at 0x250a1) and the target pick (0x49ba4, 0x49ab9) read it
    line: bool,
    /// the entry's +0x38: how long (s) `line` has been false in a row (FUN_00054950's clock for
    /// the muzzle line blocked). FUN_0002e330 posts EVT_SHOT_BLOCKAGE past 3.75 s
    blocked: f32,
    /// the entry's +0x34: how long (s) `line` has been true in a row (+0x2c and +0x34 count while it is):
    /// GOAL_PURSUE's end reads it (FUN_0002c730, node+0x40)
    open: f32,
    /// (#951, a deathmatch bot's alone, Reloaded's own) he hurt the bot, and its lines to him haven't been clear LINES_HOLD s in a row since (`sense`).
    /// With one of them cut as he did, the bot, while it has no target, takes him only once it has seen him, its muzzle line to him clear, for as long
    /// (`sighted`), and the hunt goes on after him till then. With both clear he is its target at once, and `pick` lets him go to the hunt if one of them
    /// is cut before that
    must_see: bool,
    /// (#951, a deathmatch bot's alone, Reloaded's own) he hurt the bot since its target pick last ran, both its lines to him clear then and at every look
    /// since. The pick settles it in the same step (`Sensor::settle_hits`), but for one that a grenade throw, a dodge, a stun or a knock-down holds: the
    /// hit waits for it, and a line cut meanwhile makes him one it `must_see` (`Sensor::judge_hits`)
    hit: bool,
    /// the corridor result last logged for it (BF_BRAIN_LOG, BF_SIGHT_LOG: change only)
    logged: Option<Muzzle>,
}

impl Contact {
    /// A new entry for `who`, last seen at `at`: its muzzle line taken as clear until the first
    /// look at it (`tick_line`), not marked (bit 0: the first step it is seen sets it) and its ray
    /// bit clear until then.
    fn new(who: Who, at: Vec3) -> Contact {
        Contact { who, unseen: 0.0, last: at, sight: 0.0, identified: false, marked: false, ray: false, dark: 0.0, lit: 0.0, pair: true, line: true,
                  blocked: 0.0, open: 0.0, must_see: false, hit: false, logged: None }
    }

    /// Whether it has been seen (`sight`: in reach, in the character's view, the ray clear) LINES_HOLD s in a row, its muzzle line clear as long (#951).
    fn sighted(&self) -> bool {
        self.sight >= LINES_HOLD && self.open >= LINES_HOLD
    }

    /// Whether both lines to it, the sight ray and the muzzle line, have been clear LINES_HOLD s in a row (#951): of one who hurt a deathmatch bot, that no
    /// corner is between them.
    fn held(&self) -> bool {
        self.lit >= LINES_HOLD && self.open >= LINES_HOLD
    }

    /// Whether the target pick may take it: the entry's bits 3 and 4 both set, as both of the game's choosers ask (0x49b82-0x49ba9, 0x49aa7-0x49ac6),
    /// and for one it `must_see` first, `free` (the brain has no target), that it has (`sighted`, #951).
    fn takes(&self, free: bool) -> bool {
        self.ray && self.line && (!free || !self.must_see || self.sighted())
    }

    /// This frame's look at the entry (`l`, from `Sensor::lines` or `lines_by`; None for a hostile not in the
    /// frame's list): its ray bit 3 (the head-to-head ray, in reach), the pair table's muzzle bit
    /// renewed when the corridor was tested (the ray being clear), the entry's bit 4 from it
    /// (FUN_00043000's write of +0x80), and FUN_00054950's clocks of both by `dt`: each one's
    /// "blocked" clock back to 0 once its bit is set, counting while it is clear, and its "clear"
    /// clock the other way round.
    fn tick_line(&mut self, l: Option<&Line>, dt: f32) {
        if let Some(m) = l.and_then(|l| l.fresh) {
            self.pair = m.clear;
        }
        self.ray = l.is_some_and(|l| l.ray);
        (self.dark, self.lit) = if self.ray { (0.0, self.lit + dt) } else { (self.dark + dt, 0.0) };
        self.line = l.is_some_and(|l| l.reach) && self.pair;
        (self.blocked, self.open) = if self.line { (0.0, self.open + dt) } else { (self.blocked + dt, 0.0) };
    }
}

/// An AI's sensor (`Player::sensor`: the object at char+0x1b4, vtable 0x39dce8, which holds the
/// placement's `<ai>` record) and the hostiles it knows (a brain's contact map brain+0x358, kind 1;
/// the squad's AI and the test map's NPCs, which have no brain, keep theirs here too). See the
/// module notes, "Sight", and todo/197-ai-sight/answer.md.
#[derive(Clone, Debug, Default)]
pub struct Sensor {
    /// its sight distance (m; the sensor's +0xa8, 0x10fb90): the placement's `vision` when its
    /// h_11cddd9f is set, else the type's vision-range (75 for e40's Shrikes and the Red Hand, 80
    /// for Brutus, Hawk, Tex and the marines, 105 for Flint); 0 without a type, when the held
    /// gun's range stands in (`reach`: the demo's own)
    pub vision: f32,
    /// its field of view (degrees either way of the way it looks; the fov test 0x3d300): the
    /// placement's field-of-view (char+0x1e0, h_1b2327a0; 60 on the Red Hand, 90 on the marines),
    /// the type's half-fov for a character with no placement (the squad on a map that doesn't
    /// place it, the test map's NPCs of a type: 90 for the squad, 60 or 90 for the rest; the
    /// lead's call for #197, as the game's characters all come from a placement); 0 without a
    /// type: all round (the demo's)
    pub fov: f32,
    /// the hostiles it knows
    contacts: Vec<Contact>,
    /// who hit it since the last frame, for an AI with no brain (`attacked`; registered by the
    /// next `glance`, as a brain's `sense` does its own)
    shot_by: Option<Who>,
    /// the squad broadcast's timer (brain+0x158, `broadcast`): s to its next look
    broadcast: f32,
    /// its type's perception and stealth (`TypeAi::perception`, `stealth`: the AI settings' +0x88 and +0x8c,
    /// h_f1c85c44 and h_09c1a3e9): the bases of FUN_00054e00's and FUN_00054ec0's scores (#389)
    perception: f32,
    pub stealth: f32,
    /// brain+0x770, the alert state (FUN_00047730, `alert_step`; 0 from the brain's constructor, 0x16b86): 0
    /// until a contact is identified, then 1, 2 while the attack check has passed within ALERT_FIRED s, back
    /// to 0 when the contact map empties (3 is GOAL_HIDE's, 0x2b7a6: set by play_hide.rs, #453, and left alone by the step
    /// until its end sets 0). Kept here, with the
    /// contacts, for the brains and the test map's NPCs set to fight; the squad's AI and the controlled
    /// character keep 0. Its readers: the perception score (`perception_now`), the sight reach (FUN_000481c0's
    /// 1.15 for any candidate, `scan`) and the pace ramp's fast settings (FUN_00058670, play_routes.rs
    /// `fast_pace`, #434)
    alert: u8,
    /// brain+0x784: seconds since the attack check last passed every refusal (FUN_00024f80 zeroes it at
    /// 0x25374; FUN_00047730 adds the AI step's time each call; 0 from the constructor, 0x16bbb). The demo's
    /// pass is a round fired (`Player::fire` the frame before)
    fired: f32,
    /// the awareness record's timer ([brain+0x1b0]+0x10, FUN_00016300): s left of the 4 s
    /// QG_RESET_CAUTIOUS_IDLE_TIMER starts (`cautious_start`), ticked with the brain's timer list (0x1b0d7);
    /// the perception is 0.25 higher while it runs (FUN_00054e00 at 0x54e24-0x54e3a)
    cautious: f32,
    /// char+0x578, the cautious idle's timer (#620, play_idle_pick.rs): s left, above 0 while the idle MOTION pick
    /// (0x116ea0) takes `cautious-idle`, the look-around, over `general-idle`. Set to 20 by
    /// QG_RESET_CAUTIOUS_IDLE_TIMER (`cautious_start`), by FUN_00047730 in the alert states 1 to 3 (`alert_step`)
    /// and by GOAL_IDLE_VARY's PAUSE_CAUTIOUS (play_idle_vary.rs); zeroed by its PAUSE and PAUSE_LOOK every
    /// update; counted down by the character's movement step FUN_001195c0 (0x1197ec, play_idle_pick.rs `tick`)
    pub idle_cautious: f32,
    /// its hearing value (the sensor's getter 0x10fbc0, its vtable +0xb0, which the hearing rule FUN_0004d230
    /// reads): the placement's `hearing` when its h_fd7e60ff is set, else the type's `hearing-range`; 0 without
    /// a type (every noise heard: no brain of the demo's is without one). See `hearing::heard` (#387,
    /// play_hearing.rs)
    pub hearing: f32,
    /// its type's `<footprint force>` (type+0x21c, `CharacterType::footprint_force`): the factor on its movement
    /// noise's radius (FUN_0001aeb0, `hearing::movement`); 0 without a type
    pub footprint: f32,
    /// how fast its AI's view turns (rad/s): FUN_00019ed0's type+0x2d0 (the type's turn-rate) x char+0x7ec, which the
    /// brain's set-up makes 200 / (the rate x 57.2958) (0x17699-0x176ab: 200 degrees a second) and then, for a type
    /// without the squad bit (type+0x1a8 bit 0, h_e78efbb2: `CharacterType::player_type`), 1.8 (0x17737): the e23
    /// Ugly's 90 degrees a second make 162. The turn of GOAL_INVESTIGATE and INVESTIGATE_GUARD reads it (#387,
    /// play_alarm.rs; the takes' turns of 161-173 degrees in 1.18-1.29 s, take04's in 0.86); the squad's route
    /// walkers keep their 200 (play_avoid.rs `view_turn`). 200 degrees a second without a type
    pub view_rate: f32,
    /// its kind-5 contacts, the hostile turrets (FUN_000435f0, the contact map's other kind), with the EVT_TURRET
    /// queued about one and the GOAL_ATTACK_GUARD it runs on one (#540, play_turret_contacts.rs): kept here beside
    /// the kind-1 contacts so `clear` drops them too
    pub(super) turrets: turret_contacts::TurretSense,
    /// BF_TEST_MUZZLE_CUT's staging (`test_hooks`, #547): its muzzle line to every contact is cut, whatever the corridor and
    /// the gun (`Why::Cut`)
    cut: bool,
}

/// FUN_00054f90's first sure branch: two characters under this far apart (m, 3D, node position to node
/// position: 225.0, 0x3a5284, against the squared distance, strictly) identify each other at once. A bot's hunt goes for a
/// point this near a target it can't see (play_bot_hunt.rs, #939).
pub(super) const IDENTIFY_NEAR: f32 = 15.0;
/// FUN_00054f90's second branch: the seen character's stealth less this times the seconds it has been seen
/// without a break (0.5, 0x3a4f74) against the watcher's perception.
const IDENTIFY_RATE: f32 = 0.5;
/// FUN_00054e00's terms by the watcher's alert state (brain+0x770): 0 less 0.25 (0x3a5028), 1 plus 0.25, 2
/// and 3 plus 0.5 (0x3a4f74; the jump table 0x54eac).
const PERCEPTION_BY_ALERT: [f32; 3] = [-0.25, 0.25, 0.5];
/// FUN_00054e00's term while the awareness record's timer runs (0.25, 0x3e800000 at 0x54e3a).
const PERCEPTION_CAUTIOUS: f32 = 0.25;
/// QG_RESET_CAUTIOUS_IDLE_TIMER's length (s): FUN_000124f0 at 0x3a5fa with 4.0 (#387 answers §4).
pub(super) const CAUTIOUS_TIME: f32 = 4.0;
/// The AI view's turn rate for a squad type (rad/s): 200 degrees a second (0x3a52dc over the type's rate, 0x17699-0x176ab;
/// `Sensor::view_rate`).
const VIEW_RATE_SQUAD: f32 = 3.490_658_5;
/// char+0x7ec for a type without the squad bit: 1.8 (0x3fe66666 at 0x17737), times the type's turn-rate
/// (`Sensor::view_rate`).
pub(super) const VIEW_RATE_OTHER: f32 = 1.8;
/// FUN_00047730's limit on brain+0x784 (s, 0x3a4fd4: 5.0): state 1 goes to 2 while the attack check passed
/// within this, state 2 back to 1 once it hasn't for this long.
const ALERT_FIRED: f32 = 5.0;
/// FUN_00054ec0's terms by the seen character's motion, in the order it tests them: MT_CROUCH (6, char+0x1f8)
/// plus 0.5; MT_CROUCH_WALK (7) plus 0.25; its current MOTION an idle, none or stop one (19, 0, 43: char+0x1fc's
/// type) plus 0.1 (0x3dcccccd); a walk (FUN_00126b40: 4, 28, 29, 32, 33, 47) nothing; a run (FUN_00126a40: 3,
/// 26, 27, 30, 31, 34) less 0.1; MT_DASH (8) less 0.5; anything else nothing.
const STEALTH_CROUCH: f32 = 0.5;
const STEALTH_CROUCH_WALK: f32 = 0.25;
const STEALTH_IDLE: f32 = 0.1;
const STEALTH_RUN: f32 = -0.1;
const STEALTH_DASH: f32 = -0.5;
/// FUN_00054ec0's term for a character whose own world point (char+0x24c) has +0x24 bit 13, the point's
/// h_09aeb0fa (0.5, 0x3a4f74 at 0x54f68).
const STEALTH_POINT: f32 = 0.5;
/// The line FUN_00047730 asks as the alert state goes from 1 to 2 (e8d6caf7, through the gate FUN_00140a60 at
/// 0x477f1): only edward_kingman's chatter set has its block.
const LINE_ALERT_FIRED: u32 = 0xE8D6_CAF7;

/// The watcher's side of an identification (FUN_00054f90): its node position (the hips, its vtable +0x40)
/// and its perception score now (`Sensor::perception_now`, FUN_00054e00).
#[derive(Clone, Copy, Debug)]
struct Ident {
    at: Vec3,
    perception: f32,
}

/// FUN_00054f90 (from FUN_00043000 at 0x4315e, for a known character entry whose bit 2 is clear): whether the
/// watcher `id` identifies `s` (the seen character, its stealth score `Seen::stealth`, FUN_00054ec0) after
/// `sight` s of unbroken sight (the entry's +0xc as it stood before this step's clock, FUN_00054950 running after
/// the scan): under IDENTIFY_NEAR m apart at once, else when `stealth - IDENTIFY_RATE x sight <= perception`. So
/// beyond 15 m an enemy (perception 0.5 - 0.25) needs 2 x (2.6 - 0.25) = 4.7 s of unbroken sight of a standing
/// Tex (2.5 + 0.1). Its first test, "the contact has a brain", always holds here (every character of the game has
/// one). How, for the log; None when not.
fn identifies(id: Ident, s: &Seen, sight: f32) -> Option<String> {
    if id.at.distance_squared(s.hips) < IDENTIFY_NEAR * IDENTIFY_NEAR {
        return Some(format!("within {IDENTIFY_NEAR} m ({:.1} m)", id.at.distance(s.hips)));
    }
    (s.stealth - IDENTIFY_RATE * sight <= id.perception)
        .then(|| format!("its stealth {:.2} - 0.5 x {sight:.2} s of unbroken sight <= its perception {:.2}, {:.1} m off", s.stealth, id.perception, id.at.distance(s.hips)))
}

/// FUN_00054ec0's motion term for character `u` (see STEALTH_CROUCH and the rest): the demo's crouch (its
/// `Action`, still or on the move), else the motion its drive asks (an AI walking a goal: play_enemies.rs), else
/// its move by the stick and gait (`follow::class`: the controlled character, the squad's AI), standing in an
/// idle (`Action::None`) the idle's.
fn stealth_motion(u: &Player) -> f32 {
    let moving = follow::class(u) > 1 || u.enemy.drive.is_some();
    match u.action {
        Action::Crouching | Action::Crouched | Action::Rising => return if moving { STEALTH_CROUCH_WALK } else { STEALTH_CROUCH },
        Action::None => {}
        // (a jump, a dodge, a dive: none of FUN_00054ec0's motions)
        _ => return 0.0,
    }
    if let Some(d) = u.enemy.drive {
        return match d.mt {
            enemies::MT_DASH => STEALTH_DASH,
            3 | 26 | 27 | 30 | 31 | enemies::MT_RUN => STEALTH_RUN,
            _ => 0.0,
        };
    }
    match follow::class(u) {
        1 => STEALTH_IDLE,
        2 => 0.0,
        3 => STEALTH_RUN,
        _ => STEALTH_DASH,
    }
}

/// FUN_00054ec0 for character `u` (the stealth score an enemy brain identifies it by, `identifies`): its type's
/// h_09c1a3e9 (`Sensor::stealth`), its motion's term (`stealth_motion`), and STEALTH_POINT when its own world
/// point carries h_09aeb0fa (`Router::own_hides`). A standing Tex 2.6, crouched 3.0, running 2.4, dashing 2.0
/// (#389). play.rs `sight_list` takes it for each character every frame.
pub fn stealth(u: &Player) -> f32 {
    u.sensor.stealth + stealth_motion(u) + if u.router.own_hides { STEALTH_POINT } else { 0.0 }
}

/// What a frame's `Sensor::update` came to: the contacts forgotten (and why), the new ones (and how far), and
/// the ones identified this frame (and how, for the log).
struct Updated {
    forgot: Vec<(Who, &'static str)>,
    found: Vec<(Who, f32)>,
    identified: Vec<(Who, String)>,
}

impl Sensor {
    /// Its sight distance and field of view for a character of type `ty` from a placement whose
    /// `<ai>` is `ai` (None: from none), its contacts kept, its type's perception and stealth (#389), its
    /// hearing value (the placement's when its flag says so, as the sight distance; #387) and its type's
    /// footprint force. A spawn's `spawned` sets it, and play.rs `spawn_unit` again as the model loads
    /// (`enemies::State::ai` keeps the placement's).
    pub fn set(&mut self, ty: Option<&CharacterType>, ai: Option<&PlacementAi>) {
        self.vision = ai.filter(|a| a.vision_own).map(|a| a.vision).or(ty.map(|t| t.ai.vision_range)).unwrap_or(0.0);
        self.fov = ai.map(|a| a.field_of_view).or(ty.map(|t| t.ai.half_fov)).unwrap_or(0.0);
        self.perception = ty.map_or(0.0, |t| t.ai.perception);
        self.stealth = ty.map_or(0.0, |t| t.ai.stealth);
        self.hearing = ai.filter(|a| a.hearing_own).map(|a| a.hearing).or(ty.map(|t| t.ai.hearing_range)).unwrap_or(0.0);
        self.footprint = ty.map_or(0.0, |t| t.footprint_force);
        self.view_rate = ty.filter(|t| !t.player_type && t.turn_rate > 0.0).map_or(VIEW_RATE_SQUAD, |t| t.turn_rate.to_radians() * VIEW_RATE_OTHER);
    }

    /// Its alert state (brain+0x770: 0 none identified, 1, 2 fired within ALERT_FIRED s), the log's.
    pub fn alert_state(&self) -> u8 {
        self.alert
    }

    /// Whether its alert state isn't 0 (brain+0x770 set): FUN_00058670's fast pace settings (play_routes.rs
    /// `fast_pace`, #434), FUN_000481c0's 1.15 for any candidate (`scan`).
    pub fn alerted(&self) -> bool {
        self.alert != 0
    }

    /// The alert state set (brain+0x770): GOAL_HIDE's start sets 3 (0x2b7a6) and its end 0 (0x2b850), which FUN_00047730
    /// leaves alone in between (#453, play_hide.rs); and a test's staging (#434's pace tests, play_routes.rs).
    pub fn set_alert(&mut self, state: u8) {
        self.alert = state;
    }

    /// Whether contact `who` is identified (its entry's +0x80 bit 2).
    pub fn identified(&self, who: Who) -> bool {
        self.contact(who).is_some_and(|c| c.identified)
    }

    /// Whether the scan sees contact `who` this frame and has yet to identify him: his unbroken sight's clock runs (`Contact::sight`, the
    /// entry's +0xc), and unless he comes within IDENTIFY_NEAR it has to come up to his stealth (`identifies`, FUN_00054f90). A deathmatch bot
    /// at a point that sees its target waits for it (play_bot_hunt.rs, #951). False for one it doesn't know.
    pub fn identifying(&self, who: Who) -> bool {
        self.contact(who).is_some_and(|c| c.unseen == 0.0 && !c.identified)
    }

    /// QG_RESET_CAUTIOUS_IDLE_TIMER (h_17b8a295, FUN_0003a4a0 at 0x3a5d7-0x3a5fa) for the brain: the awareness
    /// record's timer started at CAUTIOUS_TIME, run by the entries that carry it as they are taken (the attack
    /// goal's EVT_ENEMY_SEEN draw, the calls, EVT_SHOT_AT, the damage events), and char+0x578 = 20, the cautious
    /// idle's countdown (`idle_cautious`, #620).
    pub fn cautious_start(&mut self) {
        self.cautious = CAUTIOUS_TIME;
        self.idle_cautious = idle_pick::CAUTIOUS_TIME;
    }

    /// FUN_00054e00 for the brain this sensor is (ESI its awareness record): its type's perception, PERCEPTION_BY_ALERT
    /// by its alert state, and PERCEPTION_CAUTIOUS while the awareness record's timer runs: 0.25 for an enemy at
    /// state 0, 0.5 while the timer runs, 0.75 at state 1, 1.0 at 2.
    fn perception_now(&self) -> f32 {
        self.perception + PERCEPTION_BY_ALERT[usize::from(self.alert.min(2))] + if self.cautious > 0.0 { PERCEPTION_CAUTIOUS } else { 0.0 }
    }

    /// FUN_00047730 (EDI = brain+0x770, from the AI update at 0x1b0f9 before the goal machine, and the off-update
    /// at 0x1a2fd), a step of `dt` s, `fired` the attack check having passed since the last (it zeroes brain+0x784
    /// later in the AI update, 0x25374, so the next call reads one step's time): +0x784 takes the step's time; then
    /// by the state: 0 goes to 1 when a contact is identified; 1 goes to 0 with no contact left, and to 2 when
    /// +0x784 is under ALERT_FIRED (tested after the first, as the code has it, so an empty map with a recent pass
    /// reads 2 for one step); 2 goes to 1 at ALERT_FIRED or more, then to 0 with no contact left. So the state follows
    /// the identified bit one step later (the bit is set by the scan, after this). The new state when it changed. Its
    /// char+0x578 = 20 in states 1-3 (the cautious idle's timer, `idle_cautious`, #620) is set before the state moves on,
    /// as the code has it.
    fn alert_step(&mut self, fired: bool, dt: f32) -> Option<u8> {
        if fired {
            self.fired = 0.0;
        }
        self.fired += dt;
        self.cautious = (self.cautious - dt).max(0.0);
        if self.alert != 0 {
            self.idle_cautious = idle_pick::CAUTIOUS_TIME;
        }
        let was = self.alert;
        // (the map's count, +8: its kind-5 entries, the turrets, count too; state 0's walk takes kind 1 only)
        let any = !self.contacts.is_empty() || self.turrets.has_contacts();
        match self.alert {
            0 => {
                if self.contacts.iter().any(|c| c.identified) {
                    self.alert = 1;
                }
            }
            1 => {
                if !any {
                    self.alert = 0;
                }
                if self.fired < ALERT_FIRED {
                    self.alert = 2;
                }
            }
            2 => {
                if self.fired >= ALERT_FIRED {
                    self.alert = 1;
                }
                if !any {
                    self.alert = 0;
                }
            }
            _ => {}
        }
        (self.alert != was).then_some(self.alert)
    }

    /// How far (m) it sees a fully visible character it doesn't know yet: its sight distance, or
    /// `range` (the held gun's) without one.
    pub fn reach(&self, range: f32) -> f32 {
        if self.vision > 0.0 { self.vision } else { range }
    }

    /// Whether it knows `who` (also the radar's test for a squadmate's knowledge, FUN_000ae470:
    /// play_hud.rs).
    pub fn knows(&self, who: Who) -> bool {
        self.contacts.iter().any(|c| c.who == who)
    }

    /// How many hostiles it knows: the chatter's stand-in for the brain's count of the enemies it
    /// fights (FUN_0001b460, play_chatter.rs `fighting`). A contact killed stays until the next
    /// scan drops it; the brain's dead branch (FUN_00044140 -> FUN_00043470) is read as doing the
    /// same, inferred.
    pub fn known(&self) -> usize {
        self.contacts.len()
    }

    /// The contact `who`, if it knows them.
    fn contact(&self, who: Who) -> Option<&Contact> {
        self.contacts.iter().find(|c| c.who == who)
    }

    /// How long contact `who` has been unseen (s, its entry's +0x18; 0 seen this frame), if it's
    /// one: the attack goals' and the stuck handling's look at their target's (play_goals.rs).
    pub fn unseen(&self, who: Who) -> Option<f32> {
        self.contact(who).map(|c| c.unseen)
    }

    /// Each contact (the brain's kind-1 entries, brain+0x358): who and how long unseen (s, 0 seen
    /// this frame). The cover goals walk them (play_cover.rs: the pick's FUN_00026060 for each, the
    /// flank test FUN_0002f960, FUN_0004a280's sum).
    pub fn each(&self) -> impl Iterator<Item = (Who, f32)> + '_ {
        self.contacts.iter().map(|c| (c.who, c.unseen))
    }

    /// Whether `m` (whose sensor this is) sees a contact whose hips are at `hips` and whose point
    /// for the sight ray is `head` (`Seen::hips`, `Seen::head`; the cover goals' `Contact`) by
    /// `scan`'s rule with `extra` degrees more field of view: within its sight distance x ENGAGED
    /// (a contact's), within its field of view + `extra` of the way it looks, both measured to the
    /// hips (the target's root node: FUN_0004d140's reach and the fov test 0x3d300 go to it), and
    /// the world's sight ray between the two heads clear (`line_of_sight`: the entry's ray bit 3,
    /// which the flank test reads when `extra`); the visibility taken as 1. ATTACK_COVER's flank
    /// test (FUN_0002f960: the character's vtable +0xec with 30 degrees more from its state 2,
    /// then the sensor's FUN_0004d140; play_cover.rs). It measured to a chest 1.1 m up, with an
    /// eye-to-chest ray, before #244's fix round brought it to the sensor's own points.
    pub fn sees_at(&self, m: &Player, hips: Vec3, head: Vec3, extra: f32) -> bool {
        let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
        let facing = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
        let look = m.ai_target.map(|t| t - eye).filter(|v| v.length_squared() > 1e-6).map_or(facing, |v| v.normalize());
        let d = eye.distance(hips);
        if d >= self.reach(ai_range(m)) * ENGAGED {
            return false;
        }
        let to = (hips - eye) / d.max(1e-3);
        if self.fov > 0.0 && look.dot(to).clamp(-1.0, 1.0).acos().to_degrees() > self.fov + extra {
            return false;
        }
        line_of_sight(ray_point(m), head)
    }

    /// Where contact `who` was last seen (its entry's +0x3c), if it is one: GOAL_ALERT's state-2 post (FUN_00023a80,
    /// play_alert.rs).
    pub fn last_seen(&self, who: Who) -> Option<Vec3> {
        self.contact(who).map(|c| c.last)
    }

    /// Whether any contact is seen this frame (its unseen time 0).
    pub fn seen_now(&self) -> bool {
        self.contacts.iter().any(|c| c.unseen == 0.0)
    }

    /// Whether a contact's sight ray and muzzle line have both been clear at least `t` s in a row (its
    /// entry's +0x24 and +0x34, `Contact::lit` and `open`): GOAL_PURSUE's end (FUN_0002c730 at
    /// 0x2c886-0x2c8c3 walks the kind-1 entries for one, play_goals.rs `fight`; #547). One a bot has to see
    /// first (`Contact::must_see`, #951) counts once it has: the walk goes on till the pick would take him.
    pub fn clear_for(&self, t: f32) -> bool {
        self.contacts.iter().any(|c| if c.must_see { c.sighted() } else { c.lit >= t && c.open >= t })
    }

    /// The contacts seen this frame (+0x80 bit 5 of their entries), in the map's order: the sense
    /// step's EVT_TGT_TOO_CLOSE post looks through them (play_fallback.rs `post`, FUN_000447b0 at
    /// 0x44b57).
    pub fn seen_now_who(&self) -> impl Iterator<Item = Who> + '_ {
        self.contacts.iter().filter(|c| c.unseen == 0.0).map(|c| c.who)
    }

    /// The contact a test map NPC set to fight goes after (#336, play_goals.rs `npc_fight`): of the
    /// ones seen in the last LOST_SIGHT s the nearest to `eye` by its last place, else the one seen
    /// last. The demo's stand-in for a brain's target pick (FUN_0004a780, `sense`), which it has
    /// none of.
    pub fn nearest(&self, eye: Vec3) -> Option<Who> {
        let near = self.contacts.iter().filter(|c| c.unseen < LOST_SIGHT).min_by(|a, b| a.last.distance(eye).total_cmp(&b.last.distance(eye)));
        near.or(self.contacts.iter().min_by(|a, b| a.unseen.total_cmp(&b.unseen))).map(|c| c.who)
    }

    /// `who` becomes a contact, seen last at `at` (FUN_00039880: a new sighting, or a shooter
    /// registered); false when it knew them already. (`pub(super)` for the tests of the modules that run the fight, #619.)
    pub(super) fn remember(&mut self, who: Who, at: Vec3) -> bool {
        if self.knows(who) {
            return false;
        }
        self.contacts.push(Contact::new(who, at));
        true
    }

    /// Whether its muzzle line to contact `who` is clear: the entry's bit 4, which the attack
    /// check's reason 4 reads (FUN_00024f80 at 0x250a1; `fire_gate`). False for one it doesn't
    /// know (the check's reason 2, no entry).
    pub fn line_clear(&self, who: Who) -> bool {
        self.contact(who).is_some_and(|c| c.line)
    }

    /// Whether the head-to-head sight ray to any contact was clear at this step's look (its entry's +0x80 bit 3, `ray_clear`'s,
    /// whatever way the character faces): Move To's run or dash (play_orders.rs `move_out`, #924). The game asks it of one enemy:
    /// MOVE_OUT's update FUN_00045fa0 of the brain's target (brain+0xa0, 0x45fbe-0x45fe2), ATTACK_MOVE_OUT's FUN_00045990 of the
    /// enemy its goal was drawn for (the goal record's +0x58, 0x459e1-0x459fb). The squad's AI keeps no brain target here, so any
    /// contact stands in. The game's pick takes an identified enemy with its ray and muzzle bits set over the one it kept
    /// (FUN_0004ab70, at 0x4a844), and that change draws ATTACK_MOVE_OUT again for the new one (0x4aadd-0x4ab2d), so the two
    /// differ where the game's enemy has no clear ray and every other clear ray is to one the pick can't take (muzzle line
    /// blocked, or not identified yet): Reloaded runs there, the game dashes.
    pub fn any_ray_clear(&self) -> bool {
        self.contacts.iter().any(|c| c.ray)
    }

    /// Whether both the sight ray and the muzzle line to contact `who` are clear: its entry's +0x80 bits 3 and 4, the two the
    /// target pick's choosers ask of every contact (0x49af0 at 0x49b82-0x49ba9, 0x49a70 at 0x49aa7-0x49ac6) and that its keep
    /// gives a target up without (FUN_0004a780). A deathmatch bot's are the world's pair table's bits, which don't depend on the
    /// way it faces (#928): a bot's close-in reads them (play_bot_close.rs, #914). False for one it doesn't know.
    pub fn lines_clear(&self, who: Who) -> bool {
        self.contact(who).is_some_and(|c| c.ray && c.line)
    }

    /// The hits on a deathmatch bot whose target is `had`, before its target pick (#951, `sense`): whoever hurt it since the pick last ran (`Contact::hit`) is one
    /// it has to see first as soon as a line to him is cut (`Contact::must_see`), and no longer one while both are clear, his hit left for the pick. Its target
    /// already, he is as he was, but as any other once both have been clear as long (`Contact::held`).
    fn judge_hits(&mut self, had: Option<Who>) {
        for c in &mut self.contacts {
            if had == Some(c.who) {
                c.must_see &= !c.held();
            } else if c.hit {
                c.hit = c.ray && c.line;
                c.must_see = !c.hit;
            }
        }
    }

    /// A deathmatch bot's target pick has run, from the target `was` to `now` (#951, `pick`): no hit waits for it any more. The one it has just taken is as any
    /// other target, unless the bot had none and he had hurt it (`Contact::hit`): then a line cut before both have been clear as long (`Contact::held`) has
    /// the pick let him go.
    fn settle_hits(&mut self, was: Option<Who>, now: Option<Who>) {
        for c in &mut self.contacts {
            let hit = std::mem::take(&mut c.hit);
            if was != now && now == Some(c.who) {
                c.must_see = hit && was.is_none() && !c.held();
            }
        }
    }

    /// Have a deathmatch bot with no target see contact `who` first or not (`Contact::must_see`, #951), for the tests of the modules that read it
    /// (play_pair_table.rs).
    #[cfg(test)]
    pub(super) fn set_must_see(&mut self, who: Who, on: bool) {
        if let Some(c) = self.contacts.iter_mut().find(|c| c.who == who) {
            c.must_see = on;
        }
    }

    /// The contacts it has to see first (`Contact::must_see`), or may yet have to, their hit waiting for the pick (`Contact::hit`): while the bot has no
    /// target the world's pair table casts its pair with each of them every frame (play_pair_table.rs, #951).
    pub fn must_see(&self) -> impl Iterator<Item = Who> + '_ {
        self.contacts.iter().filter(|c| c.must_see || c.hit).map(|c| c.who)
    }

    /// Whether the sight ray to contact `who` is clear, its entry's +0x80 bit 3 alone (`Contact::ray`): what the squad's weapon
    /// poll asks of its target (FUN_0001a910 at 0x1aa1f-0x1aa2b, play_gun_poll.rs, #931). False for one it doesn't know.
    pub fn ray_clear(&self, who: Who) -> bool {
        self.contact(who).is_some_and(|c| c.ray)
    }

    /// Contact `who`'s unseen time (s, 0 seen now) and whether he is identified, as a sense step would leave them, for the tests of the modules
    /// that read them (play_bot_hunt.rs, #951). Nothing for one it doesn't know.
    #[cfg(test)]
    pub(super) fn set_seen(&mut self, who: Who, unseen: f32, identified: bool) {
        if let Some(c) = self.contacts.iter_mut().find(|c| c.who == who) {
            (c.unseen, c.identified) = (unseen, identified);
        }
    }

    /// Contact `who`'s sight ray and muzzle line bits (`ray`, `line`) as a sense step would leave them, for the tests of the
    /// modules that read them (play_bot_close.rs, #914; play_gun_poll.rs, #931). Nothing for one it doesn't know.
    #[cfg(test)]
    pub(super) fn set_lines(&mut self, who: Who, ray: bool, line: bool) {
        if let Some(c) = self.contacts.iter_mut().find(|c| c.who == who) {
            (c.ray, c.line) = (ray, line);
        }
    }

    /// How long (s) the muzzle line to contact `who` has been blocked in a row (the entry's +0x38),
    /// if it is one: the attack goals' EVT_SHOT_BLOCKAGE clock (play_goals.rs `fight`).
    pub fn blocked(&self, who: Who) -> Option<f32> {
        self.contact(who).map(|c| c.blocked)
    }

    /// Whether the muzzle line to `who` has been blocked past FUN_0002e330's T (`sight_time`: 3.75
    /// s, 1.5 s when the *target's* brain is in a dodge, stun, knock-down or cover goal, `quick`:
    /// FUN_0002e2e0 reads the contact's brain, 0x2e35d-0x2e365; `quick` is the target's). So the
    /// target is given up as a lost one is (`sense`, `glance`).
    fn shot_blocked(&self, who: Who, quick: bool) -> bool {
        self.blocked(who).is_some_and(|b| b > sight_time(quick))
    }

    /// A squadmate's broadcast of `who`, last at `at` (EVT_ENEMY_BROADCAST, `broadcast`): a
    /// contact if it wasn't one (the wingman personality's quick goal h_f765fc45, "ADD OBJ TO
    /// CONTACTS"), its last place and unseen time renewed if it was (the demo's stand-in for the
    /// GOAL_WINGMAN_PURSUE the event draws, which heads for it: #26). True when it's new.
    fn told(&mut self, who: Who, at: Vec3) -> bool {
        match self.contacts.iter_mut().find(|c| c.who == who) {
            Some(c) => {
                (c.last, c.unseen) = (at, 0.0);
                false
            }
            None => self.remember(who, at),
        }
    }

    /// `who`, at `at` now, hurt the character, a deathmatch bot (#951, Reloaded's own: `sense`): a contact it has identified, his last place
    /// and unseen time renewed as a squadmate's broadcast renews them (`told`). Its bit 2 is set whether he is in sight or not, where
    /// FUN_00054f90 wants him within IDENTIFY_NEAR or seen long enough (`identifies`), and bit 0 with it as a shooter's is (`sense`); the ray's
    /// and the muzzle line's bits, which the target pick asks for too, stay what the pair's test makes them, and the hit is on his contact till that pick has
    /// run (`Contact::hit`). True when that identified him.
    fn hit_by(&mut self, who: Who, at: Vec3) -> bool {
        self.told(who, at);
        let Some(c) = self.contacts.iter_mut().find(|c| c.who == who) else { return false };
        (c.marked, c.hit) = (true, true);
        !std::mem::replace(&mut c.identified, true)
    }

    /// Forget every contact: the controlled character's (a player sees for it; it starts afresh
    /// when control passes on), its alert state with them (#389).
    pub fn clear(&mut self) {
        self.contacts.clear();
        self.shot_by = None;
        (self.alert, self.fired, self.cautious) = (0, 0.0, 0.0);
        self.turrets = Default::default();
    }

    /// Where it turns to with nothing to fire at (`glance`, `think`'s follower): the last place
    /// of the nearest contact seen within the last LOST_SIGHT s from `eye` (the demo's turn
    /// toward a known contact, no function of the game's cited for it: FUN_0002f960, once named
    /// here, is ATTACK_COVER's flank test; while the target lives: EVT_TGT_LOST_SIGHT gives it
    /// up after LOST_SIGHT, FUN_0002e330). One shot from behind, or gone behind cover a moment,
    /// is faced so.
    pub fn toward(&self, eye: Vec3) -> Option<Vec3> {
        self.contacts.iter().filter(|c| c.unseen < LOST_SIGHT).map(|c| c.last).min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)))
    }

    /// FUN_000481c0's sight factor for `who`: ENGAGED when it is a contact already, or when the alert state is
    /// set (brain+0x770, read first at 0x481ca: an alerted brain sees every candidate 15% farther; #389), else 1.
    /// (Its brain+0x1d8 branch isn't modelled: over 1.01 while GOAL_INVESTIGATE_CLOSE runs, whose start writes 1.1
    /// there, 0x32b35, and its end 1.0, 0x32b7c; 1.0 from the constructor, 0x166aa, and a saved record's at 0x4911c.) A deathmatch bot's hunt
    /// asks it of its target too (play_bot_hunt.rs `Build::of`, #951).
    pub(super) fn engaged(&self, who: Who) -> f32 {
        if self.alert != 0 || self.knows(who) { ENGAGED } else { 1.0 }
    }

    /// The hostiles `m` (unit `me` of `sight`, whose sensor this is) sees now: those the team table
    /// (0x3ffd80, `damage::hostile`) makes hostile to its team. FUN_00044140 asks the candidate's
    /// own sensor (+0xc0) with `m`'s team (its +0x9c), so the row is the candidate's and the
    /// column `m`'s: `hostile(theirs, mine)`. The table is symmetric, so it reads the same
    /// either way round (#175; a neutral is none of them). Their places in
    /// `sight` and distances: FUN_00043000's "in reach, not refused, ray clear". In reach is
    /// FUN_0004d140's: under its sight distance x FUN_000481c0's factor (ENGAGED for a contact,
    /// else 1; its x3 with the gun's weapon-data +0x16c is left out: the field isn't identified) x
    /// the target's visibility. Then the fov test. The game's (0x3d300) looks from the head node's
    /// place (char+0x3e8, the "Bip01 Head" node: its +0x38..+0x40) along its matrix's Z column
    /// (+0x1c, +0x28, +0x34) at the target's root node (vtable +0x40); the character's position and
    /// facing (vtable +0xc, +0x2c) serve only one without a head node, and a first branch through
    /// brain+0x8fc and +0x900 would take both over (the brain's set-up fills those from a hardpoint
    /// search, FUN_00017b60 at 0x17c2e: not the cover record they were first read as, and not
    /// traced further). The demo looks from its eye along its aim while it fires, else its facing,
    /// at the target's hips (the root node the game looks at), and measures the reach (the game's
    /// FUN_0004d140: the position record to the target's) eye to hips too (`AI_EYE`): only the
    /// ray's ends are the game's.
    /// Then the world's ray between the two characters' points (`line_of_sight`: `ray_point` each
    /// end, #244). The gun's range plays no part. A rider in a passenger's seat of the player's
    /// hummer has no field of view (play_vehicle_riders.rs `rides`, #679): it sees all round, its
    /// upper body turning to what it fires at (play_vehicle_gunners.rs). **The demo's own**: the
    /// game has no vehicle the squad rides.
    pub fn scan(&self, m: &Player, me: usize, sight: &[Seen]) -> Vec<(usize, f32)> {
        self.scan_by(m, me, sight, None)
    }

    /// `scan`, the ray read from the world's pair table `pairs` where it is given (a deathmatch bot's sense step,
    /// #928: FUN_00043000 casts nothing, it reads the pair's ray bit as the table's last test of the pair left it,
    /// FUN_000572a0 at 0x430a0; play_pair_table.rs), else cast now (`line_of_sight`). The reach and the field of
    /// view are measured now either way (FUN_00043000's FUN_0004d140 at 0x43066, each sense step).
    pub(super) fn scan_by(&self, m: &Player, me: usize, sight: &[Seen], pairs: Option<&pair_table::PairTable>) -> Vec<(usize, f32)> {
        let l = self.look(m);
        let from = ray_point(m);
        let mut seen = vec![];
        for (i, s) in sight.iter().enumerate() {
            if i == me || !s.target || !damage::hostile(s.team, m.team) {
                continue;
            }
            let (d, Some(true)) = self.reach_fov(&l, s) else { continue };
            if pairs.map_or_else(|| line_of_sight(from, s.head), |p| p.ray(m.who(), s.who)) {
                seen.push((i, d));
            }
        }
        seen
    }

    /// Where `m` (whose sensor this is) looks from and along, and how far it sees, for FUN_0004d140's tests
    /// (`reach_fov`): its eye (`AI_EYE` over its feet), its aim while it fires, else its facing, its sight
    /// distance (`reach`, the held gun's range without one), and whether it sees all round (a rider of the
    /// player's hummer, `scan`'s notes).
    pub(super) fn look(&self, m: &Player) -> Look {
        let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
        let facing = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
        let look = m.ai_target.map(|t| t - eye).filter(|v| v.length_squared() > 1e-6).map_or(facing, |v| v.normalize());
        Look { eye, look, reach: self.reach(ai_range(m)), all_round: super::vehicle_riders::rides(m) }
    }

    /// FUN_0004d140 for the candidate `s` seen from `l` (`look`): the distance from the eye to its hips, None
    /// out of reach (at or past the sight distance x `engaged` x its visibility: the function answers "not
    /// refused" then, 1), else whether it is in the field of view (the fov test 0x3d300). `scan`'s first two
    /// tests, and the pair table's (FUN_00057610, play_pair_table.rs).
    pub(super) fn reach_fov(&self, l: &Look, s: &Seen) -> (f32, Option<bool>) {
        let d = l.eye.distance(s.hips);
        if d >= l.reach * self.engaged(s.who) * s.visibility {
            return (d, None);
        }
        let to = (s.hips - l.eye) / d.max(1e-3);
        (d, Some(!(self.fov > 0.0 && !l.all_round && l.look.dot(to).clamp(-1.0, 1.0).acos().to_degrees() > self.fov)))
    }

    /// The look at every hostile `m` knows or sees this frame (`seen`, from `scan`): whether it is
    /// in reach (FUN_0004d140's distance test, the same as `scan`'s first), the head-to-head sight
    /// ray to one in reach (FUN_00043000 asks the pair table's ray bit of a candidate in reach
    /// whichever way the character faces, 0x4304c-0x43070: `scan`'s own ray for one seen, cast
    /// here for a contact in reach outside the field of view; #547), and, with that ray clear, the
    /// corridor from `m`'s muzzle tested afresh (`muzzle_line`, FUN_00057360): the pair table
    /// renews its muzzle bits only on a clear ray (FUN_00057730), so one in reach with the ray
    /// blocked, or out of reach, keeps the bit it had (`Contact::tick_line`). `both` tests the hips
    /// corridor even when the head's is clear, for the log. (Before #547 the ray and the corridor
    /// were asked only of one seen, in the field of view: the target pick reads both bits of every
    /// contact.)
    fn lines(&self, m: &Player, me: usize, sight: &[Seen], seen: &[(usize, f32)], both: bool) -> Vec<Line> {
        self.lines_by(m, me, sight, seen, both, None)
    }

    /// `lines`, the ray and the muzzle line read from the world's pair table `pairs` where it is given (a
    /// deathmatch bot's sense step, #928: FUN_00043000 casts nothing, it reads the pair's bits as the table's last
    /// test of the pair left them, FUN_000572a0 at 0x430a0; play_pair_table.rs): the ray is the pair's ray bit for
    /// one in reach and the muzzle line `m`'s own direction's bit (`Line::fresh` every frame: not clear,
    /// `Why::Untested`, while no test has set it), BF_TEST_MUZZLE_CUT's cut over it. Without `pairs` both are cast
    /// and tested now, as `lines` says. The reach is measured now either way.
    fn lines_by(&self, m: &Player, me: usize, sight: &[Seen], seen: &[(usize, f32)], both: bool, pairs: Option<&pair_table::PairTable>) -> Vec<Line> {
        let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
        let reach = self.reach(ai_range(m));
        let gun = Gun::of(m);
        let from = ray_point(m);
        let mut out = vec![];
        for (i, s) in sight.iter().enumerate() {
            let sees = seen.iter().any(|&(j, _)| j == i);
            if i == me || !(sees || self.knows(s.who)) {
                continue;
            }
            let near = eye.distance(s.hips) < reach * self.engaged(s.who) * s.visibility;
            let (ray, fresh) = match pairs {
                Some(p) => {
                    let (bit, kept) = p.bits(m.who(), s.who);
                    let kept = if self.cut { Muzzle { clear: false, why: Why::Cut } } else { kept.unwrap_or(Muzzle { clear: false, why: Why::Untested }) };
                    (near && bit, Some(kept))
                }
                None => {
                    let ray = sees || (near && line_of_sight(from, s.head));
                    let tested = || if self.cut { Muzzle { clear: false, why: Why::Cut } } else { muzzle_line(&gun, me, i, sight, both) };
                    (ray, ray.then(tested))
                }
            };
            out.push(Line { who: s.who, reach: near, ray, fresh });
        }
        out
    }

    /// The corridors `lines` tested whose result differs from the one last logged for the contact,
    /// recorded as logged: the log's news (BF_BRAIN_LOG, BF_SIGHT_LOG).
    fn muzzle_news(&mut self, lines: &[Line]) -> Vec<(Who, Muzzle)> {
        let mut news = vec![];
        for l in lines {
            if let (Some(mz), Some(c)) = (l.fresh, self.contacts.iter_mut().find(|c| c.who == l.who)) {
                if c.logged != Some(mz) {
                    c.logged = Some(mz);
                    news.push((l.who, mz));
                }
            }
        }
        news
    }

    /// The contacts' clocks for this frame's sightings `seen` (FUN_00054950): one seen has its
    /// unseen time and last place renewed and its unbroken-sight clock counted up `dt`, the rest count
    /// their unseen time up `dt` and their sight clock goes to 0, and the new sightings become
    /// contacts (the scan's FUN_00039880). With `ident` (a brain, or a test map NPC set to fight: the
    /// watcher's place and perception) each contact not yet identified is tested first, on the sight
    /// clock as it stood before this frame (`identifies`: the scan's FUN_00043000 runs before the map
    /// update's FUN_00054950), and a new one at once with its clock at 0 (the game's tests it the step
    /// after it is made: the demo's one frame sooner, so a first sight within 15 m is identified in the
    /// frame the attack goal would be drawn). Each one seen is marked (bit 0, #547: the target pick
    /// passes over one never seen), and each one's ray and muzzle line go the same way from `lines`
    /// (`Contact::tick_line`: bits 3 and 4 and their clocks). Then, as the scan's tail does after
    /// them, the forgotten ones are dropped and returned with why: unseen `forget` s ("unseen"),
    /// dead or out of the world or no longer hostile to `team` by the team table ("gone": the
    /// scan's dead list, EVT_TGT_KILLED), or stealthed to STEALTH_FORGET or under ("stealthed",
    /// FUN_00044140 at 0x443f1, every step: so a stealthed Hawk never keeps the 1.15). One knocked
    /// down stays (unseen meanwhile). The new contacts that stay are returned with their
    /// distances, and the ones identified this frame with how.
    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, seen: &[(usize, f32)], lines: &[Line], sight: &[Seen], team: u8, dt: f32, forget: f32, ident: Option<Ident>) -> Updated {
        let mut identified = vec![];
        for c in self.contacts.iter_mut() {
            if let (Some(id), false) = (ident, c.identified) {
                if let Some(how) = sight.iter().find(|s| s.who == c.who).and_then(|s| identifies(id, s, c.sight)) {
                    c.identified = true;
                    identified.push((c.who, how));
                }
            }
            match seen.iter().find(|(i, _)| sight[*i].who == c.who) {
                Some(&(i, _)) => (c.unseen, c.last, c.sight, c.marked) = (0.0, sight[i].hips, c.sight + dt, true),
                None => (c.unseen, c.sight) = (c.unseen + dt, 0.0),
            }
            c.tick_line(lines.iter().find(|l| l.who == c.who), dt);
        }
        let mut found = vec![];
        for &(i, d) in seen {
            if self.remember(sight[i].who, sight[i].hips) {
                // (the new entry's first look at its line: the clock starts at 0; seen, so marked, bit 0)
                if let Some(c) = self.contacts.last_mut() {
                    c.marked = true;
                    c.tick_line(lines.iter().find(|l| l.who == c.who), 0.0);
                    if let Some(how) = ident.and_then(|id| identifies(id, &sight[i], 0.0)) {
                        c.identified = true;
                        identified.push((c.who, how));
                    }
                }
                found.push((sight[i].who, d));
            }
        }
        let mut forgot = vec![];
        self.contacts.retain(|c| {
            let s = sight.iter().find(|s| s.who == c.who);
            let why = if c.unseen >= forget {
                "unseen"
            } else if !s.is_some_and(|s| s.alive && damage::hostile(s.team, team)) {
                "gone"
            } else if s.is_some_and(|s| s.visibility <= STEALTH_FORGET) {
                "stealthed"
            } else {
                return true;
            };
            // (one found this step and forgotten at once isn't news)
            match found.iter().position(|f: &(Who, f32)| f.0 == c.who) {
                Some(k) => _ = found.remove(k),
                None => forgot.push((c.who, why)),
            }
            identified.retain(|x: &(Who, String)| x.0 != c.who);
            false
        });
        Updated { forgot, found, identified }
    }
}

/// Two sight points this close (m) are in sight with no ray cast: FUN_0004cfd0 returns clear for a
/// distance of 0.01 (0x3a4f98) or under before it builds the ray.
const SIGHT_COINCIDENT: f32 = 0.01;

/// A character's point for the world's sight ray (FUN_0004cea0, the only caller of which is
/// FUN_0004cfd0): for a character (object type 3), where its "Bip01 Head" node is (char+0x3e8,
/// found by name at 0x12f95d; the node's +0x38..+0x40 are read, the same three floats the aim
/// capsule 0x121d00 reads as the head's place) in the pose it has now, so a crouch or a lean
/// lowers it: the node's origin, about 2 m over Tex's feet standing (1.985 m at his idle clip's
/// first frame, where the camera pivots on the same bone, `camera::head_height`; 2.01 m in the
/// pose of the first patrol's sighting; a Red Hand's 1.76-1.83 m), not an eye and not the chest. A
/// character with no head node
/// gives its root node's place instead (the vtable +0x40 transform's +0x24..+0x2c: the hips,
/// `missile::root_point`). The ends of the ray are two such points: the demo's eye (1.6 m) and
/// chest (1.1 m) were its own, and sat 0.4-0.9 m lower on a standing character (#244).
pub(super) fn ray_point(u: &Player) -> Vec3 {
    reticle::head_point(u).unwrap_or_else(|| missile::root_point(u))
}

/// Whether the world's sight ray from `a` to `b`, two characters' points (`ray_point`), is clear:
/// FUN_0004cfd0, from the pair table (FUN_00057730 through FUN_00057a30). The ray runs from `a`
/// along `b - a` over the whole distance (FUN_000df6f0 -> FUN_000df0a0); the two characters are on
/// its exclusion list. Its filter is the standard line-of-sight one (vtable 0x39cc18, built by
/// FUN_00057730): the physics kinds 0x58 | 0x150 = 0x158 left out, i.e. PID_PROJECTILE, BLOCKER,
/// HINTER and FLY_BLOCKER (FUN_000df0a0 tests the blockers' list only for a kind whose bit is
/// clear), and the object types 0x415a1018 (characters, effects, items, grenades, liquids ...). So
/// it meets the terrain and the placed objects' collision alone, as the Roller's sight line does
/// (FUN_00148100, mask 0x58): **the level's blockers and hinters never stop the AI's sight**
/// (#340). That is `roller::clear`, bar the fly-blockers, which the demo's arena has none of. Two
/// points within SIGHT_COINCIDENT of each other are in sight. (The game's ray is 0.9 of that
/// length when either object is of class 0x18, which the code map reads as the live grenades and
/// mines, FUN_00043f00's scan and 0x147430's and 0x22de10's cases, so not a character; the #197
/// answer's "turrets or vehicles" was a guess.) The ray to the driver of the player's hummer passes
/// the hummer (`world_clear`, #558).
pub(super) fn line_of_sight(a: Vec3, b: Vec3) -> bool {
    a.distance(b) <= SIGHT_COINCIDENT || world_clear(a, b)
}

/// The world's part of the sight ray and of the muzzle corridor from `a` to `b` (`roller::clear`), with
/// the collision of the hummer the player drives and of its cargo left out when the ray is one to its
/// driver, an end at his seat's head or hips (play_vehicle_ai.rs `passes`, `SEAT_END`, `clear_past`):
/// the game's ray has the objects of both its ends on its exclusion list (FUN_0004cfd0 puts the pair
/// there, FUN_000df0a0 skips them), and the driver's end, seen in his seat (#558, play.rs
/// `sight_list`), is his hummer. Any other ray meets the hummer, one with an end inside its hull's box
/// too. The demo's own: the game has no vehicle.
fn world_clear(a: Vec3, b: Vec3) -> bool {
    match super::vehicle_ai::passes(a, b) {
        Some(own) => super::vehicle_ai::clear_past(a, b, &own),
        None => roller::clear(a, b),
    }
}

/// What the frame's look at one hostile came to for the muzzle line (`Sensor::lines`, `lines_by`).
#[derive(Clone, Copy, Debug)]
struct Line {
    who: Who,
    /// in reach: FUN_0004d140's distance test. Out of it the contact's bit 4 is clear (FUN_00043000
    /// asks the pair table only when that test, the record's [2], holds; the todo/244 answers read
    /// the record's [4] and [5] as 0 otherwise: [5] is not written there, so this is read, not seen)
    reach: bool,
    /// the head-to-head sight ray clear (the record's [4], the entry's bit 3): only in reach
    ray: bool,
    /// the corridor tested this frame: only for a hostile whose head-to-head ray is clear; for a deathmatch bot
    /// (#928) its pair entry's own direction bit, every frame, as the world's pair table last set it
    fresh: Option<Muzzle>,
}

/// Where a character's sensor looks from and along, and how far it sees (`Sensor::look`): FUN_0004d140's terms
/// as `Sensor::scan` measures them (`Sensor::reach_fov`), and the pair table's test (play_pair_table.rs).
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    /// its eye (`AI_EYE` over its feet), where the reach and the field of view are measured from
    eye: Vec3,
    /// the way it looks: its aim while it fires, else its facing (a unit vector)
    look: Vec3,
    /// its sight distance (`Sensor::reach`)
    reach: f32,
    /// it sees all round (a rider in a passenger's seat of the player's hummer, play_vehicle_riders.rs `rides`)
    all_round: bool,
}

/// The shooter's side of FUN_00057360, what it reads of the character that holds the gun
/// (`Gun::of`, taken once a frame). The pair table's muzzle bit toward a turret reads it too (#540,
/// play_turret_ai.rs `muzzle_to`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Gun {
    /// a gun in the hand (FUN_0014d2e0 on char+0x2e8, 0x573c1)
    pub held: bool,
    /// its muzzle 0's world position (FUN_00232180, 0x573d4); None before the character's first
    /// pose
    pub muzzle: Option<Vec3>,
    /// the raise is under way: the ready timer char+0x7dc is over 4.0 (0x57395)
    pub raising: bool,
}

impl Gun {
    /// What `u` holds: the weapon in its hand (`HeldWeapon::in_hand`, the mount the shots leave
    /// from), its muzzle (`reticle::gun_muzzle`) and the ready timer (`FireState::raising`).
    pub(super) fn of(u: &Player) -> Gun {
        let held = u.loaded.as_ref().and_then(|l| l.weapons.get(u.weapon)).is_some_and(|w| w.in_hand.is_some());
        Gun { held, muzzle: reticle::gun_muzzle(u), raising: u.fire_state.raising() }
    }
}

/// What FUN_00057360 answered for a shooter and a target (the pair table's muzzle bit, FUN_00057570's
/// bit 1 or 2) and how it came to: the attack check's reason 4 (FUN_00024f80 at 0x250a1) refuses
/// while the bit is clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Muzzle {
    /// the bit
    pub clear: bool,
    /// how it came to
    why: Why,
}

/// How a `Muzzle` came to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// the shooter's gun is still being raised: clear without a test (0x57395)
    Raising,
    /// a gun in the hand but no pose to take its muzzle from yet: taken as clear (the demo's;
    /// the character's first frame)
    NoPose,
    /// no gun in the hand: blocked (0x573c1)
    NoGun,
    /// the corridors: from the muzzle to the target's head node (0x5741f), and to its hips
    /// (0x574d8; tested when the head's is blocked, or for the log). Clear when either is
    Corridors { head: bool, hips: Option<bool> },
    /// BF_TEST_MUZZLE_CUT's staging: blocked, not tested (`test_hooks`, #547)
    Cut,
    /// a deathmatch bot's pair entry whose direction bit no test has set yet: 0, a blocked line, as FUN_00056d50
    /// makes a new entry, until a test with its ray clear sets it (FUN_00057570; #928, play_pair_table.rs)
    Untested,
}

impl Muzzle {
    /// A muzzle bit `clear` as if the corridors said so, for the tests of the modules that keep one (play_pair_table.rs).
    #[cfg(test)]
    pub(super) fn stub(clear: bool) -> Muzzle {
        Muzzle { clear, why: Why::Corridors { head: clear, hips: None } }
    }

    /// A line for the log: the corridors, and what the attack check does of them.
    fn describe(&self) -> String {
        let word = |b: bool| if b { "clear" } else { "blocked" };
        let reading = match self.why {
            Why::Raising => "the gun is still rising: taken as clear".to_string(),
            Why::NoPose => "the gun has no pose yet: taken as clear".to_string(),
            Why::NoGun => "no gun in hand: blocked".to_string(),
            Why::Cut => "cut by BF_TEST_MUZZLE_CUT".to_string(),
            Why::Untested => "its pair entry not tested yet (the world's pair table): blocked".to_string(),
            Why::Corridors { head, hips } => {
                format!("head {}, hips {}", word(head), hips.map_or("not tested", word))
            }
        };
        format!("{reading}{}", if self.clear { "" } else { ": the attack check refuses it, reason 4" })
    }
}

/// FUN_00057360 for the shooter holding `gun` (unit `shooter` of `sight`) and the target `target`
/// in `sight`: whether the corridor from its gun's muzzle to the target is clear, the pair table's
/// muzzle bit. In its order: the shooter's gun still being raised (ready timer over 4.0) is clear
/// without a test (0x57395-0x573b8); no gun in hand is blocked (0x573c1); else the corridor from
/// muzzle 0 to the target's head node, and when that is blocked to its hips (0x5741f, 0x574d8;
/// `both` tests the hips always, for the log). The dead (char+0x70 bit 0, 0x57378) aren't asked:
/// a contact that isn't a target is never seen. The deathmatch bots' pair table asks it each way at a
/// test whose ray is clear (FUN_00057570, #928, play_pair_table.rs).
pub(super) fn muzzle_line(gun: &Gun, shooter: usize, target: usize, sight: &[Seen], both: bool) -> Muzzle {
    let done = |clear: bool, why: Why| Muzzle { clear, why };
    if gun.raising {
        return done(true, Why::Raising);
    }
    if !gun.held {
        return done(false, Why::NoGun);
    }
    let Some(from) = gun.muzzle else { return done(true, Why::NoPose) };
    let t = &sight[target];
    let head = corridor(from, t.head, shooter, target, sight);
    // (a character with no head node ends the corridor at its hips alone, 0x574d8: its two points
    // are the same, `brain::ray_point`)
    let hips = if t.head == t.hips { Some(head) } else { (!head || both).then(|| corridor(from, t.hips, shooter, target, sight)) };
    done(head || hips == Some(true), Why::Corridors { head, hips })
}

/// The query FUN_0004cd10 casts for the muzzle corridor, from `from` to `to` (FUN_00056d20's
/// filter: flags 0x58, object-type mask 0x415a1010): clear when it meets neither the terrain nor
/// the placed objects' collision (`roller::clear`: the sight ray's world part, the blockers and
/// hinters left out, as the flags have it) nor a third character, any body in `sight` but the
/// shooter and the target (the mask has the character bit clear, unlike the head-to-head ray's
/// 0x415a1018), whoever controls it: its hit parts as they are posed (`Seen::parts`, the
/// character's own ray test 0x1148f0, #923), and the cylinder Reloaded's shots hit
/// (`ray_cylinder`), which would stop a round on its way past the parts. The game's rounds strike
/// the parts themselves, so it needs no cylinder. The cylinder alone let lines pass over it that
/// go through a head: it ends 1.9 m over the feet, and Tex's head reaches 2.23, so a member
/// behind him with a target up a slope shot him in the neck (#923). Projectiles aren't
/// met either (kind 0x40 is in the flags), as the demo has no solid ones. A corridor to the
/// driver of the player's hummer passes the hummer, as the sight ray does (`world_clear`, #558).
/// The hummer's cab passenger asks it from where its gun would be once leant out of its window
/// (#679, play_vehicle_gunners.rs `out_line`): anyone else in the way keeps it sat.
pub(super) fn corridor(from: Vec3, to: Vec3, shooter: usize, target: usize, sight: &[Seen]) -> bool {
    let line = to - from;
    let len = line.length();
    if len < SIGHT_COINCIDENT {
        return true;
    }
    if !world_clear(from, to) {
        return false;
    }
    let dir = line / len;
    !sight.iter().enumerate().any(|(k, s)| k != shooter && k != target && s.solid && (ray_cylinder(from, dir, s.feet, len).is_some() || s.parts.met(from, dir, len)))
}

/// Whether the squad's AI or a test map NPC `m` (`glance`) passes contact `who` over for its blocked
/// shot, the stand-in for FUN_0004a780 acting on FUN_0002e330's EVT_SHOT_BLOCKAGE (a brain has the
/// game's pick, `pick`, since #547): its attack goal is one the function runs in
/// (`goals::shot_blockage_goal`: not ATTACK_COVER's, and not the squad's AI, whose goals aren't
/// attack goals) and the muzzle line to `who` has been blocked past T, which the target's goal
/// sets (`Seen::quick`, `sight_time`).
fn shot_blocked_for(m: &Player, who: Who, sight: &[Seen]) -> bool {
    m.goals.attack.is_some_and(goals::shot_blockage_goal) && m.sensor.shot_blocked(who, sight.iter().find(|s| s.who == who).is_some_and(|s| s.quick))
}

/// The attack check's reason 4 (FUN_00024f80 at 0x250a1) for the AI `m`, which `seen` (the target
/// `sense` or `glance` gave, its place in `sight` and distance) and `target` (the hips it would
/// fire at, after the skill's hold) came to: with the muzzle line to the target blocked
/// (`Sensor::line_clear`) it fires at nothing and turns to the target instead, with the gun up
/// (`hold_up`: the check raises it, FUN_00123ea0 at 0x2509c, before it reads the bit). Returns
/// the `(target, toward)` the AI's step takes; the squad broadcast and the logs keep the unfiltered
/// `seen`, as the target pick (FUN_0004a860) knows nothing of the bit. `raise`: whether the gun goes
/// up for the blocked line; false while a scripted goal whose update runs no attack check is on top
/// (play_ai_triggers.rs `Stack::checks_no_attack`, #655), which still has the target filtered, so a
/// goal that takes over when that record pops in the same step never fires down a blocked line.
/// Where the refused gun points meanwhile: `gun_stays`.
pub fn fire_gate(m: &mut Player, seen: Option<(usize, f32)>, target: Option<Vec3>, toward: Option<Vec3>, sight: &[Seen],
                 raise: bool) -> (Option<Vec3>, Option<Vec3>) {
    let _part = frame_parts::Part::Goals.time();
    let (Some((i, _)), Some(at)) = (seen, target) else { return (target, toward) };
    if m.sensor.line_clear(sight[i].who) {
        return (target, toward);
    }
    if raise {
        super::hold_up(m);
    }
    (None, Some(at))
}

/// Where the gun of the AI `m` stays after its goal's step (`Player::ai_held`, #923), `refused` being the target a blocked muzzle line
/// took from a gun that was on one the frame before (`fire_gate`): on that target, while the goal keeps the gun up, fires at nothing
/// else and looks within the attack check's angle of it. The refusal gives the character no new aim point (FUN_00024f80 at
/// 0x250a1-0x250c2), so the game's gun stays on the last one for 0.2 s (char+0x594, FUN_0011afa0 at 0x11b0ff) and then sinks to the
/// way the character looks, 8.6 degrees down for an AI that moves (-0.15 rad, 0x1b43f); ATTACK_COVER's update puts it back on the target
/// before each check (0x30210). It never rises, so a line that somebody's shoulders block stays blocked until one of them moves.
/// **Reloaded's own** is keeping it on the target past the 0.2 s outside a cover goal too: the spine here takes an aim in one frame,
/// where the game's arm turns 0.31 of what is left in each (FUN_00266bf0), so a gun that sank would be back up in the frame it fires,
/// its line tested from one place and its round gone from another. That was the fault until #923: a refused gun went to the ray
/// through a camera's crosshair, 5 degrees over the target, read a clear line from up there the next frame, and fired from the aimed
/// pose into whoever stood there, each time it was ready.
pub fn gun_stays(m: &Player, refused: Option<Vec3>) -> Option<Vec3> {
    let look = Vec3::new(-m.cam_yaw.sin(), 0.0, -m.cam_yaw.cos());
    refused.filter(|&at| m.aim && m.ai_target.is_none() && vary::within(look, m.position, at, vary::FIRE_ANGLE))
}

/// Whether `u`'s brain knows an enemy (brain+0x3c4 bit 7 clear; false without a brain):
/// play_enemies.rs's damage path posts EVT_DAMAGE_LIGHT / HEAVY then, else
/// EVT_DAMAGED_NO_ENEMIES; `attacked` reads it for the rest of the handler (a near miss taken as
/// EVT_SHOT_AT, the walk home after a fight begun with none known). The contact walk (FUN_000447b0)
/// clears the bit for a kind-1 entry, and for a kind-5 one, a turret, with its ray bit (+0x80 bit 3,
/// #540: `TurretSense::enemy_known`).
pub fn knows_enemy(u: &Player) -> bool {
    u.brain.is_some() && (!u.sensor.contacts.is_empty() || u.sensor.turrets.enemy_known())
}

/// The squad member a hostile brain has as its target is told so (#318): the target pick
/// (FUN_0004a860, 0x4aadd-0x4aafa) posts EVT_ENEMY_SEEN with the target to its own brain whenever
/// none is queued, and the message handler's case for it (0x3e45a-0x3e49b) posts
/// EVT_SQUAD_IMA_TARGET (43) to that target's brain when it's a character of a squad type
/// (type+0x1a8 bit 0). The follow, guard and moveout personalities grant combat on 43, so a
/// member an enemy has picked out fights back (play_orders.rs `update`) for as long as it's the
/// target. Posted every frame here (its queue keeps one of each), after the frame's sense steps
/// (`pick`'s target, #547); the controlled character's is dropped (its brain idles). Not by one a
/// script holds (`held`: no brain meanwhile, char+0x834 bit 0), nor by the test map's NPCs
/// (BF_TEST_NPC: no brain at all), only by the level's characters. A joined member (#643, the
/// tutorial's marines: a squad type, h_e78efbb2) is told as the four are; its command mode takes it
/// (play_orders.rs `update`) beside its level brain.
pub fn tell_targets(player: &mut Player, squad: &mut [Player]) {
    let _part = frame_parts::Part::Senses.time();
    let targets: Vec<Who> = squad.iter().filter(|u| !u.dead && !u.absent && !u.held && u.script_walk.is_empty()).filter_map(target).collect();
    for who in targets {
        let u = if player.who() == who { Some(&mut *player) } else { squad.iter_mut().find(|u| u.who() == who) };
        if let Some(u) = u.filter(|u| u.in_squad()) {
            u.command.post(personality::EVT_SQUAD_IMA_TARGET);
        }
    }
}

/// The nearest of `seen` (places in `sight` and distances) within `range` (m, the held gun's: the
/// shot's own test; the attack check doesn't test it, FUN_00024f80).
pub fn nearest_within(seen: &[(usize, f32)], range: f32) -> Option<(usize, f32)> {
    seen.iter().copied().filter(|&(_, d)| d < range).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A shooter at least this visible is registered as a contact by its hit, whatever the range
/// (EVT_DAMAGED at 0x3ea02: its visibility, slot 0, over 0.1, 0x3a4ff0); a fainter one only as
/// FUN_0004d140 lets it (left out: a stealthed Hawk's shot shows her at 1 anyway).
const SHOOTER_SEEN: f32 = 0.1;

/// One frame of the sensor of an AI with no brain (the squad's AI, play.rs `squad_ai`, and the
/// test map's NPCs, play_testtools.rs `npc_ai`; `m` being unit `me` of `sight`). First the one who
/// hit it since the last frame becomes a contact, at any range, if it's at least SHOOTER_SEEN
/// visible. That is the game's registration (0x3ea02) only for a brain that knows an enemy
/// already; a wingman that knows none gets EVT_DAMAGED_NO_ENEMIES (30), which its personality
/// h_ea20a17d maps to GOAL_INVESTIGATE_GUARD (13) and no registration. The demo has no such
/// goal: registering the shooter and turning to it (`toward`) is its stand-in (#26's ground).
/// Then who it sees
/// (`Sensor::scan`, the brain's rule), and its contacts' clocks, forgotten as the brain's are
/// (`Sensor::update`: unseen FORGET s). Returns what it fires at, the nearest contact it sees
/// within the held gun's reach (its place in `sight` and distance; one just forgotten,
/// stealthed, isn't: the game's fire needs the target's entry, FUN_00024f80), and with none,
/// where it turns to (`Sensor::toward`: a contact unseen under LOST_SIGHT s, the target's
/// EVT_TGT_LOST_SIGHT; what the goals do after it is #26's). For a test map NPC in an attack
/// goal FUN_0002e330 runs in, a contact whose muzzle line has been blocked past T (EVT_SHOT_BLOCKAGE,
/// `shot_blocked_for`) is passed over for another that is seen, as the target pick gives it up
/// (FUN_0004a780); with no other it stays the target (and `fire_gate` holds the fire). The squad's
/// AI has no such goal and keeps its nearest. BF_SIGHT_LOG logs its contacts found and forgotten,
/// and the muzzle corridor to each one when it changes, at `now` (the log's clock, the
/// controlled character's).
pub fn glance(m: &mut Player, me: usize, sight: &[Seen], dt: f32, now: f32) -> (Option<(usize, f32)>, Option<Vec3>) {
    let _part = frame_parts::Part::Senses.time();
    let log = std::env::var("BF_SIGHT_LOG").is_ok();
    let team = m.team;
    // (#389, #434) a test map NPC set to fight stands in for a brain: its alert state (FUN_00047730) and its contacts'
    // identification (FUN_00054f90), which its pace ramp reads (play_routes.rs `fast_pace`). The squad's AI and the
    // controlled character keep the state at 0 (the game's squad brains run it too: not modelled)
    let fights = m.npc.is_some_and(|n| n.fight);
    if fights {
        let name = unit_name(m).to_string();
        step_alert(m, &name, log_on(), dt);
    }
    if let Some(who) = m.sensor.shot_by.take() {
        if let Some(s) = sight.iter().find(|s| s.who == who && s.target && damage::hostile(s.team, team) && s.visibility > SHOOTER_SEEN) {
            if m.sensor.remember(who, s.hips) && log {
                println!("t={now:.2} {}: shot by {who:?}: a contact", unit_name(m));
            }
        }
    }
    let seen = m.sensor.scan(m, me, sight);
    let lines = m.sensor.lines(m, me, sight, &seen, log);
    let ident = fights.then(|| Ident { at: missile::root_point(m), perception: m.sensor.perception_now() });
    let Updated { forgot, found, identified } = m.sensor.update(&seen, &lines, sight, team, dt, FORGET, ident);
    if log || log_on() {
        for (who, how) in &identified {
            println!("t={now:.2} {}: identifies {who:?} (FUN_00054f90: {how})", unit_name(m));
        }
    }
    if log {
        for (who, d) in found {
            println!("t={now:.2} {}: a contact: {who:?} at {d:.1} m", unit_name(m));
        }
        for (who, why) in forgot {
            println!("t={now:.2} {}: forgets {who:?} ({})", unit_name(m), if why == "unseen" { "unseen 15 s" } else { why });
        }
        for (who, mz) in m.sensor.muzzle_news(&lines) {
            println!("t={now:.2} {}: muzzle corridor to {who:?}: {}", unit_name(m), mz.describe());
        }
    }
    let known: Vec<(usize, f32)> = seen.into_iter().filter(|(i, _)| m.sensor.knows(sight[*i].who)).collect();
    let open: Vec<(usize, f32)> = known.iter().copied().filter(|(i, _)| !shot_blocked_for(m, sight[*i].who, sight)).collect();
    let target = nearest_within(if open.is_empty() { &known } else { &open }, ai_range(m));
    let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
    (target, if target.is_none() { m.sensor.toward(eye) } else { None })
}

/// Whether `u` has a squad record (char+0x59c): the squad's own members, and a level character
/// following the leader (the marines, `Brain::follows`).
fn in_squad_record(u: &Player) -> bool {
    u.in_squad() || u.brain.as_ref().is_some_and(|b| b.follows)
}

/// The contact `u`'s brain fires at (FUN_0004ab70's pick, `Brain::target`), if it has a brain.
pub fn target(u: &Player) -> Option<Who> {
    u.brain.as_ref().and_then(|b| b.target)
}

/// How often (s) a squad member holding a target tells the others of it, and looks again
/// without one: FUN_00045090 sets brain+0x158 to 2.0 (0x40000000) after a broadcast, 1.0
/// (0x3f800000) after a look with no target, and looks once it's run out (its countdown by the
/// frame's time: inferred, the writer isn't read).
const BROADCAST_EVERY: f32 = 2.0;
const BROADCAST_LOOK: f32 = 1.0;

/// The squad's broadcast of its targets (FUN_00045090, at the tail of every brain's entry walk
/// FUN_000447b0, after the sense step): a member with a squad record whose target pick
/// (FUN_0004ab70) gives one tells every other living member (FUN_00045250 ->
/// FUN_0004dff0: EVT_ENEMY_BROADCAST, 39), which the wingman personality h_ea20a17d maps to
/// GOAL_WINGMAN_PURSUE and the quick goal h_f765fc45 "ADD OBJ TO CONTACTS": `Sensor::told`, so
/// they turn to it (`toward`) and fire once they see it. Its timer: BROADCAST_EVERY while it
/// holds one, BROADCAST_LOOK without. `held`: each unit's target this frame, by its place in
/// `sight` (0 the controlled character, whose "target" is the nearest hostile it sees, as the
/// game's UI character sends these on ENEMY_SEEN; k the squad's k - 1). The controlled character
/// isn't told (a player sees for it). The pursuit itself is #26's. BF_SIGHT_LOG logs each one, at
/// `now`.
pub fn broadcast(player: &mut Player, squad: &mut [Player], held: &[(usize, Option<Who>)], sight: &[Seen], dt: f32, now: f32) {
    let _part = frame_parts::Part::Senses.time();
    let mut posts = vec![];
    for &(k, target) in held {
        let u = if k == 0 { &mut *player } else { &mut squad[k - 1] };
        if !in_squad_record(u) || u.dead {
            continue;
        }
        u.sensor.broadcast -= dt;
        if u.sensor.broadcast > 0.0 {
            continue;
        }
        match target.and_then(|w| sight.iter().find(|s| s.who == w)) {
            Some(s) => {
                posts.push((k, s.who, s.hips));
                u.sensor.broadcast = BROADCAST_EVERY;
            }
            None => u.sensor.broadcast = BROADCAST_LOOK,
        }
    }
    let log = std::env::var("BF_SIGHT_LOG").is_ok();
    for (k, who, at) in posts {
        let from = unit_name(if k == 0 { &*player } else { &squad[k - 1] }).to_string();
        for (j, u) in squad.iter_mut().enumerate() {
            if j + 1 == k || u.dead || u.absent || !in_squad_record(u) {
                continue;
            }
            if u.sensor.told(who, at) && log {
                println!("t={now:.2} {}: told of {who:?} by {from}: a contact", unit_name(u));
            }
        }
    }
}

#[cfg(test)]
impl Brain {
    /// A level character's brain with nothing set (no home, the constructor's leash, no target, no
    /// personality), following or not: for the tests of the modules that hand brains their events
    /// (play_hearing.rs).
    pub fn bare(follows: bool) -> Box<Brain> {
        Box::new(Brain {
            label: "test".into(), personality: 0, home: None, go_home: false, home_mode: 0, home_name: 0, home_node: None, home_gone: false, home_refused: false,
            home_stands: false,
            leash: goals::Leash::default(), base: None, refused: vec![], follows, accuracy: 0.0, gun_bonus: 0.0, target: None, seen_about: None, posted: None,
            lost: None, attacked: None, hit_by: vec![], learned: vec![], cover: cover::Cover::default(), first_known: false, bot: false,
        })
    }

    /// A deathmatch bot's brain, as bare (`bot`), for the tests of the modules that read what one was hurt by (play_pair_table.rs, #951).
    pub(super) fn bare_bot() -> Box<Brain> {
        let mut b = Brain::bare(false);
        b.bot = true;
        b
    }

    /// The target as the pick would leave it, for the tests of the modules that read it (play_gun_poll.rs, #931).
    pub(super) fn set_target(&mut self, who: Option<Who>) {
        self.target = who;
    }
}

impl Brain {
    /// Whether it follows the leader (a squad-type character on the player's side): the squad's
    /// follow (play.rs `update_player`, `squad_ai`; play_follow.rs).
    pub fn follows(&self) -> bool {
        self.follows
    }

    /// Its name for the log (the spawn's copy name): the test hooks that name a level character
    /// go by it (play_cover.rs BF_TEST_PUT).
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Its target (FUN_00049ca0), if it has one: BF_TEST_AI_THROW's post names it as the event's subject
    /// (play_throw.rs).
    pub fn target(&self) -> Option<Who> {
        self.target
    }

    /// Whether it is a deathmatch bot's brain (`Brain::bot`): the world's pair table takes the bots' pairs and their
    /// sense step reads it (#928, play_pair_table.rs), and the way out of a hold is a bot's alone (play_routes.rs
    /// `walk_held`, #869, #933).
    pub fn is_bot(&self) -> bool {
        self.bot
    }

    /// Who hurt it since the last frame, a deathmatch bot's alone (`Brain::hit_by`): the world's pair table casts its pair with each of them
    /// out of turn (#951, play_pair_table.rs).
    pub fn hurt_by(&self) -> &[Who] {
        &self.hit_by
    }

    /// Its personality (the placement's wingman one for a follower, else its freewill one): what the level scripts'
    /// filters read the priorities of (play_event_filter.rs, #450).
    pub fn personality(&self) -> u32 {
        self.personality
    }
}

/// Whether BF_BRAIN_LOG is set.
fn log_on() -> bool {
    std::env::var("BF_BRAIN_LOG").is_ok()
}

/// A spawn-trigger's copy `m` gets its brain (play_triggers.rs `spawn_copy`), from the trigger
/// `t` (its home-point h_1b747c8d, its AI's world point h_131de144, its `locomotion`), the level's
/// points, the copy's type and placement, where its feet are and the player's side. `label` names
/// it in the log.
#[allow(clippy::too_many_arguments)]
pub fn spawned(m: &mut Player, t: &Trigger, level: &Level, ty: &CharacterType, placement: Option<&Placement>, feet: Vec3, player_team: u8,
               label: String) {
    // (a point: where, its own arrival radius, its name)
    let point = |n: u32| (n != 0).then(|| level.objects.iter().find(|o| o.name == n)).flatten().map(|o| (o.transform.w_axis.truncate(), o.radius, n));
    let attr = |k: u32| t.element.attr(k).and_then(|v| v.as_hash()).filter(|&n| n != bf_viewer::bf::hash::h("")).unwrap_or(0);
    let home_point = point(attr(H_HOME_POINT));
    let ai_point = match &t.class { Class::Spawn { ai_point, .. } => point(*ai_point), _ => None };
    let locomotion = t.element.attr(H_LOCOMOTION).and_then(|v| v.as_i64()).unwrap_or(0);
    // FUN_00018510: a home-point is the home, and the brain is sent there; without one, the world
    // point FUN_00017b60 was given, kept within HOME_NEAR of the copy (FUN_0014f7a0), else the
    // nearest valid point to it (FUN_000ab260; the demo's graph finds it at the first `think`)
    let home_at = home_point.or(ai_point.filter(|p| p.0.xz().distance(feet.xz()) <= HOME_NEAR));
    let home = home_at.map(|p| p.0).or(Some(feet));
    // the walk home arrives within the point's own radius when it has one (FUN_00026d80: over 0,
    // with GOAL_RETURN_HOME's 2.0 passed), else ARRIVE
    let home_radius = home_at.map(|p| p.1).filter(|&r| r > 0.0).unwrap_or(ARRIVE);
    // the home area's leash (FUN_00018510's third and fourth arguments, the trigger's +0x88 and
    // +0x8c: h_f63b86a2, h_062fbaf0; on without a home-point)
    let num = |k: u32| t.element.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(-1.0);
    let leash = goals::Leash::of(num(H_HOME_RADIUS), num(H_HOME_HEIGHT), home_point.is_some());
    let follows = ty.player_type && m.team == player_team;
    let ai = placement.map(|p| &p.ai);
    // (its freewill one: the placement's, else its type's, as play_enemies.rs `spawned` takes it)
    let personality = if follows { ai.map(|a| a.personalities[4]).filter(|&p| p != 0).unwrap_or(ty.ai.personalities[4]) } else {
        Some(m.enemy.personality).filter(|&p| p != 0).unwrap_or(ty.ai.personalities[0])
    };
    // (BF_TEST_PERSONALITY: another one, the brain's and its hit reactions', `test_personality`)
    let personality = match test_personality(&label) {
        Some(p) => {
            m.enemy.personality = p;
            p
        }
        None => personality,
    };
    // the sensor's sight distance (0x10fb90) and field of view (0x3d300: the placement's), the
    // placement's `<ai>` kept for the model's load (play.rs `spawn_unit` sets them again)
    m.enemy.ai = ai.cloned();
    m.sensor.set(Some(ty), ai);
    let (vision, fov) = (m.sensor.vision, m.sensor.fov);
    // FUN_00024ae0's accuracy and FUN_00222b30's bonus: the placement's h_072837bb with its
    // h_ec5337fb, else the type's h_12a04758 and -1
    let bonus = placement.and_then(|p| p.accuracy_bonus);
    let accuracy = bonus.filter(|&b| b >= 0).map_or(ty.ai.accuracy, |b| b as f32);
    let gun_bonus = bonus.map_or(shots::ACCURACY_BONUS, |b| b as f32);
    let b = Brain {
        label, personality, home, go_home: home_point.is_some(), home_mode: home_mode(locomotion), home_name: home_at.map_or(0, |p| p.2), home_node: None,
        home_gone: false, home_refused: false, home_stands: false, leash, base: None, refused: vec![], follows, accuracy, gun_bonus, target: None, seen_about: None, posted: None, lost: None, attacked: None,
        hit_by: vec![], learned: vec![], cover: cover::Cover::default(), first_known: false, bot: false,
    };
    if log_on() {
        println!("t={:.2} brain {}: home {}{} (locomotion {locomotion}: {}), leash {}, sight {vision} m, field of view {fov} deg, accuracy {accuracy}%, \
                  gun bonus {gun_bonus}, personality h_{personality:08x}{}", m.sim_time, b.label,
                 home.map_or("none".to_string(), |h| format!("({:.1}, {:.1}, {:.1}) within {home_radius} m", h.x, h.y, h.z)),
                 if home_point.is_some() { " from its home-point: goes there first" } else { "" },
                 match b.home_mode { 1 => "stays", 3 => "runs", 4 => "dashes", _ => "walks" },
                 format!("{}{} m across, {} m high", if leash.on { "" } else { "off till home, " }, leash.radius, leash.height),
                 if follows { ", follows the leader" } else { "" });
    }
    // its grenades: the placement's `<inventory>` items (each through FUN_0014ce90 into the character's own
    // store, the ammo among them); the thrown types are the throw goal's (play_throw.rs, #386)
    for &(kind, n) in placement.map_or(&[][..], |p| &p.items[..]) {
        m.goals.throw.give(kind, n);
    }
    m.brain = Some(Box::new(b));
}

/// `default` (0x1077c687, the name recovered by hashing): the personality FUN_00018390 gives a brain's mode when neither
/// the name it is handed nor its type's own is in personality.xml.
pub const DEFAULT_PERSONALITY: u32 = bf_viewer::bf::hash::h("default");

/// FUN_00018390's lookup of the personality a brain's mode runs (#854): the name it is handed (`named`) when
/// personality.xml has it (a name of 0 is none); else its type's own, the first word of the type's AI settings (the type's
/// vtable +0xc, 0x12df10, returns type+0x358, whose first six words FUN_0001ff70 copies from the parse record's first six:
/// read as the six personalities in `TypeAi`'s order, so its personality-freewill, inferred), when that is there; else
/// `default`. With it, how it was found: None for the name itself, else what took its place, for the log.
pub fn personality_of(game: &Game, named: u32, ty: Option<&CharacterType>) -> (u32, Option<&'static str>) {
    let loaded = |p: u32| p != 0 && game.personalities.contains_key(&p);
    if loaded(named) {
        return (named, None);
    }
    match ty.map(|t| t.ai.personalities[0]).filter(|&p| loaded(p)) {
        Some(own) => (own, Some("its type's own")),
        None => (DEFAULT_PERSONALITY, Some("`default`")),
    }
}

/// A deathmatch bot's brain (#854, Reloaded's own: the game's deathmatch runs no AI at all, todo/dm-bots/leads.md §1.1), so
/// that it fights as a level character does (`think`). `m` is the bot as play_bots.rs made and placed it, of type `ty`;
/// `label` names it in the log. It is the game's set-up for a character of a squad type (FUN_00017b60, which the squad
/// member's creation FUN_0008ada0 calls too; every one of the twenty deathmatch types is a squad type, type+0x1a8 bit 0)
/// but for its command mode:
///  - **Its personality** is its type's personality-freewill, looked up as FUN_00018390 looks up a mode's
///    (`personality_of`): six of the twenty types name one personality.xml lacks (mp_tex's and the Confed Marine's
///    h_066f2bf6, the Feral Colonist's, the Feral Outcast's and the Outcast Shaman's h_115ad7f3, the Hunter Lord's
///    h_145901da), so those take `default`. Its hit reactions draw from it too (`Player::enemy`'s, play_enemies.rs).
///    The game gives a squad type's fresh brain FOLLOW (FUN_00016ff0, brain+0x58 = 1 at 0x17d26); a bot has no squad
///    to follow, so it runs FREEWILL, Reloaded's own.
///  - **No home**, Reloaded's own (the product owner's call on #854's review). The game's squad brain takes the
///    character's own world point as its home (0x17bf0: brain+0x1ec = char+0x24c), but the game's deathmatch has no AI
///    to give a bot's home a use, and with one a bot ambushed was sent back to its start point once the fight was over
///    (`attacked`: EVT_RETURN_HOME, `default`'s GOAL_RETURN_HOME) and one that idled walked back there (GOAL_IDLE_VARY's
///    walk home). So the brain starts as GOAL_HOME_POINT_CLEAR leaves one (`home_gone`, `home_point_clear`): `home_node`
///    finds none, a shot from an enemy it didn't know sends it nowhere, a walk home GOAL_IDLE_VARY draws is refused,
///    and nothing tests the home area (EVT_PAST_HOME_AREA, PURSUE's leash: FUN_00023630 answers inside with no home).
///    Its leash is the squad brain's all the same, on (0x17c0b: brain+0x21c bit 1) and unbounded (its radii,
///    brain+0x214 and +0x218, set to FLT_MAX at 0x17d2d-0x17d3a). A respawn's new brain has none either.
///  - **It follows no one** (`Brain::follows`: its side is its team's in the match, not the player's squad), its sight
///    is its type's (no placement: `Sensor::set`), its accuracy its type's h_12a04758 with no placement bonus
///    (`shots::ACCURACY_BONUS`), and it holds no grenades (the deathmatch types carry none: its throw goal has nothing
///    until a hook gives some, BF_TEST_GRENADES).
///  - **It hunts** (#810, Reloaded's own, `Brain::bot`): after 3 s of calm its base goal gives way to the hunt for the
///    nearest hostile, or a roam to a start point when there's no one to hunt (play_bot_hunt.rs, `calm`), and
///    GOAL_IDLE_VARY's 60 s crouch for good is off for it (play_idle_vary.rs `update`).
///  - **It closes in** (#914, Reloaded's own): standing with a target it can't fire at, its attack goal gives way to a walk to
///    it on a route with no budget (play_bot_close.rs, `think`).
///
/// Returns what took the place of a personality its type names that isn't there (`personality_of`; `BY_HOOK` when
/// BF_TEST_PERSONALITY gave it one), for the caller's line. A respawn that makes the bot again gives it a fresh brain by
/// calling this again once it stands on its new point (#853, play_slots.rs `respawn`).
pub fn bot(m: &mut Player, game: &Game, ty: &CharacterType, label: String) -> Option<&'static str> {
    let named = ty.ai.personalities[Mode::Freewill.index()];
    let (found, how) = personality_of(game, named, Some(ty));
    // (BF_TEST_PERSONALITY: another one, as for a level character; what took a missing one's place is then the hook's)
    let hooked = test_personality(&label);
    let personality = hooked.unwrap_or(found);
    let how = how.map(|how| if hooked.is_some() { BY_HOOK } else { how });
    m.enemy.personality = personality;
    m.enemy.ai = None;
    m.sensor.set(Some(ty), None);
    let feet = m.position + Vec3::Y * GROUND;
    let leash = goals::Leash { on: true, at: None, radius: f32::MAX, height: f32::MAX };
    let b = Brain {
        label, personality, home: None, go_home: false, home_mode: home_mode(0), home_name: 0, home_node: None, home_gone: true,
        home_refused: false, home_stands: false, leash, base: None, refused: vec![], follows: false, accuracy: ty.ai.accuracy,
        gun_bonus: shots::ACCURACY_BONUS, target: None, seen_about: None, posted: None, lost: None, attacked: None, hit_by: vec![], learned: vec![],
        cover: cover::Cover::default(), first_known: false, bot: true,
    };
    if log_on() {
        let source = match (hooked, how) {
            (Some(_), _) => format!(", {BY_HOOK} in place of its type's h_{named:08x}"),
            (None, Some(how)) => format!(": its type's h_{named:08x} isn't in personality.xml, {how} in its place"),
            (None, None) => String::new(),
        };
        println!("t={:.2} brain {}: a deathmatch bot's (#854) at ({:.1}, {:.1}, {:.1}): no home (Reloaded's own), leash unbounded (a squad \
                  brain's, FUN_00017b60), sight {} m, field of view {} deg, accuracy {}%, gun bonus {}, personality h_{personality:08x} (FREEWILL{source})",
                 m.sim_time, b.label, feet.x, feet.y, feet.z, m.sensor.vision, m.sensor.fov, b.accuracy, b.gun_bonus);
    }
    m.brain = Some(Box::new(b));
    how
}

/// What `bot` says took the place of a personality-freewill personality.xml lacks when BF_TEST_PERSONALITY names the
/// bot: the hook's, not FUN_00018390's `default`.
pub const BY_HOOK: &str = "BF_TEST_PERSONALITY's";

/// BF_TEST_PERSONALITY=<name>,<h_xxxxxxxx>[;...] (#389): a level character whose brain is named `name` (its spawn's
/// copy name as BF_BRAIN_LOG prints it; contains, any case) runs that personality from its spawn, its hit reactions
/// too (play_enemies.rs). For a staging no placement of the data gives: GOAL_ALERT's refusal with no alert point
/// (`BF_MAP=tutorial`, a Red Hand given e23's alert personality h_e399930f: the tutorial has no `<alert-point>`).
fn test_personality(label: &str) -> Option<u32> {
    let spec = std::env::var("BF_TEST_PERSONALITY").ok()?;
    let label = label.to_ascii_lowercase();
    spec.split(';').find_map(|e| {
        let (name, p) = e.split_once(',')?;
        let name = name.trim().to_ascii_lowercase();
        let p = u32::from_str_radix(p.trim().trim_start_matches("h_").trim_start_matches("0x"), 16).ok()?;
        (!name.is_empty() && label.contains(&name)).then_some(p)
    })
}

/// A spawn-trigger's home-point (h_1b747c8d, +0x80, FUN_002096e0 -> FUN_00018510) and its
/// `locomotion` (h_f27d26c9, named in xmb_names.txt; +0x84, FUN_00018510's 5th argument, which
/// stores it as GOAL_RETURN_HOME's +0x94 at 0x18750: its speed mode).
const H_HOME_POINT: u32 = 0x1B74_7C8D;
const H_LOCOMOTION: u32 = 0xF27D_26C9;
/// A spawn-trigger's h_f63b86a2 and h_062fbaf0 (+0x88, +0x8c: FUN_00018510's third and fourth
/// arguments): the home area's radius across and its height span (brain+0x214 / +0x218), the
/// leash GOAL_PURSUE keeps to (FUN_00023630) and EVT_PAST_HOME_AREA tests; -1 on most (the
/// constructor's 100 and 20 then).
const H_HOME_RADIUS: u32 = 0xF63B_86A2;
const H_HOME_HEIGHT: u32 = 0x062F_BAF0;

/// `u` was hit by `by` (`hit`), or a shot of `by`'s passed close, the player's or an AI's (play.rs
/// `update_player`). With an enemy known (a brain's brain+0x3c4 bit 7 clear, `knows_enemy`: a
/// contact, or a turret contact whose ray is clear, #540) a hit tells it the shooter (the damage
/// handler's own registration, 0x3ea02) and a near miss doesn't. With none known the hit posts
/// EVT_DAMAGED_NO_ENEMIES (30) and the near miss EVT_SHOT_AT_NO_ENEMIES (87), whose EVT_USER1 quick
/// goal would add the shooter, but their EVT_USER2 (100) or EVT_USER9 (99) is the queue's front and
/// USER1, a one-shot, goes untaken (#389's review). The demo's stand-in: its next sense step makes
/// the shooter a contact, seen or not (`sense`); it is identified, and posts EVT_FIRST_ENEMY_KNOWN,
/// once the scan sees it. With no enemy known before, it goes home after the
/// fight (EVT_RETURN_HOME, posted with them). An AI with no brain (the
/// squad's, the test map's NPCs) learns its shooter from a hit only, EVT_DAMAGED's 0x3ea02 path
/// (`glance`): a near miss tells it nothing. The squad's AI gets the hit as EVT_DAMAGED and the
/// near miss as EVT_SHOT_AT for its command mode's personality (`Command::post`; #318: the
/// follow, guard and moveout personalities grant combat on them, play_orders.rs `update`), and so
/// does a joined member's, beside its brain's own answer (#643: the tutorial's marines). A brain
/// holding cover takes both into its cover goal's hook first (play_cover.rs `hit`, `shot_at`: the
/// hits that blow the cover, the peeks cut short; #384). A near miss on a brain that knows an enemy,
/// the hook not keeping it, is EVT_SHOT_AT for its goal machine (play_restart.rs: `default`'s
/// GOAL_DODGE 1 : NOOP 9 over the attack goal; #405), and so is one on a test map NPC set to fight that knows a
/// contact or holds a turret with its ray clear (#619: its ATTACK_GUARD on the calm path).
pub fn attacked(u: &mut Player, by: Who, hit: bool) {
    if u.dead {
        return;
    }
    let me = u.who();
    // (a brainless AI knows an enemy by its sensor's contacts, a test map NPC set to fight also by a turret contact whose ray is
    // clear, which the contact walk counts as it counts a character (FUN_000447b0, #540: `knows_enemy`; #619); a brain by
    // brain+0x3c4 bit 7, below)
    let knows = !u.sensor.contacts.is_empty() || (u.npc.is_some_and(|n| n.fight) && u.sensor.turrets.enemy_known());
    // (a near miss is the message EVT_SHOT_AT, which the brain's handler relays to the event-triggers listening to the
    // character first, 0x3dd57-0x3dd80: #450. A hit's EVT_DAMAGED is relayed where the damage handler runs, play_enemies.rs
    // `damaged`)
    if !hit && by != me {
        alarm::relay(u, personality::EVT_SHOT_AT);
    }
    if u.brain.is_none() {
        if by != me && u.in_squad() {
            u.command.post(if hit { personality::EVT_DAMAGED } else { personality::EVT_SHOT_AT });
        }
        if hit && by != me {
            u.sensor.shot_by = Some(by);
        }
        // (a test map NPC set to fight takes the near miss as a brain with an enemy known does:
        // EVT_SHOT_AT for its goal machine, play_restart.rs; #405)
        if !hit && by != me && knows && u.npc.is_some_and(|n| n.fight) {
            restart::shot_at(u);
        }
        return;
    }
    // (#643) a joined member's command mode takes the hit and the near miss as the squad's AI does, EVT_DAMAGED and
    // EVT_SHOT_AT for its mode's personality (play_orders.rs `update`: a grant of combat), beside its brain's own answer below
    if by != me && u.joined {
        u.command.post(if hit { personality::EVT_DAMAGED } else { personality::EVT_SHOT_AT });
    }
    // (the bit the damage handler reads, as play_enemies.rs `damaged` has it: a turret contact with its ray counts, #540)
    let knows = knows_enemy(u);
    let Some(mut b) = u.brain.take() else { return };
    // (the cover goal's hook first, FUN_000313e0 at the head of the message handler 0x3dce0: the
    // hit counted as EVT_DAMAGED, the near miss as EVT_SHOT_AT, which the hook keeps; #384. Not kept,
    // a near miss with an enemy known is EVT_SHOT_AT for the goal machine, play_restart.rs: #405)
    if by != me {
        if hit {
            cover::hit(&mut b.cover, u, &b.label);
        } else {
            cover::shot_at(&mut b.cover, u);
            if knows && !cover::takes(&b.cover, personality::EVT_SHOT_AT) {
                restart::shot_at(u);
            }
        }
    }
    if !(by == me || (!hit && knows)) {
        if !knows && b.home.is_some() && !b.follows {
            b.go_home = true;
        }
        b.attacked = Some(by);
    }
    u.brain = Some(b);
}

/// `u` was hurt by character `by`, if one did it (play.rs `take_hit`: whatever hurt it, a shot, a blast, a blade, a cloud of gas; one its
/// stamina shield took whole too): a deathmatch bot remembers who for its next `sense` (#951, the product owner's call: a bot that is hit
/// recognises whoever hit it and fights back at once). Reloaded's own, beside the game's answers to a hit, which every brain keeps
/// (`attacked`, play_enemies.rs `damaged`): they tell a bot that knows an enemy nothing new, and one that knew none a contact it has yet to
/// identify, which the target pick of a squad type passes over (0x49a70; every deathmatch type is one). Nothing for any other brain, for its own
/// doing, or for what no character did (`Cause::by` None: lava, a fall, a damage plate, a turret's own shots); one of its own side is left out
/// by `sense`, as `attacked`'s shooter is.
pub fn hit_by(u: &mut Player, by: Option<Who>) {
    let me = u.who();
    let Some(by) = by.filter(|&w| w != me) else { return };
    if let Some(b) = u.brain.as_mut().filter(|b| b.bot && !b.hit_by.contains(&by)) {
        b.hit_by.push(by);
    }
}

/// FUN_00024ae0 for any character `u` (0-1), for the cover goals' threat score (play_cover.rs
/// `profiles`, FUN_0004a3a0): its brain's (`accuracy_at` on the placement's or its type's
/// percent), else its type's h_12a04758 by the same rule, taken as it is for one of the squad (a
/// character of a squad a player controls skips the difficulty step) and with the step for a test
/// map NPC. At the match's `n`, or a deathmatch bot's own (`Player::bot_difficulty`, #809), as
/// `think` takes it for the bot's shots.
pub fn accuracy_of(u: &Player, game: &Game, n: i64) -> f32 {
    let n = u.bot_difficulty.unwrap_or(n);
    match u.brain.as_ref() {
        Some(b) => accuracy_at(b.accuracy, n, b.follows),
        None => accuracy_at(game.character_type(u.kind).map_or(0.0, |t| t.ai.accuracy), n, u.in_squad()),
    }
}

/// One frame of `m`'s sensor (the brain's sense step FUN_00044480, `m` being unit `me` of `sight`):
/// the hostiles it sees, its contacts and their clocks (the muzzle line's too), its target. The
/// target's place in `sight` and distance when it's seen now and within the gun's reach (its fire
/// may go, once `fire_gate` has read the muzzle line), as `glance` gives it for the squad. Since #389
/// it also runs the alert state (FUN_00047730, `Sensor::alert_step`, from the previous frame's bits: the
/// AI update runs it before the goals), identifies its contacts (`identifies`) and posts
/// EVT_FIRST_ENEMY_KNOWN once a life (`first_known`) to the goal queue `game`'s personality entry gives it.
/// Since #547 the target is the game's pick (`pick`), which reads the characters' threat (`profiles`,
/// FUN_0004a3a0) for a squad type. Since #928 a deathmatch bot's sight ray and muzzle lines are the world's pair
/// table's bits (`pairs`, play_pair_table.rs: FUN_00043000 reads them, FUN_00057a30's schedule renews them), every
/// other brain's cast this frame as before. Since #868 the pick goes into `m`'s own entry of `profiles` (`me`, the
/// list being in the sight list's order) as soon as it is made (`cover::retarget`), so the brains that sense after
/// it in the frame's loop read it in their threat scores, as the game's brains read brain+0xa0 as it stands.
pub fn sense(m: &mut Player, me: usize, sight: &[Seen], profiles: &mut [cover::Profile], game: &Game, pairs: &pair_table::PairTable, dt: f32) -> Option<(usize, f32)> {
    let _part = frame_parts::Part::Senses.time();
    let mut b = m.brain.take()?;
    // (#620) a new frame for GOAL_IDLE_VARY: whether its update ran in the last one tells whether its start is due
    // (play_idle_vary.rs `next_frame`)
    m.goals.idle.next_frame();
    // (#810) and for a deathmatch bot's hunt, which takes its base goal's place (play_bot_hunt.rs `next_frame`)
    if b.bot {
        bot_hunt::next_frame(m, &b.label);
    }
    let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
    let log = log_on();
    let team = m.team;
    // the alert state (FUN_00047730 at 0x1b0f9, before the goals: it follows the identified bits the last frame's
    // scan set) and the awareness record's 4 s timer (the timer list's tick, 0x1b0d7); a round fired last frame is
    // the attack check's pass (brain+0x784 zeroed, 0x25374)
    step_alert(m, &b.label, log, dt);
    // the shooter it was told of: a contact now (not one on its own side). (No EVT_FIRST_ENEMY_KNOWN here: USER1's
    // quick goal ADD OBJ TO CONTACTS never runs under USER2 or USER9, `Brain::attacked`; the scan below posts it once
    // the contact is identified and seen)
    if let Some(who) = b.attacked.take() {
        if let Some(s) = sight.iter().find(|s| s.who == who && s.target && damage::hostile(s.team, team)) {
            if m.sensor.remember(who, s.hips) {
                // (marked, bit 0, as if seen: the demo's own, a departure from the game. The game's EVT_DAMAGED case makes the
                // shooter a kind-1 contact with FUN_00039880(1) (0x3ea5c-0x3eaad) and sets no bit 0, so its non-squad pick
                // passes the shooter over until the scan sees it. Marked here, the shooter is taken by the pick once its ray
                // and muzzle line are clear, wherever the brain faces: the tutorial's shot in the back turns and fights as
                // before #547; #547's review)
                if let Some(c) = m.sensor.contacts.last_mut() {
                    c.marked = true;
                }
                if log {
                    println!("t={:.2} brain {}: shot at by {who:?} {:.1} m off: a contact", m.sim_time, b.label, eye.distance(s.hips));
                }
            }
        }
    }
    // (#951, the product owner's call, Reloaded's own: a deathmatch bot that is hit knows whoever hit it) who hurt it since the last frame, a
    // hostile one in the world: a contact it has identified, in its sight or not (`Sensor::hit_by`). The rest is the brain's own. The pair table
    // cast their pair before this step (play_pair_table.rs), so with his ray and its muzzle line clear the pick below may take him now, whatever
    // way the bot faces, and the attack goal turns it to him; with either cut it holds its fire, as for any contact, and the hunt goes after him
    // (`bot_hunt::hit_by`, below)
    let mut hit_by = std::mem::take(&mut b.hit_by);
    hit_by.retain(|&who| match sight.iter().find(|s| s.who == who && s.target && damage::hostile(s.team, team)) {
        Some(s) => {
            if m.sensor.hit_by(who, s.hips) && log {
                println!("t={:.2} brain {}: hurt by {who:?} {:.1} m off: a contact, identified at once (#951, Reloaded's own)", m.sim_time, b.label, eye.distance(s.hips));
            }
            true
        }
        None => false,
    });
    // the characters a friend's call or a grenade's blast named (its entry's quick goal ADD OBJ TO CONTACTS, FUN_0003a4a0
    // at 0x3a7a8: FUN_00039880 makes the front event's contact one of its contacts, the demo's own team test kept: a
    // hostile one that is alive; a new one posts EVT_FIRST_ENEMY_KNOWN, 0x3a7e9; the blast's EVT_GRENADE_EXPLODED names
    // its thrower, #387)
    for who in std::mem::take(&mut b.learned) {
        if let Some(s) = sight.iter().find(|s| s.who == who && s.target && damage::hostile(s.team, team)) {
            if m.sensor.remember(who, s.hips) {
                if log {
                    println!("t={:.2} brain {}: told of {who:?} {:.1} m off by an event's entry (ADD OBJ TO CONTACTS): a contact", m.sim_time, b.label, eye.distance(s.hips));
                }
                first_known(m, &mut b, game, who, "the quick goal ADD OBJ TO CONTACTS (an event's entry: a friend's call, a grenade's blast)");
            }
        }
    }
    // who it sees (FUN_00043000: in reach, in the field of view, the ray clear), the contacts'
    // clocks (forgotten unseen FORGET s, gone with the character, at once when stealthed) and the
    // new sightings (`Sensor`), each one's muzzle line, and the ones identified (FUN_00054f90, #389);
    // a deathmatch bot's ray and muzzle lines the pair table's (#928), every other brain's cast now
    let table = b.bot.then_some(pairs);
    let seen = m.sensor.scan_by(m, me, sight, table);
    let lines = m.sensor.lines_by(m, me, sight, &seen, log, table);
    let ident = Ident { at: missile::root_point(m), perception: m.sensor.perception_now() };
    let Updated { forgot, found, identified } = m.sensor.update(&seen, &lines, sight, team, dt, FORGET, Some(ident));
    if log {
        for (who, why) in forgot {
            println!("t={:.2} brain {}: forgets {who:?} ({})", m.sim_time, b.label, if why == "unseen" { "unseen 15 s" } else { why });
        }
        let known = m.sensor.contacts.len() - found.len();
        for (k, (who, d)) in found.iter().enumerate() {
            // (the ends of its sight ray, `ray_point`, in metres over each one's feet, the target's
            // hips where it aims and its gun's muzzle where the corridor starts)
            let own = m.position.y + GROUND + m.height;
            let ends = sight.iter().find(|s| s.who == *who)
                .map(|s| format!("; its sight ray runs from {:.2} m to {:.2} m over their feet, their hips {:.2} m, its muzzle {}", ray_point(m).y - own, s.head.y - s.feet.y,
                                 s.hips.y - s.feet.y, reticle::gun_muzzle(m).map_or("not posed".into(), |p| format!("{:.2} m", p.y - own))));
            println!("t={:.2} brain {}: sees {who:?} at {d:.1} m: a contact ({} known){}", m.sim_time, b.label, known + k + 1, ends.unwrap_or_default());
        }
        for (who, how) in &identified {
            println!("t={:.2} brain {}: identifies {who:?} (FUN_00054f90: {how})", m.sim_time, b.label);
        }
        // (both corridors from its muzzle, to the head and to the hips: the attack check's
        // reason 4 when neither is clear)
        for (who, mz) in m.sensor.muzzle_news(&lines) {
            println!("t={:.2} brain {}: muzzle corridor to {who:?}: {}", m.sim_time, b.label, mz.describe());
        }
    }
    // EVT_FIRST_ENEMY_KNOWN (the scan FUN_00044140 at 0x44346-0x443e5): the first contact, in the scan's order,
    // that is seen this step (the sensor's yes, in reach, the ray clear: `scan`) and identified, while brain+0x3c4
    // bit 5 is clear. (The game's needs the entry made a step before; the demo's takes one made this frame too,
    // so a first sight within 15 m is ALERT's before the attack goal's draw, as the game's one step later is.)
    if !b.first_known {
        if let Some(who) = seen.iter().map(|&(i, _)| sight[i].who).find(|&w| m.sensor.identified(w)) {
            first_known(m, &mut b, game, who, "the scan: seen and identified");
        }
    }
    // (#951, Reloaded's own) whoever hurt a deathmatch bot with one of its lines to him cut is no target of its at the first frame they are clear in, but
    // once it has seen him a while (`Contact::must_see`, which counts while it has no target): it would stop to fight at the corner it comes round, or run
    // on past with its back to him. One who hurts it with both clear is its target there and then, or as the pick next runs where a dodge, say, holds it
    // and they stay clear till then (`Contact::hit`), and is as any other once they have been clear as long. Its target already, he is as he was
    let had = b.target;
    m.sensor.judge_hits(had);
    // the target pick (FUN_000377b0 at 0x37833 -> FUN_0004a860 -> FUN_0004a780 -> FUN_0004ab70, #547): the nearest contact
    // whose ray and muzzle line are clear (a squad type's: the most threatening one identified), else the target it had
    // unless it gives it up; EVT_ENEMY_SEEN posted about a new one, the lost target's events from the give-up
    pick(m, &mut b, sight, profiles, game);
    // (#868) the pick in its own profile at once: FUN_000377b0 stores it as brain+0xa0 (0x37838-0x37859), which the
    // brains after it in FUN_000d9770's loop read through FUN_00049ca0 (play_cover.rs `retarget`; the order of
    // Reloaded's loop is its own, the squad list's)
    cover::retarget(profiles, me, m.who(), b.target);
    // (#951) whoever hurt a deathmatch bot is the hunt's to go after till the pick has him (play_bot_hunt.rs `hit_by`), and again once the pick has let him
    // go for a line cut too soon after his hit, where the attack goal would stand 3.75 s at the corner
    if b.bot {
        bot_hunt::hit_by(m, &hit_by, b.target, sight, &b.label);
        if let Some(w) = had.filter(|&w| b.target != Some(w) && m.sensor.must_see().any(|x| x == w)) {
            bot_hunt::let_go(m, w, sight, &b.label);
        }
    }
    // what it fires at: the target, seen now, within the gun's reach (the shot's own; the attack
    // check doesn't test it, FUN_00024f80); `fire_gate` reads its muzzle line after
    let range = ai_range(m);
    // (nobody of its own side in the line stops the head-to-head ray: it leaves characters out,
    // FUN_00057730; the muzzle corridor doesn't, a third character in it holds the fire, reason 4:
    // `fire_gate`)
    let out = b.target.and_then(|w| seen.iter().find(|(i, _)| sight[*i].who == w)).copied().filter(|&(_, d)| d < range);
    m.brain = Some(b);
    out
}

/// FUN_0004a780's give-up of a kept target unseen longer than this (s: its entry's +0x18 against 10.0, [0x3a4fdc], at
/// 0x4a81e): with no event of FUN_0002e330's, the EVT_ENEMY_SEEN about it is deleted all the same.
const GIVE_UP: f32 = 10.0;
/// The squad pick's first best threat (FUN_00049970: the picker's +0x11c = -1.0, 0xbf800000): 0x49a70 takes a contact
/// strictly above the best so far, so one of threat 0 (beyond its gun's reach, unarmed) is still taken.
const THREAT_FIRST: f32 = -1.0;

/// FUN_0002e330 for the kept target's entry `c` (the target `s` as the frame's sight list has it), the goal on top one
/// of the function's cases or not (`losing`, `Goals::loses_sight`: ATTACK 7, ATTACK_VARY 8, ATTACK_GUARD 14, MOVE_STRAFE
/// 51, DEBUG1 120; through the jump table at 0x2e41c, any other goal returns 0): T is QUICK_SIGHT while the target's own
/// brain is in a goal FUN_0002e2e0 names (`Seen::quick`, 0x2e35d-0x2e36e), else LOST_SIGHT; the ray blocked longer than
/// T (+0x28, `Contact::dark`: 0x2e39a-0x2e3a6) posts EVT_TGT_LOST_SIGHT (7); else, the target not raising its gun
/// (FUN_00054920 at 0x2e3ca: its ready timer at 4.0 or under, `Seen::raising`) and the muzzle line blocked longer than T
/// (+0x38, `Contact::blocked`: 0x2e3d3-0x2e3df), EVT_SHOT_BLOCKAGE (0x21). The event it posts, if any.
fn lost_event(losing: bool, c: &Contact, s: &Seen) -> Option<i64> {
    if !losing {
        return None;
    }
    let t = sight_time(s.quick);
    if c.dark > t {
        Some(goals::EVT_TGT_LOST_SIGHT)
    } else if !s.raising && c.blocked > t {
        Some(goals::EVT_SHOT_BLOCKAGE)
    } else {
        None
    }
}

/// The target pick of `m`'s brain `b` this step, after the sense step's scan and map update (#547). FUN_000377b0 runs
/// FUN_0004a860 at 0x37833 and keeps what it returns as brain+0xa0 (0x37838-0x37859), unless the goal on top has +0x88
/// bit 14 or its class (the table 0x4a5908) bit 5 (0x37809-0x37831): not while the grenade throw, a dodge, a stun or a
/// knock-down runs, when the target stays as it was. In the game's order:
///  - **FUN_0004a780, the keep**: the target it had, while its entry is a kind-1 contact (gone, it is dropped:
///    0x4a790-0x4a7b0). With the entry's ray bit 3 or muzzle bit 4 clear, its own brain not in a goal FUN_0002e2e0 names
///    (EDX its own brain at 0x4a7c3: the cover goals, `Cover::holds`; a dodge, a stun or knock-down hold the pick
///    itself), and an EVT_ENEMY_SEEN in its heap (FUN_00023110 with the id 4, 0x4a7fb-0x4a80f), FUN_0002e330 asks for
///    the lost target's events (`lost_event`); one posted, or the target unseen over GIVE_UP s, gives it up: the
///    EVT_ENEMY_SEEN about it deleted (FUN_0003d920(contact, 4), 0x4a833-0x4a83b) and the kept target dropped.
///  - **FUN_0004ab70, the choice**, always asked (0x4a844), wins when it finds one: for a non-squad brain (brain+0x3c4
///    bit 8 clear: a type without h_e78efbb2) FUN_000239d0's scorer 0x49af0 over the contact map (FUN_0004ad00: kind 1,
///    alive), the nearest by the node positions (the hips, 3D; strictly nearer than the best, from 1e8) with its
///    entry's bits 0, 3 and 4 all set (0x49b82-0x49ba9: seen once, the ray clear, the muzzle line clear); for a squad
///    type 0x49a70, the highest threat (FUN_0004a3a0, `cover::threat` at the contact's distance; strictly over the best,
///    from THREAT_FIRST) with its bits 3, 4 and 2 (identified: 0x49aa7-0x49ac6). Left out: the squad brain's first pass
///    on its leader's contacts (0x499c0, in command mode 1 with a squad record, the second pass replacing it at 1.3
///    times its threat, [0x3a539c]), whose leader is the controlled character, whose sensor the demo clears
///    (`Sensor::clear`), so it would find nothing; and mode 3's pass for a scoped gun (FUN_000456c0, not traced).
///  - **FUN_0004a860, the post**: any target found (none: 0x4a9fd-0x4aa03) with no EVT_ENEMY_SEEN about it queued
///    (FUN_000161b0 matches the id and the contact, its call and compare at 0x4aad0-0x4aadb) has every other one deleted
///    (FUN_000395d0(4) at 0x4aae1) and one posted about it (FUN_00012320 at 0x4aaee, FUN_0004dff0 at 0x4aafa:
///    `Brain::seen_about`), which the handler relays to the event-triggers listening to the character (#450; its
///    EVT_SQUAD_IMA_TARGET is `tell_targets`'); the running goal whose event is an EVT_ENEMY_SEEN, the attack goal, is
///    ended and popped (0x4aaff-0x4ab2d: FUN_00022fc0 at 0x4ab28, FUN_00055b10 at 0x4ab2d), and EVT_TGT_LOST_SIGHT and
///    EVT_SHOT_BLOCKAGE are deleted (FUN_000395d0 at 0x4ab36 and 0x4ab3f), whose REPOSITION or PURSUE ends with them:
///    `Brain::posted`, which `think` takes. Left out: the branch for a goal record on top with +0x88 bit 13 (an
///    ai-trigger's, 0x4a8b5-0x4a99e: the record's contact is the target, made a kind-6 contact, FUN_00039880 at 0x4a91c,
///    its pair put in the world's pair table and its ray cast at once, FUN_00056e20 at 0x4a961, FUN_000571e0 at 0x4a979,
///    FUN_00057730 at 0x4a98b; nothing posted), as the demo posts under a scripted goal too, whose exit on EVT_ENEMY_SEEN
///    reads the heap (#450); and the skill's aim before the post (0x4aa09-0x4aa54: with the character's skill object,
///    char+0x5a4, answering its vtable +0x10c and no friend within 20 m of the target, FUN_00034b20 at 0x4aa3b with 20.0
///    pushed at 0x4aa31, FUN_00023ca0 at 0x4aa4f puts the target's place in the skill's +0xc-+0x14; which skills
///    answer +0x10c isn't traced).
///
/// So a target given up stays given up until a contact's lines clear, and a REPOSITION point whose line stays cut
/// holds the character there with no target and nothing queued: its base goal (`think`).
///
/// **Reloaded's own, a deathmatch bot's alone** (#951): with no target it takes one who hurt it with a line to him cut only once it has seen him, its
/// muzzle line clear, LINES_HOLD s in a row (`Contact::must_see`, `Contact::takes`), and one it took as he hurt it, both lines clear, it gives up at once
/// when one is cut before they have been clear as long. A hit of a step in which it returns below waits for it (`Contact::hit`). In a fight the pick is the
/// game's as it stands (the product owner's decision).
fn pick(m: &mut Player, b: &mut Brain, sight: &[Seen], profiles: &[cover::Profile], game: &Game) {
    // (the stun or knock-down from the reaction's start: a hit's damage event only due, `pending`, pushes no goal yet, and
    // its draw may come to NOOP; `enemies::reaction_playing`)
    if m.goals.throw.running() || restart::dodging(m) || enemies::reaction_playing(m) {
        return;
    }
    let log = log_on();
    let now = m.sim_time;
    // (its attack goal fails with its target dead or out of the map, ATTACK_VARY's update FUN_0002d710 and the rest's: the
    // EVT_ENEMY_SEEN it ran on is popped with it, FUN_000230d0 at 0x379ae, and the pick runs again, 0x37e3d)
    if b.seen_about.is_some_and(|w| !m.sensor.knows(w)) {
        b.seen_about = None;
    }
    // FUN_0004a780: the kept target and its give-up
    let mut kept = b.target.filter(|&w| m.sensor.knows(w));
    if let Some(c) = kept.and_then(|w| m.sensor.contact(w)).copied() {
        if !b.cover.holds() && !(c.ray && c.line) && b.seen_about.is_some() {
            let losing = m.goals.loses_sight(turret_contacts::goal_priority(m).is_some());
            let event = sight.iter().find(|s| s.who == c.who).and_then(|s| lost_event(losing, &c, s));
            if event.is_some() || c.unseen > GIVE_UP || c.must_see {
                if b.seen_about == Some(c.who) {
                    b.seen_about = None;
                }
                kept = None;
                if let Some(e) = event {
                    b.lost = Some((e, c.who));
                }
                if log {
                    let why = match event {
                        Some(goals::EVT_TGT_LOST_SIGHT) => format!("EVT_TGT_LOST_SIGHT (7): the ray blocked {:.1} s", c.dark),
                        Some(_) => format!("EVT_SHOT_BLOCKAGE (0x21): its muzzle line blocked {:.1} s, the ray {:.1} s", c.blocked, c.dark),
                        None if c.must_see => format!("no event: a line to him cut before both had been clear {LINES_HOLD} s since he hurt it, #951, Reloaded's own"),
                        None => format!("unseen {:.1} s, over {GIVE_UP} s", c.unseen),
                    };
                    println!("t={now:.2} brain {}: gives {:?} up (FUN_0004a780, FUN_0002e330: {why}): the EVT_ENEMY_SEEN about it deleted (FUN_0003d920)", b.label,
                             c.who);
                }
            }
        }
    }
    // FUN_0004ab70: the choice
    let squad = game.character_type(m.kind).is_some_and(|t| t.player_type);
    let hips = missile::root_point(m);
    let me = m.who();
    let mut choice: Option<(Who, f32)> = None;
    for c in &m.sensor.contacts {
        let Some(s) = sight.iter().find(|s| s.who == c.who && s.alive) else { continue };
        if squad {
            let threat = profiles.iter().find(|p| p.who == c.who).map_or(0.0, |p| cover::threat(p, me, p.hips.distance(hips)));
            if threat > choice.map_or(THREAT_FIRST, |x| x.1) && c.takes(kept.is_none()) && c.identified {
                choice = Some((c.who, threat));
            }
        } else {
            let d = s.hips.distance(hips);
            if choice.is_none_or(|x| d < x.1) && c.marked && c.takes(kept.is_none()) {
                choice = Some((c.who, d));
            }
        }
    }
    let was = b.target;
    b.target = choice.map(|x| x.0).or(kept);
    m.sensor.settle_hits(was, b.target);
    if log && was != b.target {
        let how = match (choice, b.target) {
            (Some(_), _) if squad => " (FUN_0004ab70: the most threatening contact identified, its ray and muzzle line clear)",
            (Some(_), _) => " (FUN_0004ab70: the nearest contact seen once, its ray and muzzle line clear)",
            (None, Some(_)) => " (the target it had: no contact's lines clear)",
            (None, None) => " (no contact's lines clear: none till one clears)",
        };
        println!("t={now:.2} brain {}: target {:?}{how}", b.label, b.target);
    }
    // FUN_0004a860: the post
    if let Some(w) = b.target.filter(|&w| b.seen_about != Some(w)) {
        b.seen_about = Some(w);
        b.posted = Some(w);
        b.lost = None;
        alarm::relay(m, goals::EVT_ENEMY_SEEN);
        if log {
            println!("t={now:.2} brain {}: EVT_ENEMY_SEEN (4) about {w:?} posted (FUN_0004a860): any other deleted, and EVT_TGT_LOST_SIGHT and \
                      EVT_SHOT_BLOCKAGE", b.label);
        }
    }
}

/// The alert state's step for `m` (`Sensor::alert_step`, FUN_00047730; a round fired last frame, `Player::fire`, is
/// the attack check's pass), logged under `label` when `log`; going from 1 to 2 it asks LINE_ALERT_FIRED (0x477f1:
/// only edward_kingman's chatter set has its block, `chatter::say_ai`).
fn step_alert(m: &mut Player, label: &str, log: bool, dt: f32) {
    let was = m.sensor.alert;
    let Some(now) = m.sensor.alert_step(m.fire, dt) else { return };
    if log {
        let why = match (was, now) {
            (_, 0) => "no contact left",
            (0, _) => "a contact identified",
            (2, 1) => "the attack check hasn't passed for 5 s",
            _ => "the attack check passed within 5 s",
        };
        println!("t={:.2} brain {label}: its alert state {was} -> {now} (FUN_00047730: {why})", m.sim_time);
    }
    if (was, now) == (1, 2) {
        chatter::say_ai(m, LINE_ALERT_FIRED);
    }
}

/// BF_TEST_MUZZLE_CUT=<name>,<s>[;...] (#547): from s seconds of its clock on, the level character whose brain is named `name`
/// (contains, any case, as BF_BRAIN_LOG names it) has its muzzle line to every contact cut (`Sensor::cut`, `Why::Cut`; its sight
/// ray is left as it is): a spot whose line never clears, staged where the ground lets it clear now and then (e34's Heavies, whose
/// REPOSITION point's line flickers: `viewer/docs/brain/vary.md` "REPOSITION can loop"), so that what the target pick makes of it
/// can be seen: the give-up 3.75 s on (EVT_SHOT_BLOCKAGE, in the goals FUN_0002e330 runs in), REPOSITION or PURSUE, then the base
/// goal with no target while the line stays cut. Logged once each. Run at the start of play.rs `update_player` beside
/// play_hearing.rs `test_hooks` (a function, not a system of its own, so the schedule keeps its order: #240's captures).
pub fn test_hooks(squad: &mut [Player]) {
    static CACHE: std::sync::OnceLock<Vec<hearing::Setting>> = std::sync::OnceLock::new();
    let list = CACHE.get_or_init(|| hearing::settings("BF_TEST_MUZZLE_CUT"));
    if list.is_empty() {
        return;
    }
    for u in squad.iter_mut().filter(|u| !u.dead) {
        let Some(label) = u.brain.as_ref().map(|b| b.label().to_ascii_lowercase()) else { continue };
        let Some(s) = list.iter().find(|s| label.contains(&s.name)) else { continue };
        if !u.sensor.cut && u.sim_time >= s.value {
            println!("t {:.2}: BF_TEST_MUZZLE_CUT: {label}'s muzzle line to every contact is cut from now on", u.sim_time);
            u.sensor.cut = true;
        }
    }
}

/// EVT_FIRST_ENEMY_KNOWN (88) for `m`'s brain `b` about contact `who` (`how` it came, for the log): once a life
/// (brain+0x3c4 bit 5, set however the event fares). It goes to the goal queue at its personality entry's priority
/// (h_e399930f's 26, GOAL_ALERT: play_alert.rs) with the contact as its subject (FUN_00012320). Without an entry
/// nothing comes of it (FUN_0003dbb0 queues it at 1e-7 with the decay 1.0 and no goal), and the demo queues nothing.
fn first_known(m: &mut Player, b: &mut Brain, game: &Game, who: Who, how: &str) {
    if std::mem::replace(&mut b.first_known, true) {
        return;
    }
    // (the handler relays it to the event-triggers listening to the character whatever the personality makes of it: #450)
    alarm::relay(m, alert::EVT_FIRST_ENEMY_KNOWN);
    let entry = game.personality_entry(b.personality, alert::EVT_FIRST_ENEMY_KNOWN);
    if log_on() {
        println!("t={:.2} brain {}: EVT_FIRST_ENEMY_KNOWN (88) about {who:?}, once a life (brain+0x3c4 bit 5; {how}): {}", m.sim_time, b.label,
                 entry.map_or(format!("no entry in personality h_{:08x}: nothing comes of it", b.personality),
                              |e| format!("priority {} (personality h_{:08x}: {:?})", e.priority, b.personality, e.goals)));
    }
    if let Some(e) = entry {
        alert::post(m, who, e.priority);
    }
}

/// What the rest of the brain's event heap holds this frame, noted for the level's scripts to read (`alarm::note_rest`: the base
/// goal's EVT_BASE, the fight's event (`fight_event`), a walk home's and PATH_TOWARD_HOME's events, GOAL_ALERT's).
/// `graph` finds the home point the walk home's test needs (a follower has no home area in the demo: its step never asks the
/// leash); `homeward`: whether the personality answers EVT_PAST_HOME_AREA with the walk home (`goals::homeward`).
fn note_heap(m: &mut Player, b: &mut Brain, graph: Option<&mut bf_viewer::bf::nav::Graph>, homeward: bool) {
    let home = if b.follows { None } else { graph.and_then(|g| b.home_node(m, g)) };
    let toward = home.is_some() && goals::past_home(m, &b.leash, b.home_refused, homeward);
    alarm::note_rest(m, alert::holds(m), toward, fight_event(m, b), b.go_home);
}

/// The fight's event in `m`'s brain `b`'s heap (#547): the target pick's EVT_ENEMY_SEEN while one is queued (`Brain::seen_about`:
/// before #547, whenever it knew a contact), else the EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE of its give-up, waiting to be
/// drawn (`Brain::lost`) or run by REPOSITION or PURSUE, or set aside under a goal that took the character over
/// (`Goals::chase_event`); None with none of them. Each counts while its contact is known: an event about a contact gone
/// draws nothing that runs (PURSUE's update fails with its record's contact gone, FUN_0002c730), and the step drops it
/// (`think`, `fight_ended`; #547's review).
fn fight_event(m: &Player, b: &Brain) -> Option<i64> {
    let known = |w: Who| m.sensor.knows(w);
    b.seen_about.filter(|&w| known(w)).map(|_| goals::EVT_ENEMY_SEEN)
        .or(b.lost.filter(|l| known(l.1)).map(|l| l.0))
        .or(m.goals.chased().filter(|&w| known(w)).and(m.goals.chase_event()))
}

/// The head of a brain's step, before any goal of its own (#450's review): what its event heap holds is noted (`note_heap`), then
/// the scripted goals an ai-trigger pushed run (play_ai_triggers.rs `run`), their exit events reading that heap. The note comes
/// first, ahead of the early returns of the scripted goals, the follower's wingman goal and the grenade throw, because the game's
/// message handler queues the events whatever goal runs: a goal an ai-trigger locked only keeps the goal machine from taking them
/// (FUN_0003abe0 at 0x3b3bc-0x3b3e1), so a contact that comes after the push is in the heap its exit event reads. `priority`: the
/// brain's personality's priorities; `target` the brain's target as a scripted GOAL_ATTACK takes it (#655). `Some` while a
/// scripted goal holds the character.
#[allow(clippy::too_many_arguments)]
fn script_step(m: &mut Player, b: &mut Brain, mut graph: Option<&mut bf_viewer::bf::nav::Graph>, kits: &[grenade::GrenadeKit],
               priority: event_filter::Priorities, homeward: bool, target: ai_triggers::Target, dt: f32) -> Option<ai_triggers::Busy> {
    note_heap(m, b, graph.as_deref_mut(), homeward);
    ai_triggers::run(m, b, graph, kits, priority, target, dt)
}

/// One frame of `m`'s brain, in place of the squad's AI or the test map NPC's (see the module
/// notes). `leader`, `lead`, `mates`, `slot` and `heading`: the squad AI's, for a follower;
/// `target`: the hips it may fire at (`sense`, once `fire_gate` has read its muzzle line);
/// `patrols`: the level's patrol points; `n`: the
/// difficulty; `graph`: the level's world points, which a follower's follow and the goals of the
/// others walk routes over (#335, #336: play_routes.rs, play_goals.rs); `everyone`: the frame's
/// characters (where each is and its own world point), for the target its fight goes after;
/// `profiles`: the same characters as the cover goals' threat score reads them (#384,
/// play_cover.rs).
#[allow(clippy::too_many_arguments)]
pub fn think(m: &mut Player, leader: &Player, lead: &follow::Lead, mates: &[follow::Mate], slot: usize, heading: f32, dt: f32, target: Option<Vec3>,
             patrols: &[PatrolPoint], game: &Game, n: i64, graph: Option<&mut bf_viewer::bf::nav::Graph>, everyone: &[follow::Lead],
             profiles: &[cover::Profile], kits: &[grenade::GrenadeKit]) {
    let _part = frame_parts::Part::Goals.time();
    let Some(mut b) = m.brain.take() else { return };
    let log = log_on();
    let accuracy = accuracy_at(b.accuracy, n, b.follows);
    // (the cover fields' clock, the blacklist (FUN_00048080 at 0x1b10d); and ATTACK_VARY's timers as the
    // AI update runs them before any goal, whatever the goal: the DODGE cooldown, brain+0x104, and the
    // pause timer's tick, FUN_000126f0 at 0x1b258, whose end starts the fire timer again: play_vary.rs)
    b.cover.tick(dt);
    vary::ai_step(m, game, &b.label, dt);
    // (GOAL_ALERT's timer B on the brain's timer list, ticked at the top of every AI update whatever the goal, 0x1b0d7, and
    // its alert overlay as the character update plays it: #389, play_alert.rs)
    alert::tick(m, &b.label, dt);
    // (GOAL_HIDE's retry timer, brain+0x194, on the same list: #453, play_hide.rs)
    hide::tick(m, dt);
    // the goals a level's ai-trigger pushed (#428, play_ai_triggers.rs): over every goal of the brain's own,
    // which wait under them (the goal machine takes no event meanwhile: their +0x88 bit 13) and start again
    // when the last is gone. GUTTERBALL stands and fires nothing; the scripted pound is the pound's; GOAL_ATTACK runs to
    // its point looking at the brain's target and firing at it, IDLE and ATTACK_VARY hold fire (#655). What the heap holds
    // is noted first (`script_step`), for their exit events and the level's event-triggers, whatever goal this frame runs
    let mut graph = graph;
    let priority = event_filter::priorities(game, b.personality);
    let homeward = goals::homeward(game, b.personality);
    // (the brain's target as GOAL_ATTACK takes it with no record object, FUN_00049c60 / FUN_00049ca0: where it is this frame,
    // the hips the attack check may fire at, and the stand-off and near bound its chase stops by)
    let scripted = ai_triggers::Target { foe: b.target.and_then(|w| goals::Foe::of(m, w, everyone)), fire: target, standoff: goals::standoff(m, game),
                                         near: goals::near_bound(m, game) };
    if let Some(busy) = script_step(m, &mut b, graph.as_deref_mut(), kits, &priority, homeward, scripted, dt) {
        let mut npc = m.npc.unwrap_or(testtools::Npc { id: 0, fight: true, face: m.yaw, follow: false });
        npc.face = busy.face.unwrap_or(m.yaw);
        m.npc = Some(npc);
        // (#569: the scripted GOAL_ATTACK's attack check asks the burst gate, which lets it fire always within 60 m:
        // FUN_00024950, play_vary.rs `fires`; it alone of the scripted goals fires)
        let (fire, _) = vary::gated(m, game, vary::Ask::goal(goals::GOAL_ATTACK), busy.fire, dt, &b.label);
        testtools::npc_ai(m, fire, None);
        m.aim = busy.aim;
        aim(m, fire, accuracy);
        m.brain = Some(b);
        return;
    }
    // a follower: the squad's wingman follow, firing at what it sees
    if b.follows {
        if b.base.is_none() {
            b.base = Some(GOAL_WINGMAN_FOLLOW);
            if log {
                println!("t={:.2} brain {}: follows {} (GOAL_WINGMAN_FOLLOW), formation slot {slot}", m.sim_time, b.label, unit_name(leader));
            }
        }
        stop_walk(m);
        // (#643) a joined member ordered to Stand Ground or Move To runs that mode's goal as the four do (play_orders.rs
        // `order_goal`: EVT_TURRET's GOAL_ATTACK_GUARD by the mode's personality, else the hold or the walk to the point) in
        // place of its follow, firing at what it sees once its command allows it (play.rs ran `orders::gate` on `target`) and
        // turned, with nothing to fire at, to a contact's last place as below. The game's brain is a squad brain like
        // theirs (FUN_00016ff0's bit 8 for a squad type), whose mode the menu (FUN_000c1280) and the hand-over (FUN_0005cc20)
        // set; FOLLOW and WINGMAN go on to the follow below. The hold's and the walk's shots are aimed as the follow's are;
        // the turret goal's go to the turret's centre, as it set them, with no miss drawn about the brain's target (#643's
        // review: the follow's turret goal below and the four's `orders::think` leave them so)
        if m.joined {
            let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
            let toward = if target.is_none() { m.sensor.toward(eye) } else { None };
            match orders::order_goal(m, dt, target, toward, game, &b.label, graph.as_deref_mut()) {
                orders::OrderGoal::Follow => {}
                orders::OrderGoal::Turret => {
                    m.brain = Some(b);
                    return;
                }
                orders::OrderGoal::Mode(fire) => {
                    aim(m, fire, accuracy);
                    m.brain = Some(b);
                    return;
                }
            }
        }
        // GOAL_ATTACK_GUARD on a turret (#540, play_turret_contacts.rs): EVT_TURRET's 18.5 over its wingman follow, played
        // as the squad's AI plays it
        if turret_contacts::squad_goal(m, b.personality, game, Some(&b.label), dt) {
            m.brain = Some(b);
            return;
        }
        // (with nothing to fire at, turned to a contact's last place, as the alert below)
        let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
        let toward = if target.is_none() { m.sensor.toward(eye) } else { None };
        // (#569: the burst gate by the squad's stand-in for its mode's attack goal, as the four's: play_vary.rs `stand_in`; a
        // target it refuses is turned to, not fired at)
        let (target, toward) = vary::stand_in(m, game, target, toward, &b.label, dt);
        // (its idle pauses: its wingman personality's EVT_IDLE_VARY_DATA draw)
        let pauses = game.personality_entry(b.personality, personality::EVT_IDLE_VARY_DATA).map(|e| e.pauses()).unwrap_or_default();
        squad_ai(m, leader, lead, mates, slot, heading, dt, target, toward, &pauses, graph);
        aim(m, target, accuracy);
        m.brain = Some(b);
        return;
    }
    let mut graph = graph;
    let mut npc = m.npc.unwrap_or(testtools::Npc { id: 0, fight: true, face: m.yaw, follow: false });
    // the grenade throw (#386, play_throw.rs): its triggers' posts (the sense step), the goal machine's take
    // of an event and the goal's update, over everything but a hit reaction (EVT_TGT_ENTRENCHED 21.5 and
    // EVT_TGT_IN_GROUP 21.75 are over the walk home's 20.19 and the fight's 18). While the goal runs it
    // stands, turned to its throw point, and fires nothing: its update zeroes the move (0x35490)
    throw::init(m, game, b.personality);
    // (its home's world point, found once: the leash's home object, which `home_node` sets)
    let home = graph.as_deref_mut().and_then(|g| b.home_node(m, g));
    let known = m.sensor.contacts.len();
    // (no contact left: a give-up's event not yet drawn and a post not yet taken are about a contact gone, and go with it,
    // as the REPOSITION or PURSUE that ran on one does, `fight_ended`; #547's review)
    if known == 0 {
        b.lost = None;
        b.posted = None;
    }
    // (the own world point of each contact it sees now: the contact entry's +0x48, which its calls for help carry)
    alarm::note(m, everyone);
    let foe = b.target.and_then(|w| goals::Foe::of(m, w, everyone));
    // (what the cover goals see of the fight this frame, play_cover.rs; FUN_00036970's verdict on the target
    // among it)
    let ctx = (known > 0).then(|| cover_ctx(m, &b.label, &b.leash, b.target, b.follows, game, everyone, profiles));
    if let throw::Out::Busy { face, aim, turning } = throw::run(m, &mut b.cover, graph.as_deref_mut(), game, kits, b.personality, foe, ctx.as_ref(), everyone, &b.label, dt) {
        npc.face = face;
        m.npc = Some(npc);
        testtools::npc_ai(m, None, None);
        m.aim = aim;
        // (the pace record, #431: the update asks FUN_0004d970 only in the frames it turns to its throw point,
        // through the holder's +0x5c0 (a walk, 0x33e3e, the branch take02 and take10 show; its stand and no-call
        // branches aren't modelled); the selection, the use and the timer ask nothing,
        // so the mode asked stays the last one's and the level holds or climbs toward it, instead of falling
        // to a stand as `goals::stand` has it: the run after the throw begins at the level it had, take02's
        // and take10's RUN at once. The body stands, the demo's: the game's thrower walks on a step or two
        // while it turns)
        goals::stand_unasked(m);
        if turning {
            m.router.asked = 2;
        }
        m.brain = Some(b);
        return;
    }
    // calling for help (#388, play_alarm.rs): the calls of the friends round it (EVT_ALARM_CLOSE_RANGE 14.3,
    // EVT_ALARM_LONG_RANGE 14.1: GOAL_INVESTIGATE; a friend's death, EVT_FRIEND_DEATH_NOISE 12 and what it
    // spawns), taken by the goal machine when nothing outranks them: the fight's 18 and PATH_TOWARD_HOME's 20.19
    // do (the calls are one-shot events, dropped then), the walk home's 1.5 and the base goal's 1 don't. A goal
    // they drew runs here, over the calm goals below it
    let toward = home.is_some() && goals::past_home(m, &b.leash, b.home_refused, goals::homeward(game, b.personality));
    // (a fight that has just ended is ended before the goal a call drew takes the frame: the clean-up below isn't reached
    // while that goal holds the character)
    if known == 0 && !toward {
        fight_ended(m, &mut b.cover, graph.as_deref_mut(), &b.label);
    }
    // (what the rest of its heap holds, kept for the scripts' filters to read: play_event_filter.rs; taken once already at the head
    // of the step, `script_step`, and again here for the calls' queue, which reads the same summary: `outrank`)
    let fight = fight_event(m, &b);
    alarm::note_rest(m, alert::holds(m), toward, fight, b.go_home);
    // (#951: a deathmatch bot that has just been hurt has whom to turn to: a look-around ends, a friend's death's too, whose 99 is over the fight)
    if bot_hunt::hurt(m) {
        alarm::end_look(m, graph.as_deref_mut(), &b.label);
    }
    // (EVT_TURRET queued, or its GOAL_ATTACK_GUARD running, outranks the calls too: #540)
    // (and so does a deathmatch bot's hunt after whoever hurt it: #951, play_bot_hunt.rs `outrank`)
    let outrank = alarm::outrank(alert::holds(m), toward, fight, b.go_home).max(turret_contacts::outrank(m, game, b.personality)).max(bot_hunt::outrank(m));
    // (#951: what a deathmatch bot hears or is told of whom its hunt is after, or leaves alone, tells it nothing new: play_bot_hunt.rs `known`)
    if b.bot {
        let known = bot_hunt::known(m, everyone);
        alarm::pass_over(m, &known, everyone, &b.label);
    }
    let called = alarm::run(m, graph.as_deref_mut(), game, b.personality, &b.leash, &mut b.cover, outrank, everyone, &b.label, dt);
    b.learned.extend(called.learned);
    if called.go_home && b.home.is_some() {
        b.go_home = true;
    }
    if called.busy {
        // (#913, every bot's since #937: a deathmatch bot's hunt counts a look-around's time as calm and goes on after it,
        // play_bot_hunt.rs `look`; every other goal of the alarm's, a walk to a noise among them, still sets it aside)
        if b.bot {
            bot_hunt::look(m, &b.label, dt);
        }
        // (a call's goal over GOAL_ALERT's 26, USER9's INVESTIGATE_GUARD at 99, erases it: drawn again after, #389. Its
        // end resets the route (0x28e70); the guard's start reset it too and walks none, FUN_000337f0)
        if alert::running(m) {
            alert::erase(m, graph.as_deref_mut(), &b.label, "a call's goal of a higher event starts over it");
        }
        npc.face = m.yaw;
        m.npc = Some(npc);
        testtools::npc_ai(m, None, None);
        m.aim = false;
        m.brain = Some(b);
        return;
    }
    // GOAL_HIDE and GOAL_HIDE_SLOPPY (#453, play_hide.rs): EVT_DEBUG1 (93) at 27, which the attack goals post for a target out of
    // the gun's reach that they can't approach, and EVT_USER1's at 15.1: started by the calls' queue above (`alarm::run`), over
    // everything below (the fight's 18, GOAL_ALERT's 26): the dash to the hide point or cover point, then the wait there. A hit
    // reaction, a dodge and a scripted goal hold the goal machine as they do ALERT's. `squad_brain` is brain+0x3c4 bit 8, set for
    // a type with h_e78efbb2 whichever side it is on (FUN_00016ff0): ATTACK_GUARD's posts of 93 (here its update run by the hide,
    // and the stuck handling's below) leave it out
    let squad_brain = game.character_type(m.kind).is_some_and(|t| t.player_type);
    match hide::run(m, graph.as_deref_mut(), b.target, target, everyone, squad_brain, &b.label, dt) {
        hide::Out::Off | hide::Out::Ended => {}
        hide::Out::Busy { face, fire, aim: up } => {
            npc.face = face.map_or(m.yaw, |f| {
                let to = f - m.position;
                (-to.x).atan2(-to.z)
            });
            m.npc = Some(npc);
            // (#569: its ATTACK_GUARD update's attack check asks the burst gate with the hide goal that runs, brain+0x44:
            // GOAL_HIDE fires always within 60 m, HIDE_SLOPPY takes the timer branch; FUN_00024950)
            let goal = m.goals.hide.goal().unwrap_or(hide::GOAL_HIDE);
            let (fire, _) = vary::gated(m, game, vary::Ask::goal(goal), fire, dt, &b.label);
            testtools::npc_ai(m, fire, None);
            m.aim = up && !skills::holds_still(m);
            if up {
                aim(m, fire, accuracy);
            }
            m.brain = Some(b);
            return;
        }
    }
    // GOAL_ALERT (#389, play_alert.rs): EVT_FIRST_ENEMY_KNOWN at 26 for the alert personality, over everything below:
    // the fight's 18 (its attack goal ended and erased, drawn afresh when ALERT is done), PATH_TOWARD_HOME's 20.19, the
    // fallback's 20.17, the calls. It aims a second at its target (the attack check at 25 degrees: it fires only within
    // them), then runs to its alert point, stopping for its alert motion every 2 s of the run. A throw that runs, a
    // dodge, a hit reaction and a scripted goal hold the event back (they ran or return above)
    match alert::run(m, graph.as_deref_mut(), game, b.personality, &mut b.cover, b.target, target, everyone, &b.label, dt) {
        alert::Out::Off | alert::Out::Ended => {}
        alert::Out::Busy { face, fire, aim: up } => {
            // (state 0 keeps the crouch it had in cover: the request stays, the character's; `npc_ai` lets it go)
            let crouch = m.crouch_wanted;
            npc.face = face.map_or(m.yaw, |f| {
                let to = f - m.position;
                (-to.x).atan2(-to.z)
            });
            m.npc = Some(npc);
            // (#569: GOAL_ALERT isn't one of the gate's near goals: its state 0's attack check takes the timer branch,
            // FUN_00024950)
            let (fire, _) = vary::gated(m, game, vary::Ask::goal(alert::GOAL_ALERT), fire, dt, &b.label);
            testtools::npc_ai(m, fire, None);
            m.aim = up;
            if up {
                aim(m, fire, accuracy);
                m.crouch_wanted = crouch;
            }
            m.brain = Some(b);
            return;
        }
    }
    // the home area first (EVT_PAST_HOME_AREA's GOAL_PATH_TOWARD_HOME, 20.19, over EVT_ENEMY_SEEN's
    // 18 and the calm goals: play_goals.rs `past_home`); it walks home and doesn't fire
    if let Some(g) = graph.as_deref_mut() {
        let homeward = goals::homeward(game, b.personality);
        // (the event waits while EVT_SHOT_AT's GOAL_DODGE runs over the attack goal: the goal machine
        // takes none over a goal of the class 0x30, `restart::dodging`; #385)
        let takes = m.goals.toward || !restart::dodging(m);
        if let Some(h) = home.filter(|_| takes && goals::past_home(m, &b.leash, b.home_refused, homeward)) {
            if !m.goals.toward {
                // (the goal it ran is given up: the attack's approach and pursuit start again after
                // it, the patrol from the point nearest it; the cover goals' end, their start again
                // after, play_cover.rs)
                m.goals.calm_over();
                m.goals.fight_paused();
                m.router.stop = None;
                cover::end(&mut b.cover, m, Some(&mut *g));
                routes::stop(m, g);
            }
            if goals::toward_home(m, g, h, &b.leash, &mut b.home_refused, &b.label, dt) == goals::Status::Running {
                npc.face = m.yaw;
                m.npc = Some(npc);
                testtools::npc_ai(m, None, None);
                m.brain = Some(b);
                return;
            }
            goals::stand(m);
        }
    }
    // GOAL_ATTACK_GUARD pushed by the stuck handling (FUN_00042620): it stands and fires its time out
    let guard = goals::guarding(m, dt);
    // alert: its attack goal (play_goals.rs: the approach, the pursuit; the moves of #26 aside, it
    // fights where it stands), facing the target, or its last place
    if known > 0 {
        let ctx = ctx.expect("a fight has its context");
        let foe = b.target.and_then(|w| goals::Foe::of(m, w, everyone));
        // (the stuck handling's ATTACK_GUARD, its update 0x31bff-0x31c3c: a target beyond the held gun's reach posts EVT_DEBUG1 (93, GOAL_HIDE's)
        // and the goal fails, its time cut short: play_hide.rs, #453; not for a squad brain, brain+0x3c4 bit 8: 0x31c05)
        if guard && !squad_brain {
            if let Some(f) = foe.filter(|f| vary::beyond_reach(m, f.hips).is_some()) {
                hide::post(m, f.who, f.hips, "ATTACK_GUARD's update (0x31c17), the stuck handling's push", &b.label);
                goals::guard_failed(m);
            }
        }
        // EVT_TGT_TOO_CLOSE and its ATTACK_FALLBACK (#383, play_fallback.rs): a target within its
        // too-close radius is backed away from, facing it and firing at it (FUN_00024f80 at 25
        // degrees in the goal's update), over the attack goal, under PATH_TOWARD_HOME. The cover
        // goals' hook keeps the event while the cover holds, the fallback's start ends the cover,
        // and the entry's second goal, ATTACK_COVER, starts it (play_cover.rs). Not while the stuck
        // handling's ATTACK_GUARD stands (it ends a walk and gives it no target to start with).
        // Before the attack goal's draw: with both events queued as a fight begins (or the attack
        // goal is drawn anew) and the target within its radius, the goal machine takes the higher,
        // EVT_TGT_TOO_CLOSE's 20.17 over EVT_ENEMY_SEEN's 18, so the fallback runs before a cover
        // pick (#383's review, #385)
        let falling = if guard {
            fallback::guarded(m, graph.as_deref_mut(), &b.label);
            fallback::Out::Off
        } else {
            let held = fallback::Held { cover: &mut b.cover, ctx: &ctx };
            fallback::run(m, graph.as_deref_mut(), game, b.personality, foe, everyone, &b.label, Some(held), dt)
        };
        if let fallback::Out::Walking { look } = falling {
            npc.face = look.map_or(m.yaw, |l| {
                let to = l - m.position;
                (-to.x).atan2(-to.z)
            });
            m.npc = Some(npc);
            // (#569: its attack check asks the burst gate with the walk's goal, whose timer branch fires for ATTACK_FALLBACK:
            // its update holds the fire timer at 1 s and the pause stopped, `vary::falling_back`; FUN_00024950)
            let ask = vary::Ask::goal(m.goals.fallback.walk.map_or(fallback::GOAL_ATTACK_FALLBACK, |w| w.goal));
            let (fire, _) = vary::gated(m, game, ask, target, dt, &b.label);
            testtools::npc_ai(m, fire, None);
            m.aim = true;
            aim(m, fire, accuracy);
            m.brain = Some(b);
            return;
        }
        // GOAL_ATTACK_SM_GROUNDSHAKE (#374, play_special_goals.rs): the skill's clip holds it where it stands
        // and the goal fires nothing, its run returning before any attack check (0x374b0)
        if let fallback::Out::Special = falling {
            goals::stand(m);
            npc.face = m.yaw;
            m.npc = Some(npc);
            testtools::npc_ai(m, None, None);
            m.aim = !skills::holds_still(m);
            m.brain = Some(b);
            return;
        }
        // the goals run over the attack goal (#385, #405; play_restart.rs): EVT_SHOT_AT's GOAL_DODGE
        // (20.15, under the fallback's 20.17, which ran above; the cover goal's hook keeps the event
        // while the cover holds) and the hit reactions. The attack goal's end as one is pushed
        // (FUN_0003b750 at 0x3b7ad: DEBUG1's and ATTACK_COVER's let the point go and reset the route,
        // ATTACK_VARY's resets the route), and its start again when it's over (FUN_000377b0 at 0x37d85):
        // `cover::fight` starts the cover goals afresh, the approach is decided again
        let takes = !guard && !cover::takes(&b.cover, personality::EVT_SHOT_AT);
        match restart::run(m, game, b.personality, takes, pushed_over(m, "its attack goal"), &b.label) {
            restart::Out::Off => {}
            restart::Out::Runs { pushed, dodge } => {
                if pushed {
                    cover::end(&mut b.cover, m, graph.as_deref_mut());
                    m.router.stop = None;
                }
                vary::stand_keeping_dodge(m, goals::stand);
                if let Some(mt) = dodge.filter(|_| !enemies::reacting(m)) {
                    enemies::drive(m, mt, None, true);
                }
                // (no attack check under it: no fire; the gun stays raised, the look on the target)
                if let Some(f) = foe {
                    let to = f.at - m.position;
                    npc.face = (-to.x).atan2(-to.z);
                }
                m.npc = Some(npc);
                testtools::npc_ai(m, None, None);
                m.aim = true;
                m.brain = Some(b);
                return;
            }
            restart::Out::Popped => {
                b.cover.goal = None;
                m.goals.restart_attack();
            }
        }
        // GOAL_ATTACK_GUARD on a turret (#540, play_turret_contacts.rs): EVT_TURRET's 18.5, under the fallback, the dodge and
        // the hit reactions above (20.17, 20.15, 20.2: no event of the data's ranks between 18 and 18.5, so their tests against
        // the attack goal's 18 stand), over the attack goal, which waits under it and starts again after it
        if turret_goal(m, b.personality, &mut b.cover, &mut npc, graph.as_deref_mut(), game, squad_brain, &b.label, dt) {
            m.brain = Some(b);
            return;
        }
        // the target pick's news (#547, `pick`), as the goal machine takes them once nothing above holds it: an EVT_ENEMY_SEEN
        // posted about a new target ends and pops the attack goal on top (FUN_0004a860 at 0x4aaff-0x4ab2d) and deletes
        // EVT_TGT_LOST_SIGHT and EVT_SHOT_BLOCKAGE, so a REPOSITION or PURSUE that ran on one of them ends too (FUN_0003abe0 at
        // 0x3b37d takes the heap's front when it isn't the running goal's event); a target given up has its EVT_ENEMY_SEEN
        // deleted (FUN_0003d920), which ends the attack goal that ran on it the same way. (A goal pushed over the attack goal, a
        // dodge or a hit reaction, returned above: the goal under it is ended when that is over, the front taken then.) The
        // pursuit ends too when its contact is forgotten (PURSUE's update fails with the record's contact gone, FUN_0002c730;
        // the demo's for REPOSITION too, a stand-in). A REPOSITION or PURSUE set aside under a goal that took the character
        // over (`Goals::aside`) has its event deleted by the post the same way, and goes with its contact too. The goals' ends
        // reset the route (FUN_0002e7b0, 0x28e70)
        let fresh = b.posted.take();
        let attack_over = m.goals.attack.is_some() && (fresh.is_some() || b.seen_about.is_none());
        let chase_over = m.goals.chase_event().is_some() && (fresh.is_some() || m.goals.chased().and_then(|w| goals::Foe::of(m, w, everyone)).is_none());
        if attack_over || chase_over {
            if log {
                let what = if attack_over {
                    format!("its attack goal {}", m.goals.attack.unwrap_or(0))
                } else if m.goals.pursuing() {
                    m.goals.now_name().to_string()
                } else {
                    "the REPOSITION or PURSUE set aside".to_string()
                };
                println!("t={:.2} brain {}: {what} ends: {}", m.sim_time, b.label,
                         match fresh {
                             Some(w) => format!("EVT_ENEMY_SEEN about {w:?} posted (FUN_0004a860): the heap's front taken"),
                             None if attack_over => "the EVT_ENEMY_SEEN it ran on deleted with its target (FUN_0003d920)".to_string(),
                             None => "the contact it ran on is gone".to_string(),
                         });
            }
            cover::end(&mut b.cover, m, graph.as_deref_mut());
            m.goals.redraw_attack();
            if chase_over {
                m.goals.end_chase();
            }
            m.router.stop = None;
            if let Some(g) = graph.as_deref_mut() {
                routes::stop(m, g);
            }
        }
        // the given-up target's event (`pick`: EVT_TGT_LOST_SIGHT 17.5 or EVT_SHOT_BLOCKAGE 17.4, the heap's front with no
        // EVT_ENEMY_SEEN queued): its entry's REPOSITION or PURSUE drawn, a refused start struck out (`goals::draw_lost`); with
        // none drawn the event is spent
        if let Some((event, who)) = b.lost.take() {
            if let Some(f) = goals::Foe::of(m, who, everyone) {
                goals::draw_lost(m, graph.as_deref_mut(), game, b.personality, event, &f, &b.leash, &b.label);
            }
        }
        // a REPOSITION or PURSUE set aside, its event still queued, once nothing holds the character over it (#547's review): a
        // goal pushed over it popped (a dodge, a hit reaction, the throw, a scripted goal: FUN_000377b0 starts the goal under
        // it again, 0x37d85) or a goal drawn over it over (the walk home, GOAL_ALERT, a turret's ATTACK_GUARD: FUN_00055c00
        // erased it and the queued event draws it afresh); the demo draws the event's entry again either way
        // (`Goals::set_aside`); none started, the event is spent
        if let Some((who, event)) = m.goals.aside() {
            if log {
                println!("t={:.2} brain {}: its event {event} about {who:?} still queued: drawn again after the goal that took it over (FUN_000377b0 at \
                          0x37d85, FUN_00055c00)", m.sim_time, b.label);
            }
            let started = goals::Foe::of(m, who, everyone).is_some_and(|f| goals::draw_lost(m, graph.as_deref_mut(), game, b.personality, event, &f, &b.leash, &b.label));
            if !started {
                m.goals.end_chase();
            }
        }
        // (#914, play_bot_close.rs: Reloaded's own, a deathmatch bot's only) a fight that can do nothing, its target one the bot has
        // stood a while unable to fire at (the pick's own bits for it, or beyond the gun's reach): the attack goal erased and the
        // bot walked to it on a route with no budget, the frame its own; the pick's new target taken up at once (its post above
        // finds no attack goal to end)
        if let Some(g) = graph.as_deref_mut().filter(|_| b.bot) {
            let about = foe.filter(|_| b.seen_about.is_some());
            if bot_close::update(m, g, &mut b.cover, about, guard, &b.label, dt) {
                npc.face = m.yaw;
                m.npc = Some(npc);
                testtools::npc_ai(m, None, None);
                // (not while a skill's motion holds it, #374, as the fight's walks)
                m.aim = !skills::holds_still(m);
                m.brain = Some(b);
                return;
            }
        }
        // nothing of the fight queued (#547: no target, its lines never clear since it was given up, and no REPOSITION or PURSUE
        // running): the heap's front is the walk home's event or the base goal's (FUN_0003abe0 at 0x3b37d), which runs whatever
        // contacts it knows until the pick posts an EVT_ENEMY_SEEN again. (Not while the stuck handling's ATTACK_GUARD stands
        // its time out, pushed over the attack goal; nor while GOAL_ALERT holds the fight, which returned above)
        if b.seen_about.is_none() && !m.goals.pursuing() && !guard {
            calm(m, &mut b, &mut npc, graph, game, patrols, everyone, squad_brain, true, dt);
            m.brain = Some(b);
            return;
        }
        // (REPOSITION's and PURSUE's contact: the target the pick gave up, the event's, which no target replaces)
        let foe = match m.goals.chasing() {
            Some(w) => goals::Foe::of(m, w, everyone),
            None => foe,
        };
        // the attack goal, drawn with an EVT_ENEMY_SEEN queued and nothing over it (not under the stuck handling's ATTACK_GUARD
        // with none queued, which stands its time out with no target: #547's review)
        if m.goals.attack.is_none() && !m.goals.pursuing() && b.seen_about.is_some() {
            // (the fight begins, or its attack goal is drawn again after ATTACK_COVER ended: the walk
            // it had given up, the attack goal's start resetting the route, FUN_0002e490; the patrol
            // is started again, from the point nearest it, once it's over)
            if log && (b.walking(m) || m.router.walking()) {
                println!("t={:.2} brain {}: stops: {known} contact{}", m.sim_time, b.label, if known == 1 { "" } else { "s" });
            }
            m.goals.calm_over();
            if let Some(g) = graph.as_deref_mut() {
                routes::stop(m, g);
            }
            let u = m.random(1_000_000) as f32 / 1_000_000.0;
            // (EVT_ENEMY_SEEN's quick goals as the goal machine takes it, FUN_0003b580: QG_RESET_CAUTIOUS_IDLE_TIMER, the
            // 4 s of the perception's 0.25 more, #389)
            if game.personality_entry(b.personality, goals::EVT_ENEMY_SEEN).is_some_and(|e| e.has_quick(personality::QG_CAUTIOUS)) {
                m.sensor.cautious_start();
            }
            // (a goal whose start refuses is struck out and the draw made again, FUN_00054bc0:
            // ATTACK_COVER's pick and DEBUG1's start, play_cover.rs; ATTACK_VARY's at its home area's
            // edge with the target outward, FUN_00024080 at 0x2cac2, #385)
            let edge = foe.is_some_and(|f| b.leash.at_edge(m.position, f.at));
            let goal = goals::draw_attack(game, b.personality, u, |goal| {
                (cover::runs(goal) && !cover::start(&mut b.cover, m, graph.as_deref_mut(), goal, &ctx)) || (goal == goals::GOAL_ATTACK_VARY && edge)
            }).unwrap_or(0);
            if log {
                println!("t={:.2} brain {}: its attack goal {goal} (personality h_{:08x}'s EVT_ENEMY_SEEN){}", m.sim_time, b.label, b.personality,
                         if cover::runs(goal) { ": the cover goals (play_cover.rs)" }
                         else if goal == special_goals::GOAL_ATTACK_MOLOTOV && special_goals::has_molotov_skill(m) { ": runs at its target (play_special_goals.rs)" }
                         else if goals::approaches(goal).is_some() { ": approaches beyond its stand-off" } else { ": stands" });
            }
            m.goals.attack = Some(goal);
        }
        // (the attack goal as it stands now: the fallback's draw may have started ATTACK_COVER)
        let goal = m.goals.attack.unwrap_or(0);
        let mut frame = None;
        // (a walk that fires at its target as it goes, #385: the cover goal's walk to its point and
        // back, ATTACK_VARY's moves)
        let mut walk_fire = None;
        // (the cover goal ran this frame: the attack check's burst gate takes its cover branch)
        let mut in_cover = false;
        let moves = match foe.filter(|_| !guard) {
            Some(f) => {
                let (standoff, near) = (goals::standoff(m, game), goals::near_bound(m, game));
                let turn = if cover::runs(goal) { cover::fight(&mut b.cover, m, graph.as_deref_mut(), goal, &ctx, dt) } else { cover::Turn::Vary };
                // (a cover grenadier's push of GOAL_THROW_GRENADE from its walk, its state 7 or 8: the goal
                // runs from the next frame, the cover goal under it paused, play_throw.rs `push`. The walk's
                // sets brain+0x534 bit 8 only when the start accepted it (0x31308-0x3132d), so it asks
                // again each frame until then)
                if let Some(reset) = b.cover.throw_asked.take() {
                    let started = throw::push(m, &mut b.cover, graph.as_deref_mut(), kits, Some(f), Some(&ctx), everyone, &b.label, reset);
                    if started && !reset {
                        b.cover.thrown_on_walk();
                    }
                }
                match turn {
                    cover::Turn::Walked(fire) => {
                        in_cover = true;
                        walk_fire = fire;
                        true
                    }
                    cover::Turn::Stand(f) => {
                        in_cover = true;
                        frame = Some(f);
                        false
                    }
                    // (ATTACK_COVER over: its attack goal drawn again next frame, as EVT_ENEMY_SEEN
                    // keeps posting while an enemy is known; a cover goal EVT_TGT_TOO_CLOSE drew takes
                    // its event with it, FUN_000230d0)
                    cover::Turn::Over => {
                        m.goals.fallback.goal_over(goal);
                        m.goals.attack = None;
                        false
                    }
                    // (ATTACK_VARY, or DEBUG1's ATTACK_VARY half: its approach, and its behaviours past
                    // it, play_vary.rs)
                    cover::Turn::Vary => {
                        let vx = vary::ctx(m, game, b.personality, target.is_some(), &f, &b.label);
                        match goals::fight(m, graph.as_deref_mut(), goal, f, &b.leash, standoff, near, &b.label, &vx, dt) {
                            goals::Act::Walks => true,
                            goals::Act::WalksFiring(w) => {
                                walk_fire = Some(w);
                                true
                            }
                            goals::Act::Stands => false,
                            goals::Act::Frame(f) => {
                                frame = Some(f);
                                false
                            }
                            // (the attack goal failed, #385: its end, DEBUG1's letting the cover point
                            // go, and EVT_ENEMY_SEEN's entry drawn again next frame)
                            goals::Act::Failed => {
                                cover::end(&mut b.cover, m, graph.as_deref_mut());
                                m.goals.redraw_attack();
                                false
                            }
                        }
                    }
                }
            }
            None => false,
        };
        // (FUN_00024950's cover branch, the cover goal's attack check getting as far as its burst
        // gate: the fire timer at the type's h_03a79b6a, the pause stopped; it fires: play_vary.rs `fires`, whose
        // GUARD rule answers first for a squad brain in GUARD)
        if in_cover && (walk_fire.is_some_and(|w| w.fire) || frame.is_some_and(|f| f.fire)) {
            if let Some(t) = target {
                vary::fires(m, game, vary::Ask::cover(goal), t, dt, &b.label);
            }
        }
        if moves {
            match walk_fire {
                // (a walk that fires, #385: the look on its target, or as it faces on the walk back from
                // a peek; the target within the attack check's angle of the look, FUN_0004dc10, and the
                // fire timer running for ATTACK_VARY's: the drive keeps the aim and fire, `Drive::fire`)
                Some(w) => {
                    if w.look.xz().length_squared() > 1e-6 {
                        npc.face = (-w.look.x).atan2(-w.look.z);
                    }
                    m.npc = Some(npc);
                    let at = target.filter(|t| w.fire && vary::within(w.look, m.position, *t, w.angle));
                    testtools::npc_ai(m, at, None);
                    m.aim = true;
                    aim(m, at, accuracy);
                }
                // (the approach, the pursuit, the cover goal's dash, the Molotov Mutant's run: no fire, the
                // gun raised, the aim the way it goes; not while a skill's motion holds it, #374: see
                // play.rs's NPC walk)
                None => {
                    npc.face = m.yaw;
                    m.npc = Some(npc);
                    testtools::npc_ai(m, None, None);
                    m.aim = !skills::holds_still(m);
                }
            }
            m.brain = Some(b);
            return;
        }
        goals::stand(m);
        let toward = target.or(b.target.and_then(|w| m.sensor.contact(w)).map(|c| c.last));
        // (the cover goal's look, brain+0x488: its point's facing, the enemy it holds against)
        match frame.and_then(|f| f.look).filter(|l| l.xz().length_squared() > 1e-6) {
            Some(l) => npc.face = (-l.x).atan2(-l.z),
            None => {
                if let Some(p) = toward {
                    let to = p - m.position;
                    npc.face = (-to.x).atan2(-to.z);
                }
            }
        }
        m.npc = Some(npc);
        // (the cover goal fires where its state does, FUN_00024f80; ATTACK_VARY's frame while its fire
        // timer runs, play_vary.rs; #569: any other goal that stands asks the burst gate here, the stuck
        // handling's ATTACK_GUARD, GOAL_ATTACK past its approach and GUARD_CROUCH firing always within 60 m)
        let fire = match frame {
            Some(f) => target.filter(|_| f.fire),
            None => {
                let stands = if guard { goals::GOAL_ATTACK_GUARD } else { goal };
                vary::gated(m, game, vary::Ask::goal(stands), target, dt, &b.label).0
            }
        };
        testtools::npc_ai(m, fire, None);
        if let Some(f) = frame {
            // (its crouch, brain+0x3cc, and the dodge it sent: the motion goal plays it, unless a
            // hit reaction plays, when it's dropped and logged)
            m.crouch_wanted = f.crouch;
            if let Some(mt) = f.dodge {
                if enemies::reacting(m) {
                    cover::dodge_dropped(m, &b.label, mt);
                } else {
                    enemies::drive(m, mt, None, true);
                }
            }
        }
        // the gun stays raised while it knows the enemy (the attack goal's ready pose); the miss is drawn for a shot alone
        // (FUN_00024c00 comes after the gate in FUN_00024f80: none in a pause, #569)
        m.aim = true;
        aim(m, fire, accuracy);
        m.brain = Some(b);
        return;
    }
    // (the fight over: `fight_ended`, which the walk home (PATH_TOWARD_HOME, the early call above skips it) held off until now)
    fight_ended(m, &mut b.cover, graph.as_deref_mut(), &b.label);
    calm(m, &mut b, &mut npc, graph, game, patrols, everyone, squad_brain, false, dt);
    m.brain = Some(b);
}

/// The goals under the fight for `m`'s brain `b` (`think`; `npc` its NPC stand-in's settings, `graph` the level's points,
/// `patrols` its patrol points, `everyone` the frame's characters, `squad_brain` brain+0x3c4 bit 8): with no contact known (the
/// fight over), the goals over GOAL_ATTACK_GUARD on a turret, that goal, and BF_TEST_MOVE_BACK's walk; then, and with
/// `contacts` known but no fight's event queued (#547: the target pick has given its target up and holds none, and no
/// REPOSITION or PURSUE runs; those goals ran in the fight's branch already), the walk home (EVT_RETURN_HOME, 1.5) or the
/// base goal (EVT_BASE, 1): the heap's front the goal machine takes (FUN_0003abe0 at 0x3b37d), whatever contacts it knows,
/// until the pick posts an EVT_ENEMY_SEEN again. Its gun comes down (`npc_ai` with nothing to fire at).
#[allow(clippy::too_many_arguments)]
fn calm(m: &mut Player, b: &mut Brain, npc: &mut testtools::Npc, graph: Option<&mut bf_viewer::bf::nav::Graph>, game: &Game, patrols: &[PatrolPoint],
        everyone: &[follow::Lead], squad_brain: bool, contacts: bool, dt: f32) {
    let mut graph = graph;
    let log = log_on();
    if !contacts {
        // the goals run over GOAL_ATTACK_GUARD on a turret (#540's review; play_restart.rs, as over the attack goal above), while
        // its AI holds a turret (`turret_contacts::holds`; the calm goals take no push of their own here): a near miss's EVT_SHOT_AT
        // (20.15, over the goal's 18.5; `default`'s GOAL_DODGE 1 : NOOP 9) is taken at this step, not left for the next fight, and
        // a hit reaction stands the goal aside. The goal's end as one is pushed (FUN_0003b750 at 0x3b7ad; the calm goals' walk
        // given up, as the goal's start has it, `turret_goal`), and its start again when it's over (FUN_000377b0 at 0x37d85):
        // the goal takes up where it stood
        if turret_contacts::holds(m) {
            let takes = !cover::takes(&b.cover, personality::EVT_SHOT_AT);
            if let restart::Out::Runs { pushed, dodge } = restart::run(m, game, b.personality, takes, pushed_over(m, "its calm goal"), &b.label) {
                if pushed {
                    m.goals.calm_over();
                    m.router.stop = None;
                    cover::end(&mut b.cover, m, graph.as_deref_mut());
                }
                vary::stand_keeping_dodge(m, goals::stand);
                if let Some(mt) = dodge.filter(|_| !enemies::reacting(m)) {
                    enemies::drive(m, mt, None, true);
                }
                // (no attack check under it: no fire; the gun stays up while the goal holds, the look where the goal left it)
                let look = turret_contacts::look(m);
                npc.face = look.unwrap_or(m.yaw);
                m.npc = Some(*npc);
                testtools::npc_ai(m, None, None);
                m.aim = look.is_some();
                return;
            }
        }
        // GOAL_ATTACK_GUARD on a turret (#540): over the calm goals (the walk home's 1.5, the base goal's 1)
        if turret_goal(m, b.personality, &mut b.cover, npc, graph.as_deref_mut(), game, squad_brain, &b.label, dt) {
            return;
        }
        // GOAL_MOVE_BACK from BF_TEST_MOVE_BACK with no fight on (play_fallback.rs): its walk, no target
        if m.goals.fallback.walk.is_some() {
            if let fallback::Out::Walking { .. } = fallback::run(m, graph.as_deref_mut(), game, b.personality, None, everyone, &b.label, None, dt) {
                npc.face = m.yaw;
                m.npc = Some(*npc);
                testtools::npc_ai(m, None, None);
                return;
            }
        }
    }
    // calm: firing at nothing, facing the way it is
    npc.face = m.yaw;
    m.npc = Some(*npc);
    testtools::npc_ai(m, None, None);
    // (no level points: nothing to walk, never for a level's character)
    let Some(g) = graph else {
        goals::stand(m);
        return;
    };
    let home = b.home_node(m, g);
    // home first (EVT_RETURN_HOME, pri 1.5 over EVT_BASE's 1)
    if b.go_home {
        let status = home.map_or(goals::Status::Refused, |h| goals::home(m, g, h, b.home_mode, &mut b.home_refused, &b.label, "GOAL_RETURN_HOME", dt));
        if status != goals::Status::Running {
            b.go_home = false;
            goals::stand(m);
            if status == goals::Status::Done {
                // (at home its leash holds, 0x3472a)
                b.leash.on = true;
            }
            // (a walk given up at locomotion 1, not a refusal: the stick at 0.01 never gets it home, so the game's goal never ends
            // and the base goal under it, GOAL_IDLE_VARY, never runs: #620; a patrol goes on as before #620, #336's give-up)
            b.home_stands = status == goals::Status::Refused && home.is_some() && !b.home_refused;
            if log {
                let here = m.position + Vec3::Y * GROUND;
                let off = b.home.map_or(0.0, |h| h.xz().distance(here.xz()));
                match status {
                    goals::Status::Done => println!("t={:.2} brain {}: home at ({:.1}, {:.1}), {off:.1} m off its home's place", m.sim_time, b.label, here.x, here.z),
                    _ => println!("t={:.2} brain {}: {} {off:.1} m short of home, at ({:.1}, {:.1}): stays there{}", m.sim_time, b.label,
                                  if b.home_mode <= 1 { "creeps (locomotion 1)" } else { "no walk home" }, here.x, here.z,
                                  if b.home_stands { ", its goal never ends: GOAL_IDLE_VARY doesn't run" } else { "" }),
                }
            }
        }
        return;
    }
    // the base goal: drawn once (FUN_00054c40), a refused one struck out (FUN_00054bc0)
    if b.base.is_none() {
        let entry = game.personality_entry(b.personality, EVT_BASE);
        let u = m.random(1_000_000) as f32 / 1_000_000.0;
        b.base = entry.and_then(|e| e.draw(u, &b.refused)).or(Some(GOAL_IDLE_VARY));
        if log {
            println!("t={:.2} brain {}: base goal {} (personality h_{:08x}'s EVT_BASE: {:?}, refused {:?})", m.sim_time, b.label, goal_name(b.base),
                     b.personality, entry.map(|e| &e.goals), b.refused);
        }
    }
    // (#810) a deathmatch bot's hunt and roam (play_bot_hunt.rs): Reloaded's own base goal for a bot, in the place of the one
    // drawn once it has been calm for 3 s; the drawn one runs meanwhile, and again while there's no one to hunt and no start
    // point to roam to
    if b.bot {
        match bot_hunt::update(m, g, everyone, &b.label, dt) {
            bot_hunt::Out::Base => {}
            bot_hunt::Out::Hunts => {
                // (GOAL_PURSUE's gun raised, FUN_0002c730; not while a skill's motion holds it, #374, as the fight's walks)
                m.aim = !skills::holds_still(m);
                return;
            }
            bot_hunt::Out::Roams => return,
        }
    }
    if b.base == Some(GOAL_PATROL) {
        if m.goals.chain.is_none() && !goals::patrol_start(m, g, patrols, &b.label) {
            // refused: struck out, the draw again next frame
            b.refused.push(GOAL_PATROL);
            b.base = None;
            goals::stand(m);
            return;
        }
        if !goals::patrol(m, g, patrols, &b.label, dt) {
            goals::stand(m);
        }
    } else if b.base == Some(GOAL_IDLE_VARY) && !b.home_stands {
        // GOAL_IDLE_VARY (#620, play_idle_vary.rs): its draws of a pause, a crouch, a walk or the walk home, which the idle
        // MOTION pick and the posture turn into the look-around, the crouch and the walks (play_idle_pick.rs). Not under a spawn's
        // walk home at locomotion 1 that was given up (`home_stands`): that goal never ends, so the character stands. A
        // deathmatch bot's has no 60 s lock (#810, the product owner's call)
        idle_vary::update(m, g, game, b.personality, &mut b.leash, home, &mut b.home_refused, !b.bot, &b.label, dt);
    } else {
        goals::stand(m);
    }
}

/// The goal a goal pushed over `m`'s brain goes over, for play_restart.rs's log: its GOAL_ATTACK_GUARD on a turret while that
/// goal runs (#540), else `other` (its attack goal in a fight, its calm goals out of one).
pub(super) fn pushed_over(m: &Player, other: &'static str) -> &'static str {
    if turret_contacts::goal_priority(m).is_some() { "its ATTACK_GUARD on a turret" } else { other }
}

/// GOAL_ATTACK_GUARD on a turret for `m`'s brain this frame (#540, play_turret_contacts.rs `think`: EVT_TURRET's goal, its
/// start, update and end; `personality` the brain's, `cover` its cover goals' state, `squad_brain` brain+0x3c4 bit 8, which
/// spares a squad type the reach test, `label` its name for the log): true while it runs, when it has the frame. Its start
/// ends the goal it is pushed over as an event's push does (FUN_0003b750) and as PATH_TOWARD_HOME's start has it here: the
/// attack goal's cover point let go and its route reset (`cover::end`), its approach and pursuit to start again after it
/// (`Goals::fight_paused`); the calm goals' walk given up, the patrol taken up again from the point nearest it after
/// (`Goals::calm_over`). Each frame it stands (FUN_0004d970 mode 1), turned the look's way, the gun up, and fires at the
/// turret's sphere centre when the attack check passes, with no miss (FUN_00024f80 at 0x253e5-0x25447: no `aim`).
#[allow(clippy::too_many_arguments)]
fn turret_goal(m: &mut Player, personality: u32, cover: &mut cover::Cover, npc: &mut testtools::Npc, graph: Option<&mut bf_viewer::bf::nav::Graph>,
               game: &Game, squad_brain: bool, label: &str, dt: f32) -> bool {
    let Some(act) = turret_contacts::think(m, personality, game, squad_brain, Some(label), dt) else { return false };
    if act.started {
        m.goals.calm_over();
        m.goals.fight_paused();
        m.router.stop = None;
        cover::end(cover, m, graph);
    }
    goals::stand(m);
    npc.face = act.yaw;
    m.npc = Some(*npc);
    testtools::npc_ai(m, act.fire, None);
    m.aim = true;
    true
}

/// The fight is over for `m` (no contact left; `label` its brain's name for the log): the attack goal's and the pursuit's
/// state dropped, the route reset and the cover point let go, once (nothing to do without an attack goal drawn, a fight held
/// after its attack goal was erased, `Goals::fight_held`: under GOAL_ALERT, #389, or by a deathmatch bot's close-in, #914;
/// or a REPOSITION or PURSUE running or set aside: its event is about the contact gone, and the goal ends with it, #547's
/// review). Its goals' ends reset the route (FUN_0002e7b0, the attack goals', 0x28e70 PURSUE's, 0x2f900 ATTACK_COVER's and
/// 0x36b50 DEBUG1's, which unclaim the cover point). A bot's close-in goes first, whatever else there is (play_bot_close.rs
/// `fight_over`: its walk ended and logged, its count dropped; nothing for any other brain).
fn fight_ended(m: &mut Player, cover: &mut cover::Cover, mut g: Option<&mut bf_viewer::bf::nav::Graph>, label: &str) {
    bot_close::fight_over(m, g.as_deref_mut(), label);
    if m.goals.attack.is_none() && !m.goals.fight_held && m.goals.chase_event().is_none() {
        return;
    }
    m.goals.fight_over();
    m.router.stop = None;
    cover::end(cover, m, g.as_deref_mut());
    if let Some(g) = g {
        routes::stop(m, g);
    }
}

/// What the cover goals see of `m`'s fight this frame (play_cover.rs `Ctx`; from its brain: its
/// name, home area, target and whether it follows): its own node position (the hips,
/// play_missile.rs `root_point`), its target and contacts (where each is now and its point for the
/// sight ray, from `everyone`; its node position, from `profiles`; where it was last seen, its
/// entry's +0x3c; and whether seen
/// now: its contact entry's +0x80 bits 5 and 3, the demo's sight having the ray in it), its home
/// area, its type (a squad type's, brain+0x3c4 bit 8) and motions (type+0x1a8 bits 8, 13, 10 and 11
/// from its MOTION table, FUN_00130c50: MT_CROUCH, MT_CROUCH_WALK, MT_DODGE_LEFT / _RIGHT,
/// MT_DODGE_SHORT_*), its hit points' share, its gun's reach, and FUN_00036970's verdict on its
/// target (`cover::outnumbered`, from `profiles`).
#[allow(clippy::too_many_arguments)]
fn cover_ctx<'a>(m: &Player, label: &'a str, leash: &'a goals::Leash, target: Option<Who>, follows: bool, game: &Game, everyone: &[follow::Lead],
                 profiles: &[cover::Profile]) -> cover::Ctx<'a> {
    let at = |w: Who| everyone.iter().find(|l| l.who == w).map(|l| (l.at, l.head));
    // (every character's hips, the aim's too, come from the one list: the frame's `Seen::hips`,
    // `missile::root_point`, which `cover::profiles` takes them from)
    let hips = |w: Who| profiles.iter().find(|p| p.who == w).map(|p| p.hips);
    let contacts: Vec<cover::Contact> = m.sensor.contacts.iter().filter_map(|c| {
        let (now, head) = at(c.who)?;
        Some(cover::Contact { who: c.who, at: now, hips: hips(c.who).unwrap_or(now), head, last: c.last, seen: c.unseen == 0.0 })
    }).collect();
    let mark = target.and_then(|w| contacts.iter().find(|c| c.who == w).copied());
    let t = game.character_type(m.kind);
    let has = |mt: i64| enemies::has_motion(game, t, mt);
    let seen: Vec<(Who, f32)> = m.sensor.each().collect();
    let (outnumbered, numbers) = cover::outnumbered(m, target, profiles, &seen);
    cover::Ctx {
        label,
        hips: hips(m.who()).unwrap_or_else(|| missile::root_point(m)),
        target: mark,
        contacts,
        leash,
        squad_type: t.is_some_and(|t| t.player_type),
        squad_record: follows,
        crouches: has(enemies::MT_CROUCH),
        crouch_walks: has(enemies::MT_CROUCH_WALK),
        dodges: has(cover::MT_DODGE_LEFT) || has(cover::MT_DODGE_RIGHT),
        short_dodges: has(cover::MT_DODGE_SHORT_LEFT) || has(cover::MT_DODGE_SHORT_RIGHT),
        hp_share: if m.max_health > 0.0 { (m.health * 100.0 / m.max_health) as i32 } else { 100 },
        reach: hide::test_reach(m).unwrap_or_else(|| m.loaded.as_ref().and_then(|l| l.weapons.get(m.weapon)).map_or(ai_range(m), |w| reticle::reach(m, &w.def))),
        outnumbered,
        numbers,
        grenadier: m.goals.throw.grenadier,
    }
}

impl Brain {
    /// Whether its walk is under way (the drive it set: play_enemies.rs).
    fn walking(&self, m: &Player) -> bool {
        m.enemy.drive.is_some()
    }

    /// Its home's world point in the level's graph (found once): the home-point's or the
    /// h_131de144 point's node by name, else the copy's own world point (char+0x24c, FUN_00018510
    /// taking it as the home with FUN_0014f7a0's pick: `OwnPoint`, kept since the spawn). The leash's
    /// home object (FUN_00023630) is that point.
    fn home_node(&mut self, m: &Player, g: &bf_viewer::bf::nav::Graph) -> Option<u32> {
        if self.home_gone {
            return None;
        }
        if self.home_node.is_none() {
            self.home_node = if self.home_name != 0 { g.find(self.home_name) } else { m.router.own.point };
            self.leash.at = self.home_node.map(|p| g.nodes[p as usize].at);
        }
        self.home_node
    }

    /// GOAL_HOME_POINT_SET's start (0x36cd0, play_ai_triggers.rs `home_set`; #655): the world point `point` (its name, `at`
    /// where it is: None for one not on the level, a null home) becomes its home (brain+0x1ec), found in the level's
    /// graph `g` when there is one (else by `home_node` at its next step), and the leash goes on round it with the
    /// radii max(`timeout`, 4) when the timeout is over 0, its old ones else. The walk home's mode and its refusal
    /// (brain+0x3c4 bit 11) stay. The leash as it now is, for the log.
    pub(super) fn home_point_set(&mut self, point: u32, at: Option<Vec3>, timeout: f32, g: Option<&bf_viewer::bf::nav::Graph>) -> goals::Leash {
        self.home_gone = at.is_none();
        self.home_name = if at.is_some() { point } else { 0 };
        self.home_node = at.and(g.and_then(|g| g.find(point)));
        let home = self.home_node.zip(g).map(|(n, g)| g.nodes[n as usize].at).or(at);
        self.home = home;
        ai_triggers::home_set(&mut self.leash, home, timeout);
        self.leash
    }

    /// GOAL_HOME_POINT_CLEAR's start (0x36e40, play_ai_triggers.rs `home_clear`; #655): no home (a walk home has nowhere to
    /// go, the leash holds anywhere: FUN_00023630 with no home), the radii 9999999.
    pub(super) fn home_point_clear(&mut self) {
        self.home_gone = true;
        (self.home, self.home_name, self.home_node) = (None, 0, None);
        ai_triggers::home_clear(&mut self.leash);
    }

    /// The home area's leash (brain+0x1ec's record), which a scripted GOAL_INVESTIGATE's start tests its point with
    /// (FUN_00023630 at 0x328c4: play_ai_triggers.rs `investigate_start`, #655).
    pub(super) fn leash(&self) -> goals::Leash {
        self.leash
    }
}

/// FUN_00024ae0: the accuracy (0-1) from its percent `a` at difficulty `n`: + 0.05 n (halved above
/// 0), within half and one and a half of a / 100, at most 1. A character of a squad a player
/// controls (`players`: the world's +0xbec object's vtable +0x7c, 0x8d9f0, counts the players
/// whose squad it is) takes a / 100 as it is: the marines following Tex. (Also play_bots.rs's log
/// of a deathmatch bot's difficulty, #809, and the tests of its levels.)
pub(super) fn accuracy_at(a: f32, n: i64, players: bool) -> f32 {
    let a = a * 0.01;
    if players {
        return a;
    }
    let d = n as f32 * ACCURACY_STEP;
    let d = if d > 0.0 { d * 0.5 } else { d };
    (a + d).max(a * 0.5).min(a * 1.5).min(1.0)
}

/// FUN_00024c00: the aim of the shots it fires at `target` (the target's hips, its root node's
/// place: FUN_00024f80 gives the gun the vtable +0x40 position, 0x25391, and the miss is added to
/// it) this frame, `ai_fire` having faced it: on the hips with the probability `accuracy`, else off
/// them (see the module notes): the line the miss is turned about, and the distance it shrinks
/// by, run from the shooter's own root node (the delta of two vtable +0x40 positions,
/// `missile::root_point`), and the miss is `up`-ward, so never below the hips. The gun and its
/// shots go to it (`Player::ai_target`).
fn aim(m: &mut Player, target: Option<Vec3>, accuracy: f32) {
    let Some(hips) = target else { return };
    let u = m.random(1_000_000) as f32 / 1_000_000.0;
    if accuracy > u {
        return;
    }
    let line = hips - missile::root_point(m);
    let d = line.length();
    if d < 1e-3 {
        return;
    }
    let turn = (m.random(1_000_000) as f32 / 1_000_000.0 * 2.0 - 1.0) * MISS_ANGLE.to_radians();
    let off = Quat::from_axis_angle(line / d, turn) * Vec3::Y;
    let long = if off.y > MISS_UP { MISS_HIGH } else { MISS_LONG };
    let near = if d < MISS_NEAR { d / MISS_NEAR } else { 1.0 };
    m.ai_target = Some(hips + off * long * near);
}

/// `u` is held by a script (119, its start, a 105 walk: play_script.rs): no brain meanwhile
/// (char+0x834 bit 0), so the walk it had going stops; it takes its goal up again once let go.
pub fn held(u: &mut Player) {
    if u.brain.is_some() {
        stop_walk(u);
    }
}

/// Its walk stops: the drive let go and its walking motion with it (a hit reaction playing stays),
/// the body sliding to a stop (play_enemies.rs `glide`), as the drive does at its goal.
pub(super) fn stop_walk(m: &mut Player) {
    m.enemy.drive = None;
    if m.enemy.motion.is_some_and(|p| !p.once) {
        m.enemy.motion = None;
    }
}

/// A base goal's name for the log.
fn goal_name(g: Option<i64>) -> &'static str {
    match g {
        Some(GOAL_IDLE_VARY) => "GOAL_IDLE_VARY (pauses, crouches, walks: play_idle_vary.rs)",
        Some(GOAL_PATROL) => "GOAL_PATROL",
        Some(GOAL_WINGMAN_FOLLOW) => "GOAL_WINGMAN_FOLLOW",
        Some(1) => "GOAL_IDLE (stands)",
        Some(_) => "a goal the demo doesn't run (stands)",
        None => "none",
    }
}

/// BF_TEST_AIM_HOSTILE=<s>: from that time the controlled character's camera turns onto the
/// nearest living hostile it can see (within 120 m, nothing of the world in between: its chest,
/// else its head over cover) and it aims and fires at it: the takes' aim helper
/// (todo/28-tutorial/notes.md, "Aim helper"), to stage a fight. Run before the character's step
/// (play.rs `update_player`), after the test hooks' input. With a gun that has a scope its aim is
/// the scope's first level, as the other hooks' aim (play.rs `scope_input`, which ran before this
/// and made the aim whether the character is in the scope); `scoped` says the hook went in, so it
/// comes out once no hostile is left in sight, as the aim it held fell before the levels. The
/// player in a hummer's passenger's seat takes it too (#679, play_vehicle_gunners.rs `gunner`),
/// its look past the hummer it rides (`ride_past`: from the front seat it starts inside the cab).
fn aim_hostile(mut player: ResMut<Player>, squad: Res<Squad>, mut scoped: Local<bool>) {
    let Some(from) = std::env::var("BF_TEST_AIM_HOSTILE").ok().and_then(|v| v.parse::<f32>().ok()) else { return };
    let player = &mut *player;
    if player.sim_time < from || player.dead || player.absent || (script::blocks_input(player) && !super::vehicle_gunners::gunner(player)) {
        return;
    }
    let eye = player.position + Vec3::Y * (GROUND + player.height + AI_EYE);
    let own = super::vehicle_gunners::ride_past(player);
    let clear = |p: Vec3| eye.distance(p) < AIM_HELPER_REACH && ray_hit_past(eye, (p - eye).normalize_or_zero(), eye.distance(p) - 0.3, &own).is_none();
    let Some(chest) = squad.0.iter().filter(|u| !u.dead && !u.absent && damage::hostile(player.team, u.team) && u.loaded.is_some())
        .filter_map(|u| [AI_AIM_HEIGHT, AI_EYE].map(|h| u.position + Vec3::Y * (GROUND + u.height + h)).into_iter().find(|&p| clear(p)))
        .min_by(|a, b| eye.distance(*a).total_cmp(&eye.distance(*b))) else {
        player.fire = false;
        if std::mem::take(&mut *scoped) && player.scope_level > 0 {
            player.leave_scope();
            player.aim = false;
        }
        return;
    };
    // turn the camera until the crosshair's ray (play.rs `aim_ray`) passes through the chest: a
    // few steps of the angle between them
    for _ in 0..4 {
        let (cam, dir) = aim_ray(player);
        let want = (chest - cam).normalize_or_zero();
        let yaw = |v: Vec3| (-v.x).atan2(-v.z);
        let pitch = |v: Vec3| v.y.clamp(-1.0, 1.0).asin();
        player.cam_yaw = wrap_angle(player.cam_yaw + wrap_angle(yaw(want) - yaw(dir)));
        player.cam_pitch = (player.cam_pitch + pitch(want) - pitch(dir)).clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT);
    }
    player.aim = true;
    player.fire = true;
    if player.scope_level == 0 && scope_levels(player) > 0 {
        player.scope_level = 1;
        *scoped = true;
    }
}

/// How far the aim helper looks for a hostile (m): beyond any of the tutorial's fights.
const AIM_HELPER_REACH: f32 = 120.0;

#[cfg(test)]
mod tests {
    use bf_viewer::bf::triggers::ScriptedGoal;

    use super::*;

    /// A character of the sight list standing at (`x`, `z`) on the test floor, whose floor is
    /// GROUND: hips 1 m up, head node 1.9 m, an enemy of the squad, a solid body.
    fn body(i: usize, x: f32, z: f32) -> Seen {
        let feet = Vec3::new(x, GROUND, z);
        Seen { who: Who::Squad(i), team: 1, hips: feet + Vec3::Y, head: feet + Vec3::Y * 1.9, feet, parts: default(), solid: true, quick: false, raising: false, target: true,
               alive: true, visibility: 1.0, stealth: 2.6 }
    }

    /// `default`'s priorities of the two events the scripted-exit tests need (personality.xml: EVT_BASE 3 at 1, EVT_ENEMY_SEEN 4 at 18).
    fn seen_table(event: i64) -> Option<f32> {
        match event {
            3 => Some(1.0),
            4 => Some(18.0),
            _ => None,
        }
    }

    /// #450's review: a scripted goal whose exit event is EVT_ENEMY_SEEN (4 at 18 in `default`: 21 of the campaign's 83 exit
    /// events), pushed while the brain knows nobody, ends the frame the target pick posts one about a contact (#547: `pick`,
    /// `Brain::seen_about`; a contact known but not picked queues none). The heap its exit reads follows the brain's posts
    /// through the head of the step (`script_step`), as the game's handler queues events whatever goal runs and a locked goal
    /// only keeps the goal machine from taking them; with the summary frozen at the push the goal would run on.
    #[test]
    fn a_scripted_goal_on_enemy_seen_ends_when_a_contact_comes() {
        let dt = 1.0 / 15.0;
        let mut m = Player::new(3);
        let mut b = Brain::bare(false);
        ai_triggers::push_started(&mut m, ScriptedGoal { goal: 115, timeout: -1.0, exit_event: 4, filter: event_filter::FILTER_AT_LEAST, ..Default::default() });
        assert!(script_step(&mut m, &mut b, None, &[], &seen_table, false, ai_triggers::Target::default(), dt).is_some(), "it knows nobody: the heap's front is the base goal's 1, under 18");
        assert!(script_step(&mut m, &mut b, None, &[], &seen_table, false, ai_triggers::Target::default(), dt).is_some(), "and the next frame");
        assert!(m.sensor.told(Who::Squad(1), Vec3::ZERO), "a contact comes after the push");
        assert!(script_step(&mut m, &mut b, None, &[], &seen_table, false, ai_triggers::Target::default(), dt).is_some(), "told of, its lines not seen clear: no EVT_ENEMY_SEEN queued");
        b.seen_about = Some(Who::Squad(1));
        assert!(script_step(&mut m, &mut b, None, &[], &seen_table, false, ai_triggers::Target::default(), dt).is_none(), "the pick's EVT_ENEMY_SEEN, 18, is in the heap: the exit is reached and the goal ends");
        assert!(m.goals.script.name().is_none(), "its record is popped");
    }

    /// The summary of the rest of a brain's heap is taken at the head of every step, so it follows the target pick's posts of a
    /// brain that takes an early return (a follower's wingman goal) too (#547): EVT_ENEMY_SEEN while one is queued
    /// (`Brain::seen_about`), not for a contact merely known; the given-up target's EVT_SHOT_BLOCKAGE (`Brain::lost`, at
    /// `default`'s 17.4) once that is deleted; the base goal's alone with neither.
    #[test]
    fn the_heap_is_noted_at_the_head_of_every_step() {
        let mut m = Player::new(2);
        let mut b = Brain::bare(true);
        let heap = |m: &Player| event_filter::heap(m, &seen_table);
        note_heap(&mut m, &mut b, None, false);
        assert_eq!(heap(&m).front(), Some(1.0));
        assert!(m.sensor.told(Who::Squad(1), Vec3::ZERO));
        note_heap(&mut m, &mut b, None, false);
        assert_eq!(heap(&m).front(), Some(1.0), "a contact known, none picked: nothing of the fight queued");
        b.seen_about = Some(Who::Squad(1));
        note_heap(&mut m, &mut b, None, false);
        assert_eq!(heap(&m).front(), Some(18.0), "a follower whose pick posted EVT_ENEMY_SEEN holds it");
        (b.seen_about, b.lost) = (None, Some((goals::EVT_SHOT_BLOCKAGE, Who::Squad(1))));
        note_heap(&mut m, &mut b, None, false);
        assert_eq!(heap(&m).front(), Some(17.4), "given up: its EVT_SHOT_BLOCKAGE waits to be drawn");
        b.lost = None;
        note_heap(&mut m, &mut b, None, false);
        assert_eq!(heap(&m).front(), Some(1.0));
    }

    /// #175: the scan takes as targets only the teams the table (0x3ffd80) makes hostile to the
    /// scanner's: the squad (0) sees the Shrike (1), PC_NO_TEAM (7) and HOSTILE (8), not a neutral
    /// (2) or its own side; a neutral sees none of them; two of PC_NO_TEAM see each other
    /// (hostile to itself).
    #[test]
    fn scan_by_the_team_table() {
        let seen_by = |team: u8, others: &[u8]| {
            let mut m = Player::new(0);
            m.team = team;
            let sight: Vec<Seen> = std::iter::once(team).chain(others.iter().copied()).enumerate().map(|(i, t)| Seen {
                team: t,
                ..body(i, 0.0, -(1.5 * i as f32))
            }).collect();
            m.sensor.scan(&m, 0, &sight).into_iter().map(|(i, _)| sight[i].team).collect::<Vec<u8>>()
        };
        assert_eq!(seen_by(0, &[0, 1, 2, 7, 8, 9]), vec![1, 7, 8]);
        assert_eq!(seen_by(2, &[0, 1, 2]), Vec::<u8>::new());
        assert_eq!(seen_by(1, &[0, 1, 2]), vec![0]);
        assert_eq!(seen_by(7, &[7]), vec![7]);
    }

    /// #928: a deathmatch bot's sense step reads the world's pair table and casts nothing (`Sensor::scan_by`,
    /// `Sensor::lines_by`; play_pair_table.rs). Two of PC_NO_TEAM 6 m apart on the flat test floor, the ray between
    /// them clear: with no table the scan sees the other. With the pair's ray bit 0 and no muzzle bit set (a new
    /// entry, untested: FUN_00056d50) it sees nobody, and the other, a contact, has its ray blocked and its muzzle
    /// line `Why::Untested`; with the ray bit set and the muzzle bit saying clear it is seen, its ray clear and its line
    /// the pair's bit, BF_TEST_MUZZLE_CUT's cut over it. From the pair's second end (a bot is either, by the ids' order:
    /// #928's review) it reads the same ray bit and its own direction's bit 2, not the other's bit 1. A pair whose ray a
    /// later test found blocked keeps its muzzle bits (FUN_00057570 runs only on a clear ray): nobody seen, the ray
    /// blocked, the muzzle line the bit kept. Out of reach (FUN_0004d140, measured now) the bits count for nothing:
    /// neither seen nor its ray clear.
    #[test]
    fn a_bots_sense_step_reads_its_pairs_bits() {
        let mut m = Player::new(0);
        m.team = 7;
        let at = |z: f32| vec![Seen { team: 7, ..body(0, 0.0, 0.0) }, Seen { team: 7, ..body(1, 0.0, z) }];
        let (me, other) = (Who::Squad(0), Who::Squad(1));
        let (clear, blocked) = (Muzzle::stub(true), Muzzle::stub(false));
        let sight = at(-6.0);
        assert_eq!(m.sensor.scan_by(&m, 0, &sight, None).len(), 1, "no table: the ray is cast, and clear");
        let untested = pair_table::PairTable::stub(me, other, false, None, None);
        assert!(m.sensor.scan_by(&m, 0, &sight, Some(&untested)).is_empty(), "an untested pair's ray bit is 0: nobody seen");
        assert!(m.sensor.remember(other, sight[1].hips));
        let l = m.sensor.lines_by(&m, 0, &sight, &[], false, Some(&untested));
        assert_eq!(l.len(), 1, "the contact is looked at");
        assert!(l[0].reach && !l[0].ray, "in reach, the pair's ray bit 0");
        assert_eq!(l[0].fresh, Some(Muzzle { clear: false, why: Why::Untested }), "no test has set its muzzle bit: blocked");
        let tested = pair_table::PairTable::stub(me, other, true, Some(clear), Some(blocked));
        let seen = m.sensor.scan_by(&m, 0, &sight, Some(&tested));
        assert_eq!(seen.iter().map(|&(i, _)| i).collect::<Vec<_>>(), vec![1], "the ray bit set: seen");
        let l = m.sensor.lines_by(&m, 0, &sight, &seen, false, Some(&tested));
        assert!(l[0].ray, "the ray is the pair's bit");
        assert_eq!(l[0].fresh, Some(clear), "the muzzle line is the pair's bit for its own direction, bit 1 from the first end");
        m.sensor.cut = true;
        assert_eq!(m.sensor.lines_by(&m, 0, &sight, &seen, false, Some(&tested))[0].fresh, Some(Muzzle { clear: false, why: Why::Cut }), "the staging's cut over it");
        m.sensor.cut = false;
        // (the bot the pair's second end: the ray bit the same, its own direction bit 2)
        let second = pair_table::PairTable::stub(other, me, true, Some(blocked), Some(clear));
        let seen2 = m.sensor.scan_by(&m, 0, &sight, Some(&second));
        assert_eq!(seen2.iter().map(|&(i, _)| i).collect::<Vec<_>>(), vec![1], "the second end sees by the pair's ray bit");
        let l = m.sensor.lines_by(&m, 0, &sight, &seen2, false, Some(&second));
        assert!(l[0].ray, "the second end's ray is the pair's bit");
        assert_eq!(l[0].fresh, Some(clear), "the second end's muzzle line is bit 2, not the first's bit 1");
        assert!(m.sensor.scan_by(&m, 0, &sight, Some(&pair_table::PairTable::stub(other, me, false, Some(clear), Some(clear)))).is_empty(),
                "the second end: the ray bit 0, nobody seen");
        // (a later test found the ray blocked: the muzzle bits kept, the ray read blocked)
        let dark = pair_table::PairTable::stub(me, other, false, Some(clear), Some(clear));
        assert!(m.sensor.scan_by(&m, 0, &sight, Some(&dark)).is_empty(), "the ray bit 0: nobody seen");
        let l = m.sensor.lines_by(&m, 0, &sight, &[], false, Some(&dark));
        assert!(l[0].reach && !l[0].ray, "in reach, the ray blocked");
        assert_eq!(l[0].fresh, Some(clear), "the muzzle bit as the last clear ray's test left it");
        let far = at(-30.0);
        assert!(m.sensor.scan_by(&m, 0, &far, Some(&tested)).is_empty(), "out of reach: not seen, whatever the bit");
        let l = m.sensor.lines_by(&m, 0, &far, &[], false, Some(&tested));
        assert!(!l[0].reach && !l[0].ray, "out of reach: the ray isn't clear");
    }

    /// #868's review: a bot's sense step puts its pick in its own profile at once (`sense` -> `cover::retarget`), so a
    /// brain that senses after it on the same list reads it in its threat scores. play_cover.rs
    /// `the_brains_read_each_others_picks_in_their_order`'s three, as deathmatch bots of a squad type whose pairs' lines
    /// are all clear: B and H 40 m apart, S between them 20 m from each, the Ugly's gun all round, B on H and H on S as
    /// the frame starts. B senses first and takes S (H's target isn't B: H 0.30, S 0.33); H, on the same list, reads B
    /// on S and takes S too. On the frame's start's list H takes B (0.45: B's target is H, x1.5), as before #868.
    #[test]
    fn a_bots_sense_step_puts_its_pick_in_the_profiles() {
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        let xs = [-20.0, 20.0, 0.0];
        let sight: Vec<Seen> = xs.iter().enumerate().map(|(i, &x)| Seen { team: 7, ..body(i, x, 0.0) }).collect();
        let (b, h, s) = (sight[0].who, sight[1].who, sight[2].who);
        let pairs = pair_table::PairTable::all_clear(&[b, h, s]);
        // (bot i of the sight list, knowing the other two, identified, and holding `held`)
        let bot_at = |i: usize, held: Who| {
            let mut m = Player::new(i);
            (m.kind, m.team, m.position) = (kind, 7, Vec3::new(xs[i], 0.0, 0.0));
            bot(&mut m, &game, &dm_type(0x1459_01da), format!("bot {i}"));
            for k in (0..3).filter(|&k| k != i) {
                m.sensor.remember(sight[k].who, sight[k].hips);
            }
            for c in &mut m.sensor.contacts {
                c.identified = true;
            }
            if let Some(br) = m.brain.as_mut() {
                (br.target, br.seen_about) = (Some(held), Some(held));
            }
            m
        };
        let start = vec![cover::Profile::stub(b, sight[0].hips, Some(h)), cover::Profile::stub(h, sight[1].hips, Some(s)),
                         cover::Profile::stub(s, sight[2].hips, None)];
        // (the loop's order: B, then H, on one list)
        let mut profiles = start.clone();
        let (mut bm, mut hm) = (bot_at(0, h), bot_at(1, s));
        sense(&mut bm, 0, &sight, &mut profiles, &game, &pairs, dt);
        assert_eq!((target(&bm), profiles[0].target()), (Some(s), Some(s)), "B takes S, and its profile says so at once");
        sense(&mut hm, 1, &sight, &mut profiles, &game, &pairs, dt);
        assert_eq!((target(&hm), profiles[1].target()), (Some(s), Some(s)), "H reads B on S: no x1.5 on B, S's 0.33 wins");
        // (H on the frame's start's list, where B is still on H)
        let mut hm = bot_at(1, s);
        sense(&mut hm, 1, &sight, &mut start.clone(), &game, &pairs, dt);
        assert_eq!(target(&hm), Some(b), "read from the frame's start, H takes B");
    }

    /// #951, the product owner's call: a deathmatch bot remembers whoever hurt it, each of them once, for its next sense step (`hit_by`): not itself,
    /// and nobody for a hurt no character did (lava, a fall). No other brain remembers anyone.
    #[test]
    fn a_bot_remembers_whoever_hurt_it() {
        let game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let mut m = Player::new(0);
        bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
        let me = m.who();
        let (a, b) = (Who::Npc(1, 0), Who::Npc(2, 0));
        for by in [None, Some(me), Some(a), Some(b), Some(a)] {
            hit_by(&mut m, by);
        }
        assert_eq!(m.brain.as_ref().unwrap().hurt_by(), [a, b]);
        let mut m = Player::new(0);
        m.brain = Some(Brain::bare(false));
        hit_by(&mut m, Some(a));
        assert!(m.brain.as_ref().unwrap().hurt_by().is_empty(), "a level character's");
    }

    /// #951, the product owner's call: a bot hurt by an enemy 20 m behind its back knows him at its next sense step, where the scan needs him in its
    /// view for a time first: a contact it has identified, and its target at once while the pair's ray and its muzzle line are clear. With either
    /// cut he is no target, so nothing is fired at the wall, and the hunt is to go after him (`bot_hunt::outrank`). One of its own side, or no
    /// target at all (here a test map's dummy), is nothing to it, and a level character's brain, told of its shooter as before (`attacked`), has still to identify him.
    #[test]
    fn a_hurt_bot_knows_whoever_hurt_it() {
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        // (a bot faces -z: he is behind it)
        let sight = |team: u8, there: bool| vec![Seen { team, ..body(0, 0.0, 0.0) }, Seen { team: 7, target: there, ..body(1, 0.0, 20.0) }];
        let (me, him) = (body(0, 0.0, 0.0).who, body(1, 0.0, 20.0).who);
        let table = |ray: bool, line: bool| pair_table::PairTable::stub(me, him, ray, Some(Muzzle::stub(line)), Some(Muzzle::stub(true)));
        // (is it a bot, does he hurt it, the ray, its line, its side, is he a target; what it knows of him, its target, the hunt's rank)
        let known = Some(true);
        for (is_bot, hurt, ray, line, team, there, contact, takes, rank) in [
            (true, false, true, true, 7, true, None, None, 0.0), (true, true, true, true, 7, true, known, Some(him), 0.0),
            (true, true, false, true, 7, true, known, None, 17.0), (true, true, true, false, 7, true, known, None, 17.0),
            (true, true, true, true, 3, true, known, Some(him), 0.0), (true, true, true, true, 7, false, None, None, 0.0),
            (false, true, true, true, 3, true, Some(false), None, 0.0),
        ] {
            let mut m = Player::new(0);
            (m.kind, m.team, m.position) = (kind, team, Vec3::ZERO);
            bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
            m.brain.as_mut().unwrap().bot = is_bot;
            if hurt {
                hit_by(&mut m, Some(him));
                attacked(&mut m, him, true);
            }
            let sight = sight(team, there);
            let mut profiles = vec![cover::Profile::stub(me, sight[0].hips, None), cover::Profile::stub(him, sight[1].hips, None)];
            sense(&mut m, 0, &sight, &mut profiles, &game, &table(ray, line), dt);
            let what = format!("a bot {is_bot}, hurt {hurt}, ray {ray}, line {line}, side {team}, a target {there}");
            assert_eq!(m.sensor.contact(him).map(|c| c.identified), contact, "{what}");
            assert_eq!((target(&m), bot_hunt::outrank(&m)), (takes, rank), "{what}");
            assert!(m.brain.as_ref().unwrap().hurt_by().is_empty(), "told once: {what}");
        }
        // (its own side: Blue's hurt by Blue)
        let mut m = Player::new(0);
        (m.kind, m.team, m.position) = (kind, 3, Vec3::ZERO);
        bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
        hit_by(&mut m, Some(him));
        let blue = [Seen { team: 3, ..body(0, 0.0, 0.0) }, Seen { team: 3, ..body(1, 0.0, 20.0) }];
        let mut profiles = vec![cover::Profile::stub(me, blue[0].hips, None), cover::Profile::stub(him, blue[1].hips, None)];
        sense(&mut m, 0, &blue, &mut profiles, &game, &table(true, true), dt);
        assert!(m.sensor.contact(him).is_none() && target(&m).is_none() && bot_hunt::outrank(&m) == 0.0, "one of its own side");
    }

    /// #951: hurt while it fights another, a bot leaves the choice to its own pick (0x49a70, the threat of FUN_0004a3a0): one who hurts it from nearer
    /// (within 35 m, x1.1) than its target 40 m off takes it over, with its muzzle line to him cut (`cut`) in the first frame that is clear, and is kept
    /// through a cut of it in the next, as the game keeps a target; one from farther (over 50 m, x0.75) doesn't, and the hunt keeps him for after the fight.
    #[test]
    fn a_bot_hurt_in_a_fight_turns_on_the_greater_threat() {
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        for (z, cut, switches) in [(25.0, false, true), (25.0, true, true), (55.0, false, false)] {
            let sight: Vec<Seen> = [0.0, -40.0, z].iter().enumerate().map(|(i, &z)| Seen { team: 7, ..body(i, 0.0, z) }).collect();
            let (me, foe, him) = (sight[0].who, sight[1].who, sight[2].who);
            let mut m = Player::new(0);
            (m.kind, m.team, m.position) = (kind, 7, Vec3::ZERO);
            bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
            m.sensor.remember(foe, sight[1].hips);
            m.sensor.contacts[0].identified = true;
            let br = m.brain.as_mut().unwrap();
            (br.target, br.seen_about) = (Some(foe), Some(foe));
            hit_by(&mut m, Some(him));
            let mut profiles: Vec<cover::Profile> = sight.iter().map(|s| cover::Profile::stub(s.who, s.hips, None)).collect();
            if cut {
                let past = pair_table::PairTable::stub(me, him, true, Some(Muzzle::stub(false)), Some(Muzzle::stub(true)));
                sense(&mut m, 0, &sight, &mut profiles, &game, &past, 1.0 / 15.0);
                assert_eq!((target(&m), m.sensor.must_see().collect::<Vec<_>>()), (Some(foe), vec![him]), "hurt with its muzzle line cut");
            }
            sense(&mut m, 0, &sight, &mut profiles, &game, &pair_table::PairTable::all_clear(&[me, foe, him]), 1.0 / 15.0);
            assert!(m.sensor.contact(him).is_some_and(|c| c.identified), "known from {z} m");
            assert_eq!(target(&m), Some(if switches { him } else { foe }), "hurt from {z} m, cut {cut}");
            assert_eq!(bot_hunt::outrank(&m), if switches { 0.0 } else { 17.0 }, "hurt from {z} m, cut {cut}");
            let past = pair_table::PairTable::stub(me, him, true, Some(Muzzle::stub(false)), Some(Muzzle::stub(true)));
            sense(&mut m, 0, &sight, &mut profiles, &game, &past, 1.0 / 15.0);
            assert_eq!(target(&m), Some(if switches { him } else { foe }), "hurt from {z} m, cut {cut}: a line cut after it");
        }
    }

    /// #951, Reloaded's own: a bot hurt by someone with one of its lines to him cut takes him, once it has no other target, when it has seen him with its
    /// muzzle line clear LINES_HOLD s in a row. A frame or a few of clear lines, as beside a corner, or him behind its back for longer, leave him to the
    /// hunt, which goes on after him (`bot_hunt::outrank`), and a cut of either line starts the time again. Taken, he is as any other target. Hurt
    /// while it fights another, it is the same once that one is gone. And hurt again with both lines clear, it takes him at once.
    #[test]
    fn a_bot_hurt_past_a_corner_has_to_see_him_first() {
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        let hold = (LINES_HOLD / dt).round() as usize;
        for (in_a_fight, hurt_again) in [(false, false), (true, false), (false, true)] {
            // (the other, 10 m off, is gone from the list as he dies; their pair isn't in the table, so its lines to him are cut)
            let mut sight = vec![Seen { team: 7, ..body(0, 0.0, 0.0) }, Seen { team: 7, ..body(1, 0.0, -20.0) }, Seen { team: 7, ..body(2, 10.0, 0.0) }];
            let (me, him, other) = (sight[0].who, sight[1].who, sight[2].who);
            let mut m = Player::new(0);
            (m.kind, m.team, m.position) = (kind, 7, Vec3::ZERO);
            bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
            if in_a_fight {
                m.sensor.remember(other, sight[2].hips);
                let br = m.brain.as_mut().unwrap();
                (br.target, br.seen_about) = (Some(other), Some(other));
            }
            let step = |m: &mut Player, sight: &[Seen], ray: bool, line: bool| {
                let table = pair_table::PairTable::stub(me, him, ray, Some(Muzzle::stub(line)), Some(Muzzle::stub(true)));
                let mut profiles: Vec<cover::Profile> = sight.iter().map(|s| cover::Profile::stub(s.who, s.hips, None)).collect();
                sense(m, 0, sight, &mut profiles, &game, &table, dt);
                (target(m), bot_hunt::outrank(m))
            };
            hit_by(&mut m, Some(him));
            assert_eq!(step(&mut m, &sight, true, false), (in_a_fight.then_some(other), 17.0), "hurt with its muzzle line cut");
            sight.truncate(2);
            for cut in [(true, false), (false, true), (true, false)] {
                for k in 0..hold - 1 {
                    assert_eq!(step(&mut m, &sight, true, true), (None, 17.0), "in a fight {in_a_fight}: clear frame {k}");
                }
                assert_eq!(step(&mut m, &sight, cut.0, cut.1), (None, 17.0), "in a fight {in_a_fight}: {cut:?}");
            }
            // (it runs on with its back to him)
            m.yaw = std::f32::consts::PI;
            for k in 0..3 * hold {
                assert_eq!(step(&mut m, &sight, true, true), (None, 17.0), "in a fight {in_a_fight}: behind it, frame {k}");
            }
            assert_eq!(m.sensor.must_see().collect::<Vec<_>>(), [him]);
            if hurt_again {
                hit_by(&mut m, Some(him));
                assert_eq!(step(&mut m, &sight, true, true).0, Some(him), "hurt from behind with both lines clear: at once");
            } else {
                m.yaw = 0.0;
                let took = (1..100).find(|_| step(&mut m, &sight, true, true).0 == Some(him));
                assert!(took.is_some_and(|n| n == hold || n == hold + 1), "in a fight {in_a_fight}: taken at frame {took:?} of its sight, {hold} of them {LINES_HOLD} s");
            }
            assert!(m.sensor.must_see().next().is_none(), "as any other target from now on");
        }
    }

    /// #951, Reloaded's own: one who hurts a bot with both its lines to him clear is its target at once, and is let go to the hunt when one of them is cut
    /// before they have been clear LINES_HOLD s, where the attack goal would stand 3.75 s at a corner that was clear for a frame. From then on it has to see
    /// him first. Once they have been clear as long, since or before (`known`: a contact of its, not identified yet), he is as any other target: kept
    /// through a cut, and through a hit of his past one.
    #[test]
    fn a_bot_lets_whoever_hurt_it_go_when_his_lines_are_cut_at_once() {
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        let hold = (LINES_HOLD / dt).round() as usize;
        let sight = vec![Seen { team: 7, ..body(0, 0.0, 0.0) }, Seen { team: 7, ..body(1, 0.0, 20.0) }];
        let (me, him) = (sight[0].who, sight[1].who);
        for (known, clear, cut) in [(false, 1, (true, false)), (false, 1, (false, true)), (false, hold - 1, (true, false)), (false, hold + 1, (true, false)), (true, 1, (true, false))] {
            let mut m = Player::new(0);
            (m.kind, m.team, m.position) = (kind, 7, Vec3::ZERO);
            bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
            let step = |m: &mut Player, (ray, line): (bool, bool)| {
                let table = pair_table::PairTable::stub(me, him, ray, Some(Muzzle::stub(line)), Some(Muzzle::stub(true)));
                let mut profiles: Vec<cover::Profile> = sight.iter().map(|s| cover::Profile::stub(s.who, s.hips, None)).collect();
                sense(m, 0, &sight, &mut profiles, &game, &table, dt);
                (target(m), bot_hunt::outrank(m))
            };
            if known {
                m.sensor.remember(him, sight[1].hips);
                for k in 0..=hold {
                    assert_eq!(step(&mut m, (true, true)), (None, 0.0), "behind it, frame {k}");
                }
            }
            hit_by(&mut m, Some(him));
            for k in 0..clear {
                assert_eq!(step(&mut m, (true, true)), (Some(him), 0.0), "{clear} clear frames, frame {k}");
            }
            if !known && clear < hold {
                assert_eq!(step(&mut m, cut), (None, 17.0), "{clear} clear frames, then {cut:?}: the hunt goes after him");
                assert!(!bot_hunt::hurt(&m), "nobody hurt it in this frame: a look-around goes on");
                assert_eq!(step(&mut m, (true, true)), (None, 17.0), "a clear frame isn't enough any more: he is behind it");
            } else {
                assert_eq!(step(&mut m, cut), (Some(him), 0.0), "{clear} clear frames, then {cut:?}: kept");
                hit_by(&mut m, Some(him));
                assert_eq!(step(&mut m, cut), (Some(him), 0.0), "hurt by its own target past a corner: kept");
            }
        }
    }

    /// #951, Reloaded's own: with no target and its pick held by a stun or a knock-down (`enemies::reaction_playing`; a dodge or a throw holds it by the same
    /// test), a bot hurt with both its lines to him clear keeps that hit till the pick runs. Clear till then, he is its target at once, and is let go when
    /// one is cut before they have been clear LINES_HOLD s, the held frames counting. One cut in between, for a single frame of the hold (`cut`, true) or in the
    /// frame the pick runs in (false), and it has to see him first, however clear they are after. All that is the same with a hit past a corner just before
    /// (`corner`), after which it had to see him first already. Meanwhile he is the hunt's, and their pair is cast every frame (`Sensor::must_see`).
    #[test]
    fn a_hit_while_the_pick_is_held_waits_for_it() {
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x0abc_def1;
        game.character_types.insert(kind, dm_type(0x1459_01da));
        let hold = (LINES_HOLD / dt).round() as usize;
        // (he is behind its back, so that it never sees him)
        let sight = vec![Seen { team: 7, ..body(0, 0.0, 0.0) }, Seen { team: 7, ..body(1, 0.0, 20.0) }];
        let (me, him) = (sight[0].who, sight[1].who);
        for (mt, corner) in [(enemies::MT_DIZZY, false), (enemies::MT_DIZZY, true), (enemies::MT_KNOCKDOWN, false), (enemies::MT_KNOCKDOWN, true)] {
            // (how many clear frames, from his hit on, the pick is held for)
            for (clear, cut) in [(1, None), (hold + 1, None), (2, Some(true)), (2, Some(false))] {
                let what = format!("motion {mt}, a corner before {corner}, {clear} clear frames, cut {cut:?}");
                let mut m = Player::new(0);
                (m.kind, m.team, m.position) = (kind, 7, Vec3::ZERO);
                bot(&mut m, &game, &dm_type(0x1459_01da), "test".into());
                let step = |m: &mut Player, line: bool| {
                    let table = pair_table::PairTable::stub(me, him, true, Some(Muzzle::stub(line)), Some(Muzzle::stub(true)));
                    let mut profiles: Vec<cover::Profile> = sight.iter().map(|s| cover::Profile::stub(s.who, s.hips, None)).collect();
                    sense(m, 0, &sight, &mut profiles, &game, &table, dt);
                    (target(m), bot_hunt::outrank(m))
                };
                m.enemy.motion = Some(enemies::Playing { mt, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
                if corner {
                    hit_by(&mut m, Some(him));
                    assert_eq!(step(&mut m, false), (None, 17.0), "{what}: past the corner");
                }
                hit_by(&mut m, Some(him));
                for k in 0..clear {
                    assert_eq!(step(&mut m, true), (None, 17.0), "{what}: held, frame {k}");
                    assert_eq!(m.sensor.must_see().collect::<Vec<_>>(), [him], "{what}: cast every frame");
                }
                if cut == Some(true) {
                    assert_eq!(step(&mut m, false), (None, 17.0), "{what}: cut in the hold");
                    assert_eq!(step(&mut m, true), (None, 17.0), "{what}: clear again in it");
                }
                m.enemy.motion = None;
                if cut == Some(false) {
                    assert_eq!(step(&mut m, false), (None, 17.0), "{what}: cut as the pick runs");
                }
                if cut.is_some() {
                    for k in 0..2 * hold {
                        assert_eq!(step(&mut m, true), (None, 17.0), "{what}: clear, but not seen, frame {k}");
                    }
                    continue;
                }
                assert_eq!(step(&mut m, true), (Some(him), 0.0), "{what}: its target as the pick runs");
                let after = if clear > hold { (Some(him), 0.0) } else { (None, 17.0) };
                assert_eq!(step(&mut m, false), after, "{what}: a line cut then");
            }
        }
    }

    /// #244, FUN_0004cfd0's ray on the flat test floor (no arena here: its pillars, 0.6 m across and
    /// 3 m tall at every 9 m of both axes in a checkerboard, `pillars`): two points within
    /// SIGHT_COINCIDENT of each other are in sight with no ray cast, even inside a pillar; a pillar
    /// between two head-high points stops the ray, and a ray over its top or beside it is clear. A
    /// character with no model has its root node's place for its point (`missile::root_point`).
    #[test]
    fn the_sight_ray_runs_between_two_points() {
        let pillar = Vec3::new(9.0, GROUND + 1.5, 9.0);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, GROUND + y, z);
        assert!(line_of_sight(pillar, pillar + Vec3::X * 0.005));
        assert!(!line_of_sight(at(6.0, 1.7, 9.0), at(12.0, 1.7, 9.0)));
        assert!(line_of_sight(at(6.0, 3.5, 9.0), at(12.0, 3.5, 9.0)));
        assert!(line_of_sight(at(6.0, 1.7, 7.0), at(12.0, 1.7, 7.0)));
        let u = Player::new(0);
        assert_eq!(ray_point(&u), missile::root_point(&u));
    }

    /// #244, FUN_0004cd10's muzzle corridor (FUN_00056d20's mask 0x415a1010): unlike the head-to-head
    /// ray it meets a third character, the cylinder the demo's shots hit, but never the shooter
    /// or the target themselves; a body that is down (not `solid`) or beside the line is no bar.
    /// The line runs along x = 4.5, between two columns of the test floor's pillars.
    #[test]
    fn the_muzzle_corridor_meets_a_third_character() {
        let mut sight = vec![body(0, 4.5, 0.0), body(1, 4.5, -20.0), body(2, 4.5, -10.0)];
        let from = sight[0].feet + Vec3::Y * 1.3;
        let to = sight[1].hips;
        assert!(!corridor(from, to, 0, 1, &sight), "a friend in the line");
        sight[2].solid = false;
        assert!(corridor(from, to, 0, 1, &sight), "a body that lies down is none");
        sight[2] = Seen { solid: true, ..body(2, 6.0, -10.0) };
        assert!(corridor(from, to, 0, 1, &sight), "1.5 m beside the line, over the 0.4 m radius");
        sight[2] = Seen { solid: true, ..body(2, 4.5 + BODY_RADIUS - 0.05, -10.0) };
        assert!(!corridor(from, to, 0, 1, &sight), "just inside the radius");
        assert!(corridor(from, to, 0, 1, &sight[..2]), "the two ends themselves are on the exclusion list");
        // (the head-to-head ray leaves characters out: the same line is in sight)
        assert!(line_of_sight(from, sight[1].head));
    }

    /// #923: a third character's hit parts bar the corridor where they stand out of the cylinder, as the game's ray tests them (0x1148f0): a
    /// head 1.9 to 2.2 m over the feet, over the cylinder's 1.9 m, a hand out to the side of it. A line past them is clear, and so is one
    /// through the parts of a body that isn't in the world (not `solid`), or of the target or the shooter itself.
    #[test]
    fn the_muzzle_corridor_meets_a_head_over_the_cylinder() {
        // (a square across the line, `half` m each way round (x, y) over the feet of the body at (4.5, -10))
        let square = |x: f32, y: f32, half: f32| {
            let at = |i: f32, j: f32| Vec3::new(4.5 + x + i * half, GROUND + y + j * half, -10.0);
            damage::HeldParts::stub(vec![[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0)], [at(-1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]])
        };
        let mut sight = vec![body(0, 4.5, 0.0), body(1, 4.5, -20.0), body(2, 4.5, -10.0)];
        let level = |x: f32, y: f32| [0.0, -20.0].map(|z| Vec3::new(4.5 + x, GROUND + y, z));
        let clear = |sight: &[Seen], x: f32, y: f32| corridor(level(x, y)[0], level(x, y)[1], 0, 1, sight);
        assert!(clear(&sight, 0.0, 2.05), "over the cylinder, with no parts held");
        sight[2].parts = square(0.0, 2.05, 0.15);
        assert!(!clear(&sight, 0.0, 2.05), "through the head");
        assert!(clear(&sight, 0.0, 2.25) && clear(&sight, 0.2, 2.05), "over it and beside it");
        assert!(!clear(&sight, 0.0, 1.0), "the cylinder still, where the shots meet it");
        sight[2].parts = square(0.6, 1.2, 0.1);
        assert!(!clear(&sight, 0.6, 1.2) && clear(&sight, 0.75, 1.2), "a hand out to the side, and past it");
        sight[2].solid = false;
        assert!(clear(&sight, 0.6, 1.2), "a body that is no bar");
        sight[2].solid = true;
        sight[1].parts = std::mem::take(&mut sight[2].parts);
        assert!(clear(&sight, 0.6, 1.2), "the target's own");
    }

    /// #244, FUN_00057360's order, on the test floor (a pillar 0.6 m across at (9, 9), from the floor
    /// to 3 m up): the gun still rising is clear without a test, no gun in hand is blocked, a gun
    /// with no pose yet is taken as clear (the demo's), else the head's corridor, and the hips' when
    /// the head's is blocked; `both` tests the hips always, for the log.
    #[test]
    fn the_muzzle_line_goes_in_the_games_order() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, GROUND + y, z);
        let sight = [body(0, 6.0, 9.0), body(1, 12.0, 9.0)];
        // (a muzzle level with the pillar: both corridors meet it; one 5 m up: the head's passes over
        // its top, 3.3 m up at its far face, and the hips', going lower, comes down into it)
        let low = Gun { held: true, muzzle: Some(at(6.0, 1.7, 9.0)), raising: false };
        let high = Gun { muzzle: Some(at(6.0, 5.0, 9.0)), ..low };
        let m = muzzle_line(&low, 0, 1, &sight, false);
        assert_eq!((m.clear, m.why), (false, Why::Corridors { head: false, hips: Some(false) }));
        let m = muzzle_line(&high, 0, 1, &sight, false);
        assert_eq!((m.clear, m.why), (true, Why::Corridors { head: true, hips: None }), "the hips aren't asked once the head's is clear");
        let m = muzzle_line(&high, 0, 1, &sight, true);
        assert_eq!((m.clear, m.why), (true, Why::Corridors { head: true, hips: Some(false) }), "the log asks both");
        // the gun's own state comes first
        let m = muzzle_line(&Gun { raising: true, ..low }, 0, 1, &sight, false);
        assert_eq!((m.clear, m.why), (true, Why::Raising), "rising: clear whatever the corridor");
        let m = muzzle_line(&Gun { held: false, raising: false, ..low }, 0, 1, &sight, false);
        assert_eq!((m.clear, m.why), (false, Why::NoGun));
        let m = muzzle_line(&Gun { muzzle: None, ..low }, 0, 1, &sight, false);
        assert_eq!((m.clear, m.why), (true, Why::NoPose));
        // (a target with no head node ends at its hips alone: one corridor)
        let hipped = [sight[0].clone(), Seen { head: sight[1].hips, ..sight[1].clone() }];
        let m = muzzle_line(&low, 0, 1, &hipped, false);
        assert_eq!((m.clear, m.why), (false, Why::Corridors { head: false, hips: Some(false) }));
    }

    /// #244, the entry's bit 4 and its +0x38 clock (FUN_00043000, FUN_00054950): the pair table's
    /// bit is renewed only on a frame the corridor was tested (the ray clear) and kept otherwise;
    /// the entry's bit is the pair's while the contact is in reach and clear out of it; the clock
    /// counts the frames it is clear, goes back to 0 with the bit, and passes T (3.75 s) at the
    /// first frame over it.
    #[test]
    fn the_muzzle_bit_and_its_blocked_clock() {
        let who = Who::Squad(1);
        // (the corridor is tested only with the head-to-head ray clear)
        let line = |reach: bool, fresh: Option<bool>| Line { who, reach, ray: fresh.is_some(), fresh: fresh.map(|clear| Muzzle { clear, why: Why::Corridors { head: clear, hips: None } }) };
        let mut s = Sensor::default();
        s.remember(who, Vec3::ZERO);
        assert!(s.line_clear(who) && s.blocked(who) == Some(0.0), "a new entry's line is taken as clear");
        let tick = |s: &mut Sensor, l: Line, dt: f32| s.contacts[0].tick_line(Some(&l), dt);
        // blocked in reach, the ray clear: the bit goes and the clock counts, 15 frames of 0.25 s
        for _ in 0..15 {
            tick(&mut s, line(true, Some(false)), 0.25);
        }
        assert!(!s.line_clear(who));
        assert_eq!(s.blocked(who), Some(3.75));
        assert!(!s.shot_blocked(who, false), "at T itself, not over it");
        assert!(s.shot_blocked(who, true), "a target in cover or dodging: T is 1.5 s");
        tick(&mut s, line(true, Some(false)), 0.25);
        assert!(s.shot_blocked(who, false), "past T: EVT_SHOT_BLOCKAGE");
        // the ray blocked (nothing tested): the pair's bit is kept, blocked still
        tick(&mut s, line(true, None), 0.25);
        assert!(!s.line_clear(who) && s.blocked(who) == Some(4.25));
        // the corridor clear again: the bit is set and the clock back to 0
        tick(&mut s, line(true, Some(true)), 0.25);
        assert!(s.line_clear(who) && s.blocked(who) == Some(0.0));
        // out of reach the entry's bit is clear whatever the pair says, and the clock counts
        tick(&mut s, line(false, None), 0.5);
        assert!(!s.line_clear(who) && s.blocked(who) == Some(0.5));
        // back in reach with the ray blocked: the pair's kept bit (clear) shows again
        tick(&mut s, line(true, None), 0.5);
        assert!(s.line_clear(who) && s.blocked(who) == Some(0.0));
        // a hostile the frame's list doesn't have: no line
        s.contacts[0].tick_line(None, 0.5);
        assert!(!s.line_clear(who));
        assert!(!s.line_clear(Who::Squad(9)) && s.blocked(Who::Squad(9)).is_none(), "no entry, no bit");
    }

    /// #244, FUN_0002e330's T and FUN_0002e2e0 (`sight_time`, `quick`): 1.5 s when the contact's
    /// brain is in a goal that shortens it, else 3.75 s; the squad's characters and a level
    /// character in no such goal aren't. A test map NPC passes a target over for its blocked shot only
    /// in the attack goals FUN_0002e330 runs in (`shot_blocked_for`, `glance`'s stand-in; a brain's is
    /// `pick`'s, #547), the target's own goal setting T.
    #[test]
    fn the_blocked_shot_time_follows_the_targets_goal() {
        assert_eq!((sight_time(false), sight_time(true)), (3.75, 1.5));
        assert!(!quick(&Player::new(0)), "the squad's and a player's characters have no such goal");
        let who = Who::Squad(1);
        let sight = [Seen { quick: true, ..body(1, 0.0, -10.0) }, body(0, 0.0, 0.0)];
        let mut m = Player::new(0);
        m.sensor.remember(who, sight[0].hips);
        m.sensor.contacts[0].blocked = 2.0;
        assert!(!shot_blocked_for(&m, who, &sight), "not in an attack goal: the squad's AI keeps its target");
        m.goals.attack = Some(goals::GOAL_ATTACK_COVER);
        assert!(!shot_blocked_for(&m, who, &sight), "ATTACK_COVER isn't a goal FUN_0002e330 runs in");
        m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
        assert!(shot_blocked_for(&m, who, &sight), "2.0 s over a target in cover (T 1.5 s)");
        let cool = [Seen { quick: false, ..sight[0].clone() }, sight[1].clone()];
        assert!(!shot_blocked_for(&m, who, &cool), "2.0 s under T for a target in the open (3.75 s)");
    }

    /// #547, FUN_00054950's ray clocks: +0x28 (`dark`) counts while the head-to-head ray (bit 3) is blocked or the contact
    /// out of reach, +0x24 (`lit`) while it is clear, each back to 0 when the other runs; GOAL_PURSUE's end
    /// (`Sensor::clear_for`) wants both the ray and the muzzle line clear PURSUE_SEEN s.
    #[test]
    fn the_ray_bit_and_its_clocks() {
        let who = Who::Squad(1);
        let clear = Muzzle { clear: true, why: Why::Corridors { head: true, hips: None } };
        let mut s = Sensor::default();
        s.remember(who, Vec3::ZERO);
        let tick = |s: &mut Sensor, l: Line, dt: f32| s.contacts[0].tick_line(Some(&l), dt);
        tick(&mut s, Line { who, reach: true, ray: false, fresh: None }, 0.5);
        tick(&mut s, Line { who, reach: false, ray: false, fresh: None }, 0.5);
        let c = s.contacts[0];
        assert!(!c.ray && c.dark == 1.0 && c.lit == 0.0, "blocked, then out of reach: {c:?}");
        tick(&mut s, Line { who, reach: true, ray: true, fresh: Some(clear) }, 0.05);
        let c = s.contacts[0];
        assert!(c.ray && c.dark == 0.0 && c.lit == 0.05 && c.line && c.open == 0.05, "clear: {c:?}");
        assert!(!s.clear_for(goals::PURSUE_SEEN), "under 0.1 s");
        tick(&mut s, Line { who, reach: true, ray: true, fresh: Some(clear) }, 0.05);
        assert!(s.clear_for(goals::PURSUE_SEEN), "0.1 s of both");
        tick(&mut s, Line { who, reach: true, ray: true, fresh: Some(Muzzle { clear: false, ..clear }) }, 0.05);
        assert!(!s.clear_for(goals::PURSUE_SEEN), "the muzzle line cut: its clear clock back to 0");
        // (#951: one a bot has to see first ends it once it has)
        s.set_must_see(who, true);
        for (t, seen, ends) in [(LINES_HOLD - 0.01, true, false), (LINES_HOLD, false, false), (LINES_HOLD, true, true)] {
            let c = &mut s.contacts[0];
            (c.lit, c.open, c.sight) = (t, t, if seen { t } else { 0.0 });
            assert_eq!(s.clear_for(goals::PURSUE_SEEN), ends, "clear {t} s, seen {seen}");
        }
    }

    /// #547, FUN_0002e330 (`lost_event`): nothing outside its goals; the ray blocked over T posts EVT_TGT_LOST_SIGHT, ahead of
    /// the muzzle line; the muzzle line blocked over T EVT_SHOT_BLOCKAGE, unless the target is raising its gun (FUN_00054920);
    /// T itself isn't over it, and a target in cover or dodging has 1.5 s.
    #[test]
    fn the_lost_target_events_follow_the_clocks() {
        let who = Who::Squad(1);
        let open = body(1, 0.0, -10.0);
        let c = |dark: f32, blocked: f32| Contact { dark, blocked, line: blocked == 0.0, ..Contact::new(who, open.hips) };
        assert_eq!(lost_event(false, &c(9.0, 9.0), &open), None, "not one of its goals");
        assert_eq!(lost_event(true, &c(3.8, 9.0), &open), Some(goals::EVT_TGT_LOST_SIGHT), "the ray first");
        assert_eq!(lost_event(true, &c(3.75, 0.0), &open), None, "T itself");
        assert_eq!(lost_event(true, &c(0.0, 3.8), &open), Some(goals::EVT_SHOT_BLOCKAGE));
        assert_eq!(lost_event(true, &c(0.0, 3.8), &Seen { raising: true, ..open.clone() }), None, "its gun being raised holds it back");
        assert_eq!(lost_event(true, &c(0.0, 2.0), &open), None, "2 s in the open");
        assert_eq!(lost_event(true, &c(0.0, 2.0), &Seen { quick: true, ..open.clone() }), Some(goals::EVT_SHOT_BLOCKAGE), "in cover: T 1.5 s");
        assert_eq!(lost_event(true, &c(1.6, 0.0), &Seen { quick: true, ..open.clone() }), Some(goals::EVT_TGT_LOST_SIGHT));
    }

    /// #547, a non-squad brain's target pick (`pick`: FUN_0004a780, FUN_0004ab70's scorer 0x49af0, FUN_0004a860): the nearest
    /// contact seen once whose ray and muzzle line are clear is taken and EVT_ENEMY_SEEN posted about it, once, and relayed;
    /// one only told of isn't; a contact whose lines clear takes the place of a target whose line is cut; a target with its
    /// line cut is kept outside FUN_0002e330's goals, and given up in ATTACK_VARY past T (EVT_SHOT_BLOCKAGE, its EVT_ENEMY_SEEN
    /// deleted), after which nothing is taken until a contact's lines clear, the given-up one taken back then; unseen over
    /// 10 s it is given up in any goal, with no event; and nothing is picked while a hit reaction plays, though a hit's
    /// damage event only due (`pending`, no goal pushed yet) holds nothing.
    #[test]
    fn the_pick_takes_a_contact_back_only_with_both_lines_clear() {
        let game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let (told, near, far) = (Who::Squad(1), Who::Squad(2), Who::Squad(3));
        let sight = [body(0, 0.0, 0.0), body(1, 0.0, -5.0), body(2, 0.0, -10.0), body(3, 0.0, -20.0)];
        let mut m = Player::new(0);
        let mut b = Brain::bare(false);
        for k in 1..4 {
            m.sensor.remember(sight[k].who, sight[k].hips);
        }
        for c in &mut m.sensor.contacts {
            (c.marked, c.ray, c.line) = (c.who != told, true, true);
        }
        let k = |m: &Player, w: Who| m.sensor.contacts.iter().position(|c| c.who == w).unwrap();
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.seen_about, b.posted), (Some(near), Some(near), Some(near)), "the nearest seen once with both lines clear");
        assert_eq!(alarm::take_relayed(&mut m), vec![goals::EVT_ENEMY_SEEN], "relayed as the handler takes it");
        b.posted = None;
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.posted), (Some(near), None), "one about it queued: not posted again");
        let (n, f) = (k(&m, near), k(&m, far));
        m.sensor.contacts[n].line = false;
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.posted), (Some(far), Some(far)), "the choice wins over the target kept");
        m.sensor.contacts[f].line = false;
        m.sensor.contacts[f].blocked = 9.0;
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.seen_about), (Some(far), Some(far)), "no contact's lines clear: kept, no goal of FUN_0002e330's running");
        m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
        b.posted = None;
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.seen_about, b.lost), (None, None, Some((goals::EVT_SHOT_BLOCKAGE, far))), "given up in ATTACK_VARY");
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.posted), (None, None), "none taken while no contact's lines clear");
        m.enemy.motion = Some(enemies::Playing { mt: enemies::MT_KNOCKDOWN, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
        (m.sensor.contacts[f].line, m.sensor.contacts[f].blocked) = (true, 0.0);
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!(b.target, None, "no pick while a hit reaction plays (FUN_000377b0's class test)");
        m.enemy.motion = None;
        m.enemy.pending = Some((0.3, personality::EVT_USER2, None));
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.posted, b.lost), (Some(far), Some(far), None), "its lines clear: taken back, posted, the lost event deleted");
        m.sensor.contacts[f].ray = false;
        m.sensor.contacts[f].unseen = 10.5;
        m.goals.attack = None;
        pick(&mut m, &mut b, &sight, &[], &game);
        assert_eq!((b.target, b.seen_about, b.lost), (None, None, None), "unseen over 10 s: given up with no event");
    }

    /// #244, FUN_00024f80's reason 4 (`fire_gate`): with the muzzle line to the target blocked the
    /// AI fires at nothing and turns to the target (the hips it would have fired at); with it
    /// clear, or no target, nothing changes.
    #[test]
    fn the_fire_gate_holds_a_blocked_line() {
        let who = Who::Squad(1);
        let sight = [body(0, 0.0, 0.0), body(1, 0.0, -10.0)];
        let mut m = Player::new(0);
        m.sensor.remember(who, sight[1].hips);
        let (seen, hips) = (Some((1, 10.0)), Some(sight[1].hips));
        assert_eq!(fire_gate(&mut m, seen, hips, None, &sight, true), (hips, None), "a clear line fires");
        m.sensor.contacts[0].line = false;
        assert_eq!(fire_gate(&mut m, seen, hips, None, &sight, true), (None, hips), "a blocked line turns to it");
        assert_eq!(fire_gate(&mut m, None, None, None, &sight, true), (None, None), "no target, no change");
        assert_eq!(fire_gate(&mut m, seen, None, hips, &sight, true), (None, hips), "a target the skill's hold took away stays so");
    }

    /// #923: the gun of an AI whose target the blocked muzzle line refuses stays on that target (`gun_stays`), while its goal keeps the gun up and looks
    /// its way, and only while it fires at nothing: a goal that walks off with it, lowers it or fires at something else lets it go.
    #[test]
    fn a_refused_gun_stays_on_its_target() {
        let at = Vec3::new(0.0, 3.0, -10.0);
        let mut m = Player::new(0);
        (m.aim, m.cam_yaw) = (true, 0.0);
        assert_eq!(gun_stays(&m, Some(at)), Some(at), "refused, its goal turned to it");
        assert_eq!(gun_stays(&m, None), None, "nothing refused");
        m.ai_held = Some(at);
        assert_eq!(aim_point(&m), at, "the gun is turned onto it");
        m.cam_yaw = 24f32.to_radians();
        assert_eq!(gun_stays(&m, Some(at)), Some(at), "within the check's 25 degrees");
        m.cam_yaw = 26f32.to_radians();
        assert_eq!(gun_stays(&m, Some(at)), None, "its goal looks another way");
        (m.aim, m.cam_yaw) = (false, 0.0);
        assert_eq!(gun_stays(&m, Some(at)), None, "its gun down");
        (m.aim, m.ai_target) = (true, Some(Vec3::ZERO));
        assert_eq!(gun_stays(&m, Some(at)), None, "it fires at something else, a turret say");
    }

    /// FUN_00054f90 (#389): under 15 m apart (3D, strictly) at once; beyond, once the stealth less half the seconds
    /// of unbroken sight comes down to the perception: a standing Tex (2.6) to an Ugly at alert state 0 (0.5 - 0.25)
    /// takes 4.7 s, while its 4 s timer runs (0.5) 4.2 s; crouched (3.0) 5.5 s.
    #[test]
    fn a_contact_is_identified_within_15_m_or_by_its_scores() {
        let at = Vec3::new(0.0, GROUND + 1.0, 0.0);
        let id = |perception: f32| Ident { at, perception };
        let tex = |z: f32, stealth: f32| Seen { stealth, ..body(1, 0.0, z) };
        assert!(identifies(id(0.25), &tex(-14.99, 2.6), 0.0).is_some(), "within 15 m: at once");
        assert!(identifies(id(0.25), &tex(-15.0, 2.6), 0.0).is_none(), "15 m is not under 15");
        let t = |perception: f32, stealth: f32| (0..800).map(|k| k as f32 * 0.01).find(|&s| identifies(id(perception), &tex(-19.1, stealth), s).is_some());
        assert!(t(0.25, 2.6).is_some_and(|t| (t - 4.7).abs() < 0.011), "a standing Tex: {:?}", t(0.25, 2.6));
        assert!(t(0.5, 2.6).is_some_and(|t| (t - 4.2).abs() < 0.011), "the 4 s timer running: {:?}", t(0.5, 2.6));
        assert!(t(0.25, 3.0).is_some_and(|t| (t - 5.5).abs() < 0.011), "crouched: {:?}", t(0.25, 3.0));
        assert!(t(0.25, 2.0).is_some_and(|t| (t - 3.5).abs() < 0.011), "dashing: {:?}", t(0.25, 2.0));
    }

    /// #951: the stealthiest type in the game's data, the campaign's Hawk (8.0; a deathmatch started by the test hooks can give the player her),
    /// crouched on a point that hides her, is identified by the least perceptive bot type (0.5, not alerted) in 17.5 s of unbroken sight: within the
    /// longest a bot stands at a point that sees its target, a look-around's longest turn (1.3 s, #937's runs) and the longest wait for the pair's first
    /// test (1.93 s, play_pair_table.rs) added (play_bot_hunt.rs `VIEW_LONGEST`).
    #[test]
    fn the_stealthiest_target_is_identified_within_a_bots_longest_stand() {
        let id = Ident { at: Vec3::new(0.0, GROUND + 1.0, 0.0), perception: 0.5 + PERCEPTION_BY_ALERT[0] };
        let hawk = Seen { stealth: 8.0 + STEALTH_CROUCH + STEALTH_POINT, ..body(1, 0.0, -20.0) };
        let t = (0..3000).map(|k| k as f32 * 0.01).find(|&s| identifies(id, &hawk, s).is_some());
        assert!(t.is_some_and(|t| (t - 17.5).abs() < 0.011), "{t:?}");
        assert!(t.unwrap() + 1.3 + 1.93 < bot_hunt::VIEW_LONGEST);
    }

    /// FUN_00047730 (#389, #434): 0 to 1 a step after a contact is identified, 1 to 2 while the attack check passed
    /// within 5 s, 2 back to 1 after 5 s without, to 0 when the map empties; the perception by the state (FUN_00054e00).
    #[test]
    fn the_alert_state_follows_the_identified_bit() {
        let mut s = Sensor { perception: 0.5, ..Default::default() };
        s.fired = 10.0;
        assert_eq!(s.alert_step(false, 0.1), None, "no contact");
        assert!((s.perception_now() - 0.25).abs() < 1e-6);
        s.contacts.push(Contact::new(Who::Squad(1), Vec3::ZERO));
        assert_eq!(s.alert_step(false, 0.1), None, "a contact not identified");
        s.contacts[0].identified = true;
        assert_eq!(s.alert_step(false, 0.1), Some(1));
        assert!((s.perception_now() - 0.75).abs() < 1e-6);
        assert_eq!(s.alert_step(false, 0.1), None, "no pass within 5 s: stays 1");
        assert_eq!(s.alert_step(true, 0.1), Some(2), "the attack check passed");
        assert!((s.perception_now() - 1.0).abs() < 1e-6);
        let steps = (1..100).find(|_| s.alert_step(false, 0.1).is_some());
        assert!(steps.is_some_and(|n| (49..=50).contains(&n)) && s.alert == 1, "back to 1 after 5 s without a pass: {steps:?}");
        s.contacts.clear();
        assert_eq!(s.alert_step(false, 0.1), Some(0), "the map empty");
        s.cautious_start();
        assert!((s.perception_now() - 0.5).abs() < 1e-6, "the 4 s timer's 0.25");
    }

    /// FUN_00054ec0's motion term (#389): standing idle +0.1, walking 0, running -0.1, dashing -0.5, crouched +0.5 and
    /// crouch-walking +0.25; the own point's h_09aeb0fa +0.5.
    #[test]
    fn the_stealth_score_by_the_motion() {
        let mut u = Player::new(0);
        u.sensor.stealth = 2.5;
        let at = |u: &Player| stealth(u);
        assert!((at(&u) - 2.6).abs() < 1e-6, "standing");
        u.move_input = Vec2::new(0.0, 1.0);
        assert!((at(&u) - 2.4).abs() < 1e-6, "running");
        u.walk = true;
        assert!((at(&u) - 2.5).abs() < 1e-6, "walking");
        u.walk = false;
        u.sprint = true;
        assert!((at(&u) - 2.0).abs() < 1e-6, "dashing");
        u.sprint = false;
        u.action = Action::Crouched;
        assert!((at(&u) - 2.75).abs() < 1e-6, "crouch-walking");
        u.move_input = Vec2::ZERO;
        assert!((at(&u) - 3.0).abs() < 1e-6, "crouched");
        u.router.own_hides = true;
        assert!((at(&u) - 3.5).abs() < 1e-6, "on a point that hides");
    }

    /// #540's review: a brain whose only enemy is a turret runs the turret's GOAL_ATTACK_GUARD on its calm path, where the
    /// goals pushed over a goal run as in a fight (play_restart.rs): a near miss's EVT_SHOT_AT (20.15, over the goal's 18.5)
    /// is taken at its next step, not left for its next fight; a hit reaction stands the goal aside, which has the frame again
    /// once the reaction is over. (No type here, so no dodge motion: `default`'s GOAL_DODGE is refused and its NOOP drawn.)
    #[test]
    fn the_goals_over_the_turret_goal_run_on_the_calm_path() {
        use bf_viewer::bf::personality::{EventEntry, Personality, GOAL_NOOP};
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        // (`default`'s two entries, personality.xml: EVT_TURRET 95 at 18.5, ATTACK_GUARD alone; EVT_SHOT_AT 24 at 20.15,
        // GOAL_DODGE 1 : NOOP 9)
        let p = 0x0bb5_86cf;
        game.personalities.insert(p, Personality { parent: 0, events: vec![
            EventEntry { event: turret_contacts::EVT_TURRET, priority: 18.5, goals: vec![(goals::GOAL_ATTACK_GUARD, 1.0)], ..Default::default() },
            EventEntry { event: personality::EVT_SHOT_AT, priority: 20.15, goals: vec![(59, 1.0), (GOAL_NOOP, 9.0)], ..Default::default() },
        ] });
        let mut m = Player::new(3);
        m.team = 1;
        m.npc = Some(testtools::Npc { id: 7, fight: true, face: 0.0, follow: false });
        let mut b = Brain::bare(false);
        b.personality = p;
        m.brain = Some(b);
        // (a turret of the squad's side 10 m ahead, the pair's ray and the muzzle corridor clear)
        let origin = Vec3::new(0.0, GROUND, -10.0);
        let mut list = turret_contacts::TurretList::default();
        list.turrets.push(turret_contacts::Listed { object: 4, name: 0xe6c3_2f56, team: 0, origin, centre: origin + Vec3::Y });
        list.pairs.insert((4, m.who()), turret_contacts::PairBits { ray: true, muzzle: true });
        let leader = Player::new(0);
        let lead = follow::Lead::of(&leader);
        let step = |m: &mut Player| {
            turret_contacts::sense(m, &list, dt);
            think(m, &leader, &lead, &[], 1, 0.0, dt, None, &[], &game, 1, None, &[], &[], &[]);
        };
        step(&mut m);
        assert!(m.sensor.contacts.is_empty() && turret_contacts::watch_target(&m).is_some(), "the turret's ATTACK_GUARD runs on the calm path");
        restart::shot_at(&mut m);
        step(&mut m);
        assert!(!m.goals.pushed.posted(), "EVT_SHOT_AT is taken at the next step");
        assert!(turret_contacts::watch_target(&m).is_some(), "its NOOP: the goal goes on");
        m.enemy.motion = Some(enemies::Playing { mt: enemies::MT_KNOCKDOWN, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
        step(&mut m);
        assert_eq!(m.goals.pushed.over(), Some(restart::Over::Reaction), "a hit reaction is pushed over the goal");
        assert!(turret_contacts::watch_target(&m).is_none(), "the goal hasn't the frame under it (no attack check, no fire)");
        m.enemy.motion = None;
        step(&mut m);
        assert_eq!(m.goals.pushed.over(), None, "the reaction over: popped");
        assert!(turret_contacts::watch_target(&m).is_some(), "the goal has the frame again");
    }

    /// #643's review: a joined member in GUARD runs its order's goal in its brain's follower branch (`orders::order_goal`),
    /// and the brain draws its aim's miss (FUN_00024c00, `aim`) on the hold's shots alone. With a hostile turret in reach its
    /// guard personality answers by EVT_TURRET's GOAL_ATTACK_GUARD, whose shots go where the goal set them (here nowhere: no
    /// model, so `ai_fire` takes no point), not to a miss about the brain's target, as after its follow's turret goal. (A
    /// follower's accuracy of 0: every shot of the hold's is a miss.)
    #[test]
    fn a_joined_members_turret_goal_draws_no_miss() {
        use bf_viewer::bf::character_type::TypeAi;
        use bf_viewer::bf::personality::{EventEntry, Personality};
        let dt = 1.0 / 15.0;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        // (the guard personality h_155e52d6's entry, personality.xml: EVT_TURRET 95 at 18.5, ATTACK_GUARD alone; a squad type
        // naming it for GUARD, as the marines' types do)
        let guard = 0x155e_52d6;
        game.personalities.insert(guard, Personality { parent: 0, events: vec![
            EventEntry { event: turret_contacts::EVT_TURRET, priority: 18.5, goals: vec![(goals::GOAL_ATTACK_GUARD, 1.0)], ..Default::default() },
        ] });
        let kind = 0x0abc_def0;
        game.character_types.insert(kind, CharacterType { player_type: true, ai: TypeAi { personalities: [0, 0, 0, guard, 0, 0], ..Default::default() },
                                                          ..Default::default() });
        let marine = || {
            let mut m = Player::new(2);
            m.kind = kind;
            m.joined = true;
            m.brain = Some(Brain::bare(true));
            m.command.mode = Mode::Guard;
            m
        };
        // (an enemy's turret 10 m ahead, the pair's ray and the muzzle corridor clear; the brain's target 20 m off to the side)
        let origin = Vec3::new(0.0, GROUND, -10.0);
        let hips = Vec3::new(20.0, GROUND + 1.0, 0.0);
        let leader = Player::new(0);
        let lead = follow::Lead::of(&leader);
        let step = |m: &mut Player, list: &turret_contacts::TurretList| {
            turret_contacts::sense(m, list, dt);
            think(m, &leader, &lead, &[], 1, 0.0, dt, Some(hips), &[], &game, 1, None, &[], &[], &[]);
        };
        let mut held = marine();
        step(&mut held, &turret_contacts::TurretList::default());
        assert!(held.brain.is_some() && held.move_input == Vec2::ZERO, "the hold");
        assert!(held.ai_target.is_some_and(|t| t != hips), "the hold's shots are aimed: a miss about the target's hips");
        let mut m = marine();
        let mut list = turret_contacts::TurretList::default();
        list.turrets.push(turret_contacts::Listed { object: 4, name: 0xe6c3_2f56, team: 1, origin, centre: origin + Vec3::Y });
        list.pairs.insert((4, m.who()), turret_contacts::PairBits { ray: true, muzzle: true });
        step(&mut m, &list);
        assert!(m.brain.is_some() && turret_contacts::watch_target(&m).is_some(), "the guard personality's ATTACK_GUARD on the turret runs");
        assert_eq!(m.ai_target, None, "its shots' point as the goal left it: no miss drawn about the brain's target");
    }

    /// A brain on the test floor (no graph) with `default`'s EVT_SHOT_BLOCKAGE entry (personality.xml: 33 at 17.4,
    /// GOAL_REPOSITION_LOS_TO_TGT 1 : GOAL_PURSUE 0; REPOSITION's start needs the level's points, so it is refused here and
    /// PURSUE drawn), knowing Tex 10 m ahead and holding his give-up's event, as the target pick leaves it (`pick`); with
    /// Tex and the frame's character list.
    fn chaser() -> (Player, Player, Game) {
        use bf_viewer::bf::personality::{EventEntry, Personality};
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let p = 0x0bb5_86cf;
        game.personalities.insert(p, Personality { parent: 0, events: vec![EventEntry {
            event: goals::EVT_SHOT_BLOCKAGE,
            priority: 17.4,
            goals: vec![(goals::GOAL_REPOSITION_LOS_TO_TGT, 1.0), (goals::GOAL_PURSUE, 0.0)],
            ..Default::default()
        }] });
        let mut tex = Player::new(0);
        tex.position = Vec3::new(0.0, 0.0, -10.0);
        let mut m = Player::new(3);
        m.team = 1;
        m.npc = Some(testtools::Npc { id: 7, fight: true, face: 0.0, follow: false });
        m.sensor.remember(tex.who(), missile::root_point(&tex));
        let mut b = Brain::bare(false);
        b.personality = p;
        b.lost = Some((goals::EVT_SHOT_BLOCKAGE, tex.who()));
        m.brain = Some(b);
        (m, tex, game)
    }

    /// #547's review: a REPOSITION or PURSUE that outlives the fight ends with it. The give-up's event draws PURSUE; then the
    /// contact is forgotten: the goal's event is about a contact gone and goes with it (`fight_ended`), so nothing of the fight
    /// is left in the heap and a friend's call (EVT_ALARM_CLOSE_RANGE's 14.3) outranks the base goal's 1 again
    /// (`alarm::outrank`), where the goal's 17.4 held it off; a give-up's event not yet drawn and a post not yet taken, both
    /// about the contact gone, go too; the contact found again starts nothing of the old chase.
    #[test]
    fn a_chase_ends_with_its_contact() {
        let dt = 1.0 / 15.0;
        let (mut m, tex, game) = chaser();
        let lead = follow::Lead::of(&tex);
        let everyone = [lead];
        let step = |m: &mut Player| think(m, &tex, &lead, &[], 1, 0.0, dt, None, &[], &game, 1, None, &everyone, &[], &[]);
        let fight = |m: &Player| fight_event(m, m.brain.as_ref().expect("a brain"));
        step(&mut m);
        assert!(m.goals.pursuing() && m.goals.chase_event() == Some(goals::EVT_SHOT_BLOCKAGE), "the give-up's event drew PURSUE");
        assert_eq!(fight(&m), Some(goals::EVT_SHOT_BLOCKAGE));
        assert!(alarm::outrank(None, false, fight(&m), false) > 14.3, "its event over a friend's call");
        m.sensor.contacts.clear();
        if let Some(b) = m.brain.as_mut() {
            (b.lost, b.posted) = (Some((goals::EVT_TGT_LOST_SIGHT, lead.who)), Some(lead.who));
        }
        step(&mut m);
        assert!(!m.goals.pursuing() && m.goals.chase_event().is_none(), "the contact forgotten: the goal ended, its event with it");
        let b = m.brain.as_ref().expect("a brain");
        assert_eq!((b.lost, b.posted), (None, None), "the give-up's event and the post went with the contact");
        assert_eq!(fight(&m), None);
        assert_eq!(alarm::outrank(None, false, fight(&m), false), 1.0, "the base goal's 1 alone: a friend's call is taken");
        m.sensor.remember(lead.who, lead.hips);
        step(&mut m);
        assert!(!m.goals.pursuing() && m.goals.chase_event().is_none(), "the contact found again: no event of the old chase queued");
    }

    /// #547's review: a REPOSITION or PURSUE that a goal pushed over it takes over (a hit reaction here) is set aside with its
    /// event queued, not ended: while the reaction plays the event waits, and once it is over (FUN_000377b0 starts the goal
    /// under it again, 0x37d85) the event's entry is drawn again and PURSUE runs on after the same contact, with no attack goal
    /// drawn (no EVT_ENEMY_SEEN queued).
    #[test]
    fn a_chase_runs_on_after_a_hit_reaction() {
        let dt = 1.0 / 15.0;
        let (mut m, tex, game) = chaser();
        let lead = follow::Lead::of(&tex);
        let everyone = [lead];
        let step = |m: &mut Player| think(m, &tex, &lead, &[], 1, 0.0, dt, None, &[], &game, 1, None, &everyone, &[], &[]);
        step(&mut m);
        assert!(m.goals.pursuing(), "PURSUE drawn");
        m.enemy.motion = Some(enemies::Playing { mt: enemies::MT_KNOCKDOWN, clip: 0, once: true, time: 0.0, hold: 1.0, by_root: false, rate: 1.0 });
        step(&mut m);
        assert_eq!(m.goals.pushed.over(), Some(restart::Over::Reaction), "a hit reaction is pushed over the pursuit");
        assert_eq!(m.goals.chase_event(), Some(goals::EVT_SHOT_BLOCKAGE), "its event still queued");
        m.enemy.motion = None;
        step(&mut m);
        assert_eq!(m.goals.pushed.over(), None, "the reaction over: popped");
        assert!(m.goals.pursuing() && m.goals.chased() == Some(lead.who) && m.goals.chase_event() == Some(goals::EVT_SHOT_BLOCKAGE),
                "its event drawn again: PURSUE after the same contact");
        assert_eq!(m.goals.attack, None, "no attack goal drawn");
    }

    /// A deathmatch type for #854's tests: its personality-freewill `freewill`, its sight 62.5 m and 90 degrees either way, its
    /// accuracy 40 (the Hunter Lord's numbers but the accuracy), a squad type as all twenty are.
    fn dm_type(freewill: u32) -> CharacterType {
        use bf_viewer::bf::character_type::TypeAi;
        CharacterType {
            player_type: true,
            ai: TypeAi { personalities: [freewill, 0x169b_2725, 0, 0, 0, 0], vision_range: 62.5, half_fov: 90.0, accuracy: 40.0, ..Default::default() },
            ..Default::default()
        }
    }

    /// #854: FUN_00018390's lookup, as a deathmatch bot's brain takes its personality: the name it is handed when
    /// personality.xml has it, else its type's own (the AI settings' first word), else `default` (0x1077c687). The six
    /// deathmatch types whose FREEWILL is missing name it as their type's own too, so they take `default`.
    #[test]
    fn a_missing_personality_falls_back_to_the_types_own_then_default() {
        use bf_viewer::bf::personality::Personality;
        assert_eq!(DEFAULT_PERSONALITY, 0x1077_C687, "`default`'s hash, FUN_00018390's constant");
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let (there, missing, own) = (0x0bb5_86cf, 0x066f_2bf6, 0x0bb5_86d0);
        game.personalities.insert(there, Personality { parent: 0, events: vec![] });
        game.personalities.insert(own, Personality { parent: 0, events: vec![] });
        assert_eq!(personality_of(&game, there, Some(&dm_type(missing))), (there, None), "the name itself when it is there");
        assert_eq!(personality_of(&game, missing, Some(&dm_type(own))), (own, Some("its type's own")), "else its type's own");
        assert_eq!(personality_of(&game, missing, Some(&dm_type(missing))), (DEFAULT_PERSONALITY, Some("`default`")),
                   "the same missing name twice: `default`");
        assert_eq!(personality_of(&game, 0, None), (DEFAULT_PERSONALITY, Some("`default`")), "no name and no type");
    }

    /// #854: a deathmatch bot's brain is a squad type's set-up (FUN_00017b60) in FREEWILL: its type's personality, `default`
    /// in place of one personality.xml lacks (its hit reactions' too), no home (Reloaded's own: as GOAL_HOME_POINT_CLEAR
    /// leaves a brain, so nothing sends it home), the leash on and unbounded (a squad brain's FLT_MAX radii), following no
    /// one, its type's sight and accuracy with no placement bonus. It then runs as a level character's brain does: with a
    /// contact known its EVT_ENEMY_SEEN draws `default`'s attack goal.
    #[test]
    fn a_deathmatch_bots_brain_is_a_squad_types_set_up_in_freewill() {
        use bf_viewer::bf::personality::{EventEntry, Personality};
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        // (`default`'s EVT_ENEMY_SEEN, personality.xml: DEBUG1 1 : ATTACK_GUARD_CROUCH 0, at 18)
        game.personalities.insert(DEFAULT_PERSONALITY, Personality { parent: 0, events: vec![EventEntry {
            event: goals::EVT_ENEMY_SEEN, priority: 18.0, goals: vec![(120, 1.0), (43, 0.0)], ..Default::default()
        }] });
        let ty = dm_type(0x1459_01da);
        let mut m = Player::new(OTHER);
        // (the deathmatch Hunter Lord, h_e49fda49)
        m.kind = 0xe49f_da49;
        m.team = 7;
        m.npc = Some(testtools::Npc { id: 7, fight: true, face: 0.0, follow: false });
        m.position = Vec3::new(3.0, 10.0, -4.0);
        let how = bot(&mut m, &game, &ty, "bot 7 (Hunter Lord, No Allegiance)".into());
        assert_eq!(how, Some("`default`"), "its FREEWILL h_145901da isn't there");
        assert_eq!(m.enemy.personality, DEFAULT_PERSONALITY, "its hit reactions draw from it too");
        let b = m.brain.as_mut().expect("a brain");
        assert_eq!(b.personality(), DEFAULT_PERSONALITY);
        assert!(!b.follows(), "it follows no one");
        assert!(b.home.is_none() && b.home_gone && b.home_name == 0 && !b.go_home, "no home, and not sent to one");
        // (its own world point where it stands, which a level character's brain would take as its home)
        let pts = [bf_viewer::bf::level::WorldPoint { name: 1, kind: 0xF95A_FB93, at: Vec3::new(3.0, 10.0, -4.0), flags: 0xffff_4000, radius: -1.0,
                                                      links: vec![], state: bf_viewer::bf::nav::VALID, cover: None }];
        let g = bf_viewer::bf::nav::Graph::new(&pts);
        let mut here = Player::new(OTHER);
        here.router.own.point = Some(0);
        let b = m.brain.as_mut().expect("a brain");
        assert_eq!(b.home_node(&here, &g), None, "its own point isn't taken as the home");
        assert!(b.leash.on, "the leash on (0x17c0b)");
        assert!(b.leash.inside(Vec3::new(5000.0, 900.0, -5000.0)), "with no home the leash holds anywhere (FUN_00023630)");
        b.leash.at = Some(Vec3::new(3.0, 10.0, -4.0));
        assert!(b.leash.inside(Vec3::new(5000.0, 900.0, -5000.0)) && b.leash.margin(Vec3::new(5000.0, 900.0, -5000.0)) > 1e30,
                "and unbounded: FLT_MAX across and high");
        assert_eq!((b.accuracy, b.gun_bonus), (40.0, shots::ACCURACY_BONUS), "its type's accuracy, no placement bonus");
        assert_eq!((m.sensor.vision, m.sensor.fov), (62.5, 90.0), "its type's sight");
        // (the player 20 m off, a contact known: EVT_ENEMY_SEEN draws DEBUG1, the cover goals' with no cover point to start)
        let mut tex = Player::new(0);
        tex.position = Vec3::new(3.0, 10.0, -24.0);
        m.sensor.remember(tex.who(), missile::root_point(&tex));
        let lead = follow::Lead::of(&tex);
        let everyone = [lead];
        if let Some(b) = m.brain.as_mut() {
            b.target = Some(tex.who());
            b.seen_about = Some(tex.who());
        }
        think(&mut m, &tex, &lead, &[], 1, 0.0, 1.0 / 15.0, None, &[], &game, 1, None, &everyone, &[], &[]);
        assert!(matches!(m.goals.attack, Some(120 | 43)), "`default`'s attack goal: {:?}", m.goals.attack);
    }

    /// #937: a deathmatch bot of any type hunts through the footsteps it hears, by its brain's own step. `default`'s two entries
    /// for a noise (personality.xml, both one-shots): EVT_SOUND_QUIET_UNIDENTIFIED (52) at 9, GOAL_INVESTIGATE_GUARD alone, and
    /// EVT_SOUND_WEAPON_FIRE (48) at 13, GOAL_INVESTIGATE alone. A footstep's turn in the delay leaves the hunt starting when it
    /// does with no noise at all; a shot's walk, heard alone or during such a turn, which it erases, starts the whole delay
    /// again at its end; and a level character's brain has no hunt to count it.
    #[test]
    fn a_bots_hunt_goes_on_through_a_footstep_and_not_a_shot() {
        use bf_viewer::bf::level::WorldPoint;
        use bf_viewer::bf::personality::{EventEntry, Personality};
        const DT: f32 = 1.0 / 15.0;
        let (step, shot) = (hearing::EVT_SOUND_QUIET_UNIDENTIFIED, hearing::EVT_SOUND_WEAPON_FIRE);
        let one = |event, priority, goal| EventEntry { event, priority, h_f167afaa: alarm::ONE_SHOT, goals: vec![(goal, 1.0)], ..Default::default() };
        let p = 0x0bb5_86cf;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        game.personalities.insert(p, Personality { parent: 0, events: vec![
            one(step, 9.0, alarm::GOAL_INVESTIGATE_GUARD), one(shot, 13.0, alarm::GOAL_INVESTIGATE),
        ] });
        // (three points 10 m apart along x: the one listening on the first, looking along -z, who it hears and hunts on the last)
        let point = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                                                                    links: links.to_vec(), state: bf_viewer::bf::nav::VALID, cover: None };
        let pts = [point(1, 0.0, &[2]), point(2, 10.0, &[1, 3]), point(3, 20.0, &[2])];
        // (with `noises` heard on their frames: the frame its hunt starts on, None if not in 10 s; the frames of a turn on the spot;
        // those of a walk, which takes it 1 m a frame along the points; and the last frame a walk's goal had)
        let hunt_from = |bots: bool, noises: &[(usize, i64)]| {
            let mut g = bf_viewer::bf::nav::Graph::new(&pts);
            let mut m = Player::new(OTHER);
            m.team = 7;
            m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
            m.router.own.point = Some(0);
            if bots {
                bot(&mut m, &game, &dm_type(p), "bot 1".into());
            } else {
                let mut b = Brain::bare(false);
                b.personality = p;
                m.brain = Some(b);
            }
            let mut foe = Player::new(OTHER);
            foe.team = 7;
            foe.npc = Some(testtools::Npc { id: 2, fight: true, face: 0.0, follow: false });
            foe.position = pts[2].at;
            foe.router.own.point = Some(2);
            let lead = follow::Lead::of(&foe);
            let (mut turned, mut walked, mut walk_end) = (0, 0, 0);
            for k in 1..=150 {
                m.sim_time += DT;
                bot_hunt::next_frame(&mut m, "bot 1");
                for &(_, event) in noises.iter().filter(|n| n.0 == k) {
                    alarm::hear(&mut m, event, alarm::Subject::Contact(lead.who), lead.who);
                }
                let everyone = [follow::Lead::of(&m), lead];
                think(&mut m, &foe, &lead, &[], 1, 0.0, DT, None, &[], &game, 1, Some(&mut g), &everyone, &[], &[]);
                match m.goals.alarm.name() {
                    Some("INVESTIGATE_GUARD: turns") => turned += 1,
                    Some("INVESTIGATE: turns") => walk_end = k,
                    Some(_) => {
                        (walked, walk_end) = (walked + 1, k);
                        m.position.x += 1.0;
                    }
                    None => {}
                }
                if m.goals.hunt.name().is_some() {
                    return (Some(k), turned, walked, walk_end);
                }
            }
            (None, turned, walked, walk_end)
        };
        let (quiet, ..) = hunt_from(true, &[]);
        let quiet = quiet.expect("with no noise it hunts after its delay");
        assert!((quiet as f32 * DT - bot_hunt::HUNT_DELAY).abs() < 1.5 * DT, "at 3 s: frame {quiet}");
        // (a frame's play: the sums of the frames' times round either way)
        let (at, turned, walked, _) = hunt_from(true, &[(10, step)]);
        assert!(turned > 2 && walked == 0, "a footstep only turns it: {turned} frames of a turn, {walked} of a walk");
        assert!(at.is_some_and(|k| k.abs_diff(quiet) <= 1), "and its hunt starts as with no noise (frame {quiet}): {at:?}");
        for noises in [&[(10, shot)][..], &[(10, step), (12, shot)][..]] {
            let (at, _, walked, end) = hunt_from(true, noises);
            assert!(walked > 10, "{noises:?}: a shot walks it to the noise: {walked} frames");
            assert!(at.is_some_and(|k| (k - end).abs_diff(quiet) <= 1), "{noises:?}: a whole delay after the walk's last frame, {end}: {at:?}");
        }
        let (at, turned, ..) = hunt_from(false, &[(10, step)]);
        assert!(turned > 2 && at.is_none(), "a level character turns the same and has no hunt: {turned} frames, {at:?}");
    }

    /// For the tests of what a deathmatch bot does about a noise (#951): the bot on the first of three world points 10 m apart along x, with no more to its
    /// personality than what it does about a footstep (EVT_SOUND_QUIET_UNIDENTIFIED), GOAL_INVESTIGATE_GUARD at `step`, and about a shot
    /// (EVT_SOUND_WEAPON_FIRE), `default`'s GOAL_INVESTIGATE at 13, both one-shots; a hostile on each of the other two points; the points; and the game data.
    fn a_listener(step: f32) -> (Player, [Player; 2], bf_viewer::bf::nav::Graph, Game) {
        use bf_viewer::bf::level::WorldPoint;
        use bf_viewer::bf::personality::{EventEntry, Personality};
        let one = |event, priority, goal| EventEntry { event, priority, h_f167afaa: alarm::ONE_SHOT, goals: vec![(goal, 1.0)], ..Default::default() };
        let p = 0x0bb5_86cf;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        game.personalities.insert(p, Personality { parent: 0, events: vec![
            one(hearing::EVT_SOUND_QUIET_UNIDENTIFIED, step, alarm::GOAL_INVESTIGATE_GUARD), one(hearing::EVT_SOUND_WEAPON_FIRE, 13.0, alarm::GOAL_INVESTIGATE),
        ] });
        let point = |name: u32, x: f32, links: &[u32]| WorldPoint { name, kind: 0xF95A_FB93, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                                                                    links: links.to_vec(), state: bf_viewer::bf::nav::VALID, cover: None };
        let g = bf_viewer::bf::nav::Graph::new(&[point(1, 0.0, &[2]), point(2, 10.0, &[1, 3]), point(3, 20.0, &[2])]);
        let on = |node: u32| {
            let mut u = Player::new(OTHER);
            u.team = 7;
            u.npc = Some(testtools::Npc { id: node + 1, fight: true, face: 0.0, follow: false });
            u.position = g.nodes[node as usize].at;
            u.router.own.point = Some(node);
            u
        };
        let mut m = on(0);
        bot(&mut m, &game, &dm_type(p), "bot 1".into());
        (m, [on(1), on(2)], g, game)
    }

    /// #951, by the brain's own step: a deathmatch bot after whoever hurt it goes on through a shot of someone else's (13, under the hunt's 17
    /// meanwhile), which would send it to the noise; and the look-around it is in as it's hurt ends there and then, here one at 99, a friend's death's rank
    /// (EVT_USER9), which outranks the hunt and the fight. Its event goes with it.
    #[test]
    fn a_hurt_bot_leaves_its_look_around_and_no_noise_takes_it_off() {
        const DT: f32 = 1.0 / 15.0;
        let (look, shot) = (hearing::EVT_SOUND_QUIET_UNIDENTIFIED, hearing::EVT_SOUND_WEAPON_FIRE);
        let (mut m, [other, foe], mut g, game) = a_listener(99.0);
        let (lead, another) = (follow::Lead::of(&foe), follow::Lead::of(&other));
        let sight = [Seen { who: lead.who, team: 7, ..body(0, 20.0, 0.0) }];
        let by = [lead.who];
        // (a frame: what it hears in it, and whether he hurts it; the alarm's goal and the hunt's after it)
        let mut frame = |hears: Option<i64>, hurt: bool| {
            m.sim_time += DT;
            bot_hunt::next_frame(&mut m, "bot 1");
            bot_hunt::hit_by(&mut m, if hurt { &by } else { &[] }, None, &sight, "bot 1");
            if let Some(event) = hears {
                alarm::hear(&mut m, event, alarm::Subject::Contact(another.who), another.who);
            }
            let everyone = [follow::Lead::of(&m), lead, another];
            think(&mut m, &foe, &lead, &[], 1, 0.0, DT, None, &[], &game, 1, Some(&mut g), &everyone, &[], &[]);
            (m.goals.alarm.name(), m.goals.hunt.name())
        };
        assert_eq!(frame(Some(look), false), (Some("INVESTIGATE_GUARD: turns"), None));
        assert_eq!(frame(None, false), (Some("INVESTIGATE_GUARD: turns"), None), "no hurt: it turns on");
        assert_eq!(frame(None, true), (None, Some("BOT_HUNT")), "hurt: after him");
        for _ in 0..5 {
            assert_eq!(frame(Some(shot), false), (None, Some("BOT_HUNT")), "a shot heard");
        }
    }

    /// #951, by the brain's own step: a deathmatch bot goes on after its target through his shots and his steps, where the shot of another takes it off to
    /// the noise; and so does its target's own while the hunt's delay runs and it is after nobody.
    #[test]
    fn a_bot_goes_on_through_the_noises_of_whom_it_hunts() {
        const DT: f32 = 1.0 / 15.0;
        let (step, shot) = (hearing::EVT_SOUND_QUIET_UNIDENTIFIED, hearing::EVT_SOUND_WEAPON_FIRE);
        for hunts in [true, false] {
            let (mut m, [foe, other], mut g, game) = a_listener(9.0);
            let (lead, another) = (follow::Lead::of(&foe), follow::Lead::of(&other));
            // (a frame with a noise of someone's in it: the alarm's goal and the hunt's after it)
            let mut frame = |hears: Option<(i64, Who)>| {
                m.sim_time += DT;
                bot_hunt::next_frame(&mut m, "bot 1");
                if let Some((event, who)) = hears {
                    alarm::hear(&mut m, event, alarm::Subject::Contact(who), who);
                }
                let everyone = [follow::Lead::of(&m), lead, another];
                think(&mut m, &foe, &lead, &[], 1, 0.0, DT, None, &[], &game, 1, Some(&mut g), &everyone, &[], &[]);
                (m.goals.alarm.name(), m.goals.hunt.name())
            };
            if hunts {
                while frame(None).1.is_none() {}
                for event in [step, shot, step, shot] {
                    assert_eq!(frame(Some((event, lead.who))), (None, Some("BOT_HUNT")), "its target's");
                }
            }
            let who = if hunts { another.who } else { lead.who };
            assert_eq!(frame(Some((shot, who))), (Some("INVESTIGATE: turns"), None), "hunts {hunts}");
        }
    }
}
