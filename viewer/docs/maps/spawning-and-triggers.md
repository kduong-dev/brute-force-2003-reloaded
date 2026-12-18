*Part of [maps/](README.md), the former page `maps.md`.*

* **Spawning.** You start at the level's start point. Points 0–3 are one squad's spawn on the
  hill, 4–7 the other's, and 9 is in the base. On a squad deathmatch map the list's first eight
  are `start_point00`-`03` and `start_point10`-`13`, the two teams' (the game starts member M of
  team T on `start_point<T><M>`), and an mp map's `start_point0`-`15` are a deathmatch's, spread
  over the arena: where a match's squads start is [menu.md](../menu.md), "Where the squads start"
  (#792).
  A level whose spawn-triggers spawn the squad (the
  tutorial, e40) starts each member on the ground under its own spawn-trigger, and one that
  places the squad in the world (m09_a) at its placements, each with its template's weapons and
  ammo ([triggers.md](../triggers/spawn-triggers.md), "Spawn-triggers", #102).
* **The level's triggers** run: detectors, routers, timers, calculators, spawn-triggers, the
  doors' anim-triggers, destroyers ([triggers.md](../triggers/README.md), #220).
