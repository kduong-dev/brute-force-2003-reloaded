*Part of [maps/](README.md).*

## The troop ship with rooms inside (#983, its first part)

The troop ship parked on e10 and sdm_e10 (type h_1e50b5e0) has one space inside: the hold at its ramp,
which ends at a wall with a picture of a door on it. Behind that wall the hull is empty, and its
windscreen is painted on. Reloaded has a second one with rooms behind the door: a back room, a walkway
to a gunner's room in the nose, stairs, a crew room and a cockpit, furnished with the game's own props.
The rooms are Reloaded's own, to #983's design (approved by the product owner; the model, plans and
pictures are in `todo/975-troop-ship-interior/`).

This is the ticket's first part: the ship stands parked, its legs and its ramp down and its door open,
and people walk through it. It is there only where the test hook `BF_TROOP_SHIP` puts it. The levels' own
four ships stay as the game has them, and without the hook nothing of this is added to the game (no
system, no resource, no file read). It doesn't fly, its door and ramp don't move, nobody sits in its
seats and the AI knows no way through it: "Not done", below.

To look at it by hand, on the flat test floor or on a real map, its ramp 17 and 14 m in front of the start:

```sh
BF_MAP=flat BF_TROOP_SHIP=0,-30,180 cargo run --bin bf_play
BF_MAP=sdm_e40 BF_START=6 BF_TROOP_SHIP=-8,148,180 cargo run --bin bf_play
```

The code is in three places:

* `viewer/src/troop_ship.rs` with `rooms`, `props` and `tests`: this ship, its measures, its furniture's list, its lamps.
* `viewer/src/ship_rooms.rs` with `skin`, `walls`, `clip`, `furniture`, `body` and `ramp`: what any ship of the game's can be
  given rooms with ("For another ship", below).
* `viewer/src/bin/play_troop_ship.rs`: parking it, drawing, lighting, the hooks.

### What comes from the player's files

No mesh, picture or list of the game's points is in the repo. When a map starts with the hook, the ship
is read from sdm_e10's archive (the smaller of the two levels that have it) and built (`Files`,
`Ship::build`):

* **The hull and the ramp**: both meshes and both collision surfaces, posed by the ramp's own hinge.
* **The rooms' walls and ceilings** follow the hull's inner shape: `skin::Skin` is a map of how wide the
  drawn skin is at every 5 cm of height and 10 cm of length, made from the mesh each time, and
  `walls::Loft` draws each room's outline inside it, 5 cm clear at least. The rooms' own measures (decks,
  stairs, door, ribs) are plain numbers of ours in `troop_ship/rooms.rs`.
* **What is done to the hull's mesh**, told apart by its welded pieces: the biggest is the outer skin, drawn
  as it is, except the windscreen's middle plate, which is glass here. The piece the door's picture belongs
  to has the hold in it: its ceiling comes down from 9.42 m to 8.66, under the upper deck, and its door's two
  inner leaves are slid behind the outer ones, 1.54 m wide and 3.96 m high. Whatever else passes through a
  room (the tail boom's front end, the legs' arms, pipes, all hidden inside the skin) is cut away there.
* **The pictures** on our walls, floors and doors: the hold's own wall plates (h_f2f22203) and the hull's
  trim (h_ff111bc0). The ribs and the cockpit's dash are a plain dark grey; the edges of the stairs and the steps, their
  rails, the door frames and the gun racks' bars are a plain yellow.
* **The furniture** is 93 of the game's props (`troop_ship/props.rs`). No level has them all: they are read from four other
  levels' archives (m08_a, m08_b, mp8 and e16) by the loader made for the hummer's cab (#984, `viewer/src/bf/props.rs`), on
  a thread of their own while the ship is built. Each row names one or two other levels that have the prop, for a player
  whose first one can't be read; one that none of them gives is said in the log and the ship goes without it. Each is
  drawn with its own materials: the desk's and the consoles' screens show the game's scrolling map (h_f43e3c80), which the
  crew room's table has too, to the design. The lamps' faces are a plain warm white that takes no light.

### The rooms

In the ship's own frame: x to the right, y up, the nose at -z; it stands with the ground at y -0.9.
Measured in the finished collision from the game's hull:

| Room | Along z (m) | Floor and ceiling (y) | Width, height |
|---|---|---|---|
| The ramp and the hold (the game's own) | -13.5 to 2.8 | the landing 3.85; 8.66 | 3.56 wide |
| The door | 2.8 | 3.85 to 7.81 | 1.54 wide, 3.96 high |
| The back room | 2.9 to 6.9 | 3.9; 8.7 | 9.0 to 9.8 wide, 4.8 high |
| The left walkway | 2.9 to -13.7 | 3.9, five steps up to 5.3 over the landing leg's well (z -3.4 to 3.4) and five down; 8.7 | 2.6 to 3.0 wide, 3.4 high over the well, 4.8 else |
| The right gallery (stores and guns; a dead end, reached past the gunner's room) | -4.6 to -13.7 | 3.9; 8.7 | 3.0 wide, 4.8 high |
| The gunner's room | -14.2 to -19.8 | 3.9; 7.0, down to 6.0 in the nose | 7.2 wide, 4.7 in the nose; 3.1 high, 2.2 in the nose |
| The stairs (19 steps, 32 degrees) | 5.7 to -2.2 | 3.9 to 8.8 | 1.68 wide |
| The crew room | 6.9 to -7.0 | 8.8; 11.1, 11.4 in front of z -4.2 | 7.0 to 7.8 wide, 2.30 high (2.24 under a beam) |
| Its doorway to the cockpit | -7.0 | 8.8 to 11.1 | 1.30 wide, 2.30 high |
| The cockpit | -7.0 to -12.0 | 8.8; 11.4, down to 10.55 at the dash | 6.8 to 4.6 wide, 2.6 to 1.8 high |

What stands in them:

* **The back room**: the power plant in the middle, the tall console on the left, a panel beside the door on each side of the
  wall.
* **The galleries**, each: three lockers, a crate with ammunition on it, two racks of five guns, two pieces of stores. Beside a
  crate 1.08 m are free. The left one is the walkway, 1.05 m wide for people at its narrowest (z -2.2, over the well). The
  right one ends at two barrels. Behind them the floor over the right leg's well goes on under the stairs as a ledge that
  only a jump reaches, closed off at z -0.4, where the stairs come down to a man's head.
* **The gunner's room**: the long desk across the nose, the gunner's seat, two seats a side, two crates with ammunition.
* **The crew room**: two bunks, three consoles with a seat, the map table, lockers, railings round the stairs' opening.
* **The cockpit**: five consoles under the windscreen, the pilot's seat, two rows of two behind it.
* **Lamps**: 20, hung from the ceilings.

### Its light

A lamp of the game's casts no shadow, so it shines through walls and decks. The hold, the main deck and
the upper deck therefore have a light buffer each with that deck's lamps alone (`level_scene::lamp_buffer`,
22 lamps in all, `props::lamps`), and the map's sun is swapped for a weak light of the rooms' own by the
swap that lights a level's indoor scenery (lamps.wgsl `indoor_swap`). A prop is lit by the buffer of the room it
stands in. The outside has the map's own lights, as a level's placed ship.

The lamps stand where the design has them. How strongly each shines is a fit: the design was drawn in
Blender, whose lamps fall off otherwise, so each lamp was photographed alone in Reloaded from the design's
twelve camera places and the strengths solved for the least difference from its pictures. With the furniture in,
the middle brightness of a view is 0.73 to 1.11 times the design's.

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
  hole on the stairs hangs up to 13 cm in front of a tread and nothing flies between two treads. The walkway's steps'
  slope begins on the deck, half a step in front of the first one. The two risers up onto the landing legs' wells are met
  by an upright wall up to 10 cm behind what is drawn.
* **The furniture**: each prop its archetype's own collision surface, the one it has on its own level, placed, turned and
  sized with it. It is coarser than what is drawn, as it is there. The railings' archetype has none. Nothing of it breaks.
* **For people alone** (a blocker, as the levels' objects have), upright walls that a jump doesn't get over, 10 cm higher than
  that takes on level ground, for a ship that leans (`walls::OUT_OF_REACH`). The arena moves a body level
  and sweeps it at the height of its feet, and a fall isn't swept: whoever jumped over a low wall, or out over the foot of a
  wall that leans out, would come down behind it. So these stand
  * along the hull's walls, at the least such a wall leaves from the floor to 2 m over it (`Walls::hold_along`);
  * round everything that stands on a deck and round the gun racks: on the main deck as high as a jump from the walkway or the
    stairs reaches, or as high as the hull leaves room for where it comes in toward the nose, 2 m at least;
  * across every gap that is less than 0.95 m wide between two things, side by side or corner to corner, and between a thing's side
    and the wall of the ship's it faces (`furniture::fences`, `to_the_walls`): a jump pressed a body into gaps a little narrower than
    it is, 0.69 to 0.84 m, and it didn't get out again. 0.95 is what one takes that stands upright in a ship leaning 6 degrees. A gap
    to a wall is closed only as deep as it is where the wall is nearest. So some stay open: where the wall slants away from there
    (behind the crew room's front bunks, from 0.24 m to 0.57), where it touches the thing's side at one end (a gallery's front
    lockers, 0.18 at the other) and past a corner (0.17 to 0.81 m, the widest beside the cockpit's second row of seats). No jump of
    the searches ended in one ("Verified");
  * beside the walkway's steps on the hull's side, and across the ledge under the stairs;
  * under the ramp's two edges, from the ground up to it (`ramp::sides`). The ramp is a sheet, and the arena asks for the underside of
    a floor at the middle of a body: where it is 0.5 to 0.95 m over the ground, whoever came from the side walked in and stood with the
    ramp through his middle. One of the squad who crouched there was thrown out under the hull, 2.7 m in a fifth of a second.

  The stairs' rails and the railings round their opening hold people too, a metre high as they are drawn: a jump takes one
  over them, and off the stairs' open side he comes down in the back room.
* **No slide**: the hold's floor and the ramp carry the game's slide flag, on which whoever moves is soon
  carried down. Here they don't have it.
* **A thrown grenade** is swept against the ship (`into_ship`, the caves' rule, play_grenade.rs `into_rock`), and
  in a corner it is held short of the second wall (`held_in`). On the levels it moves its whole step and is pushed
  out of a wall it ends close to, and ceilings aren't looked for: a full throw would go through the ship's walls,
  14 cm thick or a single sheet. A Roller meets the ramp, the steps and the stairs this way, and its walls by its own
  sweep.
* **At a ceiling** a blast's effects and scorch, and blood, are put on the floor of the room (`under_the_deck`). The ground
  for them is looked for from half a metre over them, on the levels too, which is over the ceiling there: a Molotov thrown in
  the crew room breaks on its ceiling, and it burned on the ship's roof.
* **Close to a wall** a shot and a grenade leave from its near side (`in_reach`): a gun's muzzle and a throwing
  hand reach 0.5 m past a body, so without this whoever stood at a wall shot through it, into the next room or out
  of the ship. On the levels it is so at every thin wall.
* **A jump** is held under the ship's ceilings as one in a cave is (`ceiling_over`, play.rs `under_rock`): the
  upper deck is lower than a jump is high. The ceiling is looked for over the body's middle and over eight points round it,
  both where it is and where it goes, but for those on the far side of a wall or a prop (`ship_rooms::ceiling`). The lamps are
  solid, so under one a jump is cut short.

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
ships do (`ship_rooms::stand`). Its rooms are made for a lean of 6 degrees at most, and checked for as much (`MOST_LEAN`): where
the ground gives it more, the log says so. The ramp is turned down until its foot meets the ground (`ramp_turn`), 22
degrees on level ground and 29 at most. The game's own clip stops at 16 ([doors-and-gates.md](doors-and-gates.md)),
where the foot hangs 0.4 to 1 m over the ground under the levels' ships.

It wants 54 x 37 m of open ground, level, dry and empty between its feet: nothing of the map's is cleared away, and
a tree on the spot grows through its rooms (sdm_e10 at 85,85 has one). Places on the deathmatch maps where nothing of the map's
cuts its hull and its ramp can be walked to (a search over all of them, every 4 m and eight ways round):

| Map | `BF_TROOP_SHIP` | |
|---|---|---|
| sdm_e40 | `-8,148,180` | level; `BF_START=6` is 14 m before the ramp, `BF_START=5` and `7` beside it; the map has hundreds more |
| sdm_m03 | `188,12,180` | it leans 2 degrees; `BF_START=14` is under it |
| sdm_e10 | `76,92,225` | level; `BF_START=7` is 8 m before the ramp, in high grass |

sdm_e01, sdm_e34 and sdm_m07 have none. sdm_e13 wasn't searched: its wide level ground is the bed of its lava, and whoever walks up
a ramp there burns.

Which way it is turned counts for the ramp's light too, which is the map's: turned 270 on sdm_m03 the ramp faces away from
both of that map's lights, whose ambient light is none, and is black.

### The squad beside it

The AI knows nothing of the rooms ("Not done"): a squad follows Tex about on the ground under them. What it knows is the way round
the ramp (`ship_rooms::ramp`, asked for by play_avoid.rs `steer_with` through play_troop_ship.rs `round_the_ramp`,
[steering.md](../nav/steering.md)). The ramp comes down over whoever walks under the hull. At z -7.9 it meets his head, square on,
so he doesn't slide off it, and the AI's feelers don't see it, as they are rays at the height of the hips and pass under it. The squad
that had waited below while Tex was aboard ran on the spot there, all three, for as long as he stood in front of the ship. The other
trap was beside the ramp: whoever faced it had its low part ahead of him, his feelers turned him back and his way in again. On a level
the routes' stuck rule got him out of either after some seconds; the flat test floor has no world points, and so no such rule.

* Whoever is on the ground, with the ramp between him and where he goes, is led round it by its corners, the shorter way, 0.9 m from
  its sides.
* To one who is over the ramp, in the cockpit say, he goes as near as he gets on the ground, 1.9 m at most, or up the ramp from in
  front if that is nearer. A follower stands still within 2 m.
* His feelers leave the ramp out of what they meet. Everything else round the ship they see: the legs, the wheels.
* Whoever comes to the ramp from in front, after one who is aboard, goes up it as he did. His feelers still take the ramp for a wall
  there, so he can run on the spot at its foot for some seconds before he goes up ("Not done").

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
* Out of the way of a body: one barrel and the crew room's chair stand 15 cm from the design's places, and the power plant is 6 %
  smaller and 20 cm farther back, against the rear wall. The ways round it, and between the chair and the map table, were 0.91 and
  0.92 m wide, too narrow in a ship that leans.
* The four lamps over the crew room's aisle hang 1 m further out, over the bunks and the stairs: they come down to 2.04 m
  over the deck, into Tex's head.
* One of the design's 23 lights is left out: the fit gave it nothing. So is the glow of the consoles' keys.
* The lockers and the desk look lighter than in the design's pictures, which show those materials darkened, and with shadows.

As in the design, a few props reach into the walls that slant over them, the lockers' tops the farthest (0.26 m).

### For another ship

`viewer/src/ship_rooms.rs` holds what any ship of the game's can be given rooms with. A ship's own module (as
`troop_ship.rs` is) has its numbers: where its rooms are, what its hull's materials are called, its props' rows, its lamps. It
goes through these steps:

1. **The hull**: `triangles` and `pieces` tell its drawn triangles apart by the welded piece they belong to;
   `skin::Skin::of(triangles, heights, lengths)` says how wide it is inside.
2. **The rooms**: a `walls::Walls<L>`, `L` being whatever the ship tells its rooms and finishes apart by. `Loft` is a room's
   outline along the ship, held inside the skin (`Loft::inside`); `walls`, `floor`, `strip`, `end` and `rib` build on one,
   `face` and `slab` add anything else that is flat, `cell` marks the space a room takes. A `Look` says how a face is drawn and
   what it stops. `hold` and `hold_along` keep people from somewhere: upright and higher than a jump, or somebody gets behind
   (above).
3. **The cuts**: `clip::less_all` takes that space out of the hull's triangles, drawn and solid.
4. **The furniture**: rows of `furniture::Prop` (a `Kind` names the mesh, the archetype whose collision it has and the levels to
   read them from). `Stock::read(base, folder, kinds(&props))` reads them; `Stock::furnish(&props, ship, fence)` gives back what is
   drawn, by room and material, what is solid, and the walls that keep people off. `ship` is the triangles of the ship's own, solid
   ones and those that hold people: the gap to a wall that a thing's side faces is closed where it is too narrow for a body, but only
   as deep as at the wall's nearest place ("What it stops" says what that leaves open). `fence` is asked at
   every corner of what stands from which height to which one goes there. A way people are to go needs 0.95 m.
5. **On the map**: `stand` puts it on its feet, however much the ground makes it lean: play_troop_ship.rs warns past
   MOST_LEAN, and nothing holds it to that. `Arena::place_with_blocker(solid, blocker, matrix, ..)`
   makes it solid and gives its number, by which `ceiling`, `bounced` and `short_of` hold a jump, a grenade and a muzzle in it.
6. **Its ramp**, if it has one that comes down to the ground toward the nose: `ramp::sides(solid, ground)` are the walls that keep people
   out of its sides, for the blocker of step 5. For the AI `ramp::Ramp::of(solid, ground, ship, rooms)` knows it, `way` leads whoever is
   on the ground round it, and `holds` says which of a feeler's hits are the ramp.

What to know before:

* `Skin` and `Loft` are for a hull that is the same on both sides of its middle: a pod, an arm or a tunnel off to one side needs
  plain faces, or a map of its own.
* What walks in the rooms is `ship_rooms::body`: how broad and how high a body is, how far it steps and how it jumps. They are
  play.rs's numbers a second time, as the library can't reach that file; a test in play_troop_ship.rs fails when the two differ.
* A body is 1.9 m high to the arena whether it stands or crouches (play.rs BODY_HEIGHT), so nobody gets into a crouch way lower
  than that (the dropship's and Ship X's are to be 1.6 m, #988, #989) until a crouching one is lower.

What draws and lights the ship in bf_play (play_troop_ship.rs `Looks`, `room_lights`, `faces`,
`park`) is the troop ship's own, and a model to go by. It knows one ship at a time (`SHIP_OBJECT`, `RAMP`), which becomes a list when
a second can stand on a map. The checks in `troop_ship/tests.rs` (a body sent everywhere on foot and by jumps, grenades, shots, what
is seen through the ship) are a model to copy, not something another ship can call: this ship's places, its way through the rooms,
where one may step down farther and how one gets out by the ramp are written into them.

### Test hooks

* `BF_TROOP_SHIP=<x>,<z>[,<yaw>]`: parks the ship on the map's ground with its middle, between its legs, at (x, z),
  turned `yaw` degrees counterclockwise seen from above. At 0 its nose and ramp point toward -z, the ramp's
  foot 13 m in front of its middle. Prints where it stands, how it leans, its props, its triangles and how long it took. Any
  map; it goes with the map.
* `BF_TEST_SHIP_WALK=<x>,<z>,<y>[;<x>,<z>[,<s>]...]`, in the ship's own frame: the controlled character starts on the floor
  under (x, y, z) in the ship and from 1 s on (`BF_TEST_GO_AT`) runs to each place after it in turn, the camera behind him,
  standing there `s` seconds before he goes on. Prints each arrival, "stuck" when he comes no nearer for 1.5 s, each frame with
  a wall between him and the camera, and their count at the end. With no places he stands. Nothing lets him out of a wall or a
  thing he starts in. With `BF_TEST_GOTO` its other hooks work too (`BF_TEST_FIRE`, `BF_TEST_JUMP`, `BF_CAMERA_PITCH`).

### Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures, the baseline 0e16e09d (release 0.2.1). The ship stands on the flat
test floor (`BF_MAP=flat BF_TROOP_SHIP=60,0`) where no other place is given.

The rooms and what stands in them are as they were at 04290870. At that commit the ship was tested as a whole: the shots, the Frags,
the Rollers, "Close to a wall", the deaths, first person, the design's camera places and the pictures from outside below are that
test's. After it came the walls at the ramp's sides and the squad's way round the ramp. The unit tests, Tex's walks, the jumps, the
squad's runs, the schedules and the compares without the hook were made with those. The others' walks and the times are an earlier
build's.

* **Unit tests** (`cargo test --lib -- troop_ship ship_rooms`, `viewer/src/troop_ship/tests.rs`), each on a ship made up of flat
  plates, which needs no game data, and on the game's own, furnished, where the data is there. The numbers are the game's
  ship's:
  * Every drawn face of the rooms is inside the drawn hull, the nearest 3.0 cm from it, and every corner of a prop, 7.9 cm.
  * From 15 places in the rooms, 700 looks from each, nothing is seen through a gap or from behind, and the
    outside only by the glass and the ramp's mouth. From 40 places on a sphere of 40 m round the ship, 560 looks from
    each, nothing of the rooms is seen but through those two.
  * What stops a ray is what is drawn there: 1,500 looks from each of the 15 places (the rooms bare: a prop's own collision is
    coarser than its picture).
  * A body walks the whole way in and back. Wherever else it can get to on foot (a search, 3,471 to 3,478 places, made three
    times) it falls no farther than off the open side of the steps beside the door (1.4 m), stands in no solid, gets under no
    steps and can go back.
  * The same with jumps at 7.8 m/s, as fast as a player runs ([ground-speed.md](../play/ground-speed.md)), from every ninth place,
    15 and 60 steps a second: 3,539 places. A body that comes down outside the ship is wrong unless it jumped out of the hold, over
    the ramp, and so is one that hasn't come to rest after 10 s. Out of the hold means from its doorway too, but from no farther back:
    on level ground a dash gets over the ramp from there (z 3.07), and a run where the ship leans 6 degrees with its nose down.
  * The same in a ship that leans 6 degrees with its nose, its tail, its left or its right side down, 30 and 60 steps a second
    (`a_body_is_right_on_a_slope`): 3,367 to 3,590 places. This found the gaps now closed off ("What it stops"): a run's jump pressed
    a body in behind the lockers, the front bunks or the last console, from 2 degrees on. In the game one such jump, along the wall
    to the cockpit, ended at the mouth of the gap. From every place, at 2, 4 and 6 degrees, it is made by hand
    (`a_body_is_right_after_every_jump_on_a_slope`, 7 minutes): 3,453 to 3,618 places, none wrong.
  * The same with jumps from every place, standing and at 2.4, 4.8 and 7.8 m/s, 15, 30 and 60 steps a second, and at a dash's 8.7,
    30 and 60: 3,567 places in the game's ship, 6,139 in the made-up one, none wrong. It takes 16 to 20 minutes, an hour with builds
    running beside it, so it is made by hand (`cargo test --lib -- --ignored --nocapture after_every_jump`), when the rooms or the way
    a body moves have changed.
  * Whoever comes at the ramp from the side, every 10 cm along it, gets on it (22 ways), is held beside it (54) or walks under it (18),
    and never stands in it. Nor does one who comes down over its edge and turns back.
  * The AI's way round the ramp leads from 68 places round it to 7 others on the ground, and to within 2 m of a leader at 66 places
    over the ramp and on it: 4,964 ways, all gone. Straight on he is held at z -7.87.
  * The upper deck is 2.24 m high at its lowest over whoever walks there.
  * 1,800 Frags thrown from the 15 places at 33.4 m/s, the most there is (25.6 after a full hold and a runner's 7.8), go through
    no wall, and wherever on its way one went off, its blast would be on the floor under it (1,268 of them come close under a
    ceiling). In the bare rooms 68,880 at 19.6 m/s went through none once, at 15, 30 and 60 steps a second.
  * Every level a prop's row names has it, its mesh and its collision; the first choices are four.
* **The walk**, up the ramp, through the door, by the left walkway to the gunner's room, into the right gallery and back, up the
  stairs, through the crew room to the cockpit and back out (`BF_NO_SQUAD=1 BF_HELD_LOG=1 BF_SLIDE_LOG=1`, 720 frames; the
  others than the squad's four with `BF_TEST_SQUAD_SLOT=0.3,me,<type> BF_TEST_GO_AT=2.5 -- --test`):

  ```sh
  BF_TEST_SHIP_WALK="0,-15.5,-0.9;0,-4;0,0.5;0,3.3;-1.3,4.2;-2.55,5.35,0.4;-2.6,3.6;-2.6,2;-2.45,-2;-2.45,-6;-2.65,-13;-1.6,-14.6;0,-15.8,0.8;1.6,-14.6;2.65,-13,0.2;2.4,-7.4;2.45,-5.4,0.6;2.4,-7.4;2.65,-13,0.2;1.6,-14.6;-1.6,-14.6;-2.65,-13;-2.45,-6;-2.45,-2;-2.6,2;-2.6,3.6;-2.55,5.35,0.4;-1.3,4.2;0.3,3.9;1.4,4.3;1.45,6.3;2.6,6.4,0.4;2.6,-2.7;0.8,-3.5,0.4;0.2,3,0.6;0,-5.5;0,-9.6,0.8;0,-5.5;0.8,-3.5,0.4;2.6,-2.7;2.6,6.4,0.4;1.45,6.3;1.4,4.3;0,3.3;0,0.5;0,-4;0,-15.5,1"
  ```

  All seven get to all 46 places, and none sticks, falls or slides:

  | | Time (s) | Frames with a wall between him and the camera, and how far behind it at most |
  |---|---|---|
  | Tex | 35.3 | 9 of 515, 1.80 m |
  | Flint | 34.8 | 12 of 507, 2.13 m |
  | Brutus | 34.3 | 10 of 500, 1.94 m |
  | Hawk | 34.8 | 12 of 507, 1.88 m |
  | Shadoon (h_e904cfa4) | 42.7 | 8 of 603, 2.10 m |
  | Seer Priest (h_119e707c) | 44.3 | 12 of 627, 1.96 m |
  | Hunter Lord (h_fece10f9, at a walk, 1.4 m/s) | 126.3 | 15 of 1,858, 2.32 m |

  (Tex's with the last build, the same as before it.) Most are single frames at a quick turn ("Cameras"). In one to three of a
  walk, where the hook turns him through 90 degrees or more at once, the camera is past a wall (the one beside the door, the
  crew room's right one), and that one frame shows the wall's other side or what the hull hides there. The longer runs, up to
  eight frames of the Hunter Lord's, are on the stairs and at the top of the ramp, where the camera already, or still, stands in
  the room above and the edge of its floor hides the middle of him.
* **The walk on real maps**, each 46 of 46: Tex on sdm_e40 `-8,148,180`, sdm_m03 `188,12,180` and sdm_e10 `76,92,225`, 34.9 s each, and
  with the ship leaning 5.8 degrees on sdm_e40 `185,165,180`, 35.1 s. In the test at that last place Hawk (35.2 s) and the Hunter Lord
  (127.4 s) too.
* **First person** (`BF_FIRST_PERSON=1`, the same walk): a wall between the head and the camera in 0 of 509 frames with Tex.
* **Against the design's pictures**, from its twelve camera places (`BF_TEST_FREECAM`): the rooms and what stands in them are its
  own, but for "Against the design".
* **Shots** (`BF_TEST_SHIP_WALK=<x>,<z>,<y> BF_TEST_GOTO=<the same place> BF_TEST_FIRE=hip BF_TEST_SWEEP=1,9,45
  BF_CAMERA_PITCH=<p> BF_SHOT_LOG=1`: he turns right round as he fires): from eighteen places in all the rooms and on the ramp, level,
  0.7 down and 0.6 up: of 1,296 shots 1,228 hit the ship's walls, decks and furniture, 13 the ground past the ramp's sides, and 54 were
  still flying when their run ended. None went through a partition. One left the ship by the walkway's side wall, and 4 of 384 that were
  then aimed at that place: not a gap in the wall, but the arena's walk along a ray (arena.rs `ray_tri_where`), which leaves out a cell
  of its grid that the ray only clips. It is so on every map.
* **Grenades** (`BF_TEST_INV=Frag:9 BF_TEST_GRENADE_TYPE=Frag BF_TEST_THROW=1.0,0.4,3.5,0.4,6.0,0.4,8.5,0.4
  BF_TEST_SWEEP=1,10,45 BF_GRENADE_LOG=1`): from the same eighteen places 72 of 72 go off in the ship, or on the ground by the ramp,
  with their blast on the floor they are over; from four places at 60 fps, in an earlier build, 16 of 16. Every kind (`-- --test`
  for all of them: Frag, Molotov, Gas, Energy, Sonic, Light, Sentry) from the crew room, up and level, the cockpit and the back
  room, in an earlier build too, 28 of 28: a Molotov and a Sonic break on the crew room's ceiling and go off on its deck. One
  Frag thrown in the cockpit comes to rest on the lintel of the doorway to the crew room, 16 cm under the ceiling, and goes off
  up there: at (0.4, 11.24, -7.06) in the ship, y 11.09 in the world. The check of the logs first took whatever went off over
  11.05 for one on the roof, and was raised to 11.35 in front of z -4.2, where the ceiling is higher, for this one.
* **Rollers** (`BF_TEST_GRENADE_TYPE=Roller BF_TEST_THROW=1.0,0.1 BF_ROLLER_LOG=2 -- --test`): from eighteen places
  (the walkway and its well, the ledge, up and down the stairs, up and down the ramp, the hold, the crew room, the cockpit, the
  gunner's room, the right gallery, the back room, at a slant to the walls) none leaves but by the ramp, and none goes through a
  partition. The one in the cockpit comes to rest in its front right corner till it goes off.
* **Close to a wall**, as near as he gets to it (both sides of the door, of the hold's walls and of the one between crew room and
  cockpit, the rear walls, the hull's side in four rooms), level and 0.5 down: 360 of 360 shots hit it. 15 of 15 Frags stayed on its
  near side in an earlier build.
* **Jumps** (`BF_TEST_JUMP=<s> BF_MOVE_LOG=frame`) at a full run, Tex at 8.2 to 9.3 m/s before most of them: along the walkway, up its
  steps, at the ledge, the barrels, a locker, the power plant, the desk and the gunner's seat, up and down the stairs and over their
  rail across the back room, in the crew room both ways, through its doorway, at a bunk, out of the hold, into it and through the
  door. In all twenty-two, at 15 and at 60 frames a second, he gets on nothing that stands there and behind nothing, and is nowhere
  outside. He rises 1.24 m, as anywhere, but where a ceiling holds him: 0.96 at the walkway's upper end, 0.75 to 0.98 in the gunner's
  room, 0.21 to 0.51 in the crew room. Down the stairs from z 3.0 he is held under the lamp at (2.6, 4.0) while he passes it, flies on
  and comes down at their foot. In the test also 807 jumps at random on ways through all the rooms, at 15, 30 and 60 frames a second,
  and 211 in the ship leaning 5.8 degrees: he was outside only off the ramp's sides, and never on a thing or under a floor.
* **Deaths** (`BF_TEST_DIE=2.0`, and by his own Frag at a wall with `BF_TEST_HEALTH=5`; `BF_RAGDOLL_LOG=1 BF_RAGDOLL_CORES=1`): in
  twenty-seven deaths, in every room, in the doorway, on the ledge, the stairs, the steps and the ramp, Tex's body stays in the room and
  lies on its floor (on the stairs it was still sliding to their foot as the run ended).
* **The squad beside it** (`BF_TEST_FULL_SQUAD=1 BF_GAIT_LOG=1`). "On the spot" is a mate who isn't idle and gets less than 0.4 m away
  in a second or more.
  * Tex goes through the ship to the cockpit, out again and straight on to (0, -22): all three come round the ramp, stand at its foot by
    18 s and are 9 m from him at the end. At 04290870 they ran on the spot under it from 16.3 s to the end. When he walks away from
    there and back past the ship they come along, as they did.
  * He goes to seventeen places in the ship, on, under and beside the ramp and by the legs and wheels, and stands there: nobody on the
    spot.
  * He walks at random round, under and through the ship, 80 s at a time. On the spot, all three together: 5.9 s in 16 walks on the
    flat floor (at 04290870 31.1 s, 29.8 of it at the ramp), none in 5 on sdm_e10 (22.9) and 1.0 s in 4 on sdm_e40 (3.8). None of
    what is left in these walks is at the ramp: on the flat floor it is at the nose wheels, whose collision is the game's own, on
    sdm_e40 at a leg that stands on his route ("Not done").
  * He walks up to the cockpit with the others close behind, 6 runs: in one of them Flint ran on the spot at the ramp's foot for 4.2 s,
    two mates standing there already, before he came free by himself.
* **From outside**: ten pictures from all sides, above and below show nothing of the rooms but through the glass and
  the ramp's mouth.
* **Without the hook nothing changes.** Against the baseline: e10 and sdm_e10 with their own parked ships (walked
  up to, shot at, a Frag thrown in, and inside their holds), sdm_e34 with three bots, m03_a and the flat floor, seven runs of 1,420
  frames in all: the state logs differ in entity ids alone, and in six of the seven no frame differs. In the seventh, sdm_e10 walked up
  to, one to three single pixels were off in 43 of 200 frames, the state logs being the same. It was then run again, 7 times with the
  build before the last one, 6 with the last and 14 with the baseline, and none of them showed that again: all 13 matched the baseline to
  the pixel. What made it isn't traced. (One of the baseline's own runs differed from its others in another way: from 4.3 s on, over the
  whole picture, with only the HUD's part of the state changed.) The
  schedules hold the same 781 systems in the same order (`BF_SCHEDULE_DUMP=1`); with the ship one more, `park` (OnEnter(Playing)), and
  with the walk its reset (OnEnter(Playing)) and `walk` (Update).
* **Times.** Parking the furnished ship takes 0.22 s, once, as the map starts (the middle one of 22 runs on the flat floor, 0.19 to
  0.38; up to 0.5 on the real maps, and 1.3 while the PC was busy). Its own archive is read in 60 to 80 ms of that, its props' four
  beside it without a wait. It is 25,777 triangles (hull 3,330, ramp 116, hold 50, lining 62, rooms 3,506, glass 5, furniture
  18,708), its collision 11,412 and 3,820 for people alone. Frame times (sdm_m03, `BF_TEST_SETTINGS=vsync=false BF_FRAME_TIME_LOG=1`, no
  capture, the middle frame of 22 s) were measured with the rooms still bare, twice: 4.7 and 5.0 ms without the ship, 4.7 and 4.9
  beside it; in the crew room, the left gallery and the back room 4.6 to 4.8 the second time, and 6.5 to 6.8 the first, with builds
  running beside it. With the furniture in they are still to be measured.

### Not done

* The rest of #983: flight and landing, floors that move with whoever stands on them (#978), the door and the ramp
  moving, sitting in the seats, the gunner's guns, damage.
* **Frame times with the furniture in**: they were measured with the bare rooms only ("Verified").
* **The ship's lamps light a character outside it too**, one who stands close to the hull: they join the level's as outdoor lamps,
  the only ones characters take, and a lamp knows no walls.
* **The walkway's steps at few frames a second.** What holds a body there is a slope of 42 degrees. At 15 frames a second, a
  capture's, a jump at a run goes 0.47 m up it a frame, and a body gets on a floor up to 0.5 over its feet. At a dash, 8.7 m/s,
  it would be 0.52, and he'd come in under the steps; so he would at a run on a ship that leans 2 degrees or more against them.
  From 16 frames a second on a dash gets on them too, on level ground.
* **One ship at a time.** play_troop_ship.rs knows the parked ship by one number (`SHIP_OBJECT`). It is taken back when the next
  map is built, not when one ends; nothing asks for it between the two today.
* **The AI knows no way through it**: the ship isn't in the map's navigation graph. A squad left to follow waits beneath the hull, as
  near to him as it gets; one who comes to the ramp from in front goes up it after him, at times only after some seconds on the spot, as
  his feelers aren't told of the ramp then. A route over the map's points can lead through
  one of the ship's legs, which costs a mate two seconds, till the routes' stuck rule finds him another.
* **The way round the ramp takes level, open ground for granted.** It is the shorter one whatever stands there: with a rock or a drop at
  that corner he isn't sent the other way. A point that lies under the ramp becomes the nearest place beside it, up to 2.1 m off, which
  one who must come closer than that never reaches. One on a mound half a metre high under the hull counts as aboard and isn't led.
* The hand-placed ship isn't in the map editor, and the editor's changes to a map's lighting don't reach the rooms'
  own lights.
