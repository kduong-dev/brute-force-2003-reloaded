//! Reloaded's saves (#738, the first ticket of the saving epic #27; viewer/docs/saves.md): the files that
//! keep a player's progress from one run to the next, as text beside the settings file. This module is the
//! store: where the files are, how they are read and written, and the records the epic's later tickets keep
//! in them. It has no screen. The DNA unlocks save through it (#739, play_unlocks.rs: the install file's
//! `GlobalFlags`, read as Reloaded starts and saved at a zone's and a mission's end), and the profiles'
//! screens (#744, play_profiles.rs: the made profiles' files and the install file's last profile), and the
//! campaigns (#741, play_campaign_saves.rs and play_campaign_menus.rs: each campaign's file, the install
//! file's last campaign), and the profiles' stats (#745, play_profile_stats.rs: two sections of each made
//! profile's file, added to after every game).
//!
//! **The game's three stores** (todo/27-saving-progress/leads.md §1), and Reloaded's file for each, in
//! `%APPDATA%\BruteForceReloaded\saves\` (`folder_of`; the product owner's decision 3 of 2026-12-13: beside
//! settings.toml):
//!  * the console's own, on its T: drive: `t:\global-data` (the last campaign and profile; FUN_0007b8f0
//!    reads it, 0x7b5f0 writes it) and `t:\global-gameflags` (the characters unlocked for deathmatch,
//!    `unlocked/characters/<type>`; FUN_0007bef0 reads it, FUN_0007ba50 writes it). Reloaded's is
//!    **`install.toml`**, a section for each file and a record for each (`GlobalData`, `GlobalFlags`), as the
//!    game had a saver for each: the unlocks are the install's, as they were the console's (decision 1).
//!    Its third section, `[game-files]`, is Reloaded's own (#801, `GameFiles`): the folder the first-run
//!    setup put the game's files in, read as Reloaded starts (`start`), before anything looks for them;
//!  * a saved game on U: for each profile, holding `profile`, `coop-playerstats` and `dm-playerstats`
//!    (FUN_0007a7c0 reads them): **`profiles\<name>.toml`** (`ProfileSave`: the name and the controller
//!    options, which move there from settings.toml, decision 2; the stats are `[coop-playerstats]` and
//!    `[dm-playerstats]` of the same file, #745's `ProfileStats` in play_profile_stats.rs);
//!  * a saved game on U: for each campaign, holding its whole flag tree in its `campaign` file (0x7e570
//!    copies the default flags there for a new campaign, 0x7f2c0 writes it at each save, FUN_0007ab60 and
//!    0x80790 read it; beside it `campaign_type.dat` says which campaign's data it plays):
//!    **`campaigns\<name>.toml`** (`CampaignSave`).
//!
//! **A file holds only what differs from its defaults** (decision 3, as settings.toml does): a flag tree
//! (`[global-gameflags]`, `[gameflags]`) is written as the records whose value isn't the defaults file's,
//! one `path = value` line each, the path the records' names joined by `.` (`campaign.difficulty-setting =
//! 4`: the names `gameflags::name_of` knows, `h_xxxxxxxx` for the rest), and is read back over a fresh copy
//! of the defaults (`read_flags`), as a new campaign's tree is a copy of common's default-gameflags.xmb. The
//! game kept the whole tree (FUN_0007bc40 parses the file into a new tree); here a default the data changes
//! reaches an old save, as settings.toml's defaults do.
//!
//! **The text** is the part of TOML the saves need, read by this module (`SaveFile`) as play_settings.rs
//! reads its own: a `version = 1` line (`VERSION`), `[section]` lines, `key = value` lines, `#` comments,
//! numbers, `true` / `false` and quoted words (a TOML reader reads the files too). **A line that doesn't
//! read keeps its value's default and is said** (`Warnings`: a file's first `MAX_WARNINGS`, then "and N
//! more"), and the next save drops it. **A key, a flag or a section this build doesn't know** (a later
//! build's) is said and **kept**: written back as it was (settings.toml's `Extra` rule). Each warning is said
//! once a run, however often its file is read.
//!
//! **A file that is there but can't be read** (a folder in its place, no permission, another program holding
//! it, no `version` line, a later build's version, more than 1 MiB) is said once, in the game's words where
//! they fit ("Unable to load unlocked character progress.", h_0e57e2bf; "Unable to load "%s".", h_1fc24bea).
//! **When a load can't read it, or a list at the file's first read of the run, the run never writes it**
//! (`Saves::unreadable`, `Reader`): it knows nothing of what the file holds, as settings.toml's rule has it,
//! and as the game kept its global data (0x7b5f0, the S.vt+0x1ec save, writes `t:\global-data` only once
//! FUN_0007b710 has read it at the start: session+0x5bd bit 3). A load's caller may play on from the defaults
//! (the game's B: go on without saving), and that run never saves them over the file, whatever read it well
//! before. A save's own read that fails, and a list's after the file's first, refuse that save and mark
//! nothing. `Saves::delete` may still remove a marked file: the game's answer A to its message is to delete
//! the file and start from the defaults (FUN_0007bd70).
//!
//! **A lock another program holds for a moment** (a backup tool, an antivirus scan, a sync client: Windows'
//! sharing and lock violations, os errors 32 and 33) is tried again `LOCK_RETRIES` times, `LOCK_WAIT` apart
//! (#860; Reloaded's own, as the Xbox's save disk had no other program to hold a file). One that outlasts
//! them is said like any other failure, and marks the file only for `Saves::load`, whose caller may take the
//! defaults in its place. A list's read and `Saves::load_unless_locked`'s (for a caller that never plays on
//! from the defaults) mark nothing, so a later save may write once the lock has gone.
//!
//! **Writing**: the whole file at once, through a temporary file renamed over the old one (play_settings.rs
//! `write_atomically`), so a crash in the middle leaves the old file whole; a temporary file a crash left is
//! removed before the file is next read (`remove_stale_temps`). A record writes only its own sections, into
//! the file as the disk has it at that moment, so two records of one file (the install file's two, a
//! profile's options and #745's stats) and a later build's sections never take each other's place, their
//! comment lines too. The game wrote its files in place
//! and signed them (`<file>.sig`, XCalculateSignature: FUN_00079130 makes it, FUN_00079250 checks it);
//! Reloaded's are text a player may edit, and aren't signed.
//!
//! **Test runs never read or write the player's saves** (decision 3): a run that leaves the player's folders
//! alone (play_settings.rs `private_run`: a test run, BF_SETTINGS set, a BF_EDITOR_* hook) has no saves
//! folder unless **`BF_SAVES_DIR=<folder>`** names one (in any run; **`BF_SAVES_DIR=none`**: no folder in any
//! run). Without a folder every call does nothing: `load` finds nothing, `create` and `save` write nothing.
//!
//! **The API** (`Saves`, a resource; viewer/docs/saves.md): `list(kind)` the saves of a kind by name, with
//! the game's messages for the ones it can't take (`Listing`); `load::<R>(name, defaults)` one, or
//! `load_unless_locked` for a caller that takes no defaults (a lock doesn't mark the file);
//! `create(&record, defaults)` a new one, refused if its file is there (the game's CREATE_NEW: 0x7dbc0,
//! 0x7e570), or a profile's or a campaign's of its name, which share one name space as the game's saved
//! games (#774); `save(&record, defaults)` one that is there, refused if its file isn't (the game's OPEN_EXISTING:
//! 0x7df10, 0x7f2c0; the install file is made when it isn't there, as the console's were at its start);
//! `delete(kind, name)` one. A record is a `Record` (`GlobalData`, `GlobalFlags`, `GameFiles`, `ProfileSave`,
//! `CampaignSave`; #745's `ProfileStats` and `NewProfile` in play_profile_stats.rs; a later ticket adds its own:
//! its sections, and how it reads and writes them).
//!
//! **Test hooks** (viewer/docs/saves.md): `BF_SAVES_DIR=<folder>|none` (above), and **`BF_SAVE_LOG=1`**: prints
//! the folder (or why there is none) and each read, write, list and delete as it happens; and as Reloaded
//! starts it reads every save the folder holds (`Saves::survey`: the install file, each profile, each
//! campaign, over the game's defaults), so the log shows what is there. The survey changes nothing, not even
//! a stale temporary file (the next read outside it removes one). The plugin adds no system: the schedule is
//! the one Reloaded had without it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use bevy::prelude::{App, Resource};
use bf_viewer::bf::archive::Archive;
use bf_viewer::bf::bxml::{self, Element, SchemaSet, Value as XmlValue};
use bf_viewer::bf::gameflags::{hash_text, name_of, GameFlags};
use bf_viewer::bf::hash::h;

use super::settings::{clip, private_run, read_file, remove_stale_temps, write_atomically, Env, OnDisk, ThumbstickSetup, TriggerSetup, Value, MAX_FILE, MAX_WARNINGS};

/// `BF_SAVES_DIR`: the saves folder to use instead of the player's, in any run, or `none` for no folder.
pub const DIR_HOOK: &str = "BF_SAVES_DIR";
/// `BF_SAVE_LOG`: print the folder, what the start finds in it, and each read, write, list and delete.
pub const LOG_HOOK: &str = "BF_SAVE_LOG";
/// The saves' folder, in the player's settings folder (play_settings.rs `user_folder`): the product owner's
/// decision 3 of 2026-12-13 (#738).
pub const FOLDER: &str = "saves";
/// The install file's name without its extension, in the saves folder itself (its records are `GlobalData`,
/// `GlobalFlags` and `GameFiles`), and the name `Saves::list` gives it.
pub const INSTALL: &str = "install";
/// A save file's extension: its text is TOML's (the module notes).
const EXT: &str = "toml";
/// The save files' format, the `version = 1` each starts with: a file of a later version (a later build's,
/// written another way) is left as it is (`SaveFile::parse`). Reloaded's own: the game's files had none.
pub const VERSION: u32 = 1;
/// The most profiles a player makes: the game's enumeration of the saved games (FUN_0007aa00) counts the
/// profiles from 2, the two built-ins, and takes one while the count is 31 or less: 30 made, 32 in all
/// (leads §1.4).
pub const MAX_PROFILES: usize = 30;
/// The most campaigns: FUN_0007aa00 takes one while its count (from 0) is 31 or less (leads §1.4).
pub const MAX_CAMPAIGNS: usize = 32;
/// How many of a name's characters its file's name keeps (`file_stem`): the map files' 60 (play_editor_maps.rs
/// `MAX_STEM`), Reloaded's own. The game's names are 12 letters at most (ENTER NAME's h_1ef5b830 "12",
/// play_campaign_menus.rs), so only a hand-made file's name is ever cut.
const MAX_STEM: usize = 60;
/// The built-in profiles' names: the English of their name ids h_0a6de845 (DEFAULT) and h_15a3164e
/// (INVERTED), the profile-ids of common's profiles/profile-default.xmb and profile-inverted.xmb
/// (FUN_0007a400 loads the two). A made profile may not be named so, in any case (`Kind::reserved`): one
/// isn't created or saved, and a file named for one (a hand-made `DEFAULT.toml`) isn't listed or loaded. A
/// file of another name that holds one (`PLAYER003.toml` holding `name = "Default"`) is that file's save,
/// `PLAYER003`, by the copy rule (`disk_name`).
pub const BUILT_INS: [&str; 2] = ["DEFAULT", "INVERTED"];

/// The install file's section of the T: drive's `t:\global-data` (0x40dcf4; its defaults are common's
/// default-global-bfdata.xmb): the last profile and campaign.
const GLOBAL_DATA: &str = "global-data";
/// The install file's section of `t:\global-gameflags` (0x40dcc8): the unlocks' flag tree.
const GLOBAL_GAMEFLAGS: &str = "global-gameflags";
/// The install file's section of where the game's files are (#801, `GameFiles`): Reloaded's own, the
/// console had its disc.
const GAME_FILES: &str = "game-files";
/// A profile file's section: the game's `<player-profile>` record (h_125c59b6, FUN_001a3030 reads it).
const PLAYER_PROFILE: &str = "player-profile";
/// A profile file's campaign stats (#745, play_profile_stats.rs `ProfileStats`): the saved game's
/// `coop-playerstats` file (0x40dd94), which the fold after a campaign's world adds to (0x7d6e0).
pub(crate) const COOP_PLAYERSTATS: &str = "coop-playerstats";
/// A profile file's deathmatch and squad deathmatch stats (#745): the saved game's `dm-playerstats` file
/// (0x40dd7c), which the fold after a match's world adds to (0x7d6e0).
pub(crate) const DM_PLAYERSTATS: &str = "dm-playerstats";
/// A campaign file's section of its own values: its name (#741 adds what else it keeps).
const CAMPAIGN: &str = "campaign";
/// A campaign file's flag tree: the saved game's `campaign` file (0x40dd68). The game's `gameflags`
/// (0x40dd1c; `gameflags%s` 0x40dd3c) names the tree's schema, common's schemas/gameflags.xsb, which
/// FUN_00077fb0 loads for a campaign's tree (FUN_0007ab60, FUN_0007b4d0), not a file of the save.
const GAMEFLAGS: &str = "gameflags";
/// The defaults file of the install's flag tree, in common.tgz (0x40dc84: FUN_0007bef0 copies it to
/// `t:\global-gameflags` when there is none).
const GLOBAL_GAMEFLAGS_FILE: &str = "default-global-gameflags.xmb";
/// A new campaign's flag tree, in common.tgz: campaign-bf.xmb's root names it (h_1a468238
/// "default-gameflags", `Game::default_flags`).
const GAMEFLAGS_FILE: &str = "default-gameflags.xmb";
/// The built-in profiles' files, in common.tgz's profiles folder (FUN_0007a400), DEFAULT's and INVERTED's.
const BUILT_IN_FILES: [&str; 2] = ["profile-default.xmb", "profile-inverted.xmb"];

/// The game's words for a T: file it can't read, the unlocks' (h_0e57e2bf; the rest of its message is the
/// A / B choice): what the report of an install file that can't be read says.
const UNREADABLE_INSTALL: &str = "Unable to load unlocked character progress.";
/// The game's words for a saved game it can't read (h_1fc24bea, which 0x7a700 queues with the save's name
/// when FUN_0007a7c0 fails), the rest being "Press 'A' to continue.".
const UNREADABLE_SAVE: &str = "Unable to load \"%s\".";
/// The game's words for more profiles on the disk than it takes (h_12b9d417, from FUN_0007aa00).
const TOO_MANY_PROFILES: &str = "There are too many Player Profiles.  Some will not be available for play.";
/// The game's words for more campaigns on the disk than it takes (h_e246282d, from FUN_0007aa00).
const TOO_MANY_CAMPAIGNS: &str = "There are too many Campaigns.  Some will not be available for play.";
/// The game's refusal of one profile more (h_f8b6c887).
const MAX_PROFILES_MADE: &str = "You have already created the maximum number of player profiles.";
/// The game's refusal of one campaign more (h_0b883796).
const MAX_CAMPAIGNS_MADE: &str = "You have already created the maximum number of campaigns.";
/// The game's refusal of a save of no name (h_06cd8112).
const EMPTY_NAME: &str = "Sorry, you cannot create a saved file with an empty name.";
/// The game's refusal of a new save whose saved game is there already (h_1d9bd84c: XCreateSaveGame's 0xb7,
/// ERROR_ALREADY_EXISTS, at its CREATE_NEW in 0x7dbc0 and FUN_0007f4b0, 0x7dc6d): `create`'s of a file that is
/// there, whatever name it holds, and `save`'s of a file that holds another save's name (`file_stem` makes one
/// file name of `x?` and `x!`, and Windows of `Bob` and `BOB`). The game's two other words for a taken name
/// follow a CREATE_NEW that succeeded, so a player making a profile or a campaign of a taken name never meets
/// them: "Profile name already exists." (h_fdfa4989, 0x7dcf3: the new saved game holds a `profile`) and "A
/// campaign with this name already exists." (h_f4931d0c, 0x7e626: the folder holds a `campaign`). Only a
/// System Link co-op campaign's folder could: FUN_0007f4b0 gives it z:\syslinkcoop\, no saved game, and
/// empties that first (FUN_0007f410 at 0x7f563), so the check finds a file only when the wipe failed.
const NAME_TAKEN: &str = "A saved game by that name already exists.";
/// The game's refusal of a built-in's name for a made profile or campaign (h_16613b37: 0x7dbc0, 0x7df10 and
/// FUN_0007f4b0 compare the name with DEFAULT's and INVERTED's; XCreateSaveGame's 0x52 too).
const RESERVED_NAME: &str = "This name is reserved for default profiles.";
/// What a screen says of a profile's or a campaign's file that isn't there to save into (#771: Reloaded's own
/// words, short enough for the refusal box, without the file's path), after "The profile's save file " or "The
/// campaign's save file " (`shown_reason`).
const GONE: &str = "is missing, so it isn't saved.";
/// As `GONE`, for a file that can't be read: damaged, or held by another program (Reloaded's own).
const DAMAGED: &str = "is damaged or can't be read, so it isn't saved.";
/// As `GONE`, for a write the system refuses, of a new save or of one that is there (Reloaded's own).
const NOT_WRITTEN: &str = "couldn't be written.";
/// As `GONE`, for a delete the system refuses (Reloaded's own).
const NOT_DELETED: &str = "couldn't be deleted.";

/// The string-table ids of the game's words above (string-table-en.xml): a screen shows a refusal in the
/// run's language from its id (`words_id`), where the text here is the log's and the console's. The table's
/// h_16613b37 breaks its line after "reserved", as the game's box shows it (todo/27-saving-progress take04).
const WORDS_IDS: [(&str, u32); 8] = [
    (EMPTY_NAME, 0x06CD_8112),
    (NAME_TAKEN, 0x1D9B_D84C),
    (RESERVED_NAME, 0x1661_3B37),
    (MAX_PROFILES_MADE, 0xF8B6_C887),
    (MAX_CAMPAIGNS_MADE, 0x0B88_3796),
    (TOO_MANY_PROFILES, 0x12B9_D417),
    (TOO_MANY_CAMPAIGNS, 0xE246_282D),
    (UNREADABLE_INSTALL, 0x0E57_E2BF),
];

/// The string-table id of a refusal or a message in the game's words (`WORDS_IDS`), for a screen to show it in
/// the run's language; None for Reloaded's own reasons (a write the system refused, ...), which a screen shows
/// as they are.
pub fn words_id(text: &str) -> Option<u32> {
    WORDS_IDS.iter().find(|(words, _)| *words == text).map(|&(_, id)| id)
}

/// The reason `create`, `save` and `delete` give for a save's file they can't write or delete: for a profile's
/// or a campaign's, Reloaded's plain words (`shown`: `GONE` and the like), which a screen shows in its box as they
/// are (#771); for the install file, `detail` itself (the file's path and why), which only the first-run setup
/// shows (play_setup.rs). The console has the path and why of all three.
fn shown_reason(kind: Kind, shown: &str, detail: String) -> String {
    match kind {
        Kind::Install => detail,
        Kind::Profile | Kind::Campaign => format!("The {}'s save file {shown}", kind.word()),
    }
}

/// Why a new save of this kind may not be named `name`, in the game's words, or None: an empty or blank name
/// (h_06cd8112), a built-in profile's (h_16613b37, `Kind::reserved`), a name whose file is one of `taken`'s,
/// the names the run has of that kind, or of `others`', the names it has of the other (h_1d9bd84c: the
/// game's saved games, profiles and campaigns alike, share one name space on u:\, so XCreateSaveGame
/// refuses a name either has, #774: compared by their files' names in any case, `file_stem`, as the store's
/// CREATE_NEW finds the file), or one more than the game's limit of `taken` (h_f8b6c887, h_0b883796). The
/// checks a new save's DONE makes before `Saves::create` (FUN_00101ef0 for a profile, through the game's
/// S.vt+0x190, 0x7dbc0): `create` makes them against the disk too, and a run without a folder, where `create`
/// writes nothing and finds nothing, makes them here against the run's own lists. For a profile (#744) and a
/// campaign (#741); the install file has no name to refuse.
pub fn name_refusal(kind: Kind, name: &str, taken: &[String], others: &[String]) -> Option<&'static str> {
    if kind == Kind::Install {
        return None;
    }
    if name.trim().is_empty() {
        return Some(EMPTY_NAME);
    }
    if kind.reserved(name) {
        return Some(RESERVED_NAME);
    }
    if name_held(taken, name) || name_held(others, name) {
        return Some(NAME_TAKEN);
    }
    match kind.limit() {
        Some((max, _, made)) if taken.len() >= max => Some(made),
        _ => None,
    }
}

/// Whether one of `held`'s names has `name`'s file: `file_stem` in any case, as the store finds a file (its
/// stems, `Saves::stems_in_use`, are their own). `name_refusal`'s comparison, and the default names'.
pub fn name_held(held: &[String], name: &str) -> bool {
    let stem = file_stem(name).map(|s| s.to_lowercase());
    held.iter().any(|t| file_stem(t).map(|s| s.to_lowercase()) == stem)
}

// ---------------------------------------------------------------------------------------------
// The kinds of save, and their files' names.
// ---------------------------------------------------------------------------------------------

/// A kind of save: one of the game's three stores (the module notes), which says where its files are.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// the install's own file, `install.toml` (the console's T: drive's two files)
    Install,
    /// a profile's, `profiles\<name>.toml` (a profile's saved game on U:)
    Profile,
    /// a campaign's, `campaigns\<name>.toml` (a campaign's saved game on U:)
    Campaign,
}

impl Kind {
    /// The folder of its files in the saves folder; the install file is in the saves folder itself.
    fn folder(self) -> Option<&'static str> {
        match self {
            Kind::Install => None,
            Kind::Profile => Some("profiles"),
            Kind::Campaign => Some("campaigns"),
        }
    }

    /// The kind whose names it shares, one name space with its own: a profile's with the campaigns', a
    /// campaign's with the profiles' (the game's saved games on u:\, #774); none for the install file.
    fn shares_names_with(self) -> Option<Kind> {
        match self {
            Kind::Install => None,
            Kind::Profile => Some(Kind::Campaign),
            Kind::Campaign => Some(Kind::Profile),
        }
    }

    /// The sections this build reads in its files (its records' `Record::write`): a file's other sections are
    /// a later build's, kept as they are. A record of a later ticket adds its sections here (else a load says
    /// them as a later build's).
    pub(crate) fn sections(self) -> &'static [&'static str] {
        match self {
            Kind::Install => &[GLOBAL_DATA, GLOBAL_GAMEFLAGS, GAME_FILES],
            Kind::Profile => &[PLAYER_PROFILE, COOP_PLAYERSTATS, DM_PLAYERSTATS],
            Kind::Campaign => &[CAMPAIGN, GAMEFLAGS],
        }
    }

    /// Whether a save of this kind may not have this name: a built-in profile's (`BUILT_INS`, in any case),
    /// for a profile or a campaign, which the game's saved games share a namespace with (FUN_0007f4b0 refuses
    /// a campaign of the name too). The game compares the console language's words exactly (wcscmp, 0x2eaade).
    fn reserved(self, name: &str) -> bool {
        self != Kind::Install && BUILT_INS.iter().any(|b| b.eq_ignore_ascii_case(name.trim()))
    }

    /// The section its saves' `name` line is in (none in the install file).
    fn name_section(self) -> Option<&'static str> {
        match self {
            Kind::Install => None,
            Kind::Profile => Some(PLAYER_PROFILE),
            Kind::Campaign => Some(CAMPAIGN),
        }
    }

    /// What the log calls one.
    fn word(self) -> &'static str {
        match self {
            Kind::Install => "install file",
            Kind::Profile => "profile",
            Kind::Campaign => "campaign",
        }
    }

    /// The most a player has of it, with the game's words for more on the disk and for making one more
    /// (leads §1.4); the install file is one.
    fn limit(self) -> Option<(usize, &'static str, &'static str)> {
        match self {
            Kind::Install => None,
            Kind::Profile => Some((MAX_PROFILES, TOO_MANY_PROFILES, MAX_PROFILES_MADE)),
            Kind::Campaign => Some((MAX_CAMPAIGNS, TOO_MANY_CAMPAIGNS, MAX_CAMPAIGNS_MADE)),
        }
    }

    /// The comment its files start with: what the file is, then what every save file says (`HEADER`).
    fn header(self) -> String {
        let what = match self {
            Kind::Install => "# Brute Force Reloaded: what this computer keeps for every profile: the characters unlocked for\n\
                              # deathmatch, and the last profile and campaign played (the game kept them on the console's own disk,\n\
                              # t:\\global-gameflags and t:\\global-data); and the folder the first-run setup put the game's files\n\
                              # in, when it isn't `game` beside Reloaded's exe ([game-files]). Delete the file to lock the characters\n\
                              # again (Reloaded then asks for the game's files again, unless they are in `game` beside its exe).\n",
            Kind::Profile => "# Brute Force Reloaded: a player profile, its name and its controller options, and its campaign and\n\
                              # deathmatch stats (the game kept one as a saved game, its `profile`, `coop-playerstats` and\n\
                              # `dm-playerstats` files). Delete the file to delete the profile.\n",
            Kind::Campaign => "# Brute Force Reloaded: a campaign, its name and its flags: its missions' progress, the squad and the\n\
                               # cash (the game kept one as a saved game, its `campaign` file). Delete the file to delete the campaign.\n",
        };
        format!("{what}{HEADER}")
    }
}

/// What every save file's comment says after its own first lines (`Kind::header`).
const HEADER: &str = "# Reloaded writes the whole file when it saves (a comment of your own may not stay): edit it while
# Reloaded is closed. Only what differs from the game's defaults is written: a key at its default is a
# comment, and a flag is `path = value`, its path the game's names (h_xxxxxxxx for a name nobody has
# recovered). A line Reloaded can't read is ignored (the value keeps its default, and Reloaded says so on
# its console) and the next save drops it; a key it doesn't know (a later build's) stays. `version` is the
# file's format: a file of a later one is left as it is.
";

/// The file name a save named `name` has, without its `.toml`: its name with every character but letters,
/// digits, spaces, `_` and `-` made `_` (a file name holds them on every system), `MAX_STEM` of them, and
/// `_` after a name Windows keeps for a device (play_editor_maps.rs `reserved`: CON, COM1 ...): the map
/// files' rule (play_editor_maps.rs `file_name`). None only for an empty or blank name, which the game
/// refuses (h_06cd8112); a name of no letters or digits is all `_` (`???` is `___`). Two names can make one
/// file name (`x?` and `x!`; on Windows `Bob` and `BOB`): the create or save of the second is refused
/// (`NAME_TAKEN`).
pub fn file_stem(name: &str) -> Option<String> {
    let clean: String = name.trim().chars().take(MAX_STEM).map(|c| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-') { c } else { '_' }).collect();
    let mut stem = clean.trim().to_string();
    if stem.is_empty() {
        return None;
    }
    if super::editor_maps::reserved(&stem) {
        stem.push('_');
    }
    Some(stem)
}

/// A made profile's profile-id (the record's +0x1c, h_0d12230b): Reloaded's own, the name hash of its file's
/// name (`file_stem`), where the game hashed its saved game's path (FUN_002383b0, the name hash `h` is).
/// 0 for a name of no file. The hash is of the lower-cased name, so where file names keep their case (Linux)
/// two profiles `Bob` and `BOB` can share an id.
pub fn profile_id(name: &str) -> u32 {
    file_stem(name).map_or(0, |stem| h(&stem))
}

/// A path's file name without its extension, as text.
fn stem_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Whether a file name is a save file's (`.toml`, any case).
fn is_save_file(file: &str) -> bool {
    Path::new(file).extension().is_some_and(|e| e.eq_ignore_ascii_case(EXT))
}

/// The file a temporary file is for, if `file` is one `write_atomically` makes (`<name>.<process number>.tmp`).
fn temp_of(file: &str) -> Option<&str> {
    let (base, pid) = file.strip_suffix(".tmp")?.rsplit_once('.')?;
    (!pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())).then_some(base)
}

/// Where a run's saves are (and why, for the log), or why it has none: `BF_SAVES_DIR=none` none,
/// `BF_SAVES_DIR=<folder>` that folder (in any run; empty is unset), else `saves` in the player's settings
/// folder, but not in a run that leaves the player's folders alone (play_settings.rs `private_run`: a test
/// run, BF_SETTINGS set, a BF_EDITOR_* hook), nor where the system names no settings folder.
fn folder_of(env: &Env) -> (Option<PathBuf>, String) {
    if let Some(dir) = env.get(DIR_HOOK).map(str::trim).filter(|d| !d.is_empty()) {
        if dir.eq_ignore_ascii_case("none") {
            return (None, format!("{DIR_HOOK}=none"));
        }
        return (Some(PathBuf::from(dir)), format!("the folder {DIR_HOOK} names"));
    }
    if let Some(why) = private_run(env) {
        return (None, format!("{why} is set, so this run leaves the player's saves alone, and {DIR_HOOK} names no folder"));
    }
    match env.folder() {
        Some(dir) => (Some(dir.join(FOLDER)), "the player's".into()),
        None => (None, "the system names no settings folder".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// The text: lines, sections, the file.
// ---------------------------------------------------------------------------------------------

/// A key compared with another: its quotes and the spaces round it off, any case, `-` and `_` alike (as
/// settings.toml's keys are found).
fn norm(key: &str) -> String {
    key.trim().trim_matches('"').trim().to_ascii_lowercase().replace('-', "_")
}

/// The text without the spaces round it and its double quotes, if it has a pair: a flag's value may be
/// written quoted or not.
fn unquote(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(text).trim()
}

/// A line without its comment: everything from the first `#` outside a quoted word goes. A `"..."` word may
/// hold `\"` (TOML's basic string), a `'...'` one is as written (its literal string).
fn strip_comment(line: &str) -> &str {
    let (mut basic, mut literal, mut escaped) = (false, false, false);
    for (at, c) in line.char_indices() {
        if basic {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => basic = false,
                _ => {}
            }
        } else if literal {
            literal = c != '\'';
        } else {
            match c {
                '"' => basic = true,
                '\'' => literal = true,
                '#' => return &line[..at],
                _ => {}
            }
        }
    }
    line
}

/// A word as a save file writes it: in double quotes, with TOML's escapes for `"`, `\` and the control
/// characters, so any name reads back as itself (`text_value`). A record of another module writes its
/// words so.
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A save file's word as its text: a `"..."` one with its escapes read (`\"`, `\\`, `\n`, `\t`, `\r`, `\b`,
/// `\f`, `\uXXXX`, `\UXXXXXXXX`: TOML's basic string), a `'...'` one as it is (its literal string), a word
/// without quotes as it is (as settings.toml reads one); or what is wrong with it. A record of another
/// module reads its words so.
pub(crate) fn text_value(text: &str) -> Result<String, String> {
    let text = text.trim();
    if let Some(body) = text.strip_prefix('\'') {
        return body.strip_suffix('\'').map(str::to_string).ok_or_else(|| "a quoted word needs its closing '".into());
    }
    let Some(body) = text.strip_prefix('"') else { return Ok(text.to_string()) };
    let mut out = String::new();
    let mut chars = body.chars();
    loop {
        match chars.next() {
            None => return Err("a quoted word needs its closing \"".into()),
            Some('"') if chars.as_str().trim().is_empty() => return Ok(out),
            Some('"') => return Err("something follows the quoted word".into()),
            Some('\\') => {
                let c = match chars.next() {
                    Some('"') => '"',
                    Some('\\') => '\\',
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some('b') => '\u{8}',
                    Some('f') => '\u{c}',
                    Some(u @ ('u' | 'U')) => {
                        let digits: String = chars.by_ref().take(if u == 'u' { 4 } else { 8 }).collect();
                        let n = if u == 'u' { 4 } else { 8 };
                        (digits.len() == n && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(&digits, 16).ok()).flatten().and_then(char::from_u32)
                            .ok_or_else(|| format!("\\{u} needs {n} hex digits of a character"))?
                    }
                    _ => return Err("an escape TOML hasn't (\\\" \\\\ \\n \\t \\uXXXX ...)".into()),
                };
                out.push(c);
            }
            Some(c) => out.push(c),
        }
    }
}

/// A `key = value` line of a save file or one a record writes, or a comment line of a section.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// the key as written, without the spaces round it (empty for a comment line: a record's, or one a
    /// section of the file had)
    pub key: String,
    /// the value's text: what follows the `=`, without its comment and the spaces round it
    pub value: String,
    /// its line in the file (from 1), for the warnings; 0 for one a record made
    at: usize,
    /// the line as it is written back: as the file had it (its comment too) for one that was read, `key =
    /// value` for one a record made
    raw: String,
}

impl Line {
    /// A line a record writes.
    pub fn new(key: &str, value: String) -> Line {
        Line { raw: format!("{key} = {value}"), key: key.to_string(), value, at: 0 }
    }

    /// A comment a record writes (a value at its default, as settings.toml shows one: `# vibration =
    /// true`). A section's comment lines stay through a save of another record's sections, and go when its
    /// own record writes it (`SaveFile::set_section`), which makes its own again.
    pub fn comment(text: &str) -> Line {
        Line { key: String::new(), value: String::new(), at: 0, raw: format!("# {text}") }
    }

    /// Whether its key is `name` (`norm`: any case, `-` and `_` alike).
    pub fn is(&self, name: &str) -> bool {
        !self.key.is_empty() && norm(&self.key) == norm(name)
    }
}

/// A `[section]` of a save file: its name as written, and its lines in the file's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    /// the name in its `[...]` line, compared in any case
    name: String,
    /// its `key = value` lines and its comment lines (a section written twice is one: the second's lines
    /// follow the first's)
    lines: Vec<Line>,
}

impl Section {
    /// Its `key = value` lines, in the file's order (not its comments).
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(|l| !l.key.is_empty())
    }

    /// The last line of this key (a key written twice: the later line is the one read, as settings.toml's).
    pub fn get(&self, key: &str) -> Option<&Line> {
        self.lines.iter().rev().find(|l| l.is(key))
    }
}

/// A save file's text, read (`parse`), changed by the records (`set_section`) and written back (`render`):
/// the lines before its first section (its `version`, which `render` writes again, aside), and its sections.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveFile {
    /// the `key = value` lines before the first section other than `version`: a later build's, kept
    top: Vec<Line>,
    /// the sections, in the file's order (a record's new one at the end)
    sections: Vec<Section>,
}

impl SaveFile {
    /// Reads a file's text. A line that isn't `[section]` or `key = value` is said in `warn` and left out (so
    /// the next save drops it). A section's comment lines are kept in it (`Line::comment`); the ones before
    /// the first section go, as `render` writes the header again. The file must start with its `version`: one
    /// of no version (not a save file), of a later one (a later build's, which may write its files another
    /// way) or of one that isn't a number can't be read, and why is the error.
    fn parse(text: &str, warn: &mut Warnings) -> Result<SaveFile, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut file = SaveFile::default();
        let mut version = None;
        // (the section the lines are under: None before the first)
        let mut current: Option<usize> = None;
        for (i, raw) in text.lines().enumerate() {
            let at = i + 1;
            let body = strip_comment(raw).trim();
            if body.is_empty() {
                if let (Some(s), true) = (current, raw.trim_start().starts_with('#')) {
                    file.sections[s].lines.push(Line { key: String::new(), value: String::new(), at, raw: raw.trim().to_string() });
                }
                continue;
            }
            if let Some(rest) = body.strip_prefix('[') {
                match rest.strip_suffix(']').map(|name| name.trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())) {
                    Some("") => warn.at(at, raw, "a section line needs a name; ignored"),
                    Some(name) => current = Some(file.section_index(name)),
                    None => warn.at(at, raw, "a section line needs its closing ]; ignored"),
                }
                continue;
            }
            let Some((key, value)) = body.split_once('=').filter(|(key, _)| !key.trim().is_empty()) else {
                warn.at(at, raw, "not `key = value`; ignored");
                continue;
            };
            let line = Line { key: key.trim().to_string(), value: value.trim().to_string(), at, raw: raw.trim().to_string() };
            match current {
                Some(s) => file.sections[s].lines.push(line),
                None if line.is("version") => version = Some(line),
                None => file.top.push(line),
            }
        }
        let Some(line) = version else {
            return Err(format!("no `version = {VERSION}` line: not a save file of Reloaded's"));
        };
        match unquote(&line.value).parse::<u32>() {
            Ok(v) if (1..=VERSION).contains(&v) => Ok(file),
            Ok(v) if v > VERSION => Err(format!("version {v}: a later build of Reloaded wrote it (this one reads {VERSION})")),
            _ => Err(format!("line {}: `{}`: not a version of Reloaded's save files", line.at, clip(&line.raw))),
        }
    }

    /// The place of the section of this name (any case), made at the end if the file hasn't one.
    fn section_index(&mut self, name: &str) -> usize {
        if let Some(i) = self.sections.iter().position(|s| s.name.eq_ignore_ascii_case(name)) {
            return i;
        }
        self.sections.push(Section { name: name.to_string(), lines: vec![] });
        self.sections.len() - 1
    }

    /// The section of this name (any case), if the file has it.
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name.eq_ignore_ascii_case(name))
    }

    /// Puts a record's lines in its section (made at the end if the file hasn't one): `lines` first, then the
    /// `key = value` lines the section had that `keep` keeps (the keys this build doesn't know, a later
    /// build's, as they were). The rest go: the ones the record wrote again, the ones that didn't read, and
    /// the section's comments (the record's `lines` hold its own).
    pub fn set_section(&mut self, name: &str, lines: Vec<Line>, keep: impl Fn(&Line) -> bool) {
        let i = self.section_index(name);
        let section = &mut self.sections[i];
        let kept: Vec<Line> = section.lines.drain(..).filter(|l| !l.key.is_empty() && keep(l)).collect();
        section.lines = lines;
        section.lines.extend(kept);
    }

    /// The file's text: its kind's comment (`Kind::header`), its version, the lines kept before the first
    /// section, then each section.
    fn render(&self, kind: Kind) -> String {
        let mut out = kind.header();
        out.push_str(&format!("\nversion = {VERSION}\n"));
        for line in &self.top {
            out.push_str(&line.raw);
            out.push('\n');
        }
        for section in &self.sections {
            out.push_str(&format!("\n[{}]\n", section.name));
            for line in &section.lines {
                out.push_str(&line.raw);
                out.push('\n');
            }
        }
        out
    }
}

/// What reading one file says on the console (play_settings.rs's rule): the first `MAX_WARNINGS`, then only
/// how many more ("and 7 more"), each naming the file and the line. Each has a key without its line number
/// (`Saves::say` says a key once a run): a kept line a save has moved isn't said again for its new number.
pub struct Warnings {
    /// the file, as the warnings name it
    label: String,
    /// the ones to say: each one's key and its text
    list: Vec<(String, String)>,
    /// the ones past the limit, counted
    more: usize,
    /// the keys met, said or counted
    seen: HashSet<String>,
}

impl Warnings {
    /// The warnings of the file at `path`.
    fn new(path: &Path) -> Warnings {
        Warnings { label: path.display().to_string(), list: vec![], more: 0, seen: HashSet::new() }
    }

    /// Adds one of this key, unless it was met already (two lines alike are one warning), or only counts it
    /// once the limit is reached.
    fn push(&mut self, key: String, text: String) {
        if !self.seen.insert(key.clone()) {
            return;
        }
        if self.list.len() < MAX_WARNINGS {
            self.list.push((key, text));
        } else {
            self.more += 1;
        }
    }

    /// Says something of the file (its key the text itself): a record's word on a section, say.
    pub(crate) fn say(&mut self, text: String) {
        self.push(text.clone(), text);
    }

    /// Says what is wrong with the file's line `at` (from 1), which reads `raw`.
    fn at(&mut self, at: usize, raw: &str, why: &str) {
        let shown = clip(raw.trim());
        self.push(format!("{}|{shown}|{why}", self.label), format!("saves: {}, line {at}: `{shown}`: {why}", self.label));
    }

    /// Says what is wrong with a line.
    pub fn line(&mut self, line: &Line, why: &str) {
        self.at(line.at, &line.raw, why);
    }

    /// The warnings to say, keys and texts: the ones said, and the count of the rest.
    fn finish(mut self) -> Vec<(String, String)> {
        if self.more > 0 {
            let text = format!("saves: {}: and {} more", self.label, self.more);
            self.list.push((text.clone(), text));
        }
        self.list
    }
}

// ---------------------------------------------------------------------------------------------
// Flag trees in a section.
// ---------------------------------------------------------------------------------------------

/// A record's path as a save file's key: its names joined by `.`, each its known name (`gameflags::name_of`)
/// or `h_xxxxxxxx` (`campaign.difficulty-setting`, `unlocked.characters.h_048b8580`).
pub fn path_text(path: &[u32]) -> String {
    path.iter().map(|&n| name_of(n).map_or_else(|| format!("h_{n:08x}"), str::to_string)).collect::<Vec<_>>().join(".")
}

/// A save file's key as a record's path: its names, between `.` or `/`, each a name hash `h_xxxxxxxx` or a
/// name (hashed, so in any case: `bf::hash::h`). None if a name is empty (`a..b`).
pub fn parse_path(key: &str) -> Option<Vec<u32>> {
    key.trim().split(['.', '/']).map(|part| {
        let part = part.trim().trim_matches('"').trim();
        (!part.is_empty()).then(|| hash_text(part).unwrap_or_else(|| h(part)))
    }).collect()
}

/// A flag section's lines over a fresh copy of the defaults (what a new tree is, as a new campaign's is a
/// copy of common's default-gameflags.xmb): each `path = value` line sets its record, the value read as the
/// record's type keeps it (`FlagValue::parse_as`). What doesn't read is said and the record keeps its value;
/// a path to a folder of flags is a mistake (said, and the next save drops it); a path the defaults haven't
/// (a later build's, or another defaults file's) is said and kept (`kept_flag`). A record of another module
/// with a flag tree of its own reads it so. (#745's stats aren't a flag tree: play_profile_stats.rs reads and
/// writes their sections itself.)
pub(crate) fn read_flags(section: Option<&Section>, defaults: &GameFlags, warn: &mut Warnings) -> GameFlags {
    let mut tree = defaults.clone();
    let Some(section) = section else { return tree };
    let mut set = HashSet::new();
    for line in section.lines() {
        let Some(path) = parse_path(&line.key) else {
            warn.line(line, "not a flag's path (a name between each `.`); ignored");
            continue;
        };
        match tree.get(&path) {
            Some((value, _)) => match value.parse_as(unquote(&line.value)) {
                Ok(v) => {
                    tree.set(&path, v);
                    set.insert(path);
                }
                Err(why) => warn.line(line, &format!("{why}; the {} stays", if set.contains(&path) { "earlier line's value" } else { "default" })),
            },
            None if tree.is_folder(&path) => warn.line(line, "a folder of flags, not one flag; ignored"),
            None => warn.line(line, "no flag at that path in the defaults (a later build's?): its line is kept as it is"),
        }
    }
    tree
}

/// Whether a flag section's line is one to keep as it is when its record writes the section: a path the
/// defaults haven't (`read_flags`). The defaults' own paths are the record's to write, and a line that isn't
/// a path goes. A tree that grows at run time keeps its grown records only if its record puts them in the
/// defaults it passes here, or writes them itself.
pub(crate) fn kept_flag(line: &Line, defaults: &GameFlags) -> bool {
    parse_path(&line.key).is_some_and(|path| defaults.get(&path).is_none() && !defaults.is_folder(&path))
}

/// The records of `tree` whose value isn't the defaults' at their path (or that the defaults haven't), as
/// `path = value` lines in the tree's order. A path the tree has twice (two records of one name in a folder:
/// none in the game's files) is written once, the first's, the one a path finds (FUN_000782c0).
pub(crate) fn changed_flags(tree: &GameFlags, defaults: &GameFlags) -> Vec<Line> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for (path, value, _) in tree.records(&[]) {
        if seen.insert(path.clone()) && defaults.value(&path) != Some(value) {
            out.push(Line::new(&path_text(&path), value.show()));
        }
    }
    out
}

/// A flag section's lines: a comment naming the defaults file, then `changed_flags`.
pub(crate) fn flag_section(tree: &GameFlags, defaults: &GameFlags, file: &str) -> Vec<Line> {
    let mut lines = vec![Line::comment(&format!("only the flags that differ from the game's common/{file}"))];
    lines.extend(changed_flags(tree, defaults));
    lines
}

/// Some lines for the log: the first six, then how many more.
fn sample(lines: &[Line]) -> String {
    const SHOWN: usize = 6;
    if lines.is_empty() {
        return String::new();
    }
    let shown: Vec<&str> = lines.iter().take(SHOWN).map(|l| l.raw.as_str()).collect();
    let more = if lines.len() > SHOWN { format!(" and {} more", lines.len() - SHOWN) } else { String::new() };
    format!(": {}{more}", shown.join(", "))
}

// ---------------------------------------------------------------------------------------------
// The records.
// ---------------------------------------------------------------------------------------------

/// What a save file holds, or a part of it (a later ticket's sections in a file another record started): how
/// it is read from the file's text and written back into it. `Saves::load` reads one, `Saves::create` writes a
/// new one's file, `Saves::save` writes one into its file. A later ticket's record is one more of these: its
/// kind, its sections (`Kind::sections`), and how it reads and writes them; a record that only adds sections
/// to another's file (#745's stats in a profile's) is saved, never created, so it makes no file of its own.
pub trait Record: Sized {
    /// the kind of save it is: where its file is
    const KIND: Kind;
    /// what it is read over and compared with: a flag tree's defaults, or nothing
    type Defaults: ?Sized;

    /// Its save's name (`file_stem` makes its file's name from it); the install file's is `INSTALL`.
    fn name(&self) -> &str;

    /// Whether it may be created or saved, with the game's words if not (a built-in profile: `ProfileSave`'s).
    /// Most may. A built-in's name is the store's refusal for every record (`Kind::reserved`).
    fn check(&self) -> Result<(), String> {
        Ok(())
    }

    /// The record the save named `name` holds, read from its file over the defaults: what doesn't read is
    /// said in `warn` and keeps its default, a key this build doesn't know is said (and stays in the file).
    fn read(name: &str, file: &SaveFile, defaults: &Self::Defaults, warn: &mut Warnings) -> Self;

    /// Puts it in the file (`SaveFile::set_section`): its own sections only, only what differs from the
    /// defaults, and the lines of them this build doesn't know kept.
    fn write(&self, file: &mut SaveFile, defaults: &Self::Defaults);

    /// What BF_SAVE_LOG says it holds.
    fn describe(&self, defaults: &Self::Defaults) -> String;
}

/// The install file's `[global-data]` (`install.toml`): the console's `t:\global-data` (0x40dcf4, from
/// common's default-global-bfdata.xmb), the last profile and campaign played, which the game saves with
/// 0x7b5f0 (S.vt+0x1ec) at START on a join page (FUN_00102210; #741 and #743 set them there) and at AUDIO
/// PREFERENCES' A (FUN_00105170, for its volumes: settings.toml's here). It is a record of its own, apart
/// from the unlocks' (`GlobalFlags`), as the game had a file and a saver for each: each writes only its own
/// section, so a copy of one that a ticket holds never undoes what another saved in the other. Its volumes
/// and two bools aren't Reloaded's (settings.toml has the volumes). **A resource** (`plugin`): the run's one
/// copy, read as Reloaded starts (the game kept the record it read at its start, session+0x590, FUN_0007b710,
/// and 0x7b5f0 writes that one), which a screen changes and saves (`Saves::save`): the last profile at each
/// choice of one (#744, play_profiles.rs: Reloaded's own moment), the last campaign (#741).
#[derive(Clone, Debug, Default, PartialEq, Resource)]
pub struct GlobalData {
    /// the last profile played, by name (`BUILT_INS`' for DEFAULT and INVERTED): the T: drive's
    /// `global-data` keeps its id (`last-profile`, h_f4ba9112, the record's +8); none at first
    pub last_profile: Option<String>,
    /// the last campaign played, by name: `global-data`'s `last-campaign` (h_0e0c0922, the record's +0); none
    /// at first
    pub last_campaign: Option<String>,
}

/// The keys of the install file's `[global-data]` (`GlobalData`).
const GLOBAL_DATA_KEYS: [&str; 2] = ["last_profile", "last_campaign"];

impl Record for GlobalData {
    const KIND: Kind = Kind::Install;
    type Defaults = ();

    fn name(&self) -> &str {
        INSTALL
    }

    fn read(_: &str, file: &SaveFile, _: &(), warn: &mut Warnings) -> GlobalData {
        let mut data = GlobalData::default();
        for line in file.section(GLOBAL_DATA).into_iter().flat_map(Section::lines) {
            let slot = if line.is(GLOBAL_DATA_KEYS[0]) {
                &mut data.last_profile
            } else if line.is(GLOBAL_DATA_KEYS[1]) {
                &mut data.last_campaign
            } else {
                warn.line(line, "no such key in this build (a later build's?): its line is kept as it is");
                continue;
            };
            match text_value(&line.value) {
                Ok(name) => *slot = Some(name).filter(|n| !n.trim().is_empty()),
                Err(why) => warn.line(line, &format!("{why}; ignored")),
            }
        }
        data
    }

    fn write(&self, file: &mut SaveFile, _: &()) {
        let mut lines = vec![];
        for (key, name) in GLOBAL_DATA_KEYS.iter().zip([&self.last_profile, &self.last_campaign]) {
            if let Some(name) = name {
                lines.push(Line::new(key, quote(name)));
            }
        }
        file.set_section(GLOBAL_DATA, lines, |l| !GLOBAL_DATA_KEYS.iter().any(|k| l.is(k)));
    }

    fn describe(&self, _: &()) -> String {
        let shown = |name: &Option<String>| name.as_ref().map_or_else(|| "none".to_string(), |n| format!("{n:?}"));
        format!("last profile {}, last campaign {}", shown(&self.last_profile), shown(&self.last_campaign))
    }
}

/// The install file's `[game-files]` (#801): the folder the first-run setup put the game's files in, when
/// it isn't `game` beside the exe (play_setup.rs; game_dir.rs `choose`, which the lookup reads before
/// `game` beside the exe). Reloaded's own record: the console read its disc. The setup saves it as its
/// copy starts, so a copy that stops part way is found and finished at the next start; `start` reads it
/// before anything looks for the game's files. A folder of the player's, as Windows names it: a path
/// that isn't Unicode (a lone UTF-16 half, which no folder a player names has) is written as near as
/// TOML's text allows (`to_string_lossy`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameFiles {
    /// the folder that holds `default.xbe` and `data\` (game_dir.rs `Lookup::home`); None: `game` beside
    /// the exe, the default, which isn't written
    pub folder: Option<PathBuf>,
}

/// The key of the install file's `[game-files]` (`GameFiles`).
const GAME_FILES_KEY: &str = "folder";

impl Record for GameFiles {
    const KIND: Kind = Kind::Install;
    type Defaults = ();

    fn name(&self) -> &str {
        INSTALL
    }

    fn read(_: &str, file: &SaveFile, _: &(), warn: &mut Warnings) -> GameFiles {
        let mut files = GameFiles::default();
        for line in file.section(GAME_FILES).into_iter().flat_map(Section::lines) {
            if !line.is(GAME_FILES_KEY) {
                warn.line(line, "no such key in this build (a later build's?): its line is kept as it is");
                continue;
            }
            match text_value(&line.value) {
                Ok(folder) => files.folder = Some(PathBuf::from(folder.trim())).filter(|f| !f.as_os_str().is_empty()),
                Err(why) => warn.line(line, &format!("{why}; ignored")),
            }
        }
        files
    }

    fn write(&self, file: &mut SaveFile, _: &()) {
        let lines = match &self.folder {
            Some(folder) => vec![Line::new(GAME_FILES_KEY, quote(&folder.to_string_lossy()))],
            None => vec![Line::comment(&format!("{GAME_FILES_KEY} = \"...\": none, so the game's files are in `game` beside Reloaded's exe"))],
        };
        file.set_section(GAME_FILES, lines, |l| !l.is(GAME_FILES_KEY));
    }

    fn describe(&self, _: &()) -> String {
        self.folder.as_ref().map_or_else(|| "the game's files in `game` beside the exe".to_string(), |f| format!("the game's files in {}", f.display()))
    }
}

/// The run's saves as Reloaded starts (play.rs `main`, before anything looks for the game's files): the
/// `Saves` of this run's environment (`plugin` puts this one in the app, so what its read said isn't said
/// twice), and the folder the first-run setup put the game's files in (#801: the install file's
/// `GameFiles`), set for the run's lookup (game_dir.rs `choose`). A run without a saves folder (a test run
/// without BF_SAVES_DIR) reads none, nor does a file that can't be read (said, and then never written this
/// run, `Saves::load`, even one only held by another program past the retries, as the lookup takes its
/// defaults): it has `game` beside the exe and the developers' places then.
pub fn start() -> Saves {
    let mut saves = Saves::new(&Env::current());
    if let Some(files) = saves.load::<GameFiles>(INSTALL, &()).ok().flatten() {
        if let Some(folder) = &files.folder {
            saves.note(|| format!("saves: the game's files are looked for first in {} (the install file's [{GAME_FILES}])", folder.display()));
        }
        bf_viewer::game_dir::choose(files.folder);
    }
    saves
}

/// The install file's `[global-gameflags]`: the console's `t:\global-gameflags` (0x40dcc8), the characters
/// unlocked for deathmatch, `unlocked/characters/<type>` (26 bools, #739's), which the game saves with
/// FUN_0007ba50 at a zone's end and a mission's end. Its defaults are common's default-global-gameflags.xmb
/// (`SaveDefaults::global_gameflags`; FUN_0007bef0 copies that file when the console has none). A record of
/// its own, apart from `GlobalData` (its notes).
#[derive(Clone, Debug)]
pub struct GlobalFlags {
    /// the unlocks' tree, over the defaults
    pub flags: GameFlags,
}

impl GlobalFlags {
    /// A new install's: the unlocks as the defaults have them (play_unlocks.rs takes it when there is no file,
    /// or one that can't be read, #739).
    pub fn new(defaults: &GameFlags) -> GlobalFlags {
        GlobalFlags { flags: defaults.clone() }
    }
}

impl Record for GlobalFlags {
    const KIND: Kind = Kind::Install;
    type Defaults = GameFlags;

    fn name(&self) -> &str {
        INSTALL
    }

    fn read(_: &str, file: &SaveFile, defaults: &GameFlags, warn: &mut Warnings) -> GlobalFlags {
        GlobalFlags { flags: read_flags(file.section(GLOBAL_GAMEFLAGS), defaults, warn) }
    }

    fn write(&self, file: &mut SaveFile, defaults: &GameFlags) {
        file.set_section(GLOBAL_GAMEFLAGS, flag_section(&self.flags, defaults, GLOBAL_GAMEFLAGS_FILE), |l| kept_flag(l, defaults));
    }

    fn describe(&self, defaults: &GameFlags) -> String {
        let flags = changed_flags(&self.flags, defaults);
        format!("{} of the unlock flags differ from the defaults{}", flags.len(), sample(&flags))
    }
}

/// The attribute names of the game's `<player-profile>` record that `ProfileSave::from_record` reads
/// (FUN_001a3030; common/profiles/profile-default.xml): the profile-id (h_0d12230b).
const H_PROFILE_ID: u32 = h("profile-id");
/// h_fc12cf66, the record's +0x20: **built in** (true in common's two files, 0 in a made profile: 0x7db00;
/// the list fill FUN_00101a30 skips one unless asked, the profile save 0x7df10 refuses one; its name isn't
/// recovered: leads §1.2).
const H_BUILT_IN: u32 = 0xFC12_CF66;
/// `aim-sensitivity` (h_097a1c2e): Look Sensitivity, 0.5 in both files.
const H_AIM_SENSITIVITY: u32 = h("aim-sensitivity");
/// `vibration-enabled` (h_f189231f): true in both.
const H_VIBRATION: u32 = h("vibration-enabled");
/// `legacy-stick-enabled` (h_e4cd4901): Thumbstick Setup's LEGACY; false in both.
const H_LEGACY_STICK: u32 = h("legacy-stick-enabled");
/// `stick-invert-enabled` (h_160d7ccc): Thumbstick Setup's LEFTY; false in both.
const H_STICK_INVERT: u32 = h("stick-invert-enabled");
/// `trigger-invert-enabled` (h_0f3499e2): Trigger Setup's LEFTY; false in both.
const H_TRIGGER_INVERT: u32 = h("trigger-invert-enabled");
/// `aim-invert-enabled` (h_e33245af): AIMING INVERTED; false in DEFAULT's file, true in INVERTED's.
const H_AIM_INVERT: u32 = h("aim-invert-enabled");

/// A profile's controller options: the game's PROFILE OPTIONS and its pause menu's AIMING (FUN_001a3030 reads
/// them from a `<player-profile>`), with settings.toml's keys and words (play_settings.rs: `aim_invert`,
/// `look_sensitivity`, `trigger_setup`, `thumbstick_setup`, `vibration`), which they move from (#744, the
/// product owner's decision 2). The defaults are DEFAULT's (common/profiles/profile-default.xmb), which a
/// made profile starts from (0x7db00 copies DEFAULT's record), and settings.toml's own defaults (a test holds
/// the three to one another).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileOptions {
    /// AIMING, `aim-invert-enabled`: false (true in INVERTED)
    pub aim_invert: bool,
    /// Look Sensitivity, `aim-sensitivity`, 0 to 1: 0.5
    pub look_sensitivity: f32,
    /// Trigger Setup, `trigger-invert-enabled`: DEFAULT (false)
    pub trigger_setup: TriggerSetup,
    /// Thumbstick Setup, `stick-invert-enabled` (LEFTY) and `legacy-stick-enabled` (LEGACY): DEFAULT (both
    /// false)
    pub thumbstick_setup: ThumbstickSetup,
    /// Controller Vibration, `vibration-enabled`: on
    pub vibration: bool,
}

impl Default for ProfileOptions {
    /// DEFAULT's (the field docs).
    fn default() -> Self {
        ProfileOptions { aim_invert: false, look_sensitivity: 0.5, trigger_setup: TriggerSetup::Default, thumbstick_setup: ThumbstickSetup::Default, vibration: true }
    }
}

/// The keys of a profile file's `[player-profile]` this build writes: the name, then the options
/// (`ProfileOptions`, settings.toml's keys).
const PROFILE_KEYS: [&str; 6] = ["name", "aim_invert", "look_sensitivity", "trigger_setup", "thumbstick_setup", "vibration"];

impl ProfileOptions {
    /// The options a `[player-profile]` section gives over DEFAULT's: each key read with settings.toml's
    /// words (play_settings.rs `Value`); what doesn't read is said and keeps its default, a Look Sensitivity
    /// outside 0 to 1 is kept inside (settings.toml's range) and said, a key this build doesn't know is said
    /// (and stays in the file).
    fn read(section: Option<&Section>, warn: &mut Warnings) -> ProfileOptions {
        /// Sets `slot` from the line's value, or says why it can't.
        fn set<T: Value>(slot: &mut T, line: &Line, warn: &mut Warnings) {
            match T::parse(&line.value) {
                Ok(v) => *slot = v,
                Err(why) => warn.line(line, &format!("{why}; the default stays")),
            }
        }
        let mut o = ProfileOptions::default();
        for line in section.into_iter().flat_map(Section::lines) {
            match norm(&line.key).as_str() {
                "name" => {}
                "aim_invert" => set(&mut o.aim_invert, line, warn),
                "look_sensitivity" => {
                    set(&mut o.look_sensitivity, line, warn);
                    let kept = o.look_sensitivity.clamp(0.0, 1.0);
                    if kept != o.look_sensitivity {
                        warn.line(line, &format!("outside 0.0 to 1.0, kept at {}", kept.show()));
                        o.look_sensitivity = kept;
                    }
                }
                "trigger_setup" => set(&mut o.trigger_setup, line, warn),
                "thumbstick_setup" => set(&mut o.thumbstick_setup, line, warn),
                "vibration" => set(&mut o.vibration, line, warn),
                _ => warn.line(line, "no profile option by that name in this build (a later build's?): its line is kept as it is"),
            }
        }
        o
    }

    /// The options' lines: each that differs from DEFAULT's as `key = value`, each at its default as a
    /// comment (as settings.toml writes them, so a player sees the keys).
    fn lines(&self) -> Vec<Line> {
        let d = ProfileOptions::default();
        let line = |key: &str, shown: String, default: String| if shown == default { Line::comment(&format!("{key} = {shown}")) } else { Line::new(key, shown) };
        vec![
            line(PROFILE_KEYS[1], self.aim_invert.show(), d.aim_invert.show()),
            line(PROFILE_KEYS[2], self.look_sensitivity.show(), d.look_sensitivity.show()),
            line(PROFILE_KEYS[3], self.trigger_setup.show(), d.trigger_setup.show()),
            line(PROFILE_KEYS[4], self.thumbstick_setup.show(), d.thumbstick_setup.show()),
            line(PROFILE_KEYS[5], self.vibration.show(), d.vibration.show()),
        ]
    }
}

/// A player profile (`profiles\<name>.toml`): the game's profile record (0x3c bytes, leads §1.2: its name,
/// profile-id, built-in flag and options). DEFAULT and INVERTED are built in, from common's files
/// (`SaveDefaults::built_ins`), and are never saved (0x7df10 refuses them).
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileSave {
    /// its name, as the player typed it (ENTER NAME, 12 letters at most) or a built-in's (`BUILT_INS`)
    pub name: String,
    /// the game's profile-id (the record's +0x1c, h_0d12230b): a built-in's from its file (h_0a6de845,
    /// h_15a3164e), a made one's `profile_id`
    pub id: u32,
    /// built in (h_fc12cf66, the record's +0x20): the game never saves one (0x7df10) nor keeps its stats
    /// (0x7d6e0 returns for one, silently: the string table's "Profile stats will not be saved for Default or
    /// Inverted profiles.", h_ec01474d, is shown by no code; #745, play_profile_stats.rs)
    pub built_in: bool,
    /// its controller options
    pub options: ProfileOptions,
}

impl ProfileSave {
    /// A new profile of this name: DEFAULT's options (0x7dbc0 makes its record from DEFAULT's, 0x7db00), not
    /// built in, its id `profile_id`.
    pub fn new(name: &str) -> ProfileSave {
        ProfileSave { name: name.to_string(), id: profile_id(name), built_in: false, options: ProfileOptions::default() }
    }

    /// DEFAULT and INVERTED as common's two files hold them (`SaveDefaults::built_ins` reads the files; a test
    /// holds the two to these, so the run needn't open common.tgz for them): their names (`BUILT_INS`), their
    /// profile-ids h_0a6de845 and h_15a3164e, built in, DEFAULT's options, and INVERTED's the same but AIMING
    /// (`aim-invert-enabled` true, the one attribute the files differ in).
    pub fn built_ins() -> [ProfileSave; 2] {
        let default = ProfileSave { name: BUILT_INS[0].to_string(), id: 0x0A6D_E845, built_in: true, options: ProfileOptions::default() };
        let inverted = ProfileSave {
            name: BUILT_INS[1].to_string(),
            id: 0x15A3_164E,
            built_in: true,
            options: ProfileOptions { aim_invert: true, ..ProfileOptions::default() },
        };
        [default, inverted]
    }

    /// The profile a game's `<player-profile>` record holds (a built-in's file, common/profiles/*.xmb), named
    /// `name`: its profile-id, built-in flag and options as FUN_001a3030 reads them (the thumbstick's two
    /// bools as Thumbstick Setup's four words; the sound volumes and the voice mask h_0f8319d2 aren't
    /// Reloaded's: its volumes are settings.toml's). A missing attribute keeps DEFAULT's value.
    pub fn from_record(record: &Element, name: &str) -> ProfileSave {
        let flag = |key: u32, default: bool| match record.attr(key) {
            Some(XmlValue::Bool(b)) => *b,
            Some(XmlValue::Int(n)) => *n != 0,
            Some(XmlValue::Str(s)) => s.trim().eq_ignore_ascii_case("true") || s.trim() == "1",
            _ => default,
        };
        let id = match record.attr(H_PROFILE_ID) {
            Some(XmlValue::Hash(n)) => *n,
            Some(XmlValue::Int(n)) => *n as u32,
            Some(XmlValue::Str(s)) => hash_text(s.trim()).unwrap_or_else(|| h(s.trim())),
            _ => profile_id(name),
        };
        let d = ProfileOptions::default();
        let sensitivity = record.attr(H_AIM_SENSITIVITY).and_then(|v| v.as_f32().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))).unwrap_or(d.look_sensitivity);
        let options = ProfileOptions {
            aim_invert: flag(H_AIM_INVERT, d.aim_invert),
            look_sensitivity: sensitivity.clamp(0.0, 1.0),
            trigger_setup: if flag(H_TRIGGER_INVERT, false) { TriggerSetup::Lefty } else { TriggerSetup::Default },
            thumbstick_setup: match (flag(H_LEGACY_STICK, false), flag(H_STICK_INVERT, false)) {
                (false, false) => ThumbstickSetup::Default,
                (false, true) => ThumbstickSetup::Lefty,
                (true, false) => ThumbstickSetup::Legacy,
                (true, true) => ThumbstickSetup::LegacyLeft,
            },
            vibration: flag(H_VIBRATION, d.vibration),
        };
        ProfileSave { name: name.to_string(), id, built_in: flag(H_BUILT_IN, false), options }
    }
}

impl Record for ProfileSave {
    const KIND: Kind = Kind::Profile;
    type Defaults = ();

    fn name(&self) -> &str {
        &self.name
    }

    /// A built-in is never created or saved (0x7df10 refuses one: its +0x20). A made profile of a built-in's
    /// name is the store's refusal (`Kind::reserved`), for every record of a profile's file.
    fn check(&self) -> Result<(), String> {
        if self.built_in {
            return Err(format!("{} is a built-in profile: the game never saves one (0x7df10)", self.name));
        }
        Ok(())
    }

    fn read(name: &str, file: &SaveFile, _: &(), warn: &mut Warnings) -> ProfileSave {
        ProfileSave { options: ProfileOptions::read(file.section(PLAYER_PROFILE), warn), ..ProfileSave::new(name) }
    }

    fn write(&self, file: &mut SaveFile, _: &()) {
        let mut lines = vec![Line::new(PROFILE_KEYS[0], quote(&self.name))];
        lines.extend(self.options.lines());
        file.set_section(PLAYER_PROFILE, lines, |l| !PROFILE_KEYS.iter().any(|k| l.is(k)));
    }

    fn describe(&self, _: &()) -> String {
        let set: Vec<String> = self.options.lines().into_iter().filter(|l| !l.key.is_empty()).map(|l| l.raw).collect();
        let options = if set.is_empty() { "DEFAULT's options".to_string() } else { set.join(", ") };
        format!("{:?} (id h_{:08x}{}): {options}", self.name, self.id, if self.built_in { ", built in" } else { "" })
    }
}

/// The campaign file's own key for the last character the player controlled (`[campaign]
/// last_character`): Reloaded's own, not in the original game's flag tree (its player slots,
/// FUN_000820d0 / FUN_000823b0 / FUN_00082160, are runtime state and no campaign flag names a last
/// character).
const LAST_CHARACTER: &str = "last_character";
/// The four squad characters as they are written in `last_character`: their type keys are the
/// hashes of these names (the same four `play.rs` CHARACTERS has, with their `h(..)` keys).
const LAST_CHARACTER_NAMES: [&str; 4] = ["brutus", "flint", "hawk", "tex"];

/// `kind` as `last_character` writes it: a squad character's name, else its type key as `h_%08x`.
fn character_text(kind: u32) -> String {
    LAST_CHARACTER_NAMES.iter().copied().find(|n| h(n) == kind).map_or_else(|| format!("h_{kind:08x}"), str::to_string)
}

/// A `last_character` value read: a squad character's name (or any other type name hashed), or a
/// type key written `h_%08x`; what is wrong with it.
fn parse_character(text: &str) -> Result<u32, String> {
    let word = text_value(text)?;
    let word = word.trim();
    if word.is_empty() {
        return Err("a character needs a name".into());
    }
    if let Some(hex) = word.strip_prefix("h_") {
        return u32::from_str_radix(hex, 16).map_err(|_| format!("h_{hex}: not a character type's key"));
    }
    Ok(h(word))
}

/// A campaign (`campaigns\<name>.toml`): its name and its whole flag tree, the saved game's `campaign`
/// file (0x7f2c0 writes it, FUN_0007ab60 reads it; leads §1.3: the progress, the zone to resume at, the
/// squad's slots, the cash, each mission's best and objectives). Its defaults are a new campaign's tree, common's default-gameflags.xmb
/// (`Game::default_flags`, `SaveDefaults::gameflags`). Its `[campaign] last_character` is Reloaded's
/// own (see `LAST_CHARACTER`).
#[derive(Clone, Debug, PartialEq)]
pub struct CampaignSave {
    /// its name, as the player typed it ("CAMP" h_eedaa81e + `%03d` by default, 0x7e1f0)
    pub name: String,
    /// its flag tree
    pub flags: GameFlags,
    /// the type of the last character the player controlled, Reloaded's own (None before one was
    /// played, or in a save written before this key); written as the `[campaign] last_character`
    /// line and put back in control at START/RESUME and the next zone when there and alive
    pub last_character: Option<u32>,
}

impl CampaignSave {
    /// A new campaign of this name: its tree a copy of the defaults, as 0x7e570 copies the default flags file
    /// to a new campaign's `campaign` (ENTER NAME's DONE makes one, #741: play_campaign_menus.rs).
    pub fn new(name: &str, defaults: &GameFlags) -> CampaignSave {
        CampaignSave { name: name.to_string(), flags: defaults.clone(), last_character: None }
    }
}

impl Record for CampaignSave {
    const KIND: Kind = Kind::Campaign;
    type Defaults = GameFlags;

    fn name(&self) -> &str {
        &self.name
    }

    fn read(name: &str, file: &SaveFile, defaults: &GameFlags, warn: &mut Warnings) -> CampaignSave {
        let mut last_character = None;
        for line in file.section(CAMPAIGN).into_iter().flat_map(Section::lines) {
            if line.is("name") {
                continue;
            }
            if line.is(LAST_CHARACTER) {
                match parse_character(&line.value) {
                    Ok(kind) => last_character = Some(kind),
                    Err(why) => warn.line(line, &format!("{why}; ignored")),
                }
                continue;
            }
            warn.line(line, "no such key in this build (a later build's?): its line is kept as it is");
        }
        CampaignSave { name: name.to_string(), flags: read_flags(file.section(GAMEFLAGS), defaults, warn), last_character }
    }

    fn write(&self, file: &mut SaveFile, defaults: &GameFlags) {
        let mut lines = vec![Line::new("name", quote(&self.name))];
        if let Some(kind) = self.last_character {
            lines.push(Line::new(LAST_CHARACTER, quote(&character_text(kind))));
        }
        file.set_section(CAMPAIGN, lines, |l| !l.is("name") && !l.is(LAST_CHARACTER));
        file.set_section(GAMEFLAGS, flag_section(&self.flags, defaults, GAMEFLAGS_FILE), |l| kept_flag(l, defaults));
    }

    fn describe(&self, defaults: &GameFlags) -> String {
        let flags = changed_flags(&self.flags, defaults);
        let last = self.last_character.map_or_else(|| "none".to_string(), |kind| character_text(kind));
        format!("{:?}: {} of its flags differ from the defaults{}; last character {last}", self.name, flags.len(), sample(&flags))
    }
}

/// A save's name as its file has it: the `name` line of its kind's section (`Kind::name_section`) if the file's
/// name is the one that name makes (`file_stem`, in any case: Windows finds a file so), else the file's own
/// name (a file copied under another name is the copy's: two files never give one name).
fn disk_name(file: &SaveFile, kind: Kind, stem: &str) -> String {
    let stored = kind.name_section().and_then(|s| file.section(s)).and_then(|s| s.get("name")).and_then(|l| text_value(&l.value).ok());
    match stored {
        Some(name) if file_stem(&name).is_some_and(|s| s.eq_ignore_ascii_case(stem)) => name,
        _ => stem.to_string(),
    }
}

/// The defaults the saves are read over, from common.tgz: the two flag trees and the two built-in profiles.
/// BF_SAVE_LOG's survey reads them (`Saves::survey`), and the tests; the unlocks read theirs alone as Reloaded
/// starts (`SaveDefaults::unlocks`, play_unlocks.rs); a later ticket may take them from here, or from `Game`
/// (`Game::default_flags` is default-gameflags' tree already).
pub struct SaveDefaults {
    /// a new campaign's tree: common/default-gameflags.xmb (504 records)
    pub gameflags: GameFlags,
    /// the install's unlocks: common/default-global-gameflags.xmb (26 bools)
    pub global_gameflags: GameFlags,
    /// DEFAULT and INVERTED: common/profiles/profile-default.xmb and profile-inverted.xmb (FUN_0007a400)
    pub built_ins: [ProfileSave; 2],
}

impl SaveDefaults {
    /// Reads them from the data folder's common.tgz, with its schemas (as `Game::load` reads the archive).
    pub fn load(data: &Path) -> Result<SaveDefaults, String> {
        let [gameflags, global, default, inverted] = common_files(data, [GAMEFLAGS_FILE, GLOBAL_GAMEFLAGS_FILE, BUILT_IN_FILES[0], BUILT_IN_FILES[1]])?;
        Ok(SaveDefaults {
            gameflags: GameFlags::from_root(&gameflags),
            global_gameflags: GameFlags::from_root(&global),
            built_ins: [ProfileSave::from_record(&default, BUILT_INS[0]), ProfileSave::from_record(&inverted, BUILT_INS[1])],
        })
    }

    /// The install's unlocks' defaults alone (`global_gameflags`: common/default-global-gameflags.xmb, 26
    /// bools), which the unlocks are read over as Reloaded starts (#739, play_unlocks.rs).
    pub fn unlocks(data: &Path) -> Result<GameFlags, String> {
        let [global] = common_files(data, [GLOBAL_GAMEFLAGS_FILE])?;
        Ok(GameFlags::from_root(&global))
    }
}

/// These files of the data folder's common.tgz, parsed with its schemas (as `Game::load` reads the archive),
/// in this order: an error for a file that isn't there or doesn't parse.
fn common_files<const N: usize>(data: &Path, names: [&str; N]) -> Result<[Element; N], String> {
    let path = data.join("common.tgz");
    let archive = Archive::open(&path, |n: &str| n.ends_with(".xsb") || names.contains(&n))?;
    let mut schemas = SchemaSet::default();
    for name in archive.find("", ".xsb") {
        if let Some(schema) = archive.get(&name) {
            schemas.add(schema).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    let mut parsed = Vec::with_capacity(N);
    for name in names {
        let bytes = archive.get(name).ok_or_else(|| format!("{} has no {name}", path.display()))?;
        parsed.push(bxml::parse(bytes, &schemas).map_err(|e| format!("{name}: {e}"))?);
    }
    // (one parsed file for each name, so always N)
    Ok(parsed.try_into().unwrap_or_else(|_| unreachable!()))
}

// ---------------------------------------------------------------------------------------------
// The store.
// ---------------------------------------------------------------------------------------------

/// What `Saves::list` finds: the saves of a kind by name, and the game's messages for what it can't take,
/// for a screen to show as its message boxes (the game queued them at session+0x6b8 as its start enumerated
/// the saves, FUN_0007aa00, so once a session). They are given at every list, as long as they hold; the
/// console says each once a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    /// the saves, by name (`disk_name`), sorted in any case: at most the game's limit
    pub names: Vec<String>,
    /// the game's words for each save that can't be read ("Unable to load "%s".", h_1fc24bea, with its file's
    /// name; the install file's `UNREADABLE_INSTALL`) and for more than the limit (h_12b9d417, h_e246282d)
    pub messages: Vec<String>,
}

/// A save file as the run's marks know it: its kind and its file's name in lower case (`stem_of`), so `Bob`
/// and `BOB`, one file on Windows, are one.
type FileKey = (Kind, String);

/// The key of the file at `path`, of this kind (`FileKey`).
fn file_key(kind: Kind, path: &Path) -> FileKey {
    (kind, stem_of(path).to_lowercase())
}

/// How many more times a read that another program's lock refused (`save_lock`) is tried (#860).
/// Reloaded's own, not measured: the Xbox's save disk had no other program to hold a file.
const LOCK_RETRIES: u32 = 3;
/// The wait before each of those tries, 75 ms in all with `LOCK_RETRIES`. Reloaded's own, not measured:
/// short enough not to be seen in the menus, and longer than a scan of a file of a few kB should take.
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(25);

/// Whether an OS error is a Windows sharing or lock violation (os errors 32 and 33). Windows only: on Linux
/// and macOS those numbers are EPIPE and EDOM, which no other program's lock gives.
fn save_lock(error: &std::io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

/// Who reads a save file (`Saves::read_doc`): it decides whether a read that fails marks the file, so that
/// the run never writes it (`Saves::unreadable`; the module notes). A lock that outlasts the retries
/// (`save_lock`) marks only for `Load`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reader {
    /// `Saves::load`: a failure always marks the file, whatever read it well before (a list, the survey,
    /// another record's load of the install file), a lock too: its caller may play on from the defaults, and
    /// those must never be saved over the file
    Load,
    /// `Saves::load_unless_locked`: as `Load`, but a lock marks nothing: its caller never plays on from the
    /// defaults
    LoadUnlessLocked,
    /// `Saves::list` and `Saves::count`: a failure marks the file only at its first read of the run, as the
    /// game's start read its files (FUN_0007b8f0, FUN_0007aa00); a later one gives the reason only (the file
    /// isn't listed, and nothing of it is taken). A lock never marks
    List,
    /// a save's own read of the file it writes into: a failure refuses that save (in `DAMAGED`'s plain words,
    /// the path and reason on the console) and marks nothing, so a later save may write (the record was read
    /// well, or made new)
    Save,
}

/// The saves of a run (a resource, `plugin`): the folder, and what the run has found and said of its files.
/// `list`, `load`, `create`, `save` and `delete`, by kind and name; without a folder (a test run,
/// `folder_of`) each does nothing. The later tickets call them as the game called its own: #739 its
/// `GlobalFlags` at a zone's or a mission's end (FUN_0007ba50's moments); #741 and #743 the `GlobalData` at
/// START on a join page (0x7b5f0, from FUN_00102210; from one copy loaded as Reloaded starts, not a load at
/// each START: saves.md), and #744 its last profile whenever the profile in force changes (Reloaded's own
/// moment, play_profiles.rs; the game's was that START's); #741 a new campaign's `create` (0x7e570), its
/// `save` at START, a zone's and a mission's end (0x7f2c0, from 0x7ee90) and its `delete` (0x7e190); #744 a
/// new profile's `create` (0x7dbc0) and its `save` from PROFILE OPTIONS' A and the OPTIONS screen's AIMING
/// row (its Gameplay tab: Reloaded's one AIMING since #760, settings.md), where the game's 0x7df10 had its
/// two callers, PROFILE OPTIONS' A (FUN_00105110) and its pause menu's AIMING (FUN_000f7960); #745 a made
/// profile's stats, `load_unless_locked` and `save` at every map's end (0x7d6e0) and a `load_unless_locked`
/// for SELECT PROFILE's panel (0x7d5b0, 0x7d480).
#[derive(Resource)]
pub struct Saves {
    /// the saves folder; None in a run that reads and writes nothing
    dir: Option<PathBuf>,
    /// where the folder came from, or why there is none, as the log says it
    why: String,
    /// BF_SAVE_LOG
    log: bool,
    /// whether a read removes the stale temporary files beside its file (`remove_stale_temps`): off for the
    /// survey, which changes nothing
    tidy: bool,
    /// the files read this run (or tried): a list's read that fails marks a file only when it is the first
    /// (`Reader::List`)
    tried: HashSet<FileKey>,
    /// the files a load couldn't read this run, or a list at their first read, with what was wrong: **never
    /// written this run** (the module notes; a lock that outlasts the retries puts a file here only for
    /// `load`); `delete` takes one off
    unreadable: HashMap<FileKey, String>,
    /// every warning and report said this run, by its key (`Warnings`), with its text: each is said once
    said: HashMap<String, String>,
}

impl Saves {
    /// The saves of a run in this environment (`folder_of`). Nothing is read yet.
    pub fn new(env: &Env) -> Saves {
        let (dir, why) = folder_of(env);
        Saves { dir, why, log: env.on(LOG_HOOK), tidy: true, tried: HashSet::new(), unreadable: HashMap::new(), said: HashMap::new() }
    }

    /// The saves folder, if the run has one (play_unlocks.rs's log says whether a save had one; a screen that
    /// names the folder is a later ticket's).
    pub fn folder(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Prints a log line (BF_SAVE_LOG), made only when there is a log.
    fn note(&self, text: impl FnOnce() -> String) {
        if self.log {
            println!("{}", text());
        }
    }

    /// Says each warning on the console (`Warnings::finish`'s keys and texts) that this run hasn't said yet.
    fn say(&mut self, warnings: Vec<(String, String)>) {
        for (key, text) in warnings {
            if !self.said.contains_key(&key) {
                eprintln!("{text}");
                self.said.insert(key, text);
            }
        }
    }

    /// Says a report on the console, unless this run has said it.
    fn report(&mut self, text: String) {
        self.say(vec![(text.clone(), text)]);
    }

    /// The file of the save of this kind and name, or why there is none: no folder (the run's reason), or a
    /// name that makes no file name (`file_stem`). The install file's name is its own (`name` isn't read).
    fn path(&self, kind: Kind, name: &str) -> Result<PathBuf, String> {
        let dir = self.dir.as_ref().ok_or_else(|| format!("no saves folder: {}", self.why))?;
        match kind.folder() {
            None => Ok(dir.join(format!("{INSTALL}.{EXT}"))),
            Some(sub) => file_stem(name).map(|stem| dir.join(sub).join(format!("{stem}.{EXT}"))).ok_or_else(|| format!("{name:?} makes no file name")),
        }
    }

    /// The game's words for a file of this kind that can't be read: `UNREADABLE_INSTALL`, or `UNREADABLE_SAVE`
    /// with its file's name.
    fn unreadable_words(kind: Kind, path: &Path) -> String {
        match kind {
            Kind::Install => UNREADABLE_INSTALL.to_string(),
            _ => UNREADABLE_SAVE.replace("%s", &stem_of(path)),
        }
    }

    /// Says, once a run and in the game's words, that the file at `path` can't be read (`why`); and with
    /// `mark` (`Reader`'s rule), marks it: this run never writes it (`unreadable`). Gives `why` back.
    fn refuse(&mut self, path: &Path, kind: Kind, why: String, mark: bool) -> String {
        let words = Saves::unreadable_words(kind, path);
        let key = file_key(kind, path);
        let text = if mark {
            format!("saves: {words} {}: {why}; it is left as it is, and this run doesn't write it", path.display())
        } else {
            format!("saves: {words} {}: {why}; it is left as it is", path.display())
        };
        // (said once a file, reason and outcome, whatever the spelling of its name: `Bob` and `BOB` are one
        // on Windows)
        self.say(vec![(format!("unreadable|{key:?}|{why}|{mark}"), text)]);
        if mark {
            self.unreadable.insert(key, why.clone());
        }
        why
    }

    /// Reads the file at `path` as a save file for `reader`: None if nothing is there, the text and its
    /// warnings if it reads, the reason if it can't be read (`refuse`), which marks the file by `Reader`'s
    /// rule: always for a load (but for `load_unless_locked`'s on a lock), at the file's first read of the run
    /// for a list (never on a lock), never for a save's own read. A read another program's lock refuses is
    /// tried again first (`LOCK_RETRIES`). A file marked unreadable gives its reason without another read.
    /// With `tidy` the stale temporary files beside it go first (`remove_stale_temps`). A file of more than
    /// `MAX_FILE` is a file that isn't Reloaded's (a save is a few kB), and reading its start would lose the
    /// rest at the next save.
    fn read_doc(&mut self, path: &Path, kind: Kind, reader: Reader) -> Result<Option<(SaveFile, Warnings)>, String> {
        let key = file_key(kind, path);
        if let Some(why) = self.unreadable.get(&key) {
            return Err(why.clone());
        }
        let first = self.tried.insert(key);
        let mark = match reader {
            Reader::Load | Reader::LoadUnlessLocked => true,
            Reader::List => first,
            Reader::Save => false,
        };
        if self.tidy {
            remove_stale_temps(path);
        }
        if std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > MAX_FILE as u64) {
            return Err(self.refuse(path, kind, "more than 1 MiB: not a save file of Reloaded's".into(), mark));
        }
        // a lock another program holds is often brief: read again a few times before giving up
        let mut disk = read_file(path, "saves");
        for _ in 0..LOCK_RETRIES {
            if !matches!(&disk, OnDisk::Unreadable(e) if save_lock(e)) {
                break;
            }
            std::thread::sleep(LOCK_WAIT);
            disk = read_file(path, "saves");
        }
        match disk {
            OnDisk::Missing => Ok(None),
            OnDisk::Unreadable(why) => {
                // (a lock that outlasts the retries marks only for `load`, whose caller may take the defaults)
                let mark = mark && (reader == Reader::Load || !save_lock(&why));
                Err(self.refuse(path, kind, why.to_string(), mark))
            }
            OnDisk::Text(text, notes) => {
                let mut warn = Warnings::new(path);
                for note in notes {
                    warn.say(note);
                }
                match SaveFile::parse(&text, &mut warn) {
                    Ok(file) => Ok(Some((file, warn))),
                    Err(why) => Err(self.refuse(path, kind, why, mark)),
                }
            }
        }
    }

    /// Says, once a run a file, that a save of a built-in profile's name (a hand-made `DEFAULT.toml`) is left
    /// out (`Kind::reserved`), as a load or a list finds one.
    fn say_reserved(&mut self, path: &Path, kind: Kind) {
        let text = format!("saves: {}: \"{RESERVED_NAME}\" A made {} can't have a built-in profile's name; it is left out", path.display(), kind.word());
        self.say(vec![(format!("reserved|{:?}", file_key(kind, path)), text)]);
    }

    /// The names, as their files give them, of the save files a kind's folder holds, read or not (nothing
    /// is read or marked): the names it takes of the name space it shares with the other kind (`create`, #774).
    /// None without a folder.
    fn file_stems(&self, kind: Kind) -> Vec<String> {
        let Some(folder) = self.dir.as_ref().zip(kind.folder()).map(|(dir, sub)| dir.join(sub)) else { return vec![] };
        let Ok(entries) = std::fs::read_dir(folder) else { return vec![] };
        entries.flatten().map(|e| e.path()).filter(|p| is_save_file(&p.to_string_lossy())).map(|p| stem_of(&p)).collect()
    }

    /// The names, as their files give them, of the save files in `kind`'s folder and in the folder of the kind
    /// it shares its names with (`Kind::shares_names_with`), listed or not: `create` refuses a new save of
    /// `kind` for any of them. A default name passes over them (`campaign_saves::default_name`,
    /// `Profiles::default_name`). Empty without a folder.
    pub fn stems_in_use(&self, kind: Kind) -> Vec<String> {
        let mut stems = self.file_stems(kind);
        if let Some(other) = kind.shares_names_with() {
            stems.extend(self.file_stems(other));
        }
        stems
    }

    /// How many saves of a kind the run takes: the ones that read and are listed, up to the game's limit, as
    /// FUN_0007aa00 counts only the saves it loads (`scan`). The install file is one.
    fn count(&mut self, kind: Kind) -> usize {
        self.scan(kind, false).names.len()
    }

    /// The saves of a kind (`list`'s), with the log's word on a folder that isn't there yet when `note`.
    fn scan(&mut self, kind: Kind, note: bool) -> Listing {
        let mut found = Listing::default();
        let Some(dir) = self.dir.clone() else { return found };
        let Some(sub) = kind.folder() else {
            let path = dir.join(format!("{INSTALL}.{EXT}"));
            match self.read_doc(&path, kind, Reader::List) {
                Ok(Some((_, warn))) => {
                    self.say(warn.finish());
                    found.names.push(INSTALL.to_string());
                }
                Ok(None) => {}
                Err(_) => found.messages.push(Saves::unreadable_words(kind, &path)),
            }
            return found;
        };
        let folder = dir.join(sub);
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if note {
                    self.note(|| format!("saves: no {}s: {} isn't there yet", kind.word(), folder.display()));
                }
                return found;
            }
            Err(e) => {
                self.report(format!("saves: couldn't list {}: {e}", folder.display()));
                return found;
            }
        };
        let mut files = vec![];
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if let Some(base) = temp_of(&file) {
                if self.tidy {
                    remove_stale_temps(&folder.join(base));
                }
            } else if is_save_file(&file) {
                files.push(entry.path());
            }
        }
        files.sort();
        for path in files {
            let stem = stem_of(&path);
            let file = match self.read_doc(&path, kind, Reader::List) {
                Ok(Some((file, warn))) => {
                    self.say(warn.finish());
                    file
                }
                Ok(None) => continue,
                Err(_) => {
                    found.messages.push(Saves::unreadable_words(kind, &path));
                    continue;
                }
            };
            let name = disk_name(&file, kind, &stem);
            if !file_stem(&name).is_some_and(|s| s.eq_ignore_ascii_case(&stem)) {
                self.report(format!("saves: {}: no {}'s name makes this file's name (letters, digits, spaces, _ and -); it is left out", path.display(), kind.word()));
            } else if kind.reserved(&name) {
                self.say_reserved(&path, kind);
            } else {
                found.names.push(name);
            }
        }
        found.names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
        if let Some((max, too_many, _)) = kind.limit() {
            if found.names.len() > max {
                self.report(format!("saves: {too_many} ({} {}s in {}: the first {max} by name are taken)", found.names.len(), kind.word(), folder.display()));
                found.names.truncate(max);
                found.messages.push(too_many.to_string());
            }
        }
        found
    }

    /// The saves of a kind (`Listing`): by name (`disk_name`), sorted by name in any case (the game's order was
    /// the dashboard's enumeration, FUN_0007aa00's), every `.toml` file of its folder that reads. One that
    /// can't be read is left out, with the game's "Unable to load" (h_1fc24bea) among the messages (and marked,
    /// never written this run, if that was its first read and not only a lock: `Reader::List`); one whose
    /// file name no name makes (a hand-made `x!.toml`: `file_stem` would make it `x_`) and one of a built-in
    /// profile's name (a hand-made `DEFAULT.toml`, `Kind::reserved`) are left out and said once. Past the
    /// game's limit (`MAX_PROFILES`, `MAX_CAMPAIGNS`) only the first are given, with the game's words among the
    /// messages. The install file's list is `INSTALL` when it is there and reads. Stale temporary files of the
    /// folder go (not in the survey). Without a folder: none.
    pub fn list(&mut self, kind: Kind) -> Listing {
        let Some(dir) = self.dir.clone() else {
            self.note(|| format!("saves: no {}s listed: no saves folder: {}", kind.word(), self.why));
            return Listing::default();
        };
        let found = self.scan(kind, true);
        let place = kind.folder().map_or(dir.clone(), |sub| dir.join(sub));
        self.note(|| {
            let names = if found.names.is_empty() { String::new() } else { format!(": {:?}", found.names) };
            let messages = if found.messages.is_empty() { String::new() } else { format!("; the messages for a screen: {:?}", found.messages) };
            format!("saves: {} {}s in {}{names}{messages}", found.names.len(), kind.word(), place.display())
        });
        found
    }

    /// The save of this kind (`R::KIND`) and name, read over its defaults: None if there is no such file (or
    /// no folder: a test run), or if its name is a built-in profile's (said once: `Kind::reserved`); the
    /// reason if the file can't be read (said once, `refuse`), and then **the run never writes that file**,
    /// whatever read it well before (`Reader::Load`), a lock that outlasts the retries included: the caller may
    /// play on from the defaults (the game's B), and a save of them over the file is refused. A caller that
    /// never does uses `load_unless_locked`. Its name is the file's (`disk_name`: on Windows `bob` finds
    /// `BOB`'s file). What doesn't read in it is said once a run (`Warnings`), and a section this build doesn't
    /// know is said and kept.
    pub fn load<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String> {
        self.load_as::<R>(name, defaults, Reader::Load)
    }

    /// `load`, but a lock that outlasts the retries (`save_lock`) marks nothing, so that a later save may write
    /// once it has gone (#860: a backup tool, a scan or a sync client holds a file for a moment). **Only for a
    /// caller that never plays on from the defaults** after an error: one that leaves the profile out
    /// (`Profiles::start`), saves nothing (`add_world`, `ProfilePanel::select`) or turns the choice down
    /// (CAMPAIGN TYPE's RESUME LAST, `type_state`; SELECT CAMPAIGN's A). Every other failure marks the file as
    /// `load` does.
    pub fn load_unless_locked<R: Record>(&mut self, name: &str, defaults: &R::Defaults) -> Result<Option<R>, String> {
        self.load_as::<R>(name, defaults, Reader::LoadUnlessLocked)
    }

    /// `load` and `load_unless_locked`: the record read for `reader`'s rule on a file that can't be read.
    fn load_as<R: Record>(&mut self, name: &str, defaults: &R::Defaults, reader: Reader) -> Result<Option<R>, String> {
        let path = match self.path(R::KIND, name) {
            Ok(path) => path,
            Err(why) => {
                self.note(|| format!("saves: the {} {name:?} isn't read: {why}", R::KIND.word()));
                return Ok(None);
            }
        };
        let Some((file, mut warn)) = self.read_doc(&path, R::KIND, reader)? else {
            self.note(|| format!("saves: {}: not there", path.display()));
            return Ok(None);
        };
        let held = disk_name(&file, R::KIND, &stem_of(&path));
        if R::KIND.reserved(&held) {
            self.say_reserved(&path, R::KIND);
            return Ok(None);
        }
        for line in &file.top {
            warn.line(line, "a key this build doesn't have (a later build's?): its line is kept as it is");
        }
        for section in file.sections.iter().filter(|s| !R::KIND.sections().iter().any(|k| s.name.eq_ignore_ascii_case(k))) {
            warn.say(format!("saves: {}: [{}]: a section this build doesn't have (a later build's?): it is kept as it is", path.display(), section.name));
        }
        let record = R::read(&held, &file, defaults, &mut warn);
        self.say(warn.finish());
        self.note(|| format!("saves: read {}: {}", path.display(), record.describe(defaults)));
        Ok(Some(record))
    }

    /// Makes a new save's file (its kind's, `R::KIND`, named by `record.name()`), as the game's CREATE_NEW
    /// does (0x7dbc0 for a profile, 0x7e570 and FUN_0007f4b0 for a campaign): **refused if the file is there**,
    /// whatever it holds, a file this run couldn't read too ("A saved game by that name already exists.",
    /// h_1d9bd84c: `NAME_TAKEN`), and for one more than the game's limit (h_f8b6c887, h_0b883796: `count`);
    /// and as `save` is for a record that may not be saved, a built-in's name and an empty name (its notes).
    /// A profile's or a campaign's name the other kind has is taken too (h_1d9bd84c, #774: `name_refusal`).
    /// The file holds only the record's sections. The install file isn't created: `save` makes it. A new
    /// profile's is its ENTER NAME's DONE (#744, play_profiles.rs), and so is a new campaign's (#741,
    /// play_campaign_menus.rs `name_input`).
    pub fn create<R: Record>(&mut self, record: &R, defaults: &R::Defaults) -> Result<(), String> {
        let result = self.write(record, defaults, true);
        if let Err(why) = &result {
            self.note(|| format!("saves: the {} {:?} isn't created: {why}", R::KIND.word(), record.name()));
        }
        result
    }

    /// Writes a save into its file (its kind's, `R::KIND`, named by `record.name()`), as the game's
    /// OPEN_EXISTING does (0x7df10 for a profile, FUN_0007f4b0 then FUN_0007f2c0 for a campaign): the record's
    /// sections only, into the file as it is on the disk now, its other sections and the lines this build
    /// doesn't know kept (`Record::write`); the whole file through a temporary one (`write_atomically`).
    /// **A profile's or a campaign's file must be there** (`create` makes it), so a record of a part of a file
    /// (#745's stats) never makes one; the install file is made when it isn't there, as the console's T: files
    /// were from their defaults at its start (FUN_00079080). Nothing without a folder (a test run: Ok).
    /// Refused, with the game's words where it has them: a record that may not be saved (`Record::check`), a
    /// built-in profile's name (h_16613b37), an empty name (h_06cd8112), a file a load of this run couldn't
    /// read, or a list at its first read (never written: the module notes), a file that can't be read now (this
    /// save's own read; a later save may write), a file of another save's name (h_1d9bd84c); and a write the
    /// system refuses, which is said. A profile's or a campaign's missing, unreadable or unwritable file is
    /// refused in Reloaded's plain words, without its path (`shown_reason`, #771). (The unlocks save through it at
    /// a zone's and a mission's end, #739's play_unlocks.rs; the profiles their options, and the install file its
    /// last profile, #744's play_profiles.rs; the other save tickets call it at their moments.)
    pub fn save<R: Record>(&mut self, record: &R, defaults: &R::Defaults) -> Result<(), String> {
        let result = self.write(record, defaults, false);
        if let Err(why) = &result {
            self.note(|| format!("saves: the {} {:?} isn't saved: {why}", R::KIND.word(), record.name()));
        }
        result
    }

    /// `create` (`new`) or `save`, without their log line of a refusal.
    fn write<R: Record>(&mut self, record: &R, defaults: &R::Defaults, new: bool) -> Result<(), String> {
        let kind = R::KIND;
        if new && kind == Kind::Install {
            return Err("the install file isn't created: `save` makes it when it isn't there".into());
        }
        record.check()?;
        if kind.reserved(record.name()) {
            return Err(RESERVED_NAME.into());
        }
        if kind != Kind::Install && record.name().trim().is_empty() {
            return Err(EMPTY_NAME.into());
        }
        let path = match self.path(kind, record.name()) {
            Ok(path) => path,
            Err(why) if self.dir.is_none() => {
                self.note(|| format!("saves: the {} {:?} isn't written: {why}", kind.word(), record.name()));
                return Ok(());
            }
            Err(_) => return Err(EMPTY_NAME.into()),
        };
        let key = file_key(kind, &path);
        let mut file = if new {
            // (CREATE_NEW: whatever is there, read or not, a file this run couldn't read too; a file where its
            // folder should be is the write's to report)
            match std::fs::symlink_metadata(&path) {
                Ok(_) => return Err(NAME_TAKEN.into()),
                Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {}
                Err(e) => {
                    let detail = format!("{} can't be looked for ({e}), so it isn't written", path.display());
                    self.report(format!("saves: {detail}"));
                    return Err(shown_reason(kind, NOT_WRITTEN, detail));
                }
            }
            // (and a saved game of the other kind of the name, in any case, read or not: the game's share one name
            // space, XCreateSaveGame's ERROR_ALREADY_EXISTS, #774)
            let stem = stem_of(&path).to_lowercase();
            if kind.shares_names_with().is_some_and(|other| self.file_stems(other).iter().any(|s| s.to_lowercase() == stem)) {
                return Err(NAME_TAKEN.into());
            }
            if let Some((max, _, made)) = kind.limit() {
                if self.count(kind) >= max {
                    return Err(made.into());
                }
            }
            SaveFile::default()
        } else {
            if let Some(why) = self.unreadable.get(&key) {
                // (said when the file was marked, `refuse`; and here, at the save it refuses, once a run)
                let detail = format!("{} couldn't be read this run ({why}), so it is left as it is", path.display());
                self.report(format!("saves: {detail}"));
                return Err(shown_reason(kind, DAMAGED, detail));
            }
            match self.read_doc(&path, kind, Reader::Save) {
                // (`refuse` has said it on the console)
                Err(why) => return Err(shown_reason(kind, DAMAGED, format!("{} can't be read now ({why}), so it isn't written", path.display()))),
                Ok(Some((file, warn))) => {
                    self.say(warn.finish());
                    if kind != Kind::Install && disk_name(&file, kind, &stem_of(&path)) != record.name() {
                        return Err(NAME_TAKEN.into());
                    }
                    file
                }
                Ok(None) if kind == Kind::Install => SaveFile::default(),
                Ok(None) => {
                    let detail = format!("{} isn't there to save into: a new {} is made with `create` (the game's save opens its saved game, OPEN_EXISTING)", path.display(), kind.word());
                    self.report(format!("saves: {detail}"));
                    return Err(shown_reason(kind, GONE, detail));
                }
            }
        };
        record.write(&mut file, defaults);
        match write_atomically(&path, &file.render(kind)) {
            Ok(()) => {
                if new {
                    // (the run's own file now: a mark of one deleted behind its back goes, and a list's later
                    // read that fails isn't its first)
                    self.unreadable.remove(&key);
                    self.tried.insert(key);
                }
                self.note(|| format!("saves: wrote {}: {}", path.display(), record.describe(defaults)));
                Ok(())
            }
            Err(e) => {
                let why = format!("saves: couldn't write {}: {e}", path.display());
                self.report(why.clone());
                Err(shown_reason(kind, NOT_WRITTEN, why))
            }
        }
    }

    /// Deletes a save (the game's S.vt+0x198, FUN_0007e0a0, and S.vt+0x1c8, 0x7e190: XDeleteSaveGame): its
    /// file, and the stale temporary files beside it. A file this run couldn't read may be deleted (the game's
    /// A to its message: FUN_0007bd70 deletes the file and starts from the defaults), and a new one made after
    /// (`create`; the install file's `save`). Nothing there, or no folder, is no error. SELECT PROFILE's X
    /// deletes a profile (#744, play_profiles.rs), and SELECT CAMPAIGN's a campaign (#741,
    /// play_campaign_menus.rs `box_input`).
    pub fn delete(&mut self, kind: Kind, name: &str) -> Result<(), String> {
        let path = match self.path(kind, name) {
            Ok(path) => path,
            Err(why) => {
                self.note(|| format!("saves: the {} {name:?} isn't deleted: {why}", kind.word()));
                return Ok(());
            }
        };
        remove_stale_temps(&path);
        match std::fs::remove_file(&path) {
            Ok(()) => self.note(|| format!("saves: deleted {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.note(|| format!("saves: {}: not there to delete", path.display())),
            Err(e) => {
                let why = format!("saves: couldn't delete {}: {e}", path.display());
                self.report(why.clone());
                return Err(shown_reason(kind, NOT_DELETED, why));
            }
        }
        let key = file_key(kind, &path);
        self.unreadable.remove(&key);
        self.tried.remove(&key);
        Ok(())
    }

    /// BF_SAVE_LOG's look at the folder as Reloaded starts: where it is (or why there is none), the built-in
    /// profiles, then every save read over the game's defaults (`SaveDefaults`, from `data`'s common.tgz): the
    /// install file's records, each profile and its stats (#745), each campaign, each said by `load`. It changes
    /// nothing on the disk: it writes nothing, and leaves a stale temporary file for the next read (`tidy` off).
    /// Its reads are `load`'s, so a file another program holds past the retries while it reads is marked, as
    /// any `load`'s.
    fn survey(&mut self, data: &Path) {
        let Some(dir) = self.dir.clone() else {
            println!("saves: no saves folder, so nothing is read or written: {}", self.why);
            return;
        };
        println!("saves: the saves folder is {} ({})", dir.display(), self.why);
        let defaults = match SaveDefaults::load(data) {
            Ok(defaults) => defaults,
            Err(e) => {
                println!("saves: the game's defaults couldn't be read ({e}), so the saves aren't read");
                return;
            }
        };
        println!("saves: the built-in profiles: {}", defaults.built_ins.iter().map(|p| p.describe(&())).collect::<Vec<_>>().join("; "));
        self.tidy = false;
        let _ = self.load::<GlobalData>(INSTALL, &());
        let _ = self.load::<GlobalFlags>(INSTALL, &defaults.global_gameflags);
        let _ = self.load::<GameFiles>(INSTALL, &());
        for name in self.list(Kind::Profile).names {
            let _ = self.load::<ProfileSave>(&name, &());
            // (and its stats, #745's sections of the same file)
            let _ = self.load::<super::profile_stats::ProfileStats>(&name, &());
        }
        for name in self.list(Kind::Campaign).names {
            let _ = self.load::<CampaignSave>(&name, &defaults.gameflags);
        }
        self.tidy = true;
    }
}

/// Puts the saves in the app: `saves`, the `Saves` resource of this run's environment that `start` made (and
/// read the game files' folder with), with BF_SAVE_LOG the survey of the folder (`Saves::survey`), and the
/// install file's `GlobalData`, read once (its defaults, no last profile or campaign, when there is no file or
/// no folder, or the file can't be read, locked past the retries too: then this run never writes it,
/// `Saves::load`, since the run takes the defaults). No system: the schedule is the one Reloaded had without
/// it.
pub fn plugin(app: &mut App, mut saves: Saves) {
    if saves.log {
        saves.survey(&super::data_dir());
    }
    let global = saves.load::<GlobalData>(INSTALL, &()).ok().flatten().unwrap_or_default();
    app.insert_resource(saves).insert_resource(global);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::gameflags::FlagValue;

    /// A fresh folder for a test's files, under the system's temporary one (the process's number in it, so two
    /// test runs don't meet), that goes when the test ends, a failed one too.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_saves_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// The saves of a test run whose BF_SAVES_DIR names `dir`.
    fn saves_in(dir: &Path) -> Saves {
        Saves::new(&Env::of(&[("BF_CAPTURE", "c:/caps"), (DIR_HOOK, dir.to_str().unwrap())], None))
    }

    /// The game's defaults, if its data is there (BF_DATA_DIR, else ../Brute Force/data); the tests that need
    /// them pass without it. A folder BF_DATA_DIR names must hold them (so a run that means to test them
    /// doesn't pass by skipping).
    fn game_defaults() -> Option<SaveDefaults> {
        match std::env::var_os("BF_DATA_DIR") {
            Some(dir) => Some(SaveDefaults::load(Path::new(&dir)).expect("the game's defaults in BF_DATA_DIR's common.tgz")),
            None => SaveDefaults::load(Path::new("../Brute Force/data")).ok(),
        }
    }

    /// A flag record of one value, as the defaults files have them.
    fn record(name: u32, v: XmlValue) -> Element {
        Element { name, attrs: vec![(h("default"), v.clone()), (h("value"), v)], ..Default::default() }
    }

    /// A folder of flags.
    fn folder(name: u32, children: Vec<Element>) -> Element {
        Element { name, children, ..Default::default() }
    }

    /// A small tree of each type of record, in place of the game's for the tests that don't need its data:
    /// `campaign/{difficulty-setting -4, h_03761692 false, h_1234abcd 1.5}`, `missions/m00/h_eaf792f4/{enabled
    /// true, state 0}`.
    fn tree() -> GameFlags {
        GameFlags::from_root(&folder(h("gameflags-file"), vec![
            folder(h("campaign"), vec![record(h("difficulty-setting"), XmlValue::Int(-4)), record(0x0376_1692, XmlValue::Bool(false)), record(0x1234_ABCD, XmlValue::Float(1.5))]),
            folder(h("missions"), vec![folder(h("m00"), vec![folder(0xEAF7_92F4, vec![record(h("enabled"), XmlValue::Bool(true)), record(h("state"), XmlValue::Int(0))])])]),
        ]))
    }

    /// Every record's path and value, to compare two trees.
    fn values(tree: &GameFlags) -> Vec<(Vec<u32>, FlagValue)> {
        tree.records(&[]).into_iter().map(|(path, value, _)| (path, value)).collect()
    }

    /// A value of the record's type that isn't `v`.
    fn other(v: FlagValue) -> FlagValue {
        match v {
            FlagValue::Bool(b) => FlagValue::Bool(!b),
            FlagValue::Int(n) => FlagValue::Int(n.wrapping_add(7)),
            FlagValue::Float(f) => FlagValue::Float(f + 0.25),
        }
    }

    /// How many of the warnings and reports said hold `text`.
    fn said(saves: &Saves, text: &str) -> usize {
        saves.said.values().filter(|l| l.contains(text)).count()
    }

    /// The lines of a file's `[name]` section but its comments, to the blank line `SaveFile::render` puts
    /// before the next.
    fn section_lines<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
        text.split(&format!("[{name}]\n")).nth(1).unwrap_or("").lines().take_while(|l| !l.is_empty()).filter(|l| !l.starts_with('#')).collect()
    }

    /// The game's data folder for the tests that read it as Reloaded does (`Saves::survey`): BF_DATA_DIR, else
    /// ../Brute Force/data.
    fn data_dir() -> PathBuf {
        std::env::var_os("BF_DATA_DIR").map_or_else(|| PathBuf::from("../Brute Force/data"), PathBuf::from)
    }

    /// Makes a file look `secs` seconds old (a stale temporary file).
    fn age(path: &Path, secs: u64) {
        std::fs::File::options().write(true).open(path).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(secs)).unwrap();
    }

    /// The saves folder: BF_SAVES_DIR in any run (empty is unset), `none` none in any run; else the player's,
    /// but not in a run that leaves the player's folders alone (a test run, BF_SETTINGS set, a BF_EDITOR_ hook);
    /// none where the system names no settings folder.
    #[test]
    fn the_saves_folder() {
        let folder = |vars: &[(&str, &str)], user: Option<&str>| folder_of(&Env::of(vars, user)).0;
        let user = Some("C:/Users/p/AppData/Roaming/BruteForceReloaded");
        assert_eq!(folder(&[], user), Some(PathBuf::from(user.unwrap()).join("saves")));
        assert_eq!(folder(&[("BF_MAP", "sdm_e34"), ("BF_MUTE", "1"), ("BF_SAVE_LOG", "1")], user), Some(PathBuf::from(user.unwrap()).join("saves")));
        assert_eq!(folder(&[("BF_CAPTURE", "c:/caps")], user), None);
        assert_eq!(folder(&[("BF_SETTINGS", "none")], user), None);
        assert_eq!(folder(&[("BF_TEST_GOTO", "1,2,3,4")], user), None);
        assert_eq!(folder(&[("BF_EDITOR_TOOL", "x")], user), None);
        assert_eq!(folder(&[("BF_CAPTURE", "c:/caps"), ("BF_SAVES_DIR", "D:/t/saves")], user), Some(PathBuf::from("D:/t/saves")));
        assert_eq!(folder(&[("BF_SAVES_DIR", "D:/t/saves")], None), Some(PathBuf::from("D:/t/saves")));
        assert_eq!(folder(&[("BF_SAVES_DIR", " None ")], user), None);
        assert_eq!(folder(&[("BF_SAVES_DIR", "  ")], user), Some(PathBuf::from(user.unwrap()).join("saves")), "empty is unset");
        assert_eq!(folder(&[], None), None);
        let (_, why) = folder_of(&Env::of(&[("BF_CAPTURE", "c:/caps")], user));
        assert!(why.contains("BF_CAPTURE") && why.contains("BF_SAVES_DIR"), "{why}");
        // the log switch, as play_settings.rs's switches read: anything but 0
        assert!(Saves::new(&Env::of(&[("BF_SAVE_LOG", "1")], None)).log && !Saves::new(&Env::of(&[("BF_SAVE_LOG", "0")], None)).log);
    }

    /// A test run without BF_SAVES_DIR has no folder: it doesn't read the player's saves, and its saves,
    /// lists and deletes don't touch them (the player's folder here holds an install file, which stays as it
    /// was, and nothing is made beside it).
    #[test]
    fn a_test_run_without_the_hook_touches_nothing() {
        let user = scratch("test_run");
        let saves_dir = user.0.join(FOLDER);
        std::fs::create_dir_all(saves_dir.join("profiles")).unwrap();
        let held = "version = 1\n[global-data]\nlast_profile = \"P1\"\n";
        std::fs::write(saves_dir.join("install.toml"), held).unwrap();
        std::fs::write(saves_dir.join("profiles/P1.toml"), "version = 1\n[player-profile]\nname = \"P1\"\n").unwrap();
        let t = tree();
        for vars in [&[("BF_CAPTURE", "c:/caps")][..], &[("BF_SETTINGS", "none")], &[("BF_SAVES_DIR", "none")]] {
            let mut saves = Saves::new(&Env::of(vars, user.0.to_str()));
            assert!(saves.folder().is_none(), "{vars:?}");
            assert!(saves.load::<GlobalData>(INSTALL, &()).unwrap().is_none(), "not read");
            assert!(saves.load::<GlobalFlags>(INSTALL, &t).unwrap().is_none());
            assert_eq!(saves.list(Kind::Profile), Listing::default());
            assert!(saves.load::<ProfileSave>("P1", &()).unwrap().is_none());
            assert_eq!(saves.save(&GlobalData { last_profile: Some("P2".into()), last_campaign: None }, &()), Ok(()));
            assert_eq!(saves.save(&GlobalFlags::new(&t), &t), Ok(()));
            assert_eq!(saves.create(&ProfileSave::new("P3"), &()), Ok(()));
            assert_eq!(saves.save(&ProfileSave::new("P1"), &()), Ok(()));
            assert_eq!(saves.delete(Kind::Profile, "P1"), Ok(()));
        }
        assert_eq!(std::fs::read_to_string(saves_dir.join("install.toml")).unwrap(), held);
        assert!(saves_dir.join("profiles/P1.toml").is_file());
        assert_eq!(std::fs::read_dir(&saves_dir).unwrap().count(), 2, "nothing made beside them");
        assert_eq!(std::fs::read_dir(saves_dir.join("profiles")).unwrap().count(), 1);
    }

    /// The campaign tree of the game (common's default-gameflags.xmb, 504 records) with every record changed
    /// writes one line a record and reads back as it was; a campaign with one change writes one flag line, by
    /// its names; one at the defaults writes none.
    #[test]
    fn a_changed_campaign_tree_reads_back() {
        let Some(d) = game_defaults() else { return };
        let dir = scratch("campaign");
        let mut saves = saves_in(&dir.0);
        let records = d.gameflags.records(&[]);
        assert_eq!(records.len(), 504);
        let mut camp = CampaignSave::new("CAMP001", &d.gameflags);
        for (path, value, _) in &records {
            camp.flags.set(path, other(*value));
        }
        saves.create(&camp, &d.gameflags).unwrap();
        let back = saves.load::<CampaignSave>("CAMP001", &d.gameflags).unwrap().unwrap();
        assert_eq!(back.name, "CAMP001");
        assert_eq!(values(&back.flags), values(&camp.flags));
        let text = std::fs::read_to_string(dir.0.join("campaigns/CAMP001.toml")).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && l.contains(" = ")).collect();
        assert_eq!(lines.len(), 2 + records.len(), "version, the name, and a line a record");
        assert!(text.contains("\ncampaign.difficulty-setting = 3\n") && text.contains("\nversion = 1\n") && text.contains("\n[campaign]\nname = \"CAMP001\"\n"), "{}", text.get(..1500).unwrap_or(&text));
        assert!(saves.said.is_empty(), "nothing to say: {:?}", saves.said);
        // one change: one line, by its names
        let mut camp = CampaignSave::new("CAMP002", &d.gameflags);
        camp.flags.set(&[h("campaign"), h("difficulty-setting")], FlagValue::Int(4));
        saves.create(&camp, &d.gameflags).unwrap();
        let text = std::fs::read_to_string(dir.0.join("campaigns/CAMP002.toml")).unwrap();
        assert_eq!(section_lines(&text, GAMEFLAGS), ["campaign.difficulty-setting = 4"]);
        let back = saves.load::<CampaignSave>("CAMP002", &d.gameflags).unwrap().unwrap();
        assert_eq!(back.flags.value(&[h("campaign"), h("difficulty-setting")]), Some(FlagValue::Int(4)));
        assert_eq!(values(&back.flags), values(&camp.flags));
        // none
        saves.create(&CampaignSave::new("CAMP003", &d.gameflags), &d.gameflags).unwrap();
        let back = saves.load::<CampaignSave>("CAMP003", &d.gameflags).unwrap().unwrap();
        assert_eq!(values(&back.flags), values(&d.gameflags));
        assert_eq!(saves.list(Kind::Campaign).names, ["CAMP001", "CAMP002", "CAMP003"]);
    }

    /// A campaign's own `[campaign] last_character`, Reloaded's own key: a squad character's name,
    /// any other type as `h_xxxxxxxx`, read back as its type key; an older file without it gives
    /// None, and a later save replaces the line once.
    #[test]
    fn a_campaign_keeps_its_last_character() {
        let t = tree();
        let dir = scratch("last_character");
        let mut saves = saves_in(&dir.0);
        let mut camp = CampaignSave::new("CAMP001", &t);
        camp.last_character = Some(h("hawk"));
        saves.create(&camp, &t).unwrap();
        let text = std::fs::read_to_string(dir.0.join("campaigns/CAMP001.toml")).unwrap();
        assert!(text.contains("\n[campaign]\nname = \"CAMP001\"\nlast_character = \"hawk\"\n"), "{text}");
        let back = saves.load::<CampaignSave>("CAMP001", &t).unwrap().unwrap();
        assert_eq!(back.last_character, Some(h("hawk")));
        let mut camp = CampaignSave::new("CAMP002", &t);
        camp.last_character = Some(0x1234_5678);
        saves.create(&camp, &t).unwrap();
        let back = saves.load::<CampaignSave>("CAMP002", &t).unwrap().unwrap();
        assert_eq!(back.last_character, Some(0x1234_5678), "another type's key comes back as it was");
        let text = std::fs::read_to_string(dir.0.join("campaigns/CAMP002.toml")).unwrap();
        assert!(text.contains("last_character = \"h_12345678\""), "{text}");
        let mut back = back;
        back.last_character = Some(h("tex"));
        saves.save(&back, &t).unwrap();
        let text = std::fs::read_to_string(dir.0.join("campaigns/CAMP002.toml")).unwrap();
        assert_eq!(text.matches("last_character").count(), 1, "the key is replaced, not added twice: {text}");
        assert!(text.contains("last_character = \"tex\""), "{text}");
        assert!(saves.said.is_empty(), "nothing to say: {:?}", saves.said);
        // an older file without the key reads None
        let mut old = CampaignSave::new("CAMP003", &t);
        old.last_character = Some(h("brutus"));
        saves.create(&old, &t).unwrap();
        let path = dir.0.join("campaigns/CAMP003.toml");
        let text = std::fs::read_to_string(&path).unwrap().lines().filter(|l| !l.contains("last_character")).collect::<Vec<_>>().join("\n");
        std::fs::write(&path, text).unwrap();
        assert_eq!(saves.load::<CampaignSave>("CAMP003", &t).unwrap().unwrap().last_character, None);
    }

    /// The unlocks' tree of the game (common's default-global-gameflags.xmb: 26 bools, four of them true) with
    /// every flag changed reads back as it was, its paths by name where they are known; the last profile's
    /// and campaign's names read back whatever they hold; and a save of the unlocks alone leaves them.
    #[test]
    fn changed_unlocks_read_back() {
        let Some(d) = game_defaults() else { return };
        let dir = scratch("unlocks");
        let mut saves = saves_in(&dir.0);
        let records = d.global_gameflags.records(&[]);
        assert_eq!(records.len(), 26);
        assert_eq!(records.iter().filter(|(_, v, _)| *v == FlagValue::Bool(true)).count(), 4, "tex, brutus, flint and hawk");
        let mut unlocks = GlobalFlags::new(&d.global_gameflags);
        for (path, value, _) in &records {
            unlocks.flags.set(path, other(*value));
        }
        let data = GlobalData { last_profile: Some("PLAYER \"1\" \\ é\t".into()), last_campaign: Some("CAMP001".into()) };
        saves.save(&unlocks, &d.global_gameflags).unwrap();
        saves.save(&data, &()).unwrap();
        let back = saves.load::<GlobalFlags>(INSTALL, &d.global_gameflags).unwrap().unwrap();
        assert_eq!(values(&back.flags), values(&unlocks.flags));
        assert_eq!(saves.load::<GlobalData>(INSTALL, &()).unwrap(), Some(data));
        let text = std::fs::read_to_string(dir.0.join("install.toml")).unwrap();
        for line in ["unlocked.characters.mp_tex = false", "unlocked.characters.mp_mutant = true", "unlocked.characters.h_048b8580 = true", "last_campaign = \"CAMP001\""] {
            assert!(text.contains(&format!("\n{line}\n")), "{line}: {text}");
        }
        assert_eq!(saves.list(Kind::Install).names, [INSTALL]);
        // one unlock: one line, and the global data stays
        let mut unlocks = GlobalFlags::new(&d.global_gameflags);
        unlocks.flags.set(&[h("unlocked"), h("characters"), h("mp_mutant")], FlagValue::Bool(true));
        saves.save(&unlocks, &d.global_gameflags).unwrap();
        let text = std::fs::read_to_string(dir.0.join("install.toml")).unwrap();
        assert_eq!(section_lines(&text, GLOBAL_GAMEFLAGS), ["unlocked.characters.mp_mutant = true"]);
        assert_eq!(section_lines(&text, GLOBAL_DATA).len(), 2, "{text}");
    }

    /// The install file's two records, each held by its own ticket, write only their own sections: a save of
    /// the unlocks from a copy read before the last campaign changed doesn't undo it, and a save of the global
    /// data from a copy read before an unlock doesn't lose it. The file is made by whichever saves first, and
    /// is never created.
    #[test]
    fn the_install_files_records_keep_to_their_sections() {
        let t = tree();
        let dir = scratch("install_two");
        let mut saves = saves_in(&dir.0);
        assert!(saves.load::<GlobalData>(INSTALL, &()).unwrap().is_none());
        let mut unlocks = saves.load::<GlobalFlags>(INSTALL, &t).unwrap().unwrap_or_else(|| GlobalFlags::new(&t));
        let mut data = GlobalData { last_campaign: Some("CAMP001".into()), ..GlobalData::default() };
        saves.save(&data, &()).unwrap();
        unlocks.flags.set(&[h("campaign"), 0x0376_1692], FlagValue::Bool(true));
        saves.save(&unlocks, &t).unwrap();
        data.last_profile = Some("P1".into());
        saves.save(&data, &()).unwrap();
        assert_eq!(saves.load::<GlobalData>(INSTALL, &()).unwrap(), Some(GlobalData { last_profile: Some("P1".into()), last_campaign: Some("CAMP001".into()) }));
        let back = saves.load::<GlobalFlags>(INSTALL, &t).unwrap().unwrap();
        assert_eq!(back.flags.value(&[h("campaign"), 0x0376_1692]), Some(FlagValue::Bool(true)));
        assert!(saves.create(&data, &()).unwrap_err().contains("isn't created"));
        assert_eq!(said(&saves, "a section this build doesn't have"), 0, "each record's section is the kind's: {:?}", saves.said);
    }

    /// The first-run setup's folder (#801, `GameFiles`): none until it is saved, read back as written (a
    /// path with spaces and a quote), beside the install file's other records, which it leaves as they are;
    /// None writes the section's comment in the key's place, which reads as none; a key a later build wrote
    /// is kept.
    #[test]
    fn the_game_files_folder_reads_back() {
        let dir = scratch("game_files");
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.load::<GameFiles>(INSTALL, &()).unwrap(), None);
        let data = GlobalData { last_profile: Some("P1".into()), ..GlobalData::default() };
        saves.save(&data, &()).unwrap();
        let folder = PathBuf::from(r#"D:\Games\Brute "Force" Reloaded\game"#);
        saves.save(&GameFiles { folder: Some(folder.clone()) }, &()).unwrap();
        let mut again = saves_in(&dir.0);
        assert_eq!(again.load::<GameFiles>(INSTALL, &()).unwrap(), Some(GameFiles { folder: Some(folder) }));
        assert_eq!(again.load::<GlobalData>(INSTALL, &()).unwrap(), Some(data.clone()), "the other records stay");
        again.save(&GameFiles { folder: None }, &()).unwrap();
        let text = std::fs::read_to_string(dir.0.join(format!("{INSTALL}.{EXT}"))).unwrap();
        assert_eq!(section_lines(&text, GAME_FILES).iter().filter(|l| l.trim_start().starts_with("folder")).count(), 0, "{text}");
        assert_eq!(saves_in(&dir.0).load::<GameFiles>(INSTALL, &()).unwrap(), Some(GameFiles { folder: None }));
        let later = text.replace(&format!("[{GAME_FILES}]"), &format!("[{GAME_FILES}]\nportable = true"));
        std::fs::write(dir.0.join(format!("{INSTALL}.{EXT}")), later).unwrap();
        let mut third = saves_in(&dir.0);
        third.save(&GameFiles { folder: Some(PathBuf::from(r"E:\BF")) }, &()).unwrap();
        let text = std::fs::read_to_string(dir.0.join(format!("{INSTALL}.{EXT}"))).unwrap();
        assert!(text.contains("portable = true") && text.contains(r#"folder = "E:\\BF""#), "{text}");
        assert_eq!(saves_in(&dir.0).load::<GameFiles>(INSTALL, &()).unwrap().and_then(|f| f.folder), Some(PathBuf::from(r"E:\BF")));
    }

    /// What a later build wrote that this one doesn't know (a key before the first section, a key of a known
    /// section, a flag the defaults haven't, a section of its own) is said once, kept as it was through a
    /// save that changes the rest, and a second save writes the same text again.
    #[test]
    fn what_a_later_build_wrote_is_kept() {
        let t = tree();
        let dir = scratch("later");
        let path = dir.0.join("install.toml");
        std::fs::write(&path, "version = 1\nlater_top = 3\n\n[global-data]\nlast_profile = \"P1\"\nlater_key = \"x\" # a comment\n\n[global-gameflags]\ncampaign.h_03761692 = true\nh_12345678.h_9abcdef0 = 3\n\n[later-section]\nanything = [1, 2]\n").unwrap();
        let mut saves = saves_in(&dir.0);
        let data = saves.load::<GlobalData>(INSTALL, &()).unwrap().unwrap();
        let mut unlocks = saves.load::<GlobalFlags>(INSTALL, &t).unwrap().unwrap();
        assert_eq!(data.last_profile.as_deref(), Some("P1"));
        assert_eq!(unlocks.flags.value(&[h("campaign"), 0x0376_1692]), Some(FlagValue::Bool(true)));
        for kept in ["later_top", "later_key", "h_12345678.h_9abcdef0", "[later-section]"] {
            assert_eq!(said(&saves, kept), 1, "{kept}: {:?}", saves.said);
        }
        unlocks.flags.set(&[h("campaign"), h("difficulty-setting")], FlagValue::Int(4));
        saves.save(&unlocks, &t).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        for line in ["later_top = 3", "later_key = \"x\" # a comment", "h_12345678.h_9abcdef0 = 3", "[later-section]\nanything = [1, 2]", "campaign.difficulty-setting = 4", "campaign.h_03761692 = true", "last_profile = \"P1\""] {
            assert!(text.contains(&format!("\n{line}\n")), "{line}: {text}");
        }
        // the second read says nothing new, and its saves write the first's text
        let count = saves.said.len();
        let again = saves.load::<GlobalFlags>(INSTALL, &t).unwrap().unwrap();
        saves.save(&again, &t).unwrap();
        let again = saves.load::<GlobalData>(INSTALL, &()).unwrap().unwrap();
        saves.save(&again, &()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert_eq!(saves.said.len(), count);
        // a new build's global data saved over it (not read first) keeps them too, writes its own keys, and
        // leaves the unlocks' section as the unlocks' record wrote it, its comment too
        let fresh = GlobalData { last_campaign: Some("C".into()), ..GlobalData::default() };
        saves.save(&fresh, &()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\nlater_key = \"x\" # a comment\n") && text.contains("\nh_12345678.h_9abcdef0 = 3\n") && text.contains("\nanything = [1, 2]\n"), "{text}");
        assert!(!text.contains("last_profile") && text.contains("\nlast_campaign = \"C\"\n"), "the record's own keys are its own: {text}");
        assert!(text.contains("\n[global-gameflags]\n# only the flags that differ from the game's common/default-global-gameflags.xmb\ncampaign.difficulty-setting = 4\ncampaign.h_03761692 = true\n"), "the unlocks stay: {text}");
        // a section's own comment goes when its record writes it (made again, not twice), another's stays
        std::fs::write(&path, text.replace("[global-data]\n", "[global-data]\n# a player's note\n")).unwrap();
        let unlocks = saves.load::<GlobalFlags>(INSTALL, &t).unwrap().unwrap();
        saves.save(&unlocks, &t).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\n[global-data]\n# a player's note\nlast_campaign = \"C\"\n"), "{text}");
        assert_eq!(text.matches("# only the flags that differ").count(), 1, "{text}");
        saves.save(&fresh, &()).unwrap();
        assert!(!std::fs::read_to_string(&path).unwrap().contains("a player's note"));
    }

    /// A line that doesn't read is said with its line number and keeps the value it had, and the next save
    /// drops it: a value that isn't the record's type, a path to a folder, a path with an empty name, a line
    /// that isn't `key = value`, a section line without its `]`. Of a key written twice the later line is the
    /// one read.
    #[test]
    fn a_line_that_doesnt_read_is_said_and_dropped() {
        let t = tree();
        let dir = scratch("bad");
        let path = dir.0.join("campaigns/C1.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "version = 1\n[campaign]\nname = \"C1\"\n[gameflags]\ncampaign.h_03761692 = maybe\ncampaign = 4\ncampaign..state = 1\njust words\n[open\ncampaign.difficulty-setting = 2.5\ncampaign.difficulty-setting = 4\ncampaign.h_1234abcd = \"2.25\"\n").unwrap();
        let mut saves = saves_in(&dir.0);
        let camp = saves.load::<CampaignSave>("C1", &t).unwrap().unwrap();
        assert_eq!(camp.flags.value(&[h("campaign"), 0x0376_1692]), Some(FlagValue::Bool(false)));
        assert_eq!(camp.flags.value(&[h("campaign"), h("difficulty-setting")]), Some(FlagValue::Int(4)));
        assert_eq!(camp.flags.value(&[h("campaign"), 0x1234_ABCD]), Some(FlagValue::Float(2.25)), "a quoted number reads");
        for (n, why) in [(5, "not true or false"), (6, "a folder of flags"), (7, "not a flag's path"), (8, "not `key = value`"), (9, "closing ]"), (10, "not a whole number")] {
            assert_eq!(said(&saves, &format!("line {n}: ")), 1, "line {n}: {:?}", saves.said);
            assert!(saves.said.values().any(|l| l.contains(&format!("line {n}: ")) && l.contains(why)), "line {n}: {why}: {:?}", saves.said);
        }
        saves.save(&camp, &t).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        for gone in ["maybe", "campaign = 4", "campaign..state", "just words", "[open", "2.5"] {
            assert!(!text.contains(gone), "{gone}: {text}");
        }
        assert!(text.contains("\ncampaign.difficulty-setting = 4\n") && text.contains("\ncampaign.h_1234abcd = 2.25\n"), "{text}");
        // a file of more than MAX_WARNINGS lines to say says that many, then how many more; lines alike are one
        let lines: String = (0..MAX_WARNINGS + 5).map(|k| format!("campaign.later{k} = 1\n")).collect();
        std::fs::write(&path, format!("version = 1\n[gameflags]\n{lines}{}", "campaign.h_03761692 = x\n".repeat(3))).unwrap();
        let mut fresh = saves_in(&dir.0);
        let _ = fresh.load::<CampaignSave>("C1", &t);
        assert_eq!(fresh.said.len(), MAX_WARNINGS + 1, "{:?}", fresh.said);
        assert_eq!(said(&fresh, "and 6 more"), 1, "five kept lines and the bad one: {:?}", fresh.said);
        let _ = fresh.load::<CampaignSave>("C1", &t);
        assert_eq!(fresh.said.len(), MAX_WARNINGS + 1, "said once a run");
    }

    /// A file that is there but a load of the run can't read is said once in the game's words and is never
    /// written by that run, however often it is loaded or saved (a create is refused as for any
    /// file there): a folder in its place, a file of no version, of a later one, of one that isn't a number,
    /// of more than 1 MiB. A list leaves each out and gives the game's "Unable to load" for it. Deleting one
    /// (the game's A, FUN_0007bd70) is allowed, and a create after it writes.
    #[test]
    fn a_file_that_cant_be_read_is_never_written() {
        let t = tree();
        let dir = scratch("unreadable");
        std::fs::create_dir_all(dir.0.join("install.toml")).unwrap();
        let mut saves = saves_in(&dir.0);
        for _ in 0..2 {
            assert!(saves.load::<GlobalData>(INSTALL, &()).is_err());
            assert!(saves.load::<GlobalFlags>(INSTALL, &t).is_err());
            assert!(saves.save(&GlobalData::default(), &()).unwrap_err().contains("couldn't be read this run"));
            assert!(saves.save(&GlobalFlags::new(&t), &t).unwrap_err().contains("couldn't be read this run"));
        }
        assert!(dir.0.join("install.toml").is_dir());
        assert_eq!(said(&saves, UNREADABLE_INSTALL), 1, "{:?}", saves.said);
        assert_eq!(saves.list(Kind::Install), Listing { names: vec![], messages: vec![UNREADABLE_INSTALL.into()] });
        let campaigns = dir.0.join("campaigns");
        std::fs::create_dir_all(&campaigns).unwrap();
        let big = format!("version = 1\n[campaign]\nname = \"BIG\"\n{}", "# padding\n".repeat(MAX_FILE / 10 + 1));
        for (name, text, why) in [("NOVER", "[campaign]\nname = \"NOVER\"\n".to_string(), "no `version"), ("LATER", "version = 2\n[campaign]\nname = \"LATER\"\n".into(), "a later build"),
                                  ("BADVER", "version = one\n".into(), "not a version"), ("BIG", big, "more than 1 MiB")] {
            let path = campaigns.join(format!("{name}.toml"));
            std::fs::write(&path, &text).unwrap();
            let err = saves.load::<CampaignSave>(name, &t).unwrap_err();
            assert!(err.contains(why), "{name}: {err}");
            assert_eq!(saves.save(&CampaignSave::new(name, &t), &t), Err(format!("The campaign's save file {DAMAGED}")), "{name}");
            assert_eq!(saves.create(&CampaignSave::new(name, &t), &t), Err(NAME_TAKEN.into()), "{name}: it is there");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{name} is as it was");
            assert_eq!(said(&saves, &format!("Unable to load \"{name}\".")), 1, "{name}: {:?}", saves.said);
        }
        let listed = saves.list(Kind::Campaign);
        assert!(listed.names.is_empty(), "none of them is listed");
        assert_eq!(listed.messages, ["Unable to load \"BADVER\".", "Unable to load \"BIG\".", "Unable to load \"LATER\".", "Unable to load \"NOVER\"."]);
        assert_eq!(std::fs::read_dir(&campaigns).unwrap().count(), 4, "and nothing was made beside them");
        // the game's A: deleted, then made from the defaults
        saves.delete(Kind::Campaign, "LATER").unwrap();
        saves.create(&CampaignSave::new("LATER", &t), &t).unwrap();
        assert!(saves.load::<CampaignSave>("LATER", &t).unwrap().is_some());
    }

    /// Another program holding the install file open with no sharing as the run first reads it (os error 32),
    /// and letting go before the save: the run still doesn't write it, and the next run reads it as it was
    /// (Windows).
    #[cfg(windows)]
    #[test]
    fn a_file_held_open_as_it_is_read_is_not_written() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = scratch("held");
        let path = dir.0.join("install.toml");
        let held = "version = 1\n[global-data]\nlast_profile = \"P1\"\n";
        std::fs::write(&path, held).unwrap();
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
        let mut saves = saves_in(&dir.0);
        let err = saves.load::<GlobalData>(INSTALL, &()).unwrap_err();
        drop(lock);
        assert!(err.contains("os error 32"), "{err}");
        assert!(saves.save(&GlobalData::default(), &()).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), held);
        let again = saves_in(&dir.0).load::<GlobalData>(INSTALL, &()).unwrap().unwrap();
        assert_eq!(again.last_profile.as_deref(), Some("P1"));
    }

    /// A save's own read that fails (another program holding the file as the save reads it, os error 32), and a
    /// list's after the file's first, mark nothing: the save is refused in plain words (the path and reason said
    /// on the console) and the list leaves the file out; once the file is let go the save writes (Windows).
    #[cfg(windows)]
    #[test]
    fn a_failed_read_in_a_save_marks_nothing() {
        use std::os::windows::fs::OpenOptionsExt;
        let t = tree();
        let dir = scratch("held_at_save");
        let mut saves = saves_in(&dir.0);
        saves.create(&CampaignSave::new("C1", &t), &t).unwrap();
        let mut camp = saves.load::<CampaignSave>("C1", &t).unwrap().unwrap();
        camp.flags.set(&[h("campaign"), h("difficulty-setting")], FlagValue::Int(4));
        let path = dir.0.join("campaigns/C1.toml");
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
        let err = saves.save(&camp, &t).unwrap_err();
        assert_eq!(err, format!("The campaign's save file {DAMAGED}"));
        let listed = saves.list(Kind::Campaign);
        assert!(listed.names.is_empty(), "{listed:?}");
        assert_eq!(listed.messages, ["Unable to load \"C1\"."]);
        drop(lock);
        assert!(saves.unreadable.is_empty(), "{:?}", saves.unreadable);
        assert_eq!(said(&saves, "os error 32"), 1, "said once: {:?}", saves.said);
        assert_eq!(said(&saves, "doesn't write it"), 0, "{:?}", saves.said);
        saves.save(&camp, &t).unwrap();
        assert_eq!(saves.load::<CampaignSave>("C1", &t).unwrap().unwrap().flags.value(&[h("campaign"), h("difficulty-setting")]), Some(FlagValue::Int(4)));
    }

    /// A load that fails after the file's first read marks it all the same (R2-1): the list reads the profile
    /// well, the load after the pick finds it held (os error 32), the caller plays on from the defaults, and
    /// a save of them is refused after the file is let go. It is left as it was; the next run reads it.
    /// The same for the install file, read by the `GlobalData` load and then the `GlobalFlags` one (Windows).
    #[cfg(windows)]
    #[test]
    fn a_failed_load_marks_the_file_after_a_good_read() {
        use std::os::windows::fs::OpenOptionsExt;
        let t = tree();
        let dir = scratch("held_at_load");
        let mut saves = saves_in(&dir.0);
        let mut player = ProfileSave::new("P1");
        player.options.aim_invert = !player.options.aim_invert;
        saves.create(&player, &()).unwrap();
        let path = dir.0.join("profiles/P1.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.list(Kind::Profile).names, ["P1"], "the list reads it well");
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
        let err = saves.load::<ProfileSave>("P1", &()).unwrap_err();
        assert!(err.contains("os error 32"), "{err}");
        assert_eq!(said(&saves, "this run doesn't write it"), 1, "{:?}", saves.said);
        drop(lock);
        let err = saves.save(&ProfileSave::new("P1"), &()).unwrap_err();
        assert_eq!(err, format!("The profile's save file {DAMAGED}"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "the player's file is as it was");
        assert!(saves.unreadable.contains_key(&file_key(Kind::Profile, &path)), "{:?}", saves.unreadable);
        assert_eq!(saves_in(&dir.0).load::<ProfileSave>("P1", &()), Ok(Some(player)), "the next run reads it");

        let install = dir.0.join("install.toml");
        let mut saves = saves_in(&dir.0);
        saves.save(&GlobalData { last_profile: Some("P1".into()), ..GlobalData::default() }, &()).unwrap();
        let text = std::fs::read_to_string(&install).unwrap();
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.load::<GlobalData>(INSTALL, &()).unwrap().unwrap().last_profile.as_deref(), Some("P1"));
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&install).unwrap();
        assert!(saves.load::<GlobalFlags>(INSTALL, &t).unwrap_err().contains("os error 32"));
        drop(lock);
        assert!(saves.save(&GlobalFlags::new(&t), &t).unwrap_err().contains("couldn't be read this run"));
        assert!(saves.save(&GlobalData::default(), &()).unwrap_err().contains("couldn't be read this run"));
        assert_eq!(std::fs::read_to_string(&install).unwrap(), text, "the install file is as it was");
    }

    /// A lock that outlasts the retries marks nothing for `load_unless_locked`, whose caller takes no defaults
    /// (#860): the list reads the profile well, the load finds it held (os error 32) and says so, and once it is
    /// let go the profile is read with its options and a save of a change writes it (Windows).
    #[cfg(windows)]
    #[test]
    fn a_lock_past_the_retries_marks_nothing_for_load_unless_locked() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = scratch("unless_locked");
        let mut player = ProfileSave::new("P1");
        player.options.aim_invert = !player.options.aim_invert;
        saves_in(&dir.0).create(&player, &()).unwrap();
        let path = dir.0.join("profiles/P1.toml");
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.list(Kind::Profile).names, ["P1"], "the list reads it well");
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
        let err = saves.load_unless_locked::<ProfileSave>("P1", &()).unwrap_err();
        assert!(err.contains("os error 32"), "{err}");
        assert!(saves.unreadable.is_empty(), "{:?}", saves.unreadable);
        assert_eq!(said(&saves, "os error 32"), 1, "{:?}", saves.said);
        assert_eq!(said(&saves, "doesn't write it"), 0, "{:?}", saves.said);
        drop(lock);
        let mut selected = saves.load_unless_locked::<ProfileSave>("P1", &()).unwrap().unwrap();
        assert_eq!(selected, player);
        selected.options.aim_invert = !selected.options.aim_invert;
        saves.save(&selected, &()).unwrap();
        assert_eq!(saves_in(&dir.0).load::<ProfileSave>("P1", &()), Ok(Some(selected)), "in the file");
    }

    /// A lock let go while a load retries: the load reads the file, and nothing is said or marked. A thread
    /// holds the file with no sharing and lets go about 10 ms later, well inside the 75 ms of retries. A busy
    /// machine can wake that thread too late (a 10 ms sleep was seen to take 57 ms), so a load that the lock
    /// outlasts is tried over, up to ten times (Windows).
    #[cfg(windows)]
    #[test]
    fn a_lock_let_go_during_the_retries_is_read() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = scratch("let_go");
        let player = ProfileSave::new("P1");
        saves_in(&dir.0).create(&player, &()).unwrap();
        let path = dir.0.join("profiles/P1.toml");
        for attempt in 1..=10 {
            let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
            let holder = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(10));
                drop(lock);
            });
            let mut saves = saves_in(&dir.0);
            let loaded = saves.load::<ProfileSave>("P1", &());
            holder.join().unwrap();
            if loaded.is_err() && attempt < 10 {
                continue;
            }
            assert_eq!(loaded, Ok(Some(player)), "try {attempt}");
            assert!(saves.unreadable.is_empty() && saves.said.is_empty(), "{:?} {:?}", saves.unreadable, saves.said);
            break;
        }
    }

    /// A load that fails for anything but a lock marks the file by either method, whatever read it well before:
    /// the list reads the profile, the file then turns into a later build's, the load gives the reason, and a
    /// save of the defaults is refused, the file left as it was written.
    #[test]
    fn a_damaged_file_after_a_good_read_is_marked_by_either_load() {
        type Load = fn(&mut Saves) -> Result<Option<ProfileSave>, String>;
        let loads: [(&str, Load); 2] = [("load", |s| s.load("P1", &())), ("load_unless_locked", |s| s.load_unless_locked("P1", &()))];
        for (method, load) in loads {
            let dir = scratch(&format!("damaged_{method}"));
            saves_in(&dir.0).create(&ProfileSave::new("P1"), &()).unwrap();
            let path = dir.0.join("profiles/P1.toml");
            let mut saves = saves_in(&dir.0);
            assert_eq!(saves.list(Kind::Profile).names, ["P1"], "the list reads it well");
            std::fs::write(&path, "version = 2\n").unwrap();
            let err = load(&mut saves).unwrap_err();
            assert!(err.contains("version 2"), "{method}: {err}");
            assert!(saves.unreadable.contains_key(&file_key(Kind::Profile, &path)), "{method}: {:?}", saves.unreadable);
            let err = saves.save(&ProfileSave::new("P1"), &()).unwrap_err();
            assert_eq!(err, format!("The profile's save file {DAMAGED}"), "{method}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "version = 2\n", "{method}: as it was written");
        }
    }

    /// A file's marks are by its name in any case, as Windows finds it: a list that can't read `camp.toml`
    /// marks it, and a load or a save of `CAMP` (the same file) is refused for it (Windows).
    #[cfg(windows)]
    #[test]
    fn a_files_marks_are_by_its_name_in_any_case() {
        let t = tree();
        let dir = scratch("case");
        let campaigns = dir.0.join("campaigns");
        std::fs::create_dir_all(&campaigns).unwrap();
        std::fs::write(campaigns.join("camp.toml"), "version = 2\n").unwrap();
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.list(Kind::Campaign).messages, ["Unable to load \"camp\"."]);
        assert!(saves.load::<CampaignSave>("CAMP", &t).unwrap_err().contains("version 2"));
        assert_eq!(saves.save(&CampaignSave::new("CAMP", &t), &t), Err(format!("The campaign's save file {DAMAGED}")));
        assert_eq!(std::fs::read_to_string(campaigns.join("camp.toml")).unwrap(), "version = 2\n");
        assert_eq!(said(&saves, "Unable to load"), 1, "{:?}", saves.said);
    }

    /// A save is written whole, made and saved again, through a temporary file that doesn't stay; a temporary
    /// file a crashed write left (another process's, a minute old) goes before the file is next read, a young
    /// one (a write in progress) stays and isn't listed; a write the system refuses says why and leaves what
    /// was there.
    #[test]
    fn a_save_is_written_whole() {
        let t = tree();
        let dir = scratch("atomic");
        let mut saves = saves_in(&dir.0);
        saves.create(&CampaignSave::new("C1", &t), &t).unwrap();
        let campaigns = dir.0.join("campaigns");
        let files = |d: &Path| -> Vec<String> {
            let mut v: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            v
        };
        assert_eq!(files(&campaigns), ["C1.toml"]);
        saves.save(&CampaignSave::new("C1", &t), &t).unwrap();
        assert_eq!(files(&campaigns), ["C1.toml"]);
        let stale = campaigns.join("C1.toml.4242.tmp");
        std::fs::write(&stale, "half a file").unwrap();
        age(&stale, 120);
        let young = campaigns.join("C2.toml.4243.tmp");
        std::fs::write(&young, "a write in progress").unwrap();
        assert!(saves.load::<CampaignSave>("C1", &t).unwrap().is_some());
        assert!(!stale.exists(), "the stale one went");
        assert_eq!(saves.list(Kind::Campaign).names, ["C1"]);
        assert!(young.exists(), "the young one stays");
        // the campaigns' folder is a file: the write can't be made
        let other = scratch("atomic_refused");
        std::fs::write(other.0.join("campaigns"), "x").unwrap();
        let mut saves = saves_in(&other.0);
        let err = saves.create(&CampaignSave::new("C1", &t), &t).unwrap_err();
        assert_eq!(err, format!("The campaign's save file {NOT_WRITTEN}"));
        assert_eq!(said(&saves, "couldn't write"), 1);
        assert_eq!(std::fs::read_to_string(other.0.join("campaigns")).unwrap(), "x");
        assert_eq!(files(&other.0), ["campaigns"]);
    }

    /// What a screen shows when a made save can't be saved is short and has no path (the file gone, a damaged one;
    /// a profile's and a campaign's), and shown as it is, no string of the game's; the console has the path and why
    /// (#771).
    #[test]
    fn a_refused_save_shows_plain_words() {
        let t = tree();
        let dir = scratch("plain_words");
        let mut saves = saves_in(&dir.0);
        saves.create(&ProfileSave::new("P1"), &()).unwrap();
        saves.create(&CampaignSave::new("C1", &t), &t).unwrap();
        std::fs::remove_file(dir.0.join("profiles/P1.toml")).unwrap();
        std::fs::write(dir.0.join("campaigns/C1.toml"), "not a save").unwrap();
        let gone = saves.save(&ProfileSave::new("P1"), &()).unwrap_err();
        let damaged = saves.save(&CampaignSave::new("C1", &t), &t).unwrap_err();
        assert_eq!(gone, "The profile's save file is missing, so it isn't saved.");
        assert_eq!(damaged, "The campaign's save file is damaged or can't be read, so it isn't saved.");
        for why in [&gone, &damaged] {
            assert!(!why.contains(['\\', '/']) && why.len() < 80, "{why}");
            assert_eq!(words_id(why), None, "{why}");
        }
        assert_eq!(said(&saves, "P1.toml isn't there to save into"), 1, "{:?}", saves.said);
        assert_eq!(said(&saves, "C1.toml: no `version"), 1, "{:?}", saves.said);
        // a file an earlier read marked: the save it refuses says the path and reason too, once
        let mut saves = saves_in(&dir.0);
        assert!(saves.load::<CampaignSave>("C1", &t).is_err());
        for _ in 0..2 {
            assert_eq!(saves.save(&CampaignSave::new("C1", &t), &t), Err(damaged.clone()));
        }
        assert_eq!(said(&saves, "C1.toml couldn't be read this run (no `version"), 1, "{:?}", saves.said);
    }

    /// A delete the system refuses (a folder where the file is, which no file delete removes) says so in plain
    /// words, the path and reason on the console, and deletes nothing (#771).
    #[test]
    fn a_refused_delete_says_so() {
        let dir = scratch("refused_delete");
        let mut saves = saves_in(&dir.0);
        for (kind, folder, word) in [(Kind::Profile, "profiles", "profile"), (Kind::Campaign, "campaigns", "campaign")] {
            let path = dir.0.join(folder).join("X1.toml");
            std::fs::create_dir_all(&path).unwrap();
            assert_eq!(saves.delete(kind, "X1"), Err(format!("The {word}'s save file couldn't be deleted.")));
            assert_eq!(said(&saves, &format!("saves: couldn't delete {}: ", path.display())), 1, "{:?}", saves.said);
            assert!(path.is_dir());
        }
    }

    /// A profile's name is a campaign's too, and a campaign's a profile's, in any case (#774: the game's saved
    /// games share one name space): `create` refuses it, a file that can't be read taking its name all the
    /// same. Each kind's saves go on in its own files.
    #[test]
    fn profiles_and_campaigns_share_names() {
        let t = tree();
        let dir = scratch("shared_names");
        let mut saves = saves_in(&dir.0);
        saves.create(&ProfileSave::new("Tex"), &()).unwrap();
        saves.create(&CampaignSave::new("CAMP001", &t), &t).unwrap();
        assert_eq!(saves.create(&CampaignSave::new("TEX", &t), &t), Err(NAME_TAKEN.into()));
        assert_eq!(saves.create(&ProfileSave::new("camp001"), &()), Err(NAME_TAKEN.into()));
        assert!(!dir.0.join("campaigns/TEX.toml").exists() && !dir.0.join("profiles/camp001.toml").exists());
        std::fs::write(dir.0.join("profiles/Bad.toml"), "not a save").unwrap();
        assert_eq!(saves.create(&CampaignSave::new("bad", &t), &t), Err(NAME_TAKEN.into()));
        assert!(saves.unreadable.is_empty(), "nothing of it is read or marked: {:?}", saves.unreadable);
        saves.save(&ProfileSave::new("Tex"), &()).unwrap();
        saves.create(&CampaignSave::new("Other", &t), &t).unwrap();
        assert_eq!(saves.list(Kind::Campaign).names, ["CAMP001", "Other"]);
    }

    /// A profile and a campaign of one name both on disk already (made before #774, or by hand): each lists,
    /// loads, saves and deletes on its own, and `stems_in_use` has the name whichever kind asks.
    #[test]
    fn a_profile_and_a_campaign_of_one_name_on_disk_work() {
        let t = tree();
        let dir = scratch("both_kinds");
        let mut saves = saves_in(&dir.0);
        saves.create(&ProfileSave::new("Tex"), &()).unwrap();
        // (`create` refuses the second, so the campaign's file is made in another folder and copied in)
        let other = scratch("both_kinds_campaign");
        saves_in(&other.0).create(&CampaignSave::new("Tex", &t), &t).unwrap();
        std::fs::create_dir_all(dir.0.join("campaigns")).unwrap();
        std::fs::copy(other.0.join("campaigns/Tex.toml"), dir.0.join("campaigns/Tex.toml")).unwrap();
        assert_eq!(saves.list(Kind::Profile).names, ["Tex"]);
        assert_eq!(saves.list(Kind::Campaign).names, ["Tex"]);
        for kind in [Kind::Profile, Kind::Campaign] {
            assert_eq!(saves.stems_in_use(kind), ["Tex", "Tex"], "{kind:?}");
        }

        let mut player = saves.load::<ProfileSave>("Tex", &()).unwrap().expect("the profile");
        let mut campaign = saves.load::<CampaignSave>("Tex", &t).unwrap().expect("the campaign");
        player.options.aim_invert = !player.options.aim_invert;
        campaign.last_character = Some(h("brutus"));
        saves.save(&player, &()).unwrap();
        saves.save(&campaign, &t).unwrap();
        let mut saves = saves_in(&dir.0);
        assert_eq!(saves.load::<ProfileSave>("Tex", &()), Ok(Some(player)));
        assert_eq!(saves.load::<CampaignSave>("Tex", &t), Ok(Some(campaign)));

        saves.delete(Kind::Profile, "Tex").unwrap();
        assert!(saves.list(Kind::Profile).names.is_empty());
        assert_eq!(saves.list(Kind::Campaign).names, ["Tex"], "the campaign stays");
        saves.delete(Kind::Campaign, "Tex").unwrap();
        assert!(saves.list(Kind::Campaign).names.is_empty() && saves.stems_in_use(Kind::Profile).is_empty());
    }

    /// BF_SAVE_LOG's survey reads every save over the game's defaults and changes nothing: it makes no file,
    /// and a stale temporary file stays for the next read outside it, which removes it.
    #[test]
    fn the_survey_changes_nothing() {
        let Some(_) = game_defaults() else { return };
        let dir = scratch("survey");
        saves_in(&dir.0).create(&ProfileSave::new("P1"), &()).unwrap();
        let file = dir.0.join("profiles/P1.toml");
        let before = std::fs::read_to_string(&file).unwrap();
        let stale = dir.0.join("profiles/P1.toml.4242.tmp");
        std::fs::write(&stale, "half a file").unwrap();
        age(&stale, 120);
        let mut saves = saves_in(&dir.0);
        saves.survey(&data_dir());
        assert!(stale.exists(), "the survey leaves it");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        assert!(!dir.0.join("install.toml").exists() && !dir.0.join("campaigns").exists(), "nothing made");
        assert!(saves.load::<ProfileSave>("P1", &()).unwrap().is_some());
        assert!(!stale.exists(), "the next read removes it");
    }

    /// Profiles: made (`create`) and saved under their names, listed by name in any case; a create of a name
    /// whose file is there, a name that makes another save's file name, an empty name, a built-in and a
    /// built-in's name are refused in the game's words, and a save of one whose file isn't there makes
    /// nothing; a device name's file is `CON_.toml`; a file copied under another name is the copy's; a file
    /// no name makes is left out; a deleted one is gone, and deleting one that isn't there is no error.
    #[test]
    fn profiles_are_made_saved_listed_and_deleted() {
        let dir = scratch("profiles");
        let mut saves = saves_in(&dir.0);
        let profiles = dir.0.join("profiles");
        for name in ["bravo", "Alpha", "charlie 2", "CON", "x?"] {
            saves.create(&ProfileSave::new(name), &()).unwrap();
        }
        assert_eq!(saves.list(Kind::Profile).names, ["Alpha", "bravo", "charlie 2", "CON", "x?"]);
        assert!(profiles.join("CON_.toml").is_file() && profiles.join("x_.toml").is_file());
        for (name, why) in [("bravo", "its file is there"), ("BRAVO", "Windows' one file"), ("x!", "x! makes x?'s file name")] {
            if name == "BRAVO" && !cfg!(windows) {
                continue;
            }
            assert_eq!(saves.create(&ProfileSave::new(name), &()), Err(NAME_TAKEN.into()), "{name}: {why}");
        }
        assert_eq!(saves.save(&ProfileSave::new("x!"), &()), Err(NAME_TAKEN.into()), "x?'s file holds x?");
        assert_eq!(saves.create(&ProfileSave::new("  "), &()), Err(EMPTY_NAME.into()));
        assert_eq!(saves.create(&ProfileSave::new("Inverted"), &()), Err(RESERVED_NAME.into()));
        assert_eq!(saves.save(&ProfileSave::new("default"), &()), Err(RESERVED_NAME.into()));
        let built_in = ProfileSave { built_in: true, ..ProfileSave::new("DEFAULT") };
        assert!(saves.save(&built_in, &()).unwrap_err().contains("built-in"));
        // a save of a profile that was never made makes nothing (the game's OPEN_EXISTING)
        assert_eq!(saves.save(&ProfileSave::new("nobody"), &()), Err(format!("The profile's save file {GONE}")));
        assert!(!profiles.join("nobody.toml").exists());
        // saved again under its own name: written over
        let mut bravo = saves.load::<ProfileSave>("bravo", &()).unwrap().unwrap();
        assert_eq!((bravo.id, bravo.built_in), (h("bravo"), false));
        bravo.options.aim_invert = true;
        saves.save(&bravo, &()).unwrap();
        assert!(saves.load::<ProfileSave>("bravo", &()).unwrap().unwrap().options.aim_invert);
        // a copy under another name is the copy's; a file no name makes is left out, and said
        std::fs::copy(profiles.join("Alpha.toml"), profiles.join("Delta.toml")).unwrap();
        std::fs::write(profiles.join("e!.toml"), "version = 1\n").unwrap();
        assert_eq!(saves.list(Kind::Profile).names, ["Alpha", "bravo", "charlie 2", "CON", "Delta", "x?"]);
        assert_eq!(saves.load::<ProfileSave>("Delta", &()).unwrap().unwrap().name, "Delta");
        assert_eq!(said(&saves, "e!.toml"), 1);
        // deleted
        saves.delete(Kind::Profile, "bravo").unwrap();
        assert!(!profiles.join("bravo.toml").exists() && !saves.list(Kind::Profile).names.contains(&"bravo".to_string()));
        assert_eq!(saves.delete(Kind::Profile, "bravo"), Ok(()));
    }

    /// A made profile can't have a built-in's name in any case (the tester's finding on #738): a file named for
    /// one (a hand-made `DEFAULT.toml`, or `inverted.toml` holding `INVERTED`) is left out of the list and
    /// isn't loaded, said once a file however often it is met, and left as it is; none is created, of a
    /// profile or a campaign. A file of another name that holds one is that file's save by the copy rule
    /// (`disk_name`): `PLAYER003.toml` holding `name = "Default"` is `PLAYER003`.
    #[test]
    fn a_built_in_profiles_name_is_left_out() {
        let t = tree();
        let dir = scratch("reserved");
        let profiles = dir.0.join("profiles");
        std::fs::create_dir_all(&profiles).unwrap();
        let by_hand = "version = 1\n[player-profile]\naim_invert = true\n";
        std::fs::write(profiles.join("DEFAULT.toml"), by_hand).unwrap();
        std::fs::write(profiles.join("inverted.toml"), "version = 1\n[player-profile]\nname = \"INVERTED\"\n").unwrap();
        std::fs::write(profiles.join("PLAYER003.toml"), "version = 1\n[player-profile]\nname = \"Default\"\n").unwrap();
        let mut saves = saves_in(&dir.0);
        saves.create(&ProfileSave::new("P1"), &()).unwrap();
        for _ in 0..2 {
            assert_eq!(saves.list(Kind::Profile), Listing { names: vec!["P1".into(), "PLAYER003".into()], messages: vec![] });
        }
        assert_eq!(saves.load::<ProfileSave>("DEFAULT", &()), Ok(None));
        assert_eq!(saves.load::<ProfileSave>("Inverted", &()), Ok(None));
        assert_eq!(saves.load::<ProfileSave>("PLAYER003", &()).unwrap().unwrap().name, "PLAYER003");
        assert_eq!(said(&saves, RESERVED_NAME), 2, "once each: {:?}", saves.said);
        assert_eq!(saves.create(&ProfileSave::new("default"), &()), Err(RESERVED_NAME.into()));
        assert_eq!(std::fs::read_to_string(profiles.join("DEFAULT.toml")).unwrap(), by_hand);
        assert_eq!(saves.create(&CampaignSave::new("DEFAULT", &t), &t), Err(RESERVED_NAME.into()));
        assert!(!dir.0.join("campaigns").exists());
    }

    /// The game's limits: 30 made profiles (32 with the built-ins) and 32 campaigns. One more is refused in
    /// the game's words; more on the disk (put there by hand) gives the first by name, and the game's words
    /// among the list's messages and once on the console. Only the saves that read count (FUN_0007aa00
    /// counts the ones it loads).
    #[test]
    fn the_games_limits() {
        let t = tree();
        let dir = scratch("limits");
        let mut saves = saves_in(&dir.0);
        for k in 0..MAX_PROFILES {
            saves.create(&ProfileSave::new(&format!("P{k:03}")), &()).unwrap();
        }
        assert_eq!(saves.create(&ProfileSave::new("ONE MORE"), &()), Err(MAX_PROFILES_MADE.into()));
        saves.save(&ProfileSave::new("P000"), &()).unwrap();
        std::fs::write(dir.0.join("profiles/ZZZ.toml"), "version = 1\n").unwrap();
        for _ in 0..2 {
            let listed = saves.list(Kind::Profile);
            assert_eq!((listed.names.len(), listed.names.last().map(String::as_str)), (MAX_PROFILES, Some("P029")));
            assert_eq!(listed.messages, [TOO_MANY_PROFILES]);
        }
        assert_eq!(said(&saves, TOO_MANY_PROFILES), 1);
        // a file that can't be read doesn't count: one more may be made beside it
        saves.delete(Kind::Profile, "ZZZ").unwrap();
        saves.delete(Kind::Profile, "P029").unwrap();
        std::fs::write(dir.0.join("profiles/BAD.toml"), "version = 2\n").unwrap();
        saves.create(&ProfileSave::new("P029"), &()).unwrap();
        assert_eq!(saves.create(&ProfileSave::new("ONE MORE"), &()), Err(MAX_PROFILES_MADE.into()));
        assert_eq!(saves.list(Kind::Profile).messages, ["Unable to load \"BAD\"."]);
        for k in 0..MAX_CAMPAIGNS {
            saves.create(&CampaignSave::new(&format!("CAMP{k:03}"), &t), &t).unwrap();
        }
        assert_eq!(saves.create(&CampaignSave::new("CAMP999", &t), &t), Err(MAX_CAMPAIGNS_MADE.into()));
        assert_eq!(saves.list(Kind::Campaign).names.len(), MAX_CAMPAIGNS);
    }

    /// A profile's options read back as they were written, with settings.toml's old keys and words; DEFAULT's are
    /// comments only; a hand edit's Look Sensitivity outside 0 to 1 is kept inside and said, a word that isn't
    /// one keeps the default; and the run's options in force start as DEFAULT's (#744).
    #[test]
    fn profile_options_read_back() {
        let dir = scratch("options");
        let mut saves = saves_in(&dir.0);
        let options = ProfileOptions { aim_invert: true, look_sensitivity: 0.8, trigger_setup: TriggerSetup::Lefty, thumbstick_setup: ThumbstickSetup::LegacyLeft, vibration: false };
        saves.create(&ProfileSave { options, ..ProfileSave::new("P1") }, &()).unwrap();
        assert_eq!(saves.load::<ProfileSave>("P1", &()).unwrap().unwrap().options, options);
        let text = std::fs::read_to_string(dir.0.join("profiles/P1.toml")).unwrap();
        for line in ["name = \"P1\"", "aim_invert = true", "look_sensitivity = 0.8", "trigger_setup = \"lefty\"", "thumbstick_setup = \"legacy-left\"", "vibration = false"] {
            assert!(text.contains(&format!("\n{line}\n")), "{line}: {text}");
        }
        saves.create(&ProfileSave::new("P2"), &()).unwrap();
        let text = std::fs::read_to_string(dir.0.join("profiles/P2.toml")).unwrap();
        let section: Vec<&str> = text.split("[player-profile]\n").nth(1).unwrap().lines().collect();
        assert_eq!(section, ["name = \"P2\"", "# aim_invert = false", "# look_sensitivity = 0.5", "# trigger_setup = \"default\"", "# thumbstick_setup = \"default\"", "# vibration = true"]);
        std::fs::write(dir.0.join("profiles/P3.toml"), "version = 1\n[player-profile]\nname = \"P3\"\nlook-sensitivity = 7\nTrigger_Setup = sideways\nvibration = off\n").unwrap();
        let p3 = saves.load::<ProfileSave>("P3", &()).unwrap().unwrap();
        assert_eq!(p3.options, ProfileOptions { look_sensitivity: 1.0, vibration: false, ..ProfileOptions::default() });
        assert_eq!(said(&saves, "outside 0.0 to 1.0, kept at 1.0"), 1);
        assert_eq!(said(&saves, "line 5: "), 1);
        assert_eq!(super::super::settings::Settings::default().profile, ProfileOptions::default());
    }

    /// A new save's name is refused in the game's words (the profile's ENTER NAME, #744; the campaign's, #741):
    /// an empty or blank name, a built-in's in any case, a name whose file one of the run's saves has (in any
    /// case, `file_stem`), and one more than the limit; the install file has no name to refuse. The game's words
    /// have their string-table ids; Reloaded's own reasons have none.
    #[test]
    fn names_refused() {
        let taken: Vec<String> = vec!["PLAYER001".into(), "Tex's".into()];
        let none: &[String] = &[];
        assert_eq!(name_refusal(Kind::Profile, "", &taken, none), Some(EMPTY_NAME));
        assert_eq!(name_refusal(Kind::Profile, "   ", &taken, none), Some(EMPTY_NAME));
        assert_eq!(name_refusal(Kind::Profile, "default", &taken, none), Some(RESERVED_NAME));
        assert_eq!(name_refusal(Kind::Campaign, " INVERTED ", &taken, none), Some(RESERVED_NAME));
        assert_eq!(name_refusal(Kind::Profile, "player001", &taken, none), Some(NAME_TAKEN));
        assert_eq!(name_refusal(Kind::Profile, "Tex?s", &taken, none), Some(NAME_TAKEN));
        assert_eq!(name_refusal(Kind::Profile, "PLAYER002", &taken, none), None);
        // the other kind's names are taken too (#774), and don't count to the limit
        let others: Vec<String> = vec!["CAMP001".into()];
        assert_eq!(name_refusal(Kind::Profile, "camp001", &taken, &others), Some(NAME_TAKEN));
        assert_eq!(name_refusal(Kind::Campaign, "Player001", none, &taken), Some(NAME_TAKEN));
        let full: Vec<String> = (0..MAX_PROFILES).map(|k| format!("P{k:03}")).collect();
        assert_eq!(name_refusal(Kind::Profile, "ONE MORE", &full, none), Some(MAX_PROFILES_MADE));
        assert_eq!(name_refusal(Kind::Profile, "ONE MORE", &taken, &full), None);
        assert_eq!(name_refusal(Kind::Install, "", &taken, none), None);
        assert_eq!((words_id(RESERVED_NAME), words_id(EMPTY_NAME), words_id(NAME_TAKEN)), (Some(0x1661_3B37), Some(0x06CD_8112), Some(0x1D9B_D84C)));
        assert_eq!(words_id("the disk is full"), None);
    }

    /// The built-in profiles of the game's files (common/profiles): DEFAULT and INVERTED, built in, their ids
    /// their names' text ids, DEFAULT's options this module's defaults and INVERTED's the same but AIMING
    /// inverted.
    #[test]
    fn the_built_in_profiles() {
        let Some(d) = game_defaults() else { return };
        let [default, inverted] = &d.built_ins;
        assert_eq!((default.name.as_str(), default.id, default.built_in), ("DEFAULT", 0x0A6D_E845, true));
        assert_eq!((inverted.name.as_str(), inverted.id, inverted.built_in), ("INVERTED", 0x15A3_164E, true));
        assert_eq!(default.options, ProfileOptions::default());
        assert_eq!(inverted.options, ProfileOptions { aim_invert: true, ..ProfileOptions::default() });
        assert_eq!(d.built_ins, ProfileSave::built_ins(), "the run's built-ins are the files'");
        let dir = scratch("built_ins");
        let mut saves = saves_in(&dir.0);
        assert!(saves.create(default, &()).is_err() && saves.save(inverted, &()).is_err(), "never made or saved");
        assert!(!dir.0.join("profiles").exists());
    }

    /// A save's name makes its file's name: letters, digits, spaces, `_` and `-` as they are, the rest `_`,
    /// trimmed, at most `MAX_STEM`, `_` after a device's name; none of an empty or blank name.
    #[test]
    fn names_make_file_names() {
        assert_eq!(file_stem("PLAYER001").as_deref(), Some("PLAYER001"));
        assert_eq!(file_stem(" Tex's / best? ").as_deref(), Some("Tex_s _ best_"));
        assert_eq!(file_stem("é").as_deref(), Some("_"));
        assert_eq!(file_stem("???").as_deref(), Some("___"));
        assert_eq!(file_stem("   "), None);
        assert_eq!(file_stem(""), None);
        assert_eq!((file_stem("con").as_deref(), file_stem("COM1").as_deref(), file_stem("COM0").as_deref()), (Some("con_"), Some("COM1_"), Some("COM0")));
        assert_eq!(file_stem(&"x".repeat(100)).map(|s| s.len()), Some(MAX_STEM));
        assert_eq!(profile_id("PLAYER001"), h("player001"));
        assert_eq!(temp_of("C1.toml.4242.tmp"), Some("C1.toml"));
        assert_eq!((temp_of("C1.toml"), temp_of("C1.toml.x.tmp"), temp_of("C1..tmp")), (None, None, None));
    }

    /// A word written by `quote` reads back as itself, whatever it holds; a `'...'` word is as written and one
    /// without quotes is the word; an open quote or an escape TOML hasn't is an error. A comment starts at a
    /// `#` outside a quoted word.
    #[test]
    fn words_and_comments() {
        for word in ["", "plain", "with \"quotes\"", "back\\slash", "tab\tnew\nline\r", "é ü 日本", "\u{1}\u{7f}", "# not a comment"] {
            assert_eq!(text_value(&quote(word)), Ok(word.to_string()), "{word:?}");
        }
        assert_eq!(text_value("'lit\\eral'"), Ok("lit\\eral".into()));
        assert_eq!(text_value("bare"), Ok("bare".into()));
        assert_eq!(text_value("\"\\u00e9\\U0001F600\""), Ok("é😀".into()));
        for bad in ["\"open", "\"bad \\q\"", "\"x\" y", "'open", "\"\\u12\"", "\"\\uD800\""] {
            assert!(text_value(bad).is_err(), "{bad}");
        }
        assert_eq!(strip_comment("a = \"x # y\" # z"), "a = \"x # y\" ");
        assert_eq!(strip_comment("a = \"x \\\" # y\" # z"), "a = \"x \\\" # y\" ");
        assert_eq!(strip_comment("a = 'x \\' # z"), "a = 'x \\' ");
        assert_eq!(strip_comment("# all"), "");
    }

    /// A path is written by its names, `h_xxxxxxxx` for a name not known, and read back in any case, between
    /// `.` or `/`; one with an empty name isn't a path.
    #[test]
    fn paths_by_name() {
        let path = [h("campaign"), h("difficulty-setting")];
        assert_eq!(path_text(&path), "campaign.difficulty-setting");
        assert_eq!(path_text(&[h("unlocked"), h("characters"), 0x048B_8580]), "unlocked.characters.h_048b8580");
        assert_eq!(parse_path("Campaign/Difficulty-Setting"), Some(path.to_vec()));
        assert_eq!(parse_path(" campaign . \"difficulty-setting\" "), Some(path.to_vec()));
        assert_eq!(parse_path("unlocked.characters.H_048B8580"), Some(vec![h("unlocked"), h("characters"), 0x048B_8580]));
        assert_eq!((parse_path("a..b"), parse_path(""), parse_path("a.")), (None, None, None));
    }
}
