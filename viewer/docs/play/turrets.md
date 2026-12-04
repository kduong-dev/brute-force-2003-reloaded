*Part of [play/](README.md).*

### Turrets 1: the turret objects in the level (#475)

`src/bin/play_turrets.rs`, `src/bf/turret.rs`, with the model in `bf/weapon.rs`
(`WeaponModel::chained`), the break in `play_scenery.rs` and the lock in `play_reticle.rs`.
Read from `default.xbe` (each function is cited in the code and has a row in the
[code map](../code-map/README.md): weapons-and-projectiles.md from `0x394548` on, hud.md's
`FUN_000bf6d0`, other.md's `0x15a280`, damage-and-combat.md's `FUN_0015af20`) and from
`todo/233-campaign-turrets/leads2.md`, checked against #233's take03 (e05's turret from its
platform) and take01-m14 (an m14_a turret by Tex). The first of epic #233's tickets: a turret here
stands at rest. Taking one over (#476), its aim and fire (#477), its HUD (#478), the reprogram and
the self-destruct (#479) and its own AI (#480) build on it.

**Where they are.** A level places them as `turret-object`s (object-type 29, the class 0x1d), 49
in all, of four turret types (`bf/turret.rs` reads each type's `<turret>` block, FUN_00229530):

| Type | Levels (placements) | Model | Hit points | Kill reward | Hinges: turn / tilt (degrees a second), tilt limits |
|---|---|---|---|---|---|
| h_13e090b2 | e05 (1), e16 (1), m08_b (4) | the human turret h_ee8ee849 | 50 | 1000 | 45 / 90, -19.8..23.3 |
| h_fb6e2a46 | m03_b (2) | h_ee8ee849 | 9999 | 0 | 45 / 90, -19.8..23.3 |
| h_e2bbcbc5 | m09_x (3), m09_b (5), m09_c (2) | the Shrike turret h_0d80116a | 140 | 1500 | 90 / 90, -40..40 |
| h_f35e1e0e | m14_a (13), m14_b (4), m14_c (11), m14_d (3) | h_0d80116a | 130 | 1500 | 90 / 90, -40..40 |

One stands upside down: m14_a's h_f192d1c1 hangs from a doorway's head (its placement's up axis
is -0.998 y), the one take01-m14 shows.

**The model** (level_scene.rs `spawn_level`, arena.rs). The type's mesh is a compound whose parts
hang from one another through their joints: on the base (h_12688f2d) the turning top
(h_e9f6788d, a hinge about y), on the top the gun (h_1975f964, a hinge about x: 1 m up on the
human turret, 0.86 m up and 0.26 m forward on the Shrike's, whose top also carries a fixed head,
h_15720569), and on the gun its twin barrels (h_087442f6, h_137d134c), on a fixed joint. Every
other compound is placed one level deep, each part at its own joint on the base; the turrets are
placed through their whole joint chains, as FUN_00234f90 places each part in its parent's frame
(`WeaponModel::chained`, `chain_pose`), and their collision with them. One level deep the
barrels stood 1 m below the gun (0.86 m below and 0.26 m behind it on the Shrike's), inside the
base: they weren't seen. Chained, their tips are where the gun's two muzzle hardpoints are
(h_f9eed613 and h_e2e787a9 at (+-0.41, 0.97, 1.85) in the human turret's frame, (+-0.36, 0.97,
2.19) in the Shrike's), so they lie either side of the gun as take03 shows them. Nothing else
in the levels is drawn otherwise.

**The hinges** (`TurretHinges`): the type's `rotation-object-name` and `elevation-object-name`
parts, both at 0 (the constructor FUN_00229720 zeroes the wanted angles, FUN_00235c00 a new
joint's value). `pose_turrets` puts the drawn parts where the hinges say whenever they change;
nothing turns them yet (#477, #480). The collision stays where the parts rest.

**The team** (turret+0x1c0): the placement's `item-alignment` (0x14a0a0), else the type's
`alignment-type` (the create, 0x229610). All 49 give 1, the enemies'.

**Damage** (play_scenery.rs). A turret is one of the level's breakable objects (character.rs
`breaks_as_object`): its message handler 0x22a450 hands a hit to the same take-damage as a game
object's (FUN_00223050), its hit points and its type's factors: BALLISTIC x0.5, BLADED x0.25,
SONIC x5 (x4 on the Shrike turrets), EXPLOSION x10, BIOREACTIVE and GAS x0. Shots, bolts,
missiles, grenade blasts and damage areas reach it by the scenery's paths.

**Its death** (0x22a450 on CBT_DEAD, in the frame of the hit):
* DESTROYED to its listeners (FUN_00157260; play_triggers.rs): on e05 a router passes it to the
  property trigger h_0e9d32b3, which takes the console h_0a86839d's reticule-action away;
* alive no more (+0x37c bit 0: `Turret::alive`), and the kill reward (FUN_00157070, play_flags.rs
  `object_award`): the type's `kill-reward` x the difficulty's share, to the squad (e05 on
  STANDARD: 1000 x 0.6 = 600);
* its break, the game's way (`Breakable::at_once`): it waits on the world's dead-object queue
  (FUN_000dff10), which the world update lets go a quarter at a time, at least one a frame, before
  the objects' ticks (FUN_000d9a20, `release_dead`); in its next tick the countdown FUN_0015af20,
  whose loop has no break, spawns all three debris entries (every delay is 0) and ends the break.
  So **the frame after its death its pieces, its wreck and its death effect come together and the
  turret leaves the world**. The human turret's are h_fd65ed4e (the barrels and plates flying
  apart), h_fe4ae5f9 (the tilted wreck, which stays) and h_fbb764a6 (fire, smoke, sparks and a
  sound; its damage area is 80 EXPLOSION within 3 m for 0.5 s); the Shrike's h_1238c2bd,
  h_0271bc14 and h_0e2865cd. The blast hurts what stands by: the static base under e05's,
  h_06bc85b3 (40 hit points, EXPLOSION x10), dies of it and stays, as it has no debris.

The scenery's own objects still break #85's way, one entry a frame from the death frame on
([scenery.md](../scenery.md) "Breaking"); the game's code is the turret's for them too.

**The crosshair** (play_reticle.rs, [crosshair-colours.md](crosshair-colours.md)). A living
turret on a team the player's is hostile to is a lock candidate after the characters
(FUN_000bf6d0's class-0x1d branch: the team table's row of the player's team, the turret's
column; no visibility test, and a team of -1 never). Its aim capsule (0x15a280, the model has no
h_10f81d34 hardpoint) is a ball round the centre of its model's bounding sphere (FUN_00236670 over
the posed parts), 0.75 of the sphere's radius: 1.19 m on the human turret (round a point 0.87 m
up and 0.48 m forward of its base), 1.67 m on the Shrike's. Its sight ray must meet the turret
first, or nothing (the OrgSen's shortcut is a character's only). Under the centre ray it locks
as a hostile character does, in the scope or with a gun whose lock reach outruns its range,
else blue (its radar-contact is 1: never yellow). With the lock the guns aim at it
(`Reticle::aim`).

The aim point is the ball's point nearest the crosshair's ray (FUN_0015b450), which moves the
whole radius toward the ray: with the ray through the ball the point lands on its far side, up to
a radius off the crosshair. So up close a turret locks as the crosshair passes near the ball's
edge rather than over its middle: from e05's platform (5-6 m) the crosshair on the turret's top
stays blue and just above it turns red. The rule is the code's; no take shows a turret lock yet.

The turrets are found at the end of the map's first frame (`find_turrets`), so the crosshair can
take one from the second.

**No radar blip**: a turret's radar-contact is 1, but the radar asks a contact of type 1 for its
sensor (FUN_000ae580, vtable +0xec) and a turret has none (0x2bf0a0); play_radar.rs draws placed
objects only for 2, 3 and 7.

**Not in:** everything a turret does (#476-#480); Flint's targeting marker and the effect skills
take a character's lock only (`Reticle::lock`; the turret's is `Reticle::turret`); the placement's
`enable-targeting` isn't read (all 49 have it); the collision doesn't follow the hinges; other
nested compounds (m09_b's AA gun h_0849d1d8, m08_b's h_0f478d1c) are still placed one level deep.

**Order.** The systems run in play_special_use.rs `SpecialUpdate`, after `Update`, and none in
`OnEnter`: added to `Update` they reordered its other systems (bevy sorts a schedule from its
whole graph), and the maps without turrets didn't capture as main did (the tutorial's three placed
grenades a frame late; [captures.md](../testtools/captures.md)).

Test hooks: `BF_TURRET_LOG=1` lists the map's turrets as they're found (the type, the model, the
place, the team, the hit points, the breakable's number; each part's place at rest, the hinges'
limits; the model's sphere and the aim ball) and logs each death. A turret is shot with the
scenery's `BF_TEST_HIT=<s>[,<s>...]` and `BF_TEST_HIT_NEAR=<x>,<z>` at its place
([scenery.md](../scenery.md)); `BF_SCENERY_LOG`, `BF_TRIGGER_LOG`, `BF_CASH_LOG`, `BF_RETICLE_LOG`
show the rest.

Verified (`BF_MUTE=1 BF_BACKGROUND=1`, against main's 24ea32a):
* Counts, `BF_TURRET_LOG=1 BF_CAPTURE_FRAMES=3` on each level: e05 1, e16 1, m03_b 2, m08_b 4,
  m09_x 3, m09_b 5, m09_c 2, m14_a 13, m14_b 4, m14_c 11, m14_d 3 (49), every one matched to its
  level object, team 1, its type's hit points.
* The e05 turret from its platform (`BF_MAP=e05 BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5
  BF_CAMERA_PITCH=0.30`) against take03 (5.5 s in): the barrels either side of the gun, as
  in the take; main's had none. The take's camera stands lower and nearer, looking up at it from
  another side.
* m14_a's hanging turret from take01-m14's spot (`BF_MAP=m14_a
  BF_TEST_GOTO=-136.67,120.73,-136.67,120.73,26.7 BF_CAMERA_AIM_AT=-120.37,29.3,117.73
  BF_TEST_NO_HOSTILES=1`): the doorway, its two lamps and the turret hung from its head as in the
  take. The take's has turned toward Tex and fires at him (its blue bolts reach him from about 2 s
  in: its AI, #480); the demo's rests facing away, its barrels behind its head. The take's notes
  name the turret h_ea9b807b, the placement 2 m from Tex, out of the take's picture; the one
  filmed is h_f192d1c1. From the front (`BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7`) the
  Shrike turret's barrels lie either side of its head; main's had none.
* Shot to death (`BF_MAP=e05 BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5 BF_CAMERA_PITCH=0.30
  BF_TEST_HIT=1.0,1.5 BF_TEST_HIT_NEAR=42.21,-58.90 BF_SCENERY_LOG=1 BF_TRIGGER_LOG=1
  BF_CASH_LOG=1 BF_TURRET_LOG=1`): 50 -> 25 -> 0 hit points (50 BALLISTIC x0.5 a hit); at 1.53 s
  its DESTROYED to the router and the property trigger, the console's reticule-action to 0 and
  600 cash; at 1.60 s (the next frame) the three debris together and the turret gone; at 1.67 and
  1.73 s the static base under it takes the blast and dies. On screen: the fireball and flying
  pieces from the frame after the death, the tilted wreck left on the tower.
* The lock: from the platform with `BF_CAMERA_PITCH=0.68` the crosshair on the turret's top is
  blue, with 0.80 just above it red (the log: "lock turret 731 ... locks (score 0.95, 5.7 m
  deep)").
* View-off identity against main (`tools/capture_diff.py frames` and `state`, 150 frames): e34
  (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`), e01 (`BF_TEST_FIRE=1`) and the
  tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`) the same, frames and state, but for the entity
  ids. On the turret levels: e05 and m09_b (`BF_TEST_FIRE=1`) the same frames; their state has
  the turrets' new components, the debris' meshes, materials and warm-up quads loaded at the start
  (e05: 35 meshes, 75 materials, 3 quads). m14_a by a turret (`BF_TEST_GOTO=-128.84,119.01,
  -129.13,119.07,26.7 BF_TEST_FIRE=1`): every frame differs, the first 87 only round the turret
  (its barrels now drawn), and from 5.8 s on the whole picture: Tex's fire kills the turret (main's
  took no damage) and it breaks and blows up.
