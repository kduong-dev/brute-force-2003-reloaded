*Part of [levels/](README.md), the former page `levels.md`.*

* A level `<transform>` is a 3 × 3 rotation followed by the position. The rotation's columns are
  the object's axes; read that way, the level's cameras come out level and looking down −z.
* Object types map to mesh archetypes through objecttypes (`mesh-name` beside the type's
  `<base name>`). Material types h_02dca948 and h_1c5f7aab are alpha-tested (grass, fences,
  grates, signs, cables); the rest use texture alpha for shine.
* Material type h_0e7658e4 is the glow shader: a colour texture (its alpha a shine mask) plus a
  glow texture (`h_e01baa40`) drawn as emissive. That's what lights the ceiling light strips in
  Bulgar's buildings and the lava cracks in sdm_m07's and sdm_e13's rock. It used to be treated
  as alpha-tested, which cut the rock into floating dark flakes.
* **Two-sided materials (#781).** A material's `enable-two-sided` constant (h_18954f8d) makes its
  class draw both faces: each class that reads it keeps it in a byte of its own and, when it's
  set, turns culling off (CULLMODE none in the render-state cache's slot +0xf0) before it draws.
  Before #781 the level path drew only the cut-outs and the grass both faces, so a lit material
  with the flag lost the faces turned away from the eye. The PO saw it on m01_a:
  the platforms of the spiral stairwell under the start's round platform (object type
  h_f791011b at 90.3, 129.7, -60.7: the frame of the grate ring at its mid-height, the landing
  and the steps down to the ring at y 114.7, geosets h_1a446afe, h_1699e5e1, h_0d1a0148 and
  h_ebc06e73) have their stored normals pointing down, and seen from above the floor below
  showed through them. Their triangles are wound along those normals, as the floors' are (every
  geoset of the tower: the winding against the stored normals), so in the game too it's the
  two-sided flag that shows them from above. `level_scene::two_sided` reads the flag for the
  three lit classes that have it set in the data, and `material` draws both faces of theirs;
  the far face is lit as the class lights it (`FarFace`):
  * **Color-Specular-Bump** (h_eae6073b, the flag in byte +0x58; 257 of its 2929 materials, on
    40 levels: the stairwell, the arched roof of sdm_e34's and e34's hangar over its open east
    bay, h_0baf091a's part h_1e52dc44 with material h_e0161aa7): its set-up (0x9dee0) turns
    culling off and nothing else, so both faces take the front colours its vertex program 0x18
    lights against the stored normal (the program writes no back colours).
    Both faces are lit by the stored normal: no culling, Bevy's `double_sided` off, as the grass.
    The stairwell's platforms seen from above are lit as they are from below, by the indoor
    pair's ambient and its fill: dark.
  * **Color-Specular** (h_e938eea6, byte +0x59; 194 of 2538, on 42 levels and mp_common: e06's
    and mp4's thatch fringes, m08_a's and m03_a's reeds) and **Color** (h_0eb77796, byte +0x2c;
    one untextured material, h_f5dacc2e, in 44 levels' files and three of mp_common's): their
    set-ups (`FUN_0009c960`, `FUN_00095810`) also turn the Xbox's two-sided lighting on (the
    cache's slot +0x604: render state 0x8d, TWOSIDEDLIGHTING), and their programs (0x19, 2) light
    the back colour against the normal turned round. The far face is lit by the turned normal:
    Bevy's `double_sided` on.
  * The cut-outs (h_02dca948, h_1c5f7aab: 396 and 63 with the flag) are drawn both faces by
    their type, flag or not, as before.
  * The self-lit class (h_f539fe8c) reads the flag too (FUN_0008fd20, `self_lit_blend`), and 41
    of its materials have it: the textured h_f8fdcbd7 in 39 levels' files, and common's
    untextured h_160c3f8b and h_17352565. The level path still culls them: `material` reads
    neither `SelfLit::two_sided` nor a textured one's flag. They belong to #306 (the self-lit
    materials by the game's rule). The models' path (`scene.rs`) draws an untextured one's both
    faces.

  `BF_MAT_LOG=1` prints each material's flag and its reading: `two-sided Some([1.0])
  Some(StoredNormal)` for the stairwell's four, `Some([0.0]) None` for the tower's floors,
  `Some([1.0]) None` for its grate (a cut-out). The code is in the code map
  ([effects-ale.md](../code-map/effects-ale.md): `0x9dee0`, `FUN_0009c960`, `FUN_00095810`, the
  programs `0x3cf548`, `0x3cf840`, `0x3c9f40` and the cache's slot table `0x4069d8`).
  **Not done** (a follow-up): the lamps (point lights, `lamps.wgsl`) work N·L out against the
  normal Bevy hands them, so a Color-Specular or Color far face takes them against the flipped
  normal, where Color-Specular's lamp pass (program 0x50, `FUN_0009cc60`) uses the stored one on
  both faces and Color has no lamp pass (its draw FUN_00095a10 returns at once in it). The
  characters' and weapons' materials (`scene.rs`) aren't changed. **Not
  seen:** no take shows the stairwell or a Color-Specular-Bump far face (the shot is in the
  ticket), so the far faces' look is the code's reading, not a measurement.

  **Verified (#781;** `BF_MUTE=1 BF_BACKGROUND=1`, 30 frames each, this build against main
  4e47c37's, frame 29 compared): m01_a with `BF_TEST_GOTO=90.3,-60.7,90.3,-60.7,131` and
  `BF_VIEW_AT="90.28,127.0,-53.66,-90,-30"` (and `"90.28,127.0,-67.66,90,-30"`), from over the
  grate ring looking down the stairwell: main shows the tower's wooden wall and floor through
  the ring where the platforms are, this build draws them (their wood texture, dark under the
  indoor ambient). From the bottom ring looking up (`"90.28,116.4,-53.66,-90,35"`) the two are
  the same: the platforms' lower faces were drawn before. Regressions: sdm_e34
  (`BF_TEST_GOTO=-50,15.4,-50,15.4 BF_VIEW_AT="-53,36,15.4,90,-12"`) now shows the underside of
  the hangar's arched roof over the camera (lit as its top) where main showed the sky through
  it, and from farther off
  (`"-33,40,15.4,90,-15"`) only that roof differs (1845 pixels); e34 the same roof (and the
  hangar's dark ceiling from #126 take17's spot, `BF_TEST_GOTO=-59.61,6.86,-60.42,5.03
  BF_TEST_GO_AT=100 BF_CAMERA_PITCH=1.4`, is unchanged and matches the take); m08_a's reeds
  (`BF_TEST_GOTO=0.5,99.7,0.5,99.7 BF_VIEW_AT="-1.2,23.3,99.7,90,-25"`) show the leaves turned
  away from the eye, darker; e06's hut (`BF_TEST_GOTO=89,-27.5,89,-27.5
  BF_VIEW_AT="86,27.5,-27.5,90,-12"`) differs only in its thatch fringe (258 pixels); the tutorial
  (`BF_TEST_GOTO=-46,22.9,-46,22.9 BF_VIEW_AT="-49,19.5,22.9,90,-12"`) and sdm_e34 at the
  hangar compound's origin looking up (`BF_TEST_GOTO=-73,15.4,-73,15.4
  BF_VIEW_AT="-73,31.5,15.4,90,50"`) are identical to main's.
