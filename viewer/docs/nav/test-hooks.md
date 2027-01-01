*Part of [nav/](README.md), the former page `nav.md`.*

## Test hooks

* `BF_ROUTE_LOG=1` (bf_play): the graph at the map's start (points, links, one-way links, no-skip
  points), on a deathmatch arena the prune and the patch (#850, [graph.md](graph.md): the data's
  links and its pieces; each of its links left out, `x a -> b: length, why` (`x a <-> b` for a link
  left out both ways for the same why), with a count by why; Reloaded's own walk points
  (`OWN_POINTS`, named `reloaded_<map>_<n>` in the patch's lines; the route test's lines give their
  hashes, mp2's h_18fb71d5, h_03f2206f, h_0af510f9 and h_ee91855a); the teleporter pads (#858,
  [graph.md](graph.md#the-teleporter-pads-858-reloadeds-own): `route pads`, each plate, its point,
  its entry, named `reloaded_<map>_pad_<n>` in the patch's lines and by hash in the route test's,
  where it warps to, how far and whether the link is the data's, the ways onto it and off it, and since #944 its plate's
  corners as a body's middle meets them; then each two points beside a pad that its plate had cut off from each other on foot,
  or left a long way round, `past <pad>: a -> b: no way on foot` (or how far), and the way round the plate they have now,
  its points named `reloaded_<map>_round_<n>`;
  a plate whose chain warps but which isn't on at the start or doesn't let every character in is
  said to be no pad, with why (none in the data);
  a link across a plate is left out or refused as "a teleporter pad's plate on the way"; and the
  count of the points the patch leaves off that the pads' warps join, "left off by the patch but
  in the big component by the teleporter pads' warps", which aren't listed); the pieces then,
  counted both ways, and the big strong one; each link added and which ways, `+ a <-> b: length,
  round` (a the point off the big component; `+ a -> b` only the way from it, `+ a <- b` only the
  way into it;
  `, piece to piece` for one the second step made between two pieces off it); each point it left
  off, with the big component's nearest point and the nearest link into it the patch tried and why;
  the graph after, and how many start points are in the big component, and the piece each of the
  others is in; `=2` also every link the patch's test refused, `- a -> b: length, why`), on an
  arena whose data has no walk graph (mp4) the walk grid made from its ground before the patch
  (#851, [graph.md](graph.md#mp4s-walk-grid-851-reloadeds-own): the `route grid` line, its points
  and links, the links tested and refused, counted by why ("a step up" counts both a step into a
  wall and, since #986, one that brings a wall within the body's radius; only `=3`'s refusal lines
  tell them apart), the landings on a node that found no
  way there, the points left out and the time; its points are named `reloaded_<map>_grid_<n>` in
  the patch's lines, by hash in the route test's; `=3` also each of its points, `g name (place):
  to names`, and each link it refused, `- (place) -> (place): why`, each place (x, the floor, z)),
  each waypoint trigger's change to a point, and for `BF_TEST_ROUTE` the plan (from where, the own point,
  the destination, each entry with its kind, no-skip and own radius, the dropped first entry, the
  search's cost), the own point's changes and how, and each step of the walk that does something
  (a corner held and what its two rays meet, a point reached and within what radius, or a pad's
  entry "by its warp", or "by its warp before the walk came to it, from ..." for one after the
  current entry, a point skipped, the end; and the wait at a pad's entry, #858's review:
  "no warp in 1 s on the pad at ...: steps off toward (x, z)" (0.25 s for a walk that began on the plate, #944), "off the pad 0.3 s: back
  onto ...", and since #944 "no warp in 8 s at the pad at ...: gives it up", which the AI's walks log too; and with #944 "held 0.53 s in all at ...,
  beside a teleporter pad's plate" and "by the warp of the pad there", a deathmatch bot's way out from behind one). A cutscene's 105 walk is logged the same way
  (#337: "route (a 105's points)", the points reached, the stuck handling), with
  `BF_SCRIPT_LOG=1`'s "walk is done" line
  ([script-walks.md](script-walks.md)).
  On a made map (#720, [made-maps.md](made-maps.md)) `made graph (<when>)`: each making of its graph, as its last
  piece is in and as play starts: the points, the links, the pieces of the graph; the ground looked through
  (tiles, floors, pieces), the seeds and how many of them stand on it, the area, whether the map's largest ground was added with
  nobody on it, and the places of the seeds that are on no floor; the straight ways tried, how many the
  exact test was asked of and refused, what was joined over a border's point, what was cut off; the time of
  each step. `=2` also each link the exact test refused and why, and who has no point they can walk to: `no own point: none it can
  walk to from (<x>, <y>, <z>), the nearest <point> (#720)`. A Move To's straight walk is `Move To: straight from (<x>, <y>, <z>) to
  (...), the rest of its way not the graph's (#720)`, and `BF_ORDER_LOG` says of one that ends off its place `stops short of the Move
  To point (1.7 m off and 24.4 m under it, at (<x>, <z>))`. With or without the hook, a map that can have none
  (something on it over 16 km from its middle) says so: `made graph (<when>): none for this map: something on it is at
  about (299936, 0), more than 16 km from its middle`, and so does one whose graph has no point.
* `BF_ROUTE_SURVEY=<file.json>` (bf_play, a made map; #720): at each making of the graph the places the file lists
  are looked up on it, and for every two of them the way each way round is logged: its length, its points and how
  many the search looked at, or "no way"; then "`<n>` of `<m>` pairs of places linked both ways". The file has `bases`
  (`side`, `at`: [x, y, z]) and `points` (`point`, `stand` or `centre`), or a `home` (`side`, `at`) and a `capture`
  (`name`, `at`); a place's floor is looked for from 1 m over it.
* `BF_TEST_ROUTE=<x>,<z>[,<s>[,<height>]]` or `<h_xxxxxxxx>[,<s>]` (bf_play): the controlled character
  walks a route at 2 m to the valid point nearest (x, the floor there, z), or to the named point,
  from time s (BF_TEST_GO_AT's, 1 s by default). The floor is the first under the height, where one is given (#720: a
  made map's floors one over another), else the first under 50 m over the character. More such places may
  follow, each after a `;`: it walks on to the next one s seconds after it got to the one before (0 by default). Use it with a `BF_TEST_GOTO` that stands still
  (its goal its start). Its own point is kept every frame; it runs straight at each steering
  target (`BF_TEST_WALK` / `BF_TEST_SPRINT` as for `BF_TEST_GOTO`) and walks while the corner rule
  holds it: the controlled character's run turns in a circle of some 0.7 m and would go round a
  point with a 1 m radius of its own instead of closing on it (the hook's choice; the pace near a
  route's points, FUN_0004d840, is a brain's, `pace_near`). The camera faces the way it goes, or keeps
  `BF_CAMERA_YAW`; with `BF_CAMERA_PITCH` and `BF_CAMERA_DISTANCE` it looks from above. The
  level's prisms aren't read, so no radius is held to 1 m indoors. On a deathmatch arena, whose
  points only Reloaded's bots walk, it takes their tests of the way on since #920 (play_routes.rs
  `bot_step`: #915's of the ground, #920's of the body; before, a route it failed on an arena wasn't
  always one a bot would fail, as mp3's 21), logged as theirs are: "doesn't skip ...",
  "held at the corner ... isn't walkable", "goes on to ... itself: the way on from here to ... isn't
  clear for its body: ...". So it does on a made map (#720). On the campaign's and the squad deathmatch's maps it
  walks by the game's step alone, as their AI does.
* `BF_ROUTE_LOG=1` also logs the AI squad's routes (#335): each plan and why (the follow's chase
  to its leader's point, its leader over d3 from the route's end, the walk to a cover point, Move
  To, the detour, the re-route), from where, the own point, the destination (a point, or a
  character at his point), the entries, the dropped first entry and the search's cost; each point
  reached, corner held, point skipped, catch-up, stuck, detour, put-at-the-point and blocker step;
  `=2` also each one's own point's changes (and, when the new point has h_09aeb0fa, that it gives
  0.5 more stealth, FUN_00054ec0: `Router::own_hides`, #850's review), the pace level's climbs, the
  pace near a route's points
  setting the level down (near its end or at a corner, FUN_0004d840: Move To's) and, once a
  second, its walk's state (the entry, the target, the radius, the distance, the corner, the stuck
  time and best, the pace level and its timer). The follow's states, holds and cover points are
  `BF_FOLLOW_LOG=1`'s (#331, [squad.md](../squad/the-follow.md)).
* `BF_GOAL_WATCH=<s>` (bf_play, #336): every s seconds of the game's clock a row for each level
  character with a brain (not following) and each test map NPC set to fight: the goal it runs
  (RETURN_HOME, PATROL, PATH_TOWARD_HOME, the attack's approach or stand, PURSUE, ATTACK_GUARD),
  where it is, its own point, its route's entry, its target and how far, its pace level, the mode
  asked and its speed. `BF_BRAIN_LOG=1` logs each goal's start, refusal and end, the approach's
  budget and stop, the home area's size at the spawn and each time it's left.
* `BF_GOAL_WATCH`'s rows since #383 also give the character's facing (degrees, the demo's yaw: 0
  down -z, positive to the left) and the motion it plays (`motion BACKSTEP`, `-` with none); ATTACK_FALLBACK
  and MOVE_BACK read as their own goals. `BF_TEST_MOVE_BACK=<s>[,<name>[,<x>,<z>]]` starts GOAL_MOVE_BACK
  ([brain.md](../brain/test-hooks.md), test hooks).
* `BF_AI_STOP_LOG=1` (bf_play, #539): each frame the demo's AI stop undoes a steered character's move
  (a drop ahead, no floor under it, a liquid that burns ahead): `t 3.00: Filthy Mutant AI stop (a
  drop ahead) at (-38.02, -66.52): move (0.224, -0.224), slid to (-38.02, -66.75)`, the character, where it
  stood, the move it made and the step it was left (`slid to`, the part along the edge, or `held`);
  since #943 a line too for a deathmatch bot stood on the floor whose side it was held in.
  With `BF_AVOID_LOG=1`, `BF_GOAL_WATCH` and `BF_ROUTE_LOG=1`, the recipe for a stall at an edge
  ([ledge-stop.md](ledge-stop.md)).
* `BF_TEST_WARP=<s>,<who>,<x>,<z>[,<heading>[,<height>]][;...]` (bf_play): at time s `who` (`me`, the
  controlled character, a member by name or slot, as `BF_TEST_ORDER`, or `npc<n>`, the character with
  that NPC number as `BF_TEST_HURT` names one: a deathmatch's bot `n`, `bot<n>` the same, #869) is put
  on the floor at (x, z), facing the heading (degrees, 0 = -z; left empty, as it faced), set as
  `BF_TEST_PUT` sets it (yaw, camera, the face an AI settles to): the takes' trainer `tp`. Nothing holds
  it after that: an idle level character keeps it, a following member is turned back the same frame and a
  bot turns to what its brain picks. The character's route, walk and velocity stay, so it goes on from
  the new spot.
  With a height, on the first floor under it (indoors under a roof, as `BF_TEST_GOTO`'s fifth
  value; #145's order run: `BF_TEST_WARP="2,hawk,-44.4,-55.3,,30.5"` puts Hawk in e05's console
  room); without, the first under 50 m above where it stood.
* `BF_TEST_PRISM=1` (bf_play): every character counts as inside one of the level's prisms
  (brain+0x3c4 bit 10, whose records the demo doesn't read): the walk's radius at most 1 m, the
  dash a run, and FUN_00041870's route round a friend, which only runs then.
* `BF_ROUTE_NO_HINTERS=1` (bf_play, a diagnostic, not the game): the corridor rays leave the
  hinters out, which the game's never do: they meet the hinters for everyone (FUN_0004ce30 to
  FUN_000df0a0, which tests every PID kind whose bit is clear in the filter's +0x10c, 8: the
  blockers, hinters and fly-blockers; todo/344's leads §7). Only to see the routes without the
  hinter bands the demo's members hug (e13 below); what it shows isn't the game's.
* `BF_ROUTE=<x>,<z>;<x2>,<z2>` (bf_level): the route a character standing at (x, the floor, z)
  takes to the valid point nearest (x2, the floor, z2), the graph as the level starts (the
  waypoint triggers' FIRST_UPDATEs applied), point by point with the floor under each, the
  dropped first entry, the length along it and straight, the search's cost; then it exits.
  `BF_ROUTE_COST=1` also times the search between every 16th point and every 16th, as the level
  starts and with every point valid; `BF_ROUTE_RAYS=1` prints what each leg's corner rays meet,
  from the point and from 0.5 and 1 m round it (`=2` also maps the 2 m square round each point,
  a 0.1 m cell each: where the corner rule would let the walk on); `BF_ROUTE_PROBE=ax,ay,az,bx,
  by,bz` what one ray from a to b meets (a corridor ray from `BF_ROUTE_LOG`'s corner line,
  replayed), and every triangle it crosses, which side it meets (the hinters' faces come in
  front and back twins); `BF_ROUTE_FACES=x0,z0,x1,z1` prints the blockers' and hinters'
  triangles in that box, to map them round a route's points.

```sh
# the lava yard's route, both ways (bf_level)
BF_ROUTE="48.7,-14.1;73.1,-44.6" cargo run --bin bf_level -- tutorial
BF_ROUTE="73.1,-44.6;48.7,-14.1" cargo run --bin bf_level -- tutorial
# a route between levels on sdm_e34; the cost on e34
BF_ROUTE="-49.9,43.0;2.0,-15.2" cargo run --bin bf_level -- sdm_e34
BF_ROUTE_COST=1 BF_ROUTE="-60,-70;-10,-20" cargo run --bin bf_level -- e34
# Tex walks the yard's route, seen from above (bf_play)
BF_MAP=tutorial BF_TEST_GOTO=48.7,-14.1,48.7,-14.1 BF_TEST_ROUTE=73.1,-44.6 BF_ROUTE_LOG=1 BF_CAMERA_YAW=0 BF_CAMERA_PITCH=-1.0 BF_CAMERA_DISTANCE=16 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=300 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# and up from sdm_e34's valley to its high ground
BF_MAP=sdm_e34 BF_TEST_GOTO=-49.9,43.0,-49.9,43.0 BF_TEST_ROUTE=2.0,-15.2 BF_ROUTE_LOG=1 BF_CAMERA_PITCH=-0.6 BF_CAMERA_DISTANCE=10 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=360 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a deathmatch arena's prune and patch (#850): the data's links left out, the links added, what it left off, the start points in it
BF_DEATHMATCH=1 BF_MAP=mp7 BF_ROUTE_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a walk over a patched arena: mp3's start_point0 to start_point3 (h_ed785dfa), up the ramp at x -2 to the walkway
BF_DEATHMATCH=1 BF_MAP=mp3 BF_TEST_GOTO=-30.34,-3.01,-30.34,-3.01,37.25 BF_TEST_ROUTE=h_ed785dfa BF_ROUTE_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# up mp2's ramp over Reloaded's own walk points: start_point3 to start_point0 (h_f6710c40) on the plateau, with what holds the body
# (since #858 by h_fdd63814's teleporter pad instead, the ramp's top being the plateau pad's plate: graph.md; BF_TRIGGER_LOG=1 logs the warp)
BF_DEATHMATCH=1 BF_MAP=mp2 BF_TEST_GOTO=-25.0,21.9,-25.0,21.9,37.5 BF_TEST_ROUTE=h_f6710c40 BF_ROUTE_LOG=1 BF_HELD_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a route over the teleporter pads (#858): mp7's start_point0 to start_point5 (h_001bf8cf) on its west raised floor, by the pad to
# its north end and Reloaded's own two walk points (start_point1, 2 and 15: h_ff763cd6, h_e47f6d6c, h_03fe2a73)
BF_DEATHMATCH=1 BF_MAP=mp7 BF_TEST_GOTO=-33.4,-36.7,-33.4,-36.7,30.5 BF_TEST_ROUTE=h_001bf8cf BF_ROUTE_LOG=1 BF_HELD_LOG=1 BF_TRIGGER_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# mp4's walk grid (#851): each of its points and links and each link it refused, then the patch
BF_DEATHMATCH=1 BF_MAP=mp4 BF_ROUTE_LOG=3 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a walk across it: start_point0 to start_point1 (h_ff763cd6), 143 m (start_point2-7: h_e47f6d6c, h_ed785dfa, h_091cc859, h_001bf8cf, h_1b12a975, h_121599e3)
BF_DEATHMATCH=1 BF_MAP=mp4 BF_TEST_GOTO=-45.98,-56.30,-45.98,-56.30,14.82 BF_TEST_ROUTE=h_ff763cd6 BF_ROUTE_LOG=1 BF_HELD_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1200 BF_CAPTURE_EVERY=75 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a route between any two start points (#851's review, 45 s at 30 fps): BF_START=<i> starts on the i-th of the map's start points
# in the level's order (mp4's: their names as text, 0, 1, 10-15, 2-9, so BF_START=4 is start_point12 and 12 is start_point6), here to start_point11
# (h_fc93ee6a); start_point0 h_f6710c40, start_point8-15: h_08aa8472, h_01adb4e4, h_f594defc, h_fc93ee6a, h_e79abfd0, h_ee9d8f46, h_0af91ae5, h_03fe2a73
BF_DEATHMATCH=1 BF_MAP=mp4 BF_START=4 BF_TEST_ROUTE=h_fc93ee6a BF_ROUTE_LOG=1 BF_HELD_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FPS=30 BF_CAPTURE_FRAMES=1350 BF_CAPTURE_EVERY=1350 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```
