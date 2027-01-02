*Part of [testtools/](README.md).*

## Captures, and checking that a run repeats (#240)

The testers compare runs frame by frame: a branch against main, input against none. That only
works if a run's frames are the same every time, and until #240 they weren't: two runs of one
build with the same hooks differed in the lava bursts' particles of the tutorial's opening, around
its wall sentry and in Brutus's teleport glow (a few hundredths of a level of mean difference in the
tutorial, up to half a level on sdm_e34), which hid small regressions and made every diff noisy.

* **The capture hooks** (play.rs `capture`, `frame_dt`; the recipes of the other pages use them):
  `BF_CAPTURE=<dir>` saves every frame as `<dir>/frame_NNN.png` at a fixed step and quits;
  `BF_CAPTURE_FRAMES=<n>` how many (200), `BF_CAPTURE_FPS=<n>` the step (15 a second),
  `BF_CAPTURE_EVERY=<n>` only every n-th (the simulation steps each frame, the numbers are kept),
  `BF_CAPTURE_EARLY=1` from the map's first frame, with no warm-up and no wait for the LOADING
  cover ([menu.md](../menu.md)); **its frames 0-7 are all at sim time 0 and frame n is at (n - 7) / 15 s from
  then on** at the default step (#337, measured on m09_x and m09_b: the `t=` column of `BF_GAIT_LOG`, or `BF_MOVE_LOG=frame`, gives a
  frame's time; a script's time is not n / 15). The run's first 60 frames are its warm-up, uncaptured; the
  frames start with the 1 s fade from black the game's level start makes (#266: `BF_NO_FADE=1`
  leaves it out). **New:** `BF_CAPTURE_FREEZE=<n>` stops the simulation from captured frame n on
  (the clock is held, as under a menu), so the frames after it are drawn from one state that
  doesn't change: they must all be the same picture, which shows whether the drawing itself repeats.
  Not at once, though: with `BF_CAPTURE_FREEZE=100` on the tutorial the frames keep changing for
  33 more frames (the effects settle) before they go static, so "all the same" holds only from
  there on (frame 133 here); compare the frames after that. Measured (190 frames, 89 pictures after
  the freeze): 33 differ from the one before them, the last of them frame 133, by 0.13 mean at
  most and mostly under 0.001, in the lava bursts' particles and faintly over the rest of the
  picture; `BF_STATE_LOG` shows the particle quads' places and those of two cameras that are
  children of the main one (and a quad on them) changing for those 33 frames while `t`, the
  effects and the lights have stopped at the freeze. What keeps them moving wasn't traced.
  The front end's captures (`BF_MENU_PRESS` with `BF_CAPTURE`: `menu_NNN.png`, `brief_NNN.png`) are
  made to repeat the same way. With `BF_SHOT_EARLY` (#381) the boot screen's frames repeat too (its
  pulse runs on the capture's clock), but what follows the boot (the movies, the menu) starts at a
  frame that moves with how long the data takes to read on its thread, which is real time.
* **The capture's folder and map** (#506's find): `BF_CAPTURE=<dir>` makes `<dir>` (and the folders above it)
  when the run starts saving (`make_capture_dir`, play.rs); a relative `<dir>` is made in the folder the run starts in (the
  recipes' `BF_CAPTURE=cap` from `viewer/` makes `viewer/cap/`, git-ignored). Before, a missing folder saved no frames, the run
  exited 0 and the only sign was Bevy's "Cannot save screenshot" error once a frame; a folder that can't be made is one error
  on stderr now. **A capture with no `BF_MAP` and no `BF_MENU_PRESS` plays the default map, `sdm_e34`, not the front end**
  (`wanted`, play_menu.rs: any `BF_CAPTURE` is one of the hooks that turn the menu off); only `BF_MENU_PRESS` captures the front
  end. Two hooks change what "the default" is: `--test` starts on the flat test map, and `BF_MOVIES` plays a briefing after the boot.
* **A capture never touches the player's settings** (#506, `play_settings.rs`): a run with `BF_CAPTURE` (or `BF_BACKGROUND`,
  `BF_DETERMINISTIC`, `BF_STATE_LOG`, or any `BF_TEST_*` / `BF_MENU_*` / `BF_END_*` / `BF_RESULTS_*` hook) reads and writes no settings file and
  runs on the defaults, the same on every machine (the system is asked for its language, and a test run ignores the answer),
  unless `BF_SETTINGS=<file>` names one. **An agent's run with none of those markers must set `BF_SETTINGS=none`**, or it reads
  the player's file. Checked: main's build against this one on the tutorial, e34 and sdm_e34, 90 frames each, with an empty
  `APPDATA` and with a player's file in it: 0 frames differ ([settings.md](../settings.md)).
* **Nor the editor's thumbnail cache** (#521, `play_thumbs.rs`): the same markers, `BF_SETTINGS` set (so an agent's sound or
  input check with `BF_SETTINGS=none` leaves it alone too) and any `BF_EDITOR_*` hook keep the browser's pictures out of the
  player's disk cache (`%LOCALAPPDATA%\BruteForceReloaded\thumbs`): a test run renders every picture it shows afresh, so two
  captures of the editor repeat whatever ran before them. `BF_THUMB_DIR=<folder>` gives a run a cache there (a cache test; a
  picture loaded from it shows a few frames sooner than one rendered, so compare such runs with the folder in the same state),
  `BF_THUMB_DIR=none` turns it off in any run. Under a capture the thumbnails' work counts frames, not the machine's time: 2
  models built a frame, a picture taken after 3 frames and shown then (not when its readback comes in, whose frame may vary), a
  picture read back blank turned to the cross 10 frames after that (the readbacks came in 3 to 5), a scenery archive read, the
  models built and the icons drawn in the frame that needs them, not on a thread (live runs build them on worker threads, #522;
  [editor.md](../editor.md) "Thumbnails and the grid"). **The
  scenery tool's own list and archive are threads a capture doesn't wait for** (`play_testscenery.rs`): two captures that open
  it can differ by a frame where they come in, so start what is compared after they're in (its list in about 0.6 s). Measured on
  main's build at #522, three captures each: the scenery grid (120 frames) 0 to 9 frames apart, the tools' run (seven
  tools in turn, the scenery's last, 105 frames) 15 to 23, m01_a's dump with the grid (165) 0 to 12, all in the frames where a tool's own
  thread's result comes in (the sky's and music's lists: frames 17 to 26 of the tools' run; the scenery's list and its
  ghost copy, 1 to 2 s after the tool opens, and the status message's end after them); the editor's NPC and objects grids, with
  no thread of the tool's, repeat.
* **What makes a run repeat** (`play_determinism.rs`): under `BF_CAPTURE` a run is made to repeat,
  with no switch to set. `BF_DETERMINISTIC=0` turns it off, to see how it was (1-4 and the app's
  clock below; the fixes of 6-8 stay, and the front end's and the match's clocks), and
  `BF_DETERMINISTIC=1` turns 1-4 on without a capture (the clocks stay the machine's).
  It costs no measurable time: a capture of 300 frames took 11-14 s of the tutorial and 11-12 s
  of sdm_e34 on the new build against 11-14 s and 12-16 s on the old one, the captured frames
  coming at 44-58 a second either way (other demos were running). Eight things made two runs differ, each found by comparing the runs' state (below) and a
  frozen simulation's frames, and each fixed:
  1. **bevy's indirect drawing** (on by default where the adapter can do it, and the cause of
     nearly all the difference): the GPU builds a view's instances with a compute shader (bevy_pbr
     0.16.1 `render/mesh_preprocess.wgsl`: `batch_output_index = atomicAdd(..)`) that gives each
     instance of a draw batch its slot in whatever order the GPU's threads reach the atomic, so
     the quads of one batch (consecutive see-through items of one mesh and material: the sparks of
     a burst, which overlap) are blended in another order every frame, and each blend rounds to 8
     bits. The tutorial frozen at frame 150 (`BF_CAPTURE_FREEZE=150`) and drawn 49 times:
     43 of the 48 later pictures differed from the first, 5 distinct ones in all, in the
     bursts. Every 3D camera is made with `NoIndirectDrawing` (a required component of
     `Camera3d`, `determinism::plugin`): its instances are still built on the GPU, each at the slot
     the CPU gave it, in the order the items are sorted. All 49 pictures are the same, and the
     picture is the old one's (the tutorial's frame 60: no difference). Building the instances on
     the CPU instead (`PbrPlugin::use_gpu_instance_buffer_builder: false`) repeats too, but draws the
     tutorial's terrain layers wrong, blue water and no ground (a mean difference of 40 from the
     old frames in the opening; why isn't known): don't.
  2. **bevy's parallel visibility check** (`check_visibility`): its `par_iter_mut` queues the
     visible meshes on one list a thread and joins the lists in the order the threads came, so the
     order of the visible meshes, which is the draw order of see-through items at exactly the same
     distance, was another each frame (with the instances in order, 0 to 3 of 300 frames differed
     between two runs, in the teleport glow; measured with the instances built on the CPU). The compute task pool has no threads (`TaskPoolPlugin`), so the
     thread that calls runs every task, in the order they were made.
  3. **Pipelines built on another thread**: bevy compiles a render pipeline on a worker thread the
     first time something needs it and skips the draws that use it until it's ready. The LOADING
     cover waits for those the level's meshes need (play_warmup.rs), but an effect's first layers
     are needed later: the tutorial's log shows a new mesh pipeline built as the lava burst starts
     (frame 88), and its first particle, a one-pixel speck, was missing in the frames the pipeline
     took to be ready: drawn from frame 91 in the build that compiles synchronously, from frame 92
     in a run of the others, and in one of about 60 runs missing from frames 94-99 as well.
     `RenderPlugin::synchronous_pipeline_compilation` builds a pipeline as it's queued, before the
     frame's draws. (A frame whose draws are skipped for a pipeline is a wrong picture whichever way
     it comes out, so the first frames of an effect differ from the builds before this change.)
  4. **System order**: with the schedules on several threads, which of two systems that don't
     conflict runs first varies, and with it the order entities are made in, their ids and the
     order commands apply in (with the compute pool on no threads, the UI's entities still got other
     ids in the two runs compared). Every schedule runs on one thread (`ExecutorKind::SingleThreaded`,
     `determinism::finish`).
  5. **The app's clock**: the capture steps it by its step each frame (`TimeUpdateStrategy`,
     `Time<Virtual>`'s `max_delta` let past 0.25 s for a step that long), instead of the machine's
     time. Reading it as an absolute time still depends on how many frames came before the
     capture (the boot's number varies), so what did counts from a fixed frame: the match's clock
     (`play_match.rs`: the simulation's steps), the squad menu's chevrons (`play_hud.rs`: from the
     capture's first frame, `app_clock`, less the time a menu held the HUD: `AppClock`, #40) and the front end's animations (`play_menu.rs`
     `menu_clock`: from the menu's first frame, as an exact difference of two times: with the clock
     at 10 s or at 14 s `now - opened` rounds differently in f32, which moved the sliding items and
     fading texts by a fraction of a pixel and the edges of their quads by 1-2 levels). The LOADING
     cover's time-out is the machine's own time (`play_warmup.rs` `Cover::started`). **The match's
     clock** (`play_match.rs`) therefore runs on the capture's steps: `BF_MATCH="0.1,-"` (a 6 s time
     limit) ends the match after 91 captured frames ("match over: 0 kills in 6.1 s"), where it
     ended at about frame 265 when it counted the machine's seconds (the frames came faster than 15
     a second), and the clock stops while a menu holds the frame (`frame_dt` is 0 then). Live play
     keeps the real clock (#929), which goes on while a menu's cover holds the game's clock, except,
     with one human, under a match's menus (the pause menu, the item list, Squad Command), where the
     match's clock stops too: Reloaded's own rule (#881, play_match.rs `stopping_menu`), so only a live
     run shows it (`BF_TEST_PAUSE`, `BF_TEST_ITEM_INPUT`, `BF_TEST_COMMAND`; the log's `match: the
     clock stops` lines). A match
     that ends shows its results screen (#217, [play/results.md](../play/results.md)) and stays on
     it until a button. Under a capture without `BF_MENU_PRESS` the run ends by itself 3 s after the
     screen is up and the last `BF_RESULTS_PRESS` press: the next frame is the first the capture
     leaves out (the log says `results: capture: the run ends here`; `CAPTURE_END` in play.rs stands
     in for `BF_CAPTURE_FRAMES` and makes `capture` save no more and quit after its usual idle
     frames), and no process is left open (#432). `BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH="0.1,-"`
     with `BF_CAPTURE_FRAMES=200` leaves 145 frames, the same in two runs. With `BF_MENU_PRESS` the
     capture runs on to `BF_CAPTURE_FRAMES`. **Every other way back to the front end under a
     capture without `BF_MENU_PRESS` ends the run too (#448)**: `BF_TEST_BACK` on its own, the end screen's QUIT
     (`BF_END_PRESS`), the last mission's post-movies, a pause menu's QUIT (a campaign's; a match's goes to its results
     screen, #217) and the results screen's X, Y and Quit (`BF_RESULTS_PRESS`) all end in the front end's `open_menu`
     with no zone to load (`LoadNext`), which, under such a capture, starts `CaptureEnd` (play_menu.rs): 21 idle frames,
     the same as `capture`'s after its last frame, one line ("capture: back in the front end ... the run ends here")
     and the quit. The front end's trips on the way to a zone (a briefing's hand-over to the zone, the pause
     menu's RESTART, a Clone Squad) carry a `LoadNext` and go on into LOADING and the map as before. Checked (sdm_e34 and
     the tutorial, `BF_MUTE=1 BF_BACKGROUND=1`, each exits 0 by itself with no `bf_play` left): `BF_TEST_BACK=100`
     (40 frames saved); the tutorial's squad death with `BF_END_PRESS="b@3;a@5"` (QUIT, its box's accept); sdm_e34 with
     `BF_TEST_PAUSE="esc@2;row:quit@3;a@6;a@8"` (the pause menu's QUIT; #448 counted three downs to it, which from
     #514's SETTINGS row to #760 landed on SETTINGS, and since #760 took AIMING off land on QUIT again where RESTART
     CHAPTER is hidden: `row:quit` picks it wherever it is); m14_d, the last mission, with its
     three primary objectives' states set (`BF_FLAG_SET="missions/m14/h_f17888a3/state=1;missions/m14/h_f2162083/state=1;missions/m14/h_ef3981bf/state=1"`),
     `BF_TRIGGER_FIRE="trigger_level_over109,USER1,1"`, `BF_END_PRESS="a@2;a@4"` (Continue) and `BF_MOVIES_SKIP=1` (the
     credits' 150 s skipped; without it the briefing's own capture ends the run at `BF_CAPTURE_FRAMES` + 20, as before).
     With `BF_MENU_PRESS` the run goes back to the front end as in live play, which that capture saves.
  6. **Counters that the warm-up frames move**: the number of frames before the first captured one
     changes from run to run (the pipelines compile on other threads, the LOADING cover waits for
     them), so anything that changes each frame, not each step of the simulation, is another value
     in each run: the muzzle flash's roll (`weapon_fx`, play.rs: another in every frame of a capture,
     seen only when a gun without a muzzle effect fires) and the effects' warm-up quads' countdown (`ale_fx.rs` `end_warm_up`, which sets
     when their entities go, and with it the ids that follow) count the simulation's steps now.
     The same count decided when bevy gives a mesh its `PreviousGlobalTransform`: only while a camera
     is active, and the LOADING cover keeps the main one inactive for a number of frames that varies,
     so the meshes made meanwhile arrived in their table in another order each run, and with it the
     order the view draws them in (`vis` in the `state` line; ties between see-through items at one
     distance are settled by it). Every mesh is made with it now (`determinism::plugin`, which has
     to run before the first camera or mesh is made: if one exists bevy refuses the registration,
     and the plugin says so in a warning and goes on with the old draw order, it doesn't stop the
     demo).
  7. **A map's order**: `effect_lights` made a light for each light effect in the order of a
     `HashMap`'s keys (std's hasher is seeded differently in every process), and bevy sorts lights by
     entity before the shader adds them up, so the order of the sum was another each run; they're
     made in the order the effects' particles were born. The characters' warm-up shells
     (`play_powerups.rs` `draw_shells`) were made in the order of a `HashMap` keyed by entity,
     another in every process too: the characters' order now. And a tie in a loader: the bone a rigid
     part is attached to (`bf/character.rs` `attach_rigid`) was the last of the bones with the
     most votes in a map's order; it's the lowest now.
  8. **Seeds from entity ids**: the grenade's trail and the Molotov's flame seeded their particles
     from their entity's index, and a loose body (a dropped gun, a thrown item) took the spin a blast
     gave it from its index (`play_pickups.rs`); ids differ from run to run (below). A grenade's
     trail is seeded from the simulation's time and the throw's own place, speed, type and side
     (`play_grenade.rs` `throw_salt`: two let go in one step, the AI throwers', play different
     trails), a Molotov's flame from the character and the simulation's time its bottle is shown at
     (each bottle a mutant lifts plays another flame), a body's spin from the number of bodies made
     before it.
* **A deathmatch's bots are drawn with a fixed seed in a test run** (#852, `play_bots.rs` `draw_seed`):
  the bots' characters are drawn at random from all 34 (the product owner's decision), and a real match
  draws with a seed of its own, so its bots differ each match; a capture, or a run with any other test
  marker (`play_settings.rs` `test_run`: `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG`, any
  `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` or `BF_RESULTS_*` hook), draws with `TEST_SEED` (852), so its bots are the same
  every run. The log's `bots: the draw's seed <n> (...)` line says which; `BF_BOTS_SEED=<n>` draws with
  another seed, `BF_BOTS_SEED=fresh` as a real match does ([menu.md](../menu.md#dm-slots)). A capture
  of a deathmatch with bots taken before the draw (`BF_DEATHMATCH=1` with `BF_MATCH`'s third value, or
  the front end's match) won't match one taken after it: its bots took the characters in turn, Flint,
  Brutus, Hawk ... (`BF_BOTS` names them, and its captures still match). Nor will a capture of any
  map whose characters start on its start points (the mp and sdm maps) taken before #852's last round:
  they faced down the points' +z then, half round from the game's -z (arena.rs `Arena::starts`). A
  recipe driven by keys from a start point goes the other way: vehicles.md's "chopper by the new keys"
  (sdm_e10, `BF_START=9`) took W, which walked away from fv_chopper_2 after the change, and takes S
  now, boarding at 1.93 s as before (its `BF_CAMERA_YAW=-2.48` never applied: `player_at_start` gives
  a start point's player the point's facing over it, so it is dropped). A run on an sdm map with
  `BF_TEST_GOTO`, which sets the player's own place and facing, differs from an older baseline too:
  `squad_at_start` still forms the squad round the turned start point, which shows only in the radar's
  squad blips (sdm_e34 `BF_TEST_GOTO=0,0,0,-20`: 45 of 45 frames, #852's review). The squad's start
  turns with the point too (`squad_around` stands it ahead of the leader, at half `FORMATION`'s
  spacing): on sdm_e10 with `BF_START=10` the three now start on the leader's other side from the
  hummer, which the hummer recipes put by "the squad's start beside the hummer's tail" (vehicles.md's,
  squad/heal.md's "In a hummer's seat", squad/squad-command-menu.md's). They still board with the
  player (within 12 m), from farther and into other seats: with the hummer at (20.2, -23)
  (`BF_TEST_VEHICLE_ENTER=1.5`) 8.2 to 10.6 m from the hull, Brutus in front, Flint back left and Hawk
  back right, where main 0417746c's stood 0.4 to 1.6 m off, Hawk in front, Brutus and Flint behind;
  with the hummer by E's placing 5.1 to 7.6 m (main's 0.4 to 0.5), two of the three swapped. That
  recipe's own events are main's (aboard at 1.33 and 8.40, out at 5.13 and 10.13); the recipes that
  record a mate's seat, its distance or the squad standing by the hummer record main's layout.
* **What still differs, and why.** *Entity ids*: bevy frees a screenshot's entity when the GPU's
  read-back of it arrives, which takes a varying time, and hands the id out again, so the ids of
  everything made after the first captured frame vary (with one screenshot, `BF_CAPTURE_EVERY=1000`,
  two runs' `state` lines, ids included, were the same). Nothing depends on them: runs with the
  ids shaken on purpose (a random number of empty entities made and freed every frame, a temporary
  hook) gave the same pictures and the same `state` lines but for the ids: sdm_e34's explosion
  run (4 runs of 200 frames), the tutorial's first patrol (3 of 200) and m03_a's Sentry throw
  (3 of 120), but that bevy sorts the point lights by entity before the shader adds them up, so
  their order (`lights.order` in the `state` line) follows the ids: it changed in one of the two
  m03_a comparisons with the ids shaken and in both comparisons of sdm_e34's firing run
  (`BF_TEST_FIRE`: the muzzle lights come and go) with the natural ones, in no run did a pixel
  differ, but a sum of lights taken in another order can round another way. `BF_STATE_LOG`
  shows ids as differences in `ids`. `BF_CAPTURE_EARLY=1` frames: the LOADING cover's length depends on
  how long the pipelines take, and so does the frame the level comes out of black at (the
  tutorial's first 60 frames, 3 runs: 54 and 51 of 60 differ from the first). Another machine, GPU
  or driver: it rounds otherwise, so the numbers below are one machine's runs. Sound isn't
  compared (`BF_MUTE=1` makes no sound entities). `bf_level` and `bf_viewer` aren't made to repeat
  (a single screenshot after a real-time delay).
  *A hummer's death scene* (#559, m08_b's ride kill, 130 frames) comes out in two versions that differ at four pixels (1 pixel in each of four
  frames, 7 to 9 levels), 4 runs of 8 each, with every `state` line the same and a frozen state drawn the same every time: not traced,
  with the recipe and what was ruled out in [play/vehicles.md](../play/vehicles.md#vehicles-7-a-hummers-damage-and-death-559) (Verified, "Open").
  *A match with bots on few threads* (#1071): the LOADING cover goes when the render thread's count of pipelines says so, and
  the main thread reads that count beside it (`play_warmup.rs` `probe` and `wait`), so now and then the warm-up is a frame
  shorter. Single-player maps came out the same, but a bot match depends on that number of frames (on which counter isn't traced):
  mp1 with seven bots gave the same 300 pictures, and other `state` lines from t = 5.07 s on. It was so in 3 of 47 runs held to two or
  three threads by `tools/heavy.py`, and in none of 44 without a limit. Before you compare two bot matches, look at the `f=` of their
  `state` lines: if it isn't the same at the same `t`, run one of them again.
* **A change to the crate's dependencies** can shift a capture by single pixels with no game code
  changed (#849: adding the `windows` crate as a direct dependency, with its features, moved one pixel
  on 7 to 10 of 60 mp1 deathmatch frames, by up to 9 of 255; main's code with only the branch's
  `Cargo.toml` and `Cargo.lock` moved the same pixels, the guess being that another dependency set
  orders the engine's systems slightly differently). A feature of a dependency doesn't show in
  `Cargo.lock`, so compare a branch that changes `viewer/Cargo.toml` against main built with the
  branch's `Cargo.toml` and `Cargo.lock`, not against main's stored exe.
* **The upload limit behind the LOADING cover** (#1058, [memory.md](memory.md)) isn't on in a run that is
  made to repeat (`BF_CAPTURE`, or `BF_DETERMINISTIC=1`). With a map's images sent 4 MB a frame, two
  captures of one build differed: across a RESTART MISSION of mp1 with three bots, by one pixel in 1 to 5
  of 300 frames, by up to 4 of 255. Without it they repeat, and are v0.2.2's to the byte. So a restart's
  cover stays up longer for a player than in a capture, where it takes 6 frames: 15 on mp1, 27 in
  sdm_e34's squad deathmatch and 32 to 33 in the campaign's e34.
* **Checking a build repeats.** Two captures of the same build and hooks, then:
  ```sh
  python tools/capture_diff.py frames <dir_a> <dir_b> [--list] [--save <dir>]
  ```
  prints one line (pictures compared, how many differ, the first, the largest and the mean of the
  per-picture mean differences); `--list` adds the differing pictures with where they differ and
  `--save` their difference x8 as pictures. For a run that doesn't repeat, the cause:
  ```sh
  BF_STATE_LOG=1 ... > a.txt     # and again for b.txt
  python tools/capture_diff.py state a.txt b.txt [-v]
  ```
  `BF_STATE_LOG=1` prints a `state` line each time the simulation reached (`BF_STATE_ALL=1`: every
  frame): `t` the simulation's time, `rnd` the shots' random state, `ale` and `fx` the particles and
  effects (count and a hash of their state, `ale_fx.rs` `AleDigest`), `lights` the point lights (as a
  set, in the order bevy sorts them and with their ids), `mats` and `meshes` the assets, `vis` the
  order the main view draws the meshes in, and for each kind of entity with a place (a hash of
  its component names, one `group` line says which) `n:set:ids:rows`, its count and hashes of
  the places as a set, with each entity's id and in table order. The tool pairs the runs' lines by `t`
  and says, for each field that differs, when it first did and how many lines: `*.ids` alone is entity ids
  (above), and so is `lights.order` on a line where the lights themselves (`lights.n`, `lights.set`) are
  the same and `lights.ids` differs (bevy sorts the lights by entity: the order follows the ids; the
  lights being made in another order each run looks the same here, so when `lights.order` is the
  only difference and the pictures differ too, look at the order the lights are made in). The
  tool labels both "entity ids" and leaves them out of its exit status; any other is a difference
  to chase, and `BF_STATE_DUMP=<group>` lists that group's entities. It reads only the first line of
  each `t`: `BF_STATE_ALL=1` prints one for every frame, and the frames where the simulation is held
  (the LOADING cover, a menu, `BF_CAPTURE_FREEZE`, the map editor's freeze: #192, [editor.md](../editor.md)) share a `t`, so for a frozen stretch compare the
  pictures with `frames`, not the lines. The flags (`--list`, `--save <dir>`, `-v`) may come anywhere
  among the arguments. A field that stays the same while the pictures differ points at the drawing:
  freeze the simulation (`BF_CAPTURE_FREEZE`) and compare the frozen frames among themselves.
* **When a build's capture moves by a frame with no change of its own** (#145). `BF_SCHEDULE_DUMP=1`
  (play_determinism.rs `schedule_dump`) prints, on the first frame, every schedule's systems in the
  order its executor runs them, a line each: `SCHED <schedule> <n> <system>`. Diff two builds'
  lines (`grep ^SCHED`): bevy orders a schedule from its whole graph, so systems added to `Update`
  can move unrelated ones. #145's six in `Update` put the bolts' hits after the chatter's update,
  and every hit reaction came a frame later than main's (the tester's e34 fight). They now run in a
  schedule of their own after `Update` (play_special_use.rs `SpecialUpdate`), and the fight's
  frames are main's again. A new feature's systems that don't need to be in `Update`'s order can go
  there as well, but they move its own the same way: #475's three turret systems there, unordered
  or chained after its last, `blade_look`, put `load_blade` and its sync point after `send` and
  `ring_hud`. They run in a schedule of their own after it (play_turrets.rs `TurretUpdate`), where
  every other schedule's order is main's to the system. So does #187's map editor selection
  (play_editor_select.rs `SelectUpdate`, before `PostUpdate`): its first build's system in `Update`
  changed the meshes' draw order (`vis`, 19 and 30 of 143 lines of two fights with the editor off,
  the pictures the same), and its system in `OnEnter(Playing)` moved 37 of that schedule's 73; its
  map-start reset is now a call from play_editor.rs `start_map`. So does #618's invincibility switch
  (play_invincible.rs `InvincibleUpdate`): its system in `Update`, with a `SystemSet` on an existing system to order it, moved 299 of 318 (the
  reviewer's count); the set alone, with the system already in its own schedule, still left 270 of `Update`'s positions
  different: an `in_set` on an existing system re-sorts `Update` by itself, so such an ordering needs no set. Its
  end-of-session system in `OnEnter(Menu)` is now a call from `leave_for_menu` (a system there could reorder that schedule too; not measured).
  So does #514's settings screen over the paused game (play_pause_settings.rs): its first build's three drawing systems in
  `Update`, and its input as a system in `PreUpdate`, ordered before the pause menu's by a `SystemSet` on that one, moved 83
  of `Update`'s 319 systems and 14 of `PreUpdate`'s 63 (with one more sync point there), though no capture showed it (sdm_e34's
  firing run was main's to the frame). Its drawing runs in a schedule of its own before `PostUpdate` (`PauseSettingsUpdate`),
  its input is a call from the pause menu's `input` (a `ParamSet` holds what the two share), its map-end reset a call from
  the pause menu's `end`; every schedule main has is main's to the system, and e34's fight with no menu opened is main's to
  the frame and to the `state` line, ids aside ([../play/pause-menu.md](../play/pause-menu.md)). `BF_SCHEDULE_DUMP=1` of a build
  against main's, schedule by schedule, shows such a move. The dump lists the schedules in an order that changes from run to
  run (a hash map's; the same build's two runs differ), so group the lines by schedule before the diff: `grep ^SCHED log |
  sort -s -k2,2` keeps each schedule's own order.
* **Verified** (this machine, `BF_MUTE=1 BF_BACKGROUND=1`, 1280 x 720, three runs of each, the
  second and third against the first; the numbers are the frames, or menu pictures, that differ
  in each comparison, and the largest mean difference of a frame, 0-255; "before" is the build
  at `071b883`):

  | Scenario | Before | After |
  |---|---|---|
  | tutorial, no input | 61, 65 (of 420; max mean 0.058) | 0, 0 (of 420) |
  | sdm_e34, no input | 39, 38 (of 300; max mean 0.462) | 0, 0 (of 300) |
  | sdm_e34, `BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1` | 45, 54 (of 200; max mean 0.018) | 0, 0 (of 200) |
  | sdm_e34, `BF_TEST_GOTO=0,0,0,0 BF_TEST_EXPLOSION=1` | 146, 144 (of 200; max mean 0.084) | 0, 0 (of 200) |
  | tutorial, `BF_TEST_GOTO=44,91,34.4,94.3` | 1, 2 (of 300) | 0, 0 (of 300) |
  | sdm_e34, `BF_TEST_GOTO=-44.4,15.5,-44.4,15.5 BF_TEST_THROW=1.0,0.1 BF_TEST_INSTANT_KILL=0` (since #842 add `BF_TEST_INV=Frag:3`: sdm_e34 starts with no grenade) | 86, 90 (of 200; max mean 0.019) | 0, 0 (of 200) |
  | the test map, `--test` | 0, 0 (of 150) | 0, 0 (of 150) |
  | tutorial mine field, `BF_NO_SQUAD=1 BF_TEST_GOTO=92.6,-68.6,92.6,-80 BF_TEST_GO_AT=100` | 0, 0 (of 150) | 0, 0 (of 150) |
  | tutorial first patrol, `BF_TEST_GOTO=89,-55,89,-55 BF_TRIGGER_FIRE=trigger_router_spawn_first_patrol,USER1,1` | 1, 0 (of 300) | 0, 0 (of 300) |
  | m03_a Sentry throw, `BF_NO_SQUAD=1 BF_TEST_GOTO=-185.7,-39.1,-185.7,-30 BF_TEST_GRENADE_TYPE=Sentry BF_TEST_THROW=1.0,0.1` | 9, 15 (of 150; max mean 0.071) | 0, 0 (of 150) |
  | front end, multiplayer path (menu frames) | 37, 11 (of 260; max mean 0.050) | 0, 0 (of 260) |
  | front end, campaign path (menu frames) | 54, 8 (of 470; max mean 0.038) | 0, 0 (of 470) |

  * **The same picture as before**: one run of the old build and one of the new, compared: the
    tutorial's 300 frames, 81 differ, at most 0.074 mean; sdm_e34's first 150, none; sdm_e34 with
    `BF_TEST_EXPLOSION`, 73 of 100, at most 0.061; m03_a's Sentry throw, 17 of 100, at most 0.071;
    the test map, none of 60; the multiplayer path's first 100 menu pictures, 13, at most 0.001.
    The old build differs from itself by as much (the rows above), so these are its noise. With
    `BF_DETERMINISTIC=0` the new build draws the old build's frames (the tutorial's frames 20, 40
    and 60: no difference).
  * **A capture of this build differs from one of an older build in two ways** besides the noise
    the old one had: a new effect or decal appears one frame earlier (the pipelines are compiled as
    they're queued, item 3: the old build's frame, drawn without the effect while its pipeline was
    still being built, was the wrong picture, and which frame it was drawn at varied), and the
    layouts that came from a seed differ: how the spin of a loose body a blast moves lies (item 8's
    new seed), the particles of a grenade's trail and of a Molotov's flame. A diff of a branch
    against main's old build should be read with that in mind; two captures of one build are the same.
  * **More runs**, every picture and every `state` line (ids aside) the same as the first run's:
    the tutorial's first 110 frames (4 runs), 700 frames, past the release (3 runs, no differing
    frame), sdm_e34's first 200 (3), its explosion run (4), the tutorial's first patrol (3),
    m03_a's Sentry throw (3) and the test map (3), with other demos and a build running on the
    machine; and 3 runs of the tutorial's 300 frames and 3 of sdm_e34's explosion run (200 frames)
    while twenty busy processes ran as well, the same (0 of 300 and 0 of 200 differ).
  * `cargo test`: 116 tests pass in the library and 440 in the demo (new in #240: the hash's
    published vectors and its bit and order sensitivity, the switch's rule, and after the review the
    grenade trail's and the Molotov flame's seeds and a registration bevy refuses; the rest of the
    growth from 430 is main's, #386). `cargo build --bins`: no errors or warnings.
  * **After the review's touch-up** (the build with per-throw and per-bottle seeds, main's #386
    merged in): the tutorial's first 120 frames, two runs, 0 differ; sdm_e34's thrown Frag
    (`BF_TEST_GOTO=-44.4,15.5,-44.4,15.5 BF_TEST_THROW=1.0,0.1 BF_TEST_INSTANT_KILL=0`, 200
    frames), three runs, 0 and 0; the Molotov Mutant lighting his bottle twice
    (`--test BF_TEST_SQUAD_PRESET=0.3,mutant_horde BF_TEST_SKILL=1.0,3.2,3.4`, 120 frames), three
    runs, 0 and 0. The tool's rule and arguments were checked with 15 throwaway checks on made-up
    logs and pictures (not kept in the repo): the exit status of `lights.order` with and without
    the ids, with the lights' set changed and with only some lines the ids', the flags first,
    between and last, `--save` with no folder.
