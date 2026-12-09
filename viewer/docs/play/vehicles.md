*Part of [play/](README.md).*

### Vehicles 2: get in and out of a hummer (#554)

**This is the demo's own.** The game has no vehicle code, no seat and no string for one, so the prompt, the
button, the seat, the camera and the exit spot below are all invented, and each is called so where it comes
up. What follows the game is the *shape*: the engine's one take-over of an object, the turret's (Turrets 2,
[turrets.md](turrets.md#turrets-2-the-player-takes-a-turret-476)). The hummer doesn't move yet (Vehicles 3,
#552's epic); this ticket is the hand-over and the hand-back.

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
| The seat | none: the body stays where it stood, still (`blocks_input`, as a turret's), hidden (`follow_camera`; drawn while a cutscene's camera is the picture). It is the parked body by who it is (`vehicles::parks`), not by being the controlled one, so a hand-over's new character is not hidden or cut off | the ticket's choice; the model has no seat |
| What enemies see | nothing of the body while it is hidden: it is left out of `sight_list` and out of a hostile turret's AI pick (`drive`, `aim_fire`). It does not wipe what an enemy already knew: the brain keeps a contact until its forget time (`brain::FORGET`, 15 s), so for that long an enemy that knew the body may still have it as its target, unseen | follows from "hidden"; the contact memory is the brain's and is left alone |
| The squad | its leader stays the player: the squad follows the body where it stands; the Squad Command menu still takes orders (`blocks_orders`); a hand-over to a squad member ends the ride (below) | orders keep working. The d-pad's keys 1-4 are the menu's (a tap hands over, held 0.25 s selects for the menu) and work aboard; only the `BF_TEST_SELECT` hook is read by the body's own input and is cut |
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
gone isn't offered, nor one with no ground at either door to come out on (`Vehicle::exit` is None, asked in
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
destroyed or gone and a hummer with no clear ground at either door (`Vehicle::exit` is None; the prompt doesn't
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
  controlled character isn't the body any more (`End::Body`, as the turret's), the body is left parked and
  drawn again. Only `BF_TEST_SELECT`, read by the body's own input, is cut aboard. The new character is not the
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
look-up at the first build's +0.35 rad did; the limit is 3 degrees now); the left stick and WASD do nothing yet. Under a cutscene the swing is off as the body's controls are.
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
body any more (a hand-over); the hummer has left the world; a turret was taken over meanwhile (one session at
a time: a guard); the body died; the hummer was destroyed (the body comes out as for A, or stays parked
where no door has ground); A. Leaving the map ends the ride with it (`leave_map`). A ride that ends keeps its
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
  standing and no prompt for it after; `BF_TEST_DIE=2.0` ends the ride at t 2.00 with the body dead where it was parked;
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
* **Not done**: the hummer doesn't move (Vehicles 3; it isn't registered as movable at a map's load, only when the editor or a test hook moves it, [maps/moving-objects.md](../maps/moving-objects.md), "Not done"); the left stick
  and WASD do nothing aboard; `BF_TEST_SELECT` is cut aboard (the keys 1-4, the menu's own, work); a refused A has a log line and no message
  or sound; the crosshair is off aboard and nothing replaces it (its centre ray and the Move To cursor read the ride's view, a frame behind); enemies that knew the
  body keep it as a contact for 15 s (above); nothing sounds for the door; no sound for the engine; the radar turns with the body, not the view; a hummer pushed against a wall at its back still
  gets the minimal boom the wall test leaves (a placeholder camera in a tight spot: Vehicles 4's).
* **Found**: e16's `fv_hummer_5` is under the hilltop (the level places it so), so both of its sides are blocked and it can't be reached on foot: nothing to do with the ride.
  `BF_TEST_GOTO`'s autopilot overrides the camera's yaw every frame (`player.cam_yaw`), so a run that wants a particular on-foot view has to use the free camera (`BF_TEST_FREECAM`, which didn't engage on sdm_e10 in this ticket's trials: not looked into) or `BF_VIEW_AT`.
  The test tools' hooks (`BF_TEST_NPC`, `BF_TEST_EDIT` ...) run only under `--test` or `--edit`; a plain `BF_MAP` run ignores them without a word.
