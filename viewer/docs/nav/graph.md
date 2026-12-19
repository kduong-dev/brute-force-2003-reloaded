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
  world (vtable +0x88, not read). Links never change once a map plays (a deathmatch arena's patch leaves
  some of the data's out and adds Reloaded's own as it starts, below). As the tutorial starts (their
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
2-21 points, mp1's start_point0 has no link and its start_point10 is in a pair; and some of their
links can't be walked: they join two teleporter pads' warp destinations (54.9-101.7 m apart on
mp1, mp2, mp3 and mp6), run off a ledge, go through a rock, or end in the air. Reloaded's bots
(#852, #854, #810) need a route from any start point to any other that a character can walk, so as
an arena starts (play_nav.rs `start`, on the maps play_testworld.rs `arena` names: mp1-mp8, by the
game's level list) Reloaded leaves out the data's links a character can't walk (`Graph::prune`)
and links the points off the big component in (`Graph::patch`), both with play_nav.rs `walkable` as
the test on the level's own collision. The level's data isn't changed, only the graph built from
it; every link added is Reloaded's own. The squad deathmatch maps, the missions and Reloaded's own
maps keep the data's graph: BF_ROUTE_LOG has no patch line on them, and their frames are the same
as before (verified.md).

* **The prune** (`Graph::prune`): each of the data's links between two points that take part
  (`joins`: listed points, below), one way as the data stores it, goes through the test, and the
  ones it refuses are left out. BF_ROUTE_LOG=1 lists them (`x a -> b: length, why`, or `x a <-> b`
  for a link left out both ways for the same why) with a count by why.
* **The big component** is the largest strong one (`Graph::strong`): the points a route reaches
  from any of them and back, the links followed one way as the search follows them. The leads count
  pieces with the links taken both ways (`Graph::components`, the log's "components"); mp2's data
  has eleven one-way links, which leave 19 points (the ground round start_point6) off its big strong
  component: 18 with routes out of them and none in, one the other way round. Its big strong
  component is 96 points where the both-ways count says 115.
* **The rule** is FUN_00059f70's for a temporary point, the game's own way into the graph from a
  place with no point (its callers pass 20 m): from each point off the big component, the points
  of the big component within PATCH_REACH (20 m, 3D), nearest first, a link to each and from each
  as far as the test passes them, up to PATCH_LINKS (6) points from the point, none within
  PATCH_SPREAD (25 degrees, FUN_0005a6e0's angle) of one it has linked. The game looks at the first
  six candidates only; the patch looks on past a refused one until it has linked six or has none
  left, or a point by a wall would get none. Each way is tested on its own (the test walks a link
  one way, and the search follows links one way), and a way the graph already has isn't tested
  again: a point on a ledge gets a link down where the way back up is refused, and joins the big
  component when another link brings a route back (the log's `+ a -> b`, `+ a <- b`).
* **Rounds.** The first round links into the big component as the prune leaves it. Then the big
  component is found again, and the next round links to the points the last one brought in, so a
  piece that only reaches another piece joins through it. It ends when a round brings in nothing.
  Only listed points take part (`listed`: not the patrol points, which have no links). A graph whose
  big component has no plain world point has no walk graph to join: mp4, whose 25 points are start,
  cover and direction points, gets nothing (#851).
* **The test** (`walkable`): whether a character can walk the link the way it goes, or why not.
  - A floor under each end (`Arena::floor_at` for the AI, from STEP_UP over the point; where it
    finds none, the lowest of the ledge grace's ring round it), with a world point no more than
    PATCH_END_OVER (2 m) over it: the data's stand 0.4-0.5 m over theirs, up to 1.3 m on a slope
    ([route.md](route.md)), and mp8's two grids at y 19.4 over its pits, 3-9 m deep, are in the air.
    A start point is taken at its floor however high it stands, as the one who starts there lands
    on it (the arenas' stand 0.6-1.3 m over their floors, mp2's start_point6 2.2 m).
  - The ground walked from end to end (`walk`), as the movement follows it: a floor every 0.2 m
    (half LEDGE_PROBE's first distance) looked for from STEP_UP (0.5 m) over the feet, so no step up
    a character can't take, and nothing steeper than 65 degrees (0x30c440's cosine, `floor_at`'s
    limit, which rises 0.43 m in a sample); no more than LEDGE_PROBE_DROP (2.75 m) under the feet,
    the most the AI's drop probe walks off (FUN_00115b00's numbers; a fall hurts past 5 m,
    FUN_0012b740), the way back up being another link, which the test refuses; and the walk ending
    within STEP_UP of the far end's floor, not under a point on a rock or a walkway, nor on a walkway
    over one on the ground. Where `floor_at` finds no floor under the middle, the ledge grace holds
    the walker up (`grace`: FUN_0012b950's probe, a floor within 0.8 x BODY_RADIUS round the place,
    no more than GRACE_DROP, 0.1 m, under the feet, as play.rs gives it to a character the AI
    doesn't steer): the arenas' ground has seams `floor_at` finds nothing on (on a 0.5 m grid of mp2's,
    a row of four along z 26.3 at x -17.6 to -16.1 and a diagonal from (-34.1, 20.3) to
    (-31.6, 21.8)); without the grace the prune refused 43 of mp2's data links for want of a floor,
    with it 5. The first version looked for each floor from over the straight line between the
    ends' floors: it took a floor under a walkway the walker would stay on, and refused a slope that
    bends.
  - No slide surface on the way steep enough to take a character down it (`slides_down`, by
    play.rs `slide`'s rule, FUN_0012c020 / FUN_0012bc60), at each of the walk's floors: on
    slide-flagged ground a walker's slide starts within a quarter of a second, and its first move
    goes across enough to carry on from some 22 degrees (under SLIDE_BLOCKED, a tenth of it, the
    slide ends as it starts). mp7's 19.4 m link up to its east raised floor crossed a 61-degree lip
    of one at its foot, and the route test's character slid back off it for as long as it ran.
  - The corridor clear (`clear`, FUN_0004ce30's query: the terrain, the placed objects, the
    blockers and the hinters) PATCH_LIFT (0.6 m, a little over a step) over the walk's floors,
    along the middle and a body's radius (0.4 m) either side, FUN_000410a0's two rays as
    play_vehicle_boarding.rs's `leg_open` asks them, and along the middle at PATCH_HEAD (1.5 m,
    under a head): straight from end to end, and where that meets anything, floor to floor along
    the way, so a hump of the ground isn't a wall, nor a ramp's bend (mp3's ramp up to its walkway
    at x -2: the straight ray from h_fc194cbe to h_f7168970 met the object h_125580d1 2.5 m along,
    the rays floor to floor nothing, and the route test walks it).
  - The AI's drop probe (play.rs `ledge_ahead`, FUN_00115b00's numbers) quiet at each floor, the
    way the link goes, where its three probes stay on the link; no step into a liquid that burns
    (play_liquids.rs `steps_into_burning`).
  - At its start, if its own radius is over 0.7 (h_e6564e8a; most of the arenas' start points
    have 0.75 or 1), the corner rule's corridor on to the other end clear (`nav::held_for_good`):
    FUN_00026d80 takes the point's own radius after the corner's 0.6, so the rule holds the walk at
    the point for as long as FUN_00026a50's 0.8 m corridor is blocked. Without the test mp2's patch
    linked start_point0 where its corridor is blocked, and every walk from it stood there for good.
* **mp8's doors** are open while it tests, and put back as they were after (`Doors`): the arena's
  ten anim-trigger doors open as it starts (FIRST_UPDATE, signal 13), two of them 1.6 m from
  start_point6 and start_point7, and four more open from the plate-detectors before them (signals
  50 and 42, through routers). With them shut, six of mp8's start points stayed off. mp1-mp7 have no
  doors.

What it does (`BF_DEATHMATCH=1 BF_MAP=<map> BF_ROUTE_LOG=2 BF_CAPTURE_FRAMES=1`; the pieces are the
both-ways count, the big one the strong one):

The prune (the data's links one way each, between the points that take part, and its pieces):

| Map | The data's links (pieces) | Left out | Why |
|---|---|---|---|
| mp1 | 808 (7: 227, 2, 2, 1, 1, 1, 1) | 34 | 16 the corridor, 9 a drop, 5 no floor on the way, 3 a step, 1 the corner rule |
| mp2 | 347 (16: 115, then 15 single points) | 53 | 39 the corridor, 4 an end in the air, 3 a drop, 3 a step, 3 the walk's end, 1 no floor on the way |
| mp3 | 602 (21: 167, 4, 3, 2, 2, ...) | 50 | 29 the corridor, 8 a drop, 8 no floor on the way, 4 an end in the air, 1 a step |
| mp4 | 6 (22) | none: no walk graph (#851) | |
| mp6 | 1013 (2: 208, 2) | 29 | 12 the corridor, 6 no floor on the way, 4 a drop, 2 a liquid that burns, 2 a slide surface, 2 the walk's end, 1 a step |
| mp7 | 1014 (24: 119, 34, 25, 21, 16, 4, ...) | 98 | 88 the corridor, 6 a slide surface, 2 a drop, 2 the walk's end |
| mp8 | 3998 (29: 510, 21, 20, 3, 2, ...) | 898 | 752 an end in the air (its two grids over the pits), 63 the corridor, 34 the walk's end, 33 a step, 14 no floor under an end, 2 a slide surface |

The patch, on what the prune leaves (the time is the prune's and the patch's together, once as the map
starts, on this machine):

| Map | Pieces then | Big one | Links added: both ways, one way (rounds) | Refused | Pieces after | Big one after | Start points in it | Time |
|---|---|---|---|---|---|---|---|---|
| mp1 | 11 (146, 64, 15, 2, 2, 1, ...) | 146 | 17, 1 (6) | 1859 | 3 (233, 1, 1) | 233 | 16 of 16 | 162 ms |
| mp2 | 24 (44, 34, 31, then 21 single points) | 34 | 13, 2 (2) | 190 | 20 (44, 38, 31, then 17 single points) | 38 | 4 of 15 | 23 ms |
| mp3 | 27 (163, 4, 2, 2, 1, ...) | 163 | 49, 5 (2) | 1249 | 8 (182, 4, 2, 2, 1, 1, 1, 1) | 182 | 16 of 16 | 92 ms |
| mp6 | 5 (206, 1, 1, 1, 1) | 206 | 5, 0 (2) | 94 | 2 (209, 1) | 209 | 16 of 16 | 55 ms |
| mp7 | 28 (119, 34, 24, 19, 15, 4, ...) | 119 | 58, 3 (3) | 1031 | 15 (165, 24, 19, 15, 4, 1, ...) | 165 | 12 of 16 | 134 ms |
| mp8 | 88 (424, 30, 20, 20, 2, ...) | 424 | 89, 0 (5) | 7664 | 63 (493, 30, 1, ...) | 493 | 16 of 16 | 615 ms |

What it leaves off (its "left off" lines):
* **mp2 off its plateau**, 92 points with 11 of its 15 start points: all of the map but the plateau
  (y 43) with start_point0, 4, 10 and 13 (see "Not done"). 75 of the 92 have no point of the big
  component within 20 m. The nearest links of the others drop 8.8-8.9 m (from the high ground
  between start_point7 and start_point14, y 58-63), step 3.6-7.3 m up or end 3.2-8.7 m under the
  plateau's points (from the basin round start_point8, y 33-35), cross a gap with no floor (2), meet
  the rock h_ec8afbd8, or end in the air (h_10ac3707, 2.0 m over its floor).
* **mp7's three raised floors**, a teleporter pad on each (72 points): the west one (x -57 to -38,
  y 36) with start_point1 and start_point5, the east one (x 3 to 57, y 36) with start_point2, and the
  top platform (y 42) with start_point15. The ways down from the west and east floors cross slide
  surfaces of 36-63 degrees (21 points' nearest links) or gaps with no floor (8); the top platform
  stands 13 m over the ground (23 points); 20 have nothing within 20 m. The west floor meets the
  ground by a slope of some 54 degrees at x -43..-38, z -1.5..1.0, and the links tried down it meet
  slide surfaces of 56-57 degrees at (-43.9, 0.0) and (-41.4, -3.7); the east floor's one way up on
  foot has slide surfaces of 46-61 degrees, which slid the route test's character back down before
  the slide test.
* **mp8's 91**: 51 points of its two grids at y 19.4 over the pits (an end in the air); 31 on a
  lower floor at y 15.5, under the deck at y 19.6 (x 30 to 49, z 3 to 34: a piece of 30 and one
  on its own), whose nearest links end 4.1 m under the deck's points or step 3.9-4.0 m up; and nine
  single points by an object or a blocker (h_e71f9616, h_e7eafa3d, h_09ef5f11 ...).
* **mp3's twelve** on raised edges (y 33.6-37.3: steps of 0.9 m up, and of 6-7 m to the points
  below them), one by the object h_ee18a680 and one in the air.
* **mp1's two and mp6's one**, against an object or a blocker (their corridors meet it 0.1 m along):
  mp1's h_e39c4dfc (the object h_1861881a) and h_146db9b9 (h_e70c4c03, at head height), mp6's
  h_fbf761ad (a blocker of h_041cf6ff).

Every start point off the big component is on its own, with no link in or out (the log's "off it"):
the data links none on mp2, mp3 and mp7, and the patch links into the big component only.
bf_level's `BF_ROUTE` reads the data's graph unpatched (the test is bf_play's).

### Not done

* **mp2 off its plateau.** The data joins mp2's plateau (y 43) to the rest of the map only by links
  the prune leaves out: two between pads' warp destinations (h_0bbccc9b - h_10b59d21, 79.3 m;
  h_19b2adb7 - h_fdd63814, 59.5 m), which don't warp a deathmatch character yet
  ([subject-relays.md](../triggers/subject-relays.md)), and a chain through a rock
  (h_02a2562b - h_0ba566bd, the object h_ec8afbd8). On foot the plateau's one way down is a narrow
  ramp (x -19.1 to -17.1, z 2 to 18, down to some 36 m) with no point on it or in line with it, so
  no straight link follows it: 11 of the 15 start points have no route to any other
  (the first version, which kept the data's links, had all 15 in the big component, and its walks
  stood against the rock or on a pad). The pads in deathmatch (to be their own ticket) would join it
  the game's way; on foot it would need points of Reloaded's own on the ramp, and a patch that joins
  the pieces off the big component to each other (the pieces off the plateau, of 44 and 31 points,
  stay apart, and the start points there unlinked).
* **mp7's raised floors** stay off (above) until the pads warp a deathmatch character (the same
  ticket).
* **The route hook's falls**, not the graph's: BF_TEST_ROUTE drives the controlled character, which
  has no drop stop (play.rs gives `ledge_ahead`'s stop only to a character the AI steers), and the
  walk's look-ahead skip (FUN_00026d80) looks for walls only, so a skip can cut a corner over an
  edge the links go round. mp1's walk from start_point0 to start_point3 skips h_f6b2e2b9 at
  h_ea14e0c0 and walks off the walkway at y 26.2 at (5.6, 18.6), 5.7 m down (verified.md); each
  link of its route passes the test. The first version's other falls (mp1's 5 and 7, mp3's 1, 5
  and 6) were on routes over data links the prune leaves out, which now go round: mp1's
  h_1de51485 - h_e08025c4 (a drop of 7.1 m at (8.4, -9.0), where the walkway bends round
  h_f130fd9b) and mp3's h_e2b7bb9f - h_ebfd554f (7.1 and 9.4 m).
* **A bot at a seam.** The test holds the walker up with the ledge grace where `floor_at` finds
  nothing (`grace`), as the controlled character's movement does, but play.rs holds a character the
  AI steers wherever `floor_at` finds no floor under its middle ("no floor under it"), without the
  grace: on the arenas' seams (mp2's, above) a bot could be held on a link the test passed. The
  game's fall start (FUN_0012b950) gives every character the grace. Not seen yet: the route hook
  walks the controlled character.
