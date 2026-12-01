//! The goals that send a skill's toggle command (#374; viewer/docs/skills/npc-skills.md, "The AI's
//! use"): GOAL_ATTACK_MOLOTOV (114) and GOAL_ATTACK_SM_GROUNDSHAKE (116). These are the only senders of
//! CT_TOGGLE_SPECIAL among the personalities' goals but the Squad Command menu's Toggle Ability
//! (GOAL_TOGGLE_COMBAT_SKILL, play_orders.rs): the Molotov Mutant's personality h_f082a809 maps
//! EVT_ENEMY_SEEN to 114, the Supermutant's h_08cf55a2 EVT_TGT_TOO_CLOSE to 116 (todo/npc-skills/answer.md
//! §5, todo/132-mutants/leads.md §2.1, §4.1, §6.1). The Shadoon's 117 is the same function as 116 but needs
//! the Shadoon's skill class (BOSS_SHADOON 18), which the demo doesn't have. The functions cited are in
//! viewer/docs/code-map/: the goals, the route walk, the move and the target in ai.md; the steering
//! FUN_000255d0 in characters-and-motion.md; the object handle FUN_000120f0 in other.md; the boss base's
//! toggle and event handler and the skill methods in skills-and-stamina.md; the chatter gate FUN_00140a60
//! in sound.md.
//!
//!  - **GOAL_ATTACK_MOLOTOV** (114; start 0x37070, run FUN_000370b0, the goal holder's +0x5d8 / +0x5e0):
//!    the attack goal of the Molotov Mutant. Its start sets the step (holder+0x4a8) to 1, runs GOAL_PURSUE's
//!    start (0x2c630, the vtable's +0x98: a route to its target's own point, refused when the target is
//!    outside the home leash, FUN_00023630) and arms two 3 s timers. Its run, **while the step is 1**: needs a
//!    target (none fails the goal), walks the route (FUN_00026d80), and with no route left, or when the
//!    3 s timer is out, starts again (the route planned afresh, the timer set to 3 s); steers (FUN_000255d0) and
//!    moves at **mode 4, the dash**, firing nothing (it never calls the attack check FUN_00024f80); then
//!    with the squared distance between the two characters' position records (vtable +0x40) over 25 it
//!    shouts (chatter f937e583 from 5 to 20 m: not said here, the chatter gate refused every call of the one
//!    run that logged it, todo/132-mutants notes) and goes on; **at 25 or under (5 m)** with the skill off it
//!    sends CT_TOGGLE_SPECIAL (8, 0) and the step goes up to 2, returning whether the skill is now on (FUN_00023c80):
//!    a refusal fails the goal, which the goal machine draws again (EVT_ENEMY_SEEN), so the toggle is sent again
//!    on the next frame's run. **From step 2** the run returns 1 and does nothing more: the character is held
//!    by the lunge's motion and the goal never ends, the burst killing it (`play_molotov_mutant.rs`). **A
//!    lunge cut short** (a knock-down or a hit reaction before the burst: the demo's guess, the game's step 2
//!    would hang for good) leaves the skill off with the bottle still in the hand (`lunge_cut`): the goal
//!    starts again, the run-up if the target is over 5 m off and the toggle once it is within and standing. A step
//!    for a goal that had a start refused (no route): the draw's next goals, ATTACK 7 and IDLE 1, weigh 0; the
//!    demo stands and fires as it did before.
//!  - **GOAL_ATTACK_SM_GROUNDSHAKE** (116; start 0x37440, run 0x374b0): the Supermutant's EVT_TGT_TOO_CLOSE
//!    goal (priority 20.17, the entry `116 : 1, ATTACK_FALLBACK 107 : 0`). Its start **refuses while the
//!    skill is on**; else it sends CT_TOGGLE_SPECIAL and succeeds if the skill is then on (the pound
//!    clip's MT 45 motion, `Toggle::Motion`). A start that refuses is struck out and the draw made again,
//!    which comes to ATTACK_FALLBACK (weight 0): the Supermutant backs off a target too close that it can't
//!    pound at (take03: the fallbacks at 10.2, 14.2 and 42.2 s, between pounds). Its run is busy (1) while the
//!    skill is on and done (2) once it is off, switched off by the clip's own end event (ead033a3), or at the
//!    cut for a clip a knock-down or a hit reaction cut short (`SkillKind::cut`, the demo's guess). The
//!    event stays queued while the goal runs, as the fallback's does (`fallback::State::queued`), so a
//!    target that stays within 3 m is pounded again only once the clip is over: every 3.07 s in the demo,
//!    which is the game's rule (the sense step's 1.5 s re-arm restarts while the event is queued, posted or
//!    not: play_fallback.rs `post`; take03's and take14's cadence, 3.0-3.1 s). Take04's 2.0-2.2 s is e23's
//!    scripted GUTTERBALL (115) interleave, not this cycle (npc-skills.md, "Not done"). When the goal pops
//!    the event is drawn again at once and the pound refused (its toggle needs a MOTION with a transition 45):
//!    ATTACK_FALLBACK next, which walks away where a link walk exists, else the event is dropped
//!    (play_fallback.rs `run`).
//!
//! The pound and the lunge themselves, and what they do, are `play_ground_pound.rs`' and
//! `play_molotov_mutant.rs`'; the event path that carries the clips' events to them is
//! play_skills.rs's (`deliver`).
//!
//! Test hooks: BF_BRAIN_LOG=1 (the goal's start, its route, the toggle sent, its refusal and the pound's
//! start and end), BF_SKILL_LOG=1 (the toggle, the clip and its events), BF_GOAL_WATCH=<s> (the goal reads
//! ATTACK_MOLOTOV or ATTACK_SM_GROUNDSHAKE). `BF_TEST_NPC="0.5,molotov mutant@e23,enemy,fight,0,-25"` is
//! the Molotov Mutant's run at the player; `BF_TEST_NPC="0.5,h_f6a80c0e,enemy,fight,0,-3"` the pounding
//! Supermutant of e23 (its placement's personality h_08cf55a2); `BF_TEST_NPC_SKILL=<n|all>,<s>[,<s>...]`
//! sends the toggle without a goal, and `BF_TEST_NPC_KNOCK=<n|all>,<s>[,<s>...]` throws the NPC down (the cut
//! clip's check).

use bf_viewer::bf::nav::{self, Graph};

use super::goals::{Foe, Leash, Move};
use super::*;

/// GOAL_ATTACK_MOLOTOV and GOAL_ATTACK_SM_GROUNDSHAKE (the GOAL_ name table 0x3bcbb4).
pub const GOAL_ATTACK_MOLOTOV: i64 = 114;
pub const GOAL_ATTACK_SM_GROUNDSHAKE: i64 = 116;
/// The compare FUN_000370b0 makes with the squared distance between the two characters' position
/// records (0x37240: `fcom` with 25.0): at or under it, the toggle; over it, the dash goes on.
const TOGGLE_RANGE_SQ: f32 = 25.0;
/// The two timers GOAL_ATTACK_MOLOTOV's start arms (0x4a8's neighbours: holder+0x720 and +0x728 set to
/// 0x40400000, 3.0): the route is planned afresh this often (FUN_000370b0 starts the goal again when
/// the timer is out or the route has no entry left).
const REPLAN: f32 = 3.0;
/// The mode the run moves at (FUN_0004d970(brain, dir, 4, 1, 1): the dash, held to the pace level and slowed
/// near the route's end; the arguments read from the disassembly, 0x371e3-0x371eb, #431). The level is the
/// ramp's (play_routes.rs `pace_ramp`, FUN_00058670): a notch a second for this brain while no enemy of its
/// contact map is within 15 m (brain+0x770 clear; with one the game's step is probably 0.17 s, the alert state
/// of FUN_00047730, which the demo doesn't have: not verified), so a mutant that has stood a while walks from
/// its first frame, runs a second later and dashes a second after that, and one whose throw left the record at
/// a walk (`goals::stand_unasked`) runs at once and dashes a second on. The takes show the notch (take08's
/// second mutant three times, take02's and take10's second runs): viewer/docs/skills/npc-skills.md, "What the
/// game does", "Verified (#431)" and "Not done".
const DASH: i32 = 4;

/// GOAL_ATTACK_MOLOTOV's state (`Goals::special`): the step the goal is in (holder+0x4a8), and the time
/// until the route is planned afresh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    /// 0 the goal hasn't started, 1 it runs at its target, 2 the toggle was sent (busy for good)
    step: u8,
    replan: f32,
}

impl State {
    /// The goal's step is 2: the toggle has been sent and the run does nothing more.
    pub fn busy(&self) -> bool {
        self.step == 2
    }

    /// The goal is on (started and not over): BF_GOAL_WATCH's name for it.
    pub fn running(&self) -> bool {
        self.step > 0
    }

    /// The fight is over (no contact left): the goal's end.
    pub fn fight_over(&mut self) {
        *self = State::default();
    }
}

/// Whether `m` has the Molotov Mutant's skill (CSKILL_MOLOTOV_MUTANT): a character whose personality draws
/// GOAL_ATTACK_MOLOTOV without it would send a toggle that does nothing, so the demo leaves it to its other
/// goals.
pub fn has_molotov_skill(m: &Player) -> bool {
    m.skill.data.as_ref().is_some_and(|d| d.skill_set == molotov::CSKILL_MOLOTOV_MUTANT)
}

/// Whether the lunge this goal sent the toggle for was cut short: the goal is at step 2 and the skill is off with the lit
/// bottle still in the hand, which a lunge that ran its course never leaves (its burst lets the bottle go and kills the
/// mutant). The skill's `cut` (play_molotov_mutant.rs, play_skills.rs `step`) leaves it so for a character the AI plays.
fn lunge_cut(m: &Player) -> bool {
    m.goals.special.step == 2 && !m.skill.on && skills::holds_bottle(m)
}

/// GOAL_ATTACK_MOLOTOV's start (0x37070): the step is 1, the timers 3 s, and GOAL_PURSUE's start plans the
/// route to the target (`goals::pursue_start`: refused when the target lies outside the home leash or
/// has no route). Whether it started; a refusal leaves the goal not started.
fn start(m: &mut Player, g: Option<&mut Graph>, foe: &Foe, leash: &Leash, label: &str) -> bool {
    let ok = goals::pursue_start(m, g, foe, leash, label);
    // (a refusal is tried again after the timer, not every frame: the demo's, as GOAL_PURSUE's one try)
    m.goals.special = State { step: u8::from(ok), replan: REPLAN };
    ok
}

/// One frame of GOAL_ATTACK_MOLOTOV's run (FUN_000370b0) for `m` against its target `foe` (see the
/// module notes). True while the goal has the character: it runs at its target, or stands busy after the
/// toggle, and fires nothing either way; false when the start refused (no route to the target, or it is
/// outside the leash), which leaves the character to its other goals (it stands and fires where it is, as
/// before the goal existed).
pub fn molotov(m: &mut Player, g: Option<&mut Graph>, foe: Foe, leash: &Leash, label: &str, dt: f32) -> bool {
    let mut g = g;
    let log = std::env::var("BF_BRAIN_LOG").is_ok();
    m.goals.note_foe(foe.who, foe.at.distance(m.position));
    if lunge_cut(m) {
        // The lunge's clip was cut short (a knock-down or a hit reaction, `SkillKind::cut`): the skill went off with the
        // lit bottle still in the hand, which a lunge that ran its course never leaves (the burst lets it go and kills the
        // mutant). The demo's guess: the goal starts again (0x37070 resets the step, which the goal machine's draw of
        // EVT_ENEMY_SEEN after the goal that preempted this one would run), so it dashes on if it is over 5 m off and
        // sends the toggle once it is within and able; the game's step 2 would hang for good. A knocked-down character
        // isn't run by the AI at all until its limp is over (play.rs `update_player` skips it), so this is read once it is up.
        if log {
            println!("t={:.2} brain {label}: GOAL_ATTACK_MOLOTOV: its lunge was cut short, the skill is off, the bottle still in its hand: the goal starts again", m.sim_time);
        }
        m.goals.special.fight_over();
    }
    if m.goals.special.step == 0 {
        // (a start that refused waits out the timer before it asks again)
        if m.goals.special.replan > 0.0 {
            m.goals.special.replan -= dt;
            return false;
        }
        if !start(m, g.as_deref_mut(), &foe, leash, label) {
            if log {
                println!("t={:.2} brain {label}: GOAL_ATTACK_MOLOTOV's start refused (GOAL_PURSUE's: no route to its target, or the target outside its home area)", m.sim_time);
            }
            return false;
        }
        if log {
            println!("t={:.2} brain {label}: GOAL_ATTACK_MOLOTOV starts: {:.1} m from its target, the dash at it (mode {DASH})", m.sim_time, foe.at.distance(m.position));
        }
    }
    if m.goals.special.step != 1 {
        // (step 2: the run returns 1 before it does anything, FUN_000370b0 at its first test: the
        // character is where the lunge's motion holds it)
        goals::stand(m);
        return true;
    }
    m.goals.special.replan -= dt;
    // (no route left, or the 3 s timer out: the start again, 0x370f4-0x37119)
    let walking = g.is_none() || m.router.walking();
    if (m.goals.special.replan <= 0.0 || !walking) && !start(m, g.as_deref_mut(), &foe, leash, label) {
        // (the start refused: the run returns its result and the goal fails)
        if log {
            println!("t={:.2} brain {label}: GOAL_ATTACK_MOLOTOV's route planned afresh refused: the goal fails", m.sim_time);
        }
        goals::stand(m);
        return false;
    }
    let target = match g.as_deref_mut() {
        Some(gr) => routes::step(m, gr, nav::ARRIVE, nav::ARRIVE).target,
        None => foe.at,
    };
    goals::go(m, g.as_deref(), target, Move::held(DASH), true, dt);
    // the compare: the squared distance between the two position records over 25, the dash goes on
    if foe.at.distance_squared(m.position) > TOGGLE_RANGE_SQ {
        return true;
    }
    // within 5 m: CT_TOGGLE_SPECIAL if the skill is off (0x3727f-0x37294; one that is on already skips the
    // send and keeps the 1 the run began with), and the step goes up whatever came of it
    let on = m.skill.on || skills::send(m, "GOAL_ATTACK_MOLOTOV");
    if log {
        println!("t={:.2} brain {label}: GOAL_ATTACK_MOLOTOV: {:.2} m from its target, CT_TOGGLE_SPECIAL sent: the skill is {}", m.sim_time,
                 foe.at.distance(m.position), if on { "on: the goal is busy for good" } else { "off: the goal fails, drawn again" });
    }
    if on {
        m.goals.special.step = 2;
        goals::stand(m);
    } else {
        // (a refusal fails the goal; the goal machine draws EVT_ENEMY_SEEN again and the start runs anew)
        m.goals.special.fight_over();
    }
    true
}

/// GOAL_ATTACK_SM_GROUNDSHAKE's start (0x37440), drawn for EVT_TGT_TOO_CLOSE: **refused while the skill is on**
/// (0x37454-0x3745f: on with an owner returns 0); else CT_TOGGLE_SPECIAL is sent and the goal starts if the
/// skill is then on (0x3746f-0x3747b). A character without the skill (a Supermutant type of the demo that has
/// none) is refused, the toggle being the base's, which does nothing. Whether it started.
pub fn pound_start(m: &mut Player, label: &str) -> bool {
    let log = std::env::var("BF_BRAIN_LOG").is_ok();
    if m.skill.on || m.skill.kind.is_none() {
        if log {
            println!("t={:.2} brain {label}: GOAL_ATTACK_SM_GROUNDSHAKE refused: {}", m.sim_time, if m.skill.on { "its skill is on" } else { "it has no skill" });
        }
        return false;
    }
    let on = skills::send(m, "GOAL_ATTACK_SM_GROUNDSHAKE");
    if log {
        println!("t={:.2} brain {label}: GOAL_ATTACK_SM_GROUNDSHAKE: CT_TOGGLE_SPECIAL sent, the skill is {}", m.sim_time,
                 if on { "on: the pound starts" } else { "off: the start refuses, the draw goes on to ATTACK_FALLBACK" });
    }
    on
}

/// GOAL_ATTACK_SM_GROUNDSHAKE's run (0x374b0): busy (1) while the skill is on, done (2) once it is off.
/// True while it is busy.
pub fn pound_busy(m: &Player) -> bool {
    m.skill.on
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::{CombatSkills, SkillData};

    /// A Supermutant the demo makes with the skill: the campaign type's cost and recovery, full stamina.
    fn supermutant() -> Player {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: 17, max_stamina: 100.0, cost: 1.0, recovery: 1.5, stamina_update: false, ..Default::default() }),
                                     &CombatSkills::default());
        u.max_stamina = 100.0;
        u.stamina = 100.0;
        u
    }

    /// The goal numbers (the GOAL_ name table 0x3bcbb4) and the run's compare (25.0 at 0x37240: 5 m squared).
    #[test]
    fn the_numbers_are_the_games() {
        assert_eq!((GOAL_ATTACK_MOLOTOV, GOAL_ATTACK_SM_GROUNDSHAKE), (114, 116));
        assert_eq!(TOGGLE_RANGE_SQ.sqrt(), 5.0);
        assert_eq!(REPLAN, 3.0);
    }

    /// GOAL_ATTACK_SM_GROUNDSHAKE's start (0x37440): refused while the skill is on (0x3745f: on with an
    /// owner returns 0) and for a character with no skill; off, it sends the toggle and succeeds when the
    /// skill is then on, which the run (0x374b0) reads as busy until it's off again.
    #[test]
    fn the_pounds_start_refuses_while_on_and_succeeds_when_the_toggle_switched_it_on() {
        let mut none = Player::new(3);
        assert!(!pound_start(&mut none, "test"), "no skill");
        let mut u = supermutant();
        assert!(!u.skill.on && !pound_busy(&u));
        assert!(pound_start(&mut u, "test"), "the toggle switched the skill on");
        assert!(u.skill.on && pound_busy(&u));
        assert!(!pound_start(&mut u, "test"), "on already: the start refuses");
        u.skill.on = false;
        assert!(!pound_busy(&u), "done once the clip's end event switched it off");
        // (a stamina under the gate, 3 x 1: the toggle is refused and so is the start, which the draw
        // strikes out: ATTACK_FALLBACK, the entry's second goal)
        u.stamina = 2.9;
        assert!(!pound_start(&mut u, "test"));
    }

    /// A lunge cut short (a knock-down or a hit reaction before the burst) leaves the skill off with the lit bottle in
    /// the hand, which the goal reads at step 2 only: before the toggle (step 1) the skill is off and the bottle in the
    /// hand too, and after the burst the bottle is gone. The goal then starts again (`molotov`).
    #[test]
    fn a_cut_lunge_is_off_with_the_bottle_still_held() {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: molotov::CSKILL_MOLOTOV_MUTANT, max_stamina: 100.0, cost: 3.0, recovery: 1.5,
                                                        stamina_update: false, ..Default::default() }), &CombatSkills::default());
        u.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        let mut k = u.skill.kind.take().unwrap();
        k.made(&mut u);
        u.skill.kind = Some(k);
        // step 1: running at its target, the skill off, the bottle in the hand: not a cut
        u.goals.special.step = 1;
        assert!(skills::holds_bottle(&u) && !lunge_cut(&u));
        // step 2, the lunge under way: not a cut
        u.goals.special.step = 2;
        u.skill.on = true;
        assert!(!lunge_cut(&u));
        // the skill switched off by the cut, the bottle kept (play_molotov_mutant.rs `off`): the goal starts again
        u.skill.on = false;
        assert!(lunge_cut(&u));
        // after the burst (the bottle let go) and the clip's end: busy for good, as the game's step 2
        let mut k = u.skill.kind.take().unwrap();
        assert!(k.event(&mut u, molotov::EV_BURST));
        u.skill.kind = Some(k);
        assert!(!lunge_cut(&u));
    }

    /// GOAL_ATTACK_MOLOTOV needs the Molotov Mutant's skill; the goal's state is not started until its
    /// run starts it, is busy only at step 2, and a fight's end resets it.
    #[test]
    fn the_molotov_goals_state() {
        assert!(!has_molotov_skill(&Player::new(3)));
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: molotov::CSKILL_MOLOTOV_MUTANT, ..Default::default() }), &CombatSkills::default());
        assert!(has_molotov_skill(&u));
        let mut s = State::default();
        assert!(!s.running() && !s.busy());
        s.step = 1;
        assert!(s.running() && !s.busy());
        s.step = 2;
        assert!(s.running() && s.busy());
        s.fight_over();
        assert_eq!(s, State::default());
    }
}
