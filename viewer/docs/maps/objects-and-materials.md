*Part of [maps/](README.md), the former page `maps.md`.*

* **Pickups.** They're stored at their spawn height in the level file; they now settle onto the
  floor below.
* **Compound joints.** A compound object's joints carry a rotation (a w-x-y-z quaternion),
  applied to the part (the wall sets turn pieces by 90° and 180°). A part sits in its parent
  part's frame where its joint puts it, and its parent in its own parent's, up to the root part
  (`WeaponModel::load`, FUN_00234f90 per joint, parents first: FUN_0025f3b0 and FUN_002368d0; every
  joint's value 0 at rest, FUN_00235c00): a fixed or transform joint at its child-point, a hinge
  turned about its axis with its child-point on its parent-point, a quaternion (ball) joint at its
  parent-point, a vector joint at its child-point; the rotation turns the part about its own
  origin. 118 of the 225 compounds the levels define have fixed joints with non-zero
  child-points (Bulgar's `h_0baf091a`, hangar and bunk rooms of 19 pieces, has them on 13 of its
  18 joints; so have the dish and the AA gun below), and only this reading puts every piece of
  that hangar inside the building: read as parent-point − rotation × child-point, its roof bays
  landed outside the hangar and its turned bunks went through the walls (issue #12). Until #483 each part
  was put one level deep, at parent-point + child-point in the model's frame whatever it hung
  from; that is the chain's answer for every joint on the root part, which is every joint of the
  225 compounds the levels define but those of 35 (a fixed or transform joint's parent-point is 0,
  a hinge's child-point is 0 and its limits take in 0, a sliding joint's child-point is 0: the
  scan is `a_joint_on_the_root_is_where_it_always_was`'s premise, and the maps without a nested
  compound are frame for frame the same as before). The 35 are the 31 skeletons of the character
  types (quaternion and vector joints, no mesh at all, so nothing is drawn), the two turret models
  (#475), m09_b's AA gun h_0849d1d8 and m08_b's dish h_0f478d1c (#483): see "Nested compounds"
  below. `BF_OVERLAP_LOG=1` (bf_level) lists large objects whose boxes overlap much.
* **Nested compounds** (#483). Four models have a part on a part that is itself on a joint:
  * the human turret h_ee8ee849 and the Shrike turret h_0d80116a (#475; docs/play/turrets.md): the
    barrels on the gun on the turning top;
  * m09_b's AA gun h_0849d1d8: a turning mount h_035d0477 (one 3-vertex geoset) on a hinge about
    y at 0 0 5.358569 on the base (the tower, h_12688f2d), the body h_087442f6 (the long leaf-shaped
    housing, 9 geosets) on a fixed joint at 0 0 -5.358569 on the mount and the gun h_e93910c4 (3
    geosets, the long tube that comes out of the housing) on a transform joint at 0.006 38.358
    -9.089 on it. One level deep
    both stood 5.36 m too far along -z (the hinge's point added, its child-point never taken off).
    Chained, the body is at the model's origin, which is where its mesh is made: its axle (two
    geosets, x +-4.3, z 0.74 to 9.89, y 3.5 to 33.8) is centred on z 5.3, the hinge's point z 5.359
    over the tower's top (y 26.9), where one level deep it was 5.36 m off it (`BF_PART_DUMP=0849d1d8`);
    the gun is at 0.006 38.358 -3.731, its mesh (y -3.9 to 15.0, z -62.4 to 0.9) inside the body's
    height (y 25.9 to 55.2) and moved with it;
  * m08_b's dish h_0f478d1c (16 parts): its ribs h_e44f5a30 (4 geosets, the part its clip turns)
    on a transform joint at 0 17.03 0, and its skin and struts h_ec5d3ae0 (9 geosets, y 13.7 to
    30.6 about the dish's axis) on them at 0 -17.03 0, which chained is at the model's origin,
    where its mesh is made (it was 17 m too low, inside the building: the dish stood there as bare
    ribs).

  `spawn_level` draws a nested model as a tree of entities (`level_scene::part_nodes`): a node for
  each part on a joint that has a geoset or has a part under it that does, each under its
  parent's node (or the object itself) at its joint's rest, the part's geosets under its node, so
  that a clip that moves a part (`Animated::pose`, in the parent's frame) carries what hangs
  from it. The game's scene nodes are the same tree (FUN_00236420 joins a child node to its
  parent's, each node's transform in its parent's frame: FUN_00234f90). A flat model keeps its
  geosets under the object itself, each placed in the object's frame as before, bit for bit; the
  turrets too, whose parts play_turrets.rs poses one by one from the whole chain. A part of such
  a model that hangs from a part on a joint gets no door leaf there (its clip's place and a
  slide's axis are in that part's frame, `parts_on_root`); none of the data reaches it (no clip
  names a turret's parts, and no nested model has a sliding part, the two ways a nested model is
  flat). The arena places the collision the same chained way. A door's leaves in it are the
  parts on the root that slide or that a clip moves (`leaf_parts`), as before: the triangles of
  a part further down the tree (the AA gun's gun and body, the dish's skin and struts
  h_ec5d3ae0) keep blocking where they rest whatever their parent does, since the arena has no
  collision that follows a clip's part (the turrets' neither): the AA gun's gun h_e93910c4,
  which the clip its anim-trigger plays moves (the body h_087442f6 is named by no clip), would
  be a leaf otherwise and stop blocking for good once that clip had run (the AA gun's clip:
  [doors-and-gates.md](doors-and-gates.md)). What was checked, and how (the scan of the data,
  before and after frames, the collision statistics, the maps compared with main's frames), is
  under "Verified (#483)" there.
* **Winding.** Object triangles are wound to face along their stored normals, so a mirrored mesh
  isn't culled from the front. A lit material (Color-Specular-Bump, Color-Specular, Color) with
  `enable-two-sided` set is drawn both faces; a self-lit one is still culled (#306)
  ([levels/placements-and-materials.md](../levels/placements-and-materials.md), "Two-sided
  materials", #781).
* **The gate (h_0792d16a) and texture address modes.** Its two leaves (h_e783bd32 → mesh
  h_e01d9aa6, h_fcd25d86 → h_178bc697) are the same panel shifted 0.996 m, with matching UVs
  and no joint rotation. The mirroring is in the texture's sampling: each leaf runs its
  texture u 0..2 across, and the texture entry's `address-u` / `address-v` (h_1c82a17b /
  h_078bf0c1) is `TAM_MIRROR` (h_18712765), so the second half is the first mirrored and each
  leaf shows one symmetric brace. The other modes are `TAM_WRAP` (h_e3012d9e, most textures)
  and `TAM_CLAMP` (h_e041e0b9). Every level and model texture is now sampled by its own modes
  (`Game::texture_address`); 24 levels use mirroring somewhere.
* **Invisible or glowing materials.**
  * Power-ups (Brute / Force / Health / Stamina) use a placeholder cube whose material no level
    defines; it isn't drawn.
  * Untextured glow materials (type h_f539fe8c, e.g. the medkits' shell) are drawn as their
    glow colour at the wrapper material's opacity.
* **Hits.** Shots, grenades, decals, the memory chip and the follow camera use the same collision.
