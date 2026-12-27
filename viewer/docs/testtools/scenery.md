*Part of [testtools/](README.md), the former page `testtools.md`.*

* **Scenery** (`play_testscenery.rs`, #185, the first part of the map creation epic #190): any
  level's buildings and static scenery, on the test map or on any level the session is on.
  * Which pieces (`src/bf/pieces.rs`): a level file's `<game-object>` whose object type's
    `<base object-type>` is 2, OT_STATIC_GEOMETRY by the game's OT_ name table (0x3be87c), with
    a mesh archetype. The game fixes such an object's physics bodies and never adds it to the
    world's list of objects that move (FUN_001590a0: types 2, 26 OT_PLATFORM, 31
    OT_WORLDBUTTON). Left out: the types that break (a debris list, h_197caf14: the object
    menu's kind, FUN_00157260). The doors and gates are listed with the rest (#1001, "Doors and
    gates" below); the one other type with a sliding part, h_00629a1b (417 m across, placed 5
    times in m01_a, m01_b and m05_y), stays left out, as it was. Every other model a level places
    has its own element (characters, pickups, weapons, liquids, world buttons, platforms,
    turrets); its other 77 game-objects are OT_BODY (object-type 0, loose bodies). In the 53
    level files: 23,670 game-objects, 19,765 of them offered here (3,823 break, 5 are
    h_00629a1b), of 680 types; 2 (mp3) to 82 (m03_b) types a level, 2,447 entries counted level by
    level.
  * **Doors and gates** (#1001). A door's piece stands still like any scenery, shut or open. No
    attribute flags a door, so `bf/pieces.rs` reads it from what the parts do: a type that isn't
    used (a reticule action, h_e92285dc, of 0: of these only the special-use panel h_effacfe2 has
    another), an archetype with a part on a sliding joint (h_fd8f670c), or on a transform joint or
    a hinge while an anim-trigger of the level plays an object of the type once (a door opens and
    closes, a prop only loops: `level_scene::Played`), and a clip of the level's animation set that
    moves a part on its root. A level that places a door and never plays it takes the pose of one
    that does (m14_c's iris h_e509629f, m01_a's and sdm_e10's h_0d8aa8f7, sdm_e10's hinge
    h_1e50b5e0, m05_y's h_fda9208e, sdm_m07's copy of m07_c's dome). In the data: the door survey's
    13 types and m07_c's dome, 71 entries and 205 placements, of which the sliding types' 35
    entries and 94 placements are new to the list.
    * Open is where the clip ends (`level_scene::open_pose`): a sliding leaf its float channel's
      last value along its joint's axis, a part on a transform joint or a hinge its channel's last
      key, as the level's anim-trigger leaves it (FUN_00204bb0, FUN_00234f90). Shut is as placed,
      the joint's rest. The collision is the parts' surfaces where they're drawn
      (`arena::posed_physics_tris`).
    * The editor's browser lists the doors and gates together, first, under "Doors and gates" (the
      product owner's request, #1001), the first of its groups since #1024, where each different one
      stands once under its name; each level's list has them too ("The browser's groups" below). Every
      piece with an open pose says "opens" in the menu's line and is searched by it in the browser. Three
      things with a door aren't doors (`NOT_DOORS`, Reloaded's own choice): e10's 55 m dropship
      h_1e50b5e0, whose ramp is its door, m07's 55 m dome h_0942805a and the wooden hut h_0d8aa8f7. They
      are listed with the ships and the buildings and open as any door does. With the doors stand nine
      types that only stand one way (`Piece::is_door`, `STILL_DOORS`): the data names almost none, so m09's
      blade doors h_1a4f0280, h_084163ac and h_13483216 (maps/doors-and-gates.md) and, picked by eye,
      m01's and m05's wooden door h_f0878caa and the Shrike round hatches h_16c3f73b and h_f25ad02d,
      which close tunnel mouths; then (#1024, whose groups list them with the doors) the door frames
      h_13097dbf and h_f95eb6e5 (m01's and m05's wooden ones) and h_e53d6ce1 (the Shrike's round one),
      which have no leaf. The metal wall panels h_1f45a80b and h_f8803ac5 look like gates and aren't listed
      there: the levels line them up as fences. For a still one the menu offers no Door button, and C says it
      can't stand open.
    * C (in edit mode: in play C is the dodge) or the `Door (C)` button sets whether the next one
      goes in open: shut unless asked (Reloaded's own choice: the levels' doors start shut), and the
      see-through copy shows which. It stays set while other pieces are picked, but only a piece that
      can stand open goes in open and is saved so. One already placed is opened and shut with the
      selection ([editor.md](../editor.md), "A door's open and shut"), and a map file saves it
      (`pose`).
    * **Its height** (`Piece::lift`). A door's origin often isn't on its floor: the iris and the
      blade doors have it 4.2 m over theirs, the shutter 4 m, the wooden door 2.4 m, the craft gate
      1.91 m, the small gate 1 to 1.3 m, and the levels sink gates into their ground (the palisade by
      0.1 to 2.6 m). The scan measures it in each level (`bf/pieces.rs` `door_lifts`): at each of a
      level's placements of the type, how far the origin stands over the floor under the middle of its
      moving parts (of all of them, for a still door), along the way through: at the middle, then half
      a metre and a metre either side, the first with a floor no higher than the parts' middle. The
      floor is the level's there (its terrain, its static scenery and its blockers, the door's own left
      out, none more than 12 m under the parts), or the door's own sill where that's more than a step
      (0.5 m) over the level's, or where the level has none (the measure is Reloaded's own). A level's
      entry takes the middle (median) of its placements; one whose placements have no floor under them
      takes the levels' of its type. A new one goes in with its origin that high over the floor it's put
      on, so it stands as in its level (open can be walked through, shut blocks), the see-through copy
      shows it there, and its lowest point, where the selection looks for its ground, is that much under
      its origin. A level's own door the level never works (no part of it slides and no anim-trigger
      plays or loops it: m14_c's iris, the Shrike round hatches) copies as its list entry's piece and
      takes that lift; one it works, a gate or one of m09's blade doors, isn't copied ("no tool makes
      a ..."). A map file has it (`lift`, [editor.md](../editor.md)); a map from before it (0.2.1's)
      reads 0, so no door placed already moves. The scan costs about 0.1 s more (1.1 s with the
      lifts, 8 threads).

      | type | what | lift by level (m) |
      |---|---|---|
      | h_01ea42aa | shutter | e10 3.97, m08_a 4.01, m08_b 3.97, mp8 4.0, sdm_e10 3.97 |
      | h_0792d16a | big gate | e16 -0.26, e23 -0.28, e34 -0.36, m03_b -0.38, m03_c -0.18, m08_a 0.03, m08_b -0.05, sdm_e34 0.0, sdm_m03 -0.38, tutorial -0.17 |
      | h_09f42ad8 | slide door | -0.03 to 0.13 |
      | h_e445003a | door | -0.09 |
      | h_e7fb17bb | door | -0.03 to 0.15 |
      | h_0fb9cdec | Shrike gate | m09_a -0.87, m09_b -1.09, m09_c -1.6, m09_x -1.04, m14_a 0.03, m14_b 0.03, m14_c 0.29, m14_d -0.38 |
      | h_e509629f | Shrike iris | m09_a 4.18, m09_b 4.2, m09_c 4.21, m09_x 4.22, m14_b 4.2, m14_c 4.26 |
      | h_f3e9087e | small gate | e01 1.02, e16 1.02, e23 1.33, m08_b 1.17 |
      | h_f3e957e1 | palisade | e06 -0.36, m05_a -0.89, m05_c -0.59, m05_d -1.25, m05_x -0.93 |
      | h_f8f66fa8 | craft gate | m01_a 1.91 |
      | h_fda9208e | m01's tree hatch | 0.0 to 0.01 |
      | h_1a4f0280, h_084163ac, h_13483216 | blade doors (still) | 4.13 to 4.2 |
      | h_f0878caa | wooden door (still) | 2.38 to 2.4 |
      | h_16c3f73b, h_f25ad02d | round hatches (still) | 4.1 to 4.22 |
      | h_13097dbf, h_f95eb6e5 | wooden door frames (still, #1024) | m01_a, m01_b 2.38 to 2.4, m05_b, m05_y 2.4 |
      | h_e53d6ce1 | Shrike round door frame (still, #1024) | m09_c, m09_x, m14_b, m14_c 4.2 |

      (A frame in a map saved before #1024 has no `lift`, so it stays where it was.)

      The palisade's and the Shrike gate's placements differ by metres, as their levels sink them to
      fit the ground; a level's own middle is taken. The three things with a door (`NOT_DOORS`) have no
      lift and go in as before, their origin on the floor: e10's dropship stands in its level with its
      origin under the ground, which a 55 m ship on open ground can't, and the dome's and the hut's
      floors are at their origins (the dome's own, its terrain cut out under it).
    * The openings, open, from their collision (m, measured by rays along the passage):
      h_0792d16a (e16's gates, 15.9 x 14.1 m, 6 deep) two passages 6.0 wide by 3.65 high, either
      side of a 1 m centre post; h_f3e9087e (the low barrier gate, m08_b's and e16's) 7.1 wide and
      open above, the leaf sunk into the ground (shut, a 1.75 m wall); the Shrike gate h_0fb9cdec
      4.3 wide (3.6 at 0.6 m up, where the frame juts in) by 5.9 high; the Shrike iris h_e509629f a
      4.4 m radius circle about its origin (stood its lift over the floor, the circle's lowest point
      is at the floor); h_09f42ad8, h_e7fb17bb doors 3.0 x 3.2, too narrow for a hummer (3.45 wide).
    * Verified (#1001): `bf::pieces` tests (the open poses are the ends of the clips, only doors
      open and they open wherever they stand, an open door's collision moves with its leaves). In
      the game, with `BF_CAPTURE`, h_0792d16a set beside e16's own, open and shut, and on the flat
      map h_f3e9087e, h_0fb9cdec, h_e509629f and a gate turned a quarter: a character and a hummer
      go through the open ones and stop at the shut ones' leaves, a shot passes the one and hits the
      other. A map with a door's `pose` saves and loads; m08_a, the tutorial and e16 with its own
      gate opened give frames identical to 0.2.1's, and `BF_SCHEDULE_DUMP` is unchanged. A shut
      gate selected and opened (`BF_EDITOR_EDIT=<s>,door,open`) lets the pointer through its passage
      and, undone, meets it at the leaf again.
    * Verified (the category): the browser shows "Doors and gates" first, folded until the pick is
      in it; a gate picked there has the `Door (C)` button, a blade door and a piece that's no door
      have none, and C on the blade door says it can't stand open; the search "doors" finds 86
      rows (64 that open, 22 that don't), and "opens" finds 71 (those 64 and the seven of the
      three things with a door). A gate placed open and then a wall, saved, make a file with one
      `pose`.
    * Verified (the height, #1001): tests for the lift of each type in a level (every door has one,
      nothing else does), the floor it's measured from on made-up floors, the median, the map file's
      `lift` and a door's lowest point. In the game, with `BF_CAPTURE`: each type put down with one
      click where its level's own door stood, that one deleted (`BF_TEST_SCENERY`, the pointer on the
      doorway's floor), stands as the level's does, shut and open, the shutter, big gate, slide doors,
      craft gate, Shrike gate and iris to 2 cm; the palisade takes its level's middle, 0.87 m over its
      deepest gate (the one compared). The small gate (its floor is its own sill), m01's tree hatch (its
      leaf 14.8 m from its origin), the dome and the ramp were shot on the flat floor instead. Saved and
      walked from the floor (`BF_TEST_GOTO`, `BF_MOVE_LOG`), every open one lets a character through
      where it stops them shut (the craft gate's opening is 2.5 m off its middle; at floor height, as
      before this, nobody got through). The ramp walks as before: under it shut, up it open. On a hill
      the shutter goes in 4.01 m over the slope and follows the ground lowered under it; moved, turned,
      raised, copied, pasted, duplicated, opened, undone, redone, sunk and dropped, it keeps its lift,
      and the map saved, loaded and saved again is the same byte for byte. A map 0.2.1 saved loads and
      saves byte for byte the same, and 0.2.1 opens a new map with the doors where they are.
  * The list: the doors and gates first (above), then the levels in the level menu's order (the squad deathmatch maps, the deathmatch
    arenas, the missions' zones), each its pieces, the largest first. That is the editor's browser's order,
    which has its other groups after the doors and gates ("The browser's groups" below); the play menu
    (`\`) goes by level only, and shows each piece by its type's hash (the data names almost none), its size
    across (twice its bounding radius, `h_1ab09530`, about its origin), its parts, "opens", "no collision"
    for the few without a collision surface (grass, cables, backdrops), and how many its level places
    ("x11 in its level"). Under its level in the browser a piece is shown by its name (the hash for one
    without) with its size (the drawn model's longest side, from the groups' table; else as the menu's),
    the largest first by it, and searched by its type and archetype, "x11", "no collision" and "opens".
    Read when the menu first opens, once a session: each level archive up to its objecttypes (its level
    file, objects and objecttypes; not its models, textures or sounds), on 8 threads, with common's types
    and archetypes first as the game looks them up (FUN_00160da0, the level file's libraries
    "common <level>"). `BF_TOOLS_LOG=1` prints every entry ("sdm_e34:0 h_0baf091a 58 m, 19 parts
    (x1 in its level) arch h_0baf091a"), then each group's row and what it puts down ("  Buildings: Large
    hall, can be entered = m08_a:h_0baf091a (3 listed)").
  * **The browser's groups** (#1024). The data names almost none of its types and marks no kinds (all of
    these are object-type 2), so the names and the 14 groups are ours, the product owner's approved table of
    the pieces: `src/bf/scenery_groups.tsv` (hashes, our words and figures), read by `src/bf/groups.rs`.
    Three ships have the names the game's files or its developers give them ("Shrike spaceship", its rear
    half and "Ship X"), which the product owner keeps (2026-12-26). The table has 785 lines, one for each
    type but the one without a name, in the order the list shows them: the group, the name, `same_as`,
    `row_level`, the drawn model's longest side, its planet, and how sure the name is and why.
    * The groups, in order: "Doors and gates" (`DOORS_CATEGORY`), Buildings, Walls and fences, "Crates,
      barrels and cover", "Bridges, ramps and platforms", Rooms and tunnels, "Towers, pipes and
      machines", "Temples, statues and carvings", "Furniture, lamps and consoles", "Ships, vehicles and
      wrecks", "Rocks, ice and lava", Trees and logs, Plants and grass, Bodies and bones.
    * A row is a different piece: a type whose line has a `same_as` (58: the same model and collision
      under another hash, or one stored a little apart; 17 of them alike only as Reloaded draws them
      today, without the game's collision-type, draw distance and grass tint) stands in that type's row.
    * The table has 727 rows. A row whose type the scan doesn't list doesn't show (the types that break,
      #724's, among them), and comes by itself once it does.
    * A row puts down its `row_level`'s piece, the level chosen for its light and, for a door, its height,
      else the first level's that has it; a map file holds that level and type, as for any piece, and loads
      as before. A group's row is searched by its name, its group, each level that has it (its zone and
      title), its planet, its types' and archetypes' hashes, "opens" and "no collision".
    * The one type without a name, h_e53f7cb9 (m04_a, m07_a and m07_c: its material is in no archive, so
      nothing is drawn), is under its levels by its hash. A level can list two types under one name (a
      double and its own), so the note under the list gives the pick's hash and level.
    * `Table::rows` takes what's there by hash, so the Objects tab can be grouped the same way (#1025).
    * Verified (#1024): tests that every row puts down its line's type in its line's level and that a map
      file naming them makes that piece again, that each listed type has one row but h_e53f7cb9's hash,
      that the names differ, that the search finds every piece by its name, group, level and hash, and
      what the made-up lists' rows say (`browser_tests`, `bf::groups`). In
      the game (`--edit` on the flat map, `BF_CAPTURE`): the browser shows the 14 groups folded with their
      counts, then the levels; "Doors and gates" and "Buildings" opened list names and sizes;
      "wooden door frame" matches 10 rows (both frames in their group and under m01's and m05's levels), a
      hash the group's row and its levels'; Down steps through the rows and a click on a level's row keeps
      the highlight there. A frame and the small gate picked from their group rows go in 2.4 and 1.02 m over
      the floor and are saved as m05_y's and e16's. A map the build before saved (a hall, an open gate, a
      tree, a frame, a blade door and the unnamed piece) loads with the same placements, its pictures as
      that build's but for what differs between two loads of that build.
  * Building a piece: from its own archive, the only data it needs (all 53 checked: its objects,
    materials, textures and collision surfaces; two of common's types placed in five missions
    are built from common.tgz, and 16 texture references in m01_a, m05_a and m05_b are common's).
    A picked piece's archive is read on a thread into a Game of its own (`Game::load_scenery`:
    its objects files whole with their .ivd / .ipn, its materials and its textures, with the
    test map's textures shared), and the piece made from it as its level makes its objects
    (`level_scene::object_parts`, the code `spawn_level` uses: cut-outs, glows, grass lit from
    above, glow decals), lit by the map's lights (on a level, its lamps too), casting no shadow.
  * A piece's origin goes where it's put, as its level places it: on the ground, a building's
    floor is the ground's (what its level sinks into its terrain goes under the floor). A door's
    goes its lift over the floor ("Its height" above). The wheel turns it about its origin.
  * Collision: its parts' collision surfaces (`arena::physics_tris`) are added to the map's
    arena, solid like its own placed objects (`Arena::place`: the arena is copied with them
    added, as it's shared read-only; 7-12 ms on m09_b's 149,166 triangles, none for a piece
    without collision; moving a level's object copies nothing: the arena keeps its triangles
    beside the cells, [maps/moving-objects.md](../maps/moving-objects.md), #553). The squad stands
    on it and is pushed out of its walls; shots,
    grenades, missiles, the crosshair and the AI's sight meet it. One with no collision surface
    is walked and shot through, as in its level.
  * The flat floor has no arena: the first piece with collision put on it gives it one
    (`Arena::flat`) of its ground, a plane at the floor's height under every point (terrain,
    material 0). Its pillars
    and the boxes of the breakables the object menu put down stay its own (`ray_hit`,
    `hit_normal`, `pillars` keep them on that arena). Before a piece is placed nothing changes;
    after, the floor's code paths are the arena's, which on flat ground give the same (the NPC
    run below: the same combat log, the same frames). What does change: the follow camera stays
    out of the pieces and above the ground, as on a level.
  * Memory: one archive's data is held at a time (the one a piece was last built from, 4-16
    MB: dropped when another's is loaded), and the pieces built: every placed one, and at most 6
    others (`KEEP_UNPLACED`), the least recently picked dropped first with their meshes and
    materials. A map switch drops them all (the menu's state is a map's); the list is the
    session's.
  * Hooks wait for what they need: a pick or a placement made before the list is in waits for
    it, and a placement for its piece to be built (placed the frame it is).
