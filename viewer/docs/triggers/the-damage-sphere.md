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
within the ball's radius + 0.4 of its middle). Who is at the controls of the player's hummer or chopper is in
either where he sits ([the damage plate](the-damage-plate.md)). One change in `detector_update` keeps the two apart (the
plate's test is for boxes alone); the hits' log line names the trigger's kind ("a damage sphere") and
its rate.

**What a hit does to an NPC's brain** (found by the review of #488's third round, fixed in the fourth). FUN_001f8510's record has **no
attacker** (+0x14 = 0), and the brain's damage handler (0x3dce0, [code-map/ai.md](../code-map/ai.md))
asks for one: after it pushes the amount on the 2.7 s damage record, a brain that knows no enemy (brain+0x3c4
bit 7) leaves a null attacker (or one of its own squad) with nothing posted, where any other attacker posts
EVT_DAMAGED_NO_ENEMIES (the demo's knockdown or stun, [enemies.md](../enemies.md)); a brain that knows an enemy
posts EVT_DAMAGE_HEAVY (the record's total over half its hit points) or EVT_DAMAGE_LIGHT, whoever hit it. The
demo has it as `Cause::null_attacker` (play_chatter.rs), set only by `Cause::trigger`, a damage trigger's
record (`deal`): `take_hit` hands it to `enemies::damaged`, and `posted_event` (play_enemies.rs) says what is
posted. A grenade's record names its thrower and a turret's bolt its weapon (#492), so they keep their reaction;
whether a blast nobody caused (FUN_0021ade0's +0x14) has a null attacker hasn't been read, and the demo keeps it too
(`--test BF_MAP=e34 BF_TEST_EXPLOSION=enemy` on a Shrike Heavy dummy that knows no enemy: EVT_DAMAGED_NO_ENEMIES
-> EVT_USER2 at 1.27 s and a knockdown drawn at 1.60 s, the same lines and the same 60 frames as main's
7531864). So m09_b's
marine, who knows no enemy, takes the spheres' hits standing (the log: "no enemy known and no attacker on the
record: nothing posted (0x3dce0)", as does a Shrike dummy put in B1's weak ball), and a Shrike Soldier set to
fight put there gets EVT_DAMAGE_LIGHT from the first hit ("record 1.9 of max 73: light"). Only that first hit
reaches the handler: "Not done".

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
| B1, a character on an enemy team (x1.4) | 1020 | 28 in the weak zone, 1428 in the strong one | at once |
| B1, a squad-side or neutral NPC, like the marine (x0.6) | 1020 | 12 in the weak zone, 612 in the strong one | 73 hit points: 6.1 s in the weak zone alone, 0.12 s in the strong one |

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
  toward `alert_point1`, a point 0.1 m in front of B1's plane, and clears the cutscene bit at 9.0 s, three seconds
  before the script ends, so from 9.0 s the spheres can hurt him. He is on team 0 (`alignment-type` 0, the
  squad's row): the handler gives him the squad's x0.6 on STANDARD, not an enemy's x1.4, so 12 a second in the
  weak ball and 612 in the strong, on his 73 hit points. **The game's marine** stops just inside the weak ball
  and dies about 0.6 s after the script ends (about 12.6 s of script time: todo/m09-axe-doors/marine-answer.md,
  #40 take05, #82 take01); what moves him into the strong ball is open (an xemu take is planned). **The demo's,
  since #337's walk, stops where the game's does but outlives it**: he stops 1.7 m short of the point, in
  the weak ball alone, is hurt from 10.6 s of the player's clock (12 a second) and stands through it (the
  spheres' record has no attacker and he knows no enemy: nothing is posted, so no knockdown), is alive on 55
  of his 73 hit points when the script ends at 12.035 s, and dies at 16.7 s, some 4 s after the game's.
  "Verified" has his numbers, "Not done" the difference.

### m09_b's bug swarm

`trigger_damage614` (h_e30bdb31, radius 5, BALLISTIC 10, squad types, enabled) is carried over the squad by
the level's `m09_b_bug_path` script ([cutscenes.md](../cutscenes.md), "Attachments and objects on paths":
`Triggers::set_transform` moves a detector's volume with it). It takes 10 x 0.6 = **6 a second** off each
squad member it passes, the one live measurement of the class: #82's take01 logged Brutus standing at
m09_b's start going 105.00 -> 92.34 over 2.17 s, 5.5-6.6 a second (mean 6.0). The demo's, from m09_b's start
on STANDARD: 0.40 a frame at 15 frames a second, Brutus 30 frames (12.0 hit points, 24.13-26.07 s of the
demo's clock), Flint 23 (24.27-25.73 s), Tex 18 (25.00-26.13 s), Hawk 12 (25.20-25.93 s), as it passes over
each (measured again on the fourth round's build: the squad's rest positions moved about 0.5 m when #337's
walks went in, so the first rounds' 25, 19 and 14 for Flint, Tex and Hawk no longer hold; the rate is
unchanged). (The take's clock puts Brutus's 2.17 s at 22.2-24.4 s, the demo's at 24.13-26.07 s: about 1.9 s
apart. What the two clocks count from isn't settled, and the swarm's timeline is the path script's, not this
class's.)

The script is played **looped** (its script-trigger's command 1, started by FIRST_UPDATE and never stopped), so the
path and the sphere on it come round again every 30.067 s (the script's 30.051 s and under one tick) and the squad
is passed again: since #443 the demo does it, Brutus's 30 hits (12.0 hit points) at 24.13, 54.20, 84.27, 114.33 and
144.40 s, 30.06-30.07 s apart, the other three the same each pass (Flint 23-25 hits, Tex 18, Hawk 12-13;
[cutscenes.md](../cutscenes.md) "Looped scripts"). The take of #443 (take05) has the squad's hit points dropping
once a pass, 30.0-30.3 s apart, on the retail game. Before #443 the swarm passed once.

Its own entry is DESTROYED (signal 6) -> DISABLE (action 3), with `<h_0b6b92ba objects="h_e6ff180c">`
(levels-m09_b.xml 12866-12872): it listens to the game-object h_e6ff180c (levels 1814, at (-421.64, 11.04,
135.67), which also carries `trigger_radar655`'s radar contact), and when that object is destroyed the swarm's
damage goes off. The demo runs the entry as any trigger's (`BF_MAP=m09_b "BF_TRIGGER_FIRE=@h_e6ff180c,DESTROYED,1.0"
BF_TRIGGER_LOG=1`: "trigger_damage614 (damage-sphere) disabled on DESTROYED" at 1.00 s); whether a weapon can
break that object in the demo isn't checked here.

### Verified (#488)

`BF_COMBAT_LOG=1` (the hits: trigger name, its rate and type, this frame's share, the total so far, the
distance and the hit points left; the first of each trigger on a character with its factors) and
`BF_TRIGGER_LOG=1`; Brutus (`BF_CHARACTER=brutus`, 105 hit points) walking in at 15 frames a second
(`BF_TEST_GOTO=<x>,<z>,<x2>,<z2>,<height>`: the height puts him on the floor under the doors' roof),
`BF_DIFFICULTY=standard` unless said. The first round ran on main's bfd30c5; after merging main (830b171) the
B2, B0, C2 and B1 runs below were repeated with the same hooks and give the same numbers, and again after
merging #337 (7531864: the trigger lines and the hits of B2, B0, C2, B1 and the swarm's switch-off are
identical to the second round's, run for run), and once more after the fourth round's change (the null
attacker, above: the damage lines of the same five runs hash the same as the third round's):

* **B2** (`BF_MAP=m09_b BF_TEST_GOTO=-1.89,-331.28,2.33,-327.03,9.5`): nothing for the first 1.5 s; from 1.53 s
  `trigger_damage622` 0.80 a frame (12 a second), from 1.73 s `trigger_damage591` 16.36 more: 17.16 a
  frame = 257.4 a second; Brutus dead at 2.07 s (the log's "a damage sphere 27.27 x STANDARD (n -4) squad
  0.60 x type 2 1.00 = 16.36"). `BF_DIFFICULTY=hard`: 1.33 and 27.27 a frame (20 and 409 x1.0), dead at 1.93 s;
  `brutal`: 1.87 and 38.17 (x1.4), dead at 1.87 s.
* **C0** (`BF_MAP=m09_c BF_TEST_GOTO=-85.60,-236.64,-92.70,-229.59,9.5`, from the open side): 0.40 a frame
  (6 a second) from 2.07 s, +16.36 from 2.27 s = 16.76 (251.4 a second), dead at 2.67 s (0.40 s in the strong
  zone). **C2** (`BF_TEST_GOTO=269.47,136.25,279.47,136.26,11.0`): 0.40 from 2.00 s, +4.00 from 2.20 s = 4.40
  (66 a second), dead at 3.73 s (1.53 s in the strong zone). **B0** (`BF_TEST_GOTO=-112.31,-336.35,-120.77,
  -344.87,9.5`): `detector_plate840` sends ENTER_DETECTOR to both spheres at 2.07 s; 0.40 a frame from 2.33 s,
  +16.36 from 2.47 s, dead at 2.87 s. Its EXIT_DETECTOR and EMPTIED_DETECTOR (both DISABLE) come three frames
  (0.2 s) after the death, and the log prints them as 2.87 s too: its clock is the controlled character's own
  (`Player::sim_time`, which `step_player` stops adding to when he is dead, play.rs).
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
  2.67 s; the detector's EXIT and EMPTIED then reach both (DISABLE: three frames after the death, by the
  demo's rule that the dead leave a detector, **a guess**, "Not done"). Tex, following, walks in at 7.47 s and
  dies the same way. Two frozen Shrike Soldiers (an enemy team, 73 hit points, `--test` and
  `BF_TEST_NPC`) 2.0 and 1.0 m in front of the plane: the first takes 1.87 a frame (20 x1.4 = 28 a second),
  the second 93.33 (1000 x1.4 more) and is dead on the first frame; their own entry into the 8 m detector
  switched the spheres on at 0.33 s.
* **The cutscene bit**: a Shrike Soldier put in B1's strong zone at 0.5 s of m09_b's own start (the opening
  script's 122 on at 0.0 s, 123 at 9.0 s) takes nothing while the bit is set and dies on the first frame
  after it clears (8.93 s of the player's clock, the script's 9.000); m09_b's natural start, with nobody
  in a zone, hurts nobody before the marine (a squad-side NPC, x0.6) walks into the weak ball, at 10.60 s of the
  player's clock (the next bullet).
* **The victims' list restarts when a sphere is enabled** (the review of #488's first round: it only did when a
  hit came on the enabling frame, which a sphere enabled while empty never has). `--test BF_MAP=m09_b
  BF_TEST_GOTO=-397.0,121.5,-397.0,121.5,-3.0 "BF_TEST_WARP=2.0,brutus,-405.6,126.4,0,-3.0;5.0,brutus,-399.5,122.9,0,-3.0;6.5,brutus,-397.0,121.5,0,-3.0"
  BF_COMBAT_LOG=1 BF_TRIGGER_LOG=1`: Brutus stands in B1's weak ball (hurt from 0.07 s, the first hit's factors
  line and `hurt`), is warped out of the 8 m detector at 2.0 s (both spheres off at 2.13 s), to a point inside
  the detector and outside both balls at 5.0 s (both on again at 5.20 s, empty), and into the weak ball at 6.5 s.
  Before: the hits at 6.53 s carried on the first enabling's total ("25.60 so far") with no factors line and no
  `hurt`; now they start afresh ("0.80 so far", the line and `hurt` again). The hit points are the same on
  all 75 hit lines of the two runs (120 frames each: the 6.5 s warp's hits need about 105 frames to be
  reached, so a shorter run can't show the restart), and so are the 120 captured frames. A unit test pins it
  (`a_damage_sphere_enabled_while_empty_restarts_its_victims_list`).
* **m02_a** (`BF_MAP=m02_a BF_TEST_GOTO=-244.8,-7.4,-244.8,-7.4`): `trigger_damage935` (h_11044418,
  BALLISTIC 30) hurts Brutus 1.20 a frame = 18 a second (30 x0.6), from the first frame.
* **The falloff**: e05's `trigger_damage276` (radius 18, BALLISTIC 100, falloff 1), enabled by `BF_MAP=e05
  BF_TEST_GOTO=43.0,37.5,43.0,37.5 "BF_TRIGGER_FIRE=trigger_damage276,DESTROYED,0.5"`: Brutus 10.25 m from its
  middle takes 1.72 a frame = 100 x (1 - 10.25 / 18) x 0.6 / 15. The other 39 are flat. The other levels' spheres
  (m01_b, m04_a, m04_c, m05_y, m07_b, m07_c, m02_c) load and list as the data has them (BF_TRIGGER_LOG), nobody
  in them.
* **The bug swarm**: m09_b's start for 32 s, as above: 6 a second (0.40 a frame; Brutus 30 hits, Flint 23, Tex 18,
  Hawk 12, on the fourth round's build). #443's loop: 153 s, five passes, the same numbers each (above).
* **Nothing moved elsewhere**: against main's build (bfd30c5 in the first round; 830b171, after the merge, in
  the second; 7531864, after #337's, in the third and the fourth), the same hooks, 0 frames differ in e34 (60),
  sdm_e34 (60), the tutorial (90), the tutorial's damage plate (60: 0.80 a frame as before, the same times,
  totals and hit points; only the log line differs: the trigger's name, rate and type and the distance, which
  main's hash-only line lacks) and m09_b's first 8 s (120, the spheres in the data and nobody in them). A
  thrower-less blast on an enemy dummy (`--test BF_MAP=e34 BF_CHARACTER=1 BF_TEST_GOTO=-54.5,30.0,-54.5,30.0
  BF_TEST_NPC=0.3,h_16c345fc,enemy,dummy,-54.5,24.0 BF_TEST_EXPLOSION=enemy BF_TEST_INSTANT_KILL=0
  BF_COMBAT_LOG=1 BF_ENEMY_LOG=1`, 60 frames) gives main's frames and the same reaction lines: the null attacker
  is the damage triggers' alone.
* **m09_b's natural start, the marine, with #337's walk** (main 7531864 merged; `BF_MAP=m09_b
  BF_COMBAT_LOG=1 BF_TRIGGER_LOG=1 BF_SCRIPT_LOG=1 BF_ROUTE_LOG=1 BF_GAIT_LOG=1 BF_ENEMY_LOG=1`, 330 frames;
  the times are the player's clock `t`, the script's own is t + 0.07 s, so the script's 12.035 s end is logged
  at 12.00; his lines are the same whichever squad member is controlled). He runs the route at 5.5 m/s and
  slows to a walk near its last point (#337's pace ramp). `detector_prox814` sends ENTER_DETECTOR at 10.00 s
  and both spheres switch on. He is first hurt at 10.60 s by `trigger_damage521`, the weak ball (0.80 a frame
  = 12 a second, 72.2 of 73), at (-397.47, 121.14): 4.64 m from its middle in x and z, inside its 4.76 m reach
  for the demo's body (0.07 s before, 4.87 m: outside). The hit posts nothing to his brain (the log: "no enemy
  known and no attacker on the record: nothing posted (0x3dce0)", see "What the demo does"), so there is no
  knockdown. The walk arrives (within 2.0 m of `alert_point1`: 1.9 m) at 10.73 s at (-397.08, 120.98), he is
  idle (clip 30) from 10.93 s and **rests at (-396.86, 120.89)** from about 11.1 s, never to move again
  (before #488's fourth round the demo drew him a knockdown, clip 36, from that first hit, which threw him
  0.6-0.9 m sideways). There he is **1.67 m from `alert_point1`, 3.98 m from the weak ball's middle (in) and
  4.88 m from the strong ball's** (x and z; 5.12 m at the arrival). `trigger_damage520` never hurts him: 0 hits
  to the weak ball's 92. The cutscene bit has been clear since 8.93 s. His hit points: 73 until 10.6, 70.6 at
  10.73 (the arrival), 67.4 at 11.0, 56.2 at 11.93 (the script's 12.000), 55.4 at 12.00 (the script's end),
  48.2 at 12.6 (about where the game's marine is dead) and 0 at 16.67 s (his DESTROYED logs at 16.73; the
  detector's EXIT and EMPTIED and the spheres' DISABLE follow at 16.87). So he survives the cutscene. At its
  end the brain sends him home (GOAL_RETURN_HOME to `alert_point1`, BF_ROUTE_LOG): he is within its 2.0 m
  already ("reached ... within 2.0 m"), so it moves him nowhere.

  **His margin to the strong ball, with the two bodies.** The ball's middle (y -4.7) is 2.55 m above the top of
  his body's axis (his feet at -8.75; both bodies' axes end 1.5 m above the feet), so a body of radius b
  reaches sqrt((5 + b)^2 - 2.55^2) in x and z.
  **The demo's body** (`BODY_RADIUS` 0.4 x `BODY_HEIGHT` 1.9, one upright cylinder for every character, **a
  guess** for the game's Ipion bodies) reaches 4.76 m: he rests 0.12 m outside it (0.36 m at the arrival).
  **His type's own body** (h_1dd33e02's `<h_0f7a74c1 radius="0.5" height="2" crouch-height="1.5">`,
  objecttypes-m09_b.xml:198, the viewer's `CharacterType::capsule`) reaches 4.873 m: he rests **0.007 m
  outside it**, less than the log's rounding (places to 0.01 m, heights to 0.1 m), so the run says it, not
  the numbers: `BF_TRIGGER_BODY=type` gives the strong ball no hit on him (0 hits, the weak ball's same 92,
  dead at 16.73 s as with the demo's body). **The demo uses the fixed 0.4 x 1.9.** A body a hair wider puts
  him in it: with `BF_TRIGGER_BODY=<radius>,<height>` a radius of 0.51 (height 2) is still outside, 0.52 is in
  (the strong ball from 11.33 s, dead at 11.47 s), 0.53 from 11.13 s (11.27), 0.55 from 11.07 (11.20), 0.6
  from 10.93 (11.07) and 0.7 from 10.87 (11.00). So whether he stands outside the strong ball is the
  stand-in's call within a centimetre of his type's body, **a guess**; a body that reached it would kill him
  between 10.9 and 11.5 s, a second or more before the game's marine dies (about 12.6 s of script time,
  upright at 12.1-12.6 s in #40 take05).

Unit tests: `bf/triggers.rs` reads a sphere as a ball with its damage block and the constructor's
values (`a_damage_sphere_is_a_ball_that_hurts`) and the hashes (`the_damage_classes_are_told_by_their_hashes`);
`play_damage_plate.rs` pins the demo's edges at B2 (`the_blade_doors_balls_reach_so_far_in_front_of_the_plane`)
and the falloff radius (`the_ball_falls_off_to_its_radius`); `play_triggers.rs` the restart of a sphere's
victims when it is enabled while empty (`a_damage_sphere_enabled_while_empty_restarts_its_victims_list`) and the
body hook's value (`the_body_hook_reads_type_or_two_numbers`); `play_chatter.rs` that only a damage trigger's
record has no attacker (`only_a_damage_triggers_record_has_a_null_attacker`); `play_enemies.rs` what the
handler posts for a hit with none (`a_hit_with_no_attacker_posts_nothing_to_a_brain_that_knows_no_enemy`).

### Not done, and what footage would settle

* **Where the zones begin, against the game's own body** (the shot M2 of todo/m09-axe-doors/shotlist.md,
  unfilmed). The game tests the character's Ipion bodies against the sphere; the demo's stand-in is the
  cylinder (above), so the zones' edges are the demo's, **a guess**. At B2 the demo's floor under the door
  is at y 6.39 (the ground a test NPC finds there), 1.6 m under the 7.99 the leads took from nav points
  6-14 m away, so the demo's weak ball takes a body walking the door's axis from about 3.2 m in front of
  the plane and the strong one from about 1.8 m (the leads' table: 3.91 and 2.50 at 7.99; the same test
  at 7.99 gives 3.83 and 2.42); at B1 (floor -8.83) about 2.5 and 1.6 m (the leads' 2.61 and 1.69). The
  rates and the switching don't depend on this. The body's size is one input: the Confed Marine's type
  (h_1dd33e02) has a body of radius 0.5 and height 2 (`<h_0f7a74c1 radius="0.5" height="2"
  crouch-height="1.5">`, objecttypes-m09_b.xml:198; the viewer's `CharacterType::capsule`) where the detectors
  use 0.4 x 1.9 for every character; `BF_TRIGGER_BODY=type` runs them with each character's own, and the
  natural-start bullet under "Verified" has what that does to the marine at B1.
* **The death at a door**: its look, sound and what the game does next (the shot M3). The demo's kill
  is #366's: a bare record, no direction, so the body is thrown straight up by the up-kick alone (the
  shove's size is the plate's formula, [the damage plate](the-damage-plate.md): at a strong zone's rates it is
  past its cap of 75 N s a body); whether the game's body is thrown, falls where it stands or is pulled
  into the axe isn't known.
* **The marine of m09_b's opening at B1: the demo stops where the game's does and lives too long.** The
  game's marine stops 2.0 m short of `alert_point1` (a 105's walk arrives within 2.0 m when the point has no
  radius of its own: FUN_00036010 -> FUN_00026d80), so just inside B1's weak ball and outside its strong one,
  where he takes the weak ball's 12 a second (team 0: x0.6, not x1.4). He dies about 0.6 s after the script
  ends, at about 12.6 s of script time, thrown up on the squad's camera (#40 take05, #82 take01:
  marine-answer.md §2.4), some 4.5 s before 12 a second alone would kill his 73 hit points, so something puts
  him into the strong ball after the cutscene. **What moves him there is not found**: the code read's leading
  candidate is his EVT_RETURN_HOME to `alert_point1`, whose timing doesn't come out, and an xemu take is
  planned (a watch of his position, hit points and mode and of the spheres' flags from 9.0 to 14.0 s,
  marine-answer.md §5). **The demo's, since #337** (play_script_walk.rs: the squad's route walker on the
  105's points, the 2.0 m arrival, the pace ramp; the numbers are under "Verified"): he stops 1.7 m short in
  the weak ball alone, 4.88 m (x and z) from the strong ball's middle against the stand-in's 4.76 m reach
  (0.12 m outside), stands through the spheres' hits (no attacker on the record and no enemy known: no
  knockdown, no drift), is on 55 of 73 hit points when the script ends and dies at 16.7 s of the player's
  clock, 4 s after the game's, which is the 6.1 s that 73 hit points last at 12 a second (the forecast made
  before #337 went in). The demo's brain sends him home (GOAL_RETURN_HOME to `alert_point1`) at the script's
  end, and that walk ends at once, as he is within its 2.0 m already, so nothing in the demo puts him into the
  strong ball: its death time is the weak ball's, not the game's, until that take says what moves him.
* **Only the first hit goes through the handler.** `deal` sends a damage trigger's first hit (and a lethal one)
  through `hurt`, and the rest of a run come straight off the hit points (the plate's rule, #228), where the
  game's FUN_001f8510 hands the handler (0x125600) **every frame's share**: the NPC's brain gets an EVT_DAMAGED
  per frame and its 2.7 s damage record fills. So **an NPC that knows an enemy never gets the game's
  EVT_DAMAGE_HEAVY from a sphere's run of hits**: the demo's first hit is LIGHT (a fighting Shrike Soldier in
  B1's weak ball: "record 1.9 of max 73: light") and nothing follows, where the game's record passes half the
  hit points after a while and posts HEAVY (0x3e95f; a `default`-personality Shrike would then draw KNOCKDOWN 1 :
  STUN 1 : NOOP 3, [enemies.md](../enemies.md)). An NPC that knows no enemy is not affected (nothing is posted
  either way: "What the demo does").
* **A death empties the detector (the demo's rule, a guess).** `actors` (play_triggers.rs) leaves the dead out
  of the detectors' view, so a character that dies in a detector leaves its occupants' list 0.2 s later and
  the last one gone sends EMPTIED_DETECTOR: B0's and B1's pairs, switched by the detector, go off. The
  game's filter (FUN_001fb980), the phantom listener that fills a detector's list (0x1f9b60) and the
  occupancy (FUN_001f8db0) have no test for a dead character (read), and FUN_001f8510 tests the dead
  itself, which suggests the game's list may keep a body that died in the ball. The hit points don't
  depend on it (a dead character takes nothing either way); only when a pair switches off after a death
  does. `actors` carries the same note.
* **Who** (S1): the squad mates' hurt and the enemies' not, and B1's any-character filter, are read from
  the filter and run as the code has them; no take shows an AI squad mate or an enemy at a door.
* The HUD's damage direction indicator and the health bar's flash (the plate's list,
  [not-done-here.md](not-done-here.md)); the look of a FLAME zone's burn on a body (m02_a's fire pits,
  m04's: the hit is the same bare record with the type's factor).
* **The squad mates walk into B1's zone** (Tex followed Brutus in and died): the demo's AI knows no
  hazard; whether the game's does isn't traced.
