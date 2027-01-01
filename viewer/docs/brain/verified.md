*Part of [brain/](README.md), the former page `brain.md`.*

## Verified

GOAL_ALERT and the fast pace ramp (#389, #434) are verified on [alert.md](alert.md) ("Verified"): take01's two alerters
and take06's against their app clocks, the take09 and take08 dashes, and the regressions against main.

GOAL_IDLE_VARY's behaviours and the idle clips that open the muzzle line (#620) are verified on [idle-vary.md](idle-vary.md) ("Verified"):
e23's 240 s with nobody disturbed (the dwells 21.0, 13.07 and 5.06 s, the walks' arrivals, a RETURN_HOME within 2 m of home drawn again 18
times, the 60 s lock at 121.33 s), the muzzle heights per pose against #548's reads (hanging 0.65 m, look-around 1.26-1.96, crouched
0.74 with 1.17 m ahead), take01's spot (the Ugly takes Tex from the crouch, 0.77 m, and from the look-around, 1.60 m; main's never did) and
e23_vary's (24.33 s), and the regressions against main (the schedule identical; the plate's `_18` at 19.67 s against 19.73 and its pictures
diverging after the Red Hand patrol's start; the tutorial's and e34's walking enemies at another stride phase; e05's turret stage 0.8 s
later; the e05 guard h_1a3ca3dd, a `locomotion 1` spawn off its home, standing on its pedestal as on main).

m01_a's escort, the scripted goals at a point and the home they move (#655), are verified on [scripted-points.md](scripted-points.md)
("Verified (#655)"): the chain from P_start to the saves against takes 01-02, three deaths against take03, NPC Brutus's against
take05, and the regressions against main.

GOAL_HIDE, GOAL_HIDE_SLOPPY and the event 93 (#453) are verified on [hide.md](hide.md) ("Verified"): the ticket's e13 repro,
the staged posts on e34, and the regressions against main. No footage of the game's hide exists yet.

The event-trigger filters and the scripted goals' exit events (#450) are verified on [event-filters.md](event-filters.md)
("Verified (#450)"): e23's hearing trigger on a heard shot and not a footstep, the tutorial's event156 at main's moment, the exit
test on e23's Supermutant in six runs, and the regressions against main.

**Hearing** (#387, [hearing.md](hearing.md): its table has the takes against the demo; the recipes are [test-hooks.md](test-hooks.md)'s,
15 fps captures with BF_HEARING_LOG and BF_ALARM_LOG, the branch against main's exe b028004). todo/387-hearing's takes, staged on e23
with the takes' Ugly (h_eef1a370) and the other mutants made deaf and blind: **take02 / 03's rule** the same yes / no for all eight
listeners (h 25 heard at 78.4 m, h 100 at 18.3 not at 38.5, the type's 50 at 39.8 and 54.6 not at 62.8 and 68.5, the placements' 37.5
unused); **take01** heard at 19.8 m and refused ("the point h_e4dbbaae is outside its home area"), nothing moving for 27 s; **take04**
heard at 8.3 m, INVESTIGATE the next frame, its turn 1.2 s (the take's 0.86 s is the odd one out of five takes), CLOSE's start asking
for Tex's new point after his warp (h_1bd1478c), PATH_TOWARD_HOME at the leash's edge 2.86 s in, home 1.7 m from the centre; **take05**
(blind, Tex dashing 8 m behind) his first footstep at 12.9 m draws INVESTIGATE_GUARD (13), 1.2 s, 1.5 m, then standing, the later ones
beyond 15 m not heard; **take08**, the blind Ugly's whole INVESTIGATE_CLOSE, the same route (h_1144277c, h_19d1507d), the turn 1.13 s
(take: 1.18), CLOSE 1.53 s (1.70), done at (-65.77, 42.99) (the take's (-65.86, 43.03)), then standing; its pictures, the camera on the
Ugly 25 degrees off as the take's, show the same turn, run and stand beside Tex; **take09**'s second shot 11 s after the first draws
INVESTIGATE again (the memory's 1 s window; the turn not needed there, the demo's IDLE_VARY having stood where CLOSE ended); the line
e36f9a08 asked at each heard shot that is the queue's front; **take17 / 18**'s radii from the squad on e23 (Tex run 12, Brutus dash 15,
Flint dash 12 and run 9.6, Hawk walk 1.8, run 4.8, dash 6); a grenade (BF_TEST_EXPLOSION): EVT_GRENADE_EXPLODED within 50 m, the
re-posts at 80 m, the 9's entry (NOOP, ADD OBJ TO CONTACTS, USER0, RETURN_HOME) and its contact learned; **take20**'s staging (Tex's
Energy grenade thrown WSW, the blind Ugly 2.4 m from him as at the take's blast, three blind mutants put at the take's far listeners'
places): the grenade rolls down the slope and goes off 37 m out (the take's came down 14 m out: the grenade's roll, not this ticket's),
47.2 m from the Ugly, the only brain hostile to Tex within 50 m; its re-post from Tex at 80 m is heard 2.4-64 m off; the Ugly's own 48
is queued before its 9 and asks e36f9a08 once, as the front; the 9's NOOP makes Tex its contact, identified at 2.4 m, and GOAL_ALERT
(26) follows where the take's ran PURSUE ([hearing.md](hearing.md)'s differences). **Against main** (40 pictures
a run, one a second): e23's #385 ATTACK_VARY staging **0 differ**; the others differ from the first INVESTIGATE or GUARD turn, as the
turn is now the aim frame's: the tutorial's first patrol (terrorist_18's call: the same 0.4 s, a path 0.1 m off, 19 of 40 pictures from
20 s, max mean 2.9, the fight going as main's), its bases (terrorist_29's death-noise GUARD 1.2 s where main's took 1.9: 9 of 20),
#388's first pair (the Molotov Mutant's turn 1.2 s, was 1.9: it sees Tex at 27.33 s where main's did at 27.60; 9 of 35), #389's take01
(its turn 0.9 s, was 1.3: 13 of 40) and #386's throw staging (the Molotov's turn; then the squad's and the Uglys' shots are heard, and an
idle Ugly 13 m off investigates a fight's gunfire: 14 of 40). The heard shots the fighting brains get are dropped (18 over 13); the idle
Uglys with 7-9 m areas refuse theirs, taking the 4 s perception bonus first. `cargo build --bins` clean; `cargo test --bins` 538 passed
(the hearing rule's take brackets, the gaits' radii, the memory's second, the line's front test, the turn's time at the view's rate,
a blast queued by its hostile brains after their own re-post, a script-held brain handed nothing), `cargo test --lib` 120. The review's
round (the 9 for hostile listeners only, the re-post delivered at once, held brains skipped, one bark a step, the body left to a hit
reaction): the take08 staging and the tutorial's, its bases' and #388's first pair's recipes give pictures identical to the round
before's (0 differ in each).

Muted runs in the background window (`BF_MUTE=1 BF_BACKGROUND=1`), captured at 15 fps, against
todo/28-tutorial's takes:

* **The wall sentry** (`BF_MAP=tutorial`, the level's start with tutorial_start_long):
  TUTORIAL_terrorist_5 walks west along the walkway through the first shot by its walk clip's
  root (scripted play) and is home, within wpoint1493's 1 m, 5.1 s into the 6.1 s shot. In
  take03 it's still walking at ~5.9 s (the game's route home isn't the straight line).
* **The first patrol** (`BF_TEST_GOTO=44,91,34.4,94.3`, take07): TUTORIAL_terrorist_2 and _18
  come with tutorial_show_patrol and patrol chain iD 1 from its head (2.5 and 6.6 m off it),
  through the shot at the walk clip's root speed, 1.86 m/s: the leader passes its second point
  6.5 s into the script (take07: ~5.7 s). With Tex standing on the plate (`BF_TEST_PANEL=a,1
  BF_COMBAT_LOG=1 BF_SHOT_LOG=1`), the leader sees him at 35.5 m 15.3 s after the spawn, stops
  and fires: 10 of its 59 shots hit him (17%; 0.7 to 1.7 HP a hit; take07 1.1 to 1.8). Take07's
  first hit came 14.2 s after the script's start, the demo's 17.2 s (#227's build: it fired where
  it saw him; since #336 it walks in first, and since #244 it sees him sooner and farther: the
  table under "#244" below). The second stops right
  behind it (its muzzle 0.1 m from the leader's body) and fired through it (#227's build; since
  #244's fix round it holds fire, "Verified" below): of its 88 shots 5 hit
  the leader (x0.7: 2.1, 1.4, a 16.6 head shot, 1.7, 2.0), killing it 13 s in, and 3 hit Tex once
  the leader was down (3.4%). With the aim helper (`BF_TEST_AIM_HOSTILE=14`) Tex kills both:
  +$60 each.
* **The patrol walked out** (Tex away at the mine field, the router fired): the chain to
  patrol_point11 and back, turned round at each end, ~66 s a round trip, on and on.
* **The marines** (`BF_TEST_GOTO=-15.6,-87.4,-60,-75 BF_TEST_GO_AT=14`, take11): they farcast
  in at 7.57 and 7.87 s of tutorial_farcast_vsquad_short, held until it ends, stand on their
  spawn points until Tex moves, then run with him (`squad_ai`) and, when he stops at
  (-60, -75), fight terrorists 31 and 32 at 20-40 m (they see and shoot the marines too): both
  terrorists die to the marines' fire 10 and 12 s after they spawn (+$60 each). Stout hit with 7
  of his 11 shots, Cogburn with 8 of 10 (accuracy 0.6); one of Stout's went into Cogburn, in his
  line (x0.7: 1.6 HP). The terrorists hit with 3 of 16 and 1 of 12.
* **The lava yard** (`BF_TEST_GOTO=49.5,-15.5,62,-34 BF_TEST_GO_AT=999`, Tex on the plate
  h_f42fa5b8, take08): the plate's router spawns 29 and 30, who run home across the pit (1.5
  and 2.3 s). Before #244 nobody saw Tex in 60 s: the demo's sight ray took the hinters for
  blockers, and the band h_ee99c575 (body 64) lies twice across the line from their homes to the
  plate (with #338's own hinters in; on e01's shapes before, 30 saw Tex at 26.9 m on its way,
  stopped and fired, -1.7 a hit, and died to the aim helper). Since #244 the ray leaves the
  hinters out and runs head to head ("The sight ray"): 30 sees Tex at 28.5 m at 2.67 s, still on
  its run home, stops 26.0 m off at 3.2 s and fires, first hit at 8.9 s (-1.7 to -2.9, 9 hits in
  the 60 s); 29, home at 2.53 s, stands facing along its run and sees no one. **take08 doesn't
  agree with that:** nobody fired on Tex while he stood on the plate (93.9-106 s) nor in the 20 s
  after he'd walked on to (46.3, -25.9); his first hits (-1.5 to -2.8) came at 129.68 s, 35.8 s
  after he stepped on the plate.
  The game's ray was clear for long stretches of it: its radar shows red blips 12 px (25 m, at
  2.05 m a pixel) ahead of him at 95.5-96.0 s, as a ping, and 10 px (20-22 m) from 104.5 s to 132
  s, with gaps (the two at their homes, 19-21 m off, through the band), and the frame at 118 s has
  one standing in the open facing him. So the divergence is a **hold upstream of the ray**: the
  pair's ray is clear from 104.5 s, the terrorists are in view, and nothing is fired until 129.68
  s, 25 s later. The demo has no such hold, and what makes it in the game isn't found (the
  brains' state at their spawn, allow_combat's grant and a script are all unread). The demo's 30
  fires on its way home where take08's wait 35 s: the match the hinter band gave was by the wrong
  cause. **Corrected since** (the analyst's reading of take08's frames, todo/244-ai-sight/
  answers.md §2.2): the terrorists do fire in take08, from at least 112 s (a tracer across the pit
  at 112.0 s, a muzzle flash at 127.5 s), and miss until 129.68 s, when one moves (ATTACK_COVER's
  23 s re-pick, #384's): no hold upstream of the ray; the fix round's lava yard has the demo's
  numbers.
* **The base** (staged: its routers fired with `BF_TRIGGER_FIRE`, Tex standing at the gate, in
  the plaza and at the third building with the aim helper): terrorists 0, 6, 8, 9, 10, 11, 13 and
  15 were killed, most having seen and fired on Tex (the sniper 11 hit him for 8.6-10 from 51 m
  and killed him once, Tex standing at the third building); every death paid +$60 and counted on
  h_e8ea7ba2 (router99's twelve). The wall sentry (on its walkway), the sniper 7 and the third
  building's 12 and 21 (inside its walls) were out of the aim helper's sight from the spots
  tried, so no run cleared all twelve (take12's clear had the marines and healing).
* **Every spawn at once** (Tex away, every router fired): who arrives home and who stalled on
  the straight walks before #336 (the next bullet: since #336 they walk routes); the paces from
  `locomotion` as logged.
* **#336, the goals on routes** (nav.md's "Verified" has the runs): the tutorial's walks home
  arrive (21, 13, 6 and 3 included, which main's straight walks stalled), 9 stopped at its shut
  door and brought inside its area by PATH_TOWARD_HOME; the patrols walk their chains; m09_a's
  Hounds are home at 15.8 s; the first patrol approaches to ~26 m, pursues when it loses Tex and
  first hits him at 24.9 s (main 20.6); the test map's Filthy Mutant closes from 45 to 25.9 m and
  fires; e23's mutants keep their home areas as in todo/132-mutants; testtools.md's NPC fight
  tells the same story (the NPCs within their stand-off stand, as before; the hits after the
  first few differ, the attack goal's draw taking a random number).
* **No regressions** (main's build, e5d2f74, against this one): e40's first 40 s (the same log,
  no frame differing by more than 24 levels), sdm_e34's autopilot (the same log, 296 of 300
  frames the same: the first four differ between two runs of one build too), the test map's NPC
  fight of testtools.md (the same combat log, 222 of 225 frames the same and the other three by
  1-2 pixels). m09_a's four Shrikes now run home at its start (two Hounds stall 23 and 29 m
  short, off their ledge): seen in the opening shot, where they stood before.
* **After main's #224 merged in** (main 9686256's build against this one): the hooks under the
  free camera, `-- --test` e40's take04 scene (`BF_TEST_TRIGGER=3.0-3.15` with
  `BF_TEST_FREECAM`: 69 of 70 frames the same, the Therm Sweeper's 80 -> 79 on the same frame)
  and the test map (`BF_TEST_TRIGGER=2.0-2.3`: 50 of 50; `BF_TEST_FIRE=1 BF_TEST_SWITCH=2.2`: 75
  of 75, the fire held off by the gate in both, the switch at 2.2 s in both); sdm_e34's
  autopilot (the same log, 297 of 300); the NPC fight (the same combat log, 221 of 225: one
  tracer two frames earlier, where main had it before #224, and 1-2 pixels). The first patrol
  (with `BF_TEST_PANEL=a,1`) and the marines' fight as above.
* **The shared sensor** (#197; main 403630b's build against this one): the first patrol's run
  above, 40 s, gives the same brain and combat log line for line. The squad's and the NPCs'
  sight on the test map (an e40 Shrike set to fight at (4.5, 4.3), Tex at z = 84.3 / 114.3, i.e.
  80 / 110 m): no sighting, no shot, as main since #123; Tex walking in from 95 m: a contact at
  74.8 m and fire; walking out from 70 m: fired on out to 81.6 m, lost at ~86 m (75 x 1.15,
  7.53 s), forgotten 3.75 s later (11.27). take14's recipe (skills.md): lost at 5.87 as main,
  "forgets Squad(2) (stealthed)". testtools.md's NPC fight: the same story (enemy Brutus fights
  the squad and dies, Flint set to fight fires back, set to friend stops), the hits' order
  shifted by the squad's field of view.
* **#244, the sight ray's end points** (main d61b190's build against this one; `BF_MUTE=1
  BF_BACKGROUND=1`, 15 fps). The first patrol (the recipe in "Test hooks": Tex walks onto the plate,
  (34.4, 94.3), `BF_TEST_PANEL=a,1 BF_COMBAT_LOG=1 BF_SHOT_LOG=1`; times from
  tutorial_show_patrol's start, sim 2.27 s; take07's from its letterbox, video 41.77 s, where Tex
  stood at (32.67, 93.7), 1.8 m from the plate's spot):

  | | main | #244 | take07 |
  |---|---|---|---|
  | the leader sees Tex | 16.0 s, 35.3 m | 14.3 s, 40.0 m | radar blip at 12.8 s (video 54.6), 20.8 px from the middle: 43 m (the radar's 120 m across 39 units, 2.05 m a pixel in the 1280 x 720 frame; #245's 39-42 m) |
  | the second sees him | 17.3 s | 15.7 s | |
  | the leader's approach stops | 17.7 s, 25.9 m | 16.7 s, 26.2 m | it doesn't: its blip stays at 20.2-21.3 px, ~41 m, from 54.6 to 68.8 s (7.4 s of game time, the WEAPONS panel's stop taken out) |
  | its first round / first hit | 21.1 s / 22.7 s | 17.1 s / 21.7 s | tracer 13.2 s (video 55.0) / hit 14.2 s (video 56.0) |

  On the plate's spot the new end points put the leader's sighting 4.7 m farther and 1.7 s sooner
  than main's (40.0 m, against take07's 41-43 m), and its ray stays clear once it has stopped (main:
  cut from 16.5 s, so it pursued at 20.2 s; now only the second, 1 m behind it, loses the ray, from
  18.1 s, and pursues at 21.8 s). The leader's head is 1.76 m over its feet at the sighting, Tex's
  2.01 (the sighting line of `BF_BRAIN_LOG`). The lava yard is above: the terrorists now see
  across the pit, and the demo's 30 sees Tex at 2.7 s and hits him from 8.9 s where take08's wait
  35 s.

  **The tester's findings** (this build against main's, on the same recipes):
  * **At take07's own spot** (Tex standing at (32.67, 93.7)) the sighting is not nearer the take
    than main's: main's leader sees him at 12.66 s, 42.8 m; this build's at 11.60 s, 45.3 m;
    take07's blip shows at 12.8 s, 42.6-43.7 m. There the old ray was the nearer, and the new one is
    1.2 s early and about 2 m far. The pair table's delay ("Not modelled", above: an unalerted pair
    is tested about every 1.5 s) would put the game's sighting after the geometry's by about that, a
    reading and not a measurement. The "#244" column of the table is the plate's spot alone.
  * **Rounds into the slope.** At take07's spot the terrorists now land 4 hits in 40 s where main's
    land 27, and 31 of 143 and 58 of 183 of their rounds (two runs) strike the terrain less than 20
    m from the shooter, against main's 0 and 3. The AI aims at the demo's chest, 1.1 m over the feet
    (`AI_AIM_HEIGHT`, play.rs `ai_fire`), where its ray now clears at head height, so a chest line
    the slope hides is fired on as one it sees. (FUN_00024f80 aims at the target's vtable +0x40
    position, its root node, about 1 m over the feet, plus FUN_00024c00's miss; so the game's AI
    also fires a hips line under a head-height ray, and why the demo's rounds strike the slope so
    much oftener is open.) A follow-up: **which point the game's AI aims at** (FUN_0022dc60 /
    FUN_00024c00). The first hit stays behind take07's besides because take07's leader stands ~41 m
    off and fires 0.4 s after the blip, where the demo's walks in to 26 m holding fire (the attack
    goal's approach, GOAL_DEBUG1's mapping to ATTACK_VARY, #26's). (**Settled by the fix round,
    below:** the game aims at the hips, which the demo does now, and its muzzle corridor is in; the
    rounds in the slope stayed, because they come from where the leader's approach ends, not from
    the aim or the ray.)
  * **The lava yard's divergence** is a missing hold upstream of the ray: take08's radar has the
    blips from 104.5 s to 132 s and nothing is fired at Tex until 129.68 s ("The lava yard" above).
    (**Settled in part by the fix round:** the terrorists do fire in take08 from 112 s, and miss
    until 129.68 s, by the analyst's reading of the frames; no hold.)
  * **e23's ledge Ugly** is now shot by the squad within ~1.1 s, so that staging no longer shows the
    PATH_TOWARD_HOME loop (in my run it makes one out-and-back, at 34.7 s and 39.0 s, where main's
    makes three, at 33.6 / 37.9, 50.8 and 66.2 / 70.5 s).
  * **Frame time** is up 10% in a 16-Shrike fight: the ray is cast every frame for every candidate
    in reach and in view (the pair table's schedule, in "Not done", would cut it).

  **The fix round** (the muzzle corridor, the hips as the aim, EVT_SHOT_BLOCKAGE; the first #244
  build above, main d61b190's and this one; `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`, 15 fps;
  times from the first patrol's script start, sim 2.27 s). Unit tests: `the_muzzle_corridor_meets_a_third_character`,
  `the_muzzle_line_goes_in_the_games_order`, `the_muzzle_bit_and_its_blocked_clock`,
  `the_fire_gate_holds_a_blocked_line` (play_brain.rs), `shot_blockage_needs_the_clocks_and_the_goal`
  (play_goals.rs).

  * **The first patrol at take07's own spot** (`BF_MAP=tutorial BF_TEST_GOTO=44,91,32.67,93.7
    BF_TEST_PANEL=a,1 BF_BRAIN_LOG=1 BF_COMBAT_LOG=1 BF_SHOT_LOG=1`, 43 s of the fight):

    | | main | first #244 build | this | take07 |
    |---|---|---|---|---|
    | the leader sees Tex | 12.7 s, 42.8 m | 11.6 s, 45.3 m | 11.6 s, 45.4 m | blip 12.8 s, ~43 m |
    | the leader's approach stops | 15.4 s, 26.2 m | | 15.0 s, 26.0 m | it doesn't (~41 m) |
    | rounds: leader / second | 120 / 110 | 120 / 110 | 120 / 107 | |
    | rounds striking the world under 20 m | 4 / 0 | 35 / 37 | 32 / 35 | |
    | hits on Tex | 32, first 16.7 s | 4, first 21.4 s | 1, first 22.9 s | first 14.2 s |

    **The corridor and the hips did not bring the rounds out of the slope at this spot, and they
    are not what put them there.** The first #244 build, with no corridor and the chest aim, has
    them as this one does (35 and 37 of its rounds). The first round of each build, at the same
    sim time (18.00 s) and the same elevation (dir.y 0.313, 0.310 and 0.313), tells the story:
    main's leader fires along a bearing of -142 degrees and the round meets the hill behind Tex,
    33.5 m out; the other two's along -146, 4 degrees to one side, and meet the slope 13.7-13.8 m
    out, at (26.8, 22.3, 84.9), 10.6 m from Tex. The leader's `BF_GOAL_WATCH` rows put it, when
    its approach has ended, at (18.05, 74.08) in main's run and (18.86, 73.67) in this one, 0.9 m
    apart, 25.5 and 25.4 m from Tex: it sees Tex 1.1 s earlier and 2.6 m farther, on another
    stretch of the patrol, so the end of its route lies elsewhere across the road, and from the
    second place the ridge is in its line. What the log's `muzzle corridor` lines add: at the sighting, 45.4
    m off, the leader walks with its gun down (muzzle 1.06 m over its feet) and both corridors are
    blocked (reason 4); while the gun rises the bit is "taken as clear"; once it is up the
    corridor to Tex's head (2.01 m) is the sight ray's twin and **is clear**, the one to his hips
    (1.19 m: his clip's root-height, above the old 1.1 m chest, not below it) blocked by the ridge
    from 14.9 s on (now and then both are blocked for a second or so). FUN_00057360 needs either,
    so the bit is set, and the gun is given the hips: the accurate rounds (the Red Hand's 12.5%)
    strike the ridge and the misses, aimed 0.85-1.2 m over the hips, go over Tex's head. So the
    gate holds a target that is seen only for a third character in the line (below) or a gun
    still down; what would bring the rounds out of the slope here is where the leader stops, the
    approach's end (#336's routes, #26's: take07's leader stands ~41 m off and never walks in).
  * **The plate's spot** (`BF_TEST_GOTO=44,91,34.4,94.3`, the same flags; main's run against
    this): the leader sees Tex at 14.3 s, 40.0 m (main 16.0 s, 35.3 m), fires from 17.1 s, first
    hit 21.7 s (main 22.7 s), 11 hits in 43 s (main 15). **The friend in the line holds fire:** the
    second, 26.1 m off behind the leader, has both corridors blocked by it from 19.4 s ("head
    blocked, hips blocked: the attack check refuses it, reason 4"), posts EVT_SHOT_BLOCKAGE at
    23.1 s (its muzzle line blocked 3.8 s, the ray 2.9 s), tries GOAL_PURSUE, which walks it 2 s to
    21.2 m (it sees a contact again at 25.3 s) and it fires from 25.3 s, 93 rounds, none into the
    slope and none into the leader. Main's two fired through each other: 3 hits by one on the
    other.
  * **The lava yard** (`BF_TEST_GOTO=49.5,-15.5,62,-34 BF_TEST_GO_AT=999`, Tex on the plate, and a
    variant that walks him to take08's spot (46.26, -25.92) at 5 s): 30 sees Tex at 28.5 m at
    2.67 s, still running home, stops 26.0 m off at 3.2 s and fires from there; its corridors are
    both blocked at the sighting (the gun down), clear (head and hips) from 3.0 s on; 50 rounds,
    9 hits on Tex from 6.7 s (-1.7 to -2.9) with the walk and without it, 2 of the 50 striking the
    rim under 20 m (16 of the 50 with Tex on the plate). 29 stands facing along its run and sees
    no one. **It is not take08's**: there the terrorists fire from their homes from 112 s (Tex
    walked off the plate at 107.1 s) and miss until the first hit at 129.7 s, when one moves
    (ATTACK_COVER's re-pick, #384's), where the demo's 30 stops 26 m off on its run home (the
    ATTACK_VARY approach, as ATTACK_COVER is refused) and has a clear hips line from there. Main's
    60 s: no sighting, no shot. Whether the rounds from the home spots strike the rim as the
    game's do can't be taken before the cover logic: the demo's terrorist doesn't fire from its
    home spot but from where its approach ends.
  * **Regressions** (main d61b190's build against this one; the first #244 build against this
    for what this round alone changed): e40's first 40 s (the same log, all 11 lines) and
    sdm_e34's autopilot (the same log, the three frames compared identical); e23 staged as
    todo/132-mutants' F1: the ledge Ugly makes one out-and-back (PATH_TOWARD_HOME at 35.3 s), as
    the first #244 build's (36.3 s) and not main's four (35.1, 39.5, 52.3 and 59.1 s) as the squad
    shoots it within ~1 s; the test map's NPC fight of testtools.md (`-- --test`, 225 frames):
    the same story (the enemy Brutus opens up on Hawk, the squad answers, it is knocked down),
    with **the squad's friendly fire gone**: the squad's Flint and Hawk hitting their own Brutus
    through the line were 5 hits in main's run, 5 in the first #244 build's and none in this
    one (a body in the corridor holds the fire); the enemy Flint dummy in the squad Brutus's
    line still takes 3 hits (main 3, the first build 5), rounds off the corridor's line. Take14's
    recipe (skills.md: `-- --test BF_CHARACTER=2 BF_NO_SQUAD=1 ...`) and the sensor run (an e40
    Shrike set to fight at (4.5, 4.3), Tex walking in from z = 99.3): the same logs in the three
    builds, 16 hits from 1.47 s, "forgets Squad(2) (stealthed)" at 5.87 s, a contact again at
    18.20 s; and a contact at 74.8 m at 3.73 s, 26 hits from 7.80 s.
  * **Frame time**: a 16-Shrike fight on the test map (`-- --test`, `BF_TEST_FULL_SQUAD=1`, 16
    `shrike soldier@m09_a` set to fight in a row 38 m in front of the squad, 600 frames, the sight and
    combat logs on): 25.3 and 28.8 s of wall time for this build, 26.3 and 26.8 s for the first
    #244 build, 25.9 s for main (a first run of main took 40.2 s, cold): the spread of the runs is
    wider than any difference, and the render and the frame capture dominate; the corridor's cost
    (a ray and the bodies' cylinders for each contact seen, the hips' ray too with a log on) isn't
    resolved at this resolution.

  **Unchanged**: `cargo test` (`scan_by_the_team_table`, #175's table; the new
  `the_sight_ray_runs_between_two_points`); the test map's NPC fight of testtools.md, 270 frames, and
  the sensor run above (Brutus set to fight at (4.5, 4.3), Tex walking in from 95 m): the same
  sighting lines (the first at 77.5 m, "sees unit 4 at 42.2 m" ...), the hits' counts within what
  two runs of main's alone differ by (the load times move the frames a runs' events fall in);
  take14's recipe (skills.md): "forgets Squad(2) (stealthed)" at 5.87 and a contact again at 18.20
  in both; e23 staged as todo/132-mutants' F1: the same mutants act (the Ugly at 16.9 m stands and
  fires; the ledge Ugly approaches, leaves its 7 m area and walks back by PATH_TOWARD_HOME, but the
  squad shoots it too soon for it to loop, above), their contacts made from farther (a mutant sees
  the squad at 56.9 m where main's saw Tex at 48.0); e40's first 40 s (the same log, a frame 18
  pixels off) and sdm_e34's autopilot (the same log, 300 frames the same). What did change is in
  the tester's findings above.
  **The fix round on #384's cover** (main 51d4658's build against this branch merged with it;
  `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1 BF_COVER_LOG=1`, 15 fps; times from the first patrol's
  script start, sim 2.27 s). The merge brought three things in: `Sensor::sees_at`, the flank
  test's sight (FUN_0002f960), measures to the enemy's hips and casts the sensor's own
  head-to-head ray (`cover::Contact::head`), where #384's measured to a chest 1.1 m up and cast an
  eye-to-chest ray; the cover goals' hips (`cover::profiles`, its `Ctx`) come from the frame's
  `Seen::hips`, the one source of the characters' hips (`missile::root_point`) the aim and the
  sensor take them from too; and FUN_0002e330's T is 1.5 s for a target whose own brain is in
  cover or dodging (`brain::quick`, `Seen::quick`; `Lead::quick` before #547: ATTACK_COVER, DEBUG1's cover
  half, a stun, a knock-down, a dodge playing), 3.75 s otherwise, for both of its clocks. Unit
  test `the_blocked_shot_time_follows_the_targets_goal`.

  * **The first patrol at take07's own spot** (`BF_MAP=tutorial BF_TEST_GOTO=44,91,32.67,93.7
    BF_TEST_PANEL=a,1`, 50 s of the fight). With cover in, both terrorists take the cover points
    41-43 m from Tex where take07's leader stands, and no round strikes the terrain under 20 m in
    either build:

    | | main 51d4658 | this | take07 |
    |---|---|---|---|
    | the leader sees Tex | 12.7 s, 42.8 m | 11.6 s, 45.4 m | blip 12.8 s, ~43 m |
    | the leader goes to | h_1e75e701 (0.6, 65.2), 43.3 m from Tex, 11.6 m off; there 17.3 s | the same point, 14.1 m off; there 14.7 s | stands ~41 m off |
    | the second goes to | h_1772d797 (-0.6, 70.6), 40.8 m from Tex, 16.2 m off; there 19.3 s | the same point, 19.0 m off; there 17.1 s | |
    | first round (leader / second) | 18.1 / 20.1 s | 15.6 / 17.9 s | tracer 13.2 s |
    | first hit on Tex | 21.0 s | 16.9 s | 14.0 s |
    | hits on Tex in 50 s, their damage | 29, 38.6 | 33, 40.3 | |
    | rounds into terrain under 20 m (leader / second) | 0 / 0 | 0 / 0 | |

    This build sees Tex 1.1 s sooner (the head-to-head ray) and its leader is 2.5 m farther from
    its point, so it is there 2.6 s sooner and its first round and first hit come 2.5 and 4.1 s
    before main's: 2.9 s behind take07's first hit where main's is 7 s behind. What is left of the
    gap is the walk: the game's leader fires before it is at its point (take07's first tracer comes
    0.4 s after its blip), the demo's holds fire while it moves (#384's Not done: the fire on the
    walk to cover, FUN_00024f80 at 20 and 35 degrees). The corridor gate holds nothing at the
    points: the corridors from them are clear (head and hips), now and then both blocked for a few
    frames as a terrorist dodges out.
  * **The plate's spot** (`BF_TEST_GOTO=44,91,34.4,94.3`): the leader takes h_1772d797 (42.8 m
    from Tex) as main's does; the second finds no point facing Tex and runs ATTACK_VARY, which
    approaches to 26.2 m and fires from there: 38 of its 133 rounds strike the ridge under 20 m
    (main's: 5 of 118, its eye-to-chest ray cut there so it pursued to 24.5 m and fired from where
    the ridge isn't in its line), 14 hits on Tex in 50 s (main 30), the first at 20.9 s (main
    22.7 s). So the rounds into the slope are left for a terrorist that finds no cover and walks
    in to its stand-off: the ridge at 26 m, as at take07's spot before #384, not the gate or the
    aim.
  * **The lava yard** (`BF_TEST_GOTO=49.5,-15.5,62,-34 BF_TEST_GO_AT=999`: Tex on the plate; and
    `BF_TEST_GOTO=49.5,-15.5,46.26,-25.92 BF_TEST_GO_AT=5`: he walks to take08's spot at 5 s. The
    recipe without `BF_TEST_GO_AT` runs him into the pit's lava from 1 s: 30 sees him at 2.27 s
    and he is gone at 3.0 s, no round in either build).
    Main's build: nobody sees Tex across the pit (its eye-to-chest ray meets the hinters), no
    round and no hit in 80 s. This build: 29 is home at 2.5 s and stands facing along its run, as
    before, and sees no one; 30 sees Tex at 2.67 s (28.5 m) and takes 29's home cover point
    h_1ab28748 (65.2, -34.3), 5.4 m off and 24.5 m from his hips, is there at 6.2 s and the goal
    fails: "2.31 m off its cover point" (29 stands 0.8 m from the point; the two bodies'
    collision is the likely cause, the 0.9 m rule); it re-picks h_fd7b13b5 (82.3, -47.4), 19.5 m
    off and 42.1 m from Tex (at the rim; 45.8 m with Tex on the plate), is there at 11.5 s, and
    from there on moves between it and h_f47c2323 (83.2, -55.3) at its re-pick after 10 s at the
    point, dodging and stepping out. With Tex at the rim, whose walk starts at 5 s, its first
    round is at 12.1 s and its first hit at 13.4 s (7.1 and 8.4 s after Tex set off), 67 rounds
    and 14 hits in 70 s, all its rounds striking the terrain 50-70 m out, none the near rim. With
    Tex on the plate it never sees him from there, forgets him at 18.1 s, walks home (a 155 m
    route) and sees him at 22.0 m at 34.5 s: no point faces him, ATTACK_VARY, it stands 21.8 m off
    and fires from 35.2 s, 8 hits from 38.2 s. **It is not take08's**: there the terrorists fire
    from their homes, 20 m off, from 112 s (Tex set off at 107.1 s, 4.9 s before) and miss until
    129.68 s (22.6 s after), when one moves (the 23 s re-pick). The demo's 29, the one whose home
    is the cover point, never engages (its look is along its run: the idle looks are #26's), so
    30 takes its point, fails it and goes to a far one; nothing fires from the home cover point,
    so there are no rounds on the near rim to compare.
  * **Regressions** (main 51d4658's build against this one): e40's first 40 s, take14's stealth
    (16 hits from 1.47 s, "forgets Squad(2) (stealthed)" at 5.87 s, a contact again at 18.20 s)
    and the sensor run (a contact at 74.8 m at 3.73 s, 26 hits from 7.80 s) give the same logs;
    the test map's NPC fight (225 frames) tells the same story with **the squad's friendly fire
    gone** (Flint's and Hawk's hits on their own Brutus, 6 in main's run, none in this); e23's
    staging has the same cover story (h_f5f8f2ca at h_faf90c97, h_e187e355 at h_040fc844 ...: the
    Uglys' corridors from their points are clear, one contact's, Squad(1)'s, both blocked), and
    the ledge Ugly makes two PATH_TOWARD_HOME legs (34.9 and 39.2 s) where main's makes four
    (38.3, 42.7, 55.5 and 62.3 s), as the first #244 build's run did (the squad sees it sooner;
    not re-checked). Frame time, a 16-Shrike fight (600 frames,
    the combat log on): 11.8, 13.0 and 11.6 s of wall time for this build, 11.6, 12.3 and 11.5 s
    for main's (+2.5%, inside the runs' spread).

* **#384, the cover** (muted, in the background window, `BF_NO_FADE=1`; the runs are the test hooks'
  above; the fix round's, after the pick measured from the hips): take06's staging (Tex warped in
  first: the warp sets him on top of the block at that spot, the first floor it finds, and he drops
  to the ground in about half a second; warped in the frame the Ugly first looks, he was still up
  there, 5.7 m from h_eed0869f, and the Ugly took that point): the Ugly sees Tex at 3.9 m, refuses
  h_eed0869f (Tex 3.9 m from it, under 5), takes h_157fd721 (DEBUG1 in cover: its
  threat 0.33, Tex's 1.50), is there 4.5 s later and crouches, 13.5 m from Tex, facing him and
  firing; at 10 s it finds no other point and dodges left out of its home area, comes back by
  GOAL_PATH_TOWARD_HOME and takes the point again 2.9 s later, then steps out left the next times,
  every ~16 s. The three hits: at 500 hit points, hit for 97.3, 97.7 and 109.9 at the point, the
  cover is blown on the third (34.40 s, blacklisted) and DEBUG1 runs ATTACK_VARY, which fires 13.4 m
  from Tex until it's past its home area's edge (35.07 s, 1 m on from the point) and walks home.
  Flanked: with Tex walking off from 37 s it's flanked at its point at 38.60 s, done, ATTACK_VARY.
  take08's staging is "Cover" above: crouched at h_eed0869f 1.0 s after it saw Tex, 18.8 m from him
  (the first round, from the feet, sent it to h_157fd721 9.5 m off). The first patrol at take07's
  spot (`BF_TEST_GOTO=44,91,34.4,94.3`, Tex on the plate 8-9 m above them, the aim helper from 14
  s): TUTORIAL_terrorist_2, shot at 37.5 m, takes h_1772d797 (13.0 m off, 42.8 m from Tex) and is
  there at 23.8 s; _18 finds no point facing Tex (h_1e75e701 now just outside its 30-degree half
  cone by Tex's hips, h_1772d797 claimed) and approaches to 26.1 m as main's does; Tex's aim helper
  kills both by 25 s. The first round's had _2 at h_1e75e701 and _18 at h_1772d797. Not checked
  against the tutorial's footage. Against main's build (2138fb3), the first round: the tutorial's
  routes (every spawn router fired) and m09_a's start give the same brain log line for line; the
  test map's NPC fight draws the same goals (DEBUG1 for both, no cover for an NPC) and tells the
  same story, its hits' rolls differing between runs of either build.
* **#383, the fallback** (`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures; the numbers and take07's
  comparison are in [nav.md](../nav/verified.md) "Verified"): on e23 the third Ugly with Tex 2 m off posts
  EVT_TGT_TOO_CLOSE at once, starts ATTACK_FALLBACK (a one-entry route of the link walk, 9.1 m
  from its own point), backs off facing him and firing, BACKSTEP at 1.84 m/s (take07's 1.82-1.83),
  and is done 8.0 m from him after 3.5 s; the tutorial's wall sentry backs off along its walkway
  at 4.4 m/s (BACKPEDAL), is taken home by PATH_TOWARD_HOME and falls back again every 4 s (the review
  round's run: posts at 8.07, 11.47, 15.47 and 19.47 s, each fallback done 8.0-8.1 m off at 9.73, 13.73,
  17.73 and 21.73 s, as before); a test map NPC with Tex walking after it (`BF_TEST_WALK=1`, 2 m off)
  posts once, holds the tests that pass 1.5 s apart while its walk runs (its clock 1.47 and 3.00 s:
  "one is queued while its ATTACK_FALLBACK walks") and runs its 7 m straight to the route's end at
  4.20 s, then posts again at 4.53 s: a walk of 4.1-4.2 s a post, posts at 0.0, 4.5, 9.1, 13.7 and
  18.3 s (before the hold it re-posted every 1.53 s and started the walk again each time); on e23 a
  second warp of Tex 1.55 m from the third Ugly in the middle of its walk (23.45 s, its timer out)
  gives the same "not posted" at 23.47 s and the walk goes on to its route's end at 25.80 s;
  `BF_TEST_MOVE_BACK` walks the Ugly's 7 m behind it facing Tex, done at the route's end. The
  first patrol (`BF_BRAIN_LOG`), the tutorial's routes recipe, sdm_e34's autopilot (298 of 300
  frames) and e23's F1 are unchanged.
* **#383 with the cover** (main's 51d4658 merged in; `BF_NO_FADE=1`, muted, in the background; main's
  build `bf_play_51d4658.exe` for the comparisons): **F2b on take06's staging** (the Ugly crouched
  at h_157fd721 from 30.0 s, Tex warped 1.5 m from it at 36 s): the cover's hook keeps the first
  EVT_TGT_TOO_CLOSE (35.93 s, 1.35 m off: "kept by its cover goal's hook"), the cover fails in the
  same frame on its 8 m rule (the target 1.5 m off at its point, blacklisted; DEBUG1 runs
  ATTACK_VARY), and the next post 1.54 s on (37.47 s; take07's 10.11 and 11.74 s, 1.63 apart) draws
  ATTACK_FALLBACK, which ends the cover (the point let go) and walks the link walk's route
  h_157fd721, h_0dcdca06, h_1eb2ac93, h_f90e1c8c (8.0 m between its points, the one the footage's
  Ugly took) at BACKSTEP 1.20, 1.60, 1.78, 1.82, 1.84 m/s, through (-67.9, 37.1) at 38.53 s,
  (-69.95, 35.98) at 39.80 and (-71.14, 35.35) at 40.53, where the footage has (-68.00, 37.06) at
  12.91, (-70.00, 36.06) at 14.14 and (-71.36, 35.34) at 15.0: the same line, a steady 0.5-0.6 s
  ahead (the footage's stand-up). PATH_TOWARD_HOME takes over at 40.47 s (the Ugly 10.6 m from its
  home), as at 14.997 s there. Main's build on the same staging has the same log to the second warp
  (the cover failed, ATTACK_VARY) and no fallback. The plain e23 staging of the first round (Tex 2 m
  north, no cover point to be had: DEBUG1 runs ATTACK_VARY): the post at once, the walk done 8.0 m
  off after 3.5 s, as before the merge; the test map's chase and the wall sentry the same as before
  (posts at 0.0, 4.5, 9.1, 13.7, 18.3 s; 8.07, 11.47, 15.47, 19.47 s). **Unchanged against main:**
  #384's take06 and take08 stagings (the same brain and cover log line for line, 49 and 51 lines;
  take06's frames equal but for the sky: 345 of 750 identical, the rest differing in under 700 pixels
  each, all of them in the sky's upper right), #336's tutorial routes recipe (the same 288 lines but
  the search's microseconds). **The draw's second goal:** e23's ledge Ugly (a dead end: Tex warped
  2 m west of it, the walk away east is 5.2 m of links): ATTACK_FALLBACK refused ("no link walk of
  7 m"), ATTACK_COVER's pick refused too (every point is outside its 7 m home area but the one it
  stands on, 0.6 m off), at every post;
  with `BF_TEST_FALLBACK_REFUSE` the same on F2b's staging (Tex stands between the Ugly and the
  points it could take). A refused start leaves the cover fields as they were (the first run
  wiped DEBUG1's state at each post, `cover::start` resetting them before its pick, and its 5 s timer
  began again each time). **Not staged:** the draw's ATTACK_COVER *started* (a refused fallback with a
  cover point to be had): it needs a point that passes the filter with the target within 3 m and
  the cover not holding at the post, which e23 doesn't give by itself.
* **#385, ATTACK_VARY's behaviours and the fire on the move** (this build against main 8dd94a2's
  `bf_play_8dd94a2.exe`; `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`, 15 fps; the first patrol's times from
  its script start, sim 2.27 s). Unit tests: `the_brain_timer`, `the_draws_follow_the_timers`,
  `cover_and_fallback_start_the_fire`, `the_bodys_right`, `the_walk_fires_within_its_angle`
  (play_vary.rs), `the_event_stays_queued_while_its_goal_runs` (play_fallback.rs); all 325 pass.
  * **The first patrol at take07's own spot** (`BF_MAP=tutorial BF_TEST_GOTO=44,91,32.67,93.7
    BF_TEST_PANEL=a,1 BF_BRAIN_LOG=1 BF_COMBAT_LOG=1 BF_SHOT_LOG=1`):

    | | main 8dd94a2 | this | take07 |
    |---|---|---|---|
    | the leader sees Tex | 11.6 s, 45.4 m | 11.6 s, 45.4 m | blip 12.8 s, ~43 m |
    | at its cover point h_1e75e701 | 14.7 s | 14.7 s | stands ~41 m off |
    | its first round | 15.6 s, at the point | 12.3 s, walking to it (0.7 s after the sighting) | tracer 13.2 s (0.4 s after the blip) |
    | first hit on Tex | 16.9 s | 12.4 s (0.8 s after the sighting) | 14.0 s (1.2 s after the blip) |

    The walk to cover fires: the shot log's `off 89-90` is its aim 90 degrees off its body as it
    side-steps and backs to the point with the gun on Tex, 43-50 m off. The demo's sighting is still
    1.2 s before take07's blip (#244's finding: the pair table's schedule isn't modelled), so its first
    hit now comes 1.6 s before the take's, where main's came 2.9 s after it; from the sighting, the
    first round 0.7 s (take07 0.4) and the first hit 0.8 s (take07 1.2).
  * **The plate's spot** (`BF_TEST_GOTO=44,91,34.4,94.3`, the recipe the ticket measured): the leader
    sees Tex at 14.3 s (40.0 m) in both and first hits him at 16.3 s on its walk to h_1772d797, where
    main's did at 20.9 s: 2.3 s behind take07's 14.0 s (6.9 s before), 1.5 s of it the later sighting.
    The second terrorist finds no point facing Tex and runs ATTACK_VARY: the approach to 26.2 m (18.1 s),
    DODGE_SHORT as a pause behaviour, at its end the fire timer started and RUN_LATERAL drawn as a fire
    behaviour (4 s: it strafes 3 m firing), the target then beyond its stand-off, the approach again,
    the fire timer out, DODGE_SHORT, RUN_LATERAL, then STAND_STILL (2 s of fire) and a RUN_LATERAL as a
    pause behaviour, after which it stands holding fire to the end of the run (34.7 s on), as read.
  * **e23, the ledge Ugly in ATTACK_VARY** (h_e8008de4, h_032b0602: no cover point in its 7 m home area;
    `BF_TEST_WARP=24,me,-60.0,55.0,0 BF_TEST_TURN=25.5,40`, Tex 23 m north of it on the ground, the Ugly
    on its walkway): DODGE_SHORT as it sees Tex (sim 23.9 s; a pause behaviour, the init's), its end
    starting the fire timer, CROUCH (fires 5 s, a RUN_LATERAL refused first: no clear line from its end),
    the fire timer out, DODGE_SHORT, STAND_STILL (fires 2 s), RUN_LATERAL as a pause behaviour (1.4 s on
    the walkway), then it stands holding fire. take08's f6110 (the same Ugly, the same walkway, 32-36 m
    from Tex) in ATTACK_VARY from 44 to 56 s: IDLE, DODGE_SHORT_LEFT, CROUCH (49.2-51.4), IDLE, BACKSTEP,
    MOVE_RIGHT_BACK_SLOW: the same moves in the same kind of order (the frame strips side by side are
    in the developer's scratchpad, `vary_e23_compare.png`; at 23-36 m behind Tex both views show the
    figure small and dark). The draws are random and refuse often on the ledge: with Tex 15 m from it
    (`-61.0,47.5`) every move was refused (no clear line from the dodges' places, no 3 m link walk) and
    it stood holding fire from its first, pause, draw.
  * **The dodges** (the test map, `BF_TEST_VARY=94,96`, four NPCs set to fight 26-30 m from Tex): the
    Red Hand, the Shrike Soldier (m09_a), the Ugly and the Supermutant (e23) all have MT_DODGE_LEFT /
    _RIGHT and MT_DODGE_SHORT_* in their MOTION tables; the Red Hand played DODGE_RIGHT (clip 19, 1.83 s),
    DODGE_SHORT_LEFT (clip 20, 1.13 s) and DODGE_LEFT (clip 18, 1.90 s), the Shrike DODGE_RIGHT (clip 10,
    1.00 s), each followed at its end by a fire draw; the DODGE cooldown (3 s) refused the dodges drawn
    right after one; the Supermutant's were refused for no clear line from their places. **A type
    without the motions** (the decoded motion sets: ms_hound, ms_kingman and ms_hunter_lord have the
    dodges but no short dodges or crouch, ms_shadoon no short dodges, ms_shadoon_head none; every
    other enemy set has all three): the campaign Hunter Lord set to fight at `16,8` (`BF_TEST_NPC=
    "0.5,hunter lord@m09_c,enemy,fight,16,8" BF_TEST_VARY=96,94`) logs its motions (MT_CROUCH false,
    the dodges true, the short dodges false); every DODGE_SHORT drawn is refused ("the type has no
    MT_DODGE_SHORT motion") and the DODGE after it taken: DODGE_RIGHT (clip 6, 1.10 s) at 0.07, 3.20,
    6.33 and 9.47 s, each a pause behaviour whose end starts the fire timer (STAND_STILL then fires
    2 s). Its first dodge was sent on its first fight frame, before its model was in: the stands that
    follow (`vary::update`'s, `npc_fight`'s) let go of the drive, so before `stand_keeping_dodge` the
    clip never started and the motion wait saw the dodge over at once (0.07 s, no clip played).
    **No run:** its table has no MT_RUN, so its RUN_LATERAL's run drive had no clip and was dropped
    every frame: it stood in state 5 from 2.07 s to the end of the run. Its MOTIONs' transitions send
    a run request to its WALK (`goals::run_stand_in`); with `BF_TEST_VARY=90` it now walks the 3 m
    (WALK clip 25 at 1.43 m/s, (16.00, 8.00) to (13.77, 6.84) in 1.87 s), then stands, its strafe a
    pause behaviour.
  * **Regressions.** #384's take06 staging: the same story (h_157fd721 picked 9.5 m off, the hold, its
    10 s, the peek, PATH_TOWARD_HOME, the point again), the walk now firing (9 hits on Tex against 5 in
    the run) and 1.1 s longer (arrived 31.0 s against 29.9: its backing steps take FUN_0012cb40's 0.8 now;
    the game's crouches there 5.0 s after its DEBUG1, this build 5.6 s, main 4.5 s). #383's F2b staging:
    the hook keeps the first post (35.93 s) and the cover fails on its 8 m rule as before; ATTACK_VARY's
    first draw then decides: a RUN_LATERAL (half the draws) walks it out of its 9 m home area at 36.6 s,
    before the second post, so no fallback; with `BF_TEST_VARY=95` (CROUCH, which take07's Ugly showed)
    the second post at 37.47 s draws ATTACK_FALLBACK as before, PATH_TOWARD_HOME takes it home at 40.20 s
    and **the fallback starts again from the held event at 42.53 s, 6.1 m from Tex**, over at 44.07 s,
    8.1 m off (take07: PATH_TOWARD_HOME 17.45, ATTACK_FALLBACK 18.56 at 6.7 m, the walk 2.6 s). The
    tutorial's wall sentry (the guards' personality: no ATTACK_VARY) and the test map's Filthy Mutant 2 m
    from Tex: the same logs as main's. **Changed:** a test map NPC set to fight runs ATTACK_VARY past its
    approach and fires only in its fire behaviours' windows: the Ugly NPC 20 m from Tex drew a
    RUN_LATERAL as its first, pause, behaviour and stood holding fire for the rest of the run (main's
    stood and fired throughout).
* **#385's second round: the goals run over the attack goal** ([restarts.md](restarts.md); this build
  against main 564131e's `bf_play_564131e.exe`; `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`, 15 fps,
  `BF_TEST_HEALTH=5000` on Tex). The measure is the tester's (`holds.py`): of ATTACK_VARY's half-second
  rows (`BF_VARY_LOG=2`), the share standing in state 2 holding fire; with the hits that landed on Tex
  (the damage log's "-> tex" lines). Round 1 is the tester's runs of 1ee050b / 7cd33ff. Unit tests: 328
  pass (`play_restart.rs`: `the_shot_at_waits_for_the_fight_frame`, `a_reaction_pops_into_a_restart`,
  `the_dodge_runs_until_its_motion_ends`).

  | | round 1 | this | hits on Tex in the run |
  |---|---|---|---|
  | the tutorial's _18 at the plate, Tex idle (100 s) | 87%, longest 63.5 s | 50%, longest 29.0 s | 9 (round 1: 1); the leader in cover 46 |
  | e23's ledge Ugly, Tex idle 23 m north | 86% | 100% | - |
  | the same, Tex shooting at it (5000 hp) | - | 96%, longest 46.5 s | 1 |
  | a test map Red Hand 20 m from Tex, idle (60 s) | never fires after 0.6 s | 98% | 0 (main 50) |
  | the same, Tex shooting at it (5000 hp, the instant kill off) | - | 87-93% | 0 (main 50) |
  | a test map Ugly 20 m from Tex, idle | never fires after 0.6 s | 98% | 0 (main 30) |
  | the same, Tex shooting at it | - | 63-73% | 1-15 |

  * **What runs as read.** EVT_SHOT_AT draws `default`'s entry on near misses (the ledge Ugly: 127 near
    misses in 75 s, 7 GOAL_DODGEs, the rest NOOP, its GOAL_DODGE twice refused by the DODGE cooldown); a
    GOAL_DODGE or a hit reaction pushed over the attack goal ends it and, at its end, starts it again
    ("GOAL_DODGE over: its attack goal starts again", "the hit reaction over: ..."): the Red Hand NPC
    under fire had 3-6 reactions and 1-2 dodges so in two runs, each followed by ATTACK_VARY's start. The pursuit's end
    draws the attack goal again (_18 at 33.33 and 69.87 s: DEBUG1's cover test again, no point found).
  * **Why it still stands holding fire under fire.** The start again drops the behaviours and keeps the
    timers: the fire timer stopped, the pause "running" (never counted down), so its draw is a pause one
    again (`default`: DODGE_SHORT 2 : RUN_LATERAL 2). The DODGE_SHORT is mostly refused, by the DODGE
    cooldown the pushed GOAL_DODGE (3 s), a stun (2 s) or a knock-down (4 s) has just set (FUN_00040280,
    0x3f460, 0x40870), or for no clear line from its place; the RUN_LATERAL that follows ends in the stand
    again. Only a dodge taken by ATTACK_VARY itself (its end starts the fire timer at 1 s), the cover
    goal's gate or the fallback's update start the fire timer. As read; answers-385 §5 expected "firing
    again after each" restart, which these runs don't show: a question for the analyst (does anything on
    a pushed goal's pop, its end 0x3f440 or the motion wait 0x37790, start the fire timer?).
  * **The tutorial's _18** runs DEBUG1's ATTACK_VARY half because its pick finds no point, not because of
    FUN_00036970 (which holds: Tex's threat 1.10 against its own 0.08 at 25 m): with Tex on the plate
    (34.4, 94.3) h_1e75e701 (0.6, 65.2) is **30.27 degrees** off its facing against its 30-degree half cone
    (`BF_COVER_LOG=2`), h_1772d797 is the leader's (picked at 16.60 s), h_e65f0eee is 36.44 degrees off,
    h_09345e83 53.70, and the other two are over 50 m from Tex. A few tenths of a metre in where Tex stands
    decides the first; in take05 it may well hold the point, firing all along from cover as the analyst
    reads. A live read of the game's _18 (brain+0x44, +0x798, +0x510) would settle it. The marines aren't
    among its contacts in this staging.
  * **The first patrol at take07's spot**: the first hit at 12.3-12.4 s after the script start, as in round
    1 (take07: 14.0 s).
  * **The ledge Ugly idle**, 100% where round 1's ran 86%: its first draw (a pause one, the init's)
    refuses DODGE_SHORT for no clear line from its place (-65.2, 28.4), now built from its hips and raised
    again by FUN_0004cbc0 (the review's finding 2; round 1 took it from its feet and the dodge played), and
    RUN_LATERAL for no 3 m link walk, so it comes to STAND_STILL and holds from its first frame.
  * **The DEBUG1 retry gone**: _18's every-frame pick (526 refusals of each point in round 1's log at
    `BF_COVER_LOG=2`) is no more; DEBUG1 picks at its starts only.
  * **Regressions.** take06's cover staging: the same story to the frame (h_157fd721, arrival 31.00 s, the
    step out 41.07, PATH_TOWARD_HOME 41.80, cover again 44.33, arrival 48.07). F2b with `BF_TEST_VARY=95`:
    as round 1 (the fallback 37.47 s, PATH_TOWARD_HOME 40.20, the fallback started again from the held
    event 42.53, over 44.07 at 8.1 m, then CROUCH drawn as a fire behaviour: the fallback's update had
    the fire timer running); F2b's default draw as round 1 (a RUN_LATERAL out of its home area at 36.60).
    The wall sentry: the same 55 events (its h_0bb586cf draw, ATTACK_GUARD or ATTACK_GUARD_CROUCH, differs
    from run to run on one build: both stand and fire). The test map's Filthy Mutant fallback: the same.
* **#385's third round: the pause tick** (FUN_000126f0, [vary.md](vary.md); GOAL_REPOSITION_LOS_TO_TGT; merged
  with main a14f197; this build against main's `bf_play_a14f197.exe`, `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`,
  15 fps, `BF_TEST_HEALTH=5000` on Tex; the stagings in [test-hooks.md](test-hooks.md)). The measure: of each
  character's ATTACK_VARY rows, the share with the fire timer running and the longest stretch without it (the
  takes: the watch's +0x3a0 bit 0 in goal 8, or 120 with brain+0x798 = 1; the demo: `BF_VARY_LOG=2`'s
  half-second rows), with the share of rows holding fire and the hits on Tex (`BF_COMBAT_LOG`'s "hit tex").
  Unit tests: `the_draws_follow_the_timers` (rewritten round `Vary::ai_step`) and `a_strafe_in_the_pause_ends_in_fire`
  (play_vary.rs), `no_event_is_taken_over_the_dodge` (play_restart.rs); `cargo test --bins` 513 passed.

  | | fire timer running | longest without it | holding fire | hits on Tex (main) | round 2 |
  |---|---|---|---|---|---|
  | take01: the ledge Ugly, Tex idle 20 m below | 86% | 1.1 s | (37% at reason 4) | - | - |
  | e23's ledge Ugly, take01's staging (the others parked) | 71% | 2.5 s | 30% | 27 (32) | 100% standing holding |
  | take02: the same under fire | 82% | 1.1 s | (41% at reason 4) | - | - |
  | e23's ledge Ugly under fire (Tex's aim helper from 26 s) | 73% | 2.5 s | 30% | 20 (7) | 96%, 46.5 s |
  | take03: the tutorial's `_2`, DEBUG1's vary half | 79% | 2.1 s | - | - | - |
  | the tutorial's `_18` at the plate (DEBUG1's vary half), 110 s | 77% | 2.0 s | 41%, at most 5.5 s | 73 (38) | 50%, 29.0 s, 9 hits |
  | take05-09: F2b's Ugly in DEBUG1's vary half | 63-100% | 0.0-4.3 s | - | - | - |
  | a test map Red Hand 20 m from Tex, idle, 60 s | 85% | 2.0 s | 79%, 38.5 s (a pillar) | 20 (91) | 98%, no hits |
  | the same, Tex shooting at it | 72% | 2.0 s | 29%, at most 2.5 s | 55 (91) | 87-93%, no hits |
  | a test map Ugly 20 m from Tex, idle | 70% | 2.0 s | 30%, at most 2.0 s | 37 (30) | 98%, no hits |
  | the same, Tex shooting at it (44 s of rows) | 79% | 2.0 s | 56%, 15.0 s (a pillar) | 22 (30) | 63-73%, 1-15 hits |

  * **The cycle is take01's.** The ledge Ugly: CROUCH (fire-true, 5 s), the fire timer out, DODGE_SHORT or a
    STAND (both refused: no clear line from their ends) as its pause, "ATTACK_VARY's pause timer out: the fire
    timer at 2 s (FUN_000126f0 at 0x1b258)" 1-2 s on, a fire behaviour again: CROUCH, STAND_STILL, RUN_LATERAL.
    Its first draw is fire-true (the init's pause run out long before its fight), as take01's CROUCH; a test
    map NPC fighting from its spawn draws a pause one first. The demo's ledge Ugly holds less than take01's
    because its muzzle corridor to Tex below the platform's edge isn't blocked: no reason-4 stand and no
    EVT_SHOT_BLOCKAGE there (#244's corridor).
  * **The lateral run on take01's ground**: 36.27-39.27 s from (-61.1, 32.2) to (-67.3, 31.3), 6.2 m in 3.0 s,
    where take01's ran from (-61.2, 32.3) to (-67.2, 31.3), 6.0 m in 3.45 s (MOVE_RIGHT_BACK_SLOW): the same
    link walk. On the tutorial `_18`'s runs came to 2-6 m at 1.5-4.6 m/s (take03's `_2`: 4.3 and 7.3 m at
    3.5-3.9 m/s).
  * **GOAL_REPOSITION_LOS_TO_TGT**: `_18`'s EVT_SHOT_BLOCKAGE at 32.67 s (its muzzle line blocked 3.8 s) draws
    it: to its own point's link h_f748ef1b, 8.6 m off with a clear line, done at 35.40 s, the attack goal drawn
    again, DEBUG1's ATTACK_VARY, the approach to 26.2 m and a STAND_STILL that fires at 37.27 s; again at 104.2 s
    to h_09c7afbc, 2.9 m off. (The takes' 0.5 m in 0.5-0.6 s came from the ledge's own links.)
  * **The test map's pillars:** two of the four NPC runs ended up behind one (the Red Hand at (22.95, 14.43)
    crouched from 21 s, `BF_SIGHT_LOG`: "head blocked, hips blocked: the attack check refuses it, reason 4"),
    holding fire with the fire timer standing still to the end of the run; with the floor's strafes 2.4 m long
    (before this round's straight walk covered its 3 m) the same two runs didn't (66% / 34% / 60 hits for
    the Red Hand). [not-done.md](not-done.md).
  * **The first patrol at take07's spot**: its first hit 12.4 s after the script start (sim 14.67 s), 0.8 s
    after the sighting, as rounds 1 and 2 (take07 14.0 s, 1.2 s after the blip; main 16.9 s).
  * **take04's staging** (`_2` put at (90, 20), some 90 m off, from 4 s on, Tex at (32.7, 93.7)): `_18` alone takes
    h_1e75e701 at 15.20 s, as take04's does; with `_2` in the fight (take03's staging) `_2` takes h_1e75e701 and
    `_18` h_1772d797, as take03 shows. The cone test is the game's (FUN_00026060: fov / 2 plus the filter's
    +0x248, which FUN_00020170 zeroes and FUN_0002f270 doesn't write; the enemy's vtable +0x40 position): round
    2's 30.27 degrees was with Tex on the plate itself, where no take stood.
  * **F2b** (#383's staging): with CROUCH forced the second EVT_TGT_TOO_CLOSE comes 1.54 s after the first and
    draws ATTACK_FALLBACK at once (take05-09: 1.9-2.4 s after, the fallback 0.2-0.4 s on, in 4 of 5), then
    PATH_TOWARD_HOME and the held fallback again at 42.53 s, as round 2; with the default draw its first,
    fire-true, RUN_LATERAL took it out of its home area at 36.60 s before a second post (take06, the takes'
    run 2: a strafe out of 3 m, no fallback).
  * **Regressions** (each staging on both builds): #384's take06 cover, the same as round 2 to the frame (the
    arrival 31.00 s, the step out 41.07, PATH_TOWARD_HOME 41.80, the point again 44.33); #386's IN_GROUP
    throws at 28.60, 37.93 and 47.20 s as main's, the fourth at 59.60 against main's 56.53 (refused three times
    meanwhile for the 11 m rule, the Ugly 10.8 m from the group after ATTACK_VARY's moves); #374 / #428's
    Supermutant (its plates' GUTTERBALL at 30.93 and 37.80 s, the pound at 56.00, GUTTERBALL pushed into it at
    57.00, the pound's restart at 58.07) as main's, its attack goal drawn after the pound's event (the
    branch's order, 20.17 over 18) and its approach a frame sooner; the Molotov Mutant's run and the test map's
    Filthy Mutant fallback as main's.
* **#386, the grenade throw** (`BF_MUTE=1 BF_BACKGROUND=1`, captures at 15 fps and, for the cadence, a 60 Hz
  step; the recipes are in [test-hooks.md](test-hooks.md), the numbers against take06 and take08 in
  [throw.md](throw.md) "Against the footage"): the Frag Ugly's IN_GROUP throws at the squad: the use 0.23 s after
  the goal starts, the release 0.68 s after the use, the goal done 1.02 s after it, the next throw **9.30 s**
  after the first (take06 9.24-9.28, take08 about 9.4); its ENTRENCHED throws from Tex's cover point: the
  posts 3.00 s apart, kept while its cover goal holds the point, the throw point 6.0 m from the cover point
  at 23.0 m (power 0.57) and 14.3 m (0.36), the grenade 1.33 s in the air and the blast 1.53 s after its first
  contact; a throw from a crouch (`BF_TEST_AI_THROW` at 31 s with it crouched at h_157fd721): the goal starts at
  30.93 s, the use at 31.13 s plays no throw (the stand-up) and spends no grenade, the goal ends 1.07 s later and
  DEBUG1's start finds its point 0.67 m off (take06's 0.60 m) and runs ATTACK_VARY; the friend guard (a Molotov
  Mutant 17 m from the throw point refused every group event for 12 s, and none with the mutants put away) and
  the 11 m rule; the ledge Ugly's event throws (Molotovs, 32-35 m off) and a made-up cover grenadier's push from
  its walk to cover (`BF_TEST_GRENADIER`: the cover goal goes on after it). Frames: the Ugly's overhand throw at
  17 m (the squad's clip: wind-up, arm over the head, release at the log's release, follow-through) and the
  stand-up that throws nothing. **Not checked:** the pushes from state 7 and state 8; a take of an
  ENTRENCHED throw or a cover grenadier (none exists); the grenade in the thrower's hand. **Unchanged against
  main** (bf_play_99241a6, 15 fps): the player's full Frag on the test map (the same "2.13 m over the floor at 25.6
  m/s, 6.0 degrees up"), e23's take08 staging (F1) and the tutorial's first patrol (the same brain and combat
  log, line for line, 72 and 83 lines, but the grenade types the loader lists: the Molotov is in now), and
  sdm_e34's `BF_AUTOPILOT=1` (frames 0, 20 ... 520: 22 of 26 identical, the others within the noise of two
  runs of this build against each other, 21 of 26, whose frames 480 and 500 differ in 94% of their pixels; the
  autopilot's Frag leaves the hand at 30.13 s, comes down at 31.00 and goes off at 32.53 s in both builds).
* **#386's fix round** (the review's, same recipes): **the cover grenadier's walk asks every frame until the
  start accepts it** (brain+0x534 bit 8 is set only when FUN_00024540 returns 1, 0x31308-0x3132d): the ledge
  Ugly's push at Tex (no squad, Tex at (-65.3, 54.8), 24 m off, the others put away) is refused at 12.40 s by the
  throw's first world ray and **accepted at 12.73 s** as it walks on (24.4 m, power 0.61): use 13.00, release
  13.73 (2.29 m over the floor under its hand: the log was measured at Tex's feet, 6.98 m, before), the goal
  done at 14.07 s with "its cover goal goes on", the walk arriving at 14.93 s; the second walk's push is refused
  through 26.13 s and accepted at 26.53 s (23.5 m, power 0.59), where the first build, asking once at the walk's
  first frame, was refused every time. **A throw takes over a fallback walk:** the Frag Ugly (Tex at (-65.3,
  58.0)) starts MOVE_BACK at 21.93 s (`BF_TEST_MOVE_BACK`) and an IN_GROUP post at 22.4 s starts the goal at
  22.33 s (11.9 m, power 0.30) with "MOVE_BACK over: GOAL_THROW_GRENADE takes over" (`fallback::interrupted`,
  which `took_over` had made dead by dropping the walk first), the use at 22.53 s, the goal done at 23.60 s.
  `BF_GRENADE_LOG`'s "m from the thrower" for an AI grenade is from the hand it left ("57.3 m from the hand it
  left" for a Molotov over the ledge's edge). `cargo build --bins` clean, `cargo test --bins` 436 passed.
* **Calling for help** (#388, [calling-for-help.md](calling-for-help.md); the recipes of [test-hooks.md](test-hooks.md), 15 fps captures, the
  branch against main's exe a14f197 for the first round and a0898ed (with #385 and #405) for the fix round): **a call that reaches no idle
  friend changes nothing**: e23's cover stagings (take06 and take07's, the third Ugly's fallback), #386's two throw stagings and the test
  map's pounding Supermutant with a chip picked up on the way (`BF_TEST_CHIP=0,6,0.5`, 360 pictures), 300 pictures each, **0 differ**
  between main and the branch while the log shows the calls made (told nobody, or a friend already fighting that drops it at 18); the
  throw stagings differ in the last 3 of 300 pictures against a0898ed (frames 891-897), where the Frag Ugly dies at 57.00 s and its
  EVT_FRIEND_DEATH_NOISE reaches the three mutants within 15 m (two learn the killer, ADD OBJ TO CONTACTS: a radar blip and one mutant's
  stance), which main doesn't do. The earlier mismatch of the chip message on the pound (frames 218, 219 and 280-287) came from the two
  systems the module added to the schedule (`test_hook`, `deliver`): they are now called from inside `update_player`, and no system of
  the module is left. **The tutorial's first patrol
  differs where a call reaches the follower**: terrorist_2's cover pick at 16.60 s calls and terrorist_18, 3.9 m off and on its patrol,
  turns 0.4 s and runs toward Tex's point until it sees him at 19.00 s at 32.7 m (main: 17.60 s at 41.0 m); the first differing picture
  (frame 279) shows the follower's blip elsewhere on the radar (a yellow dot where main has a red one) and the pictures from there differ as
  the two fights go their own ways (207 of 300 against a0898ed; the aim helper's pick, hit rolls, the camera): the tester found the
  radar's second blip as take07's (5.7 s after the first, at about 20.5 m). take08 of todo/132-mutants
  shows two answers inside 15 m (7.8 m: the Molotov Mutant 0a820's INVESTIGATE as f6110's ATTACK_VARY starts; 13.9 m: 21d30's as 08b90's
  ATTACK_COVER starts) and the leash's refusal (the Uglys' 9 m areas); the demo, staged as the first pair, reaches the same
  (INVESTIGATE for the Molotov Mutant 8.6 m off, a refusal for the Uglys); 385's take03 has `_18` 4.1 m from `_2` going INVESTIGATE
  0.12 s after `_2`'s DEBUG1 (the demo: 3.9 m, 0.07 s). The unit tests (521 in all, 8 in `alarm`): the radius's inclusive 3D test, the
  facing's acos 0.98, INVESTIGATE_GUARD's memory (and its bearing, horizontal), a one-shot call dropped under a fight, the death noise's
  USER9 over USER1, an erased goal's event (a one-shot goes, one without decay stays), and a door's, a jump's and a landing's first point
  passed over for the second (on a built graph: the first draft of the test never met a door).
* **Calling for help, the fix round** (#388; the review's and the analyst's answers, todo/387-hearing answers §3, §5, §6): **an outranked INVESTIGATE
  is erased, not resumed** (the e23 first pair: the Molotov Mutant turns 1.9 s, runs, sees Tex at 23.5 m at 27.60 s, "GOAL_INVESTIGATE
  erased (priority 14.3): something outranks it" and its ATTACK_MOLOTOV starts; the tutorial's `_18` likewise at 19.00 s). **A shot in the
  back makes a contact with a point** (the tutorial's first patrol, `BF_TEST_WARP=13,me,10,50,180`, the two terrorists put 4 m apart
  facing away: "TUTORIAL_terrorist_18: shot at by Squad(3) 9.5 m off: a contact" and its call "about the point h_e86ea0dd (10.7, 48.9)", Tex's
  own point, "told TUTORIAL_terrorist_2 4.2 m", which turns toward the way to it; before, the entry had no point until the target was seen
  and the friend refused the call). **The guards call at their start** (the tutorial's guard `_16`, `BF_TEST_WARP=6,me,32.6,-50,0`:
  "GOAL_ATTACK_GUARD's start ... about the point h_f7375f3c (32.7, -64.4): told TUTORIAL_terrorist_3 12.3 m, TUTORIAL_terrorist_1 8.8 m",
  once). **The turn is fixed at its start**: a close first route point (the long-range call to `_18` at 10 s: it stands at (10.6, 51.8) facing
  173 degrees and its first waypoint (13.7, 51.9) is 3.1 m off, 90 degrees round) turns 1.1 s and ends ("has turned (1.1 s)"), where the
  old turn, aimed anew each frame, circled to its 3 s limit (the tester's report; take04 turns in 1.1 s). **CLOSE's start asks for the contact's point again**: with Tex warped from near (18.0, 34.6) to
  (-20, 60) during that turn, "CLOSE's start asks for the point again (0x32ad5): h_fea14f4f (-31.3, 59.9) now, h_10df1d8d (18.0, 34.6) when
  the goal began", and the route to it found none ("no route ... (Unreachable)": the goal fails and ends). Not staged: the fight's end before an
  alarm goal in the same frame (read, and every regression above passes), and `stuck_guard`'s call. `cargo build --bins` clean, `cargo test`
  521 passed in the bin.
* **#452, REPOSITION's loop on e34** (the game's too where the line clears now and then, the demo's alone where it never does:
  [vary.md](vary.md) "REPOSITION can loop"; the change is the doc and the `done` line's
  text, no behaviour; `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps, 1000 frames with `BF_CAPTURE_EVERY`, the recipe in [test-hooks.md](test-hooks.md),
  about 11 s of wall time a run; main 042ff07's `bf_play` against this build). The ticket's repro: **the same 105 event lines on both**
  (every REPOSITION, EVT_SHOT_BLOCKAGE, approach and approach-stop line of a 67 s run: `diff` empty, also against this tree's build before
  the log change), so the loop is main's, not this build's. h_e745ecea's cycle (the
  numbers are in vary.md) in the goal rows (`BF_GOAL_WATCH=0.25`): the approach's run ends at (10.5, -48.9) 25.7 m from Tex (it stands, later
  cycles crouch; own point h_1c9577e3), EVT_SHOT_BLOCKAGE at 25.47 s, REPOSITION's BACKSTEP walk from (10.5, -49.0) to (13.3, -47.9) in 2.2 s, the redraw at
  27.73 s ("GOAL_ATTACK_COVER refused (its start: no cover point to be had)", then "its attack goal 8 ... approaches beyond its stand-off",
  "approaches its target 28.2 m off: a route of 8 entries, 26.0 m"), the approach's stop at 28.67 s, 26.1 m, the crouch at (10.7, -48.8), the
  next post 31.47 s: the cycle again, 7 times complete in the run (8 starts). What stopped each guess: the muzzle at the stop spot, with a throwaway print in
  `corridor` (reverted; run twice): the blocker is terrain 11-13 m out near (-0.4, 32.1-32.6, -45.0), within a few decimetres of the line (the
  muzzle at world y 30.4-31.0, Tex's hips 33.8 and head 34.6: he stands 3 m higher, and has slid from the warp spot (-9.07, -41.01) to about
  x = -13.7 by 26 s, which is why the log's distances are 25.7 m, not 21.6), and a third character cut the line for a few frames only, so it is
  not a friend in the line; the own point is B after the walk and the approach's own point-keeping puts it back on h_1c9577e3, so
  it is no stale own point either; the pick order is the data's (`g.nodes[own].links`, FUN_0014f860's upkeep, [../nav/graph.md](../nav/graph.md):
  one-way links in data order). The brain log's `muzzle corridor` lines at B (27.27 blocked, 27.33 head clear, 27.60 blocked, 27.67 head clear,
  27.73 blocked, then blocked to 31.47) and the `done` lines' clocks (0.0-0.7 s) show a line that grazes the bump. Read in the decompiled
  code, not seen in the game (no e34 footage of a blocked Heavy; the optional take is in todo/452-reposition-loop/leads.md §2):
  FUN_0002a110 (no muzzle test, no memory), FUN_0002a870 (no attack check), FUN_0002c9d0 (the approach whatever the distance), FUN_0002d710's
  state 1 (the stop at 26.25 m, as FUN_0002e9c0's), FUN_0002e330 (read in full: goals 7, 8, 14, 51 and 120 only, no flag of its own;
  FUN_00012320 / FUN_0004dff0 / FUN_00012440 are the event's constructor, post and destructor). Captures (`BF_VIEW_AT=17.2,33.2,-51.4,111.7,-6`
  from behind the stop spot): the Heavies crowded on the slope at 24-30 s; looked at, nothing compared with footage, there is none.
  `cargo build --bins` clean, `cargo test`: 144 in the lib, 854 in the bin (the first round's build).
  **Round 2** (the reviewer's; docs and comments only, no build or test run: the build slots were in use, the lead builds at the merge).
  Read in the asm and the C, not seen in the game: **FUN_0004a780 calls FUN_0002e330 only while the brain's event heap holds an
  EVT_ENEMY_SEEN** (FUN_00023110 with EDI 4, 0x4a7fb-0x4a80f), the own brain isn't in a dodge, stun, knock-down or cover goal
  (FUN_0002e2e0) and the entry's ray bit 3 or muzzle bit 4 is clear; on 7 or 0x21 (or unseen over 10 s) it deletes that event about
  the target (FUN_0003d920(contact, 4), 0x4a833-0x4a83b) and drops the kept entry; the re-pick FUN_0004ab70 (non-squad: FUN_000239d0's
  picker, scorer 0x49af0) takes the strictly nearest contact whose entry has +0x80 bits 0, 3 and 4 set (0x49b82-0x49ba9; a squad AI's
  scorer 0x49a70: bits 2, 3 and 4, the highest threat), and FUN_0004a860 posts the fresh EVT_ENEMY_SEEN (0x4aadd-0x4aafa) that draws
  the attack goal once the pick has a contact; ATTACK_VARY's state 2 approaches only a target beyond the stand-off (0x2ddfa-0x2de07),
  where the start FUN_0002c9d0 approaches at any distance. So the first round's "no per-spell flag" and "a chain of REPOSITIONs from link to
  link" were wrong (the game posts once per spell: the gate is the queued event the give-up deletes), "nothing in the chain is the demo's
  own" overclaimed, and "past the stand-off" should have been "farther than the approach's 26.25 m stop" (B is 28.0-28.5 m off, inside the
  30 m stand-off); vary.md, sight-and-contacts.md, alert-and-the-fight.md, the code map and two comments in play_goals.rs say so now. Also
  corrected there: the sight ray at the stop spot is cut as well (its blocked clock at h_e745ecea's eight posts, from the brain log: 3.6, 3.3, 3.5, 3.5, 2.6,
  3.6, 3.5, 3.5 s of the 3.75 s), so the cut isn't a muzzle-height artefact (its blocker wasn't printed), and of the three Heavies only
  h_e745ecea runs h_eed3a76a (h_f949aed9 and h_eb47cff5 run h_032b0602; the two Soldiers h_eed3a76a). **Known divergence, not fixed:** where a
  point's muzzle line never clears the game's Heavy would hold there with no target, and the demo loops (its `sense` always has a target,
  `reposition_walk` redraws the attack goal whatever the pick did): the brain's target pick as the game does it is #547. Found,
  not changed: the mid-REPOSITION `EVT_SHOT_BLOCKAGE` log line and `sense`'s target drop (the game's FUN_0002e330 posts nothing in goal
  110), and the demo's per-frame corridor against the game's pair-table tests (vary.md, "Not modelled").
  **Round 3** (the reviewer's again; docs and comments only, no build): FUN_0003d920 has two callers, not one: the give-up (0x4a83b) and the
  message handler's case for EVT_TGT_LOST_SIGHT (0x3ebf8, jump-table entry 3 = 0x3ebc8, found through the byte table 0x3edec), which looks for 7
  in the brain's mode table (FUN_000230a0), deletes the queued EVT_ENEMY_SEEN about the contact, and only then queues the 7; the 0x21 case
  (0x3dfe2) deletes nothing, and FUN_0004dff0's post is synchronous, so on a 7 the give-up's own call matches nothing. One post per spell holds
  either way. FUN_00023110 has five callers (0x36df9, DEBUG1's event hook, is where Ghidra has no function). Read in this round, which closes
  round 2's untested item: the goal class table, in FUN_000560c0 (the static initialiser behind the thunk 0x309be0), has goal 110 at 2 (no bit 5),
  as the attack goals, so FUN_00055c00 erases the ATTACK_VARY under REPOSITION and nothing but a fresh EVT_ENEMY_SEEN draws it again; and
  FUN_000377b0 runs the target pick every AI frame under such a goal (0x37820-0x37833), REPOSITION's included. The target-pick divergence
  is #547.
* **#547, the target pick** ([sight-and-contacts.md](sight-and-contacts.md) "The target", [vary.md](vary.md) "REPOSITION can loop";
  `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps, main 32a4a56's `bf_play` against this build with the same hooks, `python tools/capture_diff.py
  frames` and `state` on each pair, whose `*.ids` lines are entity ids: [../testtools/captures.md](../testtools/captures.md)). **#452's
  repro** (the recipe in [test-hooks.md](test-hooks.md), 1000 frames, every 50th kept): main's REPOSITION started 10 times and was walked to
  its end 9 (h_f949aed9 seven times, the last at 63.93 s); this build's starts 8 times, each on a give-up ("gives Squad(3) up (FUN_0004a780,
  FUN_0002e330: EVT_SHOT_BLOCKAGE (0x21): its muzzle line blocked 3.8 s ...): the EVT_ENEMY_SEEN about it deleted (FUN_0003d920)", then "its
  attack goal 8 ends": h_e745ecea at 25.13, 32.87 and 37.80 s, h_f949aed9 25.13 and 30.53, h_eb47cff5 37.20, the Soldier h_1c1efc38 25.93
  and 57.33). Two are walked to their end (h_f949aed9 26.20 s, h_e745ecea 27.27 s: "the heap's front taken (the base goal, no EVT_ENEMY_SEEN
  being queued)"; h_e745ecea stands in its base goal 1.4 s and takes Tex back at 28.67 s, when a frame of the flicker clears both lines),
  and six end mid-walk on the pick's post ("REPOSITION_LOS_TO_TGT ends: EVT_ENEMY_SEEN about Squad(3) posted (FUN_0004a860)", 26.33 to 57.80
  s), the attack goal drawn afresh from it. From about 40.5 s the three Heavies hold spots whose lines clear (h_e745ecea's corridor clear at
  40.60 s, its attack check passing at 41.27) and fire: the frames from Tex's camera have their bolts coming in at 43.3, 50.0 and 56.7 s.
  **A line that never clears** (the same with `BF_TEST_MUZZLE_CUT="h_,20"`, every brain's muzzle line cut from 20 s, and
  `BF_VIEW_AT=17.2,33.2,-51.4,111.7,-6`): each Heavy gives Tex up 3.75 s into the cut (h_e745ecea and h_f949aed9 at 21.47 s, h_eb47cff5
  22.87), walks its REPOSITION to the end (23.00, 25.00, 27.07 s), takes its base goal with no target, walks home (home at 23.73, 38.00,
  41.87 s), stands (GOAL_IDLE_VARY) and forgets Tex 15 s unseen (37.40, 40.93, 57.00 s): 3 REPOSITIONs started and 3 ended in the run, none
  again, where main's loops; the frames show the Heavies walking off the slope at 30-37 s and one standing at its home from 40 s on. One
  brain cut alone (`h_e745ecea,20`) is no fair stage: its friends' calls (EVT_ALARM_CLOSE_RANGE about Tex's place) draw it to INVESTIGATE
  there, and it walks round him with no target (the hook's own: the game has no such cut). **EVT_ENEMY_SEEN** is posted once per new target
  ("EVT_ENEMY_SEEN (4) about Squad(3) posted (FUN_0004a860)", relayed to the event-triggers, #450), deleted by the give-up, and the post
  ends the running attack goal and a REPOSITION or PURSUE (above). **The sweep** (brain/test-hooks.md's cases, the e34, e05, tutorial and
  sdm_e34 captures): the same frames and state lines (but the ids) on tutorial, sdm_e34, e05, the first patrol walked (`tut_patrol`), e23's
  alarm and hearing stages and the test map's Ugly. Different, each explained: e34's standard capture (2 frames from frame_100: the four
  mutants' first picks wait for their lines, h_ef021292 6.20 s against 5.47, h_1e37961a 8.07 against 6.60, h_1730a68c 6.80 against 6.60,
  h_f40b4328 one frame); the plate (`tut_plate`, 63 frames from frame_270: `TUTORIAL_terrorist_2` sees Tex at 16.47 s with its lowered gun's
  corridor (1.08 m over its feet) blocked, hears Tex's fire and turns to INVESTIGATE at 17.20, and takes him at 17.27 once the head corridor
  clears, against 16.47; the plate's ATTACK_VARY stage the same way, 17.60); the shot in the back (`tut_shot_back`, 10 frames from
  frame_350: identical to main's to 22.67 s, the give-up's moment, and the REPOSITION it starts is ended at 23.40 by the pick's post where
  main's walked it); take06's stage (17 frames from frame_430: h_e187e355 takes Tex one frame later, 27.73 s against 27.67); the ATTACK_VARY
  stage on e23 (`e23_vary`, Tex 15 m north of the ledge Ugly: h_e8008de4's lowered gun, 0.78 m over its feet, has its corridor cut by its
  ledge, so it never takes Tex, and h_f5f8f2ca's GOAL_ALERT ends at its start with no target, 0x2bfe5: its corridor stays cut too; the stage
  is the demo's, not a take's); take01's stage (#385's footage: the ledge Ugly takes Tex at 25.47 s against 23.93, then runs its ATTACK_VARY
  as before); the #389 alert take's stage (identical to 29.93 s, GOAL_ALERT unchanged). Target switches: e23's throw stage, e05's open
  ground and e34's fight (#444's) switch targets more (55, 62 and 6 switches, 26, 19 and 2 of them under 0.5 s apart, against main's 6, 11
  and 0), each switch drawing the attack goal afresh, as the demo reads the pair table's bits every frame where the game renews them on its
  schedule (FUN_00057890: not modelled, sight-and-contacts.md); and e05's per-frame ATTACK_GUARD draws (CANT_ATTACK 93 and HIDE's retry) are
  main's too (140 starts on h_0135f267 there, 50 on h_eb2d427b here). Not seen in the game: no footage has a contact's lines kept cut (the
  e34 Heavies have none), and the lowered gun's muzzle height is the demo's carry pose: the game's muzzle is the gun as posed too
  (FUN_00232180, no ready pose), its height has since been read live (#548: the Ugly's calm gun 0.65 m, "#548" below; todo/452-reposition-loop/leads.md §A.5 asked for it). Unit tests:
  `the_pick_takes_a_contact_back_only_with_both_lines_clear`, `the_lost_target_events_follow_the_clocks`, `the_ray_bit_and_its_clocks`.
  `cargo build --bins` clean, `cargo test` 144 in the lib, 880 in the bin. The tester's measures of the same build: the plate's
  `TUTORIAL_terrorist_18` takes Tex 2.6 s later than main (17.20 -> 19.80 s, its first hit 17.4 -> 21.3 s) and e05's turret stage's Red
  Hand h_f314cb63 3.3 s later (it sees Squad(0) 48.9 m off at 11.00 s with its muzzle line blocked and takes him at 14.33 s): both the
  lowered gun's corridor waiting to clear, the game's kind of delay (leads §A.4).
  **#547's review** (`Goals::chase`: a REPOSITION or PURSUE's event kept until it goes, [alert-and-the-fight.md](alert-and-the-fight.md)):
  the goals that take the character over set the goal aside and `think` draws its event's entry again after them, where it was dropped
  for good (`a_chase_runs_on_after_a_hit_reaction`: PURSUE, a knock-down pushed over it, PURSUE again after the same contact once it
  pops; `a_pursuit_taken_over_keeps_its_event` for `restart_attack`, `fight_paused`, `took_over` and `redraw_attack`); a REPOSITION or
  PURSUE whose contact is forgotten ends with the fight, and a give-up's event and a post not yet taken with it, where a PURSUE that
  outlived the fight held a friend's call (14.3) off with its 17.4 (`a_chase_ends_with_its_contact`; both tests fail with the round-one
  code); the stuck handling's ATTACK_GUARD draws no attack goal after it without an EVT_ENEMY_SEEN queued; a turret's ATTACK_GUARD is one
  of FUN_0002e330's goals and a call's INVESTIGATE_GUARD isn't (`the_lost_target_events_need_the_goal`). Against main 32a4a56 with the
  same hooks: tutorial, sdm_e34, e05, `tut_patrol`, e23's alarm and hearing stages and the test map's Ugly have the same frames (0 of
  12, 12, 12, 60, 60, 45 and 45 differ) and state lines (but the ids); #452's repro and the cut-all run have the same state lines as the
  round-one build's (the ids aside), so the counts above hold, and so do the cases round one changed (e34's standard capture, the plate's two
  stages, the shot in the back, take06's, `e23_vary`, the throw stage, e34's fight, e05's open ground, take01's and the alert take's
  stages): none of them has a REPOSITION or PURSUE taken over. Staged in #452's repro with `BF_TEST_ALARM=25.6,h_e745ecea,cant` (its
  CANT_ATTACK's GOAL_HIDE over the REPOSITION it started at 25.13 s): the REPOSITION is set aside under the hide, its 17.4 still
  outranking the friends' calls ("against 17.4", 26.33 s), until the Heavy forgets Tex, unseen 15 s on its way to its cover point
  (36.47 s): the fight's end takes the event with it, and what it hears from then meets the walk home's 1.5 (EVT_SOUND_WEAPON_FIRE
  "against 1.5" at 36.80 s). The redraw after a goal over
  it ends has no capture (no stage here gets a dodge, a reaction or a short goal over a REPOSITION or PURSUE): its unit tests only.
  **take01's places** (#385's footage; `BF_TEST_PUT` puts the ledge Ugly
  h_e8008de4 at (-62.10, 32.28) turned to Tex, heading 185, Tex warped to (-60.31, 52.36) facing it, no `BF_TEST_TURN`): at its first
  sight, 23.93 s, the lowered gun's corridor (0.78 m over its feet) is clear to Tex's head (the hips' blocked) and the Ugly takes him at
  once, as take01's Ugly took him from its lowered gun (the ready timer at 0.00 until the pick, leads §A.3). The sweep's take01 stage
  leaves the Ugly facing as it stood (127 degrees) until `BF_TEST_TURN` at 25.5 s, and its gun, held to the side, has both corridors cut
  till then (its pick at 25.47 s). So the demo's lowered muzzle wasn't too low at take01's spot, as it stood then (no model lift), and the
  model's lift wasn't needed there; #548 gave the muzzle the lift, which lowers an Ugly's by 0.117 m and cuts this corridor (the next
  paragraph). `e23_vary`'s "never takes Tex" (Tex 15 m north of the ledge Ugly: its corridor reads head and hips blocked at its first sight, 23.93 s, and never changes) is then what the code does with both corridors
  cut at every test (no target, so no attack check and no raise); whether the game's lowered gun is cut there too needs the live read
  of leads §A.5. `cargo test` 883 in the bin.
* **#548, the muzzle's lift** ([sight-and-contacts.md](sight-and-contacts.md) "The muzzle corridor", [../play/first-person.md](../play/first-person.md) "The shots";
  `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures, main ef258a4's `bf_play` against this build with the same hooks, `python tools/capture_diff.py frames`
  on each pair, and the brain logs with the muzzle heights and the route search's microseconds masked; the 20 cases are the recipes of [test-hooks.md](test-hooks.md) and
  the #547 notes, the tester's own scripts not at hand: the plate's, take01's and e05's turret stage rebuilt from them, the plate reproducing the tester's
  `TUTORIAL_terrorist_18` at 19.80 s on main). **The change**: the muzzle (`play_reticle.rs` `muzzle`: the AI's and the turret AI's corridor, the brain log, the
  reticle's lock reach) and the third person's shots' root (play.rs) take the model's root as it is drawn, lift included, as the head point does. The lift is the game's own
  number ([../squad/standing-on-the-floor-and-scopes.md](../squad/standing-on-the-floor-and-scopes.md): the idle clips' `root-height` against the demo's, `BF_LIFT_LOG=1`),
  and **it is not always up**: an Ugly's lowered gun is 0.117 m lower (0.78 -> 0.66 m over its feet), a Molotov or Filthy Mutant's 0.11 lower, Hawk's 0.15 lower, a Red
  Hand's 0.072 higher (1.20 -> 1.27 m; the Heavies' 1.32 -> 1.39), and Tex's shots leave 0.168 m higher (`BF_SHOT_LOG` on sdm_e34: 0.38 -> 0.55 m over his node; the
  flash and the tracer start 0.17 m higher in the pictures, 104 of 120 differ in them, at a mean of at most 0.24).
  **The #547 first-pick delays are not the lift's**: the plate's `_2` takes Tex at 17.20 s (17.27 on main) and `_18` at 19.73 (19.80); e05's turret stage: the Red Hand
  h_f314cb63 sees Squad(0) 48.9 m off at 11.00 s with the line cut at head and hips on both builds (muzzle 1.20 -> 1.27 m) and takes Squad(3) at 14.33 s on both, the gun
  "still rising", taken as clear; e23's ledge Ugly h_e8008de4 (`e23_vary`) never takes Tex on either (0.78 -> 0.66 m, head and hips cut on both). So 0.07 s of the
  tester's +2.6 s, none of its +3.3 s, none for the Ugly: what cuts those lines isn't the muzzle's lift.
  **The sweep**: *nothing changes* where nobody sights Tex or fires, tutorial, sdm_e34, e05, e34 (10 to 30 s) and `tut_patrol`: 0 of 30, 30, 18, 18 and 30 pictures differ, the
  brain lines the same. *Only the shots' origin*: the test map's Ugly (`test_ugly`: the same 51 lines; 21 of 30 pictures, max mean 0.045, its tracers). *The Red Hands* (the
  plate, 1.08 -> 1.15 m): `tut_plate` 49 of 104 pictures from frame_275 (17.9 s; the fight then runs differently: `_2` dies at 19.00 s where main's did at 19.93, and by
  frame_365 a tutorial panel is up where main's shows none), `tut_plate_h` (Tex 5000 HP; 46 of 104, max mean 0.94: `_2` 17.53 against 17.60, and `_18`, its walk 0.07 s
  sooner, first sees Tex at 19.67 s where main's did at 18.20: its pick 20.33 against 18.47), `tut_back` (61 of 104, max mean 0.81: the same picks, `_18`'s corridor lines a
  frame later, 15.00 s for 14.93). *e34 and e05*: #452's repro (`e34_452`) has the same 13 target posts and 8 give-ups (25.13, 25.13, 25.93, 30.53, 32.87, 37.20, 37.80, 57.33 s
  on main; 21.27, 25.00, 25.93, 31.87, 37.13, 47.73, 49.07, 55.07 here) and the same first sightings (the Heavies' muzzle 1.32 -> 1.39), 15 of 20 pictures, max mean 2.4; e34's
  fight (#444's, `e34_fight`) the same 13 posts and 6 switches, 23 of 31 pictures, max mean 2.0; e05's turret stage the same picks (31 -> 32 posts), 4 of 18 pictures, max mean
  0.23; e05's open ground (`e05_open`, 24 of 30 pictures, max mean 0.35) moves 13 of the 19 first picks both runs have, all earlier (0.07 to 1.86 s), and three brains that pick
  in main's run don't in this one. *e23's mutants* (their lowered guns 0.11 m lower): `e23_vary` the same picks bar h_e187e355's, 27.93 -> 28.47 s; take06's stage h_e187e355
  27.73 -> 27.93, h_e880d3c3 sees Tex at 34.27 (34.80), h_14b9e823 at 31.27 where main's never did; the alarm and fight stages the same picks (9 and 10 of 30 pictures, max mean
  0.35 and 2.3: the shots, the fight stage's first difference a hit on the pelvis for the thigh); the throw stage h_e187e355 27.60 -> 27.80, the rest the same. **take01's
  places regress** (the next paragraph). **The target churn** (the demo's per-frame pair bits against the game's schedule, FUN_00057890, not modelled: #547): posts after a
  brain's first, main -> this build, e23's throw stage 34 -> 77 (19 -> 57 under 0.5 s apart; the Molotov h_14b9e823 30 of them, the Ugly h_e187e355 24) and e05's open ground
  75 -> 144 (25 -> 77); the others the same (e34_452 8 and 8, e34_fight 6 and 6, e05_turret 23 and 24). The count follows the muzzle's height in no steady way: with a
  throwaway offset on the muzzle (`BF_T548_DY`, reverted) e05's open ground gives 121, 101, 78, 163 and 136 target posts at -0.10, -0.072, -0.03, 0 and +0.03 m (main's 97) and
  e23's throw stage 91, 95, 75, 84, 75, 54 and 85 at -0.10, -0.072, -0.03, 0, +0.03, +0.06 and +0.117 m (main's 41, and 41, 44 and 44 with Tex's place moved 1 and 2 cm); the
  third person's shots left lift-less give 84 and 149 posts (against 84 and 163), so it is the AI's muzzle that moves it. The long contacts at 45-50 m flip the nearest-contact
  pick on a grazing line, whichever height the muzzle has (h_1cf1fadf's two squad contacts, e05: both builds), and any height changes the fight's course and so the count: the
  known mechanism at another level, not a new one.
  **take01's places regress** (`BF_TEST_PUT` puts the ledge Ugly h_e8008de4 at (-62.10, 32.28), the live read's place (-62.101, 24.359, 32.279), turned to Tex at heading 185,
  Tex at (-60.31, 52.36)): at its first sight, 23.93 s, the lowered gun's corridor (0.78 m over its feet) was clear to Tex's head and the Ugly took him at once, as #385's
  take01 Ugly took him at 2.814 gt with the ready timer at 0.00 before (a look-around keeps it at 0.00 too, so that take's pick need not have been from the hanging gun: see the live read below); with the lift the muzzle is 0.66 m, both corridors are cut, and **it doesn't take Tex** in the 34.7 s run
  (`take01`); the next Ugly h_eef1a370's first pick 24.73 -> 34.87 s, h_f5f8f2ca's 29.33 -> 29.53; with `BF_TEST_TURN` (`take01_turn`) the same, h_e8008de4's 25.47 -> none.
  Bisected with the throwaway offset: the corridor clears from a muzzle of about 0.77 m (cut at 0.76, clear at 0.78), and what cuts it is a placed object's collision (a body
  that isn't terrain) at (-62.29, 24.64, 34.82), 2.49 m ahead of the muzzle at (-62.57, 25.09, 32.38), whose top stands 0.2-0.35 m over the platform's floor, grazed by the
  line (take01's video has a railing's bars crossing the distant Ugly; whether this body is the railing wasn't checked). **Settled by a live read of the game's muzzle cache**
  (`todo/548-muzzle-lift/notes.md`: `[weapon+0x22c].y - [char+0x458].y` on the retail ledge Ugly at 10 Hz, thousands of samples over four recordings and 13 headless runs): its
  calm standing lowered gun is **0.65 m** over its feet (median 0.64-0.66, sway 0.52-0.84), so the lift is right (0.66 m here) and 0.78 m was too high, and **the game's Ugly does
  not take Tex from that pose either**: #548's own re-recording of take01 (the notes' S1, a different take from #385's, whose Ugly picked at 2.814 gt) never picked in 26 s and 2 of 7 headless runs of the same staging never picked in 15 s, the contact's
  "own muzzle line clear" bit staying 0 while the pistol hung (about 83 s of such frames). It picked only when an idle variant (GOAL_IDLE_VARY: the look-around, the crouch, the stand-up) lifted
  the muzzle over 1.0 m (1.03-1.50) or put it about 1 m ahead of the feet: 11 of 11 flips of the bit (a correlation, not a controlled test: the cache is rewritten every update, so the muzzle was not forced), the pick in the same 0.1 s sample or 0.1-0.2 s later in 10 of the 11 (take02's 0.94 s later) (run 1 at 0.91 s, runs
  3, 5 and 7 at 1.85-1.87 s from the look-around, run 4 at 9.94 s crouched). At e23_vary's place (Tex 15.3 m north) the game's Ugly took Tex 7 of 7 (take02 and six headless runs; the first picks, 1.35 to 24.84 s, are counted from the unfreeze and each came within 0.1-0.2 s of its flip (take02's 0.94 s later; run 6's about 3.5 s after its last noted flip at 8.35 s); five of the six runs flipped with the gun up or forward, 1.03-1.49 m, and run 6 walked off the ledge, goal 106, and flipped while descending with the muzzle at 0.41-0.81 m, so it is not the same way). Heights read: gun up standing 1.11-1.28 m (1.40-1.46 for 0.3 s after the raise), crouched with the gun down 0.50-0.95 m (median 0.75), the look-around 1.26-1.52 m.
  So the demo's take01 never-pick **is the game's too, without an idle variant**, and **the missing piece is the idle variants themselves** (done since #620: [idle-vary.md](idle-vary.md); the demo's calm Ugly hung the gun
  for good where the game's cycles hanging, look-around, crouch and walks: in 164 s of a blinded ledge Ugly the muzzle was over 1.0 m 7.6 % of the time): a follow-up, not a taller carry height.
  The demo's e23_vary, same build, `BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-61.0,47.5,0"` (700 frames, 46 s): h_e8008de4 sees Tex at 23.93 s with
  its muzzle at 0.66 m and **never takes him**, on main fff532b too (0.78 m): it does not reach the game's 7 of 7, which needs the variants. What the demo's raised Ugly does (e23's fight stage, `BF_SHOT_LOG`, the shot
  origins over the feet, the pelvis being `p.position` 1.05 m up): 1.34-1.49 m standing with the gun up and 0.81-0.84 m in the first two shots, against the game's 1.11-1.28 held and 1.40-1.46 just after the raise: the
  standing raised pose reads up to 0.2 m high, not tuned here. A Red Hand's 1.27 m and the e34 Heavies' 1.39 m have no read of the game's own, except that the one Shrike Heavy read in the game (e34, spawned, blinded, one run)
  stood at 0.85-1.09 m (mean 0.93), 0.30-0.54 m under the demo's (mean 0.46): an idle-pose difference to look at when someone reads the real Heavies' placed ones. First-pick delays after this ticket, the cases of its comment, main fff532b against this build
  (`BF_BRAIN_LOG`, 15 fps captures, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`): the plate with Tex shooting back (`BF_TEST_AIM_HOSTILE=14`) `TUTORIAL_terrorist_18` 19.80 -> 19.73 s, `_2` 17.27 -> 17.20; the plate with Tex at 5000 HP
  `_18` 18.47 -> 20.33 s (it first sees Tex 18.20 -> 19.67 s: a fight that runs differently from the first frames the lift changes, as the sweep above has it), `_2` 17.60 -> 17.53; e05's turret stage h_f314cb63 sees Squad(0) at 11.00 s and takes Squad(3) at 14.33 s on both; e23_vary h_e8008de4 no pick on both;
  take01's stage h_e8008de4 23.93 s -> no pick, h_eef1a370 24.73 -> 34.87, h_f5f8f2ca 29.33 -> 29.53, h_e187e355 34.60 on both. Left as it is: the ticket asks for the game's muzzle,
  and the head point has had the lift all along (the code map's FUN_00057360 row says so too). Found, not changed: the third person's grenade release still has no lift
  (`fp_lift`); the aim (`want_aim`, play.rs) still turns the barrel as if the model's root stood where it was before the lift, its lift lower than it is drawn (Tex 0.17 m
  low, an Ugly 0.12 m high; the shots don't use it, they go from the muzzle to the aim point); the crouch clips' lifts are up to 6 cm above the game's `root-height` (the
  demo's lowest vertex); Flint's lift isn't read. `cargo build --bins` clean, `cargo test` 151 in the lib (1 ignored), 916 in the bin (the merge of main fff532b).
* **#923, a squadmate in the line of fire** ([sight-and-contacts.md](sight-and-contacts.md) "The muzzle corridor"; e34, the recipes of
  [burst-gate.md](burst-gate.md), muted, in the background, 15 fps captures, the build before it, 6671b585, against this one). Tex stands
  9 to 16 m ahead of Hawk and Brutus, between them and the Shrike Heavy they fire at up the slope.
  **Both faults were Reloaded's own.** The corridor met a 1.9 m cylinder, over which Tex's head stands 0.33 m; and a refused gun went to the
  camera's ray, 5 degrees over the target, read a clear line from there in the next frame and fired from the aimed pose into him, each
  time it was ready.
  **Eighteen runs**, nine of Stand Ground and nine of Cover Me, the Shrike put in 0.1 s later in each (3.0 to 3.8 s), 600 frames; each round's
  two lines tested again as it left, with the game's rule:

  | | Stand Ground, before | now | Cover Me, before | now |
  |---|---|---|---|---|
  | the members' bolts | 572 | 509 | 380 | 361 |
  | on the Shrike | 377 | 304 | 228 | 254 |
  | **on Tex** | **50** | **38** | **35** | **13** |
  | ... both lines blocked as it left | 16 | 0 | 5 | 0 |
  | ... the line to the head clear, the round to the hips through him | 32 | 31 | 23 | 12 |
  | ... met by his cylinder alone, past his parts | 2 | 7 | 7 | 1 |

  With the first fault alone put right it was 58, 12 of them with both lines blocked. No member hit another. **What is left is the game's own
  rule**: it fires when either line is clear and sends the round at the hips (FUN_00057360), and its answer to a round that strikes a
  squadmate, the shooter's step aside in Cover Me and Fire At Will, isn't here yet ([not-done.md](not-done.md)). Whether its members hit Tex as
  often before they step isn't filmed: the shot would be e34 with Tex between Hawk and a Shrike Heavy up the slope, once in Stand Ground and
  once in Cover Me. One run says little: by the Shrike's time, Stand Ground had 4, 11, 21, 6 and 8 on Tex and then none, and has 17, 1, 13 and
  7 and then none; Cover Me 7, 7, 14, 6 and 1, and 1, 7, 2, 0 and 3.
  **Everything a line can meet**: the hit parts of all 195 character types lie in spheres of their own; Tex's surfaces never leave the
  sphere his parts are looked for in, Brutus's by 1.7 cm at most (2 poses of 1980), Hawk's by 5.7, Flint's by 8.5, the Shrike Heavy's by 16 (the
  game keeps the sphere of the pose of its first use, so a pose can leave that one too). The list costs 13 to 21 microseconds a step (m09_a, e01, mp1 with seven bots).
  **The deathmatch bots, who fire by the same check, are no worse**: fourteen free-for-all matches (seven maps, two draws of the bots, 180 s): hits on foes
  6235 before and 6221 now, on someone other than the target 113 and 84, kills 386 and 375, none on a friend, there being none; twenty-one of four against
  four (seven maps, three line-ups): on foes 8825 and 9250, kills 551 and 565, on their own side 124 and 129, for 790 and 595 points of
  damage, in 108 and 90 separate moments.
  **What else changes**: thirteen of the usual runs, every picture and every state line: e01, e05, m09_a, m05_c, sdm_e34 (three ways) and
  mp1 without bots, not one of 3450 pictures; e34, the tutorial, e23, and a bots' match and a staged fight on sdm_e34 part where a member's line first
  meets somebody's parts, and nowhere before it. `cargo test`: `the_muzzle_corridor_meets_a_head_over_the_cylinder`,
  `a_refused_gun_stays_on_its_target`, `a_bodys_hit_parts_are_held_as_they_are_posed`.
