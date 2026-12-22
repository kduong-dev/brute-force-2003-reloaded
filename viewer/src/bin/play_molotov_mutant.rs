//! The Molotov Mutant's skill (#211): CSKILL_MOLOTOV_MUTANT 20, the campaign's e01, e23, m03_a and
//! m03_b mutants who run at the squad with a lit bottle in the left hand and blow themselves up
//! within 5 m (the e23 type h_f0c5e50e: stamina cost 3, recovery 1.5, 55 HP). One of the effect
//! skills (play_effect_skills.rs: the spawner and the damage areas are #200's, whose three dispatch
//! points each have an arm for it); its own part is here: the class, its bottle, and what it does
//! to the character.
//!
//! **What the game does** (AI only: no character a player controls has the skill; the code is in
//! viewer/docs/skills/molotov-mutant.md and todo/npc-skills/answer.md §3.1, todo/132-mutants
//! leads §4):
//!  - **The class** (vtable 0x39cd68, constructor FUN_0013db80): the boss base's (FUN_0013b770, the
//!    Supermutant's and Shadoon's too) with the `<molotov-mutant>` block of game-options
//!    (`MolotovSkill`): its `<effect-data>` (the cloud h_1a256542, count 1, reach 1), the
//!    animation-duration 3 and the bottle (h_e8eb77f8) and hardpoint (h_f8474385) of its skill item
//!    holder (+0x68 0x13dbc0 makes it, +0x5c 0x13dc10 fills it at the character's creation: the
//!    bottle is always in the left hand, lit).
//!  - **The toggle** (0x13b830, CT_TOGGLE_SPECIAL; sent by GOAL_ATTACK_MOLOTOV, FUN_000370b0, once
//!    the squared distance between the mutant's and its target's root nodes is under 25: 5 m): off,
//!    no motion request pending, a current MOTION with a motion type 45 transition, the overlay
//!    test (as the Wrath's) and a stamina of at least the cost x animation-duration (3 x 3 = 9; equal
//!    passes); then FUN_0010e470 (on) and return 2: the MOTION h_fe5d7332 `molotov`
//!    (`Sc_w1_molotov`, 0.73 s, `transition="0.1"`, holds the character where it stands).
//!  - **The clip's events** (the boss base's handler 0x13b800): 19f8311b at 0.57 s (nothing here),
//!    **04592c53 at 0.70 s**, which calls the class's +0x138 (FUN_0013dce0: the holder's bottle is let
//!    go, FUN_00223160(500.0, DTYPE_FLAME) with no attacker: 500 FLAME to the mutant itself, through
//!    its damage handler) and then the spawner FUN_0013e410(0) at the boss base's target point
//!    (+0x134 0x13b7c0: the character's own root node), the cloud h_1a256542: ALE h_e49f4396, light
//!    h_ef1056ea, sound h_02bcfca8, **78 FLAME a second for 1 s within 7 m, linear falloff**, which
//!    hurts anyone in range, the mutant's side too; and ead033a3 at 0.73 s, the generic toggle
//!    event: off.
//!  - **Its death** (+0x70 FUN_0013dc90, from the ragdoll build FUN_00127290 and the vaporise
//!    FUN_001252b0): a bottle still held is let go and the spawner called, so a mutant shot dead on
//!    its run bursts where it falls (todo/132-mutants take11: the kill's score at 5.60 s, the
//!    fireball at 5.67). A mutant killed after the event holds none.
//!  - **The footage** (todo/132-mutants take02, 09, 10: the squad's HP round the burst): the cloud is
//!    centred on the mutant's own node, not on where the clip's root travel leaps its picture to
//!    (the 2.37 m forward the animation carries, which the picture shows but the node doesn't take:
//!    take02's mutant leaps to Tex's shoulder 4.2 m from the burst, which hurt Tex 18.3 of 78 x
//!    (1 - 4.2 / 7) x 0.6, one cloud and no more).
//!
//! **What the demo does** (the product owner's design for a player who controls a Molotov Mutant,
//! 2026-11-08, #211: demo-own, the game's version is the AI's):
//!  - **Press V**: he lights the bottle and holds it in his left hand (`Bottle`, the model and flame
//!    of the throwable Molotov's, h_0157c126 and h_f61f99b7, held at the hardpoint the game's holder
//!    is at by the bottle's foregrip), the game's toggle gates in front of it (an MT 45 transition from his motion, free to
//!    act, a stamina of 9 and the shared 10% of the maximum), the skill on: the HUD names it
//!    ("Self-Destruct", the demo's pick: the boss base's name slot returns 0, the string table's
//!    only skill name for the idea is CSKILL_SELF_DESTRUCT 11's, FUN_0013ef10), the stamina drains at
//!    the class's cost, 3 a second, about 33 s from full.
//!  - **Holding**: he can move, jump, dodge or cancel, and nothing else: no fire and no aim (the
//!    controlled character's `fire` and `aim` are cleared before his step, `hands_full`), and he
//!    isn't free to act (`lets_act`: no reload, weapon switch, grenade, medkit, pickup or crouch
//!    key). That is the demo's choice for the product owner's "bottle only", not the game's rule: the
//!    class's vtable +0x14 is 0x213690, free to act always; the Wrath's, 0x13b980, is free only while
//!    off, and the demo gives the bottle its rule. An AI one holds fire.
//!  - **Press V again**: the bottle is put away (the skill's toggle while it's on, the same command
//!    the stamina's 0 sends): the stamina spent is gone and he refills at the recovery.
//!  - **Control passing to another squad member while he holds the bottle** puts it away the same
//!    way (`skills::control_left`, from play_orders.rs `released`: the press of V, sent for him), so
//!    the AI that plays him never lunges or bursts on its own. The product owner's call, 2026-11-08,
//!    the demo's own choice (the game's AI use of the skill is GOAL_ATTACK_MOLOTOV's, #374, for the characters
//!    nobody controls: below).
//!  - **A hostile within 5 m** (`watch_foes`: the game's compare, on the root nodes of the two): the
//!    lunge, the game's own toggle (`Toggle::Pose`: the MT 45 motion alone, he's on already): he
//!    turns to the nearest, the `molotov` clip plays whole-body (`Toggling::pose`, held where he
//!    stands), and at its 04592c53 event (0.70 s) the bottle is let go and he takes 500 FLAME
//!    (`self_burst`: through his damage handler, `Hit::land`, no attacker) and the cloud starts at
//!    his root node (`Skill::fire`, `SkillKind::own_point`): the others in 7 m take 78 a second x
//!    (1 - d / 7) for a second, their own factors and step. **For the Mutant Horde's class the
//!    cloud is an instant kill** (demo-own, the product owner's request of 2026-12-17;
//!    `lethal_blast`): the first tick takes each other character in 7 m to 0 HP (its hit points
//!    and any stamina shield's share, `enemies::lethal`), whatever its FLAME factor; the campaign
//!    types' cloud stays the game's 78 a second. At the clip's 0.73 s he's off.
//!  - **The stamina runs out while holding** (the command the stamina update sends at 0): the bottle
//!    fizzles, put away, no burst. **Killed while holding** (`SkillKind::off` at the death): the bottle
//!    bursts where he falls, as FUN_0013dc90's.
//!
//! **What the demo does for a character the AI plays** (#374: a test map NPC, a level's character; the
//! game's own use, which the product owner's design above was cut from): the skill is stepped like
//! every character's (play_skills.rs `update_skills`), so the lit bottle is in the left hand from the
//! first frame (`SkillKind::made`: the skill item holder is filled as the character is made, 0x13dc10),
//! and the toggle is the game's (0x13b830): sent by GOAL_ATTACK_MOLOTOV (play_special_goals.rs, FUN_000370b0)
//! within 5 m, or by `BF_TEST_NPC_SKILL`, it switches the skill on and returns 2 (`Toggle::Motion`), the
//! `molotov` clip plays, and its events do the rest through the character's event handler (play_skills.rs
//! `deliver`, FUN_00117660): 04592c53 is the class's (`event`: the bottle let go, 500 FLAME to the mutant, the
//! cloud) and ead033a3 is the generic one that switches the skill off. Killed on its run, with the skill
//! still off, the bottle in the holder bursts where it falls (`died`: FUN_0013dc90 is the holder's, whatever
//! the skill's state). It is neither held back from acting nor made to hold fire by the bottle (the class's
//! +0x14 and +0x108 are the base's: GOAL_ATTACK_MOLOTOV never fires its gun, so there is nothing to hold).
//!
//! The bottle that falls loose at the event isn't built: the game's holder lets it go (holder +0x38)
//! and the grenade rules would set it off at its first contact (fuse 0, 13-26 FLAME within 7 m, h_13fe011e,
//! and the same cloud again: the analyst's reading, not traced), but the takes' damage is one cloud
//! and nothing more (take02: Tex 4.22 m off lost 18.29, 78 x 0.397 x 0.6 = 18.6; Brutus 4.72 m,
//! 16.21 against 15.3; take09 and take10 likewise), so the demo's bottle goes with the burst.
//!
//! **What a match credits** (#884, #885: the product owner's rules of 2026-12-20 and, for the
//! meeting, of 2026-12-23, Reloaded's own, as the game's Molotov Mutant is AI-only and never plays a
//! deathmatch). The death by his own Self-Destruct (the 500 FLAME of the burst, or his own cloud) is
//! tagged so in the killing record (`OwnBurst`), apart from every other death by one's own hand. Two
//! mutants hostile to each other have **met** where one bursts while the other is still in his lunge
//! (started, its burst at 0.70 s of the 0.73 s clip not yet come, or come in the same frame) within
//! 7 m of him, the cloud's reach (`MEET_REACH`; `meet`, at the burst): each one's Self-Destruct death
//! is credited to the other (`credit`, at the death: the record's attacker is that mutant, so the
//! kill, the score, the kill line and the stats follow from the game's rules), in a deathmatch and a
//! squad deathmatch alike. Where one meets more than one, his partner is the nearest in time, then in
//! place (the others' deaths go to theirs, so it is not always mutual). One that met nobody takes no
//! point off in a deathmatch (play_stats.rs `death_counts`), and counts on its Deaths as any. A
//! mutant who isn't in his lunge at the burst meets nothing: one only holding his bottle
//! (FUN_0013dc90's burst at his death), one whose lunge a hit reaction cut short, one shot dead in
//! it, one whose burst has come. (The tie-break among several, and taking a mutant shot dead in his
//! lunge as no longer in it, are how this code reads the product owner's rule: it says neither.)
//!
//! Test hooks: `BF_TEST_SQUAD_PRESET="0.3,mutant_horde"` (the Molotov Mutant is slot 1, the player's)
//! or `BF_TEST_SQUAD_SLOT="0.3,me,molotov mutant@e23"`, `BF_TEST_GIVE_SKILL=20` (the cost 3 and
//! recovery 1.5), `BF_TEST_SKILL=<s>[,<s>...]` for the V presses, `BF_TEST_NPC` for the hostiles,
//! `BF_SKILL_LOG=1` for the toggles, the lunge and its burst, the stamina's half seconds and the cloud
//! started, `BF_DAMAGE_LOG=1` / `BF_COMBAT_LOG=1` for what the cloud and the burst do to whom.

use super::*;
use super::skills::{Outside, SkillKind, Toggle};
use bf_viewer::bf::character::{CombatSkills, EffectData, MolotovSkill};
use bf_viewer::ale_fx::{AleAssets, AleEffect, Compiled};
use bevy::render::mesh::skinning::SkinnedMeshInverseBindposes;

/// The Molotov Mutant's skill-set (CSKILL_MOLOTOV_MUTANT, the name table 0x3bd814; the factory
/// FUN_0012e590 makes it with FUN_0013db80).
pub const CSKILL_MOLOTOV_MUTANT: i64 = 20;
/// The e23 Molotov Mutant's cost and recovery (objecttypes-e23.xml's h_f0c5e50e, `<combat-skill
/// skill-set="20" h_105c13aa="3" h_f2a2beb9="1.5">`; e01's h_fc30a700 and m03's h_10a12c64 the same),
/// which BF_TEST_GIVE_SKILL=20 gives by default (play_effect_skills.rs `give_defaults`) and the
/// demo's Molotov Mutant class keeps (character_class.rs `MOLOTOV`).
pub const MUTANT_COST: f32 = 3.0;
pub const MUTANT_RECOVERY: f32 = 1.5;
/// The HUD's name for it: "Self-Destruct", h_01fdf1ca in common/stringtable/string-table-en.xml. The
/// boss base's name slot (+0x4c, 0x2bf0a0) returns 0, so the game's skill shows none; the demo's
/// player design needs one, and this is the table's one skill name for the idea: CSKILL_SELF_DESTRUCT
/// 11's own (its vtable 0x39c870 has nothing but the name, 0x13ef10 returning 0x1fdf1ca; no character
/// has the class). The demo's pick.
const NAME: u32 = 0x01FD_F1CA;
/// How close a hostile's root node must come for the lunge, m: GOAL_ATTACK_MOLOTOV's run
/// (FUN_000370b0) sends the toggle once the squared distance between its character's and its
/// target's root nodes is under 25 (the compare at 0x37240).
const FOE_REACH: f32 = 5.0;
/// The animation event the boss base's handler (0x13b800: `cmp eax, 0x4592c53`) answers: the
/// `molotov` clip's, at 0.70 s, where the bottle is let go (FUN_0013dce0) and the cloud spawned.
pub const EV_BURST: u32 = 0x0459_2C53;
/// The two events' times in the `molotov` clip (`Sc_w1_molotov`, 0.73 s: `BF_ANIM_PROBE`, the
/// leads' §4.2): the burst, and the generic toggle event (`skills::EV_TOGGLE_SKILL`, which switches
/// the skill off) at the clip's end. For a character whose pose clip is a stand-in (BF_TEST_GIVE_SKILL on
/// a squad member, whose own overlay stands in for the type's motion): `SkillKind::stand_in_events`.
const BURST_AT: f32 = 0.70;
const END_AT: f32 = 0.73;
/// What the bottle's burst deals the mutant: FUN_0013dce0 pushes 0x43fa0000, 500.0, and the damage
/// type 5 (DTYPE_FLAME) for FUN_00223160, with no attacker (EDI 0: 0x13dd16 `xor edi, edi`).
const SELF_FLAME: f32 = 500.0;
const DTYPE_FLAME: i64 = 5;
/// How near, m, the root nodes of two hostile mutants must be at the moment one bursts, the other
/// still in his lunge, for their Self-Destructs to have met (#885, Reloaded's own rule, the product
/// owner's of 2026-12-23): the cloud's reach (h_1a256542, 78 FLAME within 7 m), measured as the cloud
/// measures it (play_effects.rs `area_damage`: strictly under, root node to root node).
const MEET_REACH: f32 = 7.0;
/// How long the lunge's pose blends in over: the MOTION's `transition` ("0.1", h_fe5d7332), and it
/// doesn't blend out before the clip's end (the burst kills him at 0.70 s, the clip ends at 0.73:
/// FADE's 0.2 s out would have taken the pose back to the idle by the death).
const POSE_BLEND_IN: f32 = 0.1;
/// The bottle's flame sound (the effect type h_f61f99b7's one `<Sound sound-id="h_f6dbdb17"
/// play-length="0.51">`, played as the effect starts) is queued this loud, as a thrown grenade's
/// trail sounds are (play_grenade.rs `trail`).
const FLAME_VOLUME: f32 = 0.8;

/// How far up its own origin the bottle flame's emitter sits: boss_mutant_bottlefire's emitter (`common`
/// ALE library, h_fd5dee85; `ale_tool.py node common.tgz boss_mutant_bottlefire.emt`) has an xform of
/// y 0.16034899 (and z -0.0205, left out). The bottle's attached-effect list (the inventory-grenade
/// h_e8eb77f8, objecttypes-e23.xml 5847) names the hardpoint h_e9680caa, which the model's archetype
/// h_0157c126 (objects-e23.xml 12026) doesn't have: it has two, `FOREGRIP` (h_ea5e02f2, on the body:
/// where the support hand holds it) and h_05517dfe, 0.215 m up its axis (the bottle spans -0.234 to
/// 0.234). The game finds the entry's place by a node's name (FUN_000cdd10 through FUN_0023c4e0), and with
/// none of that name the effect hangs on the object's own node: the model's origin. So the flame's source
/// is the point 0.16 m along the bottle's neck axis, just under the neck. The demo puts the effect's origin
/// that far below that point and keeps the effect upright (`lift_flame`): a flame rises, as take09's idle
/// and take02's dash show it whichever way the hand turns the bottle.
const EMITTER_UP: f32 = 0.160_349;

/// The skill object of a skill-set 20 `<combat-skill>`'s character, with game-options' block
/// (FUN_0013db80): play_effect_skills.rs `kind`'s arm for the class.
pub fn kind(settings: &CombatSkills) -> Box<dyn SkillKind> {
    Box::new(MolotovMutant { s: settings.molotov_mutant, ..Default::default() })
}

/// Whether `u`'s current motion has a motion type 45 transition, which the toggle asks of its MOTION
/// at 0x13b862 (+0x534; none, and it refuses). In ms_mutant2.xml (the Filthy, Molotov and Ugly
/// Mutants' set) the idles (MT 19), the walk, the run, the side steps and the back walk, the
/// crouch idle (MT 6) and the dashes (MT 8) have one; the stand-to-crouch and back (MT 46), the
/// throw (MT 42), the dodges (MT 15-18), the dive, the stun, the knock-down and the jumps (MT 20,
/// 21, 24; MT 22's landing has one, MT 23's none) don't. The demo's states: standing, walking,
/// running, dashing and kneeling, not sliding, and with no grenade in the hand
/// (charging, thrown or set down, its release pending: the demo's reading of the throw). The Supermutant's
/// pound gate is this one too (`pub(super)`, play_ground_pound.rs): ms_mutant's list (e23 `ms_mutant.xml`,
/// todo/132-mutants answers-374 §2.3) has the same shape, with the crouch transitions (stand2crouch and
/// crouch2stand, MT 46) refusing.
pub(super) fn has_transition(u: &Player) -> bool {
    matches!(u.action, Action::None | Action::Crouched) && !u.slide_on
        && u.throwing.is_none() && u.charge <= 0.0 && u.pending_release.is_none() && !enemies::reacting(u)
}

/// Whether `u` is a character the AI plays, not one of the squad (`Player::in_squad`): a test map NPC or a
/// level's character. It has the game's own skill, which is AI-only: the lit bottle is in its holder from
/// the moment it is made and the toggle plays the lunge at once (the product owner's player design is
/// the squad slots').
fn ai(u: &Player) -> bool {
    !u.in_squad()
}

/// Whether `u` has an overlay under way that the toggle's own test (0x13b86f-0x13b8a7: the current
/// MOTION blocks overlays and both overlay slots are busy) would refuse on, as the demo reads it,
/// for any overlay (play_wrath.rs: a simplification, `skills::free_to_act` less the skill's own
/// `lets_act`, which is false while the bottle is held). A reload, a switch, a throw, a medkit, a
/// weapon pickup or a skill's pose.
fn overlay_busy(u: &Player) -> bool {
    u.reloading.is_some() || u.throwing.is_some() || u.using.is_some() || u.switching.is_some() || u.gun_use.is_some() || u.skill.toggling.is_some()
}

/// How a death stands to its victim's own Self-Destruct (#884, #885, Reloaded's own rules; the module
/// notes): a killing record's mark (play_chatter.rs `Cause::own_burst`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OwnBurst {
    /// not the victim's own Self-Destruct's doing: the record is credited as it is
    #[default]
    No,
    /// the victim's own Self-Destruct's damage, which `self_burst`'s 500 FLAME and its own cloud's
    /// ticks carry; a death by it takes no point off in a deathmatch
    Own,
    /// a hostile mutant's lunge met the victim's (`credit`): the record's attacker is that mutant
    Together,
}

/// A Self-Destruct's lunge, kept on its character from the frame it starts (`Skill::lunge`): what
/// `meet` compares to tell two that meet (#885).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lunge {
    /// seconds since it started, counted by `watch_foes` for every character, the dead too, so that
    /// two lunges' ages differ by the time between their starts
    age: f32,
    /// its burst has come (`let_go`, at the clip's 04592c53)
    burst: bool,
    /// the player's slot controlled the character as it started (`damage::Hit::slot`'s rule, #214),
    /// which the credit to this mutant carries
    slot: bool,
    /// the hostile mutant whose lunge met it (`meet`, at a burst)
    met: Option<Met>,
}

impl Lunge {
    /// A lunge starting now, `u`'s.
    fn new(u: &Player) -> Lunge {
        Lunge { age: 0.0, burst: false, slot: u.controlled && !u.stand_in, met: None }
    }

    /// Meet `other` (`meet`): the first partner, then one that is nearer (`Met::apart`).
    fn note(&mut self, other: Met) {
        if self.met.map_or(true, |m| other.apart < m.apart) {
            self.met = Some(other);
        }
    }
}

/// The mutant whose lunge met a lunge (`meet`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Met {
    who: Who,
    /// his `Lunge::slot`, which the credit to him carries
    slot: bool,
    /// how far apart the two are, for telling the nearest of more than one, in this order: the time
    /// between their starts in milliseconds (rounded: an age is an f32 sum of the frames' steps),
    /// then the squared distance between them at the burst
    apart: (u32, f32),
}

/// A lunge as `meet` sees it on the frame of a burst.
#[derive(Clone, Copy, Debug)]
struct Lunger {
    who: Who,
    team: u8,
    /// the character's root node now (`missile::root_point`, which the cloud's reach is measured to)
    root: Vec3,
    /// its burst is this frame's (`Skill::self_damage` is waiting for `self_burst`)
    bursting: bool,
    lunge: Lunge,
}

/// #885's meeting, at the frame of one or more bursts (the lunges in `list` are all those under way
/// or bursting): a lunge bursting now meets each other mutant's within `MEET_REACH` that is still under
/// way (its burst not come, or this frame's too), where the two are on sides hostile to each other,
/// whichever way round (`damage::hostile`, asked as FUN_00125f40 asks a kill's score, the killer
/// first); each keeps the nearest (`Lunge::note`).
fn meet(list: &mut [Lunger]) {
    for i in 0..list.len() {
        if !list[i].bursting {
            continue;
        }
        for j in 0..list.len() {
            let (a, b) = (list[i], list[j]);
            if i == j || (b.lunge.burst && !b.bursting) || a.root.distance_squared(b.root) >= MEET_REACH * MEET_REACH {
                continue;
            }
            let apart = (((a.lunge.age - b.lunge.age).abs() * 1000.0).round() as u32, a.root.distance_squared(b.root));
            if damage::hostile(b.team, a.team) {
                list[i].lunge.note(Met { who: b.who, slot: b.lunge.slot, apart });
            }
            if damage::hostile(a.team, b.team) {
                list[j].lunge.note(Met { who: a.who, slot: a.lunge.slot, apart });
            }
        }
    }
}

/// #885's meeting on a frame a burst is due, at the end of the skills' frame (play_skills.rs
/// `update_skills`, in a match): the lunges under way or bursting go through `meet` and back onto their
/// characters. It is ahead of both damages a burst deals (`self_burst`'s 500 FLAME and the cloud's ticks,
/// both ordered after the skills' frame), so the death either deals is credited, whichever comes first.
/// With `log` (BF_SKILL_LOG) each new partner is named, with how far apart the two were.
pub(super) fn meet_bursts(player: &mut Player, squad: &mut Squad, log: bool) {
    if !std::iter::once(&*player).chain(squad.0.iter()).any(|u| u.skill.self_damage.is_some()) {
        return;
    }
    // (with each lunge's place among the player and the squad. Under way: its clip's events still to
    // come, which a hit reaction and the death drop)
    let (places, mut list): (Vec<usize>, Vec<Lunger>) = std::iter::once(&*player).chain(squad.0.iter()).enumerate()
        .filter_map(|(i, u)| {
            let lunge = u.skill.lunge?;
            let bursting = u.skill.self_damage.is_some();
            (bursting || (!u.dead && u.skill.events.is_some()))
                .then(|| (i, Lunger { who: u.who(), team: u.team, root: missile::root_point(u), bursting, lunge }))
        })
        .unzip();
    meet(&mut list);
    for (place, now) in places.into_iter().zip(list) {
        let u = if place == 0 { &mut *player } else { &mut squad.0[place - 1] };
        if let Some(m) = now.lunge.met.filter(|_| log && u.skill.lunge.and_then(|l| l.met) != now.lunge.met) {
            let tag = |w: Who| match w { Who::Npc(n, _) => format!("NPC {n}"), Who::Squad(c) => format!("squad member {c}") };
            println!("t={:.2} {}: molotov: its lunge met that of {}, {:.2} m and {:.2} s apart (#885)", u.sim_time, tag(u.who()), tag(m.who),
                     m.apart.1.sqrt(), m.apart.0 as f32 / 1000.0);
        }
        u.skill.lunge = Some(now.lunge);
    }
}

/// The killing record `cause` of `u` as the death is credited (play.rs `take_hit`, the death's one
/// path; #884, #885): where it is `u`'s own Self-Destruct's and a hostile mutant's lunge met his, its
/// attacker is that mutant (with that one's slot, `Cause::slot`), so the kill, the score, the kill
/// line and the stats follow from the game's rules for that mutant's kill. Every other record as it
/// is.
pub fn credit(u: &Player, cause: chatter::Cause) -> chatter::Cause {
    match (cause.own_burst, u.skill.lunge.and_then(|l| l.met)) {
        (OwnBurst::Own, Some(m)) => chatter::Cause { by: Some(m.who), slot: m.slot, own_burst: OwnBurst::Together, ..cause },
        _ => cause,
    }
}

/// Where the skill is: off, holding the bottle (on, draining), or in the lunge (the `molotov`
/// clip playing, the bottle in the hand until its event).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Off,
    Holding,
    Lunging,
}

/// The Molotov Mutant (vtable 0x39cd68, constructor FUN_0013db80): see the module notes.
#[derive(Default)]
struct MolotovMutant {
    /// game-options' block, as the constructor copies it
    s: MolotovSkill,
    phase: Phase,
    /// the bottle is in the left hand: the holder's item (holder+0x20), from the first press, let go
    /// at the clip's event or put away. FUN_0013dc90's test at the death
    bottle: bool,
    /// `update` has found a hostile within the reach and asks the lunge of the toggle (set before
    /// it returns true, the command's way into `toggle`)
    asked: bool,
    /// the burst (04592c53) has happened in this lunge
    burst: bool,
}

impl MolotovMutant {
    /// A refused toggle, with its reason in the log.
    fn refused(u: &Player, out: &Outside, why: &str) -> Toggle {
        if out.log {
            println!("t={:.2} {}: molotov refused: {why}", u.sim_time, unit_name(u));
        }
        Toggle::Refused
    }

    /// The lunge's start for the player's design (the toggle's return 2: the pose is asked of the command
    /// handler): he turns to the hostile that brought it on. The lunge is noted for #885 (`Lunge`).
    fn start_lunge(&mut self, u: &mut Player) {
        if let Some(foe) = u.skill.foe {
            let d = foe - u.position;
            if d.x != 0.0 || d.z != 0.0 {
                u.yaw = (-d.x).atan2(-d.z);
            }
        }
        u.skill.lunge = Some(Lunge::new(u));
        (self.phase, self.burst) = (Phase::Lunging, false);
    }

    /// The class's +0x138 (FUN_0013dce0), which the boss base's event handler calls on 04592c53 before the
    /// spawner FUN_0013e410(0) (`event`): the bottle is let go and he takes 500 FLAME (`Skill::self_damage`,
    /// `self_burst`), and the cloud is asked of the spawner (`Skill::fire`, at his own root node:
    /// `own_point`). `at` is the clip's time, for the log.
    fn let_go(&mut self, u: &mut Player, at: Option<f32>) {
        self.burst = true;
        self.bottle = false;
        if let Some(l) = u.skill.lunge.as_mut() {
            l.burst = true;
        }
        u.skill.self_damage = Some((SELF_FLAME, DTYPE_FLAME));
        u.skill.fire = true;
        if std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={:.2} {}: the clip's 04592c53{}: the bottle is let go, {SELF_FLAME} FLAME to himself, the cloud h_{:08x} at his root node",
                     u.sim_time, unit_name(u), at.map_or(String::new(), |t| format!(" at {t:.2} s")), self.s.effect.effect);
        }
    }

    /// FUN_0013dc90 (+0x70), at the death: a bottle still in the holder is let go and the spawner called
    /// (the cloud where he falls). The skill's state doesn't matter: a mutant shot dead on its run, the skill
    /// still off, bursts (take11), as does one killed holding the bottle lit by a press (the player's design).
    fn burst_if_held(&mut self, u: &mut Player) {
        if self.bottle {
            self.bottle = false;
            u.skill.fire = true;
            if std::env::var("BF_SKILL_LOG").is_ok() {
                println!("t={:.2} {}: molotov: killed holding the bottle: it bursts where he falls (the cloud h_{:08x})", u.sim_time, unit_name(u),
                         self.s.effect.effect);
            }
        }
    }
}

impl SkillKind for MolotovMutant {
    fn name(&self) -> u32 {
        NAME
    }

    /// 0x13b830 and the demo's player design. **Off**: a motion with a motion type 45 transition
    /// (`has_transition`), no overlay under way (`overlay_busy`) and a stamina of at least the cost x
    /// animation-duration (3 x 3 = 9, equal passes: `fcompp` / `test ah, 0x41` / `jp` at 0x13b8b3);
    /// then the shared switch on (the 10% of the maximum, the line). For a character the AI plays that
    /// is the game's toggle whole: it switches on and returns 2 (`Toggle::Motion`), the lunge's clip
    /// plays; for the squad's it lights the bottle (`Toggle::Now`, `on`).
    /// **On, holding**: the lunge `update` asked for (the game's own toggle with the skill on already:
    /// the same gates, then the pose, `Toggle::Pose`), else a press or the stamina's 0: the bottle is
    /// put away (`Toggle::Now`, the off). **On, in the lunge**: refused, as the game's toggle refuses
    /// while on (0x13b830's first test); the clip's end event switches him off (play_skills.rs `deliver`).
    fn toggle(&mut self, u: &mut Player, out: &mut Outside) -> Toggle {
        if u.skill.on {
            return match self.phase {
                Phase::Lunging => Self::refused(u, out, "the lunge is under way"),
                Phase::Holding if self.asked => {
                    self.asked = false;
                    if !has_transition(u) || overlay_busy(u) {
                        return Self::refused(u, out, "no motion type 45 transition from his motion, or busy");
                    }
                    self.start_lunge(u);
                    if out.log {
                        println!("t={:.2} {}: molotov: a hostile within {FOE_REACH} m: the lunge", u.sim_time, unit_name(u));
                    }
                    Toggle::Pose
                }
                _ => {
                    if out.log {
                        println!("t={:.2} {}: molotov: the bottle is put away at stamina {:.2}{}", u.sim_time, unit_name(u), u.stamina,
                                 if u.stamina <= 0.0 { " (out of stamina: it fizzles)" } else { "" });
                    }
                    Toggle::Now { overlay: false }
                }
            };
        }
        if !has_transition(u) {
            return Self::refused(u, out, "no motion type 45 transition from his motion");
        }
        if overlay_busy(u) {
            return Self::refused(u, out, "busy");
        }
        let cost = u.skill.data.as_ref().map_or(f32::MAX, |d| d.cost);
        let needs = cost * self.s.duration;
        if u.stamina < needs {
            return Self::refused(u, out, &format!("stamina {:.2} under {cost} x {} = {needs}", u.stamina, self.s.duration));
        }
        if ai(u) {
            Toggle::Motion
        } else {
            Toggle::Now { overlay: false }
        }
    }

    /// The skill switched on (FUN_0010e470 inside the toggle). A character the AI plays is in the lunge
    /// (the toggle returned 2: its clip starts, the bottle already in the holder, `made`); the squad's
    /// has the bottle lit and in his hand (the holder filled, 0x13dc10).
    fn on(&mut self, u: &mut Player, _out: &mut Outside) {
        if ai(u) {
            u.skill.lunge = Some(Lunge::new(u));
            (self.phase, self.asked, self.burst) = (Phase::Lunging, false, false);
            if std::env::var("BF_SKILL_LOG").is_ok() {
                println!("t={:.2} {}: molotov: the toggle (0x13b830) switched the skill on and returned 2: the lunge, stamina {:.2}", u.sim_time, unit_name(u), u.stamina);
            }
            return;
        }
        (self.phase, self.bottle, self.asked, self.burst) = (Phase::Holding, true, false, false);
        if std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={:.2} {}: molotov: the bottle is lit and in his left hand, stamina {:.2} draining {} a second", u.sim_time, unit_name(u), u.stamina,
                     u.skill.data.as_ref().map_or(0.0, |d| d.cost));
        }
    }

    /// The skill switched off: put away or fizzled (the toggle while holding, the stamina at 0), the
    /// lunge over (the clip's ead033a3), or the death (the handler 0x115df5 -> FUN_0010e3e0). At the death a
    /// bottle still held is let go and the spawner called (FUN_0013dc90, +0x70: the cloud at the
    /// character, `burst_if_held`); one let go at the event, or put away, isn't.
    fn off(&mut self, u: &mut Player) {
        if u.dead {
            self.burst_if_held(u);
        }
        if !u.dead && self.bottle && u.stamina <= 0.0 && std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={:.2} {}: molotov: out of stamina, the bottle fizzles: no burst", u.sim_time, unit_name(u));
        }
        // The squad's design puts the bottle away (the press, the fizzle) or has let it go (the burst); a character the
        // AI plays has its holder keep it through every switch off but those: the clip's end follows the burst, which
        // let it go, the death's was `burst_if_held`'s above, and a lunge cut before the burst (`cut`) leaves the skill
        // off with the lit bottle still in the hand.
        (self.phase, self.asked) = (Phase::Off, false);
        if !ai(u) {
            self.bottle = false;
        }
    }

    /// Every frame, on or off, while alive (0xc0): the player's design only (a character the AI plays has
    /// the lunge sent by its goal). Holding: a hostile within the reach (`Skill::foe`, `watch_foes`) asks
    /// for the lunge, once his motion can take it (the command is sent, `toggle` answers). In the lunge the
    /// burst and the end are the clip's events (`event`, play_skills.rs `deliver`), and a clip cut short is
    /// `cut`'s.
    fn update(&mut self, u: &mut Player, _dt: f32) -> bool {
        if ai(u) || self.phase != Phase::Holding {
            return false;
        }
        if u.skill.foe.is_some() && has_transition(u) && !overlay_busy(u) {
            self.asked = true;
            return true;
        }
        false
    }

    /// The lunge's clip cut short by a knock-down or a hit reaction while the skill is on (play_skills.rs `step`;
    /// the demo's guess throughout, what the game does isn't traced: its Molotov Mutant's personality draws NOOP for
    /// every damage event, so nothing in its goals knocks it down). **The player's design**, cut before the burst, is
    /// holding the bottle again, the skill still on: the lunge starts over once his motion takes it (the hostile
    /// is still in reach, `update` asks again). **A character the AI plays**, cut before the burst, has the skill
    /// switched off with the lit bottle still in its hand (`off` keeps it); its goal starts again (the goal machine
    /// draws EVT_ENEMY_SEEN again after the goal that preempted it, and 0x37070 resets the step:
    /// play_special_goals.rs `molotov`), and sends the toggle once it is within 5 m and standing. Cut after the
    /// burst (the bottle is gone, only the end event is missing) either design is simply off. A lunge cut
    /// before the burst set nothing off: its record goes (#885: where a burst had met it, the other
    /// mutant's death is credited to him all the same).
    fn cut(&mut self, u: &mut Player) -> bool {
        if !self.burst {
            u.skill.lunge = None;
        }
        if !ai(u) && !self.burst {
            self.phase = Phase::Holding;
            return false;
        }
        true
    }

    /// The boss base's animation-event handler (0x13b800): **04592c53** calls the class's +0x138 (FUN_0013dce0:
    /// `let_go`) and then the spawner FUN_0013e410(0) (`Skill::fire`, which `let_go` sets) and takes the event
    /// (returns 0). Every other event is the character's own cases' (`deliver`: ead033a3 is the generic one).
    fn event(&mut self, u: &mut Player, hash: u32) -> bool {
        if hash != EV_BURST {
            return false;
        }
        self.let_go(u, None);
        true
    }

    /// The `molotov` clip's two events for a squad member whose overlay stands in for it: the burst at 0.70 s
    /// and the generic toggle event at 0.73 s (`BF_ANIM_PROBE`, the leads' §4.2).
    fn stand_in_events(&self) -> Vec<(f32, u32)> {
        vec![(BURST_AT, EV_BURST), (END_AT, skills::EV_TOGGLE_SKILL)]
    }

    /// The skill item holder is filled as a character the AI plays is made (+0x5c, 0x13dc10): the lit
    /// bottle is in its left hand from the first frame, whatever the skill does after (take09's idle shows
    /// the flame at his belly). The squad's is lit by a press.
    fn made(&mut self, u: &mut Player) {
        self.bottle = true;
        if std::env::var("BF_SKILL_LOG").is_ok() {
            println!("t={:.2} {}: molotov: the skill item holder is filled: the lit bottle h_{:08x} is in his left hand", u.sim_time, unit_name(u),
                     self.s.item);
        }
    }

    /// FUN_0013dc90, the death with the skill off (the skill on is `off`'s): `burst_if_held`.
    fn died(&mut self, u: &mut Player) {
        self.burst_if_held(u);
    }

    /// (+0x14: the game's class says free to act always, 0x213690. The demo's choice for the product
    /// owner's "bottle only" gives the squad's the Wrath's rule, 0x13b980, free to act only while the skill
    /// is off: while he holds the bottle his hands are full, so no reload, weapon switch, grenade,
    /// medkit, pickup or crouch key. A character the AI plays has the game's.)
    fn lets_act(&self, u: &Player) -> bool {
        ai(u) || !u.skill.on
    }

    /// (+0x108: the AI's attack check refuses while it's true; the demo's: a squad member the AI plays
    /// holds fire while the bottle is in its hand, as the player's is held back, `hands_full`. The game's
    /// class has no +0x108 (the base's 0x20e200), and a character the AI plays isn't held.)
    fn holds_fire(&self, u: &Player) -> bool {
        self.bottle && !ai(u)
    }

    fn effect_data(&self) -> Option<&EffectData> {
        Some(&self.s.effect)
    }

    /// (+0x10c, 0x213690: an attack skill; the demo's squad-order goal refuses it,
    /// play_orders.rs `toggle_ability`: GOAL_ATTACK_MOLOTOV's own use, #374, is play_special_goals.rs's)
    fn attack_skill(&self) -> bool {
        true
    }

    /// (+0x134, 0x13b7c0: the boss base's target point is the character's own root node)
    fn own_point(&self) -> bool {
        true
    }

    /// Whether its Self-Destruct's cloud kills anyone it reaches in one hit: **the Mutant Horde's
    /// Molotov Mutant class** (`character_class::MOLOTOV`, `mp_mutant_molotov`) has it, demo-own,
    /// the product owner's request of 2026-12-17: the class's Self-Destruct is an instant kill,
    /// where the game's cloud deals 78 FLAME a second. The campaign Molotov Mutant types (the
    /// game's AI mutants) and any other character given the skill keep the game's cloud
    /// (play_effect_skills.rs `spawn` sets it on the `EffectSpawn`; play_effects.rs `area_damage`
    /// deals `enemies::lethal` on an area marked so).
    fn lethal_blast(&self, u: &Player) -> bool {
        use bf_viewer::bf::character_class::{class_of, MOLOTOV};
        class_of(u.kind).is_some_and(|c| c.type_key() == MOLOTOV.type_key())
    }

    /// The cloud is its character's Self-Destruct: a death by it, his own, takes no point off (#884).
    fn self_destructs(&self) -> bool {
        true
    }

    fn foe_reach(&self) -> Option<f32> {
        Some(FOE_REACH)
    }

    fn bottle(&self) -> bool {
        self.bottle
    }

    /// The `molotov` MOTION's `transition` in, and no blend out: see `POSE_BLEND_IN`.
    fn pose_blend(&self) -> (f32, f32) {
        (POSE_BLEND_IN, 0.0)
    }
}

/// The bottle's model and flame, loaded when a character with the skill first appears on a map
/// (`load_bottle`): the skill's item h_e8eb77f8's
/// archetype (the throwable Molotov's mesh h_0157c126), the ALE effect of its attached effect type
/// h_f61f99b7 and that type's sound. The flame's source is a point of the bottle (`EMITTER_UP`).
#[derive(Resource, Default)]
struct Bottle {
    /// the model's meshes and materials with each part's place in the model's frame
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)>,
    /// the attached effect type's ALE effects, compiled with the game's count and shapes and their
    /// fire's particles riding on the bottle (`AleAssets::load_recorded_riding`)
    flames: Vec<Arc<Compiled>>,
    /// where the support hand holds it (the model's `FOREGRIP`): the bottle is mounted by it, as a
    /// gun is by its grip; None without one (the bottle's origin at the hand)
    grip: Option<Hardpoint>,
    /// the attached effect type's sounds, queued as it starts
    sounds: Vec<u32>,
}

/// A bottle in the left hand of the character `Who` (the model, a child of the hand's joint).
#[derive(Component)]
struct BottleOf(Who);

/// The flame of a bottle: its effect object, the entity of the bottle it burns on and whose it is. It is
/// not a child of the bottle: its frame is the world's (`lift_flame`).
#[derive(Component)]
struct FlameOf {
    bottle: Entity,
    who: Who,
}

/// The systems: `hands_full` after the controls and the test hooks that press or aim, before the
/// characters' step; `watch_foes` after it (the roots are where the step left them), before the
/// skills' frame (whose `update` reads the foe); `self_burst` and `show_bottle` after the skills'
/// frame; `load_bottle` before `show_bottle`; `lift_flame` after `update_player`, which poses the
/// characters it reads the bottle's place from (so it is ahead of the ALE systems, which run in
/// PostUpdate).
///
/// **None of them is an `OnEnter` system.** One there, `load_bottle.after(setup)`, was enough to reorder
/// its unordered neighbours and move the rack's pickups' entity indices by 3, which their spin jitter
/// is by (play_pickups.rs `physics`), so the Orbital Beam's, the Air Strike's and the Wrath's debris
/// flew differently from main's (#211's tester). The bottle is loaded by `load_bottle` when a
/// character with the skill first appears on a map instead.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (hands_full.after(read_input).after(squad_control).after(ammo::test_trigger).before(update_player),
                             watch_foes.after(update_player).before(skills::update_skills),
                             load_bottle.before(show_bottle),
                             (self_burst, show_bottle).after(skills::update_skills),
                             lift_flame.after(update_player))
        .run_if(in_state(AppState::Playing)));
}

/// While the controlled character holds the bottle his hands are full: no fire and no aim (the
/// product owner's design: "bottle only", he can move or cancel). Before his step, after every
/// control and hook that sets either.
fn hands_full(mut player: ResMut<Player>) {
    if skills::holds_bottle(&player) {
        player.fire = false;
        player.aim = false;
    }
}

/// The nearest hostile character within the skill's reach of each character whose skill names
/// one and is on (`SkillKind::foe_reach`), into `Skill::foe` for the skill's `update`: living, in the
/// world and drawn, on a side hostile to his (`damage::hostile`, the team table 0x3ffd80 FUN_000bf6d0
/// reads), and its root node (`missile::root_point`, the vtable +0x40 record GOAL_ATTACK_MOLOTOV's
/// compare reads, FUN_000370b0) under the reach by the squared distance in 3D. First the lunges'
/// ages count on (`Lunge`, the dead's too).
fn watch_foes(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let dt = frame_dt(&time);
    for l in std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter_map(|u| u.skill.lunge.as_mut()) {
        l.age += dt;
    }
    let all: Vec<(Who, u8, Vec3)> = std::iter::once(&*player).chain(squad.0.iter())
        .filter(|u| !u.dead && !u.absent && !u.stand_in && u.loaded.is_some())
        .map(|u| (u.who(), u.team, missile::root_point(u))).collect();
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        u.skill.foe = None;
        let Some(reach) = skills::foe_reach(u) else { continue };
        if !u.skill.on || u.dead || u.loaded.is_none() {
            continue;
        }
        let (me, who, team) = (missile::root_point(u), u.who(), u.team);
        u.skill.foe = all.iter().filter(|&&(w, t, p)| w != who && damage::hostile(team, t) && p.distance_squared(me) < reach * reach)
            .map(|&(_, _, p)| p).min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me)));
    }
}

/// The burst's damage to the mutant himself (`Skill::self_damage`, FUN_0013dce0's FUN_00223160(500.0,
/// FLAME) with no attacker): through his damage handler, as any hit reaches a character (0x125600:
/// the difficulty step, his skill's factor, his factor for the type), a bare record (no hit part, no
/// shooter's factors), so a kill by it is shoved straight up with the up-kick merged at the cap
/// (play_ragdoll.rs `death_shoves`, the code map's FUN_00223160 row: #366), his corpse thrown as the
/// footage shows it (take02 7.13 s: the body in the middle of the fireball, limbs out). In a match the
/// lunges have met already, at the end of the skills' frame (`meet_bursts`, #885), so that a death by
/// the burst is credited to the mutant met.
fn self_burst(mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, difficulty: Res<damage::Difficulty>) {
    let log = std::env::var("BF_SKILL_LOG").is_ok();
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let Some((amount, kind)) = u.skill.self_damage.take() else { continue };
        if u.dead {
            continue;
        }
        let mut hit = damage::Hit::new(amount, "its own burst", kind);
        let dealt = hit.land(u, &game.0, &difficulty, u.sim_time);
        let at = missile::root_point(u);
        let before = u.health;
        // (marked his own Self-Destruct's: the credit at his death tells it from any other death by one's
        // own hand, #884, #885)
        hurt(u, &game.0, dealt, chatter::Cause { own_burst: OwnBurst::Own, ..chatter::Cause::hit(&hit) }, Vec3::ZERO, at, -1);
        if u.dead {
            ragdoll::death_shoves(u, ragdoll::Target::None, at, Vec3::ZERO, dealt, kind, ragdoll::area_push(1.0));
        }
        if log {
            println!("t={:.2} {}: takes {dealt:.1} of its own burst ({before:.1} -> {:.1} hp){}", u.sim_time, unit_name(u), u.health, if u.dead { ", dead" } else { "" });
        }
    }
}

/// The bottle's model and flame (`Bottle`), loaded the first frame of a map on which a character has the
/// skill (the player or a squad member: `BF_TEST_GIVE_SKILL=20`, a squad slot, the N and T menus' rows): the
/// skill item's definition (`MolotovSkill::item`, the weapon table's h_e8eb77f8) for its archetype and
/// attached effect type, the model's parts as the grenades' are made (`GrenadeKit::load`), the effect's ALE
/// effects compiled with their particles riding on the bottle (`AleAssets::load_recorded_riding`) and drawn
/// once out of sight (`ale_fx::warm_up`) so their render pipelines are built before the first press lights
/// the bottle. Not at the map's start for every map: the warm-up quads are entities, and a system added to
/// `OnEnter(Playing)` reorders the others there, so the rack's pickups' entity indices, which their spin
/// jitter is by (play_pickups.rs `physics`), moved on every map (see `plugin`). One it can't find is said and
/// the bottle is left unseen.
#[allow(clippy::too_many_arguments)]
fn load_bottle(mut commands: Commands, mut game: ResMut<GameData>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
               mut images: ResMut<Assets<Image>>, mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>, ale: Option<ResMut<AleAssets>>,
               map: Option<Res<CurrentMap>>, player: Res<Player>, squad: Res<Squad>, mut loaded_for: Local<Option<String>>) {
    let name = map.map(|m| m.0.clone()).unwrap_or_default();
    let has = |u: &Player| u.skill.data.as_ref().is_some_and(|d| d.skill_set == CSKILL_MOLOTOV_MUTANT);
    if loaded_for.as_ref() == Some(&name) || !std::iter::once(&*player).chain(squad.0.iter()).any(has) {
        return;
    }
    *loaded_for = Some(name);
    let mut bottle = Bottle::default();
    let item = game.0.combat_skills.molotov_mutant.item;
    match game.0.weapons.get(&item).cloned() {
        None => warn!("molotov mutant: no item h_{item:08x} in the weapon table: no bottle to show"),
        Some(def) => {
            match WeaponModel::load(&game.0, def.archetype) {
                Ok(m) => {
                    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
                    for p in &m.parts {
                        for (mesh, mat) in bf_viewer::scene::static_meshes(&mut game.0, &p.geosets, &mut assets, true) {
                            bottle.parts.push((mesh, mat, Transform::from_translation(p.offset).with_rotation(p.rotation)));
                        }
                    }
                    bottle.grip = m.hardpoints.get(&weapon::FOREGRIP).copied();
                    if std::env::var("BF_SKILL_LOG").is_ok() {
                        for (k, h) in &m.hardpoints {
                            println!("molotov mutant: the bottle's hardpoint h_{k:08x} at {:.3} turned {:.3}", h.point, h.rot);
                        }
                    }
                }
                Err(e) => warn!("molotov mutant: the bottle's model: {e}"),
            }
            if let Some(fx) = game.0.effect_type_defs.get(&def.attached_effect).cloned() {
                bottle.sounds = fx.sounds.iter().filter(|s| s.1 <= 0.0).map(|s| s.0).collect();
                if let Some(mut ale) = ale {
                    for &e in fx.effects.iter().filter(|&&e| e != 0) {
                        if let Some(c) = ale.load_recorded_riding(&mut game.0, &mut images, &mut materials, e) {
                            bf_viewer::ale_fx::warm_up(&mut commands, &ale, &c);
                            bottle.flames.push(c);
                        }
                    }
                }
            }
        }
    }
    info!("molotov mutant: the bottle h_{item:08x}: {} meshes, {} flame effects, sounds {:x?}", bottle.parts.len(), bottle.flames.len(), bottle.sounds);
    commands.insert_resource(bottle);
}

/// The seed of a bottle's flame effect number `i`: from the character (`Who::seed`) and the
/// simulation's time the bottle is shown at, not the bottle's entity index (the ids differ from run
/// to run, #240). A mutant shows a bottle again with each lunge, and each one's flame plays
/// differently. The constants are the demo's own mixing, not a game value.
fn flame_seed(who: u32, now: f32, i: usize) -> u32 {
    0x4D01_0000 ^ who.wrapping_mul(0x9E37_79B9) ^ now.to_bits().wrapping_mul(0x85EB_CA6B) ^ i as u32
}

/// A bottle in the left hand of each character who holds one (`skills::holds_bottle`), and none in
/// anyone else's: the model on the joint of the bone the skill's hardpoint is on (`MolotovSkill::
/// hardpoint`, the SUPPORT_HAND of its model), at the hardpoint's point and turned as it is, with its
/// flame (`FlameOf`) on it. Lit as it's put there: the flame's sound queued once (the effect type's
/// `<Sound>`, as a thrown grenade's trail is). The flame's particles ride on its effect (`Compiled::ride`),
/// so they go with the bottle and are gone with it: none is left in the world along his path or where he
/// stood when the lunge began.
#[allow(clippy::too_many_arguments)]
fn show_bottle(mut commands: Commands, bottle: Option<Res<Bottle>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>,
               shown: Query<(Entity, &BottleOf)>, flames: Query<(Entity, &FlameOf)>, globals: Query<&GlobalTransform>) {
    let Some(bottle) = bottle else { return };
    let holds = |who: Who| std::iter::once(&*player).chain(squad.0.iter()).any(|u| u.who() == who && skills::holds_bottle(u));
    for (e, of) in &shown {
        if !holds(of.0) {
            commands.entity(e).despawn();
        }
    }
    for (e, of) in &flames {
        if !holds(of.who) {
            commands.entity(e).despawn();
        }
    }
    let hardpoint = game.0.combat_skills.molotov_mutant.hardpoint;
    // (the simulation's time, read before the loop borrows the player: part of each flame's seed)
    let now = player.sim_time;
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        if !skills::holds_bottle(u) || shown.iter().any(|(_, of)| of.0 == u.who()) {
            continue;
        }
        let Some((joint, hp)) = u.loaded.as_ref().and_then(|l| l.model.hardpoints.get(&hardpoint).map(|&(bone, hp)| (l.joints[bone], hp))) else {
            continue;
        };
        let (rotation, translation) = bottle.grip.map_or((hp.rot, hp.point), |grip| hp.mount(&grip));
        let e = commands.spawn((Transform::from_translation(translation).with_rotation(rotation), Visibility::Inherited, Name::new("molotov bottle"),
                                BottleOf(u.who()), ChildOf(joint))).id();
        for (mesh, mat, at) in &bottle.parts {
            commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), *at, ChildOf(e)));
        }
        // (where the hand is, until `lift_flame` puts it on the bottle: the effect's first frame is placed from this)
        let start = globals.get(joint).map_or(u.position, |g| g.translation());
        for (i, fx) in bottle.flames.iter().enumerate() {
            commands.spawn((Transform::from_translation(start), Visibility::default(), Name::new("molotov flame"), FlameOf { bottle: e, who: u.who() },
                            AleEffect::new(fx.clone(), 0.0, flame_seed(u.who().seed(), now, i))));
        }
        // (the flame's sound as it is lit by a press: the squad's. A character the AI plays has the bottle from the
        // moment it is made, wherever that is, and the demo's per-unit sound queue is heard at 12% volume at least
        // however far the unit is (`play_sounds`), so a hiss at every spawn of a mutant 100 m off is left out)
        if u.in_squad() {
            for &id in &bottle.sounds {
                u.sound_queue.push((id, FLAME_VOLUME));
            }
        }
    }
}

/// Each bottle's flame effect where its source is: the point 0.16 m along the bottle's neck axis
/// (`EMITTER_UP`), with the effect's origin that far below it in the world, whichever way the hand turns the
/// bottle, and the effect's frame the world's. The data puts the flame's source there in the bottle's
/// own frame, and the effect's particles rise along the effect's +y; the demo's armed idle holds the
/// hanging left hand's bottle neck-forward and down (its hardpoint frame, `Bottle::grip`), where a flame
/// that turned with it burnt along the thigh in a blob, and take09's idle shows a tongue standing up at
/// his belly, take02's dash one over the hand.
///
/// The bottle's place is this frame's: the character's pose and place are written by `update_player`, and
/// the transform propagation that would carry them to the bottle's `GlobalTransform` comes after the ALE
/// systems that read the effect's (`ale_fx.rs`, PostUpdate), so a flame put from that would trail the
/// bottle by two frames, 0.13 s in a 15 fps capture, half a metre in the lunge's swing. The chain of local
/// transforms from the bottle up to the root is multiplied out here instead, and the effect's
/// `GlobalTransform` written with its `Transform`.
fn lift_flame(hierarchy: Query<(&Transform, Option<&ChildOf>), Without<FlameOf>>, mut flames: Query<(&FlameOf, &mut Transform, &mut GlobalTransform)>) {
    for (flame, mut at, mut global) in &mut flames {
        let mut chain = vec![];
        let mut e = flame.bottle;
        while let Ok((tr, parent)) = hierarchy.get(e) {
            chain.push(*tr);
            match parent {
                Some(p) => e = p.parent(),
                None => break,
            }
        }
        // (not there yet: spawned this frame, its commands not applied; the effect waits where it was made)
        if chain.is_empty() {
            continue;
        }
        let world = chain.iter().rev().fold(GlobalTransform::IDENTITY, |g, tr| g.mul_transform(*tr));
        at.translation = world.transform_point(Vec3::Y * EMITTER_UP) - Vec3::Y * EMITTER_UP;
        *global = GlobalTransform::from(*at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::skills::can_activate;
    use bf_viewer::bf::character::SkillData;

    /// #240: a flame's seed is the same for the same character, time and effect every run, and
    /// another for each of them (a mutant's second bottle plays another flame than his first).
    #[test]
    fn a_flames_seed_is_its_own() {
        assert_eq!(flame_seed(3, 12.5, 0), flame_seed(3, 12.5, 0));
        assert_ne!(flame_seed(3, 12.5, 0), flame_seed(3, 20.0, 0));
        assert_ne!(flame_seed(3, 12.5, 0), flame_seed(4, 12.5, 0));
        assert_ne!(flame_seed(3, 12.5, 0), flame_seed(3, 12.5, 1));
    }

    /// A Molotov Mutant as the demo makes him: the e23 type's cost and recovery, max-stamina 100,
    /// the stamina update on (the class rule), the settings' block.
    fn mutant() -> Player {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: CSKILL_MOLOTOV_MUTANT, max_stamina: 100.0, cost: MUTANT_COST, recovery: MUTANT_RECOVERY,
                                                        stamina_update: true, ..Default::default() }), &CombatSkills::default());
        u.max_stamina = 100.0;
        u.stamina = 100.0;
        u
    }

    /// What the shared command does with an answer (play_skills.rs `command`), for the states the
    /// tests need: a `Now` switches the skill (on through the activate's 10% gate, off at once), the
    /// rest leave it.
    fn run(u: &mut Player, k: &mut Box<dyn SkillKind>, reserve: &mut super::super::ammo::Reserve) -> Toggle {
        let mut out = Outside { reserve, log: false };
        let was = u.skill.on;
        let answer = k.toggle(u, &mut out);
        if let Toggle::Now { .. } = answer {
            if was {
                u.skill.on = false;
                k.off(u);
            } else if can_activate(u) {
                u.skill.on = true;
                k.on(u, &mut out);
            }
        }
        answer
    }

    /// FUN_0013db80 and the factory: skill-set 20 makes the class with the block's cloud, its name is
    /// the demo's "Self-Destruct", it's an attack skill whose point is its own, and a type of its own
    /// with the skill-set gets it (the three dispatch points, play_effect_skills.rs).
    #[test]
    fn the_factory_makes_it() {
        let data = SkillData { skill_set: CSKILL_MOLOTOV_MUTANT, cost: MUTANT_COST, recovery: MUTANT_RECOVERY, ..Default::default() };
        assert!(super::super::effect_skills::own_type_skill(Some(&data)).is_some());
        let skill = skills::Skill::new(Some(&data), &CombatSkills::default());
        let k = skill.kind.as_ref().expect("the Molotov Mutant");
        assert_eq!((k.name(), k.effect_data().map(|d| d.effect), k.attack_skill(), k.own_point(), k.foe_reach()), (0x01FD_F1CA, Some(0x1A25_6542), true, true, Some(5.0)));
        assert_eq!((k.bottle(), k.pose_blend()), (false, (0.1, 0.0)));
        assert_eq!(skill.data.as_ref().map(|d| (d.cost, d.recovery)), Some((3.0, 1.5)));
    }

    /// The toggle's gates off (0x13b830): the stamina must reach cost x animation-duration, 3 x 3 = 9,
    /// equal passing; a motion with no motion type 45 transition refuses (ms_mutant2's: the crouch's
    /// transitions, a dodge, a jump, a slide, a knock-down, a grenade in the hand), standing,
    /// walking and kneeling pass; a reload under way is busy.
    #[test]
    fn the_toggle_gates_are_the_games() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        u.stamina = 8.99;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        u.stamina = 9.0;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false });
        let refusals: [(&str, fn(&mut Player)); 7] = [
            ("rising", |u| u.action = Action::Rising),
            ("kneeling down", |u| u.action = Action::Crouching),
            ("a dodge", |u| u.action = Action::Dodge { left: true }),
            ("a jump", |u| u.action = Action::JumpFall),
            ("a slide", |u| u.slide_on = true),
            ("a grenade charging", |u| u.charge = 0.3),
            ("a reload", |u| u.reloading = Some(Reload { weapon: 0, time: 0.0, fill: 10, filled: false })),
        ];
        for (what, set) in refusals {
            let mut u = mutant();
            set(&mut u);
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused, "{what}");
        }
        for action in [Action::None, Action::Crouched] {
            let mut u = mutant();
            u.action = action;
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false }, "{action:?}");
        }
    }

    /// The player's design, press by press: V lights the bottle (on, the bottle in the hand, no
    /// fire and no free hands), V again puts it away (off, no burst, the stamina spent stays spent),
    /// and the stamina at 0 does the same through the same command: the bottle fizzles, no cloud.
    #[test]
    fn a_press_lights_it_and_a_press_puts_it_away() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        assert!(run(&mut u, &mut k, &mut reserve) == Toggle::Now { overlay: false } && u.skill.on);
        assert!(k.bottle() && k.holds_fire(&u) && !k.lets_act(&u));
        // (the drain is the base's: the cost a second)
        assert!((k.drain(&u, 3.0, 1.0 / 30.0) - 0.1).abs() < 1e-6);
        u.stamina = 91.0;
        // V again
        assert!(run(&mut u, &mut k, &mut reserve) == Toggle::Now { overlay: false } && !u.skill.on);
        assert!(!k.bottle() && k.lets_act(&u) && !u.skill.fire && u.skill.self_damage.is_none());
        assert_eq!(u.stamina, 91.0);
        // lit again, then the stamina's 0: the toggle the update sends answers the same
        assert!(run(&mut u, &mut k, &mut reserve) == Toggle::Now { overlay: false } && u.skill.on);
        u.stamina = 0.0;
        assert!(run(&mut u, &mut k, &mut reserve) == Toggle::Now { overlay: false } && !u.skill.on);
        assert!(!k.bottle() && !u.skill.fire && u.skill.self_damage.is_none(), "a fizzle bursts nothing");
        // (under 10% of the maximum the switch on is the shared gate's refusal: nothing happens)
        u.stamina = 9.5;
        assert!(run(&mut u, &mut k, &mut reserve) == Toggle::Now { overlay: false } && !u.skill.on);
    }

    /// The lunge: with no hostile near nothing; one within the reach (`Skill::foe`) asks it of the
    /// command, whose toggle turns him to it and returns the pose; the clip's burst event (04592c53, which the
    /// character's event handler hands the class: play_skills.rs `deliver`) lets the bottle go (500 FLAME to
    /// himself, the cloud asked for, once), the generic event at the clip's end switches him off; a press
    /// meanwhile is refused.
    #[test]
    fn a_hostile_within_five_metres_brings_the_lunge() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        run(&mut u, &mut k, &mut reserve);
        let dt = 1.0 / 30.0;
        assert!(!k.update(&mut u, dt));
        // a hostile off to his +x, 3 m: he turns to it (the model faces -z at yaw 0)
        u.skill.foe = Some(Vec3::new(3.0, 0.0, 0.0));
        assert!(k.update(&mut u, dt), "asks the command for the lunge");
        assert_eq!(run(&mut u, &mut k, &mut reserve), Toggle::Pose);
        assert!((u.yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-5, "{}", u.yaw);
        assert!(u.skill.on && k.bottle());
        // a press in the lunge: refused
        assert_eq!(run(&mut u, &mut k, &mut reserve), Toggle::Refused);
        // the stand-in clip's events (a squad member given the skill plays his overlay for it): 0.70 and 0.73 s
        assert_eq!(k.stand_in_events(), vec![(BURST_AT, EV_BURST), (END_AT, skills::EV_TOGGLE_SKILL)]);
        // other events are the character's, not the class's
        assert!(!k.event(&mut u, skills::EV_TOGGLE_SKILL) && !k.event(&mut u, 0x19F8_311B) && !u.skill.fire);
        // 04592c53: the bottle let go, 500 FLAME to himself, the cloud asked of the spawner
        assert!(k.event(&mut u, EV_BURST));
        assert!(u.skill.lunge.is_some_and(|l| l.burst), "his lunge's record says it went off (#885)");
        assert_eq!((u.skill.self_damage, k.bottle(), u.skill.fire), (Some((500.0, 5)), false, true));
        // the generic event at the clip's end is `deliver`'s: the skill is switched off (`off`), nothing
        // more is let go
        u.skill.fire = false;
        u.skill.self_damage = None;
        u.skill.on = false;
        k.off(&mut u);
        assert!(!u.skill.fire && u.skill.self_damage.is_none() && !k.bottle(), "one burst per lunge");
    }

    /// A hostile near while his motion can't take the toggle (a dodge, a jump) waits: no command is sent
    /// until it can; and one near when he isn't holding does nothing.
    #[test]
    fn the_lunge_waits_for_a_motion_that_takes_it() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        u.skill.foe = Some(Vec3::X);
        assert!(!k.update(&mut u, 1.0 / 30.0), "not holding: nothing");
        run(&mut u, &mut k, &mut reserve);
        u.action = Action::Dodge { left: false };
        assert!(!k.update(&mut u, 1.0 / 30.0));
        u.action = Action::None;
        assert!(k.update(&mut u, 1.0 / 30.0));
    }

    /// FUN_0013dc90: killed while the bottle is held, it bursts where he falls (the spawner asked
    /// for); killed after the event (it's let go), or with the bottle put away, nothing does.
    #[test]
    fn killed_holding_it_the_bottle_bursts() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        run(&mut u, &mut k, &mut reserve);
        u.dead = true;
        k.off(&mut u);
        assert!(u.skill.fire && u.skill.self_damage.is_none(), "the cloud, and no damage to himself");
        // killed in the lunge before the event: the bottle is still in his hand
        let mut v = mutant();
        let mut k = v.skill.kind.take().unwrap();
        run(&mut v, &mut k, &mut reserve);
        v.skill.foe = Some(Vec3::X);
        k.update(&mut v, 0.1);
        run(&mut v, &mut k, &mut reserve);
        v.dead = true;
        k.off(&mut v);
        assert!(v.skill.fire);
        // killed by the burst itself (the event let it go): no second one
        let mut w = mutant();
        let mut k = w.skill.kind.take().unwrap();
        run(&mut w, &mut k, &mut reserve);
        w.skill.foe = Some(Vec3::X);
        k.update(&mut w, 0.1);
        run(&mut w, &mut k, &mut reserve);
        assert!(k.event(&mut w, EV_BURST));
        w.skill.fire = false;
        w.dead = true;
        k.off(&mut w);
        k.died(&mut w);
        assert!(!w.skill.fire, "a bottle let go isn't let go twice");
        // put away, then killed
        let mut x = mutant();
        let mut k = x.skill.kind.take().unwrap();
        run(&mut x, &mut k, &mut reserve);
        run(&mut x, &mut k, &mut reserve);
        x.dead = true;
        k.off(&mut x);
        k.died(&mut x);
        assert!(!x.skill.fire);
    }

    /// A Molotov Mutant the AI plays (a test map NPC, a level's character: not one of the squad): the
    /// skill item holder is filled as it is made, so the lit bottle is in the left hand from the first
    /// frame, and the toggle is the game's whole (0x13b830): the same gates, then the skill on and the
    /// pose (`Toggle::Motion`), the lunge under way, refused while on; it neither holds fire nor is held
    /// back from acting; and killed on its run, the skill still off, the bottle bursts where it falls
    /// (FUN_0013dc90 is the holder's, `died`), once. (#374)
    #[test]
    fn an_ai_mutant_holds_the_bottle_from_the_start_and_toggles_as_the_game_does() {
        let mut reserve = super::super::ammo::Reserve::default();
        let ai = || {
            let mut u = mutant();
            u.npc = Some(super::super::testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
            u
        };
        let mut u = ai();
        let mut k = u.skill.kind.take().unwrap();
        assert!(!k.bottle(), "nothing in the holder before it is made");
        k.made(&mut u);
        assert!(k.bottle() && !k.holds_fire(&u) && k.lets_act(&u));
        // the game's gates: a stamina of 9, a motion with a transition 45, no overlay
        let mut out = Outside { reserve: &mut reserve, log: false };
        u.stamina = 8.99;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        u.stamina = 100.0;
        u.action = Action::Dodge { left: true };
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        u.action = Action::None;
        // the answer is the game's: on and return 2, the pose, not the player's lighting of the bottle
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Motion);
        u.skill.on = true;
        k.on(&mut u, &mut out);
        assert!(k.bottle(), "the lunge starts with the bottle in his hand");
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused, "refused while on");
        // `update` is the player's design's: the AI's goal sends the toggle
        u.skill.foe = Some(Vec3::X);
        assert!(!k.update(&mut u, 1.0 / 30.0));
        assert!(k.event(&mut u, EV_BURST));
        assert_eq!((u.skill.self_damage, k.bottle(), u.skill.fire), (Some((500.0, 5)), false, true));
        // a mutant killed on its run, the skill off and the bottle in the holder
        let mut v = ai();
        let mut k = v.skill.kind.take().unwrap();
        k.made(&mut v);
        v.dead = true;
        k.died(&mut v);
        assert!(v.skill.fire && v.skill.self_damage.is_none() && !k.bottle());
        v.skill.fire = false;
        k.died(&mut v);
        assert!(!v.skill.fire, "once");
    }

    /// A lunge's clip cut short by a knock-down or a hit reaction (play_skills.rs `step` drops the clip's events and
    /// asks `cut`; the demo's guess, what the game does isn't traced). **The player's design**, cut before the burst, is
    /// holding the bottle again: `cut` says the skill stays on, and `update` asks for the lunge again with the hostile
    /// still in reach. **A character the AI plays**, cut before the burst: the skill goes off (`cut` says so) and the
    /// lit bottle stays in its hand, which a lunge that ran its course never leaves (the goal reads it:
    /// play_special_goals.rs `lunge_cut`). Cut after the burst, either design is simply off, the bottle gone.
    #[test]
    fn a_lunge_cut_short_is_the_players_hold_and_the_ais_off() {
        let mut reserve = super::super::ammo::Reserve::default();
        let npc = || {
            let mut u = mutant();
            u.npc = Some(super::super::testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
            u
        };
        // the player's: in the lunge, before the burst
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        run(&mut u, &mut k, &mut reserve);
        u.skill.foe = Some(Vec3::X);
        assert!(k.update(&mut u, 0.1));
        assert!(u.skill.lunge.is_none(), "holding the bottle is no lunge");
        assert_eq!(run(&mut u, &mut k, &mut reserve), Toggle::Pose);
        assert!(u.skill.lunge.is_some(), "noted from the lunge's start (#885)");
        assert!(!k.update(&mut u, 0.1), "in the lunge: no second ask");
        assert!(!k.cut(&mut u) && k.bottle(), "the skill stays on, the bottle in his hand");
        assert!(u.skill.lunge.is_none(), "cut before the burst: it set nothing off");
        assert!(k.update(&mut u, 0.1), "holding again, the hostile in reach: the lunge is asked for again");
        // ... and after the burst: off, nothing in the hand
        assert_eq!(run(&mut u, &mut k, &mut reserve), Toggle::Pose);
        assert!(k.event(&mut u, EV_BURST) && !k.bottle());
        assert!(k.cut(&mut u), "the burst came: the clip's end is all that is missing");
        assert!(u.skill.lunge.is_some(), "it went off: kept");
        // the AI's: before the burst, off with the bottle kept
        let mut v = npc();
        let mut k = v.skill.kind.take().unwrap();
        k.made(&mut v);
        let mut out = Outside { reserve: &mut reserve, log: false };
        assert_eq!(k.toggle(&mut v, &mut out), Toggle::Motion);
        v.skill.on = true;
        k.on(&mut v, &mut out);
        assert!(v.skill.lunge.is_some(), "the AI's lunge starts with its toggle");
        assert!(k.cut(&mut v), "a character the AI plays has nothing to hold again");
        assert!(v.skill.lunge.is_none(), "cut before the burst: it set nothing off");
        v.skill.on = false;
        k.off(&mut v);
        assert!(k.bottle() && !v.skill.fire && v.skill.self_damage.is_none(), "off, the lit bottle in its hand, no burst");
        // (it is let go at the death, as ever)
        v.dead = true;
        k.died(&mut v);
        assert!(v.skill.fire && !k.bottle());
        // the AI's, after the burst: off, the bottle gone, as the clip's end leaves it
        let mut w = npc();
        let mut k = w.skill.kind.take().unwrap();
        k.made(&mut w);
        assert_eq!(k.toggle(&mut w, &mut Outside { reserve: &mut reserve, log: false }), Toggle::Motion);
        w.skill.on = true;
        k.on(&mut w, &mut Outside { reserve: &mut reserve, log: false });
        assert!(k.event(&mut w, EV_BURST) && k.cut(&mut w));
        w.skill.on = false;
        k.off(&mut w);
        assert!(!k.bottle());
    }

    /// #885 (Reloaded's own, the product owner's rule of 2026-12-23): at a burst, a hostile mutant still
    /// in his lunge (his own burst not come) under the cloud's 7 m off has met it, and each is the other's
    /// partner, with the other's slot flag; one whose burst came before, one 7 m or more off, a teammate's
    /// and a lunge alone meet nobody (Blue 3, Red 4, No Allegiance 7: the team table's).
    #[test]
    fn a_lunge_still_under_way_within_seven_metres_meets_a_burst() {
        let who = |i: usize| Who::Npc(i as u32 + 1, 0);
        // (a lunge as (side, seconds since its start, x, bursting this frame, burst before); slot: the second's)
        let lunger = |i: usize, (team, age, x, bursting, burst): (u8, f32, f32, bool, bool)| Lunger {
            who: who(i), team, root: Vec3::new(x, 1.0, 0.0), bursting, lunge: Lunge { age, burst: burst || bursting, slot: i == 1, met: None },
        };
        let meets = |list: &[(u8, f32, f32, bool, bool)]| {
            let mut v: Vec<Lunger> = list.iter().enumerate().map(|(i, &x)| lunger(i, x)).collect();
            meet(&mut v);
            v.iter().map(|l| l.lunge.met.map(|m| (m.who, m.slot))).collect::<Vec<_>>()
        };
        let both = vec![Some((who(1), true)), Some((who(0), false))];
        let none = vec![None, None];
        // two lunges 0.40 s apart, the first bursting at 0.70 s: met, either way round in the list
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.3, 4.9, false, false)]), both);
        assert_eq!(meets(&[(3, 0.3, 0.0, false, false), (4, 0.7, 4.9, true, false)]), both);
        // 6 m apart, past the trigger's 5: still in the cloud's 7
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.3, 6.0, false, false)]), both);
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.7, 6.9, true, false)]), both, "both bursting");
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.3, 7.0, false, false)]), none, "7 m off: no");
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.3, 7.5, false, false)]), none);
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (4, 0.9, 4.0, false, true)]), none, "its lunge had burst");
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false), (3, 0.3, 1.0, false, false)]), none, "a teammate's");
        assert_eq!(meets(&[(7, 0.7, 0.0, true, false), (7, 0.3, 1.0, false, false)]), both, "No Allegiance players are foes");
        assert_eq!(meets(&[(3, 0.3, 0.0, false, false), (4, 0.3, 1.0, false, false)]), none, "no burst, no meeting");
        assert_eq!(meets(&[(3, 0.7, 0.0, true, false)]), vec![None], "alone");
        // more than one under way: the nearest in time, then in place
        let partner = |list: &[(u8, f32, f32, bool, bool)]| meets(list)[0].map(|m| m.0);
        assert_eq!(partner(&[(3, 0.7, 0.0, true, false), (4, 0.3, 1.0, false, false), (4, 0.6, 4.0, false, false)]), Some(who(2)));
        assert_eq!(partner(&[(3, 0.7, 0.0, true, false), (4, 0.5, 4.0, false, false), (4, 0.5, 1.0, false, false)]), Some(who(2)));
        // a later burst's mutant: 0's burst met 1's lunge (0.40 s apart); then 1 bursts with 2 under way,
        // 0.10 s after him: nearer in time, so 2 is 1's partner; one 0.45 s after him would not be
        for (age, then) in [(0.6, 2), (0.25, 0)] {
            let mut first = vec![lunger(0, (3, 0.7, 0.0, true, false)), lunger(1, (4, 0.3, 4.0, false, false))];
            meet(&mut first);
            let mut zero = first[0];
            let mut one = first[1];
            (zero.bursting, zero.lunge.age) = (false, 1.1);
            (one.bursting, one.lunge.age, one.lunge.burst) = (true, 0.7, true);
            let mut second = vec![zero, one, lunger(2, (3, age, 5.0, false, false))];
            meet(&mut second);
            assert_eq!(second[1].lunge.met.map(|m| m.who), Some(who(then)), "{age}");
            assert_eq!(second[0].lunge.met.map(|m| m.who), Some(who(1)), "0's burst is past: 2 can't meet him");
        }
    }

    /// #885: what `meet_bursts` pairs at a burst: a mutant still in his lunge (alive, his clip's events to
    /// come), or bursting in the same frame with them run out; not one who is dead, whose events have run
    /// out, or who has no lunge's record.
    #[test]
    fn only_a_lunge_under_way_is_paired_at_a_burst() {
        // (a mutant in his lunge, `age` s in, `x` m along; its clip's events to come)
        let lunging = |character: usize, team: u8, x: f32, age: f32| {
            let mut u = mutant();
            (u.character, u.team, u.position) = (character, team, Vec3::new(x, 0.0, 0.0));
            u.skill.lunge = Some(Lunge { age, burst: false, slot: false, met: None });
            u.skill.events = Some(skills::PoseEvents::new(vec![(BURST_AT, EV_BURST), (END_AT, skills::EV_TOGGLE_SKILL)]));
            u
        };
        let burst = |u: &mut Player| {
            let mut k = u.skill.kind.take().unwrap();
            assert!(k.event(u, EV_BURST));
        };
        // (the other mutant of each case, as the burst finds him, and whether the two meet)
        let cases: [(&str, fn(&mut Player), bool); 5] = [
            ("under way", |_| {}, true),
            ("bursting in the same frame, his events run out", |v| {
                v.skill.self_damage = Some((SELF_FLAME, DTYPE_FLAME));
                v.skill.lunge.iter_mut().for_each(|l| l.burst = true);
                v.skill.events = None;
            }, true),
            ("dead", |v| v.dead = true, false),
            ("his events run out", |v| v.skill.events = None, false),
            ("no record", |v| v.skill.lunge = None, false),
        ];
        for (what, leave, met) in cases {
            let mut me = lunging(3, 3, 0.0, 0.7);
            burst(&mut me);
            let mut other = lunging(0, 4, 1.0, 0.3);
            leave(&mut other);
            // (a third of the squad with no lunge ahead of him, so that each record goes back to its own)
            let mut bystander = mutant();
            (bystander.character, bystander.team) = (1, 4);
            let (mine, his) = (me.who(), other.who());
            let mut squad = Squad(vec![bystander, other]);
            meet_bursts(&mut me, &mut squad, false);
            let partner = |u: &Player| u.skill.lunge.and_then(|l| l.met).map(|m| m.who);
            assert_eq!(partner(&me), met.then_some(his), "{what}");
            assert_eq!(partner(&squad.0[1]), met.then_some(mine), "{what}");
            assert!(squad.0[0].skill.lunge.is_none(), "{what}: the bystander's");
        }
    }

    /// #884, #885 (Reloaded's own): a death by one's own Self-Destruct whose lunge a hostile mutant's
    /// met is that mutant's kill; one that met nobody, a death by anything else (a teammate's cloud
    /// too) and a mutant shot dead with his bottle (no lunge) are left as the record says.
    #[test]
    fn a_self_destruct_that_met_anothers_is_the_others_kill() {
        let other = Who::Npc(2, 0);
        let lunge = |met| Some(Lunge { age: 0.7, burst: true, slot: false, met });
        let own = chatter::Cause { own_burst: OwnBurst::Own, ..Default::default() };
        let mut u = mutant();
        for l in [None, lunge(None)] {
            u.skill.lunge = l;
            let c = credit(&u, own);
            assert_eq!((c.by, c.slot, c.own_burst), (None, false, OwnBurst::Own));
        }
        u.skill.lunge = lunge(Some(Met { who: other, slot: true, apart: (0, 0.0) }));
        let c = credit(&u, own);
        assert_eq!((c.by, c.slot, c.own_burst), (Some(other), true, OwnBurst::Together));
        // his own cloud's (the record names him): the same
        let c = credit(&u, chatter::Cause { by: Some(u.who()), ..own });
        assert_eq!((c.by, c.own_burst), (Some(other), OwnBurst::Together));
        // a rocket of his own (no Self-Destruct): as it is
        let rocket = chatter::Cause { by: Some(u.who()), ..Default::default() };
        assert_eq!((credit(&u, rocket).by, credit(&u, rocket).own_burst), (Some(u.who()), OwnBurst::No));
        // a teammate's cloud (a cloud marks its owner's death alone): the teammate's kill, though his
        // lunge met a hostile's
        let mate = Who::Npc(3, 0);
        let cloud = chatter::Cause { by: Some(mate), ..Default::default() };
        assert_eq!((credit(&u, cloud).by, credit(&u, cloud).own_burst), (Some(mate), OwnBurst::No));
    }

    /// The campaign's Molotov Mutant types have the stamina update off (h_e78efbb2 false: the AI's stamina
    /// stays 100); the skill the character makes of them runs it anyway, on his own copy of the data
    /// (the type's stays the game's), and another skill's data is left as its type has it (#211).
    /// **The Mutant Horde's class's Self-Destruct is an instant kill** (demo-own, the product
    /// owner's request of 2026-12-17): its cloud is lethal (`SkillKind::lethal_blast`) for the
    /// class's own type (`mp_mutant_molotov`), and not for a campaign Molotov Mutant's type or a
    /// character given the skill (the game's 78 FLAME a second cloud); no other skill is lethal.
    #[test]
    fn the_mutant_hordes_class_bursts_with_an_instant_kill_cloud() {
        let mut u = mutant();
        let k = u.skill.kind.take().unwrap();
        assert!(!k.lethal_blast(&u), "another character's type (Player::new's) isn't the class");
        u.kind = bf_viewer::bf::character_class::MOLOTOV.type_key();
        assert!(k.lethal_blast(&u), "the Mutant Horde's Molotov Mutant class");
        // a campaign Molotov Mutant's type (e23's `molotov mutant`, 55 hp) keeps the game's cloud
        u.kind = bf_viewer::bf::hash::h("molotov mutant");
        assert!(!k.lethal_blast(&u));
        // and no other skill's is lethal
        let pound = skills::Skill::new(Some(&SkillData { skill_set: super::super::ground_pound::CSKILL_BOSS_SUPERMUTANT, cost: 6.0, recovery: 1.5, ..Default::default() }),
                                       &CombatSkills::default());
        u.kind = bf_viewer::bf::character_class::SUPERMUTANT.type_key();
        assert!(!pound.kind.as_ref().expect("the ground pound").lethal_blast(&u));
    }

    #[test]
    fn the_stamina_update_runs_whatever_the_campaign_type_says() {
        let campaign = SkillData { skill_set: CSKILL_MOLOTOV_MUTANT, max_stamina: 100.0, cost: MUTANT_COST, recovery: MUTANT_RECOVERY, stamina_update: false,
                                   ..Default::default() };
        let made = skills::Skill::new(Some(&campaign), &CombatSkills::default());
        assert!(made.data.as_ref().is_some_and(|d| d.stamina_update), "the Molotov Mutant's runs");
        assert!(!campaign.stamina_update, "the type's own data is untouched");
        let orbital = SkillData { skill_set: 9, ..campaign.clone() };
        assert!(!skills::Skill::new(Some(&orbital), &CombatSkills::default()).data.is_some_and(|d| d.stamina_update), "another skill keeps its type's");
    }

    /// Control passing to another member while he holds the bottle (`skills::control_left`) sends the
    /// press that puts it away, with a hostile in reach too: the step takes the press before the
    /// skill's update, whose lunge is asked of the toggle only after it (`asked` is set and used
    /// within one step), so the answer is the put-away and the AI never lunges or bursts. With the
    /// bottle away, or the member dead, nothing is sent.
    #[test]
    fn control_leaving_puts_the_bottle_away() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut u = mutant();
        let mut k = u.skill.kind.take().unwrap();
        run(&mut u, &mut k, &mut reserve);
        u.skill.foe = Some(Vec3::X);
        u.skill.kind = Some(k);
        skills::control_left(&mut u);
        assert!(std::mem::take(&mut u.skill.request), "the press is queued");
        let mut k = u.skill.kind.take().unwrap();
        assert_eq!(run(&mut u, &mut k, &mut reserve), Toggle::Now { overlay: false });
        assert!(!u.skill.on && !k.bottle() && !u.skill.fire && u.skill.self_damage.is_none(), "put away: no cloud, no damage");
        u.skill.kind = Some(k);
        skills::control_left(&mut u);
        assert!(!u.skill.request, "nothing in the hand: nothing sent");
        // a dead one holds nothing the death handler hasn't dealt with
        let mut v = mutant();
        let mut k = v.skill.kind.take().unwrap();
        run(&mut v, &mut k, &mut reserve);
        v.skill.kind = Some(k);
        v.dead = true;
        skills::control_left(&mut v);
        assert!(!v.skill.request);
    }
}
