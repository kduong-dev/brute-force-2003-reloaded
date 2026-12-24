*Part of [maps/](README.md).*

## The troop ship with rooms inside (#983, its first part)

The troop ship parked on e10 and sdm_e10 (type h_1e50b5e0) has one space inside: the hold at its ramp,
which ends at a wall with a picture of a door on it. Behind that wall the hull is empty, and its
windscreen is painted on. Reloaded has a second one with rooms behind the door: a back room, a walkway
to a gunner's room in the nose, stairs, a crew room and a cockpit. The rooms are Reloaded's own, to
#983's design (approved by the product owner; the model, plans and pictures are in
`todo/975-troop-ship-interior/`).

This is the ticket's first part: the ship stands parked, its legs and its ramp down and its door open,
and people walk through it. It is there only where the test hook `BF_TROOP_SHIP` puts it. The levels' own
four ships stay as the game has them, and without the hook nothing of this is added to the game (no
system, no resource, no file read). It doesn't fly, its door and ramp don't move, nobody sits in its
seats and the AI knows no way through it: "Not done", below.

To look at it by hand (the flat test floor, the ramp 17 m in front of the start; then a real map, the ramp 16 m
behind the start, so turn round):

```sh
BF_MAP=flat BF_TROOP_SHIP=0,-30,180 cargo run --bin bf_play
BF_MAP=sdm_m03 BF_START=7 BF_TROOP_SHIP=188,-60,270 cargo run --bin bf_play
```

The code is `viewer/src/troop_ship.rs` with its modules `rooms`, `skin`, `clip` and `props` (what the ship
is made of, and its unit tests) and `viewer/src/bin/play_troop_ship.rs` (parking, drawing, lighting, the
hooks).

### What comes from the player's files

No mesh, picture or list of the game's points is in the repo. When a map starts with the hook, the ship
is read from sdm_e10's archive (the smaller of the two levels that have it) and built (`Files`,
`Ship::build`):

* **The hull and the ramp**: both meshes and both collision surfaces, posed by the ramp's own hinge.
* **The rooms' walls and ceilings** follow the hull's inner shape: `skin::Skin` is a map of how wide the
  drawn skin is at every 5 cm of height and 10 cm of length, made from the mesh each time, and
  `rooms::Loft` draws each room's outline inside it, 5 cm clear at least. The rooms' own measures (decks,
  stairs, door, ribs) are plain numbers of ours in `rooms.rs`.
* **What is done to the hull's mesh**, told apart by its welded pieces: the biggest is the outer skin, drawn
  as it is, except the windscreen's middle plate, which is glass here. The piece the door's picture belongs
  to has the hold in it: its ceiling comes down from 9.42 m to 8.66, under the upper deck, and its door's two
  inner leaves are slid behind the outer ones, 1.54 m wide and 3.96 m high. Whatever else passes through a
  room (the tail boom's front end, the legs' arms, pipes, all hidden inside the skin) is cut away there.
* **The pictures** on our walls, floors and doors: the hold's own wall plates (h_f2f22203) and the hull's
  trim (h_ff111bc0). The ribs, bars and undersides are a plain dark grey and the hazard strips a plain
  yellow.
* **The furniture** is props of the game's: `props::props` lists all 93 of them (which archetype, from which
  level, where, how it's turned and its size) for the loader of other levels' props that #984 is making.
  **They aren't put down yet.**

### The rooms

In the ship's own frame: x to the right, y up, the nose at -z; it stands with the ground at y -0.9.
Measured in the finished collision from the game's hull:

| Room | Along z (m) | Floor and ceiling (y) | Width, height |
|---|---|---|---|
| The ramp and the hold (the game's own) | -13.5 to 2.8 | the landing 3.85; 8.66 | 3.56 wide |
| The door | 2.8 | 3.85 to 7.81 | 1.54 wide, 3.96 high |
| The back room | 2.9 to 6.9 | 3.9; 8.7 | 9.0 to 9.8 wide, 4.8 high |
| The left walkway | 2.9 to -13.7 | 3.9, five steps up to 5.3 over the landing leg's well (z -3.4 to 3.4) and five down; 8.7 | 2.6 to 3.0 wide, 3.4 high over the well, 4.8 else |
| The right gallery (stores and guns; a dead end, reached past the gunner's room) | -3.4 to -13.7 | 3.9; 8.7 | 3.0 wide, 4.8 high |
| The gunner's room | -14.2 to -19.8 | 3.9; 7.0, down to 6.0 in the nose | 7.2 wide, 4.7 in the nose; 3.1 high, 2.2 in the nose |
| The stairs (19 steps, 32 degrees) | 5.7 to -2.2 | 3.9 to 8.8 | 1.68 wide |
| The crew room | 6.9 to -7.0 | 8.8; 11.1, 11.4 in front of z -4.2 | 7.0 to 7.8 wide, 2.30 high (2.24 under a beam) |
| Its doorway to the cockpit | -7.0 | 8.8 to 11.1 | 1.30 wide, 2.30 high |
| The cockpit | -7.0 to -12.0 | 8.8; 11.4, down to 10.55 at the dash | 6.8 to 4.6 wide, 2.6 to 1.8 high |

### Its light

A lamp of the game's casts no shadow, so it shines through walls and decks. The hold, the main deck and
the upper deck therefore have a light buffer each with that deck's lamps alone (`level_scene::lamp_buffer`,
22 lamps in all, `props::lamps`), and the map's sun is swapped for a weak light of the rooms' own by the
swap that lights a level's indoor scenery (lamps.wgsl `indoor_swap`). The outside has the map's own lights,
as a level's placed ship.

The lamps stand where the design has them. How strongly each shines is a fit: the design was drawn in
Blender, whose lamps fall off otherwise, so each lamp was photographed alone in Reloaded from the design's
twelve camera places and the strengths solved for the least difference from its pictures. The middle
brightness of a view is then 0.7 to 1.1 times the design's.

The characters are lit by the level's lamps as they walk, not by the walls' buffers, so the ship's lamps
join the level's for them at 0.12 of their strength (`CHARACTER_SHARE`, a value of ours: in full they'd make a
character 2 to 4 times as bright as he is). The flat test floor has no level to join, so there they are lit
by its own lights alone.

### What it stops

The whole ship is one placed object in the arena (`Arena::place_with_blocker`, the machinery of the map
editor's scenery), so characters, shots, grenades, corpses, decals and the follow camera meet it as they meet a
level's objects:

* **The hull and the ramp**: the game's own collision surfaces, cut away where they pass through a room.
  They are coarser than the drawn hull and stand as much as half a metre inside it, so round the windscreen,
  where that would stop a shot in the air over the dash or let it out of the ship, the drawn skin itself is
  solid (`OUTLOOK`), the glass with it.
* **The rooms**: every drawn face, met from both sides. Stairs and steps are the exception: what holds a body
  there is a slope through the middles of the treads (the treads would lift it 0.26 m at a time), so a shot's
  hole on the stairs hangs up to 13 cm in front of a tread and nothing flies between two treads. The two risers up
  onto the landing legs' wells are met by an upright wall up to 10 cm behind what is drawn.
* **For people alone** (a blocker, as the levels' objects have): the stairs' rails, the railings round their
  opening, and low upright strips along the walls whose foot the hull's bulge makes flat enough to climb.
* **No slide**: the hold's floor and the ramp carry the game's slide flag, on which whoever moves is soon
  carried down. Here they don't have it.
* **A thrown grenade** is swept against the ship (`into_ship`, the caves' rule, play_grenade.rs `into_rock`), and
  in a corner it is held short of the second wall (`held_in`). On the levels it moves its whole step and is pushed
  out of a wall it ends close to, and ceilings aren't looked for: a full throw would go through the ship's walls,
  14 cm thick or a single sheet. A Roller meets the ramp, the steps and the stairs this way, and its walls by its own
  sweep.
* **Close to a wall** a shot and a grenade leave from its near side (`in_reach`): a gun's muzzle and a throwing
  hand reach 0.5 m past a body, so without this whoever stood at a wall shot through it, into the next room or out
  of the ship. On the levels it is so at every thin wall.
* **A jump** is held under the ship's ceilings as one in a cave is (`ceiling_over`, play.rs `under_rock`): the
  upper deck is lower than a jump is high.

Every character has the same body in the collision (0.4 m radius, 1.9 m high), so every one of them can walk
everywhere; whether his picture fits is another matter ("Who fits").

### Cameras

* **Third person**: the rooms' walls are drawn from their front alone, as the levels' are. A quick turn takes the
  follow camera into a wall for some frames (its distance eases over 0.14 s, [camera.md](../camera.md)), and it
  sees through the wall's back from there. Only what people can stand on both sides of is drawn from both: the
  stairs' sides, their rails and the wall between crew room and cockpit.
* **The camera's pivot is held 0.15 m under a ceiling of the ship** (`under_ceiling`, play_camera.rs): it hangs at
  the height of a character's head, and the Seer Priest's is over the upper deck's ceiling, which put the camera
  on the ship's roof.
* **First person** needed nothing of its own.

### How it stands

The ground under its feet (the lowest corners of the hull's collision: the landing pads and the nose wheels)
decides how it stands: the plane nearest to the ground's heights there, so it leans with a slope as the levels'
ships do (`troop_ship::stand`). The ramp is turned down until its foot meets the ground (`ramp_turn`), 22
degrees on level ground and 29 at most. The game's own clip stops at 16 ([doors-and-gates.md](doors-and-gates.md)),
where the foot hangs 0.4 to 1 m over the ground under the levels' ships.

It wants 54 x 37 m of open ground, level, dry and empty between its feet: nothing of the map's is cleared away, and
a tree on the spot grows through its rooms (sdm_e10 at 85,85 has one). Places on the maps where it stands free:
sdm_m03 `188,-60,270` (dead level), e16 `-240,155,180` (it leans 2 degrees), sdm_e10 `20,104` and sdm_e13 `44,-12,210`
(4 degrees), sdm_e40 `185,165,180` (6 degrees, on a shore). The wide level ground of e13 and sdm_e13 is the bed of
their lava: whoever walks up a ramp there burns.

### Who fits

By the drawn model's height, standing and running:

| | Height (m) | In the crew room (2.30, 2.24 under a beam) |
|---|---|---|
| Seer Priest | 2.74, 2.64 | his head is in the ceiling |
| Shadoon | 2.62, 2.72 | his head is in the ceiling |
| Hunter Lord | 2.28, 2.36 | standing he fits; running, 6 cm into the ceiling |
| Tex | 2.23, 2.14 | fits |
| Red Hand, Terrorist, Militia, Shrikes, Marines | 2.04 to 2.10 | fit |
| Flint, Brutus, Hawk | 1.90, 1.88, 1.70 | fit |

The main deck and the door (3.96 m) are high enough for all. The door's 1.54 m is wide enough for every body;
only the drawn arms of the Seer Priest (2.0 m across) and the Hunter Lord (2.6 m) touch its sides.

### Against the design

What differs from the approved design, and why:

* **The upper deck is 0.2 m lower** (floor at 8.8, not 9.0) and its doorway 0.25 m higher: the design's crew
  room was 2.08 m high and its doorway 2.05, under Tex's 2.23 m, and the hull's roof leaves no room above.
* **The ground is at y -0.9**, where the ship's feet are, not at 0 as in the design's pictures, so the ramp is
  steeper than drawn there.
* The base, the shelf and the dash under the windscreen are as wide as the hull, so nobody walks round them.
* A sill leads from the hold's floor up to the back room's, 5 cm higher; the open door's frame is flush with the
  wall.
* One of the design's 23 lamps is left out: the fit gave it nothing.
* In the props' list the power plant and one barrel stand 15 cm from the design's places, out of the way of
  a body.

### Test hooks

* `BF_TROOP_SHIP=<x>,<z>[,<yaw>]`: parks the ship on the map's ground with its middle, between its legs, at (x, z),
  turned `yaw` degrees counterclockwise seen from above. At 0 its nose and ramp point toward -z, the ramp's
  foot 13 m in front of its middle. Prints where it stands, how it leans, its triangles and how long it took. Any
  map; it goes with the map.
* `BF_TEST_SHIP_WALK=<x>,<z>,<y>[;<x>,<z>[,<s>]...]`, in the ship's own frame: the controlled character starts on the
  floor under (x, y, z) in the ship and from 1 s on (`BF_TEST_GO_AT`) runs to each place after it in turn, the
  camera behind him, standing there `s` seconds before he goes on. Prints each arrival, "stuck" when he comes
  no nearer for 1.5 s, each frame with a wall between him and the camera, and their count at the end. With no
  places he stands. With `BF_TEST_GOTO` its other hooks work too (`BF_TEST_FIRE`, `BF_TEST_JUMP`, `BF_CAMERA_PITCH`).

### Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures, the baseline 9ecbe231. The ship stands on the flat
test floor (`BF_MAP=flat BF_TROOP_SHIP=60,0`) where no other place is given. All of it without the furniture.

* **Unit tests** (`cargo test --lib troop_ship`, `viewer/src/troop_ship/tests.rs`), each on a ship made up of flat
  plates, which needs no game data, and on the game's own where the data is there. The numbers are the game's ship's:
  * Every drawn face of the rooms is inside the drawn hull, the nearest 3.0 cm from it.
  * From 15 places in the rooms, 700 looks from each, nothing is seen through a gap or from behind, and the
    outside only by the glass and the ramp's mouth. From 40 places on a sphere of 40 m round the ship, 560 looks from
    each, nothing of the rooms is seen but through those two.
  * What stops a ray is what is drawn there: 1,500 looks from each of the 15 places.
  * A body walks the whole way in and back. Wherever else it can get to (a search on foot, 5,500 places, made three
    times) it falls no farther than off the walkway's side (1.4 m), stands in no solid and gets under no steps.
  * The upper deck is 2.24 m high at its lowest over whoever walks there.
  * 1,800 Frags thrown from the 15 places at full strength go through no wall. 68,880 did so once, at 15, 30 and
    60 steps a second.
* **The walk**, up the ramp, through the door, by the left walkway to the gunner's room and back, up the stairs, through
  the crew room to the cockpit and back out (`BF_NO_SQUAD=1 BF_HELD_LOG=1 BF_SLIDE_LOG=1`, 600 frames; the
  others than the squad's four with `BF_TEST_SQUAD_SLOT=0.3,me,<type> BF_TEST_GO_AT=2.5 -- --test`):

  ```sh
  BF_TEST_SHIP_WALK="0,-15.5,-0.9;0,-4;0,0.5;0,3.3;-1.1,5.1;-1.9,5.7,0.4;-2.7,3.6;-2.7,2;-2.65,-2;-2.65,-6;-2.65,-13;-1.6,-14.6;0,-15.8,0.8;-1.6,-14.6;-2.65,-13;-2.65,-6;-2.65,-2;-2.7,2;-2.7,3.6;-1.9,5.7,0.4;-1.1,5.1;0.3,3.9;1.3,4.4;1.4,6.3;2.6,6.4,0.4;2.6,-2.7;0.8,-3.5,0.4;0.2,3,0.6;0,-5.5;0,-9.6,0.8;0,-5.5;0.8,-3.5,0.4;2.6,-2.7;2.6,6.4,0.4;1.4,6.3;1.3,4.4;0,3.3;0,0.5;0,-4;0,-15.5,1"
  ```

  All seven get to all 39 places, and none sticks, falls or slides:

  | | Time (s) | Frames with a wall between him and the camera, and how far behind it at most |
  |---|---|---|
  | Tex | 30.1 | 8 of 437, 2.16 m |
  | Flint | 29.7 | 6 of 431, 0.98 m |
  | Brutus | 29.9 | 3 of 434, 0.66 m |
  | Hawk | 29.8 | 6 of 432, 0.49 m |
  | Shadoon (h_e904cfa4) | 36.3 | 6 of 508, 1.59 m |
  | Seer Priest (h_119e707c) | 38.5 | 11 of 540, 2.47 m |
  | Hunter Lord (h_fece10f9, at a walk, 1.4 m/s) | 109.0 | 21 of 1,598, 2.68 m |

  Most are single frames at a quick turn ("Cameras"). The longer runs, up to eight frames of the Hunter Lord's, are on
  the stairs and at the top of the ramp, where the camera already, or still, stands in the room above and the edge of
  its floor hides the middle of him. The pictures show the rooms in all of them, never the inside of a wall.
* **The walk on real maps**, each 39 of 39: sdm_m03 `188,-60,270` (Tex), e16 `-240,155,180` (Brutus,
  `BF_SCRIPT=off`), sdm_e10 `20,104` (Tex), sdm_e13 `44,-12,210` (Hawk), sdm_e40 `185,165,180` (Flint; the ship leans
  5.8 degrees).
* **First person** (`BF_FIRST_PERSON=1`, the same walk): a wall between the head and the camera in 0 of 434 frames
  with Tex and 0 of 433 with Hawk.
* **Against the design's pictures**: from its twelve camera places (`BF_TEST_FREECAM`) the rooms are its rooms, bare of
  furniture and people, and as bright as "Its light" says.
* **Shots** (`BF_TEST_SHIP_WALK=<x>,<z>,<y> BF_TEST_GOTO=<the same place> BF_TEST_FIRE=hip BF_TEST_SWEEP=1,9,45
  BF_CAMERA_PITCH=<p> BF_SHOT_LOG=1`: he turns right round as he fires): from eight places (the hold, the back room, the
  walkway, the gunner's room and its desk's place, the stairs, the crew room, the cockpit), level, 0.7 down and 0.6 up:
  of 576 shots 545 hit the ship's walls, floors and ceilings, 7 the ground past the ramp's sides, and 24 were in the
  air when their run ended.
* **Grenades** (`BF_TEST_INV=Frag:9 BF_TEST_GRENADE_TYPE=Frag BF_TEST_THROW=1.0,0.4,3.5,0.4,6.0,0.4,8.5,0.4
  BF_TEST_SWEEP=1,10,45 BF_GRENADE_LOG=1`): 32 of 32 Frags from the same places, the right gallery in place of the
  desk, go off in the ship, and 16 of 16 from four of them at 60 fps (`BF_CAPTURE_FPS=60`), where a grenade flies in
  shorter steps. A Molotov, a Gas, an Energy, a Sonic, a Light and a Sentry from the crew room lie on the upper deck.
* **Rollers** (`BF_TEST_GRENADE_TYPE=Roller BF_TEST_THROW=1.0,0.1 BF_ROLLER_LOG=2 -- --test`), let go at ten places at 15
  and at 60 steps a second: they climb the ramp, the walkway's steps and the stairs, come down them, stop at the walls and
  stay in the ship until they go off, but for the one let go down the ramp.
* **Close to a wall**, 0.42 m from it (the walkway's inner one, the hold's, the hull's in the back room and in the crew
  room, the one between crew room and cockpit): 55 of 55 shots hit the side he stands on, 15 of 15 Frags stay in his room.
* **Jumps** (`BF_TEST_JUMP=1.4,2.4,3.4 BF_MOVE_LOG=frame`): in the crew room Tex rises 0.21 m and Hawk 0.30 m, held
  under the ceiling; in the back room and the gallery 1.24 m, as anywhere.
* **From outside**: ten pictures from all sides, above and below show nothing of the rooms but through the glass and
  the ramp's mouth.
* **Without the hook nothing changes.** The baseline's exe against this one, 1,200 frames, 0 differ
  (`tools/capture_diff.py frames`): e10 and sdm_e10 with shots and Frags under their own ships and inside
  all their holds, sdm_e34 and the flat floor. The `state` lines differ in entity ids alone. `BF_SCHEDULE_DUMP=1`
  lists the same 781 systems in the same places. With `BF_TROOP_SHIP` there is one more, `park` as a map starts, and
  with the walk's hook two more (its reset with the map and its step).
* **Times** (sdm_m03, `BF_TEST_SETTINGS=vsync=false BF_FRAME_TIME_LOG=1`, no capture, a quiet PC, the middle frame of
  22 s): 5.02 ms without the ship; with it 4.94 looking at it from outside, 4.71 in the crew room, 4.59 on the
  walkway and 4.81 in the back room. Parking it takes about 0.2 s as the map starts, 0.06 of them reading the archive. It is
  7,069 triangles, and 9,260 of collision.

### Not done

* **The furniture** (`props::props`) waits for #984's loader. So do the pictures on the screens and the table.
* The rest of #983: flight and landing, floors that move with whoever stands on them (#978), the door and the ramp
  moving, sitting in the seats, the gunner's guns, damage.
* **The AI knows no way through it**: the ship isn't in the map's navigation graph. A squad left to follow runs to
  the place under him and waits there, beneath the hull.
* The hand-placed ship isn't in the map editor, and the editor's changes to a map's lighting don't reach the rooms'
  own lights.
