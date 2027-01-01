*Part of [play/](README.md).*

# The first-person view (#268, #465, #468, #482, #484, #497, demo-own)

**Not the original's.** Brute Force is a third-person game and has no first-person camera (below), so nothing here
is matched to footage and no take exists for it. It is the product owner's option: P turns it on, the follow
camera ([camera.md](../camera.md)) stays the default and the faithful view, and with the view off the game is the
one before it (0 differing frames against main, "Checked"). The view is **the character's whole body seen from its
eyes** (#465): its head cut out (its shadow keeps it, #497), **its arms and its gun as its own clips move them** (#482), carried lowered until it
aims, fires, steps sideways or crouches and raised then (#468), and moved up into the picture as one piece, in the view's
frame ("The whole body", #484). #468's hand-placed holds and the arms' reach to them are gone (#482, the product owner's "clip
motion, shifted up"). The move is only drawn: the corpse, the hit parts and the other cameras take the body as the game poses
it (#484, "The game's pose and the drawn one").
#268's two earlier forms, the gun alone in front of the camera and the arms cut at the elbow, are gone (#465, the product
owner's call; "History"). The
code is `src/bin/play_first_person.rs`, with the camera's side in `src/bin/play_camera.rs` (`Eye`, `pivot_with`,
`hides_body_within`, `pitch_limits`, `ease_pitch`) and the body's pass in the character's step (play.rs `step_player`,
`first_person::raise`). Values that come from the game's data say so in their comments (the head pivot, the `los`
hardpoint, a gun's mount in its hand and its FOREGRIP, the hand's SUPPORT_HAND, the clips the body plays); every other
number is the demo's choice and is called one, the ones fitted by eye a guess.

## Controls and test hooks

| | |
|---|---|
| **P** | the view on and off, for the controlled character. In play only, and not under a menu or a stopped clock. **In the map editor's edit mode P is still the scenery tool's**; on the test map (`--test`, where P was the scenery tool's in play too) that menu opens on `\` in play now, and P in edit mode as before ([editor.md](../editor.md), [testtools/README.md](../testtools/README.md)). Bound to the key directly; **it moves to the action layer with #456** (the input epic #455), and no pad button is picked. F7, #465's first key for the body, is free again |
| **First-Person View** (OPTIONS' Gameplay tab, #510) | the `first_person` setting ([../settings.md](../settings.md), [../menu.md](../menu.md) "OPTIONS"): the view the demo starts in, and **at once when it changes** (`toggle` sets the view to it in the first frame of play after the change, before its pause check, so a change made under a menu is in force when it closes). **P still switches the view in play and leaves the setting alone**: the setting is the start, not the state, and the view still stays through a hand-over and a level switch. Off by default |
| `BF_FIRST_PERSON=1` (or `body`) | starts in the view (P then turns it off); decides the start over the setting (any other value, `0` too, starts out of it) |
| `BF_SEAT_HORIZON=<slope>,<lean>,<s>` | in a vehicle's seat (#1002): how much of the vehicle's slope and of its lean the view takes, and how soon ([vehicles.md](vehicles.md#vehicles-the-view-from-the-seats-1002)) |
| `BF_TEST_FIRST_PERSON=<s>[,<s>...]` | P pressed at those times of the controlled character's clock. A press that falls due while the clock is stopped is made when it runs; each map's start (`OnEnter(AppState::Playing)`: a level, a switch, a restart) starts the times again from 0, a hand-over doesn't |
| `BF_FIRST_PERSON_EYE_TIME=<s>` | the eyes' two low-passes' time constant (default 0.08; 0 takes the head's place unsmoothed) |
| `BF_FIRST_PERSON_SHIFT=<carried>,<ready>[,<behind>[,<ahead>[,<reach>[,<turn>[,<low>[,<side>[,<steep>[,<steep turn>[,<side min>[,<muzzle>]]]]]]]]]]` | the arms' move into the picture (`Shift`, #482 and #484, below): how far under the eyes the gun hand's wrist is brought, carried and raised (m; default 0.25, 0.2), how far behind the eyes' plane the shoulders stay (0.05) and the most the arms go ahead (0.5), how far ahead of the eyes the carried wrist is turned out (0.3), the most the carried arms are turned for it (degrees, 34.4) and the least the carried barrel stays under level (degrees, 2.9), how far out to its own side the gun hand's wrist may be (0.25), how far under level the carried barrel may point (degrees, 20) and the most the arms are turned for that (degrees, 68.8), how far out the raised wrist is brought at the eyes' plane (0.15) and how far ahead of it the muzzle is brought (0.4). **Each field is read by its place**: one left out, empty, not a finite number or under 0 is the default's (#484: a bad field moved the later ones down a place, and a negative `<ahead>` panicked). `BF_FIRST_PERSON_SHIFT=0`: no move, the arms where the clips have them (nothing of the gun is in the picture then) |
| `BF_FIRST_PERSON_READY=1` | keeps the character in its aimed stance and the gun raised all the time, as #465 had it (#468: the default is the game's ready logic, "Carried and raised" below) |
| `BF_FIRST_PERSON_HANDLE=<m>` | how far inward along a heavy gun's side handle from its FOREGRIP the off hand grips, for every character (default each one's own, `handle_hold`: 0, the game's FOREGRIP, for the deathmatch Hunter Lord and the Shrike Heavy, 0.1 for Tex, 0.01 for anyone else, #977, #1010) |
| `BF_FIRST_PERSON_HEADLESS=1` | the controlled character's head cut out in the third person too, to look at the cut from outside (its shadow whole, as in the view: #497); `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves the view's camera that far off the eyes in its own frame (m), the arms still posed for the eyes; in a vehicle's seat too (#1002), and never the third person's |
| `BF_VIEW_AT=<x>,<y>,<z>,<yaw>,<pitch>` | the camera's hook ([camera.md](../camera.md), #498): the drawn view from a fixed world pose (degrees), the aim's ray, the controls and the view's eyes unchanged (the crosshair's lock is picked in the drawn view: use it with no target in view), so the body, its arms and its shadow can be looked at from one place while the aim pitches (`BF_FIRST_PERSON_OUT` rides the eyes and the aim's pitch, and the third person's follow camera swings with it) |
| `BF_FIRST_PERSON_LOG=1` | each change of state, the head cut's triangles and caps (and how many meshes it changed and the whole copies that cast their shadow, #497), and twice a second the eyes (`BF_CAMERA_LOG` has the camera itself, as it is placed after the collision), how far the deathmatch Hunter Lord's arms, or the Shrike Heavy's with a cannon, go up with them and the Hunter Lord's off arm's shoulder down, where they do ("The eyes"), the bob they took out, the gun's lift (0 carried, 1 raised), the view's turn of the body (rad), the arms' move (its turn in degrees and its shift in the view's frame, m, right, up and back: now, and the playing clips' carried and ready), how far the arms are carried round the root's column and turned about the eyes' to the clips' heading (degrees), the pickup's hold and the crouch's (the deathmatch Hunter Lord's moves with the gun up count as the crouch's way; 0-1; and how far the crouch's is at the raised place, `held_up`, and has let the joints go to an upper-body clip, `Raise::free`), the stance idle's barrel pitch, the aim's turn across and its pitch (degrees) with the spine's turn it took back and the whole of it (`Player::aim_turned`, `aim_taken`) and the raised arms' own while the hold has them there, the wall's draw back, each arm's guard (right, left), the gun's muzzle in the picture (degrees under the view's middle, the bottom edge at 27.7, and right of it) and its barrel's way off the crosshair's ray (degrees right of it and over it) and off the line from the muzzle to where it is aimed (the ray `AIM_AT` m out: the ray's less the barrel's toe-in, a degree or so with the muzzle far right), each arm's share, handle hold, wrist, elbow and shoulder in the camera's space, and the off hand's distances from the gun's line and its FOREGRIP in the clips' pose and as drawn. `BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs that often |
| `BF_TEST_KEYS="<s>,p"` | P through the keyboard path in a test session (`backslash` is a named key too) |

The mouse look, WASD, the aim (right mouse), the shots (left mouse), reload, switch, the grenades (G), the scope
button and the HUD are as in the third person: **the HUD is unchanged**, the crosshair stays where it is (6 degrees
above the view's axis: the camera's ray through it is what the guns, the lock box and the throws aim by, from the eyes).
The hooks that drive the aim and the move drive the view too: `BF_TEST_SWEEP` turns it (the mouse's turn) and
`BF_TEST_STRAFE` moves the character sideways or back without the right mouse (A, D, S), "Checked".

## What the game has

Read for #268 (todo/268-first-person/leads.md; the code map's [camera](../code-map/camera.md) and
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
  head), which is why the view moves the arms and the gun up into the picture ("The whole body").
* **Where the support hand goes**: each gun's `off_hand_attach` hardpoint (h_ea5e02f2, weapon.rs `FOREGRIP`), which the
  item-in-hand holder (0x13da00) puts on the character's `left_hand` (h_f8474385, `SUPPORT_HAND`); Tex's carry clips have his
  support hand on it, 2.7 cm off on average (weapon.rs). On a rifle it is on the fore end, 0.11 m under the barrel's line; on
  the heavy guns (weapon-type 2, every one in the levels' objecttypes: the RVG50 Minigun, the Therm Sweeper, the Sweeper V, the
  Saryl-99, the Confed LZR-50, the A50 Bioreactive, the Jax-iC, the PU Cutter, the Rail CLVR) it is a **side handle 0.42-0.43 m
  left of the barrel's line**, 0.66 m ahead of the trigger grip.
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
aim, as in [camera.md](../camera.md)). The eyes (`raise`, `place_eyes`) are **the head's `los` hardpoint where the
character's step poses it**, in the model's space (the root node's frame: the root's move and a jump's height are followed at
once):

* **The head's place is the locomotion's** (the walk, the run, the crouch, the jump, before the upper-body clips), moved by as
  much as the torso the clavicles hang from (`Bip01 Neck` on the four) is moved by the clips and the aim, but not turned with
  it: a reload's look down at the gun, a switch's look over the shoulder and its twist of the torso a quarter turn and more to
  reach the back (which swung the eyes 0.3 m back over the shoulders, the collar and the neck's cap in the picture) leave the
  eyes where the head is carried; a lean takes them along.
* **Two first-order low-passes** (`BODY_EYE_TIME` 0.08 s each, `BF_FIRST_PERSON_EYE_TIME`): the head bone bobs 10-15 cm at a
  run and 42 cm at Brutus's dash, which they bring to a few centimetres, and a kneel's 0.4-0.5 m drop follows in about a quarter
  of a second. **No turn of the head's**: the camera turns with the aim.
* **The deathmatch Hunter Lord's arms and gun go up and down with his eyes while he runs and dashes** (#977: `dash_share`,
  `DASH_ARMS_LIFT`, `DASH_OFF_DROP`; Reloaded's own, fits; the product owner chose it over #935's camera put 0.12 m higher,
  which it replaces). A player's runs and dashes on his dash's clip ([ground-speed.md](ground-speed.md)), which takes his head
  up and down by 0.29 m in every step. The low-passes take that out of the eyes and his arms, posed by the clip, kept it: his
  gun hand stays 0.18-0.31 m under his head but went from 0.45 to 0.06 m under the eyes, and brought the Minigun up through the
  camera once a loop. By the clip's weight in the pose, both clavicles now take back as much as the eyes lag the head, up and
  down (so the arms stay as far under the eyes as the clip has them under the head), and go 0.02 m up from there; and his off
  arm's shoulder goes 0.2 m lower, its hand kept where it is (`lower_shoulder`), or its plate, level with the eyes and over them
  in this clip, filled up to a quarter of the picture once a stride before he had his own hold on the handle (which brings that
  shoulder to the bar: with it the plate stays out of the picture either way). **Looking down, they go up to 0.12 m lower**
  (`DASH_DOWN_DROP`, coming in from 0.2 to 0.6 rad under level, `DASH_DOWN`): the eyes look down on the Minigun he carries under
  them, and as near them as at a level look it and his left arm covered up to 68% of the picture 0.9 rad down and 48% on average
  as he moved, where 0.2.1, its camera this much higher over him, had 76% and 35%. Lowered, they cover 30% on average, and at
  most 39% once he is under way; standing, 56%. Moved after the turns and the arm guard, so the gun stays in his hand as they
  have it, and before his off hand goes on the handle; a weapon pickup's hold, which has taken the whole lag off already, fades
  the move out with it. Standing, and walking or backing off with the gun down, his arms are where the clips have them; on any
  move with the gun up they are held where it stands raised ("The crouch's way down and up"). "Checked": "The Hunter Lord's gun
  (#935, #977)".
* **So do the Shrike Heavy's as he runs and dashes with a cannon** (#1010: `runs_with_bar`, `run_share`, `RUN_ARMS_DROP`,
  `RUN_DOWN_DROP`; Reloaded's own, fits). His run's clip, one for the gun up and down, throws the gun 0.33 m up and down under the
  smoothed eyes. With his fist on the end of the cannon's bar (below) his wrist is on the view's middle line, 0.2 m ahead of the
  eyes, and it went from 0.20 m under them to 0.12 over: once a stride his forearm passed right in front of the camera. (On 0.2.1
  the hand was against the gun's side, 0.2 m further right, and his arm crossed less of the picture.) By the weight of his run's
  and his dash's clips both clavicles take back as much as the eyes lag the head and go 0.05 m down from there, and up to 0.2 m
  more as the view looks down, coming in as the Hunter Lord's do; his off shoulder needs no lowering. It eases in and out as a
  cannon is changed for another gun on the run (`Raise::bar_run`, over `IK_TIME`). He stands up to move from a crouch (his motion
  set has no crouch walk), so it is the same then. In a diagonal, a side step, a run back and a walk, other clips, and with any
  other gun his arms are where the clips have them. "Checked": "Everyone's hand on a cannon's bar (#1010)".
* **The Hunter Lord's first step of a run no longer snaps his arms round** (#977): he idles on his general idle, none of the stance's poses
  (#932), so the run's heading (`Raise::lag`) came in whole at the first step, turning his arms 32 degrees and jumping his gun
  204 px across the 1280 px picture at 60 frames a second. For him it now comes in by the stance's poses' share of the blend
  (`posed_share`), and so it does for **anyone with a cannon in hand** (`heading_eased`, #1010): the ferals, the shamans and the
  Shrike Heavy stand on a general idle too, and a run begun at a slant or back took the ferals' and the shamans' gun hand 72 to 86 cm
  in one step of 60 a second, the off hand on the bar with it; now it goes 18 to 29. The Heavy's goes 31 to 43 either way: his gun
  comes up in that same step ("Everyone's hand on a cannon's bar", below). Tex's and Brutus's idles are the stance's, so nothing
  changes as they start. With their other guns the ferals', the shamans' and the Heavy's heading still comes in whole.
* **Under the ceilings of the parked troop ship** and of the Phoenix (#982) every character's eyes are held, 0.10 m under them
  (`OVERHEAD_CLEAR`; #983, Reloaded's own: play_ships.rs `eyes_under_ceiling`, the last step of `place_eyes`). The Seer Priest's and Shadoon's stand 2.3 m over the floor,
  and that ship's cockpit is 2.3 to 2.8 m high: they looked out over its ceiling. Where they are held down their own hands and shoulders
  come into the picture, as the body stays as tall as it is. Without the ship, or away from it, the eyes are where they were
  ([maps/troop-ship.md](../maps/troop-ship.md), "Cameras").
* **Carried over the root by the heading the body turns to, not the one it has** (`eye_heading`: the aim's, less the gun's
  yaw in the stance's pose, `Player::muzzle_off`, "The stance"; the aim's own unarmed). The camera turns with the mouse at once and the body after it
  at `TURN_RATE` (9 rad/s), and the head's `los` is 0.1-0.8 m ahead of the hips the body turns about: carried by the body's own
  heading, it swung round the hips under a camera that had already turned (Brutus's eyes slid a metre over three frames after
  a quarter turn of the mouse, Tex's 0.3 m: #465's review). Carried so, they turn with the view and stay put as the body
  catches up; they are off the head by as much as the body is off that heading (a run's diagonal, the turn's catch-up), where
  the head is cut out of the picture.
* **Looking down, the eyes move ahead** along the aim's heading by `LOOK_DOWN_AHEAD` 0.2 m x the square of the sine of the
  pitch below level (under 1 cm at the default -0.2 rad, 0.15 m at 60 degrees, 0.20 m at 85), as a head bends forward to look
  at the feet: from the `los` itself the chest is right under the eyes and hid the legs (Hawk's collar and Tex's vest filled the
  lower half of the picture).
* **Kept off a wall**: a ray from the root's column at the eyes' height to them, held `EYE_CLEARANCE` 0.25 m short of what it
  meets (`off_wall`; the pre-#126 scope eye's guard, `git show e25467f^:viewer/src/bin/play.rs`, `camera_pose`). **The column
  is one outside the walls**: the camera's eyes are placed again on the root where the collision has left it (`begin`, after
  the step), and the step's own (`raise`, which the arms are posed for) test from where the root was left the frame before
  (`Player::prev_xz`). The step moves the root before the collision pushes it out of what it moved into, and a ray from inside
  a pillar meets nothing: at a 15 fps step Tex running into one had his eyes inside it (the floor past it in the picture) and
  Hawk backing into one had hers behind her head (her hair and the neck's cap filling the picture; #465's tester, round 3).
* **The view's first frames**, before the step has made its state (the camera still coming in to the eyes), take the `los`
  point from the last pose, placed the same way (`place_eyes`). #465's first form took the body's own heading there and no wall
  test, so a body turned away from the aim put the eyes behind it and, nose to a wall, through it (the reviewer's finding).
* **The pitch**: in the view the aim may look down to **85 degrees** (`camera::BODY_PITCH_DOWN` 1.48 rad,
  `camera::pitch_limits`: at the game's 60 the feet are under the picture's bottom edge); up stays at the game's 60
  (FUN_0011e7c0), and so does **the scope**, whose re-aim clamps to the game's limits (FUN_0011e7c0). A pitch the view leaves
  under 60 degrees down (P off, or the scope taken, while looking down past it) isn't snapped up: it is held as the limit and
  **eased back up** to 60 (`camera::ease_pitch`, `PITCH_EASE_TIME` 0.1 s, all but there in a third of a second, as the camera
  eases out of the eyes), and the hooks that set the aim every frame keep the eased turn (`Rig::hook_turn`), as they keep the
  scope's re-aim, and give it back when the view looks down again (`Rig::eased`: P off and on again left the autopilot at the
  eased -1.047 for good, the reviewer's; now at its -1.4 again once the view is back). #465's first form snapped it 20-25
  degrees in one frame on P, and let the scope look down to 85.

| Head and eyes, m, in the idle | Tex | Brutus | Flint | Hawk |
|---|---|---|---|---|
| the `los` ahead of the hips (the eyes' arm round the turn) | 0.23 | 0.76 | 0.10 | 0.09 |
| the `los` ahead of the shoulders | 0.1-0.2 | 0.6 | 0.1-0.2 | 0.1-0.2 |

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
  `BODY_OUT`, on the way in and out, so the camera never shows the head's and the chest's insides: the body vanishes as the
  camera comes within a metre of the head and comes back as it leaves). It is drawn again once the camera has come in to the
  eyes (`ARRIVED`: no more than 0.05 m behind them along its boom, or past them, where the game's ease overshoots by a few
  centimetres) and the step has posed the arms, the head cut out of its meshes; in the scope it is hidden as in the third
  person. The overshoot was once taken as a distance, and Brutus's (0.055 m past the eyes) and Tex's (0.063) put the arms out
  of the picture for the frame after their first (round 4). **The head is cut the frame the camera comes within the metre**,
  which draws no body: the frame before it, the camera on its way in (1.9 m from Brutus's eyes, 2.2 m from Tex's), shows the
  body whole with its head (from behind, Brutus's is under his shoulder plates: "Checked").
* **The scope**: pressing the scope button takes the follow camera's scope view as it does (the camera blends from the
  eyes to the scope's rig by the scope's progress, the field of view narrows, the body and the guns are out of the
  picture, the scope frame is drawn); leaving it blends back and the body is drawn again with its raised gun. Flint's second
  level too.
* **The low-health blur** (play_dof.rs): the game focuses it on the hips' depth along the view, which from the eyes is
  about 0 (the whole picture would be out of focus at the near plane); in the view it focuses on the crosshair's point,
  as the scope's focus does. The demo's choice ([depth-of-field.md](depth-of-field.md)).

## The whole body

The character's **whole body on its own clips** (the stand, the walk, the run, the crouch, the jump, the fire, the reload,
the switch, the throw, an item's use), **its head and neck cut out of its meshes**, **its arms and its gun as the clips move
them, moved up into the picture as one piece** (#482): looking far down shows the feet as they walk below the arms, and the
body casts its shadow, **with the head** (#497: the whole body's, "The shadow keeps the head" below). Everything here is the demo's; the clips, the meshes, the hardpoints and the skeleton
are the game's. (How much of the body shows looking down is the product owner's call, kept as it is: the feet from about 80
degrees down, -1.4 to -1.48 rad, the torso never, behind the arms and the gun, and Brutus's legs not at all, "Not done".)

* **The stance.** #465 had `Player::fp_ready`, set on the controlled character while the view is up, join the conditions of
  `upper_aim` in play.rs `step_player` (the right mouse, the post-shot hold, a skill holding the gun up): the ready pose of
  the aimed stance, the one the game draws the arms in when shooting, whatever the character did. **#468 takes that out by
  default** (`BF_FIRST_PERSON_READY=1` brings it back): the character carries its gun until it aims or fires, "Carried and
  raised" below. The flag stays false with the view off or suspended, on the character handed over from, and **while a cutscene holds or walks the
  character** (`Player::held`, the script's walk: a script's start holds it some seconds before its camera is the view,
  #268's tester's A4). **The aim pose's pitch is left out** (play.rs, the aim pose's `dpitch`): in the third person it bends
  the spine toward the crosshair, which from the eyes moved them 0.22-0.37 m into the chest as the aim looked down; the view
  turns the arms and the gun about the eyes to the pitch instead (`AIM_PITCH`, below). Its yaw stays. **The body turns by the gun's yaw in the stance's pose, not in the
  clips'** (play.rs, `muzzle_off` taken from the pose before the upper-body clips, `stance_pose`, with Kingman's arms swapped as
  drawn; outside the view too while a weapon switch plays, `yaw_from_stance`, #931): the raised stance turns the standing body to
  put the gun on the crosshair (`stand_aim_yaw`, by the barrel's yaw in the pose), the side steps turn it to the aim less that yaw,
  and the eyes are carried by the same heading (`eye_heading`).
  **In the view the turn is its own since #468** (`Raise::turn`, `turn_yaw`, `follow_turn`): the gun's yaw in the ready pose
  of what the clips play (`ready_yaw`: each layer's ready counterpart, `ready_of`, posed at the same share of its loop,
  Kingman's arms swapped), low-passed as `muzzle_off` is (8/s, `TURN_FOLLOW`), the gun raised or carried, so the body stands
  and steps as #465's raised stance had it and the gun going up or down turns nothing ("Carried and raised"). Taken from the drawn pose, a switch's reach to the back swung Tex's body half a turn round under the camera. #465's second
  form held the yaw while a switch, a reload, a throw, an item's use, a skill's toggle or the alert played instead, and it
  went stale: a side step begun under a reload or a switch ran along the stance's heading of the moment before (Flint with A
  held ran 11 m straight ahead after a reload: the reviewer's repro, round 3). From the stance's pose it runs left
  (`BF_HEADING_LOG`, "Checked").
* **The gait** (play.rs `step_player`, the `fp_moves` branch). Moving without the right mouse, the third person's free run
  turns the body to the move; from the eyes that swung the body round under the camera (backing off turned it to face the
  camera, its vest filling the picture, and a strafe turned it side-on: #465's review). In the view the body keeps turned to the
  aim as the aimed gait keeps it, at the free run's pace: **within 30 degrees of the aim** (`SIDE_FROM`) it runs forward (the
  walk with the walk; **the sprint's dash** too, which faces its move, there only); **across it** (`side_step`'s range, to 150
  degrees) the set's running side steps (`rp_side_run`; its side walks with the walk, or where it has no running ones), the
  body to the aim, **in the ready pose** (#468, play.rs `fp_side`: the game steps sideways aimed, its side walks are the ready
  set's, and its carried side runs keep the chest square to the root, the head alone turned to the view, so the view's arms
  held Brutus's carried Minigun across the middle of the picture running right and out of it at its lower right running
  left); **past that** the run back (the walk back with the walk), the body facing away from the move.
  The right mouse's aimed gait is as before. A cutscene's hold or walk is its own.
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
* **The shadow keeps the head** (#497; `headless::apply`, `ShadowCopy`, `SHADOW_LAYER`). Before it the cut body cast its own
  shadow, headless. While the cut holds, each part whose mesh the cut changes (`touches`: a vertex of one of its triangles is the
  head's; for Tex 1 of his 4 meshes, his head's, Brutus 3 of 4, Flint 3 of 6, Hawk 4 of 6) casts none (`NotShadowCaster`), and a
  **whole copy of it casts the part's**: the mesh as it was before the cut, a child of the part (so hidden with it: the scope, the
  camera's way through the body), on the part's `SkinnedMesh` (the same joints, so the shadow is posed as the drawn body is, in
  the same frame) and with its material (a cloak's fade, which play_stealth.rs makes on the material, fades the shadow with the
  part), on render layer 2, which no camera draws (the follow camera's is 0, the Vengar heat camera's 1). The directional lights
  are given that layer beside their own the first time copies are made, and keep it (`light_copies`: a light lights the views it
  shares a layer with, which are the ones it lit). Directional lights only: no point or spot light casts shadows today, and one
  that did would get no shadow of the cut parts at all. The parts the cut leaves as they were cast their own, as before. So the
  shadow is the drawn pose's, the whole body's (with the view's move of the arms and the gun, not the third person's pose). The
  copies and the parts' flags are commands made at `Update`'s next sync point, before the
  frame is drawn: the frame the head is cut casts the copies' shadow, the frame it comes back the whole parts' (their `Mesh3d` is
  given again: bevy 0.16.1 takes a mesh's shadow flag again only when one of a list of its components changes, which
  `NotShadowCaster`'s removal isn't, and the mesh put back marks it a frame late). **Why a copy**: render layers alone can't do
  it (the camera and the light take the same mesh, and the camera must draw the cut one); a material that discards the head in
  the picture but not in the shadow pass would need a material of its own on the body, where the cloak's fade, the heat figures
  and the power-up shells all work on its standard ones, a mark of the head on every vertex, and its depth prepass would cut the
  shadow too (the shadow pass is that prepass, from the light), with the neck left open. **The cost**: each mesh is still
  skinned once in each pass it is in (the copy in the shadow pass, the cut part in the picture, where the cut part was in both);
  what is doubled is bevy's joint palette, kept for each skinned entity (`extract_skins`), for the parts the cut changes only.
  The systems that copy or restyle a body's parts pass over the copies (play_stealth.rs's depth and warm-up copies, its fade and
  its refraction twins, play_powerups.rs's shells, play_vengar.rs's heat figures); play.rs's `lamp_characters` sets the copy's
  material's light, which is the part's. **What it shows from the eyes**: the head's shadow on the floor ahead between the raised
  arms with the sun behind, and, being the drawn body's, on the drawn hands, arms and gun too where the sun puts it there (Hawk's
  forearms, Brutus's stock: "Checked", and "Not done, guessed, or looks off").
* **The arms and the gun are the clips'** (#482, the product owner's "clip motion, shifted up"): nothing of them is placed by
  hand. The carry clips play while the character stands, walks, runs and sprints, the ready clips while it aims, fires, steps
  sideways or crouches ("Carried and raised"), and every upper-body clip (a reload, a switch, a throw, an item's use, the pickup,
  the alert, a skill's toggle) as the third person plays it, with the lowering and the raising between them. The hands keep
  their hold on the gun as the clips have it, the gun at its own size in its own mount (the gun's `hand_attach` on the hand's
  `right_hand`, `HeldWeapon::in_hand`), so a walk's and a run's sway, a shot's kick and a reload's tilt and magazine swap are the
  clips' own, at their own size. A gun in the left hand (Tex's berserk, Kingman's left-side gun) is the clips' too.
* **Moved into the picture as one piece** (`raise`, `Shift`, `offset_of`). The clips hold the gun at the hip: the trigger hand's
  wrist is 0.43-0.67 m under the eyes carried and 0.19-0.61 m ready (Hawk's pistol, held up in front, the 0.19), level with the
  eyes' plane or behind it (Tex's 0.02-0.14 m behind carried, Brutus's 0.3; the four characters' idles, walks, runs and dashes on
  the test map with `BF_FIRST_PERSON_SHIFT=0` and `BF_CAMERA_PITCH=0`), so from the eyes nothing of the arms or the gun is in the
  picture. Both clavicles are given **one rigid move**, so the shoulders, the arms, the hands and the gun move together and the
  clips' pose is kept. **The move is sized and made in the view's frame** (#484; `Places::seen`: from the eyes, -z along the
  view's heading, +x to its right): a side step turns the root 75-95 degrees off the view (its clips run along the root, the
  upper body turned back to the view), and #482's move in the model's frame pushed the arms across the picture there (the
  reviewer's strafes). The move:
  * **ahead** as far as keeps both shoulders `behind` 0.05 m behind the eyes' plane, at most `ahead` 0.5 m, **never back**; and on
    past that until the gun's muzzle is `muzzle` 0.4 m ahead of the plane, at most `ahead` (#484: Brutus's ready side run right
    holds his gun at his hip, its muzzle 0.19 m ahead of the eyes and his left shoulder at their plane, and the picture was empty;
    every stance's own muzzle is 0.45-0.8 m ahead once moved, so only a gun held further back is moved for it). A shoulder moved
    past the plane shows at the picture's edge, floating off the body, its skin stretched from the chest (Tex's left upper arm
    filled the picture's top left corner 0.1 m past it): its arm is re-posed from its own shoulder (the arm guard, below).
    Brutus's shoulders are 0.36-0.65 m behind his eyes, so his arms come out the most;
  * **in across the view** until the gun hand's wrist is no further than `side` 0.25 m out to its own side of the eyes (#484:
    Brutus's raised heavy guns, his wrist 0.36-0.40 m right, were mostly off the picture's right edge, and a side run's held 0.5-0.9
    m out); **out, the gun ready**, until that wrist is `side_min` 0.15 m out, the whole way at the eyes' plane or behind it, less
    ahead of it and none from `SIDE_FADE` 0.2 m ahead (#484: Tex's ready side run right holds his rifle under his eyes, its wrist
    0.08 m right and 0.15 m behind, and its rear filled up to 45% of the picture end-on; Hawk's raised pistol, its wrist 0.29-0.37 m
    ahead, stays where her clips hold it); and **in on until the muzzle is no more than `MUZZLE_EDGE` 0.6 rad (34 degrees) off the
    view's middle**, at most `MUZZLE_IN` 0.15 m more (#484: Brutus's carry clips hold his guns 39-46 degrees left of the view; #482's
    move ahead along his body's heading, 9 degrees right of the view, took them 0.05-0.07 m right, and moved ahead along the view's
    own his Bower 20 was out of the picture but for his claw; the other stances' carried muzzles are 30 degrees out or less);
    **a move in across, toward the off hand's side, is held back where the shoulders' middle comes up beside the eyes**: wholly
    with it, once moved, `behind` from the eyes' plane or nearer and `SHOULDERS_OVER` 0.1 m or more over their height, not at all
    from `SHOULDERS_NEAR` 0.15 m behind the plane or at the eyes' height, smoothly between (#484: Brutus's crouch walk, bent forward
    under his head, has his shoulders' middle 0.075 m behind the plane and 0.18 m over his eyes once moved, and its move in, 0.09 m,
    brought his shell's right side over the picture's right third for two or three frames of each stride, where #482's left a
    sliver of it at the edge; a body turned off the view, the side and back runs, or holding a raised heavy gun keeps its
    shoulders' middle 0.18-0.32 m behind the plane, and its move; under the eyes the shoulders are under the picture);
  * **carried, turned forward and up about the shoulders** (a pitch of both arms as one, about the view's across axis through the
    shoulders' middle; #482's text said the upper arms' line): the least turn that brings the gun hand's wrist `reach` 0.3 m ahead
    of the eyes' plane, at most `turn` 34.4 degrees (0.6 rad), **and on until the barrel points no more than `steep` 20 degrees
    under level**, at most `steep_turn` 68.8 degrees (#484: Kingman's pistol, carried 73 degrees down at his hip, was left pointing
    40 degrees down, under the picture), never so far that the barrel points less than `low` 2.9 degrees (0.05 rad) under level
    (`stance_turn`, by hundredths of a radian, `TURN_STEPS`). The carried hands hang under the shoulders, and only a turn brings
    them out in front of the body without the shoulders; the barrel's limit keeps the carried gun lowered (Tex's Minigun, carried
    with its barrel 16 degrees under level, was turned 27 degrees to bring his wrist out without it, its muzzle 5 degrees over the
    view's middle and the gun across the top of the picture). The stances' idles carry their barrels 6-35 degrees under level
    (the four characters' own guns and the two Miniguns, `BF_FIRST_PERSON_LOG`'s `barrel`), Kingman's pistol 73. The turn is the
    stance's, sized once in its carried idle (a special set's in its own idle), so the gun's pitch doesn't change with the gait;
    **a clip that holds its gun higher than the idle is turned less**, as far as keeps its own barrel `low` under level (#484: a
    back run's gun was turned up across the picture). **The ready gun isn't turned**: it points along the aim, as the clips have it;
  * **up** until the gun hand's wrist is `under` under the eyes, 0.25 m carried and 0.2 m ready, never down.

  The move is each clip's, sized in its own places (`Places`: the eyes, the gun hand's wrist, both shoulders, the barrel's
  direction and the muzzle, averaged over four poses of the clip, `OFFSET_SAMPLES`, once per clip, gun and Kingman's swap,
  `Raise::places`; #482 kept them per slot, and a picked-up gun kept the old one's turn), **a one-shot's (the kneel's way down and
  up, a jump's) at the time it plays** (#484: averaged over the clip its places are where neither its start nor its end has the
  arms, and Brutus's kneel had his arm across the picture as a dark slab and then his gun's stock filling it), **but not across
  the view in a dodge's or a dive's roll** (play.rs `Action::Dodge`, `Action::Dive`; #484's fifth round: at the roll's own time
  its gun hand swung out to the side took the arms 0.10-0.20 m in across, which brought Brutus's right shoulder up beside his
  eyes, behind their plane where the arm guard leaves it, and his shoulder plate filled half the picture to all of it for about
  ten frames of his dodge; main's move, #482's, has no part across the view), and blended by the clips' weights in the
  crossfade, so the move is constant within a state (the idle, the walk, the run, the dash, the knelt idle, each carried and
  ready) and the clips' own sway, lowering and raising read as they are, while each state's gun is in the
  picture: a run's lean takes Tex's head 0.15 m lower than the idle's over the same hands, which a move sized in the idle alone
  put at the eyes' height. **Kingman's arms are sized swapped** for his left-side gun as the step swaps them (`places_of`'s
  `mirror`, as `ready_yaw` swaps them; #482 sized them in the clips' own pose, the gun's hand hanging empty). The carried and the
  ready moves are blended by the lift's smoothstep ("Carried and raised") and the whole is eased over `IK_TIME` 0.08 s. The sizes
  are the demo's guesses, by eye on the four characters (`BF_FIRST_PERSON_SHIFT`; "Not done").
* **The arms carried with the eyes, and turned to the clips' heading** (`raise`'s `carry` and `lag`, #484). The eyes are carried
  about the root's column by the heading the body turns to (`eye_heading`), and the arms with them, at most `CARRY_MAX` 0.8 rad,
  so the clips' arms are under the eyes while the body catches up with a turn (`TURN_RATE`, 9 rad/s) and running at a slant; the
  carry changes no quicker than `CARRY_RATE` 18 rad/s (twice the body's turn rate, a guess), so its flip from one side to the other
  as the aim passes half a turn off the body is a 0.09 s swing at any frame rate (#484's second round eased it by `IK_TIME` a step
  and then dropped the last 0.8 rad of it in one, the reviewer's). The arms are the clips' as the step poses them **less the aim's
  turn of the spine** (play.rs `step_player`'s aim turns the spine bones that carry the trigger arm, the clavicles with them:
  `Player::aim_turned`, taken back as far as the arms are the pose's), since the view carries and aims them itself, **but no
  more of it than the view turns them by** (`aim_taken`): what the barrel needs past the carry, the turn to the clips' heading
  and the view's own aim's `AIM_YAW` stays in the spine, and what is taken back is never more than the spine turned, nor the
  other way, but for what the view turns the arms itself (the carry and the turn to the clips' heading), which the spine's
  keep undoes where the view's own aim is at its bound: none with neither turn made (#484's fourth form took 106 degrees
  back of the spine's 0.4 with a lock close by, the reviewer's; held to the spine's turn alone, the view's carry of 7.7-9.6
  degrees left the barrel 2.8-4.2 degrees off the crosshair's ray in Tex's fired dodge and as Tex, Brutus and Flint rose
  from a kneel firing, #484's fifth round). That is where the view's turns don't follow the clips' gun: a jump, a
  dodge, the crouch's way down and up, the view swung quicker than the body turns; taken back whole there (#484's third round)
  the barrel was off the crosshair's ray by 6-32 degrees, Tex's rifle side-on across the picture after a dodge (#484's third
  review). The need is the third person's (its aim's two passes, `aim_turned`, with the first pass's whole turn
  `aim_residual` for the share the aim's weight leaves) measured again by the view from the arms it places (`aim_yaw`,
  unbounded), and the arms placed again where that moves what the spine keeps: the third person aims from its pose at where
  the crosshair's ray meets the world and the view from the arms it moves at the ray `AIM_AT` m out, and the two were 1-2
  degrees apart at the bound (#484's fourth round). The stance's poses, their need within `AIM_YAW` of the view's turns, are
  taken back whole, as the third round had them. And
  the view's turn of the body follows the clips' gun at `TURN_FOLLOW` (8/s, "Carried and raised"), which a side run's start turns
  75-95 degrees off the root in 2-3 frames: the gun pointed 27-36 degrees off the view and swung across the picture for 0.3-0.4 s,
  the arms crossing it (the four characters' strafe starts, the reviewer's). So the arms are also turned about the eyes' column by
  what the turn is off **the clips' heading** (`clips_heading`: `ready_yaw`'s, with each playing pose's ready counterpart's barrel
  averaged over its loop instead of posed at the same share of it, so the gun's sway within a loop is still the clips'), at most
  `LAG_MAX`, a quarter turn: at Flint's side run right's start her L-Shot stays 8-9 degrees right of the view's middle, where it
  swung in from 27 degrees left. The places the move is sized in are seen from that heading too.
* **The arm guard** (`raise`, #484): an arm is drawn from its own shoulder, unmoved, its hand put where the move puts it by
  two-bone IK (play_reach.rs `two_bone`, the elbow bent the moved arm's way; the clavicle eased toward its own pose) when its
  shoulder as moved is past the eyes' plane along the view's heading, when its elbow comes up over the line 45 degrees under level
  ahead of the eyes, or, the off arm, when its elbow is within `GUARD_NEAR` 0.35 m of the eyes and no more than `GUARD_BEHIND` 0.1
  m behind their plane: smoothly over `GUARD_RAMP` 0.05 m past the bound, eased over `IK_TIME`. A side run has one shoulder at the
  plane: the move raised it over the eyes and its arm hung down across the picture (Flint's left in her side run right), and
  Brutus's left elbow in his back run, 0.33 m from his eyes at their plane, brought his forearm across the picture's left half;
  #484's first round moved both arms back for a shoulder past the plane instead, which took Brutus's gun behind his eyes.
* **The aim** (`aim_turn`: `AIM_YAW`, `aim_yaw`; `AIM_PITCH`, `aim_pitch`): the third person turns the spine to the crosshair as
  it aims (play.rs `step_player`, `dyaw` and `dpitch`, by `Player::aim_weight`); the view's body has no bend for the pitch ("The
  stance"), and the view takes the yaw's back off the arms as far as it turns them itself (above), so the arms and the gun are
  turned about the eyes **until the barrel points at the crosshair's ray `AIM_AT` 24 m out** (#468's; #482 turned it to the
  view's own axis, 6 degrees under the crosshair's ray, #484), **with a lock too**: #484's fourth round aimed it at the lock's
  point (`Player::lock_aim`, where the third person's guns and the shots aim), and with Tex locked on a man-high enemy 0.9-1.3 m
  off (the reviewer's lock scene, "The review's fifth round") that point was nearer than the muzzle and the gun swung 50-95
  degrees across the picture, its side filling it, and 8 degrees with the enemy 2 m off; aimed along the line from the eyes
  through the lock it was a frame late as the lock came (the lock is the point the last frame's ray met, play.rs
  `update_player`): the barrel 7.3 degrees off the ray with the enemy 1.1 m off, where on the ray it is 0.7. First about the
  eyes' column, at most `AIM_YAW` 0.09 rad either way (what the playing clip's barrel is off the heading the arms are carried
  and turned to, 0.1-2.5 degrees in Tex's aimed walk, hip-fire run, aimed side step and knelt shots and Brutus's; a guess at
  twice the most measured; past it the spine keeps the turn, as the crouch's way down, which swings the clips' gun 41-45
  degrees across the body), then across the view, at most 0.8 rad (the third person's own clamp), by the same weight.
  Turned by the spine's yaw and carried and turned to the clips' heading as well (#484's first and second rounds), the barrel was
  off the ray by the carry: Tex's aimed walk 6.9 degrees right, his hip-fire run 9.3 right, his aimed side step stopped 9.9 left,
  his knelt shots after the hold 9.3 left, Brutus's 6.3 left (the reviewer's, #484's third round; main 0.0-0.6), and the knelt gun
  slid 12 degrees across the picture as the hold let go. The ready gun points along the crosshair's ray at any pitch (the shots go
  from its muzzle to what the crosshair is on, "The shots") and keeps its place in the picture looking up or down. **Outside the
  aim the arms follow the view's own pitch** (at most `AIM_PITCH`, #484): the raised gun (by the lift's smoothstep: a side step,
  the shot's hold, the kneel) looking up or down, where left level it came 11 degrees up into the middle of the picture with the
  view 0.2 rad down (#468's raised gun stayed at its bottom); the carried gun looking up only, where the shoulders the move raises
  over the eyes filled the picture's top with Brutus's shoulder plates as he ran looking 1 rad up, and looking down it stays where
  the body holds it, the feet under it (the product owner's look, #465).
* **The off hand on a heavy gun's side handle** (`handle_hold`, `on_bar`, `take_hold`; #465's, in each character's own hold since
  #1010): a heavy gun's (`holds_handle`: weapon-type 2 with a FOREGRIP) off hand is placed so its SUPPORT_HAND frame is the handle's,
  as the item-in-hand holder (0x13da00) mounts an item by its `off_hand_attach`, moved along the bar and round it by the
  character's hold, by the arm's two-bone IK (play_reach.rs `two_bone`, #410's). #468 had everyone's 0.2 m in along the bar toward
  the barrel, to bring the fist nearer the picture's middle, the arm drawn from its own shoulder. But the bar is free only from 0.05
  to 0.10 m in from the FOREGRIP, its outer end, to 0.25 to 0.35, where the gun's body begins (all nine cannons' meshes), a palm
  is up to 0.26 m further in than its hand's support point, and the arms were up to 0.29 m too short to get there: Brutus's palm was
  15 cm off the bar as he stood, the ferals' and the shamans' 5 to 7, the Shrike Heavy's 4 to 7 (#977's survey). So each one's hand
  is now where his own clips have it, 0.1 to 0.2 m further out to the left, as the product owner accepted (#1010):
  * **Brutus, the ferals, the shamans** and anyone else (`CANNON_HOLD`): 1 cm in from the FOREGRIP (0.5 to 1.8 in their clips),
    not rolled, the elbow bent as it is.
  * **Tex** (`TEX_HOLD`, told by his model's SECOND_HAND): 0.1 m in (0.10 to 0.19 in his clips), moved 2 cm back and 1.5 down
    toward the bar and rolled 45 degrees back round it (20 to 32 in his clips). His palm is 1 to 12 cm further in than his
    support point where the others' are 8 to 26, so his fist is on the same part of the bar.
  * **The Shrike Heavy and both Hunter Lords** (`SHRIKE_HOLD`, told by their flesh): on the FOREGRIP, rolled 45 degrees back
    round the bar, the elbow out and down, as the next bullet says.

  In every hold the shoulder is brought straight toward the bar by what the arm lacks at nine tenths of its length, and the hand goes
  on last of all, on the gun as everything else has left it, so the two move as one. **Only where the clips have the hand near the
  handle**: its support point within `OFF_NEAR` 0.2 m of the FOREGRIP, none from `OFF_FAR` 0.32 m, eased over `IK_TIME`. The
  stances' clips leave Tex's fist 0.15-0.18 m short of the Minigun's handle, in the air beside the gun, which read as one-handed
  (#465); a reload's hand at the magazine, a throw's and a hand swinging free are the clips'. **As the clips take it off, it comes
  off from where it last was on the bar** (`Raise::gripped`; `along` in `raise`, #1010): a run to the left begins with the cannon
  swinging ahead and out to the right, the clips' hand a metre and more off it, and a hold that went on after the bar as it let go
  brought the shoulder up to half a metre ahead, past the eyes, over a quarter of the picture for a tenth of a second (the
  Colonist, Brutus and Tex). The deathmatch Hunter Lord's still goes after it, as #977 left him. A rifle's and a pistol's off hand
  are the clips' as they are: the fore end and the second grip where the clips put the hand.
* **The deathmatch Hunter Lord's hold** (#977; the Shrike Heavy's too since #1010): the product owner saw his hand hovering by the
  bar. Three things kept it off. The bar is free from 0.07 to 0.28 m in from the FOREGRIP
  and then comes the gun's body: 0.2 m in, his palm, which is 0.12-0.24 m further in than his hand's support point, was against
  the gun's side, past the bar. His arm is 0.71 m long and was 0.19-0.27 m too short to get there from its own shoulder, so the
  hand hung short of it, before it and under it. And the hold of his raised arms on the move ("The crouch's way down and up"),
  put on after the hand, put the arm's joints back without it. Now **his hand goes on last of all**, on the gun as everything
  else has left it, so the two move as one; its support point on the FOREGRIP itself, the game's `off_hand_attach`, which his
  clips have it 0.5-6 cm from; the hand rolled 45 degrees back round the bar; **its shoulder brought straight toward it by what
  the arm lacks** at nine tenths of its length (0.13-0.23 m as he fires, up to 0.28 looking up and 0.36 with the gun down, up to 0.13 as he runs with the
  gun down, none as he stands looking level); and the elbow bent out and down in equal parts. It is one place on the gun, with
  the gun up and down. The roll and the elbow keep the forearm low on the picture's left: with the wrist over the bar, as his
  clips have it, it came down on it from the height of the eyes, across the view. The hand is on while his clips have it near
  the FOREGRIP, or the hold of his raised arms keeps them from where the clips have them (a side step's swings the hand 0.31 m
  off the gun). **How near is taken from the clips' arms as they are moved into the picture, before the arm guard** (everyone's
  since #1010): the guard draws his left arm from its own shoulder, 0.40-0.48 m behind his eyes as he fires, from where it falls
  short of the gun, the further the higher he looks, and measured so the hold let his hand go by up to half as he fired looking up. In a jump his own clip has the hand up to 0.65 m off the gun for about 1.2 s and the hold lets it go, as on
  0.2.1. A reload or a throw has the hand as far as its clip lies over the arms (`overlaid`, the clip's own fade): it takes it
  off the bar and brings it back, and the hold keeps it there as the clip fades out over a side step. When a pickup takes the
  gun out of his other hand it comes off from where it was on the bar (`Raise::gripped`). The numbers of all three holds are
  Reloaded's own; a type gets another by its values in `handle_hold`.
* **Eased out** (`Raise::on`, `Raise::arms`, over `IK_TIME`): through a special use's whole-body clip, whose hands take hold of
  things in the world, and for an arm on its way to or from **Kingman's** hip holster (#410: his reach's, to the holster where it
  is). Unarmed (no gun, or the gun dropped) the arms aren't moved.
* **A weapon pickup holds the arms** (`Raise::hold`, #484): through the pickup's whole-body clip, which bends the body down to the
  gun on the ground, the arms are held as the locomotion poses them, carried by the torso's move less what the eyes lag the head
  by, so with the eyes, eased in over `IK_TIME`, and let go after it as the eyes catch up (`let_go`, as the crouch's below): the
  gun in hand stays in the picture through the bend and the new one comes up with the arms. #482 eased the move out through it
  as through a special use, and the picture was empty for about 0.9 s (Tex and Brutus, the tester's); carried with the head
  (#484's first form), the arms were off the eyes by their lag, 0.16-0.3 m as the body went down and came up, and the old gun
  and then the new one came across the top of the picture for four or five frames each.
* **The crouch's way down and up holds the arms** (`Raise::kept`, `Raise::keep`, #484): through the kneel's clips (stand2crouch,
  crouch2stand), which swing the gun down and across the body as the head goes down and comes up, the arms are held in the
  picture as they were drawn in the last step before them (each clavicle from the eyes in the view's frame, the joints under it
  by their own turn and place), coming in with those clips' weight, smoothed. After them they are let go as the eyes catch up
  with the head (`let_go`): held whole while the eyes lag it by `KEEP_LAG` 0.15 m or more, by its smoothstep under that, at
  least at the pace of `KEEP_OUT` 0.5 s and never quicker than eased over `IK_TIME` (let go by the lag alone, a hold whose end
  found the eyes caught up went in one step). Drawn as the clips have them, Brutus's gun was out of the picture for 0.3-0.45 s
  of each way, his forearm across it as a dark slab coming down and his gun's stock filling it getting up (the tester's kneel,
  #482); let go with the clips' weight, the crossfade into the crouch's idle brings the head back up 0.17-0.25 m in 0.2 s, the
  eyes lag it by 0.19-0.28 m, and the arms, which the torso carries, rose as much in the picture: the upper arm over the eyes for
  two frames (Brutus's and Tex's; #482 had it too). #468 held its gun in the picture through the kneel.
  **As the lift goes up** (`held_up`, the lift's smoothstep: the kneel's own raise, a shot's or the aim's ready pose, a special
  set, the berserk's pair; "Carried and raised") the hold goes from there to the stance idle's raised place (`Raise::raised`,
  `ready_place`): the crouch idle kneeling or knelt, the ready idle getting up (`stand_in`), posed at its start, seen from its
  eyes along its gun's heading and moved by its ready move, as the raised arms are drawn, with their arm guard (an arm whose
  shoulder is past the eyes' plane or whose elbow comes up is drawn from the idle's own shoulder, its hand by two-bone IK:
  without it Flint's left upper arm stood at the picture's left edge for the hold's 0.6 s); **eased from one idle's place to the
  other's** when the idle changes in the hold (`Kept::toward`, over `IK_TIME`, each joint as a crossfade blends it); its own
  barrel turned to the crosshair's ray, across and up and down, by the aim's weight (`aim_turn` on the gun where the eased arms
  hold it, `Kept::gun_seen`) and to the view's pitch outside it; and a shot waits for the lift (`shot_wait`), so it leaves from
  the raised place. #484's review: held as last drawn, a shot as the character knelt went from the gun where it was carried,
  Tex's rifle 37 degrees left of the view's middle with the tracer coming in from the picture's left edge and Brutus's 26
  degrees left, where #468 fired from the raised gun; turned by the clips' own aim turn, found for their gun swung down and
  across the body, Brutus's held gun pointed 6-12 degrees up, its muzzle 15 degrees over the picture's middle. The second round
  raised the hold for a shot or the aim alone: a plain kneel (the tester's reload pressed as Tex knelt with the LZR-23, which
  has none) held his rifle carried, 37 degrees left, until the hold let go 0.7 s on and swung it 45 degrees across to the
  raised gun; and as Tex got up from a kneel firing and knelt again (a jump pressed knelt, the crouch still held) the ready
  idle's place became the crouch idle's in one step, the muzzle from 13.5 to 7.5 degrees right of the view's middle (the
  reviewer's; eased, 13.1, 12.1, 9.9, 8.5, 7.9, 7.5, the barrel on the ray throughout; with the gun's muzzle and barrel eased
  on their own instead of found from the eased arms, it was 1.8 degrees off the ray). **An upper-body clip** (a reload,
  a switch, a throw, an item's use, the power blade, the skill's toggle: `arms_overlay`) lets the arms' joints go to its own
  from the held shoulders (`Raise::free`, eased over `IK_TIME`): held whole, Brutus's reload pressed as he knelt wasn't drawn
  for 0.7 s (the reviewer's).
  **The deathmatch Hunter Lord's moves with the gun up count as the crouch's way** (#977: `gun_up_moves`): his ready set's walk
  and run (one clip, played at 5 m/s), its back walk and run, and its side steps, which he plays, the gun up, to the side and in a
  diagonal run or dash too. The torso of these clips swings the Minigun up to the eyes and round his body once a stride: on 0.2.1
  it and his body covered up to 94% of the picture as he fired on the run and 96% as he ran ahead and to the right. Moved with the
  eyes as in his run with the gun down, still 86%; held, 31% and 25%, and the gun is in view all the time. His hold is the crouch's
  but for three things:
    * **a view that begins in such a move** (P, a respawn, a hand-over, another camera's end) has no arms drawn before it to
      hold, and holds them at the raised place at once. Waiting for arms to hold, it held nothing till the gun came down, up to
      86% of the picture covered;
    * **once the arms are wholly at the raised place, the ones drawn before the hold are dropped** (`Raise::kept`), so as the
      gun comes down they stay there, turned with the view, until the hold lets them go to the clips' own (`let_go`). Those old
      ones are where the view looked as the hold began: with it turned 0.8 rad up or down since, going back by way of them took
      the gun over 69% and 75% of the picture; so, 29% both ways. At some stops the gun starts down up to 0.17 s after the clips
      do: the hold is whole until the raised clip has faded out, and longer while the eyes still lag the head. It is eased down
      as at any other;
    * **a little of the clips' own sway is left in them** (`GUN_UP_SWAY`, 7%; the product owner's "little movement"), so it is in
      time with his steps: in a stride of the run the muzzle goes 17 px up and down in the 1280 px picture and 6 across (294 and 104
      unheld), and up to 24 and 32 in the side steps.

  The shots leave its drawn muzzle along the ray, as ever.
* **The game's pose and the drawn one** (#484). The move is only what is drawn from the eyes: the pose before it is the body's
  (`Player::last_world`, play.rs, from the pose `raise` is given), which **the corpse** (the ragdoll is built from it,
  play_ragdoll.rs) and **the hit parts** (play_damage.rs `struck_bone`) read, and **a camera cut** (a death, the view suspended)
  puts the arms' joints back as the game poses them for the frame the body is seen from outside (`Raise::restore`, `headless::apply`).
  The drawn pose (`first_person::drawn_world`, kept by `keep_drawn`) is what the gun in hand, the shots' muzzle, the reticle
  (play_reticle.rs `muzzle`) and the power blade's effects (play_power_blade.rs) are placed by. #482 stored the moved pose as the
  body's: a death in the view left the corpse's arms beside the top of its head (the upper arms' low point 1.91/1.75 m against
  1.58/1.37 m with the view off), and a side shot at the head could meet an arm before it (the post-merge review).
* **The movement is the body's own**: no procedural bob. The eyes are smoothed and the arms hang from the shoulders as the clips
  move them, so the gun moves with the stride while the camera is steady.
* **A wall**: the arms and the gun are drawn back along the camera's forward ray (`WALL_MARGIN` 0.06 m, `RETRACT_MAX` 0.34 m,
  eased over `RETRACT_TIME`) by what the room the ray leaves (`WALL_LOOK`) lacks of the muzzle's reach ahead of the eyes.
* The stowed guns (on the back or the hips) are drawn where the body carries them, as in the third person.

**Why the whole body, and why the arms are moved.** From the head nothing of the third person's arms is in view: in the ready pose
the trigger hand is 0.4-0.6 m under the head and the muzzle 27-40 degrees below the view's axis, under the picture's bottom edge
(27.7 degrees), and in the carry poses nobody's hand is in view (#268's leads §4.3). #268's arms view therefore put the camera on
the gun hand and cut the arms at the elbow. #465 and #468 kept the camera at the head and brought the hands up to it: the gun held
in the camera's space at a place per gun class (`HOLDS` raised, `LOWERED` carried), moved into the arms' reach, the arms on it by
IK, the upper-body clips laid on it at half their size and the carry clips' swing capped (their sections: `git show
24ea32a:viewer/docs/play/first-person.md`). That held the gun still in the picture whatever the clips did; the product owner asked
for the clips' own motion (#482), so the clips' arms are drawn as they are and only moved.

## Carried and raised (#468)

With the view up the character follows the demo's ready logic, the third person's (play.rs `upper_aim`): the aimed stance and the
ready pose's clips on the right mouse's aim, within `aim_hold` (0.7 s) of a shot, while a skill holds the gun up, and **while it
steps or runs sideways** (play.rs `fp_side`, the gait above); the carry clips otherwise, **standing, walking, running and
sprinting** (the dash on all fours stays carried: `can_aim`). `BF_FIRST_PERSON_READY=1` keeps #465's raised stance all the time.
Everything here is the demo's own, the product owner's request; the clips and the ready times are the game's.

* **The lift** (`Raise::lift`, 0 carried, 1 raised) follows the ready pose over the same times as the clips' blend (`ready_times`,
  the motion set's in-time going up and out-time coming down, play.rs `fade`), and is 1 too in a special set (Flint's targeting,
  Tex's berserk: their clips are carried and aimed alike, the set's own ready script, so the step never takes the ready pose in
  them and Flint's rifle stayed lowered through her targeting, #468's review), with the berserk's pair, and **kneeling and knelt**
  (`lift_goal`; `Action::Crouching`, `Action::Crouched`): the crouch's clips are the ready pose's, the demo's crouch idle the
  motion script's ready script `rp_crouch_idle` (ms_tex.xml's and ms_brutus.xml's crouch idle motion: `crouch_idle` carried, the
  ready script raised; play.rs `slot` takes the ready one) and its walks and side steps carried and aimed alike, and they hold the
  gun up at the chest in both hands (the third person; carried there, #468's held pistol hung under Tex's open palm and his
  rifle's butt came at the camera, #468's tester). The lift comes down as the character gets up (crouch2stand).
  It moves first in the step's pass (`raise`), before the eyes and the arms' move read it.
* **The lift blends the arms' move** (#482, "The whole body"): the carried move (turned forward about the shoulders, the wrist
  0.25 m under the eyes) into the ready one (not turned, 0.2 m) by its smoothstep. The gun's going up and coming down are the
  clips' own, their crossfade from the carry set to the ready set; a kneel is sized in its own clips (stand2crouch, the crouch
  idle) as every clip is, and through its way down and up the arms are held as they were (#484, "The whole body").
* **The carried gun is lowered by the clips**: the stances' idles carry their barrels 6-35 degrees under level, and the move's
  turn never brings one closer to level than `low` ("The whole body").
* **The off hand is the clips'**, carried or raised, except on a heavy gun's handle where the clip has the hand near it ("The
  whole body"): a carried pistol's off hand is where the carry clip has it, and Brutus's dash on all fours puts his claw on the
  ground.
* **The carry clips' swing is the clips' own**, at its size: the walk's and the run's sway, bob and lean, with the arms.
* **What #482 took out** of #468's carried gun: the lowered holds, the carried wrist's line under the eyes and its keeping on the
  way down to the crouch, the one-handed carried pistol, the carried handle held whatever the clip did, and the share of the
  carry clips' swing laid on the held gun, with their hooks ("History: #468's holds").
* **The turn of the body** (`Raise::turn`, the stance above): the gun's yaw in the ready pose of what the clips play, low-passed,
  raised or carried. The carried gun's own yaw is no yaw to turn the body to (the carry clips hold it across the body, Brutus's
  Minigun 0.6-1.2 rad off, which turned the shoulders away from the camera); nor none (the side clips run along the root with the
  upper body turned to the view, so a carried strafe ran forward); nor the gun's yaw by the lift (Brutus's eyes, 0.77 m ahead of
  his root, slid 0.22 m sideways at every raise and shot from carried, #468's review); nor the chest's carried (his carried side
  run's chest is square to his root, so he still ran forward, and the raise still slid the eyes 0.15-0.25 m). **Only the stance's
  poses count** (`is_pose`: the locomotion's clips carried or ready, the crouch's loops, a special set's); a jump's clips, the
  crouch's way down and up (stand2crouch, crouch2stand), a dodge, a dive and a slide swing the gun across the body, and while none
  of the poses plays the turn is kept as it was. Followed, kneeling and getting up turned the body 0.7-1.05 rad under the view
  (Tex 0.71 and 0.86, Brutus 0.98 and 1.05, against the crouch idle's 0.02-0.08), the shoulders swung away under the eyes, and the
  gun was drawn 0.6-0.76 m in toward them and out of the picture's left through each kneel and each getting up (0.6-1.2 s; #468's
  tester's crouch, whose jump from the crouch gets the character up; main's raised gun went to the picture's lower left edge the
  same way). **A body made in one of them** (the view put up as the character kneels, a hand-over to a squadmate kneeling or
  dodging) has no turn to keep, and takes the stance's ready idle's at its start (`stand_in`: the crouch idle kneeling, a special
  set's idle in one), not the one-shot's: Brutus's view put up as he knelt took the kneel's gun yaw, and his eyes slid 0.48 m as
  the crouch idle came in (#468's review). The eyes are carried by the same heading (`eye_heading`), and `begin`'s frame before
  the step has run takes the same (`first_turn`). While the turn catches up with a change of clips (a side run's start, its
  end), the arms are turned to the clips' heading ("The whole body", #484), so the gun doesn't swing across the picture.
* **A shot waits for the view's gun to come up** (`first_person::shot_wait`, play.rs `view_raise`, play_shots.rs
  `FireState::latch_for`): the game raises the gun as its ready timer starts (play.rs `raise`, the in-time), and the view lowers its
  gun after the shot's 0.7 s hold, inside the timer's 4 s, where the game raises nothing, so a second shot there left the lowered
  gun's muzzle (#468's review). In the view the round is held, as the game's own raise holds it, until the lift is 1 ((1 - lift)
  x the in-time and a game frame), the press latched as long. Outside the view nothing calls it, so the third person's timing is
  the game's ("Checked": 0 differing frames). **Nor in the scope** (`Player::zoom` over 1, the body not drawn) or going into it
  (`Player::scope_level` up, before its zoom climbs: the zoom's ramp runs after the step): Flint's snap shot as the scope came in
  waited 0.13 s for a gun that isn't in the picture (#468's review); a shot in the scope is the game's, at once.

## The shots

**The shots leave the raised gun's muzzle** (play.rs `step_player` through `first_person::shot_origin`), the muzzle in the
character's hand as it is drawn, toward what the crosshair is on, so the tracer starts where the flash is. The hand is placed on
the root node lifted by the clips' root lift (`Player::lift_now`) as the body is drawn: the shots' root in the view since #465 and, with
`fp_lift` (play.rs), now only the throws' (the shots have the lift in every view since #548). Without it the shots left 0.13-0.17 m under the drawn muzzle (#465's review; Tex's LZR-23 on the flat floor,
`BF_SHOT_LOG`: from y 0.69 against the muzzle's 0.86). **Since #548 the third person's shots leave from the lifted muzzle too**
(`BF_SHOT_LOG` on sdm_e34, Tex walking and firing: the origin 0.17 m higher, his lift, 0.38 -> 0.55 over his node), and so does the
AI's muzzle corridor (play_reticle.rs `muzzle`, [brain/sight-and-contacts.md](../brain/sight-and-contacts.md)); the third person's
grenade release leaves the root's height alone, as before (its gap is a follow-up ticket). The muzzle is 0.6-1.2 m ahead of the eye, so **when what the crosshair is on is nearer along its ray than
the muzzle is** (a wall, a pillar, the ground at the feet, a locked character) **or another living character's body is, the shot
leaves the eye**, at most 0.3 m ahead along the ray as the scope's does (`EYE_SHOT`) and half way to what is in the way
(`ORIGIN_SHARE`), and hits what the muzzle would have passed. The body test is the cylinder the demo's shots use (play.rs
`ray_body`: BODY_RADIUS 0.4 m round and BODY_HEIGHT 1.9 m high on its feet), run each frame over the squad's and the NPCs' places
(`body_ahead`, `Player::view_near`): an unlocked squadmate at 0.7 m ahead gets the shot from 0.15 m ahead of the eye, one at
1.4 m from the muzzle. **#268's arms view failed the wall half of it at first**: fired within 0.65 m of a wall or pillar the
shot left the real muzzle, 0.78 m ahead of the eye, past it, and flew on (`dist 90`, no hit; the tester's repro `--test
BF_FIRST_PERSON=1 BF_TEST_GOTO=9,<8.57-d>,9,<9.57-d> BF_TEST_GO_AT=999 BF_SHOT_LOG=1 BF_TEST_FIRE=1 BF_CAMERA_PITCH=0`, d = 0.15,
0.3, 0.6); it hit at 0.6-0.9 m once fixed, and the body view passes it ("Checked"). A muzzle just short of what the crosshair is
on fires from below the ray steeply up to it (a pillar a hand's width past Tex's raised muzzle, or a wall 0.6 m ahead: the
tracer 0.2-0.3 m long, rising at 48-71 degrees; #268's A7).

## The rules (hand-over, death, cutscenes, the editor)

| | |
|---|---|
| **A hand-over** | the view stays (it is the demo's, not a character's): the new character is seen from its eyes, **facing its own heading** (`clear_follow_yaw`, which looks for room for the third-person boom, isn't asked), the camera cut to them as always, its gun raised. The character left behind is drawn again, whole with its head: **a bug #268's leads found, fixed then**: the follow camera hid the controlled character's body in the scope and wrote only the controlled one's visibility, so a hand-over made scoped left that member undrawn until controlled again ([squad/hand-over-and-name-label.md](../squad/hand-over-and-name-label.md)) |
| **Death** | the view is suspended while the controlled character is dead: the death camera (the dead character's own follow camera, #249: [squad/death-camera-and-combat-log.md](../squad/death-camera-and-combat-log.md)) takes the view, with someone to take over or not (the body shown whole, its guns dropped from its hands as in the third person). The member control passes to is seen from its eyes |
| **A cutscene** | suspended while a script's camera is the view (`script::Cutscenes::camera_shown`, the level's end cameras and `BF_SCRIPT_CAM` too): the controlled character is drawn in the scenes staged for the follow camera, and the view comes back after, the camera easing in |
| Not in the world, the editor's stand-in | suspended (the third person on the body); the view comes back when they are (a knock-down suspended it too until #471: the demo's is gone) |
| **The test tools' free camera** (F) | suspended while it is on |
| **A turret the player runs** (#476) | suspended while the turret's view is the view (play_turret_control.rs; play.rs `follow_camera` reads `turret_control::connected` as `blocked`): the body is drawn whole where it stands, and the view comes back to the eyes on the frame back, the head cut again a frame later ([turrets.md](turrets.md), "First person") |
| **A vehicle's seat** (#1002) | the view is the seat's: from the eyes of the body as it sits at the wheel, beside it, in the bed or at the chopper's sticks, its head cut out the same way and its arms left as the seat has them. P works there too. Out again, he looks on the way he looked from the seat, his body facing there ([vehicles.md](vehicles.md#vehicles-the-view-from-the-seats-1002)). The chopper's pilot has a HUD on the canopy's glass there (#1036, [vehicles.md](vehicles.md#vehicles-the-pilots-hud-1036)). Until #1002 the ride had the third person's view whatever P said |
| **A seat in the Atlas or the Phoenix** (#982, #983) | the same: from the eyes of the body as it sits at the controls or in any other of their nineteen seats, fixed to the ship as she flies. P works there, and whoever walked aboard in this view sits down and gets up in it ([ship-seats.md](ship-seats.md#the-view-with-his-own-eyes-1002)). No crosshair there; the pilot has his HUD on the windscreen ([vehicles.md](vehicles.md#vehicles-the-pilots-hud-1036)). Until then their pilot had the view from behind the ship whatever P said |
| **A suspension** | cuts the follow camera to its own place that frame (`camera::cut_walled`: the game's cut, the boom at its full length, but **with the wall test** that frame, which the game's own cuts skip) instead of easing it out from the eyes through the body, which drew the head's insides for the frames the ease takes (the death camera's first frames); dying against a wall puts the camera at the wall test's room behind the body (the death camera's 3.0 m cut to the room the test leaves: `update_dead`), as the third person's does, not 3.9 m back outside the wall. Turning the view off with P is the quick dolly out |
| **The map editor's edit mode** | its own camera and keys; the view doesn't act. F5 into play keeps the view, **suspended while the camera flies back to the character** (`Editor::flying`: the camera isn't the character's then) |
| **A level switch** | the view stays; the hooks' times start again from the new map's start. The First-Person View setting is read when the demo starts and when it changes, not at a level switch (#510) |
| **The vision modes** (Vengar's and the OrgSen's heat figures, play_vengar.rs) | as in the third person: the body's guns are in the figures' look with the rest of it |

## Checked

### The First-Person View setting (#510)

`BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3 BF_CAPTURE_FRAMES=45 BF_MUTE=1 BF_BACKGROUND=1`, a fresh copy of a
`BF_SETTINGS` file with `[gameplay] first_person = true` (`python tools/capture_diff.py frames`): the frames are those of
`BF_FIRST_PERSON=1` with no file (**0 of 45 differ**), and that hook in main's build (`bf_play_98553ee.exe`) and in this one
(0 differ), so the hook still works as it did; with `BF_FIRST_PERSON=0` over the `true` file the frames are the default's
(0 differ: the hook decides the start); against the default's 45 differ (the body view, mean 20). The setting is made into the
view's start in `FirstPerson`'s `FromWorld` (the settings are in the world before the plugin) and its change is taken by
`toggle`. **A live change** (`BF_TEST_SETTINGS="first_person=true@1.0;first_person=false@2.0" BF_FIRST_PERSON_LOG=1`,
the same level): `t=0.93 first person: on (the setting)` and `t=1.93 ... off (the setting)`, the frames those of main's
build with P pressed at the same times (`BF_TEST_FIRST_PERSON=0.93,1.93`: 45 of 45 the same), both 31 different from the
default's (the pose the body keeps after the view is turned off again is main's own). The OPTIONS screen is the front
end's, so a change there comes before a level; the live path is what the pause menu's settings row (#514) will use.

### The Hunter Lord's gun (#935, #977)

`--test BF_MAP=flat BF_TEST_SQUAD=3:h_e49fda49 BF_NO_HUD=1 BF_FIRST_PERSON=1 BF_CAMERA_YAW=-1.5708
BF_TEST_WARP=0.5,me,-85,45 "BF_TEST_KEYS=2.0,w,5.5;4.0,shift,1.5" BF_CAPTURE_FPS=60`, 480 frames: he runs from 2.0 s and dashes from
4.0 to 5.5. With `2.0,d,5.5` or `2.0,a,5.5` among the keys he goes diagonally; `BF_TEST_TRIGGER=3.0-7.0` has him fire on the run, and
`BF_TEST_FIRST_PERSON=3.5,3.8` with it turns the view off and on as he does. 0.2.1's camera stood 0.12 m higher as he ran and
dashed (#935): that kept the Minigun from passing through it once a stride, and left it under the picture for most of each.

* **Measured** on a copy of the game's data with his textures painted one flat colour and the guns' another, so any build can be
  measured as it is (none of it committed). 0.2.1 -> now, while he moves, at 60 frames a second and at 15:

  | | the gun over 1% of the picture | the most it and his body cover | their mean |
  |---|---|---|---|
  | running and dashing ahead | 35% -> 91%; 29% -> 88% | 27% -> 17%; 19% -> 18% | 2.5% -> 5.2%; 1.2% -> 5.3% |
  | the same ahead and to the right (W+D) | 74% -> 100%; 81% -> 100% | 96% -> 25%; 83% -> 22% | 25% -> 19%; 22% -> 19% |
  | ahead and to the left (W+A) | 77% -> 100%; 84% -> 100% | 84% -> 27%; 75% -> 25% | 31% -> 19%; 31% -> 19% |
  | firing on the run | 72% -> 100%; 78% -> 100% | 94% -> 31%; 82% -> 31% | 42% -> 26%; 42% -> 25% |
  | the view turned off and on as he fires | 71% -> 97%; 76% -> 98% | 86% -> 32%; 81% -> 31% | 41% -> 25%; 42% -> 25% |
  | ahead, looking 0.9 rad down | 100% -> 100% | 76% -> 56%; 61% -> 44% | 35% -> 30%; 33% -> 29% |

  Ahead, some of the gun is now in every frame (in 55% and 53% of them on 0.2.1). The most is in the run's first ten frames or
  so: the gun comes across to the middle with his left arm, as the idle gives way to the run. Looking down it is his first steps
  out of the idle, which covers 56% there itself; under way, 39%. The 97% and 98% are the camera's 0.2 s way in to the eyes:
  from then on the gun is where it is with the view on all along (to 2 px, 5 at 15 a second).
* **Other looks down** (15 a second; the most covered, 0.2.1 -> now, and standing): 0.35 rad 34% -> 28% (36%), 0.5 rad 41% ->
  31% (44%), 0.7 rad 52% -> 38% (51%), 1.05 rad 66% -> 44% (54%). The mean is higher at the first (11% -> 18%), as the gun is in
  the picture where it used to be under it, and about the same at the others. Looking up 0.35 rad the gun is in view in 92% of
  the moving frames (24%).
* **Side steps and backing off** (15 a second; the most covered): S+D 53% -> 21%, S+A 58% -> 21%, the gun in view all the time.
  D and A alone are the same moves as W+D and W+A, to the picture: the view plays one side step for any way 30 to 100 degrees
  off the aim ("The gait"), and he has no running ones, so each is his side walk at 1.5 m/s, with Shift or without. S alone is
  20% -> 11%: its clip carries the gun down, and with it up (aiming) it is 36% -> 29%.
* **The moves from one gait to the next**: the muzzle's largest from one frame to the next (px of the 1280 px picture, 0.2.1 -> now)
  is 219 -> 68 at the run's start, 52 -> 18 and 52 -> 29 at the dash's start and end and 46 -> 47 at the stop, at 60 a second; at 15,
  where a blend's 0.2 s is three frames, 245 -> 185, 145 -> 53, 128 -> 45 and 182 -> 183. Into and out of a diagonal the gun goes
  between its carried and its raised place in the blend's time too, at most 71 px in a frame at 60 (458 on 0.2.1), and from run to
  dash in one nothing moves but the sway.
* **The gun coming down on the run** (a burst let go at six phases of the stride): it and his body cover at most 29% (78% on 0.2.1),
  the muzzle at most 29 px in a frame (61).
* **His hand on the bar** (measured on its mesh and the guns', cut across the bar: the Minigun and the PU Cutter). On 0.2.1 his
  palm was 11-13 cm off the bar as he fired and 9-10 as he stood again after a run, the hand round it in none of those frames,
  nor firing on the run. Now the palm is 1.3-1.6 cm into the bar's surface (1.0-1.9 in his clips) and the fingers 0.8-1.7, and
  the hand is round it in every frame: standing, firing, running, firing on the run and, with the Minigun, looking 0.9 rad down.
  His arm and the Minigun cover 28% of the picture as he fires (25% with the older hold) and 9% standing (14%). He has no kneel:
  his motion set has no clips for one, and the crouch's key leaves him standing.
* **Looking up** (standing, `BF_CAMERA_PITCH=0.35`, `0.6` and `0.9`, `BF_TEST_TRIGGER=1.5-3.5,6.5-8.5`, 15 frames a second, and
  60 at 0.6): his hand is on the bar in every frame, the gun up or down, with the Minigun and (30 a second) the PU Cutter, the
  Saryl-99, the Therm Sweeper and the Rail CLVR, and all through 40 s of standing with the gun down at 0.6 and 0.9; and so it is
  running and dashing and, at 0.6, firing on the run. A reload and a grenade take it off and bring it back as they do looking
  level (0.6, standing). With the hold measured as the guard draws the arm, it was up to 10 cm from the FOREGRIP in the picture
  as he fired, where on the bar it is 3.5, and 21-22 with the gun down, out of the picture. His shoulder comes 0.18-0.28 m ahead
  as he fires (0.14-0.22 looking level), and covers no more for it: he and the Minigun cover at most 34% of the picture at 0.35
  rad and at 0.6 (36% at 60 a second), and 16% at 0.9, where his arms turn up by no more than 0.8 (`AIM_PITCH`), each within a
  tenth of a point of what it was; looking level it is 35%. On 0.2.1 they were 64%, 67%, 61% and 58%.
* **A jump** (`space` among the keys, standing, the gun down and as he fires): his clip has the left hand over 0.2 m off the
  FOREGRIP from 0.1 to 1.2 s after the key, 0.65 m at most, and the hand goes with it, as on 0.2.1; it is on the bar again 0.1 s
  later.
* **All nine cannons he can carry** (`BF_TEST_WEAPON`; his `limit-weapon` "2 8" / "8 8", mode 0, is weapon-type 2 in one slot,
  [weapon-pickups.md](../pickups/weapon-pickups.md)): running ahead, in a diagonal and firing on the run, at 15 frames a second,
  his hand is on the bar in every frame and some of the gun in view in every one (the A50 Bioreactive's at times behind its own
  smoke). Firing on the run, it and his body cover at most 27-36% of the picture, and 45% with the Saryl-99, the biggest, which
  fills 36% by itself. With his hand on the bar the most is up to 3 points over what it was with the older hold, whichever the
  gun.
* **The Raiders' Hunter Lord** (h_0959b0fc) has the same motion set, so the same view: running, dashing, firing and in a
  diagonal, at 15 frames a second, his hand is on the bar in every frame.
* **A reload in a diagonal** (`r` among the keys at 3.2 s, and at 4.0; 60 frames a second): its clip takes his hand off the bar
  0.35 s in and has it back by 1.3 s, and it stays there through the reload's end at 1.9 s, whether the side step's clip has the
  hand by the bar then (the first) or 0.31 m off it (the second). The wrist moves at most 12 cm in a frame, as it lets go. A
  grenade (`3.2,g,0.3`) and a medkit (`BF_TEST_INV=Medkit:3 BF_TEST_ITEM=Medkit BF_TEST_MEDKIT=3.2 BF_TEST_HEALTH=40`) go the
  same way: off with their clip, on the bar again as it ends, and it stays there.
* **The gun swapped for one on the ground** (`BF_TEST_GUN="PU Cutter,1.5,0" BF_TEST_SWAP=2.5,6.0`, standing by it; with `10,0`,
  W held and `BF_TEST_SWAP=3.0`, reached firing on the run): the pickup's clip lets his Minigun go at 0.13 s and takes the PU
  Cutter at 0.53, and between them there is no bar. His left hand comes off from where it was and takes hold of the new one: at
  60 frames a second the wrist moves at most 2.6 cm in a frame and the elbow 1.9 (21 and 19 in the frame of the release with the
  older hold), 3.1 and 4.1 on the run.
* **Other guns** he can't take up; only the hook gives him one (`BF_TEST_WEAPON="Bower 20"` and `MK-ASLT`, ahead): some of the
  gun was in view in 99% and 88% of the moving frames at 60 a second (36% and 31% on 0.2.1).
* **The shots** leave the muzzle as drawn, swaying, for the crosshair's point (`BF_SHOT_LOG=1`, `BF_FIRST_PERSON_LOG=0.001`,
  `BF_MOVE_LOG=1`; fired from 2.6 to 6.4 s on the run): 44 rounds at 60 a second and 45 at 15 start 4 px from it (the median, 9 at most;
  standing 4 too, which is the logs' rounding), and miss the crosshair's point by a median 1.4 and 1.5 degrees, at spreads of 1.3
  to 2.6.
* **What does not change**: every other character's view (`BF_NO_SQUAD=1 BF_CHARACTER=tex`, `brutus`, `hawk` and `flint`, and
  `BF_TEST_SQUAD=3:` the Feral Colonist h_086bd9cc, the Seer Priest h_1a552c2a and the Shrike Soldier h_1afb57b7, each through a
  run, a dash, a side step, a diagonal and backing off with two bursts among them, and the squad's four through a kneel, a knelt
  walk, a reload and getting up again, 120 frames each at 15 a second) and the Hunter Lord in the third person are 0.2.1's frame
  for frame. So were the eight others who carry a cannon, before each had a hold of its own (#1010, below: Tex, Brutus, the Feral Colonist, the Feral Shaman h_f9170e8a, the Feral
  Outcast h_e3a313c1, the Outcast Shaman h_e973af9e, our Feral Meancast h_117c2935 and the Shrike Heavy h_1fd6ecfc), with the
  Minigun and with another of theirs (the Saryl-99; the Meancast's Confed LZR-50, the Heavy's Therm Sweeper): standing, firing,
  running, firing on the run and a kneel with a shot, 135 frames each at 15 a second, Tex and Brutus also looking 0.9 rad down,
  96. Drawn from a fixed place while the view is on (`BF_VIEW_AT`), the arms and the gun he holds are the moved ones, his left
  hand on the handle, as is his own shadow in the view. Pressed against mp8's grate (`BF_TEST_GOTO=23,-31.5,36,-31.5,20.4`,
  `BF_TEST_SPRINT=1.0` too) his body fills the picture as before ("Pressed against a wall", below).
* `cargo test --bin bf_play the_hunter_lords`: a made-up Biped whose dash clip takes the head up and down and whose gun-up clips
  swing the gun, at 15 and at 60 steps a second. `..._gun_stays_with_his_eyes_as_he_runs`: the gun keeps its height under the
  camera, and no change of gait (into the dash, the gun up, the gun down, the stop) is a jump; without his run (every other
  character) it goes up and down with the head and jumps at the first step. `..._gun_is_held_on_the_move_with_a_little_sway`:
  running, in a diagonal and backing off, 7% of the clip's swing is left, and a view begun in the middle is where one on all
  along is. `..._gun_comes_down_as_the_view_looks_now`: straight from the raised place, the view turned meanwhile or not, and at
  a diagonal's stop. `..._gun_goes_lower_as_the_view_looks_down`: by 0.12 m more than any other character's.
  `..._off_hand_is_on_his_cannons_bar`: at one place on it in every step, through the runs, a side step whose clip swings the
  left arm away and a stand with the gun up and down, bent forward as he is, looking level, down and up, the arm at most nine
  tenths of its length, the elbow never jumping; off it in a reload, and back with that clip and through its end.
  `..._arms_ease_as_his_cannon_changes`: in a diagonal, for another cannon that points elsewhere in his hand, and for
  none for 0.3 s as in a pickup: no jump, and never past the new gun's place. In `first_person`:
  `a_lowered_shoulder_keeps_its_hand`, `an_arm_takes_hold_with_its_shoulder_brought_to_it`, and
  `a_heavy_guns_off_hand_is_on_its_handle`, his 45 degrees round the bar too.

### Everyone's hand on a cannon's bar (#1010)

`--test BF_MAP=flat BF_NO_HUD=1 BF_FIRST_PERSON=1 BF_CAMERA_YAW=-1.5708 BF_TEST_WARP=0.5,me,-85,45 BF_TEST_HEALTH=99999
"BF_TEST_WEAPON=RVG50 Minigun" BF_START_WEAPON=0 BF_CAMERA_PITCH=0 BF_CAPTURE_FPS=15`, with `BF_NO_SQUAD=1 BF_CHARACTER=tex` or
`brutus`, or `BF_TEST_SQUAD=3:` and one of the others' ids (in the section above). The survey, #977's:
`"BF_TEST_KEYS=3.2,w,2.6;6.6,z;8.4,z" BF_TEST_TRIGGER=1.5-2.1,4.3-4.9,7.4-7.8`, 135 frames: standing, firing, running, firing on the
run, kneeling down, knelt, a shot knelt and getting up; and with `BF_CAMERA_PITCH=-0.9`, 96 frames, standing, firing and running.

* **Measured on the drawn meshes**, each character's hand against each gun cut across its bar, with **all nine cannons** (the
  Minigun, the Therm Sweeper, the Sweeper V, the Saryl-99, the Confed LZR-50, the A50 Bioreactive, the Jax-iC, the PU Cutter and the
  Rail CLVR; four of them had not been measured before). A hand is round the bar when it leaves less than half a turn of it open,
  its fingers within 2 cm of the bar's surface and its palm within 3.5. Now each of the eight has it round the bar in every
  measured frame of every one of these states with every one of the nine. On 0.2.1, the share of the frames, the mean of the nine:

  | 0.2.1 | standing | firing | running | firing on the run | kneeling | looking 0.9 rad down | the palm's most, 0.2.1 -> now | the fingers' |
  |---|---|---|---|---|---|---|---|---|
  | Tex | 67% | 60% | 100% | 100% | 98% | 75% | 3.4 -> 0.4 cm | 0.8 -> 0.1 cm |
  | Brutus | 0% | 49% | 46% | 50% | 49% | 0% | 17.1 -> 2.9 | 11.0 -> 0 |
  | the ferals and the shamans (five) | 5-13% | 27-46% | 0-8% | 8-17% | 40-56% | 0% | 6.5-8.2 -> 1.5-1.8 | 8.8-10.8 -> 0-0.4 |
  | the Shrike Heavy | 44% | 31% | 24% | 22% | 22% | 0% | 9.6 -> 1.1 | 6.4 -> 1.1 |

  No arm is straight any more: 0.85 to 0.90 of its length, where it was up to the whole of it.
* **The picture** (the off arm and the Minigun, the mean share of it, 0.2.1 -> now; the ferals and the shamans are within half a point
  of one another):

  | | standing | firing | running | firing on the run | knelt | looking 0.9 rad down: standing | firing | running |
  |---|---|---|---|---|---|---|---|---|
  | Tex | 14% -> 13% | 46% -> 36% | 23% -> 22% | 44% -> 37% | 29% -> 29% | 48% -> 47% | 36% -> 34% | 58% -> 58% |
  | Brutus | 22% -> 19% | 39% -> 37% | 19% -> 19% | 39% -> 31% | 20% -> 19% | 41% -> 45% | 30% -> 26% | 54% -> 55% |
  | the Feral Colonist | 16% -> 13% | 37% -> 34% | 2% -> 2% | 36% -> 31% | 21% -> 18% | 46% -> 48% | 29% -> 26% | 49% -> 49% |
  | the Shrike Heavy | 23% -> 16% | 60% -> 27% | below | below | 14% -> 14% | 45% -> 50% | 21% -> 20% | below |
* **The Shrike Heavy's run** (his arms and gun with the eyes, "The eyes"). With the hand on the bar and the arms as the clip throws them, his
  forearm passed in front of the camera once a stride. Measured on the pictures, 60 a second for the 2.6 s of the run
  (`BF_TEST_KEYS=3.2,w,2.6`, with `BF_TEST_TRIGGER=3.0-6.0` firing and `;3.2,shift,2.6` dashing, `BF_CAPTURE_FPS=60`): the share of the
  picture that is not what the same run shows with `BF_FIRST_PERSON_SHIFT=0` (more than 18 of 255 off), on average / at most; and in how
  many of the 156 frames that is so in over half of the 20 px (of 640) round the crosshair. The muzzle's flash and the smoke are in it.

  | the Minigun | 0.2.1 | the hand on the bar alone | now | at the crosshair |
  |---|---|---|---|---|
  | running, level | 12 / 68% | 20 / 63% | 5 / 17% | 14 -> 34 -> 0 |
  | 0.45 rad down | 21 / 70% | 43 / 85% | 13 / 35% | 48 -> 92 -> 5 |
  | 0.9 down | 31 / 84% | 53 / 91% | 27 / 45% | 39 -> 137 -> 37 |
  | firing on the run, level | 44 / 71% | 60 / 92% | 43 / 75% | 79 -> 94 -> 33 |
  | 0.45 down | 23 / 46% | 42 / 93% | 13 / 31% | 18 -> 55 -> 1 |
  | 0.9 down | 19 / 43% | 32 / 100% | 11 / 33% | 15 -> 41 -> 3 |
  | dashing, level | 20 / 49% | 13 / 32% | 6 / 23% | 17 -> 0 -> 0 |
  | 0.45 down | 48 / 78% | 36 / 58% | 15 / 35% | 119 -> 89 -> 7 |
  | 0.9 down | 66 / 86% | 57 / 78% | 29 / 43% | 143 -> 106 -> 73 |

  Firing level the 75% is one flash and its smoke; the arm and the gun stay low under it. Looking 0.5 rad up (15 a second) he runs with
  5 / 13% (14 / 49 on 0.2.1), dashes with 6 / 22% (21 / 41) and fires with 48 / 63% (43 / 52, though his forearm swung across the view there:
  unlit against the black sky, it isn't counted). The Therm Sweeper runs with 3 / 15%, 11 / 32% and
  24 / 42% (10 / 69, 19 / 64 and 29 / 79 on 0.2.1; its fire covers the whole picture looking down, before and now), and the other seven
  cannons, 15 a second, with 4-9 / 10-21% level, 12-17 / 34-43% and 25-29 / 46-54% down (8-13 / 20-28, 18-24 / 47-59, 31-36 / 72-79).
  *Setting off from a crouch* he stands up and runs: 6 / 13%, 19 / 38% and 30 / 54% at the three looks (10 / 26, 25 / 41 and 35 / 74 on
  0.2.1). The hand is on the bar in every step of all of these. *What he does on the run* (a reload, a switch to a pistol or another cannon
  and back, a jump, a dash's beginning and end, the stop; 15 and 60 a second): his hand and his gun go no further from one frame to the
  next than on 0.2.1, but for a centimetre as he starts firing 0.9 rad down.
* **The moves** (15 and 60 frames a second, 135 and 540 of them; how far the off arm and the gun arm go from one frame to the next where
  they are in the picture, for Tex, Brutus, the Feral Colonist and the Shrike Heavy; the other ferals and the shamans have the Colonist's
  bones and clips and go exactly as he does): a run and a dash ahead, with bursts and without, at a slant to the right and to the left, back
  and to the right, looking 0.9 rad down and 0.6 up; a kneel, a shot, a reload and a grenade; a reload standing and on the run; two grenades;
  a switch to a pistol and to another cannon and back; a PU Cutter taken off the ground and put back (`BF_TEST_GUN="PU Cutter,1.5,0"
  BF_TEST_SWAP=2.5,6.0`); a jump, standing and on the run; and the aim held. The hand goes on and off the bar at the same times as on 0.2.1.
  At 60 a second the off arm's largest step is smaller than there in 46 of the 64 runs, by up to 80 cm, and larger by over 2 cm in two, both
  the Shrike Heavy's first at a slant to the right (below); at 15, where a raise is two frames, it is smaller in 30, by up to 98 cm, and
  larger by over 4 cm in that one alone. The gun arm's is the same or smaller in every one.
  * *A run begun at a slant or back* took the ferals' and the shamans' gun hand 72 to 86 cm in one frame of 60 a second, and takes it 18 to
    29 (`heading_eased`). To the left the off arm is out of the picture from the first frame, where the Shrike Heavy's went across the whole
    of it.
  * *The Shrike Heavy's gun comes up in one frame*, as on 0.2.1 and as in the third person: his motion set's `pc-transition-ready` in-time is
    0.01 s (ms_dm_hf.xml), where the other seven's is 0.1 and the Hunter Lord's 0.2. His gun hand goes 31 to 51 cm in it, before and now. As
    he fires from a stand the off arm goes 29 cm with it (42 before), and as he sets off to the right with the gun up 61 (36): the hand is on
    the bar from the first frame to the last now, and the bar goes with the gun.
* **What does not change** (this change against the build it was made on, 6671b585, frame for frame): both Hunter Lords, standing, firing, running,
  firing on the run and looking 0.9 rad down, with the Minigun, the PU Cutter and the Saryl-99, and all the moves above at 15 and 60 frames
  a second; the eight with a rifle (the MK-ASLT) and a pistol (the Foley 356 Tact); Hawk, Flint, the Seer Priest and the Shrike Soldier; and
  the eight and the Hunter Lord in the third person with the Minigun. The Minigun's rounds in the view (`BF_SHOT_LOG=1`, a burst standing, on
  the run and in the dash's end, 60 a second) are the same to the last digit of the log for the other seven: the gun arm and the gun are where
  they were. The Shrike Heavy's are too as he stands; on the run they leave from where the gun now is, up to 19 cm lower, for the same point,
  spread as widely.
  And **the Shrike Heavy's run against the build before it** (bc3b29fc, his hand on the bar alone), frame for frame: all of those again; the other
  seven with the Minigun, in the survey level and 0.9 rad down and in all the moves; and his own stand, kneel, shots, strafes, runs back,
  diagonals (firing too) and walk at three looks, his runs and dashes with a rifle and a pistol, and in the third person. None of 50445
  pictures differs.
* `cargo test --bin bf_play cannon`: `everyone_holds_a_cannon_by_its_bar`, each of the three holds at its place on the bar and its roll in every
  step, standing and through the runs, looking level, down and up, the arm at most nine tenths of its length, the elbow never jumping, off it in
  a reload and back; `a_cannon_doesnt_jump_as_a_run_begins`, and the same gun without a handle does; `a_hand_comes_off_a_cannon_where_it_was`;
  `the_shrike_heavys_cannon_stays_with_his_eyes_as_he_runs`: dashing and running with the gun up it keeps its height under the camera,
  0.05 m lower than another's on average looking level and 0.25 from 0.6 rad down, a gun without a handle goes with the clip, as does
  anyone else's cannon, a diagonal is as it was, and the cannon changed on the run eases.

### The sprint's arms and the aim's shadow (#498: what differs and why; kept by the product owner's choice, no behaviour changed)

#498's change is the hook `BF_VIEW_AT` ([camera.md](../camera.md)) and these notes: the sprint is kept as it is, by the product owner's
choice (the move stays on in the dash; no smaller move, no IK of the arms); the shadow's shoulders are #505's. Every run
`BF_MUTE=1 BF_BACKGROUND=1 BF_MAP=flat
BF_NO_SQUAD=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>` on the test map's flat floor (the sun at (4, 8, -5) looking at the origin: with
`BF_CAMERA_YAW=2.47` the body's shadow falls along the aim). The sheets are in the developer's scratchpad `t498dev/`, not the repo's.
Throw-away diagnostics (a print of the shoulder joints before and after the move, and switches for the aim's pitch turn, the shadow's
head copies and an IK of both arms) were built for the measures below and are not in the tree.

* **The sprint** (`BF_CHARACTER=<0-3> BF_FIRST_PERSON=1 BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=1.0 BF_TEST_SPRINT=2.6`, 66 frames, the
  sprint from 2.6 s; the sheets show frames 48-60): the third person, the view, and the view with `BF_FIRST_PERSON_SHIFT=0`.
  **The arm move is the whole difference.** `BF_MOVE_LOG=1` on the third person's run and the view's: the same gait (Run, then
  Sprint), the same clip (the carry set's sprint: Tex 35, Brutus 88, Hawk 19, Flint 16), the same positions (within 1 cm) and the
  same facing (the dash faces its move in both). The spine's keep is not in it (it needs the aim: `Player::aim_turned` is 0 in the
  sprint) and the eyes' low-passes only move the camera. So **the gait, the clips and the facing don't differ**; what the view draws is
  the sprint clip with `Shift`'s move, constant through the dash (the log's `move`: its turn in degrees and its shift right, up and
  ahead in the view's frame): Tex 7.3 degrees and 0.337 m up, 0.177 ahead; Brutus 0 and 0.343 ahead only; Hawk 16.9 and 0.159 up, 0.114
  ahead; Flint 0 and 0.15 in, 0.269 up, 0.134 ahead; and for Tex alone the carry, -9.8 degrees about the root's column (the gun's yaw in
  his clip, `eye_heading`), which `SHIFT=0` keeps. Seen from outside (`BF_FIRST_PERSON_OUT`, the camera where the third person's is)
  the move lifts both clavicles, so the shoulders hump round the cut neck (Tex, Hawk, Flint) and the arms and the gun are higher and
  further ahead than the clip has them; with `SHIFT=0` the body is the third person's, but for Tex's carry. **In the picture** (the muzzle's place in the
  log over 3.3-4.6 s, min / mean / max (the runs' logs go on to 5.9 s, past the last of the 66 pictures, at 4.3 s); the picture's bottom edge is
  27.7 degrees under the middle and its sides about 43 to either side):
  with the move Tex's rifle is in the lower right (muzzle -3 / 2 / 7 degrees under the middle), Hawk's pistol swings in and out with the
  0.73 s stride (-22 / 16 / 49), Flint's L-Shot-50 fills the lower picture across (muzzle -10 / -3 / 4 under, 47-62 left), and
  Brutus's dash on all fours shows nothing but a claw at the bottom edge and a gun's corner at the top right in alternate frames of the stride
  (muzzle 38-48 right and 12-17 over the middle); with `SHIFT=0` the clips' own gun is **out of the picture** (Tex 39-45 under, the wrist 0.6 m under the eyes;
  Flint 34-53 under and 60-73 left; Brutus 72-76 right; Hawk 18-82 under, a sliver at the bottom in one frame of a stride). A
  smaller move (`BF_FIRST_PERSON_SHIFT=0.40` and `0.55`, the carried wrist's `under` instead of 0.25 m) shows the gun at the bottom edge
  only: at 0.40 Tex's rifle swings in at the bottom in each of the four frames sampled, Hawk's hand and pistol in three and Flint's gun is an
  edge in two; at 0.55 Tex's is a sliver, Hawk's hand and pistol show in two and Flint's is gone.
* **The shadow's taller shoulders while the aim is held and the view pitches** (the product owner's report; `BF_CHARACTER=3`, Tex, or `0`, Brutus, the two whose aim hold isn't the scope:
  `BF_FIRST_PERSON=1 BF_CAMERA_YAW=2.47 BF_CAMERA_PITCH=<-1.0472, 0, 1.0472> BF_TEST_AIM=1 BF_NO_HUD=1`, 30 frames, the picture from
  straight above with `BF_VIEW_AT=-0.436,2.0,0.548,141.4,-90`, the shadow falling up the picture; the eyes' own picture at -60 degrees
  shows it too, the shadow lying ahead of the hands). **It is the drawn body's, and the cause is the clavicles' move**, not the spine, the head's
  copy or the shadow pass. The joints the shadow is skinned on are the drawn pose's, in which both clavicles were lifted rigidly
  (`Shift`: the ready move's `up`, Tex 0.37 m, Flint 0.41, Brutus 0.15, Hawk 0) and then **turned about the eyes by the aim's pitch**
  (`aimed`, `AIM_PITCH` 45.8 degrees: the view's frame carries the arms, so looking down swings the shoulders up and back), while the
  spine stays upright (play.rs `step_player`'s aim: `dpitch` is 0 in the view, #465, because bending the spine took the eyes with it;
  the third person bends it, so its shoulders stay on the torso) and the arm guard draws the off arm from its own shoulder
  (`Raise::ik` near 1, Tex's left), so **the two shoulders part**. The right shoulder joint's height over the game's pose (m, from a
  throw-away print before and after the move; the eyes are 0.87 for Tex, 0.63 Brutus, 0.66 Hawk, 0.70 Flint above the hips' height in
  the same space), at the aim's view pitch -60 / 0 / +60 degrees: Tex +0.57 / +0.34 / +0.18 (at -60 the joint is at 1.23, 0.36 m over
  his eyes, the neck bone at 0.67; with `SHIFT=0`, the pitch turn alone, +0.37 / -0.05 / -0.14), Brutus +0.51 / +0.09 /
  -0.24 (SHIFT=0 +0.55 / -0.09 / -0.49); the left, Tex +0.07 / 0 / 0, Brutus +0.27 / +0.15 / 0. Flint's and Hawk's aim hold is their
  scope (`BF_TEST_AIM=1` zooms: `FirstPerson::hides_body`'s `p.zoom > 1.0`, in play_first_person.rs, leaves the body's root hidden, and its
  shadow copies with it, to every camera), so **their numbers are the print's alone: nothing of them was seen**, from the eyes or from
  outside: Flint +0.62 / +0.43 / +0.19, SHIFT=0 +0.34 / +0.02 / -0.09, Hawk +0.22 / 0 / 0, no move for her raised pistol. So the shoulders
  are lifted at any pitch the move is on and **swing up the more the view looks down** (and sink looking up). Taking each part away
  (the sheet `shadow_top_tex.png`): without the aim's pitch turn (a switch) the shadow keeps the lifted right shoulder and is the same
  at the three pitches; with `SHIFT=0` the shoulders are level at 0 and +60 and the right one is up at -60 (the pitch turn alone),
  the gun arm not up in the picture; **#497's head isn't the cause** (a switch that leaves the shadow to the cut body, as before it,
  has the same shoulders without the head's blob). From the eyes only the shadow shows it (the shoulders are never in the picture; the
  body seen from outside with `BF_VIEW_AT` has them: Tex's, `s3_side.png`).
* **An experiment: both arms drawn from their own shoulders** (a throw-away switch that gives the arm guard's IK, `Raise::ik`, to both arms
  whenever the move is on: the clavicles stay as the game poses them and `reach::two_bone` puts each hand where the move puts it, the
  elbow bent the moved arm's way). **The shoulders stay on the torso and the shadow is the third person's shape at every pitch**
  (`shadow_top_tex.png`, last-but-one row: level shoulders, the arms reaching up to the gun in front of the face at -60), the body seen
  from outside is natural (`ik_out_a.png`, `ik_out_b.png`), and the picture from the eyes is **close but not the same**: in the sprint
  (the four characters), the carried idle, and Tex's and Brutus's aim at -60, 0 and +60 the guns and hands are where they were
  (`ik_eyes.png`, `aim_<name>.png`; Hawk's and Flint's aim is the scope's picture, with no arm in it), but **the other states' arms change shape**. Measured as the share of the picture's pixels that
  differ by more than 24 of 255 in a channel, mean over the run / the worst frame (the four characters, Tex, Brutus, Hawk, Flint;
  Flint's walk, side and back runs and her fire show no arm in either): the actions (`BF_TEST_GOTO=4.5,0,4.5,0 BF_TEST_CLIP=5
  BF_TEST_RELOAD=0.6 BF_TEST_SWITCH=3.0 BF_TEST_THROW=5.0`, 90 frames) 2.3 / 25 %, 1.5 / 18 %, 0.1 / 3 %, 0.5 / 9 %; the kneel and a
  jump (`BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`, 100) 0.9 / 11 %, **8.2 / 16 %** (74 frames of 100 over 2 %), 0.1 / 2 %,
  1.5 / 16 %; the back run (`BF_TEST_GOTO=0,0,0,-60 BF_TEST_STRAFE=0,-1 BF_CAMERA_PITCH=-0.35`, 60) 2.9 / 5 %, **7.2 / 38 %**, 1.1 / 6 %,
  0; the side run right (`BF_TEST_STRAFE=1,0`, 60) 1.4 / 13 %, 1.5 / 7 %, 0.2 / 5 %, 0; the walk (`BF_TEST_WALK=1`, 60) 1.1 / 2.6 %,
  **7.1 / 20 %**, 0.2 / 4 %, 0; a standing burst (`BF_TEST_FIRE=1`, 45) 0.1 / 1.4 %, **5.4 / 15 %**, 0.01 / 0.2 %, 0. The hands and
  guns are where they were, a little shifted (`matrix_worst_a.png`, `_b.png`); a shoulder sliver the move leaves at Flint's kneel's
  picture edge is gone, and one appears at the right edge of Tex's side run (his off upper arm) and of Brutus's. It is a change to
  every state's arms, so not made here: #505 takes it for the shadow's joints alone.
* **The hook, off, changes nothing** (`BF_VIEW_AT` unset): this branch's build against main cf6a157's (`bf_main/bf_play_cf6a157.exe`), the
  sprint recipe above for **Tex only** (`BF_CHARACTER=3`), once in the first person (`BF_FIRST_PERSON=1`, the eyes) and once in the third
  person (the follow camera), 66 frames each: `python tools/capture_diff.py frames <main's> <the branch's>` says 66 pictures compared, 0
  differ, in both (the largest mean difference 0.0000). The other three characters, the other states and `BF_VIEW_YAW` (the hook beside
  it in `drawn`) were **not run against main**: unset, `view_at` returns `None` before anything of the character is read, so they aren't on
  its path (a reading of the code, not a run). Tex's sheet runs, made with the build that still had the throw-away diagnostics (their
  switches off), give this build's pictures too: 0 of 66 differ in each of the first and the third person.

### The shadow's head (#497)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, on the test map's flat floor (`--test BF_MAP=flat
BF_NO_SQUAD=1`) unless said, against main at #492's merge (`bf_main/bf_play_b918e84.exe`) with the same hooks. The sheets are in
the developer's scratchpad `t497dev/sheets/`; where they have three rows, the third is the difference (green: this build darker
by more than 8 of 255, magenta: brighter).

* **The head in the shadow, from the eyes** (`fp_shadow_three.png`, `BF_FIRST_PERSON=1`, the sun behind): Tex (`BF_CHARACTER=3
  BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-0.8`, frame 29), Hawk and Flint (`BF_CHARACTER=2` and `1`, `BF_CAMERA_YAW=1.9
  BF_CAMERA_PITCH=-1.0`, frame 19). Main's shadow has a gap between the raised arms where the head was; this build's has the
  head, and the head's shadow on the hand (Tex) or the forearm (Hawk, Flint) too. Brutus's head, low between his shoulder plates,
  is inside their shadow from behind (`BF_CHARACTER=0 BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-0.8`, 30; `fp_brutus.png`): his floor
  shadow is main's, and his gun's stock and rails, which the view brings up under his head, are in its shadow.
* **Posed as the drawn body** (`walk_pose_union.png`): Brutus walking with his head cut in the third person (`BF_CHARACTER=0
  BF_CAMERA_PITCH=-0.9 BF_TEST_GOTO=0,0,0,-30 BF_FIRST_PERSON_HEADLESS=1`, 60) against main's whole Brutus without the hook: the
  union of the 60 frames' differences is where his head is drawn, nothing else, so the copies' shadow is main's whole body's to the
  pixel in every frame of the walk. With the hook on both (the same line, 60; `headless_hook.png`, frames 21 and 32), every
  difference is darker (49 frames, none brighter): the head added to the shadow on the floor (main's has a gap there), and the
  neck's cap, seen from outside, in the shadow of the head that isn't drawn.
* **The head not seen from the eyes**, looking down (`BF_FIRST_PERSON=1 BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-1.48`,
  30, the four characters; `look_down_85_tex.png`, `look_down_85_brutus.png`; the start clamps that pitch to 60 degrees,
  play.rs's start pitch, so these frames are at 60: the tester's check at a real 85 degrees uses the goto form,
  `BF_TEST_GOTO=0,0,<gx>,<gz> BF_TEST_GO_AT=999 BF_CAMERA_PITCH=-1.48`, the feet in the picture, no head drawn, every
  difference darker but Brutus's rail slivers, the same on sdm_e34 and the tutorial): every difference from main is darker, the head's
  shadow on the hands, the gun and the floor (28, 29, 29 and 30 frames of 30 differ for Tex, Brutus, Hawk and Flint), but for
  Brutus's: 118-1489 pixels a frame brighter in 7 frames, slivers along his gun's rails (`brutus_rail_sliver.png`); Tex's P runs
  below have 3-38 in 9 frames. They are the cut body's own shadow reaching past the whole body's (its cap and its clipped rim, whose
  new vertices are skinned by a mix of the two sides' bones), which main cast: with a test build where the cut parts cast as well as
  the copies, neither run is brighter than main anywhere, and both are darker than with the copies alone (Brutus's in 7 frames,
  Tex's in 30). The copies are on a layer no camera has, so nothing of them is drawn in any view.
* **The third person is main's** (`tools/capture_diff.py frames`, 0 of the pictures differ): e34's fight (`BF_MAP=e34
  BF_TEST_GOTO=-83.39,-82.79,-60,-79,27 BF_TEST_FIRE=1`, 90), sdm_e34's fight (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,10,10
  BF_TEST_FIRE=1`, 90), the tutorial (`BF_MAP=tutorial BF_TEST_GOTO=44,91,34.4,94.3`, 200) and a hand-over on sdm_e34
  (`BF_TEST_SELECT=1,2.0`, 60).
* **P off and on** (`BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-0.8 BF_TEST_FIRST_PERSON=1.5,3.5,5.5 BF_FIRST_PERSON_LOG=1`, 110, Tex and
  Brutus; `transitions_tex.png`, `transitions_brutus.png`): frames 0-24 are main's, 25-52 differ (the cut at 1.67 s, frame 25, casts
  the copies' shadow in its own frame), 53-84 are main's (the head back, the body whole and casting its own: no frame without its
  shadow), 85-109 differ again (Brutus's frame 26 is main's: his head's shadow is under the gun there). Every difference is darker
  but Tex's few pixels above. The frames that draw no body, the camera on its way in and out, are main's.
* **The suspensions**: Flint's scope (`BF_CHARACTER=1 BF_FIRST_PERSON=1 BF_CAMERA_YAW=1.9 BF_CAMERA_PITCH=-1.0
  BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`, 75; `scope_flint.png`): the cut holds through the scope, the body and its copies hidden with it,
  frames 23-59 main's, the shadow with its head back from frame 60. A death (`BF_CHARACTER=3 BF_FIRST_PERSON=1 BF_CAMERA_YAW=2.6
  BF_CAMERA_PITCH=-0.8 BF_TEST_DIE=2`, 75; `death_tex.png`): the head put back at 2.00 s, frames 30-74 main's (the death camera, the
  body whole with its shadow). A cutscene's camera (`BF_CHARACTER=3 BF_FIRST_PERSON=1 BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-0.8
  "BF_SCRIPT_CAM=3.0,0,5,5,0,-45"`, 75; `script_cam.png`): the head put back at 3.07 s, frames 45-74 main's, the body whole and its
  shadow with it. e34's opening (`BF_MAP=e34 BF_FIRST_PERSON=1`, 380): all main's; its cutscene comes before the view's first cut
  (23.07 s), and after it no shadow of the body is in the picture. The turret (the own-bypass recipe in [turrets.md](turrets.md) with
  `BF_TEST_FIRST_PERSON=3.0 BF_FIRST_PERSON_LOG=1 BF_TEST_VB=36,15.0`, 240): all main's, the head put back at 10.87 s and cut again
  at 15.27 s; Hawk stands in the bunker's shade, so this shows only that nothing else changed. A hand-over in the view
  (`BF_MAP=sdm_e34 BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=1 BF_TEST_SELECT=1,2.0`, 60): all main's, Tex's head put back and
  Flint's cut, with her 3 copies, in the same frame (2.53 s). No run's log has a warning but the effects' known ones.
* **The cloak and the Vengar view** (`BF_FIRST_PERSON=1`, `BF_TEST_SKILL=1.0`, 90): Hawk's cloak (`BF_CHARACTER=2
  BF_CAMERA_YAW=1.9 BF_CAMERA_PITCH=-1.0`; `cloak_hawk.png`) fades the shadow with its head as main's fades the headless one, and
  from frame 43, the body gone, the frames are main's. Brutus's Vengar view (`BF_CHARACTER=0 BF_CAMERA_YAW=2.6
  BF_CAMERA_PITCH=-0.8`): from frame 15 on main's (the view turns the shadows off), so the heat camera draws no copy.
* **It repeats** (#240): this build's Tex P run and Brutus's 85-degree run, each twice: 0 of 110 and 0 of 30 pictures differ.
  `BF_SCHEDULE_DUMP=1`'s lines, sorted, are main's: no system and no sync point added (`headless::apply` makes its commands at
  the one after it, Update's; its edge to `move_tracers` ignores the sync point, which bevy passes on to `move_tracers`, and that
  makes commands of its own, so it had one after it already: the plugin's note).
* **The mesh given again** on the head's return isn't seen in these runs: a test build without it gave the same pictures (the two
  P runs and the cutscene camera's, 0 of 110, 110 and 75 differ), so something else on that frame has bevy take the parts again
  there (not traced: the body hidden on the camera's way out after P, and its turn back from the view's after a cut, are
  candidates). It is kept for a part nothing else changes on that frame (bevy's own mark of the mesh comes a frame late, "The
  whole body").

### The follow-up (#484)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, the view's with `BF_FIRST_PERSON=1
BF_FIRST_PERSON_LOG=0.1`, on `BF_MAP=flat BF_NO_SQUAD=1 BF_CHARACTER=<0-3>` unless said. Before is main at #482's merge
(`bf_main/bf_play_134c661.exe`) and, where it was captured, #468's build; the sheets (after, before, #468, a row each) are in the
developer's scratchpad `t484dev/sheets/`: `c<0-3>_strafes.png`, `c<0-3>_kneel.png`, `c<0-3>_nine.png` (#482's nine states),
`pickup.png`, `king.png`, `king_act.png`, `heavy.png` and `look_up.png`. The scenes:

* the side runs (60): `BF_TEST_GOTO=0,0,0,-60 BF_CAMERA_PITCH=-0.2` with `BF_TEST_STRAFE=-1,0` (left), `1,0` (right), `0,-1`
  (back) or `1,-1` (back right), and the aimed side step right with `BF_TEST_STRAFE=1,0 BF_TEST_AIM_FOR=0.5,4.0`;
* the kneel (100): `BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`; knelt shots (75): `BF_TEST_CROUCH=0.5
  BF_TEST_FIRE=1`; the crouch walk (60): `BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_CROUCH=0.5 BF_TEST_GO_AT=1.5`;
* #482's walk, run, aim and actions ("The clips' arms, shifted up" below);
* a weapon pickup (120): `--test BF_CHARACTER=<3|0> BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN=L-Shot-50,3.0,0.0
  BF_TEST_SWAP=5`;
* Kingman (`--test BF_MAP=flat BF_NO_HUD=1 BF_TEST_SQUAD_PRESET=0.3,terrorist_cell`): #482's walk, run, aim and actions (60,
  60, 60, 120), the kneel (90) and the side run left above;
* Brutus's heavy guns (90): `BF_TEST_WEAPON="RVG50 Minigun"` or `Jax-iC`, `BF_TEST_GOTO=0,0,0,0 BF_TEST_AIM_FOR=1.2,2.8
  BF_TEST_TRIGGER=1.8-2.4 BF_TEST_CLIP=5 BF_TEST_RELOAD=3.2`;
* running looking up (45): `BF_CAMERA_PITCH=1.0 BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=0.5` (Brutus, Tex).

What they show:

* **With the view off the game is main's**: against main at #482's merge, `tools/capture_diff.py frames`, **0 of the pictures
  differ** in each of nine scenes: e34's fight (`BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-60,-79,27 BF_TEST_FIRE=1`, 90), Tex's
  actions (#482's, below, 90), sdm_e34's fight (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, 90), a hand-over on
  sdm_e34 and on e34 (`BF_TEST_SELECT=1,2.0`, 60 each, e34's from its fight's start), Brutus running, sprinting and jumping
  (`BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=1.0 BF_TEST_SPRINT=2.6 BF_TEST_JUMP=3.2`, 60), Tex walking and kneeling (the same
  line with `BF_TEST_WALK=1 BF_TEST_CROUCH=3.0`, 60), Flint's shots (`BF_TEST_GOTO=4.5,0,4.5,0 BF_TEST_FIRE=1`, 60) and Flint's
  scope (`BF_TEST_GOTO=0,0,0,0 BF_TEST_SCOPE_PRESS=1.0,2.5 BF_TEST_TRIGGER=1.6-1.7`, 90).
* **The corpse and the hit parts are the game's pose** ("The game's pose and the drawn one"): Tex killed in the view
  (`BF_CAMERA_PITCH=0 BF_TEST_GOTO=0,0,0,0 BF_TEST_TRIGGER=1.0-1.5 BF_TEST_DIE=2.2 BF_RAGDOLL_LOG=1`, 70) logs the same ragdoll,
  body for body, as with the move off (`BF_FIRST_PERSON_SHIFT=0`), his upper arms' low points 1.53/1.40 m over the floor (1.58/1.37
  with the view off, its stance a little different; #482's 1.91/1.75). His hit parts seen from 2.2 m behind (`BF_HIT_PARTS=1
  BF_FIRST_PERSON_OUT=0,0,2.2 BF_CAMERA_PITCH=-0.1 BF_TEST_GOTO=0,0,0,-5 BF_TEST_GO_AT=999`, 30) hang at his sides where the
  view draws his arms up before his eyes; #482's were up beside his head. A cut to the free camera (`--test BF_CHARACTER=3
  BF_TEST_GOTO=0,0,0,-5 BF_TEST_GO_AT=999 BF_CAMERA_PITCH=0 BF_TEST_FREECAM=2.0,0,1.6,-3,180,-5`, 40) shows his arms as the game
  poses them from its first frame, which #482 drew up by his head.
* **The side runs' starts** (`c<0-3>_strafes.png`, frames 14-20): the gun stays in the picture as the root turns (the arms
  carried with the eyes and turned to the clips' heading), where #482's arms swung across it, an arm or the gun filling it for
  one to four frames (Brutus's left: a dark slab and then nothing; Flint's right: her L-Shot across the whole picture; Hawk's
  right: her arm across it). Left over, smaller than #482's: Tex's side run left's upper arm across the picture's left for one
  frame (16), Flint's right's gun stock at the top right for two (16-17), Brutus's aimed side step's arm across the picture for
  three (17-19; #482's for six, larger). Not a transient: through the rest of Brutus's aimed side step right his left forearm
  and claw arch over the crossbow across about a third of the picture's lower half (frames 24, 40 and 50; the guard holds his
  off hand on the gun 0.16 m before his eyes, `BF_FIRST_PERSON_LOG`), as main at #476's merge has them; #468's raised crossbow
  kept them low in the picture (the tester's `F5_c0_aimstrR_detail.png`, #484's second round).
* **The side and back runs** (the same sheets, frames 20-50): Tex's side run right holds his rifle in the picture's right third,
  where #482's rear of it filled up to 45% of the picture end-on; Brutus's back run right keeps his gun at the picture's right
  throughout, as #468 did (#482's picture was empty from frame 17), his back run his gun in the lower right with his forearm
  across the picture's left half for a frame or two of the stride (17-18, 30; #482's in most frames); Flint's side run right
  has no forearm across the picture's left (#482's from frame 20), and Hawk's side runs keep her pistol with no arm across it.
* **The kneel** (`c<0-3>_kneel.png`): the gun is held in the picture through the way down and up; #482 had Brutus's out of it
  for 0.3-0.45 s of each, his forearm across it as a dark slab and his gun's stock filling it; let go after the clips, no upper
  arm over the eyes. Knelt shots (Brutus) have no slab as he goes down (#482's dark and gold ones, frames 16-20), and from
  frame 26 both his forearms lie across the picture's bottom, more of them than #482 showed. Brutus's crouch walk has his gun
  in the lower right with his shell along the picture's bottom, as #482 had it (#484's first form had the shell over the
  picture's right third for two or three frames a stride), and his left arm, re-posed by the guard, reaching straight from the
  picture's left edge to the gun for one or two frames a stride (33, 49), where #482 had a larger pale slab across the lower
  third.
* **A weapon pickup** (`pickup.png`): the hands stay in the picture through the bend, the old gun in them until they let it go
  and the new one from when they take it (Tex: his hands empty for frames 86-88, the new gun from 89; Brutus: the crossbow to
  86, the new gun from 89), where #482's picture was empty for about a second (Tex frames 80-96, Brutus 80-94). The old gun,
  let go from the hands in the picture, passes the eyes as they go down (Tex: over two thirds of the picture at frame 85, a
  wedge across its top at 86).
* **Kingman** (`king.png`, `king_act.png`): his pistol is in the picture standing, walking, running, shooting, through the
  actions and knelt, the move sized with his arms swapped for his left-side gun, where #482's had it out of the picture
  standing (frames 6-14 of the walk and the run), for the walk's first half second, the actions' first three seconds and most
  of the kneel. His aim zooms with no gun in the picture, as #482's. His dash (the run's `BF_TEST_SPRINT=2.6`, frames 40-59)
  swings it in and out at the picture's top right with the stride, out of it for a frame or two (48-50, 59), where #482's
  kept it in the picture with his arm across the picture's right or bottom for three frames (44, 46, 56).
* **Brutus's heavy guns** (`heavy.png`): the Minigun and the Jax-iC in the picture through the aim, the shots and the reload,
  about as #482's (the Minigun's shots take it low out of the picture for a few frames, 33-36, in both; its reload's upper arm
  at the top left is smaller). **Running looking up** (`look_up.png`): Brutus's shoulder plates are out of the picture but for
  an edge at its top in two frames (25, 30), where #482's filled half of it; Tex's sleeve no longer comes in at its right
  (#482's, frames 10-25 and 44). At 1 rad up Brutus's gun is under the picture and Tex's at its bottom edge: the arms follow
  the pitch to `AIM_PITCH` 0.8 rad at most.
* **The raised gun aims at the crosshair's ray**, `AIM_AT` 24 m out (the tests `the_raised_gun_aims_at_the_crosshairs_ray`, back
  from #468, and `the_raised_gun_aims_across_at_the_crosshairs_ray`). The places are kept per gun (a picked-up gun is sized
  again), and `BF_FIRST_PERSON_SHIFT` reads each field by its place without a panic (`the_shift_hook_reads_each_field_by_its_place`).
  The knelt shot's hold: `a_knelt_shot_waits_for_the_raised_hold` (`gun_asked`, `lift_goal`, `shot_wait`'s `raise_left`,
  `held_up`) and `the_raised_place_is_seen_along_its_gun` (`ready_place`'s `raised_in` on a Biped-like body, `Kept::toward`,
  `Kept::gun_seen`), and the take-back's bound `the_spine_keeps_what_the_view_cannot_turn` (`aim_taken`, and its guard: none
  with neither turn made, past the spine's turn by the view's own at most; and `aim_yaw` unbounded in
  `the_raised_gun_aims_across_at_the_crosshairs_ray`). `cargo test`: 583 of bf_play's pass (the fifth round's tree, main at
  #486's merge in it), 20 of them the view's, and the library's 124.
* **The review's second round** (#484; sheets in the developer's scratchpad `t484dev/r2/sheets/`, rows this build, main at
  #476's merge (`bf_main/bf_play_385c630.exe`) and #468's build (`t482test/bf_play_pre482.exe`); each on `BF_MAP=flat
  BF_NO_SQUAD=1 BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=0.1 BF_TEST_GOTO=0,0,0,0 BF_CHARACTER=<0-3>`): the reviewer's knelt shots
  `kt_c<0-3>_a.png` and `_b.png` (`BF_TEST_CROUCH=1.0 BF_TEST_TRIGGER=1.05-2.2 BF_SHOT_LOG=1`, 45), the tester's
  `kf_c<0-3>_a.png` and `_b.png` (`BF_TEST_CROUCH=0.5 BF_TEST_FIRE=1`, 75), a reload as the character kneels `kr_c<0-3>_a.png`
  and `_b.png` (`BF_TEST_CROUCH=1.0 BF_TEST_CLIP=5 BF_TEST_RELOAD=1.1`, 60), the kneel and a jump `kn_c<0-3>_a.png` and `_b.png`
  (`BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`, 100), and Kingman's kneel and jump `king_kneel_a.png`, `_b.png` (90) and knelt shots
  `king_kt_a.png`, `_b.png` (45; `--test BF_MAP=flat BF_NO_HUD=1 BF_TEST_SQUAD_PRESET=0.3,terrorist_cell`). **The knelt shots go
  from the raised gun**, its muzzle by the picture's middle and its shots along the crosshair's ray (`BF_SHOT_LOG`'s barrel:
  Brutus's [0.00, -0.11, -0.99] and [0.00, -0.09, -1.00], Tex's [0.00, -0.12, -0.99] and [0.00, -0.09, -1.00]; the held muzzle
  1-3 degrees under the view's middle and 7 right of it), where the first round's went from the gun carried as last drawn (Tex's
  37 degrees left with the tracer from the picture's left edge, Brutus's 26 left), main's from the gun the crouch's clips swing
  across the body (dark and gold slabs over Brutus's picture, Tex's arm over the picture's left) and #468's from its raised gun,
  low in the middle; Flint's left upper arm is kept out of the picture by the raised place's guard. In the scope Hawk's casings
  come out at its right, as main's and #468's, and Flint's leave its picture, as main's (#468's cross its lower right). **A
  reload pressed as Brutus kneels** is drawn from frame 19, 0.2 s after the press (the crossbow lifted toward his shoulder, the
  claw at frame 30, the raised crossbow from 35), as main's clips draw it. **The plain kneel** is the first round's but for the
  clips' heading's turn easing out instead of dropping (`tools/capture_diff.py frames` against the first round's build: 34-52 of
  100 pictures differ, the largest mean 0.0006). **Kingman**'s kneel plays no way-down or way-up clip the hold knows (`hold 0.00
  and 0.00` throughout), so none holds his arms: his knelt shots go from his raised pistol, as main's; his jump out of the kneel
  has his collar's wedge ("Not done"). **With the view off the game is main's**: `tools/capture_diff.py frames`, 0 of the
  pictures differ on e34's fight (as above, 90), Tex's knelt shots and jump (`BF_TEST_CROUCH=1.0 BF_TEST_TRIGGER=1.05-2.2
  BF_TEST_JUMP=3.0`, 75) and Brutus's knelt shots and reload (`BF_TEST_CROUCH=0.5 BF_TEST_FIRE=1 BF_TEST_CLIP=5
  BF_TEST_RELOAD=2.5`, 75), against main at #477's merge (`bf_main/bf_play_7854282.exe`; #476's was gone from `bf_main/`) and
  the first round's build (main at #476's merge with the first round).
* **The review's third round** (#484; sheets in the developer's scratchpad `t484dev/r3/sheets/`, rows this build and main at
  #477's merge (`bf_main/bf_play_7854282.exe`), #468's build under the knelt scenes; each on `BF_MAP=flat BF_NO_SQUAD=1
  BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=0.1 BF_SHOT_LOG=1 BF_CHARACTER=3` unless said). The reviewer's five scenes: Tex's aimed
  walk `b2_aw.png` (`BF_TEST_GOTO=0,0,0,-60 BF_TEST_FIRE=1`, 60), his hip-fire run `b2_hf.png` (`BF_TEST_FIRE=hip`), his aimed
  side step stopped `b2_ss.png` (`BF_TEST_GOTO=0,0,0,-40 BF_TEST_STRAFE=1,0 BF_TEST_AIM=1 BF_TEST_STOP_AT=2.0
  BF_TEST_TRIGGER=2.6-4.0`, 60) and his and Brutus's knelt shots `b2_kt3.png`, `b2_kt0.png` (`BF_TEST_GOTO=0,0,0,0
  BF_TEST_CROUCH=1.0 BF_TEST_TRIGGER=1.05-2.2`, 45): **the barrel is on the crosshair's ray**, `BF_SHOT_LOG`'s 0.0-0.6 degrees
  off it across at every shot (the log's grain) and the drawn one 0.0-0.6 left of it in every raised frame (the toe-in to
  `AIM_AT`), where the second round's was 6.9 right, 9.3 right, 9.9 left, 9.3 left and 6.3 left; main's 0.0-2.3 at the shots,
  but 10.6-11.2 from 3.3 s of the hip-fire run and 8.7 at Tex's first knelt shot. Tex's knelt muzzle is 7.3-7.4 degrees right
  of the view's middle held and 8.0-8.6 after (the second round's 7.5 right and 4.1 left), Brutus's 6.4-6.5 and 7.7-9.2. **The
  idle's change in the hold**, `f2_kj3.png` (`BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=0.5 BF_TEST_FIRE=1 BF_TEST_JUMP=2.6`, 60,
  logged every frame: getting up at the jump, Tex kneels again at 3.2 s with the crouch held): eased, the muzzle 13.1, 12.1,
  9.9, 8.5, 7.9, 7.5 and 7.4 degrees right of the view's middle a frame apart, the barrel 0.2-0.4 left of the ray, where the
  second round's went from 13.5 to 7.5 in one frame. **The knelt scenes on the four and Kingman**, as the second round's
  (`kt_c<0-3>`, `kf_c<0-3>`, `kr_c<0-3>`, `kn_c<0-3>`, each `_a.png` and `_b.png`; `king_kneel_a.png`, `_b.png`, `king_kt.png`):
  the knelt shots go from the raised gun on all four, `BF_SHOT_LOG`'s barrel 0.0-0.6 degrees off the ray across (main's up to
  8.7), the held muzzle where the knelt clips raise it (Brutus 6.4-6.7 degrees right of the view's middle, Flint 12.5-12.9,
  Hawk's pistol in the middle, Tex 7.3-7.6); **a plain kneel raises the gun with the kneel** (the tester's reload pressed as Tex
  knelt with the LZR-23, `kr_c3`: the muzzle from 38 degrees left to 7.6 right within 0.2 s of the kneel, by 1.2 s, where the
  second round's stayed 37 left until 1.73 s and then swung 45 degrees across); Brutus's reload as he kneels is drawn as the
  second round's (the crossbow lifted to his shoulder, the claw at frame 30, the raised crossbow from 35); Kingman's kneel and
  jump are the second round's (`tools/capture_diff.py frames`: the largest mean 0.0004) and his knelt shots go from his raised
  pistol, as main's. Left, as the second round's: Flint's L-Shot
  stock at the picture's top right for the first frame of the kneel's hold (`kt_c1`, `kr_c1` frame 16), and Brutus's crossbow
  low and small for a frame or two as he jumps out of the kneel (`kn_c0` frames 46-47; main's too, then its slabs); new
  against the second round: none found. **With the view off the game is main's**: `tools/capture_diff.py frames`, 0 of the
  pictures differ on e34's fight, Tex's knelt shots and jump and Brutus's knelt shots and reload (the second round's three
  scenes) against main at #477's merge.
* **The review's fourth round** (#484; sheets in the developer's scratchpad `t484dev/r4/sheets/`, rows this build, main at
  #486's merge (`bf_main/bf_play_c1393dd.exe`) and the third round's build where they say; each on `BF_MAP=flat BF_NO_SQUAD=1
  BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=0.01 BF_SHOT_LOG=1 BF_CHARACTER=<0-3>`, logged every frame and measured on every frame
  from the first shot to the last). On the four: the five B2 scenes as the third round's (`b2_tex.png`), a standing jump
  (`BF_TEST_GOTO=0,0,0,0 BF_TEST_FIRE=1 BF_TEST_JUMP=2.5`, 64: `sj3.png`, `sj0_dg0.png`), a running jump (`BF_TEST_GOTO=0,0,0,-60
  BF_TEST_FIRE=1 BF_TEST_JUMP=2.5,4.0`, 75), a dodge (`BF_TEST_GOTO=0,0,0,-60 BF_TEST_FIRE=1 BF_TEST_DODGE=2.5`, 75: `dg3.png`,
  `sj0_dg0.png`), a kneel and rise while firing (`BF_TEST_GOTO=0,0,0,0 BF_TEST_FIRE=1 BF_TEST_CROUCH_KEY=2.0,3.5`, 75: `ak3.png`,
  `ak0.png`) and the camera swept while firing (`BF_TEST_SWEEP=1.5,2.0,600` and `1.5,3.5,120`, 75). **The barrel stays on the
  crosshair's ray on every frame**: 0.0-0.4 degrees across off the line to where it is aimed and 0.0-0.8 over it (but in the
  aim's first frame, as it comes in, up to 2.3 over in Tex's hip-fire run, as the third round's; and the hold's first two
  frames, "What #484 left"), off the ray itself at most 1.2 (its toe-in to the ray 24 m out: Tex's muzzle half a metre right
  after his dodge), and `BF_SHOT_LOG`'s shots 0.0-0.8 off the ray across (1.1 in a hold's first frames), where the third
  round's, which took the whole of the spine's turn back, was 14.0 degrees off in Tex's standing jump, 31.9 after his dodge
  (his rifle side-on across the picture for four frames), 15.3 and 13.3 in Flint's and Hawk's dodges, 6.3 and 8.7 as Tex and
  Brutus knelt and rose and 27.8 with Tex's camera swept 600 degrees a second (the reviewer's), and this round's first bound,
  from the third person's turn alone, 1-2 degrees in the jumps and Brutus's dodge. Left: Flint's and Hawk's dodges pitch
  the barrel past `AIM_PITCH` for a frame or two (16 and 42 degrees over the ray as their rolls turn the clips' gun 1.1-1.5 rad
  off it), unseen: their aim zooms with no gun in the picture. And Brutus's dodge: as he dives the move shifts his arms up to 0.19 m
  left across the view (main's none), which brings his right shoulder to 0.16-0.28 m beside the eyes, behind their plane, where
  the arm guard doesn't take it, and his shoulder plate fills most of the picture for about ten frames (40-50, `dg0_hist.png`:
  this build, the third round's, the second round's `cd2b97c` and main, which shows the crossbow), from #484's earlier rounds,
  not this one's (the fifth round's fix: no move across the view in a dodge's or a dive's roll, "The review's fifth round").
  **The stance's poses are the third round's**:
  `tools/capture_diff.py frames` against its build (`t484rev/r3/bf_play_4087f16.exe`), 0 of 60 pictures differ in Tex's aimed
  side step stopped, and his aimed walk and his and Brutus's knelt shots only in the aim's first frame (the clips' gun far off
  the ray as the aim comes in, where the spine now keeps what the view can't turn: Tex's barrel 10.4 degrees off the ray there
  instead of 17.1) and by a few hundredths after; Kingman's aimed walk, hip-fire run and aimed side step log the same as the
  third round's. **The crosshair's lock** was where the view aimed while it held one, as the third person's guns and the shots
  (by reading: the flat map has no one to lock on to). The reviewer's lock scene on the test map (the fifth round's, below:
  Tex locked on a frozen Brutus, the camera turned onto him) found the gun swung 50-95 degrees across the picture with Brutus
  0.9-1.3 m off (the log's "-106.0 taken back of -0.4": the lock's point nearer than the muzzle) and 8 degrees at 2 m, where the
  third round's and main's kept it within 1-3; the fifth round aims at the ray again. **With the view off the game is main's**:
  `tools/capture_diff.py frames`, 0 of the pictures differ on e34's fight, Tex's knelt shots and jump and Brutus's knelt shots
  and reload (the second round's three scenes) against main at #486's merge.
* **The review's fifth round** (#484; sheets in the developer's scratchpad `t484dev/r5/sheets/`, rows this build and main at
  #486's merge (`bf_main/bf_play_c1393dd.exe`), and the third round's (`t484rev/r3/bf_play_4087f16.exe`) and the fourth's
  (`525e02e`) where they say). **The lock close by**, the reviewer's scene (`--test BF_NO_SQUAD=1 BF_CHARACTER=3
  BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=0.01 BF_SHOT_LOG=1 BF_RETICLE_LOG=2 BF_TEST_HEALTH=5000 BF_TEST_INSTANT_KILL=0
  BF_TEST_GOTO=4.5,24,4.5,24 BF_TEST_NPC_HP=1.0,all,5000 BF_TEST_AIM_HOSTILE=1.2 BF_TEST_NPC=0.5,brutus,enemy,frozen,<x>,<z>`,
  60 frames: Tex shoots a frozen Brutus, the camera turned onto him at 1.2 s; Brutus at 4.5,23.1, 4.2,22.9, 4.75,22.7, 4.9,22.0
  and 5.5,18.0, about 0.9, 1.1, 1.3, 2.0 and 6.0 m off; `ah09.png` to `ah60.png`, frames 18-22, 33 and 50, rows this build,
  the third round's, the fourth's and main): from the first shot to the last the barrel is at most 0.7 degrees across off the
  crosshair's ray on every frame, over it by up to 2.6 in the first shot's frame as the aim comes in (and by 4.0 on every frame
  at 0.9 m, where the view looks 54 degrees down, past `AIM_PITCH`'s 46), and `BF_SHOT_LOG`'s shots at most 1.7 across off
  it: the third round's numbers, frame for frame, where the fourth round's gun swung 50-95 degrees across the picture at
  0.9-1.3 m and 8 at 2 m, and main's first shots left 7.5-15.0 degrees off the ray at 2 m and nearer. The pictures are the third
  round's from frame 24 on (`tools/capture_diff.py frames`: the largest mean 0.0006); frames 18-23 differ as the aim comes in,
  from the fourth round's spine keep. This round's first try, the line from the eyes through the lock, was the ray's once the
  crosshair was on Brutus, but its first locked frame had the barrel 7.3 degrees off the ray at 1.1 m and 2.2 at 1.3, and the
  muzzle stepped 7.4-7.7 degrees where on the ray it steps 3.1-3.4. A far lock held through a slow sweep (the reviewer's
  `lkf3`: `BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_FIRE=1 BF_TEST_NPC=0.5,ugly mutant@e23,enemy,frozen,5.7,22
  BF_TEST_SWEEP=1.5,5.0,-4`, 75; `lkf3.png`): the barrel at most 0.4 off the ray and the shots to the lock up to 3.8 degrees
  off it, where the fourth round's gun followed the lock. **The dodges** (`BF_MAP=flat BF_NO_SQUAD=1 BF_FIRST_PERSON=1
  BF_CHARACTER=<0-3> BF_TEST_GOTO=0,0,0,-60 BF_TEST_DODGE=2.5`, with and without `BF_TEST_FIRE=1`, 75; `dg0.png` to `dg3.png`,
  frames 38-54, rows this build and main, fired and not; `dg0_r4.png` with the fourth round's): the arms aren't moved across
  the view through the roll (the fourth round's Brutus 0.10-0.19 m left over 2.80-3.33 s), and Brutus's crossbow stays in the
  picture's lower right as main's: the share of dark pixels under the HUD (each channel under 56, the black sky left out) over
  frames 40-50 is 3-27 per cent fired and 7-15 not, main's 3-17 and 9-13, the fourth round's 7-78 and 10-74; a slab of his
  shoulder plate is at the picture's top right for frames 40-42 fired (main's 40-41). Tex's roll fills the picture for frames
  44-48 without a shot (main's 42-48) and 46-48 fired (main's too), and his fired dodge keeps the barrel within 0.1 degrees
  across of the line to where it is aimed, as the fourth round's; Flint's and Hawk's are main's within an arm's edge at the
  picture's left for a frame (48), and fired their aim zooms with no gun, as main's. A dive (`BF_TEST_DIVE=2.5` for the
  dodge, 75; `dv0.png`, `dv3.png`, rows this build, main and the fourth round's): the body fills the picture from frame 43
  (Brutus) or 48 (Tex) on, on all three. Over frames 40-66 the share of dark pixels is within 7 points of main's for Tex
  (and 2 of the fourth round's), 16 for Flint and 12 for Hawk; Brutus's arms are elsewhere than main's (28 points under it to
  49 over, his claw and forearm where main's has his plates; up to 21 over the fourth round's).
  **The take-back's guard** (`aim_taken`): held to the spine's own turn, as the reviewer proposed it, the view's carry left
  the barrel off the ray where the take-back went past the spine's turn to undo it, 2.8 degrees across for seven frames of
  Tex's fired dodge (2.80-3.20 s) and 3.2-4.2 for two to four frames as Tex, Brutus and Flint rose from a kneel firing
  (3.60-3.67 s; the fourth round's under 1); past it by the view's own turn at most, the five B2 scenes, both jumps, the kneel
  and rise and both sweeps log as the fourth round's, line for line on the four (36 scenes), and no take-back is made with no
  turn of the spine. **With the view off the game is main's**: `tools/capture_diff.py frames`, 0 of the pictures differ on
  e34's fight, Tex's knelt shots and jump and Brutus's knelt shots and reload against main at #486's merge.

### The clips' arms, shifted up (#482)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>` with `BF_MAP=flat BF_NO_SQUAD=1
BF_CHARACTER=<0-3>`, each scene with `BF_FIRST_PERSON=1 BF_FIRST_PERSON_LOG=1` and again without the view:

* the walk (45 frames): `BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=1.0 BF_TEST_WALK=1`, the idle at 0.6 s and the walk at 2.47;
* the run (60): `BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=1.0 BF_TEST_SPRINT=2.6`, the run at 2.2 s and the sprint at 3.6;
* the aim (48): `BF_TEST_GOTO=4.5,0,4.5,0 BF_TEST_TRIGGER=0.6-1.2 BF_TEST_AIM_FOR=2.0,3.2`, the fire at 1.0 s and the aim at 2.8;
* the actions (90): `BF_TEST_GOTO=4.5,0,4.5,0 BF_TEST_CLIP=5 BF_TEST_RELOAD=0.6 BF_TEST_SWITCH=3.0 BF_TEST_THROW=5.0`, the reload
  at 1.2 s, the switch at 4.0 and the throw at 5.33.

The sheets, the view over the third person in those nine columns, are in the developer's scratchpad `t482dev/`: `sheet_c3.png`
(Tex: the LZR-23, then the RVG50 Minigun), `sheet_c0.png` (Brutus: the Feral Cutter, then the Bower 20), `sheet_c1.png` (Flint:
the L-Shot-50, then the LZR-10), `sheet_c2.png` (Hawk: the Foley 356 Tact, then the LZR-23).

* **With the view off the game is main's**: against main at #468's merge (`bf_main/bf_play_24ea32a.exe`), `tools/capture_diff.py
  frames`, **0 of the pictures differ** in each of six scenes: Tex's reload, switch and throw (the actions above, 90), e34's fight
  (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, 90), Tex walking with an aim (`BF_TEST_GOTO=4.5,0,4.5,-30
  BF_TEST_GO_AT=1.0 BF_TEST_AIM_FOR=1.5,2.5`, 75), Brutus running, sprinting and jumping (the run above with `BF_TEST_JUMP=3.2`,
  60), Flint's shots (`BF_TEST_GOTO=4.5,0,4.5,0 BF_TEST_FIRE=1`, 60) and Hawk walking and kneeling (the walk above with
  `BF_TEST_CROUCH=3.0`, 60).
* **The move** (`BF_FIRST_PERSON_LOG`'s `move`): the carried turn is the stance's, Tex's LZR-23 16.6 degrees (the reach's), his
  Minigun 18.9, Brutus's Feral Cutter 13.2, Flint's L-Shot-50 5.2 (its barrel 6.5 degrees under level, held by `low`) and
  Hawk's Foley 33.8 (her barrel 35 degrees under level); ahead 0.0-0.23 m (Brutus 0.27-0.41 m) and up 0.0-0.41 m; the ready
  move isn't turned. Constant within each state, the gun's own motion the clips'.
* **The gun in the picture**, by the sheets (the gun drawn in the picture at the column's time, the muzzle's place from the log):

| | idle | walk | run | sprint | aim | fire | reload | switch | throw |
|---|---|---|---|---|---|---|---|---|---|
| Tex | yes | yes | yes | yes | yes | yes | yes | **no**: both hands behind his head at the back gun, about 1.3 s (#484's measure) | the Minigun high, at the top |
| Brutus | yes, on the left | **at the left edge** | **the claw alone** (the gun across his shoulders) | **nothing** (on all fours) | yes | yes | **the claw alone** (the gun lifted over his shoulder) | yes | yes, at the upper left |
| Flint | yes | yes | yes | yes | the scope | yes | the hand, the gun at the upper right | the LZR-10, small, low | the LZR-10, small |
| Hawk | yes, its muzzle up | **nothing** (the pistol up by her right shoulder, its muzzle up) | yes | yes | the scope | yes | **a hand at the right edge** | yes | yes |

Flint's and Hawk's aim takes the scope (the scope is the scope, #465's rule); the rest in bold are the exceptions for the product
owner ("Not done").

* **Other scenes** (sheet `t482dev/misc.png`, frames 15, 35 and 44): a hand-over on e34 (`BF_MAP=sdm_e34 BF_FIRST_PERSON=1
  BF_TEST_SELECT=1,2.0`, 60: Tex's gun, then Flint's eyes and her L-Shot in the picture), the view toggled on and off by P
  (`BF_CHARACTER=3 BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_GO_AT=1.0 BF_TEST_FIRST_PERSON=0.5,2.5 BF_TEST_AIM_FOR=1.2,2.0`, 75: the
  carried LZR-23, raised for the aim, the third person after), looking down (`BF_CHARACTER=3 BF_TEST_GOTO=4.5,0,4.5,0
  BF_CAMERA_PITCH=-1.3`, 45: the carried rifle across the middle of the picture, the feet under it) and Flint's crouch walk
  (`BF_CHARACTER=1 BF_TEST_GOTO=4.5,0,4.5,-30 BF_TEST_CROUCH=0.5 BF_TEST_GO_AT=1.5`, 45: the raised L-Shot in the lower right). No
  panic in any run.
* **Not run again with #482 or #484**: the subsections below, which measured #468's and #465's holds (their numbers on the gun's
  place in the picture are those builds'); what they check of the eyes, the turn, the shots and the rules isn't changed by
  #482's or #484's moves.

### Carried and raised: the last round (#468's third round)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>` with `BF_MAP=flat BF_NO_SQUAD=1` and
`BF_FIRST_PERSON_LOG=0.01` (below); the sheets are in the developer's scratchpad `t468dev2/r6/` (`kneel.png`, `b_repro.png`,
`c_repro.png`, `back_run.png`, the build before or main under each), the numbers from the log.

* **With the view off the game is main's**: against main at #145's merge (`bf_main/bf_play_cfe8334.exe`), `tools/capture_diff.py
  frames`, **0 of the pictures differ** in each of six scenes: e34's fight (240), Flint's scope in, level 2 and out with a shot
  (120), Brutus sprinting, crouching and jumping (120), Brutus strafing left with a shot (90), Tex's three taps (90), and
  Flint's snap shot as the scope comes in (`BF_CHARACTER=1 BF_TEST_GOTO=0,0,0,0 BF_TEST_SCOPE_PRESS=1.0
  BF_TEST_TRIGGER=1.0-1.1`, 30).
* **The view put up as Brutus kneels** (the reviewer's repro: `BF_CHARACTER=0 "BF_TEST_WEAPON=RVG50 Minigun"
  BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=0.6 BF_TEST_FIRST_PERSON=0.65 BF_CAMERA_LOG=1`, 45): the view's turn is 0.014 rad from its
  first frame on, where the build before took the kneel's 1.045 and came down to 0.014 by 2.3 s; once the camera is at the eyes
  (0.93 s) it moves at most 0.109 m a frame (0.356 before; 0.112 with the view up from the start, `BF_FIRST_PERSON=1`).
* **Flint's snap shot as the scope comes in** (the reviewer's repro: `BF_CHARACTER=1 BF_FIRST_PERSON=1 BF_TEST_GOTO=0,0,0,0
  BF_TEST_SCOPE_PRESS=1.0 BF_TEST_TRIGGER=1.0-1.1 BF_SHOT_LOG=1`, 30): the round leaves at 1.07 s, as with the view off; the
  build before held it for the view's raise ("raises its gun: the round in 0.100 s") and it left at 1.20.
* **Brutus kneeling** (the tester's recipe: `BF_CHARACTER=0 "BF_TEST_WEAPON=RVG50 Minigun" BF_TEST_GOTO=0,0,0,0
  BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`, 100, and the same with the Bower 20): through the kneel (1.07-1.67 s) the Minigun's
  muzzle is 8.6-13.0 degrees under the view's middle (9.8-20.5 before), 9.0-11.7 as the crouch idle comes in and 8.4-9.3 knelt;
  the Bower 20's 1.0-3.5 through the kneel (3.3-10.0 before) and 8.1-8.7 knelt; both guns and the claw are in the picture's
  lower half all through, where the build before showed the tips of their barrels at the bottom edge (`kneel.png`, the build
  before under each). Carried through the kneel (a form tried and dropped), the Minigun's was 7.2-13.0 and the Bower's
  11.9-15.9, its barrel under the claw. The lift goes to 1 at 1.13 s, to 0 as the character gets up (3.27 s) and to 1 again
  (3.93 s; Tex 3.73). Tex's crouch with the LZR-23 and with the Foley is frame for frame the build before's (0 of 100 differ).
* **Running backwards** (the tester's recipe: `BF_TEST_GOTO=0,0,0,-60 BF_TEST_STRAFE=0,-1 BF_CAMERA_PITCH=-0.35`, 60, Tex and
  Flint): the carried LZR-23 and L-Shot-50 read as lying on their sides; the drawn gun isn't rolled ("Not done").

### Carried and raised: the review's and the tester's findings (#468's second round)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>` with `BF_MAP=flat BF_NO_SQUAD=1 BF_FIRST_PERSON=1`
(below) and `BF_FIRST_PERSON_LOG=0.01`; the sheets are in the developer's scratchpad `t468dev2/final2/`, the numbers from the log
(the muzzle's place is its new line: degrees under the view's middle, the picture's bottom edge at 27.7). Every scene below but the
crouch's and the jump's is frame for frame the build before the crouch's raise and the turn's poses (`capture_diff.py frames`).

* **With the view off the game is main's**: against main at #145's merge (`bf_main/bf_play_cfe8334.exe`), `tools/capture_diff.py
  frames`, **0 of the pictures differ** in each of fifteen scenes: e34's fight (`BF_SCRIPT=off BF_TEST_GOTO=-83.39,-82.79,-43,-80,27
  BF_TEST_GO_AT=1 BF_TEST_AIM_HOSTILE=1.5`, 240), Tex's Minigun fired, reloaded and switched (150), Brutus's Minigun fired,
  reloaded and switched on the run (150), Tex's and Hawk's throws (100 each), a death in e34 and one alone (120 each), Tex
  walking with an aim then sprinting (120), Brutus aiming and firing standing (90), Tex's berserk (120), Kingman's reach with a
  shot and a reload (120), Flint's scope in, level 2 and out with a shot (120), Brutus strafing left with a shot (90), Brutus
  sprinting, crouching and jumping (120), and Tex's three taps (90).
* **Flint's targeting** (`BF_CHARACTER=1 BF_TEST_GOTO=0,0,0,0 BF_TEST_SKILL=1.0 BF_TEST_TRIGGER=2.0-2.1 BF_SHOT_LOG=1`, 45): the lift
  is 1 from 1.20 s, the skill's first frame after its toggle (1.07 s), through the targeting; the 2.07 s shot leaves the raised
  rifle, level as main's (its muzzle 0.1 degrees under the view's middle before the shot's kick) (`flint.png`).
* **No slide at a raise** (`BF_CHARACTER=0 "BF_TEST_WEAPON=RVG50 Minigun" BF_TEST_GOTO=0,0,0,0 BF_TEST_AIM_FOR=1.0,2.6`, 60): the
  view's turn stays at -0.017 rad through the aim's raise and its lowering (Tex's -0.011), the camera moving only as the head
  does in the clips (2-4 cm a frame), where the build before slid Brutus's eyes 0.22 m.
* **A shot from carried waits for the gun** (`BF_CHARACTER=3 BF_TEST_GOTO=0,0,0,0 BF_TEST_TRIGGER=1.0-1.1,2.6-2.7 BF_SHOT_LOG=1`,
  48): the second tap, 1.6 s after the first and inside the ready timer, logs "the first-person view raises its gun: the round
  in 0.100 s" at 2.67 s and the round leaves at 2.80 s with the lift at 1, its muzzle 0.1 degrees under the view's middle
  (main's, whose gun is always up, at 2.67). The first tap's round leaves at 1.13 s as main's.
* **Brutus's sprint** (`BF_TEST_GOTO=0,0,0,-30 BF_TEST_SPRINT=1.0`, 50): the left claw on the Minigun's handle through the dash
  (its follow 1.00, at most 0.004 m short), the gun low in the lower right (`br_sprint.png`, main's beside it).
* **The crouch** (`BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`, 100, whose jump gets the kneeling character up and the
  crouch hook kneels it again; Tex's LZR-23, Tex's Foley, Brutus's Bower 20 and Feral Cutter): the lift goes to 1 as the character
  kneels (1.20 s), to 0 as it gets up (3.20-3.40 s) and to 1 again (3.80 s); knelt, the guns are held as main's are (`crouch.png`,
  main's rows under each), the muzzle 1.3 degrees under the view's middle for the LZR-23, 4.7 for the Foley and 8 for the Bower.
  The view's turn stays at the stance's through it (Tex -0.011 to -0.049 rad, Brutus 0.151 to 0.020), where the build before
  turned the body 0.7-1.05 rad through each kneel and getting up and drew the Cutter in 0.6-0.76 m, its muzzle 23-41 degrees to the
  left; main's raised Bower went to the picture's lower left edge then. The Foley's left hand knelt is open beside the pistol, as
  on main (the ready crouch idle's place for it).
* **Brutus's jump** (`"BF_TEST_WEAPON=RVG50 Minigun" BF_TEST_GOTO=0,0,0,0 BF_TEST_JUMP=1.0`, 85): the carried Minigun stays in the
  lower left through the jump and the landing (`br_jump.png`), where main's raised one swung across the picture, its barrel to the
  left.
* **The view's first frames** (Brutus's Minigun standing, `BF_CAMERA_LOG=1`, 12): the camera moves 1-3 mm a frame from the first
  frame on; #468's first form gave the frame before the step had run the raised stance's lift, 0.3 m off the next (#468's review).
* **Tex's carried Foley** (`"BF_TEST_WEAPON=Foley 356 Tact" BF_TEST_GOTO=0,0,0,-30 BF_TEST_GO_AT=2.0 BF_TEST_AIM_FOR=3.0,3.6`, 60):
  the pistol held in his right hand alone, its barrel tipped down, standing and walking; his left hand joins it as it comes up to
  the aim (`tex_pistol.png`).
* **Brutus's walk and run** (`BF_TEST_GOTO=0,0,0,-30`, 45, `BF_TEST_WALK=1` for the walk): the Minigun's muzzle 4.4-13.2 degrees
  under the view's middle at a run and 5.1-11.6 at a walk, where the build before took it 1.6-16.7 (the front of the gun down
  to the picture's lower edge on 3 frames of 13 a stride: #468's tester); Hawk's pistol 9.9-17.4 at a run (7.8-21.7 before);
  Tex's rifle (10.8-15.8), his Foley (9.6-14.6), his Minigun (5.5-11.2) and Flint's rifle (7.2-12.9) (`br_loco.png`).
* **The strafes** (`BF_TEST_GOTO=0,0,0,-60 BF_TEST_STRAFE=-1,0` and `1,0`, 60): Brutus steps and runs sideways with the Minigun
  raised, as main's view has it (`br_strafe.png`, main's below); he ends 4 s on at x -31.3 and +31.0 m (main's -30.8 and
  +30.9), Tex at -31.1.
* **Tex's Minigun** (`BF_START_WEAPON=1`): after the aim's release (`BF_TEST_AIM_FOR=1.0,2.6`) its muzzle goes from 6.7 to 5.8
  degrees and back to 7.0 over a second, no bounce (the build before lifted the wrist 4 cm and let it sag back); at the run's
  start (`BF_TEST_GOTO=0,0,0,-30`) the left arm is at most 0.022 m short of the handle (0.086 before) (`tex_mg.png`).

### The review's and the tester's findings (#465's fourth round)

Every run `BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`; the frames and sheets are in the developer's
scratchpad `t465dev/r5/`.

* **The heading under a clip** (the reviewer's repro: `BF_MAP=flat BF_NO_SQUAD=1 BF_CHARACTER=1 BF_FIRST_PERSON=1
  BF_TEST_GOTO=0,0,0,-30 BF_TEST_STRAFE=-1,0 BF_TEST_CLIP=5 BF_TEST_RELOAD=0.6 BF_CAMERA_PITCH=-0.35 BF_HEADING_LOG=1`, 70
  frames; `strafe_clips.png`): Flint's root turns to +1.42 rad for the side run by 1.6 s and she runs left, at x -8.46 m by
  2.4 s, z -2.9 (the autopilot turning the aim after its goal); with `BF_TEST_SWITCH=0.6` instead +1.45, x -8.51 by 2.4 s;
  with `BF_TEST_AIM=1` (her scope's first level, the picture the scope's when the reload is done) +1.48-1.53, walking left,
  x -1.93 by 2.4 s and z -0.42, where the build before went 2.46 m straight ahead first. Tex's switch standing
  (`--test BF_MAP=flat BF_NO_SQUAD=1 BF_CHARACTER=3 BF_FIRST_PERSON=1 BF_TEST_GOTO=0,0,0,0 BF_TEST_SWITCH=1.0
  BF_CAMERA_PITCH=-0.35 BF_HEADING_LOG=1`, round 5, `t465dev/r7/tex_switch*`): his heading swings 21 degrees in one frame
  and back the next (+0.160, -0.200 at 1.13 s, +0.011 rad), then stays within 0.11 rad of the aim; no half turn. Main's
  aimed third person makes the same swing on that frame (+0.173 to -0.193), then turns on to -2.87 by 1.93 s (main's
  build, `BF_TEST_AIM=1` in place of `BF_FIRST_PERSON=1`).
* **The eyes against a pillar** (#465's tester's repros, `--test BF_MAP=flat BF_NO_SQUAD=1 BF_FIRST_PERSON=1
  BF_TEST_GOTO=0,0,0,-30`; `hawk_wall_cmp.png`, `tex_wall_cmp.png`, the build before above this one): Hawk backing into one
  (`BF_CHARACTER=2 BF_CAMERA_PITCH=-0.35 BF_TEST_STRAFE=0,-1`, frames 70-104) has the floor ahead and her pistol in the picture
  where the build before had her hair and the neck's cap filling it; Tex running into one (`BF_CHARACTER=3
  BF_CAMERA_PITCH=-0.1`, frames 55-79) has its face filling the picture, its edge at the right as he slides along it, where the
  build before showed the floor past it from inside.
* **P into the view, Brutus** (#465's tester's frame 53: `--test BF_MAP=flat BF_NO_SQUAD=1 BF_FIRST_PERSON=1 BF_CHARACTER=0
  BF_CAMERA_YAW=3.1416 BF_CAMERA_PITCH=-0.1 BF_TEST_FIRST_PERSON=1.5,3.5,5.5 BF_FIRST_PERSON_LOG=1 BF_CAMERA_LOG=1`;
  `ptog6_52_59.png`): frame 53 is the camera 1.894 m out on its way in, the body whole; the head's cut is logged at 3.67 s with
  the camera 0.323 m out (frame 54, no body drawn), the arms up from frame 55. The head isn't cut at frame 53: it is under his
  shoulder plates from behind, as in the third person's frames before it. Against the same run with his head cut out in the third
  person too (`BF_FIRST_PERSON_HEADLESS=1`; `headless_diff.png`), frames 52 and 53 differ only in a sliver at his shoulder and in
  the head's shadow on the floor (the hook's cut body cast its shadow without the head until #497). With the overshoot taken as a distance (`ARRIVED`, above), frame 56 had no arms (the camera
  0.055 m past the eyes), nor did Tex's (`BF_CHARACTER=3 BF_CAMERA_PITCH=-0.1 BF_TEST_FIRST_PERSON=1.5,3.5`, 0.063 m); now
  each draws the arms from frame 55 on (`ptog6_52_59.png`, `ptog_tex_r5_r6.png`, the build before above this one).
* **The hooks' pitch after P off and on** (`BF_TEST_GOTO=0,0,0,-30 BF_CAMERA_PITCH=-1.4 BF_TEST_FIRST_PERSON=1.0,2.5
  BF_CAMERA_LOG=1`): eased to -1.0472 with the view off, back at -1.4 by 2.93 s once the view is on; the build before stayed at
  -1.0472.
* **The Jax-iC** (e34, Tex's start gun: `BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_GOTO=-91.39,-86.83,-91.39,-86.83 BF_FIRST_PERSON=1`,
  `BF_FIRST_PERSON_LOG=0.5`, and `BF_TEST_FIRE=hip`; `jax_crop.png`): held in both hands, the left on the side handle (0.000 m
  off its FOREGRIP as drawn, 0.15-0.18 m in the clips' pose), the gun low in the lower right, its prongs toward the crosshair
  and the flash at its front when it fires.
* **Flint's aimed strafe after the reload** shows the scope's picture (the teal ring) at frames 8, 38 and 44: `BF_TEST_AIM=1`
  is the scope's first level for her gun, dropped through the reload; the build before shows the same.

### The body view alone (#465's second round)

**With the view off the game is the one before it.** With the baseline `bf_main/bf_play_7e2866a.exe` (main at #268's merge) and
this build (`BF_CAPTURE`, 15 fps, `tools/capture_diff.py frames`): **0 of the pictures differ** in each of thirteen scenes (the
fifth round's build; the tenth added in the fourth round, the last three in the fifth): e34 with
`BF_TEST_GOTO`, `BF_TEST_TRIGGER`, `BF_TEST_RELOAD` and `BF_TEST_THROW` (150), e34's opening with its cutscene (90), Flint's scope in,
level 2 and out then fire and reload (120), a death and its guns' drop (60), a hand-over (100), a test session's play with fire (90),
a switch, a reload and a throw on the flat floor (110), **a weapon pickup** on the test map (`--test BF_MAP=flat
BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN="L-Shot-50,3.0,0.0" BF_TEST_SWAP=5 BF_WEAPON_LOG=1`: Tex lets the LZR-23 go at
5.67 s and takes the L-Shot-50 at 6.00 s, 120), Tex's Berserker firing (75) and **a lone death and respawn** on the test map
(`--test BF_MAP=flat BF_TEST_SQUAD=none BF_TEST_DIE=2`, 200: #465's tester's, where the third round's build showed "Memory Chip
Recovered!" a frame early, at frames 90-91 and 152-159, as #465's systems had moved the schedule's order of the chip's take and the
pickups', [squad/memory-chip.md](../squad/memory-chip.md)), **a frag's self-kill** (`--test BF_MAP=flat BF_TEST_SQUAD=none
BF_TEST_GOTO=0,0,-0.28,-8.07 BF_TEST_GO_AT=1.9 BF_TEST_HEALTH=5 BF_TEST_THROW=1.0,0.1 BF_CAMERA_PITCH=-0.9 BF_PICKUP_LOG=1`, 75:
the chip dropped at 3.60 s, where the fourth round's build dropped it at 3.53 and frame 52 differed) and **a chip dropped at a
medkit's press and at its heal** (`--test BF_MAP=flat BF_TEST_SQUAD=none BF_TEST_HEALTH=50 BF_TEST_INV=Medkit:3
BF_TEST_ITEM=Medkit BF_TEST_MEDKIT=1.53 BF_TEST_CHIP=0,0,1.53` or `0,0,1.80 BF_PICKUP_LOG=1`, 40 each); in the last three the
`BF_PICKUP_LOG` lines are main's, in main's order. The removal of the gun view touched the dropped
guns' place (`update_weapons`, play_weapon_pickups.rs `release`) and the shots' effects (`weapon_fx`), which the third person uses:
the death, the pickup and the fire scenes cover them. (A first try at the pickup, Tex standing with a Bower 20 laid 1.2 m ahead,
never swapped: the gun was behind the camera's look, so it was no target; the log shows no use.)

The view, by eye (the frames and their sheets are in the developer's scratchpad `t465dev/sheets4/`, `t465dev/r3/` and `t465dev/r4/`; every run
`BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n>`, the flat floor `BF_MAP=flat BF_NO_SQUAD=1 BF_TEST_GOTO=0,0,0,0`
unless named):

* **The heavy guns' sheets** (`tex_minigun.png`, `tex_bower.png`, `tex_sweeper.png`, `brutus_minigun.png`, `brutus_bower.png`,
  `brutus_saryl.png`: Tex `BF_CHARACTER=3` with the Minigun `BF_START_WEAPON=1`, with `BF_TEST_WEAPON="Bower 20"` and with
  `"Sweeper V"`; Brutus `BF_CHARACTER=0` with `BF_TEST_WEAPON="RVG50 Minigun"`, with his Bower 20, `BF_START_WEAPON=1`, and on e34
  with the Saryl-99 he carries there, `BF_MAP=e34 BF_START_WEAPON=1 BF_TEST_GOTO=-91.39,-86.83,-91.39,-86.83`, the run to -130: the
  flat map has no Saryl-99, `BF_TEST_WEAPON: no weapon Saryl-99`): the rows stand, run
  (`BF_TEST_GOTO=0,0,0,-30`), look down (`BF_CAMERA_PITCH=-1.4`), fire (`BF_TEST_FIRE=hip`), reload (`BF_TEST_CLIP=5
  BF_TEST_RELOAD=1.0`, at 1.47 and 2.0 s), switch (`BF_TEST_SWITCH=1.0`, at 1.47 and 3.0 s); the columns `BF_FIRST_PERSON=1` and the
  third person. **Tex's Minigun and Sweeper V and Brutus's Minigun are held in both hands**: the left on the side handle, the gun
  low in the lower right (Brutus's in the lower middle under his left arm), its barrels toward the crosshair, standing, running,
  looking down (Tex's legs below it) and firing (the flash at the barrels). Their reload lets go of the handle: the gun dips out of
  the picture (Tex's for two or three frames, Brutus's for about 0.4 s) and comes back up lower and tilted, the hand back on the
  handle at its end. The switch empties the picture in its middle and brings the other gun up (Tex's LZR-23 and Brutus's Bower
  20 with the off hand on the fore end, Tex's Minigun on its handle). **The Bower 20** (a rifle by its weapon-type, 1) is held as
  a rifle, in both hands (Tex's left hand under its fore end, Brutus's claw on it); its reload tips it up across the middle of
  the picture. The third person's column is the third person's.
* **Brutus's Saryl-99** (a heavy gun, weapon-type 2, his heaviest: the Bower 20 is a rifle) is held as his Minigun is: both hands,
  the claw on the handle (0.000 m as drawn, 0.008 in the clip), the gun moved in 0.62 m and low in the lower middle, its back seen
  from above, the flash at its muzzle when it fires; its reload dips it to the bottom edge and brings it back, the claw kept under
  the eyes (at 1.87 s the clip's wrist level with the eyes, drawn 0.224 m under them). Running on e34 the eyes pass through the
  bushes, whose leaves fill the picture for a moment.
* **A weapon pickup in the view** (the identity scene's recipe with `BF_FIRST_PERSON=1`; `t465dev/r4/pickup_body.png`): the use
  starts at 5.33 s, the LZR-23 goes at 5.67 s and the L-Shot-50 is taken at 6.00 s; the picture dips with the bend, is empty for
  about 0.2 s and the L-Shot-50 comes up in both hands, the prompt then offering the LZR-23 lying there.
* **Brutus's claw in his Minigun's reload** (the sheet's reload run with `BF_FIRST_PERSON_LOG=0.06`; `t465dev/r4/brutus_reload_r3_r4.png`,
  frames 20-30 before `keep_low` and after): the clip takes his left claw to his chest, and before it filled the upper left
  third of the picture at frames 26-27 (1.73-1.8 s), its wrist 0.19 m ahead of the eyes and level with them. Kept low, the wrist
  is on the line (at 1.80 s the clip's 0.006 m over the eyes' level, drawn 0.235 m under it, 0.22 m ahead) and the claw works at
  the gun at the bottom of the picture; frames 25-27 differ, the rest are the same. Tex's Minigun and Sweeper V reloads are
  identical to the build before it (31 of 31 frames each): his hand never goes over the line.
* **The handle** (`BF_FIRST_PERSON_LOG=0.3`, the Minigun standing): the left hand's support point 0.18 m off the handle in Tex's
  stance's clip and 0.000 m as drawn; Brutus's 0.008 and 0.000, Flint's 0.42 and 0.000, Hawk's 0.73 and 0.000; the gun moved in
  0.46-0.62 m.
* **The gait** (`BF_CHARACTER=3 BF_FIRST_PERSON=1 BF_TEST_GOTO=0,0,0,-30 BF_CAMERA_PITCH=-0.35`, no `BF_TEST_AIM`;
  `t465dev/sheets4/strafe.png`, `BF_HEADING_LOG=1`): backing off (`BF_TEST_STRAFE=0,-1`) the body keeps facing the aim (0
  degrees off it) and runs back, 11.5 m in 3 s; to the left (`-1,0`) and back to the right (`1,-1`) it plays the side runs, its root
  75-95 degrees off the aim and its upper body twisted back onto it (the gun's yaw in the pose, as the aimed side steps have it).
  In all three the picture looks ahead past the raised gun, nothing of the body's front in it (the first form turned the body to
  the move: backing off, its vest filled the picture: the reviewer's `back_sheet.png`). The left hand leaves the gun in the run
  back's and the side runs' clips ("Not done").
* **The eyes through a turn** (Brutus, `BF_CHARACTER=0 BF_FIRST_PERSON=1 BF_TEST_SWEEP="1.0,2.0,90;3.0,3.0667,1350"`: a quarter
  turn at 90 degrees a second, then a quarter turn in one frame; `sweep_brutus.png`, #465's first form above this build,
  `BF_FIRST_PERSON_LOG=0.06`): in the turn the eyes move 0.08-0.095 m a frame from its first frame to its last, in step with the
  camera (the arc of his 0.76 m arm at 6 degrees a frame), and stop with it; the first form's lagged the camera by about 0.3 s
  (0.007-0.036 m a frame for four frames, then 0.08) and went on two frames after it. In the flick they move 1.1 m in its one frame
  (the arc of the quarter turn) and under 0.04 m a frame after; the first form's swung round over four frames (0.08, 0.46, 0.42,
  0.24 m) with the camera in his vest and his arm across the picture for two of them.
* **The shots** (`BF_CHARACTER=3 BF_TEST_FIRE=hip BF_SHOT_LOG=1`): the first bolt leaves [0.10, 0.86, -1.07], at the drawn LZR-23's
  muzzle (`t465dev/r2/fire_origin_old_new.png`, the origin marked on frame 18: the first form's [0.07, 0.69, -1.08] was at the gun
  hand).
* **Kingman's left-side gun** (`--test BF_MAP=flat BF_NO_HUD=1 BF_TEST_SQUAD_PRESET="0.3,terrorist_cell" BF_TEST_SWITCH=2.0
  BF_TEST_TRIGGER=3.3-3.8 BF_TEST_RELOAD=4.3`; `t465dev/r3/king_old_new.png`): his reload (0.2 s) dips the Kman Auto in his left
  hand on the left of the picture; the first form's jumped to the right half for those frames.
* **The pitch** (`BF_CAMERA_LOG=1`): P off at 85 degrees down (`BF_CAMERA_PITCH=-1.48 BF_TEST_FIRST_PERSON=2.0`): -1.48, -1.27,
  -1.16, -1.11, -1.08 ... to -1.0472 over half a second, the camera swinging out over the body; Flint's scope from 85 degrees down
  (`BF_CHARACTER=1 BF_CAMERA_PITCH=-1.48 BF_TEST_SCOPE_PRESS=2.0,3.5`): the re-aim lifts it to -0.987 (the kept point at his feet
  seen from the scope's camera, inside the game's 60) and it holds there through level 2 (the first fix's hooks pulled it back to
  -1.047 when the re-aim ended).
* **Nose to a wall** (Brutus, `BF_TEST_GOTO=0,-17.3,0,-17.3 BF_TEST_FIRST_PERSON=1.0`: his back 0.4 m from a pillar, the camera
  facing it): the view's first two frames have the eyes in front of him beside the pillar (0.75 m out, the ray past its corner),
  then 0.19 m off its face; the first form had them 0.74 m behind him, toward the camera.

### The whole body (#465's first round)

* **The contact sheets** `brutus.png`, `flint.png`, `hawk.png`, `tex.png` (`t465dev/sheets3/`, `BF_CHARACTER=0..3`, a run per
  cell): the rows stand, run (`BF_TEST_GOTO=0,0,0,-30`), crouch (`BF_TEST_CROUCH=1.0`), jump (`BF_TEST_JUMP=1.5`), look down
  (`BF_CAMERA_PITCH=-1.4`), fire (`BF_TEST_FIRE=hip`), reload (`BF_TEST_CLIP=5 BF_TEST_RELOAD=1.0`; Tex with the Minigun,
  `BF_START_WEAPON=1`, as the LZR-23 regenerates), switch (`BF_TEST_SWITCH=1.0`), the throw's charge and its release
  (`BF_TEST_THROW=1.0,1.5`); the columns the gun view (since removed), the body view and the third person. In the body view each
  character's own gun is in the lower right held by its own hands (Brutus's in the lower middle, "Not done"), the head nowhere,
  the camera level through the run, the crouch and the jump; the fire's flash at the muzzle with the kick; the reload's tilt on
  the gun; the switch's picture empty in the middle of it; the throw's arm low and the gun tipped.
* **The strips** `strip_switch.png`, `strip_reload.png`, `strip_throw.png` (12 frames of each for the four): the switch's gun
  going down out of the picture over 0.15 s, the picture empty for 0.75-1.2 s, the new gun coming up over the right shoulder
  (Tex's Minigun from the top right) and settling in about 0.4 s; each reload on the gun in the picture (Brutus's Feral Cutter
  tipped up across the upper right, Flint's left hand at her rifle's magazine, Hawk's pistol tipped up); each throw's wind-up
  holding the gun still, its release tipping the gun up and out to the right (Brutus's follow-through sweeps his gun and arm
  across the left of the picture, close, and out of it).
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
  BF_CAMERA_YAW=3.1416 BF_CAMERA_PITCH=-1.0`): the body casts its own on the floor ahead, the raised arms and the gun in it and no
  head (the head is in it since #497: "The shadow's head (#497)"). A death camera, a cutscene and the third person after P show the
  head again.
* **#268's rules again, in the body view** (`t465dev/re/`):
  * *A pillar and a wall* (the repros in "The shots", `BF_SHOT_LOG=1`): at the pillar the raised muzzle is about as far along the
    ray as the pillar, so the shots alternate between the eye's (on the ray, 0.1 m to the pillar) and the muzzle's (0.2-0.3 m,
    steeply up); at the wall d = 0.15 and 0.3 m every shot leaves the eye, 0.28-0.29 m ahead of the root, and hits 0.1 m on; at
    0.6 m the muzzle's, hitting 0.2 m on. None passes the wall or the pillar.
  * *A body in the way* (`--test BF_CHARACTER=2 BF_FIRST_PERSON=1 BF_TEST_NPC=0.5,brutus,neutral,frozen,0,-0.7
    BF_TEST_TRIGGER=2.0-2.3`): the shot leaves 0.15 m ahead of Hawk's eye, on the crosshair's ray.
  * *A hand-over* (e34, `BF_TEST_SELECT=1,2.0`): the camera cut to Flint's eyes, her L-Shot-75 raised, Tex left behind whole with
    his head and his Jax-iC in his hands. *A death* (`BF_TEST_DIE=2`): the death camera at once, the body whole with its head.
  * *e34's opening cutscene*: the body drawn whole in its scenes, the view back at t = 23.3 s with the gun raised.
  * *A level switch* (`--test BF_TEST_LEVEL=2.0,sdm_e34`): the view kept, the gun raised from the first frame after the fade.
  * *P off and on* (`BF_TEST_FIRST_PERSON=1.5,3.5`): out, the body comes back see-through as the camera leaves; in, the camera is
    in by the second frame and the body with its raised gun is drawn from the fifth (0.27 s): three frames of an empty picture.
  * *Flint's scope* (`BF_CHARACTER=1 BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`): in, the camera steps 0.12, 0.20, 0.16, 0.10 m and the body
    is out of the picture; out 0.16, 0.25, 0.16 m, the raised gun back two frames after.
  * *A weapon pickup* (`--test BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN="L-Shot-50,3.0,0.0" BF_TEST_SWAP=5`): the LZR-23
    goes down to the right, the picture is empty for 0.3 s, the L-Shot-50 comes up; the eyes follow the bend down to the gun, 0.72 m
    down and 0.52 m ahead and back up over 1.1 s (steps up to 0.19 m a frame).
  * *The autopilot's line* (`BF_TEST_GOTO=0,0,0,-30`, `BF_MOVE_LOG=1`; #268's A6): off the line by at most 0.05 m in 18 m in the body
    view, 0.03 m in the third person.

Unit tests (`cargo test`, the bf_play binary's and the library's pass): the eight `first_person` tests: the head's cut across a
tube (nothing left past the half-weight line, the body closed, one cap on the line facing out toward the head, the new points
skinned half to the head), a neck in two meshes closed by one cap, a triangle wholly the head's gone and one wholly the body's
kept (a mesh's own open border uncapped), two skins mixed by bone, a heavy gun's off hand on its handle so far in from its
FOREGRIP (the support point on the bar, the frames matched; a rifle's the clip's; and moved toward the bar and rolled round its
middle by a character's hold, #977, #1010), the arms' move (#482:
ahead until the nearer shoulder is `behind` the eyes, at most `ahead`, never back; up until the wrist is `under` the eyes, never
down; carried, turned about the shoulders until the wrist is `reach` ahead, at most `turn`, short of the barrel coming within
`low` of level, a level barrel and a wrist already out not turned; ready never turned), the view's turn following the stance's
poses alone (the locomotion's carried and ready, the crouch's loops, a special set's; not the crouch's way down and up, a dodge,
a dive or a jump's), and the hooks' times. #468's tests of the holds, the reach, the swing and the line under the eyes went with
them.

## Not done, guessed, or looks off

* **The eyes' numbers** (the filters, `LOOK_DOWN_AHEAD`, `BODY_PITCH_DOWN`, `PITCH_EASE_TIME`), **the arms' move** (`SHIFT`: the
  wrist's height under the eyes carried and ready, the shoulders' limit, the most ahead, the carried turn's reach, its most and
  the barrel's limit) and **the off hand's on the handle** (`OFF_NEAR`, `OFF_FAR`, the holds in `handle_hold`) are the demo's own, tuned by
  eye on the four (the holds on all who carry a cannon, by their clips and the meshes, #1010); the product owner judges them. One move per state serves every gun; the game has no first-person view to
  measure them against.
* **Where the clips take the gun out of the picture** (#482's sheets, "Checked"): the arms are the clips', so where a clip holds
  the gun far from the hip the move doesn't bring it in, and the product owner judges whether that reads. **Tex's switch**: both
  hands go behind his head for the gun on his back, about 1.3 s with no gun in the picture, his left hand alone at the picture's
  left edge (#484's tester's actions, frames 49-68 at 15 fps, the new gun from 69; #482's table said 0.5 s). **Brutus's run** carries the gun across
  his shoulders (the claw alone shows), **his dash on all fours** shows nothing, **his reload** lifts the gun over his shoulder
  (the claw alone), and his walk holds it at the picture's left edge. **Hawk's walk** holds the pistol up by her right shoulder,
  its muzzle up, out of the picture; her idle has it in the picture, muzzle up, and her reload a hand at its right edge. Flint's
  switch and throw show her LZR-10 small and low, and Tex's throw his Minigun high, at the picture's top. The move is one per
  state, so a fix is a clip's own (a move sized for the walk alone, the dash, the reload) or a different rule, not a value.
* **The Shrike Heavy's walk with a cannon (Ctrl) still swings it** (as on 0.2.1, #1010): he and the Minigun cover 48% of the picture at
  most looking level, 67% 0.45 rad down and 70% 0.9 down, once a stride (51, 68 and 70 on 0.2.1). He walks on another clip than he
  runs on, so his arms don't go with the eyes there.
* **The hand leaves a cannon's bar where the clips have it elsewhere** (as on 0.2.1): in a run at a slant to the left, whose clips have it 1
  to 1.8 m off, backing off to the right for all but the Shrikes, in Brutus's and the ferals' dash, a jump, a reload and a throw.
* **The deathmatch Hunter Lord's walk with the gun down (Ctrl) still swings it** (as on 0.2.1, not #977's): once a stride it and
  his arm cover 33% of the picture at 15 frames a second and 49% at 60 (45% and 61% before his hand was on the handle), 40% and
  58% as he sets off, and in over a quarter of the frames the gun is out of it. He walks on another clip than he runs on, the
  gun down, so neither the run's move with the eyes nor the raised hold applies: it would need a move of its own.
* **Pressed against a wall, a character's own body fills the picture**: the wall test (`off_wall`) draws the eyes back over the
  root, into the neck of a body that leans ahead of it. Running into mp8's grate Tex has his collar and his shoulders over most
  of his in most frames. The deathmatch Hunter Lord's neck, arm and gun cover over a third of his in 22 of 60 there, up to 78%
  of it (measured at 15 a second; 32 before his hand was on the handle, #977): in his dash's clip his head is 0.6 m ahead of his
  root, and the eyes are left 0.23 m ahead.
* **The eyes themselves have no ceiling check, for anyone.** They are the head's place, kept off the walls alone (`off_wall`). A standing
  Tex's are 2.06 m up and the body's sweep is 1.9 m high (`BODY_HEIGHT`), so under something between the two they are in it or over it.
* **What #484 left** ("The follow-up (#484)", its frame numbers): short transients, each smaller than #482's at the same place
  or new and smaller than what it replaced: Tex's side run left's upper arm across the picture's left (one frame), Flint's side
  run right's gun stock at the top right (two), Brutus's aimed side step's arm (three, and his left forearm and claw over the
  crossbow across about a third of the picture's lower half after it, as main has them), his back run's forearm across the
  picture's left half twice a stride, his crouch walk's left arm re-posed by the guard as a straight bar from the picture's left
  edge (one or two frames a stride), and a weapon pickup's old gun passing the eyes as it is let go (Tex, two frames: the pickup
  lets it go from where it is drawn, play_weapon_pickups.rs). Kingman's dash takes his pistol out of the picture's top right for
  a frame or two a stride, knelt shots show both of Brutus's forearms across the picture's bottom, and the crouch's hold as last
  drawn keeps the arms where they were in the view's frame, so getting up with the gun coming down they don't follow the view's
  pitch (at the raised place they do). **The held gun and the playing one agree**: the second round's held gun was about 10
  degrees right of where the knelt clips raise it (Brutus's muzzle 6.7 degrees right of the view's middle held, 3.5 left after;
  Tex's 7.5 right, 4.1 left), and it slid across as the hold let go; the held place was right and the playing aim wrong (the
  spine's aim turn on the drawn arms, "The aim"), and now Brutus's muzzle is 6.4-6.5 degrees right held and 7.7-9.2 after, Tex's
  7.3 and 8.0-8.6, the barrel on the crosshair's ray in both. Left: as a hold comes in, its first two frames blend the arms
  as the way's clip has them with the raised place, joint by joint, so the barrel is off the line to where it is aimed there by
  up to 2.3 degrees across and 1.5 over (the kneel and rise while firing, `BF_TEST_CROUCH_KEY=2.0,3.5`: Tex kneeling, Hawk;
  under a degree on Brutus and Flint and as Tex gets up; the third round's was 4-7.5 degrees, the way's clip swinging the gun
  across the body, before the spine kept what the view can't turn, "The arms carried with the eyes"), and getting up from a
  kneel firing the ready idle's raised place is 5 degrees right of the crouch idle's, so the muzzle steps from 8.0-8.2 to 13.5
  degrees right of the view's middle in the hold's first frame (the F2 scene's frames 39-40 and the kneel and rise's 53-54,
  below; the third round's took it over the hold's coming in). `SHOULDERS_NEAR`, `SHOULDERS_OVER`, `KEEP_LAG`, `KEEP_OUT`,
  `AIM_YAW` and `CARRY_RATE` are the demo's choices, as the rest of the move.
* **No hit was landed to check the parts by a shot**: e34's and sdm_e34's fights and e34 standing in the open
  (`BF_COMBAT_LOG`) landed no shot on the player in their length, so the parts were checked by their place alone: `struck_bone`
  (play_damage.rs) and `BF_HIT_PARTS` read the same `Player::last_world`, the game's pose and the ragdoll's start, which logs
  the same ragdoll with the view's move on and off ("The follow-up (#484)").
* **The clips' sway is drawn whole**: #468 capped the carry clips' swing on the gun (`SWING_MAX`) because Brutus's and Hawk's runs
  swing their guns the most (0.064-0.072 m and 0.11-0.15 rad at #468's measure); #482 draws it as the clips have it, not
  measured again.
* **The body view, per character** (the sheets, "Checked"):
  * **Brutus**: his eyes are 0.76 m ahead of his hips (his head is carried far forward) and his shoulders 0.36-0.65 m behind
    them, so his arms are moved the furthest ahead (0.27-0.41 m, `Shift::ahead`), and **looking down shows his gun and claws, not
    his legs**, which are under the picture's bottom edge even at 85 degrees (#465's measure). **His cut**: his head is three quarters of a geoset that is also his belly and
    legs; the per-triangle cut leaves 3364 of his 4468 triangles with one cap (1104 fewer, net of the clipped rim and the cap:
    about the 1102 head-only triangles #268's leads §3.1 counted), and the belly and the legs are whole. His Feral Cutter's
    reload lifts it over his shoulder, out of the picture (#482). **His eyes in a turn**: they turn with the view about his hips (`eye_heading`), a
    0.76 m arm, so a turn of the mouse moves the camera along that arc as it turns (0.08-0.095 m a frame at 90 degrees a second, 1.1 m for a quarter turn in one frame); the
    others' heads are 0.1-0.23 m ahead of their hips.
  * **Tex**: his Minigun's handle is held by his left hand where his clips bring it near ("The whole body"); **his berserk pair
    wasn't looked at with #482's move** (#468's raised both, `BF_TEST_SKILL`).
  * **Flint**: the L-Shot-50 is long and drawn at its own size: carried, it lies across the lower half of the picture; raised,
    it is in the lower right.
  * **Hawk**: a strip of bare forearm shows between her glove and her sleeve.
* **The heavy guns' reload** is the clips' since #482 (the hand at the magazine lets go of the handle, `OFF_FAR`); **not looked
  at with #482's move**, nor the cannons (the Jax-iC, the Saryl-99, the LZR-50 ...). #468's keeping of a let-go hand under the eyes
  (`keep_low`) went with the holds.
* **The off hand leaves the gun in some gaits' clips**: the run back's (`rp_back_run`) and the running side steps' clips hold the
  left wrist 0.6-0.7 m from the gun, past `OFF_FAR`, so backing off or strafing at a run the left hand is its clip's, low, and the
  gun is one-handed for as long; the forward run keeps it on (0.11 m off the line, 0.15 m off the foregrip). It is the game's
  clips, carried too since #482.
* **The switch and the throw's wind-up are their clips'**: the arm goes out of the picture with the gun and comes back up with
  the new one, so the picture is empty of a gun for about 1.3 s of Tex's switch (#484's measure, above); the throwing arm's
  swing is mostly out of the picture, and the grenade isn't seen leaving the hand. The reload's and the throw's moves are at
  their full size since #482 (#468 halved them on the held gun, `OVER_SHARE`).
* **Looking down, the arms and the gun cover much of the picture**: the carried arms follow the view's pitch only looking up
  (#484, "The whole body"), so the carried gun stays where the body holds it as the view looks down, across the middle of the
  picture at -1.3 rad (Tex's LZR-23), the feet under it; the raised gun follows the view's pitch, and the aim's (`AIM_PITCH`).
* **The neck's cap** is a flat disc of one colour from the rim's skin: it isn't seen from the eyes, but it is from outside
  (`BF_FIRST_PERSON_OUT`, `BF_FIRST_PERSON_HEADLESS`), and from outside it is dark with the sun behind, in the shadow of the
  head that isn't drawn (#497). It casts no shadow since #497 (its part casts none; the whole copy does), so the slivers the cut
  body's cap and rim cast past the whole body's shadow (on Brutus's gun's rails looking down) are gone.
* **The head's shadow falls on the drawn arms and gun** (#497): the shadow is the whole body's, so with the sun behind and high
  enough the head's lands on the hands, the forearms and the gun before the eyes (Hawk's forearms a shade darker over most of their
  length at `BF_CAMERA_YAW=1.9 BF_CAMERA_PITCH=-1.0`; Brutus's stock and rails, which the view brings up under his head, at
  `BF_CAMERA_YAW=2.6 BF_CAMERA_PITCH=-0.8` and looking down). It is the drawn pose's shadow, and the view moves the arms and the gun
  up into the picture, nearer the head than the game's pose holds them. Left as it is: the shadow is the drawn body's, as the
  ticket asks; whether the view should spare the arms is the product owner's call.
* **The eyes follow the body's own moves**, smoothed: a weapon pickup's bend takes them 0.72 m down and 0.52 m ahead and back
  over a second (Tex), and **a slide down ground too steep to climb** turns the body side-on and low (e34 after a hand-over to Flint,
  `BF_TEST_GOTO=-91.39,-86.83,-91.39,-130 BF_TEST_SELECT=1,2.0`, the hill ahead of the start at 4.4-5.1 s): the slope fills the
  picture close up and the gun is inside it, out of sight, for about a second (#465's measure).
* **Kingman jumping straight out of his kneel** (`--test BF_MAP=flat BF_NO_HUD=1 BF_TEST_SQUAD_PRESET=0.3,terrorist_cell
  BF_FIRST_PERSON=1 BF_TEST_GOTO=0,0,0,0 BF_TEST_CROUCH=1.0 BF_TEST_JUMP=3.0`, 90): a dark wedge of his jacket's collar over the
  top of the picture's middle for three frames (50, 53 and 54; the tester's `king_kneel_detail.png`, #484's second round). The
  eyes, smoothed (`BODY_EYE_TIME`), lag his head by 0.03-0.17 m as it rises about 1 m in half a second from the kneel into the
  jump, and his move there (the steep carry's turn, 46-69 degrees, and 0.12-0.17 m to the left) has the skin his clavicles carry
  by the eyes: with the eyes unsmoothed (`BF_FIRST_PERSON_EYE_TIME=0`) it is gone, with the steep turn at the plain turn's 34
  degrees (`BF_FIRST_PERSON_SHIFT=,,,,,,,,,34.4`) it comes at frame 49 instead, and turning the steep part at the shoulders'
  joints rather than with the clavicles left it as large (tried and dropped). His kneel plays no way-down or way-up clip the
  hold knows, so no crouch hold covers it (`hold 0.00 and 0.00` throughout). Main at #476's merge has a smaller tan sliver at
  the picture's left edge (frames 48-49). Not fixed: the eyes' smoothing is every kneel's and every jump's.
* **P into the view** leaves one frame of an empty picture (the camera 0.3-0.4 m from the eyes, the body out of the picture),
  after one of the body whole as the camera comes in (1.9-2.2 m from the eyes); the arms are up from the third frame (round 4,
  Brutus and Tex; #465's first round counted three empty frames). The eyes of the view's first two frames are the last
  pose's (the third person's stance) where the step's are the raised stance's: Brutus's moved 0.45 m sideways between the
  second and the third frame of the wall test ("Checked"). **P out of it** shows the body see-through as the camera leaves.
* **Near a wall the gun is off its place by the collision's push**: the arms are posed in the character's step for the step's
  eyes (`Raise::at`), placed on the root the step has moved before the collision pushes it out of what it moved into, and the
  camera is at the eyes placed again on the root the collision has left (`begin`). So the gun is off its place in the picture by
  the whole push that frame: 0.43-0.59 m at 15 fps and 0.11-0.15 m at 60 (#465's reviewer, round 4, Tex running into a pillar).
  It is mainly the push, not the difference between the two eyes' wall tests (from the root's place the frame before, and from
  the root the collision has left). The frames against the pillars look right (round 4's wall repros, "Checked").
* **Follow-up, not done: pose the arms after the collision**, for the eyes the camera is given, so a push leaves the gun in
  its place.
* **Brutus's scope in and out** moves the camera 0.40, 0.48, 0.24 and 0.10 m in the first four frames in and 0.44, 0.54 and 0.23
  out (#465's tester, round 3:
  `--test BF_MAP=flat BF_NO_SQUAD=1 BF_FIRST_PERSON=1 BF_CHARACTER=0 BF_TEST_WEAPON="L-Shot-50" BF_TEST_SCOPE_PRESS=1.5,2.5,3.8
  BF_CAMERA_PITCH=-0.1 BF_CAMERA_LOG=1`; Flint's 0.10-0.25 m): the camera's pivot is his eyes blended into the scope's pivot by
  the scope's progress, and his eyes are 0.71 m ahead of his root where the scope's camera is 0.5 m behind it, so the blend
  carries the camera 1.25 m in the frames the field of view takes to narrow (70 to 28, 17.5 and 16 degrees; the third person's
  camera moves 1.2 m in one). Not changed: a slower blend would lag the scope's own progress, for every character.
* **The Jax-iC** (Tex's gun at e34's start; a heavy gun, weapon-type 2) is held as the Minigun is: his left hand on its side handle
  in the lower left (0.000 m off its FOREGRIP as drawn), the bar from the handle along the picture's bottom edge, the gun low in
  the lower right with its prongs toward the crosshair and the flash at its front, moved in 0.50-0.51 m (`t465dev/r5/jax_crop.png`,
  "Checked"). #268's gun view drew it with its side tube lying across the picture. That was #465's hold; since #482 it is where
  Tex's clips hold it, moved up, **not looked at closely**.
* **The off hand's grip inward** (#468's, which each character's own hold has replaced since #1010; sheets in the developer's scratchpad `t468dev/grip/grip_*.png`, before = main c7a0d58, after =
  this build with `BF_FIRST_PERSON_READY=1` so the raised stance is the same in both; rows stand, run, fire, reload): on Tex's
  Minigun and Sweeper V, Brutus's Minigun and the Jax-iC the left fist is on the bar 0.2 m nearer the gun, the forearm crosses the
  lower left of the picture toward the gun's body instead of ending at its far left, and the gun comes 0.1-0.2 m nearer the
  middle with it (the reach moves it in less); the fist stays on the bar in every frame. `BF_FIRST_PERSON_LOG`'s "as drawn" foregrip
  distance now reads 0.200 m (the game's FOREGRIP is 0.2 m past the grip), not 0.000.
* **Carried and raised** (#468, "Carried and raised" above): the side steps' raise and the crouch's are the demo's choices.
  **Kingman's carried state** was first looked at with #484 (his walk, run, aim, actions, kneel and side run, "Checked": his
  pistol in the picture, sized with his arms swapped for his left-side gun, but for his aim's zoom and a frame or two of his
  dash's stride). **Brutus's carried idle moves his head up to 0.25 m
  sideways** (standing after a landing, for two seconds; the log's eye, #468's measure), and the eyes go with it. **Knelt, a
  pistol's off hand** is open beside the gun, the ready crouch idle's place for it (the clips'). The view's first frame takes
  the whole move at once (no ease in).
* **Running backwards** (#468's tester: Tex's LZR-23 and Flint's L-Shot-50 read as lying on their sides in the back run,
  `BF_TEST_GOTO=0,0,0,-60 BF_TEST_STRAFE=0,-1 BF_CAMERA_PITCH=-0.35`): that was #468's lowered hold's perspective, its barrel
  tipped 12 degrees down. Since #482 the back run's gun is its clips' (`rp_back_run`), moved up; looked at with #484 (the four
  characters' back and back-right runs, "Checked"), not for the gun's roll.
* **The product owner's calls, kept as they are** (#465's tester, round 3):
  * **Looking down** shows the feet only near the view's limit (-1.4 to -1.48 rad; since #482 Tex's from -1.3, under his carried
    rifle), never the torso (the arms and the gun are between it and the eyes), and **Brutus no legs** at all (his eyes are 0.76 m
    ahead of his hips).
  * **The steep tracer at close range** (#268's A7, below): a muzzle just short of what the crosshair is on fires from under the
    ray steeply up to it.
  * **Stealth hides the arms and the gun**: Hawk's stealth (her skin's fade and refraction) fades her body and her gun in the view
    as it does in the third person, her arms and gun with them (#465's tester).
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
    the ray up to it ("The shots"). Kept as it is, the product owner's call (above).
* **The pad**: nothing is bound (#456); the key is P.

## History: #468's holds (removed by #482)

#465 and #468 held the gun in the camera's space: the gun hand's trigger grip at a place per gun class (`HOLDS` raised, 0.15-0.19 m
right, 0.19-0.26 m down, 0.34-0.40 m ahead, toed in 3-5 degrees; `LOWERED` carried, a pistol's and a rifle's barrel tipped 12
degrees down), the barrel aimed at the crosshair's ray 24 m out (`AIM_AT`); the gun moved the least way into both arms' reach
(`within_reach`: `GUN_REACH`, `OFF_REACH`, the off hand slid back along the barrel, the wrist kept under a line beneath the eyes,
`HAND_LOW` 0.3 m raised and `HAND_LOW_CARRIED` 0.2 carried), eased (`REACH_TIME`), and the arms put on it by two-bone IK with their
poles (`POLES`); the upper-body clips laid on the hold as an offset at half its size and handed to their clip past 0.4-0.6 m
(`OVER_SHARE`, `OVER_NEAR`, `OVER_FAR`); the carry clips' swing laid on the carried gun at a share and capped (`SwingTable`,
`SWING_SHARE`, `SWING_MAX`); the head's bob kept in part on the hands (`BOB_SHARE`, `BOB_MAX`); a carried pistol one-handed
(`PISTOL_CLASS`), a carried heavy gun's handle held whatever the clip did (`hold_share`), a reload's let-go hand kept under the eyes
(`keep_low`) and the carried line kept on the way down to the crouch (`line_share`). Their hooks went with them:
`BF_FIRST_PERSON_AIM`, `_HOLD`, `_LOWER`, `_LOWLINE`, `_SWING`, `_OVER` and `_IK=0`. The product owner asked for the clips' own motion
instead (#482): the clips' arms, moved up into the picture as one piece ("The whole body"). The sections as they were: `git show
24ea32a:viewer/docs/play/first-person.md`.

## History: #268's gun view and arms view (removed by #465)

#268 first showed **the gun alone**: the body hidden, the game's own gun model hung in front of the camera on a rig (re-parented
under it with its flash, its light and the casings it threw), framed by class (`FRAMES`: the grip at 0.19-0.31 m right,
0.10-0.17 m down, 0.42-0.76 m ahead; drawn at 0.44-0.80 m long, scaled to the class's length), aimed at the crosshair's ray 24 m
out and moved only procedurally (a kick, a bob by the ground speed, a lag behind the turn, a dip for a switch or a throw, a
reload's lowering, a rise when the view took the gun over, a wall's draw-back). Its eyes were the head pivot's (`pivot`, x 0.7
kneeling, lifted 0.07 m, 0.15 m ahead), and a `los` and a `scope` source could be picked (`BF_FIRST_PERSON_EYE`); the shots left
the view-model's muzzle. Its arms view (`BF_FIRST_PERSON=arms`) put the camera on the gun hand with the forearms cut at the
elbow. #465 replaced the arms view with the whole body and kept the gun view beside it behind F7; the product owner then had
the gun view taken out (#465's second round): F7, `BF_FIRST_PERSON=gun`, `BF_TEST_FIRST_PERSON_BODY`, `BF_FIRST_PERSON_EYE`
and `BF_FIRST_PERSON_FRAME` went with it, and the view-model's hand-over, death, editor and vision-mode rules (its gun under the
camera's rig: given back to the body, reaped with it, kept in the heat figures' look). What was checked of it (#268's build
against main at #387's merge, `bf_main/bf_play_48b9b54.exe`, and its sheets in the scratchpad's `t268dev/sheets/`) is in git:
`git show 7e2866a:viewer/docs/play/first-person.md`.
