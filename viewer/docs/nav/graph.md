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
game's level list) Reloaded adds walk points of its own where the ground has a way the data's
points have no link along (`OWN_POINTS`: mp2's ramp), leaves out the data's links a character
can't walk (`Graph::prune`), and links the points off the big component in (`Graph::patch`), the
last two with play_nav.rs `walkable` as the test on the level's own collision. The level's data
isn't changed, only the graph built from it; every point and link added is Reloaded's own. The
squad deathmatch maps, the missions and Reloaded's own maps keep the data's graph: BF_ROUTE_LOG has
no patch line on them, and their frames are the same as before (verified.md).

* **Reloaded's own walk points** (play_nav.rs `OWN_POINTS`, added with `Graph::push` before the
  prune), in a table by map, on the arenas only. They are placed from the level's floor grid
  (`Arena::floor_at` every 0.5 m), not taken from the game's data: plain world points
  (h_f95afb93) with no radius, 0.45 m over their floors (PATCH_OWN_OVER, where the data's stand),
  their flags as every world and start point of the arenas' data has them (`OWN_FLAGS`: h_0bb771a2, bit 14, alone,
  as FUN_00059b60 leaves a point; the first version also set h_09aeb0fa, bit 13, which gave whoever
  had one for its own point 0.5 more stealth, FUN_00054ec0, and h_1346678f, bit 15, which
  RETURN_HOME's start and MOVE_OUT's nearest point read), named `reloaded_<map>_<n>`, each with
  its links both ways (to a level point by name, or to the map's own point before it), Reloaded's
  own like the points. The prune tests their links like
  the data's, with the body's walk too (below), and the patch links the pieces off the big
  component to them as to the level's points. Each has the no-skip bit (`WorldPoint::NO_SKIP`, the
  one the data's points get from a non-empty h_ed6a7490): the walk's look-ahead skip (FUN_00026d80)
  is never taken from or to one, so a walk keeps to the way they mark. BF_ROUTE_LOG lists them with
  their links ("Reloaded's own walk points") and names them in its lines.
  - **mp2's ramp**, four of them down its middle, in a chain from h_19b2adb7 (-18.9, 43.2, 0.9),
    the plateau pad's direction point (below):
    reloaded_mp2_1 (-18.1, 43.0, 4.0), reloaded_mp2_2 (-17.9, 42.4, 9.0), reloaded_mp2_3
    (-18.1, 39.0, 13.5), reloaded_mp2_4 (-18.6, 36.2, 18.0). mp2's plateau (y 42-43, with
    start_point0, 4, 10 and 13) meets the rest of the map only by a narrow ramp: a tongue of the
    plateau from z 3.5 to 9, then down to y 36 at z 18, 34 degrees on average and 45 on its steepest
    half metre, walkable from x -19.1 to -17.1 (at z 9.3 to 9.8 from x -18.6: a face drops to the
    west of it, and the ground ends at x -16.6 to the east), with a crease of steep slivers on its
    west side (no floor at x -19.1 to -20.1, z 14.3 to 16.3) and a slope of 50-58 degrees west of
    it down to the basin (the floor grid). The data has no point on it or in line with it: the
    nearest at its foot, h_07656217 (-19.8, 35.8, 20.7), is 21.2 m from the nearest at its top,
    h_19b2adb7, which is no plain point: it is the plateau pad's direction point (h_0cec69df), where
    the warp from the pad at h_fdd63814 lands (warp-trigger h_f88035c8's `world-point`, fired by
    plate-detector h_1219602a through h_0a1f5ca3), and it stands in the plateau pad's own plate,
    plate-detector h_09103190 (a box of 3 x 4 x 3 m turned 23 degrees, x -20.7 to -16.7 and
    z -0.9 to 3.0 over the plateau's floor, whose warp h_e886a1bc goes to h_fdd63814); the chain
    walks over it ("Not done"). The data joins the plateau to the rest only by links the prune
    leaves out: two between pads' warp destinations (h_0bbccc9b - h_10b59d21, 79.3 m;
    h_19b2adb7 - h_fdd63814, 59.5 m), which don't warp a deathmatch character yet
    ([subject-relays.md](../triggers/subject-relays.md)), and a chain through a rock
    (h_02a2562b - h_0ba566bd, the object h_ec8afbd8). Without the four points 11 of mp2's 15 start
    points had no route to the plateau's (the first version, which kept the data's links, had all 15
    in the big component, and its walks stood against the rock or on a pad). The patch links the
    ground round the foot to the lower two in its first round, 12 links: seven both ways
    (h_07656217, 3.0 m, h_14dd4f10, h_1fd28ade and h_16d5ba48 to reloaded_mp2_4; h_14dd4f10,
    h_0e625281 and h_1dda7f86 to reloaded_mp2_3) and five one way down from reloaded_mp2_4
    (start_point3, h_0ddcebf2, h_0e625281, h_0fd41eaa, h_e6c6c388), whose ways up the test refuses
    at the foot's west side: a step of 0.9-1.0 m (from h_0ddcebf2, h_0e625281 and h_e6c6c388, at
    (-19.5, 19.8), (-20.2, 18.1) and (-20.3, 18.6)), the object h_1653f7df there holding the body
    (from start_point3, at (-21.0, 19.5)), or no floor in the crease (from h_0fd41eaa, at
    (-20.0, 16.1)); the routes up go by the seven both ways. Before the chain the patch linked each
    of the four to h_19b2adb7 itself, and the lower two's links went along the ramp's west side,
    where the route test's character walking up was held by the crease and slid off down the slope;
    before the no-skip bit its walks up skipped reloaded_mp2_3 for reloaded_mp2_2 straight up that
    slope from h_0e625281.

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
  piece that only reaches another piece joins through it. When a round brings in nothing, a round
  of the second step (Reloaded's own) takes the pieces still off the big component: each of their
  points links by the same rule to the points of the other pieces off it (the log's `..., piece to
  piece`), so a start point with no way into the big component joins the ground round it, and two
  pieces that each have a way one way only, one in and one out, join it through each other. The
  first step goes on from what that brings in, and it all ends when neither adds a link. A link the
  second step refuses isn't why a point is off the big component: "left off" gives the nearest the
  first step refused. Only listed points take part (`listed`: not the patrol points, which have no
  links). A graph whose big component has no plain world point has no walk graph to join: mp4's
  data, whose 25 points are start, cover and direction points, gets one made from its ground
  first (#851, [mp4's walk grid](#mp4s-walk-grid-851-reloadeds-own) below), which the patch then
  links them into; an arena with neither would get nothing linked.
* **The test** (`walkable`): whether a character can walk the link the way it goes, or why not.
  - A floor under each end (`Arena::floor_at` for the AI, from STEP_UP over the point; where it
    finds none, the lowest of the ledge grace's ring round it), with a world point no more than
    PATCH_END_OVER (2 m) over it: the data's stand 0.4-0.5 m over theirs, up to 1.3 m on a slope
    ([route.md](route.md)), and mp8's two grids at y 19.4 over its pits, 3-9 m deep, are in the air.
    A start point is taken at its floor however high it stands, as the one who starts there lands
    on it (the arenas' stand 0.6-1.3 m over their floors, mp2's start_point6 2.2 m). Since #851 a
    cover point is taken at the ground over it, looked for from COVER_UNDER (3.5 m) over the point,
    and at its floor however high it stands (`point_floor`; mp4's are the arenas' only cover points:
    [mp4's walk grid](#mp4s-walk-grid-851-reloadeds-own)).
  - The ground walked from end to end (`walk`), as the movement follows it: a floor every 0.2 m
    (half LEDGE_PROBE's first distance) looked for from STEP_UP (0.5 m) over the feet, so no step up
    a character can't take, and nothing steeper than 65 degrees (0x30c440's cosine, `floor_at`'s
    limit, which rises 0.43 m in a sample); no more than LEDGE_PROBE_DROP (2.75 m) under the feet,
    the most the AI's drop probe walks off (FUN_00115b00's numbers; a fall hurts past 5 m,
    FUN_0012b740), the way back up being another link, which the test refuses; and the walk ending
    within STEP_UP of the far end's floor, not under a point on a rock or a walkway, nor on a walkway
    over one on the ground. Where `floor_at` finds no floor under the middle, the ledge grace holds
    the walker up (`grace`: FUN_0012b950's probe, a floor within 0.8 x BODY_RADIUS round the place,
    no more than GRACE_DROP, 0.1 m, under the feet, as play.rs gives it to every character since
    #854, the ground loop's `here` and `floor`): the arenas' ground has seams `floor_at` finds
    nothing on (on a 0.5 m grid of mp2's, a row of four along z 26.3 at x -17.6 to -16.1 and a
    diagonal from (-34.1, 20.3) to (-31.6, 21.8)); without the grace the prune refused 43 of mp2's
    data links for want of a floor, with it 5. The first version looked for each floor from over
    the straight line between the ends' floors: it took a floor under a walkway the walker would
    stay on, and refused a slope that bends.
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
  - For the patch's links and Reloaded's own (not the data's, which the prune tests without it), the
    body's walk (`body_walk`): the walker's body steered straight at the far end 0.2 m at a time
    (PATCH_STEP, the walk's spacing) and moved as the movement moves a character: each step swept
    level against the walls (`Arena::move_body`, its walls from STEP_UP over the feet to
    BODY_HEIGHT, as play.rs `walls` sweeps every character's move), the feet put on the floor there,
    a step up taken only where the body rises clear of the walls (`Arena::clear`, the ground loop's
    hold, #285). It must come within CORNER_RADIUS (0.6 m) of the far end on its floor; a step that
    makes no headway, a drop past LEDGE_PROBE_DROP, no floor, a step up into a wall or three times
    the steps the way takes refuse it. The walk's floors and the corridor's rays follow the straight
    line and miss what the body meets beside it: on mp2's ramp the route test's character, walking
    up links the rest of the test passed, was held by the steep slivers of its collision on the west
    side (BF_HELD_LOG: "held ... short ... by body 3 (object 44)", at (-18.9, 14.9) and
    (-19.5, 12.2)), slid along them down the slope to the west and stood there for good: 3 of 6 walks
    up to start_point0. With the body's walk the prune would leave out 10 more of the seven arenas'
    data links (3 on mp2, 1 on mp3, 2 on mp6, 3 on mp7, 1 on mp8) and keep every start point where
    it is (a diagnostic build's count); the prune is left as it was.
* **mp8's doors** are open while it tests, and put back as they were after (`Doors`): the arena's
  ten anim-trigger doors open as it starts (FIRST_UPDATE, signal 13), two of them 1.6 m from
  start_point6 and start_point7, and four more open from the plate-detectors before them (signals
  50 and 42, through routers). With them shut, six of mp8's start points stayed off. mp1-mp7 have no
  doors.

What it does (`BF_DEATHMATCH=1 BF_MAP=<map> BF_ROUTE_LOG=2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1
BF_MUTE=1 BF_BACKGROUND=1`: without BF_CAPTURE the run never ends; the pieces are the both-ways
count, the big one the strong one):

The prune (the data's links one way each, between the points that take part, and its pieces; the
eight one-way links of mp2's own walk points, which it passes, aren't counted):

| Map | The data's links (pieces) | Left out | Why |
|---|---|---|---|
| mp1 | 808 (7: 227, 2, 2, 1, 1, 1, 1) | 34 | 16 the corridor, 9 a drop, 5 no floor on the way, 3 a step, 1 the corner rule |
| mp2 | 347 (16: 115, then 15 single points) | 53 | 39 the corridor, 4 an end in the air, 3 a drop, 3 a step, 3 the walk's end, 1 no floor on the way |
| mp3 | 602 (21: 167, 4, 3, 2, 2, ...) | 50 | 29 the corridor, 8 a drop, 8 no floor on the way, 4 an end in the air, 1 a step |
| mp4 | 6 (22) | 4 | 4 an end in the air (the direction points h_10b59d21 and h_fdd63814, 42.8 and 13.3 m over their floors; its two cover points' link is kept, #851) |
| mp6 | 1013 (2: 208, 2) | 29 | 12 the corridor, 6 no floor on the way, 4 a drop, 2 a liquid that burns, 2 a slide surface, 2 the walk's end, 1 a step |
| mp7 | 1014 (24: 119, 34, 25, 21, 16, 4, ...) | 98 | 88 the corridor, 6 a slide surface, 2 a drop, 2 the walk's end |
| mp8 | 3998 (29: 510, 21, 20, 3, 2, ...) | 898 | 752 an end in the air (its two grids over the pits), 63 the corridor, 34 the walk's end, 33 a step, 14 no floor under an end, 2 a slide surface |

The patch, on what the prune leaves (mp2's pieces with its own four walk points, its plateau's 38;
mp4's with its walk grid, #851; the time is the prune's and the patch's together, once as the map
starts, on this machine, and mp4's its grid's too):

| Map | Pieces then | Big one | Links added: both ways, one way; piece to piece (rounds) | Refused | Pieces after | Big one after | Start points in it | Time |
|---|---|---|---|---|---|---|---|---|
| mp1 | 11 (146, 64, 15, 2, 2, 1, ...) | 146 | 17, 1; 0 (6) | 1859 | 3 (233, 1, 1) | 233 | 16 of 16 | 176 ms |
| mp2 | 24 (44, 38, 31, then 21 single points) | 38 | 60, 27; 0 (6) | 584 | 5 (130, 1, 1, 1, 1) | 130 | 15 of 15 | 61 ms |
| mp3 | 27 (163, 4, 2, 2, 1, ...) | 163 | 51, 5; 2 (3) | 1261 | 7 (182, 4, 3, 2, 1, 1, 1) | 182 | 16 of 16 | 103 ms |
| mp4 | 25 (1077, the walk grid; 2; then 23 single points) | 1077 | 128, 4; 0 (2) | 426 | 3 (1100, 1, 1) | 1100 | 16 of 16, and 5 of 5 cover points | 363-423 ms (the grid's 288-340) |
| mp6 | 5 (206, 1, 1, 1, 1) | 206 | 5, 0; 0 (2) | 94 | 2 (209, 1) | 209 | 16 of 16 | 58 ms |
| mp7 | 28 (119, 34, 24, 19, 15, 4, ...) | 119 | 93, 6; 38 (4) | 1188 | 8 (165, 25, 21, 17, 6, 1, 1, 1) | 165 | 12 of 16 | 215 ms |
| mp8 | 88 (424, 30, 20, 20, 2, ...) | 424 | 89, 0; 0 (5) | 8950 | 63 (493, 30, 1, ...) | 493 | 16 of 16 | 715 ms |

What it leaves off (its "left off" lines, with the nearest link into the big component the first
step tried):
* **mp7's three raised floors**, a teleporter pad on each (72 points, with four start points: see
  "Not done"): the west one (x -57 to -38, y 36) with start_point1 and start_point5, the east one
  (x 3 to 57, y 36) with start_point2, and the top platform (y 42) with start_point15. The ways down
  from the west and east floors cross slide surfaces of 36-63 degrees (21 points' nearest links) or
  gaps with no floor (8); the top platform stands 13 m over the ground (23 points, their walks
  ending 12.8-13.7 m over the far end's floor); 20 have nothing within 20 m. The west floor meets
  the ground by a slope of some 54 degrees at x -43..-38, z -1.5..1.0, and the links tried down it
  meet slide surfaces of 56-57 degrees at (-43.9, 0.0) and (-41.4, -3.7); the east floor's one way
  up on foot has slide surfaces of 46-61 degrees, which slid the route test's character back down
  before the slide test. The second step joins them by floor (38 links), into pieces of 25 (the
  east floor), 21 (the top platform), 17 and 6 (the west floor's south part and its north end) and
  three single points.
* **mp8's 91**: 51 points of its two grids at y 19.4 over the pits (an end in the air); 31 on a
  lower floor at y 15.5, under the deck at y 19.6 (x 30 to 49, z 3 to 34: a piece of 30 and one
  on its own), whose nearest links end 4.1 m under the deck's points or step 3.9-4.0 m up; and nine
  single points by an object or a blocker (h_e71f9616, h_e7eafa3d, h_09ef5f11 ...).
* **mp3's twelve** on raised edges (y 33.6-37.3: steps of 0.9 m up, and of 6-7 m to the points
  below them), one by the object h_ee18a680 and one in the air. The second step links three of
  them at y 36 to each other (h_033956e1, h_0a3e6677, h_132c7ab8), which leaves pieces of 4, 3 and
  2 and three single points.
* **mp2's four**, none a start point: h_04bb49c3 and h_f4a83003 against an object (h_ecea5344,
  h_13e73fc1), h_0ba566bd by the rock h_ec8afbd8, h_10ac3707 in the air (2.0 m over its floor).
* **mp1's two and mp6's one**, against an object or a blocker (their corridors meet it 0.1 m along):
  mp1's h_e39c4dfc (the object h_1861881a) and h_146db9b9 (h_e70c4c03, at head height), mp6's
  h_fbf761ad (a blocker of h_041cf6ff).
* **mp4's two direction points in the air** (#851): h_10b59d21 (-58.1, 56.4, 10.0), 42.8 m over
  its floor, and h_fdd63814 (24.9, 56.6, 25.4), 13.3 m over an object's top; the grid's nearest
  points are 40.3 and 41.1 m off, nothing within 20 m. Its other two (h_0bbccc9b, h_19b2adb7) stand
  on the ground and are linked in.

The start points off the big component are mp7's four, each in a piece of its floor's points (the
log's "off it"): the data links no start point on mp2, mp3 and mp7, and the second step links them
to the pieces round them. bf_level's `BF_ROUTE` reads the data's graph unpatched (the test, the
own points, mp4's walk grid and the patch are bf_play's).

### Not done

* **mp7's four start points on its raised floors** can't join the big component (12 of its 16 are
  in it): the ground doesn't let a character walk between the raised floors and the rest of the
  map, only the teleporter pads do, and the pads don't warp a deathmatch character yet
  ([subject-relays.md](../triggers/subject-relays.md); the pads in deathmatch are #858). The
  second step joins each to the floor round it, so each is in a piece of its floor's
  points; the nearest link into the big component the first step tried, and why it refused it:
  - start_point1 (-38.1, 36.6, 52.0), the west floor's north end, in a piece of 6: to start_point7
    (-24.1, 29.8, 46.9), 16.4 m, a slide surface of 62 degrees on the way at (-33.9, 50.4);
  - start_point5 (-42.5, 36.5, 8.5), the west floor's south part, in a piece of 17: to h_e128d4a0
    (-33.2, 29.5, 6.9), 11.7 m, no floor on the way at (-36.1, 7.4), the floor's edge;
  - start_point2 (36.7, 36.5, 29.9), the east floor, in a piece of 25: to h_12e586b4
    (23.8, 29.2, 18.9), 18.5 m, a slide surface of 36 degrees on the way at (28.7, 23.1);
  - start_point15 (-5.6, 42.7, 12.8), the top platform, in a piece of 21: to h_ffcdf3af
    (-8.9, 29.1, 11.3), 14.1 m, the walk ends 13.0 m over the far end's floor (the platform stands
    13 m over the ground).
  The west floor's two pieces don't join each other either: the links tried between its north end
  and the rest meet objects (h_fcca17e4, h_e3ed1157, h_078984f4), slide surfaces of 54-62 degrees
  or a drop of 4.9 m.
* **Reloaded's own walk points are placed by hand**, from the floor grid, not found by a search of
  the ground: an arena whose data leaves out a way on foot needs its own entry in `OWN_POINTS`. mp2
  is the only one that needed one (every other arena's start points join, but mp7's above, whose
  floors have no way on foot to join). The one search of the ground, #851's walk grid (below), runs
  only where the data has no walk graph at all (mp4): over an arena that has one, its points would
  stand beside the data's.
* **Routes over the pads** (#858's). Every arena direction point (h_0cec69df, where a pad's warp
  lands) stands in its pad's plate-detector box or within 0.12 m of it (mp6's h_0bbccc9b 0.01 m and
  h_10b59d21 0.12 m out of theirs), so a body on one is in the plate (play_triggers.rs `inside`
  grows the box by the body's radius). The patch adds 21 links to or from them (mp2 4, mp3 7, mp6
  3, mp7 6, mp8 1; mp1 none), mp2's own chain hangs off one (h_19b2adb7, above), and the data's
  links to them that the prune keeps take routes over them too: mp1's h_0b0d2921, in plate
  h_10119572, keeps its links to start_point4, h_e2074d36 and h_eb007da0 (its 63.4 m link to its
  pair h_f56744a9, a way only the warp makes, is left out both ways). The pads don't warp a
  deathmatch character yet ([subject-relays.md](../triggers/subject-relays.md)), so a walk crosses
  them as plain ground; once they do (#858), a route over a pad will warp its walker mid-route to
  the pair's point, and its walk will have to be planned again from there. mp2's chain isn't
  anchored on a plain point instead: the plate's box covers the plateau's floor at the ramp's top
  (x -20.7 to -16.7, z -0.9 to 3.0), the nearest plain point there, h_e68b1dce (-16.2, 42.7, -3.7),
  lies beyond it from the ramp (the straight walk to it from reloaded_mp2_1 crosses the box), and
  a way round it on foot keeps to the plateau's edges: on the east, 1.0-1.4 m of floor between the
  box and a drop of 2.2-4.7 m (z 0.3 to 2.8), where a body 0.8 m across has 0.1-0.3 m to spare on
  either side; on the west, past cells where `floor_at` finds nothing (x -20.1 to -19.6 at z 3.3,
  x -20.6 at z -1.2 to -0.2). A chain round it would take more own points on one of those edges,
  not a cheap change (the floor grid every 0.5 m, and the box as play_triggers.rs tests it).
* **The route hook's falls**, not the graph's: BF_TEST_ROUTE drives the controlled character, which
  has no drop stop (play.rs gives `ledge_ahead`'s stop only to a character the AI steers), and the
  walk's look-ahead skip (FUN_00026d80) looks for walls only, so a skip can cut a corner over an
  edge the links go round. mp1's walk from start_point0 to start_point3 skips h_f6b2e2b9 at
  h_ea14e0c0 and walks off the walkway at y 26.2 at (5.6, 18.6), 5.7 m down (verified.md); each
  link of its route passes the test. The first version's other falls (mp1's 5 and 7, mp3's 1, 5
  and 6) were on routes over data links the prune leaves out, which now go round: mp1's
  h_1de51485 - h_e08025c4 (a drop of 7.1 m at (8.4, -9.0), where the walkway bends round
  h_f130fd9b) and mp3's h_e2b7bb9f - h_ebfd554f (7.1 and 9.4 m).
* **A crack at mp2's ramp foot**, the movement's, not the graph's: a sliver of the collision
  0.5-1.0 m deep at the foot, west of its middle, by the object h_1653f7df (the floor grid's low cells
  along x -20.1 to -20.6, z 17 to 22, at y 34.9-35.1 among 35.5). The route test's walk up from
  start_point5 turns from h_07656217 to reloaded_mp2_4 within ARRIVE (2 m) of it, at (-20.5, 21.9),
  drops its middle into the crack at (-19.75, 20.56), its feet at y 34.53, and stands there for
  good: play.rs finds the floor under a character down its middle (`floor_at`), so it falls into a
  crack narrower than its body, and the step-up hold (`Arena::clear`, #285) refuses every step out,
  0.12-0.41 m up, as the body would rise into the crack's sides (BF_HELD_LOG: "a step up 0.27 m
  into a wall"). The other five walks up cross it, start_point1's over the same last points. The
  links into reloaded_mp2_4 from the west that the test refuses for a step of 0.9-1.0 m meet it, at
  (-19.5, 19.8) to (-20.3, 18.1).
* **A bot at a seam** (done in #854). The test holds the walker up with the ledge grace where `floor_at`
  finds nothing (`grace`), as the controlled character's movement does, but play.rs held a
  character the AI steers wherever `floor_at` found no floor under its middle ("no floor under
  it"), without the grace: on mp2 seven bots were held 148 times in 60 s at four places on their
  routes. The game's fall start (FUN_0012b950) gives every character the grace, and since #854
  play.rs does too: none is held there ([brain/bots.md](../brain/bots.md)).
* **A bot held at a corner by its own goal** (done in #854: the route kept from frame to frame,
  play_follow.rs `let_go_followed`, [brain/bots.md](../brain/bots.md)). #852's bots plan their
  pursuit's route again nearly every frame (play_goals.rs `pursue_start`, GOAL_PURSUE's start, not
  its walk's end; on main too, where mp6's bots plan 71-85 routes each in 10 s), and each plan is
  a fresh walk, while the walk's corner rule takes two steps (FUN_00026d80: the corner point found
  with its next leg blocked, then closed to 0.6 m; nav.rs `Walker::step`). A route planned again
  every frame at a corner point never gets past it: in a seven-bot match on mp2
  (`BF_MATCH=0.5,-,7`) the Molotov Mutant, from start_point5, stands at h_fa005356 from 1.9 s to
  the run's end at 21.4 s (300 frames), held at the corner 298 times, where the route test's walk
  over the same points goes on. On main's graph it had no route at all. The cause was play.rs's NPC
  branch, whose `follow::let_go` dropped the route every frame; since #854 the Molotov Mutant is held
  at h_fa005356 at 3.07 s, reaches it at 3.27 s and goes on, and no corner holds a bot over 0.94 s in that run (up to 1.6 s on the seven arenas in #854's second round, [brain/bots.md](../brain/bots.md)).
  (The bots have brains now, which keep their routes; the NPC branch's let-go keeps the routes of a
  brainless NPC of a type of its own, and drops a squad type's every frame as before: no drive walks
  it.)

## mp4's walk grid (#851, Reloaded's own)

mp4 (The Bush) has no walk graph in its data: its 25 points are its 16 start points, 5 cover points
and 4 direction points, with 6 links among them (the cover points h_f3164234 and h_e81f138e, and two
pairs of direction points, h_0bbccc9b - h_10b59d21, 106.9 m, and h_19b2adb7 - h_fdd63814, 70.2 m,
each both ways), and no plain world point. Nothing in the game makes points as a level runs
(FUN_00059f70's temporary point only joins a place to the points there are), and its AI never
walks an arena (`todo/dm-bots/leads.md` §3), so Reloaded makes a walk graph of its own from the
ground as the map starts (play_nav.rs `ground_grid`, bf/nav.rs `walk_grid`), after the prune and
before the patch, on the level's collision by the patch's rules. It is made for mp4 and tried there
alone ("Not done" below).

* **The grid.** Nodes every GRID_SPACING (4 m) along x and z over the terrain's extent
  (`Arena::terrain_bounds`: mp4's 7 x 7 blocks, (-84, -84) to (84, 84), 43 x 43 nodes), each point
  linked to the eight nodes round its own, 4.0 and 5.7 m off. The levels' own links are 3.5-7.3 m
  long at the median (#720's survey of every level), and a character keeps its own point while
  within 5 m of it (FUN_0014f7a0): every place on the grid's ground is within 2.8 m of a point.
* **The flood**, from the start points' floors (`point_floor`, where a character that starts on
  one lands): each lands on the four nodes round it, the nearest first; then each point made, in
  the order made, tries the eight nodes round its own. The ground is followed there as the
  movement follows it (`follow`, the patch test's walk: a floor every 0.2 m from STEP_UP over the
  feet, the ledge grace, no drop past LEDGE_PROBE_DROP, no slide surface that takes a walker down)
  to where the feet land; that node's point on a floor within STEP_UP of the landing is taken, or a
  new one made there, and the link is tested one way by the patch's test with the body's walk
  (`walkable`), the new point kept only when it passes. A node the ground has no way on to from
  there gets no point from it; a node with one floor over another gets a point on each a link
  reaches. Each way between two points is tested once, from its own end. It ends when nothing new
  is reached (GRID_MOST, 4,096 points, at most).
* **What it keeps** is the largest strong piece (a route from any of its points to any other and
  back) and any other of two points or more with a start point's landing in it, which the patch
  then joins as it joins a level's pieces. The rest, points with a way in and none out (down a drop
  a link passes one way), are left out: a character's own point is the nearest valid point of all
  (FUN_0014f860, FUN_000ab260), and one there would be a dead end.
* **The points** go in after the level's (`push_grid`): plain world points (h_f95afb93) named
  `reloaded_mp4_grid_<n>`, 0.45 m over their floors (PATCH_OWN_OVER), valid, with no radius of
  their own and the arenas' flags (`OWN_FLAGS`), as Reloaded's own walk points, with the grid's
  links one way each as it tested them. As the own walk points they have the no-skip bit
  (`GRID_STATE`): the walk's look-ahead skip (FUN_00026d80: the next plain point taken at once
  when the corridor from the character to the one after is clear) is never taken from or to one,
  so no skip takes a walk off the links the grid tested. Without it (the grid's first version) the walks
  from start_point12 and start_point3 to start_point11 and start_point15 skipped the point at
  (-24, -20) from the one at (-24, -16), the corridor's rays clear, and went straight at a
  boardwalk ramp (object 117, h_12cf3fc9, of type h_fd3a04ab) near (-21, -21), where the body was
  held for good; with it all four reach their end. The route test's lines name them by hash, the
  patch's and the grid's by name.
* **Cover points.** Four of mp4's five stand off its ground, as if placed for another: h_f3164234,
  h_e1182318 and h_e81f138e 1.4, 1.4 and 3.1 m under the terrain there, h_fa1172a2 2.3 m over it
  (h_0c7b862d 0.2 m over). The test takes a cover point at the floor under it as it takes any
  point (from a step over it, `point_floor`), so one under a deck keeps its own floor, and one with
  no floor under it at the ground over it within COVER_UNDER (3.5 m); and at its floor however high
  over it it stands: ATTACK_COVER's walk to a cover point and its hold there measure it across
  (play_cover.rs `walk_to`, OFF_POINT; FUN_0002fd40), so its height keeps no character off it.
  Without it the prune left out the data's link between h_f3164234 and h_e81f138e ("no floor under
  an end") and the patch linked one of the five. They keep their kind (10) and their record, so
  ATTACK_COVER's pick finds them along the links (FUN_000594a0's flood).
* **No bot has taken one** in the runs so far (#851's review: seven-bot matches of 30 s to 3
  minutes). The refusals are the cover filter's own rules (play_cover.rs `accepts`, 0x26240 with
  FUN_00026060 for each enemy), not the graph's: in a 3-minute match (`BF_MAP=mp4 BF_DEATHMATCH=1
  BF_MATCH=3,-,7 BF_COVER_LOG=2`) ATTACK_COVER's start was refused 38 times and the pick found none
  of the five to be had; of the filter's 439 refusals, 320 had an enemy over 50 m from the point (its
  5-50 m test), 100 an enemy outside the point's cone, 11 the point outside 0.75-30 m of the bot and
  8 the point past an enemy, and 13 picks didn't run, the target beyond the gun's reach
  (FUN_00023d00). The five stand west of the map's middle (x -20 to -13, z -19 to 16), within 36 m of
  each other.
* **Threads.** The flood goes a wave at a time (the points the last wave made): a wave's landings
  and tests run on up to 8 threads (`each`), each against the points made before the wave, and are
  then taken in the order a flood on one thread takes them, a link whose node got a point in the
  wave meanwhile tested again on that point's floor. The grid is the one-thread flood's whatever
  the threads do: the same numbers on one thread (1.9 s) as on eight (0.29-0.34 s).

What it makes (`BF_DEATHMATCH=1 BF_MAP=mp4 BF_ROUTE_LOG=1`, the `route grid` line; `=3` lists each
point with the points it links to, and each refusal):

* 1,077 points, 58 of them the start points' landings, and 7,247 links: 3,587 both ways and 73 one
  way (down a slope or a drop whose way back up the test refuses); one strong piece. 8,021 links
  tested, 765 refused: 656 the corridor (615 meet a placed object, 38 a blocker, 3 the terrain),
  75 the body's walk ending 0.5-1.1 m off the far end's floor ("Not done" below), 20 a step up that
  would raise the body into a wall, 7 the body held by an object or a blocker, 6 the walk's end, 1
  the body sliding along a wall. 646 of 8,728 landings found no way on to the node: the map's edge,
  and slopes the ground's walk doesn't take. 6 points left out.
* The prune leaves out the data's four direction links (ends in the air). The patch links in the
  16 start points, the 5 cover points (each to six grid points 0.8-6.4 m off) and the two direction
  points on the ground (h_0bbccc9b, h_19b2adb7), 132 links in two rounds (128 both ways, 4 one way),
  and leaves the two in the air off (above). The big strong component after is 1,100 points, with
  every start and cover point.
* Routes walked (`BF_TEST_ROUTE`, the mp4 recipes in [test-hooks.md](test-hooks.md)): from
  start_point0 to each of start_point1-7, all seven to the route's end, within 2 m of the point, in
  10.1-24.9 s at 30 fps with the no-skip bit (the first version, at 15 fps and skipping, 10.3-24.2 s). Every route between two start points (#851's review: 240, 45 s each at 30 fps): 220
  reach the end (the grid's first version 216); 15 start on start_point6, which holds the player
  ("Not done"), and 5 stick at a boardwalk ramp, object 120 ("Not done"). A seven-bot match's
  bots plan and walk routes over it, where main's found none, and hunt over it (#810,
  [brain/bots.md](../brain/bots.md); [verified.md](verified.md)).

### Not done

* **The body's walk's end on steep ground.** #850's test asks the body to come within 0.6 m
  (CORNER_RADIUS) across of the far end with its feet within STEP_UP of the far end's floor
  (`body_walk`); where the ground by the far end is steeper than some 40 degrees, 0.6 m across is
  more than that up or down, so the test can refuse a link up or down a bank that the rest of it
  passes: 75 of mp4's grid (the body 0.5-1.1 m off, the two floors 0.6-5.0 m apart), whether a
  character walks them not checked. The flood reaches their points by other links. Left as #850
  has it: a change there changes the other arenas' patches.
* **The cover points' heights** are the data's: a route to one ends at its place across, the
  character on the ground over or under it; ATTACK_COVER measures it across, and nothing reads its
  height.
* **mp4's two direction points in the air** stay off the graph (above); nothing walks to them.
* **The walk leaves a point off the link the grid tested** (#920, found in #851's review; the shared
  walk, as mp3's walks past its object 50 on main). The grid tests each link from its point
  (`walkable`), and the walk (FUN_00026d80, nav.rs `Walker::step`) leaves a point from wherever
  it reaches it: within 2 m (ARRIVE), or 0.6 m where the corner rule holds it (CORNER_RADIUS), and
  goes straight to the next. 5 of the 240 routes between start points stick so at a boardwalk ramp,
  object 120 (h_ffac9afc, object 117's type): the four from start_point1 and start_point14 to
  start_point11 and start_point13 reach the point at (24, -12) within 0.6 m on its north side (its
  leg on blocked by the ramp, the left ray at 3.0 m), go on toward (20, -16), and the body is held
  on the ramp's side at (22.9, -12.0); start_point10's to start_point13 reaches (28, -20) 2 m short,
  at (28.0, -22.0), and its way on to (24, -16) is held at (23.5, -18.3) (at 60 fps that one
  reaches its end). A fix is the walk's (every arena's) or the test's (#850's, shared); one the
  grid alone could make, a radius of its own on its points (a walk then reaches one within it, and
  no corner rule runs under 0.7 m), isn't tried.
* **start_point6 holds the player** (#919, found in #851's review; on main too, and the walk graph's
  doing nothing there). A tube 2.6 m thick in object 164's mesh (of type h_fccc1fb0, open, 135 m
  across) leans over the point, its underside some 1.8-2.0 m over the ground, so Reloaded's body
  (one cylinder for everyone, 0.4 m in radius and 1.9 m tall, `BODY_RADIUS`, `BODY_HEIGHT`)
  standing on the point has its head in the tube. Each frame the sweep's push-out
  (`Arena::move_body`) takes the body up to 0.4 m out of the tube, and the ground walk (play.rs
  `ground_walk`) follows the move from where it stood: its first 0.12 m step rises 0.02-0.05 m,
  and the step-up test (`Arena::clear`, #285: a step up into a wall isn't taken) still finds the
  tube within 0.35 m of the raised body, so it is put back where it stood, whichever way it goes
  (the eight ways tried, `BF_HELD_LOG=1`: "a step up 0.02-0.05 m into a wall on its way"). So the
  player started there (`BF_START=12`) or respawned there (play_bots.rs `put` stands it on the
  floor) can't leave, and the 15 routes from it stick. A bot isn't held: the ground walk isn't a
  steered character's, and Edward Kingman, started there, walks off when his hunt starts (3.5 s).
  The game's sweep stops only a move that goes into a contact (FUN_00152f20, SWEEP_ENTERS), so a
  body in a wall moves out of it. A fix is the shared collision's, and none was tried: the step-up
  test could leave out a wall the body already overlaps where it stood, or the start could put the
  body out of the walls, as the squad's places round its leader are (play.rs `formation_place`,
  `Arena::push_out`; whether the step up is then taken isn't known).
* **Another map's ground.** The grid is made for mp4, the one arena of the game's whose data has no
  walk graph, and was tried there alone. `walk_grid` takes its landing and its test as arguments,
  but nothing was tried on another map: whether the editor's maps (#720) can use it (their ground,
  their seeds, the time it takes on a bigger map, `GRID_MOST`) is open.
