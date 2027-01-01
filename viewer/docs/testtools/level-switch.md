*Part of [testtools/](README.md), the former page `testtools.md`.*

* **Level switch**: `AppState::Switching` between the maps. Leaving runs `end_play` (every
  entity the map spawned, its sounds and its collision go, as when Backspace leaves a test session), a loading screen
  shows while the level loads on a thread as the front end loads one, plus the test map's
  weapon data, and `begin_play` starts it. Everything a map starts with is made anew by each
  map's start (the tools' state, `Catalogue`, `AiHits`, the scenery's `PLACED_BOXES`, the
  pickups, the squad, the menus' state); the test session's own state stays: instant kill, the
  lists and the skies made ready. A leak this found is fixed: switching to the flat floor kept
  the last level's `Doors` and `UsePanel` (its gate panels' use prompt). (The rack's guns are
  taken by the swap now, so nothing waits across a switch; each flat-floor start fills the
  rack anew, `Rack`.) The deathmatch
  arenas are played alone, as the front end plays them (by the game's level list, also with
  `--test BF_MAP=<arena>`). A zone with no level file puts up the test map, saying so; one whose
  load fails (an error, or its thread stops without a result, e.g. a panic) is noted and the map
  the switch came from loads instead, then the test map; only if that fails too does the program
  stop, with exit code 1. `BF_TEST_LEVEL_FAIL=<level>[:<times>]` makes that level's load panic, every time or its first
  <times> only, to try it (the front end's loads too: [menu.md](../menu.md), "A map that doesn't
  load").
* Not done: moving and removing placed pieces of scenery (the map editor's selection, #187, refuses
  them: a piece's collision has no object number for #553's moves; #622), the breakable types of the other levels (the scenery menu leaves them out; the object
  menu has sdm_e34's three), the enemy species' own behaviour (#110's sub-issues).
* The clicks (#191, #520): `Tools::click`, made once a frame in `before_input`, is the menus' click:
  in play, a left click with the mouse already captured (not the one that captures it), as before;
  in edit mode a left click in the world. One on the editor's screen (its toolbar, browser and
  status bar) or on the gallery's picture panel is the screen's: `screen_input`
  (play_editor_screen.rs) runs before and takes it off the input. With the squad, sky, music or
  level menu open the menus take no click in the world (their rows are clicked in the browser;
  the product owner's choice). The tools' panel on the right isn't shown in edit mode.
