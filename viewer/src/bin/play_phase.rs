//! The Phase (#206): the deathmatch Seers' teleport, CSKILL_PHASE 10 (the Seer Follower h_ec4569c4,
//! cost 12 and recovery 0.8; the Seer Priest h_1a552c2a, 16 and 1.07; the Shadoon h_f1dead6f, 25 and
//! 1.67; the squad deathmatch's h_16901a80, h_0126470f and h_fcc10a43). "The Seer fades out and comes
//! back at one of the level's start points." Read from default.xbe (the rows are in
//! viewer/docs/code-map/skills-and-stamina.md: the vtable 0x39c9a8, FUN_0013e980 to FUN_0013ec30) and
//! measured against the six takes in todo/206-phase (spec.md).
//!
//!  - **The class** (vtable 0x39c9a8, constructor FUN_0013e980): game-options' `<phase>` block
//!    (`PhaseSkill`): the move's moment (skill+0x24, 1 s), the fade-in (+0x2c, 1 s), the fade-out
//!    (+0x28, 1 s) and its length +0x30 = +0x24 + +0x2c, 2 s; the effect type (h_e6c5afd7, `seerez`)
//!    stays in the settings. Its name "Phase" (+0x4c, 0x13e970), the scope view's flag 1 (+0xa8,
//!    0x2d5e40: no scope frame), free to act always (+0x14, 0x213690), not an attack skill (+0x10c,
//!    0x20e200), the base's drain (+0xbc, 0x13c690: the cost x dt), no on or off of its own (+0x120 /
//!    +0x124, 0x50b40).
//!  - **The toggle** (FUN_0013ea00): on, nothing (a press while it's on returns 0; the dead's off is
//!    the death handler's in Reloaded, `step`). Off, the gate FUN_0013ea90 (`has_transition`, the overlay
//!    test as the Wrath's, and the stamina **over** the cost x the length, strict: the Priest's 32 is
//!    refused, take02 refused at 31.60, on at 34.07), then FUN_0013eb20: the pick (FUN_0013eca0,
//!    `free_spots`, `pick`), and only if it found a point the fade-out (the character fade, play_char_fade.rs),
//!    the effect at his place (FUN_0013ec30), the motion MT 38 (FUN_0012eab0) and the timer from 0;
//!    then the activate FUN_0010e470 (on, the type's empty start sound, the on line) and return 2,
//!    whose MT_TOGGLE_SPECIAL request the motion system refuses (the MT 38 request is pending,
//!    char+0x748 bit 3): `Toggle::Now`, so the shared `Toggle::Motion` doesn't play the Shadoon's
//!    MT 45 `get_back`. No point free: refused, nothing at all (take03).
//!  - **The pick** (FUN_0013eca0): the world's objects of type 14 whose vtable +0x3c says 1, the
//!    level's `<start-point>`s (`Arena::starts`, in the level's order; the direction points say 0x10),
//!    each free unless a character of the world's list (world+0x68: the dead too, the Seer himself too)
//!    has its node, the root (vtable +0x40's record +0x24..+0x2c: `missile::root_point`, a corpse's
//!    ragdoll root, `corpse_eater::body_point`), within 1.5 m across (d² < 2.25) and 3 m up or down of
//!    the point. The free ones in that order, one drawn by the game's LCG (the state x 0x19660d +
//!    0x3c6ef35f, mod the count: `draw`). The destination is the point's place with his own rotation:
//!    his facing is kept.
//!  - **The update** (FUN_0013ea50 -> FUN_0013ebc0, after the drain): while on, the frame whose
//!    timer crosses the move's moment moves him (the character's place call, vtable +0x50: his feet on
//!    the floor under the point, `triggers::on_ground`, the point being 1 m up; take01 h_091cc859 at
//!    y 26.954, feet 26.000) and runs FUN_0013eb70: MT 40 asked for (it cuts the start or the idle short
//!    and changes nothing in the stop), the fade from nothing back in over the fade-in, the effect at
//!    the new place; then the timer counts the frame and, at the length or past it, the skill goes off.
//!    So on for 2 s, draining the cost a second: the Priest 100 -> ~68 (take01 67.95), the Follower
//!    ~76, the Shadoon ~50.
//!  - **The chain** (the MOTIONs' own next-motions): MT 38 `teleport_start` -> MT 41 `teleport_idle`
//!    -> MT 40 `teleport_stop` -> the idle. Its clips are the special-use chain's of MT 38 in the type's
//!    motion set (`Loaded::special_clips`, play_special_use.rs `clips`): the Priest's 0.567 / 0.033 /
//!    1.333 s (in the stop by 0.6 s, before the move), the Follower's 0.933 / 0.2 / 0.933 (the idle at
//!    the move), the Shadoon's 1.4 / 0.2 / 0.8 (the start cut at the move). Laid over the whole body by
//!    play.rs's pose (`posed`), as the special use's are.
//!  - **The effect** (FUN_0013ec30): the settings' effect type made, its +0xe8's +0xc zeroed, placed at
//!    the character's node (the root, with his rotation) and run at user parameter 1 (FUN_0021c380),
//!    with no owner: placed, not attached. Its sound h_01e79e0c is in no multiplayer sound table, so a
//!    deathmatch Phase is silent (spec §3.9).
//!
//! **Reloaded's own** (the game's code doesn't settle them; spec §8):
//!  - while the chain plays the Seer stands where he is and holds fire: no move or turn from the stick,
//!    no dodge, jump or crouch, no aim or scope, no reload, switch, grenade or medkit (`holds_still`,
//!    `lets_act`, `holds_fire`, `bars_scope`, `hands_busy`). The teleport MOTIONs have transitions to MT
//!    40, MT_DIE0 and MT_JUMP_FALL only, so no walk or dodge can start from them, and they block
//!    overlays; whether the stick still turns him or a shot can leave isn't filmed;
//!  - the moment and the length are reached within `TIMER_EPS` (`reached`), where the game's tests
//!    are exact (0x13ebc0: the move when `timer < moment < timer + dt`, the off when `length <=
//!    timer`): at Reloaded's fixed frame times the exact sum lands on 1.0 and 2.0, and the f32 sum a
//!    hair either side of them, which put the move or the off a frame late (the off at 2.033 s and
//!    the Priest's stamina 67.47 where take01 shows 67.95);
//!  - the draws come from a copy of the game's LCG of the Phase's own (`DRAWS`), from 0 at each map's
//!    start (play.rs `setup`, `new_world`), so a Phase doesn't move the shots' (`GameRandom`) or the
//!    chatter's: the game's state is the one every random choice shares;
//!  - a character given the class by BF_TEST_GIVE_SKILL=10 plays its own set's MT 38 chain where its
//!    type has one loaded (Tex's is his Sentry disarm, `disarm_hi_*`, #145), else none: it fades and
//!    moves standing. The game would refuse a set with no MT 38 transition at the gate; `has_transition`
//!    doesn't read the set, so the hook's Phase runs on anyone.
//!
//! The extension is `skills::SkillKind`; the family's three dispatch points in play_effect_skills.rs
//! (`kind`, `own_type_skill`, `give_defaults`) give it to a type whose `<combat-skill>` has skill-set 10.
//! The character fade it drives is play_char_fade.rs's (drawn by play_stealth.rs `fade_bodies`).
//!
//! Test hooks: `BF_TEST_SQUAD_SLOT="0.3,me,h_1a552c2a"` (or h_ec4569c4, h_f1dead6f) on `BF_MAP=mp1`,
//! `BF_TEST_SKILL=<s>` for the presses, `BF_TEST_STAMINA`, an NPC Seer through `BF_TEST_NPC` and
//! `BF_TEST_NPC_SKILL`; **`BF_TEST_PHASE_POINT=<index|h_name>`** forces the pick to that start point
//! (its place in `Arena::starts`, 0-based, or its name) when it is free, as the xemu takes seeded the
//! game's LCG (a point that is held leaves the draw to choose); `BF_SKILL_LOG=1` logs the toggle, its
//! refusals, the pick, the move and, every frame of the Phase, the timer, the alpha, the feet, the
//! stamina and the chain's clip.

use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use super::char_fade::State as FadeState;
use super::effects::{EffectSpawn, EffectSpawns};
use super::skills::{free_to_act, Outside, SkillKind, Toggle};
use bf_viewer::bf::character::{CombatSkills, PhaseSkill};

/// The Phase's skill-set (CSKILL_PHASE, the name table 0x3bd814; the factory FUN_0012e590 makes it
/// with FUN_0013e980, vtable 0x39c9a8).
pub const CSKILL_PHASE: i64 = 10;
/// Its name (its vtable +0x4c, 0x13e970: `mov eax, 0xe0515390`): "Phase" in
/// common/stringtable/string-table-en.xml. The HUD shows it while the skill is on.
const NAME_PHASE: u32 = 0xE051_5390;
/// The Seer Priest's cost and recovery (`<combat-skill skill-set="10" h_105c13aa="16"
/// h_f2a2beb9="1.07">`, objecttypes-dm.xml's h_1a552c2a), which BF_TEST_GIVE_SKILL=10 gives by default
/// (play_effect_skills.rs `give_defaults`).
pub const PRIEST_COST: f32 = 16.0;
pub const PRIEST_RECOVERY: f32 = 1.07;
/// A start point is held by a character whose node is within this, squared, across the ground's plane
/// (FUN_0013eca0: `dx² + dz² < 2.25`, 1.5 m), ...
const HELD_ACROSS_SQ: f32 = 2.25;
/// ... and within this up or down (`|dy| < 3.0`).
const HELD_UP: f32 = 3.0;
/// The scope view's flags (vtable +0xa8, 0x2d5e40: `mov eax, 1`): bit 0, no scope frame.
const SCOPE_VIEW: u32 = 1;
/// How close the summed timer must come to the move's moment or the length to have reached it
/// (`reached`): Reloaded's own, far under a frame (the module notes).
const TIMER_EPS: f32 = 1e-4;
/// The game's LCG step (the state at 0x46cfd8, x 0x19660d + 0x3c6ef35f: FUN_0013eca0's draw at
/// 0x13ee1c, the shots' and the chatter's step).
const LCG_MUL: u32 = 0x0019_660D;
const LCG_ADD: u32 = 0x3C6E_F35F;

/// The Phase's copy of the game's random state (the module notes: Reloaded's own copy, so its draws
/// leave the shots' and the chatter's alone). From 0 at each map's start (`new_world`).
static DRAWS: AtomicU32 = AtomicU32::new(0);

/// A new world (play.rs `setup`): the Phase's draws start from 0 again, as the chatter's copy does.
pub fn new_world() {
    DRAWS.store(0, Ordering::Relaxed);
}

/// Whether the timer `t` has reached `mark` (the module notes: within `TIMER_EPS`).
fn reached(t: f32, mark: f32) -> bool {
    t >= mark - TIMER_EPS
}

/// The LCG's next state after `s`.
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(LCG_MUL).wrapping_add(LCG_ADD)
}

/// A draw among `n` (FUN_0013eca0 at 0x13ee1c: the state stepped, then mod the count), from the
/// Phase's own state (only the skills' frame draws: a load and a store).
fn draw(n: usize) -> usize {
    let next = lcg(DRAWS.load(Ordering::Relaxed));
    DRAWS.store(next, Ordering::Relaxed);
    (next % n.max(1) as u32) as usize
}

/// A start point the pick may take: its place in `Arena::starts` (the level's order), its position
/// and its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// its index in `Arena::starts` / `start_names`
    pub index: usize,
    /// the point's own position (1 m over the floor on mp1)
    pub at: Vec3,
    /// its name (`start_names`)
    pub name: u32,
}

/// Whether a character whose node is at `node` holds the start point at `point` (FUN_0013eca0's test:
/// within 1.5 m across, d² < 2.25, and 3 m up or down).
fn held(point: Vec3, node: Vec3) -> bool {
    let (dx, dz) = (node.x - point.x, node.z - point.z);
    dx * dx + dz * dz < HELD_ACROSS_SQ && (point.y - node.y).abs() < HELD_UP
}

/// The start points no character holds, in the level's order (FUN_0013eca0's list): `starts` and
/// `names` the arena's, `nodes` every character's node in the world.
fn free_spots(starts: &[(Vec3, f32)], names: &[u32], nodes: &[Vec3]) -> Vec<Spot> {
    starts.iter().enumerate().filter(|(_, (at, _))| !nodes.iter().any(|&n| held(*at, n)))
        .map(|(index, &(at, _))| Spot { index, at, name: names.get(index).copied().unwrap_or(0) }).collect()
}

/// BF_TEST_PHASE_POINT's start point: its index in `Arena::starts` or its name (`h_xxxxxxxx`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Forced {
    Index(usize),
    Name(u32),
}

/// BF_TEST_PHASE_POINT's value read (`<index>` or `h_<hex>`); None without one.
fn forced() -> Option<Forced> {
    let v = std::env::var("BF_TEST_PHASE_POINT").ok()?;
    let v = v.trim();
    match v.strip_prefix("h_") {
        Some(hex) => u32::from_str_radix(hex, 16).ok().map(Forced::Name),
        None => v.parse::<usize>().ok().map(Forced::Index),
    }
}

/// The pick among `free` (FUN_0013eca0): the forced point when the hook names a free one, else one
/// drawn; with how it was found, for the log. None with no point free.
fn pick(free: &[Spot], force: Option<Forced>) -> Option<(Spot, String)> {
    if free.is_empty() {
        return None;
    }
    let wanted = force.and_then(|f| free.iter().find(|s| match f {
        Forced::Index(i) => s.index == i,
        Forced::Name(n) => s.name == n,
    }));
    if let Some(s) = wanted {
        return Some((*s, format!("BF_TEST_PHASE_POINT's, free among {}", free.len())));
    }
    let i = draw(free.len());
    let held = if force.is_some() { " (BF_TEST_PHASE_POINT's point isn't free)" } else { "" };
    Some((free[i], format!("drawn: {} of the {} free{held}", i, free.len())))
}

/// The Phase of a skill-set 10 `<combat-skill>`'s character, with game-options' `<phase>` block
/// (FUN_0013e980): play_effect_skills.rs `kind`'s arm for the class.
pub fn kind(settings: &CombatSkills) -> Box<dyn SkillKind> {
    Box::new(Phase { s: settings.phase, timer: 0.0, to: None, chain: None, ended: false })
}

/// Whether `u` has the Phase (its skill's data's set).
fn has_phase(u: &Player) -> bool {
    u.skill.data.as_ref().is_some_and(|d| d.skill_set == CSKILL_PHASE)
}

/// Whether `u`'s body can be faded by the Phase (play_stealth.rs `fades`: its copies made for it, an
/// NPC Seer's too).
pub fn fades(u: &Player) -> bool {
    has_phase(u)
}

/// Whether `u`'s current motion has a motion type 38 transition, which the gate asks of its MOTION
/// (FUN_0013ea90: the MOTION's MT 38 transition, +0x4c4; none, and it refuses). In the three Seers' sets
/// the idles (19), the walk and run (47, 34: their `lev`), the side and back steps, the crouch idle (6:
/// the Shadoon's `idle_cautious`), the Shadoon's walks (7) and the dashes (8) have one; the
/// stand-to-crouch and back (46), the jumps, dodges, the slide, the stun, the knock-down, the deaths and
/// the teleport MOTIONs themselves have none. Reloaded's states: standing or kneeling, not sliding, no
/// hit reaction playing, no grenade in the hand (the Wrath's reading of the throw, play_wrath.rs
/// `has_transition`).
fn has_transition(u: &Player) -> bool {
    matches!(u.action, Action::None | Action::Crouched) && !u.slide_on && !enemies::reaction_playing(u)
        && u.throwing.is_none() && u.charge <= 0.0 && u.pending_release.is_none()
}

/// The chain under way: the stance its clips are of (fixed at its start), the clip's slot (0
/// `teleport_start`, 1 `teleport_idle`, 2 `teleport_stop`) and the seconds into it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chain {
    stance: usize,
    slot: usize,
    time: f32,
}

/// The chain's clip names, for the log.
const CLIPS: [&str; 3] = ["teleport_start", "teleport_idle", "teleport_stop"];

/// The chain `dt` s on, its clips `lengths` s long (0 for a clip the model hasn't: skipped): each clip
/// runs into its next-motion, the stop into the idle, which ends the chain (None).
fn advance(chain: Chain, dt: f32, lengths: [f32; 3]) -> Option<Chain> {
    let mut c = chain;
    c.time += dt;
    loop {
        let len = lengths[c.slot];
        if c.time < len {
            return Some(c);
        }
        c.time -= len;
        if c.slot == 2 {
            return None;
        }
        c.slot += 1;
    }
}

/// The lengths of `u`'s chain clips of stance `stance` (`Loaded::special_clips`, MT 38's variant); 0 for
/// a clip it hasn't.
fn lengths(u: &Player, stance: usize) -> [f32; 3] {
    let Some(l) = u.loaded.as_ref() else { return [0.0; 3] };
    [0, 1, 2].map(|slot| l.special_clips[special_use::VARIANT_B][stance][slot].as_ref().map_or(0.0, |c| c.duration))
}

/// The Phase (vtable 0x39c9a8, constructor FUN_0013e980): see the module notes.
struct Phase {
    /// game-options' block, as the constructor copies it (the moment, the fades; the effect type)
    s: PhaseSkill,
    /// the timer (skill+0x20): 0 at the press, counted up while on
    timer: f32,
    /// where he goes (skill+0x34, FUN_0013eca0's point), until the move
    to: Option<Spot>,
    /// the teleport chain playing (the motion system's, so it runs on after the off until its stop ends)
    chain: Option<Chain>,
    /// the timer has reached the length: the toggle's next answer is the off (FUN_0010e3e0 in
    /// FUN_0013ebc0, the update's command in Reloaded, as the Wrath's)
    ended: bool,
}

impl Phase {
    /// A refused toggle, with its reason in the log.
    fn refused(u: &Player, out: &Outside, why: &str) -> Toggle {
        if out.log {
            println!("t={:.2} {}: phase refused: {why}", u.sim_time, unit_name(u));
        }
        Toggle::Refused
    }

    /// The chain's start (MT 38, FUN_0012eab0(1) in FUN_0013eb20): the held weapon's stance, or the
    /// other one when the type has no clip of that stance (the Seers' clips are `Sc_w1_` alone: the
    /// game's lookup isn't traced past that, Reloaded's choice). None without any clip.
    fn start_chain(u: &Player) -> Option<Chain> {
        let l = u.loaded.as_ref()?;
        let own = stance_of(l, u.weapon);
        let stance = [own, 1 - own.min(1)].into_iter().find(|&s| lengths(u, s)[0] > 0.0)?;
        Some(Chain { stance, slot: 0, time: 0.0 })
    }

    /// The move (FUN_0013ebc0's place call, then FUN_0013eb70): his feet on the floor under the point
    /// (the place call's ray, `triggers::on_ground`), his facing kept, standing (no fall: take01 on the
    /// floor by the next row), the controlled character's camera cut to him there (take01 video 3.767);
    /// MT 40 asked for; the fade from nothing back in; the effect at his new place.
    fn arrive(&mut self, u: &mut Player, log: bool) {
        let Some(to) = self.to.take() else { return };
        let from = u.position + Vec3::Y * (GROUND + u.height);
        let feet = triggers::on_ground(to.at, world::Mover::of(u.controlled));
        u.position = feet - Vec3::Y * GROUND;
        u.prev_xz = feet.xz();
        u.fall_from = feet.y;
        u.height = 0.0;
        u.vy = 0.0;
        u.air_velocity = Vec3::ZERO;
        u.last_velocity = Vec3::ZERO;
        u.was_air = false;
        u.slide_vel = Vec3::ZERO;
        u.slide_amount = 0.0;
        if u.action.airborne() {
            u.action = Action::None;
        }
        u.rig.cut = true;
        // MT 40 (FUN_0012eab0(1)): the start's and the idle's transition to the stop cuts them; the
        // stop has none, so one playing goes on
        let mut chain = "no chain".to_string();
        if let Some(c) = self.chain.as_mut() {
            chain = if c.slot < 2 {
                let was = CLIPS[c.slot];
                (c.slot, c.time) = (2, 0.0);
                format!("{was} cut to teleport_stop")
            } else {
                format!("teleport_stop playing already ({:.2} s in)", c.time)
            };
        }
        u.fade.fade_in_from_nothing(self.s.fade_in);
        u.skill.rez.push((missile::root_point(u), u.yaw));
        if log {
            println!("t={:.2} {}: phase moves him to h_{:08x} (start point {}) at {:.2} m: feet {feet:.2} (the point's y {:.2}), facing kept {:.0} deg; MT 40 asked for: {chain}; fading in over {} s; the effect h_{:08x} there",
                     u.sim_time, unit_name(u), to.name, to.index, from.distance(feet), to.at.y, u.yaw.to_degrees(), self.s.fade_in, self.s.effect);
        }
    }
}

impl SkillKind for Phase {
    fn name(&self) -> u32 {
        NAME_PHASE
    }

    /// FUN_0013ea00. On: nothing (returns 0), but for the end of the timer, which the update has found
    /// and asks the command for (`Toggle::Now`: the off). Off: the gate (FUN_0013ea90), the pick
    /// (FUN_0013eca0) and the start (FUN_0013eb20), then the activate and return 2 (`Toggle::Now`, the
    /// module notes: the MT 45 the return asks for is refused in the game).
    fn toggle(&mut self, u: &mut Player, out: &mut Outside) -> Toggle {
        if u.skill.on {
            if self.ended {
                self.ended = false;
                return Toggle::Now { overlay: false };
            }
            return Self::refused(u, out, "on already");
        }
        if !has_transition(u) {
            return Self::refused(u, out, "no motion type 38 transition from his motion");
        }
        // (the overlay test, 0x13eaf0-0x13eb05, as the Wrath's: Reloaded's whole free-to-act test,
        // play_wrath.rs's notes say why)
        if !free_to_act(u) {
            return Self::refused(u, out, "busy");
        }
        // stamina over the cost x the length (0x13eb0b: `fcomp`, strict)
        let cost = u.skill.data.as_ref().map_or(f32::MAX, |d| d.cost);
        let needs = cost * self.s.length();
        if u.stamina <= needs {
            return Self::refused(u, out, &format!("stamina {:.2} not over {cost} x {} = {needs}", u.stamina, self.s.length()));
        }
        let Some((to, how)) = pick(&u.skill.free_starts, forced()) else {
            return Self::refused(u, out, "no start point free (a character within 1.5 m across and 3 m up or down of each)");
        };
        self.to = Some(to);
        u.fade.fade_out(self.s.fade_out);
        u.skill.rez.push((missile::root_point(u), u.yaw));
        self.chain = Self::start_chain(u);
        // (the chain's motion stands a kneeling Seer up: its next-motions end in the standing idle; and an
        // NPC's drive stops for it, `holds_still`)
        u.crouch_wanted = false;
        enemies::hold(u);
        self.timer = 0.0;
        self.ended = false;
        if out.log {
            let lens = self.chain.map(|c| lengths(u, c.stance));
            println!("t={:.2} {}: phase at stamina {:.2} (over {needs}): to h_{:08x}, start point {} at {:.2} ({how}); fading out over {} s, the effect h_{:08x} at his place, {}",
                     u.sim_time, unit_name(u), u.stamina, to.name, to.index, to.at, self.s.fade_out, self.s.effect,
                     match (self.chain, lens) {
                         (Some(c), Some(l)) => format!("the chain (stance w{}) teleport_start {:.3} s, teleport_idle {:.3}, teleport_stop {:.3}", c.stance + 1, l[0], l[1], l[2]),
                         _ => "no chain (the type has no teleport clips)".to_string(),
                     });
        }
        Toggle::Now { overlay: false }
    }

    /// FUN_0013ea50 every frame (FUN_0010e500 after it, the base's, holds the HUD's name: the shared
    /// HUD does that while it's on): while on, FUN_0013ebc0 (the move on the frame the timer reaches
    /// the moment; the timer counted; the off at the length). The chain's clock runs on or off.
    fn update(&mut self, u: &mut Player, dt: f32) -> bool {
        let log = std::env::var("BF_SKILL_LOG").is_ok();
        if let Some(c) = self.chain {
            self.chain = advance(c, dt, lengths(u, c.stance));
            if log && self.chain.map(|n| n.slot) != Some(c.slot) {
                println!("t={:.2} {}: phase chain: {} over, {}", u.sim_time, unit_name(u), CLIPS[c.slot],
                         self.chain.map_or("the idle".to_string(), |n| format!("{} from {:.2} s", CLIPS[n.slot], n.time)));
            }
        }
        if !u.skill.on {
            return false;
        }
        // (the frame that reaches the moment, `reached`: the module notes)
        if !reached(self.timer, self.s.move_at) && reached(self.timer + dt, self.s.move_at) {
            self.arrive(u, log);
        }
        self.timer += dt;
        if log {
            let feet = u.position + Vec3::Y * (GROUND + u.height);
            let fade = match u.fade.state {
                FadeState::In => "fading in",
                FadeState::Out => "fading out",
                FadeState::Shown => "shown",
                FadeState::Gone => "gone",
            };
            println!("t={:.2} {}: phase timer {:.3}, alpha {:.3} ({fade}), feet {feet:.2}, stamina {:.2}, {}", u.sim_time, unit_name(u), self.timer,
                     u.fade.alpha(), u.stamina, self.chain.map_or("no chain clip".to_string(), |c| format!("{} {:.2} s", CLIPS[c.slot], c.time)));
        }
        if reached(self.timer, self.s.length()) {
            self.ended = true;
            return true;
        }
        false
    }

    /// The off (FUN_0010e3e0; the class's own +0x124 does nothing): the timer's end, or the death's,
    /// which leaves the fade as it is (play_char_fade.rs) and ends the chain with the body.
    fn off(&mut self, u: &mut Player) {
        self.ended = false;
        if u.dead {
            self.chain = None;
            self.to = None;
        }
    }

    /// Dead with the skill off (+0x70): the chain goes with the body.
    fn died(&mut self, _u: &mut Player) {
        self.chain = None;
    }

    /// (+0x14, 0x213690, free to act always; Reloaded holds his hands while the chain plays: the
    /// teleport MOTIONs block overlays, the module notes)
    fn lets_act(&self, _u: &Player) -> bool {
        self.chain.is_none()
    }

    /// (+0x108, the base's 0x20e200; Reloaded's: an AI Seer holds fire while the chain plays)
    fn holds_fire(&self, _u: &Player) -> bool {
        self.chain.is_some()
    }

    /// (Reloaded's: no scope while the chain plays, whose MOTIONs don't aim)
    fn bars_scope(&self, _u: &Player) -> bool {
        self.chain.is_some()
    }

    /// (vtable +0xa8, 0x2d5e40: 1, no scope frame)
    fn scope_view(&self) -> u32 {
        SCOPE_VIEW
    }

    /// He stands where he is while the chain plays (`skills::holds_still`): the teleport MOTIONs have no
    /// transition to a walk, a dodge or a jump (the module notes).
    fn holds_still(&self) -> bool {
        self.chain.is_some()
    }

    /// The chain's clip under way: MT 38's variant in `Loaded::special_clips`, its stance, its slot and
    /// the seconds into it (`posed`).
    fn motion_chain(&self) -> Option<(usize, usize, usize, f32)> {
        self.chain.map(|c| (special_use::VARIANT_B, c.stance, c.slot, c.time))
    }
}

/// The chain's clip `p` is posed with now (play.rs `step_player`, laid over the whole body with its root
/// as the special use's chain is, `SkillKind::motion_chain`), the seconds into it and its blend: the
/// start fades in from the stance over its MOTION's 0.2 s transition (FADE), the idle and the stop join
/// where the clip before ended (their transitions are 0), and the stop fades out to the idle (FADE, the
/// special use's end's).
pub fn posed<'a>(p: &Player, l: &'a Loaded) -> Option<(&'a OverlayClip, f32, (f32, f32))> {
    let (variant, stance, slot, t) = p.skill.motion_chain()?;
    let c = l.special_clips[variant][stance][slot].as_ref()?;
    let blend = match slot {
        0 => (FADE, 0.0),
        1 => (0.0, 0.0),
        _ => (0.0, FADE),
    };
    Some((c, t, blend))
}

/// Whether `p`'s skill holds the whole body in its chain now: the gun isn't aimed (play.rs `step_player`)
/// and the first-person body view's arms leave the clip alone, as for a special use.
pub fn holds(p: &Player) -> bool {
    p.skill.motion_chain().is_some()
}

/// The systems: `hands_busy` after the controls and the hooks that fire or aim, before the characters'
/// step; `watch_points` twice, once after the player's spawn and before the controls (for the toggles
/// `skills::send` makes before the skills' frame: `BF_TEST_NPC_SKILL` in the skills' input, the AI's
/// goals in the characters' step, which would otherwise read the last frame's points, or none on a
/// character's first frame) and once after the step (the characters are where the step left them),
/// before the skills' frame, whose toggle reads the points; `show_rez` after the skills' frame (whose
/// toggle and update ask for the effects), before the effects start, as play_effect_skills.rs's
/// `fire_effects`. None is an `OnEnter` system (play_corpse_eater.rs's notes): the draws start over in
/// play.rs `setup`.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (hands_busy.after(read_input).after(squad_control).after(ammo::test_trigger).before(update_player),
                             watch_points.after(spawn_player).before(read_input),
                             watch_points.after(update_player).before(skills::update_skills),
                             show_rez.after(skills::update_skills).before(super::scenery::SceneryStep))
        .run_if(in_state(AppState::Playing)));
}

/// While the controlled character's chain plays his hands are held: no fire and no aim (the module
/// notes). Before his step, after every control and hook that sets either.
fn hands_busy(mut player: ResMut<Player>) {
    if holds(&player) {
        player.fire = false;
        player.aim = false;
    }
}

/// The free start points for each character with the Phase, into `Skill::free_starts` for its toggle
/// (FUN_0013eca0's test over the world's characters: the dead too, the Seer himself too, each at its
/// node: `corpse_eater::body_point`). Nothing for a map with no one who has the skill.
fn watch_points(mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    if !has_phase(&player) && !squad.0.iter().any(has_phase) {
        return;
    }
    let free = match world::arena() {
        Some(a) => {
            let nodes: Vec<Vec3> = std::iter::once(&*player).chain(squad.0.iter())
                .filter(|u| !u.absent && !u.stand_in && !u.vaporised && u.loaded.is_some())
                .map(corpse_eater::body_point).collect();
            free_spots(&a.starts, &a.start_names, &nodes)
        }
        None => vec![],
    };
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| has_phase(u)) {
        u.skill.free_starts = free.clone();
    }
}

/// The effects the Phase asked for this frame (`Skill::rez`: its press's old place and its move's new
/// one), started as FUN_0013ec30 makes them: the settings' effect type at the character's node with its
/// rotation, user parameter 1, owned by nobody.
fn show_rez(mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, mut spawns: ResMut<EffectSpawns>) {
    let effect = game.0.combat_skills.phase.effect;
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        for (at, yaw) in std::mem::take(&mut u.skill.rez) {
            if effect != 0 {
                spawns.0.push(EffectSpawn { rotation: Quat::from_rotation_y(yaw), user: 1.0, ..EffectSpawn::new(effect, at) });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::SkillData;

    /// The Seer Follower's and the Shadoon's cost and recovery (objecttypes-dm.xml h_ec4569c4 and
    /// h_f1dead6f).
    const FOLLOWER: (f32, f32) = (12.0, 0.8);
    const SHADOON: (f32, f32) = (25.0, 1.67);

    /// A Seer as Reloaded makes him with the skill: his type's cost and recovery, max-stamina 100, one
    /// free start point 10 m off at mp1's h_091cc859.
    fn seer(cost: f32, recovery: f32) -> Player {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: CSKILL_PHASE, max_stamina: 100.0, cost, recovery, stamina_update: true, ..Default::default() }),
                                     &CombatSkills::default());
        u.max_stamina = 100.0;
        u.stamina = 100.0;
        u.skill.free_starts = vec![Spot { index: 10, at: Vec3::new(-47.515, 26.954, -10.126), name: 0x091C_C859 }];
        u
    }

    /// FUN_0013ea90's stamina gate: over the cost x the length (2 s), strict: the Priest's 32 refused
    /// (take02 refused at 31.60, on at 34.07), the Follower's 24, the Shadoon's 50; just over passes.
    #[test]
    fn the_gate_is_over_twice_the_cost() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        for (cost, recovery) in [(PRIEST_COST, PRIEST_RECOVERY), FOLLOWER, SHADOON] {
            let mut u = seer(cost, recovery);
            let mut k = u.skill.kind.take().unwrap();
            u.stamina = 2.0 * cost;
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused, "{cost}");
            assert!(u.fade.whole() && u.skill.rez.is_empty(), "a refusal shows nothing");
            u.stamina = 2.0 * cost + 0.1;
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false }, "{cost}");
            assert_eq!((u.fade.state, u.skill.rez.len()), (FadeState::Out, 1), "the fade-out and the effect at his place");
        }
    }

    /// No start point free: refused with nothing done (take03); a press while on does nothing; the
    /// name and the scope view are the class's.
    #[test]
    fn no_point_free_is_refused() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        let mut u = seer(PRIEST_COST, PRIEST_RECOVERY);
        u.skill.free_starts.clear();
        let mut k = u.skill.kind.take().unwrap();
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        assert!(u.fade.whole() && u.skill.rez.is_empty() && k.motion_chain().is_none());
        let mut u = seer(PRIEST_COST, PRIEST_RECOVERY);
        let mut k = u.skill.kind.take().unwrap();
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false });
        u.skill.on = true;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused, "a press while on");
        assert_eq!((k.name(), k.scope_view(), k.attack_skill()), (0xE051_5390, 1, false));
    }

    /// FUN_0013eca0's test: a character within 1.5 m across (d² < 2.25) and 3 m up or down holds a
    /// point; 1.6 m across or 3.1 m up doesn't. The free ones keep the level's order.
    #[test]
    fn a_point_is_held_within_one_and_a_half_metres() {
        let p = Vec3::new(4.0, 20.884, 24.0);
        assert!(held(p, p + Vec3::new(1.49, 0.0, 0.0)));
        assert!(held(p, p + Vec3::new(1.0, -2.9, 1.0)));
        assert!(!held(p, p + Vec3::new(1.6, 0.0, 0.0)));
        assert!(!held(p, p + Vec3::new(0.0, 3.1, 0.0)));
        assert!(!held(p, p + Vec3::new(1.07, 0.0, 1.07)), "1.513 m across");
        let starts = [(Vec3::ZERO, 0.0), (Vec3::new(10.0, 0.0, 0.0), 0.0), (Vec3::new(20.0, 0.0, 0.0), 0.0)];
        let free = free_spots(&starts, &[1, 2, 3], &[Vec3::new(10.5, 1.0, 0.0)]);
        assert_eq!(free.iter().map(|s| (s.index, s.name)).collect::<Vec<_>>(), vec![(0, 1), (2, 3)]);
    }

    /// The draw is the game's LCG step mod the count: from the state 0, 0x3c6ef35f, so 15 of 16 and 13
    /// of 15; the forced point is taken when it is free, by index or name.
    #[test]
    fn the_pick_is_the_lcg_mod_the_count() {
        assert_eq!(lcg(0), 0x3C6E_F35F);
        assert_eq!((lcg(0) % 16, lcg(0) % 15), (15, 13));
        let free: Vec<Spot> = (0..4).map(|i| Spot { index: i * 2, at: Vec3::ZERO, name: 0x100 + i as u32 }).collect();
        assert_eq!(pick(&free, Some(Forced::Index(4))).map(|p| p.0.index), Some(4));
        assert_eq!(pick(&free, Some(Forced::Name(0x103))).map(|p| p.0.index), Some(6));
        assert!(pick(&free, Some(Forced::Index(3))).is_some_and(|p| free.contains(&p.0)), "a held point leaves it to the draw");
        assert!(pick(&[], None).is_none());
    }

    /// The timer: the move on the frame it reaches 1 s (at 30 and at 15 frames a second, where the
    /// summed frame time can land on 1.0 exactly), the fade-in from nothing there, the off asked for at
    /// 2 s; his feet at the point's x and z (no arena here: at its height), his facing kept.
    #[test]
    fn it_moves_at_one_second_and_ends_at_two() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        for hz in [30.0f32, 15.0, 60.0] {
            let dt = 1.0 / hz;
            let mut u = seer(PRIEST_COST, PRIEST_RECOVERY);
            u.yaw = 1.2;
            let mut k = u.skill.kind.take().unwrap();
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false });
            u.skill.on = true;
            let (mut frames, mut moved_at) = (0, None);
            loop {
                frames += 1;
                u.fade.step(dt);
                let ended = k.update(&mut u, dt);
                if moved_at.is_none() && (u.position.x - -47.515).abs() < 1e-3 {
                    moved_at = Some(frames);
                    assert_eq!((u.fade.state, u.fade.alpha), (FadeState::In, 0.0), "drawn at 0 in the move's frame");
                    assert_eq!(u.skill.rez.len(), 2, "the effect at the new place");
                }
                if ended {
                    break;
                }
                assert!(frames < 1000);
            }
            assert_eq!(moved_at, Some(hz as i32), "{hz} Hz: the move in the frame the timer reaches 1 s");
            assert_eq!(frames, 2 * hz as i32, "{hz} Hz: off in the frame the timer reaches 2 s");
            let feet = u.position + Vec3::Y * (GROUND + u.height);
            assert!((feet - Vec3::new(-47.515, 26.954, -10.126)).length() < 1e-3 && u.yaw == 1.2);
            assert!(u.fade.alpha() > 0.9, "faded back in by the off");
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false }, "the end's command switches it off");
        }
    }

    /// The chain's clips by the Seers' lengths (BF_ANIM_PROBE, spec §2): each runs into the next and the
    /// stop ends it; the Priest is in his stop by 0.6 s, before the move.
    #[test]
    fn the_chain_runs_start_idle_stop() {
        let priest = [0.567, 0.033, 1.333];
        let start = Chain { stance: 0, slot: 0, time: 0.0 };
        let at = |t: f32, lengths: [f32; 3]| {
            let mut c = Some(start);
            let mut s = 0.0;
            while s + 1e-6 < t {
                c = c.and_then(|c| advance(c, 1.0 / 30.0, lengths));
                s += 1.0 / 30.0;
            }
            c.map(|c| c.slot)
        };
        assert_eq!(at(0.5, priest), Some(0));
        assert_eq!(at(0.7, priest), Some(2));
        assert_eq!(at(1.95, priest), None, "the idle after the stop");
        // (a clip the model hasn't is skipped)
        assert_eq!(advance(start, 0.1, [0.0, 0.0, 0.5]).map(|c| (c.slot, (c.time * 10.0).round())), Some((2, 1.0)));
        assert_eq!(advance(start, 0.1, [0.0; 3]), None);
    }
}
