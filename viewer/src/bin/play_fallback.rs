//! ATTACK_FALLBACK and MOVE_BACK, the walk away from a target that came too close (#383, part B of
//! #26; viewer/docs/brain/fallback.md "The fallback", nav/link-walk.md "The link walk"): what a
//! brain does when EVT_TGT_TOO_CLOSE (85) is posted for a contact within its too-close radius, and
//! the same 7 m walk GOAL_MOVE_BACK takes. Every function cited is in viewer/docs/code-map/ai.md,
//! "AI"; the reading is todo/26-enemy-behaviour/leads.md §5, checked against the asm, and take07 of
//! todo/132-mutants (F2b).
//!
//!  - **The post** (FUN_000447b0's entry walk, 0x44b57-0x44cc0; `post`): for a contact that is a
//!    character seen now, once the brain's re-arm timer (+0x118) is out and the squared 3D distance
//!    between the two characters' position records is under FUN_0002e210's radius squared (`radius`:
//!    max(the type's `<ai>` h_f1dbdb99, 1.7 x the held gun's Damage radius); 3 m for the Red Hand and
//!    the mutants), the timer is set to 1.5 s (REARM) and EVT_TGT_TOO_CLOSE is posted unless one is
//!    queued, and one is queued **while the goal it drew is on the brain's stack** (`State::held`,
//!    `queued`: ATTACK_FALLBACK walking or suspended, or the ATTACK_COVER the draw came to): a pursued
//!    enemy posts once and walks its 7 m, it does not start again every 1.5 s. take07: posts at 9.60
//!    and 11.19 game seconds, 1.59 s apart, then none until 22.25 s. The goal's own end pops it
//!    (FUN_000230d0 at 0x379ae); a goal run over it (PATH_TOWARD_HOME, a hit reaction) leaves it, and
//!    the fallback starts again once that goal is over (FUN_000377b0 at 0x37d85; take07's 18.56 s,
//!    #385). The draw comes before the attack goal's when both are due (20.17 over 18, play_brain.rs
//!    `think`). **The cover goal's hook keeps the
//!    event while the cover holds** (`Held`, `cover::takes`; FUN_000313e0 via the message handler's
//!    ask of the running goal, FUN_0003d890): nothing is queued or drawn, and the next post, 1.5 s on,
//!    goes through again. take07's first post drew nothing, the cover failed on its 8 m rule, the second
//!    drew the fallback.
//!  - **The draw** (`take`): the personality's entry for event 85 (`default`'s and h_0bb586cf's:
//!    priority 20.17, ATTACK_FALLBACK 1 : ATTACK_COVER 0), over the fight's 18 and under
//!    PATH_TOWARD_HOME's 20.19 (the brain's `past_home` comes first). A draw of ATTACK_FALLBACK that
//!    refuses is struck out and the draw made again (FUN_00054bc0), which comes to ATTACK_COVER: its
//!    start is the cover pick (`cover::start`), and started it runs as the character's attack goal
//!    (play_cover.rs); a test map NPC has no cover to pick and nothing then. The Supermutant's entry
//!    draws its pound (116) first (#374, play_special_goals.rs `pound_start`: the start sends the toggle
//!    and refuses while the skill is on, so a refusal comes to the fallback; the run, `Out::Special`, is
//!    busy while the skill is on). **When the pound's goal pops** the queued event is drawn again at once
//!    (the pop leaves the queue alone, FUN_000377b0 0x37cf0-0x37df3) and the pound refused on that pass (its
//!    toggle 0x13b830 needs a MOTION with a transition 45, which the clip's own hasn't), so the draw comes to
//!    ATTACK_FALLBACK: it walks away 7 m where the link walk finds a way (a level), else the event is dropped
//!    (FUN_00016150) and the next pound waits for the next post (`run`; todo/132-mutants answers-374 §2). The
//!    Shadoon's 117, whose skill class the demo doesn't have, does nothing, and the Molotov Mutant's entry has
//!    priority -1 (NOOP).
//!  - **The start** (0x31610 -> FUN_00029a00; `start`): the direction me - target (the two position
//!    records, 3D, **not normalised**), and from the character's place (its position and own point)
//!    the link walk of `Graph::away` with cos 0.6 and length 7.0 over its route (brain+0x930);
//!    refused when it finds none. On a map without world points (the test map's NPCs) the demo
//!    walks straight along the direction, 7 m. The line fe56cd97 is said (#36's: not here). The
//!    cover goal ends with it (`cover::end`, what 0x2f900 does: its point let go, the crouch
//!    cleared): the demo's stand-in for the game's suspend and restart of the goal under a pushed one,
//!    not a call the game makes (`start`).
//!  - **The update** (0x316d0; `walk`): done (2) once the squared distance to the target exceeds
//!    (the radius + 5)^2; else the look is the direction to the target, it fires at it (25 degrees;
//!    the caller's `ai_fire`; its fire timer at 1 s and its pause timer stopped every frame,
//!    `vary::falling_back`), the pace record's +0x24 is set to 0.1 (`STEP_TIME`: the ramp climbs a
//!    notch a tenth of a second) and the walk update 0x29920 runs: the route walked at the arrival
//!    radius brain+0x4f8 (1.5 m, the constructor's; 0.6 after an ATTACK_VARY lateral or back draw,
//!    `vary::Vary::walk_radius`), steered (FUN_000255d0) and moved at mode 3 held
//!    to the pace level with the pace near the route's end (FUN_0004d970(.., 3, 1, 1)); at the route's
//!    end done. The view turns to the look, so the move away is a back step: the motion is picked
//!    as FUN_001195c0 picks it (`facing_mt`: a back or side step with the stick at 65 percent or
//!    over is the run's variant, CT_MOVE_BACK 3 BACKPEDAL, below it 4 BACKSTEP; 0x1221ef), and a
//!    type with no BACKPEDAL keeps BACKSTEP, which it asked for at the walk level before the ramp's
//!    run: the request for a motion type the current motion has no transition to fails and changes
//!    nothing (FUN_0012eab0). The speed is the walk's x0.8, FUN_0012cb40's backward case
//!    (`Drive::back`): take07's Ugly backs off at 1.82 m/s (2.3 x 0.8) for the 3 s it falls back,
//!    however the pace climbs.
//!  - **GOAL_MOVE_BACK** (48; start 0x29a80, update the same 0x29920): the start's direction is the
//!    character's own backward axis (the third column of its transform, a unit vector: 53 degrees
//!    either way), the walk and the end the fallback's but for the done distance. ATTACK_VARY's
//!    RUN_BACK / WALK_BACK start the same walk (play_vary.rs, #385); BF_TEST_MOVE_BACK starts the goal
//!    itself.
//!
//! Test hooks: BF_BRAIN_LOG=1 (the post, the draw, the start with its route or its refusal, the end
//! and why; BF_ROUTE_LOG=1 the route's points), BF_GOAL_WATCH=<s> (the goal reads ATTACK_FALLBACK or
//! MOVE_BACK, and its facing and motion), BF_TEST_MOVE_BACK=<s>[,<name>[,<x>,<z>]] (at s seconds a level
//! character with a brain, whose name contains `name`, the nearest to (x, z), starts MOVE_BACK),
//! BF_TEST_FALLBACK_REFUSE=1 (ATTACK_FALLBACK's start refuses, so the draw comes to ATTACK_COVER);
//! `BF_AWAY=<x>,<z>,<dx>,<dz>` in bf_level prints the link walk from a place.

use bf_viewer::bf::character::Game;
use bf_viewer::bf::nav::{Graph, Place};

use super::goals::{Foe, Move};
use super::*;

/// The hook's system: BF_TEST_MOVE_BACK.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, move_back_hook.after(read_input).before(update_player).run_if(in_state(AppState::Playing)));
}

/// EVT_TGT_TOO_CLOSE (85, the EVT_ name table 0x3bdb9c), GOAL_ATTACK_FALLBACK (107) and
/// GOAL_MOVE_BACK (48, the GOAL_ table 0x3bcbb4).
pub const EVT_TGT_TOO_CLOSE: i64 = 85;
pub const GOAL_ATTACK_FALLBACK: i64 = 107;
pub const GOAL_MOVE_BACK: i64 = 48;
/// The goals a draw of EVT_TGT_TOO_CLOSE can come to besides the fallback: ATTACK_COVER (19, the
/// entry's second goal, weight 0: drawn once the fallback is struck out; play_cover.rs runs it,
/// #384), and the ones this module doesn't run, for the log: the Supermutant's pound (116) and the
/// Shadoon's (117).
const GOAL_ATTACK_COVER: i64 = cover::GOAL_ATTACK_COVER;
/// EVT_ENEMY_SEEN's priority in a fight (18, "constantly updated to be pri 18 if sight is kept"):
/// an entry has to be over it to interrupt the attack goal (play_enemies.rs `FIGHT_PRIORITY`).
const FIGHT_PRIORITY: f32 = 18.0;
/// The re-arm of the sense step's post: +0x118 and +0x120 get 1.5 (0x3fc00000) at 0x44c79-0x44c85
/// each time the distance test passes, posted or not.
const REARM: f32 = 1.5;
/// FUN_0002e210's share of the held gun's Damage radius (1.7, 0x3a....): the too-close radius is
/// at least this much of it.
const BLAST_SHARE: f32 = 1.7;
/// ATTACK_FALLBACK's update (0x31765): done once the distance is over the radius plus this (5.0,
/// [0x3a4fd4]).
const DONE_BEYOND: f32 = 5.0;
/// FUN_00029a00's link walk: the cone's cosine 0.6 (0x3f19999a, 53 degrees for a unit direction)
/// and the length 7.0 (0x40e00000) the legs must pass.
const WALK_COS: f32 = 0.6;
const WALK_LENGTH: f32 = 7.0;
// (The walk update's arrival radius, 0x29920, is brain+0x4f8: the brain's constructor sets it to
// 1.5, 0x3fc00000, at 0x1693e, and ATTACK_VARY's lateral and back draws to 0.6 for good, #385:
// `vary::Vary::walk_radius`.)
/// The pace record's +0x24 the fallback's update sets (0x31899: 0x3dcccccd, 0.1): each notch of the
/// ramp takes this long (`Router::step_time`).
pub const STEP_TIME: f32 = 0.1;
/// The walk's mode (0x299d0: FUN_0004d970(brain, dir, 3, 1, 1): a run, held to the pace level, with
/// the pace near the route's end).
const WALK_MODE: i32 = 3;
/// MOTION types the back and side steps pick between (the MT_ name table, 0x3bfdac): the run's
/// side steps MOVE_LEFT / MOVE_RIGHT (26 / 30) and their backward ones (27 / 31), the walk's
/// MOVE_*_SLOW (29 / 33) and MOVE_*_BACK_SLOW (28 / 32), BACKPEDAL (3) and BACKSTEP (4).
const MT_MOVE_LEFT: i64 = 26;
const MT_MOVE_LEFT_BACK: i64 = 27;
const MT_MOVE_RIGHT: i64 = 30;
const MT_MOVE_RIGHT_BACK: i64 = 31;

/// A character's fallback state (`Goals::fallback`): the re-arm timer of EVT_TGT_TOO_CLOSE (brain
/// +0x118) and the event while it waits for the brain to take it, and the goal's walk when it runs.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// brain+0x118 with +0x11c bit 0: seconds until the sense step may post again; 0 armed. The demo
    /// counts it down inside `run` only, so it waits while PATH_TOWARD_HOME or the stuck
    /// ATTACK_GUARD have the character (the game's sense step runs every frame; negligible: it only
    /// delays the next post).
    rearm: f32,
    /// EVT_TGT_TOO_CLOSE is in the brain's queue and not taken yet, taken once no hit reaction runs
    /// (GOAL_STUN and GOAL_KNOCKDOWN are not interrupted); see `State::queued` for the rest of its
    /// time there
    posted: bool,
    /// the walk away, while the goal runs
    pub walk: Option<Walk>,
    /// the goal the taken EVT_TGT_TOO_CLOSE drew while it is on the brain's goal stack
    /// (ATTACK_FALLBACK, or ATTACK_COVER when the draw came to it): the event stays queued with it
    /// (FUN_0003abe0 only refreshes the running goal's copy) and goes with that goal's own end
    /// (FUN_000377b0's done path pops the front event when it is the ending goal's, FUN_000230d0 at
    /// 0x379ae). A goal run over it (PATH_TOWARD_HOME, a hit reaction) leaves it queued: an
    /// ATTACK_FALLBACK with no walk is such a suspended one, started again when that goal is over
    /// (FUN_000377b0 restarts the goal under a popped one, 0x37d85): take07's 18.56, 26.05, 41.93 s
    held: Option<i64>,
    /// GOAL_ATTACK_SM_GROUNDSHAKE runs (#374, play_special_goals.rs): the event's other goal, whose start
    /// sent the toggle; busy while the skill is on. The event stays queued while it runs, as the
    /// fallback's does (`queued`)
    pub pound: bool,
    /// the pound's goal was popped from under a scripted goal (#428, `restart_pound`: its start refused
    /// when the last scripted goal popped): its event, still queued, is drawn again on the next pass
    redraw: bool,
}

/// A walk away from the target: which goal it is, and on a map without world points where the demo's
/// straight walk ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub goal: i64,
    end: Option<Vec3>,
}

impl Walk {
    /// The goal's name, for the log and BF_GOAL_WATCH.
    pub fn name(&self) -> &'static str {
        if self.goal == GOAL_MOVE_BACK { "MOVE_BACK" } else { "ATTACK_FALLBACK" }
    }
}

impl State {
    /// The fight is over (no contact left): the timer and the walk dropped (the caller resets the
    /// route).
    pub fn fight_over(&mut self) {
        *self = State::default();
    }

    /// Whether the brain's queue holds an EVT_TGT_TOO_CLOSE, which makes the sense step skip its post
    /// (the walk over the queue at 0x44c8b-0x44cbd finds an event 0x55): one posted and not taken yet,
    /// and **the one whose goal is on the brain's stack** (`held`: ATTACK_FALLBACK, walking or
    /// suspended under another goal, or the ATTACK_COVER the draw came to, #385). The goal machine
    /// takes the front event once and, while it is the running goal's own, only refreshes the goal's
    /// copy of it (FUN_0003abe0 at 0x3b3bc-0x3b437, FUN_00022e90), FUN_0003b580 does not pop it when
    /// the goal starts (only a NOOP draw, FUN_0003aa10, and a draw that every goal refused,
    /// FUN_0003b750 -> FUN_00016150, do), and the entry's decay is 0, so the priority never takes it
    /// out; the goal's own end pops it (FUN_000230d0 at 0x379ae). take07 agrees: its breakpoint on
    /// the post (0x44cc0) logged 9.60 and 11.19 game seconds and then nothing until 22.25 (Flint),
    /// although from 12.69 to 13.1 s the Ugly stood 2.19 to 3.05 m from Tex with the timer out. A
    /// MOVE_BACK walk (not started by the event) holds nothing.
    fn queued(&self) -> bool {
        self.posted || self.pound || self.redraw || self.held.is_some()
    }

    /// The goal `goal` the event drew is over on its own (the cover drawn from it done or failed,
    /// play_brain.rs `think`): FUN_000230d0 pops the event with it (0x379ae).
    pub fn goal_over(&mut self, goal: i64) {
        if self.held == Some(goal) {
            self.held = None;
        }
    }

    /// The brain's event queue emptied (FUN_00015fe0: an ai-trigger with a personality, #428): an
    /// EVT_TGT_TOO_CLOSE posted and not taken goes with it.
    pub fn clear_posted(&mut self) {
        self.posted = false;
        self.redraw = false;
    }
}

/// The last scripted goal over the pound popped (#428, play_ai_triggers.rs `run`): the goal under it,
/// GOAL_ATTACK_SM_GROUNDSHAKE, is started again (FUN_000377b0's pop: its +0x88 bits 17-19, which the
/// ai-trigger's push FUN_00055d30 leaves set; its end, 0x2d5e40, did nothing, so the clip played on under
/// the scripted goal). Its start (0x37440, `special_goals::pound_start`) sends the toggle again when the skill
/// is off and the motion has a transition 45 (the clip's next motion, idle_stop): a new pound with no
/// EVT_TGT_TOO_CLOSE post, take04's back-to-back pounds 2.0 to 2.2 s apart (todo/132-mutants answers-374
/// §2.5). Refused (the skill still on: the scripted goal popped before the clip's end), it is popped further
/// and its event, still queued (116's own), is drawn again on the next pass (`run`: 116 refused again, so
/// ATTACK_FALLBACK, or dropped). Nothing when the pound wasn't the goal under.
pub fn restart_pound(m: &mut Player, label: &str) {
    if !m.goals.fallback.pound {
        return;
    }
    if log_on() {
        println!("t={:.2} brain {label}: GOAL_ATTACK_SM_GROUNDSHAKE starts again from under the scripted goal (its +0x88 bits 17-19)", m.sim_time);
    }
    if special_goals::pound_start(m, label) {
        return;
    }
    m.goals.fallback.pound = false;
    m.goals.fallback.redraw = true;
}

/// What a frame of the goal came to for the caller (play_brain.rs `think`, play_goals.rs
/// `npc_fight`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    /// not on: the attack goal goes on
    Off,
    /// it walks away facing the target (`look`: its place; a MOVE_BACK with no target has none)
    /// and fires at it when it sees it: the caller faces and fires, as the update's FUN_00024f80
    /// at 25 degrees does
    Walking { look: Option<Vec3> },
    /// GOAL_ATTACK_SM_GROUNDSHAKE is busy (#374): the skill's clip holds the character where it stands
    /// and the goal fires nothing, as the update 0x374b0 returns before any attack check
    Special,
}

/// Whether BF_BRAIN_LOG is set.
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// BF_TEST_FALLBACK_REFUSE=1: ATTACK_FALLBACK's start refuses as if the link walk found no 7 m way
/// (the staging for the draw's second goal, ATTACK_COVER: a level's geometry rarely gives a refusal
/// where a cover point is to be had; e23's ledge is a dead end, but its Ugly has no cover point in
/// its home area).
fn refuse_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_TEST_FALLBACK_REFUSE").is_ok())
}

/// FUN_0002e210, the too-close radius of `m` (EAX the brain): the larger of its type's `<ai>`
/// h_f1dbdb99 (the AI settings' +0x70) and BLAST_SHARE x the Damage radius of the gun it holds
/// (weapon data +0x24; none without a gun).
pub fn radius(m: &Player, game: &Game) -> f32 {
    let setting = game.character_type(m.kind).map_or(0.0, |t| t.ai.too_close);
    let blast = m.loaded.as_ref().and_then(|l| l.weapons.get(m.weapon)).map_or(0.0, |w| w.def.blast_radius);
    setting.max(BLAST_SHARE * blast)
}

/// The sense step's test (0x44c4a-0x44c62): the squared 3D distance `d2` between the two characters'
/// position records under the radius squared.
fn too_close(d2: f32, r: f32) -> bool {
    d2 < r * r
}

/// ATTACK_FALLBACK's end test (0x31765-0x31795): the squared distance over (radius + DONE_BEYOND)^2.
fn done(d2: f32, r: f32) -> bool {
    d2 > (r + DONE_BEYOND) * (r + DONE_BEYOND)
}

/// A level character's brain as the fallback meets it (play_cover.rs, #384): its cover fields
/// (brain+0x510..) and the frame's cover context (`think`'s `cover_ctx`: its target, the enemies it
/// knows, its home area). The cover goal's hook keeps EVT_TGT_TOO_CLOSE while the cover holds
/// (`cover::takes`, FUN_000313e0), the fallback's start ends the cover goal (`cover::end`, 0x2f900:
/// the point let go, the crouch cleared), and the entry's second goal, ATTACK_COVER, starts the
/// cover (`cover::start`). A test map NPC has no brain to hold a cover point: `None`.
pub struct Held<'a, 'c> {
    pub cover: &'a mut cover::Cover,
    pub ctx: &'a cover::Ctx<'c>,
}

/// One frame of the fallback (and MOVE_BACK) for `m`, a character in a fight whose target is `foe`
/// (None: the brain has none, which fails the goal): `g` the level's points (None on the test map's
/// floor), `personality` its brain's (or the NPC's), `everyone` the frame's characters (where each
/// is), `label` its name for the log, `held` its brain's cover goals (None for a test map NPC). In
/// the order of the game's AI update: the re-arm timer runs and the sense step posts
/// EVT_TGT_TOO_CLOSE (`post`: not while its cover goal holds, whose hook keeps the event), the goal
/// machine takes the event (`take`), and the goal running updates (`walk`). `Out::Walking` says the
/// caller fires and faces the target this frame.
#[allow(clippy::too_many_arguments)]
pub fn run(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, foe: Option<Foe>, everyone: &[follow::Lead], label: &str,
           mut held: Option<Held>, dt: f32) -> Out {
    // (Reloaded moves an enemy type by its drive; a squad type's brain, a test map NPC of one, has no
    // fallback: it stands and fires as before, play_goals.rs `go`. So does a squad type's bot (#936, a hook's
    // bot squads), though the drive moves its other walks: `think` has its brain out of the Player here, so
    // `enemies::driven` couldn't tell it from a brainless one, and the type alone is asked)
    if !enemies::enemy(m) {
        return Out::Off;
    }
    let r = radius(m, game);
    if let Some(f) = foe {
        m.goals.note_foe(f.who, f.at.distance(m.position));
    }
    let kept = held.as_ref().is_some_and(|h| cover::takes(h.cover, EVT_TGT_TOO_CLOSE));
    post(m, r, everyone, label, dt, kept);
    // (the goal machine takes it once no hit reaction plays and no GOAL_DODGE runs over the attack goal:
    // goals of the class 0x30, over which FUN_0003abe0 takes no event, `restart::dodging`; #385)
    if m.goals.fallback.posted && !enemies::reacting(m) && !restart::dodging(m) {
        m.goals.fallback.posted = false;
        take(m, g.as_deref_mut(), game, personality, foe, label, held.as_mut(), vec![]);
    }
    // (the pound popped from under a scripted goal, its start refused: its event drawn again, #428)
    if m.goals.fallback.redraw && !enemies::reacting(m) {
        m.goals.fallback.redraw = false;
        if log_on() {
            println!("t={:.2} brain {label}: the queued EVT_TGT_TOO_CLOSE is drawn again after the pound's restart was refused", m.sim_time);
        }
        take(m, g.as_deref_mut(), game, personality, foe, label, held.as_mut(), vec![]);
    }
    // GOAL_ATTACK_SM_GROUNDSHAKE's run (0x374b0): busy while the skill is on, done once the clip's end
    // switched it off (or a hit reaction cut the clip, play_skills.rs `SkillKind::cut`)
    if m.goals.fallback.pound {
        if special_goals::pound_busy(m) {
            return Out::Special;
        }
        m.goals.fallback.pound = false;
        if log_on() {
            println!("t={:.2} brain {label}: GOAL_ATTACK_SM_GROUNDSHAKE over: its skill is off", m.sim_time);
        }
        // The pop leaves the event queue alone (FUN_000377b0, 0x37cf0-0x37df3, and the entry's decay is 0), so the
        // EVT_TGT_TOO_CLOSE that drew the pound is still queued and the same pass draws it again (the queue loop,
        // 0x37e73). The pound is refused on that pass: its toggle (0x13b830) needs a current MOTION with a motion
        // type 45 transition and the pound's own clip has none (nor has the crouch the goal under it asks for: both
        // refuse, todo/132-mutants answers-374 §2.3), so it is struck out and the entry's second goal,
        // ATTACK_FALLBACK, is drawn: it walks away 7 m when the link walk finds a way (FUN_00029a00), and when it
        // finds none every goal is refused and the event is dropped (FUN_00016150, 0x3ba4f): the next pound waits
        // for the next post (`post`: the timer restarted at 1.5 s, so 3.0 s after the last while a target stays
        // within 3 m: take03 and take14). take03 at 9.64 and 13.58 s and take14 at 7.87 s are the walks.
        // A floor with no world points has no links for the walk to follow, so there the event is dropped (the
        // straight walk `start` gives the ordinary fallback stands in for a link walk that a level would have;
        // the takes' walks were found in 3 of about 12 cycles, so the floor takes the other branch and the 3.0 s
        // cadence shows there).
        if g.is_some() {
            if log_on() {
                println!("t={:.2} brain {label}: the queued EVT_TGT_TOO_CLOSE is drawn again after the pound's pop: GOAL_ATTACK_SM_GROUNDSHAKE's toggle is refused (the clip's MOTION has no motion type 45 transition), ATTACK_FALLBACK next", m.sim_time);
            }
            take(m, g.as_deref_mut(), game, personality, foe, label, held.as_mut(), vec![special_goals::GOAL_ATTACK_SM_GROUNDSHAKE]);
        }
        if m.goals.fallback.walk.is_none() {
            if log_on() && g.is_some() {
                println!("t={:.2} brain {label}: no goal started: the queued event is dropped, the next pound waits for the next post", m.sim_time);
            }
            m.goals.redraw_attack();
            return Out::Off;
        }
    }
    // (an ATTACK_FALLBACK a goal ran over, its event still queued, is started again once that goal is
    // over: FUN_000377b0 restarts the goal under a popped one, 0x37d85; take07's 18.56 s, after
    // PATH_TOWARD_HOME, with Tex 6.7 m off. Refused, it is popped too, its event with it: inferred)
    if m.goals.fallback.held == Some(GOAL_ATTACK_FALLBACK) && m.goals.fallback.walk.is_none() && !enemies::reacting(m) {
        if log_on() {
            println!("t={:.2} brain {label}: ATTACK_FALLBACK started again: the goal over it is done, its EVT_TGT_TOO_CLOSE still queued (FUN_000377b0 at 0x37d85)", m.sim_time);
        }
        if !start(m, g.as_deref_mut(), foe, GOAL_ATTACK_FALLBACK, label, held.as_mut().map(|h| &mut *h.cover)) {
            m.goals.fallback.held = None;
        }
    }
    let Some(w) = m.goals.fallback.walk else { return Out::Off };
    // (a hit reaction takes the character over: a goal on top of the walk, which is suspended, its
    // event kept queued, and started again when the reaction is over, as after PATH_TOWARD_HOME)
    if enemies::reacting(m) {
        suspend(m, g, label, "a hit reaction takes over");
        return Out::Off;
    }
    if w.goal == GOAL_ATTACK_FALLBACK {
        // (0x317a8-0x317ce: the pause timer stopped, the fire timer at 1 s, every frame: play_vary.rs)
        vary::falling_back(m);
    }
    // (ATTACK_FALLBACK's update needs a target, the brain's else the goal's: none fails it, and it
    // is done beyond its radius + 5; MOVE_BACK's walk asks for none)
    if w.goal == GOAL_ATTACK_FALLBACK {
        let Some(foe) = foe else {
            end(m, g, label, "no target", true);
            return Out::Off;
        };
        if done(foe.at.distance_squared(m.position), r) {
            let d = foe.at.distance(m.position);
            end(m, g, label, &format!("its target is {d:.1} m off, over {:.1} m (the too-close radius {r:.1} + {DONE_BEYOND})", r + DONE_BEYOND), true);
            return Out::Off;
        }
    }
    let look = foe.map(|f| f.at);
    if step(m, g.as_deref_mut(), w, look, dt) {
        Out::Walking { look }
    } else {
        end(m, g, label, "the route's end", w.goal == GOAL_ATTACK_FALLBACK);
        Out::Off
    }
}

/// The stuck handling pushed GOAL_ATTACK_GUARD (play_goals.rs `stuck_guard`, FUN_00042620), which
/// marks the goal that ran done: a walk away ends, and the caller does not call `run` while the
/// guard stands (it has no target to give the fallback, and an event posted meanwhile would only be
/// refused for want of one, drawing for nothing).
pub fn guarded(m: &mut Player, g: Option<&mut Graph>, label: &str) {
    if m.goals.fallback.walk.is_some() {
        end(m, g, label, "the stuck handling's ATTACK_GUARD takes over", false);
    }
}

/// A goal with a higher priority pushed over the walk away (GOAL_THROW_GRENADE at 21.5 / 21.75 over
/// the fallback's 20.17: play_throw.rs `begin`): the goal's end, its route reset (0x316c0 -> 0x28e70),
/// and no redraw of the attack goal, which the throw's own end leaves to the brain. The event's walk
/// is gone with the goal, so the sense step may post again once the timer is out (`State::queued`).
pub fn interrupted(m: &mut Player, g: Option<&mut Graph>, label: &str, by: &str) {
    if m.goals.fallback.walk.is_some() {
        end(m, g, label, &format!("{by} takes over"), false);
    }
}

/// The sense step's post (FUN_000447b0 at 0x44b57-0x44cc0): the re-arm timer runs; once it is out, a
/// contact seen now (a character, +0x80 bits 5 and 2) whose position record is within the radius
/// `r` of `m`'s (3D) sets the timer to REARM and posts EVT_TGT_TOO_CLOSE, unless one is queued
/// already (`State::queued`: one posted and not taken yet, or the one whose ATTACK_FALLBACK still
/// walks; the timer is set either way, 0x44c68-0x44c85 before the queue is looked at). The first
/// contact in the brain's map that passes does it, whoever the brain's target is. A post goes to
/// the brain's message handler (0x3dce0), which asks the running goal's hook first (FUN_0003d890):
/// `kept`, the cover goal's (FUN_000313e0 keeps EVT_TGT_TOO_CLOSE while the cover holds,
/// `cover::takes`), swallows it, so nothing is queued and nothing drawn, and the next test, 1.5 s on,
/// goes through again. take07 (F2b): the post at 9.60 s drew nothing, the cover failed on its 8 m rule,
/// the one at 11.19 s drew ATTACK_FALLBACK.
fn post(m: &mut Player, r: f32, everyone: &[follow::Lead], label: &str, dt: f32, kept: bool) {
    let me = m.position;
    let fb = &mut m.goals.fallback;
    fb.rearm = (fb.rearm - dt).max(0.0);
    if fb.rearm > 0.0 {
        return;
    }
    let near = m.sensor.seen_now_who().filter_map(|w| everyone.iter().find(|l| l.who == w)).find(|l| too_close(l.at.distance_squared(me), r));
    let Some(near) = near else { return };
    let fb = &mut m.goals.fallback;
    fb.rearm = REARM;
    if fb.queued() {
        if fb.walk.is_some() && log_on() {
            println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE (85) not posted: {:?} {:.2} m off, within {r:.1} m, but one is queued while its ATTACK_FALLBACK walks",
                     m.sim_time, near.who, near.at.distance(me));
        } else if fb.pound && log_on() {
            // (the timer is restarted all the same, above: the next post is 1.5 s on, which is how the pound recurs 3.0 s after the last)
            println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE (85) not posted: {:?} {:.2} m off, within {r:.1} m, but one is queued while its GOAL_ATTACK_SM_GROUNDSHAKE runs; the timer restarts",
                     m.sim_time, near.who, near.at.distance(me));
        }
        return;
    }
    if kept {
        if log_on() {
            println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE (85): {:?} {:.2} m off, within {r:.1} m: kept by its cover goal's hook (FUN_000313e0), nothing drawn",
                     m.sim_time, near.who, near.at.distance(me));
        }
        return;
    }
    fb.posted = true;
    if log_on() {
        println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE (85): {:?} {:.2} m off, within {r:.1} m", m.sim_time, near.who, near.at.distance(me));
    }
}

/// The goal machine takes EVT_TGT_TOO_CLOSE (FUN_0003b580): the personality's entry, which has to
/// have a priority over the fight's (an entry at -1 is NOOP); its draw (FUN_00054c40) by weight;
/// ATTACK_FALLBACK starts (`start`), and one that refuses is struck out and the draw made again
/// (FUN_00054bc0): which comes to the entry's second goal, ATTACK_COVER (weight 0, so only then),
/// whose start is the cover pick (`cover::start`, 0x2f8e0: a brain with its cover context; a test
/// map NPC's refuses): started, the cover goal runs as the character's attack goal from here
/// (`Goals::attack`, as `think`'s own draw leaves it), and when it is over the attack goal is drawn
/// again; refused, struck out in its turn, and the draw is spent. The Supermutant's entry draws its
/// pound first (GOAL_ATTACK_SM_GROUNDSHAKE 116, #374: `special_goals::pound_start`, whose start sends the
/// toggle and refuses while the skill is on, so a refusal is struck out and the draw comes to the
/// fallback). The goal the demo doesn't have (the Shadoon's 117, whose skill class it lacks) does nothing:
/// the attack goal goes on.
/// `refused`: the goals struck out before the first draw (the pound's redraw after its pop has its own
/// refused: `run`).
#[allow(clippy::too_many_arguments)]
fn take(m: &mut Player, mut g: Option<&mut Graph>, game: &Game, personality: u32, foe: Option<Foe>, label: &str, mut held: Option<&mut Held>,
        mut refused: Vec<i64>) {
    let Some(entry) = game.personality_entry(personality, EVT_TGT_TOO_CLOSE).filter(|e| e.priority > FIGHT_PRIORITY) else { return };
    loop {
        let u = m.random(1_000_000) as f32 / 1_000_000.0;
        let Some(goal) = entry.draw(u, &refused) else { return };
        if goal == GOAL_ATTACK_FALLBACK {
            if start(m, g.as_deref_mut(), foe, GOAL_ATTACK_FALLBACK, label, held.as_mut().map(|h| &mut *h.cover)) {
                m.goals.fallback.held = Some(GOAL_ATTACK_FALLBACK);
                return;
            }
        } else if goal == special_goals::GOAL_ATTACK_SM_GROUNDSHAKE {
            // (the Supermutant's pound, #374: its start sends the toggle and refuses while the skill is on;
            // refused, it is struck out and the draw comes to the fallback)
            if special_goals::pound_start(m, label) {
                // (it ends a walk away, and the cover goal it was drawn over is paused like the fallback's
                // start does; the attack's approach and pursuit start again after)
                m.goals.fight_paused();
                if let Some(h) = held.as_mut() {
                    cover::end(&mut *h.cover, m, g.as_deref_mut());
                }
                m.goals.fallback.pound = true;
                goals::stand(m);
                return;
            }
        } else if goal == GOAL_ATTACK_COVER {
            // (a start that refuses leaves the goal beneath as it was: `cover::start` resets the cover
            // fields before its pick, which would end a DEBUG1 running ATTACK_VARY and its 5 s timer)
            let started = held.as_mut().is_some_and(|h| {
                let before = h.cover.clone();
                let ok = cover::start(h.cover, m, g.as_deref_mut(), GOAL_ATTACK_COVER, h.ctx);
                if !ok {
                    *h.cover = before;
                }
                ok
            });
            if started {
                // (the cover goal over the attack goal, with its event: the event stays queued
                // while it runs, as it does with the fallback, and goes with its own end; the
                // approach's stop point, brain+0x1b4, is zeroed by the AI update before every goal,
                // 0x1b2c5, so the cover's walk paces by its own route's end: #383's review)
                m.goals.fight_paused();
                m.goals.attack = Some(GOAL_ATTACK_COVER);
                m.goals.fallback.held = Some(GOAL_ATTACK_COVER);
                m.router.stop = None;
                if log_on() {
                    println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE draws ATTACK_COVER (the fallback refused): its cover goal runs (play_cover.rs), the event held with it",
                             m.sim_time);
                }
                return;
            }
        } else {
            if log_on() {
                println!("t={:.2} brain {label}: EVT_TGT_TOO_CLOSE draws goal {goal}: not run by the demo", m.sim_time);
            }
            return;
        }
        refused.push(goal);
    }
}

/// GOAL_ATTACK_FALLBACK's start (0x31610) or GOAL_MOVE_BACK's (0x29a80), both FUN_00029a00: a route
/// of the link walk (`Graph::away`: cos 0.6, length 7.0) from the character's place (its position
/// and own point), the route record reset first and kept reset when none is found; found, the move's
/// heading memory is dropped (brain+0x3c4 bit 14, which FUN_00019af0 takes as "start the move
/// afresh") and the route is walked from here on (FUN_00025730(route, 1, 1)). The fallback's
/// direction is me - the target (the position records, 3D: `Graph::away` takes its x and z, and the
/// vector as it is, not normalised: its length across scales the dot, so a target 1.2 m off widens
/// the cone to cos^-1 (0.6 / 1.2) = 60 degrees a side, 53 being a unit direction's, and one 0.6 m
/// off or less leaves no link at all), MOVE_BACK's the character's backward axis (unit). It needs
/// the target for the fallback (FUN_00049ca0, else the start returns); the demo's straight walk on a
/// floor without points (`g` None) is the same 7 m along that direction. Whether it started.
///
/// `cover`: the brain's cover fields, when it has a brain (#384). A fallback that starts while the
/// cover goal is up (take07's Ugly was crouched at its cover point when it fell back, the cover
/// failed on its 8 m rule and DEBUG1 running ATTACK_VARY, its point still claimed) ends the cover
/// here, which is **the demo's stand-in for the game's suspend and restart**, not a call the game
/// makes: the event's draw pushes ATTACK_FALLBACK over the attack goal (FUN_0003b580 ->
/// FUN_0003b750, onto the goal stack FUN_00024540 keeps), the goal under it suspended, not ended;
/// when the fallback is popped the goal under it is started again (FUN_000377b0 at 0x37d85:
/// DEBUG1's or ATTACK_COVER's start, a fresh pick, which lets the old point go). The demo runs one
/// goal at a time: it ends the cover now (`cover::end`, what ATTACK_COVER's end 0x2f900 does: the
/// point let go, the crouch cleared, the cover's route reset) and draws the attack goal anew at the
/// fallback's end (`Goals::redraw_attack`), which comes to the same start. It ends before the walk's
/// route starts (it resets the route record), and only once the walk is found: a start that
/// refuses leaves the cover as it was.
pub fn start(m: &mut Player, g: Option<&mut Graph>, foe: Option<Foe>, goal: i64, label: &str, cover: Option<&mut cover::Cover>) -> bool {
    let log = log_on();
    // (BF_TEST_MOVE_BACK reaches here without `run`'s check of the type)
    if !enemies::enemy(m) {
        if log {
            println!("t={:.2} brain {label}: {} refused: Reloaded's walk here moves enemy types only, not a squad type", m.sim_time, Walk { goal, end: None }.name());
        }
        return false;
    }
    if goal == GOAL_ATTACK_FALLBACK && refuse_on() {
        if log {
            println!("t={:.2} brain {label}: ATTACK_FALLBACK refused: BF_TEST_FALLBACK_REFUSE", m.sim_time);
        }
        return false;
    }
    let dir = if goal == GOAL_MOVE_BACK {
        Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos())
    } else {
        let Some(foe) = foe else {
            if log {
                println!("t={:.2} brain {label}: ATTACK_FALLBACK refused: no target", m.sim_time);
            }
            return false;
        };
        m.position - foe.at
    };
    let name = Walk { goal, end: None }.name();
    let across = Vec2::new(dir.x, dir.z);
    let walk = match g {
        Some(g) => {
            let place = Place::character(m.position, m.router.own.point);
            match g.away(place, dir, WALK_COS, WALK_LENGTH, None) {
                Some(entries) => {
                    // (the cover goal beneath ends first, the demo's stand-in for its suspension: see
                    // above; its end resets the route record, which the walk's route then takes over)
                    if let Some(c) = cover {
                        cover::end(c, m, Some(&mut *g));
                    }
                    routes::start(m, g, entries, name);
                    Some(Walk { goal, end: None })
                }
                None => {
                    if m.router.own.point.is_some() {
                        routes::stop(m, g);
                    }
                    if log {
                        println!("t={:.2} brain {label}: {name} refused: no link walk of {WALK_LENGTH} m within {WALK_COS} of its direction (me - target {:.2} m across, own point {})",
                                 m.sim_time, across.length(), m.router.own.point.map_or("none".to_string(), |p| format!("h_{:08x}", g.nodes[p as usize].name)));
                    }
                    None
                }
            }
        }
        None => {
            // (the demo's: a floor with no world points, so no link to walk: 7 m along the direction,
            // the end set WALK_RADIUS farther so the walk is over once it has covered them)
            let along = across.normalize_or_zero();
            if along == Vec2::ZERO {
                if log {
                    println!("t={:.2} brain {label}: {name} refused: no direction", m.sim_time);
                }
                None
            } else {
                if let Some(c) = cover {
                    cover::end(c, m, None);
                }
                let end = m.position + Vec3::new(along.x, 0.0, along.y) * (WALK_LENGTH + m.goals.vary.walk_radius);
                m.router.stop = Some(end);
                if log {
                    println!("t={:.2} brain {label}: {name}: a straight walk of {WALK_LENGTH} m on a floor with no world points, to ({:.1}, {:.1})", m.sim_time, end.x, end.z);
                }
                Some(Walk { goal, end: Some(end) })
            }
        }
    };
    let Some(walk) = walk else { return false };
    // (the attack goal is interrupted: its approach and pursuit start again after, the goal's own
    // brain+0x398 timers are the ATTACK_VARY draw's: #26 part C. The approach's stop point,
    // brain+0x1b4, is zeroed by the AI update before every goal, 0x1b2c5: the pace near the end
    // goes by this route's, but for the demo's straight walk, which sets its own)
    m.goals.fight_paused();
    if walk.end.is_none() {
        m.router.stop = None;
    }
    m.goals.fallback.walk = Some(walk);
    m.router.avoid.dir_was = Vec2::ZERO;
    m.router.avoid.dir_now = Vec2::ZERO;
    if log {
        println!("t={:.2} brain {label}: {name} starts{}{}", m.sim_time, foe.map_or(String::new(), |f| format!(": {:.1} m from its target", f.at.distance(m.position))),
                 if goal == GOAL_ATTACK_FALLBACK { ", the line fe56cd97 not said (#36)" } else { "" });
    }
    true
}

/// The goal is over on its own: its route reset (FUN_0004e8f0, the goal's end 0x316c0 -> 0x28e70),
/// the pace record's mode, for ATTACK_FALLBACK its EVT_TGT_TOO_CLOSE popped with it (FUN_000230d0 at
/// 0x379ae: the front event when it is the ending goal's own; `State::held`), and for the fallback
/// the attack goal drawn again (`redraw`: the update's return 2 / 0 ends the goal and the
/// personality's EVT_ENEMY_SEEN draws anew).
fn end(m: &mut Player, g: Option<&mut Graph>, label: &str, why: &str, redraw: bool) {
    if log_on() {
        println!("t={:.2} brain {label}: {} over: {why}", m.sim_time, m.goals.fallback.walk.map_or("the fallback", |w| w.name()));
    }
    if m.goals.fallback.walk.is_some_and(|w| w.goal == GOAL_ATTACK_FALLBACK) {
        m.goals.fallback.held = None;
    }
    m.goals.fallback.walk = None;
    m.router.stop = None;
    if let Some(g) = g {
        routes::stop(m, g);
    }
    goals::stand(m);
    if redraw {
        m.goals.redraw_attack();
    }
}

/// A goal runs over the walk (a hit reaction's, pushed on top): the walk stops (the demo's: its route
/// goes, the character stands) and the goal is suspended, its EVT_TGT_TOO_CLOSE kept queued
/// (`State::held`), so it starts again when that goal is over (`run`), as the goal machine restarts
/// the goal under a popped one (FUN_000377b0 at 0x37d85). A MOVE_BACK holds no event: it is not
/// started again.
fn suspend(m: &mut Player, g: Option<&mut Graph>, label: &str, why: &str) {
    if log_on() {
        println!("t={:.2} brain {label}: {} suspended: {why}{}", m.sim_time, m.goals.fallback.walk.map_or("the fallback", |w| w.name()),
                 if m.goals.fallback.held.is_some() { "; its EVT_TGT_TOO_CLOSE stays queued" } else { "" });
    }
    m.goals.fallback.walk = None;
    m.router.stop = None;
    if let Some(g) = g {
        routes::stop(m, g);
    }
    goals::stand(m);
}

/// The walk update (0x316d0's tail into 0x29920) for `walk` after the target at `target`: the pace
/// record's +0x24 = STEP_TIME (the fallback's update sets it every frame; MOVE_BACK's start doesn't,
/// its own update never touches it), the route walked at brain+0x4f8 (FUN_00026d80 with it: 1.5 m,
/// 0.6 once an ATTACK_VARY lateral or back draw has set it, `vary::Vary::walk_radius`),
/// steered and moved at WALK_MODE held to the pace level, with the pace near the route's end, the
/// motion picked against the view toward `target` (`goals::go_facing`). Whether the walk goes on
/// (false: the route's end, or none: the update returns done / fails). The demo's straight walk on a
/// floor without points ends within that radius of its end.
fn step(m: &mut Player, g: Option<&mut Graph>, walk: Walk, target: Option<Vec3>, dt: f32) -> bool {
    if walk.goal == GOAL_ATTACK_FALLBACK {
        m.router.step_time = STEP_TIME;
    }
    let radius = m.goals.vary.walk_radius;
    match (g, walk.end) {
        (Some(g), _) => {
            if !m.router.walking() {
                return false;
            }
            let s = routes::step(m, g, radius, radius);
            if !s.walking {
                return false;
            }
            goals::go_facing(m, Some(&*g), s.target, Move::held(WALK_MODE), target, true, dt);
        }
        (None, Some(end)) => {
            if m.position.xz().distance(end.xz()) <= radius {
                return false;
            }
            goals::go_facing(m, None, end, Move::held(WALK_MODE), target, true, dt);
        }
        (None, None) => return false,
    }
    true
}

/// FUN_001195c0's motion for a walk that keeps its gaze on `face` (a place): the move `way` (the
/// steered direction) against the view toward `face` (`avoid::pick`, the demo's body as the view's
/// stand-in for it) is forward (the pace's own motion `by_pace`: MT_WALK or MT_RUN), a side step, or
/// backing off; each at the walk or the run by `by_pace`, and where the type's MOTION table lacks
/// the run's variant the walking one stands for it, which is take07's Ugly: no BACKPEDAL, so its
/// back step is BACKSTEP at its walk speed whatever the pace, and no MOVE_*_BACK, so MOVE_*_BACK_SLOW.
/// A pick that gives no command (the body turning) keeps the motion it has. Also whether the pick is
/// the backward case (char+0x800 = 0), which takes 0.8 off the speed (`Drive::back`). `raised`: the gun is up (char+0x7dc
/// over 0, FUN_000d4440), which loosens the straight test (`avoid::pick`): the fallback's, the reposition's and ATTACK_VARY's
/// walks fire as they go; GOAL_ALERT's run has it down (#389).
pub fn facing_mt(m: &Player, by_pace: i64, way: Vec2, face: Vec3, raised: bool) -> (i64, bool) {
    let to = face - m.position;
    let view = avoid::yaw_of(Vec2::new(to.x, to.z));
    let pick = avoid::pick(view, m.yaw, avoid::yaw_of(way), raised, false);
    let has = |mt: i64| m.loaded.as_ref().is_some_and(|l| l.motions.has(mt));
    picked(pick, by_pace, has, m.enemy.drive.map(|d| d.mt))
}

/// `facing_mt` for a brain walk with no gaze point (#444): the character's own view at the yaw `view` (its persistent
/// view frame, FUN_00019ed0's: `Avoid::view`), which the steering turns toward the move, so the pick is the game's own and
/// the walk backs off only in the transient of a sharp turn its view lags (CLOSE's first leg after the turn that
/// left the view round at the point, take04, take09's backings). Dashing (`MT_DASH` the motion it has: FUN_001195c0
/// takes the forward case then) and the gun up (`raised`) as the pick reads them. A side or back step the type's
/// MOTION table lacks is played in the motion its MOTIONs' transitions send the request to (`motion_for`: the
/// Shrike Hound backs off in its BACKSTEP whatever side the pick asks), and the backward case stays backward: its
/// body keeps to the move's reverse (char+0x4a0), as the game's does.
pub fn picked_mt(m: &Player, by_pace: i64, way: Vec2, view: f32, raised: bool) -> (i64, bool) {
    let dashing = m.enemy.drive.is_some_and(|d| d.mt == enemies::MT_DASH);
    let pick = avoid::pick(view, m.yaw, avoid::yaw_of(way), raised, dashing);
    let has = |mt: i64| m.loaded.as_ref().is_some_and(|l| l.motions.has(mt));
    picked(pick, by_pace, has, m.enemy.drive.map(|d| d.mt))
}

/// FUN_001195c0's pick `pick` as the drive plays it: the motion type (`motion_for` from the type's MOTION table `has`,
/// the motion it has `current`; the pace's own `by_pace` where it finds none) and whether the pick is the backward
/// case (char+0x800 = 0: `Drive::back`, 0.8 off the speed, FUN_0012cb40). The case is the pick's whatever motion
/// stands in, so a back step played for a side-back the type lacks keeps it (#444).
fn picked(pick: avoid::Pick, by_pace: i64, has: impl Fn(i64) -> bool, current: Option<i64>) -> (i64, bool) {
    (motion_for(pick.motion, by_pace, has, current).unwrap_or(by_pace), !pick.forward)
}

/// `facing_mt`'s mapping from FUN_001195c0's command (`pick`) to a motion type: forward is the pace's
/// own (`by_pace`), and so is a side step at the dash pace (below); otherwise a side step or a back
/// step is the run's variant when `by_pace` is a run (or the dash) and the table has it (`has`: the
/// type's MOTION table), else the walking one, and at the walk the walking one first; no command
/// keeps the motion it has (`current`). None when the table has neither of the two (the caller keeps
/// the pace's own).
///
/// What the game plays for a motion type the table lacks is its MOTIONs' choice: the command handler
/// asks for the type (0x1221c5-0x1221ef), and the motion request FUN_0012eab0 takes the current
/// MOTION's `<transition motion-type=..>` for it (none: the motion it has goes on). In the data the
/// transitions send a missing run's variant to the walking one and back (ms_mutant, ms_hf: MOVE_LEFT_BACK
/// to MOVE_LEFT_BACK_SLOW, BACKPEDAL to BACKSTEP; ms_lf: the other way round; ms_hunter_lord: MOVE_LEFT
/// to MOVE_LEFT_SLOW), which the order of each pair here is; a missing side step to the pace's forward
/// motion (ms_hound: MOVE_LEFT to RUN, MOVE_LEFT_SLOW to WALK), which the caller's `by_pace` is; and **a
/// missing side-back step to the back step** (#444: ms_hound's four MOVE_*_BACK(_SLOW) requests go to its
/// BACKSTEP MOTION h_e9516748, ms_dm_hound's to its BACKPEDAL), which the Back pair stands in for. Read
/// from every MOTION's transitions of the decoded sets (#444's scan).
///
/// **The dash holds through a side step** (#444's third round). Dashing, the pick is the forward case
/// (FUN_001195c0), but its command is still a side step whenever the body is on its move and the view
/// more than 45 degrees off it, and at the full stick the handler asks the run's side step for it (MT
/// 26 / 30, 0x122199 / 0x1221af). Every DASH MOTION of the decoded sets (all but ms_shadoon_head's,
/// which has none) sends 26, 30 and RUN's 34 to a DASH MOTION, so the dash goes on at the dash's speed.
/// From a running motion that isn't the dash yet (FUN_00117500 lets the dash start from FUN_00126a40's
/// types: RUN, the run's side and back steps, BACKPEDAL) the dash flag starts it: CT_DASH, sent as the
/// level reaches the dash (FUN_00047a40) and again while the motion isn't the dash (FUN_00047ac0: 0.5 s
/// after the flag, then every 0.2 s), which those MOTIONs send to the dash. So at the dash pace the side
/// step plays the dash as the forward command does (the demo at once, the game at the flag's CT_DASH or
/// its next resend). The walk's slow side steps (29 / 33) go from the dash to the slow steps (ms_hound,
/// ms_dm_hound: to WALK; ms_lf: to its running ones), which the walk's order here already gives.
fn motion_for(motion: avoid::Motion, by_pace: i64, has: impl Fn(i64) -> bool, current: Option<i64>) -> Option<i64> {
    let running = by_pace != enemies::MT_WALK;
    let first = |c: [i64; 2]| c.into_iter().find(|&mt| has(mt));
    let back = || if running { first([enemies::MT_BACKPEDAL, enemies::MT_BACKSTEP]) } else { first([enemies::MT_BACKSTEP, enemies::MT_BACKPEDAL]) };
    use avoid::Motion::*;
    match motion {
        Run => Some(by_pace),
        Side { .. } if by_pace == enemies::MT_DASH => Some(by_pace),
        Side { left } => match (left, running) {
            (true, true) => first([MT_MOVE_LEFT, enemies::MT_MOVE_LEFT_SLOW]),
            (false, true) => first([MT_MOVE_RIGHT, enemies::MT_MOVE_RIGHT_SLOW]),
            (true, false) => first([enemies::MT_MOVE_LEFT_SLOW, MT_MOVE_LEFT]),
            (false, false) => first([enemies::MT_MOVE_RIGHT_SLOW, MT_MOVE_RIGHT]),
        },
        Back => back(),
        SideBack { left } => match (left, running) {
            (true, true) => first([MT_MOVE_LEFT_BACK, enemies::MT_MOVE_LEFT_BACK_SLOW]),
            (false, true) => first([MT_MOVE_RIGHT_BACK, enemies::MT_MOVE_RIGHT_BACK_SLOW]),
            (true, false) => first([enemies::MT_MOVE_LEFT_BACK_SLOW, MT_MOVE_LEFT_BACK]),
            (false, false) => first([enemies::MT_MOVE_RIGHT_BACK_SLOW, MT_MOVE_RIGHT_BACK]),
        }
        .or_else(back),
        Keep => current,
    }
}

/// BF_TEST_MOVE_BACK=<s>[,<name>[,<x>,<z>]]: at s seconds (the controlled character's clock) a level
/// character with a brain (not following) whose name contains `name` (any when it is empty or
/// missing), the nearest to (x, z) when they are given, starts GOAL_MOVE_BACK (no personality draws the goal itself;
/// ATTACK_VARY's RUN_BACK / WALK_BACK take the same walk, play_vary.rs): the same walk as the fallback's, 7 m
/// behind it by the link walk, on a map with points. It faces and fires at its target as
/// ATTACK_VARY's state 6 does, with one, else it walks with no look.
fn move_back_hook(player: Res<Player>, mut squad: ResMut<Squad>, mut nav: ResMut<super::nav::Nav>, mut done: Local<bool>) {
    if *done {
        return;
    }
    let Ok(spec) = std::env::var("BF_TEST_MOVE_BACK") else {
        *done = true;
        return;
    };
    let mut parts = spec.split(',').map(str::trim);
    let Some(at) = parts.next().and_then(|s| s.parse::<f32>().ok()) else {
        println!("BF_TEST_MOVE_BACK: \"{spec}\" isn't <s>[,<name>[,<x>,<z>]]: skipped");
        *done = true;
        return;
    };
    if player.sim_time < at {
        return;
    }
    let name = parts.next().unwrap_or("").to_ascii_lowercase();
    let near = parts.next().and_then(|x| x.parse::<f32>().ok()).zip(parts.next().and_then(|z| z.parse::<f32>().ok())).map(|(x, z)| Vec2::new(x, z));
    let found = squad.0.iter_mut().filter(|m| !m.dead && !m.absent && m.brain.as_ref().is_some_and(|b| !b.follows()))
        .filter(|m| unit_name(m).to_ascii_lowercase().contains(&name))
        .min_by(|a, b| near.map_or(0.0, |p| a.position.xz().distance(p)).total_cmp(&near.map_or(0.0, |p| b.position.xz().distance(p))));
    let Some(m) = found else {
        return;
    };
    *done = true;
    let label = unit_name(m);
    // (a cover goal it holds ends with it, `start`'s `cover`: the brain is out of the character for
    // the call, as `think` has it)
    let mut brain = m.brain.take();
    start(m, nav.graph.as_mut(), None, GOAL_MOVE_BACK, &label, brain.as_mut().map(|b| &mut b.cover));
    m.brain = brain;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::{CombatSkills, SkillData};

    /// #428: the pound's goal under a scripted goal is started again when the last scripted goal pops
    /// (FUN_000377b0's pop, its +0x88 bits 17-19): the skill off, the toggle sent, a new pound with no post
    /// (take04); the skill still on, its start refuses, the goal is popped and its queued event drawn again
    /// on the next pass (which holds the sense step's post meanwhile). Nothing when the pound wasn't under.
    #[test]
    fn the_pound_starts_again_from_under_a_scripted_goal() {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: 17, max_stamina: 100.0, cost: 1.0, recovery: 1.5, stamina_update: false, ..Default::default() }),
                                     &CombatSkills::default());
        u.max_stamina = 100.0;
        u.stamina = 100.0;
        restart_pound(&mut u, "test");
        assert!(!u.skill.on && !u.goals.fallback.pound, "the pound wasn't the goal under");
        u.goals.fallback.pound = true;
        restart_pound(&mut u, "test");
        assert!(u.skill.on && u.goals.fallback.pound, "the skill off: the toggle, a new pound");
        assert!(!u.goals.fallback.redraw);
        restart_pound(&mut u, "test");
        assert!(!u.goals.fallback.pound && u.goals.fallback.redraw, "the skill still on: popped, its event drawn again");
        assert!(u.goals.fallback.queued(), "the event is queued until then");
        u.goals.fallback.clear_posted();
        assert!(!u.goals.fallback.queued());
    }

    /// 0x44c4a-0x44c62: a seen contact strictly inside the radius is too close; at it, not.
    #[test]
    fn too_close_is_inside_the_radius() {
        assert!(too_close(8.99, 3.0));
        assert!(!too_close(9.0, 3.0));
        assert!(!too_close(25.0, 3.0));
    }

    /// 0x44c8b-0x44cbd: the sense step posts nothing while the queue holds an 85: one posted and not
    /// taken yet, or the one whose goal is on the stack: ATTACK_FALLBACK walking (take07: no post from
    /// 12.69 to 13.1 s with the Ugly inside 3 m and the timer out) or suspended under another goal, or
    /// the ATTACK_COVER the draw came to (#385); the goal's own end pops it (FUN_000230d0); a MOVE_BACK
    /// walk, which the event did not start, holds nothing.
    #[test]
    fn the_event_stays_queued_while_its_goal_runs() {
        let walk = |goal| Some(Walk { goal, end: None });
        let mut s = State::default();
        assert!(!s.queued());
        s.posted = true;
        assert!(s.queued());
        s.posted = false;
        s.walk = walk(GOAL_ATTACK_FALLBACK);
        s.held = Some(GOAL_ATTACK_FALLBACK);
        assert!(s.queued());
        s.walk = None;
        assert!(s.queued(), "suspended under PATH_TOWARD_HOME: still queued");
        s.held = Some(GOAL_ATTACK_COVER);
        assert!(s.queued(), "the cover drawn from it");
        s.goal_over(GOAL_ATTACK_FALLBACK);
        assert!(s.queued(), "another goal's end leaves it");
        s.goal_over(GOAL_ATTACK_COVER);
        assert!(!s.queued(), "its own goal's end pops it");
        s.walk = walk(GOAL_MOVE_BACK);
        assert!(!s.queued());
    }

    /// 0x31765-0x31795: the fallback is done strictly beyond the radius + 5 m (8 m for the Red Hand
    /// and the mutants).
    #[test]
    fn the_fallback_is_done_five_metres_beyond() {
        assert!(!done(64.0, 3.0));
        assert!(done(64.1, 3.0));
        assert!(!done(0.0, 3.0));
        // a gun with a blast radius widens both: 1.7 x 4 = 6.8 m, done beyond 11.8 m
        let r = 3.0f32.max(BLAST_SHARE * 4.0);
        assert!(too_close(46.0, r) && !too_close(46.5, r));
        assert!(!done(11.8 * 11.8 - 0.1, r) && done(11.8 * 11.8 + 0.1, r));
    }

    /// The motion for a pick: the mutants' table (BACKSTEP, the four MOVE_*_SLOW, MOVE_LEFT / RIGHT,
    /// MOVE_*_BACK_SLOW; no BACKPEDAL, no MOVE_*_BACK, take07's Ugly) backs off at BACKSTEP whatever
    /// the pace; a type with both gets the run's at a run.
    #[test]
    fn the_back_step_is_the_walking_one_where_there_is_no_back_run() {
        use avoid::Motion::*;
        let mutant = |mt: i64| matches!(mt, 4 | 26 | 28 | 29 | 30 | 32 | 33 | 34 | 47);
        let full = |_: i64| true;
        let (walk, run) = (enemies::MT_WALK, enemies::MT_RUN);
        assert_eq!(motion_for(Back, run, mutant, None), Some(enemies::MT_BACKSTEP));
        assert_eq!(motion_for(Back, walk, mutant, None), Some(enemies::MT_BACKSTEP));
        assert_eq!(motion_for(Back, run, full, None), Some(enemies::MT_BACKPEDAL));
        assert_eq!(motion_for(Back, walk, full, None), Some(enemies::MT_BACKSTEP));
        assert_eq!(motion_for(SideBack { left: true }, run, mutant, None), Some(enemies::MT_MOVE_LEFT_BACK_SLOW));
        assert_eq!(motion_for(SideBack { left: false }, run, full, None), Some(MT_MOVE_RIGHT_BACK));
        assert_eq!(motion_for(SideBack { left: false }, walk, full, None), Some(enemies::MT_MOVE_RIGHT_BACK_SLOW));
        assert_eq!(motion_for(Side { left: true }, run, mutant, None), Some(MT_MOVE_LEFT));
        assert_eq!(motion_for(Side { left: false }, walk, mutant, None), Some(enemies::MT_MOVE_RIGHT_SLOW));
        assert_eq!(motion_for(Run, run, mutant, None), Some(run));
        // no command keeps the motion; a table with neither back step has none
        assert_eq!(motion_for(Keep, run, mutant, Some(enemies::MT_BACKSTEP)), Some(enemies::MT_BACKSTEP));
        assert_eq!(motion_for(Back, run, |mt| mt == run, None), None);
    }

    /// #444: a side-back step the type lacks is played in its back step, as its MOTIONs' transitions send the request
    /// (ms_hound: MOVE_*_BACK and MOVE_*_BACK_SLOW to its BACKSTEP h_e9516748; ms_dm_hound: to its BACKPEDAL), and the
    /// pick stays the backward case. A side step it lacks is the pace's forward motion (MOVE_LEFT to RUN, MOVE_LEFT_SLOW
    /// to WALK), forward as the pick is.
    #[test]
    fn a_side_back_step_the_type_lacks_is_its_back_step() {
        use avoid::Motion::*;
        // ms_hound (e13, e34): BACKSTEP, DASH, IDLE, RUN and WALK, no side or side-back step; ms_dm_hound: BACKPEDAL
        // where it has BACKSTEP
        let hound = |mt: i64| matches!(mt, 4 | 8 | 19 | 34 | 47);
        let dm_hound = |mt: i64| matches!(mt, 3 | 8 | 19 | 34 | 47);
        let (walk, run) = (enemies::MT_WALK, enemies::MT_RUN);
        for left in [true, false] {
            assert_eq!(motion_for(SideBack { left }, walk, hound, None), Some(enemies::MT_BACKSTEP));
            assert_eq!(motion_for(SideBack { left }, run, hound, None), Some(enemies::MT_BACKSTEP));
            assert_eq!(motion_for(SideBack { left }, walk, dm_hound, None), Some(enemies::MT_BACKPEDAL));
            assert_eq!(motion_for(Side { left }, walk, hound, None), None);
        }
        // as the drive plays the pick: both backing commands and no command in the back step, backward; the forward
        // ones in the pace's motion
        let pick = |motion, forward| avoid::Pick { motion, forward, body: 0.0 };
        assert_eq!(picked(pick(Back, false), walk, hound, Some(walk)), (enemies::MT_BACKSTEP, true));
        assert_eq!(picked(pick(SideBack { left: true }, false), walk, hound, Some(enemies::MT_BACKSTEP)), (enemies::MT_BACKSTEP, true));
        assert_eq!(picked(pick(SideBack { left: false }, false), run, hound, Some(enemies::MT_BACKSTEP)), (enemies::MT_BACKSTEP, true));
        assert_eq!(picked(pick(Keep, false), walk, hound, Some(enemies::MT_BACKSTEP)), (enemies::MT_BACKSTEP, true));
        assert_eq!(picked(pick(Side { left: true }, true), walk, hound, Some(walk)), (walk, false));
        assert_eq!(picked(pick(Run, true), run, hound, Some(enemies::MT_BACKSTEP)), (run, false));
        // a table with its own side-back steps keeps them
        let mutant = |mt: i64| matches!(mt, 4 | 26 | 28 | 29 | 30 | 32 | 33 | 34 | 47);
        assert_eq!(picked(pick(SideBack { left: true }, false), walk, mutant, None), (enemies::MT_MOVE_LEFT_BACK_SLOW, true));
    }

    /// The flip #444's review found at e34's opening: a Shrike Hound whose move lies 150 degrees from its view backs off,
    /// its body more than 45 degrees off the view once it has turned to the move's reverse (a side-back pick), while the
    /// view comes round at 162 degrees a second. Its body follows its motion's way by the game's step (the clips' root
    /// heading: 180 backing off, 0 forward, as `enemies::steer` turns it). It backs off in BACKSTEP until the view is
    /// within 66 degrees of the move, then walks, once; before the fix the side-back pick fell to a forward WALK, whose
    /// body swung back toward the move and into the back step's 45 degrees again.
    #[test]
    fn a_hound_backs_off_without_flipping() {
        let hound = |mt: i64| matches!(mt, 4 | 8 | 19 | 34 | 47);
        let (dt, d) = (1.0 / 30.0, |a: f32| a.to_radians());
        let way = d(150.0);
        let (mut view, mut body, mut mt) = (0.0f32, d(35.0), enemies::MT_WALK);
        let mut seq = vec![];
        for _ in 0..90 {
            let (now, back) = picked(avoid::pick(view, body, way, false, false), enemies::MT_WALK, hound, Some(mt));
            mt = now;
            if seq.last() != Some(&(mt, back)) {
                seq.push((mt, back));
            }
            let heading = if back { std::f32::consts::PI } else { 0.0 };
            body = avoid::body_turn(body, way - heading, false, 1.8, dt);
            view += (way - view).clamp(-d(162.0) * dt, d(162.0) * dt);
        }
        assert_eq!(seq, vec![(enemies::MT_BACKSTEP, true), (enemies::MT_WALK, false)]);
        assert!((body - way).abs() < 1e-3, "the body ends on the move: {}", body.to_degrees());
    }

    /// #444's third round (the review's e05 dashes dropping to a 4 m/s side step): at the dash pace a side-step pick plays
    /// the dash, whether it dashes already (the DASH MOTIONs send the run's side steps, 26 / 30, to the dash) or still
    /// runs (CT_DASH's reconcile, FUN_00047ac0, starts it from the run). At the run the side step is the run's, at a walk
    /// the walk's (the dash's MOTIONs send 29 / 33 to the slow steps, the hound's to WALK: the pace's own, None here).
    #[test]
    fn a_side_step_at_the_dash_pace_keeps_the_dash() {
        use avoid::Motion::*;
        let (walk, run, dash) = (enemies::MT_WALK, enemies::MT_RUN, enemies::MT_DASH);
        // ms_hf: both pairs of side steps and the dash; ms_hound: neither pair
        let hf = |mt: i64| matches!(mt, 4 | 8 | 19 | 26 | 28 | 29 | 30 | 32 | 33 | 34 | 47);
        let hound = |mt: i64| matches!(mt, 4 | 8 | 19 | 34 | 47);
        for left in [true, false] {
            for current in [Some(dash), Some(run), None] {
                assert_eq!(motion_for(Side { left }, dash, hf, current), Some(dash));
                assert_eq!(motion_for(Side { left }, dash, hound, current), Some(dash));
            }
            let (step, slow) = if left { (MT_MOVE_LEFT, enemies::MT_MOVE_LEFT_SLOW) } else { (MT_MOVE_RIGHT, enemies::MT_MOVE_RIGHT_SLOW) };
            assert_eq!(motion_for(Side { left }, run, hf, Some(dash)), Some(step));
            assert_eq!(motion_for(Side { left }, walk, hf, Some(dash)), Some(slow));
            assert_eq!(motion_for(Side { left }, walk, hound, Some(dash)), None);
        }
        // a dash's pick as the drive plays it: the forward case, the body on its move and the view 60 degrees off it,
        // which commands a side step, stays in the dash
        let d = |a: f32| a.to_radians();
        let pick = avoid::pick(0.0, d(60.0), d(60.0), false, true);
        assert_eq!(pick.motion, Side { left: true });
        assert_eq!(picked(pick, dash, hf, Some(dash)), (dash, false));
    }
}
