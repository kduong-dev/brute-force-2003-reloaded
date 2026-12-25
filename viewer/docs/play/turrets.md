*Part of [play/](README.md).*

### Turrets 1: the turret objects in the level (#475)

`src/bin/play_turrets.rs`, `src/bf/turret.rs`, with the model in `bf/weapon.rs`
(`WeaponModel::load`, which places every compound through its joint chain), the break in
`play_scenery.rs` and the lock in `play_reticle.rs`.
Read from `default.xbe` (each function is cited in the code and has a row in the
[code map](../code-map/README.md): weapons-and-projectiles.md from `0x394548` on, hud.md's
`FUN_000bf6d0`, other.md's `0x15a280`, damage-and-combat.md's `FUN_0015af20`) and from
`todo/233-campaign-turrets/leads2.md` and `rest_pose.md`, checked against #233's take01-m14 (an
m14_a turret by Tex) and take03 (e05's turret from its platform, already destroyed: the reference
for its wreck, not for the live turret, rest_pose.md). The first of epic #233's tickets: a turret
here stands at rest. Taking one over (#476), its aim and fire (#477), its HUD (#478), the reprogram and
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
other compound was placed one level deep, each part at its own joint on the base; the turrets
were the first placed through their whole joint chains, as FUN_00234f90 places each part in its
parent's frame, and every compound is now (`WeaponModel::load`, `chain_pose`, #483), their
collision with them. One level deep the barrels stood 1 m below the gun (0.86 m below and 0.26 m
behind it on the Shrike's), inside the base: they weren't seen. Chained, their tips are where the
gun's two muzzle hardpoints are
(h_f9eed613 and h_e2e787a9 at (+-0.41, 0.97, 1.85) in the human turret's frame, (+-0.36, 0.97,
2.19) in the Shrike's), so they lie either side of the gun. Two more checks of the chain at rest
(the analyst's, `todo/233-campaign-turrets/rest_pose.md` §5): the game's wreck h_fe4ae5f9, one
mesh made from the assembled turret, has the pieces its blast didn't move (the base, the stalk,
the barrels' axle round the pivot) where the chain puts them, to under a centimetre; and #145's
take01, from the live e05 turret's own camera, has its dome's top where the rest pose puts it,
to 1-3 cm. The turrets' parts stay flat in the object's frame, each posed from the whole chain
(`ModelPart`); the other nested models, m09_b's AA gun and m08_b's dish, hang their parts under
one another's nodes (docs/maps/objects-and-materials.md "Nested compounds", #483).

**The hinges** (`TurretHinges`): the type's `rotation-object-name` and `elevation-object-name`
parts, both at 0 (the constructor FUN_00229720 zeroes the wanted angles, FUN_00235c00 a new
joint's value). `pose_turrets` puts the drawn parts where the hinges say whenever they change;
`slew_turrets` turns them toward the wanted angles (#477, Turrets 3; a turret's own targets, #480,
Turrets 6). The collision stays where the parts rest.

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
* alive no more (+0x37c bit 0: `Turret::alive`), the killing hit's attacker and his player slot
  kept (the handles at +0xd8 and +0xe0 from the record's +0x14 and +0x1c, 0x22a4a5-0x22a4e0:
  `Scenery::killer`, #492), and the kill reward (FUN_00157070 at 0x22a4e9, play_flags.rs
  `object_award`): the type's `kill-reward` x the difficulty's share, to the squad (e05 on
  STANDARD: 1000 x 0.6 = 600), whoever or whatever killed it, as FUN_00157070 pays in a campaign
  (the mode's squad record, the attacker or none; outside one it pays the attacker's squad). The
  attacker picks the popup's colour: the player's own (green) when the controlled character killed
  it, another's (pale) for an AI squad member's kill (#233's take24) or none's
  ([cash-display.md](cash-display.md));
* its break, the game's way (`Breakable::at_once`): it waits on the world's dead-object queue
  (FUN_000dff10), which the world update lets go a quarter at a time, at least one a frame, before
  the objects' ticks (FUN_000d9a20, `release_dead`); in its next tick the countdown FUN_0015af20,
  whose loop has no break, spawns all three debris entries (every delay is 0) and ends the break.
  So **the frame after its death its pieces, its wreck and its death effect come together and the
  turret leaves the world**. The human turret's are h_fd65ed4e (the barrels and plates flying
  apart), h_fe4ae5f9 (the tilted wreck, which stays) and h_fbb764a6 (fire, smoke, sparks and a
  sound; its damage area is 80 EXPLOSION within 3 m for 0.5 s); the Shrike's h_1238c2bd,
  h_0271bc14 and h_0e2865cd. The blast hurts what stands by: the static base under e05's,
  h_06bc85b3 (40 hit points, EXPLOSION x10), dies of it and stays, as it has no debris (the editor's
  "Human turret on its stand" has the pair, #614: "Turrets 10").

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
take a character's lock only (`Reticle::lock`; the turret's is `Reticle::turret`); the lock's aim
point (`Reticle::aim`, where the guns aim) is the capsule's point (FUN_0015b450), a character's
as a turret's, where FUN_000bf7a0 takes the sight ray's hit on the candidate (FUN_000becf0's
point, 0xbfd53-0xbfd76) when the ray meets it, and the capsule's point only when the ray meets
nothing or by the OrgSen's shortcut (0xbfc49); the placement's `enable-targeting` isn't read
(all 49 have it); the collision doesn't follow the hinges.

**Order.** The systems run in a schedule of their own, `TurretUpdate` (play_turrets.rs), right
after play_special_use.rs `SpecialUpdate` and before `PostUpdate`, chained: `find_turrets`, a
sync point, `pose_turrets`, `pay_rewards` (since #477 `pay_rewards`, `slew_turrets`, `pose_turrets`:
Turrets 3 has the whole order); none in `OnEnter`. Bevy sorts a schedule from its
whole graph, and new systems change the order it walks it in
([captures.md](../testtools/captures.md), `BF_SCHEDULE_DUMP`): in `Update` they reordered its
other systems and the maps without turrets didn't capture as main did (the tutorial's three
placed grenades a frame late); in `SpecialUpdate`, unordered or chained after the Power Blade's
`blade_look`, they moved its `load_blade` and its sync point from before `special_use::send` and
`ring_hud` to after them. In `TurretUpdate` every other schedule's order is main's to the system.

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
  BF_CAMERA_PITCH=0.30`): the barrels either side of the gun; main's had none. Take03 (5.5 s in)
  doesn't show the live turret: it was already destroyed in that session, and the take has its
  wreck h_fe4ae5f9, its shell blown up and back off the stalk (rest_pose.md §5; the take looks at
  it from behind, its forward world (-0.943, 0, 0.332), Tex at (+1.75, -0.99) from it). The
  take is the break's reference: the tester's overlay puts the demo's wreck, after `BF_TEST_HIT`,
  on the take's.
* m14_a's hanging turret from take01-m14's spot (`BF_MAP=m14_a
  BF_TEST_GOTO=-136.67,120.73,-136.67,120.73,26.7 BF_CAMERA_AIM_AT=-120.37,29.3,117.73
  BF_TEST_NO_HOSTILES=1`): the doorway, its two lamps and the turret hung from its head as in the
  take. The take's has turned toward Tex and fires at him (its blue bolts reach him from about 2 s
  in: its AI, Turrets 6); with the AI off (`BF_TURRET_AI=0`) the demo's rests facing away, its barrels
  behind its head, as this ticket's build had it. The take's notes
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
* The order, with the systems in `TurretUpdate`: `BF_SCHEDULE_DUMP=1` on e34 and e05 lists every
  one of main's twelve schedules with main's systems in main's order, and `TurretUpdate` beside
  them. Again against main, 150 frames: e34, e05 and the tutorial 0 frames differ; e34's and the
  tutorial's state only by entity ids; e05's state that of the build with the systems in
  `SpecialUpdate` but for entity ids. The e05 kill above: its 60 frames and its 169 timed log
  lines those of that build. The counts on m14_a (13) and m09_b (5) the same.

### Turrets 2: the player takes a turret (#476)

`src/bin/play_turret_control.rs`, with the trigger's side in `play_triggers.rs` (`operate_turret`,
`take_turrets`), the view's camera in `play_camera.rs` (`follow_object`), muzzle 0's aim in
`play_turrets.rs` (`Turrets::aim`), the wall test's exclusion in `arena.rs`
(`hull_triangles_except`) and the depth of field's in `play_dof.rs` ([depth-of-field.md](depth-of-field.md)).
Read from `default.xbe` (each function cited in the code has a row in the
[code map](../code-map/README.md): characters-and-motion.md's `FUN_0008a560`, `0x144fc0` and
`FUN_00145060`, weapons-and-projectiles.md's `FUN_0022a7c0`, `0x22acf0` and `FUN_0022e780`,
levels-and-triggers.md's `0x200f50`, camera.md's `0x22a610`, `FUN_000702a0`, `FUN_000718f0` and
`FUN_0006ef40`, effects-ale.md's `FUN_0001d0c0`) and from `todo/233-campaign-turrets/leads2.md`,
`spec2.md` and `rest_pose.md`, checked against #145's take01 and take14 (`todo/145-hawk-actions`,
Hawk's own bypass on e05 and the A that gives her back) and #233's takes 10-18, 33 and 36 (the
live read of the view, a hit and a death on the body, the pause, the A held and tapped, the other
buttons). Below, a take named alone is #233's (`todo/233-campaign-turrets`).

There is no seat and no gunner. The turret-trigger's OPERATE runs FUN_0008a560(slot, turret): the
player slot keeps the body, its pad is cut from it, and the slot gets a turret controller (vtable
0x3944f4) with a view of its own. Its update runs every frame until one of three things ends it,
and FUN_0008a560(slot, 0) gives the body back.

**Who.** The trigger's OPERATE (0x200f50) acts only for a subject a player slot controls
(0x8cf60): `operate_turret` asks for the take-over when the event's subject is the player's
character, and `control` makes it the same frame. On e05 that is the end of a controlled Hawk's
System Bypass at the console h_e2b59f15: its USE_OBJECT goes through trigger_router415 to the
turret-trigger h_fceb51ee. An ordered Hawk's use reaches the trigger too and gives nobody the
turret (#145 take13), and a cancel or a death in the countdown sends no USE_OBJECT. A turret that
isn't in the world (0x200ff1) and one the player already runs are refused. So is one already dead,
**the demo's choice**: no such check is known in 0x200f50 or FUN_0008a560. The game's dead turret is
out of the world by the next tick, where 0x200ff1 refuses it, while the demo keeps a dead turret's
entity until its break. The m09 consoles' chains reach their turret-triggers the same way, for any
controlled character (the code map's 0x200f50 row): all eight run in Turrets 9 (#481).

**When.** The frame after the countdown's end, as the triggers take the use's event: the use ends
at 10.73 s and the view cuts at 10.80 s in the own-bypass recipe below, against #145 take01's 10.78
and 10.867 (the demo's use runs 0.05 s early, #145).

**The take-over** (FUN_0008a560, 0x22acf0). The body stays where it stands and plays its use's end
clip out. Its controls are off (`turret_control::connected`, read by play_script.rs
`blocks_input`): no press, prompt, item, skill or squad pick reaches it, so the d-pad and 1-4 hand
nothing over (take36; play_squad_menu.rs asks `blocks_input`). The demo runs no brain on the
controlled character, so the game's brain switch (char+0x834 bit 4) has nothing to do here. The
body's follow camera is cut every frame meanwhile, as an uncontrolled character's is (0x70548).
The demo's first-person view (P) is suspended as it is under a cutscene's camera (play.rs
`follow_camera`'s `blocked`), so the body is drawn whole and the view comes back to the eyes after.
The controller keeps the turret's team to give back (controller+0x34) and sets its countdown to 3.0
and its zoom to 1.0. These and the rest of its fields are `Session`'s, which #477-#479 build on;
`Session::view` gives the view's eye and turn, and `TurretControl::slot_view` the player slot's view
(the turret's, else `camera::view` on the body), for the readers below that come to need it.

**The view** (`place_view`). It is a new follow camera (`camera::follow_object`) on 0x22a610's five
values:
* the pivot: 1.0 m over the turret's root, the pitch hinge itself on the human turret;
* the frame: built (FUN_0001d0c0) from muzzle 0's aim, turret+0x274: the negated z column of its
  hardpoint's world frame (FUN_0022e780, `Turrets::aim`), unless the weapon is given an aim point,
  which turns it to that point (FUN_0022e5b0: a turret a player runs has none, 0x22a242 and
  0x22a2e8, Turrets 3);
* the boom: (0, 0.5, 0.86) x 2.0 m in that frame, 1.0 m above the hinge and 1.72 m behind it, so the
  view turns with the barrels;
* the field: `turret_camera`'s 60 degrees across the 4:3 picture (`Game::follow_camera_fovs`),
  divided by the zoom (FUN_0006c720), and its near plane 0.1 m.

The wall test leaves the turret's own collision out (FUN_000718f0 hands the query the camera's
target, and 0x6efb0 drops that object's node), and the camera's first frame is a cut: no fade, no
flash, no sound (spec2 §2). On e05 at rest the eye is at (43.830, 52.760, -59.471), looking along
(-0.943, 0, 0.332), level, 46.83 degrees down on the 4:3 picture (rest_pose.md §9; take10's live
read was (43.821, 52.761, -59.496), with the yaw joint 0.89 degrees off rest). The view is drawn
unless a cutscene's camera, the free camera or the editor's flight has the picture.

**The HUD.** The player's HUD is gone while he runs the turret (spec2 §3): every `HudRoot` is
hidden (`HudHidden::turret`) from the cut's frame to the frame back. The game's reason (#492, todo/492
leads §1.5): the HUD draw's visitor FUN_000b88e0 draws a root only when its view is one of the
screen's slots (FUN_00072b60); the player's root keeps the body's view (FUN_000bd390 sets it only at
a take-over of a character, from FUN_0008a720), and the screen's slot has the turret's camera (the
player manager's refresh 0x8d130), so the whole root is skipped. No hidden bit is set and the
controlled character isn't asked (the code map's FUN_000ca410 row gave that as the reason before).
The root's widgets still update (FUN_000b9040 runs every player root): a cash popup set while he
runs the turret ages unseen, and one younger than its 1.6 s shows the rest of its rise when he
leaves ([cash-display.md](cash-display.md)). The use ring keeps its state
while the player runs the turret (play_weapon_pickups.rs): #145's take01 and take14 have it whole on
the console on the frame back, where a ring that had closed would zoom in again for 0.42 s. The
mission's title card isn't a HUD root and stays (whether the game's does over a turret is
unfilmed: the takes are later in the level). A hit on the body shows nothing meanwhile: no bar,
no shake (take11). Nor does its low health blur the view: FUN_000702a0 skips its scope and
low-health block for a camera whose target isn't a character (0x71335: `cmp [esp+0x28], 0; je
0x71839`, [esp+0x28] holding the target only when it is a character, 0x702d9-0x702f4), so
play_dof.rs makes no pass while the player runs a turret. That is the code's reading: take11's hit
left Hawk at 70%, over the half where the blur starts.

**The end** (`control`, in the controller's order):
* **The turret gone**: 0x144fc0 finds no item, deletes the controller, and its destructor gives
  the body back (0x144f20, FUN_0008a560(slot, 0) at 0x144f32). A destroyed turret breaks the frame
  after its death (play_scenery.rs despawns it), and the session ends with it. The controller's own
  3.0 s countdown for a dead turret (0x22a89c) never runs out first. A destroyer-trigger's removal
  ends it too: the demo's destroyer only hides the object, alive, and marks its breakable gone, so
  `control` reads `Arena::is_gone` as `Turrets::targets` does (`gone`), and `take` refuses such a
  turret as 0x200ff1 refuses a null object. No destroyer names a turret on e05, so that path is the
  code's only, untested.
* **The body dead** (0x22aa42): at once, in the death's frame. take12's hooks have 0x22aa42 and
  FUN_0008a560(slot, 0) at the death's own clock, 423023 ms. The death's hand-over to the next
  member comes 1.94 s of game clock later there (FUN_0008a720 at 424967 ms), where the demo's
  death camera holds 4.0 s (play_deathcam.rs): not this ticket's.
* **A** (VB_JUMP 36, 0x22ac91): on the press, a tap. An A held since before the take-over does
  nothing (take16; the press edge was play_hints.rs `HintWorld::on` until #826, `HintWorld::pad_press`
  since), and a tap 0.34 s after the cut
  ends it at once (take17). **On the keyboard it is E since #826** (the product owner's: the key
  that gets the player into a vehicle and takes a placed turret over lets a turret go too; Space,
  VB_JUMP's key, did until then and does nothing on a turret now). The game's A is read on the pad
  alone (`Triggers::pad_press`, play_hints.rs `HintWorld::pad_press`: a press of a binding's pad
  button, apart from its keys) and E on its press (`vehicles::GetOut::key`, not a key repeat): not under a menu (the
  clock stopped), nor under the test tools' free camera or the map editor's flight, whose up E is
  (`driving::Blocks::flying`). An E held through the take-over (a placed turret's hold, #538) does
  nothing, as take16's A, and the use button held as a session ends arms no use until it is let go
  (play_usables.rs `Usables::hold_over`, play_weapon_pickups.rs `Guns::hold_over`), so the E that
  lets the turret go, held on, doesn't take a placed turret over again, start the console's bypass
  anew or swap the body's gun for one lying in front of it (the pickup's hold, armed by the press
  that took a placed turret over, stayed armed through the session until #826's review). The HUD's "[A] to disconnect"
  (Turrets 4) stays: the hint lines show the pad's glyphs.

The turret is left on its team again (+0x1c0 = controller+0x34). The body's camera, cut every frame
while it was left, starts from its boom's full length and eases in (spec2 §6). The HUD comes back
whole on the first frame back.

**Leaving the map** (a restart from the pause menu, a quit, the level's end) ends the session with
it: play.rs `end_play` calls `leave_map`, which drops the session, clears the HUD's turret flag and
the connected flag, as the slot's teardown releases the controller (0x8a1b0, 0x8a1f1). No team is
given back: the turret goes with the map.

**Under the pause** the session stands: the controller's update takes dt as 0, and no press is
read under a menu. The A that resumes from the pause menu doesn't reach the turret (take13: the
menu reads its input after the hint buttons, which return under the pause, and clears it); RT and
Y in the menu do nothing to it, and the clock stands (take14, take15). BACK opens the objectives
over the turret with the clock stopped (take33), as anywhere.

**Not here:**
* the aim and the fire, the auto zoom, and the turret going to the player's team on its first shot:
  Turrets 3 below (#477), with the turn back to rest after a session (take18);
* the rest of the turret's HUD (the rings and the prompts) is Turrets 4 below (#478), and the banner of the reprogram is Turrets 5's (#479);
* Y's reprogram and the self-destruct: Turrets 5 below (#479);
* the turret's own AI, which the take-over turns off and the end back on: Turrets 6 (#480);
* what the squad does meanwhile;
* a body the follow camera had faded (the cover rule, `step_alpha`) when the player takes the
  turret keeps that alpha while it is left: the forced cut skips `step_alpha` (play_camera.rs
  `update`). It shows again only from the frame after the session ends (the flag lags a frame, Turrets 2), since no body is faded while the turret's view is the
  picture (#648, Turrets 2). e05's Hawk isn't faded at the console (the demo's camera doesn't meet that wall), nor is
  Tex at m09_b's first console (opaque before the take-over and after the A, Turrets 9), so a faded body being left
  has no case yet.

**Readers that key to the body.** While a session runs these still work from the body or its
follow camera (the sound listener moved to the turret's view with #477, Turrets 3 below); the
ones that come to matter are to read the slot's view (`TurretControl::slot_view`):
* a blast's shake, measured from the follow camera's eye (play_missile.rs `shake` from
  `camera::view`), and the effects' shakes, measured from the controlled character
  (play_effects.rs `shake_view`, `reach_point`). Whether the game's turret view shakes at all isn't
  traced (FUN_0021b620 shakes the cameras of the characters in range);
* the crosshair's ray (play.rs `aim_ray`, from `camera::view`: the guns', the throws' and the test
  autopilot's aim), and the systems in `Update` after play.rs `follow_camera` that read the main camera
  (play_reticle.rs `update_reticle`, play_targeting.rs `update_marker`), which see the body's camera
  that frame: `place_view` replaces it later, in `TurretUpdate`. Their output is the HUD's, hidden
  meanwhile, and the body's shots, blocked;
* the depth fade of the characters between the camera and the one it follows (play_camera.rs
  `body_alpha`, FUN_00116340; play_stealth.rs draws them by it): it measures from the body's
  camera, cut every frame at the body. The game's turret view fades nobody (#424: FUN_00116340 gives 1
  unless the camera's target is a character, and a turret isn't one), and the demo's doesn't either since #648: no
  character is faded while a session runs (Turrets 2).

**Order.** `control` (the end, then the triggers' take-overs, then the HUD and the body's camera)
and `place_view` run in play_turrets.rs's `TurretUpdate`, after `pay_rewards` (since #477 with the
gunner, the slew and the pose between them: Turrets 3). The other
changes are in existing systems' bodies, reading `turret_control::connected` (a static), so every
other schedule runs main's systems in main's order. play.rs `end_play` (OnExit) takes the session's
and the HUD flag's resources for `leave_map`.

Test hooks:
* `BF_TURRET_LOG=1` logs each take-over (the turret, the trigger, the subject, the team kept), the
  view's first frame (the eye, the look, the pivot, the boom and its wall, the field) and each end
  (why, after how long); `=2` logs the view every frame.
* `BF_TRIGGER_LOG=1` shows the turret-trigger's OPERATE and whom it gives the turret.
* The ends come from existing hooks: `BF_TEST_VB=36,<s>[,<hold s>]` presses the pad's A (play_hints.rs),
  on the test map (`--test`) `BF_TEST_KEYS=<s>,e[,<hold s>]` presses E (#826, play_testtools.rs),
  `BF_TEST_DIE=<s>` kills the body (play.rs), and `BF_TEST_HIT=<s>,<s>` with
  `BF_TEST_HIT_NEAR=42.21,-58.90` destroys e05's turret (each hit 50 BALLISTIC x 0.5: two take its
  50 hit points, play_scenery.rs). `BF_TEST_HURT`, `BF_TEST_PAUSE`, `BF_TEST_OBJECTIVES`,
  `BF_DOF_LOG` (the low-health pass on and off), `BF_FIRST_PERSON_LOG` and `BF_SCRIPT_LOG` (the
  controls off and back) show the rest.
* A held with `BF_TEST_VB`: the hook holds a button from its time for its hold, and a press button
  (A is mode 1 in game-options' bindings) counts only its first frame, as the binding's mode does
  for a held pad button (FUN_001e7b30). So `36,10.4,0.6` is A held from 10.4 s to 11.0 s, across the
  cut at 10.80 s: take16's A.

Verified (`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures, against main's 134c661; frame N is at
0.067 + N/15 s). The own-bypass recipe is #145's: `BF_MAP=e05 BF_CHARACTER=hawk
BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2 BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5
BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6 BF_TURRET_LOG=1`.
* **The take-over.** At 10.73 s the use's USE_OBJECT; at 10.80 s (frame 161) the take-over and the cut.
  The view's first frame: eye (43.830, 52.760, -59.471), look (-0.943, 0, 0.332), pivot (42.208,
  51.760, -58.899), boom 1.990 m with no wall, 60 degrees across, 46.83 down. It is the same every
  frame after (`BF_TURRET_LOG=2`).
  * Against #145's take01 (its cut at 10.867) and take14 (11.467), aligned on the cut: the same
    picture.
    The dome's top and its hatch sit where the takes have them, to a few pixels, and so do the
    courtyard and the hills.
  * The character's HUD is gone from the cut's frame on (the turret's own comes in on it: Turrets 4).
  * What differs isn't this ticket's: the demo's dome is lighter and has none of the takes' dark
    panel lines (#475's material), the haze is bluer, and the mission's title card shows (the
    recipe starts the level at the console, inside the card's 16 s).
* **A** (`BF_TEST_VB=36,15.0`). "left after 4.33 s: A" at 15.13 s; the hook's press lands two frames
  on. The view cuts back to Hawk at the console on that frame (226).
  * The HUD and the use ring come back whole, as on #145 take01's and take14's frames back.
  * The prompt "Hold [X] to bypass (Moderate)." comes a frame after theirs (227): the demo finds the
    use target before the turret's update in the frame.
  * Hawk's camera starts at its full boom. The takes' eases in within two frames, to where she fades
    out, as the game's camera does in that room before the take-over too. The demo's camera there
    doesn't meet that wall, before the take-over as after it: not this ticket's.
* **A held across the cut** (`BF_TEST_VB="36,10.4,0.6;36,11.14"`: A down from 10.4 s to 11.0 s, over
  the cut at 10.80 s, as take16's): nothing at the take-over nor while it is held; the tap at 11.14
  ends it at 11.27, "left after 0.47 s: A" (take17's tap ends its session at once too).
* **The body dead** (`BF_TEST_DIE=12.0`). "left after 1.27 s: the body is dead" comes in the death's
  frame (the demo's clock stands at 12.07 s for that frame), with the cut to the death camera
  (frame 181) and the HUD back.
  * take12 (zoomed in, RT held) draws one more frame of the turret's view after the death, at zoom 1
    (held on screen while the hooks pause the game), and then the dead body's: the game's view
    outlives its controller by a frame, which isn't traced. The demo cuts in the death's frame, one
    frame sooner.
  * Its red chevrons and tint are the death HUD's red (#142, #153), which isn't drawn; the
    panels' fade out is (#86, [health-and-hud.md](health-and-hud.md)).
  * From frame 181 on it is the death camera of #249, and a cut: while the turret has the player's
    slot nobody controls the body, so its follow camera is cut every frame (0x70524), and the orbit
    is placed at its full 3.0 m on its first frame, with no ease from a living boom
    (`BF_DEATHCAM_LOG=1`: `d190 3.000` on the first row, 2.989 m across and 0.26 m above the
    body's node), then turns at 1.25 rad/s ([death-camera-and-combat-log.md](../squad/death-camera-and-combat-log.md)).
    It is no longer main's old death camera, which #249 replaced; the panels fade out as in
    [health-and-hud.md](health-and-hud.md) (the weapon panel, with main's two-row list up at the
    death, draws the one row).
* **The turret destroyed** (`BF_TEST_HIT=12.0,12.2 BF_TEST_HIT_NEAR=42.21,-58.90 BF_SCENERY_LOG=1`).
  * Its hit points go 50, 25, 0, and it is destroyed at 12.27 s (DESTROYED, 600 cash). The view
    holds for that frame: the wreck's collision, which the demo has from the death on, is left out
    of the view's wall test (`hull_triangles_except`); met, it pulled the view in to 1.25 m.
  * At 12.33 s comes the break, "left after 1.53 s: the turret is gone", and the cut back to Hawk
    (frame 184). With `gone` read too, the same 189 frames.
  * This case is unfilmed (S11): it is the code's reading, leads2 §6.1. A destroyer's removal
    (`gone`) has no case on e05: untested.
* **An ordered Hawk** (`BF_CHARACTER=tex`, the same goto, `BF_TEST_WARP="2,hawk,-44.4,-55.3,,30.5"
  BF_TEST_USE="3.0,0.6;11.4,0.6" BF_TRIGGER_LOG=1`).
  * At 13.00 s the log reads "h_fceb51ee (turret) OPERATE on USE_OBJECT from hawk_1: no player
    controls its subject, nothing".
  * Tex's view holds all along, 210 frames the same as main's.
* **A hit on the body** (`BF_TEST_HURT="hawk,30,12.0"`): Hawk goes from 65 to 35 at 12.07 s. Frames
  0-225 are the same as without the hit (take11: nothing on screen), and the bar shows 35/65 from
  the frame back.
* **Low health on the turret** (`BF_TEST_HURT="hawk,55,12.0" BF_TEST_VB=36,15.0 BF_DOF_LOG=1`): Hawk
  goes to 10 of 65 at 12.07 s, under the half where the blur starts. The log keeps "depth of field
  off" and frames 0-225 are the same as without the hit; the low-health pass comes on in the frame
  back, 15.13 s (focus 3.25 m, health 15.4%, the far field at alpha 0.69).
  * Hit before the bypass instead (`BF_TEST_HURT="hawk,55,1.0"`): the pass is on from 1.00 s, and
    at the cut "depth of field off (health 15%, the view a turret's)". Against the run without the
    hit, frames 14-160 and 226-239 differ (the pass) and the turret's, 161-225, are the same; against
    main's with the same hooks, frames 0-160 are the same.
* **First person** (`BF_TEST_FIRST_PERSON=3.0 BF_FIRST_PERSON_LOG=1 BF_TEST_VB=36,15.0`): on from
  3.07 s. At 10.87 s, the frame after the cut, "the head put back"; frames 162-226 are the same as
  without first person, the frame back Hawk whole on her full boom.
  * Frame 161, the cut's, differed faintly in the clouds only (at most 27 of 255): the sky followed
    the camera of the frame before (`follow_sky` read its propagated global place). Fixed in #485:
    it reads this frame's local one ([sky.md](../levels/sky.md)).
  * Frame 227 draws her head close on the camera's way back in, and her head is cut again at 15.27
    s (frame 228): first person's own return from another camera (play_first_person.rs
    `suspended`), not this ticket's.
* **Leaving the map** (`BF_TEST_PAUSE="esc@12;down@12.3;a@12.6;a@13.0" BF_PAUSE_LOG=1`: RESTART from
  the pause menu over the turret's view). "turret h_e6c32f56 left with the map" at the restart; the
  map comes back with its HUD and the console's prompt, and the same bypass takes the turret again
  at 10.80 s.
* **The pause** (`BF_TEST_PAUSE="esc@13;key:space@14"`): the menu opens over the turret's view, and
  Space (A) on RESUME GAME closes it; the session goes on (take13).
* **The objectives** (`BF_TEST_OBJECTIVES=12.0,1.0,space`): the menu opens over the view and Space
  closes it; the session goes on.
* **No turret taken: the same as main** (`tools/capture_diff.py frames` and `state`, 150 frames each).
  * e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`), e01 (`BF_TEST_FIRE=1`), the
    tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`), e05 (`BF_TEST_FIRE=1`) and Hawk's walk to e05's
    console without the use: 0 frames differ, and the state only by entity ids.
  * The own bypass: frames 0-160 the same, and from 161 on the turret's (the state from 10.80 s).
  * Again on the build with the second round's changes (the low-health pass, `leave_map`, `gone`):
    e34, e05, the walk and the ordered Hawk (210 frames) 0 frames differ, and the own bypass is the
    same to frame 160.
  * `BF_SCHEDULE_DUMP=1`: every schedule is main's, and `TurretUpdate` has `control` and
    `place_view` after main's three.
* `cargo test` runs two checks:
  * `aim_frame_looks_along_the_direction`: FUN_0001d0c0's frame is bevy's `looking_to`'s;
  * `e05_rest_view`: 0x22a610's pose at rest is within 5 mm of rest_pose.md's eye.

* **No depth fade under the turret's view** (#648). A turret's camera is a follow camera whose target isn't a character, so
  FUN_00116340 gives 1 and the game fades nobody there (the body's own cover fade is the body's view's: [camera.md](../camera.md),
  "Only through a follow camera"). `play_stealth.rs` `fade_bodies` passes `body_alpha` a false `follow_view` while
  `turret_control::connected()`. **The flag lags the picture by a frame**: `fade_bodies` runs in `Update`, before
  `TurretUpdate` (`control` sets `connected()`, `place_view` writes the view), so the first turret frame is still faded (the
  take-over's cut frame) and the first on-foot frame after the session is still solid (the tester's m03_b run: the take-over
  at frame 45, the exit at frame 76). Moving `fade_bodies` after the turret schedules would close it; not done (#648's scope).
  Verified (`BF_MUTE=1 BF_BACKGROUND=1`, 90 frames, main's 5682563 against this build): e05
  `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=43.96,-59.89,44.96,-60.24,48.5 BF_TEST_GO_AT=99
  BF_TEST_FULL_SQUAD=1 BF_TEST_TURRET_TAKE=2.0,h_e6c32f56 BF_TEST_WARP="3.0,brutus,41.47,-58.64,,51.5;3.1,..."` (the warp
  repeated every 0.1 s to 6.9 s, so Brutus hangs 2.5 m ahead of the turret's eye, which sits 4 m above the platform, between
  the body's camera and the body). Main shows him all but invisible in the turret's picture (frames 60, 80); this build shows
  him solid. The frames are the same until he arrives (frame 46 is the first that differs).

### Turrets 3: aiming and firing a taken turret (#477)

`src/bin/play_turret_gun.rs`, with the slew in `play_turrets.rs` (`slew_turrets`, `TurretAim`,
`TurretWeapon`), the bolts' launch in `play_bolts.rs` (`launch`, `Launcher`), the turret's weapon in
`bf/weapon.rs` (read from its own `<base weapon-type>`), the auto zoom's flag in `bf/turret.rs` and
the sound listener in `play_turret_control.rs` (`listener`). Read from `default.xbe` (each function
cited in the code has a row in the [code map](../code-map/README.md): weapons-and-projectiles.md's
`FUN_0022a7c0`, `FUN_0022a530`, `FUN_0022a5c0`, `FUN_00229fe0`, `0x22a1f0`, `0x22a700`,
`0x22acf0`, `FUN_0022b6d0`, `FUN_0022d330`, `FUN_0022ec90`, `FUN_0022f2a0`, `FUN_0022f0e0`,
`FUN_0022f5e0`, `FUN_0022f170` and `FUN_0022bac0`; other.md's `FUN_001f3250`, `FUN_001f29c0`,
`FUN_001f3400`, `FUN_001f2cf0`, `FUN_0006c6f0` and `FUN_0001fb30`; levels-and-triggers.md's
`FUN_00234dc0`; sound.md's `FUN_00178c10`) and from `todo/233-campaign-turrets/leads2.md` §2-§4,
checked against #233's takes 25-37 (made with the sticks pushed to all four ends first) and #145's
take01 (sticks never moved). Below, a take named alone is #233's.

**The sticks** (`Pad`, `Tracker`). As the pad device reads them (FUN_001f3250): a stick's word as
(word + 0.5) / 32767.5, up negative; a dead zone of 0.24, grown by 0.2 for each of the four
directions the stick hasn't yet been pushed half way in since the pad was opened (FUN_001f29c0:
0.432 on a stick never moved), taken off the stick's length with the rest rescaled (FUN_001f3400).
The trigger is its byte / 255, with no dead zone (FUN_001f2cf0). The demo's sticks start pushed all
four ways, as the takes' were; `BF_TEST_STICK_FRESH=1` starts them never moved, as #145's take01's.

**The aim** (`gunner`, FUN_0022a7c0). Both sticks aim: x is the right stick's x plus the left's, y
likewise, each held to +-1 and cubed. The wanted yaw loses x^3 x dt / zoom and wraps through +-180
degrees, with no stop (FUN_0022a5c0); the wanted pitch gains y^3 x the aim-invert sign x dt / zoom,
held to the pitch hinge's range, 19.8 degrees up and 23.33 down on the human turret (FUN_0022a530).
So a full push asks 57.3 degrees a second and a 0.5 push 2.3. The rest of the pad does nothing to
the turret (take33, take36): A ends the session and BACK opens the objectives (Turrets 2), and the
body's controls are off. The mouse turns the wanted angles as it turns the aim in play.

**The slew** (`slew_turrets`, FUN_00229fe0: every living turret, every frame, taken or not). Each
hinge turns toward its wanted angle by the wrapped error held to its type's rate x dt (45 degrees a
second on the human turret's yaw, 90 on its pitch and on both of the Shrike turret's), past a dead
zone of 0.1 degree with a player and 1 degree with its own AI, and kept in its joint's limits
(FUN_00234dc0). So the barrels trail a full push (57.3 asked, 45 given) and catch up after it, and a
wanted yaw more than half a turn ahead is reached the short way round: with the stick held, the
barrels turn back. The take-over starts the wanted angles at the hinges (0x22acf0), so a turret
starts where it points. A turret on its own wants its target's angles (Turrets 6, #480) or, with
none, 0 and 0, so one the player has left turns back to rest at its rates (take18: -4.3 degrees to 0
in 0.1 s) when nobody is in its reach. The drawn
parts follow (`pose_turrets`), and the view with the barrels (`place_view`, Turrets 2). The
collision stays at rest.

**The auto zoom** (the type's `enable-auto-zoom`, on all four types). The trigger t takes the zoom
toward 2 t^2 + 1, up at t^3 a second and held at the target; above it, down at 1 a second with t at
most 0.1 and at 0.5 with it held over that, never under 1.0. A full pull zooms from 1.0 to 3.0 in
2 s, the view's 60 degrees across to 21.79 (FUN_0006c720), and back in 2 s after the release; a
pull of 0.3 zooms a little (toward 1.18 at 0.027 a second) and fires nothing. The aim is divided by
the zoom the view was drawn at (FUN_0006c6f0): 19.1 degrees a second at 3.0.

**The fire.** A trigger over 0.4 (FUN_0022a7c0: a byte of 102 is, 92 isn't) sets the turret's fire
request and puts the turret on the player's team (`Turret::team`, +0x1c0), where it stays until the
player leaves it (0x22acf0 gives back the team it had when taken: Turrets 2). The turret's update
makes the request its weapon's fire flag after the weapon has run (0x22a1f0), so a shot leaves a
game frame after the pull. The weapon's fire loop is the hand guns' (play_shots.rs `FireState`, in
30 Hz game frames), with the turret "scoped" while a player runs it (0x22a700): the cooldown is
1 / 12 s (the scoped rate, h_019c314a), which the 30 Hz frames make a shot every third frame,
0.1 s. A held trigger fires a frame after the pull and every 0.1 s after that; a tap of a frame
fires one. The clip never empties (ammo-count -1, FUN_0022fe00). The accuracy starts at 80 on a
turret never taken (FUN_0022d330); while the player runs it its cap is the scoped 100, it climbs 1
a second while the gun rests and holds while it fires, and leaving puts the cap back to the
record's 90 (0x22acf0). The spread is the hand guns' (0.03 degrees a point under 100).

**The muzzles and the flash.** The shots leave from the two barrels in turn: the weapon's muzzle
index moves on after each (FUN_0022f5e0). A turret never fired starts at 0 (FUN_0022d330,
0x22d501): hp_fire1, on the right as the view sees it. The takes' turret starts at 1, on the left.
Why is an inference: #233's memory snapshots (its notes.md) read `muz 1 cd -0.002 acc 80` on it
before anyone took it, where the constructor zeroes the index and the cooldown both (0x22d501,
0x22d407), and only a shot sets a cooldown that FUN_0022ec90 can count below 0. So its own AI had
most likely fired once before them; no take shows that shot. The demo keeps the code's 0. The muzzle
effect (the weapon's h_fd88830d: laser_muz_turret_green and the light
light_muz_laser on the human turret) plays at the barrel the index moved to, the one the next shot
leaves from, opposite the bolt's, on every shot: FUN_0022f170 starts it each time because the
weapon's rate and effect rate are both 4 (FUN_0022b6d0's bit 0x40), at the scoped 12 a second too.
Its sound h_f06a5d1b plays at the muzzle with it.

**The shots** (FUN_0022bac0, play_bolts.rs `launch`). A bolt from the muzzle along the barrel,
turned by the spread (a player's turret has no aim point: 0x22a242 drops its target, 0x22a2e8 its
aimed bit), at the bullet's 100 m/s for its 100 m, rolling the Damage's 5 to 10 LASER with no
holder's factors (FUN_0022c940). It hits as every bolt does (play_bolts.rs). **The hits follow the
code and aren't confirmed: no take films one** (spec2's S4 isn't staged). The game's shooter is the
turret's weapon, with no holder: FUN_0022bac0 makes the weapon object itself the bolt's attacker
(bolt+0x48, 0x22bb84-0x22bb96) and puts the operator's player slot in +0x6c (0x22bbf6-0x22bc13).
The demo's bolts need a character, so the body stands in (`Launcher::owner`; a bolt never meets
the body), marked as a turret's (`Launcher::turret`, #492): what reads the record's attacker as a
character gets none (`Hit::attacker`). So a character it kills has no killer (`Player::killer`
None; FUN_00157070 drops a non-character attacker, 0x15707d-0x15709f): the cash popup is another's
(pale), no killer's line, no friend's death noise; the hurt line is the hp one, not friendly fire;
a squad member it hits doesn't dodge. The game's brain handler goes on past the
character tests (no EVT_DAMAGED_BY_PC, no EVT_DAMAGED: the turret's weapon has no character
interface) and, when the member knows no enemy, posts EVT_DAMAGED_NO_ENEMIES (0x3e909-0x3e93b: an
object isn't null, 0x3e8ee-0x3e8f0, and isn't of its squad, 0x3e8fc-0x3e903), which the demo now
posts too (#549, [squad/hits-and-deaths.md](../squad/hits-and-deaths.md), "A turret's bolt and
ray"): the member's mode draws GOAL_INVESTIGATE_GUARD, **whose start refuses a contact that is no
character** (FUN_000329f0, 0x32a78), so nothing is seen of it. It holds for a friendly turret's bolt
too (#494), not for a ray's, whose attacker is null. A member holding the turret as a contact with its
ray bit knows an enemy (Turrets 8) and gets EVT_DAMAGE_LIGHT / _HEAVY only.
**A turret's bolt takes no friendly-fire x0.7** (#494): the game's test FUN_0004b9c0 (asked by
FUN_0022c4d0, 0x22c8ac-0x22c8c1) says yes only when the hit's attacker and the victim are both
characters (object type 3, 0x4b9c0-0x4b9d9) with a squad each (0x4b9db-0x4b9ed), and a bolt's
attacker is the turret object, so it says no: **a bolt on a squad mate or a friend does its full
damage**, whoever runs the turret. FUN_0022c4d0 sends no EVT_SHOT_BLOCKED_BY_FRIEND (34) either:
that message goes to the shooter (built with the victim as its contact, FUN_00012320 at 0x22c8dd,
and posted to the attacker's interfaces, 0x22c8f2-0x22c91a) to tell its attack goal that a friend
blocked its shot. (A ray's attacker is null, which FUN_0022c4d0 passes over before it asks,
0x22c8ac-0x22c8b1: Turrets 7.) The demo's hit record takes the share from `Hit::share`
(play_damage.rs: 1 where `Hit::turret` is set, which `Strike::turret` does for a bolt and for a ray,
and the own side's otherwise), and the combat log says "(a friend's, but a turret's: no share)" where
a held gun's friendly hit says "x own side 0.7". `Hit::friendly` itself stays the demo's flag for
"a friend's hit": the victim's brain isn't told of one (play.rs `land_player_shot` and
`land_ai_shot`) and `Cause::friendly` carries it on, which the squad's hit reaction (play_squad_hit.rs
`hit`) never reads for a turret's hit: it returns first, the cause having no attacker (`Cause::by`
None). One thing stays the operator's for now: the victim's brain still learns the body as the one
who hurt it, a hostile's (a friend's isn't told). (**The turret's own AI's bolts have no operator
at all** (Turrets 6, `Launcher::owner` None): nobody to learn, nobody to skip, no x0.7 in either
build.) Checked in the demo, not on a
take (#492; the recipe is [cash-display.md](cash-display.md)'s): Hawk's bolts from the e05 turret
kill a frozen Soldier on take24's roof at 15.80 s, logged "the turret hawk runs -> Shrike
Soldier", "killed by nobody", "+300, another's"; after A at 15.9 s the pale "+ 300" is on screen
half way up, where main's 7663ca2 showed it green.

**The sound listener** (FUN_00178c10). While a session runs the listener is the turret view's eye
(`turret_control::listener`, set by `place_view`): the view's camera has no character for a target,
so the game hears from the camera's own place, as under a cutscene's camera. play.rs `play_sounds`,
play_sound_triggers.rs `listener` and play_effects.rs `start_effects` take it over the body's place.
On e05 the body stands 86 m from the turret, past the muzzle sound's 80 m: heard from the body, the
shots would be silent.

**When nothing runs.** The aim, the zoom and the fire are FUN_0022a7c0's case 3: not for a dead
turret, nor for one being reprogrammed (#479), nor under a menu or a stopped clock (the session
stands, Turrets 2).

**Order.** In `TurretUpdate`: `find_turrets`, `pay_rewards`, `control` (play_turret_control.rs),
`gunner` (play_turret_gun.rs), `slew_turrets`, `pose_turrets`, `place_view`. The gunner runs the
weapon's frames before the slew, as the turret's update runs its weapon first, so a shot leaves
where the barrels pointed before the frame's turn. `pay_rewards` moved ahead of `pose_turrets`
(they share nothing). No system is added outside `TurretUpdate`: the listener is read from a static.

Test hooks (the times are the controlled character's sim time, s):
* `BF_TEST_RSTICK=<s>,<x>,<y>[,<hold s>][;...]` pushes the right stick to (x, y) (right and up
  positive, -1..1) from each time for its hold (1 s without one); `BF_TEST_LSTICK` the left;
  `BF_TEST_RT=<s>,<pull>[,<hold s>][;...]` pulls the right trigger (0..1).
* `BF_TEST_MOUSE=<s>,<dx>,<dy>[,<hold s>][;...]` (#478) moves the mouse dx, dy pixels (right and down
  positive) every frame from each time for its hold (1 s without one), as a captured mouse's motion
  is: it turns the aim as the mouse does in play and moves the HUD's rings (Turrets 4), with the
  mouse captured or not. `BF_TEST_MOUSE_EVERY=<n>` delivers that move once in n frames, n times over
  and none between: a mouse that reports less often than the frames come, a 125 Hz one under a 200 or
  240 Hz screen (the same pixels a second, and the aim turns as far). `BF_TEST_MOUSE_WINDOW=<s>` sets
  the seconds the rings' mouse rate is averaged over, 0 for each frame's own pixels as the rings took
  them before the window (Turrets 4).
* `BF_TEST_STICK_FRESH=1` starts the sticks never moved (the dead zone 0.432 until pushed); `=0` is
  as without it.
* An entry of these hooks that doesn't read (a word, a number short or over) is skipped with a
  warning in the log.
* `BF_TURRET_LOG=1` adds the take-over's muzzle, accuracy and hinges, the team change and each shot
  (its muzzle, the cooldown, the accuracy, the next muzzle); `=2` the gunner every frame (the
  controls as pushed and as read, the trigger, the wanted angles, the hinges, the zoom).
  `BF_SHOT_LOG=1` logs each bolt.
* In play: the mouse turns the wanted angles (0.004 rad a pixel over the zoom), WASD is the left
  stick at a full push, the left button a full pull, and a game pad's sticks and right trigger are
  read raw (`Gamepad::get_unclamped`). bevy_input 0.16.1 keeps the raw value of each axis and
  button and puts its own 0.05 dead zone and rescale only on the change events it sends, so no dead
  zone of Bevy's sits under the game's 0.24. Its 0.01 change threshold stays: a value moves once the
  pad's has moved that far from it.

Verified (`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures; the own-bypass recipe of Turrets 2 with
the hooks below, the take-over at 10.80 s, a take's inputs at its own times + 10 s):
* **The stick curve** (take25's pushes, right stick x, 1.2 s each: `BF_TEST_RSTICK="12.0,0.25,0,1.2;
  14.7,-0.25,0,1.2;..."` up to 1.0, `BF_TURRET_LOG=2`). The wanted yaw moved 0, 0.208, 0.642, 2.753,
  7.307, 20.776 and 68.755 degrees for 0.25, 0.35, 0.40, 0.50, 0.60, 0.75 and 1.0, the formula's to
  0.005. Take25 measured 0, 0.201, 0.636, 2.64-2.70, 7.20-7.21, 19.97-20.65 and 65.5-67.5, 3-5 %
  under as its pushes ramp in over 0.2 s. At a full push the barrels are 14.8 degrees behind at the
  release and reach the wanted yaw 0.33 s after it (take34: up to 12 degrees behind, up to 0.5 s).
* **The limits and the wrap** (take37's: `BF_TEST_RSTICK="12.0,0,1,8;22.0,0,-1,8;32.0,1,0,20;
  54.0,-1,0,20"`). The wanted pitch stops at -19.800 and +23.330, the take's values. The yaw runs on
  through +-180, and with the stick held the barrels turn back once the wanted yaw is half a turn
  ahead: 14.6 s into the push (46.6 s; 180 degrees over the 12.3 a second it gains), the take's
  15 to 16 s into its own (between 37 and 38 s; its full push asked about 56 a second).
* **Both sticks, the diagonal and the zoomed turn** (`BF_TEST_RSTICK="12.0,0.7,0.7,1.2;16.0,1,0,1.2;
  36.0,1,0,1.0" BF_TEST_LSTICK="20.0,1,0,1.2;23.0,-1,0,1.2;26.0,0,-1,1.2;29.0,0,1,1.2"
  BF_TEST_RT="33.0,1.0,6.0"`).
  * The diagonal turns the yaw 19.5 degrees a second (take34: 19) and takes the pitch to its upper
    stop.
  * The left stick turns as the right, 68.755 degrees a push, and takes the pitch to both stops
    (take35).
  * The zoom rises 1.0 a second to 3.0 at 35.0 s; after the release at 39.0 s it is 1.933 at 40.0 s
    and 1.0 at 41.0 s (take31: 1.0 a second up and down).
  * The turn at zoom 3.0 is 19.1 degrees a second (take31: 18.7).
* **The fire** (take28's input: `BF_TEST_RT="12.0,1.0,8.0" BF_TURRET_LOG=1 BF_SHOT_LOG=1`).
  * 80 shots from 12.07 s to 20.00 s, one every 0.1 s, the muzzles in turn from 0, the team 1 to 0
    at the first. Each is a bolt at 100 m/s that ends at its life's end, 96.7 m out (nothing to hit:
    no hostiles).
  * Take28: one every 0.1 s of game time, 42 over its 8 s hold (the game ran at about half speed
    under the hooks), the team 1 to 0 at the first, the muzzle index changing each shot.
  * On screen (frames 180-183 against take28's first shots at 2.47-2.60 s): the green bolt leaves
    one barrel and the flash glows at the other. At zoom 3 (frame 240 against take28 at 7.0 s) the
    view frames the same ridge, the bolts flying toward it.
* **The threshold and the taps** (`BF_TEST_RT="12.0,0.3,1.0;14.0,0.36,1.0;16.0,0.40,1.0;
  18.0,1.0,0.0667;20.0,1.0,0.1333;22.0,1.0,0.2;24.0,1.0,0.4"`).
  * 0.3 and 0.36 fire nothing; 0.40 (byte 102) fires from 16.00 s and changes the team there
    (take30, take32).
  * Taps of 1, 2, 3 and 6 frames fire 1, 2, 2 and 4 shots (take29: a tap always fires at least one).
  * The accuracy is 85.23 at the first shot (80 at the take-over, up 1 a second), the same through
    the hold, then up 1 a second between taps (take28: 90.63 from its first shot to its last).
* **The muzzle sound** (`BF_TEST_RT="12.0,1.0,0.3" BF_SOUND_LOG=1`, muted): h_f06a5d1b at each
  shot's flash, at the muzzle, 3.7 m from the listener, the view's eye. Heard from the body it would
  be 86 m off, past the entry's 80 m.
* **Leaving and taking it again** (`BF_TEST_RSTICK="12.0,1,0,1.0;12.0,0,1,1.0" BF_TEST_RT="13.5,1.0,0.3"
  BF_TEST_VB=36,15.0 BF_TEST_USE="2.0,0.6;16.0,0.6"`: a turn right and up, three shots, A, a
  second bypass). The turret turns back to rest on its own: the second take-over, at 24.20 s, reads
  its hinges at -0.296 and 0 degrees (the yaw stopped inside its AI's 1 degree dead zone, take18's
  rule), its team the 1 it had when first taken (0x22acf0), its next muzzle 1 after the three
  shots, and its accuracy 90, the record's cap again.
* **Leaving at zoom 3** (`BF_TEST_RT="12.0,1.0,8" BF_TEST_RSTICK="13.0,0.75,0,1.2"
  BF_TEST_VB=36,15.0`). A ends the session at 15.13 s after 31 shots. On the first frame back
  (frame 226) the use ring is on the console's button, where the frames after it have it; before
  the ring was placed through the camera's current Projection (hints.md, "In the demo") it sat
  low and left of it for that frame, the turret's narrow lens still in the Camera's matrix.
* **#145's take01** (sticks never moved: `BF_TEST_STICK_FRESH=1 BF_TEST_RSTICK="14.0,0.5,0,1.2;
  16.5,0,0.5,1.2" BF_TEST_RT="19.0,1,0.5"`, frames paired by the cut). The two slow turns are
  small, 0.46 and 1.04 degrees through the fresh dead zone (0.384, then 0.336; the take's 6.25 and
  13.6 px), and the frames after them frame the courtyard as the take's do. The zoom goes to 1.5 and
  back, and the 0.5 s pull fires six shots, as the take's. The demo's first shot comes in the frame
  of the pull; the take's is heard 0.155 s after its pad command and seen at 19.27 s (xemu's
  input and audio delay, not measured apart). The demo's first bolt leaves the other barrel from
  the take's, on purpose: its turret has never fired, so it starts at the code's index 0 (the
  muzzles, above).
* **No turret taken: the same as main** (against main's 385c630, `tools/capture_diff.py frames` and
  `state`, 150 frames each).
  * e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`), e01 (`BF_TEST_FIRE=1`), the
    tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`), e05 (`BF_TEST_FIRE=1`) and Hawk's walk to e05's
    console without the use: 0 frames differ, the state only by entity ids and, on e05, the turret's
    two new components.
  * The own bypass with no stick or trigger: 240 frames, 0 differ.
  * Turrets 1's e05 kill (60 frames, and its 158 timed log lines) and Turrets 2's turret destroyed
    during a session (200 frames): 0 differ.
  * `BF_SCHEDULE_DUMP=1`: every other schedule is main's, system for system.
  * After the review's fixes (the ring's placement, the slew held with max and min, the raw pad
    reads): e34 and e05 again, 0 frames differ, the state as above; the schedules unchanged.
* **A bolt on a friend takes no x0.7** (#494; each run is `bf_play -- --test` (the NPC and warp hooks do nothing
  without it) with `BF_COMBAT_LOG=1 BF_SHOT_LOG=1`, this build against main's 616d82b with the same hooks).
  * Hawk's e05 session (the own-bypass recipe above: `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1
    BF_TEST_SWITCH=0.2 BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6
    BF_TEST_RSTICK="12.0,1,0,1.909;14.5,0,-1,0.33" BF_TEST_RT=15.5,1.0,1.2 BF_TEST_VB=36,17.0,0.2`) on a
    friend (team 0) Soldier on take24's roof that doesn't die (`BF_TEST_NPC="0.3,shrike soldier@e34,friend,dummy,
    42.21,-66.90,47.78" BF_TEST_NPC_HP=1.0,1,5000 BF_TEST_INSTANT_KILL=0`): six bolt hits from 15.80 s, main's
    lines "... x own side 0.7 ..." 1.24, 1.57, 2.09, 2.48, 1.71 and 3.42 HP, this build's "(a friend's, but a
    turret's: no share)" **1.77, 2.24, 2.99, 3.54, 2.44 and 4.89**: the same rolls and parts, each 1/0.7 of
    main's.
  * A real squad mate: Brutus under Hawk, held on that roof (`BF_TEST_TARGET=1 BF_TEST_WARP=
    "0.5,brutus,42.21,-66.90,,47.78"`, the turret's own AI off with `BF_TURRET_AI=0`): main 1.23, 1.55, 2.08, 1.54,
    1.06 and 1.70 HP, this build 1.76, 2.22, 2.97, 2.20, 1.51 and 2.42. The frames differ in nothing but the
    end of his health arc on the radar ring (60 pixels, frames 255 to 299 of 300): he has lost more. With
    Brutus a free member instead (`BF_TEST_ORDER="brutus,guard@0.8" BF_TEST_WARP="0.9,brutus,42.21,-66.90,,47.78"`
    in place of `BF_TEST_TARGET=1` and its warp: Stand Ground, then put on the roof) the same hits come
    with `BF_COMBAT_LOG=1`'s "hit reaction brutus: no attacker (a fall, a liquid, a grenade thrown by no one,
    a turret's shot): nothing" after each: the squad's hit reaction returns on the cause's missing attacker.
  * The turret on its own AI (team 1) firing at Tex 8 m off at take20's place, a team-1 Soldier in the line
    of fire (`BF_MAP=e05 BF_NO_SQUAD=1 BF_TEST_HEALTH=99999 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78
    BF_TEST_NPC="0.3,shrike soldier@e34,enemy,dummy,42.6,-65.7,47.78" BF_TEST_NPC_HP=0.5,1,5000
    BF_TEST_INSTANT_KILL=0`): both builds' hit lines are the same,
    9.28 and 6.74 HP on the Soldier and no friendly factor in either (no operator, so none was ever taken).
  * **A held gun still takes it**: Tex's Saryl-45 on a friend (`BF_CHARACTER=0 BF_NO_SQUAD=1
    BF_TEST_GOTO=4.5,20,4.5,19.5 BF_TEST_NPC="0.5,flint,friend,dummy,5.15,12" BF_TEST_NPC_HP=0.6,1,5000
    BF_TEST_WEAPON=Saryl-45 BF_TEST_TRIGGER=3.0-4.0 BF_TEST_INSTANT_KILL=0`, on the test map): "x own side 0.7"
    7.01 and 7.92 HP in both builds, the frames identical.
  * #492 is as it was (its recipe, [cash-display.md](cash-display.md)): the log is line for line main's, "killed by
    nobody", "+300, another's", and the 300 frames are identical. Scenes with no friendly turret hit are main's:
    e05 (`BF_TEST_FIRE=1` at take20's place, 150 frames), m14_a at the doorway (300), e34, sdm_e34 and the tutorial
    (150 each): 0 frames differ, the state by entity ids only.
* `cargo test`: the sticks' reading (pushed all four ways, and never moved), the trigger's
  threshold, the hooks' parsing (a malformed entry skipped), the slew back to rest (take18's -4.316 degrees: -2.816, -1.316, 0),
  the short way round and the pitch's clamp, and the turret weapon's own `<base>` (rates 4 and 12,
  effect rate 4, the muzzle effect, accuracy 90 and 100, the bullet's 100 m/s and 100 m).

What the demo draws differently (the effects' renderer's, not this ticket's): take28's flashes are
brighter and larger and last long enough that both barrels glow while it fires, where the demo's
show at one barrel at a time; and its bolts are thick green capsules where the demo's are a thin
green line with a blue head (a blue dot, end on, at zoom 3).

**Not here:**
* the turret's HUD, its reticle rings, the stick values they move by and the prompts: Turrets 4 below (#478), which reads the gunner's stick values;
* Y's reprogram and the self-destruct: Turrets 5 below (#479);
* the turret's own AI, its targets and its fire (Turrets 6, #480), and the AI's reactions to the turret's
  shots passing them (play.rs reads only the characters' shots);
* the weapon's own fire sounds: Turrets 11 below (#566; FUN_002326e0, which the code map had read as them, is the pad's
  rumble);
* the shot's view kick (FUN_0006bdd0 with `recoil-per-shot`, which is 0 on every turret);
* the enemies woken while the turret isn't on the player's team yet (FUN_002299b0);
* the collision following the hinges.

### Turrets 4: the turret HUD (#478)

`src/bin/play_turret_hud.rs`, with `glyph_line` in `play_hints.rs` (the two glyph lines), the type's
`ui-data` in `src/bf/turret.rs` (`TurretType::rings`, `reticle_motion`) and the gunner's stick values
and the mouse's (`hud_target`) in `play_turret_gun.rs`. Read from `default.xbe` (each function is
cited in the code and has a row in the [code map](../code-map/README.md): hud.md's FUN_000ca410,
FUN_000ca4e0, 0xca980, 0xca260, FUN_000cade0 and FUN_000caec0, weapons-and-projectiles.md's
FUN_0022aec0 and FUN_0022a7c0, constants.md's 0x38dd38) and from
`todo/233-campaign-turrets/leads2.md` §5, `spec2.md` §3 (**#145's take01**,
`todo/145-hawk-actions/take01-E2-hawk-bypass-herself.mp4`: e05, Hawk bypassing herself and the
turret's first view, with its text, its rings and its fade; not #233's own take01-m14, which is m14's
turret: "take01" in this section is #145's), `spec479.md` (take38's row and its fade-out) and the
takes 25-37 (the rings at a full stick).

While the player runs a turret the character's HUD is gone (Turrets 2) and this is the only HUD: the
controls widget, three concentric rings round the middle of the view and a row of two glyph lines at
its bottom, which fade in together. The game's HUD root for the session (FUN_0022aec0, held by the
controller at +0x44) also holds the banner of the reprogram (#479) beside it; `Nodes::screen` is the
640 x 480 unit screen that one goes into. The widget is made in the take-over's frame, drawn from the
next, and goes with the session (`Session::hud`, `State`). It has a root of its own
(`TurretHudRoot`: the HUD's `HudRoot` is hidden while a session runs). **With the HUD off for the
level** (`BF_NO_HUD` or the Gameplay tab's HUD OFF, `HudOff`) **the rings aren't made, as the
crosshair isn't drawn, and the controls line stays**, as the other hint lines and the use prompt do
(the product owner's choice at the review: the game has no switch for its HUD); the map editor's edit
mode hides all of it, and so does the OPTIONS screen over the paused game while it is up (`update` reads
`HudHidden::settings`, #514: [pause-menu.md](pause-menu.md) "The items", "The HUD goes under the screen").

**The fade** (0xca980). The widget's alpha is -1 when made, 0 after its first update, and then rises
by the frame's dt to 1.0: whole 1.0 s after the first frame it is drawn. The fade-out flag (the
controls' +0x88 bit 1) takes 2 dt a frame instead, down to 0 (`State::fade_out`): a dead turret sets
it (0x22a86a), and so does Y (#479's): at 0x22ac26 when the turret changes team (where the banner
starts too, 0x22ac0b-0x22ac18, and the 2.8 s countdown, 0x22abf2) and at 0x22ac50 when it already
is that team (a 0.5 s countdown, 0x22ac37, and no banner). 0x22abea and 0x22ac2f set something else,
the controller's reprogramming bit (+0x40 bit 0, `Session::reprogramming`), not the flag. The alpha's
byte (the truncated 255 x alpha) is the widget's own, which every draw of its children takes as a
multiplier of theirs. dt is the game's: under the pause it is 0 and the fade stands.

**The rings.** n is the type's ring count (`ui-data`'s h_0e6fd478, held to 3: 3 on the human turret,
1 on the Shrike one). Ring i is a white sprite of the weapon's `reticle` texture (h_f82305d6: a
light grey-blue quarter circle of radius 48 texels, at alpha up to 51/255), drawn four times
mirrored as the quadrants of its box (FUN_000caec0), (1.5 - 0.5 i) x 128 units across, 192, 128 and
64, at alpha 1.0, 0.7 and 0.4 (bytes 255, 178 and 101), centred in the 640 x 480 view. The
circles drawn peak at 70, 47 and 23 units from the centre, at 20, 14 and 8 % of the texture's colour:
the texture's alpha peaks at about 46.6 of its 64 texels, 0.73 of the way from the centre to the box's
edge (96, 64 and 32 units out). 72, 48 and 24 units are where the texture's outer edge (its 48th
texel) falls, not the circle. take01's mean over its 72 frames has the peaks at 70.3, 46.7 and 23.0.

**The motion.** On a type with `enable-reticule-motion` (h_f27b13b7: the human turret) ring i is
moved by 8 i units x the smoothed stick, the sum truncated: the first stands, the second goes 8 units
and the third 16 toward a full push. The smoothed sticks chase the gunner's values (x^3 and y^3 x
the aim-invert sign, written at 0x22acbd; 0 while the turret is dead or being reprogrammed) at 2.0 a
second without overshoot (FUN_000cade0): a full push takes 0.5 s, and so does a release. The rings
go the way the stick does, up for a push up. **The mouse is the demo's own input** (the game has none:
the pad path above is the game's, to the bit): a mouse turn moves the rings as a stick push of the
same turn rate would. The mouse turns the wanted angles by its pixels x 0.004 x Mouse Sensitivity
(`Settings::mouse_turn`) over the zoom, where a stick turns them by its cubed value x dt over the
zoom, so a mouse turning at r pixels a second is a push of r x that in the cubed units, added to the
pad's and held to a full push (`hud_target`: 250 px a second at a sensitivity of 1, 16.7 px a frame
at 15 fps, is a full one). With the mouse still the target is the pad's alone, to the bit.
**The rate is averaged over the last 50 ms of frames** (`MouseRate`, `MOUSE_WINDOW`, the demo's own
choice): the sum of the frames' pixels over the sum of their times, or the frame alone when it is 50 ms
or more (the captures' 66.7 ms). A frame has the mouse's pixels since the frame before, and a mouse
reports 125 times a second (8 ms; better ones 500 or 1000) where a 144, 200 or 240 Hz screen draws every
7, 5 or 4 ms, so many frames carry none. The chase is a fixed 2.0 a second each way, so with each
frame's own pixels the frames with no report took the target back to the pad's and cancelled the
frames that moved: at 125 Hz reports and the frames of a 144 Hz screen the rings ran at three quarters
of their speed, at 200 Hz a quarter, and at 240 Hz hardly moved (the numbers are under "Verified").

**The lines.** Line 1 is the glyph of VB 36 (A, the push at 0xca74f) and h_0454cb4d "to disconnect"
(0xca77b); line 2 the glyph of VB 10 (Y, pushed at 0xca804) and h_ec88179e "to reprogram" for a body
with System Bypass (Hawk), else h_f56469f6 "to self-destruct" (the build's text 0xca830 as the
default, 0xca894 and 0xca8ac; the update sets it every frame, 0xcaac3 and 0xcaad1), on the type's
+0x295 byte, tested at 0xca85f and 0xcaab2. Both are the hint lines' glyph lines (`glyph_line`: the
body font at 14 points, pale blue over a shadow, the glyph in the icon font), 133 and 131 units wide
(146 for the self-destruct).
The pair is centred with 25 units between, at x 175 and 333 (168 and 326 with the self-destruct), with
their top at the safe area's bottom (FUN_000b2770: 439) less 25, the height of line 2: 414. Line 2 is
hidden when the body has bypass and the squad's team (0) already is the turret's kept team: nothing
to reprogram (the build's rule, 0xca83a-0xca89e: the bypass test 0xca85f, the team compare
0xca869-0xca872, the hidden bit set at 0xca87c and cleared at 0xca884 and 0xca89e); line 1 then
stands at 241, a hidden line counting 0 wide with its 25 kept. The game's turrets are on another team
at the take-over, so it shows only under `BF_TEST_TURRET_TEAM`. The game's update places the lines
(0xcabc9-0xcac7d) before the rings' loop (0xcac81-0xcad83, which holds the motion test 0xcad67 and the
step 0xcad73).

**The blend** (a fit, not the game's). The console blends the stored sRGB values and Bevy's UI
blends in linear light, which lifts a light layer over a darker picture 1.4 to 1.7 times as much. The
text and the glyphs take the HUD fade's power (`hud_fade::drawn_level`, 1.4), the shadow the dark
layers' (2.2, as the hint lines'), and the rings a scale of their tint alpha, `RING_TINT` 2/3: first
order in the alpha, so the same at every point of the fade. Its measurement is under "Verified".

**Order.** `turret_hud::update` is in `TurretUpdate` after the gunner, which writes its stick
values (the game's 0x22acbd, then its HUD update 0x22acd7), and before the slew (explicit:
`.after(turret_gun::gunner).before(turrets::slew_turrets)`; `BF_SCHEDULE_DUMP=1`: the one change to
any schedule). Nothing is added to `Update`.

Test hooks (the times are the controlled character's sim time, s; the others are Turrets 2's and 3's):
* `BF_TURRET_LOG=1` also logs the HUD made (the rings, the line widths and places) and its fade-out
  starting; `=2` its alpha, byte and smoothed sticks every frame.
* `BF_TEST_TURRET_TEAM=<team>` puts the turret on that team as the player takes it over (the kept team
  too), to see line 2 hidden for Hawk with `0` (and Y a plain disconnect, Turrets 5); a value that isn't a
  whole number is said at the take-over and left out (#540). A turret's team at a sim time is Turrets 8's `BF_TEST_TURRET_SIDE`.
* `BF_TEST_TURRET_HUD=<rings>[,<motion 0|1>[,<bypass 0|1>]]` makes the HUD with that many rings, with
  or without their motion, for a body with or without System Bypass: the Shrike turrets' (`1,0`) and
  the self-destruct line (`3,1,0`: the human turret's rings and motion) on e05, where the only user is
  Hawk (m09's consoles give a real Tex their Shrike turrets since #481, Turrets 9). The ring count is
  required; a switch left out keeps the real value. The bypass value is Y's too (Turrets 5): `3,1,0`
  makes Y a self-destruct.
* `BF_TEST_MOUSE=<s>,<dx>,<dy>[,<hold s>]` (Turrets 3's list) moves the mouse as a captured mouse
  does, for the rings' mouse follow; `BF_TEST_MOUSE_EVERY=<n>` makes it a mouse slower than the
  frames, and `BF_TEST_MOUSE_WINDOW=<s>` sets the window the rings average it over (0: each frame's
  own pixels), for a screen faster than the mouse (`BF_CAPTURE_FPS=240` makes the case).
* The rest are the existing ones: `BF_TEST_RSTICK` and `BF_TEST_LSTICK` push the sticks the rings
  follow, `BF_TEST_VB=36,<s>` presses A, `BF_TEST_HIT` and `BF_TEST_HIT_NEAR` destroy the turret,
  `BF_NO_HUD=1` (or `BF_SETTINGS=<a file>` with `hud = false` under `[gameplay]`) and
  `BF_TEST_PAUSE`.

Verified (`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures; the own-bypass recipe of Turrets 2 with
the hooks below; the take-over at 10.80 s, frame 161; against main's 1b715ba and the takes):
* **The fade** (`BF_TURRET_LOG=2`). Alpha -1 at the take-over's frame (nothing drawn), 0 at 10.87 s
  (frame 162, still nothing), 0.067 (byte 17) at 10.93 s, and 1.000 at 11.87 s: 1.067 s after the cut,
  as take01 (whole at its frame 716, 1.07 s after its cut). Under `BF_TEST_PAUSE="esc@11.3;key:space@12.5"`
  the alpha stands at 0.467 for the whole pause and goes on at 0.533 the frame after it.
* **The rings against take01** (the radial profile round the view's middle, (640, 360) px in the
  1280 x 720 frames, of the HUD frames less the frame before the fade: take01 12.00 to 13.70 s less
  10.90 s, the demo's frames 190, 195 and 199 less frame 162). Peaks at 105, 70 and 35 px (take01:
  105, 70 and 34); heights 12.9, 7.1 and 2.8 levels in take01 and 13.8, 6.8 and 3.6 in the demo with
  `RING_TINT` 2/3 (19.2, 10.0 and 5.3 without it: 0.67, 0.71 and 0.53 of them). The take's backdrop at
  those radii is a stored 74 to 89 and the demo's 80 to 101. Side by side with the contrast stretched,
  the outer and the middle ring show in both and the inner one faintly.
* **The row against take38 and take01** (the bright pixels of units y 410-440 in clusters along x).
  Take38 at 1.0 s: x 179.3-188.0 (the A), 202.7-216.7 and 223.3-308.0 ("to disconnect"), 336.7-349.3
  (the Y), 360.0-374.7 and 381.3-462.7 ("to reprogram"); the demo's frame 199: 178.7-188.0,
  202.0-216.7, 223.3-308.0, 336.0-348.7, 360.0-374.7, 381.3-462.7. Take01 at 12.00 s is take38's to
  the unit. In y: 416.0-436.7 in the takes, 417.3-436.7 in the demo (the glyphs' top row, the hint
  lines' rect: found below).
* **The motion at a full stick** (`BF_TEST_RSTICK="12.0,1,0,1.6"`; the rings' centres fitted by an
  annulus matched filter on the high-passed mean of ten held frames, 190-199; the take's are the mean
  of the 12 frames of its full push, 0.05 s apart).
  * A push right: take25 (35.0 to 35.55 s) (640, 360), (651, 358) and (662, 358) for rings 1 to 3;
    the demo (640, 360), (651, 359) and (663, 360). 0, 12 and 24 px are the code's.
  * A push down: take26 (37.7 to 38.25 s) the middle ring at (639, 370), 10 px down; its inner ring
    isn't found in the sky and the horizon. A push up (the demo, `BF_TEST_RSTICK="12.0,0,1,1.6"`):
    the middle ring at (639, 348), 12 px up; the take's (35.0 to 35.55 s) arcs sit up by the same
    by eye, the inner one lost in the horizon's lines.
  * The left stick down-left (`BF_TEST_LSTICK="12.0,-1,-1,1.6"`): (640, 359), (627, 372), (615, 383),
    that is -13, +12 and -25, +23 px (12 and 24 expected).
  * The smoothed sticks in the log: 0.133, 0.533 and 0.933 at 12.0, 12.2 and 12.4 s for a push from
    12.0 s, 1.000 from 12.6 s; 0.867, 0.467 and 0.067 at 13.6, 13.8 and 14.0 s after the release at 13.6.
* **The mouse follows as a stick of its turn rate** (the demo's own input; the pad's path above is
  the game's, held to the bit by a unit test with the mouse still). `BF_TEST_MOUSE="12.0,17,0,1.6"`
  (17 px a frame to the right; 17 x 0.004 x 15 = 1.02, a full push): the smoothed sticks are
  `BF_TEST_RSTICK="12.0,1,0,1.6"`'s value for value (0.133, 0.267, 0.400 ... 1.000, the target
  1.000) and the rings' centres the same, (640, 360), (651, 359) and (663, 360).
  `BF_TEST_MOUSE="12.0,0,6,1.6"` (6 mouse px down a frame, 6 x 0.004 x 15 = 0.36): the target 0.360,
  the smoothed 0.133, 0.267 and 0.360 from 12.0 s, and the middle ring at (639, 362) on the 1280 x 720
  frame, 2 screen px down of its rest place (640, 360). The code's move is 8 x 0.36 = 2.88 truncated
  to 2 units, which is 3 px at 1.5 px a unit; the fit is good to about a pixel. The inner ring is
  lost in the sky. With the 50 ms window these three runs (and the take-over run with no hook) log
  the same gunner and HUD lines as before it, line for line, and draw the same frames: at 15 fps a
  frame is its own window.
* **A screen faster than the mouse** (the window, `MouseRate`). A 125 Hz mouse reporting 2 px (250 px a
  second, a full push) through `MouseRate`, `hud_target` and the chase, in `cargo test -- --nocapture`
  (`the_rings_follow_a_mouse_at_every_frame_rate`): the smoothed stick after a quarter of a second
  (the full run is 0.5; 0.267 s at 15 and 30 Hz, 0.533), with the window / on each frame's own pixels:
  15 Hz 0.533 / 0.533, 30 Hz 0.533 / 0.533, 60 Hz 0.500 / 0.500, 144 Hz 0.486 / 0.375, 200 Hz
  0.490 / 0.130, 240 Hz 0.492 / 0.025. In the game, `BF_CAPTURE_FPS=240 BF_CAPTURE_EVERY=120
  BF_CAPTURE_FRAMES=3600 BF_TURRET_LOG=2 BF_TEST_MOUSE="12.0,1,0,1.6" BF_TEST_MOUSE_EVERY=2` (2 px every
  other frame, 240 px a second, a push of 0.96: a 120 Hz mouse under a 240 Hz screen): the smoothed
  stick 0.492 at 12.25 s and 0.960 from 12.50 s, 0.668 at 13.75 s and 0 from 14.25 s after the release at
  13.6, as with a report in every frame (no `EVERY`: 0.500, 0.960, 0.660, 0). With `BF_TEST_MOUSE_WINDOW=0`
  (each frame's own pixels, the rings as they were) it stands at 0.008 from 12.25 s to 13.50 s while
  the target flips between 1.000 and 0. The rings' centres (the annulus fit on the mean of the frames
  at 12.50, 13.00 and 13.50 s): (640, 360), (650, 359) and (662, 360) with the window; (639, 360), (650,
  359) and (663, 360) with a report in every frame; (640, 360), (639, 359) and (640, 359) without it,
  unmoved. The code's moves for 0.96 are 7 and 15 units, 10.5 and 22.5 px.
* **The dash under the glyphs** (the tester's finding on the 5417c52 build: a 1 px tall light dash
  under the Y glyph, x 662-675 at y 658 px of the 1280 x 720 frame, in every frame with the row, not in
  the takes). The icon cells' rect ends at row 393.17 of the icon atlas (h_0b630034: `ICON_GLYPHS`'
  corners), 0.17 into row 393, which holds other art (a white block at x 113-120 under Y, the Black
  button's dark top edge under A), and Bevy's bilinear magnification at 1.5 px a unit takes about a
  third of that row into the node's last pixel row. The game point-samples its cells at 1:1 and shows
  nothing. Row 658 against the mean of the rows above and below it: under Y (x 660-679) +10.2 levels
  (up to +20.8), under A (x 424-455) -2.5 (down to -11.5) on the 5417c52 build; +0.1 (max +1.0) and +0.0
  (min -2.8) now, main's own backdrop there (main's frames with no HUD, the same rows). The row
  trimmed each icon cell to the centre of its last whole texel row, 392.5, with the node's height cut by
  the same share and a hundredth of a unit (`icon_trimmed`, `TRIM_HAIR`; rows 391 and 392 under both cells
  are empty, the ink ending at 390, so nothing visible was cut). **#542 replaced the trim**: at 1920 x 1080
  (2.25 px a unit) and 2560 x 1440 the node's rounded pixel height changed the glyph's scale and moved its
  edges by up to 91 levels, so the row and the hint lines now draw from a copy of the atlas with a blank
  row added under the first row of cells (`hints::icon_atlas`, [hints.md](../hints.md) "The icon cells'
  bottom row (#542)"): the node and the rect are the record's, no dash at any size, and this row is within
  2 levels of the trimmed one's at 1280 x 720 (frames 164-299 of the e05 recipe, 136 frames differing by 1 to 2).
  The glyphs' other rows were within 2 levels of the 5417c52 build's.
* **A** (`BF_TEST_VB=36,15.0`). The HUD is on frames 163-225; the cut back to Hawk (frame 226) has
  the character's HUD and the prompt, and no turret HUD. Frames 226-239 are main's.
* **Line 2 hidden** (`BF_TEST_TURRET_TEAM=0`): "to disconnect" alone, at x 241, as the code places it.
* **The Shrike's HUD and the self-destruct** (`BF_TEST_TURRET_HUD=1,0,0` with a full push right): one
  ring of 192 units, still at (640, 360) while the sticks are pushed, and "to self-destruct", the lines
  133 and 146 wide at x 168 and 326 ("to disconnect" first at x 168, "to self-destruct" second at x 326: take39's A icon is
  at ink x 172.0 and its Y icon at 330.3, spec481 §2.4). A real Shrike session draws the same since #481 (Turrets 9: a Tex at
  m09_b's console, the log's "HUD: 1 ring(s), lines 133 and 146 wide, at x 168 and 326").
* **The dead turret** (`BF_TEST_HIT=12.0,12.2 BF_TEST_HIT_NEAR=42.21,-58.90 BF_TURRET_LOG=2`). "HUD
  fades out (the turret is dead)" at 12.27 s, and the break and the cut at 12.33 s: the fade-out draws
  for one frame (alpha 0.867).
* **HUD off** (the take-over run, 200 frames, `BF_TURRET_LOG=1`: "HUD: 0 ring(s) (the HUD is off: no
  rings), lines 133 and 131 wide, at x 175 and 333, top 414"). With `BF_NO_HUD=1` the rings are gone
  and the row stays, as the use prompt does (frame 199: the pale-blue "[A] to disconnect" and "[Y] to
  reprogram" over the turret's top, no ring, no crosshair). Against main's run with `BF_NO_HUD=1`,
  frames 0-162 are the same and 163-199 differ only in x 424-856, y 626-656 px, the row (the rings'
  rectangle is main's). A settings file with `hud = false` under `[gameplay]` (`BF_SETTINGS=<file>`,
  no `BF_NO_HUD`) gives the same 200 frames as the hook: 0 differ. The Gameplay tab's HUD row, OFF
  (`BF_MENU_SCREEN=options BF_MENU_PICK=2 BF_MENU_PRESS="down@0.3;down@0.6;down@0.9;down@1.2"
  BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=130`, a copy of that file): "Hide the HUD: radar, bars, weapon
  and item boxes, messages, cash, / turret rings and title card. The Squad Command menu, item list and
  / turret controls still show. A change comes with the next level." in three lines inside the box's
  frame; ON: "Show the HUD: ..., cash, / turret rings and title card. A change comes with the next
  level." in two.
* **No HUD path: the same as main** (`tools/capture_diff.py frames`, the final build against
  main's 1b715ba, the same hooks on both). The tutorial, sdm_e34 and e34, 120 frames each: 0 differ.
  The take-over run, 200 frames: 0-162 are main's, 163-199 differ only in the rectangle x 424-856, y
  246-656 px (the rings and the row; at most 247 of 255). With the A at 15.0 s: 163-225 differ the
  same way and 226-239 are main's. `BF_SCHEDULE_DUMP=1` (sorted, e05): every schedule but
  `TurretUpdate` is main's, system for system; `TurretUpdate` is main's with `turret_hud::update` at
  index 6, between the gunner (4) and the slew (8, main's 6), and a sync point after it (7); the pose
  and the view follow at 9 and 10 (main's 7 and 8).
* `cargo test`: the fade (first update, 1 s in at any frame rate, 0.5 s out, the pause), the chase
  (2.0 a second, no overshoot, from either side), the rings (192, 128 and 64 units, bytes 255, 178
  and 101, 8 and 16 units of motion, the truncation, none without the motion), the lines (175, 333
  and 414; 241 hidden; 168 and 326; the safe bottom 439), the shadow, the hook's parsing, the HUD
  off (`rings_made`: none of the rings, whatever the count), the rings' sticks (`hud_target`: the pad's
  values to the bit with the mouse still, the mouse as a push of its turn rate, signed, summed and
  held to 1), the mouse's rate over 50 ms (`MouseRate`: a mouse moving every other frame reads one
  rate on the frames with and without a move, still for a window it reads exactly 0 and the pad's
  value to the bit, a 15 fps frame is its own window, a window of 0 is each frame alone), the rings
  under a 125 Hz mouse at six frame rates, the icon atlas's blank row (`icon_atlas`, `icon_rect`); and the Shrike's
  `ui-data` (1 ring, no motion, a count over 3 held to it).

What differs from the game, the demo's own: the mouse (the game has none) moves the rings as a stick
push of its turn rate, averaged over the last 50 ms of frames; the icon cells of the row are drawn
from the demo's copy of the atlas, with a blank row under the first row of cells (`hints::icon_atlas`,
[hints.md](../hints.md) "The icon cells' bottom row (#542)"; the bilinear filter's dash, above); the HUD setting's OFF takes the
rings and leaves the controls line (the game has no switch for its HUD); the rings' blend is a fit
that depends on the picture (2/3 suits e05's sky and ground; a darker backdrop would want less, and
the inner ring is 0.8 levels brighter than take01's); the A and Y glyphs' top row is 1.3 units short
of the takes' (the hint lines' cell rect, which this takes as it is); the mission's title card shows
through the session on e05 (the recipe starts the level at the console, inside the card's 16 s:
Turrets 2); and a dead turret's fade-out lasts one frame, the break coming the frame after its death
(Turrets 2).

**Not here:**
* the banner "REPROGRAMMING TURRET" (class 0xfcd4cbce, FUN_000cb020 and 0xcb100) and Y itself: Turrets 5
  below (#479). The banner hangs from the same root (+0x3c), so `Nodes::screen` keeps the 640 x 480
  unit screen for it (`State::screen`); Y's accepted press sets the session's reprogramming bit
  (the game sets the fade-out flag with it: 0x22ac26 for a new team, 0x22ac50 for the same one),
  which `update` reads as the flag, as it reads the dead turret's;
* the HUD of a view smaller than 600 x 400 or a split screen (the rings' base 96 and 64, the fonts 12
  and 10): the demo has one view size;
* the widget's fade with a cutscene's letterbox (a turret run during a cutscene is no case the game
  makes);
* a real Shrike session is Turrets 9's (#481): m09's consoles' chains run for Tex and for Hawk, and the Shrike HUD
  (one ring, no motion, "to self-destruct" for Tex, "to reprogram" for Hawk) is the one the real session shows.

### Turrets 5: Y reprograms or self-destructs a turret (#479)

`src/bin/play_turret_reprogram.rs` (Y's three cases, the banner, the self-destruct), with Y's branch in
`control` (`play_turret_control.rs`: Y and A are read in the one call, Y first), `die` in `play_turrets.rs`
(the kill reward, which `pay_rewards` shares), `Scenery::hurt_now` in `play_scenery.rs` (a hit dealt in the
caller's frame) and the three watch columns on the AI's rows (`play_turret_ai.rs`). Read from `default.xbe`
(each function is cited in the code and has a row in the [code map](../code-map/README.md):
weapons-and-projectiles.md's FUN_0022a7c0, 0x22acf0 and 0x22a450, hud.md's FUN_000cb020 / 0xcb100 and 0xca980,
damage-and-combat.md's FUN_00223160, FUN_00157070 and FUN_00157260, constants.md's 0x3a4fdc, 0x3a5008, 0x3a5038
and 0x3a4f74) and from `todo/233-campaign-turrets/leads2.md` §17-§18, `spec479.md` (the tester's numbers) and
#233's takes 38-45 (`notes.md`: the reprogram on e05 with Hawk, the plain disconnect, and the self-destruct
on m09_b's Shrike turret with Tex).

**What Y does** (FUN_0022a7c0's case 3, 0x22ab7d-0x22ac74: a living turret that isn't being reprogrammed).
Y is VB 10 over 0.5, a press edge (the demo's Q, the pad's North: `play_hints.rs`), read after the aim, the zoom
and the fire and before A, in the same call and not as an else. Which of three things it is depends on the body
(slot+0x18, the character the player left) and the kept team (controller+0x34, the team the turret goes back to):

| The body | The kept team | What happens |
|---|---|---|
| has no System Bypass (Tex, Brutus, Flint) | any | **self-destruct**: the turret takes 10 x its hit points (FUN_00223160, DTYPE_NORMAL, no attacker) |
| has System Bypass (Hawk) | not the body's | **reprogram**: the kept team becomes the body's, the controls die, the countdown is 2.8 s, the banner crosses the screen |
| has System Bypass | already the body's | **plain disconnect**: the same, with a 0.5 s countdown and no banner (the second use of a reprogrammed turret) |

* **The reprogram and the plain disconnect** set the controller's reprogramming bit (`Session::reprogramming`)
  and its countdown (`Session::countdown`: 2.8, 0x40333333, or 0.5, 0x3f000000); the controls widget fades out
  on the bit (Turrets 4: 2 dt a frame, 0.5 s). From the next frame on `control` counts the countdown down as it
  does a dead turret's, the gunner does nothing (`gunner` returns at once for a reprogramming turret: A, both
  sticks, the trigger and Y itself are dead, takes 43 and 44), and past 0 the session ends as A's does
  (`End::Countdown`). The release gives the body back and the turret goes to the kept team, the squad's, with
  its AI on (0x22acf0: `team 0 tfl 07` in take38's watch rows).
* **The self-destruct** is done in the frame of the press (`reprogram::self_destruct`): the turret's hit
  points x 10 (`SELF_DESTRUCT_FACTOR`, 1400 on the Shrike turret of take40, 500 on e05's) go through the scenery's own
  damage path (`Scenery::hurt_now`), the turret dies, and `turrets::die` pays its kill reward with no
  attacker: type's reward x (1 + 0.1 x difficulty), to the squad, as another's (the pale popup): 1500 x 0.6 =
  **+ 900** on the Shrike turret in take41's first on-foot frame, 1000 x 0.6 = **+ 600** on e05's. The release
  follows in the same frame, so the picture cuts back to the body in one frame with no fade and the controls
  widget is whole in the last turret frame (a self-destruct doesn't set the fade-out flag). The turret's debris
  and the DESTROYED the property triggers read come the frame after, as for any kill (`State::Queued`, the
  triggers' update). The reward is paid once: `die` pays only the call that clears the turret's alive bit, so
  `pay_rewards` (and a shot after the self-destruct) can't pay it again. A turret with nothing to hurt (no
  breakable in the scenery's list: none a level places, and no case of the game's, whose turret always has the
  combat target the damage goes to) does nothing for Y and the player stays; `control` prints that press.
* **The banner** (class 0xfcd4cbce, FUN_000cb020 and 0xcb100) is the HUD root's second child. One text, h_02bc0fd0
  "REPROGRAMMING TURRET", in the heading font h_097ecc77 at 24 (`HEADING24`), the hint words' colour (192, 215, 255)
  with their one-unit shadow, started by the reprogram only. Each frame its t gains 0.6 dt, its x is 640 less the
  whole units of 640 x t (in from the right edge, 384 units a second), its top is at y 240 (the ink's rows 248.0-268.7:
  the caps' centre at 258) and past t = 2 it stops. The countdown ends at t = 1.68, with the text (425 units of pen,
  423 of ink) just gone off the left edge. The text is made under `Nodes::screen` (`State::screen`) in a clip, a
  node the size of that 4:3 screen (`clip_node`), because the game's picture ends at its edges and the demo's
  window is wider (the record text's own node doesn't clip), and goes with the session's HUD.

The order of the frame's checks (the body gone, the turret gone, the countdown, the dead body, then Y and A in one
pass) is `decide` in `play_turret_control.rs`, a function of plain values with unit tests: Y and A in one frame
reprogram and then let go, a self-destruct ends the frame once whatever A does, the countdown ends at under 0.

Where Y sits among the systems: `control` runs it (so it comes before the gunner of the same frame: in the game
the aim, the zoom and the fire of that frame run before Y, so the Y frame reads no stick here, a difference of
one frame of aim, and a shot pressed in the very frame of Y is lost; the controls are dead from the next frame
on in both). `banner` is in `TurretUpdate` after the HUD's `update` (which makes the nodes it hangs under) and
before the AI's `drive` and the slew; `BF_SCHEDULE_DUMP=1` against main shows that system (and its `apply_deferred`)
as the only change to any schedule. Nothing is added to `Update`.

Test hooks (the times are the controlled character's sim time, s):
* `BF_TEST_VB=10,<s>[,<hold s>]` presses Y at that time (play_hints.rs, the existing hook: a press button counts
  its first frame, as the pad's mode 1 does); the press lands about two frames after its time. On e05, with the
  own-bypass recipe of Turrets 2 (the take-over at 10.80 s), `BF_TEST_VB=10,12.0` is the **reprogram**.
* The **plain disconnect** needs the kept team to be the body's: `BF_TEST_TURRET_TEAM=0` (Turrets 4's hook) puts
  the turret on the squad's team as it is taken, or reprogram it and take it again (the second take-over keeps
  team 0: `BF_TEST_USE="2.0,0.6;17.0,0.6" BF_TEST_VB="10,12.0;10,27.0"`).
* The **self-destruct** needs a body without System Bypass. e05's only user is Hawk, so there Y reads the same switch as
  the HUD's line 2: `BF_TEST_TURRET_HUD=3,1,0` (the human turret's rings and motion, the bypass byte off) makes Hawk a body
  without the skill for the HUD and for Y. `BF_CHARACTER=tex` with `BF_TEST_TURRET_TAKE=<s>,h_e6c32f56` (Turrets 2) is a
  real non-bypass body, but e05's opening cutscene (letterbox, its camera) runs the first ~20 s: take the turret after it.
  m09's consoles give a real Tex the turret by the level's own chain (Turrets 9, #481: `BF_CHARACTER=tex`, `BF_TEST_GOTO` to
  the console, `BF_TEST_USE`, `BF_TEST_VB=10,3.5`).
* `BF_TURRET_LOG=1` logs Y's case ("reprogramming, the kept team 1 -> 0 (the body's), 2.8 s, the banner",
  "the kept team 0 is the body's: a plain disconnect, 0.5 s, no banner", "the body can't bypass: the turret
  destroys itself"), the banner's start and end, and the self-destruct's hit points and what was dealt;
  `=3` adds `ctlkt` (the kept team), `rp` (the reprogramming bit) and `cnt` (the countdown) to the AI's watch row of
  the turret a session runs, the names of #233's watch logs, so a run reads against take38's csv. `BF_CASH_LOG=1`
  shows the payment.

Verified (`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures at 15 fps unless said; frame N is at 0.067 + N/15 s; the
own-bypass recipe `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6`; take-over at 10.80 s, frame 161;
the press at 12.13 s, frame 181; against main's 5b5237a and take38-take45):
* **The reprogram** (`BF_TEST_VB=10,12.0 BF_TURRET_LOG=3`). "Y: reprogramming, the kept team 1 -> 0 (the body's), 2.8 s"
  at 12.13 s with `ctlkt 0 rp 1 cnt 2.800` on that frame's row, the countdown falling by the frame's dt, and "left after
  4.13 s: the countdown ran out" at 14.93 s: **2.80 s after the press** (frame 223 is the cut back to Hawk, with
  his HUD; the take's spec: 2.80 +- 0.04 of game time). The turret's row at 14.93 s is `tfl 07 team 0`; the hinges
  stand. At the game's 30 Hz step (`BF_CAPTURE_FPS=30`) the press is at 12.03 s and the release at 14.87 s,
  85 frames, 2.83 s of dt: the countdown is read after each frame's subtraction, so it ends on the first frame
  whose sum passes 2.8.
  * **The banner** (frames 181-221), measured on the **full 1280 x 720 frames** (the picture is the 4:3 part,
    columns 160-1119; the units below are its own) against main's run of the same hooks (main ignores Y, so the
    two runs are the same but for the banner and the fade): the ink's left edge 616.7 units at frame 181 and
    25.6 units less each frame (0.6 W a game second: 384 units, take38's 0.587 W of its video second), 423.3 units
    wide at frame 200 (take38: 422.7, take42: 422), rows 248.7-268.7 (take38: 248.0-268.7), its left edge at 1.3
    units on frame 205, only the "T" of "TURRET" left at the picture's left edge on frame 221 and nothing on frame
    222. **Clipped at the picture's edges, as take38's:** the ink lies in columns 160-1119 on every frame, and
    the two side strips (x < 160 and x >= 1120) are pixel-identical to main's on frames 178-222 (the text is
    in a node the size of the 4:3 screen that clips it: `clip_node`; a first version drew "REPROG" in the right strip on
    frame 181 and "TURRET" in the left on frames 221-222, which crops of the 4:3 picture don't show). The colour
    is the hint words' and its shadow one unit down and to the right, as take38's (the frames side by side: the
    font, size and place are the same).
  * **The controls fade** (Turrets 4): the widget draws whole on frame 180 and fades out by 2 dt a frame, 0.5 s
    (frames 181-188, the line's brightest pixel 255, 235, 213, 191, ... down to the backdrop's), then the cut.
  * **Dead controls** (`BF_TEST_VB="10,12.0;36,13.1" BF_TEST_RSTICK="12.4,1,0,1.6" BF_TEST_RT="12.3,1.0,2.0"
    BF_SHOT_LOG=1 BF_TURRET_LOG=3`: A 1 s into the countdown, the right stick full right from 12.4 to 14.0 s, RT full
    from 12.3 s for 2 s). The session runs to the countdown's end at 14.93 s: A doesn't end it, `jy` and `jp` stay
    0.000 on every row, no shot, the team stays 1 until the release. The same inputs without Y (`BF_TEST_VB=36,99`)
    turn the hinge to -53.6 degrees, fire 20 shots from 12.33 s and put the turret on team 0 at the first. (An RT held
    through the cut can't be driven: `BF_TEST_RT` reaches only the turret's gunner, not the body.)
* **The plain disconnect** (`BF_TEST_TURRET_TEAM=0`, `BF_TEST_VB=10,12.0`). Line 2 is hidden (Turrets 4) and Y gives
  "the kept team 0 is the body's: a plain disconnect, 0.5 s, no banner" at 12.13 s, no banner, the widget fading out
  in the same 0.5 s (frames 181-188) and the cut back on frame 189, **0.53 s after the press** (the countdown 0.5
  runs under 0 on the 8th frame of 0.067; take45: 0.509 s). The kept team stays 0 and the turret ends as it was.
* **A second use** (`BF_TEST_USE="2.0,0.6;17.0,0.6" BF_TEST_VB="10,12.0;10,27.0"`). The reprogram as above, the cut back at 14.93 s
  with `team 0`; the second take-over at 25.13 s (frame 376) keeps team 0, so the HUD makes "to disconnect" alone
  (the log: "lines 133 and 131 wide (the second hidden), at x 241 and 399"), whose ink starts at **x 245.3** on
  frame 400 (take45's 245.3);
  Y at 27.07 s is a plain 0.5 s with no banner and the cut back at 27.60 s (frame 413).
* **The self-destruct** (`BF_TEST_TURRET_HUD=3,1,0 BF_TEST_VB=10,12.0 BF_CASH_LOG=1`). The take-over's HUD
  shows "to disconnect" and "to self-destruct" (Turrets 4); Y at 12.13 s: "the body can't bypass: the turret
  destroys itself", "50.0 hit points, 500.0 dealt (NORMAL, no attacker), dead, its reward paid", "cash +600
  (FUN_00157070: ... destroyed by nobody: 1000 x 0.60, to the squad)" and "cash display: +600, another's", and
  "left after 1.33 s: Y: the turret destroyed itself", all in the one frame. Frame 180 is the last turret frame, with
  the controls whole; **frame 181 is the cut back to Hawk** (the mean change from frame 180 is 67 of 255 against 0.1
  between the turret frames) with the HUD and the pale "+ 600" in the cash popup's place, as take41's first on-foot
  frame has its "+ 900"; the prompt follows on frame 182 (Turrets 2's one-frame lag). The turret breaks the frame
  after, as a shot one does. e05's property trigger (Turrets 1: it takes h_0a86839d's reticule-action away, the
  radar target at (73.5, 41.7, -37.7)) doesn't name Hawk's console h_e2b59f15, so Hawk's prompt stays after the
  self-destruct on e05; the spec's "console dead" is m09's (each of its eight consoles has a property trigger that takes its
  reticule-action away), which the demo shows since #481: Turrets 9's `BF_TEST_VB=10,3.5` run logs "console h_1b2a7b46's reticule-action
  1 -> 0 (property trigger h_021c48c9)" in the frame of the self-destruct.
* **A real Shrike turret** (`BF_MAP=m09_b BF_CHARACTER=tex BF_TEST_TURRET_TAKE=30.0,h_19d7e8fa BF_TEST_VB=10,32.0
  BF_TURRET_LOG=1 BF_CASH_LOG=1`, a Tex with no System Bypass on m09_b's turret, 140 hit points, taken after its
  opening): "Y: the body can't bypass: the turret destroys itself", "140.0 hit points, 1400.0 dealt (NORMAL, no
  attacker), dead, its reward paid" (take40's 1400.0), "cash +900 (... destroyed by nobody: 1500 x 0.60, to the
  squad)" and "cash display: +900, another's" (take41's "+ 900"), and the session left, in the one frame at 32.01 s.
* **Neighbours** against main's 5b5237a (`BF_STATE_LOG=1`, `python tools/capture_diff.py frames|state`): the
  tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 150 frames), sdm_e34 (`BF_TEST_FIRE=1`, 150), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29
  BF_TEST_FIRE=1`, 150), e05's start (`BF_TEST_FIRE=1`, 150) and the e05 A-session of Turrets 2 and 4 (`BF_TEST_VB=36,15.0`,
  270 frames, over the cut back): **0 frames differ** in each, and the state logs differ only by entity ids.
  `BF_SCHEDULE_DUMP=1`: every schedule is main's but `TurretUpdate`, which has `banner`.

Differences from the takes, and what stays open:
* The countdown, and so the cut back, is quantised to the frame step (2.80 s at 15 fps, 2.83 s at 30 fps; take38's 2.761-2.794 s are
  `clk` reads at the watch's 10 Hz). The turret's team is given back in the release's own frame, where the game's 0x22acf0 follows one
  game frame later (33 ms, under the capture's 67).
* The DESTROYED the properties' triggers get from the self-destruct, and the debris, come the frame after it (the triggers' update is in `Update`);
  the game sends it in the death's own call. Nothing on screen depends on the frame.
* The prompt "Hold [X] to bypass" comes one frame after the cut back (Turrets 2: the demo finds the use target before the turret's
  update in the frame); the weapon-name flash over the mission's title card in the first on-foot frames is main's.
* Y and A in the same frame reprogram and then let go at once (the game's order; not filmed). The Y frame reads no stick or trigger (above).
* The banner's shadow is a guess of the hint words' kind (half alpha, blend power 2.2: take38 shows a dark edge one unit down and right;
  its alpha isn't measured).

**Not here (blocked, or not filmed):**
* a reprogrammed turret killing, and the squad's and the enemies' answer to it (Turrets 6 and 8 read the team the release leaves, and a turret
  that changes sides stops being a contact at the next step; the game's result isn't matched: take48's 17 shots hit nothing, spec479 §8 Q4);
* the wreck of a self-destructed turret seen from outside (it is a shot kill's break, take24's);
* (the sounds of Y, the banner, the plain disconnect and the self-destruct: **none of their own, by the code** (#566: Y's branch
  0x22ab7d-0x22ac74 calls no sound routine; the banner FUN_000cb020 / 0xcb100 / 0xca980 and the controls widget FUN_000ca4e0 / FUN_000ca410
  never call the HUD's sound FUN_000bb220; FUN_00223160, the self-destruct's damage, plays none). The self-destruct's only sound is the
  death effect's (e05's h_065168c9, the Shrike turret's h_fbf16cb0). Turrets 11 has the runs;)
* (a session through m09_b's console, and the console going dead after a self-destruct, were here until #481: they are Turrets 9's,
  run with `BF_TEST_GOTO` to the console and `BF_TEST_USE`; e05's turret, 500 dealt of 50 hit points and +600, shows the same picture
  and HUD for Hawk's body.)

### Turrets 6: the turret's own AI (#480)

`src/bin/play_turret_ai.rs`, with the weapon's loop shared with the player's session (`fire_frames`,
`GunState` and `AimAt` in `play_turret_gun.rs`), the slew of Turrets 3 (`slew_turrets`) and bolts that
may have no shooter (`Launcher::owner` and `Strike::owner` are `Option`s: `play_bolts.rs`,
`play_rays.rs`, `play_damage.rs`). Read from `default.xbe` (each function is cited in the code and has
a row in the [code map](../code-map/README.md): weapons-and-projectiles.md's FUN_00229720,
FUN_00229ae0, FUN_00229fe0, 0x22a1f0, 0x22acf0, FUN_0022dc60, FUN_0022e5b0, FUN_0022e4c0 and
FUN_0022ee30; ai.md's pair-table rows, FUN_00057a30 to FUN_000572a0, and FUN_0004cea0 to FUN_0004d140)
and from `todo/233-campaign-turrets/leads2.md` §4, §7 and §17, `spec480.md` (the tester's numbers) and
#233's takes 20, 21, 23 and 24 (the e05 turret on its own: the crosshair sweeps with the AI switched
on, and the squad against it).

Every turret starts as its own gunner (the constructor FUN_00229720 sets the AI bit and both scan
timers to 100.0), and all 49 are on team 1: **on every level with turrets they now turn on whoever is
hostile to them and in reach, and shoot**. Nothing was added to the levels; the turrets' own update
(0x22a1f0) does it, in the demo's order:

1. **The weapon** (FUN_0022ee30, `drive`): the fire loop of Turrets 3 (`fire_frames`, 30 Hz game
   frames), with the fire flag and the aim point the last update left. Not "scoped" (no controller,
   0x22a700): `rate-of-fire` 4 a second, not the player's 12, with the accuracy cap the weapon object
   has with nobody holding it, 80 (`TurretWeapon::cap`), until a session has set it to the record's 90.
2. **The target and the wanted angles** (FUN_00229ae0, `drive`, with the AI bit on; a session of a
   player's turns it off: the target is dropped and nothing here runs). Both timers count (+0x388, the
   time since a scan found someone, +0x38c, since one found no one; both 100.0 at the start so a fresh
   turret scans at once; both back at 0 when a player leaves it, 0x22acf0, so it waits 2 s). The target
   is held while it lives, its visibility is over 0.3 and +0x388 is at most 5.0; else a scan runs, but
   only once +0x38c is over 2.0. The scan takes the **nearest living character** (the player's body,
   the squad, the enemies: whatever the team table 0x3ffd80 makes hostile to the turret's team,
   `damage::hostile`) with visibility over 0.3, nearer than the bullet's range less 2 m (**98 m**, from
   the turret's origin to the character's root node, `missile::root_point`: the feet and the clip's root
   height, 1.19 m for Tex standing), whose elevation "angle" (below) is inside the pitch limits, and
   for which the world's pair table has a clear ray (below). A find zeroes +0x388, none zeroes +0x38c
   and drops the target. Then the wanted angles, every frame: **no target: 0 and 0** (the turret turns
   back to rest); a target: the yaw atan2(x, z) of its node in the turret's frame, the pitch the
   "angle", negated for a target above, plus the type's `elevation-offset-degrees` (0 on all four); a
   pitch outside the limits is held to them and **the target dropped**.
3. **The slew** (FUN_00229fe0, Turrets 3's `slew_turrets`): the hinges toward the wanted angles at the
   type's rates (the human turret's yaw 45 degrees a second, the Shrike's 90, the pitch 90) with the
   AI's **1 degree dead zone**. It sets the fire request when the yaw error is under 30 degrees and
   the pitch error under 15, **both measured before the step** (`drive` makes the same test with the
   hinges as the slew will find them).
4. **The aim** (0x22a263-0x22a2e8, `aim_fire`, after the slew): with a target, and the wanted angle
   less the hinge, **signed**, under 0.0436332 rad (2.5 degrees) for the yaw and for the pitch, the
   weapon is given an aim point, the target's node (FUN_0022dc60), and its shots leave each muzzle
   straight for it, led by the target's velocity times the distance over the bullet's speed
   (FUN_0022e5b0: `AimAt::direction`; none for a target slower than 0.01 m/s or an instant ray); else
   they leave along the barrels. Both compares are signed, so a large **negative** error passes: a
   turret slewing from the positive side shoots at its target from the first bolt, one slewing from
   the negative side shoots wide until its error runs under 2.5 degrees (take20, take24 and take23).
5. **The fire flag** (0x22a30e-0x22a338): a fire request with a target becomes the weapon's fire flag,
   for the next frame, and is cleared. With none the request stays set and nothing fires (take21's
   `tfl 07`).

**The elevation "angle" is acos(nx^2 + nz^2)**, a quirk of the original that is copied: the square
of the horizontal part of the unit vector to the target, not the horizontal part, so about 1.41 times
the true elevation (Tex's node 1.8 m below the turret's origin at 8 m is 12.65 degrees below and
reads 17.8; at 15 m, 6.84 reads 9.66: take20's and take23's wanted pitch, spec480 §2.3). The barrels
over-pitch (the shots, aimed at the point, don't), and the reach is narrower than the hinge: the human
turret's -19.8..+23.3 degrees take a target to about 14.1 degrees above and 16.6 below. Tex 2.0 m
out and 1.8 m below (take21's place, 41.8 degrees true, 56.2 read) is out of reach: no target, no
motion, `tfl 07`, for as long as he stands there.

**The pair table's ray.** The scan needs the world's pair table (world+0x1f8) to say the ray between
the turret and the character was clear when it was last cast, and the table casts it rarely.
**An entry is made** by FUN_00056e40 (from FUN_00056fe0, when an object is added to the world; and
again when a player leaves a turret, 0x22ad3d-0x22ad4f: FUN_00057140 erases the turret's entries and
FUN_00056fe0 makes them anew, which `TurretAi::resume` does by clearing `pairs`) with its ray bit
clear (FUN_00056d50: untested) and its time to the next test 2.5 s (FUN_00057890: a pair with a
class-0x1d object, times the load factor, taken as 1) **plus rand x count x 0.0867 s**, count the
table's +0x1c: raised by each insert, zeroed at the top of each pass of FUN_00057a30 (the demo's
count is its own inserts of the frame, all turrets' together: `Pair::insert`). **A new entry is not
due for 2.5 s or more**, but the game can test it sooner (the fallback below). The demo has no
fallback: here nothing can be targeted through a new entry for that long, and a turret's scans come
2 s apart after an empty one, so **a turret just made (a level's start) or given back takes its first
target 4 s or more on, at 4.07 s in these recipes: the demo's, not the game's** (scans at 0, 2 and 4
s: the third finds the pair tested if its time was under 4). FUN_00057a30 (every world update, at
0xd9b37, before the objects') takes dt off each entry, tests up to 5 that are due (FUN_000577c0; each
again after 2.5 s plus at most n x 0.0867 s for the nth tested) and, **when a pass tested nothing
(0x57c81), the entry with the least time left** (0x57c90-0x57d11; again after 2.5 s plus at most
0.0867 s): not modelled (here an entry waits its time), nor is the cursor a pass starts from. The
test casts the ray, from the character's Bip01 Head to the turret's muzzle 0
(FUN_0004cea0, FUN_00232180), only when one side has the other in reach: the turret has no sensor and
gives nothing, and the character's side forces "not refused" for a class-0x1d object (0x576df: no
field of view) and keeps its reach, FUN_0004d140's: its sight distance (its `vision-range`, else its
gun's range) times FUN_000481c0's 1.15 once it is alerted. Out of reach the bit stays as it was and
a new entry has none. **So a turret sees a character that could see it by range alone, and one that
steps into a clear line waits up to about 2.5 s here** (unfilmed; the game's table retests sooner
while it holds fewer than about 75 entries: below). The ray is `brain::line_of_sight`
with the **turret's own collision left out** (`sight`: the game's ray has both objects of the pair
on its exclusion list; the demo's arena holds the turret's collision, which the barrel's tip, the
end of the ray, lies on: with it the turret lost its target at the first retest, once it had turned
to face it). **The table is the demo's, for each turret alone** (an entry for each hostile
character, made the first frame it is seen; 5 tests a game frame of its own): the game's has every
pair of the world and shares its 5 tests among them all. Two differences more pull opposite ways on
when a turret first takes a target, and **the net effect isn't known**. The game's *soonest-entry
rule* (above) tests an entry sooner than its time: at a level's start every entry is new, so it
tests one a frame from its first pass, and in steady play it runs on every pass while the table holds
fewer than about 75 entries (30 passes a second x 2.5 s), each entry then retested about every n / 30
s. The game's *insert count* takes in every pair inserted since its last pass (a level's start inserts
them all before the first pass: not traced) where the demo's is the frame's inserts of the turrets
together, so the game staggers most entries of a big level later. A character's death renews its
entries in the game (FUN_00157260 sets the dead bit of a living class-3 object and then FUN_00057140
erases its entries and FUN_00056fe0 makes them anew, untested; its revival renews nothing); here they
keep their time and bit (a dead character is never taken, and a revived one has the bit it had).

**The weapon and the shots.** The AI's weapon is the player's (`fire_frames`): one `GunState` made from
what the turret keeps (`TurretWeapon`: the muzzle, the cooldown, the accuracy and its cap) at the
start and each time a session gives the turret back, and written back every frame, so a take-over
finds the muzzle and the cooldown where the AI left them. The cooldown 0.25 s (1 / 4) counts in 30 Hz
frames, so a shot comes every 8th frame, 0.267 s, 3.75 a second where the takes' were 0.256-0.261 s
(3.84-3.91 a second, 7.7 frames of 30 Hz a shot, which whole frames can't make: why isn't known, and
**the game's own rule is taken, not a fitted number**, as spec480 §3 asks). The muzzles alternate
from 0 (the takes' turret had started at 1: Turrets 3). The shots are bolts as the player's session
makes them, **but no character's**
(`Launcher::owner` None): the game's shooter is the turret object, and FUN_0004b9c0 and the AI's
attacker tests skip an object, so the victim's brain learns nobody (`brain::attacked` isn't called),
the friendly x0.7 isn't applied, and a character it kills has no killer ("a turret on its own" in the
hit log, `Hit::report`). The m03_b turrets' weapon is an **instant ray** (bullet-type 4, rate 10): its
shots are rays, not bolts, with the same shooter rules (Turrets 7, #543; before it the demo made no ray, and
such a turret aimed and tracked with no weapon step).

**A turret out of the world, or dead.** The AI (`drive` and `aim_fire`) runs for a turret that is alive and in
the world: not for one a destroyer-trigger has taken away (`Arena::is_gone`, as `Turrets::targets` and the
session's `gone` read it: the game's object is gone and its update isn't run), and not for a dead one. The
game's dead turret runs its weapon update (FUN_0022ee30) and nothing else until its object leaves the world;
the demo's entity is despawned in the frame it breaks (play_scenery.rs), so at most that frame's fire is
lost: **the demo's choice**.

**A target dropped for its pitch is taken again** (read from FUN_00229ae0, not filmed). The scan reads the
elevation "angle" in the world's frame and the wanted pitch is made in the turret's own, so a target the scan
takes can have a wanted pitch outside the limits, and the update then drops it (0x229f9c clears the handle
and nothing else: neither timer is touched, so the next frame's scan, the empty-scan timer being over 2.0,
takes the nearest again). A turret that has such a target nearest takes and drops it every frame and takes
no one else, as the game's does: m14_a's h_f192d1c1 with Hawk at a wanted pitch of -40.1 degrees, which
never takes Tex 9.3 m away.

Test hooks:
* `BF_TURRET_AI=0` turns every turret's AI off: no target, wanted angles 0 and 0, no shot. A map's
  turrets as they were before this ticket (the recipes of Turrets 1 to 4 that look at a resting turret
  use it).
* `BF_TURRET_LOG=1` also logs a target taken or lost (and why: "finds no one", "drops ... outside the
  pitch limits"), each pair-table test (clear, or blocked by which object and how far along) and each
  shot of the AI's (the muzzle, the direction, "(at its target)", the cooldown, the accuracy);
  **`BF_TURRET_LOG=3`** adds a watch row for each living turret 10 times a second with the names of
  #233's watch logs (`tfl` the flags 1 alive, 2 AI, 4 fire request; `tgt`; `jy` `jp` the hinges, `wy`
  `wp` the wanted angles, `ayaw` `apit` the aim of muzzle 0, in degrees; `muz`; `cd`; `acc`), so the
  demo's rows are read against the takes' csv files.
* The takes' staging, on e05 (the turret `h_e6c32f56`, Tex on the roof): `BF_MAP=e05 BF_NO_SQUAD=1
  BF_TEST_HEALTH=99999 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78` is take20's place (8.0 m due -z
  of the turret), `42.21,-43.90` take23's (15.0 m, due +z), `43.95,-59.88` take21's (2.0 m out, 1.8 m
  below). The game steps in 30 Hz frames, so `BF_CAPTURE_FPS=30` reproduces its quantisation (3 degrees
  a frame at the default 15 fps).

Verified (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_TURRET_LOG=3`; the takes' figures are
spec480's and the csv files'; `BF_CAPTURE_FPS=30` unless said, the game's own step: the default 15
fps takes 3 degrees a frame where the game took 1.5). **In the demo a turret just made takes its
first target at 4.07 s** (not the game's: above): its scans come at 0, 2.03 and 4.07 s and its pair
entry isn't due for 2.5 s or more (the numbers below count from that; the first row of a run is its
first scan):
* **take20's place, 8.0 m** (`BF_MAP=e05 BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78`, 600 frames). The turret takes Tex at 4.07 s (8.2 m
  from its origin to his node; the takes' first target came 0.6-0.85 s after the AI was switched on, a
  snapshot's leftover timer phase: spec480 M3, not a rule). Wanted yaw -109.32 to -109.47 (take:
  -109.475, the rest heading -70.6 and Tex due -z) and pitch 17.79 (take: 17.82; the true elevation is
  12.65: the quirk). The yaw slews at **45.00 degrees a second** (take: 45.5-45.7 by the game's clock,
  which runs 0.987 of the video's: 45) and the pitch at 90 (take: 91.8), stopping on the wanted angles
  (the take's residual, -108.773 against -109.47, is its step's phase: the 1 degree dead zone leaves up
  to 1). The **first bolt comes 1.80 s after the target (5.87 s) at a yaw error of -28.3 degrees** (the
  request set at 5.83 s, at -29.8, under the 30: take 1.76-1.79 s, -27.6; at 15 fps 1.87 s and -25.5);
  every bolt of the run leaves **at Tex** from the first (the error is negative: spec480 M14) and the
  muzzles alternate from 0 (the take's from 1, an offset only). A shot every **0.267 s, 3.75 a second**
  (take: 0.256-0.261, 3.84-3.91; 3.1 % under the spec's 3.87, inside its 5 %), 56 shots to 20.5 s.
  Muzzle 0's aim at the end: yaw -176.28 and pitch -19.31 (take: -176.53, -19.34).
* **take23's place, 15.0 m** (`BF_TEST_GOTO=42.21,-43.90,42.21,-43.90,47.78`, 540 frames). The target
  at 4.07 s (15.1 m); wanted yaw +70.56 to +70.64 and pitch 9.63 (take: 70.69, 9.64-9.66); 45
  degrees a second; the first bolt 0.96 s after the target (5.03 s) at +27.1 degrees (take: 0.95-0.98
  s, +26.6); **the first three bolts wide** (along the barrels: the error is positive, 27.1, 15.1 and
  3.1 degrees, over the 2.5), the fourth and the rest at Tex (spec480 M14); the end aim yaw 1.81,
  pitch -10.61 (take: 1.89, -10.53).
* **take21's place, 2.0 m out and 1.8 m below** (`BF_TEST_GOTO=43.95,-59.88,43.95,-59.88,47.78`, 600
  frames): **no target** in 20.7 s, `tfl 07`, the wanted angles 0 and 0 and `jy` 0.000 throughout, no
  shot (take21's 13 s: spec480 M5).
* **`BF_TURRET_AI=0`** on take20's place (300 frames): the same rows as take21's, no shot, for 10.7 s.
* **The hits** (take20's place with `BF_COMBAT_LOG=1`): "a turret on its own -> tex: roll 8.82 x
  damage-multiplier 0.62 x Bip01 1 x STANDARD (n -4) squad 0.60 x type 8 1.00 = 3.28", by the ordinary
  path with no shooter. The mean is **2.86 HP a bolt** over 55 bolts (1.88-3.71; take24: 100 HP over 46
  shots, 2.17; the roll's 5 to 10 x 0.62 x 0.6 is 1.86-3.72, mean 2.79). Every bolt struck Tex's "Bip01"
  (x1), where the take's steps went down to 1.02: the demo's hit-part rule (damage.md, "the hit parts"),
  not the AI's, is the difference.
* **The death** (`BF_TEST_HIT=9.0,9.2 BF_TEST_HIT_NEAR=42.21,-58.90 BF_CASH_LOG=1`, with Tex as
  take20's, 450 frames): the turret fires its 13th shot at 9.07 s and is destroyed at 9.20 s (two 25
  hit-point hits), **+600 cash** (1000 x 0.6 on STANDARD) the same frame, and there is no row and no
  shot after.
* **m14_a, Tex at the doorway** (`BF_MAP=m14_a BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7
  BF_TEST_HEALTH=99999`, 600 frames). Eight of the 13 turrets have him in reach and test a pair to him
  (the first tests at 2.50 to 5.10 s); three find a clear ray: the 6.0 m and the 30.5 m ones take him at
  4.07 s and the doorway turret (9.3 m) at 6.10 s (its entry's first test came at 5.10 s: the stagger's
  count is the whole frame's inserts, 13 turrets x the squad); the other five are blocked by one wall,
  object 118, as is every blocked test of the run. The doorway turrets' blue-white bolts reach him
  from 4.1 s as take01-m14's do (the frames: the bolts, the hit sparks, the red halo round Tex). The
  30.5 m one turns to face him and loses its ray at the retest after (5.17 s: the muzzle moved with
  the turret; blocked 11.3 m along by the wall), drops him at its 5 s rescan (9.10 s, "finds no one"),
  sees the ray clear at the retest at 10.30 s and takes him again at 11.13 s (its scans are 2 s apart
  after an empty one), then holds him 5 s, and so on. **They shoot the squad:** with Hawk warped in
  front of the doorway (`BF_TEST_WARP="1,hawk,-128.84,119.01,0,26.7"`, Tex far away) seven turrets take
  him (10.5-29.0 m: five at 4.07 s, two at 6.10 s), "a turret on its own -> hawk" 36 times in 2.3 s
  on his thighs, calves, hips and arm (51.8 HP of his), and when he dies at 6.87 s (a Shrike soldier's
  head shot) all seven find no one the same frame.
* **A turret's own bolts don't hit its own model** (the m14_a run above with `BF_SHOT_LOG=1`,
  `BF_COMBAT_LOG=1`): 151 bolts of the three turrets that fired, 296 sweep lines in all: **0 hit any
  turret's collision** (their breakables 367-379: not their own, not another's); the world hits are
  the wall (breakable 18), Tex and a soldier. The bolt's sweep needs no exclusion for its shooter's
  object. m09_b's five turrets have the same model (`h_0d80116a`); that level opens on a cutscene the
  demo's `BF_TEST_GOTO` skips, and no turret there was run on a target here (Turrets 9 takes m09_b's first and lets the
  level's soldiers fight it, as the player's).
* **The player's own turret session is main's** (Turrets 2-4's recipe, 300 frames: `BF_MAP=e05
  BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
  BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6
  BF_TEST_RT=12.0,1.0,8.0`, the build against main's d08147d, `tools/capture_diff.py frames`): with
  `BF_TURRET_AI=0` **0 of 300 frames differ**; with the AI on also 0 of 300 (the turret's ray to Hawk
  at the console is blocked by object 126 1.1-1.5 m from him, at 87 m: no target), and the session's
  shots are the Turrets 3 ones (cooldown 0.083, accuracy 81.23). The AI's `drive` runs after the
  session's own HUD update (`HudUpdate`, play_turret_hud.rs), so the rings are read before the AI
  moves a hinge.
* **No regressions** (the same hooks on main's d08147d and this build, `frames` and `state`): the
  tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`) and sdm_e34 (`BF_TEST_FIRE=1`), 120 frames: 0 differ and
  every state line the same; e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`) and e01
  (`BF_TEST_FIRE=1`): 0 of 120 differ, the state lines by entity ids only; e05 at its start
  (`BF_TEST_FIRE=1`, nobody in the turret's reach): 0 of 120 differ, the state by the turret's added
  component (`TurretAi`) and entity ids. Two runs of take20's staging with the same build: 0 frames and
  no log line differ.
* **m03_b's instant-ray turret** (`BF_MAP=m03_b BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=211.76,-44.17,211.76,-44.17,33.64 BF_TURRET_LOG=1`, 360 frames, this build against the
  round-1 one): `h_17ffb9f3` takes Tex at 10.1 m (4.07 s, 0.00 s in the round-1 build) and tracks him;
  the round-1 build ran the muzzle effect and sound 10 times a second with no shot (90 "isn't a bolt"
  lines in 12 s), this one's weapon isn't run (one log line, with the target; no flash, no sound, no
  cooldown). m08_b (4 turrets) and e16 (1) run 150 frames and m09_b (5) 450, none with a panic. (This
  was #480's: since #543 the weapon is run and fires rays, Turrets 7.)
* `cargo test`: the quirk on take20's and take23's numbers (17.8 and 9.66 degrees, 1.41 times the true
  elevation, up negative, the offset added), the yaw's sign through the rest heading, the scan's reach
  (16.5 degrees below in, 16.7 out; the wanted pitch's clamp past 14.1 above; take21's place out; 98 m),
  a target the scan takes whose wanted pitch is outside the limits (15 degrees above the 14.1: taken and
  dropped, -21.1 degrees), the fire request's 30 and 15 degrees, the signed aim test, `AimAt::direction`
  (the lead, none for an instant ray or a slow target), a new pair untested and not due at once and a
  turret given back having its pairs rebuilt (`resume`), and a weapon's bullet type making a bolt, a ray or
  nothing (Turrets 7).

What differs from the game, the demo's own:
* The shot cadence is 3.75 a second where the takes' were 3.84-3.91 (above).
* The first target of a turret just made comes 4 s or more on in the demo (scans at 0, 2 and 4 s, and
  the pair entries, new, not due for 2.5 s or more: above) where the takes' came 0.6-0.85 s after the AI
  was switched on in a turret that had been running (a snapshot's timer phase; its pair entries were
  tested long before). When the game's first comes isn't known, and the two effects pull opposite
  ways: its insert count is larger than the demo's (above), which delays most entries of a big level,
  and its soonest-entry rule tests one entry a frame from the first pass, and in steady play too while
  its table holds fewer than about 75 entries. The net effect isn't known.
* The muzzles alternate from 0 where the takes' turret began on 1 (Turrets 3).
* One slew step per rendered frame: the yaw error at the first shot is -28.3 at 30 fps and -25.5 at 15
  where the game's 1.5-degree steps leave it in 27-28.5; and the final residual is the step's phase (0
  to 1 degree).
* The pair table is modelled for each turret alone (5 tests a game frame for it, not for the world),
  and the load factor of its interval is taken as 1. The game's test of the entry with the least time
  left when a pass tested nothing (0x57c81: at a level's start, and every pass while its table holds
  fewer than about 75 entries), its cursor and the renewal of a character's entries at its death
  (FUN_00157260; its revival renews nothing) aren't modelled.
* A dead turret's weapon step (the game's runs until the object leaves the world) isn't run here: at
  most one frame's fire is lost.
* Per-bolt damage is 2.86 against take24's 2.17: the hit parts (above).
* The red wedge by the health bar that points at where damage came from (take01-m14 at the m14_a
  turret, take20 at 3.5 s) isn't in the demo, as it isn't for any other damage.
* The squad answers a hostile turret within 50 m since #540 (Turrets 8: a contact of its own and GOAL_ATTACK_GUARD);
  a hit by it still teaches a brain no shooter.

**Not here:**
* the instant-ray turrets' fire (m03_b's two: bullet-type 4, rate 10) was left out of this ticket: it is
  Turrets 7 (#543);
* characters attacking a turret (take24: Brutus and Hawk shot it dead from 47 m): Turrets 8 (#540);
* what a reprogrammed turret then does (Y's reprogram and self-destruct are Turrets 5, #479): the release
  leaves it on the body's team with `TurretAi::resume`'s timers at 0, and a turret on the squad's team
  targets the hostile characters by the same scan (unfilmed: take48's 17 shots hit nothing, spec479 §8 Q4);
* waking the enemies while a player runs a turret not yet on his team (FUN_002299b0);
* the first target's delay, the return to rest after a target goes (the 2 s rescan and the 45 degree
  slew back are in; unfilmed), the 98 m range and the elevation edges (unfilmed: the unit tests
  only), nearest of two, a stealthed target (visibility 0.3);
* (the AI's weapon sound `h_01f4cb8d` is in no library: Turrets 11 says what the game does with it; the muzzle effect's sound plays.)


### Turrets 7: the instant-ray turrets' fire (#543)

`src/bin/play_turret_ray.rs`, with the ray branch of `fire_frames` (`play_turret_gun.rs`: `fires_rays`,
`makes_shots`, `ray_shot`), the `AiUpdate` set on the AI's `drive` (`play_turret_ai.rs`) and the hook
`BF_TEST_TURRET_TAKE` (`play_turret_control.rs`). m03_b's two turrets (`h_17ffb9f3` at (211.76, 33.64, -34.17)
and `h_1ef88965` at (178.32, 33.85, -36.73), type `h_fb6e2a46`, team 1) carry the only weapon in the data
whose shots are rays: **bullet-type 4**, the name table's S_BEAM_EFFECT (every other turret's is a bolt,
type 0: e05, e16, m08_b, m09_b/c/x and m14_a-d), `rate-of-fire` 10 (scoped 12), Damage max 20 and min 25
BALLISTIC (damage-type 1), bullet range 100, flight effect `h_142fd447` (the beam), hit effect
`h_f23a93ad`, ammo-type 1, tracer gap `h_eeb9e75a` 0, falloff mode 0 (`h_fb124e6c`), muzzle effect
`h_04888600` (ALE `h_16448638` and light `h_08b5bbab`, sound `h_f06a5d1b`), the two muzzles `h_f9eed613`
and `h_e2e787a9`. **No take films these turrets: all of it is read from the code and the data.** Read from
`default.xbe` (each function has a row in the [code map](../code-map/README.md):
weapons-and-projectiles.md's FUN_0022f1d0, FUN_0022f2a0, FUN_002317e0, FUN_00230860, FUN_002318e0,
FUN_002312e0, FUN_002324c0 and 0x3bd63c; damage-and-combat.md's FUN_00230040 and FUN_00223780).

**Which bullet types are rays.** FUN_0022f1d0, the fire loop's dispatch on the type: 0 and 3 are the bolt's launch
(FUN_0022bac0), 2 the mesh projectile's, **4 the instant ray's (FUN_002317e0)**, 5 FUN_0022f9b0; **1, the name
table's RAY_DO_NOT_USE, has no case**: it returns "no shot", and the fire loop (FUN_0022f2a0) then only sets the
cooldown (no muzzle move, no fire sound, no muzzle effect). So only type 4 is a ray, and no turret weapon has
type 1 (the ticket's "bullet types 1 and 4" were the name table's, not the dispatch's). Types 2 and 5 have their
cases in the game (FUN_0022fb50, FUN_0022f9b0), but no turret weapon has either, and the demo's turret code makes
no shot of 1, 2 or 5: a weapon of one stays what it was in the demo, the turret's own AI running no step for it
(`makes_shots`) and a session's `fire_frames` running it with the muzzle effect and no shot (none exists). The
type is the weapon data's +0x40, which the fire loop loads at 0x22f39d-0x22f3a8 and hands FUN_0022f1d0.

**What the game does with a ray** (FUN_002317e0, FUN_00230860, FUN_00230040, FUN_002318e0):
* The ray starts at the weapon's muzzle (the point FUN_0022e4c0 keeps on the muzzle hardpoint) along the muzzle's
  aim (the barrel's, or the aim point's when the AI has given one, then the accuracy's turn: the same line a bolt
  of the turret takes) for the bullet's range in the holder's hands (FUN_002324c0: the data's 100, a turret's weapon
  having no holder).
* FUN_00230860 takes **one hit** (the bullet has no pass flag: n = 1, not play_rays.rs's multi-hit ray): the
  world query FUN_000ddd10 with the weapons' filter (mask 0xfffffff8: the bodies of PID 0, 1 and 2, the level's
  blockers not met) and the hit is **dealt as it is found, in the frame of the shot** (FUN_002318e0: a loose
  object's push, then the damage handler 0x22d0b0). Its roll is its own (FUN_0022c4d0 -> FUN_0022c940: the Damage
  25 and 20, so **20 to 25**, from the game's random state, with no holder's skill or power-up), times the falloff
  over the range (FUN_00223780: mode 0 is full damage at any distance), times the struck part's factor on a
  character (FUN_00125940); the victim's own step and damage-type factor come as it lands (play_damage.rs).
* **Nobody is the attacker**: with no holder (FUN_00230040, 0x2300fa-0x2301ba) the hit's attacker is 0 (hit+0x34,
  written at 0x23018d-0x230194) and its slot the weapon's item controller's, or 0. So no friendly x0.7 (FUN_0022c4d0
  doesn't ask FUN_0004b9c0 of a null attacker, 0x22c8ac-0x22c8b1), no killer for a death (FUN_00157070 drops what
  is no character) and the victim's brain learns no shooter: the same as a turret's bolt (Turrets 6, #492, #494),
  but for what the squad member's brain handler makes of it: a bolt's attacker is the turret object, which isn't
  null, so the handler posts EVT_DAMAGED_NO_ENEMIES (0x3e8fc-0x3e93b) where a member knows no enemy, and a ray's null
  one leaves it alone (0x3e8ee-0x3e8f0), so a ray's hit posts nothing (#540). The demo tells them apart since #549:
  `Hit::ray` / `attacker_null`, `Cause::null_attacker` for a ray (which also keeps an enemy brain that knows no enemy
  from posting its stun for a ray, play_enemies.rs `damaged`) and `Cause::object_attacker` for a bolt.
* The distance to the hit (the range if nothing was met) is written back and FUN_002317e0 places the flight
  effect, the beam, at the muzzle (FUN_002312e0) when the weapon's tracer counter (+0x290, reloaded from the bullet's
  h_eeb9e75a) is 0: every shot here, the gap being 0. Its user parameter is the length, at most 200 m, over 200.
* After the shot the fire loop does what it does for a bolt: the muzzle index moves on (FUN_0022f5e0: the barrels
  alternate), the muzzle effect plays at the muzzle moved to (FUN_0022f170: every shot, the rate 10 being the effect
  rate 10) with its sound `h_f06a5d1b` there, and the cooldown is 1 / the rate (0.1 s: three 30 Hz frames, with the
  fire loop's own jitter of a tied cooldown, `play_shots.rs` TICK_JITTER, a shot every 3 or 4 frames: 8.5 a second
  below).

**The demo's.** `fire_frames` makes the shot as it does for a bolt (the muzzle, the aim, the accuracy's turn, the
muzzle move, the effect and its sound) and, for a type-4 weapon, a `TurretRay` (`ray_shot`: the data's range, the
Damage's two numbers as the roll's ends, the flight effect on the shots the tracer counter lets carry it, `bolt` and
`pass` off) with the shooter a bolt's has (`Launcher`): none for the turret's own AI, the operator's body standing in
for the turret while a player runs it. `resolve` (play_turret_ray.rs) is a system of the turrets' schedule, ordered
after the AI's `drive` (the set `AiUpdate`, itself after the session's `gunner`) and before the slew, so the ray is
found and dealt in the frame of its shot as the game's is: the nearest of the world's ray (`world::arena().ray_shot`,
the same query a bolt's sweep makes, the level's blockers left out) and the characters and Sentries on its line
(`bolts::sweep`, never the operator's body: it is the shooter), dealt through `bolts::deal` with `Strike::turret` set
(a character's hurt and its blood, a world hit's effect, debris, sound and hole, a breakable's damage, a Sentry, a
body on the ground) at a roll of its own. The beam is drawn as a character's instant ray is (play.rs `projectiles`:
a `Projectile` whose shot has `hit` off, so only its beam is placed and a liquid's surface splashes). Nothing was
added to the main schedules: only `TurretUpdate` has a system more (`BF_SCHEDULE_DUMP=1` against main's 042ff07:
the one difference in every schedule is `turret_ray::resolve` and the sync after it in `TurretUpdate`).

Test hooks: **`BF_TEST_TURRET_TAKE=<s>,<turret>`** has the player take the turret of that object name
(`h_17ffb9f3` or the hex alone: the names the turret logs print) over at that sim time, once, as a turret-trigger's
OPERATE would (`take`, with its refusals: m03_b's turrets have no turret-trigger the demo can reach); with
`BF_TEST_RT=<s>,<pull>[,<hold>]` and `BF_TEST_RSTICK` (Turrets 3) the session fires and aims. `BF_SHOT_LOG=1`
prints each ray (the turret, its muzzle, the origin and the way, what it met and how far, the roll and the falloff,
or "goes on to its full range"); `BF_TURRET_LOG=1` the shots and the take-over; `BF_COMBAT_LOG=1` the hits ("a turret
on its own -> tex: roll 23.82 x damage-multiplier 0.62 x Bip01 1 x STANDARD (n -4) squad 0.60 x type 1 1.00 =
8.86": the same line as a bolt's); `BF_SOUND_LOG=1` the muzzle sound.

Verified (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, this build against main's 042ff07 for the bolt turrets):
* **The AI on m03_b** (`BF_MAP=m03_b BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=211.76,-44.17,211.76,-44.17,33.64 BF_TURRET_LOG=1 BF_SHOT_LOG=1 BF_COMBAT_LOG=1 BF_SOUND_LOG=1`):
  `h_17ffb9f3` takes Tex at 10.1 m at 4.07 s, turns on him and its first ray leaves at 6.43 s (the yaw error under 30
  degrees) from its muzzle 0 at (211.24, 34.89, -35.98) along (0.07, -0.02, -1.0), **hits Tex 7.8 m out**, and the
  muzzles alternate. `BF_CAPTURE_FPS=30`, 720 frames, 18.3 s of fire: **157 rays, all of them on Tex** (79 and 78 from the
  muzzles), the roll 20.02
  to 24.97 (mean 22.50), the hit 7.45 to 9.29 HP (**mean 8.37 = 22.5 x 0.62 x 0.6**: the damage-multiplier, the squad
  step, the part's 1.0, BALLISTIC 1.0), 1314 HP in all, no friendly factor, "a turret on its own" in the hit log, the
  muzzle sound `h_f06a5d1b` once a ray (156 of 157 heard by the end of the run), **8.52 rays a second** (the gaps of 3
  and 4 frames: 75 and 81; the rate 10 would be 3 every time: the fire loop's tie model, not this ticket's). Frames
  (`BF_VIEW_AT=219,36.2,-40,90,-12 BF_NO_HUD=1`, 15 fps, frames 95 to 102): the muzzle flash at the barrel's tip each
  shot, a thin pale beam from the muzzle to Tex for a frame or two, blood and sparks on him, blood on the ground. The
  beam's look is the existing beam code's (#237), unconfirmed against the game for this effect.
* **The second turret** (`BF_TEST_GOTO=178.32,-46.73,178.32,-46.73,33.85`, 200 frames): `h_1ef88965` takes Tex at 10.0
  m at 4.00 s; 70 rays, 65 on Tex and 5 along the barrels before its aim came onto him (the object 177 at 11 to 12 m).
  (From Tex's first place it has no target: its pair ray is blocked 11.2 m along by the object 119, as in Turrets 6.)
* **The squad** (`BF_TEST_WARP="1,hawk,211.76,-44.17,0,33.64"`, Tex at the level's start): the turret takes Hawk at
  10.5 m at 4.00 s and puts 9 rays on his calves and thighs while he runs (8.8 to 14.6 m), 4.08 to 9.29 HP each by
  the part (Bip01 L Calf 0.5, the thighs 1.0), and finds no one at 5.07 s once he is out of its ray.
* **A player's session** (`BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3 BF_TEST_RT=3.0,1.0,1.5`, then with 17 s of trigger and
  `BF_TEST_RSTICK` pushes sweeping yaw and pitch, 300 frames): the take-over at 2.0 s (its AI off, the view cut in),
  the trigger at 3.0 s: **the first ray in the same frame** (from the muzzle along the barrels' rest way, the turret on
  the player's team, cooldown 0.083 as Turrets 3), the muzzles alternate, **the flash and the sound with every ray
  and none without one**, hits on the object 153 (10.0 m), the object 517 (52.6 m) and the terrain (69.2 m). Over the
  sweep: **170 rays, none on the turret's own breakable (527)**, the nearest the
  terrain at 2.3 m with the barrels at their lowest pitch and the rest on the world or "goes on to its full range"
  (100 m) with them up: a ray needs no exclusion for its own turret's collision, as a bolt (Turrets 6).
* **The bolt turrets are main's** (`frames` and `state` of `tools/capture_diff.py` on 042ff07's exe and this build, the
  same hooks): e05 at take20's place (150 frames, `BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78`, 22 shots), m14_a at the doorway (150 frames,
  `BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7`, 59 shots) and the player's e05 session (300 frames, Turrets 2-4's
  recipe, 80 shots, with the AI on and with `BF_TURRET_AI=0`): **0 of 150, 150 and 300 frames differ and the state
  lines differ by entity ids only** (and the turret logs line for line). Also 0 frames different and the same state
  (ids aside): the tutorial and sdm_e34 (120 frames, as Turrets 6's), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29
  BF_TEST_FIRE=1`), e01 and e05 at its start (`BF_TEST_FIRE=1`), and m03_b with `BF_TURRET_AI=0`.
* **A player's ray on a friend takes no x0.7** (#494, `bf_play -- --test`, this build against main's 616d82b): the player's session above
  with a friend (team 0) Soldier 1.5 m out on muzzle 0's rest ray (`BF_TEST_NPC="0.3,shrike soldier@e34,friend,dummy,
  209.09,-32.11,36" BF_TEST_NPC_HP=0.5,1,5000 BF_TEST_INSTANT_KILL=0`: the floor there is 32.85, so the body's 1.9 m
  cylinder reaches up to the ray's 34.6; further out the floor falls away and the ray passes over a head). The
  first three rays of muzzle 0, at 3.00, 3.20 and 3.40 s, hit him ("hits Shrike Soldier (NPC 1) 1.1 m out"): main's
  lines say "x own side 0.7" and 50.02, 48.89 and 9.21 HP (Head 5, Head 5, Spine2 1), this build's "(a friend's, but
  a turret's: no share)" **71.46, 69.84 and 13.16**, each 1/0.7 of main's with the same rolls and parts. The same
  scene with the Soldier an enemy: the two builds' combat and ray lines are the same and **0 of 150 frames
  differ**; the turrets' own AI on m03_b (`BF_TEST_GOTO=190,-36,190,-36,33.85`, in front of `h_1ef88965`, 150
  frames, 176 hit and ray lines): the same, 0 frames differ, the state by entity ids only. The AI's rays on the
  friend in the first scene ("a turret on its own", a team-1 turret on a team-0 Soldier) are the same in both builds
  and carry no share either way.
* `cargo test`: a weapon's bullet type making a bolt (0, 3), a ray (4) or no shot (1, 2, 5: the demo's turrets make
  none), the ray's shot from m03_b's data (`ray_shot`: instant, 100 m, the roll's ends 25 and 20, the beam only on a
  shot the tracer counter lets carry it, no bolt, no pass-through), the roll's 20 to 25 with no falloff at any
  distance up to the range, and the take hook's reading.

What differs from the game, the demo's own:
* No take films these turrets: the cadence, the beam's look, the hit effects and the damage are the code's and the
  data's, unchecked against the game. The shot cadence is the fire loop's tie model (8.5 a second at rate 10).
* The ray's **push on a loose object** (FUN_002318e0) isn't made: the demo knocks loose pickups by the lines of the
  bolts' sweeps (`bolts::Sweeps`, cleared at the top of every `Update`), and a ray dealt in the turrets' schedule
  would have its line cleared before the pickups read it. A bolt turret's bolts knock them still.
* The squad and the enemies take a ray turret within 50 m as a contact and attack it as they do a bolt turret
  (Turrets 8, #540). Their hit reactions tell the two turrets' shots apart since #549 (`play_squad_hit.rs`): a bolt's
  turret object makes a member that knows no enemy post EVT_DAMAGED_NO_ENEMIES, whose GOAL_INVESTIGATE_GUARD refuses
  to start for a contact that is no character (even for a friendly turret's bolt: nothing is seen), a ray's null
  attacker makes it post nothing (0x3e8ee-0x3e8f0). A member holding the turret as a contact with its ray bit knows an
  enemy (Turrets 8), so a bolt on it is EVT_DAMAGE_LIGHT / _HEAVY only.
* The demo's rays are dealt once the turrets' schedule runs, after `Update`: the damage reaches a character in the
  frame of the shot, the scenery's share (`ObjectHits`), the holes and the sounds the next frame.

m03_b's own fire sound `h_f9abd4cf` (the weapon's `h_e33f08b8`) plays with each ray: Turrets 11 (#566).

Not here: a pickup knocked by a turret's ray (characters attacking these turrets: Turrets 8, #540).

### Turrets 8: the AI fights a turret (#540)

`src/bin/play_turret_contacts.rs`, with the pair table's muzzle bit (`play_turret_ai.rs`: `Pair::muzzle`, `muzzle_to`,
`pair_bits`, the table renewed during a player's session too), the turret's sphere (`Turrets::sphere`), the sensor's
turret contacts and the brains' goal (`play_brain.rs`: `Sensor::turrets`, `Command::allow_combat`, `turret_goal`), the
squad's goal and watch rows (`play_orders.rs` `think`, `watch`), the test map NPCs' goal (`play_goals.rs` `npc_turret`,
#619) and the hit's floor (`play_squad_hit.rs`). **An AI
character, a squad member, an enemy or a test map NPC set to fight, takes a hostile turret within 50 m whose sight ray is clear as a contact of a
kind of its own (5), is allowed to fire, and answers the event it posts, EVT_TURRET, with GOAL_ATTACK_GUARD: it stands,
turns to the turret and fires at its middle until the turret breaks.** take24 (todo/233-campaign-turrets: Hawk and
Brutus stop as they cross 50 m from e05's turret and shoot it dead from about 47 m) is the reference. Read from
`default.xbe` (each function has a row in the [code map](../code-map/README.md): ai.md's FUN_00044030, FUN_000435f0,
FUN_000447b0, FUN_0003eee0, FUN_0003d8e0, 0x318d0 / FUN_00031b40 and the rows they touch; weapons-and-projectiles.md's
turret vtable for the world's list; constants.md's 0x3a5348 and 0x3a4f98); the analyst's reading is
todo/233-campaign-turrets leads2.md §17.3 and §18.6.

**The contact** (the sense step FUN_00044480's turret pass FUN_00044030, for each AI character after its sight scan;
`sense`):
* The world keeps a list of its turrets (world+0x88, its head at +0x8c): the turret's add-to-world (vtable +0x9c,
  0x22a370) joins it and its removal (+0xa0, 0x22a3f0) leaves it. The pass walks it for each AI character; the demo
  takes the list after the turrets' update each frame (`TurretList`: the living turrets in the world, with the pair
  table's bits for them) and the characters read it the frame after, as the game's table is renewed before the
  objects' updates.
* **Hostile** is the team table's (0x3ffd80, [the character's team x 10 + turret+0x1c0]; a team of -1 is hostile to
  nobody). One that isn't, and is a contact, is forgotten (FUN_0003eee0) and the events about it dropped
  (FUN_0003d8e0): a turret that changes sides stops being a contact at the next step.
* **Within 50 m**: the squared 3D distance from the character's root node (vtable +0x40, the hips) to the turret's
  placement origin under 2500 (0x3a5348, compared at 0x43665: 50 m exactly is out). A turret not yet a contact
  becomes one (FUN_00039880 with kind 5) only when the pair table's ray bit for the two is set: the sight ray between
  the character's head and the turret's muzzle 0 that Turrets 6's table tests.
* Then its perception record (FUN_00043000 with kind 5): in reach is the sensor's sight distance x 1.15 (the turret
  being a contact) from the eye to the origin; not refused is out of reach or inside the field of view; the pair's
  ray bit and the character's own muzzle bit are read in reach only. The entry's bit 5 (seen) is "not refused and the
  ray", bit 3 the ray, bit 4 the muzzle bit.
* **With the ray bit** the brain's allow_combat (brain+0x464 bit 0) is set, **with no timer**, at every step, and
  EVT_TURRET (95) is posted about the turret unless one is queued (FUN_000161b0). That test has **no field of view**:
  a character takes the goal whichever way it faces. A running grant (Squad commands' 10 s) runs on, and its run-out
  clears the bit until the next step sets it again. **The bit outlives the turret**: only a running grant's run-out
  (0x1b1ff-0x1b235) and a mode change (FUN_00018000 in modes 1, 3 and 5) clear it, so a Cover Me member keeps it
  after the turret's death, until a later grant runs out or its mode is set again (the game's code, leads2 §18.11;
  `Command::allow_combat` sets it the same way).
* **50 m or more**: nothing for a squad brain (brain+0x3c4 bit 8); another brain's +0x794 record is woken
  (FUN_00055390), a dormancy the demo's brains don't have (not modelled). An entry 50 m or more away keeps the bits its
  last record gave.
* The contact walk (FUN_000447b0 -> FUN_00054950) runs the entry's clock: a living turret's entry unseen over 15 s is
  forgotten. A turret that dies leaves the list and its entry goes (the game's handle goes null when the object is
  deleted, a frame later; the demo drops it at the first step after the death), and an EVT_TURRET queued about it
  with it.
  **A kind-5 entry with its ray bit counts as an enemy known** (it clears brain+0x3c4 bit 7 as a seen character does:
  `brain::knows_enemy`). In the demo that reaches a level character's brain: hit while such a turret is its only
  contact, it posts EVT_DAMAGE_LIGHT or _HEAVY, not EVT_DAMAGED_NO_ENEMIES (play_enemies.rs `damaged`,
  [enemies.md](../enemies.md)), and the rest of the handler takes it as knowing an enemy too (`brain::attacked`: a
  near miss is EVT_SHOT_AT for its goal machine, which its next step takes ("Who runs it" below), and tells it
  nobody; a hit doesn't send it home after). The squad's
  hit reactions (`play_squad_hit.rs`) read it too since #549 (`squad_hit::knows_enemy`: a kind-1 contact or a turret
  with its ray bit): a bolt on such a member is EVT_DAMAGE_LIGHT / _HEAVY, not EVT_DAMAGED_NO_ENEMIES, and a hostile
  character's hit posts EVT_DAMAGED by the enemy-known rule. Their EVT_DAMAGED still needs the attacker itself to be a
  contact. The
  alert state (FUN_00047730) doesn't drop back to 0 while the map holds a kind-5 entry (it counts the whole map), and
  doesn't rise from 0 on one (that needs an identified character).

**The muzzle bit for a turret** (FUN_00057570 -> FUN_00057360, the character the shooter): after a clear ray test,
the corridor from the character's gun's muzzle 0 to the turret's bounding sphere's centre (FUN_00022bc0 for a target
that isn't a character, 0x574eb) and 0.01 m past it (0x3a4f98, added at 0x5752e), meeting the world and any third
character; clear without a test while its gun is being raised; blocked with no gun. The demo's pair table
(`play_turret_ai.rs`) keeps it beside the ray's bit, and is renewed whoever runs the turret: the world's table runs
during a player's session too, where Turrets 6's stood still.

**EVT_TURRET and GOAL_ATTACK_GUARD** (`think`; the goal's start 0x318d0 and its update FUN_00031b40):
* The name table (0x3bdb98) calls 95 EVT_DEBUG3; personality.xml's note (h_0d1a0224) calls it EVT_TURRET. Its entry
  draws GOAL_ATTACK_GUARD (14) alone, at priority 18.5 with the decay 86.86, in `default`, h_0bb586cf, GUARD's
  h_155e52d6, FOLLOW's h_169b2725 and WINGMAN's h_ea20a17d (which each member's own WINGMAN personality inherits:
  Brutus's h_e2667523, Hawk's h_034f123e) and in the personalities that inherit one of them. **MOVE_OUT's h_0f69b8b2
  has none**: a member moving out takes no goal, and takes it at its point, where the arrival's mode change to GUARD
  empties the heap and the next step posts again.
* 18.5 is over EVT_ENEMY_SEEN's 18: the goal stands over the attack goal, and an event is taken over it only from an
  entry above it (FUN_0003abe0): a hit's dodge (EVT_DAMAGED 20.2 in FOLLOW and WINGMAN) is, the player's hit's
  (EVT_DAMAGED_BY_PC 15) isn't (`play_squad_hit.rs`). One EVT_TURRET is kept: FUN_000161b0 refuses a second post
  about the same turret, and the decay's second pass (FUN_0001b4b0) removes every one-shot event but the front one.
* **Its target is the event's turret** (the goal record's +0x58), not the target pick's (FUN_0004ab70 and FUN_0004ad00
  hand over kind-1 entries only).
* It fails when the target is dead (+0x70 bit 0) or no contact (FUN_000388b0), and for a brain that isn't of a squad
  type when the turret is beyond its gun's reach (FUN_00023d00, hips to the turret's node: the start posts EVT_DEBUG1
  and goes on, the update posts it again and fails, 0x31c05-0x31c17).
* Its look (brain+0x488) is the level unit vector from the root node to the turret's origin, which the view turns to
  at the sensor's rate (`Sensor::view_rate`, as GOAL_ALERT's look); with no route under way it stands (FUN_0004d970
  mode 1; it never paths toward the turret) and runs the attack check (FUN_00024f80) at **34 degrees** (0x42080000):
  reason 0 the skill's hold, 4 the entry's muzzle bit, 5 allow_combat, 9 seen with the ray, 10 a blast gun's least
  distance (the shot step's for every AI, `missile::lob_holds`), 11 the turret within 34 degrees of the look. The
  burst gate (6) lets this goal fire always within 60 m (FUN_00024950); beyond 60 m it takes the timer branch on the
  type's own values. Since #569 the module asks it between reasons 5 and 9 (`reaches_gate`, then `vary::fires` with goal
  14 and the turret's origin, then `past_gate`; [brain/burst-gate.md](../brain/burst-gate.md)): a squad brain in GUARD
  fires always at any distance, and a refused frame holds the fire with the goal kept and the gun lowered (`Act::paused`:
  the squad's `hold_up` doesn't raise it again).
* **Its aim point is the turret's bounding sphere's centre, with no miss**: FUN_00024f80 gives a character (class 3)
  FUN_00024c00's miss and anything else FUN_00022bc0's centre (its origin without one) with the miss zeroed
  (0x253e5-0x25447), and hands the point to the gun (FUN_0022dc60, 0x25480).
* It ends when the turret dies or the contact goes; a mode change empties the goal stack and the heap (FUN_00018040,
  `Command::set_mode`, whose stamp the module watches) and the next step posts again. **Nothing else ends it**
  (FUN_00031b40 never reads the attack check's answer, and the goal record has no lifetime): a member whose muzzle
  corridor is cut holds the goal, aiming and not firing, for as long as a pair test finds its sight ray clear at least
  once every 15 s, and it doesn't follow Tex away (Cover Me's leash, FUN_00042c90, posts only for a member with a
  target, and a turret is never one). That is the game's code (leads2 §18.11), unfilmed; m14_a's `h_e0e929db` below
  shows it in the demo.

**Who runs it.** An AI squad member with no brain (`play_orders.rs` `think`, by its mode's personality: Cover Me,
Fire At Will and Stand Ground answer, Move To doesn't), a following brain unit (before its follow), a test map NPC
set to fight (#619, below) and a level
character's brain (`play_brain.rs` `turret_goal`: after its throw, its calls, GOAL_HIDE, GOAL_ALERT and the way home,
which rank above 18.5 or are taken by `alarm::run` with this goal's 18.5 to beat, and over its fight and calm goals).
A brain whose only enemy is a turret has the goal on its calm path, where the goals pushed over a goal run over it as
over the attack goal in a fight (`play_restart.rs`, [brain/restarts.md](../brain/restarts.md); while its AI holds a
turret, `turret_contacts::holds`): a near miss's EVT_SHOT_AT (20.15, over 18.5: `default`'s GOAL_DODGE 1 : NOOP 9) is
taken at its next step, not left for its next fight, and a hit reaction stands the goal aside (no attack check, no
fire, the look where the goal left it). When they're over the goal takes up where it stood (FUN_000377b0 at 0x37d85
starts it again; the start's call for help isn't modelled, below).
A squad member's dodge asked of it is played first (none in Stand Ground); else it holds its gun up, as the attack
check raises it before reasons 4 to 11 (0x2509c), but not while its skill holds fire (reason 0 refuses first,
0x2507a: a stealthed Hawk). The controlled character runs none (its sensor is cleared every frame).

**Which personality a squad member answers by (#712).** Its mode's (`orders::personality_of`), looked up as
FUN_00018390 gives a brain's mode its own (`brain::personality_of`): a mode the type names nothing for, or a
name personality.xml lacks, takes the type's `personality-freewill`, else `default`. The four and the squad
deathmatch types name every mode's. The class squads' types (the Terrorist Cell, the Kingman Posse, the Mutant
Horde) are made from campaign enemies, which name the freewill one alone, so `Class::apply_seated` gives them
the sdm types' ([character-types.md](../character-types.md) "Deathmatch classes"); before #712 their members
posted EVT_TURRET and answered it with nothing ("EVT_TURRET about a turret has no entry in personality
h_00000000, mode FOLLOW: no goal"), while the turret fired at them. A campaign enemy's type put into a slot
by the T menu (or a squad of Reloaded's own made of such types) keeps its `<ai>` as the data has it and
answers by its FREEWILL personality in every mode, Move To included (where a type that names the move-out
personality, which has no EVT_TURRET entry, takes no goal on the way). That fallback for a slot member is
Reloaded's own (only Reloaded puts such a type into a slot: the T menu and the presets' tuned members), and
only EVT_TURRET takes it: the member's other events, its low health and its idle look up
`orders::personality_of` alone, so it gets no grant of combat and uses no medkit.

Verified (#712; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, compared with 0.2.1's exe): on the flat map with
`BF_MAP=flat BF_TEST_GOTO=0,8,0,8 BF_TEST_HEALTH=99999 BF_TEST_PLACE="0.3,Human turret (e05),4.5,-30,0,0,enemy"
BF_TEST_SQUAD_PRESET=0.3,<squad> BF_BRAIN_LOG=1 BF_SCENERY_LOG=1`, the members stand 41 to 44 m from the turret.
* **The Terrorist Cell**: the three take GOAL_ATTACK_GUARD by FOLLOW's h_169b2725 (2.93 to 3.13 s) and destroy the
  turret at 5.00 s; in Stand Ground (`BF_TEST_ORDER=all,guard@0.45`) by h_155e52d6, its first hit at 3.40 s. 0.2.1
  logs "no entry in personality h_00000000" for each, and the turret fires (72 shots in 22 s) with no hit on it.
* **The Kingman Posse and the Mutant Horde** take the same goals. The Kingman Posse's turret goes at 10.47 s by the
  Ugly Mutant alone: the Supermutant's MNR-7 Bio reaches 40 m and the turret stands about 41 m from his muzzle (his
  bolts die short, `BF_SHOT_LOG=1`), and the Subversive's muzzle corridor is blocked.
* **Campaign types in slots** (`BF_TEST_SQUAD_SLOT="0.3,flint,red hand@e05;0.3,brutus,terrorist@m03_c;0.3,hawk,
  subversive@m03_c"`): each takes the goal by its FREEWILL h_f0330ad7, the turret gone at 5.60 s (0.2.1: no
  entry). `seer_zealots` and `feral_outcast_pack`, whose tuned members are campaign types, answer by theirs too.
* **e05 take24's staging** (the recipe above, `BF_TEST_SQUAD_PRESET=0.05,terrorist_cell`, the warps at 0.3 s): the
  Red Hand and the Subversive take the turret at 38.8 and 40.3 m (28.33, 28.47 s) and it is destroyed at 30.47 s, +600.
* **Unchanged**: the campaign squad, the five squad deathmatch squads and the V-Squad on the flat staging (150
  frames each, the campaign squad also in Stand Ground and Cover Me): **0 frames differ** from 0.2.1's, the logs
  only in decals' entity ids.
* **Idle**: under Cover Me the class squads' draws between kneels now include FOLLOW's plain standing pause (6 s)
  beside the crouch and the cautious pause, as the squad deathmatch types' do; under Fire At Will and Stand Ground
  they idle as before.
* `cargo test`: `every_class_names_a_follow_personality_that_answers_a_turret` (the game's personality.xml) and
  `a_following_npc_answers_a_turret_by_follow_else_freewill_and_a_dummy_never` (a slot member's lookup).

**The test map's NPCs (#619).** A placed NPC (the map editor's, `BF_TEST_NPC`) is a squad slot with `npc` set, so the sense
step above already ran for it (`update_player` runs `sense` for every squad slot): a hostile turret within 50 m with a clear
ray was its contact, allow_combat was set and its EVT_TURRET was posted, and nothing answered it. Now
(`play_goals.rs` `npc_fight`, `npc_turret`, `npc_calm`; `play_orders.rs` `turret_personality`; `NpcMove::Turret`, which
`play.rs` applies through `testtools::npc_ai`):
* **One set to fight** (a friend or an enemy) answers with GOAL_ATTACK_GUARD as a level character's brain does, in the
  brains' order (`play_brain.rs` `think` and `calm`): the fall-back (EVT_TGT_TOO_CLOSE, 20.17), the dodge (20.15) and the
  hit reactions (20.2) go over it, it (18.5) goes over the attack goal (18), which waits under it and starts again once the
  turret is gone (`Goals::fight_paused`: its approach is decided afresh). With nothing to fight (it knows no hostile, or none
  it can use) the goals over it run while it holds a turret (`turret_contacts::holds`) and the goal runs on the calm path.
  The goal's start gives up the NPC's walk, its approach and its route; the NPC stands, turns to the turret (`Npc::face`),
  the gun up, and fires at the sphere's centre when the attack check passes, with no miss (the shot is `ai_fire`'s, as a
  member's, through the burst gate since #569). It **knows an enemy by a turret contact with its ray clear**, as a brain
  does (the contact walk counts a kind-5 entry with its ray bit as it counts a character, FUN_000447b0): a near miss on
  one that holds only a turret is EVT_SHOT_AT for its goal machine (`brain::attacked`), taken at its next step over the
  goal, and a turret's bolt on one of its own type (not the squad's four, whose `play_squad_hit.rs` has read it so since
  #549) is EVT_DAMAGE_LIGHT or _HEAVY, not EVT_DAMAGED_NO_ENEMIES's stun or knock-down (`enemies::knows_an_enemy`). A
  dummy keeps no enemy.
* **Its personality** is the one the game's brain would run (`goals::npc_turret_personality`, the same for a standing NPC and
  for a following one, `orders::turret_personality`): the game runs FOLLOW for a squad type's fresh brain and FREEWILL for any
  other (FUN_00016ff0). So a **squad type** (the type's flag h_e78efbb2, `player_type`: the 47 types that name a FOLLOW
  personality, h_169b2725 in each, which has the entry: the squad's four, the marines, McTavish, the friendly colonists and the
  multiplayer types) answers by its FOLLOW personality, and any other type by its FREEWILL one (the placement's, else the
  type's `personality-freewill`). **126 of the 128 types have the entry** by that rule. The two that don't are not squad
  types: m01_a's h_05578f70 and m04_a's h_13ee9801, whose FREEWILL h_0b9ace5e is a root personality with no EVT_TURRET entry;
  an NPC of one logs "EVT_TURRET about a turret has no entry in personality h_0b9ace5e: no goal" and doesn't answer. The six
  multiplayer deathmatch types whose FREEWILL personalities (h_066f2bf6, h_115ad7f3, h_145901da) aren't in personality.xml
  at all (mp_tex, h_048b8580, h_086bd9cc, h_e3a313c1, h_e973af9e, h_e49fda49) are squad types, so they answer by FOLLOW's:
  `BF_TEST_NPC=...,confed marine,...` takes the first of them (h_048b8580), which answers standing. A Red Hand set to follow
  logged "no entry in personality h_00000000, mode FOLLOW: no goal" before #619, and answers by its FREEWILL
  h_f0330ad7 now. The NPC's attack goal and the goals over it (the dodge, the hit reactions) keep its FREEWILL (#336, #405).
* **A dummy never fires**, at a turret as at anyone (#364's rule, the product owner's choice): the turret pass still makes its
  contact and posts the event (`BF_TURRET_LOG`), nothing answers it, and a goal it ran as a fighter ends when it is made a
  dummy (`turret_contacts::let_go`). A following dummy used to attack a hostile turret (`orders::think` took it by the FOLLOW
  personality, and the dummy flag didn't gate it): it doesn't now. A follower set to fight answers as it did.

Verified (#619; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, frames looked at: the first build (slot 5) against main's
cc8d081 exe, then the review's build (slot 3, aebea12) against main's e68eb75 exe and against the first build's logs; on the
flat floor, `BF_MAP=flat BF_TEST_GOTO=0,20,0,20 BF_TEST_HEALTH=99999 BF_TEST_PLACE="0.3,Human turret
(e05),4.5,-30,0,0,enemy" BF_TEST_NPC="0.5,hawk,friend,fight,4.5,-6" BF_TEST_NPC_HP=0.6,1,999 BF_BRAIN_LOG=1 BF_TURRET_LOG=1
BF_SCENERY_LOG=1 BF_GOAL_WATCH=0.5 -- --test`, 300 frames; the turret stands at x 4.5 because the floor's pillar at (0, -18) is
on the x = 0 line to one at (0, -30)):
* **A friend set to fight** (the staging above): Hawk takes the turret as a contact at 24.02 m (2.47 s), GOAL_ATTACK_GUARD
  by his FOLLOW personality h_169b2725 (the squad-type rule; the first build drew it from his FREEWILL h_10b666d9, and its 80
  event lines are the review's but for that name), the turret takes him as its target at 4.47 s, and he hits it 16 times from
  4.13 s to its break at 14.00 s (the goal ends at 13.40 s by the NPC's clock); main's exe logs the contact and the post and
  nothing more (no goal, no hit). Frames (`BF_VIEW_AT=-14,4,-18,-90,-3 BF_NO_HUD=1`, 270 frames): the turret idle at 3 s, firing its green
  bolts from 5 s, the fireball at 14.33 s, the smoke at 16 s and the wreck at 17.67 s; from close by (`BF_VIEW_AT=8,1.8,-9,130,-3`,
  150 frames) Hawk stands turned to the turret, the red marks of its bolts on him from 5 s.
* **An enemy against a friendly turret** (`BF_TEST_PLACE="...,friend"`, `BF_TEST_NPC="0.5,h_12073efa,enemy,fight,4.5,-6"`, 450
  frames): the Red Hand's attack goal on Tex first (EVT_ENEMY_SEEN, it approaches and stands 26.1 m off); at 7.60 s it takes
  the turret (24.94 m, its alert state 2 by then): GOAL_ATTACK_GUARD by h_f0330ad7, the rows read `ATTACK_GUARD (a turret,
  EVT_TURRET) ... target turret h_06aaf5b1 24.9 m` with the attack goal under it; it hits the turret 9 times from 9.60 s and
  breaks it at 14.00 s, and the attack goal starts again (`attack: stands`, target Squad(3)).
* **The fall-back over the goal** (the same, Tex running at it with `BF_TEST_GOTO=4.5,40,4.5,-6`, 450 frames): the goal runs
  from 2.47 s (34.82 m); at 5.13 s Tex is 2.53 m off, within the Red Hand's 3.0 m: EVT_TGT_TOO_CLOSE, ATTACK_FALLBACK (7 m
  straight back, BACKPEDAL) over it, done at 5.80 s (8.2 m off); the goal's rows come back from 6.53 s, the turret breaks at
  9.80 s and the attack goal is back (`attack: stands ... target Squad(3) 12.3 m`).
* **A near miss on the calm path and a bolt on a fighter** (the review's build; `BF_MAP=flat BF_TEST_GOTO=5.5,20,5.5,20
  BF_CAMERA_PITCH=-0.113 BF_TEST_TRIGGER=3.0-14.0 BF_TEST_HEALTH=99999 BF_TEST_PLACE="0.3,Human turret (e05),4.5,-30,0,0,friend"
  BF_TEST_NPC="0.5,h_12073efa,enemy,fight,4.5,-6,,270" BF_TEST_NPC_HP=0.6,1,999 BF_BRAIN_LOG=1 BF_TURRET_LOG=1 BF_ENEMY_LOG=1
  BF_GOAL_WATCH=0.25 BF_VIEW_AT=9,2.0,-1,25,-4 BF_NO_HUD=1 -- --test`, 300 frames): a Red Hand set to fight faces a turret of the
  squad's side 24 m off, with the player 26 m behind it, out of its view, firing level bolts that pass beside it from 3.0 s (the
  world's clock), so it knows no character, only the turret. GOAL_ATTACK_GUARD runs from 2.47 s; the near miss at 2.67 s is EVT_SHOT_AT taken over
  the goal (drawn: NOOP), and the one at 3.07 s draws **GOAL_DODGE (DODGE_LEFT) over its ATTACK_GUARD on a turret**: the rows
  read `GOAL_DODGE (EVT_SHOT_AT) ... motion DODGE_LEFT`, the Red Hand rolls about 4 m to the left (x 4.45 to 0.5, the frames show
  the roll), "GOAL_DODGE over: its ATTACK_GUARD on a turret starts again" at 5.00 s and the rows are `ATTACK_GUARD` again from
  5.80 s. The turret's bolts that hit it from 4.27 s on, three of them while it dodges, all log `damage, record ... of max 999:
  light` (EVT_DAMAGE_LIGHT, which has no stun), where main's e68eb75 exe, with no goal, logs every one as "no enemy known:
  EVT_DAMAGED_NO_ENEMIES" and a KNOCKDOWN at 6.73 s; the first build logs the same "light" lines (it aims at the turret) but no
  EVT_SHOT_AT and no dodge. When the goal ends (10.07 s, the turret broken) a bolt still in flight (10.13 s) is "no enemy
  known" and knocks it down (10.47 s), as the game's brain would. These times are the NPC's clock (the log's `t=`; the world's is
  0.6 s ahead: the turret breaks at 10.67 s). Without `BF_VIEW_AT` this staging's Red Hand falls at about 3.6 s and stays down,
  and its log goes quiet; that happens on main's exe too and has not been looked into, so the view is part of the staging.
* **e05's own turret** (`BF_MAP=e05 BF_TEST_NO_HOSTILES=1 BF_TEST_HEALTH=99999 BF_TEST_NPC="0.5,hawk,friend,fight,14.19,-68.10,40"`
  with `BF_TEST_NPC_HP=0.6,1,999`, 450 frames): Hawk takes `h_e6c32f56` at 32.90 m (2.47 s) and destroys it at 12.60 s (the
  goal ends at 12.00 s; the review's build prints the same lines but for the personality's name). **A `confed marine`** (the
  first loaded, h_048b8580, FREEWILL h_066f2bf6; the ticket's literal case, `BF_TEST_NPC="0.5,confed marine,friend,fight,4.5,-6"`
  on the flat staging above, 330 frames) logged "has no entry in personality h_066f2bf6: no goal" and didn't fire in the first
  build, which drew every standing NPC's goal from its FREEWILL, and main's exe logs the contact and the post and nothing more;
  with the squad-type rule it takes the contact at 2.47 s and runs GOAL_ATTACK_GUARD by FOLLOW's h_169b2725 ("personality
  h_169b2725" in its log line), the turret takes it as its target at 4.47 s and it hits the turret from 4.13 s (50 hit points
  down to 30.46 at 17.00 s). `confed marine@m01_a` took the turret by h_f0330ad7 and broke it at 9.67 s (the same 69 lines in
  both builds).
  An enemy Red Hand on the same spot with e05's turret put on the squad's side (`BF_TEST_TURRET_SIDE=1,h_e6c32f56,0`,
  `BF_TEST_NPC="0.5,h_12073efa,enemy,fight,14.19,-68.10,40"`, 450 frames) takes it at 32.79 m (2.87 s) by h_f0330ad7, its rows
  `ATTACK_GUARD (a turret, EVT_TURRET) ... facing -118 ... target turret h_e6c32f56 32.8 m` as #540's Red Hand brains' read, and
  breaks it at 8.67 s.
* **A dummy** (`hawk,friend,dummy,4.5,-6`, 300 frames): the contact at 2.47 s and the post, the turret takes him as its target at
  4.47 s, and nothing else of the NPC: no goal, and the turret's hit points stay at 50 (the only "breakable 0" line is its
  placement's). **A following dummy** (`BF_TEST_GOTO=4.5,-2,4.5,-2`, `hawk,friend,dummy+follow,4.5,-6`): the same, where main's
  exe has it take GOAL_ATTACK_GUARD ("personality h_169b2725, mode FOLLOW") at 2.47 s and hit the turret from 4.13 s.
* **A follower set to fight** (`hawk,friend,fight+follow,4.5,-6`, 300 frames): main's exe and this build print the same 117
  lines and the same 300 frames (the goal by FOLLOW's h_169b2725, the turret destroyed at 13.13 s). A Red Hand set to
  follow (`h_12073efa,friend,fight+follow`) takes the goal by h_f0330ad7 at 2.47 s and breaks the turret at 9.00 s, where
  main's exe logs the "no entry in personality h_00000000, mode FOLLOW: no goal". The review's build prints the first build's
  lines for these two (117 and 92 lines) and for the two dummies (88 and 89): the personality rule changes nothing there.
* **The 50 m line and the ray** (a Hawk set to fight, the turret at (4.5, -30)): at z 19.45 (49.45 m from its root node to
  the turret's origin) the contact, the post and the goal at 2.47 s; at z 20.55 (50.55 m) nothing. With the turret at (0, -30)
  and Hawk at (0, -6) the pillar at (0, -18) cuts the ray ("the turret tests its ray to hawk (NPC 1): blocked 11.68 m along
  by the terrain") and Hawk takes no contact and no goal.
* **Regressions** (main's cc8d081 exe against this build, `tools/capture_diff.py frames`): the tutorial
  (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 150 frames), sdm_e34 (`BF_TEST_FIRE=1`, 150), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29
  BF_TEST_FIRE=1`, 120), e05's start (`BF_TEST_FIRE=1`, 150), the hostile turret against the full squad (`BF_TEST_PLACE="0.3,Human
  turret on its stand,0,-14,180,0,enemy" BF_TEST_GOTO=0,0,0,0 BF_TEST_FULL_SQUAD=1`, 240: Hawk destroys it at 10.53 s, 77
  lines the same), the squad's take24 staging above (600 frames, 473 lines) and the enemies' (`BF_TEST_TURRET_SIDE=1,h_e6c32f56,0
  BF_GOAL_WATCH=0.1`, 450 frames, 3780 lines, 143 `ATTACK_GUARD` rows): **0 frames and no log line differ**. The review's
  build against main's e68eb75 exe: the tutorial, sdm_e34, e34, e05's start, the full squad (240 frames) and the enemies'
  staging (450) again, **0 frames differ in each** (the take24 staging wasn't run again).
* `cargo test`: the NPC's goal on its calm path (the goal, a near miss posted by `attacked` from the turret contact alone and
  taken over the goal, a hit reaction standing it aside, its end), over the attack goal and starting it again, a dummy's hold,
  a standing NPC's personality by its type (a squad type's FOLLOW with a FREEWILL that has no entry, another type's FREEWILL),
  the enemy-known rule for a fighter and a dummy, and a follower's personality by its type and its fight flag
  (`orders::turret_personality`): 932 tests of the demo and 152 of the library pass (920 and 151 on the first build, before
  main's merge and the review's two tests).

What differs from the game, the NPCs': a squad type's attack goal, dodge and hit reactions come from its FREEWILL
personality (#336, #405), where the game's brain, running FOLLOW, draws them all from FOLLOW's: only EVT_TURRET's goal takes the
game's personality; the start's call for help isn't made (as the brains'); the NPC's body turns the demo's
way (`npc_ai` stops about 11 degrees short of the bearing it aims at, inside the attack check's 34); a non-squad NPC has the
brains' gun-reach rule, a squad type's is spared it as a member's is; the NPC has no home area and doesn't path to a turret
(the goal never does). The multiplayer bots (`play_bots.rs`) are `npc_fight` NPCs too and take the goal the same way; none of
the levels with turrets (Turrets 1's table) is a multiplayer map, so it wasn't run. A following NPC set to fight is near-missed
while it follows, and may draw a GOAL_DODGE for that old near miss once it is set to stay (the EVT_SHOT_AT post stays: true for
character contacts since #405, and now for turret contacts too); not fixed here.

**Hooks and logs.** `BF_TEST_TURRET_SIDE=<s>,<turret>,<team>[;...]` gives a turret a team at sim time s, the
takes' trainer poke of turret+0x1c0 (the turret by its object's name: `h_` and the hash, the hash alone, or a name to
hash): `1,h_e6c32f56,0` puts e05's turret on the squad's side, `-1` on nobody's. An entry that doesn't parse is said
(`BF_TEST_TURRET_SIDE: "3,x" isn't <s>,<turret>,<team> ...: left out`) and left out. It isn't Turrets 4's
`BF_TEST_TURRET_TEAM=<team>`, the team a turret is put on as the player takes it, which now says a value that isn't a
number in the same way. `BF_BRAIN_LOG=1` or
`BF_SIGHT_LOG=1` log the contact made ("brutus: takes turret h_e6c32f56 as a contact (kind 5, FUN_000435f0): 40.36 m
from its root node to the turret's origin, the pair's ray clear") and forgotten ("it has left the world (dead, or
taken out)", "its team 0 is no longer hostile to its 0 (FUN_0003eee0); its EVT_TURRET dropped (FUN_0003d8e0)",
"unseen 15.1 s (FUN_00054950)"), its bits as they change ("seen true (the field of view and the ray), ray true,
muzzle corridor true"), each EVT_TURRET post ("allow_combat set (no timer), allow 1"; a post its personality refuses
once), the goal's start ("GOAL_ATTACK_GUARD (14) on turret h_e6c32f56, 40.36 m off (EVT_TURRET at priority 18.5,
personality h_169b2725, mode FOLLOW)"), a refusal ("has no entry in personality h_0f69b8b2, mode MOVE_OUT: no goal")
and its end ("its contact is gone ..."), and a mode change dropping the event and the goal; the goals pushed over it
name it ("GOAL_DODGE (DODGE_LEFT) over its ATTACK_GUARD on a turret", "a hit reaction runs over its ATTACK_GUARD on a
turret", "the hit reaction over: its ATTACK_GUARD on a turret starts again"). While the goal has the
character's frame (not while a goal over it runs: a call's, GOAL_ALERT's, a dodge's, a scripted one),
`BF_ORDER_LOG=2`'s rows show it as `g14ATTACK_GUARD` and `BF_GOAL_WATCH=<s>`'s rows (the level characters) as
`ATTACK_GUARD (a turret, EVT_TURRET)` with `target turret h_e6c32f56 32.8 m` (the turret, from the root node to its
origin; `play_turret_contacts.rs` `watch_target`). `BF_TURRET_LOG=1`'s pair tests say the muzzle bit ("its muzzle
corridor to the turret clear").

Verified (`BF_MUTE=1 BF_BACKGROUND=1`; on e05 take24's staging, `BF_MAP=e05 BF_CHARACTER=tex BF_TEST_NO_HOSTILES=1
BF_TEST_HEALTH=99999 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78
BF_TEST_WARP="0.1,hawk,-56.51,-57.74,20,35.31;0.1,brutus,-53.15,-61.32,-83,35.24" BF_BRAIN_LOG=1 BF_ORDER_LOG=2
BF_TURRET_LOG=1 BF_SCENERY_LOG=1`, Tex on the turret's platform and the two following him):
* **The start's FOLLOW** (600 frames): Brutus takes the turret at 40.36 m (20.60 s) and Hawk at 38.06 m (25.87 s),
  both by FOLLOW's h_169b2725; they stand, turn and fire, and the turret is destroyed by Hawk at 27.80 s, +600 (1000 x
  0.6); both goals end and they follow again. The pair rays on their way were blocked by the object 126 until about
  40 m: the demo's route to Tex isn't take24's (along z about -52), where they turned at the 50 m line. Frames
  (`BF_VIEW_AT=42.6,50.4,-71.5,-165,4`): the hit sparks on the turret from 22.67 s, its break and debris at 28.00 s.
* **The 50 m line** (`BF_TEST_ORDER="brutus,guard@0.2;hawk,guard@0.2"`, Brutus warped to (-5.77, -52.11), then at 14 s
  to (-4.78, -52.25)): at 50.5 m with a clear ray, no contact; at 49.73 m the contact, GUARD's h_155e52d6, allow 0 to
  1, and fire.
* **Fire At Will** (`BF_TEST_ORDER=all,fire@0.2`): Brutus at 38.03 m (25.73 s, his h_e2667523), Hawk at 40.70 m
  (28.40 s, h_034f123e), the turret destroyed at 31.53 s.
* **Cover Me after Fire At Will** (`all,fire@0.2;all,cover@0.25`, allow 0): the turret's own post allows combat:
  Brutus at 26.13 s (allow 0 to 1), Hawk at 31.40 s, the turret destroyed at 33.00 s.
* **Move To** (`brutus,move,-2,-53@0.2`): Brutus makes the contact on the way (46.08 m, 25.73 s; allow_combat set,
  "no entry in personality h_0f69b8b2, mode MOVE_OUT: no goal"), reaches the point at 26.13 s (GUARD), takes the goal
  at 26.20 s and hits the turret from 27.80 s.
* **A side change while the goal runs** (`BF_TEST_TURRET_SIDE="22,h_e6c32f56,0;24.5,h_e6c32f56,1"`): at 22.00 s Brutus
  forgets it ("its team 0 is no longer hostile to its 0 (FUN_0003eee0); its EVT_TURRET dropped") and the goal ends; at
  24.53 s, hostile again, he takes it at once (32.13 m: the pair's ray bit kept from its last test) and the goal
  again; Hawk takes it at 25.80 s and destroys it at 27.47 s.
* **The enemies** (the same staging with the hostiles, `BF_TEST_TURRET_SIDE=1,h_e6c32f56,0`): two Red Hand brains
  take it at 32.79 and 32.24 m (13.53 and 13.60 s) by their h_f0330ad7, and one destroys it at 21.33 s. With
  `BF_GOAL_WATCH=0.1` (450 frames) their rows read `Red Hand: ATTACK_GUARD (a turret, EVT_TURRET) at (14.19, 36.35,
  -68.10) facing -118 ... target turret h_e6c32f56 32.8 m` and the same at (15.07, 36.35, -68.22) with 32.1 m, from
  13.67 and 13.73 s to 21.33 s (the watch's clock is the controlled character's, a frame ahead of the brains' log
  here). The second had been in its attack goal on Tex (`attack ... target Squad(0) 31.8 m` at 13.47 s), which the
  turret goal stood over; at 21.40 s both are back in it (`attack: crouches`, `attack: stands`, target Squad(3)).
* **The hooks' messages** (e05, 60 frames): `BF_TEST_TURRET_SIDE="1,h_e6c32f56,0;3,x;;1.5,h_e6c32f56,one"` says
  `"3,x"` and `"1.5,h_e6c32f56,one"` and leaves them out, and sets the team at 1.00 s; Turrets 4's
  `BF_TEST_TURRET_TEAM=1,h_e6c32f56,0` with `BF_TEST_TURRET_TAKE=2.0,h_e6c32f56` says at the take-over that it isn't
  a team number, and the turret keeps its team.
* **m03_b's ray turret** (`BF_MAP=m03_b BF_TEST_NO_HOSTILES=1 BF_TEST_HEALTH=99999
  BF_TEST_GOTO=211.76,-44.17,211.76,-44.17,33.64
  BF_TEST_WARP="0.1,brutus,206,-46,0,33.64;0.1,hawk,217,-46,0,33.64;0.1,flint,211.76,-49,0,33.64"
  BF_TEST_ORDER=all,guard@0.3`, 240 frames): Hawk, Brutus and Flint take `h_17ffb9f3` at 12.83, 13.20 and 14.43 m
  (2.47 to 2.73 s) by GUARD's h_155e52d6; Brutus and Hawk hit it 28 times each in 16 s, 9999 to 9866 HP (the type's
  9999 hit points: the squad can't win here, by the data); Flint holds fire, Tex standing in his muzzle corridor (the
  pair test's "muzzle corridor to the turret blocked"). Frames (`BF_VIEW_AT=223,37,-40,90,-10 BF_NO_HUD=1`): Hawk
  kneeling and firing, the sparks on the turret, its beam on Tex. Warped farther out ((200, -60), (222, -60),
  (211, -66)), their rays are blocked by the terrain and the object 294 and nobody takes it.
* **m14_a** (`BF_MAP=m14_a BF_TEST_HEALTH=99999 BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7
  BF_TEST_WARP="0.1,brutus,-127,121,90,26.7;0.1,hawk,-127,117,90,26.7;0.1,flint,-130.5,117.5,90,26.7"`, FOLLOW, 600
  frames): the three take `h_ea9b807b` at 5.0 to 8.4 m (2.47 to 2.73 s) and Brutus destroys it at 3.40 s; then Brutus
  `h_1683dd54` (30.0 m, destroyed at 5.00 s) and the three the doorway's hanging `h_f192d1c1` (destroyed at 5.60 s):
  three turrets in 5.6 s, +900 each. Flint and Hawk then take `h_e0e929db` (36.9 and 30.7 m), whose ray comes and
  goes as it slews and whose muzzle corridor a wall (the object 118) blocks: they hold the goal facing it and never
  fire (to 40 s), as the rules have it (the goal stands, and nothing in it looks for a clear line).
* **Maps with no turret, and e05 out of reach, are main's** (`tools/capture_diff.py frames` and `state` on f631730's
  exe and this build): the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 150 frames), sdm_e34 (`BF_TEST_FIRE=1`, 150),
  e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 120) and e05 at its start (`BF_TEST_FIRE=1`, 150: the
  squad about 100 m from the turret): **0 frames differ**, the state lines by entity ids only.
* `cargo test`: the 50 m range (strict), the record (the bits in reach only, the field of view for seen, the 1.15),
  the attack check's gates on a turret, a mode change emptying the heap and the goal, the hook's parsing, the hit's
  floor at 18.5 (`play_squad_hit.rs`), the pair's muzzle bit (`play_turret_ai.rs`) and, through the brain's step
  (`brain::tests::the_goals_over_the_turret_goal_run_on_the_calm_path`), the goals over the goal on the calm path: the
  goal starts, a near miss is taken at the next step (it fails with the calm path's push left out), a hit reaction
  stands it aside and it has the frame again after.
* **The calm path's pushes** (#540's review): the enemies' staging above again: its log is f12b6d3's line for line
  but the two reworded restart lines ("a hit reaction runs over its attack goal: its end ..."), and its 15 frames are
  the same. No staging put a near miss on a brain while a turret was its only enemy (h_0319f0f0 is, for 0.87 s from
  13.53 s, until it sees Squad(3)): the take at the next step is the test's.
* **The burst gate** (#569, [brain/burst-gate.md](../brain/burst-gate.md)): until #569 the fire came in `ai_fire`'s
  bursts (0.4 to 1.3 s on, 0.25 to 0.95 s off), Reloaded's own for every goal, where the game's burst gate lets
  ATTACK_GUARD fire always within 60 m, so the members' fire on a turret was thinner than the game's: from the first
  hit to the break on e05, 4.6 to 6.4 s in the runs above (16 to 21 hits), about 5.8 s in take24 (48.4 HP at 9.75 s,
  gone at 15.56 s). Now the gate decides: within 60 m the goal fires always, its timers untouched, at the gun's own
  cadence. On take24's staging (the recipe above, 600 frames, `BF_AI_LOG=1 BF_SHOT_LOG=1`) Brutus takes the turret at
  40.4 m (20.60 s) and Hawk at 38.1 m (25.87 s), both on the gate's near branch for goal 14; the first hit at 21.40 s,
  the break at 27.13 s (**5.73 s**, 22 hits; take24 about 5.8 s, takes 06/07 of todo/569-ai-burst-gate 4.0-4.1 and
  3.5-3.6 gt), the longest stretch without a hit 1.07 s. Main's exe (e26521bf) on the same run: the break at 27.80 s,
  6.40 s from the first hit (21 hits), with stretches of 1.40 and 1.67 s between `ai_fire`'s bursts.

What differs from the game, the demo's own:
* The demo's pair table holds only the characters hostile to the turret's current team (Turrets 6): a pair new after
  a side change waits for its first test (2.5 s or more), and a pair from before keeps the bits of its last test (the
  side change above: the contact came back at once on a bit 2.5 s old). The game's table makes the turret's pairs
  as it joins the world (vtable +0xa4, 0x22a350 -> FUN_00056fe0); whether it holds pairs with its own side isn't
  traced.
* The goal's start's call for help (EVT_ALARM_CLOSE_RANGE to the friends within 15 m about its contact's world point,
  0x31943) isn't made: the demo's calls name a character. An enemy whose gun can't reach the turret takes no goal and
  posts no EVT_DEBUG1 about it (the game's starts the goal, posts 93 and fails in its first update; 93 draws HIDE in
  `default`).
* The update's walk of a route under way (brain+0x934, FUN_00026d80 mode 3) and its turn to the brain's own target
  when the goal record has +0x88 bit 13 (a scripted goal's flag) aren't modelled: the goal stands, as take24's
  members did, and ends with its turret.
* A Stand Ground member keeps the kneel it had: the goal's start and update don't touch the crouch (a guess that the
  game's keeps it too).
* A member in the goal doesn't step out of the player's line of fire: the demo's lane step (`squad_ai`, its stand-in
  for EVT_SHOT_BLOCKED_BY_FRIEND's GOAL_REPOSITION) is the follow's, and FOLLOW's and WINGMAN's entries for it (20.1,
  20.3) rank over 18.5, so the game's would step aside.
* The aim at the sphere's centre is the model's sphere over its posed parts (`Turrets::sphere`), the game's
  FUN_00022bc0 through vtable +0xac (0x158ca0); how far the two differ isn't measured.
* No take films a turret's contact made or lost but take24's two members: the numbers above are the code's.

**EVT_TURRET reaches the level's scripts (#568).** The post goes through the brain's message handler like any event
(FUN_000435f0 -> FUN_0004dff0 -> 0x3dce0), whose head relays it to the event-triggers listening to the character
(0x3dd57-0x3dd80) before it is queued: `sense` calls `alarm::relay(m, EVT_TURRET)` at each post, so `BF_HINT_LOG=1` /
`BF_TRIGGER_LOG=1` print "AI event EVT_TURRET (95) about <character>" and each filtered trigger's answer. And the event
sits in the heap the filters read (`play_event_filter.rs` `Heap`, through `play_turret_contacts.rs` `held`) at its entry's
priority, 18.5, while it is queued (which is while its ATTACK_GUARD runs: the goal's own event stays at the front), so an
event-trigger on EVT_ENEMY_SEEN (4, P1 18) with h_08267484 hears 95 itself (P2 18.5, M >= P1) and a goal's exit test sees the
18.5 at the front. A post the personality has no entry for is relayed too (the handler relays whatever it is given) and
left out of the heap (the game queues it at 1e-7, the demo drops it). See brain/event-filters.md for the e05 run.

Not here: the wake beyond 50 m (FUN_00055390); EVT_DEBUG1 (93) about a turret; a turret's own reply to being shot (its AI
picks by distance alone).

### Turrets 9: m09's console turrets and e05's second panel (#481)

**No new game code.** The chains these objects wire already ran through Turrets 1-8's machinery, #145's special uses and
#262's usable objects; #481 is those chains run against the level data and the takes (`todo/233-campaign-turrets`:
`spec481.md`, take39-42 for m09_b's console, take46 for e05's second panel, `shotlist2.md` S14 and S9). It found nothing to
fix in the demo, corrected five readings (four of the spec's, one of xemu's notes': the sparks' cause, the fovz ease, the
"+3.019 down" limit, the first console's death chain and the DNA line's start, all below), and pinned the console chain in a
test (`play_triggers.rs`, `an_m09_console_gives_its_turret_and_dies_with_it`: a player's use takes the turret each time, an
event naming another subject gives nobody anything, the property trigger that hears each use leaves the console alone, the
turret's DESTROYED takes the console's reticule-action away and a dead turret is given to nobody). The section is "Turrets
9" because #543 and #540 took 7 and 8 while the ticket waited for its footage. Read from the level data
(`decompiled/xml/m09_b`, `m09_x`, `m09_c` and `e05`, through `BF_DOOR_LOG=1` and `BF_TRIGGER_LOG=1`); the default.xbe
functions it runs on are in the code map already (levels-and-triggers.md's 0x200f50, 0x20108b, FUN_00158140, FUN_00157fe0
and 0x20b730, hud.md's FUN_000aa600 and FUN_000a9710, skills-and-stamina.md's FUN_00121f40).

**The eight consoles** (type h_efa01b1a, "Shrike console", reticule-action 1). The prompt "Hold [X] to activate Shrike
console." (take39: on screen from the first frame), the 0.3 s hold and the USE_OBJECT are every console's
([maps/gates-wall-panels-and-consoles.md](../maps/gates-wall-panels-and-consoles.md)), for any controlled character: the
router the USE_OBJECT reaches feeds a turret-trigger whose OPERATE is the take-over (Turrets 2), and a take-over asks no
skill (Tex in take39-41, Hawk in take42). Each console's turret, from the data:

| Level | Console (use point) | Router -> turret-trigger | Turret (origin) | Also fired by the use |
|---|---|---|---|---|
| m09_b | h_1b2a7b46 (-350.2, -8.2, 208.7) | trigger_router460 -> h_15b4528a | h_0bd989d6 (-390.1, -17.3, 286.6) | 3 Shrike Soldiers and a Shrike Heavy (spawn-triggers 155, 158, 156, 151); a sound |
| m09_b | h_ff4eeee5 (-409.0, -14.6, 289.0) | trigger_router463 -> h_e3dea605 | h_10d0d86c (-306.3, -3.1, 305.7) | a Soldier and a Heavy (246, 247); a sound |
| m09_b | h_09241a6a (-314.8, 35.9, -60.6) | trigger_router619 -> h_101f5487 | h_19d7e8fa (-291.2, 52.4, -153.4) | 2 Soldiers (211, 209) and script 803 (`m09_c_palace_spawn_02`, 8.5 s, 8 events) through trigger_router806, whose entries count 1 (once); a sound |
| m09_x | h_e447bf5f (94.2, 59.5, 12.8) | trigger_router481 -> h_f8c44f92 | h_02deb940 (99.4, 48.9, 42.4) | 4 Soldiers (143, 142, 637, 638); a sound; timers 759 (15 s) and 766 (4 s) start, once (their entries count 1) |
| m09_x | h_ed408fc9 (-102.3, 46.8, 176.4) | trigger_router483 -> h_07a98b8b | h_10d0d86c (-123.8, 34.6, 221.5) | 4 Soldiers (74, 73, 71, 466); a sound |
| m09_x | h_ff4eeee5 (-175.2, 32.6, 100.9) | trigger_router627 -> h_04082a43 | h_19d7e8fa (-173.2, 48.0, 162.4) | a sound |
| m09_c | h_ed408fc9 (251.0, 61.8, 271.9) | trigger_router399 -> h_1ec887f5 | h_19d7e8fa (259.9, 35.7, 194.2) | nothing |
| m09_c | h_f649de73 (123.0, 49.4, 371.7) | trigger_router554 -> h_ff337452 | h_0bd989d6 (3.8, 35.9, 292.4) | nothing |

(The turrets' names repeat from level to level: they are placement names, not archetype hashes (every one is of type
h_e2bbcbc5), and so are the consoles'. m09_b has two more turrets, h_fdb37d59 and h_f4b44dcf, with no console.) What a use
does, in the demo and by the data:
* **The take-over** is the router's, in the frame of the use: "console used" at 1.27 s for a press at 1.00 s (the 0.3 s
  hold at the capture's 15 frames a second), the OPERATE at 1.33 s and the session at 1.40 s, **0.40 s after the press**
  (take39 0.37 s, take40 0.43 s: the 0.3 s hold, the pad's poll and a 30 Hz frame). The view is Turrets 2's: m09_b's
  h_0bd989d6 puts the eye at (-391.738, -15.300, 287.190), the take's own numbers to the third decimal (the turret's
  origin + (-1.608, 2.0, 0.611)), the boom 1.99 (clear), 60 degrees across; the HUD is Turrets 4's for a Shrike turret: one
  ring, no ring motion, "[A] to disconnect" and "[Y] to self-destruct" for a Tex (133 and 146 wide at x 168 and 326) or
  "to reprogram" for a Hawk (133 and 131 wide at x 175 and 333). All eight take their turret by the same chain (the
  recipes below; the m09_x and m09_c views and HUDs are the same frames with their turrets' own eyes).
* **Aim, fire and zoom** are Turrets 3's, run on the Shrike turret's data (hinge rates 90 / 90, pitch -40 to 40, rest
  `ayaw 110.800` for h_0bd989d6, take39's own): with take39's inputs moved to the demo's take-over
  (`BF_TEST_RSTICK="5.03,1,0,1.0;6.03,-1,0,1.0;7.63,0,1,0.8;8.43,0,-1,0.8" BF_TEST_RT="10.03,1.0,3.0" BF_TURRET_LOG=3
  BF_TEST_NO_HOSTILES=1`, the watch rows of take39's format) the wanted yaw turns at 57.3 degrees a second (take39: 55.9, the
  stick's ramp-in; the hook's press lands two frames late, so a push of 1.0 s turns 49.7 degrees), the pitch goes up at 57.3 to
  the type's -40 limit (take39: 56.6, stopping at -40.000), the turret goes to the squad's team at the first pull (10.13 s for a
  pull at 10.03; take39: the row 0.1 s after the RT) and shoots at the cooldown 0.083 s. The zoom climbs about 1.0 a second
  from the pull and falls back the same after the release, as take39's zoom column has it (1.040 at 10.52 s of game time,
  1.937 at 11.39, 2.921 at 12.37, 3.000 at 13.35, then 2.054 at 14.31 and 1.111 at 15.28; its view's 60 degrees over the zoom,
  21.79 at 3.0): the demo's gunner rows (`BF_TURRET_LOG=2`) for the same pull read 1.2 at 10.2 s, 2.0 at 11.0 s, 3.0 from
  12.2 s, and 1.0 again at 15.0 s after the release at 13.03 s, and the run's frames close in on the ceiling crystal through
  the pull and open again after the release. The take's "+3.019 down" isn't a limit (below).
* **The sounds, spawn-triggers, timers and script** beside it: the sounds play on every use; the script and the timers run
  once, by their entries' count (1 in the data: m09_b's third console's router trigger_router806 (h_e843b22d), which carries
  script 803 and spawn-triggers 211 and 209 and passes a first use only, and m09_x's first console's timers 759 (h_02891a9d)
  and 766 (h_1f9954cf), whose use entries count 1, as does spawn-trigger 142's (h_fd73c872)); the other spawn-triggers hear
  every use and spawn once, by their arming. A second use after an A shows it (`BF_TEST_VB=36,3.0` with
  `BF_TEST_USE="1.0,0.6;5.0,0.6"`, m09_b's third console): the turret is taken again at 5.47 s and terminal_04 plays again,
  but trigger_router806 passes nothing, so script 803 and spawns 211 and 209 don't run again. On m09_x's first
  (`"1.0,0.6;7.0,0.6"`) the turret is taken again at 7.47 s and terminal_07 plays again, no timer starts, spawns 143, 637 and
  638 log "not armed (spawned already)" and spawn 142 says nothing. On m09_b's first, trigger_spawn155 logs the same "not
  armed". The copies are team-1 Shrike Soldiers and Heavies about the turret's zone (the demo's brains run them; no take
  films what they do).
* **A** (take39 at 16 s: back on Tex with the prompt on screen at 17 s) is Turrets 2's end: the prompt is back in the
  release's frame and a second hold takes the turret again, the turret-trigger counting no uses (`BF_TEST_VB=36,3.0` with
  `BF_TEST_USE="1.0,0.6;5.0,0.6"`: left at 3.13 s, taken again at 5.47 s; Tex is opaque before and after, so the faded-body
  carry-over of Turrets 2's "Not here" still has no case).
* **The turret's death takes its console with it.** Each turret's DESTROYED goes through a router (trigger_router627 on
  m09_b's first) to a property trigger (h_021c48c9) that sets the console's reticule-action to 0 (0x20b730): after
  take41's self-destruct the prompt is gone and X does nothing (take41 at 12-13 s); the demo logs "console h_1b2a7b46's
  reticule-action 1 -> 0 (property trigger h_021c48c9)" in the frame of the death and "no use target" after. m09's
  eight have such a trigger (the leads2 §9 pairs); the first of e05's two consoles has one that names no object, and keeps
  its prompt (Turrets 1).
* **Y** is Turrets 5's, by who the body is: Tex self-destructs the turret (140 hit points x 10 = 1400 dealt, + 900 to the
  squad, the cut back in the frame of the press: take40-41's numbers, `BF_TEST_VB=10,3.5`), Hawk reprograms it (the banner,
  2.8 s, left at 5.93 s with the console's prompt back) and a second take-over keeps the team 0 and ends in the plain 0.5 s
  disconnect (`BF_CHARACTER=hawk BF_TEST_USE="1.0,0.6;8.0,0.6" BF_TEST_VB="10,3.0;10,10.0"`).

**Recipes** (`BF_MUTE=1 BF_BACKGROUND=1`, 150 frames; the start height is above the real floor, as Tex drops onto the pad: a
start inside the geometry blocks the console's sight line and the prompt): `BF_MAP=<level> BF_CHARACTER=tex
BF_TEST_GOTO=<x>,<z>,<goal x>,<goal z>,<y> BF_TEST_GO_AT=99 BF_TEST_USE=1.0,0.6 BF_TURRET_LOG=1 BF_TRIGGER_LOG=1
BF_DOOR_LOG=1`, with for m09_b `BF_TRIGGER_FIRE=trigger_letterbox468,11,0.05` and for m09_x
`BF_TRIGGER_FIRE=trigger_letterbox1024,12,0.05` (m09_c needs none). The third and fourth values of `BF_TEST_GOTO` are the
run's goal, 1.7 m on toward the console, which the character faces from the first frame; by default he sets off for it
after 1 s, the second of the press, and `BF_TEST_GO_AT=99` holds the run off, so that Tex stands still where he starts, as
he does in take39. The console is his use target from the first frame at all eight starts ("use target console ... dot
1.00" at t 0.00), and the eight runs with the run held off and those without it give the same take-over: "used" at 1.27 s,
the turret at 1.40 s, the HUD's lines 133 and 146 wide at x 168 and 326.

The letterbox hooks (before #571; since then `BF_TEST_GOTO` and `BF_SCRIPT` keep the letterbox out themselves, and the
`BF_TRIGGER_FIRE` of the recipes above is no longer needed: sent anyway it does nothing, and the frames from the frame after
it equal the new ones'): m09_b and m09_x open on a cutscene (m09_b's `m09_b_startup`, which holds the player's controls off for
9 s, and m09_x's `m09_x_intro`, both 12 s long): `BF_TEST_GOTO` skips it but not the letterbox the level's first update puts
in, which hides the HUD (the prompt and the turret's HUD) until the script's own last event, at 12.0 s (opcode 103), sends
the letterbox its signal, so the recipes send the same one at 0.05 s (the frames of an m09_x run without it are letterboxed,
with no HUD). The starts:

| Console | `BF_TEST_GOTO` |
|---|---|
| m09_b h_1b2a7b46 | `-349.9,207.8,-350.5,209.4,-6.0` |
| m09_b h_ff4eeee5 | `-409.95,289.32,-408.3,288.8,-17.2` |
| m09_b h_09241a6a | `-314.82,-59.6,-314.8,-61.3,33.4` |
| m09_x h_e447bf5f | `94.23,11.8,94.1,13.5,57.12` |
| m09_x h_ed408fc9 | `-102.27,174.4,-102.3,177.1,48.0` |
| m09_x h_ff4eeee5 | `-175.75,100.07,-174.8,101.6,30.21` |
| m09_c h_ed408fc9 | `251.6,272.7,250.5,271.3,59.40` |
| m09_c h_f649de73 | `123.89,372.16,122.3,371.4,46.97` |

**e05's second panel** (h_0a86839d at (73.46, 41.72, -37.70), a special use, reticule-action 6, System Bypass, 5 s
"Moderate"): its router h_fbe52265 (trigger_router404) feeds turret-trigger h_1a873115, the second way to the one turret
h_e6c32f56 (the first is h_e2b59f15's), and it is the first panel's chain (Turrets 2) in every number the demo has. The
recipes start the level with the character at take46's place facing the panel and standing still:
`BF_MAP=e05 BF_TEST_GOTO=73.50,-40.00,73.50,-37.70,40.78 BF_TEST_GO_AT=99 BF_DOOR_LOG=1 BF_TRIGGER_LOG=1 BF_TURRET_LOG=1`.
* **Hawk** (`BF_CHARACTER=hawk BF_TEST_USE=2.0,0.6`, 300 frames): "Hold [X] to bypass (Moderate)." from the first frame, the
  walk to the use point (1.82 m), the ring and "Hold [X] to cancel bypass." from 4.4 s, the take-over at **7.53 s after the
  press** (9.53 s: the USE_OBJECT at 9.47 s; take46's game clock has 7.47 s from the X to the take-over), and the turret's
  view the first panel's own (eye (43.830, 52.760, -59.471) against the take's (43.821, 52.761, -59.496)) with
  "[A] to disconnect, [Y] to reprogram".
* **The DNA message**: the canister h_f4e255cd at (74.64, 40.76, -38.84) lies 1.3 m from the panel's use point, so Hawk's
  walk to it takes the canister (the walk-over pickup, reach 1.34 m, [pickups/dna-canisters.md](../pickups/dna-canisters.md))
  at 2.4 s, and "Militia DNA unlocked!" shows for its 4 s, **2.5 to 6.4 s** in the demo and 2.5 to 6.5 s in take46 (xemu's
  take46 summary in notes.md says "3.5-6.5 s", which misread the frames: the line is up from the third sample, 2.5 s, as
  spec481 §3.2 has it, 2.600). Any squad member's walk takes it:
  Tex, ordering Hawk, gets it the same way.
* **The sparks** (`breakup_console`, the effect h_e8142f0d from four spawn-triggers, h_ef11a154, h_16657aa5, h_046b1b89 and
  h_e908bebc, with the timers 0.5, 0.25 and 0.5 s between them) are fed by the panel's **DESTROYED**, not by the use
  (this corrects spec481 §0, §3.1 and §9.9): the panel is a breakable of its own (game-object type h_1fbc3761, 200 hit
  points, ballistic x 1: four 50-point hits break it), and its DESTROYED reaches the radar trigger h_10aefcf7, the two
  calculators 126 and 408, the spark chain and the property trigger h_0e9d32b3. So take46, where the panel isn't hurt, shows
  no sparks, and the demo matches. With the panel shot (`BF_CHARACTER=hawk BF_TEST_HIT=1.0,1.2,1.4,1.6
  BF_TEST_HIT_NEAR=73.46,-37.70`) it breaks at 1.60 s into debris, the sparks start at the same frame and then at +0.47,
  +0.67 and +1.13 s (violet arcs about the panel: frames 26 to 40), and its prompt goes. Not filmed: by the data.
* **Why the old session saw Tex get no prompt there** (shotlist2 S9, the ticket's open question): by the data nothing hides
  it while the turret lives. A Tex at the panel gets "Hold [X] to order Hawk to bypass (Moderate)." as long as a living
  squad member has the skill (FUN_000aa600 case 6, FUN_00121f40: no distance or path enters), and holding it orders Hawk
  (`GOAL_SPECIAL`, the walk to the use point and the same countdown: "Order(1)" at 1.27 s for a press at 1.0 s; run without
  `BF_CHARACTER`). The observation (`rest_pose.md` §5.3, stage 27: no prompt and no ring) is after the turret's death: its
  DESTROYED reaches h_0e9d32b3 through trigger_router410, which takes the panel's reticule-action to 0 (the demo logs
  "console h_0a86839d's reticule-action 6 -> 0" and "no use target" in the frame of the death: `BF_CHARACTER=hawk
  BF_TEST_HIT=2.0,2.2 BF_TEST_HIT_NEAR=42.21,-58.90`). Tex at the second panel with the turret alive isn't filmed: the
  answer is the data's and the demo's.

**Differences from the takes, and what stays open:**
* The turret's `fovz` 70 -> 60 "in 0.35 s" (spec481 §2.3) is no visible ease: the picture from the frame after take46's cut
  (10.03 s) keeps its scale (the top of the 4:3 picture differs from the first turret frame by 0.4 to 1.9 levels over the
  next second, the sky's drift, against 66.5 at the cut). The demo's view is 60 degrees across from its first frame; the
  field is the controller's own value, 70 until its first update, and the watch's rows caught it in between.
* The spec's "+3.019 down" pitch limit isn't one: the stick was let go there (leads2 §18.1; the limits are 40 degrees each way).
* spec481 §2.1 gives h_1a07fd2a -> h_fd718cd0 as the death chain of m09_b's first console; by the data that chain is the
  **third** console's (turret h_19d7e8fa: the router h_1a07fd2a hears it, and the property trigger h_fd718cd0 takes console
  h_09241a6a's reticule-action away). The first console's is h_e56a3933 (m09_b's trigger_router627) -> h_021c48c9, the second's
  h_fe636889 -> h_19151973 (leads2 §9's list of them runs third, second, first).
* In e05's small room the take's follow camera is nearer Hawk than the demo's (his back fills the frame in take46); not this
  ticket's.
* The weapon-name pop-ups (L-Shot-50, Confed LZR-10) and the level's title card ("Terrorist Ghetto", from 4.3 s) over the demo's
  first seconds on e05 are the level's start; take46's snapshot was saved after it, and its one pop-up comes at 3.75 s.
* **The pickup line sits 37 to 38 units higher in the demo** than in take46: the first line's ink top is at 346.7 units
  (`FEED_TOP` is 341.5, the record text's top that puts the ink there, fit to take12 only) against 384.7 in take46, 384.0 in the
  PO's e34 reference video ("DNA + Weapon Pickups", Hawk) and 346.7 and 348.7 in take12 (Tex) and #43's take03 (Brutus).
  Whether the character, the level or a setting sets it isn't known (the reticle's point, FUN_000ab390, is 0.4 of the height
  in all of them and isn't the lines' anchor; 0xad950, which places something at that point, is the throw meter): the
  widget's own place is layout data not found (code map: FUN_000ad690 / 0xad860). Not changed here.
* Not shown: the sounds (the runs were muted; the console's sound plays terminal_04 for 1.28 s, m09_x's first terminal_07
  for as long as a player is within 30 m), the screen shake of the Shrike scripts (opcode 114, #232), and what the spawned
  soldiers do in the game.
* A live fight on m09_b (the first recipe with `BF_TEST_RT=3.0,1.0,10.0`, 300 frames): the turret goes to the squad's team at its
  first shot (3.00 s) and a Shrike Soldier kills it at 13.27 s: its HUD fades, h_021c48c9 takes the console's reticule-action
  away and the session ends at 13.33 s ("left after 11.93 s: the turret is gone", Turrets 2's third end). The game's soldiers'
  real behaviour towards a manned turret is unfilmed.

**Checks** (the slot-2 build against main's d50245f, `tools/capture_diff.py frames|state`): the tutorial
(`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 150 frames), sdm_e34 (`BF_TEST_FIRE=1`, 150), e34
(`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 120), e05's start (`BF_TEST_FIRE=1`, 150) and m09_b's first
console with an A (`BF_TEST_GOTO=-349.9,207.8,-350.5,209.4,-6.0 BF_TEST_USE=1.0,0.6 BF_TEST_VB=36,3.0
BF_TRIGGER_FIRE=trigger_letterbox468,11,0.05`, 150): **0 frames differ** in each, the state lines only by entity ids (this
build changes comments, a test and docs). `cargo test`: 895 binary tests and 144 library tests (1 ignored), the console
chain's among them. After the review the test was changed (the property trigger now hears the console) and `cargo test` run
again in main's target directory: the same 895 and 144. The eight recipes above with `BF_TEST_GO_AT=99` and the two second
uses were run on main's d50245f exe (this branch's behaviour is the same: it changes comments, a test and docs).

### Turrets 10: the map editor places turrets (#538)

**No new game code.** A turret the object tool puts down is made a turret as `find_turrets` makes a level's
(Turrets 1), so every function Turrets 1-9 cite is the one it runs on: the constructor FUN_00229720's state, the
update 0x22a1f0, the message handler 0x22a450, the controller's FUN_0022a7c0 and 0x22acf0, the use tracker's
FUN_000bf2f0. What the editor adds is the object menu's group, the loading of the types, and a take-over that has no
console to go through. Files: `play_placed_turrets.rs` (new: the turret made in the frame of the click),
`play_testtools.rs` (the group, the team choice, `BF_TEST_PLACE`'s team), `play_scenery.rs` (`Scenery::add_turret`),
`arena.rs` (`Arena::place_turret`, `remains_of`), `play_usables.rs` (`Usable::of_turret`), `play_turret_control.rs`
(the take-over from the usable, `placed:<n>`), `play_turret_ai.rs` and `play_reticle.rs` (the two flat-floor gates
below), `play_turrets.rs` (`Turrets::ensure_rig`, `reset_for`) and `bf/type_assets.rs` (the types' loading).

**The group** (the object menu, O, and the editor's Objects tool; [../editor.md](../editor.md), "Turrets"): "turrets",
after the breakable scenery, four entries (and, since #614, a fifth, "Human turret on its stand", with the stand's own
in the "scenery" group: "The stand" below), one for each turret type the levels define (the table in Turrets 1). The
types' own names aren't recovered; the demo's labels name the model, then the level that defines the type first and
its hit points where they set it apart (a label has no `,` or `;`: the hooks split on them):

| Label | Type | Model | Hit points | Collision / wreck (triangles) |
|---|---|---|---|---|
| Human turret (e05) | h_13e090b2 (e05, e16, m08_b) | h_ee8ee849 | 50 | 188 / 72 |
| Human turret (m03_b - 9999 hp) | h_fb6e2a46 (m03_b) | h_ee8ee849 | 9999 | 188 / 72 |
| Shrike turret (m09) | h_e2bbcbc5 (m09_x, m09_b, m09_c) | h_0d80116a | 140 | 406 / 276 |
| Shrike turret (m14) | h_f35e1e0e (m14_a-d) | h_0d80116a | 130 | 406 / 276 |

The types come from the levels' archives, not from the loaded level: the test map's `load_types` (`all`, the default;
`terrorists` and an archive list too, not `none`) loads each archive's turret types beside its character types
(`Game::load_assets`, `add_turret_assets`: the type and its debris closure, the models' meshes, the weapons with `ammo-count
-1` as `find_turrets` has them, effects and decals, collision, materials and the sound bank; the archives are the ones
the character types already unpacked, so a turret type costs a parse, not a read). On a level that defines a type the
level's own is kept (first wins). The thumbnails are the models' (`object_model`, the group's key the type), the see-through
copy follows the crosshair as any object's, turned by the wheel or the Turn buttons, and it hangs where it is put as
breakable scenery does (a level's turret is fixed where it was placed: m14_a's hangs from a doorway's head).

**What a placed turret is.** The tool spawns the model (the type's mesh-name, its parts through their joints, each part
marked `ModelPart` as a level's are) and marks it `LateTurret { kind, team }`; `late_turrets` (`TurretUpdate`, after
`find_turrets`) then makes it in that same frame (the tool runs in `Update`, the turrets' schedule after it); the first
turret on the flat floor waits one frame for the empty list of usables (`Usables::empty`), and a level's start for its
scenery list (`Scenery::is_ready`):
* **A turret**: `Turret` (its name, the hash of `placed:<n>` for the n-th put on the map; an object number past the
  level's objects, 0 on the flat floor, so nothing that reads the level's objects by number takes it for one; its
  breakable number), `TurretHinges` at rest, `TurretAim`, `TurretWeapon::new` and `TurretAi::new`, and its rig
  (`Turrets::ensure_rig`). The contact list (#540), the lock, the AI's targets, the slew, the pose, the gunner, the HUD
  and Y read it by those components, and nothing in them is special to a placed turret.
* **Its damage** (`Scenery::add_turret`): the type's hit points, damage factors and debris (made ready), breaking at
  once as a turret does (`Breakable::at_once`), its death paid by `pay_rewards` / `die` (the kill reward only in a
  campaign mission, `object_award`: the flat floor pays nothing). No trigger hears its DESTROYED: play_triggers.rs
  lists the objects it watches once, at a level's start, from the level's own (`watched`), and nothing listens to a
  placed turret anyway.
* **Its collision** (`Arena::place_turret`): the model's physics surfaces (the arena's `physics_tris`) belonging to its
  breakable number and its object number, and its wreck's (the game objects of the type's debris list, `remains_of`:
  h_fe4ae5f9 on the human turret), one body each, which block only once it has broken. Shots, bolts, missiles and blasts
  meet it as they meet a level's; the AI's sight rays pass its own collision; the crosshair is on it; the squad can't
  walk through it. The flat floor's arena is the plane alone, so two flat-floor paths needed a gate: the turrets' `sight`
  asks the arena for objects when it has some (`Arena::has_objects`, a flag set as a turret is added, not a scan of the
  triangles: it is asked every frame), and the crosshair's `under_ray` meets a placed object by its number as it does a
  level's.
* **Its take-over**: a level's turret is taken from a console beside it (a USE_OBJECT through a turret-trigger,
  #481); a placed one has none, so it is its own usable (`Usable::of_turret`): the prompt "Hold [X] to activate
  Turret." (its display name: the type's attribute h_1dd3a49d, which says "Turret" on all four types) with the ring on its pivot, the use point 1.0 m over its root
  (`PIVOT_UP`: the point its own view's pivot is at, 0x22a610), held 0.3 s (`HOLD`) within 2.5 m across and 1.7 m up
  with the character looking at it (the tracker's aim test, FUN_000bf2f0), from any side (no facing record) while it is
  neither dead nor gone, and the line to it is a console's (`ray_hit`: the level's collision, its blockers among it,
  and the flat floor's pillars) with the turret's own collision passed, since the use point is inside it
  (`Arena::ray_past_object`, by its object number), ending 1 cm short of the character's position
  (`TURRET_LINE_SLACK`), a margin the demo chose that a standing character doesn't need: the position is its pelvis,
  1.05 m over the floor it stands on (`GROUND`; the game's is the hips, FUN_000bf2f0), so the line ends about a metre
  above the ground and never meets it. The margin keeps a line off the ground where its end is on it, which no
  character's position is (a unit test sweeps 20,000 turret and character places with the position put there:
  1,449 lines, 7 in 100, met the flat floor's ground by f32 rounding without the margin, none with it; put at the
  pelvis none is stopped either way). The completed
  hold asks `control` for the take-over of that turret by its name, as a turret-trigger's OPERATE does (`take`: the
  same refusals and the same session). A leaves (0x22acf0) and Y reprograms or self-destructs (#479). The flat floor has
  no list of usables: the first turret makes an empty one (`Usables::empty`).
* **`Placements`** (the editor's list, play_editor.rs): an entry `Thing::Object { label, kind: Turret(type), team }`
  at where it was put, its root marked `PlacedId`; `track` marks it `Dead`/`Gone` when it breaks ("placement 1 object
  Human turret (e05) (Turret(333484210), team 1) at [0.00, -1.05, -9.00] turned 180 deg: Gone"). The map editor's
  selection (#187, #623) moves, turns, copies and deletes it with its stand, and a level's turret with the stand the
  level put under it ("The editor's selection", below); a map file saves it with the map and loads it again (#188:
  its type, team, place and turn; a turret on its stand as one, `turret_on_stand`; [editor.md](../editor.md), "Saving
  and loading a map").

**The team.** A level's 49 turrets are all team 1, the enemies'. The tool's choice is the next turret's team: **hostile**
(`ENEMY_TEAM`, 1: at first, as the level placements) or **the squad's own side** (0), set by J while a turret is picked
(the NPC tool's J then leaves the NPC under the crosshair alone), by the panel's fifth button "Team: enemy (J)", or by
`BF_TEST_PLACE`'s seventh value. It matters because #480's AI scans for the nearest hostile within 98 m: a hostile
placed turret fires at the squad (and #540's squad fights it as a contact of kind 5), a friendly one at the squad's
enemies. Taken over, the kept team is the placed one's, as a level's.

**Test hooks.**
* `BF_TEST_PLACE=<s>,<object>,<x>,<z>[,<yaw>[,<height>[,<team>]]]` (play_testtools.rs): the turret by its label (any
  case, else the first label containing the text: `human`, `shrike`, `m09`...), `team` `friend`, `enemy`, `neutral` or 0-9
  (BF_TEST_NPC's words); the team holds for the turrets put down from then on. `BF_TEST_PLACER` + `BF_TEST_PLACE=<s>` is
  the menu's click at the pointer.
* `BF_TEST_TURRET_TAKE=<s>,placed:<n>` (play_turret_control.rs): the player takes the n-th turret placed on the map over
  at that time (the name its log prints, `h_06aaf5b1` for the first); the count starts at 0 with each play of a map, the
  same map again included (leaving the map forgets it: `forget_turrets`, `OnExit(AppState::Playing)`).
  `BF_TEST_USE=<s>,<hold>` holds X.
* `BF_TURRET_LOG=1` or `BF_TOOLS_LOG=1` print each turret made: "t 0.47: placed turret h_06aaf5b1 (placed:0): type
  h_13e090b2, model h_ee8ee849, at [0.00, -1.05, -6.00], team 0, 50 hp, object 0, breakable 0, collision 188 triangles,
  wreck 72 in 1 bodies" (`BF_DOOR_LOG=1` the usable: "usable h_06aaf5b1 ("Turret"): a placed turret, use point at
  [0.0, -0.0, -30.0]"). `BF_SCENERY_LOG`, `BF_TRIGGER_LOG` and `BF_CASH_LOG` show the rest, as for a level's.

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, the slot-2 build, frames looked at). The flat floor
(`--test`, `--edit`) unless a map is named:
* **The group**: `BF_EDITOR_TOOL=0.3,objects BF_EDITOR_SEARCH=0.5,turret BF_EDITOR_GRID=0.9,on
  BF_EDITOR_THUMBS=1.2,<dir>`: "4 of 227 rows match" (223 before: nothing else changed), the "turrets" category, four
  pictures rendered, none missing (two human turrets, two Shrike turrets). With a row picked (`BF_EDITOR_ROW=0.9,2`) the
  panel shows the fifth button "Team: enemy (J)" and "team: enemy (hostile to the squad: it fires at it)"; `BF_TEST_KEYS="2.0,j"`
  makes both "friend"; `BF_EDITOR_OPTION=3.5,4` presses the button; the click (`BF_TEST_PLACE=3.0`) logs "placed Shrike
  turret (m09) ... friend team (0)".
* **All four types** (`BF_TEST_FREECAM=0.3,0,4.5,16,0,-12 BF_TEST_PLACE="0.5,Human turret (e05),-6,4,0,0,enemy;0.5,Human
  turret (m03_b - 9999 hp),-2,4,0,0,enemy;0.5,Shrike turret (m09),2,4,0,0,friend;0.5,Shrike turret (m14),6,4,0,0,friend"`):
  the log has each with its type, model, hit points (50, 9999, 140, 130), collision (188, 188, 406, 406) and wreck (72,
  72, 276, 276); the frame shows the four on the floor, bases seated, barrels along the rest direction (+z at yaw 0).
* **Against the same type in its level**: on e05 (`BF_MAP=e05 --edit`, the second turret hung at the level's turret's
  height beside it, `BF_TEST_PLACE="0.5,Human turret (e05),43.536,-55.127,-70.6,2.98,enemy"`, the level's `ayaw -70.600`
  being the placed one's too) and on m09_b (`BF_MAP=m09_b`, the Shrike turret h_19d7e8fa and one placed 6 m beside it):
  from the same pose relative to each turret (`BF_TEST_FREECAM`, the camera 6 m in front and 2.5 m to the side) the
  dome, barrels and base are the same drawing; the human turret's mean colours over the dome, barrels and base differ by 2 to 8 % of the pixel value
  (dome rgb 29.3 31.6 32.7 against 27.4 29.8 31.1; left barrel 24.5 29.7 34.0 against 24.4 30.0 34.3; right barrel 18.2 22.7 26.2
  against 19.0 23.6 27.2): the editor lights its objects with a `StandardMaterial`, a level's turret with the level's
  material, which is the difference.
* **Taken over** (`BF_TEST_PLACE="0.3,Human turret (e05),0,-6,0,0,friend" BF_TEST_GOTO=0,-4.5,0,-4.5 BF_TEST_USE=1.0,0.6
  BF_TEST_RT=3.0,1.0,2.0 BF_TEST_VB=36,6.0`): "Hold [X] to activate Turret." in the frames from 0.4 s; the hold from 1.0 s;
  the take-over at 1.33 s (view eye [0.000, 0.950, -7.720], pivot [0.000, -0.050, -6.000], boom 1.990, 60 degrees: Turrets
  2's) with the HUD (3 rings, "to disconnect" / "to self-destruct" for Tex); shots from 3.00 s at 12 a second from the two
  muzzles ([-0.41, -0.08, -4.15] and [0.41, ...]: the type's muzzle hardpoints, +-0.409, 0.965, 1.846, over the origin);
  A at 6.0 s: "left after 4.80 s: A", the AI back (`tfl 07`). The Shrike turret the same way (`Shrike turret (m09)` at
  (0, -30) turned 180, the player 1.8 m behind it: the HUD is one ring, "left after 5.80 s: A", the prompt back after). The 9999 hp human type, taken by the hook (below) the same way: the view cut
  at 2.00 s, shots from 3.00 s at 12 a second (86 in the run), its instant ray's beam and the muzzle smoke in the frames (Turrets 7),
  A at 4.0 s ("left after 2.13 s: A").
  The usable needs the character to look at the turret (a turret at his side isn't offered) and a weapon lying nearer
  takes the prompt. `BF_TEST_TURRET_TAKE=2.0,placed:0` takes it at 2.00 s; Y with Tex self-destructs it ("500.0 dealt",
  10 x 50) and with Hawk (`BF_CHARACTER=hawk`) reprograms the hostile one ("the kept team 1 -> 0", the banner, the session
  ends after 2.8 s). On e05 (`BF_MAP=e05 --test BF_TURRET_AI=0`, the player on the roof at 43.96, -59.89) the placed turret
  has its usable beside the level's console and is taken at 2.33 s.
* **A hostile one against the squad** (`BF_TEST_PLACE="0.3,Human turret (e05),0,-14,180,0,enemy"`, `BF_TEST_GOTO=0,0,0,0`):
  it takes Tex as its target at 4.47 s (14.1 m), slews the 180 degrees at 45 a second, fires from 8.60 s at 4 a second,
  and Tex goes from 115 to 18.4 hp over the run's 33 hits (1.9 to 3.7 each). With `BF_TEST_FULL_SQUAD=1`: Brutus, Flint and Hawk take it as
  a contact (kind 5) at 3.00 to 3.20 s, GOAL_ATTACK_GUARD, and Flint kills it at 6.20 s ("destroyed by flint"); at 6.27 s it
  spawns h_fd65ed4e, the wreck h_fe4ae5f9 and the blast h_fbb764a6, the placement is "Gone" at 6.33 s; the frames show the
  fireball, the smoke and the tilted wreck on its base. Edit -> play -> edit (`--edit BF_TEST_PLAY=3 BF_TEST_EDIT=9`):
  the hostile turret takes Hawk as its target at 6.67 s (8.7 m) and fires from 6.73 s, and it is still there, as a placement and in the world, when the squad is taken out at 9.13 s.
* **Collision**: Tex running at a placed turret (`BF_TEST_GOTO=0,-24,0,-34`) stops against its base and stays there.
* **On a level that has none** (`BF_TEST_LEVEL=0.5,sdm_e34 BF_TEST_ON_MAP=2`): the first turret put down on sdm_e34 is
  `placed:0`, object 1109 (the level's 1109 objects), breakable 221 (its 221 breakables), and the numbering starts again
  with each map (and, after the review's round 2, with the same map played again: a unit test).
* **Regressions** against main's 7806133 exe (`tools/capture_diff.py`, `BF_STATE_LOG=1`): the tutorial
  (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 150 frames), sdm_e34 (`BF_TEST_FIRE=1`, 150), e34 (`BF_TEST_GOTO=-53.56,30.81,
  -50.69,36.29 BF_TEST_FIRE=1`, 120), e05's start (`BF_TEST_FIRE=1`, 150: its turret is there) and an editor scene
  without turrets (the "Edit, play, edit" run of [../editor.md](../editor.md) with a missile rack in place of the scenery piece, 150):
  **0 frames differ** in each, the state only by entity ids. With the scenery piece (an archive read on a worker thread,
  which finishes a few frames apart from run to run) 8 to 12 frames differ, and they do between two runs of main's exe too.
  The test map's start (`--edit`, 20 frames): the same 27 weapons and 44 pickups, 223 -> 227 objects to place, the same
  entities, meshes, images and materials; "character types (all)" 1.3 s on both, and 2.5-3.6 s against 3.1-4.0 s with the
  machine busy, 1205-1279 MB against 1208-1242 MB of process memory: no cost to measure. `cargo test`: 145 library tests (1
  ignored: main's 144 and the arena's) and 900 binary tests (main's 895 and five).
* **Review round 2** (unit tests only, no run: the product owner was at the PC; the slot-1 build, `cargo build --bins` with
  no warnings): the same map played again numbers its turrets from `placed:0` (`forget_turrets` on leaving the map; the
  test `the_turret_numbers_start_again_with_the_same_map` leaves `AppState::Playing` with two counted); the use line of a
  placed turret passes its own collision and keeps the blockers (`a_use_check_passes_the_placed_turret_and_stops_at_a_blocker`)
  and ends 1 cm short of the character's position, a margin the demo chose (`a_placed_turrets_use_line_keeps_clear_of_the_flat_floor`:
  20,000 turret and character places, none of the lines to a standing character's pelvis stopped by the floor, with the margin
  or without; and none of the lines to the ground itself stopped with it, 1,449 without); `Arena::has_objects` is a flag (the
  extended `a_placed_turret_stands_as_a_levels_does`). `cargo test`: 146 library tests (1 ignored) and 902 binary tests.
* **Review round 3** (comments, docs and that one test only; no change in behaviour, so a run of the round-2 build stands): the
  round-2 notes gave a wrong reason for the 1 cm margin on the use line, that the character's position is where the feet
  stand, on the floor. It is the pelvis, 1.05 m over the floor (`GROUND`: the position is the feet's height less `GROUND`; the
  game's is the hips, FUN_000bf2f0), so the line to a standing character ends a metre above the ground and never meets it,
  and the prompt was never missing from this. The 7 in 100 came from the test putting the position on the ground, where no
  character is. The margin stays as a harmless choice of the demo's, and the test sweeps both positions (run with the margin
  set to 0 for the check: the pelvis's count stayed 0, the ground's was 1,449 again). `cargo test` as above.

**The stand** (#614; no new game code). e05, e16, m03_b and m08_b place each human turret (h_13e090b2, m03_b's h_fb6e2a46)
on a static `game-object` of type h_1b0b40ec (mesh h_1b0b40ec, 3.8 m, object-type 2, 40 hit points, EXPLOSION x10, no
debris), **at the turret-object's exact transform**: eight pairs (e05 1, e16 1, m03_b 2, m08_b 4, counted in the levels'
files). The positions are identical; the yaws are the same on e05 and all four of m08_b's, and the base is unturned where the
turret is turned on e16 and m03_b's two (the placed pair uses one yaw for both: the demo's). e05's is the game-object named h_06bc85b3 (the "runtime object 7f1df200" of #145's notes)
beside the turret-object h_e6c32f56, at (42.20804, 50.76033, -58.8993). The Shrike turrets (m09, m14) have none. The
model hangs below its origin, so the turret sits on top of the tower. The editor's "Turret stand (the levels' base)" (the
"scenery" group) and "Human turret on its stand" (the "turrets" group, the demo's own convenience: the game places the
two as separate objects) put them down ([../editor.md](../editor.md), "Turrets"). Files: `play_placed_turrets.rs`
(`LateStand`, `late_stands`, `StandUnder`), `play_testtools.rs` (`Kind::Stand`, `Kind::OnStand`, the entries, `place`),
`bf/turret.rs` (`HUMAN_TURRET_STAND`), `bf/type_assets.rs` (the stand's type loaded with the turret types),
`play_turrets.rs` (`Turrets::stands`, `stand_objects`), `play_usables.rs` and `arena.rs` (the use line passes two
objects: `ray_past_objects`). Nothing is traced for a stand: it is a game object with hit points, which the scenery
already treats (FUN_00157260, FUN_002232d0: [../scenery.md](../scenery.md)).
* **A stand** is a breakable object of the scenery's list (`Scenery::add_turret`, which takes any `Game::shootable` type),
  its collision the arena's under its own object number past the level's (and the turrets', counted together:
  `object_of(objects, placed + stands)`), without a wreck: shots and blasts hurt it; at 0 it dies and stays, as the level's.
* **The pair** is a turret as above and a stand at the same transform, the stand's foot on the ground (the pair's lift is
  the model's lowest point: 3.0 m) and the turret above it; one `Placements` entry. The turret's usable is at the **stand's
  foot** (`LateTurret::stand_drop`: 1 m over the ground there), because the pivot is 4 m up and the use reach is 1.7 m: a
  character beside the tower can hold X, and the use line, which starts inside the stand's collision, passes both the
  turret's and the stand's (`TurretUse::stand`, `late_turrets` reads `Turrets::stand_objects`, which `late_stands` fills
  from `StandUnder`; the stands are made first). The turret's own view, aim and muzzles are at its real root.
* **Verified** (the slot-1 build, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, frames looked at):
  * **Taken over** (`BF_MAP=flat --test BF_TEST_PLACE="0.3,Human turret on its stand,0,-6,0,0,friend" BF_TEST_GOTO=0,-4,0,-4
    BF_TEST_USE=1.0,0.6 BF_TEST_RT=3.0,1.0,2.0 BF_TEST_VB=36,6.0 BF_DOOR_LOG=1 BF_TURRET_LOG=1`): "usable h_06aaf5b1
    ("Turret"): a placed turret, use point at [0.0, -0.0, -6.0]", the target at 0.47 s (dot 1.00), "Hold [X] to activate
    Turret." in the frames, the hold at 1.27 s, the take-over at 1.33 s (view eye [0.000, 3.951, -7.720], pivot [0.000, 2.951,
    -6.000], boom 1.990: Turrets 2's, 3 m up), the HUD's rings and "to disconnect / to self-destruct", shots from 3.00 s at
    12 a second from the muzzles at y 2.92 ([-0.41, 2.92, -4.15] and [0.41, ...]: 3 m over the unlifted run's), A at 6.0 s,
    the prompt back after. At z -3.2 (2.8 m from the use point) the prompt isn't offered: the reach is 2.5 m;
  * **Its death kills the base** (`BF_TEST_PLACE="0.3,Human turret on its stand,0,-22,0,0,friend" BF_TEST_GOTO=0,-14,0,-14
    BF_TEST_HIT=2.0,2.2 BF_TEST_HIT_NEAR=0,-22 BF_SCENERY_LOG=1`, 90 frames): the turret 50, 25, 0 hit points at 2.20 s,
    spawns h_fd65ed4e, the wreck h_fe4ae5f9 and the blast h_fbb764a6 at 2.27 s and is gone; at 2.33 s "breakable 0
    (h_f6dcd7b4) takes 2.67 x 10 (type 10) -> 13.33 hp", at 2.40 s "takes 5.33 x 10 -> 0.00 hp", "killed", "dies (no debris
    list): it stays"; the blast's area ends at 2.80 s. The frames show the fireball over the tower, then the wreck on its
    top and the tower standing. The turret's EXPLOSION x10 of the blast's 80 over 0.5 s: the base's 40 hit points go in
    two ticks;
  * **Hostile, against the squad** (`BF_TEST_PLACE="0.3,Human turret on its stand,0,-14,180,0,enemy" BF_TEST_GOTO=0,0,0,0
    BF_TEST_FULL_SQUAD=1`, 240 frames): the turret takes Brutus as its target at 4.47 s (8.3 m), its ray to Hawk "blocked
    2.84 m along by object 0" (the stand, which stops a sight ray as the level's base does); Hawk destroys it at 10.53 s
    and its blast kills the stand at 10.73 s, "killed by hawk" (the effect's owner chain, #492);
  * **The stand alone** (`BF_TEST_PLACE="0.3,Turret stand,0,-10,0" BF_TEST_GOTO=0,-3,0,-3 BF_TEST_FIRE=1.0
    BF_SCENERY_LOG=1`): Tex's rifle takes it 4.94, 5.54, ... down to 0 in 8 hits, dead at 4.20 s, "it stays";
  * **Beside e05's own** (the editor's page): the same tower and turret, 0 frames of difference elsewhere (below);
  * **Regressions** against a build of the same source before the change (b6784f7): 0 frames differ in the editor scene
    with scenery (60), e05's start (75, `BF_TEST_FIRE=1`), sdm_e34's (75) and a hostile plain "Human turret (e05)" against
    the full squad (150). `cargo test`: 147 library tests (1 ignored) and 910 binary tests.
* **Open**: the pair is e05's turret type only (h_13e090b2, 50 hit points; m03_b's 9999 hp type on a stand isn't an entry);
  the stand alone in the Scenery tool (P) is still inert (its collision, no hit points): only the Objects tool's stand has
  them; the placement's `Gone` when the turret breaks is the turret's, as the stand stays; the sounds weren't heard.

**The editor's selection** (#623; no new game code: the turrets' own updates read the root's place every frame, so the
functions of Turrets 1-9 run on a moved turret as they are). The map editor's selection ([editor.md](../editor.md), "The
selection", "Turrets") moves, turns and deletes a turret with its stand as one, placed or the level's
(`play_editor_select.rs`):
* **What goes with a move**: the root's `Transform`, which the aim, the muzzles, the view's pivot, the crosshair's aim
  capsule (`Turrets::targets`), the AI's rays and the contacts' list read each frame; the collision, the turret's and
  the stand's (a placed root's `InArena` number, #622; a level object's placement number, `Things::move_level`; both
  through `Arena::movable` and `Arena::move_object`); the breakable records (`Scenery::moved`: shots, blasts and
  `BF_TEST_HIT_NEAR` find them at the new place, and the death's fireball, debris, blast and wreck are made there); a
  placed turret's usable (`Usables::turret_moved`: its use point, its ring, its reach). A level's stand is the
  `HUMAN_TURRET_STAND` at the turret-object's position (`Things::level_stand`); it's moved by the turret's move relative
  to its placement (the turret's new pose times its placement's inverse times the stand's), so the unturned stands of
  e16 and m03_b stay unturned under their turned turrets. The floor it keeps its height over is the one under the
  stand's foot, with neither one's faces (`Things::own`, `Arena::floor_below_except` with both numbers).
* **What a deletion does**: a placed pair's collision out of the arena (`Arena::take_out`), its records off the
  scenery's list and gone (`Scenery::take_off`, `Arena::set_gone`, as a destroyer-trigger does: a gone turret isn't
  locked on, shot or taken over, `turret_control::gone`), its usable off the list (`Usables::remove_turret`) and its
  roots despawned; the undo has the object tool make it anew (`placed:<n>` with the next n). A level's pair is put
  1000 m under and hidden as any level object, and the turret isn't alive while it's away (`Turret::alive`: the AI, the
  slew, the crosshair, the contacts' list and the console's take-over pass a turret that isn't alive, as they pass a
  dead one, and `pay_rewards` pays nothing for it); the undo brings it back alive, unless its hit points had run out.
* **Its take-over**: a placed turret's at its moved use point; a level's at its console, wherever the console is: the
  selection moves a console with its use point on its own (#624, [editor.md](../editor.md) "What goes with a level
  object": m09_b's h_1b2a7b46 moved 3 m, or turned about, takes Tex into h_0bd989d6 from its new use point). The level
  runs took the moved turrets over with `BF_TEST_TURRET_TAKE` (the turret-trigger's own call, by the turret's name),
  not through a console.
* **Verified** ([editor.md](../editor.md), "Turrets in the selection"): a placed turret moved 30 m fires at Tex from its
  new place; a friendly one moved and turned is taken over at its new use point, looking the new way; one moved and hit
  there dies there; a pair moved holds Tex off where a pair put there by the tool does, to the hundredth, and lets him
  through where it was; deleted it's gone, and undone it's back. e05's turret moved on its roof takes Tex as its target
  and fires from its new place, and dies there with its stand; m09_b's moved down its dome is taken over (after the
  level's 12 s opening, whose camera has the screen until then) with the view from its new place, and dies there;
  deleted and undone, e05's fights again.

**Guesses and what stays open:**
* The four labels are the demo's. The take-over's timing is the usable's: a press at 1.0 s completes the 0.3 s hold in the
  frame logged at 1.27 s (`activate`, in `Update`, before the clock steps) and the turret schedule takes the turret over in
  that same frame (`control`, logged at 1.33 s, after the step); a console's chain through its router is 0.40 s (Turrets 9): a
  placed turret has no console, so there is nothing filmed to match.
* The usable's reach, height, aim and hold are the use tracker's for a console; that a turret in the game could be taken
  without a console is not claimed: it is the demo's own way to take a turret the level has no console for. Its line
  to the character is the console's (`ray_hit`) with its own collision passed and ending 1 cm short (a margin the demo
  chose, above); round 2 changed it from the turrets' sight ray (which leaves out the level's blockers) and was checked by
  unit tests, not in the game.
* A level turret's kill reward is paid in a campaign mission only (`object_award`): the editor's flat floor and the
  test session pay nothing, so a placed turret's reward wasn't seen; on e05 in a campaign run it goes through the same call.
* Not done (then): its save and load, which #188's map file does since. The sounds weren't heard (the runs
  were muted).

### Turrets 11: the weapon's fire sound (#566)

Code: `play_weapon_voice.rs` (the notes there are the full reading), `play_turret_gun.rs` (`fire_voice`, from `fire_frames`),
`play.rs` (`play_sounds`: the cut, the voice kept, the log). Sources: 0x22de10's second half (0x22df0a-0x22e03d, which
the fire loop FUN_0022f2a0 calls once a round at 0x22f437), FUN_0022dcc0, FUN_00076310, FUN_0022b6d0 (the code map's
weapons-and-projectiles.md and sound.md rows).

* **What the game does.** A weapon whose type's sound list (the weapon type's `h_e33f08b8`, `WeaponDef::fire_sounds`) isn't
  empty (+0x224 bit 0x20) plays one entry of it, picked at random (FUN_00076310: the game's one LCG, a draw modulo the
  count), each round: the voice the weapon kept from the shot before (+0x364) is stopped first, so **a weapon has one fire
  voice**. The voice is made from the sound libraries (none when no library has the id), placed at the weapon (the turret
  object is the weapon: its own place) or, when FUN_0022dcc0 says the weapon is a local player's (a player running it), in the
  block's other place (+0x10, played 2D as the controlled character's own footsteps are), and played with the library's
  volume and no pitch (the -0.0833-octave constant is set only for a holder's current weapon). Fades of 0 and 0.35 are
  set on it.
* **The data.** h_e2bbcbc5 (m09_b, m09_c, m09_x) and h_f35e1e0e (m14_a-d): h_eb630ca1, h_f06a5d1b, h_f96d6d8d (0.32 s each,
  the library's falloff 20, max 80); m03_b's h_fb6e2a46: h_f9abd4cf (0.41 s, falloff 13, max 39, volume 0.95); e05's, e16's and
  m08_b's h_13e090b2: h_01f4cb8d, in no library, so no voice is made and those turrets sound only through their muzzle
  effect's h_f06a5d1b (Turrets 3). The Shrike turret's own muzzle effect (h_08756150) has no sound, so m09's and m14's
  turrets had none at all before.
* **The demo.** `fire_frames` asks for the voice once a fire-loop round (`Gun::rounds`: a zero-delay burst's earlier shots
  skip the block, as for the gunfire noise) in the turret's slot (its object number), into `WeaponVoices`' queue (not a
  `Player`'s: a squad switch swaps the `Player` between the frame that asks and the one that plays, and the voice is the turret's).
  `play_sounds` cuts the slot's kept voice (one asked for earlier in the same frame is dropped before it plays), hears the new one
  from the listener by its library entry's distances (the turret's view while a player runs one) and keeps it, despawning a cut
  voice that still plays. The table is forgotten at the map's end. The AI's gun and a player's session on the same turret share
  the slot, as the game's one weapon does. **Draw order:** a ray turret's pick (when the round is counted) comes before its ray's
  roll (dealt later in the frame, play_turret_ray.rs `resolve`), where the game's ray is dealt in FUN_0022f1d0 before 0x22f437:
  the same draws in another order (a bolt's roll at its launch is before the pick, as the game's). The pick takes the demo's `GameRandom` (the game's LCG state) so it moves the other draws, as the
  game's shared state does. Hand guns are unchanged (one overlapping sound a round, at the demo's own volume: a follow-up).
* **BF_SOUND_LOG** prints, for each fire voice, a line `weapon <slot>: no voice kept` / `stops its voice <id> (<age> s into its
  <len> s)` / `its voice <id> had ended (...)`, then the sound's own line with kind 0 (a muzzle effect's own sound is kind 5):
  at the turret with its distance from the listener, `2D` for a player's session, or `no library has this sound (FUN_0017c170
  makes no voice)` for h_01f4cb8d.
* **Not done:** the 0 and 0.35 s fades (a cut voice ends at once; which fade is which isn't read), the reverb send, the weapon's
  place beyond "the turret's origin" (the vtable +0x40's position record isn't read further), and the hand guns' use of the routine.
* **Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SOUND_LOG=1`, the slot-2 build; the runs were muted, nothing was
  heard):
  * m14_a at the doorway (`BF_MAP=m14_a BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7 BF_TEST_HEALTH=99999`, 240 frames): the two
    doorway turrets (slots 467 and 469) each play one of the three sounds a shot, 6.1 m and 30.5 m from the listener, each shot after
    the first stopping the voice before ("stops its voice eb630ca1 (0.27 s into its 0.32 s)": the AI's 4 a second, a shot every 0.27 s).
  * m09_x's first console taken, then the trigger (`BF_MAP=m09_x BF_CHARACTER=tex BF_TEST_GOTO=94.23,11.8,94.1,13.5,57.12
    BF_TEST_GO_AT=99 BF_TEST_USE=1.0,0.6 BF_TRIGGER_FIRE=trigger_letterbox1024,12,0.05 BF_TEST_RT=3.0,1.0,1.5`): 16 shots from
    3.07 s, each a random pick in 2D, each cutting the one before (0.07 and 0.13 s in: the player's 12 a second).
  * m03_b (`BF_MAP=m03_b BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3 BF_TEST_RT=3.0,1.0,1.5`): h_f9abd4cf, volume 0.95, with each ray, the
    muzzle effect's h_f06a5d1b beside it (kind 5, as before).
  * A placed Shrike turret against the squad (`BF_TEST_PLACE="0.3,Shrike turret (m09),0,-14,180,0,enemy" BF_TEST_GOTO=0,0,0,0 --test`,
    240 frames): its shots from 6.27 s at the turret's place, 14.0 m away, a pick each, a cut each (the last "had ended").
  * e05's human turret, placed and taken (`BF_TEST_PLACE="0.3,Human turret (e05),0,-6,0,0,friend" BF_TEST_GOTO=0,-4.5,0,-4.5
    BF_TEST_USE=1.0,0.6 BF_TEST_RT=3.0,1.0,2.0 --test`) and hostile (`...,0,-14,180,0,enemy` against the squad): each shot logs
    h_01f4cb8d as "no library has this sound", no voice kept, and the muzzle effect's h_f06a5d1b plays as before.
  * Hand guns: e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 120 frames) against main's 1405d1b: the sound log is the same
    lines (0 lines differ) and `capture_diff.py frames` says 120 pictures, 0 differ.
  * **A squad switch** (`BF_MAP=m14_a BF_TEST_GOTO=-128.84,119.01,-129.13,119.07,26.7 BF_TEST_HEALTH=99999 BF_TEST_SELECT=1,5.0`, 420 frames):
    104 turret shots and 104 fire voices (the first build, whose queue was the `Player`'s, lost the one at 5.53 s, turret slot 469, to the swap).
  * **A level change** (`--test`, `BF_TEST_LEVEL=9.0,m14_a`, 600 frames): the first shot of each turret after the reload logs "no voice kept"
    (the table is forgotten at the map's end; before, the first shot cut a voice of the old map's slot).
  * **Silence at Y, the banner and the disconnect** (`BF_SOUND_LOG=1`, the cb4f908 build, the sounds of the console runs): m09_x's first
    console with Tex and A at 3.0 s (`BF_TEST_VB=36,3.0`): no sound line from the take-over at 1.40 s but the footsteps (kind 4, out of reach);
    a Hawk-taken hostile placed human turret with Y at 4.0 s (`BF_CHARACTER=hawk BF_TEST_PLACE="0.3,Human turret (e05),0,-6,0,0,enemy"
    BF_TEST_TURRET_TAKE=2.0,placed:0 BF_TEST_VB=10,4.0 --test`: the reprogram and its banner at 4.13 s, the session's end at 6.93 s): no sound line
    from 2.0 to 7 s. **The self-destruct** (Tex, Y at 4.0 s) logs one sound in the frame after the press, the death effect's:
    m09_x's first, 31.9 m: `sound fbf16cb0 vol 0.45` at 4.27 s; m09_b's first (`-349.9,207.8,-350.5,209.4,-6.0`, letterbox468): the same id,
    `vol 0.30` at 4.27 s; e05's (Hawk with `BF_TEST_TURRET_HUD=3,1,0`, Y at 14.0 s): h_065168c9, `vol 0.30` at 14.27 s.
    **Not as the game's rule would have it:** play_effects.rs plays an effect's sounds by `blast_volume` (the grenades' choice, a floor of
    BLAST_QUIET from BLAST_HEARD m), not by the library's distances, and the line has no place: the two far consoles (88 m and 86 m,
    past the sounds' max of 80 and 60) play at the floor where the library's distances would give nothing. Left as it is (shared with the
    grenades and the barrels); a follow-up if the PO wants the effects' sounds heard by their library entries.
