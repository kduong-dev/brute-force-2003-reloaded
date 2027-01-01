*Part of [nav/](README.md).*

## Made maps: a walk graph from the map's own collision (#720, Reloaded's own)

`src/bf/walk_field.rs` makes it, `src/bin/play_made_nav.rs` asks for it and puts it in the game,
`src/bin/play_nav.rs` (`made_point`, `made_link`, `held_up`) and `src/bin/play_routes.rs` (`bot`) walk it.

The game's AI walks the world points its levels' data place by hand ([graph.md](graph.md)), and nothing in the
game makes points. A map made with the map editor ([editor.md](../editor.md)) has none, so there the squad, the
NPCs and the bots had no routes: they walked straight at where they were going and stood at the first wall, hole or
shore. Now such a map's finished collision is looked through once and gives the points and their links. Everything
after that is the levels': the same search, the same own point, the same walk, the same goals. The bots' AI is the
campaign's brain with more to walk on, not another one.

**When it is made** (`after_load`, `at_play`): once a map file's last piece is in, on a thread of its own, so the
load takes no longer; and again at each start of play from the map editor (F5), before its first frame, from the
map as it was changed. In a run made to repeat (`BF_CAPTURE`, #240) the first is made at once too, so no frame
hangs on how long a thread takes. A change made in edit mode is in the routes from the next F5; nothing makes the
graph again while playing. A level of the game's never gets one: its own points are its graph, walked as before.
Nothing is kept on disk. With something put down more than 16 km from the map's middle (MOST_FAR) there is none either, and
the log says where it is: the field keeps a number for every tile of the rectangle round them all, a gigabyte for two pieces
500 km apart. No map file can have one there, its places being within 10 km; a hook or the editor could. Once it's taken away
again there is one from the next F5 (`Arena::squares` leaves out what was taken out of the map, whose triangles stay in the
arena's index).

**From where** (`seeds`): every character in the world, and the pickups, turrets, breakables and vehicles on the
map. The ground joined to one of them gets points; a roof, a mountain top or the ground inside a rock that nobody
can walk to gets none. One on a top of its own, joined to less than 4 m2 (TOP: a turret's, a crate's, the crate's a pickup lies
on), counts for the ground beside it, and the top gets no point: nothing would lead to it, and whoever gets up there is found by
the ground beside it.

Where all that ground is small, under a quarter (SMALL) of the largest there is on the map, **the largest gets points too**, with
nobody on it yet. Play starts where the editor's crosshair is: a player alone on top of Deep Relay's tower had a graph of 9
points up there, and an enemy put down on the 12 ha round it had none to walk by. On Heartwood the saved camera looks at the
wall over a gate, and he starts on the gate's top, a rim no floor is found on: a graph of no points. It isn't the rule for every
map, as the largest ground may be one nobody gets to: the land Broken Spire's canyon is cut into has 1.6 times the canyon's,
and with it the graph took 1.3 s to make, not 0.9. The log says when it was added, and names the places of those who stand on no
floor (`BF_ROUTE_LOG`); a graph with no point in it at all says so without the hook.

### The scan and the joins

The ground in columns 0.5 m on a side (CELL), a tile of 32 m at a time, on up to eight worker threads (nav.rs `each`; a map
of one tile on the caller's own). A column keeps **every floor** over its middle, a bridge and the way under it, each floor of
a building:

* a floor is a face up to 45 degrees steep (WALKED) that is no blocker and takes nobody down it (`slides_down`). The
  movement itself climbs up to 65 degrees, but holds a dash up a slope that rises more than a step in a frame;
* a body fits there: nothing over it for 2 m (HEAD), and no wall within its radius (0.4 m) from a step over its feet
  to its head. Both are the movement's (`Arena::move_body`): a wall 0.5 m high, its step, is one, and the distance is measured
  as its sweep does, not by an octagon round the body, 3 cm too wide at its corners, which shut a ledge one column wide that is
  the only way up to 0.43 ha of Shrike Landing. Of two floors within 0.2 m of each other the upper counts, a plate or a mat
  lying on a floor;
* it isn't in a liquid that burns, nor within 1 m of one along the ground that goes on from it (SHORE), nor in one
  deeper than 1 m (DEEP). Shallow water is walked through.

The shore's metre is what the levels' own points keep: of the 591 points on 14 levels that have ground in a burning
liquid within 4 m of them, over joined ground, 1 in 100 is nearer than a metre to it, and of the 1,036 links that
come within 3 m of such ground 4 in 100. Without it a squad member who ran a little wide at the corner of a lava pool
14 m across stood at its edge for 8 s and then for 14 s: his way on led along the shore, the lava right before him.

Two floors of neighbouring columns no more than 0.55 m apart in height are joined (JOIN: the movement's step of
0.5 m, which is also what 45 degrees rise over a column).

A floor's edge may miss a column's middle by 5 cm and the column still have it (SEAM): the pieces of a made map lie
edge to edge, and the slabs of some don't quite meet (Long Array's corridors are 0.1 to 0.15 m apart, a floor in
Heartwood's building 0.2 to 0.3 m).

### The points and the links

* **The pieces.** In each block of 4 m (mp4's spacing, [graph.md](graph.md#mp4s-walk-grid-851-reloadeds-own)) the
  floors joined within the block make a piece, cut up further until each of its places has a straight way to the
  piece's point: the floor nearest the middle, a metre off it for more room round it (`cut_up`). One point a piece, so a
  character's own point is always one it can walk straight to.
* **The names.** `reloaded_made_<x>_<z>_<n>` by the block's place and the point's number in it, hashed: a point keeps
  its name while the ground in its block stays as it is, whatever is changed elsewhere on the map.
* **The links.** Between pieces that touch, and between pieces at two blocks' common corner, where the straight way from
  point to point stays on joined floors. Two pieces that touch and are still more than 3 links apart are joined over a
  point on their border.
* **The exact test.** A link that passes near a wall, an edge or a step is asked of the arenas' patch's test of its own
  links (`made_link`: play_nav.rs `walkable`, the ground under the line and a body moved along it by the movement's own
  sweep), both ways, and left out where it is refused. One over open, even ground alone (EASY: all eight columns round
  each of its columns are floors within 0.45 m) isn't asked: over the ten large maps and Cold Drift the exact test, asked of
  every one of the 660,356 links kept, refuses none.
* What no route from a seed can reach is left off (with the largest ground added, what its largest linked part can't).

### Who walks it, and how

The points are plain world points (h_f95afb93) 0.45 m over their floor, valid, with no radius of their own. They don't
carry the no-skip bit mp4's grid has, so the walk's look-ahead skip may pass one ([walking-a-route.md](walking-a-route.md)).

* **The own point** (`OwnPoint::on_made`) is the point of the floor under the feet, each frame, where the game's rule
  takes the nearest in 3D: on a map with a point every 4 m that is as often behind a wall or a floor up. Off the field
  (against a wall, on a crate, on a shore, on a bank too steep for the graph) it is one near by that the character's body can
  walk to, tested as a link is ([own-point.md](own-point.md)), or none.
* **Nobody is given a point they can't walk to**, as a route starts there and the way out of a hold puts one on it. Who has none
  of their own (on a rock's top, on a ledge nobody was on as the graph was made) walks straight, as on a map without a graph,
  until they are on its ground (`routes::graph_for`). So does one whose goal is on a part of the graph with no link to theirs
  (`Graph::joined`, `routes::toward`): the follow, the attack's approach and the pursuit go straight at the character, and
  no search is made. A leader who goes down a drop is followed to its edge, where they stand as they do without a graph; where
  a way leads round, a ramp, they take it.
* **Whoever is up on a hill too steep for the graph is gone straight at** (`routes::toward`, `direct`). The movement climbs floors
  of up to 65 degrees and the graph has those of up to 45, so one on such a hill has a point at its foot, on any side of it.
  A follower or an enemy within 40 m (LAST_LEG) whose own body gets straight to him goes so, looked at every half a second; one
  behind a wall or farther off takes the graph to his point first. On the way there the feelers leave the hill's side alone (below).
* **The straight ends** (`Graph::plan`): the way from the last point to a place that isn't a point, and from the
  character to the route's first entry, is taken straight only where the field goes on over it; else by the own
  point first.
* **The way on past a point** (`Graph::way_open`): before it leaves a point out, turns for the next one or drops the first,
  the game's walk asks its corridor, rays 0.8 m either side of the way (FUN_000410a0, FUN_00026a50). The levels' points were
  placed with that much room; a made map's links have the body's own 0.4 m, so beside a wall or on a trail 2 to 3 m wide
  nearly every point held its walker till within 0.6 m of it, at a dash that turns in 2.5 m. On a made map the ground is
  asked instead, whether the floor goes on straight to the next point; and a corner holds a walker only till it does from
  where the walker has come to, not to 0.6 m of the point. The tests of the ground and of the body (below) come after it as
  before.
* **A turn wider than the ground** (play_routes.rs `walk_turn`, play_avoid.rs `turn_ahead`) is walked. The AI's move turns at
  most 200 degrees a second (FUN_00019af0), which at a dash is a circle of 2.5 m. The levels' points allow for it, and in
  their buildings, which are prisms, the AI only runs. A made map has neither, and a follower at a dash came out of its turn
  beside the doorway it had turned for. So the turn is gone through ahead, and where the ground doesn't lead to its end and
  straight on from there, the pace drops to a walk for as long as it takes, as the game's own rule at a sharp corner has it
  for the walks that ask it (FUN_000587d0). One that has come off the ground, onto a rock's flank say, turns back onto it at a
  walk too.
* **A new route goes on where the walk was going** (play_routes.rs `go_on`). The goals plan again as they walk, the follow's
  chase about once a second while its leader runs on, and a route starts at the own point, that of the ground underfoot,
  which the walker has mostly just passed. The plan drops it where the way on from there is clear (FUN_00041320); a follower
  that had come a little wide off a corner had no such way and turned right round for the point again, and at a hairpin of a
  trail hardly got away from it (Flint, Shrike Landing: 7 s at a walk, from 16 m behind to 58). Now a new route that goes by
  the point the walk is going to within its first three is taken up there.
* **One that is held sets off again by its own point** (`keep_first`, `walk_held`). A link was tested from point to point, and one
  that ran wide of it can stand at a kerb whose low end the link goes over. So its route is planned again after half a second at
  one spot, and on a made map the plan's drop of the own point asks the body's own sweep as well as the ground. If
  that doesn't get it on either, it is put on after 2.5 s as a bot is.
* **The feelers** ([steering.md](steering.md); play_avoid.rs `ground_shown`, `meets`) leave to the route what the ground already
  shows. While the way to the walk's target goes straight on over the ground, a hit with no floor under it (a wall, a rock, a
  bank) isn't met: that way was found past it with a body's room, and on a trail 2 to 3 m wide each such hit turned the walker
  square to its way, on Shrike Landing over the trail's other edge. Nor is it on a straight way off the graph that the body has
  been tried on, up a steep hill, where the hits turned a follower along the hill's foot, round and round it. Nor is it for one
  that stands off the ground, against a wall or a step down a bank: its way is back onto it. A hit over ground the field takes
  for free, a vehicle's, is met as ever. And a placed piece's face that is level enough to walk on (its normal's y over 0.7) is
  ground to them as the terrain's is: in the game any object is a block, and here the ramps, the stairs and the floors are
  placed pieces.
* **No steer off the ground** (play_avoid.rs `keeps_ground`): the feelers' and the push's is taken only where the ground goes
  on that way for a metre. The AI steers straight away from whoever comes within 1.5 m of it, whatever lies there: the levels'
  points stand clear of the edges, a made map's routes go along them, and of two that ran side by side along a cliff's top one
  was pushed over it (Long Array).
* **The search** counts the straight way left double (MADE_WAY). The game's counts a link's length twice and that way
  once, and so looks at nearly all of a graph this dense. The ways between two bases are as long, and it looks at 1.5 to
  5 times fewer points: 277 to 3,681 of 2,346 to 17,427 between the bases of the large maps, in 0.5 ms at most. In the game,
  with other runs beside it, 561 of 576 were as quick, the slowest 2 ms.
* **The ground's tests are everyone's.** A level's points stand where its designers put them, clear of drops and
  liquids; a made graph's stand wherever there is floor. So the squad, the NPCs, the bots and `BF_TEST_ROUTE`'s
  character all walk by the rules a deathmatch bot has on an arena (`routes::bot`: #915's and #920's tests of the ground and
  the body, `walk_held`'s way out of a hold, [brain/bots.md](../brain/bots.md#stuck-at-ledges-and-deck-edges-915)).
* **A crack is no drop** (play.rs `goes_on`, `held_up`): the AI's drop probe is three thin rays, and one that went down
  a crack between two slabs stopped the walker there for good, though the ledge grace carries its body over. On a made
  map the probe goes on over a crack up to 0.42 m wide, what the narrowest character's grace (#870) reaches over
  ([ledge-stop.md](ledge-stop.md)).
* **Down a steep ramp in a slow frame** (play.rs `bot_descend`, the bots' of #942). A dash covers 0.57 m in a frame of 15 a second, and a ramp of 45
  degrees falls as much: more than a step, so the followers flew 2 to 3 m down such ramps (Deep Relay, Blackout), once over the
  shore at the foot into the lava. Their feet follow the move down in steps of 0.12 m, as the player's do.
* **A Move To goes to its place** (`routes::move_out`), not to the point nearest it: to the place itself where that is on the
  graph's ground. To one off it, on a steep hill, the member goes straight from where it stands, if its body gets there so and
  it's within 40 m; else by the graph to the point from which its body does, of the nearest ones each way round the
  place the one least out of its way (`off_graph`), and straight on from there. A straight walk that comes no nearer is given up as
  without a graph (play_orders.rs). It is done, and the log says "reaches", only within 2.1 m of the place on its floor
  (`routes::is_there`); short of it the log says "stops short of", and how far under it or over it he stands.
* **The Move To cursor** takes a made map's points for its marker as it takes a level's
  ([squad/squad-command-menu.md](../squad/squad-command-menu.md)); before, it had none there and took no order. So it can't be put
  on ground too steep for the graph: it takes the nearest point beside it.
* **Where there is no graph** everyone walks straight, as before: on the test map's flat floor with things put down in play
  (`--test`), for the second a map file's first graph takes, and with something too far off. Those of the rules above that go by
  the flat floor (`Arena::is_flat`) and not by the graph hold there too: the bots' climb, lift and grace for the feet, the crack,
  the way down a steep ramp, and the feelers' walkable pieces. What they change there is measured below.

### The ten large maps

Made offline by the same code from each map's file of 27 December with every piece in it and every gate open, on this machine
(an i5-13600KF, 20 threads, eight of them used). "Links" counts each way; "cut off" is ground joined to a seed's that no link
leads to: Blackout's is the back of a rock 24 m up, Heartwood's two corners past a climb one column wide, both refused by the
exact test. On each map both bases and the five points are linked, every pair both ways. Hollow Vein's bases, points and things all
stand in its tunnels, 1.8 ha of ground with 2,346 points; the land over them is the map's largest ground and has points too, a part
of the graph by itself. In the game, 76 makings with other runs and builds beside them took 0.24 to 0.86 s on average by map, one
of Shrike Landing's 1.26 s at the worst.

| Map | Points | Links | Ground | Cut off | Made in |
|---|---|---|---|---|---|
| Blackout | 5,289 | 29,016 | 5.0 ha | 215 m2 | 0.35 s |
| Broken Spire | 9,164 | 50,736 | 8.4 ha | 6 m2 | 0.85 s |
| Canopy | 8,477 | 57,610 | 10.7 ha | 34 m2 | 0.43 s |
| Deep Relay | 11,441 | 70,444 | 12.5 ha | 43 m2 | 0.59 s |
| Ember Isles | 5,039 | 29,062 | 5.3 ha | 6 m2 | 0.40 s |
| Heartwood | 4,310 | 22,792 | 3.5 ha | 188 m2 | 0.49 s |
| Hollow Vein | 16,259 | 120,190 | 23.8 ha | 40 m2 | 0.28 s |
| Long Array | 11,932 | 74,548 | 13.4 ha | 22 m2 | 0.48 s |
| Shrike Landing | 17,427 | 101,358 | 17.7 ha | 25 m2 | 1.05 s |
| Temple Bay | 9,720 | 59,220 | 10.3 ha | 7 m2 | 0.86 s |

### Test hooks

On [test-hooks.md](test-hooks.md): `BF_ROUTE_LOG` (each making of the graph, its counts and times), `BF_ROUTE_SURVEY=<file>`
(which of a file's places are linked, both ways) and `BF_TEST_ROUTE` with a height and several places. `BF_TEST_CURSOR_AT`
takes a height too ([testtools/test-hooks.md](../testtools/test-hooks.md)). A walk of a whole map from the editor, `F5` 20 s in:

```sh
BF_TEST_MAP_FILE=<map.json> BF_TEST_PLAY=20 BF_TEST_FULL_SQUAD=1 BF_TEST_HEALTH=100000 \
  "BF_TEST_ROUTE=-134,-140,0,-6.5;0,-150,4,-12.75;0,2,4,-6.08" BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1 BF_HELD_LOG=1 \
  BF_CAPTURE=<dir> BF_CAPTURE_EVERY=450 BF_CAPTURE_FRAMES=3950 bf_play --edit
```

### Verified

The large maps are the product owner's drafts (#900), which aren't in the repository. This branch can't make every piece of
theirs (those of 0.2.2's maps): 919 of 1,306 on Shrike Landing, 424 of 539 on Blackout, 1,447 of 1,461 on Canopy. The walks with a
leader who stops, the enemy, the small maps, the cursor and the load are from the build before walls counted from 0.5 m up (0.55
till then), whose graphs are within 1.2 % of these.

* **Linked** (`BF_ROUTE_SURVEY`, at F5): both bases and the five points, all 21 pairs both ways, on Temple Bay, Broken Spire,
  Long Array, Deep Relay, Shrike Landing, Blackout and Ember Isles. On Canopy 15 of 21 (base 2 behind a gate that is shut
  here), on Hollow Vein 3 and Heartwood none (their floors are among the missing pieces), also with their largest ground added
  (16,209 and 2,319 points here); with every piece, offline, those three are linked too (the table above). On Cold Drift, whose asteroids no way joins, each of the five that has anything on
  it got a graph of its own, 3,917 points in all, with no error; its Confed side stands on a ship this branch can't load
  (#1022).
* **Walked** (`BF_TEST_ROUTE` from base 1 by A to E to base 2, 4 s at each, the squad following, 15 frames a second): the
  character got to every place on six maps, to A to E on Canopy and to A and B on Shrike Landing (the rest of it he walked
  alone, 1.5 km), with no fall, no burn and no stop but the staged ones. The squad kept to its feet and out of the lava, and
  nobody was put on along the route:

  | Map | Way | Brutus | Flint | Hawk |
  |---|---|---|---|---|
  | Temple Bay | 1,515 m | 24 m (6 s) | 30 m (15 s) | 36 m (18 s) |
  | Broken Spire | 1,497 m | 26 m (7 s) | 23 m (5 s) | 32 m (15 s) |
  | Long Array | 1,246 m | 43 m (6 s) | 25 m (10 s) | 26 m (8 s) |
  | Deep Relay | 1,223 m | 27 m (7 s) | 27 m (12 s) | 31 m (11 s) |
  | Ember Isles | 753 m | 19 m | 21 m | 30 m (6 s) |
  | Blackout | 468 m | 25 m (4 s) | 31 m (4 s) | 47 m (15 s) |
  | Canopy, A to E | 428 m | 20 m | 21 m (1 s) | 22 m (3 s) |
  | Shrike Landing, to B | 660 m | 36 m (22 s) | 24 m (5 s) | 26 m (10 s) |

  The farthest each was behind, and the longest it was over 20 m behind. The leader runs at 7.8 m/s from place to place, the
  followers dash at 6.3 to 6.9 till their boost is on, so one who loses a few seconds at a hairpin or a door stays behind for
  long. Who does goes by how the squad stood as he set off: from ten starting directions on Shrike Landing the farthest of each
  was 16 to 38 m (25 at the median), from eight on Blackout 18 to 47 (31), from four on Long Array 21 to 43 (27) and on Temple Bay
  24 to 52 (31). In those 26 walks nobody fell but one, 0.6 m down a step; at one door of Blackout the last of the three was held
  2 s in four of the eight, the two others standing in it by their leader, who had stopped. On sdm_e34, by the level's own
  points, they fall 44, 80 and 29 m behind the same leader (22 s, 28 s); with a leader who stops 3 s every 60 m, more like a
  player, 40, 35 and 30 m on Temple Bay (for over 5 s once each, 6 to 7 s, at the same broken wall one climbs over) against
  44, 24 and 25 m (11, 7 and 5 s) on sdm_e34.
* **An enemy** (a Shrike Soldier with 99,999 health, set to fight, put down beside base 2 with the player there) came after
  the player as he ran by E, D, C, B and A to base 1 on Temple Bay, 1.3 km, and by E and A on Shrike Landing, 530 m, and
  stood 25 m and 12 m from him there. It never got stuck.
* **Small maps** of one thing each, 20 m either side of it: a ridge 30 m long and steeper than 65 degrees, a cut hole 20 m
  across, a building with a doorway, a pool of lava 14 m across, a river 12 m wide and 1.9 m deep with shallows of 0.7 m from
  9 m off. Brutus sent across by Move To, the character walking over and back with the squad after him, and an enemy set to
  fight (`BF_TEST_NPC`, a Fire Hound and a Shrike Hound) all went round, waded the shallows and came into the building by its
  doorway. A gap put through the ridge with the ground brush, and the building moved aside, were in the routes from the next
  F5.
* **The cursor**: at one spot of Long Array's middle, where a floor lies 6 m over another, `BF_TEST_CURSOR_AT` with a height
  over each (`17.8,-9.8,0.5` and `17.8,-9.8,-6.5`) put the marker on a point of each. Hawk, sent from the upper floor, went
  to the first by 3 points, to the second by 16, round by the ramp, and guarded there. On the building's floor, under its
  roof, it goes too.
* **A Move To on the large maps**: seven sets of three on Blackout, Canopy and Deep Relay (F5 at 15 s, places 35 to 168 m off).
  19 of 21 are done, 1.9 to 2.0 m from their place; the two others are one place, a roof 24.4 m over Canopy's ground, and they end
  under it and say so. 0.2.1 said 7 of 21 were done, two of those under that roof.
* **Hills too steep for the graph**, one a map, 5.5 to 6.9 m high, 10 m across on top, with sides of 47, 60 or 64 degrees. Three
  members 21 to 35 m off, sent to the top and onto the sides: 18 of 18 get there, 1.9 to 2.0 m off (0.2.1: 12 of 18, the others
  5.1 to 12.2 m short, all at 60 and 64 degrees). With a ridge before the hill that nobody can climb 12 of 12 go round it and up
  (0.2.1, three tried: all stalled at the ridge, 19 to 22 m short). Three that follow a leader who stands on the top end 8.1 to 9.5 m
  from him, 9.4 to 9.6 in 0.2.1; on tops 24 m across 8.9 to 9.4 m, where 0.2.1 left three of nine at 12 to 14 m. A hound and a
  soldier set to fight stand and fire at 25 m as they did, and a Molotov Mutant comes up to 4 to 5 m from one on the top, where
  0.2.1's stopped 26 to 28 m off.
* **Nobody put where they couldn't walk to**: on Deep Relay, the player alone on the tower's top at F5 and then on the ground, moved
  over it by `BF_TEST_WARP`, a hound and a soldier put down beside him came 150 m after him and stood 26 m off at the end. In
  0.2.1 the soldier stuck 87 m off; the first build put both on the tower's top, from 90 m away. Three followers whose leader goes
  off a ledge 4 m high stand at its edge, as in 0.2.1, and with a ramp behind them go down by it and end 9 m from him.
* **Where there is no graph** (`--test BF_MAP=flat`, things put down by hooks, no map file): 0.2.1's exe against this one, the
  squad following a leader who runs 85 m over or past them, along one lane after another a metre apart. Two runs of one exe are
  the same to the millimetre.

  | In the way | 0.2.1 | Now |
  |---|---|---|
  | six rocks of three kinds, 19 lanes | over 20 m behind for 5.6 s each, none of 57 left | 3.3 s, 1 of 57 left |
  | up a ramp of 4.15 m, over a crack of 0.2 m, down another, 5 lanes | 5 of 15 left at the ramps | 2 of 15 |
  | up the ramp and off its open end, 5 lanes | 9 of 15 left up there, at the drop | the same 9 |
  | the same, the squad called from before the ramp's foot once the leader is past it, 5 lanes | 14 of 15 | the same 14 |
  | the two ramps, the squad called so | none | none |

  With five hummers in the way, and with a hound and a soldier beside the ramp, everyone is in the same places; with the leader up
  on the ramp's end, 5 lanes, within half a metre of them. All of the difference is the feelers' rule: with it off the two ramps
  and nine of the lanes of rocks gave 0.2.1's numbers again. As before nobody finds a way round where no route leads: who stands
  at a drop or before a rock stays till the leader comes back. The one left at the rocks stands before the same one as in 0.2.1,
  which let him go after 10 s: the feelers turn him along it in one frame and he heads for the leader again in the next. And with
  an enemy to fight in the scene the open end kept all three where 0.2.1 kept one. The two ramps (e06's, lifted till the foot is
  on the floor; the first is far off, so that its archive is in when the others are put down), z being the lane, 43 to 47:

  ```sh
  BF_MAP=flat BF_TEST_FULL_SQUAD=1 BF_TEST_ORDER=all,follow@2 BF_TEST_HEALTH=100000 BF_TEST_GO_AT=12 BF_TEST_GOTO=-25,45,60,45 \
    "BF_TEST_SCENERY_PLACE=0.5,e06:h_fd3a04ab,-90,-90;9,e06:h_fd3a04ab,0,45,0,2.86;9,e06:h_fd3a04ab,10.53,45,180,2.86" \
    BF_GAIT_LOG=1 BF_MOVE_LOG=frame BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=600 bf_play --test
  ```
* **Something too far off**: with a ramp put down 300 km off by the hook F5 made no graph and said so (the line on
  [test-hooks.md](test-hooks.md)), and the squad went straight after its leader; with it 60 m off, 1,670 points. In the editor, with a
  piece put down 300 km off and then undone or deleted, the next F5 had its 256 points again and a Move To went by them.
* **The time**: F5 waits for the graph's making (the times above): on a map 196 m a side, 49 tiles, 0.10 s, the median of 50
  (0.17 with the tiles on the game's own thread). A file's load doesn't: its first graph is made on a thread
  of its own once the last piece is in. Temple Bay loaded by the build without this and the one with it at the same moment,
  side by side: the last piece was in 105.7 and 104.6 s after the start, the second time 145.1 s in both, for the same time
  of the CPU's (131 s, 155 s), and the graph 1.1 and 2.1 s later. How long a load takes goes by what else the PC does: one
  after the other they took 74 and 85 s.
* **The game's own levels** are as they were: the build without this and the one with it, the same run of 40 to 60 s on each.
  sdm_e34 with the squad led over it, sent by Move To and an enemy after it, the tutorial, mp1 and mp4 with seven bots, e34,
  e13 and the bare test floor: none of 490 pictures differs, and the state and the logs of the routes, the steering and the
  brains are the same. On sdm_e34 with two bot squads one of 90 does (a body beside the camera as the round ends), as between
  two runs of the build without this; the state and the logs are the same. mp4, whose own grid is made by the same threads,
  sdm_e34's squad and the bare floor twice more, with the walls from 0.5 m up and with nobody given a point he can't walk to: none
  of 220 pictures differs from 0.2.1's either time.
* Unit tests, on small maps built in the test: `bf::walk_field::tests` (the scan: a ridge, a hole, a shore, two floors one
  over the other, a tower of 300, a crack and a gap, a body's height, the seeds, one on a crate, a link refused, the same
  graph every time; the columns among 60 posts against the movement's own walls, a low wall at every centimetre from 0.4 to
  0.6 m; the tiles on threads; a piece too far off; the largest ground with nobody on it), `made_nav::tests` (the ridge, the hole, a
  building by its doorway, lava and deep water walked; steep floors, blockers and slides left out; a tight turn, the feelers, the
  steering, a ramp at a dash; one lost far off; the graph back once a far piece is gone; the survey's file),
  `arena::tests::a_piece_taken_out_has_no_squares`, `nav::tests::work_goes_to_threads_from_the_callers_count_on`,
  `nav::tests::on_a_made_map_the_own_point_is_one_it_can_walk_to`, `routes::tests` (`a_new_route_goes_on_where_the_walk_goes`,
  `one_held_on_a_made_map_sets_off_again_by_its_own_point`, `a_move_to_goes_on_where_the_graph_ends`,
  `a_move_to_is_done_only_at_its_place`, `one_with_no_way_on_a_made_map_walks_by_no_graph`,
  `one_up_on_a_steep_hill_is_gone_straight_at`),
  `editor_volume::tests::a_route_goes_through_a_tunnel` (the ground brush),
  `nav::tests::a_made_map_s_slabs_hold_a_walk_over_the_crack_between_them`, `tests::a_bot_stands_over_a_crack_on_its_rims`
  and `tests::a_crack_in_a_made_map_s_floor_is_no_drop`.

### Not done

* **Doors** (part 2 of the ticket, after #725): a door that is shut as the graph is made is a wall to it, one that is open is a
  way for good.
* **The search in a big match** (part 3): how many characters may look for a way in one frame, and how far. A search over
  the largest map takes up to half a millisecond.
* **Seeing the graph** in the editor, making it anew while a map is edited or played, whatever breaks or moves there, and the
  maps that add to a level of the game's (#1032).
* **Points for who comes later**: ground that had nobody on it as the graph was made, and isn't the map's largest, has none, and
  whoever gets there while playing walks straight till he is on the graph's again.
* **The Move To cursor on a steep hill**: it takes the graph's nearest point, at the hill's foot. Only an order by the hook goes up.
* **A match with bots** (#732): a made map has no start points, so none can be started there yet. A bot walks its graph by the
  same code as everyone else there; only the unit tests have tried it. With nobody to fight it would have nowhere to go.
* **Ways down and lifts**: a ledge one could drop off isn't a link, nor is anything that moves.
* **Cover**: a made map has no cover points, so the goals that look for one (the attack goal's cover, the hide goal) find none.
* **One size**: the ground is looked through for a body 0.8 m wide and 2 m high; a parked hummer isn't in it, the steering
  takes a walker round one.
* **To check with every piece in**: Heartwood, Hollow Vein, Canopy's base 2 and the squad on the whole of Shrike Landing, whose
  middle lies over a hole in the ground: here a character 20 m under the ground's height there dies, floor or no floor (#1022
  changes that).
