*Part of [skills/](README.md).*

## The Feral Shaman's Breath of Vengar (#204)

CSKILL_BREATH_OF_VENGAR 7, "Breath of Vengar": the special skill of the Feral Hunting Pack's Feral
Shaman (h_f408a9a6, objecttypes-sdm_feral) and the deathmatch's (h_f9170e8a, objecttypes-dm): stamina
cost 22, recovery 1.1, 70 HP. A breath that heals him and everyone near him who isn't his enemy, under
a blue-white and then pink-red cloud, with the skill on for 3 s, the stamina draining all the while and
the character not free to act. It is the Wrath of Garner's shape ([below](wrath-of-garner.md): the
toggle, the `spirit` pose, the timer) with a heal in place of the blast. The code is
`src/bin/play_breath.rs`: a `SkillKind`, dispatched by an arm in each of play_effect_skills.rs's three
family points (`kind`, `own_type_skill`, `give_defaults`), and one system, `breathe`, which takes the
heal to the other characters and asks play_effects.rs for the cloud. From default.xbe (the rows are in
[code-map/skills-and-stamina.md](../code-map/skills-and-stamina.md): FUN_0013b9b0, FUN_0019e830,
FUN_0013ba30, FUN_0013bae0, FUN_0013bb40, FUN_0013bd60 / FUN_0013bdc0, FUN_0013be10, 0x13b980, 0x13b9a0
and the vtable 0x39d7b8) and the takes 01-03 in `todo/204-breath-of-vengar/` (the spec is `spec.md`
there).

### The class and its toggle

The factory FUN_0012e590 makes the class for skill-set 7 with the constructor FUN_0013b9b0, which
copies game-options' block h_1199cb4a (the hash of `breath-of-vengar`; `bf/character.rs`
`BreathSkill`, read through the block handler FUN_0019e830): `duration` 3 s (skill+0x24), the heal
h_e711bd57 23 HP a second (+0x28), the hostile damage h_142f2413 0 (+0x2c), `range` 15 m (+0x30), and
the effect type h_0e218ba2 = h_1ef8f6ba (settings +0x354). The drain is the base class's (cost x dt, 22
a second: `SkillKind::drain`'s default), and the type's start and end sounds play through the shared on
and off.

The toggle FUN_0013ba30 (`Breath::toggle`):

* **On**: it returns 0, so a press does nothing; the skill ends by its timer alone (Reloaded's way to
  that end: the update asks for the command, and the toggle answers `Toggle::Now` once the timer is
  out, as the Wrath's does).
* **Off**, it refuses unless the character has no motion request pending (char+0x748 bit 3), has a
  current MOTION with a motion type 45 transition (`wrath::has_transition`), passes the overlay test
  (Reloaded asks its whole `free_to_act`, stricter than the game's: the Wrath's page says why) and has
  a stamina of at least cost x `duration`: 22 x 3 = **66**. The compare passes on equal (the stamina,
  char+0x490, against `fld [skill+4]` (the cost) `fmul [skill+0x24]`, then `fcompp; fnstsw ax; test ah,
  0x41; jp` at 0x13baac-0x13babf, as the Wrath's). Take02: refused at 65.5-65.7, accepted at 68.05.
* **Accepted**, in this order: the activate FUN_0010e470 (on, the start sound, the line), the effect
  FUN_0013be10 (`Skill::cloud`, below), the timer (skill+0x20) = the duration, and the return **2**:
  the command handler's request for motion type 45, the `spirit` pose (`Toggle::Motion`, whose arm in
  `command` runs the activate before the pose).
* **The press's frame** takes the first drain and the first heal, as the Wrath's takes its first drain
  (FUN_0011a840 runs the drain and the skill's update after the command).

### The pose

The Wrath's: the MOTION h_e327688a (motion type 45, `spirit`, Brutus's `Sc_w1_spirit`, 1.50 s,
`aim="false"`, `block-overlay="true"`, h_f6a410e6 `true`, next motion the idle), played as
`Toggling::pose`, which holds him where he stands while it plays ([The Wrath of
Garner](wrath-of-garner.md), "The pose"). Takes 01-03: motion type 45 until the timer read 1.461,
1.417 and 1.416, then the idle while the skill stays on.

### Staying on and ending (FUN_0013bae0)

The skill's update, +0xc0, after the drain in the same frame: while on, a timer at or under this frame's
time **ends it** (FUN_0010e3e0: the end sound, the line; timer 0), with no heal in that frame;
otherwise the frame's time comes off the timer and the heal FUN_0013bb40 runs. So it is on for 3 s
(take01, sampled at 20 Hz: the last row on at 5.708 with the timer at 0.028, the press at about 2.566)
and the drain leaves 100 - 66 = about 34 (take01 33.92, take03 33.89), refilled at 1.1 a second after
the off (take01 33.92 -> 35.54 in 1.476 s of game time).

### The heal (FUN_0013bb40)

Only with a frame time above 0:

* **The shaman** gains heal x dt (char+0x54, at most his maximum +0x50).
* **Then a grid query** of the range around him finds every character (object type 3) that isn't dead
  (+0x70 bit 0), each once (a visited mark, +0x18), whose root node (vtable +0x40's records,
  +0x24..+0x2c) is within the range in 3D (the squared distance at or under 225). **He is one of them**
  (no test leaves him out), and there is no line-of-sight test.
* **One that isn't hostile to him** (FUN_0013bd60: the team table 0x3ffd80 at row his team, column the
  other's, is 0; either team -1 is healed too) has its hit points set to hp + heal x dt through
  FUN_0010f830, which caps them at the maximum.
* **A hostile one** (FUN_0013bdc0: the same entry) takes FUN_00223160(harm x dt, NORMAL). The shipped
  harm is 0.

So **the shaman gains 46 a second** (his own 23 and the loop's), every friend in range 23 (no falloff),
anyone farther nothing, and an enemy in range nothing. Take01: the shaman 40 -> 69.49 in 0.641 s, 70
0.65 s in; the mates at 4.77 and 13.70 m 23.0 a second each, row by row the same (the 5/75 one ends at
73.36; take02 73.96, take03 73.34), the 13.70 m one capped at 70; the mate at 19.71 m nothing; Tex,
hostile at 8.01 m, nothing.

Reloaded's way round (`breathe`, as the Molotov's `watch_foes` reaches the other characters): the
skill's update heals its own character and leaves the frame's `Pulse` (heal x dt, harm x dt, the range)
in `Skill::pulse`; `breathe` takes it to the player, the squad, the NPCs and the level's characters
(living, in the world: not `absent`, not the map editor's stand-in), the shaman among them, with
`missile::root_point` for the root node and `damage::hostile(his team, its team)` for the side (a team
past the table, hostile to nobody there, is healed as the game's -1 is; a bot match's rule holds). **A
harm of 0 is no hit at all** in Reloaded: what FUN_00223160(0) does to a hostile character (a damage
event, the AI noticing an attacker) isn't traced (the spec's code question 2), and take01 shows nothing
on Tex. A harm above 0 (none in the shipped data) goes through the damage handler as a bare record with
no attacker, as the Molotov Mutant's own burst does. Several shamans each breathe on everyone in their
own range.

### Not free to act (+0x14 and +0xb8, 0x13b980)

The same method as Flint's targeting and the Wrath's: true only while the skill is off. So for the
**whole 3 s**, not just the pose's 1.5, `lets_act` is false, and the weapon switch, the item uses, the
crouch command and the X holds are refused. A switch press is lost, not kept (take03: Y at +1.0 s, in
the pose, and at +2.0 s, after it, did nothing, nor at the off; Y after the off switched). **A reload
asked for while on is queued**, not lost: it starts in the frame after the off (the shared
`reload_wanted`, play_ammo.rs, which Flint's targeting and the Wrath have too; reload and item use
weren't filmed for the Breath). The table of what asks is [the Wrath's](wrath-of-garner.md) ("Not
free to act"). The stick's move and turn after the pose and firing aren't gated (the Wrath's reading;
not filmed for the Breath).

### The effect (FUN_0013be10)

The effect type h_1ef8f6ba (objecttypes-common line 546: alignment 2, max-life FLT_MAX, no sound,
damage or light), whose one ALE effect is **`vengar_heal`** (h_e63f4516, effects-common.ale), made at
the on at the character's root node and attached to him with the identity offset 0x46d004, its +0x10c
bit 1 set (`or cl, 2` at 0x13be7c, already set by the effect's constructor FUN_0021a310: detached,
emitters stopped, when the parent goes; FUN_0021a700), with the user parameter 1.0 (FUN_0021c380). The
class has no off of its own (+0x124 is the no-op 0x50b40), so **nothing cuts it at the off**: it ends
by its own lifetimes (the emitter's 100 a second until 0.88 s, the particles' 2-2.8 s, the emitter
rising from 0.01 to 2.87 m over 0.69-2.06 s). Take01 (the spec's 3.5): barely visible for 0.2 s,
rising blue-lavender from +0.3 s, brightest and bluish-white at +0.9-1.4 s, pink from +1.5 s, red-pink
at +1.9-2.6 s, fading at +2.7-3.1 s, gone by +3.4 s; from Tex's view a wide glow around the shaman at
chest-to-head height that spreads outward.

In Reloaded the toggle leaves the type in `Skill::cloud` and `breathe` asks play_effects.rs for it as a
body effect played once (`BodyRequest::once`, [effects.md](../effects.md)): the ALE effects made with
the rules a skill's spawner gives its effects (`load_recorded_facing`), each from its creation-time and
gone at its own duration, placed at the hips each frame; a second Breath starts another beside it. When
its character dies or goes it is let go and plays out where he fell: **Reloaded's own** (the game's,
with bit 1, follows the character's object until that goes, then stops its emitters; when a dead
character's object goes isn't traced here, and this effect's emitter stops at 0.88 s anyway).

### The HUD and the sounds

* **The name** h_0530ff4f, "Breath of Vengar" (the vtable +0x4c, 0x13b9a0), under the bars from the on,
  held and then faded after the off, and **the white stamina bar** while on: the shared HUD's
  ([HUD](hud.md)).
* **The health bar brightens** in the takes while the hit points rise (about half-way to white, fading
  back about 1 s after the rise stops): the base bar widget's brighten on a rise, which Reloaded has on
  the stamina bar only. Shared HUD, not done here.
* **The sounds**: the type's `start-skill` ee753485 (Brutus's 5.98 s rumble, which the takes match at
  r = 0.74-0.77 within 0.03 s of the on) and `end-skill` 190cd1f6 at the off, 2D for the controlled
  character only, through the shared on and off (`skills::switched`; an AI shaman's are silent, as an
  AI Hawk's). The takes **cut the rumble at the off** (8-10 dB down within 50 ms in all three), which is
  FUN_0010e750's reading (the off's sound call stops the skill's current voice first); #35 take08 heard
  Brutus's rumble go on past his off, which is what `skills::switched` follows. Shared, left as it is
  here: the spec's code question 1.

### The squad's order

+0x10c is the base's 0x20e200 (not an attack skill), so the Squad Command menu's Toggle Ability reaches
an AI shaman as it reaches Brutus (play_orders.rs `toggle_ability`): the same toggle, heal and timer.
Not filmed in the game.

### Keys and test hooks

* V, or `BF_TEST_SKILL=<s>[,<s>...]`. `BF_SKILL_LOG=1` prints the toggle and its refusals with the
  reason (`stamina 65.90 under 22 x 3 = 66`), the pose, the effect asked for, the off, and each frame
  of the heal: every living character's hit points before and after, its maximum, its distance and what
  the pulse did (`healed`, `out of range`, `hostile, nothing`).
* The shaman is a squad slot of a test session that holds his type: on an sdm map
  `BF_TEST_SQUAD_SLOT="0.3,me,h_f408a9a6"` (`h_f9170e8a` the deathmatch's), or
  `BF_TEST_SQUAD_PRESET=0.3,feral` (the whole pack, the shaman in Brutus's place: `BF_TEST_SQUAD_SKILL=0,<s>`
  is the order to him). His model, clips and motion set load as any type's (#394). On sdm_e40 (the
  takes' Estuary Showdown) the controlled character is Tex's place, so `BF_TEST_SQUAD_HP=3,40,1.0` hurts
  him (`BF_TEST_HEALTH` is undone by the slot's change).
* `BF_TEST_GIVE_SKILL=7[,<cost>[,<recovery>]]` gives the class to the character controlled at a map's
  start (cost 22 and recovery 1.1 unless given).
* `BF_TEST_NPC_HP=<s>,<n|aim|all>,<hp>/<max>` (#204, [testtools/test-hooks.md](../testtools/test-hooks.md)):
  an NPC with hit points under its maximum, a hurt friend to heal.
* The takes' staging (take01, B1 and B3): `BF_MAP=sdm_e40
  BF_TEST_SQUAD_SLOT="0.3,me,h_f408a9a6;0.3,brutus,empty;0.3,flint,empty;0.3,hawk,empty"
  BF_TEST_SQUAD_HP="3,40,1.0" BF_TEST_GOTO=147.07,-223.51,147.07,-223.51 BF_TEST_SWEEP=90
  BF_TEST_NPC="0.5,h_01208936,friend,frozen,143.588,-220.260;0.5,h_01208936,friend,frozen,133.897,-219.757;0.5,h_01208936,friend,frozen,127.385,-224.324;0.5,mp_tex,enemy,frozen,139.777,-226.811"
  BF_TEST_NPC_HP="1.0,1,5/75;1.0,2,5/70;1.0,3,5/75;1.0,4,30/70" BF_TEST_SKILL=2.5` (three Feral
  Colonists at 5 HP 4.79, 13.73 and 20.15 m away and an enemy Tex at 30 HP 8.00 m away; the takes'
  4.77, 13.70, 19.71 and 8.01 m, the NPCs standing on Reloaded's floor heights); with
  `BF_TEST_FREECAM="0.6,136.59,26.7,-228.25,-114.3,-13"` the view from behind Tex, as take01's bottom
  half.

### Verified (#204)

`bf_play --test` with `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures (and a 60 fps log-only run,
`BF_CAPTURE_FPS=60 BF_CAPTURE_EVERY=1000`), the frames laid beside take01's:

* **B1 and B3** (the takes' staging, 60 fps): on at 2.53 s, off at 5.53 (3.00 s); the stamina 100 ->
  33.63 at the off (66.37 drained: take01 66.08, take03 66.11, take02 66.56; 180 frames would drain
  66.0, and the f32 timer, 3 less 179 steps of 1/60 a hair over one step, runs one frame more, as the
  takes' own last frame falls either side of the off), 22 a second, 1.1 a second after; the shaman 40
  -> 70 at 46.0 a second, at 70 0.67 s after the on (take01 0.65 s); the
  4.79 m friend 23 a second to 74.00 (take01 73.36, take02 73.96, take03 73.34), the 13.73 m one capped
  at 70 2.82 s in (65 / 23 = 2.83), the 20.15 m one and the enemy Tex at 8.00 m untouched (`hostile,
  nothing`).
* **A1's stamina at the off depends on the capture's rate**: the off comes 3.00 s after the on at any
  rate, and both of those frames drain, so the drain runs one frame more than 3 s holds, 22 / fps more.
  The stamina left is **33.63 at 60 fps and 32.53 at 15 fps** (both run) and 33.27 at 30 fps (the same
  count, 91 frames; not run). Read A1 from a 60 fps run (`BF_CAPTURE_FPS=60`, `BF_CAPTURE_EVERY=1000`
  for the log alone), or allow for the step.
* **The HUD** (15 fps): the name and the white stamina bar from the on's frame, the bar blue again in
  the frame after the off, the name held to about +3.13 s and gone by +3.47 (take01: held to +3.27,
  gone by +3.52), the health bar rising.
* **The cloud** against take01's bottom half (Tex's view; Reloaded's free camera behind the NPC Tex):
  the same sequence, blue-white lobes either side of the shaman at +0.6-1.4 s, pink at +1.6-1.8,
  red-pink at +2.0-2.6, a wide pink-purple at +2.8-3.0, faint at +3.2, gone by +3.4-3.6. Reloaded's
  first blue shows at about +0.2 s against the take's +0.4, and the take's late cloud is a little wider
  and brighter. Against the top half (P1's close camera, inside the cloud) the colours run the same;
  Reloaded's camera stands further back, so its view isn't washed over as the take's is.
* **The gate** (`BF_TEST_STAMINA="65.9@2.5,66@4.0,68@10.0" BF_TEST_SKILL=2.5,4.0,5.0,10.0`): 65.90
  refused with nothing (no on, pose, sound or effect), 66.00 accepted, the press at +1.0 s of that on
  `Refused`, 68.00 accepted.
* **Not free to act** (the same run, `BF_TEST_SWITCH=5.0,6.0,7.5`, the on at 4.13 s and off at 7.13):
  the switches at 5.0 (in the pose) and 6.0 (after it) did nothing, no sound and the panel still the
  Feral Cutter's 30 / 120; the one at 7.5 switched (the sound at 7.60, the list in the next frames).
  With `BF_TEST_GIVE_SKILL=7` (Brutus on the test floor, `BF_TEST_CLIP=10`, on 1.60-4.60): the press
  at 2.07 `Refused`, the switch at 2.5 nothing, R at 3.0 reloaded at 4.67, the off's next frame, and
  the switch at 6.0 switched.
* **An AI shaman by the order** (`BF_TEST_SQUAD_PRESET=0.3,feral BF_TEST_SQUAD_SKILL=0,3.0`, the
  player the Feral Colonist): on 3.13-6.13, the pose, 46 a second to himself and 23 to the three others
  (2.60-6.17 m) to their maxima, no start or end sound (an AI's).
* **The deathmatch type on the Arena** (`BF_MAP=mp1 BF_TEST_SQUAD_SLOT="0.3,me,h_f9170e8a"`): the
  same, a friend 10 m away 5 -> 70.
* **Unchanged against main** (bf_play_0edfbb4): the Wrath's W1 staging and the squad's four skills on
  the test floor (`BF_CHARACTER=<tex|brutus|hawk|flint> BF_TEST_SKILL=1.5,5.0`, Brutus's Spirit of
  Vengar among them): the frames pixel for pixel and the logs line for line (but the load times and a
  hash map's order).
* Unit tests (`cargo test`): the gate (65.9 refused, 66 passes, nothing while on), the transition and
  busy refusals, the timer (89-90 heal frames at 30 Hz, the shaman 40 -> 70), not free to act while on,
  who gets healed (range, team, the shaman himself), the factory and the hook's defaults, the block's
  shipped values, `BF_TEST_NPC_HP`'s maximum.

### Open and not done

* **The start sound at the off**: the takes cut it, `skills::switched` doesn't (above; shared, the
  spec's code question 1).
* **The health bar's brighten** on a rise (above; shared HUD).
* **A 0-damage hit on an enemy in range**: what FUN_00223160(0) does (a damage event, an AI reaction)
  isn't traced; Reloaded sends none (the spec's code question 2).
* **The cloud's exact look**: its first blue a little early and its late cloud a little small against
  take01; the ALE runtime's reading of `vengar_heal`, a follow-up if it matters.
* **The effect after a death** is let go and plays out where he fell (Reloaded's own); the game's, with
  +0x10c bit 1, follows the character's object until that goes and then stops its emitters.
* **A harm above 0** (no shipped data has one) is untested; so is the range's edge (14.9 against 15.1
  m: the code's 3D `d² <= 225` is the rule).
* The AI shaman's own use of the skill (a brain goal that posts the toggle) and the order in the game
  weren't filmed.
