# The follow camera and the field of view (#126, #269)

`src/bin/play_camera.rs` (the rig: `Rig`, `update`, an object's `follow_object`, the wall test
`wall_test`, the body's fade `step_alpha` / `body_alpha`, the scope's re-aim `reaim`, the hooks),
`src/bin/play.rs` (`FOV_Y`, `fov_at`, `aim_ray`, `follow_camera`, `can_aim`, `clear_follow_yaw`),
`src/arena.rs` (`hull_triangles`, `hull_triangles_except`, `convex_meet`) and
`src/bin/play_stealth.rs` (the fade drawn). Sources:
`todo/126-follow-camera/` (`spec.md`, `leads.md`, the analyst's `answers.md` Q1-Q11, `notes.md`
and takes 01-21, each with the game's own memory of the follow camera logged at 20 Hz) and the
functions in [code-map.md](code-map.md) ("Camera"). Where the takes and the code agree the page
says so; a fit is called a fit.

The camera is default.xbe's follow camera: its update FUN_000702a0 runs each frame from the
parameters the character gives it (0x128280, the character's vtable +0x12c). It is not an orbit:
it looks along the character's aim from behind a leashed pivot at the head.

## Controls (keyboard and mouse)

* **The mouse turns the aim**, and the camera's view is the aim (the game's right stick). The
  pitch is held to +-60 degrees (FUN_0011e7c0; down to 85 in the first-person view, below). No lag and no rate cap: the game's camera may
  turn 360 degrees/s toward the aim (FUN_00073e40 compares the limit with half the rotation's
  angle), which never binds. **No zoom wheel**: the game has a fixed boom per character (the
  product owner's call).
* **WASD stays the demo's camera-relative free run** (the product owner's call): in the game the
  character always faces its aim, back-pedals and side-steps (take07). Out of #126.
* **Right mouse (hold, a gun without a scope)** holds the gun raised, its ready timer at 4 s or
  more (`FireState::keep_raised`), so the camera stays in as after a shot and eases out the
  game's way after the release: in full 6.3 s more, out by 7 s. A keyboard-and-mouse adaptation:
  the game has no aim without shooting.
* **Not done** (no gamepad): the stick's profile (answers Q4: x 1/0.85, the pitch at half the
  yaw's rate through (2 - x) x^2, the full-stick boost 1 / 1.075 / 1.15 / 1.375 / 1.87 / 2.5 at
  0.2 s steps, x 0.75 while the gun is raised, the dead zone ~0.29 a fit). The game's numbers
  are in the spec's G1.

## The field of view (#269)

* **70 degrees across the game's 4:3 picture, 55.413 down** (`FOV_Y` = 0.967138 rad): the
  levels' follow-camera archetypes' `fov` (70 in all 54 levels), halved into the view's +0x14 by
  FUN_0006e450 with the aspect held to 4:3. The takes' live read: fov 70.00, half vertical
  27.706; the radiation barrel and Tex's feet project where the picture shows them
  (`fov-check.png`). The demo drew 45 degrees down before, every view 1.27x the game's.
* **Any window keeps the 55.413 degrees down and shows more at the sides** (86.1 across at
  16:9): the window's central 4:3 (960 x 720 of a 1280 x 720 capture) is the game's picture
  pixel for pixel, the takes' black bars being exactly the extra width. The HUD is 4:3 centred
  already. A window narrower than 4:3 shows less than 70 across (the product owner's call).
* **The scope** narrows it by the level's zoom (FUN_0006c720: 2 atan(tan 35 / zoom) across):
  the L-Shot-75's 10 and 25 give 8.01 / 3.21 degrees across, 6.01 / 2.41 down (take15 / 16's
  zfov). `BF_SCOPE_LOG` prints each level's.
* **What follows by itself**: the lock box's and Hawk's refraction's scale (play_targeting.rs,
  play_stealth.rs: the game's view over the demo's, now 1), the crosshair's ray (6.0 degrees
  above the view's axis, was 4.74), the free, editor, death and Vengar cameras (`FOV_Y`), the
  cutscene cameras (already the game's: across / aspect). ale_fx.rs's LOD never read the demo's.
* The far plane stays the demo's 5000 m (the game's is the level's, 100-800 m): not this page's.

## The rig

* **Orientation**: the camera's frame is the aim frame (yaw, pitch; the game's char+0x5bc). It
  looks parallel to the aim, not at the character: at level aim Tex's head is 11 px below the
  centre, Brutus's lower (his boom's 7 degrees). The crosshair is CROSSHAIR_UP of the
  half-height above the centre (HUD y 192), so its ray is 5.996 degrees above the view's axis.
* **The pivot** (`wanted_pivot`, 0x128280): the character's x, z; its feet + its head's height,
  x 0.7 kneeling or going down to it (motion state 6 / 7 or 6 queued; take07: 30.577 = 29.187 +
  0.7 x 1.985). The head's height is "Bip01 Head" at spawn (FUN_0012f440 0x12fefe): the model
  posed by its idle's first frame on its root at the idle's root-height (`camera::head_height`):
  Tex 1.985, Brutus 1.559, Flint 1.645, Hawk 1.488 against the takes' 1.985 / 1.555 / 1.644 /
  1.487.
* **The leash** (FUN_00073710, 0.25 m) and **the height's dead zone** (FUN_00073970, 0.25 m)
  smooth it; the camera reads their **inner points** (cam+0x154, +0x17c; answers Q2): inside the
  leash the point follows by its time inside (less and less: a slow slope creeps), outside it
  catches up over 0.5 s with a weight of 2t a game frame, so at a steady run it is on the
  character and on a stop nothing jumps. The weights are the game's at its 30 Hz; a demo frame of
  dt takes 1 - (1 - w)^(dt x 30) of the gap (`game_frames`).
* **The boom** (`params`): the type's offset-walk (h_0d41e5f1: distance, elevation, yaw;
  FUN_0012eca0) x (1 - 0.4 pitch): Tex 3.9 m at 0.9 degrees, Brutus 3.4 at 7, Flint 3.2 at 1,
  Hawk 2.9 at 1.5. `BF_CAMERA_DISTANCE` overrides the distance (a test hook).
* **The boom of a type outside the squad's four** (#795, `Game::player_camera`, play.rs
  `camera_offsets`): the game reads the walk offset of whatever type the character is (0x128280),
  but only its players' types have a player's block: every deathmatch type's walk boom is 2.9 - 4 m
  (`CAMERA_BOOM_BAND`), the classes' the common `3.2 1 0` (character-types.md), while 137 of the
  data's 198 blocks are the campaign enemies' `1.55 10 0`, an AI's, never followed by a player's
  camera in the game; played, it puts the camera 1.55 m behind the head, 10 degrees up, and the body
  fills the lower half of the picture. So a type Reloaded lets the player play (a Reloaded squad's
  member, a test map squad slot) takes, in order: its own block where it is a player's; else that
  of the first player type (a deathmatch type of mp_common or a class, in load order) of its
  **character** (the same label: the campaign's Shrike Soldier takes the dm Shrike Soldier's 3.2 m
  at 1 degree, e01's Ugly Mutant the class's); else of its **body** (the same motion set: the Feral
  Meancasts take the dm Feral Colonist's 3.4 m at 7 degrees, `ms_feral_colonist`, as Brutus's and
  the ferals'; the Seer Slaves the Seer Follower's 4 m at 8); else **a guess** (`guessed_camera`):
  1.95 x the type's head height (the game's four's boom over head: Tex 3.9 / 1.985, Flint 3.2 /
  1.645 and Hawk 2.9 / 1.488 are 1.95-1.96, Brutus 3.4 / 1.559 is 2.18 with his 7 degrees) held to
  2.9 - 4 m, at 1 degree, with the deathmatch types' dead and snipe offsets. Of the data's 128 types
  (`BF_DUMP_TYPES=all`, its `camera:` line) 48 have their own player's block, 72 take their
  character's, 7 their body's (the three Feral Meancasts, m02_a's Lesser Priest, the Seer Slaves and
  m02_b's Seer Spy) and one the guess (m02_c's h_115268fc, a Shadoon head: 3.9 m, its head height the
  default 2.0). The squad's own four and every type with a player's block are as before. A donor has
  to be loaded: a squad deathmatch loads its squads' types, but a deathmatch as one of Reloaded's own
  tuned characters (#832: the Feral Meancast, the Lesser Priest and the Seer Slave of Select
  Character, whose campaign bases carry the enemies' block) has nothing of their bodies, so
  `load_match_squads` loads the `dm` types that give them a camera by the same test
  (`load_camera_donors`, `character_class::camera_donor`): the dm Feral Colonist, Seer Priest and Seer
  Follower, 3.4 m at 7, 3.5 m at 3 and 4 m at 8, as their squads' member types get (without them it
  was the guess: 3.03 m, 4 m and 2.9 m at 1 degree).
  `BF_CAMERA_LOG`'s spawn line says which a type got ("camera: Feral Meancast: a player's
  offset-walk [3.4, 7.0, 0.0] (..., the same body's (ms_feral_colonist): h_01208936
  [mp_common/sdm_feral] "Feral Colonist")").
* **The aim shift** (0x1284e1-0x1287fe): the boom gains 1.75 m x s x min(1, 1 - 0.4 pitch) along
  the crosshair's ray, s = clamp(1.5 x the shift timer, 0, 1). The timer (char+0x430) is held at
  3 s while the gun's ready timer runs (char+0x7dc: 4.1 s from a raise, kept at 4 or more by
  each shot; a skill's, Flint's targeting) or the scope is up, for the controlled character, and
  counts down after, 3x dashing. A motion that can't aim lowers the gun at once, the ready timer
  to 0 (FUN_0011e000: the crouch's transitions, a dash, a jump, a dodge, a dive, a slide, a throw,
  a reload, a weapon switch, death; `can_aim`, answers Q7 / Q11). So a tap keeps the camera in
  6.4 s and takes it out over 0.67 s; Tex's boom 3.915 -> 2.187 (back 2.174, up 0.244).
* **Walls** (`wall_test`, FUN_000718f0): seven points from the pivot: two straight back along the
  boom at its distance D, four at D / 2 turned 30 degrees either way, each pair 5 degrees above
  and below the boom. The world's triangles that meet their hull (GJK: FUN_00167c40,
  `convex_meet`, #275) are gathered (none: D); the hull at 0.75 D and 0.5 D is tested against them,
  the first clear one's distance taken; none clear: 0.4 m. No memory between frames. What it
  meets: the static mesh and the collidable objects as they stand (a closed gate's leaf),
  not characters or weapons (answers Q8), **nor the level's blockers** (the invisible walls round
  objects: the takes' camera passes e34's hangar blocker and the range spot's fence's).
* **"Meets" is the game's GJK** (#275): the triangle less the hull, with Johnson's sub-algorithm
  for the simplex's nearest point (FUN_00166c60), in f32, starting from the triangle's first corner
  less the wedge's first point. A search point that doesn't get past the origin is a miss, so is a
  101st round; four points round the origin are a meeting, and so is a search vector within
  0.033 m (its square 0.0011, 0x3c0278). That last makes a wedge a few centimetres short of the
  ground or a roof meet it, but only when the search closes in before it finds a separating
  direction: not a fixed margin. It's what cuts take13's boom looking up at the range spot (the
  wedge clears the ground there by less than 0.033 m: the exact test the demo had missed it) and
  take17's looking straight down in the hangar (2.5 mm under the roof).
* **The distance eases** to min(the wall test, D) along a cubic re-planned each frame
  (FUN_00070090), over 0.2 s moving out and 0.14 s moving in; a frame longer than that snaps. **The
  boom's direction** turns toward the wanted one by its angle x dt / 0.2 a frame (FUN_00073f90):
  the aim shift's 0.9 -> 6.4 degrees of Tex's elevation settles over ~0.6 s while the length
  settles in 0.25 s (take02).
* **Cuts** (Q9): a wanted place 10 m from the camera, or the cut flag (a new camera, a hand-over,
  a teleport, a script handing the view back), puts the camera there at once: the leash and the
  dead zone on the wanted pivot, the boom as wanted. The cut flag's frame ends there, no wall test
  (0x70339-0x70345); a 10 m jump's goes on to the wall test and eases the distance in from the
  whole boom. Every other character's camera is cut to its place every frame (the game's flag for
  a character no player controls), so a hand-over is instant (take21). The hand-over still turns
  the new character's heading to one the wall test leaves clear (`clear_follow_yaw`, the demo's
  choice: the game's hand-over with a wall behind isn't filmed).
* **A warp's cut** (#858's review, Reloaded's own): a warp-trigger's warp of the controlled
  character (play_triggers.rs `warp`: the teleporter pads, the campaign's warps) cuts the camera
  with the wall test that frame (`camera::cut_walled`, as the first-person view's suspension
  does). The game's warp sets no cut flag (FUN_00200480, nor the place calls it makes), so its
  camera takes the jump as a 10 m one: the wall test, and the distance eased in from the whole
  boom over 0.14 s, which may start behind a wall too (not filmed). Reloaded's plain cut put the
  camera in the rock behind 5 of the arenas' 30 pad destinations for a frame (mp6's three, mp7's
  top platform, mp8's (-51.4, -25.8)); a destination with nothing behind it within the boom gets
  the same frame as before. Verified with the player put on all 30 (the recipes and figures in
  [nav/graph.md](nav/graph.md#the-teleporter-pads-858-reloadeds-own), "The warp's camera"): every
  warp frame shows him at the new place; at 14 more the first frame is now the wall test's room
  where the plain cut showed the whole boom for a frame and eased in after; m04_a's campaign warp
  is main's to the frame.
* **Under the ceilings of the parked troop ship** (#983, [maps/troop-ship.md](maps/troop-ship.md), Reloaded's own), and of the
  Phoenix (#982): the wanted pivot is held 0.15 m under a face of the ship over the character (play_ships.rs `under_ceiling`), as
  the caves hold the eye. The pivot hangs at the head's height as he stands, and the Seer Priest's (2.74 m) is over
  the ceiling of the ship's cockpit (2.3 to 2.8 m): the camera hung over the ship's roof. Without that ship it is the pivot
  unchanged.

### An object's view: a turret's (#476)

`follow_object` runs the same rig for a view on an object instead of a character: the cut, the
leash and the height on the pivot, the boom's turn, the wall test and the distance's ease. The
object gives the pivot, the frame and the boom: a turret's answer to the follow camera, 0x22a610
([play/turrets.md](play/turrets.md) "Turrets 2"). The wall test leaves the target's own
collision out (`hull_triangles_except`): FUN_000718f0 hands the query the camera's target
(cam+0x148, at 0x71af6), FUN_0006ef40 keeps its scene node (+0x118), and the filter 0x6efb0 drops
every object of that node. A character's camera never needed it, since no character is met.

### A driven hummer's view (#556, demo-own)

`follow_chase` runs the same rig on a pivot and a turn its caller gives: the driven hummer's view
(play_vehicle_camera.rs, [play/vehicles.md](play/vehicles.md#vehicles-4-the-driving-camera-and-the-hud-in-a-vehicle-556)),
which hangs it over the hummer's roof and turns it behind the hummer's lagged heading. The leash and the
dead zone on the pivot, the boom's turn toward the wanted one and the distance's ease are the follow
camera's; these are the demo's own (`ChaseRules`): a cut (the cut flag, or a pivot 10 m from the last one: a
teleport, the map editor moving the hummer) runs the wall test, where the game's cut has none
(0x70339-0x70345); the pivot never hangs over a ceiling the caller gives (the wanted one held under it, and the
one the leash and the dead zone leave held there at once, the dead zone started again where it holds: their lag
left it in a low roof for up to half a second); a pull-in is the game's ease in (FUN_00070090 over 0.14 s), held
so the eye is never past what the sight line from the pivot leaves this frame (a function the caller gives:
the hummer's view's `sight_room`), where the first build took every pull-in at once; and the wall test is
`wall_test_in`, the same wedge with the steps, the floor and the placed objects to leave out given
(`Arena::hull_triangles_except_all`): the hummer's view tries eighths of its boom down to 0.4 m and leaves
out the hummer and the cargo standing in its bed. The follow camera's own `wall_test` is `wall_test_in`
with the game's 0.75 and 0.5, the 0.4 m floor and the one object (a turret's) or none, so nothing of the
body's or the turret's camera changed (#556's captures against main: e34, the scope, a death, the
tutorial, sdm_e34 and m03_b's turret, 0 pictures differ). Under a ceiling the hummer's view raises the
turn's pitch it gives so the wedge's top (`WEDGE_TILT`, shared for it) runs under the ceiling out to the
boom's end, and holds the pivot's height with it while a higher view would have less room
(play_vehicle_camera.rs `duck_for`, round 3): the game's camera only pulls in, and the hummer's 10 m boom
pulled in under sdm_e10's dropship left the view on the roof. The wall test reads the collision, as the
game's does, so where a model is drawn outside its collision the eye goes through what is drawn: sdm_e10's
dropship (its drawn hull up to 2 m outside it) and m08_b's tree, object 326 (its crown over its collision's
5 m), both in [play/vehicles.md](play/vehicles.md)'s #556 "Found".

### The scope

* **Its camera** (0x12887f-0x128ebe; answers Q1): a second rig, blended in by the scope's
  progress (char+0x7cc, 0 to 1 in 0.15 s): a pivot 0.5 m above the root node (the hips: the
  feet + the clip's root-height) and the camera 0.5 m straight behind it on the aim's axis, every
  character. The blend's boom then goes through the leash, the wall test (steps 0.375 / 0.25 /
  0.4 m) and the ease like any other. The demo's eye (0.45 up, 0.35 ahead) is gone.
* **The re-aim** (`reaim`; answers Q10): entering and leaving the scope the game keeps the point
  the reticle is on (the lock's, else the crosshair ray's within the gun's range, else at that
  range: FUN_00122fa0), relative to the root node, and while the scope button's lockout runs
  (0.425 s in, 0.45 s out at the update's two calls a frame) sets the aim's pitch so the
  crosshair's ray from the camera passes through it (FUN_0011caa0 0x11d0e6; the heading too when
  it lies more than 0.025 to the side). The view doesn't jump at the click. Under the hooks that
  set the aim every frame (`BF_TEST_GOTO`'s `BF_CAMERA_PITCH`, `BF_TEST_SWEEP`) the turn it gives is
  kept on top of theirs (`Rig::hook_turn`).
* **The body** is hidden while the zoom is above 1 (cam+0x4c bit 0).

### The body

* **Its fade** (`step_alpha`, FUN_0011be80): each frame, from the camera's view of the frame
  before, the share of the game's 4:3 screen its bounding sphere's square covers (FUN_0006d240:
  the centre in view space +- the radius over the depth and tan 35 / tan 27.7, clamped, (x1 -
  x0)(y1 - y0) / 4); under 0.6 the alpha is 1, from 0.6 to 1 0.65 - 0.15 (1 - ((1 - c) / 0.4)^2)
  (0.65 at 0.6, 0.54 at 0.8, 0.5 full). It drops at once and rises over 0.25 s. The guns the
  character holds and carries fade with it (answers Q6: 0x212d60 multiplies the same alpha).
  Drawn as Hawk's skin fade is (play_stealth.rs: the nearest surface blended in sRGB terms),
  for all four of the squad.
* **The sphere** [fit]: the game's is its scene node's (the union of the model's part spheres,
  answers Q5); the demo's union (`Character::bounds`) sits 0.13 m lower on Tex and misjudges 193
  of the takes' 3,190 steady rows (rms 0.10), so the fade takes a sphere on the scene node with
  radii fitted to the takes' alpha: Tex 1.28 (rms 0.0035, none misjudged), Flint 1.13, Hawk
  0.97, Brutus 1.0 (their pitch sweeps only: weakly bound).
* **Hidden** in the scope and with the camera within 0.15 m of its near plane (0x126bc0; the
  wall test's 0.4 m floor keeps it out of reach).
* **Another character between the camera and the one it follows** fades by its depth
  (FUN_00116340: |its depth / the followed one's|; `body_alpha`) [code only: take06 is too faint
  to measure]. The demo does it for the squad's four, whose bodies are made ready for fades; an
  NPC or enemy there is drawn whole.
* **Only through a follow camera** (#424). FUN_00116480 draws a character at its own camera's alpha (cover
  fade) only through the camera it owns (`ctx+0x8c` is the character's view, char+0x5e4; Ghidra's `param_1[0x179]` is that dword index); through any other camera it calls
  FUN_00116340, whose first tests are that camera's kind (`+0x54`) being 1, the follow camera's (kind 0 is
  the base camera, FUN_0006bb60; 2 the view manager's own, FUN_000723f0; a script, path or level camera is
  not 1), and its target (`+0x148`) being a character (its type, at +0xc then +4, is 3); it gives 1 when
  either fails. So while a cutscene's camera is
  the picture (`Cutscenes::camera_shown`) no body fades by the camera at all, neither the depth fade of a
  squadmate the path camera passes nor the followed character's cover fade: `body_alpha`'s `follow_view` is
  false and it gives 1 (play_stealth.rs `fade_bodies` passes it). Before, e34's opening path camera made
  Brutus and Hawk see-through (script time 15.4-16.8 s) where take01 (v 23.7-24.6) keeps them solid, and
  m09_a's startup made the far squad faint. Skills' own opacity (Hawk's stealth) is untouched.
  A turret's view is the same (#648): its camera is a follow camera (kind 1) on the turret, which isn't a
  character, so the target test gives 1 and the game fades nobody there; so does the hummer ride's view
  (demo-own: a follow camera on the hummer). `follow_view` is false while `turret_control::connected()` (a
  turret session runs) and while `vehicles::parks` and `vehicle_camera::picture_shown` (the ride is placed and its
  blend in from the body's view is over, or was a cut; the ride's own state, so the frame a script camera hands back
  is solid at once, and a free camera or the editor's flight over a ride or a turret fades nothing either);
  `fade_bodies` passes it. During the ride's first 0.6 s the picture is the body's follow camera blending in and the
  fade is as on foot. **The flag lags the picture by a frame**, at the turret's take-over and its end and at the
  ride's blend end (a cut-in has the same one frame): `fade_bodies` runs in `Update`, before `TurretUpdate` and `VehicleUpdate` place
  their views, so the first turret frame is still faded and the first on-foot frame after it is solid
  (the tester's runs: the turret's take-over at frame 45 and its exit at frame 76 on m03_b; on sdm_e10, whose ride starts with a blend, frame 14 is the blend's first frame, where the fade is on by design, and frame 22 its end, from which it is off). Not closed: it would move
  a schedule.
  Not modelled: on foot, the free camera and the map editor's flight fade as the follow camera does (the demo's
  own views, no game camera to copy).

### Moving cockpit (#1006)

After release the Atlas and Phoenix can descend more than a room height in a few frames.
When the player stands on that deck, carry the rig's vertical smoothing bounds, pivot and
follow view by the deck displacement after the ship moves. Independent cameras keep their
own view. See [the pilot exit check](play/vehicles.md#leaving-the-controls-in-flight-1006).

## First person (#268, #465, demo-own)

The follow camera is the demo's default and the game's only camera. P turns on **a first-person view** (the
character's whole body seen from its eyes, its head cut out),
which isn't the original's (it has none: [the code map](code-map/camera.md), `0x128280`, `offset-snipe`
is dead data); [play/first-person.md](play/first-person.md) is its page. In this file's terms it is the
rig with its boom run in to nothing and its pivot at the eyes (`camera::Eye`, handed to `camera::update`):

* `rig.distance` eases to 0 by the game's own ease (FUN_00070090: 0.14 s in, 0.2 s out), so P is a quick
  dolly into the head and out; `view`, the crosshair's ray, the scope's re-aim and the shots take the eye as
  the camera's place with no change of their own. The scope's blend runs from the eyes to its own rig.
* The leash and the dead zone are held on the follow camera's own pivot meanwhile (reset each frame), and
  the boom's direction on the type's, so P again is the follow camera easing out from the head as it was;
  scoped (the scope's progress above 0 with a gun in hand) they follow the scope's own pivot as in the third
  person and the camera's pivot is the eyes blended into it by the progress (no jump at either end). A view
  the character's death, a cutscene or the editor's flight suspends cuts the rig to the follow camera's place
  with the wall test (`camera::cut_walled`, `Rig::wall_cut`: the game's own cuts skip it that frame).
* The body's fade by cover (`step_alpha`, never under 0.5, and flipping between 1 and 0.5 with the pitch
  from inside the body's sphere) is held off: `rig.alpha` is 1. The body is hidden by distance
  (`hides_body_within`, the game's 0.15 m widened to 1 m on the way in and out of the view) and drawn again
  at the eyes (#465) with its head and neck cut out (each mesh clipped where the skin's
  weight on the head's bones is half, the cut closed with caps), its arms raising the gun into the picture.
* In the view the aim may pitch down to 85 degrees (`BODY_PITCH_DOWN` 1.48 rad, `pitch_limits`: the
  mouse, the hooks' autopilot), so the feet can be seen; up, in the scope (whose re-aim clamps to it) and
  everywhere else, the game's 60 degrees. A pitch the view leaves under 60 down (P off, or the scope taken,
  looking down past it) is held as the limit and eased back up to it (`ease_pitch`, `PITCH_EASE_TIME` 0.1 s;
  #465's first form snapped it 20-25 degrees in a frame), the hooks that set the aim every frame keeping the
  eased turn (`Rig::hook_turn`) as they keep the scope's re-aim, and giving it back when the view looks down
  again (`Rig::eased`: P off and on again under `BF_TEST_GOTO BF_CAMERA_PITCH=-1.4` once left the autopilot at
  -1.047; now back at -1.4 in the view, `BF_CAMERA_LOG`).
* The near plane is 0.03 m while the camera is at the eyes (0.1 otherwise: the game's).
* In a vehicle's seat (#1002) the eyes are the seated body's: `place_view` (play_vehicle_camera.rs) places the view of one who looks round,
  this rig that of a rider who shoots ([play/vehicles.md](play/vehicles.md#vehicles-the-view-from-the-seats-1002)).

## Test hooks

* `BF_CAMERA_LOG=1`: the camera every 0.05 s in the takes' watch-log order: the time, the feet,
  the aim's pitch and yaw, the smoothed pivot, the camera, the boom before the wall test (d'),
  the eased distance's target and itself (d190), the wall test's step (1 / 0.75 / 0.5 /
  floor), the ready and shift timers (t7dc, t430), the cover and the alpha (a72c), the scope
  level and the field across; each scope re-aim; each character's head height and model sphere
  at spawn. `BF_CAMERA_LOG=2` also prints the triangles the wedge meets. While a hummer is driven
  the ride's view has its own `vehicle camera:` lines (play/vehicles.md, Vehicles 4: the hummer's
  heading, the view's lag, the look-around, the pivot, the eye, the boom, the eye in the hummer's
  frame), and each frame of the blend back to the body's camera a `the hand-back` line.
* `BF_CAMERA_AIM_AT=x,y,z`: every frame the aim turns so the crosshair's ray passes through that
  point (`aim_onto`: the camera swings with the aim, so a few rounds), over `BF_CAMERA_PITCH` /
  `BF_TEST_SWEEP`. Within 0.001 m at 14 m (the e34 barrel from the range spot).
* `BF_CAMERA_PITCH` / `BF_CAMERA_YAW` (the start; with `BF_TEST_GOTO` the pitch is held), held to
  +-60 degrees (with `BF_TEST_GOTO` in the first-person view, down to 85: `camera::pitch_limits`); `BF_CAMERA_DISTANCE` (the boom's distance, every character); `BF_VIEW_YAW` (the
  drawn view turned about the pivot, the aim and controls unchanged); `BF_VIEW_AT=<x>,<y>,<z>,<yaw>,<pitch>` (#498: the
  drawn view from that world pose, the angles in degrees, + to the left and + up, the aim's ray, the controls and the first-person
  view's eyes unchanged (the crosshair's lock is picked in the drawn view, `update_reticle` reads `MainCamera`: use it with no target
  in view): the body can be looked at from one fixed place while the aim pitches, which the follow camera can't, as it
  swings with the pitch and from 60 degrees up is under the character. The shadow from straight above is
  `BF_VIEW_AT=<x>,<ground y + 3>,<z>,<the aim's yaw>,-90`: the picture's top is the aim's way).
* **The recipes in these pages from before #126** aimed with `BF_CAMERA_PITCH` on the old orbit
  camera (3.6 m back, looking at the hips from above): with the game's camera the same pitch puts
  the crosshair elsewhere (the camera at the head's height, the crosshair's ray 6 degrees above
  the view's axis). Re-aim one with `BF_CAMERA_AIM_AT` on the point it meant.
* e34's start runs a letterbox-trigger: with the opening played (no hook) it shows until 23.0 s. Under
  `BF_TEST_GOTO` or `BF_SCRIPT` it stays out since #571 (testtools/test-hooks.md), so captures with
  the HUD need no more than the hook; the older recipes' `BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05`
  (signal 12 is its STOP) does nothing now.

## Checked (against the takes' rows; e34 unless said, `BF_NO_SQUAD=1`, `BF_CAPTURE_FPS=30`)

Recipes: the range spot `BF_MAP=e34 BF_TEST_GOTO=-53.56,30.81,-53.56,30.81 BF_TEST_SWEEP=167.8
BF_CAMERA_PITCH=-0.0093` (Brutus `BF_CHARACTER=0` at -50.50,32.70 / 180.3 / -0.0147, Flint 1 at
-52.96,30.96 / 164.4 / -0.0199, Hawk 2 at -52.76,31.02 / 163.2 / -0.0165); the gate
`BF_TEST_GOTO=-55.2,Z,-55.2,Z BF_CAMERA_PITCH=-0.0185` (a goal 0.5 m on, `Z-0.5`, turns Tex's back
to the camera as in take04: a goal on the start faces him the other way); the hangar
`BF_TEST_GOTO=-59.61,6.86,-59.61,6.86 BF_TEST_SWEEP=-0.56` (take17's heading, -0.56 degrees:
the camera 2 cm to -x of the pivot at -1.047, as the take's; at heading 0 the 0.5 D wedge sits
2.5 mm under the roof's collision without meeting it and the boom stays at 2.767); with
`BF_CAMERA_LOG=1` and the letterbox hidden.

| What | The take | The demo |
|---|---|---|
| Tex at rest, the range spot (take01) | camera (-52.73, 31.19, 26.99), boom 3.915 | (-52.733, 31.191, 26.985), 3.915; the central 960 x 720 tiles with take01 v 2.0: the barrel, the cactus, Tex's feet on the bottom edge |
| The limits, +60 / -60 degrees (takes 01, 10-12) | Tex 1.700 (alpha 0.5) / 5.534; Brutus 1.482 / 4.824; Flint 1.395 / 4.540; Hawk 1.264 / 4.115 | the same, to the mm |
| Level, each (takes 10-12) | Brutus 3.420, Flint 3.225, Hawk 2.919 | the same |
| A tap (take02) | 3.915 -> 2.172-2.187 in 0.25 s; out from 6.4 s after the tap, done by 7.2 | 2.187 by +0.23 s (an undershoot to 2.161); out from 6.5 s, done by 7.4 (the press seen a frame late; the ramp itself 0.67 s as the game's) |
| The gate, Z 35.285 / 37.6 / 38.6 / 40.0 (takes 04, 19) | 3.929 / 2.947 / 1.964 (alpha 0.60) / 0.400 (0.50) | the same (alpha 0.61, 0.50); take04 v 6.9 / 9.0 tile with the demo's see-through Tex (at v 9.0 the take's head is larger: Tex is still stepping back there, motion 4, where the demo's stands; the camera is where the take's is but 9 cm higher, 6 of them the demo's ground and 3 the take's dead zone, still on its height from before the walk) |
| A tap with the gate behind (take20) | 0.40 -> 1.10, alpha 0.54, back to 0.40 at t430 ~0.65 | 0.40 -> 1.101 (alpha 0.53), back at t430 0.6 |
| Turning a full circle 1.1 m from the gate (take05) | 0.4 on [-56, +49]; 0.5 D on [-117, -57], [+50, +65]; clear [-134, +109]; 0.75 D [+100, +70] | 0.4 to -57.0 and from +55.5; 0.5 D to -117.0; 0.75 D to -126.6; clear to +105.8; 0.75 D to +71.0 (#275: each boundary within a row or two of #126's, -55.1, +53.6, -115.0, -126.6, +103.8, +69.0) |
| The hangar at -0.479 / +0.061 / +1.047 / -1.047 (take17) | 2.323 / 1.902 / 1.700 / 0.400, camera at -1.047 (-59.610, 31.375, 7.053) | 2.324 / 1.902 / 1.700 / 0.400 (#275), camera (-59.609, 31.377, 7.055) |
| Looking up at the range spot, +0.757 (take13) | 2.039 (0.75 of 2.719); a tap: 1.508, out from t430 0.66, a peak of 2.58 and back to 2.039 | 2.039 (#275; 2.719 before: the exact test missed the ground); the tap 1.511, a peak of 2.63 and back to 2.039 |
| A pitch sweep at the range spot (take01 4.1-5.3 s, 8.6-9.7 s) | cut (0.75 D) from +0.05 to about +0.43, then easing out toward D through +0.5 to +0.7, cut again by +0.8 | steady pitches: 0.75 D at +0.05 / 0.1 / 0.2 / 0.35, D at +0.5 / +0.6, 0.75 D at +0.757 / +0.9 / +1.047 |
| The beach, a tap (take09, e40) | 3.928 -> 2.20, alpha stays 1.0 | 3.928 -> 2.200, 1.0 |
| Flint scoped in the open (take16) | boom 0.500, zfov 8.01, pitch -0.018 -> +0.123 | 0.500, 8.01, -0.0177 -> +0.1230; level 2 3.21 |
| Flint scoped at the gate (take15) | pitch -0.019 -> +0.206, out -0.008 | +0.2119, out -0.0025; after it 1.482 m, alpha 0.57 (take 1.495, 0.58) |
| A crouch (take07) | the pivot down 0.6 m in ~0.3 s, up in ~0.4 | 31.093 -> 30.492 in 0.4 s |
| A dash after a tap | t7dc to 0, t430 down at 3/s (answers Q11) | the same |
| A run's start (take07) | the pivot trails 0.29 m, 0 within ~0.65 s | 0.43 m, 0 within 0.6 s: the demo's run accelerates faster than the take's (the leash itself gives the code's numbers on the demo's motion to the mm). **#345:** take07's stick of 0.7 was the game's WALK (mot 47, about 3.5 m/s: Tex's type walk is 3.6), not a run, so the row compared the demo's run with a walk; the demo's run now moves at the type's 7.8 (play.md "Ground speed") and its pivot trails 0.72 m at a start (0.48 m before: `BF_CAMERA_LOG=1 BF_CAPTURE_FPS=60`, Tex from the gate spot, `BF_ROOT_SPEED=1` for before), under 1 cm again 0.4 s after the peak; the demo's walk is still the clip's 1.6 m/s; no take of the game's run start exists |
| The hand-over to Brutus (take21) | the camera at his place at once, no ease | the same (boom 3.413) |

Checked again after main's level lights (#143, which relit e34, e40 and the tutorial): the
same numbers, and the tiles against take01 v 2.0, take02 v 3.0, take04 v 5.3 / 6.9 / 9.0, take09
v 3.0 and take16 v 3.5 line up as before; the tutorial's start (`BF_SCRIPT=off`) frames Tex as e34
does.

**#424** (a cutscene's camera fades no body; BF_CAPTURE at 15 fps, `BF_MUTE=1 BF_BACKGROUND=1`, the demo against
main 5b20d0c): `BF_MAP=e34` (the opening, 330 frames): Brutus and Hawk see-through in frames 216-260 before,
solid after, as take01 v 23.8 and 24.2 s shows them; m09_a (`BF_SCRIPT=m09_a_startup,0`, 450 frames): Hawk
faint before, solid after; m09_b's startup (300 frames): the far V-squad likewise. The tutorial's start (420
frames), `e34_flyby01` / `e34_flyby02` (300 each), `e40_shrike_dropship` and `m03_kingman_intro` (the last two
run without `BF_SCRIPT_LOG`, so not confirmed playing) show no difference; m01_a (1 frame) and
`tutorial_ending` (1 frame) differ by one frame each, not looked at. The follow camera is unchanged, 0 differing
frames: `BF_MAP=e34 BF_TEST_GOTO=-103,-96,-70,-96`, `BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3` and the
test map (`--test BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,0,0,-30`, Brutus between the camera and the leader), 240
frames each.

**#648** (no depth fade under a turret's or the hummer ride's view; BF_CAPTURE, `BF_MUTE=1 BF_BACKGROUND=1`, main 5682563 against this build): a squad mate in the turret's picture (e05) and in the ride's (sdm_e10) is faded on main and solid now: the recipes are in [play/turrets.md](play/turrets.md) (Turrets 2) and [play/vehicles.md](play/vehicles.md) (Vehicles 4). The follow camera is unchanged, 0 differing frames: the fade recipe (`--test BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,0,0,0 BF_TEST_WARP="0.5,brutus,0,2.2;0.5,flint,1.0,2.6"`, 90 frames), `BF_MAP=e34 BF_TEST_GOTO=-103,-96,-70,-96` (240), `BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3` (240) and the e34 opening cutscene (330). The ride's cutscene end (m08_b, `BF_SCRIPT=m08_b_boss_cam,2.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_FULL_SQUAD=1`, the body stood by the hummer, 270 frames; the script's hand-back at 16.73 s): a temporary print of the flag per frame showed `follow_view` false on t = 16.800, the first frame after the script camera, where the first build (reading `Chase::picture`, written by the last frame's `place_view`) gave it true for that frame; the print is not in the build.

**#795** (the boom of a type outside the squad's four; BF_CAPTURE at 15 fps, `BF_MUTE=1 BF_BACKGROUND=1`,
main 99ee79d against this build): on sdm_e34 (`--test BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3
BF_TEST_SQUAD_SLOT=0.3,me,<type> BF_CAMERA_LOG=1`, 45 frames each), the Feral Meancast (`feral meancast@e06`)
filled the lower half of the picture with its back before and is framed as the sdm Brutus is after (3.4 m at
7 degrees); the Shrike Soldier (`shrike soldier@m09_a`), e01's Ugly Mutant and m02_a's Seer Slave likewise
(40 of 45 frames differ for each of the four); h_115268fc (the Shadoon head) differs as much but shows no
body before or after, so its guessed camera is not checked by eye. Tex and the types with a player's block (McTavish, the Terrorist, the Subversive, the Red
Hand, the Militia, Gunthar Ghent, the Outcast Shaman, the Feral Outcast, the Feral Colonist, the sdm Brutus):
0 differing frames. A squad deathmatch as the Feral Outcast Pack's Feral Meancast (`BF_MAP=sdm_e34
BF_MATCH=0.5,-,0,13,12 BF_CHARACTER=2 BF_CAMERA_LOG=1`) frames it as a feral. The unit test
`a_player_camera_comes_from_the_type_its_character_its_body_or_a_guess` checks the order and the guess.

The unit tests (`cargo test --bin bf_play camera`) check the convex test (with a triangle 1.5 cm
past the wedge's tip meeting it and one 9.5 cm past not, #275), the wedge's steps against
a wall, the alpha by cover, the leash's catch-up, the ease's first step and the field of view.

A closed door is a wall to the wall test (#546): m01_b's hatch ([maps/doors-and-gates.md](maps/doors-and-gates.md)) has its leaf
1.5 m from the test spot `BF_TEST_GOTO=31.2,40,31.2,40,85`, not 16 m (that is its object's origin; the
leaf hangs 14.8 m out from it on a ring), so with the aim turned away from it the boom is blocked at
every step and the camera sits at the 0.4 m floor in front of Tex's face until the door's collision
opens (0.6 of its clip); then the boom eases out through the doorway and the camera is inside the
tree, seeing the leaf's dark back. The closed-leaf close-up is the game's rule (FUN_00152a50 takes the
collidable objects in their pose, FUN_000718f0); the way in past the sliding leaf is not wholly: the
demo's door collision is one flag (rest pose until 0.6 of the clip, then none), where the game's
wedge would keep meeting the leaf as it slides (#267 item 2, which owns it). The shut hatch at the
doorstep exists only through the test hooks: the plate that opens it is on the route 22 m before.
Left as is: `BF_CAMERA_LOG=2` prints the leaf's
triangles as the ones the wedge meets, and the repro's 110 pictures are identical to the build
before the ticket (no code changed).

## Not matching, not done

* **Blockers are left out of the wall test** on the takes' evidence (the hangar and the fence);
  which object class keeps them out of the game's camera world isn't traced (the mask's types 15 /
  19 / 24, or no collidable flag).
* **Within millimetres the heading decides**: the hangar's 0.5 D wedge meets the roof at take17's
  heading (-0.56 degrees) and not at 0; the demo's ground and roofs are the game's collision, so a
  spot where the game's camera and the demo's disagree by one step may be a few millimetres of
  heading or pivot.
* **Blocked** (not filmed; the spec's S1-S6): the wall test in the scope, the hand-over with a
  wall behind, a run along a jagged wall (whether the steps hunt: no hysteresis in the code), the
  scoped turn rate, the others' depth fade, Brutus's and Hawk's tap.
* The demo's own: the pose after a shot (`aim_hold`, 0.7 s) where the game holds the ready pose
  the ready timer's 4 s (take02: the gun lowered between 6.5 and 8.0 s after the tap); a gamepad.
* **A type outside the squad's four** (#795): Reloaded's own rule, not the game's (the game never lets
  a player play a campaign type): its character's or its body's player block, else the guess of
  1.95 x the head's height at 1 degree. No take shows the game's camera on such a type.
