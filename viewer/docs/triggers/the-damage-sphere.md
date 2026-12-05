*Part of [triggers/](README.md).*

## The damage sphere (#488)

`src/bf/triggers.rs` (`H_DAMAGE_SPHERE`, `PlateDamage`), `src/bin/play_triggers.rs` (`detector_update`,
`inside`) and `src/bin/play_damage_plate.rs` (`plate_damage`, `deal`: the damage plate's module, which runs
both damage classes). The class `trigger_damage` (0x1e966ec0), element h_0adb4e81
(`damage-proximity-detector`, the name recovered by hashing), is a **proximity detector that hurts what is
in its ball** while it's enabled, as [the damage plate](the-damage-plate.md) is a plate detector that hurts
what is in its box. From default.xbe: the trigger factory FUN_0020a620 (0x20a82f -> 0x20a8ff) makes it as a
0x12c-byte object, FUN_001fa680, vtable 0x396530 (radius 5, amount 0, falloff 0 and damage-type 1 by its
constructor, 0x1fa68d). Its parser FUN_001fa740 runs the proximity detector's FUN_001fa520 (`radius`,
h_1d05c4b2, +0x118), then reads `damage-type` (h_147dc0d0, +0x128), h_e022d922 (the falloff, +0x124) and
h_18499bb9 (the amount a second, +0x120) into the damage block at this+0x11c. Its link (0x1fa2c0, the
proximity detector's) makes the Ipion sphere of `radius` that is its phantom (FUN_001fa330); its update
(0x1fa7e0) is the detector's (FUN_001f9680) and then FUN_001f8510, the function the plate's update calls,
on its block; its falloff radius (vtable +0x64, 0x1f8890) is its `radius`. (#228 filed the plate's
addresses as the sphere's and the sphere's as the plate's, and #236's table copied them; #487 put the
plate's right, this ticket the sphere's and the table.)

**What the demo does.** `bf/triggers.rs` reads it as `Class::Detector` with `Volume::Sphere(radius)` and the
plate's `PlateDamage` block, so everything the damage plate does after "who is in the volume" is the same
code ([the damage plate](the-damage-plate.md): the occupants' list from their first frame in until 0.2 s
after they leave, the amount x the falloff x dt, the handler's difficulty step and type factor, the first
hit through `hurt` and the rest straight off the hit points, the death thrown straight up, #366). What
differs is the volume: a plate's occupants are the bodies that touch its box (`touches`, a guess for the
game's bone bodies); a sphere's are the proximity detector's (`inside`: the demo's body, an upright
cylinder 0.4 m in radius and 1.9 m tall, counts when its axis, between 0.4 and 1.5 m above the feet, comes
within the ball's radius + 0.4 of its middle). One change in `detector_update` keeps the two apart (the
plate's test is for boxes alone); the hits' log line names the trigger's kind ("a damage sphere") and
its rate.

**The 41 in the data** (`<h_0adb4e81>`, 11 levels; the filter `enable-any-squad` is h_19656b35, `enable-any-character`
h_115c7b01; the types are the game's DTYPE_ numbers: 1 BALLISTIC, 2 BLADED, 5 FLAME, 10 EXPLOSION):

| Level | Spheres | `radius` | A second (type) | Filter, start |
|---|---|---|---|---|
| m09_b | 7 | 5 | the doors' pairs, a weak and a strong one: B0 10 + 409 and B2 20 + 409 BLADED, B1 20 + 1000 EXPLOSION; `trigger_damage614`, the bug swarm's, 10 BALLISTIC | squad types; B1's any character, disabled at the start |
| m09_c | 6 | 5 | C0 and C1 10 + 409 BLADED, C2 10 + 100 BALLISTIC | squad types, enabled |
| m02_a | 10 | 4-5 | 30-50: eight BALLISTIC, two FLAME (the fire pits) | squad types, enabled |
| m04_a / m04_c | 4 / 3 | 3-4.8 / 5.5 | 40 FLAME / 50 FLAME twice and one of 0 | squad types, enabled |
| m07_b / m07_c / m02_c | 3 / 3 / 1 | 6 / 5 / 5 | 50 / 20 / 50 FLAME | squad types, enabled |
| e05 | 2 | 4 and 18 | 0.25 and 100 BALLISTIC, falloff 1 (linear to the radius: the only two with a falloff) | no filter flag (every character passes); disabled, their own entries enable them on DESTROYED and disable them on TIMER_PULSE |
| m01_b / m05_y | 1 / 1 | 3 / 3.25 | 25 / 25 FLAME | any character; disabled, ENTER_DETECTOR enables |

**Who is hurt** is the trigger's filter (FUN_001fb980, `Filter`): `enable-any-squad` is a character whose
*type* has the squad bit (h_e78efbb2): the player and the AI squad mates, whatever their team; an enemy, or
an NPC of another type, takes nothing (a Shrike Soldier standing 1 m in front of B2's plane, inside both of
its balls, was hurt by neither); an enemy of a squad type (a Tex on the enemy team) would be. `any
character` hurts every one: B1's pair, e05's, m01_b's, m05_y's. The victims are looked up among the
controlled character and `Squad`, which holds the AI squad mates and every NPC and enemy the test tools
and the spawn-triggers made, so an any-character sphere reaches them; each takes its own side's step of
the handler (0x125600, `Difficulty::step`): the squad and neutrals x(1 + 0.1 n), every enemy-side team
x(1 - 0.1 n), n the difficulty (STANDARD -4: the squad x0.6, enemies x1.4; HARD x1.0; BRUTAL the squad x1.4).
Nobody is hurt while the world's cutscene bit is set (the handler's early exit; a script's 122 sets it, 123
clears it).

**What a zone deals** (the leads' table, todo/m09-axe-doors/leads.md §3.3, which the runs below
reproduce; on STANDARD the squad takes x0.6):

| Zone | A second | On the squad (STANDARD) | Brutus (105 hit points) dies in |
|---|---|---|---|
| weak only: B0, C0, C1 (10); B2 (20) | 10; 20 | 6; 12 | 17.5 s; 8.8 s |
| strong and weak: B0, C0, C1 | 419 | 251.4 | 0.42 s |
| B2 | 429 | 257.4 | 0.41 s |
| C2 | 110 | 66 | 1.59 s |
| B1, the player | 1020 | 612 | 0.17 s |
| B1, an enemy or an NPC of another type | 1020 | 28 in the weak zone, 1428 in the strong one | at once |

### The blade doors

Seven doors in m09_b, m09_c and m09_x ([maps/doors-and-gates.md](../maps/doors-and-gates.md): the axe turns
as the anim-trigger plays it), and a pair of spheres at each of six (X0, in m09_x, has none): a weak one (10
or 20 a second) and a strong one (409, or 100 for C2, or 1000 for B1). Their centres are 1.4-3.7 m from the
door's plane (the leads' §3.2 table: the strong one the further), on the side of it away from the nav
floor, so a ball reaches 1.7-3.9 m onto the side the squad comes from (the leads' figures for a body on
the nav floor; the demo's are under "Not done"). **The spheres don't follow the axe**: they stand still and
the rate is steady (the "blade" is for show; `trigger_damage` never reads the clip). Switching:

* **B2, C0, C1, C2: always on** (no entry can match their signals, FUN_001feb60).
* **B0: both start enabled**, each with entries ENTER_DETECTOR -> ENABLE and EMPTIED_DETECTOR -> DISABLE
  from the plate-detector `detector_plate840` (h_1aec04b1, 4 x 4 x 4, squad types, 1.5 m in front of the
  door and turned with it): off when the last squad member leaves the plate's box, on again when one steps
  in. The box reaches 5.5 m from the plane, beyond either ball, so it makes no difference in play.
* **B1: both start disabled** (BF_TRIGGER_LOG: "(disabled)"), the same two entries, from the proximity
  detector `detector_prox814` (h_0127f68e, radius 8, any character, at (-393.85, -4.7, 120.23)) through the
  router `trigger_router815` (h_0e2fd2d6, which passes every event on): the spheres are on only while some
  character is within 8 m (+ the body's 0.4) of that point, the player, a squad mate, an enemy or an NPC.
  The marine of m09_b's opening cutscene is one: `m09_b_startup` (12.035 s) walks `m09_npc_confed_marine_3`
  to a point 0.1 m in front of B1's plane and clears the cutscene bit at 9.0 s; the marine enters the
  detector at 9.20 s, the weak ball at 9.93 s and the strong one at 10.13 s and is dead at 10.20 s
  (a squad-side NPC: x0.6, 12 then 612 a second, his 73 hit points), under the script's camera shake
  (10.0 s), blood decals (10.0-11.0 s) and the red fade.

### m09_b's bug swarm

`trigger_damage614` (h_e30bdb31, radius 5, BALLISTIC 10, squad types, enabled) is carried over the squad by
the level's `m09_b_bug_path` script ([cutscenes.md](../cutscenes.md), "Attachments and objects on paths":
`Triggers::set_transform` moves a detector's volume with it). It takes 10 x 0.6 = **6 a second** off each
squad member it passes, the one live measurement of the class: #82's take01 logged Brutus standing at
m09_b's start going 105.00 -> 92.34 over 2.17 s, 5.5-6.6 a second (mean 6.0). The demo's, from m09_b's start
on STANDARD: 0.40 a frame at 15 frames a second, Brutus 30 frames (12.0 hit points, 24.07-26.0 s of the
demo's clock), Flint 25, Tex 19, Hawk 14, as it passes over each. (The take's clock puts Brutus's 2.17 s at
22.2-24.4 s, the demo's at 24.07-26.0 s: about 1.9 s apart. What the two clocks count from isn't settled,
and the swarm's timeline is the path script's, not this class's.)

### Verified (#488)

`BF_COMBAT_LOG=1` (the hits: trigger name, its rate and type, this frame's share, the total so far, the
distance and the hit points left; the first of each trigger on a character with its factors) and
`BF_TRIGGER_LOG=1`; Brutus (`BF_CHARACTER=brutus`, 105 hit points) walking in at 15 frames a second
(`BF_TEST_GOTO=<x>,<z>,<x2>,<z2>,<height>`: the height puts him on the floor under the doors' roof),
`BF_DIFFICULTY=standard` unless said:

* **B2** (`BF_MAP=m09_b BF_TEST_GOTO=-1.89,-331.28,2.33,-327.03,9.5`): nothing for the first 1.5 s; from 1.53 s
  `trigger_damage622` 0.80 a frame (12 a second), from 1.73 s `trigger_damage591` 16.36 more: 17.16 a
  frame = 257.4 a second; Brutus dead at 2.07 s (the log's "a damage sphere 27.27 x STANDARD (n -4) squad
  0.60 x type 2 1.00 = 16.36"). `BF_DIFFICULTY=hard`: 1.33 and 27.27 a frame (20 and 409 x1.0), dead at 1.93 s;
  `brutal`: 1.87 and 38.17 (x1.4), dead at 1.87 s.
* **C0** (`BF_MAP=m09_c BF_TEST_GOTO=-85.60,-236.64,-92.70,-229.59,9.5`, from the open side): 0.40 a frame
  (6 a second) from 2.07 s, +16.36 from 2.27 s = 16.76 (251.4 a second), dead at 2.67 s (0.40 s in the strong
  zone). **C2** (`BF_TEST_GOTO=269.47,136.25,279.47,136.26,11.0`): 0.40 from 2.00 s, +4.00 from 2.20 s = 4.40
  (66 a second), dead at 3.73 s (1.53 s in the strong zone). **B0** (`BF_TEST_GOTO=-112.31,-336.35,-120.77,
  -344.87,9.5`): 0.40, then +16.36, dead at 2.87 s; `detector_plate840` sends ENTER_DETECTOR to both spheres at
  2.07 s and EMPTIED_DETECTOR (both DISABLE) at 2.87 s.
* **The rate is steady and stops with the occupancy**: Brutus standing in C2's weak ball (nothing else) takes
  0.40 on every frame; walking out of it (`BF_TEST_GOTO=277.5,136.25,260,136.25,11.0`), the hits run on
  for the detector's 0.2 s (the occupant leaves on the third frame outside: 3 frames at 15 a second, as
  the plate's) and stop.
* **Who**: `--test BF_MAP=m09_b BF_TEST_GOTO=0.50,-328.88,0.50,-328.88,9.5 BF_TEST_WARP=0.3,tex,1.21,-329.30,0,9.5
  "BF_TEST_NPC=0.2,shrike soldier,enemy,frozen,1.62,-327.74,9.0"` (Brutus and Tex in B2's weak ball alone, a
  frozen Shrike Soldier 1 m in front of the plane, in both): Brutus and Tex take 0.80 a frame each, the
  Shrike nothing, the strong sphere nobody.
* **B1** (`BF_TEST_GOTO=-405.6,126.4,-395.19,120.40,-3.0`): both spheres "(disabled)" in the log;
  `detector_prox814` sends ENTER_DETECTOR to `trigger_router815` at 2.00 s, which sends it to both (ENABLE);
  Brutus takes 0.80 a frame from 2.40 s (12 a second) and 40.00 more from 2.53 s (612 a second), dead at
  2.67 s; the detector's EXIT and EMPTIED then reach both (DISABLE). Tex, following, walks in at 7.47 s and
  dies the same way. Two frozen Shrike Soldiers (an enemy team, 73 hit points, `--test` and
  `BF_TEST_NPC`) 2.0 and 1.0 m in front of the plane: the first takes 1.87 a frame (20 x1.4 = 28 a second),
  the second 93.33 (1000 x1.4 more) and is dead on the first frame; their own entry into the 8 m detector
  switched the spheres on at 0.33 s.
* **The cutscene bit**: a Shrike Soldier put in B1's strong zone at 0.5 s of m09_b's own start (the opening
  script's 122 on at 0.0 s, 123 at 9.0 s) takes nothing while the bit is set and dies on the first frame
  after it clears (8.93 s of the player's clock, the script's 9.000); m09_b's natural start, with nobody
  in a zone, hurts nobody before the marine does (9.93 s).
* **m02_a** (`BF_MAP=m02_a BF_TEST_GOTO=-244.8,-7.4,-244.8,-7.4`): `trigger_damage935` (h_11044418,
  BALLISTIC 30) hurts Brutus 1.20 a frame = 18 a second (30 x0.6), from the first frame.
* **The falloff**: e05's `trigger_damage276` (radius 18, BALLISTIC 100, falloff 1), enabled by `BF_MAP=e05
  BF_TEST_GOTO=43.0,37.5,43.0,37.5 "BF_TRIGGER_FIRE=trigger_damage276,DESTROYED,0.5"`: Brutus 10.25 m from its
  middle takes 1.72 a frame = 100 x (1 - 10.25 / 18) x 0.6 / 15. The other 39 are flat. The other levels' spheres
  (m01_b, m04_a, m04_c, m05_y, m07_b, m07_c, m02_c) load and list as the data has them (BF_TRIGGER_LOG), nobody
  in them.
* **The bug swarm**: m09_b's start for 32 s, as above: 6 a second.
* **Nothing moved elsewhere**: against main's build at bfd30c5, the same hooks, 0 frames differ in e34 (60),
  sdm_e34 (60), the tutorial (90), the tutorial's damage plate (60: 0.80 a frame as before) and m09_b's
  first 8 s (120, the spheres in the data and nobody in them).

Unit tests: `bf/triggers.rs` reads a sphere as a ball with its damage block and the constructor's
values (`a_damage_sphere_is_a_ball_that_hurts`) and the hashes (`the_damage_classes_are_told_by_their_hashes`);
`play_damage_plate.rs` pins the demo's edges at B2 (`the_blade_doors_balls_reach_so_far_in_front_of_the_plane`)
and the falloff radius (`the_ball_falls_off_to_its_radius`).

### Not done, and what footage would settle

* **Where the zones begin, against the game's own body** (the shot M2 of todo/m09-axe-doors/shotlist.md,
  unfilmed). The game tests the character's Ipion bodies against the sphere; the demo's stand-in is the
  cylinder (above), so the zones' edges are the demo's, **a guess**. At B2 the demo's floor under the door
  is at y 6.39 (the ground a test NPC finds there), 1.6 m under the 7.99 the leads took from nav points
  6-14 m away, so the demo's weak ball takes a body walking the door's axis from about 3.2 m in front of
  the plane and the strong one from about 1.8 m (the leads' table: 3.91 and 2.50 at 7.99; the same test
  at 7.99 gives 3.83 and 2.42); at B1 (floor -8.83) about 2.5 and 1.6 m (the leads' 2.61 and 1.69). The
  rates and the switching don't depend on this.
* **The death at a door**: its look, sound and what the game does next (the shot M3). The demo's kill
  is #366's: a bare record, no direction, so the body is thrown straight up by the up-kick alone (the
  shove's size is the plate's formula, [the damage plate](the-damage-plate.md): at a strong zone's rates it is
  past its cap of 75 N s a body); whether the game's body is thrown, falls where it stands or is pulled
  into the axe isn't known. The marine's death at B1 is unfilmed too (the take shows the blood, not his
  hit points).
* **Who** (S1): the squad mates' hurt and the enemies' not, and B1's any-character filter, are read from
  the filter and run as the code has them; no take shows an AI squad mate or an enemy at a door.
* The HUD's damage direction indicator and the health bar's flash (the plate's list,
  [not-done-here.md](not-done-here.md)); the look of a FLAME zone's burn on a body (m02_a's fire pits,
  m04's: the hit is the same bare record with the type's factor).
* **The squad mates walk into B1's zone** (Tex followed Brutus in and died): the demo's AI knows no
  hazard; whether the game's does isn't traced.
