*Part of [play/](README.md).*

### Vehicles 2: get in and out of a hummer (#554)

**This is the demo's own.** The game has no vehicle code, no seat and no string for one, so the prompt, the
button, the seat, the camera and the exit spot below are all invented, and each is called so where it comes
up. What follows the game is the *shape*: the engine's one take-over of an object, the turret's (Turrets 2,
[turrets.md](turrets.md#turrets-2-the-player-takes-a-turret-476)). This ticket is the hand-over and the hand-back; the hummer is
driven since Vehicles 3 (#555, [below](#vehicles-3-drive-the-hummer-555)).

`src/bin/play_vehicles.rs` is the whole ride (the schedule `VehicleUpdate`, `control`, the hummer's hull and
exit spots; its view and its HUD are Vehicles 4's `play_vehicle_camera.rs` and `play_vehicle_hud.rs` since #556,
[below](#vehicles-4-the-driving-camera-and-the-hud-in-a-vehicle-556)). It reaches the rest through small edits: `play_usables.rs`
(the prompt: `Usable::of_vehicle`, `in_front`, `sees`, `ring_at`, `Usables::take_rides`), `play_script.rs`
(`blocks_input` is also true for the parked body, `blocks_orders` is the part of it that isn't), `play_squad_menu.rs`
(the Squad Command menu asks `blocks_orders`), `play.rs` (`follow_camera`
hides the body and, while it is parked, leaves the camera to the ride's view; `sight_list` leaves it out,
`play_sounds` hears from the view, `end_play` ends the ride with the map), `play_turret_ai.rs` (a hostile
turret's AI didn't pick it; since 2027-01-01 it finds him in his seat, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt)), `play_hud.rs` (no crosshair while it is parked), `play_dof.rs`,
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
| The seat | none: the body stays where it stood, still (`blocks_input`, as a turret's), hidden (`follow_camera`; drawn while a cutscene's camera is the picture). It is the parked body by who it is (`vehicles::parks`), not by being the controlled one, so a hand-over's new character is not hidden or cut off. (Since [#984](#vehicles-the-hummers-cab-984) a hummer's driver is drawn sitting at the wheel, and since [#985](#vehicles-the-choppers-cockpit-985) a chopper's pilot at its sticks: his model alone, his place stays the parked one.) Once the hummer is driven (Vehicles 3) the body rides along: each frame the hummer has moved it is put beside it where it stood when it got in (`ride_along`, [below](#the-body-rides-along)) | the ticket's choice; the model has no seat |
| What enemies see | nothing of the body where it is parked: it is left out of `sight_list`. (They see a hummer's driver in his seat since [Vehicles 6](#vehicles-6-the-ai-and-a-driven-hummer-558), and a turret's AI may pick whoever is at the controls there [since 2027-01-01](#vehicles-whoever-is-at-the-controls-can-be-hurt).) It does not wipe what an enemy already knew: the brain keeps a contact until its forget time (`brain::FORGET`, 15 s), so for that long an enemy that knew the body may still have it as its target, unseen | follows from "hidden"; the contact memory is the brain's and is left alone |
| The squad | its leader stays the player: the squad follows the body where it stands (beside the hummer, once it is driven); the Squad Command menu still takes orders (`blocks_orders`); a hand-over to a squad member on foot ends the ride (below). Since Vehicles 9 (#561) the mates near the hummer get in with the player and ride in its other seats, and a hand-over to one of them keeps the ride going ([below](#vehicles-9-squad-mates-ride-along-561)) | orders keep working. The d-pad's keys 1-4 are the menu's (a tap hands over, held 0.25 s selects for the menu) and work aboard; only the `BF_TEST_SELECT` hook is read by the body's own input and is cut |
| The crosshair | off while the body is parked (`play_hud.rs`): its gun is cut and the picture isn't its aim's. The reticle itself runs: its centre ray and the Squad Command menu's Move To cursor read the ride's view (below) and pass the ridden hummer (#630, [below](#the-move-to-ray-aboard-630)) | nothing to aim at; a centre dot would suggest the hummer fires |
| The HUD | stays (the bars, the radar, the squad's portraits, the weapon panel), with one line more: "[X] to get out." ("[A] to get out." until #826) in the turret's controls line's place (since #635 with "[Y] to flip it upright." beside it while an overturned hummer can be righted, the turret's two lines' layout: [below](#vehicles-a-tilted-or-overturned-hummer-635)), a HUD root as the hint lines' so the letterbox fades it, and hidden while the squad menu or its Move To cursor is up (their hint rows are in that place). Since Vehicles 4 the hummer's health bar stands over that line and the item box is off aboard ([below](#the-hud-in-a-vehicle)) | the turret's HUD goes with its footage; a hummer has none, the body can be hurt in its seat ([below](#vehicles-whoever-is-at-the-controls-can-be-hurt)), and the menu is how orders are given |
| The camera | #554's was a placeholder; since Vehicles 4 a chase view over the hummer's roof ([below](#vehicles-4-the-driving-camera-and-the-hud-in-a-vehicle-556)) | the camera is Vehicles 4's |
| Leaving | since #826 E (the pad's X), the button that gets the player in, on its press; the E held to get in never gets him out, and the E that gets him out, held on, doesn't get him back in ([Vehicles: get out with E](#vehicles-get-out-with-e-the-chopper-on-space-and-shift-the-hummers-space-brake-826)). Until #826 A (VB 36, Space on the keyboard). Nothing while a cutscene has the world (`script::in_cutscene`: the body's other controls are off then), refused while the hummer is being righted (#635: "Cannot get out while the hummer flips.") | the product owner's (#826): the button that gets you in gets you out; #554 had the turret's button |
| The exit spot | beside the driver's door on clear ground, else the other side's, else (#650, the product owner's rule) the same spots with a liquid over them, else (#635) the spots round the hummer, dry and then wet, else a refusal that the HUD's message line says ("No clear ground to get out on.", #635); a hummer tilted past 1 degree, on its side or its roof has its spots laid out level with the world (#635, [below](#vehicles-a-tilted-or-overturned-hummer-635)) (below; a hummer that has flooded has one more pass and is never refused: [Vehicles: a hummer in deep liquid](#vehicles-a-hummer-in-deep-liquid-650)); a spot another character stands on (`CROWD`, 0.8 m) is passed over while another has ground | the ticket's |
| A hummer with no exit | not offered at the prompt, refused for the hook (`enter`: "no clear ground at either door or round it to come out on" since #635, which added the spots round it; ground under a liquid counts since #650); a hummer that has flooded is not offered or entered whatever its doors have | nobody gets in who can't get out |

#### The prompt

A hummer is a usable of the demo's own, as a placed turret is (`Usable::of_vehicle`, play_usables.rs): the
same tracker, hold and ring as a console's, its reach and ring measured from the nearest point of its hull
where it is *now* (`Vehicle::place`, the arena's place for it if it has been moved). The hull is the box
round its collision (`Vehicle::of`: on sdm_e10's `fv_hummer_0`, x -1.72..1.73, y 0.01..2.27, z -2.88..2.97
in its own frame, front -z); its doors are the two `fv_door` geosets (material h_fac13a82, on both flanks)
and their centre along it is `door_z` (-0.42, a little ahead of its middle). A hummer that is destroyed or
gone isn't offered, nor one still rolling after its driver left it (Vehicles 3: `Vehicle::rolling`, at `HOLD_SPEED`
0.3 m/s or more and not asleep), nor one with no ground at either door to come out on, nor since #635 round it (`Vehicle::exit_anywhere` is None: dry ground, then since #650 the liquid's; asked in
`in_front` for a hummer in reach: nobody gets in who can't get out; e16's `fv_hummer_5` is such a hummer, see [Verified](#verified)), nor one that has
flooded (#650: whatever ground its doors have).
The completed hold doesn't send an event: it asks `play_vehicles.rs` for the ride (`Usables::take_rides`).

**Which end is the front: local -z, read from the demo's own frames, not from the game.** The leads guessed +z (the
cab's geosets sit toward -z, "so the front is likely +z", todo/vehicles-research/leads.md §1.2, "shot A1 settles it",
which hasn't been recorded). The ride's start view looks along -z from behind the hummer, and its frames show the
tail lamps and the bed toward the camera; the right stick's swing of about 160 degrees round it
([Verified](#verified), the "Enter by the hold" recipe) shows the grille and the headlights at the other end. If a
take of the real hummer says otherwise, `Vehicle::of`'s -z and play_vehicle_camera.rs `heading_of`'s `NEG_Z` are the places to turn.

#### Getting in

`control` (schedule `VehicleUpdate`, after the cash popups') takes the ride's asks: the prompt's hold, then
the hook's. It is refused (logged) for a dead body, a body not in the world, one whose controls are off (a
cutscene, a script's hold, a turret session) or using something, a ride already running, a hummer
destroyed or gone, a hummer still rolling ("the hummer is still rolling", Vehicles 3, or being righted, #635) a hummer with no clear ground at either door or round it (`Vehicle::exit_anywhere` is None; the prompt doesn't
offer it, so this is the hook's refusal) and a hummer that has flooded (#650: "the hummer is flooded: its engine is dead for good"; the prompt doesn't offer it either). Otherwise the body is parked where it stands: its scope is left, the use button's hold
cleared, `PARKED` (who the parked body is, `vehicles::parks`) set. From that frame:
* the body's controls are off (`script::blocks_input`, as for a turret) and its camera is cut every frame, as
  an uncontrolled character's is (0x70548), so it is on its full boom when the player comes back;
* it is hidden in the frame of the take-over (`control` sets its `Visibility`; `follow_camera` keeps it so, and
  draws it while a cutscene's camera is the picture: `vehicles::hidden`; since #984 a hummer's driver is drawn at the wheel from
  his next step), is left out of what anyone sees (`sight_list` lists no
  sight of it where it is parked; an enemy that knew it keeps it as a contact for up to 15 s, see the table) and has no crosshair;
* the squad menu is live (`blocks_orders`: a cutscene or a script's hold still blocks it, a ride doesn't).
  The d-pad's keys 1-4 are the menu's: a tap hands over, a hold selects for the menu (the menu's entries then give the
  orders), and `BF_TEST_COMMAND=<s>:<member>` drives it. A hand-over (a tap, or the command) to a character on foot ends the ride: the
  controlled character isn't the body any more (`End::Body`, as the turret's), the body is left parked (where
  `ride_along` last put it beside the hummer, once it has been driven: Vehicles 3) and drawn again. Only `BF_TEST_SELECT`, read by the body's own input, is cut aboard. A hand-over to a squad mate riding in another seat
  (Vehicles 9, #561) doesn't end it: the player takes that seat and the body stays at the wheel ([below](#vehicles-9-squad-mates-ride-along-561)). The new character is not the
  parked body (`parks` is by who it is), so it is drawn, takes its pad and is a target from the frame of the
  hand-over, where the first build's global flag hid it for that frame;
* what hits it finds it in its seat and not where it is parked, and hurts it as it does who rides along (the product owner's decision of 2027-01-01,
  [below](#vehicles-whoever-is-at-the-controls-can-be-hurt); from #649 until then it took no damage of any kind);
* the camera is the ride's alone: `follow_camera` still steps the body's camera rig but does not write the main
  camera while the body is parked, and the ride's view (play_vehicle_camera.rs `place_view`, after the Update chain, schedule
  `VehicleUpdate`) does. What
  reads the camera in the Update chain, the reticle's centre ray, the Squad Command menu's Move To cursor and the
  depth of field, therefore reads the ride's view, one frame behind (the first frame aboard's reticle is still the
  body's). A Move To given aboard points where the ride's view looks, past the ridden hummer, which the ray leaves out while the ride's
  view is the picture (#630, [The Move To ray aboard](#the-move-to-ray-aboard-630): not on the blend in's frames nor on a hand-over's)
  (Verified);
* the sound system hears from the view's eye (`listener`), and none of the body's screen effects show
  (`play_dof.rs`), as for a turret.

#### The view

#554 had a placeholder chase camera here (its pivot 1.5 m over the hummer's origin, a 9 m boom, the right stick's swing; a
first frame walled by `camera::wall_room` and a start turned by `start_view` to the side with the most room). Vehicles 4 (#556)
replaced it with the ride's own view, play_vehicle_camera.rs ([below](#vehicles-4-the-driving-camera-and-the-hud-in-a-vehicle-556)):
that pivot was inside the cab, which is how the view came to show the hull's insides.

The radar turns with the body's own view, not the ride's: not changed by Vehicles 4.

#### Leaving, and the exit spot

E (the pad's X: since #826, [below](#vehicles-get-out-with-e-the-chopper-on-space-and-shift-the-hummers-space-brake-826); until then A,
VB 36: Space, the pad's A, the turret's leave) on its press, and nothing while a cutscene has the world
(`script::in_cutscene`; the hook's press included: it is spent, logged, and the ride goes on); the "[X] to get out." line
(play_vehicle_hud.rs since #556, the hint lines' own look, a `HudRoot` so the letterbox fades it with the rest of the HUD, play_hud_fade.rs) says so; it is
hidden while the Squad Command menu or its Move To cursor is up (`SquadMenu::up`: the cursor's own hint rows are drawn in the same
place and the two overprinted when it was shown) and under the map editor and a turret's HUD, as the hint lines are. `Vehicle::exit_among` finds where the body comes out (`exit` is its dry-ground-only form, `exit_anywhere` the prompt's): the driver's side first
(the hummer's local -x, the left: **a guess**, left-hand drive; the model has no seat or wheel to say), then
the passenger's; on each side `SPOTS` nearest the door first: 0.7 m beyond the hull's side (`OUT` = the body's
radius + 0.3 m) abreast of the doors, then 0.6 m along the side either way, the same three 1.2 m out
(`OUT_FAR`), then 1.2 m along either way at 0.7 m and at 1.2 m out: ten in all, ascending in their
distance from the door's point (`spots_run_nearest_first`). A spot is taken when `ground_at` accepts it: a floor within 1 m of the hummer's height and
flatter than 45 degrees (`floor_below`'s normal y at least 0.7), no liquid over it (a hummer in a liquid has a last resort since #650, the product owner's rule: where
neither side has a spot with dry ground the same ten spots are tried again with a liquid allowed over them, `Vehicle::exit_anywhere` and `exit_among`,
and the first that passes is taken: the body comes out on the water, the sludge or the lava and wades as on foot, for any hummer, flooded or not,
[below](#vehicles-a-hummer-in-deep-liquid-650)), `Arena::clear` for a body
standing there (the player's radius, height and step), and nothing but the hummer's own collision between the
door's point and the body's chest (a ray). A spot another character stands on, within `CROWD` (two body radii, 0.8 m, the
distance `collide` pushes two characters apart under: a body parked on the spot shoved the leaver 0.45 m when the first build was
checked) and on the same floor, is passed over while any other spot has ground (`Vehicle::exit_among`); if all are crowded
the first the ground accepts is taken, as a crowd never refuses the press. The body is set down there facing out
(`testtools::teleport`, its yaw's heading along the side's outward direction) with its health, weapons and items untouched. A
side with no spot hands the body to the other; with none on either, dry or since #650 wet, **the press is refused** (a hummer that has flooded
is never refused: it tries one more pass, and then ends the ride with the body where it is parked, [below](#vehicles-a-hummer-in-deep-liquid-650)), the ride goes on and
`BF_VEHICLE_LOG` says so (since #635 the HUD's message line says "No clear ground to get out on." for 3 s, and the spots round the hummer are tried before the refusal: [below](#vehicles-a-tilted-or-overturned-hummer-635); a ride started by the prompt or the hook
had an exit at its start, so this is a hummer moved or walled in since). The body's camera cuts back
looking at the door from the open side (`Exit::look`: the heading from the spot to the door's point, the
body facing the other way), with its wall test (`camera::cut_walled`), so the picture has the hummer and
its "Hold [X] to drive the hummer." in it: the body is back within reach. Since Vehicles 4 the ride's last view blends into that one
over half a second (play_vehicle_camera.rs `blend_back`).

#### The ends

In the order of the checks (`decide`, as the turret controller's): the controlled character isn't the
body any more (a hand-over); the hummer has left the world (taken out, or fallen under the world's floor,
Vehicles 3: the body stays where it is parked); a turret was taken over meanwhile (one session at
a time: a guard); the body died; the hummer was destroyed (the body comes out as for A, or stays parked
where no door has ground; since Vehicles 7, #559, the spot is beyond what the wreck's hanging doors reach, the body is put out unhurt (#649), and the hummer is swapped for its wreck a frame later, [below](#vehicles-7-a-hummers-damage-and-death-559)); A. Leaving the map ends the ride with it (`leave_map`). A ride that ends keeps its
session one more frame (`Session::ending`, the demo's: the body's camera is cut at once, `PARKED` is cleared in the
frame of the end so that frame's input, drawing and sight are the body's, and the session is dropped at the next frame's start).
That frame's picture is the camera as it was left: the ride's `place_view` writes nothing once the ride is left, so a turret's first view (a turret
taken over while aboard) and a hand-over's new character's camera, both made earlier in that frame, are not overwritten by the ride's
view for a frame, as the first build did.

#### Test hooks

* `BF_TEST_VEHICLE_ENTER=<s>[,<placement>][;<s>[,<placement>]...]`: at that sim time the player gets into the
  hummer of that placement name (`fv_hummer_0`, hashed, or `h_` and eight hex digits; without one, the
  hummer nearest the body across the ground from its hull), from wherever the body stands: the prompt's reach is the
  press's, not the hook's. Each entry fires once. A placement that isn't on the map, or a map with no hummer, prints "no usable hummer ... on this
  map: nothing" and changes nothing (checked: `BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_99` on sdm_e10, `=1.0` on e34); a hummer with no ground at either door (nor since #635 round it), wet ground since #650 counted, is refused as the prompt
  doesn't offer it ("no clear ground at either door or round it to come out on" since #635, under `BF_VEHICLE_LOG`), and so is a flooded one (#650: "the hummer is flooded: its engine is dead for good"
  with its placement named; without one the hook's nearest-hummer pick leaves it out: "no usable hummer anywhere on this map"); an entry that doesn't read is skipped with a warning.
* `BF_TEST_VEHICLE_LEAVE=<s>[;<s>...]`: presses the get-out at those times (under `BF_VEHICLE_LOG` one with no ride running says "the player isn't in a vehicle:
  nothing", and one during a cutscene "E / X pressed during a cutscene: nothing"; "A pressed ..." before #826). `BF_TEST_VB=6,<s>` is the same press by the
  pad's X (its first frame: #826; `BF_TEST_VB=36` was A's until then and gets nobody out now), and on the test map (`--test`) `BF_TEST_KEYS=<s>,e[,<hold s>]`
  by E (play_testtools.rs; the hold keeps it down, so `BF_TEST_KEYS="1.0,e,2.0"` by a hummer boards by E and holds it on through the ride's start)
  (the buttons: under the test tools' free camera or the map editor's flight they are held, E and Space being the camera's up, and only
  `BF_TEST_VEHICLE_LEAVE` presses, #680).
* `BF_VEHICLE_LOG=1`: once the arena is up and the clock has run, each hummer on the map (its name, place, facing,
  hull and what each side's exit is: the first spot `ground_at` accepts, or "blocked"); at each ride's start the
  vehicle, the body and where it parks, its health and weapon, the view's turn and the room the wall test
  leaves; the view's first frame (eye, look, pivot, boom, field of view); at its end how it ended, where the body
  came out and how many spots were tried on each side, health and weapon again; each refusal (a getting
  in or a get-out: "E / X refused ...", "A refused ..." before #826); a get-out or a hook's leave pressed under a cutscene ("E / X
  pressed during a cutscene: nothing"); and, once as it comes into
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
  BF_TEST_RSTICK="2.5,1,0,1.0" BF_TEST_VB=36,5.0`, 120 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): the hold completes and the ride starts at t 1.33 (the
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
  standing (until #559: it is swapped for its wreck now) and no prompt for it after (since #677 the two hits take 12.5 each and leave it at 75: destroy it with
  `BF_TEST_VEHICLE_DAMAGE="2.4,500,10"` instead, [below](#rounds-take-a-quarter-677)); `BF_TEST_DIE=2.0` ends the ride at t 2.00 with the body dead where it was parked;
  on m08_b (`BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_COMMAND=2.0:flint`) a hand-over to Flint through the
  menu ends the ride at t 2.67 ("the controlled character is another"), the camera on Flint, Tex left parked (the log's health 90 of 90 is Flint's, the
  controlled character's now). With
  `"BF_TEST_COMMAND=2.0:hawk:0.4;3.0:stand"` the menu opens at t 2.20 and Stand Ground is given at 3.07 with the ride still running and the view still the hummer's.
  Opening the map editor aboard (`--test`, `BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_EDIT=2.0`) ends the ride the same way at t 2.13 (the editor takes the characters out of the world, so the
  controlled one is another): the editor never has a ride to move a hummer from under.
* **The camera aboard** (the review's): `BF_TEST_COMMAND="2.0:flint:0.4;3.0:move;5.0:accept"` on m08_b aboard `fv_hummer_0` (`BF_TEST_RSTICK="3.2,1,0,1.2"` swings the view on after the cursor opens):
  the Move To cursor's centre ray reads the ride's view (round 2's numbers, before #630: the ray met the hummer, it now passes it): its point is (63.5, 23.6, 152.2), on the hummer's roof (hull top 21.22 + 2.27) under the ride's eye 9 m back and 4 m up
  at (69.9, 25.4, 158.6), where the same menu on foot gives (61.5, 23.0, 152.5), on the hull's near side, seen level from the body's eye; with the view swung first (`BF_TEST_RSTICK="1.2,1,0,0.7"`) the cursor
  takes another world point (678 at (66.0, 21.7, 156.0), where the unswung ride's takes 672). Accepting it orders Flint there and does not also get Tex out (the cursor's A is let go before the
  game's buttons read it, play_squad_menu.rs `menu_input`). The "[A] to get out." line is hidden while the cursor and the menu are up (frames 48 to 70 of the run have the cursor's own
  "Look to select position / accept / cancel" rows alone; the first build overprinted them) and back at frame 90. A full look-up
  (`BF_TEST_RSTICK="1.5,0,1,2.0"`, up positive, 75 frames) holds the pitch at its limit, +0.05 rad, and the hummer stays in the picture (the first build's +0.35 put the eye under the floor and the hull
  filled the frame).
* **A cutscene** (m08_b, `BF_SCRIPT=m08_b_boss_cam,2.5 BF_SCRIPT_LOG=1 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VB=36,3.6 BF_TEST_VEHICLE_LEAVE=4.0`, 100 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): the script's letterbox comes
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
  `BF_TEST_SELECT` is cut aboard (the keys 1-4, the menu's own, work); a refused A has a log line and no sound (since #635 a message on the HUD's message line); the crosshair is off aboard and nothing replaces it (its centre ray and the Move To cursor read the ride's view, a frame behind); enemies that knew the
  body keep it as a contact for 15 s (above); the door and the engine sound since #639 ([below](#vehicles-sound-the-hummers-engine-skids-knocks-and-doors-639)); the radar turns with the body, not the view; a hummer pushed against a wall at its back still
  gets the minimal boom the wall test leaves (a placeholder camera in a tight spot: Vehicles 4's, which hangs the view over the roof instead).
* **Found**: e16's `fv_hummer_5` is under the hilltop (the level places it so), so both of its sides are blocked and it can't be reached on foot: nothing to do with the ride.
  `BF_TEST_GOTO`'s autopilot overrides the camera's yaw every frame (`player.cam_yaw`), so a run that wants a particular on-foot view has to use the free camera (`BF_TEST_FREECAM`, which didn't engage on sdm_e10 in this ticket's trials: not looked into) or `BF_VIEW_AT`.
  The test tools' hooks (`BF_TEST_NPC`, `BF_TEST_EDIT` ...) run only under `--test` or `--edit`; a plain `BF_MAP` run ignores them without a word.

### Vehicles 3: drive the hummer (#555)

**The handling is the demo's own, invented.** The game drives nothing (below), so every number here but the game's
gravity, its steepest floor and the model's measurements is made up, the ticket's suggestions where it gives one, and each is a named const in `src/bin/play_driving.rs` whose
comment says "invented". The product owner judges how it feels.

`src/bin/play_driving.rs` is the whole of it (`plugin`: `drive` and `pose_wheels`, chained in the ride's schedule
`VehicleUpdate` after `control` and before the ride's view, play_vehicle_camera.rs `place_view`). It reaches the rest through small edits:
`play_vehicles.rs` (`Vehicle::rig`, the wheels and axles measured with the hull; `VehicleControl::riding`;
`Vehicle::rolling`, a hummer still rolling isn't got into; `ride_along`, the parked body carried beside the hummer;
`Vehicle::fallen`, a hummer under the world's floor is gone; #555's `place_view` turned the view with the hummer, Vehicles 4's follows its heading),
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
* Space held (#826, the product owner's; `Controls::stop`, checked before the pedals) is the brake alone, whichever
  way the hummer rolls: a full press's `BRAKE` plus the slope's pull that way, under `HOLD_SPEED` the hold, and
  never a pull, so it never reverses and wins over the throttle and the brake pedal (their pedals are off while it
  is held: [Vehicles: get out with E ...](#vehicles-get-out-with-e-the-chopper-on-space-and-shift-the-hummers-space-brake-826));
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
stops at them as at a wall (the ticket's "stops or pushes per a chosen rule": it stops), unless it is fast enough to
break them first (Vehicles 5, [below](#vehicles-5-impacts-557): from 3 m/s a breakable object it runs into is hit before
the hummer's move). Characters are not stopped by it: the hummer's own collision moves with it (`Arena::movable`,
made at its first drive, and `Arena::move_object` each frame it moves), so a character in its way is pushed out of
it as #553's sliding hummer pushes one ([maps/moving-objects.md](../maps/moving-objects.md)), and from 3 m/s it hurts
them (Vehicles 5). A destroyed, broken or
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
and the hook's, summed and held to -1..1. Nothing is read under a cutscene or while the Squad Command menu is up, and
**under the test tools' free camera or the map editor's flight the pad and the keys aren't** (#680, `Blocks`, `Held`, as the
player's controls on foot are held; before it W / A / S / D flew the free camera and drove the hummer at once, and the pad's stick,
which doesn't fly the camera, drove it too). `BF_TEST_LSTICK` and `BF_TEST_RT` push through the pad, so they are held with it;
`BF_TEST_DRIVE` still drives under the free camera, as the hooks that act as input drive the body on foot under it (the recipes
below that watch a drive from a free camera's top view). The hummer is still driven then, with nothing pressed: it coasts to a
stop (`COAST`) and holds; the free camera turned off, it drives again. **The ride's buttons are held the same way**: Space is the
free camera's up and Q its down, so under it (or the flight) A doesn't get out and Y doesn't right the hummer (`control`,
`Blocks::flying`; "A under the free camera or the editor's flight: nothing" under `BF_VEHICLE_LOG`); `BF_TEST_VEHICLE_LEAVE` and
`BF_TEST_VEHICLE_RIGHT` still press. Since #826 the get-out is E (the pad's X), E being the free camera's up too, and held there the
same way ("E / X under the free camera ..."), and **Space is the brake alone** (`Controls::stop`, the product owner's): held, it slows
the hummer at the brake's `BRAKE` (7.5 m/s², what cancels the slope's pull with it) whichever way it rolls, and holds it at a stop,
never reversing; it wins over W and S (their pedals, the triggers' and the hook's too, are off while it is held), and it is no push
(`Controls::asked`: it wakes nothing). Nothing new on the pad: the left trigger is the brake pedal as before, reversing at a stop.
The skid's brake measure counts it as the brake pedal (`Car::tyres`), and `BF_VEHICLE_LOG`'s step line says "Space (the brake alone)".
A Space held on after a menu's accept closes it (the pause menu's RESUME) brakes for as long as it is held: a little slowing, left
unguarded. Getting out (#554, by A until #826):
the handbrake then holds it. The view swings round it (the right stick and the mouse) and follows it: #555 added the
hummer's turn since the last frame to the view's; since Vehicles 4 the view hangs behind the hummer's heading with a
lag, its pitch following the slope, and the swing springs back
([below](#vehicles-4-the-driving-camera-and-the-hud-in-a-vehicle-556)).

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
* **The free camera holds the keys** (#680; the hummer at (20.2, -23), `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26`, `--test`, against main's `bf_main/bf_play_cb8377d.exe`): W pressed every frame by `BF_TEST_KEYS` from
  4.0 to 7.0 under `BF_TEST_FREECAM="3.5,20,30,-40,0,-30"` (off at 8.0) and again from 8.5 to 10.0, 165 frames. The free camera flies
  forward as on main; the hummer is not driven under it (no "is driven" line) and is first driven at 8.60, with the free camera off,
  where main drives it from 4.13 under the free camera and has it 27 m on by 8.0 (frames 124 and 140: back on the hummer where it
  stood; main's past the aircraft). `BF_TEST_DRIVE` under the free camera (`"1.5,0.5,0;2.3,-1,0;4.0,0.5,0"`, `BF_TEST_FREECAM` 4.0 to
  7.0, 150 frames) drives as on main: the same log, 0 of 150 frames differ. Vehicles 4's drive without the free camera: 0 of 180
  frames differ, the state lines in entity ids alone. The map editor's flight can't be reached in a ride (opening the editor ends it:
  Vehicles 2); `Blocks` holds the keys there by the same test.
* **A and Y under the free camera** (#680's second round, the same hummer, `--test`, the buttons pressed by `BF_TEST_VB`, as Space and Q
  press them: `BF_TEST_KEYS` presses a key in the frame's update, after the buttons are read, so it can't press a button): A
  (`BF_TEST_VB="36,3.0;36,5.0"`, free camera 2.0 to 4.0, 90 frames): "A under the free camera or the editor's flight: nothing" at 3.13,
  and the player gets out at 5.13; main's gets out at 3.13. Y on a hummer rolled onto its roof (`BF_TEST_VEHICLE_ROLL="2.0,180"
  BF_TEST_VB="10,4.0;10,6.5"`, free camera 3.0 to 5.0, 135 frames): nothing at 4.13, righted at 6.60; main's righted at 4.13. The
  hooks under the free camera (`BF_TEST_VEHICLE_RIGHT=4.0 BF_TEST_VEHICLE_LEAVE=7.0`, free camera 3.0 to 9.0, 150 frames): righted at
  4.00 and out at 7.00, as on main, 0 of 150 frames differ.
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
* **Not done**: hitting characters and breaking what it hits (Vehicles 5, done: #557, [below](#vehicles-5-impacts-557)), the AI (6, done: #558, [below](#vehicles-6-the-ai-and-a-driven-hummer-558)), damage and the wreck (7, done: #559, [below](#vehicles-7-a-hummers-damage-and-death-559)), the
  camera (4: the view only turns with it), the chopper (#562: its engine is the loop the hummer's now plays, [below](#vehicles-sound-the-hummers-engine-skids-knocks-and-doors-639)); the ground's material doesn't change
  the grip (the hummer's sounds are #639's, below); a liquid is something to it since #650 (it wades, slower the deeper, and stalls for good once the liquid is over its roof, or over a wheel hub in lava, [below](#vehicles-a-hummer-in-deep-liquid-650)); a driven hummer doesn't open what opens for a character
  (the body rides along but doesn't walk; not tried since), so sdm_e10's garage door has to be opened by someone walking
  to it first. A pickup in the bed isn't carried; a broken piece of cargo's remains stay where it broke. Getting out of a
  hummer that is tilted or on its side is #635's ([below](#vehicles-a-tilted-or-overturned-hummer-635)), with the righting of an overturned one. Reverse climbs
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

### Vehicles 4: the driving camera and the HUD in a vehicle (#556)

**This is the demo's own.** The game has no vehicle camera and no vehicle HUD (todo/vehicles-research/leads.md §2.4):
a game object's answer to the follow camera (0x15b260) is a camera on its origin that turns with it, nothing to
build a chase on. So the view is the follow camera's rig ([camera.md](../camera.md#a-driven-hummers-view-556-demo-own):
the leash, the height's dead zone, the boom's turn, the wedge's wall test, the distance's ease) on a pivot and a
turn of the demo's own, and the HUD borrows the turret's controls line and the health bar's look. **Every number
below is invented** and its const's comment says so.

`src/bin/play_vehicle_camera.rs` is the view (`place_view`, in `VehicleUpdate` after the drive; `blend_back`, which
play.rs `follow_camera` applies after a ride), `src/bin/play_vehicle_hud.rs` the HUD (`update`, after the view).
Small edits: `play_camera.rs` (`follow_chase` and its `ChaseRules`, `wall_test_in`, `Rig::hang`, `CUT_DISTANCE`
shared), `arena.rs` (`hull_triangles_except_all`),
`play_vehicles.rs` (the session holds the view's and the HUD's state; `Vehicle::drawn`, the model's box; #554's
view, swing and HUD line moved out and replaced), `play_itembox.rs` (no item box while the body is parked),
`play_hud.rs` (the tutorial bar picture's constants shared), `play_hints.rs` (`text_line`), `play_turret_hud.rs`
(`shadow_alpha` shared), `play_driving.rs` (`CARGO_SLACK` shared), `play_turret_gun.rs` (`Pad::look`'s doc) and
`play.rs` (the hand-back, given the controlled character). Code map rows:
camera.md's `FUN_000702a0`, `FUN_000718f0`, `FUN_00073710`, `FUN_00073970`, `FUN_00070090`, `FUN_00073f90` and
`0x15b260`; hud.md's `FUN_000b7050` and `0xca980`.

#### Why the view went inside the hull

The product owner saw the camera go inside the hummer while driving, the hull's insides stretched across the
picture. #554's view hung from a pivot 1.5 m over the hummer's origin: inside the cab (the hull's top is 2.27 m
over it). Its wall test left the hummer's own collision out but not what stands in its bed: mp8's `fv_hummer_0`
carries two fuel cans (objects 304 and 305, cargo since #555). Through a hard turn the wedge met them
(`BF_CAMERA_LOG=2` on main's build: triangles 1.7 to 1.9 m over the ground 2 m behind the origin, t 1.67 to 1.87)
and with no step clear the boom fell to the 0.4 m floor: the eye 0.4 m from a pivot inside the cab, so inside the
hull (main's frames 25 to 28 of the first recipe below). Any wall the wedge met that close did the same. The view
below hangs the pivot over the roof, leaves the cargo out of the wall test, pulls in by eighths and keeps a guard
round the hull last.

#### The view

* **The pivot** (`pivot_of`): over the middle of the box round the hummer's collision and its drawn model
  (`guard_box`: x -1.73..1.76, y 0.00..2.89, z -2.96..2.97 on sdm_e10's and mp8's), `OVER_ROOF` over the box's
  highest corner as the hummer stands, so a tilted hummer's raised corner lifts it: 3.49 m over a level hummer's
  origin. A boom going back and up from there keeps the eye outside the hull however short the wall test makes it
  (`the_boom_never_goes_under_the_roof_over_the_hull`).
* **Under a ceiling** (`hang_under`, round 2): a probe (`probe`: an upright square prism `SIGHT_ROOM` either way)
  goes straight up from `SIGHT_ROOM` over the collision's top under the pivot, as the hummer stands, tilted or
  not (`top_over`), to `HEADROOM` over the pivot (round 3; `CEILING_ROOM` before), against the follow camera's
  world (`Arena::hull_triangles_except_all`, `convex_meet`; halved to `SEARCH_TO`, `ceiling_among`). The first
  thing it meets is the ceiling: the pivot hangs `CEILING_ROOM` under it, or halfway between it and the
  collision's top when that leaves less; a ceiling higher than that leaves the pivot alone and only ducks the boom
  (below). Round 1 started the test at the drawn top, the antenna's 2.89 m, so a roof between it and the
  collision's 2.27 m wasn't seen, and lowered only the wanted pivot, which the leash and the height's dead zone
  then carried down late (up to 0.5 s, seconds for a drop inside its 0.25 m): the pivot rose through mp8's shed B
  roof. Now the pivot the rig hangs from is held under it at once and the dead zone starts again there
  (`camera::ChaseRules::ceiling`).
* **Over the tail** (`Over`, rounds 2 and 3): where the ceiling has left the view less than `ROOM_MIN` (the guard's
  and the sight line's, 0.55 m) over the collision's top at the middle for `DWELL`, and the tail has it, the view
  cuts to hang over the tail instead (`pivot_of` over the back face's middle): a hummer half through a wall, or
  jammed under a roof, is seen from behind its tail. It cuts back once the middle has `ROOM_SLACK` more than
  `ROOM_MIN`, or the tail has less than `ROOM_MIN` - `ROOM_SLACK` and no more than the middle; no cut comes
  within `DWELL` of the last, and a ride's first frame decides at once. Round 2 cut the moment the middle lost
  the room and the tail had it, and back the moment the tail lost it: the review found that a flat ceiling about
  0.55 m over the collision's top, under which the suspension bobs, could cut it to and fro, and a beam 2.44 to
  2.85 m up passed at 8 m/s cut it twice in about six frames; now the bobbing ceiling cuts once at most and the beam
  (the middle short of room for about 0.1 s) not at all (`a_squeezed_middle_hangs_the_view_over_the_tail` runs both at
  15 and 60 frames a second). With neither end's room it stays over the middle: the guard's hold keeps the last
  clear eye while it may (below), else the eye is squeezed where the guard leaves it.
* **The boom ducks under a ceiling** (`duck_for`, round 3): the chase's pitch is raised by as much as runs the
  wall test's wedge (its top `camera::WEDGE_TILT`, 5 degrees, over the boom) `SIGHT_ROOM` under the ceiling out to
  the boom's end, so the boom goes back under it rather than up into it; `HEADROOM` (3.03 m over the pivot) is
  where the wedge's top reaches behind a level hummer, so no higher ceiling can cut the boom. The duck deepens with
  a lag of `DUCK_IN` and comes back up with one of `DUCK_OUT`, but only while the higher view (the wanted pivot
  and the shallower duck) has at least the room the view has now (the rig's pivot and the duck as it is, the wall
  test's at both); otherwise the duck and the pivot's height are both held (`ChaseRules::ceiling` at the rig's
  pivot, never under `SIGHT_ROOM` over the collision's top), so a boom still under a roof the hummer has driven
  out of stays under it. The tester's r2_e10a drove under sdm_e10's dropship (object type h_1e50b5e0, its belly
  0.75 m over the collision's top): round 2's rising boom met the belly 0.37 m over the capped pivot, the wall
  test took it in to 1.25 m over three frames (eye steps of 4.1 and 4.55 m) and the view sat on the roof with the
  belly over it until 4.6 s; on the way out the pivot rose past the belly's edge beside the fuselage's flank and the
  boom met that. Now the view lowers behind the hummer as it goes under (the duck from 2.8 s, the probe's 3 m
  reach seeing the belly 0.2 s before the boom would meet it) and stays 10 m behind it, low, past the landing gear
  and out (round 3's frames below).
* **The rig** (`camera::follow_chase`): the follow camera's leash and dead zone on the pivot, its boom's turn and
  its ease out; the first frame, and a pivot 10 m from the last one, cut, with the wall test. A pull-in is the
  game's ease in (FUN_00070090 over `EASE_OUT` x `EASE_IN`, 0.14 s; a longer frame snaps), held so the eye is never
  further out than the sight line from the pivot leaves this frame (`sight_room`): the wedge's eighths pull in for
  what stands beside the boom too, and those now ease, where round 1 took every pull-in at once (mp8's
  `fv_hummer_2` at the ramp's foot: 10 to 6.25 m in one frame, the picture changed at once); what stands on the
  boom itself still pulls the eye in to its side at once.
* **The boom**: `DISTANCE` straight back along the view's turn, whose yaw is the chase's heading plus the
  look-around's and whose pitch is `PITCH` plus `SLOPE_FOLLOW` of the hummer's slope plus the look-around's, held
  within `PITCH_DOWN`..`PITCH_UP`. Behind a level hummer the eye is 9.8 m behind and 2.0 m over the pivot: 5.5 m
  over the ground, 2.6 m over the roof, the whole hummer in the picture's lower half. The field of view is the
  follow camera's (55.41 degrees vertical), the near plane 0.1 m.
* **The heading lags** (`LAG`): the chase's heading follows the hummer's front by a first-order lag, so a turn is
  seen from outside it; the slope follows with the same lag. Reversing, the view stays behind the hummer's front
  (the heading is the front's, not the motion's).
* **The look-around**: the right stick (cubed, `STICK_TURN` at a full push) and the mouse (the settings' turn and
  aim-invert) swing the view all the way round and up and down within the pitch's limits; `LOOK_HOLD` after they
  are let go it springs back (`LOOK_RETURN`, at most `LOOK_RETURN_RATE`: round 1's return brought a half turn back
  at about 500 degrees a second, now 172 at most, most of the way in about 1.3 s). Not read under a cutscene or a
  pause. **Held while the Squad Command menu or its Move To cursor is up** (`SquadMenu::up`): aboard, the cursor
  is on the ride view's centre ray (play_squad_menu.rs `find_point`; past the hummer's own collision since #630), and round 1's spring back slid it back 0.6 s
  after the stick was let go.
* **The wall test** (`camera::wall_test_in`): the follow camera's wedge, `STEPS` of eighths of the boom where the
  game's tries 0.75 and 0.5, the game's 0.4 m `FLOOR`, and the hummer's own collision and its cargo left out
  (`own_objects`: what play_driving.rs's body leaves out of its contacts, `CARGO_SLACK`).
* **The guard** (`out_of_hull`): last, an eye inside the box grown by `GUARD` is put out through its nearest face
  (not its floor) that leaves it in the pivot's sight (`in_sight`) and a near plane's room under the ceiling over
  the pivot (round 1 could push it up into a ceiling within `GUARD` of the roof); then the collision's own grown
  box's faces. One only in the drawn model's margin (by the antenna) tries its nearest face alone. An eye the wall
  test left at its floor is first kept in the pivot's sight. Where nothing will do and the eye isn't clear of the
  collision (`clear_of`), the chase holds its last clear eye (`hold`) while the hull hasn't reached it, the pivot
  still sees it (`in_sight`) and it is no further from the pivot than `DISTANCE` (round 3: round 2's hold had no
  limit, so a held eye could be left behind a moving hummer or behind a wall); the chase keeps only an eye that is
  clear, and with none to hold the eye stays where the guard left it, squeezed. An eye on a face of the collision's grown box,
  where the guard puts one, is clear (`CLEAR_SLACK`: the box round the drawn model shares the collision's back face,
  and round 2's strict test read an eye the guard had just put on it as inside 98 times in 200 in
  `the_eye_is_put_out_of_the_hull`'s sweep, so the hold put a stale eye in its place).
* **The blends**: the ride's first frame starts from the view the body's camera left and blends into the chase
  over `BLEND_IN`; a ride left with the body set down beside the hummer blends from its last view into the body's
  follow camera over `BLEND_OUT` (`blend_back`). A smooth step on the place, the turn slerped, the eye kept in
  sight of the pivot of the view it blends into (`in_sight`: nothing of the world within `SIGHT_ROOM` of the line
  from the pivot, or the eye is pulled in toward it) and guarded. A start more than `BLEND_REACH` away, or out of
  that pivot's sight, cuts (`BF_TEST_VEHICLE_ENTER` into a hummer across a map's fences). The hand-back ends where it
  is if another character is controlled (`Player::who`) or the body's view jumps more than the follow camera's
  10 m cut (`camera::CUT_DISTANCE`: a teleport); round 1 carried it across.
* Not written over a cutscene's camera, the test tools' free camera or the map editor's flight; the sound system
  hears from its eye. The radar turns with the body's view, not this one (not changed).

| Const (play_vehicle_camera.rs) | Value | What |
|---|---|---|
| `OVER_ROOF` | 0.6 m | the pivot over the box's highest corner |
| `DISTANCE` | 10 m | the boom |
| `PITCH` | -0.2 rad (11.5 degrees down) | the view's pitch behind a level hummer |
| `SLOPE_FOLLOW` | 0.5 | the share of the hummer's slope the pitch takes |
| `PITCH_DOWN`, `PITCH_UP` | -1.2, +0.15 rad | the pitch's limits (the look-around's) |
| `STICK_TURN` | 2 rad/s | the right stick at a full push, cubed (#554's) |
| `LAG` | 0.35 s | the heading's and the slope's lag: 13.7 degrees behind at 40 degrees a second at 60 fps, 12.4 at the captures' 15 |
| `LOOK_HOLD`, `LOOK_RETURN` | 0.6 s, 0.3 s | the look-around held, then its spring back's time constant |
| `LOOK_RETURN_RATE` | 3 rad/s | the spring back at most |
| `STEPS` | 0.875, 0.75 ... 0.125 | the wall test's steps |
| `FLOOR` | 0.4 m | the wall test's floor: the game's (0x3f7f18) |
| `GUARD` | 0.35 m | the eye kept this far outside the box |
| `BLEND_IN`, `BLEND_OUT` | 0.6 s, 0.5 s | the blends |
| `BLEND_REACH` | 25 m | a start further off cuts |
| `SIGHT_ROOM` | 0.2 m | the room round a line of sight (the blends', the eased pull-in's, the guard's faces); the ceiling probe's half width and how far over the collision's top it starts |
| `CEILING_ROOM` | 0.6 m | the pivot under a ceiling at most |
| `SEARCH_TO` | 0.02 m | the ceiling's and the sight line's searches |
| `ROOM_MIN` | 0.55 m | `GUARD` + `SIGHT_ROOM`: less room under a ceiling over the middle hangs the view over the tail |
| `ROOM_SLACK` | 0.25 m | the more the middle needs to take the view back, and the less the tail may have before it goes back |
| `DWELL` | 0.25 s | the middle short of room this long before the view goes over the tail; no cut within it of the last |
| `HEADROOM` | 3.03 m | how far over the pivot the ceiling probe looks: the wedge's reach at the boom's end behind a level hummer |
| `DUCK_IN`, `DUCK_OUT` | 0.1 s, 0.35 s (`LAG`) | the boom's duck under a ceiling: its lags deeper and back up |
| `CLEAR_SLACK` | 0.001 m | a point this far inside the collision's grown box is still clear of it (on a face) |

**No depth fade under the ride's view** (#648). The ride's view is a follow camera on the hummer, which isn't a character, so
it is treated as the turret's is (FUN_00116340 gives 1 for a follow camera whose target isn't a character; [camera.md](../camera.md)):
`fade_bodies` passes `body_alpha` a false `follow_view` while `vehicles::parks` and `vehicle_camera::picture_shown` (the ride's own
state: placed, its 0.6 s blend in from the body's view over or a cut, not ending; during the blend the fade is as on foot). It does not
read `Chase::picture` (what `place_view` wrote to the camera last frame), which was false on the first frame after a script camera
handed back and let the fade through for it. Demo-own, as the ride's view is. The flag lags the picture by a frame at the cut-in and
at the blend's end (`fade_bodies` runs in `Update`, before `VehicleUpdate`: [camera.md](../camera.md)).
The 0.5 s blend back to the body's camera (`blend_back`) after A, or after a wreck with an exit, fades as on foot too: the ride's last frame is `ending`
(`picture_shown` is false) and after it the session is gone and the body is released (`parks` is false).

#### The HUD in a vehicle

* **The body's HUD stays** (the bars, which go down in the seat as they do on foot, the radar and the portraits, the weapon panel:
  its loadout is what it gets out with), without the crosshair (#554) and, since this ticket, without the item
  box while the body is parked (play_itembox.rs: its items can't be used or changed aboard; the demo's choice).
* **The hummer's health**: a bar in the health bar's own look, one channel cut from the tutorial's picture of the
  health and stamina frame (its top edge and health channel, rows 12-31, over its bottom edge, rows 44-50), glass as
  that frame is, the health bar's red fill at the characters' 1.66 units a hit point (`hud::BAR_PER_HP`,
  FUN_000b7050; held to `BAR_FULL`, the game's 249-unit bar, at most: the demo's choice), "Hummer" beside it in the
  hint lines' font, centred `BAR_GAP` (4 units)
  over the leave line. sdm_e10's and mp8's hummers have 100 hit points: a bar of 166 units at (272, 393), the frame
  at (263, 383) on the 640 x 480 screen. It reads the hummer's hit points as shots and blasts leave them
  (`Scenery::hit_points`); full is the more of its type's and what it had as the ride started.
* **The leave line**: #554's "[A] to get out." in the turret's controls line's place, now drawn here; "[X] to get out." since #826
  (the X glyph is as wide as the A's, so the lines stand where they stood).
* **The HUD off** (`hud::HudOff`: `BF_NO_HUD` or the HUD setting off): no bar; the leave line stays, as the
  turret's controls line and the hint lines do (#478's rule: what tells the player how to get out isn't the HUD).
  Round 1 drew the bar regardless.
* **The flash and the blink** (#663, the product owner's call of 2026-12-10: the bar widget's rules, which the character bars
  follow, on the hummer's): a hit flashes the fill toward white, 1.0 on a fall and 0.5 on a rise of its hit points, fading 0.5 a
  second (`FUN_000b7850`, `FUN_000b75a0`, `FUN_000b73d0`; the bar's first frame doesn't flash); at or under a quarter of its full
  (`FUN_000b6cc0`'s +0x68) its frame blinks red and glass, about a second each (`FUN_000b76c0`'s wave, `0xb71d0`'s red as the
  demo's character frames have it). With the HUD off neither shows. See
  [a damaged hummer shows it](#vehicles-a-damaged-hummer-shows-it-663).
* **The fade**: both fade in over 1 s as the turret's controls widget does (0xca980); hidden while the Squad Command
  menu or its Move To cursor is up, in the map editor's edit mode and under a turret's HUD; the letterbox fades it
  with the rest of the HUD. The ride's end removes it; back on foot the HUD is as before.
* **Under the OPTIONS screen over the paused game** it is hidden by its own `update` (`HudHidden::off_screen`), not
  kept and given back with the HUD's other roots, and is back in Back's frame (#514 and its re-review:
  [pause-menu.md](pause-menu.md) "The items", "The HUD goes under the screen").
* `LABEL_GAP` (6 units), `LABEL_DROP` (1), the rows cut and the words "Hummer" and "to get out." are the demo's own.

#### Test hooks

* `BF_CAMERA_LOG=1` while a ride runs: a `vehicle camera:` line every 0.05 s: the time, the hummer and its origin,
  `heading` (its front's, degrees), `chase` (the view's) and `lag` (the difference), `look` (the look-around's yaw
  and pitch), `slope`, `want` (the pivot wanted) and `piv` (the leashed one), `cam` (the eye written), `d'` (the
  boom wanted), `target` and `d` (the wall test's room and the eased boom), `wall` (1, the step or floor),
  `local` (the eye in the hummer's frame: +y up, +z behind), `over roof` and `behind tail` (that eye over the box's
  top and past its tail), `out` (the guard's push, m), `held` (the last clear eye held), `blend` (the blend in's
  weight, 1 once done) and `over tail` while the view hangs over the tail; `ceil` after `want` is the ceiling found
  over the pivot (world y, `-` for none). "the view cuts to hang over the hummer's tail / middle: the room under a
  ceiling over its middle .. m, over its tail .. m" when it moves. Each frame of a hand-back: "the hand-back at ..
  of 0.5 s: weight .., cam .. (the body's ..), pulled in .., out .."; "the hand-back cuts" when it does, "the
  hand-back ends at .. s: another character is controlled / the body's view jumped" when it stops early. `=2` also
  prints the triangles the wedge meets.
* `BF_VEHICLE_LOG=1`: the ride's first view ("view: eye .., pivot .., boom .. of 10, blending over 0.6 s from the
  body's view" or "cut (the body's view too far off / out of the pivot's sight)", and the objects the wall test
  leaves out), the HUD made ("HUD: health 100.0 of 100.0 (its type's 100.0), the bar 166.0 units at [272.0, 393.0],
  the frame at [263.0, 383.0], the leave line under it", or "no bar (the HUD is off)") and each change of the hit
  points it shows.
* Used with them: `BF_TEST_VEHICLE_ENTER`, `BF_TEST_VEHICLE_LEAVE`, `BF_TEST_DRIVE`, `BF_TEST_RSTICK` and
  `BF_TEST_MOUSE` (the look-around), `BF_TEST_HIT` with `BF_TEST_HIT_ANY` (the bar: 50 ballistic a hit on the
  breakable nearest the body, the hummer; 12.5 of its hit points since #677), `BF_TEST_MOVE_OBJECT` (open ground, a shed), `BF_TEST_COMMAND` with
  `BF_SQUAD_MENU_LOG` (a Move To aboard), `BF_TEST_SELECT` (a hand-over during the hand-back), `BF_NO_HUD`.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_CAPTURE` at 15 fps, `BF_VEHICLE_LOG=1 BF_CAMERA_LOG=1`,
the frames looked at.
* **The report's drive** (mp8, `BF_TEST_GOTO=0,0,0,0 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_DRIVE="1.5,1,1;4,1,-1;6.5,-1,1;8.5,1,0"`, 150 frames): main's build (c6b9baa) shows the hull's insides on
  frames 26 and 28; this one has the view behind and over the hummer through the hard turns, the crash and the
  reverse: `out` 0 on every line, the eye 2.0 to 3.2 m over the roof; the hangar's legs pull the boom in to 6.25 m at
  8.7 to 9.7 s and it eases out after. The ride starts with a cut ("the body's view out of the pivot's sight": the
  hook brings the player in from 27 m away; the first build blended through the map's fences, frames 17 to 19).
* **In and out in the garage** (sdm_e10, `BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, 90 frames): the blend in from the body's view (frames 15 to
  24), under the garage's roof the pivot where a level hummer's is (the ceiling higher), the boom at 7.5 m (step
  0.75: the shut roller door), the eye 4.4 m behind the tail; the blend back to the body's camera (frames 45 to 53),
  `pulled in` and `out` 0.
* **Reversing out of the garage into its wall** (sdm_e10, `BF_TEST_GOTO=47.2,-27.8,52,-28 BF_TEST_VEHICLE_ENTER=3.0
  BF_TEST_DRIVE="5.5,-1,0;8.5,0,0;9.5,1,-1" BF_DOOR_LOG=1 BF_TEST_VEHICLE_LEAVE=13.0`, 225 frames): the boom out to
  10 m once the door is up (t 4.0), the view behind the hummer as it backs out through the doorway (frames 102 to
  126), the turn at full lock (lag up to 10.8 degrees) into the garage's outer wall (frames 165 to 189), the leave
  and the blend back (frames 195 to 202).
* **Straight, a turn, reverse, the look-around and a hit** (sdm_e10's open ground,
  `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;3.5,0.5,-1;9.0,-1,0;11.5,0,0"
  BF_TEST_RSTICK="12.0,1,0,0.8;14.5,0,1,0.6" BF_TEST_HIT=6.0 BF_TEST_HIT_ANY=1 BF_TEST_VEHICLE_LEAVE=17.0`, 285
  frames): straight up to 10.4 m/s, lag 0, the eye 9.8 m behind and 5.5 m over the origin; turning at 39 to 40
  degrees a second the lag holds at 12.3 to 12.4 degrees (frames 55 to 85 show the hummer's flank); reversing at
  5 m/s the view stays behind the tail (lag 0); the push right swings the view 91.7 degrees right (2 rad/s for
  0.8 s), holds 0.6 s and is back to 3.3 degrees by 14.33 (frames 185 to 215); the push up tilts it 20 degrees to
  `PITCH_UP`, the eye 0.75 m under the roof's height and 6.9 m behind the tail, and back (frames 218 to 250); the hit
  at 6.0 takes the bar from 166 to 83 units ("health 50.0 of 100.0", frames 85 and 100); out at 17.0, the HUD as on
  foot, the item box back (frame 270).
* **A full-lock circle** (sdm_e10, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,22.34,10,94.6 BF_TEST_GOTO=14,10,14,10
  BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,0.4,-1"`, 210 frames): a lap and a half at 6 m/s
  and 37 degrees a second, the lag 11.4 to 12.0 degrees all the way (11.75 expected at 15 fps), the boom 10 m.
* **A slope and a wall** (mp8's `fv_hummer_2`, `BF_TEST_GOTO=0,0,0,0 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2 BF_TEST_DRIVE="1.5,1,0;9,-1,0"`, 195 frames): down the 16 degree ramp (the
  slope followed to -16.9 degrees) into the wall at its foot and the reverse from 9 s (on this ticket's base, before
  #636, reverse holds there); the walls round the foot pull the boom in to 6.25 to 8.6 m, the eye stays 1.6 m over
  the roof and 5.3 m behind the tail; `out` 0.
* **Never in the hull**: over these six rides' 999 logged lines (`local` against the box round the collision and the
  model) the eye was never nearer the hummer's box than 1.08 m (the garage's blend in) and the guard never moved it.

Round 2 (the review's and the tester's findings), the same flags:
* **A low roof** (mp8's shed B: `BF_TEST_GOTO=0,0,0,0 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,-15,-4,122.8 BF_TEST_DRIVE=2.0,1,0`, 120 frames, and `2.0,0.3,0`, 180): the hook
  puts the hummer half through the shed's back wall (the shed is one body, object 62) and its left side into the
  left wall, its collision's top 0.08 m under a shelf. Until t 2.13 the pivot hangs 0.6 m under the roof (`ceil`
  22.82 to 22.56), the eye at the wall test's floor over the hummer's middle looking out through the shed's door
  (frames 26 to 31). The drive pushes it back into the wall's top and rears it (up to 17 degrees): at t 2.2 the
  middle's room is 0.2 m and the view cuts to hang over the tail, out behind the shed, the tail under the eave
  (frames 32 to 43); at 2.93 the hull is through the roof, no ceiling is over the middle, and the view cuts back,
  the hummer seen rearing out through the roof (frames 44 to 56). At 0.3 the same cuts come at the same times, and
  the hummer, pushed out behind the shed, settles there with the view behind it (frames 64 to 179). No frame is in
  or on the roof (round 1's frames 35 to 40 were filled with its slab) and none in the hull: over both runs' 316
  lines the eye comes no nearer the box than the guard's 0.35 m (t 2.07, `out` 0.12), no `held`.
* **A Move To aboard** (m08_b: `BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_COMMAND="2.0:flint:0.4;3.0:move;7.0:accept"
  BF_TEST_RSTICK="3.2,1,0,1.2" BF_SQUAD_MENU_LOG=1`, 120 frames): the push swings the view 137.5 degrees right; with
  the cursor up the look holds there for 2.1 s, to the accept, and the cursor stays on point 680 (80.0, 22.6,
  156.0) from the swing's end to the accept, which sends Flint there; the spring back starts 0.6 s after it. (The
  squad menu's log and `BF_TEST_COMMAND` run on a clock 1.07 s ahead of the camera log's sim time.)
* **The eased pull-in** (mp8's `fv_hummer_2`, `BF_TEST_DRIVE="1.5,1,0"`, 225 frames): at the ramp's foot (t 6.53)
  the boom comes in from 10 to 6.25 m over three frames (8.26, 6.59, 6.25: frames 97 to 99), where round 1 took
  it in one; `out` 0.
* **The HUD off** (the open-ground recipe's start with `BF_NO_HUD=1`, 45 frames): no bar ("no bar (the HUD is
  off)"), the leave line there (frames 40 and 44).
* **A hand-over during the hand-back** (m08_b as above with `BF_TEST_VEHICLE_LEAVE=3.0 BF_TEST_SELECT=2,2.6`, 70
  frames): control can't pass aboard, so Hawk takes over 0.47 s into the hand-back: "the hand-back ends at 0.47 s:
  another character is controlled", and frame 52 cuts to Hawk's view. Her view is more than 10 m off, so the
  jump's end holds on that frame too; a teleport alone during a hand-back wasn't tried.
* **No change elsewhere**, against main's build (`bf_main/bf_play_c6b9baa.exe`), `capture_diff.py frames`: e34
  standing (75) and running (75), Flint's scope on e34 (`BF_CHARACTER=1 BF_TEST_SCOPE_PRESS=1.5,2.5,3.8`, 75), a
  death on e34 (`BF_TEST_DIE=2.0`, 90), the tutorial (90), sdm_e34 (75), m03_b's turret take-over (70) and sdm_e10's
  walk past the hummer to the garage (`BF_TEST_GOTO=47.2,-27.8,58,-28.5`, 120): 0 differ in each. Round 2, the same
  eight against `bf_main/bf_play_30592cb.exe` (this branch has main's 30592cb merged): 0 differ in each.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on e34 for both builds, sorted: the same 689 lines but `VehicleUpdate`'s
  4 and 5 (`vehicles::place_view` and `vehicles::hud_line` now `vehicle_camera::place_view` and
  `vehicle_hud::update`, in the same places); `Update`'s order unchanged. Round 2 against 30592cb's: the same (696
  lines, those two the only ones that differ).
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 153 passed (1 ignored),
  `bf_play` 995 (1 ignored) in round 2, among them the view's 11 (`the_pivot_is_over_the_highest_corner`,
  `a_squeezed_middle_hangs_the_view_over_the_tail`, `the_eye_is_put_out_of_the_hull`, `the_top_follows_the_tilted_box`,
  `a_ceiling_is_found_over_the_pivot`, `the_boom_never_goes_under_the_roof_over_the_hull`,
  `a_steady_turn_is_seen_lag_behind`, `the_look_around_springs_back` (the rate's cap too),
  `the_sticks_and_the_mouse_swing_the_view` (#554's, moved), `a_blend_runs_from_one_view_to_the_other`,
  `a_hummer_on_its_nose_has_no_heading`), play_camera.rs's `a_chase_is_held_under_a_ceiling_and_eases_in` and the
  HUD's 2 (`the_hud_fades_in_over_a_second`, `the_bar_is_laid_out_over_the_line`).

Round 3 (the review's and the tester's findings, main's 566a643 merged in), the same flags:
* **Under sdm_e10's dropship** (the tester's r2_e10a: `BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0`, `BF_TEST_DRIVE` its schedule, which starts
  `1.5,1,1;3.5,1,1;6.0,1,-1`, 420 frames): at 10 m/s the probe meets the belly at t 2.8, 1.3 m over the pivot; the
  duck rises to 16.2 degrees by 3.47 (the view 4.7 degrees up), the pivot is held at 19.21 from 3.53 to 4.53 while
  the hummer comes out beside the fuselage's flank, and the duck eases out from 4.6 (2.4 degrees at 5.2). The boom
  stays at 10 m but for an eased dip to 8.75 m at 4.2 (the landing gear's leg). Frames 38 to 73 show the view going
  down behind the hummer as it goes under, the belly across the top of the picture, the landing gear passing on the
  left, and out, where round 2's frames 44 to 52 jumped to just over the roof. The eye's worst step beyond the
  hummer's from 2.8 to 5.2 s: 1.13 m at 4.2 (round 2: 3.87 and 3.45 m at 3.27 and 3.2).
* **The grey column** (the tester's r2_e10b: as r2_e10a with `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,22.34,10,94.6
  BF_TEST_GOTO=14,10,14,10` and its own schedule, frames 202 to 207, t 13.80 to 14.0): still there, and not the
  camera's (Found, below). The duck under the dropship's wing (up to 3.8 degrees at 11.67 to 11.87) moves the eye
  at most 0.38 m from round 2's.
* **Shed B** (round 2's recipe at 1 and at 0.3): the cut to the tail now comes `DWELL` after the middle lost its room,
  at 2.467 (round 2: 2.2), and back at 2.933, at both speeds. From 2.2 to 2.4 the eye is squeezed 0.10 m over the
  collision's top under the shelf (out 0: the guard has no face to use, and the last clear eye, over the shelf, is
  out of the pivot's sight, so it isn't held): frames 32 to 35 show the hummer's roof with the shelf's edge, then the
  cut (frame 36). No `held` line in any of round 3's runs.
* **The guard's slack**: `the_eye_is_put_out_of_the_hull`'s sweep of 200 hummers placed and turned, an eye put out
  through the back face the two boxes share: round 2's `clear_of` read it as inside 98 times, now none.
* **The tester's other rides** (round 2's batch: sdm_e10's garage, m08_b's `fv_hummer_0`, `_6` and `_3`, mp8's
  `fv_hummer_1`, `_2` and `_3`, 420 frames each): no ceiling within `HEADROOM` and no duck on any line, and the eye
  within 1 mm of round 2's on all 428 lines of each; round 2's eased pull-in recipe the same (233 lines). So the
  pull-ins of the tester's item C are unchanged and stay the game's ease (FUN_00070090, the rig's bullet above):
  `fv_hummer_2` at the ramp's foot 10 to 8.26, 6.59 and 6.25 m (t 6.53 to 6.67, the eased pull-in recipe),
  `fv_hummer_1` under the hangar's legs 10 to 7.10, 3.74 and 2.54 m (t 3.87 to 4.0, an eye step of 3.84 m).
* **No change elsewhere**, against main's 566a643 (`bf_main/bf_play_566a643.exe`): the same eight recipes, 0 differ in
  each. **The schedules** on e34: 701 lines each, sorted, the same but `VehicleUpdate`'s 4 and 5 (as above);
  `vehicle_sound::hum` stays after the view (6); `Update`'s 318 lines in the same order.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test --lib --bins`: the library 170 (168 passed,
  2 ignored: main's, "needs the game's data"), `bf_play` 1033 (1032 passed, 1 ignored), none failed. The view's
  tests now 13: `a_squeezed_middle_hangs_the_view_over_the_tail` rewritten for `Over` (at 15 and 60 frames a
  second: the dwell, the slack at both ends, no cut within `DWELL`, the bobbing ceiling and the beam),
  `the_eye_is_put_out_of_the_hull` with the sweep, and two new: `the_boom_ducks_under_a_ceiling` and
  `the_last_clear_eye_is_held_within_limits` (`hold`).

* **The depth fade** (#648; `BF_MUTE=1 BF_BACKGROUND=1`, 75 frames, main's 5682563 against this build): sdm_e10 `BF_TEST_GOTO=47.2,-27.8,60,-27.8
  BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_FULL_SQUAD=1 BF_ROUTE_LOG=1 BF_TEST_WARP="1.5,brutus,44.4,-29.8,,18.5;1.6,..."`
  (the warp repeated every 0.1 s to 4.4 s: Brutus beside the body's camera, in the ride's picture right of the hummer). Main shows
  the hummer's black body through his legs and chest (he is faded); this build shows him solid. The first frame that differs is 23,
  the first after the blend. Across a cutscene (m08_b, `BF_SCRIPT=m08_b_boss_cam,2.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_FULL_SQUAD=1`, 270 frames, the script's hand-back at 16.73 s): no fade on the first frame after the hand-back (a temporary
  print of `follow_view`; the picture shows no mate there, one is too far from the body's camera to be faded: [camera.md](../camera.md)).

#### Guessed, not done, found

* **Guessed**: every number in the table and the HUD's (invented); the bar's look (a cut of the tutorial's picture);
  the item box off aboard; the view over the tail where a ceiling leaves no room over the middle, and the spring
  back's cap (round 2: the tester's "snappy" return, for the product owner to judge); the boom's duck under a
  ceiling and the pivot's height held with it (round 3, the demo's own: the game's follow camera only pulls in; its
  look under sdm_e10's dropship, the view 4.7 degrees up behind the hummer, is for the product owner to judge) and
  the dwell between the middle and the tail.
* **Not done**: the radar turns with the body's view; the first frame aboard still has the body's crosshair and item
  box (the HUD's systems run before the ride's in the frame of the take-over); the ride's HUD goes at once on leaving
  (no fade out, as the turret's); a hummer on its side or roof (the pivot follows its highest corner: seen in #635's runs, the view over the hummer on its side and its roof and through its righting, with nothing amiss in the frames; not measured).
  The move between the middle and the tail is a cut each way (a blend between them would pass through the roof
  that caused it); a hummer with no room under a ceiling at either end is seen over its middle, from the last
  clear eye while the guard's hold allows it (the hull hasn't reached it, the pivot sees it, within `DISTANCE`),
  else from where the guard leaves the eye, squeezed (neither tried in the demo: no recipe found jams a hummer under
  a roof at both ends; `the_last_clear_eye_is_held_within_limits` runs the hold's rules with a stand-in hull and
  sight); the hummer still sits low in the picture with the HUD over its rear (the tester's note, left for the
  product owner). Since round 3's dwell a hummer jammed under a shelf is seen from just over its roof for `DWELL`
  before the view goes over its tail (shed B, frames 32 to 35, where round 2 cut at once).
* **Found (round 3)**: sdm_e10's dropship, object 134 (type h_1e50b5e0, at (48.44, 16.96, 32.87)), is drawn well
  outside its collision (body 363, 856 triangles). In the tester's r2_e10b at t 13.80 to 14.0 its drawn hull
  (materials h_ea6cb22f and h_f165e395) is 0.0 to 0.5 m from the eye and crosses the line from the pivot 0.42 to
  1.08 m from the eye, while the nearest of its collision's triangles is 1.45 to 2.05 m away and none crosses that
  line. The wall test and the sight line test the collision, as the game's camera does (FUN_000718f0), so nothing
  pulls the eye in and the grey column (a part of the drawn hull) fills frames 202 to 207. Nothing leaves it out of
  the test (`own_objects` is the hummer's object 131 alone). The data's, not the camera's: not fixed.
* **Found (round 3)**: m08_b's tree, object 326 (type h_e5c8065b, the tester's acacia), has a collision (body 523,
  52 triangles, 111.55..115.31, 27.39..32.37, 192.98..194.74) that stops 5.0 m over its base, under a crown drawn
  higher. In the tester's r2_m8b6 (`fv_hummer_6`) at t 12.9 to 13.4 the eye, 5.8 to 6.3 m over the tree's base,
  passes through the drawn branches with nothing of the collision in reach. The data's, as the dropship's.
* **Found (round 2)**: `BF_TEST_MOVE_OBJECT` puts a hummer wherever it is told, through walls: the shed B recipe
  leaves it half through the shed's back wall and into its left wall, and the drive then pushes it out backwards
  and up through the roof (t 2.2 to 3.4). The driving's own (#555), not the camera's.
* **Found**: after a leave under `BF_TEST_GOTO` the body's camera keeps the hook's yaw, not the leave's look at the
  door (`Exit::look`), so where the hook's yaw points the boom into the hummer the body's view sits at the wall
  test's 0.4 m floor behind its head (the open-ground recipe's frames 260 to 284: yaw 0, the hummer behind the
  body; `BF_TEST_GO_AT` doesn't lift the hold, #554's found). The hummer is still drawn dark out in the open
  (#555's).

### Vehicles sound: the hummer's engine, skids, knocks and doors (#639)

**The game's hummers make no sound, so every sound here is a stand-in from the game's own libraries.** The knocks follow the
game's rule for physics bodies that strike each other; the engine's, the skid's and the doors' rules are the demo's own,
invented, and each says so in its comment. The product owner judges by ear (the recipe is in
[sounds-and-test-hooks.md](sounds-and-test-hooks.md), "The hummer's sounds").

`src/bin/play_vehicle_sound.rs` is the whole of it (`plugin`: the system `hum`, in the ride's schedule `VehicleUpdate` after
the view's `place_view`, play_vehicle_camera.rs since #556, so no other schedule's order moves). It reaches the rest through small edits: `bf/audio.rs` (`Surface::collisions`:
the world materials' collision pairs, which the demo had not read), `bf/character.rs` (`Game::sound_bank_from`,
`Game::load_sounds_from`, `Game::borrowed_sounds`: a sound read from another level's libraries), `play_driving.rs` (`Car` notes
each substep's impacts and the tyres' work: `Knock`, `Squeal`, `Driving::hear`), `play_vehicles.rs` (`Session::end` kept for the
leave's door, `VehicleControl::ended`, `Vehicle::driver_door`), `play.rs` (the module; `load_map` reads what a hummer map lacks;
`end_play` forgets the state). Read from default.xbe, statically (rows in [code-map/sound.md](../code-map/sound.md)): the knock
rule 0x16a7f0, its pair lookup 0x16abb4, the world-material record's table 0x1a9d70 and its loader, and the voice's mix-bin call
0x181c40 (and the vector length FUN_002b67e0, in [code-map/other.md](../code-map/other.md)); and from the data
(`todo/drafts/hummer-sound.md`, the analyst's draft of the ticket).

#### What the real game does

* **Nothing for a hummer** (data): `fv_hummer` has no `sound-name`, no base sound and no attached effect, none of its 25
  placements has a sound-trigger, and it never moves (a type-2 object that FUN_001590a0 leaves off the moving list), so the
  knock rule below never fires for one. There is no engine, idle, tyre, skid or car-door wave in any bank.
* **The knock rule for physics bodies** (0x16a7f0, likely: read statically; slot 0 of vtable 0x39a7f8, the world's collision
  listener, made at 0x16a2ba). The contact's relative speed v = its vector's length (FUN_002b67e0); **nothing at 3 m/s or
  under** (0x39a848); both bodies' owners must be of kind 0 or 2 (an owner of kind 0xa ends it), and an owner of kind 0 whose
  object has +0x26 bit 6 needs its type's +0x138 at **0.5 or more** (0x3a4f74: only for kind 0, 0x16aacc-0x16aad7 skip it for
  kind 2; a hummer has no such check in the demo); the intensity is min(1, (v - 3) / (40 - 3)) (0x3a5510 = 40); the pair is the
  first body's world-material record's table (+0x214, 27 pairs of 0x18 bytes: the other's id, the effect type, four sound ids)
  at the other's id; with all of the listener's 16 effect slots busy it returns there, before the pick (0x16abe4-0x16abfe
  against 0x16ac5d), so no effect, no sound and no draw; **one of the pair's four sounds** (FUN_0012af30: one step of the shared
  LCG at 0x46cfd8, its low two bits) **plays at the contact point at the volume intensity + 0.2** (0x3a4f90; the mixer clamps at
  1, so full from 32.6 m/s) **and a pitch of U[0,1) x 0.7 - 0.35 octave** (FUN_00233b90; 0x3a5154, 0x3a5478), at once through
  FUN_0017c020. Every one of the 729 pairs has the effect type h_e5b0285f (its one ALE effect is `collide_puff`, h_ec4b1adf): the demo plays no
  puff here. **A pair with no sound** (481 of the 729 hold none) **still spends the pick**: the slot search is passed for it like
  any pair's (its effect type is not the empty id, 0x16abdc), an effect starts in the free slot (0x16ac48), and the pick at 0x16ac5d
  comes before the test of the id it gives; only then 0x16ac62-0x16ac66 finds the id empty (0: the pair's constructor 0x1a9df0 clears the four,
  through 0x12de40) and returns, skipping the pitch draw and the play.
* **A likely slip in the game's lookup** (static): the loader writes the pairs in the file's order, which is alphabetical by the
  material's name (15 BLUE_CRYSTAL, 1 CONCRETE, 0 DEFAULT, 5 DIRT, ...: 0x1a3a03 starts a cursor at +0x1fc, 0x1a37d0 adds
  0x18 for each pair, 0x1a3740 writes the pair's own id into its +0), but 0x16abb4 indexes the table by the other's id with no
  re-sort found. If that holds, a hit gets the pair at the id's place in the file, not the pair labelled with the id: metal on
  DIRT would get FLESH_HUMAN's (silence), metal on SOLID_METAL DIRT's. **The demo keys the pairs by their own id**, as the
  data labels them (`Surface::collision`); `Surface::collision_by_slot` is the game's way, kept for the docs and the unit
  test (26 of the 27 slots hold another material's pair than their id; only CONCRETE agrees by chance). A live read in xemu
  would settle it: the record's +0x214 + 0x18 x k should hold the ids 15, 1, 0, 5, ... in file order.
* **Sounds the data has** (all measured on the decoded waves, which the unit tests and the dumps read; sound ids are hashes):
  * the one engine-like loop, **h_1f936150** (its wave goes by `seismic_long_mono` in the bank; the id is not that name's hash,
    which is h_fba42722; 4.01 s, mono, 22050 Hz, streamed; entry falloff 30, max
    125, volume 0.9; 99% of its energy between 58 and 256 Hz, centroid 153 Hz): e16's escape chopper, e34's flyby and e40's
    dropship loop it. **Only e16, e34 and e40 define it**, and of the hummer maps only e16 does (its hummer is under the
    hilltop, unreachable);
  * **h_0ef0b208**, every material's `slide` sound (0.75 s, a quiet high scrape that swells from -37 to -27 dB, rms -31 dBFS,
    peak -16.3, centroid 2.7 kHz; entry 5 / 20 / 1), in every library's memory bank; the game plays it as a character
    starts a slide (FUN_0012bc60, the record's +0x1e8);
  * **h_1edc357e** `metal_door_1` (0.93 s, a heavy clunk; entry 10 / 25 / 1, streamed): e10, m08_a, m08_b, mp8, sdm_e10 and
    sdm_m03 have it, **m03_c and e16 do not**;
  * the pairs' knocks: SOLID_METAL with CONCRETE, DIRT, ROCK_*, SAND, STONE, PLANT the 0.31 s knocks (h_19a733f0, h_02ae624a,
    h_0ba952dc twice); with HOLLOW_METAL and SOLID_METAL the clanks (h_f359847b, h_e850d5c1, h_e157e557); with the woods
    short ones; RUBBER with everything (and metal with RUBBER) the 0.15 s bumps (h_1aa6b827, h_01afe99d, h_08a8d90b).
    **DEFAULT, GRASS, MUD, BLUE_CRYSTAL, LEATHER, the buildings, the flesh materials and GLASS have none with SOLID_METAL**: a
    hit on them is silent, the data's own, not the demo's (the logs say "has no sound"). **For the product owner's ear: a hummer's
    body driven into the ground's DEFAULT, GRASS or MUD, or into a building's wall, makes no knock; only its tyres bump there.**

#### What is the demo's own

* **The engine** (invented, `Hum::engine`): while the player rides, a looping voice of h_1f936150 from the hummer's origin,
  heard by its entry's distances (30 / 125: the ride's eye is 9.6 m away, so always at full), its class's slider and Master
  (#508), fading in over `FADE_IN` 0.1 s (the Minigun's `SPIN_FADE`) and out over `FADE_OUT` 0.3 s. Its rev r (0..1) heads for
  max(|speed along the front| / the pedal's top (`TOP_SPEED` 15 forward, `REVERSE_SPEED` 5 back), `REV_ON_SPOT` 0.3 x the push)
  with an exponential lag of `REV_LAG` 0.3 s (the push: the throttle, or the brake at a stop, which reverses); its **playback
  speed is 2^(0.8 r)** (`PITCH_OCTAVES`: the wave's own pitch at idle, 0.8 octave up at the top speed; set live with
  `AudioSink::set_speed`, which resamples, pitch and tempo together) and its **volume the entry's 0.9 x (0.5 + 0.5 x
  max(r, push))**. All these numbers are the ticket's guesses, to tune by ear. A flooded hummer (#650, [below](#vehicles-a-hummer-in-deep-liquid-650)) has its engine
  fade out from the frame after it floods, not at it (`flood` runs after the engine's own system, so the engine reads the flag a frame late: "stops (the hummer's engine, the
  engine has flooded ...)") and makes no skid after.
* **The skid** (invented): h_0ef0b208 played again every `SKID_REPEAT` 0.5 s (a little under its 0.75 s) at the wheel that works
  its grip hardest, while the tyres do (`Squeal`, below), at a random pitch as the knock's and a volume of `SKID_GAIN` 6 x the level
  (0.5 at the threshold to 1 at the limit). The wave is quiet (peak -16.3 dBFS, the engine's -3.0) and the ride's eye is 11 m from
  the wheel, where the entry's rolloff leaves 0.375: 6 brings the wave's peak to 0.92 of full scale at the loudest and about a
  third of that at the eye's distance. **The ticket asked for "a wheel's sideways speed over about 2 m/s"**; the demo's tyres
  never slide that far (their grip holds a hard turn and a hard stop inside the friction circle: only the handbrake at speed
  saturates it), so `Car::tyres` measures the work instead (`Squeal`): `side`, the turn's centripetal acceleration (speed along
  the front x the turn about its up) over `GRIP` x gravity, with the outside wheel the sound is put at, and `brake`, the largest
  share of its grip a wheel uses along its heading while the brake pedal (going forward) or the handbrake holds. A first version
  took the tyres' sideways push, which also holds the hummer on a side slope and over a bump: sdm_e10's garage road gave 0.55 to
  0.99 rolling straight. The turn's measure at 15 fps on flat ground (the test `the_tyres_work_hard_in_a_hard_turn_and_a_hard_stop`):
  rolling straight and coasting 0; a full lock at the top speed 0.64, three quarters of a lock 0.48, half a lock 0.32; a full lock
  at 12 m/s 0.50, at 8 m/s 0.32; a half brake from the top speed 0.21 along, a full brake 0.43, the handbrake with nobody
  driving at speed 1.0. It squeals from `SIDE_FROM` 0.45 (to the loudest at `SIDE_FULL` 0.65) and `BRAKE_FROM` 0.35 (to
  `BRAKE_FULL` 1.0), at 3 m/s or over (`SQUEAL_SPEED`). The place is the wheel of the measure that is further over its own
  threshold (`squeal_place`; each measure keeps its wheel, `Squeal::side_at`, `brake_at`). The squeal's tail after the tyres stop is up to 0.75 s (a played wave isn't cut).
  **No skid for `CRASH_QUIET` 0.5 s after a body knock the rule takes** (a body impact over 3 m/s, with a sound for it or not):
  a wall's impact yaws the hummer and the kick reads as a hard turn, though the tyres hold (sdm_e10's half-lock run, 22 deg/s at
  the top speed and 0.27 of the cornering, read 0.65 at 13.5 m/s the frame after a 5 m/s knock into DIRT, the hummer turning 53 deg/s,
  and stayed over 36 deg/s for 0.3 s; the tester's wall crash, 12.97 m/s into CONCRETE, read 1.40 at 3.2 m/s). The window is the demo's own, invented.
* **The doors** (invented): h_1edc357e once at the take-over and once at the player's own leave (`End::Button`: not at a hand-over,
  the editor, a death or the hummer's wreck), at the driver's door (`Vehicle::driver_door`: the hull's door height and z, on
  the driver's side), by the entry's distances (the ride's eye 9.6 m away is inside the 10 m minimum: full).
* **The knocks** follow the rule above, with the demo's parts: the body is SOLID_METAL (the hummer's own collision surface is 196
  triangles of it) and a tyre RUBBER, the pair taken as (the hummer, what it struck) by the other's id from the face's world
  material (`Face::material`); v is the speed the strongest ball closed on its face **along the face's normal** (`Contact::vn0`;
  the game takes the contact's whole relative speed, so a scrape along a wall isn't a knock here), counted from `IMPACT_MIN`
  1 m/s so that rolling contact isn't a candidate; a **tyre's** is the speed an airborne wheel closes on the ground it finds;
  `KNOCK_GAP` 0.25 s holds a hummer's body, and its tyres, to one knock in that time, in place of the game's cap of 16 effect
  slots (a scrape or a bounce along a wall knocks at most four times a second); the game's return for busy slots comes before
  its pick (0x16abe4-0x16abfe against 0x16ac5d), so the gap is looked at **before** the pick is drawn and a held knock draws
  nothing (`take_knock`: the speed, the gap, then the pick and the pitch, the game's order); **a pair with no sound is the one place
  the order differs**: the demo skips it before drawing anything, where the game spends the pick on it (every pair has an effect, so the
  slot search is passed, and the pick at 0x16ac5d comes before the test of the id it gives, 0x16ac62-0x16ac66, which skips only the pitch
  draw and the play); the pick is one draw of the
  hummer sound's own random state (`Hum::random`: the game's LCG step from 0 at each map's start, as play_chatter.rs's `Lcg`, the
  pick stirred as `GameRandom::stirred` does) and the pitch another, and so is a skid's pitch: **none of them is a draw of the
  shots' `GameRandom`**, so a hummer's knocks and squeals move no shot's damage roll, effect seed or hit sound, and
  `BF_STATE_LOG`'s `rnd` is what the shots alone make it (a first version drew from the shots' state: Verified, round 2). It plays through `WorldSound` at the contact
  point (`play.rs` `play_sounds`: by the entry's distances from the listener, the pair's volume in place of the entry's, the
  pitch as the speed 2^pitch, BF_MUTE).
* **Quiet**: the engine, the knocks, the skids and the doors stop for a cutscene that has the world (`script::in_cutscene`,
  which the level's end sets too), in the map editor's edit mode and after the player's death (the engine fades out; the
  others are not made), and leaving the map ends the state (`end_play` -> `vehicle_sound::leave_map`; the voices go with the
  map's entities). A rolling hummer after the leave is heard from the body's eye: `driving.hear()` is drained every frame,
  and what the tyres and body make goes through the same positional path (the handbrake skid at the leave).

#### Where the sounds are read from

`Game::load_sounds_from(data_dir, donors, lang, ids)` (`bf/character.rs`) is the reusable helper (#562's chopper needs it too):
it opens each donor level's archive (`<level>.tgz`'s `sounds-*` libraries and their `.mem`), attaches each library's language
bank (`ml-sounds/<lang>/<library>-<lang>.tgz`, which holds the streamed waves) and keeps `SoundBank::subset(ids)`, merged into the
map's bank for only the ids it lacks (`SoundBank::merge`): what the map has is left alone, and `Game::borrowed_sounds` says
where each came from. `play_vehicle_sound::borrow` asks for the engine from e34, e40, e16 and the door from mp8, sdm_m03, sdm_e10, e10, in
the order of what a read costs: a read unpacks the donor level's whole archive (`Archive::open` walks its gzip stream) and takes its
language bank, so the order is by their sum, e34 13.2 MB (the archive 10.4 + the bank 2.8), e40 15.0 (11.4 + 3.6), e16 16.3 (9.5 + 6.8),
and mp8 5.5 (5.4 + 0.05), sdm_m03 7.1 (7.1 + 0.03), sdm_e10 8.1 (8.0 + 0.1), e10 11.7 (8.2 + 3.5). It runs **at a map's load on a thread
of its own with the map's `Game`**, when the map has a hummer (`load_map`), and nowhere else: a hummer comes from the level's objects
(the map editor moves, copies and deletes them but adds none to a map that has none), so there is no later look, and no read of up
to 30 MB inside a frame. The decoded waves are byte for byte the originals' (the dumps' hashes agree: Verified).

#### Test hooks

No new `BF_*` hook: the sound is driven by the ride's (`BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_VEHICLE_LEAVE`,
`BF_TEST_MOVE_OBJECT`, above) and read from `BF_SOUND_LOG=1` (the engine's start with the level its wave was read from, its
playback speed and volume every `LOG_EVERY` 0.5 s with the gain's product, each knock the rule takes or ignores with the pair it
found, each skid with the two measures, each door, the engine's stop and its fade-out frame by frame, and play.rs's own line for
each sound it plays with its distance from the listener). `BF_MUTE` skips the voices and leaves the lines.

#### Verified

**Nobody listened.** Every check below is a log or a frame: the runs are `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SOUND_LOG=1`
(`BF_VEHICLE_LOG=1` where the ride's lines are wanted), `BF_CAPTURE` at 15 fps, the build of main's 3e520f8 with #639 (the baseline
`bf_main/bf_play_3e520f8.exe`; round 1 was run against 30592cb). Whether the sounds suit the hummer is the product owner's ear's
([sounds-and-test-hooks.md](sounds-and-test-hooks.md), "The hummer's sounds").
* **The shots' random state is left alone (round 2)**: the listening recipe's drive with the body firing after it, on sdm_e10
  (`BF_MAP=sdm_e10 BF_SOUND_LOG=1 BF_SHOT_LOG=1 BF_STATE_LOG=1 BF_STATE_ALL=1 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" BF_TEST_VEHICLE_LEAVE=14.0 BF_TEST_TRIGGER=15-17`, 285 frames:
  eight skids and three knocks that played on the way, the leave at 14.0, the body's trigger held from 15 to 17 s), main's 3e520f8
  against this build: **`rnd` is the same on all 376 state lines** (0 until the first shot at 15.20, then 11 values to a509a484 at
  17.20), the 5 shot lines the same, all 456 other log lines the same (this build's 62 more are the hummer's own sound lines),
  **285 pictures, 0 differ**, and `capture_diff.py state` lists only entity ids (its exit status 0). It repeats: a second run of
  this build gave 285 pictures, 0 differ from the first and from main's. For contrast, round 1's build, which drew the knocks' and
  skids' numbers from the shots' state, on the same recipe against 30592cb: `rnd` left main's at 4.07 s, the first skid (3c6ef35f),
  247 of 376 state lines differed and 42 of 285 pictures, from frame 227 (the first shot, 15.2 s).
* **The skid at a crash (round 2)**: the half-lock run (`BF_MAP=sdm_e10 BF_SOUND_LOG=1 BF_VEHICLE_LOG=1
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,1,0;4.0,1,-0.5"`, 195 frames): a half lock at the top speed turns 22 deg/s (the measure 0.27). The hummer
  strikes the slope at 10.73 (a body knock, 5.07 m/s into DIRT), its turn goes to 52.6 deg/s and stays over 36 deg/s to 11.00 (33.5 at
  11.13, 26.9 at 11.20), and the measure reads 0.65, 0.64, 0.63, 0.55, 0.46, 0.46 at 10.80 to 11.13. Round 1's build played a skid at
  10.80 (13.5 m/s, turn 0.65, volume 5.95) with nothing steering; this build logs six "held: a body knock 0.07 s ago kicked it round
  (CRASH_QUIET 0.5 s)" lines, 10.80 to 11.13 (0.07 to 0.40 s after), plays none, and none follows (the measure is under 0.45 from
  11.20). The 12.12 m/s knock into SOLID_METAL at 7.20 on the same run has no skid either side. The tester's wall crash (12.97 m/s
  into CONCRETE at 9.33 s, then a skid at 3.2 m/s with the measure 1.40) was another run, whose recipe wasn't available: it is the same
  mechanism, and that run itself wasn't reproduced.
* **The listening recipe's drive, the S-curve (round 2)** (`BF_MAP=sdm_e10 BF_SOUND_LOG=1 BF_VEHICLE_LOG=1
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" BF_TEST_VB=36,14.0`, 255 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): the door at the take-over
  (1.00); skids in the full left lock at 4.07 (13.0 m/s, turn 0.49) and 4.60 (14.3, 0.61) and in the full right lock at 5.33 (14.6,
  0.49) and 5.87 (14.9, 0.63); the straight run from 6.0; a body knock at 6.67 on a metal thing at (41.2, 16.9, 31.8) (3.21 m/s,
  SOLID_METAL on SOLID_METAL's f359847b, volume 0.21, and 6.65 m/s a frame later held by the gap); tyre knocks at 7.20 (4.48 m/s into
  DIRT) and 7.47 (5.99); **one skid at 7.40** (12.6 m/s, turn 0.46, the measure just over its threshold: the hummer swings 37 deg/s
  after its tyres land at 7.20, with nobody steering; the pipe's knock swung it 17 deg/s, gone by 6.9); skids in the full brake at
  8.00, 8.53 and 9.07 (12.1, 8.0 and 4.2 m/s, brakes 0.49 to 0.51); the reverse pull after it; at rest by 14.0 at (42.95, 17.21, 42.83)
  facing -157.9 degrees. **The A press at 14.0 is taken** ("t 14.13: the player leaves fv_hummer_0 after 13.13 s: A; the body comes
  out on the driver's side at (45.35, 17.07, 42.36) ... 1 spots tried"), the door plays at (44.70, 18.36, 42.43) and the engine stops
  and fades. The recipe's first form (the left lock alone, 4 s to 6 s) ended in sdm_e10's pond: the hummer at rest at y 14.5 under the
  water at 15.22, and the A refused ("no clear ground at either door"). (Since #650 that recipe's hummer floods in the pond, as above, and the A is taken: onto the water.)
* **The engine** (sdm_e10, `BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;5.5,-1,0;7.6,0,0" BF_TEST_VEHICLE_LEAVE=9.0`, 165 frames): at the load "sound 1f936150: the
  hummer's engine read from e34's libraries (the map's own lack it)"; at 1.00 the door and the loop start (rev 0.00, playback speed 1.000,
  volume 0.45 x the fade-in), and the engine's line every 0.5 s follows the speed: 0.60 m/s (throttle 1.00) rev 0.06, speed 1.034, volume 0.90;
  5.08 m/s 0.27, 1.161; 9.73 0.58, 1.380; 13.62 0.84, 1.596; 14.72 0.97, 1.716 (+0.78 octave). From the brake at 5.5 the volume drops with the rev
  (11.88 m/s: 0.89, 1.640, 0.85; 3.35 m/s: 0.36, 1.221, 0.61), the brake held at a stop (the reverse pull) takes it up to 0.90 at -0.65 m/s, and
  at rest it settles at rev 0.04, 1.021, 0.47 by 8.47. The leave at 9.00 logs the door at the driver's door and "stops (the hummer's engine, the
  ride is over; fading out over 0.3 s)", then the fade, a line a frame: volume 0.35, 0.25, 0.15, 0.05, 0.00 of the 0.45 it stopped at.
* **The skid**, none rolling straight: the run above from 1.53 to 5.5 s at every speed up to 14.7 m/s, and 6.0 to 8.0 s at the top speed in the
  listening recipe, log no skid (the first build's force-based measure logged them on sdm_e10's slopes; the demo's `Squeal::side` is the turn's
  now). In a hard stop (the brake at 5.5 from 14.7 m/s): skids at 5.53 (14.1 m/s, "turn 0.00 of the grip's cornering, brakes 0.39 of a wheel's
  grip": level 0.53, volume 3.20, at the wheel 11.0 m from the eye, heard at 1.20), 6.07 (9.6 m/s, 0.43) and 6.60 (5.4 m/s, 0.43), none from
  7.0 (under 3 m/s). In a hard turn (the same start, `BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;6.0,1,0"`, 135 frames): 4.07 (13.0 m/s, turn 0.49), 4.60
  (14.3, 0.61), 5.13 (14.7, 0.62), 5.67 (15.1, 0.65), louder as it tightens (volume 3.56 to 5.96, heard 1.17 to 2.06), and none from the straight at
  6.0. The handbrake at a leave at speed (`"1.5,1,0"`, `BF_TEST_VEHICLE_LEAVE=4.0`): one at 4.00 (11.5 m/s, brakes 1.00, volume 6.00, heard at
  1.58 from the body's camera 12.3 m off); a hand-over to Flint while rolling (m08_b, `BF_TEST_COMMAND="3.0:flint:0.1;6.0:tex:0.1"`): one at 3.67, 12.2
  m from Flint: 1.66. Their volumes follow the entry's rolloff (11.0 m: 0.375 of what was asked, 11.5: 0.333, 12.2: 0.277, 12.3: 0.263). The hummer
  stops in 0.6 s at the leave, so a rolling hummer far off isn't reachable: this is as far as a hummer's squeals go after a leave.
* **The knocks**, the rule's: sdm_e10's garage partition (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0`, `BF_TEST_DRIVE="1.5,<t>,0"`, 90
  frames): full throttle meets it at 5.32 m/s (CONCRETE): "intensity 0.06, volume 0.26, pitch -0.155 oct: SOLID_METAL x CONCRETE's sound
  19a733f0" and nothing more while it stays pressed against it under full throttle to the end of the run; throttle 0.5 at 3.96 m/s: intensity 0.03, volume 0.23; throttle 0.15 at
  1.88 m/s: "none: 1.88 m/s is 3 or under (0x16a7f0)". The field's slope (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20`, `"1.5,1,0"`, 150 frames):
  the landing of the first drop a tyre knock at 3.66 m/s (RUBBER x DIRT's sound 1aa6b827, intensity 0.02, volume 0.22), the next frame's 6.09 m/s "held: the last was 0.07 s ago (KNOCK_GAP
  0.25)", a body contact at 2.27 m/s "none", and the pipe at the top at 8.14 m/s (SOLID_METAL x SOLID_METAL's e850d5c1, intensity 0.14, volume 0.34, pitch -0.081). mp8's
  `fv_hummer_2` down its ramp (`BF_MAP=mp8 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2 BF_TEST_DRIVE="1.5,1,0"`, 240 frames): 3.08 m/s (just over: intensity 0.00,
  volume 0.20, SOLID_METAL x SOLID_METAL's f359847b), 2.93 m/s "none", 7.93 m/s into DEFAULT "SOLID_METAL x DEFAULT has no sound" (the data's), a tyre 6.83 and a body 6.11 m/s together at 4.07, then a
  scrape of 1.1 to 2.6 m/s contacts for 1.7 s with no knock, a tyre at 4.69 m/s into HOLLOW_METAL (RUBBER's 01afe99d), and 9.20 m/s into HOLLOW_METAL at 6.53 (intensity 0.17, volume 0.37, e157e557).
  The field's turn (`"1.5,1,0;4.0,1,-1;6.0,1,0"`) ends on the slope at x 100: 11.92 m/s into DIRT, intensity 0.24, volume 0.44, SOLID_METAL x DIRT's 19a733f0.
* **The doors**: one at the take-over (t 1.00, played at 1.07, 9.6 m from the eye, volume 1.00 as the entry's) and one at the player's own leave on
  sdm_e10 (9.00; 4.00 at speed), mp8 (3.53), e10, m08_a, m08_b, sdm_m03 (3.53), and, with the sound read from mp8, on m03_c (1.00, 3.53) and e16 (1.00, 3.53).
  No door at a hand-over (m08_b above), the editor's takeover (below) or a death (`BF_TEST_DIE=2.0`: the engine stops at 2.00 and nothing plays).
* **The sounds from another level**: "the hummer's engine read from e34's libraries" on sdm_e10, mp8, e10, m03_c, m08_a, m08_b and sdm_m03; none on e16, which has it ("looping
  (the hummer's engine, fv_hummer_0): BF_MUTE", no "read from"), and "the hummer's door read from mp8's libraries" on m03_c and e16 only. `BF_DUMP_SOUND_IDS=<dir>:1f936150,1edc357e,0ef0b208`
  on sdm_e10, e34, m03_c, mp8, e16 and m08_b gives WAVs with the same SHA-256 for each id (the engine 4.00 s, the door 0.93 s, the skid 0.75 s, 22050 Hz mono): what is read from another
  level is what that level plays. The unit tests in `bf/character.rs` (`donor_sound_tests`) check the same on the real archives: the engine's entry (30 / 125 / 0.9), the door's (10 / 25 / 1),
  m03_c and e16 without a door and m03_c's from mp8.
* **Quiet**: a cutscene (`BF_MAP=m08_b BF_SCRIPT=m08_b_boss_cam,2.5 BF_SCRIPT_LOG=1 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VB=36,3.6 BF_TEST_DRIVE="1.5,1,0;3.0,-1,0"
  BF_TEST_VEHICLE_LEAVE=4.0`, 100 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): the cutscene bit at 2.53, the engine "stops (the hummer's engine, the world is quiet ...)" at 2.60 and fades (0.90 to 0 in 0.3 s), and the hummer coasts to rest
  by 5.47 (no input in a cutscene: the drive's 3.0 step isn't taken) with no engine, skid or knock line after the fade; the A presses at 3.6 and 4.0 are refused ("A pressed during a cutscene: nothing"), so no door plays either. The map editor (`--test`, sdm_e10, the "map editor moves a rolling hummer"
  recipe above, 105 frames): the editor takes the ride at 3.20 with the hummer at 9.7 m/s, the engine stops and fades, and no door and no handbrake skid is made (a leave at speed outside the
  editor, the 4.00 one above, makes both). A slider (`BF_TEST_SETTINGS="sound_effects=0.5@2;master=0.5@4"`): the engine's line reads "own 0.90 x sound_effects 1.00 x master 1.00 = gain 0.90" before 2, "sound_effects 0.50 = gain 0.45" after and "master 0.50 = gain 0.22"
  after 4; the skid's "own 3.20 x sound_effects 0.50 x master 0.50 = gain 0.80". The pause menu pauses every `AudioSink`, the engine's too (play_pause_menu.rs `hold`; not run with a ride).
  Leaving the map (`end_play`) forgets the state and the voices are among the entities it despawns (read, not run).
* **No change where nothing is driven**, against main's 3e520f8 (round 1 against 30592cb: the same), `capture_diff.py frames`: e34 standing (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures), the tutorial
  (`BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_TEST_HEALTH=5000`, 90), sdm_e34 (the start, 75), sdm_e10 with the body away from the hummer (`BF_TEST_GOTO=47.2,10,47.2,10 BF_TEST_GO_AT=100`, 60), a ride
  in and out without driving (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, 75) and the engine recipe above (165, with the drive, the brake and the leave): **0 differ in
  each**, so the driving itself is unchanged by the new notes. Their logs (`BF_SOUND_LOG=1`, the timestamps, the screenshots' paths and the lines that print a hash map's keys left out) are main's line for line on e34 (150 lines), the tutorial (52) and sdm_e34 (56);
  on sdm_e10 the only added lines are this ticket's own: the borrow's one at the load (the far run, 1 line), and with a ride the door, the engine, the knocks and the skids (16 lines in and out, 33 in the drive).
  **Captures repeat** (#240): the fire recipe above three times on this build (two before and one after the last edit), 285 pictures each, 0 differ among them and from main's.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on sdm_e34, main's 3e520f8 against this build (re-run in round 2: 689 lines and 690), every schedule's systems in the same order and nothing added anywhere but `VehicleUpdate`'s, which gains
  `bf_play::vehicle_sound::hum` after `hud_line` (the one line the sorted dumps differ by, "SCHED VehicleUpdate 6 bf_play::vehicle_sound::hum"); nothing new in `Update`, `OnEnter` or `OnExit(Playing)`, no `in_set` or ordering on an existing system.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test --lib --bins` (round 2, after main's 3e520f8 was merged in): the library 161 tests (160 passed, 1 ignored, the one that was already), `bf_play` 1000 (999 passed, 1 ignored, the same), none failed. The tests this ticket added: `bf/audio.rs` 2 (the pair found by its own id and kept in file order; the real pairs are the ticket's), `bf/character.rs` 2 (`donor_sound_tests`: the engine's and the door's entries read from another level's archives, the door from mp8 for m03_c), `play_driving.rs` 2 (the impacts are found where the speeds are; the tyres work hard in a hard turn and a hard stop), `play_vehicle_sound.rs` 9 (the rule, the pitch and the pick, the rev, its lag, the squeal's level, its place by the measure further over its threshold, a knock's draws in the game's order, the crash's hold, the materials' names).

#### Guessed, not done, found

* **Guessed**: every number of the engine, the skid and the doors ("What is the demo's own"); that the squeal's measures (the turn's share of the grip's cornering, the share of a wheel's grip along the heading
  under the brakes) mark "a hard turn" and "a hard stop" where they do; the skid's gain (6) and repeat and its quiet for `CRASH_QUIET` 0.5 s after a body knock (fitted to one run, the half-lock's: the kick read over the threshold for 0.4 s); the knock's `IMPACT_MIN` 1 m/s and `KNOCK_GAP` 0.25 s; that the body is SOLID_METAL and a tyre RUBBER
  for the pairs; and the data's pairs over the game's likely slip. **Nobody has listened**: whether the loop passes for an engine, and whether the squeal is loud enough over it, is the product owner's.
* **Not done**: the engine's subwoofer send (the entry's h_fc07a71a 0.1, 0x181c40: the demo's output is stereo); stereo placement (the sounds are gain by distance only, as the game's other positional ones here);
  the pair's `collide_puff` effect; a rolling or wind noise, a horn, a gear change; a squeal's tail after the tyres let go (up to 0.75 s: a played wave isn't cut); another hummer than the ridden one makes
  no engine (none is driven but the player's: Vehicles 6's AI would need a voice each); a scrape along a wall (the body's contacts under `IMPACT_MIN`) makes no sound; the chopper's engine (#562) takes the
  same loop and `Game::load_sounds_from`.
* **Found**: (1) the pair lookup slip above would be settled by one live read in xemu (a world-material record's +0x214 + 0x18 x k): no ticket. (2) DEFAULT, GRASS, MUD, the buildings and the flesh
  materials have no sound with SOLID_METAL in the data, so a hummer's body on them is silent (a hit into DEFAULT, 7.93 m/s on mp8); a tyre bumps on all of them. (3) The listening recipe's first form (a left lock alone, 4 s to 6 s) ended in sdm_e10's pond, so the A was refused there ("no clear ground at either
  door ... 10 spots tried" on each side, the hummer at rest at (80.0, 14.5, 9.5), under the water at 15.22): the exit rule's own, Vehicles 2's, on a hummer left in water (since #650 the A is taken there, on the water, and the hummer is flooded); the recipe now has the S-curve and rests on dry ground, where the A is taken (Verified, round 2).
  (4) A squeal can still chirp from a yaw swing that isn't a body knock's: 7.40 in the S-curve (the measure 0.46, just over `SIDE_FROM` 0.45, after the tyres landed from a bump). The measure reads the hummer's whole turn, not only
  the steering, so uneven ground makes it too, and so would a crash's kick that outlasted the 0.5 s (the half-lock's lasted 0.4 s): left for the product owner's ear.

### Vehicles sound 2: a horn for the hummer (#645)

**The game has no horn: everything here is the demo's own, a stand-in from the game's own libraries.** The product owner chose the sound,
the buttons and the behaviour (2026-12-10, below); the analyst's survey of the data is `todo/645-hummer-horn/leads.md`. Nobody has
listened: the recipe is in [sounds-and-test-hooks.md](sounds-and-test-hooks.md), "The hummer's horn (#645)".

`src/bin/play_vehicle_horn.rs` is the whole of it. Its `plugin` adds two systems: `sound`, in the ride's schedule `VehicleUpdate` after the
view's `place_view` (as #639's `hum`, so no other schedule's order moves), and `leave_map`, on `OnExit(Playing)`. On 5b20d0c `BF_SCHEDULE_DUMP`
gained the one line `SCHED VehicleUpdate 9 bf_play::vehicle_horn::sound`; the index is that build's, since other tickets add systems to
`VehicleUpdate`, and the dump (`play_determinism.rs` `schedule_dump`) skips a schedule that hasn't been initialized by its first frame, so
`OnExit(Playing)`'s `leave_map` is not in it. The module reaches the rest through three lines of `play.rs` (the module, the plugin, and
`vehicle_horn::borrow(game)` after `vehicle_sound::borrow(game)` in `load_map`) and reuses `Game::load_sounds_from` (#639) and the sound
classes (#508). It relies on no default.xbe function, so it adds no code-map row.

#### What the real game does

* **No horn** (data, leads.md §1): every non-speech wave of all 61 sound libraries was decoded and measured and no sound id, string or
  virtual button is a horn's. `default.strings.txt` has no "horn", "honk" or "klaxon" but `IFSET_SENTRY_KLAXON` (an item-set enum name), the
  VB_ names have no vehicle button and `fv_hummer` names no sound. The names a horn could have (horn, honk, klaxon, car_horn, air_horn,
  foghorn, siren, buzzer, alarm, beep ... with the suffixes `_0`-`_9` and `00`-`09`) were hashed against every sound id and file hash:
  **the one hit is `alarm_1`**, h_f52fb5cd (the name recovered by hashing).
* **What the game does with `alarm_1`**: 12 sound-triggers. e16's `trigger_sound_alarm01`-`05` **loop it** as the base alarm
  (`enable-looping`, min/max 10/75 and 5/100), m08_b's four play it once (60/65 and 75/80, two with 0.5 s fades) and sdm_e34's three play it
  once near a player (15/30). Its library entry is the same in e16's, m08_b's and sdm_e34's (sounds-sdm_e34.xml:518): Type `sfx`, falloff
  15, max distance 60 and no volume attribute (1.0 as the reader reads it). The wave (measured on the decode): in memory, mono, 22050 Hz,
  Xbox ADPCM, 23,424 samples = **1.062 s**; two partials at 551 and 845 Hz, a fifth apart, which reads as a two-tone klaxon "BAAP"; an
  instant start (the first sample is -2), within 2 dB of its loudest (-14.7 dBFS rms, 50 ms frames of -16.6 to -14.7) for the first 0.55 s,
  then a decay to nothing (the last 12 samples are 0); peak -6.7 dBFS. e16 loops it as it is, since its quiet end runs into its instant start.
* **Nobody in the game hears a horn**: the game's hummer posts no noise to the AI (the hearing rule FUN_0004d230 has three callers, a
  footstep, a gun's round and a grenade; [code-map/ai.md](../code-map/ai.md)). Not done: see "Guessed, not done, found".

#### What is the demo's own

* **The sound is `alarm_1`** (`HORN`), the data's most horn-like wave and the product owner's pick over the other candidates (h_efa664a2, a
  flat 124 Hz square wave the tutorial's marines never play; h_1dfa05f6, a brassy weapon swell; h_e6b8bf54, the menu's ding). Its risk, for
  the ear: players know it as the alarm of e16, m08_b and sdm_e34. It is not pitched, mixed or doubled.
* **Where it is read from** (`borrow`, `HORN_DONORS` `["sdm_e34", "m08_b", "e16"]`, in the order a read costs, sdm_e34 7.5 MB, m08_b 14.3,
  e16 16.3): e16 and m08_b have it in their own libraries and read nothing; the other six hummer maps (e10, m03_c, m08_a, mp8, sdm_e10 and
  sdm_m03) read it from sdm_e34's, at the map's load on the load's thread, as #639's engine and door are (`Game::load_sounds_from`: what a
  map has is left alone; the decoded wave is the original's byte for byte). `BF_SOUND_LOG=1` says "sound f52fb5cd: the hummer's horn read
  from sdm_e34's libraries (the map's own lack it)" at the load.
* **A tap toots, a hold repeats** (the product owner's "tap toots, hold repeats"). A press starts a **looping voice** of the wave at once
  (`PlaybackSettings::LOOP`, the engine's way), and letting go fades it out over `FADE_OUT` 0.05 s (invented: three steps at 60 frames a
  second, "to avoid a click"). A hold plays the wave through and round again, "BAAP ... BAAP ...", **every 1.062 s, the wave's own length**:
  its tail dies to nothing and its start is instant, so the loop has no seam to click. A tap shorter than the toot: **a press plays at least
  `MIN_TOOT` 0.3 s** (invented; the analyst's "short press" preview), the button's release marked at once and the fade begun 0.3 s after the
  press, so a click of the button is a short honk and not a blip (a human tap on a pad is 0.08 to 0.15 s). 0.3 s is inside the wave's steady
  first 0.55 s, so the cut and the fade are clean. A press again before that toot has ended **goes on as the same toot** (one voice; its release
  taken back). One voice sounds at a time; the one fading out as the next begins is gone in 0.05 s and a frame (its last, at no volume), so
  mashing the button never stacks (at most two voices, for about 0.07 s). There is no fade-in: the wave's start is the attack.
* **A press counts only when it begins in a running frame**: a button held since before the ride, through a leave and a re-entry, or through
  a pause, a cutscene or a menu, makes no toot until it is let go and pressed again.
* **A flooded hummer's horn is dead** (#650, [below](#vehicles-a-hummer-in-deep-liquid-650): its electrics drowned with its engine): a toot sounding stops, "the hummer is flooded" is the
  log's reason, and a press does nothing.
* **The buttons: the pad's left-stick click (L3) and the keyboard's H**, while the player rides a hummer (`VehicleControl::riding`; the
  driver's seat is the only one). L3 is the console horn's usual place (general knowledge) and is the crouch on foot, a button the ride does not
  read; H is "H for horn". **Checked to do nothing else aboard** (code): the body is parked (`script::blocks_input`), which returns before
  play.rs's H (the help toggle, drawn on the `--test` map only) and before the crouch; no level script listens for VB 11
  (the game's 38 input-triggers read VB 5, 6, 7, 9, 10, 12-17, 34, 36, 62 and 63, on the tutorial and m01_a, and no hummer map has one);
  the map editor's own H is its help, in edit mode, where the horn is off. They are read directly (`pressed`: the key and any pad's
  `GamepadButton::LeftThumb`), as play_driving.rs reads the pedals. Z, the other key for VB 11, does not sound it. The HUD's ride line ("[A]
  to get out.") says nothing of the horn: it would change every ride capture, and the game has no such line.
* **Where and how loud**: from the hummer's origin, by its entry's distances (15 / 60, volume 1.0) from the listener, the ride's eye 9.6 m
  away, so always at full; the voice follows the hummer every frame. It is a sound effect (class `sfx`, `voice_class`), under the Sound Effects
  slider and Master (#508: `own x slider x master`; `BF_SOUND_LOG`'s line carries the product), and `BF_MUTE` makes no voice and keeps the log.
* **When it is quiet**: no toot while a cutscene has the world (`script::in_cutscene`, which the level's end sets too), in the map
  editor's edit mode, after the player's death, or while the Squad Command menu is up (as `driving::controls`' `blocked`: the cursor of the
  Move To order has the controls; an open menu holds the game's clock, below). A press there does nothing (the hook says so in the log). A toot
  sounding as one of these begins, or as the ride ends (A, a hand-over to another member, the hummer's wreck, the body's death, the map
  editor's take-over, the level's end), **stops with the 0.05 s fade**.
  * **Under the pause menu** the game's clock and every sink stand (play_pause_menu.rs `hold` pauses every voice that isn't the menu's): the
    toot goes on from where it stopped when the game does, its rounds counted by the game's clock. **The map editor's freeze** (#192, F7 in a
    test session: [editor.md](../editor.md), "The freeze") is the same (`HOLDS_SINKS`: play_editor_freeze.rs `apply` pauses the world's voices,
    this one's too); before #192's review the horn took it for another menu, below, and stopped the toot, its voice gone at the unfreeze.
  * **Under another menu that holds the clock** (the Squad Command menu once it is open, the objectives menu, a tutorial panel, the item
    list: `frame_dt` is 0, no button is read and the sinks play on) a toot **stops**, its fade run on the real step (`Clock::Held`;
    play_pause_menu.rs `real_dt`): a hold would otherwise sound for as long as the menu is up. The first version of this module returned at
    `frame_dt` 0 and kept sounding there (found by the Squad Command menu run below). **`BF_CAPTURE_FREEZE`'s hold on the clock counts as one
    of these menus** (a test tool, play.rs `PAUSE_FREEZE`: the clock stands and the capture's step runs): a toot sounding as a freeze begins
    stops, "a menu holds the game's clock" in the log.
  * Leaving the map (a level's end, a restart, a quit) starts the state over (`leave_map`, on `OnExit(Playing)`, not a call from `end_play`, so
    no shared signature moves) and the voice goes with the map's other entities (`end_play` despawns all that the map made).

#### Test hooks

`BF_TEST_HORN=<s>[,<hold s>][;<s>[,<hold s>]...]` holds the horn button (L3's and H's twin) from the controlled character's clock `s` for
`hold` s (0.1 s, a tap, by default; at least the first frame from `s`, so a hold of 0 or shorter than a frame is one frame's press), as
`BF_TEST_VB` holds a virtual button. It counts only aboard and with the world not quiet, as the real button does: "BF_TEST_HORN: the player
isn't in a hummer: nothing" or "...: a cutscene has the world: nothing" says why one did not. A bad entry is skipped with a warning.
`BF_SOUND_LOG=1` logs, with the clock (`t=`), the borrow at the load; the toot's start (what pressed it, "BF_TEST_HORN", "key H" or "pad
L3"; the wave's origin; the voice's class and the product of its gain); the button's release ("let go after 0.13 s: a toot is at least 0.3 s, so it
plays on until 2.30"); a press that goes on the same toot; each round of the wave ("the wave comes round again (toot 2, 1.062 s a toot", with
the sink's volume when there is one); the stop and why; and the fade, a line a frame. A real press and the hook are the same code (the hook
only supplies the button's level), so the log's lines are the real ones'.

#### Verified

**Nobody listened.** Every check is a log or a frame: `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SOUND_LOG=1`, `BF_CAPTURE` at 15 fps,
this branch built on main's 5b20d0c (the baseline `bf_main/bf_play_5b20d0c.exe`). At 15 fps a frame (0.067 s) is longer than the fade, so the
logs show the fade as one step; at 60 fps it takes three. "The garage recipe" is `BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-27.8,60,-27.8
BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0` (the hummer is entered at 1.00; sdm_e10 borrows the horn).
* **A tap** (the garage recipe, `BF_TEST_HORN="2.0;3.0,0.4;4.0,0.1;4.2,0.1"`, 100 frames): a 0.1 s hold starts the loop at 2.00 ("pressed by
  BF_TEST_HORN, read from sdm_e34's libraries ... gain 1.00"), the log says "let go after 0.13 s: a toot is at least 0.3 s, so it plays on
  until 2.30" and the stop comes at 2.33 with its fade line at 2.40; a 0.4 s hold lets go at 3.40 and stops that frame; the 0.13 s press at
  4.00 with a second press at 4.20, inside the toot, logs "pressed again before the toot ended: it goes on as the same toot" and stops once, at
  4.33 (one voice).
* **A hold** (the drive recipe `BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0"` and `BF_TEST_HORN="2.0,1.5;5.0,0.1;7.0,3.0"`,
  180 frames, the hummer moving): a 1.5 s hold rounds at 3.07 ("the wave comes round again (toot 2, 1.062 s a toot)", 1.062 s after the press) and
  lets go at 3.53; the 0.1 s tap plays to 5.33; a 3.0 s hold from 7.0 rounds at 8.07 and 9.13 and lets go at 10.00. The voice's gain is 1.00 throughout (the ride's eye is
  inside the entry's 15 m).
* **The ends** (garage recipe unless said): the toot sounding stops, with its fade, **on a leave** (`BF_TEST_VEHICLE_ENTER="1.0;5.0"
  BF_TEST_VEHICLE_LEAVE=4.0 BF_TEST_HORN="2.0,5.0"`, 150 frames: stops at 4.00, "the ride is over, 2.00 s after its press"; the hummer entered
  again at 5.00 with the hook still holding the button to 7.00 makes **no toot**: held from before); **on the wreck** (`BF_TEST_VEHICLE_DAMAGE=3.0,100000,10
  BF_TEST_HORN="2.0,3.0"`, 110: the explosion ends the ride at 3.00 and the toot stops that frame); **on the body's death** (`BF_TEST_DIE=3.0
  BF_TEST_HORN="2.0,3.0;5.0,0.1"`, 110: stops at 3.07 with the ride, and nothing sounds after); **on a hand-over** (m08_b, which has the horn
  of its own: `BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_COMMAND=2.0:flint
  BF_TEST_HORN="1.5,4.0"`, 110: the toot from 1.53, the ride ended by the hand-over at 2.67 and the horn stopped with it); **on the map editor's
  take-over** (`--test`, `BF_TEST_EDIT=2.0 BF_TEST_HORN="1.5,3.0;4.0,0.1"`, 110: stops at 2.13); **in a cutscene** (m08_b, `BF_SCRIPT=m08_b_boss_cam,2.5
  BF_SCRIPT_LOG=1 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_HORN="1.5,3.0;5.0,0.1"`, 110: the cutscene bit at 2.53, "stops (the hummer's horn, a
  cutscene has the world ...)" at 2.60, and the press at 5.00 logs "BF_TEST_HORN: a cutscene has the world: nothing").
* **The Squad Command menu** (the garage recipe, `BF_TEST_COMMAND="2.5:flint:0.4;4.5:back" BF_TEST_HORN="2.0,4.0;7.0,0.2"`, 150 frames): the held
  member opens the menu at 2.73 and the toot **stops that frame** ("a menu holds the game's clock, 0.73 s after its press"); the game's clock
  stands until the menu's fade-out ends and the hook's button, held to 6.00, makes no toot after it (held from before); the tap at 7.00 sounds.
  With the Move To cursor up and the clock running (`BF_TEST_COMMAND="2.5:flint:0.4;3.5:move"`, taps at 3.0, 4.0, 5.0 and 6.0) every press logs
  "the Squad Command menu is up: nothing". Before the fix the first of these kept sounding to 6.00, rounds and all.
* **A capture's freeze** (the garage recipe, `BF_CAPTURE_FREEZE=45 BF_TEST_HORN="2.0,5.0"`, 75 frames): the freeze begins at 3.07 and the toot sounding stops that frame
  ("stops (the hummer's horn, a menu holds the game's clock, 1.07 s after its press; fading out over 0.05 s)"), its fade run on the capture's step.
* **The pause menu** (the garage recipe, `BF_TEST_PAUSE="esc@3.0;esc@5.0" BF_TEST_HORN="2.0,3.0"`, 150 frames): the game's clock is held
  from 3.13 to 5.13 and the toot's rounds go on by it, round 2 at 3.07 and round 3 at 4.13 (2.0 + 2 x 1.062), let go at 5.00: the 2 s of pause cost
  none of the toot. With **real sinks** (not muted, a settings file with `master = 0.0` so nothing is heard: `BF_SETTINGS=<file>`), the same run logs "the game's clock held, **5 voices paused**"
  and "5 voices resumed" where it logs 4 and 4 without the horn: the horn's sink is paused with the others and resumed. **A restart** (`BF_TEST_PAUSE="esc@2.5;down@2.7;a@2.9;a@3.3"
  BF_TEST_HORN="2.0,1.5"`, 330 frames) taken with the toot sounding behind the paused game: the map loads again with the horn borrowed again, and its own toot begins at the new map's 2.00,
  rounds at 3.07 and lets go at 3.53, as a fresh run's; **a quit** (`"esc@2.5;down@2.7;down@2.9;down@3.1;a@3.3;a@3.7"`, a hold from 2.0 to 10.0; three downs reach QUIT on a one-zone map as the pause menu was before #514 and is again since #760, SETTINGS in between: `row:quit` picks QUIT wherever it is) ends in the front end with no
  panic and no later horn line.
* **Where it is read from**: all eight hummer maps (`BF_TEST_GOTO=0,0,0,0 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_<n>
  BF_TEST_HORN="2.0,1.5"`, 75 frames, n = e10 0, e16 0, m03_c 1, m08_a 0, m08_b 0, mp8 0, sdm_e10 0, sdm_m03 0): the borrow's line at the load on e10, m03_c, m08_a, mp8,
  sdm_e10 and sdm_m03 and none on e16 and m08_b (their toot's line has no "read from"); on all eight the toot starts at 2.00, rounds at 3.07 and lets go at 3.53. The unit test
  `the_horn_comes_from_sdm_e34_where_a_map_lacks_it` reads the real archives: sdm_e34, m08_b and e16 have it with the entry 15 / 60 / 1.0, class `sfx`, 22050 Hz, 23,424 samples;
  m08_a, mp8, m03_c, e10, sdm_e10 and sdm_m03 lack it; `load_sounds_from` from sdm_e34 gives it.
* **The buttons**: the key's own path, `bf_play --test` (`BF_MAP=sdm_e10`, the garage recipe with `BF_TEST_VEHICLE_ENTER=3.0` and key events from the pause hook, `BF_TEST_PAUSE="key:h@1.0;key:h@2.0;key:h@4.0;key:h@5.0"`,
  120 frames): the H on foot at 1.0 and 2.0 sounds nothing; aboard, the presses at 4.07 and 5.07 log "pressed by key H" (a toot of 0.33 s each). (`BF_TEST_KEYS="3.0,h"` does it too.) The pad's L3
  and the other buttons are the unit test `the_button_is_h_and_l3_and_nothing_else` (pads built in memory: H, any pad's L3, and none of 12 other buttons or of Z, G, Space, W, Tab, E); no gamepad
  was attached to a run. That H does nothing else aboard is the code reading above: the help panel is drawn on the test map only (play.rs `update_hud`), not on sdm_e10, so no frame of these runs could show it.
* **The fade at 60 fps** (`BF_CAPTURE_FPS=60`, not muted but with a settings file of `master = 0.01` so that a real sink is made and nothing can be heard; the garage recipe with `BF_TEST_VEHICLE_ENTER=0.3
  BF_TEST_HORN="0.6,0.1;1.2,0.3"`, 150 frames): each stop (0.90 and 1.50) fades 0.67, 0.33 and 0.00 of its volume on the three frames after it, the sink's volume following a frame behind, and the voice is
  despawned the frame after that.
* **The sliders** (`BF_TEST_SETTINGS="sound_effects=0.5@2;master=0.5@4" BF_TEST_HORN="1.5,0.4;3.0,0.4;5.0,0.4"`, 140 frames): the toots' lines read "own 1.00 x sound_effects 1.00 x master 1.00 = gain 1.00",
  "sound_effects 0.50 = gain 0.50" and "master 0.50 = gain 0.25". One unmuted run (`BF_SETTINGS=none`, `BF_TEST_HORN="2.0,1.5;5.0,0.1"`): the sink is made ("sink volume 1.00" in the round's and the fade's
  lines) and no decode warning is logged, so the borrowed wave plays; it is the only run that made a sound, and nobody listened to it.
* **No change to anything else**, `capture_diff.py` on the drive recipe above (sdm_e10, 180 frames): main's 5b20d0c against this build without the horn hook, **180 pictures, 0 differ, and every
  state line (203) the same**; this build with the hook against without, **0 differ, every state line the same** (a toot changes no picture); two runs with the hook, 0 differ and the horn's log lines
  identical. `BF_SCHEDULE_DUMP=1` on sdm_e34, main's 5b20d0c against this build (sorted): the one added line, `SCHED VehicleUpdate 9 bf_play::vehicle_horn::sound` (the
  index is that build's; `leave_map` on `OnExit(Playing)` isn't in the dump, which skips a schedule that hasn't been initialized).
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 170 tests (168 passed, 2 ignored: not this ticket's), `bf_play` 1067 (1066 passed, 1 ignored), none failed. The 13 this
  ticket added are in `play_vehicle_horn.rs`: the id is `alarm_1`'s hash, the hook's entries, its hold, the button, a tap's toot, a hold, a press again, a button held from before, the rounds, the fade, the clocks,
  the distance gain, and the real archives'.

#### Guessed, not done, found

* **Guessed** (every number is the demo's own): `MIN_TOOT` 0.3 s, `FADE_OUT` 0.05 s, that a press again inside the toot goes on as the same toot, that the gain is the entry's (full at the ride's eye), that
  a button held through a menu waits for a new press, that the Squad Command menu's cursor blocks the horn as it blocks the driving, and the buttons (the product owner's). **Nobody has listened**:
  whether `alarm_1` passes for a hummer's horn, and whether a tap's 0.3 s is the toot wanted, is the product owner's ear's.
* **Not done**: **AI hearing the horn**: a horn would be EVT_SOUND_ENEMY_NOISE (49), which six personality tables answer with GOAL_INVESTIGATE (11) or INVESTIGATE_GUARD (13) and the line 18187d61, "did you hear
  that?"; nothing in the game posts 49 (or 47, 50, 51: the code map), the demo's `deliver_one` gives every event but 52 the gunshot's friend rule where the game's has no team test for other ids, and the radius
  (alarm_1's 60 m is a guess) and the post (a press, or each round of a hold) are a design for a ticket of its own (leads.md §3). Stereo placement (the sound is gain by distance only, as the other positional sounds here);
  a horn on the HUD's ride line; another hummer's horn (only the ridden one is driven).
* **Found**: (1) `Game::sound_bank_from` always opens the donor's language banks, even when every wanted id is in memory (sdm_e34's 0.82 MB for `alarm_1`, up to 17.5 MB for a campaign donor): the
  horn's read could skip it; optional and outside this ticket. (2) #639's engine fade despawns its voice in the frame that takes its volume to 0, and `sound_classes::revolume` (`PostUpdate`) never
  applies that 0: the sink is dropped at the last step's volume. The horn's voice outlives that frame by one for it, so a stop is a fade to nothing at any frame rate (at 60 fps, 1.0, 0.67, 0.33, 0; at a
  capture's 15 fps the step is longer than the fade, so the log shows one step); the engine's could do the same.

### Vehicles 7: a hummer's damage and death (#559)

**The damage is the data's; the death is the demo's own, invented.** The game's hummer takes damage like a barrel and
dies by doing nothing (below), so what happens when it dies here is made up from the game's own unused pieces: its
`exp-hummer-*` effects, the burnt wreck type and a Shrike vehicle's death record. Each choice says where its numbers
came from. The product owner's words for it: "add damage or transition it to a different model that makes it look like
it's ruined, plus a burst of flame on the vehicle".

`src/bin/play_vehicle_wreck.rs` is most of it (`plugin`: `prepare` and `wreck` chained in the ride's schedule
`VehicleUpdate` after `control`, and with the hooks `roll` and `strike` before it). It reaches the rest through a few
small edits: `level_scene.rs` (`indoor_material` is public: the wreck is lit as the hummer was), `play.rs` (the module and
its plugin), `play_driving.rs` (a comment: where a destroyed hummer's wreck is; and a field in a test's `Vehicle`),
`play_vehicles.rs` (a `Vehicle` knows the box round its wreck's collision, `Vehicle::wreck`, and the body a death sets down
is set beyond it: `exit_wrecked`, `out_of_wreck`) and `play_vehicle_camera.rs` (the hand-back's copy of the hummer keeps the
pose it had: the occupant, below). Everything else is shared as it was:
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
  at 0 is `State::Dead` as before and is what the rest waits for. **Three factors are the demo's since #677, for rounds
  only**: a round's BALLISTIC, LASER and PARTICLE x0.25; a blast or an area of those types (the Energy grenade's PARTICLE) x1
  ([below](#rounds-take-a-quarter-677)).
* **The blast** (`explosion`): one effect type the demo registers (named `fv_hummer_explosion`; the game has none), put
  together from the game's pieces and started at the hummer's centre (its archetype's `<h_e99750a9>` point, as the scenery
  has it), standing up in the world on the hummer's heading (since #807's review: play_vehicle_righting.rs `upright`, as its
  fire, `fire_place`; ALE plays an effect in the effect's own frame, so turned with a hummer that died on its side or its
  roof, its shock ring stood up like a wall), by the rules a spawned effect has (play_effects.rs, #492: its owner is whoever
  killed the hummer, so a grenade's blast keeps Tex as the killer; the hummer's own record is spared). What is seen:
  `exp-hummer-master` and `exp-hummer-add` at once (the fire is an effect of its own, below). The sound, the damage area and
  the camera shake are the Shrike grav rider's death record's (h_0e8aaf9c, in m09_a, m09_b, m09_c and m09_x): the sound
  h_065168c9 (2.4613 s, falloff 20 m), 25 of Type 10 (EXPLOSION) a second for 1 s to 8 m, the same all the way (falloff
  `NONE`), push 1, and a camera shake of 0.2 for that second to 8 m. **Why that record**: the ticket's two candidates were
  the chopper's chain (h_0aa3f030: 250 in 15 m, an 18 m effect sphere) and the barrels' blast (h_02b37a16: 80 for half a
  second in 3 m, 40 in all). The chopper's kills a body at the hummer's door (Tex has 115 hit points; the ticket says hurt)
  and the barrels' 3 m only just reaches that door (2.6 m from the hummer's centre) and is a barrel's picture. The grav rider
  is the data's vehicle of the hummer's size with a death record (100 hit points, a 3.21 m radius), and its death plays
  `exp-chopper-master` and `exp-chopper-add`, the pair the hummer's is named after; its 8 m cover the hummer's 6 m length and
  a body at either door, and 25 a second is a moderate burn. The pairing is the demo's. The area hurts everyone in range
  through the characters' handler (the player, the squad, enemies: `damage::Hit`, the map's step and factors) and sets off
  the breakables in it by their own factors (a barrel: x10 for EXPLOSION, so the barrels in sdm_e10's hangar go with it, and
  so does the cargo of sdm_m03's and mp8's hummers); the shake and the sound are the effect's, as every effect's are.
* **The burn** (`burn`, `BURN`): `fire_short` (h_00dbbb7b, about 12 s) and `fsmoke` (h_1b105c84, about 16 s), ALE effects of
  common's library, an effect type of its own (`fv_hummer_burn`) **started when the wreck is put in, at its place after
  it has settled** (below): a wreck that fell burns where it lies, not where it died (the first build started the fire
  with the blast, at the hummer's old place: 0.66 m above the wreck in the run below). The choice of the effects is the
  demo's, made by looking beside the others that would do: `fbigflame` and `ffactoryflame` are flare-stack columns
  several metres tall, `trashfire` and `barrel_fire` a bin's and a barrel's. They run their own length (the type's,
  15.77 s) and end: no fire is kept on the wreck after that. A hummer whose wreck can't be had burns where it stands. Since #807
  the wreck is put in where its thrown body comes to rest, and the fire starts there, standing up in the world: in the cab, or on the
  upper side of a wreck on its side or its roof ([The throw](#the-throw-807)).
* **The swap** (`wreck`): the frame after the blast starts (so the fireball and the wreck are in the same picture:
  `start_effects` makes an effect the frame after it is pushed; for a hummer destroyed while it is being righted, #635, the frame its
  turn ends, so the wreck is put in where it lands: [below](#vehicles-a-tilted-or-overturned-hummer-635)), the hummer's drawn model is despawned, its collision is
  taken out of the arena (`Arena::take_out`), its scenery record is taken off the list (`Scenery::take_off`) and marked
  gone (`Arena::set_gone`: so the prompt and the ride see a gone hummer), and the wreck's model is spawned at the
  hummer's transform (`Arena::moving_place`: where a driven or moved one is, else where the level puts it) with the
  wreck's collision under an object number of its own (`Arena::place`, as the test tools' scenery has), after the
  wreck has settled (below) and anyone its collision would stand on has been set down beyond its doors (the occupant,
  below); then the fire starts on it. The heading and the tilt are kept. **Since #807 the swap is in two steps** ([The
  throw](#the-throw-807)): the model the frame after the blast, drawn on the hummer's body as the blast throws it and it slides and
  rolls, and the collision, the settling and the fire once that body rests; what this bullet and the next say of the swap's pose is
  of the pose it rests at. It is lit as the hummer was (sdm_e10's hangar hummer is `light-usage` 1, the indoor pair:
  `indoor_material`).
* **Settled on the ground** (`settle`): the wreck's own collision rests on the lowest points it has **as it stands**
  (`low_points`: its vertices put through the hummer's pose, those within `LOW_BAND` 0.3 m of the lowest, the lowest of
  each `LOW_CELL` half-metre square: 8 to 10 of them), so a hummer that died on its roof rests on the roof's points. (The
  first build took the points lowest in the wreck's own frame, the wheel side's, which are the highest of a wreck on its
  roof, and so dropped it by their 2.3 m, into the floor: the review's finding; `BF_TEST_VEHICLE_ROLL` stages one,
  Verified.) The wreck is then dropped straight down by the least gap between those points and the floor under them
  (`Arena::floor_below` from `FLOOR_RISE` 0.5 m above each point), never raised (the level's own wrecks sit 4 cm in the
  ground). **A floor more than `MAX_DROP` 50 m below is no drop at all: the wreck stays where it died** (the first build
  dropped it the 50 m and left it in the air, against this page's word). The four constants are **the demo's choices**:
  the band is the spread of the wreck's low points (its chassis boxes run -0.04 to 0.66), the cell a half metre on a 4.7
  by 5.9 m footprint, the rise a character's step (`STEP_UP`) and the limit ten hummer heights. On level ground it drops
  0.000 m (sdm_e10) or 0.004 m (m08_b); a hummer in the air over lower ground comes down onto it (0.664 m, below).
* **Where the wreck's model comes from** (`wreck_archetype`, `prepare`): the game's loaded types: the map's own when its
  archive has the wreck (e01, e10, e16, e23, e34, m03_b, mp6, sdm_e01, sdm_e10, sdm_e34 and sdm_m03 do), else the default
  level's, e01's, which every run loads after the map's own (`load_default_level`, play.rs), so in the demo **every map
  has the wreck's model**, including m03_c, m08_a, m08_b and mp8, which place hummers but have no wreck type of their own.
  Only when no model is loaded (`BF_LEVEL` names a default level without it, on a map without it) is it read from mp6's
  archive (`WRECK_ARCHIVE`, the smallest that has it) on a thread, as the scenery menu reads a piece (`Game::load_scenery`,
  #185), at the map's start; a hummer that dies before it is read blasts at once and is swapped when it is ready.
  The model is built once a map (3 to 4 ms).
* **The occupant**: the ride ends the frame the hummer dies (`End::Wrecked`, #554, in the ride's `control`): the body is
  set down at a door, the driver's side first, on clear ground **beyond what the wreck reaches**, and the camera is back on
  it on foot, looking at the door (`leave`; #556's 0.5 s blend back from the ride's view runs and the HUD's bar is gone
  from the frame the ride ends). The wreck's doors hang out past the hummer's hull: its collision reaches x -2.41 to 2.27 in the
  hummer's frame, the hull's is -1.72 to 1.73 (BF_VEHICLE_LOG's "its wreck reaches", measured once a map from the wreck's
  model: `vehicle_wreck::footprint`, `Vehicle::wreck`). So the spots are `OUT` 0.7 m beyond that box (`Vehicle::exit_wrecked`),
  with the line to each starting on the hull's face as before. A body set down 0.7 m from the hull's side, as A sets it
  down, would stand 0.25 m inside the driver's door when the wreck's collision is put in the next frame (the first build's:
  the review's BLOCKING 1: Tex "against the door"); the hull's spots are the answer only where neither side has ground
  beyond the reach (dry ground; since #650 the water too where no spot at all has dry ground, so a wreck in a pond puts its rider out on the water: [below](#vehicles-a-hummer-in-deep-liquid-650)). The rider is put out **alive, and not hurt by it** (#649, below): the first build
  of #559 hurt it `THROWN_OUT` (15 EXPLOSION through the damage handler) and let the blast's area do the rest (40 of Tex's 115 on
  STANDARD); the product owner's decision replaced that, so the blast's own area leaves **the rider that ride put out** alone
  (`EffectSpawn::spares`) and the body takes nothing on the way out. It is the ride that ended this frame **and was ended by this
  hummer's destruction** (`VehicleControl::ended`: a hand-over to a squad member, a turret taken or the body's death on the same
  frame ends the ride as those, and the blast spares no one). **There is no knock-back**: the "throw" is the set-down at the door.
  (Before #649 a rider the hurt killed was shoved as every blast kill is, `ragdoll::death_shoves`, at about 10 to 14 m/s with 10 hit
  points left: that shove, `wreck`'s own call, went with the hurt.) **Anyone else** the wreck's collision overlaps when it is put in is set down beyond the doors too
  (`clear_the_doors`): the body itself when it isn't in the ride and every character in `Squad`, which holds the squad's
  members **and the map's own characters, the enemies and the NPCs among them** (`Player::in_squad()` tells them apart), each
  moved the same way. A character is overlapped where its body's axis, feet to head, comes within a body's radius
  (`BODY_RADIUS`, 0.4 m) of one of the wreck's triangles at the settled pose (`body_gap`: the axis sampled every `BODY_SAMPLE`
  0.2 m, the nearest point of each triangle by `ragdoll::closest_on_triangle`, either side of it: the arena's walls are
  one-sided). The wreck's box grown by a body's radius and height (`Vehicle::near_wreck`) is only the first test, since **all
  but two door fins of the wreck lie inside the hull's own box**: the collision beyond the hull's x range, measured on sdm_e10's
  wreck (284 triangles), is the two hanging doors', 14 triangles a side: the driver's at x -2.41 to -1.40, z -0.94 to -0.48, y 0.71 to
  1.95 and the passenger's at x 1.39 to 2.27, z -0.93 to -0.27, y 0.70 to 2.02. (The test had been the box alone, which moved a character
  0.5 m off the hull's side by the rear wheel, where the wreck has nothing: the review's finding.) One it overlaps is set on
  the nearest spot beyond the reach on its side, else the other (`Vehicle::out_of_wreck`: the same spots and ground tests),
  passing over a spot another character stands on (each one's new place counts for those after it: two at one door don't
  land together). The move (`set_down`) keeps the character's facing and its camera's yaw and cut: `testtools::teleport`
  turns the view to the body's facing, which the first version let it do, so a body moved at the swap saw its view swing
  (180 degrees in the run below). The log has a line for each character the box takes in, before the swap's: how near its body
  came and what was done (left where it stands, set down at [..], or overlapped with no ground beyond the doors: left), and the
  swap's line has the number set down ("N characters set down beyond its doors"). #556's blend is not
  touched by it: the rider is put at the death frame by `control`, not at the swap, and the blend's copy of the hummer
  keeps the pose it had (`Back::vehicle`: a hummer taken out of the arena would otherwise be put back at the level's own
  placement by `Vehicle::place`, wherever it had been driven from; the staged runs below show no pop either way). **The
  amount is invented**: the game has no vehicle to ride in, so nothing says what its death does to a rider. "Moderate" was
  taken as the barrels' blast, 40 in all, a third of Tex's 115 on STANDARD: 15 and the blast's 25 make 40.
* **Not there**: a wreck is not damaged or destroyed again; the cargo in a bed is not thrown off (what the blast doesn't
  break rides on with the wreck's body since #807, as in the driven hummer, and is left where it rests); a hummer
  put down by the test map's object tool
  (`LateBreakable`, no arena collision) and one taken away (a destroyer trigger, the map editor's deletion) are not
  swapped: only one that dies is.

#### Where it runs

In the ride's schedule, `VehicleUpdate` (play_vehicles.rs): `prepare` then `wreck` after `control`, so a ride the death ends is
ended with the hummer's own collision still in place (the exit spot is worked out against it), and the hooks `roll` and `strike`
before `control`. Since #807 `wreck` is also ordered after the drive (play_driving.rs `pose_wheels`: it reads the body `drive`
has just stepped), and by nothing else: it runs where it ran, after the impacts' `run_over` and the AI's `watch`. It needs no
edge to `run_over`: `drive` names the driver the wreck's body spares in the frame of the death, as it makes the car the wreck's
body before `run_over` runs (`become_wreck`), and the only cars `wreck` names him on (with the kick, `Driving::kick`) are ones
`drive` didn't make its wreck's body (never driven, asleep, or landing from a righting: `Driving::make_wreck`), which `run_over`
passes over in that frame. An edge was tried and dropped: a plain `.before(run_over)` put a sync point of its own between
`wreck` and `run_over`, and `before_ignore_deferred` pushed it to after `run_over` (Bevy carries an ignored edge's commands on
to the next edge); the captures were the same either way. The ride's checks come in `decide`'s order: the body gone, **the
hummer gone** (`End::Gone`: taken out of the world), a turret taken, the body dead, then the hummer destroyed (`End::Wrecked`),
then A. A hummer that dies is dead but not yet gone (`wreck` sets it gone, after `control`, a frame later), so the death frame's
ride ends as `Wrecked`; a hummer that is gone, or a body that is dead, in the frame it is destroyed ends the ride as those, and
`wreck`, which asks what ended the ride (`VehicleControl::ended`), throws no one out of it. **No system is added to `Update` or
to any `OnEnter`**, and no ordering edge to either (#240: a new system in `OnEnter(Playing)` reordered that schedule's others).
The per-map state is a component of an entity of its own, spawned by the first `prepare` of a map, so `end_play` (which despawns
what a map made) starts the next map clean. `roll` and `strike` are added only when their hooks' variables are set.

#### Test hooks

* `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>[,<damage type>[,<hummer>]][;...]`: at that sim time `amount` of the damage type
  (the game's numbers: 1 BALLISTIC, the default, 2 BLADED, 3 BIOREACTIVE, 4 GAS, 5 FLAME, 6 PARTICLE, 7 SONIC, 8 LASER, 9 PSYCHIC, 10
  EXPLOSION) goes to the hummer the player rides, else the placement named (`fv_hummer_0`, hashed, or `h_` and eight hex
  digits), else the nearest one to the body that still stands, dealt by nobody, through the object's own damage: its
  factor for the type applies and its 100 hit points fall (`500,10` kills it; `500,9` does nothing; BALLISTIC, the default, LASER and
  PARTICLE are x0.25 since #677: the hook's damage counts as a round's). Entries go in time
  order. One that doesn't read, **a name included** (`h_zz`: neither a placement's name nor `h_` and eight hex digits, which
  the first build took for "the nearest hummer"), is left out with a warning on stderr; a hummer already destroyed, or none on
  the map, is said and the entry spent. The hook's own line, "t S: BF_TEST_VEHICLE_DAMAGE: 500.00 of type 10 to <hummer>
  (object N) x 10 = 5000.00: 100.00 -> 0.00 hit points, destroyed", **prints without BF_VEHICLE_LOG**, as the other hooks' lines do.
* `BF_TEST_VEHICLE_ROLL=<s>,<degrees>[,<hummer>][;...]` (new with the review): at that sim time a hummer (named as above, else
  the one the player rides, else the nearest) is turned about its length through the middle of its hull and set down on the
  ground at the height its lowest corner had: 90 for a death on its side, 180 on its roof (`rolled`; the log says "turned 180
  degrees about its length: [x y z] to [x y z]"). Its collision, model and scenery record move together
  (`moving::move_placed`, as `BF_TEST_MOVE_OBJECT`'s slide moves them, #553), so a hummer with no collision to move, or one already
  destroyed, is said and the entry spent. #559's recipes stage the death on foot: a rolled hummer's origin is 2.28 m over the floor, which failed
  the exit's `LEVEL_WITH` ground test, so a ridden one found no exit spot and the body stayed parked. Since #635 a ridden rolled hummer is got out of (its exit
  is measured level with the world) and righted, and the hook stages that ticket's checks ([below](#vehicles-a-tilted-or-overturned-hummer-635)).
* `BF_VEHICLE_LOG=1` adds: the count of the map's hummers with hit points and the wreck's model ("wrecks: ... built from
  the game's loaded types ...: 25 meshes, 284 collision triangles, in 3 ms"); the survey's line for each hummer ("... doors at
  z -0.42; its wreck reaches x -2.41..2.27 y -0.02..2.30 z -2.88..2.97; the driver's side's exit [..], the passenger's [..]");
  a death ("is destroyed [by <who>]: its blast (...) starts at [..][, with the player in it]"); the rider ("the player is put out of
  ...: health H of M, spared its blast", #649; #559's first build's "thrown out" line is gone); and
  the swap ("is swapped for its wreck (from ...) at [..], dropped D m to rest on the floor (on N points), K collision triangles
  as arena object J; the fire starts at [..][; N characters set down beyond its doors]"; since #807 two lines, the model's at the
  swap and the wreck's at the rest: [The throw](#the-throw-807)), the line before it for each character
  the wreck's box takes in ("<hummer>'s wreck: <who> stands D m from its collision (feet [..]): clear of it: left where it
  stands | overlapped: set down at [..] | overlapped, and no spot beyond its doors has ground: left").
* `BF_SCENERY_LOG=1` logs every hit on the hummer, by whoever dealt it, with its factor; `BF_DAMAGE_LOG=1` the blast's
  area on the body tick by tick.
* Used with them: `BF_TEST_GOTO`, `BF_TEST_GO_AT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_THROW=<s>,<hold>` with
  `BF_CAMERA_PITCH` (a grenade at the hummer), `BF_TEST_FIRE=1` (the rifle), `BF_TEST_MOVE_OBJECT` (a hummer out in the
  air), `BF_TEST_HEALTH=<hp>` (a body that the throw kills), `BF_TEST_LEVEL=<s>,<level>` (a second map), `BF_VIEW_AT=x,y,z,yaw,pitch`
  (a camera that stays where it is, degrees), `BF_CAMERA_LOG`, `BF_SOUND_LOG`, `BF_RAGDOLL_LOG`.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), `BF_VEHICLE_LOG=1`, the frames looked
at, on this branch (main's 86d888f merged in: the review's second round) against `bf_main/bf_play_86d888f.exe`. Every number is from
the final build's logs.

* **A parked hummer killed by the hook** (sdm_e10, `BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-22,47.2,-23
  BF_TEST_VEHICLE_DAMAGE=2.0,500,10 BF_SCENERY_LOG=1`, 120 frames): "500.00 of type 10 ... x 10 = 5000.00: 100.00 -> 0.00
  hit points, destroyed" at 2.00, the blast at [47.59, 17.90, -31.52], "swapped for its wreck ... at [47.60, 16.93, -31.51],
  dropped 0.000 m ... (on 9 points), 284 collision triangles as arena object 1909; the fire starts at [47.59, 17.90, -31.52]"
  at 2.07. Frames 28 and 29 are the hummer whole (dark: indoor light); frame 30 the fireball and the wreck in its place together
  (no tyres, the doors hanging, the roof open); frames 31 to 36 the fireball and the hangar's barrels going off; frame 45
  smoke over the wreck; frames 70 and 119 smoke, and a fire glowing in the cab.
* **A ride ended by the death** (`BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_DAMAGE_LOG=1 BF_CAMERA_LOG=1 BF_SOUND_LOG=1`, 120 frames; the body parked 2.02 m from the
  hull): the ride ends at 3.00 ("the hummer was destroyed") and the body comes out on the driver's side at [46.94, 16.94, -28.45]
  facing 175.4 degrees: **3.13 m from the hummer's origin, beyond the wreck's driver's door** (which reaches 2.41 m; the first
  build's spot, [46.99, 16.94, -29.14], was 2.45 m out, with the body's radius inside the door). **Since #649 the rider is unhurt (115.0 throughout; see "The driver is safe inside") and what follows about its hurt is the first build's.** Thrown out: 15 EXPLOSION (115.0 ->
  100.0), then the blast's area, 1.67 a tick of 0.067 s at 3.15 m for a second (to 75.0): 40 in all. **The hand-back** (the
  review's checks): "the view blends back to the body's over 0.5 s" from the eye at [54.93, 21.91, -30.94], its per-tick lines at
  0.07 to 0.33 s of the blend giving the weight 0.05, 0.18, 0.35, 0.55 and 0.74 and "pulled in 0.000, out 0.000" every time, the eye
  running smoothly on to the body's [46.93, 19.82, -24.33]: no snap when the hummer is taken out of the arena (the hand-back's
  copy of the hummer keeps its pose, below). **The engine** (`BF_SOUND_LOG`): "stops (the hummer's engine, the ride is over; fading
  out over 0.3 s)" at 3.00 and its volume 0.35, 0.25, 0.15, 0.05 and 0.00 at 3.07 to 3.33 (the 0.45 it stopped at, #639's fade); no
  door sound at the death. Frame 43 is the driving camera on the whole hummer with its bar and the "to get out" line; frame 44 (3.00)
  has both gone, the hummer still whole; frame 45 the fireball and the wreck; frames 46 to 48 the fireball; frames 52 and 60 the
  camera on foot with Tex standing beside the wreck's hanging door, clear of it, the health bar lower each time.
* **Anyone at a door** (`BF_TEST_GOTO=47.02,-29.55,47.02,-29.55 BF_TEST_VEHICLE_DAMAGE=2.0,500,10`, the body on foot 2.15 m from
  the hummer's origin at its driver's side, 90 frames): "swapped for its wreck ...; 1 character set down beyond its doors" at 2.07,
  the body at [46.94, 16.94, -28.45] the next frame (BF_CAMERA_LOG: from [47.02, 16.94, -29.44], 1.0 m on). Frames 28 and 29 Tex stands at
  the whole hummer's side ("Hold [X] to drive the hummer."); frame 30 the wreck and the fireball with Tex where he stood, frame 31 a step
  nearer the camera; frames 33 to 89 Tex beside the wreck's open door.
* **Who the wreck moves** (`clear_the_doors`; sdm_e10, `BF_VEHICLE_LOG=1`, 50 to 60 frames, the final build). **Not touched**: Tex 0.5 m off the
  driver's side by the rear wheel, where the wreck has nothing (the review's staging: `BF_TEST_GOTO=49.42,-29.14,49.42,-29.14
  BF_TEST_GOTO_LOOK_UNTIL=0.5 BF_TEST_VEHICLE_DAMAGE=2.0,500,10 BF_CAMERA_LOG=1`: the stand-still goal leaves the body facing -pi and the
  camera at yaw 0, which is the case where a nudge turns the view): "tex stands 0.86 m from its collision (feet [49.43, 16.94, -29.14]): clear
  of it: left where it stands" and no "set down" in the swap's line; the camera's feet read [49.427, 16.935, -29.14] and its yaw 0.0000 before
  and after 2.07 (the first version moved him). **Overlapped, the view kept**: Tex at (47.02, -29.55), which the hummer's hull holds at
  z -29.44, the door fin 0.17 m off (`BF_TEST_GOTO=47.02,-29.55,47.02,-29.55 BF_TEST_GOTO_LOOK_UNTIL=0.5 ...`): "tex stands 0.17 m from its
  collision (feet [47.02, 16.94, -29.44]): overlapped: set down at [46.94, 16.94, -28.45]", the camera's feet 47.019 -> 46.939 at 2.13 and its
  yaw 0.0000 before and after. A build with `set_down`'s restore of the yaw left out reads 0.0000, then **-3.1416 from 2.13 on**: frames 31 to 33
  of it show the view turned round to Tex's front in the fog, of the final build's the same view as before with Tex a step nearer the camera and the wreck
  and the fireball behind him. **The map's characters** (`--test`, so that `BF_TEST_NPC` runs; Tex at the door as above, `BF_TEST_NPC="0.5,h_0b5f6e21,
  enemy,frozen,46.55,-29.4,16.94;0.5,hawk,friend,frozen,47.2,-33.8,16.94"`): Tex 0.23 m: set down at [47.01, 16.94, -28.44]; the enemy, a Filthy
  Mutant, 0.46 m off (it was pushed off the fin by Tex): "clear of it: left where it stands"; the friend at the passenger's door, 0.22 m: "overlapped: set
  down at [47.25, 16.94, -34.52]" (its own side: the passenger's spot); "2 characters set down beyond its doors". Two enemies at the driver's
  door with Tex 9.5 m away (`BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100`, enemies at (46.6, -29.55) and (47.05, -29.5), pushed to
  (46.42, -29.50) and (47.22, -29.41) by each other): 0.28 m and 0.35 m, set down at [46.34, 16.94, -28.49] and [47.74, 16.94, -28.38], 1.4 m
  apart (the second counts the first's new place: `others`; `crowded` itself is the unit-tested `a_spot_is_crowded_by_a_near_body_on_its_floor`).
  With `BF_VIEW_AT=47.0,19.2,-24.0,0,-14` (60 frames): frames 27 and 29 have both mutants standing against the whole hummer's side, from frame 31
  (2.07) they stand a metre nearer the camera in front of the wreck, clear of its hanging door, and frames 45, 55 and 59 show them there as the fireball and
  the smoke go.
  **A warped squad member** (`BF_TEST_WARP="1.9,flint,46.7,-29.55,0,17.5;1.9,hawk,47.2,-33.7,0,17.5"`, Tex at (47.2, -22)): "flint stands 0.06 m
  from its collision (feet [46.68, 16.94, -29.48]): overlapped: set down at [46.60, 16.94, -28.47]"; Hawk, warped to the passenger's side, had
  walked out of the wreck's box by 2.07 (the squad's follow) and has no line. The doors' fins were measured with a temporary print in `prepare`
  (removed): the 28 of the 284 collision triangles that reach beyond the hull's x range, all of material 3, 14 a side, as the figures above.
* **A rider the throw kills** (**gone with #649: the rider takes no hurt**; the first build's check: the ride above with `BF_TEST_HEALTH=10 BF_RAGDOLL_LOG=1`, 100 frames): "the player is thrown out
  of fv_hummer_0: 15 EXPLOSION ... health 10.0 -> 0.0 of 115.0, dead: its death shoved as a blast's kill is"; "ragdoll tex: death shoves
  asked: magnitude 30.0 type 10 factor 0.9 at [46.94, 18.13, -28.45] along [-0.20, 0.36, 0.91]", "ragdoll shove: magnitude 31.0
  ... 67.5 N s on every body"; the corpse's root goes 9.9 m/s at 0.07 s, 11.6, 10.6, 9.9, 9.1, 8.7 and 8.3 m/s over the next 0.4 s
  (the mean of the cores 13.8 m/s at first) from [46.94, 18.14, -28.45] to [46.16, 19.12, -24.69]: away from the hummer, 3.8 m in
  0.47 s. (The first build asked for no shove: the review's finding. The lines' `t` stays 3.00 after it: the controlled
  character's clock stops with it.)
* **Not thrown out when something else ended the ride** (m08_b, `BF_TEST_GOTO=58.8,152.5,63.8,152.5
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_COMMAND=3.0:flint:0.1 BF_TEST_VEHICLE_DAMAGE=3.66,500,10,fv_hummer_0`, 70 frames:
  the command's hand-over lands at 3.67, the frame the hit does): "the player leaves fv_hummer_0 after 2.67 s: the controlled
  character is another; the body stays where it is parked ...; health 90.0 of 90.0", "is destroyed: its blast ... starts at
  [63.79, 22.19, 152.50]" without "with the player in it", **no "thrown out" line**, the swap at 3.73. The first build asked only
  whether a ride had been in this hummer, so it would have hurt the new character. (The body's death on the same frame and a turret
  taken on it are the same test, `ended()`; they weren't staged: `BF_TEST_DIE` and the turret hook act a frame after the hit's.)
* **A hummer that died on its roof or on its side** (new: `BF_TEST_VEHICLE_ROLL=1.0,180` / `1.0,90` with
  `BF_TEST_VEHICLE_DAMAGE=3.0,500,10`, `BF_VIEW_AT=50.5,20.5,-24,0,-20`, sdm_e10, the body on foot, 100 frames each). On its roof:
  "turned 180 degrees about its length: [47.60, 16.93, -31.51] to [47.60, 19.21, -31.53]" (the origin 2.28 m up: the roof on the
  floor), and at 3.07 "swapped ... at [47.60, 19.21, -31.53], dropped 0.000 m to rest on the floor (on 8 points)": the wreck lies
  on its roof where the hummer did, **not sunk** (the first build dropped it 2.3 m, into the floor); the fire starts at [47.59, 18.24,
  -31.52], at the wreck's centre as it lies. On its side: to [47.69, 18.65, -32.66], "dropped 0.000 m (on 3 points)", the fire at
  [47.60, 18.66, -31.69]. Frames 10 (on its wheels), 25 and 43 (turned over), 45 (the wreck in the same place with the fireball), 46,
  60 and 99 (the wreck on its roof, the rims up, smoke over it; dark in the hangar); the side's frames 25 to 44 the hummer on its side,
  45 to 46 the fireball, 99 the wreck on its side behind smoke.
* **A hummer in the air** (over lower ground: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0.5,88,-25 BF_VIEW_AT=88,20,-17,0,-18` puts it at
  (88, -25) at its own height, killed at 2.0, 90 frames):
  "swapped ... at [88.00, 16.26, -25.00], dropped 0.664 m to rest on the floor (on 10 points)", **the fire at [87.99, 17.24, -25.01]**,
  0.66 m below the blast's [87.99, 17.90, -25.01]: on the settled wreck (the first build burned at the hummer's old place, in the
  air). Frames 28 and 29 the hummer over the grass, frame 30 the wreck lower with the fireball, frames 60 and 89 the wreck on the
  grass, smoking.
* **Grenades** (sdm_e10, `BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100 BF_TEST_THROW=1.0,0.3 BF_CAMERA_PITCH=-0.5
  BF_GRENADE_LOG=1 BF_SCENERY_LOG=1`, 140 frames; the pitch is what aims the throw at the hummer): the Frag bursts 1.4 m from it,
  "takes 54.00 x 10 (type 10) from tex -> 0.00 hp", "killed by tex" and "is destroyed by tex" at 3.87, the swap at 3.93. At -0.3 (100
  frames) it bursts 5.8 m away and takes 18.13 x 10, destroyed at 4.13, swapped at 4.20. From outside the hangar wall
  (`BF_TEST_GOTO=47.2,-16,47.2,-17`, 130 frames, no pitch) the Frag 2.3 m away takes 46.70 x 10, destroyed at 4.27, swapped at 4.33 (the log
  only: the camera faces the wall).
* **The rifle** (`BF_TEST_GO_AT=100 BF_TEST_FIRE=1` from (47.2, -22), 150 frames): 18 hits ("takes 4.94 x 1 (type 8) from tex ->
  95.06 hp" at 1.27, then 5.54, 6.03 ..., the last 4.90) kill it at 8.33, the swap at 8.40. (Since #677 each round is x 0.25: the gun's 50 rounds
  leave it at 25.0 hit points; a kill on foot is the grenade's, above, or `BF_TEST_VEHICLE_DAMAGE=1.0,600`, [below](#rounds-take-a-quarter-677).)
* **The factors**, through the hook on sdm_e10 (`"0.5,20,3;1.0,20,4;1.5,20,9;2.0,20,2;2.5,2,7;3.0,5,10;3.5,10,1;4.0,20,1,
  fv_hummer_9;4.5,200,5"`): 20 of Type 3, 4 and 9 do nothing (x 0, 100.00 stays); 20 of Type 2 is 5.00 (x 0.25, 95.00); 2 of
  Type 7 is 10.00 (x 5, 85.00); 5 of Type 10 is 50.00 (x 10, 35.00); 10 of Type 1 is 10.00 (25.00); the name that isn't on the
  map says "no hummer to hit on this map"; 200 of Type 5 (FLAME, no factor listed: x 1) kills it. **A name that doesn't read**
  (`"0.5,500,10,h_zz;1.0,5,1"`, 30 frames): "BF_TEST_VEHICLE_DAMAGE: "0.5,500,10,h_zz": "h_zz" isn't a placement's name or h_ and
  eight hex digits: left out" on stderr, and the second entry's 5.00 takes the nearest hummer to 95.00 (the first build took a name that didn't read for
  "the nearest hummer").
* **Other maps** (all `BF_TEST_VEHICLE_ENTER` rides ended by `BF_TEST_VEHICLE_DAMAGE=3.0,500,10`): m08_b in daylight
  (`BF_MAP=m08_b BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0`, 110 frames; its archive has no
  wreck, the default level's is used): the body out at [61.30, 21.20, 154.42], thrown out for 9.0 on the campaign step (the first build's: unhurt since #649) (115.0 ->
  106.0), a wreck dropped 0.004 m (on 8 points); frame 43 the hummer with its bar and line, 44 the bar gone, 45 and 46 the blast,
  frames 60 to 109 the wreck in the open with Tex at its door, the door hanging beside him, the fire out in the smoke. mp8
  (`BF_LEVEL=m08_b BF_MAP=mp8 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2 BF_SCENERY_LOG=1`, 100 frames: **no wreck model loaded at all**,
  so "no wreck model is loaded: reading mp6's on a thread" and "built from mp6: 25 meshes, 284 collision triangles, in 4 ms" at
  0.00): the same wreck ("swapped for its wreck (from mp6) ... dropped 0.000 m ... arena object 1087"), the body out at [22.75, 18.92,
  20.76], and four breakables around it (crates and cans, "takes 1.67 x 10 (type 10) ... breaks") going off with the blast. sdm_m03
  driven up a rock slope at about 8 m/s (`BF_MAP=sdm_m03 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE=1.5,1,0 BF_TEST_VEHICLE_DAMAGE=4.0,500,10`, 150 frames): the body out at [-12.97, 27.13, 88.57], the wreck at [-12.61,
  27.38, 85.48] on the slope at the hummer's pose (dropped 0.000 m on 3 points), the barrel in its bed set off by the blast
  ("breakable 285 ... takes 1.67 x 10 (type 10) ... breaks"). Three hummers of m08_b
  (`BF_TEST_VEHICLE_DAMAGE="1.0,500,10;2.0,500,10;3.0,500,10"`, no name: the nearest each time): three swaps, arena objects
  2196, 2197 and 2198.
* **The wreck is solid** (`BF_TEST_GOTO=47.6,-24,47.6,-40 BF_TEST_VEHICLE_DAMAGE=0.5,500,10`, 150 frames): the body runs into
  the wreck at the garage's end and stays at its front; swapped at 0.60.
* **A second map** (`BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_VEHICLE_DAMAGE=1.0,500,10 BF_TEST_LEVEL=3.0,sdm_e10`
  with `--test`, 220 frames): the second sdm_e10 starts its own state, "wrecks: 1 hummers with hit points on this map" and the wreck
  built again (4 ms), and the hook kills and swaps again, arena object 1909.
* **Captures repeat** (#240): the parked kill and the ride's kill, each twice, 120 pictures each, 0 differ (the ride's with
  `BF_CAMERA_LOG`, `BF_SOUND_LOG` and `BF_DAMAGE_LOG` on), and the strip's three runs of the final build, 90 pictures each, 0 differ. The
  batch's build, a build before a comment and a log line's plural were changed (`characters` to `character`), and the final build give
  the same pictures for the parked kill and the ride's (0 differ of 120 each) and differ in one picture of the strip's 90 by one pixel of
  1 to 2 levels (frame 80, at (540, 435)): not chased.
* **Open: the m08_b ride kill's captures come in two versions, four pixels apart** (the review's tester found one-pixel differences between
  repeat runs in this recipe, the 10 hit point ride kill (frame 54) and mp8's; chased for the third round's time box, **not pinned down**; only the
  m08_b recipe was re-run). `BF_MAP=m08_b BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_VEHICLE_DAMAGE=3.0,500,10,fv_hummer_0 BF_STATE_LOG=1`, 130 frames, `BF_MUTE=1 BF_BACKGROUND=1`, the final build, 8 runs: **4 and 4**.
  Run B differs from run A at the same four pixels every time, by the same amounts: frame 85 at (406, 455) by 7 levels, frame 109 at
  (887, 465) by 8, frame 118 at (287, 456) by 8 and frame 121 at (1007, 472) by 9 (one pixel each, on the wreck's body panels, B the
  brighter; the other 126 frames are the same in all eight runs). So it is one discrete difference between processes, not noise. What it isn't, by
  the runs: *the simulation or the entity ids* (`capture_diff.py state`: an A and a B run have every `state` line the same, ids included, and two
  A runs differ in one group's ids for 0.4 to 0.7 s and have the same pictures; `rnd` is 0 throughout); *the drawing of a state* (the same recipe
  with `BF_CAPTURE_FREEZE=80`, 190 frames: frame 81 differs from 80 and each of the 108 frames from 82 to 189 is identical to its predecessor); *the ride*
  (main's 86d888f on the same ride with no death, three runs of 130 frames: 0 differ); *the effects' point lights* (`BF_NO_EFFECT_LIGHTS=1`, 8
  runs: 5 and 3, the same four pixels by the same amounts; the pictures differ from the lit ones all over, so the four pixels do not depend on them);
  *this module's own hash maps* (`low_points`'s cells are sorted, the two caches are only looked up). What it might be (guesses, none tried): a
  tie between two coplanar faces of the wreck's model at an exactly equal depth, settled by a draw order that follows something the digests
  don't cover (the meshes' asset ids, the order the render phase's bins are sorted in); or a difference in the wreck's own mesh data between processes.
  Next step for whoever takes it: hide the wreck's parts, then the burn effect, then the blast with a temporary hook and see which removes the split
  (8 runs show it; compare with `capture_diff.py frames <a> <b> --list`). The ticket's own pictures that repeated (the parked kill, the ride's, the strip's: each
  twice or more, 0 differ) are not evidence either way.
* **No change where no hummer dies**, against `bf_play_86d888f.exe` (`capture_diff.py frames`), run twice (the batch's build and the final
  build): e34 standing (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures) and running
  (`BF_TEST_GOTO=-31.86,14.77,-20,10`, 75), sdm_e10's ride in and out (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, 75) and a walk past the hummer to the garage door (`BF_TEST_GOTO=47.2,-27.8,58,-28.5
  BF_DOOR_LOG=1`, 120), sdm_m03's drive and leave (`BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE=1.5,1,0 BF_TEST_VEHICLE_LEAVE=4.0 BF_CAMERA_LOG=1`, 110), the scenery's wrecks and breakables: sdm_e34's placed wreck standing
  (`BF_TEST_GOTO=-48.27,64,-48.27,60`, 75) and shot (`BF_TEST_FIRE=1 BF_SCENERY_LOG=1`, 120), a barrel hit
  (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100 BF_TEST_HIT=1.5,3.0 BF_TEST_HIT_NEAR=-31.86,14.77 BF_SCENERY_LOG=1`, 100) and a
  hit on the hummer that doesn't kill it (50 of its 100 hit points: `BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_GO_AT=100
  BF_TEST_HIT=1.0 BF_TEST_HIT_ANY=1 BF_TEST_HIT_NEAR=47.6,-31.5 BF_SCENERY_LOG=1`, 75; without `BF_TEST_HIT_ANY` the hook hits only
  what has a debris list and takes the nearest barrel): 0 differ in all nine, and the scenery logs of the three that print them are the
  same line for line (19, 37 and 6 lines).
* **The schedules**: `BF_SCHEDULE_DUMP=1` on e34 for both builds (lines `SCHED ...`, sorted: the dump lists the schedules in a different
  order each run): 18 schedules, 701 systems on main's 86d888f and 703 here (705 with both hooks); the only schedule that differs is
  `VehicleUpdate` (7 systems to 9, or 11), with `prepare` and `wreck` (and `strike`, `roll`) added and the order of the others
  unchanged; every other schedule's lines are the same.
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test`: the library 168 passed (2 ignored), `bf_play` 1053
  (1 ignored), 12 of them this module's (the blast, the burn, the two hooks' entries, the resting points, the roof, the settle and
  its `MAX_DROP`, an upside-down wreck not sinking, the footprint box, a rolled hummer's pose, the wreck's type and
  `a_body_overlaps_the_wreck_where_its_axis_comes_within_its_radius`: a door fin beside, in front of and through a body, a triangle
  over its head, none at all) and two the vehicles' (`a_destroyed_hummers_exit_clears_its_wrecks_doors` and
  `near_wreck_is_the_wrecks_box_grown_by_a_body`).

#### Rounds take a quarter (#677)

**The demo's own value, not the game's** (the product owner's decisions of 2026-12-11: BALLISTIC first, then LASER and PARTICLE
added the same day, and rounds alone): the hummer takes **a round's BALLISTIC (Type 1), LASER (Type 8) and PARTICLE (Type 6) x0.25**,
the guns' rounds (the bullet guns', the laser guns' and the particle guns': Tex's sdm_e10 Confed LZR-23 is LASER, the Saryl-45
PARTICLE). **Only rounds**: a hitscan shot, a bolt or a ray (`ObjectHit::round`), `BF_TEST_HIT` and the hook
`BF_TEST_VEHICLE_DAMAGE` (which counts as a round). A blast or an effect's area of those types takes the type's x1, as in the
game: **the Energy grenade's blast** (h_f7d6b42e, PARTICLE, radius 9) hurts the hummer in full. So does a missile's direct strike
(`ObjectHit::round` false: an explosive's, like its blast; the demo's call), a crash and a turret's self-destruct. The game's
`fv_hummer` lists no factor for any of them, so the game's hummer takes a round's full value
(x1), and the demo's squads and enemies (who shoot at a driven hummer since #558) shot one to pieces in a few seconds. Every other
factor stays the data's: EXPLOSION x10 (a grenade, a barrel's or a missile rack's blast, the wreck's own area), BLADED x0.25, SONIC
x5 (the product owner's call: SONIC stays the game's), BIOREACTIVE, GAS and PSYCHIC x0, NORMAL (a crash, #557), POWERBLADE, FLAME
and the rest x1. Only the hummer's type
(h_f624d98a): a barrel, a crate, a turret and the burnt wreck take rounds by their own lists, as before.

Where: `play_vehicle_wreck.rs` `damage_factor` (`HUMMER_ROUNDS`, `DTYPE_BALLISTIC`, `DTYPE_LASER`, `DTYPE_PARTICLE`), which `play_scenery.rs` `damage`
reads for every hit on a breakable object (shots, the hook `BF_TEST_HIT`, blasts, areas, crashes, `Scenery::hurt_now`) in place of
the type's own factor, with `damage`'s `round` (true for shots, `ObjectHit`s with `round`, `BF_TEST_HIT` and the hook; false for
blasts, areas, crashes and the turret's self-destruct), and `BF_TEST_VEHICLE_DAMAGE`'s line. So `BF_SCENERY_LOG`'s line for a round on the hummer says "takes 4.94 x
0.25 (type 8)" or "x 0.25 (type 1)", the hook's "50.00 of type 1 to fv_hummer_0 (object 131) x 0.25 = 12.50". `BF_SCENERY_LOG`'s map
dump ("breakable N: ... factors [...]") still lists the type's factors as the data has them. #663's stages and the ride's bar go by
the share of hit points left, so they come at the same shares; it takes four times the rounds to reach them. **The recipes above and
below that hurt the hummer with rounds** (`BF_TEST_HIT`'s 50, `BF_TEST_VEHICLE_DAMAGE` without a type or with type 8 or 6, a gun) were
measured before #677: on a build with it each such hit takes a quarter of what they say (`BF_TEST_HIT`'s 50 takes 12.5, not 50); the
ones that destroyed the hummer say inline what destroys it now (EXPLOSION, `,10`, or four times the amount), and #663's stage recipe
reaches its stages with `"1.0,200;3.0,100;5.0,60;8.0,500,10"`.

A unit test holds it (`the_hummer_takes_a_quarter_of_rounds_and_the_rest_by_its_type`: 1, 8 and 6 x0.25 on the hummer from a round and
x1 from a blast, x1 on a barrel, 7 x5 and 11 x1, EXPLOSION's blast x10, the rest as the data's list). Verified on sdm_e10 with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15
fps, `BF_VEHICLE_LOG=1 BF_SCENERY_LOG=1`, against main's `bf_main/bf_play_cb8377d.exe` run beside it, the frames looked at (the
BALLISTIC runs on the first build, BALLISTIC alone; the rifle's on the LASER one; the particle gun's on the PARTICLE one, run again
on the rounds-only one with the same log; the Energy grenade's on the rounds-only one):
* **The Energy grenade's blast** (a blast, not a round: `BF_TEST_INV=Energy:5 BF_TEST_GRENADE_TYPE=Energy BF_TEST_THROW=1.0,0.3
  BF_CAMERA_PITCH=-0.5 BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100`, 120 frames): "breakable 82 (h_e48c8f5d) takes 81.69 x 1
  (type 6) from tex -> 18.31 hp" at 4.20, stage 2 at once, as main's line; `capture_diff.py frames`: 0 of 120 differ.
* **A particle gun** (Tex with `BF_TEST_WEAPON="Saryl-45"`, PARTICLE, `BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100
  BF_TEST_FIRE=1`, 150 frames): "takes 13.46 x 0.25 (type 6) from tex -> 96.64 hp" at 1.27, the same rolls as main's; light smoke at
  7.07 (47.4), black smoke at 10.00 (22.8), 25 hits to 12.5 hit points by 11.20; main's 8 hits destroy it at 4.20. The hook
  (`BF_TEST_VEHICLE_DAMAGE="1.0,2,7;1.5,20,6;2.0,20,8;2.5,20,1"`): SONIC "x 5 = 10.00" as the game's, then PARTICLE, LASER and BALLISTIC
  "x 0.25 = 5.00" each.
* **Tex's own rifle** (the Confed LZR-23, LASER: `BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100 BF_TEST_FIRE=1`, 600 frames): "takes
  4.94 x 0.25 (type 8) from tex -> 98.76 hp" at 1.27, the same rolls as main's; light smoke at 15.53 (49.5), black smoke at 21.80
  (25.0) with the gun's 50th and last round (frame 340: "0" rounds left, the plume over the hummer), where main's 18 rounds kill it at
  8.33.
* **The hook's hits on a ridden hummer** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26
  BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_HIT=2.0,4.0,6.0 BF_TEST_HIT_ANY=1 BF_TEST_HIT_NEAR=20.2,-23`, 120 frames):
  "takes 50.00 x 0.25 (type 1)" each, 100 to 87.5, 75.0 and 62.5, the bar 166 to 145.2, 124.5 and 103.8 units with its flash
  (frames 28 to 100); main takes 50 x 1, the bar to 83 at 2.00, and the second hit destroys it at 4.07.
* **Rounds** (Tex with `BF_TEST_WEAPON="Bower 20"`, a BALLISTIC gun, `BF_TEST_GOTO=47.2,-22,47.2,-23 BF_TEST_GO_AT=100
  BF_TEST_FIRE=1`, 300 frames): each pellet x 0.25 (the same rolls as main's, 10.82 to 13.67), 33 hits from 1.13 to the death at 9.27,
  the stages at 6.20 (32.9: one volley took it from 51.0 past 0.5), 7.20 (23.3) and 8.27 (7.9); main's 9 hits kill it at 3.13.
* **A match's bots shooting the driven hummer** (#558's recipe, since #792 with `BF_BOTS_START=1` for the bots' old start: `BF_NO_SQUAD=1 BF_MATCH=10,-,1
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,-22,112,-85.4 BF_TEST_GOTO=-26,113,-26,113 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=0.1`, 300
  frames): Flint's 24.68 x 0.25, Hawk's x 0.25, Brutus's BLADED x 0.25 as before; 45 hits (Hawk 21, Brutus 18, Flint 6) and
  "destroyed by hawk (NPC 4)" at 17.20, where main's 15 hits (Hawk 7, Brutus 6, Flint 2) destroy it at 5.87.
* **A grenade** (Vehicles 7's: `BF_TEST_THROW=1.0,0.3 BF_CAMERA_PITCH=-0.5`, 140 frames): "takes 54.00 x 10 (type 10)", destroyed at
  3.87, swapped at 3.93, as main; `capture_diff.py frames`: 0 of 140 differ.
* **#663's stages** (`BF_TEST_GOTO=47.2,-22,47.2,-23`, 135 frames): `BF_TEST_VEHICLE_DAMAGE="1.0,200;3.0,100;5.0,60;8.0,500,10"` on
  this build ("200.00 of type 1 ... x 0.25 = 50.00") against main's `"1.0,50;3.0,25;5.0,15;8.0,500,10"`: the same hit points, the
  stages at 1.00, 3.00 and 5.00 at 0.50, 0.25 and 0.10 of the full, and 0 of 135 frames differ.
* **An undamaged ride** (Vehicles 4's drive, `BF_TEST_DRIVE="1.5,1,0;3.5,0.5,-1;9.0,-1,0;11.5,0,0"`, 180 frames, `BF_STATE_LOG=1`):
  0 of 180 frames differ from main; the state lines differ in entity ids alone.

#### The driver is safe inside (#649)

**No longer, but for the hummer's own end.** Since the product owner's decision of 2027-01-01 the driver is hurt in his seat as his passengers
are ([below](#vehicles-whoever-is-at-the-controls-can-be-hurt)). Of this section the wreck's rule still holds, its second point; `vehicles::safe_inside` and all that asked it are
gone, and what the rest says is how it was until then.

**The product owner's decision (2026-12-10); the game has no drivable hummer, so nothing here is from the game's data.** While the
player rides, the parked body (`vehicles::parks`, #554) takes no damage of any kind: blasts, gas clouds, bullets, grenades, a
liquid, a fall or a damage trigger. The hummer takes its damage as before (a hit on it, a blast beside it, a ram), and a wrecked
hummer puts the rider out alive. Once the ride is over, the body is a normal one and every hit counts.

* **Where it is held**: at the places damage is taken, not at each source. `vehicles::safe_inside` (play_vehicles.rs) is the one
  test (the parked body, except while a deliberate test kill is dealt: `BF_TEST_DIE` and `BF_TEST_SUICIDE`, `invincible::killing`,
  so the death can still be tried in a ride). It is asked by `Hit::on` (play_damage.rs: the type's factor is 0 for it, so every
  source's amount is 0 and the sources that skip a hit of nothing, the areas, the grenades' blasts, a plate,
  skip it whole: no hurt line, no tint, no victim entry), by `take_hit` (play.rs: the handler every hit, blast, fall, liquid and
  trigger kill goes through: the missiles' blasts and the shots land at 0 here and are refused, with the blood and the line they would have drawn) and by `Player::lose_health` (the three partial ticks: a plate's,
  an area's, a gas cloud's), and the gas cloud's victim test (play_gas.rs: it has no skip of a hit of nothing). The AI's and the blade's
  shots don't tell the victim's brain it was attacked (`brain::attacked`, play.rs `land_ai_shot`, play_power_blade.rs), and the Energy
  bolt's red tint is left alone (play_energy.rs): a hit that took nothing draws none. It stacks with the
  map editor's invincibility switch (#618), which it doesn't replace: that one lets the blood, the hurt line and the tint through;
  this one lets none.
* **The wreck**: the rider is put out by `End::Wrecked` as before (`exit_wrecked`, beyond the wreck's reach), and the first
  build's `THROWN_OUT` hurt is gone. The wreck's blast (`explosion`: 25 EXPLOSION a second for a second to 8 m) is spawned with
  `EffectSpawn::spares` set to the rider's body when `ctl.ended()` says this hummer's destruction ended the ride, and
  play_effects.rs's `area_damage` leaves that character out of that area. The spare is by the area, not a time: a body put out
  and walking back into the cloud of a gas grenade, or hit by another blast, is hurt as normal. **The product owner's decision (#649's
  review): only the hummer's own blast spares them.** When something else wrecks the hummer, a missile rack's say, that blast
  still catches the player put out (it is not spared; the parked body is safe from it only while the ride runs). The spared
  rider is the parked body of a ride that `control` ended by the wreck, or one still running in that hummer when its blast starts
  (`ctl.riding()`: only a guard, for a kill that comes after `control` in the frame; #557's crash runs before `control`, so it is
  not one). Everyone else in the 8 m is hurt as
  before (the squad, the enemies).
* **Verified** (sdm_e10, 100 frames; the on-foot runs against `bf_play_5b20d0c.exe`, main): `BF_TEST_GOTO=47.2,-27.8,47.2,-27.8
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_VEHICLE_LOG=1 BF_COMBAT_LOG=1`: the ride ends at 3.00,
  "the player is put out of fv_hummer_0: health 115.0 of 115.0, spared its blast" and no "hit tex" line follows (main: "thrown out
  of a hummer 15.00", 115.0 -> 100.0 and the area's 1.67 ticks); the wreck is swapped at 3.07 as before, and the last frame
  against main's shows the HUD bar full against hurt. **A gas cloud on the ridden body** (`BF_TEST_GRENADE_TYPE=Gas BF_TEST_DROP=2.0
  BF_TEST_VEHICLE_DAMAGE=6.0,500,10 BF_GRENADE_LOG=1`, 240 frames): the cloud at the parked body for 5.5 s from 2.15; health 115.0
  at the exit (6.00), then "tex poisoned from +4.00 to +5.60 s: 48.8 HP, health 66.2 / 115": nothing while riding, the cloud's
  share at once after. **A Frag at the parked body** (`BF_TEST_GRENADE_TYPE=Frag BF_TEST_DROP=2.0`, 90 frames): main hurts it 21.0
  at 1.0 m, the new build has no hit line. **On foot, 0 differing frames** (`tools/capture_diff.py frames`): an sdm_e34 walk (60
  frames), a Frag at the feet at 20 hit points (90), a Gas grenade at the feet (150), and a hummer's wreck with the body beside it
  on sdm_e10 (`BF_TEST_VEHICLE_DAMAGE=2.0,500,10`, 100). A unit test (`the_parked_driver_takes_no_damage`, play_vehicles.rs) holds
  `lose_health`.
* **Not tried**: bullets (the AI's shots and the turrets') on a ridden body, a liquid, a fall or a trigger's kill on one (all end in
  `take_hit`/`Hit::on`, whose rule the runs above show); a missile-rack ram (#557's recipe, since tried: [Vehicles 5](#vehicles-5-impacts-557), "A barrel and a rack": the rider is put out at 115.0 of 115 and the
  rack's own blast then takes 80 of it); the squad's and a passenger's riders (out of scope here; Vehicles 9, #561, made the riders
  not safe, [below](#vehicles-9-squad-mates-ride-along-561)).

#### The throw (#807)

**Reloaded's own, invented: the game destroys no hummer, and there is no footage.** The ticket: a destroyed hummer is thrown by its
blast, keeps its speed, slides and rolls, then rests as the wreck. Until it, the wreck was put in where the hummer died, in the frame
after the death, and a hummer killed at 13 m/s stopped dead. Every number below is a guess, tuned by looking at captures.
`src/bin/play_driving.rs` has the body (`Car::wreck`, `Car::blast`, `Car::wreck_velocities`, `wreck_shape`; the `Driving` calls
`set_wreck_model`, `make_wreck`, `kick`, `resting`, `let_go`), `src/bin/play_vehicle_wreck.rs` the death's steps (`wreck`, `kick`),
and play_vehicle_impacts.rs and play_vehicle_ai.rs take the moving wreck as a hummer (`Car::hits`). No physics crate: it is the
driven hummer's own rigid body and contacts.

* **The body** (`Car::wreck`): the hummer's own car goes on as its wreck's, made so by `drive` in the frame of the death before it is
  stepped (one never driven, or at rest in a frame with nothing else moving, is made drivable for it by `wreck` through
  `Driving::make_wreck`, as at a first drive). It has no wheels (none on the ground, none steered or spun, nobody at the controls), the
  hummer's mass (2500 kg), centre of mass and inertia, and **the speed and spin it died with**. Its contact balls are laid again over the
  wreck's shape (`wreck_shape`): the hull's box across and along (x -1.72..1.73, z -2.88..2.97 on sdm_e10) from the wreck's floor to its
  roof (y -0.02..2.30, the wreck model's lowest and highest vertices: the hull's box started at `BODY_FLOOR`, over the tyres), and a ball
  for each half-metre cube where the wreck's collision reaches more than `FIN_FROM` 5 cm out of that box: the two hanging doors, 7 balls
  on sdm_e10's wreck (x -2.41 and 2.27), so a wreck that goes over onto a door's side lands on the door. 277 balls in all ("277 balls over
  [-1.72, -0.02, -2.88]..[1.73, 2.30, 2.97] (7 of them its doors' fins)").
* **The slide** (`WRECK_FRICTION` 0.4): bare metal and rims on the ground, more than the driven body's 0.3 against a wall. Under the game's
  gravity a wreck sliding on its floor slows at 7.2 m/s^2: from the top speed, 15 m/s, it slides 15.6 m (15^2 / (2 x 7.2);
  `a_wreck_slides_to_a_stop`); it holds on a slope under 22 degrees (tan 22 = 0.4). **The landing** (`Car::wreck_velocities`): a wreck
  comes down flat on its floor, its roof or a side, dozens of its balls at once. The driven hummer's one pass over its contacts' bounces
  (`contact_velocities`) met the last of them and left the first as they were: a roof landing at 7.6 m/s was thrown back up at 7.7 m/s,
  rolling at 3.5 rad/s, and every wreck that went over came back onto its floor. The wreck's pass goes over them `WRECK_PASSES` 8 times,
  each contact's pushes summed, and the sum may take back the speed its push out of the face gave, no more (over the substep a contact
  never pulls). Held to a push of its own, a ball let out of an overlap kept the push out's speed and gained `PUSH_SPEED` more each
  substep: a wreck's body made 2 cm into the ground hopped 8 cm, one made 20 cm into it was thrown 1.9 m up
  (`a_wreck_put_into_the_ground_is_let_out_of_it`), and in the barrels' run below, whose box met the two small breakables it had just
  rammed in the frame of its death, the body was thrown back 0.6 m and up at 3.3 m/s (it stops on them now). Its friction counts the
  landing's push as well as the ground's hold (a wreck that comes down while sliding loses speed to it). The driven hummer's solver is as
  it was.
* **The kick** (`kick`, `Car::blast`): a push straight up under a point of the floor's rim that adds `KICK_UP` 4 to 5.5 m/s to its speed.
  The speed and the point (a share of the way round the rim from its front left corner, along its front first) are drawn evenly from the
  game's random, the LCG of 0x46cfd8 (`GameRandom::unit`, FUN_0022c940's [0, 1) fraction), in a value of its own seeded from the hummer's
  name and the time of its death, the seed stirred first (`GameRandom::stirred`, #807's review: put straight into the LCG, the seeds of
  deaths a frame apart, which differ in their times' low bits, gave first states that difference times the LCG's multiplier apart, so the
  kicks of neighbouring frames were tied to each other), so a capture repeats its throw (#240) and no shot's draw moves. The push turns it
  up on the edge across from the point. On flat ground (the wreck's body, 32 points round the rim, every quarter m/s): standing, pushed at
  4 to 4.25 m/s it rocks up 26 to 67 degrees and falls back; at 4.5 to 5 m/s it goes past 90 degrees 10 to 24 times in 32 and rests on its
  side 7 to 11 times; at 5.5 m/s it goes over 26 times (23 onto its roof). At 13 m/s it goes over 4 to 6 times in 32 at 4 to 4.25 m/s; at
  4.5 to 5 m/s it goes past 90 degrees 13 to 26 times and rests over 5 to 7; at 5.5 m/s it goes over 21 times. Drawn evenly in 4 to 5.5, a
  standing death hops and tips, past 90 degrees about one time in two and resting on its side or its roof one in four; a death at speed
  slides on and tumbles, past 90 degrees three times in five, and rests over one in four. (The first survey, before the landing pass's fix
  above, had every kick 2 cm into the ground and the push out's speed added to it, and chose 4 to 5 m/s.) **Not the ticket's lead** (3 to 5
  m/s up and a spin of 1 to 3 rad/s about a level axis): a spin about the centre of mass turns one edge down into the ground at once, and
  the ground takes the spin; in a survey of 1 to 5 rad/s about axes 0 to 90 degrees off its length, standing and at 13 m/s, none went over
  (with the first build's one-pass landing too).
* **The swap** (`wreck`): the frame after the blast (the fireball is drawn with the wreck, as before) the hummer's model is despawned and
  the wreck's drawn on the body, put where the body is each frame after. Its collision is the hummer's until the body rests, moved with it
  as a driven hummer's is (`drive`, `Arena::move_object`): characters meet it and shots hit it. It hits what it runs into as a hummer
  rolling on with nobody in it (play_vehicle_impacts.rs: a body is pushed aside, hurt or thrown, a breakable rammed, all by nobody) until it
  rests: a body from the frame of the death (`run_over` runs after the drive), a breakable from the frame after (`ram` runs before the
  drive), with the wreck's box (`Car::body_box`) turned as it is, on its side or its roof; the AI steps
  out of its way (#558, play_vehicle_ai.rs `watch`); it isn't charged for its own knocks (`crash` charges a hummer that is alive).
* **The rest**: the body rests by the driven hummer's rule (`Car::settle`: under 0.05 m/s and 0.05 rad/s for 0.5 s), or `REST_CAP` 8 s
  after the death for one that never stills (the ticket's 8 s; no run reached it: the throws rested 1.2 to 5.3 s after the death). Then
  its car is let go (`Driving::let_go`), the hummer's collision taken out of the arena, the wreck's put in as the body lies: on the ground
  already (its balls are over the wreck's own floor, roof and doors), so it isn't dropped. (#559's `settle`, from its lowest points as it
  lies, is for one with no body or let go at the cap: on a slope it dropped a wreck at rest 12 cm, its low end over a dip and so its high
  side into the slope.) Anyone its doors would stand on is set down beyond them, the wreck's collision put in (`Arena::place`, the static
  collision of #559) and **the fire started there**: the effects are placed once, where they start, and don't follow a moving wreck, so
  the fire waits for the rest (the developer's choice; the blast's fireball stays where the hummer died).
* **The fire stands up** (`fire_place`): turned only to the wreck's heading (play_vehicle_righting.rs `upright`, the turn the righting sets
  a hummer down on), it starts in the open cab at the hummer's centre (#559's place) on a wreck within 45 degrees of upright
  (`overturned`'s line, `OVERTURNED`), and on its upper side as it lies on one further over: where the vertical through that centre comes
  into the wreck's box from above (the box its body has, the hull's across and along and the wreck's floor to its roof, the doors' fins
  left out: the chassis' underside on its roof, a flank on its side). The box, not the collision's triangles: the wreck's collision is open
  over the cab and under its middle, and the line through the centre of a wreck on its roof met nothing until the roof, on the ground under
  it. A hummer that keeps its own model (no wreck's to be had) is measured by its hull's box. The first build turned the fire with the
  wreck: ALE plays an effect's particles in the effect's own frame (the burn's aligns are 0), so on a wreck on its roof the flames and
  smoke went down into the ground and none showed, and on one on its side they went out sideways (#807's review).
* **Who it spares**: the driver its destruction put out, the one its blast spares (#649): its hull pushes him aside and never hurts him
  (`WreckBody::spares`, play_vehicle_impacts.rs `run_over`), as the wreck can be thrown on past the door he was set down at. From the frame
  of the death: `drive` names him as it makes the car the wreck's body (`become_wreck`, from `rides`), before `run_over` runs; `wreck`
  names him again with the kick (`Driving::kick`), which matters only for a car `drive` didn't make so (one never driven, one at rest in a
  frame with nothing else moving, and one destroyed while it is being righted, #635, made so where it lands: `Driving::make_wreck`), and
  `run_over` passes over such a car in that frame (it has none yet, it is asleep, or it hits nobody, dead and not yet its wreck's body:
  `Car::hits`). Riders put out with him are not spared, as for the blast.
* **What doesn't throw**: a hummer with no wheels to make a car of (`Vehicle::rig`) or whose collision the arena won't move: its wreck is
  put in where it stands at once, as #559's was ("has no body to throw"). One destroyed while it is being righted (#635) turns on to where
  it lands, then its body goes on from there unkicked (the blast is over by then). The cargo rides with the body as in the driven hummer
  (`Car::board`), over too if the wreck goes over, and is left where it rests (the blast sets most of it off: sdm_m03's barrel, mp8's
  cans).
* **BF_VEHICLE_LOG** adds "t S: <hummer> is destroyed: its body goes on as its wreck's, without wheels, at V m/s turning W rad/s: N balls
  over [..]..[..] (F of them its doors' fins), friction 0.4", "<hummer>'s wreck is thrown by its blast: U m/s up, pushed under its floor's
  rim R of the way round from its front left corner", each frame's "<hummer>'s wreck at [..] heading H, tilted T degrees, speed V m/s,
  turning W rad/s; body C contacts, F faces", "<hummer>'s model is swapped for its wreck's (from ...) at [..]: it slides and rolls on with
  its body", "<hummer>'s wreck comes to rest at [..] heading H, tilted T degrees" and "<hummer>'s wreck (from ...) is put in at [..],
  tilted T degrees (its body came to rest S s after its death), as its body lies, K collision triangles as arena object J; the fire starts
  at [..], in its cab" ("on its upper side" past 45 degrees; "its body still moved after 8 s, dropped D m to rest on the floor (on N
  points)" at the cap). No new hook: `BF_TEST_VEHICLE_DAMAGE` with the ride's hooks stages every case.

**Verified** (sdm_e10, `BF_MUTE=1 BF_BACKGROUND=1 BF_VEHICLE_LOG=1`, `BF_CAPTURE` at 15 fps, the frames looked at; the open ground's hummer
`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6` with the body at `BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100`; the last build's runs,
after the review's fixes: the fire standing up, the kick's seed stirred and `wreck` ordered after the drive (round 3 turned the blast and
merged main's #800: their runs are the two bullets after the righting's); the sheets named are in the developer's scratchpad, `t807dev/`,
not the repo):

* **Standing** (`BF_TEST_VEHICLE_DAMAGE=2.0,500,10 BF_VIEW_AT=16,23,-10,-15,-22`, 165 frames): never driven, made its body at the death;
  kicked 4.12 m/s up under the rim 0.708 of the way round (its left side, by the rear); it tips up toward the low wall beside it (43.5
  degrees at 2.60) and falls back onto its floor at 3.40, at rest at 3.87 at [20.105, 16.897, -22.911], 0.1 m from where it died and turned
  6 degrees, put in as it lies; "the fire starts at [20.10, 17.87, -22.90], in its cab". Frames 29 the hummer whole, 31 the wreck rising in
  the fireball, 34 to 42 tipped up toward the wall, 46 to 51 falling back, 55 on its floor, 58 at rest, 100 and 164 burning in the cab
  (`stand7.png`).
* **At speed** (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0 BF_TEST_VEHICLE_DAMAGE=4.0,500,10 BF_VIEW_AT=40,24,0,90,-25`, 150 frames):
  destroyed at 12.69 m/s, the player put out and spared; kicked 4.82 m/s up under 0.727 (its left side, by the rear); it rolls up onto its
  side (past 90 degrees from 4.67 to 5.00, 93.9 at 4.80), flies and slides on it from 8.6 to 6.8 m/s while it spins round, comes back down
  onto its floor at about 6.6 and rests at 7.33 at [23.771, 16.162, 12.176], 15.9 m on from where it died and turned 177 degrees; "the fire
  starts at [23.80, 17.14, 12.13], in its cab". Frames 60 the blast, 62 the wreck rising, 70 and 75 on its side in the air, 85 coming down
  off it, 100 on its floor, 110 at rest, 149 burning in the cab (`fire/s_speed7.png`).
* **On the north slope** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,0.4,0;7.0,0,0" BF_TEST_VEHICLE_DAMAGE=8.6,500,10 BF_VIEW_AT=104,24,-44,90,-15`, 250 frames): at rest on the slope at
  8.27 (tilted 14 degrees), destroyed at 8.60, kicked 5.26 m/s up under 0.868 (its left side, at its doors): past its side at 9.00 and on
  over onto its roof (167.6 degrees at 10.67), at rest at 11.93 at [91.457, 19.035, -44.931], tilted 166.9 degrees, 3.8 m from where it
  died; "the fire starts at [91.28, 19.11, -45.08], on its upper side". Frames 129 the blast, 131 the wreck rising, 140 over in the air,
  150 and 160 landing on its roof, 179 at rest and the fire starting on its upturned floor, 200 and 249 burning there
  (`fire/s_slope7.png`).
* **The fire stands up** (the review's case: a wreck at rest on its roof showed no fire, its flames turned into the ground;
  `fire/final_fire.png`, a row each): upright, the standing kill above (frames 58 to 164, in the cab); on its roof at 179.8 degrees
  (`BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_VIEW_AT=16,23,-10,-15,-22`, 165 frames: turned onto its side by the
  hook, kicked 5.42 m/s up under 0.349 at 3.00 and on over onto its roof, at rest at 4.53, "the fire starts at [19.57, 19.21, -23.15], on
  its upper side": flames and smoke going up from its upturned floor, frames 68 to 164); on its roof on the slope at 166.9 (above, frames
  179 to 249); and leaning on the low wall's top at 125.7 (`BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_VIEW_AT=16,23,-10,-15,-22`, 170 frames:
  the same kick throws it over onto the wall, at rest there at 4.80, "the fire starts at [21.46, 21.04, -23.70], on its upper side", on its
  upper edge, frames 76 to 169). Two more at rest on their roofs burn on top too: killed at 5.0 (176.2 degrees) and the garage's barrels
  below (179.8). The review's three deaths (`BF_TEST_VEHICLE_DAMAGE` at 2.1333 and 2.0667, which rested on the roof without a fire, and
  3.6, upright) draw other kicks with the stirred seed (4.89 m/s under 0.514, 4.94 under 0.429, 4.49 under 0.264) and rest upright (0.0,
  6.9 and 0.0 degrees), burning in the cab. No run came to rest on a side, near 90 degrees: the doors' fins, 0.5 to 0.7 m out on both
  sides, tip it on over or back. Eight deaths of a hummer turned onto a side first (`BF_TEST_VEHICLE_ROLL=2.0,90` or `2.0,-90`, killed at
  3.0 to 5.13, kicks of 4.0 to 5.4 m/s) rested four on the roof and four upright, so that case is checked only by
  `the_fire_stands_up_on_the_wreck_as_it_lies`. The fix's first build looked for the top along the wreck's collision: on its roof (174 and
  176 degrees) the vertical met the roof on the ground under the wreck, a fire under it, and at 125.7 nothing, which left it at the centre.
* **Destroyed while it is being righted** (#635's case, `BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_ROLL=2.0,180 BF_TEST_VEHICLE_RIGHT=3.5
  BF_TEST_VEHICLE_DAMAGE=4.0,500,10`, 120 frames): destroyed at 4.00 in the turn; "has landed at [20.200, 16.930, -23.000], destroyed: its
  wreck's body goes on from there" at 4.67, not kicked ("no push: it was being righted when it died, and the blast is over"), the model
  swapped there, at rest at 5.20 at [20.200, 16.897, -23.000], put in as it lies, the fire in its cab. Against main (`bf_play_75af420.exe`)
  the same to frame 68; from 69 the fire starts 0.53 s later (main's at the landing), the wreck in the same place (`turn5_vs_main75.png`).
* **The blast stands up** (round 3, against the build before it, the merge's; `r3/blast_rows.png`, `r3/roof_rows.png`,
  `r3/slope_rows.png`): killed on its side (`BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_DAMAGE=3.0,500,10 BF_VIEW_AT=16,23,-10,-15,-22`,
  165 frames: the blast at [20.02, 18.66, -22.97], the wreck then over onto its roof), its fireball, its ring spreading over the ground and
  its column of flames and embers going up are the standing kill's frame for frame (46 to 57 against 31 to 42); before, the ring stood
  beside it like a wall and the flames went off sideways. Killed on its roof (`BF_TEST_VEHICLE_ROLL=2.0,180`, the same kill, which turns it
  back onto its floor): the fireball rises and the embers and smoke go up (frames 46 to 65); before, the blast went into the ground and
  nothing of it showed after frame 53. Killed tilted 14 degrees on the north slope (above): the ring is level and the column goes straight
  up, where they leaned with the hummer before (frames 130 to 149). Killed while it is being righted (the run above, mid-turn): the same,
  where before it went off sideways and low (frames 60 to 80, `r3/turn_rows.png`; so that run's frames now differ from main's from the
  death, frame 60, not 69). The logs of all of them are the build before's line for line: only the effect's turn changed. The at-speed run
  (above) has round 2's log line for line, and its frames differ from round 2's from the death, frame 60, in the blast only (the hummer
  wasn't level as it died at 12.69 m/s, and its blast was turned with it). A death standing upright: the garage's (the new round's below)
  is the build before's pixel for pixel (0 of 220); the open ground's standing kill differs in the blast's particles only, by rounding (the
  turn made again from the heading): frames 32 to 39 by up to 722 pixels of up to 9 levels, a few pixels of its smoke up to frame 101,
  `capture_diff`'s largest mean 0.0004.
* **A new round** (#800, merged in round 3: `BF_MATCH=5,3,0,0,1 BF_MATCH_ROUND=6 BF_TEST_GOTO=47.5,-25.5,47.5,-25.5 BF_CAMERA_YAW=0`, the
  round's end at 6 s and its cut at frame 150; `round/rest_sheet.png`, `round/thrown_sheet.png`): killed at 2.0 in the garage
  (`BF_TEST_VEHICLE_DAMAGE=2.0,100000,10,fv_hummer_0`, 220 frames), it rests at 3.87 and burns; at the cut it "is put back where it was
  placed, at [47.60, 16.93, -31.51], repaired: its wreck taken away and its model drawn again", whole at its placement with no wreck and no
  fire from the fade (frames 151 to 219). Killed at 9.2 (`BF_TEST_VEHICLE_DAMAGE=9.2,100000,10,fv_hummer_0 BF_TEST_VEHICLE_ENTER=11.0
  BF_TEST_DRIVE=11.5,1,0`, 270 frames), it is kicked 4.83 m/s up and is still in the air on its side at the cut (89.9 degrees at 10.07):
  after it the same, whole at its placement with no wreck and no fire, and its car is made afresh with its wheels at the next drive ("236
  body balls" at 11.53), driven into the garage's wall at 12.20 (100.0 -> 98.1). From the cut its log is main's (`bf_play_79a7b5b.exe`)
  line for line; its frames differ from main's only in the blast's smoke, which drifts on through the fade on both builds (#800 leaves a
  blast to end by itself) but not alike (main's wreck had burned from 9.27 and this one hadn't come to rest; not chased), and are the same
  from frame 240.
* **Into a crate and an enemy** (the at-speed run with `--test`, 120 frames, `BF_SCENERY_LOG=1`): a supply crate at (22.6, 6.5), beyond the
  blast's 8 m (`BF_TEST_PLACE="0.2,supply crate,22.6,6.5,0"`): "t 4.67: fv_hummer_0 runs into breakable 610 (h_09a6856d) at 8.04 m/s: 85.6
  NORMAL", "takes 85.62 x 1 (type 0) from nobody -> 0.00 hp", "breaks", and the wreck rests where it did without it. A frozen Brutus at
  (22.6, 7.0) (`BF_TEST_NPC="0.5,brutus,enemy,frozen,22.6,7.0"`): "t 4.80: fv_hummer_0 runs into brutus (NPC 1) at 5.44 m/s (the hull's
  7.37 m/s ...): 46.7 NORMAL ..., health 105.0 -> 58.3 of 105.0; no clear spot to set it down: left" (the wreck on its side, its box
  turned), by nobody, then "pushes brutus (NPC 1) aside at 0.96 m/s" at 6.67, and at the rest he "stands 0.92 m from its collision ...:
  clear of it: left where it stands"; the wreck rests where it did without him.
* **Solid at rest** (the standing kill, the body sent at the wreck after its rest: `BF_TEST_GOTO=14,-23.3,26,-23.3 BF_TEST_GO_AT=7.0
  BF_CAMERA_LOG=1`, 150 frames): the wreck put in at 3.87; the body runs from x 14 at 7.0 and stops against its side between its open
  doors, the feet at x 18.35 from 7.73 to the end, 1.75 m from the wreck's middle (`solid3.png`, frames 100 to 149).
* **Captures repeat**: the standing kill, the at-speed run and the slope each twice: 0 of 165, 0 of 150 and 0 of 250 differ. The build
  committed (only a test changed since these runs) gives the standing kill's frames again (0 of 165). The other orderings of `wreck` tried
  (`plugin`'s doc: before `run_over` as well, and that edge as `before_ignore_deferred`) gave the same frames as the one kept for those
  three and the roof, the wall and the 5.0 deaths; the garage's long run (160 frames) was one pixel of one level apart in one frame (82)
  with `before_ignore_deferred`, which was dropped. (Round 1's first build once gave three at-speed runs of which one was a pixel of one
  level apart in one frame, frame 96, the logs the same line for line; not chased, and not seen since.)
* **No change to a hummer that isn't destroyed**, against main's `bf_play_75af420.exe` (`capture_diff.py frames`): the open ground's top
  speed, brakes and reverse (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;5.5,-1,0;7.6,0,0"`, 150 frames), righted from its side
  (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_RIGHT=3.5 BF_TEST_DRIVE="6.0,1,0;8.0,0,0"`, 150), on its roof and
  got out of (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_ROLL=2.0,180 BF_TEST_VEHICLE_LEAVE=4.0`, 90), the garage's pull-away against its
  partition (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0`, 90) and the slope
  (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0`, 150): 0
  differ in all five. Two that end in a death are the same up to it and differ from it, by design: the standing kill (frames 0 to 29 the
  same of 60) and the garage's barrels (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,46,-27.5,180 BF_TEST_GOTO=47.2,-27.8,47.2,-27.8
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,0.5,0 BF_TEST_RSTICK=1.0,-1,0,0.9`, 90 frames: the rammed barrels' blasts destroy the hummer
  at 3.07; frames 0 to 44 the same). There main's wreck stays where it died and the camera is in its fire's smoke from frame 50; this one,
  over the two small breakables it has just rammed (under its front, below the driven hull's box), stops on them in the frame of its death
  (6.04 to 0.58 m/s: a known look, Found below), is kicked 5.37 m/s up under 0.365 (its right side, behind its doors) and rolls over (past
  90 degrees from 3.53, 177.5 at 4.67), pushing the player aside unhurt five times from 4.13 to 4.60 (once about 5 m, across it: Found,
  below), and rests on its roof at 5.40 at [50.022, 19.244, -29.073]; "the fire starts at [50.03, 19.26, -29.09], on its upper side".
  Frames 54 to 66 have the camera held in at the body's back by the wreck rolling over it, 67 the cut, 69 to 89 the body clear by the
  garage's wall and the wreck on its roof beside it, burning (`r4g.png` against `r4main75.png`, `r4jump.png`). After the merge of main
  79a7b5b (round 3), against `bf_play_79a7b5b.exe`: the brakes, the righting and the garage's pull-away, 0 differ in all three.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on sdm_e10 for both builds, sorted: the same 758 lines; `VehicleUpdate` runs in main's order
  (`wreck` after `watch`: the edge to `pose_wheels` added no sync point and moved nothing). After the merge of main 79a7b5b (round 3): the
  same 763 lines as main's, `VehicleUpdate` in main's order.
* **Tests**: `the_wreck_is_its_floor_its_roof_and_its_doors`, `a_wreck_rests_on_its_floor` (sleeps on its floor, no jitter),
  `a_wreck_put_into_the_ground_is_let_out_of_it`, `a_wreck_slides_to_a_stop`,
  `a_wreck_slides_down_a_steep_slope_and_holds_on_a_gentle_one`, `the_blast_pushes_under_its_floors_rim`,
  `a_standing_wreck_is_rocked_or_turned_over`, `a_wreck_kicked_at_speed_tumbles_and_slides_on`, `a_wreck_landing_on_its_roof_stays_on_it`
  (play_driving.rs), `the_kick_is_drawn_from_the_name_and_the_time` (play_vehicle_wreck.rs: the draws of deaths a frame apart uncorrelated
  over 2000 frames, under 0.08 for three hummers; with the seed put straight into the LCG it fails, at 0.22 for fv_hummer_0's pushes) and
  `the_fire_stands_up_on_the_wreck_as_it_lies` (upright and at 40 degrees in the cab, on its roof and on its side on its upper side, with
  no box at the centre, standing up on its heading every time). The kick's survey (above) was a test run once and not kept. All tests: 261
  in the library and 1573 in bf_play pass (after the merge of main 79a7b5b; 260 and 1557 before it).
* **Not tried**: the AI's dodge of a sliding wreck (#558's `watch` takes it, as a hummer rolling with nobody in it), a wreck that never
  rests (`REST_CAP`), cargo carried by a thrown wreck, a wreck at rest on a side (above), the fire of a hummer that keeps its own model (no
  wreck's model loaded: below), the map editor's placed hummers, and any map but sdm_e10. A wreck thrown into a liquid (#650's `flood`
  looks at every hummer's hubs, a moving wreck's too, so it splashes, rings and is slowed by the liquid's drag on its body,
  `Driving::slow`, as a hummer rolling with nobody in it) was round 1's check's pond case, which looked right; the developer didn't run it.
  With no wreck's model (`Model::Failed`) the fire is placed by the hummer's hull's box, which runs from its tyres' bottoms to its roof (y
  0.01 to 2.27 on sdm_e10), not by a wreck's: on its roof such a hummer's fire would start at the height of its tyres' treads, about 0.4 m
  over the middle of its chassis' underside (`BODY_FLOOR` 0.45), in the air.

#### Guessed, not done, found

* **Guessed** (every one is invented, above): the pairing of the grav rider's record with the hummer's effects as the blast,
  and its 25 a second to 8 m; the burn's two effects; swapping a frame after the
  blast; the settling's four constants (`LOW_BAND`, `LOW_CELL`, `FLOOR_RISE`, `MAX_DROP`); the 0.7 m the body is set down beyond
  the wreck's reach (the hull's spots' own `OUT`; the reach itself is measured from the wreck's model); the effect types' names;
  and mp6 as the archive to read the wreck from when no model is loaded. #807's ([The throw](#the-throw-807)): the kick, `KICK_UP` 4 to
  5.5 m/s up under a point of the floor's rim drawn evenly; `WRECK_FRICTION` 0.4; `WRECK_PASSES` 8; `FIN_FROM` 5 cm; `REST_CAP` 8 s;
  the fire starting where the body rests, standing up, in the cab or past 45 degrees on the upper side over the centre (`fire_place`);
  the wreck's box from its own floor to its roof.
* **Not done**: the wreck isn't damaged or destroyed again, isn't in the scenery menu's list, and once it rests isn't pushed
  again (#807's throw keeps the speed and spin it died with until then); no
  fire is kept on it past the effects' own lengths (`fire_short` about 12 s, `fsmoke` about 16 s: compiled estimates of the
  ALE effects' durations, not measured against any footage, as there is none); the cargo in a bed isn't thrown off (since #807 it
  rides with the wreck's body, held in it, and is left where that rests: not tried); a hummer
  put down by the test map's object tool, one removed by a destroyer trigger and one the map editor deletes are not swapped.
  The wreck's sound as it burns,
  the doors' sound at a death (none plays) and the real-time cost of the first blast (captures run at a fixed step, and the
  effects' pipelines are warmed up at the map's start as the barrels') were not tried live; no run was made without `BF_MUTE`,
  so the engine's fade is read from `BF_SOUND_LOG` only.
* **Found**: the m08_b ride kill's two versions four pixels apart (Verified: open, not traced). #807: the driven hummer's body's one pass
  over its contacts' bounces (`contact_velocities`) throws a body that comes down flat on dozens of its balls back up at its own speed; the
  driven hummer meets the world an edge or a side at a time, behind its wheels, so it was left as it is and the wreck has a pass of its own
  (`Car::wreck_velocities`). The first build's at-speed throw, one of three runs a pixel apart from the other two (above), not seen since.
  The hand-back's copy of the hummer (`Back::vehicle`, play_vehicle_camera.rs, #556) is `Vehicle::place()`d each tick, and once the arena
  has taken the hummer out its place falls back to the level's own placement, wherever it had been driven from: it now keeps the pose it
  had when the ride ended (a small edit in #556's file; the staged runs showed no pop either way, so it is a precaution for a hummer that
  dies away from its placement). An upside-down hummer's origin is 2.28 m over the floor, which fails the exit's `LEVEL_WITH` test, so a
  ride in one finds no exit spot and the body stays parked: only the roll hook gets a hummer there (nothing in the demo turns one over), so
  it is the exit rule's own, left. Where no wreck model is loaded when the map's usables are made (the mp6 thread's case: a test
  configuration, `BF_LEVEL` naming a default level without the wreck, on a map without it) a `Vehicle` has no wreck reach, so the exit and
  the nudge clear the hull only. The hummer's sound (#639) is on main now: its engine stops with the ride, as at any other end of one. A
  hummer's blast sets off what stands in its 8 m, as a barrel's does, so a squad member beside a hummer when it dies is hurt by it: wanted
  for a vehicle, but a design call for the product owner. **A known look (#807)**: breakables under a hummer's belly when it dies (below
  the driven hull's box, which starts at `BODY_FLOOR` over the tyres, and inside the wreck's, which reaches down to its own floor) are
  inside its body when it is made, and hold it as a wall: in the garage's barrels run (Verified) it stopped dead in the frame of its death,
  6.04 to 0.58 m/s, and they weren't broken. Left so (#807's review offered leaving what it overlaps when it is made out of its contacts;
  then it would slide through them). Another (#807): a wreck that rolls over the driver it put out, in a tight place, pushes him out of its
  box along the nearest way out each frame it meets him (`run_over`: he is spared, so he is only ever pushed); where no spot there is clear
  he stays in it, and once it has rolled on the nearest way out can be its far side: in the garage's barrels run he was set down about 5 m
  off, across the wreck, in one frame (4.47: from [51.50, -30.19] to [46.59, -28.69], frames 66 and 67, where the camera cuts to him). Not
  chased: it is #557's push, met by a wreck that rolls over someone it may not hurt.

### Vehicles 5: impacts (#557)

**None of this is the game's: it is the demo's own, on top of the game's own damage path.** The game's hummer is a plain
object that nothing in it ever moves into anything (below), so what a moving hummer does to a character, a breakable
object or a wall is invented here; every number says so. What is the game's is the path a hit goes down once it is made, and
that is where every hit goes, so armour, damage factors, the own-side share, the hurt and death lines, the ragdoll and a
barrel's debris and blast work as for a shot.

`src/bin/play_vehicle_impacts.rs` is all of it (`plugin`: `crash` before the ride's `control`, `ram` after it and before the
drive, `run_over` after the drive, in the ride's schedule `VehicleUpdate`). It reaches the rest through small edits: `play_driving.rs` (a `Car` keeps the strongest
knock of the frame, `Car::bump`, and says its velocity, its hull box, its cargo and whether it is whole: `velocity`,
`velocity_at`, `body_box`, `skipped`, `whole`; `Driving::cars` and `bumps`), `play_scenery.rs` (`Scenery::rammable` lists the
intact breakable objects a body can break and `Scenery::ram` is the damage message of a shot or a blast for one), `arena.rs`
(`Arena::breakable_boxes`: the box of each breakable object's own collision) and `play.rs` (the module and its plugin); the
wreck (`play_vehicle_wreck.rs`) has three comments corrected (its `ctl.riding()` guard is no longer a crash that comes after `control`) and no
code touched. Read from default.xbe (rows in
the [code map](../code-map/README.md): damage-and-combat.md's `FUN_002232d0`, `FUN_00156e50`, `FUN_00157260`, `FUN_0015af20`,
`FUN_00156300`, `0x125600`, `FUN_0021ade0`, `FUN_0022c4d0` and `FUN_0004b9c0`, and characters-and-motion.md's `FUN_00115f90`,
`FUN_00125f40`, `FUN_00127290` and `FUN_0012b740`) and from `todo/vehicles-research/leads.md` (section 4: "Impacts" is a
verdict for the demo to make). No footage was recorded: there is nothing of it in the game to film.

#### What the real game does

Nothing of this. The hummer (`fv_hummer`, h_f624d98a) is a type-2 game object with 100 hit points and the factors Vehicles 7's
section lists (EXPLOSION x10, SONIC x5, BLADED x0.25, BIOREACTIVE, GAS and PSYCHIC 0, the rest 1); it is placed still and no
code moves it. No function in default.xbe is known that turns the speed of a moving object into a damage message (the research
leads, section 4, give impacts as the demo's to decide), so a character takes no damage from a thing that moves into it. The one
impact-like damage it has is a character's landing
(`FUN_0012b740`): a drop of over 5 m deals 100 x ((drop - 5) / 25)^2 of DTYPE_NORMAL, with no attacker. The path the demo's hits
join is the game's: a character's damage handler (0x125600) and `FUN_002232d0` scale the amount by the type's factor, the hit
points fall, and at 0 `FUN_00115f90` starts the death (its lines, `FUN_00125f40`; its shoves; the ragdoll's start,
`FUN_00127290`); a game object's death (`FUN_00156e50`, `FUN_00157260`) starts its break's countdown and debris
(`FUN_0015af20`, `FUN_00156300`) and the damage areas the debris list names (`FUN_0021ade0`: a blast hurts what is in its
range, the hummer by its factors, x10 for an explosion). The own-side x0.7 share is a weapon record's (`FUN_0022c4d0`,
`FUN_0004b9c0`: both characters on a squad's side): the game only applies it to a weapon's hit.

#### What is the demo's own

All of this is invented (the constants' docs in the module say so one by one): what each speed does, the damage, where a body
ends up and how it is thrown. The speed that counts is how fast the hull closes on what it meets: the hull's velocity at the
touch (`Car::velocity_at`: its speed and its turn) along the way out of the hull, less the part of the body's own velocity that
takes it away from the hull (`closing_speed`). A scrape along a flank closes at nothing, and so does a character running into a
hummer that stands: a character's `last_velocity` is the step its legs asked for before the walls stopped it, so counting its
approach made a squad mate that ran up to an awake but stopped hummer take the whole hit again and again until it died (the review
of this ticket; the first build subtracted the body's velocity whole). A ball that is deep in the hull's box when the frame ends
(15 m/s at 15 fps is a metre a frame) leaves it by the end or side the hull came in through, found from the hull's motion relative to
the ball (`Frame::touch`: of the faces it moves toward the ball at, the one touched last), not the nearest face, which for a body by
the corner of the bumper is the flank, at no closing speed: those hits were missed.

| What the hull meets | Closing speed | What happens |
|---|---|---|
| a character (its three balls, knee to chest, against the hull's box) | under 0.3 m/s (`NUDGE_SPEED`) | nothing: the collision's own push |
| the same | 0.3 to 3 m/s (`HURT_SPEED`) | **pushed aside, unhurt**: set out of the hull and slid off the flank it is nearer to at 3 m/s (`SHOVE_SPEED`), each frame it is touched; then left where it stands, a tenth or two off the flank, where the hull's own collision may take it along the flank (below) |
| the same | 3 m/s and over | **hurt**: `10 + 15 x (speed - 3)` of NORMAL (`ram_damage`: 10 at 3 m/s, 85 at 8, 105 at 9.33, 190 at 15), through the game's hit path, once a second for a body (`HIT_GAP`); a survivor is set down beside the hull on the flank it was nearer to (no knock-down: #471), a body it kills is **thrown forward** (below) |
| a breakable object (a crate, a barrel, a rack) | 3 m/s and over | takes the same amount of NORMAL as a shot's damage message would (`Scenery::ram`) before the hummer's own move, so what that kills breaks then, its debris and blast as when it is shot (#85), and the hummer drives through where it stood; the blast hurts the hummer by its factors |
| the same | under 3 m/s | a wall if it has collision (the level's own objects: it holds the hummer), nothing if it has none (an object the test map's tool put down: the hummer rolls through it, as a character walks through it) |
| a wall, a rock, an unbroken object, the ground (`Car::bump`: the hardest knock the hull's balls made in the frame, along the face's normal; never a tyre's) | over 5 m/s (`CRASH_SPEED`) | costs the hummer `6 x (speed - 5)` hit points of NORMAL by nobody (`CRASH_PER_SPEED`: 60 at 15 m/s, 0.48 at the garage partition's 5.08), through its own record: its factors, and its death and wreck (#559). A crash is a few bounces: for half a second from its first charge (`CRASH_GAP`) a knock pays only what it adds to the hardest already charged (`crash_charge`: a harder one the difference, an equal or softer one nothing), so a crash costs what its hardest knock does |

* **Who it is by.** A hit is by the player when the player drives the hummer (`Hit::by`): a squad mate or an NPC on the driver's
  side takes the weapons' **x0.7 own-side share** (a friendly rule chosen here), an enemy or a neutral takes the whole; a hummer
  that rolls on with nobody in it hits by nobody (no share, no kill credit). The body parked in the ride is never hit: it is in the hummer, and
  what the hummer runs into costs nobody in it anything.
* **The throw of a body the hit kills.** It is set down just clear of the hull along the way out (`out_along`), and its ragdoll
  starts with a velocity of `0.85` (`THROW_SHARE`) of the hull's at the touch, `0.35` (`THROW_SIDE`) of its level speed toward the
  flank the body was nearer to and 2 m/s up (`THROW_UP`), then the death's own shoves: the hit's, asked on the body's root
  (`Target::Root`, at the root's place) at a hundredth of a weapon's push (`RAM_PUSH`: the root takes `8 x 2 x the damage x 0.01 x
  0.9` N s, 3 N s for a 3.7 m/s kill and 21 for a 12 m/s one, no other body anything, a factor under 1 having no all-body share),
  and the game's up-kick as its own request beside it (the ragdoll refuses either while its root goes over 10 m/s, so a hit at
  speed gets neither and a slow one both). The first build asked the hit **body-less** (`Target::None`) at a quarter of a weapon's
  push, which the game's request queue (`FUN_000e00b0`) merges with the up-kick's, the same body, into one request of a factor over
  36: the all-body cap of 67.5 N s, so a 3.7 m/s kill flew 14.4 m while a 7.7 m/s one flew 8.7 and a 12 m/s one 10 (the review
  of this ticket). The numbers are tuned from runs, not measured: the ragdoll starts every body at 9 x the velocity it is given
  (`START_IMPULSE`, `FUN_00127290`), so a share of 1.2 sent a corpse 33 m and 0.7 left it on the hummer's hood (its damping,
  `LINEAR_DAMPING`, slows it where a hull holding its speed catches it up inside half a second).
* **Left as it was**: the hummer isn't slowed by a hit, a ram or a crash beyond what its own collision solver does (it drives
  through a broken barrel and a body at its speed). A corpse the hummer reaches again is nobody's (the dead aren't hit twice). A body
  beside the flank, one that was pushed aside or one that stood there, is **carried along the flank with the hull by the hull's own
  collision** (main's behaviour, not this module's: about 5 m on a slow pass, Verified), not left behind where it was pushed to.

#### Where it runs

In the ride's schedule, `VehicleUpdate` (play_vehicles.rs), **no system in `Update` or `OnEnter`**, so no other schedule's
order moves (checked, below):
* `crash` **first, before the ride's `control`**, on the knock the last frame's drive left (`Car::bump` is cleared only when the car
  is stepped again, in `drive`, after `control`). A hummer it kills is therefore seen destroyed by `control` in the same frame,
  which ends the ride (`End::Wrecked`, the body set down at a door beyond the wreck's reach), and the wreck's system (#559, after
  `control`; this ticket changes no code of either) finds that ride ended by this hummer's destruction and puts the player out of it alive,
  sparing him the wreck's blast (#649: `EffectSpawn::spares`), as for the test hook's blow or a blast. The first build ran `crash` after
  the drive, so the wreck's system saw the hummer dead before any `control` had ended the ride and, as #559 then was, did not treat the
  body as a rider: it walked out of the wreck with the blast's ticks on it and no line (the review of this ticket). #649 has since
  made the wreck's own test accept a ride still running in that hummer (`ctl.riding()`), so either order spares the rider; this one
  keeps it as for every other death of a hummer, the ride ended by `control` in the frame of the blast. The knock is charged a
  frame after it, and the swap for the wreck's model waits a frame after the blast as for every death of a hummer (#559: the first
  build's note that a crash-killed hummer was swapped the same frame was wrong);
* `ram` after `control` and before the drive (so what it breaks no longer holds the hummer that frame; the hull is swept along the
  frame's move in 0.4 m steps against each object's box, `swept_meets`; a hummer a crash or a blast has just destroyed, `Car::whole`,
  rams nothing);
* `run_over` after the drive and its wheels and before the camera's view; it goes through the player and the squad (the squad's vector
  holds NPCs and enemies too), and only for a hummer awake and whole. The sound reads its own list of knocks (`Driving::hear`,
  play_vehicle_sound.rs), not the bump this module takes.

A body set down by `run_over` is moved in `VehicleUpdate`, after the frame's `Update`: its model is drawn where it was for one frame
(as a ride's exit, play_vehicles.rs `leave`), and its `prev_xz` goes with it so that the next sweep isn't made through the hull. A frame
with no hummer driven does nothing here, and the boxes are taken once per map and arena.

#### Test hooks

None of its own: the existing ones stage everything. A frozen enemy or a friend in the way (`BF_TEST_NPC=<s>,<type>,<enemy|friend>,frozen,x,z`,
`--test`), the hummer put on open ground and driven (`BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`), a crate, a
barrel or a rack put in its path (`BF_TEST_PLACE=<s>,<supply crate|radiation barrel|missile rack>,x,z,yaw`), `BF_TEST_FREECAM` for a
view from beside or above, `BF_COMBAT_LOG`, `BF_SCENERY_LOG` and `BF_RAGDOLL_LOG`. `BF_VEHICLE_LOG=1` adds a line for each:

* "t S: <hummer> pushes <who> aside at V m/s: to [x y z]" (or "no clear spot: left"; "(hurt a moment ago)" when the speed is over 3 and
  the body was hit within the last second);
* "t S: <hummer> runs into <who> at V m/s (the hull's H m/s at [p]): A NORMAL, B after every factor, health a -> b of M; set down
  beside the hull at [p]" (a survivor) or "dead: set down at [p], thrown at [v]";
* "t S: <hummer> runs into breakable N (h_kind) at V m/s: A NORMAL at [p], the player's (name)" (the breakable's own hit lines
  follow in `BF_SCENERY_LOG`: "takes A x factor (type 0) from <who>", "killed", "breaks", "spawns ...");
* "t S: object N (a hummer) is knocked at V m/s at [p] (material M): C NORMAL, hit points a -> b".

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), `--test`, on sdm_e10, the frames
looked at. The hummer is `fv_hummer_0`, put at (20.2, -23) facing +z (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6`), the body
parked on the spot it was told to stand (`BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100`), `BF_TEST_VEHICLE_ENTER=1.0`, the
throttle full from 1.5 s unless said (`BF_TEST_DRIVE="1.5,1,0"`): its nose meets z -12 at about 8.5 m/s and z 9.5 at 14.6. The
hummer is drawn black in these frames (the indoor light, as in #559's). Every number is from the final build's logs.

* **Pushed aside unhurt** (`BF_TEST_DRIVE="1.5,0.13,0" BF_TEST_NPC="0.5,brutus,enemy,frozen,20.9,-17.5" BF_VEHICLE_LOG=1
  BF_COMBAT_LOG=1 BF_TEST_FREECAM="0.3,22.6,30.0,-16.5,0,-89"`, 140 frames): the hummer rolls up at 1.7 to 1.9 m/s; "pushes brutus
  (NPC 1) aside at 1.73 m/s: to [21.10, 16.88, -17.37]" from 3.60, ten lines to 4.27 (1.14 m/s) with Brutus at [23.09, 16.88, -16.53],
  2.2 m along the flank; no hit line, health 105 throughout. Frames 52 to 64 (from above): the small figure is pushed out to the
  hummer's right, 2.2 m across the nose's path in ten frames. **Not then simply left behind, as the first build's text said** (the tester's
  push3): tracked in the frames (its pixels' difference from a run with no Brutus, unprojected onto the ground, good to about 0.3 m) he
  stands at x 22.9, z -16.8 from frame 66 to 82, is **carried forward with the hull at its 1.9 m/s** from 82 to about 114, to z -12.5, 5 m
  from where he stood, and stays there (x 23.0). That is not this module's (it logs no push after 4.27 s): **main's build** (2cc5404, which has
  no impacts at all) carries a Brutus stood beside the flank from the start in the same way (x 23.1, z -17.5, the same run: carried from
  frame 76 to z -12.4, x 23.0), and the final place is the same to a tenth of a metre. With the hummer put on 94.6 degrees to drive dead
  straight (the recipe's 99.6 leaves it 5 degrees off, drifting a metre toward the body in 6 s) main carries a body at x 22.4, 0.47 m off the
  flank, as far as the capture goes (z -17.7 to -11.9, 6 m, the hull's length and more); one at 22.8, 0.87 m off, is pushed 0.6 m sideways as
  the nose passes and not carried; one at 23.4 isn't touched. This build's push aside, run on that straight hummer too, ends with Brutus at
  x 22.4 and carried on at the hull's speed to the end of the capture (z -10.6). So
  the hull's own collision takes a character within about half a metre of the flank along with it, and the push aside leaves the body inside
  that reach (its ball clear of the box by a tenth or two): see "Found".
* **Hurt at speed, alive** (full throttle, `BF_TEST_NPC="0.5,brutus,enemy,frozen,20.9,-17.2"`, `BF_TEST_FREECAM="0.3,22.6,28.0,-14.5,0,-89"`, 80
  frames): "runs into brutus (NPC 1) at 6.11 m/s (the hull's 6.22 m/s at [20.87, 17.37, -17.39]): 56.7 NORMAL, 56.7 after every
  factor, health 105.0 -> 48.3 of 105.0; set down beside the hull at [22.92, 16.88, -17.36]" at 2.27; frames 33 to 36 the figure
  is at the flank, then left standing behind as the hummer goes on (the hummer's speed isn't changed).
* **Killed: thrown** (full throttle then the brake, `BF_TEST_DRIVE="1.5,1,0;4.8,-1,0"`, `BF_TEST_NPC="0.5,brutus,enemy,frozen,23.0,9.0"`,
  `BF_TEST_FREECAM="0.3,29.5,19.8,12.0,90,-10;5.0,29.5,20.5,24.0,90,-12" BF_RAGDOLL_LOG=1`, 105 frames): "runs into brutus (NPC 1) at 14.60 m/s
  ...: 184.0 NORMAL, 184.0 after every factor, health 105.0 -> 0.0 of 105.0; dead: set down at [23.07, 16.06, 10.05], thrown at
  [-3.96, 2.04, 12.82]" at 4.73 (the launch is 0.85 x the hull's 14.6 plus 0.35 x 14.6 to the left and 2 up); the ragdoll's root goes
  21.5 m/s at 0.07 s, passes [20.2, 17.4, 19.3] at 0.53 s and comes to rest at [18.9, 17.0, 24.9] at about 2.5 s (4 m to the
  side the body was nearer to and 15 m ahead of the hit), the hummer (braking from 4.8) goes on past. Frames 62 to 68: Brutus stands as the
  hummer comes in; 70 he is over its bonnet; 73 to 77 he tumbles out ahead of it (the camera's left), a ragdoll; the same recipe twice and against
  an earlier run of it, 105 frames, 0 differ. The log shows "ragdoll shove refused: ... the root goes 14.42 m/s" (the game's own rule).
* **Killed at a lower speed** (`BF_TEST_NPC="0.5,brutus,enemy,frozen,21.0,-10.5"`, the driving camera, 80 frames): 9.72 m/s, 110.9
  NORMAL, 105.0 -> 0.0, "thrown at [-2.69, 1.88, 8.54]"; frames 46 to 62: the body is over the bonnet, then tumbles ahead of
  the hummer and to its right and lies on the grass in front of it.
* **A slow kill's throw** (the review: the first build flew a 3.7 m/s kill 14.4 m, farther than a 7.7 m/s one's 8.7 and a 12 m/s one's 10;
  the hummer from (20.2, -23) at full throttle or 0.3, a frozen Brutus with 20 hit points (`BF_TEST_NPC_HP=0.6,all,20`) at z -17.2, -15.0 and
  -4.0, `BF_RAGDOLL_LOG=1`, 90 frames): the hits are at 3.73, 7.75 and 11.97 m/s (20.9, 81.2 and 144.5 NORMAL) and the ragdoll's root travels
  **3.3, 8.7 and 10.0 m** (the first build's: 14.4, 8.7, 10.0). The slow one is given the hit's 3.0 N s on its root ("ragdoll shove: magnitude 41.9
  ... factor 0.0 ...: 0.0 N s on every body, 3.0 N s on the part struck") and the up-kick's 16.2 on every body, a launch of the hull's 0.85 and the
  rest; the other two have both shoves refused ("the root goes 11.62 m/s" and "17.35 m/s": the game's own rule, a root over 10 m/s refuses a shove), so
  their throws are the launch's alone, and the farther a body is hit the farther it flies. The same on the final build, on main with #649:
  the same 3.3, 8.7 and 10.0 m. Three more points at full throttle (Brutus at z -18.5, -17.2 and -16.2; the build before the merge): kills at
  4.58, 6.11 and 6.83 m/s throw 3.9, 5.7 and 5.6 m; the first two get the hit's shove (4.9 and 8.2 N s on the root) and the up-kick, the third has both
  refused (the root goes 10.37 m/s), so the length is flat from about 6 to 7 m/s ("Found").
* **A crash that kills the hummer with the player in it** (the review's blocking one;
  `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0
  BF_TEST_VEHICLE_DAMAGE=0.5,85,0 BF_VEHICLE_LOG=1 BF_COMBAT_LOG=1`, 120 frames: the hummer is left with 15 of its 100 hit points and runs into
  the concrete pipe's end at 8.14 m/s, a knock that costs 18.8): the first build (before #649) logged the knock at 5.53 ("hit points 15.0 -> 0.0"),
  the ride ended at 5.60 ("the hummer was destroyed") and the player walked out with 113.3 of 115 (the blast's tick), **no throw-out line**:
  #559's rider handling never ran. This build, on main with #649 (5682563), charges the knock at 5.60, `control` ends the ride in the same
  frame, and the wreck's system puts the player out: "the player leaves fv_hummer_0 ... the hummer was destroyed ... health 115.0 of 115.0",
  "fv_hummer_0 is wrecked", "(object 131) is destroyed: its blast (h_e0cb343b: 25 EXPLOSION a second for 1 s to 8 m) starts at [88.01, 19.41,
  -54.31], with the player in it", "the player is put out of fv_hummer_0: health 115.0 of 115.0, spared its blast" (#649: no hurt of the wreck's,
  and the hummer's own blast spares him), and **no blast tick and no hurt line after it**: not one "area ... tex takes" to the blast's end at 6.60
  (`BF_COMBAT_LOG`), so the rider is put out at full health. The swap for the wreck's model is at 5.67, the frame after the blast as for the
  test hook's. Frames 82 to 118 (`crashkill_h`): the hummer with its bar nearly empty and the "to get out" prompt at 82, the fireball at the bonnet
  from 84 to 90, then the wreck with its door open and the player standing out of it, his health bars full in every one.
* **A fast hit by the bumper's corner at 15 fps** (the review; the kill's run at full throttle, a frozen Brutus with 105 hit points at x 21.7, 1.5 m
  off the hummer's line and 0.2 m inside its flank, `BF_TEST_FREECAM="0.3,21.2,29.0,7.2,0,-89"`, 78 frames; the hull covers 0.97 m a frame, so a
  body there is first met with the nose past its middle): at z 8.8 and 9.0 both builds hit it at 14.55 m/s (183 NORMAL, dead, thrown); at **z 9.2
  the first build logged nothing** (the nearest face of the ball's place in the hull was the flank, at no closing speed, and Brutus stood by as
  the hummer passed, frames 70 to 76), and **this build hits it at 14.60 m/s** (184.0 NORMAL, dead, "thrown at [-3.96, 2.02, 12.82]", frame 72 on:
  the blood, the figure gone from beside the hull).
* **A follower running into a hummer that stands** (the review): **not staged in the game.** A squad mate or an NPC set to follow steered round the
  hull, stood still inside its leash, or (put inside it) stood on the roof, and the player's own run into a parked hull made no contact within its
  reach; the case is the unit tests `a_character_running_into_a_hull_that_stands_is_not_hit` (a body running at 6 m/s at a stopped hull from the
  front, the side and from inside the box: closing speed under `NUDGE_SPEED`; at a hull creeping at 1 m/s the blow is the hull's 1 m/s, not 7) and
  `the_hull_closes_on_a_body_along_the_way_out` (the closing speed is the hull's less only the body's part that takes it away). The first build
  subtracted the body's velocity whole, so a character running toward a hull that stands was struck by its own run.
* **The translucent survivor** (the tester's hurt1: the hurt survivor is translucent in frames 48 to 53, 1.0 to 1.3 s after the hit, on the
  driving camera): the follow camera's **depth fade**, not this module. It is `camera::body_alpha` (play_camera.rs; FUN_00116340: a character
  nearer the camera than the one the camera follows is drawn at the ratio of their depths), and this module never touches a material or an
  alpha. The check: the hurt1 run with Brutus not hit at all (`BF_TEST_NPC="0.5,brutus,enemy,frozen,23.1,-17.2"`, 2.9 m off the hummer's
  line; the hummer at full throttle from (20.2, -23), 70 frames; no run-in or push line) is translucent at frame 48 in the same way as the
  hurt one, and its 70 pictures are main's build's (2cc5404) to the pixel (`capture_diff.py frames`: 0 differ).
* **A friend in the path** (the kill's run with the throttle full throughout, `BF_TEST_NPC="0.5,hawk,friend,frozen,23.0,9.0"`, `BF_TEST_FREECAM="0.3,29.5,19.8,12.0,90,-10"`, 80 frames): "hit hawk (NPC 1) for
  128.8 -> 0.0 hp", "184.0 NORMAL, 128.8 after every factor, health 65.0 -> 0.0 of 65.0": the own-side x0.7 share, by the player. The
  same run twice, 80 frames, 0 differ. (An enemy takes the 184.0 whole, above.)
* **A crate broken** (`BF_TEST_PLACE="0.2,supply crate,21.0,-12.0,0" BF_VEHICLE_LOG=1 BF_SCENERY_LOG=1`, 66 frames; the driving camera): "runs into
  breakable 610 (h_09a6856d) at 8.54 m/s: 93.1 NORMAL at [20.87, 17.61, -13.40], the player's (tex)" at 2.87, the crate's 25 hit
  points to 0, "breaks; debris over 0.00 s", the two debris entries spawned at 2.93 and 3.00, "gone" at 3.07. Frames 40 to 44: the
  crate stands past the bonnet and is gone; 45 to 56: pieces of wood fly round the hummer and a puff of dust; the hummer's health
  bar is untouched. Twice, 66 frames, 0 differ.
* **A barrel and a rack** (the same run with `radiation barrel` and `missile rack`; `BF_COMBAT_LOG=1`; the final build's logs, on main
  with #649): the barrel (h_e04e5a0e, 1 hit point) is rammed at 8.77 m/s (96.6) and breaks; its gas cloud (h_1aee9c6b, 3 m, BIOREACTIVE)
  hurts what it did when the barrel was shot: the level's breakable 378 to 0 hit points over 0.5 s, the hummer none (its BIOREACTIVE
  factor is 0, so the area passes it by), and **the parked body none (#649)**. (Since 2027-01-01 the cloud takes off the driver in his seat what it
  takes off a rider, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt).) He is in the cloud: the same run on the build before
  #649's merge logged "area h_1aee9c6b at 2.51 m: tex takes 5.33 -> 109.7 / 115" at 3.40 and "at 2.72 m: ... -> 104.3 / 115" at 3.47 (10.7 hit
  points in two ticks), and this one logs no line for him and his health stays 115.0. The rack (h_fbdcd828, 1 hit point) is rammed at
  8.54 m/s (93.2) and its blast (h_e7d56d93, EXPLOSION) lands on the hummer at 3.00 and 3.07: "breakable 82 (h_e48c8f5d) takes 6.67 x
  10 (type 10) from tex -> 33.33 hp", "takes 13.33 x 10 ... -> 0.00 hp", "fv_hummer_0 is wrecked", the hummer's own blast starts with the
  player in it, and he is **put out alive at 3.07 with 115.0 of 115, sparing the hummer's blast** ("the player is put out of fv_hummer_0 ...
  spared its blast"); **the rack's own blast still catches him once he is out** (the PO's call in #649: only the hummer's own blast spares
  him): "area h_e7d56d93 at 3.37 m: tex takes 13.33" six times, 3.13 to 3.47, 115.0 -> 35.0 of 115, and no tick of the hummer's. (Before #649,
  #559's death: the player thrown out at 3.07 with 80 of 115 and the two blasts taking him to 0 by 3.47.) Frames of the rack run: 40 the rack
  ahead of the hummer, 44 and 46 the fireball at its bonnet (the hummer's bar falls) and the player standing out beside it, 48 the red hurt
  flash, 50 to 64 his health bar falls from full to about a third (35 of 115), 64 to 89 the wreck with its door open and the player standing
  by it, hurt, alive.
* **The garage's barrels** (the level's h_14543a3b, 1 hit point each: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,46,-27.5,180
  BF_TEST_GOTO=40,-30,40,-30 BF_TEST_DRIVE="1.5,0.5,0" BF_TEST_RSTICK="1.0,-1,0,0.9"`, 90 frames): breakables 73 and 72 are rammed at
  5.26 and 5.47 m/s (43.9 and 47.1) and break at 2.80 and 2.87; their blasts (h_02b37a16) take the hummer from 100 to 0 within 0.07 s (EXPLOSION
  x10: 26.7, 53.3 and the last 20 off), it is wrecked at 3.07 and its own blast sets off barrel 71 at 3.13. At a crawl (`BF_TEST_MOVE_OBJECT=...,48.5,-27.5,180`, `BF_TEST_DRIVE="1.5,0.12,0"`, 150 frames) it stops against them at 1.31 m/s with
  no run-in line and no cost, and they stand.
* **A slow crate has no collision** (`BF_TEST_PLACE="0.2,supply crate,21.0,-12.0,0"`, `BF_TEST_DRIVE="1.5,0.12,0"`, 120 frames): the hummer
  rolls through the crate's place at 1.85 m/s, no run-in line (under 3 m/s: an object the test map's tool put down has no collision).
* **A wall** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20`, full throttle, 110 frames): the hummer runs at
  10.2 m/s into the end of the concrete pipe (its nose at z -57.1) and stops (10.20 to 2.88 m/s in a frame, 0.29 at 5.80): "object 131 (a hummer)
  is knocked at 8.14 m/s at [86.32, 19.50, -57.11] (material 3): 18.8 NORMAL, hit points 100.0 -> 81.2" at 5.53, "breakable 82 takes
  18.81 x 1 (type 0) from nobody -> 81.19 hp"; frames 83 to 109: the hummer's health bar loses about a fifth. The garage's partition at 5.0
  m/s (`BF_TEST_GOTO=47.2,-27.8,52,-28 BF_TEST_VEHICLE_ENTER=3.0 BF_TEST_DRIVE="5.5,-1,0;8.5,0,0;9.5,1,-1"`, 195 frames) costs nothing, and
  that run's frames and hummer lines are main's to the pixel.
* **Another map, and cargo** (mp8's `fv_hummer_2` down its ramp, `BF_MAP=mp8 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2 BF_TEST_DRIVE="1.5,1,0" BF_VEHICLE_LOG=1`, 150 frames): two of the level's crates beside the ramp
  (h_fa4dff79, breakables 258 and 254) are rammed at 7.12 and 9.67 m/s (71.8 and 110.1) at 3.33 and 3.60 and break, their pieces flying round
  the hummer in frames 52 to 70; its knocks at the wall at the ramp's foot cost 7.5 (6.25 m/s, 3.67) and 40.3 (11.72 m/s, 4.40), 100 -> 92.5 ->
  52.2, the hummer's bar shortening in frames 66 to 80; the fuel can in its own bed (h_e995bc09) isn't touched. sdm_m03's hummer with a barrel in
  its bed (`BF_MAP=sdm_m03 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0`, 120 frames): 0 differ from
  main's build, the barrel is not rammed.
* **No change where there is no impact**, against main's build (5682563, with #649, the horn and the expressions merged: its `bf_play` built from
  main in the same slot), `capture_diff.py frames`, the eleven recipes: e34
  standing (`BF_TEST_GOTO=-31.86,14.77,-31.86,14.77 BF_TEST_GO_AT=100`, 75 pictures) and running (`BF_TEST_GOTO=-31.86,14.77,-20,10`, 75), the
  tutorial (`BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_TEST_HEALTH=5000`, 90), sdm_e10's ride with the throttle and the brake and
  nothing in the way (`BF_TEST_DRIVE="1.5,1,0;3.0,0,1"`, 60), a kill on foot (`BF_TEST_GOTO=14,-26,14,-30 BF_TEST_GO_AT=100
  BF_TEST_NPC="0.3,brutus,enemy,dummy,14,-29" BF_TEST_FIRE=hip`, 100: Brutus 105 -> 0 hit points and his ragdoll), breakable scenery shot
  on foot (the barrel and the rack put down by `BF_TEST_PLACE`, 100: the rifle's hits on the level's breakable 86 and its hit points), a walk
  past the parked hummer (`BF_TEST_GOTO=47.2,-27.8,58,-28.5 BF_DOOR_LOG=1`, 120), a ride in and out without driving (`BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_VEHICLE_LEAVE=3.0`, 75), a hummer killed by `BF_TEST_VEHICLE_DAMAGE=2.0,100,10` while ridden (120), the garage's reverse
  (195) and sdm_m03's hummer with its barrel (above, 120): 0 differ in each. Two first runs of main's build were off and did not repeat: the e34
  standing one's first 44 pictures were 1 by 1 pixels (a window with no size yet) and the hummer-killed one had one dark pixel in frame 93 off by
  3 levels; run again, the standing pair is 0 differ, and of the hummer-killed recipe's four runs (two of each build) all pairs are 0 differ
  but the ones with that first main run.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on sdm_e10 for main's 5682563 and this build (sorted by schedule: the dump lists the schedules in a
  different order each run): 694 lines for each outside `VehicleUpdate`, the same in order; `VehicleUpdate` goes from 10 entries to 13: `crash`,
  `control`, `ram`, `prepare`, `drive`, `pose_wheels`, the sync point, `run_over`, `wreck`, `place_view`, the HUD's update, the hum and the horn's
  (the last is main's #645, in both).
* **Tests and build**: `cargo build --bins` with no warnings, on the branch with main's 5682563 merged in; `cargo test`: the library 173
  passed (2 ignored; arena.rs's `a_breakables_box_is_its_collisions` is new), `bf_play` 1093 passed (1 ignored), 12 of them this module's
  (`the_damage_grows_with_the_speed`, `a_crash_costs_what_its_hardest_knock_does`, `a_ball_meets_the_box_by_its_nearest_face`,
  `the_box_turns_with_the_hummer`, `a_character_is_met_at_the_hulls_sides`, `the_hull_closes_on_a_body_along_the_way_out`,
  `a_character_running_into_a_hull_that_stands_is_not_hit`, `a_ball_deep_in_the_box_goes_out_by_the_face_the_hull_came_in_by`,
  `a_body_is_set_down_clear_of_the_hull`, `a_turned_box_meets_a_world_box_by_its_own_shape`, `a_hull_meets_a_barrel_along_its_move`,
  `an_objects_box_is_placed`); three are the review round's: `a_crash_costs_what_its_hardest_knock_does` (the difference charge),
  `a_character_running_into_a_hull_that_stands_is_not_hit` and `a_ball_deep_in_the_box_goes_out_by_the_face_the_hull_came_in_by` (the entry face).

#### Guessed, not done, found

* **Guessed** (every one is invented, above): every threshold and amount (`NUDGE_SPEED`, `HURT_SPEED`, `RAM_BASE`, `RAM_PER_SPEED`,
  `CRASH_SPEED`, `CRASH_PER_SPEED`, the half-second and one-second gaps), the damage type (NORMAL, as the one impact the game has deals),
  the own-side share applying to a driver's hit, the three balls a body is taken as, the throw's three numbers (tuned on runs of the
  14.6 m/s kill, and checked on a 9.7 m/s one), `RAM_PUSH` (a hundredth of a weapon's push on the root: tuned so that a 3.7 m/s kill is thrown
  3 m and not 14, nothing measured), `ENTRY_SPEED` (the closing speed a face needs to count as the one a body was run over through) and the
  shove's 3 m/s.
* **Not done**: knock-down or a stagger for a survivor (the game has none for the squad either, #471: it is set down beside the
  hull and goes on), the AI getting out of the way or shooting at the hummer (Vehicles 6, done: #558, [below](#vehicles-6-the-ai-and-a-driven-hummer-558)), two hummers hitting each other (a hummer
  isn't rammed by another and the hull doesn't test the other's), the squad riding along (Vehicles 9, done: #561, [below](#vehicles-9-squad-mates-ride-along-561); a rider is run over by no hummer), turrets (a turret isn't
  rammed: its take-over, AI and wreck are its own tickets), objects that move (a hummer's cargo, one the map editor or a hook has
  moved: the box taken at the start of the map would be where they were, so `ram` leaves out any `Arena::breakable_place` knows, and it
  isn't rammed), **a wall between the hull and an object** (the ram's sweep is the hull's box along the frame's intended move, taken before
  the drive: an object right behind a thin wall that holds the hummer back that frame is rammed through it, at the speed the hummer had;
  a ray from the hull to the object would do, and is not done), **a glancing hit by the bumper's corner on a body whose middle is outside
  the flank** (under its radius, 0.4 m: the entry-face rule covers a ball whose middle is inside the box; one outside it is met by the nearest
  point of the box, the flank when the nose has passed its middle in the frame, at no closing speed, so such a body is hit or not by where
  the frame boundaries fall: a sweep of the box along the frame's move, as `ram` does for objects, would take the contact at the nose's
  first touch), **the entry-face rule's assumption** (`Frame::touch`: a ball whose middle is inside the box is taken to have been run over
  just now, and is put out by the face the hull moves at it through, the leading one; that holds for a body the hull came onto in this frame,
  not for one that is inside the box without having been run over: a character in the hummer's bed or on its bonnet, or one a failed
  `set_feet` search left inside ("no clear spot: left"). Once the hull moves, such a body is taken out by the leading face and hit (once a
  second, `HIT_GAP`) or pushed as if it had been run over. **The cheap guard, not added:** accept the entry face only if the ball entered
  within this frame, that is if its entry time, `(its depth under the face's plane + r) / that speed`, is no more than the frame's step; a
  ball that has been inside longer was not run over now and is left alone) and a hummer's slowing by what it hits.
* **Found**: (1) a hull's own collision carries a body that stands within about half a metre of its flank along with the hull, at its
  speed, for the hull's length and more (main's behaviour, 2cc5404 too, not this ticket's: the tester's push3; its cause is **not traced**, the
  characters' collision in play.rs and `Arena::move_body`, which has no friction, being where to look), so a body pushed aside to within
  that reach is not left behind. A push aside that set the body 0.9 m off the flank instead of a tenth or two would leave it; that is a
  number of this ticket's own and is not changed here. (2) The throw's length is flat from about 6 to 7 m/s: kills at 3.7, 4.6, 6.1,
  6.8, 7.8 and 12.0 m/s fly 3.3, 3.9, 5.7, 5.6, 8.7 and 10.0 m, because the game's ragdoll refuses a shove while its root goes over 10 m/s
  (at 6.8 m/s and over the hit's shove and the up-kick are both refused: the launch alone). (3) The follow camera fades a character that is
  nearer to it than the one it follows (`camera::body_alpha`, FUN_00116340: main's, the translucent survivor above). (4) What the first
  build found here, that a barrel's gas and a rack's blast hurt the parked body of a ride (5.3 a tick; a rack beside a hummer killed the
  player in it with the hummer's own blast), was settled by #649: the parked body takes none of it (until 2027-01-01, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt)), the hummer's own blast spares him once out,
  and a rack's own blast still catches him (above). (5) A full-throttle hummer overruns a corpse it threw about a second later (the throw is
  tuned to leave it clear of the hull for that long; the dead aren't hit again). (6) An object the test map's tool puts down has no
  collision for the hummer or a character (not this ticket's). (7) A kill's launch is by the hull's velocity at the touch, which for a
  hummer turning is more than its speed at its middle.

### Vehicles 6: the AI and a driven hummer (#558)

**The game has no drivable hummer and no AI rule about one, so every rule here is the demo's own; what it is built from is the
game's machinery for characters, used as it is.** Enemies see the driver of the player's hummer in his seat and shoot at him
there (past the hummer's hull since 2027-01-01, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt); its hit points took the shots until then, #649); hostile brains hear its engine; whoever is
in its path when it comes on fast dives out of it, and a friend in its way steps aside first. The design calls the ticket left
open are under "What is the demo's own", each the simplest that reuses what was there.

`src/bin/play_vehicle_ai.rs` is all of it (`plugin`: one system, `watch`, in the ride's schedule `VehicleUpdate`, and its start over,
`leave_map`, on `OnExit(Playing)`). It reaches the rest through small edits: `play.rs` (the module and its plugin; `sight_list` sees
the driver at his seat; the AI's shots don't meet the parked body; `squad_ai` runs to a step aside's spot over the follow),
`play_follow.rs` (`Lead::of`: the attack goals' list of characters has the driver's head and hips at his seat), `play_brain.rs`
(`world_clear` under `line_of_sight` and `corridor`: a ray to the seat passes the hummer), `arena.rs` (`Arena::ray_shot_past`),
`play_hearing.rs` (a noise's own point, `Noise::at`, and `engine`), `play_bolts.rs` (`units_met`) and `play_missile.rs` (the
launch's and the flight's lists of bodies), which passed the parked body (and since 2027-01-01 meet him in his seat), `play_vehicle_camera.rs` (`own_objects` shared),
`play_vehicle_impacts.rs` (`run_over` named for the order; `NUDGE_SPEED` and `HURT_SPEED` shared), `play_vary.rs` (`LINE_MORE`
shared) and `play_vehicles.rs` (PARKED's notes). Read from default.xbe (rows in the
[code map](../code-map/README.md): ai.md's `FUN_0004cfd0`, `FUN_0001aeb0`, `FUN_0004d230`, `FUN_00043f00` and `0x40af0`,
other.md's `FUN_000df0a0`, damage-and-combat.md's `FUN_002232d0`) and from `todo/vehicles-research/leads.md` (§2.7: no contact
kind for a vehicle, and no goal drives, follows or avoids one). No footage was recorded: there is nothing of it in the game to film.

#### What the real game does

Nothing of this. The hummer (`fv_hummer`, h_f624d98a) is a placed object that no code moves, and the AI has no rule about a vehicle:
a brain's contact map holds characters (kind 1), the live grenades (kind 4, the class-0x18 objects), turrets (kind 5) and the target
pick's entries (kind 6) (FUN_00039880's callers: [brain/sight-and-contacts.md](../brain/sight-and-contacts.md), "Turret contacts,
kind 5"). What the demo borrows is the game's, unchanged:

* the pair table's ray between two characters has the objects of both its ends on its exclusion list (FUN_0004cfd0), which the
  world's ray query skips (FUN_000df0a0): a character's own body never hides it from the other;
* the movement noise: a moving character posts EVT_SOUND_QUIET_UNIDENTIFIED (52) every 0.5 s (FUN_0001aeb0), and the hearing rule
  (FUN_0004d230) takes it to the hostile listeners within its radius x 50 / their hearing, which turn to it (GOAL_INVESTIGATE_GUARD:
  [brain/hearing.md](../brain/hearing.md));
* the AI's one "get away from this": a live grenade within 10 m (7 m for one's own or a friend's) with a clear line posts
  EVT_GRENADE_NEAR (8) (FUN_00043f00), whose personality entry draws GOAL_DIVE (0x40af0: a dive toward a clear direction by the
  feelers, which sets the STUN, KNOCKDOWN, DODGE and DIVE cooldowns to 7 s);
* a hit on an object goes down its take-damage (FUN_002232d0) by the object type's factor for the damage type: the hummer's 100 hit
  points and its factors (EXPLOSION x10, SONIC x5, BLADED x0.25, BIOREACTIVE, GAS and PSYCHIC 0, the rest 1: Vehicles 7).

#### What is the demo's own

* **The driver is the contact, not a contact kind of its own** (the ticket's two choices). The body parked in the ride (play_vehicles.rs
  `parks`: beside the hummer since #554, where nobody sees it) is seen at the driver's seat inside the hummer (`seat_of`) and is a
  target there (play.rs `sight_list`): `SEAT_SIDE` 0.5 m from the hull's middle line on the driver's side (the model's -x,
  play_vehicles.rs `Side::Driver`, itself a guess), `SEAT_BACK` 0.3 m behind the doors' centre along it (`Vehicle::door_z`), hips
  1.15 m (`SEAT_HIPS`), head 1.8 m (`SEAT_HEAD`) and feet 0.725 m (`SEAT_FLOOR`) over the model's origin: on the seat the cab has
  since [#984](#vehicles-the-hummers-cab-984) (until then half the way to the hull's side, 0.86 m, at the doors' centre, over a bare
  floor); invented, the game's model having no seat. The attack
  goals' list of characters (play_follow.rs `Lead::of`, which the cover's flank test and ATTACK_VARY's line read) has his head and
  hips at the seat too. Every rule about a kind-1 contact works on him unchanged, keyed by his `Who`: the scan, the identification,
  the sight ray, the muzzle corridor, the attack check, the target pick, the squad's broadcast, the forgetting. What isn't the seat's
  is the parked body's: **the identification reads the parked body's stealth** (`Seen::stealth`, `brain::stealth`: the type's, the
  posture's and the flag of the world point under the body, beside the hummer), the visibility is the body's (`skills::visibility`),
  and the goals walk to and measure from the body's place (`Lead::at`). A kind
  of its own for the hummer, as #540's turrets are kind 5 (play_turret_contacts.rs), would have needed a second copy of the scan, the
  pick and the attack goals. When he gets out, PARKED is cleared at once (play_vehicles.rs `leave`) and so is the seat, and the same
  contact goes on with the body where it stands. A rider of #561, whom the product owner has ruled isn't safe from fire, is a
  seat of its own, seen in the same way (`Seats`, since Vehicles 9: [below](#vehicles-9-squad-mates-ride-along-561)).
* **The rays to him pass the hummer** (`passes`, `clear_past`; play_brain.rs `world_clear` under `line_of_sight` and `corridor`): a
  ray is one to him when an end is within 0.1 m (`SEAT_END`, invented) of the seat's head or hips, where the sight ray, the muzzle's
  corridors and the cover's flank test end and ATTACK_VARY's line ends 0.05 m past the hips (play_vary.rs `LINE_MORE`); such a ray
  leaves out the hummer and its cargo (play_vehicle_camera.rs `own_objects`, what the ride's camera leaves out), as the game's pair
  ray leaves out the objects of its ends; `Arena::ray_shot_past` is `ray_shot`'s filter with the blockers out, as `roller::clear` has
  it, less those objects. The AI sees him through the hummer, as through its windows. **Any other ray meets the hummer as it always
  has**, an end of it inside the hull's box or not: the corridor from a muzzle inside the box (over the bonnet, against a door, where
  the collision lies inside the box: a round at the passenger's door met it 0.36 m in from the box's side) to someone across the
  hummer meets it. The first build took any end inside the box, and 0.05 m round it, for the driver's, which let such a ray through
  the hummer (the review of #558 found it).
* **The shots at him pass the hummer too** (`shot_passes`, an instant ray's and a bolt's), since 2027-01-01 ([below](#vehicles-whoever-is-at-the-controls-can-be-hurt)) as those at a
  rider have since #561: an AI aims at the contact's hips, and the shot meets his body in its seat. (Until then the ticket's simple rule held: the
  hull shielded him and took the hit, and the driver nothing, #649.) Any other shot meets the hull first; the hit is a breakable object's, as a shot at a
  barrel's (play_scenery.rs `hit_scenery`: the roll x the shooter's factors x the falloff, then the hummer's factor for the damage
  type). Nothing meets the parked body on its way: it is in the hummer.
* **The engine is heard** (`watch`, play_hearing.rs `engine`). While the ride's hummer moves at 0.3 m/s or more (`ENGINE_MOVING`: Vehicles
  5's `NUDGE_SPEED`, the creep, invented), the driver posts the movement noise's event, EVT_SOUND_QUIET_UNIDENTIFIED (52), every 0.5 s
  (`ENGINE_EVERY`: FUN_0001aeb0's timer, counted down while it moves and started at the ride's first frame), from the seat (`Noise::at`:
  the body is parked beside the hummer), at 15 + 3 x the speed metres (`ENGINE_BASE`, `ENGINE_PER_SPEED`, invented: 15 at a crawl, a
  dash's footstep, the loudest movement noise the game has; 60 at the top speed of 15 m/s, a rifle's round, the Saryl-45's
  `noise-factor`). The hearing rule delivers it as any other: the hostile brains within the radius x 50 / their hearing, which turn
  to it. **Not from a hummer that has flooded** (`engine_runs`: play_vehicle_liquid.rs `flooded`, #650, below): its engine is dead
  for good, so one coasting or sinking in deep liquid is heard no more than one standing, and its timer stands. The horn isn't heard
  (#645: a ticket of its own).
* **Out of its way** (`watch`, `threat`, `reacts`), modelled on EVT_GRENADE_NEAR -> GOAL_DIVE. Each frame, for each hummer awake and
  whole (`Car::whole`) and each AI character that reacts (not the controlled one, the dead, those out of the world, the parked body,
  a test map dummy or a frozen character, nor one held by a script, a scripted walk or a test hook), its way through the hull's frame
  at the hull's velocity and turn now (`Car::velocity_at`) against the hull's box grown by a body's radius (0.4 m) and 0.3 m
  (`PATH_SLACK`) across the ground (`Threat`): when it comes in (the hull is due), how fast the hull comes on there, and the way out,
  across the path's middle line on the body's own side (within 0.1 m of the line, `ON_LINE`, away from the way the turn sweeps the
  hull's part there, or to the path's right with no turn):
  * **the dive**, enemy or friend: the hull due within 1.0 s (`DIVE_AHEAD`, fitted to the dive: Tex's grenade dive, `BF_TEST_DIVE=1.5`
    on sdm_e10, moves him 0.06 m in its first 0.13 s, 2.1 m by 0.47 s, half the hull's width and a body's radius, and 5.7 m in all, so
    one asked a second ahead is clear of a hummer that keeps its speed with about half a second to spare) at 3 m/s or more
    (`DIVE_SPEED`, the speed from which a run-in hurts, Vehicles 5's `HURT_SPEED`): `Player::dive_from`, the grenade's dive (GOAL_DIVE's
    start in play.rs `step_player`, whose DODGE cooldown play_squad_hit.rs `dived` sets), toward the way out if the feelers find it
    clear, as GOAL_DIVE's start tests each way it tries (`dive_way`: play_avoid.rs `forced_blocked`, the three feeler rays from 0.5 m
    behind the body forced to 6.5 m, `DIVE_FEEL`, so to past where the dive puts it down: the game casts FUN_00018c40 on each try at
    0x40d97 with the length holder+0x320 + 3.0, the holder's +0x320 being the brain's +0x360, and with none of its three tries clear
    doesn't dive). **The 6.5 m is that field's default**, 3.5 from the brain's constructor, for every character. The game also sets
    it per motion set, with the quick goal h_fd0d3492 that the motion sets' personalities give in their EVT_BASE entry (ms_tex 5.75,
    ms_flint 5, ms_hawk 4.25, ms_brutus 6.25, ms_mutant and ms_militia 5, ms_follower 7.5, ms_lf 7.4: code-map/ai.md
    `FUN_0003a4a0`), which would make Tex's feelers 8.75 m, Flint's 8, Hawk's 7.25 and Brutus's 9.25 (ms_tex's 5.75 is about Tex's
    5.7 m dive). How a brain comes to run its motion set's entry isn't traced, so those aren't applied (Not done, below). Walled
    within the feelers' length, a body in the hull's sweep dives across the path if the feelers find
    that way clear, and none dives otherwise: one only in the path's slack is missed by the hull where it stands, and crossing would
    put it in front of it. The first build tested one point 2.5 m out (`Arena::clear`), so a wall between the body and that point
    didn't count: the tester's Brutus 1 m from the concrete strip's wall dived into it. Round 1 forced the feelers to 3 m, the
    holder's +0x320 not yet traced, which left a wall 3 to 6 m off the way out unfelt. Not asked again while it dives. The step only
    starts the dive from a stand or a kneel: a friend asked while it gets up from a kneel, dodges or is in the air keeps its step
    aside going (below) and runs on to its spot until the dive is under way;
  * **the step aside**, a friend of the player's side: the hull due within 2.5 s (`STEP_AHEAD`) at 0.3 m/s or more (`STEP_SPEED`,
    Vehicles 5's `NUDGE_SPEED`): a run (play.rs `squad_ai`, over the follow: `aside`) to a spot 1 m (`STEP_CLEAR`) beyond the hull's
    sweep on its own side if that has room; else on the far side if that has room and the friend's start and its run across at 4.06
    m/s (`CROSS_SPEED`: Flint's run, the slowest of the squad's four, Tex 4.80, Brutus 4.54, Hawk 5.02) are done before the hull is
    due; else no step (a dive, if it comes on fast). The start (`start_time`) is `CROSS_START` and before it the rest of what the run
    waits for, as `step_player` plays it: a kneel's getting up (its stance's crouch2stand, whole from a kneel, its time left while it
    gets up: Hawk's in the squad recipe was about 0.9 s), a dodge's or a jump's time left. **Once the far side is taken it is kept**
    (`step_spot`: a friend whose last spot lies against its way out is crossing; its far side is tried first and asked no time again),
    until it is over the path's middle line, where that side is its own: the first build asked the time every frame, so a friend
    slower to get going than the check had it could be left in the middle of the path. The spot is held once the hull no longer comes
    at it, and while a dive is asked that hasn't started, until the friend is within 0.3 m of it (the lane step's `LANE_STOP`), is in
    its dive or stops reacting, for 2.5 s at most: without the hold a friend stopped on the edge of the path's slack, a body's radius
    off the flank. The follow is what takes the spot: a squad member in FOLLOW or WINGMAN (play_orders.rs `think`), a test map NPC that
    follows, a level character whose brain follows (play_brain.rs); one in GUARD or MOVE_OUT, or an NPC that fights without following,
    only dives. **Enemies only dive**: their goals walk them (play_goals.rs), which this doesn't drive.

  Whatever doesn't get out of the way is hit as before (Vehicles 5). The game's GOAL_DIVE also sets a DIVE cooldown of 7 s (0x40af0),
  which the demo's dive has never kept (the grenade's either): a body still in the way when its dive ends dives again.

#### Where it runs

One system, `watch`, in the ride's schedule (`VehicleUpdate`) after the impacts' `run_over` and before the view's `place_view`: the
hummers are where this frame's drive has put them. What it decides is read in the next frame's `Update` (the seat by the sight list,
the dive by the step, the step aside by the follow, the noise by the hearing's delivery at the end of `update_player`), when the
hummers are still where it saw them. It keeps the seats and the steps aside in statics (`SEATS`, the driver's and since #561 the riders'; `ASIDE`), as play_vehicles.rs keeps
PARKED, so that the `Update` chain reads them with no resource of this module's and no system added to `Update`. A map's end
(`OnExit(Playing)`, where play.rs `end_play` runs) clears them and starts the module's resource over (`leave_map`, a system of its
own as the horn's is): the first build cleared the statics alone, so the next map's first frame held the last map's steps aside
again, kept its ride's objects and engine timer, and logged the end of a ride it never had. `BF_SCHEDULE_DUMP=1` on sdm_e10 against
main's 6c1cf45 (#650 in): every schedule's systems in the same order but `VehicleUpdate`'s, which gains `vehicle_ai::watch` at 8,
after `run_over` (7), with `vehicle_wreck::wreck`, `place_view`, `vehicle_sound::hum`, the HUD's `update`, `vehicle_horn::sound`
and #650's `vehicle_liquid::flood` one later each (9 to 14): `watch` before the view, `flood` after the view, the hum and the
horn, as each is pinned; `Update`'s 318 lines in the same order. (The dump lists the schedules built by the first frame's end, so
not `OnExit(Playing)`, which gains `leave_map`.) The one ordering edit is `watch`'s own `.after(run_over).before(place_view)`
(`run_over` made `pub(super)` for it). `watch` runs before `flood` in a frame, so the engine noise stops from the frame after a
hummer floods, as its sound does.

#### Test hooks

None of its own: an enemy or a friend in the way (`BF_TEST_NPC=<s>,<type>,<enemy|friend>,fight[+follow],x,z`, `--test`), a match's
bots (`BF_MATCH`), a level character put by a hummer and made blind (`BF_TEST_PUT`, `BF_TEST_VISION`), the hummer put down and driven
(`BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`). `BF_VEHICLE_LOG=1` adds a line for each:

* "t S: the AI sees <who> in <hummer>'s seat: hips at [..], head at [..]; its rays to him pass objects [..] (#558)", and "t S: <who>
  is out of the hummer: the AI sees him where he stands (#558)";
* "t S: <hummer>'s engine at V m/s: EVT_SOUND_QUIET_UNIDENTIFIED at R m from the seat (#558)";
* "t S: <hummer> bears down on <who> at V m/s: due in T s, O m off the path's middle line, C m to go to be clear; asked to dive toward
  [..]" ("..., across the path (its own side walled within 6.5 m by the feelers)", C then the way across; "diving already"; "no dive:
  both sides walled within 6.5 m by the feelers"; "no dive: its own side walled within 6.5 m by the feelers, and it clear of the hull's
  sweep already"), once as it starts;
* "t S: <hummer> comes at <who> at V m/s: due in T s; its spot beside the path [..], where the follow (play.rs squad_ai) runs (#558)"
  ("its spot beside the path [..], across it (no room on its own side), ..." for the far side; or "no spot beside its path to step
  aside to (no room on its side, no time to cross)"), once as it starts.

The rest is in the existing logs: `BF_COMBAT_LOG`'s "  dive: <who> away from [..]" (the dive's start) and the shots,
`BF_SCENERY_LOG`'s "breakable N (h_e48c8f5d) takes A x F (type T) from <who> -> H hp" for each hit on the hummer, `BF_SIGHT_LOG` the
contacts, `BF_HEARING_LOG` and `BF_ALARM_LOG` the noise heard and the goal it draws.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), the frames looked at. On sdm_e10
with `--test` unless said: the hummer `fv_hummer_0` put at (20.2, -23) (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6`: its front
to +z, 5 degrees off), the body parked on its spot (`BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100`), `BF_TEST_VEHICLE_ENTER=1.0`,
`BF_VEHICLE_LOG=1 BF_COMBAT_LOG=1`. The numbers are the first build's (fafeacb) unless said. Each of the 15 recipes up to "Out at
once" was run again beside it on round 1's build, which the final one differs from only in the dive's feelers (6.5 m against 3 m,
the same frames in all eight dives): the same frames in 9 (the first two, the dives at (23.0, -3.0) and (21.5, 6.0) and the frozen
one, both steps aside, the squad, out at once); e16's and five of the dives' differ, as their bullets say.

* **An enemy sees the driver and shoots the hummer** (`BF_TEST_NPC="0.5,brutus,enemy,fight,18,-9" BF_SCENERY_LOG=1 BF_SIGHT_LOG=1
  BF_TEST_FREECAM="0.3,20,34,-16,0,-89"`, 120 frames): "the AI sees tex in fv_hummer_0's seat: hips at [21.09, 18.08, -22.66], head
  at [21.09, 18.73, -22.66]; its rays to him pass objects [131]" at 1.00; Brutus, who had seen nobody while tex stood on foot (0.60:
  "sees no hostile in its gun's reach"), identifies him 15.1 m off and makes him a contact at 1.07, and from 4.00 his rounds land on
  the hummer: "breakable 82 (h_e48c8f5d) takes 6.16 x 0.25 (type 2) from brutus (NPC 1) -> 98.46 hp", BLADED x0.25 by the hummer's
  factor, six hits by 8.53 (4.00, 4.40, 5.07, then 7.73, 8.13, 8.53: his bursts) to 89.90 hit points, the HUD's hummer bar going
  down with them; tex stays at 115 of 115. Frames 60, 66 and 118 (from above): a tracer from Brutus to the hummer and the hit's
  sparks on it. (Put at (32, -14) first, Brutus had the concrete strip's wall at x 24 between him and the hummer and saw nobody, as
  he should.)
* **A match's bots** (`BF_NO_SQUAD=1 BF_MATCH=10,-,1` (since #792 with `BF_BOTS_START=1`: the bots start far from the player otherwise), the hummer put at (-22, 112) facing the bots' start points 1 to 3
  (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,-22,112,-85.4`), the body on (-26, 113), `BF_TEST_VEHICLE_ENTER=0.1`, `BF_SCENERY_LOG=1
  BF_SIGHT_LOG=1`, 120 frames): the bots have seen tex on foot from their start (contacts 13.8 to 19.6 m off at 0.00) and go on with
  him as the driver: Flint's rounds take 24.68 and 26.01 x 1 (BALLISTIC), Hawk's 5.50 to 7.18 x 1, Brutus's 6.13 to 6.64 x 0.25
  (BLADED), 100 to 0 hit points from 1.73 to 5.87 in 15 hits, "destroyed by hawk (NPC 4)"; the player is put out at 115 of 115,
  spared its blast, "tex is out of the hummer: the AI sees him where he stands" in the same frame, and the bots go on shooting him on
  foot ("hawk (NPC 4) shoots tex (11.0 m)").
* **Hearing, and a level character's fight** (e16, its own characters and no `--test`: `BF_MAP=e16 BF_TEST_PUT="10.5,h_e44934fe,147.8,-45"
  BF_TEST_VISION=h_e44934fe,1 BF_TEST_VEHICLE_ENTER=11.0,fv_hummer_0 BF_TEST_DRIVE="11.5,0.15,0" BF_HEARING_LOG=1 BF_ALARM_LOG=1
  BF_SCENERY_LOG=1`, 270 frames, entered after the intro's cutscene, which ends at 10.27): the level character h_e44934fe, put 20 m from
  the hummer and made blind so that it can only hear, hears the engine's second noise, "its hummer's engine at 2.49 m/s (15 + 3 x the
  speed): EVT_SOUND_QUIET_UNIDENTIFIED (52) R 22.47 from (145.8, 13.2, -25.8): heard by h_e44934fe 19.4 m (within 22.5)" at 12.53 (the
  first, 19.8 m at 12.00, reached nobody), draws GOAL_INVESTIGATE_GUARD at 12.60 and turns toward the noise's point in 0.8 s; each later
  noise, every 0.5 s, finds it facing that way already ("refused, it needs no turn"). e16's own h_f54905fc, 7.6 m from the seat, sees
  the driver and fights him (its calls for help, EVT_ALARM_CLOSE_RANGE): its A10 Bioreactive's rounds meet the hummer (their decals lie
  on its hull, "decal ... lies on breakable 739") and leave its hit points at 100 (no hit logged: the hummer's factor for that weapon's
  damage is 0); the engine's noises reach it too and are dropped behind its fight (a one-shot 52 at 9 under its queue's 18, as the
  game's queue does). Since the review its second burst comes at 15.87 instead of 17.47 (9 rounds by 19.2 s, the first build 7, all
  on the hull), after its cover pick at 15.53 (15.60 before): the attack goals' lines to the driver (the cover's flank test,
  ATTACK_VARY's) now end at the seat (`Lead::of`), where the first build's ended at the parked body, 311 m off; frames 233 to 269
  differ, the rest are the same.
* **Dives** (the throttle full from 1.5 s, `BF_TEST_DRIVE="1.5,1,0"`, `BF_TEST_FREECAM="0.3,31,19.5,-4,90,-12"` from the side, 80 to 90
  frames, Brutus 20 m and more ahead, `BF_TEST_NPC="0.5,brutus,enemy,<fight|frozen>,x,z"`): at (21.0, -3.0) "bears down on brutus (NPC 1)
  at 9.02 m/s: due in 0.94 s, 0.92 m off the path's middle line, 1.20 m to go to be clear; asked to dive toward [-1.00, 0.00, 0.09]" at
  2.93 and "dive: brutus away from [22.0, 17.1, -3.1]"; frames 43 to 55: he dives back from the path and the hummer passes between him
  and the camera. At (20.0, -3.0): 1.92 m off, his own side; at (22.0, -3.0): on the line, to the path's right; at (23.0, -3.0): 1.07 m
  off, toward +x; at (21.5, 6.0): 11.08 m/s, 1.50 m off; at (20.9, -12.0): 5.46 m/s, 0.25 m off. None of the six is touched (no hit or
  push line). At (19.0, -3.0), 2.95 m off the line, beyond the grown box: no dive, and the hull passes him. A frozen Brutus at (21.0,
  -3.0) is run over (Vehicles 5): "runs into brutus (NPC 1) at 12.25 m/s ... health 105.0 -> 0.0", thrown. On the final build the
  dives, the no dive and the run-over are the same (with the feelers at 6.5 m or, round 1's, at 3 m: the eight give the same frames
  with either); what differs is Brutus's fight once the hull is past him, as in e16: his attack goals' lines to the driver end at
  the seat (`Lead::of`), where the first build's ended at the parked body, so he turns and fires otherwise and more of his blades
  meet the hull. At (21.0, -3.0) and (20.0, -3.0) one at 6.27 (98.5 of 100 hit points, none on the first build), his aim turned a
  little otherwise from 4.5 s (frames 67 to 79 differ); at (19.0, -3.0), after the seven both builds have from 3.20 to 3.87 (to
  89.7), four from 4.00 to 6.47 (to 82.8), where the first build had one, at 6.73 (88.3); frame 59: his blade's tracer ends on the
  hummer's tail with a hit's flash, none on the first build (frames 57 to 79 differ). At (22.0, -3.0) and (20.9, -12.0) one frame
  each differs, his head turned a little otherwise, the logs the same.
* **A follower steps aside** (a crawl, `BF_TEST_DRIVE="1.5,0.15,0"`, about 2 m/s; `BF_TEST_NPC="0.5,hawk,friend,fight+follow,x,z"`,
  `BF_GAIT_LOG=1`, from above, 165 frames): at (21.5, -12) "comes at hawk (NPC 1) at 2.02 m/s: due in 2.46 s; its spot beside the path
  [24.26, 16.88, -12.34]" at 3.47; she rises from her idle crouch, walks out to x 23.2 by 4.9 s (2.5 m off the path's middle line, out
  of the grown box) and stands while the hull passes her, its flank about 0.4 m off, from 6.5 to 7 s; then she follows on behind it.
  At (20.0, -12): the step at 2.27 to the left, x 16.4 by 3.4 s; the follow then takes her back toward the leader, whose body rides
  beside the hummer, and the hull comes at her again at 4.47 ("due in 1.32 s"): a second step, to x 15.9 to 16.6, where she stands
  2.7 m off its flank as it passes. Neither is pushed or hit.
* **The squad** (`BF_START=10`, the squad's start beside the hummer's tail, `BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_DRIVE="2.5,-0.3,0"`, the
  hummer reversing, `BF_TEST_FREECAM="0.3,19,36,-28,0,-89"`, 100 frames): "comes at brutus at 0.37 m/s: due in 1.89 s; its spot beside
  the path [22.92, 16.88, -27.65]" and "comes at hawk ... due in 0.00 s" at 2.60. Brutus, 1.5 m behind the tail, runs from 2.93 to
  (22.87, -27.55) by 4.0 s and stands there as the hull goes by 1.4 m off his side; Hawk, kneeling 0.4 m behind it, gets up from the
  crouch (to 3.47) and is pushed aside unhurt by the hull meanwhile (six pushes at 0.34 to 1.37 m/s, Vehicles 5's), then runs and
  side-runs out to (16.58, -28.05). Frames 36 to 90: the two go to either side and the hummer backs between them.
* **Out at once** (as the first recipe with `BF_TEST_VEHICLE_LEAVE=6.0`, 180 frames): "tex is out of the hummer: the AI sees him where he
  stands" at 6.00; Brutus keeps him as a contact (no forget line), raises his gun again at 7.13 and hits tex on foot from 7.93 ("hit tex
  for 6.8 -> 108.2 hp"), his next burst after 5.07 as in the first recipe, where it came at 7.73.
* **Since the review** (the final build; the first build's run of the same recipe beside it):
  * **A dive by a wall** (the dives recipe, `BF_TEST_FREECAM="0.3,21,38,-6,0,-89.9"` from above, 90 frames): Brutus at (23.5, -12),
    1 m from the concrete strip's wall, "bears down on brutus (NPC 1) at 5.85 m/s: due in 0.91 s, 2.26 m off the path's middle line,
    -0.14 m to go to be clear; no dive: its own side walled within 6.5 m by the feelers, and it clear of the hull's sweep already" at
    2.20; frames 33 to 80: he stays on his feet by the wall, the hull goes by him with no hit or push line, and he fires at it. The
    first build dived him into the wall (frames 40 to 62: he lies against it). At (22.6, -12), 1.45 m off the line with 3.57 m to go:
    "asked to dive toward [-1.00, -0.00, 0.09], across the path (its own side walled within 6.5 m by the feelers)", "dive: brutus
    away from [23.6, 17.9, -12.1]"; he lands at x 16.7 to 17.2 (`BF_GAIT_LOG`), beyond the hull's sweep, and no hit or push line.
    Round 1's build, the feelers at 3 m, gave the same frames in both, and at (21.4, -12) and (21.7, -12) too, where its own side is
    walled within 3 m already (12 dive recipes in all, the eight above among them, 0 frames differ).
  * **A wall 5 m off the way out** (the hummer put 2.2 m further to -x, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,18.0,-23,99.6`, the dives
    recipe, Brutus at (19.4, -12), `BF_GAIT_LOG=1`, `BF_TEST_FREECAM="0.3,19,25,-33,180,-22"` from behind the hummer, 66 frames):
    0.45 m off the path's middle line toward the concrete strip's wall (its face about 5 m off). The final build: "asked to dive
    toward [-1.00, -0.00, 0.09], across the path (its own side walled within 6.5 m by the feelers)" at 2.33, and (`BF_GAIT_LOG`) he
    is down at (13.46, -11.61) 1.1 s later, beyond the hull's far flank, and stays there; frames 36 to 48: he dives across in front of
    the hummer and lies on its right as it goes by. Round 1's (3 m) dived him toward the wall: at x 24.10 0.6 s after the ask, put
    back to 23.5 against it, and down there for 2.7 s (frames 36 to 48: he goes to the wall on the hummer's left). No hit or push
    line in either; the same at (19.7, -12) and (20.0, -12) (55 of 90 frames differ in each of the three).
  * **The far side kept** (the hummer put at (21.6, -22), `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,21.6,-22,94.6`, the body on (23.2, -10),
    the crawl, `BF_TEST_NPC="0.5,hawk,friend,fight+follow,22.8,-14"`, `BF_GAIT_LOG=1`, `BF_TEST_FREECAM="0.3,21,32,-12,0,-89.9"`, 165
    frames): "comes at hawk (NPC 1) at 1.49 m/s: due in 2.37 s; its spot beside the path [18.47, 16.88, -14.00], across it (no room
    on its own side)" at 2.60; Hawk turns that frame, walks 0.07 s later, runs at 0.27 s, is at her full run (6.33 m/s) at 0.4 s and
    stands at (18.31, -13.84), across the path, a second after the ask; no push line (`CROSS_START`'s fit is this start). At (22.8,
    -18.3), the hull 0.18 s off when it comes at her: "no spot beside its path to step aside to (no room on its side, no time to
    cross)" and the pushes, as on the first build.
  * **A map's end** (the squad recipe with `BF_TEST_LEVEL="2.9,flat"`, the switch while Brutus's and Hawk's spots are held, 120
    frames): the first build logged "t 0.00: tex is out of the hummer: the AI sees him where he stands" on the flat map's first frame,
    a ride it never had; this one logs nothing of the ride after "vehicle h_e48c8f5d left with the map".
  * **A friend against the hummer** (the player in it, stopped;
    `BF_TEST_NPC="0.5,hawk,friend,fight,22.35,-20.8,16.9,180;0.6,brutus,enemy,fight,14.5,-20.8,16.9,0"`, `BF_TEST_NPC_HP="0.7,all,999"
    BF_SIGHT_LOG=1 BF_SCENERY_LOG=1`, 120 frames: Hawk against the driver's side of the bonnet, Brutus 4 m beyond the other side):
    Hawk never raises her gun (`BF_GAIT_LOG`: idle, aim and fire off from 0.07 to 8.87 s), on round 1's build (the final one changes
    only the dive's feelers, and nothing dives here), the first and main's 082e13d alike, nor 1.7 m out or across the bed (the first
    build): the hull stops their head-to-head ray, so no corridor is asked.
    With no hummer between them (z -17) she has him at once and fires. So the review's case, a muzzle inside the box whose head's ray
    is clear, wasn't met in the game here: `a_muzzle_over_the_bonnet_is_no_ray_to_the_driver` holds it. Brutus's rounds at the driver
    met the hull at x 1.37 in its frame (the decal log), the box's side being at 1.73. (His Feral Cutter's blades then bounce off it,
    as #238's blades bounce off objects, and some reach breakables 32 and 20, about 30 m behind him, with the same rolls.)
* **A flooded hummer is heard no more** (main's #650 merged in; #650's pond ride, "Vehicles: a hummer in deep liquid" below: the
  hummer and the body as above, no `--test`, `BF_VEHICLE_LOG=1 BF_SOUND_LOG=1 BF_LIQUID_LOG=1 BF_TEST_VEHICLE_ENTER="1.0;16.0,fv_hummer_0"
  BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;6.0,1,0;8.0,-1,0;11.0,0,0;12.0,1,0" BF_TEST_VEHICLE_LEAVE=14.0 BF_TEST_HORN="3.0,0.5;10.0,0.5"
  BF_TEST_USE=17.0,1.0`, 300 frames): the engine's noise every 0.53 s (the 0.5 s timer at the captures' 15 fps), ten in all, from
  2.00 (4.64 m/s, 28.9 m) to 6.80 (15.29 m/s, 60.9 m). The hummer floods in that same frame (`watch` runs before `flood`) and
  coasts on, 13.56 m/s at 6.87, 6.88 at 7.33, 2.67 at 7.87 and 0.63 at 8.40, all over `ENGINE_MOVING`, to rest at 9.07, with no
  noise after 6.80. By its timer the build without the check would have posted three more, at 7.33, 7.87 and 8.40 (inferred, not
  run). The log's timed lines are main's line for line, but for #558's twelve: the seat at 1.00, the ten noises, and "tex is out
  of the hummer" at 14.00.
* **Repeats** (#240): the dive, the squad and the bots recipes run twice on the same build: 0, 0 and 1 of 80, 100 and 120 frames differ;
  the bots' one is frame 100, one pixel by one level (the hummer's wreck burning, a bot firing), and two more runs of it with
  `BF_STATE_LOG=1 BF_STATE_ALL=1` gave the same frames as each other and as the second, their `state` lines the same but for entity ids
  and `lights.order` (bevy sorts the point lights by entity: the residual [testtools/captures.md](../testtools/captures.md) describes).
  Since the review, on the final build: the dive at (21.0, -3.0), the dive by the wall, the wall 5 m off, the squad and the bots,
  each run twice: 0 of 80, 90, 66, 100 and 120 frames differ. The far side kept: 79 of 165 from frame 55, each by a few pixels (the
  largest mean 0.0000), their logs the same line for line; two more runs of it with `BF_STATE_LOG=1 BF_STATE_ALL=1` gave 0 of 165,
  their `state` lines the same but for entity ids (on round 1's build too, 0 of 165).
* **No change where no hummer is driven at anyone** (main's 082e13d against the final build, the frames compared; the tester's 18
  recipes, run on round 1's build and again on the final one): on foot with an enemy fighting (sdm_e10, Brutus at (18, -9) and at
  (20.5, -5), 120 and 150 frames), a kill on foot (`BF_TEST_FIRE=hip` at a dummy, 100), the turret contacts (#540: the flat map, a
  hostile Human turret fought by a friendly Hawk, 200), sdm_e34 standing and running (75, 90), a frag thrown (105), a switch to a
  squad mate (90), the squad's follow (`BF_START=10`, Tex running off, 120), a ride with nobody near (full throttle, then a turn,
  90), getting in and out (75), a crash that wrecks the hummer (Vehicles 7, 120), a frozen enemy and a frozen friend run over and a
  frozen enemy pushed (Vehicles 5, 105, 80, 140), a walk through the garage (120), a match's bots at tex on foot (150) and e16's
  start (300): 0 frames differ in each. With main's 6c1cf45 (#650) merged in, against `bf_main/bf_play_6c1cf45.exe`: the same 18
  and #650's pond ride (300, "A flooded hummer is heard no more" above), 0 frames differ in each.
* **Unit tests** (`cargo test --bin bf_play`): the threat (due when the grown box meets the body, the way out on each side, none for a
  body beside or behind the path, over the roof or from a hull that stands, the turn's side on the line, the world's way out of a
  hummer turned round), the engine's radius, the seat inside the hull on the driver's side, the hull's box turning with the hummer, and
  (play_hearing.rs) an engine heard from the seat and not from the body's hips, by a hostile listener and not a friend. Since the
  review: a ray to the seat's head or hips is one to the driver, ATTACK_VARY's line 0.05 m past the hips too, and one to his feet or
  a little further off isn't (`a_ray_to_the_seat_is_one_to_the_driver`); a muzzle inside the hull's box over the bonnet aiming across
  it, and a ray from beside the cab across it, aren't (`a_muzzle_over_the_bonnet_is_no_ray_to_the_driver`); the near side first, the
  far side only with time for the start and the run, a kneel's getting up counted, and kept once crossing (`step_spot`:
  `the_far_side_is_kept_once_taken`, `getting_going_waits_for_the_action`); the dive's way: out if the feelers find it clear,
  walled across the path for a body in the hull's sweep, none for one in the slack alone or with both ways walled
  (`a_walled_way_out_is_not_dived_into`); the module's state, the seat and the spots aside gone at `OnExit(Playing)`
  (`leaving_the_map_starts_over`, an app with the state machine). With main's #650 merged: no engine noise from a hummer that has
  flooded, at a crawl or coasting at 15 m/s, and none from one at a creep (`a_flooded_hummer_makes_no_engine_noise`). 1124 pass (1
  ignored) after the merge, 14 of them this module's; the library's 173 (2 ignored).

#### Guessed, not done, found

* **Guessed** (every one invented, above): the seat (`SEAT_SIDE`, `SEAT_HIPS`, `SEAT_HEAD`, `SEAT_FLOOR`, and the driver's side
  itself), `SEAT_END`, the engine's numbers (`ENGINE_MOVING`, `ENGINE_BASE`, `ENGINE_PER_SPEED`), `DIVE_SPEED`, `STEP_AHEAD`,
  `STEP_SPEED`, `PATH_SLACK`, `STEP_CLEAR`, `ON_LINE` (`ENGINE_MOVING`, `STEP_SPEED` and `DIVE_SPEED` are Vehicles 5's own invented
  `NUDGE_SPEED` and `HURT_SPEED`, taken from there); `DIVE_AHEAD` is fitted to the dive's own run, `CROSS_SPEED` is Flint's run,
  measured, `CROSS_START` is fitted to Hawk's start in the far-side recipe (Verified), and `DIVE_FEEL` is GOAL_DIVE's forced length,
  read, with the brain's +0x360 at its constructor's default (the motion sets' own values, Tex's 8.75 m among them, aren't applied:
  the dive bullet above), but where each is used is the demo's call, the dive's way across the path among them (GOAL_DIVE's tries are 90, 120 and 180 degrees off the body's facing, away from the grenade, or 80, -80 and 120 with
  none: code-map/ai.md `0x40af0`). **The game's feelers answer clear at once for a body standing** (FUN_00018c40's first tests: its
  pace record at level 1, or brain+0x3c4 bit 12), so its GOAL_DIVE takes a standing body's first try untested; the demo's dive
  tests the way whatever the pace (the review's Brutus by the wall). That the hummer hides nothing from the AI's eyes (its windows)
  while its body takes the shots is the ticket's rule.
* **Not done**: the DIVE cooldown of 7 s (above); the motion sets' own dive feeler lengths (the quick goal h_fd0d3492 in their
  personalities' EVT_BASE entry: Tex 8.75 m, Flint 8, Hawk 7.25, Brutus 9.25, where the demo feels 6.5 m for all; how a brain comes
  to run that entry isn't traced, code-map/ai.md `FUN_0003a4a0`); an enemy stepping aside (it only dives); a friend in GUARD or MOVE_OUT, or an NPC
  that fights without following, stepping aside (they only dive); a turret taking the driver as its target (it can since 2027-01-01,
  [below](#vehicles-whoever-is-at-the-controls-can-be-hurt), but it doesn't take the hummer for one); the horn heard (#645); the AI driving (#665), and
  the squad riding (done since: #561); a hummer rolling with nobody in it posts no noise (the engine is the driver's), though it makes bodies dive.
  **A melee enemy can't reach the driver**: nothing carries a blow into the hummer (the tester's supermutant of e23, `mut1`, stood
  3.4 m off its nose for 11 s).
  **Objects left behind stay see-through for the ride**: what a ray to the driver leaves out is taken at the ride's first frame (the
  hummer and what stood inside its hull, `own_objects`); a piece of that cargo that falls out or is left behind is still left out of
  the rays to him until he gets out, so an enemy can see him through it.
* **Found**: (1) a follower's leader is the player, whose body rides beside the hummer, so a follower's step aside can end with the
  follow taking it back into the path, and it steps aside again (the follower at (20, -12): twice); (2) a friend kneeling in the path
  is slow to move off (the crouch's getting up, about 0.9 s), so a hummer already on it pushes it first (the squad's Hawk: six unhurt
  pushes); (3) in the bots' recipe the bots knew tex on foot before he got in; a first sighting in the seat is the first recipe's.

### The Move To ray aboard (#630)

#### What the real game does

Not known: no footage of a squad order (Move To) given from a vehicle, and the game has no vehicle. On foot the cursor's centre ray
(FUN_000becf0, play_reticle.rs `under_ray`) passes the player's own body, which is no placed object, and lands where the reticle points.

#### What is the demo's own

**Leaving the ridden hummer out of the centre ray is the demo's own rule** (no footage, no game function: the game has no vehicle):
- `Arena::ray_object_past` is `ray_object` with placed objects' triangles left out (`ray_past_objects`' filter).
- `vehicle_camera::ridden_objects` names them: the hummer's own and what stands in its hull, the objects the view's wall test passes
  (`own_objects`).
- `update_reticle` passes them to `under_ray` only while the controlled character is the body parked in the hummer (`vehicles::parks`)
  **and** the ride's view is the picture (`Chase::picture`: written to the camera, not a cutscene's, the free camera's or the editor's
  flight, and its blend in from the body's view over). The first build gated on the ride alone and passed the hummer on the frames
  that still had the body's or another's camera.
- The reticle runs one frame behind the ride's view, as before; `BF_SQUAD_MENU_LOG` prints the eye the cursor's ray runs from (not with
  `BF_TEST_CURSOR_AT`, which says so).

#556's view hangs 2.6 m over the roof, and the ray, 6 degrees over the view's axis (`CROSSHAIR_Y` 192), clears the roof from its default
pose: the ticket's "always on the roof" was #554's placeholder camera. It meets the hull again when the view looks down (the right stick down).

#### Verified

`BF_MUTE=1 BF_BACKGROUND=1`, against `bf_main/bf_play_5b20d0c.exe` (main) and the first build of this ticket (r1).
* **A look-down aboard** (m08_b `BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0
  BF_TEST_COMMAND="2.0:flint:0.4;3.0:move;7.0:accept" BF_TEST_RSTICK="1.2,0,-1,0.8" BF_SQUAD_MENU_LOG=1 BF_ORDER_LOG=1`, 100 frames): main's ray point is
  (62.3, 23.0, 151.0), on the roof; this build's (61.7, 21.2, 150.4), the ground under the hummer, from the eye (66.4, 34.0, 155.1). The
  cursor takes point 671 in both and Flint is ordered to (59.0, 21.7, 149.0). sdm_e10 (`BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0`, the same command and stick, 120): (45.8, 18.7, -31.7) on the roof to (44.9, 16.9, -31.7) on the ground, from (50.3, 27.4, -31.3);
  point 898 in both.
* **The default view and a swing** are the same as main's (m08_b unswung 160 frames and swung `BF_TEST_RSTICK="3.2,1,0,1.2"` 120, sdm_e10 unswung 120:
  0 differ, the same points 659 ... 680 and 898, the same orders): the ray clears the hummer there.
* **The tester's "1.0 m over the line from the eye"** is the crosshair's 6 degrees, not an error: the logged ray point is exactly on the line from
  the logged eye (m08_b unswung: 5.5 degrees under level = the boom's 11.5 less 6.0), and 6 degrees is 1.05 m at the boom's 10 m, where the roof is.
  The line along the view's axis, which the tester's 1.0 m probably came from, is that much lower (a guess: their line isn't in the repo).
* **A hand-over's first frame** (m08_b `BF_TEST_COMMAND=2.0:flint BF_TEST_WARP="1.2,flint,58.0,152.5,270" BF_RETICLE_LOG=2
  BF_TEST_GOTO=58.8,152.5,63.8,152.5 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0`, 70 frames): at t 2.67 main reads "centre on object
  h_e48c8f5d at 6.7 m", r1 "the world at 25.1 m" (the hummer passed by a camera that isn't the ride's); this build 6.7 m, and every reticle line of
  the log is main's.
* **A ride's blend in** (m08_b `BF_TEST_GOTO=69,152,69,149 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_3 BF_RETICLE_LOG=2`, 60 frames, the body looking at
  hummer 3): at t 1.07 and 1.13 r1 reads "the world at 23.3 m" and "23.4 m", this build "object h_ff85dee7 at 9.7 m" and "9.8 m" as main does; the 60 lines
  are main's. (`BF_TEST_VEHICLE_ENTER="1.0,fv_hummer_0;6.0,fv_hummer_3" BF_TEST_VEHICLE_LEAVE=3.0`, the second ride from beside hummer 3, has a ray that
  clears it either way: main, r1 and this build read the same there.)
* **On foot, 0 differ** against main: e34's staged Move To (`BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-70.8,-79.5,27 BF_TEST_GO_AT=999
  BF_TEST_NO_HOSTILES=1 BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05 BF_TEST_COMMAND="2.0:flint:0.4;3.0:move;5.0:accept" BF_ORDER_LOG=1`, 150 frames: the cursor
  opens, point 781, Flint ordered there), sdm_e34's and m08_b's on foot (100 each, same command).
* **Tests**: `cargo build --bins` with no warnings; `cargo test` the library 169 and `bf_play` 1053 passed, with
  `the_centre_ray_can_pass_a_placed_object` (arena.rs).

#### Guessed, not done, found

* Whether the real game allows an order from a vehicle, and how it aims it: no footage.
* A hummer on its side (the Move To ray), and the view under a cutscene's camera while aboard (`Chase::picture`'s `shown`): not run. (#635's runs ride a hummer on its side and its roof, but give no Move To order.)

### Vehicles: a hummer in deep liquid (#650)

**The game has nothing like it: every rule and number here is the demo's own, invented.** The product owner decided the behaviour (#650, under the
vehicles epic #552): a hummer driven into deep liquid sinks and stalls with a splash that reads as a two-tonne vehicle hitting water, and the driver is not kept
in it. **Two product owner rules, from the first review round:** getting out into a liquid (water, sludge or lava) is allowed for any hummer, flooded or not, so
a hummer stopped in the shallows before it floods puts its driver on the water where main refused the press; and the splash is bigger than the game's own effects
make by themselves (a hub's one grey puff). There is no footage to match: the game has no drivable hummer. Each invented value is said to be one where it stands in
the code, and is in the tables below.

**Since #1003 (the product owner's decision of 2026-12-25: "the hummer isn't fully submerged yet it already dies out when driving on water, can you make sure this doesn't damage it") a hummer wades.** In water, sludge and toxic waste it drives on, slower the deeper it is, takes no damage, can be got into and out of, and **floods only when the liquid is over the top of its hull**; in **lava** it floods as soon as a wheel hub is under, as #650 had it for every liquid. A hummer that wades splashes, rings and makes its bow wave as a plunging one does. The rule, its numbers and what was checked are in the tables and "[Verified (#1003)](#verified-1003)" below; the runs in "Verified" after them were #650's, made with the hub rule.

`src/bin/play_vehicle_liquid.rs` is the rule. Its `plugin` adds `flood`, in the ride's schedule `VehicleUpdate` after the view's `place_view` **and after #639's `hum` and #645's horn
`sound`** (pinned, the review's finding 4: those two read `flooded`, so the engine and the horn stop the frame after a hub goes under whatever order the schedule's unordered systems
sort into; the two edges are `after_ignore_deferred`, as plain `after` made Bevy put a second `apply_deferred` sync point before `flood`), and `leave_map` on `OnExit(Playing)`. The rest of Reloaded reaches it through plain functions on two process-wide lists (as
play_driving.rs `ROLLING` and play_vehicles.rs `PARKED` are read): `vehicle_liquid::flooded(object)` and `vehicle_liquid::engine(object, controls)`
on the flooded hummers', `vehicle_liquid::wet(object)` (#1003) on those with a hub in a liquid. The edits elsewhere are small: play.rs (the module and its plugin; `Player::sprays`, the queue of effects spawned with no ring of their own, and `spawn_effect`, which it shares with `spawn_once`), ale_fx.rs (`AleEffect::without_rings`, which leaves out the pairs whose appearance draws `white-ring.tga`, `Pair::ring`: the liquids' rings, and other effects' pairs where they draw it too, see Guessed), play_driving.rs (`drive` passes the driver's
controls through `engine`; `Car::slow`, `Driving::speed_of` and `Driving::slow`), play_vehicles.rs (`usable` and `enter` refuse a flooded hummer, the exits that
fall back to the water (A's, a wreck's rider's `exit_wrecked` and `out_of_wreck`), one more `BF_VEHICLE_LOG` line), play_usables.rs (the prompt asks `exit_anywhere`), play_vehicle_sound.rs and play_vehicle_horn.rs (a
flooded hummer is silent; `hum`, `sound` and their parameter types are `pub(super)` so `flood` can be ordered after them), play_liquids.rs (`spray` and `splash_sound`, `splash`'s
two halves with the tilt, parameter and sound chosen; `spray_above`, a spray with no ring and no sound; `put_down`; `RING_EVERY` shared) and play_vehicle_wreck.rs (`set_down` calls `put_down`). **`BF_SCHEDULE_DUMP`**, sorted, against main's 082e13d
(18 schedules compared): the one new system, `SCHED VehicleUpdate 13 bf_play::vehicle_liquid::flood`, and `vehicle_hud::update` and `vehicle_sound::hum` swap their numbers (10 and 11). They are
unordered siblings after `place_view`, so a new system after them changed how Bevy's sort lists them; they share nothing the order matters to (`update` writes only the session's HUD record, `hum`
reads who rides), and the dry ride's frames are identical (Verified). No other schedule moves, and no second `apply_deferred` appears. It relies on three of the game's liquid functions for the *shape* of the splash and the rings only (FUN_00221af0, FUN_00221ec0 and
FUN_002218e0: rows in [code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md)). **#1003** adds no system and no ordering edge; its edits elsewhere: play_vehicle_righting.rs (`upright_pose`, what `upright_hubs` was made of), play_vehicles.rs (`Vehicle::solid`, the collision mesh's points; `door_spot` on the water where neither door has dry ground; `ride_along` takes a wading hummer's driver's body along), play_liquids.rs (a parked body is no part of the liquid's; `burns_standing`, where neither of those two goes), play_driving.rs (`Driving::backs`, which end goes first; `Driving::climb`, what the slope it climbs pulls against it), play_vehicle_sound.rs (no skid from a hummer with a hub in a liquid).

#### What the real game does

* **Nothing to a hummer.** Its hummer is a type-2 object that no rule of the engine moves (Vehicles 3), and a liquid is a closed volume that is a phantom listening
  for bodies (FUN_002218e0, FUN_002213b0). What it reports is a character's hit parts (a wade entry: FUN_00222310, rings FUN_00221ec0) and the OBJECT bodies of
  grenades and the Sentry (FUN_00221af0: a splash only if the body was not in the liquid already and moves at the type's `+0x1bc` (h_1f6de6f9, 0.4 m/s on sdm_e10's)
  or faster, big for a bounding radius of the type's `+0x1b0` (h_e12e7b9d, 0.1 m) or more). A placed hummer is not one of them, so nothing floods, floats or sinks it.
* **Nothing is known of how a hummer would**, and none can be: the demo's behaviour below is the owner's design, not the game's.

#### What is the demo's own

All of it, **invented**:

| What | The rule | Where the number is from |
|---|---|---|
| A hummer floods when | **in lava** (liquid-type 2, `stalls_at_hubs`): a wheel's hub, the model's axle centre (`Rig::axle`: 0.572 m over the ground at rest), is inside the liquid's volume (`Arena::liquid_inside`; one hub is enough). **In any other liquid** (#1003: water, sludge, toxic waste, chloride): the liquid is over every one of **its body's highest points** as it stands (`over_the_top`): the points of its collision mesh (`Vehicle::solid`, to 2.27 m) and the four corners of its cab's drawn roof and roll bar (`CAB_TOP`, **2.41 m** over the ground at rest), those within 5 cm (`TOP_LEVEL`) of the highest; a level hummer's are its roof's corners, a tilted one's the edge or corner that stands highest; the aerial (to 2.89 m) isn't part of the body, and the hummer has no gun. A **tilted or overturned** hummer is looked at where it stands or lies, its hubs' splashes, rings and drag too: on its side its top is its upper flank, about 3.45 m over the ground, on its roof its underside, 2.26 m. **In lava** an overturned one (past 45 degrees) floods where its hubs would be in it once righted (`lava_hubs`, `vehicle_righting::upright_pose`), unless it is on its wheels on a steep bank (not past 80 degrees, no hub of its own in a liquid). One being righted is not looked at until it has landed (#635, the product owner's rule for shallow water: [below](#vehicles-a-tilted-or-overturned-hummer-635)) | the product owner's "fully submerged" (#1003) and, for lava, the ticket's "past the wheel hubs" (#650); the roof's height measured on the model (BF_PART_DUMP=f624d98a) |
| It stays flooded | until the map ends (`FLOODED`), wherever it is taken after | the ticket's "stays stalled" |
| Its engine | the driver's controls are zeroed (the `driver` flag kept): the throttle, the brake and the steering do nothing; it coasts and the brakes hold it under `HOLD_SPEED` as with nothing pushed | the ticket's "throttle does nothing" |
| A flooded hummer's drag (and a wreck's) | the speeds are multiplied each frame by 1 / (1 + (`DRAG_LINEAR` + `DRAG_QUADRATIC` x speed) x the share of the hubs under x dt) | `DRAG_LINEAR` 1.0 /s and `DRAG_QUADRATIC` 0.4 /m: a bluff body's water drag, 1/2 x 1000 x 1 x 2 m^2 / 2500 kg; a hummer at 11 m/s with all hubs under stops in about 4 m (a test) |
| A wading hummer's drag (#1003) | 1 / (1 + (`WADE_LINEAR` + `WADE_QUADRATIC` x speed) x strength x dt), the strength the mean over the four hubs of nothing for a hub out and, for one under, `WADE_AT_HUBS` (0.12) with the surface just over it rising evenly to 1 with it at the hull's top (`top_over_hubs`, 1.84 m over the hubs; `hub_drag`, `wade_strength`). Nothing at a standstill (it takes a share of the speed), so the engine always moves it. Flat out on level ground, at 60 and at 15 fps: **about 8 m/s in 0.6 m (just over the hubs), 5.3 and 5.5 in 1 m, 4.4 and 4.6 in 1.5 (the bonnet), 3.8 and 4.1 in 2, 3.5 and 3.8 in 2.35 (just under the top)**, 15.0 dry. **Up a slope it gives way** (`climb_share`): times 1 less what the slope pulls against the hummer / `WADE_CLIMB` (6 m/s^2), so there is none of it left from 19.5 degrees on. The slope is the steepest, the way it goes, of the ground's under the front wheels, under the rear ones and from the one pair to the other (`Driving::climb`): so from the first wheels on a bank until the last are over its crest, on a step or a bank shorter than the hummer too, and nothing down a slope or across one | `WADE_LINEAR` 1.0 /s and `WADE_QUADRATIC` 0.5 /m, invented to give those speeds. `WADE_CLIMB` invented, two thirds of the engine's pull at a start, fitted in the pit of the tests, whose bank rises 3.2 m in 6 (up to 42 degrees, which a dry hummer too gets over only on the way it has): with the whole drag up the bank a hummer stuck, its hull on the rounded crest, from 2 m of water on and at a slant from 1.5 (the tester's finding); with 6 it makes each of the 372 climbs a dry one makes there (0 to 58 degrees off square, its front wheels from the bank's foot to 25 m before it, at 15 and 60 fps) in 1, 1.5, 2 and 2.35 m of water; with 5 too, but with 7.5 one of them sticks in 2.35 m, with 9 two (16 degrees off square at the foot, where a dry one is slowest over) and with 12 thirty |
| The splash | each hub going under splashes big (the liquid type's big-splash effect and sound, `liquids::splash`) at the surface over it, if the hummer moves at the type's `splash_speed` or faster | the game's FUN_00221af0 rule for an object, a hub at a time |
| The wake | a hub under rings the surface (the type's wade effect) at most every 0.2 s, once its surface point has moved the type's 0.1 m | FUN_00221ec0's rule, as play_liquids.rs `wade` has it |
| The bow wave | while a hummer with a hub under, wading or flooded (#1003), moves at `WAVE_FROM` (3 m/s) or faster, every `WAVE_EVERY` (0.1 s: the first frame at or after it, so 0.133 s at the captures' 15 fps) for a plunge's first `PLUNGE_WAVES` (8), then every `WADE_WAVE_EVERY` (0.3 s, so that a long wade keeps within the particle budget; a hummer that comes in slower than `WAVE_FROM`, or is found in the water, starts at that rate with no plunge sound), at the first `burst_count(strength)` points in a liquid of the nine of its hull's wet line (`wet_line`: the nose's middle, both flanks at the front wheels, the nose's two corners, both flanks at the middle and at the rear wheels; since #1003 **from the tail for a hummer that backs**, and a wave that finds no point in the liquid is none: the next frame looks again): from 0.5 m over the surface (`BOW_LIFT`) a jet of the liquid type's own (`LIQUID_SHOT`, the effect a bullet makes striking it) leaning out along the way the water is thrown (`LEAN_NOSE` 30, `LEAN_FLANK` 35 degrees); at a flank's point that jet is the first of a fan of up to five at other leans and heights (`FAN`: one more for each fifth of the strength) and a cloud goes with it (the type's big splash, at the parameter `wave_sp`), **the jets and the clouds spawned without their own ring emitters** (`spray_above`: those are born at the effect's origin, which is raised, so each hung a flat ring in the air and the flank grew a column of them: the tester's finding of round 3); at every point the wade ring on the surface, facing the way the hummer goes, so **every ring the wave makes lies on the liquid**; and in a plunge's first wave the type's big-splash sound at its first three bursts. The strength runs 0 at 3 m/s to 1 at `WAVE_FULL` (12 m/s) and is the speed the drag leaves, so the wave dies as the hummer slows; under 3 m/s there is none, so a creep keeps only the hubs' splashes | the product owner's decision 2 of the first review round ("bigger splash, ... as a 2-tonne vehicle hitting water at speed"). **Every number invented** and said where it stands (`WAVE_*`, `LEAN_*`, `FAN`, `BOW_LIFT`, `SEED_NUDGE`); the effects and the sound are the liquid type's own, no new asset |
| Sound | flooded: the engine fades out (0.3 s) from the frame after the flood and the horn is dead. A wading hummer keeps its engine, horn and knocks. No skid from a hummer with a hub in a liquid (wading or flooded), whichever tyre slides | Reloaded's own |
| The AI | the engine noise the AI hears (Vehicles 6, #558) is posted no more from the frame after the flood, however the hummer coasts (play_vehicle_ai.rs `engine_runs`) | the demo's own |
| Not got into again | a flooded one: the prompt does not offer it, and `enter` refuses ("the hummer is flooded: its engine is dead for good"). A wading one is got into as a dry one is, and got out of by the exit rule below; its squad mates come to a door through the water where neither door has dry ground (#1003, `Vehicle::door_spot`), but not to one in sludge, toxic waste or lava, which burn them: the AI walks into none of these | the owner's pick of the ticket's two answers (refused, or a dead engine to sit in) |
| Got out of | the driver's side's ten spots dry first, then the passenger's, as before; where none has dry ground the same spots with a liquid over them (water, sludge or lava), driver's first, **for any hummer, flooded or not**; and for a **flooded** hummer, where even those find nothing, the same spots once more on any floor within 3.5 m of the hummer and any slope the game's character stands on (`Floor::Last`), and where even that finds no ground the ride ends with the body where it is parked (a wrecked hummer's own answer: `leave` with no exit). The same two passes for a rider put out of a wreck (`exit_wrecked`: beyond the wreck's reach, then the hull's, dry before wet) and a character the wreck's doors overlap (`out_of_wreck`) | the ticket's "can always get out", and the product owner's rule that getting out into a liquid is allowed for any hummer; the last pass and the parked fallback are the reviewer's finding 1 (a flooded hummer must never trap its driver) |

* **No buoyancy and no sinking to compute.** The liquids are not solid (the characters walk on their beds: play_liquids.rs), so the hummer's wheels already stand on the bed
  and "sinks to rest on the bed without floating" is the drag stopping it where it is and nothing lifting it; its sleep (`Car::settle`) holds it there. The camera and the
  wheels are the ride's as before.
* **Only a hub under counts.** A hummer driven along a shallow rim, its wheels in the water and its hubs out, is as dry: no drag, no splash (Verified). A hub that has gone under counts until it is `HUB_OUT` (0.1 m, invented) over the surface again, so a hummer bobbing at the waterline splashes once.
  Each hummer is looked at when it has moved since its last look (and once at the start), and each flooded one every frame.
* **Where the body comes out.** `Vehicle::exit_anywhere` and `exit_among` take the dry ground first, and only where no spot of either side has it the same spots with a liquid
  allowed over them (`ground_in` with `Floor::Wet`), **for any hummer: the product owner's rule** (getting out into water, sludge or lava is allowed whether the hummer has flooded or not, so a hummer
  that stopped in the shallows with its hubs still out, which main refused, puts its driver on the water too); the prompt and the ride's start ask `exit_anywhere`, so nobody gets in who can't get out, on the water if
  need be. A hummer that has **flooded** is never refused the press (the reviewer's finding 1): `exit_among` has a third pass for it (`exit_passes`, `Floor::Last`) over the same spots on a floor within `LAST_LEVEL`
  (3.5 m) of the hummer and of any slope the arena gives (a hummer resting across a 45 degree bank has its far row of spots, 2.92 m from its middle along the slope (the hull's half width 1.72 and `OUT_FAR`'s 1.2 m), about 2.06 m up or down, and the near row, 2.42 m out, 1.71 m, which the 1 m of the first two turned away; 3.5 m is room over both and over what a wall could make of the far row, 2.92 m), and where even that finds no
  ground `control` calls `leave(s, None, ...)`, which ends the ride with the body where it is parked, hidden, as a wreck's rider's does where no door has ground ("A, the hummer is flooded and no spot at either door has ground to come out on, even a steep or far one on the water: the ride ends and the body stays where it is parked"). A hummer that has not flooded keeps the refusal (the ride goes on). The body
  there wades as on foot (parts in the liquid, rings: play_liquids.rs). `ride_along` (the parked body that follows the hummer while it moves) takes a dry place; **while the hummer
  wades (#1003)** and there is none, beside it on the water, or on the water at a door, so the squad follows and the radar shows the hummer and not the shore where it went in; the liquids have the driver in his seat, as they have his riders in theirs, and not where his body is parked (play_liquids.rs `run_liquids`, since 2027-01-01; they passed him by until then). In a liquid that burns people (sludge, toxic waste, lava: `burns_standing`) it stays on the last spot that doesn't, as a ride can end with the body left where it is parked (a hand-over to someone on foot), and it would stand there burning. A hummer flooded leaves it at its last place, and the exit sets it at the door. `BF_VEHICLE_LOG` appends ", on the water: the
  surface N m over its feet, liquid type K" to the ride's end line where the spot is wet. **A wreck's rider** (#559, #649): `exit_wrecked` runs the same two passes, each over the
  spots beyond the wreck's reach and then the hull's (`exit_wrecked_dry_or_wet`), so everything on dry land is as it was and a hummer destroyed in a pond, flooded or not, puts its driver out
  on the water, alive and spared the blast as #649 has it; `out_of_wreck` (who the wreck's doors overlap when it is put in) takes the water after the dry ground too.

#### Test hooks

* **`BF_TEST_VEHICLE_WALLED=1`** (new, play_vehicles.rs `Hooks::walled`): every press of A (the hook's, the button's) finds **no ground at either door** (nor, since #635, round the hummer), dry, wet or steep, whatever the world has there, as for a hummer
  walled in at both flanks or standing across a bank. A hummer that has not flooded refuses the press as ever (the ride goes on: "A refused, no clear ground at either door ... the player stays in"; since #635 "... at either door or round the hummer ..." and the message line's "No clear ground to get out on."); a flooded one ends the ride
  with the body where it is parked ("A, the hummer is flooded and no spot at either door has ground to come out on, even a steep or far one on the water: the ride ends and the body stays where it is parked"). It is the
  in-game check of the review's finding 1: no recipe on sdm_e10 flooded a hummer where it had no ground at both doors (the pond's bed has), and the unit tests (below) cover the rule itself.
* No other new hook (#1003 none: the map editor's pools on the flat test map stage any depth, `BF_EDITOR_GROUND`). `BF_VEHICLE_LOG=1` says (#1003) "fv_hummer_0 goes into a liquid at ..., moving N m/s: liquid type K is over N of its hubs", once a second while it wades "fv_hummer_0 wades at ...: N m over its hubs, its top N m over the surface, drag strength S, V m/s", "fv_hummer_0 is out of the liquid at ..." and for a flood "liquid type K is over the top of its hull (2.41 m over its origin)" or "over N of its hubs". `BF_TEST_MOVE_OBJECT`, `BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_VEHICLE_LEAVE`, `BF_TEST_HORN` and `BF_TEST_USE` drive the recipes below (the placed hummer is
  45 m from sdm_e10's pond and the hook keeps its height, so the ride starts at the placement and drives there; a throttle of 0.16 holds about 2.65 m/s, the creep). `BF_VEHICLE_LOG=1` adds: "floods at ..., moving N m/s: liquid type K is over
  N of its hubs (FL 0.02 m under); its engine stalls for good", "hub FL goes under at ...: a big splash, effect ..., sound ..." (or "no splash, N m/s is under the type's ..."), "hub FL rings
  the liquid at ... (moved N m)", "fv_hummer_0's bow wave N: P points in the liquid with J jets, C clouds and P rings, at strength S (V m/s), user parameter U" for each wave of the bow wave; "fv_hummer_0 is in reach but the prompt leaves it out: it is flooded, its engine dead for good" once as a flooded hummer comes into the body's reach
(the line for a hummer with no exit is the same line's other reason); and with the hook naming the hummer, "getting into fv_hummer_0 by BF_TEST_VEHICLE_ENTER refused: the hummer is flooded: its
engine is dead for good". `BF_SOUND_LOG=1` says "sound 1f936150 stops (the hummer's engine, the engine has flooded; fading out over 0.3 s)".

#### Verified (#1003)

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps unless said, against `bf_main/bf_play_0e16e09d.exe` (0.2.1) where a comparison is said. The run folders, logs and sheets named are in the developer's scratchpad (`t1003dev/`, the second round's in `t1003dev2/`), not the repo. **The first round** judged a hummer past 45 degrees as it would stand once righted and dragged it as hard up a slope as on the level.

**The pools** are the map editor's on the flat test map, a gentle bowl 2.7 m deep filled with swamp water (`--edit`, `BF_EDITOR_GROUND="0.3,new,128,0.5;0.5,brush,set;0.5,height,-2.7;0.5,radius,20;0.5,falloff,0.75;0.5,strength,5.4;0.6,hold,0,-24,0.5;3.5,liquid,sdm_e10:swamp water;4.0,pour,-22,-46,22,-2;5.0,surface,<s>" BF_TEST_PLACE=5.5,hummer,0,2,0 BF_TEST_PLAY=6.0,start`, the depth on the flat bed `2.7 + s`), then `BF_TEST_VEHICLE_ENTER="7.0,vehicle:0;16.0,vehicle:0" BF_TEST_DRIVE="7.5,1,0;11.5,0,0;17.0,1,0;21.0,0,0;23.0,-1,0;31.0,0,0" BF_TEST_VEHICLE_LEAVE="14.0;32.5"`: in at speed, stopped in the middle, out, back in, away from a standstill, back the way it came and out onto dry ground.

* **Depths** (speeds over the ground, from the log's places with the throttle held on the flat bed): 0.65 m (just over the hubs) 6.9 m/s reached from a standstill (the pool is too short to settle there); 1.0 m 5.2; 1.5 (the bonnet) 4.3; 1.9 (the windows) 3.9; 2.3 (the roof 0.11 m out) 3.5, against 15 dry. At 1.5, 1.9 and 2.3 m it wades: the plunge splashes, rings and makes its bow wave (at 1.5 m from 12.6 to 5.0 m/s), stops, is got out of on the water and back into, and drives on from a standstill up and out of the pool (`g150_sheet.png`, `p230_sheet.png`). At 0.65 m, on a pool with steeper walls, the same but for the climb: stopped, out, in and driven on (`d065_old_new.png`: 0.2.1 floods it at once). At 2.7 m (the roof 0.29 m under) it wades down the slope and floods "over the top of its hull" at 10.53 s, and re-entry is refused. **0.2.1** floods at the first hubs under at 1.9 and 2.7 m and refuses re-entry: `o190_p190.png`, `o270_p270.png` (0.2.1 left, this right). **Settled speeds** (the tester's straight crossing of a flat bed at full throttle, 15 / 60 fps): in 0.6 m 7.4 / 7.6 (the pit is too short to settle in), in 1.0 m 5.5 / 5.3, in 1.5 m 4.6 / 4.35, in 2.0 m 4.1 / 3.8, in 2.35 m 3.8 / 3.5; the second round's build has the same to 0.02 m/s.
* **Climbing out** (the tester's recipes: a pit 3.2 m deep, the hummer driven flat out from a stop, `BF_EDITOR_GROUND="0.3,new,192,0.5;0.5,brush,set;0.5,height,-3.2;0.5,radius,32;0.5,falloff,<f>;0.5,strength,6.4;0.6,hold,0,52,0.5;3.5,liquid,sdm_e10:swamp water;4.0,pour,-34,18,34,86;5.0,surface,<depth - 3.2>" BF_TEST_PLACE=5.5,hummer,<x>,<z>,<yaw> BF_TEST_VEHICLE_ENTER=7.0,vehicle:0 BF_TEST_DRIVE=8.0,1,0`; the brush holds the radius to 24 m and the falloff to a quarter, so 0.35 and 0.28 are one bank, 6 m long and up to 42 degrees, from two starts). Seconds from the throttle to standing on the floor over it, at 15 / 60 fps, **out from every start at every depth, on the crest at a dry one's speed** (2.6 to 4.1 m/s wading, 2.7 to 4.1 dry; on the gentler bank 5.2 to 6.0 either way):

  | Start (`<f>`; `<x>,<z>,<yaw>`) | Dry (2 cm) | 1.0 m | 1.5 m | 2.0 m | 2.35 m |
  |---|---|---|---|---|---|
  | 3 m before the bank's foot (0.35; `0,66.8,180`) | 3.07 / 2.85 | 3.20 / 2.92 | 3.27 / 2.98 | 3.40 / 3.05 | 3.40 / 3.08 |
  | 1 m before it, its front wheels on the bank (0.28; `0,69.04,180`) | 3.27 / 3.05 | 3.27 / 3.05 | 3.27 / 3.05 | 3.27 / 3.05 | 3.27 / 3.05 |
  | the gentler bank (0.45; `0,63.6,180`) | 2.73 / 2.75 | 2.80 / 2.77 | 2.80 / 2.80 | 2.80 / 2.82 | 2.80 / 2.83 |
  | up the bank at a slant (0.35; `-12,46.9,49.84`) | 3.40 / 3.08 | 3.73 / 3.43 | 4.00 / 3.57 | 4.13 / 3.68 | 4.20 / 3.77 |

  Out too after a run of 36 m in 2.35 m of water (12.9 / 12.8 s), and from the spot on the bank where the first round's hummer had stuck in 1.5 m (`-18.04,41.39,46.5`: 4.9 / 5.9 s, dry 5.0 / 5.4). That build stuck on the crest from the first two starts in 2.0 and 2.35 m and at a slant in 1.5 and 2.35, 0.6 to 1.7 m under the floor, at 0 m/s with the throttle down; neither the long run nor three tries in reverse freed it (the tester's `S_*`, `R_*`). The deepest climb at a slant: `look_ang_sheet.png`.
* **On its side and on its roof**: in 1.0 m (the hummer placed in the middle, `BF_TEST_VEHICLE_ROLL=8.5,<90 or 180>,vehicle:0 BF_TEST_VEHICLE_RIGHT=11.0`) offered at 9.00, righted at 11.00 and driven out of the pool at 16.00, either way; 0.2.1 floods the one on its side as it is placed and refuses entry (`s100_old_new.png`). On its side in 2.6 m it shows, lives and is offered the righting, and floods as it lands (12.13), its roof under then; on its roof in 3.0 m it floods as it goes under (6.20) and entry is refused (`lying_f_sheet.png`). The flood's height for a level one: 2.40 m lives, 2.42 m floods.
* **The squad** (`BF_TEST_FULL_SQUAD=1`, the hummer placed mid-pool in 1.0 m, the player got in 21 m off): Hawk, 9.5 m off, boards at once; Flint and Brutus wade 16.5 and 17.9 m to a door through the water, where neither door has dry ground, and ride out with him; no splash from the driver's parked body while it rides along (`mates_sheet.png`).
* **Lava** (the same scene, `liquid,sdm_e13:lava`, 0.65 m): driven in it floods at the hubs as before, 270 of 270 frames identical to 0.2.1. In 0.4 m it spares a hummer on its side and one on its roof (offered, righted, driven off); in 0.7 m it floods the one on its roof as it lies, by its hubs as they would be once righted, and entry is refused.
* **The pond on sdm_e10** (the ride below, run on to 28 s): 0.2.1 floods at 6.80 s. This one goes in at 15.3 m/s and is down to 11.5 a second later with 5 cm over its hubs, is braked and reversed by the script, got out of at 14.0 on the water and back into at 16.0, crosses the rest flat out at 6.0 to 6.4 m/s with 0.2 m over its hubs, and climbs the far bank out of the water at 20.47, to 1.3 m over it, where the bank stops it past 45 degrees (there #635's righting is offered to it on its wheels, as on any slope that steep) (`e10f_sheet.png`). No hub goes under inside the bank; in the first round both front ones did at 21.47, 2.4 m inside it, with a big splash and the drag going from 0.09 to 0.33.
* **Backing in**: in 1.0 m (`0,6,180`, `BF_TEST_DRIVE=7.5,-1,0;14.0,0,0;15.5,1,0;20.0,0,0`) its 13 waves are at its tail while it backs and at its nose as it drives out again (`back_sheet.png`).
* **Sludge**: in 1.0 m of `sdm_m03:sludge`, the mates put 30 m off: they start for the hummer while it stands on the shore, and once it is in the sludge "neither door has a spot to stand at"; the driver's hidden body stays on the shore, and when the player hands over to Flint at 24.53 Tex stands there unhurt for the 10 s to the end (`sludgef_zoom.png`).
* **Dry**: #650's S-curve (255 frames) and dry wreck (120) recipes: **0 differ** against 0.2.1 (the S-curve run three times; in an earlier pair one frame was off by a mean under 0.0001, with identical logs, and it didn't come back). No hummer starts in a liquid on the eight maps that have them. `BF_SCHEDULE_DUMP`, sorted (the first round's): identical to 0.2.1's.
* **Tests**: in play_driving.rs `a_wading_hummer_drives_on_slower_the_deeper_it_is`, `a_wading_hummer_climbs_every_bank_it_climbs_dry`, `a_wading_hummer_gets_over_a_crest_it_gets_over_dry` (the pit above and one whose bank is shorter than the hummer, at both rates) and `a_slope_pulls_against_a_climb_alone`; in play_vehicle_liquid.rs the hull-top rule (water, sludge, waste and chloride), a tilted hummer (25 and 50 degrees), one on its wheels on a 50 degree bank, one on its side and on its roof in water and in lava, lava's hubs, the wading drag and its giving way up a slope, the plunge's waves, a wave that finds no liquid, a backing one's and the hub's hold; `a_mate_wades_to_a_door_where_neither_door_is_dry` (play_vehicles.rs). Each fails with its rule broken, the second round's in two builds: with the first round's pose and drag put back, the six that are about them; with the wave always at the nose, its timer set by a wave with no point and the slope between the two pairs of wheels left out, the three about those and the climb over the crest, on the short bank.
* **Nothing to check**: the ticket's "lamps keep working": the hummer has no lamps that light, its headlights are only drawn.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), sdm_e10, the final build (round 3 of the review: the fix of "The hanging rings" below, on round 1's build with main's 082e13d merged in: #557's crashes, rams and
run-overs, #648) against `bf_main/bf_play_082e13d.exe` (main) where a comparison is said. **"Before"** is, in the bigger splash's own bullet, the round's build without the bigger splash (the two hubs' own splash alone, as the first build
had it), so a before/after pair differs by the bow wave and nothing else; in "The hanging rings" it is the build before that fix (5a864b8). The pond ride's vehicle log (the flood, the hubs' splashes and rings, each bow wave's
points, jets and clouds, the speeds: 140 lines in each of the chase and the side runs) is the same line for line in the two builds, so the ride's numbers below stand. The run folders, logs and sheets named are in the developer's scratchpad (`t650dev/`), not the repo.
* **The ride into the pond** (`BF_MAP=sdm_e10 BF_VEHICLE_LOG=1 BF_SOUND_LOG=1 BF_LIQUID_LOG=1 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER="1.0;16.0,fv_hummer_0" BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;6.0,1,0;8.0,-1,0;11.0,0,0;12.0,1,0" BF_TEST_VEHICLE_LEAVE=14.0 BF_TEST_HORN="3.0,0.5;10.0,0.5" BF_TEST_USE=17.0,1.0
  BF_CAPTURE_FRAMES=300`): at full throttle the hummer enters the water near x 49.5 at 6.40, at 15.3 m/s; **at 6.80 "fv_hummer_0 floods at (55.92, 14.79, 10.50), moving 15.29 m/s: liquid type 1 is over 1 of its hubs
  (FL 0.02 m under); its engine stalls for good"** and the same frame "hub FL goes under at (58.04, 15.22, 8.96): a big splash, effect h_1bdcff6e, sound 0d339af9" (the rear left hub's, at 7.47, is the second) and the bow
  wave's first burst. **The bow wave** runs at most every 0.1 s (every second frame, 0.133 s, at the captures' 15 fps) while the hummer holds 3 m/s: eight waves, 6.80 to 7.73 s, of 4, 4, 5, 4, 3, 2, 2 and 1 points in the liquid with 8, 8, 11, 8, 5, 3, 2 and 1 jets and 1, 1, 2, 2, 1, 1, 1
  and 0 clouds, at strengths 1.00, 1.00, 0.76, 0.58, 0.43, 0.31, 0.16 and 0.05 (15.29, 12.13, 9.88, 8.19, 6.88, 5.81, 4.46 and 3.45 m/s): the wave dies with the speed. Counted with `BF_ALE_DUMP` (`env_xl_projectile`, `env_xl_mdsplash`
  and `env_xl_wadering`, one run each, `BF_NO_HUD=1`, 140 frames) the plunge is **1058 jet puffs, 268 particles of the big splash and 386 of the wade effect, about 1,710 in all** (the big splash's: 246 puffs of the clouds and the two hubs' splashes, and the hubs' 22 rings; before round 3's fix the jets' and the big splash's counts were 1380 and 357, the extra 322 and 89 being
  the jets' and the clouds' own rings: see "The hanging rings"; the wade effect's, `env_xl_wadering`: 35 spawns, the wave's 25 points in the liquid and the hubs' ten wake rings, 236 ring particles and 150 small puffs). Those are particles born over the plunge, so an upper bound on how many are alive together (measured since, #1003, below), under
  the 3000 alive at once the demo allows over every effect but the level's placed ones (`MAX_PARTICLES`; at the captures' 15 fps: live play has more waves, about 2,300 at 60 fps, see "Not done"). The engine fades out at 6.87 (the frame after the flood: `flood` is pinned after `hum`); the status lines read "throttle 0.00" from 6.87; the speed goes 15.29, 13.56 (6.87), 10.92 (7.00), 5.81 (7.47),
  2.03 (8.00), 0.14 (8.53) and 0.00 at 9.07, at (64.40, 14.66, 10.14): **8.5 m past the flood, resting on the bed**, and stays there (the car sleeps from 9.07; the script's brake and reverse at 8.0-11.0 and its throttle at
  12.0 reach no engine). Ten hub rings from 7.07 ("moved 3.12 m") to 8.53 ("moved 0.16 m"): the front left hub's, and from 7.73 the rear left's by turns. The horn that toots at 3.00 (0.53 s) is dead at 10.00 ("BF_TEST_HORN: the hummer is flooded: nothing"). **Not got into again**:
  14.13 "fv_hummer_0 is in reach but the prompt leaves it out: it is flooded"; 16.00 "getting into fv_hummer_0 by BF_TEST_VEHICLE_ENTER refused: the hummer is flooded: its engine is dead for good"; the use button's hold
  at 17.0 (1 s) starts no ride. The same recipe run twice, 150 frames: **0 differ** (`capture_diff.py frames`), so the effects are deterministic.
* **The bigger splash, before and after** (the same recipe, 150 frames, the chase camera at the default view; `capture_diff.py frames` before against after: **32 of 150 differ, the first frame 102**, the frame after the flood's): the
  sheets `t650dev/plunge_before_after.png` (frames 104, 108, 112 and 116, before on the top row, after on the bottom) and `plunge_before_after_2.png` (120, 124, 130 and 140), and from a camera swung round to the hummer's
  side (`BF_TEST_RSTICK="5.0,0.75,0,1.8"`, `BF_NO_HUD=1`, 140 frames) `plunge_side_before_after.png` (102, 106, 110 and 114) and `plunge_side_before_after_2.png` (118, 122, 126 and 132). **Before**: a few grey specks at the
  left rear wheel for about 0.3 s (frames 108 to 112), nothing at the nose or the right flank. **After**: from frame 102 (6.87 s) the water round the whole hull is ringed and a veil of droplets rises on both flanks and over the
  bonnet, thickest in frames 108 to 116 (7.2 to 7.8 s), a last ring spreading at 122, gone by about frame 124 (8.3 s). **My own judgement, plain: it is a plunge now, not a puff, but it is still modest next to a real bow wave**,
  because the game's own puffs are 0.13 to 0.34 m and the cloud's alpha is 0.22; the owner can tune it with `FAN`, the `WAVE_*` numbers and `BOW_LIFT`, which are named in the code for that. **These sheets are round 1's,
drawn before the rings' fix**: their spray is the final build's, the hoops standing over the flanks in the side ones are not (the next bullet).
* **The hanging rings (round 3: the tester's finding, fixed)** (the side view, `BF_TEST_RSTICK="5.0,0.75,0,1.8" BF_NO_HUD=1`, 140 frames, the pond ride's drive; frames 105 to 125, worst 111 to 119): a column of six to eight flat
  water rings hung one above another along the hull's flank, from the waterline up past the roof. **Cause**: an ALE effect is emitter and appearance pairs, and a ring is one of them. The jet (`env_xl_projectile`: a ripple ring pair,
  `env_il_projectile_ripple.emt`, and its spray pair) and the cloud (`env_xl_mdsplash`: its ring, `env_il_mdsplash_rip.emt`, and its puffs) each give birth to a ring at the effect's origin, flat in the effect's frame, and the bow wave
  spawns them raised (`BOW_LIFT` 0.5 m and up the fan, to throw the spray from over the surface), so every ring hung there. `BF_ALE_DUMP` on the build before the fix: `env_xl_projectile` 1380 particle births, **322 of them rings** (pair 0,
  at y 15.72, 16.02, 16.32 and 16.72: 189, 49, 28 and 56; seven for each of the 46 jets) and 1058 spray puffs (pair 1); `env_xl_mdsplash` 357, **111 rings** (89 at 15.72, the nine clouds', and 22 at the surface, 15.22, the two hubs'
  splashes') and 246 puffs. **The fix** keeps the spray as it was (the same jets, leans, heights and counts) and leaves the rings out: the jets and the clouds are spawned from `Player::sprays` by `liquids::spray_above` with
  `AleEffect::without_rings` (it skips the pairs whose appearance draws `white-ring.tga`, the liquids' ring texture, which a few other effects draw too: see Guessed), the wade ring at each wet point (`LIQUID_WADE`, on the surface) is the one ring the wave makes at its points, and the
  hubs' own big splashes (at the surface) keep theirs. `BF_ALE_DUMP` on the final build: `env_xl_projectile` 1058 births, **all pair 1** (the same 621, 161, 92 and 184 spray puffs at the four heights, no ring); `env_xl_mdsplash` 268
  (246 puffs, as before, and 22 rings, the hubs', **at 15.22, the surface**); `env_xl_wadering` 386 (35 spawns, the wave's 25 points and the hubs' ten wake rings: 236 rings, **all at 15.22**, and 150 small spray puffs at 15.27). So no ring anywhere is above the liquid. **Side view, before
  (the build 5a864b8) over after, frames 105 to 125**: `t650dev/r3_side_before_after.png` (105, 109, 113 and 117) and `r3_side_before_after_2.png` (119, 121, 123 and 125), and a 3x zoom where the column was worst,
  `r3_side_zoom_before_after.png` (109 to 119): before, a tower of about twenty hoops stands from the waterline over the roof's height along the flank; after, a few faint ripple rings lie on the water at the flank's foot and the veil of droplets
  is as it was. **Chase view**: `r3_chase_before_after.png` (105, 111, 117 and 123) and `r3_chase_zoom_before_after.png` (108 to 117): the hoops over the flank and the bonnet are gone, the spray as it was. The rings still on the water
  (the wade rings, one at each wet point of the hull's line, each flat on the surface) read in the side view as a short stack of ellipses at the nose and the front wheel, which fits the points lying at different distances from the camera: they are on
  the surface by the data above, and the owner can tell by eye whether that stack is too much. `capture_diff.py frames`, the pond ride against the build before the fix: **30 of 150 differ in the chase view, 30 of 140 in the side view,
  the first frame 102** (the first after the flood's); two runs of the final build, 150 frames: **0 differ**; the creep (the next bullet's recipe), 190 frames: **0 differ** against the build before. **Against main's 082e13d, 0 differ**: the dry
  S-curve (255 frames), the dry wreck (120), the shallow rim (240) and a character wading through the pond with no hummer (`BF_TEST_GOTO=44,8.3,72,8.3`, `BF_LIQUID_LOG=1`, 120 frames: the on-foot splashes and rings, which also run through
  `Player::splashes` and `spawn_splashes`). `BF_SCHEDULE_DUMP` of the final build against main's 082e13d is as its bullet below says (re-run: 18 schedules, `flood` the one new system, `hum` and `vehicle_hud::update` swapped): this fix adds no system, only a drain of the queue in `spawn_splashes`. The unit test
  `a_bow_waves_rings_all_lie_on_the_surface_and_its_jets_have_none` pins the queue's rule (the jets and the clouds in `sprays` over the surface by `BOW_LIFT` or more, only the wade rings in `splashes`, each at the surface, at any strength and
  with the hummer turned); the skipping itself (`without_rings`, `Pair::ring`) has no unit test, since it needs the game's effects: it is checked by the dumps above.
* **The creep stays modest** (the hummer started at (33.85, 9.97) facing the pond, `BF_TEST_VEHICLE_ENTER=0.5 BF_TEST_DRIVE="1.0,0.16,0" BF_TEST_MOVE_OBJECT=fv_hummer_0,0,33.85,9.97,187.0`, 190 frames): a throttle of 0.16 floods it
  at 10.47 s at 2.65 m/s (under `WAVE_FROM`): "floods at (56.67, 14.76, 9.01), moving 2.65 m/s" and no bow wave line. **Before against after: 190 of 190 identical, 0 differ**, in the chase view and in a side view (the stick at 9.0 s,
  190 frames), so a hummer rolling in at a walking pace has the hubs' splashes the game's rule gives and nothing more: sheets `creep_before_after.png` (frames 150, 157, 162 and 180) and `creep_side_before_after.png`
  (158, 162, 166 and 172).
* **Getting out of the flooded hummer, the A at 14.0 of the pond ride**: "the player leaves fv_hummer_0 after 13.00 s: A; the body comes out on the driver's side at (64.71, 14.55, 7.71) facing 2.5 degrees (**11 spots tried on the driver's
  side, 10 on the passenger's**), from (49.52, 15.24, 8.35), on the water: the surface 0.67 m over its feet, liquid type 1" (the count includes the dry spots that failed: the driver's ten, then the passenger's ten, then the first wet one
  taken; the numbers read 11 and 10 because the passenger's wet spots were never reached). **No splash at a midpoint** (the review's finding 2: the first build's hidden body wandered from its last dry place to the exit and
  splashed between them, a phantom splash at (57.06, 15.22, 7.58) in the tester's wreck recipe): the part entries are at the body's own feet, "tex part h_0e878ecd into liquid 0: a big splash at (64.89, 15.22, 7.62)" and "(64.55, 15.22, 7.63)"
  at 14.03, the other two parts too small to reach the surface, and no splash at any x near 57 (`put_down` clears the entries the teleport would have made; the wreck's `set_down` too). The door sounds there and Tex wades on the bed.
* **A flooded hummer destroyed with the player aboard** (`BF_DAMAGE_LOG=1 BF_SCENERY_LOG=1`, the pond ride's drive to 11.0, `BF_TEST_VEHICLE_DAMAGE=11.0,500,10`, 255 frames): the stall is the pond ride's (floods at 6.80, at rest at
  (64.40, 14.66, 10.14)). At 11.00 "500.00 of type 10 to fv_hummer_0 ... 100.00 -> 0.00 hit points, destroyed", and "the player leaves fv_hummer_0 after 10.00 s: the hummer was destroyed; the body comes out on the driver's side at
  (64.68, 14.53, 7.02) facing 2.5 degrees (21 spots tried on the driver's side, 20 on the passenger's), from (49.52, 15.24, 8.35), on the water: the surface 0.69 m over its feet, liquid type 1; health 115.0 of 115.0": beyond
  the wreck's reach, on the water. The blast starts at (64.41, 15.63, 10.10) with the player in it, "the player is put out of fv_hummer_0: health 115.0 of 115.0, spared its blast" (#649); Tex's parts enter at his own feet
  ((64.87, 15.22, 6.93) and (64.54, 15.22, 6.96), **no splash at (57.06, 15.22, 7.58)**) and he stands wading at 115.00 hp through the blast and the fire.
* **A trapped flooded hummer ends the ride, the driver is not kept in it** (the review's finding 1: `BF_TEST_VEHICLE_WALLED=1`, the pond ride's drive, `BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=14.0`, 230 frames): at 14.00
  "fv_hummer_0: A, the hummer is flooded and no spot at either door has ground to come out on, even a steep or far one on the water: the ride ends and the body stays where it is parked" and "the player leaves fv_hummer_0 after 13.00 s: A;
  the body stays where it is parked, at (49.52, 15.24, 8.35)"; the frames after show the camera back on the body (`walled_exit.png`, frames 205 to 229: the first two are the ride's view of the hummer on the water, from frame 212 (14.20 s) the
  camera is behind the soldier standing on the bank where the body was parked, with his own HUD and radar). The same hook with a **dry** hummer (the S-curve's first four legs, `BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0"`, A at 7.0, 150 frames) is refused as before: "A refused, no clear ground at either door (the driver's side 10 spots tried, the passenger's 10): the player
  stays in". No recipe on sdm_e10 puts a flooded hummer where it has no ground at both doors (the pond's bed has ground at both), so the hook stands in for the trap and the rule is unit-tested (below).
* **The product owner's rule, a hummer stopped in the shallows** (`BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.75,-1,-1;6.0,-1,0;7.7,0,0" BF_TEST_VEHICLE_LEAVE=9.0`, 180 frames): braked to a halt with the hubs still out (no "floods"
  line in either run). **Main's 082e13d refuses the press** ("A refused, no clear ground at either door (the driver's side 10 spots tried, the passenger's 10): the player stays in"); **this build sets the body down on the water**:
  "the player leaves fv_hummer_0 after 8.00 s: A; the body comes out on the driver's side at (55.42, 14.77, 8.14) facing 2.3 degrees (11 spots tried on the driver's side, 10 on the passenger's), from (49.63, 15.23, 8.36), on the
  water: the surface 0.45 m over its feet, liquid type 1". The two runs differ from frame 134 (the press) on, as they should. **A shallow rim changes nothing else** (`BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.75,-1,-1;6.0,-1,0;7.9,-1,0;9.5,0,0"
  BF_TEST_VEHICLE_LEAVE=12.0`, 240 frames, driven in and reversed out): no "floods" line and **240 of 240 frames identical to main's** (0 differ).
* **A dry ride is as it was**: the #639 listening recipe's S-curve (`BF_SOUND_LOG=1 BF_VEHICLE_LOG=1 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" BF_TEST_VB=36,14.0`, 255 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): `capture_diff.py frames` against main's 082e13d, 255 compared, **0 differ**; no flood line. **A dry wreck**
  (`BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VEHICLE_DAMAGE=3.0,500,10`, 120 frames): 120 compared with main's, **0 differ**, the rider out at (46.94, 16.94, -28.45) as on main.
* **No hummer starts flooded**: the eight maps with hummers (e10, e16, m03_c, m08_a, m08_b, mp8, sdm_e10 and sdm_m03, 25 frames each, `BF_VEHICLE_LOG=1`): no "floods" line (1, 2, 2, 8, 6, 4, 1 and 1 hummers).
* **`BF_SCHEDULE_DUMP`** against main's 082e13d, sorted, 18 schedules compared: `VehicleUpdate` 13 systems become 14 with `SCHED VehicleUpdate 13 bf_play::vehicle_liquid::flood` the one new line, and `vehicle_hud::update` and
  `vehicle_sound::hum` trade numbers (10 and 11); no other line changes, and no second `apply_deferred` (with plain `after` there was one, which is why the two edges are `after_ignore_deferred`). #557's crash, control, ram and
  run-over systems keep their places before it.
* **Tests**: `cargo test -q`: the library's 175 (2 ignored) and the demo's 1108 (1 ignored) pass, among them the ten of `play_vehicle_liquid.rs` (a hub is under where the surface is over it; the drag grows with the hubs and the
  speed and never reverses at any step; a hummer at 11 m/s is stopped in 1 to 5 m in 1.5 s at 15 and 60 Hz; a hub rings when it has moved and the time has passed; a flooded hummer's engine is dead and another's is not; **a new
  map starts with no hummer flooded** (`forget`, the latch's reset on the map's end, the review's nit); the bow wave grows with the speed from a jog to a run and is none under 3 m/s; the wet line runs along the nose and both flanks;
  a flank throws a fan of jets and the nose one; **a bow wave's rings all lie on the surface and its jets have none**: round 3's) and, in play_vehicles.rs, `the_water_is_the_last_resort` (the dry spot is taken first, the wet one only where none is dry), `the_last_floor_takes_what_the_first_two_refuse`
  (the third pass takes a spot on a steep or far floor and the flooded hummer is never refused), `a_flooded_hummers_driver_is_not_kept_in` (finding 1: no spot at all ends the ride with the body parked, and a dry hummer
  keeps its refusal) and `a_wrecked_hummer_in_water_puts_its_rider_out_on_the_water` (the same for a wreck's rider: beyond the reach before the hull, dry before wet, the other side's water, and none where there is no ground).
  `cargo build --bins`: no errors, no warnings.

#### Guessed, not done, found

* **Guessed**: every rule in the tables. The hub as the depth (a hummer in a pool just under its hubs is "shallow"), the drag's two numbers, the latch, the four hubs' share, the engine's silence and
  the choice to refuse re-entry rather than leave a dead engine to sit in; the bow wave's numbers (the 3 and 12 m/s, the 0.1 s, the nine points, the leans of 30 and 35 degrees, the fan's five leans and heights, the 0.5 m lift,
  the 13 mm nudge: all fits by eye on the chase camera's frames, none from the game); the flooded hummer's last floor (3.5 m, any slope); and which pair of an effect is its ring (`Pair::ring`: the appearance's
  texture is `white-ring.tga`, so `without_rings` leaves out the pairs that have it): an inference from the jet's and the cloud's dumps, where it drops pair 0, the ring, and keeps pair 1, the spray, not a flag the game stores. **The texture is not
  the liquids' alone**: 26 effects of common.tgz's ALE library have an appearance that draws it (`tools/ale_tool.py effects`), among them the bubbles of env_il_bubbles and env_il_raybubbles, powerup_spawn, teleport and tracer_snipe, so the flag means
  "draws white-ring.tga" and `without_rings` is for an effect whose pairs with it are known to be its rings (the jet's and the cloud's here: a dump first). The product
  owner's to change.
* **#1003, guessed**: the wading drag's numbers (`WADE_*`), which give the speeds above, and its giving way up a slope; 2.41 m as the hull's top (the cab's drawn roof and roll bar, measured on the model: not the collision mesh's 2.27 m, not the aerial's 2.89 m) with the 5 cm of
  `TOP_LEVEL`; the hub's 0.1 m `HUB_OUT`; the slower waves of a wade. **Limits** (#1003): a wading hummer comes to a bank slower than a dry one, so a steep bank that a dry one only just gets over can still stop it: of the 1,580 climbs a dry one makes in the physics test (45 banks 0.8 to 4 m high and up to 61 degrees,
  0 to 40 degrees off square, its front wheels from the foot to 4 m before it), 4 stick in 1 and in 1.5 m of water, 8 in 2 and 9 in 2.35, all of them slanted climbs of five banks of 40 to 61 degrees. Driven in the game with a run-up it can stop on a straight climb too: on a bank of 43 degrees, 2.4 m high, taken straight on, it rests on the crest in 1 to 2.35 m of water where a dry one, at more than twice the speed, goes over (13 of the round 2 test's 132 wet climbs stuck, all with a run-up; every climb from a standstill that works dry worked). Backing off while steering gets it out. A hummer on its side in 2.41 to 3.45 m of water can be righted and floods as it lands; one on its roof has its hubs in the air until 1.7 m, so it makes no splash, ring or drag in less.
  A plunge can fill the particle budget (`MAX_PARTICLES`, 3000 over all the effects): `BF_ALE_LOG` has 2,900 alive 1.1 s after one at 12 m/s and all 3000 for about 0.4 s of one at 16 m/s, when any other effect's new particles are left out; a steady wade at 6.7 m/s in 0.7 m of water keeps 800 to 1000. **Not done, found** (#1003): sludge and toxic waste don't flood a hummer (the ticket's words), though the game's data has them burn the people in them, and the riders of a wading hummer are
  burnt as anyone in them is (and so is the driver since 2027-01-01, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt); the rest of liquid damage to those aboard is #713's). A driver who gets out where the water is over his head stands on the bed under it (Reloaded has no swimming). The AI drives no hummer yet, so its deep-water route
  (#665) wasn't run; live play, the sound by ear and a hummer in a liquid on an sdm map other than sdm_e10 weren't checked.
* **The product owner's rules, recorded**: getting out into a liquid is allowed for any hummer, flooded or not (so the shallow stop before flooding puts the driver on the water where main refused: the shallow-rim recipe under Verified); the bow
  wave is as big as the pond ride's frames show it (the owner's call on how big).
* **How the effect system lets a spawn grow** (asked in the review): it does not, by size or count. A splash is one entry of `Player::splashes`, a place and rotation, the effect's hash and its user parameter (play.rs `spawn_splashes`
  and `spawn_once`; a spray that is to make no ring is an entry of `Player::sprays`, the same record, spawned by `spawn_effect` with `AleEffect::without_rings`); the effect runs its own emitters' counts and sizes (ale_fx.rs `game_count`; a non-recorded effect ignores the entity's scale), seeded from where it starts (x 977 + z 131, cut to a whole number). The cone is
  upright about the spawn's +y, so a **rotation** tilts a spray. The **user parameter** (0 to 1) picks between curve variants an effect stores at sparam 0 and 0.973 (ale_fx.rs `by_sparam`): the water's big splash has two (its puff rate
  118 to 178 a second, its speed 1.6 to 2.3 m/s, its ring 1.5 times as large) and the jet has none that show (it leaves at 3.5 m/s at 1.0, its curve's first key). So a bigger splash is made of **more spawns**: how many, where,
  tilted how, and at what parameter, which is what the bow wave does (1058 jet puffs, 268 particles of the big splash and 386 of the wade effect, about 1,710, for the pond ride's plunge, under the 3000 live particles the demo allows). **A ring is born where its effect starts**,
  flat in the effect's frame (the ring pair's appearance particle transform), so a spray spawned raised hangs its ring in the air: the jet's and the cloud's did, a column of them along the flank (round 3). That is why the bow wave spawns
  those two without their ring pairs and rings the surface with the wade effect, at the surface, instead.
* **Not done** (the ticket's out of scope): floating, boats, damage from water and the lava and acid factors (the game queues a liquid's damage for objects too, `ltype+0x1c8` h_06f6a40d at FUN_00221af0 0x221c11: a
  follow-up if the owner wants it), passengers (since done: #561, whose riders get out by the same passes, [below](#vehicles-9-squad-mates-ride-along-561)). A liquid of another type than sdm_e10's (lava, acid) floods a hummer the same way, with its own splash effects: not run. A **passenger-side exit** was not run in the
  game either (no recipe has the driver's side blocked and the other open); the unit tests cover it (`the_water_is_the_last_resort`, `a_flooded_hummers_driver_is_not_kept_in`). **A real trap** (a flooded hummer with no
  ground at either door) was not staged: the pond's bed has ground at both, so `BF_TEST_VEHICLE_WALLED` stands in for it, and the rule is unit-tested. **A liquid moved by the editor (#625) onto a parked hummer does not
  flood it until the hummer moves**: `flood` looks at a hummer when it has moved since its last look (and once at the start), and a hummer put under a liquid without being driven (the editor's move) is
  seen when it next moves or is driven; `BF_TEST_MOVE_OBJECT` keeps the placement's height, so on sdm_e10 the hummer hovers 1.7 m over the pond and nothing ran it. The **level reload** (the latch's reset on the map's end) was
  not reachable from the demo's hooks (`BF_TEST_LEVEL` does not switch maps): `a_new_map_starts_with_no_hummer_flooded` is its unit-level check. `out_of_wreck`'s wet pass (a character other than the rider, whom a wreck's
  doors overlap in a liquid) was not run: it needs the arena, and no run stands one there.
* **Not checked: the bow wave at the live frame rate, and by ear.** (1) The wave's timer is set to `now` when a wave bursts (`flood` in play_vehicle_liquid.rs, `*waves = Some((now, n))`), not advanced by
  `WAVE_EVERY`, so a wave comes at the first frame at or after 0.1 s since the last: every second frame at the captures' fixed 15 fps (0.133 s, 7.5 a second: the eight waves, and the 1058 jet puffs, 268 particles of the big splash and 386 of the wade effect, about 1,710, measured
  above) but every sixth or seventh at 60 fps (0.1 to 0.117 s, 8.6 to 10 a second). **Live play gets up to a third more waves than the captures measured**: by that arithmetic about 1410 jet puffs, 360 particles of the big splash and 520 of the wade effect, about 2,300 for the
  plunge (a little less, since the hubs' own splashes and wake rings don't come with the waves), under the 3000 alive at once the demo allows (births, so an upper bound; about 700 would be left for the rest of the scene), but not run at 60 fps; and each wave's strength is the speed's at its frame. Advancing the timer by `WAVE_EVERY` (a catch-up) would make the rate the clock's and not the frame rate's: a
  follow-up if the owner wants it. (2) **The first wave's extra splash sounds were never heard**: every run was muted (`BF_MUTE=1`). `BF_SOUND_LOG` shows them queued (6.87 s of the pond ride: two more big-splash sounds, at the nose
  and the front left flank, gains 0.08 and 0.10 at 12 m, beside the hub's own 0.10; the front right flank's point was not in the liquid yet), so whether two or three at once sound like a plunge or like a clatter is unchecked by ear.
* **Found, not in scope**: (1) The hummer's model draws as a near-black silhouette in sdm_e10's swamp light, on main too; not looked into. (2) `spawn_once` (play.rs) seeds an effect from x 977 + z 131 cut to a whole
  number, which is 0 for any spot where that is negative (the cut saturates), so on a map with such a pond every splash there draws the same particles (the muzzle flashes had the same fault and were fixed, play.rs
  near `seed` at the muzzle; this one wasn't): the bow wave's 13 mm nudge between a fan's jets cannot help there. sdm_e10's pond is at positive x and z. (3) The refusal's log line (play_vehicles.rs, `A refused, no clear ground at either door (the driver's side 10 spots tried, the passenger's 10)`) printed `SPOTS.len()` per side, but since
  this ticket a refused press has tried both passes (dry, then wet), 20 per side: the text was a log string, left as it was here (the reviewer's round 2 nit). **Fixed by #635**: "A refused, no clear ground at either door or round the hummer (20 spots tried at each door and N round it, dry and then on the water)".

### Vehicles: a tilted or overturned hummer (#635)

**The game has nothing like it: every rule and number here is the demo's own, invented.** The game drives no vehicle (Vehicles 3), so none tips
over and nothing rights one. The demo's driving could leave a hummer across a steep bank, on its side or on its roof, and its exit spots, laid out in
its own tilted frame, were up in the air or down in the ground on both sides: A was refused (or, across a bank, the body was set on the hummer's own
roof) and the player could be stuck in it for good. This ticket (a follow-up of #555, under the vehicles epic #552) measures the exit level with the
world, adds the spots round the hummer as a last resort, says a refusal on the HUD, and rights an overturned hummer. **The product owner's decision
(2026-12-10): an overturned hummer is righted by a button press, not by itself after a delay.** Each invented value is said to be one where it stands in
the code, and is in the table below.

`src/bin/play_vehicle_righting.rs` is the righting: what is offered and asked (`Righting`, `Offer`), the turn and where it lands (`Flip`, `upright`,
`MAX_SHIFT`, `SHIFTS`, `NO_ROOM`), where an overturned hummer would stand once righted (`upright_pose`: what lava floods it by), who a landing sets down
(`clear_the_landing`), its numbers and its hook; its `plugin` adds the resource and nothing else. The rest is in the ride's existing systems, so **no
system is added** (`BF_SCHEDULE_DUMP` is main's, line for line): play_vehicles.rs (the level measure, `Footprint` and `Rest`; the spot handed to the
ground test, `Spot`; the spots round the hummer, `Footprint::round`, `exit_round`, `round_avoiding`, `exit_round_among`; the passes in
`exit_dry_or_wet`, `exit_passes`, `exit_wrecked_dry_or_wet` and `out_of_wreck`; `near_hull`, `out_of_hull` and `HULL_SLACK` for a landing; the
messages `NO_GROUND` and `FLIPPING` and `MESSAGE_FADE`; Y read in `control`, at the wheel), play_driving.rs (`Car::right`, the landing's room, `room`,
`box_meets`, `ROOM_SLACK`, `RIGHT_GATHER`, the turn played in `Car::advance`, `Car::calm`, `Car::only_dead`, `first_drive`, `RIGHT_REACH`, the offer
kept in `drive`, for the driver alone, `Landing`; a hummer being righted counts as rolling, `set_rolling`), play_vehicle_liquid.rs (`flood`: an
overturned hummer's hubs), play_vehicle_wreck.rs (`wreck` waits for a turn's end; `set_down` shared), play_vehicle_hud.rs
(the second line, `RIGHT`, `Lines`, `paired`), play_turret_hud.rs (`lines_place` shared) and play.rs (the module, its plugin, `end_play`'s
`leave_map`). It relies on the game's HUD message line (FUN_000bcfe0, 3.0 s, and its 0.5 s fade at 0xb33b0) and the turret's two lines' layout (0xca980's
0xcabc9-0xcac7d, the 25-unit gap at 0x3a5030): rows in [code-map/hud.md](../code-map/hud.md) and [code-map/constants.md](../code-map/constants.md).

#### What the real game does

Nothing. No vehicle is driven, none tips over, none is got out of: the hummer is a placed object no rule of the engine moves (Vehicles 2 and 3). Of the
game the demo takes only the HUD's message line (its 3 s and its fade) and the turret's two glyph lines (their place, and Y as the second line's button).

#### What is the demo's own

All of it, **invented**:

| What | The rule | Where the number is from |
|---|---|---|
| Measured level | a hummer whose up is more than 1 degree off the world's (`LEVEL_UP`, cos 1 degree) has its exit spots, the prompt's reach and ring and the body riding along laid out in a frame turned about the world's up alone, at its origin, its z along the hummer's length (along its width where the length stands more than 45 degrees from level: on its nose), its footprint the box round the hull's eight corners in that frame (`Footprint`). Within 1 degree the hummer's own frame, as before, so a hummer standing level comes out to the bit where it did | 1 degree: within it the box and its ground move under 4 cm (the hull's 2.26 m height x sin 1 degree) |
| The ground it rests on | the plane of the face of its box whose outward normal points the most down (the floor pan on its wheels, a flank on its side, the roof on its roof) and the height of the box's lowest corner (`Rest`). A spot's floor is taken where it is within `LEVEL_WITH` (1 m) of either: the plane's height at the spot (a bank's own height there) or the lowest corner's (a hummer propped on a rock, its pan's plane in the air) | `LEVEL_WITH` and `FLAT_ENOUGH` as before (Vehicles 2) |
| The driver's door | the frame's -x side, as an upright hummer's, but the +x side for a hummer past its side (on its roof: the door faces the other way across the ground) | where the door faces |
| The door's point | `DOOR_UP` (1.2 m) over the higher of the spot's two heights, where the line to the body's chest starts, so it never starts in the ground; the prompt's ring too | `DOOR_UP` as before |
| Round the hummer | where neither door has a spot, dry or on the water, two rows round the footprint (`OUT` 0.7 m and `OUT_FAR` 1.2 m out): along both sides past the doors' own stretch, across both ends and off the four corners, at most `ALONG` (0.6 m) apart, nearest the driver's door first, dry before wet (`Footprint::round`); the body faces away from the hull's nearest point and the camera looks back at it. A wreck's rider gets the same round the wreck's reach, and a character the wreck overlaps the same nearest itself | the ticket's "or any clear spot round it"; the doors' spacing |
| The passes | the doors dry, the doors wet (#650), round dry, round wet; for a flooded hummer then the doors and round on its last floor (#650's `Floor::Last`); a wreck's rider: beyond the wreck's reach then the hull's, dry then wet (#559, #650), then round the wreck's reach, dry then wet. The prompt (`exit_anywhere`) and the body riding along (`exit`, dry only) ask the same | #650's order kept: the water at a door before the dry ground round the end |
| A refusal said | "No clear ground to get out on." on the HUD's message line for 3 s (`NO_GROUND`, the game's message time); an A while the hummer is being righted, "Cannot get out while the hummer flips." (`FLIPPING`), which stands while the turn runs (its time left is held at the 3 s meanwhile, so it doesn't run out on the line's own clock, the editor's, where the map editor's freeze, #192, stands the turn; the freeze's switch puts its own message on the line, though) and is cut to its last 0.5 s (`MESSAGE_FADE`, the line's fade) once the turn is over; a Y that finds no room for the hummer upright, "No room to flip it upright." for 3 s (`NO_ROOM`: the row "Where it lands") | the English is the demo's |
| Overturned | its up more than 45 degrees from the world's (`OVERTURNED`, cos 45 degrees) | the tyres' grip (`GRIP` 1.0) holds a hummer on no steeper slope, so past it a hummer at rest is not on its wheels |
| Offered | to the driver alone (the player at the wheel: the controlled character is the body parked in the driver's seat, `parks`; a character riding in another seat, #561's, is neither shown the line nor rights the hummer): overturned, not flooded (its engine is dead for good, #650; when an overturned hummer floods is the next row), not being righted, and calm (slower than `HOLD_SPEED` 0.3 m/s and turning slower than `CALM_SPIN` 0.3 rad/s, or asleep, or never driven) for `SETTLE` 0.5 s; a throttle held with the wheels in the air leaves it calm. Once offered it stays offered through a stir shorter than `STIR` 0.5 s | `SETTLE` is `SLEEP_TIME`, so the offer doesn't flicker at the top of a bounce; `STIR` is the same number: the first push of the throttle on an overturned hummer never driven makes it drivable where it lies, and its body settles 4.5 cm onto the ground in that frame, at 1.2 m/s (the review saw the line go for 0.53 s) |
| In shallow water | **the product owner's decision (2026-12-10): righting in shallow water is allowed; only deep water floods a hummer for good.** Since #1003 an overturned hummer floods in water, sludge or waste when none of it shows as it lies (play_vehicle_liquid.rs `body_top`: over about 3.45 m of it on its side, 2.26 on its roof), so one that tips over in water it can stand in is offered, righted and driven off. One on its side in 2.41 to 3.45 m is offered too, and floods as it lands, its roof under then; one on its roof in 2.26 to 2.41 m has flooded, though its roof would show by up to 0.15 m once righted. **Lava** floods it where its hubs would be in it once righted (`upright_pose`: upright on its heading with its middle where it lies, its wheels on the height of its lowest corner), 0.57 m of it, on its roof with its hubs in the air too. (#635 looked at every liquid so, by the hubs, and #1003's first build by the hull's top; but past 45 degrees that took a hummer climbing a bank on its wheels for one lying over, and looked for its hubs inside the bank.) A hummer being righted is not looked at until it has landed | the first build looked at the hubs where they were: a hummer on its side has its lower two 0.27 m over the ground (the hull's half width 1.72 m less the axle's 1.45), under the surface of the 0.3 m or so of water the staging stops in (Verified), so tipping over there killed the engine for good (the review's finding) |
| The button | Y (VB 10: Q, the pad's Y), a press, at the wheel of a ride that goes on: "[Y] to flip it upright." (`RIGHT`) stands beside "[A] to get out." while offered, the pair placed as the turret's two lines (`lines_place`: centred, 25 units apart), at x 176 and 308, 107 and 155 units wide, the A glyph clear of the radar's bottom portrait; the leave line alone stays where it was. The parked body's own Y (its weapon switch) is off aboard as all its controls are | the turret's second button (its "[Y] to self-destruct."), the one the driving leaves free (A gets out, L3 the horn, the sticks and the triggers drive); "to flip the hummer upright." put the A glyph at x 134, on the radar's portrait (the first build's frames) |
| The turn | kinematic, not the physics (`Flip`): over `FLIP_TIME` 1.2 s the hummer is turned from where it lies to upright on its heading (`upright`: its front's heading across the ground, or its width's for one on its nose), about its hull's middle, eased in and out (smoothstep), the middle on the straight line between and lifted `FLIP_LIFT` 0.3 m x sin(pi x the share gone), and raised more wherever a corner of its box would go under the lower of the ground it lay on and the ground it lands on. It is let go `FLIP_DROP` 0.05 m over where it lands (the next row), and from the next frame its physics drops it onto its springs: it drives at once. A never-driven hummer is made drivable for it (`first_drive`); a move by another during it (the map editor, a hook) drops it. The turn itself meets nothing: at the half way its box reaches 0.94 m wider than it lay (the corners of its 3.45 x 2.26 m section are 2.07 m from the middle), through what stands that near | all invented: slow enough to read as a roll back over, quick enough not to keep the player waiting; the hop and the drop are small |
| Where it lands | upright on its heading with its middle where it lay across the ground, on the highest ground under its four wheels. Each wheel's ground is looked for straight down from a wheel's radius (0.571 m, the model's) over the ground the hummer lay on there (`Rest`: the plane of the face of its box it lies on, or its lowest corner where that is higher) to `RIGHT_REACH` 2.3 m under it, so what stands higher than a wheel's radius beside it (a wall's top, a crate's, another hummer's roof, an overhang) is not ground; where no wheel has ground, its lowest corner's height. Its body's box there has to have **room**: no face of the world reaching more than `ROOM_SLACK` 0.05 m into it (`room`: the box-against-triangle test, `box_meets`, on the faces its body would meet). Where it has none the landing is moved across the ground, every `SHIFT_STEP` 0.1 m up to `MAX_SHIFT` 1 m, across the hummer first, then along it, then the diagonals (`SHIFTS`), and the nearest with room is taken; where none has, **Y is refused**: the hummer lies as it was, the offer stays and the message line says "No room to flip it upright." (`NO_ROOM`) | the first build looked from 2.3 m over each axle, and set a hummer lying beside a wall down on the wall's top (the review's and the tester's finding); upright the hummer is 3.45 m wide and on its side 2.26 m, so one lying flush against a wall has to move 0.6 m, and 1 m leaves 0.4 m to spare |
| Destroyed during the turn | the turn plays out to where it lands before the hummer is dropped from the drive (`drive`: `Car::only_dead`), and its wreck (#559) waits for the turn's end (`wreck`: `Driving::flipping`), so the wreck is put in where the hummer lands and lies as a hummer at rest does. The rider is put out and the blast starts at once, where it was destroyed, as for every death | the first build put the wreck in where the turn stood when it was destroyed, balanced on an edge (the review's finding) |
| Who it lands on | a character (the controlled one unless it is the body parked in the ride, the squad's members, the map's own) whose body reaches more than `HULL_SLACK` 0.1 m into the landed hull's box is set down beyond the hull, on the side it is nearer to, then round it (`clear_the_landing`: `Vehicle::near_hull`, `out_of_hull`, the wreck's doors' rule and its `set_down`). **A guard that no staging reached**: the characters' own collision pushes a body out of the hull's as it turns into it (Verified) | the review's finding: a squad member standing against the lying hull |
| Meanwhile | A is refused (the body would be set down where the hummer turns to), the hummer counts as rolling (nobody gets in), nothing it meets is hurt (no speed), and no liquid floods it | |

* **Why the level frame.** A hummer resting across a 34 degree bank has its own frame's spots, 0.7 m beyond its tilted sides, on the bank 1.35 m under and over
  its origin's height (the far row more), and the floor test took only a floor within 1 m of the origin's height: no spot had ground but, on the downhill side, the
  hummer's own roof, whose edge overhangs the near row there 0.94 m over the origin, and main set the body on it (Verified). Laid out level, beyond the footprint,
  and measured from the bank's own height there, the downhill door's first spot is taken. On its side or roof the hull's footprint is its height across (2.26 m)
  or its width, and the spots stand on the ground beside it, where its own frame's were up in the air or down in the ground.
* **What is unchanged.** A hummer within a degree of level, so every ride on flat ground, has its spots, its prompt's reach and ring and the body riding along to the bit
  as before; the doors' spots, their order and their tests (`ground_at`: the body's room, the line from the door, no liquid on the dry pass) are #554's and #650's.

#### Test hooks

* **`BF_TEST_VEHICLE_RIGHT=<s>[;<s>...]`** (new, play_vehicle_righting.rs): presses Y at those sim times, each once; nothing under a cutscene (spent, logged), as
  the button. `BF_TEST_VB=10,<s>` is the same press by its button (the button: under the test tools'
  free camera or the map editor's flight it is held, Q being the camera's down, and only this hook presses, #680). It rights the ridden hummer when the righting is offered and does nothing otherwise
  (`BF_VEHICLE_LOG` says why: "nothing, the hummer is on its wheels", "... is still moving", "... is flooded: its engine is dead for good", "... is being righted already",
  "... the player isn't at the wheel of a hummer that drives"); a press that finds no room for the hummer upright is refused ("no landing within 1 m of where it lies
  has room for it upright: it stays as it is; the message line says "No room to flip it upright."").
* **`BF_TEST_VEHICLE_WALLED=doors`** (new value): walls the doors alone, so the spots round the hummer are tried as the world has them, as for a hummer in a
  passage as narrow as itself (`Vehicle::exit_round_among`). `=1` (#650's) walls them too now: the press finds no ground at either door or round the hummer.
* **`BF_TEST_VEHICLE_ROLL`** (#559's) stages an overturned ridden hummer: 90 on its side, 180 on its roof.
* `BF_VEHICLE_LOG=1` adds: the survey's "tilted D degrees" for each hummer; "comes to rest at [..] heading H, tilted D degrees"; "is overturned and still: the
  righting is offered ("[Y] to flip it upright.")", "the righting is no longer offered (why)"; each press ("BF_TEST_VEHICLE_RIGHT: the hummer is to be righted",
  "Y: ..."); "is being righted: from [..] to upright at [..], over 1.2 s", with "(moved D m across the ground for room)" where its landing was moved; "is on its
  wheels again at [..]: its physics takes it from here"; for one destroyed on the way, "is destroyed while it is being righted: its turn plays out to where it lands, and
  its wreck is put in there" and "has landed at [..], destroyed: it is let go there"; "lands where <who> stands (feet [..]): set down at [..]" (or "no spot round it has
  ground: it stays") for each character a landing sets down; "A refused, the hummer is
  being righted: the player stays in; the message line says ..."; "A refused, no clear ground at either door or round the hummer (20 spots tried at each door and N
  round it, dry and then on the water): the player stays in; the message line says ..." (the count #650's review asked for); "the body comes out round the hummer,
  on its <side> side at [..] ... (20 spots tried on the driver's side, 20 on the passenger's, N round it)"; and the prompt's and the hook's refusal "no clear ground
  at either door or round it to come out on".
* Used with them: `BF_TEST_VEHICLE_ENTER`, `BF_TEST_VEHICLE_LEAVE`, `BF_TEST_DRIVE`, `BF_TEST_MOVE_OBJECT`, and the map editor (`--edit`, `BF_EDITOR_EDIT`,
  `BF_TEST_PLAY`) to put a hummer on a bank; `BF_VIEW_AT` holds a camera after the ride (it doesn't move the ride's own view).

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1 BF_VEHICLE_LOG=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), sdm_e10, the final build against
`bf_main/bf_play_6c1cf45.exe` (main) where a comparison is said. "The open-ground ride" is #639's start: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0`. The sheets named are in the developer's scratchpad (`t635dev/`), not the repo.
* **Across a steep side bank** (the map editor puts the hummer on the bank west of the hangar: `--edit`, `BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,moveto,44,-110,1.5;1.2,turnto,0"
  BF_TEST_PLAY=2.0,start BF_TEST_VEHICLE_ENTER=4.0 BF_TEST_DRIVE="4.5,0,0.01;5.0,0,0" BF_TEST_VEHICLE_LEAVE=8.0 BF_VIEW_AT="44,29,-123,180,-12"`, 150 frames; the touch of
  steering wakes it): it slides and "comes to rest at [44.160, 26.289, -110.031] heading 0.09, tilted 34.0 degrees" (6.33). The A at 8.00: **"the body comes out on the
  driver's side at [40.77, 24.22, -110.38] facing 90.1 degrees (1 spots tried on the driver's side, 0 on the passenger's)"**, downhill, 2.07 m under the hummer's
  origin. **Main**: "the body comes out on the driver's side at [42.15, 27.23, -111.14] ... (3 spots tried ...)": 0.94 m over the origin, on the hummer's own roof
  (the first floor under its third spot, looked for from 1 m over the origin, was the roof's edge overhanging the downhill side). `final_slope_sheet.png`: frames 75 and 100 the hummer on the bank with "[A] to get out." alone (34 degrees is not
  overturned), 121 to 149 Tex standing at its downhill flank by the tree with "Hold [X] to drive the hummer." and the ring on the hull (offered again: it has an
  exit); `slope_main_sheet.png` main's.
* **On its side** (the open-ground ride, `BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_LEAVE=4.0`, 90 frames): turned at 2.00 ([20.20, 16.93, -23.00] to [19.05,
  18.65, -22.90]), offered at 2.47; the A at 4.00: "the body comes out on the driver's side at [22.05, 16.88, -22.74] facing -85.0 degrees (1 spots tried on the
  driver's side, 0 on the passenger's)". **Main** refuses: "A refused, no clear ground at either door (the driver's side 10 spots tried, the passenger's 10): the
  player stays in". `final_side_leave_sheet.png`: 38 and 55 the hummer on its side with "[A] to get out.  [Y] to flip it upright.", 61 to 89 Tex beside it, the
  prompt and the ring on it.
* **On its roof** (`BF_TEST_VEHICLE_ROLL=2.0,180`, the same): turned to [20.18, 19.21, -23.00], offered at 2.47; the A at 4.00: "on the driver's side at [17.81,
  16.88, -22.37] facing 95.0 degrees (1 spots tried ...)": on the other flank across the ground from the upright hummer's driver's door, the door being upside down.
  Main refuses as on its side. `final_roof_leave_sheet.png`.
* **Righted from its side** (`BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_RIGHT=3.5 BF_TEST_DRIVE="6.0,1,0;8.0,0,0"`, 150 frames): at 3.53 "BF_TEST_VEHICLE_RIGHT:
  the hummer is to be righted" and "is being righted: from [19.053, 18.652, -22.900] to upright at [20.200, 16.930, -23.000], over 1.2 s" (the Y line goes at once);
  4.67 "is on its wheels again at [20.200, 16.930, -23.000]" (where it was placed before the roll); 5.67 "comes to rest at [20.200, 16.878, -23.000] heading
  -175.00, tilted 0.1 degrees"; the throttle from 6.0 takes it to 9.50 m/s at 7.53. `final_side_right_sheet.png`: 38 the pair of lines, 53 to 68 the turn (the
  hummer rolling back over, up off the ground at the half way), 72 on its wheels, 90 to 149 driven off.
* **Righted from its roof, with an A during the turn** (`BF_TEST_VEHICLE_ROLL=2.0,180 BF_TEST_VEHICLE_RIGHT=3.5 BF_TEST_VEHICLE_LEAVE=4.0 BF_TEST_DRIVE="6.0,1,0;8.0,0,0"`,
  150 frames): righted from [20.182, 19.211, -22.998] at 3.53, on its wheels at 4.67, at rest 5.67 tilted 0.1 degrees; the A at 4.00: "A refused, the hummer is being
  righted: the player stays in; the message line says "Cannot get out while the hummer flips."". `final_roof_right_sheet.png`: the message over the hummer from frame
  61 (4.07 s) through the turn, faint at 75 (5.00 s, its fade once the turn is over) and gone at 79.
* **Driven, rolled, and righted by the button** (the open-ground ride, `BF_TEST_DRIVE="1.5,1,0;2.5,0,0;8.5,1,0;10.0,0,0" BF_TEST_VEHICLE_ROLL=5.0,90 BF_TEST_VB=10,6.5`,
  180 frames): rolled at 5.00 while still coasting (2.30 m/s at 4.93: "was moved by another: taken up at [20.305, 18.320, -8.101]"), offered at 5.47, at rest
  on its side at 5.53 tilted 87.5 degrees; **"Y: the hummer is to be righted"** at 6.60 (the button's press, VB 10, from `BF_TEST_VB=10,6.5`); righted from [20.283,
  18.460, -8.092] to [21.428, 16.930, -8.199], on its wheels at 7.73; the throttle from 8.5 takes it to 10.06 m/s at 10.00. `final_driven_right_sheet.png`.
* **A refused leave says why** (the open-ground ride, `BF_TEST_VEHICLE_WALLED=1 BF_TEST_VEHICLE_LEAVE=3.0`, 90 frames): "A refused, no clear ground at either door or
  round the hummer (BF_TEST_VEHICLE_WALLED): the player stays in; the message line says "No clear ground to get out on."": the line over the hummer from frame 46
  (3.07 s), fading at 85 (5.67 s), gone by 89. `final_walled_sheet.png`.
* **Round the hummer** (`BF_TEST_VEHICLE_WALLED=doors BF_TEST_VEHICLE_LEAVE=3.0`, 90 frames): "the body comes out round the hummer, on its driver's side at [22.76,
  16.88, -21.50] facing -85.0 degrees (20 spots tried on the driver's side, 20 on the passenger's, 1 round it)": the first spot round it, on the driver's flank 0.7 m out
  and 1.3 m toward the front from the doors' first spot ([22.64, 16.88, -22.79]), past the doors' own stretch. `final_walled_doors_sheet.png`: 46 to 89 Tex standing at the hummer's flank.
* **Against main, where nothing is tilted** (`capture_diff.py frames`): the ride in and out of the garage (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VEHICLE_LEAVE=3.0`, 75 frames), a walk past the hummer to the garage door (`BF_TEST_GOTO=47.2,-27.8,58,-28.5`, 120), the dry
  wreck (`BF_TEST_GOTO=47.2,-27.8,47.2,-27.8 BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_VEHICLE_DAMAGE=3.0,500,10`, 120: the rider out at [46.94, 16.94, -28.45] as
  on main) and #557's run-over (`--test`, the open-ground ride with `BF_TEST_DRIVE="1.5,1,0;4.8,-1,0" BF_TEST_NPC="0.5,brutus,enemy,frozen,23.0,9.0"
  BF_TEST_FREECAM="0.3,29.5,19.8,12.0,90,-10;5.0,29.5,20.5,24.0,90,-12"`, 105: the same hit at 4.73, 14.60 m/s, 184.0 NORMAL, thrown as on main): **0 differ** in each
  (the garage and the wreck re-run on the final build; the walk and the run-over ran on the build before its last change, `FLIPPING`'s fade and the refusals' log
  words, which none of these runs reaches).
* **Against main, where a hummer tilts past a degree** (the level measure takes over, as it should; each difference traced in the logs; run on the build before the
  last change, as the walk):
  * #639's S-curve (`BF_SOUND_LOG=1`, the open-ground ride, `BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.0,1,1;6.0,1,0;8.0,-1,0;11.0,0,0" BF_TEST_VB=36,14.0`, 255 frames; since #826 the get-out is `BF_TEST_VB=6` or E, and 36 gets nobody out): the
    same to frame 211, 43 differ from 212: the A at 14.13 sets the body down 0.18 m from main's spot ([45.41, 17.03, 42.19] against [45.35, 17.07, 42.36]), the
    hummer resting there tilted 6.7 degrees (`scurve_main_sheet.png`, `scurve_new_sheet.png`).
  * #650's pond ride (300 frames): the flood (6.80, the same line), the stall and the rest at [64.399, 14.661, 10.138] (tilted 2.5 degrees) as main's; 120 differ from
    frame 172: the parked body, carried beside the hummer by `ride_along` (now measured level, the hummer tilting on the way down to the water), was left at [49.65,
    15.23, 9.05] where main left it at [49.52, 15.24, 8.35], and the radar, centred on it, moves its blips; the A at 14.00 sets the body on the water at [64.71, 14.55,
    7.61], 0.10 m from main's [64.71, 14.55, 7.71], after the same 11 and 10 spots.
  * #650's shallow rim (240 frames): 60 differ from frame 180: the A at 12.00 sets the body 0.08 m from main's spot ([45.68, 15.50, 8.52] against [45.60, 15.50, 8.52]),
    the hummer tilted 3.9 degrees (`rim_main_sheet.png`, `rim_new_sheet.png`).
  * #557's crash with a kill (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,88,-25,-85.4 BF_TEST_GOTO=80,-20,80,-20 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0
    BF_TEST_DRIVE=1.5,1,0 BF_TEST_VEHICLE_DAMAGE=0.5,85,0`, 120 frames): 38 differ, the radar's pixels at frames 32 and 41 and from 84 (the radar centres on the parked body, which
    `ride_along` carries measured level now: it ends 0.07 m from main's, [85.47, 18.55, -54.27] against [85.44, 18.55, -54.33]); the wreck's rider out at [84.86, 18.54, -54.69] against [84.86, 18.54, -54.76], the wreck and its fire where main's are.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on sdm_e10, this build against main: the same 708 lines (no system added).
* **Tests**: `cargo test`: the library 173 passed (2 ignored), `bf_play` 1125 (1 ignored); the 16 new: play_vehicles.rs `a_level_hummer_is_its_own_frame`,
  `a_hummer_across_a_slope_comes_out_on_the_slope` (a 30 degree bank: the downhill driver's spot, the uphill passenger's where it is blocked; the origin's height
  refused it), `a_propped_hummer_comes_out_level_with_its_lowest_corner`, `an_overturned_hummer_comes_out_on_the_ground` (90, -90, 135 and 180 degrees: the
  footprint, the driver's side, the door's height), `an_overturned_hummers_reach_is_measured_level` and `a_hummer_walled_at_both_doors_is_left_round_its_end` (the
  passes' order and counts, a wreck's too); play_vehicle_righting.rs `a_hummer_past_45_degrees_is_overturned`, `upright_keeps_the_heading`,
  `a_flip_lands_it_upright_where_it_lay` (no corner under the ground on the way, a rise at the half way), `a_flip_lands_on_the_ground_under_its_wheels`,
  `the_offer_waits_for_the_hummer_to_settle`, `a_press_asks_only_while_it_is_offered`, `the_hook_reads`; play_driving.rs
  `an_overturned_hummer_is_righted_and_drives_off` (on its side and its roof: turned, not driven, for its 1.2 s whatever the throttle; then on its wheels at its
  model's height, its heading kept, and over 3 m/s after 2 s of throttle) and `a_move_by_another_drops_the_righting`;
  play_vehicle_hud.rs `the_righting_line_stands_beside_the_leave_line`. `cargo build --bins`: no errors, no warnings.

**Review round 1** (the wall's top, shallow water, a wreck made during the turn, a body where it lands, the offer under the throttle, the driver's seat). The
last build against `bf_main/bf_play_dddb517.exe` (main with #558, #192 and #329, merged into the branch), the same settings, the open-ground ride unless said. The
sheets named are in the developer's scratchpad (`t635dev/v/`), not the repo.
* **Beside a low wall** (the ride's hummer put against the map's wall by the start: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,22.2,-23,99.6 BF_TEST_VEHICLE_ROLL=2.0,90
  BF_TEST_VEHICLE_RIGHT=3.5`, 105 frames): on its side at 2.00 ([22.20, 16.93, -23.00] to [21.05, 18.65, -22.90]), offered at 2.47; the Y at 3.53: **"is being righted:
  from [21.053, 18.652, -22.900] to upright at [21.802, 16.930, -22.965] (moved 0.40 m across the ground for room), over 1.2 s"**; "on its wheels again" there at 4.67, at
  rest at [21.800, 16.879, -22.965] tilted 0.0 degrees at 5.67: on the ground (16.93, the height it was placed at), 0.40 m off the wall, not on the wall's top.
  `t12_sheet.png`: 25 upright against the wall (lower than its roof), 40 on its side with the pair of lines, 53 to 65 the turn, 70 to 104 on its wheels beside the wall.
* **No room** (`--test`; the same with the body parked out of the way, `BF_TEST_GOTO=14,-40,14,-40`, and a tower of the map's scenery put at the hummer's other flank,
  `BF_TEST_SCENERY_PLACE=0.5,sdm_e10:20,15.77,-22`; 75 frames): "placed scenery sdm_e10 h_04e79fb8 (arch h_04e79fb8, 20.5 m) at [15.77, 16.86, -22.00]" at 2.13 (the
  piece's own load: at 1.87, 2.13 and 2.40 in three runs, before the Y in each); the Y at 3.53: **"no landing within 1 m of where it lies has room for it upright: it
  stays as it is; the message line says "No room to flip it upright.""**; it rests on its side ("tilted 90.0 degrees", 4.07). `noroom_sheet.png`: 60 and 74 the message
  over the hummer on its side between the wall and the tower's stairs, the pair of lines still under it.
* **In shallow water** (#650's shallow rim's drive, stopped in the shallows and driven out in reverse: `BF_LIQUID_LOG=1 BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;5.75,-1,-1;6.0,-1,0;
  7.7,0,0;12.5,-1,0;14.0,0,0" BF_TEST_VEHICLE_ROLL=9.0,90 BF_TEST_VEHICLE_RIGHT=10.5`, 240 frames): at rest at [55.100, 14.867, 10.566] (8.40), in about 0.3 m of water
  (the surface at 15.22), its hubs out; on its side at 9.00 ([55.21, 16.60, 11.69]) with **no "floods" line**, offered at 9.47; righted at 10.53 to [55.159, 15.032, 10.539],
  on its wheels at 11.67; the reverse from 12.5 takes it out of the water, at rest at [46.587, 15.424, 10.863] at 15.87. `t13_sheet.png`: 133 in the shallows, 150 on its side
  with the pair of lines, 157 to 167 the turn, 175 on its wheels, 200 to 239 backed out onto the shore; `t13_hud.png`: the pair in frames 141 to 150, the leave line alone
  from 157. An overturned hummer in water deep enough to flood it once righted was not staged (a hummer floods on its way into such water, on its wheels): unit-tested
  (`the_righted_pose_stands_its_hubs_over_the_ground_it_lies_on`).
* **Destroyed during the turn** (`BF_TEST_VEHICLE_ROLL=2.0,180 BF_TEST_VEHICLE_RIGHT=3.5 BF_TEST_VEHICLE_DAMAGE=4.0,500,10`, 120 frames): the turn from 3.53 ([20.182, 19.211,
  -22.998] to [20.200, 16.930, -23.000]); at 4.00 "destroyed", "the player leaves ... the hummer was destroyed; the body comes out on the driver's side at [17.34, 16.88,
  -22.33]", **"is destroyed while it is being righted: its turn plays out to where it lands, and its wreck is put in there"** and the blast at [20.35, 18.88, -23.00]; at 4.67
  **"has landed at [20.200, 16.930, -23.000], destroyed: it is let go there"** and "is swapped for its wreck ... at [20.20, 16.90, -23.00], dropped 0.033 m to rest on the
  floor (on 8 points)"; 4.73 "is wrecked: it is driven no more". `t16_sheet.png`: 52 on its roof, 58 the turn, 61 to 67 the blast with the hull still turning, 69 on the wreck
  on its wheels with its doors hanging and Tex beside it, 90 and 119 the wreck level, burning.
* **The offer under the throttle** (never driven: `BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_DRIVE=3.0,1,0`, 75 frames): offered at 2.47; the throttle at 3.00 makes it drivable
  ("is driven: its collision moving") and its body settles from y 18.652 to 18.607 in that frame (1.20 m/s all told), calm again from the next (0.01 m/s at 3.07); **no "no longer offered" line**, and
  the pair of lines is in every frame from 36 to 74 (2.47 to 5.00 s: 1729 to 1740 bright pixels in the righting line's box in each, 677 in the frames before it;
  `t18_hud.png`).
* **A character where it lands** (`--test`): Brutus frozen 0.5 m from the lying hull's side (`BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_RIGHT=3.5
  BF_TEST_NPC="2.5,brutus,friend,frozen,21.8,-23"`, 75 frames), inside the upright hull's footprint; put into the footprint two frames before the landing
  (`="4.53,brutus,friend,frozen,20.9,-23.6,17.3"`, 90 frames) and at its very middle one frame before it (`="4.59,brutus,friend,frozen,20.2,-23.0,17.3"`: placed at 4.60, the
  landing at 4.67). In all three he stands at the upright hummer's flank, outside it, from the landing's frame or the one after (`r1_sheet.png` 69 to 74, `r1b_sheet.png`
  69 to 89, `g3_sheet.png` 70 to 89), and **no "lands where" line was logged**: the characters' own collision had pushed him out of the hull's before the landing looked.
  So `clear_the_landing` set nobody down in any staging: a guard, tested only for whom it would take (`near_hull_is_a_body_well_inside_the_hulls_box`).
* **An A during the turn, under the map editor's freeze** (`--test BF_TOOLS_LOG=1 BF_TEST_VEHICLE_ROLL=2.0,90 BF_TEST_VEHICLE_RIGHT=3.5 BF_TEST_VEHICLE_LEAVE=3.8
  BF_EDITOR_FREEZE="3.93,on;8.93,off"`, 165 frames): the A at 3.80 is refused and its message stands from frame 57; the freeze at 4.00 stands the turn in the air for its 5 s
  (frames 60 to 134) and puts its own "World frozen (F7: unfreeze)" on the message line, which runs out after its 2 s (the two share the line: **`FLIPPING`'s held time
  was not seen under a freeze**); "World unfrozen" at 9.00, the turn runs on, "on its wheels again" at sim 4.67 (frame 144), at rest at 5.67. `f7_sheet.png`.
* **On the bank** (the bank's recipe above with `BF_TEST_VEHICLE_ROLL=7.0,90 BF_TEST_VEHICLE_RIGHT=9.0` and no leave, 225 frames): at rest tilted 34.0 degrees at 6.33, on its
  side at 7.00 ([44.49, 28.03, -109.92]), offered at 7.47; righted at 9.00 "from [44.487, 28.030, -109.923] to upright at [43.524, 26.945, -109.965]" (not moved), on its
  wheels at 10.13, level over its uphill wheels' ground; its physics tips it down onto the bank and it "comes to rest at [43.662, 25.983, -109.980] heading 1.63, tilted 33.8
  degrees" at 11.93, 0.5 m down the bank from where it first rested and not overturned. `bank_sheet.png`: 120 on its side with the pair of lines, 135 to 148 the turn, 151
  level, 160 to 224 back on the bank.
* **The driver's seat**: not staged. On this branch the player is the driver of every ride (the body parked is the controlled character from `enter` to `leave`), so the
  gate changes no run: the stagings above and the eight below are frame for frame what the build before it gave (the next bullet). It is #561's to stage, with the
  player in a rider's seat.
* **Against main** (`capture_diff.py frames`, main's side `bf_play_dddb517.exe`; the eight recipes of the first build's two "Against main" bullets above, each with
  `BF_VEHICLE_LOG=1`): the garage ride 0 of 75, the walk 0 of 120,
  the dry wreck 0 of 120 and #557's run-over 0 of 105 differ. The four where a hummer tilts past a degree differ as they did and by the same lines: the S-curve 43 from
  frame 212 (the body at [45.41, 17.03, 42.19] against main's [45.35, 17.07, 42.36]), the pond 120 from 172 (the flood at 6.80 and the rest at [64.399, 14.661, 10.138] as
  main's; the body on the water at [64.71, 14.55, 7.61] against [64.71, 14.55, 7.71]), the rim 60 from 180 ([45.68, 15.50, 8.52] against [45.60, 15.50, 8.52]) and the crash
  38 from 32 (the rider out at [84.86, 18.54, -54.69] against [84.86, 18.54, -54.76], the wreck at [87.97, 18.42, -54.36] in both). Between this round's build before the
  driver's-seat gate and the build with it: **0 differ** in all eight and in the stagings run on both (the wall, the shallows, the wreck during the turn, the throttle, the
  two first characters, the freeze); the wall's once more after the last edits of comments: 0 of 105.
* **The schedules**: `BF_SCHEDULE_DUMP=1` on sdm_e10, the last build against main dddb517: the same 716 lines (`drive` takes more of the world, the squad and the game's
  names for a landing, in a parameter of its own; no system is added or moved).
* **Tests**: `cargo test`: the library 179 passed (2 ignored), `bf_play` 1172 (1 ignored); the 5 new: play_vehicle_righting.rs
  `a_flip_by_a_wall_lands_beside_it_and_not_on_it` (a 3.2 m wall 0.3 m from the lying hull: lands on the ground, moved 0.3 m, within a step of the wall; none in a gap
  narrower than the hummer) and `the_righted_pose_stands_its_hubs_over_the_ground_it_lies_on`; play_driving.rs `a_hummer_by_a_wall_is_righted_beside_it_not_on_it` (the same against a
  block's faces, and no righting between two walls 3 m apart) and `the_box_test_takes_all_thirteen_axes`; play_vehicles.rs
  `near_hull_is_a_body_well_inside_the_hulls_box`; `the_offer_waits_for_the_hummer_to_settle` and `a_press_asks_only_while_it_is_offered` have the stir and the refusal
  added. `cargo build --bins`: no errors, no warnings.

#### Guessed, not done, found

* **Guessed**: every number and rule in the table (the product owner's to change): the 1 and 45 degrees, the face the hummer rests on as its ground, the spots round
  it and their order, the messages' English, the button, the offer's calm and its 0.5 s (and the stir's), the turn's 1.2 s, its hop and its drop, landing on the highest ground under the
  wheels, looked for from a wheel's radius over the ground it lay on, the room its body needs there (the 0.05 m, the 1 m and its eight ways), the 0.1 m a body may reach
  into a landed hull, and that a hummer destroyed in the turn finishes it. The shallow water's rule is the product owner's.
* **Not done**: the turn meets nothing on its way: since the review it lands only where its body has room (or Y is refused), but between where it lay and where it
  lands its box sweeps through what stands within 0.94 m of it (the wall it lay against, another hummer, a crate), and a character there is pushed aside by the hull's
  collision, unhurt. The ground a wheel lands on is told from a wall's top by the face the hummer lies on, so a hummer propped between 45 degrees and its side (leaning
  on a rock or a wall: its flank's plane then slopes up toward what props it) can still have a wheel's ground looked for from that high, and be set on what props it
  where its body has room there: not staged. **Not staged this round**: an overturned hummer in water deep enough to flood it once righted; the driver's seat (#561's); a
  character still inside the hull when it lands (`clear_the_landing` never fired); `FLIPPING`'s hold under a freeze (the freeze's own message has the line). A hummer the physics tips over by itself (not the
  hook's roll) was not staged: the drive's numbers tip it only past about 58 degrees of side slope (Vehicles 3), and no recipe found drives one there; the hook's turn
  stands in for it and the driven run above rolls one that was moving. A hummer on its nose or its tail is unit-tested only for `overturned` and `upright` (its footprint and its exit are not), and not staged. The
  Move To ray aboard an overturned hummer (#630's) was not run.
* **Checked, unchanged**: e16's `fv_hummer_5` (under the hilltop, both doors blocked: Vehicles 2's Verified) has no spot round it either: `BF_MAP=e16 BF_SCRIPT=off
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_5 BF_TEST_VEHICLE_LEAVE=3.0` (75 frames; `BF_SCRIPT=off` keeps the level's start scripts, whose hold refused the hook, from playing)
  is refused, "no clear ground at either door or round it to come out on" (main's "no clear ground at either door to come out on"), and the frames are main's, 0 of 75
  differ.
* **Found**: on main, a hummer resting across a steep bank set the body down on its own roof (the bank recipe: main's 0.94 m over the origin), the level measure's
  fix. The hummer is still drawn near-black out in the open (#555's found).

### Vehicles 9: squad mates ride along (#561)

When the player gets into a hummer, the squad mates near it get in too, up to its three other seats. They ride hidden in their seats
(drawn sitting there since #668: the next section) while he drives, are seen and shot at there, and get out with him. A hand-over
to a rider puts the player in that seat and the ride goes on; a Move To gets a rider out. **The demo's own, invented**: the game's
AI never rides anything (its lift goals GOAL_VATOR_CALL, GOAL_TK_RIDE and GOAL_PATH_TO_LIFT are stubs), and no footage can show it.
The rules, what the game has and why each choice was made are on [squad/riding.md](../squad/riding.md); this section is where it
runs, the hooks and what was checked.

#### Where it runs

`play_vehicle_riders.rs` (its own plugin) keeps who rides where in a static (`RIDERS`, as play_vehicles.rs keeps `PARKED`), so the
`Update` chain reads it with no resource of the module's:
* **Boarding**: `board`, from play_vehicles.rs `enter` at the take-over (the prompt's hold or the hook), once the driver is parked.
* **The seats**: `seat`, in the ride's schedule (`VehicleUpdate`) after the drive (`driving::pose_wheels`) and before the impacts'
  `run_over` and the AI's `watch`: each rider set in its seat where the hummer is now (play_vehicle_ai.rs `seat_points`, the pelvis at
  the seat's hips: `body_feet`), hidden, its root placed; one dead, out of the world, taken by a script or ordered to Move To gets out
  (`get_out`); a hand-over from seat to seat is logged. A body that gets out is set down, its root written there (`place_root`: play.rs
  `update_player` placed it at the seat earlier in the frame, and nothing else places a dead body's) and drawn again, all in that pass. (The
  first build drew a rider in the bed for the end's frame; the second drew each body a frame late from a list kept by the controlled
  character's clock, which stands while it is dead, so the riders put out at its death stayed hidden for the death camera's 4 s.) The
  player's own living body comes back a frame later (`follow_camera`), as after any ride.
* **Getting out**: `all_out`, from `control` at every end of the ride once the player has been set down, so the wreck's systems after it
  find the riders out. What takes up the ground for each one (`others`, and play_vehicles.rs `crowd` for the player's own exit) is
  `takes_up`: the living where they stand and the dead where they lie (their ragdoll's root and hit parts); and with another at the wheel
  `taken`, the spot the driver's hidden body was last parked on (`Session::parked`), which the world may have moved him off since.
* **The wheel**: play_driving.rs `drive` takes the pad's and the hooks' pedals only while the player is the driver (`vehicles::parks`);
  otherwise `ai_driver_controls`, which holds the hummer stopped on the handbrake: **#665's hook** for an AI that drives.
* **Elsewhere**, each asking `vehicle_riders::aboard` (the driver or a rider) or `rides` (a rider):
  * play.rs: the squad's loop holds a rider (no move or dodge, the follow let go: `follow::let_go`, `still`; no fire until #679, whose
    `vehicle_gunners::think` fires from the seat) and leaves it out of `collide`, the floor and the root's placing; no ragdoll is built in
    a seat, and where one is built the body's root is written from the ragdoll's own frame (`update_player`: a body set down dead is drawn
    where its ragdoll falls, not where its root was left); the heal's frame runs before the hold, so a rider heals in its seat;
    `sight_list` lists a rider by its seat (#558's `seat_of`, now every seat's); `step_player` gives an AI's instant shot aimed at a
    rider's seat (`vehicle_ai::shot_passes`, on the aim's hips) its world distance past the hummer and its cargo (`shots::hit_normal_past`,
    `Arena::ray_normal_past`) and marks a bolt to pass them (`Shot::past_ride`; play_bolts.rs `sweep` through `Arena::ray_shot_hit_past`),
    so the shot meets the rider's body (`ray_body`); `follow_camera` leaves the main camera to the ride's view in any seat (since #679 not
    for the player aiming from a passenger's seat: `vehicle_gunners::chase_view`).
  * play_vehicles.rs: `Session::driver` (who is at the wheel, whoever the player is) and `driver()`; `hidden` hides a rider under a
    cutscene's camera too; a hand-over ends the ride only for a character on foot (`End::Body`); `control` draws the AI driver's body
    again where it stands when the ride ends (`feet_of`: not always where it was last parked), tells a hand-over from a controlled rider
    put out of its seat (`last`), and puts a controlled rider's root at the door (`place_root`); `leave` has a dead one's death camera
    made again there (play_camera.rs `dead_moved`); the leave line names the seat the player leaves from.
  * play_vehicle_ai.rs: `SEATS` holds every seat (the driver's and the riders'), each seen by the AI as #558's driver is.
  * play_vehicle_impacts.rs: the ram and the run-over are the session's driver's, whoever the player is; no rider is run over.
  * play_vehicle_wreck.rs: the doors' clearing leaves the riders out; only the driver is spared the blast.
  * play_vehicle_horn.rs: silent while the player isn't at the wheel.
  * play_vehicle_righting.rs (#635): the righting is the driver's (`vehicles::parks`), and `clear_the_landing` passes everyone aboard.
  * play_pickups.rs `let_go`: a medkit used aboard isn't dropped ([squad/heal.md](../squad/heal.md)).
  * play_squad_hit.rs `hit`: a rider's hit reaction is held, logged as "in a hummer's seat".
  * play_reticle.rs `under_ray`: the crosshair's ray passes the hidden bodies aboard.
  * play_script.rs `blocks_input`: the controls are off in any seat (A and the d-pad are the ride's and the menu's; since #679 the look,
    aim, fire, switch and reload of the player drawn in a passenger's seat are read, `vehicle_gunners::read`).
  * play_hud.rs (the crosshair), play_itembox.rs, play_dof.rs, play_reticle.rs, play_stealth.rs: as for the driver, in any seat (since
    #679 the crosshair, the depth of field, the reticle's ray and the stealth fade are the follow camera's for the player aiming from a
    passenger's seat with its own view, `vehicle_gunners::chase_view`; the item box stays off).
  * play_fx.rs `spawn_fx`: no blood decal and no death splash for a rider in a seat (the first build left a red smear on the hummer's
    tail from the hits on a front passenger, where a decal would hang once the hummer drove on). So with the driver since he can be hit in his seat
    (`aboard`).

#### Test hooks

None of its own: `BF_TEST_VEHICLE_ENTER` and the prompt (boarding), `BF_TEST_DRIVE`, `BF_TEST_VEHICLE_LEAVE` (from any seat),
`BF_TEST_COMMAND` (a tap hands over to a rider; the menu's Move To), `BF_TEST_ORDER` (an order; `all,guard@0.5` keeps every mate out),
`BF_TEST_VEHICLE_DAMAGE` (the hummer's death), `BF_TEST_NPC` (an enemy to shoot at the riders, a friend to board) and
`BF_TEST_KILL=<character>` (a dead mate). `BF_VEHICLE_LOG` lines ([testtools/test-hooks.md](../testtools/test-hooks.md)):
* "t S: <who> (a mate) boards <hummer> into the <seat> seat, D m from the hull: at [..], hidden; health H of M, mode FOLLOW", or "(a
  friendly NPC, for a dead mate's seat)";
* "t S: <who> stays out of <hummer>: <why>": "dead", "in GUARD (only FOLLOW and WINGMAN board)", "18.6 m from the hull (they board within
  12 m)", "... m over or under the door (within 1.7 m)", "no clear line from the door", "held, frozen, in the air or using something", "no seat left";
* "t S: <who> gets out of <hummer>'s <seat> seat with the player (<end>) at [..] on the <side> side; health H of M", and from the seats'
  system "t S: <who> gets out of <hummer>'s <seat> seat: <why>; at [..] on the <side> side; health H of M, on to [..]" (ordered to Move To,
  dead, taken out of the world, a script takes hold of it);
* "t S: the player takes <who> in the <seat> seat, from the <seat> seat: the ride goes on, <driver> at the wheel holding the hummer stopped
  (play_vehicle_riders.rs `ai_driver_controls`, #665's hook)", or ", the player at the wheel";
* "t S: <driver> (the AI at the wheel) gets out where his body stands, at [..]", with ", D m from where it was last parked ([..])" when
  the world has moved him off that spot; for a hand-over from the wheel to a mate on foot, where no AI drove, "t S: <driver> (the driver
  the player handed over from) is drawn again where his body stands, at [..]"; "t S: the AI driver is ordered to Move To [..]: he holds
  the hummer stopped (#665: an AI driver would drive there)";
* the player's leave line gives "the controlled character is another" for a hand-over, and "the controlled character was put out of its
  seat last frame (a script took hold of it, or it left the world)" for a controlled rider the seats' system put out;
* #558's "the AI sees <who> in <hummer>'s <seat> seat: hips at [..], head at [..]; its rays to them pass objects [..] (#558; a rider, and
  the shots aimed at it pass them too: #561)".

`BF_FOLLOW_LOG` says "<who>: no longer follows: its route dropped, its cover point given up" as a mate boards. `BF_COMBAT_LOG` says of a
rider's hit reaction "held in place (in a hummer's seat)", where a script's hold says "(a script's or a test hook's)". `BF_HEAL_LOG` says
"the clip's 19f8311b: in a hummer's seat, the used medkit isn't dropped".

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s), on sdm_e10 with `--test`,
`BF_START=10` (the squad's start beside the hummer's tail), the hummer put at (20.2, -23) (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6`)
and `BF_VEHICLE_LOG=1`; the frames looked at. The bullets down to the unit tests are the first build's runs, before the review round
and the merge with #635; where the review round changed what one shows, it says so. The review round's own runs follow them.
* **Boarding, one out of range, the ride and out** (`BF_FOLLOW_LOG=1 BF_TEST_ORDER="flint,move,18,-46@0.1;flint,follow@5.0"
  BF_TEST_VEHICLE_ENTER=5.5 BF_TEST_DRIVE="7.0,0.5,0;8.5,0,0" BF_TEST_VEHICLE_LEAVE=13.0`, 225 frames): at 5.53 "flint stays out of
  fv_hummer_0: 18.6 m from the hull (they board within 12 m)", Hawk boards the front passenger's seat (0.5 m from the hull) and Brutus
  the back left (1.4 m), each with "no longer follows"; Flint's follow runs after the body beside the hummer as it drives 12 m and stops
  (his follow states logged from 5.07 to 11.07, his leader 9.6 to 18 m off). Frames 83 to 193: no rider drawn in or on the hummer. At 13.00 the
  player comes out on the driver's side (8 spots tried there), Hawk and Brutus on the passenger's; frame 194 (that frame) showed nobody,
  frame 195 the three beside the hummer (since the review round the riders are drawn in the end's frame, at the doors, and the player's
  body the next: the passenger's-seat recipe below, rerun). Since #678 Flint runs to the hummer's door at 5.53 instead of following,
  until the drive sends him back to his follow: [its section](#vehicles-the-mates-out-of-reach-come-to-the-hummer-678).
* **Hand-overs in the ride** (`BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_COMMAND="4.0:hawk;6.5:brutus;9.0:tex"
  BF_TEST_DRIVE="5.5,1,0;8.0,0,0;10.5,1,0;12.0,0,0" BF_TEST_VEHICLE_LEAVE=15.0`, 240 frames): the three mates board at 1.53; at 4.67 "the
  player takes hawk in the front passenger's seat, from the driver's seat: the ride goes on, tex at the wheel holding the hummer stopped",
  at 7.20 Brutus from her seat (the back left), at 9.67 Tex again ("the player at the wheel"). The full throttle from 5.5 to 8.0, Hawk
  then Brutus controlled, moves nothing (no drive line); from 10.5, Tex at the wheel, the hummer goes to 8.55 m/s and coasts. Frames 62 to
  145: the chase view stays, "HAWK", "BRUTUS" and "TEX" in turn and the weapon panel each one's (24 / 50, 30 / 120, 50 Regen). At 15.00 all
  four get out (frame 224 showed nobody, 225 the four: before the review round, as above).
* **Out from a passenger's seat** (`BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_COMMAND="3.0:hawk" BF_TEST_VEHICLE_LEAVE=6.0`, 120 frames): A from
  Hawk's seat at 6.00 ends the ride for everyone: Hawk on the driver's side's first spot ("the player leaves fv_hummer_0 ... from the
  front passenger's seat", rerun on the final build: its log differs from the build before only in that line), Brutus and Flint beside
  her, and "tex (the AI at the wheel) gets out where his body stands, at [18.59, 16.92, -30.64]" (2 cm from where he was parked). Rerun
  after the review round and the merge with #635: frame 89 (the end's) shows Brutus and Flint beside the hummer, frame 90 Hawk, the
  player's body, too. Before the review round frame 89 showed nobody and the line said "where his body is parked".
* **Orders** (`BF_ORDER_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_COMMAND="3.0:hawk:0.4;3.8:move;4.4:accept"
  BF_TEST_ORDER="brutus,move,14,-4@6.0"`, 150 frames): the menu's Move To to Hawk, its point where the ride's view looks (#630), accepted
  with the game's clock held at 3.60: "hawk gets out of fv_hummer_0's front passenger's seat: ordered to Move To; at [22.64, 16.88,
  -22.79] on the driver's side; health 65.0 of 65.0, on to [23.91, 17.76, 26.53]"; BF_TEST_ORDER's to Brutus at 6.07, out at 6.13, on to
  (14, -4). Frames 67 to 149: Hawk runs off ahead along the hummer's left, then Brutus.
* **The hummer's death** (`BF_COMBAT_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_VEHICLE_DAMAGE="4.0,150"`, 120 frames; since #677 the 150
  BALLISTIC takes 37.5 and doesn't destroy it: `"4.0,150,10"` or `"4.0,600"` does): at 4.00 the player
  is put out on the driver's side, spared the blast; Hawk and Brutus on the driver's side and Flint on the passenger's, beyond the wreck's
  reach (`exit_wrecked`), and the blast (25 EXPLOSION a second for 1 s, 3.0 to 3.5 m off) takes 15 steps of 1.67 from each: Hawk 65 to 40,
  Brutus 105 to 80, Flint 90 to 65. Frames 60 and 61: the blast, the riders at the doors.
* **A flooded hummer** (#650's pond: `BF_LIQUID_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_DRIVE="2.0,1,0;4.5,1,-1;6.5,1,0;8.5,-1,0;11.5,0,0;12.5,1,0"
  BF_TEST_VEHICLE_LEAVE=14.5`, 255 frames): it floods at 7.40 at 15.27 m/s; at 14.53 the player comes out on the water (0.62 m deep), Hawk
  and Brutus on the driver's side and Flint on the passenger's, each in the liquid at once ("brutus 4 of its parts in a liquid (was 0)");
  frames 218 to 254: the four wading beside it.
* **Shot at in a seat** (`BF_COMBAT_LOG=1 BF_RAGDOLL_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_NPC="0.5,brutus,enemy,fight,18,-9"`, 345
  frames): the enemy Brutus, 14 m ahead, fights Hawk in the front passenger's seat: his blades pass the hull and strike her, the first at
  2.47 on "Bip01 1" (x1, 6.49), the other 18 on her forearms (x0.5, about 3.5 each), none on the hummer; she dies in her seat at 19.93,
  "hawk gets out of fv_hummer_0's front passenger's seat: dead; at [22.64, 16.88, -22.79] on the driver's side", her ragdoll built there
  the next frame and thrown back 3.9 m by the blade's death shove (its root from [22.64, 17.80, -22.80] to rest at [22.31, 17.02, -26.70]),
  its pool under it 2 s later. No decal while she rode (no decal line); frames 60 to 297: the hummer's tail stays clean (the build before
  had a red smear there from frame 60). **Corrected in the review round**: on the first build her body was drawn at the seat, turned as
  she sat, while her ragdoll fell at the door (frames 299 to 316 and 344 of that build: nothing wrote a dead body's root after the seats'
  pass). Rerun after the fix and the merge with #635 (345 frames, the same lines in the log): frame 298, the death's, shows her standing
  at the driver's door, 299 to 310 her body falling back along the hummer's side, 316 and 344 lying behind its tail, the pool under it at
  344. `BF_COMBAT_LOG` has her 18 hit reactions as "held in place (in a hummer's seat)".
* **A friendly NPC for a dead mate** (`BF_TOOLS_LOG=1 BF_TEST_KILL=2 BF_TEST_NPC="0.5,shrike soldier,friend,dummy,23.5,-27,18.5"
  BF_TEST_VEHICLE_ENTER=8.0 BF_TEST_VEHICLE_LEAVE=11.0`, 200 frames): Tex's fire at Hawk kills Flint at 2.53 and Hawk at 3.00; at 8.00
  "flint stays out of fv_hummer_0: dead", the same for Hawk, Brutus boards the front passenger's seat and "Shrike Soldier (a friendly NPC,
  for a dead mate's seat) boards fv_hummer_0 into the back left seat, 2.0 m from the hull"; at 11.00 both get out with the player. Frames
  164 and 165: nobody in the bed at the end's frame, the three by the driver's door the next (the build before drew the Shrike standing in
  the bed for that one frame; not rerun since the review round, which draws the riders at the doors in the end's frame). Spawned on the
  strip's wall first, 2.9 m over the door, the NPC stayed out: "3.8 m from the hull but 2.9 m over or under the door (within 1.7 m)".
* **A ride alone** (`BF_TEST_ORDER="all,guard@0.5" BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_DRIVE="2.5,1,0;5.0,0.5,1" BF_TEST_VEHICLE_LEAVE=7.5`,
  135 frames): "brutus stays out of fv_hummer_0: in GUARD (only FOLLOW and WINGMAN board)", the same for Flint and Hawk.
* **Repeats** (#240): the hand-overs' recipe run twice on the final build, 0 of 240 frames differ; the boarding recipe twice on the build
  before it (which differs only in the decals of a rider's hits and the leave line), 0 of 225.
* **No change without riders** (main's f99a9b6 against this build, `python tools/capture_diff.py frames`, 0 pictures differ in each): the
  squad on foot (`BF_START=10`, the hummer moved, 120 frames), a hand-over and orders on foot (`BF_TEST_COMMAND="2.0:hawk"
  BF_TEST_ORDER="brutus,move,14,-4@3.0;flint,guard@4.0"`, 120), a ride alone (the recipe above, 135), an enemy shooting the driver (#558's
  first recipe, the mates in GUARD, 120), a match's bots wrecking the hummer (#558's, `BF_NO_SQUAD=1`, 120) and a frozen enemy run over
  (#558's dive recipe at (21, -3), the mates in GUARD, 90). Run on the build before the last two changes (the decals of a rider's hits,
  the leave line), which none of them reaches; the two with a driver under fire (the enemy shooting him, the bots wrecking the hummer)
  rerun on the final build, 0 of 120 differ in each.
* Unit tests: `a_rider_is_aboard_but_not_the_driver`, `the_cab_fills_before_the_back`, `a_riders_body_is_where_the_ai_aims`,
  `the_ai_driver_holds_the_hummer` (play_vehicle_riders.rs); `the_riders_sit_inside_the_hull`, `a_shot_at_a_rider_passes_the_hummer`
  (play_vehicle_ai.rs; `a_shot_at_someone_in_it_passes_the_hummer` since the driver is one of them).

**The review round and the merge with #635.** The same base hooks. `cargo test`: 179 library tests and 1179 of bf_play pass, among them the new
`the_dead_and_the_parked_spot_take_up_the_ground` (play_vehicle_riders.rs: `takes_up`, `taken`, `others`). The death
cases' and the heal's frames were looked at on the build with the fixes before the merge; after it their logs are the same line for line
(the spots, the ragdolls' roots, the death camera's rows, the heal's times). The Move To case is from its logs alone. The frames of the
rest (the roof, the side, the passenger's seat and shot at in a seat, above) were looked at on the merged build.
* **A rider dead in her seat, then A** (`BF_RAGDOLL_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_HURT="hawk,500,3.0" BF_TEST_VEHICLE_LEAVE=5.5`,
  105 frames): at 3.07 "hawk gets out of fv_hummer_0's front passenger's seat: dead; at [22.64, 16.88, -22.79] on the driver's side", her
  ragdoll's root at [22.64, 17.80, -22.80] the next frame and at rest at [22.32, 17.02, -23.23]. Frame 45, the death's, shows her
  standing at the driver's door, 46 to 50 falling, 56 lying there; the build before the fixes shows no body outside the hummer on frames
  45 to 82 (it was drawn at the seat, inside the hull). At 5.53 the player comes out at [22.69, 16.88, -22.20] ("3 spots tried on the
  driver's side": the door's own and the one behind it are under her body), Brutus and Flint on the passenger's side; before the fixes the
  player came out at [22.64, 16.88, -22.79], on her body ("1 spots tried"), and the riders beside him.
* **The controlled rider killed in its seat** (`BF_RAGDOLL_LOG=1 BF_DEATHCAM_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_COMMAND="3.0:hawk"
  BF_TEST_DIE=5`, 150 frames; and `"3.0:brutus"`, the back left seat): at 5.07 "the player leaves fv_hummer_0 ...: the body is dead; the
  body comes out on the driver's side at [22.64, 16.88, -22.79] ..., from the front passenger's seat", Brutus at [22.54, 16.88, -23.99]
  and Flint at [22.75, 16.88, -21.60] "with the player (Dead)", and "tex (the AI at the wheel) gets out where his body stands". The death
  camera's first row (the death's frame, the view still the ride's) has its pivot at the seat's hips [19.369, 17.923, -22.508]; every row
  from 0.067 s to the end has it at the door, [22.642, 17.777, -22.795] (Brutus: [22.642, 17.860, -22.795]). Before the fixes every row
  had the seat's, the view stayed in the cab for the 4 s, and Brutus and Flint weren't drawn on frames 76 to 135. Now frame 76, the
  death's, shows the two beside the hummer and they stay drawn (90, 100, 120, 130, 134); frame 130 has Hawk's body lying by the door;
  at 136 Brutus is selected, 1.2 m from where she was set down and 0.9 m from where her body came to rest. Brutus's own death: frames 76 to 79 show Hawk and Flint out and his body falling at
  the door, 84 and 92 the two standing by it.
* **Killed by a hit after a drive** (`BF_RAGDOLL_LOG=1 BF_DEATHCAM_LOG=1 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_DRIVE="2.0,1,0;3.0,0,0"
  BF_TEST_COMMAND="2.5:hawk" BF_TEST_HURT="hawk,70,4.5"`, 150 frames): the hummer rests at [20.748, 16.879, -16.742], Tex's hidden body on
  the driver's door's spot [23.19, 16.88, -16.54]. At 4.53 Hawk, dead, comes out at [23.09, 16.88, -17.73] ("7 spots tried on the
  driver's side": those within 0.8 m of him are passed over), Brutus at [23.29, 16.88, -15.34], 1.2 m to his other side, Flint on the
  passenger's; the death camera's pivot at [23.085, 17.777, -17.733] from its second row. On the first build (the tester's run) Brutus was set down in her body.
* **A Move To kept for the AI driver** (the tester's recipe: `BF_ORDER_LOG=2 BF_INSIDE_LOG=1 BF_TEST_VEHICLE_ENTER=1.5
  BF_TEST_DRIVE="2.0,1,0;8.0,0,0" BF_TEST_ORDER="hawk,move,30,10@4.0;tex,move,25,20@11.0" BF_TEST_COMMAND="9.5:brutus"
  BF_TEST_VEHICLE_LEAVE=13.0`, 215 frames). Before the merge with #635 the hummer's one door spot with ground on the bank at (34, 57) was
  a rock's top: `BF_INSIDE_LOG` has "tex taken out of a rock from [33.99, 57.05] to [34.55, 57.61]" in each of the 36 frames the hummer
  moved, and before the fixes the player, set down on that spot at 13.00, was taken off it onto Tex, who then walked his Move To through
  him. With the fixes the player passes that spot over and comes out on the passenger's side at [29.17, 18.58, 55.28] ("10 spots tried
  on the driver's side, 7 on the passenger's"), and the log says "tex (the AI at the wheel) gets out where his body stands, at [34.77,
  17.23, 57.67], 1.71 m from where it was last parked ([33.99, 18.61, 57.05])". Flint, for whom every spot with ground is then taken, gets
  the search's first all the same (the rock's top) and is taken off it beside Tex, 0.2 m from him, the two pushed 0.8 m apart within a
  frame (found, below). After the merge the hummer rests there "tilted 44.6 degrees", its spots are laid out level with the world and
  none is on the rock (no "taken out of a rock" line during the ride): the player comes out at [34.20, 15.98, 53.40] ("7 spots tried on
  the driver's side"), 1.2 m from Tex at [34.64, 16.09, 54.52], Flint at [35.10, 16.20, 55.63], 1.2 m to his other side, and Tex walks
  his Move To past the player, 0.8 m off.
* **A heal in a seat** (`BF_HEAL_LOG=1 BF_PICKUP_LOG=1 BF_TEST_INV="Medkit:3,Medkit60:0" BF_TEST_VEHICLE_ENTER=1.5
  BF_TEST_SQUAD_HP="hawk,20,3.0"`, 150 frames): [squad/heal.md](../squad/heal.md) has the log; Hawk is healed 20 to 65 at 3.47 in her
  seat, "the clip's 19f8311b: in a hummer's seat, the used medkit isn't dropped" at 4.07; frames 45 to 66 show nothing in or by the hummer.
* **A hummer on its roof, with riders** (#635; `BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_VEHICLE_ROLL="2.5,180" BF_TEST_COMMAND="3.5:hawk;8.0:tex"
  BF_TEST_VEHICLE_RIGHT="6.0;10.5" BF_TEST_VEHICLE_LEAVE=14.0`, 240 frames): offered to Tex at the wheel at 3.00 (frame 50: "[A] to get
  out." and "[Y] to flip it upright."); with Hawk controlled from 4.20 the line is gone (frames 70 and 95: "[A] to get out." alone) and at
  6.00 "BF_TEST_VEHICLE_RIGHT: nothing, the player isn't at the wheel of a hummer that drives"; Tex again at 8.67, offered at 9.13 (frame
  145), righted from 10.53 to 11.67 (frames 162 and 168 the turn, 176 upright) with no "lands where ... stands" line: the riders keep
  their seats. At 14.00 A gets the four out (frame 209, the end's, shows the three riders, 210 the player too).
* **A hummer on its side, with riders** (`BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_VEHICLE_ROLL="2.5,90" BF_TEST_VEHICLE_LEAVE=5.0`, 120 frames):
  at 5.00 the player comes out at [22.05, 16.88, -22.74], Hawk at [21.95, 16.88, -23.94] and Brutus at [22.16, 16.88, -21.55] on the
  driver's side, Flint at [18.40, 16.88, -22.42] on the passenger's: all on the ground, level with the world (frames 74 and 75).
* **A hand-over to a mate on foot** (`BF_TEST_ORDER="flint,guard@0.5" BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_COMMAND="3.0:flint"`, 75 frames):
  at 3.67 "the player leaves ...: the controlled character is another; the body stays where it is parked", Hawk and Brutus get out "with
  the player (Body)", and "tex (the driver the player handed over from) is drawn again where his body stands, at [18.59, 16.92, -30.64]"
  (the first build said "(the AI at the wheel) gets out", of a ride no AI drove).
* **Against main** (a7a1b6c, which has #635; `python tools/capture_diff.py frames`): 0 pictures differ in eleven pairs, and 21 of 120 in
  one. The eleven: m08_b on foot (150 frames) and its ride alone (`BF_TEST_ORDER="all,guard@0.5"`, 150); on sdm_e10 a hand-over and the
  menu's Move To on foot (120), an enemy shooting the driver with the mates in GUARD (#558's, a Shrike 240 and an enemy Brutus 240), a
  hummer destroyed under the driver (120), a hand-over from the wheel to a mate in GUARD (90), the controlled character's death on foot
  (`BF_TEST_DIE=2`, 120) and a mate's (`BF_TEST_HURT="hawk,500,1.0"`, 105), #635's righting alone (`BF_TEST_VEHICLE_ROLL="2.0,180"
  BF_TEST_VEHICLE_RIGHT=4.5 BF_TEST_VEHICLE_LEAVE=8.0`, 150) and a mate's heal on foot (105). **The one that differs** is a frozen enemy
  run over (#558's dive recipe at (21, -10), the mates in GUARD, 120 frames): frames 54 to 74, the enemy's body alone, a few pixels from
  where main draws it. `BF_RAGDOLL_LOG` says why: "ragdoll Shrike Soldier: its root was at [21.00, 17.88, -10.00], 0.15 m and 0.0 degrees
  from its body's frame at [21.01, 17.88, -9.85]: put there". The hummer pushed the body on 0.15 m in the frame it died; main left its
  root behind and drew the body that far from its ragdoll, and the root's write where a ragdoll is built (the fix for a rider dead in a
  seat) draws it at its ragdoll.

#### Guessed, not done, found

* **Invented, every rule** ([squad/riding.md](../squad/riding.md)): the seats' places (from the hull's box, play_vehicle_ai.rs `BED_*`),
  12 m, who boards, at once and hidden, the hand-over's view, the AI driver holding the hummer, the exits.
* **Not done**: an AI driver (#665); a walk to the door, a fade or a sitting pose (the pose: #668, the next section); enemies riding.
  The riders shooting out and a passenger's own view are #679's ("The riders shoot", below).
* **Not run**: a rider in a liquid that burns or in gas; a cutscene with riders (hidden by the rule); a map change mid-ride (`forget`
  clears the list); m08_b's and mp8's hummers with riders; a hummer that leaves the world with riders; a script taking a rider (so the
  leave line's "put out of its seat last frame" and that it stays out afterwards are from the code alone); the AI driver at the wheel
  using a medkit (a rider's was run); a rider getting out, or a hand-over to a rider and then A, while a righting's turn runs (the
  righting's state is cleared once the player isn't at the wheel, so A is not refused from another seat meanwhile; the landing's guard
  still sets down whoever the hummer lands on); the friendly-NPC, flooded and wrecked recipes since the review round.
* **Found**: (1) the riders come out by the driver's side first, as the player does (`exit_among`'s order), not by their own doors: kept
  so the merge with #635's exit changes stayed easy (merged since: the riders use its level spots and its spots round the hummer through
  the same search). (2) A rider's hidden feet, under its seat's floor (the body stands), reach a liquid
  before the hull's hubs do: in the flood recipe Hawk's were in the pond from 7.03, before the flood at 7.40, and rang it twice inside the
  hull's own splashes. (3) The AI's blades at a rider strike mostly its forearms (x0.5): its arms and gun are before its hips, as on foot.
  (4) A hostile turret's AI may take a rider as its target, but its rounds and a missile meet the hull (play_turret_ai.rs, play_missile.rs),
  and a Rail's pass-through rays (play_rays.rs `world_all`) don't pass the hummer: only the AI's instant shots and bolts aimed at a rider
  pass it. (5) The parked driver's body can stand in the pond while the hummer floods (#555's `ride_along`; the flood recipe at 13.57).
  (6) Out on sdm_e10's driver's side, by the concrete strip's wall, the camera looks back at the door from close before the body's face
  (#554's exit view, the driver's the same: main's f99a9b6 with `BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_VEHICLE_LEAVE=6.0` and the hummer put
  as above shows Tex's face filling the screen from frame 105, as this build shows Hawk's after the passenger's-seat recipe).
  (7) A door spot can be on a rock's top that the world takes a body off at once: the exit search's ground test asks `Arena::clear`
  (play_vehicles.rs `ground_in`) and play.rs `out_of_rocks` asks `Arena::out_of_rock`, and they disagree there (the Move To recipe before
  the merge with #635, above: the lone driver's body, on main too, is set down on the rock and hops 1.3 m down beside it). `taken` keeps
  the player and the riders off the driver's parked spot; where every other spot with ground is taken the search's own rule (the first
  of them all the same) still puts a rider there. Refusing such a spot in `ground_in` would settle it for every ride: not done here, it
  is the exit search's. (8) The death camera of a body set down between the hummer and the strip's wall is pulled in to 0.4 m for about
  half of its 4 s (the game's wall test's floor distance, play_camera.rs `wall_test_in`), so the view is close over the body: the pivot is
  where the body was set down, as for a death on foot by a wall. (9) A body a hummer runs over is drawn at its ragdoll now, 0.15 m from
  where main draws it (the regression pair above).

### Vehicles: the riders sit in the hummer (#668)

#561's riders rode hidden, standing in their seats. Since #668 they are drawn there: the cab's passenger in a chair facing the
front, the two in the back on the bed's side boxes over the wheel wells, facing each other across the bed with their feet on its
floor, a Shrike kneeling; the hunter lord, the hounds and the Shadoon still ride hidden. They move with the hummer every frame, its
pitch and roll too, are seen and struck where they are drawn, get in and out at once as before, and when the hummer rolls over (80
degrees or more off upright) they are thrown out limp and get up a moment later. **The demo's own, invented** (the product owner's
decisions of 2026-12-10 on the ticket, and the pose the analyst's leads built for them). The rules and why each was chosen are on
[squad/riding.md, "Sitting in the seats"](../squad/riding.md#sitting-in-the-seats-668); this section is where it runs, the hooks and
what was checked.

#### What the real game does

Nothing like it. Its AI never rides anything (Vehicles 9), no motion set has a sitting clip (none of the 109 `ms_*.xml` MOTION scripts
names a sit, a seat, a ride, a chair or a bench, and no overlay does), and the hummer has no seat: its cab is an empty box over a floor
0.693 m up, its bed a floor 1.33 m up between two side boxes over the wheel wells, whose top is 1.691 m up at the bed's middle
(todo/668-seated-riders/leads.md §1-§3). Of the game the demo takes the characters' own clips (the idle, and the Shrikes' kneel,
`Sc_w1_rp_crouch_idle`) and their skeletons.

#### Where it runs

`play_vehicle_seated.rs`, which has **no plugin and no system** (a system added to a schedule can reorder the others,
[testtools/captures.md](../testtools/captures.md)). It is called from:
* play.rs `spawn_unit`: `Body::new`, each model's posture (`Loaded::seated`): sat for the Biped's legs (`Bip01 L/R Thigh`, `Calf`,
  `Foot`), kneeling for the digitigrade (a `HorseLink`) with a crouch idle, hidden for `HIDDEN_SETS` (by the motion set's name) and the rest.
  (A sitter's fit in the cab was by the animation set its clips come from, `CAB_FIT`; since [#984](#vehicles-the-hummers-cab-984) each
  body is measured and posed for the cab's seats by play_vehicle_cab_pose.rs, the driver's too, and a kneeler sits there; the fit is kept
  for the lean out of the window, `LEAN_FIT`.)
* play.rs `step_player`: `before_step` at its start (`Player::seated` for this step; no jump, dodge, dive or move; a kneeler crouched at
  once), the gun kept down (`upper_aim` off: the calm idle's arms; up while it aims since #679) and a kneeler's kneel the ready script's
  (`calm_crouch` off), and `pose` after the face (the legs bent by play_reach.rs `two_bone` onto the seat's floor, the pose before it kept
  for the getting out).
* play_vehicle_riders.rs `seat` (the ride's schedule, after the drive): `place` puts the root of each rider drawn seated (the hummer's
  whole turn, the posed pelvis bone on the seat's hips, or a kneeler's floor on its kneel's point; `seat_local`, `kneel_local` in
  play_vehicle_ai.rs) and it is shown; `overturned` throws everyone out (`throw`), and a body otherwise out of its seat is stood up
  (`stand_up`, also from `all_out` and from play_vehicles.rs `control` for the controlled rider). `board` uses `drawn_as` for its log
  and refuses an overturned hummer.
* play_vehicle_ai.rs `watch`: the AI sees a seated rider at its posed pelvis and head (`points`).
* play_damage.rs `model_root` and play_reticle.rs `head_point`: a shot finds the part on the body as drawn (`root`).
* play_vehicles.rs `hidden`: a rider is shown once seated (`shown`), under any camera.
* play.rs `update_player`: one thrown out lies limp (`lying`: no step, no AI, out of `collide`, the floor, the sight list's targets,
  `ray_body`; play_script.rs `blocks_input`, and its BF_SCRIPT_LOG reasons), its ragdoll stepped in the bodies' loop (`tumble`) and taken
  on as its corpse's if it dies meanwhile (`corpse`); no dodge or dive asked of it there. play_ragdoll.rs gives it `floor_at_root`,
  `as_body` and `set_body` (the living body's kind for the level's blockers while it lies), `bone_frame` and `shift`.
* play_enemies.rs `damaged`: a hit on one in a seat or lying starts no stun or knock-down (the record and the relayed events stand);
  `stop`, from `boarded`, drops a friendly NPC's own motions as it boards.
* play.rs `update_weapons`: a dead rider's guns are let go once it is out of its seat (`vehicle_riders::rides`), at its door the frame after.
* play_damage.rs `bone_frame` (`posed_parts`, `part_bodies`, `struck_bone`): a lying body's parts where its ragdoll lies (`lying_bone`).
* play_vehicle_wreck.rs `set_down` (the wreck's `clear_the_doors`, the righting's `clear_the_landing`): a lying body set down beyond the
  hull takes its ragdoll with it (`moved`). play_vehicle_impacts.rs `run_over` and play_vehicle_ai.rs `reacts` pass a lying body by.

#### Test hooks

None of its own: Vehicles 9's (`BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_VEHICLE_LEAVE`, `BF_TEST_COMMAND`, `BF_TEST_ORDER`,
`BF_TEST_NPC`, `BF_TEST_KILL`, `BF_TEST_HURT`, `BF_TEST_DIE`), `BF_TEST_VEHICLE_ROLL` (an overturn) and `BF_TEST_VEHICLE_RIGHT`,
`BF_TEST_FREECAM` (a look at the seats from outside the ride's camera) and `BF_SCRIPT_CAM` (a cutscene's camera). `BF_VEHICLE_LOG`:
* the boarding line ends "drawn sat from its next step (#668)", "drawn kneeling from its next step (#668)" or "hidden (its model isn't
  drawn seated, #668)";
* "t S: <who> gets out of <hummer>'s <seat> seat: the hummer rolled over: thrown out (#668); at [..] on the <side> side, limp at V m/s
  ([..]); health H of M". A side is its door's: on a hummer past its side (on its roof) the door faces where the other one did upright,
  and the line says so, "on the driver's side (the hummer past its side: where its passenger's door faced upright)" (the player's leave
  line too, and a rider's way out at a ride's end);
* "t S: nobody boards <hummer> with the player: it lies on its side or its roof, and its riders would be thrown out (#668)";
* a mate down after a throw "stays out of <hummer>: held, frozen, in the air, using something or thrown out of a hummer";
* the controlled rider thrown out: the leave line's "the controlled character was put out of its seat last frame (a script took hold
  of it, it left the world, or the hummer rolled over and threw it out: #668)".
`BF_RAGDOLL_LOG` logs a thrown body's ragdoll as it is built ("ragdoll: N bones, ... Death { velocity: .. }") and, if it dies lying, its
frames as the corpse's. `BF_ENEMY_LOG`: a hit on a friendly NPC in a seat or lying whose personality draws a reaction ends "(no reaction:
in a hummer's seat)" or "(no reaction: lying limp, thrown out of a hummer)"; `BF_COMBAT_LOG`'s line for a mate says "held in place (lying
limp, thrown out of a hummer)".

#### Verified

The base recipe is Vehicles 9's: `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N at about (N + 1) / 15 s), sdm_e10 with
`--test`, `BF_START=10`, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6`, `BF_VEHICLE_LOG=1`, `BF_TEST_VEHICLE_ENTER=1.5` unless said;
the frames were looked at, the sheets named are in the developer's scratchpad (`t668dev/`), not the repo.
* **The seats from outside** (`BF_TEST_FREECAM`; `sheet_side.png`, `sheet_top.png`, `sheet_cab.png`): from the side
  (`2.0,13.5,18.6,-22.5,-90,-8`, 60 frames) Flint and Brutus sit on the bed's boxes, heads and shoulders over its sides; from above
  (`2.0,20.2,23.5,-23.3,0,-89`, 45) they face each other across the bed, their knees toward the middle line and their feet on its
  floor, apart; from inside the cab (`2.0,21.2,18.75,-22.55,90,-22`, 45) Hawk sits in the front passenger's seat facing the front, her
  feet on the floor ahead of her. The cab's windows are drawn opaque, so the chase view shows the bed's two and not the cab's
  passenger. The cab's camera as the hummer drives off (`BF_TEST_DRIVE="2.5,0.3,0;5.5,0,0"`, 60 frames, `sheet_cabdrive2.png`):
  frames 37 to 46 (to 1.8 m/s, 0.6 m on) she goes off to the left still sat in her seat, the front wheel, the bed and a bed rider's
  boots going with her.
* **Driving** (`BF_TEST_DRIVE="2.5,1,0;4.5,0.6,1;6.5,0.6,-1;8.5,0,0"`, 150 frames, `sheet_chase.png`): to 10.7 m/s, a turn at up to 41
  degrees a second, down a 2.4 m slope and into the pond, where it floods at 6.80; frames 30 to 149 have the two in the bed sat on their
  boxes all the way, turned and tilted with the hummer, never through its sides.
* **Each of the four** (`BF_TEST_COMMAND="0.5:hawk"`: Hawk drives, Tex rides; the side and top cameras above, 60 frames each,
  `sheet_tex_side.png`, `sheet_tex_top.png`): Tex sits on the right box with his gun across his lap, Flint facing him, Brutus in the cab
  ("drawn sat" in the log). Hawk, Brutus and Flint are seen in the runs above.
* **Friendly NPCs** (`BF_TOOLS_LOG=1 BF_TEST_KILL=2 BF_TEST_NPC="0.5,shrike soldier,friend,dummy,23.5,-27,18.5;0.5,hunter lord,friend,dummy,23.5,-25,18.5"
  BF_TEST_VEHICLE_ENTER=8.0 BF_TEST_FREECAM=8.5,13.5,18.6,-22.5,-90,-8`, 140 frames, `sheet_npcs_side.png`): "Hunter Lord (a friendly
  NPC, for a dead mate's seat) boards ... into the back left seat ...: hidden (its model isn't drawn seated, #668)", "Shrike Soldier
  ... back right ...: drawn kneeling"; frames 128 and 139 show the Shrike kneeling in the bed facing the front, gun forward, and no
  hunter lord. A Confed Marine in its place (`BF_TEST_NPC="0.5,confed marine,friend,dummy,23.5,-27,18.5"`, `sheet_npc_marine.png`):
  "drawn sat", sitting on the far box facing the middle line.
* **A cutscene's camera** (`BF_SCRIPT_CAM=2.5,13.5,18.6,-22.5,-90,-8`, 60 frames, `sheet_cine.png`): frames 38 to 59, the test's
  cutscene camera, show the bed's two sitting as in the ride's view.
* **Shot at in a seat** (`BF_COMBAT_LOG=1 BF_TEST_NPC="0.5,brutus,enemy,fight,18,-9"`, 180 frames): the enemy Brutus's blades strike
  Hawk's posed body in the front passenger's seat, "Bip01 R Forearm 0.5", "Bip01 L Thigh 1", "Bip01 R Calf 0.5" (surfaces, not
  "(nearest)"), at [19.4, 18.0-18.3, -22.12], 0.4 m ahead of her hips where her thighs and arms are; she goes from 65 to 11.2 hit
  points by 12.8 s, each hit "held in place (in a hummer's seat)".
* **Dead in her seat, then A** (Vehicles 9's recipe: `BF_RAGDOLL_LOG=1 BF_TEST_HURT="hawk,500,3.0" BF_TEST_VEHICLE_LEAVE=5.5`, 105
  frames, `sheet_hurt2.png`): at 3.07 "hawk gets out of fv_hummer_0's front passenger's seat: dead; at [22.64, 16.88, -22.79]"; frame
  45 shows her standing at the driver's door, 46 to 50 falling, 56 lying, her ragdoll's trunk 0.81 m over the floor as it starts. At
  5.53 Brutus and Flint get out with the player: frame 82, the end's, shows both standing at the doors. **Corrected before the commit**:
  the first build drew a body out of its seat in its sitting pose for that frame, at a standing body's height (sat in the air at the
  door; frame 82 of `sheet_hurt_leave_zoom.png`), and the dead one fell from there (frames 45 to 48); `stand_up` now draws the step's
  pose from before the legs were bent.
* **The controlled rider killed in her seat** (`BF_RAGDOLL_LOG=1 BF_DEATHCAM_LOG=1 BF_TEST_COMMAND="3.0:hawk" BF_TEST_DIE=5`, 150 frames,
  `sheet_ctrldie.png`): at 5.07 she is set down at [22.64, 16.88, -22.79], Brutus and Flint out beside her, Tex where his body stands;
  frame 76, the death's, shows the two standing by the hummer and the bed empty; the death camera turns about her at the door.
* **Overturned** (`BF_RAGDOLL_LOG=1 BF_TEST_VEHICLE_ROLL="2.5,90"`, 105 frames, `sheet_roll90_zoom.png`): at 2.53 all three "the hummer
  rolled over: thrown out (#668)", "limp at 1.50 m/s", their three ragdolls built the next frame; frame 37 shows Flint sat on the ground
  at her spot, 38 to 44 toppling, 50 to 58 lying, 61 to 66 getting up, 70 standing. **Corrected in the first build**: a thrown sitter sat
  in the air at a standing body's height for two frames before its ragdoll fell; `throw` sets it down sat on the ground. On its roof
  with the player in the back left seat (`BF_TEST_COMMAND="2.0:brutus" BF_TEST_VEHICLE_ROLL="3.0,180"`, 120 frames,
  `sheet_roll180hand.png`): at 3.07 the ride ends ("... or the hummer rolled over and threw it out: #668"), Tex gets out where his body
  stands, Brutus is down and up by frame 76. Killed while lying (`BF_TEST_HURT="hawk,500,3.0"` with the roll at 2.5 and
  `BF_TEST_FREECAM="2.4,21.0,21.0,-27.5,-165,-41"`, 90 frames, `sheet_rollhurt2.png`): no ragdoll built at her death, her limp one goes
  on as the corpse's (frames 46 to 89 her body lies where she fell; Brutus up by 75).
* **Tilted short of the throw** (`BF_TEST_VEHICLE_ROLL="2.5,45"`, 75 frames, `sheet_roll45.png`; `"2.5,60"` and `BF_TEST_VEHICLE_RIGHT=4.0`,
  120 frames, `sheet_roll60right.png`; both `BF_TEST_FREECAM=3.0,20.2,19.0,-31.0,180,-10`, from behind): the riders keep their seats,
  leaning with the hummer; righted from 60 degrees (4.00 to 5.20), they turn with it (frames 60 to 72) and sit upright again (80).
* **Repeats** (#240): the dead-in-her-seat recipe twice on the final build, 0 of 105 frames differ; the driving recipe on the two
  builds before it (they differ in the throw's set-down and `stand_up`, neither of which a ride with no end reaches), 0 of 150; the
  overturn's on the build before the final one and on the final one, 0 of 105.
* **No change without riders** (main's 34d5ad3, `bf_main/bf_play_34d5ad3.exe`, against the final build, with it merged, `python
  tools/capture_diff.py frames`): 0 pictures differ in each of ten pairs: the squad on foot (120 frames), a ride alone (the mates in
  GUARD, 135), an enemy shooting the driver (#558's, the mates in GUARD, 120), a mate's death on foot (`BF_TEST_HURT="hawk,500,1.0"`,
  105), the controlled character's (`BF_TEST_DIE=2`, 120), #635's righting alone (`BF_TEST_VEHICLE_ROLL="2.0,180"
  BF_TEST_VEHICLE_RIGHT=4.5 BF_TEST_VEHICLE_LEAVE=8.0`, 150), a hand-over and orders on foot (120), an enemy fighting the squad on foot
  (150), a hummer on its side alone (`BF_TEST_VEHICLE_ROLL="2.5,90" BF_TEST_VEHICLE_LEAVE=5.0`, 120) and a hummer destroyed under the
  driver (`BF_TEST_VEHICLE_DAMAGE="4.0,150"`, 120; since #677 `"4.0,600"` or `"4.0,150,10"`: 150 BALLISTIC no longer destroys it). The same ten against main's bb5c346 (the first build) and aab4b05 (the review's
  fixes before that merge): 0 in each, but for one picture of the last against aab4b05 (frame 96, one pixel off by one level), which a
  second run of the same build differed from the first by as well, and matched main: one run's, not the change's.
* `cargo test` (the final build, main's 34d5ad3 merged): 179 library tests and 1220 of bf_play pass, among them
  `a_sitter_puts_its_feet_on_the_floor_ahead`, `the_bed_seat_is_a_chair_on_the_box`, `the_bed_riders_face_each_other`,
  `a_hummer_on_its_side_throws_its_riders`, `the_hidden_sets_are_the_product_owners`, the review's
  `brutus_clips_sit_lower_and_further_back_in_the_cab` (play_vehicle_seated.rs) and #561's `the_riders_sit_inside_the_hull` with the
  side boxes, `FRONT_IN` and the kneel's points (play_vehicle_ai.rs).

The review's round (2026-12-11; the same base recipe, sheets in `t668dev/`), run on the build with main's aab4b05 merged; the
regression pairs above, the cab's sweep and the hit parts' run again or first on the final one, main's 34d5ad3 merged as well:
* **Brutus in the cab** (`CAB_FIT`). Brutus alone in the front passenger's seat (`BF_TEST_ORDER="flint,guard@0.5;hawk,guard@0.5"`,
  `BF_NO_HUD=1`), twelve free-camera views outside the hull from 2.2 s, 0.5 s each (the tester's seven: over the cab, high in front,
  high outside the passenger's door, high outside the driver's, low in front, over the cab from behind, the left front quarter; then close
  over the windshield and the roof, outside the passenger's door, at the roof's edge over it, and grazing the windshield's foot over the
  hood), 125 frames, each view's middle three frames diffed against main's capture with the same hooks (the rider hidden there), a pixel
  differing where a channel is off by more than 24 (the tester's method). At the seat's own place 5 to 2283 pixels differ in eleven of the
  twelve (his snout through the windshield's foot and its pillar, the tip of the gun on his back through the roof: `sweep_sw_0.png`);
  with the fit none in any (`sweep_sw_fit.png`), nor in any of 210 frames of five views held 3 s each (the windshield, the roof, its edge,
  over the cab, the windshield's foot: the idle's whole cycle). The sweep behind the values (in, down, back, m): the gun's tip clears the
  roof from 0.04 down (0.02 leaves 1 to 15 pixels a view at 0.10 and 0.15 back); the snout clears at 0.04 / 0.10, 0.06 / 0.05, 0.10 / 0.05,
  0.10 / 0.15, not at 0.04 / 0.05 (10 to 177), 0.06 / 0 (626 to 1221) or 0.10 / 0 (46 to 123). A Feral Colonist in his place
  (`BF_TEST_HURT="hawk,500,0.3;flint,500,0.3;brutus,500,0.3" BF_TEST_NPC="0.5,feral colonist@sdm_feral,friend,dummy,17.6,-21.8"`) came
  through the windshield's foot by 4 to 24 pixels in eleven views unfitted, none fitted (nor over the 3 s holds); a Feral Outcast none.
  From inside the cab (`brutus_fit_inside.png`) he sits lower and further back, his snout clear of the windshield. On the final
  build, against main's 34d5ad3: none in the twelve views (`sweep_sw_fit2.png`), and from inside he is drawn sat
  (`brutus_fit_inside_merged.png`).
* **A friendly NPC hit in its seat** (`BF_TEST_HURT="flint,500,0.3;brutus,500,0.3" BF_TEST_NPC="0.5,shrike soldier@e34,friend,dummy,17.2,-26.5;0.5,confed marine,friend,dummy,16.5,-28.5"
  BF_TEST_NPC_HP="1.0,1,400;1.0,2,400" BF_TEST_EFFECT="3.0,h_ece33110,20.2,-24.8" BF_ENEMY_LOG=1`, 100 frames,
  `BF_TEST_FREECAM=2.0,15.8,21.2,-24.7,-90,-38`, `react_bed5.png`): Hawk boards the cab, the campaign Shrike and the marine the bed. The
  Supermutant's pound in the bed reaches them through play.rs `hurt`, as a shot does, with an attacker on the record; a dummy knows no
  enemy, so the Shrike's `default` personality draws KNOCKDOWN 1 : STUN 1. "Shrike Soldier: 3.3 damage, no enemy known:
  EVT_DAMAGED_NO_ENEMIES -> EVT_USER2", then "(no reaction: in a hummer's seat)"; main's aab4b05 "KNOCKDOWN plays clip 24 slot 2" at 2.80
  on its hidden body. Frames 40 to 80 show the Shrike kneeling and the marine sat through the blast. Put out of the wreck at 6.47
  (the pound kills the hummer, 150 frames: `react_bed4`), the Shrike's next hit draws its knock-down on foot, as before. The marine's
  personality has no EVT_USER2 entry: nothing on either build. An enemy set to fight shot the driver through the hull until the hummer
  died (#649's rule) and never a rider, so a blast was used.
* **A dead rider's guns** (`BF_TEST_HURT="flint,500,3.0" BF_TEST_DRIVE="4.0,0.6,0" BF_PICKUP_LOG=1`,
  `BF_TEST_FREECAM=2.2,14.5,17.6,-24.5,-90,-3`, 150 frames, `guns.png`, `guns_zoom.png`): "flint dies and lets go of L-Shot-50 (6
  rounds) at [22.94, 18.08, -22.94]" and the LZR-10 at [22.61, 17.72, -22.56], by her body at its door spot [22.64, 16.88, -22.79]. The
  round's first build let them go in her seat, where they hung 1.7 m up once the hummer drove off (main lets them go there too, at
  [19.84, 18.86, -24.44], and none is seen); frames 90 to 148, the hummer gone, show her body and the guns on the ground, nothing in the
  air.
* **Thrown onto the roof** (`BF_TEST_VEHICLE_ROLL="2.5,180" BF_TEST_HURT="hawk,500,3.2;flint,500,4.2" BF_SOUND_LOG=1`,
  `BF_TEST_FREECAM=2.0,13.0,18.3,-22.6,-90,-12`, 100 frames, `roll180_die.png`, `roll180_die_zoom.png`): the throw lines say "on the
  driver's side (the hummer past its side: where its passenger's door faced upright)"; the three landing thuds (f171dd0e) at 2.80 and
  none more for Hawk, killed lying at 3.20; Flint, killed at 4.20 halfway up, falls from the pose drawn (frames 63 and 64 the same
  crouch, none upright), her fall's thud at 4.60.
* **A wreck or a righting while they lie** (`BF_TEST_VEHICLE_ROLL="2.5,90"` with `BF_TEST_VEHICLE_DAMAGE="3.0,500,10"`, 90 frames,
  `wreck_lying.png`; with `BF_TEST_VEHICLE_RIGHT=3.2` instead, 100 frames, `right_lying.png`; from above): nobody lay where the wreck's
  doors or the righted hull would stand ("flint stands 2.00 m from its collision: clear of it: left where it stands"), so `moved` wasn't
  reached; they get up beside the wreck and the hummer.
* **A lying body's hit parts** (the final build; `BF_TEST_VEHICLE_ROLL="2.5,90" BF_HIT_PARTS=1 BF_NO_HUD=1`,
  `BF_TEST_FREECAM=2.4,18.6,20.0,-22.0,0,-89` over Flint's spot, 72 frames, `parts_lying.png`, `parts_lying_zoom.png`): the parts a
  blade's sweep, a blast and a liquid meet (`BF_HIT_PARTS`' outlines, play_damage.rs `posed_parts`) lie on her body as drawn from her
  fall (frame 40) through her lying (44 to 60) to her get-up (62 to 71), the head's over her hair, the legs' over her boots, with no
  second set where her sitting pose was.
* **A heal in a seat** (the recipe above from the driver's seat, `BF_TEST_FREECAM=2.5,21.0,18.85,-22.5,90,-18`, 90 frames,
  `heal_seat.png`): Hawk is healed 20 to 65 at 3.47; frames 48 to 61 her use clip brings the medkit to her lap over her bent legs, 64
  back to the idle, gun down.

#### Guessed, not done, found

* **Guessed** (each says so in its comment): Brutus's and the Ferals' place in the cab (`CAB_FIT`, 0.08 m down and 0.12 back: a fit by the
  pixel diffs above, the margins about 0.04 and 0.07 m; since [#984](#vehicles-the-hummers-cab-984) the seat's is measured on each
  body's own head, and this one is the lean's, `LEAN_FIT`); the throw's tilt (`THROWN_TILT` 80 degrees, the product owner's "past about 90"
  taken short so a hummer at rest on its side throws every time), its push (`THROW_OUT` 1.5 m/s), the time down (`DOWN_TIME` 1.5 s; the
  get-up's 0.45 s is the knock-down's before #471), how far over the box a bed rider sits (`ON_BOX` 0.1 m), where a kneeler kneels in the
  bed (`BED_KNEEL_SIDE` 0.4 m), the range an ankle's measured height is kept in (`SOLE_RANGE`). A thrown rider's ragdoll starts at its door
  spot, sat on the ground, not in its seat: the hull's collision faces outward, so a body let go inside it would fall through its floor and
  get up inside the hull's footprint.
* **Not done**: a pose for the hunter lord, the hounds and the Shadoon (hidden, the product owner's call); the cab's windows seen through
  (the product owner's call: they stay opaque, so the cab's passenger is drawn but not seen from outside the cab); a clip to get in or out;
  a fall out of the hummer as it turns over (the throw is at the frame it passes 80 degrees, from the door spots); the riders shooting out
  (#679's, below); two kneelers side by side in the bed (two Shrikes) were not staged: their kneels are 0.8 m apart and each reaches 0.49 m
  to its right (leads.md §5), so they may touch.
* **Not run**: a script's own cutscene with riders (the test's camera is the same rule, `camera_shown`); m08_b's and mp8's hummers; a
  follower or Kingman riding (Biped: sat, from the leads' renders only); riders in a liquid that rises over the bed; a rider getting
  out during a righting's turn. From the review's round, in the code only: a lying body asked to dodge or dive or under a hummer's
  wheels, the script log's `lying`, and `moved` (a wreck's doors or a righting's landing over a lying body: nobody lay in their way in
  the two runs above).
* **Found**: (1) "the AI sees <who> in ...'s <seat> seat" is printed once, at the boarding, so it gives the seat's own points; from the
  next frame the AI aims at the posed bones (`points`), which no line prints. (2) The leave line of a controlled rider thrown out says
  "the body stays where it is parked, at [..]" with the AI driver's parked spot (play_vehicles.rs `leave` prints `Session::parked` for
  any ride's end with no exit spot, #561's put-out rider's too), not where the throw set the rider down (`sheet_roll180hand.png`'s run:
  "at [22.62, 16.88, -22.79]", Brutus thrown to [17.71, 16.88, -23.57]).

### Vehicles: a damaged hummer shows it (#663)

A hummer losing hit points shows it before it dies: light smoke from its bonnet at half its hit points, black smoke and bursts of
sparks with a zap at a quarter, a fire on the bonnet with its crackle at a tenth, and the engine of the one the player rides misfires.
The ridden hummer's bar flashes on every hit and its frame blinks red at a quarter. **The stages are the demo's own, invented** (the
game has none: below); **every effect and sound is the game's own**. The product owner's decisions on the ticket: the stages, their
look and the bar's flash and blink (2026-12-10), and the orange `wmat_metal2` sparks for the bursts rather than `breakup_autocan`'s
blue arcs (2026-12-11). The leads are `todo/drafts/hummer-damage-cues.md` and the ticket; no footage exists or can (the game shows
nothing to film).

`src/bin/play_vehicle_damage.rs` is most of it. It reaches the rest through small edits: `ale_fx.rs` (`AleEffect::carried`,
`with_carried`: an effect whose particles ride on it), `play_hud.rs` (the bar widget's rules shared: `LOW_HEALTH`, `low_blink_step`,
`brightened`, `low_red`, and the brighten and blink constants made visible to the module beside it), `play_vehicle_hud.rs` (the flash
and the blink), `play_vehicle_sound.rs` (`hum` applies the misfire's dip; `heard_at` shared), `play_vehicle_wreck.rs` (`wreck` and its
`Wrecks` visible to the ordering) and `play.rs` (the module, its plugin, `borrow` at a hummer map's load). Read from default.xbe (rows in
the [code map](../code-map/README.md): hud.md's bar widget rows `FUN_000b6cc0`, `0xb71d0`, `FUN_000b73d0`, `FUN_000b75a0`,
`FUN_000b76c0`, `FUN_000b7850`; damage-and-combat.md's `FUN_002232d0`, `FUN_00156e50`; effects-ale.md's `0x219950`, `FUN_0015b000`;
ai.md's `0x116180`, `FUN_0001ab90`; weapons-and-projectiles.md's `0x22a450`; other.md's `FUN_001fe3d0`; levels-and-triggers.md's
`0x18e7a0`; sound.md's `FUN_00314e64`).

#### What the real game does

Nothing like it. No object shows its damage before it dies: take-damage (`FUN_002232d0`) posts CBT_DAMAGED and lowers the hit points,
a game object's handler (`FUN_00156e50`) answers CBT_DAMAGED with the trigger event DAMAGED (`FUN_001fe3d0`), its push and the cash, and
a turret's (`0x22a450`) hands it on the same way; nothing on the path reads the share of hit points left. The game's only steps by a
share of health are a character's brain's (EVT_HEALTH_PCT_75, _50 and _25, `0x116180`) and the squad's EVT_HEALTH_LOW at 50
(`FUN_0001ab90`). The hummer's type (`fv_hummer`, 100 hit points) has empty attached-effect slots and an empty debris list, no damaged
mesh or texture, and no engine or exhaust point (its four hardpoints are a row across the rear bed); the data has no sputter, alarm or
warning sound. The bar widget the hummer's bar copies (Vehicles 4) has the rules the bar now follows: a fall of its value brightens its
fill to 1.0 and a rise to 0.5 (`FUN_000b7850`), which fades 0.5 a second (`FUN_000b75a0`) as the fill is mixed toward white
(`FUN_000b73d0`), and at or under a quarter of its most (`FUN_000b6cc0`'s +0x68, 0.25) a triangle wave (`FUN_000b76c0`) tints its frame
red half the time (`0xb71d0`).

#### What is the demo's own

* **The stages** (`Stage::of`): the share is the hummer's hit points (`Scenery::hit_points`: shots, blasts, crashes and the hooks all
  go through the object's own damage, Vehicles 7) over its full, the more of its type's and what it had at the map's start (100 on every
  map). The ride HUD's bar takes its full by the same rule as the ride starts, so the two can differ only under `BF_SCENERY_HP`, for a
  hummer given more than its type's 100 and hit before the ride: the stages then go by the map's start and the bar by the ride's, and
  the bar's red blink need not come with the black smoke. A stage starts when the share is **at or under** its threshold, as the bar's
  blink does: `LIGHT_SMOKE_AT` 0.5, `BLACK_SMOKE_AT` 0.25 (the bar widget's own, so the black smoke comes with the red blink) and
  `FIRE_AT` 0.10, all **invented**. They are the hummer object's, ridden or not: a parked hummer that has been shot smokes too.
  * **Stage 1, light smoke**: `smoke_light` (h_1833ec64: a thin pale plume, cards 0.5 to 1.6 m); the ridden hummer's engine misfires
    every 4 to 8 s (`MISFIRE_GAP_LIGHT`).
  * **Stage 2, black smoke and sparks**: `breakup_autocan_smoke` (h_e2f46e7b, the human turret's wreck slot's smoke, which the game never
    starts as it is `is-static`, `FUN_0015b000`: cards 1.05 to 3.71 m, grey 0.45 at its birth darkening to 0.11, at most half opaque)
    in place of the light smoke; **a burst of `wmat_metal2`'s orange sparks** (h_0a036f4d, the spark half of a metal hit: the product
    owner's choice of 2026-12-11) as the stage starts and then every 1.5 to 4 s (`BURST_GAP`), at a random point of the bonnet's top
    (82% of them, by its area) or of the grille (`burst_point`), each with **the zap** h_0a631667 at the point (the game's console and
    big lamppost breakups play it); the misfires every 1 to 3 s (`MISFIRE_GAP_HEAVY`).
  * **Stage 3, fire**: `trashfire_outside` (h_edc1ab42, the outdoor trash fires' flames) and its light `light_campfire` (h_fe12ab97)
    under the black smoke, and **the fire loop** `obj_casp_chopperburn` (h_f5c6b0a2: e01's downed chopper's burn, 2.35 s, falloff 10 and
    50 m, so it is heard from the ride's chase view, which the trash fire's own loop, 3 and 10 m, is not), fading in over 0.3 s, its
    volume set each frame by its distance from the listener (the game's rolloff, `FUN_00314e64`). The misfires go on.
  * **The death** is Vehicles 7's blast, wreck and fire. The frame the hummer dies, a frame before the swap, **its stage effects die
    down** (no new particles; those out live their lives, as a hardpoint effect's going does, #308), its sparks and misfires stop and
    **the fire loop fades out** over 0.3 s. A hummer broken, or taken away by a destroyer trigger, does the same. **The map editor's
    deletion doesn't**: it puts the hummer 1000 m under where it is and hides it, without taking it away (editor.md), and the cues
    follow it there, as a deleted sconce's flame burns on under the map (Not done, below).
* **Where on the hummer** (`BONNET`, 0, 1.62, -1.90 in its own frame): the middle of the top of the bonnet's geoset
  (`BF_PART_DUMP=f624d98a`). The stage effects stand there upright, turned to the hummer's heading, and follow it each frame. The
  smoke's particles stay where they were born, so a moving hummer trails its smoke; **the fire's and its light's ride on the effect**
  (`AleEffect::with_carried`: the trash fire's emitter says its particles are not attached, h_e2999ffd false, which left in the world
  laid its 0.8-1.6 s flames 12 to 24 m behind a hummer at its top speed), so the fire stays on the bonnet. A hummer on its roof keeps the
  point in its own frame, under the hull near the ground: its flames show between the front wheels.
* **The misfire** (`Misfire`): the data has no sputter, so the cue is #639's engine voice dipping: at once to 0.3 of its volume and a
  quarter of an octave down (`MISFIRE_VOLUME`, `MISFIRE_OCTAVES`), back in a straight line over 0.1 to 0.3 s (`MISFIRE_LENGTH`). Only
  while the player rides the hummer and its engine runs (not flooded, not in a quiet world).
* **Under a liquid** (#650): while the bonnet's point is in a liquid (`Arena::liquid_inside`) the stage effects die down, no sparks
  burst and the fire loop stops; they start again when it comes out. A hummer in a liquid, wading or flooded, whose bonnet is over the
  surface goes on smoking and burning; a flooded one's engine is dead, so it misfires no more.
* **The bar** (play_vehicle_hud.rs `RideHud::step`, while the player rides it): a hit flashes the fill toward white, 1.0, and a rise of
  its hit points 0.5, fading 0.5 a second (gone 2 s after a hit; the bar's first frame doesn't flash); at or under a quarter of its full
  the frame blinks red and glass, about a second each (`hud::low_blink_step`, the character bars' wave; the red copy of each frame piece
  is made with the bar, `hud::low_red`, the demo's character frames' tint by luminance). With the HUD off there is no bar, so neither
  shows; the effects and the sounds are the same. The body's bars are not touched.
* **The random** for the gaps, the burst points and the effects' seeds is each hummer's own (`Hummer::random`, the game's LCG step from
  its placement's name), not the shots' `GameRandom`, so a hummer's cues move no shot's damage roll or effect and `BF_STATE_LOG`'s `rnd`
  stays what the shots make it (#639's precedent).
* **Sounds borrowed** (`borrow`, at a hummer map's load, through `Game::load_sounds_from`, noted in `Game::borrowed_sounds`): the zap is
  in mp8's and e16's libraries, not the other hummer maps', so it is read from mp8 (else e16); the fire loop is in e01's library alone,
  streamed, read from e01 with its language bank. On sdm_e10 the two take 143 to 149 ms of the map's load on this machine.
* **Quiet**: the sounds stop for a quiet world (a cutscene that has it, the map editor's edit mode, the player's death: the engine's
  rule) and at the map's end, which takes every entity the map made; the effects and the sparks don't stop for a quiet world.

#### Where it runs

One system, `cue`, in the ride's schedule (`VehicleUpdate`), after `vehicle_wreck::wreck` and `vehicle_camera::place_view` (the hummer
has been driven, the listener is the ride's eye) and before `vehicle_sound::hum` (which reads the misfire's dip). The three orderings
need none of the others' commands, so they are `*_ignore_deferred` and add no sync point. No system is added to `Update`. The per-map
state is a component on its own entity, made at the map's first frame (play.rs `end_play` takes it with the map, as Vehicles 7's
`Wrecks`). `BF_SCHEDULE_DUMP` against main: only `VehicleUpdate` differs: `cue` sits between `vehicle_hud::update` and `hum`, and `hum`,
unordered with `vehicle_hud::update` and `vehicle_horn::sound`, now runs after them (main ran it first).

#### Test hooks

None of its own: Vehicles 7's `BF_TEST_VEHICLE_DAMAGE` (name the hummer in each entry when the ride starts on the same frame: the hook's
strike runs before the take-over, so an unnamed first strike goes to the nearest hummer, not the one being got into) and the ride's
hooks. `BF_VEHICLE_LOG`:
* the map's start: "hummer damage: N hummers with hit points on this map (light smoke at or under 0.5, black smoke and sparks at 0.25,
  fire at 0.1 of their full)";
* each stage: "t S: fv_hummer_0 (object 131) is at stage 2 (black smoke and sparks): 25.0 of 100.0 hit points (0.25 of its full):
  breakup_autocan_smoke (h_e2f46e7b) starts at the bonnet's point [..]; smoke_light dies down";
* each burst: "t S: fv_hummer_0's sparks (wmat_metal2, h_0a036f4d) burst from the bonnet's top at [..], with the zap 0a631667 (read
  from mp8's libraries); the next in 3.09 s";
* the bonnet in a liquid: "... is under a liquid's surface: its stage effects die down, no sparks, no fire loop" (and "out of");
* the death: "t S: fv_hummer_0 is destroyed at stage 3 (fire): its stage effects die down (breakup_autocan_smoke, trashfire_outside,
  light_campfire), its sparks and misfires stop";
* the bar's: "... its fill flashed to 1.0 toward white (a fall: FUN_000b7850), fading 0.5 a second", "the fill's flash has faded",
  "the bar's frame turns red (the low blink: ...)" and "is glass again".

`BF_SOUND_LOG`: the borrowed sounds and where they came from, and the time they took; each zap as a world sound; "sound f5c6b0a2 looping
(the fire loop of fv_hummer_0), read from e01's libraries", its volume about every 0.5 s and "stops (..., destroyed; fading out over
0.3 s)"; "the hummer's engine misfires (fv_hummer_0, stage 3 (fire)): 0.24 s, down to 0.3 of its volume and 0.25 oct at once, back by
its end; the next in 2.31 s", and the engine's own line ends ", a misfire's dip x 0.53 -0.17 oct" while one dips.

#### Verified

Recipes with `BF_MUTE=1 BF_BACKGROUND=1` (but the sound check), `BF_CAPTURE` at 15 fps (frame N is at about (N + 1) / 15 s),
`BF_VEHICLE_LOG=1`, the stages' damage `BF_TEST_VEHICLE_DAMAGE="1.0,50;3.0,25;5.0,15;8.0,500,10"` unless said (since #677's
BALLISTIC, LASER and PARTICLE x0.25, `"1.0,200;3.0,100;5.0,60;8.0,500,10"` reaches the same hit points: [above](#rounds-take-a-quarter-677)), the branch with main's
98190f4 merged in, against `bf_main/bf_play_98190f4.exe` (main) where a comparison is said. The run folders' sheets and logs are in the
developer's scratchpad (`t663dev/`), not the repo.
* **Parked, in sdm_e10's garage** (`BF_MAP=sdm_e10 BF_TEST_GOTO=47.2,-22,47.2,-23`, 135 frames): stage 1 at 1.00, stage 2 at 3.00
  with the first burst ("the next in 3.09 s") and the light smoke dying down, stage 3 at 5.00, a burst at 6.13, the die-down at 8.00
  and the swap at 8.07, as Vehicles 7's. Frames 36 to 54 the pale plume rising off the bonnet, 63 to 72 the darker, thicker column,
  81 to 117 the flames on the bonnet's front lighting the garage's walls and floor gold under the column, 126 the blast
  (`sheet_parked_final.png`). The sparks at 9.5 m in the dark garage are a flash and a few small orange sparks rising and scattering
  (frames 43 to 48 of the first build's run, x3 crops: `sheet_parked_c.png`). Its log is main's line for line plus the seven of this ticket. **Two runs, 0 of
  135 differ** (`capture_diff.py frames`).
* **The ride** (sdm_e10's open ground, Vehicles 4's drive: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;3.5,0.5,-1;9.0,-1,0;11.5,0,0"`, 165
  frames): turning left at 7.6 m/s the smoke trails behind and outside the turn at the bonnet's height (frames 66 to 92) and the
  flames stand on the bonnet's front (78 to 92), lighting the hummer's roof and the tower beside it. The bar: no flash at 1.00, the
  bar's first frame; the fill white at 3.00 (frame 45) and the frame red (45 to 55), glass at 4.00 (60 to 70), the flash gone at 4.93
  (29 frames); white again at 5.00, red from 5.07 (76 to 92) (`sheet_ride_a.png`, `sheet_ride_b.png`). At 6.20 a crash at 7.2 m/s (13.2
  NORMAL, #557) takes the last 10 hit points: the die-down, the player out and the swap at 6.27.
* **The fire on a moving hummer, a whole turn** (Vehicles 4's full-lock circle: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,22.34,10,94.6
  BF_TEST_GOTO=14,10,14,10 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,0.4,-1"`, 150 frames): the flames stay on
  the bonnet for the 3 s from 5.00 to the death at 8.00 at 6 m/s round the circle (frames 82 to 117), the tower lit gold as the hummer
  passes it; the frame red at 3.00, glass at 4.00, red at 5.07, glass at 6.13 and red at 7.20 (about a second each: 15 or 16 frames);
  the flashes gone at 4.93 and 6.93. Destroyed with the player aboard at 8.00: the die-down that frame, the player out, the swap at 8.07
  (`sheet_circle_a.png`).
* **The HUD off** (the circle with `BF_NO_HUD=1 BF_SOUND_LOG=1`, 135 frames): "no bar (the HUD is off)", no flash or blink lines, no
  bar in frames 40 to 110 (the leave line stays, Vehicles 4's rule); the smoke, the flames, the zaps, the fire loop and the misfires as
  with the HUD (`sheet_nohud.png`).
* **Outdoors-lit, another map** (mp8's `fv_hummer_2` under its shed: `BF_MAP=mp8 BF_TEST_GO_AT=100 BF_TEST_GOTO=0,0,0,0
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_2 BF_TEST_RSTICK="1.2,1,0,0.75"`, each damage entry naming `fv_hummer_2`, 135 frames): the zap is
  mp8's own (no "read from"); in the daylight the light smoke is a pale wisp (frames 48 to 52), the black smoke a mid-grey column to the
  shed's roof (64 to 116) and the flames show over the bonnet from behind the cab (80 to 116) (`sheet_mp8.png`, `sheet_mp8_b.png`).
* **Sound** (sound on, `BF_SETTINGS=none BF_SOUND_LOG=1`, the circle without the death and with `BF_TEST_LEVEL=7.0,sdm_e10` under
  `--test`, `BF_CAPTURE_EVERY` so no frame is kept): "sound 0a631667: the damaged hummer's zap read from mp8's libraries (the map's own
  lack it)", the same for the fire loop from e01, "2 read in 143 ms"; the zaps at 3.07 and 6.20, 0.76 and 0.73 at 12 m from the chase
  view's eye; the fire loop from 5.00, 0.22 in its first frame, 1.00 from 5.53 at 12.4 m (the rolloff's first stretch, 10 to 18 m, is
  flat); a misfire at 5.53 (0.24 s; the HUD-off run, with the same draws, has the next at 7.87, 0.20 s, and the engine at 7.93 "volume
  0.33 ... a misfire's dip x 0.53 -0.17 oct"). At about 7.2 the map's end takes the state and the voices (no line of the first map's after it) and the second sdm_e10 starts its own ("hummer damage:
  1 hummers ..." again, the borrow again in 149 ms). The loop's stop at a death is the HUD-off run's "t= 8.00 sound f5c6b0a2 stops (the
  fire loop of fv_hummer_0, destroyed; fading out over 0.3 s)". What the voices sound like was not judged (no one listened).
* **A burning hummer in the pond, then on its roof** (#650's pond ride: `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0;4.0,1,-1;6.0,1,0;8.0,-1,0;11.0,0,0"`,
  the damage to stage 3 without the death, `BF_TEST_VEHICLE_ROLL=10.0,180 BF_SOUND_LOG=1`, 210 frames): it floods at 6.80 and the
  misfires stop (the last at 5.53, the next due at 7.84 never comes); its bonnet's point stays about 1 m over the surface (15.22), so the
  smoke and the flames go on as it rests in the water (frames 110 to 146). Rolled onto its roof at 10.00 the point is 0.1 m over the
  surface (a burst at y 15.32), so they still go on, the flames showing between the front wheels (150 to 209: `sheet_flood.png`,
  `sheet_flood_b.png`). **The bonnet under a liquid was not shown in the game**: no hummer map has a liquid deep enough where a hummer
  can be (sdm_e10's pond is 0.6 to 0.7 m deep under a resting hummer; mp8, m08_b and e16 have none; sdm_m03's, at (29.3, 78.9), can't be
  reached by the hooks: moved over it the hummer keeps its placement's 26 m and the ride is refused, no ground at its doors).
* **No change where nothing is damaged**, `BF_STATE_LOG=1` against main, `capture_diff.py state`, every field the same but the entity
  ids: Vehicles 4's open-ground drive with its leave (270 frames; a crash at 6.20 takes it to 86.8: the bar flashes, nothing else), the
  pond ride (300), the garage's reverse into its wall (225), mp8's ramp (150; its crashes take it to 52.2, just over the first stage),
  Vehicles 7's one-hit kill of the parked hummer (120: whole to destroyed, no stage, no line of this ticket's but the map's first),
  m08_b's ride with its riders (120) and the drive with the horn and `BF_SOUND_LOG` (195). Their logs: main's lines plus "hummer
  damage: ..." and the bar's flash lines on a hit; the sound log adds the three borrow lines, and at 10.60 the horn's fade line comes
  before the engine's in the frame (the order above), the values the same. Vehicles 4's in and out in the garage (60 frames, the bar
  shown on its own copy of the fill's image): **0 of 60 differ** from main's frames (`capture_diff.py frames`).
* **Tests**: `cargo test`: the library's 179 (2 ignored) and the demo's 1226 (1 ignored) pass, among them play_vehicle_damage.rs's
  `the_effects_are_the_games_by_name`, `the_stages_start_at_or_under_their_thresholds`, `the_draws_are_the_hummers_own_and_in_range`,
  `a_misfire_dips_at_once_and_comes_back`, `the_effects_stand_upright_at_the_hummers_heading`, and play_vehicle_hud.rs's
  `the_bar_flashes_on_a_hit_and_blinks_when_low`. `cargo build --bins`: no errors, no warnings.

#### Guessed, not done, found

* **Invented or guessed** (each says so in its comment): the three thresholds and what each stage shows (the product owner's), the
  bonnet's point and the burst points' rectangles (from the part dump), the gaps (`BURST_GAP` 1.5 to 4 s, the misfires' 4 to 8 and 1
  to 3 s), the misfire's depth and length (0.3, a quarter octave, 0.1 to 0.3 s: by ear, untested), the loop's fades (0.3 s), the
  effects' user parameter (1.0), and the choice of the zap and of the chopper's burn as the fire's loop. Carrying the fire's particles
  is the demo's choice for a moving bonnet (the trash fire's emitter leaves its own in the world). The black smoke reads dark grey, not
  black: it is the effect's own colour, drawn as the demo draws every ALE card. The sparks are `wmat_metal2`'s own size, small at the
  chase view's 10 m.
* **Not done**: a hummer the map editor copies or the test map's tool puts down has no cues (the hummers are found once, at the map's
  first frame, as Vehicles 7's wrecks are); a damaged hummer the map editor deletes keeps its cues 1000 m under the map until an undo
  brings it back or the map ends (its smoke, fire and bursts go on there and its zaps and fire loop are out of earshot, past their 30
  and 50 m: the deletion moves the object, play_editor_select.rs `delete`, rather than taking it away as a destroyer trigger does);
  the stage effects are compiled when a hummer first reaches a stage, not warmed up at the map's start (that would change an undamaged
  hummer's state log, #240); an overturned hummer's effects stay at the bonnet's point in its frame (under the hull); out of the
  ticket: a hummer burning down by itself, a damaged model, the chopper's cues (#562), the AI's reaction (#558), the riders' lines
  (#561), the character's bar (#142), a warning beep.
* **Found**: `BF_TEST_VEHICLE_DAMAGE`'s strike runs before the take-over, so an unnamed entry due on the frame a ride starts goes to the
  nearest hummer to the body (mp8's first run hit `fv_hummer_3` while the player got into `fv_hummer_2`); with the HUD off the bar's log
  line still gives the bar's units ("the bar 41.5 of 166.0 units") though no bar is drawn (Vehicles 4's line).

### Vehicles: the riders shoot (#679)

#561 put the mates in the hummer's seats and #668 drew them sat there, their guns down. Since #679 they fight from them: the two in
the bed all round, the cab's passenger leaning out of its window for drive-bys, and the rider the player is handed over to with the
usual aim and fire, from its seat. The driver doesn't fire (the roof gun is #560). **The demo's own, invented** (the product owner's
design of 2026-12-11 on the ticket, and the decision recorded there the same day that the cab's passenger leans out only while it has
a clear shot; every value is a guess, labelled so in its comment). The rules and why each was chosen are on
[squad/riding.md, "Shooting from the seats"](../squad/riding.md#shooting-from-the-seats-679); this section is where it runs, the hooks
and what was checked.

#### What the real game does

Nothing like it: the game has no vehicle the squad rides (Vehicles 9), so neither default.xbe nor the data says how a rider would fire,
and no footage can show it. What the demo takes from the game is the characters' own: their AI's sight and fire (the sensor's target,
the skill's hold, the muzzle corridor, the Squad Command modes, `ai_fire`'s bursts), their guns, the crosshair and its lock, and the
aim's bones. A rider's fire is held by the attack check's own refusals (FUN_00024f80: the skill's hold, reason 0; the muzzle
corridor's bit, reason 4; allow_combat, reason 5), whose row in [code-map/ai.md](../code-map/ai.md) lists the new users; no other
default.xbe function is relied on.

#### Where it runs

`play_vehicle_gunners.rs` (the rules) and `play_vehicle_seated.rs` (the lean, the bed's turn and the turn's rate), neither with a
plugin or a system (a system added to a schedule can reorder the others, [testtools/captures.md](../testtools/captures.md)). They are
called from:
* play.rs `update_player`: `think` for each AI rider, in place of #561's `still`. What it may fire at is what the AI's own pick chooses
  among (`candidates`: seen, a contact, within its gun's reach; the target its gates gave first), nothing while its skill or its orders
  hold its fire (`gated`; play_skills.rs and play_orders.rs `holds_fire`). A bed rider fires at the first whose line from its gun is
  clear (`line_from_gun`: `fires` from the muzzle, then the contact's muzzle corridor bit), else turns its gun up on the target and
  holds. The cab's passenger (`think_front`) takes the first within its window's reach (`window_reach`, measured from its place before
  the window, `at_window`) whose line from where its gun would be once leant out is clear (`out_line`: play_vehicle_seated.rs
  `out_of_window`, then `fires` and play_brain.rs `corridor`'s third bodies), aims at it, so leaning out, and fires once
  `line_from_gun` is clear; with none it stays sat, its gun down, or, out, holds out `LEAN_HOLD` after its line was last clear. `gate`
  for the player in a seat, before its step; the hitscan's bodies leave out everyone aboard with a rider who fires (`spares`, asked
  once per shooter).
* play.rs `step_player`: a seated body turns its own yaw and aims its upper body (`upper_aim` on while it aims), the cab's passenger
  leans (`lean_step`; `lean_pose` after the aim's bones); the aim's target comes round at `AIM_TURN_RATE` (`ease_aim`, let go with the
  aim, `aim_off`), the bed's hips turn (`turn_hips`) within the seat's limits (`aim_limits`), and the trigger waits while the upper
  body is still turning (`turning`); the aim's rays pass the hummer it rides (`ride_past`, `ray_hit_past`); a shot whose line meets the
  hummer or someone aboard is held as it leaves (`holds_shot`), and one let go passes the hummer (`past`: an instant shot's ray, and a
  bolt's sweeps through `Shot::past_ride`).
* play.rs `read_input`: the gunner's controls (`read`) while its seat holds the rest (play_script.rs `blocks_input`); `scope_levels`: no
  scope in the cab's seat (`scopes`); `follow_camera`: the follow camera is the gunner's picture (`chase_view`, the ride's chase, is the
  driver's alone; in the third person the gunner's too while a banner or the score board holds its orders, `own_view`).
* play_camera.rs `wanted_pivot`: the cab passenger's view pivots over the roof (`pivot`).
* play_vehicle_camera.rs `place_view`: under a gunner's view the ride's chase goes on unseen, isn't the listener and is kept for no
  hand-back.
* play_vehicle_ai.rs `watch`: keeps the hummer's frame as its seats were placed (`RideFrame`, `ride_frame`) and who sits where
  (`seated`); `ride_objects`: what a rider's own shot passes, as an AI's shot aimed at a rider does.
* play_vehicle_riders.rs `seat`: the gunner's body is shown or hidden by its own follow camera (hidden in the scope), no longer shown
  every frame; `all_out` and `forget`: the log's last lines are let go at a ride's end and the map's (`vehicle_gunners::forget`).
* play_vehicle_seated.rs `boarded`: the gun's hold up after a shot fired on foot ends as the rider boards.
* play_brain.rs `Sensor::scan`: a rider sees all round; `corridor` is the cab passenger's test of anyone in the way of its line out;
  `aim_hostile` (`BF_TEST_AIM_HOSTILE`) takes the gunner, its look past the hummer.
* play_bolts.rs `units_met`: a bolt a rider fires passes everyone aboard (`spares`); its sweeps pass the hummer (`fly_bolts`, from the
  shot's `past_ride`).
* play_hud.rs: a gunner's crosshair is shown (`chase_view`: hidden only under the ride's chase); play_dof.rs and play_stealth.rs: the
  depth of field and the stealth fade are its follow camera's (`chase_view`); play_reticle.rs: the reticle's ray passes the hummer
  (`own_view`, `ride_past`). The item box stays off aboard, as #561 left it (play_itembox.rs).

#### Test hooks

None of its own: Vehicles 9's (`BF_TEST_VEHICLE_ENTER`, `BF_TEST_DRIVE`, `BF_TEST_COMMAND` for a hand-over to a rider, `BF_TEST_ORDER`,
`BF_TEST_NPC` for enemies), `BF_TEST_SQUAD_HP` (hit points for the mates, so a fight lasts), `BF_TEST_FREECAM`, and for the player in a
seat `BF_TEST_AIM_HOSTILE` (the camera onto the nearest hostile, aimed and fired at; a scope's first level from the bed),
`BF_TEST_TRIGGER`, `BF_TEST_AIM`, `BF_TEST_SWITCH`. `BF_VEHICLE_LOG`, each line as it changes, not every frame
([testtools/test-hooks.md](../testtools/test-hooks.md)):
* "t S: brutus in the back left seat fires at Npc(1, ..), 12.2 m off, its muzzle at [-0.01, 2.08, 2.01] in the hummer (#679)", with
  "(its target's line is blocked: the nearest it has a clear line to)" when it took another (the cab passenger's "(its target's line
  out of the window is blocked: the nearest it has one to)" or "(its target is out of its window's reach: the nearest in reach with a
  clear line out)"). The muzzle is in the hummer's frame, +x the passenger's side: the cab passenger's goes past the cab's side (x
  1.38) as it leans;
* "... holds its fire: <why>, its gun up at [..], its muzzle at [..] in the hummer (#679)": "the line from its gun meets the hummer it
  rides", "... meets the world (the ground, a wall or an object)", "... passes another body in the hummer", "... passes someone else in
  the way" (the AI's own muzzle corridor), "the AI's own gates hold it (its orders or its skill)", "no hostile it knows in sight within
  its gun's reach";
* the cab passenger's own: "... stays sat, its gun down: <why> (#679)" ("from where its gun would be out of its window, the line from
  its gun meets the world ...", "out of the front passenger's window's reach", its gates, "no hostile it knows in sight ..."), "...
  leans out to fire at Npc(..), its fire held until its gun is out: <why>" and "... holds its fire, still out of its window for up to
  0.7 s: its line out is lost (<why>)";
* "... has nothing to fire at: its gun goes down (#679)";
* "t S: <who>'s shot from [..] is held: its line meets the hummer or a body in it (#679)";
* "t S: hawk leans out of the front passenger's window to aim (#679, over 0.35 s)", "t S: hawk is sat back in the front passenger's seat
  (#679)";
* the player: "... (the player) fires (#679)", "... (the player) holds the trigger: held off, <why> (#679)".

`BF_COMBAT_LOG` gives each hit ("flint -> Shrike Soldier (NPC 1): roll ..."), `BF_SCENERY_LOG` each strike on the hull ("breakable 82
(h_e48c8f5d) takes .. from <who>").

#### Verified

Vehicles 9's base: `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N at about (N + 1) / 15 s), sdm_e10 with `--test`,
`BF_START=10`, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6` (the hummer's front toward the world's +z, its passenger's side toward
-x), `BF_TEST_VEHICLE_ENTER=1.5` (Tex drives, Hawk in front, Brutus back left, Flint back right), and `BF_VEHICLE_LOG=1 BF_ENEMY_LOG=1
BF_COMBAT_LOG=1 BF_SCENERY_LOG=1`; unless said, `BF_TEST_SQUAD_HP="hawk,400/400,1.0;brutus,400/400,1.0;flint,400/400,1.0"` and enemy
Shrikes (`shrike soldier,enemy,fight`) from `BF_TEST_NPC` at 18 m up (without a height they stand on the ship's top). The frames were
looked at; the sheets named are in the developer's scratchpad (`t679dev/`), not the repo. All on the second round's build (the clear-
shot rule, the review's fixes and the turn's rate); the final one, whose only change after it is the log's wording, gave the same
frames in the two-sided drive-by and the all-round fight, and the log lines quoted from those two are its.
* **#561's "shot at in a seat"** (no hit points given, no Shrikes; `BF_TEST_NPC="0.5,brutus,enemy,fight,18,-9"`, an enemy Brutus on the
  ship's top 6 m up, about 79 degrees round from the passenger's side, at the edge of Hawk's reach; 180 frames, `r_seat_j_sheet.png`;
  the same with `BF_TEST_FREECAM="2.0,16.7,19.2,-21.0,-54,-6" BF_NO_HUD=1`, 90 frames, `r_seat_side_j_sheet.png`): Hawk stays sat in
  the cab, her gun down, the whole fight ("stays sat, its gun down: from where its gun would be out of its window, the line from its
  gun meets the world": the ship's curve hides his hips from there), and nobody is at the window in any frame. Brutus hits him 16
  times from his box; he hits Hawk 11 times, and she has 13.5 hit points left after the last, at 11.67 (main, sat in the cab: 11 hits,
  11.2 left at 12.8 s). The first round's build leant her out for the whole fight, and he killed her at 11.27.
* **A drive-by** (Shrikes at 2.5 s at (13,-10) and (13,0), ahead on the passenger's side; `BF_TEST_DRIVE="3.0,0.35,0;9.0,0,0"`: the
  hummer drives on along +z past them, 5.6 m/s from 6.8 s, stopping at 11.0): the chase view (180 frames, `rd1_j_sheet.png`) and a
  camera beside the road (`BF_TEST_FREECAM="2.0,15.0,19.3,-5.0,-30.5,-6"`, `BF_NO_HUD=1`, 150 frames, `rd2_j_sheet.png`,
  `rd2_j_zoom.png`: frames 78 to 100, Hawk out of the window with her pistol, firing, as the hummer passes; the two logs are the same).
  Hawk leans out at 2.60, her line out to the first clear, and stays out until 11.67, after both are dead: she hits the first 7 times
  from 3.27 to 6.87 and the second 7 times from 7.87 to 10.53, the hold keeping her out over a short loss of her line (5.73 to 6.07).
  Flint hits them 4 times, Brutus the second 4 times.
* **A drive-by with one Shrike on each side** (the same drive; Shrikes at (13,-10), the passenger's side, and (27,-6), the driver's;
  the chase view, 180 frames, `rd3_j_sheet.png`, and a camera ahead looking back, `BF_TEST_FREECAM="2.0,20.2,23.5,14.0,0,-18"`,
  `BF_NO_HUD=1`, 180 frames, `rd4_j_sheet.png`): Hawk leans out to the one on her side and hits it 7 times (3.27 to 6.87), keeping to
  it while her target is the other ("its target is out of its window's reach: the nearest in reach with a clear line out", 6.40); with
  hers dead the other is out of her window's reach, so she is sat back at 8.47 and stays sat ("out of the front passenger's window's
  reach"). Brutus, on the driver's side of the bed, turns round on his box and hits the other 7 times (7.67 to 12.00), Flint each 3
  times. The hull is struck 9 times, all by the Shrike on the driver's side.
* **All round, stopped** (Shrikes at 2.5 s at (12,-28), behind on the passenger's side, (20,-37), straight behind, and (8,-14), ahead on
  the passenger's side; `BF_TEST_FREECAM="2.0,27,23,-31,136,-25"`, behind on the driver's side, 150 frames, `ra_back_j_sheet.png`):
  Brutus hits the one straight behind 12 times, turned round on his box; Flint hits all three (5); Hawk leans out at 2.60, stays out,
  and hits the two on her side 7 and 9 times, taking the one ahead at 6.07 while her target was the one straight behind ("its target
  is out of its window's reach: the nearest in reach with a clear line out"). The hull is struck twice, by the Shrike ahead.
* **The lean, close up** (one Shrike at (10,-22), on the passenger's side; `BF_TEST_FREECAM="2.0,16.7,19.2,-21.0,-54,-6"` beside the
  hummer, `BF_NO_HUD=1`, 120 frames, `rl3_j_sheet.png`): Hawk out of the passenger's window to her waist from 2.60, firing (frames 56
  to 104), Flint firing over the bed's side behind her; Hawk hits it 8 times, Flint 3, and she is sat back at 7.93.
* **A target switch in the bed** (the tester's all-round fight on m08_a: `BF_MAP=m08_a`, `BF_TEST_MOVE_OBJECT="fv_hummer_0,0,-46,160,90"`,
  `BF_TEST_VEHICLE_ENTER="1.5,fv_hummer_0"`: Brutus in the cab's passenger's seat, Flint back left, Hawk back right; Shrikes at 2.5 s
  at (-55.2,150.8), (-55.9,169.9), (-36.1,150.1) and (-36.8,169.2), 30 m up; `BF_TEST_FREECAM="2.0,-41,29,155,135,-33"`, 120 frames;
  this build against the first round's, `rear_new_flint.png`, `rear_old_flint.png`, `rear_new_hawk.png`, and a print of each seated
  rider's eased yaw a frame, taken out again): the first round's build turned Flint's upper body 100 to 150 degrees in one frame as her
  target changed (frames 67 to 71); now it turns about 100 degrees over frames 69 to 71, 34 a frame (9 radians a second at 15 frames a
  second), her trigger waiting until her gun is round. Hawk, twisted round toward a Shrike behind her when it dies, comes round to the
  next the long way, through her front (about 210 degrees over frames 63 to 68): the bed's reach, about 186 degrees either way, has no
  way across her back. That one dies at 4.60 as she comes round (Flint's), and she turns back 35 degrees to another (frames 68 and
  69), at the same rate.
* **The player in each seat** (a hand-over at 3.0 s, `BF_TEST_COMMAND="3.0:<who>:0.1"`; `BF_TEST_AIM_HOSTILE=3.4`, `BF_TEST_CROUCH_KEY=5.0`,
  `BF_TEST_SWITCH=6.5`; a Shrike at 3.2, 5.0 and 7.0 s; `BF_TEST_SQUAD_HP` for Tex too; 165 frames, the HUD on): as Hawk in front
  (Shrikes at (10,-22), (11,-18), (10,-24); `pg_front_j_sheet.png`) "(the player) fires", her view over the roof on the passenger's side
  with the crosshair on each Shrike; she leans out to aim (already out at the hand-over, as the AI leant her at 3.33 for her clear shot;
  again at 5.20 and 7.20) and sits back after (5.13, 6.60, 9.20); her one shot from inside the cab as the lean starts at 5.20 is held;
  she hits each, at 4.07, 5.53 and 8.13 (the last with the LZR-23 after the switch). As Flint in the back right (Shrikes at (10,-24),
  (14,-33), (20,-37); `pg_flint_k_sheet.png`) she hits at 3.73, 5.40 and 8.00, the last with the LZR-10; as Brutus in the back left
  (Shrikes at (20,-37), (16,-35), (10,-24); `pg_brutus_k_sheet.png`) he turns on his box and hits at 3.87, 5.33 and 7.60, the last with
  the Bower: the same hits as the first round's. In each the crouch key does nothing and the body stays in its seat; with the player
  in the bed the AI's Hawk leans out twice, each time for a clear shot, and stays sat while she has none ("no hostile it knows in
  sight", "out of the front passenger's window's reach").
* **Nobody aboard is hit from inside**: in every run above no rider's round hits the driver or another rider (no "<mate> -> <mate>"
  line in `BF_COMBAT_LOG`), and the hull is struck only by enemies, and in #561's recipe by Hawk's shot at 1.40, on foot before the
  boarding at 1.53 (main's run has the same line). A rider's shots pass its own hummer by design (`past`), so the hull's log can't show
  one of theirs either way: what keeps them from firing through the cab is the line test, whose holds the log shows ("meets the hummer
  it rides", "passes another body in the hummer", a shot held).
* **Against main** (d3afc41, `tools/capture_diff.py frames`): on foot (120 frames), a ride alone with the mates in GUARD
  (`BF_TEST_ORDER="all,guard@0.5" BF_TEST_DRIVE="2.5,1,0;5.0,0.5,1" BF_TEST_VEHICLE_LEAVE=7.5`, 135), #668's drive with riders (150) and
  its seats from outside (60), and #558's enemy shooting the driver with the mates in GUARD (120): 0 frames differ (the first round
  also ran the same enemy against the squad on foot, 180 frames: 0). #561's hand-overs (`BF_TEST_COMMAND="4.0:hawk;6.5:brutus;9.0:tex"`,
  its drive and leave, 240 frames): frames 69 to 144 differ, from the hand-over to Hawk to the one back to Tex, the rider's own view in
  place of the chase, as in the first round; 145 to 239 are the same.
* `cargo build --bins` with no warnings; `cargo test`: 179 library tests and 1234 of bf_play passed, among them the cab passenger's
  reach (`the_front_passenger_fires_out_of_its_window`), where its gun is once leant out
  (`the_front_passengers_gun_is_out_of_its_window_once_leant`), the turn's rate (`a_seated_riders_aim_turns_round_at_its_rate`), the
  segments' distance the bodies aboard are tested with, the bed's turn behind and past an aim on foot's, and the lean out and back in.
* **Corrected during the checks**: (1) the player in the cab's seat with a scoped gun (Hawk's Foley 356 Tact) went into the scope, whose
  eye was inside the cab, and every scoped shot left from there and was held: no scope in the cab's seat (`scopes`). (2) Flint scoped in
  the bed saw her own neck and collar: `seat` showed a rider's body every frame, over the follow camera's hiding it in the scope; a
  gunner's is left to its camera. (3) In #561's "shot at in a seat" Hawk's gun went up and down every other frame: her reach was
  measured from her body, which the lean moves out, and the enemy at its edge came and went with it; it is measured from her seat
  (`window_reach`). (4) The first round's cab passenger leant out whenever it aimed: in #561's "shot at in a seat" Hawk leant out for
  the whole fight with no line to the enemy and was killed at 11.27, where on main, sat in the cab, she lives. The product owner's rule
  (out only for a clear shot) is `think_front`'s. (5) Under that rule's first build Hawk still leant out for one frame at 1.60 in the
  same recipe: her shot on foot at 1.40 held her gun up for its 0.7 s past the boarding at 1.53; the hold ends as a rider boards
  (`boarded`) and while the cab passenger stays sat. (6) The review: a rider whose target the muzzle corridor refused, or the cab
  passenger's out of its window's reach, looked for no other, and the other hostiles it looked through weren't the AI's own choice
  (not only contacts, any distance, no third bodies on the cab passenger's line); both come from `candidates`, `line_from_gun` and
  `out_line` now. (7) The tester: a bed rider's upper body turned up to 150 degrees in one frame as its target changed; it turns at
  `AIM_TURN_RATE` (`ease_aim`), its trigger waiting (`turning`).

#### Guessed, not done, found

* **Invented or guessed** (each says so in its comment): the cab passenger's reach (`LEAN_ARC` 80 degrees), the lean (`LEAN_TIME` 0.35 s,
  `LEAN_OUT` 0.35 m, `LEAN_RISE` 0.45 m, `LEAN_TILT` 55 degrees, `LEAN_FEET` 0.1 m), where its gun would be once out (`OUT_SPINE` 0.45 m,
  `OUT_REACH` 0.75 m: fits to Hawk's logged muzzle fully leant out), how long the AI's stays out after its line was last clear
  (`LEAN_HOLD` 0.7 s, the gun's own hold after a shot), the bed's turn (`HIPS_SHARE` a third, `HIPS_MAX` 60 degrees, `BED_TWIST` 2.2
  radians, `ROUND_FROM` 150 degrees), the upper body's turn to a new aim (`AIM_TURN_RATE` 9 radians a second, the demo's standing turn,
  and `ON_AIM` 5 degrees, how near its aim it must be for its trigger), a body's thickness to a line of fire (`BODY_RADIUS` 0.3 m), the
  player's line ending `LINE_SHORT` 0.3 m short of the crosshair's point, and the cab passenger's view's pivot (`PIVOT_OUT` 0.5 m,
  `PIVOT_OVER` 0.6 m).
* **Not done**: the roof gun (#560); grenades from a seat; a scope in the cab's seat; an AI driver (#665); enemies riding. Missiles and
  Rails fired from a seat get neither `spares` nor `past` (instant shots and bolts get both), so a missile's or a Rail's meets whatever
  its own code meets: a follow-up. A held shot has spent its round (it is held after the gun fired). A spread gun's pellet off the
  tested line can graze past the hull (`past`): by design, the line test is the gun's line to its target, not each pellet's. A scoped
  bed rider aiming across the cab sees black, the scope's eye facing the cab's back wall, while its shots are held. The player in the
  cab's seat leans out as it aims whatever its line (the player chooses; `gate` holds its trigger while the line is blocked). The
  gunner's view keeps #561's cut every frame: no ease and no wall test.
* **Not run**: missiles, Rails and launched grenades fired from a seat; a friendly Shrike kneeling in the bed, firing; the cab passenger
  with a gun in each hand; a hand-over to a rider while a righting turns the hummer.
* **Found**: (1) Without a height, `BF_TEST_NPC` puts an enemy on sdm_e10's ship's top. (2) The head and chest at the bottom right of
  the cab player's view over the roof (`pg_front_j_sheet.png`, frames 118 to 158) are the bed rider on the passenger's side (Flint;
  Hawk on m08_a), not the player's own body (the tester's finding).

### Vehicles: the mates out of reach come to the hummer (#678)

#561 takes the mates near the hummer as the player gets in; until #678 those left out followed the player's body, which rides beside
the hummer. Now they come to it: while a ride runs and a seat is free, a mate in FOLLOW or WINGMAN that isn't aboard runs to a free
door of the hummer, on a route and round its hull for the last 12 m, and gets in there, into a free seat on that door's side, while the
hummer is stopped or crawling; only where a seat's own door has no spot to stand at (the hummer parked against a wall) does a mate take
it through the other door, across the bed. If it drives off first, they follow on foot as before; a mate on Stand Ground or Move To
stays where its order puts it. **The demo's own, invented** (the product owner's request on the ticket, 2026-12-11; every value is a
guess, labelled so in its comment). The rules and why each was chosen are on [squad/riding.md, "Coming to the hummer"](../squad/riding.md#coming-to-the-hummer-678);
this section is where it runs, the hooks and what was checked.

#### What the real game does

Nothing like it: the game's AI never rides anything (Vehicles 9), so no function says how a mate would come to a vehicle, and no
footage can show it. What the demo takes from the game is the run: MOVE_OUT's (FUN_00045fa0's dash, slowed near the route's end by
FUN_0004d840) on the AI's routes (#335), to a temporary goal at the door's spot (FUN_00059d40, searched to by FUN_0005a440:
`Dest::Beside`) linked to a valid world point in sight of it (FUN_0004c2e0) or else the nearest valid one (FUN_000ab260), the points
under the hummer kept out of the search by the points' avoid bit (FUN_00059000 never expands a point with +0x28 bit 3, which
FUN_00041870 sets for one step on the point of a friend in the way), and kept out the same way of the stuck handling's searches, its
detour and re-route (FUN_00042280, FUN_00042490), which plan to the same spot again. The way round the hull near the door is the
demo's own, a shortest path round the hull's box whose legs are tested by the routes' corridor test (FUN_000410a0, two rays either
side through the world's ray, FUN_0004ce30's query) at a body's half-width, at the hips and again just over the highest ledge a body
steps onto. Their rows in [code-map/ai.md](../code-map/ai.md) list the users; no other default.xbe function is relied on.

#### Where it runs

`play_vehicle_boarding.rs`, with no plugin and no system of its own (a system added to a schedule can reorder the others,
[testtools/captures.md](../testtools/captures.md)); who is on the way where, and the hummer as `walk` needs it, is a static (`STATE`),
as play_vehicle_riders.rs keeps `RIDERS`. It is called from:
* play_vehicle_riders.rs `seat` (the ride's schedule `VehicleUpdate`, after the drive): `frame`, while a ride runs or anyone is on the
  way, with the hummer's speed (play_driving.rs `Driving::speed_of`), whether it is being righted (`Driving::flipping`, #635) and the
  driver's parked spot. It keeps the hummer for `walk` (its footprint, `Vehicle::ground_box`; its object; its speed), sends back those
  who may no longer come (`back_to_follow`: the follow started again from its hold, and in FOLLOW or WINGMAN with no script's walk
  the route dropped at the next AI update, as an order does), measures each one's door spot and seat where the hummer is now
  (`keep`: its own door with a free seat on its side, its own seat first, else the other door with one; only where neither has, a seat
  whose own door has no spot, taken through the door that has one, `across`), puts in those at their door (`get_in`, `add_rider`; not
  while the hummer is being righted), then sends off the mates that may come, nearest the hull first, each to a door with a spot and a
  free seat on its side, the nearer of two (`pick`, `seat_on`), or where no door has both, to the one with a spot for a seat across the
  bed (`across`). A frame with nobody on the way and nobody who may set off returns before any spot is measured. One that gets in is in
  its seat in that frame, before `seat` places the riders.
* play_orders.rs `think` (play.rs `update_player`, `Update`): `walk` for a mate on its way, in FOLLOW and WINGMAN, in place of the
  follow and after the heal, the special use, the Toggle Ability and the turret's fight, as the follow comes after them. Its first
  frame lets the follow go (`follow::let_go`). Within `ROUND_WITHIN` of the spot and `HEIGHT` of its height, round the hull
  (`round_way`: Dijkstra over the mate, the spot and four points `ROUND_OFF` beyond the corners of the box, legs that keep `KEEP_OFF`
  off it, `crosses`, and that a body can run in the world, `leg_open` through `clear_past`, play.rs `ray_hit_past` with the hummer's
  own collision passed, at the hips and `LEG_LOW` over the feet); else a route (`plan_route`: `routes::plan` with `Dest::Beside` to a
  point `Graph::visible_near_where` or `Graph::nearest_valid_where` find that isn't under the hummer, `under`, those points marked
  `nav::AVOID` for the search, `mark_under`, and cleared after, `unmark`; planned again when the spot has moved `REPLAN`), walked by
  the routes' step (`routes::step`, the last entry at `AT_DOOR`);
  else straight at the spot. It runs by `dash_to`, MOVE_OUT's run, with the end's pace by the way left (`routes::pace_near` on the
  route, `routes::pace_left`, new, by the way's length round the hull, `routes::pace_to` straight) and none while the hummer moves
  (`MOVING`). Its progress is measured by the way it goes (`progress`, each way's own mark).
* play.rs `update_player` (`Update`): the routes' AI update (`routes::ai_update`) runs inside `kept_off_hull`, which for a mate on its
  way marks the world points under the hummer `nav::AVOID` round it (`mark_under`, `unmark`), so the stuck handling's detour and
  re-route (play_routes.rs `detour` and `reroute`), which plan to the door's spot again, don't go under the hull either; anyone
  else's update runs as it was.
* play_vehicles.rs: `Vehicle::door_spot`, the first of the exit's own spots on a side (`Footprint::spots`, the `SPOTS` a body getting
  out is set down on, nearest the door first) with dry ground that nobody takes up; `Vehicle::ground_box` and `Ground`, the hull's
  footprint across the ground (its middle, the way its driver's door faces, its front, its half-size) that the way round is measured in.
* bf/nav.rs: `Graph::visible_near_where` and `Graph::nearest_valid_where`, FUN_0004c2e0's and FUN_000ab260's picks among the points a
  filter takes (`visible_near` and `nearest_valid` are them with none).
* play_vehicle_riders.rs: `board`'s getting in is `get_in`, shared with the boarding module; `BOARD_RANGE`, `free`, `mate`,
  `out_of_reach`, `add_rider`, `free_seats` and `Seat` are the boarding module's too; `forget` (the map's end) clears its state.

#### Test hooks

None of its own: `BF_TEST_WARP` puts a mate far off (with its height, `1.0,flint,50,-27.8,,20` on sdm_e10: without one the floor
search can find a roof, and the first staging put Flint on the garage's, 28 m up), `BF_TEST_ORDER` sets its mode (`guard` keeps it,
`follow` lets it come), `BF_TEST_VEHICLE_ENTER` starts the ride, `BF_TEST_DRIVE` drives off, `BF_TEST_VEHICLE_ROLL` and
`BF_TEST_VEHICLE_RIGHT` stage a righting, `BF_TEST_VEHICLE_LEAVE` ends the ride. `BF_VEHICLE_LOG` lines
([testtools/test-hooks.md](../testtools/test-hooks.md)), each as it happens, a reason for not coming once as it changes:
* "t S: flint runs to fv_hummer_0's passenger's door (its right) for the back right seat, 31.8 m off (27.5 m from the hull), the hummer
  at 0.00 m/s; 1 seat free, mode FOLLOW (#678)", or for a seat taken through the other door "... runs to fv_hummer_0's driver's door
  (its left) for the back right seat, across the bed (the passenger's door has no spot to stand at), 29.5 m off ...";
* "t S: flint's route to the hummer's passenger's door's spot (17.8, -22.4): 13 entries, 55.1 m to run (#678)", or "... none found: it
  runs straight at it";
* "t S: flint runs round fv_hummer_0's hull to its passenger's door's spot (17.8, -22.4), by its front right corner: 11.8 m to run,
  11.6 m across (#678)", again as the corners it goes by change ("... by its back left, then back right corners", "... straight
  there"), and "t S: <who> has no open way round the hull to the hummer's <side> door's spot, D m off: on a route (#678)";
* "t S: flint (a mate) boards fv_hummer_0 at its passenger's door into the back right seat, 0.96 m from the door's spot, after running
  51.9 m in 11.7 s (it set off 31.8 m from the spot): at [..], drawn sat from its next step (#668); health 90.0 of 90.0, mode FOLLOW
  (#678)": the metres run are its run's own, step by step; "... at its driver's door into the back right seat across the bed, ..." for
  a seat taken through the other door;
* "t S: <who> turns to <hummer>'s driver's door (its left) for the back left seat: the passenger's door has no spot left to stand at
  (#678)", or "...: the passenger's door has no free seat left on its side", or, for one that took a seat across the bed, "...: the
  back left seat's own door has a spot to stand at again"; ", across the bed" follows the seat where it is taken through the other
  door;
* "t S: flint stops coming to fv_hummer_0: the hummer drives off at 3.00 m/s (they give up over 3 m/s); back to its follow, 23.1 m from
  the passenger's door's spot (#678)", or "the ride is over", "the hummer can no longer be driven", "the hummer lies on its side or its
  roof (#668)"; for one mate "... stops coming to <hummer>: <why><then> (#678)", where why is "the player takes it over", "ordered to
  MOVE_OUT (only FOLLOW and WINGMAN come)", "dead", "taken out of the world", "a script takes hold of it", "held by a test hook",
  "frozen", "thrown out of a hummer", "no seat left" or "neither door has a spot to stand at" (these two with "it may set off again
  in 10 s"), and then what it does: "; back to its follow", "; on to its Move To point", "; it stands its ground", "; the player has
  it now", "; the script has it now", "; the hook holds it", or nothing for a dead one;
* "t S: <who> gives up its way to the hummer's <side> door: 5 s without coming 0.25 m nearer (on a route, D m to run), D m off; back
  to its follow, and it may set off again in 10 s (#678)" ("round the hull", "straight at it" for the other ways);
* "t S: flint doesn't come to fv_hummer_0: <why> (#678)": "in GUARD (only FOLLOW and WINGMAN come)", "the hummer moves at 3.00 m/s
  (they set off under 1.8 m/s)", "the hummer is being righted (#635): it waits until the hummer is on its wheels", "dead", "not in the
  world", "held, frozen, in the air, using something or thrown out of a hummer", "it waits before it tries again (it may set off at
  S s)", "no seat left", "the free seats are taken by those on their way" or "neither door has a spot to stand at; it may try again in
  10 s".

`BF_ROUTE_LOG` gives the route's search and walk ("<who>: route (to the hummer's door (#678)) from ..."), `BF_FOLLOW_LOG` the follow let
go ("no longer follows") and taken up again, `BF_ORDER_LOG` the orders.

#### Verified

Vehicles 9's base: `BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps (frame N at about (N + 1) / 15 s), sdm_e10 with `--test`,
`BF_START=10`, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6` (its front toward +z, the driver's side toward +x: the chase camera
looks north, the driver's side on the left of the picture), `BF_TEST_VEHICLE_ENTER=1.5` (Hawk boards the cab's passenger's seat and
Brutus the back left; the mate warped away at 1.0 is left out, and the seat left is the back right, on the passenger's side) and
`BF_VEHICLE_LOG=1`. The frames were looked at; the sheets are in the developer's scratchpad (`t678dev/`), not the repo. The walls on
the third round's final build, the rest on the second's and again on the third's where it says so (the review's and the tester's
findings, below):
* **The walls** (the tester's, the third round: the hummer 1.4 m nearer the low concrete wall east of it,
  `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,21.6,-23,<yaw>`, 240 frames). Turned round (yaw 279.6), its passenger's side is against the wall,
  its passenger's door has no spot, and the seat left, the back right, is on that side: Flint from (22, 7)
  (`BF_TEST_WARP="1.0,flint,22,7,,20"`), who in the second round's build logged "doesn't come ...: no door with a free seat on its
  side has a spot to stand at" every 10 s and never got in, runs to the driver's door for the back right seat, across the bed (29.5 m
  off, a route of 6 entries), round the hull straight there from 5.87, and is in at 7.87, 6.3 s after setting off, 0.94 m from the
  spot. Frames 108 to 118: he comes down the hummer's left side, is hidden as he gets in at 117 and sits in the back right seat from
  118. The other way round (yaw 99.6, its driver's side against the wall; Flint at (32, -2), Brutus at (33, -3), two seats free):
  Brutus to the passenger's door for the back right, by its front right corner from 3.80, in at 5.93 after 4.4 s; Flint, whose seat
  is the back left on the walled side, to the passenger's door too, across the bed (the driver's door has no spot), by the same
  corner from 4.00, in at 6.67 after 5.1 s. Frames 50 to 102: they come round the front right corner; Brutus is hidden at 88 and sat
  in the back right from 90; Flint waits by the right side, is hidden at 99 and sat in the back left from 102. Each is in within the
  8 s the lead asked for. The wall shut no leg of the way round in these runs (each mate went round the open side), so a leg the
  world shuts is still checked only in the unit tests.
* **Again on the third round's build** (its legs cast at two heights, its detour and re-route kept off the hull): the front approach
  (Flint in at 6.00), both front doors (Brutus 5.87, Flint 6.27), the garage (Brutus 13.40), two mates (Flint 7.87, Hawk 13.60), the
  crawl at 1.73 m/s (6.07), the righting (Brutus 8.20, Flint 10.47, Hawk 11.47) and #561's one out of range (12.73): the second
  round's times. The ride ended with Flint on his way from the garage (`BF_TEST_VEHICLE_LEAVE=6.0`, 240 frames): "t 6.00: flint stops
  coming to fv_hummer_0: the ride is over; back to its follow, 21.0 m from the passenger's door's spot" (the second round's build
  said "the hummer").
* **The front approach** (the tester's failure, `BF_TEST_WARP="1.0,<who>,32,-2,,20"`, 300 frames: in the first build all three, bound
  for the nearer driver's door, lost their straight run 11.3 to 11.5 m off where its corridor met the hull's front left corner, went
  round the front, down the passenger's side and round the tail by a point under the hull, pressed against the tailgate and gave up;
  Flint was in after 24.6 s, Hawk and Brutus not in 22 s). The one seat free is the back right, on the passenger's side, so each now
  runs to the passenger's door (24.7 to 24.8 m off, a route of 5 entries, 26 m), round the hull by its front right corner from 3.93 to
  4.00 (12 m to run), straight to the spot from 5.20 to 5.27, and in at 6.00, 6.27 and 6.07: 4.5, 4.7 and 4.5 s after setting off.
  Flint's frames 66 to 92: he comes in from ahead of the hummer, runs down its right side from 78, is hidden as he gets in at 89 and
  is sat in the back right from 92. The driver's door from the front is the next recipe.
* **Both front doors** (`BF_TEST_WARP="1.0,flint,32,-2,,20;1.0,brutus,33,-3,,20"`, 300 frames, two seats free): Brutus to the driver's
  door for the back left seat, the tester's way, by its front left corner (11.8 m to run at 3.80), in at 5.87 after 4.3 s; Flint to the
  passenger's door for the back right by its front right corner, in at 6.27 after 4.7 s. Frames 56 to 95: they come from ahead of the
  hummer, Brutus down its left side between it and the low wall, Flint down its right; Brutus sat in the back left from 88, Flint in
  the back right from 94. No lap round the hull.
* **From the garage** (`BF_TEST_WARP="1.0,brutus,50,-27.8,,20"`, 450 frames; the tester's Brutus took 33 s): a route of 13 entries,
  55.0 m, round the hull from 11.20 by its front right corner, in at 13.40 after 11.9 s. Flint the same way: in at 13.27 after 11.7 s.
* **Two mates** (the tester's: Flint at (22, 7), Hawk in the garage, `BF_TEST_WARP="1.0,flint,22,7,,20;1.0,hawk,50,-27.8,,20"`, 450
  frames; before, Flint at the passenger's door was put in the back left seat): Flint to the passenger's door for the back right, in at
  7.87; Hawk to the driver's door for the back left, round the hull by its front left corner from 11.33, in at 13.60 after 12.1 s. Each
  seat on its door's side.
* **The crawl** (the review's and the tester's: `BF_TEST_DRIVE="3.0,0.12,0"`, Flint from (30, -45), 300 frames): round the hull by its
  back right corner from 3.87, in at 6.07 at the passenger's door with the hummer at 1.73 m/s, 0.92 m from the spot. In the 1.8 to
  3 m/s band where the first build never closed (`BF_TEST_DRIVE="2.0,0.17,0"`, Flint from (16.4, -45.9), 300 frames): the hummer at
  2.18 m/s at 3.60, 2.39 at 4.13 and 2.54 at 5.87; Flint round its back right corner from 3.27, straight from 4.27, in at 5.87, 0.88 m
  from the spot. Frames 72 to 88: he runs up the right side of the moving hummer and is sat in the back right from 88. With
  `BF_TEST_DRIVE="3.0,0.2,0"` the hummer passes 3 m/s at 6.73 with Flint 1.1 m from the spot, and he gives up: the rule.
* **The righting** (the tester's: Flint at (22, 7), `BF_TEST_VEHICLE_ROLL="4.0,90" BF_TEST_VEHICLE_RIGHT=7.0`, 300 frames; before,
  the three set off at 7.20 mid-turn and Hawk was in at 7.27): Flint stops coming at 4.00 (on its side), Hawk and Brutus are thrown out
  on the driver's side; the righting runs 7.00 to 8.13 and nobody sets off or gets in ("doesn't come ...: the hummer is being righted"
  at 7.20). At 8.13 all three set off: Brutus to the driver's door for the back left (0.4 m off; in at 8.20, the next frame), Hawk, the
  driver's side's seat taken, to the passenger's door for the front passenger's seat by its back left, then back right corners (12.0 m
  to run for 5.2 m across; in at 11.47), Flint to the passenger's door for the back right (in at 10.47). Frames 104 to 121: the hummer
  turns upright with Brutus and Hawk by its left side; 122: Brutus hidden as he gets in; from 123 sat in the back left; Hawk round the
  tail in 140 to 150; Flint sat in the back right by 163, Hawk in the cab's passenger's seat by 172.
* **Stand Ground** (`BF_TEST_ORDER="flint,guard@1.2;flint,follow@6.0" BF_ORDER_LOG=1`, Flint at (22, 7), 210 frames): he stays in
  GUARD; back in FOLLOW he sets off at 6.13 and is in at 11.73, the first round's time.
* **Move To on the way** (the tester's: `BF_TEST_ORDER="flint,move,30,-10@4.0;flint,follow@8.0"`, 240 frames): "flint stops coming to
  fv_hummer_0: ordered to MOVE_OUT (only FOLLOW and WINGMAN come); on to its Move To point" at 4.13 (the first round said "back to its
  follow"); back in FOLLOW he sets off at 8.13 and is in at 12.20.
* **Driven off before he arrives** (Flint in the garage, `BF_TEST_DRIVE="3.0,0.5,0;6.0,0,0"`, 270 frames): he stops coming at 3.60
  ("the hummer drives off at 3.00 m/s ...; back to its follow, 23.1 m from the passenger's door's spot"), sets off again at 8.87 with
  the hummer coasting at 1.65 m/s, goes round its hull from 9.27 and is in at 11.47.
* **#561's "one out of range"** (its recipe above, 225 frames): Flint, back in FOLLOW at 5.0, runs to the passenger's door at 5.53
  (22.0 m off); the drive at 7.0 sends him back to his follow at 7.60; with the hummer slowing he sets off again at 10.27 (1.73 m/s,
  12.5 m off), goes round its back right corner from 10.60 and is in at 12.73, before the player gets out at 13.00 (the first round's
  build had him run straight from 12.80 and not in by then). Against main (b3da792): 91 of the 225 frames differ, the first 88, from
  his turn toward the hummer on.
* **Against main** (b3da792, `tools/capture_diff.py frames`, on the third round's final build): #561's boarding within 12 m with a
  drive and the end (135 frames), its hand-overs (240), a ride alone with the mates in GUARD (135), a Move To on foot (120), #679's
  all-round fight stopped (150), #561's Move To out of a seat (150), and the tester's slow drive past two soldiers firing from the
  seats in two stagings (180 each) and a drive with a turn and the end (240): 0 frames differ in each. In none of them is a mate in
  FOLLOW or WINGMAN out of the hummer during a ride, so nobody sets off for it.
* `cargo build --bins` with no warnings; `cargo test`: 180 library tests and 1251 of bf_play passed, among them the way round the hull
  (`the_way_to_a_door_goes_round_the_hulls_corners`, `a_way_the_world_shuts_goes_round_the_other_end`,
  `a_leg_crosses_the_box_only_through_it`, `a_crate_a_body_cant_step_onto_shuts_a_leg`), the points under it
  (`a_point_under_the_hull_is_left_out`), the seat's side (`a_mate_takes_a_seat_on_its_doors_side`) and a walled side's seat taken
  across the bed (`a_seat_whose_door_is_walled_is_taken_across_the_bed`), the footprint (`the_hummers_ground_is_its_boxs_footprint`),
  the script's walk kept (`a_scripts_walk_begun_this_frame_goes_on`) and the first round's speeds, nearer door, door's reach, stall,
  door spots and seat order (`the_seats_left_keep_their_order`).
* **The second round** (the review and the tester, 2026-12-11): (1) the straight run near the door is gone: its 0.4 m corridor clipped
  the hull's front corner from the front, and the route it fell back on went by h_fc8a34a9, under the hull, and round the tail; near the
  door the mate goes round the hull's box (`round_way`), and the route leaves the points under the hummer out (`plan_route`). (2) The
  seat is on the door's side (`seat_side`, `seat_on`, `pick`). (3) No end slow-down while the hummer moves (`MOVING`): FUN_0004d840's
  brought the mate to about 1.8 m/s within 2.7 m of the spot, so it never closed on a crawl between 1.8 and 3 m/s. (4) `back_to_follow`
  drops the route (`Router::stale`) only in FOLLOW or WINGMAN with no script's walk: a 105's walk begun that frame had its route reset
  and ended at its next step. (5) The stall is measured by the way it goes: the route left on a route (`Walker::remaining`), the way's
  length round the hull, the distance across straight; a new door measures afresh. (6) Nobody gets in or sets off while the hummer is
  being righted. (7) The log says what a mate that stops coming does next ("on to its Move To point" where it said "back to its
  follow"), and the metres a boarding mate ran are its run's own. (8) `speed_of`'s note (all of its velocity) and this page's
  name for the exit's spots (`Footprint::spots`, `SPOTS`). (9) A frame with nobody on the way or ready measures nothing; the hummer's name is made
  only for the log; a mate with no door to run to waits `RETRY_AFTER` as one that gave up does. (10) Found in these checks: the
  bodies a door's spot is measured against left out those on their way from the frame after a mate set off, so at the righting's
  end Brutus, sent for the spot 0.4 m from him because Hawk stood on the one before it, was sent the next frame, Hawk now on his
  way, to Hawk's, 2.8 m off beyond the driver's parked spot, and was in only at 9.60; those on their way count now, and he is in
  at 8.20.
* **The third round** (the review and the tester, 2026-12-11): (1) with the hummer's side against a wall, a mate whose only free seat
  was on that side logged "no door with a free seat on its side has a spot to stand at" every 10 s and never got in; the door's side
  is still kept, and only where no door on a seat's own side has a spot does a mate take it through the other door, across the bed
  (`across`, in `pick` and `keep`; the lead's ruling). (2) The legs round the hull are cast at the hips and again `LEG_LOW` over the
  feet: at the hips alone a crate 0.5 to 0.8 m high passed. (3) The stuck handling's detour and re-route (play_routes.rs) planned
  without `plan_route`'s marks and could take a mate under the hull: `kept_off_hull` marks the points round the AI update. (4) The
  log names the hummer once the ride is over ("the hummer" before). (5) squad/riding.md (#561's getting in as main has it, #678's
  rule in its own table), play/README.md and play_vehicle_riders.rs's note still gave the first round's rules.

#### Guessed, not done, found

* **Invented or guessed** (each says so in its comment): the speeds (`COME_UNDER` 1.8 m/s, the squad's walk; `DRIVES_OFF` 3 m/s,
  `HURT_SPEED`; `MOVING` 0.3 m/s, `NUDGE_SPEED`), how near the door a mate gets in (`AT_DOOR` 1 m), when the route is planned again
  (`REPLAN` 1 m), where a mate with nothing left to go round stops (`STAND_AT` 0.3 m), where it leaves its route to go round the hull
  (`ROUND_WITHIN` 12 m), how far the way keeps off the hull (`KEEP_OFF` 0.6 m) and where its corner points stand (`ROUND_OFF` 0.8 m),
  the legs' half-width (0.4 m) and their low rays' height (`LEG_LOW`, 0.55 m over the feet: `STEP_UP` and 0.05 m), the stall
  (`STALL_PROGRESS` 0.25 m in `STALL_TIME` 5 s) and the wait after it (`RETRY_AFTER` 10 s).
  Also the demo's choices: any mate in a follow mode that isn't aboard comes, not only one past 12 m (one #561 left out for the door's
  height or its line comes too, and one a script took out once the script lets it go: the product owner's choice, 2026-12-11); the door
  is the nearer one with a seat on its side, in a straight line, not along the way; a seat whose own door has no spot is taken through
  the other door, across the bed, and only then (the lead's ruling, 2026-12-11); a friendly NPC doesn't come; the player in a
  passenger's seat after a hand-over counts as a ride, the AI driver holding the hummer stopped.
* **Not done**: a walk through the door or a boarding clip (a mate at its door pops into its seat, as #561's); a mate chasing a hummer
  faster than a jog; a friendly NPC coming to a door; the AI driver waiting for those on their way (#665); a spot kept for each of two
  mates bound for the same door (each takes the first spot nobody stands on, the other's body counted where it is, and gets in as it
  arrives).
* **Not run**: a hand-over to a mate on its way; the hummer wrecked while a mate comes; a leg of the way round that the world shuts
  (in the unit tests only: at the walls above each mate went round the open side); the stuck handling's detour or re-route for a mate
  on its way, with the hull's points marked (`kept_off_hull`: no run got a mate stuck); the stall's give-up and retry on a map where
  the way is really shut; the test map with no world points; WINGMAN; a mate turning to the other door.
* **Found**: (1) `BF_TEST_WARP` without a height can put a mate on a roof, and at (22, -60) on sdm_e10 even with one it put Flint at
  y -1, under the ground, where he stood (a staging to avoid). (2) The world point h_fc8a34a9 (20.4, -24.0) is under the hummer where
  these recipes put it. (3) The chase camera never shows a mate following on foot behind the hummer, so a follow behind a ride can only
  be checked in the log. (4) From the garage the route is 55 to 72 m for 27 m in a straight line: the garage's way out is round the
  back.

### Vehicles: a hummer the map editor puts down (#662)

The map editor's object tool has a group "vehicles" with the hummer; one put down with it is the drivable hummer a level places,
with everything the sections above give a level's: the prompt, the ride, the exits, the sounds, the hit points and damage stages, the
death and the wreck, the riders. The editor's side (placing, the selection, the map file) is [editor.md](../editor.md), "Vehicles";
the tool's row is [testtools/objects.md](../testtools/objects.md). **Demo tooling**: the game has no editor, and its 25 hummers are
all level placements (`fv_hummer`, h_f624d98a).

#### What the real game does

A level's placement of the hummer is a `game-object` of type h_f624d98a with a `<blocker physics-id="4" object-instance=..>` at its
transform: the archetype's blocker surface (h_01fcdabb, 112 triangles, which FUN_0023f960 reads into the archetype record's +0x28, at
0x23f988), a wall characters meet and shots don't (PID_BLOCKER). Every one of the levels' 2573 `<blocker object-instance>` entries
sits at its owner's transform, so a hummer put down anywhere gets its blocker there. The rest of what makes it drivable is the
demo's own, as for a level's (the sections above).

#### What the demo does

* **Made as a level's** (`play_placed_vehicles.rs` `late_vehicles`, in the frame it's put down): `Vehicle::made` measures it as
  `Vehicle::of` measures a level's (hull, doors, wreck); its collision and blocker go into the arena under one object number past the
  level's (`Arena::place_vehicle`), its 100 hit points and damage factors into the scenery's list (`Scenery::add_turret`, which takes
  any shootable type), and its usable into `Usables` (`Usable::of_vehicle`). Its name is `vehicle:<n>` (`name_of`: the hash of that
  string, n from 0 in the order made on the map), what the hooks and logs call it; play_vehicles.rs `name_of` prints it so.
* **Drawn by the level's light** (the product owner's choice): its geosets as level materials (`level_scene::object_parts`), each lit
  by the pair the light usage LU_GEOSET picks (`LIGHT_USAGE`, what 21 of the 25 level placements have; 3 are LU_INDOOR, sdm_e10's in
  its garage among them); its wreck too (play_vehicle_wreck.rs). On the flat floor and a created map, which have no level lights, it's
  dark, as the scenery tool's pieces are there.
* **In the air it falls** (the product owner's choice): `Driving::drop_in` makes its car at once and the drive's physics brings it
  down to rest (put 5 m up: down in 0.7 s at 12 m/s, one bounce, at rest 2 s after it was put).
* **Its sounds**: where the map's level places no hummer, the first one put down borrows the engine, the door, the horn, the zap and
  the fire loop from other levels' libraries as `load_map` does for a level that has one (`borrow_sounds`), on a thread, merged when
  it ends (at once in a run made to repeat). On sdm_e34: the engine from e34's libraries (`1f936150 engine read from e34's
  libraries`), the fire loop from e01's, the door, horn and zap its own.
* **The modules that keep a list of the map's hummers** take it as they take a level's: the damage cues (play_vehicle_damage.rs:
  "hummer damage: vehicle:0 (object 0), put down by the map editor, is one of the map's hummers"), the wreck
  (play_vehicle_wreck.rs, whose wreck is built from the loaded types, the map's own else the default level's: 25 meshes, 284
  collision triangles), the engine and door sounds (play_vehicle_sound.rs) and the horn (play_vehicle_horn.rs).
* **Off a created map's edge** it falls and takes its riders with it ([editor.md](../editor.md), "The edge of a created map"): they
  die 20 m under the floor as anyone gone over the edge, the driver too, whose hidden body goes down beside it
  (play_editor_edge.rs `down_with`). **Into a hole** the ground tool's Cut brush made (#692, [editor.md](../editor.md), "Cut and
  Fill") the same (`gone_over`: its origin in the void, `in_void`). Those it carries die at the floor's line whatever their
  `fall_from` (`death_line`: their seat's and the ride's teleport each frame would have taken the line down with the hummer), and
  so do those it lets go of in the void (`let_go`): one that gets out on its feet there (a Move To while it falls, the driver's
  body dead first, the ride's end; a controlled rider where the driver's body is, `feet_of` counting that body's height over the
  void's floor) falls from where it got out, as off a ledge. Before, it stood where it was put: the AI's holds kept one under the
  ground beside a hole there for good, and put one past the edge back on the ground alive (#662's own, on main).

#### Hooks

`BF_TEST_PLACE=<s>,hummer,<x>,<z>[,<yaw>[,<height>]]` puts one down (in edit mode or in play; with a height, in the air);
`BF_TEST_VEHICLE_ENTER=<s>,vehicle:<n>`, `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>,<type>,vehicle:<n>` and `BF_TEST_VEHICLE_ROLL` name it;
`BF_TOOLS_LOG=1` or `BF_VEHICLE_LOG=1` print each one made; `BF_SOUND_LOG=1` what's borrowed for it and from where.

#### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, `BF_MAPS_DIR` a scratch folder, frames looked at.)
* **The group** (`--edit BF_EDITOR_TOOL=1,objects BF_EDITOR_SEARCH=1.5,hummer`): "4 of 273 rows match" (the three
  `exp-hummer-*` ALE effects and "Hummer" under "vehicles", with its thumbnail).
* **Put down and driven on the flat floor** (`--edit BF_TEST_PLACE=3.0,hummer,0,-8,0 BF_TEST_PLAY=4.0,start
  BF_TEST_VEHICLE_ENTER=5.5,vehicle:0 BF_TEST_DRIVE=6.5,1,0 BF_TEST_VEHICLE_LEAVE=9.5 BF_VEHICLE_LOG=1 BF_TOOLS_LOG=1`, 180 frames):
  the placed line above; the ride, the "Hummer" bar, a drive to z -38, the exit on the driver's side, "comes to rest", the prompt
  "Hold [X] to drive the hummer." again after.
* **On sdm_e34** (`--edit BF_MAP=sdm_e34 BF_TEST_PLACE=1.0,hummer,-35,46.9,90`, played, entered, driven, the horn, `BF_SOUND_LOG=1`,
  165 frames): it landed on a dome's roof (41.78 m: a place's floor is found from 50 m over the controlled character down), lit by
  the level; the sounds borrowed and played (the engine's loop, the horn's press and stop, the door, the zap, the fire loop); driven
  off the dome it took the crash's damage stages 1 to 3 and was destroyed at 7.80 s with the player in it, who was thrown out; its
  wreck swapped in.
* **An air drop, its damage and its wreck** (`--edit BF_TEST_PLACE=1.0,hummer,0,-8,0,5 BF_TEST_PLAY=3.0,start
  BF_TEST_VEHICLE_DAMAGE="4.5,3,10,vehicle:0;6.0,10,10,vehicle:0"`, 165 frames): it fell 5 m in 0.7 s and came to rest at -1.03;
  "3.00 of type 10 to vehicle:0 (object 0) x 10 = 30.00: 100.00 -> 70.00 hit points", then "70.00 -> 0.00 hit points, destroyed",
  its blast, "vehicle:0 is swapped for its wreck ... 284 collision triangles as arena object 1; the fire starts", the placement
  `Gone`; frames 91 to 164 show the blast, the wreck and its smoke.
* **Its blocker** (`--test`, Tex run at its side, `BF_MOVE_LOG=frame`): on the flat floor a placed hummer turned 85.4 degrees at
  (20, 0) (`BF_TEST_PLACE=0.5,hummer,20,0,85.4 BF_TEST_GOTO=20,7.51,20,-8.49 BF_TEST_GO_AT=1.5`) held him 2.12 m from its middle,
  sliding along to 2.02 m at x -1.10 from it; sdm_e10's `fv_hummer_0`, the same turn, the same run relative to it
  (`BF_TEST_GOTO=47.6,-24,47.6,-40`), 2.11 m, sliding to 2.02 m at x -1.10: the same.
* **The mates** (`--edit BF_TEST_FULL_SQUAD=1 BF_TEST_PLACE=1.0,hummer,0,-8,0 BF_TEST_PLAY=2.0,start BF_TEST_WARP="2.5,flint,0,30"
  BF_TEST_VEHICLE_ENTER=3.5,vehicle:0`, 270 frames, on #678's build): Hawk and Brutus boarded at once (#561); Flint, 35 m off,
  ran to the passenger's door round the hull and got into the back right seat after 37.6 m in 6.1 s (#678); seen seated.
* **Off a created map's edge**: a 64 m CREATE LEVEL map with the hummer at its middle and the four in the squad
  (`BF_TEST_MAP_FILE`, `--test BF_TEST_VEHICLE_ENTER=1.5,vehicle:0 BF_TEST_DRIVE=4.0,1,0 BF_EDGE_LOG=1`, 300 frames): Brutus, Flint
  and Hawk boarded; driven off, the hummer nosed over in the fall and threw them out ("beside its seat in the air ... the hummer has
  gone over the edge", limp at 27.8 to 29.7 m/s); "edge: brutus fell past the edge to [2.88, -23.12, -54.82], 20 m under the floor:
  dead" and Flint and Hawk the same at 8.87 s, Tex at 9.07 s ("the player leaves vehicle:0 ... the body is dead"); the test map's
  respawn on the ground 4 s on; the bodies taken out 100 m down. Before the change the same drive left Tex at the edge, alive, the
  ride ending at 16.93 s as the hummer left the world 500 m down ("the body stays where it is parked, at [-1.72, -1.05, -31.91]").
* **No regression on the levels' hummers**: sdm_e10's drive (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0"`, 90 frames): 0 of 90 pictures differ from the base build's (main 9a0224a);
  #554's move (`--edit BF_MAP=sdm_e10 BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,moveto,57.6,-31.5" BF_TEST_PLAY=2.0,start`, 100
  frames): 22 differ, frames 9 to 30, the selection panel alone ("Hummer" under "level: vehicles" with its thumbnail, against
  "h_f624d98a" under "level: scenery and objects"); from play on, none.
* **Not run**: a rider that dies in its seat 20 m down (every drive off the edge nosed the hummer over first, which throws them out;
  the unit test `a_hummer_gone_over_the_edge_takes_its_riders_down` has the rule); a hand-over to a rider while the hummer falls; a
  placed hummer in a liquid (#650's flooding takes any hummer in `Usables`).

### Choppers the map editor puts down (#824)

The map editor's object tool has two choppers in its "vehicles" group: the **attack chopper** (`fv_chopper`, h_f96a4b05, 400 hp), the
Confed chopper Vehicles 10 flies on a level, and a **makeshift transport chopper** (`xv_transport`, h_f8f66fa8, 40 hp), the original
game's animated transport on m01_a (`fv_transport_0`, 20 m long and 12 m wide, the chopper's footprint; its two sliding doors don't
open yet). One put down is made as a level's chopper is (`play_placed_vehicles.rs` `late_vehicles`) and flown by play_chopper.rs the
same way. **Reloaded's own** (the game flies no chopper by hand, Vehicles 10); the transport is a stand-in until #973 gives it its
own flight, seats and doors. The editor's side is [editor.md](../editor.md), "Vehicles".

* **What it is made as**: its `Vehicle` record (`Vehicle::made`, measured as a level's; `Vehicle::arch` gives the flight its model's
  hardpoints, `Gear::of`), its model's geosets drawn as a level's (`LIGHT_USAGE`, the level's lamps), its hit points and debris in the
  scenery's list (`Scenery::add_turret`), its collision in the arena under one object number past the level's
  (`Arena::place_vehicle`), and its usable with the prompt "Hold [X] to fly the chopper." (`Usable::of_chopper`, `Craft::Chopper`).
  Its name is `vehicle:<n>`, from 0 in the order made on the map, shared with placed hummers (play_placed_vehicles.rs `name_of`):
  `BF_TEST_VEHICLE_ENTER=<s>,vehicle:<n>` gets into it. Each chopper's collision is its own model's physics surfaces; the transport's
  are its model's parts without its two sliding doors' collision shells (`TRANSPORT_DOOR_SHELLS`: h_0d586bb8 left and h_1697ad1d right,
  44 triangles each, 878 of its 966 triangles left), which lay across the open doorways (the doors drawn are the hull's own triangles,
  cut out and slid, and the hull's collision has the doorways open and the cabin walkable inside). The transport's hull reaches 2.27 m
  under its origin (its model's lowest vertex, where the editor stands it on the ground), and the flight's feet, when a model lacks the
  chopper's foot hardpoints, are at the model's lowest point (the transport's at -2.27 m; its engine's and nose's hardpoints it has).
  Its prompt, reach and exit spots are measured from its hull's bottom (`Footprint::levels`), so getting in and out works as for the
  chopper. Its blocker, if its archetype names one, is put in as a hummer's is.
* **Its flight**: play_chopper.rs's: the same speeds, controls, engine loop (`h_1f936150`, borrowed with the first placed vehicle on a
  map whose level has none), beacons, landing and get-out. The ceiling's tops are measured once for the map (`Fleet::measure`): at
  the map's start where the level has a `fv_chopper`, else at the first flight in a placed one (60 m over the floor with no level to
  measure). A transport flies with the chopper's numbers: it is not heavier or slower yet (#973). The chopper's body spheres
  (`SPHERES`, fitted to the attack chopper) stay in the model's frame for both: a transport's lower hull, below 0.4 m over its
  bottom, is outside them until #973. A chopper put in the air hangs clear of the ground (`Vehicle::hanging`): the prompt and `enter`
  let one be got into within reach with no spot to come out on until it lands.
* **Damage**: the attack chopper has the level chopper's 400 hp, damage factors, debris and `exp-chopper-master` blast; the transport
  has its type's 40 hp and no debris, so shot down it dies where it is and is flown no more. Neither has a wreck of its own (as a
  level's chopper has none). The HUD's bar is full at the vehicle's own type's hit points (the transport's 40, the attack chopper's
  400; `play_vehicle_hud.rs` reads the vehicle's model type).
* **Hooks**: `BF_TEST_PLACE=<s>,attack chopper,<x>,<z>[,<yaw>[,<height>]]` and `...,transport chopper,...` put one down (the words
  `attack` and `transport` find them); in the air a chopper hangs where it is put. `BF_TEST_VEHICLE_ENTER=<s>,vehicle:<n>` gets in;
  `BF_TEST_PILOT` flies it; `BF_TOOLS_LOG=1` or `BF_VEHICLE_LOG=1` print each one made.
* **Checked in test runs** (`--test` and `BF_TEST_MAP_FILE`, `BF_VEHICLE_LOG=1`): on the flat test map, an attack chopper and a
  transport put down with `BF_TEST_PLACE` were got into (`BF_TEST_VEHICLE_ENTER`), lifted off, climbed (ceiling y 58.95) and flew,
  and the transport came down and landed on its gear where it was put; its HUD read 40 of 40. Put 10 m up in the air, both were got
  into, lifted off and came down to land on the ground 10.00 m below where they were put. Ember Isles' map file's 1T1 transport
  (the converted scenery piece) was got into, lifted off at 5.04 s and landed at 15.06 s at [-168.00, 1.26, -41.00], 0.00 m from
  where the map put it. All nine large maps with chopper pads loaded their choppers and transports (20 attack choppers, 8 transports;
  the maps' files in `originals/`). The editor's hooks exercised an attack chopper's select, copy, paste, duplicate, save and reload;
  not checked: a windowed run's clicks, and the transport through copy, paste, save and reload (the unit test
  `a_hummer_round_trips_as_a_vehicle` covers saving and loading the three types).

### Vehicles: back where it was placed at a squad deathmatch's new round (#800)

Squad deathmatch's maps with a hummer (sdm_e10's `fv_hummer_0` in its garage, sdm_m03's) give it back at every new round: where the
level placed it, repaired, with nobody in it. The rounds themselves are [menu.md](../menu.md#sdm-rounds), "Squad deathmatch's rounds".
**Reloaded's own**, the product owner's call on #800: the game's hummer is a breakable object nobody drives, and its round's restart
(FUN_00088980, its sweep FUN_00088cf0) leaves the map's objects as they are.

#### What the real game does

Nothing to put back: its hummer never moves. A new round takes the characters away and sweeps the thrown grenades, the placed mines,
the projectiles, the guns dropped with a timer and the blasts still going; a breakable that broke stays broken, so a hummer the game
had destroyed would stay so (no take shows one).

#### What Reloaded does

At the cut to black of each new round (play_match.rs `restart_world`, after the sweep; `play_round_hummers.rs` `reset`), for each of
the map's hummers (`Usables::vehicles`, the map editor's too):
* **The ride ends** where it is (`vehicles::end_ride`: `leave_map`'s end, the parked body and the riders let go, its hooks and survey
  kept): the round's characters are made afresh anyway (play_match.rs `next_round`), so nobody is put out at a door. The log says
  `vehicle <name> left with the map`.
* **Its wreck goes** if it was swapped for one (play_vehicle_wreck.rs `round_reset`): the wreck's drawn root taken away, its collision
  taken out of the arena, the fire on it taken away at once with its particles (`ale_fx::TakenAway`, as the game takes an effect's
  nodes out, FUN_0021c700 with AL 0), the hummer's own model drawn again from its placement's parts (`level_scene::object_parts`, its
  light usage's pair or the indoor light as the level draws it). A hummer that burned in its own model (no wreck to swap) loses its
  fire the same way. Since #807 a destroyed hummer's wreck is drawn from the frame after its death but put in, with its fire, only
  where its thrown body comes to rest: one still thrown at the cut has its drawn wreck taken away and its car, still the wreck's body,
  let go (`Driving::let_go`), so that its next drive makes it afresh, with its wheels (`first_drive`); its collision, the hummer's,
  moved with the body until then, is put back with the rest (below).
* **Its damage cues stop** (play_vehicle_damage.rs `round_reset`): every stage effect, running or dying down, taken away with its
  particles; the fire loop's voice stopped; the hummers found again by the next frame's `cue` from their hit points, 100 again.
* **Its flood is forgotten** (play_vehicle_liquid.rs `round_reset`).
* **It is put back** (`put_back`): its collision where the placement had it (`Arena::put_back`: the moving copy dropped, its bodies
  back in the static index) and whole (`Arena::mend`), movable again from there if it had been driven; its drawn root at the
  placement's transform; its breakable intact with its type's hit points, no killer (`Scenery::mend`); its car, if it has been
  driven, taken up at the placement with its steering straight, its wheels at rest, awake (`Driving::put_back`), so the next drive
  step settles it on its springs and lets it sleep. The log: `match: fv_hummer_0 (object 131) is put back where it was placed, at
  [47.60, 16.93, -31.51], repaired[: its wreck taken away and its model drawn again]`.

#### Test hooks

No new one: `BF_MATCH` with two squads and `BF_MATCH_ROUND=<s>` end a round with nobody dead (menu.md); `BF_TEST_VEHICLE_ENTER`,
`BF_TEST_DRIVE` and `BF_TEST_VEHICLE_DAMAGE` move, damage and wreck it before; `BF_VEHICLE_LOG=1` prints the ride, the car and the
wreck.

#### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, sdm_e10, `BF_MATCH=5,3,0,0,1 BF_MATCH_ROUND=6 BF_VEHICLE_LOG=1`: the round ends at 6 s, its banner
to frame 149, the cut at 150 and the fade to 165; frames looked at.)
* **Driven off and knocked** (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0.4;4.5,0,0"`, 230 frames): the player drove it into
  the garage's wall (`hit points 100.0 -> 97.3`), it came to rest at [45.86, 16.94, -32.09] heading 84.40; at the cut the ride
  ended, the hummer was put back, and at 10.60 s it `comes to rest at [47.602, 16.934, -31.513] heading 85.40`, its placement's
  (47.60, 16.93, -31.51, yaw 85.4); the damage cues found it again at 100. The same on two builds: 0 of 230 frames differ.
* **Wrecked** (`BF_TEST_GOTO=47.5,-25.5,47.5,-25.5 BF_CAMERA_YAW=0 BF_TEST_VEHICLE_DAMAGE="2.0,100000,10,fv_hummer_0"`, 220 frames):
  swapped for its wreck at 2.07 s (since #807 thrown first, at rest and burning from 3.87); through the banner the wreck burns; after
  the cut the whole hummer stands at its placement with no wreck, no fire and no smoke from the first frame of the fade (frames 152 to
  219). Before the fire was taken away with its particles (its effects were despawned), its smoke rose for 4 s after the cut.
* **Wrecked and still thrown at the cut** (#807, merged after: `BF_TEST_VEHICLE_DAMAGE="9.2,100000,10,fv_hummer_0"
  BF_TEST_VEHICLE_ENTER=11.0 BF_TEST_DRIVE=11.5,1,0`, 270 frames): on its side in the air at the cut; after it whole at its placement
  with no wreck and no fire, its car made afresh with its wheels at the next drive (11.53) and driven into the wall (12.20). The
  blast's smoke drifts on through the fade, as on main. [The throw (#807)](#the-throw-807), its Verified.
* **Burning in its fire stage** (`BF_TEST_VEHICLE_DAMAGE="2.0,9.2,10,fv_hummer_0"`, 220 frames: 92 of its 100 hit points, the fire
  at the bonnet): after the cut, repaired, nothing on it. After the cut its frames and the wrecked run's differ only where the
  wreck's blast (25 EXPLOSION a second for 1 s, to 8 m) had broken a barrel and a crate beside the hummer, which stay broken as the
  map does, and something lying by the left wall in the wrecked run.
* **No regression** against main's 0edfbb4 build: the hummer drive recipe of #662 above (90 frames): 0 differ.

#### Guessed, not done, found

* A hummer the map editor put down wrecked isn't drawn again after the cut (its parts are the placed vehicles' own; the log says it
  can't be): none of the squad deathmatch maps has one.
* The riders, the parked body, the listener and the view's blend are let go with the ride as at a map's end (`leave_map`); a
  righting can't be under way at the cut (the banner's 4 s outlast its 1.2 s, and its press is blocked under the banner), and
  `Car::put` drops one anyway; the horn stops with the banner's cutscene.
* What the hummer carries in its bed goes back with it through its car (`Cargo::rel`), so only once it has been driven; cargo
  knocked out of the bed stays where it lies. Not checked: sdm_e10's hummer carries nothing.
* A burst's sparks (a moment's effect) are left to end by themselves under the fade.

### Vehicles 10: fly the chopper (#562)

The player gets into one of a map's parked choppers as into a hummer, lifts off, flies over the map and lands; E (the pad's X; A until
#826) on the ground gets out beside it. **The game never lets anyone fly**: its chopper stands as breakable scenery, and e16's escape chopper flies only along its
script's paths. What is the game's here is the model and its collision, its hit points and its break, the gear points, the engine loop,
the beacons and the speeds e16 flies it at; **the flight model, its controls and every number of it are Reloaded's own** (each const in
`play_chopper.rs` marked **invented**). The model has **no rotors**: nothing turns and no blur disc is drawn (below). The leads are
todo/vehicles-research/leads.md 1.1 to 1.4. No default.xbe function is cited: the game has no flight to follow. **Every map's choppers
fly**, campaign maps' too (e10, e05): the product owner's choice (#562's review), so a pilot may fly over a campaign level's walls and
past its scripted progress (below, "Where it flies").

#### What the real game does

* **The chopper**, `fv_chopper` (type h_f96a4b05), is placed 6 times on e10, 4 on sdm_e10 and once each on e05 and mp6. sdm_e10's stand
  on its pads: `fv_chopper_2` (h_161297d3) at (-24.42, 16.19, -44.52), `fv_chopper_3` (h_1f15a745) at (-52.74, 16.18, -56.83),
  `fv_chopper_4` (h_fb7132e6) at (-61.59, 18.04, -76.92) and `fv_chopper_6` (h_e97f53ca) at (-36.92, 17.41, -75.02), each leaning about
  9 degrees with its pad. It is breakable scenery ([scenery.md](../scenery.md), #85): 400 hit points, BLADED x0.25, SONIC x5, EXPLOSION
  x10, BIOREACTIVE and GAS x0, the rest x1; its debris the piece h_ee73f308 and the effect h_0aa3f030 (`exp-chopper-master` and
  `exp-chopper-add`, with a damage area of 250 EXPLOSION over 0.5 s to 15 m, falloff 3).
* **The model** (`BF_PART_DUMP=f96a4b05` on sdm_e10): one mesh of 14 geosets, x -5.94..5.94, y 0.02..5.12, z -8.76..11.53, its front -z
  as the hummer's: a jet-lift gunship, a turbine pod on each side, a gun pod under each, skids and a tail boom. **No rotors**: none of
  its geosets is a disc or a blade. The leads' rotor candidates (h_050c6928 and h_17020804, radius 10.18 at y 1.55; h_1e053892, 7.25 at
  y 3.64) are the wings' and the hull's geosets.
* **The gear**: three hardpoints on the model's ground plane, 0.02 m over its origin and the lowest points it has: h_0540bf09
  (`rear_landing`, a dictionary hit) at (0, 0.02, 8.80) under the tail, h_14b7924a at (-3.1, 0.02, -4.2) and h_1ba036e1 at (3.1, 0.02,
  -4.2) ahead of the middle (that the two front ones are feet is the leads' inference).
* **The engine loop**: e16's chopper (`fv_chopper_nondestory`, the same mesh) has a looping sound-trigger, the sound h_1f936150 (the
  data's one craft-engine loop, the hummer's engine since #639) on its hardpoint h_e96f8d7c (the left of the tail's twin exhausts) at
  volume 100, min distance 30 m and max 50 m. sdm_e10's libraries lack the sound.
* **The beacons**: e16's chopper carries two red lights, effect objects of type h_0f13084a (`drop_light_red`, alchemy h_1a5e2cf9 in
  common's effects: a small flare, white to red, about one a second, its size pulsing; user parameter 1, bounds 4 m), one linked to it
  5.42 m over its origin (the link's offset (-0.008, 5.417, 1.458)) and one on its hardpoint h_006607e0, the nose's tip.
* **The speeds it flies at**: e16 moves its chopper along its paths at a constant speed: path4 is 722 m of keys in 25.16 s (28.7 m/s,
  about 29) and path6 662 m in 35.46 s (18.7 m/s, about 19). Reloaded's top speed is path4's.
* **Nothing else**: no flight model, no controls, no seat, no landing. The game's code has no vehicle at all (Vehicles 2, above).

#### What is Reloaded's own

#### Rifle aim and Classic flight (#1006)

OPTIONS / CONTROLS / Flight sets the layout for both helicopters and all four large aircraft.
Rifle aim is the default. The setting persists as `gameplay.classic_flight`. The keyboard legend
changes with the layout. Hummers keep their own steering and camera.

| Keyboard and mouse | Controller | Rifle aim |
|---|---|---|
| Mouse forward / back | Right stick down / up | Lower the nose to accelerate, raise it to brake and reverse. AIMING inversion swaps these. |
| Mouse left / right | Right stick left / right | Yaw and bank together. |
| W / S | Right / left trigger | Lift and descend. In a steep manual dive, W or the right trigger adds speed. |
| A / D | Left stick left / right | Slide in hover. At cruise a ship banks into the turn. |
| Hold V | Hold the right stick button | Look independently. Release to return to the chase view. |

`play_flight_aim.rs` uses the rifle mouse scale and the profile's stick sensitivity. It reads the turret
pad's calibrated sticks and test hooks. In Standard, pushing the mouse toward the top of the desk
dips the nose. Free look still follows the on-foot camera convention. A 0.2 s pause lets the pilot reposition the mouse. With no
more input the tilt decays by default. A large ship returns to its selected throttle.

**Large ship throttle.** On Atlas, Phoenix, the Shrike Dropship and Ship-X in Rifle aim,
scroll up or down by 5 percentage points per notch. Hold Shift to increase or Ctrl to decrease
by 25 points per second. Both sides of the keyboard work. The HUD shows the selected percentage.
It starts at zero each time a pilot takes the controls and resets on switching to Classic.
The wheel changes items again after leaving the ship. Helicopters retain pitch-based travel.

Level the nose and use 0% to hover, 25% for slow maneuvering, 50% for cruise or 100% for full
forward thrust. The steady level speeds at full throttle are 7 m/s for Atlas and the Dropship
and 14 m/s for Phoenix and Ship-X. The setting persists through turns and free look. Pitch still
provides low-speed movement at idle. At full throttle a nose-down push adds up to 25% to cruise
speed, a climb reduces forward thrust by up to 20% and a vertical dive directs motion down.
These are Reloaded handling choices. The percentage is a control setting, independent of actual
speed. Hover Assist levels the nose without moving the throttle.

Checked at 15 fps using the four pilot stations and `BF_TEST_ITEM_INPUT="6:wheel:10;11:wheel:10;17:wheel:-20"`
with `BF_TEST_KEYS="3,w,3;7,v,2"` and `BF_TEST_MOUSE="7.5,14,0,1;14,0,-6,1"`. At 50% Atlas and
the Dropship held 3.50 m/s and Phoenix and Ship-X held 7.00 m/s. Free look changed the view
without turning the ship. All four accelerated at 100%, gained speed in the dive and slowed
to a hover at idle. An Atlas run with Shift and Ctrl also changed the HUD percentage.
The Classic Phoenix ignored the wheel. Wheel line and pixel scaling are covered by unit tests.

OPTIONS / CONTROLS / Hover Assist is saved as `gameplay.hover_assist` and defaults to On.
With it Off, release holds the commanded pitch on helicopters and large ships. Aim back toward
level to slow down. A neutral zone of 2.5% of assisted pitch on release is Reloaded tuning to make
leveling by mouse practical. Turn and slide still ease out, and lift, landing protection and the
Classic layout are unchanged. Switching assist on in flight resumes automatic leveling.

**Manual dives.** With Hover Assist off, keep pushing the mouse forward (Standard) beyond the
normal nose-down limit to point straight down. Pull back to recover. As pitch increases beyond
the assisted range, forward thrust falls to zero and descent increases. Existing momentum takes
time to dissipate. The full dive needs 24 m of gear clearance for a helicopter, 34 m over the
flight floor for Phoenix and Ship-X, and 52 m for Atlas and the Dropship. Below these heights
the extra pitch eases out to protect the nose. The command is still held, so level before
climbing again. A ship uses its stored heading when the nose points vertically down.

**Powered dives.** Hold W or the right trigger as you pitch past the assisted limit. Lift
gradually becomes forward thrust, then downward thrust as the nose approaches vertical.
Release W to coast through the dive. Pull back to level out and regain lift. Ground clearance
also fades the extra thrust back into lift. Allow room to brake because acceleration is limited.
S and the left trigger still command descent. The ship throttle setting stays where you left it.

Reloaded uses the existing 8 m/s climb speed for the extra thrust at vertical pitch. The blend
is a handling choice for #1006. Tests cover partial pitch, clearance, helicopter dives at 15,
30 and 60 fps, and all four large ships at full throttle. In private 15 fps runs with assist
off, holding W at vertical pitch increased descent from 12 to 20 m/s on the attack chopper
(sdm_e10) and from 11.32 to 19.32 m/s on Atlas (flat, 0% throttle).

**Turning.** Rifle aim uses 60% of the original yaw rates with either assist setting. This gives
about 38 degrees per second at full turn on a helicopter, 30 on Phoenix and Ship-X in hover,
and 20 on Atlas and the Dropship in hover. Steering alone now requests 65% of maximum bank
at full input. These rates, the dive clearance and descent speeds are Reloaded tuning.

Checked at 15 fps on sdm_e10 with `fv_chopper_2`, `BF_TEST_KEYS="2,w,3;13,s,6"` and
`BF_TEST_MOUSE="5,0,-4,0.4"`. At 8 s the default had settled at 0 m/s. With
`BF_TEST_SETTINGS="hover_assist=false@0;hover_assist=true@9"` the same push held the
nose 5.5 degrees down at 7.95 m/s until the switch, then settled at 0 m/s by 12 s.

In Rifle aim a critically damped spring carries pitch, turn and slide through changes of direction.
A step input reaches 90% of the requested response in about 0.49 s in hover or 0.60 s at cruise,
before the airframe's own inertia. These times are Reloaded tuning. Vertical thrust still uses
the existing climb and descent acceleration limits. Classic bypasses the spring.
Assisted helicopters retain #562's 0.35 and 0.45 rad limits, 29 m/s top speed, landing assist, collision sweep
and spool. The gear's existing blend into the ground normal still applies at a slow landing.

Reloaded gives large ships a continuous VTOL transition from 25% of their own forward cruise speed to 100%.
At low speed they turn in place and slide easily. At cruise they hold momentum longer, sideslip less
and follow a bank through the turn. Nose-down acceleration loses less height on the wings. The ship
levels near the ground and on pilot exit. These are handling choices, independent of campaign scripts.
The earlier timed flight recipes are for Classic (`BF_TEST_SETTINGS=classic_flight=true@0`).
In Rifle aim the same `BF_TEST_PILOT` fields ask for lift, nose-down tilt and right turn.

**Dive and turn checks.** On sdm_e10 with `fv_chopper_2`, `BF_TEST_KEYS="2,w,9;17,s,9"`,
`BF_TEST_SETTINGS="hover_assist=false@0;hover_assist=true@16"` and `BF_TEST_MOUSE="11,0,-32,1"`
at 15 fps (halve the mouse delta at 30 fps, quarter it at 60), all three reached 90 degrees
nose-down, 0 m/s horizontally and 12 m/s down at 15 s, then leveled and landed. Leaves can
obscure the chase view on this route. The 15 fps turn on pad 4 below now changes heading
by 28.9 degrees, previously 48.1. All four ships reached 90 degrees nose-down with assist
off, `BF_TEST_KEYS="3,w,10.5"` and `BF_TEST_MOUSE="13,0,-32,1"` at 15 fps. The ship
test also checks that heading stays stable at vertical.

**Standard mouse and control smoothing before the slower turns**. On sdm_e10 with `--test`, the pilot took
`fv_chopper_4` at 1 s with `BF_TEST_KEYS="2,w,2.6;7,a,1;11,s,6"` and
`BF_TEST_MOUSE="5,0,-8,0.75;5.8,14,0,1"` at 15 fps. The nose dipped 0.8 degrees by
5.20 s and 14.1 degrees by 6 s. A separate pull of +8 on the second pad raised it 14.1 degrees.
Repeating the forward run at 30 and 60 fps with half and quarter mouse deltas per frame,
all three stopped in the air by 10 s and landed heading -66.7 degrees within 0.84 m of each
other horizontally. The ship check below now uses -8 for the first mouse move.

**Original checks for #1006 before mouse reversal and smoothing**. In private captures on sdm_e10 with `--test`, `BF_VEHICLE_LOG=1`,
`BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2`, `BF_TEST_KEYS="2,w,4;9,d,1;13,s,7"` and
`BF_TEST_RSTICK="6,0,-0.65,1;7,0.65,0,1"`, the helicopter banked, came to rest in the
air and landed heading -47.3 degrees at 15, 30 and 60 fps. The landing times were 18.47,
18.33 and 18.23 s. Horizontal positions differed by up to 1.06 m. The camera passes through
leaves on this route. With `BF_TEST_KEYS="2,w,2;5,v,3;10,s,5"`, no stick and
`BF_TEST_MOUSE="6,12,0,1"`, the view swung out and back and the aircraft landed on the
same pad at the original -29.3 degrees. Classic flew and landed with Space, W, D and Shift.

For the ships the pilot used `BF_TEST_KEYS="3,w,3;9,a,1;13,s,4"` and
`BF_TEST_MOUSE="6,0,8,1.8;7.6,13,0,1.4"`. Atlas and Phoenix on the flat test level,
Ship-X on Deep Relay and the Dropship on Temple Bay all climbed, turned, slowed and descended.
The VTOL test runs all four through a slide, cruise, turn, hands-off hover and descent at each
of the three rates. Timings and lean are Reloaded tuning, without measured reference footage.

**Classic controls** (#562):

| Pad | Keys | Does |
|---|---|---|
| X held 0.3 s | E held | gets in, within 2.5 m of the hull from any side: "Hold [X] to fly the chopper." (the hummer's prompt, reach and hold, #554) |
| Left stick forward / back | W / S (or the up and down arrows) | flies forward (to 29 m/s) and back (to 10 m/s) |
| Left stick across | A / D (or the left and right arrows) | turns (63 degrees a second at full), banking into the turn by itself |
| Right trigger | Space | climbs (8 m/s); on the ground it lifts off once the engine has spooled up |
| Left trigger | Shift | descends (6 m/s, slowing to 1.5 m/s for the touch) |
| Right stick | the mouse | swings the view round it, and it springs back (the ride's view, #556) |
| X | E | gets out, on the ground, on its press; in the air it is refused and the message line says "Land the chopper to get out." |

Nothing strafes. The keys are #826's (the product owner's): until then Shift climbed, Ctrl descended and Space (the pad's A) got out; Ctrl
does nothing in a chopper now. Space counts from a press made at the controls: one held on from a menu's accept (the pause menu's
RESUME, a panel's) climbs nothing until it is pressed again (`Fleet::space`, `space_climbs`), so the press that resumes the game
doesn't lift a landed chopper off. The HUD's bottom row says the buttons: "[X] to get out." ("[A] ..." until #826), "[RT] to climb.",
"[LT] to descend.". The left stick's flying goes without saying, as on foot.

**The numbers**, each **invented** and a const in `play_chopper.rs`:

| | Value | Const |
|---|---|---|
| Top speed forward | 29 m/s (e16's path4) | `TOP_SPEED` |
| Top speed back | 10 m/s | `BACK_SPEED` |
| Speeding up | 7 m/s² (the top speed in 4.1 s) | `ACCEL` |
| Slowing (the stick let go, or pulled against its way) | 9 m/s² (from the top speed to a hover in 3.2 s over 47 m) | `BRAKE` |
| Climb, descent | 8 m/s, 6 m/s, reached at 8 m/s² | `CLIMB_SPEED`, `DESCENT_SPEED`, `LIFT_ACCEL` |
| Turn | 1.1 radians a second (63 degrees; a half turn in 2.9 s), after the stick with a 0.25 s lag | `TURN_RATE`, `TURN_LAG` |
| Nose down | 5.7 degrees at the top speed, 11.5 more with a full pull forward, 14.7 up while braking, 20 at most | `PITCH_SPEED`, `PITCH_ACCEL`, `PITCH_MAX` |
| Bank | 26 degrees in a full turn at the top speed, 35 % of that at a hover | `ROLL_MAX`, `ROLL_HOVER` |
| The attitude's lag | 0.35 s | `TILT_LAG` |
| Engine | spools up in 2 s once someone is in it and lifts off from 0.6 of that (1.2 s after); spools down in 4 s once it is on the ground with nobody in it | `SPOOL_UP`, `LIFT_SPOOL`, `SPOOL_DOWN` |
| Landing | the descent slows from 5 m over the ground to 1.5 m/s at the touch; it lands at 6 m/s across or slower, a foot within 0.05 m of its floor, on ground no steeper than 30 degrees | `LAND_ASSIST`, `LAND_SPEED`, `LAND_DRIFT`, `TOUCH`, `MAX_SLOPE` |
| Stall | held still from under it (within 0.3 m) for 0.5 s where it can't settle, with no stick input (the left stick let go and nobody climbing; the descent's trigger may be held), it is set down as it is; its body's pushes, summed, hold it up within 75 degrees of straight up | `STALL_TIME`, `STALL_REACH`, `STALL_LEAN`, `idle` |
| Ceiling | 60 m over the floor under it, or 10 m over the top of the drawn scenery within 30 m of it across the ground, the higher; the tops measured on a grid of 4 m cells, the jungle's giant tree (type h_f7424e69) left out | `CEILING`, `CLEARANCE`, `TOPS_REACH`, `TOPS_CELL`, `LEFT_OUT` |
| The view | a 24 m boom (the hummer's 10) at the hummer's 11.5 degrees down, 7 m of headroom by the boom's rule | `BOOM` |

* **The hover assist**: let go of everything and it slows to a hover and holds its height. With nobody at its controls in the air (a
  ride ended there by a hand-over, a turret's take-over or the pilot's death) it keeps its velocity and falls under gravity.
  The pilot still cannot dismount in midair. The earlier #562 measurements below describe the old assisted descent.
* **Its body** meets the world as eleven spheres fitted to the model (`SPHERES`: the nose, the canopy, the gun pods, the hull, the
  turbine pods, the boom and the fin, each one's bottom 0.4 m or more over the feet): pushed out of what it flies into, it slides along
  it; a frame's move is cut into steps of 0.5 m (`MAX_STEP`) so it doesn't pass through a thin wall. Its collision, model and scenery
  record go where it is (`Arena::movable`, play_moving.rs `move_placed`, as the driven hummer's, #553 and #555), so characters meet it,
  shots hit it and its break happens where it is.
* **The map's edge**: it isn't let past where the ground under it ends (`edge_held`): the move is kept along x or z alone where that
  keeps a floor under it, else undone. sdm_e10's floor ends about 100 m south-east of `fv_chopper_2`'s pad and 172 m north of it, at z
  128; past it is fog over nothing.
* **The ceiling** (the product owner's "fly over the trees", #562's review): it climbs no higher than 60 m over the floor under it or 10 m
  over the top of the drawn scenery within 30 m of it across the ground, whichever is higher (`lid`). The tops are measured once a map, at
  its start on a map with a chopper (`measure`, `Tops::of`): every placed model's drawn geosets (`level_scene::visible`), put where the
  level draws them, each triangle laid on a grid of 4 m cells (its edges every half cell, the cells' middles under it), each cell keeping
  the highest; the spawn-triggers' templates, the choppers themselves and the jungle's giant tree (`LEFT_OUT`, below) are left out. The
  30 m reach is a second ahead at the top speed: the ceiling rises before a tree that stands over it and falls again past it, so a flight
  over a jungle rides 10 m over its crowns. With nothing drawn round it, the 60 m over the floor; over no floor and nothing drawn, it
  doesn't climb.
  * **sdm_e10** (126 by 131 cells, measured in 25 to 28 ms): its ground lies at about y 16; the jungle's leaf canopy (three placements
    of h_ea84a9e9, at (48.76, 22.56, -91.11), (46.90, 17.76, 63.65) and (-77.75, 22.56, -83.53), each 245 by 270 m, its leaves from y 38
    to 100) and its giants (h_e9363827 and h_f7e1998b, to y 104 to 115) reach past 60 m over it, so along x -25 the ceiling is y 107.0 to
    110.2 from the pads to z 25 and 107.5 to 125.4 north of it to the map's edge at z 128, 10 m over the crowns, the canopy under the
    chopper and in sight through the fog (the level's fog starts 10 m from the eye and is whole at 99 m). Its tallest counted is
    h_e0a2a26e (type h_0857724c) at (90.70, 27.15, 207.80), its top at y 118.56. e10, the same jungle, measures the same within 0.05 m
    (its `fv_chopper_2`'s ceiling y 110.10).
  * **The cap near the pads** (the product owner's, #562's review): **the jungle's giant tree is left out of the tops** (`LEFT_OUT`, its
    type h_f7424e69). Its one placement on sdm_e10 and on e10, h_197628f3 at (33.6, -9.8, -92.5), is drawn from y -77 to 143.95 over x
    -66.7..125.8 and z -180.9..1.1 (the log's line), its two boughs (parts h_0ecbb4d3 and h_ea432cb2) spreading from about y 70 to 144
    over three of sdm_e10's four pads (`fv_chopper_2`, `fv_chopper_3` and `fv_chopper_6`; three of e10's six). Counted, it put their
    ceiling at y 151.79 (136 m over `fv_chopper_2`'s and `fv_chopper_3`'s pads; about 154 over `fv_chopper_6`'s by the tops round it),
    where the view ahead is fog and the ground is lost under the chopper (the build before this one, "The ceiling over the pads" below).
    Left out, the four pads' ceilings come from the canopy and the giants round them, 10 m over their tops: `fv_chopper_2` and
    `fv_chopper_6` y 110.15 (the canopy h_fd928b1f's 100.15), `fv_chopper_3` 106.32 (its 96.32), `fv_chopper_4` 113.29 (the giant
    h_f999b093's 103.29; the tree's top never counted there): 90 to 95 m over the pads, the canopy's leaves in sight under the chopper and
    the tree's boughs across the view ahead. The chopper flies among the boughs: they don't meet it where it has flown (the climbs through
    them over three pads and the flight north under them met no face, the floor under it the ground's all the way up). **Why this way and
    not a radius round each chopper's start**: the boughs cover 190 by 180 m round the pads, so a cap within some radius of a pad would
    leave the ceiling at y 141 to 154 wherever the radius ends under them, the ceiling jumping 40 m at an edge nothing on the screen
    marks, and nothing in the data says how far a pad's surroundings reach; left out, the tree lifts no ceiling anywhere. The type is
    placed on e06, m01 and m05 too, which have no chopper.
  * A chopper over its ceiling (the ceiling falling as it flies on, past a tall tree) isn't pushed down: it only can't climb.
  * **e05** (751 by 784 cells, 29 ms; its tallest h_f64b1ecb, type h_f5cc610e, its top at y 64.38) and **mp6** (45 by 38, 5 ms;
    h_ea0c8219, type h_0cef2167, y 65.15): where they were flown, nothing round the chopper stood 50 m over the floor under it, so the
    ceiling was 60 m over the floor (e05 y 78.4 to 78.5 round its pad at y 18; mp6 y 76.4 to 91.0), but for the frames whose origin
    had no floor under it (mp6's steep landing, below: there the scenery's alone, y 64.67).
* **Landing**: once a foot touches with nobody climbing and the craft slow across the ground, it settles on its three feet (`settle`: the
  plane through the floors under them, its up along that plane's normal), where that is no steeper than 30 degrees. Where its body is held
  up from below before its feet reach the ground, it is set down as it rests (`Down::Body`), its gear over the ground: the pushes out of
  what its spheres met in the frame, summed, from below and no steeper than 30 degrees (a hump under the hull, or two banks it is wedged
  between, each pushing from its side and their sum up). Anywhere else it can't settle (its gear on ground steeper than 30 degrees or a
  foot over no floor; its hull caught on a bank whose pushes, summed, lean more than 30 degrees from straight up but no more than 75), it
  hovers until it has been held still from under it, within 0.3 m, for 0.5 s with no stick input (`idle`: the left stick let go and nobody
  climbing; the left trigger's descent may be held), and is then set down as it is (`Down::Stall`, `stalled`). So no chopper let go of
  hangs in the air for good: a pilot is never held there with A refused (#562's review found one on mp6, its hull against a rock face,
  hovering for good), and one with nobody at its controls comes to rest; while a pilot steers (easing forward into a hillside, say), it
  stays in the air, held there by what it presses on, until the stick is let go (#562's second review: with "nobody climbing" alone, such
  a pilot was set down 21 m over the floor). Once down it lifts off again as from its pad. A on it is the hummer's leave (below): a
  chopper resting on a bank may have no ground beside it to get out on ("No clear ground to get out on."), and its pilot lifts off and
  lands elsewhere. A hard landing does no damage.
* **The pilot's body** stays parked where it got in, as a turret's operator's does: there is no ground beside a chopper in
  the air to carry it along on (#555's `ride_along` is the hummer's alone). It was hidden there; since #985 his model alone is drawn, at
  the sticks in [the chopper's cockpit](#vehicles-the-choppers-cockpit-985). So the AI doesn't see the pilot (#558's seat is the
  hummer's), the squad stays with the body and the radar is drawn round it. What hits him finds him at the sticks, though
  ([since 2027-01-01](#vehicles-whoever-is-at-the-controls-can-be-hurt)), and dead there in the air he goes down with it. A on the ground sets the body down at the chopper's side
  (the hummer's exit spots, `Vehicle::exit_among`, the driver's side first). Nobody boards with the pilot (#561's riders are the
  hummer's).
* **Shot down** (its scenery record's 400 hit points, by the data's factors), the pilot is put out at its side if it is on the ground
  (`exit_wrecked`), else thrown out under it (`thrown_out`): at the first of four spots 2 m under the gear (`THROWN_OUT`: under the
  canopy's left side, its right side, the hull's middle, the boom), each raised to the floor there where that is higher, where a body
  stands clear (`Arena::clear`, the player's radius, height and step, as the exits' check) with nothing but the chopper between its
  chest and the pilot's hips in his seat (play_cockpit_design.rs `HIPS`; a guessed seat before #985), so he isn't put inside a wall, over a
  roof or in the ground; where none is clear, the first.
  He falls under the game's fall rule (a long fall hurts or kills). The break's effect leaves him alone (`spared`, `PILOTS`): **the
  product owner's rule for the hummer (#649), taken for the chopper**; the fall is not spared.
* **The engine loop** (h_1f936150, read at the map's load from e34's, e40's or e16's libraries where the map lacks it, as the hummer's
  engine is, `borrow`) plays from the engine's hardpoint at e16's volume and distances while the engine turns. Its playback speed rises
  with the spool (an octave under its own at a standstill) and the load (0.3 octave more at full: the speed across the ground or the
  climb, the more), its volume from 0.6 at no load (`IDLE_VOLUME`, `LOAD_OCTAVES`, `SPOOL_OCTAVES`); it stops when the engine stills and
  fades out in 0.3 s when the chopper breaks, can't be flown (its collision can't be made to move: `Flight::refused`, with a warning)
  or the world goes quiet (a cutscene, the map editor, the player's death).
* **The beacons** (e16's two `drop_light_red`s at e16's places) are lit while its engine turns, and go out with it, or at once when
  it breaks or can't be flown: sdm_e10's choppers have none and e16's burn all its script long, so when they burn is Reloaded's own.
  Their flares are carried with it (`AleEffect::with_carried`: the emitter leaves its particles in the world, which at 29 m/s would
  trail 29 m behind); switched off they die down over 2 s (`BEACON_FADE`).
* **Where it flies**: every map with an `fv_chopper` offers its choppers (`of_level`: e10's six, sdm_e10's four, e05's and mp6's one),
  campaign maps included: **the product owner's choice** (#562's review). So on e10 or e05 a pilot may fly over the level's walls,
  fences and gates and land past them, ahead of its scripted progress: the level's triggers see the body where it got in (it stays
  parked there) until it gets out where the chopper landed, and walks on from there. A campaign chopper keeps its script: its break
  runs its DESTROYED chain wherever it is (e05's turns on a damage area at its pad; e10's opens a route: below, "Found").
* **The view** is the hummer's ride view (#556) on a longer boom (play_vehicle_camera.rs `Boom`). **The HUD** is the hummer's (#556):
  a bar labelled "Chopper" and full at its type's 400 hit points, flashing on each hit and its frame red at a quarter as the hummer's.
  Since #1036 the pilot has a HUD of his own ([below](#vehicles-the-pilots-hud-1036)) with that bar in it, in the screen's top left
  corner (over the bottom row before). The bottom row is the leave line with the flight's two beside it, the
  turret's two lines' layout for three (`row_place`), from x 150 at least (`RADAR_CLEAR`): [150, 282, 398] on sdm_e10.

#### Where it runs

`src/bin/play_chopper.rs` (its own plugin): `measure` on entering play (`OnEnter(AppState::Playing)`: the scenery's tops, on a map with
a chopper; else at the first flight), `fly` in the ride's schedule (`VehicleUpdate`) after the take-over (`vehicles::control`) and
before the view (`vehicle_camera::place_view`), `engine` and `beacons` after the view (the listener is its eye). The rest are small
edits:
* play_vehicles.rs: `Craft` (a hummer or a chopper) on the ride (`Session::craft`). `VehicleControl::piloted` is a chopper's ride and
  `riding` and `ended` are a hummer's alone, so none of the hummers' systems (the drive, its sounds and horn, its damage and wreck, the
  AI, the riders, the liquids, the righting) takes a chopper. `Vehicle::rolling` asks `chopper::aloft`, so a chopper off its gear isn't
  offered or entered; A in the air is refused (`chopper::AIRBORNE`); a chopper shot down puts its pilot out by `exit_wrecked`, else
  `chopper::thrown_out`; no `ride_along` and no boarding for a chopper; `name_of` knows `fv_chopper_<n>`; `BF_TEST_VEHICLE_ENTER` with a
  name finds a chopper too.
* play_usables.rs: `Usable::of_chopper` (a hummer's usable with its own label and craft), the prompt's words by the craft,
  `Usables::ride` (any craft by its name); `Usables::vehicles` stays the hummers'.
* play_vehicle_camera.rs: `Boom` (the hummer's `HUMMER_BOOM`, a chopper's `chopper::BOOM`).
* play_vehicle_hud.rs: its bar's hit points (its type's) and its bottom row (`flight_lines`, `row_place`, `RADAR_CLEAR`);
  since #1036 not the bar, whose rules it still has (`RideHud::hull`).
* play_scenery.rs: a chopper's break effect spares `chopper::spared` (play_effects.rs `EffectSpawn::spares`).
* play.rs: the plugin; the engine loop borrowed for a map with a chopper (`load_map`); the flights cleared at the map's end (`end_play`,
  `chopper::leave_map`).
* Made visible to it: play_driving.rs `Blocks::held`, play_turret_hud.rs `LINE_GAP`, play_vehicle_sound.rs `ENGINE_DONORS` and `LANG`.

#### Test hooks

* `BF_TEST_VEHICLE_ENTER=<s>,fv_chopper_<n>` gets into that chopper (play_vehicles.rs; without a name the hook takes the nearest hummer,
  as it always has). It doesn't need the body near: the body is parked where it stands. On a campaign map, after its opening: the hook
  is refused while a cutscene holds the controls (e05's opening runs 16.6 s, so `18.0,fv_chopper_0`; e10's 5.7 s, so `7.0,fv_chopper_2`).
* `BF_TEST_PILOT=<s>,<climb>,<forward>,<turn>[;...]` flies it: each entry is held from its sim time until the next, each value -1..1
  (the climb up positive, the left trigger's descent negative; forward positive; the turn right positive), added to the pad and the
  keys. (`BF_TEST_FLY` is the test tools' free camera's: [testtools/test-hooks.md](../testtools/test-hooks.md).) `BF_TEST_RSTICK` turns
  the view round it (`<s>,0,-1,<hold>` looks down).
* `BF_TEST_VEHICLE_LEAVE=<s>[;...]` presses A (refused in the air).
* `BF_VEHICLE_LOG=1`: at the map's start, "the map's scenery measured: its tops on a 4 m grid of W by H cells from [..] (N of them under a
  drawn surface), the tallest h_.. (type h_..) at [..], its top at y T; its tops not counted: h_.. (type h_..) at [..], drawn from y A to
  B over x C..D, z E..F: a chopper climbs to 10 m over the scenery within 30 m of it, or 60 m over the floor under it, the higher
  (measured in M ms)" (the "not counted" part where the map has a `LEFT_OUT` placement; or "none drawn"); each frame of a flight, "t S:
  fv_chopper_2 flies at [..], heading H, pitch P bank B; V m/s across, U up; the gear G m over the ground, O over the floor under it; its
  ceiling y L; spool S; climb C forward F turn T", with what its body met ("its body pushed D m out along [..] (the pushes summed D m, N
  degrees from straight up)", "its gear on a floor", "held at the map's edge", "held still T s, D m from [..]"); and the events: "is
  flown: on its gear at [..] ... (5 of the 5 points from the model's hardpoints) ...", "lifts off at [..], heading H, the engine spooled
  to S", ", at y Y, reaches its ceiling, y L (10 m over the scenery within 30 m of it, its top at y T; 60 m over the floor under it, y F,
  is lower): it climbs no higher" (Y its height, L the ceiling; or the floor's, with the scenery's lower or none drawn; or "over no floor
  ..."), "meets the map's edge at [..] (no floor past it): held back, sliding along it where it can", "'s gear touches at [..], but the
  ground under its feet is steeper than 30 degrees, or a foot has no floor: it hovers over it", "is down on its gear at [..] (D m from
  where the level put it), heading H, on ground A degrees steep, the floors under its feet at [..]", "is down on its body at [..] ...: the
  ground under its hull holds it (its body's pushes summed N degrees from straight up), its gear G m over the ground", "is down as it
  stalled at [..] ...: held still from under it for 0.5 s where it can't settle (its gear on ground steeper than it lands on, or a foot
  over no floor | its body's pushes summed N degrees from straight up), set down as it is, its gear G m over the ground", "has nobody at
  its controls in the air at [..]: it comes down on its own", "'s pilot is thrown out under the canopy's left side at [..] (spot 1 of 4,
  the first clear of walls and roofs)" (or "none of its 4 spots is clear ...: the first"), "is destroyed at [..], in the air: it is flown
  no more", "A refused, the chopper is off its gear: the player stays in; the message line says ...", the beacons' "light" and "go out
  (its engine has stilled | it is broken | it can't be flown)", and the HUD's line with its bar's and lines' places.
* `BF_SOUND_LOG=1`: the engine's borrow ("sound 1f936150: the hummer's engine read from e34's libraries" where a hummer's borrow read it
  first, else "the chopper's engine read from ..."), its start, its stop (with why: "the chopper is broken", "the chopper can't be
  flown", "the world is quiet") and, every 0.5 s, its spool, load, playback speed and volume.
* Shooting it down: `BF_TEST_HIT=<s>,<s>,...` with `BF_TEST_HIT_NEAR=<x>,<z>` (50 BALLISTIC each on the intact breakable with debris
  nearest that point), `BF_SCENERY_LOG=1`, `BF_DAMAGE_LOG=1`.

#### Verified

Runs with `BF_MUTE=1 BF_BACKGROUND=1 BF_VEHICLE_LOG=1`, on sdm_e10 unless named (`BF_SOUND_LOG=1` where the engine was checked),
`BF_CAPTURE` at 15 fps (frame N at about N / 15 s), the frames looked at. Every run with `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2` and no
`BF_TEST_GOTO` parks the body at the map's start, 125 m off: the hook doesn't need it near. Each recipe below was run on the review
round's final build (`Refs #562` on c9cc5b60); the frames named were looked at there or, where it says so, on an earlier build of this
ticket whose lines for the run are the same, line for line (but for the new ceiling's figure in each frame's line). The sdm_e10 and mp6
runs taken on the review round's build before its last edit were taken again on the final one: the same lines and the same frames
(acc3, over1, steep4, e05b, e05c, e10a: `capture_diff`, 0 differ). **The final round** (the product owner's cap near the pads, the
stall counted only with the stick let go, main 79a7b5b merged in) ran the entries marked "final round" on its build; the ticket's flight
and the e10 run were taken again there, the same lines and frames but the ceiling's figures (below), and the mp6 landings too. After it
main 71cead7 (#807, the wrecks' physics, on top of #800) was merged in, without a conflict, and the final round's runs taken again on
that build (the ticket's flight, the pad, over the trees, the stick at mp6's edge, the bank, the steep slope, the unpiloted ledge, the
squad deathmatch round and e10): the same lines and the same frames (`capture_diff`, 0 differ in each); the two shot-down runs below
gave the same lines as before it.
* **The ticket's flight** (`BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2 BF_TEST_PILOT="2.5,1,0,0;6.5,0,0,1;8.9,0,0,0;9.9,0,1,0;15.7,0,0,0;
  19.5,0,0,1;22.3667,0,0,0;23.4,0,1,0;29.2,0,0,0;33,-1,0,0" BF_TEST_VEHICLE_LEAVE="12;43"`, 750 frames): it lifts off at 2.53 (the
  engine spooled to 0.80) and climbs at 8.00 m/s to y 48.59, 32 m over the pad; turns right 151 degrees in the hover in 2.4 s (banked
  7.7); flies north at 29.00 m/s, the nose 5.8 degrees down at speed; let go at 15.7, it stops in 3.2 s, 154.8 m from the pad at
  (-26.04, 48.59, 110.32); turns 180.4 degrees in the hover; flies back at 29 m/s and, let go over z -0.6 at 29.2, stops over the pad 44
  m on; comes down at 6 m/s, slowing from 5 m over the ground, and at 39.40 "is down on its gear at [-22.60, 16.70, -44.50] (1.89 m from
  where the level put it), heading -1.3, on ground 9.6 degrees steep, the floors under its feet at [15.32, 17.21, 17.55]". A at 12.00 is
  refused ("A refused, the chopper is off its gear", the message line's "Land the chopper to get out.", frame 180); A at 43.00 sets the
  body down on the driver's side at [-29.55, 15.98, -42.69]; the engine stops and the beacons go out at 47.00, 4 s on. Its ceiling on
  the way, never reached at y 48.59: y 110.15 over the pad, 107.0 to 110.2 to z 25, 107.5 to 125.4 north of it (final round: before the
  cap y 151.79, 141 to 147 and the same; every other line the same, and 0 of the 50 frames saved differ). The frames (one a second):
  the red beacon on its top and the "Chopper" bar and its three lines clear of the radar (45), the canopy's leaves round it in flight
  at that height (120 to 450), down on the pad (600), Tex beside it with the prompt again (660 to 735). The nose's pitch and the bank
  stayed within the table's numbers (16.7 and 8.0 degrees at most).
* **Over the trees** (the review's ceiling, final round: `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2 BF_TEST_PILOT="2.5,1,0,0;6.5,0,0,1;
  8.9,1,0.3,0;22,0,0.3,0;30,0,0,0" BF_TEST_RSTICK="26,0,-1,4"`, 600 frames, every fifth saved): it climbs north at 8.7 m/s through the
  leaves (frame 150) and at 17.07 ", at y 107.56, reaches its ceiling, y 107.50 (10 m over the scenery within 30 m of it, its top at y
  97.50; 60 m over the floor under it, y 26.89, is lower): it climbs no higher"; the ceiling rises under it past z 25 with the jungle's
  giants, so it reaches it again at 18.93 (y 111.59) and 20.07 (y 114.43); it flies on at y 114.56, not pushed down, the ceiling rising
  to 125.4 by z 99 (the climb was let go at 22), and meets the map's edge at z 127.81 at 29.33. The ceiling along x -25: y 110.15 at the
  pad, 107.0 to 107.5 from z -40 to 25, 107.5 to 125.4 north of it (before the cap, round 2's build: 151.79, 141.3 to 146.6, the same;
  its climb met it at 17.47, at y 113.12, after the ceiling dropped under it from the giant tree's 141, and eased off to 116.86). The
  frames: over the canopy, the treetops under it in the fog (255 to 390); looking down on them with the right stick (420, 450).
* **The ceiling over the pads** (the cap near them, final round: `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_<n> BF_TEST_PILOT="2.5,1,0,0"`,
  300 to 330 frames, every fifteenth or thirtieth; `BF_TEST_RSTICK="17,0,-1,4"` on `fv_chopper_2`): the scenery's line says "its tops
  not counted: h_197628f3 (type h_f7424e69) at [33.64, -9.80, -92.50], drawn from y -77.22 to 143.95 over x -66.7..125.8, z
  -180.9..1.1". Straight up from each pad it ", at y Y, reaches its ceiling, y L (10 m over the scenery within 30 m of it, its top at y
  T; 60 m over the floor under it ... is lower)": `fv_chopper_2` at 15.00, L 110.15 (T 100.15), `fv_chopper_3` at 14.53, 106.32
  (96.32), `fv_chopper_4` at 15.20, 113.29 (103.29), `fv_chopper_6` at 14.87, 110.15 (100.15), each held within 0.3 m over it. The
  frames over `fv_chopper_2`'s pad: through the leaves (150), then at its ceiling the giant tree's boughs across the fog ahead and the
  canopy's leaves under the chopper (195 to 240), and looking down, the leaves under it (270, 300). On e10 (`BF_MAP=e10
  BF_TEST_VEHICLE_ENTER=7.0,fv_chopper_2 BF_TEST_PILOT="8.5,1,0,0"`, 390 frames) the line is the same and its ceiling y 110.10 (was
  151.74), the boughs and the level's light shafts round it (300 to 375). **Before the cap** (round 2's build, `BF_TEST_RSTICK=
  "21,0,-1,5"`, 375 frames): through the leaves (150) and past the giant tree's boughs (240), at 20.20 it reached its ceiling at y 151.84
  (its top at y 141.79, the tree's); fog ahead (300) and, looking down, the boughs faint under it, the ground lost (330, 360). A build of
  the review round whose rule was the map's tallest top alone put every flight's ceiling at y 153.95 (its frames from y 152 to 154: fog
  alone); the grid's rule replaced it.
* **A body against a bank** (the review's blocker, mp6: `BF_MAP=mp6 BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_0 BF_TEST_PILOT="2.5,1,0,0;
  5,0,1,0;8,0,0,0;9,-1,0,0;21,1,0,0;24,0,-1,0;28,0,0,0;30,-1,0,0" BF_TEST_VEHICLE_LEAVE="20;38"`, 630 frames, every fifteenth; the review's
  recipe to 20 s): coming down against a rock face 55.7 m from its pad, at 12.53 it "is down on its body at [45.52, 26.36, -16.10] ...: the
  ground under its hull holds it (its body's pushes summed 22 degrees from straight up), its gear 9.60 m over the ground" (frames 195 to
  285), where c9cc5b60 hovered for good. A at 20.00 is the hummer's refusal, "no clear ground at either door or round the hummer": the
  message line's "No clear ground to get out on." (frames 300, 330); the climb lifts it off again at 21.00 ("lifts off at [45.52, 26.36,
  -16.10] ..., the engine spooled to 1.00", frame 375), it flies back and at 34.40 is down on its body on a hump 18.7 m from its pad (its
  gear 0.60 m over the ground, frame 525); A at 38.00 sets Tex down on its driver's side at [8.09, 25.91, -3.01]; the beacons go out at
  42.00. (Final round, the recipe to 9 s, 240 frames: the same "is down on its body" at 12.53.)
* **A steep landing** (mp6, `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_0 BF_TEST_PILOT="2.5,1,0,0;3,1,0,-1;4.6567,1,0,0;5.5,0,0,0;6,0,1,0;
  8.99,0,0,0;11.5333,0,0,1;12.19,0,0,0;13,-1,0,0" BF_TEST_VEHICLE_LEAVE=21`, 330 frames, every fifteenth): coming down on a ledge's
  edge, at 17.13 "'s gear touches at [-36.34, 30.86, -11.98], but the ground under its feet is steeper than 30 degrees, or a foot has
  no floor: it hovers over it"; held there, at 18.07 it "is down as it stalled at [-36.83, 30.62, -12.43] ...: held still from under it
  for 0.5 s where it can't settle (its gear on ground steeper than it lands on, or a foot over no floor), set down as it is, its gear
  0.00 m over the ground" (frames 255 to 300: on a rock ledge's edge by the gas flare); A at 21.00 sets Tex down on the passenger's
  side at [-30.16, 30.87, -11.50] (frame 315: Tex beside it with the prompt); final round, the same lines. **With nobody at its
  controls** (the same pilot to 13 s and `BF_TEST_COMMAND="13:hawk"`, no leave; final round): the ride ends at 13.67 ("the controlled
  character is another"), it "has nobody at its controls in the air at [-36.31, 47.96, -11.94]: it comes down on its own", its gear
  touches the ledge at 17.13 and at 18.07 it is down as it stalled at the same place. Three other tries at a steep slope came down on their
  bodies instead: 23.4 m from `fv_chopper_3`'s pad on sdm_e10 (21 degrees, its gear 1.86 m over the ground), where A put Tex out round
  it; and on a tree's boughs on sdm_e10 (y 39.27, its gear 11.81 m over the ground) and on something tall on mp6 (its gear 22.93 m over
  the ground), where A is refused for no clear ground beside it and the pilot lifts off again.
* **The stall only with the stick let go** (#562's second review, final round; mp6, `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_0`, every
  fifteenth frame saved): the review's recipe, `BF_TEST_PILOT="2.5,1,0,0;3.5,0,0,0;4.0,0,0.4,0;9.0,0,0.12,0"` (330 frames), eases the
  chopper forward into the rock face beyond its pad; from 11.5 s its body is pushed out of it (the pushes 37 to 63 degrees from straight
  up) and at 13.47 it "meets the map's edge at [50.20, 35.68, -21.77]"; held there with the stick at 0.12, it stays in the air to the
  run's end at 23.47, its gear 21.09 m over the ground (frames 150 to 300: its nose at the rock face), where round 2's build set it down
  "as it stalled" at 14.13 (the review's run). Let go and descending from 16 s (`;16,-1,0,0`, `BF_TEST_VEHICLE_LEAVE=28`, 450 frames) it
  slides down the face and at 20.67 "is down on its body at [44.53, 25.30, -18.79] ...: the ground under its hull holds it (its body's
  pushes summed 21 degrees from straight up), its gear 4.87 m over the ground" (frames 255 to 315); A at 28 is refused for no clear ground
  beside it. Let go without a descent (`;16,0,0,0`) it hovers where it is, its gear 19.34 m over the ground, nothing holding it from under
  it: the hover assist. With `9.0,0,0,0` for the last entry (the stick let go at 9 s) it stops short of the face and hovers 17 m over the
  ground. `idle`'s unit test: nobody at the controls or the stick let go with the descent held is idle; 0.12 forward, -0.3 back, -0.05
  across or a 0.2 climb isn't.
* **A new round of squad deathmatch with a chopper in the air** (#800 merged in, final round: `BF_MATCH=5,3,0,0,1 BF_MATCH_ROUND=8
  BF_TEST_PILOT="2.5,1,0,0"`, 330 frames, every fifteenth): on sdm_e10 (`fv_chopper_2`) the round ends at 8 s, and at the next round
  (12.13) `round_hummers::reset` ends the ride ("vehicle h_161297d3 left with the map") and puts the hummer back; the chopper "has
  nobody at its controls in the air at [-24.42, 61.39, -44.52]: it comes down on its own" and is touching down on its pad at 20.60. On
  mp6 (`fv_chopper_0`; no hummer, so `reset` does nothing) the ride ends on the same frame by the new round's character ("the player
  leaves fv_chopper_0 ...: the controlled character is another; the body stays where it is parked"), and the chopper comes down on its
  own onto its pad. In both the player starts the round on foot, the HUD the body's (frames 195 to 315). The chopper is not put back
  where the level placed it, as the hummers are (below, Found).
* **e05** (the product owner's flyable-everywhere, `BF_MAP=e05 BF_TRIGGER_LOG=1 BF_SCRIPT_LOG=1 BF_TEST_VEHICLE_ENTER=18.0,fv_chopper_0
  BF_TEST_PILOT="19.5,1,0,0;22.5,0,1,0;24.5,0,0,0;27,-1,0,0" BF_TEST_VEHICLE_LEAVE="37;43"`, 720 frames, every fifteenth; the opening
  runs to 16.6 s): it lifts off at 19.53 from its pad at [41.27, 18.30, 28.74] and at 32.27 "is down on its gear at [16.36, 18.59,
  29.39] (24.92 m from where the level put it), heading 92.8, on ground 7.0 degrees steep"; A at 37.00 sets Tex down on its passenger's
  side at [17.63, 18.36, 22.12]; the beacons go out at 41.00. **Shot down there in the air** (the same to 24.5 s, no descent or leave,
  `BF_SCENERY_LOG=1 BF_DAMAGE_LOG=1 BF_TEST_HIT=28,28.3,28.6,28.9,29.2,29.5,29.8,30.1 BF_TEST_HIT_NEAR=16.4,29.4`, 600 frames): the bar
  falling and flashing (435, 450); at 30.13 "'s pilot is thrown out under the canopy's left side at [13.03, 40.31, 32.73] (spot 1 of 4,
  the first clear of walls and roofs)" and the chopper "is destroyed at [16.40, 42.31, 29.96], in the air"; Tex falls 22 m (465) and
  lands alive, his health bar down about a fifth (480, 585). Its DESTROYED chain runs (below, Found).
* **e10** (`BF_MAP=e10 BF_TRIGGER_LOG=1 BF_SCRIPT_LOG=1 BF_SCENERY_LOG=1 BF_DAMAGE_LOG=1 BF_TEST_VEHICLE_ENTER=7.0,fv_chopper_2
  BF_TEST_PILOT="8.5,1,0,0;11.5,0,1,0;13.5,0,0,0;16,-1,0,0" BF_TEST_VEHICLE_LEAVE="26;32" BF_TEST_HIT=34,34.3,34.6,34.9,35.2,35.5,35.8,
  36.1 BF_TEST_HIT_NEAR=-12.26,-66.24`, 660 frames, every fifteenth; the opening runs to 5.7 s): on the pad sdm_e10's `fv_chopper_2`
  stands on (150, the level's title over it), it lifts off at 8.53, comes down on the hump sdm_e10's run below rests on and at 20.67
  "is down as it stalled at [-12.25, 19.50, -66.48] ...: held still from under it for 0.5 s where it can't settle (its body's pushes
  summed 32 degrees from straight up), set down as it is, its gear 0.99 m over the ground" (300); A at 26.00 sets Tex down on its
  driver's side at [-18.77, 18.78, -68.36] (390, the prompt again); the beacons go out at 30.00; shot at from 34, it is destroyed there
  at 36.13 and its blast hurts Tex, 6.6 m off and no longer its pilot, 75 of his 115 (555, 645), as it would anyone beside a break.
  Final round: the same lines but the scenery's and two sentries' entity numbers in the blast's lines, 0 of the 44 frames differ; its
  ceiling over the pad y 110.10, was 151.74.
* **The prompt, A in the air and a landing on its body** (`BF_TEST_GOTO=-30,-42.7,-30,-42.7 BF_TEST_USE=1.5,0.6
  BF_TEST_PILOT="4.0,1,0,0;7.5,0,1,0;10.5,0,0,0;13.0,-1,0,0" BF_TEST_VEHICLE_LEAVE="9;26"`, 420 frames, every fifth saved; frames on
  the earlier build): "Hold [X] to fly the chopper." with the use ring (frames 15 to 25), "the player gets into fv_chopper_2 ... by the
  use button" at 1.87, the body parked where it stood; the HUD fading in (30); A at 9.00 refused (frame 135). Coming down at (3, -93) its
  hull met a bank of about 45 degrees and slid down it at about 0.8 m/s for 5 s before it "is down on its body at [-2.45, 16.83,
  -90.82] ...: the ground under its hull holds it (its body's pushes summed 23 degrees from straight up), its gear 0.60 m over the
  ground" at 23.13 (frames 255 to 350); A at 26.00 set Tex down on its driver's side at [-8.85, 16.03, -92.98], 51 m from where he got
  in (395).
* **A hand-over in the air** (`BF_TEST_GOTO=-18,-36,-18,-36 BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2 BF_TEST_PILOT="2.5,1,0,0;5.5,0,0,0"
  BF_TEST_COMMAND="6.5:hawk"`, 360 frames; frames on the earlier build): at 7.20 the ride ends ("the controlled character is another;
  the body stays where it is parked"), and "fv_chopper_2 has nobody at its controls in the air at [-24.42, 40.59, -44.52]: it comes down
  on its own", at 6 m/s and then slowing; at 12.27 it "is down on its gear at [-24.42, 16.47, -44.52] (0.27 m from where the level put
  it) ... 11.3 degrees steep"; the engine stops and the beacons go out at 16.33. Frame 105 shows "HAWK" over the flight, then Hawk on
  foot at the start.
* **The map's edge** (`BF_TEST_PILOT="2.5,1,0,0;6.5,0,0,1;8.9,0,0,0;9.9,0,1,0"`, 450 frames, the stick held north; on c9cc5b60, its
  flight under either ceiling): "meets the map's edge at [-26.23, 48.59, 127.88] (no floor past it): held back, sliding along it where
  it can" at 17.87, once; it stays at z 128.00, sliding west at 0.31 m/s. A build before the rule flew a leg south-east 203 m out, to
  (75.16, -221.64), over the void past the floor's end about 100 m out. The flight over the trees meets it at y 116.86 the same way.
* **Shot down in the air** (`BF_TEST_PILOT="2.5,1,0,0;5,0,0,0" BF_TEST_HIT=6,6.3,6.6,6.9,7.2,7.5,7.8,8.1 BF_TEST_HIT_NEAR=-24.42,-44.52
  BF_SCENERY_LOG=1 BF_DAMAGE_LOG=1`, 240 frames; frames on the earlier build): eight 50 BALLISTIC x1, the bar dropping and flashing with
  each, its frame red at a quarter; at 8.13 "breakable 78 (h_161297d3) breaks", the effect h_0aa3f030 at [-25.28, 37.87, -43.43], 21 m
  over the pad where it flew, the piece h_ee73f308 at 8.47, the beacons out at once; the player "thrown out under the canopy's left side
  at [-24.97, 34.32, -48.85] (spot 1 of 4, the first clear of walls and roofs)" and spared the blast (no "tex takes" line; on the build
  before `spared` eight, 115 to dead by 8.67); he falls 18 m and lands alive, his health bar down about a fifth (frames 126 and 150).
* **Shot down on the ground** (`BF_TEST_PILOT="2.5,1,0,0;4,0,1,0;6,0,0,0;8,-1,0,0" BF_TEST_HIT=15,15.3,15.6,15.9,16.2,16.5,16.8,17.1
  BF_TEST_HIT_NEAR=-12.26,-66.24 BF_SCENERY_LOG=1 BF_DAMAGE_LOG=1`, 330 frames; frames on the earlier build): down on its body on a hump
  at (-12.26, 19.55, -66.24) at 10.13 (its pushes summed 25 degrees from straight up, its gear 1.00 m over the ground); at 17.13
  destroyed there, the pilot set down at its side at [-18.78, 18.75, -68.13] (`exit_wrecked`), 115 of 115 health and no "tex takes"
  line, the fireball and the pieces behind him (frames 256 to 328). Before the body-rest landing the same descent hung 0.5 to 1 m over
  the hump from 10.5 s on, A refused.
* **No regression** against main 71cead7, #807 merged in (`bf_play_71cead7.exe`, `python tools/capture_diff.py frames`; after the final
  round's merge): the hummer drive below, 0 of 90 differ, and the parked chopper shot to pieces, 0 of 120 differ, their lines the same but
  the scenery's (and a wreck's build time, 3 to 5 ms). Against main 79a7b5b, #800 merged in (`bf_play_79a7b5b.exe`; final round): the same
  two, 0 of 90 and 0 of 120 differ, their lines the same but the scenery's (and a wreck's build time, 3 ms against 4). Against main
  0edfbb4 before (`bf_play_0edfbb4.exe`): sdm_e10's hummer drive (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0"`, 90 frames) 0 of 90 differ; a parked chopper shot to pieces (#85:
  `BF_TEST_GOTO=-6,-22,-24.4,-44.5 BF_TEST_GO_AT=100 BF_TEST_HIT=1.5,1.7,1.9,2.1,2.3,2.5,2.7,2.9 BF_TEST_HIT_NEAR=-24.42,-44.52
  BF_SCENERY_LOG=1`, 120 frames, the break in frames 46 to 70) 0 of 120 differ and its lines are the same but the new "the map's scenery
  measured" line. `BF_SCHEDULE_DUMP=1` (on c9cc5b60): only insertions in `VehicleUpdate` (`chopper::fly`, `chopper::engine`, an
  `apply_deferred`, `chopper::beacons`); no system moved.
* **The scenery's tops measured**: sdm_e10 and e10 126 by 131 cells (13212 under a drawn surface) in 27 to 29 ms (final round, the
  giant tree left out: the same grid in 25 to 28 ms), e05 751 by 784 (465385) in 29 to 31 ms, mp6 45 by 38 (1710) in 5 ms, at the
  map's start.
* **Unit tests** (`cargo test`, final round: 261 of the library's and 1587 of bf_play's pass after the merge of main 71cead7, 1576 before
  it, none fail): play_chopper.rs's thirteen (the names' hashes, the hook, the numbers, the slow-down to land and the ceiling, the bank
  and the pitch, the settle on three feet, the map's edge, the pilot spared, the body over the gear, the boom's headroom; since the review
  the ceiling over the scenery round it (`its_ceiling_clears_the_scenery_round_it`), the stall (`a_chopper_held_still_stalls`, with `idle`
  since the second review) and the grid of tops (`the_tops_lie_on_their_grid`)) and play_vehicle_hud.rs's bar and row
  (`the_bar_is_laid_out_over_the_line`, `the_flight_lines_stand_in_a_row`).

#### Guessed, not done, found

* **Invented**: the whole flight model, its controls and every number above (the ceiling's 60 m, 10 m, 30 m and 4 m cells, and the giant
  tree left out of it, the product owner's cap; the stall's 0.5 s, 0.3 m and 75 degrees, and its stick rule); the prompt's, the HUD's and
  the message's English; the beacons lit while the engine turns; the pilot spared the break's blast (the hummer's rule, #649); the
  thrown-out spots; the body-rest and stalled landings; the engine's pitch and volume curves (to tune by ear: every run was muted).
* **Not done** (follow-ups): the guns (the model's hardpoints hp_fire2 and hp_fire3, its gun pods); the AI seeing and shooting at the
  pilot and the chopper (a seat for #558's contact: today the AI ignores a flying chopper); mates riding along; the radar and the squad
  following the chopper (the body stays parked where the pilot got in); damage from a crash or a hard landing (#557's impacts are the
  hummer's); setting down on a character (nothing clears one under it: a chopper coming down on its own onto someone stands on its
  collision); the map editor's vehicles group (#662) putting a chopper down; e16's escape chopper on its paths and AI pilots (out of
  scope).
* **Not run**: the map editor moving a chopper (`take_up`); a pilot killed in the air (he has [a rule](#vehicles-whoever-is-at-the-controls-can-be-hurt) since 2027-01-01); a cutscene or the editor while one flies; a
  chopper that can't be flown (its collision can't be made to move: no map's chopper is one, so its engine and beacons going out with
  it are untested); the pad and the keys (every flight was the hook's: its let-go is exactly 0, as the pad's dead zone makes a
  let-go stick; a stick resting just outside the dead zone reads as steering, and a chopper held from under it then waits for it to be
  let go before it stalls).
* **Found**: (1) Over sdm_e10's pads the giant tree's boughs put the ceiling 136 m over the pad, where the view is fog: the product
  owner capped it near the pads (#562's review), the tree left out of the tops (above, "The cap near the pads"). (2) A leg of
  200 m from `fv_chopper_2`'s pad doesn't fit on sdm_e10: the floor ends 172 m to the north (z 128) and about 100 m to the south-east, so
  the ticket's flight went 155 m north and back; a build before the edge's rule flew 203 m out to the south-east over the void, into the
  fog. (3) A body-rest landing leaves the gear over the ground: 0.6 to 1.0 m in most runs, 9.6 m against mp6's rock face, 22.9 m on a
  ledge. (4) A slope of 45 degrees under the hull (a bank) slides a descending chopper down it slowly (0.8 m/s for 5 s in the prompt run)
  before it rests. (5) `BF_TEST_FLY` was taken (the free camera's flight), so the hook is `BF_TEST_PILOT`. (6) The break's blast also hurts
  the scenery round it (sdm_e10's fence posts, 8.33 of their 40 hit points), as any break's area does. (7) **The campaign's scripts follow
  the chopper's break, not where it is** (flown there by the product owner's choice): e05's `fv_chopper_0`'s DESTROYED chain enables
  trigger_damage276, a fixed damage sphere at its pad ([43.0, 23.4, 28.5], 18 m, 100 a second, for about 0.47 s) with routers, sounds,
  timers and the shake e05_chopper_explosion_shake (not run, #232), so broken 27 m away in the air (the run above) it still broke the pad's
  scenery (breakables 15 to 22 at 30.93); e10's `fv_chopper_2`'s DESTROYED makes wpoint869 and wpoint870 valid (a route opens where it
  stood) and plays the same shake, so a chopper flown off its pad leaves that route shut until it breaks. (8) The leave's words say "round
  the hummer" for a chopper ("A refused, no clear ground at either door or round the hummer", play_vehicles.rs's log). (9) Got out where
  the ground rises in front of the body (mp6's run, frames 570 to 615), the body's camera, looking back at the craft as after a hummer
  (`Exit::look`), is pulled in to 0.4 m by the ground (BF_CAMERA_LOG: "target 0.400 ... wall floor") and his face fills the view until
  the view is turned: the follow camera's wall test, on the hummer's leave path (a hummer left on such a slope not run). (10) **A new
  round of squad deathmatch leaves a flown chopper where it is** (#800): the restart puts the hummers back where the level placed them,
  repaired (the product owner's rule for them, play_round_hummers.rs), but a chopper stays where it came down on its own after the ride
  ended (or broken); whether a round puts the choppers back too is the product owner's call. On a map with no hummer (mp6) the ride
  ends by the new round's character, not by `round_hummers::reset`, which does nothing there: the same end, another log line.

### Vehicles: get out with E, the chopper on Space and Shift, the hummer's Space brake (#826)

**Reloaded's own** keys, the product owner's call (#826 and its two comments, for v0.1.0): the button that gets the player into a
vehicle gets him out again, the chopper climbs and descends on the keys beside the movement keys, and Space brakes the hummer.

#### What the real game does

Nothing to copy: the game drives and flies nothing and has no keyboard. Its one ride is the turret, left by A's press on the pad
(VB_JUMP 36, `FUN_0022a7c0`, which gives `FUN_0008a560(slot, 0)` at 0x22ac91), and the pad keeps that. Until #826 Reloaded used A
(Space on the keyboard) for the hummer's and the chopper's get-out too (#554, #562), Shift and Ctrl for the chopper's climb and
descent, and only S (the pad's left trigger) braked the hummer.

#### What Reloaded does

* **Getting out** of the hummer and the chopper: E on its press (play_vehicles.rs `GET_OUT_KEY`, `GetOut::key`) or the pad's X on
  its press (`VB_X`, VB 6, the use button: `Triggers::pad_press`, the frame X goes down on a pad, play_hints.rs `buttons`). Space
  and the pad's A get nobody out now. E's press is the key's own, never the OS's key repeat (`repeated`, the review's): bevy 0.16
  takes a repeat of a key let go while still down for a press, and the Move To cursor lets its E go so (play_squad_menu.rs
  `read_buttons`), so the E that accepted an order, held on, got the player out half a second later. The pad's X gets nobody out
  while Squad Command's Move To cursor is up (`GetOut::cursor_up`, the review's): the cursor takes its own buttons, the pad's A and
  B, so A, the get-out before #826, was the cursor's then, and X isn't one of them. The refusals are as they were: "Land the chopper to get out." in the air, "Cannot get out while
  the hummer flips." during a righting, nothing under a cutscene, nothing under the test tools' free camera or the map editor's
  flight (E is the camera's up there; the log says "E / X under the free camera ...").
* **A turret** lets go on E's press as well (play_turret_control.rs `control`), and on the pad's A as the game has it: VB_JUMP is
  read on the pad alone now, so Space, its key in the VB table, no longer lets a turret go. The turret's HUD line is the game's and
  still says "[A] to disconnect".
* **The press that gets in never gets out**: the get-out reads E's press, so the E held to board (the prompt's 0.3 s hold) gets
  nobody out however long it is held on, and a press after letting it go does, at once. The other way round, the use button still
  held as a ride or a turret's session ends arms nothing until it is let go (play_usables.rs `Usables::hold_over`, read by
  `Usables::button`; play_weapon_pickups.rs `Guns::hold_over`, read by `Guns::button`, since the review): the press that gets out
  doesn't get the player back in (the prompt's hold would start again at once, the body beside the door), nor take a placed turret,
  nor start a console's bypass, nor swap his gun for one lying in front of him (the pickup's hold keeps its own arming; a turret
  taken over by the prompt's hold kept the pickup armed all through the session). The ride's frames don't read the use key (play.rs
  `read_input` gives the parked body no press), which is why the end has to say so.
* **The HUD's leave line** says "[X] to get out." (X's glyph in A's place: as wide, so the lines stand where they stood). The hints
  show the pad's glyphs alone, as all of them do: no "[E]".
* **The chopper**: Space climbs (on the ground it lifts off once the engine has spooled up), Shift (either) descends, Ctrl does
  nothing; the pad's triggers as before (play_chopper.rs `CLIMB_KEY`, `DESCEND_KEYS`). Space counts from a press made at the
  controls (`Fleet::space`, `space_climbs`): one held on from before (the pause menu's RESUME, a panel's accept, the free camera)
  climbs nothing until it is let go and pressed again, so the press that closes the pause menu doesn't lift a landed chopper off.
* **The hummer**: Space held is the brake alone (play_driving.rs `STOP_KEY`, `Controls::stop`): it slows the hummer at `BRAKE`
  (7.5 m/s², and what cancels the slope's pull that way) whichever way it rolls, holds it at a stop (under `HOLD_SPEED`) and never
  reverses, where S at a stop reverses; it wins over W and S (their pedals, the pad's triggers' and BF_TEST_DRIVE's too, are off
  while it is held) and wakes nothing (`Controls::asked`). The skid's brake measure counts it, and `BF_VEHICLE_LOG`'s step line says
  "Space (the brake alone)". The pad gets nothing new.

#### Test hooks

* `BF_TEST_KEYS=<s>,<key>[,<hold s>][;...]` (play_testtools.rs, the test map: `--test`): the key pressed at that time and, with a
  hold, kept down that long (without one let go the next frame), so `BF_TEST_KEYS="1.0,e,2.0"` beside a hummer boards by E's hold
  and keeps E down through the ride's start.
* `BF_TEST_VB=6,<s>`: the pad's X, its first frame a press: the get-out. `BF_TEST_VB=36,<s>`: the pad's A, a turret's leave (no
  vehicle's now).
* `BF_TEST_PAUSE=...;key:space@<s>:<held s>` (play_pause_menu.rs) presses Space as a keyboard event outside the test map too: the
  pause menu doesn't open in a `--test` session, so the chopper's Space after the menu is checked on a plain `BF_MAP` run.
* `BF_TEST_VEHICLE_LEAVE` presses the get-out as before ("E / X" in its log lines).
* No new hook for the review's round: `BF_TEST_COMMAND` (play_squad_menu.rs) brings the Move To cursor up aboard, `BF_TEST_GUN`
  (play_weapon_pickups.rs) lays a gun by the door, and under `BF_TEST_GOTO`, whose autopilot reads no key, `BF_TEST_USE` holds the
  use button as E's hold would (the get-out itself is read from the keys, `BF_TEST_KEYS`'s E). An OS key repeat can't be made by
  a hook (`BF_TEST_KEYS` presses `ButtonInput` itself, `BF_TEST_PAUSE` sends fresh presses): the unit test has it.

#### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, frames looked at; the developer's scratchpad, `t826dev/cap/`.)
* **The hummer by E** (sdm_e10, `BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-26.8 BF_VEHICLE_LOG=1
  BF_TEST_KEYS="1.0,e,2.0;5.0,e,1.5;8.0,e,0.6;10.0,e" --test`, 180 frames): E held from 1.0 to 3.0 boards at 1.33 "by the use
  button" and, held on 1.7 s more, gets nobody out; E at 5.07 (held 1.5 s) gets out at 5.13 "E / X (the get-out)", the mates with
  him, and held on beside the door (the body 0.70 m from the hull) doesn't board again; E held at 8.07 boards at 8.40; a tap at
  10.07 gets out at 10.13. Frames 17 (the prompt), 45 and 75 (aboard: "[X] to get out." with X's blue glyph), 77 to 98 (out, the
  prompt back, nobody boarding), 125 (in again), 152 (out).
* **The pad** (the same hummer, `BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_VB="36,2.5;6,3.5" BF_TEST_KEYS="3.0,space" --test`, 75 frames):
  A at 2.5 and Space at 3.07 do nothing; X at 3.5 gets out at 3.60.
* **The chopper by the new keys** (sdm_e10, `BF_START=9 BF_VEHICLE_LOG=1
  BF_TEST_KEYS="0.5,s,0.7;1.6,e,0.6;3.0,space,4.0;7.3,ctrl,1.0;8.0,e;8.5,shift,8.0;17.0,e" --test`, 285 frames): walked to
  `fv_chopper_2` by S and boarded by E's hold at 1.93; Space held from 3.07 lifts it off at 3.13 and climbs it at 8 m/s; Ctrl from
  7.33 to 8.33 does nothing, it hovers; E at 8.07 in the air: "Land the chopper to get out." (frame 123); Shift from 8.53 descends
  it at 6 m/s, slowing for the touch, landed at 15.07; E at 17.00 gets out at 17.07. Frames 22 to 270; the HUD's row: "[X] to get
  out.", the triggers' "to climb." and "to descend.". The recipe walked there by W, with `BF_CAMERA_YAW=-2.48`, until #852 turned
  the start points to face down their -z, as the game's do: the chopper is behind start_point15 now, so S (the camera's yaw is
  the point's at a start point, which `player_at_start` sets over `BF_CAMERA_YAW`: the -2.48 never applied, and is dropped). On
  #852's build the new recipe logs main 0417746c's old one line for line from the boarding on, but for where the body was parked
  ([-29.61, 16.87, -48.48], 0.50 m from the hull, against [-31.03, 16.60, -47.16], 1.09 m), and frames 123 and 270 show the same
  rows.
* **The pause menu's Space** (sdm_e10 with no `--test`, where the menu opens: `BF_START=9 BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2
  BF_PAUSE_LOG=1 BF_VEHICLE_LOG=1 BF_TEST_PAUSE="esc@3.0;key:space@4.5:0.8;key:space@7.0:1.0"`, 150 frames): the menu opens at
  3.07 on RESUME; Space at 4.53 accepts it (the clock let go at 4.60) and is held 0.8 s on into play: the chopper stays on its gear
  (frames 75 and 100); a fresh Space at 7.07 lifts it off (the sim's 5.60; frames 115 and 140).
* **The hummer's Space brake** (sdm_e10, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_KEYS="1.5,w,9.5;5.5,space,4.0" BF_VEHICLE_LOG=1 --test`, 175 frames): W to 14.70 m/s; Space
  from 5.53 with W still held: the throttle off, "Space (the brake alone)", 14.70 m/s to 0 by 7.40 (1.9 s, about 13 m, up a slight
  rise); held on to 9.53 it stands within a millimetre ([25.072, 16.815, 30.456]), its speed rocking to -0.04 m/s and back as the
  stop's pitch settles, at rest from 8.13: no backing up; let go, the W still held drives it on from 9.67. Frames 75 to 155.
* **Under the free camera** (the same hummer, `BF_TEST_DRIVE="1.5,1,0;5.0,0,0" BF_TEST_FREECAM=2.0 BF_TEST_FREECAM_OFF=5.0
  BF_TEST_KEYS="3.0,e;3.5,space,1.0;6.0,e" --test`, 105 frames): E at 3.07: "E / X under the free camera ...: nothing"; Space from
  3.53 to 4.53 brakes nothing (the hook's throttle takes it from 11.1 to 14.4 m/s); E at 6.07, the camera off, gets out at 6.13.
* **A turret** (e05, hawk at the console of turret h_e6c32f56: `BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
  BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE="2.0,0.6;14.9,1.5" BF_TURRET_LOG=1
  BF_TEST_KEYS="13.0,space;15.0,e" --test`, 270 frames): taken over at 10.80; Space at 13.07 does nothing (frame 200, the turret's
  view); E at 15.07 lets it go at 15.13 ("A / E"); the use button held from 14.9 to 16.4, through the release, starts no bypass
  at the console (frames 228 and 250: "Hold [X] to bypass (Moderate).", no ring). The pad's A (the same run with `BF_TEST_VB=36,15.0` in
  the keys' place, no `--test`, 240 frames) lets it go at 15.13 as before.
* **No regression** against main's 107f46d build: on foot (sdm_e10, `BF_START=10 BF_TEST_GOTO=18.6,-30.6,30,-20`, 60 frames) no
  frame differs; a hummer driven by the hooks (`BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0.4;4.5,0,0"`, 90 frames) differs in
  75 frames, every difference inside the leave line's glyph (x 561 to 590, y 626 to 655): A's green glyph become X's blue one.
* **A gun by the door, E held out of the hummer** (the review's round 2: sdm_e10, `BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-26.8
  BF_TEST_GOTO=18.60,-30.64,18.6,-23.6 BF_TEST_GO_AT=99 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_GUN="L-Shot-50,7.04,0"
  BF_TEST_KEYS="4.0,e,2.0" BF_TEST_USE="4.0,2.0;7.5,0.6" BF_WEAPON_LOG=1 BF_VEHICLE_LOG=1 --test`, 165 frames: the gun 1.27 m from
  the door's spot, the autopilot's view on it): E at 4.07 gets Tex out at 4.13, the L-Shot-50 his target at once (dot 1.00, "Hold
  [X] to swap L-Shot-50."). **Before the fix** (97958e58's build) the held E started the pickup at 4.40 with no press of its own
  and swapped his Confed LZR-23 for it at 5.07 (frames 68 to 78); **with it** nothing happens while E is held, to 6.0 (frames 68 to
  90: the prompt stands), and the fresh press at 7.5 swaps at 8.47 (frame 125), so the gun was there to take.
* **The pad's X under the Move To cursor** (the review's round 2: the hummer above, `BF_START=10 BF_TEST_VEHICLE_ENTER=1.0
  BF_TEST_COMMAND="2.0:flint:0.4;2.8:move;8.0:cancel" BF_TEST_VB="6,4.5;6,9.0" BF_SQUAD_MENU_LOG=1 BF_VEHICLE_LOG=1 --test`,
  200 frames): Flint selected, Move To at 2.87, the cursor up and the game running from 3.13. **Before the fix** X at 4.5 got the
  player out at 4.60 with the cursor still up (frame 90: out, "Look to select position"); **with it** X at 4.5 does nothing
  (frames 70 to 120: the cursor aboard), the cursor is cancelled at 8.07, and X at 9.0 gets out at 9.13 (frames 135, 155).
* **No regression from the review's round**: the hummer by E and the turret above rerun on its build, 0 of 180 and 0 of 270
  frames differ from the first round's; the swap of pickups/weapon-pickups.md's smallest recipe (`--test BF_TEST_GOTO=0,0,0,-1.8
  BF_TEST_WALK=1 BF_TEST_GUN="L-Shot-50,3.0,0.0" BF_TEST_SWAP=5`, 110 frames) against main's 107f46d build: 0 differ, the pickup at
  5.33 and the grab at 6.00 as before.
* **The key repeat** (the review's round 2): no capture (a hook can't make one); `a_key_repeat_gets_nobody_out` runs bevy's own
  keyboard system: a press gets out, the cursor's E taken and let go, then the OS's repeat that bevy takes for a press
  (`just_pressed` true) gets nobody out, a paused frame's press neither, a hook's press does.
* **Unit tests** (`cargo test` after the review's round 2 and the merge of main 9fa2c61: the library's 264 pass, 2 ignored;
  bf_play's 1617 pass, 1 ignored, none fail): `space_climbs_and_shift_descends` and
  `space_climbs_from_a_press_at_the_controls` (play_chopper.rs), `space_stops_the_hummer_and_holds_it` (from the top speed in
  about 15 m and 2 s, then 5 s held: no reverse, with the throttle held or not), `space_brakes_and_holds_and_never_pulls` and
  `space_is_the_brake_alone_over_the_pedals` (play_driving.rs), `the_use_key_held_out_of_a_ride_arms_nothing` (play_usables.rs),
  `a_hook_holds_a_key_for_its_time` (play_testtools.rs); since the review `the_use_key_held_out_of_a_ride_arms_no_pickup`
  (play_weapon_pickups.rs) and `a_key_repeat_gets_nobody_out` (play_vehicles.rs).

#### Guessed, not done, found

* **Reloaded's own**, all of it (the product owner's keys); the game's A on a turret is kept for the pad.
* **Not run**: a real keyboard and a real pad (every press was a hook's: BF_TEST_KEYS, BF_TEST_VB, BF_TEST_PAUSE's `key:space`);
  the map editor's flight (its guard is the free camera's, `Blocks::flying`).
* A press of E straight after the boarding hold is let go gets out at once (no grace time): the ticket asks only that the boarding
  hold be let go first.
* A Space held on after a menu's accept closes it (the pause menu's RESUME) brakes the hummer while it is held: a little slowing,
  left unguarded (the chopper's climb is guarded: a lift-off would surprise).
* **Not run**: a turret left with E held beside a lying gun (the same `Guns::hold_over`, called where the turret's session ends, as
  `Usables::hold_over` is: its unit test has the case of a press that took the turret over), and a real OS key repeat (the unit
  test runs bevy's keyboard system on made events).
* **Found**: the turret's HUD line says "[A] to disconnect" (the game's, `FUN_000ca4e0`), the pad's button; a keyboard player now
  leaves by E, which nothing on screen says. The pause menu doesn't open in a `--test` session (`may_open`), so a hook's Space
  there reaches the game as a plain press. On foot, the Move To cursor's E let go while still down comes back at the OS's repeat
  as the use key held (play.rs `read_input` reads `pressed`), so the E that accepted an order, held on, can start a use's hold
  half a second later: as on main before #826, not changed here (the get-out alone reads the repeat flag). **Fixed by #835**: the
  use key reads the repeat flag too (play_usables.rs `UseKey`), so a hold the repeat began uses nothing until E is let go
  ([../squad/squad-command-menu.md](../squad/squad-command-menu.md), "On foot (#835)"); BF_TEST_PAUSE's `repeat:` makes the OS's
  key repeat in a run now.

### Vehicles: the hummer's cab (#984)

The hummer's windows are glass, and behind them is a cab: a wheel, gauges, a screen and pedals for the driver; a laptop, switches, a
grab bar and the closed roof hatch (left for #560's gunner) for the front passenger; levers, a handbrake and a radio between them;
lockers, fuel cans, ammunition and two rifles behind. The two in the cab sit on its seats, and the driver is drawn for the first time.
**Reloaded's own design**, which the product owner approved on 2026-12-24 (version 2 of the ticket's pictures), furnished with the game's
own props.

#### What the real game does

Nothing of it. Its hummer is a breakable object nobody rides in. The mesh (h_fbcd676a) is an empty shell with a floor and a roof, and its
three window geosets wear a dark opaque picture: the rear window (material h_efe95d2b), the two side windows (h_f4a4b7e5) and the two
halves of the windscreen (h_e686a021). (The ticket's h_e3f722a9, h_f07ca6eb and h_ee81061c are those materials' textures.) The seats, the
valve, the laptop and the rest stand about as scenery in other levels; no level has them all, and the game never reads one level's archive
for another.

#### What Reloaded does

* **The windows** (play_vehicle_cab.rs): the three geosets come off each hummer's model, and five panes of glass take their place
  (`GLASS`: the design's tint, 22% opaque, seen from both sides, with a faint sheen where a pane mirrors a light), each sorted among what
  is see-through (smoke, sparks) by its own place. Nothing else of the outside changes. The far mesh h_f2ca57fc has no part in it:
  Reloaded draws a hummer's most detailed mesh at any distance, so there is no switch to show anything wrong.
* **The interior** (play_vehicle_cab_design.rs): every part's place, in metres in the hummer's frame. The dashboard's body, the console,
  the shelf, the levers, the pillars and the handles are plain shapes of ours (`bf_viewer::shapes`: boxes, bars, discs, rings and flat
  panels). The seats, the steering wheel (an oil valve's hand wheel without its pipe), the laptop (a desk's, without the desk), the
  lamp, the lockers, the cans, the radio, the ammunition, the grenades and the rifles are 16 meshes of the game's, and the floor, the
  door panels, the switches, the keys, the screens and the dials wear 13 more of its materials. Made once: 42 meshes (one a material,
  4,323 triangles) that every hummer of the map shares.
* **The lining**: the hull is drawn from outside only (its back faces are culled: none of its materials is two-sided), so from inside there
  would be nothing between the interior's own panels. The hull's triangles round the cab are drawn again facing in, made at run time from
  the player's own mesh, 12 parts.
* **The strips** (`Builder::seals`): the hull is a single skin, so where the interior ends short of it before the bonnet or the load bed one
  would see the ground out there. Rubber strips, a ledge over the two air intakes and dark plates close what the design left open, 1 to 6
  cm wide: at the windscreen's foot, over the pedals, over the rear wall and at its ends.
* **The light** is the hull's own: the interior takes the lamps and the pair (outdoors, or indoors in a hangar) the hummer's parts are
  drawn by. The map editor's light switch (#705) turns it with its hummer, fitted before the switch or after. The ceiling faces down, away
  from the lights that shine from above, so it gets a glow of its own (`lamplight`, a fit to the design's picture); the screens and the
  lamp's face are lit by themselves. As every level mesh, the interior casts no shadow.
* **It is only seen**: no collision, so shots, grenades and the ride's camera meet the hummer as before. It goes with the model when the
  wreck takes its place: the wreck's cab is the game's.
* **The seats moved** (play_vehicle_ai.rs `SEAT_SIDE`, `SEAT_BACK`): both stand 0.5 m from the middle line and 0.3 m behind the doors'
  middle, over the chairs. The driver's was at x -0.86 and the passenger's at 0.77, at the doors' middle (the first was half the way to
  the hull's side, which the design took for 0.5 m), so they moved 0.36 and 0.27 m inward as well as back. The hips stay 1.15 m up and
  the head 1.8, so what the AI aims at is as high as before; the feet are 0.725 up, on the mats. The AI's aim, the sight rays and the hit
  tests all read these points, and moved with them.

**The two in the cab** (play_vehicle_cab_pose.rs, over the idle that plays):
* **The driver is drawn** (until now nobody was at the wheel): his model alone. His place stays the parked one beside the hummer
  ([above](#the-body-rides-along) and Vehicles 2), so everything that reads it is as it was, and he was as safe (until 2027-01-01, [below](#vehicles-whoever-is-at-the-controls-can-be-hurt)). The hunter lord, the
  hounds and the Shadoon, whom Reloaded shows in no seat of a hummer (#668), stay hidden: at their wheel nobody is seen. (A chopper's pilot
  was too, until [the chopper's cockpit](#vehicles-the-choppers-cockpit-985), where the hunter lord is drawn as well.)
* Both sit still, upright and square to the front, whatever their idle does (Brutus and the Ferals lean 25 degrees ahead on foot, the
  Seers' followers 40): an idle's look-around twists hips and shoulders, and a heel went into the seat's box, a toe through the toe board
  and a shoulder through the seat's back. The trunk breathes on, and the head looks where the idle has it look, at most 70 degrees round
  (`LOOK`), the neck's bones sharing the turn: with the shoulders held square an idle's whole look-around would be the neck's alone, 94
  degrees.
* Their feet are flat on the mats, the driver's before the pedals with the wheel's rim between his knees. His hands hold the rim, a
  quarter to three and a little up; the passenger's lie on its thighs. Using a medkit in the seat, the hands go to the clip's place over
  0.25 s and back (`HANDS_TIME`), over the seat's arms, and there no further than the room before the seat (`keep_in`): the clip is a
  standing body's, which takes the item at its hip and holds it out at arm's length, and here that is in the console and the dashboard.
* **Each body is measured as it first gets in**, on its own skin and idles, not told by its name: how high a head may reach
  (`HEAD_UP`: the four Seers sit 0.05 to 0.17 m lower), how far ahead (`HEAD_AHEAD`: Brutus and the Ferals sit 0.05 further back), how
  long its hands and feet are, how thick its thighs. 0.3 to 1.2 ms, once a character. It replaces `CAB_FIT`, a value for Brutus's clips,
  which only the lean has now (`LEAN_FIT`).
* The Seers' robes are turned ahead under the thighs, the hem kept off the floor and under the wheel, and the priests' capes hang down
  before the seat's back.
* **The Shrikes sit** in the cab, where they knelt since #668: its seats leave no floor to kneel on. In the bed they kneel as before. As a
  sitter, a Shrike in the front seat now leans out of the window and fires, which a kneeler never did.
* **No guns are drawn on them** while they sit there (`guns_away`): one on the back would be through the seat's, one in the hand in the
  dashboard. The passenger's gun is back in its hand as it starts to lean out, those on its back once it is half way out.
* **The lean out of the window** (#679) is what it was before the cab: leant out, everyone who sat there before is where it was
  (`at_window`, `LEAN_OUT`; Brutus and the Ferals 0.08 m lower and 0.12 further back, #668's fit, `LEAN_FIT`) and in the pose it had
  (`lean_out`), its legs too. So its reach, its line of fire, its camera and the parts of it a shot finds are as they were. Its soles are
  still on the hull's own floor (`LEAN_FLOOR`), 1.7 cm in the cab's.
  **The way there is new**, as it starts at the cab's seat, 0.26 m further in and 0.3 back, and takes the same 0.35 s: the joints go over
  from the one pose to the other, the feet along the floor (`between`). So the gun is clear of the hummer a little later (0.07 s for most,
  no later for Tex, 0.13 for Hawk; before, it came through the door as the lean began), and so is the first shot of one whose gun is ready to
  fire as it leans.

**What isn't as in the pictures**, each for a rider's sake: the seats stand 0.1 m lower (`SEAT_BASE`: the hips the AI aims at stay where
they were, and the tallest head is under the roof) and 0.11 m further back (`CHAIR_BACK`: the riders' own backs, Tex's gun rack and the
priests' capes were 7 to 16 cm behind the front of the seats' backs); the hatch's handle is at the hatch's front edge and flatter (in the
middle it was in the Seers' heads and 1.5 cm over Tex's); the gear lever leans 2 cm to the middle, off Tex's knee; the lamp hangs 9 cm
further back, off the Seer priests' cowls. For a camera's sake: the strips (above), and with them the dashboard, the rear wall and the
panels under the roof 1 to 6 cm wider, out to the doors; the door panels go down to the floor (their lower edge ran up to 8 cm over it, and
the hull's bare grey showed); the middle dial stands 3 mm before the other two, whose rims it overlaps (all in one plane, which of them was
drawn there changed with the view). The pictures' own lights in the cab aren't drawn (above). The glass is less smooth than the
design's (`GLASS_ROUGHNESS`): as smooth as that, a pane mirrored one of the level's lights as a white spot the size of a head, like a lamp
lit in the cab. The dials are dark, as in the pictures: on the game's console they shine cyan. The two people of the .blend were scale
figures.

**Props from other levels** (`bf_viewer::bf::props`, for the troop ship and the restored ship too): `Props::read` takes a list of `Want`s,
each a mesh (with the materials its geosets name) or a material, by its hash, with the archives that have it, the first choice first. The
archives named first are read together, a thread each; what one doesn't give (its file missing or damaged, or without the thing) is asked
of the next on its list; what none gives is in `Props::missing` and left out. Only what was asked for is kept. **Nothing of the game's is
in the program**: hashes and places only.

**An archive is unpacked once for all the interiors that ask something of it at the same time** (#985), as unpacking and parsing it is what a
read's time goes to: what it gave is kept for the session, what is asked of it while it is being unpacked comes from that unpacking, and no
more than four are unpacked at the same time (`UNPACK_AT_ONCE`), whoever asks. What is asked of it later, and it hasn't given yet, takes
another unpacking. So play.rs `load_map` has the hummer's props and the chopper's asked for one right after the other, before it reads any
sound: with the hummer's sounds read between the two, as it was at first, e16 and m08_b were unpacked twice. What a read brings back is the
same either way.

The cab's come from four archives, the smallest set that has them all: e16, m08_b, m14_d and mp8. play.rs `load_map` starts reading them
on a thread as soon as it finds a hummer among the level's objects (`vehicle_cab::PROPS`, a `Reader` of play_interior.rs, `borrow`) and
waits for it at the end (`wait`), so a cab is there from the first frame. A hummer the map editor puts down on a map without one starts it
then, and has its windows as the game's until it is done (a run that must repeat, a capture's, waits for it). They're read once a session,
and a map with no hummer reads nothing. A prop or a material that can't be read is named in a warning and left out: a panel goes plain
dark. An interior that can't be made at all (the hummer's own mesh not loaded, the reader failed) is said in a warning too, and the
hummers stay as the game has them for the rest of the session, a later map's too.

#### Where it runs

* `play_interior.rs`: what the vehicles' interiors have in common (#985): the props' thread (`Reader`), one for each interior; the meshes
  and the materials, made of what an interior's own module has put together (`Plan`); and hanging them under each vehicle's root
  (`Fitter::fit`), whoever drew it (a level, the map editor, a new round's #800).
* `play_interior_build.rs`: what they are put together of: the names of the props and materials more than one of them has, the looks, the
  builder of the plain shapes and the props, and what room each part takes up (`Space`).
* `play_vehicle_cab.rs`: the hummer's: its hull's panes and lining, and `fit`. `play_vehicle_cab_design.rs`: what stands where in it.
  `play_vehicle_cab_pose.rs`: how a body sits there, and at a chopper's sticks (#985). `play_vehicle_cab_fit.rs`: the clearance log and
  its tests, the cockpit's too.
* `bf/props.rs` (with character.rs `Game::lend_materials`) and `shapes.rs` in the library.
* `play_vehicle_riders.rs` `seat` places the driver's model; `play_vehicle_seated.rs` has the pose's calls, the hands, the guns put away;
  `play_vehicles.rs` `drives` and `hidden` say who is drawn; play.rs `weapon_fx` hides the guns.

**One new system**, `fit`, in a schedule of its own, `CabUpdate`, right after the ride's `VehicleUpdate`: a hummer drawn, or drawn again,
in a frame has its cab in that frame, and no other system's order or parameters change. In `BF_SCHEDULE_DUMP` it is the only
difference from main's 9ecbe231: 782 systems for 781, the 37 other schedules line for line the same.

#### Test hooks

* `BF_CAB_LOG=1`: what was read, from where, in how long and how much of it was waited for; what is missing; each hummer fitted; each
  body as it is measured; and each second how near each of the two in the cab is to every part of it (`cab fit t 4.00 Brutus in the
  driver's seat: Hands the steering wheel 0.020 at [-0.37, 1.52, -0.56]; ...`: over 0 is into it, in metres).
* `cargo test --bin bf_play -- --ignored every_body_clears_the_cab --nocapture`: every body that can sit in the cab (each model and motion
  set once, with the clips of the first of its types), in both seats, through its idles and a medkit's use, against what the cab's parts
  take up. An idle is looked at every 0.2 s, so not what is between two looks. It needs the game's data (`BF_DATA_DIR`) and takes a minute
  and a half. Run it after any change to the design or the pose.
* The rides' hooks as before; `BF_TEST_FREECAM` with `BF_TEST_FREECAM_OFF` between poses for views from inside.

#### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, frames looked at; against main's 9ecbe231 build. "Clear" is measured on the drawn skin.)
* **From outside and inside** (m08_b by daylight, hummer 0 at (63.8, 152.5); `BF_TEST_FREECAM` round it and in it, `BF_TEST_SQUAD_SLOT`
  for who is aboard, no HUD): Tex, Brutus, Hawk, a militia man, a Shrike Heavy and a Seer Priest, each in both seats, seen from the front,
  through the windscreen, through each side window, through the rear one, and from the dashboard's two ends: each on its seat with the
  back before the seat's back, the driver's hands on the wheel, the lockers, the cans and the rifles behind them. The empty cab on mp8
  from the design's own eight views, beside the design's pictures: every part where it stands there but for the list above.
* **Every body, measured** (`every_body_clears_the_cab`): the 128 character types share 30 bodies that can sit (a model and its motion set);
  each in both seats through its idles, those of the first of its types, looked at every 0.2 s (60 times a clip at most), and through a
  medkit's use, every 0.05 s. In the 10,552 poses looked at **no head, hand, arm, knee, leg or foot is in anything**. The nearest: Tex's
  knee 3 mm from the gear lever; McTavish's arm 6 mm from the wheel, Brutus's 6 mm from the window frame and a Feral's hand 11 mm from
  the dashboard, as they use the medkit; the feet 10 mm and Kingman's leg 12 mm from the console; Brutus's head 27 mm under the ceiling.
  In something by design (`may` has each with its limit): hips and thighs in their own cushion (10 cm at most; a robe further), a hand's
  fingers round the wheel's rim, the soles on the mat, the Seer Priest's cape and Tex's gun rack 45 and 26 mm in the padding of the seat's
  back, and the Seers' robes, wide cloth, in the console beside the seat (12 cm), the seat's box and by 27 mm the wheel.
* **In the game** (`BF_CAB_LOG=1`, m08_b, a new pair of riders every 2.8 s by `BF_TEST_SQUAD_SLOT`, `BF_TEST_VEHICLE_ENTER` and
  `BF_TEST_VEHICLE_LEAVE`): 26 of those bodies, a type of each, in both seats, as the test has them. Not tried: the deathmatch's Gunthar
  Ghent, McTavish, Shrike Heavy and Shrike Soldier. They are the campaign's models on the deathmatch's own motion sets, with the same idles,
  and their figures in the test are the campaign ones' to the millimetre. A minute aboard with Tex and Brutus, through their long idles:
  clear throughout.
* **Nothing pokes through the hull**: `nothing_of_the_cab_pokes_through_the_hull` tests the corners of the design's every triangle against
  the hull's (needs the game's data, else it is skipped). The steered front tyres stay 0.38 m clear, and the doors don't open.
* **Nothing is seen out of it but through the windows**: `nothing_is_seen_out_of_the_cab_but_through_its_windows` (the game's data again)
  looks 10,000 ways round from each of twelve places in the cab: no line comes out by a slit. Without the strips 421 of the 120,000 did. (8
  leave by the game's own hull, which is open up to 5 mm under the side windows' panes.) In the game (m08_b, the hummer at its own place and
  then slid 4 m along and 3 m aside by `BF_TEST_MOVE_OBJECT`, twelve views from inside by `BF_TEST_FREECAM`): what changes with the ground
  outside is in the windows alone, where before the strips it showed in lines under the windscreen, over the pedals and over the rear wall.
* **The lean against main's** (sdm_e10; `BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6
  BF_TEST_SQUAD_SLOT="0.5,brutus,empty;0.5,flint,empty;0.6,hawk,<type>" BF_TEST_VEHICLE_ENTER=1.5
  BF_TEST_NPC="2.0,shrike soldier,enemy,fight,10,-22,18" BF_TEST_VARY=89 BF_TEST_NPC_HP="2.3,1,9999;5.0,1,1"`, 9000 hit points each by
  `BF_TEST_SQUAD_HP`, a free camera outside at (2.9, 2.1, -1.9) in the hummer's frame): Brutus, Tex, Hawk, Flint, a militia man, the Feral
  Colonist, the Outcast and the two shamans, leant out at a Shrike that stands still: the same muzzle to the centimetre; all 106 hits on
  them and all 45 of theirs at the same times, on the same parts, for the same damage; and under the windows at most 14 of the picture's
  402,000 pixels off by more than 12 of 255, in 21 frames of each.
* **The Shrikes' lean has less behind it.** They kneel in the bed, so they have no sitter's legs for the lean to bend: a branch of their own
  (`Body::legs`) gives it the ones measured for the cab, down to the hock. No unit test covers that branch, and there is nothing to compare
  it with: on main's they knelt in that seat and never leant. A Shrike Soldier and a Shrike Heavy were looked at by the recipe above, on the
  way out and leant out, where each fired at its target and hit it.
* **The rides and fights** (the recipes of [Vehicles 9](#vehicles-9-squad-mates-ride-along-561) and [the riders
  shoot](#vehicles-the-riders-shoot-679) on sdm_e10, against main's build):
  - *Shot at in the front seat* (a passenger alone there, who can't die, and an enemy on foot, `BF_TEST_NPC`, 17 s from each place of a
    ring round the hummer): Brutus from 36 places, 646 hits and 1,855 hit points, 619 and 1,802 on main's; Tex from 17 of them, 537 and
    1,553 for 480 and 1,450. Right out of the window it is as on main's: Brutus 351 hits for 1,105, 11 of them in the head, for main's 348,
    1,100 and 11; Tex 339 for 1,064, for 327 and 1,056. So it is sat, wherever the fight runs as on main's (Brutus 19, 39 and 22 hits on
    both, on nearly the same parts). The rest is from places where it runs another way, the enemy strafing elsewhere, as the passenger sits
    elsewhere.
  - *Driven past two Shrikes*, on either side: the same hits on everyone aboard, within two.
  - *Firing from the front seat*: by Brutus, handed over to the player on the way, the same leans and hits, his first shot 0.07 s later
    (above); by the brain, with three Shrikes round the standing hummer, all 96 hits of everyone's the same, for the same damage.
  - *Handed over at the wheel* (the player to the bed, to the front seat and back, the hummer driving on): 82 lines of the drive the same.
  - *Rolled over by 90 degrees, and blown up with four aboard*: the logs the same.
  - *Killed in the front seat*, as a mate and as the player: the logs the same but for the seat's new place.
  - *Alone at the wheel and shot at*: as many strikes on the hull, 0.35 m nearer the middle, where the driver is now.
  - *Getting in and out*: the frames are main's but for the windows and what shows through them.
* **A medkit** used in the cab (sdm_e10, `BF_TEST_INV=Medkit:3`, 20 hit points left by `BF_TEST_SQUAD_HP`): Brutus in the front seat, and
  Tex left at the wheel by a hand-over: the hands go to the clip's place, short of the dashboard and the wheel and over the seat's arms,
  and back to the thighs and the rim.
* **Its life**: a new round's hummer (#800, sdm_e10 indoors, the cab as dark as the hangar) has its cab again; one put down by the map
  editor on sdm_e34, which has none, has it from the frame it is put down in a capture, and in a live run after 106 ms, without a wait;
  hit points down to 8 of 100, the smoke and the fire drawn before the glass as before; the wreck shows the game's burnt cab and nothing
  of ours.
* **The map editor's light switch** (#705), thrown before the cab is there (#985; the test map, `BF_DETERMINISTIC=0`, so the capture doesn't
  wait for the props: `BF_TEST_PLACE=0.5,hummer,0,8,180 BF_EDITOR_LIGHTING=0.2,indoor,dark
  BF_EDITOR_EDIT="0.56,select,placed:1;0.56,light,indoor;4.0,light,level"`): the cab fitted to a hummer already lit indoors is dark with
  it, and lit again with it once it is switched back, as one never switched. (It stayed black before: the lining and the interior had taken
  the switched parts' light for the hummer's own.)
* **Maps with no hummer** (sdm_e34 with a fight, m01_a's start, mp1): 80 frames, **0 differ** from main's; nothing is read.
* **Loading**: from the program's start to the first played frame (`BF_FRAME_TIME_LOG=1`), the two builds in turn: mp8 5.92 s against
  main's 5.93 (five runs each), m08_a 5.12 against 5.03 (four each), within the runs' spread (half a second). The props take 0.3 to 0.5 s
  on threads beside the level's own load, which waited 0 ms for them in all runs but two (1 and 8 ms); the interior is made of them in 6
  ms.
* **The frame time**: eight hummers in view on mp8 (two of its own four and six of seven put down by `BF_TEST_PLACE`; the camera above
  them by `BF_TEST_FREECAM`), `BF_FRAME_TIME_LOG=1`, no pictures, `BF_TEST_SETTINGS=vsync=false`, 1280 x 720, the medians of frames 301 to
  2,000, the two builds in turn, twelve runs each, while others built on the machine (i5-13600KF, RTX 3080): **4.94 ms a frame against
  main's 4.87**, 0.07 more with a standard error of 0.08: inside the runs' own spread (4.57 to 5.54 and 4.73 to 5.09). The main schedules
  take 2.43 against 2.19 ms. `fit`, looking for a hummer without a cab, takes 11 us of them with eleven hummers among 333 placed models.
* **What it shares with other vehicles' interiors taken out of its own modules** (#985): the same cab. The recipe on sdm_e10 with a hummer
  got into (`BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_VEHICLE_ENTER=1.5 -- --test`), 90 frames: **0 differ** from
  the build before.
* **Unit tests**: the reader (what is asked of which archive, and a missing one passed over), the plain shapes, the design (the seats
  stand where `seat_local` puts the riders; a cab without its props), the panes and the lining, and the pose on a plain body: the driver's
  fists on the rim, the feet on the mats short of the toe board and the console, the hands on the thighs, a hunch sat up, a twist sat
  square, a tall head lower, a robe ahead off the floor, a cape before the seat's back, a medkit's hands before the seat; and the lean:
  where one leant out has its hips, soles, ankles and knees, on Brutus's clips and on another's
  (`a_leaning_passenger_is_where_it_was_before_the_cab`), and its feet along the floor on the way (`a_lean_takes_the_feet_along_the_floor`).

#### Guessed, not done, found

* **Reloaded's own**, all of it: the game has no interior, no riders and no driver at the wheel. Fits, each labelled in its comment: how
  upright and how still the two sit, where hands and feet go, the ceiling's glow, the glass.
* **Not in it** (the ticket's): the wheel and the driver's hands don't turn with the steering; the gauges and screens show nothing true;
  getting in and out has no animation (#877); the hatch stays shut (#560 opens it); the wreck's cab is the game's.
* **Known**: the leaning passenger's legs still go through the door (#695). A slim body sits upright with a hand's breadth between
  its shoulders and the seat's back. A front passenger's gun appears as it starts to lean out.
* **Found**: seated in the **bed**, the Seers' robes hang through its floor (since #668).

### Vehicles: the chopper's cockpit (#985)

The chopper's canopy is glass, and under it is a cockpit: a seat, a stick at each hand, pedals, and a dashboard with two screens, three
dials, switches and a gun sight. Behind an arch is the equipment bay, with a drum of ammunition and its feed for each of the two guns, a
generator, a locker, gas cylinders, ammunition, two rifles and a hatch in the floor, and in its left side a door, shut. The pilot is drawn
for the first time, at the sticks. **Reloaded's own design**, which the product owner approved on 2026-12-24 (the ticket's pictures),
furnished with the game's own props, for one pilot and no passengers.

**This was the first part of #985.** The door's moving, its steps and the climbing in and out came after, in
[climbing in and out of the chopper](#vehicles-climbing-in-and-out-of-the-chopper-and-the-transports-doors-and-ladder-985-973).

#### What the real game does

Nothing of it. Nobody flies its chopper, and it is never seen from inside. The mesh (h_ed95837f: 14 geosets, 2,088 triangles) is an empty
shell, and its canopy is one geoset of 16 triangles (material h_ef9caa6c) in a dark opaque picture (the texture h_fa1b42ff). The choppers
that e01 and e16 fly on their scripts are another type of the same mesh (`fv_chopper_nondestory`).

#### What Reloaded does

* **The canopy** (play_cockpit.rs) comes off each chopper's model, and nine panes of glass take its place, one for each stretch of it between
  its creases (`GLASS`: the design's tint, 20% opaque, the hummer's glass otherwise), each sorted among what is see-through (smoke, sparks)
  by its own place. Nothing else of the outside is to change.
* **The interior** (play_cockpit_design.rs `build`): what stands where, in metres in the chopper's frame. The dashboard's body, the
  consoles, the sticks, the pedals, the gun sight and the frames are plain shapes of ours (`bf_viewer::shapes`). The seat, the laptop, the
  radio, the drums, the generator, the locker, the gas cylinders, the lamps, the ammunition and the rifles are 13 meshes of the game's, and
  the walls, the floor, the hatch, the switches, the keys and the screens wear 13 more of its materials. Made once: some 50 meshes, about
  8,500 triangles, that every chopper of the map shares.
* **It is fitted into the hull as that is read.** The walls, the roof, the arch, the canopy's frames, the cowl under it and the door's edges
  follow the game's shell, so their places aren't in the program: they are measured on the player's own mesh (play_cockpit_hull.rs). In 50
  cuts across the hull (`Section`) lines go out from the cabin's middle, and the lining lies 9 cm in from where they meet it (`GAP`); the
  frames run along the glass's edges, 7 cm in from them (`FRAME_IN`; 15 at the nose).
* **None of it goes out through the hull.** The hull has a notch on each side of the canopy, between the body under the glass and the pod. The
  lining is laid in flat panels from the points of one cut to those of the next, and a panel with a corner on either side of the notch goes
  out across it, though each corner is within. So one point of every cut is in the notch itself (`Section::notch`), the roof begins in a cut
  of its own just behind the glass (`ROOF`), the walls stay under the pods' intakes until those have ended (`INTAKE`), the back wall is laid
  in pieces round the cabin's middle, and the door's frame goes round its opening alone. (In the first build a fin stood out of the hull at
  each of the canopy's rear corners, and a piece of the door's yellow frame over the door.)
* **The hull's inner side**: the hull is drawn from outside only (its back faces are culled: none of its materials is two-sided), so past
  the glass's edge one would look out between the lining and the hull. The triangles that are the shell round the cabin (`Hull::shell`) are
  drawn again facing in.
* **The side door**: what the hull has on its left side from 2.52 to 4.2 m up between z -2.86 and -1.7 (`DOOR`) is cut out of its geosets
  along those planes (`split`) and drawn again, in the same materials, on a node of its own, with the door's inner side. It is shut, in the
  very place the hull had it. The triangles beside the cut are broken at its corners (`cut_points`): else 12 of these would lie on a side
  that goes straight past them, and a pixel between the two could stay open. The seat is on a node of its own too, that stands at its foot.
  The nodes' names are `cockpit door` and `cockpit seat`, beside `cockpit`, which has all that stands still: the first two are there for
  the rest of #985 to move.
* **The light** is the hull's own: the interior takes the lamps and the pair (outdoors, or indoors in a hangar) the chopper's parts are drawn
  by. The design's pictures have five lamps in the cabin besides. What they lit has a little light of its own instead (`lamplight`): half its
  picture's brightness for the roof and a fifth for everything else that wears one (both fits, by eye, to those pictures), and a faint grey
  for the plain shapes, whose sides away from the level's lights were black (a guess). **So at night the cabin is a lit one in a dark
  chopper**, by design: that light is there whatever the level's (the numbers are below). The lining is laid in flat pieces over the hull's
  creases and lit as one round wall. As every level mesh, the interior casts no shadow.
* **It is only seen**: no collision, so shots and the flight meet the chopper as before. It hangs from the model, so it flies with it, and is
  gone with it when the chopper breaks.
* **Which choppers have one**: those that can be flown (`fv_chopper`: e10's six, sdm_e10's four, e05's and mp6's one), flown or parked. The
  scripted ones of e01 and e16 stay as the game has them, and their maps read nothing for it, as any map without one to fly.

**The pilot** (`Seat::Pilot`):
* **He is drawn at the sticks** from his first step there, the frame after he got in, until his ride ends, turned and carried with the
  chopper: his model alone (play_vehicle_riders.rs `at_controls`, which draws the hummer's driver too). His place stays where he got in
  ([above](#vehicles-10-fly-the-chopper-562)), with the squad and the radar, and nobody sees him in the cockpit. What hits him finds him here
  ([since 2027-01-01](#vehicles-whoever-is-at-the-controls-can-be-hurt): `vehicles::met`, and `vehicle_seated::root` for the parts of his body). The hounds and the
  Shadoon stay hidden, as in a hummer (#668): at their sticks nobody is seen. **The hunter lord is drawn here** (the product owner's decision,
  2026-12-25; play_vehicle_seated.rs `PILOT_SETS`), though not in a hummer: he sits as a Shrike does. His tail, which the pose lays ahead of
  him as it does a robe, goes out through the canopy and the hull's side under it, by up to 1 m. That is accepted.
* **He sits as the hummer's driver does**, by the same code (play_vehicle_cab_pose.rs), over the idle that plays: the hips still, the back
  upright, the head looking where the idle has it look, the feet flat on the floor before the pedals, each hand round the grip of its stick
  with the thumb's side up. What a seat asks of who sits in it (its floor, the room over the hips and before them, its back, what the feet
  stay short of, what the hands hold) is its `Chair`. None of his guns is drawn. Each body is measured once, as it first sits on a chair;
  under this glass, 1.98 m over the floor, nobody has to sit lower or further back.
* **He casts no shadow at the sticks** (play_cockpit.rs `shade_pilot`), on the ground or in the air, and has his again once he is out. The
  characters cast one and the level's meshes none, the chopper among them, so his alone fell through the shut hull: with the chopper on its
  gear a hard black patch on its left skid and the gun beside it. Nor is there one of his on himself or on the cockpit's walls.
* **Shot down**, he is thrown out as before, on the first clear spot of the same four; the clear line to it begins at his hips in the seat
  now (`HIPS`), where it began at a guessed seat 0.5 m further back and 0.6 lower.

**What isn't as in the pictures**: the seat stands 6 cm further back and 7 cm lower, its foot let into the floor (`SEAT`), as the heavier
bodies' backs were too far through its back, and on the floor the chair is higher than their lower legs are long: their thighs sloped down
through its cushion and out under it. The hips are 2 cm higher over it (`HIPS`), and the pedals 0.2 m nearer (`PEDALS`): no pilot's feet came
near them. The consoles have an outer side and the dashboard a front, which the pictures leave open: a panel is drawn from one side only, and
one saw through them. The door's sill ends at the hull all along it (the pictures' comes 0.3 m out through the hull at its back end), the cowl
under the canopy goes on to the hull and to the glass's tip (`SHORT`), and a frame closes what is under the floor's front edge: past all three
one saw the ground. The walls, the roof, the back wall and the door's frame are laid within the hull (above): the pictures' go out through it.
The canopy's frames run 7 cm in from the glass's edges, not 11 (the product owner's decision, 2026-12-25), as the strip of glass outside them
showed as a light line along the hull against a light sky; it is narrower now, and still there. The steps, which are to come out of the sill
as the door opens, aren't drawn. The pictures' own lamps throw no light (above), and the glass is less smooth, for the hummer's reason
(`GLASS_ROUGHNESS`).

**The props** are read as the hummer's are ([above](#vehicles-the-hummers-cab-984); `cockpit::PROPS`), from six archives: the hummer's four
(e16, m08_b, m14_d and mp8), and the two that have the generator (e34, and no other) and the floor's grating (sdm_e10, or e10). e10 and
sdm_e10 have both vehicles, and unpack each archive once for the two, as both are asked for at the same time. A chopper whose model has none
of the hull the cockpit is made for is named in a warning, once, and stays as the game has it (play_interior.rs `Fitter::hang`; so does such
a hummer).

#### Where it runs

* `play_cockpit.rs`: hanging it in the choppers (`fit`), drawing the pilot (`seat_pilot`) and his shadow (`shade_pilot`), and what becomes of
  the hull (`plan`). `play_cockpit_design.rs`: what stands where. `play_cockpit_hull.rs`: the hull measured and cut.
* Shared with the hummer's cab: `play_interior.rs` and `play_interior_build.rs` (a part of the model that is cut is `Left::Cut`),
  `play_vehicle_cab_pose.rs` (how a body sits on a `Chair`) and `play_vehicle_cab_fit.rs` (the clearance log and the tests).
* `play_vehicles.rs` `flies` says who the pilot is; `play_vehicle_seated.rs` has the pose's calls.

The three systems (and since #1002 a fourth, the windows' `look_out`) run in that order in a schedule of their own, `CockpitUpdate`, right after
the cab's `CabUpdate`: after the frame's flight,
so a chopper drawn, or drawn again, in a frame has its cockpit in that frame, and the pilot is where the flight has taken it.

#### Test hooks

* `BF_CAB_LOG=1`: the cockpit's lines begin with `cockpit:`: what was read, from where, in how long; what is missing; what it was made of;
  each chopper fitted (`cockpit: fv_chopper_2 fitted, 14 of its model's parts found, 1 windows made glass, 3 parts cut, lit outdoors`). Each
  second how near the pilot is to every part of it, as the cab's two (`cab fit t 2.07 brutus in the pilot's seat: ...`).
* `cargo test --bin bf_play -- --ignored every_body_clears_the_cockpit --nocapture`: every body that can sit at the sticks (each model and
  motion set once, with the clips of the first of its types), through its idles, against what the cockpit's parts take up. An idle is looked
  at every 0.2 s, so not what is between two looks. It needs the game's data (`BF_DATA_DIR`) and takes two minutes. Run it after any
  change to the design or the pose. What a part of a body may be in, and how far, is `may_the_pilots`' to say; **the hunter lord has a list of
  exceptions of his own** (`LORDS`: his tail, and the plates of his back in the seat's), a little over what he is in now, as he is drawn all
  the same.
* Three tests in play_cockpit.rs, with the game's data, else skipped:
  * `nothing_of_the_cockpit_is_seen_past_the_hull`: no corner of the cockpit is through the hull, none of its triangles crosses it, and in
    pictures of the chopper the test draws from 200 ways all round (a place every 2 cm) it is seen through the canopy alone. On the first
    build it finds 107 triangles, and the cockpit past the hull from 93 of the ways.
  * `the_outside_is_seen_through_the_canopy_alone`: of 126,000 ways out, from five places in the cabin and from just behind every pane, none
    leads out but through the canopy.
  * `the_shut_door_leaves_no_crack`: the hull with the door shut in it has every side of a triangle shared, or open, that the game's mesh has
    so, and no other.
* The flight's hooks ([above](#vehicles-10-fly-the-chopper-562)): `BF_TEST_VEHICLE_ENTER=<s>,fv_chopper_<n>`, `BF_TEST_PILOT`. For a view from
  inside, `BF_TEST_FREECAM` with `BF_TEST_FREECAM_OFF` between poses and `-- --test`: over the seat of mp6's, the way the pilot looks, it is
  `BF_MAP=mp6 BF_NO_HUD=1 BF_TEST_FREECAM=1,1.376,29.842,8.703,-61.6,-17`. sdm_e10 is dark; daylight there, also under `--test`:
  `BF_EDITOR_LIGHTING=0.2,day "BF_EDITOR_FOG=0.2,colour,0.62,0.72,0.82;0.25,start,60;0.3,end,600"`.

#### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, the frames looked at; `BF_CAB_LOG`, `BF_VEHICLE_LOG`.)
* **Every body, measured** (`every_body_clears_the_cockpit`, the seat and the pose as they are now): the 32 bodies that are drawn there (a
  model and its motion set; two are the hunter lord's), each through its idles, those of the first of its types, looked at every 0.2 s (60
  times a clip at most): 4,314 poses.
  * All but the hunter lord: no head comes within 5 cm of anything, and nobody's anything within 5 cm of the dashboard, the pedals, the
    canopy, its frames, the walls or the right console. No foot or knee is under the cushion. The nearest: a hand 13 mm from the seat's arm
    (Kingman's), an arm 25 from it (his) and 19 from a stick (Hawk's), a thigh 8 from a stick (Brutus's), a robe 4 from the left console (the
    Seer priests'). In something: a hand in the grip it holds, 22 mm at most, half of it; hips and thighs in the cushion, which is 7.5 cm
    thick (Brutus's, the Ferals' and Kingman's thighs 10 cm, so 3 out under its front edge; a Shrike Heavy's 7, everyone else's less); Tex's
    gun rack 16 mm in the padding of the seat's back; and the Seer priests' robes down through the seat, their capes 9 cm in its back.
  * The hunter lord: his tail is in the floor, the seat, the dashboard and the consoles, 0.87 m past the walls and 1.03 past the canopy; the
    plates of his back are 25 cm in the seat's back. The rest of him is as the others: thighs 8 cm in the cushion, his feet 46 mm short of the
    pedals.
* **Every pilot of the cast, seen** (sdm_e10's `fv_chopper_2` on its gear; 26 types put in the player's slot in turn by
  `BF_TEST_SQUAD_SLOT`, with the free camera inside and outside, in daylight): each sits upright, a hand round either stick and his feet on
  the floor, and is seen so through the glass. The Seers' long fingers stand off the grips. The hunter lord the same way, from ten places: he
  holds both sticks, and his tail lies ahead of him on the left, out through the canopy and over the hull. With the Shadoon or one of the two
  hounds aboard the seat is seen empty.
* **In flight** (e05's chopper, pitched 13 to 17 degrees down and banked up to 14 either way, seen from inside and outside): the cockpit, the
  glass and the pilot stay with it, and in thirteen looks of BF_CAB_LOG's Tex is nowhere nearer to anything than the test has him.
* **The outside against the build before it** (feature/hummer's; nobody in it, the free camera all round, over, behind and under it and close
  to the canopy's rear corners and the door: 129 views, sdm_e10's in daylight, at night and in its own light, mp6's and e05's in theirs): what
  is seen through the canopy differs, and nothing of the cockpit is seen anywhere else. (In the first build 515 to 1,250 pixels were, in each
  of five close views of the rear corners and the door.) What is left outside the canopy is up to 9 single pixels a view, on the hull itself,
  up to 61 levels of 255 apart, and 1 or 2 levels over much of the side the door is cut from: the first build has the same pixels in the same
  colours (all 47 in the 17 close views compared), so they come of the cut or of the hull's inner side, not of the lining. Nothing shows
  where the door is. With the door's node moved away, in a trial build, its opening is clean from outside and from within.
* **At night** (sdm_e10, `BF_EDITOR_LIGHTING=0.2,night`, four views): the canopy's area is 22 to 29 of 255 bright on the average, the game's dark
  canopy 7 to 9. In a trial build without `lamplight` it is 7 to 10, so the rest of the light is the hull's own, which is the same in all three.
* **The pilot's shadow** (sdm_e10's and e05's own light, the chopper on its gear): the first build's black patch on the left skid and the gun
  beside it, up to 6,800 pixels in a close view, is gone, and both are as they are without a cockpit. Out again, he is in every pixel as in the
  first build, which let him keep it there.
* **Flying as before** ([Vehicles 10](#vehicles-10-fly-the-chopper-562)'s recipes, against d3831331: a flight, the use button and its refusal
  in the air, a hand-over in the air, shot down in the air and on the ground, and with 8 hit points left, which kills him, a new round, e05's
  and e10's): the 1,922 lines the logs have of the nine flights are the same, and in the pictures only the canopy differs while he flies.
  Once out he stands 1 to 2 cm aside of where he did: an idle moves the body it plays on a little, and at the sticks he plays the seat's.
  After the changes of 2026-12-25 (the lining, the shadow, the hunter lord) six of the flights again, against the first build: their 2,206
  lines are the same.
* **Broken** (parked, shot to pieces): nothing of the cockpit is left.
* **A cutscene in flight** (`BF_MAP=e10 BF_SCRIPT=e10_farcast_out,8`): he is at the sticks, so no longer in the picture where he got in.
* **The map started again in flight** (sdm_e10, `BF_TEST_PAUSE="esc@4.5;down@4.7;a@4.9;a@5.3"`): nothing is read or made again, the four
  choppers are fitted again, and he sits there again. On e10, whose restart goes back to e06, nothing goes wrong.
* **The first-person view on as he gets in** (`BF_TEST_FIRST_PERSON=0.5`): his head is put back. (Since
  [#1002](#vehicles-the-view-from-the-seats-1002) he sees from the seat then, his head cut out as on foot.)
* The last three again after the changes of 2026-12-25: the same.
* **Where it has no part**: e01's and e16's scripted choppers, e34 with no vehicle, and the hummer driven on mp8 and sdm_e10: every picture
  is the build's before it, and on the first three nothing is read. After the changes of 2026-12-25 the hummer on mp8 with its driver and on
  m08_b with the squad aboard, e01's chopper from five places, e16's first ten seconds, and mp1 and sdm_e34 with no vehicle: not a pixel
  differs.
* **With #984's last changes merged in**: the front passenger's lean (Brutus and Tex, [the recipe above](#vehicles-the-hummers-cab-984)) is
  #984's own build's in all 120 pictures of each; a flight, a hand-over in the air and one shot down there are, in every picture and every
  line of the flight, the build's before the merge.
* **`BF_SCHEDULE_DUMP`**, sorted: all there is more is `CockpitUpdate`, its three systems and the sync point after the first. The changes of
  2026-12-25 add nothing to it.
* **Reading and making it** (sdm_e10, 19 runs beside other programs): 0.04 to 0.23 s an archive, its wait for its turn with it, on threads
  beside the level's own load, which waited 0 to 4 ms for all of them; 15 to 52 ms to make, 23 in the middle, once a session. The first build
  unpacked two archives twice in each of its 19 runs, and the load waited up to 37 ms for it (71 in earlier runs).
* **The load** (sdm_e10, from the program's start; the build before the cockpit, the first build and this one in turn, on a busy machine).
  Nine rounds at above-normal priority: to the end of `load_map` 1.55, 1.56 and 1.45 s in the middle, and no more processor time with a
  cockpit; to the end of the first frame 7.2, 7.2 and 7.5 s, where this build was between 1.5 s sooner and 3.6 later than the one without.
  Ten rounds at the usual priority: it was the later one in nine, by 0.9 s in the middle. The tester had the first build 0.17 to 0.4 s later.
  **What that is isn't known**: not the wait, and not the second unpacking, which was on threads of its own and is gone. It wants a quiet
  machine.
* **The frame time** (sdm_e10, a view of it from the front, six runs each in turn, other games running; the tester's, with the first build):
  7.57 ms in the middle, 7.45 without a cockpit. Not measured again with the 700 triangles it has more since.
* **Unit tests**: the hull's cuts, its notch, its shell, the glass's frames and panes, a box cut out whole, the door shut without a crack,
  nothing of the cockpit through the hull or seen past it, the outside seen through the canopy alone; the pilot's hands on his grips, his feet
  short of the pedals and between the consoles, no shadow of his at the sticks; who is drawn in which seat, and a pilot drawn away from his
  place; what an interior makes of a cut part, and that a vehicle with another hull is left as it is.

#### Guessed, not done, found

* **Reloaded's own**, all of it: the game has no interior and no pilot. Fits, each labelled in its comment: how the pilot sits, the light of
  the roof and of the walls, the glass. The plain shapes' grey is a guess.
* **Done since**: the door's moving, the steps, walking in at them, the climbing in and out, the seat's sliding
  ([below](#vehicles-climbing-in-and-out-of-the-chopper-and-the-transports-doors-and-ladder-985-973)). **Not in it**
  (the ticket's): the guns (#820; the sight on the dashboard is only a shape), a view from the seat ([#1002](#vehicles-the-view-from-the-seats-1002) has it), sticks that move and screens that show
  something true, passengers, a pilot hit through the glass. The wreck is the game's.
* **Known**: a map made in the editor has the choppers of the level it is made from, and no other: the editor neither puts one down nor copies
  one ("no tool makes a h_f96a4b05"), as before the cockpit. Against a light sky the strip of glass outside the canopy's frames, 7 cm wide
  now, still shows as a light line along the hull.

### Vehicles: the view from the seats (#1002)

With the first-person view on (P, or OPTIONS' First-Person View: [first-person.md](first-person.md)) the player sees from the eyes of his
body in its seat: the hummer's driver's, its front passenger's and its two bed riders', and the chopper's pilot's. Getting in goes straight
to those eyes, getting out straight back to the ones on foot, and P switches between them and the third person's view from any seat. What P
last said holds through getting in and out, as it does through a hand-over. **Reloaded's own**, all of it. The seats of the two large ships,
the Atlas and the Phoenix, have the same view: [ship-seats.md](ship-seats.md#the-view-with-his-own-eyes-1002).

#### What the real game does

Nothing of it: it has no first-person camera ([first-person.md](first-person.md), "What the game has"), and nobody rides its vehicles.

#### What Reloaded does

* **Two kinds of seat.** The driver and the pilot steer with the left stick and look round with the right one or the mouse, as in the third
  person: the view turns up to 100 degrees to either side, 63 down and 52 up (`limits`), and goes back to the front 0.6 s after they are
  let go, by the chase view's own rule (play_vehicle_camera.rs `spring_back`). A rider who rides hidden (a hound, the Shadoon) does the same.
  The riders who shoot ([above](#vehicles-the-riders-shoot-679)) aim with the view, and it is the follow camera at their eyes, as on foot:
  the crosshair, the lock box, the scope and the shots take it as they do there, so a shot goes where the crosshair points. Their aim turns
  with the hummer, which it doesn't in the third person: there the world is what one looks at, here the hummer is all round one.
* **Where the eyes are** (`placed`). On a chair they are at a place fixed in the vehicle, 0.1 m ahead of the neck's (`NECK`), and go round it
  as one looks round; the head's own place goes round with every glance of the idle and bobs with its breath. Each body has its own height
  and distance over its hips, measured on its rest pose as it first sits there (play_vehicle_cab_pose.rs `Sitter::eyes`: the `los` hardpoint, as on
  foot, or the head's pivot of a body without one), and is then held in the room its seat has (`Room`, fits): in the cab 2.0 to 2.08 m over
  the ground, where the road comes in sight over the bonnet from 10 m on and the roof is still 0.17 m off; in the cockpit 3.88 to 4.02.
* **The front passenger leaning out of its window** takes the view along: on its own neck, as it is posed, from `ON_ITS_NECK` of the way out
  on, and under the window's upper rail (`RAIL`). Out there it sees on round to 170 degrees behind it on that side, as far as it can fire. It
  leans out as in the third person: when it raises its gun.
* **The bed's riders** have their eyes on their necks too, as their upper bodies turn all the way round with the aim, and hold their guns up
  all the time (`armed`). How much of a gun is then in the picture is its clip's doing, as no arms are moved into it in a seat: Hawk's all the
  way round; of Flint's rifle and of Brutus's gun, held lower, the end of the barrel, and looking down over the cab next to nothing or nothing.
  They have no limits but the aim's own. Seen so, the upper body is where they look at once (play_vehicle_seated.rs `ease_aim`), as the arms on
  foot are; in the third person it still turns there over a few frames.
* **The body** is drawn as the seat has it, its head and neck cut out as on foot (`headless`): looking down one sees one's lap, and one's hands
  on the wheel or the sticks. No arms are moved into the picture. Its shadow keeps its head.
* **The windows** are clear to whoever looks out of them so (play_interior.rs `look_out`): an unlit glass that hides a twelfth of what is behind
  it (`SEEN_OUT_OF`, a fit by eye). Their own is lit by the level, which is right for a pane on a vehicle and a haze all over the picture from
  behind it: on mp6 it had the night sky ahead at (41, 58, 23) of 255, which is at (22, 21, 19) now. From outside, and in every other vehicle,
  they are as they were.
* **The horizon** (`Calm`). The eyes' place is the vehicle's to the millimetre, else the interior would be cut open by the near plane or slide
  about; the view's turn is the vehicle's too, but calmed:
  * **In the hummer** the view goes up and down with the slope and leans half as far as the hummer leans, and follows a change of either over
    0.25 s. So a bump or a hard landing moves the cab round the player, and not the world; on a hill the view is on the slope within half a
    second of the wheels, and the road stays in it.
  * **In the chopper** the view is fixed to the craft: the cockpit stands still and the horizon tilts, as in a real one, and as the draft of
    the pilot's HUD has it (#1036). The flight eases its tilt itself, so there is nothing to calm.
  * **The product owner's to choose** (`BF_SEAT_HORIZON`): the hummer's view fixed to it as the chopper's is (`1,1,0`: the cab stands still, the
    whole world jolts), or a level one (`0,0,0`: the world stands still and the cab tilts round one; up a slope the dashboard comes up over
    the road, which is why it isn't the default).
* **Getting in and out** are cuts, and so is P in a seat. A camera that went from the eyes on foot to those in the seat would go through the
  door and the body. The frame the ride ends in is still seen from the seat, moved on with the vehicle; so is the one an overturned hummer throws
  him out in. On foot again he looks on the way he looked from the seat, his body facing there with his gun up (play_first_person.rs
  `step_out`). The third person's exit faces the body out and looks back at the vehicle, to have it in the picture: from the eyes that is the
  hull close up, and the gun swung past them for three frames.
* **The look stays with the body that had it** (play_vehicles.rs `Session::same_body`): one that got out, was thrown out, or lost the vehicle
  from round it. A new body in its place faces as its start point has it: in squad deathmatch's next round, after a restarted mission, on
  another map. The ride is gone by then, or, in a new round on a map with choppers and no hummer, ends in the round's first frame because the
  body is another.
* **While the player's orders are blocked** (play_script.rs `blocks_orders`: under a squad deathmatch's round-end banner and the score board) the
  view stays where it was, as on foot, from every seat, and nothing turns it or fires. The driver's and the pilot's look isn't read and doesn't
  go back to the front meanwhile; the riders who shoot keep the view of their aim, turning with the hummer, and its crosshair
  (play_vehicle_gunners.rs `own_view`, `Player::fp_seat`). A front passenger who was leaning out sits back in, as whenever it lets go of its aim,
  and its view with it, within the seat's limits. In the third person those riders have the ride's chase view then, as #679 left it.
* **Suspended**, as on foot, while a cutscene's camera is the view, the test tools' free camera is on, or he is dead: a death in the seat goes to
  the follow camera on the body, as in the third person. The view is there again after them. A wreck, and a chopper shot down in the air, put
  him out on foot, and the view with him. The map editor's edit mode ends the ride, as it takes the squad out of the world: the vehicle has its
  own windows again two frames later.
* **The HUD** in the hummer is as it was. The driver and the pilot have no crosshair, as in the third person; the riders who shoot have theirs. The
  pilot has a HUD on the canopy's glass ([below](#vehicles-the-pilots-hud-1036)).
* **The third person's view is unchanged**, in a vehicle and on foot.

#### Where it runs

* `play_vehicle_eyes.rs`: where the eyes are, the limits, the horizon. `play_vehicle_camera.rs` `place_view` places the view of one who looks
  round, after the frame's drive, in the chase's place; play.rs `follow_camera` that of one who shoots, before the drive, and `place_view`
  carries it on with the vehicle, so that both see the interior where it is drawn.
* `play_first_person.rs`: `begin_seat` (whether the view is a seat's), `step_out`, `hides_body` and `headless::apply` (the head).
  `play_vehicle_gunners.rs`: `gunners_seat` (one who shoots from where it sits, whatever holds its orders), which the view asks, `gunner` (one who
  may now), which its controls and its trigger ask, and `own_view` (whether the picture is its own).
  `play_vehicle_seated.rs`: `eyes` and `neck` (the body's own).
* One system is new, `play_interior.rs` `look_out` (the windows), last in `CockpitUpdate`, which nothing else runs in: no other's order moves.

#### Test hooks

* `BF_SEAT_HORIZON=<slope>,<lean>,<s>`: how much of the vehicle's slope and of its lean the view takes (0 to 1), and how long it takes to follow a
  change of them, in both craft.
* `BF_FIRST_PERSON=1`, `BF_TEST_FIRST_PERSON=<s>[,<s>...]` (P) and `BF_FIRST_PERSON_OUT` ([first-person.md](first-person.md)) work in a seat;
  the last moves nothing in the third person. `BF_TEST_RSTICK` and `BF_TEST_MOUSE` look round; `BF_TEST_SWEEP` turns a gunner's aim, and
  `BF_TEST_AIM=1` holds its gun up, which has the front passenger lean out.
* `BF_CAMERA_LOG=1`: twenty times a second, `t=4.000 vehicle camera: fv_hummer_0 at [...], the eyes at [-0.471, 2.040, -0.580] in the vehicle, look
  +0.0 +0.0, the vehicle's slope and lean +3.10 -1.02, the view's +2.71 -0.44` (degrees, nose up and left side down); for a gunner how far
  round it aims and how far it is out of its window.
* `cargo test --bin bf_play -- --ignored every_body_sees_out_of_its_seat --nocapture`: every body that can sit in the cab's two seats and at the
  sticks, its eyes put where the view has them: how near the nearest part of the interior is as it looks round, and how much of the picture its
  own headless body covers in each of seven looks. It needs the game's data and takes about 20 s.

#### Verified

At 15 frames a second in captures (`BF_CAPTURE`), on sdm_e10 but where another map is named, with `BF_FIRST_PERSON=1`.

* **Every body** (the test above: 30 drivers, 30 front passengers, 32 pilots): nobody has anything of itself in the picture ahead. Looking 23
  degrees down it covers 2.4% at most, 69 degrees to a side 2.7%; at the limit, 100 degrees, 10.8% at the wheel and 10.6% in the front seat
  (Brutus's shoulder), 21% at the sticks (the Filthy Mutant's); looking at its lap up to 47%. The nearest thing of the interior is 0.19 m from
  the eyes in the cab and 0.35 in the cockpit; the near plane is 0.03 m off.
* **Hummer** (`BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_VEHICLE_ENTER=1.0 "BF_TEST_DRIVE=2.5,1,0;5.0,0.5,1;8,0,0"`), and
  the **chopper** (`BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2 "BF_TEST_PILOT=2.5,1,0,0;5.5,0,1,0;7.0,0,1,0.7;9.5,0,0.3,-1;12,0,0,0"`): the view is
  the seat's from the frame he gets in, with no frame between; the road, and the way ahead, are in it throughout. P off and on again
  (`BF_TEST_FIRST_PERSON`): the third person's view and back, each in its own frame. Looks to the limits (`BF_TEST_RSTICK`) by Brutus, a Seer
  Priest and the hunter lord in both craft: nothing cut open.
* **A hill** (a hard landing and a slope of 12.7 degrees, `BF_CAMERA_LOG`): a nod of the hummer's by 5.2 degrees moves the view by 1.5, a lean of
  9.5 by 3.6, and the slope is the view's within half a second. The two other horizons on the same drive are in `todo/pilot-hud/in-game/`.
* **Shots** (`--test`, three Shrike soldiers put down with `BF_TEST_NPC`, `BF_TEST_AIM_HOSTILE`): Hawk and Flint in the bed, Brutus out of the front
  window: the lock and the hits are where the crosshair is, through the scope too.
* **The guns in the bed**, the aim taken all the way round (`BF_TEST_SWEEP=3.0,6.0,120`), level and 30 degrees up and down
  (`BF_TEST_PAUSE=look:-130@2.8`, `look:130@2.8`), by Hawk and Flint in the test squad (`--test`) and Brutus in a match's (`BF_MATCH=5,3,0,0,1`; the
  test squad has him in front): Hawk's is in the picture throughout. Flint's rifle and Brutus's gun have the end of the barrel at its lower edge,
  Flint's at the least a twentieth of the height; 30 degrees down over the cab a few pixels are left of hers, and nothing of his from 6 to 38
  degrees left of the front. Nothing of the body is before the eyes but the hand and the arm on the gun, and nothing of its pack.
* **Orders blocked**, from every seat, looking to the side: `BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_MATCH=5,3,0,0,1
  BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0` with `BF_TEST_COMMAND=2.0:brutus:0.1` (the bed's left seat), `hawk` (its right one) or `tex` and
  `BF_TEST_SWEEP=2.8,3.3,-70` (the front one). Under the round-end banner (`BF_MATCH_ROUND=4`) and the score board (`BF_TEST_SCORE=4.0,1.5`) the three
  look on where they aimed, 90 degrees to the left or the right and 35 to the right, from the same place but for their breath, with the
  crosshair, and go on from there after the board. Before the fix the view went to the hummer's front, the crosshair went, and Brutus had himself
  across two thirds of the picture. The driver's and the pilot's look (`BF_TEST_RSTICK=3.2,1,0,0.5`) stays 61 degrees to the right under both, and
  goes back to the front after the board. A mouse pushed under the board isn't read, as on foot (`BF_TEST_PAUSE="look:60@3.4;look:200@4.5"`: the
  hook gives its push in the first frame after it). A campaign's scene begun from the bed (`BF_MAP=e10
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,104,92,0 BF_SCRIPT=e10_start_short,6 BF_TEST_COMMAND=4.0:hawk:0.1`) is the same to the pixel as before it.
* **Out again** (`BF_TEST_VEHICLE_LEAVE`): from the wheel, the sticks and the bed, and out of a wreck (`BF_TEST_VEHICLE_DAMAGE=3.0,500,10`): on foot in the
  next frame, looking the same way to the hundredth of a degree, the gun in its place from the first frame the body is drawn in. Shot down in
  the air: falling, on foot, in the next frame. Dead in the seat or of the fall: the follow camera on the body. Thrown out of the front
  passenger's seat of an overturned hummer (`BF_TEST_COMMAND=2.0:brutus:0.1 BF_TEST_VEHICLE_ROLL=3.0,90`): on foot in the next frame, no picture
  from outside between.
* **A ride dropped under him** while he looks to the side (`BF_TEST_RSTICK=3.2,1,0,0.8`), against the same begun on foot. The new body's view, in
  degrees, is the start point's own in each: +16.00 in squad deathmatch's next round (`BF_MATCH=5,3,0,0,1 BF_MATCH_ROUND=4`) from the hummer and
  from the chopper, and -88.00 on mp6, which has choppers and no hummer; +37.21 after RESTART MISSION
  (`"BF_TEST_PAUSE=esc@3.6;row:restart@4.2;a@4.6;a@5.2"`), -88.00 on mp6, and -11.80 from the campaign's e10, which starts again in e06; -42.99 on
  sdm_e34, gone to with `--test BF_TEST_LEVEL=4.2,sdm_e34`. Before the fix it was the seat's look, up to 137 degrees off. On sdm_e10 the pictures
  are the same to the pixel from the round's second frame on. On mp6 the first one, all but black under the fade (1.4 of 255 on average), is
  still the seat's, since the ride outlives the cut by a frame there (play_round_hummers.rs `reset` has no hummer to put back).
* **The map editor** opened from the wheel and from the front seat (`--test BF_TEST_EDIT=4.0,21.2,19.0,-17.1,9.6,-5`): from the frame its camera is in
  place the hummer and its windows are the same to the pixel as after a ride in the third person.
* **Other cameras**: m08_b's boss scene (`BF_SCRIPT=m08_b_boss_cam,2.5`) has its own camera from its first frame to its last, and the seat's
  view is back in the next; so with the test tools' free camera over a flight.
* **The windows** on sdm_e10, mp6, mp8 and m08_b.
* **Nothing else moves**: 1,712 pictures of twelve scenes against the build before it (d2d70b54), in the third person but where it says: the
  hummer driven, looked round from, hurt and left; Hawk in the bed and Brutus out of the window, shooting; the bed's aim swept round; a flight
  with the HUD and one without; a pilot shot down, who dies of it; a wreck; on foot with a fight, in the first person and in the third; a turret
  taken, in both. 0 differ but in the wreck's scene, where one pixel in each of up to three frames is up to 7 levels of 255 off. Those are the
  scene's own: two runs of the build before differ in the same ones, as they do in the hummer's death scene
  ([captures.md](../testtools/captures.md), "What still differs"). The fix for a ride dropped under him, against the build before it: 1,110
  pictures of eight scenes (the hummer driven, Hawk in the bed, a flight, the pilot's death, a fight on foot, and the three ways out), 0 differ.
* **`BF_SCHEDULE_DUMP`**, sorted (sdm_e34): all there is more is `CockpitUpdate`'s `look_out` and a sync point before it.
* **Loading and the frame time** (`BF_FRAME_TIME_LOG=1`, the two builds in turn, six runs each, while others built on the machine, so only what is
  far out would show): mp8 from the program's start to its first frame 6.4 s in the middle against 6.2. A frame, without VSync, the medians of
  frames 601 to 2,000: hovering in sdm_e10's chopper 6.5 ms in the third person against 7.3, and 6.9 from the pilot's seat; at the wheel on mp8
  7.7 against 7.4, and 7.7 from the driver's seat; single runs were between 4.2 and 15 ms.
* **Unit tests**: the eyes' place in their seat's room, the look's limits and its way back, the horizon's share of a slope and a lean, a bump felt
  and a turn followed at once, a gunner's aim going round with the vehicle and its view staying on it while its orders are blocked, a look that
  goes on with the body that had it and no other's.

#### Guessed, not done, found

* **Reloaded's own**, all of it. Fits by eye, each labelled in its comment: how far ahead of the neck the eyes are, the room each seat has for
  them, the limits, how much of the hummer's tilt the view takes and how soon, the clear glass.
* **The horizon** is the product owner's to settle ("What Reloaded does").
* **Not done** (other tickets'): a wheel and sticks that turn, gauges and screens that show something true; the getting in and out itself
  (#877); the two Shrike ships (#988, #989), whose bridge has a fixed view from eye height, and the Grav Rider (#971).
* **Known**: at the look's limit a big body's own shoulder takes up to a fifth of the picture. A bed rider who looks straight ahead sees the
  back of the cab, which is higher than a sitting body's eyes; it can't fire over it either, in either view.

### Vehicles: the pilot's HUD (#1036)

While the player flies a chopper he has the flight's HUD: how fast, how high, where to, how the craft stands to the horizon and what is left of
its hull. There are two, one from the cockpit and one from behind the craft, and P changes them with the view. At the controls of the Atlas
(#983) and the Phoenix (#982) he has the cockpit's on their windscreen, and none from behind them. The hummer's HUD, the HUD on foot and the
turret's are as they were.

#### What the real game does

Nothing of it: nobody flies in it and it has no vehicle's HUD. **Reloaded's own**, all of it. What each HUD shows and where is the product
owner's choice of two drafts (2026-12-26: 1A for the cockpit, 2A for the third person), and so is that they look like Brute Force's own HUD.

#### What Reloaded does

* **From the cockpit** (the first-person view, [above](#vehicles-the-view-from-the-seats-1002)): light on the canopy's glass, in the green the cockpit's
  sight has on the screen. The speed's scale at the left (km/h) and the height's at the right (metres from the lowest foot to the ground under
  it), each with its reading in a box; the heading along the top; at the foot the hull, a hundred when whole, and HOVER ASSIST while the craft
  keeps itself where it is (in the air with neither the climb nor the way forward pushed).
  * **The horizon lines.** The long one lies on the world's horizon, the others are 5 degrees apart, dashed under it, their ends turned toward it.
  * **On the glass** means fixed to the craft and as if far ahead, as a real one is focused: it goes off to the side as he looks round. It ends at
    the bars round the canopy's front pane, which come before it then (`front_pane`: the lines the bars' edges are on as his eyes have them).
  * **Against a bright sky** each line and letter has a narrow dark rim, as the game's texts have a dark edge, and the glass behind it is dimmed a
    little; over a dark map a soft glow round it is what one sees.
* **From behind the craft** (the third person): two tall arcs beside it, the speed's (full at the top speed, 104 km/h) and the height's (full at
  100 m), each with its number on a plate; the heading in a frame along the top, its number under it; the hull in the top left corner; the
  radar and "to get out", "to climb" and "to descend" as before. The arcs stand a little further out and higher than in the draft, where they
  were over the wing tips of a parked chopper.
* **Made to look like the game's** (`TINTS`, play_hud_shapes.rs). The arcs and the heading are the game's bar frame (h_17f34cbe) in shape, with
  its end pieces, its cut corner, and its layers from the edge in: a line, a lit one, a dark one, the glass, the channel's lip. The arcs' fill is
  the stamina bar's, row by row, as wide as that is, and the hull's the health bar's. The numbers' plates are the weapon panel's glass, the numbers orange as its count is, the
  rest pale blue. The letters are the game's body font in both. In the cockpit the boxes have that frame's cut corners and its fine line inside
  the edge.
* **Sharp at any size.** None of it is a picture: a shader draws each piece from a list of shapes at the size of the screen, with edges a pixel
  wide. The letters are made at run time from the player's own font atlas, as distances from their edges, so they stay sharp four times as
  large. Nothing of the game's is in the repository.
* **The numbers** roll to the next one as a counter's do; one that changes faster than six a second shows a whole number each tenth of a second, so that it can
  be read, and one that stands still settles on a whole number. Scales, arcs and marks move without steps.
* **The hull** from behind is a bar with the craft's name in the top left corner, where the body's bars are on foot, in the heading's frame and with the
  health bar's red. It goes by the rules the ride's HUD's bar had ([Vehicles 10](#vehicles-10-fly-the-chopper-562)), which are the game's own bar's: at a
  hit its fill flashes white, and at a quarter its frame blinks red. On the glass its line does the same.
* **What gives way.** The weapon panel fades out as the pilot's HUD fades in: the gun is put away, and that corner is the craft's in the draft. In the cockpit
  the radar goes too, as the draft has none there, and the row of buttons is there only on
  the ground, since he can't get out in the air and it would lie over the sight. All of it is back in the frame the ride ends in, and while the Squad
  Command menu is up.
* **His own bars** stay, since he can be hit in his seat ([below](#vehicles-whoever-is-at-the-controls-can-be-hurt)): 36 units further down than on foot (`BARS_DOWN`), under the craft's hull
  and heading, which have that corner, and in the cockpit under the heading on the glass. Until 2027-01-01 they were out of the picture.
* **It comes and goes with the ride's HUD**: fades in over a second, is hidden under the Squad Command menu, in the map editor and under the
  OPTIONS over the paused game, goes in the frame the ride ends in or its pilot dies in, and isn't made with the HUD off. A cutscene's letterbox takes it out as it does the
  rest of the HUD.
* **North** is the world's -z: the game has no compass, so that is our own choice.
* **On a large ship's windscreen**, while her pilot sees with his own eyes ([ship-seats.md](ship-seats.md#the-view-with-his-own-eyes-1002)): the same light
  with the same readings, scales and horizon lines, set closer together (`windscreen`): whatever his height, he sees 20 degrees from the sill to the top
  in the Atlas and 30 in the Phoenix, and on the canopy the HUD takes up 39. What is different there, all of it Reloaded's own:
  * **The heading is along the foot**, so that the top is the horizon's: the pilots see 11 degrees over straight ahead, and with the heading up there the
    horizon would be gone as soon as her nose dips. HOVER ASSIST is over the height's scale.
  * **No hull**: the ships have no hit points yet.
  * **From behind her** there is nothing of it. The throttle and the keys are in the picture in both views, under the heading in this one, and so is a
    message of the HUD's ("No room to get up."), which would lie over that otherwise (`MESSAGE_UNDER_GLASS`).
  * The body's weapon panel and the radar give way to it as in the chopper's cockpit, and it comes and goes by the same rules. The body's bars stay: her
    pilot can be hit ([ship-seats.md](ship-seats.md#the-rules)), and all there is on her windscreen is under them. In the Phoenix it ends at the posts
    beside the front pane as he looks round (`posts`).

**Not shown, as nothing is behind it yet**:

| In the drafts | Why not | What it needs |
|---|---|---|
| Where the guns point, their heat, where to aim at a moving target, where the player is looking | the chopper has no guns | the guns (#820). A piece of the HUD is a list of shapes (`Drawing`), so they are a circle, an arc and a diamond more |
| LOCKING, LOCKED, INCOMING | no missile takes a craft for its target: a missile's targets are characters and mines. Since 2027-01-01 one may be after the pilot in his seat, and nothing tells him | a missile that takes a craft for its target, and a word of any that is after who flies it (play_missile.rs `Missile::target`) |
| Brackets round a target, with its name, distance and health | nobody aboard has a target: the lock is the crosshair's (play_reticle.rs), which the pilot hasn't, and it knows characters and level objects, not a craft as one | the guns' line of aim (#820) as the lock's ray, and the lock keeping a craft with its hit points; its name and distance are there to read |

#### Where it runs

* `play_flight_hud.rs`: both HUDs, one system (`update`) in the ride's schedule (`VehicleUpdate`) after the ride's own HUD, under whose root its five
  nodes hang. `play_hud_shapes.rs` and `hud_shapes.wgsl`: the shapes, each with the box it is in, the letters, the material.
* `PiecesUpdate`, a schedule of its own after `PostUpdate`, has the two systems bevy makes for every kind of asset. bevy puts them in `PreUpdate` and
  `PostUpdate`, where one system more moves others that have nothing to do with it (play_hud_shapes.rs `plugin`).
* `play_flight_hud.rs` `on_a_windscreen`: a large ship's, in the ships' schedule (`ShipsUpdate`) once the picture is from her pilot's eyes
  (play_ship_seats.rs `view`), under a root of its own. `play_ship_flight.rs` `Pilot::reading` has what her instruments read. What her pilots look out
  through is the library's (`phoenix::cockpit::window`, `troop_ship::WINDOW`), from wherever their eyes may be (`ship_rooms::seats::EYES`).
* `play_chopper.rs` `Fleet::reading`: what the instruments read, straight from the flight. `play_vehicle_hud.rs`: the hull's rules
  (`RideHud::hull`), the bottom row in the cockpit (`step_row`). `play_hud_fade.rs` `HudFade::aside`: what gives way. `play_cockpit.rs` `bars`: the canopy's.
* A piece is written, and so sent to the renderer, only in a frame it changes in: not in a paused game, nor for a craft at rest.
* The letters take 60 to 220 ms to make, on a thread of their own begun with a map that has a chopper (`Letters::begin`).

#### Test hooks

* `BF_VEHICLE_LOG=1`: twice a second what it shows, beside the flight's own line: `t 8.53: flight HUD on the glass: 43.6 km/h, 19.0 m over the ground, heading 47.2,
  nose -8.1, bank +6.3, hull 100, hover assist` ("round the craft" from behind; ", red" while the hull's blink is).
* The flight's and the view's hooks: `BF_TEST_VEHICLE_ENTER=<s>,fv_chopper_<n>`, `BF_TEST_PILOT`, `BF_TEST_FIRST_PERSON` (P). To hurt a chopper `BF_TEST_HIT=<s>[,<s>...]` with
  `BF_TEST_HIT_NEAR=<x>,<z>` (50 of its 400 hit points a hit; `BF_TEST_VEHICLE_DAMAGE` hurts hummers only).

#### Verified

At 15 frames a second in captures (`BF_CAPTURE`), from behind the craft and from the cockpit (`BF_FIRST_PERSON=1`): `BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2
"BF_TEST_PILOT=2.5,1,0,0;5.5,0,1,0;7.0,0,1,0.7;9.5,0,0.3,-1;12,0,0,0"` on sdm_e10, by day (`--test BF_EDITOR_LIGHTING=0.2,day
"BF_EDITOR_FOG=0.2,colour,0.62,0.72,0.82;0.25,start,60;0.3,end,600"`), and the same flight from `fv_chopper_0` on mp6, a dark map. Frame 72 is level, frame 128
banked at speed.

* **What it says is the flight's.** Through eight flights each line of the HUD's in the log agrees with the flight's own line of the same time: speed,
  height and nose to the last figure, heading and bank to 0.2 degrees; HOVER ASSIST is in it when nothing is pushed and never else.
* **The horizon.** By the camera's log (`BF_CAMERA_LOG=1`) the long line is on the world's horizon to within half a pixel, all along it, on both maps, with the
  nose up to 14.8 degrees down and the craft leaning up to 10.1 (frames 72 to 136).
* **It can be read** on both maps, against the brightest sky there is by day (nose up, frame 240) and against e10's pale shaft of light.
* **Sizes** (`BF_WINDOW_SIZE`): 1280x720, 1440x1080 (4:3), 2560x1080 (21:9), 2560x1440 and 3840x2160, both HUDs: sharp in each, and nothing over anything
  else.
* **Beside the game's own HUD** at full size, in one picture: `todo/pilot-hud/in-game/`.
* **Its motion**, frame by frame at 1080 lines: scales, strip, arcs and lines slide without a jump, a fast number stands for two frames.
* **P** in the air (`BF_TEST_FIRST_PERSON`): the view and the HUD change in the same frame, there and back. Looking round (`BF_TEST_RSTICK`), the light goes
  behind the canopy's bars.
* **Hits** (`BF_TEST_HIT` seven times, a chopper that hovers over its pad): 100, 88, 75, 63, 50, 38, 25, 13; at each the fill flashes white and is itself again in
  2 s; from a quarter on it is red for a second and not for the next. The same in both.
* **It goes** in the frame the ride ends in, shot down in the air or killed at the sticks, and the body's bars, its weapon panel and the radar are whole in that
  frame. Under the Squad Command menu and in the map editor it is gone and they are there; it stays under the pause menu's list, as the ride's HUD does,
  and is hidden under its OPTIONS (while the game stands no piece is written more than twice, and the 170 pictures are those of a build that writes
  them all in every frame). With the HUD off there is nothing of it. A cutscene in flight (`BF_MAP=e10 BF_SCRIPT=e10_start_short,8`): no HUD at all from the first
  frame with its bars on (121), and as they go it fades back with the rest of the HUD (209 to 212), in both, in the frames the ride's HUD did before.
* **On the large ships' windscreens** by Hawk, Tex and Brutus over sdm_e40 (`BF_START=6 BF_TEST_SHIP_SIT=0@1.5` with `BF_PHOENIX=-8,148,180` or
  `BF_TROOP_SHIP=-8,148,180`, `"BF_TEST_PILOT=3,1,0,0;6,0.1,0.8,0;9,0,0.8,0.5;12,0,0.3,0;14,0,0,0;15,-0.5,0,0"`): through take-off, turn and landing all
  of it is on the glass, the horizon's line leans and rises as the horizon does, and the height is 0 as she stands. P in the air changes view and HUD in
  the same frame. With V held it goes off to the side with the glass and ends at the Phoenix's post. It goes in the frame in which he leaves the
  controls, hands her on to another or dies, and the bars, the gun and the radar are back in that one; once he has the controls again it fades in. Unit tests:
  every piece is where he sees out, wherever his eyes may be, and clear of the others (`the_windscreens_have_room`), and where that is on the ships as they
  are drawn (`the_pilots_see_out`, `the_pilot_sees_out` in the library). The same flight again by Hawk, Flint, Tex and Brutus with the Phoenix's taller
  windows, at 1920x1080: all of it in the middle of the glass, over the keys and the consoles.
* **Nothing else moves.** The twelve scenes of [the seats' check](#vehicles-the-view-from-the-seats-1002) against the build before both tickets (d2d70b54), 1,712
  pictures: 0 differ in ten. The flight's differ from the frame he gets in to the one he gets out in, and only where the HUD's pieces are or were; the
  wreck's by one pixel in three of its pictures, the same ones the old build's own runs differ in. Eleven more, 1,410 pictures, for see-through things of
  several materials and for the rest of the UI: the tutorial's opening, shots, grenades with their red tint, power-up shells, Hawk's stealth with one, the
  Breath of Vengar, gas, the hummer into a pond, a scope, the pause menu, Squad Command: 0 differ.
* **`BF_SCHEDULE_DUMP`**, grouped by schedule (sdm_e34): every other system in its old place; more are `VehicleUpdate`'s `flight_hud::update` and `PiecesUpdate`. The
  renderer has schedules of its own, which the hook doesn't list: there bevy adds six systems for a material of the UI's, and some of those for the
  other materials change places. Only see-through things at the very same distance could show that, and the eleven scenes show none.
* **Loading and the frame time** (`BF_FRAME_TIME_LOG=1`): sdm_e10 from the program's start to its first frame, the two builds in turn, six runs each: 4.66 s in the
  middle against 4.63. A frame hovering in its chopper without VSync (the medians of frames 601 to 2,000), the two builds side by side at the same time, so that
  whatever else runs on the machine is in both, six pairs: from behind the craft 0.04 ms more than the build before both tickets at 1280x720, of 5.7, and none more at
  3840x2160; from the cockpit 0.09 ms more than #1002's build, of 5.2, and at 3840x2160 0.14 (four pairs). There it was 2.5 ms until the shader passed over the shapes a
  point is nowhere near (`Shape::round`).
* **Unit tests**: the horizon's line on the world's horizon however the craft is turned and wherever he looks; every piece inside the front pane from every
  body's eyes (with the player's files); no two pieces over each other nor over the radar, the bottom row or the hull's bar, at 4:3, 16:9, 16:10 and
  21:9; the figures' roll and their stops; the same flight the same picture; the letters' distances against a slow, exact count; the shader's room the
  same as the code's; the pieces' own schedule.

#### Guessed, not done, found

* **Reloaded's own**, all of it. What is shown and where is the product owner's choice; the sizes, the places and the fades are fits by eye to the
  drafts and to the game's own pieces, each labelled in its comment.
* **Not done**: what the table above has; a HUD from behind the large ships; one on the bridges of the Shrikes (#974, #975), where nobody sees from his own
  eyes as he flies.
* **Found**: `BF_TEST_VEHICLE_DAMAGE` takes hummers only, so a chopper is hurt by `BF_TEST_HIT` with `BF_TEST_HIT_NEAR`.

### Vehicles: climbing in and out of the chopper, and the transport's doors and ladder (#985, #973)

The body now gets in and out of the chopper and the transport by the design's own moves (`todo/chopper-interior/anim/`,
`todo/973-transport-interior/anim/`: `rig.py` and `moves.py`, ported in play_chopper_move.rs), played on the squad's skeleton in the
vehicle's frame, with the game's own countdown ring (`play_special_use.rs` `ring_hud`: h_05626ad2 with the fill h_079bdeb6, and the
word "climb") over the whole move at the HUD's place (play_chopper_board.rs). **Reloaded's own**: the real game has no walk in or out.

* **The attack chopper.** A parked, empty chopper starts with its left door up, its ladder down and the seat turned
  toward the door. At the foot of the ladder (within 1.6 m across and 0.7 m vertically), the use ring sits on the
  middle tread. The HUD says "Hold [X] to fly the chopper." Hold E on the keyboard or X on the pad for 0.3 s.
  Walking past or standing at the ladder does not start the climb. The normal vehicle tracker in play_usables.rs
  takes the hold, and play_vehicles.rs passes the completed hold to `ladder_ride`.
  The order follows the supplied attack-chopper.mp4. Reloaded keeps the short climb and seat moves. Each mechanism
  takes about a second, estimated from the ladder at 7.8 to 8.8 s and the door at 10 to 11 s. The seven rigid treads stack
  at one sixth of their extended spacing (a visual estimate). The rails telescope as they move.
  On entry (`chop_in`, 5.9 s), the body eases to the foot over 0.8 s, climbs, sits and swings to the controls.
  The ladder retracts, then the door shuts before flight control starts. On exit (E when landed, `chop_out`, 5.6 s),
  the door opens first, the ladder extends, then the pilot turns, stands and descends. The door and ladder stay open.
  The animation controls the body throughout, outside on-foot collision. Over the last 0.8 s the body eases
  from the foot of the steps back to ground clear of the hull (`chopper_rest`: along the chopper's -x from the foot up to `REST_REACH` 2.5 m, level
  with the foot's ground, a standing body fits (`Arena::clear`) and can walk on out (`REST_OPEN` 0.6 m, `Arena::move_body`: not the closed pocket
  between the skid and the gear)), 1.15 m back on the flat map; it is let go there (`testtools::teleport`: the body set down at (15.60, -1.05,
  -2.20) facing the hull, camera yaw -90.0, the next frame's push-out moving it 4 cm) and the view blends back to the body as it would to a door.
  The design's foot is inside the hull's collision (its wing and gear): a body let go there was thrown 1.17 m in one frame by the collision's
  push-out. Where no such ground is found, the wait holds the foot and the body is let go at the ride's exit spot (`exit`). A chopper hanging clear of
  the ground (#824) keeps its hold prompt and goes in at once. **Cut to the climbs and the seat**: the design's walks to and from the steps,
  through the aisle and out of the door are left out (`Walk` and `Hold` gone from play_chopper_move.rs).
* **The transport's passenger doors** are the game model's own panels: the triangles in the boxes the design cut (30 on the left, 35 on
  the right of the model's parts) are cut out of the hull's parts and hung on nodes of their own, and both
  are **open at the start**: they slide 2.5 m along the hull to the tail. Walking up to a door offers "Hold [X] to close the door." ("to
  open the door." when shut); the 0.3 s hold toggles it and the panel slides shut or open in 0.8 s. A panel's, a console's or a lying
  gun's prompt goes first: the door's is offered after them, in a schedule of its own (play_weapon_pickups.rs `UseOffers`; why it has one is in
  [../testtools/captures.md](../testtools/captures.md)).
* **The transport's ladder**: a ladder of our own at the design's place (rails x +-0.24, rungs every 0.3 m from the cabin floor up to the
  cockpit floor) and the four cabin chairs at the design's places are drawn inside. The doorways are **open to walk through**: a placed
  transport's collision leaves out its model's two sliding-door collision shells (`TRANSPORT_DOOR_SHELLS`: h_0d586bb8 left, h_1697ad1d
  right, 44 triangles each, 878 of 966 left), which lay across the open doorways while the hull's own collision has them open and the
  cabin walkable inside. A body walks in through either door and to the ladder's foot. Standing at the ladder in the cabin (`LADDER_REACH`
  1.8 m and `LADDER_ZONE_Z`: behind the doorway's middle, so the door's own hold keeps its place at the doorway; no door has to be open),
  the transport's usable offers "Hold [X] to climb." Its 0.3 s hold starts `trans_in` (5.40 s: 4 s up the ladder, onto the pilot's seat
  at the controls) with the ring over it; the transport is flown only after it. **E landed** plays `trans_out` (5.20 s: the seat back
  and turned, up from it, down the ladder); the climb ends at the ladder's foot in the cabin, so the body is set down on the ground just
  outside the left door as a standing start (`testtools::teleport`: put down by its position alone, its last ground position still the
  animated frame's in the cabin, the hull's collision moved it back there the same frame), facing away from the hull; a shut left door
  opens for the exit. That spot holds only where the ground there is level with the hull's bottom and has room for a body
  (`Arena::clear`); where a map has a rock or a wall there, the body is set down at the ride's own exit spot (`exit_among`'s, the
  driver's side). The camera heading is the nearest to the body's facing with its whole boom clear of the hull
  (`clear_follow_yaw`: straight behind the body is into the transport's collision, which the follow camera's wall test meets from within,
  a 0.4 m close-up). At body 116.7 degrees the heading is -163.3 and the boom the full 4.2 m, the body on the ground at (1.30, -1.05,
  -1.00).
* **The transport's cabin chairs** (#973) carry the squad's passengers: when the climb in ends (the player is at the transport's
  controls), the squad's own mates near its hull board them (`board_chairs`: FOLLOW or WINGMAN, alive, free and in reach of the hull as
  for a hummer's riders, nearest first, up to its four chairs; a mate left out is logged and why). Each is set on its chair at once (its
  hips `CHAIR_HIPS` over the cabin floor, its feet on it, facing the cabin's middle: `Seat::Chair`, play_vehicle_ai.rs `seat_local`),
  drawn sitting by play_vehicle_seated.rs's chair pose (play_vehicle_cab_pose.rs `Chair::of`), and kept on its chair where the
  transport is while the player flies it (`chair_seats`, in `CockpitUpdate` after the flight); they sit still and don't fire (a cabin
  chair is no gunner's seat: their guns stay down). They get out at its driver-side exit spots with the player when the ride ends
  (`all_out`, as a hummer's riders), or before it through vehicle_riders.rs `out_of_turn` on the reasons a hummer's rider gets out
  for, bar the car's: dead, taken out of the world, taken by a script's hold or walk, or (not the player) ordered to Move To.
  **Reloaded's own** (the real game's transport is the level's animated model); the pose is the sitters' common one, the chairs'
  places the design's (chopint.py). Checked with
  `BF_TEST_FULL_SQUAD=1` (three mates on the chairs, seen through the open left door in flight with `BF_TEST_FREECAM`),
  `BF_TEST_PILOT=12.0,1,1,0;13.0,0,1,0`, and for the ways out before the ride's end `BF_TEST_ORDER="flint,move,20,-20@11.5"` (flint out
  at 11.51 at the driver's side, on to (20, -20)) and dead sitters at 10.63 (`BF_TEST_SQUAD_HP="flint,1/90,0.4;hawk,1/65,0.4"` with
  `BF_TEST_EFFECT="10.6,h_ece33110,4,0"`: the pound hurts the cabin's sitters in place, flint and hawk out `dead` at (-2.64, -1.05,
  1.54) and (-2.64, -1.05, 2.74); its 1 s also wrecks the 40 HP transport at 11.40).
* **Not done** (the rest of #973): the furnished interior of the transport (the walls, floor, cockpit and hatch of play_interior.rs). While
  the body is inside the transport the follow camera has no cabin to sit in yet (no interior) and presses close to it, in `trans_in` and
  `trans_out` alike; after `trans_out` it is outside the hull with its whole boom clear. A shut door's panel is drawn only: the doorway
  has no collision while the panel is shut either, so a body can walk through a shut door.
* **Hooks**: `BF_BOARD_LOG=1` logs each move's start and end, the door cut, each door's toggle, who boards the transport's cabin chairs and
  who stays out and why, and the body set down after `chop_out` and `trans_out` with its camera yaw. Run on the flat test map
  (`BF_TEST_PLACE=1.0,Attack chopper,4,0` with `BF_TEST_GOTO` walking at the steps and `BF_TEST_VEHICLE_LEAVE`; the transport with
  `BF_TEST_USE`), with captures of the climb, the seat, the doors sliding and the get-out. These captures predate the
  attack chopper's hold. To repeat the approach now, hold use at the steps with `BF_TEST_USE`. Unit tests cover the
  turned ladder's reach and ring, the climb durations, the order of the door and ladder, and the folded tread spacing.

### Vehicles: whoever is at the controls can be hurt

**The product owner's decision of 2027-01-01, and Reloaded's own throughout: in the original nobody drives and nobody flies.** Everyone in a vehicle follows
one rule: whoever is hit takes the damage, whether he drives, flies, shoots or rides. Until then nothing hurt the hummer's driver
([#649](#the-driver-is-safe-inside-649)) or the pilot of either chopper, and everything hurt those who rode with them. Whoever flies a large ship follows the rule too
([ship-seats.md](ship-seats.md#the-rules)).

#### What Reloaded does

* **He is met in his seat** (play_vehicles.rs `met`). His body stays parked, beside the hummer or where he got into the chopper: there the squad follows it, and the radar,
  the floors and the triggers have it. What hits him or is after him finds him in the seat: his hips at the seat's, the parts of his body where they are
  drawn, as with a passenger. It takes off him what it takes off a passenger, by the same factors. No number in it is new.
* **What reaches him there** is what reaches those who ride with him, and the hull and the glass stop for him what they stop for them:

| | At the controls |
|---|---|
| The AI's shots at a hummer's driver | pass the hummer, which is open, and hit him, as those at a rider do (#561). They met the hull until then, and took the hummer's hit points |
| The AI's shots at a chopper's pilot | there are none: the AI doesn't see who is in a chopper |
| Any other shot or bolt | meets the hull where that is in the way, else him |
| A missile | goes off on the hull where that is in the way, and its blast reaches him as far as it sees a part of him |
| A turret | may pick him where it has a clear line to him, which a closed hull seldom leaves it, and aims ahead of him by the speed of his seat |
| Grenades, gas, the areas of effects (a burst barrel's cloud), blades, Vengar's charge, Rollers, Sentries; the Breath of Vengar, which heals too | go by his seat |
| A liquid that burns people | burns him once the hummer is deep enough in it to reach him in his seat |
| A damage plate, a damage sphere | have him where he sits; every other trigger has him where he is parked |

* **What the vehicle itself does still spares him**, as driving into a wall or landing hard was never to kill. A crash costs the hummer's hit points alone, running somebody
  over costs nobody in it anything, and a hard landing hurts nobody. The blast of his own hummer's wreck leaves the driver alone, and not his passengers (#649, #561);
  a chopper's break leaves its pilot alone. And where the floor goes from under his parked body, it is not he who falls.
* **Dead at the controls** (`died`): a hummer rolls out as any does that is left, and everyone gets out. The player's body is set down at a door, where it falls, as with
  one dead in a passenger's seat; an AI driver's falls where it is parked, beside the hummer. In a chopper on the ground the dead pilot comes out at its side, whoever he is.
  In the air a chopper has nobody at its controls now: it goes on as it flew and falls, and once it is down everyone gets out there, the dead pilot too, and not where he got
  in. Shot to pieces on the way, they are thrown out under it as before. So with the AI at the wheel or the sticks that the player has handed over from, whose death ended
  nothing until then.
* **The shot that kills somebody in a seat** throws his body about where it is set down, on the side that it hit (`shoves_along`), a passenger's too: until then it pushed
  at the seat, 2 or 3 m from where the body was by then, and turned it about like a lever that long. A pilot who goes down with his chopper lies still by then.
* **Control passes on** as after any death: 4 s later the player is the next of his squad. A chopper falls 60 m, its ceiling over open ground, in about 3.5 s, so as a rule the
  ride is over by then. Where it isn't (over trees it may be higher up), it ends for a character on foot, and goes on for one who sits in a cabin chair of the falling transport.
* **On the screen**: the hummer's driver has had his bars all along, and a chopper's pilot has his again ([the pilot's HUD](#vehicles-the-pilots-hud-1036), "His own bars"). As he dies in the air
  the ride's HUD and the pilot's go, and a view from his eyes changes to the one from behind the chopper.

**Why they all stay in a chopper that falls**: put out in the air when its pilot dies, they would fall to their deaths one by one. Nobody takes the controls over from a chair: the transport's are up
its ladder.

#### Where it runs

* `play_vehicles.rs` `met`, which play_vehicle_riders.rs `at_controls` tells where the seat is each frame after the drive or the flight (`sat`), and `play_missile.rs` `met_root`, the same for what
  measures to a body's root node. Whatever deals a hit asks one of the two, and so does whatever looks for somebody to hit; for everyone who isn't at a vehicle's controls both are where he is. `died` and
  `control`: the ride's end. `play_vehicle_ai.rs` `shot_passes`: the driver's shots past the hull.
* It adds no system.

#### Test hooks

None of its own. `BF_TEST_HURT=<who>,<amount>,<s>` ([chatter.md](../chatter.md)) hurts or kills one in his seat, and `BF_TEST_NPC=<s>,<type>,enemy,fight,<x>,<z>` puts down an enemy that shoots at the driver.
`BF_COMBAT_LOG=1` has each hit, `BF_VEHICLE_LOG=1` whom the AI sees in which seat and why a ride ends.

#### Verified

In captures at 15 frames a second with `BF_COMBAT_LOG=1 BF_VEHICLE_LOG=1`. "Before" is the build without the rule.

* **An enemy shoots at the driver** on sdm_e10 (`BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_GOTO=14,-26,14,-26 BF_TEST_GO_AT=100
  BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_NPC="0.5,brutus,enemy,fight,18,-9"`, with `-- --test`). Before, 33 shots took the hummer from 100 hit points to 48.9 and him nothing. Now 18
  take him from 115 to 0 in 17 s, 3 to 7 at a time, and the hummer nothing; he comes out dead at his door, and the ride is over.
* **Not on a map made on the flat floor** (`BF_MAP=flat BF_TEST_GOTO=5.6,0,5.6,0 BF_TEST_PLACE=0.5,hummer,8,0 BF_TEST_VEHICLE_ENTER=2,vehicle:0 BF_TEST_NPC=3,brutus,enemy,fight,8,14`,
  with `-- --test`): there the hull hides him still, and the enemy never fires at him ([ship-seats.md](ship-seats.md#guessed-not-done-found)).
* **The driver killed** on the way with three mates aboard (`BF_TEST_HURT=tex,2000,8`), and an AI driver, who was left at the wheel for a rider (`BF_TEST_COMMAND=7.5:brutus`): the
  hummer rolls out, and everyone gets out.
* **A pilot killed**. The attack chopper's (`BF_MAP=sdm_e10 BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_2 BF_TEST_PILOT="2.5,1,0,0;6.5,0,0.5,0" BF_TEST_HURT=tex,2000,8`): it falls, and his
  body comes out where it lands. On the ground he comes out at its side. The transport's with three mates in its chairs (`BF_MAP=flat BF_TEST_PLACE="0.5,transport chopper,5,0"
  BF_TEST_WARP=2,tex,5,-2.9,0,0.5 BF_TEST_USE=3,0.6 BF_TEST_PILOT="12,1,0,0;15,0,0.4,0" BF_TEST_HURT=tex,2000,19`), as the player and as the AI he is once the player is a passenger
  (`BF_TEST_COMMAND=17:brutus`): it falls, and they all get out where it comes down.
* **What spares him still**: a hummer destroyed with riders aboard (`BF_TEST_VEHICLE_DAMAGE=5,500,10`) takes nothing from him and 12 to 15 from each of them, and a chopper set down hard
  nothing from anybody, both as before.
* **Fire and a pound beside the hummer** (`BF_TEST_EFFECT="5,h_1a256542,8,2.2;8,h_ece33110,10.5,0"`): the riders lose what they lost before, and he 33 of his 115.
* **In sludge** 1.0 m deep he dies 4.7 s after he got in. The ride ends there, and the sludge kills the three who get out into it; before, it killed one of them, after 7 s, and the ride
  went on. In 1.9 m all four are dead after 2.8 s; before, the three riders after 2.7 to 3.4 s.
* **The rest of the game**: of the fifteen scenes of [ship-seats.md](ship-seats.md#verified) the hummer's, on foot and in the Shrikes are the same to the pixel, and the choppers' but for the
  strip with the pilot's own bars.
* **Unit tests**: `whoever_is_at_the_controls_is_met_in_his_seat`, `everyone_in_a_vehicle_is_hit_alike` (the driver, each rider, either chopper's pilot and the transport's chairs, hit from both
  sides and from behind, lose the same) and `a_death_at_the_controls_ends_the_ride_once_it_is_down` in play_vehicles.rs, `whoever_is_drawn_in_a_seat_is_hit_there` in play_vehicle_seated.rs,
  `a_shot_at_someone_in_it_passes_the_hummer` in play_vehicle_ai.rs, `a_damage_sphere_finds_a_pilot_in_his_seat` in play_triggers.rs and `the_pieces_keep_clear_of_each_other` in
  play_flight_hud.rs.

#### Guessed, not done, found

* **Reloaded's own**, all of it, and the product owner's to change: what spares him still, and that a chopper takes everyone down with it.
* **Not done**: an AI on foot that sees and shoots at who is in a chopper (#562's "Not done"); the rest of what liquids do to those aboard (#713); a warning of a missile that is after the pilot.
* **Found**, by reading and as before: how loud a blast is goes by the player's parked body, so a chopper's pilot hears one as from where he took off (play_missile.rs, play_grenade.rs, play_bio.rs).

## Large aircraft

The Atlas, Phoenix, Shrike Dropship and Shrike Ship-X use the chopper controls in play_ship_flight.rs (#975, #982, #974).
The pilot holds E (X on the controller) for 0.3 s. At the Atlas it is the centre seat under the windscreen. At the Phoenix
it is the left pilot seat. A Shrike aircraft has a teal boarding pad on the ground. Hold use there to reach its pilot
station, release, then hold again to fly. A tap at the station returns to the pad. The stations are small consoles at
the bridge coordinates from #988 and #989. Full walkable Shrike interiors are separate work. A panel's, a console's or a
lying gun's prompt goes first, as at a transport's doors (play_weapon_pickups.rs `UseOffers`), but for a gun's in an Atlas or a
Phoenix that falls with nobody at her controls ([ship-seats.md](ship-seats.md#the-rules), "Harm").

See [Rifle aim and Classic flight](#rifle-aim-and-classic-flight-1006) for the two layouts.
Press E or X to leave the controls. In the Atlas and the Phoenix the pilot sits in his chair, and gets up beside it.
Their other seats can be sat in too, and each has the first-person view: [ship-seats.md](ship-seats.md). The pilot can be
hit in his, and the player can take the controls from one of his squad who was left at them.
A Shrike pilot returns to the boarding pad. The editor keeps the original placements. Campaign scenery ships stay scripted.

### Leaving the controls in flight (#1006)

In either layout an aircraft with nobody at the controls keeps its world velocity. A hover turns into a vertical drop. A climb
continues to its apex, and forward or sideways motion carries through the fall. Gravity is 9.81 m/s squared,
Reloaded's choice to match its shells. No throttle or hover assist remains. A Shrike loses its powered 3 m
clearance too. Merely visiting the bridge of a parked Shrike does not release it. Taking control again during
a fall inherits the velocity. Collision and gear state still apply. This adds no impact damage.

Checked with bf_play --test on flat at 15 fps for 165 frames, BF_VEHICLE_LOG=1 and the crew-seat hooks below.
Use BF_TEST_USE=2,0.6, BF_TEST_PILOT=3,1,0,0;4,1,1,0 and BF_TEST_VB=6,6. For either Shrike place it
at (60,25,0) with yaw zero, BF_TEST_GOTO=60,0,60,1,0, BF_TEST_GO_AT=99 and BF_TEST_USE=1,0.5;2,0.5.
All four touched down ahead of release. Atlas dropped vertically with BF_TEST_PILOT=3,1,0,0;5,0,0,0.
For recovery use BF_TEST_USE=2,0.6;6.5,0.6 and BF_TEST_PILOT=3,1,0,0;4,1,1,0;6,0,0,0.
Atlas held height after the second hold. Unit tests cover chopper drift and ship trajectories at 15, 60 and 120 Hz.

**Whoever is aboard goes along.** Each step of a ship, flown or falling, takes the player and the squad standing on its
decks by the same height and swing (`lift`), on top of the travel across the ground that `Arena::carry` gives them, and
someone in a jump by all of it, so they land with the ship and aren't hurt by its fall. A deck too steep to stand on, in a
steep dive, still lets them go. After a change of character the old pilot of the Atlas or the Phoenix stays in his seat, and she slows down
and hovers until he has the controls again, another takes them or he gets up ([ship-seats.md](ship-seats.md#the-rules)). A Shrike's is set down at the
boarding pad, and his ship falls.

If a wing or nose hits an obstacle first, the unpowered ship stops just short of the contact
and checks for support again each frame. This prevents the ground fitting from pulling a cockpit
through the player. The walking pilot and follow camera descend with the deck. The same five
sweep points still limit how precisely a hull rests on scenery.

To check the obstacle case on Caspian Canyon draft 8 use the Atlas walk hook with BF_TEST_USE=21,0.7,
BF_TEST_PILOT=22,1,0,0;25,1,1,0 and BF_TEST_VB=6,27. At 15 fps for 555 frames look for an Atlas
caught above ground in BF_VEHICLE_LOG=1. Check BF_MOVE_LOG=frame and BF_SLIDE_LOG=1 for a spurious
fall after contact and inspect the deck view.

For a helicopter hand-over run mp6 outside --test with BF_TEST_FULL_SQUAD=1, BF_TEST_VEHICLE_ENTER=1.0,fv_chopper_0,
BF_TEST_PILOT=2.5,1,0,0;5,1,0.23,0 and BF_TEST_COMMAND=6:hawk. At 15 fps for 240 frames the ride ended
at 6.67 s. Horizontal speed stayed at 6.67 m/s through the apex. Vertical speed went from +7.23 to -15.66 m/s
by 9 s. The chopper came to rest against the terrain at 10.27 s.

The dropship and Atlas cruise at 7 m/s (the e40 reference in #974). Reloaded gives the lighter ships 14 m/s and
turn rates of 0.65 rather than 0.4 radians per second. The climb rate is the chopper's 8 m/s. The 90 m ceiling
above the starting height, the Shrike hover gap of 3 m and the chase view are Reloaded's choices. Five moving
points check the centre, nose, tail and wing tips for obstacles. They can miss narrow obstructions between samples.
The ship's collision moves with its hull. Ramps and legs keep their parked pose. No guns or crew AI are added here.

Checked the seat prompts, movement and exit with BF_VEHICLE_LOG and captures at 15 fps. For the flat floor, use
`BF_TROOP_SHIP=60,0 BF_TEST_SHIP_WALK=0,-9.5,8.8` or `BF_PHOENIX=60,0 BF_TEST_SHIP_WALK=-0.95,-7.65,-2.3`.
For the Shrike pads use `BF_TEST_MAP_FILE` with Deep Relay and `BF_TEST_GOTO=179.75,-32.25,179.75,-33,-8.4`,
or Temple Bay and `BF_TEST_GOTO=177.75,-39.75,177.75,-40,-2`. Set `BF_TEST_GO_AT=99` to stay there.
The two holds are `BF_TEST_USE=1,0.5;2,0.5`. Fly with `BF_TEST_PILOT=2.6,1,0,0;3.6,0,1,0.45;4.6,0,0,0`.
The exit uses `BF_TEST_VB=6,5.5`.

For the editor placement check, put one Atlas or Phoenix at [60, -1.05, 0] with yaw 0.45 on flat ground.
Load the saved map with `BF_TEST_MAP_FILE` and the matching walk above. With `BF_TEST_USE=2,0.6` and
`BF_TEST_PILOT=3,1,0,0;4,0,1,0.45;5,0,0,0;6,-1,0,0;7.6,0,0,0` both climbed, turned and landed.
`BF_TEST_VB=6,9.5` returned the pilot to the cockpit at the new position. Run for 175 frames at 15 fps.

### Pilot ramp and landing gear (#1043)

In either flight layout the Atlas and Phoenix pilots press G for wheels and skids and R
for the boarding ramp. On Atlas the ramp also operates the inner door. R and the rear
hold switch share the same target. The HUD shows the next action for each key.
Pressing again during travel reverses the motion. Both ships start deployed. Landing and leaving
the seat preserve the gear setting. An empty parked ship reopens its entrance.
Shrike bridges, helicopters and scripted ships do not have this control.

`play_ship_gear.rs` separates the legs from the exterior using the welded pieces and bounds
from `phoenix/hull.rs`. The Atlas uses the original ramp hinge and 1.47 s from e10.
The Phoenix uses the single 2.5 s leaf, wheel doors and folding sequence from
[the ramp-and-gear design](../maps/phoenix.md). Both undercarriages take 3 s per #1043. The [Atlas hold panel](../maps/troop-ship.md#ramp-panel-1043)
can operate the ramp and inner door on foot without stowing the legs. Collision is refitted under the ship's existing arena
number at the ends of travel. During motion the previous fit remains. Both ships check the player and squad at the ramp.
Use E (pad X) beside the [Phoenix rear wall switch](../maps/phoenix.md#the-ramp-and-its-switch-1043) to operate its ramp. Its switch and the Atlas's panel have one
code (`switch`, `Glow`): green with the ramp open, red with it shut, blinking on the way, each ship's by its own ramp.
The open angle follows ground clearance as the gear retracts. On a belly landing, the
shallower ramp may leave too little room under the hull to walk through.

Checked both ships on flat at 15 fps. With `BF_TEST_KEYS="3,w,4;5,v,13;6,g,0.4;7,r,0.4;10,r,0.4;12,s,6"`
or Classic `BF_TEST_KEYS="3,space,4;6,g;7,r;10,r;12,shift,6"`, each R changed the ramp once
and the gear remained retracted on landing. In separate runs, `BF_TEST_KEYS="3,g;4,r"`
and `BF_TEST_VB="6,7"` let the pilot leave the controls and walk to the rear panel.
With `BF_TEST_USE="2,0.5;15,0.25;18,0.25"` the switch reopened then closed the ramp
on both ships. The panel prompt followed the new target each time.

Ramps on both crewed ships and the Atlas sliding leaves play the level's automatic
military door pair (metal_door_1 and metal_gate_05_close). The placed-door loader supplies
missing effects even on maps without placed gates. Each moving mechanism starts its own cue
on motion or reversal. Distance follows the e10 ramp and military door entries. The pilot
hears the ramp at cabin volume. The estimated hinge positions and cabin gain are Reloaded
choices. Check with the Atlas panel sequence and `BF_SOUND_LOG=1` for the mechanism, direction,
wave and gain.

**Gear-up landings.** On first retraction the ship finds its lowest forward and aft
collision points with the legs stowed and the ramp closed. Balance assumes the centre
of mass at the model origin, limits pitch to eight degrees and eases onto that angle
over the final four metres. These are Reloaded handling choices. The same ground sample
as in normal flight supplies the reference plane, so sharply uneven ground is approximate.
Extending the legs while grounded raises the ship back onto them. The editor's normal
leg fitting waits for deployment. Checked on flat at 15 fps with the pilot seats above and
`BF_TEST_KEYS="3,w,4;5,v,13.9;8,g,0.4;12,s,6"`, `BF_TEST_MOUSE="5.4,26,-6,1"` and
`BF_TEST_VB="6,19"`. With Classic use `BF_TEST_KEYS="3,space,3;7,g;10,shift,6"`.
In both layouts the gear stayed up through pilot exit. The legs stay as the pilot
left them, by the product owner's choice: a ship left on its belly can't be boarded again, as its
ramp is too shallow to walk up and G is the pilot's alone. Let the legs down before leaving.
An empty ship opens only its ramp. On the ground the legs wait before folding while anyone is under
the hull, as the ramp does, and go on once they step clear. With `BF_VEHICLE_LOG=1` both
contacts showed zero clearance at +2.92 degrees for Atlas and -5.34 for Phoenix.
With `BF_TEST_KEYS="3,w,3;5,v,10;7,g,0.4;10,s,5;15,g,0.35"` the second G raised
each ship back to its original height and level attitude.

### Large aircraft sound

The Atlas and Phoenix use the three m09_c effects from #983. The player's bank supplies
`dropship_takeoff_1` and `dropship_land_1` for leaving the ground and touching down. The next
transition cuts the previous one short. Taking the pilot seat starts the engine at idle. It returns
to idle after landing. On exit any playing takeoff or landing recording runs to its end.
The repeating engine layers fade from their current levels over two seconds, matching the
boarding surge duration. Pending cues are canceled. Reboarding supersedes the old cue and
resumes the loops, skipping takeoff if already airborne. Destruction, editor mode and
cutscenes still silence the engine immediately.
The Phoenix plays the engines at 1.25 times the Atlas pitch.

Boarding gives a short surge in sound, exhaust and fan wash. Reloaded peaks it at half a second
and settles it over the next 1.5 s. On the ground the Atlas and Phoenix use the opening of the
takeoff recording for the surge, fading into the idle mix. Actual lift-off interrupts that start.
The Shrikes rev their campaign loop. The fans keep running at 30 percent on the ground, rising
to 75 percent during startup. The existing jet effects draw glowing ports, short exhausts and
dust moving outwards over nearby dry ground. The dust shows airflow without pushing characters.
The sound winds down on exit while the jets spin down and the last dust disperses.

**Pilot-controlled flames (#1006).** Atlas, Phoenix and both Shrikes use the flight controls
to drive the existing nozzles. The lift fans reach full power climbing, settle at 55 percent
in hover and drop to 9 percent at steady full cruise. Forward speed as a fraction of the
ship's own cruise speed sets the wing contribution. Sliding and reversing leave the fans
supporting the hull. Braking or arresting a descent brings them back up. A normal descent
eases toward the 30 percent ground idle. A vertical manual dive leaves only a faint glow.

The tail plume follows propulsive demand, including throttle and W directed down the nose
in a powered dive. Falling speed alone adds no rear thrust. The original spool and afterglow
times smooth the changes. Audio still uses speed. The percentages are Reloaded visual tuning.
Staged pictures with `BF_TEST_SHIP_STATE` keep their original speed curve.

With `BF_VEHICLE_LOG=1`, moving ships report lift and rear demand before spool, idle and
startup adjustments. Tests cover hover, braking, descent, recovery, pilot fan spool and
vertical dives with and without power on all four craft. Checked at 15 fps on flat (Atlas,
Phoenix), Deep Relay (Ship-X) and Temple Bay (Dropship). With W held from 5 to 17 s,
full throttle from 18 to 24 s and a manual dive at 27 s, all four logged 9 percent lift
in cruise, full lift on braking and about 2 percent in the dive. The captures showed
the lift flames fading as the rear jets brightened in cruise.

The Atlas follows #983's six lift jets and single tail exhaust. The Shrike Dropship uses one rear
exhaust and Ship-X has two. The Shrike locations are estimates from the pod views in #974 and rear
captures. The Phoenix keeps its original nozzle layout. To compare the surge and idle, use the
seat or boarding hooks above with `BF_SOUND_LOG=1`, delay the climb until 7 s and capture at
3, 6 and 9 s. The startup test checks that the fans settle above zero and shut off on exit.

`play_ship_tones.rs` follows the sixth recording in #983 (fly3.py). A 16,384-sample Hann window
separates the engine peaks from the air. A phase vocoder advances eight times more slowly through
the recording than through its phases, then comes back and crossfades the join over two seconds.
There are separate hover, cruise, full-speed and whine layers. Air and cabin rumble use shuffled
1.2 to 2.6 s excerpts with 450 ms joins. While the pilot sits on the ground, a 300 Hz low-pass on
the hover tone and `ship_ambience_rumble-01` supply the idle sound.
The live mix uses the pilot's speed for pitch and gain. Reloaded leaves out the reference's random
pitch drift, stores loops at 22.05 kHz and uses a 0.7 gain on the steady exterior mix for headroom.

The hovering Shrike Dropship and Ship-X share the e40 campaign dropship's attached engine loop
(h_1f936150, also in e34 and e16). Only the Dropship has a confirmed attachment in e40.
The first hold at a boarding pad starts the loop. Full speed uses the library's 0.9 volume. The second hold
takes flight control. Returning to the pad starts the same two-second loop fade.
An Atlas or a Phoenix that hovers under a pilot who isn't the player's any more keeps her engines, in full up to 30 m from her middle and gone
at 50, the distances of the chopper's (`HEARD`). Ships with nobody at the controls are silent. The Sound Effects slider covers all four. The campaign's own triggers
are unchanged.

`play_ship_sound.rs` starts a worker per family when its first station appears. Each family shares
its samples until the end of play. The audio entities belong to their ship. `BF_SOUND_LOG=1` reports
the sample count, preparation time, retained WAV bytes and which layers the flight would play under
`BF_MUTE=1`. Transition 0 is takeoff and 1 is landing.

Checked in bounded private flights at 15 fps. In one Atlas run the two transition recordings
were ready after 47 ms and the seven loops after 2.83 s on the worker. Together the WAVs take
16,791,780 bytes, shared with Phoenix. The e40 loop took 87 ms and 176,556 bytes. These counts
exclude temporary processing buffers and playback overhead. The pilot's full-speed pitch reached
1.05 on Atlas and 1.3125 on Phoenix. Check the engine start, wind-down and fade completion messages against boarding
and release on Atlas after touchdown, Phoenix in midair and the Shrikes on Deep Relay and Temple Bay.
The engine tests cover gain during release, reboarding, canceling queued cues and skipping
takeoff when boarding in midair.
The pitch test stretches a 300 Hz tone and checks its loop join. The mix test checks the speed
crossfade, Phoenix pitch and idle selection. The private runs checked the log with output muted.
