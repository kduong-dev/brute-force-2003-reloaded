*Part of [pickups/](README.md), the former page `pickups.md`.*

## DNA canisters (#228, #739)

* An item of group-type 9 (IG_DNA_CANNISTER, the IG_ name table 0x3be594): the tutorial's Confed
  Marine DNA h_f4933c12 (stringtable-name "Alien Technology Acquired!", display name
  h_1dd3a49d "Confed Marine DNA unlocked!") in the base building at (-62.5, 15.6, 18.8). A squad
  member within the walk-over's reach (above, 1.34 m across) takes it. #228 fitted the reach to
  take12 at 1.3 m, where the line came between Tex's feet at 1.41 m (295.30 s, no line at
  295.25) and 1.25 m (295.44 s, the line fading in at 295.5); the code's 1.34 is between them
  (#18). Its pickup sound plays, the line shows its display name, and it's gone for good (an
  unlock is once).
* Its PICKUP_OBJECT starts the tutorial's timer467 (4 s), whose pulse plays Bratton's
  dxud_ai_00060 (4.22 s) ([triggers.md](../triggers/object-events.md), "Object events").
* The end screen names it (`DnaFound`, play_endmenu.rs): the squad's inventory holds the
  canister in the game, and the end screen's DNA line (FUN_00108360) asks 0x83110 for the DNA
  found: the save's campaign/save-game/dna-archetype, else the first inventory item whose
  `<campaign-gameflag>` path (the canister's h_1d604469/characters/h_048b8580) is a game-options
  character's `gameflag-path` (h_f5a42d61's entries, FUN_00198b60), that entry's name (h_07f2f670:
  h_0ce3dafe "Confed Marine") then " DNA"; "No DNA Found" without one. Reloaded keeps the DNA
  canisters taken on the level and matches them the same way (`Game::option_characters`); the
  save's dna-archetype isn't kept (FUN_00083a50 writes it at a zone's end: not done, #741's notes,
  [../campaign.md](../campaign.md) "Not done").

### The unlock, kept per install (#739)

`src/bin/play_unlocks.rs`. A canister unlocks its character for deathmatch for good (where an unlock
counts: below, "Where an unlock counts", #740).

* **The flags**: common's default-global-gameflags.xmb, `unlocked/characters/<type>` (h_1d604469 /
  h_f2389f68), 26 bools: mp_tex, mp_flint, mp_brutus and mp_hawk true (the Brute Force squad), the
  16 canister characters and 6 cut types false. The game kept them in `t:\global-gameflags`, the
  console's own disk; Reloaded keeps them in the install file's `[global-gameflags]`
  ([../saves.md](../saves.md), `GlobalFlags`; the product owner's decision: per install, not per
  profile), only the ones that differ from the defaults:

  ```toml
  [global-gameflags]
  # only the flags that differ from the game's common/default-global-gameflags.xmb
  unlocked.characters.h_048b8580 = true
  ```
* **As Reloaded starts** (`unlocks::plugin`, right after the saves'): the defaults from common.tgz,
  then the install file's unlocks over them, read once into the `Unlocks` resource (the game read
  the file once, at its start: FUN_0007bef0, into the tree at session+0x64c). In the front end the
  plugin leaves them unread: its boot's thread reads the defaults with the rest of the data, and
  `unlocks::install` reads the file over them when the boot is done (#872, so a network folder that
  can't be reached doesn't hold the window up). No file, or a run with
  no saves folder (a test run without `BF_SAVES_DIR`): the defaults. A file that can't be read: the
  defaults, the game's "Unable to load unlocked character progress." on the console, and the run
  never writes that file (the store's rule), so its unlocks stay as they are and the run's pickups
  aren't kept.
* **At the pickup** (`Unlocks::picked`, from play_pickups.rs `take_pickups`): FUN_0014a490, for a
  character of a squad (every taker of the walk-over) and a type whose h_0bd1ac53 (+0x1cc) isn't 0,
  adds that amount to the type's flag: its `campaign-gameflag` path, in the install's tree for
  `gameflag-database` 1 (GFLAGDB_GLOBAL, FUN_00146370: the session's vt+0x214), written as the record
  keeps it (FUN_00077eb0: a bool true). Every canister has 1. So the character is unlocked in
  memory in the pickup's frame, as take11 of `todo/27-saving-progress/` shows (D1: the tutorial; the
  Confed Marine's unlock record goes 0 -> 1 in the pickup's own frame, about 6.35-6.64 s, and "Confed
  Marine DNA unlocked!" shows at about 6.7 s). Database 0 (the campaign slot's tree) isn't done here: of the types with
  an amount only m03_c's Kingman's Briefcase h_f81fabb7 (placed nowhere) and m08's h_1dcd723f (no flag
  path) are in it, and play_pickups.rs takes neither.
* **Kept at a zone's end and at a mission's end** (`Keep::save`): FUN_0007ba50 writes the tree, and
  its only callers are the session's zone end 0x7ed30 (from the level-over trigger's next-zone path at
  0x2080aa, in the frame its 0.5 s fade starts: play_mission.rs `frame`) and its mission end 0x7ec40
  (at the end of FUN_00106d10, a successful mission's results, as the end screen opens:
  play_endmenu.rs `build`). It writes the whole tree each time, changed or not. Not at the pickup, not
  at a restart (0x7ede0 doesn't call it), not at a quit or a failed mission: **a run stopped before
  either keeps nothing of its pickups**. In the game both calls follow the campaign save (S.vt+0x1f0,
  0x7ee90) and are made only when that wrote, and since #741 so are Reloaded's (`campaign_saves::zone_end`
  and `mission_end` first, [../campaign.md](../campaign.md) "Saved campaigns"): **a run started at a map
  (`BF_MAP`), which has no campaign of its own, keeps no unlocks**; a campaign from the front end does.
* **The map editor's test sessions** never reach either moment (play_mission.rs `editor_flow`), and
  a canister taken there unlocks nothing (Reloaded's own rule: a canister placed in the editor would
  otherwise unlock its character).

### Where an unlock counts (#740)

`Unlocks::locked` (S.vt+0x154, 0x7faf0: 2, locked, unless the character's flag reads true as a bool,
FUN_00077e40; a flag the tree hasn't is locked too) and play_multiplayer_menu.rs
([../menu.md](../menu.md), the match's screens):

* **JOIN DEATHMATCH's Select Character** (S.vt+0x158 in deathmatch asks it): a game character still
  locked has its portrait greyed under the padlock (FUN_000f0480), and A on it gives the error sound and
  "This character is locked." (FUN_000f2e40). By the defaults that is the sixteen past Tex, Flint,
  Brutus and Hawk. Squad deathmatch's Select Character doesn't ask (only "taken", FUN_0007fa90), nor
  does the campaign's JOIN (FUN_0007fba0).
* **SELECT SQUAD**: a squad with a member still locked (FUN_000f2d50: each of its four) is greyed under
  its team's padlock (FUN_000f0270), a team whose kept squad is locked opens on Brute Force (FUN_000f1e60),
  and A with either team's squad locked gives "Unlock all members to use squad." (FUN_000f4380).
  Reloaded's own squads by the game characters they seat (`own_seat_characters`: the presets' game
  types, each the game-options character with its select picture, and the V-Squad's Confed Marine).
* **Reloaded's own fourteen deathmatch characters** count as unlocked until they have canisters of their
  own (#848, the product owner's decision of 2026-12-19). With no defaults (common.tgz unreadable)
  nothing is locked (Reloaded's own rule: the game's would lock every character).
* **The character cheat** (#740, play_unlocks.rs `CharacterCheat`): S+0x5bc bit 5, which 0x7faf0 tests
  first (and FUN_000f2d50 for a squad), so with it every deathmatch character and squad is open on the
  versus pages, whatever the unlocks hold. SELECT PROFILE's A sets it to whether the profile taken is
  named GARNER (`h_f0068d51`, compared exactly; FUN_000f55b0 runs FUN_000f5510 at 0xf55f3 for every row:
  play_campaign_menus.rs `profile_input`), and on GARNER puts "Character cheat enabled!" (`h_e0f733fd`) on
  the status line for 4 s, not in a box (S.vt+0x78's +8, 0xff280, the pair "Unlock all members to use
  squad." uses), while the page goes on to SELECT CAMPAIGN as on any profile (todo/27-saving-progress/
  take22, take23: the line 0.08-0.14 s after the press, 4.00 s; S+0x5bc 0x07 to 0x27). It lasts through
  the menus and into deathmatch and squad deathmatch (take23: Select Character's characters in colour
  with no padlock; take24: SELECT SQUAD's squads open, A on to the join page), even past SELECT PROFILE
  browsed and left with B, until A takes another profile: DEFAULT, INVERTED, another made one, or New
  Profile's row (Y too), which has no profile (take25: the bit clear after A on DEFAULT, the padlock and
  "This character is locked." back). It is never saved (take25: a reset brings the byte back at its boot
  value), so Reloaded keeps it in memory alone, in no save and no setting: the next start has it off.
  A profile made as GARNER: Y on SELECT PROFILE (0xf66b0) runs the controller's A with the New Profile
  row, which has no name to check, and sets New Profile's flag [0x469a04] (0xf5613); PROFILE OPTIONS' A
  (Accept) leaves it, so SELECT PROFILE's return handler (0xf6700) checks the new profile at 0xf6732 and
  the cheat comes on, its line after "Saving..." (play_campaign_menus.rs `sheet_input`; the code's
  reading, not filmed), while its B (0x1060d0, the options controller's) clears the flag at 0x1060f6 and
  the return skips the check. Takes 18 and 19 typed GARNER and left PROFILE OPTIONS with B: nothing, one
  press short of take22's A on the row; and take18's SELECT PROFILE is the OPTIONS path's, the options
  controller's, which has no check (Reloaded's OPTIONS has no SELECT PROFILE). `BF_TEST_UNLOCK=all`
  opens every character for a run without it, as the bit does when set by hand (take20, take21).

### An unlocked character's canister is still there

* **The code** (0x14a2f0, the item update, at an item's first update: +0x1bc bit 0): with the session
  in play (vt+0x24, 0x806f0) **and the item in a holder** (+0x1b0 not 0, 0x14a32f-0x14a337) and a flag
  record found (FUN_00146370), the type's `gameflag-action` (the INV_GFA_ names at 0x3be504) removes the
  item: 1 SPAWN_ONLY_IF_NONZERO while the flag is 0, 2 SPAWN_ONLY_IF_ZERO once it isn't (0x14a33c-0x14a387).
  Every canister is action 2.
* **But a level's placed canister has no holder**: the item constructor FUN_00149f10 leaves +0x1b0 0,
  only a holder's set-item (0x14ad90, every holder vtable's +0x2c) sets it, and the walk-over takes only
  an item out of a holder (FUN_0011c170 wants +0x1b0 0). So an unlocked character's canister is **still
  there**, and can be taken again (its flag stays true). The gate is for the items in a character's
  starting inventory: m14_a's and m14_b's Flint carries h_eb58ff31 ("Tech Upgrade OrgSen!", a
  campaign-database action-2 item); Reloaded has no such inventories, so it removes nothing.
* **The footage agrees**: take12 of `todo/27-saving-progress/` (D2). The Confed Marine's unlock record
  was written 1 before the tutorial loaded (the poll reads 1 from its first frame). The canister itself
  is out of view (the camera is against the building's wall: only its green glow shows, at the bottom of
  the frame in the first seconds); **the pickup is what shows it was there**: Tex's walk takes it, and
  "Confed Marine DNA unlocked!" shows again (from about 5.8 s, with "3x Frag Grenades" under it, to about
  10.5 s), the record staying 1. **The caveat**: the unlock was set by a memory write, not
  by an earlier pickup and save; if the game kept an unlock somewhere else as well (the profile or the
  campaign), a really unlocked character's canister could behave differently. The designers' layout fits
  this too: Rescue Brutus' canister is placed in both of its zones at one spot, and there's a second
  Confed Marine (M03_c) and Militia (e23) canister.
* Reloaded leaves every placed canister as it is (play_pickups.rs `find_pickups`); `Unlocks::placed`
  only logs each one's flag (`BF_FLAG_LOG`) and what the gate would do with a held one.

### Every canister

From the level and objecttypes files (todo/27-saving-progress/leads.md §4.2): every canister type is
group-type 9, stringtable-name h_04cea5a2 "Alien Technology Acquired!", pickup-sound h_eccbe1de,
`gameflag-database` 1, `gameflag-action` 2, h_0bd1ac53 1, `campaign-gameflag` "h_1d604469 characters
<type>". 19 placements, 16 characters, one in every mission:

| Zone | Type | Position | Unlocks (type) | Squad |
|---|---|---|---|---|
| tutorial | h_f4933c12 | (-62.54, 15.62, 18.82) | Confed Marine (h_048b8580) | Ferguson Platoon |
| M01_a, M01_b | h_0a9a331d | (80.06, 85.50, -32.63), (80.26, 85.18, -32.63) | Feral Colonist (h_086bd9cc) | Feral Hunting Pack |
| E01 | h_13bbaa53 | (28.05, 41.58, -39.49) | Feral Outcast (h_e3a313c1) | Feral Hunting Pack |
| M02_a | h_1c5dd056 | (-235.52, 27.38, -93.38) | Seer Follower (h_ec4569c4) | Seer Coven |
| e05 | h_f3f1ec60 | (74.64, 40.76, -38.84) | Militia (h_055acb5f) | Ferguson Platoon |
| M03_c | h_f4933c12 | (61.47, 41.51, -0.15) | Confed Marine again | |
| E10 | h_1fcbdbbb | (-83.80, 18.42, 44.27) | Outcast Shaman (h_e973af9e); its line says "Feral Outcast DNA unlocked!" (h_1afed7c9, a slip in the data) | Feral Hunting Pack |
| M04_a | h_029a4a19 | (-164.54, 33.79, -58.82) | Seer Priest (h_1a552c2a) | Seer Coven |
| M05_b | h_e4dfa0fa | (-43.71, 103.14, 42.06) | Feral Shaman (h_f9170e8a) | Feral Hunting Pack |
| e16 | h_edd913ff | (20.97, 12.62, -96.35) | Gunthar Ghent (h_1dc1aa6d) | Ferguson Platoon |
| e23 | h_f3f1ec60 | (51.84, 20.50, 64.48) | Militia again | |
| M07_c | h_ec16031f | (-47.61, 62.27, 65.02), and the Shadoon's drop (`inventory-drop="h_ec16031f"`, not in Reloaded) | Shadoon (h_f1dead6f) | Seer Coven |
| e13 | h_fd29b81b | (-170.98, 24.69, 169.06) | Fire Hound (h_0c1886c0) | Seer Coven |
| M08_b | h_029465ce | (47.00, 29.54, -138.71) | McTavish (h_1e04e3d4) | Ferguson Platoon |
| M09_c | h_ec432392 | (-0.24, 8.51, 262.82) | Shrike Soldier (h_1afb57b7) | Shrike Raiders |
| e34 | h_e96e98d9 | (-71.82, 29.34, -3.59) | Shrike Heavy (h_1fd6ecfc) | Shrike Raiders |
| e40 | h_0506ab62 | (49.18, 39.10, -53.20) | Shrike Hound (h_18ce0512) | Shrike Raiders |
| m14_d | h_e76fe02b | (-59.21, 60.87, -27.98) | Hunter Lord (h_e49fda49) | Shrike Raiders |

### Test hooks

* `BF_FLAG_LOG=1` (play_flags.rs's flag log): as Reloaded starts, where the unlocks came from and the
  26 values (`unlocks:   unlocked/characters/h_048b8580 = true (the default false)` for one that
  differs); each canister of a level as its pickups are listed, with its flag and what 0x14a2f0's gate
  would do with a held one; each unlock at a pickup; each save at a zone's or a mission's end.
* `BF_TEST_UNLOCK=<type|all>[,<type>...]`: these characters unlocked as Reloaded starts, in memory, as a
  pickup would: a type's name hash (`h_048b8580`) or its flag's name (`mp_mutant`), or `all` (every
  character and squad open on the versus pages, #740). The next save keeps them in a run with a saves
  folder.
* [../saves.md](../saves.md)'s `BF_SAVES_DIR=<folder>` (a test run's only saves folder) and
  `BF_SAVE_LOG=1`.

```
unlocks: 26 flags, from the defaults (common's default-global-gameflags.xmb): no install file yet
unlocks:   unlocked/characters/mp_brutus = true
unlocks:   unlocked/characters/h_048b8580 = false
...
unlocks: the level's Alien Technology Acquired! h_ef649b0f (type h_f4933c12) at [-62.54, 15.62, 18.82] (gameflag-database 1, gameflag-action 2 SPAWN_ONLY_IF_ZERO, adds 1): unlocked/characters/h_048b8580 is false: it stays
t 1.60: flag unlocked/characters/h_048b8580 false -> true (FUN_0014a490: tex took Alien Technology Acquired!, adding 1)
t 14.07: unlocks saved at the mission's end (0x7ec40, from FUN_00106d10) (FUN_0007ba50): 1 of the unlock flags differ from the defaults: unlocked.characters.h_048b8580 = true
```

### Verified

* #228: `BF_MAP=tutorial BF_TRIGGER_LOG=1 BF_PICKUP_LOG=1 BF_TEST_GOTO=-58.9,21.26,-62.22,19.23
  "BF_TEST_PANEL=a,1;a,1;a,1;a,1"`, 120 frames at 15 fps: taken at 1.60 s (1.80 s before #331), PICKUP_OBJECT ->
  timer467 -> sound463 at 5.80 s; "Confed Marine DNA unlocked!" under Tex for 4 s, as take12's line
  (its place on the screen is the pickup lines' layout since #314): from frame 27 to 87 in #228's build
  (taken at 1.80 s), from frame 25 to 86 on main 19c1ae6 and #739's branch (the same frames; taken at
  1.60 s: the line fades in at frame 24, is whole from 25 to 85 and fades out over 86-92). With the objectives and the ending fired after
  it (`BF_MISSION_LOG=1 "BF_TRIGGER_FIRE=h_f0cac43d,10,2.5;h_065b02c7,10,2.6;h_065b02c7,10,2.7;h_065b02c7,10,2.8;h_f82e0ba6,ENTER_DETECTOR,4"`,
  380 frames): MISSION SUCCESSFUL at 14.07 s, "DNA Sequences Recovered" / "Confed Marine DNA"
  with the DNA icon at take12's place (frame 379 against take12 at 363 s).
* #739 (`BF_MUTE=1 BF_BACKGROUND=1`, the saves in a scratch folder by `BF_SAVES_DIR`):
  * the pickup recipe above with `BF_FLAG_LOG=1` and no saves folder: the 26 values at the start (from
    the defaults, "the run has no saves folder"), the canister's line (database 1, action 2, adds 1: the
    attributes read), `t 1.60: flag unlocked/characters/h_048b8580 false -> true`; its 120 frames against
    main 19c1ae6's with the same hooks: 0 differ (`capture_diff.py frames`); `BF_SCHEDULE_DUMP=1` of both
    (tutorial, 5 frames), grouped by schedule: 27 schedules, 745 lines, identical;
  * the same with an empty saves folder: the folder still empty after the run (a run stopped before a
    zone's or a mission's end keeps nothing);
  * the pickup and the ending recipe, 380 frames, an empty folder: `install.toml` written at 14.07 s, as
    MISSION SUCCESSFUL opens, holding `unlocked.characters.h_048b8580 = true` alone;
  * `BF_MAP=m01_a BF_TEST_GOTO=80.06,-30.5,80.06,-32.63,87
    BF_TRIGGER_FIRE="h_fd436c00,15,1.5;h_fd436c00,0,2;trigger_level_over315,15,2.5;trigger_level_over315,8,3"`,
    240 frames, an empty folder: the Feral Colonist canister taken at 1.27 s (`h_086bd9cc false -> true`),
    the file written at the zone's end, 3.13 s, as its fade starts, then m01_b: its canister (the same
    type, at one spot) logged "h_086bd9cc is true: it stays", and taken again;
  * the pickup recipe with the tutorial's saved file (the Confed Marine unlocked): "from the install
    file's", `h_048b8580 = true (the default false)`, the canister "is true: it stays (a held one would
    go ...)" and taken (`true -> true`) with its line, as in todo/27-saving-progress's take12 (frame
    30: "Confed Marine DNA unlocked!" over "3x Frag Grenades", Frag 6, as that take at 7.0 s); its 120
    frames the same as the run without the file (0 differ), the file not written;
  * every run above was made again on the last build (after todo/27-saving-progress's take12 settled
    the spawn rule): the same lines, times and files, and the same 0 differing frames;
  * since #741 the two map runs above that wrote `install.toml` (the tutorial's ending, m01_a's zone's
    end) write nothing: the campaign's save before the unlocks has nothing to write in a map's run.
    The same moments in a campaign started from the front end write it: the tutorial's success at
    14.07 s (`unlocked.characters.h_048b8580 = true`), then m01_a's zone's end at 3.13 s (with
    `h_086bd9cc`) in the next run ([../campaign.md](../campaign.md) "Verified");
  * `cargo build --bins` with no warning; `cargo test`: 189 library tests and 1407 of bf_play passed,
    play_unlocks.rs's 8 among them (the held items' gate's two actions, the pickup's add, the hook, the
    save and its read back, a file that can't be read left alone, no defaults, the game's 26 defaults).
* #740, where the unlocks count: the versus pages by the defaults and with `BF_TEST_UNLOCK=all`, against
  todo/27-saving-progress/'s takes 13-17, 20 and 21, and the character cheat against takes 22-25: GARNER
  made on ENTER NAME's keys in a scratch `BF_SAVES_DIR`, A on its row, the line up a frame after the
  press for 61 frames (4 s at the capture's 15 a second), the Confed Marine and the Ferguson Platoon
  open, then A on DEFAULT and the padlock and the refusal back; the saves folder after has no trace of
  the cheat; and a GARNER made and accepted on PROFILE OPTIONS, the line after "Saving..." (the code's
  path, not filmed) ([../menu.md](../menu.md) "How the locks were checked", its recipes); `cargo test`: 1670 of
  bf_play and 277 library tests passed, play_unlocks.rs's `the_locks` (the defaults' four open, a locked
  one, a type the tree hasn't, a pickup's unlock, `all`, no defaults) and `the_character_cheat` (GARNER
  exactly, any other name or none clears it, the locks open with it) among them.
