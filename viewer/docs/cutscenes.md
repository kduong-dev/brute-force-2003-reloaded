# Cutscenes (`src/bin/play_script.rs`, `src/bf/gscr.rs`, #222)

A level's in-engine cutscenes are scripts its script-triggers play: camera shots and moves, the
letterbox, warps, holds on the characters, and signals to the level's triggers at set times. The
tutorial (#28, plan step 3) has nine: its opening (the wall gate, the lava, Tex's farcast), the
first patrol, the grenade, mine and sniper lessons, the second patrol, the V-squad's farcast and
its extension, and the ending. This page is how the demo plays them. Everything is read from
default.xbe's script player and the triggers that drive it (the addresses are in the code's
comments and in [code-map.md](code-map.md), "Cutscenes"). Three things are fitted or guessed: the power the
HUD's fade-out is blended with (`BLEND_POWER`, below), the blend of the screen fade's colour
(`GREY`, `GREY_COLOUR`: [mission.md](mission.md), and "The screen fade" below), and the speed and
range of a character's head turning to a 113's target (`HEAD_DAMPING`, `HEAD_YAW_LIMIT`: "Clips,
looks and the end of a script" below).

## The scripts (`bf/gscr.rs`)

* **The format** is Digital Anvil's THN (Freelancer's "Thorn"; the engine's interface is
  "23.23_IScriptEngine"): Lua 4 source, `scripts/<name>.gscr` in the level's archive, that sets
  three globals. `duration` is in seconds. `entities` is a list of tables: `entity_name`, `type`,
  `template_name`, `spatialprops` (`pos`, and `orient`, whose rows are the entity's axes) and
  `cameraprops`. `events` is a list of `{time, type, {entity names}, {parameters}}`. The game
  runs the file in its Lua and reads the globals back (FUN_0026c960; an entity's record
  FUN_0026db20, an event's FUN_0026cb40). The files are only table assignments, so the demo
  reads them without a Lua VM.
* **The capitalised names** (`CAMERA`, `USER_EVENT`, `Y_AXIS`, `POSITION + ORIENTATION`) are
  globals the game registers before it runs a script (FUN_0026b7d0):
  * entity types (names 0x3bb1dc, values 0x3bb214): UNKNOWN_ENTITY 0, COMPOUND 1, DEFORMABLE 2,
    CAMERA 3, MONITOR 4, LIGHT 5, SOUND 6, MARKER 7, HARDPOINT 8, SCENE 9, SUB_SCENE 10,
    MOTION_PATH 11, DELETED 12, PSYS 13;
  * event types (names 0x3bb24c, values 0x3bb288): UNDEFINED_EVENT 0, USER_EVENT 1,
    SET_CAMERA 2, START_SOUND 3, START_LIGHT_PROP_ANIM 4, START_CAMERA_PROP_ANIM 5,
    START_PATH_ANIMATION 6, START_SPATIAL_PROP_ANIM 7, ATTACH_ENTITY 8, CONNECT_HARDPOINTS 9,
    START_MOTION 10, START_IK 11, START_SUB_SCENE 12, START_PSYS 13, START_PSYS_PROP_ANIM 14;
  * axes X_AXIS .. NEG_Z_AXIS 0-5 (0x3bb2c4);
  * the path flags USE_SCRIPT_DURATION 1, POSITION 2 (PATH_POSITION 2), ORIENTATION 4,
    LOOK_AT 8, ENTITY_RELATIVE 32 and PARENT_CHILD 64.
* **A USER_EVENT's `user_event_data`** is `"<code>, <n>, args"` (FUN_001753f0 reads `%d, %d`,
  then the code's own fields). The code says what it does; the entity it names says which
  controller runs it ("The events").
* **All of the game's 179 scripts read** (`BF_SCRIPT_CHECK=1` in `bf_level`): their events are
  user events 100 x20, 101 x203, 103 x875, 104 x20, 105 x60, 111 x5, 113 x3, 114 x58, 115 x5,
  119 x249, 120 x20, 122 x76, 123 x69, START_PATH_ANIMATION x154 and ATTACH_ENTITY x47. The
  other event types don't occur. `Game::load_level` parses a level's scripts and tags each with
  its archive. The demo plays only the current map's: bf_play also loads e01's archive for its
  audio, and the game registers only the level's own files (FUN_00174180 lists the level's
  `scripts/*.gscr`).

## The player

* **One player per script.** As a level loads (`end_load`, FUN_000d6520) FUN_00174180 makes a
  player (0x130 bytes, FUN_00174620) for each of its scripts and registers it by its name's
  hash (FUN_00174460). FUN_000d8140 then binds each script's entities to the world
  (FUN_00175090):
  * a COMPOUND, CAMERA, LIGHT or SOUND to the world object of its name (a CAMERA to the level's
    camera-object);
  * a MARKER with template `trig` or `wpoint` to the level's trigger or world point of that
    name (FUN_000da6f0);
  * a MARKER with template `script` to the script itself;
  * a MOTION_PATH to the level's path-object.
  An entity whose object isn't in the world isn't bound. A spawn's copy is bound as it's made
  (FUN_002096e0 -> FUN_00174fe0).
* **The script-trigger** (vtable 0x395ab8, handler 0x205000): OPERATE asks its script's player
  (FUN_00204ec0, looked up by `script-name` with FUN_001744f0). The entry's `<script command>`
  says what: 0 plays it from the start once (the restart flag +0xa4, rate 1.0), **1 plays it from
  the start looped** (the same, with the engine's loop flag set: "Looped scripts", #443), 2 pauses,
  3 resumes (FUN_00174c10), 4 stops (FUN_00174bd0). The tutorial's are all 0.
* **One start.** The restart happens in the player's next update (FUN_00174930 ->
  FUN_00174b30), so two OPERATEs in a frame start it once. The level's start sends FIRST_UPDATE
  to every script-trigger and then runs its update (FUN_001fe260): the opening's trigger gets it
  twice and logs two "plays", and the opening starts once.
* **The start** holds a character the script binds **only when a player is driving it** (FUN_00174e10 ->
  FUN_00174cd0; todo/443-looped-scripts hold-answer.md): FUN_00174e10 takes each of the engine's
  entities, and FUN_00174cd0 holds a bound character (its type's +4 is 3) only when FUN_000de3f0 finds an
  **on controller of kind 0**, a player's pad controller, for it, which is on only for the character a
  player slot drives that nothing holds (char+0x834 bit 3 set, bit 0 clear: FUN_00129530's one branch).
  In single player that is at most the one character the human controls, when the script names it and he
  isn't on a turret. The hold is char+0x834 bit 0 (its AI and its player's controls off, FUN_00129530),
  and the character goes on the script's list. **A character a brain drives** (an AI squad member, an
  NPC, an enemy) **is never held by the start**: a script holds those with its own 119s and 105s (which
  list them too), and a spawn-trigger's `h_04d58c14` holds its copy as it is made (FUN_002096e0, 0x209804;
  36 spawn-triggers of the data, with `h_187139c7` on four to keep its brain off), on no script's list.
  Take04's m05_a outcasts read a hold bit of 0 all through, take01's m01_a Brutus gets his from his spawn.
  **The demo has no such rule yet: it holds every character the script binds that is in the world, at
  the start (`update`'s restart), until #517.** Each update moves the player's
  clock on by the frame's whole milliseconds (the manager's FUN_00174270 carries the fraction
  over). It runs the events now due, in order (the file's order for equal times), then the paths
  and attachments under way (the engine's running events, by type: 0x24ddc0, FUN_0024ec10; #392's
  "Attachments and objects on paths"). Once its time is **past** `duration` (strictly: 0x24dec8's
  `jbe`) it stops (FUN_00174bd0) and releases the characters it held (FUN_00174e70); a script played
  looped (command 1) laps instead ("Looped scripts" below).
* **In the demo's frame** (play_triggers.rs `run`): the triggers' updates, what they asked of
  the world (spawns, warps, doors), then the cutscenes (`script::step`). An event whose signal
  asks something of the world (a 103 to a spawn- or warp-trigger) ends the pass. `run` does
  what it asked, then the script goes on from its next event, because the game's signals act at
  once. The opening's 119 on tex_1 at 17.106 s holds the Tex its 103 at 17.091 s spawned, in the
  same frame.

## Looped scripts (a script-trigger's command 1: `play_script.rs` `lap`, #443)

* **Who uses it.** 19 of the game's 268 script-trigger entries have `<script command>` 1, on 14 scripts
  in 6 levels: m01_a's `m01_brutus_idle` (5.638 s: Brutus's idle clip, started by the plate that spawns
  him), m05_a's `m05_a_outcast_fire_at_barrel` (5.613 s: the five outcasts aim at the barrels and fire;
  a barrel's DESTROYED sends the data's only command 4, which stops it), and m09's grav-rider, flyer and
  bug paths (`m09_b_bug_path`, 30.051 s: the damage swarm's path, started by FIRST_UPDATE and never
  stopped). The tutorial's are all 0.
* **What the game does** (read from default.xbe, then each step confirmed by take01-take05 of
  `todo/443-looped-scripts`, a tap on the retail game). FUN_00204ec0 sets the engine's loop flag
  (engine+0x56, its vtable +0x50 = 0x24dc60, which is the setter and nothing else) to 1 for command 1 and
  0 for command 0, and asks the player to start. The engine's play (0x24dc80) then goes to state 7
  (looping) instead of 6. Its advance (0x24ddc0) ends a script when its time is **strictly past** its
  length (0x24dec8: `cmp`, `jbe`). With the flag it **stops the engine** (0x24dd40: time 0, the pending
  events rebuilt from the whole list, every running event's end callback, FUN_0024ec90) **and plays it
  again from 0** (0x24dc80) in the same call (0x24ded4); the overshoot is dropped, so **a lap is the
  length plus under one tick** (the takes' `new_time` at the lap: 5639-5677 ms for the 5638 ms script,
  5617-5710 for the 5613, 30059-30079 for the 30051; the laps by the app clock 5.64-5.68, 5.62-5.69 and
  30.06-30.07 s apart). Not looped, the engine ends in state 4 and the player's next update stops it
  (FUN_00174bd0, which releases the holds). **The player never sees a lap**: the restart (command 0 or 1,
  FUN_00174b30) does the start's holds again ("The player", the start: the controlled character, if the
  script names it) and frees the timed list, and the stop (command 4) releases what the script listed; a
  lap does neither, so nobody is held or released and the timed entries (#441: the 111's, 113's and
  115's `ms`) and the player's own clock run on (take01: Brutus's hold bits stay as they were at every
  lap; they came with his spawn, and none of the 14 looped scripts binds a character a player drives, so
  none holds anyone at its start). Only a command 4 ends a loop; a command 0 on a looped script plays it
  once more with the flag clear, and a DISABLE of the trigger stops nothing.
* **What a lap does to the events** (through the end callbacks, 0x1724f0, and the begin handlers): a
  105's walk is cut where the character stands and begins again with the script's; a 113's and a 115's
  target is released and set again by the new lap's events (m05_a's outcasts have no aim target for
  8-68 ms of each lap: the take's watch shows the five at 0 for one poll and back at a barrel); a 104's
  clip begins again at frame 0 (take01 and take02, Brutus: from the second lap on, the pose jumps in one
  frame, the arms in, and drifts back over about a second; none at the first lap); a 111's fire request
  is not let go (m05_a's outcasts shoot through every lap); a path begins again at its start (m09_b's
  swarm: `Bugs_0` and the damage sphere `trigger_damage614` go back to the path's first key) and an
  attachment is taken again.
* **The demo** (`Playing::looped`, set by a command 1 and cleared by a command 0; 2 and 3 leave it):
  `update` tests the end strictly (`now > length`; it was `>=`, which differs only for a time exactly at
  the length: none came in the regressions below) and with the flag calls `lap`, the engine's
  stop and play without the player's: `ends` (the end callbacks, with the 111's fire left alone), the
  time 0, the events begun again from the first, the running paths and attachments dropped where they
  are (and begun again by their events), **no release and no re-hold**. The same call then goes on at
  time 0 (`update(.., resumed)`), so the events at 0 run in the tick of the lap. A command 4 stops it as
  any script's stop does, and, the script having lapped, lets go of the fire of **every** 111, begun in that lap
  or not (the game's stop frees the player's whole timed vector, which holds the earlier laps' entries too:
  m05_a's command 4 130 ms into a lap, before its 111s at 0.25-0.5 s, ends all five outcasts' fire; the
  unit test and the log below). `Playing::laps` counts the laps for the log: `BF_SCRIPT_LOG=1` says "plays
  looped" for a command 1 and "loops (lap N: its time X ms is past its Y ms length)" at each lap.
  `play_script_body.rs` `clip_step` begins a clip that is already the top layer again by **setting its
  time to 0** where it used to fade a second layer in over a second: a pop, but a milder one than the
  takes' ("Not done"). The demo's start holds every bound character, not the game's one (#517, "The
  player"), so a looped script holds all its characters from its start to a command 4, m05_a's outcasts
  among them.
* **Hook.** `BF_SCENERY_HP=<hp>[,<object>...]` ([scenery.md](scenery.md)) sets the hit points of the
  map's breakable objects (all of them, or those named) as take04's memory write did.

## The events

USER_EVENT goes to the controller of the entity it names. Each controller runs its own codes:

| Code | On | What it does | Code |
|---|---|---|---|
| 103 | a trigger (MARKER `trig`) | its signal (the first argument) straight to the trigger's handler, from iD 0, no subject, data -1: the lines, the routers, the spawns, the warps, the letterbox | 0x1772b0 (the controller FUN_00176f70) |
| 101 | a camera, argument 0 | the view cuts to it (FUN_00173270: the view's +0x8c camera, its cut flag +0xc8), and a second value that isn't -1 becomes **the camera's vision mode** (its +0xd8: "A camera's vision mode" below, #783). Only in a mission (the world's +0xbec +0x18, 0x8cd30). With 1 it hands the event to the script's (back), with 2 or 3 it does nothing | 0x1732c0 (FUN_00172f10's controller) |
| 101 | the script, arguments 1-3 | back to the game's camera (FUN_00072f00: +0x8c cleared, the follow camera cut to its place). A second value isn't read (m01_b_vengar's `101, 3, 3, 0`) | 0x1761b0 (table 0x1764b4 / 0x176498) |
| 122 / 123 | the script | the world's cutscene bit on / off (world+0xc50 bit 4, "The cutscene bit") | 0x176227 / 0x176258 |
| 120 | the script | a screen fade (#390, "The screen fade"): `dur=<ms>, type=<n>, color=<0\|1>, r=, g=, b=`; `dur` ms as seconds (0 is one second), `type` 0 from the colour and else to it, `color` 0 black and else the r g b ints. It replaces the app's one fade at once, with no blend, and is drawn over the HUD, the title card and the letterbox's bars | 0x1761e5 (calls FUN_00069780; the draw is FUN_000694f0) |
| 119 | a character | the cutscene flags: with v0 or v9 set it joins the script's list (FUN_00174dc0), released at the end; then v0 without v1, or v9 without v10, hold it (FUN_00129470), else v0 with v1 hand it to the script's movement (FUN_001294a0); and apart from those, v9 with v10 release it (FUN_001294c0), last (0x17214b-0x17218e). All of the tutorial's 119s are `1,0,0,0,0,0,1,0,0,1,0,0`: hold. A hold on a character whose 105 walk is under way **cuts the walk where it stands** (FUN_00129530 switches the brain off, which moves nothing; #500, `script_walk::cut`), a hand-over (v0 with v1) doesn't | 0x17206d (fields FUN_001753f0 case 0x77) |
| 105 | a character | hand it to the script's movement (FUN_001294a0) and send it to the world points listed after the `:`, which FUN_000182c0 copies into its brain's route (no search; the brain's mode 7, FUN_00036010 walks it; FUN_00171710 keeps the arrival's callback), **in the move mode its second value gives** (FUN_000182c0 keeps it at brain+0x460, which the AI's move FUN_0004d970 takes as its mode 0: 2 a walk, 3 a run, 4 a dash; 41 of the game's 60 105s are a 3, #391: "Clips, looks and the end of a script"). Since #337 the demo walks it as the game does (`play_script_walk.rs`, [nav/script-walks.md](nav/script-walks.md)): the squad's and the enemies' route walk on the event's points at that pace, from the pace record's stand (0.3 s, then a 1.0 s walk), the avoidance's character stage on for a third value of 1, a walk's last 3.2 m slowed to a walk, the arrival within 2.0 m of the last point (a point's own radius when it has one) and the AI update's stuck rule (2 s without coming closer: FUN_000426b0) in place of the old guesses. A walk ends when it arrives, or where the character stands when the script stops (the end pass) | 0x171f7a |
| 104 | a character | a clip by name on its model, once or looped, eased in over the first real, at the second real's rate ("Clips, looks and the end of a script", `script_body::clip_step`, #391) | 0x1721ca |
| 113 / 115 | a character | its look target (113) or aim target (115) is the event's second entity, until the script stops or another event replaces it: the head turns toward the look point, the held gun is aimed at the aim point (#391) | 0x171e2d / 0x171eeb |
| 111 | a character | both guns' fire request held: it fires at its aim point until the script stops (#391; unfilmed) | 0x17230c |
| 100 | a character | a command to its command handler (vtable +0x15c, 0x122040), the event's first value with 0 (#281, `command_100`). The scripts send three: CT_TOGGLE_WEAPON (9, eleven times) switches to its other gun, as Y does (play.rs `toggle_weapon`; silent for an AI member, as the switch sounds are the HUD weapon panel's, FUN_000cbec0, played only for a character a player slot controls, FUN_000bb220: the openings play their own `trigger_sound_weapon_select` / `_deselect`; the controlled character's is heard, #282); CT_RELOAD_WEAPON (17, five), with a gun in hand (none between a switch's put-away and its draw) and none in the second hand, takes a round out of a clip that isn't empty and reloads it (0x122069), so a full clip takes one round from the reserve; CT_TOGGLE_CROUCH (15, four) is logged, not run (below). That's how a fresh start's guns come: e34's opening switches Flint (13.06 s) and Tex (17.98 s, the LZR-50), e40's Hawk, Tex and Brutus (7.2-8.0 s), e05's Hawk (9.86 s: from her placement's Confed LZR-10 to the L-Shot-50 the takes show her with, #470) and reloads Flint's and Tex's (11mm 40 -> 39, Sonic 200 -> 199), as xemu read them after it (#196 notes) | 0x1722cc |

* **START_PATH_ANIMATION** moves its first entity (a camera, a level object, a trigger) along its
  second (a path) over its `duration` (the event class at vtable 0x392520: FUN_00275180 builds it,
  0x275290 updates it each frame). See "Cameras and paths", and for what isn't a camera (#392),
  "Attachments and objects on paths".
* **ATTACH_ENTITY** has its first entity ride its second (the event class at vtable 0x3926c8: its
  begin 0x2768d0, its update 0x276a40 each frame): "Attachments and objects on paths" (#392).
* **A character not in the world gets nothing.** Its entity isn't bound, so its events reach no
  controller. The V-squad's 105s at 0.259 s name the two marines its 103s spawn at 7.57 and
  7.87 s, and do nothing. Each spawn-trigger gives its copy's AI the 105's own point
  (`h_131de144`: trigger_spawn64 wpoint1380, trigger_spawn76 wpoint1006, 0.5 and 0.9 m from
  their pads) as its home, but nothing sends them there: take11's watch log has the two on their
  spawn points to 0.1 m until Tex moves off, then following him (#227, [brain.md](brain.md),
  "The Confed marines").
* **Not run** (logged, #232): codes 110 (another script by name) and 114 (a pad rumble: #232's
  takes found it is not a camera shake; it waits for the pad, #149). The tutorial uses neither.
  ATTACH_ENTITY runs since #392 ("Attachments and objects on paths"). Codes 104, 111, 113 and 115 run
  since #391 ("Clips, looks and the end of a script"). Code 120, the screen fade, runs since #390 ("The
  screen fade"). Code 100 runs since #281 (above), but for its CT_TOGGLE_CROUCH (15: 0x12247b asks
  for the crouch motion, standing up after FUN_0012b440's clearance when crouched): the demo's
  squad AI sets the crouch every frame for a member the script doesn't hold, so the toggle can't
  hold. e34's Hawk isn't held at her first (16.39 s: her copy comes after the script's start, so
  its start doesn't hold her); her second (20.69 s) comes during her 105 walk, and run, it
  crouched her for the opening's last 2.4 s. Of 119's other fields (v2 and v7 the character's FUN_001268b0, v6 an entity flag, v8,
  v11 its brain reset) none is run; the tutorial sets only v6.

## Cameras and paths

* **A CAMERA entity is the level's camera-object of that name** (`level::LevelCamera`, attribute
  handler 0x6cb90), looking down its transform's -z, not the script's own copy. Its h_1435f288
  is the horizontal half angle in degrees: the handler passes twice it to FUN_0006e450, which
  takes the whole angle, and the aspect is forced to 4:3 (0x6ba30). h_19bc8fdf and h_125978e4
  are near and far. The tutorial's angles across are:
  * 90: wall gate, lava, mine lesson, sniper, V-squad, ending;
  * 80: the opening's start area;
  * 70: behind Tex, first patrol;
  * 60: grenade lesson, second patrol.
  The scripts' own `cameraprops` (fovh 36.87 on all of them) aren't what shows.
* **The view** while a cutscene camera is shown is that camera's transform, with the vertical
  angle that the horizontal one gives on a 4:3 screen. Back to the game's camera, the follow
  camera snaps to its place behind the player (the cut flag), with no ease in.
* **A camera's vision mode** (#783). The world draw takes the vision mode from the camera it
  draws (FUN_000e81e0: the draw's camera +0x8c, then its +0xd8, 0xe81f2-0xe81f8). The follow
  camera's is the controlled character's (Brutus's Vengar on writes 2 to it, 0x13c03b; the
  OrgSen's put-on 1). A level camera has its own, 0 unless a 101 cut gives it one: the cut's
  second value, unless -1, is written to the camera (FUN_00173270, 0x1732ab; the parser reads
  it for `101, 3, a, b`, FUN_001753f0 case 0x65, and the record holds -1 without it,
  FUN_00173630), and the camera keeps it. Of the game's 203 101s only one gives a mode:
  m01_b_vengar's cut to camera_8 at 0.342 s (`101, 3, 0, 2`; 136 cuts are `0, -1`, 45 `3, -1`, 20
  `2, -1` and the script's own `3, 0`). So m01_b's opening, Brutus's roar, is drawn in the Vengar
  view ([skills/brutuss-spirit-of-vengar.md](skills/brutuss-spirit-of-vengar.md)): the vision
  lights, the world pass, and every living character a bright heat figure (FUN_000a8610 asks
  friend or foe only under the follow camera, so Tex and Brutus are both bright), until the
  hand-back at 12.727 s brings back the game's camera and Tex's mode 0. Neither cut fades (they
  call no colour fade; Vengar's red fade, FUN_000c6980, is his skill's on and off), and Brutus's
  skill stays off (no stamina drain, no regeneration). The converse holds too: a cutscene
  camera with no mode draws the normal view while the controlled character's Vengar or OrgSen is
  on, and his comes back with the game's camera. `Cutscenes::camera_mode` gives the shown
  camera's mode, play_vengar.rs `view_state` puts it in place of the character's (not in the map
  editor's edit mode, whose camera is its own; BF_SCRIPT_CAM's cameras move the picture only), and
  `BF_SCRIPT_LOG` prints the mode with the cut. The end screen's camera (FUN_001092e0) writes no
  mode: it draws its own, which is 0 unless a cut gave it one. Depth of field is skipped by the
  drawn view's mode too (play_dof.rs, 0xe877f).
* **The listener.** While a cutscene camera is shown, the sound listener is at that camera
  (FUN_00178c10: a camera that follows no character puts the listener at the camera and leaves
  the indoor flag as it was; play_sound_triggers.rs `listener`, `Cutscenes::camera_at`). The
  opening's lava shot hears the east pit's bursts at 13-29 m. From Tex's spawn they're over
  100 m off and silent.
* **A path** is a level path-object (`level::LevelPath`, handler 0x16cca0): keys of a time (s)
  and a transform in the path's own frame. A START_PATH_ANIMATION's share of the path now is
  `start_percent + elapsed / duration x (stop_percent - start_percent)`, or 1 when the two are
  equal (0x275630). With POSITION its target goes to the path's point at that share, plus
  `offset`, in the path's frame:
  * **By a share of its length** (no `event_flags`): the path is a Catmull-Rom spline through
    its keys' positions (CV_CRSplinePath h_f28ddde7, FUN_0028c430; uniform CR, FUN_0028b860).
    A made-up end point sits before the first key and after the last: the curve through the end
    segment, each end doubled, at 0.1 (0.9 at the far end), mirrored about the key. That puts it
    0.064 of the end segment out. Each segment is cut into 16 chords (FUN_0028c750), and the
    point at a share of the length is that far along them (0x28d2e0 -> FUN_0028d480).
  * **By the keys' own times** (`event_flags` not 0, the path controller's +0x8c, FUN_001765a0):
    the keyed spline FUN_0016c190 builds, with the ends mirrored (P0 - (P1 - P0)). It is
    Catmull-Rom between the two keys the elapsed time falls between (FUN_0016c4d0,
    FUN_0016b5c0). The opening's start-area shot (path0) is one.
  * **ORIENTATION**: the keys' rotations by their times (ms, truncated as 0x16ce20 reads them),
    slerped between the two either side (FUN_0016f080), the end keys outside them. By a share,
    the time is share x (the last key's time - the first's) (0x16cbf0, FUN_00170f00).
  * **USE_SCRIPT_DURATION** runs it to the script's end; otherwise it ends at its `duration`,
    at its last point.

## The letterbox

* **The view's bars** (the view manager world+0xbf0: its amount +0x78, target +0x7c, time left
  +0x80): FUN_00073460 brings them in toward 1 over its time x (1 - the amount), FUN_000734b0
  out toward 0 over its time x the amount, each time clamped to 0-10 s. The step (0x733ee) is
  linear and lands once the time left is under the frame's. At full they cover 145.83 / 1000
  of the screen's height at the top and at the bottom (FUN_00073110 crops the 3D view's
  viewport by that: 69 lines at the top and 70 at the bottom at full, as it truncates amount x
  145.833 to 145 thousandths and then 480 x 145 x 0.001 = 69.6 to 69, while the bottom 480 x
  0.855 = 410.4 gives 410). Take03's frames at 26.0 and 26.8 s have the same picture
  under the bars and without them, so the demo draws two black bars over the full view.
* **The letterbox-trigger** (handler 0x207480): OPERATE brings them in over its `show-duration`,
  STOP takes them out over its `hide-duration` (0.5 s each where the data has none: the
  constructor's, 0x207599; the parser FUN_00207410). Its other call, the world's +0xbec +0x54 / +0x58,
  is the co-op join, not the HUD. The tutorial's seven: trigger_letterbox14 (the opening: in at
  once, out over 0.5 s), the patrol's, the lessons', the V-squad's (0.5 s each way) and the
  ending's (in at once). Every one is driven by its script's 103s.
* **The HUD fades with the bars** (`play_hud_fade.rs`, #380; before it the demo cut the HUD at
  0.25 of full, a fit). The HUD's update FUN_000b8e30 sets its alpha every frame to
  **clamp(1 - 2 x the bars' amount, 0, 1)** and every top-level widget's draw takes it
  (FUN_000bb170): whole with the bars out, fading as they come in, gone at half bars and back as
  they go. The takes agree, measured per frame (the HUD's strength over the world, the bars'
  amount from the picture's first row): take03's bars going out (video 28.7 to 29.3 s, 60 fps):
  0.14 / 0.27 / 0.39 / 0.54 / 0.66 / 0.79 / 0.92 at bars 0.42 / 0.35 / 0.29 / 0.21 / 0.16 / 0.08 /
  0.02 against the game's 0.17 / 0.30 / 0.42 / 0.57 / 0.69 / 0.84 / 0.96, and take09's coming in
  (the health bar's redness against its whole): 0.87 / 0.75 / 0.60 / 0.45 / 0.34 / 0.21 / 0.02 at
  bars 0.05 / 0.13 / 0.19 / 0.25 / 0.33 / 0.39 / 0.46 against 0.90 / 0.75 / 0.61 / 0.50 / 0.34 /
  0.22 / 0.09: the alpha is linear in the stored values the console blends (the earlier notes'
  "no HUD at 26.3 s with the bars at 0.37, a faint one at 26.4 s (0.17), half there at 39.95 s
  (0.14)" are this, in the watch clock's times). Take15 has it hidden through show_patrol_2,
  which has no 122 / 123, so it follows the bars and not the cutscene bit.
  * **How it is drawn.** Bevy's UI has no group opacity and the HUD's parts set their own colours
    each frame, so the alpha is applied to what the UI hands the renderer: an ExtractSchedule
    system multiplies the alpha of the extracted quads and glyph runs (`ExtractedUiNodes`) of
    every node under a `HudRoot` (the HUD, the item box, the Squad Command menu, the hint lines,
    the special-use ring, the cash display's popups)
    by `HudFade::drawn`. That is the game's multiply too, widget draw by draw. The scope's frame
    and Flint's overlay (their own pass, in the console's stored values) take the alpha as it is.
    The mission title card isn't a `HudRoot` and is untouched (FUN_000bb170 exempts it).
  * **The power** (`BLEND_POWER`, a fit): the demo blends in linear light, so the multiplier is the
    alpha to a power. The 2.2 the other HUD fades use left it far too faint (the stored-value
    strength 0.14 / 0.43 / 0.80 at the game's 0.33 / 0.60 / 0.87 on the health bar, the radar
    0.22 / 0.53 / 0.85); 1.0 too strong (0.37-0.44 / 0.65-0.71 / 0.89-0.91); **1.4** gives the
    health bar 0.32 / 0.60 / 0.87 and the radar, the ammo panel and the item box 0.39-0.42 /
    0.64-0.68 / 0.88-0.90, within 0.09 of the game's on every part (measured through the 15 fps
    frames of a full opening, the picture's top row at 35 / 21 / 7 of 105 lines). The tester's
    own measure against take03, the demo over the take: ammo up to +0.14 at bars 0.2, item box
    +0.11, radar +0.10, health bar +0.06. The parts differ because **no single power is right**:
    2.2 is exact for a layer over black, but over a lit picture the power that reproduces the
    console's stored-value blend is lower and depends on the backdrop (a layer of stored 0.9 over
    a picture of 0.45 at the game's alpha 0.33 comes out at an effective stored alpha of 0.13 with
    2.2, 0.29 with 1.4 and 0.43 with 1.0, the console's being 0.33). The real fix is blending the UI
    in the console's stored values, a follow-up (the same issue as the lamps', #379).
  * **The bars' height.** The bars are the black the cropped 3D viewport leaves
    (FUN_00073110): at full 69 lines of 480 at the top and 70 at the bottom (`bar_lines`: both
    truncations), 103 and 106 rows of take03's 720, where the demo drew 105 each before #380.

## The screen fade (code 120: `play_script.rs` `ScriptFade`, `play_mission.rs` `script_fades`, #390)

A script's 120 is the game's one screen fade, the call the level's start makes too (#266,
[mission.md](mission.md) "A level's start"; the machinery is `Fade::start_colour`). Read from the
code and checked against take01 (e34), take03 (m09_x, m09_b) and take04 (M09_B_Whiteout) of
`todo/232-campaign-cutscenes/`, whose gdb tap logged every call.

* **The call.** The script controller's case (0x1761e5) hands FUN_00069780 the event's `type`
  (ECX: 0 fades from the colour, anything else to it), a pointer to its r g b ints, or to three
  zeros when `color` is 0 (black), and `dur` ms x 0.001 as a float (0x176770). FUN_001753f0's case
  0x78 reads `dur=%d, type=%d, color=%d, r=%d, g=%d, b=%d`. A time under 1.19e-7, so `dur=0`, is
  one second (the rate 1.0).
* **One slot, no blend.** The app has a single fade (app+0xf0 to +0x108: on, way, colour, rate,
  start). The call overwrites it, so a new fade replaces the one under way at once and starts at
  its own k = 0. take01: the level's 1.0 s and e34_startup's 2.0 s calls are both at clk 0 and
  the fade then reads rate 0.5; take03: m09_b_startup's `dur=0` black one (clk 77200) replaces
  its red one (clk 76214) at k = 0.986, and the first frame after the cut is pure black, none of
  the red left; take04: the white-out's second half (clk 75395) replaces its first (74926) at 469
  of its 500 ms. Nothing queues.
* **The draw** (FUN_000694f0, each frame): k = (the app clock - its start) x its rate, at most 1.
  A fade to the colour then **stays** at alpha 255, the colour whole, until another starts; a
  fade from it turns itself off at 1. The quad's alpha is
  int(k x 255), or of 1 - k from the colour, and none is drawn at 0. The quad is the whole frame in
  the colour (the ints `& 0xff`), blended over the picture's own values, source alpha over its
  inverse, so each channel is `(1 - a) v + a c` in the console's stored (gamma) values: linear in k
  for black, white and red alike. It is cancelled when the session isn't in play (the map ends).
* **Where it draws.** The session's draw (0x7c580, vtable +0x14) calls it right after the world's
  render (the views FUN_00072e40, then the HUD's draw FUN_000b8c30 on world+0xbe4: the widgets,
  the mission title card among them) and before the menu system's draw. So it is **over the HUD,
  the title card and the letterbox's bars** (the black the cropped 3D viewport leaves) and under
  the objectives menu, the tutorial panels, the end screen and the status line. take04's white-out
  washes the health bar, the ammo and the title card with the world, take03's red fade the bars.
* **When it starts.** The app's frame is the update (FUN_00068d20: the clock steps, then the
  scripts' events run) and then the draw (FUN_00069390, which calls 0x7c580) on that clock, so a fade
  an event starts is drawn in that very frame at k = 0 (a fade to the colour not at all, one from it
  whole) and in the next at one frame's k.
* **The twenty uses** (all on their script's own entity; `ScriptFade`'s doc has them): black
  from at a script's start, 1.0 s (E01_Startup, e13_ending2, e13_farcast_out, e23_startup, m09_x_intro,
  m09_b_startup at 0.008 s), 2.0 s (e13_intro, e34_startup, m07_a_start: its `color=1` with r g b 0 is
  black), 1.505 s (e16_startup); m09_b_startup's 1.0 s to red 191 0 0 at 11.0 s and its `dur=0` (one
  second) from black at 12.0 s; M09_B_Whiteout's 0.5 s to white and 0.5 s from it; m14_c_shield_away's
  2.0 s to white and from it; m14_d_kill_HL's 1.0 s to white at 10.0 s; m03_kingman_intro's 0.25 s to
  black at 10.75 s and from it at 11.0 s; m05_c_ship_destruction's 0.25 s to white at 14.688 s.
* **In the demo.** `event` turns a 120 on the script's own entity (MARKER `script`, as the 122 / 123)
  into a `ScriptFade` (colour, way, seconds) on `Cutscenes::fades`. The system `script_fades`
  (play_mission.rs) starts each through `Fade::start_script`, which is `Fade::start_colour`, the
  call the level's start makes, drawn in its first frame at k = 0 as above: in the order they came,
  so the last of a frame's is the one under way, the single slot. The fade runs on the game's
  clock (`frame_dt`: the capture's steps, standing still under a pause), outlives its script and is
  the same UI node as every fade, at `FADE_Z` 15: over the HUD (3 and under), the title card (4)
  and the bars (10), under the panels (20), the end screen (25) and the status line (200).
  * **The level's start fade is replaced, begun or not.** A script's events at 0 run behind the
    LOADING cover with the game's clock held, so e34's 2.0 s fade (E01's, e13's, e23's, m07_a's)
    is the only one, run from the cover's going (`waiting` is off: the level's 1.0 s never
    begins), its first frame in sight whole black (k = 0: the flag that skips the first step
    waits for a frame the clock runs) and the next one frame's k; the game's first drawn frame
    is black too. m09_b_startup's, at 0.008 s, comes a frame after the cover and restarts the level's
    one under way, as take03's two FADE hits do (clk 65194, then 65294). m09_x_intro's `dur=1000` is
    the level's own 1.0 s, one step later: the first frame in sight is black (k = 0; the level's own
    fade is one step in at its first frame) and the ramp is the level's from the 15th captured
    frame on, pixel for pixel.
  * **The order within a frame is the world update's.** FUN_000d9a20 runs the script manager
    (FUN_00174270: the events) and then the end step (FUN_000e0410: the mission's end, a 0.5 s fade
    to black), so `script_fades` runs after the triggers' frame and before the mission flow's
    `frame`. m14_d_kill_HL's level-over 103 and its white 120 are both at 10.0 s: the 103 makes the
    mission over (the mode's +0x14), the white starts, and the end step in the same update starts
    its black over it. The white never shows: the picture darkens over 0.5 s and the end screen
    opens. This is the code's order, not a take's (none has m14_d). m05_c_ship_destruction's
    white (14.688 s, 0.25 s) is cut at 0.94 of its way by its level-over 103 at 14.922 s, a zone
    end whose trigger starts a 0.5 s fade to black of its own (0x207fe0): the same replace, seen as
    the white dropping to black.
  * **`BF_NO_FADE=1`** leaves out the scripts' 120s as well as the level's start fade, so a
    capture shows the picture as it was before the fades (and is the reference the ramps below
    are measured against).
* **How well the blend matches.** The timing is the game's: each fade is linear in the clock, the
  cuts are cuts, and the peak of a white-out is a whole white frame. The blend of a colour isn't
  exact: the demo blends in linear light with one alpha, the game in stored values per channel, so
  the demo fits (`GREY`, `GREY_COLOUR`, `quad_colour`, [mission.md](mission.md)). m09_b_startup's
  red fade over the letterbox, measured on the demo's own frames against the game's blend `(1 - a) v + a c`
  of the same frames without the fade (mean over the bars' rows and over the rest, of 255):
  * the **bars** (29 % of the frame, black pixels: the game's R is 191 a, G and B 0): G and B are
    exact; R is early, the bars' 27 / 43 / 56 / 69 / 81 / 93 / 104 / 115 / 126 / 137 / 148 / 159 /
    170 / 181 at k 1/15 to 14/15 against 12.7 / 25.5 / 38 / 51 / 64 / 76 / 89 / 102 / 115 / 127 / 140 /
    153 / 166 / 178, by up to +18 at k 0.13-0.27 and +3 at 0.93;
  * the **rest of the frame** (the world, the HUD, the title card): R is late, by up to -22 on the mean
    at k 0.27-0.33 (-9 at k 1/15, -7 at 0.67, -1 at 0.8), G and B off by up to 3.7 (G down to -3.6, B to
    -3.1) on the mean and 25 on a single bright pixel (the card's ink);
  * so the red comes into the bars faster than into the world, where the game's frame goes red as
    one, and the whole-frame mean of R lags by up to 10. One alpha can't serve R (toward 191) and
    G and B (toward 0) in linear light; `quad_colour` serves G and B (black's alpha, exact for a
    picture value of `GREY`) and fits R at `GREY_COLOUR`, the value #266 fitted on whole frames of
    the tutorial's and m01_a's openings. An exact blend needs the stored values (blending the
    UI in them is the follow-up of #379: a pass over the whole frame, which must still leave the
    panels, the end screen and the status line above it); until then the letterbox's bars alone
    could take the exact `a c` (they are pure black in the game too), at the price of the
    whole-frame mean lagging more, if the red ever needs tightening.
  * The other fades on the same comparison, by the frame's mean luma L against the unfaded frame's
    L0. **Black** (the level's and every script's black-from): e34's 2.0 s fade-in has L / L0 at
    0.000 / 0.036 / 0.155 / 0.313 / 0.480 / 0.651 / 0.824 / 0.965 / 1.000 at k 0 / 0.033 / 0.167 /
    0.333 / 0.5 / 0.667 / 0.833 / 0.967 / 1.0 (the first captured frame whole black; up to 0.023
    under the line, and the same at 60 captured frames a second); the dark m09_b chamber's 1.0 s from black at 12.0 s up to 0.059 under it (0.154 at k
    0.2, 0.343 at 0.4, 0.548 at 0.6, 0.773 at 0.8), the fit's known weakness on a dark picture
    (mission.md). **White** (M09_B_Whiteout at 7 s of m09_b, the HUD up): (L - L0) / (255 - L0) is
    0.158 / 0.281 / 0.410 / 0.536 / 0.670 / 0.806 up against the line's 0.133 / 0.267 / 0.4 / 0.533 /
    0.667 / 0.8 (up to +0.025), then **255 everywhere** (the peak, the second fade's first frame, one
    frame at 60 a second too), then 0.867 / 0.735 / 0.605 / 0.472 / 0.348 / 0.219 / 0.088 down against
    0.867 / 0.733 / 0.6 / 0.467 / 0.333 / 0.2 / 0.067 (up to +0.02). That is the frame's mean; the letterbox bars alone (pure black, 29% of
    the frame) run ahead of the game's 255 k by up to +20 levels (about +0.08) early in each ramp, where
    take04's bars follow 255 k to within 3 (#390's tester; the same linear-light fit as the red's bars,
    fixed by the stored-value blend of #379). take04's rise and fall (the
    mean luma of its unique frames, 0.15 at 19.80 s to 0.99 at 20.23 s, 0.79 at 20.40 s to 0.0 at
    20.77 s) run at 1.9 and 2.1 k per video second: 0.5 s each, the guest's clock at 0.92-0.96 of
    the video's, the recorder's frames uneven.

Hooks: `BF_SCRIPT_LOG=1` prints each 120 as it runs (`120: a fade from [0, 0, 0] over 2 s`),
`BF_MISSION_LOG=1` each start (`script fade at 0.00 s: from [0, 0, 0] over 2 s, replacing the level's
start fade (not begun)`), `BF_NO_FADE=1` leaves them out, and `BF_TEST_FADE` (mission.md) starts
the same fades without a script.

## Clips, looks and the end of a script (`play_script_body.rs`, #391)

Part B of #232: the four codes that act on a character's body, and what the engine does to every
running event as a script stops. Read from the COMPOUND controller's handler 0x171cd0 and its
end callback 0x1724f0 (the analyst's answers, `todo/232-campaign-cutscenes/answers.md` §2-§4, then
re-read here), checked against take01 (e34) and take02 (m01_a). Each code's handler hands the
character a state (`Player::body`, `script_body::Body`); the character's own step plays it.

* **104, a clip** (`104, 5, k, <clip>, rate1, rate2, int5, ms, int7, blend, f9, flag`; parser
  FUN_001753f0 case 0x68, `%d, <%[^>]>, %f, %f, %d, %d, %d, %f, %f, %d`). The handler (0x1721ca)
  fills FUN_000ce0e0's request block from the record and attaches the model's clip of that name
  (FUN_001171d0 -> FUN_0023d240 -> FUN_00234190) as the blink does (faces.md "The blink": the same
  block, whose fields that settled). What each field is, by where the block goes:
  * `rate1` (the first real, block +0x10; 1.0 in all 20 uses) is the **ease**: the nodes move from the
    pose they had to the clip's over this many seconds (the node controller 0x2536f0 makes a
    transition source with it, 0x280330 weights it by w x w x (3 - 2 w): a smoothstep). The earlier
    notes' "rate1" and "which is the rate" are settled: it is not a rate;
  * `rate2` (block +8, the player's +0x28; 1.0 but 0.5 on m01_a's feral and 0.38 and 0.17 in
    m01_b_vengar's two) is the clip's **play rate**: the player's step FUN_00233f80 advances the
    clip's time by dt x +0x28 (0x233f96-0x233fab; FUN_000ce0e0 defaults it to 1.0 and the blink
    sets it to 1.0 beside its 0.1 s ease). The feral's half speed is unfilmed;
  * `int5` (before `ms`) picks the **mode** (FUN_00172400: 0 and 3 the hash 0xf9d40e62, 1 and 4
    0xef2532de, 2 and 5 0x0ea20ad9, 3-5 set a flag bit; the player's +0x34), which the player's end
    handling FUN_00233d40 acts on when the time passes the clip's length: 0xf9d40e62 **plays once**
    (the time stays at the length, the model is told, the player ends), 0xef2532de **loops** (the clip
    is attached again at the overshoot, mod its length), 0x0ea20ad9 **ping-pongs** (the same, with the
    rate's sign flipped each cycle); the flag bit plays the clip backwards, its time measured from the
    length (FUN_00233f80). The data has 0 and 1 (m02b-raise-bridge's `Sc_w1_alert` for 20 s and
    e13_intro's idles run their `ms` past the clip's length with 1); the hashes' names aren't in the
    names list, and 2-5 aren't played (they would be once);
  * `f9` (block +0x18, the player's +0x2c) is the clip's weight over the transition, 1.0 in the data
    (not applied); `blend` (block +0x14), `int7` (a byte that calls FUN_000120d0) and `k` (the
    script player's pause, 0 in the data) aren't read by the attach; `flag` makes the request kind
    0xf4e18a7c (not read: e13_intro's, m05_b_intro's and m01_brutus_idle's);
  * `ms` is the record's duration and **never an end**: the parser gives every USER_EVENT
    USE_SCRIPT_DURATION, the end callback does nothing for 104. The clip runs its own length
    (e34's Brutus `Sc_w1_idle_cautious` 11.633 s = the 11633, m01_a's Tex 10.033 s, the feral's
    `Sc_w1_idle_general` 9.967 s: in these the ms is the clip's length at rate 1; e13_intro's
    looping idles have it longer or shorter).
  The demo plays the clip as a layer of the character's own crossfade stack (play.rs `step_player`,
  `Scripted` with an `ease`): in place (its root moves nothing), faded in over `rate1` s with the
  smoothstep, at `rate2`, from its start; it ends at its length (a loop doesn't) to the gait's clip
  again, and **is dropped when the character's motion changes** (the stick or an action: a 105 that
  starts, a jump, a crouch), the motion system's next request replacing what the nodes play, a
  reading, not read: e34's Brutus loses his at his own 105 (17.99 s) and m01_a's Tex his at his
  (13.52 s). A clip the model doesn't have is skipped (logged); one for a character not in the world
  does nothing (m01_a's 104 at 2.629 s on Tex, before his spawn at 6.543 s, got no hit in take02).
* **113 and 115, a look and an aim** (`113, 2, ms, <part>, <bone>`: the two names `<null>` in all
  eight uses; case 0x71 / 0x73). The handler (0x171e2d / 0x171eeb) takes the second entity's object
  (FUN_000de9f0) and calls FUN_001200d0 / FUN_001201b0: the character's **look target** (char+0x64c)
  / **aim target** (+0x684) is that object, with a point offset kept (+0x654..: for a character, its
  head's place less its position as it is then, so the point follows its position but not its head's
  motion; for any other object, such as m01_a's `fo_barrel_3`, none). An entity not in the world is no
  object and the call only clears the old target. **The target stays until the script stops (the end
  callback) or another event replaces it: the `ms` is not honoured** (take02's 3 / 8 / 1 s are the
  authoring's lengths). Each update FUN_0011fd90 makes the look point: the target's position plus the
  offset, and if its direction from the head makes a dot product with the facing under -0.55 (more
  than ~123 degrees behind the face) the point is put **3 m straight ahead** instead; the point goes
  where the reticle puts a player's (char+0x674), and the head's aim controller (the motion set's
  `<aim h_07e97698="3">`: bones Bip01 Neck (Brutus's Neck1) to Bip01 Head, set-orientation, damping
  0.5; slots 0 and 2 are the arms') turns the head to it. The aim target feeds the guns' aim point the same way
  (FUN_0011f840, 0x11d093).
  * **In the demo** (`resolve`, `apply_look`): a character target is its position plus the stored
    offset each frame, a level object its place; the bones of the head's `<aim>` record (`Aim`, read
    from the type's motion set: Neck to Head for Tex, Flint and Hawk, Neck1 to Head for Brutus) turn
    (from the pose's own head direction to the point, `locomotion::turn`) at the record's damping, read as the
    share of the remaining turn taken each game frame (1/30 s: a **guess**; the take has Tex's head in
    its pose within 0.5 s, the demo's 75 % of the turn in 0.07 s and all of it in 0.5 s), inside a
    neck's range (75 degrees across, 45 up, 50 down: a **guess**, the skeleton's limits aren't read),
    and eases back to the animation's head when the target is released. The body's facing is not
    touched. 115 aims the held character's gun at the point (`ai_target`) and raises it.
  * **m01_a's three 113s.** Tex stands at direction_point4 (82.4, 130.1, -93.0, its facing +z) when the
    first (3 s, 19.134 s) names `fo_barrel_3` (91.7, 129.8, -105.8), 15.9 m off and 126 to 142 degrees
    behind his face (the demo faces his last step, 16 degrees off the point's +z): the point is put
    3 m ahead, so the gaze is **level and fixed** until 27.408 s (the 113 at the colonist), not
    turned 12 degrees down to the barrel as the first reading had it. From the camera that rides him
    (0.9 m in front, 0.8 m over his origin, looking back level) a level gaze reads as up, as take02's
    v 29.6-31.6 face does. The second and third (the colonist, 8 s and 1 s) turn it to the
    colonist's head (0.5 m up).
* **111, fire** (`111, 4, 1, 15000`: the first value is read, the second is the ms). With the first
  set (0x17230c; 0x172494, a method of the controller's second interface, does the same for code
  111, no caller found) both guns' fire request (weapon+0x224 bit 2, which CT_FIRE_WEAPON's 0x122630 and
  the AI's FUN_000409e0 set) is set, and the weapon update (FUN_0022efe0) runs the fire loop
  (FUN_0022f2a0, which also wants the trigger bit, +0x224 bit 1, that FUN_0011e000 sets while the
  character may aim) on it. **The request lives one weapon update** (FUN_0022f770 clears it after the
  loop; the update clears it at once while the cutscene bit is set, 0x22f003), so a fire held for the
  event's length takes it set again every tick, which 0x172494 does for a running 111 if it is called
  each tick (inferred: its caller isn't found; a 111 that set it once would fire one round or burst).
  Nothing ends it but the event's: the character fires at its aim point until the script stops,
  and then the demo's AI takes the gun. m05_a_outcast_fire_at_barrel (the only user, with the
  five 115s) is unfilmed. It has no 122, so the cutscene bit is down and the guns fire; a 111 in a
  script that also set the bit would fire nothing (the weapon update's first branch, 0x22efe6), and
  the demo's `held_step` drops the request under the bit the same way.
* **The end of a script** (`end_pass`, FUN_00174bd0 -> the engine's stop -> each event's end
  callback, 0x1724f0, **in the event list's order**: time order, the file's among equal times, which
  is the file's own, `Script::parse` sorting the events by time and all 179 files being written in
  time order; and before the held characters are released). The tap
  called it "the MARKER executor" and saw "the 100 / 104 / 105 events run again": it is not that; it
  is the end of every running USER_EVENT, which is every one of them (no `duration` key: the parser
  sets USE_SCRIPT_DURATION), so a burst at the stop. What it does by code (the byte table 0x1725b4):
  **105** ends the scripted walk (FUN_00018330: the brain back to its earlier state, and, if that was
  the default, a request for the idle motion, MT_IDLE 0x13): a character whose walk hasn't arrived
  **is cut where it stands**, not snapped to its last point; **113** and **115** release their targets
  (FUN_0008f6a0); the others (100, 104, 111, 119, 121) do nothing. Nothing is run again. The same
  callback runs when a walk **arrives** (take01's hits at clk 21796, 22463 and 23092, each with the
  walker's position frozen from then on): play_script_walk.rs `arrived` ends a walk there (since #337; before it `held_step` did). So the end of e34 places
  nobody: Tex had arrived 36 ms before the stop, which is why he stands at his point from take01's
  v 31.95; his absence from the picture for 0.45 s after the cut back (v 31.5-31.9) isn't the
  script's. The demo's only change is the unfinished walk: before, a squad member's walk went on
  after the release (Flint, warped 19 m off before his walk, kept walking at 1.75 m/s to his point,
  the follow taking him only there); now he is cut where the stop finds him and the AI takes over at
  once (the gait log: walking at 23.00 s, then back-stepping and running at 6.3 m/s to Tex).
* **105's move mode** (found here, not in the ticket). The second value of a 105 is the brain's
  move mode (FUN_000182c0 -> brain+0x460 -> FUN_0004d970's mode 0): 2 walks, 3 runs, 4 dashes. 41 of the
  60 105s are 3s (the e-missions' openings, m09's, m01_a's feral), 14 are 2s (e34's four, m01_a's Tex), 3
  are 4s (m03_a_end). The demo's walkers walked at one pace; #391 had them go at it. m09_x_intro is the
  check: the four 105s run 27.7 / 30.8 / 28.4 / 31.9 m, and **arrived** (#391's straight walk) at 6.00 / 8.07 / 9.00 /
  9.73 s, within half a second of the 119s that hold them at 6.5 / 8.0 / 9.5 / 10.0 s (a walk covered two
  fifths of it by then, which the spec read as "the holds stop each walk where the character
  stands"); take03's frames
  have the four in the room by v 25-27 (script 9-11 s), as the run's, and not the walk's, which
  has them still at the far doorway ("How it was checked"). **#337:** the walk is the brain's route
  walk now, from the pace record's stand, and the four arrive at 6.93 / 8.87 / 9.87 / 11.80 s: the
  agreement with the holds was the straight walk's early pace, not the game's. The game's holds
  **cut** a walk still going (a 119 with v0 and no v1 switches the brain off, FUN_00129470 ->
  FUN_00129530), which the demo does since #500: Brutus's walk at 8.0 s and Hawk's at 10.0 s, 5.1 and 4.3 m
  short of their last points where take03's tap has them 5.05 and 4.32 m ([nav/script-walks.md](nav/script-walks.md)).

Hooks: `BF_SCRIPT_LOG=1` prints each clip (starts, rate, ease; missing from the set; ends;
dropped), look and aim (what, where, released), 111, each 105 (its pace, from where, how far the
last point is; "done at ..." on arrival, with how far from its last point, #337), a 119 whose hold cuts a walk ("its 105 walk is cut
where it stands at (x, y, z), d m short of its last point", #500) and the end pass (each walk done or cut, with how far
short of its last point). A 105 walk is a route walk since #337, so `BF_ROUTE_LOG=1` logs its route ("route (a 105's points)"),
the points reached, the stuck handling and the detours, and `BF_GAIT_LOG=1` its motion every frame (the marine's and the ferals'
too); with `BF_CAPTURE_EARLY=1` the frames 0-7 are all at sim time 0 (frame n at (n - 7) / 15 s from then on). `BF_BODY_LOG=1` prints, each half second while a character looks, the head's place, its
turn and goal, and the animation's own head direction (the head's forward axis and aim record the
first time), and, as a clip starts, the head's height in it at 0, 1, 2, 3, 5 and 8 s against the
standing idle's.
`BF_NO_SCRIPT_BODY=1` leaves 104, 111, 113 and 115 logged only, as before #391 (the A / B of a
capture). `BF_SCRIPT_CAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>[,<across>][;...]` makes the view a camera of
the test's own (yaw and pitch in degrees, 0 looks down -z, left and up positive; 90 across without
a seventh value) from sim second s over the game's and the script's, to look at what the scripts'
cameras don't. m01_a's FOV_camera_0 rides Tex by an ATTACH_ENTITY, which the demo runs since #392;
before it `BF_SCRIPT_CAM=19.0,82.45,131.52,-92.64,16.2,0,90` stood in for it (0.9 m ahead of him,
level, after his walk). A fire for the outcasts of m05_a:
`BF_MAP=m05_a BF_SCRIPT=m05_a_outcast_fire_at_barrel,2 BF_TRIGGER_FIRE="h_f632b4a7,10,0.3;h_ff358431,10,0.3"`
spawns two of the five (signal 10) before the script.

## Attachments and objects on paths (`play_script.rs`, #392)

Part C of #232: ATTACH_ENTITY (47 in the game's scripts), and START_PATH_ANIMATION on what isn't a
camera (vehicles, e40's dropship, one damage plate: 41 of the 154). Read from the attach event's class (vtable
0x3926c8: its begin 0x2768d0 and update 0x276a40, re-read here from the disassembly) and the path
event's (0x275290), the analyst's answers (`todo/232-campaign-cutscenes/answers.md` §1, §8), and
checked against take02 (m01_a), take03 (m09_b) and take05 / take06 (e40) of the same folder.

* **The record** (`gscr::Attach`; FUN_0026cb40 case 8 -> FUN_002767e0): the event's first entity is
  the child, its second the parent; `duration` (s: FUN_0026cb40 multiplies it by the double 1000.0
  at 0x3a53e0 into ms, 0x26cd8a-0x26cd9a), `offset`, `up` / `front` (LOOK_AT's axes; they, `flags`
  and `event_flags` through the optional-int reader FUN_0026b730), `target_type` (read inline in
  case 8 at 0x26d2c6-0x26d2ec, the key 0x405b44: `ROOT` is a global the game registers with 0, the
  string at 0x405cdc,
  0x26c1d2-0x26c221; a part of the parent's model with another value and a `target_part`, which no
  script has) and `flags`:
  POSITION 2, ORIENTATION 4, LOOK_AT 8, ENTITY_RELATIVE 32 (no script), PARENT_CHILD 64; with no
  `duration` key USE_SCRIPT_DURATION, as every record's. 40 of the 47 run 10000 s, "to the script's
  stop" (m01_a's FOV_camera_0 among them: the spec's and the answers' "10 s" read 10000 as ms; the
  unit is seconds, as the paths' 55.0 and m09_b's 6.5).
* **The begin** (0x2768d0): its end is its start plus `duration` (none with USE_SCRIPT_DURATION);
  with **PARENT_CHILD** the child's transform in its parent's frame from where both stand now,
  `Trel = inv(T_parent) x T_child` (FUN_00061eb0, FUN_002338c0), and **the `offset` is not read**:
  the script's offsets are the editor's note of the same thing, a little off. Its first update runs
  in the frame it begins, as a path's does. **An entity not bound in the world** doesn't stop it: the
  engine's entity map holds the engine's own entity object for every entity the script declares (made
  at the parse, FUN_0026db20 -> the engine's vtable +0x8c 0x24e3c0; a COMPOUND's FUN_00271610, vtable
  0x392400), which forwards its getters and setters to the world object's IGeoTransformControl once
  the binding has put that at entity+8 (0x24dba0 -> 0x2719d0; 0x270eb0 / 0x270ef0 through
  FUN_00271330 / FUN_002713d0, the tests at 0x271355 / 0x2713d6) and otherwise keeps a transform of its
  own, the record's `spatialprops`. So the game begins an attachment whose child isn't bound and runs
  it on that kept transform, and a child bound later (a spawn's copy, FUN_00174fe0) moves from its
  next update; FUN_0024e860's test (0x24e8c2-0x24e8e4) is for an index with no entity at all (a
  DELETED one). The demo begins it too and skips its updates while either entity isn't bound, and
  keeps no transform for an unbound one (its PARENT_CHILD keeps nothing then: no attachment of the
  data shows it, its unbound children being lights and effect objects the demo doesn't move, and
  E16_Gunther_Run's `trigger_destroyer337`, h_faed6692, a destroyer-trigger with no `<transform>`,
  levels-e16.xml 9862, so never bound).
* **The update** (0x276a40, every frame): both entities found again (FUN_0024ff60, the engine's
  entity objects; the demo: nothing this frame while either isn't bound), then
  * PARENT_CHILD: the child at `T_parent x Trel`, its position with POSITION, its turn with
    ORIENTATION. So it keeps its world offset from the begin, turned by the parent's turn *since*
    then: e40's spawn-triggers, attached at 0.1 s with the ship at its placement's yaw (91.0), are
    carried by the path's first key (97.6) to the ship's place + (11.46, -25.00, -1.21) and later
    (the keys' -5 degrees) + (11.52, -25.00, -0.21);
  * otherwise: with POSITION the child at its parent's place + `offset` in **world axes** (turned by
    the parent's 3x3 only with ENTITY_RELATIVE); then with ORIENTATION the parent's turn, else with
    **LOOK_AT** its `front` axis along `parent.pos - (child.pos + offset)`, the child's own position
    as its getter gives it after the POSITION above (EDI reloaded with the child's node at 0x276c74 /
    0x276cbb, its getter at 0x276d38, the difference 0x276d3b-0x276d93; FUN_0028b000, `look_frame`, a
    camera looking along it with Y up; nothing when that is exactly 0, the `!= 0.0` at 0x3a4f88).
    With POSITION that is -2 x `offset`, the parent's origin seen from the offset (m09_b's camera);
    without it the child turns toward its parent from where it stands: e16_failure's Final_cam
    (offset 0, LOOK_AT alone, 8 s) rides its own path9 and turns after fv_chopper_nondestory_0 as
    E16_Chopper_out flies it off along path6;
  * at its end it's dropped and **nothing is put back**: the child stays where it was last put. The
    script's stop drops every attachment and path the same way.
* **What an entity is** (`bind`, as FUN_00175090 binds them): a CAMERA the level's camera-object;
  a COMPOUND a character in the world, else the level's object of that name (not a character's
  placement, nor a spawn template, out of the world); a MARKER `trig` the level's trigger, if it has
  a transform. A LIGHT isn't bound (the demo's lamps don't move), nor an effect object, which the
  game binds too (FUN_000deac0's case 0x11 -> FUN_00172840: M09_B_Ship_Takeoff's and m09_c's
  `Shrike_Spaceship_engines_*`, `farcast_in_*`, m09_b's bug swarms): logged, the attachment begun
  and idle. **A character's place is its scene node**, the root node at its hips (the feet + the
  root-height of the clip last started, `missile::root_point`), turned by its facing. The engine's
  entity of a COMPOUND bound to a character forwards to its controller's sub-object at +0x70 (vtable
  0x39a67c, made by FUN_000deac0's case 3 -> FUN_00171740), whose getters 0x171b20 (position) and
  0x171b70 (3x3) go through FUN_000120f0 to the character: its vtable +0xec (0x112a10) gives the
  interface at char+0x1b4, whose slot 0 (0x112a50) gives the character back, and the character's own
  slot +0x40 (vtable 0x39ddd8) is 0x10fda0, `[char+0x6c] + 0x14`, the node at the hips (the setters
  0x171ac0 / 0x171af0, through its +0x38 / +0x3c). take03's shot from camera_startup_02, which looks at its
  marine's origin, is centred on his hips (on his feet, the demo's first try had only his legs in the
  top of the frame), and the scripts' own copies of characters stand there (m01_a's tex_1 at y 130.79,
  1.10 m over the floor under its spawn-trigger, where the demo stands him).
* **The order.** Each frame the paths under way are updated first, then the attachments, as the
  game's engine runs them: its advance (0x24ddc0, vtable 0x393ae0 +0x68) begins the due events
  (FUN_0024e860), which keep its running events (engine+0x88..+0x8c) std::sorted by their type
  (FUN_00250840, the comparator at 0x250ecf-0x250ed7: USER_EVENT 1, START_PATH_ANIMATION 6,
  ATTACH_ENTITY 8), and FUN_0024ec10 updates them in that order. So an attachment reads its parent
  after its path has moved it that tick: take05 / take06's spawn-triggers ride at the ship's own
  place less (11.4-11.5, -25.0, -1.2) all along, where a tick behind it (7 m/s) they'd be at 11.7 in
  x. (Within a type the sort isn't stable; the demo keeps the order they began, and no event of the
  data depends on another of its type.) The attachments on a character are updated once more after
  the characters' own step (`ride_characters`), as the game's world update ticks its objects
  (FUN_000d9840 at 0xd9d0b) before the script manager (FUN_00174270 at 0xd9d18; the triggers'
  loop FUN_000d99d0 comes after, 0xd9d20): the demo's triggers' frame, where the scripts run, comes
  before the characters' step, and a camera on a running character would be a frame behind him
  (m09_b's marine at 5.5 m/s: 0.37 m at the capture's 15 a second, 12% smaller in the shot). The
  update is the same function of where the two stand, so the second only brings the child up to
  date.
* **Objects on paths.** A path's target can be a camera, a level object or a trigger (`follow`, the
  path's own rules of "Cameras and paths"); a character is never one in the data. One whose target
  isn't bound yet begins and idles until it is (the path's begin, 0x275250, tests no entity; its
  update, 0x275290, looks the target up each tick, 0x2752d6 / 0x27530d): m09's vehicles, spawn copies
  the demo doesn't make, idle for good. A level object a
  script moves is drawn where it is now (`place_objects`, the `Placed` model's root) and heard there:
  a sound-trigger whose first object it is plays at it and its voice follows it (FUN_00205fb0,
  `Triggers::object_moved`, play_sound_triggers.rs `object_place`). Its collision stays where the
  level places it: the scripts don't move it (the arena can since #553, `Arena::move_object`,
  [maps/moving-objects.md](maps/moving-objects.md), but `place_objects` doesn't ask). Since #553 the
  holes and other decals on a breakable one go with its model (play_fx.rs `untie_decals`), so a hole
  laid where a shot met the collision rides the model off that spot. A trigger moved makes its next
  copy where it is now (FUN_00209620 reads its transform at the spawn: `Triggers::set_transform`),
  and a detector's volume goes with it. m09_b's `m09_b_bug_path` takes its bug swarm `Bugs_0` and `trigger_damage614`
  along `path_bugs` for 30 s from the level's start. The swarm is a spawn-trigger's copy
  (h_f63d4957's, named h_0621746f) of the effect object h_027f38be (type h_113fb55f), which the game
  binds to the script's entity (FUN_000deac0's case 0x11 -> FUN_00172840) and the demo plays once at
  its spawn-trigger and can't move; `trigger_damage614` is a damage trigger of the class h_1e966ec0,
  the damage sphere, which the demo runs since #488: it hurts the squad it passes over, 6 a second on
  STANDARD ([triggers/the-damage-sphere.md](triggers/the-damage-sphere.md)).
* **e40_shrike_dropship** (55.715 s): the eight spawn-triggers attached to `shrikedrop` at 0.1 s
  (PARENT_CHILD), the engine loop on (`trigger_sound_dropship_engines`, Type 1, on `shrikedrop`), and
  the ship along path2 over 55 s by a share of its length: from its placement (214.8, 67.1, -34.1) to
  (-145.5, 30.1, -12.4), reached at 55.14 s, where it stays. At 24, 25, 26 and 27 s the routers fire a
  pair each: an enemy (Shrike Soldier, Heavy, Soldier, Soldier) on the ground 8-10.5 m under its
  trigger, and the effect copy h_016e04ab at its fx trigger, 40 m under the hull, whose
  `shrike_teleport_beam` (a cube emitter 55.6 m over the copy, emitting for its 4 s lifespan, the
  `once` run's) draws the violet shaft, and whose `shrike_teleport_grnd` starts at its creation-time
  0.5 s later (`spawn_copy` now honours the alchemy entries' creation-times and the type's max-life,
  FUN_00219fc0, as `start_effects` does). In the mission a chain of calculators and timers (5 s and
  17 s) starts it (the takes forced it: notes.md); `BF_SCRIPT` plays it.
* **m01_a's FOV_camera_0 -> tex_1** (PARENT_CHILD, 8.105 s, 10000 s): the camera-object (80.36,
  131.61, -101.06) is kept 0.896 m in front of Tex's face and 0.725 m over his root node (1.19 m over
  his feet) where he stands at his spawn, and rides him through his walk to direction_point4: the
  cut to it at 19.458 s is his face from below and in front, as take02 has it.
* **m09_b's camera_startup_02 -> m09_npc_confed_marine_3** (POSITION + LOOK_AT, 0.032 s, 6.5 s): the
  camera at the marine's origin + (-2.13, 0.58, 1.60), looking at it, so 2.7 m behind and to the left
  of him, 0.6 m over his hips, as he runs; it ends at 6.532 s and stays: from there the marine runs
  away in the shot until the cut at 7.0 s. `Bugs_1 -> camera_startup_03` is begun and idles: Bugs_1
  is the other bug swarm, h_e0e6f23c's copy of the same effect object, which the game moves with the
  camera and the demo doesn't bind.
* **The log** (`BF_SCRIPT_LOG=1`): each attachment's begin (its flags, its end, what it keeps or that
  an entity isn't in the world) and end, a path's target kind, its end. **`BF_SCRIPT_TRACK=<s>`**:
  every s seconds of a script's clock, where each thing its paths and attachments move is (`track
  <t>: <script>: <name> at (x, y, z) yaw <deg>`), the numbers the takes' watch logs track.

## The mission title card (`play_title.rs`, #248)

The card in the top right as a level opens ("Brute Force / Welcome to the 23rd!", "Rescue Brutus /
Chapter 1", "Ripe for Plunder") is a HUD widget, the game's own, not a script's: the **film-style
credits** of the level, cut down to its title. Read from the code (leads in `todo/248-title-cards/`):

* **When.** The last step of a level's load (`end_load`, FUN_000d6520) calls FUN_000b8b40 on the
  HUD, so its clock starts with the level's first frame, on every zone load (a mission's first
  zone, a transition, a restart). It needs the HUD's `<main h_f6ede62d="true">` (game-options),
  a mission (a multiplayer level has `dm-data`, no `credits` block: no card) and the block's
  `Title`. The demo makes it at a map's start (`title::begin`) for a map that is a campaign zone
  and not a multiplayer one; the test maps get none.
* **The text.** Line 1 is the `credits` block's `Title` (`Mission::title`, FUN_001891b0; a string
  id: the tutorial's is h_1c1550e2 "Brute Force\n\nWelcome to the 23rd!", three lines with an
  empty middle one, every other mission's its own name), in the body font at **16 points**
  (`BODY16`, record 0x3c4ac8), a line 25 units under the one before it. Line 2 is "Chapter n" at
  **12 points** (`BODY12`), 26 units under the top: n is the zone's 1-based index among the
  mission's zones when it has two or more (`Mission::chapter_of`: M01_a is Chapter 1, M01_b
  Chapter 2, M05_x Chapter 2, "Chapter 1" to "Chapter 6" being h_1b03a2f8 ... h_ff67375b); a
  one-zone mission (e34, the tutorial) has none.
* **The place.** Each of the two widgets is right-aligned to the HUD safe area's right edge
  (640 less `hud_safe`'s 48 = 592) by its own width (the tutorial's three lines by the widest,
  left-aligned to one another), from y 90 (`title-y-offset`), in the HUD's colour (192, 215,
  255) with the one-unit shadow (0a 0a 0a at half alpha).
* **The time.** 16 s = 2 x 6 + 4 (game-options' `<h_0edb8b91>`): the alpha is clamp(6 - |t - 6|,
  0, 1) in the time left t, so **4 s of nothing, a 1 s linear fade in, 10 s full, a 1 s fade
  out** (`alpha_at`).
* **Under the letterbox.** The game's widget is at y 90 less trunc(amount x 70), in a viewport
  the bars push down by trunc(480 x trunc(amount x 145.833) x 0.001) lines (FUN_00073110: two
  cvttss2si, 0x731ea and 0x7326f), so its screen y is **90 - trunc(70 a) + trunc(0.48 x
  trunc(145.833 a))** (`top`): 89 at full (take03, take12 and take27 are all under full bars:
  their capitals' tops were 0.7-1.3 units above a pen at 90), 89 at 0.5 and 0.1, 90 at 0.37 and
  0. Its parent isn't one FUN_000bb170 fades with the HUD, so the bars' hiding doesn't touch it
  (it draws in the tutorial's whole opening and in take27). The demo's card is a node of its own
  (not a `HudRoot`), not drawn under `BF_NO_HUD` or when game-options' `<main h_f6ede62d>`
  (`Game::hud_title_card`) is false. Nor while the OPTIONS screen is up over the paused game: `step` hides
  its window by `HudHidden::settings`, its clock held with the pause (#514: [play/pause-menu.md](play/pause-menu.md)
  "The items", "The HUD goes under the screen").
* **Under the end screen (#755).** A level-over in the card's first 16 s (a hook's, a quick death)
  opens the end screen ([mission.md](mission.md) "The end screen") with the card still up. Its title
  line then sat behind the screen's title band (y 68-110, the style's fill 153 209 251 at 100 of
  255), "Hunting for Shadoon" showing through it beside MISSION SUCCESSFUL. **By the code the game
  keeps it there:** the HUD's update runs in every world update (FUN_000d9a20 calls FUN_000b8e30 at
  0xd9db0, and its FUN_000b9040 updates the card's root with no condition), and the world goes on
  under the end screen, whose menu h_e8e14fcf isn't modal (game-options `is-modal` h_e219211e
  "false", so the pause rule 0x100a90 asks no pause); the card's root keeps the view manager's first
  view (FUN_000b8e30's first step) and is drawn with no on-screen test (FUN_000b88e0), as it is
  under every cutscene camera, in the world's render before the screen fade and the menus
  (0x7c580). So the game's card would count on and show through the band until its 16 s are up.
  No take films the case. Reloaded hides it instead, the ticket's acceptance ("the
  end screen is never covered by the title card"): from the frame the end screen is up
  (`mission::MissionMode::menu_open`), `step` hides the card's window for the rest of the level
  (`window_visibility`), its clock running on unseen. Until then nothing changes: the card fades to
  black with the world under the level's end fade, as before. `step` runs after the mission flow's
  `frame` (play_mission.rs), which opens the screen, so the card is gone in the screen's first
  frame. That order has one more effect: the card's clock now takes the same frames as the flow's
  clock. Before #755 `step` could run ahead of the LOADING cover's release in its frame
  (play_warmup.rs `wait`, which lets the held clock go mid-frame) and miss that frame's time, so on
  a level that starts while a capture runs (a Clone Squad restart, the next zone) the card ran one
  frame (1/15 s) behind the flow's clock; a capture's first level was the same either way (its cover
  goes during the warm-up).
* **The credits roll never shows.** The `<group>` credits ("Directed By: Mark Tucker", the
  tutorial's six) are parsed and the widget has the code to roll them 7 s after the title, but
  FUN_000b6730 sets the group index to INT_MAX, so no credits line ever appears (18-20 s of the
  tutorial's and m01_a's openings show none). Not made.

Hooks: `BF_TITLE_LOG=1` prints at a level's start the card's lines (text, x, y under 90) and the
mission and chapter they came from (or why there's no card), then the clock at each phase change
with the alpha and the bars, and where the card was when the end screen hid it (`title card: the
end screen is up: hidden for the rest of the level (Full at 13.07 s, alpha 1.00)`, the clock as the
frame began, or `(gone)`);
`BF_TITLE_AT=<s>` starts the card's clock at s (5 shows it full from the first frame).

Checked against take03 (the tutorial's opening, 10.0 s), take12 (m01_a, 588.0 s) and #196 take27
(e34, 3.0 s), the demo's frames from `BF_MAP=<map> BF_CAPTURE=...` at 1280 x 720 and the same
measure of the text's ink on both: "Brute Force" x 770-918 against 771-918 px and rows 143-165
against 142-164; "Welcome to the 23rd!" x 768-1045 against 768-1044; "Rescue Brutus" x 863-1045
against 864-1045 and "Chapter 1" x 953-1043 against 954-1043, rows 179-200 against 179-199;
"Ripe for Plunder" x 838-1046 against 838-1045, rows 142-170 against 141-169: within a pixel
(0.7 unit), the ink at (192, 215, 255). The phase log of a capture (`BF_TITLE_LOG`) has the fade
in from 4.07 s to 5.07 s, full to 15.07 s and gone at 16.07 s. The game blends the stored sRGB
values, Bevy's UI blends in linear light, so the text's alpha is raised to 2.2 and the
shadow's half alpha drawn as 1 - (1 - 0.5)^2.2 (as play_hints.rs and play_hud.rs's skill label
do); without that the fade read concave (0.19 / 0.41 / 0.55 at the first three steps of two
frames against the take's 0.14 / 0.33 / 0.52). With it, the ink's alpha at every second frame
of the fade in is 0.10 / 0.24 / 0.40 / 0.54 / 0.69 / 0.84 / 1.0 and of the fade out 0.85 / 0.71 /
0.57 / 0.42 / 0.28 / 0.13 / 0.03: linear in a second, as the takes'. M01_b's own start shows
"Rescue Brutus / Chapter 2"; `sdm_e34` (a multiplayer level) none; `BF_NO_HUD=1` none.

The end screen's hide (#755), before and after it, 15 captured frames a second, every third saved:

```sh
BF_MAP=m02_c "BF_TRIGGER_FIRE=h_00923cd1,0,10;h_09950c47,0,10;h_156ac3c9,15,10.2;h_e60f8796,8,12" \
  BF_TITLE_LOG=1 BF_MISSION_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=285 BF_CAPTURE_EVERY=3 \
  BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

(the objectives set and m02_c's level-over h_e60f8796 fired at 12 s, as #295's playthrough did): the
level-over at 12.13 s, the end screen at 13.13 s with the card full. Before, "Hunting for Shadoon /
Chapter 3" shows through the title band from the screen's first frame to its fade out at 16 s;
after, it's gone from that frame on. `capture_diff.py frames` of the two: 14 of 95 frames differ,
frames 198-237 only, all inside the card's box (x 777-1049, y 141-202 of 1280 x 720), and none
before the end screen (the card in play at 12.0 s and under the end fade at 12.8 s are the same).
The same run with every frame saved (201): frames 0-195 the same, 195 the end fade's black, 196 the
screen's first frame, with the card under the band before and none after. The squad's death
(mission.md's recipe with `BF_TITLE_LOG=1`: the tutorial, Tex killed at 3 s, SQUAD KILLED at 6.67 s
with the card full, Clone Squad, the restarted level the same again; 450 frames, every third): 75
of 150 frames differ, all in the card's box, 99-237 and 381-447 the two end screens without the
card, and 342-354 the restarted level's card fading in a frame earlier (the order above; from full,
357, the same). Unchanged, pixel for pixel against the build before it: m02_c's and the tutorial's
starts (85 frames each, through 17 s: the card's whole fade in, 10 s and fade out, the tutorial's
under the letterbox), the same level-over at 17 s, the card gone before the end screen (110
frames), and #514's OPTIONS screen over e34 (100 frames: the card gone under it, back after).

## Warps

The warp-trigger (handler 0x200650, FUN_00200480; parser 0x200400) runs on OPERATE only. It moves each of its
objects to its `world-point`: a spawn-trigger names its copy, and the squad's start stands for
its spawn's copy (`Triggers::warp_object`). A point with an orientation of its own (a
direction-point: a `<transform>`) gives the whole transform, so the character faces down its -z
(the place call +0x50, as a spawn's copy faces its trigger's -z). A world-point gives only the
position (+0x48), and the facing stays. A living character stands on the ground under the
point (`on_ground`, the place call's ray). The controlled one's camera goes with it. A dead
one isn't moved. A squad member not spawned yet has no copy to move. The tutorial's warps:
* Tex to direction_point1 for the patrol, direction_point2 for the second patrol and
  direction_point0 for the V-squad;
* Tex twice in the ending, to h_f0631043 (-58.6, 14.6, 85.2) and at 6.67 s to h_e7e1af46
  (-88.7, 17.8, -19.9);
* the marines in the second patrol and the ending. The three start marines never come (their
  member check fails), so theirs move nothing. The ending also warps the V-squad's two, which
  the `BF_SCRIPT` run checked didn't have in the world.

## The cutscene bit

A script's 122 sets the world's +0xc50 bit 4 and its 123 clears it (take03's watch log: its
`wflag` 137456 from the level's start, 137440 at clk 26188, the opening's 123 at 26.176 s).
The level's end sets it too, as its fade starts (FUN_000e0410), and so does the end screen as it
opens (0x106ef0; both `script::set_cutscene`, #226), and squad deathmatch's round banner while it
is up (0x88880, cleared at the next round's 0x88a11: #800, [menu.md](menu.md#sdm-rounds)).
While it's set:
* no menu opens on a player's button (FUN_0008c8c0, the objectives menu among them:
  play_objectives.rs);
* the player's controls don't reach the game (play.rs `read_input`, `script::blocks_input`);
  the skill key (V) too, which play_skills.rs `skill_input` reads itself (#256);
* nobody takes damage (the damage handler 0x125600's early exit: play.rs `hurt`);
* no gun fires, whoever holds it (#800): the weapon's fire step FUN_0022efe0 tests the bit
  (0x22efe6), sets the cooldown and the burst counter to 0, clears the fire flag and returns before
  the fire loop, and every weapon's update FUN_0022ee30 runs it (its one caller, 0x22eeb1; a
  turret's update 0x22a1f0 runs FUN_0022ee30 at 0x22a1fd). Reloaded makes that test for every
  character, the player's, the squad's and the AI's (play.rs `step_player`), and for every turret
  (play_turret_gun.rs `fire_frames`): each runs its fire loop with the trigger let go, so no round
  goes while the owed casings (FUN_0022eee0, before it in FUN_0022ee30) and the accuracy's regain
  (FUN_00222b30, after it) run on, and the recoil recovers through a cutscene. So nothing fires
  through a script's cutscene, the level's end or the end screen, nor a squad deathmatch's round
  banner. Before #800 only a script-held character's 111 fire was dropped (`held_step`, below) and
  the AI and the turrets fought on: with a Shrike Soldier fighting the squad, m04_c's
  `m04_c_shield1down` started at 4 s (`BF_SCRIPT=m04_c_shield1down,4`) had 8 shots (17 in the review's
  run) between its 122 at 4.07 s and its 123 at 6.00 s on main, none since (menu.md's #800 checks);
* the death camera's countdown stands (FUN_000c9170's test at 0xc91ac: play_deathcam.rs, #800),
  and a dead player's hand-over waits with it (play.rs `squad_control`; that the select widget's
  own hand-over countdown, FUN_000c90c0, holds too is the #800 spec's reading, not traced). A living
  player's hand-over isn't held: BF_TEST_SELECT's, the autopilot's, or a campaign's last-played
  marine taking control as it joins at its spawn-trigger (play_triggers.rs);
* the squad's chatter is quiet: the chatter gate refuses every line and the chatter manager
  stops the lines playing (FUN_00140a60, FUN_00140d70: play_chatter.rs, [chatter.md](chatter.md));
  and the squad-dead countdown waits (FUN_00089d30: play_mission.rs, [mission.md](mission.md)).

A character a script holds (119, or bound at its start, or walking for a 105) has no controls
and no AI: play.rs `read_input` and `update_player` hand it to `script::held_step`, which zeroes
its inputs and gives its guns a 115's aim and a 111's fire; its 105 walk, if any, is
`script_walk::step`'s (play_script_walk.rs, #337: the brain's route walk on the event's points,
made after `held_step` because it needs the level's graph; [nav/script-walks.md](nav/script-walks.md)).
The script's release (its end, or a 119's)
gives the controls back: a walk the player's character hadn't finished ends there (m09_a's
startup walks Brutus into a wall: before #222's fix round it held the controls for good).

Every player-facing key goes through `read_input` but the skill key, read by play_skills.rs
`skill_input`, and the item box's keys (Tab, G, B, and W/D/S/A and the wheel under the item
list), read by play_itembox.rs `item_input` (#196), which both check `blocks_input` too (#256).
Its audit found nothing else leaking: the keys 1-4 (the hand-over), Z, H, M, the move and fire
keys and the mouse's look are all read past `read_input`'s early return.

Escape isn't blocked, deliberately (#256): `read_input` reads the mouse's capture
(`mouse_capture`) above the gate too, so Escape frees the mouse in a cutscene, while held and out
of the world, and a click takes it again by the same rule as in play (the click itself reaches
no control). It's the demo's convenience: the pause menu (#40, [play/pause-menu.md](play/pause-menu.md))
doesn't open in a cutscene, as the game's START doesn't (the cutscene bit, world+0xc50 bit 4), so
Escape there only frees the mouse. Backspace, a test session's leave key (`back_to_menu`, twice),
isn't blocked either; in a campaign mission or a match it does nothing.
Also not blocked, on purpose: the input triggers' virtual buttons (play_hints.rs `buttons`: the
game's 0x2008a0 reads the input objects, not the player controller), a tutorial panel's buttons
(it pauses the game), the end screen, the briefing and the test tools' keys. The demo reads no
pad in game, so there is no d-pad to block.

## The squad's farcast

A squad member that a spawn-trigger spawns isn't in the world until then. Its template is taken
out as the trigger links (FUN_000dfe90), so the game's Tex appears with the opening's farcast at
17.09 s (take03's watch log: clk 17102). The demo keeps it out (`Player::absent`, play.rs
`player_at_start` / `squad_at_start`) until `spawn_copy` brings it in. Until then:
* it isn't drawn (`view` hides its model);
* it doesn't move, think or make a sound (play.rs `update_player` and `play_sounds` pass it
  over, as the editor's stand-in), and no shot or blast hurts it (`hurt`);
* the detectors don't see it, so the start area's proximity detectors h_ea082132 and h_e30f11a4
  send ENTER_DETECTOR at 17.27 s, not at 0.07 s as before;
* nobody targets it, and control can't pass to it (`squad_control`: the keys 1-4,
  `BF_TEST_SELECT`; the death camera's next member);
* scripts and warps don't bind it.

Under `BF_TEST_GOTO` or `BF_SCRIPT` the level's start scripts don't play (they'd hold the player
for the opening's 26 s), and the squad is in the world from the start, as before #222. A squad
made once the level's start has run (the map editor's Shift+F5) is in the world at once too:
the spawn-trigger it would wait for may have fired already, and a once-only one never fires
again (`script::spawns_wait`). The letterbox the opening would take down stays out too (#571): e34, m05_b,
m09_a, m09_b and m09_x show theirs on the letterbox-trigger's own FIRST_UPDATE, which the skipped
opening's 103 hides, so under these hooks the show on FIRST_UPDATE is dropped (`BF_SCRIPT_LOG=1`: "the
letterbox stays out"); the bars are never in and the HUD is up from the first frame. A show on another
signal, and every hide, work as before; without the hooks nothing changes (frames equal main's on e34
and m09_b). `BF_SCRIPT=<the level's own opening>` keeps the show (the opening plays, and takes the bars down at its
end). **Not sent, and not a regression** (the skipped openings' other 103s, so what they set up isn't
there under the hooks): e34_startup's trigger_router_startup at 9 s (2 spawns, 3 timers, a sound) and
router324 at 23 s; m05_b_intro's trigger_radar177 at 9 s; m09_a_startup's trigger_spawn850 and 299 at 0 s,
router303 at 4 s, trigger_destroyer556 at 5 s and radar322 at 20 s; m09_b_startup's spawns 612, 657, 658
and 659, trigger_anim466 at 0.2 s, three blood-splat routers and trigger_worldpoint522 at 12 s (a
route-graph point); m09_x_intro's trigger_anim1023 at 8 s. A test that needs one of them sends it by hand
(`BF_TRIGGER_FIRE`).

## In the map editor

The editor's edit mode (`--edit`, [editor.md](editor.md)) lets the world go on, the level's
triggers and their cutscenes with it (their pause in edit mode is #230's). A cutscene doesn't
take the edit view: `view` draws no bars and moves no camera in edit mode, and leaves the HUD to
the editor. The HUD's fade takes the bars' amount, taken as 0 in edit mode (alpha 1), so
the editor's hiding it (a `Visibility`) is the only thing there. A cutscene still under way when play comes back (F5) has
the view again.

## The tutorial's scripts

| Script | Played by | Length | What it shows | Take |
|---|---|---|---|---|
| tutorial_start_long | h_1a52bddf, the level's FIRST_UPDATE | 26.254 s | the wall gate's sentry (path8, 90), the lava (path9; router443 / router441 stop the pits' sounds at 6.575 / 11.025 s), the start area (path0 by its keys' times, 80), Tex's farcast (17.056 s the flash, 17.091 s his spawn), behind Tex (path10, 70); Bratton's four lines at 3.02, 6.176, 11.217, 19.551 s; back to the game's camera at 25.763 s, the bars out from 25.985 s | take01, take03 |
| tutorial_show_patrol | h_13ad4055: plate h_1219602a (34.4, 94.3) | 8.270 s | Tex warped to direction_point1, camera_patrol on the patrol | take07 |
| tutorial_grenade_lesson | h_0990aa24: plate h_f47500d1 (25.5, 32.9) | 6.709 s | three shots of the path and the terrorist past the palms | take07 (184.6 s) |
| tutorial_mine_lesson | h_1f59e0d0: plate h_18bb084d (92.4, -63.9) | 5.309 s | the mine field | take09 |
| tutorial_sniper_lesson | h_fcd412be: plate h_1edb93d1 (-103.0, -48.4) | 7.785 s | the L-Shot-50's crate, the tower, terrorist 4 (held) | take11 (170.3 s) |
| tutorial_show_patrol_2 | h_02f6c592: plate h_e8c8e32a (34.5, 67.5) | 13.231 s | Tex warped to direction_point2, then the second patrol (path2) | take15 |
| tutorial_farcast_vsquad_short | h_f88aae21: timer526's pulse after the V-squad plate | 8.468 s | Tex warped to direction_point0, camera_vsquad_script along path6, the two marines' farcast | take11 (21.2 s) |
| tutorial_vsquad_farcast_extension | trigger_script462: timer468's pulse | 8.507 s | two 103s, no camera | |
| tutorial_ending | h_f82e0ba6: the base pad's proximity detector h_ffa38718 | 9.172 s | the ending; the level-over at 8.93 s (#226) | take12 (347.8 s) |

The archive also holds e05_transmitter_explosion_shake (one 114), which no tutorial trigger
names.

## Test hooks

* `BF_SCRIPT=<name>[,<s>]`: plays that script at that time (sim seconds, default 0), as a
  script-trigger would. Then, as with `BF_TEST_GOTO`, the level's start doesn't play its scripts
  and the squad is in the world from the start. `BF_SCRIPT=off` (or `none`, `0`): no script
  plays. The hook doesn't use the script's trigger, so its once-only entry is still there: a
  script that warps Tex onto its own plate (the V-squad's) plays again from it. A `BF_SCRIPT` that
  names the level's own opening (a script one of its script-triggers plays on FIRST_UPDATE:
  `BF_MAP=m09_a BF_SCRIPT=m09_a_startup,6`) keeps the letterbox the level's start shows (#571): the
  opening sends only its hide, so the bars start in and the HUD is hidden until its 103.
* `BF_SCRIPT_LOG=1`: at the start, the map's scripts, cameras and paths. Then each script's
  start (what it holds) and end (what it releases), and every event as it runs: the cuts with
  their angle, the paths, the holds, the signals sent, what isn't run. Also the letterbox, the
  cutscene bit, a walk given up, and the player's controls going off (and why: the cutscene bit,
  held, not in the world) and coming back, and Escape's press (`mouse_capture`, #256: whether
  the mouse was captured).
* `BF_SCRIPT_CHECK=1` (`bf_level`): reads every `.gscr` of every `data/*.tgz` and prints each
  script's length, entities and events by code, then the totals. It exits after.
* With `BF_TRIGGER_LOG=1` the trigger runtime logs the script-, letterbox- and warp-triggers'
  actions, the 103s' signals and the warps.
* `BF_HUD_FADE_LOG=1`: the HUD's alpha, its blended share and the node count each time it
  changes (the bars going in or out), and the death fade's level (#86, [play/health-and-hud.md](play/health-and-hud.md))
  the same way.
* `BF_TITLE_LOG=1` and `BF_TITLE_AT=<s>`: the mission title card's log and a start of its clock
  at s ("The mission title card" above).
* `BF_NO_FADE=1` (play_mission.rs, #266): no fade from black at a level's start; since #390 none
  of a script's 120s either. `BF_MISSION_LOG=1` prints each script fade as it starts and
  `BF_TEST_FADE=<s>,<r>,<g>,<b>,<to|from>,<secs>[;...]` starts the same fades without a script
  (mission.md "A level's start"; "The screen fade" above).
* #391 ("Clips, looks and the end of a script" above): `BF_SCRIPT_LOG=1` also prints each 104, 111,
  113 and 115, a clip's start, end and drop, each 105's pace and its arrival, and the end pass;
  `BF_BODY_LOG=1` the head turns of the 113s (each half second) and a clip's head heights; `BF_NO_SCRIPT_BODY=1` leaves
  104, 111, 113 and 115 logged only (the A / B of a capture); `BF_SCRIPT_CAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>[,<across>][;...]`
  puts the view at a camera of the test's own from sim second s (degrees; 90 across by default),
  over the game's and the script's.
* #392 ("Attachments and objects on paths" above): `BF_SCRIPT_LOG=1` also prints each attachment's
  begin (what it keeps, or which entity isn't in the world) and end, and a path's target kind;
  `BF_SCRIPT_TRACK=<s>` prints, every s seconds of a script's clock, where each thing its paths and
  attachments move is (a path's target, an attachment's child and parent: world x y z and yaw).

```sh
# the opening, as the level starts
BF_MAP=tutorial BF_SCRIPT_LOG=1 BF_TRIGGER_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=420 cargo run --bin bf_play
# a lesson from its plate: the patrol, the mine field, the V-squad (standing on its plate)
BF_MAP=tutorial BF_SCRIPT_LOG=1 BF_TEST_GOTO=44,91,34.4,94.3 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=tutorial BF_SCRIPT_LOG=1 BF_TEST_GOTO=89,-55,92.4,-63.9 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=tutorial BF_SCRIPT_LOG=1 BF_TEST_GOTO=-15.6,-87.4,-15.6,-87.4 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a script by its name
BF_MAP=tutorial BF_SCRIPT_LOG=1 BF_SCRIPT=tutorial_ending,1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# every script of the game read
BF_SCRIPT_CHECK=1 cargo run --bin bf_level
# e34's opening with its clip, and with its walks' end pass: Flint put 19 m off before his walk, so
# the stop finds it unfinished and cuts it (#391)
BF_MAP=e34 BF_SCRIPT_LOG=1 BF_TEST_WARP="19.9,flint,-103,-96" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# m01_a's opening: Tex's clip and look-ats, the feral's run and clip; the head's turns; Tex's face from
# where his attached camera would be (0.9 m ahead, 0.8 m up, after his walk)
BF_MAP=m01_a BF_SCRIPT_LOG=1 BF_BODY_LOG=1 BF_SCRIPT_CAM="19.0,82.45,131.52,-92.64,16.2,0,90" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# m05_a's outcasts aim at a barrel and fire (two of the five spawn: signal 10 to their spawn-triggers)
BF_MAP=m05_a BF_SCRIPT_LOG=1 BF_SCRIPT=m05_a_outcast_fire_at_barrel,2 BF_TRIGGER_FIRE="h_f632b4a7,10,0.3;h_ff358431,10,0.3" BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# e40's dropship from the plateau take06 watches it from (Brutus on (11, 57) looking north), its track
# every 0.5 s and the spawns it drops (#392); the ship crosses the top of the view at sim 27-40 s
BF_MAP=e40 BF_CHARACTER=brutus BF_SCRIPT=e40_shrike_dropship,1 BF_TEST_GOTO=11,57,11,57 BF_SCRIPT_LOG=1 BF_TRIGGER_LOG=1 BF_SCRIPT_TRACK=0.5 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=5 cargo run --bin bf_play
# m01_a's opening (Tex's face from FOV_camera_0, which rides him, at 19.458-22.375 s) and m09_b's (the
# marine from camera_startup_02 at 3.0-7.0 s)
BF_MAP=m01_a BF_SCRIPT_LOG=1 BF_SCRIPT_TRACK=0.5 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=360 BF_CAPTURE_EVERY=3 cargo run --bin bf_play
BF_MAP=m09_b BF_SCRIPT_LOG=1 BF_SCRIPT_TRACK=0.25 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=200 BF_CAPTURE_EVERY=2 cargo run --bin bf_play
```

`BF_TEST_GOTO`'s autopilot turns the camera to its goal every frame (or down -z when it stands
still), and that goes on once a script lets the player go. A script's "back to the game's camera"
is seen properly without it (`BF_SCRIPT`).

## How it was checked

Against `todo/28-tutorial/`. The demo ran with `BF_MUTE=1 BF_BACKGROUND=1`, captured at 15 fps.
The take's frame for script time s is `start + s / ratio`, with the start and ratio measured
from each take's letterbox and cuts: the watched takes' clock runs at 0.92-0.96 of the recorded
time (the watcher pauses the VM). The demo's frame is `round((s + its start) x 15) - 1`. The
frames were compared side by side.

* **The opening** (no hooks; take03 at the game clock's times through its watch log, and take01,
  unwatched, for timing):
  * the four shots and their framing: the wall gate with the sentry, the lava pits, the start
    area moving by its keys, behind Tex. Their angles are 90, 90, 80 and 70 (70 confirmed for
    the last against take03);
  * the cuts at 6.105, 10.750 and 19.358 s and back at 25.763 s. Take01 cuts 6.066, 10.800,
    19.533 and 26.066 s after the level's first frame (269.917 s), within 0.05 s of the
    script's for the first two and 0.18 / 0.30 s late for the last two;
  * the bars in from the first frame and out over 0.5 s (take01: 26.25 to 26.73 s), the same
    crop;
  * the HUD gone through it and fading back in as the bars go (#380: 1 - 2 x the bars, measured
    against take03 per frame, "The letterbox");
  * no Tex until the farcast at 17.09 s, then Tex on the ground under trigger_spawn8, held by
    the 119 in the same frame;
  * Bratton's lines, the lava pits' sounds stopped by router443 / router441, the start area's
    detectors at 17.27 s, the cutscene bit on at 0 and off at 26.176 s (the objectives menu
    `BF_TEST_OBJECTIVES=2,1` doesn't open then; it does on a `BF_TEST_GOTO` run);
  * the sound listener at the cameras (`BF_SOUND_LOG`): the west pit's burst at 4.0 s is 35.9 m
    from camera_show_wallgate_terrorist, and the east pit's at 8.2-9.7 s are 13-29 m from
    camera_show_lava.
* **The first patrol** (`BF_TEST_GOTO=44,91,34.4,94.3`, take07 from 41.57 s at 0.917): the warp
  to direction_point1, camera_patrol's shot, the bars in and out over 0.5 s.
* **The grenade lesson** (`BF_TEST_GOTO=25.5,41,25.5,32.9`, take07 from 184.55 s at 0.95, bars
  in 184.55-185.1 s, out 191.1-191.65 s): the three shots (60 across) at their times. The take
  frames Tex in the first shot, where the demo's Tex, started elsewhere on the big plate, isn't.
* **The mine lesson** (`BF_TEST_GOTO=89,-55,92.4,-63.9`, take09 from 39.75 s at 0.93): the mine
  field's shot (90 across) at its times, the bars in and out over 0.5 s, the HUD fading back as
  they go (#380).
* **The sniper lesson** (`BF_TEST_GOTO=-103,-40,-103,-48.4`, take11 from 170.27 s at 0.946):
  the crate, the tower and terrorist 4's shots. The script holds and releases
  TUTORIAL_terrorist_4.
* **The second patrol** (`BF_TEST_GOTO=34.5,75,34.5,67.5`, take15 from 7.4 s at 0.93): Tex
  warped to direction_point2 (take15's notes: ~(25.7, 68.0)), the close shot, the path2 move
  at 6.958 s, the patrol's shot. The bars out at 12.93 s.
* **The V-squad** (`BF_TEST_GOTO=-15.6,-87.4,-15.6,-87.4`, and `BF_SCRIPT=tutorial_farcast_vsquad_short,1`
  for the camera after it; take11 from 20.81 s at 0.943): timer526's pulse plays it; Tex warped
  to direction_point0, the camera along path6, the marines spawned at 7.57 / 7.87 s and held by
  the 119s at 7.695 / 8.028 s, released at the end. The follow camera is then behind Tex,
  looking at the pads, as take11's is. Then the extension from timer468.
* **The ending** (`BF_SCRIPT=tutorial_ending,1 BF_TEST_GOTO=-53,80,-53,80`, take12 from
  347.757 s at 0.93): camera_ending, the two warps, the level-over trigger's OPERATE at 8.93 s.
* **Regressions**: sdm_e34's doors (`BF_TEST_GOTO=-76.26,-2.04,-62.34,5.64`): they open and
  close as before. The map's own scripts are none. The tutorial's base plate
  (`BF_TEST_GOTO=-36.4,37.3,-57.3,22.9`): the plate, the four terrorists and the door as
  before, the opening not played. The objectives menu (above). The briefing movies
  (`BF_MOVIES=m00 BF_MOVIES_SKIP=3,6,9`): the three movies play and skip as before. Unit tests:
  `cargo test --lib` (`gscr::reads_a_script`) and `cargo test --bin bf_play`.
* **The controls come back** (the review's round; each level's start with no hooks,
  `BF_SCRIPT_LOG=1`, its controls line):
  * e40: off while Tex isn't in the world, back at his spawn (4.67 s) and held a frame later,
    back at 24.20 s as e40_start ends; no shot from the members still out of the world
    (`BF_COMBAT_LOG`);
  * m09_a: back at 20.13 s as its startup ends. Two of its four 105 walks were given up stuck,
    13.4 and 16.1 m short, when this was checked (#222); before the fix one such walk held the
    controls for good. **#337:** none stalls in the opening any more, on main (b918e84) or on the
    branch (nav/script-walks.md "Verified");
  * m09_b at 12.00 s, m05_b at 7.13 s and m02_b at 12.00 s (a 119's release, before their
    scripts end), m01_b at 12.80 s, the tutorial at 26.27 s;
  * m09_a with the tester's hooks (`BF_SCRIPT=m09_a_startup,0
    BF_TEST_GOTO=-177.12,-223.64,-187.12,-223.64 BF_MOVE_LOG=1`): Tex walks his 105 from 14.0 s,
    and once the script lets him go (20.13 s) the autopilot turns him (yaw 100 to -3) and takes
    him to its goal by 21.5 s.
* **The skill key** (#256; skills.md, "How it was checked"): V tapped once a second through
  the tutorial's opening, posted to the demo's window: no toggle until the controls come back
  at 26.26 s, a toggle on each tap from 26.82 s; e40's opening likewise, back at 24.20 s.
  Escape posted at 5.2 s (wall) with the V taps: "Escape: the mouse freed" at 4.78 s, under the
  letterbox, and again at 30.80 s in play; the skill still toggled only from 26.68 s. Under
  `BF_BACKGROUND` the mouse is never captured, so the freeing itself (a captured mouse let go
  in a cutscene) wasn't seen, only the key read.
* **The map editor** (`--edit`, `BF_MAP=tutorial BF_TEST_PLAY=30,start BF_TOOLS_LOG=1`): through
  the opening the frames are the edit view (the help, no bars, no HUD, the edit camera); the
  opening runs on and ends at 26.20 s; Shift+F5 at 30 s brings Tex to his spawn (65.55, 25.25,
  74.03) in the world, with the HUD and his controls.
* **The screen fade** (#390; the figures are in "The screen fade"): BF_CAPTURE at 15 a second,
  1280 x 720, each fade's frames against the same frames with `BF_NO_FADE=1` (the picture without
  any fade). e34 (`BF_MAP=e34`: 2.0 s from black, the first captured frame whole black, done at
  the 31st frame, the level's 1.0 s never begun); m09_b (`BF_MAP=m09_b`: the 0.008 s black-from restarting the level's, the red at 11.0 s
  with the bars' R per frame, the cut to pure black at 12.0 s and its 1 s fade-in as the bars go
  and the HUD comes back); M09_B_Whiteout (`BF_MAP=m09_b BF_SCRIPT=M09_B_Whiteout,7
  BF_TRIGGER_FIRE=trigger_letterbox468,11,2`: the letterbox out (since #571 `BF_SCRIPT` keeps it out
  from the start and the signal does nothing, and the log says "already out"), so the HUD and the title card
  show: both washed, a peak of 255 everywhere for one frame); m03_kingman_intro (`BF_SCRIPT=
  m03_kingman_intro,0`: to black and from it, a cut); m14_d_kill_HL and m05_c_ship_destruction
  (the level's end taking the white over); the starts of E01, e13, e16 (1.505 s), e23, m07_a
  and m09_x (the logs; m09_x's frames are the baseline's ramp one step later, equal from the 15th
  on). Regressions against `bf_play_564131e.exe`: the tutorial's opening (60 frames), sdm_e34
  (45) and m01_a (60) are the same pixels, the tutorial's ending (the end fade and the end screen's opening, 200
  frames) too, and `BF_TEST_FADE`'s red and black fades; the frames differ only by the
  effects' run-to-run noise (0.001-0.17 of 255 on the mean, as two baseline runs do).
* **Clips, looks and the end of a script** (#391; BF_CAPTURE at 15 fps, 1280 x 720, `BF_NO_FADE=1`,
  the take's frame for a script time from the tap's hits: v 22.77 for e34's 104 at 15.451 s, and the
  picture 0.1 s behind; against `bf_play_43ff917.exe`, main's build while this ran: #386's AI
  grenade throw is its only difference from the branch's base; `BF_NO_SCRIPT_BODY=1` is the A / B
  on the branch's own build). Unit tests: `cargo test` (the clip's and the look's fields read, the
  end pass, the pace, the held aim and fire).
  * **e34, Brutus's 104** (take01 v 22.4 / 23.27 / 23.89 / 24.56 / 25.2 / 25.9 against the demo's
    script 15.07 / 15.73 / 16.40 / 17.07 / 17.60 / 18.27 s): the log has it play at 15.47 s (11.633 s
    long, eased in over 1 s) until his own 105 starts at 17.99 s. The take's Brutus is upright and
    hunched at v 22.4, bent forward with his head down and the gun held low from v 23.3, deepest by
    v 23.9-24.6; the demo's goes the same way, upright at 15.07 s, forward from about 16 s (the
    smoothstep's middle) and low at 17.1 s. Main's, with no clip, leans in those frames too (the
    camera is close and moving, so the framing does part of it) but less: the branch's head is lower
    and more forward, a difference of degree, not of kind. Its deepest stoop comes 0.5-0.7 s after
    the take's (the tester's reading; the 1 s ease-in). The camera path, the squad round him and the
    title card are the same; the lighting differs.
    As a number (`BF_BODY_LOG`): Brutus's head over his root in the clip is 0.706 m at its first frame,
    0.555 at 1 s, 0.545 at 2 s, 0.524 at 3 s and 0.585 at 5 s, against the standing idle's 0.579: the
    clip starts 13 cm above the idle and goes 2-5 cm under it within a second, the stoop the take
    shows from v 22.8, and the ease reaches it a second after the event.
  * **e34's end pass**: the walks are all done before the stop in the demo (Tex at 23.00 s at
    (-82.9, -82.6), the tap's 23.092 at (-83.4, -82.8); Brutus 21.53 at (-86.8, -84.0), 21.796 at
    (-87.2, -84.2); Hawk 21.60 at (-89.1, -87.9), 22.463 at (-89.5, -87.8); Flint 22.87 at (-90.5,
    -83.6) where the game's was cut at (-91.3, -83.9): the demo's arrive 0.1-0.9 s early, the 0.6 m
    radius), so the pass cuts nothing there. With Flint put 19 m away before his walk
    (`BF_TEST_WARP=19.9,flint,-103,-96`): the log has "flint_0's 105 ends: its walk is cut where it stands,
    13.6 m short of its point at -99.7 -92.9", and `BF_GAIT_LOG` has him at (-99.80, -92.99)
    walking at 23.00 s on both builds, then main's walking on at 1.75 m/s along the scripted line
    (-96.04, -89.31 at 26.0 s, at his point at 31.9 s) and the branch's back-stepping and
    running to Tex at 6.3 m/s from 23.13 s. (Those were #391's numbers, with the 0.6 m straight
    walk. **#337**, the route walk: the walks end 0.9-1.0 m from their points, the points' own radius
    1.0 m, at Brutus 21.40 s, Hawk 21.47, Flint 22.73 and Tex 22.93, the places the tap's to 0.1 m
    (Tex (-83.3, -82.8), Brutus (-87.1, -84.1), Hawk (-89.4, -87.9)); Flint put 19 m away is cut at
    (-99.7, -93.1), "13.7 m short of its last point", walking at 1.75 m/s at 23.00 s (-99.79, -93.15) and
    back-stepping and sprinting to Tex from 23.2 s, as before.)
  * **m01_a, Tex's 113s and the feral** (take02): the log has the 104 at 12.576 s (dropped at his 105,
    13.52 s), the 113 at the barrel at 19.134 s (the head's turn 19.6 of 26.1 degrees at 19.20 s,
    29.4 of 29.5 at 19.73 s; the pose's own head direction sweeps 30 degrees either way, and the turn
    cancels it, the head held within 0.2 degrees of straight ahead to 27.4 s) and the two at the
    colonist (27.408 s, 34.665 s: the head held within a few degrees of him, the turn's -44 degrees
    at 27.7 s cancelling the pose's +38), and the
    feral's 105 as a run (done at 25.6 s, the game's 104 at 27.198 s after it) with its clip playing
    from 27.2 s to 47.13 s (9.967 s at half speed). Frames with `BF_SCRIPT_CAM` at the attached camera's
    place after Tex's walk (0.9 m ahead, 0.8 m over his origin, level, 90 across): take02 v 29.6 /
    30.6 / 31.6 against the demo's 19.4 / 20.2 / 21.0 s with the look, and without it
    (`BF_NO_SCRIPT_BODY=1`). The take has the body upright with the arms down and the gun low at
    the lower left, the head back with the eyes up and fixed for the 3 s; the demo with the
    look has the same body and a head back, eyes up and fixed; without it the head wanders across
    (the idle's own, 30 degrees each way over 14 s) and looks to the side. The camera sits closer
    than the take's: its field of view isn't the level's (the camera object's own, not read for the
    hook's). What isn't matched: the take's feral **kneels** from v 38.3 (script 28.3 s), the
    demo's stands (its idle isn't a kneel; the clip plays at half speed over the idle and shows the
    standing hunch). Tex's profile at the colonist (take02 v 42-46.3 against the demo's script
    32-36 s, camera_51's path in both) has him facing left with the gun down toward him in both.
  * **m05_a, 115 and 111**: unfilmed. With two of the five outcasts spawned (signal 10) the log has
    `m05_feral_meancast_5` aim at `fo_barrel_burnt_2` (23.1 m away) at 0.008 s and hold the fire
    request at 0.412 s; frames at 15 fps show the muzzle flash at 0.67 s into the script and the
    barrel exploding at 0.87 s; the trigger log has the level's script-trigger (trigger_script242)
    operated by the barrel's DESTROYED in the frame the script ends ("ends: ... releases its aim
    target ... lets go of the triggers").
  * **m09_x_intro** (the move mode; take03 v 19.0 / 21.5 / 23.0 / 25.2 / 27.5 against the demo's
    script 4 / 6 / 7 / 9 / 11 s on the branch and on main): the take has the room empty but for a far
    figure to v 21.5, Tex entering at v 23, three or four in the room at v 25.2 and four standing at
    v 27.5; main's walkers are still one far figure at every time; the branch's have one running in
    at 4-7 s (too early by about 1.5 s: the straight walk, not the brain's route round the
    door), two or three in the room at 9 s and standing at 11 s. **#337** (the brain's route walk:
    nav/script-walks.md "Verified"): the four arrive at 6.93 / 8.87 / 9.87 / 11.80 s, and Tex's
    track (the take's blob unprojected through camera_intro_01 against the demo's feet log) is 0.5-0.8 s
    behind the take's at the same places where main's came in about 1.5 s ahead: the take's squad
    runs at 6.2-6.9 m/s, the demo's clip root is 4.8, a gap of the cutscene's speed, not of the route; closed by #499 (the root x char+0x720, 1.25 for an AI squad member: nav/script-walks.md "Verified (#499)").
  * **The tutorial** (the 105 pace, the layer stack, the end pass and `held_step` all touch it):
    `BF_MAP=tutorial`, 420 frames saved every sixth, 70 against main's: the worst frame's mean
    absolute difference is 0.046 of 255 and no frame has a pixel differing by more than 24
    (the run-to-run noise): the opening is unchanged.

* **Attachments and objects on paths** (#392; BF_CAPTURE at 15 fps, 1280 x 720, the demo's central 4:3
  against the take's game area; the take's frame for a script time from its watch log's clock, the
  demo's frame for it `round((t + o) x 15) - 2` with o the script's start on the sim clock less one frame,
  -0.067 for a level's opening, 0.933 for `BF_SCRIPT=...,1`, as e40's first beam pins it). Unit tests:
  `cargo test` (the record read; e40's offsets kept and turned; m09_b's LOOK_AT in world axes and its end;
  e16_failure's LOOK_AT alone, turning the camera toward its chopper from where it stands; an attachment
  whose child isn't bound idling until it is; LOOK_AT alone adding its offset to the child's own place;
  m01_a's camera kept before Tex as he walks and turns; FUN_0028b000's
  frame; a moved spawn-trigger's copy made where it is).
  * **e40's dropship** (the e40 recipe above): the ship's track against take06's (471 moving samples) and
    take05's (466), the takes' clocks' start fitted: x within 0.19 / 0.18 m RMS, every sample listed
    within 0.02-0.25 m; the spawn-triggers at the ship + (11.46, -25.00, -1.21) against the takes' (11.5,
    -25.0, -1.2), then (11.52, -25.00, -0.21) against (11.6, -25.0, -0.2) after the keys' turn (in the turn,
    34.9 s: -0.80 against -1.0); its end (-145.5, 30.1, -12.4) at 55.14 s against the takes' 55.1, and it
    stays. The four pairs at 24-27 s: the enemies on the ground (y 26.8) at (67.9, -24.9), (60.8, -24.3),
    (53.9, -23.7), (46.7, -23.0), 8.1-10.5 m under their triggers, the beams at the fx points. Frames against
    take06 (the plateau, Brutus facing north) at 25.0, 26.5, 28.0, 29.5, 31.0, 33.0 s: the ship crosses the
    top of the view right to left at the same times, the violet beams stand at the right edge from about
    25.4 s in both, three at 26.5-28 s, one at 29.5 s, none by 31 s. The demo's follow camera is pitched
    lower than the take's, so the ship sits a little higher in its frame. The engine loop starts at the
    ship (214.6, 67.2, -34.1) and stops at 55.161 s.
  * **m01_a's FOV_camera_0** (take02 v 29.5-31.8 against the demo's 19.8-22.0 s): the same shot, Tex's
    face from below and in front, his chest, the gun at the lower left, the missile rack at the right,
    the eyes at 0.52 of the frame's width against the demo's 0.55. The log: kept at (0.021, 0.725,
    -0.896) in Tex's frame (his root node, his idle's 1.19 m over his feet).
  * **m09_b's camera_startup_02** (take03 v 66.0-69.8 against 3.3-6.9 s): the marine from behind and to
    his left, centred on his hips, the green orb top right, the ribbed ramp on the right; his size
    within 5% of the take's (the tester's measure, head to belt). After the attachment's end (6.532 s)
    he runs away in both shots. Read on his feet, the shot had his legs alone in the top of the frame;
    with the attachments on characters a frame behind (before `ride_characters`) he was farther off and
    smaller than the take's.
  * **e16_failure's Final_cam** (unfilmed: `BF_MAP=e16 BF_SCRIPT=e16_failure,1 BF_SCRIPT_TRACK=1`, against
    main's): main's camera keeps path9's own turn and the chopper never comes into the shot (main moved
    no object); the branch's turns after fv_chopper_nondestory_0 from where it stands on path9 (its
    yaw 57.4 at 1.1 s, 65.4 at 4.1 s as the chopper climbs off path6's start), the chopper rising
    behind the tower at 2.5 s, in the middle of the shot at 4.5 s and passing over it at 6.5-7.9 s.
  * **Regressions** against `bf_play_ba7f7f5.exe` (main's), the same hooks: the tutorial's opening (70
    frames, every 6th), e34's opening (65), e40's opening (65) and m09_x's (42) are the same pixels;
    m01_a (69 of 690) differs in its FOV_camera_0 shot (19.458-22.375 s, the camera now on Tex) and, after
    it, by single glow particles of the level's placed effects (at most 658 pixels, 0.034 of 255 on the
    mean: the camera's place in that shot changes their distance LOD, so their particles run differently
    after); m09_b (50 of 300) differs in its camera_startup_02 shot (3.0-7.0 s) alone, the damage plate on
    `path_bugs` changing nothing in sight.
* **Looped scripts (#443)**, against `todo/443-looped-scripts/` (take01-take05: the retail game under a
  tap, laps by the app clock) and the leads' reading of default.xbe. The demo ran with `BF_MUTE=1
  BF_BACKGROUND=1`, 15 frames a second, so a lap is 85 ticks (5.667 s for the 5.638 and 5.613 s scripts)
  or 451 (30.067 s):
  * **m09_b's swarm** (`BF_MAP=m09_b BF_COMBAT_LOG=1 BF_SCRIPT_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=2300
    BF_CAPTURE_EVERY=2300`, 153 s): `m09_b_bug_path` "plays looped" at 0.00 s and laps at 30.00, 60.07, 90.13,
    120.20 and 150.27 s, each at 30066 ms of its 30051 ms; the swarm's sphere passes the squad five times,
    Brutus's 30 hits (12.0 hp) at 24.13, 54.20, 84.27, 114.33 and 144.40 s, 30.06-30.07 s apart (take05's
    laps: 30.06-30.07 s by the clock; its hp drops once a pass, 30.0-30.3 s apart); every pass is the
    first's (Flint 23-25 hits, Tex 18, Hawk 12-13: the same path, the same sphere).
  * **m01_a's Brutus** (`BF_MAP=m01_a BF_TEST_GOTO=18.34,-11.83,18.34,-11.83,96.0`: the plate that spawns him,
    100 s): `m01_brutus_idle` plays looped at 0.07 s with him held and laps 17 times in 96 s, 5.667 s apart (take01
    / take02: 5.64-5.68 s), a 104 beginning the idle each time; he stays held and in his cage as the game's
    does (his spawn point is inside a solid cage, take01's note). The look at the restart: with a test
    camera inside the cage (`BF_SCRIPT_CAM=0.07,-4.3,86.4,-13.5,90,0,100 BF_NO_FADE=1 BF_CAPTURE_EARLY=1
    BF_CAPTURE_EVERY=1`, 215 frames) the difference from one frame to the next is 0.26-0.4 of 255 on
    the mean through the idle and **0.70 at lap 1's frame 94 and a step from 0.26 to 0.52 at lap 2's frame
    179** (two frames after the log's lap: the capture's latency), the whole creature changing a little
    and then moving at about 0.5 for a dozen frames. The tester's reading of the same: the pop is **mild**,
    lap 1 at 1.3-2.4 times the idle's own motion and laps 2 and later with no distinct pop, where the
    game's is a large jump of the arms in with a drift back over about a second, from lap 2 on ("Not
    done"). Before the change the restart was a smooth ramp over ten frames.
  * **m05_a's outcasts** (`BF_MAP=m05_a BF_SCRIPT_LOG=1 BF_TRIGGER_LOG=1 BF_TEST_HEALTH=99999
    BF_TRIGGER_FIRE="h_016e040c,10,0.5;h_f16b8b59,ENTER_DETECTOR,2"`: the router's CALCULATOR signal
    spawns meancast_5, outcast_3 and meancast_6, the plate's ENTER_DETECTOR sent by hand (take03's own
    staging: the plate faces a tree) the shaman and meancast_4, whose OPERATED plays the script looped at
    2.00 s). With the level's own barrels (1 hp) the outcasts' fire breaks `fo_barrel_burnt_1` at 2.60 s,
    the router's DESTROYED is a command 4 at once ("ends: ... 115 releases its aim target", the four
    111s let go, the five released) and there is no lap: take03's early cases (0.90, 1.37 and 2.75 s).
    With `BF_SCENERY_HP=100000` and `BF_TRIGGER_FIRE=...;@fo_barrel_burnt_0,DESTROYED,31` added (take04's
    staging) it laps at 7.60, 13.27, 18.93, 24.60 and 30.27 s, each lap 5.667 s apart and each with the five
    115s' targets released at the lap and set again 0.008-0.068 s later (the 111s' fire not let go); the
    barrel's DESTROYED at 31.00 s ends it as take04's (all the aim targets released, the fire let go, the
    holds released) and no lap follows in the 17 s that were run on. With the DESTROYED at 30.40 s, 130 ms
    into lap 6 and before its 111s begin, all five outcasts' fire is let go all the same (the earlier laps'
    entries).
  * **The unit tests** (`play_script.rs` `loop_tests`): a 0.5 s script of a 115, a 111, a path and a 113 at
    0.2 s laps at 600 ms, not at 500 (strict end); the lap drops the 100 ms overshoot (the next frame
    is at 100 ms), puts the path's target back at its start in the lap's own call, releases the 113's
    look and sets the 115 again, and lets go of neither the fire nor the hold; a command 4 lets go of
    everything and the laps stop; a command 0 ends at 600 ms and clears the flag of a looped script.
  * **Regressions** against `bf_play_9a8efbd.exe` (main's), the same hooks (`BF_SCRIPT_LOG=1` only), every
    frame captured: the tutorial's opening (90 frames), e34's (150 frames, and 380, which holds the
    startup script's end at 23.07 s), sdm_e34 (90), m09_b's first 8 s (120, with the swarm's script playing
    looped) and m01_a (240, the intro) are 0 frames different. (The strict end test differs from the old
    `>=` only for a time exactly at the length: none came in these runs.) Again after merging main's 494f291
    (#499's run speed) against `bf_play_494f291.exe`: the same five, 0 frames different; m09_b's swarm for
    67 s passes the squad at 24.13 and 54.20 s (Brutus's 30 hits each time) with the script lapping at 30.00
    and 60.07 s, where main's has the one pass and ends at 30.00 s. And after merging main's 99cd2b9 (#500's
    119 hold) against `bf_play_99cd2b9.exe`, with this round's review changes: the tutorial (90 frames),
    e34 (380), sdm_e34 (90), m09_b (120), m01_a (240) and m09_x (200) are 0 frames different; m09_b's swarm
    for 67 s laps at 30.00 and 60.07 s and passes the squad at 24.13 and 54.20 s (Brutus 30 hits, Flint 23,
    Tex 18, Hawk 12, each pass the first's) where main's has the one pass; and m05_a's chain
    (`BF_SCENERY_HP=100000`) laps at 7.60, 13.27, 18.93, 24.60 and 30.27 s, a command 4 at 31.00 s ends it
    with no lap after, and one at 30.40 s lets go of all five 111s.
* **A camera's vision mode (#783)**, against the build before it (the same commit without the change),
  `BF_MUTE=1 BF_BACKGROUND=1`, by `tools/capture_diff.py frames` and by eye. No footage of m01_b's opening is
  in `todo/` yet, so this is the code's reading, not checked against the game.
  * m01_b's opening (`BF_MAP=m01_b BF_TEST_PANEL=a,2 BF_SCRIPT_LOG=1 BF_SKILL_LOG=1`, 300 frames): pictures
    5-218 differ, camera_8's shots now in the Vengar view with Tex and Brutus both bright and the "Spirit of
    Vengar" panel over it (105-130); 0-4 (the fade from black) and 219-299 (the game's camera after the
    hand-back) are the same. With `BF_CAPTURE_EARLY=1 BF_NO_FADE=1` the cut's first picture (14) is
    already in the Vengar view, the follow camera's before it (9-13) unchanged. No red at either end;
    `BF_SKILL_LOG` has no Vengar on and both stamina bars at 100 throughout; the log prints "vision mode
    0 -> 2 (the script camera's own, no fade)" at the cut and "2 -> 0 (the game's camera again, no fade)"
    at 12.73 s.
  * Unchanged: the tutorial's opening (420 frames, every third), e34's (300, every third) and m01_a's
    (360, every third), 0 pictures different; Brutus's own Vengar on e34 (`BF_SCRIPT=off BF_CHARACTER=brutus
    BF_TEST_SKILL=1.5,6.0`, 120 frames: the view and its red fade at 1.60 and 6.13 s, a friend dim), 0
    different.
  * A cutscene with no mode over his Vengar (`BF_MAP=m01_b BF_CHARACTER=brutus
    BF_SCRIPT=m01_b_shaman_intro,3 BF_TEST_SKILL=1.0`, 300 frames, every third): camera_19 and camera_27
    now draw the normal view (pictures 48-243 differ: the build before kept the Vengar view), and the
    Vengar view comes back with the game's camera at 16.4 s, no fade; the pictures after it are the same.

## Not done, or not known

* The codes and event types the tutorial doesn't use (above, #232): 110 and 114 are not run; 104, 111,
  113 and 115 are (#391), ATTACH_ENTITY too (#392). LOOK_AT along a path is read as "along the path"
  (FUN_0028b000 from `up` and `front`), unchecked: no tutorial path has it.
* **#392's**: a LIGHT entity doesn't move (the 24 point lights the scripts hang on vehicles: m09_a, m09_b, m09_x and
  m09_c's grav riders, outriders and dropships; the demo's lamps are fixed) and an effect object isn't
  bound, where the game binds one (`Shrike_Spaceship_engines_*`, `farcast_in_*`, m09_b's bug swarms
  Bugs_0 and Bugs_1, whose effects the demo plays once at their spawn-triggers): both logged, their
  attachments begun and idle. A level object a script
  moves keeps its collision where the level places it (e40's dropship's 33 m over its start). Of the
  40 COMPOUND targets of the game's paths, 25 move now (e16's chopper 2, e34's flybys 2, e40's
  dropship 1, m09_c's M09_B_Ship_Takeoff 1, m14_a-d 19), unchecked against footage but e40's; the 15
  of m09_a, m09_b, m09_c and m09_x don't: their grav riders and outriders and m09_c's
  ev_shrikeDropship_0 / _1 are spawn copies of game-object templates that `spawn_copy` doesn't make,
  and m09_b's Bugs_0 is an effect object's copy (above). The damage triggers of the class h_1e966ec0
  (m09_b's `trigger_damage614`) run since #488 and follow their path. **The moment a PARENT_CHILD
  attachment takes its transform**: an event begun in a frame is updated again in that frame's
  typed pass, as the game's tick begins its due events and then updates every running one
  (FUN_0024e860, FUN_0024ec10); but the demo's attachment takes its kept transform at the frame's
  time, before that frame's path step, where the game's tick first brings the running events to the
  event's own time (the intermediate times of FUN_0024e860's list), so one begun while its parent's
  path runs keeps an offset off by up to a frame of the parent's motion, for good: a constant
  offset, not a lag (of the attachments the demo moves things with, none begins on a moving parent:
  e40's before its path, m01_a's on a standing Tex, m09_b's keeps no transform; a follow-up). `target_part` (a part of the parent's model)
  isn't run: no script has one. The beams' first frame can't be compared with take06's: both begin at the
  view's right edge.
* 105's walk was a straight line at its move mode's pace (#391) to each point, with guessed arrival and
  stuck rules; **#337 replaced it with the brain's route walk** (the game's: the event's points are the
  route, FUN_00036010 walks it at 2.0 m; `play_script_walk.rs`, [nav/script-walks.md](nav/script-walks.md)). What is
  left of it: the pause field (v0, 0 in all 60 events) isn't read, nor the brain's mode back at the
  arrival, nor the look at a point's object (a direction point has an orientation: the demo's walker faces
  its last step; m01_a's Tex has the same either way); a 119's hold cuts a walk under way since #500, but the
  later 119s' brain-on (m09_x_intro's 12.0 s) doesn't resume it; jump points aren't taken (m03_a_end's four walks, which a stopgap of the demo's, not the game's, walks in straight lines until the
  ledge pass exists, nav/script-walks.md). The squad types' cutscene run speed is the game's since #499
  (nav/script-walks.md). No tutorial character it names is in the world at the time.
* **#391's guesses** ("Clips, looks and the end of a script"). 104: the feral's half speed is
  unfilmed (shot 1b of the shot list); the modes 2-5 (ping-pong, backwards) are read from the code
  (FUN_00233d40, FUN_00233f80) and not played, the data having 0 and 1; what ends a clip: the demo
  drops it when the character's motion changes (one that lands on a moving character never starts)
  and fades to the gait's clip at its end, neither seen (take01's Brutus and take02's Tex both
  start a walk within 2.5 and 1 s of theirs); and the 1 s ease-in puts the deepest stoop of e34's
  Brutus 0.5-0.7 s after take01's (the tester's reading). 113: the head's speed (the aim record's damping 0.5 read as a share
  per game frame) and range, the facing the behind-the-face test uses (the body's: the game's is the
  AI sensor's frame, char+0x1b4 vtable +0x28), and that the body doesn't turn with it. The 119's
  v2..v5 flags (FUN_001268b0: char+0x7d8 bits 4-6, "puppet" mode: the character update jumps over its
  normal body at 0x11d0d3 with bit 4 set) aren't run, and whether a 113's head turn needs them is
  not read (take02 shows the turn without them). 115 and 111 (m05_a) are unfilmed. A script
  played again while it plays ends its events first (the engine's reset isn't read).
* A spawned squad member's controls can leak for one frame between its spawn and the 119 that
  holds it, where the two come in different frames (e40).
* Turning along a path of more than two keys slerps between the two keys either side. What
  the game does there (FUN_0016f080 with more keys; FUN_0016c5e0's eased segments on the keyed
  path) isn't read.
* The spawn and warp fade-ins (h_eeae96e7, h_0ede4719: 2 s on Tex and the marines; a warp
  without h_0ede4719 has 2 s, its constructor's, 0x200734) aren't drawn: they appear at once.
* The HUD's fade is the game's (1 - 2 x the bars' amount, #380); the power it's blended with
  is a fit (`BLEND_POWER`, "The letterbox").
* The level's start fades in from black (take01, take12). That isn't in the scripts: it is the
  session's level start (FUN_0007f960, a 1 s fade of the app clock), done in #266
  ([mission.md](mission.md) "A level's start"). The script event 120 (a fade of a colour, a way
  and a time: FUN_00069780 from 0x1761e5) runs since #390 ("The screen fade"), through the same
  `Fade::start_colour`, and a script's own 120 at its start replaces the level's 1 s one (e34's is
  2.0 s). Its colours are blended as a fit, not exactly: m09_b_startup's red fade has the
  letterbox's bars up to 18 early in R and the rest of the frame up to 22 late (the numbers are
  in that section); the stored-value blend is the follow-up of #379. A fade to a colour stays on
  the screen after its script's end until another fade starts or the map ends, as the game's one
  slot does; the two scripts that end on a white (m14_d_kill_HL, m05_c_ship_destruction) also end
  their level at once, whose black fade takes over (above), so none shows. No take has m14_d or
  m05_c: their order is the code's.
* The mission title card is done (#248, above). Its clock stops while the pause menu is up (the
  demo stops it with the game's clock: a capture of e34 paused at 4.1 s of play, where the card
  is about to fade in, shows it fading in after the resume and none during the pause, #40); not
  known: which of two co-op views gets the one card.
* The demo's characters are darker than the game's in the front-lit shots, and its follow
  camera is closer: both are the demo's own, not the cutscenes'.
* Take01's last two cuts come 0.18 and 0.30 s after the script's times while the first two are
  within 0.05 s. The demo cuts at the script's times.
* **Looped scripts (#443)** are done as the engine's lap ("Looped scripts"); what is left of them:
  * the player's **timed entries** (#441: a 111's per-tick fire request and the `ms` of a 113 and a 115, which
    the game ends at their own times, across laps) aren't made. What that costs in m05_a: from the third lap
    on (the script's 15 s) the game's earlier laps' 115s end at their own 15000 ms and release the target
    the lap in progress set, so each lap's last ~1.7 s has no aim target while the shooting goes on (take04's
    watch); the demo's outcasts keep theirs through the whole lap, and hold the fire from the 111 to the
    stop;
  * the demo's **hold rule** isn't the game's (#517): the game's start holds only the character a player
    drives ("The player", the start), so m05_a's five outcasts aren't held (take04: char+0x834 bit 0 at 0
    all along, they walk about with their brains on while the script aims and fires them) and m01_a's Brutus
    is held for good by his spawn's h_04d58c14 (take01), where the demo holds every bound character from the
    script's start to its stop: its outcasts stand still for the whole loop. The edge case: with the
    barrels broken before the plate (take03's barrelC was shot before the script began, and its command 4
    then did nothing), nothing sends a later DESTROYED, so the loop never stops, and the demo's held
    outcasts stand firing at nothing; the game's go on with their own brains. #517 fixes it (the hold
    rule, the spawn-triggers' hold flags, the script's aim and fire on a character no one holds);
  * the lap's **pop** of a 104's clip is mild in the demo (lap 1 at 1.3-2.4 times the idle's own motion in the
    tester's reading, laps 2 and later with no distinct pop), where the game's is a large jump of the arms in
    with a drift back over about a second, from the second lap on and none at the first (23 of 23 laps
    over take01 and take02). Going back to the clip's first frame doesn't give the game's; what does isn't
    read, nor why lap 1 shows none (the xemu notes guess that the clip's first begin hides it);
  * m09's grav riders, flyers, lights and the swarm's `Bugs_0` effect object (a spawn's copy the demo
    doesn't make, so its path idles, the damage sphere's moves): their scripts lap as any, but nothing in
    the world shows it, and the takes have none (shot lists D and E weren't staged);
  * a command 0 or 1 on a script that is **playing** releases its characters and holds them again
    (`update`'s restart), where the game's restart holds without releasing first (FUN_00174b30): m09's
    flyers and riders ask for it (their respawn and 30 s timers) while the script may still run;
    unchecked, no take has it;
  * the game's engine ends a script in the tick its time passes the length (state 4) and the player stops it
    on its **next** update (FUN_00174930 -> FUN_00174bd0, which releases the holds): the demo does both in the
    one tick.
* The patrols in the patrol shots walk their routes since #227 ([brain.md](brain.md)), by their
  walk clip's root in scripted play (FUN_0012cb40): the first patrol's leader passes its third
  point ~0.8 s later than in take07.
