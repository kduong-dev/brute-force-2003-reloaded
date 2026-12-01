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
  cover ([menu.md](../menu.md)). The run's first 60 frames are its warm-up, uncaptured; the
  frames start with the 1 s fade from black the game's level start makes (#266: `BF_NO_FADE=1`
  leaves it out). **New:** `BF_CAPTURE_FREEZE=<n>` stops the simulation from captured frame n on
  (the clock is held, as under a menu), so the frames after it are drawn from one state that
  doesn't change: they must all be the same picture, which shows whether the drawing itself repeats.
  The front end's captures (`BF_MENU_PRESS` with `BF_CAPTURE`: `menu_NNN.png`, `brief_NNN.png`) are
  made to repeat the same way.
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
     capture's first frame, `app_clock`) and the front end's animations (`play_menu.rs`
     `menu_clock`: from the menu's first frame, as an exact difference of two times: with the clock
     at 10 s or at 14 s `now - opened` rounds differently in f32, which moved the sliding items and
     fading texts by a fraction of a pixel and the edges of their quads by 1-2 levels). The LOADING
     cover's time-out is the machine's own time (`play_warmup.rs` `Cover::started`).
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
     distance are settled by it). Every mesh is made with it now (`determinism::plugin`).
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
     gave it from its index (`play_pickups.rs`); ids differ from run to run (below). The effects are
     seeded from the simulation's time and the character, a body's spin from the number of bodies
     made before it.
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
  (above); any other is a difference to chase, and `BF_STATE_DUMP=<group>` lists that group's
  entities. A field that stays the same while the pictures differ points at the drawing:
  freeze the simulation (`BF_CAPTURE_FREEZE`) and compare the frozen frames among themselves.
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
  | sdm_e34, `BF_TEST_GOTO=-44.4,15.5,-44.4,15.5 BF_TEST_THROW=1.0,0.1 BF_TEST_INSTANT_KILL=0` | 86, 90 (of 200; max mean 0.019) | 0, 0 (of 200) |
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
  * **More runs**, every picture and every `state` line (ids aside) the same as the first run's:
    the tutorial's first 110 frames (4 runs), 700 frames, past the release (3 runs, no differing
    frame), sdm_e34's first 200 (3), its explosion run (4), the tutorial's first patrol (3),
    m03_a's Sentry throw (3) and the test map (3), with other demos and a build running on the
    machine; and 3 runs of the tutorial's 300 frames and 3 of sdm_e34's explosion run (200 frames)
    while twenty busy processes ran as well, the same (0 of 300 and 0 of 200 differ).
  * `cargo test`: 116 tests pass in the library and 430 in the demo (new: the hash's published
    vectors and its bit and order sensitivity, and the switch's rule). `cargo build --bins`: no errors
    or warnings.
