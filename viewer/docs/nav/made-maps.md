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
500 km apart. No map file can have one there, its places being within 10 km; a hook or the editor could.

**From where** (`seeds`): every character in the world, and the pickups, turrets, breakables and vehicles on the
map. The ground joined to one of them gets points; a roof, a mountain top or the ground inside a rock that nobody
can walk to gets none. One on a top of its own, joined to less than 4 m2 (TOP: a turret's, a crate's, the crate's a pickup lies
on), counts for the ground beside it, and the top gets no point: nothing would lead to it, and whoever gets up there is found by
the ground beside it.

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
  each of its columns are floors within 0.45 m) isn't asked: over all ten large maps the exact test, asked of every one
  of the 506,582 links kept, refuses none.
* What no route from a seed can reach is left off.

### Who walks it, and how

The points are plain world points (h_f95afb93) 0.45 m over their floor, valid, with no radius of their own. They don't
carry the no-skip bit mp4's grid has, so the walk's look-ahead skip may pass one ([walking-a-route.md](walking-a-route.md)).

* **The own point** (`OwnPoint::on_made`) is the point of the floor under the feet, each frame, where the game's rule
  takes the nearest in 3D: on a map with a point every 4 m that is as often behind a wall or a floor up. Off the field
  (against a wall, on a crate, on a shore) it is the nearest floor's within 1.5 m that the character's ray reaches.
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
* **The feelers** ([steering.md](steering.md); play_avoid.rs `ground_shown`, `meets`) leave to the route what the ground
  already shows. While the way to the walk's target goes straight on over the ground, a hit with no floor under it (a wall, a
  rock, a bank) isn't met: that way was found past it with a body's room, and on a trail 2 to 3 m wide each such hit turned
  the walker square to its way, on Shrike Landing over the trail's other edge. Nor is it for one that stands off the ground,
  against a wall or a step down a bank: its way is back onto it. A hit over ground the field takes for free, a vehicle's, is
  met as ever. And a placed piece's face that is level enough to walk on (its normal's y over 0.7) is ground to them as the
  terrain's is: in the game any object is a block, and here the ramps, the stairs and the floors are placed pieces.
* **No steer off the ground** (play_avoid.rs `keeps_ground`): the feelers' and the push's is taken only where the ground goes
  on that way for a metre. The AI steers straight away from whoever comes within 1.5 m of it, whatever lies there: the levels'
  points stand clear of the edges, a made map's routes go along them, and of two that ran side by side along a cliff's top one
  was pushed over it (Long Array).
* **The search** counts the straight way left double (MADE_WAY). The game's counts a link's length twice and that way
  once, and so looks at nearly all of a graph this dense. The ways between two bases are as long, and it looks at 1.5 to
  5 times fewer points: 277 to 3,681 of 2,346 to 17,427 between the bases of the large maps, in 0.5 ms at most.
* **The ground's tests are everyone's.** A level's points stand where its designers put them, clear of drops and
  liquids; a made graph's stand wherever there is floor. So the squad, the NPCs, the bots and `BF_TEST_ROUTE`'s
  character all walk by the rules a deathmatch bot has on an arena (`routes::bot`: #915's and #920's tests of the ground and
  the body, `walk_held`'s way out of a hold, [brain/bots.md](../brain/bots.md#stuck-at-ledges-and-deck-edges-915)).
* **A crack is no drop** (play.rs `goes_on`, `held_up`): the AI's drop probe is three thin rays, and one that went down
  a crack between two slabs stopped the walker there for good, though the ledge grace carries its body over. On a made
  map the probe goes on over a crack up to 0.55 m wide ([ledge-stop.md](ledge-stop.md)).
* **Down a steep ramp in a slow frame** (play.rs `bot_down`). A dash covers 0.57 m in a frame of 15 a second, and a ramp of 45
  degrees falls as much: more than a step, so the followers flew 2 to 3 m down such ramps (Deep Relay, Blackout), once over the
  shore at the foot into the lava. Their feet follow the move down in steps of 0.12 m, as the player's do.
* **The Move To cursor** takes a made map's points for its marker as it takes a level's
  ([squad/squad-command-menu.md](../squad/squad-command-menu.md)); before, it had none there and took no order.

### The ten large maps

Made offline by the same code from each map's file of 27 December with every piece in it and every gate open, on this machine
(an i5-13600KF, 20 threads, eight of them used). "Links" counts each way; "cut off" is ground joined to a seed's that no link
leads to: Blackout's is the back of a rock 24 m up, Heartwood's two corners past a climb one column wide, both refused by the
exact test. On each map both bases and the five points are linked, every pair both ways.

| Map | Points | Links | Ground | Cut off | Made in |
|---|---|---|---|---|---|
| Blackout | 5,289 | 29,016 | 5.0 ha | 215 m2 | 0.35 s |
| Broken Spire | 9,164 | 50,736 | 8.4 ha | 6 m2 | 0.85 s |
| Canopy | 8,477 | 57,610 | 10.7 ha | 34 m2 | 0.43 s |
| Deep Relay | 11,441 | 70,444 | 12.5 ha | 43 m2 | 0.59 s |
| Ember Isles | 5,039 | 29,062 | 5.3 ha | 6 m2 | 0.40 s |
| Heartwood | 4,310 | 22,792 | 3.5 ha | 188 m2 | 0.49 s |
| Hollow Vein | 2,346 | 11,796 | 1.8 ha | 40 m2 | 0.32 s |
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
theirs (those of 0.2.2's maps): 919 of 1,306 on Shrike Landing, 424 of 539 on Blackout, 1,447 of 1,461 on Canopy.

* **Linked** (`BF_ROUTE_SURVEY`, at F5): both bases and the five points, all 21 pairs both ways, on Temple Bay, Broken Spire,
  Long Array, Deep Relay, Shrike Landing, Blackout and Ember Isles, in 0.24 to 1.36 s. On Canopy 15 of 21 (base 2 behind a
  gate that is shut here), on Hollow Vein 3 and Heartwood none (their floors are among the missing pieces); with every piece,
  offline, those three are linked too (the table above). On Cold Drift, whose asteroids no way joins, each of the five that
  has anything on it got a graph of its own, 3,913 points in all, with no error; its Confed side stands on a ship this branch
  can't load (#1022).
* **Walked** (`BF_TEST_ROUTE` from base 1 by A to E to base 2, 4 s at each, the squad following, 15 frames a second): the
  character got to every place on six maps, to A to E on Canopy and to A and B on Shrike Landing (the rest of it he walked
  alone, 1.5 km), with no fall, no burn and no stop but the staged ones. The squad kept to its feet and out of the lava, and
  nobody was put on along the route:

  | Map | Way | Brutus | Flint | Hawk |
  |---|---|---|---|---|
  | Temple Bay | 1,515 m | 38 m (18 s) | 40 m (19 s) | 29 m (14 s) |
  | Broken Spire | 1,500 m | 24 m (5 s) | 25 m (6 s) | 30 m (14 s) |
  | Long Array | 1,246 m | 21 m | 29 m (10 s) | 24 m (8 s) |
  | Deep Relay | 1,229 m | 21 m (2 s) | 34 m (11 s) | 27 m (11 s) |
  | Ember Isles | 754 m | 21 m (2 s) | 21 m | 22 m (5 s) |
  | Blackout | 470 m | 37 m (5 s) | 27 m (4 s) | 20 m |
  | Canopy, A to E | 430 m | 17 m | 20 m | 20 m |
  | Shrike Landing, to B | 661 m | 21 m (2 s) | 25 m (10 s) | 32 m (10 s) |

  The farthest each was behind, and the longest it was over 20 m behind. The leader runs at 7.8 m/s from place to place, the
  followers dash at 6.3 to 6.9 till their boost is on. On sdm_e34, by the level's own points, they fall 44, 80 and 29 m
  behind the same leader (22 s, 28 s); with a leader who stops 3 s every 60 m, more like a player, 40, 35 and 30 m on Temple
  Bay (for over 5 s once each, 6 to 7 s, at the same broken wall one climbs over) against 44, 24 and 25 m (11, 7 and 5 s) on
  sdm_e34.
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
* **The time**: F5 waits for the graph's making (the times above). A file's load doesn't: its first graph is made on a thread
  of its own once the last piece is in. Temple Bay loaded by the build without this and the one with it at the same moment,
  side by side: the last piece was in 105.7 and 104.6 s after the start, the second time 145.1 s in both, for the same time
  of the CPU's (131 s, 155 s), and the graph 1.1 and 2.1 s later. How long a load takes goes by what else the PC does: one
  after the other they took 74 and 85 s.
* **The game's own levels** are as they were: the build without this and the one with it, the same run of 40 to 60 s on each.
  sdm_e34 with the squad led over it, sent by Move To and an enemy after it, the tutorial, mp1 and mp4 with seven bots, e34,
  e13 and the bare test floor: none of 490 pictures differs, and the state and the logs of the routes, the steering and the
  brains are the same. On sdm_e34 with two bot squads one of 90 does (a body beside the camera as the round ends), as between
  two runs of the build without this; the state and the logs are the same.
* Unit tests, on small maps built in the test: `bf::walk_field::tests` (the scan: a ridge, a hole, a shore, two floors one
  over the other, a tower of 300, a crack and a gap, a body's height, the seeds, one on a crate, a link refused, the same
  graph every time), `made_nav::tests` (the ridge, the hole, a building by its doorway, lava and deep water walked; steep
  floors, blockers and slides left out; a tight turn, the feelers, the steering, a ramp at a dash; the survey's file),
  `routes::tests` (`a_new_route_goes_on_where_the_walk_goes`, `one_held_on_a_made_map_sets_off_again_by_its_own_point`),
  `editor_volume::tests::a_route_goes_through_a_tunnel` (the ground brush),
  `nav::tests::a_made_map_s_slabs_hold_a_walk_over_the_crack_between_them`, `tests::a_bot_stands_over_a_crack_on_its_rims`
  and `tests::a_crack_in_a_made_map_s_floor_is_no_drop`.

### Not done

* **Doors** (part 2 of the ticket, after #725): a door that is shut as the graph is made is a wall to it, one that is open is a
  way for good.
* **The search in a big match** (part 3): how many characters may look for a way in one frame, and how far. A search over
  the largest map takes 0.1 to 0.6 ms.
* **Seeing the graph** in the editor, making it anew while a map is edited or played, whatever breaks or moves there, and the
  maps that add to a level of the game's (#1032).
* **A match with bots** (#732): a made map has no start points, so none can be started there yet. A bot walks its graph by the
  same code as everyone else there; only the unit tests have tried it. With nobody to fight it would have nowhere to go.
* **Ways down and lifts**: a ledge one could drop off isn't a link, nor is anything that moves.
* **Cover**: a made map has no cover points, so the goals that look for one (the attack goal's cover, the hide goal) find none.
* **One size**: the ground is looked through for a body 0.8 m wide and 2 m high; a parked hummer isn't in it, the steering
  takes a walker round one.
* **To check with every piece in**: Heartwood, Hollow Vein, Canopy's base 2 and the squad on the whole of Shrike Landing, whose
  middle lies over a hole in the ground: here a character 20 m under the ground's height there dies, floor or no floor (#1022
  changes that).
