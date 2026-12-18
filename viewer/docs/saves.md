# Saves (#738, the first ticket of the saving epic #27)

`src/bin/play_saves.rs`. The files that keep a player's progress from one run to the next: the store,
where its files are, how they are read and written, and the records the epic's later tickets keep in
them. **It has no screen.** The DNA unlocks save through it (#739, `src/bin/play_unlocks.rs`:
[pickups/dna-canisters.md](pickups/dna-canisters.md)), and so do the player profiles (#744, "Player
profiles" below, `play_profiles.rs`) and the campaigns (#741, `src/bin/play_campaign_saves.rs` and the
front end's `play_campaign_menus.rs`: [campaign.md](campaign.md) "Saved campaigns"); the profiles' stats
are #745's. The research is in the git-ignored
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
| a profile's campaign and deathmatch stats | the same saved game's `coop-playerstats` and `dm-playerstats` | the same file, sections of #745's (`[coop-playerstats]`, `[dm-playerstats]` proposed) | #745's | common/default-playerstats.xmb | #745 |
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
| `CampaignSave` | `Campaign` | `GameFlags`: default-gameflags | `name`, `flags` (its whole tree), `last_character` (`Option<u32>`, `[campaign] last_character`, Reloaded's own) |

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
  (`CampaignSave::new(name, &default_flags)`, 0x7e570) after #744's `name_refusal(Kind::Campaign, ..)`; a
  refusal's words in the message box (`words_id`); SELECT CAMPAIGN `list(Kind::Campaign)`s as it opens (its
  `names` the rows, its `messages` in the message box, each once a run: `CampaignSaves::told`), `load`s the
  campaign A takes (over default-gameflags) and `delete`s the one X's question is accepted for; the
  campaign is `save`d at START (0x7ede0), a zone's end (0x7ed30) and a mission's end (0x7ec40), each after
  the session's 0x7e9b0 set its progress and its zone to resume at (refused for a campaign whose file has
  gone: OPEN_EXISTING). START sets the `GlobalData` resource's `last_campaign` and `last_profile` (the
  profile in force) and `save`s it (`campaign_saves::played`: 0x7b5f0, from FUN_00102210), from a copy that
  goes into the resource only once it is saved, as #744's `save_last` does: a save that fails leaves the
  resource as the file has it, and the two keys are written together, so neither undoes the other. A zone's
  and a mission's end reach the store through `unlocks::Keep::saves` (one `ResMut<Saves>` a system), the
  front end's screens through `opts.profiles()` (#744's `ProfileParams`). More of a campaign's own values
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

## Player profiles (#744)

`src/bin/play_profiles.rs`, the store's first user: the profiles a player has, the one in force and its
controller options. Its screens are the campaign path's (SELECT PROFILE, New Profile's ENTER NAME and
PROFILE OPTIONS, the message box: [mission.md](mission.md) "The campaign path", `play_campaign_menus.rs`)
and the OPTIONS screen's AIMING and Look Sensitivity rows ([settings.md](settings.md) "The profile's
options"). It adds no system: the profiles change in the menus' own systems, so the schedules are the ones
Reloaded had before it.

* **The profiles**: DEFAULT and INVERTED, built in (`ProfileSave::built_ins`: the game's two files' ids and
  options), and the made ones, read as Reloaded starts (`list(Kind::Profile)`, then each `load`: the game
  enumerated its saved games once at its start, FUN_0007aa00) and kept in the `Profiles` resource; each
  change is written through (`create`, `save`, `delete`). SELECT PROFILE lists DEFAULT, INVERTED, the made
  ones as the store sorts them, and "New Profile" (FUN_00101a30), opening on the profile in force. A run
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
  first number no made profile has (0x7e310, `PLAYER%03d`, the names compared exactly), DONE lit. DONE
  (FUN_00101ef0) refuses, in the game's words, an empty name, DEFAULT's or INVERTED's in any case, a name
  whose file a made profile has, and a 31st profile (`name_refusal`, then `create`'s own checks against the
  disk), each in the message box with A alone; or makes the profile (its file with DEFAULT's options, 0x7dbc0;
  "Saving..." for a second), puts it in force and opens PROFILE OPTIONS on it. PROFILE OPTIONS' A saves the
  five options (0x7df10, "Saving...") and goes on to SELECT CAMPAIGN with it chosen (FUN_000f0780); its B
  drops the page's changes and brings SELECT PROFILE back on the new profile, which stays made (Reloaded's
  own: no take shows that B, and the game's menu sequence would go back to ENTER NAME, whose DONE would
  then refuse the name it has just made). At 30 made profiles New Profile shows "You have already created
  the maximum number of player profiles." instead.
* **Delete Profile** (X, or the keyboard's DEL on SELECT PROFILE and SELECT CAMPAIGN; FUN_00101e50): only a made profile's (its legend grey on the others, and X does
  nothing there); the question's A deletes its file and its row (FUN_00101e10), the list back on the profile
  in force, DEFAULT if it was the one deleted; B keeps it.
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
  name, taken)` gives the game's words for a name a new save may not have (an empty one, h_06cd8112; a
  built-in's, h_16613b37; a name whose file one of `taken` has, in any case, h_1d9bd84c; one past the limit,
  h_f8b6c887 or h_0b883796), or None; `words_id(text)` gives a refusal's string-table id, so a screen shows
  the run's language (the table's h_16613b37 breaks its line after "reserved", as take04's box shows it),
  and None for Reloaded's own reasons, which a screen shows as they are.

**Not done here**: the stats panel beside SELECT PROFILE's list (take01 28.5 s) is #745's; a profile list
before the OPTIONS screen (the game's OPTIONS opened PROFILE OPTIONS from one) isn't there, so a made
profile's Trigger Setup, Thumbstick Setup and Controller Vibration are set on New Profile's PROFILE OPTIONS
only; the profile per pad on JOIN is #603 and #607's; the voice mask isn't kept. The list's messages ("Unable
to load ...", "There are too many Player Profiles ...") are said on the console, not in boxes.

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
  The settings screen from the pause menu (`esc@3;row:settings@3.5;a@4;tab_prev@5;right@6;...`): on
  PLAYER001, AIMING INVERTED is saved into its file with "Saving..." on the status line, and the look after
  the close is inverted; on DEFAULT, INVERTED comes in force and is saved as the last profile, no
  "Saving...", and a step of Look Sensitivity after it is refused with the error sound (e47668bc).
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

## Test hooks

| Hook | Does |
|---|---|
| `BF_SAVES_DIR=<folder>` | the saves folder, in any run (a test run too); `none`: no folder in any run. Empty is unset |
| `BF_SAVE_LOG=1` | prints the folder (or why there is none), then each read, write, list, create, refusal and delete as it happens; and as Reloaded starts, the built-in profiles and every save the folder holds read over the game's defaults (`Saves::survey`). The survey changes nothing: it writes nothing, and leaves a stale temporary file in the folder for the next read outside it, which removes it |
| `BF_PROFILE_LOG=1` | #744: the profiles found as Reloaded starts, the one in force and why (`profiles: 1 made: ["PLAYER001"]; in force: "PLAYER001" (id h_fa2befe5): DEFAULT's options (the last profile, "PLAYER001")`), then each choice, new profile (`made`), save (`saved ...: trigger_setup = "lefty"`), refusal (`"DEFAULT" isn't made: This name is reserved for default profiles.`), delete and swap (`AIMING INVERTED: INVERTED in force for DEFAULT`) |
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
