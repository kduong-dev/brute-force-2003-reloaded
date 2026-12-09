*Part of [play/](README.md).*

### Vehicles 2: get in and out of a hummer (#554)

**This is the demo's own.** The game has no vehicle code, no seat and no string for one, so the prompt, the
button, the seat, the camera and the exit spot below are all invented, and each is called so where it comes
up. What follows the game is the *shape*: the engine's one take-over of an object, the turret's (Turrets 2,
[turrets.md](turrets.md#turrets-2-the-player-takes-a-turret-476)). This ticket is the hand-over and the hand-back; the hummer is
driven since Vehicles 3 (#555, [below](#vehicles-3-drive-the-hummer-555)).

`src/bin/play_vehicles.rs` is the whole ride (the schedule `VehicleUpdate`, `control`, `place_view`,
`hud_line`, the hummer's hull and exit spots). It reaches the rest through small edits: `play_usables.rs`
(the prompt: `Usable::of_vehicle`, `in_front`, `sees`, `ring_at`, `Usables::take_rides`), `play_script.rs`
(`blocks_input` is also true for the parked body, `blocks_orders` is the part of it that isn't), `play_squad_menu.rs`
(the Squad Command menu asks `blocks_orders`), `play_camera.rs` (`wall_room`), `play.rs` (`follow_camera`
hides the body and, while it is parked, leaves the camera to the ride's view; `sight_list` leaves it out,
`play_sounds` hears from the view, `end_play` ends the ride with the map), `play_turret_ai.rs` (a hostile
turret's AI doesn't pick it), `play_hud.rs` (no crosshair while it is parked), `play_dof.rs`,
`play_sound_triggers.rs` and `play_effects.rs` (the
listener and the screen effects, as for a turret), `play_testtools.rs` (`teleport` is shared),
`play_turret_hud.rs` and `play_turret_gun.rs` (the HUD line's place and the pad's look, shared). Read from
`default.xbe` (rows in the [code map](../code-map/README.md): characters-and-motion.md's `FUN_0008a560`,
`0x144fc0` and the new `0x15b210`, camera.md's `FUN_000702a0` and the new `0x15b260`, sound.md's
`FUN_00178c10` and `FUN_0008a720`) and from `todo/vehicles-research/` (leads.md).

#### What the real game does

Nothing like it. The hummer (`fv_hummer`, h_f624d98a; 25 placements on m08_a, m08_b, mp8, e16, m03_c, e10,
sdm_e10 and sdm_m03) is a plain type-2 game object, the class of barrels and crates; it has no seat, no
driver, no wheels that turn and no script. The one thing the engine does that is like a ride is the
turret's take-over: FUN_0008a560(slot, object) keeps the body (slot+0x14 / +0x18) where it stands with its
pad and its brain off (char+0x834 bit 4), asks the object's vtable +0x150 for an item controller and gives
the slot that controller's view; FUN_0008a560(slot, 0) gives the body back (FUN_0008a720). A game object's
own item controller is the base one (made by 0x15b210): a `follow_camera` whose pivot is the object's origin
and whose boom is (0, 0, 1) (0x15b260), no controls. A camera whose target isn't a character is heard from
by its own transform (FUN_00178c10) and runs none of the screen-effect block (0x71335). The follow camera's
cut frame has no wall test (0x70339-0x70345). No data hands a slot to any object but a turret.

#### What is the demo's own

| | The demo's choice | Why |
|---|---|---|
| The button | E held 0.3 s (the pad's X): the use button, a console's hold (`HOLD`) | the ticket's "a press or hold"; a console's, so the existing tracker, ring and fade do it |
| The prompt | "Hold [X] to drive the hummer." (the glyph line as a console's; the English `PROMPT` is the demo's) | the game has no vehicle string; its "Enter" (h_09b67ce0) is a menu word |
| The range | within 2.5 m across the ground of the hull's nearest point (`REACH`, a console's number), the hips within 1.7 m (`HEIGHT`) of the door's height (1.2 m over the hull's floor, `DOOR_UP`); the one already offered kept to 2.5 / 0.7 = 3.6 m (the tracker's `KEEP`); from any side, whatever the aim (the aim only ranks it against what else is in reach); a clear line from the door's point to the body (`Vehicle::sees`, the hummer's own collision passed) | the ticket's "e.g. 2.5 m of its hull" |
| The ring | on the hull's nearest point to the body, at the door's height | where a console's is on its button |
| The seat | none: the body stays where it stood, still (`blocks_input`, as a turret's), hidden (`follow_camera`; drawn while a cutscene's camera is the picture). It is the parked body by who it is (`vehicles::parks`), not by being the controlled one, so a hand-over's new character is not hidden or cut off. Once the hummer is driven (Vehicles 3) the body rides along: each frame the hummer has moved it is put beside it where it stood when it got in (`ride_along`, [below](#the-body-rides-along)) | the ticket's choice; the model has no seat |
| What enemies see | nothing of the body while it is hidden: it is left out of `sight_list` and out of a hostile turret's AI pick (`drive`, `aim_fire`). It does not wipe what an enemy already knew: the brain keeps a contact until its forget time (`brain::FORGET`, 15 s), so for that long an enemy that knew the body may still have it as its target, unseen | follows from "hidden"; the contact memory is the brain's and is left alone |
| The squad | its leader stays the player: the squad follows the body where it stands (beside the hummer, once it is driven); the Squad Command menu still takes orders (`blocks_orders`); a hand-over to a squad member ends the ride (below) | orders keep working. The d-pad's keys 1-4 are the menu's (a tap hands over, held 0.25 s selects for the menu) and work aboard; only the `BF_TEST_SELECT` hook is read by the body's own input and is cut |
| The crosshair | off while the body is parked (`play_hud.rs`): its gun is cut and the picture isn't its aim's. The reticle itself runs: its centre ray and the Squad Command menu's Move To cursor read the ride's view (below) | nothing to aim at; a centre dot would suggest the hummer fires |
| The HUD | stays (the bars, the radar, the squad's portraits, the weapon and item panels), with one line more: "[A] to get out." in the turret's controls line's place, a HUD root as the hint lines' so the letterbox fades it, and hidden while the squad menu or its Move To cursor is up (their hint rows are in that place) | the turret's HUD goes with its footage; a hummer has none, the body can be hurt, and the menu is how orders are given |
| The camera | a placeholder chase camera (below) | the camera is Vehicles 4's |
| Leaving | A (VB 36, Space on the keyboard), on its press, nothing while a cutscene has the world (`script::in_cutscene`: the body's other controls are off then) | the turret's button |
| The exit spot | beside the driver's door on clear ground, else the other side's, else a refusal (below); a spot another character stands on (`CROWD`, 0.8 m) is passed over while another has ground | the ticket's |
| A hummer with no exit | not offered at the prompt, refused for the hook (`enter`: "no clear ground at either door to come out on") | nobody gets in who can't get out |

#### The prompt

A hummer is a usable of the demo's own, as a placed turret is (`Usable::of_vehicle`, play_usables.rs): the
same tracker, hold and ring as a console's, its reach and ring measured from the nearest point of its hull
where it is *now* (`Vehicle::place`, the arena's place for it if it has been moved). The hull is the box
round its collision (`Vehicle::of`: on sdm_e10's `fv_hummer_0`, x -1.72..1.73, y 0.01..2.27, z -2.88..2.97
in its own frame, front -z); its doors are the two `fv_door` geosets (material h_fac13a82, on both flanks)
and their centre along it is `door_z` (-0.42, a little ahead of its middle). A hummer that is destroyed or
gone isn't offered, nor one still rolling after its driver left it (Vehicles 3: `Vehicle::rolling`, at `HOLD_SPEED`
0.3 m/s or more and not asleep), nor one with no ground at either door to come out on (`Vehicle::exit` is None, asked in
`in_front` for a hummer in reach: nobody gets in who can't get out; e16's `fv_hummer_5` is such a hummer, see [Verified](#verified)).
The completed hold doesn't send an event: it asks `play_vehicles.rs` for the ride (`Usables::take_rides`).

**Which end is the front: local -z, read from the demo's own frames, not from the game.** The leads guessed +z (the
cab's geosets sit toward -z, "so the front is likely +z", todo/vehicles-research/leads.md §1.2, "shot A1 settles it",
which hasn't been recorded). The ride's start view looks along -z from behind the hummer, and its frames show the
tail lamps and the bed toward the camera; the right stick's swing of about 160 degrees round it
([Verified](#verified), the "Enter by the hold" recipe) shows the grille and the headlights at the other end. If a
take of the real hummer says otherwise, `Vehicle::of`'s -z and `start_view`'s `NEG_Z` are the places to turn.

#### Getting in

`control` (schedule `VehicleUpdate`, after the cash popups') takes the ride's asks: the prompt's hold, then
the hook's. It is refused (logged) for a dead body, a body not in the world, one whose controls are off (a
cutscene, a script's hold, a turret session) or using something, a ride already running, a hummer
destroyed or gone, a hummer still rolling ("the hummer is still rolling", Vehicles 3) and a hummer with no clear ground at either door (`Vehicle::exit` is None; the prompt doesn't
offer it, so this is the hook's refusal). Otherwise the body is parked where it stands: its scope is left, the use button's hold
cleared, `PARKED` (who the parked body is, `vehicles::parks`) set. From that frame:
* the body's controls are off (`script::blocks_input`, as for a turret) and its camera is cut every frame, as
  an uncontrolled character's is (0x70548), so it is on its full boom when the player comes back;
* it is hidden in the frame of the take-over (`control` sets its `Visibility`; `follow_camera` keeps it so, and
  draws it while a cutscene's camera is the picture: `vehicles::hidden`), is left out of what anyone sees (`sight_list` lists no
  sight of it; a hostile turret's AI doesn't pick it either, `drive` and `aim_fire` leave it out of their `units`; an enemy that
  knew it keeps it as a contact for up to 15 s, see the table) and has no crosshair;
* the squad menu is live (`blocks_orders`: a cutscene or a script's hold still blocks it, a ride doesn't).
  The d-pad's keys 1-4 are the menu's: a tap hands over, a hold selects for the menu (the menu's entries then give the
  orders), and `BF_TEST_COMMAND=<s>:<member>` drives it. A hand-over (a tap, or the command) ends the ride: the
  controlled character isn't the body any more (`End::Body`, as the turret's), the body is left parked (where
  `ride_along` last put it beside the hummer, once it has been driven: Vehicles 3) and drawn again. Only `BF_TEST_SELECT`, read by the body's own input, is cut aboard. The new character is not the
  parked body (`parks` is by who it is), so it is drawn, takes its pad and is a target from the frame of the
  hand-over, where the first build's global flag hid it for that frame;
* the camera is the ride's alone: `follow_camera` still steps the body's camera rig but does not write the main
  camera while the body is parked, and `place_view` (after the Update chain, schedule `VehicleUpdate`) does. What
  reads the camera in the Update chain, the reticle's centre ray, the Squad Command menu's Move To cursor and the
  depth of field, therefore reads the ride's view, one frame behind (the first frame aboard's reticle is still the
  body's). A Move To given aboard points where the ride's view looks (Verified);
* the sound system hears from the view's eye (`listener`), and none of the body's screen effects show
  (`play_dof.rs`), as for a turret.

#### The view

A placeholder chase camera (`place_view`, on `camera::follow_object`, the turret's camera): its pivot
`PIVOT_UP` = 1.5 m over the hummer's origin, its boom `DISTANCE` = 9 m straight back along the view's turn,
the view starting `PITCH` = -0.3 rad (17.2 degrees) down; the field of view the follow camera's (55.41
degrees vertical); the near plane 0.1 m. The right stick and the mouse swing it round the hummer
(`swung`: the stick cubed as the turret's is, 2 rad/s at a full push, the mouse by the settings' turn and the
aim-invert's sign, the pitch held between -1.2 and +0.05 rad: a look-up past about 9.6 degrees (eye 1.5 - 9 sin(pitch) over the ground)
puts the 9 m boom's eye under the floor, where the wall test pulled the boom in to a few metres and the hull filled the picture, which a full
look-up at the first build's +0.35 rad did; the limit is 3 degrees now). The left stick, the triggers and WASD drive the hummer since Vehicles 3 ([below](#vehicles-3-drive-the-hummer-555)), and the view turns with it (`place_view` adds the hummer's turn since the last frame to the view's, so the swing is kept from its front). Under a cutscene the swing is off as the body's controls are.
The wall test leaves the hummer's own collision out of it. **All of these numbers are the demo's.** Two
things about the start:
* the first frame is a cut, which the game's follow camera gives no wall test; the turret's 2 m boom doesn't
  need one but this 9 m boom came out inside sdm_e10's hangar wall on that frame (a flat grey slab over the
  lower picture). So the cut's boom is the room the wall test leaves (`camera::wall_room`, the first-person
  view's walled cut's own test) and the eased boom grows out to 9 m from there;
* a hummer parked with a wall at its back (mp8's, 0.4 m of room) would start with the eye inside its hull, so
  `start_view` tries the turn straight behind it and seven more (`START_TURNS`) and takes the first with the
  most room the wall test leaves (a later one only if it has more than `ROOM_GAIN` = 0.5 m over the best so
  far). On sdm_e10's `fv_hummer_0` the straight-behind boom has 6.75 m of room (the hangar's wall; the log of a build
  without this step) so the view starts 45 degrees to the side of it, with the full 9 m (the log's "view yaw 40.4 (the hummer's front is 85.4) ...
  the wall test leaves 9.00 m").

The radar turns with the body's own view, not this one: a placeholder.

#### Leaving, and the exit spot

A (VB 36: Space, the pad's A) on its press, the turret's leave, and nothing while a cutscene has the world
(`script::in_cutscene`; the hook's press included: it is spent, logged, and the ride goes on); the "[A] to get out." line
(`hud_line`, the hint lines' own look, a `HudRoot` so the letterbox fades it with the rest of the HUD, play_hud_fade.rs) says so; it is
hidden while the Squad Command menu or its Move To cursor is up (`SquadMenu::up`: the cursor's own hint rows are drawn in the same
place and the two overprinted when it was shown) and under the map editor and a turret's HUD, as the hint lines are. `Vehicle::exit` finds where the body comes out: the driver's side first
(the hummer's local -x, the left: **a guess**, left-hand drive; the model has no seat or wheel to say), then
the passenger's; on each side `SPOTS` nearest the door first: 0.7 m beyond the hull's side (`OUT` = the body's
radius + 0.3 m) abreast of the doors, then 0.6 m along the side either way, the same three 1.2 m out
(`OUT_FAR`), then 1.2 m along either way at 0.7 m and at 1.2 m out: ten in all, ascending in their
distance from the door's point (`spots_run_nearest_first`). A spot is taken when `ground_at` accepts it: a floor within 1 m of the hummer's height and
flatter than 45 degrees (`floor_below`'s normal y at least 0.7), no liquid over it, `Arena::clear` for a body
standing there (the player's radius, height and step), and nothing but the hummer's own collision between the
door's point and the body's chest (a ray). A spot another character stands on, within `CROWD` (two body radii, 0.8 m, the
distance `collide` pushes two characters apart under: a body parked on the spot shoved the leaver 0.45 m when the first build was
checked) and on the same floor, is passed over while any other spot has ground (`Vehicle::exit_among`); if all are crowded
the first the ground accepts is taken, as a crowd never refuses the press. The body is set down there facing out
(`testtools::teleport`, its yaw's heading along the side's outward direction) with its health, weapons and items untouched. A
side with no spot hands the body to the other; with none on either **the press is refused**, the ride goes on and
`BF_VEHICLE_LOG` says so (nothing on screen: the demo has no message for it; a ride started by the prompt or the hook
had an exit at its start, so this is a hummer moved or walled in since). The body's camera cuts back
looking at the door from the open side (`Exit::look`: the heading from the spot to the door's point, the
body facing the other way), with its wall test (`camera::cut_walled`), so the picture has the hummer and
its "Hold [X] to drive the hummer." in it: the body is back within reach.

#### The ends

In the order of the checks (`decide`, as the turret controller's): the controlled character isn't the
body any more (a hand-over); the hummer has left the world (taken out, or fallen under the world's floor,
Vehicles 3: the body stays where it is parked); a turret was taken over meanwhile (one session at
a time: a guard); the body died; the hummer was destroyed (the body comes out as for A, or stays parked
where no door has ground; since Vehicles 7, #559, it is thrown out and hurt, and the hummer is swapped for its wreck a frame later, [below](#vehicles-7-a-hummers-damage-and-death-559)); A. Leaving the map ends the ride with it (`leave_map`). A ride that ends keeps its
session one more frame (`Session::ending`, the demo's: the body's camera is cut at once, `PARKED` is cleared in the
frame of the end so that frame's input, drawing and sight are the body's, and the session is dropped at the next frame's start).
That frame's picture is the camera as it was left: `place_view` writes nothing once the ride is left, so a turret's first view (a turret
taken over while aboard) and a hand-over's new character's camera, both made earlier in that frame, are not overwritten by the ride's
view for a frame, as the first build did.

#### Test hooks

* `BF_TEST_VEHICLE_ENTER=<s>[,<placement>][;<s>[,<placement>]...]`: at that sim time the player gets into the
  hummer of that placement name (`fv_hummer_0`, hashed, or `h_` and eight hex digits; without one, the
  hummer nearest the body across the ground from its hull), from wherever the body stands: the prompt's reach is the
  press's, not the hook's. Each entry fires once. A placement that isn't on the map, or a map with no hummer, prints "no usable hummer ... on this
  map: nothing" and changes nothing (checked: `BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_99` on sdm_e10, `=1.0` on e34); a hummer with no ground at either door is refused as the prompt
  doesn't offer it ("no clear ground at either door to come out on", under `BF_VEHICLE_LOG`); an entry that doesn't read is skipped with a warning.
* `BF_TEST_VEHICLE_LEAVE=<s>[;<s>...]`: presses A at those times (under `BF_VEHICLE_LOG` one with no ride running says "the player isn't in a vehicle:
  nothing", and one during a cutscene "A pressed during a cutscene: nothing"). `BF_TEST_VB=36,<s>` is the same press by its button.
* `BF_VEHICLE_LOG=1`: once the arena is up and the clock has run, each hummer on the map (its name, place, facing,
  hull and what each side's exit is: the first spot `ground_at` accepts, or "blocked"); at each ride's start the
  vehicle, the body and where it parks, its health and weapon, the view's turn and the room the wall test
  leaves; the view's first frame (eye, look, pivot, boom, field of view); at its end how it ended, where the body
  came out and how many spots were tried on each side, health and weapon again; each refusal (a getting
  in or an A); an A or a hook's leave pressed under a cutscene ("A pressed during a cutscene: nothing"); and, once as it comes into
  reach, a hummer the body is within reach of that the prompt leaves out for want of ground at either door ("is in reach but the
  prompt leaves it out").
* Used with them: `BF_TEST_GOTO`, `BF_TEST_USE=<s>,<hold>` (the prompt's hold), `BF_TEST_RSTICK` and `BF_TEST_MOUSE` (the camera's
  swing: [turrets.md](turrets.md), Turrets 3), `BF_TEST_MOVE_OBJECT` (to put a hummer by a wall or another hummer:
  [maps/moving-objects.md](../maps/moving-objects.md)), `BF_TEST_HIT`, `BF_TEST_DIE`, `BF_TEST_COMMAND` (the squad menu).

#### Verified

Recipes (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_CAPTURE` runs, the frames looked at) of the final build, which is main's e68eb75 (#187
and #109 in) with this branch merged in; "main's build" below is `bf_main/bf_play_e68eb75.exe`. Every number is from that build's logs.
* **The prompt's range** (sdm_e10, the hummer `fv_hummer_0` at (47.6, 16.9, -31.5) turned 85.4 degrees; `BF_TEST_GOTO=47.2,<z>,47.2,-29.7
  BF_TEST_GO_AT=100`, the body standing 2.0 / 3.0 / 5.0 m from the hull's near face, z = -27.8 / -26.8 / -24.8): at 2.0 m "Hold [X] to drive the hummer."
  shows with the ring on the hull; at 3.0 and 5.0 m neither does. The unit test `the_prompt_shows_at_two_metres_and_not_at_five` has
  2.0 and 2.5 m in, 3.0 out, 3.0 in once kept (x 0.7) and 3.6 out, a floor 3 m up out, and a turned hummer's.
* **Enter by the hold and leave by A** (`BF_TEST_GOTO=47.2,-27.8,47.2,-29.7 BF_TEST_GO_AT=100 BF_TEST_USE=1.0,0.6
  BF_TEST_RSTICK="2.5,1,0,1.0" BF_TEST_VB=36,5.0`, 120 frames): the hold completes and the ride starts at t 1.33 (the
  body parked at (47.19, 16.94, -27.80), 2.02 m from the hull, hidden, the view cut on the hummer from 45 degrees off straight behind it: the log's "view yaw 40.4 (the hummer's front is 85.4)"), the camera is
  the hummer's, "[A] to get out." shows, the right stick's second of full push right (`BF_TEST_RSTICK="2.5,1,0,1.0"`, 2 rad) swings the view round to the grille
  and headlights, and the A (`BF_TEST_VB=36,5.0`) at t 5.13 sets the body down on the driver's side at (46.99, 16.94, -29.14) facing 175.4 degrees after one spot (the
  log's "1 spots tried on the driver's side, 0 on the passenger's"), health 115.0 of 115.0 and weapon 0 as before; the picture
  cuts back looking at the door with the prompt on again. (The first frame aboard still draws the prompt's text and a big ring from
  the frame before, since the prompt is made in `Update` before the ride starts; the ring fades over a few frames.)
* **By the hooks** (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, with `BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100`): the same in and out at t 1.00 and 3.00;
  two runs of it give identical frames (75 pictures, 0 differ: the ride is deterministic, #240).
* **A blocked side** (sdm_e10 `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,47.6,-37.5 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, the hummer by the
  hangar's structure): the leave tries the driver's ten spots and the passenger's first ("10 spots tried on the driver's side, 1 on the passenger's"), and
  the body comes out at (47.38, 16.88, -39.96) facing -4.6 degrees. On mp8 (`BF_TEST_MOVE_OBJECT=fv_hummer_1,0,-29.25,-0.38,109.2` beside
  `fv_hummer_0`, which is entered with `BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0`) the same: the driver's side blocked by the other hummer, the body out on
  the passenger's side at (-26.16, 18.92, -5.97) facing -32.8 degrees, the view started on the turn with room (yaw 102.2 against the front's 57.2).
* **A hummer with no ground at either door is not offered, and not entered** (the review's):
  * e16's `fv_hummer_5` (-187.56, 14.42, 98.0): the survey says both exits are blocked; `BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_5` prints "getting into fv_hummer_5 by BF_TEST_VEHICLE_ENTER refused: no clear
    ground at either door to come out on", and an A at 3.0 and the leave hook at 5.0 find no ride ("the player isn't in a vehicle: nothing"). Nobody can reach it for the prompt: the
    level puts it under the hilltop (the on-foot camera over it is at y 19.7 to 21.8 against its door at about 15.6), a walk at it from z 92.9 to 98 never has it in reach, and
    no "in reach" line is logged. So the prompt's own refusal was made visible with the map editor (#187), which lifts a hummer: sdm_e10 `--edit`,
    `BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,moveto,47.6,-31.5,<lift>" BF_TEST_PLAY=2.0,start BF_TEST_GOTO=47.2,-27.8,47.2,-29.7 BF_TEST_GO_AT=100 BF_TEST_USE=3.0,0.6
    BF_TEST_VEHICLE_ENTER=5.0`, 90 frames. Lifted 1.5 m (the drop to the floor is beyond `LEVEL_WITH`, so no spot has ground, and the door's point is
    still within `HEIGHT` of the body's hips): the hummer floats over the body in the frames at 45, 60, 75 and 89 with no prompt and no ring, the log says "fv_hummer_0 is in reach but the
    prompt leaves it out: no clear ground at either door to come out on" at t 2.13, the hold at 3.0 does nothing and the hook at 5.0 is refused with the same words. Lifted 0.5 m
    the prompt and ring show (frame 45), the hold gets in at t 3.40 and the hook at 5.0 says "a ride runs already".
* **The ends** (sdm_e10 `BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0` plus): `BF_TEST_HIT=2.0,2.4
  BF_TEST_HIT_ANY=1 BF_TEST_HIT_NEAR=47.6,-31.5` destroys the hummer at t 2.40 and the body comes out on the driver's side as for A, the destroyed hummer left
  standing (until #559: it is swapped for its wreck now) and no prompt for it after; `BF_TEST_DIE=2.0` ends the ride at t 2.00 with the body dead where it was parked;
  on m08_b (`BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_COMMAND=2.0:flint`) a hand-over to Flint through the
  menu ends the ride at t 2.67 ("the controlled character is another"), the camera on Flint, Tex left parked (the log's health 90 of 90 is Flint's, the
  controlled character's now). With
  `"BF_TEST_COMMAND=2.0:hawk:0.4;3.0:stand"` the menu opens at t 2.20 and Stand Ground is given at 3.07 with the ride still running and the view still the hummer's.
  Opening the map editor aboard (`--test`, `BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_EDIT=2.0`) ends the ride the same way at t 2.13 (the editor takes the characters out of the world, so the
  controlled one is another): the editor never has a ride to move a hummer from under.
* **The camera aboard** (the review's): `BF_TEST_COMMAND="2.0:flint:0.4;3.0:move;5.0:accept"` on m08_b aboard `fv_hummer_0` (`BF_TEST_RSTICK="3.2,1,0,1.2"` swings the view on after the cursor opens):
  the Move To cursor's centre ray reads the ride's view: its point is (63.5, 23.6, 152.2), on the hummer's roof (hull top 21.22 + 2.27) under the ride's eye 9 m back and 4 m up
  at (69.9, 25.4, 158.6), where the same menu on foot gives (61.5, 23.0, 152.5), on the hull's near side, seen level from the body's eye; with the view swung first (`BF_TEST_RSTICK="1.2,1,0,0.7"`) the cursor
  takes another world point (678 at (66.0, 21.7, 156.0), where the unswung ride's takes 672). Accepting it orders Flint there and does not also get Tex out (the cursor's A is let go before the
  game's buttons read it, play_squad_menu.rs `menu_input`). The "[A] to get out." line is hidden while the cursor and the menu are up (frames 48 to 70 of the run have the cursor's own
  "Look to select position / accept / cancel" rows alone; the first build overprinted them) and back at frame 90. A full look-up
  (`BF_TEST_RSTICK="1.5,0,1,2.0"`, up positive, 75 frames) holds the pitch at its limit, +0.05 rad, and the hummer stays in the picture (the first build's +0.35 put the eye under the floor and the hull
  filled the frame).
* **A cutscene** (m08_b, `BF_SCRIPT=m08_b_boss_cam,2.5 BF_SCRIPT_LOG=1 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VB=36,3.6 BF_TEST_VEHICLE_LEAVE=4.0`, 100 frames): the script's letterbox comes
  in from 2.53; "[A] to get out." fades with it (faint in frame 40, gone by frame 50) and the A at 3.73 and the leave hook at 4.00 do nothing: "A pressed during a cutscene: nothing (the player
  stays in)" twice, no leaving line. The body is drawn while a cutscene's camera is the picture: `BF_SCRIPT_CAM=2.0,58.96,23.2,148.4,180,-14` over the same ride shows Tex standing where he was
  parked, by a tree, hidden in the ride's own view before.
* **The exit spot and a crowd** (the tester's: a body on the spot shoved the leaver 0.45 m; m08_b, `--test`, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,68.01,154.58` so that the hummer's first driver's-side spot is (66.01, 155.99),
  `BF_TEST_NPC="0.5,hawk,friend,frozen,66.0,156.0,23"`, `BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VEHICLE_LEAVE=1.8`): with no one there the body comes out on the first spot, (66.01, 21.20, 155.99); with Hawk on it, on the
  seventh, (66.86, 21.20, 156.84), 1.2 m from him, "7 spots tried on the driver's side"; in the frames Hawk stands behind Tex, not under him. (Two unit tests: `a_crowded_spot_is_passed_over`,
  `a_spot_is_crowded_by_a_near_body_on_its_floor`.)
* **The turrets' AI** (m08_b, the hostile turret `h_efc41fc0` 11.6 m from the body, `BF_TURRET_LOG=1 BF_TEST_GOTO=135,127.8,135,127.8 BF_TEST_GO_AT=100`): on foot it logs "takes tex as its target, 11.6 m away" at t 4.00 and four lines
  about its rays to him; with `BF_TEST_VEHICLE_ENTER=2.0,fv_hummer_2` it logs none of either to 6 s and goes on testing its rays to the squad: the parked body is out of its pick.
* **The map editor** (#187's check of sdm_e10's hummer, which the first build of this ticket would have broken: `Usables::has` would have called the hummer "a console or a panel (its use point)" and refused to move it):
  `--edit`, `BF_MAP=sdm_e10 BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,moveto,57.6,-31.5" BF_TEST_PLAY=2.0,start BF_TEST_GOTO=57.6,-22,57.6,-40`, 100 frames, main's build against this one: "Moved h_f624d98a (level object 131, h_e48c8f5d): 57.60, 16.87,
  -31.50" in both, and the 100 pictures differ in 58 (frames 42 to 99), by 7,200 to 11,600 pixels each, all of it the prompt's text row and the ring on the hull (the difference image, `capture_diff.py frames ... --save`: nothing else): Tex runs into the moved hummer and is held at the
  same place in both, and the world, the editor's panels and the collision are pixel for pixel main's. With a ride added (`BF_TEST_VEHICLE_ENTER=4.0 BF_TEST_VEHICLE_LEAVE=5.0`) the log has the body parked at (57.14, 16.88, -29.41), held by the moved hummer
  (#187's own run read z -29.36 to -29.38 of the same stop: the two builds' pictures are the same). So a moved hummer's prompt, ring and exit go with it (`Vehicle::place`); a deleted one (`delete`, then F5) has none and
  an undone deletion has them again (`BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,delete;4.0,undo" BF_TEST_PLAY="2.0,start;5.5,start" BF_TEST_EDIT=3.5`: the frames at play have no hummer and no prompt, then both).
* **The turret take-over is unchanged**: `capture_diff.py frames` of main's build against this one, three recipes with the same hooks: m03_b (`BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3 BF_TEST_RT=3.0,1.0,1.5`), 70 pictures, 0 differ; e05 with Hawk's own bypass
  (`BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2 BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6 BF_TEST_VB=36,13.5`),
  225 pictures, 0 differ; m09_b with Tex's self-destruct (`BF_TEST_TURRET_TAKE=2.0,h_19d7e8fa BF_TEST_VB=10,4.0`), 100 pictures, 0 differ.
* **No change on maps without a hummer**, against main's build: e34 (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures), the tutorial
  (`BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_TEST_HEALTH=5000`, 90) and sdm_e34 (the start, 75): 0 differ in each. On sdm_e10 with the body at 10 m,
  far from the hummer (`BF_TEST_GOTO=47.2,10,47.2,10 BF_TEST_GO_AT=100`, 60 pictures): 0 differ. So a run that keeps out of a hummer's reach is unchanged. Near one the pictures
  differ by the prompt's text row and the ring and nothing else (the editor run above; the 2 m recipe of the first build against its baseline was 24 pictures, every one, by about 7,300 pixels).
* **The schedules**: `BF_SCHEDULE_DUMP=1` ([testtools/captures.md](../testtools/captures.md)) on e34 for both builds: every system line of main's build (its schedules and their systems' places) is in the new build's, which has three more, `VehicleUpdate`'s
  (`control`, `place_view`, `hud_line`): the ride's systems have a schedule of their own after the cash popups' (`CashUpdate`) so that no other schedule's order moves, as the pictures above show.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 152 passed (1 ignored) and `bf_play` 942 (1 ignored), 16 of them the hummer's
  (the prompt's range, the ring, the exit spots' order and their sides, a crowded spot passed over, a turned hummer's, a blocked side handing over, the sticks' swing, the ends' order, the hooks' parsing).

#### Guessed, not done, found

* **Guessed**: the driver's side (left); every number in "What is the demo's own"; that a hidden body is out of what anyone sees (the ticket's choice; the AI's memory of it is the brain's); the camera; which end is the front (read from the demo's own frames, above).
* **Not done**: (the hummer is driven since Vehicles 3, [below](#vehicles-3-drive-the-hummer-555): made movable at its first drive, not at a map's load, [maps/moving-objects.md](../maps/moving-objects.md))
  `BF_TEST_SELECT` is cut aboard (the keys 1-4, the menu's own, work); a refused A has a log line and no message
  or sound; the crosshair is off aboard and nothing replaces it (its centre ray and the Move To cursor read the ride's view, a frame behind); enemies that knew the
  body keep it as a contact for 15 s (above); nothing sounds for the door; no sound for the engine; the radar turns with the body, not the view; a hummer pushed against a wall at its back still
  gets the minimal boom the wall test leaves (a placeholder camera in a tight spot: Vehicles 4's).
* **Found**: e16's `fv_hummer_5` is under the hilltop (the level places it so), so both of its sides are blocked and it can't be reached on foot: nothing to do with the ride.
  `BF_TEST_GOTO`'s autopilot overrides the camera's yaw every frame (`player.cam_yaw`), so a run that wants a particular on-foot view has to use the free camera (`BF_TEST_FREECAM`, which didn't engage on sdm_e10 in this ticket's trials: not looked into) or `BF_VIEW_AT`.
  The test tools' hooks (`BF_TEST_NPC`, `BF_TEST_EDIT` ...) run only under `--test` or `--edit`; a plain `BF_MAP` run ignores them without a word.

### Vehicles 3: drive the hummer (#555)

**The handling is the demo's own, invented.** The game drives nothing (below), so every number here but the game's
gravity, its steepest floor and the model's measurements is made up, the ticket's suggestions where it gives one, and each is a named const in `src/bin/play_driving.rs` whose
comment says "invented". The product owner judges how it feels.

`src/bin/play_driving.rs` is the whole of it (`plugin`: `drive` and `pose_wheels`, chained in the ride's schedule
`VehicleUpdate` after `control` and before `place_view`). It reaches the rest through small edits:
`play_vehicles.rs` (`Vehicle::rig`, the wheels and axles measured with the hull; `VehicleControl::riding`;
`Vehicle::rolling`, a hummer still rolling isn't got into; `ride_along`, the parked body carried beside the hummer;
`Vehicle::fallen`, a hummer under the world's floor is gone; `place_view` turns the view with the hummer),
`play_usables.rs` (`in_front`: no prompt on a rolling hummer), `play_turret_gun.rs` (`Pad::drive`: the left stick
through the pad's dead zone, the triggers), `play_moving.rs` (`move_placed`, shared with `BF_TEST_MOVE_OBJECT`: the
collision, the model and the scenery record put where the hummer is), `play_ragdoll.rs` (`closest_on_triangle`,
shared), `arena.rs` (`Arena::faces_near_except`, which leaves given objects' own faces out, the hummer's and its
cargo's; `Arena::objects_within`, what stands inside a box; `Face` gains the blocker flag and the world material),
`play.rs` (the plugin; `end_play` forgets the map's driven hummers). Read from default.xbe (rows in the [code
map](../code-map/README.md)): characters-and-motion.md's `FUN_0012cd10` (gravity) and `0x30c440` (the 65-degree
floor), other.md's `FUN_001590a0` (no type-2 object moves) and `FUN_001f29c0` / `FUN_001f3400` (the stick's dead
zone), levels-and-triggers.md's `0x18f27d` (the mass attribute) and `FUN_00157c40` (the world's floor, with
constants.md's `0x3a5524`); and from `todo/vehicles-research/leads.md`.

#### What the real game does

Nothing like it. No object is driven: default.xbe has no throttle, steering, wheel or suspension code, and the
hummer (`fv_hummer`, h_f624d98a) is a type-2 game object that FUN_001590a0 never puts on the world's list of moving
objects (leads.md §0, §2.1). Its mass is every object's default, 1 (`mass`, h_1a19ff7a, 0x18f27d): no help. What the
game does give, and the demo takes:
* gravity, the characters' 18 m/s² (FUN_0012cd10, play.rs `GRAVITY`), so the hummer falls in the world it shares;
* the steepest ground a character stands on, 65 degrees (0x30c440, arena.rs `FLOOR_NORMAL`), as the steepest a wheel
  rolls on (`WHEEL_FLOOR`): a steeper face is a wall that the body meets;
* the world's floor: under -500 m (0x3a5524) a game object's update refuses it (FUN_00157c40 at 0x157c61, "out of the
  world"), as `OUT_OF_WORLD`, under which a hummer is driven no more;
* the hummer's model, measured: its four wheels' axles and tyres from its `fv_tire` (h_02c44494) and `fv_wheel`
  (h_084f67f9) geosets (`Rig::of`: the tyre vertices split into four about their box's middle; the axle across and
  along the middle of its tyre, up the middle of its rim), its body from its collision's box (`Hull`), and the body's
  underside from its chassis's lowest geoset (h_f1101e8c, y 0.43: `BODY_FLOOR` 0.45). sdm_e10's `fv_hummer_0`
  measures FL (-1.449, 0.572, -2.146), FR (1.464, 0.572, -2.145), RL (-1.447, 0.572, 2.004), RR (1.477, 0.572,
  2.006) in its frame (front -z, #554), a 4.15 m wheelbase and a 2.9 m track; the tyre is modelled flattened under
  the axle, so the axle's height over its lowest vertex (0.571) is what the springs hold it up by, and the tyre's
  half-length (0.641) is what it rolls by.

#### The model

A raycast vehicle on one rigid body (`Car`), the demo's own; its body contacts are the ragdoll's (play_ragdoll.rs),
the house style. Each frame is cut into equal substeps of at most 1/120 s (`MAX_STEP`: 8 to a capture's frame), and
each substep is, in order:
1. **The steering** (`full_lock`, `wheel_steer`): the front wheels turn at `STEER_RATE` toward the stick's share of
   full lock, which is the angle that turns the hummer's origin round a `TURN_CIRCLE` circle (36.3 degrees on
   sdm_e10's hummer), all of it up to `STEER_FULL` and divided by 1 + (speed - 3) / 6 past it (`lock_share`: a third
   of it at 15 m/s), so a turn at speed stays within the tyres' grip; each wheel by Ackermann's geometry, square to
   the line from one turning centre on the rear axle's line, so neither scrubs.
2. **The wheels' contacts and loads** (`wheel_contact`, `ground_ray`): a ray each down the hummer's up from its
   travel's top, against the faces round it, past the level's blockers (only characters meet those) and any face
   steeper than `WHEEL_FLOOR` to the hummer's up. On the ground, a spring and a damper push along the ground's normal:
   the spring's free length (`rest_length`, 0.378 m below the travel's top) has a quarter of the hummer's weight sag
   it to the model's place, so on flat ground the hummer stands at its model's height; `BUMP` 0.2 m up from there
   and `DROOP` 0.25 m down; past the top a stop 12 times as stiff (`BUMP_STOP`). Off the ground the wheel drops to
   its travel's end at `DROP_SPEED`. Measured before gravity is added, so the dampers don't take gravity's
   increment for a fall.
3. **Gravity** (18 m/s²), then **the springs' pushes**.
4. **The tyres** (`Car::tyres`): sequential impulses, gone over `TYRE_ITERATIONS` = 4 times with each wheel's
   sums kept and clamped (a single pass let the asymmetric layout drift 1.46 m sideways over 130 m; now 1.5 mm):
   across its heading each wheel's sliding is taken away, along it the pedal's push (`pedal`), the two held
   together within `GRIP` x its load (a friction circle). After gravity, so a held hummer doesn't creep down a
   slope by a substep's fall each substep. The brakes' force is shared by the wheels' loads, as a real car's brakes
   are balanced front to back: shared equally, the wheels a descent and the braking unload couldn't carry their
   share, and a full brake down a 30 degree slope slowed the hummer at 4.2 m/s², not the 6.6 its grip holds.
5. **The move**, then **the body's contacts** (`find_contacts`, `solve_contact`): 236 balls of `POINT_RADIUS`
   0.3 m at most 0.5 m apart over the hull's box from `BODY_FLOOR` up, pushed out of the faces round it (the
   blockers too, as a character meets them; never the hummer's own collision, nor its cargo's) by moving the body,
   `ITERATIONS` = 2 times; the velocities taken from the move, then the contacts' bounce (`RESTITUTION` 0.1) and
   friction (`BODY_FRICTION` 0.3). Each push out is held to what the ball came into the face this substep and
   `PUSH_SPEED` (1 m/s) more (`find_contacts`), so an overlap the hummer was in already (put into one, or one moved
   into it) is let go of slowly and launches nothing: the body leaves one at up to about twice that (1.85 m/s in
   `an_overlap_pushes_it_out_slowly`), as the contacts' velocities are taken away at the balls that pushed.
6. **Rest** (`settle`): with nothing pushed, slower than 0.05 m/s and turning slower than 0.05 rad/s for 0.5 s, the
   hummer sleeps and isn't stepped (no creep, no jitter, no cost); any push of a control wakes it.
7. **Moved by another, and the world's floor** (`drive`): a hummer that the map editor or a hook has moved since it
   last moved itself (`Arena::moving_place` against the place it last wrote, `Car::written`), asleep or rolling, is
   taken up from there, still, so their move stands (the first build put a rolling hummer back where it had been). Its
   speed is held to `MAX_SPEED` (66 m/s, the most its contacts hold: a ball's window, `POINT_RADIUS` + `DEEP`, in a
   substep), which bounds the faces gathered round it; under `OUT_OF_WORLD` (-500 m, the game's) it is driven no more
   and a ride in it ends (`Vehicle::fallen`: "the hummer has left the world", the body staying where it was last put).
   A hummer whose collision can't be made to move (`Arena::movable` refuses it) isn't driven at all (a warning, "can't
   be driven"), as its model alone would drive off its collision.

The pedals (`pedal`, `engine`, `governor`), with `slope` the pull of the ground's slope along the hummer's front
(`Car::slope`: the game's 18 m/s² by the slope, along its heading, of the plane of its wheels' ground normals):
* the throttle pulls toward its share of `TOP_SPEED`: `LAUNCH` 9 m/s² from a start, `POWER` / speed beyond (32
  W/kg), both times the pedal, faded out over the last `TAPER` (1 m/s) so it reaches the speed and holds it; past
  the pedal's speed the engine brakes (`COAST`), faded in over the same, and down a slope the governor brakes the
  slope's pull away as much as the speed is over (all of it from `TAPER` over), so a descent with the throttle held
  stays within `TAPER` of the pedal's speed;
* the brake, going forward, brakes at `BRAKE` (7.5 m/s²) times the pedal, plus the pedal's share of the slope's
  pull down a slope (none up one), so a full press slows the hummer at `BRAKE` on any slope its tyres hold and stops
  it on any it climbs; at a stop (under `HOLD_SPEED`, 0.3 m/s) or going backward it pulls backward to
  `REVERSE_SPEED` (5 m/s) at `REVERSE_LAUNCH` (8.5 m/s²), but at a stop facing down a slope steeper than reverse
  climbs (28.2 degrees at a full press: 18 sin 28.2 = 8.5) it holds the hummer instead (reversing, it would only roll on
  down, and the brakes and the pull would take turns at the stop). So braked to a stop facing down a slope of 16 to 28
  degrees with the brake held, it now backs up it, as on the flat (the first build held it there); let go, it holds.
  `POWER` caps the pull past 3.8 m/s (32 / 8.5), so up a steep slope reverse tops out below `REVERSE_SPEED`
  (4.3 m/s up mp8's 16.3 degree ramp, 7.6 m/s^2 of slope at 25 degrees leaves 0.9 m/s^2 of net pull);
* the throttle going backward brakes the same way, unless it can't climb the slope it is on (its pull at a start,
  `start_pull`, less than the slope's against it: past 30 degrees at a full press): then it pulls, and the hummer
  slides back down the slope it can't climb (the first build held it there, perched, under the throttle);
* nothing pressed, the hummer rolls to a stop at `COAST` (2.5 m/s²; past `TOP_SPEED` down a slope the governor
  too) and under `HOLD_SPEED` the brakes hold it;
* with nobody driving (the player has got out, a hand-over, the map editor), the handbrake holds every wheel
  (`Pedal::Hold`, each wheel's roll taken away within its grip): a hummer left at speed skids to a stop at about
  the grip's 18 m/s² (12.7 m/s to a stop in 0.6 s).

**The numbers** (all invented but gravity, the floor and the model's):

| | Value | Why |
|---|---|---|
| `MASS` | 2,500 kg | about a real Humvee's 2.4 t; the data's is 1 |
| `COM_UP` | 0.9 m over the ground | the ticket's "low": the 2.9 m track tips it only past about 58 degrees of side slope |
| `SPRING_HZ`, `DAMPING_RATIO` | 1.6 Hz, 0.45 | a soft truck's: 63,165 N/m and 5,655 N s/m a wheel |
| `BUMP`, `DROOP`, `BUMP_STOP` | 0.2 m, 0.25 m, x12 | |
| `GRIP` | 1.0 x the load | dry ground; the ground's material (logged) isn't used yet |
| `TOP_SPEED`, `REVERSE_SPEED` | 15 m/s (54 km/h), 5 m/s | the ticket's |
| `LAUNCH`, `POWER`, `TAPER` | 9 m/s², 32 W/kg, 1 m/s | 0 to 15 m/s in about 4 s (the ticket's); 9 m/s² climbs 30 degrees against 18 m/s² (18 sin 30 = 9) |
| `REVERSE_LAUNCH` | 8.5 m/s² | a guess (#636): the data has no engine value; 5 (16 degrees) left mp8's `fv_hummer_2` stuck at its ramp's foot, so it climbs 28.2 degrees at a full press (the ticket's about 25 with a margin: 7.8, 25.7 degrees, only crawled up a 25 degree slope at 1 m/s) |
| `BRAKE` | 7.5 m/s² | 15 m/s to a stop in 2 s and 15 m (the ticket's "about 2 s") |
| `COAST` | 2.5 m/s² | 15 m/s to a stop in 6 s and 45 m |
| `HOLD_SPEED` | 0.3 m/s | also the speed under which a left hummer is offered and can be got into again |
| `TURN_CIRCLE` | 12 m | the ticket's |
| `STEER_RATE`, `STEER_FULL`, `STEER_FADE` | 2 rad/s, 3 m/s, 6 m/s | |
| `POINT_RADIUS`, `POINT_SPACING` | 0.3 m, 0.5 m | an edge can come 0.13 m into the box between two balls |
| `BODY_FRICTION`, `RESTITUTION` | 0.3, 0.1 | |
| `MAX_STEP`, `ITERATIONS`, `TYRE_ITERATIONS` | 1/120 s, 2, 4 | the solver's |
| `DEEP`, `EDGE_SLACK`, `FACE_MARGIN` | 0.25 m, 0.02 m, 0.5 m | how deep behind a face a ball is still pushed out, how far off its edge, how far round the hummer the faces are gathered |
| `MAX_SPEED` | 66 m/s | the most the contacts hold: (`POINT_RADIUS` + `DEEP`) / `MAX_STEP`; only a long fall reaches it |
| `PUSH_SPEED` | 1 m/s | an overlap the hummer didn't drive into is let go of this slowly (the body at up to 1.85 m/s) |
| `CARGO_SLACK` | 0.1 m | what stands within the hull's box this much wider at the first drive is cargo |
| `WHEEL_SLACK`, `DROP_SPEED`, `FREE_SPIN_DECAY` | 0.06 m, 3 m/s, 2 a second | the drawn wheels: their parts' box, a wheel off the ground dropping and losing its spin |
| `SLEEP_SPEED`, `SLEEP_SPIN`, `SLEEP_TIME` | 0.05 m/s, 0.05 rad/s, 0.5 s | |
| `OUT_OF_WORLD` | -500 m | **the game's** (FUN_00157c40), not invented |

**What they give** (the unit tests, on flat ideal ground; the in-game runs below agree): 0 to 13.5 m/s (90%) in 3.07
s and to 14.85 m/s (99%) in 4.13 s, then 15.000 m/s held, 1.5 mm off its line over 129.6 m; let go from 15 m/s it
rolls 44.9 m in 5.93 s; braked from 15 m/s it stops in 14.9 m and 2.07 s, and a brake held on past the stop
reverses, to 5.00 m/s; full lock turns a circle 12.00 m across at 2.25 m/s (the body rolling 0.28 degrees), 15.5 m at
4.5 m/s, 25.6 m at 9 m/s and 39.0 m at 15 m/s (12.1 degrees of lock, 3.05 degrees of roll); it climbs a 25 degree
slope at full throttle at 4.21 m/s and a 30 degree one at 3.56, and not a 35 degree one (18 sin 35 = 10.3 m/s² is
more than the launch's 9: it slides back); at rest on flat ground it stands at its model's height (each axle 0.199 to
0.201 m below its travel's top, the model's 0.2). On slopes: down a 30 degree one at 15.8 m/s a full brake stops it in
2.47 s and holds it (0.0000 m in 3 s after); down a 20 degree one from 15 m/s it runs at 15.71 m/s with the throttle
held and 15.59 let go (the governor; the slope's pull, 6.2 m/s², is more than `COAST`); an overlap it was put into is
left at 1.85 m/s.

**What it meets.** The body stops at whatever a character meets (walls, rocks, the level's blockers, placed
objects) but its own collision. Crates and barrels are type-2 objects as the hummer is, static in the game: it
stops at them as at a wall (the ticket's "stops or pushes per a chosen rule": it stops; breaking them is Vehicles
5's). Characters are not stopped or hit (Vehicles 5): the hummer's own collision moves with it (`Arena::movable`,
made at its first drive, and `Arena::move_object` each frame it moves), so a character in its way is pushed out of
it as #553's sliding hummer pushes one ([maps/moving-objects.md](../maps/moving-objects.md)). A destroyed, broken or
removed hummer is driven no more and stays where it is (a destroyed one is swapped for its wreck, Vehicles 7, [below](#vehicles-7-a-hummers-damage-and-death-559)).

**Cargo** (`Car::board`, `Arena::objects_within`). Three hummers have something in the bed: sdm_m03's `fv_hummer_0` a
barrel (h_f865b599), mp8's `fv_hummer_0` two red fuel cans and its `fv_hummer_2` one (type h_e995bc09). The body's
balls met them from inside, and the first build flung those hummers on the first push of the throttle (53 contacts,
0.6 to 13.6 m/s in a frame, 9.6 m up). At a hummer's first drive, every object whose own collision stands wholly
inside its hull's box (`CARGO_SLACK` 0.1 m wider) is left out of its contacts and its wheels' rays, and each level
object among them that isn't broken and can be made movable is carried: put each frame where it stood in the hummer
(its collision, model and scenery record, `move_placed`), so the barrel and the cans ride in the bed. One broken or
taken out is let go of (its remains, which the arena keeps where it broke, stay left out), and one the map editor or
a hook moves is let go of too, and met again where it was put. What the map editor put down in the bed (a scenery
piece, a turret or a stand: [editor.md](../editor.md) "The selection") is left out of its contacts and isn't carried:
it stays where it stands, with its collision. The arena numbers it past the level's objects, and its model, listing
and record are the editor's, which the drive doesn't move: carried, its collision alone rode away (#622's and
#623's review: a piece nudged into sdm_m03's bed was left drawn and walked through, its collision in the hummer).
**The demo's own** (the game moves no object): a pickup in the bed isn't carried, and a crate beside the hummer
isn't cargo (it stops it, above).

**The drawn wheels** (`pose_wheels`): at a hummer's first drive each drawn part of its model whose every vertex is in a
tyre's box (`WHEEL_SLACK` 0.06 m wider: the tyres, the rims and the inner discs behind them, three parts on sdm_e10's
hummer, the log's "its drawn wheels cut from 3 of its model's parts") is hidden and cut into four, a wheel each (a
triangle the wheel its middle is in), each under a node of its own at its axle; each frame the node is put where the
suspension has the axle, turned by its steer and spun by its roll (`Car::wheel_pose`). The axles' part (the geoset
h_fb371286, `FV_AXLE`: hubs and shafts across between each pair of wheels, x -1.17..1.17, y 0.24..0.94; "its axles from
1") is cut the same into four half-axles, a wheel's side of its pair each (`Rig::half_axle_of`), each on a node that
pivots on the hummer's middle line (`Car::axle_pose`) so its outer end follows its wheel up and down; what lies
between the two pairs (a shaft along the middle) stays where it was.

**When.** Nothing happens to a hummer until it is first driven: it is made movable and its wheels cut then. So a map
only looked at, or a ride only got in and out of, is pixel for pixel as it was (Verified).

**The controls** (`controls`, `Pad::drive`): the throttle is the pad's right trigger, W or `BF_TEST_DRIVE` over 0 (the
largest of them); the brake (at a stop, reverse) the left trigger, S or the hook under 0; the steering the left
stick across (through the pad's tracked dead zone, FUN_001f29c0 / FUN_001f3400, as the turret's sticks), D minus A
and the hook's, summed and held to -1..1. Nothing is read under a cutscene or while the Squad Command menu is up
(the hummer is still driven then, with nothing pressed: it rolls to a stop and holds). A (Space) gets out (#554):
the handbrake then holds it. The view swings round it as before (#554's right stick and mouse) and turns with it:
`place_view` adds the hummer's turn since the last frame to the view's, so a turning hummer keeps the swing from its
front (the pitch isn't followed; the camera is Vehicles 4's).

#### The body rides along

The body stays parked while it rides (Vehicles 2: hidden, its controls off), but where it is matters: the squad
follows it, the triggers and the radar have it, and a hand-over leaves it there. So each frame the hummer has moved
(driven, or by the map editor) `ride_along` (play_vehicles.rs) puts it beside the hummer where it stood when it got
in (`Session::beside`, in the hummer's frame; the door's exit spot for a body the hook put in from out of the
prompt's reach), on the floor there (`ground_at`, as an exit spot's) and facing as it did to the hummer; where that
has no ground, on the spot it would come out on (`Vehicle::exit`); where neither has, it stays where it was last put.
It is put down as an exit sets it down (`testtools::teleport`). **The demo's own.** #555's check found the first
build left the body where it got in: switching to Flint while driving left Tex 19 m behind the hummer, and switching
back put him there. A hummer that isn't moved leaves the body where it parked (#554's rides, pixel for pixel).

#### Test hooks

* `BF_TEST_DRIVE=<s>,<throttle>,<steer>[;<s>,<throttle>,<steer>...]`: from each time on (the controlled character's
  clock; in time order, each until the next, the last for good) pushes `throttle` -1..1 (over 0 the throttle, under
  0 the brake, which at a stop reverses) and `steer` -1..1 (right positive, as the stick); `<s>,0,0` lets go. It needs a
  ride (`BF_TEST_VEHICLE_ENTER`). The pad and the keys push with it, and `BF_TEST_LSTICK` and `BF_TEST_RT` (Turrets 3's)
  are the stick and the right trigger aboard.
* `BF_VEHICLE_LOG=1` (#554's) logs, besides the ride: the hummer's layout at its first drive ("is driven": its mass, centre
  of mass, wheels, wheelbase, full lock, springs, dampers and body balls), its cargo ("has N objects inside it [..]:
  carries K (object at its place in the hummer, ...), the rest left out of its contacts"), "its drawn wheels cut from N
  of its model's parts, its axles from M", then a line a frame while it moves: `t`, its origin, its heading (degrees,
  the player's yaw convention), its speed along its front and all of it, its turn (degrees a second), the steer, the
  pedals, each wheel (`FL`, `FR`, `RL`, `RR`) "on" with how far its spring is pressed from its free length (0.178 m at
  rest on the flat) and the ground's world material, or "off", the body's contacts and the faces gathered round it, and
  "slope S m/s^2" (`Car::slope`, its front downhill positive) with what the pedals make of it there ("pull F N", "brakes
  F N" or "hold"); and "comes to rest", "wakes", "is wrecked", "was moved by another: taken up at [..]", "lets go of
  object N: it has broken" (or "moved by another") and "is out of the world at [..]: it is driven no more". A hummer
  whose collision can't be made to move is a warning in any run ("can't be driven: its collision can't be made to move").
  #554's lines gain "getting into .. refused: the hummer is still rolling", and a ride that ends with the body left
  parked says where ("the body stays where it is parked, at [..]").
* Used with them: `BF_TEST_MOVE_OBJECT` (to put the hummer on open ground first: sdm_e10's `fv_hummer_0` is parked in a
  garage, below), `BF_TEST_VEHICLE_LEAVE`, `BF_TEST_RSTICK` (the view's swing), `BF_TEST_FREECAM` (`--test`, a top view).

#### Verified

Recipes on sdm_e10 (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_CAPTURE` at 15 fps, `BF_VEHICLE_LOG=1`,
`BF_TEST_GO_AT=100` so the body stands until it gets in, `BF_TEST_VEHICLE_ENTER=1.0`; the hummer is first driven at
1.53, the first frame the hook's push arrives), the frames looked at. Its log: "wheels at [(-1.449, 0.572, -2.146),
(1.464, 0.572, -2.145), (-1.447, 0.572, 2.004), (1.477, 0.572, 2.006)] (radius 0.571, rolling 0.641), wheelbase 4.15 m,
full lock 36.3 degrees for a 12 m circle; springs 63165 N/m (rest length 0.378 m, travel 0.2 up and 0.25 down), dampers
5655 N s/m; 236 body balls".
* **sdm_e10's hummer is parked in a garage**, nose to a 1 m partition, its back to a roller door (door h_fd12266b, one of
  e10's 8-part doors, at x 56) that opens for a character walking toward it from inside (`BF_DOOR_LOG`: "door h_fd12266b
  opens ... by h_027608c9" at t 1.60 as Tex walks from the hummer toward it; standing by the hummer he doesn't open it).
  From its place (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_DRIVE="1.5,1,0"`, 90 frames) it pulls away and meets the
  partition 1.8 m on at 5.08 m/s, stopped in a frame (0.02 m/s), and holds against it under full throttle with 7 to 8 body
  contacts, its origin within 0.01 m for 5 s. In reverse with the door shut (`"1.5,-1,0"`) it backs 4.7 m into the door
  at 4.95 m/s, stops in a frame, pivots 3.8 degrees on the corner that met it and, held at full reverse, straightens
  against the door over 3.5 s until it is flush (10 to 14 body contacts) and holds. With the door opened first (`BF_TEST_GOTO=47.2,-27.8,52,-28 BF_TEST_VEHICLE_ENTER=3.0
  BF_TEST_DRIVE="5.5,-1,0;8.5,0,0;9.5,1,-1" BF_DOOR_LOG=1`, 195 frames) it reverses out at 5.04 m/s, through the
  doorway and onto the grass to x 65, then turns away at full throttle and full left lock and meets the garage's
  outer wall at 7.4 m/s, stopped; frames 120 to 190 show it outside, on its wheels on the grass.
* **Top speed, the brakes, reverse** (on open ground: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_DRIVE="1.5,1,0;5.5,-1,0;7.6,0,0"`, 150 frames): 14.0 m/s at t 4.33, 14.70 held at
  5.13 to 5.33 (a 1.2 degree rise there: the last metre a second of pull tapers, so a slope takes a little off the top);
  braked at 5.5 from 14.15 m/s to 0.18 by 7.33 (about 12 m), then the held brake reverses (-0.71 m/s at 7.53); let go at
  7.6 it holds, and rests at 8.27.
* **Rolling to a stop** (the same start, `"1.5,0.5,0;5.0,0,0"`, 135 frames): half throttle holds 7.48 m/s (half the top
  speed); let go at 5.0 from 8.0 m/s it rolls 12.8 m to a stop by 8.13 (8² / (2 x 2.5) = 12.8), and rests at 8.53.
* **Leaving at speed** (the same start, `"1.5,1,0"` and `BF_TEST_VEHICLE_LEAVE=4.0`, 120 frames): the body comes out
  beside the driver's door at 4.00 with the hummer at 12.7 m/s; the handbrake skids it to a stop in 0.6 s and 4 m,
  turning it 1.9 degrees, and it rests at 5.40 with the prompt on it again (frame 100).
* **The turning circle** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,22.34,10,94.6 BF_TEST_GOTO=14,10,14,10
  BF_TEST_DRIVE="1.5,0.15,-1" BF_TEST_FREECAM="0.3,28,36,8,0,-89" -- --test`, 330 frames): at 2.0 to 2.4 m/s with full
  left lock (36.3 degrees) the logged origin runs round a circle 12.00 m across (a least-squares fit, centre (27.99,
  8.01), every point within 0.004 m of it); the top view's frames 30, 90, 150 and 210 show it going round.
* **The terrain and a slope** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20
  BF_TEST_DRIVE="1.5,1,0"`, 150 frames): put down at the garage floor's height it falls about 0.7 m to the field and
  lands on its springs (the most a spring is pressed, 0.389 m, 0.011 m into the stop, for a frame), accelerates over the
  field's rises to 10.7 m/s, climbs the north slope (15 to 25 degrees, y 16.2 to 18.4) at 10 to 10.8 m/s and meets the
  concrete pipe at its top at 10.2 m/s: 2.9 m/s the next frame, then a pivot of 9 degrees on the oblique face to a stop
  0.35 s after the hit, held by 1 to 3 body contacts; under full throttle against it it slides 0.2 m along it (0.5 degrees) in 5.4 s, the body's friction against
  the push's sideways part. From the side (the same with `BF_TEST_DRIVE="1.5,0.4,0"` and
  `BF_TEST_RSTICK="1.0,1,0,0.8"`, 180 frames: frames 60, 90, 110, 130 and 150, and a crop of 90 and 110) the wheels stay
  on the ground over the slope's foot, neither sunk nor floating.
* **At rest on the slope** (the same move, `BF_TEST_DRIVE="1.5,0.4,0;7.0,0,0" BF_TEST_VEHICLE_LEAVE=9.0`, 195 frames):
  let go at 7.0 at 4.8 m/s up the slope, it stops at 7.73 at (88.01, 17.34, -46.60), the springs settle for 0.6 s
  (the heading 0.1 degrees), it rests at 8.33, the player gets out at 9.00 and it stays asleep to the end (13 s): no
  line after the rest, and the frames at 140 and 190 have the hummer unmoved.
* **A barrel** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,46,-27.5,180 BF_TEST_DRIVE="1.5,0.5,0" BF_TEST_RSTICK="1.0,-1,0,0.9"`,
  90 frames: in the garage toward its two barrels h_14543a3b, 1 hp each, at (52.88, -27.75) and (53.39, -27.15)): it
  stops against them at 5.29 m/s in a frame, its front at x 52.6, with 4 body contacts, and holds; the barrels stand.
  The garage is too dark in the frames to see much.
* **Another map's hummer** (m08_b's `fv_hummer_0`, lit as outdoors: `BF_MAP=m08_b BF_TEST_GOTO=58.8,152.5,63.8,152.5
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_DRIVE="1.5,1,0.3;4.5,-1,0;6.0,0,0"`, 120 frames): the same layout read from
  its model and the wheels cut from the same 3 parts; it curves right up to 11.3 m/s, runs into a boulder's sloped face
  and rides partly up it, tilted (frame 71), backs off it under the brake to 5.5 m/s, rolls to a stop when let go and
  rests at 8.27 (frames 40, 58, 64, 71, 85, 118).

The second round (the review's and the tester's findings) on its own build, the same settings:
* **Cargo** (`BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0`, the hook's ride and `BF_TEST_DRIVE="1.5,1,0"`): sdm_m03's
  `fv_hummer_0` (120 frames) "has 1 objects inside it [339]: carries 1 (339 at [-0.23, 1.33, 1.92])", pulls away
  smoothly (0.6 to 9.8 m/s), runs up a rock face too steep for it (45 degrees at its steepest), slides back and
  settles against it, the barrel in its bed throughout (frames 25 to 119, also with a left turn from 5 s,
  `"1.5,1,0;5,1,-1"`); the first build's same run reached 19.15 m/s in the fling, with all four wheels off for 27
  frames and 10 m up. mp8's `fv_hummer_0` (cans 304 and 305) and `fv_hummer_2` (can 307), `"1.5,1,0;9,-1,0"`, 195
  frames: no jump (the tester's anomaly script: no frame moved more than 1.6 times its speed and 3 m/s over), no frame
  with every wheel off, the cans in the bed. `fv_hummer_2` runs down a 16.3 degree ramp (the log's "slope 5.06
  m/s^2") into the wall at its foot, where reverse "holds" (it climbs 16.1 degrees at most) and it stays.
* **Reverse climbs the ramp** (#636; the first build's `REVERSE_LAUNCH` 5 left it stuck at the wall): the guess is 8.5
  m/s² (28.2 degrees at a full press; the data has no engine, torque or gear value to use). mp8's `fv_hummer_2`
  (`BF_MAP=mp8 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2
  BF_TEST_DRIVE="1.5,1,0;5.9,-1,0" BF_VEHICLE_LOG=1`, 240 frames): runs down the 16.3 degree ramp, brakes to a stop
  halfway down at (39.6, 16.6) at 6.5 s, its right side on the ramp's side wall (the wall at the foot is about 2.9 m
  further on, x 42.4; the tester's run from the foot, with the throttle held, hits it at 13.2 m/s at 11.53 s and reverse
  pulls it back to -4.44 m/s), reverses back from 6.8 s (-0.65 m/s) to 4.3 m/s, climbs the ramp (y 16.6 to 18.86, x 39.5
  to 31.05, 0 jumps and no frame with every wheel off) and stops at 9.6 s at (31.1, 18.76), 0.22 m under the platform's
  level, its cargo (can 307, "carries 1") in the bed: its tail meets the platform's inner wall. `BF_T636`'s temporary
  log of every body contact at the stop (the ball in the hummer's frame, the face and whether it is a blocker; not
  kept): the 3 balls are the rear bumper's bottom row (hummer frame (1.43, 0.75, 2.67), (-1.42, 0.75, 2.67) and (0.96,
  0.75, 2.67); y 0.75 is `BODY_FLOOR` 0.45 + `POINT_RADIUS` 0.3, the lowest row, the top row being at 1.97: they touch
  first because the wall leans back from its foot) against two ordinary faces (`blocker` false in all 1,899 lines; no
  blocker anywhere) of the wall at x 28.3 to 28.9, z 15.3 to 19.8, from y 18.88 (the platform) up to 28.3 at 77 degrees:
  a wall, with the ramp's top only 2.8 m from it and the hummer 6 m long. It isn't the belly on the crest (no ball but
  the rear bumper's), nor a blocker, nor a prop. It is the level's geometry, and the same one stops a forward drive up
  the ramp (main's build too): the first drive down came in at an angle, from z 22.7, round the wall's end (z 19.8),
  where the straight reverse along the skewed heading (-97.6 degrees, the ramp's wall having yawed it on the way down)
  meets it at z 18.15. A steer of 0.3 to the right from 7 s reaches (30.9, 18.91) and stops at the same wall; -0.3 only
  grinds along the ramp's side wall (0.6 m/s): getting onto the platform needs a driver's line, not a different
  handling. Not fixed here. The first build stayed at (39.5, 16.6). The unit test `reverse_climbs_25_degrees` (a full
  brake backs it up a 25 degree plane at over 3 m/s, holds it facing down a 30 degree one). Forward and standing are
  untouched (merged with main's c6b9baa, its build against this one, `tools/capture_diff.py frames`): e34 standing (60),
  `fv_hummer_2` on mp8 `"1.5,1,0;5.9,0,0"` (150), m08_a 0 `"1.5,1,0;5,1,1"`, mp8 0 `"1.5,1,0;6,0.5,-1"`, m03_c 1
  `"1.5,1,0;4,0,0"` (120 each) and sdm_e10 0 `"1.5,1,0"` (90): 0 differ in all six. With reverse from a stop,
  `"1.5,-1,0;6,1,0"` 180 frames on m08_a 0 and 5, m08_b 2, mp8 0, 1 and 2, m03_c 1: no jump (no frame further from the
  last than 1.6 times the speed over the frame and 0.5 m) and no frame with every wheel off in any; the ramp run again
  on the final build gives the same stop. Tests: library 153, `bf_play` 982 (1 ignored each), no warnings.
* **The 25 placements** (`BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_<n>`, full throttle from 1.5 s, 120 frames each: e10 0;
  e16 0, 5; m03_c 1, 2; m08_a 0, 3, 5, 6, 8, 9, 11, 15; m08_b 0, 2, 3, 5, 6, 13; mp8 0 to 3; sdm_e10 0; sdm_m03 0): no
  jump and no frame with every wheel off in any; cargo in the three above and no other; e16's `fv_hummer_5` refused as
  before (no ground at either door). The others run into a wall or up a slope too steep for them and stop there, as
  in the first build (the same top speeds as the tester's scan of it on 8 of the 9 it had without cargo; the ninth,
  mp8's `fv_hummer_3`, starts nose to a wall with 15 body contacts and stays, at 0.14 m/s at most now against 0.31
  then: the push out is slower).
* **Braking down a slope** (the unit test has 30 degrees; in the game what the maps have): mp8's `fv_hummer_2` down its
  16.3 degree ramp (`"1.5,1,0;5.9,-1,0"`, 150 frames) "brakes 31389 N" (2,500 x (7.5 + 5.06)) from about 4.5 m/s to a
  stop in 0.55 s and then (the first build) "hold": 0.000 m in 2.8 s; from #636's build the held brake at that stop
  backs it up the ramp instead (above), and the hold is only for a slope steeper than 28.2 degrees or nothing pressed.
  On e16's hill (`fv_hummer_0`, `"1.5,1,0;4.95,0,0"`), let go where it stalls on a 40.7 degree slope ("slope -11.73
  m/s^2"), it holds and rests at 5.67. The descent past the top speed is the unit test's alone: no map we drove has a
  long enough slope.
* **The map editor moves a rolling hummer** (sdm_e10 under `--test`: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0" BF_TEST_EDIT=3.0
  BF_EDITOR_EDIT="3.3,select,fv_hummer_0;3.6,moveto,30,-10;4.0,turn,90;5.0,delete"`, 105 frames): F5 at 9.7 m/s ends
  the ride ("the controlled character is another") and the handbrake skids it; the move ("was moved by another: taken
  up at [30.000, 16.842, -10.000]", at 3.80) and the turn (the heading -174.7 to -84.7, at 4.20) stand, the editor's
  panel reading the same place; it rests at 4.87, and after the deletion (5.13) nothing is driven.
* **A fall out of the world** (sdm_e10, `BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,1,0" BF_TEST_MOVE_OBJECT=fv_hummer_0,0,500,500,0,2.0`, 200 frames): put off the map at 2.07 while
  driven, it falls at 18 m/s² to 66.00 m/s (`MAX_SPEED`) and keeps that; at 11.73, under -500 m, the ride ends ("the
  hummer has left the world; the body stays where it is parked, at [46.19, 16.94, -27.88]", where it was last put
  beside the hummer in the garage) and the hummer is "out of the world ...: it is driven no more", once. Frame 177 has
  Tex in the garage under his own camera (facing it: the hook holds the camera's turn, not the body's).
* **A hand-over while driving** (m08_b: `BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_DRIVE="1.5,1,0" BF_TEST_COMMAND="3.0:flint:0.1;6.0:tex:0.1" BF_ORDER_LOG=1`, 150 frames): at 3.67 the ride ends
  with the body "parked, at [49.11, 21.20, 142.57]", beside the hummer (4.8 m to the left of its origin, as at the start,
  a frame behind it); the hummer skids 2.7 m on to a stop; back to Tex at 6.0 he stands beside it with "Hold [X] to
  drive the hummer." (frames 110 to 149). The first build left him where he got in, 19 m behind.
* **No prompt on a rolling hummer** (the "Leaving at speed" recipe with `BF_TEST_VEHICLE_ENTER="1.0;4.2;6.0"`, 120
  frames): the getting in at 4.20 (7.3 m/s) is refused ("the hummer is still rolling"); the prompt shows from frame 69
  (4.60, 0.14 m/s) and not on frames 60 to 68; the getting in at 6.00 is taken.
* **Captures repeat** (#240): the brakes' recipe run twice, 150 pictures, 0 differ (`capture_diff.py frames`), and the
  two logs are the same line for line; on the second round's build the cargo drive with its turn (sdm_m03, 120
  pictures), 0 differ.
* **No change where nothing is driven**, against main's build (ce63913, `bf_main/bf_play_ce63913.exe`), `capture_diff.py
  frames`: e34 standing (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures) and running
  (`BF_TEST_GOTO=-31.86,14.77,-20,10`, 75), the tutorial (`BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1
  BF_TEST_HEALTH=5000`, 90), sdm_e34 (the start, 75), m03_b's turret take-over (`BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3
  BF_TEST_RT=3.0,1.0,1.5`, 70), sdm_e10's ride in and out without driving (`BF_TEST_GOTO=47.2,-27.8,60,-27.8
  BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, 75) and a walk past the hummer to the garage
  door (`BF_TEST_GOTO=47.2,-27.8,58,-28.5 BF_DOOR_LOG=1`, 120): 0 differ in each. On the second round's build again
  e34 standing, the ride in and out without driving and the walk past the hummer: 0 differ in each.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on e34 for both builds: every schedule's systems in the same order but
  `VehicleUpdate`'s, which has `drive`, `pose_wheels` and the sync point after it (`apply_deferred`, for the wheel nodes'
  commands) between `control` and `place_view`.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 153 passed (1 ignored; arena.rs's
  `what_stands_inside_a_box_is_found` is new), `bf_play` 959 (1 ignored), 17 of them the driving's
  (`the_wheels_are_measured_from_the_model`, `the_half_axles_follow_their_wheels`, `it_stands_at_its_model_height`,
  `it_reaches_its_top_speed_and_holds_it`, `it_rolls_to_a_stop_and_brakes_within_its_distance`,
  `full_lock_turns_the_chosen_circle`, `the_brake_at_a_stop_reverses`, `it_holds_on_a_slope`, `it_stops_at_a_wall`,
  `it_climbs_a_slope`, `the_brake_stops_it_down_the_steepest_slope_it_climbs`, `a_descent_stays_near_the_top_speed`,
  `an_overlap_pushes_it_out_slowly`, `the_steering_geometry`, `the_pedals`, `the_drive_hook_reads`,
  `the_body_balls_cover_its_box`).

#### Guessed, not done, found

* **Guessed**: every number in the table (invented), and the model itself (a box's inertia, a box of balls for the
  body: the bonnet's slope and the bumpers aren't followed); that crates and barrels stop it; that what stands in the
  bed rides in it (cargo) and that the body rides along beside the hummer.
* **Not done**: hitting characters and breaking what it hits (Vehicles 5), the AI (6), damage and the wreck (7, done: #559, below), the
  camera (4: the view only turns with it), the chopper, an engine or tyre sound; the ground's material doesn't change
  the grip; a liquid (sdm_e10's pond) is nothing to it (not tried); a driven hummer doesn't open what opens for a character
  (the body rides along but doesn't walk; not tried since), so sdm_e10's garage door has to be opened by someone walking
  to it first. A pickup in the bed isn't carried; a broken piece of cargo's remains stay where it broke. Getting out of a
  hummer that is tilted or on its side isn't handled (a follow-up: the exit spots are measured level). Reverse climbs
  28.2 degrees at most (`REVERSE_LAUNCH`, a guess: forward climbs 30), so a hummer that ran down a steeper ramp into
  a wall can't back up it. mp8's `fv_hummer_2`'s ramp is 16.3 degrees and it now backs up it (#636), but stops on the
  crest, its tail against the platform's inner wall 2.8 m beyond it (a real wall, no blocker; Verified), so it can't
  get back onto the platform in a straight line (forward up the ramp stops at the same wall): a driver's line round
  the wall's end, or a follow-up if that is to be easier.
* **Found**: the hummer is drawn dark, nearly black, out in the open: its placement is lit as indoors (its light
  usage), wherever it is; main's build draws a hummer moved out by `BF_TEST_MOVE_OBJECT` the same. A wheel's ray looks
  down only, so a step lower than the body's floor (0.45 m) is climbed with a jolt and the tyre can show through the
  step's face for a frame or two. `BF_TEST_FREECAM` with several entries didn't move the camera on to the later poses
  in these runs: one pose a run was used.

### Vehicles 7: a hummer's damage and death (#559)

**The damage is the data's; the death is the demo's own, invented.** The game's hummer takes damage like a barrel and
dies by doing nothing (below), so what happens when it dies here is made up from the game's own unused pieces: its
`exp-hummer-*` effects, the burnt wreck type and a Shrike vehicle's death record. Each choice says where its numbers
came from. The product owner's words for it: "add damage or transition it to a different model that makes it look like
it's ruined, plus a burst of flame on the vehicle".

`src/bin/play_vehicle_wreck.rs` is the whole of it (`plugin`: `prepare` and `wreck` chained in the ride's schedule
`VehicleUpdate` after `control`, and with the hook `strike` before it). It reaches the rest through three small edits:
`level_scene.rs` (`indoor_material` is public: the wreck is lit as the hummer was), `play.rs` (the module and its
plugin) and `play_driving.rs` (a comment: where a destroyed hummer's wreck is). Everything else is shared as it was:
`Scenery` takes the damage (play_scenery.rs, #85, #263), `EffectSpawns` plays the blast (play_effects.rs), `Arena::place`
and `Arena::take_out` swap the collision (arena.rs), and the ride's own `End::Wrecked` (#554) puts the body out of the
door. Read from default.xbe (rows in the [code map](../code-map/README.md): damage-and-combat.md's `FUN_00156e50`,
`FUN_00157260`, `FUN_00156300` and `FUN_0021ade0`) and from `todo/vehicles-research/` (leads.md 1.1, 1.2 and 1.4;
shotlist.md A3 and A6, for which no footage was recorded), `todo/cut-content/catalogue.md` 3.2 and
`todo/129-shrikes/take01` (a burnt wreck on e34's sand, about a second of film).

#### What the real game does

Nothing that a barrel's class doesn't. The hummer (`fv_hummer`, h_f624d98a) is a plain type-2 game object with **100 hit
points** and these **damage factors** (the same on every map that places one; the level dump's line for sdm_e10's:
"breakable 82: h_e48c8f5d type h_f624d98a ..., 100 hp, factors [(3, 0.0), (4, 0.0), (9, 0.0), (2, 0.25), (7, 5.0), (10,
10.0)], debris []"): Type 3 (BIOREACTIVE), 4 (GAS) and 9 (PSYCHIC) 0, Type 2 (BLADED) 0.25, Type 7 (SONIC) 5, Type 10
(EXPLOSION) 10, every other type 1. At 0 its combat target posts CBT_DEAD, and `FUN_00156e50` sets it dead
(`FUN_00157260`), which sends DESTROYED to the trigger runtime and queues the type's debris list. That list is empty
(`<h_197caf14/>`): nothing is spawned, no effect plays, nothing is swapped, and the object stays where it is, drawn and
solid. The demo did the same for every object with hit points and no debris list (`State::Dead`, #263) until this ticket.

The data has the parts of a death that nothing uses (leads.md 1.1, 1.2, 1.4): the ALE effects `exp-hummer-master`
(h_085c80ac, 5.00 s, which starts `exp-hummer-trail`, h_ef3f78de) and `exp-hummer-add` (h_ec174367, 12.12 s: a smoke card,
a shock card and `exp-chopper-shock.grav`), and the burnt wreck type h_fc0ef12e (mesh h_04571c21, radius 3.27: 25
geosets, no tyres (bare rims), the doors hanging, 284 collision triangles, 40 hit points, no factors; placed 34 times in e34, e16,
e23, e01, sdm_e34, e10, sdm_e01, sdm_e10, m03_b, mp6 and sdm_m03 as black, cold scenery). No object type, level, trigger
or code names the effects, and no type's debris list names the wreck. No footage of a hummer dying exists or can: none
was recorded for the shot list's A3 and A6.

#### What is the demo's own

* **The damage** is the object's own (above), taken through `Scenery::damage` like every breakable's: grenades, shots,
  damage areas and the hook all land there, and under `BF_SCENERY_LOG` each hit says "takes <amount> x <factor> (type T)
  from <who> -> <hp> hp". Nothing in this ticket changes it; the hit points and factors are read from the type. A hummer
  at 0 is `State::Dead` as before and is what the rest waits for.
* **The blast** (`explosion`): one effect type the demo registers (named `fv_hummer_explosion`; the game has none),
  put together from the game's pieces and started at the hummer's centre (its archetype's `<h_e99750a9>` point, as the
  scenery has it) by the rules a spawned effect has (play_effects.rs, #492: its owner is whoever killed the hummer, so a
  grenade's blast keeps Tex as the killer; the hummer's own record is spared). What is seen: `exp-hummer-master` and
  `exp-hummer-add` at once, then the burn (below). The sound, the damage area and the camera shake are the Shrike grav
  rider's death record's (h_0e8aaf9c, in m09_a, m09_b, m09_c and m09_x): the sound h_065168c9 (2.4613 s, falloff 20 m),
  25 of Type 10 (EXPLOSION) a second for 1 s to 8 m, the same all the way (falloff `NONE`), push 1, and a camera shake of
  0.2 for that second to 8 m. **Why that record**: the ticket's two candidates were the chopper's chain (h_0aa3f030: 250
  in 15 m, an 18 m effect sphere) and the barrels' blast (h_02b37a16: 80 for half a second in 3 m, 40 in all). The
  chopper's kills a body at the hummer's door (Tex has 115 hit points; the ticket says hurt) and the barrels' 3 m only
  just reaches that door (2.6 m from the hummer's centre) and is a barrel's picture. The grav rider is the data's vehicle of the
  hummer's size with a death record (100 hit points, a 3.21 m radius), and its death plays
  `exp-chopper-master` and `exp-chopper-add`, the pair the hummer's is named after; its 8 m cover the hummer's 6 m length
  and a body at either door, and 25 a second is a moderate burn. The pairing is the demo's. The area hurts everyone in
  range through the characters' handler (the player, the squad, enemies: `damage::Hit`, the map's step and factors) and
  sets off the breakables in it by their own factors (a barrel: x10 for EXPLOSION, so the barrels in sdm_e10's hangar go
  with it, and so does the cargo of sdm_m03's and mp8's hummers); the shake and the sound are the effect's, as every
  effect's are.
* **The burn** (`BURN`): `fire_short` (h_00dbbb7b, about 12 s) and `fsmoke` (h_1b105c84, about 16 s), ALE effects of
  common's library, started with the blast on the wreck's place. The choice is the demo's, made by looking beside the
  others that would do: `fbigflame` and `ffactoryflame` are flare-stack columns several metres tall, `trashfire` and
  `barrel_fire` a bin's and a barrel's. They run their own length (the type's, 15.77 s) and end: no fire is kept on the
  wreck after that.
* **The swap** (`wreck`): the frame after the blast starts (so the fireball and the wreck are in the same picture:
  `start_effects` makes an effect the frame after it is pushed), the hummer's drawn model is despawned, its collision is
  taken out of the arena (`Arena::take_out`), its scenery record is taken off the list (`Scenery::take_off`) and marked
  gone (`Arena::set_gone`: so the prompt and the ride see a gone hummer), and the wreck's model is spawned at the
  hummer's transform (`Arena::moving_place`: where a driven or moved one is, else where the level puts it) with the
  wreck's collision under an object number of its own (`Arena::place`, as the test tools' scenery has). The heading and
  the tilt are kept; the speed isn't (a driven hummer's wreck stops where it died). It is lit as the hummer was
  (sdm_e10's hangar hummer is `light-usage` 1, the indoor pair: `indoor_material`).
* **Settled on the ground** (`settle`): the wreck's own collision rests on its lowest points (`low_points`: the vertices
  within `LOW_BAND` 0.3 m of the lowest, the lowest of each `LOW_CELL` half-metre square: 8 of them) and the wreck is dropped
  straight down by the least gap between those points and the floor under them (`Arena::floor_below` from `FLOOR_RISE`
  0.5 m above each point), never raised (the level's own wrecks sit 4 cm in the ground), by `MAX_DROP` 50 m at most (below
  that it stays where it died). All four constants are the demo's. On level ground it drops 0.000 m (sdm_e10) or 0.004 m
  (m08_b); a hummer in the air over lower ground comes down onto it (0.598 m, below).
* **Where the wreck's model comes from** (`wreck_archetype`, `prepare`): the game's loaded types: the map's own when its
  archive has the wreck (e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and sdm_m03 do), else the default
  level's, e01's, which every run loads after the map's own (`load_default_level`, play.rs), so in the demo **every map
  has the wreck's model**, including m03_c, m08_a, m08_b and mp8, which place hummers but have no wreck type of their own.
  Only when no model is loaded (`BF_LEVEL` names a default level without it, on a map without it) is it read from mp6's
  archive (`WRECK_ARCHIVE`, the smallest that has it) on a thread, as the scenery menu reads a piece (`Game::load_scenery`,
  #185), at the map's start; a hummer that dies before it is read blasts at once and is swapped when it is ready.
  The model is built once a map (3 to 4 ms).
* **The occupant**: the ride ends the frame the hummer dies (`End::Wrecked`, #554, in the ride's `control`): the body is
  set down at a door, the driver's side first, on clear ground, and the camera is back on it on foot, looking at the door
  (`leave`). This module then hurts it `THROWN_OUT` (15 of EXPLOSION through the damage handler, so the map's step and the
  body's factors apply: 15.0 on STANDARD, 9.0 on m08_b's campaign step) and pushes it away from the hummer; the blast's
  area, which starts the next frame and reaches it at its door, does the rest, 25 over its second. **The amount is
  invented**: the game has no vehicle to ride in, so nothing says what its death does to a rider. "Moderate" was taken as
  the barrels' blast, 40 in all, a third of Tex's 115 on STANDARD: 15 and the blast's 25 make 40.
* **Not there**: a wreck is not damaged or destroyed again; the cargo in a bed is not thrown (what the blast doesn't
  break stays where it was, in the air if it was on the bed); a hummer put down by the test map's object tool
  (`LateBreakable`, no arena collision) and one taken away (a destroyer trigger, the map editor's deletion) are not
  swapped: only one that dies is.

#### Where it runs

In the ride's schedule, `VehicleUpdate` (play_vehicles.rs): `prepare` then `wreck` after `control`, so a ride the death
ends is ended with the hummer's own collision still in place (the exit spot is worked out against it, and `End::Wrecked`
comes before `End::Gone` as the ride's checks have it), and `strike` before `control`. **No system is added to `Update` or
to any `OnEnter`**, and no ordering edge to either (#240: a new system in `OnEnter(Playing)` reordered that schedule's
others). The per-map state is a component of an entity of its own, spawned by the first `prepare` of a map, so
`end_play` (which despawns what a map made) starts the next map clean. `strike` is added only when the hook's variable is
set.

#### Test hooks

* `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>[,<damage type>[,<hummer>]][;...]`: at that sim time `amount` of the damage type
  (the game's numbers: 1 BALLISTIC, the default, 2 BLADED, 3 BIOREACTIVE, 4 GAS, 5 FLAME, 7 SONIC, 9 PSYCHIC, 10
  EXPLOSION) goes to the hummer the player rides, else the placement named (`fv_hummer_0`, hashed, or `h_` and eight hex
  digits), else the nearest one to the body that still stands, dealt by nobody, through the object's own damage: its
  factor for the type applies and its 100 hit points fall (`500,10` kills it; `500,9` does nothing). Entries go in time
  order. One that doesn't read is left out with a warning; a hummer already destroyed, or none on the map, is said and the
  entry spent.
* `BF_VEHICLE_LOG=1` adds: the count of the map's hummers with hit points and the wreck's model ("wrecks: ... built from
  the game's loaded types ...: 25 meshes, 284 collision triangles, 8 resting points, in 3 ms"); the hook's hit ("... of type
  T to <hummer> (object N) x <factor> = <dealt>: <before> -> <after> hit points[, destroyed]"); a death ("is destroyed [by
  <who>]: its blast (...) starts at [..][, with the player in it]"); the rider ("the player is thrown out of ...: 15 EXPLOSION
  x the step and factors = A, health H -> H2 of M"); and the swap ("is swapped for its wreck (from ...) at [..], dropped D
  m to rest on the floor, N collision triangles as arena object K").
* `BF_SCENERY_LOG=1` logs every hit on the hummer, by whoever dealt it, with its factor; `BF_DAMAGE_LOG=1` the blast's
  area on the body tick by tick.
* Used with them: `BF_TEST_GOTO`, `BF_TEST_GO_AT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_THROW=<s>,<hold>` with
  `BF_CAMERA_PITCH` (a grenade at the hummer), `BF_TEST_FIRE=1` (the rifle), `BF_TEST_MOVE_OBJECT` (a hummer out in the
  air), `BF_TEST_LEVEL=<s>,<level>` (a second map), `BF_SOUND_LOG`.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), `BF_VEHICLE_LOG=1`, the frames looked
at, on this branch (main's 5c44361 with #640 in) against `bf_main/bf_play_3e520f8.exe`, which differs from it only by #640's
render change. Every number is from the final build's logs.

* **A parked hummer killed by the hook** (sdm_e10, `BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-22,47.2,-23
  BF_TEST_VEHICLE_DAMAGE=2.0,500,10 BF_SCENERY_LOG=1`, 120 frames): "500.00 of type 10 ... x 10 = 5000.00: 100.00 -> 0.00
  hit points, destroyed" at 2.00, the blast at [47.59, 17.90, -31.52], "swapped for its wreck ... at [47.60, 16.93, -31.51],
  dropped 0.000 m ..., 284 collision triangles as arena object 1909" at 2.07. Frame 29 is the hummer whole (dark: indoor
  light); frame 30 the fireball and the wreck in its place together (no tyres, the doors hanging, the roof open); frames 31
  to 45 the fireball and the hangar's barrels going off; frame 70 smoke over the wreck; frame 119 a fire glowing in the cab and smoke rising. Twice, 120 pictures each, 0 differ (#240).
* **A ride ended by the death** (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_DAMAGE_LOG=1`, 120 frames): the ride ends at 3.00 ("the hummer was destroyed"), the body
  comes out on the driver's side at [46.99, 16.94, -29.14] facing 175.4 degrees, thrown out: 15 EXPLOSION (115.0 -> 100.0),
  then the blast's area 1.67 a tick of 0.067 s at 2.5 to 2.6 m for a second (25.0 HP, to 75.0): 40 in all. Frame 44 is the
  driving camera on the whole hummer, frame 45 the camera on foot at the wreck's side, the fireball over it and Tex beside it (the
  prompt gone), frames 46, 50, 70 and 119 the health bar lower each time, frame 119 the wreck burning with Tex beside it. Twice, 0 differ.
* **Grenades** (sdm_e10, `BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100 BF_TEST_THROW=1.0,0.3 BF_CAMERA_PITCH=-0.3
  BF_GRENADE_LOG=1 BF_SCENERY_LOG=1`, 100 frames; the pitch is what aims the throw at the hummer): the Frag bursts 5.8 m from it,
  "takes 18.13 x 10 (type 10) from tex -> 0.00 hp", "killed by tex" and "is destroyed by tex" at 4.13, the swap at 4.20: frame 61
  the hummer whole, frame 62 the wreck with the fireball (the roof open, the doors up), frames 64 and 66 the hangar's barrels going
  off beside it, frame 99 the wreck in the dark (Tex's head fills the frame: the follow camera sits close behind him in the hangar).
  At -0.4 the Frag bursts 3.3 m away and takes 38.52 x 10; at -0.5 (140 frames) 1.4 m and 54.00 x 10, swapped at 3.93. From outside the
  hangar wall (`BF_TEST_GOTO=47.2,-16,47.2,-17`, 130 frames, no pitch) the Frag 2.3 m away takes 46.70 x 10 and kills it at 4.27, the
  swap at 4.33 (the log only: the camera faces the wall).
* **The rifle** (`BF_TEST_GO_AT=100 BF_TEST_FIRE=1` from (47.2, -22), 150 frames): 18 hits ("takes 4.94 x 1 (type 8) from tex
  -> 95.06 hp", then 5.54, 6.03 ..., the last 4.90) kill it at 8.33, the swap at 8.40; frames 123 and 124 the shots on the cab,
  125 the fireball and the wreck, 130 to 149 the fire and smoke.
* **The factors**, through the hook on sdm_e10 (`"0.5,20,3;1.0,20,4;1.5,20,9;2.0,20,2;2.5,2,7;3.0,5,10;3.5,10,1;4.0,20,1,
  fv_hummer_9;4.5,200,5"`): 20 of Type 3, 4 and 9 do nothing (x 0, 100.00 stays); 20 of Type 2 is 5.00 (x 0.25, 95.00); 2 of
  Type 7 is 10.00 (x 5, 85.00); 5 of Type 10 is 50.00 (x 10, 35.00); 10 of Type 1 is 10.00 (25.00); the name that isn't on the
  map says "no hummer to hit on this map"; 200 of Type 5 (FLAME, no factor listed: x 1) kills it.
* **Other maps** (all `BF_TEST_VEHICLE_ENTER` rides ended by `BF_TEST_VEHICLE_DAMAGE=3.0,500,10`): m08_b in daylight
  (`BF_MAP=m08_b BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0`, 110 frames; its archive has no
  wreck, the default level's is used): thrown out for 9.0 on the campaign step (115.0 -> 106.0), a wreck dropped 0.004 m,
  frames 45 to 109 the wreck in the open with Tex before it. mp8 (`BF_LEVEL=m08_b BF_MAP=mp8
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2`, 100 frames: **no wreck model loaded at all**, so "no wreck model is loaded: reading
  mp6's on a thread" and "built from mp6: 25 meshes, 284 collision triangles ..., in 3 ms" at 0.00): the same wreck, and four
  breakables around it (crates and cans, "takes 1.67 x 10 (type 10) ... breaks") going off with the blast (frames 48 to 52). sdm_m03 driven up a rock slope at about 8 m/s (`BF_MAP=sdm_m03 BF_TEST_GO_AT=100
  BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0 BF_TEST_VEHICLE_DAMAGE=4.0,500,10`, 150 frames): the
  wreck stands tilted on the slope at the hummer's pose (frames 58 and 59 the hummer on the slope with the ride's
  "to get out" line, frame 60 the wreck), the barrel in its bed set off by the blast ("breakable 285 ... takes 1.67 x 10
  (type 10) ... breaks", logged). Three hummers of m08_b
  (`BF_TEST_VEHICLE_DAMAGE="1.0,500,10;2.0,500,10;3.0,500,10"`, no name: the nearest each time): three swaps, arena objects
  2196, 2197 and 2198. A hummer moved out over lower ground (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4` on sdm_e10,
  killed at 2.0): "dropped 0.598 m to rest on the floor", the wreck on the grass at the frame's edge (frames 30 to 74).
* **The wreck is solid** (`BF_TEST_GOTO=47.6,-24,47.6,-40 BF_TEST_VEHICLE_DAMAGE=0.5,500,10`, 150 frames): the body runs into
  the wreck at the garage's end and stays at its front from frame 40 to 149; the fire's glow is still in the cab at frame 149
  (10 s).
* **A second map** (`BF_MAP=sdm_e10 ... BF_TEST_LEVEL=3.0,sdm_e10 BF_TEST_VEHICLE_DAMAGE=1.0,500,10`, under `--test`): the
  second sdm_e10 starts its own state, "wrecks: 1 hummers with hit points on this map" and the wreck built again (4 ms), and the
  hook kills and swaps again, arena object 1909.
* **The sound**: `BF_SOUND_LOG=1` shows the blast's sound, "sound 065168c9 vol 0.84 ... gain 0.84", at 1.13 for a death at
  1.00 (a muted run: the request is made; its being heard is not tried).
* **Captures repeat** (#240): the parked kill and the ride's kill, each twice, 120 pictures each, 0 differ.
* **No change where no hummer dies**, against `bf_play_3e520f8.exe` (`capture_diff.py frames`): e34 standing
  (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures) and running (`BF_TEST_GOTO=-31.86,14.77,-20,10`,
  75), sdm_e10's ride in and out (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_VEHICLE_LEAVE=3.0`, 75) and a walk past the hummer to the garage door (`BF_TEST_GOTO=47.2,-27.8,58,-28.5
  BF_DOOR_LOG=1`, 120), the scenery's wrecks and breakables: sdm_e34's placed wreck standing (`BF_TEST_GOTO=-48.27,64,-48.27,60`,
  75) and shot (`BF_TEST_FIRE=1 BF_SCENERY_LOG=1`, 120) and a barrel hit (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100
  BF_TEST_HIT=1.5,3.0 BF_TEST_HIT_NEAR=-31.86,14.77 BF_SCENERY_LOG=1`, 100): 0 differ in all seven, and the scenery logs of
  the last two are the same line for line (19 and 14 lines).
* **The schedules**: `BF_SCHEDULE_DUMP=1` on e34 for both builds: 17 schedules, 689 systems on main's build and 691 here (692 with
  the hook); the only schedule that differs is `VehicleUpdate` (6 systems to 8, or 9), with `prepare` and `wreck` (and `strike`)
  added and the order of the others unchanged.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 156 passed (1 ignored), `bf_play` 993
  (1 ignored), 5 of them this module's (`the_blast_is_the_grav_riders_record_with_the_hummers_effects`,
  `the_damage_hook_reads_its_entries`, `the_wreck_rests_on_its_lowest_points`,
  `a_wreck_settles_by_the_least_gap_and_is_never_raised`, `the_wreck_is_the_burnt_hummers_type`).

#### Guessed, not done, found

* **Guessed** (every one is invented, above): the pairing of the grav rider's record with the hummer's effects as the blast,
  and its 25 a second to 8 m; the burn's two effects; the 15 the rider takes on being thrown out; swapping a frame after the
  blast; the settling's four constants; the effect type's name; and mp6 as the archive to read the wreck from when no model
  is loaded.
* **Not done**: the wreck isn't damaged or destroyed again, isn't in the scenery menu's list and keeps no speed or spin; no
  fire is kept on it past the effects' own lengths (`fire_short` about 12 s, `fsmoke` about 16 s: compiled estimates of the
  ALE effects' durations, not measured against any footage, as there is none); the cargo in a bed isn't thrown; a hummer
  put down by the test map's object tool, one removed by a destroyer trigger and one the map editor deletes are not swapped.
  The wreck's sound as it burns, the engine and tyre sounds of a hummer that dies and the real-time cost of the first blast
  (captures run at a fixed step, and the effects' pipelines are warmed up at the map's start as the barrels') were not
  tried live.
* **Found**: the hummer's sound (#639) landed on main after this branch started, so a wrecked hummer's engine and doors
  were not tried together with it; its engine follows `ctl.riding()`, which the death ends, so it should stop as at any other
  end of a ride. A hummer's blast sets off what stands in its 8 m, as a barrel's does, so a squad member beside a hummer when
  it dies is hurt by it: wanted for a vehicle, but a design call for the product owner.
