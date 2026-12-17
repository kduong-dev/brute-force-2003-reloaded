*Part of [skills/](README.md).*

## Edward Kingman's briefcase (CSKILL_KINGMAN 5)

`src/bin/play_kingman.rs`, `bf/character.rs` (`KingmanSkill`), `bf/triggers.rs` (`Class::Population`),
`src/bin/play_triggers.rs` (`Triggers::population`), `src/bin/play_item_pickups.rs`
(`add_pickup_flag`). From default.xbe and the data; the draft is
`todo/drafts/done/npc-skill-kingman.md`.

### What the game does

* **The class is passive** (FUN_0013da10, vtable 0x39cea8; CSKILL_KINGMAN 5, the factory
  FUN_0012e590's arm). It has no toggle, no update, no drain and no name (the base's +0x4c is
  0x2bf0a0, which returns 0).
* **The block** is game-options-en.xml line 175: `<kingman h_0e13b0f0="h_f8474385"
  h_0f9c133e="h_f81fabb7"/>`. The parser FUN_0019e1f0 stores the hardpoint at settings +0x378
  (h_f8474385: the left hand, the support hand) and the item type at +0x37c (h_f81fabb7: m03_c's
  "Kingman's Briefcase", objecttypes-m03_c.xml line 5519).
* **The held briefcase**: the skill's item holder (+0x68, FUN_0014ac90) is at the hardpoint, and
  the skill's +0x5c (0x13da90) fills it with the item type when the character's inventory is made.
  The holder is the item-in-hand class (vtable 0x39cfe0): its +0x6c (0x13da00) names the item's
  hardpoint h_ea5e02f2 (`FOREGRIP`, off_hand_attach), which goes to the character's hardpoint
  h_f8474385 (SUPPORT_HAND, the left hand), so the item is mounted by it as a gun is by its
  trigger grip and the Molotov Mutant's bottle by its foregrip (docs/code-map/skills-and-stamina.md).
  The briefcase's model h_e957126c has that one hardpoint at [0.010, 0.269, -0.009] turned
  [0.782, -0.618, -0.065, -0.054] (x y z w; the data file stores w x y z): the handle at the top
  of the case.
* **The drop at death**: the skill's +0x70 (0x13db10), run by the ragdoll build and by the
  vaporise (FUN_001252b0), lets the item go and places it in the world at the hand, a pickup.
* **The mission** (m03_c, "The Lonesome Death of Edward Kingman"): both Kingman types
  h_ffdc629e (boss, its placed character h_e9462022 and its spawn copy h_f1d64445 from
  h_1fa5db0d) and h_edd069c5 (intro, removed by
  destroyer h_14455e36) have `<combat-skill skill-set="5" h_105c13aa="3" h_f2a2beb9="1.5">` with
  h_e78efbb2 false. The intro Kingman is removed, not killed, so only the boss drops the briefcase.
  Its pickup adds 1 to `missions/m03/h_0d4a7b37 state`, the secondary objective "Retrieve Edward
  Kingman's briefcase" (FUN_0014a490's campaign-gameflag write; objecttypes-m03_c.xml line 5543).
* **The population trigger** (class h_f7db632b, vtable 0x395b88, parser FUN_0020b350, constructor
  0x20b620, handler 0x20b3c0): enabled OPERATE counts the world's living characters, leaving out
  those in a player-controlled squad when h_e053c159 (+0x44, true by the constructor) is set, and
  sends TRUE when that count is at most h_f8246c0e (+0x40, 0 by the constructor), else FALSE, with
  its own id and the event's subject and data. m03_c has 15 (thresholds 50 and 0, all +0x44 true).
  After Kingman's death, `kill-kingman` starts a 0.3 s timer whose pulse operates the threshold-0
  population h_048eefa7: TRUE (no other living character) clears the associates objective and
  starts the dialog whose FINISHED enables the farcast ending; FALSE sounds and waits 3 s in a loop. The boss drop and this handler
  are both needed for m03_c to reach its ending: without either the mission stalls.
* **The pickup's flag read**: the gamevar h_12999c4f reads the briefcase flag; with the associates
  cleared, score h_f4f3003a adds +1000 and the briefcase's own gamevar arm scores +2000
  (h_1295a948), then the dialog's FINISHED enables the farcast proximity detector h_06fa1008
  and spawns its pad effect h_fb8a2ddf (h_ec644288, at [128.39, 31.35, 2.96]); entering the pad
  plays m03_farcast_out, whose level-over h_06acfcb9 ends the mission.

### What Reloaded does

* `KingmanSkill` reads the `<kingman>` block (defaults item h_f81fabb7, hardpoint h_f8474385).
  `effect_skills` gives skill-set 5 to `play_kingman::kind`, a passive `SkillKind`: `toggle` is
  `Toggle::Refused`, `holder_item` is the briefcase, and `died` marks `Skill::dropped` once.
* `load_case` loads the briefcase's model once per map (item archetype h_e957126c via
  `Game::object_meshes` and `WeaponModel::load`), keeping its `FOREGRIP` hardpoint (`Case::grip`),
  `show_case` attaches its parts to the left-hand joint at hardpoint h_f8474385 with the model's
  `FOREGRIP` lined up with it (`Hardpoint::mount`), as the Molotov bottle is mounted while the
  holder keeps the item, and `drop_case` spawns it as a late `inventory-object` pickup
  (`LatePickup`, `Placed { tag: inventory-object, kind: h_f81fabb7 }`) where the hand was at the
  last posed frame. A missing model still spawns the pickup root, so it can be taken.
* `item_pickups::add_pickup_flag` adds `ItemType::flag_amount` (h_0bd1ac53, 1) to the item's
  `campaign-gameflag` path when the database is 0 and the taker is in a squad (`take_items`).
* `play_triggers::Triggers::population` implements 0x20b3c0. `Triggers::living` and
  `living_other` count the living player and squad characters (and without the player-controlled
  squad: `!in_squad`) each frame before the updates. OPERATE sends TRUE/FALSE with the trigger's
  id and the event's subject and data, then counts the entry; other actions are the base's.
* `play_power_blade::carried` now requires Hawk's skill-set (4), so Kingman's holder item is not
  taken for the Power Blade.

### Test hooks

`BF_SKILL_LOG=1` prints the briefcase model loaded, its hardpoint, the left-hand attach and the
drop. `BF_TRIGGER_LOG=1` prints each population count and its answer. `BF_PICKUP_LOG=1` prints
the take, `BF_FLAG_LOG=1` the campaign flag write. `BF_TEST_HURT=<name>,<amount>:bio,<s>` deals
a bioreactive (type 3) hit; `BF_BIO_LOG=1` prints the vaporise.

### Verified

* **Held orientation**: `BF_SKILL_LOG=1` prints the briefcase's hardpoint h_ea5e02f2 at
  [0.010, 0.269, -0.009] turned [0.782, -0.618, -0.065, -0.054] (x y z w). In m03_c with
  `BF_TEST_GIVE_SKILL=5` (Tex carries it) and `BF_VIEW_AT` 1.5 m from his left hand
  (`BF_MAP=m03_c BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SCRIPT=m03_farcast_out,15.5
  BF_TEST_GIVE_SKILL=5 "BF_TEST_WARP=0.2,me,135.17,36.96,0,31.2"
  BF_VIEW_AT=134.0,32.3,36.0,-132.4,-13.8`), the capture shows the case hanging by its handle
  from the hand, the body below it. Before the fix the model's origin sat at the hand and the
  case pointed off along the hand's frame. The drop at [136.49, 32.08, 35.61] at 2.47 s is
  unchanged.
* **Unit tests**: `bf_viewer` `a_population_trigger_keeps_its_threshold_and_squad_skip`,
  `the_kingman_block_is_the_shipped_one`; `bf_play` `a_population_trigger_counts_the_living_characters`,
  `a_mission_items_campaign_flag_is_added_when_taken`,
  `the_kingman_skill_is_passive_and_marks_the_drop_at_death`.
* **Live m03_c run** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TEST_HEALTH=5000`,
  `BF_SCRIPT=m03_farcast_out,15.5` to skip the opening cutscene while allowing the ending script,
  `"BF_TEST_WARP=0.2,me,135.17,36.96,0,31.2;3.5,me,136.49,35.61,0,31.2;15.5,me,128.43,2.88,0,31.4"`,
  `BF_TRIGGER_FIRE=h_1fa5db0d,USER_SIGNAL1,1`, and `BF_TEST_HURT` at 2.5-6.5 s on
  `h_f1d64445` (the boss) and the level's other living characters `h_03d00432 h_12893bf4
  h_0b5a73ac h_04ead6a5 h_03505dc1 h_115e3ced h_0c44edb8 h_e09104a6 h_12465281 h_0d8b879d`):
  - `BF_SKILL_LOG`: `kingman: the briefcase h_f81fabb7: 1 meshes` at load; the boss h_f1d64445
    spawns at 1.00 s and the briefcase is in his left hand (hardpoint h_f8474385) at 1.13 s.
  - At 2.47 s his death drops it at [136.49, 32.08, 35.61] (`drops the briefcase h_f81fabb7`);
    DESTROYED at 2.53 s sets the kill-kingman flag (h_1da857ec state 1).
  - Population h_048eefa7 at 2.80 s (threshold 0, skip squad): with the others living it answered
    false (run with the others alive: 4 living, false; h_10edd104 at 8.93 s: 10 living, false);
    with none living outside the squad it answered true.
  - At 3.60 s the pickup `tex took 1x Kingman's Briefcase of 1` sets
    `missions/m03/h_0d4a7b37/state 0 -> 1 (FUN_0014a490: tex took h_f81fabb7, adding 1)`;
    the 15 fps capture's frame 060 shows "Kingman's Briefcase" in the pickup feed.
  - At 6.07 s h_04e84ee0's TRUE branch: h_f4f3003a +1000 (600 at STANDARD), h_f0a17e4c sets
    h_e41bae21 state 1 (the associates objective), h_12999c4f true on the briefcase flag ->
    h_1295a948 +2000 (1200 at STANDARD), radar h_1fd41e5b contact 2, dialog h_fb909e5e.
  - At 11.73 s the dialog's FINISHED enables detector_prox171 and spawns the farcast pad
    h_fb8a2ddf at [128.39, 31.35, 2.96]; at 15.67 s ENTER_DETECTOR makes h_028f9ea6 play
    m03_farcast_out (9.009 s); at 24.33 s its level-over trigger fires (`the mission is over`);
    at 25.40 s the end screen is MISSION SUCCESSFUL, objectives 4 / 4, cash $16920 / $22860
    (captured frame 510). The briefcase drop and flag are both needed for this end.
  - In a run with `BF_SCRIPT=off` (which disables every script, including m03_farcast_out) the
    same drop, pickup, flag, population and +2000 score happen, but the farcast script reports
    `not played (BF_SCRIPT=off)`; the opening cutscene alone keeps the cutscene bit's no-damage
    rule, so BF_TEST_HURT does not kill Kingman until it ends.
* **Bioreactive kill** (same run with `BF_TEST_HURT=h_f1d64445,400:bio,2.5` and `BF_BIO_LOG=1`,
  the other hits unchanged): the boss takes the type-3 hit at 2.53 s. `BF_BIO_LOG` prints `Edward
  Kingman vaporised at [136.43, 32.20, 35.95], max HP 311, bio 311.0 -> 0, killer none`, and
  `BF_SKILL_LOG` prints `drops the briefcase h_f81fabb7 at [136.49, 32.08, 35.61]` (that log
  line's clock is the character's, 2.47 s). The pickup at 3.60 s sets
  `missions/m03/h_0d4a7b37/state 0 -> 1`, the population h_048eefa7 answers true, score
  h_1295a948 adds +2000, the farcast pad enables, and the end screen is MISSION SUCCESSFUL,
  objectives 4 / 4, cash $16920 / $22860.

### Not done

* The briefcase's rest pose and physics after the drop are `LatePickup`'s shared pickup seating
  (the same as other loose pickups), not a game-specific fall.
* The intro Kingman's remove leaves no pickup (as the game's destroyer does).
