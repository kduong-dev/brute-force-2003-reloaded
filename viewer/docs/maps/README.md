# Playing on a map

*This folder was the page `maps.md`, split into one file per section (#393): the sections are listed under **Sections** at the end of this page, and `../maps.md` is now a pointer to them.*

`bf_play` now runs on Battle of Bulgar by default (`BF_MAP=<level>` picks another level,
`BF_MAP=flat` brings back the checkered test floor, `BF_START=<n>` picks a start point,
`BF_TEST_GOTO=x,z,x2,z2[,y]` starts the player at one point (on the floor below height y if
given, e.g. a roof; with no floor below it, on the steep face there if there's one, #264;
without y on the terrain, or where there's none on the highest floor, #292; kept on the levels
whose spawn-triggers place the squad, #292) and runs them toward another from 1 s on (`BF_TEST_GO_AT=<s>` sets off at
that time instead: #35 take08's dash after standing 4 s, skills.md), or stands still when both
points are the same. It turns the camera of **whoever is controlled** toward the goal every frame
(`autopilot`, play.rs: `cam_yaw` from the character's own position, or 0 when it stands), so after a
hand-over the new character's camera is turned to the goal one frame after the cut, which lands
behind it along its own facing (`clear_follow_yaw`): the picture then turns by the angle between the
new character's facing and the way to the goal, 180 degrees where the goal is behind it (#265's review
saw it at every marine cut on the tutorial, whose marines face 150 degrees as the V-squad script left
them: `BF_TEST_GOTO=-16.2,-90,-16.2,-85.3` puts Tex's spot, south-east of them, behind each; with the
goal `-16.2,-90,-28,-64.4` the turn is 5 degrees at Cogburn's cut and more at the others). That odd frame is the hook's, not the cut's:
`BF_TEST_GOTO_LOOK_UNTIL=<s>` (#265) turns the camera toward the goal only until that time and leaves
it after, so the cut's view stays (the new character then runs along its facing, the stick being the
camera's, not toward the goal): with `BF_TEST_GOTO_LOOK_UNTIL=2` the tutorial's three marine cuts
(`BF_TEST_VB` and `BF_TEST_COMMAND`, hints.md and squad/squad-command-menu.md) have no turn after them. Without it, give a hand-over recipe a
goal in the new character's facing;
`BF_FIND_STEEP=1` lists slide surfaces steeper than 50° and ledges with a drop of more than 6 m,
then exits; `BF_FIND_BODIES=1` lists the collision bodies (size, closed or open, twinned, how
many faces face into the body; blockers and hinters, a placed object's object-type, its faces by
the way they face) and exits, `BF_FIND_BODIES=b<n>` lists body n's triangles (#292);
`BF_FIND_HOLES=1` or `=<file>.ppm` scans the map for holes in its collision and for the hinters'
walls and exits (#292, "Holes" below); `BF_FIND_HINTER=1` scans the terrain's extent every half
metre for the spots where a character's floor or flank (one over its floor by more than a
step) isn't the same for the AI and the player (a hinter's faces, #341) and exits; `BF_COLLISION_CHECK=1` counts the collision surfaces the
map uses (terrain blocks, blockers, hinters, placed objects' parts) that aren't the map's own
and exits (#338, "Which level's shapes" below); `BF_HELD_LOG=1` prints what stops the controlled
character's move (#292); `BF_INSIDE_LOG=1` prints a character in a rock and one taken out (#285);
`BF_SLIDE_LOG=1` prints slides, falls and landings; `BF_ALE_LOG=1` prints particle emission;
`BF_ALE_DUMP=<effect name>` prints each particle that effect makes as it's born (where, how high
above its effect, its velocity and life: "Placed effect objects", #290);
`BF_NO_IDLE_FX=1` leaves out the power-ups' effects; `BF_NO_PLACED_FX=1` the level's placed
effect objects, `BF_PLACED_FX_VARIANTS=1` starts the ones held out (the held-out effects of a
spawn-trigger's copy too, #631), `BF_LEVEL_DUMP=1` lists
them):

**Sections**

* [Spawning, and the level's triggers](spawning-and-triggers.md)
* [Collision: where the surfaces come from, which level's shapes (#338), material, standing](collision.md)
* [Steep ground with no floor under it (#264): the ledge grace, the fall, the face](steep-ground.md)
* [Rocks and boulders (#285)](rocks-and-boulders.md)
* [Blockers and hinters (#292, #341)](blockers-and-hinters.md)
* [Holes (#292, #296): the game's rule found, not applied](holes.md)
* [Collision: test hooks (#292), what was checked, what isn't solid, the fallback](collision-test-hooks-and-checks.md)
* [Moving objects (#553): collision, blocker and shots where the object is, the carry, `BF_TEST_MOVE_OBJECT`](moving-objects.md)
* [The Atlas, the troop ship with rooms inside (#983, its first part): placed in the map editor (#1016) or parked by `BF_TROOP_SHIP`, its rooms and furniture, light, collision and cameras, who fits, `BF_TEST_SHIP_WALK`, and how another ship is given rooms (`ship_rooms.rs`)](troop-ship.md)
* [The Phoenix (#982): the wreck of e40 and e06 made whole again, placed in the map editor (#1016) or parked by `BF_PHOENIX`, its cabin, cockpit and hold, who fits, its guns, rocket pods, engine flames and lift jets, its wreck, what differs from the design](phoenix.md)
* [Doors and gates (#261, #262, #486)](doors-and-gates.md)
* [Gates, their wall panels and consoles (#262)](gates-wall-panels-and-consoles.md)
* [HUD text, the movement constants from default.xbe, sliding](hud-text-movement-and-sliding.md)
* [Music](music.md)
* [Shots: each weapon's effects](shots.md)
* [Look (the game's lighting), power-ups](look-and-power-ups.md)
* [ALE blends (#228), particle facing (#286), the effects the triggers make](ale-blends-and-particle-facing.md)
* [Placed effect objects (#258)](placed-effect-objects.md)
* [Pickups, compound joints and the nested compounds placed through their whole joint chains (#483), winding, the gate and texture address modes, invisible or glowing materials, hits](objects-and-materials.md)
