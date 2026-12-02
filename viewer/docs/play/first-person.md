*Part of [play/](README.md).*

# The first-person view (#268, demo-own)

**Not the original's.** Brute Force is a third-person game and has no first-person camera (below), so nothing here
is matched to footage and no take exists for it. It is the product owner's option: P turns it on, the follow
camera ([camera.md](../camera.md)) stays the default and the faithful view, and with the view off the game is the
one before it (0 differing frames against main, "Checked"). The code is `src/bin/play_first_person.rs`, with the
camera's side in `src/bin/play_camera.rs` (`Eye`, `pivot_with`, `hides_body_within`). Values that come from the
game's data say so in their comments (the head pivot, the scope camera's numbers, the `los` hardpoint); every
other number is the demo's choice and is called one.

## Controls and test hooks

| | |
|---|---|
| **P** | the view on and off, for the controlled character. In play only, and not under a menu or a stopped clock. **In the map editor's edit mode P is still the scenery tool's**; on the test map (`--test`, where P was the scenery tool's in play too) that menu opens on `\` in play now, and P in edit mode as before ([editor.md](../editor.md), [testtools/README.md](../testtools/README.md)). Bound to the key directly; **it moves to the action layer with #456** (the input epic #455), and no pad button is picked |
| **F7** | the view's body, `gun` or `arms` (below), and the view on. The two can be compared in one session |
| `BF_FIRST_PERSON=gun\|arms` | starts in the view, in that body (P then turns it off, F7 changes the body) |
| `BF_TEST_FIRST_PERSON=<s>[,<s>...]` | P pressed at those times of the controlled character's clock; `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7 |
| `BF_FIRST_PERSON_EYE=pivot\|los\|scope` | where the eyes are taken from (below); by default the pivot for `gun`, the scope's for `arms` |
| `BF_FIRST_PERSON_ARMS=clavicle\|upper\|forearm` | where the arms view's meshes are cut (default `forearm`) |
| `BF_FIRST_PERSON_LOG=1` | each change of state, each gun's fit (its reach and up) the first time, the arms' triangle count, and twice a second the eyes, the speed, the dip, the reload's, the kick, the convergence distance, the wall's room and the muzzle in the camera's space |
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
aim, as in [camera.md](../camera.md)). The eyes' place is one function (`FirstPerson::begin`), three sources:

* **`pivot`** (the default of the gun body): the game's head pivot, over the root node (so the spine's twist toward
  the aim doesn't swing it), x 0.7 kneeling with the crouch's share eased over 0.1 s (`EYE_CROUCH_TIME`), lifted
  `EYE_UP` 0.07 m and moved `EYE_AHEAD` 0.15 m along the aim's heading (the `los` point is 0.07 up and 0.14 ahead of
  the head bone for Tex, 0.09 and 0.12 for Flint, 0.07 and 0.11 for Hawk, 0.01 and 0.18 for Brutus: the leads' §1.3,
  rounded). **No bob and no turn of the head's**: the game built its pivot's leash for that, and the head bone bobs
  10-15 cm at a run (22 cm at Brutus's walk, 42 cm at his dash) and looks around by 38 degrees in the idle. The eyes are
  **kept off a wall**: a ray from the pivot along the heading, the offset held to what it leaves less
  `EYE_CLEARANCE` 0.25 m (the pre-#126 scope eye's guard, `git show e25467f^:viewer/src/bin/play.rs`, `camera_pose`).
* **`los`**: the head's `los` hardpoint, its height over the root node low-passed (`LOS_FILTER` 0.1 s), its place
  ahead of the root the idle's, along the aim's heading, the same wall guard (Brutus's head is 0.76 m ahead of his hips).
* **`scope`** (the default of the arms body): the game's scope camera, `camera::SCOPE_PIVOT` 0.5 m over the hips and
  `SCOPE_BOOM` 0.5 m back along the aim, kept off a wall behind.

## The camera: through the rig

The eyes go **through the follow camera's rig**, not only onto the camera entity (`camera::update` takes an `Eye`):
the rig's pivot is the eyes and its boom nothing, so the one `camera::view` that the crosshair's ray, the shots, the
throws, the aim pose, the scope's re-aim and the lock box read gives the eyes, and the reticle and the shots can't
split. The boom run in to 0, the rig's distance eases by the game's own ease (FUN_00070090: 0.14 s in, 0.2 s
out), so P is a quick dolly into the head and out again. Meanwhile the leash and the dead zone are reset to the
follow camera's own pivot each frame, and the boom's direction kept on the type's, so P again is the follow camera
coming out from the head as it was. The squad's other members' rigs are cut to their third-person places every frame
as before; only the controlled one is first person.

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
  as the scope's focus does. The demo's choice.

## The gun alone (`gun`)

The body is out of the picture and **the game's own gun model hangs in front of the camera**: its weapon entity is
re-parented under a rig on the camera (so it, its muzzle effect, its flash, its light and the casings it throws, which
all hang on it, follow), its transform written each frame. Placed so its grip is at `GRIP_AT` by the gun's class (0 pistol,
1 rifle, 2 cannon: right, up, back in the camera's space; the rifle's is the leads' starting offset, the grip of the
game's own hold seen from its scope camera, about 0.25 right, 0.2-0.3 down, 0.5 ahead, drawn in a little and back, §4.4),
the barrel **aimed at the crosshair's ray** (at the distance the crosshair is on, held to 6-40 m and eased, so a
pillar passing the crosshair doesn't shake the gun), upright by its muzzle hardpoint's up. The left hand's (Tex's
Berserker second gun, Kingman's left-side gun) is the mirror. **Procedural motion only** (no hand, no authored clip):

| Motion | By | |
|---|---|---|
| a kick | each shot: `Player::recoil` (1, falling by exp(-16 t)) | 5 cm back and 0.05 rad up |
| a bob | the ground speed (not in the air): 0.7 + 0.12 v cycles a second, 8 mm across and 12 mm up, up to 6 m/s, 1.5x at a sprint | and a breath at rest (2 mm, 0.4 Hz) |
| a lag behind the turn | the aim's rate of turn x 0.018 s, at most 0.08 rad, closing over 0.07 s | the gun swings the other way, 0.35 m a radian across |
| raised | a shot lately, the right mouse, a skill holding the gun up | 3 cm in and up |
| a dip | a switch, a throw, an item, a weapon pickup, a skill's toggle, no gun in hand between a switch's drop and grab | 0.36 m down, the muzzle 0.3 rad down, over 0.08 s |
| a reload | the reload clip's own length (`Loaded::reload_clips`): down over 0.2 s, held, up over the last 0.25 | lowered, tipped up and to the left |
| a rise | the view taking the gun over (the camera's arrival, the scope's end, a hand-over) | 0.3 m from below over 0.22 s |
| a wall | the room the camera's forward ray leaves, less the gun's length ahead of the eyes and 6 cm | drawn back toward the camera by the difference, at most 0.34 m |

**The shots leave the view-model's muzzle** (`Player::view_muzzle`, read by play.rs `step_player`, as in the scope they
leave the eye along the crosshair's ray): toward what the crosshair is on, so the tracer starts where the flash is.
Without that they would leave the hidden body's hand, below the picture. The muzzle stays in front of a wall because the gun
is drawn back. **No shadow**: the hidden body casts none and the gun's meshes are kept out of the shadow pass (a floating
gun's shadow at the player's feet isn't wanted); a **known gap** the leads named.

## The own arms (`arms`)

The character's own third-person arms and gun with **their real fire, reload, throw, switch and carry animations**, seen
from the game's scope camera, with the head and the rest of the body left out. The skin meshes are split by material, not
by body part (the leads, §3: Tex's four geosets happen to be legs, head, arms and torso; the others mix arms with legs or
torso), so the cut is **per triangle by bone**: each of the body's skinned meshes is cut in place to the triangles whose
three vertices have at least half their weight on the arm bones (`arms::arm_triangles`) and put back whole when the view
is left, control passes or the body is new. The cut is at the **forearm** (`BF_FIRST_PERSON_ARMS=forearm`, the default:
the forearms and hands), or the upper arm (`upper`) or the clavicle (`clavicle`): from the scope camera the upper arms
hang beside the camera and fill its sides in the carry poses, with the shoulder's open end showing. The guns that aren't
in a hand (stowed on the back or hips) are hidden meanwhile. The see-through copies and refraction twins of play_stealth.rs
share the mesh handles and are cut too.

**Why the camera is the scope's.** From the head ( `los` or the pivot) nothing of the third person's arms is in view: in the
ready pose the trigger hand is 0.4-0.6 m under the head and the muzzle 27-40 degrees below the view's axis, under the
picture's bottom edge (27.7 degrees), and in the carry poses nobody's hand is in view (the leads' §4.3). From the game's own
scope camera the hands and the muzzles are in the lower right of the picture, like a shooter's view-model, from the game's
numbers. The cost is that the camera is 0.5 m behind the chest: the arms are seen from behind. `BF_FIRST_PERSON_EYE=pivot`
shows the empty view.

## The rules (hand-over, death, cutscenes, the editor)

| | |
|---|---|
| **A hand-over** | the view stays (it is the demo's, not a character's): the new character is seen from its eyes, **facing its own heading** (`clear_follow_yaw`, which looks for room for the third-person boom, isn't asked), the camera cut to them as always, the gun view-model coming up. The character left behind is drawn again: **a bug the leads found, fixed here**: the follow camera hid the controlled character's body in the scope and wrote only the controlled one's visibility, so a hand-over made scoped left that member undrawn until controlled again ([squad/hand-over-and-name-label.md](../squad/hand-over-and-name-label.md)) |
| **Death** | the view is suspended while the controlled character is dead: the death camera takes the view as before (the body shown, its guns dropped from where the view-model was), or the follow camera stays on the body with nobody to take over. The member control passes to is seen from its eyes |
| **A cutscene** | suspended while a script's camera is the view (`script::Cutscenes::camera_shown`, the level's end cameras and `BF_SCRIPT_CAM` too): the controlled character is drawn in the scenes staged for the follow camera, and the view comes back after, the camera easing in |
| **Knocked down**, not in the world, the editor's stand-in | suspended (the third person on the body); the view comes back when they get up |
| **The test tools' free camera** (F) | suspended while it is on |
| **The map editor's edit mode** | its own camera and keys; the view doesn't act, and the gun view-model goes with the squad's bodies (`reap`: its weapon entities hang under the camera's rig, not under their body, so a body despawned from outside, by the editor, a restart or a level's end, would leave them in front of the camera). F5 into play keeps the view |
| **A level switch** | the view stays |

## Checked

With the view off the game is the one before it. With the baseline `bf_main/bf_play_b028004.exe` and this build
(`BF_CAPTURE`, 15 fps, `tools/capture_diff.py frames`): **0 of the pictures differ** in each of e34 with
`BF_TEST_GOTO` and `BF_TEST_FIRE` / `BF_TEST_RELOAD` / `BF_TEST_THROW` (60), e34's opening with its cutscene (90),
sdm_e34's start (60), Flint's scope in, level 2 and out on the flat floor (80), a hand-over (90), a death and its death
camera (110), a scoped hand-over (90) and a test session's play (60). The scoped hand-over's frames don't differ because
the member left behind isn't in view there; the fix itself was read from a temporary print of each member's root's
`Visibility` (`Hidden` for Flint from the cut on in main, `Inherited` after).

The view, by eye (the frames and their contact sheets are in the developer's scratchpad `t268dev/sheets/`; recipes here
use `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, the flat floor `BF_MAP=flat BF_NO_SQUAD=1
BF_TEST_GOTO=0,0,0,0`, or e34's start, `BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_GOTO=-91.39,-86.83,-91.39,-130 BF_CAMERA_PITCH=-0.02`):

* **All seven squad guns** (`BF_TEST_WEAPON=`; LZR-23, Minigun, Feral Cutter, Bower 20, L-Shot-50, LZR-10, Foley 356
  Tact) in the lower right, upright, pointing at the crosshair, none through the picture's edge; the Minigun, a metre long,
  seen from behind with its two handles.
* **Firing** (`BF_TEST_FIRE=1`, `BF_TEST_TRIGGER=<from>-<to>`): the muzzle flash and light and the casings at the view-model's
  muzzle, the tracer leaving it for the crosshair's point, the kick; the Bower's smoke, the Minigun's flash. **Walking and
  sprinting** (`BF_TEST_GOTO` and `BF_TEST_SPRINT`): the camera doesn't bob, the gun does. **A wall**: running into e34's rock the
  gun is drawn back until its rear shows.
* **A reload** (`BF_TEST_TRIGGER` then `BF_TEST_RELOAD`, the Bower 20), **a switch** (`BF_TEST_SWITCH`: the gun dips away, the
  other rises), **a throw** (`BF_TEST_THROW`: the meter, the dip, the grenade leaving the hidden hand), **Tex's Berserker**
  (`BF_TEST_SKILL=1`: the Minigun in the left hand and the LZR-23 in the right, both firing).
* **The scope** (Flint, `BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`): the view-model goes at the first zoomed frame, the scope frame
  and both levels are the third person's, the gun rises on the way out. The three columns of the Flint sheet agree in the scope.
* **P** (`BF_TEST_FIRST_PERSON=1.5,3.5`): in two frames at 15 fps the camera runs in to the head and the gun rises; out, the body
  comes back see-through as the camera leaves it. In a test session `BF_TEST_KEYS="1.5,p;3.0,backslash"` turns the view on and
  then opens the scenery menu (its title reads "(\ / Esc: close)").
* **The editor and a level switch**: `--test BF_FIRST_PERSON=gun BF_TEST_EDIT=2.0 BF_TEST_PLAY=4.5` leaves the edit camera
  with no gun in front of it and the new body's gun back when play starts; `BF_TEST_LEVEL=2.0,sdm_e34` keeps the view on
  the new map with its gun. (Before `reap` the gun stayed in front of the edit camera.)
* **A hand-over** (`BF_TEST_SELECT=1,2.0`), **a death** (`BF_TEST_DIE=2`: the death camera for the 4 s, the next member's view
  after it) and **e34's opening cutscene** (the view comes back at t = 23 s, when it ends).
* **The arms** (Tex, Hawk, Brutus, Flint; both the cuts): the arms and the gun in the ready pose, the real reload (the left hand
  to the magazine), the throw (the arm swinging the grenade up), the flash at the muzzle.

Unit tests (`cargo test --bin bf_play first_person`): the reload's dip, a gun's turn onto its aim without roll, the arms'
triangles by their weights and the hooks' times.

## Not done, guessed, or looks off

* **The eyes' numbers** (`EYE_UP`, `EYE_AHEAD`, the filters), **every gun offset and every motion's size** are the demo's own,
  tuned by eye; the product owner judges them. One offset per class serves all the squad's guns; a gun far from the squad's
  shapes (the Jax-iC, 1.25 m long) is large in the picture.
* **The arms view is seen from behind the chest**, as above, and **shows little in the carry poses**: standing or running
  with the gun lowered the hands are at the picture's bottom corners or out of it; the **cut ends are open**: the elbow's
  end shows as a ragged flap where the support arm is in view; the muzzle blasts of the big guns (the Bower's) can fill the
  picture for two frames, at about the distance they are drawn at in the gun body's; the upper arms are cut out
  by default.
* **The gun body has no hand** (the product owner's call), and a grenade appears from where the hidden body's hand
  is, lower right, with no hand holding it before.
* **No shadow of the body in either view** (the leads' risk). Hawk's stealth (her skin's fade and refraction) isn't applied to the
  view-model gun, which stays whole while she is cloaked; the Vengar view's heat figures and the OrgSen's thermal view
  weren't looked at in the view; Edward Kingman's two-handed class (#407-#410, the reach to the holsters) has the
  view-model only while a hand holds a gun still, not looked at.
* The squad's members' depth fade by the camera (`body_alpha`) takes the eye as the camera's place: a squadmate right at
  the camera is faded.
* A level's pillar or wall the camera is *inside* (the flat floor's pillars aren't solid to the eyes) shows a flat colour: only
  the guard of the eyes' offset keeps it off walls, not collision of the camera itself.
* **The pad**: nothing is bound (#456); the keys are P and F7.
