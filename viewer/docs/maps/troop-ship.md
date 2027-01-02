*Part of [maps/](README.md).*

## The Atlas, the troop ship with rooms inside (#983, its first part)

The troop ship parked on e10 and sdm_e10 (type h_1e50b5e0) has one space inside: the hold at its ramp,
which ends at a wall with a picture of a door on it. Behind that wall the hull is empty, and its
windscreen is painted on. Reloaded has a second one with rooms behind the door: a back room that goes on
into an engine room as high as both decks, a walkway to a gunner's room in the nose, stairs, a crew room
with a balcony over the engine room, and a cockpit, furnished with the game's own props. Its name is the
**Atlas**, for players "Atlas troop ship" (the product owner's; the game has none for it). The rooms are
Reloaded's own, to #983's design (approved by the product owner; the model, plans and pictures are in
`todo/975-troop-ship-interior/`). The engine room, the balcony, the crew room's height and the steps down
from the door are what they asked for once they had walked through the first ones (plan and pictures in
`todo/983-troop-ship-rooms/round3/`), and so are the panels and the consoles on its walls, where the design had
racks of guns and ammunition ("Against the design").

This is the ticket's first part: the ship stands parked, its legs and its ramp down and its door open,
and people walk through it. The map editor places it, as many as a map wants, and the map files keep it
(#1016: [editor.md](../editor.md), "Ships"); the test hook `BF_TROOP_SHIP` parks one on any map. The levels' own
four ships stay as the game has them, and a map without the Atlas is as it was: no file is read for it, and
nothing of it is drawn, lit or solid. Hold E (pad X) at the centre pilot seat to fly. See [large aircraft](../play/vehicles.md#large-aircraft)
for controls and checks. The pilot starts six lift jets and a single large blue tail exhaust (#983).
The lift pairs beside the nose wheel, below the rear belly and under the wing roots keep blowing at
idle. The shared #982 lift-jets design (lift.py, Atlas row) places the six collars, steel
vanes and recessed throats. Their pairs sit at z -17, 9 and 14.5 m. The tail plume starts
inside the duct at z 22.6 with the glow at its mouth. Check from below in free look after
climbing with W. The rear camera check uses
`BF_TROOP_SHIP=60,0` and the [engine check](../play/vehicles.md#large-aircraft-sound).

The pilot presses G to toggle the nose wheels and skids; the side legs fold into their wells
under the walkways, clear of the rooms. R operates the ramp and inner door independently, using
the same sequence as the wall panel. Both keys work in flight and on the ground. See [pilot gear](../play/vehicles.md#pilot-ramp-and-landing-gear-1043)
for the timing and flight checks. The inner door has its own panel sequence (#1043).
Nobody sits in its
seats and the AI knows no way through it: "Not done", below.

### Ramp panel (#1043)

Stand by the wall panel on the back-room side of the hold door (x 1.36, z 2.98). Tap E
or controller X. The ramp rises in 1.47 s, then the two halves of the original door picture
slide together. Tap again to open the door before lowering the ramp. A press during movement
reverses it. The panel's existing square is green when open, red when shut and blinks
while moving or waiting. Only its original glow texture changes tint. The four corners
of material h_0d0b1e6d are about 15 cm apart on the assembled panel. The room's other
panels keep their original materials. The switch leaves the wheels and skids alone. Each ship has its
own control.

The entrance starts open. The same use button at the seam from inside the hold lets someone
out if the door is shut. There is no exterior switch. An empty parked ship reopens after a panel closure.
The panel works with the gear up or down, including after the pilot shuts the ramp with R.
When the hull sits low, the ramp uses the editor's foot test to stop at the ground.
Checked with the flat-map panel sequence and pilot controls in the flight checks.
The panel checks living player and squad positions before moving the ramp or shutting the
door. The leaves have two-sided metal collision. Their 0.75 s travel, the reach,
blink rate and clearance margins are Reloaded estimates. The safety check
uses a conservative box around the ramp sweep and a deck envelope to estimate occupancy.

Checked on flat with `BF_TROOP_SHIP=60,0`, `BF_TEST_SHIP_WALK=1.05,4.1,3.9;0.5,2.9`,
`BF_TEST_GO_AT=99`, `BF_TEST_KEYS=2,e,1;6,e,0.4` and `BF_TEST_VB=6,9,0.25;6,10,0.25`.
At 15 and 60 fps the panel closed and reopened the ramp and reversed it during travel.
The original diamond turned green and red. The legs stayed down. At 15 fps a walk from
(0.45, 4.15) to (0, 1.3) stopped at the closed door and continued on opening. Starting
at (0.5, 3.26) held the door open until the character moved away.

To look at it by hand, in the map editor (`-- --edit`, O, the group "vehicles") or with the hook, on the flat test
floor or on a real map, its ramp 17 and 14 m in front of the start:

```sh
BF_MAP=flat BF_TROOP_SHIP=0,-30,180 cargo run --bin bf_play
BF_MAP=sdm_e40 BF_START=6 BF_TROOP_SHIP=-8,148,180 cargo run --bin bf_play
```

The code is in four places:

* `viewer/src/troop_ship.rs` with `rooms`, `engine_room`, `props` and `tests`: this ship, its measures, its furniture's list, its
  lamps.
* `viewer/src/ship_rooms.rs` with `skin`, `walls`, `clip`, `furniture`, `body` and `ramp`: what any ship of the game's can be
  given rooms with ("For another ship", below).
* `viewer/src/bin/`: `play_troop_ship.rs`, its hook's name, its light and its colours; and for this one and the Phoenix
  ([phoenix.md](phoenix.md), #982) `play_ship_kit.rs`, what all ships of a kind on a map share (meshes, pictures, furniture, collision),
  made ready once on a thread; `play_ships.rs`, standing, drawing and lighting each, and what the game asks about a ship; and
  `play_placed_ships.rs`, the map editor's and the map files' side.
* `viewer/src/arena/anew.rs`: a ship's collision put into the arena, and taken out of it again when it goes or stands anew.

### What comes from the player's files

No mesh, picture or list of the game's points is in the repo. For the first one on a map the ship
is read from sdm_e10's archive (the smaller of the two levels that have it) and built (`Files`,
`Ship::build`):

* **The hull and the ramp**: both meshes and both collision surfaces, posed by the ramp's own hinge.
* **The rooms' walls and ceilings** follow the hull's inner shape: `skin::Skin` is a map of how wide the
  drawn skin is at every 5 cm of height and 10 cm of length, made from the mesh each time, and
  `walls::Loft` draws each room's outline inside it, 5 cm clear at least. No one piece of the mesh is the skin
  from end to end: the biggest ends at z 7 with a plate across, and behind that the lower stern and, over it and
  farther back, the tail boom make the hull. So there are three maps, one for each stretch (`skin::Stretches`,
  `troop_ship::Hull`). The rooms' own measures (decks, stairs, door, ribs) are plain numbers of ours in
  `troop_ship/rooms.rs` and `troop_ship/engine_room.rs`.
* **What is done to the hull's mesh**, told apart by its welded pieces: the biggest is the outer skin, drawn
  as it is, except the windscreen's middle plate, which is glass here. The piece the door's picture belongs
  to has the hold in it: its ceiling comes down from 9.42 m, under the upper deck, to 8.66 over the slope and to
  8.16 over the landing, with a beam across it at the step, and its door's two inner leaves are slid behind the
  outer ones, 1.54 m wide and 3.96 m high. Whatever else passes through a room (that plate across the stern, the
  front ends of the lower stern and of the tail boom, the legs' arms, pipes, all hidden inside the hull) is cut
  away there. The boom is open underneath at its rear end, and what stood in the way of a look in there is among
  what is cut: a wall across it behind the engine, with the skin's own picture, closes it (`tail_wall`).
* **The pictures** on our walls, floors and doors: the hold's own wall plates (h_f2f22203) and the hull's
  trim (h_ff111bc0), which is on the boards round the panels and behind the bunks and the lockers too. The ribs and the
  cockpit's dash are a plain dark grey; the edges of the stairs and the steps, their rails and the door frames are a plain yellow.
* **The furniture** is 101 of the game's props (`troop_ship/props.rs`). No level has them all: they are read from four other
  levels' archives (m08_a, m08_b, mp8 and e34) by the loader made for the hummer's cab (#984, `viewer/src/bf/props.rs`), on
  a thread of their own while the ship is built. Each row names one or two other levels that have the prop, for a player
  whose first one can't be read; one that none of them gives is said in the log and the ship goes without it. Each is
  drawn with its own materials: the desk's and the consoles' screens show the game's scrolling map (h_f43e3c80), which the
  crew room's table has too, to the design. The lamps' faces are a plain warm white that takes no light. Of one, the console wall
  (h_0d34e840, 4.7 m long: two consoles side by side with a flat cabinet at each end), only a section is put down in each place
  (`furniture::Kind::part`), its mesh and its surface cut alike.

### The rooms

In the ship's own frame: x to the right, y up, the nose at -z; it stands with the ground at y -0.9.
Measured in the finished collision from the game's hull:

| Room | Along z (m) | Floor and ceiling (y) | Width, height |
|---|---|---|---|
| The ramp and the hold (the game's own) | -13.5 to 2.8 | the landing 3.85; 8.66, from z -3.4 on 8.16 | 3.56 wide |
| The door | 2.8 | 3.85 to 7.81 | 1.54 wide, 3.96 high |
| The landing behind it | 2.9 to 4.2 | 3.9, three steps down to 3.5 up to z 4.8; 8.2 | 3.8 wide, 4.3 high |
| The back room | 2.9 to 6.9 | 3.5; 8.2 | 8.5 to 9.8 wide, 4.7 high |
| The engine room | 6.9 to 10.8 | 3.5 in a lane 4.0 wide up to z 9.45, 3.75 beside it and under the machines; under the balcony 8.2, behind it 11.85 | 9.3 to 8.8 wide, for people 6.4 to 5.75 in front of the machines; 4.7 high under the balcony, 8.1 behind it |
| The engine's bed over its rear wall, which nobody gets to | 10.8 to 14.1 | 7.0; 11.85 | 6.9 wide, 4.85 high |
| The left walkway | 2.9 to -13.7 | from the back room's 3.5 seven steps up to 5.3 over the landing leg's well (z -3.4 to 3.4), five down to 3.9; 8.2 up to z -3.4, then 8.7 | 2.6 to 3.0 wide, 2.9 high over the well, 4.8 in front of it |
| The right gallery (lockers and stores; a dead end, reached past the gunner's room) | -4.6 to -13.7 | 3.9; 8.7 | 3.0 wide, 4.8 high |
| The gunner's room | -14.2 to -19.8 | 3.9; 7.0, down to 6.0 in the nose | 7.2 wide, 4.7 in the nose; 3.1 high, 2.2 in the nose |
| The stairs (19 steps, 32 degrees) | 6.35 to -1.4 | 3.5 to 8.3 | 1.68 wide |
| The crew room | 6.9 to -7.0 | 8.3, three steps up to 8.8 at z -3; 11.1 where the roof is lowest (z -1.75 to -0.75), up to 11.8 at the rear and 11.65 in front | 7.0 to 7.8 wide, 2.8 to 3.5 high |
| Its opening to the balcony | 6.9 to 7.1 | 8.3 to 11.25 | 3.8 wide, 2.95 high |
| The balcony | 7.1 to 8.8 | 8.3; 11.85 | 7.9 wide, 6.7 for people; 1.6 from the wall to the railing; 3.55 high |
| The crew room's doorway to the cockpit | -7.0 | 8.8 to 11.45 | 1.30 wide, 2.65 high |
| The cockpit | -7.0 to -12.0 | 8.8; 11.6, down to 10.55 at the dash | 6.8 to 4.6 wide, 2.8 to 1.8 high |

How high the upper deck can be is the hull's doing: its roof comes down to 11.15 over the crew room's middle (z -1.8 to -1.2), and
is at 12 in front of z -3.5 and at 11.9 over the balcony. So the floor lies at 8.3 behind z -3.35, and in front of that, where the hold's
slope is under it, at the cockpit's 8.8. The ceilings below come down with it, and the back room's floor lies three steps under the
door, as low as the belly lets it. The engine room ends where the belly climbs: the lower stern's rear wall is at z 13 at the floor's
height and at 10.8 under the boom.

What stands in them:

* **The back room**: a panel beside the door, which is to become the ramp's switch (#1043). The rest of it is free, 7.9 m from the
  door's wall to the engine room's rear wall.
* **The engine room**: in one row against its rear wall the power plant, on its left the tall console and on its right two power
  cells, 4.9 m from the foot of the door's steps, with nothing in between. Along each side wall, where the hull bulges out and nobody
  gets to, a console in front of the rib and a cabinet behind it. Over the rear wall, in the tail boom, the main engine: a block of
  machinery (h_1adfd40a) with two ribbed ducts through it that end in mounts at the hull, behind a railing.
* **The balcony**: a railing, 1 m high, and a console on each side of the opening, its screen let into the wall. Its desk stands
  11 cm out.
* **The galleries**, each, all of it at the hull: three lockers, between them a cabinet with a lit strip and slats up to 2.75 m, a crate and
  over it a panel on the wall, closed on the left and open with a red screen on the right. The hull leans in over the two lockers in front.
  Their tops are at it, and boards close off what is open behind them lower down, up to 0.38 m. On the left a barrel stands before the walkway's
  steps, on the right a fuel can and a gas cylinder. Beside a crate 1.43 m are free. The left one is the walkway, 1.4 m wide for people
  over the well. The right one ends at two barrels. Behind them the floor over the right leg's well goes on under the stairs as a ledge
  that only a jump reaches, closed off at z -0.4, where the stairs come down to a man's head.
* **The gunner's room**: the long desk across the nose with a console on each side of it, turned to the gunner's seat, two cabinets on the
  wall behind it, two seats a side.
* **The crew room**: two bunks, one in its higher front part, three consoles with a seat, a panel on the rear wall beside them, the map
  table, lockers in the corner beside the opening to the balcony, railings round the stairs' opening, a cabinet on the right of the cockpit's
  doorway. The bunks stand straight, as the steps across the room and its walls do, and the panel at their back has its top at the hull. That
  leans in over them, and in front it runs at a slant, so what is behind the panel, 0.5 to 1.2 m at its foot, is closed off with boards
  (`rooms::BUNKS_BACK`), and so is the 0.14 m behind the lockers.
* **The cockpit**: five consoles under the windscreen, the pilot's seat, two rows of two behind it, two consoles along each side wall
  beside those, three quarters as big as in the game, and a cabinet on each side of the doorway.
* **Lamps**: 26, hung from the ceilings where nobody's head gets to them: in the crew room's rear part over the bunks, the stairs and
  the consoles, over the walkway out at the hull. The two of its front part are let into the ceiling.

### Its light

A lamp of the game's casts no shadow, so it shines through walls and decks. The hold, the main deck and
the upper deck therefore have a light buffer each with that deck's lamps alone (`level_scene::lamp_buffer`,
29 lamps in all, `props::lamps`), and the map's sun is swapped for a weak light of the rooms' own by the
swap that lights a level's indoor scenery (lamps.wgsl `indoor_swap`). A prop is lit by the buffer of the room it
stands in. The engine room and its balcony are one space with the back room, so they are in the main deck's buffer.
The outside has the map's own lights, as a level's placed ship.

Each ship on a map has buffers of its own, as its lamps are where it stands.

The swap knows the map's suns by the way toward each and its colour, which are written in the rooms' buffers as the ship is parked. The
map editor's lighting page and a map file's own lighting set others later: then they are written again (`Sunlit`, `follow_the_suns` in
`play_ships.rs`), or the map's sun would shine into the rooms.

The lamps stand where the design has them. How strongly each shines is a fit: the design was drawn in
Blender, whose lamps fall off otherwise, so each lamp was photographed alone in Reloaded from the design's
twelve camera places and the strengths solved for the least difference from its pictures. With the furniture in,
the middle brightness of a view was 0.73 to 1.11 times the design's, before the decks and the ceilings moved and the
lamps with them. The engine room's eight are set by eye: a warm glow over the main engine's bed, a cool light above it, blue
at the tall console and the power cells, and three that light the way under the balcony and on it. A view of it is about as
bright as one of the other rooms.

The characters are lit by the level's lamps as they walk, not by the walls' buffers (`lamp_characters` in `play.rs`), and in the
same way by the ship's, at 0.12 of their strength (`Indoor::characters`, a value of ours: in full they'd make a
character 2 to 4 times as bright as he is). Each ship has those in a list of its own (`Ship::lamps` in `play_ships.rs`), which goes where it
goes and ends with it. None of them is among the level's lamps: from those the light of the level's scenery is made, and of what the map
editor puts down, which would keep it when the ship is moved or deleted. On the flat test floor and the maps made in the editor, which are no
levels, a ship's lamps light them beside the floor's own lights. What the editor puts into a room takes that room's buffer for as long as it is
in there ([editor.md](../editor.md), "Indoor light and the shade").

### What it stops

The whole ship is one placed object in the arena (`Arena::stand`, the machinery of the map editor's scenery but
for a thing that is put in more than once), so characters, shots, grenades, corpses, decals and the follow camera
meet it as they meet a level's objects:

* **The hull and the ramp**: the game's own collision surfaces, cut away where they pass through a room.
  They are coarser than the drawn hull and stand as much as half a metre inside it, so round the windscreen,
  where that would stop a shot in the air over the dash or let it out of the ship, the drawn skin itself is
  solid (`OUTLOOK`), the glass with it. The glass is the game's glass (world material 19, `ship_rooms::WINDOW_GLASS`), so a shot at it has
  glass's sound and effect; it doesn't break.
* **The rooms**: every drawn face, met from both sides. Stairs and steps are the exception: what holds a body
  there is a slope through the middles of the treads (the treads would lift it 0.25 m at a time), so a shot's
  hole on the stairs hangs up to 13 cm in front of a tread and nothing flies between two treads. The slope of the
  walkway's steps, of the landing's and of the ones across the crew room begins on the lower floor, half a step in front
  of the first one (`walls::Flight`). The two risers up onto the landing legs' wells are met by an upright wall up to 10 cm
  behind what is drawn. The 25 cm up to the machines in the engine room are a step as any on a level.
* **The furniture**: each prop its archetype's own collision surface, the one it has on its own level, placed, turned and
  sized with it. It is coarser than what is drawn, as it is there. The railings' archetype has none. Nothing of it breaks.
* **For people alone** (a blocker, as the levels' objects have), upright walls that a jump doesn't get over, 10 cm higher than
  that takes on level ground, for a ship that leans (`walls::OUT_OF_REACH`). The arena moves a body level
  and sweeps it at the height of its feet, and a fall isn't swept: whoever jumped over a low wall, or out over the foot of a
  wall that leans out, would come down behind it. So these stand
  * along the hull's walls, at the least such a wall leaves from the floor to 2 m over it (`Walls::hold_along`);
  * round everything that stands on a deck: on the main deck as high as a jump from the walkway or the
    stairs reaches, or as high as the hull leaves room for where it comes in toward the nose, 2 m at least; in the engine room up to
    its ceiling, as the balcony is over it: whoever jumps over that one's railing is held in front of the machines and comes down on the
    floor. (Nobody is to stand on a thing of the game's: its edges stand right over its own walls, and where the ship leans a body that
    stepped off one ended inside it.)
  * across every gap that is less than 0.95 m wide between two things, side by side or corner to corner, and between a thing's side
    and the wall of the ship's it faces (`furniture::fences`, `to_the_walls`): a jump pressed a body into gaps a little narrower than
    it is, 0.69 to 0.84 m, and it didn't get out again. 0.95 is what one takes that stands upright in a ship leaning 6 degrees. A gap
    to a wall is closed only as deep as it is where the wall is nearest, and not at all for a wall that comes less than 3 cm round the
    thing's corner. So some stay open: where the wall slants away from there (up to 0.57 m, beside the gunner's room's seats), where it
    touches the thing's side at one end (0.44 m between the crew room's front bunks and the cockpit's wall, as the hull is at the bunks'
    corner) and past a corner (0.17 to 0.81 m, the widest beside the cockpit's second row of seats). No jump of the searches ended in
    one ("Verified");
  * beside the walkway's steps on the hull's side, across the ledge under the stairs, and in front of the main engine's bed, from the
    machines' floor to the ceiling;
  * over the left well no farther out than the walkway's steps, 3.5 m from the middle: at both ends of the raised floor the hull is 1.3 m
    wider, and a jump toward it pressed a body into the corner between its slanting wall and the one beside the steps, from where it
    didn't get back on foot;
  * along that ledge no farther out than 4.2 m from the middle, and across its front edge from there to the hull, which is wider there:
    its wall runs at a slant, and led whoever was pressed into it in a jump off the ledge's edge; he stepped up on that and was led off
    again, for as long as he pressed on;
  * under that ledge's front edge, 15 cm higher than its floor (`LEDGE_SILL`). Where the ship's nose is down its floor rises before
    whoever jumps up there: a body that got in over the edge at the top of its jump, its feet just a step under the floor, had it farther
    than that over them a few frames later, and fell through it to the ground under the ship;
  * round the stairs' opening in the crew room, 2 m high where its railing is 1 m: whoever came down on top of that would have his
    head in the ceiling;
  * in the cockpit, from the consoles along its side walls to the wall behind them: 0.7 m are left between the two, too narrow for a body,
    and a jump pressed one in;
  * under the ramp's two edges, 0.1 m inside them, from the ground up to it (`ramp::sides`). The ramp is a sheet, and the arena asks for
    the underside of a floor at the middle of a body: where it is 0.5 to 0.95 m over the ground, whoever came from the side walked in
    and stood with the ramp through his middle. One of the squad who crouched there was thrown out under the hull, 2.7 m in a fifth of a
    second;
  * over the ramp, beside its way in (`ramp::lead_in`), from 2 m over the ground up to the hull. The ramp is 3.7 m
    wide, and the opening it goes up through 3.3 m where a head on it gets as high as the hull's underside (z -9.7, 2.32 m up). Whoever
    came up more than 1.2 m beside the middle stood still there: a step up that would raise his head into a face over him isn't made
    (`Arena::clear`), and a face that lies flat is nothing to slide along. From z -11.1 to -10.1 the walls lead him in to the opening's
    edge, and on along that into the hold. Along the edge they begin higher and higher, up to the hull at the ramp's hinge (z -4.9), and
    so stay over the ramp: nobody who walks or jumps under the hull behind it meets them. Beside the ramp's low part somebody can:
    the outer ends hang over the ground there, 0.4 m beside the ramp. Whoever jumps within 0.75 m of its edge at z -11.5 to -10.5 is
    pushed aside, by up to 0.4 m, and where the ground is more than 0.1 m higher than under the ship's feet they stop whoever walks there.

  The stairs' rails and the balcony's railing hold people too, a metre high as they are drawn (`Walls::railing`): a jump takes one
  over them. Off the stairs' open side he comes down in the back room, and over the balcony's railing in the engine room, between the
  balcony's edge and the machines, 4.8 m down in the lane and 4.55 beside it. That costs nothing: a fall hurts from 5 m on, counted from
  where he last stood (`FALL_HURT` in play.rs). From the top of the railing, which a jump can come down on, it is 5.8 m at the most and
  costs 0.1 HP.
* **No slide**: the hold's floor and the ramp carry the game's slide flag, on which whoever moves is soon
  carried down. Here they don't have it.
* **A thrown grenade** is swept against the ship (`into_ship`, the caves' rule, play_grenade.rs `into_rock`), and
  in a corner it is held short of the second wall (`held_in`). On the levels it moves its whole step and is pushed
  out of a wall it ends close to, and ceilings aren't looked for: a full throw would go through the ship's walls,
  14 cm thick or a single sheet. A Roller meets the ramp, the steps and the stairs this way, and its walls by its own
  sweep.
* **At a ceiling** a blast's effects and scorch, and blood, are put on the floor of the room (`under_the_deck`). The ground
  for them is looked for from half a metre over them, on the levels too, which is over the ceiling there: a Molotov thrown in
  the crew room breaks on its ceiling, and it burned on the ship's roof. Where one is within that half metre the floor under it counts,
  however far down it is: in the engine room, which goes up through both decks, that is its own, 8 m under its ceiling.
* **At a leaning wall** they are put on the room's floor beside it (`ship_rooms::over_a_floor`). The hull's sides lean out
  over their feet, the walls over the wells by 1.9 m, and straight down from what goes off against one is the wall, too steep
  for a floor: the look for the ground went on through it, and a Frag against the hull by the walkway had its blast on the
  ground under the ship. The place is moved off such a face until there is a floor under it.
* **Close to a wall** a shot and a grenade leave from its near side (`in_reach`): a gun's muzzle and a throwing
  hand reach 0.5 m past a body, so without this whoever stood at a wall shot through it, into the next room or out
  of the ship. On the levels it is so at every thin wall.
* **A jump** is held under the ship's ceilings as one in a cave is (`ceiling_over`, play.rs `under_rock`): most of the
  rooms are lower than a jump is high. The ceiling is looked for over the body's middle and over eight points round it,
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
  the height of a character's head, and the Seer Priest's was over the upper deck's first ceiling, which put the camera
  on the ship's roof. It still is over the cockpit's.
* **First person**: the eyes are held 0.10 m (`OVERHEAD_CLEAR`) under the ship's ceilings the same way (`eyes_under_ceiling`, play_first_person.rs
  `place_eyes`). The Seer Priest's and Shadoon's stand 2.3 m over the floor:
  under the first rooms' ceiling, 2.3 m high, they looked out over it, at the sky and the hull's inside. The ceilings are higher now.
  Only at the cockpit's front and in a jump would their eyes still come through one; there they are held down, and nothing outside
  shows. The body stays as tall as it is, so more of a tall character's own model comes into his view there: the Seer Priest's hands
  and sleeves up to the middle of the picture, Shadoon's shoulder and arm over up to half of it.
* **In the cockpit, 2.8 to 2.3 m high where one walks, the follow camera stands close behind those two**: 0.4 m behind Shadoon, 1.75
  behind the Seer Priest, who fade and fill much of the picture. In the crew room, on the balcony and below it has its full distance.

### How it stands

The ground under its feet (the lowest corners of the hull's collision: the landing pads and the nose wheels)
decides how it stands: the plane nearest to the ground's heights there, so it leans with a slope as the levels'
ships do (`ship_rooms::stand`). Its rooms are made for a lean of 6 degrees at most, and checked for as much (`MOST_LEAN`): where
the ground gives it more, the log and the map editor say so. The ramp is turned down until its foot meets the ground (`ramp_turn`), 22
degrees on level ground and 29 at most. The game's own clip stops at 16 ([doors-and-gates.md](doors-and-gates.md)),
where the foot hangs 0.4 to 1 m over the ground under the levels' ships.

A hook's ship stands on the terrain, else on the highest floor there; one of the editor's on what it was put on. Both stand anew when the
ground under them changes, as a made map's own ground does after the start (`settle`, [editor.md](../editor.md), "Ships").
A hook's ship that has moved is stood again from the place under the middle of its soles (`berth_of`): its entity is off that place
by as far as the lean carries it downhill, and taken from there it crept down an 8 degree slope, 3.26 m in half a minute (#983).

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
the ramp (`ship_rooms::ramp`, asked for by play_avoid.rs `steer_with` through play_ships.rs `round_the_ramp`,
[steering.md](../nav/steering.md)). The ramp comes down over whoever walks under the hull. At z -7.9 it meets his head, square on,
so he doesn't slide off it, and the AI's feelers don't see it, as they are rays at the height of the hips and pass under it. The squad
that had waited below while Tex was aboard ran on the spot there, all three, for as long as he stood in front of the ship. The other
trap was beside the ramp: whoever faced it had its low part ahead of him, his feelers turned him back and his way in again. On a level
the routes' stuck rule got him out of either after some seconds; the flat test floor has no world points, and so no such rule.

* Whoever is on the ground, with the ramp between him and where he goes, is led round it by its corners, the shorter way, 0.9 m from
  its sides.
* To one who is over the ramp, in the cockpit say, he goes as near as he gets on the ground, beside it, 1.9 m from him at most, or up
  the ramp from in front if that is nearer. A follower stands still within 2 m of that place (`Ramp::beside`, asked for by
  play_follow.rs `chase_straight`, which is for maps without world points). Within 2 m of the leader himself, as on level ground,
  only two of them had room there, and the third ran on the spot behind them, up to 5 s.
* His feelers leave the ramp out of what they meet. Everything else round the ship they see: the legs, the wheels.
* Whoever comes to the ramp from in front, after one who is aboard, goes up it as he did. His feelers still take the ramp for a wall
  there, so he can run on the spot at its foot for some seconds before he goes up ("Not done").

### Who fits

By the drawn model's height, standing and running:

| | Height (m) | In the crew room and on the balcony (2.78 at the lowest) | In the cockpit (2.77 behind its doorway, 2.6 at z -8.5, 2.3 at the pilot's seat) |
|---|---|---|---|
| Seer Priest | 2.74, 2.64 | fits | his head is in the ceiling from z -7.5 on |
| Shadoon | 2.62, 2.72 | fits | from z -7.6 on running, -8.4 standing |
| Hunter Lord | 2.28, 2.36 | fits | standing he fits; running, 5 cm into the ceiling at the pilot's seat |
| Tex | 2.23, 2.14 | fits | fits |
| Red Hand, Terrorist, Militia, Shrikes, Marines | 2.04 to 2.10 | fit | fit |
| Flint, Brutus, Hawk | 1.90, 1.88, 1.70 | fit | fit |

The doorway to the cockpit (2.65 m) is 9 cm too low for the Seer Priest. The main deck, the walkway over the well (2.85 at the
lowest) and the door (3.96) are high enough for all. The door's 1.54 m is wide enough for every body;
only the drawn arms of the Seer Priest (2.0 m across) and the Hunter Lord (2.6 m) touch its sides.

### Against the design

What differs from the approved design, and why:

* **The upper deck is lower**, at 8.8 in front and 8.3 behind z -3.35 instead of the design's 9.0, and its doorway 0.6 m higher: the
  design's crew room was 2.08 m high and its doorway 2.05, under Tex's 2.23 m, and the hull's roof leaves no room above. The first
  rooms had it at 8.8 throughout, 2.30 m high; the product owner asked for more. The ceilings under it came down with it.
* **The back room lies three steps under the door**, 0.4 m lower than the design's, which gives it back most of the height it lost,
  and the ramp's way in stays as it was. The product owner's wish too.
* **The engine room and the balcony** aren't in the design: its back room ended at z 6.9, the power plant in its middle. They wanted
  more space to move, the engine farther back, and a balcony to look at it from.
* **The ground is at y -0.9**, where the ship's feet are, not at 0 as in the design's pictures, so the ramp is
  steeper than drawn there.
* The base, the shelf and the dash under the windscreen are as wide as the hull, so nobody walks round them.
* A sill leads from the hold's floor up to the back room's, 5 cm higher; the open door's frame is flush with the
  wall.
* The power plant is flatter, 0.5, 0.42 and 0.19 times as wide, high and deep as in the game, to stand at the rear wall in one row with
  the console and the cells.
* **Nothing in it can be picked up in the game**, the product owner's rule: the design's twenty guns on four racks, its four boxes and two
  cases of ammunition, a case among the left gallery's stores (h_e957126c, a pick-up on e01 and m08_a) and the gunner's two small
  crates, which had only ammunition on them, are gone. Where they were, and on the walls of the engine room, the balcony, the crew room and
  the cockpit, are the game's own panels, consoles and cabinets, from the archives the other furniture is read from: the ship's own two
  levels have none. What is left of stores, the crates, the barrels, the fuel can and the gas cylinder, is plain scenery on every level.
* Out of the way of a body one barrel stands 15 cm from the design's place. In the crew room things have moved by 0.05 to 0.45 m, with
  the stairs' head (0.8 m farther back) and for the opening to the balcony: the table to the left, the lockers beside the opening,
  the consoles and the chair back, the front bunks forward onto the higher floor. The way between chair and table was 0.92 m, too
  narrow in a ship that leans, and is 1.3.
* **What has the hull behind it stands at it.** In the design a gap showed behind the crew room's bunks, up to 1.35 m wide, behind its lockers
  and behind the galleries' lockers and crates. The front bunks stand 0.15 m farther out than there, the rear ones 0.85, the crates
  0.35, the galleries' third lockers 0.36 and the crew room's in the corner, and boards close off what the leaning hull leaves.
* Of the design's two panels beside the hold's door the one on the ramp's side is gone.
* The lamps of the crew room and over the walkway hang farther out, over the bunks, the stairs, the consoles and at the hull: over the way
  they would come down into the tallest heads.
* One of the design's 23 lights is left out: the fit gave it nothing. So is the glow of the consoles' keys.
* The lockers and the desk look lighter than in the design's pictures, which show those materials darkened, and with shadows.

As in the design, a few props reach into the walls that slant over them, the lockers' tops the farthest (0.26 m).

### For another ship

`viewer/src/ship_rooms.rs` holds what any ship of the game's can be given rooms with. A ship's own module (as
`troop_ship.rs` is, and `phoenix.rs`, the second one, #982, [phoenix.md](phoenix.md)) has its numbers: where its
rooms are, what its hull's materials are called, its props' rows, its lamps. It goes through these steps:

1. **The hull**: `triangles` and `pieces` tell its drawn triangles apart by the welded piece they belong to;
   `skin::Skin::of(triangles, heights, lengths)` says how wide it is inside. Where no one piece is the skin from end to end, a map for
   each stretch goes into `skin::Stretches` (`Skin::whole` for one whose inner folds the rooms cut away).
2. **The rooms**: a `walls::Walls<L>`, `L` being whatever the ship tells its rooms and finishes apart by. `Loft` is a room's
   outline along the ship, held inside the skin (`Loft::inside`); `walls`, `floor`, `strip`, `end`, `rib` and `across` (a wall with an
   opening in it, or the step from one outline to the next) build on one, `flight` is a flight of steps and `Flight::slope` what
   holds a body on it, `face`, `slab` and `bar` add anything else that is flat, `cell` marks the space a room takes. A `Look` says how a
   face is drawn and what it stops. `hold`, `hold_along` and `hold_within` (no farther out than so much, or under a floor half way up a
   room) keep people from somewhere: upright and higher than a jump, or somebody gets behind (above). `railing` is one that a jump does
   go over. Where one runs at a slant to a floor's open edge it leads people over that: keep them this side of the slant there.
3. **The cuts**: `clip::less_all` takes that space out of the hull's triangles, drawn and solid.
4. **The furniture**: rows of `furniture::Prop` (a `Kind` names the mesh, the archetype whose collision it has and the levels to
   read them from; those that both ships have are in `kinds`; `Kind::part` takes a box out of one, a section of a wall, say).
   `Stock::read(base, folder, kinds(&props), also)` reads them, and with them what else the ship is made of (`also`, `Want`s: the troop
   ship and the wreck, for the Phoenix; `&[]` where there is nothing); `Stock::furnish(&props, ship, fence)` gives back what is drawn, by
   room and material, what is solid, and the walls that keep people off. `ship` is the triangles of the ship's own, solid
   ones and those that hold people: the gap to a wall that a thing's side faces is closed where it is too narrow for a body, but only
   as deep as at the wall's nearest place ("What it stops" says what that leaves open). `fence` is asked at
   every corner of what stands from which height to which one goes there. A way people are to go needs 0.95 m, and where they can jump
   down from above, 0.8 has to be left between that edge and what stands below: nobody is to come down on a thing.
5. **On the map**: `stand` puts it on its feet, however much the ground makes it lean: play_ships.rs warns past
   MOST_LEAN, and nothing holds it to that. `Arena::stand(solid, blocker, matrix, ..)`
   makes it solid and gives its number, by which `ceiling`, `bounced` and `short_of` hold a jump, a grenade and a muzzle in it.
6. **Its ramp**, if it has one that comes down to the ground toward the nose. (For one toward the tail, as the Phoenix's is, all of
   this is asked in a frame turned half round, `ramp::half_round`.) `ramp::turn` lets it down to the ground. `ramp::sides(solid, ground)`
   are the walls that keep people out of its sides, for the blocker of step 5, and `ramp::lead_in(solid, ground, edge)` those that lead
   whoever comes up it in between the edges of the opening over it, where that is narrower than the ramp (`edge` is the line on which the
   hull's underside ends beside it). For the AI `ramp::Ramp::of(solid, ground, ship, rooms)` knows it, `way` leads whoever is on the
   ground round it, `beside` says where on the ground those stand who follow somebody in the rooms over it, and `holds` which of a
   feeler's hits are the ramp.
7. **Its engines**, if they are to show anything (`viewer/src/ship_rooms/jets.rs`, drawn by play_ship_jets.rs; the Phoenix's page,
   [phoenix.md](phoenix.md), "Its engines", has the rules): a table `Jets` says where its lift jets and its main engines' flames are and how
   large (`viewer/src/phoenix/jets.rs` is one), `Nozzle::shape` gives the faces of a lift jet's nozzle for the hull, and `Body::jets` hands
   the table over with the ship. What they show follows from the component `Flight` on the entity that the ship's parts hang under (thrust,
   speed, height), which is all that has to be written by whatever flies it. This ship has no table yet.
8. **Its wreck**, if it has one (play_ship_wreck.rs): what is drawn of it, what it stops and how it is to lie go into `Built::wreck`, and what
   is to move by itself, as the Phoenix's guns, into `Built::pieces` (play_ship_kit.rs).

What to know before:

* `Skin` and `Loft` are for a hull that is the same on both sides of its middle: a pod, an arm or a tunnel off to one side needs
  plain faces, or a map of its own.
* What walks in the rooms is `ship_rooms::body`: how broad and how high a body is, how far it steps and how it jumps. They are
  play.rs's numbers a second time, as the library can't reach that file; a test in play_ships.rs fails when the two differ.
* A body is 1.9 m high to the arena whether it stands or crouches (play.rs BODY_HEIGHT), so nobody gets into a crouch way lower
  than that (the dropship's and Ship X's are to be 1.6 m, #988, #989) until a crouching one is lower.

In bf_play a ship is a `Model` (play_ship_kit.rs), which has its names, its length and what builds it: the ship's own module
(play_phoenix.rs is the shorter one to go by), with its hook's name, what its finishes are drawn with (`Looks`), how light it is inside
besides its lamps (`Indoor`) and how its ramp turns (`Gangway`). What that makes (`Built`) is made ready once a map (`Kit`), and
play_ships.rs stands each ship from it (`Yard::launch`) and answers what the game asks about all that are parked. A new `Model` is in the
map editor's list, its pictures and the map files by that alone.

What a ship is checked with is `ship_rooms/checks.rs`, for its own tests to call: a body sent everywhere on foot and by jumps
(`searched`), grenades (`grenades_stay_in`), a walk along a way (`walk`), looks and rays. Those tests tell it what is inside, how one
gets out by the ramp and where one may step down farther (`Site`), and give it their own places, ways and rooms.

### Test hooks

* `BF_TROOP_SHIP=<x>,<z>[,<yaw>]`: parks the ship on the map's ground with its middle, between its legs, at (x, z),
  turned `yaw` degrees counterclockwise seen from above. At 0 its nose and ramp point toward -z, the ramp's
  foot 13 m in front of its middle. Prints where it stands, how it leans, its props, its triangles and how long it took. Any
  map; it goes with the map. More of them, on any map as well: `BF_TEST_PLACE=<s>,atlas,<x>,<z>[,<yaw>]`, with `-- --edit` or
  `-- --test` ([testtools/test-hooks.md](../testtools/test-hooks.md)).
* `BF_TEST_SHIP_WALK=<x>,<z>,<y>[;<x>,<z>[,<s>]...]`, in the ship's own frame: the controlled character starts on the floor
  under (x, y, z) in the ship and from 1 s on (`BF_TEST_GO_AT`) runs to each place after it in turn, the camera behind him,
  standing there `s` seconds before he goes on. Prints each arrival, "stuck" when he comes no nearer for 1.5 s, each frame with
  a wall between him and the camera, and their count at the end. With no places he stands. Nothing lets him out of a wall or a
  thing he starts in. With `BF_TEST_GOTO` its other hooks work too (`BF_TEST_FIRE`, `BF_TEST_JUMP`, `BF_CAMERA_PITCH`). The ship is the one
  a hook parked, with both hooks the Phoenix; without them the first that the editor or a map file puts on the map, once it stands.

### Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures, the baseline 0e16e09d (release 0.2.1). The ship stands on the flat
test floor (`BF_MAP=flat BF_TROOP_SHIP=60,0`) where no other place is given.

The last thing to change was what has the hull behind it: the bunks, the lockers and the crates stand at it now, closed off with boards, and
the panel on the ramp's side of the hold's door is gone. After that these were made again and hold for the ship as it is now: all the unit
tests, those made by hand too, the walk by Tex, and shots at the boards. There is more room to stand than before, 4,546 to 4,564 places where
there were 4,349 to 4,369. The change before it were the walls' fittings: the panels, consoles and cabinets in the place of the guns and the
ammunition, with two more walls for people, under the ledge's edge and behind the cockpit's consoles. After that these were made: the walk by
all seven and Tex's in first person, and the shots from the fourteen places that have one of its walls round them and close to those. (The
wall behind the cockpit's consoles came last of that: Tex's two walks were made once more with it.) The rest is of the ship with the racks:
its decks, stairs, doors, ceilings and ramp are the same, and nobody lost a place to stand by the fittings (12,906 of them against 13,076, each
within a quarter of a metre of one there; the new ones are where the racks were and beside the gunner's desk). The grenades, the deaths, the shots
at the other walls close by, and the level ship's jumps in the back room, the engine room and on the balcony came before two changes more,
the walls for people at the walkway's ends and the tall console's turn to the room; what those two touch was made again then.

* **Unit tests** (`cargo test --lib -- troop_ship ship_rooms`, `viewer/src/troop_ship/tests.rs` with
  `viewer/src/ship_rooms/checks.rs`), on a ship made up of flat plates, which needs no game data, and on the game's own, furnished,
  where the data is there; what is asked of the furniture and of the underside's edge, on the game's alone. The numbers are the
  game's ship's:
  * Every drawn face of the rooms is inside the drawn hull, the nearest 3.0 cm from it, and every corner of a prop, 7.9 cm.
  * From 24 places in the rooms, 700 looks from each, nothing is seen through a gap or from behind, and the
    outside only by the glass and the ramp's mouth. From 40 places on a sphere of 40 m round the ship, 680 looks from
    each, and from 45 close behind and under its tail, 165 each, nothing of the rooms is seen but through those two.
  * What stops a ray is what is drawn there: 1,500 looks from each of the 24 places (the rooms bare: a prop's own collision is
    coarser than its picture).
  * A body walks the whole way in and back. Wherever else it can get to on foot (a search, 4,546 to 4,564 places, made three
    times) it falls no farther than off the open side of the steps beside the door (1.8 m), stands in no solid, gets under no
    steps and can go back.
  * The same with jumps at 7.8 m/s, as fast as a player runs ([ground-speed.md](../play/ground-speed.md)), from every ninth place, 15
    and 60 steps a second: 4,659 places. Wherever a jump takes it, it must get back from on foot. (That one found the power plant:
    whoever came down on it from the balcony was held up there by walls he doesn't see. So it stands flat at the rear wall now, with
    walls up to the ceiling round it, and nobody comes down on it.) A body that comes down outside the ship is wrong unless it jumped
    out of the hold, over the ramp, and so is one that hasn't come to rest after 10 s. Out of the hold means from its doorway too,
    but from no farther back: on level ground a dash gets over the ramp from there (z 3.07), and a run where the ship leans 6 degrees
    with its nose down.
  * The same in a ship that leans 6 degrees with its nose, its tail, its left or its right side down, 30 and 60 steps a second
    (`a_body_is_right_on_a_slope`): 4,491 to 4,724 places. From every place, at 2, 4 and 6 degrees, it is made by hand
    (`a_body_is_right_after_every_jump_on_a_slope`): 4,576 to 4,776 places, none wrong. These two found the gaps now
    closed off ("What it stops"): a run's jump pressed a body in behind the lockers, the front bunks or the last
    console, led it off the front edge of the ledge under the stairs again and again, where it never came to rest
    (`nobody_hangs_at_the_ledges_corner` has that one), or pressed it into a corner at the ends of the walkway's raised floor
    (`nobody_is_caught_at_the_walkways_ends`). The one by hand found another where the nose is down by 4 degrees or more: of the running
    jumps up to that ledge some came in over its edge with the feet just under its floor and fell through it, out of the ship
    (`nobody_falls_under_the_ledge` makes 2,610 of them, level and leaning).
  * The same with jumps from every place, standing and at 2.4, 4.8 and 7.8 m/s, 15, 30 and 60 steps a second, and at a dash's 8.7,
    30 and 60: 4,716 places in the game's ship, 6,755 in the made-up one, none wrong. These two and the one from
    every place on a slope use all processors, 7 minutes one alone and 31 all three with builds beside them, so they are made by hand
    (`cargo test --lib -- --ignored --nocapture after_every_jump`), when the rooms or the way a body moves have changed.
  * Whoever comes at the ramp from the side, every 10 cm along it, gets on it (22 ways), is held beside it (54) or walks under it (18),
    and never stands in it. Nor does one who comes down over its edge and turns back, however soon.
  * Whoever walks up the ramp gets aboard: from every 10 cm across it, straight on or pressed to a side, with the ramp let down by 16 to
    29 degrees, 763 ways, and on a slope, the ship leaning with it by 2, 4 and 6 degrees with its nose, its tail, its left or its right
    side down, from every 30 cm, 3,198 ways (`the_ramp_takes_everybody_aboard`). Without the walls that lead him in he stood still half
    way up. Whoever pushes on to a side can go off the ramp's foot before they begin, onto the ground beside it. On a slope of 4 degrees
    or more with that side down, the ramp's side and the walls' outer end can hold him there, as long as he pushes that way.
  * Under the hull behind the ramp nobody is pushed or held (`nobody_is_pushed_under_the_hull_behind_the_ramp`): 4,464 jumps on the spot
    come down where they began, and whoever walks across there goes straight on, on level ground, where that is 0.15 and 0.3 m higher
    than under the ship's feet, and on a slope of 6 degrees. The walls over the ramp used to begin 2 m over the ground all along: a jump
    there was pushed aside by up to 0.45 m, and on higher ground they held who walked there. Beside the ramp's edge, not under it, a jump
    is still pushed on a slope of 6 degrees, by 8 cm at the most: his head goes up past the edge there.
  * The AI's way round the ramp leads from 68 places round it to 7 others on the ground, and to within 2 m of a leader at 66 places
    over the ramp and on it: 4,964 ways, all gone. Straight on he is held at z -7.87.
  * The lowest places over whoever walks there: 2.78 m in the crew room and on the balcony (z -3.9, over the higher deck beside its
    rib), 2.29 in the cockpit (z -10.4) and 2.85 over the walkway.
  * 2,880 Frags thrown from the 24 places at 33.4 m/s, the most there is (25.6 after a full hold and a runner's 7.8), go through
    no wall, and wherever on its way one went off, its blast would be on a floor of the rooms under it (1,952 of them come close under
    a ceiling, 488 over a leaning wall; 103 fly out over the ramp).
  * Every level a prop's row names has it, its mesh and its collision; the first choices are four.
* **The walk**, up the ramp, through the door and down its steps, by the left walkway to the gunner's room, into the right gallery and
  back, to the engine room's machines in the middle and on both sides, up the stairs, through the crew room to the balcony and along it,
  to the cockpit and back out (`BF_NO_SQUAD=1 BF_HELD_LOG=1 BF_SLIDE_LOG=1`, 950 frames; the
  others than the squad's four with `BF_TEST_SQUAD_SLOT=0.3,me,<type> BF_TEST_GO_AT=2.5 -- --test`):

  ```sh
  BF_TEST_SHIP_WALK="0,-15.5,-0.9;0,-4;0,0.5;0,3.3;0,5.2;-2.5,6.1,0.3;-2.6,2;-2.45,-2;-2.45,-6;-2.65,-13;-1.6,-14.6;0,-15.8,0.5;1.6,-14.6;2.65,-13,0.2;2.45,-5.6,0.5;2.4,-7.4;2.65,-13;1.6,-14.6;-1.6,-14.6;-2.65,-13;-2.45,-6;-2.45,-2;-2.6,2;-2.5,6.1;0,5.2;0,9.1,0.4;0,8;1.7,8;2.35,9,0.5;1.7,8;-1.7,8;-2.2,9.1,0.5;-1.7,8;0,5.2;1.3,5.6;1.3,6.75;2.6,6.75,0.3;2.6,-1.9;0.8,-2.1,0.3;0.2,3;0,6.2;0,7.8,0.5;-2.8,7.8,0.3;2.8,7.8,0.3;0,7.8;0,6.2;0.2,3;0,-1.9;0,-5.5;0,-9.6,0.6;0,-5.5;0,-1.9;2.6,-1.9;2.6,6.75;1.3,6.75;1.3,5.6;0,5.2;0,3.3;0,0.5;0,-4;0,-15.5,1"
  ```

  All seven get to all 60 places, and none sticks, falls or slides:

  | | Time (s) | Frames with a wall between him and the camera, and how far behind it at most |
  |---|---|---|
  | Tex | 42.8 | 14 of 627, 1.78 m |
  | Flint | 42.4 | 17 of 621, 2.06 m |
  | Brutus | 42.7 | 16 of 625, 1.98 m |
  | Hawk | 42.5 | 16 of 623, 1.88 m |
  | Shadoon (h_e904cfa4) | 50.8 | 22 of 725, 1.95 m |
  | Seer Priest (h_119e707c) | 53.8 | 18 of 770, 1.89 m |
  | Hunter Lord (h_fece10f9, at a walk, 1.4 m/s) | 152.4 | 26 of 2,249, 2.28 m |

  Most are single frames at a quick turn ("Cameras"): the hook turns him through 90 degrees or more at once at many places. The
  longer runs are on the stairs and at the top of the ramp, where the camera already, or still, stands in the room above and the edge
  of its floor hides the middle of him.
* **The walk on real maps**, each 60 of 60, by Tex: sdm_e40 `-8,148,180` (42.8 s), sdm_m03 `188,12,180` (42.5) and sdm_e10
  `76,92,225` (42.8), and with the ship leaning 5.8 degrees on sdm_e40 `185,165,180` (43.1).
* **Under the hull on uneven ground**, with the squad (sdm_e40 `190,165,180` and `185,165,180`, where the ship leans 2.6 and 5.8 degrees;
  `BF_TEST_FULL_SQUAD=1 BF_HELD_LOG=1 BF_GAIT_LOG=1`): Tex jumps on the spot behind the ramp, at (1.27, -6.38), rises 0.62 m, up to the
  ramp, and comes down 4 cm from there, 1 cm a frame at the most. With the build before this one, whose walls over the ramp began 2 m
  over the ground all along, he was thrown 16 cm aside in one frame. From there he goes round to the front of the ship and back, and up
  the ramp 1.6 m beside its middle: the walls lead him in, and he is aboard. The other three have a run of their own at each berth. Tex
  stands 45 m in front of the ship, and every 3 s they are set down on the ground left of the ramp, before it or behind it
  (`BF_TEST_WARP=<s>,<who>,<x>,<z>,,<height>`: without the height they land on the ship's roof). They make for the map's nearest world
  point, 80 m off past the ship's right side: 60 of 60 are past the ship in 0.9 to 2.3 s, 52 of them across behind the ramp, and none is
  held. With Tex near the ship they stay where they are set down, and of themselves they don't follow him to these berths, which lie too
  far from the map's routes. The ground under the hull is up to 0.33 m lower there than the ship's feet, so what higher ground does is
  checked by the unit tests alone.
* **First person** (`BF_FIRST_PERSON=1`, the same walk, by six of them): no wall between the head and the camera in any of 3,974
  frames, nor in Tex's 622 among the new walls. The least there was over the eyes: Tex 0.25 m, Flint 0.25, Brutus 0.21, Hawk 0.33, Shadoon 0.12, the Seer Priest 0.10.
  (Shadoon takes a wider bend to the stairs' foot, `1.2,7.7;2.65,7.5`: in first person he turns too slowly for the hook's narrow one
  and comes past the wrong side of the rail.) In jumps at twelve places, in both parts of the crew room, on the balcony, in the
  doorway and the cockpit, on the landing, in the back room, the engine room and the gunner's room and on the walkway, the Seer
  Priest's eyes come no nearer to a ceiling than 0.117 m and Shadoon's than 0.100.
* **Shots** (`BF_TEST_SHIP_WALK=<x>,<z>,<y> BF_TEST_GOTO=<the same place> BF_TEST_FIRE=hip BF_TEST_SWEEP=1,9,45 BF_CAMERA_PITCH=<p>
  BF_SHOT_LOG=1`: he turns right round as he fires): from twenty-eight places in all the rooms and on the ramp, level, 0.7 down and
  0.6 up: of 2,016 shots 1,932 hit the ship's walls, decks and furniture or, 22 of them, the ground by the ramp, and 84 were still
  flying when their run ended. Two went past a face: one through the front corner of the hold's wall, one that left its mark on the
  balcony's ceiling 11 cm behind the face of a rib. Those aren't gaps, but the arena's walk along a ray (arena.rs `ray_tri_where`),
  which leaves out a cell of its grid that the ray only clips. It is so on every map (#997). Made again with the new walls from the
  fourteen places that see one (the galleries, the gunner's room, the engine room, the balcony, the crew room's two ends and doorway and the
  cockpit): of 1,008 shots 966 hit, and the only two past a face are the same. And at the boards behind the bunks and the lockers, from eleven
  places beside them, level and 0.25 up: of 528 shots 506 hit, none of them past a board.
* **Grenades** (`BF_TEST_INV=Frag:9 BF_TEST_GRENADE_TYPE=Frag BF_TEST_THROW=1.0,0.4,3.5,0.4,6.0,0.4,8.5,0.4
  BF_TEST_SWEEP=1,10,45 BF_GRENADE_LOG=1`): from the same places 112 of 112 go off in the ship, or on the ground by the ramp,
  with their blast on the floor they are over. Every kind (`-- --test` for all of them: Frag, Molotov, Gas, Energy, Sonic, Light, Sentry)
  from the crew room, up and level, the cockpit, the lane in the engine room, the balcony and the back room: 42 of 42.
* **Rollers** (`BF_TEST_GRENADE_TYPE=Roller BF_TEST_THROW=1.0,0.1 BF_ROLLER_LOG=2 -- --test`): from twenty-five places in all the
  rooms, on the stairs, the steps and the ramp none leaves but by the ramp and over its side, and none goes through a
  wall.
* **Close to a wall**, as near as he gets to it (both sides of the door, of the hold's walls and of the one between crew room and
  cockpit, the wall with the balcony's opening from both sides, the balcony's and the engine room's sides, the rear wall, the hull's side
  in four rooms), level and 0.5 down: 624 of 624 shots hit it, or what it is seen beside; and at the new walls in ten places 240 of 240.
  One who stands in the opening to the balcony against its side reaches round its frame with the muzzle and shoots along the balcony.
* **Jumps** (`BF_TEST_JUMP=<s> BF_MOVE_LOG=frame`) at a full run, Tex at up to 10 m/s, 219 of them, at 15 and at 60 frames a second,
  and at 60 in the ship leaning 5.8 degrees (sdm_e40 `185,165,180`): along the walkway, up and down its steps, at and on the ledge,
  the barrels, a locker, a crate, the desk and the gunner's seat, up and down the stairs and over their rail across the back room, in
  the crew room both ways, over its steps, through its doorway and its opening, at a bunk and the table, over the balcony's railing
  and along it, at the power plant, up the step to the machines and at what stands there, out of the hold, into it, through the door
  and over its steps. He gets on nothing that stands there and behind nothing, and is nowhere outside. He rises 1.24 m, as anywhere,
  but where a ceiling holds him: 0.7 to 1.2 in the crew room, 0.81 on the walkway, 0.75 to 1.0 in the gunner's room, 0.24 to 0.7 in
  the cockpit and its doorway. Over the balcony's railing, from a run at six places and slants, he comes down on the floor in front
  of the machines, 4.6 to 4.8 m lower, unhurt, and walks on: to the door, and up the stairs again.
* **Deaths** (`BF_TEST_DIE=2.0`, and by his own Frag at a wall with `BF_TEST_HEALTH=5`; `BF_RAGDOLL_LOG=1 BF_RAGDOLL_CORES=1`): in
  twenty-eight places in every room, in the doorways, on the balcony, the ledge, the stairs, the steps and the ramp Tex's body stays
  in the room and lies on its floor. How long it takes to come to rest: 2.4 to 2.7 s on the decks, 4.1 to 17.5 on the stairs, where
  it slides down the slope through the treads. On the levels it is the same: 6.1 to 11.1 s on slopes of 28 to 38 degrees, and on
  m05_a's stairs (37.5) it hadn't in 19. One that falls against the tall console hangs in its legs at first and lies still after 9 s
  (beside e34's own one after 19), and one that a Frag threw onto the front bunks still twitched there after 10.
* **The squad beside it** (`BF_TEST_FULL_SQUAD=1 BF_GAIT_LOG=1`). "On the spot" is a mate who isn't idle and gets less than 0.4 m
  away in a second or more. Tex goes in and to the cockpit with the others behind him, to the cockpit and out again, to the engine
  room and to the balcony, 34 to 60 s each: nobody on the spot. (With the first rooms Hawk had run on the spot under the ramp for 5 s
  on the first of these ways.) When he comes from 30 m in front of the ship with them behind him, goes through the rooms and leaves
  again, two of the three come up into the hold and wait there, the third waits below, and all leave with him; nobody on the spot
  either. Before the rooms changed, and not made again: seventeen places in the ship, on, under and beside the
  ramp and by the legs and wheels, where nobody ran on the spot, and Tex walking at random round, under and through it, 80 s at a
  time: 5.9 s, all three together, in 16 walks on the flat floor, none in 5 on sdm_e10 and 1.0 s in 4 on sdm_e40, none of it at the
  ramp but at the nose wheels, whose collision is the game's own, and at a leg that stands on his route ("Not done").
* **Up the ramp beside its middle** (`BF_MAP=flat BF_TROOP_SHIP=60,0 BF_TEST_GOTO=61.6,-17,61.6,1.5`): a run straight on 1.3, 1.6 and
  1.8 m to either side of the middle takes Tex into the hold each time, at nearly his full pace. Before he was led in there he stood
  still at z -9.7, 1.6 m to either side and 1.3 to the right.
* **The treads' painted edges** reach 2 mm past the treads' ends (`walls::PAINT`). With both ends in one plane they flickered: from five
  places, the camera moved on by 0.4 mm seven times, 40 to 1,450 pixels changed each time but one, and now none does.
* **From outside**: six pictures from all sides, above and below are those of the first rooms' ship but for two panes under the end
  of the tail boom, where the wall that closes it now shows (0.1% of that picture, by 17 of 255 at most).
* **Without the hook nothing changes.** Against the baseline and against the first rooms' build (dab38bdc): e10 and sdm_e10 with
  their own parked ships (walked up to, shot at, a Frag thrown in, inside their holds, on e10 in first person and with Energy
  grenades too), sdm_e34 with three bots, m03_a, the flat floor alone and with the squad, ten runs of 2,060 frames in all: no frame
  differs from the first rooms', and from the baseline's none in nine. In the tenth, sdm_e10 walked up to, one to three single pixels
  were off in 43 of 200 frames, the state logs being the same. That was the one run's doing, as in the round before: made again, five
  times with this build and five with the baseline, all ten were the same. With the last build five of the ten were made against the
  baseline once more (the walks up to both levels' ships, inside e10's hold, the three bots, m03_a), and none of their 1,100 frames
  differed. The schedules hold the same 781 systems in the same order (`BF_SCHEDULE_DUMP=1`); with the ship one more, `park`
  (OnEnter(Playing)), and with the walk its reset (OnEnter(Playing)) and `walk` (Update). Since the map editor places ships there is one
  schedule more, `ShipsUpdate`: [editor.md](../editor.md), "Verified", "Ships".
* **Times**, of the ship with the racks. Parking it takes 0.37 s, once, as the map starts (the middle one of eight runs on the flat floor,
  0.35 to 0.40; the first rooms' ship 0.20 beside them). Its own archive is read in 60 to 80 ms of that, its props' four beside it without
  a wait. It was 31,279 triangles then and is 24,811 now (hull 3,826, ramp 116, hold 66, lining 62, rooms 5,970, glass 5, furniture 14,766),
  its collision 19,214 and 4,560 for people alone, out of the same four archives. Frame times (sdm_e40, `BF_START=6 BF_TROOP_SHIP=-8,148,180 BF_TEST_SETTINGS=vsync=false
  BF_FRAME_TIME_LOG=1`, no capture, the middle frame of 22 s, twice each and in turn with the first rooms' build): 3.9 to 5.4 ms
  without the ship, 3.7 to 5.3 with it in front of him, 3.8 to 5.1 in the crew room, the left gallery, the back room, the engine room
  and on the balcony, 3.8 to 5.6 in the first rooms. Another program ran beside some of them, and two runs of the same differ by as
  much as any two places. With the last build, three times each in turn while others kept the PC busy, the middle one was 6.5 ms without
  the ship (5.8 to 7.4), 6.3 in front of it (5.6 to 6.5), 6.4 in the crew room (5.9 to 6.7), 6.2 in the back room (6.2 to 6.6) and 7.0
  in the engine room (6.0 to 7.2).

### Not done

* The rest of #983: floors that move with whoever stands on them (#978), sitting in the seats, the gunner's guns, damage.
* **The ship's lamps light a character outside it too**, one who stands close to the hull: he takes the light of every lamp in whose range he
  is, and a lamp knows no walls.
* **The walkway's steps at few frames a second.** What holds a body there is a slope of 42 degrees. At 15 frames a second, a
  capture's, a jump at a run goes 0.47 m up it a frame, and a body gets on a floor up to 0.5 over its feet. At a dash, 8.7 m/s,
  it would be 0.52, and he'd come in under the steps; so he would at a run on a ship that leans 2 degrees or more against them.
  From 16 frames a second on a dash gets on them too, on level ground.
* **A body on the stairs is slow to come to rest**, up to 17 s, as on the levels' own slopes, and so is one that hangs in a thing with a
  thin frame, the tall console or a bunk ("Verified").
* **The cockpit is too low for the Seer Priest and Shadoon**: their heads are in its ceiling in front ("Who fits"), and the follow camera
  stands close behind them there ("Cameras").
* **A crack in the game's own hull**, 1 to 2 cm wide, where the biggest piece's roof ends at its rear corners (x 3.0 to 3.6 on both
  sides, y 11.9 to 12.2, z 7.0 to 7.3): of half a million looks at the stern from close by one met the ceiling of the rooms through
  it. The levels' ships have it too, with nothing behind.
* **The AI knows no way through it**: the ship isn't in the map's navigation graph. A squad left to follow waits beneath the hull, as
  near to him as it gets; one who comes to the ramp from in front goes up it after him, at times only after some seconds on the spot, as
  his feelers aren't told of the ramp then. A route over the map's points can lead through
  one of the ship's legs, which costs a mate two seconds, till the routes' stuck rule finds him another.
* **The way round the ramp takes level, open ground for granted.** It is the shorter one whatever stands there: with a rock, a drop or
  another ship at that corner he isn't sent the other way. A point that lies under the ramp becomes the nearest place beside it, up to 2.1 m off, which
  one who must come closer than that never reaches. One on a mound half a metre high under the hull counts as aboard and isn't led.
* **A ship that a hook parks can't be selected in the map editor**, only one that was placed there, or came with a map file.
* **The rooms' lamps can't be changed or switched off** in the editor. Its changes to a map's lighting light the outside; the rooms stay as
  they are.
