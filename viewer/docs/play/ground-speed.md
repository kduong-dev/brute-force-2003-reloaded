*Part of [play/](README.md), the former page `play.md`.*

### Ground speed: the run and the dash (#345)

The game doesn't move a running character by its clip's root motion. FUN_0012c6c0 sets its ground
speed from the type's `speeds` (crouch walk, walk, run, dash; `CharacterType::speeds`) by the
motion type, plays the run and dash clips at rate 1, and the factor on it depends on who drives
the character. The demo moves the squad by root motion; its run and dash take the game's speed by
scaling the clip's root step (`src/bin/play_speed.rs`: the notes there have the code and the
footage, the rows in [code-map.md](../code-map/README.md) the addresses). The ticket was opened for "the
squad's dash is 10% fast (7.2-7.6 m/s against take01's 6.5-6.9)": that set the clips' constant dash
against take01's route means and its stretches with the follow's boost off (0.8 x the dash, 6.8-7.0);
the dash on a straight is **8.5**, and the demo's was too slow.

| m/s | Brutus | Flint | Hawk | Tex |
|---|---|---|---|---|
| the type's run / dash (`speeds`) | 7.8 / 8.7 | 7.9 / 8.6 | 7.9 / 8.5 | 7.8 / 8.5 |
| the clips' own root, the demo's run / dash before | 4.55 / 7.59 | 4.35 / 6.71 | 5.03 / 7.17 | 4.82 / 8.01 |
| the player (a human drives it: x1.0), run / dash | 7.8 / 8.7 | 7.9 / 8.6 | 7.9 / 8.5 | 7.8 / 8.5 |
| an AI member (x0.8: FUN_0012cb40), run / dash | 6.24 / 6.96 | 6.32 / 6.88 | 6.32 / 6.80 | 6.24 / 6.80 |
| an AI member following a leader beyond d1 (x0.8 x 1.25), run / dash | 7.8 / 8.7 | 7.9 / 8.6 | 7.9 / 8.5 | 7.8 / 8.5 |

* **The player** (`Player::controlled`): the type's speed as it is (FUN_0012cd10 calls
  FUN_0012c6c0 itself for a character FUN_00112800 says a human drives). #264 take01 (Tex dashing
  east on e34, the game's clock): the velocity eases up to 8.45 (type 8.5), take02 Brutus 8.7;
  #129 take34, a player's deathmatch Soldier: run 6.49, dash 8.44 (6.5 and 8.5). So the demo's
  plain run, WASD (the game's RUN: a pad's stick between a walk and 0.9), is 7.8-7.9, not the clips'
  4.4-5.0, and Shift's dash 8.5-8.7, not 6.7-8.0.
* **A character of a type of its own that a player controls** (#265): the type's speeds as the
  player's, whatever the type (FUN_0012cd10's human branch reads none): the tutorial's marines
  when the d-pad hands one over run at 7.8 and dash at 8.5 (Tex's set), and a test map's own type in
  a squad slot (#302) does as well; both moved by their clips' root before (`speeds_of`,
  `moves_by_type`). The same characters under AI keep their clips' root (the level's brains, the
  hooks' drive: play_enemies.rs), as before.
  **The rule reaches more than the marines**, and says so plainly: `moves_by_type` is "a human
  drives it", whatever the type, so it covers **every front-end deathmatch player and every squad
  deathmatch's controlled member** (their `mp_*` types are "of their own", not the campaign four:
  mp_tex h_fa6ca831 runs 7.8 now where its clips' root gave about 5 (4.4-5.1 on the four's), which is
  what #129 take34's player-controlled deathmatch Soldier shows the game doing: 6.49 and 8.44 for the
  type's 6.5 and 8.5), and **a controlled character a script holds** (`Player::held`, #499: a 119's
  hold, the controller record's bit cleared) goes at 0.8 x the type's speeds for a type with
  h_e78efbb2 (`ground_speed`'s `human` is false then), 1.0 x for any other. Spot-check
  (`BF_MAP=sdm_e34 BF_MATCH="10,-,0,0,1" BF_TEST_GOTO=0,0,0,-20 BF_TEST_GO_AT=3 BF_TEST_SELECT=3,1
  BF_SPEED_LOG=1`, 150 frames: the Brute Force squad of the front-end's squad deathmatch, mp_tex taken at
  1 s and sent 20 m): the log reads "Tex (player): run 7.80 m/s x 1.00 -> 7.80", covering 6.4-8.9 a
  row (7.0 over the first 0.5 s of the gait, the crossfade), and the same run with `BF_ROOT_SPEED=1`
  (the clips' root, which is what main's build did for these types) covers 4.0-5.5 (mean 5.0);
  without the select the leader, mp_flint (type run 7.9), covers 7.94 against 4.37 by root. Main's
  own build prints no line for either: `speeds_of` was None for them.
  Checked (#265, `BF_SPEED_LOG=1`, the test map `--test BF_TEST_GOTO=0,30,0,-20 BF_TEST_GO_AT=3
  "BF_TEST_SQUAD=<type>" BF_TEST_SELECT=0,2 [BF_TEST_SPRINT=3]`, the type taken at 2 s and sent 25 m,
  against main's build at 30592cb): what changes for each type a player controls is its clip's root
  speed (the "ground" table of the log's clips line, what the old build moved it by) becoming the
  type's own speeds:

  | type | run: root before, type now | dash: root before, type now |
  |---|---|---|
  | Confed Marine (the tutorial's and the test map's) | 4.72 -> 7.80 | 6.55 (measured 6.65: 24.4 m in 3.67 s) -> 8.50 (2.87 s) |
  | Red Hand | 4.72 -> 5.50 | 6.55 -> 6.80 |
  | Ugly Mutant | 3.89 -> 5.00 | 4.27 (main's covered speed, the tester's; the clip table's root was 6.24) -> 7.00 |
  | Edward Kingman | 4.72 -> 4.53 | 6.55 -> 6.20 |

  (the marine's log rows: a run covers 7.79-7.82 m/s, a dash 8.2-9.0 a row with a mean of 8.50-8.55;
  Tex and the squad's other three are as before, the sdm_e34 and e34 captures the same frame for
  frame.) That is where #129 take34's player-controlled deathmatch Soldier ran at 6.49 and dashed
  at 8.44, the type's 6.5 and 8.5.
* **The table's gait clips** (#935): for a type of its own, `pick_clips`' by-name picks give way to
  the MOTION table's (`enemies::table_clips`), so the ground speeds are built again after it, from
  the clips the character will play (`clip_speeds`). Before, they came from the by-name picks alone,
  and a run or a dash the table gives another clip name played at the clip's own root speed for a
  player (the Feral Shaman's dash, 7.58 with the log's target at 8.70).
* **One clip for two gaits** (#935): the game's speed goes by the motion type, not the clip
  (FUN_0012c6c0), and some types' MOTION tables play one clip for two motion types:

  | motion set | the clip, and what plays it |
  |---|---|
  | `ms_priest` (the Seer Priests, the Lesser Priest), `ms_shadoon` | the hover `lev`: MT_WALK and MT_RUN; `back_lev`: MT_BACKSTEP and MT_BACKPEDAL |
  | `ms_shadoon` with the gun up (#952) | his four side `lev`s: the slow side steps and the side runs (`arm_aim::side_paces`) |
  | `ms_dm_hunter_lord` (the deathmatch Hunter Lord) | `walk`: MT_WALK and MT_RUN; `back_walk`: MT_BACKSTEP and MT_BACKPEDAL |
  | `ms_dm_hf` (the deathmatch Shrike Heavy), `ms_dm_hound` (the deathmatch hounds) | `back_walk`: MT_BACKPEDAL and the back step (the hounds have no MT_BACKSTEP) |
  | `ms_dm_lf` (the deathmatch Shrike Soldier) | `back_run`: MT_BACKSTEP and MT_BACKPEDAL; the side runs: the slow side steps too |
  | `ms_hunter_lord` (the campaign's Hunter Lord) | `dash`: MT_DASH and the run, which the set has no MT_RUN for (`pick_clips`' choice) |

  Such a clip has no gait of its own (`GaitClip::kind`), and under a player:
  * it goes at the speed of the gait that plays it (`scale`): the type's in a run or a dash, its own
    root's in a walk and a back run, as any other type's (the Shadoon's back run as he fires on the
    move at the type's, #952);
  * fading out, it keeps the speed it went at (`Layer::kind`): a run that stops or breaks into a dash
    eases from the run's speed, not from the root's in one frame;
  * from one of its gaits to the other it fades in over itself, from where it is (`another_pace`): a
    walk that breaks into a run speeds up over the crossfade's 0.2 s, as the Confed Marine's does
    from one clip to the other, not at once;
  * run on, a walk's clip goes evenly, at the run's speed in every step, not by its root's steps
    (`even_step`): the game gives the character a velocity (FUN_0012c6c0), and the Hunter Lord's walk
    clip, whose root swells and stalls (0.3 to 3 m/s), run on by them at 3.4 times surged from 1 to
    10 m/s in every stride.

  An aimed side step on a side run's clip doesn't count as a walk: the deathmatch Shrike Soldier's go
  at the run's 6.5 m/s, as before, and the Shadoon's to either side, and ahead and aside, at his 5.5
  (`arm_aim::aimed_side`). A side step he walks (Ctrl) keeps its clip's own 3.8 to 3.9 m/s: the game's
  slow side steps are walking states (FUN_00126b40), at the type's walk, his 3.75.

  What a player gets now (m/s, before -> now):

  | types of their own | gait | before -> now |
  |---|---|---|
  | Brutus's own types (`mp_brutus`, a squad deathmatch's, a Reloaded squad's) | dash, stance 1 | 7.58 -> 8.70 |
  | the Ferals (Colonist, Outcast, Meancast, Shaman, Outcast Shaman) | dash, stance 1 (a Meancast's own gun is stance 2's) | 7.58 -> 8.70 or 7.30, their type's |
  | the Seer Priests and the Lesser Priest | run, every way (the body faces its move), and ahead with Shift aimed | 3.25 -> 5.50 or 6.00, their type's |
  | the same | aimed step to the left, and ahead and left | 5.50 or 6.00 -> 3.30, as to the right |
  | the Shadoon | run, the same ways | 3.79 -> 5.50 or 6.00, its type's |
  | the same, fire held (#952) | run, side step and back run, every way | 3.78 to 3.91 -> 5.50 or 6.00; walked, as before |
  | the same | aimed step to either side, and ahead and aside, whose clips are his side runs' since #952 | 3.78 to 3.80 -> 5.50 or 6.00; walked, and in the first-person view, as before |
  | the deathmatch Hunter Lord | run, the same ways (its clip: "The Hunter Lord's run" below) | 1.47 -> 5.00 |
  | the Shrike Heavies (`ms_dm_hf`, `ms_hf`), the Hunter Lords (both sets) | out of a dash | down to the run's speed at once (the by-name picks had the dash's clip as a run's) -> easing from the dash's |
  | the campaign's Hunter Lord | into a dash | at the dash's speed at once -> easing from the run's |

  Every other type moves as before in each of its gaits, gun up or down, stood or crouched, in both
  stances: the four and 126 types of their own (main's rule beside this one, on the clips of 193
  character types, the data's and Reloaded's own). The types above keep their clips' root under AI, as
  before.

  The Ferals' dash moves at 0.96 or 1.15 times its clip's own speed.
* **The Hunter Lord's run** (#935, `speed::dash_run`) is **Reloaded's own**, the product owner's
  choice. By the rule above the deathmatch Hunter Lord (`ms_dm_hunter_lord`) runs at his type's 5.0
  m/s on his walk's clip at rate 1 (FUN_0012c6c0: his MT_RUN plays it; no take shows it), 3.4 times as
  fast as its feet go, so they skate by 3.5 m/s. A player's runs on his dash's clip instead, at the
  same 5.0 m/s:
  * the dash clip's feet cover 3.69 m/s, so it plays 1.355 times as fast to cover the 5.0
    (`Clips::dash_run`). The body goes evenly (`even_step`), and the sway of the clip's root off that
    even pace (up to 0.18 m in a stride) stays in the pose (`sway`), so a planted foot stays where it
    is: over 9.5 s of a straight run it moved 0.17 m/s in the median step, under 0.5 in 85% of them,
    the rest as the foot lands or leaves;
  * the clip is then a run's and a dash's (`GaitClip::kind`): one breaks into the other in the clip's
    phase, the speed easing from 5.0 to 7.2 and back. His dash plays it at rate 1 as before, and goes
    evenly too, at 7.20 in every step where its root's steps went from 4.4 to 9.4 in a stride. So his
    legs turn faster in the run than in the dash, a step every 0.37 s against 0.50;
  * only gun down: in the third person in every direction he runs in (his body faces its move), in the
    first-person view within 30 degrees of straight ahead (`SIDE_FROM`: W with A or D is 45). Past that
    angle, in the view or aimed, he goes on the ready side steps and the back walk, moved by their clips'
    roots; one the AI drives runs on the walk's clip by its root. Between two clips the one fades into the
    other as he goes, its sway with it (`Layer::sway`);
  * **his feet still slide in two gaits**, both as the game's rule has it (FUN_0012c6c0: the type's speed
    whatever the clip's feet cover, the clip at rate 1). **Gun up** (aimed with Shift, or after a shot) he
    runs at the same 5.0 m/s on the ready walk's clip, and a planted foot slides about 3.5 m/s (medians
    3.3 the left, 3.7 the right). **In the dash** it slides about 3.5 too: the clip's feet cover 3.69 of the
    7.20;
  * in the first-person view the camera goes 0.12 m over his eyes in the run and the dash, less under a low
    overhead, as his gun came up through it once a loop there ([first-person.md](first-person.md) "The eyes").
* **An AI member**: FUN_0012cb40's x0.8 for a squad type (type+0x1a8 bit 0). #33 take08 (Hawk's
  Move To): the dash levels at 6.84 (6.8). The **follow's boost**: the follow's update sets the
  brain's speed record to 1.25 each update and its chase state takes it off while the leader is
  within d1 (14 m in FOLLOW, 10 in WINGMAN: play_follow.rs `distances`, #331), and the AI
  update's FUN_00048270 hands it to the character at any pace level above a walk, so a member
  moving at a run or a dash after a leader farther than that moves at 0.8 x 1.25 = 1.0 x the
  type's speed: take01's first straight (the leader 48-50 m away, the game's clock) Flint
  8.53-8.55, Brutus 8.59-8.62, Hawk 8.42-8.46 (types 8.6, 8.7, 8.5); #33 take04 (Tex dashing
  east): Brutus and Hawk hold 13.7-14.5 m behind him, at 8-9 m/s beyond 14 m and 6.3-7.1 inside
  it. `squad_ai` sets `Player::speed_boost`
  after `routes::pace` (#335) at pace level 3 or 4 (`Router::cap`, which follows the move asked up
  and down since #344) with the leader beyond d1 and the speed record's timer run out (brain+0x8a4,
  `Avoid::boost_off`: a feeler's hit at a dash starts it at 1.5 s, #344); `update_player` keeps
  what the last frame left (char+0x720, the feelers' factor) and clears it before every member's
  goal. A Move To after it moves at 0.8 x (#33 take08: Hawk 6.84 of 8.5). That isn't the follow goal's end
  resetting the record (FUN_00020a10): a mode change frees the base goal without calling its end (FUN_00018040), so the follow's 1.25
  survives it, and the 0.8 comes from a write of its own to the record, FUN_000464a0 (1.0 and off, 0x464b0 and
  0x464ba), which #499's review reads as MOVE_OUT's; which goal runs it isn't traced (the FUN_00020a10 row of
  [code-map/ai.md](../code-map/ai.md)).
* **Take01's "6.5-6.9"** is a mean of that kind: over their moving time the three covered 6.1
  (Flint), 6.6 (Brutus) and 5.9 (Hawk) m/s, 12-35% of it at the boosted dash (8.4-8.9), 20-29% at the
  run with the boost off (6.2-6.3: the feelers' level drop, FUN_00018c40 / the pace record, #344),
  26-36% under 5.9 (walks after the hard turns, the climbs back up the pace ramp: 0.17 s a notch
  for a squad member). The demo's AI walks routes and climbs its pace back after a drop since #335,
  and picks its gait by its distance to its place; since #344 also the feelers' drops, the climb
  from a stand, the step down after the move asked and the hard turn's walk (nav.md "The
  steering"): take01's staging then runs within a second of the take at each stretch of the west
  walkway.
* **The AI's side and back runs** (#363, nav.md "The view and the motion"): an AI member's motion
  is FUN_001195c0's against its own view, and at a run or a dash its side steps and backpedal are
  running states (FUN_00126a40): the sets' `f_side_run` / `b_side_run` / `back_run` clips, scaled to
  the run's speed as the run is, and x0.8 more while it backs off (FUN_0012cb40's second 0.8, while
  char+0x800 is 0: `speed::AI_BACK_FACTOR`), 0.64 x the type's run without the follow's boost. A
  player's back run keeps its clip's root, but for the Shadoon's as he fires on the move
  ([arm-aim.md](arm-aim.md), #952): that is the game's own pick, so his back run and back side steps
  go at the run's speed, and out of them evenly, to a stand or into the aim button's (`arm_aim::picked`).
* **A cutscene** (#499, `speed::cutscene_factor`; [nav/script-walks.md](../nav/script-walks.md) "Verified (#499)"):
  while the world's cutscene bit is set, FUN_0012cb40's scripted branch moves every character with its brain
  on by **its clip's root x char+0x720** (x and z), not by the type's speeds, the squad's 0.8 or FUN_0012c6c0
  (the clips play at rate 1). char+0x720 is FUN_00048270's: the follow's 1.25 for an AI squad member at a run
  or a dash, 1.0 at a stand, a walk and within 3.2 m of a 105's last point, and 1.0 for the character a player
  controls and for the types of their own. So the AI squad runs a cutscene at 1.25 x its clips' root (Tex 6.0 m/s,
  Flint 5.4, Hawk 6.1; the player's Brutus 4.5: m09_a's runs in the game, and take03's m09_x_intro callbacks
  within 0.18 s). Outside a cutscene a script's walk of a held, controlled character is moved like an AI's
  (0.8 x the type's run: a held character's controller is off), read from the code and unfilmed.
* **Not done** (the walk and the ease are #350's): the walk, the crouch walk, the back steps and
  the side steps keep their clips' root (the game's walk follows the stick: #126 take07's "run" at a
  stick of 0.7 was the game's WALK, mot 47, at 3.5 m/s, Tex's type walk 3.6, where the demo's walk
  is the clip's 1.6); the velocity ease (4.5 a second, 7 slowing down: the demo's 0.2 s crossfade
  stands for it, so a run starts a little snappier and stops dead); the follow's states 5 and 6
  (the arrival's slow-down factor, the 1.5); Tex's berserk and Flint's sniper sets' run (their
  own clips); a character of a type of its own (`enemies::enemy`: the test hooks' drive). A jump keeps the ground speed
  (`last_velocity`), so a running jump is longer, and a grenade thrown on the run carries the
  thrower's speed (#161, play_grenade.rs `carry`: not checked against the game).
* **Test hooks**: `BF_SPEED_LOG=1` prints, every 0.25 s, each running or dashing character: who
  drives it (player or AI), the type's speed, the factor and the target, the speed it covers this
  frame, where it is, and the mean speed of its gait so far (the path counted every frame from 0.5 s
  in). `BF_ROOT_SPEED=1` moves the run and the dash by their clips' root, as before #345.
* **Verified** (`BF_MUTE=1 BF_BACKGROUND=1`, the means are the log's, exact):
  * the four as the player on the test map's floor (`--test BF_NO_SQUAD=1 BF_CHARACTER=<0-3>
    BF_TEST_GOTO=0,60,0,17 [BF_TEST_SPRINT=1.0] BF_SPEED_LOG=1`): run Brutus 7.81, Flint 7.91, Hawk
    7.91, Tex 7.84; dash 8.72, 8.62, 8.52, 8.50 (before, `BF_ROOT_SPEED=1`: run 4.55, 4.35, 5.03,
    4.82; dash 7.59, 6.71, 7.17, 8.01);
  * the squad after take01's staging (`--test BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=-70,45,70,45
    BF_TEST_GO_AT=1.0 BF_TEST_SPRINT=1.0 BF_SPEED_LOG=1`, the three 80-90 m from Tex): their dash
    over 5 s Brutus 8.72, Flint 8.62, Hawk 8.52 (take01: 8.60, 8.54, 8.44), and from 14 m off Tex
    7.0, 6.9, 6.8; run on 30 s (`BF_TEST_GOTO=-150,45,150,45`) they fall back to 13.5 m behind
    Tex's dash from the 20th second and hold it, at 8.5-8.7 beyond 14 m and 6.8-7.0 inside it (#33
    take04: 13.7-14.5 m);
  * Hawk's Move To (`BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79,27 BF_TEST_NO_HOSTILES=1
    BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05 "BF_TEST_ORDER=hawk,move,-70.8,-79.5@2"
    BF_SPEED_LOG=1`): 6.80 m/s (take08 6.84; 7.2 before);
  * on the build with #335's routes merged (the boost keyed on the pace level, `asked.min(cap)`):
    the four players' means are the same; the far-leader dash over 5 s is Brutus 8.72, Flint 8.61,
    Hawk 8.49-8.52; the e34 follow (`BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-30,-80,27
    BF_TEST_GO_AT=4 BF_TEST_NO_HOSTILES=1 BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05
    BF_ROUTE_LOG=1`) plans 7-8 routes a member with no stuck, detour or warp and ends 6.5-10.9 m
    off Tex; take01's staging on e13 goes by the same routes round the west shore and never into
    lava (its arrival times with the new speeds: [nav.md](../nav/squad-on-routes.md), "The squad on routes");
  * `cargo test --bin bf_play speed`: the rule's numbers.
  * the table's gait clips, and one clip for two gaits (#935; main e563e976 against this build): a type taken
    on the test map's flat ground (`--test BF_MAP=flat BF_TEST_SQUAD=3:<key> BF_HEADING_LOG=1`), its ground
    speed from the heading log's places:
    * each gait along a clear lane (`BF_TEST_GOTO=-70,45,70,45 BF_TEST_GO_AT=2` with `BF_TEST_WALK=1`, or with
      `BF_TEST_SPRINT=4.5`), the mean in m/s (main -> now, one number where they're the same):

      | type | walk | run | dash |
      |---|---|---|---|
      | mp_brutus h_0068d2fc, Feral Colonist h_086bd9cc, Feral Outcast h_e3a313c1 | 1.85 | 7.82 | 7.59 -> 8.72 |
      | Feral Meancast h_117c2935 | 1.85 | 6.51 | 7.31 |
      | Seer Priest h_1a552c2a | 3.26 | 3.26 -> 5.50 | 7.51 |
      | Lesser Priest h_f32ff55a | 3.26 | 3.26 -> 6.00 | 7.51 |
      | Shadoon h_f1dead6f | 3.80 | 3.80 -> 5.50 | 7.01 |
      | Hunter Lord h_e49fda49 | 1.56 | 1.52 -> 5.00 | 7.25 -> 7.20 |
      | Fire Hound h_0c1886c0 | 1.01 | 9.97 | 11.85 |
      | Shrike Hound h_18ce0512 | 1.01 | 7.47 | 9.88 |

      The Confed Marine and the four go place for place as on main. The priests, the Shadoon and the Hunter
      Lord run back, left and right (`BF_TEST_KEYS`) as fast as ahead;
    * the changes of pace, at 60 steps a second (`BF_CAPTURE_FPS=60`; `BF_CAMERA_YAW=2.35619
      "BF_TEST_KEYS=2.0,w,7.0;2.0,ctrl,1.0;4.5,shift,1.2;6.7,ctrl,0.8"`, and the lane with `BF_TEST_SPRINT=3.5
      BF_TEST_STOP_AT=4.7`): the Seer Priest's walk goes into its run in 12 steps, 3.26, 3.45, 3.63 ... 5.31,
      5.50 (the Marine's: 1.88, 2.38 ... 7.82); its run into the dash 5.50, 5.67, 5.83 ... 7.34, 7.51, never
      slower; its run to a stand 5.50, 5.04, 4.58 ... 0.45. Without `Layer::kind` and `another_pace` those went
      from 3.26 to 5.50, from 5.50 to 3.61 and from 5.50 to 2.99 in one step. As its gun goes up its speed eases
      too, over the ready time (0.1 s), as the Ferals' does. A deathmatch Shrike Heavy leaves its dash by 7.21, 6.64,
      6.50 where main drops from 7.21 to 4.94;
    * aimed (`BF_TEST_AIM=1`), W, A, S and D alone, by twos and with Ctrl, 29 types: place for place main's, the
      deathmatch Shrike Soldier's 6.4-6.7 m/s to the side among them, but for the priests' steps to the left
      (5.50 or 6.01 -> 3.30 m/s; to the right 3.27). Since #952 the Shadoon's steps to either side, and ahead and
      aside, go at 5.50 as well, and with Ctrl at the 3.8 they had here ([arm-aim.md](arm-aim.md), "How fast");
    * the Hunter Lord's run on his dash's clip (the same recipes, `3:h_e49fda49`): 5.00 m/s in every step, ahead
      and the eight ways of the keys; into the dash 5.00, 5.18, 5.37 ... 7.02, 7.20 and out of it the same way
      back, the clip going on in its phase; from a walk and to a stand over the crossfade's 0.2 s. A jump
      (`BF_TEST_JUMP=3.0`) leaves the ground at 5.00, and after its landing's 0.12 s at a stand (as before) he's
      back at 5.00 in 0.2 s. His footsteps (`BF_SOUND_LOG=1`) come every 0.37 s, each in the frame a foot comes
      down (0.50 s in the dash). From a fixed side view (`BF_VIEW_AT=-62,1.5,53,0,-4 BF_CAPTURE_FPS=60`) he runs
      upright, the gun level in both hands, and the planted foot stays on its spot of the floor. Handed to the AI
      at five moments of a stride (`BF_TEST_SQUAD=3:h_e49fda49,0:brutus BF_TEST_SELECT=0,3.5` to `3.8`) his body
      goes on from the run into the AI's pace, with no step back;
    * under AI nothing changes: e34 and the tutorial (`BF_AUTOPILOT=1`, 250 frames), a deathmatch of seven bots
      (`BF_MAP=mp1 BF_DEATHMATCH=1 "BF_BOTS=hunter lord:red;seer priest:blue;shadoon:green;lesser
      priest:yellow;feral colonist:red;brutus:blue;feral outcast:green"`, 900 frames) and two squad deathmatches
      with an Outcast Shaman and a Seer Priest in the AI's squads (`BF_MAP=sdm_e34`, `BF_MATCH=3,-,0,1,2` and
      `3,-,0,3,1`) are main's frame for frame and in the `state` lines, ids aside, and `BF_SCHEDULE_DUMP=1`
      gives main's order;
    * `cargo test --bin bf_play`: `a_type_of_its_own_scales_the_clips_its_table_gives_it`,
      `a_side_step_goes_at_the_speed_of_the_side_run_whose_clip_it_plays`,
      `a_clip_run_and_dashed_on_fades_out_at_the_speed_it_went`,
      `a_walk_and_a_run_on_one_clip_ease_as_two_clips_do`; the Hunter Lord's
      `the_deathmatch_hunter_lord_alone_runs_on_its_dashs_clip`,
      `the_hunter_lord_runs_on_his_dashs_clip_and_his_feet_hold` and
      `the_hunter_lords_camera_is_over_his_gun_as_he_runs`.
