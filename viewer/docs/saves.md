# Saves (#738, the first ticket of the saving epic #27)

`src/bin/play_saves.rs`. The files that keep a player's progress from one run to the next: the store,
where its files are, how they are read and written, and the records the epic's later tickets keep in
them. **It has no screen, and nothing in the game saves through it yet**: the unlocks are #739's, the
campaigns #741's, the profiles #744's and their stats #745's. The research is in the git-ignored
`todo/27-saving-progress/leads.md`; the product owner's decisions of 2026-12-13 are in #738: the unlocks
are per install (1), the controller options move into profiles (2: #744 moves them), the saves are text
files beside settings.toml that hold only what differs from the defaults and a test run never reads or
writes them (3).

## The game's three stores, and Reloaded's files

| The game kept | Where | Reloaded's file | Record | Its defaults | Who writes it |
|---|---|---|---|---|---|
| the last campaign and profile (`last-campaign` h_0e0c0922, `last-profile` h_f4ba9112) | `t:\global-data`, the console's own disk (FUN_0007b8f0 reads it, 0x7b5f0 writes it) | `saves\install.toml`, `[global-data]` | `InstallSave` | none: written when set | #741, #744 |
| the characters unlocked for deathmatch, `unlocked/characters/<type>` (26 bools) | `t:\global-gameflags` (FUN_0007bef0 reads it, FUN_0007ba50 writes it) | `saves\install.toml`, `[global-gameflags]` | `InstallSave` | common/default-global-gameflags.xmb | #739 |
| a profile: its name, profile-id, built-in flag and options | a saved game on U:, its `profile` file (FUN_0007a7c0 reads it, 0x7df10 writes it) | `saves\profiles\<name>.toml`, `[player-profile]` | `ProfileSave` | DEFAULT's (common/profiles/profile-default.xmb) | #744 |
| a profile's campaign and deathmatch stats | the same saved game's `coop-playerstats` and `dm-playerstats` | the same file, sections of #745's (`[coop-playerstats]`, `[dm-playerstats]` proposed) | #745's | common/default-playerstats.xmb | #745 |
| a campaign: its whole flag tree (progress, the zone to resume at, the squad's slots, the cash, each mission's best and objectives) | a saved game on U:, its `campaign` file (0x7e570 copies the default flags there, 0x7f2c0 writes it, FUN_0007ab60 and 0x80790 read it); beside it `campaign_type.dat` (which campaign's data it plays), `package_name.dat` (a downloaded one's) and `saveimage.xbx` (the dashboard's icon) | `saves\campaigns\<name>.toml`, `[campaign]` and `[gameflags]` | `CampaignSave` | common/default-gameflags.xmb (`Game::default_flags`) | #741 |

The leads' table (§1.3) has the tree in a `gameflags` file and `campaign` as a copy of campaign-bf.xmb:
the code reads otherwise. `gameflags` (0x40dd1c, `gameflags%s` 0x40dd3c) is the tree's name in memory
(FUN_0007ab60, FUN_0007b4d0), and the file every reader and writer opens is `campaign` (0x40dd68): a new
campaign copies the file campaign-bf.xmb's root names (`default-gameflags`) to it.

DEFAULT and INVERTED are built in (common's two profile files, FUN_0007a400): never saved (0x7df10 refuses
them), so they have no file. A made profile may not take their names ("This name is reserved for default
profiles.", h_16613b37).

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
Windows `Bob` and `BOB`) can't both be saved: the second is refused, "A saved game by that name already
exists." (h_1d9bd84c). A file copied under another name is the copy's (its name is its file's); a file
whose name no save's name makes (a hand-made `x!.toml`) is said and left out.

The game's limits are kept: **30 made profiles** (32 with the two built-ins: FUN_0007aa00 counts the profiles
from 2 and takes one while the count is 31 or less) and **32 campaigns**. One more is refused ("You have
already created the maximum number of player profiles.", h_f8b6c887; "... campaigns.", h_0b883796); more on
the disk (put there by hand) gives the first by name, and the game's words once ("There are too many Player
Profiles.  Some will not be available for play.", h_12b9d417; h_e246282d for campaigns).

## What a file holds

Only what differs from its defaults, as settings.toml does. A flag tree is the records whose value isn't
the defaults file's, one `path = value` line each: the path is the records' names joined by `.`, each its
known name (`gameflags::name_of`) or `h_xxxxxxxx`; the value is `true` / `false`, a whole number (an int
record that holds a name hash may be written `h_xxxxxxxx` or as its unsigned number) or a number with its
decimal point. It is read back over a fresh copy of the defaults, as a new campaign's tree is a copy of
default-gameflags.xmb. (The game wrote the whole tree, FUN_0007bc40 reading it into a new one; here a
default the data changes reaches an old save, as settings.toml's defaults do.) The profile's options take
settings.toml's keys and words, each at DEFAULT's value written as a comment so a player sees the keys.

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
0x2383b0), a built-in's its file's (h_0a6de845, h_15a3164e).

The known names are the decoder's for the two trees' element names less its three collisions there
(h_1a98de0a is `difficulty-setting`, not `shadoon-look`; cash's h_088e0ce7 is `entry-4`, not
`control-terrorist`; medals' h_1efff050 isn't `arguments-drop`), the names recovered for #27 (`unlocked`,
`cash`, `mission-results`, `best-score`, `medals`, `missions`, `mp_mutant2`) and the missions' folders,
which are the missions' own names (`m00` for the tutorial h_e26b9b3e ... `m14` for The Anvil h_e0636e66,
recovered by hashing for this ticket). 113 of the trees' 221 element names are still unknown: they are
written `h_xxxxxxxx`, and a name recovered later reads back as the same hash (a reader takes either).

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
  h_1fc24bea for a profile or a campaign), and **this run never writes it**: it knows nothing of what the
  file holds, as settings.toml's rule has it, and as the game kept its global data (0x7b5f0 writes
  `t:\global-data` only once FUN_0007b710 has read it, session+0x5bd bit 3). Such a file is: a folder in its place, no permission, another
  program holding it open with no sharing (os error 32), a file of no `version` line (not a save file), of a
  later version (a later build may write its files another way), of a version that isn't a number, or of more
  than 1 MiB (a save is a few kB; reading its start would lose the rest at the next save). It isn't listed.
  `load` gives the reason as its error, so the caller takes the defaults. The game asked the player (A: revert
  to the defaults, B: go on without saving); `delete` is the A (FUN_0007bd70 deletes the file and starts
  from the defaults), and the save after it writes.
* UTF-16 (Notepad's "Unicode") is read and said, and written as UTF-8 at the next save (play_settings.rs
  `read_file`).

## Writing

The whole file at once, through a temporary file renamed over the old one (play_settings.rs
`write_atomically`), so a crash in the middle leaves the old file whole; a temporary file a crashed write
left (another process's, a minute old) goes before the file is next read. **A record writes only its own
sections, into the file as the disk has it at that moment**: a profile's options and #745's stats share a
file without either writing over the other, and a record made fresh and saved over an old file keeps that
file's later-build lines. A save to a file this run couldn't read, of an empty name ("Sorry, you cannot
create a saved file with an empty name.", h_06cd8112), of a built-in profile or a built-in's name, of a name
whose file holds another save, or one past the limits is refused (`save`'s error); a write the system
refuses is said.

The game wrote its files in place and signed them (`<file>.sig`, XCalculateSignature: FUN_00079130 makes it,
FUN_00079250 checks it, FUN_00079310 writes it); Reloaded's are text a player may edit, and aren't signed.

## Test runs never touch the saves

A run that leaves the player's folders alone (play_settings.rs `private_run`: a test run, which is a
capture, `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG`, any `BF_TEST_*`, `BF_MENU_*` or `BF_END_*`; a
`BF_EDITOR_*` hook; `BF_SETTINGS` set, so an agent's sound or input check with `BF_SETTINGS=none` too) has
**no saves folder** unless `BF_SAVES_DIR` names one: every call does nothing (`load` finds nothing, `list`
is empty, `save` and `delete` write nothing and are no error). `BF_SAVES_DIR=<folder>` is that folder in any
run; `BF_SAVES_DIR=none` is no folder in any run. The plugin adds no system: the schedules are the ones
Reloaded had without it.

## The API (for #739 to #745)

`Saves` is a resource (`ResMut<Saves>`), put in the app as Reloaded starts (`saves::plugin`, after the
settings). A kind of save is a `Kind` (`Install`, `Profile`, `Campaign`); a record is a `Record`.

```rust
impl Saves {
    /// the saves of a kind, by name, sorted in any case (Install: ["install"] when the file is there)
    pub fn list(&mut self, kind: Kind) -> Vec<String>;
    /// one save, read over its defaults: Ok(None) if there is none (or no folder), Err if it can't be read
    pub fn load<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String>;
    /// one save written: its record's sections, into the file as the disk has it
    pub fn save<R: Record>(&mut self, record: &R, defaults: &R::Defaults) -> Result<(), String>;
    /// one save's file deleted (allowed for a file this run couldn't read)
    pub fn delete(&mut self, kind: Kind, name: &str) -> Result<(), String>;
}
```

| Record | Kind | Defaults | Holds |
|---|---|---|---|
| `InstallSave` | `Install` (its name is `INSTALL`) | `GameFlags`: default-global-gameflags | `last_profile`, `last_campaign` (`Option<String>`), `flags` (the unlocks' tree) |
| `ProfileSave` | `Profile` | `()`: DEFAULT's options are `ProfileOptions::default()` | `name`, `id`, `built_in`, `options: ProfileOptions` (`aim_invert`, `look_sensitivity`, `trigger_setup`, `thumbstick_setup`, `vibration`, with settings.toml's types) |
| `CampaignSave` | `Campaign` | `GameFlags`: default-gameflags | `name`, `flags` (its whole tree) |

* **#739 (the unlocks)**: as Reloaded starts, `load::<InstallSave>(INSTALL, &global_defaults)`, or
  `InstallSave::new(&global_defaults)` for none or an error; `flags.set(&[h("unlocked"), h("characters"),
  type], FlagValue::Bool(true))` and `save` at a zone's or a mission's end (FUN_0007ba50's moments). The
  defaults tree isn't in `Game` yet: `SaveDefaults::load(data_dir)` reads it from common.tgz, or #739 adds it
  to `Game` beside `default_flags`.
* **#741 (campaigns)**: `CampaignSave::new(name, &game.default_flags)` for a new campaign, `save` at a zone's
  end (0x7f2c0), `list(Kind::Campaign)` for SELECT CAMPAIGN, `load` to resume, `delete`; the last one in
  `InstallSave::last_campaign`. More of a campaign's own values go in `[campaign]` (its `read` and `write`).
* **#744 (profiles)**: `ProfileSave::new(name)` (DEFAULT's options), `save` from PROFILE OPTIONS' A and the
  pause menu's AIMING (0x7df10's two callers), `list(Kind::Profile)` for SELECT PROFILE (the built-ins are
  `SaveDefaults::built_ins`, or `ProfileSave::from_record` on the two files), `delete` for its X; the move of
  the five options out of settings.toml is #744's.
* **#745 (stats)**: a record of its own, `impl Record for ProfileStats { const KIND: Kind = Kind::Profile;
  ... }`, whose `write` sets its sections with `SaveFile::set_section(name, lines, keep)` (`keep` keeps the
  lines it doesn't know) and whose `read` reads them with `SaveFile::section`; its section names go in
  `Kind::sections` (else a load says them as a later build's). Its stats are refused for a built-in
  ("Profile stats will not be saved for Default or Inverted profiles.", h_ec01474d).

`SaveDefaults::load(data_dir)` reads the defaults from common.tgz: `gameflags` (504 records),
`global_gameflags` (26 bools) and `built_ins` (DEFAULT and INVERTED, `ProfileSave::from_record`: the
profile-id, h_fc12cf66 the built-in flag, and FUN_001a3030's option attributes; the thumbstick's two bools as
Thumbstick Setup's four words).

## Test hooks

| Hook | Does |
|---|---|
| `BF_SAVES_DIR=<folder>` | the saves folder, in any run (a test run too); `none`: no folder in any run. Empty is unset |
| `BF_SAVE_LOG=1` | prints the folder (or why there is none), then each read, write, list and delete as it happens; and as Reloaded starts, the built-in profiles and every save the folder holds read over the game's defaults (`Saves::survey`; it writes nothing) |

```
saves: the saves folder is ...\t738dev/saves (the folder BF_SAVES_DIR names)
saves: the built-in profiles: "DEFAULT" (id h_0a6de845, built in): DEFAULT's options; "INVERTED" (id h_15a3164e, built in): aim_invert = true
saves: ...\install.toml, line 7: `later_key = 5`: no such key in this build (a later build's?): its line is kept as it is
saves: ...\install.toml, line 12: `unlocked.characters.mp_tex = maybe`: not true or false; the default stays
saves: ...\install.toml, line 13: `unlocked.characters.mp_someone_new = true`: no flag at that path in the defaults (a later build's?): its line is kept as it is
saves: read ...\install.toml: last profile "PLAYER001", last campaign "CAMP001"; 2 of the unlock flags differ from the defaults: unlocked.characters.h_048b8580 = true, unlocked.characters.mp_mutant = true
saves: Unable to load "LATER". ...\profiles\LATER.toml: version 2: a later build of Reloaded wrote it (this one reads 1); it is left as it is, and this run doesn't write it
saves: 1 profiles in ...\profiles: ["PLAYER001"]
saves: read ...\profiles\PLAYER001.toml: "PLAYER001" (id h_fa2befe5): aim_invert = true, look_sensitivity = 0.8, thumbstick_setup = "legacy"
saves: 1 campaigns in ...\campaigns: ["CAMP001"]
saves: read ...\campaigns\CAMP001.toml: "CAMP001": 4 of its flags differ from the defaults: campaign.h_f8ea029f = 3, campaign.difficulty-setting = 4, tex.h_03761692 = true, missions.m00.h_eaf792f4.state = 2
```

## How it was checked

Every run set `APPDATA` to a folder of the check's own (never the player's), `BF_MUTE=1 BF_BACKGROUND=1`,
`BF_DATA_DIR`, and `BF_SETTINGS=none` or a capture.

* **Build and tests**: `cargo build --bins` has no errors or warnings. `cargo test`: 190 library tests (2
  ignored) and 1367 of bf_play's (1 ignored) pass; new are `saves::tests` (16) and three in `gameflags`: the
  saves folder's rule in every kind of run; a test run without `BF_SAVES_DIR` (a capture, `BF_SETTINGS=none`,
  `BF_SAVES_DIR=none`) doesn't read the player's saves and its saves, lists and deletes leave them as they
  were; **the game's default-gameflags tree with every one of its 504 records changed** writes a line a
  record and reads back as it was, one change writes one line by its names, the defaults none; **the game's
  default-global-gameflags tree with all 26 changed** reads back, and the last names whatever they hold
  (quotes, `\`, a tab, `é`); what a later build wrote (a key before the first section, a key of a known
  section, a flag the defaults haven't, a section of its own) is said once and kept through a save, a second
  save writes the same text, and a record made fresh and saved over the file keeps them; the bad lines are
  said with their numbers and dropped at the save, 20 warnings then "and N more", lines alike one warning,
  each said once a run; a folder in the file's place, no version, a later version, a version that isn't a
  number and a file past 1 MiB are said once in the game's words, never written however often they are
  loaded or saved, not listed, and the game's A (delete, then save) works; on Windows a file held open with
  no sharing as it is read (os error 32) isn't written after the lock goes, and the next run reads it; a save
  leaves no temporary file, a stale one goes and a young one stays; a write the system refuses is said;
  profiles listed by name in any case, the name collisions, empty names, built-ins and their names refused in
  the game's words, `CON_.toml`, a copy's name, a file no name makes left out, delete; the limits (30
  profiles, 32 campaigns) and the "too many" words once; the options read back with settings.toml's words,
  DEFAULT's as comments, a hand edit's out-of-range sensitivity kept inside and said, and DEFAULT's options
  equal to settings.toml's defaults; the built-in profiles of the game's files; file names, words, comments
  and paths. The data-dependent tests fail, not skip, when `BF_DATA_DIR` names a folder without the data.
* **The binary reads the saves and writes nothing** (`BF_SAVES_DIR=<scratch>\saves BF_SAVE_LOG=1
  BF_MAP=sdm_e34 BF_CAPTURE=... BF_CAPTURE_FRAMES=5`, with a hand-made install file, two profiles, one of
  version 2, and a campaign): the log above; the folder's files, sizes and times are the same after the run.
* **A capture without the hook touches nothing** (`APPDATA=<fake>` holding a settings file and the same
  saves, `BF_MAP=sdm_e34 BF_CAPTURE=... BF_CAPTURE_FRAMES=5`, with and without `BF_SAVE_LOG=1`): the log says
  `saves: no saves folder (a test run: BF_CAPTURE is set, so the player's saves are left alone (BF_SAVES_DIR
  names a folder)): nothing is read or written`, and the fake folder's files, sizes and times are the same
  after both runs.
* **Main's frames and schedules**: `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1
  BF_CAPTURE_FRAMES=90` with main's build (`bf_play_bb9029a.exe`) and this one: `capture_diff.py frames`, 0 of
  90 differ. `BF_SCHEDULE_DUMP=1` of both, grouped by schedule (`grep ^SCHED | sort -s -k2,2`): the same 745
  lines.
* **Not checked in the binary**: a player's run (no test marker) finding `%APPDATA%\BruteForceReloaded\saves`
  by itself; such a run takes the window's focus (no `BF_BACKGROUND`), and the rule is the unit test's
  (`the_saves_folder`).
