# Saves (#738, the first ticket of the saving epic #27)

`src/bin/play_saves.rs`. The files that keep a player's progress from one run to the next: the store,
where its files are, how they are read and written, and the records the epic's later tickets keep in
them. **It has no screen.** The DNA unlocks save through it (#739, `src/bin/play_unlocks.rs`:
[pickups/dna-canisters.md](pickups/dna-canisters.md)), and so do the campaigns (#741,
`src/bin/play_campaign_saves.rs` and the front end's `play_campaign_menus.rs`: [campaign.md](campaign.md)
"Saved campaigns"); the profiles are #744's and their stats #745's. The research is in the git-ignored
`todo/27-saving-progress/leads.md`; the product owner's decisions of 2026-12-13 are in #738: the unlocks
are per install (1), the controller options move into profiles (2: #744 moves them), the saves are text
files beside settings.toml that hold only what differs from the defaults and a test run never reads or
writes them (3).

## The game's three stores, and Reloaded's files

| The game kept | Where | Reloaded's file | Record | Its defaults | Who writes it |
|---|---|---|---|---|---|
| the last campaign and profile (`last-campaign` h_0e0c0922, `last-profile` h_f4ba9112) | `t:\global-data`, the console's own disk (FUN_0007b8f0 reads it; 0x7b5f0 writes it, at START on a join page, FUN_00102210, and at AUDIO PREFERENCES' A, FUN_00105170) | `saves\install.toml`, `[global-data]` | `GlobalData` | none: written when set | #741 (done: START saves the last campaign, and the built-in profile taken as the last profile), #743 (RESUME LAST reads it), #744 (a made profile) |
| the characters unlocked for deathmatch, `unlocked/characters/<type>` (26 bools) | `t:\global-gameflags` (FUN_0007bef0 reads it; FUN_0007ba50 writes it, at a zone's end, 0x7ed30, and a mission's, 0x7ec40) | `saves\install.toml`, `[global-gameflags]` | `GlobalFlags` | common/default-global-gameflags.xmb | #739 (done: play_unlocks.rs reads it once as Reloaded starts and saves it at a zone's and a mission's end) |
| a profile: its name, profile-id, built-in flag and options | a saved game on U:, its `profile` file (0x7dbc0 makes it, FUN_0007a7c0 reads it, 0x7df10 writes it) | `saves\profiles\<name>.toml`, `[player-profile]` | `ProfileSave` | DEFAULT's (common/profiles/profile-default.xmb) | #744 |
| a profile's campaign and deathmatch stats | the same saved game's `coop-playerstats` and `dm-playerstats` | the same file, sections of #745's (`[coop-playerstats]`, `[dm-playerstats]` proposed) | #745's | common/default-playerstats.xmb | #745 |
| a campaign: its whole flag tree (progress, the zone to resume at, the squad's slots, the cash, each mission's best and objectives) | a saved game on U:, its `campaign` file (0x7e570 makes it, copying the default flags there; 0x7f2c0 writes it; FUN_0007ab60 and 0x80790 read it); beside it `campaign_type.dat` (which campaign's data it plays), `package_name.dat` (a downloaded one's) and `saveimage.xbx` (the dashboard's icon) | `saves\campaigns\<name>.toml`, `[campaign]` and `[gameflags]` | `CampaignSave` | common/default-gameflags.xmb (`Game::default_flags`) | #741 (done: made at ENTER NAME's DONE, saved at START, a zone's end and a mission's end, listed, read and deleted on SELECT CAMPAIGN) |

The install file has a record for each of its two sections, as the game had a file and a saver for each:
each record writes only its own section, so a ticket holding a copy of one never undoes what another saved
in the other (the last campaign saved at START, the unlocks at a zone's end).

The leads' table (§1.3) has the tree in a `gameflags` file and `campaign` as a copy of campaign-bf.xmb:
the code reads otherwise. The file every reader and writer opens is `campaign` (0x40dd68): a new campaign
copies the file campaign-bf.xmb's root names (`default-gameflags`) to it. `gameflags` (0x40dd1c;
`gameflags%s` 0x40dd3c beside it) names the tree's **schema**, common's schemas/gameflags.xsb, which
FUN_00077fb0 loads before a campaign's tree is read (FUN_0007ab60; FUN_0007b4d0 for each campaign type's
tree at the session's start): no file of the save.

DEFAULT and INVERTED are built in (common's two profile files, FUN_0007a400): never saved (0x7df10 refuses
them), so they have no file. A made profile may not take their names, in any case ("This name is reserved
for default profiles.", h_16613b37), nor may a campaign (FUN_0007f4b0 refuses them too: the saved games
share one set of names). A file named for one, put there by hand (`profiles\DEFAULT.toml`,
`inverted.toml`), is said once and left out of the list and the loads, as a file no name makes is. A file
of another name that holds one is that file's save by the copy rule (a file's name is its own, [The
folder](#the-folder)): `PLAYER003.toml` holding `name = "Default"` is listed and loaded as `PLAYER003`.

## The folder

```
%APPDATA%\BruteForceReloaded\
    settings.toml
    saves\
        install.toml
        profiles\PLAYER001.toml ...
        campaigns\CAMP001.toml ...
```

`saves` under the settings file's folder (play_settings.rs `user_folder`: `$XDG_CONFIG_HOME` or
`~/.config` elsewhere), so a clean build doesn't lose it. One file a save: listing, writing and deleting
a save is one file's affair, done whole. A save's file name is its name with every character but letters,
digits, spaces, `_` and `-` made `_`, 60 at most, and `_` after a name Windows keeps for a device
(`CON_.toml`): the map files' rule (`file_stem`; play_editor_maps.rs `file_name`). The name itself is kept
in the file (`name = "..."`), so `x?` lists as `x?`. Two names that make one file name (`x?` and `x!`; on
Windows `Bob` and `BOB`) can't both be made: the second's `create` finds the file there and is refused, "A
saved game by that name already exists." (h_1d9bd84c), as the game's CREATE_NEW is. Where file names keep
their case (Linux), `Bob` and `BOB` are two files, and their profiles share a profile-id (`profile_id`:
the name hash is the same in any case). A file copied under another name is the copy's (its name is its
file's); a file whose name no save's name makes (a hand-made `x!.toml`) is said and left out.

The game's limits are kept: **30 made profiles** (32 with the two built-ins: FUN_0007aa00 counts the profiles
from 2 and takes one while the count is 31 or less) and **32 campaigns**. One more is refused at its
`create` ("You have already created the maximum number of player profiles.", h_f8b6c887; "... campaigns.",
h_0b883796). Only the saves that read count, as FUN_0007aa00 counts only the ones it loads: a file that
can't be read takes no place. More on the disk (put there by hand) gives the first by name, with the game's
words among the list's messages ("There are too many Player Profiles.  Some will not be available for
play.", h_12b9d417; h_e246282d for campaigns), said once on the console.

## What a file holds

Only what differs from its defaults, as settings.toml does. A flag tree is the records whose value isn't
the defaults file's, one `path = value` line each: the path is the records' names joined by `.`, each its
known name (`gameflags::name_of`) or `h_xxxxxxxx`; the value is `true` / `false`, a whole number (an int
record that holds a name hash may be written `h_xxxxxxxx` or as its unsigned number) or a number with its
decimal point. It is read back over a fresh copy of the defaults, as a new campaign's tree is a copy of
default-gameflags.xmb. (The game wrote the whole tree, FUN_0007bc40 reading it into a new one; here a
default the data changes reaches an old save, as settings.toml's defaults do.) The profile's options take
settings.toml's keys and words, each at DEFAULT's value written as a comment so a player sees the keys. A
later build should keep to what this one reads, one-line values and plain `[section]`s: this build keeps a
line it doesn't know as it is, but a multi-line string or array would read as broken lines (said, and
dropped at its section's next save), and `[[x]]` as `[x]`.

```toml
# Brute Force Reloaded: a campaign, its name and its flags: ... (the header says how to edit it)

version = 1

[campaign]
name = "CAMP001"

[gameflags]
# only the flags that differ from the game's common/default-gameflags.xmb
campaign.h_f8ea029f = 3
campaign.difficulty-setting = 4
tex.h_03761692 = true
missions.m00.h_eaf792f4.state = 2
```

```toml
version = 1

[global-data]
last_profile = "PLAYER001"
last_campaign = "CAMP001"

[global-gameflags]
# only the flags that differ from the game's common/default-global-gameflags.xmb
unlocked.characters.mp_mutant = true
unlocked.characters.h_048b8580 = true
```

```toml
version = 1

[player-profile]
name = "PLAYER001"
aim_invert = true
# look_sensitivity = 0.5
# trigger_setup = "default"
thumbstick_setup = "legacy"
# vibration = true
```

`last_profile` is a made profile's name, or `DEFAULT` / `INVERTED` (the built-ins' names: a made profile
can't have them). The game kept the profile's id (the global data's +8); a made profile's id here is
Reloaded's own, the name hash of its file's name (`profile_id`; the game hashed its saved game's path,
FUN_002383b0, the hash `bf::hash::h` is), a built-in's its file's (h_0a6de845, h_15a3164e).

The known names are mostly the decoder's (tools/xmb_names.txt) for the two trees' element names, `missions`,
`max-score` and the missions' folders `e01`, `m02` ... `m14` among them (a folder is its mission's own name:
`m14` for The Anvil h_e0636e66), less its three collisions there (h_1a98de0a is `difficulty-setting`, not
`shadoon-look`; cash's h_088e0ce7 is `entry-4`, not `control-terrorist`; medals' h_1efff050 isn't
`arguments-drop`). The names file hasn't the rest: `unlocked`, `cash`, `mission-results`, `best-score`,
`medals` and `mp_mutant2`, recovered for #27; the folders `m00` (the tutorial, h_e26b9b3e) and `m01`,
recovered by hashing for this ticket; the cut roster's `mp_edward_kingman` and `mp_subversive_marine`
(bf/character_class.rs). **104 of the trees' 220 element names are still unknown**: they are written
`h_xxxxxxxx`, and a name recovered later reads back as the same hash (a reader takes either).

## Reading

The text is the part of TOML the saves need, read by the module itself as play_settings.rs reads its own: a
`version = 1` line, `[section]` lines, `key = value` lines, `#` comments, numbers, `true` / `false` and quoted
words (a TOML reader reads the files too). A path's names may be written in any case, between `.` or `/`;
keys are found in any case, `-` and `_` alike.

* **A line that doesn't read keeps its value's default and is said**, naming the file and the line (the
  first 20 of a file, then "and N more"; lines alike are one), and the next save drops it: a value that
  isn't its record's type, a path to a folder of flags, a path with an empty name, a line that isn't
  `key = value`, a section line without its `]`. Of a key written twice the later line is the one read.
* **A key, a flag or a section this build doesn't know** (a later build's) is said and **kept**: written
  back as it was, its comment too (settings.toml's `Extra` rule).
* Each warning is said **once a run**, however often its file is read (its key leaves out the line's
  number, so a kept line a save moved isn't said again).
* **A file that is there but can't be read** is said once, in the game's words where they fit ("Unable to
  load unlocked character progress." h_0e57e2bf for the install file; "Unable to load "PLAYER001"."
  h_1fc24bea for a profile or a campaign). **When a load can't read it, this run never writes it**, whatever
  read it well before (a list, the survey, the install file's other record's load), and so when a list
  can't at the run's first read of it: the run knows nothing of what the file holds, as settings.toml's
  rule has it, and as the game kept its global data (0x7b5f0 writes `t:\global-data` only once FUN_0007b710
  has read it at the session's start, session+0x5bd bit 3). Such a file is: a folder in its place, no
  permission, another program holding it open with no sharing (os error 32), a file of no `version` line
  (not a save file), of a later version (a later build may write its files another way), of a version that
  isn't a number, or of more than 1 MiB (a save is a few kB; reading its start would lose the rest at the
  next save). It isn't listed: the list's messages hold the game's words for it, for a screen to show as
  the game's message box. `load` gives the reason as its error: **a caller may play on from the defaults**
  (the game's B: go on without saving), **and that run never saves over the file** (each `save` is
  refused). `delete` is the game's A (FUN_0007bd70 deletes the file and starts from the defaults), and a
  `create` after it writes (the install file's `save`). The marks are by the file's name in any case (`Bob`
  and `BOB` are one file on Windows).
* **A save's own read that fails, and a list's after the file's first** (another program holding it for a
  moment), give the reason and mark nothing: the save is refused with it, the list leaves the file out with
  its message, and a later save may write. (A load's failure marks the file whenever it comes: its caller
  may have taken the defaults in its place.)
* UTF-16 (Notepad's "Unicode") is read and said, and written as UTF-8 at the next save (play_settings.rs
  `read_file`).

## Writing

**`create` makes a new save, `save` writes one that is there**, as the game did: CREATE_NEW at a new
profile (0x7dbc0) and a new campaign (0x7e570, FUN_0007f4b0), OPEN_EXISTING at a profile's save (0x7df10)
and a campaign's (FUN_0007f4b0, then 0x7f2c0). A `create` is refused when the file is there, whatever it
holds, a file the run couldn't read too ("A saved game by that name already exists.", h_1d9bd84c: New
Campaign never writes over a campaign of its name), and for one past the limits. A `save` of a profile or a
campaign whose file isn't there is refused and makes nothing, so a record of a part of a file (#745's stats)
never makes one; the install file is made by its first `save`, as the console's T: files were made from
their defaults at its start (FUN_00079080). The game's two other words for a taken name, "Profile name
already exists." (h_fdfa4989, 0x7dcf3) and "A campaign with this name already exists." (h_f4931d0c,
0x7e626), follow a CREATE_NEW that succeeded, when the new saved game already holds its `profile` or
`campaign`. A saved game just made holds neither; the one folder that isn't a saved game, System Link
co-op's z:\syslinkcoop\ (FUN_0007f4b0 gives that campaign no saved game), is emptied first (FUN_0007f410 at
0x7f563 deletes its files), so the campaign's check finds a file only when that wipe failed. A player
making a save of a taken name never meets them, and Reloaded has none.

The whole file at once, through a temporary file renamed over the old one (play_settings.rs
`write_atomically`), so a crash in the middle leaves the old file whole; a temporary file a crashed write
left (another process's, a minute old) goes before the file is next read. **A record writes only its own
sections, into the file as the disk has it at that moment**, the other sections' lines and comments as they
are: the install file's two records, a profile's options and #745's stats share a file without either
writing over the other, and a record made fresh and saved over an old file keeps that file's later-build
lines. A record's own section is written again whole, its comments its own (one a player put there goes).

Refused, with the game's words where it has them (each the call's error, for #741's and #744's screens to
show): at both, a built-in profile, a built-in's name, an empty name ("Sorry, you cannot create a saved file
with an empty name.", h_06cd8112); at a save, a file a load of this run couldn't read (or a list at its
first read), a file that can't be read now (its reason), a file that holds another save's name
(h_1d9bd84c). A write the system refuses is said.

The game wrote its files in place and signed them (`<file>.sig`, XCalculateSignature: FUN_00079130 makes it,
FUN_00079250 checks it, FUN_00079310 writes it); Reloaded's are text a player may edit, and aren't signed.

## Test runs never touch the saves

A run that leaves the player's folders alone (play_settings.rs `private_run`: a test run, which is a
capture, `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG`, any `BF_TEST_*`, `BF_MENU_*` or `BF_END_*`; a
`BF_EDITOR_*` hook; `BF_SETTINGS` set, so an agent's sound or input check with `BF_SETTINGS=none` too) has
**no saves folder** unless `BF_SAVES_DIR` names one: every call does nothing (`load` finds nothing, `list`
is empty, `create`, `save` and `delete` write nothing and are no error). `BF_SAVES_DIR=<folder>` is that folder in any
run; `BF_SAVES_DIR=none` is no folder in any run. The plugin adds no system: the schedules are the ones
Reloaded had without it.

## The API (for #739 to #745)

`Saves` is a resource (`ResMut<Saves>`), put in the app as Reloaded starts (`saves::plugin`, after the
settings). A kind of save is a `Kind` (`Install`, `Profile`, `Campaign`); a record is a `Record`.

```rust
impl Saves {
    /// the saves of a kind, by name, sorted in any case (Install: ["install"] when the file is there and
    /// reads), with the game's messages for what it can't take
    pub fn list(&mut self, kind: Kind) -> Listing;
    /// one save, read over its defaults: Ok(None) if there is none (or no folder, or a built-in's name),
    /// Err if it can't be read, and then this run never writes that file (its saves are refused)
    pub fn load<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String>;
    /// a new save's file (CREATE_NEW): refused if the file is there, or one past the limit
    pub fn create<R: Record>(&mut self, record: &R, defaults: &R::Defaults) -> Result<(), String>;
    /// one save written (OPEN_EXISTING): its record's sections, into the file as the disk has it; refused
    /// if a profile's or a campaign's file isn't there (the install file is made)
    pub fn save<R: Record>(&mut self, record: &R, defaults: &R::Defaults) -> Result<(), String>;
    /// one save's file deleted (allowed for a file this run couldn't read)
    pub fn delete(&mut self, kind: Kind, name: &str) -> Result<(), String>;
}

pub struct Listing {
    /// the saves, by name, at most the game's limit
    pub names: Vec<String>,
    /// the game's words, for a screen's message boxes (the game's queue at session+0x6b8):
    /// "Unable to load "CAMP002".", "There are too many Player Profiles. ..."
    pub messages: Vec<String>,
}
```

Every error is the game's words where it has them (`create`'s "A saved game by that name already exists.",
"You have already created the maximum number of player profiles.", "This name is reserved for default
profiles." ...), else Reloaded's reason: a screen shows it as it is.

| Record | Kind | Defaults | Holds |
|---|---|---|---|
| `GlobalData` | `Install` (its name is `INSTALL`) | `()` | `last_profile`, `last_campaign` (`Option<String>`): `[global-data]` |
| `GlobalFlags` | `Install` (its name is `INSTALL`) | `GameFlags`: default-global-gameflags | `flags` (the unlocks' tree): `[global-gameflags]` |
| `ProfileSave` | `Profile` | `()`: DEFAULT's options are `ProfileOptions::default()` | `name`, `id`, `built_in`, `options: ProfileOptions` (`aim_invert`, `look_sensitivity`, `trigger_setup`, `thumbstick_setup`, `vibration`, with settings.toml's types) |
| `CampaignSave` | `Campaign` | `GameFlags`: default-gameflags | `name`, `flags` (its whole tree) |

* **#739 (the unlocks), done** (`play_unlocks.rs`, [pickups/dna-canisters.md](pickups/dna-canisters.md)):
  as Reloaded starts (`unlocks::plugin`, right after `saves::plugin`), `SaveDefaults::unlocks(data_dir)`
  (default-global-gameflags alone, from common.tgz), then `load::<GlobalFlags>(INSTALL, &defaults)` once, or
  `GlobalFlags::new(&defaults)` for none or an error, into the `Unlocks` resource. **After an error the run
  plays on from the defaults but never saves over the file**: each `save` is refused, so that run's unlocks
  aren't kept and the file's are. A pickup writes its flag in memory (`Unlocks::picked`, FUN_0014a490), and
  `unlocks::Keep::save` (a system parameter: `ResMut<Saves>` and the unlocks) saves at a zone's end
  (play_mission.rs `frame`) and a mission's (play_endmenu.rs `build`): FUN_0007ba50's two moments, the
  whole tree each time; the first save makes the file. In the game both follow the campaign save and are
  made only when it wrote: since #741 so are Reloaded's (`Keep::save` returns whether it wrote, for its
  "Saving..." line; `Keep::saves` lends the store to the campaign's save before it), so **a run started at
  a map (BF_MAP), which has no campaign of its own, keeps no unlocks**: the front end's campaigns do.
* **#741 (campaigns), done** (`play_campaign_saves.rs`, `play_campaign_menus.rs`; [campaign.md](campaign.md)
  "Saved campaigns", [menu.md](menu.md)): ENTER NAME's DONE `create`s the campaign
  (`create_named(Kind::Campaign, ..)`: `CampaignSave::new(name, &default_flags)`, 0x7e570; its error, the
  game's words, in the message box; a helper #744's profiles can take with `Kind::Profile`); SELECT
  CAMPAIGN `list(Kind::Campaign)`s as it opens (its `names` the rows, its `messages` as message boxes,
  each once a run: `CampaignSaves::told`), `load`s the campaign A takes (over default-gameflags) and
  `delete`s the one X's question is accepted for; the campaign is `save`d at START (0x7ede0), a zone's
  end (0x7ed30) and a mission's end (0x7ec40), each after the session's 0x7e9b0 set its progress and its
  zone to resume at (refused for a campaign whose file has gone: OPEN_EXISTING). The `GlobalData` is
  loaded once as Reloaded starts (`campaign_saves::plugin`, after `unlocks::plugin`, into the
  `CampaignSaves` resource; the defaults for none or an error), and START sets its `last_campaign` (and
  `last_profile`, the built-in taken) and `save`s it (0x7b5f0, from FUN_00102210), as the game kept the
  record it read at its start (session+0x590, FUN_0007b710) and 0x7b5f0 writes that one (0x86480 on
  session+0x590, 0x7b6ad): a `load` at every START would read the file each time, and one read that met
  a passing lock (another program holding the file for a moment) would mark the install file, so that no
  save of it would write for the rest of the run, neither the `GlobalData` nor #739's unlocks. A zone's
  and a mission's end reach the store through `unlocks::Keep::saves` (one `ResMut<Saves>` a system). More
  of a campaign's own values would go in `[campaign]` (its `read` and `write`).
* **#744 (profiles)**: ENTER NAME's DONE: `create(&ProfileSave::new(name), &())` (0x7dbc0; DEFAULT's
  options); `save` from PROFILE OPTIONS' A and the OPTIONS screen's AIMING row (its Gameplay tab:
  Reloaded's one AIMING since #760, [settings.md](settings.md)), where the game's 0x7df10 had its two
  callers, PROFILE OPTIONS' A (FUN_00105110) and its pause menu's AIMING (FUN_000f7960);
  `list(Kind::Profile)` for SELECT PROFILE (the built-ins are `SaveDefaults::built_ins`, or
  `ProfileSave::from_record` on the two files: FUN_00101a30 lists them when asked, then the made ones, then
  "New Profile"), `delete` for its X; the last one in `GlobalData::last_profile`. The move of the five
  options out of settings.toml is #744's.
* **#745 (stats)**: a record of its own, `impl Record for ProfileStats { const KIND: Kind = Kind::Profile;
  ... }`, only saved (the profile's file is #744's `create`: a save of a profile never made is refused and
  makes nothing), whose `write` sets its sections with `SaveFile::set_section(name, lines, keep)` (`keep`
  keeps the lines it doesn't know) and whose `read` reads them with `SaveFile::section` and
  `Section::lines`; its section names go in `Kind::sections` (else a load says them as a later build's). A
  tree of its own (`<characters/>` grows as they are played) reads with `read_flags`, writes with
  `changed_flags` or `flag_section` and keeps what it doesn't know with `kept_flag`, its words with `quote`
  and `text_value` (all `pub(crate)`). Its stats are refused for a built-in ("Profile stats will not be saved
  for Default or Inverted profiles.", h_ec01474d).

`SaveDefaults::load(data_dir)` reads the defaults from common.tgz: `gameflags` (504 records),
`global_gameflags` (26 bools) and `built_ins` (DEFAULT and INVERTED, `ProfileSave::from_record`: the
profile-id, h_fc12cf66 the built-in flag, and FUN_001a3030's option attributes; the thumbstick's two bools as
Thumbstick Setup's four words). `SaveDefaults::unlocks(data_dir)` reads `global_gameflags` alone (#739's
start).

## Test hooks

| Hook | Does |
|---|---|
| `BF_SAVES_DIR=<folder>` | the saves folder, in any run (a test run too); `none`: no folder in any run. Empty is unset |
| `BF_SAVE_LOG=1` | prints the folder (or why there is none), then each read, write, list, create, refusal and delete as it happens; and as Reloaded starts, the built-in profiles and every save the folder holds read over the game's defaults (`Saves::survey`). The survey changes nothing: it writes nothing, and leaves a stale temporary file in the folder for the next read outside it, which removes it |

```
saves: the saves folder is ...\t738dev/saves (the folder BF_SAVES_DIR names)
saves: the built-in profiles: "DEFAULT" (id h_0a6de845, built in): DEFAULT's options; "INVERTED" (id h_15a3164e, built in): aim_invert = true
saves: ...\install.toml, line 7: `later_key = 5`: no such key in this build (a later build's?): its line is kept as it is
saves: read ...\install.toml: last profile "PLAYER001", last campaign "CAMP001"
saves: ...\install.toml, line 12: `unlocked.characters.mp_tex = maybe`: not true or false; the default stays
saves: ...\install.toml, line 13: `unlocked.characters.mp_someone_new = true`: no flag at that path in the defaults (a later build's?): its line is kept as it is
saves: read ...\install.toml: 2 of the unlock flags differ from the defaults: unlocked.characters.h_048b8580 = true, unlocked.characters.mp_mutant = true
saves: Unable to load "LATER". ...\profiles\LATER.toml: version 2: a later build of Reloaded wrote it (this one reads 1); it is left as it is, and this run doesn't write it
saves: 1 profiles in ...\profiles: ["PLAYER001"]; the messages for a screen: ["Unable to load \"LATER\"."]
saves: read ...\profiles\PLAYER001.toml: "PLAYER001" (id h_fa2befe5): aim_invert = true, look_sensitivity = 0.8, thumbstick_setup = "legacy"
saves: 1 campaigns in ...\campaigns: ["CAMP001"]
saves: read ...\campaigns\CAMP001.toml: "CAMP001": 4 of its flags differ from the defaults: campaign.h_f8ea029f = 3, campaign.difficulty-setting = 4, tex.h_03761692 = true, missions.m00.h_eaf792f4.state = 2
```

A folder with a hand-made `profiles\DEFAULT.toml`, a `profiles\inverted.toml` holding `name = "INVERTED"`, a
`profiles\PLAYER003.toml` holding `name = "Default"` (its file's name holds: the copy rule) and a
`campaigns\Default.toml`:

```
saves: ...\profiles\DEFAULT.toml: "This name is reserved for default profiles." A made profile can't have a built-in profile's name; it is left out
saves: ...\profiles\inverted.toml: "This name is reserved for default profiles." A made profile can't have a built-in profile's name; it is left out
saves: 2 profiles in ...\profiles: ["P1", "PLAYER003"]
saves: read ...\profiles\P1.toml: "P1" (id h_15b26b33): vibration = false
saves: read ...\profiles\PLAYER003.toml: "PLAYER003" (id h_e8258ec9): DEFAULT's options
saves: ...\campaigns\Default.toml: "This name is reserved for default profiles." A made campaign can't have a built-in profile's name; it is left out
saves: 0 campaigns in ...\campaigns
```

## How it was checked

Every run set `APPDATA` to a folder of the check's own (never the player's), `BF_MUTE=1 BF_BACKGROUND=1`,
`BF_DATA_DIR`, and `BF_SETTINGS=none` or a capture.

* **Build and tests**: `cargo build --bins` has no errors or warnings. `cargo test`: 189 library tests (2
  ignored) and 1392 of bf_play's (1 ignored) pass, with main's #760 and #214 merged in; new are
  `saves::tests` (22) and three in `gameflags`: the saves folder's rule in every kind of run; a test run
  without `BF_SAVES_DIR` (a capture, `BF_SETTINGS=none`,
  `BF_SAVES_DIR=none`) doesn't read the player's saves and its creates, saves, lists and deletes leave them as
  they were; **the game's default-gameflags tree with every one of its 504 records changed** writes a line a
  record and reads back as it was, one change writes one line by its names, the defaults none; **the game's
  default-global-gameflags tree with all 26 changed** reads back, and the last names whatever they hold
  (quotes, `\`, a tab, `é`); **the install file's two records** each write only their own section, so a save
  from a copy read before the other's change doesn't undo it, and the install file is never created, only
  saved; what a later build wrote (a key before the first section, a key of a known section, a flag the
  defaults haven't, a section of its own) is said once and kept through a save, a second save writes the
  same text, a record made fresh and saved over the file keeps them, and another section's comment stays
  while its own goes when its record writes it; the bad lines are said with their numbers and dropped at the
  save, 20 warnings then "and N more", lines alike one warning, each said once a run; a folder in the file's
  place, no version, a later version, a version that isn't a number and a file past 1 MiB are said once in
  the game's words, never written however often they are loaded or saved, refused by a create as any file
  there is, not listed but among the list's messages, and the game's A (delete, then create) works; on
  Windows a file held open with no sharing as it is first read (os error 32) isn't written after the lock
  goes, and the next run reads it; **a load that fails after a good read** (the list reads a profile, the
  load after it finds the file held; the install file's `GlobalData` load, then its `GlobalFlags` load held)
  marks the file: the save of the defaults after the lock goes is refused, the file is as it was, and the
  next run reads it; **a save's own read that fails** (the file held as it saves), and a list's after it,
  refuse that save with the reason and mark nothing, and the save after the lock goes writes; the marks are
  by the file's name in any case (`camp.toml` listed, `CAMP` loaded and saved: one mark, one message); a
  save leaves no temporary file, a stale one goes and a young one stays, but not in the survey (the next
  read removes it); a write the system refuses is said; profiles made and listed by name in any case; **a
  create of a file there** (`bravo`, on Windows `BRAVO`, `x!` beside `x?`) refused with h_1d9bd84c, **a save
  of a profile never made** refused with nothing made; empty names, built-ins and their names refused in
  the game's words, `CON_.toml`, a copy's name, a file no name makes left out, delete; **a hand-made
  `DEFAULT.toml` and an `inverted.toml` holding `INVERTED`** left out of the list and the loads, said once
  each, left as they are, and no create of a profile or a campaign of the name, while `PLAYER003.toml`
  holding `name = "Default"` is listed and loaded as `PLAYER003`; the limits (30 profiles, 32 campaigns) at
  a create, the "too many" words among the list's messages and once on the console, and a file that can't
  be read taking no place; the options read back with settings.toml's words, DEFAULT's as comments, a hand
  edit's out-of-range sensitivity kept inside and said, and DEFAULT's options equal to settings.toml's
  defaults; the built-in profiles of the game's files, never made or saved; file names (`???` is `___`),
  words, comments and paths. The data-dependent tests fail, not skip, when `BF_DATA_DIR` names a folder
  without the data.
* **The binary reads the saves and writes nothing** (`BF_SAVES_DIR=<scratch>\saves BF_SAVE_LOG=1
  BF_MAP=sdm_e34 BF_CAPTURE=... BF_CAPTURE_FRAMES=5`, with a hand-made install file, two profiles, one of
  version 2, and a campaign): the log above; the folder's files, sizes and times are the same after the run.
  The same with the folder of built-in names above, a stale temporary file beside `P1.toml` too: each
  file named for a built-in said once and left out, `PLAYER003` listed and read, and the folder (the
  temporary file too) the same after the run.
* **A capture without the hook touches nothing** (`APPDATA=<fake>` holding a settings file and the same
  saves, `BF_MAP=sdm_e34 BF_CAPTURE=... BF_CAPTURE_FRAMES=5`, with and without `BF_SAVE_LOG=1`): the log says
  `saves: no saves folder, so nothing is read or written: BF_CAPTURE is set, so this run leaves the player's
  saves alone, and BF_SAVES_DIR names no folder`, and the fake folder's files, sizes and times are the same
  after both runs.
* **Main's frames and schedules** (#738's first round; the later rounds changed no system):
  `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=90` with main's build
  (`bf_play_bb9029a.exe`) and this one: `capture_diff.py frames`, 0 of 90 differ (again at the second
  round, against `bf_play_f4ed30d.exe`, and with main's #760 and #214 merged in, against
  `bf_play_533e93f.exe`). `BF_SCHEDULE_DUMP=1` of both, grouped by schedule (`grep ^SCHED | sort -s
  -k2,2`): the same 745 lines (the first round).
* **Not checked in the binary**: a player's run (no test marker) finding `%APPDATA%\BruteForceReloaded\saves`
  by itself; such a run takes the window's focus (no `BF_BACKGROUND`), and the rule is the unit test's
  (`the_saves_folder`).
* **#739's unlocks** (the first saves the game makes through the store): the runs and tests are in
  [pickups/dna-canisters.md](pickups/dna-canisters.md), "Verified": a pickup with a scratch saves folder and
  no end writes nothing; the tutorial's success writes `install.toml` at 14.07 s and m01_a's zone's end at
  3.13 s, each holding the one unlock; the next run reads it ("from the install file's").
  Since #741 those two runs, started at the map (`BF_MAP`), write nothing: the unlocks wait on the
  campaign's save, which a map's run hasn't; the same moments in a campaign from the front end write
  it (#741's runs, below).
* **#741's campaigns**: the runs are in [campaign.md](campaign.md) "Verified", each on a scratch folder
  the run before left (`BF_SAVES_DIR`, `BF_SAVE_LOG=1`): DONE makes `campaigns\CAMP001.toml` ("0 of its
  flags differ"), START saves it (the progress and the zone) and `install.toml`'s `[global-data]`; the
  next run's survey and SELECT CAMPAIGN read both, the tutorial's end and m01_a's zone's end save the
  campaign and then the unlocks, and a run resuming at m01_b saves at START the very file it read; X
  and A delete a campaign's file; a file of a later version is the list's message box and is never
  written, and a create of its name is refused (h_1d9bd84c). With no saves folder the front end's and
  the tutorial's captures are main's, frame for frame, but for the LOADING cover's length, which
  follows the pipelines' (campaign.md's checks). `cargo test`, with main's #762 and #769 merged in:
  197 library tests (2 ignored) and 1414 of bf_play's (1 ignored), among them `campaign_saves::tests`
  (the default name, the level a save starts at), `bf::campaign`'s days and zones, and the list
  window's.
