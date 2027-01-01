*Part of [triggers/](README.md), the former page `triggers.md`.*

## The damage plate

#228, `play_damage_plate.rs` (a child of play_triggers.rs: its detector is the runtime's); the
shape corrected in #487. From the code: the class h_130818c0 (`trigger_damage_plate`, 0xf7cee13f)
is made by the trigger factory FUN_0020a620 (0x20acea) as a 0x134-byte object, FUN_001fa890,
vtable 0x3967c8; its parser is FUN_001fa8f0, its update 0x1fa990, its falloff radius 0x1f8830;
FUN_001f8510 and FUN_001f8420 deal and weigh the hits.

#228 took the class for the **damage sphere's** (0x396530, `trigger_damage` 0x1e966ec0, element
h_0adb4e81 `damage-proximity-detector`: FUN_001fa680 / FUN_001fa740 / 0x1fa7e0 / 0x1f8890), a
proximity detector with a 5 m `radius`: the two classes read the same three attributes, so
only the factory tells them apart. The data does too: all 19 `<h_130818c0>` carry h_ff8051ee =
h_f7cee13f, a `<size>` and a phantom surface, no `radius`; all 41 `<h_0adb4e81>` carry a
`radius` and no size. The sphere is run since #488, on the same machinery: [the damage sphere](the-damage-sphere.md).

* **A plate detector**: its box of half-extents `size`, in the trigger's frame (turned with the
  trigger: m14_c's kill floors 284 and 285 are turned a quarter round), its occupants and their
  ENTER / EXIT as any detector's ("Detectors": the character is the demo's cylinder, the box
  grown by its radius). `size` is read as the plate detector's FUN_001f9d40 does (its
  constructor's 2 2 2 when it gives none; all 19 give one). The tutorial's plate is 4 2 4: a
  character 3 m from its middle along x is in it, one 4.7 m out is not (#228's 5 m sphere had
  both).
* **Who is in the box** (`touches` in play_triggers.rs, damage plates only; the plain plate
  detectors keep `inside`'s sampled test): the game's phantom counts a character when one of its
  object or bone bodies touches the box (listener 0x1f9b60, PID_OBJECT / PID_BONE, Ipion
  mindist <= 0), so a body resting on the box's top face is in it. The demo has no bone bodies;
  its stand-in is the character's cylinder axis (feet to `height`) against the box grown by the
  body's radius (0.4) sideways and by `PLATE_TOUCH` (5 cm) up and down, the edges inclusive.
  **A guess, pending footage.** The 5 cm is what sdm_m07's lava strip needs: its
  trigger_damage_plate443 (h_fa1dd1ff, 10 1 3, FLAME 200, enabled at the start, turned: x axis
  (0.90, 0, -0.43), at (-141.3, 49.17, 50.38)) has its box top at 50.1715 and the demo stands
  feet at 50.182, 1 cm above, where the sampled test missed it (the strip hurt nothing; on main
  the 5 m sphere killed in 0.6 s). Nothing else moved: `touches` differs from `inside` only
  within those 5 cm.
* **Whoever drives the player's hummer or flies his chopper** is in the box where he sits, as those who ride
  with him are (`Actor::met`, Reloaded's own, [since 2027-01-01](../play/vehicles.md#vehicles-whoever-is-at-the-controls-can-be-hurt)).
  Every other detector has him where his body is parked.
* **Its falloff radius** (vtable +0x64, 0x1f8830) is the larger of `size`'s x and z
  (`Volume::falloff_radius`): e16's h_eb804541 (2 2 2, FLAME 20, falloff 1) has a radius of 2 m,
  so it deals half its amount 1 m from its middle. (The distance is 3D to the occupant's feet, and
  that plate's middle is 1.75 m above its floor: a standing character gets 0.125 of the amount
  at most and nothing farther than about 0.97 m sideways.) The 19 plates are in 10 levels, among them m14_c's kill floors
  (88 5 8, BALLISTIC 100000) and mp6's 64 4 64 (BIOREACTIVE 40).
* **While it's enabled** each occupant (from its first frame in the box until 0.2 s after it
  leaves) that's a living character in the world takes `amount` (h_18499bb9, +0x128) x the
  falloff (h_e022d922, +0x12c, FUN_001f8420: 0 all of it; 1 (1 - d / r) and 2 (1 - d / r)^2;
  3 all of it to r / 2, then 1 - 2 (d / r - 0.5); none beyond r) x dt each frame, of its
  `damage-type` (+0x130), from the plate's middle, through the character's damage handler
  (0x125600: its difficulty step and its factor for the type; nobody is hurt during a cutscene).
  A negative amount heals each occupant by it x dt, up to the most, with no falloff and no test
  (FUN_001f8510's other branch).
* **Not a weapon's hit**: no hit part, no damage-multiplier, no push (the record's is the
  constructor's 1.0), and no blood (take15 shows none). A plate's kill is thrown **straight up**
  (#366, from the code, not filmed): the record has no body and no way, so the hit request is
  body-less with a zero way and the up-kick merges into it (0.5 x (2 x the frame's share + 1) x
  37 N s a body, at most 75: the tutorial's 20 HP/s plate on Tex, 0.4 HP a frame, is a hop of
  ~6 m/s and 1.4 m; ragdoll.md, play_damage_plate.rs). The first hit on a character since the plate was enabled goes through the demo's `hurt`;
  the rest come off its hit points directly, unless one would kill it. Each asks its hurt line
  of the chatter gate (a record with no attacker, `Cause::trigger`: the line by the hit points;
  [chatter.md](../chatter.md)). The record has **no attacker** (+0x14 = 0), which the brain's damage handler
  reads (0x3dce0): an NPC that knows no enemy posts nothing for it, so it isn't knocked down; one that knows an
  enemy gets LIGHT or HEAVY from the first hit ([the damage sphere](the-damage-sphere.md), "What the demo
  does"). Enabled
  again, it starts again (`BF_TRIGGER_FIRE=trigger_damage_plate524,USER1,2` after its second:
  the first hit through `hurt` once more), from the frame it is enabled and whether or not anyone is
  in it yet (#488: B0's and B1's damage spheres are enabled while empty and their victim comes in
  later: [the damage sphere](the-damage-sphere.md)).
* **The tutorial's** trigger_damage_plate524 at (27.9, 17.4, 67.6): BALLISTIC 20 a second,
  falloff 0, squad types. The show_patrol_2 script's 103s at 0.108 s start timer528 (1 s) and
  enable it; the timer's pulse disables it. Tex, warped to direction_point2 2.6 m from its middle,
  takes 20 x 0.6 (STANDARD's step on the squad) = 12 a second for that second: take15's 115 ->
  102.7.

`BF_COMBAT_LOG=1` prints each hit from a plate or a sphere (the trigger as the level's editor named it,
its rate and type, this frame's share, the total so far, the distance from its middle and the hit
points left), the first with its factors. `BF_TRIGGER_LOG=1` lists each detector with its class, its
middle, its x axis (the box's turn), its half-extents or radius and, for a damage trigger, what it
deals.

**Verified (#487).** The tutorial, `BF_NO_SQUAD=1 BF_SCRIPT=off BF_MAP=tutorial
BF_TEST_GOTO=<x>,67.59,<x>,67.59 BF_TRIGGER_FIRE=trigger_damage_plate524,USER1,2 BF_COMBAT_LOG=1`:
x 32.58 (4.7 m from the middle along x) takes nothing (the 5 m sphere of the old build hurt it
0.80 a frame from 2.00 s), x 30.88 (3 m) takes 0.80 a frame (12 a second). The script's own run
(#228's check, `BF_TEST_GOTO=37,67.5,37,67.5,32` with the panels: [test-hooks.md](test-hooks.md)) is
frame-for-frame the old build's: 115 -> 102.2. m14_c: `BF_NO_SQUAD=1 BF_MAP=m14_c
BF_TEST_GOTO=80,-95,80,-95,80 BF_COMBAT_LOG=1` (the floor there is at y 29.2, inside the box of
trigger_damage_plate281, 88 5 8 at (5.6, 27.6, -100.9)) kills Tex 74.6 m from its middle on the
first frame (4000 of BALLISTIC 100000 after the squad's factor, "hurts tex by 4000.00"); the old
build does nothing there. Unit tests in play_damage_plate.rs: the falloff radius (x or z,
whichever is larger; half the amount at 1 m for a 2 m radius, falloff 1) and the box in its
frame (the tutorial's 3 / 4.7 m, a turned 88 5 12 box reaching 50 m along its long side).
**More live results (the #487 tester's probes, `BF_COMBAT_LOG` from a character put at a point by
`BF_TEST_GOTO` with a height, new build against main's).** The tutorial's plate is edged at 4.4 m
(the half-extent 4 plus the body's 0.4) on both axes: hits at 3.0, 4.0, 4.3 m, none at 4.5 and
4.7, each way. m14_c's 281 (88 5 8) hurts at 74 to 87.4 m along x and not at 89.4, and not where
the floor is under its bottom (y 18.5 to 20.1 against 22.2); the turned 284 and 285 hurt along
their long side (z: 78.9, 38.9, 21 m; 57.6 m) and not past their short sides or under their
bottoms (floor 18.75 and 20.75). e40's h_fae4392a (7 5 17, turned) hurts on its x axis to 6.4 m
and not at 8.5, and on its long axis to 15 m and not from 17.5 (the body included); mp6's
64 4 64 hurts at its corner regions and nowhere outside; e16's h_eb804541 deals 0.10 a frame
at most (0.125 of its amount); e23's h_199bf3e2 (disabled) has its box under the floor now, where
the old sphere reached up through it. #487's review round: sdm_m07's strip (`BF_NO_SQUAD=1
BF_MAP=sdm_m07 BF_TEST_GOTO=<x>,<z>,<x>,<z>,53.2`, plate 443, the reviewer's runs; feet at x,
y, z) burns (13.33 a frame, FLAME 200 a second, from 0.00 s) at (-141.30, 50.182, 50.38) the
middle, from (-147.62, 50.182, 53.38) to (-133.17, 50.192, 46.52) along the strip, and at
(-142.16, 50.182, 48.57) and (-140.44, 50.182, 52.19) across it; and does nothing at
(-132.27, 50.262, 46.09), (-131.82, 50.299, 45.88), (-148.53, 50.245, 53.81),
(-149.43, 50.471, 54.24), (-142.67, 50.622, 47.49) or (-139.93, 50.449, 53.27): the floor there
is more than the box top 50.1715 plus 5 cm. Every other probe above is the same as the build
before `touches` (only the sdm_m07 ones moved). e34 and sdm_e34 (no plates) match the old build
frame for frame. (e40's h_fae4392a takes any character: its NPC and enemy victims are looked up as the
sphere's are, [the damage sphere](the-damage-sphere.md), "Who is hurt".)

The other damage trigger, the damage sphere (`trigger_damage` h_1e966ec0, element h_0adb4e81; 41 in the data, a
`radius` of 3 to 18: m09's blade doors, m02_a's fire pits, m09_b's `trigger_damage614`, which the level's
`m09_b_bug_path` script carries round the chamber with its bug swarm in 30 s, and again every 30.07 s, the script
being played looped: [cutscenes.md](../cutscenes.md), "Attachments and objects on paths", #392, "Looped scripts", #443), is run since #488: [the damage sphere](the-damage-sphere.md). The
plate's shape (its box, `touches`) is this page's; the sphere keeps the proximity detector's ball.
