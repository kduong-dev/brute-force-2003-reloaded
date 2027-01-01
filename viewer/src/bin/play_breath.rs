//! The Breath of Vengar (#204): the Feral Shaman's special skill (CSKILL_BREATH_OF_VENGAR 7; the squad
//! deathmatch's Feral Hunting Pack type h_f408a9a6 and the deathmatch's h_f9170e8a: stamina cost 22,
//! recovery 1.1, 70 HP), a breath that heals him and everyone near him who isn't his enemy. Read from
//! default.xbe (the rows are in viewer/docs/code-map/skills-and-stamina.md: FUN_0013b9b0, FUN_0013ba30,
//! FUN_0013bae0, FUN_0013bb40, FUN_0013bd60, FUN_0013bdc0, FUN_0013be10, FUN_0019e830, 0x13b980,
//! 0x13b9a0, the vtable 0x39d7b8) and measured in the takes 01-03 of todo/204-breath-of-vengar
//! (spec.md).
//!
//!  - **The class** (vtable 0x39d7b8, constructor FUN_0013b9b0, made by the factory FUN_0012e590 for
//!    skill-set 7): game-options' block h_1199cb4a (`BreathSkill`): on for `duration` 3 s, a heal of
//!    23 HP a second, a hostile damage of 0 and a range of 15 m, and the effect type h_1ef8f6ba. The
//!    drain is the base class's, cost x dt (0x13c690: 22 a second, `SkillKind::drain`'s default); the
//!    type's start and end sounds (Brutus's rumble h_ee753485 and h_190cd1f6) through the shared on and
//!    off (`skills::switched`).
//!  - **The toggle** (FUN_0013ba30): while the skill is on it returns 0, so a press does nothing (the
//!    timer's end is the update's, as the Wrath's: play_wrath.rs). Off, it needs what the Wrath's toggle
//!    needs (no motion request pending, a motion with a motion type 45 transition,
//!    `wrath::has_transition`, and the overlay test, for which Reloaded asks its whole free-to-act test,
//!    play_wrath.rs's notes say why) and a stamina of at least cost x duration, 22 x 3 = 66 (equal
//!    passes: `fld stamina; fld cost; fmul duration; fcompp; test ah, 0x41; jp` at 0x13baac-0x13babf;
//!    take02 refused at 65.5-65.7 and accepted at 68.05). Then, in this order: the activate FUN_0010e470
//!    (on, the start sound, the line), the effect FUN_0013be10 (`Skill::cloud`), the timer (skill+0x20) =
//!    the duration, and the return 2: the command handler asks for MT_TOGGLE_SPECIAL, the `spirit` pose
//!    (`Toggle::Motion`, whose `command` arm runs the activate before the pose, as the game's toggle does
//!    before its effect).
//!  - **The update** (FUN_0013bae0, the skill's +0xc0): while on, the timer at or under this frame's time
//!    ends the skill (FUN_0010e3e0: the end sound and the line; the timer to 0) with no heal in that
//!    frame (`fcomp; test ah, 0x41; jp` at 0x13baf5-0x13bb01); otherwise the time comes off the timer and
//!    the heal FUN_0013bb40 runs. So it is on for 3 s (takes 01-03: the off 3.12-3.19 s after the on's log
//!    row at 20 Hz), and the drain leaves 100 - 66 = ~34 (take01 33.92, take03 33.89).
//!  - **The heal** (FUN_0013bb40, only with a frame time above 0): the shaman's hit points (char+0x54)
//!    rise by heal x dt, at most his maximum (+0x50); then a grid query of the range around him finds
//!    every character (object type 3) that isn't dead (+0x70 bit 0), each once (+0x18), with the squared
//!    3D distance between the two root nodes (vtable +0x40's records, +0x24..+0x2c) at or under the
//!    range's square, **him included** (no test leaves him out) and with no line of sight. One that isn't
//!    hostile to him (FUN_0013bd60: the team table 0x3ffd80 at row his team, column the other's, is 0;
//!    either team -1 is healed too) has its hit points set to hp + heal x dt through FUN_0010f830, which
//!    caps them at the maximum; a hostile one (FUN_0013bdc0: the same entry) takes FUN_00223160(harm x
//!    dt, NORMAL). So the shaman gains 46 a second (take01: 40 -> 69.49 in 0.641 s, 70 from 0.65 s in),
//!    every friend in range 23 (4.77 m and 13.70 m alike, row by row: no falloff; the 5/75 friend ends
//!    at 73.36), the one at 19.71 m nothing, and Tex, hostile at 8.01 m, nothing (the shipped harm is 0).
//!    Here (`breathe`, Reloaded's way round, as the Molotov's `watch_foes` reaches the others): the
//!    update heals the shaman and leaves the frame's `Pulse` in `Skill::pulse`, which the system takes
//!    to every character in range, the player, the squad, the NPCs and the level's characters, the
//!    shaman among them. The side test is `damage::hostile` (so a team past the table, hostile to
//!    nobody there, is healed, as the game's -1 is; and in a bot match its rule between the squad and a
//!    bot squad holds). **A harm of 0 is no hit at all here**: what FUN_00223160(0) does to a hostile (a
//!    damage event, the AI noticing an attacker) isn't traced (spec code question 2), and take01 shows
//!    nothing on Tex; a harm above 0 (none in the shipped data) goes through the damage handler as the
//!    Molotov Mutant's own burst does, a bare record with no attacker.
//!  - **Not free to act** (+0x14 and +0xb8, 0x13b980: true only while the skill is off): no weapon
//!    switch or item use for the whole 3 s, the presses lost (take03: Y at +1.0 and +2.0 s did nothing,
//!    nor at the off; Y after the off switched), and no reload (one asked for starts after the off:
//!    play_ammo.rs keeps the request, as after the Wrath and Flint's targeting), as for the Wrath. The
//!    pose (the MOTION h_e327688a, motion type 45, `spirit`, 1.50 s: take01 MT 45 until the timer read
//!    1.461, then the idle) holds him where he stands; after it he may move (the Wrath's reading; not
//!    filmed).
//!  - **The effect** (FUN_0013be10): the type h_1ef8f6ba (its one ALE effect `vengar_heal`, h_e63f4516)
//!    made at the character's root node and attached to him with the identity offset (the effect's
//!    vtable +0xe0 with 0x46d004), its +0x10c bit 1 set (`or cl, 2` at 0x13be7c; already set by the
//!    effect's constructor FUN_0021a310: when the parent goes it is detached, its emitters stopped,
//!    FUN_0021a700), with the user parameter 1.0 (FUN_0021c380). The class has no off of its own (+0x124
//!    is the no-op 0x50b40), so nothing cuts the effect at the off: it ends by its own lifetimes (the
//!    emitter's 100 a second for 0.88 s, the particles' ~2-2.8 s; take01: blue-white, rising, 0.3-1.4 s
//!    after the on, pink-red 1.5-2.6 s, gone by ~3.4 s). play_effects.rs' body effects play it
//!    (`BodyRequest::once`; that it plays out where he fell, let go at his death, is Reloaded's own).
//!  - **The HUD**: the name h_0530ff4f ("Breath of Vengar", the vtable +0x4c 0x13b9a0) and the white
//!    stamina bar while on are the shared HUD's (play_hud.rs).
//!  - **The squad's order**: +0x10c is the base's 0x20e200 (not an attack skill), so the Squad Command
//!    menu's Toggle Ability reaches an AI shaman as it reaches Brutus (play_orders.rs `toggle_ability`).
//!
//! In Reloaded the shaman is the Feral Hunting Pack's on an sdm map (`BF_TEST_SQUAD_SLOT="0.3,me,
//! h_f408a9a6"` or `BF_TEST_SQUAD_PRESET=0.3,feral`; his model, clips and set load as any type's, #394),
//! whose `<combat-skill skill-set="7">` gives him the class; `BF_TEST_GIVE_SKILL=7` gives it to the
//! character controlled at a map's start (the cost 22 and recovery 1.1). Press V or `BF_TEST_SKILL=<s>`;
//! `BF_SKILL_LOG=1` prints the toggle and its refusals, and each frame of the heal: every living
//! character's hit points, its distance and what the pulse did to it.

use super::*;
use super::skills::{free_to_act, Outside, SkillKind, Toggle};
use bf_viewer::bf::character::{BreathSkill, CombatSkills};

/// The Breath's skill-set (CSKILL_BREATH_OF_VENGAR, the name table 0x3bd814; the factory FUN_0012e590
/// makes it with FUN_0013b9b0, case 7).
pub const CSKILL_BREATH_OF_VENGAR: i64 = 7;
/// Its name (its vtable +0x4c, 0x13b9a0: `mov eax, 0x530ff4f`): "Breath of Vengar", h_0530ff4f in
/// common/stringtable/string-table-en.xml. The HUD shows it while the skill is on.
const NAME_BREATH: u32 = 0x0530_FF4F;
/// The Feral Shaman's cost and recovery (`<combat-skill skill-set="7" h_105c13aa="22"
/// h_f2a2beb9="1.1">`, objecttypes-sdm_feral.xml's h_f408a9a6 and objecttypes-dm.xml's h_f9170e8a
/// alike), which BF_TEST_GIVE_SKILL=7 gives by default (play_effect_skills.rs `give_defaults`).
pub const SHAMAN_COST: f32 = 22.0;
pub const SHAMAN_RECOVERY: f32 = 1.1;
/// The damage type of the hostile's share (FUN_0013bb40 passes 0 to FUN_00223160: DT_NORMAL).
const DTYPE_NORMAL: i64 = 0;

/// The Breath of Vengar of a skill-set 7 `<combat-skill>`'s character, with game-options' block
/// (FUN_0013b9b0): play_effect_skills.rs `kind`'s arm for the class.
pub fn kind(settings: &CombatSkills) -> Box<dyn SkillKind> {
    Box::new(Breath { s: settings.breath_of_vengar, timer: 0.0 })
}

/// One frame of the heal (FUN_0013bb40), as the update leaves it in `Skill::pulse` for `breathe`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    /// the hit points a character in range that isn't hostile gains this frame: the heal x dt
    pub heal: f32,
    /// the damage a hostile one in range takes this frame: the harm x dt (NORMAL)
    pub harm: f32,
    /// the range, m (the squared 3D distance between the root nodes at or under its square)
    pub range: f32,
}

/// What a pulse does to one character (FUN_0013bb40's pass).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reach {
    /// farther than the range: nothing
    Out,
    /// not hostile to the shaman (FUN_0013bd60): healed
    Heal,
    /// hostile (FUN_0013bdc0): the harm
    Harm,
}

/// What `p` does to a character on `team` at the squared distance `d2` from a shaman on `healer`'s team:
/// out of range past the range's square (the compare passes on equal), else healed unless the team table
/// takes it for hostile to him (row his team, column the other's: `damage::hostile`).
fn reach(p: &Pulse, healer: u8, team: u8, d2: f32) -> Reach {
    if d2 > p.range * p.range {
        Reach::Out
    } else if !damage::hostile(healer, team) {
        Reach::Heal
    } else {
        Reach::Harm
    }
}

/// The hit points after a heal of `gain` (FUN_0010f830, as FUN_0013bb40 uses it: the value set, the
/// maximum if it is at or over it).
fn healed(hp: f32, max: f32, gain: f32) -> f32 {
    (hp + gain).min(max)
}

/// The Breath of Vengar (vtable 0x39d7b8, constructor FUN_0013b9b0): see the module notes.
struct Breath {
    /// game-options' block, as the constructor copies it (the duration, heal, harm and range to
    /// skill+0x24..+0x30) and the effect type its FUN_0013be10 reads from the settings
    s: BreathSkill,
    /// the timer (skill+0x20): the duration from the toggle, counted down while on
    timer: f32,
}

impl Breath {
    /// A refused toggle, with its reason in the log.
    fn refused(u: &Player, out: &Outside, why: &str) -> Toggle {
        if out.log {
            println!("t={:.2} {}: breath of vengar refused: {why}", u.sim_time, unit_name(u));
        }
        Toggle::Refused
    }
}

impl SkillKind for Breath {
    fn name(&self) -> u32 {
        NAME_BREATH
    }

    /// FUN_0013ba30. On: nothing (returns 0), but for the end of the timer, which the update has found
    /// and asks the command for (play_wrath.rs's notes: Reloaded's way to FUN_0010e3e0). Off: the motion,
    /// the overlay test and the stamina (>= the cost x the duration), then the effect and the timer,
    /// returning 2 (`Toggle::Motion`, whose arm in `command` runs the activate first, as the game's
    /// toggle runs FUN_0010e470 before FUN_0013be10).
    fn toggle(&mut self, u: &mut Player, out: &mut Outside) -> Toggle {
        if u.skill.on {
            return if self.timer <= 0.0 { Toggle::Now { overlay: false } } else { Toggle::Refused };
        }
        if !super::wrath::has_transition(u) {
            return Self::refused(u, out, "no motion type 45 transition from his motion");
        }
        // (stricter than the game's overlay test, as the Wrath's: play_wrath.rs's notes)
        if !free_to_act(u) {
            return Self::refused(u, out, "busy");
        }
        let cost = u.skill.data.as_ref().map_or(f32::MAX, |d| d.cost);
        let needs = cost * self.s.duration;
        if u.stamina < needs {
            return Self::refused(u, out, &format!("stamina {:.2} under {cost} x {} = {needs}", u.stamina, self.s.duration));
        }
        // (FUN_0013be10: none for an empty name, `BreathSkill::effect` 0)
        u.skill.cloud = (self.s.effect != 0).then_some(self.s.effect);
        self.timer = self.s.duration;
        if out.log {
            println!("t={:.2} {}: breath of vengar at stamina {:.2}: on for {} s, {} HP a second within {} m, its effect h_{:08x}", u.sim_time, unit_name(u),
                     u.stamina, self.s.duration, self.s.heal, self.s.range, self.s.effect);
        }
        Toggle::Motion
    }

    /// FUN_0013bae0, every frame (the base's FUN_0010e500 after it does nothing here): on, the timer at or
    /// under this frame's time ends it (true: the command, which the toggle answers while on with the timer
    /// out), with no heal; else the frame's time comes off it and, with a frame time above 0, the heal
    /// FUN_0013bb40 runs: the shaman's own share here, the frame's pulse left for `breathe`.
    fn update(&mut self, u: &mut Player, dt: f32) -> bool {
        if !u.skill.on {
            return false;
        }
        if self.timer <= dt {
            self.timer = 0.0;
            return true;
        }
        self.timer -= dt;
        if dt > 0.0 {
            u.health = healed(u.health, u.max_health, self.s.heal * dt);
            u.skill.pulse = Some(Pulse { heal: self.s.heal * dt, harm: self.s.harm * dt, range: self.s.range });
        }
        false
    }

    /// (+0x14 and +0xb8, 0x13b980: free to act only while the skill is off)
    fn lets_act(&self, u: &Player) -> bool {
        !u.skill.on
    }
}

/// Test hook and log: whether BF_SKILL_LOG is on (the skills' log, play_skills.rs).
fn log_on() -> bool {
    std::env::var("BF_SKILL_LOG").is_ok()
}

/// The Breath's work outside the skill's own methods, which reach only their own character: the
/// effect its toggle asked for (`Skill::cloud`: FUN_0013be10, the type on the character's body,
/// played once, play_effects.rs `BodyRequest::once`) and the frame's pulse its update left
/// (`Skill::pulse`: FUN_0013bb40's pass) taken to every character in range, the shaman among them:
/// living, in the world (not `absent`, not the map editor's stand-in), each once, a friend healed by the
/// pulse up to its maximum, a hostile one taking the harm when there is one (see the module notes). Whoever
/// is at the controls of a hummer or a chopper, the shaman too, is in his seat for it (`missile::met_root`).
/// Several shamans each breathe on everyone in their own range, as each one's update does in the game.
fn breathe(mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, difficulty: Res<damage::Difficulty>,
           mut bodies: ResMut<super::effects::BodyRequests>) {
    let log = log_on();
    // the shamans breathing this frame: who, their team, their root node and the pulse
    let mut pulses: Vec<(Who, u8, Vec3, Pulse, String)> = vec![];
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        if let Some(kind) = u.skill.cloud.take() {
            bodies.0.push(super::effects::BodyRequest { kind, who: u.who(), once: true });
        }
        let Some(p) = u.skill.pulse.take() else { continue };
        if !u.dead {
            pulses.push((u.who(), u.team, missile::met_root(u), p, unit_name(u)));
        }
    }
    for (healer, team, at, p, name) in pulses {
        let mut line: Vec<String> = vec![];
        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            if u.dead || u.absent || u.stand_in {
                continue;
            }
            let point = missile::met_root(u);
            let d2 = point.distance_squared(at);
            let before = u.health;
            let what = match reach(&p, team, u.team, d2) {
                Reach::Out => "out of range",
                Reach::Heal => {
                    u.health = healed(u.health, u.max_health, p.heal);
                    "healed"
                }
                // (a harm of 0, the shipped one, is no hit: the module notes)
                Reach::Harm if p.harm <= 0.0 => "hostile, nothing",
                Reach::Harm => {
                    // FUN_00223160(harm x dt, NORMAL): a bare record (no attacker) through the damage handler,
                    // as the Molotov Mutant's own burst takes it (play_molotov_mutant.rs `self_burst`)
                    let mut hit = damage::Hit::new(p.harm, "the Breath of Vengar", DTYPE_NORMAL);
                    let dealt = hit.land(u, &game.0, &difficulty, u.sim_time);
                    hurt(u, &game.0, dealt, chatter::Cause::hit(&hit), Vec3::ZERO, point, -1);
                    if u.dead {
                        ragdoll::death_shoves(u, ragdoll::Target::None, point, Vec3::ZERO, dealt, DTYPE_NORMAL, ragdoll::area_push(1.0));
                    }
                    "hostile, harmed"
                }
            };
            if log {
                let me = if u.who() == healer { " (himself)" } else { "" };
                line.push(format!("{}{me} {before:.2} -> {:.2}/{:.0} at {:.2} m: {what}", unit_name(u), u.health, u.max_health, d2.sqrt()));
            }
        }
        if log {
            println!("t={:.3} {name}: breath of vengar's pulse (+{:.3} each): {}", player.sim_time, p.heal, line.join("; "));
        }
    }
}

/// The Breath's system: after the skills' frame, whose toggles and updates leave it the effects and the
/// pulses, and before the effects' step (`SceneryStep`), so the body effect starts in the press's frame
/// (play_effects.rs `start_body_effects` runs after `start_effects`, in that step).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, breathe.after(skills::update_skills).before(super::scenery::SceneryStep).run_if(in_state(AppState::Playing)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character::SkillData;

    /// The Feral Shaman as Reloaded makes him with the skill: the type's cost and recovery and 70 HP,
    /// the settings' block.
    fn shaman() -> Player {
        let mut u = Player::new(3);
        u.skill = skills::Skill::new(Some(&SkillData { skill_set: CSKILL_BREATH_OF_VENGAR, max_stamina: 100.0, cost: SHAMAN_COST,
                                                        recovery: SHAMAN_RECOVERY, stamina_update: true, ..Default::default() }),
                                     &CombatSkills::default());
        u.max_stamina = 100.0;
        u.stamina = 100.0;
        (u.health, u.max_health) = (70.0, 70.0);
        u
    }

    /// FUN_0013ba30's gate: the stamina must reach 22 x 3 = 66, equal passing (0x13baac-0x13babf; take02
    /// refused at 65.5-65.7, accepted at 68.05); an accepted press asks for the effect type and the pose;
    /// a press while on does nothing.
    #[test]
    fn the_toggle_needs_sixty_six() {
        let mut u = shaman();
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        let mut k = u.skill.kind.take().unwrap();
        u.stamina = 65.9;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        assert_eq!(u.skill.cloud, None);
        u.stamina = 66.0;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Motion);
        assert_eq!(u.skill.cloud, Some(0x1EF8_F6BA));
        u.skill.cloud = None;
        // (on, with the timer running: a press does nothing)
        u.skill.on = true;
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused);
        assert_eq!(u.skill.cloud, None);
        assert_eq!((k.name(), k.attack_skill(), k.effect_data().is_none()), (0x0530_FF4F, false, true));
    }

    /// The toggle's other tests are the Wrath's: a motion with no motion type 45 transition (a jump, a
    /// slide, a grenade in the hand) or a busy overlay refuses it, kneeling doesn't.
    #[test]
    fn the_toggle_needs_a_transition_and_free_overlays() {
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        let refusals: [(&str, fn(&mut Player)); 4] = [
            ("a jump", |u| u.action = Action::JumpFall),
            ("a slide", |u| u.slide_on = true),
            ("a grenade charging", |u| u.charge = 0.3),
            ("a reload (Reloaded's rule, the Wrath's)", |u| u.reloading = Some(Reload { weapon: 0, time: 0.0, fill: 10, filled: false })),
        ];
        for (what, set) in refusals {
            let mut u = shaman();
            set(&mut u);
            let mut k = u.skill.kind.take().unwrap();
            assert_eq!(k.toggle(&mut u, &mut out), Toggle::Refused, "{what}");
            assert_eq!(u.skill.cloud, None, "{what}");
        }
        let mut u = shaman();
        u.action = Action::Crouched;
        let mut k = u.skill.kind.take().unwrap();
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Motion);
    }

    /// FUN_0013bae0 and the shaman's own share of FUN_0013bb40: on for 3 s (90 frames at 30 Hz, the last
    /// ending it with no heal), each other frame heal x dt to him and a pulse of the same for the rest
    /// with the range and the harm; capped at his maximum. The toggle then answers the command with `Now`.
    /// Off, or with no frame time, nothing.
    #[test]
    fn it_heals_for_three_seconds() {
        let mut u = shaman();
        let mut reserve = super::super::ammo::Reserve::default();
        let mut out = Outside { reserve: &mut reserve, log: false };
        let mut k = u.skill.kind.take().unwrap();
        let dt = 1.0 / 30.0;
        u.health = 40.0;
        assert!(!k.update(&mut u, dt));
        assert_eq!((u.health, u.skill.pulse), (40.0, None));
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Motion);
        u.skill.on = true;
        // (no frame time: the timer and the hit points stay)
        assert!(!k.update(&mut u, 0.0));
        assert_eq!((u.health, u.skill.pulse), (40.0, None));
        assert!(!k.update(&mut u, dt));
        assert!((u.health - (40.0 + 23.0 * dt)).abs() < 1e-4);
        assert_eq!(u.skill.pulse, Some(Pulse { heal: 23.0 * dt, harm: 0.0, range: 15.0 }));
        let mut frames = 1;
        loop {
            u.skill.pulse = None;
            if k.update(&mut u, dt) {
                break;
            }
            frames += 1;
            assert!(frames < 200, "never ends");
        }
        // (the frame that ends it heals nothing)
        assert_eq!(u.skill.pulse, None);
        assert!((89..=90).contains(&frames), "{frames}");
        assert_eq!(u.health, 70.0);
        assert_eq!(k.toggle(&mut u, &mut out), Toggle::Now { overlay: false });
    }

    /// Free to act only while off (+0x14, 0x13b980); the drain is the base's cost x dt, 22 a second.
    #[test]
    fn it_isnt_free_to_act_while_on() {
        let mut u = shaman();
        let k = u.skill.kind.take().unwrap();
        assert!(k.lets_act(&u));
        u.skill.on = true;
        assert!(!k.lets_act(&u));
        assert!((k.drain(&u, SHAMAN_COST, 1.0) - 22.0).abs() < 1e-5);
    }

    /// FUN_0013bb40's pass: within the range by the squared distance (15 m in, past it out), a friend
    /// healed (the squad's team 0 for a shaman on it, and a team past the table) and an enemy (team 1)
    /// not; FUN_0010f830 caps the heal at the maximum. Take01's mates: 4.77 and 13.70 m in, 19.71 out,
    /// Tex at 8.01 m hostile.
    #[test]
    fn the_pulse_reaches_friends_in_range() {
        let p = Pulse { heal: 1.0, harm: 0.0, range: 15.0 };
        assert_eq!(reach(&p, 0, 0, 0.0), Reach::Heal);
        assert_eq!(reach(&p, 0, 0, 4.77 * 4.77), Reach::Heal);
        assert_eq!(reach(&p, 0, 0, 13.70 * 13.70), Reach::Heal);
        assert_eq!(reach(&p, 0, 0, 225.0), Reach::Heal);
        assert_eq!(reach(&p, 0, 0, 225.01), Reach::Out);
        assert_eq!(reach(&p, 0, 0, 19.71 * 19.71), Reach::Out);
        assert_eq!(reach(&p, 0, 1, 8.01 * 8.01), Reach::Harm);
        assert_eq!(reach(&p, 0, 2, 1.0), Reach::Heal);
        assert_eq!(reach(&p, 0, 20, 1.0), Reach::Heal);
        assert_eq!(healed(5.0, 75.0, 23.0), 28.0);
        assert_eq!(healed(69.0, 70.0, 23.0), 70.0);
        assert_eq!(healed(70.0, 70.0, 1.0), 70.0);
    }

    /// The factory makes the Breath for a skill-set 7 (through the family's `kind`, play_effect_skills.rs;
    /// its own dispatch test is there), with game-options' block.
    #[test]
    fn the_factory_makes_it() {
        let data = SkillData { skill_set: CSKILL_BREATH_OF_VENGAR, cost: SHAMAN_COST, recovery: SHAMAN_RECOVERY, ..Default::default() };
        let skill = skills::Skill::new(Some(&data), &CombatSkills::default());
        let k = skill.kind.as_ref().unwrap();
        assert_eq!((k.name(), k.attack_skill()), (NAME_BREATH, false));
        assert_eq!((skill.data.as_ref().map(|d| d.cost), skill.on, skill.cloud, skill.pulse), (Some(22.0), false, None, None));
    }
}
