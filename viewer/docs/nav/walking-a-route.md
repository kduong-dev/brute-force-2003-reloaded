*Part of [nav/](README.md), the former page `nav.md`.*

## Walking a route (FUN_00025730, FUN_00026d80)

A route is started (FUN_00025730): its first entry the target, its last point marked as a
destination; a character standing on a jump's take-off (kind 0x1a) whose route starts at a
landing (0x1b / 0x1c) gets its own point put first, so the jump is made. Then each update
(`Walker::step`):

1. **The target** is the current entry's position; **the radius** the caller's (2.0 m: the
   follow, MOVE_OUT, PATROL and RETURN_HOME all pass it), at most 0.6 at the corner point (step
   3), then the point's own h_e6564e8a when that's over 0 and the radius over 0.5 (so a point
   with its own radius keeps it at a corner too), at most 1.0 inside one of the level's prisms
   (brain+0x3c4 bit 10).
2. **Reached**: within the radius across (x, z); under 1 m also when the character passed beside
   it (FUN_00025870: within the radius of the line it moved along since its last update, short of
   its end; a point behind it counts at any distance, the game's test having no lower bound).
3. **The corner rule**: reached at a point that isn't a door's or a jump's, with a radius over
   0.7, the corridor from the character (at the point's height + 0.08) to the next point (+ 0.08)
   blocked: the point is the corner point and the walk goes on toward it, which brings the
   radius to 0.6 (or keeps the point's own), so it closes on the corner before it turns. A
   deathmatch bot is held to a point the same way where the straight way on from where it stands
   isn't walkable on the ground, until it is within 0.6 m of the point (#915, Reloaded's own:
   play_routes.rs `hold_corner`, after the step). It is asked at every reach from further off than
   that, step 2's pass beside a point and a point's own radius included. And where walls would hold a
   bot's body on its way from where it stands to the next point, and none does from the point itself,
   it goes on to the point, past the 0.6 m too, till the way on is clear of them from where it stands
   (#920, Reloaded's own: play_routes.rs `hold_to_link`): the game turns within 0.6 m whatever is in
   the way, off the link that was tested ([graph.md](graph.md#mp4s-walk-grid-851-reloadeds-own), "Off
   the tested link"). Only while it comes nearer to the point: one behind it, as step 2's pass counts
   one at any distance, it leaves behind.
4. **The point is reached**: its kind's own step is the caller's (doors FUN_00026820, patrol
   points FUN_00026940, jumps FUN_00026520 / FUN_000267b0: `Step::reached` reports the kind). The
   squad's routes take the door step since #346 ("The door step" below).
5. **The next entry** is the target; **the look-ahead skip**: when it's a plain world point
   (kind 0) without bit 4 and the one after it has no bit 4 either, and the corridor from the
   character (at the reached point's height) to that one is clear, the walk goes to it at once,
   the skipped point kept (route+0x24). This update's target stays the skipped one's. A deathmatch
   bot's skip is taken back where the straight way on from where it stands isn't walkable on the
   ground (#915, Reloaded's own: play_routes.rs `keep_skipped`, play_nav.rs `ground_way`;
   [brain/bots.md](../brain/bots.md#stuck-at-ledges-and-deck-edges-915)), or since #920 its body
   doesn't get along it (`body_on`).
6. **Past the end**: the last point's destination bit cleared, the route reset; the walk is over.

**A teleporter pad's entry** (#858, Reloaded's own: only a deathmatch arena's graph has one,
[graph.md](graph.md#the-teleporter-pads-858-reloadeds-own)): with an entry after it, it is
reached once the character stands within PAD_ARRIVE (3 m, 3D) of that entry's place, where the
plate's warp put it, and not by the radius, however near the plate's middle it stands; there is no
pass test and no corner rule there, and the look-ahead skip never skips one. The walk goes onto the
plate, its middle the target, till the warp takes it, then on from the pair's point. Since #858's
review the wait is bounded (`PadWait`, Reloaded's own): 1 s on the plate without the warp (a plate
the pair's warp turned off, which sends a character it counted in then no ENTER once it's on again),
or 0.25 s where the walk comes to the entry with its character on the plate already (#944),
the walk steps off toward the entry before or the nearest of the pad's point's links out, to 0.5 m past the
plate (#944), and 0.3 s off it, back on. Not off in 2 s, it tries the next of those points, and after 8 s in all
it gives the pad up and is over (#944). `Step::pad` reports each turn. The step takes the caller's clock (`now`) for it, and
a new walk that starts at the same entry takes the wait over (`Walker::pad_kept`, `keep_pad`). A
pad's entry that is the next entry or the one after (the catch-up's window) is reached by its warp
the same way, before the current entry is (`Step::ahead`): a plate the walk hadn't come to warped
the character. On an arena the corner rule and the look-ahead skip also refuse a line from the
character over a pad's plate (`Graph::crosses_plate`), but for the plate of a pad the route takes
next: the corner rule holds the character to 0.6 m of the point, the skip isn't taken
([graph.md](graph.md#the-teleporter-pads-858-reloadeds-own)). A deathmatch bot's walk goes round such a plate wherever it
stands, and stops at it as at an edge (#944, there, "A bot's straight ways"); with no way round it goes by the pad (there, "A bot behind a pad").

**On a made map** (#720, Reloaded's own, [made-maps.md](made-maps.md)) everyone the AI steers walks by the rules
above that say "a deathmatch bot" (`routes::bot`): its points were placed by nobody who kept them clear of a drop or a
liquid. Its points don't carry bit 4, so the look-ahead skip may pass one, asked of the ground and of the body as a
bot's is. And steps 3 and 5, as the plan's first drop ([route.md](route.md)), ask the map's own ground whether the way on
is open (`Graph::way_open`: the floor goes on straight to the next point), not the corridor: its links have the body's
0.4 m of room, not the corridor's 0.8. A corner holds the character till that way is open from where it has come to, not
to 0.6 m of the point. And a turn wider than the ground there is walked (play_routes.rs `walk_turn`), as is the turn back
of one that has come off that ground.

The steering is the caller's: in the game the AI steers for the target through its avoidance
(FUN_000255d0) and its move (FUN_0004d970); the squad's since #344 ("The steering" below).
