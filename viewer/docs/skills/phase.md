*Part of [skills/](README.md).*

## The Seers' Phase (#206)

CSKILL_PHASE 10, "Phase": the deathmatch Seers' teleport. The Seer fades out where he stands and fades back
in on one of the level's start points, 2 s in all. The skill's own part is `src/bin/play_phase.rs` (a
`SkillKind`, dispatched by an arm in each of play_effect_skills.rs's three family points, `kind`,
`own_type_skill`, `give_defaults`, and three systems of its own); the fade it drives is the character's own
fade, a shared piece of its own ([play/character-fade.md](../play/character-fade.md),
`src/bin/play_char_fade.rs`). From default.xbe (the rows are in
[code-map/skills-and-stamina.md](../code-map/skills-and-stamina.md): the vtable 0x39c9a8, FUN_0013e980 to
FUN_0013ec30, FUN_0019ec50) and the data, checked against the six takes in `todo/206-phase/` (the spec is
`spec.md` there).

### Who has it

| Type | Where | HP | Cost / recovery | Motion set |
|---|---|---|---|---|
| Seer Follower h_ec4569c4 | deathmatch (objecttypes-dm.xml) | 75 | 12 / 0.8 | ms_follower |
| Seer Priest h_1a552c2a | deathmatch | 85 | 16 / 1.07 | ms_priest |
| Shadoon h_f1dead6f | deathmatch | 95 | 25 / 1.67 | ms_shadoon |
| h_16901a80, h_0126470f, h_fcc10a43 | the Seer Coven (objecttypes-sdm_seers.xml) | | the same | |
| `lesser priest@seer_zealots` (from m02_a's h_e95d12ff) | the Seer Zealots (2026-12-19, `LESSER_PRIEST_ZEALOT_TYPE`) | 70 (the product owner's; m02_a's 47) | 16 / 1.07 (`PHASE_SEER`) | ms_priest |
| `seer slave@seer_zealots` (from m02_a's h_ec929d4c) | the Seer Zealots (2026-12-19, `SEER_SLAVE_ZEALOT_TYPE`) | 65 (the product owner's 2026-12-20; m02_a's 23) | 16 / 1.07 (`PHASE_SEER`) | ms_follower |
| `mp_lesser_priest` h_f32ff55a, `mp_seer_slave` h_e1248570 | Reloaded's own deathmatch characters (#832, Select Character's 32 and 33 since #843: the same tunings in reloaded/dm) | 70, 65 | 16 / 1.07 (`PHASE_SEER`) | ms_priest, ms_follower |

Their start-skill and end-skill sounds are empty. In Reloaded each is a type of its own and takes its
type's Phase as the Marine takes his Orbital Beam (`effect_skills::own_type_skill`); `BF_TEST_GIVE_SKILL=10`
gives the class to any character (the Priest's 16 and 1.07 unless given). The deathmatch Seer
Follower's block is 12 / 0.8 and the Shadoon's 25 / 1.67; the m02_a campaign types have skill-set 0,
so Reloaded's own gives the Seer Zealots' Lesser Priest and Seer Slave tuned copies of them with
the Seer Priest's block (16 / 1.07, `PHASE_SEER`: the product owner's request of 2026-12-19,
Reloaded's own choice of block for both, the Seer Slave's ms_follower being the Seer Follower's
body whose block is 12 / 0.8) and
portraits cut from their cut select pictures ([character-types.md](../character-types.md),
[testtools/the-squad.md](../testtools/the-squad.md)); their motion sets ms_priest and ms_follower
carry the MT 38 teleport transitions, so the Phase can run on both.

### The class (vtable 0x39c9a8, FUN_0013e980)

The factory FUN_0012e590 makes it for skill-set 10. The constructor copies game-options' `<phase>` block
(`<phase h_19b32aab="1" h_14141e05="1" h_e1a1d0fe="1" h_10cafd9e="h_e6c5afd7"/>`, line 182; its handler is
FUN_0019ec50; `bf/character.rs` `PhaseSkill`): the **move's moment** (skill+0x24, 1 s), the **fade-in**
(+0x2c, 1 s), the **fade-out** (+0x28, 1 s) and its **length** +0x30 = +0x24 + +0x2c, 2 s; the effect type
(h_e6c5afd7) stays in the settings (+0x3f0). The vtable's own slots: the toggle +4 FUN_0013ea00, the name
+0x4c 0x13e970 ("Phase", h_e0515390), the scope view +0xa8 0x2d5e40 (1: no scope frame), the update +0xc0
FUN_0013ea50; the rest is the base's: free to act always (+0x14 0x213690), not an attack skill (+0x10c
0x20e200), the drain the cost x dt (+0xbc 0x13c690), nothing on or off (+0x120 / +0x124 0x50b40).

### The toggle (FUN_0013ea00)

* **On:** a press does nothing and returns 0; only a dead owner's press switches it off (FUN_0010e3e0).
  The skill's ends are its own timer and death.
* **Off:** the gate FUN_0013ea90, then the start FUN_0013eb20, then the activate FUN_0010e470 (the on bit,
  the type's empty start sound, the on line) and return 2. The gate refuses, with nothing done:
  * unless his current MOTION has an **MT 38 transition** (+0x4c4). In the three Seers' sets the idles, the
    walk and run, the side and back steps, the crouch idle (the Shadoon's `idle_cautious`), the Shadoon's
    crouch walks and the dashes have one; the stand-to-crouch, the jumps, dodges, the slide, the stun, the
    knock-down, the deaths and the teleport MOTIONs themselves have none (Reloaded: standing or kneeling,
    not sliding, no hit reaction playing, no grenade in the hand: `has_transition`);
  * the overlay test (0x13eaf0-0x13eb05, as the Wrath's; Reloaded's whole `free_to_act`, as for the Wrath);
  * unless the stamina is **over the cost x the length**, 2 x the cost, strict (0x13eb0b `fcomp`): the
    Priest's 32, the Follower's 24, the Shadoon's 50 are refused (take02: refused at 31.60, on at 34.07).
* **The start** (FUN_0013eb20): the pick (below); with no start point free, **refused, nothing at all**: no
  cost, no fade, no effect, no line, no name (take03). With one, the fade-out over +0x28 (char+0x73c = 1 s,
  char+0x734 = 1), the effect at his place, the motion MT 38 (FUN_0012eab0(1): `teleport_start`) and the
  timer from 0.
* The return 2 asks for MT_TOGGLE_SPECIAL (45), which the motion system refuses: the MT 38 request is
  pending (char+0x748 bit 3). No take logged an MT 45. So Reloaded answers `Toggle::Now`, not the shared
  `Toggle::Motion`, which would play the Shadoon's MT 45 `get_back`. On in the press's own frame (take04's
  late on is the logging rig's, spec §0.11).

### The pick (FUN_0013eca0)

The destinations are the world's objects of type 14 whose vtable +0x3c says 1: the level's
**`<start-point>`s** (vtable 0x39eb60), not its `<direction-point>`s (0x10; mp1's four are the teleporter
pads). Reloaded has them in the level's order (`Arena::starts`, `start_names`). A point is **held** by a
character of the world's list (world+0x68: the dead too, the Seer himself too) whose node (its record
+0x24..+0x2c through the character's vtable +0x40: the root, `missile::root_point`, a corpse's ragdoll root,
`corpse_eater::body_point`) is within 1.5 m across (**dx² + dz² < 2.25**) and **3 m up or down** (|dy| < 3).
The free ones, in the level's order, are counted, and one is drawn by the game's LCG (the state at 0x46cfd8 x
0x19660d + 0x3c6ef35f, **mod the count**, 0x13ee1c). The destination is the point's place with **his own
rotation**: the point's facing is ignored, he keeps his.

Reloaded's systems: `watch_points` (before the controls, for the toggles an AI goal or `BF_TEST_NPC_SKILL`
sends ahead of the skills' frame, and again after the characters' step, before the skills' frame) lists the free
points into `Skill::free_starts` of each character with the Phase, over the player, the squad and the NPCs
(not an absent, a stand-in or a vaporised one); the toggle draws among them. The draws come from a copy of
the LCG of the Phase's own (`DRAWS`, from 0 at each map's start, play.rs `setup`), so a Phase doesn't move
the shots' or the chatter's draws: the game's state is the one every random choice shares (spec §4.4 left
the choice to the developer).

### The update (FUN_0013ea50, FUN_0013ebc0, FUN_0013eb70)

Every frame, after the drain: while on, FUN_0013ebc0. On the frame whose timer crosses the moment (`timer <
1 < timer + dt`) it calls the character's place (vtable +0x50) and FUN_0013eb70: **MT 40** asked for, the
fade from nothing back in (char+0x734 = 3, alpha 0, then the fade-in's 1 s and state 0) and the effect at
the new place. Then the timer counts the frame, and at the length (`2 <= timer`) the skill goes off
(FUN_0010e3e0: the type's empty end sound, the off line). So **on for 2 s**, draining the cost a second: the
Priest 100 -> 68, the Follower 76, the Shadoon 50 (take01 67.95, take04 75.65, take05 49.88). FUN_0010e500,
the base's update, holds the HUD's name while it's on.

* **Where he lands:** his **feet on the floor under the point** (Reloaded: `triggers::on_ground`): the point
  is 1 m up (take01 h_091cc859 at y 26.954, feet 26.000; take06 h_ff763cd6 at 20.884, feet 19.884), and he's
  on the floor by the next row, no fall. His facing is kept.
* **The camera** cuts to him there in one frame (take01, video 3.767): `Rig::cut`.
* **Dying:** the death handler (FUN_00115d50) switches the skill off in the frame of death, so the update
  never moves a dead Seer: one killed before the move stays where he fell, and the fade goes on as it was
  (play/character-fade.md: a Seer killed in his fade-out goes on fading out).

### The motions

The chain is the MOTIONs' own next-motions (mp_common's ms_priest, ms_follower and ms_shadoon; `aim` false,
`block-overlay` true): **`teleport_start`** (MT 38, h_eab2d2ec, its transition 0.2 s) -> **`teleport_idle`**
(MT 41) -> **`teleport_stop`** (MT 40) -> the idle. The move's MT 40 cuts the start or the idle short and
changes nothing in the stop. Their clips are `Sc_w1_teleport_*` alone:

| Seer | start | idle | stop | so |
|---|---|---|---|---|
| Follower | 0.933 s | 0.2 | 0.933 | the idle at the move, the stop from 1.0 s, the idle by 1.93 s |
| Priest | 0.567 | 0.033 | 1.333 | in the stop by 0.6 s, before the move; the idle by 1.93 s |
| Shadoon | 1.4 | 0.2 | 0.8 | the start cut at the move, the stop from 1.0 s, the idle by 1.8 s |

Reloaded plays them as the special use's chain is played (the clips are `Loaded::special_clips`' MT 38
variant, play_special_use.rs `clips`; `SkillKind::motion_chain`, `phase::posed`), over the whole body with
its root, the start blended in over FADE and the stop out over FADE. The chain's clock runs on past the off
until the stop ends. A character given the class by `BF_TEST_GIVE_SKILL=10` plays its own set's MT 38 chain
where its type has one loaded (Tex's is his Sentry disarm, `disarm_hi_*`, #145), else none: it fades and moves
standing. (The game would refuse a set with no MT 38 transition at the gate; `has_transition` doesn't read the
set.) The stance is the held weapon's, or the other one when the type has no clip of that one (the Seers'
are all `w1`: the game's lookup isn't traced past that).

### The effect (FUN_0013ec30)

The settings' effect type **h_e6c5afd7** (objecttypes-dm.xml line 1536, objecttypes-sdm_seers.xml line 350:
the ALE effect h_1d19ec0f `seerez`, alignment 0, and the sound h_01e79e0c, play-length 2.5), made unless
DAT_0046d064, its +0xe8's +0xc zeroed, **placed at the character's node** (the root, with his rotation;
`missile::root_point`) and run at user parameter 1 (FUN_0021c380), with **no owner**: placed, not attached.
At the press at his old place and at the move at his new one (play_phase.rs `show_rez`, through
play_effects.rs's spawn, `Rules::Game`). The sound h_01e79e0c is in **no multiplayer sound table** (only
the campaign Seer levels', m02_a's and the rest), so a deathmatch Phase is silent but for the shared chatter
line (spec §0.8). Reloaded plays the effect type's sound where the level's tables define it, as the effect
object does, so a deathmatch Phase is silent; a test session (`--test`) loads m02_a's data with the rest of
its weapon levels' (play_testmap.rs `load_weapon_data`), and there h_01e79e0c is heard at both places. The
spec's "at his feet's place" (§3.7) is the code's node: his root.

`seerez` is one cone, seerez_Cone.emt, over 0.5 s: about 30 particles **4.26-4.90 m out** (the cone's spawn
0x2aa190: MinRadius + r x (MaxRadius - MinRadius), r in [-1, 1), with MinRadius 4.58 and MaxRadius 4.90 at its
start, both shrinking to ~0.1-0.2 by 0.4 s) flying **in** at 11.9 m/s (slowing to 0 by
0.28 s), 0.6-1.5 s each, the small-flare quads (facing 3, additive by their colour) light blue turning purple
and up to 2.4 m: a white-blue flare gathering on him, then a purple haze through him (take01, both views).
Since #206 `ale_fx.rs` starts this effect's particles where the game's cone spawn (0x2aa190) puts them
(`GAME_SPAWNS`, `Compiled::spawned`); from the emitter, as Reloaded's own reading starts an unattached cone's,
they flew out along the ground from his root. `GAME_SPAWNS` matches the effect by its name, so the campaign's
`seerez` changed with it wherever it is started under the effect object's rules: the spawn-triggers' copies of
a `seerez` object (play_triggers.rs `spawn_copy`: 97 on m02_a, m02_b, m02_c, m04_a, m04_c, m05_d, m07_a, m07_b
and m07_c, m02_a's h_097939ae copying h_f6f2edf5 among them) and `BF_TEST_EFFECT`'s and the editor's now start
4.26-4.90 m out and fly in. That is probably more faithful there too, as 0x2aa190 is the game's spawn for every
cone, but it isn't compared with a campaign take. A level's placed `seerez` (`load_placed`) had the game's spawn
already, and every other effect is unchanged.

### Reloaded's own choices (spec §8: not filmed, the code doesn't settle them)

* **While the chain plays the Seer stands and holds his hands:** no move or turn from the stick, no dodge,
  jump or crouch, no aim or scope, no reload, switch, grenade or medkit, and an AI Seer holds fire
  (`holds_still`, `lets_act`, `holds_fire`, `bars_scope`; `hands_busy` takes the fire and the aim off the
  controlled one's input). The teleport MOTIONs have transitions to MT 40, MT_DIE0 and MT_JUMP_FALL only, so
  no walk or dodge can start from them, and they block overlays; whether the stick still turns him or a shot
  can leave isn't filmed.
* **The timer reaches its marks within 1e-4 s** (`reached`): the game's tests are exact, and at Reloaded's
  fixed frame times the f32 sum lands a hair under 1.0 and 2.0, which put the move or the off a frame late
  (the Priest's stamina at the off 67.47 where take01 shows 67.95).
* **A press that starts the Phase stands a kneeling Seer up** (the chain ends in the standing idle).

### Keys and test hooks

* V, or `BF_TEST_SKILL=<s>[,<s>...]`; the Seer himself is any squad slot of a test session that holds his
  type: `BF_MAP=mp1 BF_TEST_SQUAD_SLOT="0.3,me,h_1a552c2a"` (the Priest; `h_ec4569c4` the Follower,
  `h_f1dead6f` the Shadoon), on mp1 the takes' map (`bf_play --test`).
* **`BF_TEST_PHASE_POINT=<index|h_name>`**: the pick takes that start point (its place in `Arena::starts`,
  0-based, or its name) when it is free, as the xemu takes seeded the game's LCG; a held one leaves it to the
  draw. mp1's h_091cc859 is 10, h_ff763cd6 1.
* `BF_TEST_STAMINA=31.6@<s>` (take02's refusal), `BF_TEST_GIVE_SKILL=10[,<cost>[,<recovery>]]`.
* An outside view: an NPC Seer, `BF_TEST_NPC="0.5,h_1a552c2a,neutral,dummy,<x>,<z>,<y>"` with
  `BF_TEST_NPC_SKILL=1,<s>` (the command path an AI's toggle takes). Give the `y` near his floor: the NPC's
  floor is searched under it, 50 m over the player by default, which on mp1 is a roof. The recipe below:
  the player at the takes' place looking at him, `BF_TEST_GOTO=-45.2,-18.5,-45.2,-17.8`,
  `BF_TEST_NPC="0.5,h_1a552c2a,neutral,dummy,-42.8,-12.0,27.5" BF_TEST_NPC_SKILL=1,2.0 BF_TEST_PHASE_POINT=10`.
* `BF_SKILL_LOG=1`: the press and its answer, each refusal and why (no MT 38 transition, busy, the stamina
  not over 2 x the cost, no start point free, on already), the pick (the point, its index, how it was found:
  the hook's or the draw's, of how many free), the fade-out and the chain's clips, each clip's end, the move
  (the point, the distance, the feet against the point's height, the facing, what MT 40 cut), and every frame
  of the Phase the timer, the alpha and its state, the feet, the stamina and the chain's clip.

### Verified (#206)

`cargo build --bins` (no warnings) and `cargo test`: `phase::tests` (the gate's strict stamina test and a
refusal showing nothing, no point free refused, a press while on refused, the held test's 1.5 m and 3 m
bounds, the free list in the level's order, the LCG's draws, the hook's index and name, the chain's steps
through the three clips with a missing one skipped, the move in the frame the timer reaches 1 s and the off
in the frame it reaches 2 s at 15, 30 and 60 fps), `char_fade::tests`,
`effect_skills::tests::the_phase_is_dispatched`, `character::tests::the_phase_block_is_the_shipped_one`.

In the game on mp1 (`--test`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SKILL_LOG=1`, the Seer in slot 0 at take01's place
`BF_TEST_GOTO=-42.8,-12.0,-42.8,-12.0`, `BF_TEST_SKILL=2.0 BF_TEST_PHASE_POINT=10`, 30 fps captures):

| | Reloaded | the takes |
|---|---|---|
| on | in the press's frame, timer 0.033, alpha 0.967 | take01 0.971 at 0.029 s |
| the Priest's chain | `teleport_start` 0.567 s, `teleport_idle` (0.033) passed, `teleport_stop` from 0.6 s, the idle at 1.93 s | spec §6 |
| the move | the frame the timer reaches 1.000: 5.07 m to h_091cc859, feet y 26.00 (the point 26.95), facing kept, alpha 0, MT 40 "teleport_stop playing already (0.40 s in)" | take01: feet 26.000, the cut at video 3.767 |
| the off | timer 2.000, alpha 1.000; the Priest's stamina 68.00, the Follower's 76.00, the Shadoon's 50.00 | take01 67.95, take04 75.65, take05 49.88 |
| the Follower | the start over 0.933 s, the idle, cut to the stop at the move, the idle at 1.93 s | take04 |
| the Shadoon | the start cut to the stop at the move, the idle at 1.8 s | take05 |
| the gate | `BF_TEST_STAMINA=31.6@1.95,33.9@4.95 BF_TEST_SKILL=2.0,5.0` (15 fps): refused at 31.60 ("not over 16 x 2 = 32"), no cost, no fade, no effect; on at 33.97, off with 1.97 left | take02: refused at 31.60, on at 34.07 |
| no point free | a frozen neutral NPC on each of the 16 points (`BF_TEST_NPC` x16): refused, "no start point free", the stamina 100 | take03 |
| one point free | 15 held: "drawn: 0 of the 1 free", h_091cc859 | |
| his own point | the Priest standing on point 5, `BF_TEST_PHASE_POINT=5`: "isn't free", drawn 13 of the 15 free, point 14 h_08aa8472, 45.99 m, feet 35.33 (the point 36.33) | §4.3 |
| pressed running | `BF_TEST_GOTO=-42.8,-24.0,-42.8,-2.0 BF_TEST_SKILL=1.5`: he stops for the chain, moves at 1 s, the off at 2 s (68.00), and runs on once the chain is over | |
| an NPC Seer | the recipe above: seen from Tex, the streaks gathering, the flare and the purple haze, gone, the same at h_091cc859 | take01's outside view |
| the sound | a deathmatch, `BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=0.5,-,0 BF_TEST_GIVE_SKILL=10 BF_TEST_SKILL=2.0 BF_SOUND_LOG=1` (Tex given the class; his own MT 38 chain): the on and off lines' "sound none" and the chatter line, nothing else; in the `--test` session h_01e79e0c at the press and the move (above) | §0.8: none |

The frames: the Phase label and the white bar from the press's frame, the body fading out through the start,
the effect's blue streaks closing on him and the white-blue flare, then the purple haze, the camera cut to the
point at the move (frame 90 at 30 fps) and the fade-in there with the effect, as take01's two views. Against
main's build (0edfbb4): Hawk's Stealth (`BF_CHARACTER=2 BF_TEST_SKILL=2.0,6.5`), the Wrath of Garner (the
Shaman in slot 0, `BF_TEST_SWEEP=180 BF_TEST_SKILL=2.5`) and a deathmatch with bots (`BF_DEATHMATCH=1
BF_MATCH=0.5,-,3`) give the same frames, none different.

### Open and not done

* **The effect's own climb**: `seerez.app`'s transform curve (y 0.04 -> 8.53 over 2 s) isn't applied by
  Reloaded's ALE runtime, so the purple haze stays lower than take01's; its size and brightness aren't
  measured against the takes (a follow-up of the effects' exact measurements).
* **The shadow** doesn't fade with him (play/character-fade.md, "Open").
* **The draw's state** is Reloaded's own copy of the LCG from 0, so an unforced pick isn't take06's: the takes
  seeded the game's state, and `BF_TEST_PHASE_POINT` stands in for that.
* **An NPC Seer's stamina** refills while his Phase is on (play_enemies.rs `refill` refills an NPC's stamina
  whatever the skill does; the off showed 70.10 where the player's 68.00): the NPCs' refill, not the Phase's.
* **The campaign's `seerez`** changed with the Phase's (`GAME_SPAWNS` goes by the name, above, "The effect"):
  its spawn-trigger copies now start 4.26-4.90 m out and fly in; not compared with a campaign take.
* **Not filmed**: the stick, a shot or a grenade during the chain (Reloaded holds them), a Seer killed in his
  fade (the death handler's off and the fade going on are the code's, not checked against a take), the Seer
  Coven's three types (the same block, not run).
* **Not run**: a corpse holding a point (`watch_points` takes a dead character's node from its ragdoll root,
  `corpse_eater::body_point`; the held test itself is unit-tested).
* The Shadoon's start clip's root motion moves him 0.03 m after the move; the takes show none to compare.
