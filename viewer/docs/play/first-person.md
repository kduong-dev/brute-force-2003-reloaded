*Part of [play/](README.md).*

# The first-person view (#268, demo-own)

**Not the original's.** Brute Force is a third-person game and has no first-person camera (below), so nothing here
is matched to footage and no take exists for it. It is the product owner's option: P turns it on, the follow
camera ([camera.md](../camera.md)) stays the default and the faithful view, and with the view off the game is the
one before it (0 differing frames against main, "Checked"). The code is `src/bin/play_first_person.rs`, with the
camera's side in `src/bin/play_camera.rs` (`Eye`, `pivot_with`, `hides_body_within`). Values that come from the
game's data say so in their comments (the head pivot, the scope camera's numbers, the `los` hardpoint, a gun's
mount in its hand); every other number is the demo's choice and is called one, the ones fitted by eye a guess.

## Controls and test hooks

| | |
|---|---|
| **P** | the view on and off, for the controlled character. In play only, and not under a menu or a stopped clock. **In the map editor's edit mode P is still the scenery tool's**; on the test map (`--test`, where P was the scenery tool's in play too) that menu opens on `\` in play now, and P in edit mode as before ([editor.md](../editor.md), [testtools/README.md](../testtools/README.md)). Bound to the key directly; **it moves to the action layer with #456** (the input epic #455), and no pad button is picked |
| **F7** | the view's body, `gun` or `arms` (below), and the view on. The two can be compared in one session |
| `BF_FIRST_PERSON=gun\|arms` | starts in the view, in that body (P then turns it off, F7 changes the body) |
| `BF_TEST_FIRST_PERSON=<s>[,<s>...]` | P pressed at those times of the controlled character's clock; `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7. A press that falls due while the clock is stopped is made when it runs; each map's start (`OnEnter(AppState::Playing)`: a level, a switch, a restart) starts the times again from 0, a hand-over doesn't |
| `BF_FIRST_PERSON_EYE=pivot\|los\|scope\|hand` | where the eyes are taken from (below); by default the pivot for `gun`, the gun hand's for `arms` |
| `BF_FIRST_PERSON_ARMS=clavicle\|upper\|forearm` | where the arms view's meshes are cut (default `forearm`) |
| `BF_FIRST_PERSON_FRAME="<class>=<x>,<y>,<z>,<length>[,<toe>];..."` | the gun view's framing, for tuning without a build: each class 0-2 a grip in the camera's space (right, up, ahead as -z, m), the length the gun is drawn at (m) and the barrel's toe-in (degrees) |
| `BF_FIRST_PERSON_AIM=<m>` | how far along the crosshair's ray the gun is aimed (default 24) |
| `BF_FIRST_PERSON_ARMS_GRIP=<x>,<y>,<z>` | where the gun hand's grip is framed in the arms view (the camera's space, m; default 0.19, -0.19, -0.56); `BF_FIRST_PERSON_ARMS_HAND=<s>` how fast the eyes follow it (default 0.30); `BF_FIRST_PERSON_READY=0` leaves the arms view's gun as the character carries it |
| `BF_FIRST_PERSON_LOG=1` | each change of state, each gun's fit (its reach, back and up) the first time, the arms' triangle count, and twice a second the eyes, the speed, the dip, the reload's, the kick, the wall's room and the muzzle in the camera's space (the gun view) or where the grip, the elbows and the hands are in the camera's space (the arms view) |
| `BF_TEST_KEYS="<s>,p"` | P through the keyboard path in a test session (`backslash` and `f7` are named keys too) |

The mouse look, WASD, the aim (right mouse), the shots (left mouse), reload, switch, the grenades (G), the scope
button and the HUD are as in the third person: **the HUD is unchanged**, the crosshair stays where it is (6 degrees
above the view's axis: the camera's ray through it is what the guns, the lock box and the throws aim by, from the eyes).

## What the game has

Read for this ticket (todo/268-first-person/leads.md; the code map's [camera](../code-map/camera.md) and
[AI](../code-map/ai.md) rows):

* **No first-person camera.** The camera types are the base camera and the follow camera and no third; the
  one first-person-like view is the **scope**: the follow camera pulled to 0.5 m behind a point 0.5 m over the hips,
  the body not drawn (0x12887f-0x128ebe). Each type's camera block ends in `offset-snipe` `0.001 0 0` (the camera on
  the head pivot), which no code reads (`0x128280`).
* **An eye point in the data**: every head part has a hardpoint **`los`** (h_0b51deb8; the name recovered by hashing), a
  point and a frame in the head bone's, which only the AI's field-of-view test reads (0x3d300). The squad's four
  have one, and all 20 deathmatch models.
* **No weapon view offset.** A gun is held by its `hand_attach` hardpoint on the hand's `right_hand`; the weapon
  data has no offset of any kind. The ready pose holds a rifle at the hip (the trigger hand 0.4-0.6 m under the
  head), which is why the arms view can't be seen from the head ("The own arms").
* A free-fly **debug camera** is compiled in and unreachable from the shipped menus (the leads, §1.5); the test tools
  already have a free camera, so nothing of it is used.

| Above the feet, m | Tex | Brutus | Flint | Hawk |
|---|---|---|---|---|
| the head pivot (char+0x48c = the demo's `head_height`) | 1.985 | 1.559 | 1.645 | 1.488 |
| `los` | 2.061 | 1.528 | 1.752 | 1.547 |
| `los` ahead of the root | 0.230 | 0.760 | 0.095 | 0.090 |
| the scope camera (hips + 0.5, 0.5 m back) | 1.690 | 1.480 | 1.557 | 1.397 |

## The eyes

The camera sits at the controlled character's eyes and turns with the aim the demo has (the mouse; the view is the
aim, as in [camera.md](../camera.md)). The eyes' place is one function (`FirstPerson::begin`), four sources:

* **`pivot`** (the default of the gun body): the game's head pivot, over the root node (so the spine's twist toward
  the aim doesn't swing it), x 0.7 kneeling with the crouch's share eased over 0.1 s (`EYE_CROUCH_TIME`), lifted
  `EYE_UP` 0.07 m and moved `EYE_AHEAD` 0.15 m along the aim's heading (the `los` point is 0.07 up and 0.14 ahead of
  the head bone for Tex, 0.09 and 0.12 for Flint, 0.07 and 0.11 for Hawk, 0.01 and 0.18 for Brutus: the leads' §1.3,
  rounded). **No bob and no turn of the head's**: the game built its pivot's leash for that, and the head bone bobs
  10-15 cm at a run (22 cm at Brutus's walk, 42 cm at his dash) and looks around by 38 degrees in the idle. The eyes are
  **kept off a wall**: a ray from the pivot along the heading, the offset held to what it leaves less
  `EYE_CLEARANCE` 0.25 m (the pre-#126 scope eye's guard, `git show e25467f^:viewer/src/bin/play.rs`, `camera_pose`).
* **`hand`** (the default of the arms body): over the pelvis, **where the gun hand's grip lands at `ARMS_GRIP`** in the
  camera's space (0.19 m right, 0.19 down, 0.56 ahead; the left hand's mirrored). Each frame the grip's place is
  taken from the pose (`grip_now`: the gun's mount in the hand, `HeldWeapon::in_hand`, and its trigger grip's point, both
  the game's) and the eyes' offset from the pelvis that puts it there, in the aim's turn, **filtered over 0.30 s**
  (`HAND_TIME`): the hand holds its place in the picture through the aim's pitch and the stance's changes, whatever
  the character's size or its gun's hold (the head, the scope camera or an offset from the pelvis each showed one
  character's arms and lost another's: Brutus's minigun is held at the hip and was out of the picture), while a
  stride's bob, a reload's dip and a throw's swing, which are quicker, show as the hand's own motion. The offset
  moves at most `HAND_RATE` 1.5 m/s, so a hand that reaches far from the ready pose (a weapon pickup's stoop to the
  floor) doesn't lurch the camera: the eyes dip about 0.3 m over four frames and come back. **While no gun is in
  the hand** (a pickup's release to its grab) **the offset stays as it was**; the pivot's eyes are only the first
  frames of a character that has been framed with no gun. The pelvis's height is filtered over the feet
  (`LOS_FILTER` 0.1 s), not in the world, so a jump or a fall is followed at once; the way across the ground is kept off
  a wall (`EYE_CLEARANCE`).

* **`los`**: the head's `los` hardpoint, its height over the root node low-passed (`LOS_FILTER` 0.1 s), its place
  ahead of the root the idle's, along the aim's heading, the same wall guard (Brutus's head is 0.76 m ahead of his hips).
* **`scope`**: the game's scope camera, `camera::SCOPE_PIVOT` 0.5 m over the hips and `SCOPE_BOOM` 0.5 m back along the
  aim, kept off a wall behind. From it the hands are in the picture in the ready pose only (the arms' first version).

**A change of the eyes' place glides.** F7 between the bodies moves the eyes about 0.77 m (Tex: 0.31 m down, from 2.06 m
over the feet for the gun to 1.75 for the arms, and about 0.7 m back: the eyes sit behind the grip), and the filters one
source kept mean nothing to the other (they start from where the eyes are, as a new character's do). So does the arms
view's first grip after the pivot's eyes (a gun taken into an empty hand with no offset framed before). `FirstPerson::begin`
carries the camera's place of last frame into the new one and takes the difference out over `SWITCH_TIME` 0.5 s by a
smoothstep: the largest step at 15 fps is 0.15 m, where the whole move was made in one frame before. A hand-over leaves
no glide: its camera is cut.

## The camera: through the rig

The eyes go **through the follow camera's rig**, not only onto the camera entity (`camera::update` takes an `Eye`):
the rig's pivot is the eyes and its boom nothing, so the one `camera::view` that the crosshair's ray, the shots, the
throws, the aim pose, the scope's re-aim and the lock box read gives the eyes, and the reticle and the shots can't
split. The boom run in to 0, the rig's distance eases by the game's own ease (FUN_00070090: 0.14 s in, 0.2 s
out), so P is a quick dolly into the head and out again. Meanwhile the leash and the dead zone are reset to the
follow camera's own pivot each frame, and the boom's direction kept on the type's, so P again is the follow camera
coming out from the head as it was. **Scoped** (the scope's progress above 0 with a gun in hand) the leash and the dead zone
follow the scope's own pivot as in the third person (the follow camera's pivot blended toward the scope's by the
progress), and the camera's pivot is the eyes blended into that pivot by the progress: at 0 exactly the eyes, at 1 the
third person's scope, so the scope going in and out doesn't jump (the leash parked on the follow camera's pivot started
the first scoped step from the wrong place and snapped back at progress 0: 0.15-0.4 m a frame; now at most 0.28 m, in
the scope's own few frames, where the third person's camera moves 1.2 m in one). The squad's other members' rigs are cut
to their third-person places every frame as before; only the controlled one is first person.

* **The near plane** is 0.03 m at the eyes (`NEAR`; 0.1, the game's, otherwise): the stock and the arms come closer than
  that. The projection is reverse-z, so it costs no precision.
* **The #126 fade** (`step_alpha`, never under 0.5, and flipping between 1 and 0.5 with the pitch from inside the
  body's sphere) is **held off**: `rig.alpha` is 1 while the eyes are used.
* **The body** is hidden by distance: `hides_body_within` (the game's rule, 0.15 m from the near plane, widened to 1 m,
  `BODY_OUT`, for the gun body on the way in and out, so the camera never shows the head's and the chest's insides: the
  body vanishes as the camera comes within a metre of the head and comes back as it leaves). The arms body keeps its
  body but for the scope.
* **The scope**: pressing the scope button takes the follow camera's scope view as it does (the camera blends from the
  eyes to the scope's rig by the scope's progress, the field of view narrows, the body and the guns are out of the
  picture, the scope frame is drawn); leaving it blends back, the gun view-model rising from below. Flint's second
  level too.
* **The low-health blur** (play_dof.rs): the game focuses it on the hips' depth along the view, which from the eyes is
  about 0 (the whole picture would be out of focus at the near plane); in the view it focuses on the crosshair's point,
  as the scope's focus does. The demo's choice ([depth-of-field.md](depth-of-field.md)).

## The gun alone (`gun`)

The body is out of the picture and **the game's own gun model hangs in front of the camera**: its weapon entity is
re-parented under a rig on the camera (so it, its muzzle effect, its flash, its light and the casings it throws, which
all hang on it, follow), its transform written each frame. **The framing is a guess tuned by eye** at the game's
55.4 degrees down, one place per class of gun (`FRAMES`: 0 pistol, 1 rifle, 2 cannon; `BF_FIRST_PERSON_FRAME` tunes
it): the gun in the lower right quarter of the picture, its long axis running **forward and inward to the crosshair**, its
barrel in view, a third of the picture's height or less.

| Class | its grip in the camera's space | drawn at | toe-in |
|---|---|---|---|
| 0, pistols (LZR-10, Foley 356 Tact, Kingman's Kman Auto) | 0.19 right, 0.10 down, 0.42 ahead | 0.44 m long | 14 degrees, to show the slide's side |
| 1, rifles (LZR-23, Feral Cutter, Bower 20, L-Shot-50) | 0.26, 0.12, 0.62 | 0.72 m | 6 |
| 2, cannons (the Minigun, the Jax-iC) | 0.31, 0.17, 0.76 | 0.80 m | 10 |

A gun is **scaled to its class's length** (stock to muzzle, its model's extent about the grip: `Fit::scale`, held between
0.45 and 1.15 of its own size), so the Minigun (1.1 m, a hand's width of receiver) and the Jax-iC (1.5 m) fill no more of
the picture than a rifle does. The rifle's grip started from the leads' offset, the grip of the game's own hold seen from
its scope camera (about 0.25 right, 0.2-0.3 down, 0.5 ahead, §4.4). The barrel is **aimed at the crosshair's ray 24 m
out** (`AIM_AT`: a nearer point toed the gun in, one on what the crosshair is on swung it up at every near wall), upright
by its muzzle hardpoint's up, then turned in by the toe. The left hand's (Tex's Berserker second gun, Kingman's left-side
gun) is the mirror. **Procedural motion only** (no hand, no authored clip):

| Motion | By | |
|---|---|---|
| a kick | each shot: `Player::recoil` (1, falling by exp(-16 t)) | 5 cm back and 0.05 rad up |
| a bob | the ground speed (not in the air): 0.7 + 0.12 v cycles a second, 8 mm across and 12 mm up, up to 6 m/s, 1.5x at a sprint | and a breath at rest (2 mm, 0.4 Hz) |
| a lag behind the turn | the aim's rate of turn x 0.018 s, at most 0.08 rad, closing over 0.07 s | the gun swings the other way, 0.35 m a radian across |
| raised | a shot lately, the right mouse, a skill holding the gun up | 3 cm in and up, over 0.12 s |
| a dip | a switch, a throw, an item, a weapon pickup, a skill's toggle, no gun in hand between a switch's drop and grab | 0.36 m down, the muzzle 0.3 rad down, over 0.08 s |
| a reload | the reload clip's own length (`Loaded::reload_clips`): down over 0.2 s, held, up over the last 0.25 | lowered, tipped up and to the left |
| a rise | the view taking the gun over (the camera's arrival, the scope's end, a hand-over) | 0.3 m from below over 0.22 s |
| a wall | the room the camera's forward ray leaves, less the gun's length ahead of the eyes and 6 cm | drawn back toward the camera by the difference, at most 0.34 m |

**The shots leave the muzzle** (play.rs `step_player` through `first_person::shot_origin`): in the gun view the view-model's
(`Player::view_muzzle`), toward what the crosshair is on, so the tracer starts where the flash is (without that they would
leave the hidden body's hand, below the picture); in the arms view the muzzle of the gun in the character's hand, as in the
third person, which is left as it was. Either muzzle is 0.8-1.2 m ahead of the eye, so **when what the crosshair is on is
nearer along its ray than the muzzle is** (a wall, a pillar, the ground at the feet, a locked character) **or another living
character's body is, the shot leaves the eye**, at most 0.3 m ahead along the ray as the scope's does (`EYE_SHOT`) and half
way to what is in the way (`ORIGIN_SHARE`), and hits what the muzzle would have passed. The body test is the cylinder the demo's
shots use (play.rs `ray_body`: BODY_RADIUS 0.4 m round and BODY_HEIGHT 1.9 m high on its feet), run each frame over the squad's
and the NPCs' places (`body_ahead`, `Player::view_near`): an unlocked squadmate at 0.7 m ahead gets the shot from 0.15 m ahead
of the eye, one at 1.4 m from the muzzle. **The arms view failed the wall half of it at first**: fired within 0.65 m of a wall or
pillar the shot left the real muzzle, 0.78 m ahead of the eye, past it, and flew on (`dist 90`, no hit; the tester's repro `--test
BF_FIRST_PERSON=arms BF_TEST_GOTO=9,<8.57-d>,9,<9.57-d> BF_TEST_GO_AT=999 BF_SHOT_LOG=1 BF_TEST_FIRE=1 BF_CAMERA_PITCH=0`, d = 0.15,
0.3, 0.6); now it hits at 0.6-0.9 m. **No shadow**: the hidden body casts none
and the gun's meshes are kept out of the shadow pass (a floating gun's shadow at the player's feet isn't wanted); a **known
gap** the leads named.

## The own arms (`arms`)

The character's own third-person arms and gun with **their real fire, reload, throw, switch and carry animations**, with
the head and the rest of the body left out. Three things make the forearms, hands and gun read in the lower part of the
picture in the stand, the run and the fire alike (the first version, seen from the game's scope camera, showed them in the
ready pose only and at the picture's corners):

* **The gun is kept raised.** `Player::fp_ready`, set on the controlled character while the arms view is up, joins the
  conditions of `upper_aim` in play.rs `step_player` (the right mouse, the post-shot hold, a skill holding the gun up): the
  ready pose of the aimed stance, the one the game draws the arms in when shooting, whatever the character does; the
  carried poses hang the hands by the hip. The demo's rule (`BF_FIRST_PERSON_READY=0` leaves it off); it is false with the
  view off or suspended, on the character handed over from, and **while a cutscene holds or walks the character**
  (`Player::held`, the script's walk): a script's start holds it some seconds before its camera is the view, and the stance
  it was left in would show through them (the tester's A4, from the tutorial's intro; reasoned from the code, the test
  hooks start no held cutscene in a level, and the intro's own start, with the view asked for from frame 0, is the same
  frames as the third person's).
* **The camera is on the gun hand** (`Source::Hand`, "The eyes"): the grip at 0.19 m right, 0.19 down and 0.56 ahead of the eyes,
  the forearm coming in from the lower right corner and its elbow near or past the picture's lower right edge.
* **The arms are cut clean at the elbow.** Each of the body's skinned meshes is cut in place (`arms::cut`) and put back whole
  when the view is left, control passes or the body is new. The skin meshes are split by material, not by body part (the leads,
  §3: Tex's four geosets happen to be legs, head, arms and torso; the others mix arms with legs or torso), so a triangle is
  the arm's when its three vertices have at least half their weight on the arm's bones (`ARMS_SHARE`) and it lies **beyond a
  plane across the arm**: through the cut bone's origin (the forearm's; `BF_FIRST_PERSON_ARMS=upper` the upper arm's,
  `clavicle` the clavicle's), its normal the mean of the directions of the bone before the joint and the one after it (a plane
  across the forearm alone takes a wedge of the upper arm where the arm bends), moved along the arm past the farthest vertex
  still blending with the joint (skinned under 0.9 to the forearm and under) by 1 cm, but between 0.08 and 0.16 m (the
  elbow's bulge and Flint's vambraces, which flare toward the elbow, are past it). The triangles the plane crosses are **clipped
  at it** (new vertices on the edges, one to an edge and the same from both sides, their position, normal and uv mixed along
  it, skinned to the cut bone alone so the end turns with the forearm) and the new edge, found as loops by their places
  (a mesh's uv seams copy vertices), is **closed with a cap**: a fan to a hub at its centre, the rim the arm's own vertices
  (its texture and shading to the edge), the hub's normal back along the arm. The weights alone (the first version) left a
  ragged flap at the elbow where the open tube's front faces showed; the cap makes the end a clean flat one, rounded in
  the shading. **What stays open**: Flint's vambraces and the like are thin open shells, not tubes, so they have no loop to
  cap and are seen end-on from behind as thin spikes.

The guns that aren't in a hand (stowed on the back or hips) are hidden meanwhile. The see-through copies and refraction
twins of play_stealth.rs share the mesh handles and are cut with them (once).

**Why not the head, the scope camera, or a fixed offset.** From the head (`los` or the pivot) nothing of the third person's arms
is in view: in the ready pose the trigger hand is 0.4-0.6 m under the head and the muzzle 27-40 degrees below the view's axis,
under the picture's bottom edge (27.7 degrees), and in the carry poses nobody's hand is in view (the leads' §4.3). From the
game's own scope camera the hands are in the lower right in the ready pose, from behind the chest, and out of the picture
standing or running with the gun carried; a fixed offset from the pelvis showed Tex's and Hawk's arms and left Brutus's
minigun, held at the hip, out of it, and the arms rose out of the picture as the aim looked down.

## The rules (hand-over, death, cutscenes, the editor)

| | |
|---|---|
| **A hand-over** | the view stays (it is the demo's, not a character's): the new character is seen from its eyes, **facing its own heading** (`clear_follow_yaw`, which looks for room for the third-person boom, isn't asked), the camera cut to them as always, the gun view-model coming up from below (the rise starts again). The character left behind is drawn again: **a bug the leads found, fixed here**: the follow camera hid the controlled character's body in the scope and wrote only the controlled one's visibility, so a hand-over made scoped left that member undrawn until controlled again ([squad/hand-over-and-name-label.md](../squad/hand-over-and-name-label.md)). The gun the view-model held goes back to the old body's hand, or is despawned when that body has gone |
| **Death** | the view is suspended while the controlled character is dead: the death camera takes the view as before (the body shown, its guns dropped from where the view-model was, at their own size), or the follow camera stays on the body with nobody to take over. The member control passes to is seen from its eyes |
| **A cutscene** | suspended while a script's camera is the view (`script::Cutscenes::camera_shown`, the level's end cameras and `BF_SCRIPT_CAM` too): the controlled character is drawn in the scenes staged for the follow camera, and the view comes back after, the camera easing in |
| **Knocked down**, not in the world, the editor's stand-in | suspended (the third person on the body); the view comes back when they get up |
| **The test tools' free camera** (F) | suspended while it is on |
| **A suspension** | cuts the follow camera to its own place that frame (`camera::cut_walled`: the game's cut, the boom at its full length, but **with the wall test** that frame, which the game's own cuts skip) instead of easing it out from the eyes through the body, which drew the head's insides for the frames the ease takes (the death camera's first frames); dying against a wall puts the camera 0.4 m behind the body, as the third person's does, not 3.9 m back outside the wall. Turning the view off with P is the quick dolly out |
| **The map editor's edit mode** | its own camera and keys; the view doesn't act, and the gun view-model goes with the squad's bodies (`reap`: its weapon entities hang under the camera's rig, not under their body, so a body despawned from outside, by the editor, a restart or a level's end, would leave them in front of the camera). F5 into play keeps the view, **suspended while the camera flies back to the character** (`Editor::flying`: the camera isn't the character's then, and the gun was up in front of the flight) |
| **A level switch** | the view stays; the hooks' times start again from the new map's start |
| **The vision modes** (Vengar's and the OrgSen's heat figures, play_vengar.rs) | the gun the view-model holds is in the figures' look with the rest of the body's, and goes back with it (it hangs under the camera's rig, outside the body the figures walk: `FirstPerson::held_guns`) |

## Checked

With the view off the game is the one before it. With the baseline `bf_main/bf_play_48b9b54.exe` (main at #387's merge) and
this build (`BF_CAPTURE`, 15 fps, `tools/capture_diff.py frames`): **0 of the pictures differ** in each of e34 with `BF_TEST_GOTO`,
`BF_TEST_TRIGGER`, `BF_TEST_RELOAD` and `BF_TEST_THROW` (150), e34's opening with its cutscene (90), Flint's scope in, level 2
and out then fire, reload and throw (175), a death and its death camera (60), a hand-over (100) and a test session's play
(90). (A loose gun's place takes the view-model's scale off only when it is one: `first_person::unscaled`; the first form,
which set the scale to exactly 1, differed in the death's 22 frames by float noise.) The scoped hand-over's fix was read from a
temporary print of each member's root's `Visibility` (`Hidden` for Flint from the cut on in main, `Inherited` after).

The view, by eye (the frames and their contact sheets are in the developer's scratchpad `t268dev/sheets/`; recipes here
use `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, the flat floor `BF_MAP=flat BF_NO_SQUAD=1
BF_TEST_GOTO=0,0,0,0`, or e34's start, `BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_GOTO=-91.39,-86.83,-91.39,-130 BF_CAMERA_PITCH=-0.02`):

* **All seven squad guns** (`BF_TEST_WEAPON=`; LZR-23, Minigun, Feral Cutter, Bower 20, L-Shot-50, LZR-10, Foley 356
  Tact) in the lower right on a diagonal, their barrels forward and inward, none through the picture's edge; the rifles a
  fifth to a third of the picture's height, the pistols turned in to show a side; the Minigun, a metre long, seen from
  behind with its handles.
* **Firing** (`BF_TEST_FIRE=1`, `BF_TEST_TRIGGER=<from>-<to>`): the muzzle flash and light and the casings at the view-model's
  muzzle, the tracer leaving it for the crosshair's point, the kick; the Bower's smoke, the Minigun's flash. **At a pillar 0.25 m
  ahead of the eye** (`--test BF_TEST_GOTO=9,7.4,9,8.5`, `BF_SHOT_LOG=1`): the shot's origin is 0.1 m ahead of the eye and the
  shot hits the pillar 0.2 m on (the reviewer's repro: from the muzzle it started past the pillar). **Walking and sprinting**
  (`BF_TEST_GOTO` and `BF_TEST_SPRINT`): the camera doesn't bob, the gun does. **A wall**: running into e34's rock the gun is
  drawn back until its rear shows.
* **A reload** (`BF_TEST_TRIGGER` then `BF_TEST_RELOAD`, the Bower 20), **a switch** (`BF_TEST_SWITCH`: the gun dips away, the
  other rises), **a throw** (`BF_TEST_THROW`: the meter, the dip, the grenade leaving the hidden hand), **Tex's Berserker**
  (`BF_TEST_SKILL=1`: the Minigun in the left hand and the LZR-23 in the right, both firing).
* **The scope** (Flint, `BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`): the view-model goes at the first zoomed frame, the scope frame
  and both levels are the third person's, the gun rises on the way out. The three columns of the Flint sheet agree in the scope.
* **P** (`BF_TEST_FIRST_PERSON=1.5,3.5`): in two frames at 15 fps the camera runs in to the head and the gun rises; out, the body
  comes back see-through as the camera leaves it. In a test session `BF_TEST_KEYS="1.5,p;3.0,backslash"` turns the view on and
  then opens the scenery menu (its title reads "(\ / Esc: close)").
* **The editor and a level switch**: `--test BF_FIRST_PERSON=gun BF_TEST_EDIT=1.0,20,5,20,0.8,-0.2 BF_TEST_PLAY=3.5` leaves the
  edit camera with no gun in front of it, shows the character from behind while the camera flies back (the view suspended) and
  has the gun come up from below when the flight ends; `BF_TEST_LEVEL=2.0,sdm_e34` keeps the view on the new map with its gun.
* **A body replaced** (`--test BF_FIRST_PERSON=gun BF_TEST_SQUAD_SLOT="2.0,me,flint;4.0,me,hawk" BF_TEST_FIRST_PERSON=6.0`): each
  new leader's own gun and no other floating in front of the camera, and none left after P at 6 s (the reviewer's repro:
  the old bodies' guns stayed).
* **A hand-over** (`BF_TEST_SELECT=1,2.0`), **a death** (`BF_TEST_DIE=2`: the death camera cut in, the body whole from its first
  frame, the next member's view after it) and **e34's opening cutscene** (the view comes back at t = 23 s, when it ends).
* **The camera's steps** (`BF_CAMERA_LOG=1`: the camera less the feet's own move, each frame, at 15 fps; the logs read with a
  small script in the developer's scratchpad):
  * *F7 gun to arms and back* (`BF_MAP=flat BF_NO_SQUAD=1 BF_TEST_GOTO=0,0,0,0 BF_FIRST_PERSON=gun
    BF_TEST_FIRST_PERSON_BODY=2.0,4.5`): the eye goes from 2.06 m over the feet to 1.75 (and about 0.7 m
    back) over six frames, steps 0.05, 0.12, 0.14, 0.15, 0.15, 0.12, 0.06 m, and back the same way; before, the whole move in
    one frame. With `BF_TEST_SELECT=1,1.6` (the hand-over lands just after the F7 at 2.0 s) the new character's camera has no glide left.
  * *Flint's scope* (`BF_CHARACTER=1 BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`, the flat floor): in the gun view in 0.13, 0.22, 0.17 m
    and out 0.19, 0.28, 0.17 m; in the arms view in 0.22, 0.14, 0.09, 0.10 and out 0.19, 0.11, 0.08 (before: 0.42 m in one
    frame, 0.3 out); no step where the scope's progress reaches 0.
  * *A weapon pickup in the arms view* (`--test BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN="L-Shot-50,3.0,0.0"
    BF_TEST_SWAP=5 BF_FIRST_PERSON=arms`): the eye holds at (0.19, 0.71, -0.76) from the release (5.67 s) to the grab
    (6.00 s), then dips 0.3 m with the hand's stoop at 0.10 m a frame at most and is back by 7 s; before, 0.5 m to the head's
    pivot and back.
  * *Dying with a wall behind* (e34, `BF_TEST_GOTO=-84.5,-93.0,-91.39,-86.83 BF_TEST_DIE=1.0`): the gun view's death frames
    match the third person's (the camera 0.4 m behind the body).
* **A body in the way of a shot** (`--test BF_CHARACTER=2 BF_FIRST_PERSON=gun BF_TEST_NPC=0.5,brutus,neutral,frozen,0,-0.7
  BF_TEST_TRIGGER=2.0-2.3 BF_SHOT_LOG=1`): the origin 0.3 m ahead of the eye with Brutus at 0.7 m, the muzzle's (0.8 m ahead)
  with him at 3 m.
* **The OrgSen** (`BF_TEST_INV=OrgSen:1 BF_TEST_ITEM=OrgSen BF_TEST_ITEM_USE=1.0,5.5`, Flint, the gun view): the gun in the
  thermal figures' carried look while the mode is on, and in its own materials again after the take-off.
* **The arms** (Tex, Hawk, Brutus, Flint, standing, running, firing, reloading, throwing, on e34 and the flat floor): the forearms,
  hands and gun in the lower right in the stand, the run and the fire, the forearms ending in flat caps at the picture's edge or
  past it; at the aim's pitch of +0.6, 0 and -0.6 (`BF_CAMERA_PITCH`) the grip stays at the same place in the picture; the
  real reload (the left hand to the magazine) and the throw (the arm swinging the grenade up, out of the picture), the flash at
  the muzzle.

Unit tests (`cargo test --bin bf_play first_person`): the reload's dip, a gun's turn onto its aim without roll, the arm's cut
across a tube with a uv seam (nothing before the plane, the new edge closed by its cap, the cap facing back along the arm and
skinned to the cut bone, the far end as it was), the arms' own triangles by their weights, a gun's drawn scale and the hooks'
times.

## Not done, guessed, or looks off

* **The eyes' numbers** (`EYE_UP`, `EYE_AHEAD`, the filters), **every gun framing and every motion's size**, `ARMS_GRIP` and
  the cut's shifts are the demo's own, tuned by eye; the product owner judges them. One framing per class serves all the squad's
  guns; a gun far from the squad's shapes is scaled to its class's length.
* **The arms' cut ends show**: the cap is a flat end, a stump, where the forearm is in view (Tex's left forearm, short and thick,
  reads as a knob on a stick); Flint's vambraces, thin open shells, are seen end-on as thin spikes beside the rifle. The
  forearms leave the picture at its lower right corner without an end in the right hand's stances, but not in every pose (a
  reload shows the left hand and its cap at the left edge). The muzzle blasts of the big guns (the Bower's) can fill the picture
  for two frames, at about the distance they are drawn at in the gun body's. The upper arms are cut out by default.
* **The gun body has no hand** (the product owner's call), and a grenade appears from where the hidden body's hand
  is, lower right, with no hand holding it before.
* **No shadow of the body in the gun view** (the leads' risk: a hidden body casts none, and the gun is kept out of the shadow
  pass). **The arms view's arms and gun cast theirs** like the body's meshes do (they are drawn, and the shadow pass is not
  touched): on the ground by the character's feet, out of the picture in the frames looked at. Hawk's stealth (her skin's fade and refraction) isn't applied to the
  view-model gun, which stays whole while she is cloaked; Edward Kingman's two-handed class (#407-#410, the reach to the
  holsters) has the view-model only while a hand holds a gun still, not looked at.
* The squad's members' depth fade by the camera (`body_alpha`) takes the eye as the camera's place: a squadmate right at
  the camera is faded.
* A level's pillar or wall the camera is *inside* (the flat floor's pillars aren't solid to the eyes) shows a flat colour: only
  the guard of the eyes' offset keeps it off walls, not collision of the camera itself.
* **Known, from the tester's pass** (their symptoms; the causes weren't looked at beyond the first suspect):
  * A3: the wall's draw-back moves the gun toward the camera, so it is drawn larger against a wall.
  * A5: the low-health blur's focus on the crosshair's point clears in open scenes (nothing in range to hit: the point is as far
    as the shot's range, the first suspect).
  * A6: in the arms view the test hooks' autopilot (`BF_TEST_GOTO`) drifts from its line (the raised stance's turning on a move,
    the first suspect).
  * A7: a short, sideways tracer near a face (a shot that leaves the eye at a close target, the first suspect).
* **The pad**: nothing is bound (#456); the keys are P and F7.
