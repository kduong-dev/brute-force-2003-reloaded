*Part of [pickups/](README.md).*

## Mission items (#746)

`play_item_pickups.rs` (`gift`: the take), `play_inventory.rs` (`put_other`: the stack it goes
in; `log_left`: the store as the zone ends), from `todo/295-mission-flow/audit.md` ("Gap 1") and
default.xbe. **Not filmed**: the take, its line and its sound come from the code and the data,
and the runs below check them against the levels' own scripts, not against a take.

* **What they are.** The objective items a level lays out for the walk-over: `inventory-object`
  placements with `reticule-action="2"` whose `<inventory>` type (`objecttypes-<zone>.xml`, the
  `<h_e275fb80 class-type="2">` record) is function-type 0 (IFSET_NONE) and names **no
  pickup-archetype**. Each has pickup-amount 1, stack-limit 2000, `h_1852ab6c` false and the
  pickup-sound h_e3558526 (a Sound in each zone's bank: file h_eb6663f6, falloff -1).

  | Zone | Placed (levels-*.xml) | Type | (group-type, h_e5f51266) | stringtable-name | Display name h_1dd3a49d (the line) |
  |---|---|---|---|---|---|
  | m01_a | h_1bf3be1f, line 1671, (80.3, 115.4, -11.7) on its pedestal | h_0d1ef188 | (8, 12) | h_e4a06169 "Alien Technology Acquired!" | h_fc88b76b "Alien Doo-dad acquired!" |
  | e01 | h_04cd8c51, line 1199, (-110.3, 48.5, -89.5) on a counter | h_155f189a | (7, 55) | h_f5ddc4d3, which the string table doesn't hold | h_e98ba0e3 "Briefcase with Confed documents" |
  | m02_c | h_1bf3be1f, line 930, (221.6, 63.2, -93.1), up the teleporter | h_07c15589 | (8, 1) | h_e4a06169 | h_e4a06169 "Alien Technology Acquired!" |
  | m08_a, m08_b | h_0c9c4429, h_059b74bf, h_1e922505 (m08_a); h_0c9c4429, h_059b74bf (m08_b) | h_1dcd723f | (7, 11) | "Kingman's briefcase recovered!" | the same |

  Two more class-type 2 types have the shape but no placement: m14's "Tech Upgrade OrgSen!"
  h_eb58ff31 and the common "PwrBld" h_f6b07f87 (Hawk's Power Blade, [special actions](../skills/special-actions.md)).
  m03_c's "Kingman's Briefcase" h_f81fabb7 is class-type 2, function-type 0, group-type 7,
  h_e5f51266 43, stack-limit 2000, gameflag-database 0, gameflag-action 0, h_0bd1ac53 1, pickup sound
  h_e3558526, display name h_06338259 "Kingman's Briefcase" (stringtable-name h_f5ddc4d3, absent
  from the string table), mesh h_e957126c; it has no level placement either: Edward Kingman drops it
  at death ([skills/kingman.md](../skills/kingman.md)), and its campaign-gameflag
  `missions/m03/h_0d4a7b37 state` is the secondary objective's flag. The 19 DNA canisters are the
  same shape but group-type 9: they're [DNA canisters](dna-canisters.md)'s, with their unlock.

  **Not mission items: the guns' magazine props.** 21 types (582 records across the
  objecttypes) are function-type 0, group-type 0, h_e5f51266 0 with no pickup-archetype too, but
  **class-type 0** (`ItemType::class`; stringtable-name h_ec163bf0 and display name h_f29aa5e9,
  neither in the string table; pickup-sound h_e4097f62). 55 of them are placed with
  `reticule-action="2"`, 7 types: one on m01_a and one on m01_b (h_0a018211, type h_ec704598, at
  (73.19, 121.27, -12.83), 7 m from the Doo-dad), 10 on m03_a (e.g. the pair h_f4ff62e4 /
  h_109bf747, type h_036ca696, at (-35.31, 26.47, 81.07)), 26 on m03_b, 17 on m04_a (16 of them,
  of all seven types, piled at about (-126.29, 0.1-0.4, 128.0); the other, h_06ff46d0, type
  h_129dcb06, at (-204.63, 35.37, -98.45) by the squad's start). The walk-over never takes one:
  FUN_0014ce90 tests the given type's class (+0x160) for 2 or 3 (0x14cee6-0x14cef4) and hands any other to
  the weapon slot holders (FUN_0014d290: slot 1, then slot 2), whose check (0x14baa0) takes only
  their own class, 1 (+0x14, set at 0x14c5ef and 0x14c619). Nothing is added, so FUN_0011c170
  goes to 0x11c40c (FUN_0011c6a0 with AL clear: the red "(full)" line) and the prop stays.
  Reloaded's `gift()` takes only class 2 or 3 (`STORE_CLASSES`), so the props stay where they
  lie; **the red "(full)" line isn't drawn for them** (not filmed: what it reads, with names the
  string table lacks, needs a take).
* **Taking one** is the walk-over's item path (FUN_0011c170, 0x11c2bd-0x11c51c; the squadmates'
  scan FUN_0011c540), as the [ammo boxes](ammo-boxes.md)'. FUN_00146340 gives the type the pickup
  gives: its pickup-archetype's when it names one, **else the pickup's own type** (its +0x184 is
  the null id DAT_0046d064). Function-type 0 is the base item set (made at 0x146410, vtable
  0x39bec0), whose "can take" (+0x38) is 0x280040: always yes. FUN_0014ce90 then, the type being
  class-type 2, adds pickup-amount x 1 into the store (FUN_0014bfe0: the (group-type, h_e5f51266)
  stack, held to the stack-limit) and calls the set's "added" hook (+0x28, 0x2c26d0: `ret 8`,
  nothing). With a
  stack-limit of 2000 for the one to three a zone places, the add never comes to 0, so the red
  "(full)" line can't show. Then
  FUN_0014a490 plays the pickup-sound (FUN_00146190, type+0x188), PICKUP_OBJECT (signal 15) goes
  out from the item with the taker as its subject (FUN_001fe3d0), the HUD line shows the display
  name, alone for a count of 1 (FUN_0011c6a0), and the item is removed for good (FUN_000db3e0).
  Reloaded: `gift()` gives `Stack::Carried(kind)` of the item's own type, `amount.max(1)`, its
  display name and its sound, for a function-type 0 type with no pickup-archetype that isn't
  group-type 9 and is class-type 2 or 3 (`STORE_CLASSES`).   The rest is the shared walk-over: the
  reach, the line in the pickup feed, the sound, PICKUP_OBJECT (play_triggers.rs) and the removal.
  **FUN_0014a490's flag write** (m03_c's briefcase): when the taker is in a squad, the pickup adds
  its h_0bd1ac53 (read as a float, `ItemType::flag_amount`) to its `campaign-gameflag` path in the
  campaign flags (gameflag-database 0; database 1 is the global unlock flag's, play_unlocks.rs
  `picked`). Reloaded: `add_pickup_flag` in `play_item_pickups.rs`, on the take. A type with no
  amount, no path or another database writes nothing.
* **Off the radar once taken.** e01's radar-trigger h_eda1178e (fired by the proximity
  h_f4953972, radius 20 at (91.9, 36.9, 27.1)) gives the briefcase radar-contact 3, and no e01
  trigger takes it away: the removal does. FUN_000db3e0 runs the object's +0xa0 (FUN_001586a0),
  which takes it off the world's contact list (world+0xe8, FUN_0015b310's) with FUN_000e0860
  (0x158705); the radar (FUN_000ae580) walks that list, so the dot goes with the item.
  play_radar.rs builds its contacts from the level's records, entity or none, so `take_items`
  sets the taken object's record (`LevelObject`) to radar-contact 0. (A radar-trigger that fired
  after the take would set the record again, where the game finds no object in the world to give
  it to, 0x207230; no e01 trigger does: h_eda1178e's entry is used once, h_f136d22d 1.)
* **Not in the item box.** FUN_0014d680 lists a stack only when its type's item data +0x71
  (`h_1852ab6c`, type+0x1d1) is set and the category isn't 1. All of these have `h_1852ab6c`
  false, so neither the box nor its list ever shows them, and nothing can select or use them.
  The stack is `Player::others` with `listed` false (`put_other`); it's kept to the zone's end.
  (Settled by the code and the data, not filmed.)
* **What the level does with it.** The PICKUP_OBJECT is what each zone's triggers wait for:
  * **m01_a**: router h_1282e19e (router294) sets "Find the alien technology" (h_0a0e7092) to 1,
    turns off h_03cca087, turns on the zone trigger h_fd436c00 and level-over level_over315,
    turns off level_over324 (the failed one), scores +1200, and sound209 stops the hum
    h_15d516fb. The Brutus plate then ends the zone into m01_b ("Saving Campaign...") instead of
    failing the mission. Without the item, the plate fires level_over324: MISSION FAILED, "Find
    the alien technology. (failed)".
  * **e01**: h_f79936c5 sets "Recover the lost documents" to 1, router333 stops the music
    caspian_action3, the script-trigger h_034bb9be plays e01_success_script (the Success_cam path,
    Bratton's line, FARCAST_BASE, and trig_dprox152 turned on 6 s in), h_f85467fc starts
    caspian_action4, h_099ef94b runs Bratton's dialog and +3600, and the hint "You have retrieved
    the briefcase!" shows. The farcast proximity then plays E01_Final and level_over293 ends the
    mission.
  * **m02_c**: trigger_gamevar966 sets "Retrieve the new technology" to 1, the letterbox comes
    in, +6000, script675 (the zone's end: the squad warped, effects), osiris_victory1, and the
    timer h_f7bf5305 pulses level-over h_e60f8796 8 s later.
  * **m03_c**: the boss Kingman copy h_f1d64445 (spawned by h_1fa5db0d from the placed character
    h_e9462022) drops the briefcase at death ([skills/kingman.md](../skills/kingman.md)); taking
    it adds 1 to the secondary objective h_0d4a7b37 "Retrieve Edward Kingman's briefcase". Once
    the associates are cleared, h_04e84ee0's TRUE branch reads that flag (gamevar h_12999c4f) and
    scores +2000 (h_1295a948); its dialog's FINISHED then enables the farcast proximity detector
    h_06fa1008 and spawns the pad effect h_fb8a2ddf (h_ec644288), whose script ends the mission.
    Before, the briefcase was never placed and the mission could not reach its ending (a softlock).
* **Not done, or guessed.**
  * The look of the take isn't filmed: the line's place, colour and fade are the pickup feed's
    (the ammo boxes' takes), and the sound's timing is the code's.
  * The Doo-dad's and the Alien Technology's attached effect h_f9800e17 (the type's `<base>`
    `h_18b6ab72` list: an effect type, ALE h_0ba12f7e) isn't drawn on the placed item. It isn't an
    idle effect (their `<events>` are empty), so the items are loose bodies of
    [play_pickups.rs](health-pickups.md).
  * The store isn't carried on to the next zone (the save game's, #27): m01_b starts from its own
    placements, without the Doo-dad.
  * m08_a's and m08_b's briefcases are taken by the same path, but no run has played those zones.
  * m03_c's briefcase is dropped by `play_kingman.rs` `drop_case` as a late `inventory-object`
    pickup (`LatePickup`), not a level placement; its drop and take are checked in the run under
    **Verified**.
  * The magazine props' red "(full)" line (the walk-over's refusal, 0x11c40c) isn't drawn: what
    it shows for names the string table doesn't hold isn't filmed. Where Reloaded seats the props
    isn't checked against the game either: m01_a's lies at y 107.99, 13 m under its placement's
    121.27; m03_a's pair is off the map (no floor under (-35.31, 81.07) even from y 60, so it and
    Tex warped there sit at the fallback height, y -1.0); m04_a's pile, at y 0.20, is under the
    ground (the nearest route point, (-128.3, 29.2, 90.3), is at y 29.2), where Tex can't reach it.
  * On the test map's pickup row (play_testmap.rs: one of every item type with a model), a PwrBld
    is now taken the same way when walked over: a "PwrBld" line, its sound h_e4097f62, an
    unlisted stack; Home puts the pickup back. Nothing reads that stack (Hawk's Power Blade is
    her skill's item, play_power_blade.rs).
* **Test hooks.** `BF_PICKUP_LOG=1` prints the take (`tex took 1x Alien Doo-dad acquired! of 1
  from h_1bf3be1f ... (Alien Technology Acquired! now 1 (not listed: the item box doesn't show
  it))`); `BF_INVENTORY_LOG=1` also prints the store as the map is left (a zone's end, the end
  screen's way on: `inventory: t 44.93: the map is left: tex's store: ... others [Alien
  Technology Acquired! 1 (not listed)]`). An item is named by its stringtable-name, else its
  display name (e01's briefcase). `BF_TEST_WARP` puts Tex on the item (`BF_ROUTE_LOG=1` prints
  where he lands).
* **Verified** (the ticket's build against main's, 15 fps captures in the scratchpad, every run
  `BF_MUTE=1 BF_BACKGROUND=1`):
  * **m01_a, the take**: `BF_MAP=m01_a BF_TEST_GOTO=82.3,-11.7,80.29,-11.71,117 BF_TEST_GO_AT=2
    BF_CAPTURE_FRAMES=120 BF_PICKUP_LOG=1 BF_TRIGGER_LOG=1 BF_INVENTORY_LOG=1 BF_SOUND_LOG=1
    BF_MISSION_LOG=1`: taken at 2.20 s at (80.29, 115.23, -11.71), h_e3558526 played,
    PICKUP_OBJECT to trigger_radar292, radar293, router294, sound209 and sound214, and router294's
    actions as above; the line "Alien Doo-dad acquired!" from frame 35, then "+1200". With
    `BF_CAMERA_PITCH=-0.7` from (85.3, -11.7): the item on its pedestal in frames 20-34, gone from
    frame 38 with the line up.
  * **m01_a, into m01_b**: `BF_MAP=m01_a "BF_TEST_WARP=41,me,80.29,-11.71,90,117;44,me,-4.46,-13.18,90,88"
    "BF_TRIGGER_FIRE=h_e76858ae,10,43" BF_CAPTURE_FRAMES=1050 BF_CAPTURE_EVERY=15` (the intro
    plays; the trigger turns on detector_plate201): taken at 41.07 s; the plate at 44.13 s fires
    the zone trigger h_fd436c00 ("next zone m01_b"), level_over315 ends the zone, "Saving
    Campaign...", and m01_b loads (its Vengar panel). Without the warp onto the item (the plate
    only, `BF_TEST_WARP=44,me,-4.46,-13.18,90,88`): level_over324, MISSION FAILED 1 / 3, "Find
    the alien technology. (failed)" on the end screen.
  * **e01, the take**: `BF_MAP=e01 BF_TEST_GOTO=-107.8,-89.5,-110.3,-89.51,50 BF_TEST_GO_AT=2
    BF_CAMERA_PITCH=-0.6 BF_TEST_HEALTH=5000 BF_CAPTURE_FRAMES=180 BF_CAPTURE_EVERY=2`: the two
    Medkits beside it at 2.13 and 2.20 s, the briefcase at 2.27 s with h_e3558526, and the
    PICKUP_OBJECT's chain as above; the frames show "Briefcase with Confed documents" under "2x
    Medkit", the hint, +3600, and the briefcase gone from the counter.
  * **e01, the ending**: `BF_MAP=e01 BF_TEST_HEALTH=5000 "BF_TEST_WARP=9,me,4.6,76.8,0,45;24,me,-58.0,-47.0,0,39;32,me,-109.4,-89.5,90,50;40,me,-7.0,-91.7,0,58"
    "BF_END_PRESS=a@4;a@6" BF_CAPTURE_FRAMES=1110 BF_CAPTURE_EVERY=15` (the chopper, the
    stronghold plate, the briefcase, the farcast proximity): taken at 32.07 s, E01_Final at
    40.13 s, level_over293 at 50.20 s, MISSION SUCCESSFUL 3 / 4 (the fourth, a secondary, is
    lost once the proximity comes first: the level's own triggers), Continue, and m02_a loads. (The stronghold plate's centre,
    (-53.7, -43.6), lands below its box; (-58.0, -47.0) is on it.)
  * **m02_c**: `BF_MAP=m02_c BF_TEST_HEALTH=5000 "BF_TEST_WARP=2,me,222.6,-93.1,90,66"
    "BF_END_PRESS=a@4;a@6" BF_CAPTURE_FRAMES=330 BF_CAPTURE_EVERY=3`: taken at 2.07 s at
    (221.60, 63.18, -93.11) with h_e3558526, "Retrieve the new technology" 1, the line in frame
    33 as the letterbox comes in, and the timer's level-over at 10.07 s: the end screen, MISSION
    FAILED 1 / 3, because the spy isn't rescued (the mover-trigger, the audit's Gap 2). Since #747
    the bridge rises for him, and with the spy rescued first the same pickup ends m02_c in MISSION
    SUCCESSFUL, 2 / 3 ([triggers/mover-triggers.md](../triggers/mover-triggers.md), "Checked").
  * **No change elsewhere**: the tutorial's DNA canister and Medkits, sdm_e34's Gas packs and
    Particle box and sdm_e13's OrgSen (the hooks of their pages), on main's build and the
    ticket's: every frame the same (`python tools/capture_diff.py frames`), and the pickup logs
    the same line for line.
  * **The magazine props stay** (the review round's build against the first round's, which took
    any function-type 0 item with no archetype): m01_a, `BF_TEST_GOTO=73.19,-12.83,73.19,-12.83,123`
    (Tex started on h_0a018211): the first round's took it at 0.00 s ("1x  of 1", no name), the
    fixed one takes nothing. m03_a, `"BF_TEST_WARP=2,me,-35.31,81.07,0,28"` (onto the pair
    h_f4ff62e4 / h_109bf747): the first round's took both at 2.07 s, the fixed one nothing.
    m04_a, `BF_TEST_GOTO=-204.63,-98.45,-204.63,-98.45,38` (Tex started on h_06ff46d0, by the
    squad's start): the first round's took it at 0.00 s, the fixed one nothing; the pile
    (`"BF_TEST_WARP=2,me,-126.29,128.05,0,2"`, and a GOTO there) is out of reach on both builds
    (above). All with `BF_PICKUP_LOG=1`.
  * **The radar**: `BF_MAP=e01 BF_TEST_HEALTH=5000 "BF_TEST_WARP=3,me,91.9,27.1,0,45;10,me,-109.4,-89.5,90,50;12,me,91.9,27.1,0,45"
    BF_RADAR_LOG=1 BF_PICKUP_LOG=1 BF_CAPTURE_FRAMES=240 BF_CAPTURE_EVERY=3`: h_eda1178e gives the
    briefcase contact 3 at 3.20 s (its "L" on the radar's rim from frame 129), h_00a4e197 gives
    h_e009b101 contact 3 at 9.73 s, the briefcase is taken at 10.13 s ("its radar-contact 3 is off
    the radar"). On the briefcase's spot (frame 177) the first round's build still has its dot in
    the radar's middle, the fixed one none; back at the proximity (frames 189-237) the first
    round's shows two "L"s on the rim, the fixed one only h_e009b101's.
  * `cargo test`: `a_mission_item_gives_itself` (the three items give themselves, e01's DNA
    canister is left to play_pickups.rs, the OrgSen pickup still gives its archetype, m03_a's
    class-type 0 magazine prop h_036ca696 gives nothing) and
    `a_mission_items_campaign_flag_is_added_when_taken` (FUN_0014a490's flag write: the briefcase's
    1 added to its campaign path, again on a second take, and nothing for database 1, amount 0 or
    an empty path).
  * **m03_c** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TEST_HEALTH=5000`,
    `BF_SCRIPT=m03_farcast_out,15.5` so the opening cutscene is skipped and the ending script can
    play, the warps and BF_TRIGGER_FIRE of [skills/kingman.md](../skills/kingman.md) "Verified"):
    the boss Kingman h_f1d64445 (spawned by h_1fa5db0d at 1.00 s) dies at 2.53 s and drops the
    briefcase at [136.49, 32.08, 35.61] at 2.47 s; Tex is warped onto it and at 3.60 s takes it
    (`tex took 1x Kingman's Briefcase of 1`), sets `missions/m03/h_0d4a7b37/state 0 -> 1`, and
    the capture's frame 060 shows "Kingman's Briefcase" in the feed. With the level's other
    living characters killed, the threshold-0 population h_048eefa7 answers true at 2.80 s (it
    answers false while any is alive); the associates objective h_e41bae21 (h_f0a17e4c), score
    +2000 (h_1295a948; +1200 at STANDARD) and the farcast ending follow, and the end screen is
    MISSION SUCCESSFUL 4 / 4, cash $16920 / $22860. The same run with the boss hit by a
    bioreactive hit (`BF_TEST_HURT=h_f1d64445,400:bio,2.5`, `BF_BIO_LOG=1`) vaporises him at
    2.47 s (`Edward Kingman vaporised ... bio 311.0 -> 0`), and he still drops the briefcase at
    [136.49, 32.08, 35.61]; Tex takes it at 3.60 s, sets the flag, and the mission ends the same
    way (MISSION SUCCESSFUL 4 / 4, $16920 / $22860).
