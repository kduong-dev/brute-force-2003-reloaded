# AI navigation: world points and routes (`src/bf/nav.rs`, `src/bin/play_nav.rs`, #334)

*This folder was the page `nav.md`, split into one file per section (#393): the sections are listed under **Sections** at the end of this page, and `../nav.md` is now a pointer to them.*

How the game's AI finds its way: the level's world points as a graph, the route search over it,
where a character's routes start, and how a route is walked. The first slice of #242 (AI
routes, #334) is the shared machinery; since the second (#335) the AI squad's follow and its Move
To walk routes ("The squad on routes" below, `src/bin/play_routes.rs`), steered through the AI's
avoidance since #344 ("The steering", `src/bin/play_avoid.rs`); since the third (#336) the level
characters' goals walk them too ("The enemies on routes", `src/bin/play_goals.rs`); since #383 their
fallback from a target too close walks a route of another kind, the link walk ("The link walk",
`Graph::away`, `src/bin/play_fallback.rs`); since the fourth (#337) a cutscene's 105 walk is the brain's route walk on the
event's points ("The script walks", `src/bin/play_script_walk.rs`). The Move To cursor's filter takes a point's valid bit from the graph
([squad.md](../squad/README.md)). Since #850 a deathmatch arena's graph is pruned and patched as the map
starts: the data's links a character can't walk are left out, and the start points and pieces the
data leaves off are linked in, into the big component or to each other, both on the level's
collision, with walk points of Reloaded's own where the data has none on a way (mp2's ramp, mp7's
west floor; all Reloaded's own, [graph.md](graph.md)); since #851 an arena whose data has no walk
graph (mp4, The Bush) gets one made from its ground first, a grid of points every 4 m (Reloaded's
own too); since #858 its teleporter pads are in it as warps, which a route walks onto and goes on
from where the warp puts its walker (Reloaded's own too). A map made with the map editor has no world
points either: since #720 its graph is made from its finished collision, as it loads and at each start of
play, and the squad, the NPCs and the bots walk it ([made-maps.md](made-maps.md), Reloaded's own).

Everything is read from default.xbe (static, not run): the route request FUN_000416a0, the search
FUN_00059000, the own point's upkeep FUN_0014f860, the walk FUN_00025730 / FUN_00026d80, the
waypoint trigger 0x202c50; every function is in [code-map.md](../code-map/ai.md), "AI". The reading is
`todo/242-ai-routes/leads.md` (the analyst's), with the corrections at the end of this page. take01 of
`todo/242-ai-routes` logs the game's squad routes round a lava pit ("The squad on routes").

**Sections**

* [The graph](graph.md), [the deathmatch arenas' patch (#850, Reloaded's own)](graph.md#the-deathmatch-arenas-patch-850-reloadeds-own), [the teleporter pads (#858, Reloaded's own)](graph.md#the-teleporter-pads-858-reloadeds-own), and [mp4's walk grid (#851, Reloaded's own)](graph.md#mp4s-walk-grid-851-reloadeds-own)
* [Made maps: a walk graph from the map's own collision (#720, Reloaded's own)](made-maps.md)
* [The search (FUN_00059000)](search.md)
* [A route (FUN_000416a0 with FUN_0005a440)](route.md)
* [The own point (FUN_0014f860)](own-point.md)
* [Walking a route (FUN_00025730, FUN_00026d80)](walking-a-route.md)
* [The squad on routes (#335)](squad-on-routes.md)
* [The steering: the AI's avoidance (#344)](steering.md)
* [The door step and the corner hold (#346)](door-step-and-corner-hold.md)
* [The enemies on routes (#336)](enemies-on-routes.md)
* [The link walk: away from a target (#383)](link-walk.md)
* [The script walks: a cutscene's 105 (#337)](script-walks.md)
* [The AI's drop stop, and e05's ramp (#539; the sweep's e05_A0 stall is its case, #563)](ledge-stop.md)
* [Lava](lava.md)
* [Test hooks](test-hooks.md)
* [Verified](verified.md)
* [Not done](not-done.md)
* [Corrections to todo/242's leads](corrections-to-todo-242.md)
