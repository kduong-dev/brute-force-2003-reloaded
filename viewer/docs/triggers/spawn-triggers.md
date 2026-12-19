*Part of [triggers/](README.md), the former page `triggers.md`.*

## Spawn-triggers

* **The template.** A spawn-trigger's `h_1299668b` names a placement: a character, an effect
  object, a pickup. As the trigger links (0x209210 -> FUN_000dfe90) the placement is taken out
  of the world and counts how many triggers spawn it (-1 for a re-armable one: `h_0f95f576`). Each
  spawn (FUN_000dfd90) clones it, and the last one of a counted template takes the template
  itself: that's how the tutorial's Tex (only trigger_spawn8 spawns him) seems to "move". So
  every placed character a spawn-trigger names (the tutorial's eight Red Hand, Tex and the five
  marines) is absent until spawned, and its collision isn't in the demo's arena either (arena.rs:
  Tex's template put a surface 1.7 m above the ground where his spawn stands him). Nor is a
  template drawn where it's placed (#230, `level_scene::spawn_level`, the same `spawn_templates`
  set: the tutorial's h_e5ab44a9, a pillar of type h_f02c006a at (50.3, 25.6, 80.6) 15 m from the
  start, stood there as a walk-through ghost; the game shows it only once the campaign is done).
  Nor a pickup: every pickup of the multiplayer maps is a template (sdm_e34's 54, its four
  power-ups among them), as are the campaign's supply drops and caches (e34's 9 spawns of 6,
  m02_a's 30 of 15 ...): their copies come from their triggers (#278, "In the world" below). A
  pickup template's model is kept hidden (`level_scene::SpawnTemplate`) to make the copies from.
* **Spawning.** OPERATE while armed spawns at once, or after `h_eab6952f` s (e40's delayed
  spawns); a trigger is armed once by its constructor (0x1fd680-0x1fd6e7), and SPAWN_RESET arms a
  re-armable one again (the tutorial's lava bursts: TIMER_PULSE -> SPAWN_RESET, then OPERATE).
  Re-armable doesn't mean unarmed: the constructor arms every one ((+0xe4 & 0xe8) | 0x28 at
  0x1fd6ba) and the parser only adds bit 2 for `h_0f95f576`.
  The copy goes to the trigger's own transform (FUN_00209620), named `h_14f15a34` ("tex_1",
  "TUTORIAL_terrorist_5": what the scripts and later triggers call it; a re-armable trigger's
  copies get no name, the runtime makes one up). The transform as it is at the spawn: a script's
  ATTACH_ENTITY or path moves a trigger (#392, `Triggers::set_transform`, the MARKER controller's
  setters 0x1770a0 / 0x1770e0), so e40's eight dropship spawn-triggers make their copies under the
  ship where it is at 24-27 s ([cutscenes.md](../cutscenes.md), "Attachments and objects on paths"). It sends SPAWNED to its listeners, and the
  trigger OPERATED to its targets with the copy as the subject (FUN_002099e0). The triggers that
  list the spawn-trigger listen to its copies (FUN_001fe8a0, FUN_002096e0): router99's twelve,
  counting the base's kills.
* **On the ground.** A character copy stands on the ground under the transform, at once: the
  place call (vtable +0x50, 0x1159c0) runs the position setter 0x1154b0, which casts a ray
  straight down from the point (FUN_0012dc00 -> FUN_000dddd0, up to 50 m) and puts the feet on
  what it meets. take03's watch log has Tex at y 25.25 within 69 ms of his spawn at 28.53 (the
  terrain there: 25.25 in the demo too), no fall. The demo takes the highest floor below the
  point within 50 m (`on_ground`), for the copies and for the squad's start: e40's squad at 26.2,
  10.9 m below its triggers (Brutus's live read, xemu.md); m09_a's two Shrikes 6.7 and 9.5 m
  below theirs; the tutorial's sentry TUTORIAL_terrorist_5 on the wall walkway (27.25), 3.1 m
  below his. An effect stays at the transform (a game object's place, 0x159b70, casts no ray).
* **The squad join and member check** (FUN_00209900, #221, #265). A copy that's a character of a
  squad type (its type's `h_e78efbb2`: the four, the tutorial's Confed marines) in a mission is
  **joined to the player's squad first** (the player manager's 0x8d430 -> FUN_0008b400: refused only
  for a living member of the same type, which then stays in the world outside the squad with no
  check at all; a dead one it replaces) and then checked against the session's squad. The demo's
  `spawn_copy` does the join (`join_slot`: the copy takes the squad slot of its type's HUD place
  and keeps its brain, [confed-marines.md](../brain/confed-marines.md)), the check comes before the
  copy is made (`member_kept`), which gives the same result for every spawn the data has. A clone (a re-armable trigger's, or one of a template several triggers
  name: FUN_000dfd90's count, `Triggers::takes_clone`) is a new character, whose set-up has set
  its type's member flag first (FUN_0012f440). From a trigger with `h_0fa4f510` (+0xe4 bit 5,
  set on nearly every one) it's kept if the session counts it in the squad (vtable +0xb8,
  0x83ee0: its type's save-game slot `campaign/save-game/character-N/h_03761692` true, or a
  player controlling its type, or no slot of its type), else taken away at once: its death
  (+0x144(1), which clears its type's member flag, FUN_00112830), out of the world, and no
  SPAWNED goes out (OPERATED still does). From one without, it sets its type's member flag
  (vtable +0xbc, 0x814b0) and is kept. So the tutorial's three start marines (Gonzales, Cogburn,
  Stout: re-armable spawn-triggers h_0d7313c9, h_167a4273, h_1f7d72e5, `h_0fa4f510` true), whose
  save-game slots aren't alive, never come with Tex's farcast and leave their member flags 0
  (take03-09's `1|0|0|0`); the V-squad's spawn64 and spawn76 (`h_0fa4f510` false) do come, in
  take11, and set theirs (`1|0|1|1`). The slots, the member flags and who else writes them are
  [campaign.md](../campaign.md)'s ("The squad's flags"). The V-squad's two marines are the only
  members that join in single-player play (#265: the other squad-type spawns of the campaign
  levels, m01_a's, m01_b's, e01's, m02's and e05's, all have `h_0fa4f510` and fail the check, so
  they are taken away at once: take12's `1|0|0|0` on m01_a). An edge the join's order gives and the
  demo doesn't do: a start marine's clone (a farcast, a reclone of Tex) arriving while the V-squad's
  marine of its type lives is refused the join by the game and stays in the world as an NPC with no
  check (code-read, unfilmed); the demo takes it away unless the player controls that type.
* **Which way it faces.** Down the trigger transform's -z, as the level's cameras look. Checked
  on Tex: after the opening (take03 at 32 s) the game's follow camera looks past him west, at the
  dark peak and the palms; the demo shows that facing -z, and the rock face east of the start
  facing +z (the way arena.rs turned the start points until #852, which turned them to -z too,
  checked against three takes: [menu.md](../menu.md#dm-slots)). `h_131de144`, a world point the copy's AI is
  given (FUN_00017b60), isn't where Tex faces (wpoint194 is south of him); what the AI does with
  it isn't traced.
* **`h_eeae96e7` is the spawn fade-in** (s), not a "mode": FUN_00209620 writes it to the copy's
  char+0x73c with the fade state +0x734 = 0 and alpha +0x738 = 0, and FUN_0011bd00 raises the
  alpha by dt / that each frame. 2 s for Tex and the marines (the farcast), 0 for the Red Hand
  (at once). The demo doesn't draw the fade: a copy appears at once (logged).
* **In the world** (`spawn_copy`): a character template becomes a character of its type with the
  placement's weapons, personality and team (as `BF_TEST_NPC` spawns a placement, #129), with a
  brain from the trigger (its home-point, h_131de144 and `locomotion`: the walk home, the patrol,
  sight and the fight, #227, [brain.md](../brain/README.md)); an effect
  object plays its effect type's ALE effects at the transform, once (the lava bursts, the farcast
  flashes) or, with an emitter that never ends, for as long as the game keeps it (the farcast-out
  pad, a fire, a cloud: "Effect copies that stay" below, #631), each from its alchemy entry's
  creation-time and none at or past the type's max-life
  (FUN_00219fc0, #392: e40's dropship beam h_016e04ab, `shrike_teleport_beam` at once and
  `shrike_teleport_grnd` 0.5 s later; none of the tutorial's, e34's or e40's openings' copies has a
  later one), with the game's particle rules (`load_recorded_facing`: its shapes, its count once a
  game frame, its facing; #228, checked against take08's lava bursts, which the demo's half-size
  quads drew as a string of small blobs); a pickup (an inventory-object or weapon-object, #278)
  becomes a copy of its template's model at the transform, named as the copy
  (play_pickup_spawns.rs): one whose type has no collision body (`collision-type` CT_NONE: the
  power-ups) stays where the transform puts it, with its idle effect (sdm_e34's STAMINA POWER at
  (-84.07, 29.78, 60.58), #35 take20's live object); another item lies on the ground under it as
  the level's own pickups do; a weapon lies on its side on the ground under it, a lying gun the
  prompt offers (#129 take38: mp1's walkway guns flat under their spawn glows). The item's place
  call is the game object's 0x159b70 (no ray); where its body comes to rest is the demo's. Taking
  a copy removes it and sends PICKUP_OBJECT from it; what comes back is the trigger's next spawn
  ("Subject relays").
* **Effect copies that stay: the farcast pad (#631).** What the game does: a spawn-trigger's
  effect copy is an effect object (FUN_000dfd90 makes it: a clone of its template, FUN_000da730,
  or the template itself at count 0), which the world ticks (0x21b7a0) until its life ends (the
  placement's `lifetime`, else the type's max-life: FLT_MAX on nearly every type) or a
  destroyer takes it away (FUN_00200b70). The tick ends it earlier only when every one of its
  ALE slots has finished, and a slot with an emitter that never finishes never does: the farcast
  pad's lifespan is 1e13 s, the fires' and clouds' 1e10 s. Its ALE effects run at its user
  parameter, which the copy's kind tells (`copy_user`): the template itself at its type's
  h_0c88c46c (the set-up 0x21a1fc, clamped to 0..1), a clone at the template placement's
  h_eec9dd8d (its copy-from 0x21a5d0; `EffectObject::user`). Every farcast pad runs at 1
  whichever it is, and its type's light effect runs with it.
  * **The pad** is the blue dome with lightning that stands where the mission ends (type
    h_e5e08ce6, the effect `teleport_base` and the light effect `light_teleport_base`; 19 levels
    have one: e01, e05, e06, e10, e13, e16, e23, e34, e40, m01_b, m02_c, m03_c, m05_a, m05_c,
    m05_d, m05_y, m08_b, m09_c and the tutorial's at (-57.55, 15.03, 81.94), spawned by
    `trigger_spawn136` and taken away by `trigger_destroyer472` as Tex steps into
    `detector_prox110`). Its glow cone makes 89.1 particles a second at user parameter 1 and none at
    0, its lightning cone 9.4 and none, so the demo, which ran every copy at 0, made nothing:
    the player couldn't see where to walk. The lamp is a blue one, (0.23, 0.47, 0.77), made by
    the light effect's newest particle (one every 0.67 s).
  * **The others that never end** were cut at 3-5 s as well (`Compiled::duration` counts an
    emitter over 100 s as 3 s): e01's and sdm_e01's big flames, e13's and sdm_e13's ash, smoke
    and vent steam, m05_a's campfires (with a lamp), e05's and e40's surf, m04_c's and m14's
    `dwg_` beams, and the Shrike's engines, fog, flies and meteor rain on m09 and m14.
  * **Now** (`spawn_copy`): an effect with an emitter that never ends (`Compiled::endless`:
    lifespan over `ENDLESS_LIFESPAN`, 100 s) is made with the placed effects' rules
    (`load_placed`: [placed-effect-objects.md](../maps/placed-effect-objects.md)) and the
    distance LOD of the type's bounding sphere, at the copy's user parameter, with the type's
    light effect, and stays for the object's life (sdm_e01's and e01's flames: the type's
    300 s) or until a destroyer takes the copy away (`TakenAway`: its particles and its lamp go
    with it on that frame); a camera-attached type's (m09_b's and m09_c's
    `smeteor_rain_master`) is kept at the camera as the placed ones are (`FollowCamera`). The
    trigger log says which: `(effect h_e5e08ce6: 2 ALE effects, 2 of them with no end (user
    parameter 1): kept until a destroyer takes the copy away)`. An effect that finishes plays
    out as before (`load_recorded_facing`, user parameter 0, gone when its emitters and
    particles have run), with no light of its own (the farcast flash's `light_farcast` and the
    explosions' `light_explosion` stay out, as they were checked).
  * **Held out:** the effects whose curves vary with the user parameter, except the pad's
    `teleport_base` (`RUN_AT_USER`), keep the 0 and the finite run: e13's s-lavalight and
    s-lavapool, m07_a's shieldgen_27m and the slava-cavern-splash of m02_a, m02_c, m04_a and
    m07_c. The game runs them at 1 too, but the demo draws such variants far too strongly where
    they're placed ([placed-effect-objects.md](../maps/placed-effect-objects.md), "Held out"),
    and none has been checked against footage. `BF_PLACED_FX_VARIANTS=1` runs them at the
    game's here as well.
  * **Not done:** the type's sounds (no effect copy plays any but one with damage areas, #782 below: the pad's h_fe848a00, which the
    code map reads the game as playing through FUN_0021abe0 for its sound entry's 0.534 s
    play-length and a 0.75 s fade, the flash's h_029cd51a, the campfires' loop), a destroyer that ramps an effect out over its
    duration (FUN_0021c3e0: e01's and e16's `trigger_destroyer_FOUT`, e34's `trigger_destroyer462`
    take the pad away over 1 s; the demo takes it at once), and the light-objects the pad's type
    lists (h_09020c30): 0x21a180's tail makes them for an object set up from its type, and
    whether the template taken as a spawn's copy does is open (shotlist.md A0 asks for the
    footage). The lamp here is the light effect's alone, as the placed effects' are.
  * **Checked** (#631, `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures against main's build at the
    branch point, 2227d93): the tutorial with `BF_TRIGGER_FIRE=h_efdf1040,8,1` (the pad's spawn,
    1 s in) and Tex 12 m off (`BF_TEST_GOTO=-57.5,70,-57.5,82 BF_TEST_GO_AT=999`): the dome and
    its lightning stand at the pad for the 16 s of the capture, building up over the first 1-2 s, a
    translucent blue-white dome about 2 m across (main's shows nothing); take12's half second of
    the pad (#28, 347.2-347.7 s) is the same blue-white dome. The lamp: `BF_LINK_LOG=1
    BF_LINK_AT=-57.55,81.94` counts one point light near it from 1.7 s on (the first light
    particle is due 0.67 s after the spawn), strength 0.56. Walking in (`BF_TEST_GOTO=-57.5,70,
    -57.0,83.8 BF_TEST_GO_AT=3`): the pad goes at 4.40 s as Tex enters the detector, the
    flash at 9.53 s and the level-over at 13.33 s, and the trigger log of the two builds is the
    same line for line but the spawn's own (282 of the 300 frames differ: the pad from 1.0 to 4.4
    s and, after it, 300-1000 pixels of the flies and embers in the sky, whose random draws
    shift because each particle the pad makes takes a number from the particle sequence, `Seq`;
    `BF_STATE_LOG`'s `rnd` is the same). e05 (`BF_TRIGGER_FIRE=h_e9bd14ae,8,1`: (19.37, 35.46,
    -15.10)) and m01_b (`h_15f2787b,10,1`: (30.54, 94.90, 74.65)) show the dome for the 100
    frames. The others: sdm_e01's four big flames burn on to the end of 160 frames where main's
    are out at ~6.7 s; m05_a's three campfires (`BF_TRIGGER_FIRE=h_efcd678c,6,0.5`) keep their
    smoke and a second point light at the fire for the 200 frames; e13 keeps its ash and smoke
    (240 frames: at most 2175 live particles, main's 1992). No difference from main's
    build (0 frames of 200 / 150 / 150 / 120) on the tutorial's plain run (its lava bursts at 4,
    6 and 8 s), sdm_e34, e34 (its flashes at 8.9 s) and m07_a (the held-out shieldgen_27m);
    main's newest build, 1c3c3ca, matches 2227d93 on the tutorial, sdm_e34 and e34 runs; the
    sorted `BF_SCHEDULE_DUMP=1` lines are the same (685).
* **Effect copies' damage areas (#782).** What the game does: the copy's tick (0x21b7a0) runs its
  type's sounds (FUN_0021abe0), damage areas (FUN_0021ade0) and shakes (FUN_0021b220) each frame one
  of its ALE slots is filled, as any effect object's, measured from the trigger's transform where
  FUN_00209620 put the copy; the copy has no owner (neither FUN_00209620 nor FUN_000dfd90 sets its
  +0xcc). So m01_a's plate h_17dca347 blows the wooden door h_f57ff5f9 open: router h_198d2450 has
  h_05db63f1 make the blast h_1ce6167d at (20.48, 115.05, -11.68) (130 EXPLOSION a second for 1 s within
  4 m, falloff 2), whose area breaks the door (40 HP, x10 for Type 10) on its first tick, and
  h_e2014f21 the minigun feral behind it; the door's DESTROYED disables h_05db63f1 (its action 3),
  so a door the player breaks first sets off no blast. Before #782 the copy was its look alone, and
  the door stayed shut.
  * **Now** (`spawn_copy`): a copy whose type has damage areas or shakes is also handed to
    play_effects.rs (`EffectSpawn::of_trigger`, [effects.md](../effects.md) "Starting one"), which
    starts its areas, shakes and sounds (in 3D at the copy's place by their library entries'
    distances, FUN_0021abe0 -> FUN_00179250) and throws the loose bodies, by the game's rules, in the
    spawn's own frame (the effects' log reads the sim time after `update_player`'s step, the trigger
    log the clock before it: 2.20 and 2.27 s are one frame); its look stays `spawn_copy`'s (one set of
    ALE effects, and no light effect for a copy that doesn't stay: the blast's h_0f220d41 isn't shown). The trigger log says
    so: `trigger_spawn276 spawns h_1470cdc4 (effect h_1ce6167d: 5 ALE effects, its 1 damage areas,
    0 shakes and 1 sounds started) at [20.48, 115.05, -11.68]`. 75 copies on 15 levels have such a
    type: m01_a's, m05_b's, m05_y's and m09_b's door blasts (h_1ce6167d), m09_b's blood sprays
    (h_f074914c, #504's marine), the m09 and m14 levels' h_f5daccaf, and e01's, e05's, e23's,
    m04_c's, m05_a's and m14_d's.
  * **Not done:** the other copies' sounds (above), and the squared falloff at the game's frame
    time (#504).
  * **Checked:** [effects.md](../effects.md), "Verified" (#782): m01_a's door and its feral, Tex
    hurt within the 4 m and nobody outside it, m05_b's door, m09_b's marine, and a Frag, a barrel
    and the tutorial's lava bursts unchanged.
* **The squad's start (#102).** A squad member (Brutus, Flint, Hawk, Tex) that a spawn-trigger
  spawns starts on the ground under that trigger's transform, named as its copy (`SquadSpawns`,
  play.rs `player_at_start`): the tutorial's Tex at (65.55, 25.25, 74.03), where take03 has him
  after the farcast; e40's Brutus at (-14.0, 26.2, 160.7) (#102's live reading). A member placed
  in the world instead (m09_a's four, whose warp-triggers move them: #222) starts at its
  placement. It carries its template's inventory, as the copy is the placement
  (`SquadSpawn::dress`): its `<weapon>`s (the tutorial's Tex two MK-ASLTs, h_0c3db625, 48 a clip,
  the icon take03 shows) and its items, pooled with the other members' into the squad's one store
  (play_inventory.rs, #281: [play.md](../play/items.md) "Items: the squad's starting inventory"): its ammo
  is the squad's reserve of that type (play_ammo.rs: his 500 of type 2, take03's 48 / 500), its
  grenades, medkits and other items the squad's. The level's other squad members aren't there: the
  tutorial has Tex alone (the marines are its own spawns). On a map without either (the
  deathmatch maps) the start points and the formation are as before. When the member's
  spawn-trigger fires later (the opening script at 17.09 s, #222) it's moved there; if the member
  isn't in the world to move (the map editor's stand-in leads), nothing is made. `BF_TEST_GOTO`
  still puts the leader where it says.
* **A member a spawn-trigger spawns is out of the world until then** (#222). The game spawns Tex
  with the opening cutscene's farcast at 17.09 s (take03's watch log: the template at its
  placement until then, clk 17102). The demo keeps him out (`Player::absent`: not drawn, not
  seen by the detectors, nobody's target, no script or warp binds him) until `spawn_copy` brings
  him in, so the start area's proximity detectors h_ea082132 and h_e30f11a4 send ENTER_DETECTOR
  at 17.27 s, as he lands. Under `BF_TEST_GOTO` or `BF_SCRIPT` the level's start scripts don't
  play and the squad is in the world from t 0, as before ([cutscenes.md](../cutscenes.md)).
