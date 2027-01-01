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
  It is the character update's, every character's: neither FUN_0011a440 nor the pick asks for a brain or a human player, so
  Reloaded runs it for every character of a type of its own (#932, "Every character of a type of its own" below).
  Once begun the 13.9 s clip plays to its end while the timer runs; a PAUSE (97) or PAUSE_LOOK (104) zeroes the timer each
  update, so a pause after a cautious one stands in general idle. char+0x578 counts down by the frame's time, not under 0, in FUN_001195c0 (0x1197ec-0x119822,
  the character's movement step, which also runs the tiredness char+0x574), once a frame, after the AI update.
* **char+0x578 is also set to 20** by QG_RESET_CAUTIOUS_IDLE_TIMER (FUN_0003a4a0), the alert states 1 to 3 (FUN_00047730, which
  runs before the goals, so a PAUSE still zeroes it after) and, not modelled, damage to a player's character and FOLLOW's state
  13: an enemy that is aware but has no target looks around.
* **The muzzle** is the posed model's: no aim point is set in a calm set-up (FUN_0011e9d0 is called by 102 / 103 only), the gun
  follows the clip's hands. #548's live reads of the retail ledge Ugly (height over its feet, ahead of them) beside the demo's
  (`BF_IDLE_LOG=2` rows of one 240 s e23 run on the final build, 1265 half-second samples; the first 0.2 s of a clip is the crossfade):

  | Pose | The game | The demo |
  |---|---|---|
  | hanging (general idle) | 0.65 m (0.52-0.84), 0.14-0.29 ahead | 0.58-0.79, median 0.65, 0.08 ahead (-0.16 to 0.30), 150 rows |
  | look-around | 0.66 to 1.48 in about 1 s, 1.26-1.52 for about 6 s, then about 2 s up to 1.94; 0.3-1.1 ahead | 1.26-1.60 from 0.5 s to 6.5 s into the clip (1.5 at 1-2 s, 1.26-1.3 at 3-5 s), 1.85-1.96 at 7-9 s, 1.5-1.8 to the clip's end at 13.9 s; 0.22-1.06 ahead, median 1.52, 215 rows |
  | crouched (calm) | 0.50-0.95, median 0.75; 0.95-1.16 ahead | 0.50-1.08, median 0.74; 1.17 ahead (median), 802 rows (two first samples of a descent from a look-around, 1.18 and 1.51 m, left out) |
  | stand-up | 0.56-0.72 | 0.56-0.59 (3 rows) |
  | walk | 0.35-0.82 | 0.30-1.15, median 0.60, 76 rows |

### Every character of a type of its own (#932)

Until #932 `applies` asked for a brain (#620 was about the calm level enemies), so a character with none never left its sequence's
default motion, `idle_stop` (0.2 s): the deathmatch player, both squad deathmatch teams, the test map's and the editor's
characters stood in one still pose. The game's pick is every character's: the gate on FUN_0011a440's call at 0x11a6fd is
the clip's end (or a looping clip's wrap, which FUN_00118ef0 marks in char+0x261 bit 1 at 0x118ff6) and two state bits, with no
brain and no human-player test (FUN_00112800 there picks only the ready pose's blend times), and FUN_00116ea0 queues the MOTION
unless it is the current one with its clip still on, or a motion request is pending. So `applies` is now any character of a type
of its own that isn't a frozen dummy, and `tick` counts the cautious timer down for every character. The calm crouch clip keeps
its own test (`calm_crouch`: a brain that doesn't follow), so no kneel changes. The pick draws no random number, so the draws of
a run are the same.

A character with no brain has char+0x578 set from two places. A test map NPC set to fight (a multiplayer map's brainless squads
among them) gets it by the alert state `brain::glance` runs for it (states 1 to 3 give 20 s): it looks around once its target
is lost and its gun is down. Any character of a type of its own that nobody controls, a squad deathmatch mate among them, gets
it after a heavy hit from an enemy it knows: `enemies::damaged` posts EVT_DAMAGE_HEAVY, whose `default` entry carries
QG_RESET_CAUTIOUS_IDLE_TIMER; a hit from an enemy it doesn't know starts none. A character taken over while the timer runs
keeps it and looks around under the player's hand (a tutorial marine too). A hit on a character already controlled sets none
(`damaged` returns early, its brain off): in the game damage to a player's character does set it, which isn't modelled (#473).
The squad's four don't take the pick at all.

Test hooks: none new; `BF_IDLE_LOG=1` logs each pick. No take shows these characters standing (the ticket says none was read), so
the rule is the code's alone.

**Verified** (15 fps captures with `BF_MUTE=1 BF_BACKGROUND=1 BF_IDLE_LOG=1`, against main a6dc0005's build):
* Test map with a Feral Outcast leading (`BF_TEST_SQUAD='3:feral outcast@mp_common/sdm_feral'`, `-- --test`, 15 s): main logs no
  pick and holds one pose at every time; here "the idle pick takes general-idle (clip 34 (10.0 s))" at 0.20 s and the feral moves
  (front view `BF_VIEW_AT=0,1.25,-3.6,180,-6`).
* The deathmatch player as the Feral Meancast with his cannon (front end walk
  `BF_MENU_PRESS="a@0.5;down@1.0;a@1.5;a@2.0;a@2.5;a@3.0;a@3.5;a@4.0;a@4.5;left@5.0;left@5.2;left@5.4;a@6.0;start@6.5"`,
  `BF_TEST_GOTO=-15,-24,-15,-24`): the second stance's general idle (clip 107); main none.
* Squad deathmatch on sdm_e34 (`BF_MATCH=5,-,0,13,2`, the Feral Outcast Pack against the Shrike Raiders): all eight pick (main
  none). Against the frame at 4 s the mates' and the player's figures change by 1.4 to 18 of 255 (mean absolute difference; main
  0.0 to 0.3, the grass), and the other team (`BF_VIEW_AT=-73.5,31.6,2.8,90,-10`) shifts its stance.
* Test map NPCs (`BF_TEST_NPC`: a dummy, a frozen one, one set to fight and an enemy dummy): three pick lines, none for the frozen
  one, whose figure holds (0.06 to 0.19 of 255 against the other two's 13 to 22, but for the sample one 10 s loop on). A fight NPC
  that identified the player, made friendly after (`BF_TEST_NPC_TEAM=9,1,friend`), logs cautious-idle with the timer at 19.9 s
  (gun up) and looks around once the gun is down.
* The player as the Outcast Shaman (aim and lower, crouch, weapon switch, a gun taken, his skill): each plays as on main by eye;
  the crouch resets the sequence, and general idle is taken again at 14.0 s.
* e34, the tutorial and e06 (the campaign four, level enemies) and a deathmatch of bots on mp1 (`BF_BOTS`): the frames are
  identical (every third frame: 101, 151, 101 and 101 pictures) and the state logs differ by entity ids alone.
* The player's feet sway with the idle's root within about 3 cm and don't drift (a minute, `BF_CAMERA_LOG=1`).
* In first person the eye moves with the idle while the player stands (the tester's measurements): the Feral Outcast 37 cm side
  to side, 8 cm up and down and 12 cm forward and back; the Confed Marine 15, 4 and 3 cm; campaign Tex (on his `idle_general`)
  21, 1 and 6 cm. It moves smoothly, the view's direction stays still and there is no jump at the loop.

### What the demo does

* **`play_idle_vary.rs`**: `IdleVary` in `Goals::idle` (play_goals.rs): the behaviour, the dwell timer, the run time, the posture,
  the draws' own random stream. `play_brain.rs` `calm` runs `idle_vary::update` for a base goal of GOAL_IDLE_VARY, where it called
  `goals::stand` (the goal's label in the logs is "GOAL_IDLE_VARY (pauses, crouches, walks: play_idle_vary.rs)"), **except under a spawn's
  walk home at `locomotion 1` that was given up** (`Brain::home_stands`, below), which stands. The start is
  due whenever the update didn't run in the last frame (`IdleVary::next_frame`, called by `sense` each frame): the fight, a walk
  home, the alarm and hit goals, the turret goal and a script's hold all keep `calm` from reaching it, so the 60 s count and the
  draw restart after each, as the goal machine's restart does. The draw (`draw`, `pick`, `set_up`) is FUN_00027ed0's: the dwell
  timer is `vary::Timer` (the brain's timer list, ticked at the top of the update), the redraw-once and the RETURN_HOME and
  refusal rules as above, the walks through `vary::lateral_start` (MOVE_LATERAL's start without the target test) and
  `goals::go` at a walk, RETURN_HOME through `goals::home` (radius 2, then the 5 s PAUSE), the 60 s lock. `crouch_wanted` is set from
  the behaviour for a type with MT_CROUCH (`enemies::has_motion`).
* **`play_idle_pick.rs`**: `Pick`, the enemy's idle sequence (`enemies::State::idle`): the default motion's clip, then the pick at
  each clip's end (general or cautious by `Sensor::idle_cautious`, char+0x578), the timer counted down by `tick` at the top of
  `step_player` (after the AI update that wrote it, the game's order). `applies` is a character of a type of its own, with a brain or
  without (#932), that isn't a frozen dummy (the squad's idle stays its `idle_general` by name), `calm_crouch` the same with a brain
  that doesn't follow (the calm crouch clip, below); anything else the
  enemy does (a walk, a crouch, a reaction, a dodge) resets the sequence to the default motion, and the clip of a MOTION the pick took
  starts at its time 0 (`fresh`: the look-around begins at its start). A gun up (the ready timer) plays the ready clip as before, the
  pick going on over its 3.333 s ends, and a gun raised or lowered swaps its clip in or out in the phase of the clip it follows, as
  every other change of clip does (the layer stack's rule), not from frame 0 (a fight's standing enemies keep main's).
* **`play.rs`**: `Clips::idle` (the two idle MOTIONs' clips, `enemies::table_clips`; since #888 one pair per stance set, the pick
  taking the gun in hand's, `stance_of`, as the game plays the MOTION's clip of the stance char+0x5b0 names: FUN_00150420),
  `SlotClips::crouch_calm` (`crouch_idle`:
  `pick_clips` takes `rp_crouch_idle` first for the crouch, which a calm crouch must not use, except a follower's kneel: `idle_pick::calm_crouch`
  leaves it main's), and the integration in `step_player`
  (the idle clip for a standing enemy, the layer pushed at time 0 when `fresh`). **A change that is not only the idle**: a clip
  that follows a standing enemy's now starts in the phase of the *idle clip* it follows (the demo's loops keep their feet in step),
  so a walk after a stand has a different stride phase from main's. And a standing enemy's **logical position sways with the idle
  clip's root**, +-0.04 m (the e05 guard on its pedestal: x 34.28 to 34.36 over 50 s, where main's stays at 34.31); the picture shows no
  slide (the figure stands on its spot in the frames at 10 to 49 s, differing from main's by the pose only, mean 0.08 at most); a
  position read from a log is that much off main's, and probably the cause of the e05 turret stage's late kill below (a guess).
* **No new system and no new ordering edge** (the schedule lesson of [testtools/captures.md](../testtools/captures.md)): the
  update runs inside `think`'s `calm`, the pick inside `step_player`, `next_frame` inside `sense`; `BF_SCHEDULE_DUMP=1` is
  byte-identical to main's.
* **The draws' own stream** (`IdleVary::unit`: a xorshift seeded from the character's own random state, which it doesn't
  advance), so the other draws of a run (the attack goals', the hit reactions') keep their numbers.

### Test hooks

* `BF_IDLE_LOG=1`: GOAL_IDLE_VARY's starts, each draw (the behaviour, prev, the seconds, "the first draw equal to the last: drawn once more", whatever the second came to), a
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
# e05's guard h_1a3ca3dd, a `locomotion 1` spawn 6.2 m over its home (review round 1): "stays there, its goal never ends: GOAL_IDLE_VARY doesn't run" at 1.00 s, and it
# stands on its pedestal for the 50 s (BF_GOAL_WATCH rows at x 34.3, y 42.54), as on main; the same hooks with the idle running had it walk off the edge at 20-30 s
BF_MAP=e05 BF_CHARACTER=tex BF_NO_SQUAD=1 BF_TEST_HEALTH=99999 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78 BF_TRIGGER_FIRE="h_eca0e5d7,0,1;h_f7a9b46d,0,1;h_1cb0fb4a,0,1;h_07b9aaf0,0,1;h_1c9db7ab,0,1;h_159a873d,0,1;h_0b193cfd,0,1;h_17f1879f,0,1;h_e43cd58b,0,1;h_f632b4a7,0,1" BF_IDLE_LOG=1 BF_BRAIN_LOG=1 BF_GOAL_WATCH=2 BF_VIEW_AT=40,47,-6,30,-20 BF_NO_FADE=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=750 BF_CAPTURE_EVERY=15 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
# the tutorial's terrorists 31 and 32 (`locomotion 1`, on their homes: they idle until the marines come into sight at 17.9 s; take11's staging)
BF_MAP=tutorial BF_TEST_GOTO=-15.6,-87.4,-60,-75 BF_TEST_GO_AT=14 BF_TEST_HEALTH=99999 BF_BRAIN_LOG=1 BF_IDLE_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=15 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
```

### Verified

15 fps captures and the logs of `BF_IDLE_LOG` / `BF_BRAIN_LOG`, this branch against main's exe with `tools/capture_diff.py frames`,
`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`. The cycle, the poses, the picks and the turret stage below were run again on the review-round-1
build (merged with main 1c3c3ca, against main's exe 1c3c3ca; the first version of this page quoted an earlier build's: the plate's `_18` and
h_e187e355's first pick moved, as the review found). Round 3 (merged with main 4e68e67, #555) changed the followers' kneel and some comments
only, and ran the e05 guard, the marines' kneel, terrorist 31 and the regressions again against main's exe 4e68e67: the last bullets.

* **The cycle and its dwells** (the e23 run above, 240 s, three IDLE_VARY mutants; 38 draws kept: 12 PAUSE_CAUTIOUS, 12 WALK_RANDOM, 6
  RETURN_HOME, 5 PAUSE_CROUCH, 3 PAUSE, a sample, not a test of the odds, which the unit test makes): the ledge Ugly h_e8008de4
  starts at 13.47 s (its walk home ends), draws a RETURN_HOME 0.6 m from home ("drawn again", twice) and then PAUSE_CROUCH, and its
  next draw is at **34.47 s: 21.0 s**; h_f5f8f2ca's PAUSE_CAUTIOUS 16.53 to 29.60 s (**13.07 s**, 15 fps), its WALK_RANDOM 29.60 s (9 s
  dwell, the walk 12.7 m); h_eef1a370's WALK_RANDOM 18.53 s, arrival 23.20 s (10.9 m in 4.7 s: "arrives within 1.5 m ... drawn at once"),
  then a RETURN_HOME that GOAL_PATH_TOWARD_HOME (106, the leash: the walk had left the 7 m area) took over at 23.27 s, and the start
  running again when it ended ("starts (0x27df0)", the run time 0, 26.80 s); h_f5f8f2ca's WALK_RANDOM 37.07 s, arrival 38.13 s,
  RETURN_HOME 38.13 s arriving 39.87 s ("its leash holds: PAUSE for 5 s") and its next draw at 44.93 s (**5.06 s**); 18 RETURN_HOMEs
  drawn 0.2 to 2.0 m from home drawn again (three in a row at 37.07 s); WALK_RANDOM refused on the ledge twice (61.33 and 120.53 s,
  "MOVE_LATERAL: no link walk of 7 m within 0.6 of (0.20, -0.98): PAUSE instead, with the walk's seconds": the next draw 9.07 s
  on); **"GOAL_IDLE_VARY's 60 s are up: PAUSE_CROUCH for good" at 121.33 s, 60.0 s after the start at 61.33**, no draw after it
  (h_eef1a370's at 165.13 s). A draw whose first result equals the last behaviour is tagged "the first draw equal to the last: drawn
  once more" whatever the second came to.
* **The poses and the muzzle** (the table above; the frames looked at again on the final build): the Molotov Mutant h_f5f8f2ca at 16.5-18.0 s
  (`BF_VIEW_AT=-47.0,21.0,56.5,90,-6`, every frame): the pistol hangs at the hip in general idle (frame 250), comes up across the chest as
  the look-around begins (frames 251-252, 16.73 and 16.80 s: the arm up in 0.2 s, the demo's crossfade) and stays there to the last frame
  (270); the ledge Ugly at 13.4-26.8 s (`BF_VIEW_AT=-62.0,26.6,37.5,0,-8`, `BF_CAPTURE_EVERY=3`): it stands (frame 198), leans into the
  crouch from 13.6 s (PAUSE_CROUCH drawn at 13.47 s; frames 204-216 the descent) and holds the pistol out in front, low, to the end of
  the dwell (frames 222, 240, 300, 390), as take04's frames of the game's Ugly do.
* **Take01's spot** (`BF_TEST_PUT` the ledge Ugly at the live read's place facing Tex, 20.9 m off): sees Tex at 23.93 s with its
  muzzle at **0.77 m from the crouch it was drawn into at 13.47 s** and takes him the same frame (main: never); with
  `BF_TEST_IDLE=98` the look-around has the muzzle at **1.60 m** and it takes him the same frame; with `BF_TEST_IDLE=97,97,97,98` the
  hanging gun, 0.67 m at the sight, doesn't take him until the general idle's sway peaks over the corridor's 0.77 m, **27.40 s** (see
  "Not done").
* **e23_vary** (Tex 15.3 m north of the ledge Ugly): sees him at 23.93 s from its crouch (16.2 m, muzzle 0.77 m) and takes him at
  **24.33 s** (the game's Ugly took Tex 7 of 7 there; main's never does with its hanging gun). The other mutants, which main's never saw
  Tex in 46 s, walk about (WALK_RANDOM, RETURN_HOME) and meet him: h_eef1a370 sees him from its walk at 24.07 s, and the alarms bring the
  rest (h_e2d31cac 27.8 s, h_14b9e823 29.2, h_e187e355 29.6).
* **First picks, main against this build** (target lines of `BF_BRAIN_LOG`): take01's staging h_e8008de4 never -> 23.93 s, h_eef1a370
  34.87 -> 35.20, h_f5f8f2ca 29.53 -> 29.27, h_e187e355 34.60 -> **35.87**, h_e880d3c3 41.2 -> 41.8, h_14b9e823 48.4 -> 38.4. The plate
  (`BF_MAP=tutorial BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_TEST_HEALTH=5000`, 1000 frames, every 5th picture):
  with Tex shooting back (`BF_TEST_AIM_HOSTILE=14`) `_2` 17.20 s on both and `_18` **19.73 s on main, 19.67 s here**; **157 of 200
  pictures differ** (max mean 44.7, mean of means 9.9): from frame 95 to 150 (6.3 to 10 s) the first patrol's Red Hand terrorists, who
  stand in the new idle sequence ("Red Hand: the idle pick takes general-idle" at 0.20 and 2.47 s) until their patrol walk begins,
  start it in another stride phase (the same effect as the tutorial's walkers below); the pictures are identical from 155 to 270;
  from 275 (18.3 s) the whole picture differs by a faint noise (mean 0.2), most likely because the aim helper's camera follows a hostile
  that stands in a slightly different pose (the run without the helper has only specks in the same period, below), and the fight
  then diverges (the 19.67 s pick, the shots and hits): a chaotic divergence from the poses, not a regression of the mechanics. Without the helper (`BF_VARY_LOG=2 BF_COVER_LOG=1`) `_2` 17.53 and `_18` 20.33 s on both (and
  `_18`'s second pick, 49.20 s, on both); 154 of 200 pictures differ, the 12 of frames 95-150 by at most mean 0.68 (the walkers'
  stride phase) and the 142 from frame 290 (19.3 s) on by at most mean 0.008 (median 0.001: faint specks, nothing visible).
* **The e05 spawn at `locomotion 1`** (the review's repro: `BF_MAP=e05 BF_CHARACTER=tex BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78`, the e05 spawn triggers fired by `BF_TRIGGER_FIRE` as in
  [event-filters.md](event-filters.md)'s e05 recipe, `BF_VIEW_AT=40,47,-6,30,-20`, 750 frames, every 15th): the guard h_1a3ca3dd (home 6.2 m below its
  pedestal) logs "creeps (locomotion 1) 6.6 m short of home ...: stays there, its goal never ends: GOAL_IDLE_VARY doesn't run" at 1.00
  s, draws nothing for the 50 s, and stands at (34.3, 42.54, -17.4): x 34.28 to 34.36 and z -17.42 to -17.39 over the 100 half-second samples
  of 1.5 to 51 s, the idle clips' sway (main's stays at x 34.31, z -17.42); the frames at 10, 20, 30, 40 and 49 s show it on the pedestal as
  main's do (the round-0 build had it leaning over the edge at 20 s and gone from 30 s); against main 48 of 50 pictures differ by at most
  mean 0.08 (the standing pose), where the round-0 build's differed by 0.69. (Run again in round 3 against main's exe 4e68e67: the same.) The tutorial's on-home `locomotion 1` spawns, terrorists 31 and 32 (take11's staging, `BF_TEST_GOTO=-15.6,-87.4,-60,-75
  BF_TEST_GO_AT=14`): "home at ... 0.8 m off its home's place" at 17.40 s, then GOAL_IDLE_VARY starts and draws (31 WALK_RANDOM, 32
  PAUSE_CAUTIOUS) until the marines come into sight at 17.87 and 18.53 s: they idle (31's first walk turns away from a boulder in front of it:
  "A WALK_RANDOM that starts square to an obstacle", below).
* **e05's turret stage** (the e05 spawn triggers fired, `BF_TEST_TURRET_SIDE=1.5,h_e6c32f56,0`, 450 frames, every 3rd picture): the two
  guards take the turret as a contact at the same moments (4.07 and 4.53 s, its distance from their root nodes 0.02-0.2 m different with
  the pose) and forget it, taken out, at **10.27 s where main's do at 9.47 s** ("destroyed by Red Hand" 10.33 s): 138 of 150 pictures are
  identical and the 12 that differ (9.6 to 11.8 s, max mean 0.2) show the kill's "+ 600" popup 0.8 s later; the guards' shots
  probably start from a body a few centimetres off (the idle clips' root sway, +-0.04 m, before the gun came up), so a hit or two lands in
  another burst (a guess, not traced further). The crouched guard h_1259998a then starts the idle standing ("GOAL_IDLE_VARY starts" without "crouched as it was":
  the turret goal stood it up).
* **Marines' kneel** (round 3: the take11 staging `BF_MAP=tutorial BF_TEST_GOTO=-15.6,-87.4,-60,-75 BF_TEST_GO_AT=14 BF_GAIT_LOG=1`, the
  layers of Corporal Stout and Private Cogburn, main's exe 4e68e67, the build before the change and the final one): they stand from 8.13 and
  8.47 s in clip 30 (the default motion's), which main keeps and both branch builds leave 0.27 s later for clip 29 (general-idle). The kneel
  (Crouching, clip 60; then Crouched) is **clip 48 (`rp_crouch_idle`) on main and on this build**, at full weight from 11.40 s (Stout: Crouched
  11.27 to 15.27 s, Rising from 15.33 s) and from 10.67 s (Cogburn: Crouched 10.53 to 16.00 s, Rising from 16.07 s), the same frames as
  main's; the build before the change had **clip 9 (`crouch_idle`)** there, and Cogburn's Rising a frame later (16.13 s). Their walks and runs
  are main's to a frame: the holds sit 0.01 to 0.05 m off main's (the standing idle clip's root sway, as the e05 guard's), which turns the run
  to the player by a degree (Stout's move at 17.47 s: 48 degrees here, 49 on main), so Stout's sprint ends one frame earlier (18.47 s; main's
  18.53 s).
* **Regressions on the maps** (round 3: main 4e68e67 against this build; `BF_SCHEDULE_DUMP=1` sorted, 689 lines each, **identical**): sdm_e34
  (300 frames) 0 differ, e05 (300 frames from its start) 0 differ (no brain enemy has spawned yet: `BF_IDLE_LOG=1` has no pick), the first
  patrol walked to and fro (`tutpat`, 120 pictures) 0 differ (they never stand), the test map's NPC fight (`-- --test`,
  [test-hooks.md](test-hooks.md)'s #385 / #405 recipe with `BF_TEST_AIM_HOSTILE=2`, 450 frames, every 5th picture) 0 of 90 differ (a
  test-map NPC has no brain, so `idle_pick::applies` was false for it until #932); the tutorial from its start (420 frames, `BF_TEST_PANEL=a,1`) **89
  differ**, max mean 0.18, and e34 (300 frames) **96 differ** (frames 4 to 99, the first 6.6 s; identical after), max mean 0.91, as in round
  1: the tutorial's walking Red Hand and e34's Shrike Hounds, which now walk on from an `idle_general` and not the default motion's loop (a
  loop starts in the phase of the clip it follows), so the same walk is at another stride phase in the pictures of the same instants, and
  the standing ones play an idle clip of their own (the figures at the same places, e34's frames 30, 60 and 90 and the tutorial's 1.3, 4.0
  and 5.9 s put side by side with their differences). One thing in e34 is more than a phase: the Shrike Hound h_13b1facb's walk home at
  0.4 to 0.9 s starts with its body 133 degrees off its way and reaches 81.7 degrees against the way's -98.3, an exact reversal, whose turn
  direction is a tie: main's turns left (the body 130, 178, -138, -119) and this build's right (34, -14, -58, -78), most likely the tiny
  position difference of the other stride phase (0.01 m at 0.47 s) breaking the tie the other way (not traced further); both are at -98
  by 0.93 s (`BF_TURN_LOG=1`).
  `cargo build --bins` clean, `cargo test` 153 in the lib (1 ignored), 980 in the bin (1 ignored).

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
* **The MOTION's other pick conditions** (the next-motion `idle` bit, char+0x70 bit 0, char+0x748 bit 3): Reloaded picks at each
  idle clip's end. A looping clip's wrap lets the game's pick run too (char+0x261 bit 1, set by FUN_00118ef0 at 0x118ff6 on the
  clip player's loop event 0xffe3b4c4).
* **The sample cadence.** Enemy poses use the demo's 15 fps captures; the first row of a clip is a frame later than the game's 10 Hz reads.
* **A crouch only for brain enemies with the gun down, and not followers** (`idle_pick::calm_crouch`: `applies`, a brain that doesn't follow,
  and not `upper_aim`): an enemy raised to fire still plays the ready crouch, a follower's kneel is main's (next bullet), and a character with
  no brain (the deathmatch player, a squad deathmatch's player's squad, the test map's) kneels as before #932.
* **Followers take the standing idle pick, and keep main's kneel until there is footage** (`idle_pick::applies` is an own type, not a
  dummy): the tutorial's Confed marines (Corporal Stout, Private Cogburn) stand in `idle_general` after the default motion ("the idle
  pick takes general-idle" at 8.40 and 8.73 s), as the game's MOTION pick has any character, where main had the default motion's loop. **Their
  kneel in the squad's hold is main's `rp_crouch_idle` (clip 48), not the calm `crouch_idle` (clip 9) a PAUSE_CROUCH plays**: the brain's
  `follows` is left out of `idle_pick::calm_crouch`, **held until footage** of how the game kneels its followers (the PO's decision in #620's
  review; no take shows it). The build before that change had them kneel in clip 9 from 11.40 s (Stout) and 10.67 s (Cogburn); now both
  are in clip 48 for the same spans as main's (Stout's Crouched state 11.27 to 15.27 s, Cogburn's 10.53 to 16.00 s, the clip at full weight
  from 11.40 and 10.67 s: `BF_GAIT_LOG=1` of the take11 staging).
  Their holds and kneels are the squad's (below).
* **A WALK_RANDOM that starts square to an obstacle steers the other way: a pre-existing gap in the steering record, not this ticket's walk
  start (found in #620's third round, left for a ticket of its own).** The tutorial's terrorist 31 (own point h_fccd5f9e; the take11
  staging, `BF_GOAL_WATCH=0.1 BF_TURN_LOG=1 BF_AVOID_LOG=1`) draws WALK_RANDOM at 17.40 s: the coin takes its body's left (a link walk to
  (-92.7, -87.9), 8.9 m on, the way's yaw +8.7 degrees, toward -z) while the body faces +x (yaw -81) with a boulder 1.89 m ahead of it. A
  walk's pace record starts at level 1 (a stand: the feelers are off, FUN_00018c40) and reaches 2 at 17.60 s, the first frame they cast:
  along the **heading** (0x11e860), which the demo takes as the body's forward, the centre ray meets the boulder at 1.89 m ("a wall ahead",
  the long rays' slots tied: right), and the steering goes square to the heading, +z, away from the way (`BF_AVOID_LOG`: "feelers (level 2,
  x0.600) centre meets an object at 1.89 m: steers (0.15, 0.99)"; the move at -171 degrees, the body turning -81 -> -129 -> -148 and the
  walk round the boulder toward +x/+z, 2 m by 18.7 s, where the marines' sight ends it). **The cause is `Avoid::hold`** (play_avoid.rs,
  #444), which clears the stick (`Avoid::moved`) of the level-1 stand frames. The game's stand frame leaves it at 0.01 of the direction
  (FUN_0004d970 mode 1 scales the direction by 0.01; FUN_00019af0 under a size of 0.1 hands it on as the move, iface +0x3c writing
  char+0x5e8), and the next frame's heading, 0x11e860, reads it back (its flat square 1e-4 is over the 1e-10 test): the first level-2
  frame's feelers look along the way, not along the body. Checked, not kept: with `hold()` leaving `moved` alone terrorist 31 walks straight
  to -z (the body -81 -> -55 -> +3 -> +9 degrees by 18.0 s, (-91.9, -82.7) at 19.0 s, no feelers line), the same walk as with the diagnostic
  `BF_AVOID_OFF=1`. The code is main's (`git diff main` leaves play_avoid.rs, play_routes.rs and `goals::walk` alone, and `lateral_start`
  repeats ATTACK_VARY's start), so main's lateral and home walks start the same way; they meet it only with an obstacle within 1.89 m of
  the body's forward, which walks that start facing their way or their target rarely do, where this one is square to the body by
  construction. The fix is that one line of the shared record, which changes the first level-2 frame of every route walker (the experiment
  against this build: sdm_e34, the first patrol and the flat fight 0 differ, e34 78 of 300 pictures from 0.47 s, its Shrike Hounds' walks home),
  so it waits for its own ticket.
* **The squad's holds** (FOLLOW's states run IDLE_VARY inline, drawing from the follow and wingman personalities): `play.rs` `draw_pause` keeps its
  own rules, which differ from the code's: no redraw-once, the first pause forced to the crouch (the code draws with prev 97; FOLLOW's state 13
  crouches and sets char+0x578 = 20 first), no 60 s lock (a member holding position for a minute would kneel for good), the cautious pause
  modelled as a ready-weapon look (the code gives the cautious clip with the ready timer zeroed).
* **The 60 s count after a restart.** The demo starts it when the update didn't run in the last frame; the game's start runs at the goal
  machine's restart only (FUN_000377b0), so a frame in which `calm` was skipped for another reason (a script's hold) restarts it here too.
* **The spawn's `locomotion` on the goal record.** FUN_00018510 stores the placement's `locomotion` (1 stays, 2 walks, 3 runs) in the top
  goal record's +0x94, which FUN_0004d970 takes over the mode asked while it isn't 0, and only a pause's set-up (97, 98, 99, 104) zeroes it
  (RETURN_HOME's and the walks' don't: the walks even put it back after their update). #336 read the record as the spawn's RETURN_HOME,
  and the demo keeps that reading (the code doesn't say which record the spawn writes: leads §1.9, a guess). So a spawn placed **off its
  home at `locomotion 1`** is a stand at the stick 0.01 that never gets home: its walk home never ends, and GOAL_IDLE_VARY, the base goal
  under it, never runs. `Brain::home_stands` is that (play_brain.rs `calm`: set when a `goals::home` gives a mode-1 walk up without a
  refusal, logged "stays there, its goal never ends: GOAL_IDLE_VARY doesn't run"): the character stands where the idle would run, as on
  main, **until a RETURN_HOME ends otherwise**. The flag is the *last* RETURN_HOME's, not the spawn's for good: the spawn's sets it, and
  so does any later one given up at mode 1 (a shot's EVT_RETURN_HOME, given the spawn's `home_mode` as #336 reads it); a RETURN_HOME that
  starts at home is `Done` (the leash holds) and clears it, and so does a refusal (`home_refused`: refused before, the own point's bit 15,
  no route), which falls through to the idle as the game's refused goal does. A patrol base goal goes on as before #620 (#336's give-up).
  A spawn on its home is `Done` and idles, the tutorial's terrorists 31 and 32 (the take11 staging: they start at 17.40 s, "home at ...
  0.8 m off", then draw WALK_RANDOM and PAUSE_CAUTIOUS until they see the marines). The e05 guard h_1a3ca3dd (`locomotion 1`, 6.2 m over
  its home object on a pedestal) is the one case seen: it stands at (34.3, 42.5, -17.4) for the whole 50 s of the reviewer's run, as on
  main; before the hold the idle's RETURN_HOME was blocked by the pedestal's collision, the leash's height test put it outside its area,
  and its walks took it over the edge. Still guesses: that the spawn's record is RETURN_HOME's, that a later EVT_RETURN_HOME (a shot, a
  call) carries the same mode (#336's `home_mode`), and that nothing else ends the hold: in the game a fight's end, which resets the route
  RETURN_HOME walks, may let the goal end as an empty route, and the idle then run.
