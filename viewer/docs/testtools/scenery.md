*Part of [testtools/](README.md), the former page `testtools.md`.*

* **Scenery** (`play_testscenery.rs`, #185, the first part of the map creation epic #190): any
  level's buildings and static scenery, on the test map or on any level the session is on.
  * Which pieces (`src/bf/pieces.rs`): a level file's `<game-object>` whose object type's
    `<base object-type>` is 2, OT_STATIC_GEOMETRY by the game's OT_ name table (0x3be87c), with
    a mesh archetype. The game fixes such an object's physics bodies and never adds it to the
    world's list of objects that move (FUN_001590a0: types 2, 26 OT_PLATFORM, 31
    OT_WORLDBUTTON). Left out: the types that break (a debris list, h_197caf14: the object
    menu's kind, FUN_00157260; `BF_SCENERY_BREAKS=1` offers them too, as pieces that never break, which a
    map drawn with them needs set again to show them, until #724 places them as breakables; with it, a piece's
    place in its level's list, `<level>:<n>` in the hooks, isn't the usual one) and the doors and gates (a part on a sliding joint, h_fd8f670c:
    they need the door machinery). Every other model a level places has its own element
    (characters, pickups, weapons, liquids (the sloped ones are listed too, #998, below), world
    buttons, platforms, turrets); its other 77
    game-objects are OT_BODY (object-type 0, loose bodies). In the 53 level files: 23,670
    game-objects, 19,671 of them static scenery (3,823 break, 99 are doors), of 675 types; 2
    (mp3) to 80 (m03_b) types a level, 2,412 entries counted level by level.
  * The list: the levels in the level menu's order (the squad deathmatch maps, the deathmatch
    arenas, the missions' zones), each its pieces, the largest first: its type's name (the data
    names none, so the hash), its size across (twice its bounding radius, `h_1ab09530`, about its
    origin), its parts, "no collision" for the few without a collision surface (grass, cables,
    backdrops), and how many its level places ("x11 in its level"). Read when the menu first
    opens, once a session: each level archive up to its objecttypes (its level file, materials,
    objects with their vertices, and objecttypes; not its textures or sounds), on 8 threads, with
    common's types and archetypes first as the game looks them up (FUN_00160da0, the level file's libraries
    "common <level>"). `BF_TOOLS_LOG=1` prints every entry ("sdm_e34:0 h_0baf091a 58 m, 19 parts
    (x1 in its level) arch h_0baf091a").
  * **Sloped liquids** (#998): after its static scenery each level lists its liquids whose surface
    isn't level, which no pool of the map editor's can be: e40's lavafall down its volcano first of
    all. Which (`pieces.rs` `sloped_liquid`): a placed liquid (`<water-lava-flow-object>`) whose
    surface is of the lava's material class, spans more than 0.5 m up and down (the level ones span
    nothing, the sloped ones 39 m and more) and which has a volume to be in. Six rows, all lava
    ([levels/liquids-and-characters.md](../levels/liquids-and-characters.md), "Sloped liquids", lists
    them with their sizes): `h_110dd626` (e40 and sdm_e40), `h_1a2da166` (m04_a) and `h_0124f0dc`
    (m02_a, m02_b and m02_c). Left out: m14_c's ball of chloride `h_1c711b16`, round the whole level with
    no volume, and the surf bands (e05's `h_ece19bac`, e40's and sdm_e40's `h_ecb03551`), level sheets of
    water with neither a liquid class's surface nor a volume. A row and its line are marked with the
    liquid ("h_110dd626  lava", "liquid: lava"), and the editor's search finds them by "liquid" or
    "lava". One is picked, turned, placed, hung in the air and saved as any piece is, with its origin
    where it's put (e40's has its lowest lava 18.1 m over its origin, so on flat ground it hangs until
    it's lowered: `Alt` and Page Down in the editor), and differs in two things:
    * its surface is drawn with its liquid's own materials, each pass (`level_scene::liquid_materials`,
      `spawn_liquid_part`), on its own texture coordinates, along which they scroll: so it flows down
      its slope, at its level's speed, however it's turned. The lava's key colour is the map's key
      light's, as a pool's is (play.rs FLOOR_KEY on the flat test map; a level's own, on a level). The
      see-through copy and the row's picture show it still;
    * its collision isn't solid but the volume of a liquid of its type (`Arena::place_liquid`), read by
      the same queries as a level's: it burns as in its level, and shots and bodies pass through it.
      Where the level gives its surface no volume (e40's crater lake and upper fall) it burns nobody
      there either. Where it runs under a pool's water it still burns, as e40's stream does where it
      runs out under the sea.

    Its splashes and rings show on any map, whatever its level has: their names (h_e5902324, h_0cd00481,
    h_0ec89485) are in the liquid's type, which comes with the piece from its own level's objecttypes,
    and the effects are in the game's one effect library, common's (`effects-common.ale`). Their four
    sounds (a shot's h_0a94d4e9, the splashes' h_1eb5691c and h_ef2c3bf6, the wading step's h_188ca605)
    are only in the 15 lava levels' own sound libraries. They play on a made map because every test and
    edit session, the only way to open one, loads m02_a's and mp7's too (`testmap::load_weapon_data`).

    What e40 puts round its own (its smoke, its lava sounds) are objects of their own, not part of it.

    Known:
    * **The AI keeps out of one only where it lies in a bed**, the ground coming up over its edges, as
      along most of e40's. On flat ground wingmen stop with their feet in it, and through one that hangs
      they walk on; both kill them ([squad/liquids-that-burn.md](../squad/liquids-that-burn.md), "What
      it misses"). An enemy or a bot has the same guard (not tried).
    * It burns where nothing is drawn: its volume reaches 3 to 5 m under its surface, which can't be
      seen from below. Hung in the air, it burns whoever goes that near under it.
    * Under one that hangs, `Arena::liquid_at` (the surface over a place, whatever is between) takes
      everything for in it. An instant shot that passes under it splashes on the surface above, one fired
      from under it doesn't splash, and a hummer's driver gets out there only if no other side is dry
      (play_vehicles.rs `ground_in`). From the code, not tried. What burns, splashes and rings asks for the
      volume (`liquid_inside`) and is right there.
    * One more entry hit and splash for whoever stands in a liquid when the map's pools are made again,
      if the flow was placed after them: the first change of the pools gives both new numbers
      (`Arena::without_pools`), and a body knows the liquid it's in by its number. From the code, not tried.
  * Building a piece: from its own archive, the only data it needs (all 53 checked: its objects,
    materials, textures and collision surfaces; two of common's types placed in five missions
    are built from common.tgz, and 16 texture references in m01_a, m05_a and m05_b are common's).
    A picked piece's archive is read on a thread into a Game of its own (`Game::load_scenery`:
    its objects files whole with their .ivd / .ipn, its materials and its textures, with the
    test map's textures shared), and the piece made from it as its level makes its objects
    (`level_scene::object_parts`, the code `spawn_level` uses: cut-outs, glows, grass lit from
    above, glow decals), lit by the map's lights (on a level, its lamps too), casting no shadow.
  * A piece's origin goes where it's put, as its level places it: on the ground, a building's
    floor is the ground's (what its level sinks into its terrain goes under the floor). The
    wheel turns it about its origin.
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
