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
points have no link along (`OWN_POINTS`: mp2's ramp, mp7's west floor), leaves out the data's
links a character can't walk (`Graph::prune`), links the points off the big component in
(`Graph::patch`), the two with play_nav.rs `walkable` as the test on the level's own collision,
and then puts in the teleporter pads as warps (#858, `Graph::add_pads`:
[below](#the-teleporter-pads-858-reloadeds-own)), which join what no way on foot does. The level's
data isn't changed, only the graph built from it; every point and link added is Reloaded's own. The
squad deathmatch maps, the missions and Reloaded's own maps keep the data's graph (a squad
deathmatch's bots leave some of its links out of their searches,
[below](#a-squad-deathmatchs-bot-links-936-reloadeds-own-temporary-until-856)): BF_ROUTE_LOG has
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
    h_19b2adb7 - h_fdd63814, 59.5 m), which didn't warp a deathmatch character before #858 (they
    are the pads' warps since: [below](#the-teleporter-pads-858-reloadeds-own)), and a chain through a rock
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
    slope from h_0e625281. Since #858 the plateau pad is a warp: reloaded_mp2_1's link to h_19b2adb7
    goes onto its entry, so the chain is a way down from the pad (h_19b2adb7 to reloaded_mp2_1, the
    walk off the plate after the warp from h_fdd63814) and a way up onto the pad, which warps
    whoever walks up the ramp's top to h_fdd63814, as the plate covers it; the plateau's other
    points are reached by that warp (h_fdd63814's pad to h_19b2adb7, then off the plate), and the
    route test's walks to start_point0 go by it, none up the ramp
    ([below](#the-teleporter-pads-858-reloadeds-own), "Verified").
  - **mp7's west floor** (#858), two of them in a chain from h_1dd6e52b (-54.5, 36.2, 35.9), the
    south part's northmost point: reloaded_mp7_1 (-52.4, 36.0, 41.9) and reloaded_mp7_2
    (-50.1, 36.0, 45.9). The west raised floor (y 36) is two pieces in the data, its south part (17
    points, z -9 to 36, with start_point5) and its north end (start_point1's, with the pad
    h_1d34e403), with no point on the floor between them: every link the patch tried across met the
    spikes h_e3ed1157 and h_078984f4 (objects of type h_1176fd74 at x -50 to -49, z 37 to 40), or the
    slide surfaces of 54-62 degrees east of them. The south part has no pad, so its bots had no
    route off it even with the pads. The route test's character (`BF_TEST_GOTO`, main's exe) walked
    from (-55, 36) toward (-50, 46) by (-52.4, 41.9) and stood at (-50.1, 45.9), on the floor west
    of the spikes (y 35.5), and from there onto the pad (from (-50, 46) to (-46.8, 50.1), and from
    (-40, 46) too); the two points are on that way. The patch links reloaded_mp7_2 to the north end
    (h_fda39a38, 3.6 m, and h_e507cadc, 10.9 m) and onto the pad and off it (h_f4d10882, 5.4 m), and
    reloaded_mp7_1 onto the pad and off it (10.0 m) and to h_19d4b7b6 (18.5 m), all in its second
    step's round.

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
    the walker up (`grace`: FUN_0012b950's probe, a floor within 0.8 x a character's radius round the
    place, no more than GRACE_DROP, 0.1 m, under the feet, as play.rs gives it to every character
    since #854, the ground loop's `here` and `floor`). The patch and the grid take the narrowest
    radius any type has, Flint's and Hawk's 0.3 m, so 0.24 m (`GRAPH_GRACE`, #870: a link the test
    passes holds for every bot; till #870 0.8 x BODY_RADIUS, 0.32 m); a bot's own tests of its way
    take its own type's (`Player::ledge_grace`). The arenas' ground has seams `floor_at` finds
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
    hold, #285) and, since #986, brings no wall within its radius (below). It must come within
    CORNER_RADIUS (0.6 m) of the far end on its floor; a step that makes no headway, a drop past
    LEDGE_PROBE_DROP, no floor, a step up into a wall or three times the steps the way takes refuse
    it. The walk's floors and the corridor's rays follow the straight
    line and miss what the body meets beside it: on mp2's ramp the route test's character, walking
    up links the rest of the test passed, was held by the steep slivers of its collision on the west
    side (BF_HELD_LOG: "held ... short ... by body 3 (object 44)", at (-18.9, 14.9) and
    (-19.5, 12.2)), slid along them down the slope to the west and stood there for good: 3 of 6 walks
    up to start_point0. With the body's walk the prune would leave out 10 more of the seven arenas'
    data links (3 on mp2, 1 on mp3, 2 on mp6, 3 on mp7, 1 on mp8) and keep every start point where
    it is (a diagnostic build's count); the prune is left as it was.
  - **No step up into a wall's reach** (#986, the link tests' alone, not the bots' own checks as
    they walk, `body_on`): no step up may bring a wall within the body's whole radius (BODY_RADIUS)
    nearer than it was before the step (`Arena::rises_into`). The movement lets a climbing body
    CLIMB_SLACK (5 cm) into a wall and takes the whole step back beyond that. The sweep at the feet
    it starts from met no wall there, only the raised body does (an overhang, or a face slanting
    down over a slope), so nothing slides it past. mp4's grid link from (12, -12) up the bank to
    (8, -8) passes under a blocker of object 54 whose face comes down over the bank: on the link's
    own line it comes at most 4.3 cm inside the body's radius (asked every 2 cm by a temporary
    diagnostic, not in the repository), and at most 1.1 cm at the test's own steps, so the test
    passed it before this rule; a walker some 5 cm off the line was held there for good, about
    (10.3, -10.3). Walking down, and a wall the body is already as near (one beside the way, or the
    tube a walk off start_point6 leaves, #919), don't count.
    What it costs: the rule refuses every step up of more than 1 mm that brings a wall more than
    0.1 mm nearer inside the radius, which is more than that link needed, so it also refuses ways
    the walk took before: 8 of the 14 grid links mp4 loses are refused at a step of 2 cm or less,
    and on mp7 the link h_1a191e74 - h_013d032f goes one way, though a walker took the way from
    h_1a191e74 without a hold (it now goes round by h_098c7f92, about 1 s longer). What it keeps
    clear is a link's own line at the test's steps, 0.2 m apart, so a walker more than the 5 cm of
    slack off that line can still be put back, as at (28.2, -34.8), 0.16 m off the link from
    (28, -36) to (28, -32), for three frames, on this build and on the one before. With the rule
    mp4's grid refuses 780 links of those it tests where it refused 765, and its patch 480 where it
    refused 426. The graphs of mp1, mp2, mp3, mp6 and mp8 are the same link for link.
* **mp8's doors** are open while it tests, and put back as they were after (`Doors`): the arena's
  ten anim-trigger doors open as it starts (FIRST_UPDATE, signal 13), two of them 1.6 m from
  start_point6 and start_point7, and four more open from the plate-detectors before them (signals
  50 and 42, through routers). With them shut, six of mp8's start points stayed off. mp1-mp7 have no
  doors.

What it does (`BF_DEATHMATCH=1 BF_MAP=<map> BF_ROUTE_LOG=2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1
BF_MUTE=1 BF_BACKGROUND=1`: without BF_CAPTURE the run never ends; the pieces are the both-ways
count, the big one the strong one):

The prune (the data's links one way each, between the points that take part, and its pieces; the
one-way links of Reloaded's own walk points, mp2's eight and mp7's four, which it passes, aren't
counted; since #858 the data's links between two teleporter pads' points, mp1's, mp2's and mp6's
four and four of mp3's, are taken out before it and come back after the patch as the pads' warps
([below](#the-teleporter-pads-858-reloadeds-own)), where before #858 the prune left them out as a
drop, a step or no floor on the way; and mp1's link between h_0bc46bd5 and h_02c35b43, 10.0 m
across the plate of the pad h_0b18c4c8, is left out both ways since, a teleporter pad's plate on
the way):

| Map | The data's links (pieces) | Left out | Why |
|---|---|---|---|
| mp1 | 808 (7: 227, 2, 2, 1, 1, 1, 1) | 32 | 16 the corridor, 8 a drop, 4 no floor on the way, 2 a teleporter pad's plate on the way, 1 a step, 1 the corner rule |
| mp2 | 347 (16: 115, then 15 single points) | 49 | 39 the corridor, 4 an end in the air, 3 the walk's end, 2 a step, 1 a drop |
| mp3 | 602 (21: 167, 4, 3, 2, 2, ...) | 46 | 29 the corridor, 8 no floor on the way, 4 a drop, 4 an end in the air, 1 a step |
| mp4 | 6 (22) | 4 | 4 an end in the air (the direction points h_10b59d21 and h_fdd63814, 42.8 and 13.3 m over their floors; its two cover points' link is kept, #851) |
| mp6 | 1013 (2: 208, 2) | 25 | 12 the corridor, 4 no floor on the way, 2 a drop, 2 a liquid that burns, 2 a slide surface, 2 the walk's end, 1 a step |
| mp7 | 1014 (24: 119, 34, 25, 21, 16, 4, ...) | 98 | 88 the corridor, 6 a slide surface, 2 a drop, 2 the walk's end |
| mp8 | 3998 (29: 510, 21, 20, 3, 2, ...) | 898 | 752 an end in the air (its two grids over the pits), 63 the corridor, 34 the walk's end, 33 a step, 14 no floor under an end, 2 a slide surface |

The patch, on what the prune leaves (mp2's and mp7's pieces with their own walk points, mp2's
plateau's 38; mp4's with its walk grid, #851; the pieces and the big one after counted with the
teleporter pads put in after the patch, since #858, one entry more for each pad, whose warps join
the pieces their pads stand on: [below](#the-teleporter-pads-858-reloadeds-own); the time is the
prune's and the patch's together, once as the map starts, on this machine under the load of other
builds, and mp4's its grid's too):

| Map | Pieces then | Big one | Links added: both ways, one way; piece to piece (rounds) | Refused | Pieces after | Big one after | Start points in it | Time |
|---|---|---|---|---|---|---|---|---|
| mp1 | 11 (146, 64, 15, 2, 2, 1, ...) | 146 | 17, 1; 0 (6) | 1859 | 3 (237, 1, 1) | 237 | 16 of 16 | 202 ms |
| mp2 | 24 (44, 38, 31, then 21 single points) | 38 | 60, 27; 0 (6) | 584 | 5 (134, 1, 1, 1, 1) | 134 | 15 of 15 | 68 ms |
| mp3 | 27 (163, 4, 2, 2, 1, ...) | 163 | 50, 5; 2 (3) | 1263 | 7 (190, 4, 3, 2, 1, 1, 1) | 190 | 16 of 16 | 116 ms |
| mp4 | 25 (1077, the walk grid; 2; then 23 single points) | 1077 | 127, 4; 0 (2) | 480 | 3 (1100, 1, 1) | 1100 | 16 of 16, and 5 of 5 cover points | 363-423 ms (the grid's 288-340) |
| mp6 | 5 (206, 1, 1, 1, 1) | 206 | 5, 0; 0 (2) | 94 | 2 (213, 1) | 213 | 16 of 16 | 113 ms |
| mp7 | 28 (119, 34, 24, 19, 17, 4, ...) | 119 | 97, 7; 43 (4) | 1203 | 4 (242, 1, 1, 1) | 242 | 16 of 16 | 264 ms |
| mp8 | 88 (424, 30, 20, 20, 2, ...) | 424 | 89, 0; 0 (5) | 8950 | 63 (497, 30, 1, ...) | 497 | 16 of 16 | 846 ms |

Before #858 (main's exe 6cf0e02e, run the same way): the patch the same, link for link, on mp1, mp2,
mp6 and mp8, and on mp3 but for start_point3 - h_085caf76 (16.6 m both ways, a link of its first
round across the plate of the pad h_ecefa4f9, refused since: 51 and 5 links added then, 1261
refused); mp7's without its own two walk points (15 points in the west floor's south part then, 93
and 6 links added, 38 piece to piece, 1188 refused). With no pads in the graph the big ones after
were 233, 130, 182, 209, 165 and 493: without the pads' entries, and on mp7 without its three
raised floors too (12 of its 16 start points in it, the others in pieces of 25, 21, 17 and 6).
Each arena's start points but mp7's four were in its big component then as now. Its times: 207,
86, 146, 77, 232 and 2054 ms.

What it leaves off (its "left off" lines, with the nearest link into the big component the first
step tried):
* **mp7's three**: h_f5015ea8 (-0.2, 35.7, 50.9), by a slide surface of 37 degrees, and two of the
  top platform's points behind its objects (h_0d9ba171, the object h_19710560; h_1d9d3505,
  h_107635f6), whose nearest links tried end 13 m over the ground. The rest of its three raised
  floors, 71 points with four start points and Reloaded's own two, is left off by the patch too,
  and in the big component since #858 by their pads ([below](#the-teleporter-pads-858-reloadeds-own);
  the log counts them, "left off by the patch but in the big component by the teleporter pads'
  warps", and lists only the others): no way on foot joins them to the ground. The
  ways down from the west and east floors cross slide surfaces of 36-63 degrees or gaps with no
  floor; the top platform stands 13 m over the ground (its points' walks end 12.8-13.7 m over the
  far end's floor). The west floor meets the ground by a slope of some 54 degrees at x -43..-38,
  z -1.5..1.0, and the links tried down it meet slide surfaces of 56-57 degrees at (-43.9, 0.0) and
  (-41.4, -3.7); the east floor's one way up on foot has slide surfaces of 46-61 degrees, which slid
  the route test's character back down before the slide test. The second step joins them by floor
  (43 links) into the east floor's 25 points, the top platform's 21 and the west floor's 25, whose
  two parts Reloaded's own two points join; before #858, with no own points there, into pieces of
  25, 21, 17 and 6 (the west floor's south part and its north end), off the big component.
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

Every arena's start points are in its big component since #858 (before it mp7's four were off it,
each in a piece of its floor's points: the log's "off it"); the data links no start point on mp2,
mp3 and mp7, and the patch links them in, mp7's four on its raised floors to the floors round
them, which the pads join. bf_level's `BF_ROUTE` reads the data's graph unpatched (the test, the
own points, mp4's walk grid and the patch are bf_play's).

### Not done

* **mp7's four start points on its raised floors** (done in #858). Before #858 they couldn't join
  the big component (12 of its 16 were in it): the ground doesn't let a character walk between the
  raised floors and the rest of the map, only the teleporter pads do, and the pads didn't warp a
  deathmatch character. The second step joined each to the floor round it; the nearest link into
  the big component the first step tried, and why it refused it, which still holds on foot:
  - start_point1 (-38.1, 36.6, 52.0), the west floor's north end, then in a piece of 6: to
    start_point7 (-24.1, 29.8, 46.9), 16.4 m, a slide surface of 62 degrees on the way at
    (-33.9, 50.4);
  - start_point5 (-42.5, 36.5, 8.5), the west floor's south part, then in a piece of 17: to
    h_e128d4a0 (-33.2, 29.5, 6.9), 11.7 m, no floor on the way at (-36.1, 7.4), the floor's edge;
  - start_point2 (36.7, 36.5, 29.9), the east floor, then in a piece of 25: to h_12e586b4
    (23.8, 29.2, 18.9), 18.5 m, a slide surface of 36 degrees on the way at (28.7, 23.1);
  - start_point15 (-5.6, 42.7, 12.8), the top platform, then in a piece of 21: to h_ffcdf3af
    (-8.9, 29.1, 11.3), 14.1 m, the walk ends 13.0 m over the far end's floor (the platform stands
    13 m over the ground).
  The west floor's two pieces didn't join each other either: the links tried between its north end
  and the rest meet objects (h_fcca17e4, h_e3ed1157, h_078984f4), slide surfaces of 54-62 degrees
  or a drop of 4.9 m. Since #858 the pads join the three floors to the ground
  ([below](#the-teleporter-pads-858-reloadeds-own)) and two own points the west floor's two pieces
  (above).
* **Reloaded's own walk points are placed by hand**, from the floor grid, not found by a search of
  the ground: an arena whose data leaves out a way on foot needs its own entry in `OWN_POINTS`. mp2
  and mp7 are the ones that needed one (mp2's ramp; mp7's west floor, since #858, whose south part
  had no way to its pad). The one search of the ground, #851's walk grid (below), runs only where
  the data has no walk graph at all (mp4): over an arena that has one, its points would stand
  beside the data's.
* **Routes over the pads** (done in #858: [below](#the-teleporter-pads-858-reloadeds-own)). Every
  arena direction point (h_0cec69df, where a pad's warp lands) stands in its pad's plate-detector
  box or within 0.12 m of it (mp6's h_0bbccc9b 0.01 m and h_10b59d21 0.12 m out of theirs), so a
  body on one is in the plate (play_triggers.rs `inside` grows the box by the body's radius).
  Before #858 the patch added 21 links to or from them, the data's links to them that the prune kept
  took routes over them too, and the pads didn't warp a deathmatch character, so a walk crossed them
  as plain ground. Since, every way onto one goes to its entry, which the walk leaves by the warp.
  mp2's chain still isn't anchored on a plain point: the plate's box covers the plateau's floor at
  the ramp's top (x -20.7 to -16.7, z -0.9 to 3.0), the nearest plain point there, h_e68b1dce
  (-16.2, 42.7, -3.7), lies beyond it from the ramp (the straight walk to it from reloaded_mp2_1
  crosses the box, which the patch refuses since #858), and a way round it on foot keeps to the
  plateau's edges: on the east, 1.0-1.4 m of floor between the box and a drop of 2.2-4.7 m (z 0.3
  to 2.8), where a body 0.8 m across has 0.1-0.3 m to spare on either side; on the west, past cells
  where `floor_at` finds nothing (x -20.1 to -19.6 at z 3.3, x -20.6 at z -1.2 to -0.2). So a walk
  up the ramp ends on the plateau pad, which warps it to h_fdd63814, and the plateau is reached by
  h_fdd63814's pad alone. A chain round the plate would take more own points on one of those edges,
  not a cheap change (the floor grid every 0.5 m, and the box as play_triggers.rs tests it). Since #944
  a deathmatch bot has the west way, by two points past the plate's corners
  ([below](#the-teleporter-pads-858-reloadeds-own), "Round a plate"): the cells with no floor are a crack
  0.1 to 0.2 m wide, over which its ledge grace holds it up. The patch's own test still refuses it.
* **The route hook's falls**, not the graph's: BF_TEST_ROUTE drives the controlled character, which
  has no drop stop (play.rs gives `ledge_ahead`'s stop only to a character the AI steers), and the
  walk's look-ahead skip (FUN_00026d80) looks for walls only, so a skip could cut a corner over an
  edge the links go round. Till #920 mp1's walk from start_point0 to start_point3 skipped h_f6b2e2b9
  at h_ea14e0c0 and walked off the walkway at y 26.2 at (5.6, 18.6), 5.7 m down (verified.md), though
  each link of its route passes the test. Since #920 the hook walks an arena with the bots' tests
  (play_routes.rs `bot_step`): #915's refuses that skip, and the walk gets there in 15.8 s. The first
  version's other falls (mp1's 5 and 7, mp3's 1, 5 and 6) were on routes over data links the prune
  leaves out, which now go round: mp1's h_1de51485 - h_e08025c4 (a drop of 7.1 m at (8.4, -9.0), where
  the walkway bends round h_f130fd9b) and mp3's h_e2b7bb9f - h_ebfd554f (7.1 and 9.4 m).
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
  (-19.5, 19.8) to (-20.3, 18.1). Since #858 no route to the plateau goes up the ramp (its top is
  the plateau pad's plate, which warps a walker away, above), so the route test's walks to
  start_point0 go by h_fdd63814's pad and none meets it; it is still on the ramp's way up and down.
  The first version of #858, which put the pads in before the patch, had the patch link
  start_point3 to reloaded_mp2_3 (11.3 m), and four walks up to start_point0 (from start_point1, 3,
  5 and 6) were held on that link at the foot by the object h_1653f7df, at (-20.64, 17.14), for the
  run (BF_HELD_LOG).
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

## A squad deathmatch's bot links (#936, Reloaded's own, temporary until #856)

A squad deathmatch's maps keep the data's graph, which the player's squad walks, but their hunting bots
(the other squads, [brain/bots.md](../brain/bots.md#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856))
keep off some of its links: as a map starts (play_nav.rs `start`, `refuse_unwalkable`, on the maps
play_throw.rs `squad_deathmatch_map` names) the arenas' test of the data's links (`walkable`, on the level's
collision, the doors open) marks those a character can't walk (`Graph::refuse`, `Graph::bot_refused`), and a
bot's search leaves them out (play_routes.rs `search`, `Graph::for_bot`). Where no way goes round them, the
search takes them as the data has them, so no bot is cut off by it. The test marks 65 links on sdm_e34 to 410
on sdm_e40 and takes 0.2-0.6 s once as the map starts (BF_ROUTE_LOG lists them). Before it, a hunting bot was held at the
ledges, drops and slides the campaign's AI walks its own way (sdm_e01: 63 stucks in 20 bot-minutes and 8
put on by #869's rule; sdm_m07: 6 falls of 10 m).

## The teleporter pads (#858, Reloaded's own)

The game's pads: a plate-detector (h_115c7b01 true: any character) whose ENTER_DETECTOR goes
through a subject relay that binds whoever stepped on it (H_RELAY, 0x201310; h_f49c30af false: the
binding undone after) to a warp-trigger, whose OPERATE (FUN_00200480) warps the relay's subject to
its world-point, a direction point (h_0cec69df) on the pair's pad. The pad's relay or a router also
sends ENTER_DETECTOR to the pair's plate, which disables it till whoever stands there leaves, so
no one is warped back ([subject-relays.md](../triggers/subject-relays.md), "The teleporter pads").
Since #858 the warp finds a deathmatch character too (play_triggers.rs `warp_unit`, by
`actor_name`): it looked for a trigger name, which only the campaign's characters have, and every
deathmatch pad logged "isn't in the world to warp". The controlled character's camera is cut to
the new place with its wall test, Reloaded's own (#858's review; [camera.md](../camera.md), "A
warp's cut"): the plain cut showed the rock behind 5 of the 30 destinations for a frame.

The data has no kind of link for a pad. The arenas' pads stand two to a pair, each on a direction
point; mp1's, mp2's and mp6's pairs and two of mp3's four link their two points both ways (54.9 to
101.7 m: a plain link no one can walk, which the prune left out before #858 as a drop, a step or no
floor on the way), and mp3's other two pairs, mp7's three and mp8's two don't link them. The game's
AI never walks an arena, so how a route takes a pad is Reloaded's own:

* **The pads** (play_nav.rs `pad_plates`, on the arenas, before the prune): each plate-detector with
  a box and a transform that sends to a subject relay without h_f49c30af, which sends to a
  warp-trigger answering ENTER_DETECTOR with OPERATE and naming a world-point. Its point
  (`pad_point`) is the level's point in the box (grown by a body's radius, as play_triggers.rs
  `inside` grows it) nearest its middle: on every arena one direction point a plate, 0.5-1.9 m over
  its floor.
* **Two nodes for a pad's point** (nav.rs `Pad`, `Graph::add_pads`, after the patch). The point is
  where the pair's warp lands, on a plate disabled by then: a character reaches it by that warp
  alone, and its links out are the walks off the plate. The pad's entry is a node of Reloaded's
  own at the same place, named `reloaded_<map>_pad_<n>` (a copy of the point's node: its kind,
  flags, radius and state), and every link into the point (the data's, Reloaded's own walk points'
  and the patch's) goes to the entry instead, as walking to that place is walking onto the plate;
  the entry's one link is the warp's, to the pair's point. Where the data links the two points,
  the entry's link takes the place of the point's link out (whoever stands there isn't warped
  back: no walk); elsewhere the link is Reloaded's own. The search prices it as any link, by its
  length (FUN_00059000's cost), so a route takes a pad where the walk round is longer: mp1's route
  from start_point1 to start_point4 takes the pad 7 m off (3 entries), where main's walks round by
  the walkway (28 entries); mp7's raised floors have no other way.
* **After the prune and the patch** (play_nav.rs `patch_arena`): the data's links between a pair's
  points are taken out before the prune, and the pads go in once the patch is done, so the patch
  joins the pieces on foot as before #858 (link for link on mp1, mp2, mp6 and mp8, above) and the
  warps join what it leaves off (on mp7 its three raised floors, 71 points; on the other arenas
  only the entries). The first version put the pads in first: the patch's big component then took
  in what the warps joined, and its rounds made other links, among them mp2's start_point3 to
  reloaded_mp2_3, on which four of the route test's walks up were held for good (the patch's "Not
  done", "A crack at mp2's ramp foot").
* **The prune and the patch** refuse a link whose straight line crosses a pad's plate other than
  those its ends stand on (play_nav.rs `crossed_plate` with nav.rs `Plate::crosses`, a look every
  PLATE_STEP, 0.2 m, the box grown by a body's radius): a walk along it would be warped off it. The prune leaves out
  mp1's h_0bc46bd5 - h_02c35b43 both ways (10.0 m across h_0b18c4c8's plate); the patch refuses 6
  ways for it on mp1, 8 on mp2, 2 on mp3, 2 on mp7 and 204 on mp8 (BF_ROUTE_LOG=2: "a teleporter
  pad's plate on the way"), of which only mp3's start_point3 - h_085caf76 (16.6 m across
  h_ecefa4f9's plate) is a link the patch made before #858; mp7's two are the two ways between
  h_19d4b7b6 and Reloaded's own reloaded_mp7_2.
* **The walk's own lines** keep off the plates too (#858's review, nav.rs `Graph::crosses_plate`):
  the links don't cross a plate, but a walk cuts between them, and three of its rules draw a line
  from the character. The plan's first-entry drop (FUN_00041320) keeps the first point when the
  line to the second passes over a plate, the look-ahead skip doesn't skip when the line to the
  point after does, and the corner rule holds the character to 0.6 m of the point when the line to
  the next one does. A plate that holds either end doesn't count: the walks onto a pad and off it.
  Nor does the plate of a pad the route takes next, its entry one of the two after the line's end
  (`next_two`): its warp is the route's own, taken early, and the walk takes it as its pad's warp
  ("The walk", below).
* **Round a plate** (#944, nav.rs `Graph::round_pads`, after `add_pads`). The data's points beside a pad
  are linked by the pad's own point, in the middle of its plate, and each link into that point is one into
  the pad's entry since #858. So two points that only it joined were left with the way down the pad and back up
  by its pair: mp2's plateau, whose two ends reloaded_mp2_1 and h_e68b1dce are 8 m apart, had 146.6 m
  between them (`BF_BOTS_SEED=1`'s Molotov Mutant at 109.00 s, after a target 14.9 m off), and its bots took the pad
  down and its pair back up time after time. So for each pad, each point with a link onto it and each its
  point has a link off to, where the way between the two on foot is missing or over ROUND_OVER (2) times
  the one by the pad's point: the shortest way past the plate that the patch's test passes, straight or by one
  to three of its box's corners PLATE_ROUND (0.6 m) further out (`Plate::ways_round`), gets links, one way at a time.
  The corners it goes by are points of Reloaded's own, `reloaded_<map>_round_<n>`, with the no-skip bit. As a walk sets out for one or
  goes on from one its feelers go off for 1.5 s (play_routes.rs `step`), as at the turns of the wait below: they meet the pillars of
  the pad's arch and turn a bot away from it, on the plateau over the edge beside. The floor under these ways is a
  deathmatch bot's (play_nav.rs `Floor::Bot`), whose ledge grace holds it up over a crack: the plateau's one way round, on
  the west, goes over one between its two corners. A bot's own tests of its way to such a corner go along that floor too (play_routes.rs
  `floor_to`), and to any other point along the links', as before. BF_ROUTE_LOG's lines: "past <pad>: a -> b: no way on foot; round its plate: 13.4 m by ...".
  Three pads have such pairs: mp2's plateau pad (no way on foot, now 13.4 m by two corners, both ways), mp1's
  first (start_point1 and h_0bc46bd5, 71.5 m, now 9.7 by one corner, both ways) and mp3's seventh (start_point10 to
  h_06f4cc23, 65.9 m, now 19.0, and on to h_14faad0f, 64.5 m, now 17.1, by one corner). The other pads' neighbours
  have short ways on foot already, and nothing else in the arenas' graphs changes but mp7's third own point (below).
* **A bot's straight ways** (#944, Reloaded's own). The rules above keep a route's lines off the plates. A
  bot also walks where no route has been planned: from where a turn, a fight or a push has left it to its route's next point
  or first one, a hunt's last leg straight at whoever it's after, a side step. Two rules keep it off a plate its route doesn't take
  next (`Walker::takes`: the pad's entry the walk's current one or one of the two after it):
  * where the plate is on its line, or within PAD_CLEAR (0.1 m) beside it (`Plate::between`), its walk goes by the first corner of the
    shortest way round it that its body can walk, its feelers off (play_routes.rs `round_plate`, `Graph::round_plate`, asked by
    play_goals.rs `walk`, by which every goal moves). Each corner has to be a place its body can stand at (play_nav.rs `body_by`): some are
    in a pillar of the pad's arch;
  * and the plate is an edge to it (`plate_ahead`, `Plate::enters`, in play.rs's ground loop): the move that would take it
    on, whatever made it, is undone as at a drop, but for the part along the plate's side, and one held there plans its route again as at
    any edge ([ledge-stop.md](ledge-stop.md)). One that is on a plate walks on it and off it as it likes.

  GOAL_REPOSITION_LOS_TO_TGT doesn't step aside onto a pad's entry either (play_goals.rs `reposition_start`).
* **A bot behind a pad** (#944, play_routes.rs). Many pads stand in an arch against the rock, and from behind one a bot can have no way round its
  plate: behind three of mp6's four ((-45.4, -48.4), (17.7, -25.2) and (-40.4, 42.8)) is a nook with no way out but over it. With the
  two rules above alone such a bot ran at the plate's side or the arch, sent at it again by each new goal, till #869's rule put it on. So:
  * **No point over a plate is one to walk to** (`over_plate`, `Graph::plate_between`), though the ground's tests pass the plate as plain
    floor: not as the point its route is planned from where it can't walk to its own (`walkable_point`, `unreachable_own`), nor as one
    its route catches up to (`catch_up`).
  * **A way that a plate bars**, with no way round it that its body can walk (`barred`), isn't set out on. The route is planned from a point on
    the bot's own side instead (`plan_afoot`, asked by `plan_within` and, for a link walk, by `start`). Where there is none it goes **by the
    pad**: the route starts at the pad's entry (`way_by_pad`), and the plate warps it, as it does a player who steps back on it from there. A
    fight's approach, whose route has a budget, has none where only the way over the plate is within it.
  * **Held SPOT_OUT (0.5 s) in all at one spot** within PLATE_NEAR (2.5 m) of a plate, by whatever and over any change of goal
    (`Hold::count`), its route is planned again from there with its body asked for on the way: where a wall, mostly the arch's pillar,
    keeps it from its own point and it has no other, it goes by the pad too. So it is each half second that it's held there after
    (`leave_plate`), but not while it is getting away by its new way (`setting_off`): while its body gets on, or its
    move is still turning to that, for 0.9 s (PLATE_TURN, a half turn) at the most. Before #1057 the second time sent it by the pad whatever
    else there was, and one held at the plate's corner in front of it went out and back for someone a few metres off. (Away from a plate
    it's the same look: [brain/bots.md](../brain/bots.md#held-at-one-spot-by-anything-1057).)
  * Either way only where its body **gets onto the plate** as the walk steers it at the middle (`gets_onto`, play_nav.rs `body_onto`). It needn't get to the
    middle: on the 0.35 m of floor between the plate and the north wall inside the arch of mp8's pad at (-51.4, -25.8) that wall keeps it from there, but it is on the
    plate's corner first.
  * The way **by the pad comes back by its pair**: what it wanted is mostly on the side it left, so it warps out and then back, and stands in
    front of the plate.
* **Out at the front** (#1057, play_routes.rs `warped`, called by play_triggers.rs `warp`). In the game a warp to a direction-point turns
  the character's view to the point's (FUN_001159c0, by FUN_00115940: the view frame char+0x5bc) and leaves the commanded move
  char+0x5e8, which is kept in the view's axes: who runs straight onto a plate runs on straight out from the other. Reloaded keeps the
  move in the world, so a bot went on the way it had run onto the first plate and turned from that at 200 degrees a second: off the side
  or the back of the second, into its arch or up the rock beside it. Now a deathmatch bot's move goes straight along the facing after a
  warp. (However it was to the view before, so one that stepped aside comes out at the front too: that is Reloaded's own.) Its speed is
  gone, whether the other end has an orientation or not, as the game's is (FUN_00115830, which both of its place calls run), and so is what
  was counted of a hold where it was before. The player's move is the stick's, in
  the view's axes already. The other characters that the AI steers, a mission's and the player's own squad, keep theirs in the world still ("Not done").
  "A bot" is whoever `routes::bot` says: a deathmatch's, and with #936 also those of a squad deathmatch's other squads.
* **A pair gone through twice is left out** (#1057, Reloaded's own; play_routes.rs `went_through`, `find_way`). Once one pair of pads has
  carried a bot twice within PAIR_AGAIN (30 s), back or the same way again, its plans leave both their entries out for PAIR_SHUT (30 s):
  it goes for what it wants on foot, or for something else. mp2's Edward Kingman (seed 106, 108.9 to 121.5 s) went through one four times,
  about 4 s apart and without a shot, as BOT_CLOSE_IN took the nearest of those after him anew at each landing. Three exceptions, where the
  pads are the only way. A bot that can walk to no point still goes by the pad behind it (above). One on a floor that the pair alone joins
  to the rest of the level still leaves it at once, whatever it goes for: along the links without the pair it would get to less than half of the
  graph's points. mp7's three raised floors are such. And a search without a budget that finds no other way, as up to such a floor, has the pair again
  once it has been left out for PAD_SHUT (10 s).
  `BF_ROUTE_LOG=1` says "through the teleporter pads at ... and ... twice within 30 s: its plans leave them out for 30 s (#1057)".
* **A character's own point** is never a pad's point or entry (`Graph::pad_node`): whoever stands on
  a pad takes a point beside it ([own-point.md](own-point.md)).
* **The walk** takes an entry as reached once the warp has put the character within PAD_ARRIVE
  (3 m) of the next entry, the pad's point it lands on, with no corner rule at an entry and no
  look-ahead skip over one ([walking-a-route.md](walking-a-route.md)). A pad's entry the walk
  hasn't come to yet, the next entry or the one after (FUN_00041ff0's catch-up window), is taken
  the same way first (#858's review, nav.rs `Step::ahead`, Reloaded's own): a plate the walk
  isn't yet on its way onto can warp the character while the route takes it a step or two on,
  and the walk then goes on from the pair's point, not back toward an entry on the far side
  (stage C below, where the catch-up had moved the walk to the point before the pad's entry with
  the character still on the plate). The own point's upkeep then moves the point on (in the
  warp's own frame in the runs below). Over 20 m from the old one, FUN_0014f7a0 takes the nearest
  valid point (mp1's route test, 63.4 m: "own point h_eb007da0 ... by the nearest valid point" at
  2.07 s). Within 20 m the near walk and the deeper searches go on from the old point, through the
  pad's entry and its warp's link, which they walk but don't take (mp7's middle pair, 13.3 m: the
  route test to start_point15, "own point h_1ba9660c (-6.1, 42.0, 2.6) by the 10-link search" at
  8.20 s, a point on the top platform).
* **The wait at an entry** (#858's review, nav.rs `PadWait`, Reloaded's own): the walk stands on the
  plate till the warp takes it, and a plate that doesn't would hold it there for good. A plate the
  pair's warp turned off stays off till one it counted in leaves, and a character it counted in
  while it was off gets no ENTER_DETECTOR once it's on again (play_triggers.rs `occupancy`,
  FUN_001f8db0: its inside time stays at -1). Nothing else moves the walk: a new plan starts at the
  entry again (the own point before it dropped, the corridor to the entry clear); the stuck rule
  counts standing still at the target as progress for a character not asked to move
  (play_routes.rs `progress`), and for one that is, its detour and re-route plan the same way. So
  after PAD_WAIT (1 s) on the plate without the warp, the walk steps off. It goes toward the
  entry before, else the nearest of the pad's point's links out (neither a pad's node nor within
  PAD_CLEAR, 0.1 m, of the box), to PAD_STEP_OUT (0.5 m) past the box on that way (#944; before, to the point itself, 5 to 8 m off,
  so it turned back at a run 3 m out). A walk that comes to the entry with its character on the plate already, as when the pair's warp has
  just put it there and its way goes back, steps off after PAD_HERE (0.25 s; #944, `PadWait::here`): a plate that was on would have
  warped it as it came. After PAD_OFF (0.3 s, over the detectors' 0.2 s out) off the
  plate, by more than PAD_CLEAR, it goes back on, and a plate that's on warps it 0.1 s in. Its
  stepping off takes it off the plate's list, and a plate that's off turns itself on as it leaves
  (h_e25d95e3), so the second time on the plate warps it even when the one the warp put there
  still stands on it. While it's off, the stuck rule's target is the place it steps off to, and its
  best distance starts again at each turn. Each step counts at most PAD_STEP_MOST (0.25 s), so a
  walk its caller didn't step for a while doesn't count the gap. A goal's new plan that starts at
  the same entry takes the wait over (`Walker::pad_kept` and `keep_pad`, in play_routes.rs
  `plan_within` and `start`, as they keep the corner point), so a hunt or a fight that plans again
  more often than PAD_WAIT still steps off. Since #944 it has limits: one that isn't off the plate in PAD_STEP_TIME
  (2 s) tries the next of those points, and PAD_GIVE_UP (8 s) after it first stood on the plate the walk gives the pad up.
  A deathmatch bot's plans then leave that pad out for PAD_SHUT (10 s; play_routes.rs `search`), its route's first, planned again at once.
  And at each turn of the wait its feelers go off for 1.5 s, as the game's do at a shut door (brain+0x924,
  FUN_00026820): they met the pillars of the pad's arch 1.0 to 1.9 m ahead and turned it round them.
* **mp7's west floor**: its south part (start_point5's) has no pad, and Reloaded's own two walk
  points join it to its north end's (above). A third (#944), reloaded_mp7_3 at (-48.2, 40.2), linked to h_f4a4aaae, is by the
  pocket between its rock spikes at (-49.3, 40.9), whose one way out is east: the points nearest the pocket are behind
  the spike h_078984f4 (level object 135), and whoever got in pushed at that.
* **BF_ROUTE_LOG** lists them ("route pads": each plate, its point, its entry, where it warps to, how
  far and whether the data has the link, and the links onto it and off it) and counts the points
  the patch leaves off that the warps join ("left off by the patch but in the big component by the
  teleporter pads' warps"); the route test's "reached" line says "by its warp" for an entry, and
  "by its warp before the walk came to it, from ..." for one the walk hadn't come to. The
  wait's turns have lines of their own, for the route test and the AI's walks: "no warp in 1 s on
  the pad at ...: steps off toward (x, z)" (since #944 with the time it waited: 0.25 s where the walk began on the plate, 2 s where
  it didn't get off toward the last place) and "off the pad 0.3 s: back onto ...", and since #944 "no
  warp in 8 s at the pad at ...: gives it up". A plate whose
  chain warps but that `pad_plates` leaves out has a line with why: off at the start, or a filter
  that doesn't let every character in (`lets_everyone_in`, as play_triggers.rs `passes` reads it).
  No arena's plate is either.

| Map | Pads (pairs) | The pairs' links | The big component, before #858 and since (the entries counted) | Start points in it, since |
|---|---|---|---|---|
| mp1 | 4 (2) | the data's, 63.4 and 54.9 m | 233, 237 | 16 of 16 |
| mp2 | 4 (2) | the data's, 59.5 and 79.3 m | 130, 134 | 15 of 15 |
| mp3 | 8 (4) | the data's for two, 101.7 and 100.6 m; Reloaded's own for two, 59.1 m each | 182, 190 | 16 of 16 |
| mp4 | none | | | |
| mp6 | 4 (2) | the data's, 78.0 and 89.4 m | 209, 213 | 16 of 16 |
| mp7 | 6 (3) | Reloaded's own: the ground's middle (-6.1, -6.2) and the top platform over it, 13.3 m; the ground's south-west (-40.8, -43.5) and the east floor (47.7, 26.3), 112.9 m; the ground's south-east (41.8, -41.9) and the west floor's north end (-46.8, 50.2), 128.0 m | 165, 242 | 16 of 16 (12 before) |
| mp8 | 4 (2) | Reloaded's own, 76.3 and 75.9 m | 493, 497 | 16 of 16 |

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, against main's
exe 6cf0e02e; with main 546043a4 merged in, the routes, mp2's walks, the mp7 and mp2 bots, m04_a and
the schedules again, against main's exe 607c7309):

```sh
# the player over mp7's middle pad, onto the top platform (75 frames); and over mp1's h_0b18c4c8
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEST_GOTO=-6.0,-11.9,-6.07,4.0 BF_TRIGGER_LOG=1 BF_CAMERA_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=75 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_TEST_GOTO=4.8,24.5,-9.0,24.5,21.5 BF_TRIGGER_LOG=1 BF_CAMERA_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=75 cargo run --bin bf_play
# and onto one pad each on the other arenas (60 frames): mp2 BF_TEST_GOTO=0.9,50.0,-0.9,57.5,48,
# mp3 -44.0,6.7,-45.1,10.9,42.4, mp6 21.6,-27.2,17.7,-25.2,31.9, mp8 42.2,28.0,42.5,25.6,19.6
BF_MAP=mp3 BF_DEATHMATCH=1 BF_TEST_GOTO=-44.0,6.7,-45.1,10.9,42.4 BF_TRIGGER_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=60 cargo run --bin bf_play
# routes over the data's pad links: mp1 start_point1 to start_point4, mp2 start_point11 to start_point0
BF_MAP=mp1 BF_DEATHMATCH=1 BF_TEST_GOTO=4.8,24.5,4.8,24.5,21.5 BF_TEST_ROUTE=h_091cc859 BF_ROUTE_LOG=1 \
  BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=240 cargo run --bin bf_play
BF_MAP=mp2 BF_DEATHMATCH=1 BF_TEST_GOTO=0.9,50.0,0.9,50.0,48 BF_TEST_ROUTE=h_f6710c40 BF_ROUTE_LOG=1 \
  BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 cargo run --bin bf_play
# mp2's walks to start_point0 from start_point1, 2, 3, 5, 6 and 7 (each at its place: -76.3,46.9 at 37.1;
# 22.0,45.2 at 49.5; -25.0,21.9 at 37.5; -50.4,48.7 at 31.9; -0.2,47.2 at 39.9; 0.2,1.7 at 58.3), here 3's
BF_MAP=mp2 BF_DEATHMATCH=1 BF_TEST_GOTO=-25.0,21.9,-25.0,21.9,37.5 BF_TEST_ROUTE=h_f6710c40 BF_ROUTE_LOG=1 \
  BF_HELD_LOG=1 BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=900 cargo run --bin bf_play
# mp7's routes from start_point0 to the raised floors' start points 1, 2, 5 and 15
# (h_ff763cd6, h_e47f6d6c, h_001bf8cf, h_03fe2a73), here 5's
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEST_GOTO=-33.4,-36.7,-33.4,-36.7,30.5 BF_TEST_ROUTE=h_001bf8cf BF_ROUTE_LOG=1 \
  BF_HELD_LOG=1 BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=900 cargo run --bin bf_play
# seven bots, 3 minutes, on mp7 (and on mp1, mp2, mp3 and mp6, the maps with the data's pad links)
BF_MAP=mp7 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_TRIGGER_LOG=1 \
  BF_ROUTE_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=2700 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# a campaign pad, m04_a's (150 frames, each against main's, and the state lines)
BF_MAP=m04_a BF_TEST_GOTO=-188.3,55.39,-195.0,55.39,27.5 BF_TRIGGER_LOG=1 BF_STATE_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 cargo run --bin bf_play
# the wait at a pad's entry (#858's review), on mp7's top pad, its plate off: A2, the player warped
# up, his route test down from where he landed; E, Brutus put on the middle pad at 2.8 s, warped up
# as his hunt plans its way down; C, the player on the top plate and Brutus's hunt through it
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEST_GOTO=-6.1,-6.2,-6.1,-6.2,30 BF_TEST_ROUTE=-33.4,-36.7,4 BF_TEST_WALK=1 \
  BF_ROUTE_LOG=1 BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 BF_CAPTURE_EVERY=3 cargo run --bin bf_play
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEAM=blue "BF_BOTS=brutus:red" BF_TEST_GOTO=-33.4,-36.7,-33.4,-36.7,30.5 \
  "BF_TEST_WARP=2.8,bot1,-6.1,-6.2,0,30" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 \
  BF_ROUTE_LOG=2 BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 BF_CAPTURE_EVERY=300 cargo run --bin bf_play
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEAM=red "BF_BOTS=brutus:red;hunter lord:green" \
  BF_TEST_GOTO=-6.1,-6.2,-6.1,-6.2,30 "BF_TEST_WARP=0.3,me,-5.75,-6.3,0,45;0.5,bot1,-6.1,2.6,0,45" \
  BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_ROUTE_LOG=2 BF_TRIGGER_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 BF_CAPTURE_EVERY=300 cargo run --bin bf_play
# the warp's camera (#858's re-review): the player walked onto mp6's pad at (17.7, -25.2), the warp's
# frame 27 (mp7's middle pad: BF_TEST_GOTO=-6.0,-11.9,-6.07,4.0, frame 29); and put on every pad of an
# arena in turn, 2.5 s apart (here mp6's four, at each pad's point, 0.3 m over it), every frame kept
BF_MAP=mp6 BF_DEATHMATCH=1 BF_TEST_GOTO=21.6,-27.2,17.7,-25.2,31.9 BF_TRIGGER_LOG=1 BF_CAMERA_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=60 cargo run --bin bf_play
BF_MAP=mp6 BF_DEATHMATCH=1 BF_TEST_HEALTH=5000 BF_TRIGGER_LOG=1 BF_CAMERA_LOG=1 \
  "BF_TEST_WARP=1.0,me,-45.4,-48.4,0,24.9;3.5,me,17.7,-25.2,0,31.7;6.0,me,11.4,5.0,0,26.6;8.5,me,-40.4,42.8,0,31.6" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=180 cargo run --bin bf_play
```

* **The player on mp7**: warped at 1.93 s ("h_0cb654c9 warps h_7f000003 to direction_point110 at
  [-5.75, 41.86, -5.47]"), then runs on over the top platform to (-6.11, 41.74, 4.00); main's logs
  "h_7f000003 isn't in the world to warp" and runs on over the ground (y 28.98). **On mp1**: warped
  at 2.07 s by trigger_warp21 to direction_point10 (-49.35, 25.99, -17.50); main's walks on over the
  plate to (-8.78, 24.57). **On mp2, mp3, mp6 and mp8**: warped at 2.07, 1.73, 1.80 and 1.33 s
  (trigger_warp31, trigger_warp59, h_e20125d9 and trigger_warp28, to the pairs' points).
* **mp1's route**: 3 entries (the pad's entry, h_0b0d2921, start_point4), the warp at 2.07 s, the
  entry reached by its warp, start_point4 at 2.93 s; main's, 28 entries round by the walkway, is at
  (-25.5, -14.9) at the run's end (17.5 s). **mp2's**: 6 entries, onto h_fdd63814's pad at 1.07 s,
  warped at 2.00 s to (-18.89, 42.40, 0.95), off the plate by h_19b2adb7 at 2.07 s, start_point0
  at 4.07 s; main's, 15 entries up the ramp, at 16.20 s. Both the same with main 546043a4 merged in,
  and 607c7309's mp2 route at 16.20 s too; the same again with main 7c1b18f5 merged in.
* **mp2's walks to start_point0**: from start_point1, 2, 3, 5, 6 and 7 all reach it (within 0.8 m,
  in 21.73, 7.33, 15.87, 19.47, 11.73 and 13.80 s), each by h_fdd63814's pad (trigger_warp31's warp
  to direction_point3, at 19.67, 5.27, 13.80, 17.40, 9.67 and 11.73 s), none up the ramp; main's
  walk up the ramp (in 16.20, 14.40, 6.80, -, 10.67 and 21.33 s), 5 of the 6, start_point5's held
  in the crack at its foot (the patch's "Not done"). The same times with main 546043a4 merged in,
  and 607c7309's walks 6cf0e02e's; the same with main 7c1b18f5 merged in.
* **mp7's routes to its raised floors**, from start_point0: to start_point1 16 entries, by the
  south-east pad to the west floor's north end (trigger_warp902 at 12.73 s), there at 14.27 s; to
  start_point2 6 entries, by the south-west pad to the east floor (h_01a61427 at 2.73 s), 4.93 s; to
  start_point5 19 entries, the same pad and then down the west floor by Reloaded's own two points,
  19.40 s; to start_point15 10 entries, by the middle pad to the top platform (h_0cb654c9 at
  8.20 s), 10.60 s. Main's: "no route" to any of the four. The same with main 546043a4 merged in,
  and with 7c1b18f5.
* **mp7's bots** (with main 3d9fd0d7 merged in, #914's close-in among it, against 3d9fd0d7's exe):
  the three that start on raised floors leave by their pads, the Feral Shaman (start_point1, the
  west floor's north end) at 4.87 s, Brutus (start_point2, the east floor) at 6.93 s and the
  Molotov Mutant (start_point5, the west floor's south part, by Reloaded's own walk points) at
  16.87 s; 17 warps of bots in the 3 minutes, each over a pad its route took (the bot's last route
  lists the point the warp puts it at), 15 with the walk's "reached ... by its warp" line. Of the
  other two, the Feral Shaman's hunt at 129.87 s gave way in the warp's frame to GOAL_ATTACK's
  approach, and Brutus's walk at 160.80 s was caught up past the pad's entry to his own point,
  h_f594defc, its entry 3 (FUN_00041ff0). 28 kills (3d9fd0d7's 15), and 15 of the bots' 30
  respawns on a raised floor (3d9fd0d7's 2 of 15, the Molotov Mutant's on start_point5). On
  3d9fd0d7's exe the Feral Shaman and Brutus stand on their floors all 181 s and the Molotov Mutant
  on its own for 168 s; the seven bots' time on a raised floor (y 35 m or over, from the watch's
  rows) is 530 s there and 159 s here, each stay here ending within 17 s by a pad but the last,
  Brutus's from his respawn at 172.5 s to the run's end, his close-in (#914) with "no route within
  its budget" for a target 38-49 m off. No stall over 1.0 s (a bot with a route standing within
  0.5 m). With main 7c1b18f5 merged in (against its exe): the Molotov Mutant left at 19.93 s, 12
  warps, 11 with the "reached" line and the twelfth the Seer Slave's at 153.53 s, its
  GOAL_INVESTIGATE erased for a contact in the warp's frame; 29 kills (7c1b18f5's 16), 16 of 31
  respawns on a raised floor (7c1b18f5's 3 of 16), 213 s on them (7c1b18f5's 523 s); a bot in a
  fight on a raised floor, its target 50-60 m off on the ground, had "no route within its budget"
  and fought from where it stood (the Seer Slave, respawned on start_point5, at 94.9-109.5 s,
  killed there at 111.5 s; "Not done"). That run the same, line for line but the search times,
  before and after the early warp and the next pad's plate (above), and before the wait was kept
  across a goal's new plans. Before the review (main
  546043a4 merged in, against 607c7309): 22 warps of bots, 3 of them over plates the routes didn't
  take (a knockdown at 115.87 s, an INVESTIGATE_CLOSE route's first leg over the south-east
  plate's corner at 126.73 s, an attack's stand at a plate's edge at 152.00 s), 29 kills, 199 s on
  raised floors, and the longest stall Brutus's in a gap between the west floor's rock spikes,
  161.5-174.3 s ("Not done"). Before that merge, against 6cf0e02e: the three left at 4.47, 7.80
  and 13.60 s, 14 warps, 28 kills (main's 15), 15 respawns on a raised floor (main's 4), 274 s on
  them to main's 510 s, and one bot stayed long, the Shadoon, from 69.0 s to the run's end on the
  west floor, its targets 42-65 m off with "no route within its budget".
* **The other arenas' bots** (mp1, mp2, mp3 and mp6, 3 minutes each): no stall over 3.0 s (a bot
  with a route standing within 0.5 m for 3 s; main's up to 8.0 s), 1, 6, 0 and 1 warps of bots.
  mp2 with main 546043a4 merged in: no stall over 1.0 s (607c7309's 1.5 s), 3 warps of bots (one
  a dizzy stagger onto a plate at 144.00 s), 28 kills (607c7309's 28). With main 7c1b18f5 merged
  in: no stall over 1.0 s (7c1b18f5's 5.5 s, the Molotov Mutant's at 120.1 s), 27 kills
  (7c1b18f5's 31), 2 warps of bots, both the Seer Slave's over h_11b9532f's pad on GOAL_ATTACK's
  approach (84.87 and 172.46 s); its goal ends the approach in the warp's frame, its target 8 m
  off, so neither has a "reached ... by its warp" line. With main 3d9fd0d7 merged in (against its
  exe): no stall over 1.0 s (the Shadoon's 1.0 s at 42.5 s in a fight's MOVE_LATERAL; 3d9fd0d7's
  longest 0.5 s), 30 kills (3d9fd0d7's 30), 3 warps of bots: the Seer Slave's over h_11b9532f's pad
  on GOAL_ATTACK's approach (84.87 s, no "reached" line, as before), Brutus's by trigger_warp31 on
  GOAL_INVESTIGATE's CLOSE (142.40 s), and Brutus's back by trigger_warp27 at 161.13 s, a plate his
  route didn't take ("Not done", "Unplanned warps").
* **The roam's recipe** of [brain/bots.md](../brain/bots.md) (the player on the east floor): both
  bots hunt him by the pads (the Hunter Lord by two warps, at 5.13 and 24.33 s, Brutus by one at
  5.73 s), where main's Brutus roams and its Hunter Lord stands on start_point1's floor all 90 s.
  The same with main 7c1b18f5 merged in (not run again with 3d9fd0d7).
* **The wait at an entry, the player's walk** (stage A2): warped up at 0.07 s, the route test's 9
  entries from where he landed at 4.07 s, the first the top pad's entry h_ec421836 (its plate off
  since the warp, he on it). "No warp in 1 s on the pad at h_ec421836 ...: steps off toward (-6.1,
  2.6)" at 5.13 s; the plate on again as he leaves it ("h_fbcd6f16 ... enables itself: h_7f000003
  left it", 6.40 s); "off the pad 0.3 s: back onto h_ec421836" at 6.53 s; warped down at 7.27 s,
  the entry "reached ... by its warp", and on along the ground. The frames: on the plate, off it
  to the north, back, on the ground at the middle pad's arch. The same times with main 3d9fd0d7
  merged in. Since #944 he steps off after 0.25 s, at 4.33 s, toward (-5.8, -3.7), and is warped down at 6.13 s.
* **A bot's** (stage E): Brutus warped up at 2.93 s; his hunt at 3.00 s plans down by the top pad,
  its first entry h_ec421836, his plate off: "no warp in 1 s ...: steps off toward (-6.1, 2.6)" at
  4.07 s, the plate on at 4.60 s, "back onto h_ec421836" at 4.73 s. A bot turns slowly at a walk
  (here from north to south-east in 2.5 s, the long way round), so he comes back in a wide arc;
  the stuck rule takes over at 6.80 s ("stuck 2 s short of h_ec421836" at (1.0, -0.5)), and its
  re-route takes him round by h_e9ff34d2 and h_1ba9660c onto the plate: warped down at 12.07 s,
  9.1 s after he landed. Since #944 he steps off after 0.25 s, at 3.27 s, toward (-5.8, -3.7), half a metre past the plate, turns round
  there and is warped down at 4.47 s, 1.5 s after he landed.
* **A bot through a plate the player stands on** (stage C, the review's case): the player warped
  up at 0.07 s and put on the top plate at 0.3 s; Brutus, put on the top platform at 0.5 s, hunts
  the Hunter Lord by the top pad from 3.00 s. On the plate at about 6 s, the player's body pushes
  him round it and off before the wait's 1 s, and the plate turns on as he leaves ("h_fbcd6f16 ...
  enables itself: h_7f000065 left it", 6.93 s). Held off the entry by the player's body, he is
  "stuck 2 s short of h_ec421836" at 8.33 s; the re-route keeps its first point (the corridor from
  him to the second is blocked), and he works round to it till the catch-up moves his walk to
  h_1ba9660c (12.07 s) with him on the plate's edge: warped down at 12.33 s, "reached h_ec421836
  ... by its warp before the walk came to it, from h_1ba9660c", and on along the ground. The
  build before the early warp left his walk going back toward h_1ba9660c on the top platform:
  stuck 2 s at 14.27 s, and the detour's first leg, from where he stood to h_f594defc, took him
  over the middle pad's ground plate, warped back up at 16.40 s. The player is never warped. The
  same times with main 3d9fd0d7 merged in. Since #944 the same up to the re-route, whose first point, h_e9ff34d2, is behind a pillar of the
  arch for him: held beside that for half a second he goes by the pad instead, at 10.47 s ("A bot behind a pad"), and is warped down at 11.87 s.
* **The campaign** (m04_a): the warp at 1.40 s in both ("h_17ae2935 warps tex_0 to
  direction_point113"), the 150 frames main's, the `state` lines main's but the entity ids, which
  vary from run to run ([testtools/captures.md](../testtools/captures.md)); the same against
  607c7309 with main 546043a4 merged in, against 7c1b18f5 with it merged in, and against 3d9fd0d7
  with it and the warp's walled cut (nothing behind m04_a's camera within the boom there). e34
  (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 300 frames) the same against 3d9fd0d7.
  **The squad deathmatch** (sdm_e34 with bots, `BF_MATCH=2,-,2,1,2 BF_BOTS_START=1`, 300 frames): no
  pad taken, every `state` line main's; frames 173 and 189 differ from main's at a dead body's
  skin, as two runs of main's exe differ from each other there (against 3d9fd0d7 too).
* **The schedules** (`BF_SCHEDULE_DUMP=1` on mp1, sorted by schedule): main's 781 lines, 6cf0e02e's
  and, with main 546043a4 merged in, 607c7309's; with main 7c1b18f5 merged in, 7c1b18f5's; with
  main 3d9fd0d7 merged in, 3d9fd0d7's.
* **The warp's camera** (#858's re-review, the recipes above): the player put on each arena's pads
  in turn, all 30 warp frames show him at the new place, where the plain cut showed rock, a wall
  or black on 5 (mp6's (-40.4, 42.8), (-45.4, -48.4) and (17.7, -25.2), mp7's top platform
  (-5.8, -5.5), mp8's (-51.4, -25.8): the tester's sheets of 021946b9's build, the same recipe and
  frames). 14 more warp frames change: the 19 that do are those where the wall test leaves 0.75 or
  0.5 of the 3.9 m boom (`BF_CAMERA_LOG`'s `wall`, a wall or a pillar behind or beside the boom as
  its wedge sees it), where the plain cut had the whole boom for the warp's frame and eased in over
  the next two or three; the walled cut is there at once (mp1's direction_point10: 1.95 m from the
  warp's frame on). The other 11, the test clear, are the frames they were. The walk-ins: mp6's
  warp frame 27 has the camera close behind him in the alcove (2.65 m the frame after, easing out
  as the hook turns him), mp7's frame 29 the top platform's arch.
* **The bots since #944**, in matches of seven for 3 minutes (the bots' recipe above with `BF_BOTS_SEED` 1, 2 ... and `BF_AI_STOP_LOG=1`), the same
  seeds on db880acb, which has none of #942 to #944, and on this build:

  | Map, matches | Bots' warps | ... by a plate their route didn't take | The next warp back by the pair | ... with no fight, shot or route's end between |
  |---|---|---|---|---|
  | mp1, 5 | 23, now 16 | 1, now none | 1, now none | none |
  | mp2, 10 | 40, now 43 | 8, now none | 14, now 1 | 1, now none |
  | mp3, 3 | none, now 2 | none | none, now 1 | none |
  | mp6, 12 | 8, now 4 | 1, now none | 1, now none | none |
  | mp7, 5 | 98, now 86 | 3, now none | 9, now 3 | 1, now none |
  | mp4, 3, and mp8, 4 | none | | | |

  A warp is its route's when the route it was at lists the pad's place and then where it warps to. In 18 of the 42 matches no bot meets such a plate, and they
  are #942's build's line for line: the rules do nothing elsewhere. The other matches part from there on, so their counts are of like matches. mp7's one
  there-and-back with no fight or shot between, a Feral Meancast's (seed 4), went up after a noise, to its route's end there, and down after another.

  No bot is held by the stop at an edge for 2 s in a row in these 42, as none is with #942 and #943 alone (14 times on db880acb). That misses one that is sent at
  the same plate again by goal after goal, so holds at a plate are counted by the place: 2 s or more within a 1 m box with the legs going in every row of the
  watch (0.2 s), whatever the goal or the route, and the body under 0.5 m/s for half of it. In these 42 matches and 68 more (seeds 101 on: 6 on mp1, 14 on mp2,
  12 on mp3, 5 on mp4, 14 on mp6, 12 on mp7, 5 on mp8) there are 14 within 3 m of a plate, none of a bot that walks at one: ten single dodges in a fight, three
  knockdowns, and Edward Kingman (mp2, seed 4, 172.9 s), up on the rock beside the pad at (-47.2, 30.9) and held at its edge. None is put on there. With the walk
  round a plate and the stop at it alone, mp6's Seer Slave (seed 101, from 59.1 s) ran at the side of the plate at (-40.4, 42.8) for 3.4 s and was put on.

  In a match the rules for a bot behind a pad seldom come into it. Of 66 matches played with and without them (mp2's seeds 101 to 114 and 201 to 224, mp7's 101 to 112
  and 201 to 216) 34 are the same line for line, and in all 66 there are 22 trips straight back by the pair within 30 s (23 without), and 3 warps by a plate off the
  route (4), each of a bot that had run onto it by its route just before its target changed.
* **#944's stagings**, the same way:
  * **mp2's plateau** (`BF_MAP=mp2 BF_DEATHMATCH=1 BF_MATCH=3,-,1 BF_BOTS_SEED=1 BF_TEST_HEALTH=100000 BF_TEST_GOTO=-25,21.9,-25,21.9,37.1
    BF_TEST_WARP="2,bot1,-16.2,-3.7,,43.8;13,bot1,-14.5,-7,,43.8;24,bot1,-16.2,-3.7,,43.8;..."`, 1000 frames), a bot put up there six times with the player
    at the ramp's foot: it took the pad all six times on db880acb, and now walks down past it each time. Put at the ramp's foot with the player up there, twice of six, now never.
  * **mp7's gap**: the route test from the gap (`BF_TEST_GOTO=-49.31,40.88,-49.31,40.88,37.3 BF_TEST_ROUTE=h_03b36484 BF_HELD_LOG=1`) was held there all 20 s and now is
    at h_03b36484 at 4.60 s. Of eight bots put there in a match (`BF_TEST_WARP="4,bot1,-49.31,40.88,,37.1;13,bot2,..."`) seven come out by themselves after 0.6 to
    7.2 s, most of them fighting meanwhile, and one is killed; on db880acb #869's rule put two on and two died there.
  * **mp6**: the ticket's bot at (21.6, -27.2) with the player at (33.1, -0.5), which went back and forth between the pads for 30 s when that was written, takes no pad
    on db880acb or now (Tex, Brutus and the Hunter Lord, 45 s each).
  * **From behind a pad**: Brutus, who sees 2 m and hears everyone, put behind a plate with the player across it, as at mp6's (17.7, -25.2) (`BF_MAP=mp6 BF_DEATHMATCH=1
    BF_MATCH=3,-,1 BF_BOTS=brutus BF_TEST_VISION=brutus,2 BF_TEST_HEARING=brutus,100000 BF_TEST_HEALTH=100000 BF_TEST_GOTO=21.6,-27.2,21.6,-27.2,32.3
    BF_TEST_WARP="1,bot1,16.61,-24.51,,31.8"`, 465 frames; and live with `BF_FRAME_CAP=60`), at 25 places: three behind each of mp6's pads and of mp7's (-5.8, -5.5), mp3's
    (-59.6, 16.0), mp2's (-0.9, 57.5) and mp8's (-51.4, -25.8), and mp6's (12.5, 5.3). With the walk round a plate and the stop at it alone he was on the spot with his legs
    going for up to 3.3 s, and #869's rule put him on. Now for 0.8 s at most, at 15 and at 60 fps, and never put on. Unless he finds the player there and fights, he is gone
    after 2.0 s at the median and 5.5 s at the most, from 9 of the 25 by the warp: that is the time to the first warp. A bot behind mp6's pad
    at (-40.4, 42.8) at 60 fps can turn off the back of the plate again on its way back and go round by the pads a second time, and is out for good at 11 s.
    (Five of the places the recipe gives are in the rock or a pillar of the arch. Put into it he
    can be held for 2 to 3 s, as on a build with none of #942 to #944, so they were moved to the nearest place where a body can stand.)
  * **At random places** round every arena's pads, within 3 m of a plate and where a body can stand, bots put down one after the other for 6 s each, hunting someone
    elsewhere or in a fight: of 3,170, 22 were held for 2 s near the pad and 12 put on (of 3,169 with the walk round and the stop alone, 74 and 73). Six of the 22 were at
    a plate: four in the nook by mp6's (11.4, 5.0), for 3.1 s at the most, two of them put on; Tex beside mp8's (-33.8, 26.8), for 4.8 s (both in "Not done"); and a
    Seer Slave held by the arch of mp3's (-14.7, 24.7), gone by the pad after 2.4 s. Of the others eleven were knocked down or dodged in a fight, two were on the
    cliff under mp2's (-18.9, 0.9) and three at a wall a storey under mp3's (40.7, 12.4). The other ten put on were four with no point to walk to, on that
    cliff and in the rock by mp2's (-9.3, -34.4) (#942's rule), and six at a third stuck, counted from before they were put there.
* **#1057**, in 81 matches of seven for 3 minutes (`BF_BOTS_SEED` 101 on: 14 on mp2 and mp6, 12 on mp1, mp3, mp7 and mp8, 5 on mp4), the same seeds on
  v0.2.2 and on this build:

  | | v0.2.2 | with #1057 |
  |---|---|---|
  | bots' warps | 297 | 345 |
  | ... by a plate their route didn't take | 2 | 2 |
  | ... back by the pair within 30 s | 8 | 6 |
  | ... with no shot between | 4 | 4 |
  | a pair crossed three times and more, each within 30 s of the last | 2 | 1 |
  | planned again beside a plate within 1.2 s of a warp | 7 | 2 |
  | held 2 s or more at a plate, or put on there | none | none |

  A pair was left out of a bot's plans 6 times. The one pair crossed three times was by the plates at the captures' step and not by a route ("Not done", mp7's Confed Marine). The
  two warps off the route are a Fire Hound's, which came down onto a plate in a fall, in v0.2.2's matches too. In 46 matches at 60 frames a second (the same seven maps, seeds 101 on) there were
  249 warps, now 300, seven and one of them back by the pair within 30 s, one pair crossed three times and now none, and none and now two by a plate off the route ("Not done"). Bots go by the
  pads more, then, but at ordinary intervals and not to and fro: one bot's warps were less than 10 s apart 7 times and are now 6 times, at 60 twice and now never, and 15 to 45 s apart 71
  times and now 109, at 60 63 and now 101. The stagings, on both builds:
  * **Behind a pad** ("From behind a pad" below; 88 runs of Brutus, behind every arena's pads and in front of them): 132 warps, now 107. He
    went round a second time three times, now never; out and back once 25 times on both. 21 of the warps, now 17, were with the player
    within 8 m of him: 16 of those from the pocket behind a plate, where he can walk to no point, and one on the way back that such a trip
    had planned. Held for 2 s or more 7 times, now 3: up on the rocks by mp2's (-0.9, 57.5) and mp8's (-51.4, -25.8), where the hook had put
    him, and in a nook at (12.0, 8.1) by mp6's (11.4, 5.0) ("Not done"). Put on 15 and 14 times, mostly from the rocks that the hook had put
    him into.
  * **mp6's pads (17.7, -25.2) and (-40.4, 42.8)** with each of the 34 characters behind them (the same recipe with
    `BF_TEST_WARP="1,bot1,16.61,-24.51,,31.8"`, and with `BF_TEST_GOTO=-42.4,46.4,-42.4,46.4,31.9 BF_TEST_WARP="1,bot1,-39.83,41.42,,31.7"`;
    18 s, `BF_CAPTURE_FPS=60`): six of the 68 went round twice, Flint warped at 5.90, 6.95, 9.67 and 10.97 s. Now none does: 67 go out and
    back once, Flint at 5.90 and 9.15 s, out at the front of the plate and firing at 10.7 s.
  * **Onto a pad from each of its ways**: a bot put 3.5 m short of every plate, at 354 places, the player past the pair. Within a second of
    58 of the 258 landings it was behind the place it came out at, now of 21 of 167 (fewer, as the third put within 30 s finds the pair left
    out); it stayed for 1 s within 6 m of it after 33, now after 7; and was warped again within 8 s after 9, now none.
  * **At random places round every pad** (24 runs of 2 minutes, a bot put down every 6 s within 3 m of a plate, hunting or fighting): of
    2,120 and 2,126 put down 21 and 23 stayed for 2 s or more within 4.5 m of a plate. On each build 12 of those were held on their route, and
    the others were knocked down or dodging in a fight. 13 and 5 warped twice or more in their 6 s. Put on 47 and 41 times in all, 24 and
    23 of them by a third stuck, which is the staging's: the hook moves a bot off its
    route, and 2 s later it has walked 4 to 14 m but is no nearer to the route's point than it was before. **Within 4.5 m of a plate** it's the other way round, 10 put
    on and now 22: 7 and 11 after 2.5 s of a hold, the others by a third stuck. One held between the plate and a wall there was sent off by the pad after a second
    before, whatever else there was, and now stays for what it can walk to (399 left by a warp, now 334). In the matches, at 15 and at 60 frames a second, none was
    put on within 13 m of a plate or held for 2 s within 8 m of one. (v0.2.2 put one on twice at 60, 3.6 and 3.2 m from the plate of mp6's pad at (-40.4, 42.8).)
* **Elsewhere #944 changes nothing**: five campaign maps (e34, the tutorial, e23, m05_c and e06, 300 to 450 frames each) and the squad deathmatch (sdm_e34 with
  `BF_MATCH=0.5,-,0,1,2`, and with a bot squad more, `BF_MATCH=0.5,-,1,1,2`, 450 frames each) give db880acb's pictures, all 2,550, and its `state` lines but for entity ids.
* **Unit tests**: nav.rs `a_pad_s_point_is_reached_by_its_pair_s_warp_alone`,
  `an_own_point_is_never_a_pad_s_node`, `a_pad_s_entry_is_reached_by_its_warp`,
  `the_pads_join_what_the_patch_leaves_off`; play_nav.rs `a_link_across_a_pad_s_plate_is_refused`
  and `reloaded_s_own_walk_points_have_the_arenas_flags` (mp7's two too); play_triggers.rs
  `a_warp_finds_a_character_no_trigger_names`. Since the review: nav.rs
  `a_walk_the_pad_doesn_t_warp_steps_off_and_back` (the wait's turns at PAD_WAIT and PAD_OFF, the
  place off the entry before's or the pad's point's link), `a_new_walk_at_the_pad_s_entry_keeps_its_wait`,
  `a_warp_before_the_walk_came_to_the_pad_is_its_warp` and `the_walk_keeps_its_lines_off_the_pads_plates`
  (the drop, the skip and the corner refused over a plate, and taken over the plate of the pad the
  route takes next); play_triggers.rs `a_silent_occupant_gets_no_enter_when_its_plate_comes_on`
  (FUN_001f8db0: the plate off with two on it, the landed one leaving turns it on, the other one
  still on it gets no ENTER_DETECTOR till it has left and come back). Since #944, each seen to fail with its rule taken out: nav.rs
  `a_walk_gives_up_a_pad_that_doesn_t_warp_it`, `a_move_onto_a_plate_is_told_from_one_past_it`, `a_plate_is_between_two_places`,
  `a_walk_s_line_over_a_plate_goes_round_it`, `the_points_beside_a_pad_are_joined_round_its_plate`, `a_walk_takes_the_pads_of_its_next_entries` and
  `a_walk_that_starts_on_a_plate_steps_off_it_soon`; play_nav.rs
  `a_bot_s_way_goes_over_a_crack_and_a_link_doesn_t` and `a_way_by_corners_is_walked_leg_by_leg`; play_routes.rs `a_bot_gives_up_a_pad_and_goes_another_way`,
  `a_bot_walks_round_a_plate_on_its_line`, `a_plate_off_a_bot_s_route_is_an_edge_to_it`, `a_bot_held_at_a_plate_plans_its_way_again`,
  `a_walk_round_a_plate_has_its_feelers_off`, `a_bot_s_way_to_a_plate_s_corner_goes_over_a_crack`, `a_bot_held_short_of_its_own_point_plans_from_another` and
  `a_bot_an_edge_held_doesn_t_catch_its_route_up_over_it`, and for a bot behind a pad `a_point_over_a_plate_isn_t_one_to_walk_to`,
  `a_route_barred_by_a_plate_starts_on_the_bot_s_own_side`, `a_bot_with_no_way_out_but_a_plate_takes_its_pad`, `a_bot_a_wall_holds_beside_a_plate_takes_its_pad`,
  `a_bot_held_beside_a_plate_is_sent_on_by_the_time_it_has_been_there`, `a_bot_s_own_point_goes_back_first_beside_a_plate` and
  `a_bot_doesn_t_catch_its_route_up_over_a_plate`; play_goals.rs `a_step_aside_isn_t_onto_a_teleporter_pad`. Since #1057, each seen to fail with its
  rule taken out: play_routes.rs `a_bot_a_warp_puts_down_walks_on_the_way_it_faces`, `a_pair_of_pads_gone_through_twice_is_left_out` and, changed,
  `a_bot_held_beside_a_plate_is_sent_on_by_the_time_it_has_been_there` (never by the pad while there's a point to walk to).

### Not done

* **When a bot takes a pad** (#810): the search prices the warp at its length like a walk, and
  GOAL_ATTACK's approach weighs the route's length, warps included, against its budget (1.5 times
  the target's distance). On mp7 a bot in a fight between a raised floor and the ground, its target
  40-90 m off, has no approach within its budget (the Seer Slave on the west floor at 94.9-109.5 s
  in the bots run above, its target on the ground: "its target 49.8 m off: no route within its
  budget 87.1 m", the search bounded by it; or, where the search finds one, "the route, 256.3 m, is
  over its budget 138.8 m", the Shadoon's at 4.93 s on the ground, its target on the west floor) and
  fights from where it stands. Whether a warp should cost less, and when a bot should go for a pad,
  is #810's. The hunt's line gives a route's length to walk with its warps in it (the roam recipe's
  Hunter Lord: "a route of 19 entries, 368.7 m to walk", two warps of 128.0 and 112.9 m among them,
  the same with main 546043a4 and 7c1b18f5 merged in).
* **Unplanned warps**: a bot's walk and its moves in a fight keep off a plate its route doesn't take since #944 (above). One can still be
  warped by a plate it comes down on from the air or down a slide: the ground loop holds a character that stands on something. Two of the 297 warps
  in #1057's 81 matches on v0.2.2 were such and two of the 345 since, the same two: a Fire Hound came down the bank over mp1's pad at (-49.4, -17.5) in a fall
  and landed on its plate (seed 102, 117.07 s; seed 109, 47.93 s). And one whose target changes from frame to frame can be warped by a pad that the route of the
  frame before took (mp7's Militia, seed 107 at 60 frames a second, 154.31 s, and its Seer Slave, seed 111, 77.79 s).
* **A plate that comes on under a bot that has just landed** sends it back. The pair's warp turns the landing plate off, and it's on again once one it had counted
  in has left it for 0.2 s (h_e25d95e3): where another has just stepped off, the new one is on it and not counted in yet. The plates are the game's own (FUN_001f8db0), so
  a player would be sent back too. mp7's Confed Marine (#1057's seed 103, 60.33 s) was warped a third time so, all in 0.4 s, and that is the captures' doing: at their
  fixed step of 1/15 s he was counted in on the second plate after 0.2 s, by when his own leaving had turned the first one on again. At 60 frames a second it takes 0.12 s.
  In a simulation of the two plates' counting no one was warped a third time at 20 frames a second or more.
* **Behind a pad** (#944):
  * From behind mp6's pad at (11.4, 5.0) a bot leaves by the warp, as from behind the other three, though a gap 0.25 to 0.5 m wide (z 5.25, x 13.1 to 13.6) leads
    out east there. The corners of a way round the plate are in the arch's pillars, and no point's straight way goes through the gap: a walk point of Reloaded's own
    in it would let a bot walk out.
  * On the south side of that arch, at (12.2, 2.7), is a nook from where a bot's body gets to no point in a straight line, nor onto the plate. One whose route goes on
    north from there runs at the arch till the stuck rule or #869's ends it, 2 to 3 s later. Bots put down beside it came into it; in the matches above none did.
    The same against the arch's north side at (12.0, 8.1) (level object 116): Brutus, put behind the pad at (12.9, 5.8), comes round the
    plate and is held there, for 2.7 s on v0.2.2 and for 3.6 s since #1057, then put on. There is no straight way from there to a point, nor
    onto the plate.
  * GOAL_INVESTIGATE's first turn (play_alarm.rs) walks along the view before it has a route, so none of the walk's rules ends it where a plate's side or an edge stops
    the bot: only its own limit does, TURN_LIMIT (5 s). Tex, put down beside mp8's pad at (-33.8, 26.8) in the middle of such a turn, walked at the plate for 4.8 s. In the
    110 matches above one of 2,366 such turns ran to the limit, 4.9 m off a plate, at mp2's (-44.0, 25.0).
  * A plate is an edge to a bot whose route doesn't take the pad, whoever stands on it. A bot with a melee weapon alone, its target standing on a plate, stops at the
    plate's side. Not tried.
  * `floor_to` (play_routes.rs) goes by where a way ends: only a way to a corner of a way round a plate is tested over a crack as a bot walks over one (mp2's, west of its
    first pad). One from such a corner on to another point isn't, so with a crack on it that way is refused, though a bot would get over. No run has shown it.
* **The wait's limits** (#858's re-review; no run has shown them):
  * The wait is carried to a new walk only when that walk starts at the pad's entry (`keep_pad`:
    its current entry the one the wait was at). A new plan that starts somewhere else (the own
    point before the pad, another route) and comes back to the entry starts the wait from 0, its
    PAD_GIVE_UP (#944) with it.
  * `Plate::holds` tests the character's position (the hips) against the box grown by the
    detectors' 0.4 m body, where the detector (play_triggers.rs `inside`) tests five places along
    the body against the box grown by the character's own radius (`body_of`). A body wider than
    0.5 m (0.4 m and PAD_CLEAR), or one the box holds at its feet or its head alone, can be on the
    plate's list while the walk counts it off: its PAD_OFF is then not the plate's 0.2 s out, and it
    comes back to a plate still off and waits again.
* **The warp's reset** (FUN_0004c5e0, which FUN_00200480 calls for each object it warps, and the
  stuck rule's put FUN_000425b0 too) isn't done. Its head gives the own point FUN_0014f7a0's check
  at the new place, and then the hostiles that had the character as a contact get
  EVT_TGT_DISAPPEARED (0x11; [code-map/ai.md](../code-map/ai.md)). Reloaded's upkeep takes a point
  when it next runs (above), and the bots' contacts lose the warped one by their own sight.
* **The move after a warp of a character the AI steers** that is no bot (a mission's, the player's own squad) goes on in the world as it was, where the game's turns with the view
  (#1057 does that for the bots alone, `routes::bot`). The missions' warps are scripted ones; no one has looked at what it changes there.
* **The warp's fade-in** isn't drawn, as in the campaign, and what it looks like is **unknown** (#944): no take in `todo/` has a
  deathmatch warp. By the code it is the warped character's own and not the screen's: FUN_00200480 sets a living character's fade to start from nothing (char+0x734 0, +0x738 0) over the trigger's h_0ede4719
  (+0x73c; no pad of the arenas has one, so its constructor's 2 s, 0x200734), FUN_0011bd00 steps it, and FUN_00116480 draws the body, its
  shadow and its guns by it. The handler does nothing to the screen, and a pad's chain has no other trigger that could: the
  relay, the warp, the pair's plate turned off and the sound. So after a warp the game's player should see the new place at once and himself come
  in over 2 s, which only footage can confirm. Reloaded has the fade's machinery since #206, not wired to the warp
  yet ([play/character-fade.md](../play/character-fade.md)).
* **The squad deathmatch maps' pads** warp since #858 (the warp is every map's), but their graphs
  keep the data's: no entries, no crossing test. sdm_e34's one pair's points are ends of its
  graph's ways (h_0bbccc9b's one link is to h_0744b45b; h_02bbfc0d's two neighbours, h_f953b40d
  and h_0081dbc1, link each other, 3.6 m), so a route goes onto a pad only to end there, and a bot
  or a squad mate whose route does is warped.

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
  `reloaded_mp4_grid_<n>` in the order the flood made them (so which point a name is changes when
  the link test does: since #986 the deck point at (4, -4), h_1c310dcd before, is h_16888428),
  0.45 m over their floors (PATCH_OWN_OVER), valid, with no radius of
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
* **Off the tested link** (#920, Reloaded's own). The grid tests a link from its point, as the patch
  does, and the walk leaves a point from wherever it takes it as reached (FUN_00026d80, nav.rs
  `Walker::step`): within 2 m (ARRIVE), or 0.6 m where the corner rule holds it (CORNER_RADIUS), then
  straight on to the next. 5 of the 240 routes between start points stuck so at a boardwalk ramp,
  object 120 (h_ffac9afc, object 117's type): the four from start_point1 and start_point14 to
  start_point11 and start_point13 turned 0.6 m short of the point at (24, -12) for (20, -16) and stood
  in the ramp's walls at (22.9, -12.0), and start_point10's to start_point13 turned 2 m short of
  (28, -20) for (24, -16) and stood at (23.5, -18.3). The game's walk has no test of its own there,
  and its AI walks no arena's points. Since #920 a bot whose body would meet a wall on the way on from
  where it stands, and none from the point, goes on toward the point till that way is clear
  ([walking-a-route.md](walking-a-route.md), step 3), on every arena, the patch's links being tested
  the same way; and BF_TEST_ROUTE walks an arena as the bots do. A radius of its own on each of the
  grid's points, the other way, would bring every walk in to every point, where this holds 38 of the
  3,907 points mp4's 240 walks reach.
* **mp3's failures were BF_TEST_ROUTE's, not the bots'.** Till #920 the hook walked an arena by the
  game's step alone, without the test of a skip's ground the bots have made since #915, and 21 of mp3's
  240 routes stood for good after a look-ahead skip up a step: 16 by its object 50 (1.1 m up at (-35.7,
  -13.4)) and 5 at (33.4, 37.4) (0.6 m). It takes the bots' tests since, and all 240 arrive. That main's
  bots refuse those two skips is read from its code (play_routes.rs `keep_skipped`) and seen in its
  matches, where they came to them 17 times in ten and took neither; none was sent down one of the 21
  routes ([verified.md](verified.md)).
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

* 1,077 points, 58 of them the start points' landings, and 7,233 links: 3,576 both ways and 81 one
  way (down a slope or a drop whose way back up the test refuses); one strong piece. 8,021 links
  tested, 780 refused: 656 the corridor (615 meet a placed object, 38 a blocker, 3 the terrain),
  75 the body's walk ending 0.5-1.1 m off the far end's floor ("Not done" below), 35 a step up (16
  that would raise the body into a wall, 19 that would bring one within its radius, #986; the `route
  grid` line counts the two as one, and only the refusal lines of `=3` tell them apart), 7 the body
  held by an object or a blocker, 6 the walk's end, 1 the body sliding along a wall. 646 of 8,728
  landings found no way on to the node: the map's edge, and slopes the ground's walk doesn't take. 6
  points left out. Before #986: 7,247 links, 3,587 both ways and 73 one way, 765 refused.
* The prune leaves out the data's four direction links (ends in the air). The patch links in the
  16 start points, the 5 cover points (each to six grid points 0.8-6.4 m off) and the two direction
  points on the ground (h_0bbccc9b, h_19b2adb7), 131 links in two rounds (127 both ways, 4 one way),
  and leaves the two in the air off (above). The big strong component after is 1,100 points, with
  every start and cover point.
* Routes walked (`BF_TEST_ROUTE`, the mp4 recipes in [test-hooks.md](test-hooks.md)): from
  start_point0 to each of start_point1-7, all seven to the route's end, within 2 m of the point, in
  10.1-24.9 s at 30 fps with the no-skip bit (the first version, at 15 fps and skipping, 10.3-24.2 s). Every route between two start points (#851's review: 240, 45 s each at 30 fps): 220
  reach the end (the grid's first version 216), since #919 the 15 from start_point6, which held the
  player ([maps/rocks-and-boulders.md](../maps/rocks-and-boulders.md) "Out of the wall it starts in"),
  in 5.8-14.8 s, and since #920 the 5 that stuck at a boardwalk ramp, object 120 ("Off the tested
  link"), in 9.1-18.3 s: all 240 did. #986's change to the link test takes 16 one-way links from
  the graph; the shortest way of 10 of the 240 pairs used one (8 of them routes to start_point6), and
  those routes arrive ([verified.md](verified.md)). A seven-bot match's bots plan and walk routes
  over it, where main's found none, and hunt over it (#810, [brain/bots.md](../brain/bots.md);
  [verified.md](verified.md)).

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
* **A route's start isn't tested with the body** (#920). Where a plan leaves the bot's own point out
  (FUN_00041320, play_routes.rs `keep_first`), the straight way from where it stands to the second point
  is tested for walls by the game's corridor and on the ground by #915's `ground_way`, not by moving its
  body along it. 18 of the 80 stucks and set-backs in 35 seven-bot matches came on such a first leg (26
  of 79 before #920); whether the body's test would have refused those ways wasn't looked at.
* **The way on is asked about only as the walk turns** (#920). From there it goes straight at the next
  point from wherever its run takes it: on mp1 BF_TEST_ROUTE's walk from start_point4 to start_point10
  turns right round at h_05f02d07, swings 1.6 m wide and stands against object 70 at (-20.0, -9.3) for
  good, before #920 and since. A bot's run turns no tighter (200 degrees a second): mp8's Supermutant
  stuck so at (-41.0, 26.6), turning round at h_1b4efd5e, on both.
* **The step-up hold doesn't slide** (#986). Where a step up would put the body over CLIMB_SLACK into
  a wall, Reloaded takes the whole step back; the game's sweep moves the body up the ground with its
  move and slides it along whatever it meets (FUN_0012cd10, FUN_00153810), so its walker would go
  past. The link tests keep a link's own line clear of such faces, at their steps (#986), so a
  character more than the 5 cm of slack off its link, or off any link, on any map, can still be put
  back, as at (28.2, -34.8), 0.16 m off mp4's link from (28, -36) to (28, -32), on this build and
  the one before.
* **Bots by the ramp of mp4's object 120** (#920) get stuck till the stuck rule plans their route
  again: 6 stucks on main's build and 10 on #920's within 6 m of it in 62 matches each (seven bots, 3
  minutes; p = 0.46, so no more than chance makes); 8 of the 10 had no hold in the 8 s before, 4 of
  them on a route's first leg (above).
* **The bank at (10.6, -10.2)** (#920, #986). The grid's link up from (12, -12) to (8, -8) is gone,
  only the one down being left, but the face over the bank isn't: a bot whose plan leaves its own
  point out walks a first leg tested on the ground alone (above) and can still climb under it, as
  the walk from (14, -12) did on the build before #986.
* **The trunk east of mp4's start_point6** (#919) holds a player put in its wall at (-3.6, 11.6) or
  (-2.6, 13.0) who walks east, on main and since; the walks off the start point pass it
  ([maps/rocks-and-boulders.md](../maps/rocks-and-boulders.md) "Out of the wall it starts in").
* **Another map's ground.** The grid is made for mp4, the one arena of the game's whose data has no
  walk graph, and was tried there alone. `walk_grid` takes its landing and its test as arguments,
  but nothing was tried on another map: whether the editor's maps (#720) can use it (their ground,
  their seeds, the time it takes on a bigger map, `GRID_MOST`) is open.
