*Part of [nav/](README.md), the former page `nav.md`.*

## The graph

One node per world point of every kind: the level's `Level::points` (`bf/level.rs`), the
world's one list at world+0x110 that the search, the own point's walks and FUN_000ab260 all read.

* **Kinds** (each point's vtable +0x3c, read from the world point factory FUN_000ee070's
  constructors): 0 `<world-point>` (the plain navigation point), 1 start, 2 hide, 5 sniper,
  6 `<door-point>`, 10 `<cover-point>`, 11 / 12 patrol points, 16 direction, 0x13 h_16308887,
  24 progress, 0x1a h_f87c8847 (a jump's take-off), 0x1b h_e22441fa and 0x1c h_085b36d2 (its
  landings), 0x1d `<save-point>`, and thirteen more (7-9, 13-15, 17, 18, 20-23, 25; the code
  map's FUN_000ee070 row has them all). Every point type in the game's 54 levels is one of them.
* **Links** (h_e3439383): as the data lists them, one way each, in its order (FUN_0020d220 pushes
  one node per name and adds no reverse). The data is symmetric but for 12 links in the
  tutorial, 1 in sdm_e34 and 1 in e34; no level has a link to a missing point, to itself, or
  two points of one name.
* **The run-time flags** (+0x28):

| Bit | | Set / cleared by | Read by |
|---|---|---|---|
| 0 | claimed | a waypoint trigger's h_06d92de9 (every one in the data is -1); the follow's state 4 on the cover point it picks near the leader (FUN_000225d0, #331: play_follow.rs `claim`; its search passes over a claimed point, FUN_00020170 turning its filter's claim test on, 0x201df: `cover_ok`) | GOAL_IDLE's start, the point filters |
| 1 | a route's destination | a route's start (FUN_00025730), cleared at its end and on a reset | (#33 take08 read 6 on the point Hawk went to) |
| 2 | **valid** | every point at the start (FUN_00059b60); a waypoint trigger's `set-valid` | the search, the own point's walks, FUN_000ab260, the cursor |
| 3 | **avoid** | FUN_00041870 on the own points of the friends in a member's way, for its flood alone (cleared at its end, but on a point that had it); FUN_0004e8f0 clears it on a reset route's points | the search, the flood (FUN_000594a0) |
| 4 | no look-ahead skip | a non-empty h_ed6a7490 (FUN_000ecdc0; 175 of the tutorial's 1070 points, 27 of e34's 1286) | the walk |

* **Waypoint triggers** (`<h_10ecb459 world-point set-valid h_06d92de9>`, the handler 0x202c50
  -> FUN_00202ba0): OPERATE sets the point's valid bit to `set-valid` (0 or 1; -1 leaves it), by
  the point's kind: a cover point's set-valid goes to its own +0x64 bit 5 instead (not the
  graph's; read as whether it serves as cover, a guess), kind 0x13's to a byte of its own, a save
  point's to the
  world (vtable +0x88, not read). Links never change once a map plays (a deathmatch arena's patch adds
  Reloaded's own as it starts, below). As the tutorial starts (their
  FIRST_UPDATE) they make three door points invalid (h_03733e9d and h_0a740e0b at the base's
  gate, h_eb5dd521) and seven world points of the mine field (93-98, -71..-83); using the gate's
  two wall panels (h_066a5235, h_14643319: USE_OBJECT) makes its two door points valid again,
  and the object h_e45338bd's DESTROYED makes h_1932caf7 invalid. e34's make six door points
  invalid as it starts, sdm_e34's two. The trigger runtime runs them (play_triggers.rs
  `waypoint`) and play_nav.rs applies them to the graph.

## The deathmatch arenas' patch (#850, Reloaded's own)

The game's AI never walks the deathmatch arenas' points (there is no AI in a deathmatch:
`todo/dm-bots/leads.md` §1.1), and nothing in the data shows anyone tested them (§3): on mp2, mp3
and mp7 no start point is linked, mp7 is in 24 pieces, mp8 has seven start points in pieces of
2-21 points, mp1's start_point0 has no link and its start_point10 is in a pair. Reloaded's bots
(#852, #854, #810) need a route from any start point to any other, so as an arena starts
(play_nav.rs `start`, on the maps play_testworld.rs `arena` names: mp1-mp8, by the game's level
list) Reloaded links them in: `Graph::patch` (bf/nav.rs), with play_nav.rs `walkable` as its test on
the level's own collision. Nothing of it is in the data, and every link it adds is Reloaded's own.
The squad deathmatch maps, the missions and Reloaded's own maps keep the data's graph: BF_ROUTE_LOG
has no patch line on them, and their frames are the same as before (verified.md).

* **The big component** is the largest strong one (`Graph::strong`): the points a route reaches
  from any of them and back, the links followed one way as the search follows them. The leads count
  pieces with the links taken both ways (`Graph::components`, the log's "components"); mp2's data
  has eleven one-way links, which leave 19 points (the ground round start_point6) off its big strong
  component: 18 with routes out of them and none in, one the other way round. Its big strong
  component is 96 points where the both-ways count says 115.
* **The rule** is FUN_00059f70's for a temporary point, the game's own way into the graph from a
  place with no point (its callers pass 20 m): from each point off the big component, the points
  of the big component within PATCH_REACH (20 m, 3D), nearest first, and a link to each one the test
  passes, up to PATCH_LINKS (6) from the point, none within PATCH_SPREAD (25 degrees, FUN_0005a6e0's
  angle) of a link it has made. The game looks at the first six candidates only; the patch looks on
  past a refused one until it has made six or has none left, or a point by a wall would get none.
  Its links go both ways (the game links a temporary one way, to the graph, but a start point is
  where a route starts and where another ends); a data link the other way round is kept as it is.
* **Rounds.** The first round links into the big component as the data has it. Then the big
  component is found again, and the next round links to the points the last one brought in, so a
  piece that only reaches another piece joins through it. It ends when a round brings in nothing.
  Only listed points take part (`listed`: not the patrol points, which have no links). A graph whose
  big component has no plain world point has no walk graph to join: mp4, whose 25 points are start,
  cover and direction points, gets nothing (#851).
* **The test** (`walkable`): whether a character can walk the link both ways, or why not.
  - A floor under each end (`Arena::floor_at` for the AI, from STEP_UP over the point), with a world
    point no more than PATCH_END_OVER (2 m) over it: the data's stand 0.4-0.5 m over theirs, up to
    1.3 m on a slope ([route.md](route.md)), and mp8's two grids at y 19.4 over its pits, 3-9 m
    deep, are in the air. A start point is taken at its floor however high it stands, as the one who
    starts there lands on it (the arenas' stand 0.6-1.3 m over their floors, mp2's start_point6
    2.2 m).
  - A floor every 0.4 m along the way (LEDGE_PROBE's first distance), each within STEP_UP (0.5 m) of
    the one before: no step a character can't take, and no drop (a drop one way is a climb back).
    `floor_at` takes nothing steeper than 65 degrees (0x30c440); with 0.5 m in 0.4 m the steepest
    slope the test passes is 51 degrees.
  - No slide surface on the way steep enough to take a character down it (`slides_down`, by
    play.rs `slide`'s rule, FUN_0012c020 / FUN_0012bc60), looked for at those floors and halfway
    between them: on slide-flagged ground a walker's slide starts within a quarter of a second, and
    its first move goes across enough to carry on from some 22 degrees (under SLIDE_BLOCKED, a
    tenth of it, the slide ends as it starts). mp7's 19.4 m link up to its east raised floor
    crossed a 61-degree lip of one at its foot, and the route test's character slid back off it for
    as long as it ran.
  - The corridor clear (`clear`, FUN_0004ce30's query: the terrain, the placed objects, the
    blockers and the hinters) PATCH_LIFT (0.6 m, a little over a step) over the floors, along the
    middle and a body's radius (0.4 m) either side, FUN_000410a0's two rays as play_vehicle_boarding.rs's
    `leg_open` asks them, and along the middle at PATCH_HEAD (1.5 m, under a head): straight from
    end to end, and where that meets the terrain, floor to floor along the way, so a hump of the
    ground isn't a wall.
  - The AI's drop probe (play.rs `ledge_ahead`, FUN_00115b00's numbers) quiet at each floor, both
    ways, where its three probes stay on the link; no step into a liquid that burns (play_liquids.rs
    `steps_into_burning`).
  - At an end with its own radius over 0.7 (h_e6564e8a; most of the arenas' start points have 0.75
    or 1), the corner rule's corridor on to the other end clear (`nav::held_for_good`): FUN_00026d80
    takes the point's own radius after the corner's 0.6, so the rule holds the walk at the point for
    as long as FUN_00026a50's 0.8 m corridor is blocked. Without the test mp2's patch linked
    start_point0 where its corridor is blocked, and every walk from it stood there for good.
* **mp8's doors** are open while it tests, and put back as they were after (`Doors`): the arena's
  ten anim-trigger doors open as it starts (FIRST_UPDATE, signal 13), two of them 1.6 m from
  start_point6 and start_point7, and four more open from the plate-detectors before them (signals
  50 and 42, through routers). With them shut, six of mp8's start points stayed off. mp1-mp7 have no
  doors.

What it does (`BF_DEATHMATCH=1 BF_MAP=<map> BF_ROUTE_LOG=2 BF_CAPTURE_FRAMES=1`; the pieces are the
both-ways count, the big one the strong one):

| Map | Pieces before | Big one | Links added (rounds) | Refused | Time | Pieces after | Big one after | Start points in it |
|---|---|---|---|---|---|---|---|---|
| mp1 | 7 (227, 2, 2, 1, 1, 1, 1) | 227 | 10 (3) | 293 | 5 ms | 2 (234, 1) | 234 | 16 of 16 |
| mp2 | 16 (115, then 15 single points) | 96 | 57 (3) | 213 | 8 ms | 1 (130) | 130 | 15 of 15 |
| mp3 | 21 (167, 4, 3, 2, 2, ...) | 167 | 44 (2) | 596 | 13 ms | 5 (183, 4, 3, 2, 2) | 183 | 16 of 16 |
| mp4 | 22 | (no walk graph) | none (#851) | | | | | |
| mp6 | 2 (208, 2) | 208 | 3 (2) | 14 | 1 ms | 1 (210) | 210 | 16 of 16 |
| mp7 | 24 (119, 34, 25, 21, 16, 4, ...) | 119 | 56 (3) | 532 | 14 ms | 11 (165, 25, 21, 16, 4, 1, ...) | 165 | 12 of 16 |
| mp8 | 29 (510, 21, 20, 3, 2, ...) | 510 | 86 (5) | 2194 | 97 ms | 5 (579, 2, 1, 1, 1) | 579 | 16 of 16 |

What it leaves off (its "left off" lines):
* mp7's three raised floors, a teleporter pad on each: the west one (x -57 to -38, y 36, 23
  points) with start_point1 and start_point5, the east one (x 3 to 57, y 36, 25 points) with
  start_point2, and the top platform (y 42, 23 points) with start_point15. The west floor meets the
  ground (y 29) by a slope of some 54 degrees at x -43..-38, z -1.5..1.0, which no straight line
  between two points follows (and the test's 51 degrees refuses); the east floor's one way up on
  foot has slide surfaces of 46-61 degrees (above); the top platform has only its pad. The patch
  links on foot, and the pads don't warp a deathmatch character yet
  ([subject-relays.md](../triggers/subject-relays.md)).
* mp3's eleven points on raised edges (y 33.6-37.3: steps of 0.9 m, and of 6-7 m to the points
  below them), mp8's five by the object h_e71f9616 and over drops, mp1's h_0b584e52 (no floor
  under it).

The data's own links aren't changed (`BF_ROUTE_LOG=3` runs the test on them: [not-done.md](not-done.md)
has the counts). That keeps the arenas' links between their pads' warp destinations (mp1's
h_020a19b7 - h_1903480d, 54.9 m; mp2's h_19b2adb7 - h_fdd63814, 59.5 m ...), and a route over one
walks onto a pad that doesn't warp. bf_level's `BF_ROUTE` reads the data's graph unpatched (the test is bf_play's).
