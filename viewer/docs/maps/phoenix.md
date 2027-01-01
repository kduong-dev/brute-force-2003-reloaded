*Part of [maps/](README.md).*

## The Phoenix (#982)

On e40 (twice) and e06 lies the wreck of a small Confed ship (type h_09515506): the right half of it, without a nose, on its side
and half in the ground. No level has a whole one. The Phoenix is that ship restored, with a cabin, a cockpit and a hold to walk through,
and Reloaded can park it on a map. The name is Reloaded's own, given by the product owner; whether the game had one for the ship hasn't
been looked for. The design is our own too, made from the wreck and accepted by him: version 11 of the model, which is version 9 with the
cockpit he chose for it (`todo/982-restored-ship/`, from before the ship had its name; the drafts of that cockpit are in
`square-cockpit/` there, the measures of the final one, A5, in its `A5-notes.md`, pictures of the ship in the game in `in-game/`). What
came after it was drafted and chosen one by one: what closes the gaps between the wreck's pieces (`braces/`), the rocket pods and the engines'
flames (`flames-and-pods/`), the guns under the nose (`chin-turret/`), the lift jets (`lift-jets/`); pictures of all of it in the game beside
those drafts are in `built/`.

The ship starts parked, its legs and its ramp down, and people walk through it. The map editor places it,
as many as a map wants, and the map files keep it (#1016: [editor.md](../editor.md), "Ships"); the test hook `BF_PHOENIX` parks one on any
map. The wrecks stay as the game has them, and a map without the ship is as it was: no file is read for it, and nothing of it is drawn, lit
or solid. Hold E (pad X) at the left pilot seat to fly. Its engines respond to thrust and height.
See [large aircraft](../play/vehicles.md#large-aircraft) for controls and checks. At the pilot seat use G for the wheels and skids and R for the ramp.
In the rear hold, tap E (pad X) at the left wall switch beside the open panel to work the ramp from there, with the gear up or down:
["The ramp and its switch"](#the-ramp-and-its-switch-1043), below. The rear engine-room door stays shut.
The wheels separate, turn flat, shorten toward the trunnion and swing aft. Two bay doors
open to let them pass and shut behind them. The rigid shoes follow the ankle curves
in rig.py and the flaps swing into place. The borrowed welded legs telescope as units,
an approximation of the separate sleeves in the design. The bay lining is visual.
Checked the walkable surface with the Phoenix library tests, including slopes, jumps and
boarding. The hinge collision reaches the deck edge to keep feet from falling into a gap.
On flat, starting at `BF_TEST_SHIP_WALK="-0.68,4.6,-3.1;-0.95,4.55"` with
`BF_TEST_USE="2,0.25;6,0.25"` closed then opened the ramp from the panel. Walking back
from the pilot seat with the gear stowed also worked. The open angle on the belly was 13.7 degrees.

Checked on the flat map from the front, side, rear and above. With `BF_PHOENIX=60,0`,
`BF_TEST_SHIP_WALK="-0.95,-7.65,-2.3"`, `BF_TEST_USE="2,0.5"`,
`BF_TEST_KEYS="3,w,3;4,v,14;8,g;13,g"` and `BF_TEST_MOUSE="4.5,26,-6,1"`, the side
view showed a clear roof throughout retraction. Comparing with the previous build, the
deployed frames matched before and after the cycle in all four views. See [pilot gear](../play/vehicles.md#pilot-ramp-and-landing-gear-1043).
People sit in its eight seats, the pilots' two and the cabin's six, and go along in the air: [ship-seats.md](../play/ship-seats.md).
Its guns and its rockets are there and don't fire, and the AI knows no way through it: "Not done", below.

It is built with what was made for the troop ship's rooms (#983, [troop-ship.md](troop-ship.md)), so it can't be released before that.
What is the same for both is told there: the light, what stops what, the cameras, the way the AI goes round a ramp.

To look at it by hand, in the map editor (`-- --edit`, O, the group "vehicles") or with the hook, on the flat test floor or on a real map;
from the start one walks straight on under its tail to its ramp, whose foot is 29 and 28 m away:

```sh
BF_MAP=flat BF_PHOENIX=0,-30 cargo run --bin bf_play
BF_MAP=sdm_e40 BF_START=6 BF_PHOENIX=-8,148,180 cargo run --bin bf_play
```

The code:

* `viewer/src/phoenix.rs` with `hull`, `front`, `cockpit`, `arm`, `braces` and `dress` (the outside, the last how our plates get the
  wreck's pictures), `turret` (its guns), `pods` (its rockets), `jets` (where its engines blow), `wreck` (what it is when it is brought
  down), `rooms`, `ramp`, `props` and `tests`: this ship.
* `viewer/src/ship_rooms.rs` and its modules: what it has in common with the troop ship, `kinds` (props of both), `jets` (what engines
  show) and `checks` (what both are tested with) among it.
* `viewer/src/bin/play_phoenix.rs`: its hooks' names, its light and its colours. For both ships: `viewer/src/bin/play_ship_kit.rs`, what all
  ships of a kind on a map share, made ready once on a thread; `viewer/src/bin/play_ships.rs`, standing, drawing and lighting each, and what
  the game asks about a ship; `play_ship_jets.rs` and `play_ship_wreck.rs` beside it, the engines as they are drawn and the wreck in the
  ship's place; `viewer/src/bin/play_placed_ships.rs`, the map editor's and the map files' side; and
  `viewer/src/arena/anew.rs`, a ship's collision put into the arena and taken out again.

### What comes from the player's files

No mesh, picture or list of the game's points is in the repo. What is in the code are numbers of the design's: how the wreck is turned,
where it is cut, what is mirrored, where a piece goes, between which places our own plates are, and about where a corner of the game's is
looked for that one of them meets. For the first one on a map these are read, whatever level is played:

* **The wreck** (mesh h_f95b42fb, from e40, else e06). It is one mesh of 25 welded pieces that the file doesn't name; they are told
  apart by where they are (`Hull::of`). It is set level by the sides and roofs of its two engine pods. The tail with those two is whole
  and is taken as it is. Of the body and of the neck with its cross wing, which are broken on the left, the right half is kept and
  mirrored; so are the side pod, its arm and the panel at the ship's side, of which the left ones are missing or torn.
* **Of the troop ship's hull** (h_014ec696, from sdm_e10, else e10): the nose leg with its wheels, those of one side once more on the
  other; the skid leg at 0.82 of its size, on both sides; and a material with a row of round ports. Its walls', trim's and steel grate's
  pictures are on the walls, the frames and the floors inside (h_f2f22203, h_ff111bc0, h_fec29f28).
* **Its guns**: the two-barrelled sentry gun of the human bases (type h_13e090b2), four meshes and what each of them stops, from m08_b,
  else e16, e05 or m03_b.
* **Its rockets**: the noses and the nozzles' ends of a missile off the missile rack (mesh h_fab9b8a0), from e34, else e16, m01_a, e23 or
  sdm_e34.
* **Its flames** are an effect of common's library, and the glow and the dust have two of common's pictures ("Its engines", below).
* **The furniture** is 50 props of 18 kinds (`props::props`), read from e34, m08_a, m08_b and mp8, each with other levels to
  read it from where there are any. One that none of them gives is said in the log and the ship goes without it, as it does without its
  guns, its rockets or its flames. A ship without its wreck or the troop ship isn't there, and that is said too.

Ours are the front hull, the cockpit, the ramp, the plates that close the wreck where it is open and hold its pieces together, the guns'
housing, the rocket pods, the lift jets' nozzles, and the rooms.

* **The front hull** (`front`): a box with its edges cut off, 5.9 m wide and 6.4 long, under the wreck's neck. Over its last 1.6 m the
  edges run out to square ones.
* **The cockpit** (`cockpit`): a square head, 4.3 m long, that the hull's roof, sides and belly go straight on in: nothing of it stands out
  over them. Its front corners are cut off by a metre at 45 degrees, and its underside rises by 0.8 m to the nose. It is made like the
  boxes of the wreck's engines: a dark rim, 0.29 m wide over the windows and 0.30 under them, runs round one band of five windows, 0.92 m
  high, across the front, over the cut corners and 2.5 m back along each side. From its lip a bright reveal goes in to the glass, 0.55 m
  at the front and 0.45 at the sides, rising by 0.2 under the windows, and a post 0.26 m wide stands on each of the glass's four corners. The wall under
  the windows is set back 0.4 m at the front, where the guns' housing is, and a block holds the nose leg under the slope.
* **The side pods' arms** (`arm`): the wreck's is a shell with one open rim, without a front side and most of its underside, and ends short
  of the pod. It is completed in its own style, one arm a side at the full width it has at the pod: the outline of its end goes on to the
  front hull and into the pod's wall, the front side repeats the rear one's ribs, and each picture goes on where the wreck's own ends.
* **What holds the other pieces together** (`braces`), as the wreck's lie apart and one looked through between them: two beams from the
  tail beam to each engine and a mount under that; a cover over the slit between the body and the armour that hangs before it; a joint
  all along the winglet beside the side pod; a collar round the pod's front; and plates over the notch between the front hull and the body.
* **The guns' housing** (`turret`): a wedge, 2.4 m wide and 1.5 long, that goes on from the nose's face under the windows. The guns hang
  upside down in it, both barrels side by side. They are a part of their own, in three pieces, each an entity about the point it turns on
  (`Joint`: the ring, which stands still, the yoke, which turns in it, and the guns, which tilt in that), so that they can turn 90 degrees
  to each side and tilt 15 up and 60 down (`placed`): clear of the ship and its legs all that way. At rest they point straight ahead, 2.75 m
  over the ground.
* **The rocket pods** (`pods`): one under each arm on a short pylon, 0.73 m wide and high and 2.75 long, with four tubes and the nose of a
  rocket in each.
* **The lift jets' nozzles** (`jets`): eight-sided collars with a lip, three vanes and a dark throat, eight of them in the ship's underside.
* **Their pictures** are the wreck's: its hull's plates (h_f2f22203), its engine boxes' rims (h_ff111bc0) and the recess behind those
  (h_0b80260e). On the front hull and the cockpit they are laid on as the wreck has them on its engine boxes, measured there: the plates 0.83
  times a metre up what stands upright and 0.53 along it, a quarter turned, and 0.2 on what lies flat. The plates that close the
  wreck's body have the coarser scale of that (0.22).

### The rooms

In the ship's own frame: x to the right, y up, the nose at -z; its middle (0, 0) is where the front hull ends and the wreck's body
begins, and the ground is at y -6.59. The ship is 35.3 m long, from its guns at z -12.8 to its engines at 22.5, 25.6 wide and 9.5 high on
its legs; its belly is 3.3 m over the ground.

| Room | Along z (m) | Floor and ceiling (y) | Width, height |
|---|---|---|---|
| The ramp (27 degrees on level ground) | -6.0 to 0.6 | from the ground to the cabin's floor | 1.60 m wide, its opening 1.64 wide and 4.9 long |
| The cabin | -6.5 to -0.2 | -3.2; -0.2 | 4.9 wide at the floor, 5.7 at the seats; 3.0 high |
| Two steps up, 0.3 high and 0.35 deep each | -7.0 to -7.7 | -3.2 to -2.6; -0.2 | 4.9 wide |
| Behind the pilots | -7.7 to -8.25 | -2.6; -0.2 | 4.9 wide, 2.4 high |
| The cockpit's front, which nobody gets into | -8.25 to -10.3 | -2.3; -0.2 | 4.9 wide, 3.5 at its front wall, 2.1 high; its windows from y -1.42 to -0.5 |
| The way into the hold | -0.2 to 3.55 | -3.2; -0.96 at its sides, -0.79 in the middle | 3.0 wide, 2.24 to 2.41 high |
| The hold | 3.55 to 6.7 | -3.2; 0.15 | 3.0 wide, 5.8 over the shelves; 3.35 high |

It is one space from the windows to the hold's rear wall, all on one floor but for the two steps.

What stands in them:

* **The cabin**: three seats a side, one behind the other, facing the nose; behind them lockers and a crate on each side, and a fuel
  can. A railing round three sides of the ramp's opening: one comes up it facing the nose.
* **The cockpit**: the pilots' two seats, six consoles in front of them, a lever and pedals each, and a panel of switches on the ceiling
  over them. The four consoles in the middle stand at the wall under the windows, 1.075 m high, so that the pilots look out over them and have their tops at the
  foot of the picture (`props::CONSOLE_TOPS`). The panel is flat, 5 cm deep and its switches 2 more: at 22 it covered the top third of the view in
  first person of whoever stood behind the seats.
* **The way into the hold**: bunks along the left wall and a fuel can behind them; on the right a gas cylinder, two barrels with a
  switch panel over them, lockers, a generator. 1.0 m is free in the middle.
* **The hold**: in its rear wall a shut door in its frame, with a lamp over it and a painted stripe before it, as if the engine room lay
  behind: the game's own sliding door h_09f42ad8 (m08_a, e16, e10), its two leaves where its joints have them at rest. It doesn't open,
  there is nothing behind it and it has no prompt. Beside it three consoles, desks with keys under lit screens that move: one let into
  the rear wall, two round the corner. A switch panel and an open one on the left wall, crates on the shelves. The floor before them is
  free from wall to wall.

Nothing that can be picked up in the game stands in it as decoration (the product owner's rule), so the design's guns, ammunition and
medical kit aren't there.

### The ramp and its switch (#1043)

The ramp is the design's that the product owner accepted with the landing gear's: one leaf of 7.28 by 1.60 m on a hinge at the front end of
its opening, let down toward the tail between two pistons, 27 degrees on level ground, in 2.5 s (the model, its script `rig.py`, the sheet and
the films are in `todo/982-restored-ship/ramp-and-gear/`). `viewer/src/phoenix/ramp.rs` makes its pieces once and only turns them, so that the
pictures stay on them while it moves.

* **Shut it is a part of the floor and of the belly.** Its top is level with the cabin's floor and has the floor's picture as it goes on
  there, with twelve steel bars across; the plate under it is level with the belly and has the belly's plates as they go on there, across the
  seam too where the front hull's give way to the hold's. Its lower third goes in under the floor behind the opening and lies in a shallow bed
  in the belly (`front::BED`): 8 cm deep, dark at its edges, with the wreck's picture of pipes on its ceiling. What is left to see from below
  is a dark line round it, 1.5 cm wide at the sides and 6 at the toe; the bed's edge is shaded as the belly is, as the sun on it showed
  through that gap as bright dashes.
* **Its looks**: beams along its sides, striped on top and ribbed inside, that run out toward the foot; the lip where the floor goes down to
  the lower third, the edges of that and the toe in yellow and black; lugs of steel on the beams, and in each a piston's rod. The pistons are
  round, with yellow collars, and hang from two posts beside the opening. The cylinders swing and the rods come out of them as the leaf goes
  down (`pose`).
* **It is laid down** (`laid_down`, the design's ease): it gains its pace in the first fifth of the time and loses it over the last two, so
  the foot is put on the ground. It comes up the same way backwards.
* **Its light.** The leaf's top and the pistons are lit by the cabin's lamps, each ship's by its own, as the floor is that they are a part of:
  by the map's lights, as it was before, the shut ramp was a darker patch in the floor. The plate under it is lit by the map, as the belly.
* **Against the design**: three of its edges are closed. Its floor and the plate begin over the hinge's very middle, not 3 and 5 cm behind it;
  the hinge's barrel is as long as the opening is wide; the plate's rim slopes down with the toe. One could see into the cabin through the
  first two.
* **What it stops** is unchanged, but that the plate in the belly is solid while the ramp is shut, as the bed is cut out of the belly there.

**The switch** is the square on the panel on the hold's left wall (`props::SWITCH`: 15 cm wide, 1.42 m over the floor, 4.16 m behind the
ship's middle). It is green with the ramp open and red with it shut, and while the ramp moves, or waits for somebody in its way, it blinks
twice a second in the colour of what was asked for last. It is the Atlas's, in the same code (`play_ship_gear.rs` `switch` and `Glow`): the
game's own picture of it stays and its light changes, for each ship by its own ramp. R at the pilot's seat changes it as well. It works from
up to 1.65 m, and one tap more turns the ramp round.

Checked on flat (`BF_PHOENIX=60,0`) and by day on sdm_e40 (`BF_START=6 BF_PHOENIX=-8,148,180`), open, half way and shut, with
`BF_TEST_SHIP_WALK="-0.68,4.6,-3.1;-0.95,4.55,1.6;0.5,6.0" BF_TEST_USE=2,0.25`, from 17 places outside, under and in the ship, six of them on
sdm_e40 (`BF_VIEW_AT`), beside the build before and the design's films; in the air (`BF_TEST_SHIP_STATE=0.1,0,8`, and piloted with R); the
switch from where he stands to press it, in first person and with the follow camera (`BF_TEST_SHIP_WALK="0.6,5.0,-3.1;-0.7,5.0,0.1"
BF_CAMERA_PITCH=-0.3 BF_TEST_USE=3,0.25`), and in two ships at once, of which one had its ramp shut (`BF_TEST_PLACE=0.5,phoenix,120,0 --
--test`). The Atlas with its panel, ramp and door in use is the same to the pixel as in the build before, 495 pictures from three places. Unit
tests: the shut ramp is level with the floor and the belly, clears its bed by half a centimetre, and carries the belly's picture on at ten
places on its edge; 12,201 looks from under it and as many from over it find no way past it; the rods stay in the cylinders and at their lugs
however far it is down; the switch's place on the panel, and what it shows of each ship's ramp.

### Its light

As the troop ship's ([troop-ship.md](troop-ship.md), "Its light"), with one buffer for the whole inside of each, as it is one space: 11 lamps
where the design has them and one more at the consoles, and a weak light from all round. How strong they are and how bright the
walls' pictures are drawn is a fit to the design's own pictures: the same patches of seven views measured in both. The walls come out
about a fourth brighter and the ceilings a fourth darker than there; rails, seats and floors about the same. It is darker than the
troop ship, as in the design.

The outside has the map's lights, and a little light of its own as if from the ground and the sky round it: 0.16 of its picture in the light
of the map's suns, for which it takes a quarter less of the map's (`SHADE` in `play_phoenix.rs`, which has the figures). The game's
lamps throw nothing back, and the wreck's plates are dark and flat, so that without it most of the hull was black on a dark map, where a
troop ship on the same spot, which is round, isn't. With it the ship is about as bright as that one from all sides and from above, by day
(sdm_e40, sdm_m03) and by night (sdm_e01). From below it is brighter: its plates are to be seen there. When the map's suns change after the
ship was parked, by the map editor's lighting page or a map file's own lighting, this is done again with them (`follow_the_suns` in
`play_ships.rs`), and so are the rooms' buffers.

The hull is drawn from both sides, as the wreck is one sheet thick and open where it broke. The windows are see-through from both. The guns'
pictures are drawn half as bright as they are, as they are made for guns that stand in the open and are twice as bright as the plates that
these hang among.

### Its engines

The jets stay off until boarding. All of it goes by one small state on the entity that the ship's parts hang under, `Flight`: how hard its engines work
(`thrust`: 0 is off, up to 0.01 they only run, 0.1 is hovering, 0.5 steady flight, 1 all they have), how fast it goes (m/s), and how high it is
over where it would stand (m). The pilot drives these values. The hook
`BF_TEST_SHIP_STATE` can override them for a staged shot. The rules are the same for every ship (`viewer/src/ship_rooms/jets.rs`), and where a ship's jets are and how
large is a table of its own (`Jets`; this one's in `viewer/src/phoenix/jets.rs`). The numbers are those of the drafts, Reloaded's own.

* **The lift jets** carry it while it is slow: two under each side pod, one a side beside the keel, one under each engine, out of mouths 0.84 to
  1.0 m wide. They blow in full up to 8 m/s, and from there to 24 less and less, as its wings do more. They take a second to come up,
  drop to 30 percent at piloted ground idle and coast down after exit. The mouths keep glowing briefly. Their flames are about 3 m long.
* **The main engines**: two flames in the port at the tail of each. At piloted idle there is a short flame and glow
  (see the [engine check](../play/vehicles.md#large-aircraft-sound)). At the lowest test setting only the ports glow.
  The flames reach 3.6 m behind the ship at cruise and 8.3 m at full thrust.
* **The flames** are the game's effect `engines` (h_1c335b92 in common's library), which on m09_a, m09_b and m09_x comes out of the big round
  nozzles (object h_ea5cee37), one jet as wide as the nozzle, 3 m. Each flame here is a run of it that the ship carries, put so that its
  emitter is where the flame is to begin (`Compiled::mouth`), with factors on how wide and how long its cards are, how fast they go and how
  strong they are (`ale_fx::Factors`). Everything else about them is the effect's own.
* **The glow** in the mouths and at the root of a lift jet's flame, in the plain round picture of 127 of the game's effects (h_1500cf27), and
  **the light** on the ship and the ground, a lamp a jet without a shadow, are ours.
* **The dust** is ours too: under 13 m over its place the lift jets raise it, under 2 m all they can. It is the game's smoke picture
  (h_ea181967, which the dust round the landed Shrike ship on m09_c has) in the colour of the game's `mtrail-dust`. The puffs begin where
  each jet meets the ground, slide away over that, up and down with it, grow, and fade in 2.4 to 3.9 s. Where there is water, none is raised.
  They stay behind a ship that flies on, but not where the map editor takes one away or puts it more than 5 m off at once (`LEAP`).
* **They harm nobody**, and stop nothing.

How strong the glow, the main engines' light and the dust are is a fit by eye to the drafts' pictures: the game adds light up another way
than those did.

### Brought down

Shot down, the ship is to become the wreck that it was made from. The change is there, though only the test hook `BF_TEST_SHIP_WRECK` makes it
yet (`viewer/src/bin/play_ship_wreck.rs`): the ship goes, with everything we put on it, its light and what it stops, and the game's own wreck
is there, mesh and collision surface (type h_09515506), and nothing of ours. No other ship on the map is touched. It lies where the ship was
then, moved or not, as that of e06 does on the slope under it, measured (`viewer/src/phoenix/wreck.rs`): its nose in the ground, 25 degrees
down, the way the ship's pointed, its right side 12 degrees down, its tail in the air; and it leans with the ground.

### What it stops

The whole ship is one placed object of the arena, as the troop ship is, so characters, shots, grenades, corpses, decals and the
cameras meet it as they meet a level's objects, and the troop ship's answers for jumps, grenades, muzzles and blasts hold in it too.

* **Outside** what is drawn is solid, with the wreck's own world material (solid metal that people slide down). The windows' panes are the
  game's glass (material 19), which decides what a shot at them sounds like and what flies off; they don't break.
* **The rooms**: every drawn face, met from both sides. On the steps a slope through their middles holds a body.
* **The guns** have the game's own surfaces for them, coarser than what is drawn, where they are when the ship is parked.
* **The furniture**: each prop its own collision surface from the game.
* **For people alone**: upright walls that nobody jumps over along the cabin's leaning sides, round everything that stands on the floor,
  round the ramp's opening just outside its edge, its rear corners cut off so that nobody catches there, and across every gap too narrow to
  walk through; under the ramp's lower half, so that
  nobody walks into its side; and over the ramp, leading whoever comes up it in through the opening.

### How it stands

As the troop ship ([troop-ship.md](troop-ship.md), "How it stands"): on the ground under its feet, leaning with it, and right for a lean of
up to 6 degrees; the log and the map editor say so where it is more. The ramp is let down until its foot meets the ground, 27 degrees on
level ground and 33 at most, which is 0.65 m lower.

* **Higher ground at the ramp's foot**: up to 0.25 m higher than under its legs is fine. From 0.3 m on the ramp lies so flat that the belly
  behind the opening is in the way of a head on it, and nobody gets up.
* **Under the ship** one can walk in front, beside and behind the ramp in the middle, under the guns, the side pods with their rockets, and
  the engines: nothing there is lower than the tallest one's head (2.74 m). The wreck's keels hang down to a metre over the
  ground from 4 m behind the cabin on, 1.4 to 2.4 m from the middle, and hold whoever comes from the side there.

It wants 35 x 26 m of open, level, dry and empty ground. The troop ship's places on sdm_e40 do for it too
([troop-ship.md](troop-ship.md), "How it stands"); no other map was searched.

### Who fits

Every character has the same body in the collision (0.4 m radius, 1.9 m high), so everybody walks everywhere. Whether his picture fits, by
the drawn model's height standing and running (the lowest place over whoever walks there, measured with the props in):

| | Height (m) | Ramp (2.36) | Cabin (2.75) | Behind the pilots (2.40) | Way into the hold (2.29 at its sides) | Hold (3.02) |
|---|---|---|---|---|---|---|
| Hawk, Brutus, Flint | 1.70, 1.88, 1.90 | fit | fit | fit | fit | fit |
| Marines, Militia, Shrikes | 2.04 to 2.10 | fit | fit | fit | fit | fit |
| Tex | 2.23, 2.14 | fits | fits | fits | fits | fits |
| Hunter Lord | 2.28, 2.36 | fits | fits | fits, with 4 cm to spare | fits in the middle; at its sides up to 8 cm into the ceiling at a run | fits |
| Shadoon | 2.62, 2.72 | head in the opening's rear edge | fits | head in the ceiling | head in the ceiling | fits |
| Seer Priest | 2.74, 2.64 | head in the opening's rear edge | fits | head in the ceiling | head in the ceiling | fits |

### Against the design

What differs from version 11 of the model, and why:

* **By the product owner's wish** after seeing the first pictures: the six seats face the nose, one behind the other against the
  walls, 1.45 m from back to back (in the design they face each other across the cabin); and the door and the consoles at the hold's
  back. For those the bunks, the lockers and the generator that stood there moved forward into the way in, the bunks at 0.6 of their
  width, the lockers at 0.7 and the generator at 0.8 of their size.
* **The windows are taller**, by his wish too, after he had seen the pictures from the pilots' eyes (#1002): 0.92 m from sill to top instead of 0.57 (y -1.42 to
  -0.5; the model has -1.17 to -0.6), mostly downward, so that the ground is seen in a landing. Whatever his height a pilot has at least 19 degrees under the
  horizon now and 11 over it; before it was 12 and 7. What went with it, all round the five windows and to our own numbers:
  * the rim's lip under them is 0.36 m lower and the rim's lower edge 0.28, so that the rim is 0.30 m wide there, as over them, and not 0.38;
  * the guns' housing has its upper edge lower by as much and is flatter, and ends under the pilots' sight. The guns hang where they hung;
  * the four consoles in the middle stand 0.2 m nearer to the wall, for their tops to be in the picture and for the big ones' knees;
  * the walls' picture is three times as fine on the cockpit's walls and ceiling as on the other rooms' (`rooms.rs` `NEAR`): 1.3 m before a pilot's eyes it
    was a blur.
* **Left out**: the guns in their racks, the ammunition, the medical kit (the rule above) and the people. Three wall panels hang there
  instead.
* **For the headroom**: the floors are 8 cm lower; the ramp's opening goes on 0.3 m farther to the tail; the way into the hold has a
  ceiling that rises to its middle; the third step up to the pilots is at the seats' backs, where nobody stands on it, and the two in
  front of it are 0.35 m deep.
* **For the way through**: the seats, the crates and the lockers stand up to 0.15 m farther out than in the design and the crates are a
  little smaller, so that there is a metre between them and the rail for a body. The lamps of the way in hang farther out, and the foremost
  pair of the cabin's 0.45 m farther back, as they were over the steps, in the Hunter Lord's way.
* **What was open is closed**: frames round the way in, the rails joined at their corners, levers and pedals that reach what they stand
  on. The hold's outside under the body is 4 cm wider and goes up to the deck, as its corners came out and one could look in there from
  below.
* **The ramp** is the later design's (#1043): one leaf, not the model's two halves that would have had to fold.

But for its windows and what went with them the cockpit's shell is the model's to the millimetre, its pictures laid on as there, and its walls inside
stand where the model has them. Its steps are the two above, not the design's three.

What differs from the drafts of what came later:

* **What closes the gaps** is the draft's to 4 mm, but for three plates that now meet the wreck's own corners: over the notch beside the hold
  (0.10 m), the winglet's joint (0.06 m) and the cover over the slit in the body (0.01 m). The underside of that cover ends 0.4 m farther
  forward, clear of the well that the landing skids are to fold into (#1043).
* **The nozzles** under the engines go 7 cm farther up into them: the draft's collar ended level with the engine's underside at one place.
* **The flames and the dust** are drawn as the game draws its effects. So the blue is a little paler than in the drafts, and the dust darker, as
  dark as the game's own: on sdm_e40, in the dusk, about as bright as the sand it comes from.

### Test hooks

* `BF_PHOENIX=<x>,<z>[,<yaw>]`: parks the ship on the map's ground with its (0, 0) at (x, z), turned `yaw` degrees
  counterclockwise seen from above. At 0 its nose points toward -z and its ramp comes down toward +z, the foot 0.6 m behind that
  place. Prints where it stands, how it leans, its props, its triangles and how long it took. Any map; it goes with the map. With
  `BF_TROOP_SHIP` both ships stand there. More of them, on any map as well: `BF_TEST_PLACE=<s>,phoenix,<x>,<z>[,<yaw>]`, with `-- --edit` or
  `-- --test` ([testtools/test-hooks.md](../testtools/test-hooks.md)). The hooks below take every Phoenix on the map, whoever put it there.
* `BF_TEST_SHIP_WALK` ([troop-ship.md](troop-ship.md), "Test hooks") walks through this ship when it is there, in its own frame.
* `BF_TEST_SHIP_TURRET=<turn>,<tilt>`: its guns turned so many degrees to the right and tilted so many up, as far as they go.
* `BF_TEST_SHIP_STATE=<thrust>,<speed>,<height>[;<s>,<thrust>,<speed>]...`: the ship does as if it flew so ("Its engines", above): the thrust 0
  to 1, the speed in m/s. It hangs so many metres over the place where it would stand, with all it stops, and stays there; from `s` seconds
  after it was put there on it has the next thrust and speed. `0.1,0,6` hovers 6 m up, `0.5,30,40` cruises, `1,40,40` is all it has, and
  `0.1,0,0;3,0.01,0` is down and lets its jets go out after 3 s. A troop ship hangs there too, and shows nothing.
* `BF_TEST_SHIP_WRECK=<s>[,<n>]`: `s` seconds after it was put there it is brought down where it is then ("Brought down", above); with `n`
  only the `n`th that came, 1 for the first.

### Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures. The ship stands on the flat test floor (`BF_MAP=flat
BF_PHOENIX=60,0`) where no other place is given. The panel of switches over the pilots was made flatter last of all: the unit tests and the
six walks below are of the ship with it, and so are Tex's walk in first person and the shots and Frags from six and four places that a placed
ship was compared by ([editor.md](../editor.md), "Verified", "Ships").

* **Unit tests** (`cargo test --lib -- phoenix`, `viewer/src/phoenix/tests.rs` with `viewer/src/ship_rooms/checks.rs`), on a ship
  made up of a few boxes, which needs no game data, and on the game's own, furnished, where the data is there. What is asked of the
  furniture, its archives and the door is asked of the game's ship alone, and so are the grenades: in the made-up one, which has no
  furniture, the console's recess in the hold's rear wall is a hole. Without the game's files, as GitHub runs them, the tests of both
  ships pass too (`BF_DATA_DIR=<an empty folder> cargo test --locked --lib -- phoenix troop_ship ship_rooms`: 71 in 45 s;
  the 4 made by hand left out). The numbers are the game's ship's:
  * From 19 places in the rooms, two of them at the windows, 900 looks from each, nothing is seen through a gap or from behind. From 60
    places on a sphere of 40 m round the ship, 1,134 looks from each, nothing of the rooms is seen but through the windows and the ramp's
    opening.
  * What stops a ray is what is drawn there: 1,500 looks from each of the 19 places (the rooms bare: a prop's own collision is
    coarser than its picture).
  * Every prop rests on what holds it, to 3 cm, and none is in a wall by more than 0.2 m. The door's leaves are where the game's own door
    has them with its joints at rest, to 2 mm, and every level a prop's row names has it.
  * A body walks the whole way in and back. Wherever else it can get to on foot (a search, about 580 places, made three times) and
    with running jumps (as many), it stands in no solid, leaves by nothing but the ramp, no window among it, and can go back. The same in a
    ship that leans 6 degrees with its nose, its tail, its left or its right side down (about 470 to 600 places).
  * The same with jumps from every place, as fast as anybody runs and slower: 586 places on level ground, 470 to 600 in each of twelve
    ships that lean by 2, 4 and 6 degrees to four sides, none wrong. It uses all processors for some minutes, so it is made by hand
    (`cargo test --lib -- --ignored --nocapture phoenix`), when the rooms or the way a body moves have changed.
  * Whoever runs along the cabin beside the rails gets past their corners from where he stands behind or before them, level and leaning by
    2, 4 and 6 degrees to eight sides: 400 runs.
  * Whoever walks up the ramp gets aboard, and down it again: from every 20 cm across it, straight on or pressed to a side, level and
    leaning by 3 and 6 degrees, the ground at its foot from 0.65 m lower than under the ship's feet to 0.25 higher: 869 ways. Whoever comes
    at it from the side gets on it (16 ways), is held beside it (44) or walks under it (38), and never stands in it.
  * Under the hull in front of the ramp 4,374 jumps on the spot come down where they began, and whoever walks across there goes
    straight on. The AI's way round the ramp leads wherever it is to: 2,254 ways, all gone.
  * 2,280 Frags thrown from the 19 places as hard as can be go through no wall and no window (239 fly out over the ramp).
  * What the wreck has open between its pieces is closed: whoever looks there from outside meets our plate or the arm first, on both sides.
    A rocket's nose is in every tube, and the pods hang from the arms.
  * The guns touch nothing of the ship in 13 turns by 4 tilts, as far as they go, and at rest nobody reaches them.
  * Every lift jet's collar goes up into the hull all round, and under its mouth there is nothing of the ship.
  * People walk under and round the ship by eight straight ways on each side, are held nowhere, and nothing is lower than 2.74 m over them.
  * The engines' rules (`ship_rooms/jets.rs`): a parked ship shows nothing; the lift jets give way to the wings between 8 and 24 m/s and are out
    half a second after it is down; a flame grows with the thrust without a jump; the dust is there near the ground alone, and not over water.
  * The wreck in its place is the game's mesh and nothing else, its nose in the ground and its tail in the air, however the ground leans.
* **The walk**: up the ramp, along the seats on the right, into the hold to the door and the consoles, back along the seats on the left,
  up the steps, from side to side behind the pilots, and out (`BF_NO_SQUAD=1 BF_HELD_LOG=1 BF_SLIDE_LOG=1`; the others than the squad's
  four with `BF_TEST_SQUAD_SLOT=0.3,me,<type> BF_TEST_GO_AT=2.5 -- --test`):

  ```sh
  BF_TEST_SHIP_WALK="0,3.5,-6.5;0,-6.6;1.33,-6.6,0.2;1.33,-0.9;0,-0.6;-0.1,0.2;-0.1,4;-0.75,6,0.5;0.5,6,0.5;0.5,4.7;-0.9,4.7;-0.1,4;-0.1,0.2;0,-0.6;-1.33,-0.9;-1.33,-6.6,0.2;0,-6.6;0,-7.8;1.9,-7.8,0.3;-1.9,-7.8,0.3;0,-7.8,0.5;0,-6.6;0,3.5,1"
  ```

  All six get to all 22 places, and none sticks or falls:

  | | Time (s) | Frames with a wall between him and the camera, and how far behind it at most |
  |---|---|---|
  | Tex | 15.7 | 14 of 221, 2.01 m |
  | Brutus | 15.3 | 10 of 214, 1.67 m |
  | Hawk | 15.3 | 9 of 214, 1.36 m |
  | Shadoon (h_e904cfa4) | 18.8 | 5 of 245, 1.38 m |
  | Seer Priest (h_119e707c) | 19.5 | 10 of 255, 1.72 m |
  | Hunter Lord (h_fece10f9, at a walk, 1.4 m/s) | 47.4 | 10 of 674, 2.18 m |

  Those are single frames at quick turns, as in the troop ship. On real maps, 22 of 22 too: Tex on sdm_e40 `-8,148,180`, Brutus on sdm_m03
  `188,12,180`, and Tex and the Hunter Lord in the ship leaning 4 degrees (sdm_e40 `185,165,180`). In first person Brutus and the
  Hunter Lord have no wall between the head and the camera in any of 888 frames.
* **Round it and under it** on foot, on the flat floor: before the nose, under the guns, behind the nose leg, under both side pods and their
  rockets, beside and behind the ship, under the engines and up to the ramp's foot from behind: Tex gets to all 23 places in 51 s and the Seer
  Priest in 71, neither is held, and no wall comes between them and the camera. The walk through the ship above was made again by Tex, Brutus,
  Hawk and Shadoon since the guns, the pods and the jets are on it: 22 of 22 each.
* **Shots**, as he turns right round firing (`BF_TEST_FIRE=hip BF_TEST_SWEEP=1,9,45 BF_SHOT_LOG=1`), from the cabin, the middle and the
  right side behind the pilots, the way in, the hold and the ramp, level and 0.6 up: 288, none through a wall or a window. As near to a
  wall as he gets, at the windows on three sides, the cabin's side and back, the door and the consoles: 96 of 96 hit it.
* **Grenades**: 20 Frags from five of those places and one of every other kind (Molotov, Gas, Energy, Sonic, Light, Sentry) go off in the
  ship. Of three Rollers one leaves, by the ramp.
* **Jumps** at a full run at twelve places, at the rails, up the steps, behind the pilots, into the hold and up the ramp: he gets behind
  nothing and is nowhere outside. **Deaths** in the cabin, behind the pilots and in the way in: his body lies on the floor there.
* **The squad** (`BF_TEST_FULL_SQUAD=1 BF_GAIT_LOG=1`): Tex goes through the rooms and out again, with the other three around him, on the
  flat floor and on sdm_e40, stands in the hold for 20 s, and comes from in front of the ship and goes back there: 146 s in all. They
  wait at the ramp's foot, and nobody runs on the spot.
* **What is seen** beside the design's pictures from the same places, and what Tex, Brutus and the Hunter Lord see on their way, in first
  person and with the follow camera: `todo/982-restored-ship/in-game/`, all of it on sdm_e40. There, too, how bright the outside is
  beside a troop ship on the same berth ("Its light"); on sdm_m03, which is lighter, and on sdm_e01, where it is night, the two are alike as
  well.
* **The taller windows** beside the build before them. From outside (`BF_VIEW_AT`), on the flat floor and on sdm_e40: from before the nose, at three quarters, from
  the side, close at the nose, its corner and its side, and from low in front of the guns and under them. From inside: at the front window and both corners,
  over the sill. From the eyes of Hawk, Flint, Tex and Brutus in both front seats (`BF_FIRST_PERSON=1 BF_TEST_SHIP_SIT=0` or `1`, `BF_TEST_SELECT`): ahead,
  down, up and at 100 degrees to both sides; flown over sdm_e40 by each of the four from the take-off to the landing (`BF_TEST_PILOT`); with the guns
  turned and raised (`BF_TEST_SHIP_TURRET`) and hanging in the air. Nothing of the nose, the guns or the legs is before the windows, nothing shows through,
  and it is the same ship. From behind, as the chase camera has it, seven pictures of her parked and flying are those of the build before, to the pixel.
  Unit tests: how far down and up the pilots see (`the_pilots_see_out`), the consoles at the foot of it (`the_consoles_are_at_the_foot_of_the_view`), and no part
  of the ship before the front window with the guns in 21 poses (`the_nose_is_out_of_the_pilots_sight`); and those above, the jumps by hand among them, made
  again with these windows.
* **The guns, the pods, the arms and the engines** beside their drafts, from the same places: `todo/982-restored-ship/built/phoenix-built.png`
  (sdm_e40; parked, the guns turned, hovering 6.5 m up, steady flight and full thrust, the last three by `BF_TEST_SHIP_STATE`).
* **The map's light changed** while the ship stands there (`BF_EDITOR_LIGHTING="1,night;4,own" -- --test`, on the flat floor): at night the
  hull is as dark as what stands round it, and the rooms are as they are by day, to a level of 255; with the map's own light again six views
  are, dot for dot, those of a run in which it never changed.
* **Without the hook nothing changes.** (Checked for the ship as it was before its guns, pods and engines came on; with them the flat floor and
  sdm_e40 again, 75 frames each: no picture differs.) Against the build before it (81fd7653, the troop ship's): e10, sdm_e34 with three bots, m03_a, e40
  and e06, 160 frames each, and the troop ship walked through (420), in first person with shots and Frags (200) and with the squad on
  sdm_e40 (160): no picture differs by a pixel. The schedules hold the same systems in the same order (`BF_SCHEDULE_DUMP=1`). Since the map
  editor places ships there is one schedule more, `ShipsUpdate`: [editor.md](../editor.md), "Verified", "Ships".
* **Times.** Parking the furnished ship takes 0.2 to 0.6 s (the troop ship 0.5 to 0.9 s), about a second the first time its files are
  read, once, as the map starts. It is 14,552 triangles (hull 4,372, guns 880, rooms 1,090, ramp 1,120, glass 12, furniture 7,078), its collision 12,040
  and 1,224 for people alone, without the ramp's. Frame times, from before the guns, the pods and the engines came on, when it was 11,470 (sdm_e40, `BF_START=6 BF_PHOENIX=-8,148,180 BF_TEST_SETTINGS=vsync=false
  BF_FRAME_TIME_LOG=1`, no capture, the middle frame of a run of 20 s, two rounds), in ms: 7.7 and 6.7 with the ship before him, 7.2 and
  6.1 with a troop ship there, 7.5 and 6.6 with neither; 7.7 and 6.9 in the cabin, 7.8 and 7.9 in the hold, 7.4 and 7.8 in the troop ship's
  crew room. Other programs ran on the machine meanwhile, so half a millisecond says nothing; a round that they slowed much more was left out.

### Not done

* The rest of #982: guns that turn and fire, rockets that fly,
  damage and the crash, sounds, lights outside.
* **The wreck** just takes the ship's place: the blast that is to hide that, the fall, and what becomes of those aboard aren't there (they
  drop to the ground), and shots' holes in the hull stay in the air.
* **The door, the consoles, the panels, the bunks** are scenery: no prompt, nothing opens.
* **The AI knows no way through it**, as through the troop ship: a squad waits beside the ramp.
* What the troop ship's page has under "Not done" about lamps that light a character outside, slow corpses and the way round the ramp on uneven
  ground holds here too.
