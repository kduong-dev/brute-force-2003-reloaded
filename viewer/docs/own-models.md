# Reloaded's own models (#1022)

Things made for Reloaded, not the game's, built into the program and put on a map by the map editor as its
scenery is. The first is the Confederation's **capital ship**, the squad's ship in the game's movies, 800 m
long: the game's data has pictures of it and no model. `src/own_models.rs` (the library: what the models
are, reading their files), `src/engine_glow.rs` (the light of their engines), `src/arena/solids.rs` (their
collision) and in bf_play `src/bin/play_placed_models.rs` (one on a map). The game has nothing like this:
where nothing else is said, what's here and its values are Reloaded's own.

## The files

`viewer/assets/own/`, built into the exe (`include_bytes!`), so the release's zip holds them and a player
has nothing else to download:

| File | What | Bytes |
|---|---|---|
| `capital-ship.glb` | the near model: 40 parts, 40,514 triangles, 10 materials, 4 pictures (JPEG: the hull's plates and a tread plate, each with its bumps) | 3,843,976 |
| `capital-ship-far.glb` | the far model: 23 parts, 11,196 triangles, no pictures (it wears the near one's materials) | 966,128 |
| `capital-ship-collision.glb` | the collision: 34,254 triangles in 2,018 closed solids, positions alone | 467,680 |
| `capital_ship.py` | the Blender script that writes all three: it builds the shapes and paints the pictures by itself, and reads no file | not built in |

**Only things made for Reloaded go in this folder**: the repository is public. The ship is our own work, shaped
after what the game's movies show of it (its proportions were measured in their shots), with none of the game's
files in it: no model, texture, picture or frame. The product owner approved these four files. own_models.rs's
test `the_files_hold_only_the_scripts_textures` checks that the near file holds the script's four pictures and
no other, and that the other two hold none.

The .glb files are read with the `gltf` crate, which Bevy's own loader is built on (it was in the program
already; `Cargo.toml` names it so that own_models.rs may use it). Bevy's loader itself isn't used: it hands
a model over some frames later, and a capture has to repeat to the frame; it makes no smaller levels of the
textures, without which the plates shimmer from a few tens of metres; and it takes a mesh's first vertex
colours, which the far file has all white (its real ones are the second set).

## On a map

A map file names a model in words, in a source of its own:

```json
{ "id": 1, "kind": "model", "source": "reloaded", "name": "capital_ship",
  "at": [-397.67, -76.8, 39.67], "yaw": 1.5707964, "air": true }
```

* `source` is `reloaded` and `name` the model's (`OwnModel::name`), where a piece of the game's has its
  level and its type's hash. `light` and `sunk` may follow as on any placed thing ([editor.md](editor.md),
  "The file"); `air` is true for one that hangs, as a ship does (one on the ground goes up and down with it
  when the ground is shaped). `at` is the model's place: the middle of the ship's length and breadth as its
  script has them, at the height of its **lowest point**, so it's set on the ground as a building is. In the
  .glb files' own frame (x to the bow, y up, z to starboard) that point is 84.8 m under the origin
  (`OwnModel::keel`): a height of the script's, a deck's or a lift's stop, is 84.8 m more over `at`. At
  `yaw` 0 the bow points to +x, at a quarter turn (1.5708) to -z.
* **A program without the model** says so and goes on: an entry of a source or a name it hasn't got is
  skipped with a problem on the console and in the status bar, and kept, so saving the map writes it back as
  it was. 0.2.1 and older don't know the kind: "placed thing 1: a thing of a kind this demo doesn't know
  ("model") (skipped)", the rest of the map loads, and their save keeps the entry too. But without the ship
  the characters saved on it come down to the ground under it, and that's where such a save has them (in
  0.2.1 four guards on the pad and the walkway were saved 134 and 80 m lower; crates, a hummer, turrets, a
  gun and medkits kept their places). A map with people on the ship is better not saved in an older version.
* **What stands on it** is made after it. A character or an object comes down on the floor under its place as
  it's made, and a model comes in once the scenery list has been read, some seconds into a load: made first, a
  guard saved on the ship's deck would stand on the ground under the ship, and the next save would have him
  there. So of a file with a model in it the model is asked for first, before the rest of the scenery (a large
  map's takes minutes), and the characters and the objects wait till it's in (`OwnModels::hold`, `release`).
  They wait as long as it takes: if it never came they'd be left out with it, said to be so when the load
  gives up (play_editor_maps.rs `LOAD_WAIT`, 60 s), and kept in the map as the file has them. What stands on a
  piece of the game's doesn't wait for it, as in 0.2.1: a guard or a pickup saved on a rock comes down to the
  ground under it when the map is loaded again, and from one past the edge the guard is brought onto the
  ground and the pickup falls out of the map. (A crate and a gun stay.)
* **Past the edge and over holes.** A made map ends at its ground's edge (#674) and what goes over it falls
  out of the map. The ship is longer than most grounds, so its decks reach past the edge, and what stands on
  them, or on any piece of scenery put there, now has a floor: it doesn't die or get brought back. So it is on
  one the editor has just moved, once it stands still. Far above the ship it's the void as before: nothing
  that lies or is put there is held by a hull tens of metres down ([editor.md](editor.md), "The edge of a
  created map").

## In the editor

The scenery list (P) has a group of its own, **Reloaded**, before the levels'. (It comes with them: the list
is read the first time it's wanted in a session, 2.4 s on the machine it was measured on. The menu still
opens on the first piece of a level's, whose see-through copy doesn't fill the view.) A model has a picture
(kept between runs under `OwnModel::stamp`, a hash of all it's made from, so another version of the model gets
a new one), a see-through copy at the pointer, and all the tools a piece has: move, turn, lift, sink, copy,
paste, delete, undo, the light switch. What's different is for its size:

* it goes down 480 m ahead with the tools' distance as it starts (a piece: 4 m), 420 to 1,200 m as the wheel
  sets it (`ahead`), so that the camera isn't inside it;
* with one on the map the pointer reaches 2,200 m (`FAR_REACH`; without: 300 m, `PICK_RANGE`), so it can be
  picked and dragged from where it's seen whole, and from where F puts the camera (1,690 m off its middle);
* the mark under one in the air is a ring 16 m in radius (`ring`), to be seen from there.

## How it's drawn

* **Two models.** The near one shows up to 900 m off the ship's box (`OwnModel::far_from`), the far one from
  there on, with 5% of slack so that a camera about there doesn't switch them back and forth (`detail`,
  `far_wanted`); through a scope the distance counts as shorter by the zoom. So on a made map, 1,024 m a
  side at most, it's the near one nearly everywhere. A frame costs no more with it ("What it costs"), and at
  800 m the far one could still be told from it: it leaves out the lit windows and the smallest blocks. Both
  have all their textures' smaller levels.
* **The colours are lifted.** The files' hull is nearly black (`capital_ship.py` COL: 0.04 to 0.06 of the
  light given back), painted by the movies' frames, which are lit for it. Under the sky battle map's sun and
  ambient light it was all black, its plates and seams not to be seen. Two things are done as the files are
  read, the files themselves left alone:
  * `File::texture`: the script divides a part's colours by its picture's mean brightness, so that the
    picture adds its seams and no more, but takes the mean of the picture's own numbers, where light is
    worked out in linear ones. Everything with a picture came out at about two thirds of its colour (in
    Blender as well); the material makes up for it. **If the script is put right, this has to go.**
  * `lifted` (`OwnModel::lift`, 2 for the ship): a nearly black colour gives back up to twice as much
    light, a brighter one less, one as bright as the pale panels (LIFT_TOP, 0.6) no more than it did. The
    hues, the colours' order and most of what tells one dark plate from the next stay (a power curve, tried
    first, made them alike). It gives off no light: in the dark it's as dark as before.

  Two was chosen by eye beside the movies' frames, on the sky battle map (Cold Drift, its fourth draft), in
  four views: from the stern, the bow, the south-east and an asteroid. The hull is to read as black or a very
  dark blue-grey, its seams just visible where the sun falls, the pale panels, lamps and lit windows standing
  out. The dark hull's pixels on the screen, of 255 (each view's 25th, 50th and 75th percentile), and how
  many times as bright the middling pale one is:

  | lift | 25th | 50th | 75th | pale to dark |
  |---|---|---|---|---|
  | 1, the script's colours | 15 to 19 | 23 to 29 | 31 to 46 | 2.0 to 2.8 |
  | 2, the ship's | 20 to 24 | 27 to 32 | 38 to 54 | 1.7 to 2.4 |
  | 3 | 22 to 27 | 30 to 34 | 42 to 59 | 1.6 to 2.2 |
  | 6, tried first | 28 to 32 | 36 to 38 | 50 to 70 | 1.3 to 1.9 |

  Plate by plate, with 6 and with 2: two that face the sun, (92, 95, 122) and (74, 74, 95), (77, 81, 106) and
  (58, 61, 79); one of the deck, where the sun is low, (32, 38, 51) and (27, 32, 42); one in the shade, (24,
  30, 43) and (16, 20, 30). The movies' dark plates are from (20, 18, 25) to (57, 70, 87). Six was picked by
  the whole ship's brightness against the movies', pale panels and all: the numbers agreed, and the hull was
  a grey one. So compare plate with plate, and hue as well as brightness.
* **The map's light makes its look as much as its own colours do.** In that draft's first light the ship was
  lilac on the sides the sun doesn't reach: 27 to 45 of a hundred of the hull's pixels were purple (green the
  least of the three). The map's second light did it (`lighting.fill`: as strong as the sun, from below, in
  (0.897, 0.574, 1.0)). Changed one at a time: without that light 0 or 1 in a hundred were; with a grey ambient
  light as many as before; without the map's lamps more. Those, 52 of them along the hull, reached 80 m each
  and lit the whole of it: seen from the asteroid, the dark hull's middling pixel was 99 with them and 70
  without. So for a dark hull: a weak second light, blue rather than purple (the draft now has 0.25 of (0.55,
  0.66, 0.85)), and lamps that reach 14 to 28 m, which make pools of light on it. The draft's sun, (0.9, 0.86,
  1.0), has more red than green and leaves the plates that face it a little mauve; (0.86, 0.9, 1.0), tried,
  makes them blue-grey as in the movies.
* **Its rooms are dark.** The bay, its two docks, the corridor, the hall, the lift's shaft and the stair are
  the model's rooms (`OwnModel::rooms`: boxes and a drum in the files' frame). The walls of most are the
  hull's, so each part is split in two as it's read: the triangles that face into a room (`faces_a_room`:
  the place 5 cm in front of their middle is in one), flagged indoor as a building's inside parts are, and
  the rest. On a level the rooms take the level's indoor light. The test map lights an indoor surface as an
  outdoor one until it has an indoor light, which would have the sun shine through the hull: there the rooms
  have a light buffer of their own (`rooms_light`) that keeps the sun and the fill out. What's left is the
  map's ambient light, the map's indoor light once it's set, the ship's own lamps (which glow but light
  nothing) and any light the map's maker puts in. The light switch turns the whole ship, as it does any
  piece. (A character in a dark room is lit as outside, as in any placed building on a made map: nothing
  darkens them by the room they're in.)
* **Shadows and fog** as other placed scenery: it takes the map's fog, and casts no shadow (none does).

## Its engines

In the movies the ship's nozzles hold a pale, almost white light with a soft green halo round it. The files
have a disc at the bottom of each nozzle that gives off more light than the screen can show, so it was
plain white, in a dark bowl. `src/engine_glow.rs` and its shader, `engine_glow.wgsl`, make the light
instead, **by code alone**: there's no picture in it, the .glb files and their script are as they were, and
a map says nothing about it. Both models have it, it goes where the ship goes, and it stands still.

**What the movies show**, measured in the frames of four of them (640 x 480, the picture 432 lines of it),
in linear light, with what's behind the halo taken away. The nozzles are 10.7 m in radius on the two side
engines and 13.4 m on the middle one:

| Movie | Seen | In the middle (of 255) | The halo's red : green : blue | It falls to 1 / e in |
|---|---|---|---|---|
| MB15 | from behind, far off, over black space | (212, 250, 212), (213, 249, 209) | 0.46 : 1 : 0.49, 0.51 : 1 : 0.56 | 3.8 and 4.0 pixels: 1.6 and 1.7 radii |
| MB19 | from behind and above, nearest, over a blue planet | (243, 252, 251), (239, 252, 250) | 0.47 : 1 : 0.93, 0.41 : 1 : 1.03 | 4.8 and 5.5 pixels: 0.52 and 0.59 radii |
| MB05 | from the side and behind | (229, 252, 190) | 0.59 : 1 : 0.43, 0.57 : 1 : 0.38 | 2.8 pixels toward the bow, 1.8 down: 0.45 and 0.29 radii |
| MB03 | from above the stern | (228, 252, 218), the nozzle round it (137, 153, 116) | | nothing to be measured past the nozzle |

(Each the mean of the movie's frames 30, 40, 50, 65 and 80, MB19's of its 76, 80, 84 and 88, counted from 1 at
the movies' 29.97 a second. Two values are its two side engines'.)

* The halo falls off as an exponential does, round the light, and it's the camera's, not light in the air:
  it's 2 to 5 pixels near by as far off (in MB15 it stays 3.8 to 4.0 while the ship flies off and its
  engines draw together from 25.6 pixels to 21.7), and in MB19 it's drawn out into a star along the
  picture's sides (left out here). None of the movies shows a plume, so there's none.
* **Which engines burn**: the two side ones in MB05, MB15 and MB19, the middle one alone in MB03; no movie
  shows all three. Here all three do, as they did in the model's files. Each is a line of `engines` in
  own_models.rs.
* In MB05 and MB19 the plates beside the nozzles are lit green as well. Here nothing beyond the nozzles is:
  the hull is to stay dark (the product owner). What's to be seen of green over it is the halo in front of
  it.

**How it's made**

* **The inside** (`insides`): the disc, pale in the middle and greener to its edge, and the bowl, lit
  green, brightest at the disc. They're drawn in place of the files' own, which are left out by where they
  are (`Engine::holds`), as one more part of each model, of a material that no light changes and fog does.
* **The halo** (`halo`): the light's glare, as the camera has it. It's no picture on a card: the shader
  gives each pixel light by how far it looks past the middle of what the rim leaves to be seen of the disc.
  So it's round, with the light in its middle, from wherever it's seen, and there's nothing in it to
  shimmer. It's held to be where the line of sight goes through the rim's plane: what stands in front of
  the nozzle hides it, the middle engine's housing or a rock, and the ship's walls round the nozzle, all on
  the plane's other side, don't cut it off at a line. It's whole from right behind, and goes down evenly to
  nothing at 90 degrees, where the last of the nozzle's inside is out of sight; at MB05's 50 degrees it's
  0.19 of the core at the disc's edge, for the 0.14 to 0.28 measured there.
* **Its size** is MB19's near by (`FADE`, 0.55 of the nozzle's radius) and MB15's far off (`SPREAD`, 0.9 of
  a hundred of the picture's height): the greater of the two, which is the second from 620 m off for the
  side engines and from 780 m for the middle one.
* It's drawn by a pipeline of its own, among the see-through things, and not as a new kind of bevy's
  materials: that puts systems into `PreUpdate` and `PostUpdate`, and bevy sorted both anew (60 of the
  one's 64 systems and 115 of the other's 154 moved, [testtools/captures.md](testtools/captures.md)). As it
  is, every schedule's order is what it was.

**Measured and by eye.** From the movies: the halo's colour, its size and its fall, and how bright it is at
the disc's edge. By eye, beside their frames: the light of the disc and the bowl (the movies' numbers are
what the whole comes to, halo and all), and the angles at which the halo goes. (An earlier form, light in
the air behind the rim, was right from behind, but from an angle its middle was 0.8 to 1.1 radii off the
light, as a plume's is.) What it comes to, on the sky battle map from the movies' angles and distances (the
halo's own numbers from the picture with it less the one without):

| | The movies | Here |
|---|---|---|
| In the middle, near by (MB19) | (243, 252, 251), (239, 252, 250) | (245, 255, 238) |
| In the middle, far off (MB15) | (212, 250, 212), (213, 249, 209) | (224, 255, 214), (226, 255, 216) |
| The halo falls to 1 / e in, near by (MB19) | 0.52 and 0.59 radii | 0.52 radii |
| Far off (MB15) | 0.89 and 0.92 of a hundred of the height | 0.89 and 0.90 of a hundred |
| Its colour (MB15) | 0.46 : 1 : 0.49, 0.51 : 1 : 0.56 | 0.48 : 1 : 0.52 |
| Its middle from the light's | on it | 0.13 radii off at MB19's angle, 0.01 at MB05's, 0.16 and 0.26 at MB15's, where the three run into each other |

The see-through copy at the pointer has the lit insides and no halo. The editor's picture of the ship is
taken from its bow, as every piece's is from its front, so no nozzle is to be seen in it. (The halos are put
in it all the same, for a picture that would see them.)

## Its collision

The third file is what's walked on, shot and flown into: the ship's shapes without their small detail, 2,018
closed boxes, wedges and rings that run into each other. All of it is `SOLID_METAL`, by which steps sound,
and shots spark and leave holes. `src/arena/solids.rs` puts it into the arena, beside what the other pieces
do, with four differences that its size makes:

* **Each solid is a body of its own**, all under one object number. The arena tells whether a point is in a
  rock by counting how often a ray crosses one body's faces, which holds for one closed shape: a point in
  two that overlap would count as outside.
* **A triangle is listed only in the cells it's over**, not in all those of its box. The arena is a flat
  grid of 2 m cells: a deck plate 290 m long at an angle is over 300 cells, and its box covers 15,000. The
  ship makes 0.65 to 0.72 million entries whichever way it's turned; by the boxes it would be 0.9 (square to
  the axes) to 2.4 million (at 45 degrees), and every shot and step there would look through three times as
  many triangles.
* **It stands still again after a move.** What the editor moves is met as a moved object, whose triangles
  are looked through one by one: right for a hummer's 588, not for 34,254. A third of a second after it's
  let go of (`settle`, STILL_FRAMES), it's put back into the cells where it is.
* **A deleted one's triangles are used again** by the next, so placing and undoing for an evening doesn't
  fill the arena.

What's asked of the arena gives the same answers as with each solid put in as a piece of its own, in all the
cells of its box (the test `the_ship_is_met_as_its_solids_are`, 2,000 places: floors, rays, insides, pushes,
steps). The bay lets the game's troop ship through, 53 x 37 m and 19.8 m high, whatever way it's turned,
with 3.5 m to spare (`a_troop_ship_fits_through_the_bay`: its outline swept from under the keel to 5 m over
the walkway).

The lift's platform and its rails stand still at the hall's floor: the lift's stops are #1015's.

## What it costs

Measured on the machine this was built on, a debug build beside four other builds and games, so a range:

| | |
|---|---|
| In the program | the three .glb files, 5,277,784 bytes; compressed as the zip does it, 1,730,751 (computed, not a zip made) |
| Made, once a map | 0.3 s (58 runs: 0.14 to 1.0 s, the slow ones beside other builds): pictures and their smaller levels, meshes, collision (`BF_TOOLS_LOG`: "made in") |
| Put in the arena | 60 ms (66 times: 36 to 243 ms), each time one is placed or stands still again after a move |
| A frame with the whole ship in view | 3.9 ms without the ship, 3.9 with the near model, 4.2 with the far one (medians, 1280 x 720, no VSync, 447 m off its box); in a second round, with more running beside it, 6.7, 6.6 and 6.8 |
| The engines' light | nothing to be told: 8.3 and 8.8 ms a frame without it and 7.9 and 8.5 with it, 260 m behind the stern; 6.9 and 8.0 without and 6.2 and 6.9 with it, 40 m behind the middle engine, whose halo is all over the picture there (medians, the two in turn, on the busy machine) |

So the ship can't be told from none in the frame's time; what's felt is the third of a second as it's
first made (a loading map's, or the first look at it in the list).

A large map loads somewhat slower with it: a draft of 1,205 pieces of scenery took 92 and 105 s from the
program's start without the ship, 109 and 119 s with it (`--edit`, in turn, on the busy machine). That
isn't the ship itself, which is in after a third of a second, but the arena: it's copied for each piece put
in, and then holds the ship's triangles too. With #1011, which puts the pieces in together, the same map
takes 16 to 17 s, with the ship or without (this branch and that one merged for a try).

## Adding another

1. Write the three files into `viewer/assets/own/` with whatever makes them (a script beside them, that
   reads nothing): the near one with its pictures (JPEG or PNG, each side a power of two), the far one whose
   materials have the near one's names, and the collision, closed solids of positions alone. Metres, x to
   the front, y up; the nodes may be moved and turned, not mirrored.
2. Add an `OwnModel` to `MODELS` in own_models.rs: a name (kept for good, as players' maps name it), its
   title, its length, its keel (the lowest point under the files' origin), the world material a step on it
   sounds like, its rooms, its engines (each nozzle's rim, radii and depth in the files' frame, pointing
   straight aft; none: `&[]`).
3. The tests of own_models.rs go over every model of the list (the sizes agree, both levels can be drawn).
   Those of arena/solids.rs are about the ship alone: its solids are closed and are met as they should be.
   Give a new one the same.

## Test hooks

| Hook | Does |
|---|---|
| `BF_OWN_DETAIL=near\|far` | that model of each placed one shows at any distance |
| `BF_TEST_SCENERY=<s>,reloaded:capital_ship`, `BF_TEST_SCENERY_PLACE=...` | the scenery tool's hooks ([testtools/scenery.md](testtools/scenery.md)) take one by its name |
| `BF_TEST_GOTO_LEGS=<x>,<z>[;<x>,<z>...]` | [testtools/test-hooks.md](testtools/test-hooks.md): the autopilot goes on from `BF_TEST_GOTO`'s goal in straight legs, for walking the ship's corridors |
| `BF_TOOLS_LOG=1` | each model made, put in the arena, changed for its far one and stood still again, with how long it took, and all let go of as the map is left |

## Verified

(#1022's build, on one machine, a debug build; the maps, the pictures and the logs aren't in the
repository.)

* **Unit tests**: the files and what's in them, the names, the three files' sizes, both levels made ready, the
  rooms, the colours, the pictures' smaller levels, what the stamp covers (own_models.rs); how the engines'
  halo falls off, their insides, which of a file's triangles are theirs (engine_glow.rs); the solids, their
  cells, the same answers as from each on its own, moved and stood still again, the troop ship through the bay
  (arena/solids.rs); when the far one shows, where a new one goes, how far the pointer reaches, what of a map
  file waits for the ship (play_placed_models.rs); a map file's entry, and one of a name or a source this
  build hasn't (play_editor_maps.rs); a deck past the edge, one far down and one that has just moved
  (play_editor_edge.rs).
* **Walked**, on the flat test map with the ship at (0, -1.05, -170), yaw 0: Brutus, the squad's largest,
  Hawk, its smallest, and Tex, from the bay's walkway, once round it and out on both jetties, down the
  corridor, through the hall and up the stair's 144 steps to the deck, 62 legs, none stuck and none fallen:
  ```sh
  BF_TEST_MAP_FILE=<map>.json BF_NO_SQUAD=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1500 BF_CAPTURE_EVERY=60 \
  BF_TEST_WARP="8,me,-61.79,-170,0,79.75" BF_TEST_GOTO="-61.79,-170,-61.79,-170" BF_TEST_GO_AT=9 \
  BF_TEST_GOTO_LEGS="-61,-162;-57.8,-154.6;-51.7,-142.4;-39.8,-135.9;-31.2,-132.2;-23.1,-131.3;-23.1,-137;-23.1,-131.3;-15.1,-132.2;-4.2,-137.2;6.4,-143.4;11.5,-154.6;14.7,-162;15.5,-170;9.9,-170;15.5,-170;14.7,-178;10.3,-187.8;3.9,-199;-7.7,-204.6;-23.1,-209.7;-37.3,-205.1;-51.2,-198.1;-54.8,-192.2;-57.8,-185.4;-61,-178;-61.8,-170;-66.5,-169.2;-76.6,-169.2;-76.6,-140.5;-81.6,-140.5;-81.6,-164;-81.6,-178;-76.6,-182;-76.6,-199;-74.7,-201;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-205;-83.3,-205;-83.3,-209;-74.7,-209;-74.7,-208.3;-68,-208.2" bf_play --test
  ```
  Tex as well: the round pad, both strips to the stern, the middle deck, down into the yard and up again,
  out to the bow's tip.
* **On it**: shots spark and leave holes, a grenade rolls, goes off and leaves its mark, a turret on the pad
  fires, and its wreck stays there. Guards, crates, a hummer, medkits, turrets and guns saved on the pad,
  the deck and the walkway are where they were when the map is loaded again, in edit mode and in play,
  whether the file has the ship first or last; so are four guards and two crates of a large map whose file
  has the ship last, after 1,239 pieces of scenery and 48 lights (the ship goes in first).
* **Over the void**, on a map 1,024 m a side with holes: F5 on the deck puts the squad round the leader
  there; off its side one falls, dies and comes back on the ground.
  * Two guards, a crate, a medkit and a gun saved on the walkway, past the edge of a flat map 64 m a side and
    over the holes of a copy of a large one; and a rock the editor moves over the void there, a guard, a crate
    and a medkit put on it, and F5 pressed on it. All keep their places, in edit mode and through ten seconds of
    play, the medkit comes to rest once, and nobody dies. The program from before takes the guard and the squad
    off the rock to the ground's edge, and its medkit comes to rest 60 times. On the flat map, the ship at (0,
    -1.05, -170) and the rock (m14_a h_0f1805dc) its placed thing 20 at (50, -61.05, 0):
    ```sh
    BF_TEST_MAP_FILE=<map>.json BF_TEST_HELP=0.2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=429 BF_CAPTURE_EVERY=15 \
    BF_EDITOR_EDIT="8,select,placed:20;8.3,move,10,0;8.6,move,2,0;9,select,none" \
    BF_TEST_NPC="11,h_1639d89c,enemy,frozen,61,0,-33.92" BF_TEST_PLACE="11.3,Medkit,63,0,0,0.5;11.6,Supply crate,61,-1.5" \
    BF_TEST_FREECAM="9.5,-50,81.5,-170,90,-10;12,62,-43.92,14,0,-15;13.5,62,-30.92,1.5,0,-89;25.5,-50,81.5,-170,90,-10;27,62,-43.92,14,0,-15" \
    BF_TEST_POINTER="13.5,0.5,0.5" BF_TEST_PLAY=14.5 BF_TEST_EDIT=24.5 bf_play --edit
    ```
  * The ship's pad 64.6 m under a ground 32 m a side: a medkit under which a hole is cut falls and lies on the
    pad; a guard saved past the edge and the mates of a leader who stands a metre from it are put on the
    ground. The program from before left the medkit in the air, and put the guard and the mates on the pad.
* **The tools**: listed first with its picture (made in one run, read from the disk in the next), the
  see-through copy, placed, moved, turned, copied, pasted, undone, redone, deleted and brought back, lit
  indoor, put on the ground, looked at, dragged from there across, up, and down into the ground with Alt,
  saved, loaded.
* **0.2.1's program** on a map with the ship: no crash, the entry skipped, said, and written back by its
  save (with the four guards that stood on the ship on the ground: "On a map").
* **Its hull's colours**: the sky battle map's fourth draft in four views, with the lift at 6, 3, 2.5, 2, 1.5
  and 1 beside the movies' frames; the hull's pixels are the ones the lift changes, the ship's those that
  differ from the map without it:
  ```sh
  BF_TEST_MAP_FILE=<Cold Drift>.json BF_TEST_HELP=0.2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=676 BF_CAPTURE_EVERY=15 \
  BF_TEST_FREECAM="38,-250,30,480,44.62,-8.1;40,-89,3.2,60,69.59,1.88;42,-255,100,-540,160.52,-12.95;44,-215,130,520,22.71,-15.01" \
  bf_play --edit
  ```
  (frames 585, 615, 645 and 675; the map has to be in by 38 s). Then in daylight, on the flat map with
  sdm_e40's sky. The rooms, whose walls aren't as dark, lose little: the hall's middling pixel is 36 for the
  44 it was with 6, and 19 for 23 on a map without an indoor light.
* **Its engines**: beside the movies' frames, at their scale, from MB19's angle (394 m off), MB05's (600 m)
  and MB15's (1,884 m); from right behind, at 40, 75 and 90 degrees and more, and from 6 m to 1,900 m off;
  in a nozzle, beside its rim and under it: no edge, and no line where it meets the hull. With either model
  at any distance; in a map's fog and out of it. From 100 degrees round on the pictures are the ones
  without it, to the pixel. Two runs of the same views gave the same pictures, and in 121 frames of a
  camera that goes round the stern the light goes down evenly, never by more than 2.6 of a hundred of the
  whole from one frame to the next. Moved, turned, copied, pasted, deleted, undone and redone, it goes with
  the ship, and the selection's box is as before. Six levels, the test map and two made maps, all without
  the ship: the pictures the same as before, to the pixel, and the state logs too, but for the ids and one
  line of the test map's as it loads, in which two runs of one program differ as well. The views of the flat
  map, the ship at (0, -1.05, -170), yaw 0:
  ```sh
  BF_TEST_MAP_FILE=<map>.json BF_TEST_HELP=0.2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=211 BF_CAPTURE_EVERY=15 \
  BF_TEST_FREECAM="0.3,-620,100,-170,-90,-1.5;5.5,-385,95,-110.5,-90,-2;6.5,-450,110,31.5,-45,-5.7;7.5,-375,92,140,-15,0;8.5,-308,92,150,0,0;9.5,-170,110,130,30,-4;10.5,-1200,160,-170,-90,-3" \
  bf_play --edit
  ```
* **Through a scope**: Flint on the ground with her L-Shot-75, the ship at (0, 40, -1400), yaw 90 degrees, its
  stern 1,042 m from her. The near model shows at both the scope's levels (5 and 15 times), the far one
  before and after it, and the lights are the same green with their halos round them. With
  `BF_DETERMINISTIC=0`, which draws as a live run does, the pictures are the same to the pixel:
  ```sh
  BF_TEST_MAP_FILE=<map>.json BF_CHARACTER=1 BF_NO_SQUAD=1 BF_TEST_GOTO=0,0,0,0 BF_CAMERA_YAW=0 BF_CAMERA_PITCH=0.02 \
  BF_TEST_SCOPE_PRESS=12,14,16 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=271 BF_CAPTURE_EVERY=15 bf_play --test
  ```
  With `BF_TEST_LEVEL=18,sdm_e34` the model is let go of as the level comes in (`BF_TOOLS_LOG`).
* **Lit and in fog**: on sdm_e34 the rooms take the level's indoor light and the deck its sun; on the test
  map the rooms are dark till a light is put in them; the map's fog takes the ship as it does the rocks
  beside it.
* **The rest as before**: six levels (sdm_e34, e34, the tutorial, sdm_e10, m09_b, mp1; 50 frames of each)
  and the test map give the pictures of main's code built with this branch's `Cargo.toml` and `Cargo.lock`,
  none different (against main's own build a pixel here and there, as with any change to the dependencies:
  [testtools/captures.md](testtools/captures.md)); a made map without the ship differs from main only where
  main's two runs do, in the frames it's loading in. Every schedule main has runs its systems in main's
  order, but for `rooms_light`, added to `LightingUpdate`. What the reviews changed after that (a moved
  piece, how far down a floor may be) leaves sdm_e34 and a made map with rocks, guards and pickups the same
  too, in play: 43 pictures, and the state logs but for the ids.
* **Not tried**: flying through the bay (the chopper is on a branch of its own; the troop ship's shape was
  swept through it), the lift (#1015), a release's zip on a clean machine.
