*Part of [brain/](README.md).*

## GOAL_IDLE_VARY: a calm enemy's pauses, look-arounds, crouches and walks (#620)

What a level enemy does while nothing outranks its base goal and it has no target. Until #620 the demo's calm enemy hung its
gun and stood where it was for good (`goals::stand`). The game's cycles through nine behaviours, each held for the seconds its
personality gives, and the gun follows each clip's hands, so the look-around and the crouch **open the muzzle line** that the
hanging pistol keeps cut (#548: at e23's ledge the real Ugly picks its target only when a variant lifts the gun). Code:
`src/bin/play_idle_vary.rs` (the behaviours), `src/bin/play_idle_pick.rs` (the idle MOTION they turn into clips), hooked in
`play_brain.rs` `calm` and `play.rs` `step_player`. Squad members are not covered: their holds keep `play.rs`'s `draw_pause`
(#318), see "Not done" below. The reading of the game's code is the analyst's (`todo/620-idle-vary/leads.md`, git-ignored),
the asm of 0x27df0, 0x28660 and FUN_00027ed0 read in full; every function is in [code-map/ai.md](../code-map/ai.md) and
[code-map/characters-and-motion.md](../code-map/characters-and-motion.md).

### What the game does

* **Who.** A brain whose EVT_BASE (3) draws goal 2, GOAL_IDLE_VARY ([base-goal.md](base-goal.md)): the personality `default`
  and the ones that inherit its table (the Uglies, the Supermutant's type, the Red Hand, most of e01-m14), h_0bb586cf (e34's
  Shrikes), the Shrike Hounds' h_060e2458. The personalities whose base is GOAL_IDLE (goal 1: h_f082a809 on e01 / e23 / m03,
  h_1cce57de ...) face open space and stand with no variations (e23's Molotov Mutant h_e2d31cac), but their standing takes the
  same idle clips below.
* **The behaviours are not goals.** The goal id stays 2; the behaviour is a number at brain+0x608, the GOAL_ name table's
  IDLE_VARY_DATA_* (0x3bcbb4): **97 PAUSE, 98 PAUSE_CAUTIOUS, 99 PAUSE_CROUCH, 100 WALK_RANDOM, 101 RETURN_HOME**, 102
  PAUSE_READY and 103 PAUSE_CROUCH_READY (the ready pauses with an aim sweep: no personality lists them), 104 PAUSE_LOOK and
  105 WALK_LOOK (the hounds', with a sweeping head look). Goal 106 is the existing leash goal, GOAL_PATH_TOWARD_HOME
  (#336, `goals::toward_home`), not an idle behaviour: it takes an enemy whose walk left its home area, and when it ends the
  start below runs again.
* **The start** (0x27df0): the behaviour 97, the dwell timer (brain+0x620) stopped so the first update draws, the run time
  (brain+0x630) 0, the posture as it finds it. It runs at the base goal's push (the spawn) and again each time a goal above it
  pops (the goal machine's restart, FUN_000377b0 at 0x37d85): after a fight, an INVESTIGATE, a walk home, the run time is 0
  again and the behaviour is drawn at once.
* **The update** (0x28660). The run time counts the AI step; **at 60.0 s the behaviour becomes 99 (PAUSE_CROUCH) for good**
  (the route reset, the gun down, a type with MT_CROUCH crouched), no more draws until the start runs again (the live reads of
  the blind ledge Ugly: crouched 114 s from 50 s on). Before that the draw, then the behaviour's own step: 97 PAUSE zeroes the
  cautious timer char+0x578 every update and stands; 98 and 99 stand; 100 WALK_RANDOM walks MOVE_LATERAL's link walk at a
  **walk** (the top goal record's +0x94 = 2 around the walk update 0x29920), its arrival stopping the dwell timer and drawing
  at once; 101 RETURN_HOME walks RETURN_HOME's route home (FUN_00034690), and when that is done or fails the behaviour is 97
  with a dwell of exactly **5.0 s**, 97's set-up not run.
* **The draw** (FUN_00027ed0, only when the dwell timer has run out): the timer set to **5.0 s**, prev = the behaviour, the
  entry of the personality's EVT_IDLE_VARY_DATA (63) drawn (FUN_00054c40: the weights summed per id, the unit draw times the
  sum, the ids walked upward); **a result equal to prev is drawn once more and that second result is kept**; the seconds from
  the entry's first quick goal whose goal is 0 or the draw (FUN_0003a920; the data's h_ed46a645, `QG_IDLE_TIME`) when over
  1.19e-7 replace the 5.0. A personality with no entry runs the current behaviour's set-up again every 5 s (h_f671c2ea, no
  level's). Then the set-up of the drawn behaviour (the byte table 0x28578):
  * 97, 98, 99 zero the ready timer char+0x7dc (the gun comes down); 98 also sets **char+0x578 = 20**; 99 asks the crouch (a
    type with MT_CROUCH).
  * 100 and 105: MOVE_LATERAL's start (0x297e0): a coin for the body's right or left, the link walk at cos 0.6 for the brain's
    lateral length (brain+0x4f4: 7 m, 3 m once ATTACK_VARY has drawn a lateral move) with the arrival radius 1.5 m (0.6 m);
    **refused: the behaviour 97 and its set-up, keeping the walk's seconds**. There is no target test here (ATTACK_VARY's
    clear-line test is its own).
  * 101: the home point is the home's own position while the leash is on, else the static 0x46d028 (BSS, never written: the
    world's origin; a guess, high); **within 2 m of it (FUN_00039460's squared 3D distance under 4.0) the whole draw is made
    again with prev unchanged**; else RETURN_HOME's start (0x345d0), **refused: the draw again**.
  * Every pause resets the route (FUN_0004e8f0), and the last step of each behaviour sets the posture: crouched for 99 and 103,
    standing for the rest (a type with no MT_CROUCH, the hounds, never shows a crouch).
* **GOAL_IDLE under it** (holder +8 / +0xc / +0x10): at each start the character first turns to face open space (its state
  3 and 4, FUN_00027540's ray and points, FUN_000337f0 at cos 0.97), with no draw during the turn; a character within 1.5 m
  and 90 degrees of its heading makes it step 0.5 s away (state 2). In a pause it stands on its facing and never turns back
  after a walk.

### The data

`common/ai/personality.xml`, the EVT_IDLE_VARY_DATA (63) entries (priority 0.1, no decay; weights `h_0054cf83`, seconds the
`h_ed46a645` quick goals); the demo takes them from the data (`EventEntry::pauses` and `draw`, `Game::personality_entry`
follows the parents as the game's runtime table does):

| Personality (line) | Behaviour weight (seconds) | Who |
|---|---|---|
| `default` (408) | 97 PAUSE 1 (16 s), 98 CAUTIOUS 2 (13), 99 CROUCH 1 (21), 101 RETURN_HOME 4 (11), 100 WALK_RANDOM 2 (9) | the Uglies, the e23 ledge Ugly (h_032b0602), the Supermutant, the Red Hand, h_f0330ad7's types |
| h_0bb586cf (759) | 97 2 (10), 98 2 (7), 99 1 (8) | e34's Shrikes |
| h_060e2458 (916) | 97 8 (10), 98 4 (7), 104 2 (10), 101 4 (7), 105 4 (7), 100 2 (6) | the Shrike Hounds |
| h_155e52d6 (1784) | 99 1 (15) | the personality of the guard command mode (the squad's) |
| h_169b2725 (1969), h_e8f00043 (2089), h_ea20a17d (2267) | 99 1 (15), 98 1 (12) and for the first two 97 1 (6) | the squad's follow and wingman modes (out of scope here) |

The odds this gives (derived from the code and `default`'s table): a character at home after the start (prev 97, a RETURN_HOME
drawn again) draws 98 0.39, 100 0.39, 99 0.20, 97 0.02; away from home RETURN_HOME takes 0.44-0.48 of the draws. A unit test
(`play_idle_vary.rs`) draws 100 000 times and checks the shares.

### The idle clips: what the player sees

The type's motion set has `<sequence default-motion general-idle cautious-idle>`; for the e23 Ugly (`ms_mutant`, h_ed14db04)
the MOTIONs are `idle_stop` 0.2 s (default, h_f37c16be), `idle_general` 10.0 s (h_f845aa61), `idle_cautious` **13.9 s** (h_143cbacb,
the look-around), each with `transition` 0.3 s, next-motion `idle` and loop; the calm crouch is MT 6's `crouch_idle` 4.333 s
(the ready-script `rp_crouch_idle` 3.333 s plays only while the ready timer char+0x7dc runs, and every calm set-up zeroes it).
`BF_ENEMY_LOG=1` prints the three idle MOTIONs' lines at spawn ("idle sequence general-idle: MOTION h_f845aa61 transition 0.3 s,
next h_0626f9f1, loop true"). The idle clips have no root travel.

* **The pick** (0x116ea0, from the item update FUN_0011a440 at 0x11a6fd): when the current MOTION's next-motion is `idle` and
  its clip has ended, `tired-idle` when the tiredness char+0x574 is 0 or more, else **`cautious-idle` while char+0x578 > 0**,
  else `general-idle`; the same MOTION again queues nothing, its clip loops on. So a PAUSE_CAUTIOUS's look-around starts when the
  current idle clip ends, not when the timer is set: the first pick after a spawn, a stand-up or a walk is at the default
  motion's 0.2 s end (at once), after a general idle at its 10 s boundary (the takes: standing from 1.18 s, the rise at 21.7 s).
  Once begun the 13.9 s clip plays to its end while the timer runs; a PAUSE (97) or PAUSE_LOOK (104) zeroes the timer each
  update, so a pause after a cautious one stands in general idle. char+0x578 counts down by the frame's time, not under 0, in FUN_001195c0 (0x1197ec-0x119822,
  the character's movement step, which also runs the tiredness char+0x574), once a frame, after the AI update.
* **char+0x578 is also set to 20** by QG_RESET_CAUTIOUS_IDLE_TIMER (FUN_0003a4a0), the alert states 1 to 3 (FUN_00047730, which
  runs before the goals, so a PAUSE still zeroes it after) and, not modelled, damage to a player's character and FOLLOW's state
  13: an enemy that is aware but has no target looks around.
* **The muzzle** is the posed model's: no aim point is set in a calm set-up (FUN_0011e9d0 is called by 102 / 103 only), the gun
  follows the clip's hands. #548's live reads of the retail ledge Ugly (height over its feet, ahead of them) beside the demo's
  (`BF_IDLE_LOG=2` rows of 5 runs on e23, the half-second samples; the first 0.2 s of a clip is the crossfade):

  | Pose | The game | The demo |
  |---|---|---|
  | hanging (general idle) | 0.65 m (0.52-0.84), 0.14-0.29 ahead | 0.58-0.80, median 0.66, 0.05 ahead (-0.15 to 0.30), 138 rows |
  | look-around | 0.66 to 1.48 in about 1 s, 1.26-1.52 for about 6 s, then about 2 s up to 1.94; 0.3-1.1 ahead | 1.27-1.58 from 0.5 s to 6.5 s into the clip, 1.83-1.96 at 7-9 s, 0.22-1.06 ahead, median 1.53, 195 rows |
  | crouched (calm) | 0.50-0.95, median 0.75; 0.95-1.16 ahead | 0.50-1.08, median 0.74; 1.17 ahead (median), 386 rows |
  | stand-up | 0.56-0.72 | 0.50-0.70 |
  | walk | 0.35-0.82 | 0.30-1.15, median 0.61 |

### What the demo does

* **`play_idle_vary.rs`**: `IdleVary` in `Goals::idle` (play_goals.rs): the behaviour, the dwell timer, the run time, the posture,
  the draws' own random stream. `play_brain.rs` `calm` runs `idle_vary::update` for a base goal of GOAL_IDLE_VARY, where it called
  `goals::stand` (the goal's label in the logs is "GOAL_IDLE_VARY (pauses, crouches, walks: play_idle_vary.rs)"). The start is
  due whenever the update didn't run in the last frame (`IdleVary::next_frame`, called by `sense` each frame): the fight, a walk
  home, the alarm and hit goals, the turret goal and a script's hold all keep `calm` from reaching it, so the 60 s count and the
  draw restart after each, as the goal machine's restart does. The draw (`draw`, `pick`, `set_up`) is FUN_00027ed0's: the dwell
  timer is `vary::Timer` (the brain's timer list, ticked at the top of the update), the redraw-once and the RETURN_HOME and
  refusal rules as above, the walks through `vary::lateral_start` (MOVE_LATERAL's start without the target test) and
  `goals::go` at a walk, RETURN_HOME through `goals::home` (radius 2, then the 5 s PAUSE), the 60 s lock. `crouch_wanted` is set from
  the behaviour for a type with MT_CROUCH (`enemies::has_motion`).
* **`play_idle_pick.rs`**: `Pick`, the enemy's idle sequence (`enemies::State::idle`): the default motion's clip, then the pick at
  each clip's end (general or cautious by `Sensor::idle_cautious`, char+0x578), the timer counted down by `tick` at the top of
  `step_player` (after the AI update that wrote it, the game's order). `applies` is a level character with a brain of its own type
  that isn't a frozen dummy (the squad's idle stays its `idle_general` by name; test-map NPCs have no brain); anything else the
  enemy does (a walk, a crouch, a reaction, a dodge) resets the sequence to the default motion, and a changed clip starts at its time
  0 (`fresh`). A gun up (the ready timer) plays the ready clip as before, the pick going on over its 3.333 s ends.
* **`play.rs`**: `Clips::idle` (the two idle MOTIONs' clips, `enemies::table_clips`), `SlotClips::crouch_calm` (`crouch_idle`:
  `pick_clips` takes `rp_crouch_idle` first for the crouch, which a calm crouch must not use), and the integration in `step_player`
  (the idle clip for a standing enemy, the layer pushed at time 0 when `fresh`). **A change that is not only the idle**: a clip
  that follows a standing enemy's now starts in the phase of the *idle clip* it follows (the demo's loops keep their feet in step),
  so a walk after a stand has a different stride phase from main's.
* **No new system and no new ordering edge** (the schedule lesson of [testtools/captures.md](../testtools/captures.md)): the
  update runs inside `think`'s `calm`, the pick inside `step_player`, `next_frame` inside `sense`; `BF_SCHEDULE_DUMP=1` is
  byte-identical to main's.
* **The draws' own stream** (`IdleVary::unit`: a xorshift seeded from the character's own random state, which it doesn't
  advance), so the other draws of a run (the attack goals', the hit reactions') keep their numbers.

### Test hooks

* `BF_IDLE_LOG=1`: GOAL_IDLE_VARY's starts, each draw (the behaviour, prev, the seconds, "equal to the last: drawn once more"), a
  RETURN_HOME drawn within 2 m of home or refused ("drawn again"), a walk's start and arrival, a refused walk, RETURN_HOME's
  arrival ("PAUSE for 5 s"), the 60 s lock, and each idle MOTION pick ("the idle pick takes cautious-idle (the look-around) (clip 25
  (13.9 s); the cautious timer 19.8 s)"). `=2` also a row every half second of each brain with the behaviour: `IDLE_VARY row: 98
  PAUSE_CAUTIOUS, dwell 12.5 s, run 0.5 s, cautious timer 19.5 s, cautious-idle (the look-around) 0.3 s in, standing, muzzle 1.53 m over its
  feet, 0.90 m ahead`; `=3` every frame's.
* `BF_TEST_IDLE=<behaviour>[,<behaviour>...]`: each character's draws take these behaviours in turn (the k-th draw the k-th entry,
  round and round), through their set-ups, whatever the weights and the redraw rules: to see one the data draws rarely (101, 99) or
  to cycle through them (`97,97,97,98`: a hanging gun for three draws, then the look-around). The dwell is the entry's seconds for
  that behaviour.
* `BF_ENEMY_LOG=1` adds the "idle sequence" lines of the three idle MOTIONs at spawn.

```sh
# e23 with nobody disturbed, 240 s: every mutant's draws, walks, home walks and the 60 s lock in BF_IDLE_LOG=1's lines
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_IDLE_LOG=1 BF_BRAIN_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=3600 BF_CAPTURE_EVERY=15 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
# the half-second rows (the muzzle per pose), a camera on the ledge Ugly's side (BF_VIEW_AT) for the frames
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_IDLE_LOG=2 BF_VIEW_AT=-49.6,21.4,60.5,0,-8 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=700 BF_CAPTURE_EVERY=3 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
# e23_vary (#548): Tex warped 15 m north of the ledge Ugly: it sees him at 23.93 s from its crouch and picks 0.4 s on
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-61.0,47.5,0" BF_IDLE_LOG=2 BF_BRAIN_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=700 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
# take01's staging (the command of test-hooks.md's #548 recipe): the crouch the ledge Ugly is in at 23 s opens the line (picks at its first sight, 23.93 s);
# add BF_TEST_IDLE=98 for the look-around (muzzle 1.60 m at the sight, picks the same frame) or BF_TEST_IDLE=97,97,97,98 for a hanging gun (the pick comes 3.5 s on)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-60.31,52.36,0" BF_TEST_PUT="23.0,h_e8008de4,-62.10,32.28,185,5000;24.5,h_e2d31cac,-28,92;24.5,h_f5f8f2ca,-26,94;24.5,h_e880d3c3,-34,94;24.5,h_eef1a370,-36,96;28.5,h_14b9e823,-30,90;28.5,h_e187e355,-32,92" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_NO_FADE=1 BF_IDLE_LOG=2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1000 BF_CAPTURE_EVERY=1000 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
```

### Verified

15 fps captures and the logs of `BF_IDLE_LOG` / `BF_BRAIN_LOG`, this branch against main's exe e19fecd with `tools/capture_diff.py frames`,
`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`.

* **The cycle and its dwells** (the e23 run above, 240 s, three IDLE_VARY mutants; 39 draws kept: 12 PAUSE_CAUTIOUS, 12 WALK_RANDOM, 7
  RETURN_HOME, 5 PAUSE_CROUCH, 3 PAUSE, a sample, not a test of the odds, which the unit test makes): the ledge Ugly h_e8008de4
  starts at 13.47 s (its walk home ends), draws a RETURN_HOME 0.6 m from home ("drawn again", twice) and then PAUSE_CROUCH, and its
  next draw is at **34.47 s: 21.0 s**; h_f5f8f2ca's PAUSE_CAUTIOUS 16.53 to 29.60 s (**13.07 s**, 15 fps), its WALK_RANDOM 29.60 s (9 s
  dwell, the walk 12.7 m); h_eef1a370's WALK_RANDOM 18.53 s, arrival 23.20 s (10.9 m in 4.7 s: "arrives within 1.5 m ... drawn at once"),
  then a RETURN_HOME that GOAL_PATH_TOWARD_HOME (106, the leash: the walk had left the 7 m area) took over at 23.27 s, and the start
  running again when it ended ("starts (0x27df0)", the run time 0, 26.80 s); h_f5f8f2ca's WALK_RANDOM 37.07 s, arrival 38.13 s,
  RETURN_HOME 38.13 s arriving 39.87 s ("its leash holds: PAUSE for 5 s") and its next draw at 44.93 s (**5.06 s**); 17 RETURN_HOMEs
  drawn 0.2 to 2.0 m from home drawn again (three in a row at 37.07 s); WALK_RANDOM refused on the ledge twice ("MOVE_LATERAL: no
  link walk of 7 m within 0.6 of (0.20, -0.98): PAUSE instead, with the walk's seconds": the next draw 9.07 s on);
  **"GOAL_IDLE_VARY's 60 s are up: PAUSE_CROUCH for good" at 121.33 s, 60.0 s after the start at 61.33**, no draw after it.
* **The poses and the muzzle** (the table above; the frames looked at): the Molotov Mutant h_f5f8f2ca at 16.5-18.0 s
  (`BF_VIEW_AT=-47.0,21.0,56.5,90,-6`, every frame): the pistol hangs at the hip in general idle, comes up across the chest as the
  look-around begins (frames 251-252, 16.73 and 16.80 s: the arm up in 0.2 s, the demo's crossfade) and stays there; the ledge Ugly at
  13.4-26.8 s (`BF_VIEW_AT=-62.0,26.6,37.5,0,-8`, `BF_CAPTURE_EVERY=3`): it stands, drops into the crouch from 13.8 s (PAUSE_CROUCH drawn at
  13.47 s) and holds the pistol out in front, low, to the end of the dwell, as take04's frames of the game's Ugly do.
* **Take01's spot** (`BF_TEST_PUT` the ledge Ugly at the live read's place facing Tex, 20.9 m off): sees Tex at 23.93 s with its
  muzzle at **0.77 m from the crouch it was drawn into at 13.47 s** and takes him the same frame (main: never); with
  `BF_TEST_IDLE=98` the look-around has the muzzle at **1.60 m** and it takes him the same frame; with `BF_TEST_IDLE=97,97,97,98` the
  hanging gun, 0.67 m at the sight, doesn't take him until the general idle's sway peaks over the corridor's 0.77 m, **27.47 s** (see
  "Not done").
* **e23_vary** (Tex 15.3 m north of the ledge Ugly): sees him at 23.93 s from its crouch (muzzle 0.77 m) and takes him at
  **24.33 s** (the game's Ugly took Tex 7 of 7 there; main's never does with its hanging gun). The other mutants, which main's never saw
  Tex in 46 s, walk about (WALK_RANDOM, RETURN_HOME) and meet him: h_eef1a370 sees him from its walk at 24.07 s, and the alarms bring the
  rest (27.8-29.6 s).
* **First picks, main against this build** (target lines of `BF_BRAIN_LOG`): take01's staging h_e8008de4 never -> 23.93 s, h_eef1a370
  34.87 -> 35.20, h_f5f8f2ca 29.53 -> 29.27, h_e187e355 34.60 -> 34.73, h_e880d3c3 41.2 -> 41.8, h_14b9e823 48.4 -> 38.4; the plate with
  Tex shooting back (`BF_TEST_AIM_HOSTILE=14`, `BF_TEST_HEALTH=5000`) `_2` 17.20 and `_18` 19.73 s on both, the 200 pictures
  identical; the plate without the helper `_2` 17.53 and `_18` 20.33 s on both, pictures identical to 29.7 s, then 111 of 200 differ
  by at most mean 0.022 (hit and reaction timing late in the fight, not traced further); e05's turret stage (the e05 spawn triggers
  fired, `BF_TEST_TURRET_SIDE=1.5,h_e6c32f56,0`, 450 frames, every 3rd picture): the two guards take the turret as a contact at the
  same moments (4.07 and 4.53 s, its distance from their root nodes 0.02-0.2 m different with the pose) and forget it, taken out, at
  **10.27 s where main's do at 9.47 s**, so 138 of 150 pictures are identical and the 12 that differ (9.6 to 11.8 s) show the kill's
  "+ 600" popup 0.8 s later; the guards' shots start from another standing pose (not traced further).
* **Regressions on the maps**: `BF_SCHEDULE_DUMP=1` identical to main's; sdm_e34 and e05 (20 s from the start) 0 of 300 pictures differ
  (no brain enemy has spawned yet: `BF_IDLE_LOG=1` has no pick); the tutorial from its start (420 frames, `BF_TEST_PANEL=a,1`) 89 differ,
  max mean 0.18, and e34 (300 frames) 81 differ, max mean 0.91: the tutorial's walking Red Hand and e34's Shrike Hounds, which now
  walk on from an `idle_general` and not the default motion's loop (a loop starts in the phase of the clip it follows), so the same
  walk is at another stride phase in the pictures of the same instants, and the standing ones play an idle clip of their own (the
  frames A and B at 1.3, 4.0 and 5.9 s of the tutorial and at 4.0-5.3 s of e34 were put side by side: the same figures at the same
  places, nothing else moved); the first patrol walked to and fro (`tutpat`, 120 pictures) 0 differ (they never stand); the test map's
  NPC fight (`-- --test`, [test-hooks.md](test-hooks.md)'s #385 / #405 recipe with `BF_TEST_AIM_HOSTILE=2`, 450 frames, every 5th picture) 0 of 90
  differ (a test-map NPC has no brain, so `idle_pick::applies` is false for it). `cargo build --bins` clean, `cargo test` 152 in the lib
  (1 ignored), 954 in the bin (1 ignored).

### Not done, or a guess

* **The look-around's rise.** The game's muzzle rises from 0.66 to 1.48 m over about 1 s, starting about 0.5 s after the pick (an S-curve
  of the MOTION's 0.3 s `transition`, which the demo doesn't blend: its crossfade is `FADE`, 0.2 s linear, so the gun is up 0.2 s after
  the clip starts). The heights, the dwells and the clip's length match; the rise's timing is 0.5-0.8 s early. A first-sight-from-the-look-around
  pick can come that much earlier than the game's.
* **The corridor at take01's spot.** The game's hanging ledge Ugly never picked Tex in about 83 s of such frames; the demo's, forced to
  hang, picks 3.5 s after first sight when the idle_general's sway lifts the muzzle to 0.76-0.79 m, over the demo's corridor clearance
  (about 0.77 m: #548, a placed object's collision grazed by the line). The game's corridor to the same spot isn't the demo's: a
  collision or geometry difference, #244's, not the idle's.
* **GOAL_IDLE's facing turn and make-room step** (states 3 / 4 and 2) aren't modelled: the first draw comes in the start's frame, not a turn
  later, and an enemy doesn't face open space at its start nor step away from a friend within 1.5 m.
* **The hounds' head-look sweep** (104 and 105: FUN_000285f0, FUN_000238a0, min -20, max 30, the point 12 m along it): 104 stands as 97 does and
  105 walks as 100 does. 102 and 103 are listed by no personality.
* **`tired-idle`** (the tiredness char+0x574 from -60, up 1.5 a second while the stick is 0.65 or over) isn't modelled: the pick takes the
  cautious or the general idle only. char+0x578 isn't set by damage to a player's character (FUN_00125ad0) or FOLLOW's state 13.
* **The MOTION's other pick conditions** (the next-motion `idle` bit, char+0x261 bit 1 whose setter wasn't found, char+0x70 bit 0, char+0x748
  bit 3): the demo picks at each idle clip's end.
* **The sample cadence.** Enemy poses use the demo's 15 fps captures; the first row of a clip is a frame later than the game's 10 Hz reads.
* **A crouch only for brain enemies with the gun down** (`calm_crouch`: `applies` and not `upper_aim`): an enemy raised to fire still plays the
  ready crouch.
* **The squad's holds** (FOLLOW's states run IDLE_VARY inline, drawing from the follow and wingman personalities): `play.rs` `draw_pause` keeps its
  own rules, which differ from the code's: no redraw-once, the first pause forced to the crouch (the code draws with prev 97; FOLLOW's state 13
  crouches and sets char+0x578 = 20 first), no 60 s lock (a member holding position for a minute would kneel for good), the cautious pause
  modelled as a ready-weapon look (the code gives the cautious clip with the ready timer zeroed).
* **The 60 s count after a restart.** The demo starts it when the update didn't run in the last frame; the game's start runs at the goal
  machine's restart only (FUN_000377b0), so a frame in which `calm` was skipped for another reason (a script's hold) restarts it here too.
* **The spawn's `locomotion` in the first draws.** FUN_00018510 stores the placement's `locomotion` (1 stays, 2 walks, 3 runs) in the top
  goal record's +0x94, which FUN_0004d970 takes over the mode asked while it isn't 0, and only a pause's set-up (97, 98, 99, 104) zeroes it
  (RETURN_HOME's and the walks' don't: the walks even put it back after their update). If that record is IDLE_VARY's, a RETURN_HOME drawn
  before the first pause would stand (1) or run (3) instead of walking (leads §1.9, a guess: the code doesn't say which record the spawn
  writes). The demo walks every idle RETURN_HOME and WALK_RANDOM at a walk, so an enemy placed with `locomotion 1` leaves its post when it
  draws one, which the game's guard may not. On e05 the guard h_1a3ca3dd stands on a platform 6.2 m over its home object
  (`BF_TEST_TURRET_SIDE` stage above, `locomotion 1`): its idle RETURN_HOME is blocked by the platform's collision at (34.7, -13.6), ends
  as done about 2 s on (the route code's give-up), the leash goes on (0x3472a) and the leash's height test (FUN_00023630: the home's height
  plus or minus half of its 7 m span) puts it outside its area, so GOAL_PATH_TOWARD_HOME runs at the same wall and the idle starts
  again: a loop of 4-5 s. The leash and the route code are #336's; not changed here.
