*Part of [play/](README.md).*

# The first-person view (#268, #465, demo-own)

**Not the original's.** Brute Force is a third-person game and has no first-person camera (below), so nothing here
is matched to footage and no take exists for it. It is the product owner's option: P turns it on, the follow
camera ([camera.md](../camera.md)) stays the default and the faithful view, and with the view off the game is the
one before it (0 differing frames against main, "Checked"). The code is `src/bin/play_first_person.rs`, with the
camera's side in `src/bin/play_camera.rs` (`Eye`, `pivot_with`, `hides_body_within`, `pitch_limits`) and the body
view's pass in the character's step (play.rs `step_player`, `first_person::raise`). Values that come from the
game's data say so in their comments (the head pivot, the scope camera's numbers, the `los` hardpoint, a gun's
mount in its hand, the clips the body plays); every other number is the demo's choice and is called one, the ones
fitted by eye a guess.

## Controls and test hooks

| | |
|---|---|
| **P** | the view on and off, for the controlled character. In play only, and not under a menu or a stopped clock. **In the map editor's edit mode P is still the scenery tool's**; on the test map (`--test`, where P was the scenery tool's in play too) that menu opens on `\` in play now, and P in edit mode as before ([editor.md](../editor.md), [testtools/README.md](../testtools/README.md)). Bound to the key directly; **it moves to the action layer with #456** (the input epic #455), and no pad button is picked |
| **F7** | the view's body, `gun` or `body` (below), and the view on. The two can be compared in one session |
| `BF_FIRST_PERSON=gun\|body` | starts in the view, in that body (P then turns it off, F7 changes the body) |
| `BF_TEST_FIRST_PERSON=<s>[,<s>...]` | P pressed at those times of the controlled character's clock; `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7. A press that falls due while the clock is stopped is made when it runs; each map's start (`OnEnter(AppState::Playing)`: a level, a switch, a restart) starts the times again from 0, a hand-over doesn't |
| `BF_FIRST_PERSON_EYE=pivot\|los\|scope\|body` | where the eyes are taken from (below); by default the pivot for `gun`, the smoothed `los` (`body`) for `body`. In the body view it moves the camera only: the arms are raised to the body's own eyes |
| `BF_FIRST_PERSON_FRAME="<class>=<x>,<y>,<z>,<length>[,<toe>];..."` | the gun view's framing, for tuning without a build: each class 0-2 a grip in the camera's space (right, up, ahead as -z, m), the length the gun is drawn at (m) and the barrel's toe-in (degrees) |
| `BF_FIRST_PERSON_AIM=<m>` | how far along the crosshair's ray the gun is aimed (default 24) |
| `BF_FIRST_PERSON_HOLD="<class>=<x>,<y>,<z>[,<toe>];..."` | the body view's holds (`HOLDS`, below): each class 0-2 the gun hand's trigger grip in the camera's space (right, up, ahead as -z, m) and the barrel's toe-in (degrees) |
| `BF_FIRST_PERSON_EYE_TIME=<s>` | the body view's eyes' two low-passes' time constant (default 0.08; 0 takes the head's place unsmoothed) |
| `BF_FIRST_PERSON_OVER=<near>,<far>[,<share>]` | the upper-body clips' offset (m) from which a raised hand is handed to its clip, and by which it is wholly (default 0.4, 0.6), and the share of the offset laid on the hold (default 0.5) |
| `BF_FIRST_PERSON_IK=0` | the body view's arms as the clips have them (no IK); `BF_FIRST_PERSON_READY=0` leaves the character's stance as it carries its gun (the arms are still raised) |
| `BF_FIRST_PERSON_HEADLESS=1` | the controlled character's head cut out in the third person too, to look at the cut from outside; `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves the body view's camera that far off the eyes in its own frame (m), the arms still raised to the eyes |
| `BF_FIRST_PERSON_LOG=1` | each change of state, each gun's fit (its reach, back and up) the first time, the head cut's triangles and caps, and twice a second the eyes, the speed, the dip, the reload's, the kick, the wall's room and the muzzle in the camera's space (the gun view), or the eyes, the bob they took out and each arm's weights, clips' offset, move into reach, wrist (and the clip's), elbow and shoulder in the camera's space and how far short of its goal the wrist is (the body view). `BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs the body view's arms that often |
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
  head), which is why the body view brings the hands up to the eyes ("The whole body").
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
* **`body`** (the default of the body view, #465): **the head's `los` hardpoint where the character's step poses it**
  (`raise`), in the model's space (the root node's frame: the root's move, a jump's height and the body's turn are followed
  at once). The head's place is the locomotion's (the walk, the run, the crouch, the jump, before the upper-body clips),
  moved by as much as the torso the clavicles hang from (`Bip01 Neck` on the four) is moved by the clips and the aim, but
  not turned with it: a reload's look down at the gun, a switch's look over the shoulder and its twist of the torso a
  quarter turn and more to reach the back (which swung the eyes 0.3 m back over the shoulders, the collar and the neck's
  cap in the picture) leave the eyes where the head is carried; a lean takes them along. Then **two
  first-order low-passes** (`BODY_EYE_TIME` 0.08 s each, `BF_FIRST_PERSON_EYE_TIME`): the head bone bobs 10-15 cm at a run and
  42 cm at Brutus's dash, which they bring to a few centimetres, and a kneel's 0.4-0.5 m drop follows in about a quarter of a
  second. **No turn of the head's**: the camera turns with the aim. **Looking down, the eyes move ahead** along the aim's
  heading by `LOOK_DOWN_AHEAD` 0.2 m x the square of the sine of the pitch below level (under 1 cm at the default -0.2 rad,
  0.15 m at 60 degrees, 0.20 m at 85), as a head bends forward to look at the feet: from the `los` itself the chest is right
  under the eyes and hid the legs (Hawk's collar and Tex's vest filled the lower half of the picture). **In the body view the
  aim may look down to 85 degrees** (`camera::BODY_PITCH_DOWN` 1.48 rad, `camera::pitch_limits`; up stays at the game's 60,
  FUN_0011e7c0): at the game's 60 the feet are under the picture's bottom edge. Kept off a wall from the root's column
  (`EYE_CLEARANCE`). `BF_FIRST_PERSON_EYE` with another source moves the camera only: the arms are raised to these eyes.

* **`los`**: the head's `los` hardpoint, its height over the root node low-passed (`LOS_FILTER` 0.1 s), its place
  ahead of the root the idle's, along the aim's heading, the same wall guard (Brutus's head is 0.76 m ahead of his hips).
* **`scope`**: the game's scope camera, `camera::SCOPE_PIVOT` 0.5 m over the hips and `SCOPE_BOOM` 0.5 m back along the
  aim, kept off a wall behind. From it the hands are in the picture in the ready pose only (#268's arms' first version).

**A change of the eyes' place glides.** F7 between the bodies changes where the eyes are taken from (the gun's pivot, the
body's `los`): for Tex the two are within 0.1 m of each other (2.06 and 2.08 m over the feet), for Brutus 0.6 m apart (his `los`
is 0.76 m ahead of his hips, the pivot's eyes 0.15), and the filters one source kept mean nothing to the other (they start
from where the eyes are, as a new character's do). `FirstPerson::begin` carries the camera's place of last frame into the new
one and takes the difference out over `SWITCH_TIME` 0.5 s by a smoothstep (#268's arms view moved Tex's eyes 0.77 m in one
frame before it had one). A hand-over leaves no glide: its camera is cut. **The body's own turn isn't glided**: F7 into the body
view raises the stance, which turns a standing body to the aim at the body's turn rate (play.rs `TURN_RATE`, `stand_aim_yaw`),
and the eyes go round with its head ("Not done": Brutus's).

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
  body vanishes as the camera comes within a metre of the head and comes back as it leaves). The body view draws it again
  once the camera has come in to the eyes (`ARRIVED`, 0.05 m along its boom: the game's ease overshoots by a few centimetres)
  and the step has raised the arms, the head cut out of its meshes; in the scope it is hidden as in the third person.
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
leave the hidden body's hand, below the picture); in the body view the muzzle of the raised gun in the character's hand, as
in the third person. Either muzzle is 0.6-1.2 m ahead of the eye, so **when what the crosshair is on is
nearer along its ray than the muzzle is** (a wall, a pillar, the ground at the feet, a locked character) **or another living
character's body is, the shot leaves the eye**, at most 0.3 m ahead along the ray as the scope's does (`EYE_SHOT`) and half
way to what is in the way (`ORIGIN_SHARE`), and hits what the muzzle would have passed. The body test is the cylinder the demo's
shots use (play.rs `ray_body`: BODY_RADIUS 0.4 m round and BODY_HEIGHT 1.9 m high on its feet), run each frame over the squad's
and the NPCs' places (`body_ahead`, `Player::view_near`): an unlocked squadmate at 0.7 m ahead gets the shot from 0.15 m ahead
of the eye, one at 1.4 m from the muzzle. **#268's arms view failed the wall half of it at first**: fired within 0.65 m of a wall
or pillar the shot left the real muzzle, 0.78 m ahead of the eye, past it, and flew on (`dist 90`, no hit; the tester's repro
`--test BF_FIRST_PERSON=arms BF_TEST_GOTO=9,<8.57-d>,9,<9.57-d> BF_TEST_GO_AT=999 BF_SHOT_LOG=1 BF_TEST_FIRE=1 BF_CAMERA_PITCH=0`,
d = 0.15, 0.3, 0.6); it hit at 0.6-0.9 m once fixed. The body view passes the same repro (`BF_FIRST_PERSON=body`, "Checked").
A muzzle just short of what the crosshair is on fires from below the ray steeply up to it (a pillar a hand's width past Tex's
raised muzzle, or a wall 0.6 m ahead: the tracer 0.2-0.3 m long, rising at 48-71 degrees; #268's A7). **No shadow in the gun view**: the hidden body casts none
and the gun's meshes are kept out of the shadow pass (a floating gun's shadow at the player's feet isn't wanted); a **known
gap** the leads named.

## The whole body (`body`, #465)

The character's **whole body on its own clips** (the stand, the walk, the run, the crouch, the jump, the fire, the reload,
the switch, the throw, an item's use), **its head and neck cut out of its meshes**, its gun **raised into the picture by its
own arms**: looking down shows the torso, the legs and the feet as they walk, and the body casts its shadow (without the
head). It replaces #268's arms view (the forearms cut at the elbow, the camera on the gun hand: its stumps showed, and no legs).
Everything here is the demo's; the clips, the meshes, the hardpoints and the skeleton are the game's.

* **The stance.** `Player::fp_ready`, set on the controlled character while the body view is up, joins the conditions of
  `upper_aim` in play.rs `step_player` (the right mouse, the post-shot hold, a skill holding the gun up): the ready pose of
  the aimed stance, the one the game draws the arms in when shooting, whatever the character does (the carried poses hang
  the hands by the hip, out of reach of a hold in the picture). The demo's rule (`BF_FIRST_PERSON_READY=0` leaves it off); it
  is false with the view off or suspended, on the character handed over from, and **while a cutscene holds or walks the
  character** (`Player::held`, the script's walk: a script's start holds it some seconds before its camera is the view,
  #268's tester's A4). **The aim pose's pitch is left out** (play.rs, the aim pose's `dpitch`): in the third person it bends
  the spine toward the crosshair, which from the eyes moved them 0.22-0.37 m into the chest as the aim looked down; the IK
  aims the gun at the crosshair by itself. Its yaw stays. **The standing body doesn't turn with the gun's swing in a clip**
  (play.rs, `muzzle_off` held while a switch, a reload, a throw, an item's use, a skill's toggle or the alert plays): the raised
  stance turns the standing body to put the gun on the crosshair (`stand_aim_yaw`, by the barrel's yaw in the pose), and a
  switch's reach to the back swung Tex's body half a turn round under the camera.
* **The head's cut** (`headless`). The skin meshes are split by material, not by body part (#268's leads §3.1: Tex's and
  Flint's heads are geosets of their own, Flint's hair a rigid one on the head, Hawk's suit carries a tenth of her head, and
  **Brutus's head is three quarters of a geoset that is also his belly and his legs**), so the cut is per triangle by its skin: a vertex is the head's when half its weight (`HEAD_SHARE`) or more is on `Bip01 Head`
  and the bones under it (the face's, the hair's, the helmet's) or on `Bip01 Neck` / `Neck1`. A triangle with all three vertices
  the head's is dropped, one with none kept, one the line crosses **clipped on it** (new vertices where the share is a half along
  its edges, their place, normal and uv mixed, their skin mixed by bone so the edge bends with the skin on both sides). The cut's
  rim, found as loops by their places across all the meshes (a uv seam copies vertices, and the rim of Brutus's and Hawk's necks
  runs through two meshes), is **closed with flat caps** (a fan from a hub at the loop's centre, one colour from the rim's skin),
  so no inside of the body shows. The meshes are the character's own, cut in place (the see-through copies and refraction twins
  of play_stealth.rs share them) and put back whole when the view is left, control passes or the body is new. The cut is made
  once, by the skin's weights, so it holds in every pose: Brutus's belly and legs carry no weight on the head's bones and keep
  every triangle.
* **The eyes** are the head's `los` point, smoothed ("The eyes", `body`); the camera turns with the aim, not the head.
* **The gun hand's hold** (`HOLDS`, the demo's guess tuned by eye on the four characters; `BF_FIRST_PERSON_HOLD`): where the
  gun's trigger grip goes in the camera's space, by its class. The gun is the character's own **at its own size in its own
  mount** (the gun's `hand_attach` on the hand's `right_hand`, `HeldWeapon::in_hand`), its barrel aimed at the crosshair's ray
  24 m out (`AIM_AT`, as the gun view's), upright by its muzzle's up with no roll, turned in by the toe, kicked back 5 cm and up
  0.05 rad by each shot. The hand that holds it there is the IK's goal. A gun in the left hand (Tex's berserk, Kingman's
  left-side gun) at the mirror.

| Class | its grip in the camera's space (m) | toe-in |
|---|---|---|
| 0, pistols (LZR-10, Foley 356 Tact, Kman Auto) | 0.15 right, 0.19 down, 0.40 ahead | 5 degrees |
| 1, rifles (LZR-23, Feral Cutter, Bower 20, L-Shot-50) | 0.15, 0.21, 0.34 | 3 |
| 2, cannons (the Minigun, the Jax-iC) | 0.19, 0.26, 0.36 | 3 |

* **Into the arms' reach** (`within_reach`). A hold is a place in the camera's space and the arms hang from the shoulders, which
  aren't where the eyes are: the `los` eyes are 0.1-0.2 m ahead of Tex's, Flint's and Hawk's shoulders and **0.6 m ahead of
  Brutus's** (his head is carried far forward of his hips), and a rifle's fore end is 0.2-0.3 m past its grip. So each frame
  the gun (and both hands with it) is moved **the least way** that brings (alternating projections, Dykstra's, 24 passes):
  the gun hand's wrist within `GUN_REACH` 0.9 of its arm's length from its shoulder (the elbow bent); that wrist under a
  line `HAND_LOW` 0.3 m below the eyes, rising 0.3 m per m ahead (Brutus's hand came back to the eyes' plane and filled half
  the picture); and the off hand's wrist within `OFF_REACH` 0.97 of its arm (all but straight), after its grip has slid back
  along the barrel toward the receiver as far as `OFF_SLIDE` 0.2 m (never nearer than `OFF_GAP` 0.15 m to the gun hand), in
  the share the off hand holds the gun (below). The move is eased (`REACH_TIME` 0.3 s): the shoulders swing and twist with a
  run's stride (Tex's left 0.1 m to and fro), which carried the gun across the picture; eased, the gun keeps the stride's mean
  place. Before it, Brutus's gun hand was 0.29 m short of its hold and the rifles' off hands 0.1-0.2 m short of their fore ends
  (`BF_FIRST_PERSON_LOG`'s `short`).
* **The IK** (play_reach.rs `two_bone`, `set_world_rot`, #410's): after the clips, the overlays and the aim pose and before the
  joints are written (play.rs `step_player`, `raise`), so the shots, the throws and the camera see what is drawn. The upper
  arm and the forearm are turned so the wrist reaches its goal with the elbow toward its pole (`POLES`: down, out and a little
  back, in the torso's frame), the hand turned to hold the gun. Each hand's weight eases in and out over about three times
  `IK_TIME` 0.08 s, the arm blended from its clip's pose to the IK's.
* **The off hand** keeps its place on the gun relative to the gun hand, as the stance's clip has it (a rifle's fore end, a
  pistol's second hand), carried onto the gun hand as it is drawn, slid back along the barrel as far as it must to be in reach,
  while its wrist is within `OFF_NEAR` 0.2 m of the gun's line in the clip's pose, and not at all from `OFF_FAR` 0.32 (0.0-0.18 m
  in the four's stances, Tex's big hand under the LZR-23's fore end the farthest); a hand that hangs free, swings a throw or
  reaches for a magazine is its clip's own.
* **The game's upper-body clips play on the raised arms** as an offset: the hand's place and turn in the torso's frame with
  the overlays (the switch, the reload, the item's use, the pickup, the throw, the alert, the skill's toggle) less without,
  laid on the hold **at half** (`OVER_SHARE` 0.5, its move and its turn: the hold is in front of the eyes where the stance has
  the gun at the hip, and a reload's whole lift and tilt toward the chest took the guns out of the picture at its top or swung
  Brutus's stock into the camera). So the fire's kick and a reload's tilt, drop and magazine swap are seen in the picture. An offset past
  `OVER_NEAR` 0.4 m hands the arm to its clip, wholly at `OVER_FAR` 0.6 (`BF_FIRST_PERSON_OVER`): a switch reaches to the hip or
  over the shoulder (0.4-0.93 m) and most throws wind up 0.5-0.7 m, which laid on the hold put the hand over the head, so the
  arm goes the clip's way, out of the picture at the bottom, and comes back up with the gun. The reloads stay on the gun (their
  farthest 0.19 m on Hawk's pistol, 0.26 on Flint's rifle, 0.29 on Brutus's Feral Cutter, 0.36 on Tex's Minigun), and Flint's
  throw (0.27).
* **The movement is the body's own**: no procedural bob. The hands keep `BOB_SHARE` 0.6 of the head's bob the eyes' smoothing
  took out, at most `BOB_MAX` 0.06 m of it (the arms hang from the shoulders, which bob with the stride, so the gun moves a
  little with the walk and the run while the camera is steady; a jump's crouch and landing took the head 0.2 m off the smoothed
  eyes for a moment, which took the gun out of the picture unclamped).
* **A wall**: the guns and the hands are drawn back toward the eyes as the gun view's are (`WALL_MARGIN`, `RETRACT_MAX`), by the
  room the camera's forward ray leaves.
* A hand whose gun is out of it for a moment (a switch's drop to its grab, a weapon pickup's release to its grab) keeps its last
  held place, the clip's offset moving it. **Kingman's** hand on its way to and from his hip holster (#410) is his reach's, and a
  gun is raised once his hand holds it still; the berserk's second pistol in his left hand is raised at the mirror. The stowed
  guns (on the back or the hips) are drawn where the body carries them, as in the third person.

**Why the whole body, and why the hands are brought up.** From the head nothing of the third person's arms is in view: in the
ready pose the trigger hand is 0.4-0.6 m under the head and the muzzle 27-40 degrees below the view's axis, under the picture's
bottom edge (27.7 degrees), and in the carry poses nobody's hand is in view (#268's leads §4.3). #268's arms view therefore put
the camera on the gun hand and cut the arms at the elbow; with the camera at the head the hands have to come up to it, and an IK
over the clips keeps the clips' own motion (the walk in the shoulders, the reload, the fire) on the raised arms.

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

### The whole body (#465)

**With the view off the game is the one before it.** With the baseline `bf_main/bf_play_7e2866a.exe` (main at #268's merge) and
#465's build (`BF_CAPTURE`, 15 fps, `tools/capture_diff.py frames`): **0 of the pictures differ** in each of eight scenes: e34 with
`BF_TEST_GOTO`, `BF_TEST_TRIGGER`, `BF_TEST_RELOAD` and `BF_TEST_THROW` (150), e34's opening with its cutscene (90), Flint's scope in,
level 2 and out then fire and reload (120), a death (60), a hand-over (100), a test session's play with fire (90), a switch, a reload
and a throw on the flat floor (110) and Tex's Berserker firing (75).

The view, by eye (the frames and their sheets are in the developer's scratchpad `t465dev/sheets3/` and `t465dev/re/`; every run
`BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, the flat floor `BF_MAP=flat BF_NO_SQUAD=1 BF_TEST_GOTO=0,0,0,0`
unless named):

* **The contact sheets** `brutus.png`, `flint.png`, `hawk.png`, `tex.png` (`BF_CHARACTER=0..3`, a run per cell): the rows stand, run
  (`BF_TEST_GOTO=0,0,0,-30`), crouch (`BF_TEST_CROUCH=1.0`), jump (`BF_TEST_JUMP=1.5`), look down (`BF_CAMERA_PITCH=-1.4`), fire
  (`BF_TEST_FIRE=hip`), reload (`BF_TEST_CLIP=5 BF_TEST_RELOAD=1.0`; Tex with the Minigun, `BF_START_WEAPON=1`, as the LZR-23
  regenerates), switch (`BF_TEST_SWITCH=1.0`), the throw's charge and its release (`BF_TEST_THROW=1.0,1.5`); the columns
  `BF_FIRST_PERSON=gun`, `body` and the third person. In the body view each character's own gun is in the lower right held by its
  own hands (Brutus's in the lower middle, "Not done"), the head nowhere, the camera level through the run, the crouch and the
  jump; the fire's flash at the muzzle with the kick; the reload's tilt on the gun; the switch's picture empty in the middle of it;
  the throw's arm low and the gun tipped.
* **The strips** `strip_switch.png`, `strip_reload.png`, `strip_throw.png` (the body view, 12 frames of each for the four): the
  switch's gun going down out of the picture over 0.15 s, the picture empty for 0.75-1.2 s, the new gun coming up over the right
  shoulder (Tex's Minigun from the top right) and settling in about 0.4 s; each reload on the gun in the picture (Brutus's Feral
  Cutter tipped up across the upper right, Flint's left hand at her rifle's magazine, Hawk's pistol tipped up, Tex's left hand
  coming to the Minigun); each throw's wind-up holding the gun still, its release tipping the gun up and out to the right
  (Brutus's follow-through sweeps his gun and arm across the left of the picture, close, and out of it).
* **Running and looking down** (`run_look_down.png`, `BF_TEST_GOTO=0,0,0,-30 BF_CAMERA_PITCH=-1.4`): Flint's, Hawk's and Tex's legs
  and feet walk below the raised arms; Brutus shows his gun and claws.
* **The Berserker and Kingman** (`berserk_kingman.png`): Tex's (`BF_CHARACTER=3 BF_TEST_SKILL=1.0 BF_TEST_FIRE=hip`) the Minigun in
  his left hand and the LZR-23 in his right, both firing, both raised; Kingman (`--test BF_MAP=flat
  BF_TEST_SQUAD_PRESET="0.3,terrorist_cell"`) his Kman Auto raised in the lower right, and with his berserk (`BF_TEST_SKILL=2.0`)
  the second in his left hand at the mirror.
* **The head's cut** (`BF_FIRST_PERSON_LOG=1`'s count; seen from outside with `BF_FIRST_PERSON_HEADLESS=1 BF_CAMERA_DISTANCE=1.6
  BF_CAMERA_PITCH=-0.5`, and `BF_FIRST_PERSON_OUT=0.0,0.3,1.2`): Tex keeps 4788 of 6296 triangles with 1 cap, Flint 3502 of 5072
  with 2, Hawk 2904 of 4330 with 1, Brutus 3364 of 4468 with 1. Each neck is closed by its cap, the collar, the shoulders and
  (Brutus's) the belly and the legs whole. **The shadow** (the flat floor without the autopilot, the sun behind: `BF_CHARACTER=3
  BF_CAMERA_YAW=3.1416 BF_CAMERA_PITCH=-1.0`): the body view's body casts its own on the floor ahead, the raised arms and the gun
  in it and no head; the gun view's none. A death camera, a cutscene and the third person after P show the head again.
* **#268's rules again, in the body view** (`t465dev/re/`):
  * *A pillar and a wall* (the repros in "The shots leave the muzzle", `BF_SHOT_LOG=1`): at the pillar the raised muzzle is about
    as far along the ray as the pillar, so the shots alternate between the eye's (on the ray, 0.1 m to the pillar) and the muzzle's
    (0.2-0.3 m, steeply up); at the wall d = 0.15 and 0.3 m every shot leaves the eye, 0.28-0.29 m ahead of the root, and hits 0.1 m
    on; at 0.6 m the muzzle's, hitting 0.2 m on. None passes the wall or the pillar.
  * *A body in the way* (`--test BF_CHARACTER=2 BF_FIRST_PERSON=body BF_TEST_NPC=0.5,brutus,neutral,frozen,0,-0.7
    BF_TEST_TRIGGER=2.0-2.3`): the shot leaves 0.15 m ahead of Hawk's eye, on the crosshair's ray.
  * *A hand-over* (e34, `BF_TEST_SELECT=1,2.0`): the camera cut to Flint's eyes, her L-Shot-75 raised, Tex left behind whole with
    his head and his Jax-iC in his hands. *A death* (`BF_TEST_DIE=2`): the death camera at once, the body whole with its head.
  * *e34's opening cutscene*: the body drawn whole in its scenes, the view back at t = 23.3 s with the gun raised.
  * *A level switch* (`--test BF_TEST_LEVEL=2.0,sdm_e34`): the view kept, the gun raised from the first frame after the fade.
  * *P off and on* (`BF_TEST_FIRST_PERSON=1.5,3.5`): out, the body comes back see-through as the camera leaves; in, the camera is
    in by the second frame and the body with its raised gun is drawn from the fifth (0.27 s): three frames of an empty picture.
  * *F7* (`BF_TEST_FIRST_PERSON_BODY=2.0,4.5`, from the gun view, `BF_CAMERA_LOG=1`): Tex's eyes move at most 0.07 m a frame both
    ways; one frame hides the body, and the first frame of the body view has his left shoulder pad at the picture's left edge (the
    body turning to the raised stance). Brutus's swing round with his head ("Not done").
  * *Flint's scope* (`BF_CHARACTER=1 BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`): in, the camera steps 0.12, 0.20, 0.16, 0.10 m (the gun view's
    were 0.13, 0.22, 0.17) and the body is out of the picture; out 0.16, 0.25, 0.16 m, the raised gun back two frames after.
  * *A weapon pickup* (`--test BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN="L-Shot-50,3.0,0.0" BF_TEST_SWAP=5`): the LZR-23
    goes down to the right, the picture is empty for 0.3 s, the L-Shot-50 comes up; the eyes follow the bend down to the gun, 0.72 m
    down and 0.52 m ahead and back up over 1.1 s (steps up to 0.19 m a frame).
  * *The autopilot's line* (`BF_TEST_GOTO=0,0,0,-30`, `BF_MOVE_LOG=1`; #268's A6): off the line by at most 0.05 m in 18 m in the body
    view, 0.03 m in the third person.
  * *The Minigun* (`BF_CHARACTER=3 BF_START_WEAPON=1`, `BF_FIRST_PERSON_LOG=1`): the left hand stays its clip's, 0.5 m under the eyes
    (one-handed), the right on the grip.

Unit tests (`cargo test`, the bf_play binary's 549 and the library's 120 pass): the eleven `first_person` tests below (#268 and #465).

### The gun view and the rules (#268)

With the view off the game was the one before it. With the baseline `bf_main/bf_play_48b9b54.exe` (main at #387's merge) and
#268's build (`BF_CAPTURE`, 15 fps, `tools/capture_diff.py frames`): **0 of the pictures differ** in each of e34 with `BF_TEST_GOTO`,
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
  * *F7 gun to arms and back* (#268's arms view, `BF_TEST_FIRST_PERSON_BODY=2.0,4.5`): the eye went 0.77 m over six frames, steps
    at most 0.15 m, and back the same way; before the glide, the whole move in one frame. With `BF_TEST_SELECT=1,1.6` (the hand-over
    lands just after the F7 at 2.0 s) the new character's camera has no glide left.
  * *Flint's scope* (`BF_CHARACTER=1 BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`, the flat floor): in the gun view in 0.13, 0.22, 0.17 m
    and out 0.19, 0.28, 0.17 m (before: 0.42 m in one frame, 0.3 out); no step where the scope's progress reaches 0.
  * *Dying with a wall behind* (e34, `BF_TEST_GOTO=-84.5,-93.0,-91.39,-86.83 BF_TEST_DIE=1.0`): the gun view's death frames
    match the third person's (the camera 0.4 m behind the body).
* **A body in the way of a shot** (`--test BF_CHARACTER=2 BF_FIRST_PERSON=gun BF_TEST_NPC=0.5,brutus,neutral,frozen,0,-0.7
  BF_TEST_TRIGGER=2.0-2.3 BF_SHOT_LOG=1`): the origin 0.3 m ahead of the eye with Brutus at 0.7 m, the muzzle's (0.8 m ahead)
  with him at 3 m.
* **The OrgSen** (`BF_TEST_INV=OrgSen:1 BF_TEST_ITEM=OrgSen BF_TEST_ITEM_USE=1.0,5.5`, Flint, the gun view): the gun in the
  thermal figures' carried look while the mode is on, and in its own materials again after the take-off.

Unit tests (`cargo test --bin bf_play first_person`, 11): the reload's dip, a gun's turn onto its aim without roll, a gun's drawn
scale and the hooks' times (#268); the head's cut across a tube (nothing left past the half-weight line, the body closed, one cap
on the line facing out toward the head, the new points skinned half to the head), a neck in two meshes closed by one cap, a
triangle wholly the head's gone and one wholly the body's kept (a mesh's own open border uncapped), two skins mixed by bone, a held
gun at its hold and aimed at the crosshair with its kick, a hold out of reach brought in the least way (the gun hand's reach, the
off hand's and its share of the hold) and the off hand's slide along the gun to its reach (#465).

## Not done, guessed, or looks off

* **The eyes' numbers** (`EYE_UP`, `EYE_AHEAD`, the filters), **every gun framing, hold and motion's size** (`FRAMES`, `HOLDS`,
  the reach's shares, the off hand's and the clips' thresholds, `OVER_SHARE`, `LOOK_DOWN_AHEAD`, `BODY_PITCH_DOWN`) are the
  demo's own, tuned by eye on the four; the product owner judges them. One framing and one hold per class serve all the squad's
  guns.
* **The body view, per character** (the contact sheets, "Checked"):
  * **Brutus**: his eyes are 0.76 m ahead of his hips (his head is carried far forward), so his gun is held low in the middle of
    the picture rather than in its lower right (the reach brings it back toward his shoulders, and the line under the eyes
    keeps his claw out of the picture's middle), and **looking down shows his gun and claws, not his legs**, which are under
    the picture's bottom edge even at 85 degrees. **His cut**: his head is three quarters of a geoset that is also his belly and
    legs; the per-triangle cut leaves 3364 of his 4468 triangles with one cap (1104 fewer, net of the clipped rim and the cap:
    about the 1102 head-only triangles #268's leads §3.1 counted), and the belly and the legs are whole. His long Feral Cutter's
    reload swings it across the upper right. **His eyes swing when his body turns**: they are his head's, on a 0.76 m arm from the
    hips the body turns about, so a turn of his standing body carries the camera sideways. F7 from the gun view with the body
    facing away (the flat floor's start: it faces the camera's back until the raised stance turns it) swings the camera 0.65 m
    right and back to 0.33 m in 0.4 s, steps up to 0.4 m a frame (`BF_CAMERA_LOG`); the stance then holds his body about 20
    degrees right of the aim (the raised pose's barrel, `stand_aim_yaw`), the eyes 0.33 m right of his hips. **A turn of the mouse
    isn't driven by the hooks**: the feet follow the aim past the spine's share at `TURN_RATE`, and his eyes go round with them.
    The others' heads are 0.1-0.23 m ahead of their hips.
  * **Tex**: the Minigun is held by one hand (the off hand's place in the clip is away from its line); his berserk pair is raised
    in both hands (`BF_TEST_SKILL`).
  * **Flint**: the L-Shot-50 is long and drawn at its own size, so it fills the lower right quarter, its scope near the crosshair.
  * **Hawk**: her pistol is held two-handed; a strip of bare forearm shows between her glove and her sleeve.
* **The switch and the throw's wind-up are their clips'**: the arm goes out of the picture with the gun and comes back up with
  the new one, so the picture is empty for about a second of a switch; the throwing arm's swing is mostly out of the picture,
  and the grenade isn't seen leaving the hand. The reload's and the throw's moves are halved on the gun (`OVER_SHARE`).
* **Looking down, the raised arms and the gun cover part of the legs**: the hold is in the camera's space, so the hands are at
  the chest when the aim looks down, between the eyes and the legs; the feet show between the arms.
* **The neck's cap** is a flat disc of one colour from the rim's skin: it isn't seen from the eyes, but it is from outside
  (`BF_FIRST_PERSON_OUT`, `BF_FIRST_PERSON_HEADLESS`), and the body's shadow has no head.
* **Strafing in live play** (A or D, no right mouse) isn't driven by the hooks: the demo's free run turns the body to the move,
  the camera keeps the aim, and the arms reach across the turned shoulders to the hold. The right mouse's side steps keep the
  body to the aim.
* **The eyes follow the body's own moves**, smoothed: a weapon pickup's bend takes them 0.72 m down and 0.52 m ahead and back
  over a second (Tex), and **a slide down ground too steep to climb** turns the body side-on and low (e34 after a hand-over to Flint,
  `BF_TEST_GOTO=-91.39,-86.83,-91.39,-130 BF_TEST_SELECT=1,2.0`, the hill ahead of the start at 4.4-5.1 s): the slope fills the
  picture close up and the raised gun is inside it, out of sight, for about a second (the gun view's pivot eyes stay 1.7 m over
  the feet and its gun in the picture).
* **F7 into the body view** hides the body for a frame, until the step has raised its arms and placed its eyes (`raised`), and
  the next frame Tex's left shoulder pad is at the picture's left edge (the body turning to the raised stance). **P** into it
  leaves three frames of an empty picture (the camera in, the body not yet drawn).
* **The Jax-iC** (Tex's gun at e34's start) is drawn with its side tube lying across the picture, pointing left, in both views
  (#268's gun view too): its muzzle hardpoint's direction, which the aim turns onto the crosshair, isn't along that tube. Not
  looked into.
* **The gun body has no hand** (the product owner's call), and a grenade appears from where the hidden body's hand
  is, lower right, with no hand holding it before.
* **No shadow of the body in the gun view** (the leads' risk: a hidden body casts none, and the gun is kept out of the shadow
  pass). The body view's body casts its own, headless. Hawk's stealth (her skin's fade and refraction) isn't applied to the
  gun view-model, which stays whole while she is cloaked; in the body view her body and gun fade as in the third person (not
  looked at).
* The squad's members' depth fade by the camera (`body_alpha`) takes the eye as the camera's place: a squadmate right at
  the camera is faded.
* A level's pillar or wall the camera is *inside* (the flat floor's pillars aren't solid to the eyes) shows a flat colour: only
  the guard of the eyes' offset keeps it off walls, not collision of the camera itself.
* **Known, from #268's tester's pass** (their symptoms; the causes weren't looked at beyond the first suspect):
  * A3: the wall's draw-back moves the gun toward the camera, so it is drawn larger against a wall.
  * A5: the low-health blur's focus on the crosshair's point clears in open scenes (nothing in range to hit: the point is as far
    as the shot's range, the first suspect).
  * A6: in #268's arms view the test hooks' autopilot (`BF_TEST_GOTO`) drifted from its line (the raised stance's turning on a
    move, the first suspect); the body view keeps to it within 0.05 m in 18 m ("Checked").
  * A7: a short, sideways tracer near a face (a shot that leaves the eye at a close target, the first suspect). The body view's
    pillar and wall shots show a cause of a short steep one: a muzzle just short of what the crosshair is on fires from under
    the ray up to it ("The shots leave the muzzle").
* **The pad**: nothing is bound (#456); the keys are P and F7.
