//! GOAL_THROW_GRENADE (44), the AI's grenade throw, and what posts it (#386, part D of #26;
//! viewer/docs/brain/throw.md "The AI's grenade throw"): a level character's brain throws the
//! grenades its placement gives it at a target it fights. Every function cited is in
//! viewer/docs/code-map/ai.md, "AI"; the reading is todo/26-enemy-behaviour/leads.md §6 and
//! todo/132-mutants/leads.md §5.3, corrected against the asm where it differs (the throw point, the
//! friends' radius, the checks: viewer/docs/brain/throw.md lists them), and checked against take06
//! and take08 of todo/132-mutants (the Uglys' Frags).
//!
//!  - **What posts it** (the sense step, FUN_00044560 through FUN_00044480; `sense`): **EVT_TGT_ENTRENCHED
//!    (18)** when the brain's target is a character a human controls and its own world point is a cover
//!    point (kind 10), held for 3 s (the counter brain+0x60; `ENTRENCHED_AFTER`), posted with the cover
//!    point as the event's object and the target as its subject, while an EVT_ENEMY_SEEN for that target
//!    is in the brain's queue (a fight); **EVT_TGT_IN_GROUP (91)** every 1 s (the timer brain+0x168),
//!    when FUN_00049cf0's single-linkage clusters of the contacts seen now (within 10 m of one
//!    another) have one of at least three: the event's subject is the cluster's member nearest its
//!    centroid (brain+0x454). The personality draws the goal (`default`'s and the guards': 21.5 and
//!    21.75, over the fight's 18). A **cover grenadier** (the quick goal h_e1575d8d of h_032b0602's
//!    EVT_CREATED entry: brain+0x464 bit 2, `State::grenadier`) also pushes the goal from the walk to
//!    its cover point, from ATTACK_COVER's state 7 and from state 8 (play_cover.rs, `push`).
//!  - **The start** (0x34c70; `start`): refused while the cooldown runs (holder+0x24), with no grenade
//!    in the first stack of the inventory's category 2 (FUN_000356b0), or, for a squad brain, with one
//!    left (FUN_00035670); the **throw point** (holder+0x48) is the target's last place (its contact
//!    entry's +0x3c), or, when the event carries a cover point, **6 m from that point along its right
//!    axis, on the side of the target's last place** (0x34e04-0x34f4d: the point's orientation's first
//!    column, FUN_0001fd10, turned to face the target); without a subject, the brain's target now.
//!    Its distance D from the thrower's node position must be 11 m to 40 m (9 m for a cover grenadier;
//!    0x34cfc, [0x3a5510]) and its height within 8 m of the thrower's ([0x3a51b0]); the power is D x
//!    0.025, at most 1 ([0x3a502c]); no friend (a character the team table doesn't make hostile, the
//!    world's two lists, FUN_00034b20) within 18 m of the throw point; and two world rays clear: from
//!    the thrower's node position + 1 m to 80% of the way to the point (at most D x 0.81 long), and from
//!    + 2 m to the middle of the lob, (v + 2 m up) / 2 from the node (at most 1.05 of its length) (0x4ce30,
//!    `nav::clear`). Passed, the AI's throw impulse is on (char+0x748 bit 2, 12 + 18 p^2: FUN_00122ea0,
//!    `grenade::ai_throw_velocity`) and the cooldown is 5 s (2 s in a squad deathmatch, #855).
//!  - **The update** (0x35490): it turns to the throw point until the horizontal angle between its
//!    facing and it is under acos(0.98) = 11.5 degrees (FUN_000337f0 with 0.98: a one-entry route and the
//!    brain's turn), selects the grenade (FUN_00035740) and **uses it** (FUN_00035770 -> the item use
//!    FUN_00121170 with the power): the standing throw (MT 42, `Sc_w1_throw_grenade`, release at 0.67 s;
//!    take06: the use 0.25 s after the goal starts, `SELECT_DELAY`, a fit), a 1 s timer, then
//!    EVT_FRIENDLY_GRENADE_THROWN (54) to the friends within **30 m** (FUN_00023990 with 0x41f00000;
//!    no personality has an entry for 54) and the cooldown **9 s** (0x35638). The goal is done once the
//!    timer is out. Its end (0x35440) clears the impulse bit and the grenadier bit when no grenade is
//!    left.
//!  - **In a squad deathmatch** (the mode h_efb18d28, #855) the cooldown is **2 s** at the start and
//!    after the use, and the brain's handler of EVT_FRIENDLY_GRENADE_THROWN (0x3de17) restarts each
//!    told friend's at 2 s too (elsewhere at 10 s, which Reloaded doesn't do: #855 left the missions
//!    as they were). The mode is the map's in the level list (`find_mode`).
//!  - **The pace record** (#431): the update zeroes its move output and calls FUN_0004d970 in one place
//!    only, the turn (FUN_000337f0 returned 1, 0x3553a: the holder's +0x5c0, 0x33c80, walks a one-entry
//!    route, brain+0x684, toward the throw point). What it asks comes out of the steering's answer
//!    (FUN_000255d0, mask 0): **no call** (the move zeroed) when it answers 2, or 1 and then 2 with the
//!    feelers masked; FUN_0004d970(brain, dir, **1**, 1, 0), a stand, when it answers 1 and then anything
//!    but 2, or when FUN_00033b00 says stand (its test is on the own point's record, whose fields aren't
//!    identified); else FUN_0004d970(brain, dir, **2**, 1, 0), a walk. The selection, the use and the
//!    1 s timer call nothing, so the record's mode asked stays the turn's last: take02's and take10's
//!    runs after the throw show the walk's 2 (`Out::Busy`'s `turning`, `goals::stand_unasked`, the only
//!    branch the demo has) with the level, climbing toward the attack's 4 until then, falling to 2 and
//!    holding there: they begin at RUN at once and dash a notch later, 1.0 s, where a stand's mode 1 had it
//!    fall to a stand and climb again from a walk.
//!  - **What the footage shows** (take06's Uglys): when the item use comes while a one-shot motion plays
//!    (the stand-up from the crouch at cover, motion 46), the throw motion isn't taken (FUN_0012eab0
//!    refuses a motion whose record waits for the current animation, and the mutants' MT 42 has
//!    h_f6a410e6): nothing flies, but the goal's timer and the cooldown run all the same (`Body`).
//!
//! Test hooks: `BF_THROW_LOG=1` (or BF_BRAIN_LOG) prints the posts, the draws, each refusal with its
//! reason, the throw point, the use and its fizzle, the friends told and the goal's end;
//! `BF_TEST_GRENADES=<name>,<label>:<n>[,...][;...]` gives the level character whose brain is named
//! `name` (as BF_BRAIN_LOG names it) that many grenades of that type at its first frame (the tutorial's
//! terrorists carry none); `BF_TEST_AI_THROW=<s>,<name>[;...]` posts EVT_TGT_IN_GROUP for the target of that
//! character's brain at s seconds, as the sense step would with a group in sight (the draw and the start's
//! gates are the game's own: a throw to stage at a given moment, from a cover point's crouch for one);
//! `BF_TEST_GRENADIER=<name>[;...]` makes the level character whose brain is named `name` a cover grenadier
//! (brain+0x464 bit 2), which only e23's ledge Ugly is by its personality, so the pushes of the goal from its
//! cover goal can be run on open ground; `BF_TEST_SQUAD_BRAINS=1` gives the other squads' characters of a
//! match a deathmatch bot's brain where they have none, so their throws can be run (a squad deathmatch's have
//! one from the match's start since #936, but no grenades: `BF_TEST_GRENADES`).

use std::sync::atomic::{AtomicBool, Ordering};

use super::goals::Foe;
use super::*;
use bf_viewer::bf::character::{Game, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::nav::{self, Graph};
use bf_viewer::bf::personality::QG_GRENADIER;

/// The grenade throws' systems: what a frame needs before the brains' step (`before_step`: the map's mode, a
/// squad deathmatch's holds, the hooks BF_TEST_SQUAD_BRAINS and BF_TEST_GRENADES) and the hooks
/// BF_TEST_AI_THROW and BF_TEST_GRENADIER. Three systems as before #855: one more in `Update` moves others'
/// (viewer/docs/testtools/captures.md, #145).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (before_step, post_hook, grenadier_hook).after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
}

/// Whether the map being played is a squad deathmatch map (the mode h_efb18d28), set as it starts
/// (`find_mode`): what picks the throw's cooldowns (`start_cooldown`, `use_cooldown`). A static, as the
/// goal's start and use are called from the brain's step, which has no resource for it.
static SQUAD_DEATHMATCH: AtomicBool = AtomicBool::new(false);

/// `SQUAD_DEATHMATCH`.
fn squad_deathmatch() -> bool {
    SQUAD_DEATHMATCH.load(Ordering::Relaxed)
}

/// Whether `map` is one of the game's squad deathmatch maps (campaign-bf.xmb `Type` h_efb18d28, by its
/// file or one of its zones, as play_damage.rs `multiplayer_map`).
pub(super) fn squad_deathmatch_map(game: &Game, map: &str) -> bool {
    let map = map.to_lowercase();
    game.campaign.iter().any(|l| l.kind == LEVEL_SQUAD_DEATHMATCH && (l.file == map || l.zones.contains(&map)))
}

/// Sets `SQUAD_DEATHMATCH` when the map being played is another than `seen`'s (a map's start), logged with
/// BF_THROW_LOG, and returns it: whether the map being played is a squad deathmatch one.
fn find_mode(map: Option<&CurrentMap>, game: &Game, seen: &mut Option<String>) -> bool {
    if let Some(map) = map.map(|m| m.0.as_str()).filter(|&m| seen.as_deref() != Some(m)) {
        *seen = Some(map.to_string());
        let sdm = squad_deathmatch_map(game, map);
        SQUAD_DEATHMATCH.store(sdm, Ordering::Relaxed);
        if sdm && log_on() {
            println!("throw: a squad deathmatch: the AI's throws cool down {SDM_COOLDOWN} s, and a throw holds its friends' as long");
        }
    }
    squad_deathmatch()
}

/// GOAL_THROW_GRENADE (44, the GOAL_ name table 0x3bcbb4) and the events it concerns (the EVT_ table
/// 0x3bdb9c): EVT_CREATED (2: h_032b0602's entry with the quick goal), EVT_TGT_ENTRENCHED (18),
/// EVT_TGT_IN_GROUP (91) and EVT_FRIENDLY_GRENADE_THROWN (54).
pub const GOAL_THROW_GRENADE: i64 = 44;
const EVT_CREATED: i64 = 2;
pub const EVT_TGT_ENTRENCHED: i64 = 18;
pub const EVT_TGT_IN_GROUP: i64 = 91;
const EVT_FRIENDLY_GRENADE_THROWN: i64 = 54;
/// EVT_ENEMY_SEEN's priority in a fight (18): an entry has to be over it to interrupt the attack goal
/// (play_fallback.rs `FIGHT_PRIORITY`).
const FIGHT_PRIORITY: f32 = 18.0;

/// FUN_00044560's counter: the human target's own point a cover point this long (s) posts
/// EVT_TGT_ENTRENCHED (the compare with [0x39a848] = 3.0 at 0x44644; the counter is reset at the
/// post, 0x44659, and whenever the condition fails, 0x446d8).
const ENTRENCHED_AFTER: f32 = 3.0;
/// The IN_GROUP timer (brain+0x168, length 1.0: 0x4470d-0x44719) is set at each evaluation. The demo
/// adds one 30 Hz game step (`AI_STEP`) to it: take06's four intervals between the Frags' uses (10.13,
/// 9.28, 9.24, 9.26 game seconds) and take08's three (9.4 to 10.2) are whole numbers of a period of
/// about 1.03 s, 9 of them just over the 9 s cooldown and the use's 0.25 s delay (9.3 s), where a period
/// of exactly 1.0 s would have had the second throw 10 s after the first every time. The extra step is
/// the timer's expiry being seen by the sense step one step after the tick that runs it out: a fit.
/// The frame's overshoot is carried into the next period (`sense`), so the cadence is the same at the
/// capture's 15 Hz as at 60 Hz: nine periods, 9.3 s, between two throws.
const GROUP_EVERY: f32 = 1.0;
const AI_STEP: f32 = 1.0 / 30.0;
/// FUN_00049cf0: two seen contacts are of one cluster when the square of their distance is under 100
/// ([0x3a4fec]: 10 m); a cluster of at least GROUP_MIN (`cmp eax, 3; jb`, 0x4a013-0x4a01a) is a group.
const GROUP_RADIUS_SQ: f32 = 100.0;
const GROUP_MIN: usize = 3;

/// The start's gates: the shortest throw, 11 m (0x34cfc: 0x41300000), 9 m for a cover grenadier
/// (0x34d06: 0x41100000), the longest 40 m ([0x3a5510], tested at 0x350e2), the height band 8 m
/// ([0x3a51b0], 0x35009), the power per metre 0.025 ([0x3a502c], 0x35091), and the radius round the
/// throw point that no friend may be in, 18 m (0x350f7: 0x41900000, FUN_00034b20).
const MIN_RANGE: f32 = 11.0;
const MIN_RANGE_GRENADIER: f32 = 9.0;
const MAX_RANGE: f32 = 40.0;
const MAX_HEIGHT: f32 = 8.0;
const POWER_PER_M: f32 = 0.025;
const FRIENDS_CLEAR: f32 = 18.0;
/// How far from the cover point the throw point is, along its right axis (0x34ece: 0x40c00000).
const SIDE_REACH: f32 = 6.0;
/// The two rays of the start (0x4ce30 at 0x3522f and 0x353c2): the first from the node + 1 m up to
/// 0.8 of the way to the point (0x3f4ccccd), at most D x 0.81 long ([0x3a550c]); the second from the
/// node + 2 m (0x40000000) to the node + half of (the way + 2 m up) (0x3f000000), at most its length
/// x 1.05 ([0x3a5508]).
const RAY_FROM: f32 = 1.0;
const RAY_SHARE: f32 = 0.8;
const RAY_LONG: f32 = 0.81;
const LOB_FROM: f32 = 2.0;
const LOB_HALF: f32 = 0.5;
const LOB_LONG: f32 = 1.05;
/// The cooldown the start leaves (0x35405: 5.0) and the one the use sets (0x35638: 9.0; 1.0 for a
/// throw at an explicit point, 0x355bc, which the demo has none of), outside squad deathmatch.
const START_COOLDOWN: f32 = 5.0;
const COOLDOWN: f32 = 9.0;
/// The cooldown in squad deathmatch (the mode h_efb18d28, #855): the start's (0x353d5-0x3540c: 2.0 in
/// that mode, else 5.0), the use's (0x355a9-0x3563d: 2.0, else 9.0) and the one the brain's handler of
/// EVT_FRIENDLY_GRENADE_THROWN restarts for each friend told (0x3de17: FUN_000124f0 with 2.0 at
/// 0x3de34, else 10.0 at 0x3de4f; Reloaded holds the friends in squad deathmatch alone).
const SDM_COOLDOWN: f32 = 2.0;
/// The update's facing test (FUN_000337f0's cosine, 0x35503: 0x3f7ae148, 0.98) and the use's timer
/// (0x355a9: 1.0): the goal is done when it runs out.
const FACING_COS: f32 = 0.98;
const USE_TIMER: f32 = 1.0;
/// EVT_FRIENDLY_GRENADE_THROWN's radius (0x355f1: 0x41f00000).
const FRIENDS_TOLD: f32 = 30.0;
/// The time from the goal's start to the item use, 0.25 s: take06's five throws (the goal's first
/// row of the watch to the 0x357e0 hit) came 0.25 s apart each, with the facing a different amount
/// off. A fit: the selection (FUN_00035740 asks for the pair, FUN_000357e0 asks if it is the selected
/// one) is the likely cause, not read.
const SELECT_DELAY: f32 = 0.25;

/// The cooldown a throw's start leaves (`begin`), in squad deathmatch (`sdm`) or not.
fn start_cooldown(sdm: bool) -> f32 {
    if sdm { SDM_COOLDOWN } else { START_COOLDOWN }
}

/// The cooldown a throw's use sets (`use_grenade`), in squad deathmatch (`sdm`) or not.
fn use_cooldown(sdm: bool) -> f32 {
    if sdm { SDM_COOLDOWN } else { COOLDOWN }
}

/// A character's throw state (`Goals::throw`): the sense step's clocks, the events it posted that the
/// goal machine hasn't taken, the cooldown, the grenades it carries and the goal while it runs.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// the personality's EVT_CREATED entry has been looked at (`init`)
    init: bool,
    /// brain+0x464 bit 2, the cover grenadier (h_e1575d8d): the personality's EVT_CREATED entry gave it
    /// the quick goal; it is cleared when the last grenade is gone (the goal's end, 0x35470)
    pub grenadier: bool,
    /// brain+0x60: how long the human target's own point has been a cover point (s)
    entrenched: f32,
    /// brain+0x168: the IN_GROUP timer's time left (s); None before the first evaluation
    group: Option<f32>,
    /// holder+0x24: the cooldown's time left (s; 0 ready)
    cooldown: f32,
    /// in a squad deathmatch, the friends this frame's use told of the throw, whose own throws
    /// `hold_friends` holds
    told: Vec<Who>,
    /// the events posted and not yet taken (the brain's heap)
    posted: Vec<Posted>,
    /// the grenades it carries: (the item type, how many), the placement's `<inventory>` items (the
    /// ammo among them: `slot` takes the grenade types)
    pub stock: Vec<(u32, i64)>,
    /// the goal while it runs
    goal: Option<Goal>,
    /// when a cover grenadier's refused push was last logged (the walk asks every frame: `push`)
    push_logged: f32,
}

/// How often (s) a cover grenadier's refused push is logged: the log's own, not the game's.
const PUSH_LOG_EVERY: f32 = 0.5;

/// An event the sense step posted: its id, the subject (the goal record's +0x58, the target) and the
/// object (its +0x14: the cover point's node).
#[derive(Clone, Copy, Debug)]
struct Posted {
    event: i64,
    subject: Option<Who>,
    object: Option<u32>,
}

/// GOAL_THROW_GRENADE while it runs: where it throws (holder+0x48) and how hard (holder+0x44), the
/// grenade (its type), how long since it started and, once used, the timer's time left (holder+0x34).
#[derive(Clone, Debug)]
struct Goal {
    at: Vec3,
    power: f32,
    kit: u32,
    /// the time since the start, counted until the use (`SELECT_DELAY`), and the whole goal's (the
    /// pushed goal's lifetime, `cover::THROW_LIFETIME`)
    age: f32,
    total: f32,
    used: Option<f32>,
    /// pushed by the cover's grenadier (FUN_00024540, its sixth argument 1.3: the record's life in
    /// seconds, 0x37e07 ends a goal whose +0x84 has run out): the goal under it is resumed, not started
    /// again
    pushed: bool,
}

/// What a frame of the goal came to for `think`: not on, or standing to throw. `face` is the yaw of the
/// throw point (the view's, `Player::cam_yaw`, which the body follows and the grenade leaves along);
/// `aim` is set until the grenade is used (the character turns with its gun up, as at a target; the
/// throw clip's own turn takes over from the use). `turning` is set while the facing test fails
/// (FUN_000337f0 returned 1, 0x3553a): that frame the game's update runs the holder's +0x5c0 (0x33c80), which
/// asks FUN_0004d970 for a **walk** (mode 2, clamp 1, place 0: 0x33e3e-0x33e4a; a stand or nothing by the
/// steering's answer, the module notes), so the demo's pace record's mode asked is 2; every other frame of
/// the goal (the grenade's selection, the use, the 1 s timer) the update returns without a call of
/// FUN_0004d970, and the record keeps the mode the last call wrote (#431, `goals::stand_unasked`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    Off,
    Busy { face: f32, aim: bool, turning: bool },
}

impl State {
    /// The fight is over (no contact left): the sense step's counters and the heap's events go; the
    /// cooldown, the grenades and a goal under way stay (the brain's timers and inventory, the goal's own
    /// update).
    pub fn fight_over(&mut self) {
        self.entrenched = 0.0;
        self.group = None;
        self.posted.clear();
    }

    /// Whether the goal runs.
    pub fn running(&self) -> bool {
        self.goal.is_some()
    }

    /// Give the character `n` grenades (or other items) of type `kind` more (the placement's
    /// `<h_10dd6db2 name count>`, `brain::spawned`; BF_TEST_GRENADES).
    pub fn give(&mut self, kind: u32, n: i64) {
        match self.stock.iter_mut().find(|s| s.0 == kind) {
            Some(s) => s.1 += n,
            None => self.stock.push((kind, n)),
        }
    }

    /// The grenade FUN_000356b0 finds: the first stack with a count in the inventory's category 2 (IG_GRENADE),
    /// in the store's order (the types' index h_e5f51266): its type's kit index and the stack's.
    fn slot(&self, kits: &[grenade::GrenadeKit]) -> Option<(usize, usize)> {
        self.stock.iter().enumerate().filter(|(_, s)| s.1 > 0)
            .filter_map(|(i, s)| kits.iter().position(|k| k.def.name == s.0 && k.def.group_type == IG_GRENADE).map(|k| (i, k)))
            .min_by_key(|&(_, k)| kits[k].def.item_index)
    }
}

/// IG_GRENADE, the inventory's category of the thrown grenades (the IG_ table 0x3be590).
const IG_GRENADE: i64 = 2;

/// Whether BF_THROW_LOG or BF_BRAIN_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_THROW_LOG").is_ok() || std::env::var("BF_BRAIN_LOG").is_ok())
}

/// The world's ray as the route code asks it (FUN_0004ce30): true when clear (play_goals.rs).
fn ray(a: Vec3, b: Vec3, max: f32) -> bool {
    let arena = world::arena();
    super::nav::clear(arena.as_deref(), a, b, max)
}

/// The cover grenadier bit from the personality's EVT_CREATED entry, once (the brain's first event,
/// whose quick goal FUN_0003a4a0 takes).
pub fn init(m: &mut Player, game: &Game, personality: u32) {
    let st = &mut m.goals.throw;
    if !std::mem::replace(&mut st.init, true) && game.personality_entry(personality, EVT_CREATED).is_some_and(|e| e.has_quick(QG_GRENADIER)) {
        st.grenadier = true;
    }
}

/// One frame of the grenade throw for the brain of `m` (see the module notes): its clocks, the sense
/// step's posts, the goal machine's take of an event and the goal's update. `cover`: its cover fields
/// (the hook keeps EVT_TGT_ENTRENCHED while it holds out of the point's cover, an event-started goal
/// ends the cover goal and the cover is started again after it), `g` the level's points (None on the
/// test map's floor, where nothing is entrenched and no cover point is to be had), `foe` its target,
/// `ctx` the cover goals' view of the fight (None with no contact), `everyone` the frame's characters.
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, cover: &mut cover::Cover, mut g: Option<&mut Graph>, game: &Game, kits: &[grenade::GrenadeKit], personality: u32, foe: Option<Foe>,
           ctx: Option<&cover::Ctx>, everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
    {
        let st = &mut m.goals.throw;
        st.cooldown = (st.cooldown - dt).max(0.0);
        if let Some(t) = st.group.as_mut() {
            *t -= dt;
        }
    }
    if let Some(c) = ctx {
        sense(m, g.as_deref(), foe, c, label, dt);
    }
    let sdm = squad_deathmatch();
    take(m, cover, g.as_deref_mut(), game, kits, personality, foe, ctx, everyone, label, sdm);
    update(m, kits, everyone, label, dt, sdm)
}

/// FUN_00044560, the sense step's two posts. **EVT_TGT_ENTRENCHED**: a brain in a fight (an
/// EVT_ENEMY_SEEN for its target is queued, 0x44674-0x44697) whose target is a character a human
/// controls (FUN_00112800) with an own world point that is a cover point (kind 10, 0x445dd-0x445ed): the
/// counter runs (brain+0x60 += the frame's time) and, at 3 s, is reset and the event posted, with the target as
/// its subject and the cover point as its object, unless one is queued; the counter is reset at any
/// frame the condition fails. (An AI target is entrenched while its brain is in a cover goal or a
/// stun, a knock-down or ATTACK_REPOS: the squad has no brain goals in the demo.) **EVT_TGT_IN_GROUP**:
/// every GROUP_EVERY (the timer set at each evaluation) FUN_00049cf0's clusters of the contacts seen now:
/// the member of the largest one (three or more) nearest its centroid is the event's subject.
fn sense(m: &mut Player, g: Option<&Graph>, foe: Option<Foe>, ctx: &cover::Ctx, label: &str, dt: f32) {
    let fight = m.goals.attack.is_some();
    let now = m.sim_time;
    let cover_point = foe.filter(|f| f.human).and_then(|f| f.point).filter(|&p| g.is_some_and(|g| g.nodes[p as usize].kind == nav::kind::COVER));
    let st = &mut m.goals.throw;
    match (cover_point, foe) {
        (Some(p), Some(f)) if fight => {
            st.entrenched += dt;
            if st.entrenched >= ENTRENCHED_AFTER {
                // (the game's counter is reset at the post, 0x44659, at its 30 Hz tick: the frame's overshoot is carried,
                // so the cadence doesn't depend on the frame time)
                st.entrenched = (st.entrenched - ENTRENCHED_AFTER).min(dt);
                if !st.posted.iter().any(|e| e.event == EVT_TGT_ENTRENCHED) {
                    st.posted.push(Posted { event: EVT_TGT_ENTRENCHED, subject: Some(f.who), object: Some(p) });
                    if log_on() {
                        let at = g.map_or(Vec3::ZERO, |g| g.nodes[p as usize].at);
                        println!("t={now:.2} brain {label}: EVT_TGT_ENTRENCHED (18): {:?} has stood on a cover point ({:.1}, {:.1}) for {ENTRENCHED_AFTER} s", f.who, at.x, at.z);
                    }
                }
            }
        }
        _ => st.entrenched = 0.0,
    }
    if st.group.is_none_or(|t| t <= 0.0) {
        // (the frame's overshoot of the timer is carried, so the period doesn't depend on the frame time)
        let over = st.group.map_or(0.0, |t| t.max(-dt));
        st.group = Some(GROUP_EVERY + AI_STEP + over);
        if let Some((who, centre, size)) = cluster(&ctx.contacts) {
            if !st.posted.iter().any(|e| e.event == EVT_TGT_IN_GROUP) {
                st.posted.push(Posted { event: EVT_TGT_IN_GROUP, subject: Some(who), object: None });
                if log_on() {
                    println!("t={now:.2} brain {label}: EVT_TGT_IN_GROUP (91): {size} seen contacts within 10 m of one another, {who:?} nearest their centre ({:.1}, {:.1})", centre.x, centre.z);
                }
            }
        }
    }
}

/// FUN_00049cf0 over the contacts seen now (entry kind 1, +0x80 bit 5): each contact joins every cluster
/// that has a member within 10 m of it (the squared distance under 100, 0x49e5f) and starts one of its
/// own when it joined none; the first of the largest (a later one replaces it only when bigger) is
/// the group when it holds three or more; its members' mean position is the centroid, and the member
/// nearest it (the first of equals) the subject. The contacts' positions are their node positions (the
/// hips). The member, the centre and the cluster's size.
fn cluster(contacts: &[cover::Contact]) -> Option<(Who, Vec3, usize)> {
    let seen: Vec<&cover::Contact> = contacts.iter().filter(|c| c.seen).collect();
    let mut clusters: Vec<Vec<&cover::Contact>> = vec![];
    for c in &seen {
        let mut joined = false;
        for cl in clusters.iter_mut() {
            if cl.iter().any(|o| o.hips.distance_squared(c.hips) < GROUP_RADIUS_SQ) {
                cl.push(c);
                joined = true;
            }
        }
        if !joined {
            clusters.push(vec![c]);
        }
    }
    let mut best: Option<&Vec<&cover::Contact>> = None;
    for cl in &clusters {
        if best.is_none_or(|b| cl.len() > b.len()) {
            best = Some(cl);
        }
    }
    let best = best.filter(|b| b.len() >= GROUP_MIN)?;
    let centre = best.iter().map(|c| c.hips).sum::<Vec3>() / best.len() as f32;
    let mut nearest: Option<(&cover::Contact, f32)> = None;
    for c in best {
        let d = c.hips.distance_squared(centre);
        if nearest.is_none_or(|(_, n)| d < n) {
            nearest = Some((c, d));
        }
    }
    nearest.map(|(c, _)| (c.who, centre, best.len()))
}

/// What the goals the brain holds leave of the posted `events`: `held` is the priority they hold (`goals::held`: GOAL_ALERT's
/// 26, a hide's 27 when it was drawn for an event 93 and 15.1 when for EVT_USER1; None when neither runs), and the events **over**
/// it stay (`priority` is the personality's entry for each: `default`'s and the guards' give EVT_TGT_IN_GROUP 21.5 and
/// EVT_TGT_ENTRENCHED 21.75); those at or under it go, as FUN_0001b4b0's second pass takes an event that isn't the queue's front
/// out at the AI step's end (the machine's front being the held goal's own event). Answers how many went. (#453's review: a
/// hide for USER1 held 15.1, not 27, and the throw's events outrank it.)
fn outranking(events: &mut Vec<Posted>, held: Option<f32>, priority: impl Fn(&Posted) -> f32) -> usize {
    let Some(held) = held else { return 0 };
    let before = events.len();
    events.retain(|e| priority(e) > held);
    before - events.len()
}

/// The goal machine takes the events the sense step posted (FUN_0003b580): not while a hit reaction
/// plays or EVT_SHOT_AT's GOAL_DODGE runs over the attack goal (goals of the uninterruptible class 0x30,
/// FUN_0003abe0 at 0x3b3bc-0x3b3e1: `restart::dodging`, #385), highest priority first; the personality's entry for it (over the
/// fight's 18: `default`'s and the guards' have 21.5 and 21.75, with GOAL_THROW_GRENADE alone), its draw
/// (FUN_00054c40), the goal's start, which an event it refuses is struck out of (FUN_00054bc0) and
/// dropped. The cover goal's hook keeps EVT_TGT_ENTRENCHED out while it is in states 3, 4, 7 or 8
/// (`cover::takes`). GOAL_ALERT and GOAL_HIDE hold the machine against the events at or under the priority
/// they hold (`goals::held`: ALERT's 26, a hide's event's 27 or 15.1): those events go, the ones over it are
/// taken. A goal started ends the goals it interrupts (FUN_0003b750 calls the running goal's end first:
/// `begin`), which start again when it is done (a hide's is erased, with no resume).
#[allow(clippy::too_many_arguments)]
fn take(m: &mut Player, cover: &mut cover::Cover, mut g: Option<&mut Graph>, game: &Game, kits: &[grenade::GrenadeKit], personality: u32, foe: Option<Foe>,
        ctx: Option<&cover::Ctx>, everyone: &[follow::Lead], label: &str, sdm: bool) {
    if m.goals.throw.posted.is_empty() || enemies::reacting(m) || restart::dodging(m) {
        return;
    }
    let mut events = std::mem::take(&mut m.goals.throw.posted);
    let priority = |e: &Posted| game.personality_entry(personality, e.event).map_or(f32::MIN, |x| x.priority);
    // (a goal the brain holds at an event's priority or over it keeps the goal machine: GOAL_ALERT's 26 (#389) and GOAL_HIDE's 27
    // for an event 93 (#453) are over the throw's events, 21.5 and 21.75, which with the one-shot decay aren't the queue's front at
    // the step's end and go, FUN_0001b4b0's second pass. GOAL_HIDE for EVT_USER1 holds only its 15.1, under them: they are taken,
    // and `begin` ends the hide as any goal an event starts over it)
    if outranking(&mut events, goals::held(m), &priority) > 0 && log_on() {
        println!("t={:.2} brain {label}: the throw's events dropped: {} outranks them", m.sim_time, goals::held_name(m));
    }
    events.sort_by(|a, b| priority(b).total_cmp(&priority(a)));
    for ev in events {
        let Some(entry) = game.personality_entry(personality, ev.event).filter(|e| e.priority > FIGHT_PRIORITY) else {
            if log_on() {
                println!("t={:.2} brain {label}: event {} has no entry over the fight's priority in personality h_{personality:08x}: nothing drawn", m.sim_time, ev.event);
            }
            continue;
        };
        if ev.event == EVT_TGT_ENTRENCHED && super::cover::takes(cover, ev.event) {
            if log_on() {
                println!("t={:.2} brain {label}: EVT_TGT_ENTRENCHED kept by its cover goal's hook (FUN_000313e0), nothing drawn", m.sim_time);
            }
            continue;
        }
        let mut refused: Vec<i64> = vec![];
        loop {
            let u = m.random(1_000_000) as f32 / 1_000_000.0;
            let Some(goal) = entry.draw(u, &refused) else { break };
            if goal != GOAL_THROW_GRENADE {
                if log_on() {
                    println!("t={:.2} brain {label}: event {} draws goal {goal}: not run by the demo", m.sim_time, ev.event);
                }
                break;
            }
            match start(m, g.as_deref(), kits, &ev, foe, ctx, everyone, label, false) {
                Ok(goal) => {
                    begin(m, cover, g.as_deref_mut(), goal, label, false, sdm);
                    return;
                }
                Err(why) => {
                    if log_on() {
                        println!("t={:.2} brain {label}: event {} draws GOAL_THROW_GRENADE: refused, {why}", m.sim_time, ev.event);
                    }
                    refused.push(goal);
                }
            }
        }
    }
}

/// A cover grenadier's push of GOAL_THROW_GRENADE (FUN_00024540 from ATTACK_COVER's walk, state 7 or
/// state 8, play_cover.rs `Cover::throw_asked`): the goal with the brain's own target and no object, so
/// the throw point is where the target is now; states 7 and 8 clear the cooldown first (`reset`). The
/// cover goal under it is paused, not ended: it goes on when the throw is done. Not with a goal
/// already running or while a hit reaction plays. Whether the goal started: FUN_00024540 in mode 1
/// dispatches the pushed goal's start and returns its value, popping the record of one that refuses
/// (0x24540's `local_294 != 1` branch), and the walk sets brain+0x534 bit 8 only on a 1 (0x31308-0x3132d),
/// so it asks again every frame until the start accepts (`Cover::thrown_on_walk`). A refusal is logged at
/// most every `PUSH_LOG_EVERY` s, the walk asking each frame.
#[allow(clippy::too_many_arguments)]
pub fn push(m: &mut Player, cover: &mut cover::Cover, g: Option<&mut Graph>, kits: &[grenade::GrenadeKit], foe: Option<Foe>, ctx: Option<&cover::Ctx>,
            everyone: &[follow::Lead], label: &str, reset: bool) -> bool {
    if m.goals.throw.goal.is_some() || enemies::reacting(m) {
        return false;
    }
    if reset {
        m.goals.throw.cooldown = 0.0;
    }
    let ev = Posted { event: GOAL_THROW_GRENADE, subject: None, object: None };
    match start(m, g.as_deref(), kits, &ev, foe, ctx, everyone, label, true) {
        Ok(goal) => {
            begin(m, cover, g, goal, label, true, squad_deathmatch());
            true
        }
        Err(why) => {
            let now = m.sim_time;
            if log_on() && now - m.goals.throw.push_logged >= PUSH_LOG_EVERY {
                m.goals.throw.push_logged = now;
                println!("t={now:.2} brain {label}: its cover grenadier's push of GOAL_THROW_GRENADE refused, {why}");
            }
            false
        }
    }
}

/// GOAL_THROW_GRENADE's start (0x34c70), for the goal record `ev` (the event's subject and object; none
/// for a push): the gates in the order of the asm, and the goal with its throw point and power when they
/// pass. The cooldown and the impulse bit are set by `begin`.
#[allow(clippy::too_many_arguments)]
fn start(m: &Player, g: Option<&Graph>, kits: &[grenade::GrenadeKit], ev: &Posted, foe: Option<Foe>, ctx: Option<&cover::Ctx>, everyone: &[follow::Lead],
         label: &str, pushed: bool) -> Result<Goal, String> {
    let st = &m.goals.throw;
    if st.cooldown > 0.0 {
        return Err(format!("its cooldown has {:.1} s to run", st.cooldown));
    }
    let Some((_, k)) = st.slot(kits) else { return Err("no grenade in its inventory (FUN_000356b0)".into()) };
    let min = if st.grenadier { MIN_RANGE_GRENADIER } else { MIN_RANGE };
    let hips = missile::root_point(m);
    let contacts: &[cover::Contact] = ctx.map_or(&[], |c| &c.contacts[..]);
    // the throw point (0x34d38-0x34fbd): the subject's last place, or 6 m from the cover point the event
    // carries; without a subject the brain's target where it is now
    let (at, how) = match ev.subject {
        Some(w) => match contacts.iter().find(|c| c.who == w) {
            Some(c) => match ev.object.and_then(|p| g.and_then(|g| g.nodes.get(p as usize))).filter(|n| n.kind == nav::kind::COVER).and_then(|n| n.cover_point.map(|cp| (n.at, cp))) {
                Some((point, cp)) => (side_point(point, cp.right(), c.last), "6 m from its cover point, on the target's side"),
                None => (c.last, "its last place"),
            },
            None => match everyone.iter().find(|l| l.who == w) {
                Some(l) => (l.at, "its place"),
                None => return Err("its subject is gone".into()),
            },
        },
        None => match foe.and_then(|f| contacts.iter().find(|c| c.who == f.who).map(|c| c.hips).or(Some(f.at))) {
            Some(p) => (p, "its target's place"),
            None => return Err("no target (FUN_00049ca0)".into()),
        },
    };
    let v = at - hips;
    if (at.y - hips.y).abs() > MAX_HEIGHT {
        return Err(format!("its throw point is {:.1} m above or below it (over {MAX_HEIGHT})", at.y - hips.y));
    }
    let d = v.length();
    if d < min || d > MAX_RANGE {
        return Err(format!("its throw point ({:.1}, {:.1}) is {d:.1} m off ({min}-{MAX_RANGE} m)", at.x, at.z));
    }
    if let Some(l) = friend_near(m, at, everyone) {
        return Err(format!("{:?}, not hostile to it, is within {FRIENDS_CLEAR} m of its throw point (FUN_00034b20)", l.who));
    }
    let (a, b) = (hips + v * RAY_SHARE, hips + Vec3::Y * RAY_FROM);
    if !ray(b, a, d * RAY_LONG) {
        return Err("the world blocks the first 80% of the throw (0x4ce30)".into());
    }
    let (c, mid) = (hips + Vec3::Y * LOB_FROM, hips + (v + Vec3::Y * LOB_FROM) * LOB_HALF);
    if !ray(c, mid, c.distance(mid) * LOB_LONG) {
        return Err("the world blocks the lob's first half (0x4ce30)".into());
    }
    let power = power_of(d);
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_THROW_GRENADE starts: {how} ({:.1}, {:.1}, {:.1}), {d:.1} m off, power {power:.2}{}; cooldown {} s",
                 m.sim_time, at.x, at.y, at.z, if pushed { " (pushed by its cover goal)" } else { "" }, start_cooldown(squad_deathmatch()));
    }
    Ok(Goal { at, power, kit: kits[k].def.name, age: 0.0, total: 0.0, used: None, pushed })
}

/// The throw point beside a cover point (0x34e04-0x34f4d): `point` + 6 m along its right axis `right`
/// (the orientation's first column), turned to the side of `last`, where the target was last seen:
/// the axis as it is when the dot of the way from the point to `last` with it is over 0, else minus it.
fn side_point(point: Vec3, right: Vec3, last: Vec3) -> Vec3 {
    let dir = if (last - point).dot(right) > 0.0 { right } else { -right };
    point + dir * SIDE_REACH
}

/// The throw's power (0x35091): the distance times 0.025, at most 1.
fn power_of(d: f32) -> f32 {
    (d * POWER_PER_M).min(1.0)
}

/// FUN_00034b20: a living character other than `m` whom the team table doesn't make hostile to `m` (a
/// friend or a neutral) within 18 m of `at` (the squared distance under the squared radius).
fn friend_near<'a>(m: &Player, at: Vec3, everyone: &'a [follow::Lead]) -> Option<&'a follow::Lead> {
    let me = m.who();
    everyone.iter().find(|l| l.alive && l.who != me && !damage::hostile(l.team, m.team) && l.at.distance_squared(at) < FRIENDS_CLEAR * FRIENDS_CLEAR)
}

/// The goal starts (FUN_0003b750's push, or FUN_00024540's for the cover's): the cooldown 5 s (0x35405; 2 s
/// in squad deathmatch),
/// the impulse bit on (0x353ce), the interrupted goals ended unless the cover grenadier pushed it: the cover
/// goal's end (0x2f900, DEBUG1's 0x36b50: the point unclaimed, the crouch let go), the attack's approach and
/// pursuit, a walk away (ATTACK_FALLBACK, MOVE_BACK) or home (PATH_TOWARD_HOME): each starts again when it
/// is done. A running GOAL_HIDE for EVT_USER1 (15.1, under the throw's events) is ended and erased like the
/// others (FUN_0003b750 calls the running goal's end, 0x3b7ad; no resume: `hide::erase`, #453); a hide for an
/// event 93 (27) is never running here, `take` having dropped the events. `sdm`: in a squad deathmatch.
fn begin(m: &mut Player, cover: &mut cover::Cover, g: Option<&mut Graph>, goal: Goal, label: &str, pushed: bool, sdm: bool) {
    m.goals.throw.cooldown = start_cooldown(sdm);
    m.goals.throw.goal = Some(goal);
    m.ai_throw = true;
    if !pushed {
        let mut g = g;
        super::cover::end(cover, m, g.as_deref_mut());
        // (the fallback's walk first: `took_over` drops it without the goal's end)
        fallback::interrupted(m, g.as_deref_mut(), label, "GOAL_THROW_GRENADE");
        hide::erase(m, g.as_deref_mut(), label, "GOAL_THROW_GRENADE's event outranks it");
        m.goals.took_over();
        if let Some(g) = g {
            routes::stop(m, g);
        }
        m.router.stop = None;
    }
}

/// GOAL_THROW_GRENADE's update (0x35490). With the use done, its 1 s timer (holder+0x34) runs: out, the goal
/// is done. Else the facing test: the throw point's horizontal direction against the facing the sensor
/// gives (+0x30: the demo's view, `Player::cam_yaw`, which this goal turns to the throw point at once as an
/// AI's aim is; the body follows it with the gun on it, and the throw clip turns it the rest), under
/// acos(0.98) off it goes on to the use (after SELECT_DELAY), over it the character turns (`Out::Busy`'s
/// `face`, and `turning`: the frame the game's update runs the holder's +0x5c0, which asks the pace record for a
/// walk) and stands. The use (`use_grenade`) sets the timer 1 s, tells the friends within 30 m and sets the
/// cooldown 9 s (2 s in squad deathmatch, `sdm`, and theirs). The throw point stays the view while the throw
/// plays, so the grenade leaves toward it.
fn update(m: &mut Player, kits: &[grenade::GrenadeKit], everyone: &[follow::Lead], label: &str, dt: f32, sdm: bool) -> Out {
    let Some(mut goal) = m.goals.throw.goal.take() else { return Out::Off };
    goal.total += dt;
    // (a pushed goal lives 1.3 s: the update is not asked again once the record's life is out)
    if goal.pushed && goal.total >= cover::THROW_LIFETIME && goal.used.is_none() {
        if log_on() {
            println!("t={:.2} brain {label}: its pushed GOAL_THROW_GRENADE ran out its {} s before the use", m.sim_time, cover::THROW_LIFETIME);
        }
        finish(m, &goal, kits, label);
        return Out::Off;
    }
    let to = goal.at - missile::root_point(m);
    let face = (-to.x).atan2(-to.z);
    if let Some(left) = goal.used.as_mut() {
        *left -= dt;
        if *left <= 0.0 {
            finish(m, &goal, kits, label);
            return Out::Off;
        }
        m.goals.throw.goal = Some(goal);
        return Out::Busy { face, aim: false, turning: false };
    }
    goal.age += dt;
    // (FUN_000337f0 at 0x35535: facing the throw point within acos(0.98) is its 0, the turn its 1)
    let facing = facing_ok(m.cam_yaw, to);
    if !facing || goal.age < SELECT_DELAY {
        m.goals.throw.goal = Some(goal);
        return Out::Busy { face, aim: true, turning: !facing };
    }
    goal.used = Some(USE_TIMER);
    use_grenade(m, kits, &goal, everyone, label, sdm);
    m.goals.throw.goal = Some(goal);
    Out::Busy { face, aim: false, turning: false }
}

/// FUN_000337f0's test: the horizontal direction of `to` (FUN_0004c530: y zeroed, normalised; nothing to
/// turn to when it has no length) against the facing of a character at `yaw` (the demo's yaw 0 faces -z)
/// at least FACING_COS.
fn facing_ok(yaw: f32, to: Vec3) -> bool {
    let dir = Vec2::new(to.x, to.z);
    if dir.length_squared() < 1.192_092_9e-7 {
        return true;
    }
    Vec2::new(-yaw.sin(), -yaw.cos()).dot(dir.normalize()) >= FACING_COS
}

/// The use (0x355a4: FUN_00035770 -> FUN_00121170 with the power at brain+0x84, then the timer 1 s, 0x355a9;
/// the friends told and the cooldown, 0x355db-0x3563d): the throw (the stance's `throw_grenade` clip and
/// its release at 0.67 s, `step_player`'s overlay with the AI's impulse, `Player::ai_throw`) begins when
/// the body takes it (`body_takes`), and the grenade leaves the stack with it; when it doesn't nothing
/// flies (the footage's crouched Uglys), and the timer and the cooldown run all the same. EVT_FRIENDLY_GRENADE_THROWN
/// goes to the friends within 30 m (no personality lists it; in squad deathmatch, `sdm`, their brains' handler
/// holds their throws, `step_told` and `hold_friends`).
fn use_grenade(m: &mut Player, kits: &[grenade::GrenadeKit], goal: &Goal, everyone: &[follow::Lead], label: &str, sdm: bool) {
    let now = m.sim_time;
    let kind = kits.iter().position(|k| k.def.name == goal.kit);
    // (the grenade is the inventory's current selection now, FUN_00035740 then FUN_00035770: what a scripted
    // GOAL_ATTACK_SM_GUTTERBALL's ask for its Roller switches from, play_ai_triggers.rs, #428)
    if let Some(k) = kind {
        m.goals.script.used(kits[k].def.group_type, kits[k].def.item_index);
    }
    let slot = m.loaded.as_ref().map_or(0, |l| super::stance_of(l, m.weapon));
    let why = match (kind, m.loaded.as_ref()) {
        (Some(_), Some(l)) if l.throw_clips[slot].is_some() && l.throw_hand.is_some() => body_takes(m),
        (Some(_), Some(_)) => Some("its type has no throw clip"),
        _ => Some("no grenade type or no model"),
    };
    match (kind, why) {
        (Some(kind), None) => {
            m.throwing = Some(Throw { power: goal.power, time: 0.0, slot, grabbed: false, released: false, kind, place: false });
            m.aim_hold = 0.0;
            if let Some(s) = m.goals.throw.stock.iter_mut().find(|s| s.0 == goal.kit) {
                s.1 -= 1;
            }
            if log_on() {
                println!("t={now:.2} brain {label}: uses its {} (power {:.2}): the throw plays, {} left", kits[kind].def.label, goal.power,
                         m.goals.throw.stock.iter().find(|s| s.0 == goal.kit).map_or(0, |s| s.1));
            }
        }
        (_, why) => {
            if log_on() {
                println!("t={now:.2} brain {label}: uses its grenade but {}: nothing is thrown, the timer and the cooldown run", why.unwrap_or("the body refuses the motion"));
            }
        }
    }
    m.goals.throw.cooldown = use_cooldown(sdm);
    let me = m.who();
    let told: Vec<Who> = everyone.iter()
        .filter(|l| l.alive && l.who != me && !damage::hostile(l.team, m.team) && l.at.distance_squared(m.position) < FRIENDS_TOLD * FRIENDS_TOLD)
        .map(|l| l.who).collect();
    if log_on() {
        println!("t={now:.2} brain {label}: EVT_FRIENDLY_GRENADE_THROWN ({EVT_FRIENDLY_GRENADE_THROWN}) to {} friend{} within {FRIENDS_TOLD} m; cooldown {} s{}",
                 told.len(), if told.len() == 1 { "" } else { "s" }, use_cooldown(sdm), if sdm { ", and theirs" } else { "" });
    }
    if sdm {
        m.goals.throw.told = told;
    }
}

/// Holds the throws of the friends a squad deathmatch's uses told of them (`State::told`): each one's
/// cooldown restarts at 2 s, whatever it had left, as their brains' handler restarts the timer (FUN_000124f0
/// sets it, 0x3de34). The game calls a friend's handler at once (FUN_0004b8f0): `step_told` does so for a
/// friend stepped after the thrower, and this, before the next brains' step, reaches every friend told (one
/// that `step_told` held already restarts once more, a frame later). Only a brain's cooldown is ever read.
fn hold_friends(player: &mut Player, squad: &mut [Player]) {
    let mut told = std::mem::take(&mut player.goals.throw.told);
    for m in squad.iter_mut() {
        told.append(&mut m.goals.throw.told);
    }
    let now = player.sim_time;
    for m in std::iter::once(player).chain(squad.iter_mut()) {
        hold(m, &told, now);
    }
}

/// One brain character's step of the frame, with the friends this step's squad deathmatch throws have told
/// so far (`told`, #855): the game calls a friend's handler as the use happens, so one stepped after the
/// thrower has its cooldown restarted before its own step (a cover grenadier's push still clears it, as
/// FUN_00024540's does), and what this one's use tells is added for those after it. Nothing is told outside
/// squad deathmatch.
pub fn step_told(m: &mut Player, told: &mut Vec<Who>, step: impl FnOnce(&mut Player)) {
    if told.contains(&m.who()) {
        m.goals.throw.cooldown = SDM_COOLDOWN;
    }
    step(m);
    told.extend_from_slice(&m.goals.throw.told);
}

/// Holds `m`'s throws if `told` names it (`hold_friends`).
fn hold(m: &mut Player, told: &[Who], now: f32) {
    if !told.contains(&m.who()) {
        return;
    }
    m.goals.throw.cooldown = SDM_COOLDOWN;
    if let (true, Some(b)) = (log_on(), m.brain.as_ref()) {
        println!("t={now:.2} brain {}: told of a friend's throw: its own held {SDM_COOLDOWN} s (squad deathmatch)", b.label());
    }
}

/// Whether the body takes the throw motion now: MT 42's record waits for the current animation to end
/// (FUN_0012eab0's refusal at its +0x252 bit 1; h_f6a410e6 on the mutants' `throw_grenade`), so a one-shot
/// motion refuses it: a dodge, a jump, the stand-up (take06: the crouched Ugly's goal starts, it
/// rises in motion 46 for 0.5 s, and its use comes 0.25 s in), a hit reaction, a throw under way. None when it
/// takes it, else why not. **A guess beyond that:** `Action::Crouched` (the crouch's idle loop, a character
/// that stays crouched, as one under a cover grenadier's push does) is refused too, which isn't read from
/// the code: a looping idle may not be a motion the throw has to wait for. The goal's start ends the cover
/// goal first, so an event-started throw meets the stand-up, never the idle loop. **Nor through a weapon switch** (#931,
/// play_gun_poll.rs: without the test a bot's throw could begin in the middle of one): the item's use asks FUN_001210c0 first,
/// which wants no overlay playing (char+0x214, 0x12112d), and the switch's clip is one, as are a reload's and an item use's,
/// which aren't tested here.
fn body_takes(m: &Player) -> Option<&'static str> {
    if m.throwing.is_some() || m.pending_release.is_some() {
        Some("a throw is under way")
    } else if m.switching.is_some() {
        Some("a weapon switch plays")
    } else if enemies::reacting(m) {
        Some("a hit reaction plays")
    } else if !matches!(m.action, Action::None) {
        Some("a one-shot motion plays (the stand-up, a dodge, a jump)")
    } else if m.enemy.motion.is_some_and(|p| p.once) {
        Some("a one-shot motion plays")
    } else {
        None
    }
}

/// A scripted goal (an ai-trigger's, play_ai_triggers.rs, #428) covers or pops the goal while it runs: its
/// end (0x35440, called through the goal table by FUN_00203830 at 0x2040ea, or by the pop to the bottom
/// FUN_00039f00): the impulse bit off, the goal gone. Its restart after the scripted goals would meet the
/// cooldown its start left (5 s) and be refused, so the demo doesn't keep it.
pub fn interrupted(m: &mut Player, label: &str) {
    if m.goals.throw.goal.take().is_some() {
        m.ai_throw = false;
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_THROW_GRENADE ends: a scripted goal takes over", m.sim_time);
        }
    }
}

/// The goal's end (0x35440, after the update's 2): the impulse bit off (a grenade not yet released throws
/// as the squad's), the grenadier bit off when no grenade is left, and the goals it paused go on. An
/// event-started one ended them (`begin`) and its pop starts the goal under it again (FUN_000377b0 at
/// 0x37d85, the record's +0x88 bits 17-19), as a goal run over the attack goal does (play_restart.rs,
/// `Out::Popped`): the attack goal's start runs again (`Goals::restart_attack`: ATTACK_VARY's drops the
/// behaviours it held, FUN_0002c9d0; the cover goals start afresh, `begin` having ended them). The cover
/// grenadier's push left the cover goal as it was (its pushes clear the bits of the goal under them): it
/// resumes.
fn finish(m: &mut Player, goal: &Goal, kits: &[grenade::GrenadeKit], label: &str) {
    m.ai_throw = false;
    if m.goals.throw.slot(kits).is_none() {
        m.goals.throw.grenadier = false;
    }
    if !goal.pushed {
        m.goals.restart_attack();
    }
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_THROW_GRENADE done{}", m.sim_time, if goal.pushed { ", its cover goal goes on" } else { ": the goals it interrupted start again" });
    }
}

/// BF_TEST_GRENADES=<name>,<label>:<n>[,<label>:<n>...][;...]: at its first frame the level character
/// whose brain is named `name` (`Brain::label`, as BF_BRAIN_LOG names it; contains, any case) is given
/// `n` grenades of the type labelled `label` (any case: Frag, Gas, Molotov ...). The tutorial's terrorists carry
/// none; the e23 Uglys carry the placement's.
fn give_hook(player: &Player, squad: &mut ResMut<Squad>, kits: Option<&grenade::GrenadeKits>, done: &mut Vec<String>) {
    let Ok(spec) = std::env::var("BF_TEST_GRENADES") else { return };
    let Some(kits) = kits else { return };
    for entry in spec.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        if done.iter().any(|d| d == entry) {
            continue;
        }
        let mut parts = entry.split(',').map(str::trim);
        let name = parts.next().unwrap_or("").to_ascii_lowercase();
        let mut gave = false;
        for m in squad.0.iter_mut().filter(|m| m.brain.as_ref().is_some_and(|b| !b.follows() && b.label().to_ascii_lowercase().contains(&name))) {
            for stack in parts.clone() {
                let Some((label, n)) = stack.split_once(':') else { continue };
                let (Some(k), Ok(n)) = (kits.find(label.trim()), n.trim().parse::<i64>()) else {
                    println!("BF_TEST_GRENADES: no grenade type \"{}\" or a count that isn't a number in \"{stack}\": skipped", label.trim());
                    continue;
                };
                m.goals.throw.give(kits.0[k].def.name, n);
                println!("t {:.2}: BF_TEST_GRENADES: {} given {n} {}", player.sim_time, unit_name(m), kits.0[k].def.label);
                gave = true;
            }
        }
        if gave {
            done.push(entry.to_string());
        }
    }
}

/// BF_TEST_SQUAD_BRAINS=1 (#855): each character of the match's other squads (set to fight, with no brain)
/// gets a deathmatch bot's brain (play_brain.rs `bot`) as it is made, and again after a round makes it again.
/// A squad deathmatch's have one from the match's start since #936 (play_bots.rs `give_squad_brains`), so there
/// the hook changes nothing; it is for another map's squads (a hook's bot squads). Named "squad bot <n> (<type>)",
/// which the other hooks find (`BF_TEST_GRENADES=squad bot,Frag:3`).
fn squad_brains_hook(squad: &mut ResMut<Squad>, game: &Game) {
    if std::env::var("BF_TEST_SQUAD_BRAINS").is_err() {
        return;
    }
    for (i, m) in squad.0.iter_mut().enumerate() {
        if m.dead || m.brain.is_some() || !m.npc.is_some_and(|n| n.fight) {
            continue;
        }
        let Some(ty) = game.character_type(m.kind) else { continue };
        let label = format!("squad bot {i} ({})", game.type_label(m.kind));
        println!("BF_TEST_SQUAD_BRAINS: {label} given a bot's brain");
        super::brain::bot(m, game, ty, label);
    }
}

/// What a frame needs before the brains' step, in the system slot the grenades' hook had: the map's mode
/// (`find_mode`), the holds the last step's squad deathmatch uses asked for (`hold_friends`), then the hooks
/// BF_TEST_SQUAD_BRAINS (`squad_brains_hook`) and BF_TEST_GRENADES (`give_hook`), the brains first so that the
/// grenades' hook finds them.
#[allow(clippy::too_many_arguments)]
fn before_step(mut player: ResMut<Player>, mut squad: ResMut<Squad>, kits: Option<Res<grenade::GrenadeKits>>, map: Option<Res<CurrentMap>>,
               game: Option<Res<GameData>>, mut mode: Local<Option<String>>, mut given: Local<Vec<String>>) {
    if let Some(game) = &game {
        find_mode(map.as_deref(), &game.0, &mut mode);
        squad_brains_hook(&mut squad, &game.0);
    }
    if std::iter::once(&*player).chain(&squad.0).any(|m| !m.goals.throw.told.is_empty()) {
        hold_friends(&mut player, &mut squad.0);
    }
    give_hook(&player, &mut squad, kits.as_deref(), &mut given);
}

/// BF_TEST_GRENADIER=<name>[;<name>...]: the level character whose brain is named `name` (`Brain::label`,
/// contains, any case) is a cover grenadier (`State::grenadier`) from its first frame on (the bit
/// `init` takes from its personality's EVT_CREATED entry is only ever set, so the order doesn't matter).
fn grenadier_hook(mut squad: ResMut<Squad>, mut done: Local<Vec<String>>) {
    let Ok(spec) = std::env::var("BF_TEST_GRENADIER") else { return };
    for name in spec.split(';').map(|n| n.trim().to_ascii_lowercase()).filter(|n| !n.is_empty()) {
        if done.contains(&name) {
            continue;
        }
        for m in squad.0.iter_mut().filter(|m| m.brain.as_ref().is_some_and(|b| !b.follows() && b.label().to_ascii_lowercase().contains(&name))) {
            m.goals.throw.grenadier = true;
            println!("BF_TEST_GRENADIER: {} is a cover grenadier", unit_name(m));
            done.push(name.clone());
        }
    }
}

/// BF_TEST_AI_THROW=<s>,<name>[;<s>,<name>...]: at s seconds (the player's clock) the level character whose
/// brain is named `name` (`Brain::label`, as BF_BRAIN_LOG names it; contains, any case) and that has a
/// target is posted EVT_TGT_IN_GROUP with the target as its subject, as `sense` posts it for a group
/// in sight; the goal machine takes it as for any post (`take`: the personality's entry, the start's
/// gates, the cover goal's end). One that has no target yet is tried again each frame for 5 s.
fn post_hook(player: Res<Player>, mut squad: ResMut<Squad>, mut done: Local<Vec<String>>) {
    let Ok(spec) = std::env::var("BF_TEST_AI_THROW") else { return };
    let now = player.sim_time;
    for entry in spec.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        let Some((at, name)) = entry.split_once(',') else { continue };
        let (Ok(at), name) = (at.trim().parse::<f32>(), name.trim().to_ascii_lowercase()) else { continue };
        if now < at || done.iter().any(|d| d == entry) {
            continue;
        }
        let mut posted = false;
        for m in squad.0.iter_mut().filter(|m| !m.dead) {
            let Some(b) = m.brain.as_ref().filter(|b| !b.follows() && b.label().to_ascii_lowercase().contains(&name)) else { continue };
            let (Some(who), label) = (b.target(), b.label().to_string()) else { continue };
            m.goals.throw.posted.push(Posted { event: EVT_TGT_IN_GROUP, subject: Some(who), object: None });
            println!("t {now:.2}: BF_TEST_AI_THROW: EVT_TGT_IN_GROUP posted to {label} for {who:?}");
            posted = true;
        }
        if posted || now > at + 5.0 {
            if !posted {
                println!("t {now:.2}: BF_TEST_AI_THROW: no brain named \"{name}\" with a target within 5 s: skipped");
            }
            done.push(entry.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A contact seen now at (`x`, `z`), 1 m up.
    fn seen(i: usize, x: f32, z: f32) -> cover::Contact {
        let at = Vec3::new(x, 1.0, z);
        cover::Contact { who: Who::Squad(i), at, hips: at, head: at + Vec3::Y, last: at, seen: true }
    }

    /// FUN_00049cf0: three seen contacts within 10 m of one another are a group, and the one nearest the
    /// centroid its subject; two are not; a contact not seen now is left out; a chain of contacts 8 m
    /// apart is one cluster (single linkage), whose middle member is nearest the centroid.
    #[test]
    fn a_group_is_three_seen_contacts_within_ten_metres() {
        let three = [seen(0, 0.0, 0.0), seen(1, 4.0, 0.0), seen(2, 2.0, 3.0)];
        let (who, _, n) = cluster(&three).expect("a group of three");
        assert_eq!(n, 3);
        assert_eq!(who, Who::Squad(2), "(2, 3) is nearest the centroid (2, 1)");
        assert!(cluster(&three[..2]).is_none(), "two are not a group");
        let mut one_away = three;
        one_away[2].seen = false;
        assert!(cluster(&one_away).is_none(), "one not seen now");
        let far = [seen(0, 0.0, 0.0), seen(1, 4.0, 0.0), seen(2, 30.0, 0.0)];
        assert!(cluster(&far).is_none(), "one 26 m from the pair");
        let chain = [seen(0, 0.0, 0.0), seen(1, 8.0, 0.0), seen(2, 16.0, 0.0)];
        let (who, centre, n) = cluster(&chain).expect("a chain is one cluster");
        assert_eq!((n, who), (3, Who::Squad(1)));
        assert!((centre.x - 8.0).abs() < 1e-5);
        // (9.99 m is within, 10 m is not: the squared distance under 100)
        let edge = [seen(0, 0.0, 0.0), seen(1, 9.99, 0.0), seen(2, 0.0, 9.99)];
        assert!(cluster(&edge).is_some());
        let out = [seen(0, 0.0, 0.0), seen(1, 10.0, 0.0), seen(2, 0.0, 10.0)];
        assert!(cluster(&out).is_none(), "10 m itself is not within 10 m, and the two at 10 m are 14 m apart");
    }

    /// 0x34e04-0x34f4d: the throw point is 6 m from the cover point along its right axis, the sign the
    /// one that points to the target's side (a target exactly level with the point takes the minus).
    #[test]
    fn the_throw_point_is_six_metres_to_the_targets_side() {
        let point = Vec3::new(10.0, 20.0, 5.0);
        let right = Vec3::new(-0.9, 0.0, 0.435);
        let a = side_point(point, right, point + Vec3::new(-3.0, 0.0, 1.0));
        assert!((a - (point + right * 6.0)).length() < 1e-5, "a target on the right's side");
        let b = side_point(point, right, point + Vec3::new(3.0, 0.0, -1.0));
        assert!((b - (point - right * 6.0)).length() < 1e-5, "a target on the other");
        let c = side_point(point, right, point + Vec3::new(0.0, 0.0, 0.0));
        assert!((c - (point - right * 6.0)).length() < 1e-5, "dot 0 is not over 0");
    }

    /// 0x35091: the power is the distance x 0.025, at most 1: 11 m is 0.275, 40 m and over full.
    #[test]
    fn the_power_grows_with_the_distance_to_forty_metres() {
        assert!((power_of(11.0) - 0.275).abs() < 1e-6);
        assert!((power_of(20.0) - 0.5).abs() < 1e-6);
        assert_eq!(power_of(40.0), 1.0);
        assert_eq!(power_of(55.0), 1.0);
    }

    /// FUN_000337f0: the facing's horizontal angle to the throw point under acos(0.98) = 11.48 degrees
    /// goes on to the use, over it the character turns; the height is left out; a point right above has
    /// nothing to turn to. (The demo's yaw 0 faces -z.)
    #[test]
    fn it_throws_within_eleven_and_a_half_degrees_of_its_facing() {
        let to = |deg: f32| Vec3::new(-deg.to_radians().sin() * 10.0, 5.0, -deg.to_radians().cos() * 10.0);
        assert!(facing_ok(0.0, to(0.0)));
        assert!(facing_ok(0.0, to(11.4)));
        assert!(!facing_ok(0.0, to(11.6)));
        assert!(facing_ok(0.3, to(0.3f32.to_degrees() + 11.0)), "turned: the same from its own facing");
        assert!(!facing_ok(0.0, to(90.0)));
        assert!(facing_ok(1.0, Vec3::new(0.0, 7.0, 0.0)));
    }

    /// 0x35490 (#431): the update asks the pace record for a walk in the frames its facing test fails (the
    /// holder's +0x5c0, `turning`), and in the rest of the goal (the selection's wait, the 1 s timer after the
    /// use) calls FUN_0004d970 for nothing. A throw point 90 degrees off the view turns; faced, it waits out
    /// the selection (`SELECT_DELAY`) without a turn; the timer after the use is no turn either.
    #[test]
    fn only_the_turn_asks_the_pace_record() {
        let dt = 1.0 / 30.0;
        let mut p = Player::new(3);
        // (yaw 0 faces -z: a point 20 m to the +x is 90 degrees off)
        let goal = Goal { at: p.position + Vec3::new(20.0, 0.0, 0.0), power: 0.5, kit: 0, age: 0.0, total: 0.0, used: None, pushed: false };
        p.goals.throw.goal = Some(goal.clone());
        p.cam_yaw = 0.0;
        assert!(matches!(update(&mut p, &[], &[], "t", dt, false), Out::Busy { aim: true, turning: true, .. }), "90 degrees off: it turns");
        // (turned to it, the view -90 degrees: the selection's wait, no turn)
        p.cam_yaw = -std::f32::consts::FRAC_PI_2;
        assert!(matches!(update(&mut p, &[], &[], "t", dt, false), Out::Busy { aim: true, turning: false, .. }), "facing it, before the selection is done");
        // (the use done: the timer runs, nothing is asked)
        p.goals.throw.goal = Some(Goal { used: Some(USE_TIMER), ..goal });
        p.cam_yaw = 0.0;
        assert!(matches!(update(&mut p, &[], &[], "t", dt, false), Out::Busy { aim: false, turning: false, .. }), "after the use: the 1 s timer, whichever way it faces");
    }

    /// The characters round a thrower (squad slot 0 at the origin, team 0) as `use_grenade` sees them: slot 1
    /// a friend 29 m off, slot 2 a friend 31 m off, slot 3 a dead friend 5 m off, an enemy (a test map NPC
    /// of team 1) 5 m off, and the thrower itself.
    fn round_a_thrower() -> (Player, [Player; 4], Vec<follow::Lead>) {
        let at = |mut p: Player, x: f32| {
            p.position = Vec3::new(x, 0.0, 0.0);
            p
        };
        let thrower = at(Player::new(0), 0.0);
        let mut enemy = at(Player::new(1), 5.0);
        (enemy.npc, enemy.team) = (Some(testtools::Npc { id: 7, fight: true, face: 0.0, follow: false }), 1);
        let mut dead = at(Player::new(3), 5.0);
        dead.dead = true;
        let others = [at(Player::new(1), 29.0), at(Player::new(2), 31.0), dead, enemy];
        let everyone = others.iter().chain([&thrower]).map(follow::Lead::of).collect();
        (thrower, others, everyone)
    }

    /// A GOAL_THROW_GRENADE record at (10, 0, 0) with no kit: the use throws nothing, its timer, friends told
    /// and cooldown run all the same.
    fn a_goal() -> Goal {
        Goal { at: Vec3::X * 10.0, power: 0.5, kit: 0, age: 0.0, total: 0.0, used: None, pushed: false }
    }

    /// #855: a use in a squad deathmatch leaves a 2 s cooldown and tells the living friends within 30 m of the
    /// thrower, no one else; elsewhere it leaves 9 s and tells nobody.
    #[test]
    fn a_use_in_squad_deathmatch_cools_down_two_seconds_and_tells_the_friends() {
        let (mut thrower, others, everyone) = round_a_thrower();
        use_grenade(&mut thrower, &[], &a_goal(), &everyone, "t", true);
        assert_eq!(thrower.goals.throw.cooldown, 2.0);
        assert_eq!(thrower.goals.throw.told, vec![others[0].who()]);
        let (mut thrower, _, everyone) = round_a_thrower();
        use_grenade(&mut thrower, &[], &a_goal(), &everyone, "t", false);
        assert_eq!((thrower.goals.throw.cooldown, thrower.goals.throw.told.len()), (9.0, 0), "the missions and the deathmatch");
    }

    /// #855: the goal's start leaves a 2 s cooldown in a squad deathmatch, elsewhere 5 s.
    #[test]
    fn a_throws_start_cools_down_two_seconds_in_squad_deathmatch() {
        for (sdm, want) in [(true, 2.0), (false, 5.0)] {
            let mut m = Player::new(0);
            let mut cover = cover::Cover::default();
            begin(&mut m, &mut cover, None, Goal { pushed: true, ..a_goal() }, "t", true, sdm);
            assert_eq!(m.goals.throw.cooldown, want, "sdm {sdm}");
        }
    }

    /// #855: `hold_friends` holds every character the uses told, the player too, whatever it had left, leaves
    /// the rest and clears every list.
    #[test]
    fn the_told_friends_are_held_two_seconds() {
        let mut player = Player::new(0);
        let mut squad = vec![Player::new(1), Player::new(2), Player::new(3)];
        player.goals.throw.told = vec![squad[0].who()];
        squad[1].goals.throw.told = vec![player.who(), squad[2].who()];
        (player.goals.throw.cooldown, squad[0].goals.throw.cooldown) = (1.0, 0.5);
        (squad[1].goals.throw.cooldown, squad[2].goals.throw.cooldown) = (3.0, 7.0);
        hold_friends(&mut player, &mut squad);
        let left: Vec<f32> = [&player].into_iter().chain(&squad).map(|m| m.goals.throw.cooldown).collect();
        assert_eq!(left, vec![2.0, 2.0, 3.0, 2.0], "the second thrower wasn't told");
        assert!([&player].into_iter().chain(&squad).all(|m| m.goals.throw.told.is_empty()));
    }

    /// #855: a friend stepped after the thrower in the same step is held before its own step, so it can't start
    /// a throw in the use's frame; the thrower isn't held by its own use. Outside squad deathmatch nothing is.
    #[test]
    fn a_friend_stepped_after_the_thrower_is_held_before_its_step() {
        for (sdm, friends) in [(true, 2.0), (false, 0.0)] {
            let (mut thrower, mut others, everyone) = round_a_thrower();
            let mut told = vec![];
            step_told(&mut thrower, &mut told, |m| use_grenade(m, &[], &a_goal(), &everyone, "t", sdm));
            assert_eq!(told.len(), usize::from(sdm));
            let mut seen = [0.0; 2];
            for (i, m) in others.iter_mut().take(2).enumerate() {
                step_told(m, &mut told, |m| seen[i] = m.goals.throw.cooldown);
            }
            assert_eq!(seen, [friends, 0.0], "sdm {sdm}: the friend 29 m off, then the one 31 m off");
        }
    }

    /// #855: the mode is on for the game's squad deathmatch maps alone (by the level list's kind, their file or
    /// a zone), goes off again as the map changes, and the frame's `before_step` sets it and holds the friends
    /// told. (The one test that writes `SQUAD_DEATHMATCH`.)
    #[test]
    fn the_mode_is_the_maps() {
        use bevy::ecs::system::RunSystemOnce;
        use bf_viewer::bf::bxml::SchemaSet;
        use bf_viewer::bf::character::{CampaignLevel, LEVEL_DEATHMATCH};
        let level = |file: &str, zones: &[&str], kind: u32| CampaignLevel {
            file: file.into(), zones: zones.iter().map(|z| z.to_string()).collect(), name: 0, description: 0, preview: 0,
            planet: 0, kind, players: (0, 0), id: 0, movies: vec![],
        };
        let mut game = Game::empty(SchemaSet::default());
        game.campaign = vec![level("sdm_e34", &["sdm_e34"], LEVEL_SQUAD_DEATHMATCH), level("mp1", &["mp1"], LEVEL_DEATHMATCH),
                             level("m01_a", &["m01_a", "m01_b"], 0x1234)];
        assert!(squad_deathmatch_map(&game, "sdm_e34") && squad_deathmatch_map(&game, "SDM_E34"));
        assert!(["mp1", "m01_b", "nowhere"].iter().all(|m| !squad_deathmatch_map(&game, m)));
        let mut seen = None;
        let mut mode = |map: &str| find_mode(Some(&CurrentMap(map.into())), &game, &mut seen);
        assert_eq!((mode("sdm_e34"), mode("mp1"), mode("sdm_e34"), mode("m01_b")), (true, false, true, false));
        // (the frame's system: the map's mode and the holds of the last step's uses)
        let mut player = Player::new(0);
        let squad = vec![Player::new(1)];
        player.goals.throw.told = vec![squad[0].who()];
        let mut world = World::new();
        world.insert_resource(GameData(game));
        world.insert_resource(CurrentMap("sdm_e34".into()));
        world.insert_resource(player);
        world.insert_resource(Squad(squad));
        world.run_system_once(before_step).expect("before_step runs");
        assert!(squad_deathmatch());
        assert_eq!(world.resource::<Squad>().0[0].goals.throw.cooldown, 2.0);
        // (the static is every test's: off again, as it starts)
        SQUAD_DEATHMATCH.store(false, Ordering::Relaxed);
    }

    /// FUN_000356b0 and FUN_00035670: the first stack with a count among the grenade types, by the item
    /// index; empty stacks and the ammo (no kit) are passed over.
    #[test]
    fn the_first_stack_with_a_count_is_the_one_it_throws() {
        let mut st = State::default();
        assert!(st.slot(&[]).is_none());
        st.give(0x1111, 5);
        st.give(0x1111, 2);
        assert_eq!(st.stock, vec![(0x1111, 7)]);
        assert!(st.slot(&[]).is_none(), "no kit for it: not a grenade type");
    }

    /// MT 42's refusal (FUN_0012eab0, h_f6a410e6 on the mutants' `throw_grenade`): the body takes the
    /// throw only standing with no one-shot motion going: a crouch or its stand-up, a dodge, a throw under
    /// way refuse it (take06's crouched Uglys threw nothing), and so does a weapon switch (FUN_001210c0, #931).
    #[test]
    fn the_body_refuses_a_throw_in_a_one_shot_motion() {
        let mut p = Player::new(3);
        assert_eq!(body_takes(&p), None, "standing");
        for action in [Action::Crouching, Action::Crouched, Action::Dodge { left: true }] {
            p.action = action;
            assert!(body_takes(&p).is_some(), "{action:?}");
        }
        p.action = Action::None;
        p.throwing = Some(Throw { power: 0.5, time: 0.0, slot: 0, grabbed: false, released: false, kind: 0, place: false });
        assert!(body_takes(&p).is_some(), "a throw under way");
        p.throwing = None;
        p.switching = Some(Switching { to: 1, time: 0.4, dropped: true, grabbed: false });
        assert!(body_takes(&p).is_some(), "a weapon switch under way");
        p.switching = None;
        assert_eq!(body_takes(&p), None, "the switch over");
    }

    /// FUN_00044560: EVT_TGT_ENTRENCHED comes at 3 s of the condition and the counter restarts; the
    /// IN_GROUP timer is set to a second and a step at each evaluation.
    #[test]
    fn the_counters_restart_with_a_fight() {
        let mut st = State::default();
        st.entrenched = 2.0;
        st.group = Some(0.5);
        st.posted.push(Posted { event: EVT_TGT_IN_GROUP, subject: None, object: None });
        st.cooldown = 4.0;
        st.fight_over();
        assert_eq!((st.entrenched, st.group, st.posted.len(), st.cooldown), (0.0, None, 0, 4.0), "the cooldown is the brain's timer: it stays");
    }

    /// A goal the brain holds drops the throw's events at or under the priority it holds, event by event (#453's review): GOAL_ALERT
    /// (26) and a hide for an event 93 (27) take both (EVT_TGT_IN_GROUP 21.5, EVT_TGT_ENTRENCHED 21.75, the personality entries'
    /// priorities); a hide for EVT_USER1 (15.1) takes neither, the throw's events outrank it; the edges are strict, an event at
    /// the held priority goes; with nothing held nothing goes.
    #[test]
    fn a_held_goal_drops_only_the_events_at_or_under_its_priority() {
        let posted = |event| Posted { event, subject: None, object: None };
        let priority = |e: &Posted| if e.event == EVT_TGT_IN_GROUP { 21.5 } else { 21.75 };
        // (held, how many of the two stay)
        for (held, stay) in [(None, 2), (Some(15.1), 2), (Some(21.5), 1), (Some(21.6), 1), (Some(21.75), 0), (Some(26.0), 0), (Some(27.0), 0)] {
            let mut events = vec![posted(EVT_TGT_IN_GROUP), posted(EVT_TGT_ENTRENCHED)];
            let dropped = outranking(&mut events, held, priority);
            assert_eq!((events.len(), dropped), (stay, 2 - stay), "held {held:?}");
        }
        let mut events = vec![posted(EVT_TGT_IN_GROUP), posted(EVT_TGT_ENTRENCHED)];
        outranking(&mut events, Some(21.6), priority);
        assert_eq!(events[0].event, EVT_TGT_ENTRENCHED, "the one over 21.6 stays");
    }
}
