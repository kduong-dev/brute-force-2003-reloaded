//! A profile's stats (#745, the saving epic #27; viewer/docs/saves.md § Profile stats, viewer/docs/stats.md
//! § Per level, and the running totals): each made profile's campaign and deathmatch stats, kept in its
//! file and added to after every game, and SELECT PROFILE's panel that shows them. The counts themselves
//! are #214's (play_stats.rs); the RECORDS screens are #216's.
//!
//! **The game's** (todo/27-saving-progress/leads.md §1.2, §2.1, §2.2; the code map's stats and front-end
//! rows). A profile's saved game holds two stats files beside its `profile`: `coop-playerstats` (0x40dd94)
//! and `dm-playerstats` (0x40dd7c), each made from common's default-playerstats.xmb with the profile
//! (0x7dbc0): a `<global>` record of the nine fields (play_stats.rs `Field`) and a `<characters/>` list of a
//! record per character type played, keyed by the type's display name's text id (the writer 0x1a5250).
//!  * **After a game** (S.vt+0x16c, 0x7d6e0, which S.vt+0x178, FUN_0007d310, runs for each player slot's
//!    profile as the world is torn down, FUN_000d6b30): nothing for a slot with no profile, a built-in one
//!    (+0x20) or one named as DEFAULT or INVERTED are (h_0a6de845, h_15a3164e: wcscmp); nothing either when
//!    the profile's saved game doesn't open (XCreateSaveGame, OPEN_EXISTING). Else "Saving..." for a second
//!    (h_07246856, 1.0: S.vt+0x78), the mode's file read into a new stats object (the campaign's mode
//!    0x17506391: coop-playerstats, else dm-playerstats; FUN_0008dea0: nothing more when the read fails),
//!    the slot's stats of the world added to it (FUN_0008dd20: the global record and each character's), and
//!    the file written (FUN_0008de20). The string table's "Profile stats will not be saved for Default or
//!    Inverted profiles." (h_ec01474d) is shown by no code: its id is nowhere in default.xbe, so the
//!    built-ins' refusal is silent.
//!  * **SELECT PROFILE's panel** (menu h_14761942: six static texts whose text is empty, with no animation,
//!    so they show at once; take01). FUN_00105910, as the screen opens (FUN_00105af0) and as its selection
//!    moves (the listbox's change event), reads the selected made profile's two files (S.vt+0x170 0x7d5b0,
//!    S.vt+0x174 0x7d480) and fills: the labels (FUN_001056f0), "Campaign" over the campaign stats'
//!    figures (FUN_001056a0) and "DM/SDM" over the matches' (FUN_00105650), the five values 0x38dc80 has
//!    (5 Time Played, 0 Score, 1 Kills, 2 Deaths, 9 Accuracy: FUN_00105550, each figure as FUN_0008e0d0
//!    writes it); and the records lines (FUN_001051e0): a record's name (FUN_0008e3e0), then "Campaigns:"
//!    and "DM and SDM:" each over the character with the most of it (FUN_0008dfb0) and its figure, or "-".
//!    The record is one of eight in turn (0x38dc94), the next every 10 s while the screen is up
//!    (FUN_001057f0); the screen's opening picks the first from the game's random number (FUN_00105af0).
//!    For a built-in profile and New Profile the six are hidden.
//!
//! **Reloaded's**:
//!  * The two files are two sections of the profile's own file, `[coop-playerstats]` and `[dm-playerstats]`
//!    of `profiles\<name>.toml` (play_saves.rs's store; the product owner's decision 3 of 2026-12-13: text
//!    files holding only what differs from the defaults). The defaults are default-playerstats' zeros, so a
//!    section holds each field of the global record that isn't 0 (`kills = 12`; one at 0 as a comment, `#
//!    deaths = 0`, as settings.toml shows a default), with the file's names (`Field::name`); then each
//!    character played, a comment naming it and its fields that aren't 0, keyed by its text id
//!    (`characters.h_eccb7800.kills = 3`, Tex). A new profile's file is made with both (`NewProfile`, at
//!    ENTER NAME's DONE: play_profiles.rs `ProfileParams::create`).
//!  * **After a game**: play.rs `end_play` (every way out of a map, the world's teardown) gives this world's
//!    record to `after_game` (play_stats.rs `fold`), which adds it to the profile in force's section of the
//!    mode (`add_world`) and says "Saving..." for a second, as 0x7d6e0. Nothing for a built-in profile (no
//!    message, the game's silence), for the test map (`Mode::Test`), and for a test session (`TestMap`:
//!    `--test`, `--edit`, the front end's EDITOR: Reloaded's own rule, a developer's tool the game hasn't);
//!    nothing, and no message, when the profile's file isn't there or the run has no saves folder (a test run
//!    without BF_SAVES_DIR).
//!  * **The panel** (`ProfilePanel`; drawn by play_campaign_menus.rs `profile_panel`): read as the screen
//!    opens or comes back and as the selection moves to another profile (`ProfilePanel::select`), drawn with
//!    the screen (a profile with no file, or a run with no saves folder, shows zeros). The records line steps
//!    in place every 10 s (play_campaign_menus.rs `animate`, `ProfilePanel::step`), its timer running only
//!    while SELECT PROFILE is the screen (paused under its box, ENTER NAME and the screens after it: take01's
//!    9.32 s before New Profile and 0.67 s after the return make its 10.0 s), and kept through a step back to
//!    it; a step forward onto the screen picks the first record again (`ProfilePanel::open`), from a random
//!    number of the panel's own that starts at 0, as both takes' first record is Warmest Clone Bay (index 7:
//!    0x3c6ef35f & 7).
//!
//! Test hooks: BF_STATS_LOG prints each save after a game (or why there is none); BF_PROFILE_LOG prints what
//! the panel reads; BF_SAVE_LOG (play_saves.rs) each read and write. BF_SAVES_DIR (play_saves.rs) is the
//! folder; a test run without it has none, so its games add to nothing. The plugin adds no system.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bf_viewer::bf::character::Game;

use super::fonts::Record as FontRecord;
use super::mission::{Console, S_SAVING};
use super::profiles::{self, Profiles};
use super::saves::{Kind, Line, ProfileSave, Record, SaveFile, Saves, Section, Warnings, COOP_PLAYERSTATS, DM_PLAYERSTATS};
use super::settings::{Env, Value};
use super::stats::{Field, Mode, Record as StatsRecord, Tally};
use super::testmap::TestMap;

/// How long "Saving..." shows after a game: 1 s (0x7d6e0 passes 0x3f800000 to S.vt+0x78's vt+8).
const SAVING_SECS: f32 = 1.0;

/// SELECT PROFILE's panel items (game-options-en.xml, menu h_14761942; each a static text whose text is
/// empty, 12-point, 153 209 251 with a black shadow): the labels (305, 130) 92 x 170 (style h_e294606c, left),
/// the "Campaign" column (378, 130) 88 x 170 and the "DM/SDM" column (466, 130) 71 x 70 (style h_03e2f1ad,
/// right-aligned: its h_fc9aaf63 1; the column runs past its 70, as take01 shows all its rows), the record's
/// name (305, 260) 200 x 20, and the campaigns' and matches' records lines (340, 280) and (340, 320), 190 x 20
/// (style h_132fcba1, left), each two lines (its own word, then its holder and figure).
pub(crate) const I_LABELS: u32 = 0x0F7F_F385;
pub(crate) const I_CAMPAIGN: u32 = 0x00D4_A236;
pub(crate) const I_MATCHES: u32 = 0x1E6A_7837;
pub(crate) const I_RECORD: u32 = 0xE0EF_6390;
pub(crate) const I_RECORD_CAMPAIGN: u32 = 0x15D9_92E0;
pub(crate) const I_RECORD_MATCHES: u32 = 0x1A69_C681;
/// The records items (FUN_001051e0's three), which the 10 s step changes in place.
pub(crate) const RECORD_ITEMS: [u32; 3] = [I_RECORD, I_RECORD_CAMPAIGN, I_RECORD_MATCHES];
/// How many lines each records item is drawn with, so its step can change their texts in place: its own
/// two (a word, then the holder and figure; the name one) and one spare should a language's words wrap.
pub(crate) const RECORD_LINES: usize = 3;

/// The columns' headings: "Campaign" (h_e87677f1, FUN_001056a0) and "DM/SDM" (h_12f686a4, FUN_00105650).
const S_CAMPAIGN: u32 = 0xE876_77F1;
const S_MATCHES: u32 = 0x12F6_86A4;
/// The records lines' words: "Campaigns:" (h_197ec49e) and "DM and SDM:" (h_f7566df7), FUN_001051e0.
const S_CAMPAIGNS: u32 = 0x197E_C49E;
const S_DM_AND_SDM: u32 = 0xF756_6DF7;
/// The time's format (h_18fa119d, "%3.1d:%2.2d" in English): FUN_0008e0d0 takes it from the string table.
const S_TIME_FORMAT: u32 = 0x18FA_119D;
/// The counts' and the ratios' formats (0x40db8c "%7.1d", 0x40db7c "%3.1d%%": default.xbe's own).
const COUNT_FORMAT: &str = "%7.1d";
const RATIO_FORMAT: &str = "%3.1d%%";
/// The most a count shows (0x40dba0: 9,999,999, ">" before it above, 0x40db98) and the most hours of time
/// played (0x40db9c: 998, ">999:00" above), FUN_0008e0d0.
const MAX_COUNT: i32 = 9_999_999;
const MAX_HOURS: i32 = 998;

/// The panel's values (0x38dc80, FUN_00105550's table): 5 Time Played, 0 Score, 1 Kills, 2 Deaths, 9
/// Accuracy, a row each.
const PANEL_VALUES: [usize; 5] = [5, 0, 1, 2, 9];
/// The records in turn (0x38dc94, FUN_001051e0's table, by the index [0x469a00]): 5 Favorite Character, 11
/// Strongest Ironman, 0 Highest Mission Rating, 13 Most Lethal, 2 Most Cloned, 14 Best Meatgrinder, 1 Most
/// Bloodthirsty, 15 Warmest Clone Bay (take01 and take02 show them in this order from index 7).
const RECORD_VALUES: [usize; 8] = [5, 11, 0, 13, 2, 14, 1, 15];
/// How long a record stays on the panel (0x3c0654, which the screen's open FUN_00105af0 sets to 10.0 and
/// FUN_001057f0 compares its timer with; take01's changes at 28.4, 38.4 and 48.4 s, take02's 10.0 to 10.1 s
/// apart).
const RECORD_SECS: f32 = 10.0;

/// A value's label by its number 0-15 (FUN_0008e230): Score:, Kills:, Deaths:, the fired and hits ones,
/// Time Played:, three the string table hasn't (h_fc62c6da, h_e3f388b3, h_e35f7f28), Accuracy:,
/// Professional, Ironman, Hitman, Lethality, Meatgrinder, Clone Bank.
const VALUE_LABELS: [u32; 16] = [0x02EE_681E, 0x02E3_08E2, 0xFE17_4F72, 0x1CAE_9E29, 0x047C_87AF, 0x1565_01B6, 0xFC62_C6DA, 0xE3F3_88B3,
                                 0xE35F_7F28, 0xE6B3_C784, 0xFA3D_03AB, 0xFB13_F0D2, 0x1B32_B68C, 0x1AC8_2018, 0xFC34_E113, 0x0391_A946];
/// A record's name by its value's number 0-15 (FUN_0008e3e0): Highest Mission Rating:, Most Bloodthirsty:,
/// Most Cloned:, Most Shots Fired:, Most Hits:, Favorite Character:, Deathmatch Victor:, Best Squad Leader:,
/// Most Squad Victories:, Most Efficient:, Most Professional:, Strongest Ironman:, Best Hitman:, Most Lethal:,
/// Best Meatgrinder:, Warmest Clone Bay:.
const RECORD_LABELS: [u32; 16] = [0xF63B_8560, 0xF636_E59C, 0x1D5E_C6A4, 0x0A97_C6F0, 0xF089_70F8, 0x035C_596F, 0x1D6D_7927, 0x02FC_374E,
                                  0xF6B2_FE36, 0x15D1_7DD0, 0xEB24_5083, 0xF040_CEBA, 0xF87B_3F5A, 0xF981_A9CE, 0xEA0D_B9CA, 0xF764_5E11];

/// The game's random number's step (DAT_0046cfdc x 0x19660d + 0x3c6ef35f, FUN_00105af0's), the panel's own
/// copy of it (`ProfilePanel::random`) so a capture's records repeat.
const LCG_MUL: u32 = 0x0019_660D;
const LCG_ADD: u32 = 0x3C6E_F35F;

/// A text of the string table (empty if it isn't there).
fn word(strings: &HashMap<u32, String>, id: u32) -> String {
    strings.get(&id).cloned().unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------
// The record in the profile's file.
// ---------------------------------------------------------------------------------------------

/// Whether a save file's key part names `name`: in any case, `-` and `_` alike, as the store finds a key.
fn same(part: &str, name: &str) -> bool {
    let norm = |s: &str| s.trim().trim_matches('"').trim().to_ascii_lowercase().replace('_', "-");
    norm(part) == norm(name)
}

/// The stat a stats section's key names: a field of the global record (`kills`), or of a character's
/// (`characters.h_eccb7800.kills`: its display name's text id, not 0), the key 0 being the global record's.
/// None for any other key (a later build's, kept as it is).
fn stat_key(key: &str) -> Option<(u32, Field)> {
    let field = |name: &str| Field::ALL.into_iter().find(|f| same(name, f.name()));
    let parts: Vec<&str> = key.split('.').collect();
    match parts.as_slice() {
        [name] => field(name).map(|f| (0, f)),
        [list, id, name] if same(list, "characters") => {
            let id = id.trim().trim_matches('"').trim();
            let hex = id.strip_prefix("h_").or_else(|| id.strip_prefix("H_"))?;
            let key = u32::from_str_radix(hex, 16).ok().filter(|&k| k != 0)?;
            field(name).map(|f| (key, f))
        }
        _ => None,
    }
}

/// Field `f` of `r` set from a stats section's value: a whole number for the eight counts (the record's
/// ints), a number for the time played (seconds, its float); or what is wrong with it.
fn read_into(r: &mut StatsRecord, f: Field, text: &str) -> Result<(), String> {
    let text = text.trim().trim_matches('"').trim();
    if f == Field::TimePlayed {
        r.time_played = f32::parse(text)?;
        return Ok(());
    }
    let n = text.parse::<i32>().map_err(|_| "not a whole number".to_string())?;
    match f {
        Field::Score => r.score = n,
        Field::Kills => r.kills = n,
        Field::Deaths => r.deaths = n,
        Field::ShotsFired => r.shots_fired = n,
        Field::ShotsHit => r.shots_hit = n,
        Field::DmMatchesWon => r.dm_matches_won = n,
        Field::SdmRoundsWon => r.sdm_rounds_won = n,
        Field::SdmMatchesWon => r.sdm_matches_won = n,
        Field::TimePlayed => {}
    }
    Ok(())
}

/// Field `f` of `r` as a stats section writes it: a count as the whole number the record holds (its int,
/// not through a float, which would round one past 2^24), the time played as its float (settings.toml's
/// way: `12.0`, `345.25`), so each reads back as itself.
fn value_text(r: &StatsRecord, f: Field) -> String {
    let n = match f {
        Field::TimePlayed => return r.time_played.show(),
        Field::Score => r.score,
        Field::Kills => r.kills,
        Field::Deaths => r.deaths,
        Field::ShotsFired => r.shots_fired,
        Field::ShotsHit => r.shots_hit,
        Field::DmMatchesWon => r.dm_matches_won,
        Field::SdmRoundsWon => r.sdm_rounds_won,
        Field::SdmMatchesWon => r.sdm_matches_won,
    };
    n.to_string()
}

/// Whether field `f` of `r` is default-playerstats' 0.
fn is_zero(r: &StatsRecord, f: Field) -> bool {
    r.get(f) == 0.0
}

/// A stats section read (`[coop-playerstats]` or `[dm-playerstats]`) over default-playerstats' zeros: each
/// `stat = value` line sets its field (a later line of a key over an earlier one, as the store reads a key);
/// a character's entry is made by its first line that reads. What doesn't read is said and keeps its value; a
/// key that is no stat (a later build's) is said and stays in the file (`ProfileStats::write`).
fn read_tally(section: Option<&Section>, warn: &mut Warnings) -> Tally {
    let mut t = Tally::default();
    for line in section.into_iter().flat_map(Section::lines) {
        let Some((key, f)) = stat_key(&line.key) else {
            warn.line(line, "no such stat in this build (a later build's?): its line is kept as it is");
            continue;
        };
        let mut r = if key == 0 { t.total } else { t.characters.iter().find(|(k, _)| *k == key).map_or_else(StatsRecord::default, |(_, r)| *r) };
        match read_into(&mut r, f, &line.value) {
            Ok(()) if key == 0 => t.total = r,
            Ok(()) => *t.entry(key) = r,
            Err(why) => warn.line(line, &format!("{why}; its value stays")),
        }
    }
    t
}

/// A stats section's lines (`ProfileStats::write`): `about` as its comments, the global record's nine fields
/// (one at 0 as a comment, settings.toml's way of showing a default), then each character with a field
/// that isn't 0, in the order the game made them, its name a comment when the run knows it (`names`) and
/// its fields that aren't 0. A character whose fields are all 0 is left out: no reader takes anything from
/// one (FUN_0008dfb0 picks a holder only above 0).
fn tally_lines(tally: &Tally, about: &[&str], names: &HashMap<u32, String>) -> Vec<Line> {
    let mut lines: Vec<Line> = about.iter().map(|a| Line::comment(a)).collect();
    for f in Field::ALL {
        let shown = value_text(&tally.total, f);
        lines.push(if is_zero(&tally.total, f) { Line::comment(&format!("{} = {shown}", f.name())) } else { Line::new(f.name(), shown) });
    }
    for (key, r) in &tally.characters {
        let set: Vec<Field> = Field::ALL.into_iter().filter(|&f| !is_zero(r, f)).collect();
        if set.is_empty() {
            continue;
        }
        if let Some(name) = names.get(key).filter(|n| !n.trim().is_empty()) {
            lines.push(Line::comment(name.trim()));
        }
        for f in set {
            lines.push(Line::new(&format!("characters.h_{key:08x}.{}", f.name()), value_text(r, f)));
        }
    }
    lines
}

/// The comments the two sections start with (a line each): what each is and when it is added to (the end
/// of every map: play.rs `end_play`), and how a character's lines are keyed.
const COOP_ABOUT: &[&str] = &["the campaign's stats (the game's coop-playerstats), added to at the end of each map played: the",
                              "profile's total, then each character's (characters.<its name's text id>.<stat>)"];
const DM_ABOUT: &[&str] = &["the deathmatches' and squad deathmatches' stats (the game's dm-playerstats), added to at the end of",
                            "each match: the profile's total, then each character's"];

/// A tally for the log: the global record's fields that aren't 0 (or "zeros"), and how many characters.
fn brief(t: &Tally) -> String {
    let set: Vec<String> = Field::ALL.into_iter().filter(|&f| !is_zero(&t.total, f)).map(|f| format!("{} {}", f.name(), value_text(&t.total, f))).collect();
    let fields = if set.is_empty() { "zeros".to_string() } else { set.join(", ") };
    format!("{fields} ({} characters)", t.characters.len())
}

/// A made profile's stats (`profiles\<name>.toml`'s `[coop-playerstats]` and `[dm-playerstats]`: the
/// module notes), the game's two stats objects of its saved game. A record of the profile's file
/// (play_saves.rs `Kind::Profile`) that writes only its two sections; saved, never created, so it makes no
/// file (`NewProfile` makes them with the file).
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileStats {
    /// the profile's name (its file's)
    pub name: String,
    /// the profile is built in: the game keeps no stats for one (0x7d6e0, 0x7d5b0, 0x7d480 refuse one), so
    /// neither is saved
    pub built_in: bool,
    /// the campaign's, coop-playerstats
    pub coop: Tally,
    /// the matches', dm-playerstats
    pub dm: Tally,
    /// the characters' names by their keys, for the comment before each one's lines (the run's string
    /// table; empty for one that was read, which writes none)
    names: HashMap<u32, String>,
}

impl ProfileStats {
    /// A made profile's stats as a new profile has them: default-playerstats' zeros (0x7dbc0's copy).
    pub fn new(name: &str) -> ProfileStats {
        ProfileStats { name: name.to_string(), built_in: false, coop: Tally::default(), dm: Tally::default(), names: HashMap::new() }
    }

    /// The tally of a mode (`Mode::Campaign`'s coop-playerstats, `Mode::Match`'s dm-playerstats, as 0x7d6e0
    /// picks by the campaign's mode 0x17506391); None for the test map's.
    fn of_mode(&mut self, mode: Mode) -> Option<&mut Tally> {
        match mode {
            Mode::Campaign => Some(&mut self.coop),
            Mode::Match => Some(&mut self.dm),
            Mode::Test => None,
        }
    }
}

impl Record for ProfileStats {
    const KIND: Kind = Kind::Profile;
    type Defaults = ();

    fn name(&self) -> &str {
        &self.name
    }

    /// A built-in's are never saved (0x7d6e0 returns for one, silently). A made profile of a built-in's name
    /// is the store's refusal, as for every record of a profile's file.
    fn check(&self) -> Result<(), String> {
        if self.built_in {
            return Err(format!("{} is a built-in profile: the game keeps no stats for one (0x7d6e0)", self.name));
        }
        Ok(())
    }

    fn read(name: &str, file: &SaveFile, _: &(), warn: &mut Warnings) -> ProfileStats {
        ProfileStats { coop: read_tally(file.section(COOP_PLAYERSTATS), warn), dm: read_tally(file.section(DM_PLAYERSTATS), warn), ..ProfileStats::new(name) }
    }

    fn write(&self, file: &mut SaveFile, _: &()) {
        let keep = |l: &Line| stat_key(&l.key).is_none();
        file.set_section(COOP_PLAYERSTATS, tally_lines(&self.coop, COOP_ABOUT, &self.names), keep);
        file.set_section(DM_PLAYERSTATS, tally_lines(&self.dm, DM_ABOUT, &self.names), keep);
    }

    fn describe(&self, _: &()) -> String {
        format!("{:?}'s stats: the campaign's {}; the matches' {}", self.name, brief(&self.coop), brief(&self.dm))
    }
}

/// A new profile's whole file (0x7dbc0: its `profile`, and `coop-playerstats` and `dm-playerstats` copied
/// from default-playerstats): `[player-profile]` (play_saves.rs `ProfileSave`) and the two stats sections at
/// zero. What play_profiles.rs `ProfileParams::create` makes the file with, at ENTER NAME's DONE.
pub struct NewProfile {
    /// the profile
    pub profile: ProfileSave,
    /// its stats, zeros
    stats: ProfileStats,
}

impl NewProfile {
    /// `profile`'s new file, its stats at zero.
    pub fn new(profile: ProfileSave) -> NewProfile {
        let stats = ProfileStats::new(&profile.name);
        NewProfile { profile, stats }
    }
}

impl Record for NewProfile {
    const KIND: Kind = Kind::Profile;
    type Defaults = ();

    fn name(&self) -> &str {
        &self.profile.name
    }

    fn check(&self) -> Result<(), String> {
        self.profile.check()
    }

    fn read(name: &str, file: &SaveFile, _: &(), warn: &mut Warnings) -> NewProfile {
        NewProfile { profile: ProfileSave::read(name, file, &(), warn), stats: ProfileStats::read(name, file, &(), warn) }
    }

    fn write(&self, file: &mut SaveFile, _: &()) {
        self.profile.write(file, &());
        self.stats.write(file, &());
    }

    fn describe(&self, _: &()) -> String {
        format!("{}; {}", self.profile.describe(&()), self.stats.describe(&()))
    }
}

// ---------------------------------------------------------------------------------------------
// After a game.
// ---------------------------------------------------------------------------------------------

/// What `add_world` did.
#[derive(Debug)]
pub(crate) enum Saved {
    /// added and written: the profile's stats as its file now holds them
    Written(ProfileStats),
    /// nothing, and no "Saving...": why (a built-in, the test map: the game's own returns)
    NotSaved(String),
    /// nothing, and no "Saving...": the profile's file isn't there, or the run has no saves folder (the
    /// game's saved game that doesn't open)
    NoFile(String),
    /// "Saving..." but nothing added: the file couldn't be read or written (the store's reason; the game's
    /// FUN_0008dea0 that fails)
    Failed(String),
}

/// 0x7d6e0's steps for this world's record `world` in `mode`, for `profile` (the slot's), through the store:
/// nothing for a built-in or the test map; the profile's stats read (`Saves::load_unless_locked`: none if its
/// file isn't there; one that can't be read adds nothing, and a lock doesn't mark it, so the next game may
/// add), the record added to the mode's (`Tally::fold`, FUN_0008dd20), and the two sections written into the
/// file as it is (`Saves::save`: its other sections stay). `strings` (the run's string table) name the
/// characters of both sections in the file's comments.
pub(crate) fn add_world(saves: &mut Saves, profile: &ProfileSave, mode: Mode, world: &Tally, strings: &HashMap<u32, String>) -> Saved {
    if profile.built_in {
        return Saved::NotSaved(format!("{} is a built-in profile, whose stats the game never keeps (0x7d6e0)", profile.name));
    }
    if mode == Mode::Test {
        return Saved::NotSaved("the test map's stats are no profile's".into());
    }
    let mut stats = match saves.load_unless_locked::<ProfileStats>(&profile.name, &()) {
        Ok(Some(stats)) => stats,
        Ok(None) if saves.folder().is_none() => return Saved::NoFile("the run has no saves folder".into()),
        Ok(None) => return Saved::NoFile(format!("{:?}'s file isn't there", profile.name)),
        Err(why) => return Saved::Failed(format!("its file can't be read: {why}")),
    };
    if let Some(tally) = stats.of_mode(mode) {
        tally.fold(world);
    }
    // (the save writes both sections: each character's of either is named)
    stats.names = stats.coop.characters.iter().chain(&stats.dm.characters).filter_map(|(k, _)| strings.get(k).map(|n| (*k, n.clone()))).collect();
    match saves.save(&stats, &()) {
        Ok(()) => Saved::Written(stats),
        Err(why) => Saved::Failed(why),
    }
}

/// What the save after a game reaches (play.rs `end_play`): the store, the profile in force, the status
/// line, and whether this is a test session.
#[derive(SystemParam)]
pub struct AfterGame<'w> {
    saves: Option<ResMut<'w, Saves>>,
    profiles: Option<Res<'w, Profiles>>,
    console: Option<ResMut<'w, Console>>,
    test: Option<Res<'w, TestMap>>,
}

/// A world's end (play.rs `end_play`, after play_stats.rs `fold` has taken its record `world` in `mode`): the
/// record added to the profile in force's saved stats (`add_world`), "Saving..." for a second when its file
/// was there (0x7d6e0). Nothing in a test session (`TestMap`: Reloaded's own rule, the module notes). With
/// `log` (BF_STATS_LOG) it says what was written, or why nothing was.
pub fn after_game(p: &mut AfterGame, mode: Mode, world: &Tally, game: Option<&Game>, log: bool) {
    let (Some(saves), Some(profiles)) = (p.saves.as_deref_mut(), p.profiles.as_deref()) else { return };
    let profile = profiles.current().clone();
    let say = |text: String| {
        if log {
            println!("stats: {text}");
        }
    };
    if p.test.is_some() {
        say(format!("{:?}'s stats not saved: a test session's games are no profile's (Reloaded's own rule)", profile.name));
        return;
    }
    let none = HashMap::new();
    let strings = game.map_or(&none, |g| &g.strings);
    let saving = match add_world(saves, &profile, mode, world, strings) {
        Saved::Written(stats) => {
            say(format!("added to {:?}'s saved stats, {}: the campaign's {}; the matches' {}", profile.name, mode.name(), brief(&stats.coop),
                        brief(&stats.dm)));
            true
        }
        Saved::NotSaved(why) => {
            say(format!("{:?}'s stats not saved: {why}", profile.name));
            false
        }
        Saved::NoFile(why) => {
            say(format!("{:?}'s stats not saved: {why}", profile.name));
            false
        }
        Saved::Failed(why) => {
            eprintln!("stats: {:?}'s stats aren't saved: {why}", profile.name);
            true
        }
    };
    if saving {
        let text = word(strings, S_SAVING);
        if let (Some(console), false) = (p.console.as_deref_mut(), text.is_empty()) {
            console.say(&text, SAVING_SECS);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// SELECT PROFILE's panel.
// ---------------------------------------------------------------------------------------------

/// `format`'s `%d` conversions (with a width and a precision: `%7.1d`, `%2.2d`) filled with `values` in turn,
/// and `%%` as `%`, as the game's swprintf writes them: the digits at least the precision, zeros before them,
/// then spaces before that to the width.
fn printf(format: &str, values: &[i32]) -> String {
    let mut out = String::new();
    let mut values = values.iter();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'%') {
            chars.next();
            out.push('%');
            continue;
        }
        let mut spec = String::new();
        while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit() || **d == '.') {
            spec.push(d);
            chars.next();
        }
        if chars.next() != Some('d') {
            continue;
        }
        let (width, precision) = match spec.split_once('.') {
            Some((w, p)) => (w.parse().unwrap_or(0), p.parse().unwrap_or(1)),
            None => (spec.parse().unwrap_or(0), 1),
        };
        let v = values.next().copied().unwrap_or(0);
        let digits = format!("{:0>precision$}", v.unsigned_abs(), precision = precision);
        let number = if v < 0 { format!("-{digits}") } else { digits };
        out.push_str(&format!("{number:>width$}", width = width));
    }
    out
}

/// A value as FUN_0008e0d0 writes it, by its number `n`: a count (0-4, 6-8) "%7.1d", capped at 9,999,999
/// with ">" before it; the time played (5) as hours and minutes "%3.1d:%2.2d" (the string table's
/// h_18fa119d), the minutes rounded up, ">999:00" past 998 hours; a ratio (9-15) "%3.1d%%", 0 to 100. The
/// value is cut to a whole number first, as the game's conversion does.
pub(crate) fn stat_text(strings: &HashMap<u32, String>, n: usize, v: f32) -> String {
    let whole = v as i32;
    match n {
        5 => {
            let minutes = whole / 60 + i32::from(whole % 60 != 0);
            let (hours, minutes) = (minutes / 60, minutes % 60);
            let format = strings.get(&S_TIME_FORMAT).cloned().unwrap_or_else(|| "%3.1d:%2.2d".into());
            if hours > MAX_HOURS {
                format!(">{}", printf(&format, &[MAX_HOURS + 1, 0]))
            } else {
                printf(&format, &[hours, minutes])
            }
        }
        9..=15 => printf(RATIO_FORMAT, &[whole.clamp(0, 100)]),
        _ if whole > MAX_COUNT => format!(">{}", printf(COUNT_FORMAT, &[MAX_COUNT])),
        _ => printf(COUNT_FORMAT, &[whole]),
    }
}

/// FUN_0008dfb0: the character of `tally` with the most of value `n`, and that value: the first one above the
/// rest, from 0 (so none, key 0, when no character has more than 0).
fn best(tally: &Tally, n: usize) -> (u32, f32) {
    let (mut key, mut most) = (0, 0.0);
    for (k, r) in &tally.characters {
        let v = r.value(n);
        if v > most {
            key = *k;
            most = v;
        }
    }
    (key, most)
}

/// The labels' text (FUN_001056f0): an empty line (the headings' row), then each value's label (0x38dc80's,
/// FUN_0008e230) on a line of its own.
fn labels_text(strings: &HashMap<u32, String>) -> String {
    let mut text = String::from("\n");
    for n in PANEL_VALUES {
        text.push_str(&word(strings, VALUE_LABELS[n]));
        text.push('\n');
    }
    text
}

/// A column's text (FUN_00105550): its heading, then each of 0x38dc80's values of the tally's global record
/// (`stat_text`), each with a space after it (0x40cc18 " \n": the right-aligned figures end a space short of
/// the heading, take01's 461 against 465).
fn column_text(strings: &HashMap<u32, String>, heading: u32, tally: &Tally) -> String {
    let mut text = word(strings, heading);
    text.push('\n');
    for n in PANEL_VALUES {
        text.push_str(&stat_text(strings, n, tally.total.value(n)));
        text.push_str(" \n");
    }
    text
}

/// A records line's text (FUN_001051e0): its word, then on the next line three spaces (0x40cc20 "\n   ")
/// and the holder of record value `n` (`best`) with a tab and its figure, or "   -" (0x40cc2c) with none.
fn record_line(strings: &HashMap<u32, String>, line_word: u32, tally: &Tally, n: usize) -> String {
    let (key, v) = best(tally, n);
    let holder = if key == 0 {
        "   -".to_string()
    } else {
        let name = strings.get(&key).cloned().unwrap_or_else(|| format!("h_{key:08x}"));
        format!("{name}\t{}", stat_text(strings, n, v))
    };
    format!("{}\n   {holder}", word(strings, line_word))
}

/// The records items' texts for the record of index `index` (0x38dc94's): its name, the campaigns' line and
/// the matches' line.
fn records_texts(strings: &HashMap<u32, String>, index: usize, coop: &Tally, dm: &Tally) -> [(u32, String); 3] {
    let n = RECORD_VALUES[index % RECORD_VALUES.len()];
    [(I_RECORD, word(strings, RECORD_LABELS[n])), (I_RECORD_CAMPAIGN, record_line(strings, S_CAMPAIGNS, coop, n)),
     (I_RECORD_MATCHES, record_line(strings, S_DM_AND_SDM, dm, n))]
}

/// A panel item's text as its lines (the static text's, FUN_0010a880: a line at each "\n", each laid out to
/// the item's width by the record's advances: `briefing::lay_out_with`), **keeping the spaces at their ends**:
/// a figure's space after it is what sets it a space in from its right-aligned column's edge. An empty piece
/// is an empty line, so each line keeps its place.
pub(crate) fn item_lines(text: &str, width: f32, record: &FontRecord) -> Vec<String> {
    text.split('\n').flat_map(|piece| {
        let chars: Vec<char> = piece.chars().collect();
        let laid = super::briefing::lay_out_with(&chars, width, &|c| record.advance(c));
        if laid.is_empty() {
            vec![String::new()]
        } else {
            laid.into_iter().map(|l| l.into_iter().collect()).collect()
        }
    }).collect()
}

/// SELECT PROFILE's stats panel (a resource, `plugin`; the module notes): the record shown and its timer, and
/// the selected profile's stats. play_menu.rs `build` reads the selection into it (`select`, through
/// play_campaign_menus.rs `profile_panel_select`), play_campaign_menus.rs draws it and steps its record.
#[derive(Resource, Default)]
pub struct ProfilePanel {
    /// the panel's copy of the game's random number (DAT_0046cfdc), from 0
    random: u32,
    /// the record shown: its index in 0x38dc94 ([0x469a00])
    index: usize,
    /// the time it has been shown while the screen was up ([0x4699f8], s)
    timer: f32,
    /// the selected made profile's stats; None for a built-in or New Profile, whose panel is hidden
    /// (DAT_004699fc 0)
    shown: Option<ProfileStats>,
    /// BF_PROFILE_LOG
    log: bool,
}

impl ProfilePanel {
    /// The screen opens by a step forward (FUN_00105af0): the random number stepped, the first record its low
    /// three bits (`& 7`), its timer from 0, nothing selected yet.
    pub(crate) fn open(&mut self) {
        self.random = self.random.wrapping_mul(LCG_MUL).wrapping_add(LCG_ADD);
        self.index = (self.random & 7) as usize;
        self.timer = 0.0;
        self.shown = None;
    }

    /// The selection is `profile` (FUN_00105910): a made profile's stats read from its file (zeros for a file
    /// that isn't there or doesn't read, or a run with no saves folder; the zeros are only shown, never saved,
    /// so a lock doesn't mark the file: `Saves::load_unless_locked`), only when the selection is another
    /// profile or `again` (the screen opened or came back: its rows may have changed); hidden for a built-in
    /// and for New Profile (None).
    pub(crate) fn select(&mut self, profile: Option<&ProfileSave>, saves: Option<&mut Saves>, again: bool) {
        let Some(profile) = profile.filter(|p| !p.built_in) else {
            if self.shown.take().is_some() && self.log {
                println!("profiles: SELECT PROFILE's panel hidden (a built-in profile or New Profile)");
            }
            return;
        };
        if !again && self.shown.as_ref().is_some_and(|s| s.name == profile.name) {
            return;
        }
        let read = saves.map(|s| s.load_unless_locked::<ProfileStats>(&profile.name, &()));
        let stats = match read {
            Some(Ok(Some(stats))) => stats,
            _ => ProfileStats::new(&profile.name),
        };
        if self.log {
            println!("profiles: SELECT PROFILE's panel shows {}", stats.describe(&()));
        }
        self.shown = Some(stats);
    }

    /// The screen's frame of `dt` s (FUN_001057f0): the timer runs on, and past 10 s the next record (after
    /// the eighth the first) with the timer from 0. Whether it moved.
    pub(crate) fn step(&mut self, dt: f32) -> bool {
        self.timer += dt;
        if self.timer <= RECORD_SECS {
            return false;
        }
        self.index = (self.index + 1) % RECORD_VALUES.len();
        self.timer = 0.0;
        if self.log {
            println!("profiles: SELECT PROFILE's records line: {} (0x38dc94[{}])", RECORD_VALUES[self.index], self.index);
        }
        true
    }

    /// The panel's six items' texts (FUN_00105910's fill), or None when it is hidden.
    pub(crate) fn texts(&self, strings: &HashMap<u32, String>) -> Option<Vec<(u32, String)>> {
        let shown = self.shown.as_ref()?;
        let mut out = vec![(I_LABELS, labels_text(strings)), (I_CAMPAIGN, column_text(strings, S_CAMPAIGN, &shown.coop)),
                           (I_MATCHES, column_text(strings, S_MATCHES, &shown.dm))];
        out.extend(records_texts(strings, self.index, &shown.coop, &shown.dm));
        Some(out)
    }

    /// The records items' texts now (FUN_001051e0's), or None when the panel is hidden.
    pub(crate) fn records(&self, strings: &HashMap<u32, String>) -> Option<[(u32, String); 3]> {
        let shown = self.shown.as_ref()?;
        Some(records_texts(strings, self.index, &shown.coop, &shown.dm))
    }
}

/// Puts the panel in the app (`ProfilePanel`, BF_PROFILE_LOG read). No system: the save after a game runs in
/// play.rs `end_play`, the panel in the front end's own systems.
pub fn plugin(app: &mut App) {
    app.insert_resource(ProfilePanel { log: Env::current().on(profiles::LOG_HOOK), ..default() });
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::saves::{self, BUILT_INS};

    /// A fresh folder for a test's files, under the system's temporary one, that goes when the test ends.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_profile_stats_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A test run's saves in `dir` (BF_SAVES_DIR), or none.
    fn saves_in(dir: Option<&Scratch>) -> Saves {
        let mut vars = vec![("BF_CAPTURE", "c:/caps")];
        let at = dir.map(|d| d.0.to_str().unwrap().to_string());
        if let Some(at) = &at {
            vars.push((saves::DIR_HOOK, at.as_str()));
        }
        Saves::new(&Env::of(&vars, None))
    }

    /// Tex's and Brutus's keys: their display names' text ids (`CharacterType::label`).
    const TEX: u32 = 0xECCB_7800;
    const BRUTUS: u32 = 0xFF49_E30F;

    /// The English words the panel takes.
    fn strings() -> HashMap<u32, String> {
        let mut s: HashMap<u32, String> = [(S_CAMPAIGN, "Campaign"), (S_MATCHES, "DM/SDM"), (S_CAMPAIGNS, "Campaigns:"), (S_DM_AND_SDM, "DM and SDM:"),
                                           (S_TIME_FORMAT, "%3.1d:%2.2d"), (TEX, "Tex"), (BRUTUS, "Brutus")]
            .into_iter().map(|(k, v)| (k, v.to_string())).collect();
        let labels = ["Score:", "Kills:", "Deaths:", "Fired", "Hits", "Time Played:", "", "", "", "Accuracy:", "Professional", "Ironman", "Hitman",
                      "Lethality", "Meatgrinder", "Clone Bank"];
        let records = ["Highest Mission Rating:", "Most Bloodthirsty:", "Most Cloned:", "Most Shots Fired:", "Most Hits:", "Favorite Character:",
                       "Deathmatch Victor:", "Best Squad Leader:", "Most Squad Victories:", "Most Efficient:", "Most Professional:",
                       "Strongest Ironman:", "Best Hitman:", "Most Lethal:", "Best Meatgrinder:", "Warmest Clone Bay:"];
        for n in 0..16 {
            s.insert(VALUE_LABELS[n], labels[n].to_string());
            s.insert(RECORD_LABELS[n], records[n].to_string());
        }
        s
    }

    /// A world's record: Tex's kills and time, a hit, a death of Brutus's, and a kill with no character's key.
    fn world() -> Tally {
        let mut t = Tally::default();
        t.add(Field::Kills, TEX, 2.0);
        t.add(Field::Score, TEX, 2.0);
        t.add(Field::ShotsFired, TEX, 10.0);
        t.add(Field::ShotsHit, TEX, 4.0);
        t.add(Field::TimePlayed, TEX, 61.5);
        t.add(Field::Deaths, BRUTUS, 1.0);
        t.add(Field::TimePlayed, BRUTUS, 3.25);
        t.add(Field::Kills, 0, 1.0);
        t
    }

    /// The lines of a file's `[name]` section (its comments too), to the blank line before the next.
    fn section(text: &str, name: &str) -> Vec<String> {
        let head = format!("[{name}]");
        text.lines().skip_while(|l| *l != head).skip(1).take_while(|l| !l.is_empty()).map(str::to_string).collect()
    }

    /// A made profile's file holds its two stats sections from the start (0x7dbc0), at zero; a world's record
    /// is added to the mode's section after each game and written (0x7d6e0: the campaign's into
    /// coop-playerstats, a match's into dm-playerstats), the global record and each character's, only what
    /// isn't 0 as `key = value`; the profile's own section stays as it was, and so does a key of a later build.
    #[test]
    fn a_worlds_stats_are_added_and_written() {
        let dir = scratch("added");
        let mut saves = saves_in(Some(&dir));
        let file = dir.0.join("profiles").join("PLAYER001.toml");
        saves.create(&NewProfile::new(ProfileSave::new("PLAYER001")), &()).unwrap();
        let made = std::fs::read_to_string(&file).unwrap();
        assert!(made.contains("[player-profile]\nname = \"PLAYER001\""), "{made}");
        for name in [COOP_PLAYERSTATS, DM_PLAYERSTATS] {
            let lines = section(&made, name);
            assert_eq!(lines.len(), 11, "its two comment lines and the nine fields at 0: {lines:?}");
            assert!(lines.iter().all(|l| l.starts_with('#')), "zeros are comments: {lines:?}");
            assert!(lines.contains(&"# time-played = 0.0".to_string()) && lines.contains(&"# kills = 0".to_string()), "{lines:?}");
        }
        assert_eq!(saves.load::<ProfileStats>("PLAYER001", &()).unwrap().unwrap(), ProfileStats::new("PLAYER001"));
        // (a later build's key in the campaign's section: kept)
        let later = std::fs::read_to_string(&file).unwrap().replace("[coop-playerstats]\n", "[coop-playerstats]\nmedals = 3\n");
        std::fs::write(&file, later).unwrap();
        let profile = ProfileSave::new("PLAYER001");
        let s = strings();
        let Saved::Written(after) = add_world(&mut saves, &profile, Mode::Campaign, &world(), &s) else { panic!("written") };
        assert_eq!(after.coop.total.kills, 3);
        assert_eq!(after.dm, Tally::default(), "a campaign's world adds nothing to the matches'");
        let Saved::Written(after) = add_world(&mut saves, &profile, Mode::Campaign, &world(), &s) else { panic!("written") };
        assert_eq!((after.coop.total.kills, after.coop.total.score, after.coop.total.time_played), (6, 4, 129.5));
        let Saved::Written(_) = add_world(&mut saves, &profile, Mode::Match, &world(), &s) else { panic!("written") };
        let read = saves.load::<ProfileStats>("PLAYER001", &()).unwrap().unwrap();
        assert_eq!(read.coop.total.kills, 6);
        assert_eq!(read.coop.characters, vec![(TEX, StatsRecord { kills: 4, score: 4, shots_fired: 20, shots_hit: 8, time_played: 123.0, ..Default::default() }),
                                              (BRUTUS, StatsRecord { deaths: 2, time_played: 6.5, ..Default::default() })]);
        assert_eq!(read.dm.total.kills, 3);
        assert_eq!(read.dm.total.deaths, 1);
        let text = std::fs::read_to_string(&file).unwrap();
        let coop = section(&text, COOP_PLAYERSTATS);
        for want in ["score = 4", "kills = 6", "deaths = 2", "shots-fired = 20", "time-played = 129.5", "# dm-matches-won = 0", "# Tex",
                     "characters.h_eccb7800.kills = 4", "characters.h_eccb7800.time-played = 123.0", "# Brutus", "characters.h_ff49e30f.deaths = 2",
                     "medals = 3"] {
            assert!(coop.iter().any(|l| l == want), "{want:?} in {coop:?}");
        }
        assert!(!coop.iter().any(|l| l.starts_with("characters.h_ff49e30f.kills")), "a character's 0 isn't written: {coop:?}");
        let dm = section(&text, DM_PLAYERSTATS);
        assert!(dm.iter().any(|l| l == "kills = 3") && dm.iter().any(|l| l == "# Tex"), "{dm:?}");
        assert_eq!(saves.load::<ProfileSave>("PLAYER001", &()).unwrap().unwrap(), profile, "the profile's own section as it was");
        // (a save whose strings name nobody writes no names)
        let Saved::Written(_) = add_world(&mut saves, &profile, Mode::Match, &Tally::default(), &HashMap::new()) else { panic!("written") };
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("# Tex") && text.contains("characters.h_eccb7800.kills = 4"), "{text}");
    }

    /// A profile file #744 made, with no stats sections, gets both at its first game (default-playerstats'
    /// zeros under the world's record); and the profile's own save after it (PROFILE OPTIONS' A, the OPTIONS
    /// screen's AIMING: `ProfileSave`'s record) leaves them as they are.
    #[test]
    fn an_older_profile_file_gets_its_stats() {
        let dir = scratch("older");
        let mut saves = saves_in(Some(&dir));
        let file = dir.0.join("profiles").join("OLD.toml");
        saves.create(&ProfileSave::new("OLD"), &()).unwrap();
        let made = std::fs::read_to_string(&file).unwrap();
        assert!(section(&made, COOP_PLAYERSTATS).is_empty() && section(&made, DM_PLAYERSTATS).is_empty(), "#744's file: {made}");
        assert_eq!(saves.load::<ProfileStats>("OLD", &()).unwrap().unwrap(), ProfileStats::new("OLD"), "read as zeros");
        let Saved::Written(after) = add_world(&mut saves, &ProfileSave::new("OLD"), Mode::Match, &world(), &strings()) else { panic!("written") };
        assert_eq!((after.dm.total.kills, after.coop), (3, Tally::default()));
        let mut profile = ProfileSave::new("OLD");
        profile.options.vibration = false;
        saves.save(&profile, &()).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("vibration = false"), "{text}");
        assert_eq!(section(&text, COOP_PLAYERSTATS).len(), 11, "the campaign's at zero: {text}");
        assert!(section(&text, DM_PLAYERSTATS).iter().any(|l| l == "kills = 3"), "{text}");
        assert_eq!(saves.load::<ProfileStats>("OLD", &()).unwrap().unwrap().dm, after.dm);
    }

    /// DEFAULT and INVERTED never have stats written (0x7d6e0 returns for a built-in, silently), and no file is
    /// made for one; a made profile whose file isn't there gets none made (the game's OPEN_EXISTING), and a run
    /// with no saves folder writes nothing; the test map's world is no profile's.
    #[test]
    fn the_built_ins_are_never_written() {
        let dir = scratch("built_ins");
        let mut saves = saves_in(Some(&dir));
        for profile in ProfileSave::built_ins() {
            assert!(matches!(add_world(&mut saves, &profile, Mode::Campaign, &world(), &HashMap::new()), Saved::NotSaved(_)), "{}", profile.name);
            assert!(matches!(add_world(&mut saves, &profile, Mode::Match, &world(), &HashMap::new()), Saved::NotSaved(_)), "{}", profile.name);
            let stats = ProfileStats { built_in: true, ..ProfileStats::new(&profile.name) };
            assert!(saves.save(&stats, &()).is_err(), "the store refuses one too");
        }
        assert!(!dir.0.join("profiles").exists(), "nothing made");
        for name in BUILT_INS {
            assert!(saves.save(&ProfileStats::new(name), &()).is_err(), "a made profile can't have a built-in's name");
        }
        assert!(matches!(add_world(&mut saves, &ProfileSave::new("GHOST"), Mode::Campaign, &world(), &HashMap::new()), Saved::NoFile(_)));
        assert!(!dir.0.join("profiles").join("GHOST.toml").exists());
        saves.create(&NewProfile::new(ProfileSave::new("P1")), &()).unwrap();
        assert!(matches!(add_world(&mut saves, &ProfileSave::new("P1"), Mode::Test, &world(), &HashMap::new()), Saved::NotSaved(_)));
        assert_eq!(saves.load::<ProfileStats>("P1", &()).unwrap().unwrap(), ProfileStats::new("P1"));
        let mut none = saves_in(None);
        assert!(matches!(add_world(&mut none, &ProfileSave::new("P1"), Mode::Campaign, &world(), &HashMap::new()), Saved::NoFile(_)));
    }

    /// What doesn't read in a stats section is said and keeps its value, a later line of a key wins, and the
    /// next save drops a line that didn't read and keeps a key that is no stat.
    #[test]
    fn a_stats_line_that_doesnt_read() {
        let dir = scratch("unread");
        let mut saves = saves_in(Some(&dir));
        saves.create(&NewProfile::new(ProfileSave::new("P2")), &()).unwrap();
        let file = dir.0.join("profiles").join("P2.toml");
        let text = std::fs::read_to_string(&file).unwrap().replace("[dm-playerstats]\n",
            "[dm-playerstats]\nkills = 2\nkills = 5\ndeaths = lots\ncharacters.h_eccb7800.Shots_Fired = 7\ncharacters.h_00000000.kills = 1\nwins = 9\n");
        std::fs::write(&file, text).unwrap();
        let read = saves.load::<ProfileStats>("P2", &()).unwrap().unwrap();
        assert_eq!((read.dm.total.kills, read.dm.total.deaths), (5, 0));
        assert_eq!(read.dm.characters, vec![(TEX, StatsRecord { shots_fired: 7, ..Default::default() })]);
        saves.save(&read, &()).unwrap();
        let dm = section(&std::fs::read_to_string(&file).unwrap(), DM_PLAYERSTATS);
        assert!(dm.contains(&"kills = 5".to_string()) && dm.contains(&"characters.h_eccb7800.shots-fired = 7".to_string()), "{dm:?}");
        assert!(!dm.iter().any(|l| l.contains("lots")), "a line that didn't read goes: {dm:?}");
        assert!(dm.contains(&"wins = 9".to_string()) && dm.contains(&"characters.h_00000000.kills = 1".to_string()), "no stat's keys stay: {dm:?}");
    }

    /// FUN_0008e0d0's figures: counts "%7.1d" capped with ">"; the time as hours and minutes rounded up,
    /// ">999:00" past 998 hours; ratios "%3.1d%%" kept to 0-100; the value cut to a whole number first.
    #[test]
    fn the_figures_as_the_game_writes_them() {
        let s = strings();
        assert_eq!(stat_text(&s, 0, 0.0), "      0");
        assert_eq!(stat_text(&s, 1, 1234.0), "   1234");
        assert_eq!(stat_text(&s, 0, -5.0), "     -5");
        assert_eq!(stat_text(&s, 2, 9_999_999.0), "9999999");
        assert_eq!(stat_text(&s, 2, 12_000_000.0), ">9999999");
        assert_eq!(stat_text(&s, 5, 0.0), "  0:00");
        assert_eq!(stat_text(&s, 5, 45.9), "  0:01", "45 s: a minute, rounded up");
        assert_eq!(stat_text(&s, 5, 60.0), "  0:01");
        assert_eq!(stat_text(&s, 5, 61.0), "  0:02");
        assert_eq!(stat_text(&s, 5, 3600.0), "  1:00");
        assert_eq!(stat_text(&s, 5, (998 * 3600 + 59 * 60) as f32), "998:59");
        assert_eq!(stat_text(&s, 5, (999 * 3600) as f32), ">999:00");
        assert_eq!(stat_text(&s, 9, 0.0), "  0%");
        assert_eq!(stat_text(&s, 9, 66.7), " 66%");
        assert_eq!(stat_text(&s, 11, 150.0), "100%");
        assert_eq!(stat_text(&s, 10, -50.0), "  0%");
        assert_eq!(printf("%2.2d|%%|%3.1d", &[5, 7]), "05|%|  7");
    }

    /// The panel's texts as FUN_00105910's three fills make them: an empty first line and the labels; each
    /// column's heading over its figures, a space after each; the records lines a dash with no holder, else the
    /// holder (the first with the most, above 0) with a tab and its figure.
    #[test]
    fn the_panels_texts() {
        let s = strings();
        assert_eq!(labels_text(&s), "\nTime Played:\nScore:\nKills:\nDeaths:\nAccuracy:\n");
        assert_eq!(column_text(&s, S_CAMPAIGN, &Tally::default()), "Campaign\n  0:00 \n      0 \n      0 \n      0 \n  0% \n");
        let mut panel = ProfilePanel::default();
        panel.open();
        assert_eq!(panel.records(&s), None, "nothing selected: hidden");
        panel.select(Some(&ProfileSave::new("P1")), None, true);
        let texts = panel.records(&s).unwrap();
        assert_eq!(texts.map(|t| t.1), ["Warmest Clone Bay:".to_string(), "Campaigns:\n      -".into(), "DM and SDM:\n      -".into()],
                   "a fresh profile's dashes, the first record (take01 27.7 s, PLAYER001)");
        assert_eq!(panel.texts(&s).unwrap().len(), 6);
        let w = world();
        assert_eq!(best(&w, 1), (TEX, 2.0));
        assert_eq!(best(&w, 2), (BRUTUS, 1.0));
        assert_eq!(best(&w, 15), (BRUTUS, 100.0), "1 death in 3.25 s: capped");
        assert_eq!(best(&Tally::default(), 1), (0, 0.0));
        let mut tie = Tally::default();
        tie.add(Field::Kills, BRUTUS, 3.0);
        tie.add(Field::Kills, TEX, 3.0);
        assert_eq!(best(&tie, 1).0, BRUTUS, "the first of two alike");
        assert_eq!(record_line(&s, S_CAMPAIGNS, &w, 5), "Campaigns:\n   Tex\t  0:02");
        assert_eq!(record_line(&s, S_DM_AND_SDM, &w, 1), "DM and SDM:\n   Tex\t      2");
        // (a built-in, New Profile: hidden)
        panel.select(Some(&ProfileSave::built_ins()[1]), None, false);
        assert!(panel.texts(&s).is_none());
        panel.select(None, None, false);
        assert!(panel.texts(&s).is_none());
    }

    /// The records' order and timer (FUN_00105af0, FUN_001057f0): the first open shows index 7 (Warmest Clone
    /// Bay, as both takes open), the next after more than 10 s the first of the table (wrapping), the timer
    /// from 0 again; a second open steps the random number again.
    #[test]
    fn the_records_turn_every_ten_seconds() {
        let mut panel = ProfilePanel::default();
        panel.open();
        assert_eq!((panel.index, RECORD_VALUES[panel.index]), (7, 15));
        assert!(!panel.step(9.9));
        assert!(!panel.step(0.1), "10 s: not past it");
        assert!(panel.step(0.01));
        assert_eq!((panel.index, panel.timer), (0, 0.0));
        assert_eq!(RECORD_VALUES[panel.index], 5, "then Favorite Character");
        let mut frames = 1;
        while !panel.step(1.0 / 15.0) {
            frames += 1;
        }
        // (a capture's frames of 1/15 s: the 150th or the 151st, as the sum of the f32 steps rounds)
        assert!((150..=151).contains(&frames), "{frames}");
        assert_eq!(RECORD_VALUES[panel.index], 11, "then Strongest Ironman");
        panel.open();
        assert_eq!(panel.index, (0x3C6E_F35Fu32.wrapping_mul(LCG_MUL).wrapping_add(LCG_ADD) & 7) as usize);
    }

    /// An item's lines keep their ends' spaces (a figure's space after it) and their empty lines.
    #[test]
    fn an_items_lines_keep_their_spaces() {
        let lines = item_lines("Campaign\n      0 \n\n", 88.0, &super::super::fonts::BODY12);
        assert_eq!(lines, ["Campaign", "      0 ", "", ""]);
        assert_eq!(item_lines("Campaigns:\n      -", 190.0, &super::super::fonts::BODY12), ["Campaigns:", "      -"]);
    }
}
