# Saves (#738, the first ticket of the saving epic #27)

`src/bin/play_saves.rs`. The files that keep a player's progress from one run to the next: the store,
where its files are, how they are read and written, and the records the epic's later tickets keep in
them. **It has no screen.** The DNA unlocks save through it (#739, `src/bin/play_unlocks.rs`:
[pickups/dna-canisters.md](pickups/dna-canisters.md)), and so do the player profiles (#744, "Player
profiles" below, `play_profiles.rs`) and the campaigns (#741, `src/bin/play_campaign_saves.rs` and the
front end's `play_campaign_menus.rs`: [campaign.md](campaign.md) "Saved campaigns") and the profiles'
stats (#745, `play_profile_stats.rs`: "Profile stats" below). The research is in the git-ignored
`todo/27-saving-progress/leads.md`; the product owner's decisions of 2026-12-13 are in #738: the unlocks
are per install (1), the controller options move into profiles (2: #744 moves them), the saves are text
files beside settings.toml that hold only what differs from the defaults and a test run never reads or
writes them (3).

## The game's three stores, and Reloaded's files

| The game kept | Where | Reloaded's file | Record | Its defaults | Who writes it |
|---|---|---|---|---|---|
| the last campaign and profile (`last-campaign` h_0e0c0922, `last-profile` h_f4ba9112) | `t:\global-data`, the console's own disk (FUN_0007b8f0 reads it; 0x7b5f0 writes it, at START on a join page, FUN_00102210, and at AUDIO PREFERENCES' A, FUN_00105170) | `saves\install.toml`, `[global-data]` | `GlobalData` | none: written when set | #741 (done: START saves the last campaign, and the built-in profile taken as the last profile), #743 (RESUME LAST reads it), #744 (a made profile) |
| the characters unlocked for deathmatch, `unlocked/characters/<type>` (26 bools) | `t:\global-gameflags` (FUN_0007bef0 reads it; FUN_0007ba50 writes it, at a zone's end, 0x7ed30, and a mission's, 0x7ec40) | `saves\install.toml`, `[global-gameflags]` | `GlobalFlags` | common/default-global-gameflags.xmb | #739 (done: play_unlocks.rs reads it once as Reloaded starts and saves it at a zone's and a mission's end) |
| (none: the console read its disc) | | `saves\install.toml`, `[game-files]` | `GameFiles` (#801) | none: the game's files in `game` beside the exe | #801 (the first-run setup writes the folder it copies into as the copy starts, when it isn't `game` beside the exe, and OPTIONS' Game Folder when its copy is whole; bf_play reads it as it starts, `start`, before anything looks for the game's files and before `--import`, which writes there: [setup.md](setup.md)) |
| a profile: its name, profile-id, built-in flag and options | a saved game on U:, its `profile` file (0x7dbc0 makes it, FUN_0007a7c0 reads it, 0x7df10 writes it) | `saves\profiles\<name>.toml`, `[player-profile]` | `ProfileSave` | DEFAULT's (common/profiles/profile-default.xmb) | #744 |
| a profile's campaign and deathmatch stats | the same saved game's `coop-playerstats` and `dm-playerstats` (0x7dbc0 makes them from default-playerstats; 0x7d6e0 adds a game's and writes one; 0x7d5b0 and 0x7d480 read them for SELECT PROFILE's panel) | the same file, `[coop-playerstats]` and `[dm-playerstats]` | `ProfileStats` (`NewProfile` at a new profile) | common/default-playerstats.xmb: zeros | #745 (done: made with the profile, added to after every game, shown on SELECT PROFILE: "Profile stats" below) |
| a campaign: its whole flag tree (progress, the zone to resume at, the squad's slots, the cash, each mission's best and objectives) | a saved game on U:, its `campaign` file (0x7e570 makes it, copying the default flags there; 0x7f2c0 writes it; FUN_0007ab60 and 0x80790 read it); beside it `campaign_type.dat` (which campaign's data it plays), `package_name.dat` (a downloaded one's) and `saveimage.xbx` (the dashboard's icon) | `saves\campaigns\<name>.toml`, `[campaign]` and `[gameflags]` | `CampaignSave` | common/default-gameflags.xmb (`Game::default_flags`) | #741 (done: made at ENTER NAME's DONE, saved at START, a zone's end and a mission's end, listed, read and deleted on SELECT CAMPAIGN); #231 (done: a zone's end writes the squad's slots and store, and a later zone restores them) |

The install file has a record for each of its sections, as the game had a file and a saver for each of
the first two (the third, `[game-files]`, is Reloaded's own: #801's, where the first-run setup put the
game's files): each record writes only its own section, so a ticket holding a copy of one never undoes
what another saved in another (the last campaign saved at START, the unlocks at a zone's end, the folder
at the setup's copy).

The leads' table (§1.3) has the tree in a `gameflags` file and `campaign` as a copy of campaign-bf.xmb:
the code reads otherwise. The file every reader and writer opens is `campaign` (0x40dd68): a new campaign
copies the file campaign-bf.xmb's root names (`default-gameflags`) to it. `gameflags` (0x40dd1c;
`gameflags%s` 0x40dd3c beside it) names the tree's **schema**, common's schemas/gameflags.xsb, which
FUN_00077fb0 loads before a campaign's tree is read (FUN_0007ab60; FUN_0007b4d0 for each campaign type's
tree at the session's start): no file of the save.

DEFAULT and INVERTED are built in (common's two profile files, FUN_0007a400): never saved (0x7df10 refuses
them), so they have no file. A made profile may not take their names, in any case ("This name is reserved
for default profiles.", h_16613b37), nor may a campaign (FUN_0007f4b0 refuses them too: the saved games
share one set of names). Nor may one kind take a name the other has (#774): the game's profiles and
campaigns are all saved games on u:\, whose XCreateSaveGame refuses a name either has, so New Profile
and New Campaign alike refuse one in the game's words (h_1d9bd84c), whatever its case (`Kind::shares_names_with`,
compared by the files' names as below). A file named for one, put there by hand (`profiles\DEFAULT.toml`,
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
saved game by that name already exists." (h_1d9bd84c), as the game's CREATE_NEW is; a profile and a campaign
can't both take one either, the `create` of either looking in both folders (#774, a file that can't be read
taking its name all the same). Where file names keep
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

[game-files]
folder = "D:\\Games\\Brute Force"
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
  permission, another program holding it open with no sharing past the retries (below), a file of no
  `version` line (not a save file), of a later version (a later build may write its files another way), of a
  version that isn't a number, or of more than 1 MiB (a save is a few kB; reading its start would lose the
  rest at the next save). It isn't listed: the list's messages hold the game's words for it, for a screen to
  show as the game's message box. `load` gives the reason as its error: **a caller may play on from the
  defaults** (the game's B: go on without saving), **and that run never saves over the file** (each `save`
  is refused). `delete` is the game's A (FUN_0007bd70 deletes the file and starts from the defaults), and a
  `create` after it writes (the install file's `save`). The marks are by the file's name in any case (`Bob`
  and `BOB` are one file on Windows).
* **A save's own read that fails, and a list's after the file's first** (another program holding it for a
  moment), mark nothing: the save is refused in plain words ("The profile's save file is damaged or can't be
  read, so it isn't saved."; the path and reason on the console), the list leaves the file out with its
  message, and a later save may write. (A load's failure marks the file whenever it comes: its caller
  may have taken the defaults in its place. A lock under `load_unless_locked`, below, is the one
  exception.)
* **A lock another program holds for a moment** (#860: a backup tool, an antivirus scan, a sync client;
  Windows' sharing and lock violations, os errors 32 and 33, Windows only) is read again up to 3 more times,
  25 ms apart (`LOCK_RETRIES`, `LOCK_WAIT`: Reloaded's own, not measured). One that outlasts them is said
  like any other failure, and marks the file only for `load`, whose caller may take the defaults. A list's
  read marks nothing (the file is left out, and nothing of it is taken), and nor does `load_unless_locked`,
  for a caller that never plays on from the defaults:
  * `Profiles::start` (play_profiles.rs): the profile is left out of SELECT PROFILE for the run, so nothing
    of it is written;
  * `add_world` (play_profile_stats.rs, the stats after a game): nothing is added or written, and the next
    game's save may add;
  * `ProfilePanel::select` (play_profile_stats.rs, SELECT PROFILE's panel): it shows zeros, which are never
    saved;
  * `type_state` (play_campaign_menus.rs): RESUME LAST stays off;
  * SELECT CAMPAIGN's A (play_campaign_menus.rs): "Unable to load ..." in the box, and A again once the
    lock has gone reads it.

  The other `load`s take the defaults: the install file's three records (`start`, the game files' folder;
  `saves::plugin`, the last profile and campaign; `Unlocks::new`, the unlocks), so an install file held past
  the retries as Reloaded starts is never written that run, as before #860.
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
first read), a file that can't be read now, a file that holds another save's name (h_1d9bd84c). A write the
system refuses is said.

**What a screen says of a profile's or a campaign's file** (#771: `shown_reason`, Reloaded's own words, no
path, short enough for the refusal box): "The profile's save file is missing, so it isn't saved.", "... is
damaged or can't be read, so it isn't saved.", "... couldn't be written." and, at a delete, "... couldn't be
deleted." (the campaign's the same). The console has the file's path and why. The install file's errors keep
both, as only the first-run setup shows them.

The game wrote its files in place and signed them (`<file>.sig`, XCalculateSignature: FUN_00079130 makes it,
FUN_00079250 checks it, FUN_00079310 writes it); Reloaded's are text a player may edit, and aren't signed.

## Test runs never touch the saves

A run that leaves the player's folders alone (play_settings.rs `private_run`: a test run, which is a
capture, `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG`, any `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` or `BF_RESULTS_*`; a
`BF_EDITOR_*` hook; `BF_SETTINGS` set, so an agent's sound or input check with `BF_SETTINGS=none` too) has
**no saves folder** unless `BF_SAVES_DIR` names one: every call does nothing (`load` finds nothing, `list`
is empty, `create`, `save` and `delete` write nothing and are no error). `BF_SAVES_DIR=<folder>` is that folder in any
run; `BF_SAVES_DIR=none` is no folder in any run. The plugin adds no system: the schedules are the ones
Reloaded had without it. So a test run's first-run setup notes its folder nowhere unless `BF_SAVES_DIR` is
set (its folder holds for that run only, and its last page says so; #801), and a test run never reads a
player's `[game-files]`.

## The API (for #739 to #745)

`Saves` is a resource (`ResMut<Saves>`), put in the app as Reloaded starts (`saves::plugin`, after the
settings). A kind of save is a `Kind` (`Install`, `Profile`, `Campaign`); a record is a `Record`.

```rust
impl Saves {
    /// the saves of a kind, by name, sorted in any case (Install: ["install"] when the file is there and
    /// reads), with the game's messages for what it can't take
    pub fn list(&mut self, kind: Kind) -> Listing;
    /// one save, read over its defaults: Ok(None) if there is none (or no folder, or a built-in's name),
    /// Err if it can't be read, and then this run never writes that file (its saves are refused), a lock
    /// past the retries too: for a caller that may take the defaults in its place
    pub fn load<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String>;
    /// `load`, but a lock past the retries marks nothing, so a later save may write: only for a caller
    /// that never plays on from the defaults ("Reading")
    pub fn load_unless_locked<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String>;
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
| `CampaignSave` | `Campaign` | `GameFlags`: default-gameflags | `name`, `flags` (its whole tree), `last_character` (`Option<u32>`, `[campaign] last_character`, Reloaded's own) |

* **#739 (the unlocks), done** (`play_unlocks.rs`, [pickups/dna-canisters.md](pickups/dna-canisters.md)):
  as Reloaded starts (`unlocks::plugin`, right after `saves::plugin`; in the front end once its boot has read
  common.tgz, the boot's thread reading the defaults and `unlocks::install` the file over them, #872),
  `SaveDefaults::unlocks(data_dir)` (default-global-gameflags alone, from common.tgz), then `load::<GlobalFlags>(INSTALL, &defaults)` once, or
  `GlobalFlags::new(&defaults)` for none or an error, into the `Unlocks` resource. **After an error (a lock
  past the retries too: `load`, "Reading") the run plays on from the defaults but never saves over the file**:
  each `save` is refused, so that run's unlocks aren't kept and the file's are. A pickup writes its flag in
  memory (`Unlocks::picked`, FUN_0014a490), and
  `unlocks::Keep::save` (a system parameter: `ResMut<Saves>` and the unlocks) saves at a zone's end
  (play_mission.rs `frame`) and a mission's (play_endmenu.rs `build`): FUN_0007ba50's two moments, the
  whole tree each time; the first save makes the file. In the game both follow the campaign save and are
  made only when it wrote: since #741 so are Reloaded's (`Keep::save` returns whether it wrote, for its
  "Saving..." line; `Keep::saves` lends the store to the campaign's save before it), so **a run started at
  a map (BF_MAP), which has no campaign of its own, keeps no unlocks**: the front end's campaigns do.
* **#741 (campaigns), done** (`play_campaign_saves.rs`, `play_campaign_menus.rs`; [campaign.md](campaign.md)
  "Saved campaigns", [menu.md](menu.md)): ENTER NAME's DONE `create`s the campaign
  (`CampaignSave::new(name, &default_flags)`, 0x7e570) after #744's `name_refusal(Kind::Campaign, ..)`; a
  refusal's words in the message box (`words_id`); SELECT CAMPAIGN `list(Kind::Campaign)`s as it opens (its
  `names` the rows, its `messages` in the message box, each once a run: `CampaignSaves::told`),
  `load_unless_locked`s the campaign A takes (over default-gameflags) and `delete`s the one X's question is
  accepted for; the campaign is `save`d at START (0x7ede0), a zone's end (0x7ed30) and a mission's end
  (0x7ec40), each after the session's 0x7e9b0 set its progress and its zone to resume at (refused for a
  campaign whose file has gone: OPEN_EXISTING). START sets the `GlobalData` resource's `last_campaign` and
  `last_profile` (the profile in force) and `save`s it (`campaign_saves::played`: 0x7b5f0, from FUN_00102210),
  from a copy that goes into the resource only once it is saved, as #744's `save_last` does: a save that fails
  leaves the resource as the file has it, and the two keys are written together, so neither undoes the other.
  A zone's and a mission's end reach the store through `unlocks::Keep::saves` (one `ResMut<Saves>` a system),
  the front end's screens through `opts.profiles()` (#744's `ProfileParams`). More of a campaign's own values
  go in `[campaign]` (its `read` and `write`). `last_character` is Reloaded's own: the original
  game's campaign tree has no such flag (its player slots, FUN_000820d0 / FUN_000823b0 /
  FUN_00082160, are runtime state). It is the type of the main squad character in control, written
  as a squad name (`hawk`) or `h_xxxxxxxx`, absent before one is played; a zone's or mission's end
  save writes the `Player`'s kind, while START/RESUME keep the file's value (no `Player` exists
  yet), and `Campaign::start` / `restore_squad` put it back at START/RESUME and the next zone when
  it is in the level's squad and its saved slot is alive (a joined marine waits for its spawn
  trigger's join, even when its fresh save-game slot isn't alive yet if the level has a spawn
  trigger without h_0fa4f510 for it; else the leader, or a living member on a carried zone, stays
  in control). A joined extra marine (the tutorial's V-squad) is not recorded: the mission's leader
  (tex) stays as `last_character`, so the next mission starts as tex; a saved extra marine without
  a join-capable spawn in the level (m01_a) is dropped for the leader.
* **#231 (the squad carried between zones), done** (`play_flags.rs`, `play_inventory.rs`, `play_mission.rs`;
  [campaign.md](campaign.md) "Saved campaigns"): at a zone's end `Campaign::save_squad` writes the
  save-game slots (each member's archetype, alive flag, weapon keys by slot and clips, 1-based
  current weapon, rounded hit points and selection pair) and the squad store (`item-count`,
  item-1..30's archetype and amount) from the live squad; at a later zone's start `restore_squad`
  and `inventory::start` restore them (FUN_00129080, FUN_00089ea0), take dead members out of the
  squad and skip a dead or restored member's placement inventory. A mission's first zone still
  starts from the placements (slots cleared, store cleared). DELETE (the keyboard's DEL) is X on
  SELECT PROFILE and SELECT CAMPAIGN too (`play_menu.rs` `delete_as_x`).
* **#742 (SELECT MISSION and mission results), done** (`play_campaign_menus.rs`, `play_flags.rs`,
  `play_campaign_saves.rs`, `play_endmenu.rs`; [mission.md](mission.md) "The campaign path",
  [campaign.md](campaign.md) "The mission results"): a saved campaign's SELECT MISSION lists the
  missions through its `PROGRESS` (its 1-based index) plus the first locked one (all for VENGAR),
  shows each mission's day, planet, state, best score and medals, and starts the chosen mission at its
  own `RESUME_ZONE` (`start_level_for`; `0xf4f08`'s warning when an earlier start would lose a later
  zone). At a successful mission's end, before the campaign's save, `Campaign::record_mission_results`
  writes `campaign/mission-results/<mission id>/{best-score,max-score,medals/<bit>}`: the best score
  (the larger), the max, and the completed, all-cash, DNA and no-loss bits, once earned. The folders
  aren't in default-gameflags, so `ensure_mission_results` adds them before a save is read (a campaign
  made at ENTER NAME or read at SELECT CAMPAIGN). The no-loss bit uses the level's losses; the
  mission-wide save-game count isn't written yet (#741).
* **#744 (profiles)**: done, "Player profiles" below. It made `GlobalData` a resource (`saves::plugin`
  loads it once as Reloaded starts, the defaults for none or an error), which #741 and #743 set
  `last_campaign` in, and added `name_refusal` and `words_id` (below) for the campaign's ENTER NAME too.
* **#745 (stats)**: done, "Profile stats" below. `ProfileStats` (`play_profile_stats.rs`) is a record of
  the profile's file that writes only its two sections (`SaveFile::set_section`, keeping the keys it doesn't
  know), only saved: a save of a profile never made is refused and makes nothing. `NewProfile` is the whole
  new file, `[player-profile]` and the two sections at zero, which #744's `ProfileParams::create` makes now.
  The section names are in `Kind::sections`. The stats aren't a flag tree (default-playerstats is a record of
  attributes and a list), so they don't use `read_flags`. A built-in's are refused (`ProfileStats::check`)
  without a word, as the game's: its "Profile stats will not be saved for Default or Inverted profiles."
  (h_ec01474d) is in the string table but no code of default.xbe shows it (the id is nowhere in the exe).

`SaveDefaults::load(data_dir)` reads the defaults from common.tgz: `gameflags` (504 records),
`global_gameflags` (26 bools) and `built_ins` (DEFAULT and INVERTED, `ProfileSave::from_record`: the
profile-id, h_fc12cf66 the built-in flag, and FUN_001a3030's option attributes; the thumbstick's two bools as
Thumbstick Setup's four words). `SaveDefaults::unlocks(data_dir)` reads `global_gameflags` alone (#739's
start).

## Player profiles (#744)

`src/bin/play_profiles.rs`, the store's first user: the profiles a player has, the one in force and its
controller options. Its screens are the campaign path's (SELECT PROFILE, New Profile's ENTER NAME and
PROFILE OPTIONS, the message box: [mission.md](mission.md) "The campaign path", `play_campaign_menus.rs`)
and the OPTIONS screen's AIMING and Look Sensitivity rows ([settings.md](settings.md) "The profile's
options"). It adds no system: the profiles change in the menus' own systems, so the schedules are the ones
Reloaded had before it.

* **The profiles**: DEFAULT and INVERTED, built in (`ProfileSave::built_ins`: the game's two files' ids and
  options), and the made ones, read as Reloaded starts (`list(Kind::Profile)`, then each `load_unless_locked`:
  the game enumerated its saved games once at its start, FUN_0007aa00) and kept in the `Profiles` resource;
  each change is written through (`create`, `save`, `delete`). SELECT PROFILE lists DEFAULT, INVERTED, the
  made ones as the store sorts them, and "New Profile" (FUN_00101a30), opening on the profile in force. A run
  without a folder (any test run without `BF_SAVES_DIR`) makes and deletes its profiles in memory alone.
* **The profile in force** (`Profiles::current`; its options are `Settings::profile`, which the readers
  take): the last profile (`GlobalData::last_profile`: a built-in's name in any case, or a made one's), else
  DEFAULT; a last profile that isn't there any more is said, and DEFAULT is in force. **The last profile is
  saved whenever the profile in force changes**: a choice on SELECT PROFILE (FUN_000f55b0), a new profile, the
  OPTIONS screen's swap of DEFAULT and INVERTED, and the deletion of the profile in force, which leaves
  DEFAULT (`save_last`: the run's `GlobalData` takes it only once the save went, so a failed one is tried
  again at the next change). That moment is Reloaded's own: the game kept and saved the last profile at JOIN CAMPAIGN's START
  (FUN_00102210 through 0x7b5f0) and at QUICK CAMPAIGN, so a choice made in the front end and left there
  was gone at the next start; here it holds, as the OPTIONS screen's AIMING held in settings.toml before.
  START saves it too, with the last campaign, as the game's (#741: `campaign_saves::played`).
* **New Profile** (FUN_00101d30; A on its row, or Y on any row, 0xf66b0): ENTER NAME on "PLAYER" and the
  first number no made profile has (0x7e310, `PLAYER%03d`, the names compared exactly; "Default names"
  below), DONE lit. DONE
  (FUN_00101ef0) refuses, in the game's words, an empty name, DEFAULT's or INVERTED's in any case, a name
  whose file a made profile or a campaign has (#774), and a 31st profile (`name_refusal`, then `create`'s own
  checks against the disk, both kinds' folders), each in the message box with A alone; or makes the profile
  (its file with DEFAULT's options, 0x7dbc0; "Saving..." for a second), puts it in force and opens PROFILE
  OPTIONS on it. PROFILE OPTIONS' A saves the
  five options (0x7df10, "Saving...") and goes on to SELECT CAMPAIGN with it chosen (FUN_000f0780); its B
  drops the page's changes and brings SELECT PROFILE back on the new profile, which stays made (Reloaded's
  own: no take shows that B, and the game's menu sequence would go back to ENTER NAME, whose DONE would
  then refuse the name it has just made). At 30 made profiles New Profile shows "You have already created
  the maximum number of player profiles." instead.
* **Delete Profile** (X, or the keyboard's DEL on SELECT PROFILE and SELECT CAMPAIGN; FUN_00101e50): only a made profile's (its legend grey on the others, and X does
  nothing there); the question's A deletes its file and its row (FUN_00101e10), the list back on the profile
  in force, DEFAULT if it was the one deleted; B keeps it.
* **OPTIONS' PROFILE OPTIONS** (#771: the OPTIONS screen's PROFILE tab, [menu.md](menu.md) "SELECT PROFILE from
  OPTIONS"; the game's OPTIONS button, sequence h_f337967a) lists **the made profiles and "New Profile", without
  DEFAULT and INVERTED** (the game's OPTIONS controller fills the list with FUN_00101a30's second argument 0, at
  0x105e90; `todo/settings-epic/` take01b). The list opens on the row last acted on there (`Profiles::list_row`:
  the game's OPTIONS controller keeps its id for the run; read from the code, not filmed). A edits the row's
  profile and takes none (`ProfileParams::edit_row`: `Profiles::edited` is the row's while the page is up, the
  profile in force stays): PROFILE OPTIONS' A saves that file alone (`accept`), B drops the changes (`revert`),
  and either puts the profile in force's options back and returns to the list on the edited profile. New Profile
  makes the profile (`make`) without putting it in force. No GARNER check (the campaign path's controller runs
  it), and the last profile is untouched. While another profile's options are shown, nothing is stored into the
  one in force, and a map or a briefing starting would put its options back (play_menu.rs `close_menu`,
  `end_edit`; Reloaded's own safety nets).
* **The OPTIONS screen's AIMING and Look Sensitivity** change the profile in force under the profile's rule
  ([settings.md](settings.md) "The profile's options"): a made profile's change saved at once with
  "Saving..."; on a built-in, AIMING swaps DEFAULT and INVERTED (the last profile saved, silently: the game's
  pause AIMING said "Updating player profile...", FUN_000f7960) and Look Sensitivity is refused with the error
  sound (Reloaded's own: a built-in holds the game's options alone).
* **settings.toml's five lines** (`aim_invert`, `look_sensitivity`, `trigger_setup`, `thumbstick_setup`,
  `vibration`: keys until #744) are read as Reloaded starts and stay in the file until the profiles have what
  they said. With no last profile yet, `aim_invert = true` (its last line that reads) gives INVERTED, saved as
  the last profile, so a player who had inverted aiming keeps it; the other four are said on the console and
  not kept (DEFAULT and INVERTED can't hold them, and a made profile has its own). The file drops the lines
  (`settings::drop_moved`) once INVERTED is written, or when nothing needed carrying (no `aim_invert = true`,
  or a last profile already there). A run that can't write it keeps INVERTED for itself and leaves the lines
  for a later run (#744's review): an install file that can't be read, a write that fails, or no saves folder
  in a run that reads the settings file (a `BF_EDITOR_*` hook alone, `BF_SAVES_DIR=none`). A test run reads
  no settings file unless `BF_SETTINGS` names one.
* **The name rule** (for a profile and a campaign: #741's ENTER NAME takes it too): `name_refusal(kind,
  name, taken, others)` gives the game's words for a name a new save may not have (an empty one, h_06cd8112; a
  built-in's, h_16613b37; a name whose file one of `taken` or of `others`, the other kind's names (#774), has,
  in any case, h_1d9bd84c; one past the limit of `taken`, h_f8b6c887 or h_0b883796), or None;
  `words_id(text)` gives a refusal's string-table id, so a screen shows the run's language (the table's
  h_16613b37 breaks its line after "reserved", as take04's box shows it), and None for Reloaded's own
  reasons, which a screen shows as they are.
* **Default names** (Reloaded's own): New Profile's `PLAYER%03d`, New Campaign's `CAMP%03d` and QUICK
  CAMPAIGN's `QUICK%03d` pass over a number whose name a profile made this run or a save file of either
  folder has, read or not (`Saves::stems_in_use`, `name_held`: the files' names in any case), so that a
  default is never refused; these don't count toward the limits. The game's defaults look at their own
  kind alone (0x7e310, 0x7e1f0), so a profile named QUICK001 would have its QUICK CAMPAIGN refused by the
  shared names every time.

**Not done here**: the stats panel beside SELECT PROFILE's list (take01 28.5 s) is #745's ("Profile stats"
below; a new profile's file has its stats sections since then); the profile per pad on JOIN is #603 and #607's;
the voice mask isn't kept. The list's messages ("Unable to load ...", "There are too many Player Profiles ...")
are said on the console, not in boxes.

### How #744 was checked

Every run: `BF_MUTE=1 BF_BACKGROUND=1 BF_DATA_DIR=...`, `BF_SAVES_DIR` a scratch folder where saves were
wanted, bounded by `BF_MENU_FRAMES` (a front-end capture, which takes no `BF_MAP`) or `BF_CAPTURE_FRAMES`.

* **Build and tests**: `cargo build --bins` has no errors or warnings; `cargo test`: 196 library tests (2
  ignored) and 1420 of bf_play's (1 ignored) pass, with main's #739, #762 and #769 merged in. New: `profiles::tests` (the rows, a new profile's name,
  the last profile found, the hook over AIMING; from the review, an older file's AIMING dropped only once
  it is kept: written, refused, no folder, the later line, a last profile there already, a failed save of
  the last profile not taken), `saves::tests::names_refused`, the settings' moved lines kept until the
  profiles drop them, PROFILE OPTIONS' five rows, the steps to and from SELECT PROFILE's own screens.
* **New Profile** (take01; a fresh folder; `BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;y@7.3;a@10.3;a@15.8;b@19.8"
  BF_MENU_FRAMES=345 BF_PROFILE_LOG=1 BF_SAVE_LOG=1`): Y opens ENTER NAME on PLAYER001, DONE lit; DONE
  writes `profiles\PLAYER001.toml` (DEFAULT's options as comments) and `install.toml` (`last_profile =
  "PLAYER001"`) and opens PROFILE OPTIONS with "Saving..." for 16 frames (1 s at 15 a second), its title typing in a letter every
  two frames, its rows there at once, AIMING STANDARD and "Move Right thumbstick Up to look up.", no number
  beside the slider; A writes the profile again ("saved") and opens SELECT CAMPAIGN with "Saving..."; B
  brings SELECT PROFILE back on PLAYER001, Delete Profile lit. Beside take01 at 16.5, 18.6 to 20.5, 23.8 and
  28.5 s: the same screens, rows and places (the stats panel aside, #745). The game freezes 0.55 s on ENTER
  NAME after DONE (take01 18.05 to 18.60 s: the console's save), which Reloaded doesn't.
* **Delete Profile** (take03; a copy of that folder; `"a@0.5;a@2.0;a@4.7;x@7.3;b@9.3;x@11.3;a@13.3;x@15.3"`,
  270 frames): X opens the box alone over the background, "Attention", the question, Accept and Back,
  cropped beside take03 at 3.3 s: the same box and words; B: SELECT PROFILE on PLAYER001 again, the title
  whole and the rows fading in; X, A: the file deleted, `last_profile = "DEFAULT"`, the list without it,
  DEFAULT selected, Delete Profile grey; X on DEFAULT: nothing, no sound.
* **The refusals** (take04; the copy again; Y, then BACK and DONE on the keyboard, A; Y, DEFAULT typed key by
  key, DONE, A; Y, PLAYER001 typed, DONE, A: 585 frames): the three boxes with "Accept" alone, cropped beside
  take04 at 10, 40 and 75 s: the same words and line breaks ("This name is reserved / for default
  profiles."); each A brings SELECT PROFILE back on New Profile; the log says each refusal, and the folder
  is as it was.
* **The three again after merging main** (#739, #762), each frame against its run before the merge: Delete
  Profile's and the refusals' the same (0 differ), New Profile's only where the number beside Look
  Sensitivity's slider was (frames 145 to 227, inside (487, 217) to (505, 239) of the screen), which that
  first run still drew; the folders hold the same files.
* **PROFILE OPTIONS' rows** (a fresh folder: New Profile, Trigger Setup and Thumbstick Setup LEFTY and
  Vibration OFF, A; then New Profile again, AIMING INVERTED, B): PLAYER001's file has the three, PLAYER002's
  none, the last profile is PLAYER002 and its AIMING STANDARD in force; the descriptions follow the values
  ("Controller vibration off.", "Move Right thumbstick Up to look down.").
* **The limit and the scroll** (30 hand-made profiles, the last P010): SELECT PROFILE opens on P010 with
  P005 to P010 shown; Y shows "You have already created the maximum number of player profiles.", A brings
  the list back on New Profile, scrolled to P025 to New Profile.
* **In play** (`BF_MAP=e34 BF_SCRIPT=off BF_PAUSE_LOG=1 BF_TEST_PAUSE="look:100@1.5"`): with `last_profile =
  "INVERTED"` the push gives `pitch 0.400, AIMING INVERTED`, with no folder `pitch -0.400, AIMING STANDARD`.
  The settings screen from the pause menu (`esc@3;row:settings@3.5;a@4;tab_prev@5;right@6;...`; today GAMEPLAY is
  `tab_next` twice from AUDIO, `tab_next@4.5;tab_next@5`): on PLAYER001, AIMING INVERTED is saved into its file
  with "Saving..." on the status line, and the look after the close is inverted; on DEFAULT, INVERTED comes in
  force and is saved as the last profile, no "Saving...", and a step of Look Sensitivity after it is refused with
  the error sound (e47668bc).
* **An older settings file** (`BF_SETTINGS` a scratch file with `aim_invert = true`, `look_sensitivity`,
  `trigger_setup` and `vibration` lines; e34, 45 frames, `BF_TEST_PAUSE=look:100@1.5`), three runs after the
  review: with an empty saves folder, each of the four said as moved, the three not kept said by the
  profiles, INVERTED in force and written as the last profile, then the file written without the four (t
  0.00); with a folder named `install.toml` in the saves folder (the review's case: the store refuses the
  save), and with `BF_SAVES_DIR=none`, INVERTED in force for the run and said as not kept, and the file still
  holding the four lines. The look was inverted in all three (`pitch 0.400`).
* **Main's frames and schedules** (no saves folder): the #226 recipe (470 frames) and #507's three (90, 215
  and 195 frames, [menu.md](menu.md)) on this build and main's (`bf_play_19c1ae6.exe`, and after the merge
  `bf_play_681dae0.exe`): `capture_diff.py frames` 0 differ in each. The settings log has no lines for the
  five moved keys; the #226 log's `end screen voices (Menu)` line's time is the app's own clock, which counts
  the boot (so are the slider recipe's sound classes' times, 0.13 s later all through against 681dae0's). `BF_SCHEDULE_DUMP=1` of both
  (`BF_MAP=sdm_e34`, 5 frames), grouped by schedule: the same 745 lines.
* **DEL and the carried squad (#231)**: DEL (the keyboard's) acts as X on SELECT PROFILE and SELECT
  CAMPAIGN (`play_menu.rs` `delete_as_x`), as the mouse's X legend does. Checked in the binary with
  `BF_SAVE_LOG=1 BF_PROFILE_LOG=1`: DEL asks and A deletes on each screen (`profiles: deleted
  "PLAYER001"`, `saves: deleted ...\CAMP001.toml`; recipes in campaign.md "Verified"). The carried
  squad's slots, store and restore are unit-tested (`saved_members_and_items_read_the_slots`,
  `restore_squad_brings_back_the_carried_state`,
  `restore_squad_keeps_health_and_selection_without_guns`) and checked in the binary: m01_a's
  zone's end wrote the campaign's slots and store and m01_b restored them, and a campaign resumed
  at m01_b restored a dead member's removal, the living body and the store (campaign.md
  "Verified", the carried squad in play).
* **Not checked**: a player's run (no test marker) on the real folder; a mouse click on the boxes'
  legends (the boxes take the pad's and the keys' A and B; a click on a SELECT PROFILE row selects it as
  before).

### How #771 was checked

As #744's runs, with `BF_SETTINGS=none` and a scratch `BF_MAPS_DIR` too.

* **The game**: `todo/settings-epic/` take01b (a disk with no profile: "New Profile" alone on OPTIONS' list) and
  take03 (B at 105 s and A at 123 s: the list again, PLAYER001 and "New Profile", no built-ins); the code is in the
  code map's `FUN_00101a30` and `FUN_001050a0` rows. Reloaded's list beside take01b at 16 s and take03 at 125 s:
  the same rows and legends.
* **Build and tests**: `cargo build --bins` has no errors or warnings; `cargo test --lib --bin bf_play`: 314 library
  tests (2 ignored) and 1945 of bf_play's (4 ignored) pass. New: in `profiles::tests`, the row's profile edited,
  its file alone written, a refused save kept on the page, a profile made and not taken, nothing stored into the
  one in force meanwhile and the row remembered; in the campaign menus' tests, the list's rows and window, the
  mouse on them, and the row it opens and comes back on; `the_profile_tab_holds_profile_options`;
  `the_profile_page_keeps_the_video_tabs_staged_choice` and `saves::tests::a_refused_save_shows_plain_words`; the
  tab strip's and the screens' step tests extended.
* **The flow** (a fresh folder; `BF_MENU_PRESS="a@0.5;down@2.0;down@2.4;down@2.8;a@3.5;tab_prev@5.0;a@6.5;a@8.0;a@10.0;right@12.0;down@12.5;right@13.0;a@14.5;a@17.0;right@18.5;b@20.0;a@22.0;b@23.5;y@25.0;a@26.5;b@28.0;up@29.5;b@31.0;b@33.0"
  BF_MENU_FRAMES=510 BF_PROFILE_LOG=1 BF_SAVE_LOG=1`): OPTIONS, PROFILE, the list with "New Profile" alone, ENTER
  NAME, PROFILE OPTIONS; A saves PLAYER001 (inverted, lefty); it opens again with those values; B drops a change; Y
  makes PLAYER002; B goes back to OPTIONS on the PROFILE tab, B again to the main menu. The log says "DEFAULT stays
  in force", and `install.toml` is never written.
* **The profile in force** (a copy of that folder: CAMPAIGN, PLAYER001 taken, then OPTIONS): PLAYER002 edited
  ("PLAYER001 stays in force", its file alone written), the GAMEPLAY tab then shows PLAYER001's AIMING, INVERTED; X
  deletes PLAYER002 and the list is back on PLAYER001.
* **The row it opens on** (two made profiles, PLAYER001 in force; `BF_MENU_PRESS="a@0.5;down@2.0;down@2.4;down@2.8;a@3.5;tab_prev@5.0;a@6.5;down@8.0;a@9.0;b@11.0;b@12.5;a@14.0;y@16.0;b@18.0;b@19.5;a@21.0;up@22.5;up@23.0;x@24.0;b@25.5;b@27.0;a@28.5"`,
  465 frames, and `...;a@6.5;down@8.0;x@9.0;b@10.5;b@12.0;a@13.5` for X, 245 frames): from OPTIONS again the list
  opens on PLAYER002 after its page was edited and dropped, on New Profile after Y and B, and on PLAYER002 after X
  and B (PLAYER001 stays in force). The PROFILE tab's X legend is grey, AUDIO's lit.
* **A refused save, and the Video tab's staged choice** (PLAYER001 in force; `BF_MENU_PRESS="a@0.5;down@2.0;down@2.4;down@2.8;a@3.5;tab_next@4.5;right@5.5;tab_prev@6.5;tab_prev@6.9;a@8.0;down@9.0;a@10.0;right@11.5;a@16.0;a@20.0;b@22.0`
  and on): BORDERLESS staged on VIDEO, then PLAYER002's page, its file removed (or overwritten) while it is up: A
  shows the box, "The profile's save file is missing, so it isn't saved." (or "... is damaged or can't be read,
  ..."), its A brings the page back and B the list; the console has the path and why. VIDEO still has BORDERLESS
  after the page's A and B, the box and New Profile's way, and WINDOWED again after leaving OPTIONS.
* **Over the paused game** (`BF_MAP=sdm_e34 BF_TEST_PAUSE="esc@2;row:settings@3;a@3.5;tab_prev@5;a@7;b@9"`): the PROFILE
  tab says "Profiles are edited from the main menu's OPTIONS.", A is the error sound, B goes back.
* **Nothing else moved**: the campaign path's 440 frames (built-ins, made profiles, New Profile, the delete box, ENTER
  NAME, PROFILE OPTIONS) are identical to 0.2.1's; on OPTIONS only the new tab's word differs; and the sorted
  `BF_SCHEDULE_DUMP` is 0.2.1's (707 lines).
* **Not checked**: the mouse on the PROFILE tab's row (a test run's background window gives the OPTIONS screen no
  mouse).

## Profile stats (#745)

`src/bin/play_profile_stats.rs`: each made profile's campaign and deathmatch stats, kept in its file,
added to after every game, and shown in SELECT PROFILE's panel. The counts are #214's
([stats.md](stats.md)); the RECORDS screens that compare the profiles are #216's. The research is
todo/27-saving-progress/leads.md §1.2, §2.1 and §2.2; the functions are in
[code-map/stats.md](code-map/stats.md) and [code-map/front-end-movies-and-text.md](code-map/front-end-movies-and-text.md).
It adds no system: the save runs in play.rs `end_play`, the panel in the menus' own systems.

### The game's

A profile's saved game holds `coop-playerstats` (0x40dd94) and `dm-playerstats` (0x40dd7c) beside its
`profile`, both copied from common's default-playerstats.xmb when the profile is made (0x7dbc0): a
`<global>` record of the nine fields ([stats.md](stats.md) "The record") and a `<characters/>` list, a
record per character type played, keyed by its display name's text id (the writer 0x1a5250).

* **After a game.** At the world's teardown (FUN_000d6b30) each player slot's stats go through
  S.vt+0x16c (0x7d6e0; FUN_0007d310 runs it for a slot): nothing for a slot with no profile (FUN_0008a460),
  a built-in one (+0x20), or one named as DEFAULT or INVERTED are (wcscmp against h_0a6de845 and
  h_15a3164e); nothing either when the profile's saved game doesn't open (0x2f3cbe, OPEN_EXISTING). Else
  "Saving..." for a second (h_07246856, S.vt+0x78), the mode's file (`coop-playerstats` in the campaign's
  mode 0x17506391, else `dm-playerstats`) read into a new stats object (FUN_0008dea0; nothing more if that
  fails), the slot's added (FUN_0008dd20: the global record and each character's) and the file written
  (FUN_0008de20). The string table's "Profile stats will not be saved for Default or Inverted profiles."
  (h_ec01474d) is shown by no code (its id is nowhere in default.xbe), so the built-ins' refusal is
  silent. take10 agrees: its quick campaign, played on DEFAULT (the `mainmenu` snapshot's last profile),
  quits to the main menu at 157.2 s with no "Saving..." in the two seconds after.
* **SELECT PROFILE's panel** is six static texts of the menu h_14761942 (game-options-en.xml), whose text
  is empty in the data; FUN_00105910 fills them as the screen opens (FUN_00105af0) and as the list's
  selection moves (the options controller's event for its list h_1a1cb7a3, 0x106303), from the selected made profile's two files (S.vt+0x170 0x7d5b0,
  S.vt+0x174 0x7d480), and hides them for a built-in profile and New Profile (DAT_004699fc 0). All 12-point,
  153 209 251 with a black shadow:

| Item | Place, size, style | Its text |
|---|---|---|
| h_0f7ff385 | (305, 130) 92 x 170, h_e294606c (left, top) | the labels (FUN_001056f0): an empty line, then Time Played:, Score:, Kills:, Deaths:, Accuracy: (0x38dc80's values 5, 0, 1, 2, 9; FUN_0008e230) |
| h_00d4a236 | (378, 130) 88 x 170, h_03e2f1ad (right) | "Campaign" (h_e87677f1), then the campaign stats' five figures, each with a space after it (FUN_001056a0, FUN_00105550: 0x40cc18 `" \n"`) |
| h_1e6a7837 | (466, 130) 71 x 70, h_03e2f1ad (right) | "DM/SDM" (h_12f686a4) and the matches' five (FUN_00105650): the item is 70 high, but all six lines show |
| h_e0ef6390 | (305, 260) 200 x 20, h_132fcba1 | the record's name (FUN_001051e0, FUN_0008e3e0) |
| h_15d992e0 | (340, 280) 190 x 20, h_132fcba1 | "Campaigns:" (h_197ec49e), then on the next line three spaces and the character of the campaign stats with the most of the record, a tab and its figure (0x40cc20 `"\n   "`), or `"   -"` (0x40cc2c) for none (FUN_0008dfb0: the first one above the rest, from 0) |
| h_1a69c681 | (340, 320) 190 x 20, h_132fcba1 | "DM and SDM:" (h_f7566df7), the same for the matches' |

  A figure is as FUN_0008e0d0 writes it: a count `%7.1d` (`>9999999` past 9,999,999), the time played as
  hours and minutes (h_18fa119d `%3.1d:%2.2d`), the minutes rounded up (`>999:00` past 998 hours), a ratio
  `%3.1d%%` from 0 to 100. The record is one of eight in turn (0x38dc94: Favorite Character, Strongest
  Ironman, Highest Mission Rating, Most Lethal, Most Cloned, Best Meatgrinder, Most Bloodthirsty, Warmest
  Clone Bay), the next once 10.0 s have passed (FUN_001057f0 against 0x3c0654, which the open sets to 10.0; the
  front end's update 0xf6560 calls it only while the menu is enabled), the first taken from the game's random number (`& 7`) as the
  screen opens (FUN_00105af0).

**Measured on take01 and take02** (1280 x 720, the 4:3 picture from x 160: a game unit is 1.5 px, x =
(vx - 160) / 1.5, y = vy / 1.5; ink edges, +-0.7):

* The panel is there in the screen's first frame, with no fade and no typing (take01 27.6 s, the B back
  from SELECT CAMPAIGN), and nothing of it shows on DEFAULT and INVERTED (5.7 to 15.0 s).
* PLAYER001, new (take01 27.6 to 58 s): the ink tops are 134.7 (the headings), 154.7 to 234.7 (Time
  Played to Accuracy, 20 apart: the body font's line), 264.7 (the record), 284.7 ("Campaigns:"), 310.7 (its
  dash), 324.7 ("DM and SDM:") and 350.7 (its dash). Across: "Time Played:" from 306.0 to 387.3,
  "Campaign" 402.7 to 464.7 with its figures ending at 460.7 (a space in from the heading: the `" \n"`),
  "DM/SDM" 482.0 to 534.7 with its figures ending at 531.3 to 532.0, "Campaigns:" from 341.3, "DM and
  SDM:" from 342.0, the dashes 365.3 to 368.0. The figures are 0:00, 0, 0, 0 and 0% in both columns.
* The record changes 10.0 s apart: take01 at 28.4, 38.4 and 48.4 s; take02 at 6.7, 16.8, 26.7, 36.8, 46.8
  and 56.8 s, Warmest Clone Bay, Favorite Character, Strongest Ironman, Highest Mission Rating, Most
  Lethal, Most Cloned: 0x38dc94 from index 7, in both takes. take01's first change came after 9.32 s of
  SELECT PROFILE before New Profile (from the A that opened it at 5.71 s to the Y at 15.03 s) and 0.67 s
  after it came back (27.73 s, the B at 27.57 s), which make the 10 s: the timer stood while ENTER NAME,
  PROFILE OPTIONS and SELECT CAMPAIGN were up, and the return didn't reset it.
* No take has a profile whose stats aren't 0 (notes.md "Not staged"), nor a made profile's game end.

### Reloaded's

* **The file**: the two files are two sections of the profile's own, `profiles\<name>.toml` (the product
  owner's decision 3), holding what isn't default-playerstats' 0, a field at 0 as a comment (as settings.toml
  writes a default). Each character's lines follow its name as a comment (the run's string table), keyed by
  its display name's text id, the game's key; a character whose fields are all 0 is left out (no reader takes
  anything from one). A key it doesn't know (a later build's) stays as it is; a value that doesn't read is
  said on the console and keeps 0. A new profile's file is made with both sections at zero (`NewProfile`,
  at ENTER NAME's DONE: `ProfileParams::create`). A profile after two maps of the campaign:

```
[coop-playerstats]
# the campaign's stats (the game's coop-playerstats), added to at the end of each map played: the
# profile's total, then each character's (characters.<its name's text id>.<stat>)
score = -1
# kills = 0
deaths = 1
shots-fired = 36
# shots-hit = 0
time-played = 32.066696
# dm-matches-won = 0
# sdm-rounds-won = 0
# sdm-matches-won = 0
# Tex
characters.h_eccb7800.score = -1
characters.h_eccb7800.deaths = 1
characters.h_eccb7800.shots-fired = 36
characters.h_eccb7800.time-played = 26.066704
# Brutus
characters.h_ff49e30f.time-played = 5.999997
```

* **After a game** (`after_game`, from play.rs `end_play`: every way out of a map, a quit, a restart, a
  zone's end, a match's end, a level switch): this world's record (play_stats.rs `fold`, #214) is added to
  the mode's section of the profile in force (`Profiles::current`: Reloaded has one player) and the file
  written (`add_world`), with "Saving..." for a second on the status line. Nothing, and no message, for
  DEFAULT and INVERTED, for the test map's world, for a profile whose file isn't there (the game's
  OPEN_EXISTING), for a run with no saves folder (a test run without `BF_SAVES_DIR`), and **for a test
  session** (`--test`, `--edit`, the front end's EDITOR: Reloaded's own rule, as the game has no such
  session; #214's totals in memory still count them). A file that can't be read or written: "Saving..."
  (the game's comes before its read too), nothing added, and the reason on the console. A file another
  program holds past the retries isn't marked (`load_unless_locked`), so a later game's save may add.
* **The panel** (`ProfilePanel`; play_campaign_menus.rs `profile_panel` draws it with the screen, and
  play_menu.rs `build` gives it the selection): the selected made profile's two sections, read as the screen
  opens or comes back and as the selection moves to another profile (`load_unless_locked`); zeros for a
  profile with no file, one that can't be read or a run with no saves folder; hidden for DEFAULT, INVERTED
  and New Profile. Each item is drawn as the static text
  draws it, a line at each `\n`, keeping the spaces at the lines' ends (the figures' space sets them in from
  the right edge). The records line changes in place every 10 s (play_campaign_menus.rs `animate`,
  `ProfilePanel::step`): its timer runs only while SELECT PROFILE is the screen and is kept through a step
  back to it, as take01's 9.32 + 0.67 s show; a step forward onto the screen picks the first record again from
  **a random number of the panel's own** (the game's step, x 0x19660d + 0x3c6ef35f, from 0: index 7, Warmest
  Clone Bay, both takes' first), so a capture's records repeat.

### How #745 was checked

Every run: `BF_MUTE=1 BF_BACKGROUND=1 BF_DATA_DIR=...`, `BF_SAVES_DIR` a scratch folder (never the
player's), bounded by `BF_MENU_FRAMES` or `BF_CAPTURE_FRAMES`, each run on the folder the run before left.

* **Build and tests**: `cargo build --bins` has no errors or warnings; `cargo test`: 277 library tests (2
  ignored) and 1663 of bf_play's (1 ignored) pass. New, `profile_stats::tests`:
  `a_worlds_stats_are_added_and_written` (a new profile's file has both sections, at zero as comments; two
  campaign worlds and a match added and written, the totals and each character's, the names as comments, a
  later build's key kept, the profile's own section as it was), `an_older_profile_file_gets_its_stats` (a
  #744 file without the sections gets both at its first game, and the profile's own save after it keeps
  them), `the_built_ins_are_never_written` (DEFAULT and INVERTED in either mode: nothing written and no file
  made, the store refuses a built-in's too; a made profile whose file isn't there gets none; the test map's
  world; a run with no folder),
  `a_stats_line_that_doesnt_read`, `the_figures_as_the_game_writes_them` (FUN_0008e0d0's formats, the caps,
  the minutes rounded up, the ratios held to 0-100), `the_panels_texts` (take01's new profile: the labels,
  the two columns with their figures' spaces, the dashes), `the_records_turn_every_ten_seconds` (index 7
  first, a record every 150 or 151 frames of 1/15 s, the next open's index), `an_items_lines_keep_their_spaces`.
* **A new profile's file** (#744's recipe on an empty folder: `BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;y@7.3;a@10.3;a@15.8;b@19.8"
  BF_MENU_FRAMES=345 BF_PROFILE_LOG=1 BF_SAVE_LOG=1`): DONE writes `profiles\PLAYER001.toml` with
  `[player-profile]`, `[coop-playerstats]` and `[dm-playerstats]`, each section's nine fields commented at 0
  (`"PLAYER001"'s stats: the campaign's zeros (0 characters); the matches' zeros (0 characters)`). SELECT
  PROFILE on DEFAULT has no panel (menu frame 80); after B, on PLAYER001, it has (frame 340). Its ink against
  take01's (45.0 s; 28.0 s for the same record, Warmest Clone Bay): the headings, the labels, the figures, the
  records lines and the dashes within 0.7 of a game unit (a pixel of the 1280 x 720 frames), the left edges of
  "Time Played:" and the record's name within 1.3 (their first letters' antialiasing).
* **The records line** (SELECT PROFILE held on PLAYER001 for 36 s, `"a@0.5;a@2.0;a@4.7"`, 540 frames):
  Warmest Clone Bay with the panel at menu frame 61, then Favorite Character at 211, Strongest Ironman at 362
  and Highest Mission Rating at 513 (150, 151 and 151 frames: 10.0 to 10.07 s), take02's order;
  `BF_PROFILE_LOG` prints each (`SELECT PROFILE's records line: 5 (0x38dc94[0])`).
* **A campaign map's end** (`BF_MAP=e34`, not a test session; `BF_STATS_LOG=1 BF_SAVE_LOG=1
  BF_MISSION_LOG=1`): the fight (`BF_TEST_GOTO=-83.39,-82.79,-60,-79,27 BF_TEST_FIRE=1
  BF_TEST_PAUSE="esc@20;row:quit@20.5;a@21;a@21.5"`): the quit folds e34's record (36 shots, 20.00 s) and
  logs `added to "PLAYER001"'s saved stats, the campaign's (coop-playerstats)`; the file holds
  `shots-fired = 36`, `time-played = 20.00004` and Tex's two lines under `# Tex`. Then the fall
  (`BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79 BF_TEST_FALL=40`, the quit at 13.5 s): score -1, deaths 1,
  Tex's 6.07 s and Brutus's 6.00 s added (the example above), and `status line: "Saving..." for 1.00 s`.
* **"Saving..." on the screen**, a player's way into a map (QUICK CAMPAIGN on PLAYER001,
  `BF_MENU_PRESS="a@0.5;a@2.0;down@3.0;a@3.5" BF_MOVIES_SKIP=1,2,3,4,5,6 BF_SCRIPT=off
  BF_TEST_PAUSE="esc@4;row:quit@4.5;a@5;a@5.5" BF_MENU_FRAMES=175`): the tutorial's quit adds its 4.07 s to
  PLAYER001's campaign stats, and the main menu comes back with "Saving..." on the status line for 16 frames
  (menu frames 121 to 136, the first 16 of the return), where take10's quit on DEFAULT shows none.
  A direct start also shows it after #859 (the note below).
* **A match's end** (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, the quit at 9.5 s): 17 shots
  and 8.07 s into `[dm-playerstats]`, with Tex's lines; `[coop-playerstats]` as it was.
* **DEFAULT and INVERTED** (two copies of that folder, `last_profile` each; e34 and sdm_e34 with fire and the
  quit): `"DEFAULT"'s stats not saved: DEFAULT is a built-in profile, whose stats the game never keeps
  (0x7d6e0)`, the same for INVERTED, no "Saving..." queued, and every file of both folders the same (md5)
  after the four runs.
* **A test session** (`-- --test BF_MAP=e34 ... BF_TEST_LEVEL=3,e05`): `"PLAYER001"'s stats not saved: a
  test session's games are no profile's (Reloaded's own rule)`, the file unchanged.
* **The panel with stats** (`"a@0.5;a@2.0;a@4.7;up@6.5;up@7.5;down@8.5;down@9.5;down@10.5;up@11.5"`, 330
  frames): PLAYER001's Time Played 0:01 and 0:01 (48.4 s and 8.07 s: the minutes rounded up), Score -1 and
  0, Deaths 1 and 0, Accuracy 0% and 0% (36 and 17 shots, no hit); Warmest Clone Bay "Tex 100%" for the
  campaigns over "-" for the matches, then Favorite Character "Tex 0:01" in both. Hidden on INVERTED,
  DEFAULT and New Profile, back on PLAYER001 (read again each time); the records' timer ran on through the
  moves (the change at frame 211, 150 after the open, as above).
* **Main's frames and schedules** (no saves folder; main's build `bf_play_0417746c.exe`): `BF_SCHEDULE_DUMP=1`
  (`BF_MAP=sdm_e34`, 5 frames), grouped by schedule: the same 771 lines. `capture_diff.py frames`: sdm_e34's fire
  run (`BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, 150) and e34's fight (`BF_TEST_GOTO=-83.39,-82.79,-60,-79,27
  BF_TEST_FIRE=1`, 150): 0 differ in each; #744's New Profile recipe (345): frames 0 to 286 the same (SELECT
  PROFILE on DEFAULT, ENTER NAME, PROFILE OPTIONS), and 287 to 344, SELECT PROFILE on the new PLAYER001 (a
  profile of the run's memory alone, so its zeros), differ only inside (304.7, 129.3) to (536.7, 354.7): the
  panel.

**Not checked, or guessed**: no take shows a profile's stats other than 0 or a made profile's game end, so
the figures' look past the zeros (the holder lines' tab, "-1", "100%"), "Saving..." after a game and the
Failed case's "Saving..." are the code's alone. The timer standing while ENTER NAME and the screens after
it are up is read from take01's 9.32 + 0.67 s and the front end's update (0xf6560 runs a menu's update only
while it is enabled), not from a take that sits on another screen for longer; the first record is the
panel's own random number's, which matches both takes but not a console that has drawn other random
numbers first. A test session saving nothing is Reloaded's own rule.

**Direct starts** (#859): for `BF_MAP` and `--test`, the first map snapshot predates `Startup`.
The startup schedules' new entities join that snapshot, so the status line and other startup
entities survive each map exit. See [mission.md](mission.md) "The status line" for the screen
check.

## Test hooks

| Hook | Does |
|---|---|
| `BF_SAVES_DIR=<folder>` | the saves folder, in any run (a test run too); `none`: no folder in any run. Empty is unset |
| `BF_SAVE_LOG=1` | prints the folder (or why there is none), then each read, write, list, create, refusal and delete as it happens; and as Reloaded starts, the built-in profiles and every save the folder holds read over the game's defaults (`Saves::survey`). The survey changes nothing: it writes nothing, and leaves a stale temporary file in the folder for the next read outside it, which removes it. Its reads are `load`'s, so a file another program holds past the retries while it reads is marked |
| `BF_PROFILE_LOG=1` | #744: the profiles found as Reloaded starts, the one in force and why (`profiles: 1 made: ["PLAYER001"]; in force: "PLAYER001" (id h_fa2befe5): DEFAULT's options (the last profile, "PLAYER001")`), then each choice, new profile (`made`), save (`saved ...: trigger_setup = "lefty"`), refusal (`"DEFAULT" isn't made: This name is reserved for default profiles.`), delete and swap (`AIMING INVERTED: INVERTED in force for DEFAULT`); #745: what SELECT PROFILE's panel reads (`profiles: SELECT PROFILE's panel shows "PLAYER001"'s stats: the campaign's score -1, deaths 1, shots-fired 36, time-played 48.400024 (2 characters); the matches' shots-fired 17, time-played 8.066662 (1 characters)`), its hiding (`... panel hidden (a built-in profile or New Profile)`) and each record's turn (`SELECT PROFILE's records line: 5 (0x38dc94[0])`) |
| `BF_STATS_LOG=1` | [stats.md](stats.md)'s hook; #745 adds the save after a game: `stats: added to "PLAYER001"'s saved stats, the matches' (dm-playerstats): ...`, or why there is none (`"DEFAULT"'s stats not saved: DEFAULT is a built-in profile, whose stats the game never keeps (0x7d6e0)`, `... the run has no saves folder`, `... "GHOST"'s file isn't there`, `... a test session's games are no profile's (Reloaded's own rule)`); a file that can't be read or written is said without it |
| `BF_AIM_INVERT=<0/1>` | #744: AIMING over the profile in force for the run (`true`/`false` too), held through the run's choices of a profile until a profile screen changes AIMING, never saved (the `aim_invert` setting's hook from #506 to #744) |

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
  follows the pipelines' (campaign.md's checks). `cargo test`, with main's #762, #769 and #744 merged
  in: 197 library tests (2 ignored) and 1424 of bf_play's (1 ignored), among them `campaign_saves::tests`
  (the default name, the level a save starts at, START's last campaign and profile kept only once saved:
  written, refused, no folder), `bf::campaign`'s days and zones, and the list window's. After #744's merge
  a made profile's START writes `last_profile` and `last_campaign` together, and a later choice of profile
  keeps the last campaign (campaign.md's checks).

### How #860 was checked

* **Build and tests**: `cargo build --bins --locked`, the two `cargo rustc ... --profile test --locked -- -D
  warnings` lines (lib and bf_play) and `cargo test --locked --lib --bin bf_play` have no errors or warnings:
  296 library tests (2 ignored) and 1724 of bf_play's (1 ignored) pass, with main's #809 merged in. In
  `saves::tests`: a load that fails after a good read marks the file, the install file's two records too
  (`a_failed_load_marks_the_file_after_a_good_read`); a file held as it is first read isn't written after the
  lock goes (`a_file_held_open_as_it_is_read_is_not_written`); a lock past the retries marks nothing for
  `load_unless_locked`, and the profile is written once the lock is gone
  (`a_lock_past_the_retries_marks_nothing_for_load_unless_locked`); a lock let go about 10 ms into the retries
  is read (`a_lock_let_go_during_the_retries_is_read`); those four are Windows'. A later build's version marks
  the file under either load (`a_damaged_file_after_a_good_read_is_marked_by_either_load`, on every system).
* **A profile held while SELECT PROFILE reads it** (Windows), a scratch saves folder `<S>\saves` (never the
  player's `%APPDATA%\BruteForceReloaded`) whose last profile is P1:

  ```sh
  mkdir -p "<S>/saves/profiles"
  printf 'version = 1\n[global-data]\nlast_profile = "P1"\n' > "<S>/saves/install.toml"
  printf 'version = 1\n[player-profile]\nname = "P1"\n' > "<S>/saves/profiles/P1.toml"
  # in viewer/, the menus driven on to OPTIONS' AIMING on P1
  BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SAVES_DIR="<S>/saves" BF_SAVE_LOG=1 BF_PROFILE_LOG=1 \
  BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;b@7.0;b@8.5;down@10;down@10.5;down@11;a@11.5;tab_next@12.5;tab_next@13;right@14" \
  cargo run -q --bin bf_play > "<S>/run.log" 2>&1
  ```

  and, started as soon as it runs, in PowerShell beside it:

  ```powershell
  $log = '<S>\run.log'
  function WaitFor($line) { while (-not ((Get-Content $log -Raw) -match $line)) { Start-Sleep -Milliseconds 100 } }
  WaitFor 'profiles: 1 made'                 # the start has read everything (held earlier, the survey marks P1)
  $f = [IO.File]::Open('<S>\saves\profiles\P1.toml', 'Open', 'ReadWrite', 'None')
  WaitFor 'os error 32'                      # SELECT PROFILE's panel read it and was refused
  $f.Close()
  ```

  The run doesn't end by itself: stop it (by its process id) once the log shows `saves: wrote`. The log, in
  order (the folder cut from the paths):

  ```
  profiles: 1 made: ["P1"]; in force: "P1" (id h_15b26b33): DEFAULT's options (the last profile, "P1")
  saves: Unable to load "P1". ...\profiles\P1.toml: The process cannot access the file because it is being used by another process. (os error 32); it is left as it is
  profiles: SELECT PROFILE's panel shows "P1"'s stats: the campaign's zeros (0 characters); the matches' zeros (0 characters)
  saves: wrote ...\profiles\P1.toml: "P1" (id h_15b26b33): aim_invert = true
  profiles: saved "P1" (id h_15b26b33): aim_invert = true
  ```

  The panel's read was refused without "this run doesn't write it", showing zeros, and AIMING's save went into
  P1's file after the lock was let go (`aim_invert = true` in it).
