*Part of [squad/](README.md), the former page `squad.md`.*

* **Death camera** (#249: the camera is `play_camera.rs` `update_dead`; what else a death of the
  controlled character does is `play_deathcam.rs`). The game has **one** death camera, and it is not a
  separate camera: it is the dead character's own follow camera in its "target is dead" mode
  (FUN_000702a0 at 0x70411), started by the character's set-dead function for **every** death of a
  character with a follow camera, whoever is left to take over (FUN_00112830 at 0x1129a9, FUN_0006f330;
  [code-map/camera.md](../code-map/camera.md)). Its numbers are constants in the code, not data: the
  character type's `offset-dead` (camera block `h_0d41e5f1`, element f13fb0c4, `3.5 5 0` for the squad)
  is read by nothing, so the demo's earlier reading of it (3.5 m up, 5 m back) and its fitted 60 degrees
  per second, aim point and wall rule are gone.
  * **The pivot is fixed**, at the place the character's scene node (the hips, `missile::root_point`: the
    feet plus the playing clip's root-height, 1.19 m for Tex standing) had on the death frame. It does
    not follow the body as it falls or is thrown (take05: the blast throws Tex out of the picture and the
    decal at his feet stays on its centre column for the whole orbit).
  * **The boom** is 3.0 m (0x6f636) tilted 5 degrees up (0x6f75b): the camera hangs 2.989 m out and 0.26 m
    above the pivot, looking 5 degrees down through it. It starts **straight behind the flat aim** (the
    aim's yaw with the scope's wander, no pitch: 0x10fbf0) and turns about the world's vertical at
    **1.25 rad/s, 71.6 degrees per second** (FUN_0006f780, [0x3a5260]), the camera travelling to its own
    right (its bearing from the pivot, atan2(dz, dx), falls). No pad is read: it can't be steered.
  * **It is the ordinary follow rig** (`camera::follow_object`, the one the turret's view uses): the pivot
    leash and the height's dead zone bring the pivot down from the head to the hips in 0.5 s, the boom's
    direction turns to straight back, the wall test runs with the 3.0 m (steps to 0.75, 0.5, then 0.4 m of
    it, as for the living) and the distance **eases in from the living boom** (0.14 s in: Tex's 4.1 m to
    3.0 m in about 0.25 s, with a 2 cm undershoot). So the death is **not a cut**: the game sets the cut
    flag only while nobody controls the character (0x70524), which is every squad member's camera, every
    frame. The frame's heading and tilt are the dead frame's from the first frame (the turn limit isn't
    applied to the dead, 0x70838). The camera starts the frame the follow camera first sees the
    character dead (a kill that lands later in the frame than the camera gets its view a frame later,
    as take05's did against its HUD).
  * **A first-person view** (#268) is suspended by the death and cut to the camera with its wall test on
    that frame (`camera::cut_walled`, the demo's own: the game has no first-person camera).
  * **A death in the turret's view** (#476) is a cut, unlike one in the open: while the turret has the
    player's slot nobody controls the body, so its follow camera has the cut flag every frame (0x70524),
    and the orbit is placed at once at the full 3.0 m with no ease from a living boom. The turret's view ends
    in the death's frame ("left after 1.27 s: the body is dead") and the camera cuts to the orbit in the
    next, the HUD back and its panels fading from the death ([turrets.md](../play/turrets.md), "The body
    dead").
  * **Not for the map editor's stand-in**, which counts as dead but has no body or camera
    (`on_death_camera`): it keeps the living path, so no orbit is made for it. And `camera::view` gives the
    orbit only while the character is dead: the test map's respawn hands the living one the dead one's rig,
    block and all, for a frame.

  **How it ends.** With a squad member left, control passes to the first living one at exactly 4.0 s (3.5
  s and the select widget's 0.5 s: reference recording `Friendly Fire 2 + Death Cam.mp4`, Brutus dies at
  frame 1700 and the cut to Hawk is frame 1940). With **nobody left** (the whole squad down, #41; the
  tutorial's lone Tex, #249's symptom: the old camera never started there; a lone character in
  deathmatch or on the test map) the same orbit goes on: through the squad-dead countdown (3.0 s) and the
  end fade (0.5 s) of a mission until the end screen cuts to the level's end camera
  ([mission.md](../mission.md); not in a test session, the map editor's: there the camera circles until
  the squad's respawn 4 s after the death, #615, [editor.md](../editor.md)), on the test map until its
  respawn 4 s after the death (#302), in
  deathmatch without an end (what ends it there is untraced).

  On the death frame a squad switch picked just before is dropped, so the 4 s run in full. A scope ends
  at once (no zoom easing out, the body not hidden as in the scope): the view is unzoomed on that frame,
  and the camera eases out from the scope's close boom as the living one does. The reticle goes.

  At 3.5 s the next living member's name appears over it, at its final size from its first
  frame, as in the recording (f1910 and f1911 are the same), as on a manual switch (**The name
  label**, #88). At exactly 4.0 s the squad switch cuts to that member's follow camera, and the
  name swells and fades across the cut. Keys 1-4 do nothing while you are dead.

  The hand-over, for a death or a manual switch, cuts to the camera straight behind the new
  character's facing, the whole body in view, as the recording's cut to Hawk does: the follow
  camera put at its place at once (#126: every character's camera is cut to its place each
  frame while no player controls it, so take21's hand-over to Brutus jumps without an ease;
  [camera.md](../camera.md)). If the follow camera's wall test leaves less than its whole boom
  there, the heading swings in 10 degree steps to the nearest one either side that leaves it
  (the demo's choice: the game's hand-over with a wall behind isn't filmed). The new
  character's aim, fire, walking and squad-AI idling (the leader's heading it turned to,
  kneeling) are dropped, so the cut is to the plain follow camera with them standing still.
  Standing a kneeling member up is the demo's guess.

  After the cut the follow camera is the game's ([camera.md](../camera.md)): turned toward a close
  wall its wall test steps it to 0.75, then 0.5 of its boom, then 0.4 m, and the body turns
  see-through as the camera comes close (#126, which took #89's walls in).

  **Walls.** The death camera's wall test is the living camera's, validated there (#126); nothing filmed
  shows it for the dead. Where the orbit meets rock inside the 3 m (sdm_e34's start, with the cliff at
  2.6 m) the camera is pulled in by the steps and can close to 0.4 m of the pivot for the part of the
  circle behind the rock, then comes back out: the demo's own old rule (never closer than 2.5 m, skipping the
  circle's blocked part with a cut) was invented and is gone.

  **The HUD through the death** (#86): the health bars' panel, the weapon panel and the item box fade
  out in 1.70 s from the death's frame and stay out for as long as the character is dead, the weapon
  panel showing its slot's no-gun icon and no count; the radar, the labels and the popups don't fade.
  The next member's HUD is whole on the hand-over's frame ([health-and-hud.md](../play/health-and-hud.md),
  "The HUD when the controlled character dies").

  Not done: the red (the health frame's blink through the fade, the hit's chevrons and the red wash:
  #142, #153), steering with the right stick (the game has none). (The red score popup, the death's
  "- 3000", is done: #176, [../play/cash-display.md](../play/cash-display.md); it is another's dark red
  and does not fade with the death's fade, as the HUD page says of the popups.)
  `BF_DEATHCAM_LOG=1` prints a line a frame while the controlled
  character is dead: `deathcam <name> t <s since the death> cam x y z node x y z pivot x y z d190 <eased
  distance> wall <the wall test's step> feet x y z select <a switch under way>` (the node is the fixed
  pivot, `pivot` the smoothed one the camera hangs from). `BF_TEST_DIE=<s>` kills the player once per level.
  A recipe that holds the aim for the camera under `BF_TEST_GOTO`'s autopilot: a goal on the line of the
  wanted aim and `BF_TEST_GO_AT=99` (the autopilot sets the heading toward the goal every frame, so
  `BF_CAMERA_YAW` is overridden by it).

  Verified (#249, 15 fps captures unless said; the circle fit is an algebraic least squares of the
  log's `cam` x and z, as the analyst's `circle_fit.py` does for the takes' 15 Hz watch logs):
  - **take05's death** (todo/28-tutorial: Tex alone at (32.67, 93.70) aiming along bearing -175.3 degrees;
    `BF_SCRIPT=off BF_MAP=tutorial BF_TEST_GOTO=32.67,93.70,12.74,92.06 BF_TEST_GO_AT=99 BF_TEST_DIE=1
    BF_DEATHCAM_LOG=1`): a fit of 62 rows from 0.4 s to 4.5 s gives the circle's centre on the node (to
    1 mm), **radius 2.989 m** (rms 0.3 mm; the take: 2.987, the code: 3 cos 5 = 2.9886), **-71.62 degrees
    per second = -1.2500 rad/s** (rms 0.02 degree; the take: 71.9 and take10's 71.0 of game time), the
    camera 0.261 m above the node (3 sin 5 = 0.261), and the start bearing 4.65 degrees before the first
    step against 4.7 straight behind the aim. take10 (Tex at (63.93, -94.94), goal (47.28, -83.86)): radius
    2.988 m, -71.63 degrees per second.
  - **The pull-in**, run at the game's frame step (`BF_CAPTURE_FPS=30`; at 15 fps one step is two of the
    game's and the ease runs ahead of it): the horizontal radius against the camera's angle from the start,
    take05 / take10 rows then the demo's at the same angle, with the log's 0.01 m steps: -8 degrees
    3.357 / 3.360 against 3.31 / 3.44; -12 degrees 3.093 against 3.08, -13 degrees 3.019 against 3.04;
    -17 degrees 2.981 / 2.983 against 2.980 / 2.977; the undershoot 2.968 / 2.969 against 2.969 at -21
    to -22 degrees; -26 degrees 2.977 / 2.981 against 2.974; -35 degrees 2.989 / 2.993 against 2.985.
    From -12 degrees on every row is within 0.02 m; the first two rows (-2 to -8 degrees) differ by up
    to 0.1 m, where the takes' own first rows differ by 0.4 m between them (one has the tilt's first frame
    with the distance not yet moved, a 15 Hz sampling's phase). The camera's height closes on the
    node's in about 0.5 s (the pivot's leash and dead zone), `pivot y - node y` 0.79 m at the first frame.
  - **The end with nobody left** (the same recipe, 150 frames): the orbit runs on through the countdown
    and the fade, frame 16 the death, the fade from frame 61 (3.0 s) and "SQUAD KILLED" with the end
    camera at frame 70 (3.6 s after the death; take05: 3.67 s).
  - **The hand-over** (`BF_MAP=sdm_e34 BF_TEST_GOTO=15.3,37,15.0,29 BF_TEST_DIE=1`): frame 15 has the
    reticle, frame 16 Tex dies, the view changes and the reticle goes; frame 69 shows "BRUTUS" (3.53 s);
    frame 76 is the cut to Brutus (60 frames after the death, 4.000 s), the name growing and fading across it.
  - **The scope** (`BF_MAP=sdm_e34 BF_CHARACTER=1 BF_TEST_SCOPE=1 BF_TEST_DIE=2`): Flint is scoped through
    frame 29; frame 30 is the unzoomed camera on the body, easing out from the scope's close boom to the 3.0
    m in about 5 frames.
  - **The test map** (`--test BF_NO_SQUAD=1 BF_TEST_DIE=1`): the orbit runs its 4 s, then "Respawned"
    (the lone death's respawn, #302); with the squad (`--test BF_TEST_DIE=1`) "BRUTUS" is up at frame 74
    and the camera is on him by frame 80 (the orbit's log ends after 60 rows, 3.93 s). **Deathmatch** (`BF_MAP=sdm_e34 BF_DEATHMATCH=1`, the same recipe): the orbit
    goes on past 9 s with nobody to take over.
  - **A first-person death against the cliff** (`BF_FIRST_PERSON=1 BF_MAP=sdm_e34
    BF_TEST_GOTO=15.3,37,19.4,46.1 BF_TEST_GO_AT=99 BF_TEST_DIE=1`): the cut frame's boom is 2.25 m, the
    wall test's 0.75 step (the log's `wall` column shows `Step(0.75)` on that frame, the cut's real one).
  - **A death in the turret's view** (#476's own-bypass recipe with `BF_TEST_DIE=12.0 BF_DEATHCAM_LOG=1`:
    `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
    BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6`, 250 frames):
    the view's end at 12.07 s, the orbit's first row at the full boom (`d190 3.000`, 2.989 m across, 0.261
    m up, `wall Clear`), the cut to it on frame 181, the hand-over after 60 rows (4.0 s).
  - Scenes without a death are untouched: `BF_MAP=sdm_e34` and `BF_MAP=e34` with
    `BF_TEST_GOTO=15.3,37,15.0,29`, 75 frames each, are 0 frames different from main's build before the
    change (`tools/capture_diff.py frames`).
* `BF_COMBAT_LOG=1` prints hits (each with its factors: the hit part struck, the own side's
  x0.7, the difficulty step; play.md **Damage**), an AI squad member's reaction to each hit (the
  events it posts, the draw, the dodge or why none: [hits-and-deaths.md](hits-and-deaths.md), #471;
  the "knocked down" lines are gone with the knock-down) and dives.
