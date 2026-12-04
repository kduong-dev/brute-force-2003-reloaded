*Part of [play/](README.md).*

### Turrets 1: the turret objects in the level (#475)

`src/bin/play_turrets.rs`, `src/bf/turret.rs`, with the model in `bf/weapon.rs`
(`WeaponModel::chained`), the break in `play_scenery.rs` and the lock in `play_reticle.rs`.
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
other compound is placed one level deep, each part at its own joint on the base; the turrets are
placed through their whole joint chains, as FUN_00234f90 places each part in its parent's frame
(`WeaponModel::chained`, `chain_pose`), and their collision with them. One level deep the
barrels stood 1 m below the gun (0.86 m below and 0.26 m behind it on the Shrike's), inside the
base: they weren't seen. Chained, their tips are where the gun's two muzzle hardpoints are
(h_f9eed613 and h_e2e787a9 at (+-0.41, 0.97, 1.85) in the human turret's frame, (+-0.36, 0.97,
2.19) in the Shrike's), so they lie either side of the gun. Two more checks of the chain at rest
(the analyst's, `todo/233-campaign-turrets/rest_pose.md` §5): the game's wreck h_fe4ae5f9, one
mesh made from the assembled turret, has the pieces its blast didn't move (the base, the stalk,
the barrels' axle round the pivot) where the chain puts them, to under a centimetre; and #145's
take01, from the live e05 turret's own camera, has its dome's top where the rest pose puts it,
to 1-3 cm. Nothing else in the levels is drawn otherwise.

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
  STANDARD: 1000 x 0.6 = 600), whoever or whatever killed it, as FUN_00157070 pays in a campaign
  (the mode's squad record, the attacker or none; outside one it pays the attacker's squad);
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
take a character's lock only (`Reticle::lock`; the turret's is `Reticle::turret`); the lock's aim
point (`Reticle::aim`, where the guns aim) is the capsule's point (FUN_0015b450), a character's
as a turret's, where FUN_000bf7a0 takes the sight ray's hit on the candidate (FUN_000becf0's
point, 0xbfd53-0xbfd76) when the ray meets it, and the capsule's point only when the ray meets
nothing or by the OrgSen's shortcut (0xbfc49); the placement's `enable-targeting` isn't read
(all 49 have it); the collision doesn't follow the hinges; other nested compounds (m09_b's AA
gun h_0849d1d8, m08_b's h_0f478d1c) are still placed one level deep.

**Order.** The systems run in a schedule of their own, `TurretUpdate` (play_turrets.rs), right
after play_special_use.rs `SpecialUpdate` and before `PostUpdate`, chained: `find_turrets`, a
sync point, `pose_turrets`, `pay_rewards`; none in `OnEnter`. Bevy sorts a schedule from its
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
controlled character (the code map's 0x200f50 row): untested here.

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
(the turret's, else `camera::view` on the body) for #477's aim.

**The view** (`place_view`). It is a new follow camera (`camera::follow_object`) on 0x22a610's five
values:
* the pivot: 1.0 m over the turret's root, the pitch hinge itself on the human turret;
* the frame: built (FUN_0001d0c0) from muzzle 0's aim, turret+0x274: the negated z column of its
  hardpoint's world frame (FUN_0022e780, `Turrets::aim`), unless the weapon is given an aim point,
  which turns it to that point (FUN_0022e5b0: none yet, #477);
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

**The HUD.** The character's HUD goes with the controlled character (spec2 §3): every `HudRoot` is
hidden (`HudHidden::turret`) from the cut's frame to the frame back. The use ring keeps its state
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
  nothing (take16; the press edge is play_hints.rs `HintWorld::on`), and a tap 0.34 s after the cut
  ends it at once (take17).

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
* the aim and the fire, the auto zoom, and the turret going to the player's team on its first shot
  (#477); a second take-over starts at rest (take18), which the demo's turret, never turned yet,
  always is;
* the turret's HUD: the prompts, the rings and the banner (#478);
* Y's reprogram and the self-destruct (#479);
* the turret's own AI, which the take-over turns off and the end back on (#480);
* what the squad does meanwhile;
* the sound listener on the turret's view (for #477): FUN_00178c10 gives the listener a camera's
  own transform when its target isn't a character, so the game hears the world from the turret's
  view, the turret's own shots among it (its muzzle effect h_fa4e6419's sound h_f06a5d1b: falloff
  20, max distance 80 m, sounds-e05.xml). The demo's listener stays at the body's feet (play.rs's
  world sounds, play_sound_triggers.rs `listener`);
* a body the follow camera had faded (the cover rule, `step_alpha`) when the player takes the
  turret keeps that alpha while it is left: the forced cut skips `step_alpha` (play_camera.rs
  `update`). e05's Hawk isn't faded at the console (the demo's camera doesn't meet that wall), so
  this is for m09's consoles, untested.

**Readers that key to the body.** While a session runs these still work from the body or its
follow camera, and #477 is to move the ones that matter to the slot's view
(`TurretControl::slot_view`):
* the sound listener (above);
* a blast's shake, measured from the follow camera's eye (play_missile.rs `shake` from
  `camera::view`), and the effects' shakes, measured from the controlled character
  (play_effects.rs `shake_view`, `reach_point`). Whether the game's turret view shakes at all isn't
  traced (FUN_0021b620 shakes the cameras of the characters in range);
* the crosshair's ray (play.rs `aim_ray`, from `camera::view`: the guns', the throws' and the test
  autopilot's aim), and the systems in `Update` after play.rs `follow_camera` that read the main camera
  (play_reticle.rs `update_reticle`, play_targeting.rs `update_marker`), which see the body's camera
  that frame: `place_view` replaces it later, in `TurretUpdate`. Their output is the HUD's, hidden
  meanwhile, and the body's shots, blocked.

**Order.** `control` (the end, then the triggers' take-overs, then the HUD and the body's camera)
and `place_view` run chained in play_turrets.rs's `TurretUpdate`, after `pay_rewards`. The other
changes are in existing systems' bodies, reading `turret_control::connected` (a static), so every
other schedule runs main's systems in main's order. play.rs `end_play` (OnExit) takes the session's
and the HUD flag's resources for `leave_map`.

Test hooks:
* `BF_TURRET_LOG=1` logs each take-over (the turret, the trigger, the subject, the team kept), the
  view's first frame (the eye, the look, the pivot, the boom and its wall, the field) and each end
  (why, after how long); `=2` logs the view every frame.
* `BF_TRIGGER_LOG=1` shows the turret-trigger's OPERATE and whom it gives the turret.
* The ends come from existing hooks: `BF_TEST_VB=36,<s>[,<hold s>]` presses A (play_hints.rs),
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
  * The HUD is gone from the cut's frame on.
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
  * Its red chevrons and tint are the death HUD, which play_deathcam.rs doesn't draw.
  * From frame 181 on the death looks as main's does with the same hooks, where Hawk dies at the
    console with no turret taken (a mean difference under 1 of 255 a frame).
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
  * Frame 161, the cut's, differs faintly in the clouds only (at most 27 of 255): the sky follows
    the camera of the frame before (level_scene.rs `follow_sky` reads it before the transforms
    propagate), which was the eyes' there.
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
