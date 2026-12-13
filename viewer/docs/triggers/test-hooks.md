*Part of [triggers/](README.md), the former page `triggers.md`.*

## Test hooks

* `BF_TRIGGER_LOG=1`: at the start, the level's trigger counts by class, the squad's spawns and
  every detector (its volume and filter); then every event a trigger or an object sends (who,
  the signal, its subject and data, to whom), what each class does with it, the doors moved, the
  copies made, what's left to later steps. Names come from the level's cutscene scripts
  (`Game::script_names`: `entity_name = "trigger_spawn8"`), else the editor's
  `trigger_spawn<n>`-style ones that hash to them, else `h_xxxxxxxx`.
  The `t` of every line is the simulation's clock, which runs on through the controlled character's
  death (#503, [test-hooks](../testtools/test-hooks.md)); `BF_SOUND_LOG`'s trigger-voice lines print it too.
* `BF_TRIGGER_FIRE=<trigger>,<signal>[,<s>][;...]`: sends the signal to that trigger at that
  time (default 0) as a sender with iD 0 would. (The `<s>` is on the triggers' own clock, `player.sim_time`, which stops
  while the controlled character is dead: a fire timed after his death never comes, though the log's `t` goes on.) The signal: a number or its name (`USER1`,
  `USER_SIGNAL1`, `ENTER_DETECTOR`, `TRIG_SIG_TIMER_PULSE`). The trigger: its name
  (`trigger_router_spawn_tex`) or `h_xxxxxxxx`. `@<object>,<signal>` sends it from an object to
  its listeners instead (`@TUTORIAL_terrorist_5,DESTROYED`).
* `BF_TEST_NO_HOSTILES=1` (#318): a spawn-trigger makes no character of another side than the
  player's (logged with `BF_TRIGGER_LOG` as "would spawn"): a campaign level with the squad
  alone, as the #33 takes' snapshot had e34 (every spawn-trigger disarmed, every enemy killed;
  todo/33-squad-commands notes.md). The squad's own spawns and the pickups' still come. e34's opening
  letterbox is shown only when the opening plays: `BF_TEST_GOTO` or `BF_SCRIPT` keep it out since #571
  (`BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05` lifted it before, and does nothing now;
  [squad.md](../squad/command-modes.md), **Squad commands**).
* The game flags, the cash and the objectives menu have their own (`BF_FLAG_LOG`,
  `BF_FLAG_SET`, `BF_CASH_LOG`, `BF_TEST_OBJECTIVES`): [campaign.md](../campaign.md). The
  cutscenes' (`BF_SCRIPT`, `BF_SCRIPT_LOG`): [cutscenes.md](../cutscenes.md).
* The ai-triggers (#428): `BF_TRIGGER_FIRE=h_0fdbd8ac,ENTER_DETECTOR,<s>` fires e23's first GUTTERBALL trigger as its
  plate would; `BF_TEST_AI_GOALS` pushes a list of one's own on a level character ([ai-triggers.md](ai-triggers.md),
  [brain/test-hooks.md](../brain/test-hooks.md)).
* The mover-triggers (#747): `BF_TRIGGER_LOG=1` says what each one moves, when it starts or stops and
  when it gets to a limit; `BF_MOVING_LOG=1` prints each move of its object.
  `BF_TRIGGER_FIRE=trigger_mover516,ENTER_DETECTOR,<s>` raises m02_a's bridge, and
  `BF_TRIGGER_FIRE=h_10ba02d3,TIMER_PULSE,<s>` m02_c's ([mover-triggers.md](mover-triggers.md)).
* `BF_RADAR_LOG=1`: the radar-triggers' contacts (above). The damage plate's and sphere's hits:
  `BF_COMBAT_LOG=1` (each hit with its trigger's name as the level's editor had it, its rate and type; the
  start of each detector, with what a damage trigger deals: `BF_TRIGGER_LOG=1`; #488: [the damage
  sphere](the-damage-sphere.md) lists the runs). A character put in a zone of a level: `BF_TEST_GOTO` with a
  height (the floor is looked for under it: indoors, under a roof), `BF_TEST_WARP=<s>,<who>,<x>,<z>,<heading>,<height>`
  for a squad mate; `BF_TEST_NPC` needs `--test` (the test tools' session). The level's mines: `BF_SENTRY_LOG=1` ([grenades.md](../grenades/sentry.md),
  "Sentry"); the DNA canister: `BF_PICKUP_LOG=1` ([pickups.md](../pickups/README.md)).
* `BF_TRIGGER_BODY=type` or `=<radius>,<height>` (#488's review): the body the detectors (the plate and
  proximity detectors, the damage spheres) test a character by, in place of the demo's one cylinder (0.4 m
  in radius, 1.9 m tall: `BODY_RADIUS` and `BODY_HEIGHT`, play_triggers.rs). `type` is each character's own
  `<cylinder-extents>` (the Confed Marine's 0.5 x 2.0, objecttypes-m09_b.xml:198), two numbers over 0 one
  body for everyone; unset, or anything else, the demo's. It tells how much of a verdict is the stand-in's:
  m09_b's marine at B1 is outside the strong ball with either body and inside it from a radius of 0.52
  ([the damage sphere](the-damage-sphere.md), "Verified (#488)").

```sh
# the tutorial's base: the plate opens the door and spawns four terrorists
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_TEST_GOTO=-36.4,37.3,-57.3,22.9 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# step 9 (#228; BF_TEST_PANEL closes the panels that would stop the clock): the first patrol's
# circle moves the radar's blip and chimes
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_RADAR_LOG=1 BF_TEST_GOTO=10.64,44.15,22.28,34.31 "BF_TEST_PANEL=a,1;a,1;a,1;a,1" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the damage plate: on plate h_e8c8e32a (the start's height 32 puts Tex on its slab) the
# show_patrol_2 script starts, warps Tex beside the damage plate and enables it for its second
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_COMBAT_LOG=1 BF_TEST_GOTO=37,67.5,37,67.5,32 "BF_TEST_PANEL=a,1;a,1;a,1;a,1" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the damage sphere (#488): Brutus walks into m09_b's door B2: 12 a second, then 257.4 once he is in its strong ball, dead in 2.1 s
BF_MAP=m09_b BF_CHARACTER=brutus BF_COMBAT_LOG=1 BF_TEST_GOTO=-1.89,-331.28,2.33,-327.03,9.5 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# B1 (any character; its spheres are switched by an 8 m detector through a router): a frozen enemy put in the strong ball dies on the first frame
BF_MAP=m09_b BF_COMBAT_LOG=1 BF_TRIGGER_LOG=1 BF_TOOLS_LOG=1 BF_TEST_GOTO=-405.6,126.4,-405.6,126.4,-3.0 "BF_TEST_NPC=0.2,shrike soldier,enemy,frozen,-396.06,120.90,-3.0" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play -- --test
# m09_b's opening marine at B1 (#488): hurt by the weak ball from 10.6 s, standing; BF_TRIGGER_BODY=type tests him by his type's own body
BF_MAP=m09_b BF_COMBAT_LOG=1 BF_ENEMY_LOG=1 BF_GAIT_LOG=1 BF_TRIGGER_BODY=type BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the east pit's lava bursts, turned on as the opening script does at 7.2 s, from take08's place
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_TEST_GOTO=43.69,-21.63,46.26,-25.92 "BF_TRIGGER_FIRE=trigger_router_turn_on_lava,USER1,0.5" "BF_TEST_PANEL=a,1;a,1;a,1;a,1" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the farcast: the opening script's router spawns Tex at 17.09 s (#222)
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_SCRIPT_LOG=1 cargo run --bin bf_play
# or by hand, without the script (the squad is then in the world from the start)
BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_SCRIPT=off "BF_TRIGGER_FIRE=trigger_router_spawn_tex,USER1,1" cargo run --bin bf_play
```
