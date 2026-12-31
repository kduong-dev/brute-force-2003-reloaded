*Part of [testtools/](README.md), the former page `testtools.md`.*

* **Objects**, put on the ground at the crosshair turned the way the copy shows:
  * a pickup is a level's inventory-object as the grid's (`play_pickups.rs`: `LatePickup`
    seats it on its lowest point, upright as modelled): walked over, it's taken as on a map
    (the medkits and fruit, the DNA canister, the ammo boxes and grenade packs, the OrgSen, the
    power-ups) and gone for good; everything is loose. Home puts the taken ones back where they
    were (**Putting pickups back**, below). Two entries of one name (the placed and the carried
    Medkit, two Bio Ammo) carry their hash;
  * a weapon lies on its side, a lying gun with a full clip as the rack's (#17): the prompt
    offers it, X held swaps it in (the gun in hand dropped at the feet), and it's gone; walked
    over, a squad member using its ammo type takes its rounds, as from any lying gun;
  * a grenade lies as modelled; walking over it adds one of its type up to its stack-limit
    ("Took Sentry"), else "<type>: full" (the test map starts with full stacks). It's in reach as
    any pickup is, by the game's walk-over (FUN_0011c170, `powerups::in_reach`: 1.34 m across,
    1.8 m below to 1.0 m above the character's position). (It was 1 m across and 1.5 m up or
    down, copied from the medkits' old reach, until #18's review had the pickups' reach unified.)
  * **breakable scenery**: the radiation barrel (h_e04e5a0e), the missile rack (h_fbdcd828)
    and the supply crate (h_09a6856d), sdm_e34's kinds (see "Interactive scenery"), standing
    as modelled. One put down joins `play_scenery.rs`'s list as a map's does (its
    `LateBreakable`: hitpoints, centre, debris made ready) and breaks, explodes and chains as
    there: shots, grenade blasts and other objects' damage areas, by the type's factors (the
    rack's Type 10 blast sets off barrels and crates within its 8 m; a barrel's Type 3 cloud
    sets off nothing). The flat floor has no collision, so its model's box stands in for it:
    `ray_hit` stops at the box (shots end on it and set it off, the crosshair meets it);
    characters walk through it, and through what it leaves behind (the rack's stand).
  * **turrets** (#538): the group "turrets", four entries, one for each turret type the levels define
    (the demo's labels: the types' own names aren't recovered): "Human turret (e05)" (h_13e090b2, 50 hp),
    "Human turret (m03_b - 9999 hp)" (h_fb6e2a46: m03_b's, whose weapon is the instant ray, Turrets 7),
    "Shrike turret (m09)" (h_e2bbcbc5, 140 hp) and "Shrike turret (m14)" (h_f35e1e0e, 130 hp). The types
    are loaded from the levels' archives with the test map's character types (`testmap::load_types`,
    [test-hooks.md](test-hooks.md)). One put down is a turret as a level's is (`play_placed_turrets.rs`:
    hinges, aim, weapon and AI, its hit points, debris and reward, its collision and its wreck's in the
    arena: shots, the crosshair and the squad meet it; the flat floor gets an arena at the first one):
    in the free camera it hangs where it is put, as breakable scenery does (a level's turret is fixed
    where it was placed), the wheel or the Turn buttons set the way it faces (+z at yaw 0, where its
    barrels point at rest). **Its team** is the tool's choice for the next one: hostile (`ENEMY_TEAM`, 1,
    the level placements') at first, or the squad's own side (0), set by J while a turret is picked (the
    NPC tool's J then leaves the NPC under the crosshair alone), by the panel's fifth button ("Team:
    enemy (J)", and "team: enemy (hostile to the squad: it fires at it)" in its note), or by
    `BF_TEST_PLACE`'s seventh value. In play it has no console to be taken from, so it is its own usable
    ("Hold [X] to activate Turret."), and a hostile one fires at the squad, which destroys it and leaves
    the wreck ([../play/turrets.md](../play/turrets.md), "Turrets 10"). It is listed in the editor's
    `Placements` ([../editor.md](../editor.md), "Turrets"); the map editor's selection (#187) selects it and
    looks at it but refuses to move, turn, copy or delete it (its aim, use point and stand would stay:
    #623), and a map file saves it with the map (#188, [../editor.md](../editor.md), "Saving and loading a
    map"). **The stand** (#614): the "scenery" group's
    "Turret stand (the levels' base)" (h_1b0b40ec: 40 hit points, no debris, so it dies and stays) and the
    turrets group's "Human turret on its stand" (the base and e05's turret at one transform, as the levels place
    them: the demo's own pairing, one placement; the take-over's use point at the stand's foot)
    ([../play/turrets.md](../play/turrets.md), "Turrets 10").
  * **effects for a body** (#397): a group, "[effects (unspawned types)]", of two effect types of
    common's objecttypes that nothing in the game spawns (the cut-content catalogue, 3.1), put on a
    body by the demo: "Vengar aura (unused effect vengar)" (h_fb1e5895), which **is unused in the
    game**, and "pshield, the shields' hit effect (unspawned duplicate type)" (h_13687abf), which
    is **not**: that type duplicates h_1218cdc1, the `hit-effect` of every shield, whose effect
    `pshield` the game plays as a 0.3 s burst when a shielded character is hit, so a continuous
    swirl on the hips is the demo's own construct. They have no model, so the see-through copy is
    empty and nothing is marked at the crosshair. A click or Enter puts the picked one **on the
    controlled character**, wherever the crosshair is (in the free camera too): its ALE effects
    ride the character's hips and turn with it, and go with it when it dies or control passes to
    another (the effect stays on the character it was put on); the same entry again takes it off
    ("Vengar aura off Tex"; two requests for one type and character in one frame count once). Not
    placements: they aren't listed in the editor's `Placements`. See [effects.md](../effects.md),
    "Effects on a body". `BF_TEST_PLACER=<s>,vengar` picks one and `BF_TEST_PLACE=<s>` clicks
    (`BF_TEST_PLACE=<s>,vengar,<x>,<z>` puts it on too: the place is ignored);
    `BF_TEST_EFFECT=<s>,vengar,me` does the same without the menu. That is the tool's **Once**; with
    **Stays** (#691, below) a click places the type at the spot instead, as a placement that runs there
    (neither type needs a body: the body is only where it rides), and `BF_TEST_PLACE`'s place is used.
  * **effects with damage areas** (#691, the product owner's call): the group "[effects with damage areas
    (fires, clouds, blasts)]" (`DAMAGE_GROUP` in `play_testtools.rs`), every effect type of the loaded data
    that has a `<Damage>` record, sorted by label: the levels' fires, clouds and blasts (the barrels', the gas
    mains', the racks', the tanks', the Molotov Mutant's cloud, the Orbital Beam's, the Air Strike's and the
    Wrath of Garner's blasts, the firehound's body). 44 in the game's object types; the test map has 43
    ("test tools: 43 effect types with damage areas"): it loads no types from m04_c, whose scripted explosion
    h_01a7a984 is the one missing. The types' own names aren't recovered, so a row is its first ALE effect's
    name and its first area: the damage type (the DTYPE_ table), the amount a second, the range, how many
    more areas ("boss_mutant_molotov (flame 78/s 7 m)", "exp_ionbeam (laser 300/s 5 m +1)"); its detail how
    long that area burns ("1 s", "no end" for the firehound's). Two types can share a label: the 44 make
    41 (exp-chopper-master's two, h_0e8aaf9c and h_ff51bc30; exp-gas-smoke's three, h_02b37a16, h_0e2865cd
    and h_fbb764a6), and those rows have the type's hash after the label, as any label two of the menu's
    rows share does ("exp-gas-smoke (explosion 80/s 3 m) h_fbb764a6"), so a hook reaches each one by its
    hash (`BF_TEST_PLACE=<s>,h_fbb764a6,<x>,<z>`: a hook's word picks the row whose label it is, in any
    case, else the first whose label contains it). No model: a ring marks the spot, as for an
    ALE effect. With **Once** a click starts the type there as `BF_TEST_EFFECT` does: its ALE effects, light,
    sounds, shakes and damage areas, which hurt ([effects.md](../effects.md), "Damage areas"). With **Stays**
    it's placed. `BF_TEST_PLACE=<s>,boss_mutant_molotov,<x>,<z>` starts or places one.
  * **Once or Stays** (#691): how the tool puts the three effect groups' entries, its choice from then on.
    **Once**, at first on each map, is as each group's bullet says. **Stays** puts the picked effect down as
    a placement that runs where it's put and starts again as its emitters end (the last run's particles
    living out their lives under the new one: the PO's continuous loop, two runs out at once at most), in
    edit mode and in play: the map
    editor's selection picks it by its orange marker, moves, turns, copies, deletes and undoes it, and a map
    file saves it ([../editor.md](../editor.md), "Effects that stay"). J while an effect row is picked (the
    NPC tool's J isn't read then), the panel's fifth button ("Once (J)" / "Stays (J)", lit for Stays) or, in
    play, the object menu's J switches it; `BF_TEST_STAYS=<s>[,stays|once]` sets it
    ([test-hooks.md](test-hooks.md)).
  * **ALE effects nothing starts** (#397, the ticket's optional part): the last group, "[ALE effects
    (unused in the game)]", the 139 of the effect library's 603 effects (effects-common.ale) that
    the cut-content catalogue found unreferenced (3.2, `effects-unreferenced.txt`: no object type,
    trigger, world material, script or liquid names them, nor the XBE's strings or constants),
    by their names in order: bio_bullet, breakup_*, duststorm, exp-mirv-*, exp-thermolite-*,
    paralyzer_*, powerup, the splash_* family, stun_grenade, tornado, wmat_* ... (`UNUSED_ALE` in
    `play_testfx.rs`, each name checked against its hash). No model: the copy is empty and a ring
    on the ground marks where it will play (in the free camera a yellow ring hangs on the ray).
    A click or Enter plays the picked one **once** there, turned as the wheel has turned the copy
    (an `EffectSpawn` for a hash that isn't an effect type, which `start_effects` plays as an ALE
    effect with the rules the effects triggers make are played with, `load_recorded_facing`, for
    `Compiled::duration` seconds, an estimate). **The ones that never end are cut to 3 s**: an
    effect whose estimate is over 30 s (`ALE_ENDLESS`) plays for 3 s (`ALE_ENDLESS_RUNS`, the 3 s
    that counts for an emitter outlasting 100 s), then its emitters stop and the particles already
    made live out their lives. Four of the 139: `singeflame` (105 s: a flame that stays), `tornado_master`
    and `tornado_master_40` (1e9 s: a particle life with no end) and `breakup_console_master` (63 s,
    which shows nothing); the longest left alone are `stunned_fx` (30 s) and `godray40_bounds`
    (28 s). There is **no way to clear** an ALE effect started with Once (it isn't a placement, so the
    map editor's selection, #187, can't select or delete it), which is why they're cut; the log says "(an
    estimate of 105 s: taken as one that never ends)" and "plays ... for 3.00 s" (checked with
    `BF_TEST_EFFECT`: the flame's column is gone about 1.5 s after the cut, the tornados' dust fades out
    about 5 s after it). With Once they aren't placements and don't stay. With **Stays** (#691) one is a
    placement the selection can delete, so nothing is cut: one that lives on runs on, never started
    again (ale_fx.rs `Compiled::lives_on`): an emitter that never ends (`tornado`, `powerup`), or a
    particle carrying an effect that lives past 100 s (`tornado_master` and `tornado_master_40`, whose one 1e9 s particle
    carries its tornado for good, as the game's effect object keeps it: cut to the tornado's 5.8 s, as
    a Once start cuts it, it went out and came again every 5.8 s). The others start again as their
    emitters end, `singeflame` after its 100 s emitter (it isn't one that never ends,
    `Compiled::endless`; the 105 s is its estimate).
    Nothing in the game plays them, so how each was to look is the demo's ALE runtime's reading:
    some are fragments (a `-master` that spawns its `-add`, a `-trail`). `BF_TEST_PLACER=<s>,tornado` picks one,
    `BF_TEST_PLACE=<s>,tornado,<x>,<z>` plays it there, and `BF_TEST_EFFECT=<s>,tornado,<x>,<z>`
    plays it without the menu.
  * **vehicles** (#662, #824): the group "vehicles", after the ALE effects (so every entry
    before it keeps its place), three entries for what is driven or flown, each with the model's
    thumbnail: "Hummer" (`fv_hummer`, h_f624d98a, 100 hp), "Attack chopper" (`fv_chopper`, h_f96a4b05,
    400 hp) and "Transport chopper" (the original `xv_transport`, h_f8f66fa8, 40 hp), the two ships
    after them (below). A hummer put down is the drivable hummer a level places (`play_placed_vehicles.rs`):
    drawn as a level draws its hummer, its hit points, its collision and its blocker in the arena, the use
    prompt "Hold [X] to drive the hummer.", the ride, the sounds, the damage cues, the death and the wreck;
    its name is `vehicle:<n>` (`BF_TEST_VEHICLE_ENTER=<s>,vehicle:0`). Its tyres go on the ground where it is
    put; put in the air it falls (the product owner's choice). A chopper put down is the flyable chopper
    a level places (#824, [../play/vehicles.md](../play/vehicles.md), "Choppers the map editor puts down"):
    the prompt "Hold [X] to fly the chopper." and the flight of play_chopper.rs (the transport flies as the
    chopper does until #973, and takes the chopper's collision, its model having none). Each is named
    `vehicle:<n>` (`BF_TEST_VEHICLE_ENTER=<s>,vehicle:0`); put in the air, a chopper hangs. The editor's
    selection moves, turns, copies, duplicates and deletes them, and a map file saves them
    (`"object": "vehicle"`): [../editor.md](../editor.md), "Vehicles", and [../play/vehicles.md](../play/vehicles.md),
    "A hummer the map editor puts down" and "Choppers the map editor puts down".
  * **ships** (#1016): the group's last two entries, "Atlas troop ship" and "Phoenix" (54 and 35 m long), Reloaded's own ships with
    rooms that people walk through, parked ([../maps/troop-ship.md](../maps/troop-ship.md), [../maps/phoenix.md](../maps/phoenix.md)). One
    goes on the ground at the crosshair or the pointer, in the free camera too, turned as the wheel has turned its copy, and leans on its
    legs there. The first of its kind on a map is built first, on a thread, a fifth of a second to a second. What about the ground doesn't
    suit it is said in words, on the panel before the click and on the status line after it. The editor's selection moves, turns, copies,
    duplicates and deletes it, and a map file saves it (`"kind": "model"`): [../editor.md](../editor.md), "Ships". `BF_TEST_PLACER=<s>,phoenix`
    picks one and `BF_TEST_PLACE=<s>,phoenix,<x>,<z>[,<yaw>]` puts one down (or `atlas`).
* **In the air** (the free camera): a pickup gets play_pickups.rs's `DropIn` (it falls from
  where it's put, turned as the copy showed, and tumbles to rest as the grid's do), a weapon or
  a grenade `Thrown` from rest (the loose-body physics a dead character's gun uses; it settles
  on whatever face it lands on, not on its side). Breakable scenery hangs where it's put: a
  level's scenery never moves, and its box (shots, the crosshair) and its blast are where it
  hangs; its debris falls from there. An effect put with Stays hangs there too (#691), its areas
  measured from there. A hummer (#662) falls: its car is made at once (play_driving.rs
  `Driving::drop_in`) and the drive's physics takes it down to the ground and lets it come to rest
  there. A ship (#1016) is never put in the air. The follow camera keeps the ground placement.
