//! The enemy species' own behaviour (#129: the Shrike Soldier and Shrike Heavy, the first of
//! them), for a character of a type other than the squad's (`OTHER`: a test map NPC of any
//! type). The squad keeps its own rules (its root-motion locomotion; a hit on an AI member is
//! play_squad_hit.rs's, which never knocks it down: #471).
//! Sources: the spec and footage in `todo/129-shrikes/` (spec.md, notes.md), the leads in
//! `todo/110-enemy-species/leads.md` and `todo/128-enemy-types/leads.md`, and the functions cited
//! (viewer/docs/code-map/README.md).
//!
//!  - **Its motions** (`Motions`): the type's motion set's MOTION table, each motion type's clips
//!    by FUN_00130c50's rule (`Motion::clip`: the script, or with the gun up its ready-script), in
//!    both stances, `w1_` and `w2_` (#888): the game builds both and plays the one char+0x5b0 names
//!    (FUN_00150420, FUN_00150670), which FUN_0011aa20 sets from the gun in hand by the type's
//!    pickup mode (play.rs `stance_for`, `stance_of`). Its gait's clips come from the table too
//!    (`table_clips`), each stance set from its own stance: the default motion (idle_stop) and
//!    rp_idle, walk / rp_walk, the run (the hf's rp_run: it has no relaxed one), the dash, the back
//!    steps and the walking side steps; so do the drive's and the reactions' (`steer`,
//!    `start_once`). Only five motion sets have `Sc_w2_` clips (ms_brutus, ms_feral_colonist,
//!    ms_flint, ms_hawk, ms_tex); every other set's stance 2 is its stance 1.
//!  - **Moving by its type's speeds** (FUN_0012c6c0): the motion type picks one of `speeds`
//!    (crouch walk, walk, run, dash), the ground velocity eases toward it (4.5 a second, 7 slowing
//!    down: 0x3c05b8 / 0x3c05bc), and a walking clip plays at that speed over its own (at most
//!    x1.25, 0x3c05cc). Not by root motion, which only the reactions, dodges, dives and surprise
//!    use (FUN_0012cb40's list). The demo's NPCs only move by the test hook (`Drive`): the
//!    fighting AI that moves them in the game is out of scope.
//!  - **Hit reactions** (`damaged`; the analyst's reading of the brain, todo/129-shrikes/answers.md
//!    Q1 and Q2): a non-lethal hit that reaches the hit points goes on the brain's damage record;
//!    one that brings the last 2.7 s of it over half the max hit points is EVT_DAMAGE_HEAVY (the
//!    record emptied), any other EVT_DAMAGE_LIGHT. Its personality's entry draws a goal by weight
//!    (`default`'s heavy entry: KNOCKDOWN 1 : STUN 1 : NOOP 3; an entry under priority 18 never
//!    acts in a fight). A brain that knows no enemy (the demo's dummies) gets
//!    EVT_DAMAGED_NO_ENEMIES instead, whose entry posts EVT_USER2: KNOCKDOWN 1 : STUN 1, unless the
//!    hit's record has no attacker at all, a damage plate's or sphere's (`posted_event`, #488: the
//!    handler leaves at once, 0x3dce0), which draws nothing from such a brain. The two
//!    goals refuse to start in their cooldowns (a refused one struck out and the draw repeated).
//!    GOAL_STUN plays MT_DIZZY (stunned / stunned2 at random), GOAL_KNOCKDOWN MT_KNOCKDOWN
//!    (knockdown / knockdown2), once, at rate 1, by their clip's root, the state lasting the clip.
//!    The knock-down is a clip, not a ragdoll (take 14).
//!  - **The stamina shield** (`absorb`): the deathmatch Shrikes' (shield-type 2, 0x223690) takes a
//!    hit from the stamina first, the rest goes to the hit points in the same hit; the stamina
//!    refills at the type's stamina-recovery a second (`refill`, FUN_0011a840 for a type with
//!    h_e78efbb2).
//!  - **Death** (answers.md Q6, Q8): the game's ragdoll, the same for every character since #259
//!    (play_ragdoll.rs: bodies for the hit parts and their ancestors, FUN_00127290, the bones
//!    below them carried rigidly, the joints' ranges FUN_00113120's); the death line from its
//!    type's chatter library, through the chatter gate in the death frame, none of a type's three
//!    repeated before all are said (play_chatter.rs: FUN_00125f40, FUN_001371f0).
//!
//! Test hooks: `BF_TEST_NPC_MOTION=<s>,<n|aim|all>,<motion>[,<x>,<z>[,relaxed]]` (play_testtools.rs
//! reads it) drives an NPC in a motion type to a point; `BF_TEST_NPC`'s `frozen` behaviour stands
//! an NPC with its brain off (the takes' trainer freeze: no reactions); `BF_ENEMY_LOG=1` prints
//! the table, the draws, the motions, the drive (every half second), the shield and the death
//! line (as it starts, play_chatter.rs); `BF_RAGDOLL_LOG=1` the ragdoll's bodies and limits
//! (play_ragdoll.rs).

use super::*;
use bf_viewer::bf::character_type::{CharacterType, MotionSet, MOTION_TYPES};
use bf_viewer::bf::personality::{EVT_DAMAGED, EVT_DAMAGED_NO_ENEMIES, EVT_DAMAGE_HEAVY, EVT_DAMAGE_LIGHT, EVT_USER2, GOAL_KNOCKDOWN, GOAL_STUN, QG_CAUTIOUS};

/// The motion types this module names (default.xbe's MT_ name table 0x3bfdac; `MOTION_TYPES`).
pub const MT_BACKPEDAL: i64 = 3;
pub const MT_BACKSTEP: i64 = 4;
pub const MT_CROUCH: i64 = 6;
pub const MT_CROUCH_WALK: i64 = 7;
pub const MT_DASH: i64 = 8;
pub const MT_DIZZY: i64 = 14;
pub const MT_IDLE: i64 = 19;
pub const MT_KNOCKDOWN: i64 = 25;
pub const MT_MOVE_LEFT_BACK_SLOW: i64 = 28;
pub const MT_MOVE_LEFT_SLOW: i64 = 29;
pub const MT_MOVE_RIGHT_BACK_SLOW: i64 = 32;
pub const MT_MOVE_RIGHT_SLOW: i64 = 33;
pub const MT_RUN: i64 = 34;
pub const MT_WALK: i64 = 47;

/// FUN_00126a40: the running motion types (BACKPEDAL, MOVE_LEFT, _LEFT_BACK, _RIGHT, _RIGHT_BACK,
/// RUN), moved at the type's run speed (`speeds[2]`).
const RUNNING: [i64; 6] = [3, 26, 27, 30, 31, 34];
/// FUN_00126b40: the walking ones (BACKSTEP, the four MOVE_*_SLOW, WALK), at the walk speed
/// (`speeds[1]`), their clip at that speed over its own.
const WALKING: [i64; 6] = [4, 28, 29, 32, 33, 47];
/// FUN_0012cb40: the motion types that move by their clip's root, not by the speeds: DIVE,
/// DIZZY, the four dodges, KNOCKDOWN, SURPRISE (0xd-0x12, 0x19, 0x2c).
const BY_ROOT: [i64; 8] = [13, 14, 15, 16, 17, 18, 25, 44];
/// FUN_0012c6c0's ground velocity eases toward the wanted one at this rate a second (0x3c05b8),
/// or this one slowing down (0x3c05bc).
const SPEED_UP: f32 = 4.5;
const SLOW_DOWN: f32 = 7.0;
/// A walking clip plays at the walk speed over its own speed (`AnimDef::move_speed`), at most
/// this fast (0x3c05cc); a clip whose own speed is under play.rs's NO_CLIP_SPEED (0x3a4fe4)
/// plays at rate 1.
const MAX_WALK_RATE: f32 = 1.25;

/// How long after the hit the brain takes the damage event (s): the reaction is drawn then, and
/// its motion starts (`step`). A fit: the takes' take-damage row to the goal +0.28-0.38 s and to
/// the motion +0.37-0.46 s, in their column's time, which ran ahead of the game's clock after each
/// hit (single-console play steps the game by the frame's time, capped at 0.1 s: FUN_00068d20,
/// FUN_00069270; the hit log's stalls dropped the rest); the delay is the queued event waiting
/// for the attack goal to be interruptible, not readable statically. answers.md: about 0.3 s.
const REACTION_DELAY: f32 = 0.3;
/// The brain's damage record keeps the hits of the last this many seconds (brain+0x238 = 2.7,
/// 0x402ccccd, written once by the brain constructor FUN_000163f0 at 0x16719; FUN_0003da40 drops
/// the older), and a hit that brings its total over this share of the max hit points (0x3a4f74,
/// strictly more) is heavy (0x3e95f-0x3e9c1).
const DAMAGE_WINDOW: f32 = 2.7;
const HEAVY_SHARE: f32 = 0.5;
/// EVT_ENEMY_SEEN's priority in a fight (18, "constantly updated to be pri 18 if sight is kept"):
/// a damage entry below it never reaches the top of the brain's event heap while the character
/// fights (`default`'s light entry, -20.2 "TESTING"; answers.md Q1).
const FIGHT_PRIORITY: f32 = 18.0;
/// The reactions' cooldowns, [knock-down, stun] (s), set when one starts (FUN_000124f0 overwrites
/// them): a knock-down's start (goal 65, 0x40870) sets 6 and 3, a stun's (goal 63, 0x3f460) 2 and
/// 4; a goal refuses to start while its own runs (brain+0xd4, +0xe4). (They set the dive's too,
/// which the demo's enemies don't use, and the dodge's: `KNOCKDOWN_DODGE`, `STUN_DODGE`.)
const KNOCKDOWN_COOLDOWNS: [f32; 2] = [6.0, 3.0];
const STUN_COOLDOWNS: [f32; 2] = [2.0, 4.0];
/// The DODGE cooldown (brain+0x104, `vary::Vary::dodge_cool`: every dodge's start waits it out) a
/// reaction's start sets (s): a knock-down's 4 (0x40870), a stun's 2 (0x3f460). Since #385 the
/// demo's enemies dodge, so after a reaction ATTACK_VARY's DODGE_SHORT and EVT_SHOT_AT's GOAL_DODGE
/// wait for it as the game's do.
const KNOCKDOWN_DODGE: f32 = 4.0;
const STUN_DODGE: f32 = 2.0;
/// How far short of a drive's goal (m) the hook lets go, besides what the slide covers (the
/// demo's).
const ARRIVE: f32 = 0.15;

/// A character's MOTION table resolved to its clips (see the module notes), built at spawn.
#[derive(Default, Debug)]
pub struct Motions {
    /// per stance (0 the `Sc_w1_` clips, char+0x5b0 = 1; 1 the `Sc_w2_` clips, char+0x5b0 = 2: the
    /// stance sets of play.rs `stance_for`), per motion type, its MOTIONs in the file's order
    by_type: [HashMap<i64, Vec<MotionClips>>; 2],
}

/// One MOTION's clips in one stance: [slot 0, slot 1] x [script, ready-script] (`Motion::clip`), as
/// indices into the model's clips; the second slot is `stunned2`, `knockdown2`. And whether it
/// loops, and the direction its root moves over the clip (model space, -Z forward; None when it
/// stays put): the way its clip carries the body, which a drive turns the body by.
#[derive(Clone, Debug)]
pub struct MotionClips {
    pub clips: [[Option<usize>; 2]; 2],
    pub looping: bool,
    pub heading: [Option<f32>; 2],
}

impl Motions {
    /// The clip of motion type `mt` (its first MOTION's) in stance set `stance` (0 `Sc_w1_`, 1
    /// `Sc_w2_`: FUN_00150420 and FUN_00150670 take the clip slot 6 x (char+0x5b0 - 1) on, 0x150510,
    /// 0x15075b), slot `variant`, the ready-script's when `ready` (the script's when that one has
    /// none), and its MOTION.
    pub fn clip(&self, mt: i64, stance: usize, variant: usize, ready: bool) -> Option<(usize, &MotionClips)> {
        let m = self.by_type[stance.min(1)].get(&mt)?.first()?;
        let slot = &m.clips[variant.min(1)];
        let c = if ready { slot[1].or(slot[0]) } else { slot[0].or(slot[1]) }?;
        Some((c, m))
    }

    /// Whether the type has a clip for motion type `mt`: what the goals ask before they drive a
    /// motion (play_cover.rs `fallback`, play_fallback.rs `facing_mt` and `picked_mt`, play_goals.rs
    /// `run_stand_in`). Stance 1's answer, which is right for both stances by the data: on the five
    /// motion sets with `Sc_w2_` clips every MOTION's slot resolves at both stances or at neither, and
    /// on the other 17 stance 2 is stance 1 (`stance_two`); the ignored test
    /// `stance_two_resolves_as_stance_one_in_the_data` checks both against the game's data (#888).
    pub fn has(&self, mt: i64) -> bool {
        self.clip(mt, 0, 0, true).is_some()
    }

    /// How many slots of motion type `mt` have a clip (1 or 2: `stunned` and `stunned2`), stance 1's
    /// (FUN_00150670's draw is the LCG modulo the MOTION's count of scripts, MOTION+0x253, which no
    /// stance changes; 0x15079d).
    pub fn slots(&self, mt: i64) -> usize {
        self.by_type[0].get(&mt).and_then(|v| v.first()).map_or(0, |m| m.clips.iter().filter(|s| s.iter().any(|c| c.is_some())).count())
    }
}

/// The MOTION table of type `t` resolved against `model`'s clips (see `Motions`), in both stances as
/// FUN_00130c50 builds it (its 48 clips per MOTION: two alternatives x script and ready-script x `w1_`
/// and `w2_` x six suffixes; the suffix "" here); empty without its motion set. A MOTION that has no
/// clip at all in stance 2 takes its stance-1 clips there: **Reloaded's own**. The game leaves those
/// slots empty and plays nothing from one (FUN_00150420 0x150573, FUN_00150670 0x15081c test the slot),
/// but no type of the data reaches stance 2 on a set without `Sc_w2_` clips (the 146 records on those
/// sets are of pickup modes 0 and 4, which always give stance 1: FUN_0011aa20). In the data's 22
/// motion sets (the ignored test `stance_two_resolves_as_stance_one_in_the_data`) every slot of the
/// five two-stance sets' MOTIONs resolves at both stances or at neither, and on the other 17 a MOTION
/// has a clip in stance 2 only where its clip's name doesn't take the stance, and then it is stance
/// 1's: a script that names its clip in full (prefix-type 0: the jumps, the slides, the hounds' gas
/// attacks and idles, the militia's rp walks ...) and ms_shadoon_head's `head_idle`, found as
/// `Sc_head_idle` with no stance. So a type on a single-stance set has the same table in both, as
/// before #888, whatever stance one of Reloaded's own types might give it.
pub fn motions(model: &Character, game: &Game, t: &CharacterType) -> Motions {
    let mut out = Motions::default();
    let Some(ms) = game.motion_sets.get(&t.motion_set) else { return out };
    let has = |c: u32| model.anims.iter().any(|a| a.name == c);
    let heading = |c: Option<usize>| c.and_then(|c| {
        let d = model.anims[c].duration;
        let r = locomotion::root_position(model, game, c, d * 0.999) - locomotion::root_position(model, game, c, 0.0);
        (Vec2::new(r.x, r.z).length() > 0.05).then(|| (-r.x).atan2(-r.z))
    });
    for m in &ms.motions {
        // (the stance's clips, `Motion::clip`'s stance 1 for `w1_` and 2 for `w2_`)
        let resolve = |stance: usize| {
            let clip = |v: usize, ready: bool| m.clip(v, ready, stance, 0, has).and_then(|n| model.anim_by_name(&n));
            let clips = [[clip(0, false), clip(0, true)], [clip(1, false), clip(1, true)]];
            let heading = [heading(clips[0][1].or(clips[0][0])), heading(clips[0][0].or(clips[0][1]))];
            MotionClips { clips, looping: m.looping, heading }
        };
        let w1 = resolve(1);
        let w2 = stance_two(resolve(2), &w1);
        out.by_type[0].entry(m.motion_type).or_default().push(w1);
        out.by_type[1].entry(m.motion_type).or_default().push(w2);
    }
    // BF_ENEMY_LOG: the table, each clip with its length, own speed (h_f9628571), root travel
    // over the clip and its heading; then each MOTION whose stance-2 clips differ (`w2`: the five
    // two-stance sets', #888)
    if std::env::var("BF_ENEMY_LOG").is_ok() {
        let mut types: Vec<&i64> = out.by_type[0].keys().collect();
        types.sort();
        let show = |c: Option<usize>| c.map_or("-".to_string(), |c| {
            let a = &model.anims[c];
            let r = locomotion::root_position(model, game, c, a.duration * 0.999) - locomotion::root_position(model, game, c, 0.0);
            format!("{c} {:.2}s speed {:?} root ({:.2}, {:.2}) {:.2} m", a.duration, a.move_speed.map(|s| (s * 100.0).round() / 100.0), r.x, r.z,
                    Vec2::new(r.x, r.z).length())
        });
        let line = |mt: i64, mc: &MotionClips, stance: &str| {
            println!("type h_{:08x} {mt:2} {:<22}{stance} script {} | ready {} | 2nd {} / {} | loop {} heading {:?}", t.key, mt_name(mt), show(mc.clips[0][0]),
                     show(mc.clips[0][1]), show(mc.clips[1][0]), show(mc.clips[1][1]), mc.looping, mc.heading.map(|h| h.map(|h| h.to_degrees().round())));
        };
        for &mt in &types {
            for mc in &out.by_type[0][mt] {
                line(*mt, mc, "");
            }
        }
        for &mt in &types {
            for (w1, w2) in out.by_type[0][mt].iter().zip(&out.by_type[1][mt]) {
                if w1.clips != w2.clips {
                    line(*mt, w2, " w2");
                }
            }
        }
    }
    out
}

/// A MOTION's clips in stance set 2 (`w2`, `Motion::clip`'s stance 2), or its stance-1 clips (`w1`) where
/// it has none at all in stance 2: Reloaded's own fallback for the 17 single-stance sets (`motions`).
fn stance_two(w2: MotionClips, w1: &MotionClips) -> MotionClips {
    if w2.clips.iter().flatten().any(Option::is_some) { w2 } else { w1.clone() }
}

/// The gait clips of a character of type `OTHER` from its MOTION table (`motions`), over what
/// `pick_clips` found by the squad's names: per stance slot, from that stance's clips (#888: slot
/// k + 1's set from stance k + 1, as the game plays the MOTION's clip of the stance char+0x5b0 names,
/// FUN_00150420 and FUN_00150670; before, both slots took stance 1's, so a deathmatch Hawk held her
/// Bower 20 in her pistol's pose), the carried set from the scripts and the ready set from the
/// ready-scripts. The idle is the sequence's default motion (idle_stop,
/// FUN_00130c50's type+0x2b8: what a spawned character begins in; the takes' frozen Heavy stands in its
/// pose, gun low across the body, take 01 at 35 s), the ready one its ready-script (rp_idle). (The
/// squad's idle is its general idle, idle_general.) Its other idle MOTIONs, general-idle and cautious-idle
/// (the look-around), are `clips.idle`, per stance too, which the idle pick takes at the default motion's
/// end (play_idle_pick.rs, #620; every character of a type of its own, brain or none, #932).
/// walk and run MT_WALK and MT_RUN (the Shrike Heavy's MT_RUN plays rp_run both ways), the sprint
/// MT_DASH, the back steps MT_BACKSTEP (walk) and MT_BACKPEDAL (run), the side steps the walking
/// MOVE_*_SLOW (the Shrike Soldier has none: its sides are run strafes, which only the hook
/// plays), and for the type whose arm aims, the Shadoon, the running MOVE_* too: they are all his side steps,
/// walked and run, where the arm aims (#952, play_arm_aim.rs `pick`, `aims_here`). The walking ones are then the
/// first-person view's alone, and to the right they keep the gun-down clip, as the ready one is put together for
/// that arm (`fill_in`).
/// The dodge is the carried set's, MT_DODGE_LEFT and _RIGHT per stance ("dodge_l " for both ready
/// states; the hounds' "side_walk_l "), which the `Action::Dodge` of a player or a member plays (#934; before, both
/// stances took the data pick's one clip, a short dodge on a side or both for the ferals, the Confed marines' set,
/// the priests and the Shrike Heavy). A motion the table lacks keeps `pick_clips`' choice. `clips.loco`, the
/// base set (the rest pose that the head height, the feet and the soles' lift are measured on at spawn), takes
/// stance 1's, as before #888. With no gun the gait reads stance set 0 (play.rs `step_player`: `slots[0]`),
/// stance 1's, as the game's draw gives stance 1 with no gun (FUN_00123fa0 at 0x12419e). Last, the ground speeds
/// are built again from the slots' clips as they now are (#935: built from the by-name pick's alone, they missed
/// each gait clip the table gives another name, so the run or the dash that played it moved by its root), and with
/// them the deathmatch Hunter Lord's run on his dash's clip (`speed::dash_run`) and, where the arm aims, the paces of
/// his side steps (`arm_aim::side_paces`).
pub fn table_clips(clips: &mut Clips, model: &Character, m: &Motions, game: &Game, t: &CharacterType) {
    let arm_aims = game.motion_sets.get(&t.motion_set).is_some_and(arm_aim::one_clip_stand);
    for (stance, slot) in clips.slots.iter_mut().enumerate() {
        let idle = |ready: bool| table_idle(m, game, t, stance, ready);
        let get = |mt: i64, ready: bool| m.clip(mt, stance, 0, ready).map(|c| c.0);
        for (set, ready) in [(&mut slot.carry, false), (&mut slot.rp, true)] {
            set.idle = idle(ready).or(set.idle);
            set.walk = get(MT_WALK, ready).or(set.walk);
            set.run = get(MT_RUN, ready).or(set.run);
            set.sprint = get(MT_DASH, ready).or(set.sprint);
            set.walk_back = get(MT_BACKSTEP, ready).or(set.walk_back);
            set.run_back = get(MT_BACKPEDAL, ready).or(set.run_back);
        }
        slot.carry.dodge_left = get(cover::MT_DODGE_LEFT, false).or(slot.carry.dodge_left);
        slot.carry.dodge_right = get(cover::MT_DODGE_RIGHT, false).or(slot.carry.dodge_right);
        let sides = [MT_MOVE_LEFT_SLOW, MT_MOVE_RIGHT_SLOW, MT_MOVE_LEFT_BACK_SLOW, MT_MOVE_RIGHT_BACK_SLOW];
        for (k, mt) in sides.into_iter().enumerate() {
            slot.rp_side[k] = get(mt, true).or(slot.rp_side[k]);
        }
        let runs = [cover::MT_MOVE_LEFT, cover::MT_MOVE_RIGHT, cover::MT_MOVE_LEFT_BACK, cover::MT_MOVE_RIGHT_BACK];
        for (k, mt) in runs.into_iter().enumerate().filter(|_| arm_aims) {
            slot.rp_side_run[k] = get(mt, true).or(slot.rp_side_run[k]);
        }
        if arm_aims {
            slot.rp_side[1] = get(MT_MOVE_RIGHT_SLOW, false).or(slot.rp_side[1]);
        }
    }
    // (the sequence's other idle MOTIONs, by their names, per stance: the pick takes them at its clips' ends, play_idle_pick.rs)
    if let Some(ms) = game.motion_sets.get(&t.motion_set) {
        clips.idle = [0, 1].map(|stance| idle_pick::Clips {
            general: motion_clip(m, ms, ms.general_idle, stance, false),
            cautious: motion_clip(m, ms, ms.cautious_idle, stance, false),
        });
        // BF_ENEMY_LOG: the three idle MOTIONs' `transition` (s) and next-motion, which the pick's blend would follow
        if std::env::var("BF_ENEMY_LOG").is_ok() {
            for (what, name) in [("default", ms.default_motion), ("general-idle", ms.general_idle), ("cautious-idle", ms.cautious_idle)] {
                if let Some(mo) = ms.motions.iter().find(|x| x.name == name) {
                    println!("type h_{:08x} idle sequence {what}: MOTION h_{name:08x} transition {} s, next h_{:08x}, loop {}", t.key, mo.transition, mo.next, mo.looping);
                }
            }
        }
    }
    let get = |mt: i64| m.clip(mt, 0, 0, false).map(|c| c.0);
    clips.loco.idle = table_idle(m, game, t, 0, false).or(clips.loco.idle);
    clips.loco.walk = get(MT_WALK).or(clips.loco.walk);
    clips.loco.run = get(MT_RUN).or(clips.loco.run);
    clips.loco.walk_back = get(MT_BACKSTEP).or(clips.loco.walk_back);
    clips.loco.run_back = get(MT_BACKPEDAL).or(clips.loco.run_back);
    clips.ground = speed::clip_speeds(model, game, &clips.slots);
    if arm_aims {
        arm_aim::side_paces(&mut clips.ground, &clips.slots);
    }
    clips.dash_run = speed::dash_run(&mut clips.ground, &clips.slots, t);
}

/// The idle of a character of type `OTHER` from its MOTION table (`motions`; `table_clips`' idle) in
/// stance set `stance` (0 `Sc_w1_`, 1 `Sc_w2_`): its sequence's default motion by its MOTION name, else
/// MT_IDLE's first; the ready-script's for `ready` (the script's when that one has none). Also the
/// editor's standing pose (play_npc_ghost.rs `idles`, #521), in its first gun's stance (#888).
pub fn table_idle(m: &Motions, game: &Game, t: &CharacterType, stance: usize, ready: bool) -> Option<usize> {
    let ms = game.motion_sets.get(&t.motion_set);
    let default = ms.map_or(0, |ms| ms.default_motion);
    let named = ms.and_then(|ms| motion_clip(m, ms, default, stance, ready));
    named.or(m.clip(MT_IDLE, stance, 0, ready).map(|c| c.0))
}

/// The clip of the MOTION called `name` in motion set `ms` (the file's first of that name) in stance set `stance` (0
/// `Sc_w1_`, 1 `Sc_w2_`), slot 0: its script's, or its ready-script's for `ready` (the script's when that one has none).
/// The sequence's three idle MOTIONs are found by it (`table_idle`: the default motion; `table_clips`: the general and
/// the cautious idle, #620).
pub fn motion_clip(m: &Motions, ms: &MotionSet, name: u32, stance: usize, ready: bool) -> Option<usize> {
    let i = ms.motions.iter().position(|x| x.name == name)?;
    let mt = ms.motions[i].motion_type;
    let k = ms.motions[..i].iter().filter(|x| x.motion_type == mt).count();
    let c = m.by_type[stance.min(1)].get(&mt)?.get(k)?;
    if ready { c.clips[0][1].or(c.clips[0][0]) } else { c.clips[0][0].or(c.clips[0][1]) }
}

/// An enemy's own state (`Player::enemy`; the squad's stays at its default, but for the weapons
/// and `<ai>` of the placement a squad member starts from: play_triggers.rs `SquadSpawn::dress`).
#[derive(Default)]
pub struct State {
    /// its personality (a `Game::personalities` name): the placement's personality-freewill
    /// (char+0x1bc, FUN_00110cd0) when it was spawned from one, else its type's; 0 none
    pub personality: u32,
    /// the weapons of the placement it was spawned from (its `<inventory><weapon>`, the second
    /// slot empty on every enemy: e34's A50s, Saryl-45s, Rail RVRs); None: its type's (the
    /// character's property handler 0x112eb0 gives a placement's inventory, FUN_001130e0)
    pub weapons: Option<Vec<u32>>,
    /// what the placement it was spawned from leaves when it dies (`<h_0f77963d inventory-drop>`,
    /// FUN_00156390 at 0x156666: `Placement::drops`); the memory chip's drop (play_dna.rs
    /// `drop_chips`) is made only when it lists the chip. None: not from a placement (the squad's
    /// own members, a test map NPC), where the squad's rule stands (a chip). Set on a level
    /// character that joined the squad, #265: the V-squad marines' templates carry an empty
    /// `<h_0f77963d/>`, so their deaths leave none
    pub drops: Option<Vec<u32>>,
    /// the gun the map editor gave it (#629, play_gun_choice.rs): its weapon slot and the gun (a
    /// `Game::weapons` key), put in that slot of the inventory it starts with (`inventory_of`) in
    /// place of what the list above or its type has there; None: its own. The demo's tool, not
    /// the game's data: a test map NPC's, or a squad slot's (`Guns::squad`, dressed on at F5)
    pub gun: Option<(usize, u32)>,
    /// the `<ai>` of the placement it came from (FUN_00110cd0 copies it to char+0x1b8, the
    /// sensor's): its sight distance and field of view (play_brain.rs `Sensor::set`, #197); None
    /// from none (a squad member on a map that doesn't place it, a test map NPC of a type)
    pub ai: Option<bf_viewer::bf::character_type::PlacementAi>,
    /// the motion playing in place of its gait (a reaction, or the hook's)
    pub motion: Option<Playing>,
    /// a damage event the brain takes in this many seconds (REACTION_DELAY), when its reaction
    /// is drawn: the event, and the yaw that faces the shooter (the clip turned away from the
    /// hit: see `start_once`)
    pub pending: Option<(f32, i64, Option<f32>)>,
    /// the brain's damage record (brain+0x224): (sim time, amount) of the hits that reached the
    /// hit points in the last DAMAGE_WINDOW s
    pub record: Vec<(f32, f32)>,
    /// the reactions' cooldowns left (s): knock-down, stun (brain+0xd4, +0xe4)
    pub cooldowns: [f32; 2],
    /// damage events posted during a reaction, waiting for it to end: (the entry's priority, the
    /// event, the yaw that faces the shooter), one per event (`State::queue`: FUN_000161b0 merges a
    /// second of the same id into the one queued, the one due included). The demo's: in the game
    /// the decay 86.86 (the damage entries') leaves the priority as it is but marks a one-shot,
    /// which the brain's event heap (brain+0x404, FUN_0001d800) keeps past an AI step only as its
    /// front (FUN_0001b4b0's second pass; #388, #389), and EVT_USER2's 0 keeps it until taken. The
    /// demo takes them once the reaction is done; under GOAL_ALERT's 26 a one-shot at or under it
    /// goes there and then, as one coming due does (`step`, `settle`)
    pub queued: Vec<(f32, i64, Option<f32>)>,
    /// its brain is off (BF_TEST_NPC's `frozen`: the takes' trainer freeze, brain mode 6, which
    /// gets no damage message, 0x3dd83): no reactions
    pub frozen: bool,
    /// the test hook's drive (BF_TEST_NPC_MOTION)
    pub drive: Option<Drive>,
    /// the ground velocity (world, m/s; the game's char+0x470), eased toward the wanted one
    pub velocity: Vec3,
    /// its type's stamina-recovery (a second; 0 none) and whether its stamina shields it (the
    /// type's shield-type 2), set at spawn
    pub recovery: f32,
    pub stamina_shield: bool,
    /// the playing clip begins anew this frame, though the top of the stack is the same clip (a
    /// second knock-down)
    pub restart: bool,
    /// the idle MOTION it stands in while it stands: the default motion, the general idle or the look-around (#620,
    /// #932, play_idle_pick.rs)
    pub idle: idle_pick::Pick,
    /// the drive turned the body this frame (`steer`): a moving character's body is its move's, FUN_001195c0's
    /// target (char+0x4a0) taken by the step at 0x11d7fb, and nothing else turns it, as FUN_00119fa0's
    /// follow of the view runs only for a character standing (its motion IDLE, NONE or STOP). So `step_player`'s
    /// gait leaves the body alone this frame (play.rs `step_player`; its turns to the aim and to a settle
    /// heading pulled the body away from the move at 9 rad/s, and with the drive's step back at 400-720 degrees
    /// a second the two alternated, #444's review)
    pub steered: bool,
}

impl State {
    /// Queues damage event `event` (its entry's `priority`, the yaw `face` that faces the shooter) to wait for the
    /// reaction (`queued`), as FUN_0003d970 inserts an event in the brain's queue: FUN_000161b0 finds one of the same
    /// id already queued, the one due (`pending`) or one waiting, and FUN_0003d810 refreshes it in place (the newest
    /// hit's way), so no copy is queued: two pellets of one shot draw one reaction (#389's review). A simplification:
    /// FUN_000161b0 also matches the event's kind and, for kind 2, its contact, so hits from two different shooters
    /// stay two events in the game; the demo merges by id alone (#389's round-3 review). Whether it was
    /// merged into one.
    pub fn queue(&mut self, priority: f32, event: i64, face: Option<f32>) -> bool {
        if let Some(p) = self.pending.as_mut().filter(|p| p.1 == event) {
            p.2 = face.or(p.2);
            return true;
        }
        if let Some(q) = self.queued.iter_mut().find(|q| q.1 == event) {
            q.2 = face.or(q.2);
            return true;
        }
        self.queued.push((priority, event, face));
        false
    }
}

/// The damage events waiting (`State::queued`) while GOAL_ALERT holds the brain at priority `alert` (its event
/// queued or its goal running, #389's review): a one-shot (`one_shot`: the decay 86.86) at or under it isn't the
/// queue's front at the AI step's end and goes (FUN_0001b4b0's second pass), as one coming due under it does
/// (`step`); one without the decay waits on, and one over it is taken (`next_due`). The ones that went, (priority,
/// event).
fn settle(queued: &mut Vec<(f32, i64, Option<f32>)>, alert: f32, one_shot: impl Fn(i64) -> bool) -> Vec<(f32, i64)> {
    let mut gone = vec![];
    queued.retain(|&(p, event, _)| {
        let goes = p <= alert && one_shot(event);
        if goes {
            gone.push((p, event));
        }
        !goes
    });
    gone
}

/// The next damage event waiting (`State::queued`) the brain takes once its reaction is done: the highest
/// priority's (the later queued of two alike), taken out; none while GOAL_ALERT holds the brain at `alert` and the
/// highest is at or under it (it waits through ALERT, `settle`).
fn next_due(queued: &mut Vec<(f32, i64, Option<f32>)>, alert: Option<f32>) -> Option<(f32, i64, Option<f32>)> {
    let at = (0..queued.len()).max_by(|&a, &b| queued[a].0.total_cmp(&queued[b].0))?;
    if alert.is_some_and(|a| queued[at].0 <= a) {
        return None;
    }
    Some(queued.remove(at))
}

/// Whether personality `personality`'s entry for `event` has the one-shot decay (h_f167afaa exactly 86.86,
/// play_alarm.rs `ONE_SHOT`): FUN_0001b4b0's second pass takes such an event out at the AI step's end unless it is
/// the queue's front (#388, #389).
fn one_shot(game: &Game, personality: u32, event: i64) -> bool {
    game.personality_entry(personality, event).is_some_and(|e| (e.h_f167afaa - alarm::ONE_SHOT).abs() < 1e-4)
}

/// A motion played in place of the gait (`State::motion`).
#[derive(Clone, Copy, Debug)]
pub struct Playing {
    /// its motion type (the MT_ enum) and clip
    pub mt: i64,
    pub clip: usize,
    /// plays once (a reaction), or loops (a drive's)
    pub once: bool,
    /// seconds into it, and how long the motion lasts (a reaction's whole state)
    pub time: f32,
    pub hold: f32,
    /// it moves by its clip's root (FUN_0012cb40's list), not by the speeds
    pub by_root: bool,
    /// its clip's rate (a walking clip's speed over its own)
    pub rate: f32,
}

/// The test hook's drive, and a level character's walk (play_goals.rs `go`): a motion type held
/// until the goal is reached (or for good).
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub mt: i64,
    /// where to (x, z); None: in place
    pub goal: Option<Vec2>,
    /// the ready-script's clips (the gun raised, as every Shrike in the takes), else the script's
    pub ready: bool,
    /// it walks aiming and firing at a target (ATTACK_FALLBACK's, play_fallback.rs: the game's
    /// update fires through FUN_00024f80 and walks in the same frame): `step` leaves its aim and
    /// fire inputs where the brain set them, instead of dropping them as it does for the approach
    /// (whose walk holds fire) and the hook's drive
    pub fire: bool,
    /// the AI's motion pick was the backward case (FUN_001195c0 leaves char+0x800 = 0: backing
    /// off, straight or sideways): FUN_0012cb40 takes another 0.8 off the speed of a character no
    /// human drives (`speed::AI_BACK_FACTOR`), so take07's Ugly backs off at 0.8 x its walk speed,
    /// 1.82 of 2.3 m/s; the hook's backstep, no pick behind it, keeps the full speed
    pub back: bool,
}

/// What `step` tells `step_player`: the clip to play instead of the gait's, once or looping, at
/// what rate, and whether it moves the body by its root (else by `State::velocity`). A script's
/// clip (a 104, play_script_body.rs `clip_step`) is one too, with `ease` set.
pub struct Scripted {
    pub clip: usize,
    pub once: bool,
    pub rate: f32,
    pub by_root: bool,
    /// Some for a script's clip: it begins at its own time 0, in place (the body isn't moved by its
    /// root), faded in over this many seconds and smoothstep-eased (the blink's block, FUN_000ce0e0:
    /// the first real of the 104's data); None for an enemy's own motion
    pub ease: Option<f32>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, refill.after(update_player).run_if(in_state(AppState::Playing)));
}

/// Whether `u` is an enemy of a type of its own (none of the squad's four: `Player::own_type`),
/// which this module runs: a test map NPC, a level's character, or a squad member of such a type (on
/// the test map, #302, or a level character that joined the squad, #265: the tutorial's marines),
/// which shields and dies as its type does whoever controls it, and reacts to hits as its type does
/// while the AI drives it (its brain is off while a player controls it: `damaged`, #200). It isn't
/// "no player drives it": one a player controls moves by its type's speeds (play_speed.rs
/// `moves_by_type`, #265).
pub fn enemy(u: &Player) -> bool {
    u.own_type()
}

/// Whether the drive moves `u`: an enemy of a type of its own (`enemy`), or a character of a squad type with a
/// bot's brain (#936: the bot squads a test hook puts in a squad deathmatch, made of the campaign squad's types,
/// play_bots.rs `spawn`; the other team's members are types of their own, Brute Force's `sdm_bf` ones among them),
/// whose walks would otherwise move nothing (play_goals.rs `go`). It walks, runs and dodges by its type's MOTION
/// clips and speeds, as a deathmatch bot does, and stands and fights on the squad's own gaits (`spawn_unit` loads
/// the table for it and leaves its gait clips). What hits do to it is as before: `damaged` is an enemy's alone.
/// It reads the brain, which `think` takes out of the Player while it runs: what asks from there (play_goals.rs's
/// view turn, play_fallback.rs) asks the type alone (`enemy`). **Temporary** with that hunt, until #856 makes the
/// other team a squad.
pub fn driven(u: &Player) -> bool {
    enemy(u) || u.brain.as_ref().is_some_and(|b| b.is_bot())
}

/// Whether `u` is reacting to a hit (its event due, or the reaction playing): a hit meanwhile
/// starts no reaction, its event waits for this one's end (`State::queued`; take 12's and take
/// 14's hits during a stun drew none).
pub fn reacting(u: &Player) -> bool {
    u.enemy.pending.is_some() || reaction_playing(u)
}

/// A skill's toggle took `u`'s body for its motion (MT_TOGGLE_SPECIAL, play_skills.rs `start_pose`, and
/// every frame the motion plays: `step`): a
/// character the AI plays, a test map NPC or a level's character (`npc` set), stops where it stands. The
/// MOTION's h_f6a410e6 has FUN_001195c0 skip the stick's move and turn, and the move a goal had it
/// making is the AI's stick (FUN_0004d970), which the goal that sent the toggle no longer sends
/// (GOAL_ATTACK_MOLOTOV's run returns before its move once its step is 2, FUN_000370b0): the cloud of
/// the footage's Molotov Mutant bursts 0.1 m from where it toggled (take02: Tex 4.4 m from it at the
/// toggle, 4.3 m at the burst), so the dash does not carry it on. The drive, a gait's motion and the
/// velocity are dropped; a hit reaction is left (it has no transition 45 and the toggle refused). A
/// character a player or the squad's AI plays (no `npc`) is left alone: its move is the controls',
/// which `skills::holds_still` skips already.
pub fn hold(u: &mut Player) {
    if u.npc.is_none() || !enemy(u) {
        return;
    }
    u.enemy.drive = None;
    if u.enemy.motion.is_some_and(|m| !reaction(m.mt)) {
        u.enemy.motion = None;
    }
    u.enemy.velocity = Vec3::ZERO;
    let yaw = u.yaw;
    if let Some(n) = u.npc.as_mut() {
        n.face = yaw;
    }
}

/// Whether a hit reaction's clip (a stun or a knock-down: `reaction`) is playing now, not merely due
/// (`reacting`'s `pending`): it replaces the MOTION the character was in, so a skill's whole-body motion
/// is cut by it (play_skills.rs `step`, `SkillKind::cut`, #374). It is
/// also the reaction goal (GOAL_STUN or GOAL_KNOCKDOWN, drawn from a damage event) the goal machine
/// pushed over the running one (FUN_0003b580), which it starts again when this is over
/// (play_restart.rs, #385); not while the event is only due (its draw may come to NOOP, which pushes
/// nothing).
pub fn reaction_playing(u: &Player) -> bool {
    u.enemy.motion.is_some_and(|m| reaction(m.mt))
}

/// Whether a damage event of `u`'s, due (`State::pending`) or waiting (`State::queued`), has a personality entry over
/// `priority`: the involuntary EVT_USER2 (100) a hit on a brain that knew no enemy posts (#389). GOAL_ALERT's take (26)
/// waits for it, as the queue's front: the stun or knock-down it draws comes first. (One waiting is taken once the
/// reaction is done, ALERT's event queued or not: `step`'s `next_due`, so the wait ends.)
pub fn pending_over(u: &Player, game: &Game, priority: f32) -> bool {
    due_over(&u.enemy, priority, |event| game.personality_entry(u.enemy.personality, event).map(|e| e.priority))
}

/// The damage events `u`'s brain holds in its heap (`State::pending` the one due, `State::queued` the ones waiting for its
/// reaction), each with its priority in the brain's personality (`priority`: the queued ones' own, the entry's at the time; the
/// one due looked up, and left out without an entry): what a level script's filter reads of its queue (#450, play_event_filter.rs).
pub fn held(u: &Player, priority: event_filter::Priorities) -> Vec<(i64, f32)> {
    let due = u.enemy.pending.and_then(|(_, event, _)| priority(event).map(|p| (event, p)));
    u.enemy.queued.iter().map(|&(priority, event, _)| (event, priority)).chain(due).collect()
}

/// `pending_over`'s test on an enemy state, with `priority_of` an event's entry's priority (None: no entry).
fn due_over(st: &State, priority: f32, priority_of: impl Fn(i64) -> Option<f32>) -> bool {
    let over = |event: i64| priority_of(event).is_some_and(|p| p > priority);
    st.pending.is_some_and(|(_, event, _)| over(event)) || st.queued.iter().any(|&(_, event, _)| over(event))
}

/// The speed (m/s) motion type `mt` moves at, by FUN_0012c6c0 with the stick (the drive's
/// request) at full: the type's crouch walk for MT_CROUCH_WALK, walk for the walking types, run
/// for the running ones, dash for MT_DASH, 0 for the rest.
pub fn speed(t: &CharacterType, mt: i64) -> f32 {
    match mt {
        MT_CROUCH_WALK => t.speeds[0],
        MT_DASH => t.speeds[3],
        mt if WALKING.contains(&mt) => t.speeds[1],
        mt if RUNNING.contains(&mt) => t.speeds[2],
        _ => 0.0,
    }
}

/// A motion type by name (MT_ without the prefix, any case: `walk`, `move_left`, `dizzy`) or
/// number.
pub fn motion_type(s: &str) -> Option<i64> {
    let s = s.trim().to_ascii_uppercase();
    let s = s.strip_prefix("MT_").unwrap_or(&s);
    s.parse::<i64>().ok().filter(|&n| (0..MOTION_TYPES.len() as i64).contains(&n))
        .or_else(|| MOTION_TYPES.iter().position(|&n| n == s).map(|n| n as i64))
}

/// The motion type's name, for logs.
pub fn mt_name(mt: i64) -> &'static str {
    MOTION_TYPES.get(mt as usize).copied().unwrap_or("?")
}

/// Everything of `u`'s own motions stops at once: a drive (a dodge or dive among them), the motion playing (a stun or knock-down
/// among them) and a damage event due or waiting; the cooldowns and the record run on. For one that has just boarded a hummer's seat
/// (#668, play_vehicle_seated.rs `boarded`): its body is drawn sat there, its pelvis on the seat, and a clip that moves or throws the
/// body would be drawn through the hull, so nothing it was playing goes on in the seat, and `damaged` starts nothing there.
/// **The demo's own** (the game has no riding).
pub fn stop(u: &mut Player) {
    u.enemy.drive = None;
    u.enemy.motion = None;
    u.enemy.pending = None;
    u.enemy.queued.clear();
    u.enemy.velocity = Vec3::ZERO;
}

/// A drive (the test hook): start motion type `mt` toward `goal` (or in place). A motion that
/// plays once (a reaction's, a dodge) plays through and ends.
pub fn drive(u: &mut Player, mt: i64, goal: Option<Vec2>, ready: bool) {
    u.enemy.drive = Some(Drive { mt, goal, ready, fire: false, back: false });
    u.enemy.motion = None;
    u.enemy.pending = None;
}

/// A non-lethal hit of `amount` (after every factor and the stamina shield: what take-damage,
/// FUN_002232d0, sends with CBT_DAMAGED) reached `u`'s hit points from the way `way` (the shot's,
/// world): the brain's damage message and event, its personality's draw (answers.md Q1; the brain's
/// handler 0x3dce0, CBT_DAMAGED at 0x3e528 posting EVT_DAMAGED, handled at 0x3e756):
///  1. the hit goes on the damage record (FUN_0003dab0), which keeps the last DAMAGE_WINDOW s;
///  2. a brain that knows an enemy (the demo: an NPC set to fight that aims at a hostile, has one in contact or
///     holds a turret with its ray clear, or a level character's brain with a contact, play_brain.rs `knows_enemy`; all in
///     `knows_an_enemy` below) posts EVT_DAMAGE_HEAVY when the record's total is over HEAVY_SHARE of the max hit points (the
///     record emptied), else EVT_DAMAGE_LIGHT; an entry under FIGHT_PRIORITY never acts;
///  3. one that knows none (brain+0x3c4 bit 7; the demo's dummies) posts EVT_DAMAGED_NO_ENEMIES,
///     whose entry posts EVT_USER2 ("Involuntary response", KNOCKDOWN 1 : STUN 1 at 100), unless the
///     record has a null attacker (`null_attacker`: a damage plate's or sphere's, FUN_001f8510's, #488, or a turret's instant
///     ray, FUN_00230040 at 0x23018d-0x230194, #549), when
///     the handler leaves at once and nothing is posted (`posted_event`; ai.md's 0x3dce0 (#471) row: "with
///     no enemy known, a null attacker ... out"). A grenade's record names its thrower and a turret's bolt its
///     weapon (#492), so they keep EVT_DAMAGED_NO_ENEMIES. A blast or an effect's damage area nobody caused has
///     a null attacker too (FUN_0022c4d0 and FUN_0021ade0 put 0 in +0x14, read for #916), so the game posts
///     nothing for it; Reloaded doesn't mark it yet and keeps its reaction, as before;
///  4. REACTION_DELAY s later the brain takes the event (`step`): the entry's draw
///     (`take_event`); STUN or KNOCKDOWN starts then, NOOP does nothing.
/// One in a hummer's seat, or lying limp thrown out of one (#668, a friendly NPC riding along: play_vehicle_seated.rs), keeps the
/// record and relays the events, but nothing comes due: **the demo's own**, its seat holds the body drawn sat there.
/// A frozen brain gets nothing (mode 6), nor does the character a player controls (#200): passing a
/// player's control to a character (FUN_0008a720) sets its char+0x834 bit 3 (0x129430), and
/// FUN_00129530 then switches its player controller on and its brain off (the brain's vtable +0x10,
/// brain+0x14 bit 1 cleared); the brain's CBT_DAMAGED case begins by testing that bit (0x3e528:
/// `test byte [brain+0x14], 2`, out with it clear), so no record, no event and no reaction (#200
/// take03: the Confed Marine hit by his own Orbital Beam stays in motion state 19 through both
/// hits). While an event is due or a reaction plays the event waits in the demo
/// (`State::queued`), one per id: a second of the same id is merged into the one queued, the one
/// due included (FUN_000161b0, `State::queue`: two pellets of one shot draw one reaction). STUN and
/// KNOCKDOWN are uninterruptible goals (class 0x30 in the goal table 0x4a5908, filled by
/// FUN_000560c0; the event processing tests 0x20), so the game takes no event meanwhile, and a
/// one-shot (the damage entries' decay 86.86) stays queued only as the front at each AI step's end
/// (FUN_0001b4b0's second pass: the priority doesn't decay). The demo takes the queued events,
/// highest priority first, once the reaction's goal is done (`step`), when the cooldowns mostly
/// refuse them (not a knock-down 2.0 s into the Heavy's 2.17 s stunned2); under GOAL_ALERT a
/// one-shot at or under its 26 goes instead (`settle`). Not done: the reaction's own event stays
/// queued while it plays (FUN_0003abe0's row) and the reaction's pop takes the front event of its id
/// (FUN_000230d0 at 0x379ae), so in the game a hit of that id during the reaction merges into it and
/// goes with it; the demo keeps no event for a reaction playing and queues it.
pub fn damaged(u: &mut Player, game: &Game, amount: f32, way: Vec3, null_attacker: bool) {
    // (the controlled character's brain is off: see above)
    if !enemy(u) || u.dead || u.enemy.frozen || u.controlled || amount <= 0.0 {
        return;
    }
    let now = u.sim_time;
    u.enemy.record.retain(|&(t, _)| now - t <= DAMAGE_WINDOW);
    u.enemy.record.push((now, amount));
    let log = std::env::var("BF_ENEMY_LOG").is_ok();
    let personality = u.enemy.personality;
    // (CBT_DAMAGED's case sends the brain EVT_DAMAGED for a hit that didn't kill, and the handler relays that message to the
    // event-triggers listening to the character as it does every one, before the case below posts the events that follow it:
    // #450, play_event_filter.rs. A lethal hit, a frozen brain and a controlled character return above)
    alarm::relay(u, EVT_DAMAGED);
    // (a level character's brain knows an enemy when it has a contact, play_brain.rs; the test
    // map's NPCs when they have a hostile in sight: it aims at one this frame, or, set to fight, its
    // sensor holds a contact. The second matters when a goal holds the character's aim and fire off,
    // as the Supermutant's pound does (`fallback::Out::Special`: `ai_fire` is given no target, so
    // `ai_target` is None): the game's brain knows its enemies from its contacts, not from whether it
    // is shooting this frame, so a hit meanwhile, its own pound's, is EVT_DAMAGE_LIGHT whose entry
    // never acts in a fight, not EVT_DAMAGED_NO_ENEMIES's stun or knock-down. A dummy (not set to
    // fight) keeps no enemy, #374. A turret contact with its ray clear counts as a character does, for the NPC as for
    // the brain, #619: `knows_an_enemy`)
    let knows = knows_an_enemy(u);
    let sum: f32 = u.enemy.record.iter().map(|r| r.1).sum();
    let Some(event) = posted_event(knows, null_attacker, sum, u.max_health) else {
        if log {
            println!("t={now:.2} {}: {amount:.1} damage, no enemy known and no attacker on the record: nothing posted (0x3dce0)", unit_name(u));
        }
        return;
    };
    // (the posted event comes back to the brain's own handler, which relays it to the event-triggers listening to the
    // character: #450, play_event_filter.rs)
    alarm::relay(u, event);
    let (event, entry) = if knows {
        if event == EVT_DAMAGE_HEAVY {
            u.enemy.record.clear();
        }
        if log {
            println!("t={now:.2} {}: {amount:.1} damage, record {sum:.1} of max {}: {}", unit_name(u), u.max_health,
                     if event == EVT_DAMAGE_HEAVY { "heavy" } else { "light" });
        }
        // (a brain holding cover: its goal's hook keeps EVT_DAMAGE_LIGHT, FUN_000313e0; #384)
        if u.brain.as_ref().is_some_and(|b| cover::takes(&b.cover, event)) {
            return;
        }
        (event, game.personality_entry(personality, event).filter(|e| e.priority >= FIGHT_PRIORITY))
    } else {
        let user2 = game.personality_entry(personality, EVT_DAMAGED_NO_ENEMIES).filter(|e| e.spawns.contains(&EVT_USER2))
            .and_then(|_| game.personality_entry(personality, EVT_USER2));
        if log {
            println!("t={now:.2} {}: {amount:.1} damage, no enemy known: EVT_DAMAGED_NO_ENEMIES -> EVT_USER2 {}", unit_name(u),
                     if user2.is_some() { "" } else { "(none)" });
        }
        // (the entry's spawn-event reaches the handler too, at its take in the game: here with the hit, the reaction's stand-in)
        if user2.is_some() {
            alarm::relay(u, EVT_USER2);
        }
        (EVT_USER2, user2)
    };
    // (#668) one in a hummer's seat, or lying limp thrown out of one, starts no stun or knock-down: its seat holds it and its body is
    // drawn sat there (a clip that throws the body would be pinned by the pelvis to the seat, through the hull), or its ragdoll has its
    // body (play_vehicle_seated.rs). The record and the events' relays above stand, as on foot. **The demo's own**: the game has no
    // riding, and a squad mate's dodge in a seat is never played either (play_squad_hit.rs, `held_in_place`)
    if super::vehicle_riders::aboard(u) || super::vehicle_seated::lying(u) {
        if log && entry.is_some() {
            println!("  (no reaction: {})", if super::vehicle_seated::lying(u) { "lying limp, thrown out of a hummer" } else { "in a hummer's seat" });
        }
        return;
    }
    let Some(entry) = entry else { return };
    let back = Vec2::new(way.x, way.z);
    let face = (back.length() > 1e-3).then(|| back.x.atan2(back.y));
    if reacting(u) {
        // (one of the same id already queued, the one due among them, takes it in: FUN_000161b0)
        let merged = u.enemy.queue(entry.priority, event, face);
        if log {
            println!("  (reacting: event {event} {})", if merged { "merged into the one queued (FUN_000161b0)" } else { "waits" });
        }
        return;
    }
    u.enemy.pending = Some((REACTION_DELAY, event, face));
}

/// Whether `u` knows an enemy as the damage handler reads it (brain+0x3c4 bit 7 clear; `damaged`'s `knows`): a level
/// character's brain by its contacts (`brain::knows_enemy`: a character, or a turret whose ray bit is set, FUN_000447b0,
/// #540); a test map NPC, which has no brain to carry the bit, when it aims at a hostile this frame (`ai_target`) or, set to
/// fight, when its sensor holds a contact (`Sensor::known`, #374) or a turret contact with its ray clear
/// (`TurretSense::enemy_known`, #619: the NPC that fights a turret is hit by its bolts with no character in contact, and its
/// bolt is then EVT_DAMAGE_LIGHT or _HEAVY, not EVT_DAMAGED_NO_ENEMIES's stun or knock-down). A dummy keeps no enemy.
pub fn knows_an_enemy(u: &Player) -> bool {
    u.ai_target.is_some()
        || brain::knows_enemy(u)
        || (u.npc.is_some_and(|n| n.fight) && (u.sensor.known() > 0 || u.sensor.turrets.enemy_known()))
}

/// What the brain's damage handler posts for a hit that didn't kill (the EVT_DAMAGED case of 0x3dce0, the two
/// rows of ai.md): with no enemy known (`knows` false) EVT_DAMAGED_NO_ENEMIES, unless the hit's record has no
/// attacker at all (`null_attacker`: +0x14 = 0, a damage trigger's, #488, or a turret's ray's, #549), when the handler leaves at once
/// with nothing posted (a null attacker or one of the brain's own squad is out: ai.md's 0x3dce0 (#471) row); with one
/// known EVT_DAMAGE_HEAVY when the damage record's total `sum` (this hit in it) is strictly over HEAVY_SHARE of
/// the max hit points, else EVT_DAMAGE_LIGHT, null attacker or not (the trainer's `hit`, which has none, posts
/// 15 / 14 only, and only with an enemy known). None: nothing posted. The demo's own-squad case isn't modelled.
fn posted_event(knows: bool, null_attacker: bool, sum: f32, max_health: f32) -> Option<i64> {
    if !knows {
        return (!null_attacker).then_some(EVT_DAMAGED_NO_ENEMIES);
    }
    Some(if sum > HEAVY_SHARE * max_health { EVT_DAMAGE_HEAVY } else { EVT_DAMAGE_LIGHT })
}

/// The brain takes damage event `event` (its personality's entry) and draws its goal
/// (FUN_0003b580): the draw (FUN_00054c40), and a goal whose start refuses it struck out and
/// drawn again (FUN_00054bc0), at most once per goal of the entry. GOAL_KNOCKDOWN's start
/// (0x40870) and GOAL_STUN's (0x3f460) refuse while their cooldown runs, or when the type has no
/// MOTION of their motion type (MT_KNOCKDOWN, MT_DIZZY: type+0x1a8 bits 6 and 7, from its MOTION
/// table, FUN_00130c50; `ms_shadoon` has a DIZZY and no KNOCKDOWN). The reaction drawn, if any.
fn take_event(u: &mut Player, game: &Game, event: i64, log: bool) -> Option<i64> {
    let personality = u.enemy.personality;
    let entry = game.personality_entry(personality, event)?;
    // (its quick goal QG_RESET_CAUTIOUS_IDLE_TIMER as the event is taken: `default`'s EVT_DAMAGE_HEAVY carries it, #389)
    if entry.has_quick(QG_CAUTIOUS) {
        u.sensor.cautious_start();
    }
    let t = game.character_type(u.kind);
    let mut out: Vec<i64> = vec![];
    let goal = loop {
        let draw = u.random(1_000_000) as f32 / 1_000_000.0;
        let Some(g) = entry.draw(draw, &out) else { break None };
        let refused = match g {
            GOAL_KNOCKDOWN => u.enemy.cooldowns[0] > 0.0 || !has_motion(game, t, MT_KNOCKDOWN),
            GOAL_STUN => u.enemy.cooldowns[1] > 0.0 || !has_motion(game, t, MT_DIZZY),
            _ => false,
        };
        if !refused {
            break Some(g);
        }
        out.push(g);
        if out.len() >= entry.goals.len() {
            break None;
        }
    };
    if log {
        println!("t={:.2} {}: personality h_{personality:08x} event {event}: goals {:?}, refused {out:?}, drew {goal:?} (cooldowns {:?})",
                 u.sim_time, unit_name(u), entry.goals, u.enemy.cooldowns);
    }
    goal.filter(|&g| matches!(g, GOAL_STUN | GOAL_KNOCKDOWN))
}

/// Whether type `t` has a MOTION of motion type `mt` in its motion set's MOTION table (what the
/// reaction goals' starts test, by the type flags FUN_00130c50 sets from it; the cover goals' crouch
/// and dodges too, play_cover.rs).
pub fn has_motion(game: &Game, t: Option<&CharacterType>, mt: i64) -> bool {
    t.and_then(|t| game.motion_sets.get(&t.motion_set)).is_some_and(|ms| ms.motions.iter().any(|m| m.motion_type == mt))
}

/// Start reaction `goal` (GOAL_STUN or GOAL_KNOCKDOWN): its motion type's clip, one of its two at
/// random (`start_once`), the body first turned to face the shooter (`face`), so the clip throws
/// it away from the hit.
fn react(u: &mut Player, l: &Loaded, goal: i64, face: Option<f32>, log: bool) {
    if let Some(f) = face {
        u.yaw = f;
    }
    start_once(u, l, if goal == GOAL_STUN { MT_DIZZY } else { MT_KNOCKDOWN }, log);
}

/// One frame of `u`'s own motions, before `step_player` picks its clip: a drawn reaction comes
/// due, a playing motion runs on and ends, the drive steers. While a motion plays the character's
/// own inputs are dropped (it doesn't fire, aim or turn by them). What to play, if anything.
pub fn step(u: &mut Player, l: &Loaded, game: &Game, dt: f32) -> Option<Scripted> {
    u.enemy.steered = false;
    if !driven(u) {
        return None;
    }
    let log = std::env::var("BF_ENEMY_LOG").is_ok();
    let t = game.character_type(u.kind);
    // the cooldowns run down (the brain's timers, in game time)
    for c in u.enemy.cooldowns.iter_mut() {
        *c = (*c - dt).max(0.0);
    }
    // a damage event comes due: the brain takes it now, drawing its reaction with the cooldowns
    // as they are now (the goals' starts test them)
    // (not while an ai-trigger's scripted goal holds the character, #428: the goal machine takes no event
    // while the running goal has +0x88 bit 13, FUN_0003abe0 at 0x3b3bc-0x3b3e1; the event waits, and is
    // taken once the scripted goals are gone, play_ai_triggers.rs)
    let scripted = u.goals.script.holds();
    if let Some((left, event, face)) = u.enemy.pending.take() {
        let left = left - dt;
        if left > 0.0 {
            u.enemy.pending = Some((left, event, face));
        } else if scripted {
            let priority = game.personality_entry(u.enemy.personality, event).map_or(0.0, |e| e.priority);
            if log {
                println!("t={:.2} {}: event {event} waits: a scripted goal holds it", u.sim_time, unit_name(u));
            }
            u.enemy.queue(priority, event, face);
        } else if let Some(priority) = game.personality_entry(u.enemy.personality, event).map(|e| e.priority)
            .filter(|&p| goals::held(u).is_some_and(|a| a >= p))
        {
            // (GOAL_ALERT's 26 holds the brain, #389, and so does GOAL_HIDE's 27 while it runs, #453: the damage events, 21 and -20.2
            // with the one-shot decay 86.86, aren't the queue's front at the step's end and go, FUN_0001b4b0's second pass; one
            // without it waits)
            let one_shot = one_shot(game, u.enemy.personality, event);
            if log {
                println!("t={:.2} {}: event {event} ({priority}) {}: {} outranks it", u.sim_time, unit_name(u), if one_shot { "dropped" } else { "waits" }, goals::held_name(u));
            }
            if !one_shot {
                u.enemy.queue(priority, event, face);
            }
        } else if let Some(goal) = take_event(u, game, event, log) {
            react(u, l, goal, face, log);
        }
    }
    // the reaction done, the events that waited, highest priority first, until one draws a reaction (the rest wait
    // on). While GOAL_ALERT holds the brain (its event queued or its goal running, #389) they go as one coming due
    // does above: a one-shot at or under its priority goes (`settle`), one without the decay waits through ALERT,
    // one over it is taken, the involuntary EVT_USER2 that ALERT's take waits for (`pending_over`; #389's review: the
    // queue waited for ALERT's take, the take for the queue)
    if !reacting(u) && !u.enemy.queued.is_empty() && !scripted {
        let held = goals::held(u);
        if let Some(a) = held {
            let personality = u.enemy.personality;
            let by = goals::held_name(u);
            let gone = settle(&mut u.enemy.queued, a, |event| one_shot(game, personality, event));
            if log {
                for (p, event) in gone {
                    println!("t={:.2} {}: event {event} ({p}) dropped: {by} outranks it", u.sim_time, unit_name(u));
                }
            }
        }
        while let Some((_, event, face)) = next_due(&mut u.enemy.queued, held) {
            if let Some(goal) = take_event(u, game, event, log) {
                react(u, l, goal, face, log);
                break;
            }
        }
    }
    // a skill's whole-body motion holds the character where it stands for as long as it plays
    // (`skills::holds_still`, the MOTION's h_f6a410e6): whatever a goal or a hook drives meanwhile, the
    // approach's walk among them, is dropped each frame, not only in the toggle's (`hold`, #374)
    if skills::holds_still(u) {
        hold(u);
    }
    // the drive: a motion it holds (looping), or plays once
    if u.enemy.motion.is_none() || u.enemy.motion.is_some_and(|m| !reaction(m.mt)) {
        if let Some(d) = u.enemy.drive {
            steer(u, l, t, d, dt, log);
        }
    }
    let m = u.enemy.motion.as_mut()?;
    m.time += dt * m.rate;
    let m = *m;
    if m.once && m.time >= m.hold {
        if log {
            println!("t={:.2} {}: {} ends after {:.2} s", u.sim_time, unit_name(u), mt_name(m.mt), m.time);
        }
        let done = m.mt;
        u.enemy.motion = None;
        // (a drive's motion that plays once is done with it)
        if u.enemy.drive.is_some_and(|d| d.mt == done) {
            u.enemy.drive = None;
        }
        // standing where the clip left it, facing its way (the hook's NPC keeps it)
        if let Some(n) = u.npc.as_mut() {
            n.face = u.yaw;
        }
        u.face_yaw = Some(u.yaw);
        return None;
    }
    // its own inputs dropped meanwhile (a reaction: no fire, no aim; a drive: the hook's), but a
    // walk that fires (`Drive::fire`, ATTACK_FALLBACK's) keeps the aim and the fire the brain set
    let firing = u.enemy.drive.is_some_and(|d| d.fire) && !reaction(m.mt);
    u.move_input = Vec2::ZERO;
    if !firing {
        u.fire = false;
        u.aim = false;
        u.aim_hold = 0.0;
        u.face_yaw = Some(u.yaw);
    }
    u.dodge_pressed = false;
    u.jump_pressed = false;
    u.crouch_wanted = false;
    Some(Scripted { clip: m.clip, once: m.once, rate: m.rate, by_root: m.by_root, ease: None })
}

/// Whether a motion type is a hit reaction.
fn reaction(mt: i64) -> bool {
    matches!(mt, MT_DIZZY | MT_KNOCKDOWN)
}

/// Start motion type `mt` played once (a reaction, or the hook's dodge or dive): one of its slots
/// at random, uniform (FUN_00150670 at 0x15079d: the LCG modulo the MOTION's count of scripts,
/// kept at char+0x224), at rate 1, the state lasting the clip's length (nothing holds it longer:
/// the clip's end event 0xfaea99c9 clears it and the next-motion, idle_stop, starts; answers.md
/// Q2). A reaction sets the cooldowns (`KNOCKDOWN_COOLDOWNS`, `STUN_COOLDOWNS`). The game turns the
/// clip by char+0x434 + pi (0x150845); that char+0x434 is the hit's way is the analyst's guess, so
/// a reaction faces the shooter first (`react`). The MOTION's blend-in (`transition`,
/// 0.2 s hf, 0.25 s lf) is the demo's 0.2 s crossfade (FADE). The clip is the stance's of the gun in
/// hand (`stance_of`: FUN_00150670 reads char+0x5b0, 0x15075b; #888), so a feral holding a cannon
/// falls in its `Sc_w2_` knock-down.
fn start_once(u: &mut Player, l: &Loaded, mt: i64, log: bool) {
    let slots = l.motions.slots(mt).max(1);
    let v = u.random(slots);
    let ready = u.enemy.drive.is_none_or(|d| d.ready);
    let stance = stance_of(l, u.weapon);
    let Some((clip, _)) = l.motions.clip(mt, stance, v, ready).or(l.motions.clip(mt, stance, 0, ready)) else {
        if log {
            println!("t={:.2} {}: no clip for {}", u.sim_time, unit_name(u), mt_name(mt));
        }
        return;
    };
    let len = l.model.anims[clip].duration;
    if log {
        println!("t={:.2} {}: {} plays clip {} slot {} ({:.2} s)", u.sim_time, unit_name(u), mt_name(mt), clip, v + 1, len);
    }
    match mt {
        MT_KNOCKDOWN => {
            u.enemy.cooldowns = KNOCKDOWN_COOLDOWNS;
            u.goals.vary.dodge_cool = KNOCKDOWN_DODGE;
        }
        MT_DIZZY => {
            u.enemy.cooldowns = STUN_COOLDOWNS;
            u.goals.vary.dodge_cool = STUN_DODGE;
        }
        _ => {}
    }
    u.enemy.motion = Some(Playing { mt, clip, once: true, time: 0.0, hold: len, by_root: BY_ROOT.contains(&mt), rate: 1.0 });
    u.enemy.restart = true;
    u.enemy.velocity = Vec3::ZERO;
    if reaction(mt) {
        u.enemy.drive = None;
        // (the gun lowered, a throw or reload cut short by the reaction's clip)
        u.reloading = None;
        u.cancel_switch();
        u.cancel_throw();
    }
}

/// The drive's frame: its motion's clip (looping, or once), the body turned (the game's step:
/// `avoid::body_turn`, #444) to where the clip carries it along the way to the goal, and the
/// velocity eased toward the motion type's speed that way (FUN_0012c6c0). At the goal it lets go:
/// the motion turns IDLE at once and the body slides to a stop (B1: ~0.8 s). The clip, and the
/// heading it carries the body in, are the stance's of the gun in hand (`stance_of`: FUN_00150670
/// reads char+0x5b0, 0x15075b; #888).
fn steer(u: &mut Player, l: &Loaded, t: Option<&CharacterType>, d: Drive, dt: f32, log: bool) {
    let Some(t) = t else { return };
    let Some((clip, mc)) = l.motions.clip(d.mt, stance_of(l, u.weapon), 0, d.ready) else {
        if log {
            println!("t={:.2} {}: no clip for {}: drive dropped", u.sim_time, unit_name(u), mt_name(d.mt));
        }
        u.enemy.drive = None;
        return;
    };
    if !mc.looping && !WALKING.contains(&d.mt) && !RUNNING.contains(&d.mt) && d.mt != MT_DASH && d.mt != MT_CROUCH_WALK {
        // (a one-shot: a reaction, dodge or dive, in place)
        if u.enemy.motion.is_none_or(|m| m.mt != d.mt) {
            start_once(u, l, d.mt, log);
        }
        return;
    }
    let here = Vec2::new(u.position.x, u.position.z);
    let way = d.goal.map(|g| g - here);
    let speed = speed(t, d.mt) * if d.back { super::speed::AI_BACK_FACTOR } else { 1.0 };
    let slide = u.enemy.velocity.length() / SLOW_DOWN;
    if way.is_some_and(|w| w.length() <= ARRIVE + slide) {
        if log {
            println!("t={:.2} {}: drive {} reached {:?} at ({:.2}, {:.2})", u.sim_time, unit_name(u), mt_name(d.mt), d.goal, u.position.x, u.position.z);
        }
        u.enemy.drive = None;
        u.enemy.motion = None;
        if let Some(n) = u.npc.as_mut() {
            n.face = u.yaw;
        }
        return;
    }
    // the body faces the way minus the clip's own heading (a strafe left faces 90 degrees right of
    // its way), turning as the game's body does (#444): FUN_001195c0 asks it toward the move's yaw (or its
    // reverse backing off: the clips' heading 180 here) at 400 degrees a second, x 1.8 over 90 degrees off it
    // or dashing, and FUN_0011caa0's step scales that by the angle still to go (play_avoid.rs `body_turn`).
    // The type's own turn-rate (type+0x2d0) is the view's (`avoid::view_rate`) and the standing body's
    // (FUN_00119fa0, not modelled for an enemy that stops), not this one
    let ready = d.ready;
    let heading = mc.heading[if ready { 0 } else { 1 }];
    if let Some(w) = way.filter(|w| w.length() > 1e-3) {
        let way_yaw = (-w.x).atan2(-w.y);
        let want = wrap_angle(way_yaw - heading.unwrap_or(0.0));
        u.yaw = avoid::body_turn(u.yaw, want, d.mt == MT_DASH, avoid::turn_factor(t), dt);
        u.enemy.steered = true;
    }
    // the velocity: along the way (the stick's direction, not the clip's), eased
    let dir = way.map_or(Vec2::ZERO, |w| w.normalize_or_zero());
    let target = Vec3::new(dir.x, 0.0, dir.y) * speed;
    let k = if target.length_squared() < u.enemy.velocity.length_squared() { SLOW_DOWN } else { SPEED_UP };
    u.enemy.velocity += (target - u.enemy.velocity) * (k * dt).min(1.0);
    // a walking clip at the speed over its own (FUN_0012c6c0: the clip record's +0x28)
    let own = l.model.anims[clip].move_speed.unwrap_or(0.0);
    let rate = if WALKING.contains(&d.mt) && own >= NO_CLIP_SPEED { (speed / own).min(MAX_WALK_RATE) } else { 1.0 };
    // in scripted play (the world's cutscene bit, from a script's 122 to its 123: play_script.rs)
    // every character moves by its clip's root instead, and FUN_0012c6c0, which sets the clip's
    // rate, isn't run (FUN_0012cb40): the first patrol walks so through tutorial_show_patrol (#227)
    let rooted = super::script::in_cutscene();
    match u.enemy.motion.as_mut() {
        Some(m) if m.mt == d.mt && m.clip == clip => {
            if !rooted {
                m.rate = rate;
            }
            m.by_root = rooted;
        }
        _ => {
            if log {
                println!("t={:.2} {}: drive {} clip {} ({:.2} s, own speed {own:.2}) at {speed:.2} m/s, rate {rate:.2}, heading {:?}{}", u.sim_time,
                         unit_name(u), mt_name(d.mt), clip, l.model.anims[clip].duration, heading.map(|h| h.to_degrees().round()),
                         if rooted { " (scripted play: by the clip's root, rate 1)" } else { "" });
            }
            u.enemy.motion = Some(Playing { mt: d.mt, clip, once: false, time: 0.0, hold: f32::INFINITY, by_root: rooted, rate: if rooted { 1.0 } else { rate } });
        }
    }
    if log && (u.sim_time * 2.0).floor() != ((u.sim_time - dt) * 2.0).floor() {
        let v = Vec2::new(u.enemy.velocity.x, u.enemy.velocity.z);
        println!("t={:.2} {}: drive {} at ({:.2}, {:.2}) speed {:.2} yaw {:.0}", u.sim_time, unit_name(u), mt_name(d.mt), u.position.x, u.position.z,
                 v.length(), u.yaw.to_degrees());
    }
}

/// The step `step_player` moves a driven or sliding enemy by (world), from its eased velocity;
/// slowing to a stop once the drive is over. None while nothing moves it this way.
pub fn glide(u: &mut Player, scripted: Option<&Scripted>, dt: f32) -> Option<Vec3> {
    if !driven(u) || scripted.is_some_and(|s| s.by_root) {
        return None;
    }
    // (no drive: the slide to a stop, at SLOW_DOWN)
    if u.enemy.drive.is_none() {
        let v = u.enemy.velocity;
        if v.length_squared() < 1e-4 {
            u.enemy.velocity = Vec3::ZERO;
            return None;
        }
        u.enemy.velocity -= v * (SLOW_DOWN * dt).min(1.0);
    }
    Some(u.enemy.velocity * dt)
}

/// The stamina shield (0x223690): a type whose shield-type is 2 (EST_STAMINA_SHIELD: the
/// deathmatch and squad deathmatch Shrike Soldier, Shrike Heavy and Hunter Lord) takes a hit of
/// `amount` from the stamina first, min(stamina, amount) off both, and what's left goes on to the
/// hit points in the same hit (B2: the Soldier's 31.40 took its stamina 25 to 0 and its HP 50 to
/// 43.60; the Heavy's 31.24 its stamina 40 to 8.76, its HP stayed 55). What's left. The game
/// takes it before the damage type's factor (FUN_002232d0); here it's taken from the amount after
/// it, the same for the deathmatch types (every factor 1) and for the squad deathmatch ones but
/// on gas (0.75). A hit it takes some of plays the shield's hit-effect round the body
/// (`shield_look`).
pub fn absorb(u: &mut Player, game: &Game, amount: f32) -> f32 {
    if !u.enemy.stamina_shield || amount <= 0.0 {
        return amount;
    }
    let took = u.stamina.min(amount).max(0.0);
    if took <= 0.0 {
        return amount;
    }
    u.stamina -= took;
    if std::env::var("BF_ENEMY_LOG").is_ok() || std::env::var("BF_COMBAT_LOG").is_ok() {
        println!("  stamina shield: {} took {took:.2} of {amount:.2} -> stamina {:.2}", unit_name(u), u.stamina);
    }
    shield_look(u, game);
    amount - took
}

/// The damage that kills `u` in one hit (the test map's instant kill): its hit points, and the
/// stamina its stamina shield would take first (`absorb`), so K kills the deathmatch Shrikes too.
pub fn lethal(u: &Player) -> f32 {
    u.health + if u.enemy.stamina_shield { u.stamina.max(0.0) } else { 0.0 }
}

/// The shield's hit-effect (`<shield hit-effect>`, h_1218cdc1 on the deathmatch Shrikes: an effect
/// type whose ALE effect is `pshield`, pshield_face.app with small-flare.tga), played once round
/// the body (its middle, SHIELD_LOOK_HEIGHT m over the feet) through `Player::splashes`. B2: a hit
/// the shield took showed a blue-white shimmer round the victim for ~0.5-1 s (takes 38, 39). Where
/// the game places it (the body, a bone) isn't traced: the demo's.
fn shield_look(u: &mut Player, game: &Game) {
    let Some(effect) = game.character_type(u.kind).and_then(|t| t.shield.as_ref()).map(|s| s.hit_effect).filter(|&e| e != 0) else { return };
    let at = u.position + Vec3::Y * (GROUND + SHIELD_LOOK_HEIGHT);
    let effects = game.effect_types.get(&effect).map(|v| v.as_slice()).unwrap_or(&[]);
    if std::env::var("BF_ENEMY_LOG").is_ok() {
        println!("  shield hit-effect h_{effect:08x}: ALE effects {:x?} at {at:.2}", effects);
    }
    for &fx in effects {
        u.splashes.push((Transform::from_translation(at), fx, 0.0));
    }
}

/// How high over the feet the shield's look plays (m): about the middle of a 1.9-2.0 m Shrike (the
/// demo's).
const SHIELD_LOOK_HEIGHT: f32 = 1.0;

/// The stamina's refill for an enemy whose type has the stamina update (h_e78efbb2: every
/// multiplayer type), FUN_0011a840 (0x11a95a-0x11a9b3): its stamina-recovery a second up to its
/// max, x0.25 dashing (MT_DASH), x2 crouched (MT_CROUCH), with no pause after a hit or after
/// emptying (the shield has no timer; answers.md Q5). The squad's is play_skills.rs's. The takes'
/// steps of exactly recovery / 10 (Soldier +0.5, Heavy +0.4, 0.14-0.29 s apart: B2) are frames
/// whose dt the game capped at 0.1 s (FUN_00069270) while gdb paused the console between them.
/// (The x4 while the byte char+0x5c is set isn't known: left out.)
fn refill(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let dt = frame_dt(&time);
    // (the controlled character too: on the test map it may be such a type, #302; but not one
    // whose skill's stamina update runs, play_skills.rs `step`, which refills it already: a squad
    // slot's Confed Marine and his Orbital Beam, #200)
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| enemy(u) && !u.dead && u.enemy.recovery > 0.0 && !skills::refills(u)) {
        let k = match u.enemy.motion.map(|m| m.mt) {
            Some(MT_DASH) => DASH_REFILL,
            Some(MT_CROUCH) => CROUCH_REFILL,
            _ => 1.0,
        };
        u.stamina = (u.stamina + u.enemy.recovery * k * dt).min(u.max_stamina);
    }
}

/// FUN_0011a840's refill factors: x0.25 in MT_DASH, x2 in MT_CROUCH.
const DASH_REFILL: f32 = 0.25;
const CROUCH_REFILL: f32 = 2.0;

/// Set up an enemy's own state at spawn (`spawn_unit`): its type's personality (unless a
/// placement gave it one), its stamina refill and shield.
pub fn spawned(u: &mut Player, t: Option<&CharacterType>) {
    let Some(t) = t.filter(|_| enemy(u)) else { return };
    if u.enemy.personality == 0 {
        u.enemy.personality = t.ai.personalities[0];
    }
    u.enemy.recovery = t.skill.as_ref().filter(|s| s.stamina_update).map_or(0.0, |s| s.recovery);
    u.enemy.stamina_shield = t.shield.as_ref().is_some_and(|s| s.kind == STAMINA_SHIELD);
    u.enemy.motion = None;
    u.enemy.pending = None;
    u.enemy.record.clear();
    u.enemy.queued.clear();
    u.enemy.cooldowns = [0.0; 2];
    u.enemy.velocity = Vec3::ZERO;
}

/// EST_STAMINA_SHIELD (the shield-type enum, 0x3bf99c).
const STAMINA_SHIELD: i64 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    /// #488's review: a damage plate's or sphere's record has no attacker (FUN_001f8510's +0x14 = 0), and the
    /// brain's damage handler (0x3dce0, ai.md's #471 row) leaves at once on one when it knows no enemy, however hard
    /// it hit; an attacker that is an object (a grenade thrown by no one, a turret's bolt) posts
    /// EVT_DAMAGED_NO_ENEMIES as before (the stun or knock-down of #129); a brain that knows an enemy gets
    /// EVT_DAMAGE_LIGHT or _HEAVY whoever the attacker is, HEAVY strictly over half the max hit points in the record.
    #[test]
    fn a_hit_with_no_attacker_posts_nothing_to_a_brain_that_knows_no_enemy() {
        assert_eq!(posted_event(false, true, 0.8, 73.0), None);
        assert_eq!(posted_event(false, true, 500.0, 73.0), None, "however hard it hit");
        assert_eq!(posted_event(false, false, 0.8, 73.0), Some(EVT_DAMAGED_NO_ENEMIES));
        assert_eq!(posted_event(true, true, 0.8, 73.0), Some(EVT_DAMAGE_LIGHT));
        assert_eq!(posted_event(true, false, 0.8, 73.0), Some(EVT_DAMAGE_LIGHT));
        assert_eq!(posted_event(true, true, 36.5, 73.0), Some(EVT_DAMAGE_LIGHT), "the half itself is light");
        assert_eq!(posted_event(true, true, 36.6, 73.0), Some(EVT_DAMAGE_HEAVY));
        assert_eq!(posted_event(true, false, 36.6, 73.0), Some(EVT_DAMAGE_HEAVY));
    }

    /// #389's review: an unaware alerter (h_e399930f) hit by two pellets of one shot, each an EVT_USER2 (100), with its
    /// EVT_FIRST_ENEMY_KNOWN (26) queued. The second merges into the one due (FUN_000161b0): one reaction. A USER2
    /// waiting all the same (the state that deadlocked: the queue waited for ALERT's take, the take for the queue) is
    /// taken once the reaction is done though ALERT's event waits, and then nothing over 26 holds ALERT's take
    /// (`pending_over`); a one-shot under 26 that waited (EVT_DAMAGE_HEAVY, 21) goes (FUN_0001b4b0); one without the
    /// decay waits through ALERT and is taken after it.
    #[test]
    fn two_pellets_one_reaction_then_alert() {
        const ALERT: f32 = 26.0;
        // `default`'s entries: USER2 100 (decay 0), DAMAGE_HEAVY 21 (one-shot); `kept` a made-up event under 26
        // whose entry has no one-shot decay
        let kept = 0x7fff;
        let priority_of = |event: i64| match event {
            EVT_USER2 => Some(100.0),
            EVT_DAMAGE_HEAVY => Some(21.0),
            e if e == kept => Some(20.0),
            _ => None,
        };
        let one_shot = |event: i64| event == EVT_DAMAGE_HEAVY;
        // the first pellet's event is due; the second's, in the same frame, merges into it
        let mut st = State { pending: Some((REACTION_DELAY, EVT_USER2, Some(0.0))), ..State::default() };
        assert!(st.queue(100.0, EVT_USER2, Some(0.5)), "merged into the one due");
        assert!(st.queued.is_empty(), "no copy queued");
        assert_eq!(st.pending.map(|p| p.2), Some(Some(0.5)), "refreshed by the newer hit's way");
        assert!(due_over(&st, ALERT, priority_of), "ALERT's take waits for it");
        // a pending USER2 and a queued one (and a HEAVY that came during the reaction), ALERT's event queued
        st.queued = vec![(100.0, EVT_USER2, None)];
        assert!(st.queue(100.0, EVT_USER2, None), "a third merges as well");
        assert_eq!(st.queued.len(), 1);
        st.pending = None;
        assert!(!st.queue(21.0, EVT_DAMAGE_HEAVY, None), "another id is queued");
        assert!(due_over(&st, ALERT, priority_of), "the queued USER2 holds ALERT's take");
        // the reaction done: the HEAVY goes, the USER2 is taken though ALERT holds the brain
        assert_eq!(settle(&mut st.queued, ALERT, one_shot), vec![(21.0, EVT_DAMAGE_HEAVY)]);
        assert_eq!(next_due(&mut st.queued, Some(ALERT)).map(|q| q.1), Some(EVT_USER2));
        assert!(st.queued.is_empty() && !due_over(&st, ALERT, priority_of), "nothing over 26 left: ALERT is taken");
        // an event under 26 without the one-shot decay waits through ALERT, and is taken after it
        st.queued = vec![(20.0, kept, None)];
        assert!(settle(&mut st.queued, ALERT, one_shot).is_empty());
        assert!(next_due(&mut st.queued, Some(ALERT)).is_none(), "it waits under ALERT");
        assert_eq!(next_due(&mut st.queued, None).map(|q| q.1), Some(kept), "ALERT over: taken");
        // without ALERT the highest priority first, the later queued of two alike
        st.queued = vec![(21.0, EVT_DAMAGE_HEAVY, Some(1.0)), (100.0, EVT_USER2, None), (21.0, kept, Some(2.0))];
        assert_eq!(next_due(&mut st.queued, None).map(|q| q.1), Some(EVT_USER2));
        assert_eq!(next_due(&mut st.queued, None).map(|q| q.2), Some(Some(2.0)));
        assert_eq!(next_due(&mut st.queued, None).map(|q| q.2), Some(Some(1.0)));
        assert!(next_due(&mut st.queued, None).is_none());
    }

    /// #888: a MOTION's stance-2 clips are its own where it has any (the five two-stance sets'), its stance-1 clips
    /// where it has none (the other 17 sets'); `Motions::clip` reads the stance set asked for, `has` and `slots`
    /// stance 1's.
    #[test]
    fn stance_two_clips_or_stance_one() {
        let clips = |c: [[Option<usize>; 2]; 2]| MotionClips { clips: c, looping: true, heading: [None; 2] };
        let w1 = clips([[Some(1), Some(2)], [Some(3), None]]);
        let w2 = stance_two(clips([[Some(11), Some(12)], [None, None]]), &w1);
        assert_eq!(w2.clips, [[Some(11), Some(12)], [None, None]], "its own, the empty second slot kept");
        assert_eq!(stance_two(clips([[None; 2]; 2]), &w1).clips, w1.clips, "none in stance 2: stance 1's");
        let mut m = Motions::default();
        m.by_type[0].insert(MT_KNOCKDOWN, vec![w1]);
        m.by_type[1].insert(MT_KNOCKDOWN, vec![w2]);
        assert_eq!(m.clip(MT_KNOCKDOWN, 0, 0, false).map(|c| c.0), Some(1));
        assert_eq!(m.clip(MT_KNOCKDOWN, 1, 0, false).map(|c| c.0), Some(11));
        assert_eq!(m.clip(MT_KNOCKDOWN, 1, 0, true).map(|c| c.0), Some(12), "the ready-script's");
        assert_eq!(m.clip(MT_KNOCKDOWN, 2, 0, true).map(|c| c.0), Some(12), "a stance past two: the second set");
        assert!(m.clip(MT_KNOCKDOWN, 1, 1, false).is_none(), "stance 2's second slot is empty");
        assert_eq!(m.clip(MT_KNOCKDOWN, 0, 1, true).map(|c| c.0), Some(3), "no ready-script there: the script's");
        assert!(m.has(MT_KNOCKDOWN) && !m.has(MT_DIZZY));
        assert_eq!(m.slots(MT_KNOCKDOWN), 2, "stance 1's count");
    }

    /// #888's data claims (`Motions::has`, `motions`' fallback), read from the game's data with every motion set
    /// loaded (the test map's levels and type archives): the sets with `Sc_w2_` clips are ms_brutus,
    /// ms_feral_colonist, ms_flint, ms_hawk and ms_tex, of 22; on those every slot of every MOTION (each
    /// alternative's script and ready-script, `Motion::clip`) resolves at both stances or at neither, so stance 1's
    /// `has` answers for stance 2; on the other 17 a slot that resolves at stance 2 resolves to stance 1's clip (a
    /// script that names its clip in full, prefix-type 0, or ms_shadoon_head's stance-less `Sc_head_idle`), so with
    /// `stance_two`'s fallback each MOTION has the same clips in both; and every character type loaded on those 17 is
    /// of pickup mode 0 or 4, which FUN_0011aa20 always gives stance 1. When it was written: 838 MOTIONs, and 90 types
    /// on the 17 sets, 57 of mode 0 and 33 of mode 4. Ignored: it needs the game's data
    /// (BF_DATA_DIR, else ../Brute Force/data); run it with
    /// `cargo test --bin bf_play -- --ignored stance_two_resolves --nocapture`.
    #[test]
    #[ignore = "needs the game's data"]
    fn stance_two_resolves_as_stance_one_in_the_data() {
        use bf_viewer::bf::character_type::Motion;
        /// The test map's levels after the first (play_testmap.rs TEST_LEVELS).
        const LEVELS: [&str; 11] = ["mp_common", "mp1", "mp2", "mp3", "mp4", "mp6", "mp7", "mp8", "m02_a", "m09_a", "sdm_e34"];
        /// The test map's TYPE_ARCHIVES (play_testmap.rs): with the levels, every character type of the data.
        const ARCHIVES: [&str; 31] = [
            "e05", "e06", "e10", "e13", "e16", "e23", "e34", "e40", "m01_a", "m01_b", "m02_b", "m02_c", "m03_a", "m03_b",
            "m03_c", "m04_a", "m05_a", "m05_c", "m05_d", "m05_y", "m07_a", "m07_b", "m07_c", "m08_a", "m08_b", "m09_b",
            "m09_c", "m14_a", "m14_b", "m14_d", "tutorial",
        ];
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = bf_viewer::bf::character::Game::load(&dir).expect("the game's data");
        game.load_level(&dir, "sdm_e34").expect("sdm_e34");
        for level in LEVELS {
            game.load_level_data(&dir, level).unwrap_or_else(|e| panic!("{level}: {e}"));
        }
        for (archive, r) in game.load_type_assets(&dir, &ARCHIVES, "en", |_| true) {
            r.unwrap_or_else(|e| panic!("{archive}: {e}"));
        }
        let (mut two, mut motions, mut same) = (vec![], 0, vec![]);
        for ms in game.motion_sets.values() {
            assert!(game.anim_sets.contains_key(&ms.anim_set), "{}: its animation set isn't loaded", ms.file);
            let has = |c: u32| game.has_clip(ms.anim_set, c);
            // a MOTION's four slots in a stance (1 `w1_`, 2 `w2_`): each alternative's script and ready-script
            let names = |m: &Motion, stance: usize| [(0, false), (0, true), (1, false), (1, true)].map(|(v, r)| m.clip(v, r, stance, 0, &has));
            let w2_set = ms.motions.iter().any(|m| names(m, 2).iter().flatten().any(|n| n.starts_with("Sc_w2_")));
            for m in &ms.motions {
                let (w1, w2) = (names(m, 1), names(m, 2));
                if w2_set {
                    for (k, (a, b)) in w1.iter().zip(&w2).enumerate() {
                        assert_eq!(a.is_some(), b.is_some(), "{} MOTION h_{:08x} slot {k}: {a:?} at stance 1, {b:?} at stance 2", ms.file, m.name);
                    }
                } else if w2.iter().any(Option::is_some) {
                    assert_eq!(w1, w2, "{} MOTION h_{:08x}", ms.file, m.name);
                    same.push(format!("{} {:?}", ms.file, w2.iter().flatten().collect::<Vec<_>>()));
                }
                motions += 1;
            }
            if w2_set {
                two.push(ms.file.clone());
            }
        }
        two.sort();
        same.sort();
        let mut modes = std::collections::BTreeMap::new();
        for t in game.character_types.values() {
            let Some(ms) = game.motion_sets.get(&t.motion_set) else { continue };
            if !two.contains(&ms.file) {
                assert!(matches!(t.pickup_mode, 0 | 4), "type h_{:08x}: pickup mode {} on {}", t.key, t.pickup_mode, ms.file);
                *modes.entry(t.pickup_mode).or_insert(0) += 1;
            }
        }
        println!("{} motion sets, {motions} MOTIONs; with Sc_w2_ clips: {two:?}; resolving at stance 2 on the others: {same:?}; \
                  the loaded types on the others by pickup mode: {modes:?}", game.motion_sets.len());
        assert_eq!(two, ["ms_brutus", "ms_feral_colonist", "ms_flint", "ms_hawk", "ms_tex"]);
        assert_eq!(game.motion_sets.len(), 22);
    }
}
