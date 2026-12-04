*Part of [skills/](README.md), the former page `skills.md`.*

## The Supermutant's ground pound (#212)

The two e23 Supermutants (`h_ece04235`, `h_1ffe2615`; 669 HP, CSKILL_BOSS_SUPERMUTANT **17**, stamina
cost 1 and recovery 1.5 in the data; the demo's class pays 6, below) pound the ground when the target is too close, and the demo's **Supermutant
class** (`mp_supermutant`) has the skill: `src/bin/play_ground_pound.rs`, one of the effect skills'
family ([other characters' skills](other-characters-skills.md): the spawner, the target point and the
effect's damage areas are #200's and #373's). Read from default.xbe (0x13b940, the boss base
0x13b770, the toggle 0x13b830, the animation-event handler 0x13b800, the own-point target 0x13b7c0;
the vtable 0x39c730; [code-map](../code-map/skills-and-stamina.md)), the analyst's answers
(`todo/npc-skills/answer.md` §3.1, §5) and the data (`game-options-en.xml` lines 169-171,
`characters/ms_mutant.xml` line 629, e23's `objecttypes-e23.xml` line 1742). **Not filmed when it was built**
(the ticket's S1/S2 takes weren't made, so the timings and numbers below are the code's and the data's); the takes
of todo/132-mutants (take03 / 04 / 14: the AI's pounds, 29 HP to every squad member in range at 2.7 - 7.1 m, no falloff) came
after and are what [NPC skills](npc-skills.md) (#374) is checked against.

### The class and the toggle

* **The class** (FUN_0013b940, constructor of the boss base FUN_0013b770): the game-options block
  `<boss-supermutant animation-duration="3"><effect-data h_1fbc7e1e="1" h_17d82c44="h_ece33110"
  h_f6bfb82f="0" orientation-pitch="0" h_05215e19="false" h_f71f4e3f="1" h_e272cd2c="0"/></boss-supermutant>`
  (`bf/character.rs` `BossSupermutantSkill`): the effect and the animation-duration, which the
  toggle's stamina gate multiplies the cost by. The class's vtable +0x4c names no string the English
  table has (there is no "Ground Pound" entry), so the HUD's caption is the demo's own,
  **Ground Pound** (`play_ground_pound.rs`'s `NAME`, put in `Game::strings` by `name_skill` when a
  character has the skill, as the corpse eater's *Feast* is): the HUD draws a skill's name only from
  the table, so without it a press would show nothing.
* **The toggle** (0x13b830, the boss base's): refused while the skill is on, with a motion request
  pending, without a current motion or an MT 45 transition in it (ms_mutant's idles, walk, run, side
  steps, crouch idle and dashes have one; **the pound's own clip, stand2crouch and crouch2stand, the
  dodges, the dive, the stun, the knock-down and the jumps don't**, which the demo reads as
  `molotov::has_transition`: standing or kneeling, not mid-crouch, not reacting), on the overlay-slot
  states, or with
  stamina under the animation-duration × the cost (3 × 6 = 18; equal passes). Else it switches the
  skill on itself (FUN_0010e470: the 10% of the maximum, the type's start sound, the on line) and
  returns 2, MT_TOGGLE_SPECIAL: the motion set's MT 45 motion (`Toggle::Motion`, `start_pose`). With
  the shipped Supermutant's `h_e78efbb2` false its stamina never drains in the game, so the gate
  never bites there; the demo turns the update on for the class (`Skill::new`, as for the Molotov
  Mutant and the corpse eater) and pays 6 a second (`character_class::GROUND_POUND_DEMO`, the product
  owner's choice of 2026-11-09, #212): a press needs 18, the clip takes about 12 of the 100, and the
  1.5 a second recovery refills that in about 8 s. The campaign type's 1 a second took about 2,
  which the recovery undid at once, so the bar never showed the pound.
* **The pose**: ms_mutant's MOTION h_eb4a1ed4 (`motion-type="45"`, `script="ground_pound"`,
  `prefix-type="1"`, `transition="0.1"`, `block-overlay="true"`, `h_f6a410e6="true"`) →
  **`Sc_w1_ground_pound`, 1.97 s**, no root motion. A whole-body motion: the character is held where
  he stands (`holds_still`), takes no crouch or jump from him, and the aim doesn't turn the gun over
  it. The pose blends in and out over the MOTION's 0.1 s.
* **The end**: the clip's **ead033a3** at 1.97 s switches the skill off, as the game's event handler
  does; nothing in the class otherwise ends it. Since #374 the demo delivers that event as the game's
  handler does (`skills::deliver`: the skill's +0x18 first, then the generic toggle case), where it had
  the class's `update` count the clip's time and ask for the command at 1.97 s. A hit reaction's clip
  (an enemy's stun or knock-down; the demo's ragdoll knock-down is gone, #471) cuts the clip short: `play_skills.rs` `step` drops the pose and the events it hadn't
  reached, as for every pose, and the skill goes off at the cut (`SkillKind::cut`, the default, which the
  pound keeps: the demo's guess; the game's skill would stay on for good, its toggle refusing while on)
  rather than waiting for an event that will never come. That is made **outside the stamina flag's
  gate**, so it holds for a Supermutant the AI plays too (the campaign type's flag is false: its skill
  `update` never runs): its goal (0x374b0: busy while the skill is on) is over at the cut, no late burst
  comes, and the next EVT_TGT_TOO_CLOSE draws a new pound once it is up ([NPC skills](npc-skills.md),
  "A pose cut short"; `BF_TEST_NPC_KNOCK`, which threw an NPC down as a ragdoll, is retired, #471).

### The burst

At the clip's **04592c53**, 0.97 s, the handler calls the class's +0x138 (0x50b40: nothing for the
Supermutant) and the spawner FUN_0013e410(0). The target point is the boss base's own (+0x134,
0x13b7c0: the character's root node, `SkillKind::own_point`), so the effect starts where he stands —
count 1, no scatter, no pitch, reach 1.

The effect **h_ece33110** (e23's `objecttypes-e23.xml` line 1742; built by #373, and the same type
`BF_TEST_EFFECT=…,h_ece33110,…` starts): ALE h_18058148, light h_ef1056ea, sound h_1ea097fa (2.5 s),
**50 POWERBLADE (11) a second for 1 s within 7.5 m**, no falloff, push h_ed582b3c 2.5, and a camera
shake from 1 s for 2 s within 10 m (falloff 2, h_f944a10f 0.7, so 0.49 at the pound at 1 s). The
areas hurt everyone in range at each one's POWERBLADE factor (play_damage.rs), their hits his (the
effect's owner); the shake rides the controlled character's camera (play_shake.rs). So at 3 m a
squad member takes 50 over the second, and at 10 m nothing at all (the area is 7.5 m; the shake
reaches 10 m). **The owner takes it too, as the game's areas have no owner or team test**
(FUN_0021ade0 tests each target's range, hit points and its type's factor for the area's Type: todo/200
answers §1-2, §9, "the owner and his team take it"; [code-map](../code-map/damage-and-combat.md)): **an AI
Supermutant, the campaign type's NPC or a level's, loses 50 × its POWERBLADE factor 0.059 × the enemy step
1.4 at STANDARD a second, about 4 HP of its 669 a pound** (15 ticks of 0.28 at 15 fps; take04's Supermutant
lost 0.8 HP a 0.2 s row for the second, 591.7 to 353 over the take less the Roller's 222, todo/132-mutants
answers-374 §3.6). That is #374's (the product owner's call, 2026-12-01): `play_effect_skills.rs` `spares`
spares the owner only for **a squad member's** skill. **A squad member's class is still spared**
(demo-own, `SkillKind::spares_owner`, the product owner's call of 2026-11-09, #212): the game has no
Supermutant a player controls (the pound is the AI-only boss skill), so what a squad slot's would take isn't
traced, and the demo's class has no vulnerabilities by the class rule and would take 50 of its 95 — half its
health a press. Every other effect hurts its owner (the Orbital Beam's and the Wrath's takes show it). The
game's damage path never asks who the attacker is (the brain's handler 0x3dce0, [code-map](../code-map/ai.md)),
so the owner's hit is drawn like any other: its 4 HP posts **EVT_DAMAGE_LIGHT**, whose `default` entry (priority
-20.2) never acts in a fight ([enemies.md](../enemies.md), "Hit reactions"), so the Supermutant isn't stunned by
its own pound (take04's rows show no stun or knock-down among its pounds). The demo's test-map NPC needed one
fix to read that way: it has no level brain, and during the pound its goal holds its aim and fire off
(`fallback::Out::Special`: `ai_fire` is given no target, so `ai_target` is None), which `enemies::damaged` read as
"no enemy known" and drew EVT_DAMAGED_NO_ENEMIES -> EVT_USER2's stun or knock-down from its own blast, cutting the pound. An NPC set to fight
whose sensor holds a contact now knows its enemy (`damaged`'s `knows`, #374); a dummy still doesn't.

### Keys and test hooks

* The demo's class as the controlled character: `--test BF_TEST_SQUAD_SLOT="0.3,me,mp_supermutant"`;
  the campaign type on any map of a test session the same way (`0.3,me,supermutant@e23`). V or
  `BF_TEST_SKILL=<s>` pounds. `BF_TEST_GIVE_SKILL=17` gives the skill (cost 1, recovery 1.5) to the
  character controlled at a map's start, so a squad member pounds on any map.
* `BF_SKILL_LOG=1`: the press, its refusals, the MT 45 motion and, at 0.97 s, the burst and the
  effect's place; `BF_DAMAGE_LOG=1`: the effect's damage ticks; `BF_SHAKE_LOG=1`: the shake held on
  the view; `BF_COMBAT_LOG=1`: the hits.
* Against NPCs at distances: `BF_TEST_NPC="0.5,mp_tex,enemy,frozen,0,-3;0.5,mp_tex,enemy,frozen,0,-10"`
  with `BF_TEST_INSTANT_KILL=0 BF_DIFFICULTY=0`.

### The AI's use (#374)

The personality h_08cf55a2 maps EVT_TGT_TOO_CLOSE (85, priority 20.17) to GOAL_ATTACK_SM_GROUNDSHAKE 116 (weight 1; ATTACK_FALLBACK
107 at 0). Since #374 a Supermutant NPC or level character pounds a seen target within 3 m (the post is #383's, the sense step's:
`play_fallback.rs` `post`): the draw gives 116, whose start (0x37440, `special_goals::pound_start`) **refuses while the skill is on**,
else sends CT_TOGGLE_SPECIAL (`skills::send`) and succeeds if the skill is then on; a refusal is struck out and the draw comes to the
fallback, which backs it off the target. Its run (0x374b0) is busy while the skill is on (the character stands and fires nothing,
`fallback::Out::Special`) and done once the clip's end event switched it off (or the cut of a clip a hit reaction interrupted), when the attack goal is drawn again. A character the AI
plays runs the stamina update by its **type's** flag (`Skill::type_update`): the campaign Supermutant's is false, so its stamina stays
100 and the gate never bites, where the demo class's 6 a second (the squad slot's, played with V) drains and refills as before. On the
test map the pounding Supermutant is `BF_TEST_NPC="...,supermutant@e23,enemy,fight,..."` (its type's personality is h_08cf55a2). The goal,
its footage (take03 / 04 / 14 of todo/132-mutants) and the cadence are in [NPC skills](npc-skills.md).

**The cadence is the game's rule** (the analyst's reading, todo/132-mutants answers-374 §2, checked against the demo's logs): the pound recurs
**3.0 s after the last while a seen target stays within 3 m** (take03 2.94 and 3.14 s, take14 3.11 to 3.14 s; the demo's 3.07 s is 23 frames of
15 fps twice). The sense step's re-arm timer is restarted at 1.5 s **every time the distance test passes, posted or not** (0x44c68-0x44c85,
before the walk over the queue), the EVT_TGT_TOO_CLOSE that drew the pound **stays queued while the goal runs** (decay 0; the pop of a finished
goal leaves the queue alone, FUN_000377b0), so the timer's second run-out, at 1.5 s, finds the event queued and only restarts; the run-out
at 3.0 s posts. `BF_BRAIN_LOG=1` shows it: the post at T0, "not posted ... one is queued while its GOAL_ATTACK_SM_GROUNDSHAKE runs; the
timer restarts" at T0 + 1.53 s, the next post at T0 + 3.07 s. **After the clip** the queued event is drawn again at once and the pound's start is
refused on that pass (its toggle needs a MOTION with a transition 45: the pound's own clip has none, nor have the crouch transitions: the
gate `molotov::has_transition`, the Molotov Mutant's, which a pound now shares), so it is struck out and the entry's second goal,
ATTACK_FALLBACK, is drawn: it **walks away 7 m when the link walk finds a way** (the Supermutant backs off, `play_fallback.rs` `run`: take03 at 9.64
and 13.58 s, take14 at 7.87 s, 3 of about 12 cycles) **and otherwise the event is dropped** and the next pound waits for the next post. On a floor
with no world points (the test map) there are no links to walk: the event is dropped, so the 3.0 s cadence shows there; on a level (e23) the
geometry decides (the demo's staging: pound at 56.00 s, off at 58.00 s, ATTACK_FALLBACK from 58.00 s, a link walk found: 2.4 m from its target, BACKSTEP,
over at 8.0 m, 61.87 s). Take04's 2.0 to 2.2 s back-to-back pounds are not this cycle: they are e23's script (see "What's not built").

**The clip's events** are the character's event path since #374 ([NPC skills](npc-skills.md)): `GroundPound::event` takes 04592c53 (the
spawner asked for, once) and the generic ead033a3 at 1.97 s switches the skill off (`skills::deliver`), replacing the clip's clock the
class counted in its `update`. The burst therefore comes **0.97 s after the toggle's frame**, the clip's own event time, one 15 fps frame
later than the clock had it (it counted the toggle's own frame, 0.93 s). The class has no `update` any more: a clip a hit reaction never lets
reach its end is `step`'s cut (the skill is off at once, in the same frame and after the same drain as when `update` asked for it).

### What's not built

* The gutterball (GOAL_ATTACK_SM_GUTTERBALL 115: the Roller bowled with the `gutter_ball` overlay) and the Supermutant's model, clips and
  death (#134). **Take04's 2.0 to 2.2 s pound cadence is a scripted GUTTERBALL interleave, not the AI**: e23's level script (four ai-triggers on
  plate-detectors filtered on the Supermutant's type) pushes 115 over the running 116 about a second into each pound, and when 115 pops the goal
  machine restarts 116 from under it (its restart bits intact), which pounds again with no post (todo/132-mutants answers-374 §1.3, §2.5).
  It is a level-trigger feature (the ai-trigger's goal lists, FUN_00203830), not #374's.
* The Shadoon's GOAL_ATTACK_SHADOON_TOO_CLOSE (117) is this function for a class the demo lacks ([NPC skills](npc-skills.md), "Not done").

### Checked

* Unit tests (`cargo test`): the toggle's gate at 3 (2.99 refused, 3 passes, no burst at the press),
  the clip's events (since #374: the stand-in's numbers, the burst the class's event and the generic ead033a3
  the character's, each delivered once at its time), the effect record and the own point, the caption's id, and the
  three dispatch points (a type with skill-set 17 gets the class; BF_TEST_GIVE_SKILL=17 defaults to
  1 / 1.5), (#374, play_skills.rs) a pound cut by a hit reaction's clip on an NPC whose type has no stamina update: off at the cut,
  its events dropped, no late burst, the toggle's gate refusing the crouch transitions, a dodge and a jump (0x13b857: no MOTION
  transition to 45; the idles and the crouch idle pass), and (play_effect_skills.rs) the pound sparing its owner for a squad member's skill
  only: a character the AI plays, the Orbital Beam's and a character with no skill never.
* **The owner takes its own pound** (#374; `BF_TEST_GOTO=0,12,0,-1,0 BF_TEST_WALK=1 BF_TEST_NPC="0.5,supermutant@e23,enemy,fight,0,-3" BF_DAMAGE_LOG=1
  BF_ENEMY_LOG=1`): each pound's 15 ticks log "area h_ece33110 at 0.00 m: Supermutant takes 0.28 (x1.40 the step) ... type 11 x0.059", 669 to 664.9 over the first
  pound (4.1 HP), 660.7 after the second and 656.6 after the third, the player's 2.00 a tick as before, and **no stun or knock-down** on the NPC: its first tick
  logs "0.3 damage, record 0.3 of max 669: light" (EVT_DAMAGE_LIGHT, whose entry never acts in a fight; before `damaged`'s `knows` read a held NPC's contact it
  logged "no enemy known: EVT_DAMAGED_NO_ENEMIES -> EVT_USER2" and drew DIZZY and KNOCKDOWN from its own blast); the pounds stay
  3.07 s apart. A dummy (not set to fight) hit by a blast (`BF_TEST_NPC="0.5,supermutant@e23,enemy,dummy,0,-4" BF_TEST_EFFECT=2.0,h_ece33110,0,-4`) still logs "no enemy
  known: EVT_DAMAGED_NO_ENEMIES -> EVT_USER2" and draws KNOCKDOWN (65), line for line main's (e39e74e), the 90 frames identical. On e23 the level's Supermutant, 669 to 664.9 over its pound, no reaction. The squad slot's pound (`BF_TEST_SQUAD_SLOT=0.3,me,mp_supermutant
  BF_TEST_SKILL=1.5`) and Tex given it (`BF_TEST_GIVE_SKILL=17`) hurt only the frozen targets, 15 ticks of 2.00 each, the owner none, and their frames against
  main (e39e74e) differ exactly as before (53 and 61 of 90, the same first frames and means: the one-frame shift of the burst).
* **The cadence and the redraw** (#374, todo/132-mutants answers-374): a Supermutant NPC on the test floor with the player walking in pounds
  every 3.07 s (posts at 5.07, 8.13, 11.20, 14.27 s ...), `BF_BRAIN_LOG=1` showing the post skipped at T0 + 1.53 s with the timer restarted; on e23 (the
  spawn-trigger's Supermutant, the player warped 2.4 m off) the pound at 56.00 s is followed by ATTACK_FALLBACK from 58.00 s, the link walk found, over at
  8.0 m (61.87 s). [NPC skills](npc-skills.md), "Verified", has the lines.
* **A knock-down mid-pound** (#374, with the ragdoll's `BF_TEST_NPC_KNOCK` and `BF_TEST_KNOCK`, both retired in #471; the cut is now a hit
  reaction's; the details in [NPC skills](npc-skills.md), "Verified"): a Supermutant NPC pounding at a
  player walking in, thrown down 0.40 s into the clip: the skill is off the next frame, the goal over a frame after, no burst, the next pound
  after the limp and the re-arm at the usual cadence; the squad slot's pound (`BF_TEST_SQUAD_SLOT="0.3,me,mp_supermutant" BF_TEST_SKILL=1.5
  BF_TEST_KNOCK=1.9`) is frame for frame main's (off at 2.00 s, 120 of 120 pictures identical).
* A live test-map run (`--test` with `BF_TEST_SQUAD_SLOT="0.3,me,mp_supermutant"`, frozen `mp_tex`
  NPCs at 3 m and 10 m, `BF_DIFFICULTY=0`, `BF_TEST_SKILL=2.0`, `BF_SKILL_LOG=1 BF_DAMAGE_LOG=1
  BF_SHAKE_LOG=1`): the press at 2.01 (the bar 100, the gate 18) starts `special motion
  (MT_TOGGLE_SPECIAL), 1.97 s` plays; the burst at 2.97 is at his root node (0.00, -0.12, 0.00, `Own`)
  and starts h_ece33110 with `1 damage areas ... (50.0, 11, 1.0, 7.5, 0), 1 shakes ... (1.0, 2.0,
  10.0, 2, 0.7, 0.0)`; the 3.01 m Tex goes 70 -> 20.0 over the second (50 POWERBLADE, falloff 0,
  type 11 x1.000) and the owner 95 -> 95.0 (spared), while the 10 m NPC takes no tick at all; the shake holds
  0.490 at 3.97 (`BF_SHAKE_LOG`: `held 0.490 by h_ece33110 (age 1.00 s, 0.00 m)`) and falls to 0.007
  by 5.73; the skill is off at 3.97 (its end) with the bar at 88.18 (6 a second over the 1.97 s clip; a
  15 fps capture run of the same press: 88.00 at 4.00 s, 100 at the press), and refills at 1.5 a
  second, the 12 a pound back in about 8 s.
* A `BF_CAPTURE` run of the same press (15 fps frames, `BF_TEST_SQUAD_SLOT="0.3,me,mp_supermutant"`,
  `BF_TEST_SKILL=2.0`): the stamina bar's message line is empty at 1.0 s, before the press; at
  3.0 s, with the skill on, it shows **Ground Pound** at full in the HUD's blue (the left-aligned line
  under the health and stamina bars); by 4.4 s it is gone (the off at 3.97 and the label's brief
  hold). The bar's own fill drops with the pound: full at 1.0 s, about an eighth shorter at 3.0 s,
  shorter still at 4.2 s (88 of 100), where before the change the whole pound moved it 2 points.
