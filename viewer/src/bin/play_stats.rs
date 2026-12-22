//! The player's stats (#214; viewer/docs/stats.md): kills, deaths, shots fired, shots that hit,
//! score and time played, counted as default.xbe counts them (todo/214-stats-counting leads; the
//! code map's viewer/docs/code-map/stats.md). The match score board (#808) shows score, kills and deaths during play. Other readers are
//! SELECT PROFILE's panel (#745), RECORDS (#216) and the deathmatch's results (#217).
//!
//! **The record.** The game keeps one stats object per player slot (slot+0x2c, made with the slot by
//! FUN_0008b010; the object FUN_0008dc50): a record of nine fields (`Field`: score, kills, deaths,
//! shots-fired, shots-hit, time-played and the three match counters; `Record`) for the slot in all,
//! and the same record per character type the slot played, keyed by the type's display name
//! (type+0x120, `CharacterType::label`; an object type's for a turret's bolt). FUN_0008df50 adds to a
//! field, of the global record and of the key's entry (FUN_0008e590 makes the entry when it's
//! missing); a key of 0 adds to the global record alone, as each writer tests it (`Tally::add`).
//! Reloaded has one player, so one slot: `Stats::slot`.
//!
//! **Who counts.** Only what a player slot does: the slot that controls a character (the player
//! manager's vt+0xc, 0x8cf60), or the slot the damage record carries (+0x1c, the shooter's at the
//! shot, the throw or the swing, which FUN_0022c4d0 copies from the hit source's +0x38). An AI
//! character has no slot, so none of its shots, hits or kills count, and an AI character's death is
//! nobody's. The record's slot is `damage::Hit::slot` (and so `chatter::Cause::slot`), set where each
//! hit is made from whether the player made it.
//!
//! **Where each field is counted** (leads §2):
//!  - **shots-fired**: FUN_0022f690, called for each round by the fire loop FUN_0022f2a0 at 0x22f461,
//!    +1 when a slot controls the holder (0x22f707). A burst with no delay runs the per-round block
//!    once (0x22f3da), so a Bower shell is one. Reloaded: `step_player`'s rounds (play.rs), which
//!    count by the same rule (play_shots.rs `FireState::run`), for the controlled character (`fired`).
//!    A grenade's throw, the Power Blade, a skill and a turret fire no round of this loop.
//!  - **shots-hit**, three places and nothing else (no blast's share, melee, skill or damage area):
//!    an instant ray's trace (FUN_00230860, 0x230c2b-0x230caf): each character it meets for the first
//!    time, alive, not the shooter, the shooter in a slot, with no friend test; a bolt's strike
//!    (FUN_00225440, 0x225965-0x2259d2): a living character that isn't a friend of the bolt's slot's
//!    team (0x3d2c0: the same team, not hostile to itself), the bolt carrying a slot (+0x6c, set at its
//!    launch); a mesh projectile's contact (0x227b90, 0x227c12-0x227c69): a body of a living character
//!    other than the shooter, the shooter controlled by a slot at the contact (`hit`).
//!  - **kills, score, deaths**: FUN_00125f40, from the CBT_DEAD handler FUN_00115f90 at 0x116028, with
//!    the victim and the killing record (`died`, `death_counts`).
//!  - **time-played**: FUN_0011caa0 at 0x11cbb9-0x11cc23, the character's update: += the frame's time
//!    while a slot controls the character; not on a turret (the slot's +0x10 is 0 then), not while
//!    the world is paused (`pass`).
//!  - the three match counters (fields 6-8): the player's, added as a match ends (#217,
//!    play_results.rs; squad deathmatch's rounds as each is credited, play_match.rs `rounds`).
//!
//! The counts reach `Stats` through a queue (`EVENTS`): each is noted where the game counts it,
//! with who did it, and `pass` (from play_flags.rs `deaths`, every frame after the characters'
//! update, on every map) takes them, finds the keys, applies FUN_00125f40's rules and adds the
//! time.
//!
//! **Per world.** A slot lives for one world (a level load: a zone, a match, a restart). The world's
//! teardown (FUN_000d6b30 at 0xd6c2a -> the player manager's vt+4, vt+0x3c, vt+0x38 0x8cdf0) folds
//! each slot's stats into its profile's running totals (S.vt+0x16c, 0x7d6e0): `coop-playerstats` in
//! the campaign's mode (0x17506391), `dm-playerstats` in a match, unless the profile is DEFAULT,
//! INVERTED, a built-in one or none; then the slot goes with its stats. Reloaded: zero at each
//! level's start (`begin`, from play_flags.rs `begin_level`), folded at its end (`fold`, from play.rs
//! `end_play`, every way out of a map) into `Stats::campaign` or `Stats::matches`, which stay in
//! memory for the log, and added to the made profile's saved stats in its file (#745,
//! play_profile_stats.rs `after_game`, from the same `end_play`).
//!
//! **Reloaded's own.** The hummer (the game has none; the product owner's call): a run-over and a ram
//! are the driver's, and the player's (his slot on the record) while the driver is the character he
//! controls; an AI left at the wheel after a hand-over to a rider (#561) runs over for nobody
//! (play_vehicle_impacts.rs `players_drive`). The time at the wheel is time played. The test map (no
//! level: `Mode::Test`) is counted and logged but folded into neither total.
//!
//! **Where Reloaded loses the attacker.** A breakable broken by a grenade with no thrower Reloaded
//! names (an AI's, `OTHER`: `scenery::ObjectBlast::by` is None) or by a turret's bolt or ray
//! (`scenery::ObjectHit::by` None: the turret is no character) keeps no killer, so the record of its
//! blast has no attacker. A player such a chain kills with no slot on the record (an AI's grenade, an
//! AI's turret) counts as a death with no attacker, score -1 (0x12614b) and deaths +1, where the
//! game's object keeps the killing record's attacker (FUN_00156e50's +0xd8: the thrower, the turret
//! object) and counts deaths +1 alone. A chain of the player's own turret keeps his slot
//! (`Breakable::killer_slot`): its kills are his, under no character's key, and his death in it is
//! his own (score -1, deaths +1), as the game counts it.
//!
//! Test hook: BF_STATS_LOG=1 prints each count as it's made (the field, +1 or -1, the record's new
//! total and the character's, who did it to whom, the game's site), each death that counts nothing
//! (an AI's kill of an AI), and the record (in all and per character, with the derived values 9-15)
//! and the running total at the level's end; a capture's run (BF_CAPTURE) prints the record as it
//! ends too, unfolded.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use bf_viewer::bf::character::Game;

use super::*;

/// The stats' resource (the counts are made in the existing systems: no system of its own, so the
/// schedule's order stays as it was).
pub fn plugin(app: &mut App) {
    app.init_resource::<Stats>();
}

/// A stats record's nine fields (FUN_0008e950's 0-8, the record's +0x00..+0x20 in steps of 4). Their
/// names are `common/default-playerstats.xmb`'s attributes (the hashes in `Field::hash`; five of them
/// recovered by hashing, leads §1.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Score,
    Kills,
    Deaths,
    ShotsFired,
    ShotsHit,
    TimePlayed,
    DmMatchesWon,
    SdmRoundsWon,
    SdmMatchesWon,
}

impl Field {
    /// The nine, in the record's order (FUN_0008dd20 adds 0-8 in turn); a profile's saved stats are
    /// written in it (#745, play_profile_stats.rs).
    pub(crate) const ALL: [Field; 9] = [Field::Score, Field::Kills, Field::Deaths, Field::ShotsFired, Field::ShotsHit, Field::TimePlayed,
                                        Field::DmMatchesWon, Field::SdmRoundsWon, Field::SdmMatchesWon];

    /// Its attribute's name in default-playerstats (the record type h_eca0047d in bfns.txt): the log's,
    /// and a profile file's key for it (#745).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Field::Score => "score",
            Field::Kills => "kills",
            Field::Deaths => "deaths",
            Field::ShotsFired => "shots-fired",
            Field::ShotsHit => "shots-hit",
            Field::TimePlayed => "time-played",
            Field::DmMatchesWon => "dm-matches-won",
            Field::SdmRoundsWon => "sdm-rounds-won",
            Field::SdmMatchesWon => "sdm-matches-won",
        }
    }

    /// Its attribute's hash, as the parser 0x18d900 and the writer 0x1a5250 name it (leads §1.2: score
    /// h_ea106ff9, kills h_ea1d0f05, deaths h_fa91c6ae, shots-fired h_0ea1a88a, shots-hit h_e5bfaea3,
    /// time-played h_ee09718f, dm-matches-won h_ed39df21, sdm-rounds-won h_ffc45e7f, sdm-matches-won
    /// h_ffe4b8be): a test checks the names against them, so the save (#745) writes by name.
    #[cfg(test)]
    fn hash(self) -> u32 {
        match self {
            Field::Score => 0xEA10_6FF9,
            Field::Kills => 0xEA1D_0F05,
            Field::Deaths => 0xFA91_C6AE,
            Field::ShotsFired => 0x0EA1_A88A,
            Field::ShotsHit => 0xE5BF_AEA3,
            Field::TimePlayed => 0xEE09_718F,
            Field::DmMatchesWon => 0xED39_DF21,
            Field::SdmRoundsWon => 0xFFC4_5E7F,
            Field::SdmMatchesWon => 0xFFE4_B8BE,
        }
    }
}

/// The names of the derived values 9-15 for the log: the text of FUN_0008e230's labels for them
/// (h_e6b3c784 "Accuracy:", h_fa3d03ab "Professional", h_fb13f0d2 "Ironman", h_1b32b68c "Hitman",
/// h_1ac82018 "Lethality", h_fc34e113 "Meatgrinder", h_0391a946 "Clone Bank": string-table-en).
const DERIVED: [&str; 7] = ["accuracy", "professional", "ironman", "hitman", "lethality", "meatgrinder", "clone bank"];

/// One stats record (0x24 bytes, FUN_0008e950): eight ints and the time played, a float in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub score: i32,
    pub kills: i32,
    pub deaths: i32,
    pub shots_fired: i32,
    pub shots_hit: i32,
    pub time_played: f32,
    pub dm_matches_won: i32,
    pub sdm_rounds_won: i32,
    pub sdm_matches_won: i32,
}

impl Record {
    /// Field `f`'s value (FUN_0008e620's cases 0-8: an int's as a float, the time as it is).
    pub fn get(&self, f: Field) -> f32 {
        match f {
            Field::Score => self.score as f32,
            Field::Kills => self.kills as f32,
            Field::Deaths => self.deaths as f32,
            Field::ShotsFired => self.shots_fired as f32,
            Field::ShotsHit => self.shots_hit as f32,
            Field::TimePlayed => self.time_played,
            Field::DmMatchesWon => self.dm_matches_won as f32,
            Field::SdmRoundsWon => self.sdm_rounds_won as f32,
            Field::SdmMatchesWon => self.sdm_matches_won as f32,
        }
    }

    /// Adds `amount` to field `f` as FUN_0008df50 does: the value read as a float (FUN_0008e620), the
    /// amount added and written back through FUN_0008e950, whose ints are cvttss2si's (truncated
    /// toward 0, as `as i32` is).
    pub fn add(&mut self, f: Field, amount: f32) {
        let v = self.get(f) + amount;
        let int = v as i32;
        match f {
            Field::Score => self.score = int,
            Field::Kills => self.kills = int,
            Field::Deaths => self.deaths = int,
            Field::ShotsFired => self.shots_fired = int,
            Field::ShotsHit => self.shots_hit = int,
            Field::TimePlayed => self.time_played = v,
            Field::DmMatchesWon => self.dm_matches_won = int,
            Field::SdmRoundsWon => self.sdm_rounds_won = int,
            Field::SdmMatchesWon => self.sdm_matches_won = int,
        }
    }

    /// Value `n` of FUN_0008e620: fields 0-8 (`get`) and the derived 9-15, each ratio x with
    /// min(x, 1) x 100 (0x3a4fec), 0 when its divisor is 0: 9 hits / fired; 10 kills / score (the
    /// game's division, checked in the asm, which a negative score makes negative); 11 kills / (kills
    /// + deaths); 12 20 x kills / fired (0x3a4fa8); 13 10 x kills / hits (0x3a4fdc); 14 kills / (time
    /// x 0.033333, 0x3a5190: a kill per 30 s is 100); 15 deaths / (time x 0.01, 0x3a4f98: a death per
    /// 100 s is 100). 0 for any other `n`.
    pub fn value(&self, n: usize) -> f32 {
        let ratio = |top: f32, bottom: f32| {
            let x = if bottom == 0.0 { 0.0 } else { top / bottom };
            (if x <= 1.0 { x } else { 1.0 }) * 100.0
        };
        let (kills, deaths) = (self.kills as f32, self.deaths as f32);
        match n {
            0..=8 => self.get(Field::ALL[n]),
            9 => ratio(self.shots_hit as f32, self.shots_fired as f32),
            10 => ratio(kills, self.score as f32),
            11 => ratio(kills, (self.deaths + self.kills) as f32),
            12 => ratio(kills * 20.0, self.shots_fired as f32),
            13 => ratio(kills * 10.0, self.shots_hit as f32),
            14 => ratio(kills, self.time_played * 0.033333),
            15 => ratio(deaths, self.time_played * 0.01),
            _ => 0.0,
        }
    }

    /// FUN_0008dd20's sum for one record: `other`'s fields 0-8 added to this one's.
    fn fold(&mut self, other: &Record) {
        for f in Field::ALL {
            self.add(f, other.get(f));
        }
    }

    /// The record for the log: its nine fields by name, then the derived values 9-15.
    pub(crate) fn describe(&self) -> String {
        let fields: Vec<String> = Field::ALL.iter().map(|&f| match f {
            Field::TimePlayed => format!("{} {:.2} s", f.name(), self.time_played),
            _ => format!("{} {}", f.name(), self.get(f) as i32),
        }).collect();
        // (+ 0.0 prints a zero over a negative score, -0.0, as 0.0)
        let derived: Vec<String> = DERIVED.iter().enumerate().map(|(i, n)| format!("{n} {:.1}", self.value(9 + i) + 0.0)).collect();
        format!("{}; {}", fields.join(", "), derived.join(", "))
    }
}

/// A stats object (FUN_0008dc50, 0x38 bytes): the global record (+4) and the per-character entries
/// (+0x2c..+0x34: 0x28 bytes each, the key at +0, its record at +4), in the order they were made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tally {
    /// the global record (+4): every count, whatever its key
    pub total: Record,
    /// the per-character entries: each key (a type's display name, `label`) and its record
    pub characters: Vec<(u32, Record)>,
}

impl Tally {
    /// FUN_0008df50: `amount` added to field `f` of the global record and, for a key that isn't 0,
    /// of that key's entry (`entry`). The inline writers (0x126154, 0x126193, 0x230c2b, 0x11cbf2) do
    /// the same, each testing its key for 0 before FUN_0008e590 (0x11cc0f's `test edi, edi`).
    pub fn add(&mut self, f: Field, key: u32, amount: f32) {
        self.total.add(f, amount);
        if key != 0 {
            self.entry(key).add(f, amount);
        }
    }

    /// FUN_0008e590: `key`'s entry, made (zeroed, at the end) when it's missing. A profile's saved stats
    /// are read into their entries so (#745).
    pub(crate) fn entry(&mut self, key: u32) -> &mut Record {
        let i = match self.characters.iter().position(|(k, _)| *k == key) {
            Some(i) => i,
            None => {
                self.characters.push((key, Record::default()));
                self.characters.len() - 1
            }
        };
        &mut self.characters[i].1
    }

    /// `key`'s entry's value of field `f`, 0 without one.
    fn of(&self, key: u32, f: Field) -> f32 {
        self.characters.iter().find(|(k, _)| *k == key).map_or(0.0, |(_, r)| r.get(f))
    }

    /// FUN_0008dd20: `other` added into this one, fields 0-8, the global record and each key's entry: a
    /// world's into the running total (`fold`), and into a profile's saved stats (#745, 0x7d6e0).
    pub(crate) fn fold(&mut self, other: &Tally) {
        self.total.fold(&other.total);
        for (key, r) in &other.characters {
            self.entry(*key).fold(r);
        }
    }

    /// FUN_0008df10: all of it cleared.
    fn clear(&mut self) {
        *self = Tally::default();
    }
}

/// Which running total a world's record is folded into (`fold`): S.vt+0x16c picks coop-playerstats
/// in the campaign's mode (0x17506391) and dm-playerstats in the deathmatch's (0x120785ef) and squad
/// deathmatch's (0xefb18d28). The test map is Reloaded's own: no profile's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// a mission, the tutorial, a test session on a campaign level: coop-playerstats
    #[default]
    Campaign,
    /// a deathmatch or squad deathmatch map (`damage::multiplayer_map`): dm-playerstats
    Match,
    /// the test map (no level): counted, folded into neither
    Test,
}

impl Mode {
    /// The mode at a level's start: a multiplayer map's a match, no level the test map's, else the
    /// campaign's (the session plays every other level as a mission, FUN_00131a10's test).
    pub fn of(game: &Game, level: &str, has_level: bool) -> Mode {
        if !has_level {
            Mode::Test
        } else if damage::multiplayer_map(game, level) {
            Mode::Match
        } else {
            Mode::Campaign
        }
    }

    /// Its name for the log: the profile file it goes to (the profile's save says it too, #745).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Mode::Campaign => "the campaign's (coop-playerstats)",
            Mode::Match => "the matches' (dm-playerstats)",
            Mode::Test => "the test map's (no profile's)",
        }
    }
}

/// The player's stats: this world's record and the running totals of the worlds before it.
#[derive(Resource, Default)]
pub struct Stats {
    /// the player slot's stats object (slot+0x2c): this world's, zero at its start (`begin`)
    pub slot: Tally,
    /// the running total the campaign's worlds of this run are folded into (`fold`): what the
    /// profile's coop-playerstats gained this run (each world's record is added to the file at its
    /// end, #745)
    pub campaign: Tally,
    /// the matches' running total this run: what the profile's dm-playerstats gained
    pub matches: Tally,
    /// which of the two this world folds into
    mode: Mode,
    /// the level, for the log
    level: String,
    /// BF_STATS_LOG
    log: bool,
}

/// A count waiting for `pass`, noted where the game makes it (`fired`, `hit`, `died`), with the
/// player's clock then (the controlled character's `Player::sim_time`) for the log.
#[derive(Clone, Copy, Debug)]
enum Event {
    /// a round the player's character `by` fired (FUN_0022f690)
    Fired { by: Who, t: f32 },
    /// a character `victim` struck by `by` at the game's `site`
    Hit { by: Shooter, victim: Who, site: &'static str, t: f32 },
    /// a character died: who, its type (`Player::kind`) and team then, whether the player's slot
    /// controlled it (0x8cf60 on the victim), and its killing record (`Cause`). Its time is the
    /// player's clock at the pass (a character's own clock starts at its spawn), the death's frame
    /// for a death in the characters' update, the next for one dealt later in the frame
    Died { victim: Who, kind: u32, team: u8, slot: bool, cause: chatter::Cause },
}

/// Who struck a character for a hit's count (FUN_0008df50's key: the shooter's type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shooter {
    /// a character (an instant ray's holder, a bolt's +0x48, a projectile's +0x1b4)
    Character(Who),
    /// the turret the player runs: its bolt's shooter (+0x48) is the turret object (FUN_0022bac0,
    /// 0x22bb84-0x22bb96), so the key is its type's display name (`TURRET`)
    Turret,
}

/// The counts noted this frame, for `pass`. A queue, so the counting sites (plain functions deep in
/// the damage paths) need no new system parameters, and the schedule keeps its order.
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());

/// The display name (`ObjectType::display`) of the turret the player last fired a bolt from
/// (`turret_shot`): the key of a hit or kill by a turret's bolt (`Shooter::Turret`). Only a player's
/// turret has a slot, and he runs one at a time; 0 for none.
static TURRET: AtomicU32 = AtomicU32::new(0);

/// `e` queued for `pass`.
fn note(e: Event) {
    EVENTS.lock().unwrap_or_else(|p| p.into_inner()).push(e);
}

/// The queued counts, taken.
fn take_events() -> Vec<Event> {
    std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|p| p.into_inner()))
}

/// A round fired by `u` (FUN_0022f690 at 0x22f707): noted when the player's slot controls `u`
/// (`Player::controlled`, not the map editor's stand-in). From play.rs `step_player`'s rounds.
pub fn fired(u: &Player) {
    if u.controlled && !u.stand_in {
        note(Event::Fired { by: u.who(), t: u.sim_time });
    }
}

/// A character `victim` struck by `by` (shots-hit), at `site` (the game's function and lines), at
/// time `t`. The caller has made the game's tests for its kind of hit (the module notes).
pub fn hit(by: Shooter, victim: Who, site: &'static str, t: f32) {
    note(Event::Hit { by, victim, site, t });
}

/// Whether a bolt of the player's slot's team `team` counts a hit on a living character of team
/// `victim` (FUN_00225440 at 0x225990: not a friend of the slot's squad's team, the struck sensor's
/// vt+0xc4, 0x3d2c0: the same team and that team not hostile to itself).
pub fn bolt_counts(team: u8, victim: u8) -> bool {
    !(team == victim && !damage::hostile(team, team))
}

/// The player's turret firing a bolt (play_turret_gun.rs `fire_frames`): its type's display name
/// keeps the hits and kills of its bolts (`TURRET`).
pub fn turret_shot(game: &Game, kind: u32) {
    TURRET.store(game.object_types.get(&kind).map_or(0, |t| t.display), Ordering::Relaxed);
}

/// `u` died of `cause` (play.rs `take_hit`, the death's only path): noted for FUN_00125f40. The
/// victim's slot: the player's when it's the controlled character and he isn't running a turret (the
/// slot's +0x10 is 0 then: his body is no slot's, leads §2.5).
pub fn died(u: &Player, cause: chatter::Cause) {
    let slot = u.controlled && !u.stand_in && !turret_control::connected();
    note(Event::Died { victim: u.who(), kind: u.kind, team: u.team, slot, cause });
}

/// One death as FUN_00125f40 (0x125f40-0x12631c) reads it, for one slot's record (the player's,
/// `Stats::count`) or a deathmatch's slots (play_slots.rs `Slots::credit`, #853: each bot a slot of
/// Reloaded's own).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Death {
    /// the killing record carries a slot (+0x1c: the player's, `Cause::slot`; in a deathmatch of
    /// slots the attacking character's)
    pub slot: bool,
    /// a slot controls the victim (0x8cf60 on it: the player's, or in a deathmatch of slots any one)
    pub victim_slot: bool,
    /// that slot is the record's (0x125f82-0x125f9a compares the two: both the player's for his own
    /// record, `Stats::count`)
    pub own_slot: bool,
    /// the record names an attacker object (+0x14): a character, a turret, a thrower Reloaded
    /// doesn't name (`Who::Squad(OTHER)`, an AI's grenade); not a fall, a liquid, a damage area or
    /// trigger with no owner, a turret's ray
    pub attacker: bool,
    /// the victim is the attacking character (the record's character attacker)
    pub by_self: bool,
    /// A and V, the attacker slot's squad's team (slot+0x28, its +0xc) and the victim's (+0x1b4
    /// vt+0x9c), are one team
    pub same_team: bool,
    /// the team table 0x3ffd80 (`damage::hostile`): A hostile to V
    pub hostile: bool,
    /// the same table: A hostile to itself (its diagonal, set for team 7 alone)
    pub self_hostile: bool,
    /// the victim's own Self-Destruct killed him in a deathmatch and no hostile mutant's met it
    /// (#884, Reloaded's own, play_molotov_mutant.rs `OwnBurst::Own`: the game's Molotov Mutant is
    /// AI-only and never plays one): no point off for it
    pub own_burst: bool,
}

/// Whose entry a death's count goes to: the record's attacker object's type (type+0x120, 0 when the
/// record has none) or the victim's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// the attacker object's type (the attacker's part, 0x126056-0x1261ed)
    Attacker,
    /// the victim's type (the victim's part, 0x12611a-0x126217)
    Victim,
}

/// FUN_00125f40's counts for death `d`, each a field, +1 or -1, whose key, and the site. Self is the
/// victim's slot being the record's, or the victim the attacking character. The attacker's part, when
/// the record has a slot (0x126056), to that slot: not self, and the teams not one or that team
/// hostile to itself (Reloaded's teams are never -1) -> kills +1 (0x1260c8), and score +1 when A is
/// hostile to V (0x12610f); else score -1 (0x126193-0x1261ed). The victim's part, when a slot controls
/// the victim (0x12611a), to that slot: score -1 when the record has neither an attacker nor a slot
/// (0x12614b), then deaths +1 (0x126154-0x126217). todo/dm-bots' takes bear each case out on the
/// deathmatch's two slots: a kill +1 score and +1 kill (D2a, D4), the player's own rocket -1 and +1
/// death (D3), a fall -1 and +1 death (D3), a teammate -1 with the kills as they were (D5).
///
/// Reloaded's one exception (#884, the product owner's of 2026-12-20): a death by the victim's own
/// Self-Destruct in a deathmatch (`Death::own_burst`) takes no point off him, by either of the two
/// -1s above (his own hand when his cloud did it, no attacker when its 500 FLAME did); the death
/// still counts.
pub fn death_counts(d: Death) -> Vec<(Field, i32, Whose, &'static str)> {
    let mut out = vec![];
    if d.slot {
        let own = d.own_slot || d.by_self;
        if !own && (!d.same_team || d.self_hostile) {
            out.push((Field::Kills, 1, Whose::Attacker, "FUN_00125f40 kill, 0x1260c8"));
            if d.hostile {
                out.push((Field::Score, 1, Whose::Attacker, "FUN_00125f40 a hostile's kill, 0x12610f"));
            }
        } else if !(own && d.own_burst) {
            out.push((Field::Score, -1, Whose::Attacker, "FUN_00125f40 one's own side or self, 0x126193"));
        }
    }
    if d.victim_slot {
        if !d.attacker && !d.slot && !d.own_burst {
            out.push((Field::Score, -1, Whose::Victim, "FUN_00125f40 a death with no attacker, 0x12614b"));
        }
        out.push((Field::Deaths, 1, Whose::Victim, "FUN_00125f40 death, 0x126154"));
    }
    out
}

/// The character type of the character `who` (`Player::kind`): the one in play, else what its
/// identity says (a test map NPC's type; a squad member's slot's, `testsquad::slot_kind`, or the
/// squad's own, `squad_type`).
fn kind_of(who: Who, player: &Player, squad: &Squad) -> u32 {
    std::iter::once(player).chain(squad.0.iter()).find(|u| u.who() == who).map(|u| u.kind).unwrap_or_else(|| match who {
        Who::Npc(_, kind) => kind,
        Who::Squad(c) => testsquad::slot_kind(c).unwrap_or_else(|| squad_type(c)),
    })
}

/// The killer as the log names it, from the killing record (`Cause`): its character (`name`); else
/// the player's turret when the record carries his slot (his turret's bolt, whose attacker is the
/// turret object, its ray, whose attacker is null, or an object it broke, which keeps the slot and no
/// character); else another turret (an attacker object with no slot: an AI's); else nothing (a fall,
/// a liquid, a trigger, an object broken by no one Reloaded names). The log's wording only: the counts
/// are `death_counts`'.
fn killer_name(cause: &chatter::Cause, name: impl Fn(Who) -> String) -> String {
    match cause.by {
        Some(w) => name(w),
        None if cause.slot => "the player's turret".to_string(),
        None if cause.object_attacker => "a turret".to_string(),
        None => "nothing".to_string(),
    }
}

/// A character type's key: its display name's string id (type+0x120, `CharacterType::label`), 0 for
/// a type the loaded data doesn't have or with none. A match's dm-matches-won takes its winner's
/// (#217, play_results.rs).
pub(super) fn label(game: &Game, kind: u32) -> u32 {
    game.character_type(kind).map_or(0, |t| t.label)
}

/// A key's name for the log: its string, else its hash.
fn key_name(game: &Game, key: u32) -> String {
    game.strings.get(&key).cloned().unwrap_or_else(|| format!("h_{key:08x}"))
}

/// The noted counts added (FUN_0008df50's sites, FUN_00125f40's rules), then the frame's time:
/// time-played += `dt` (`frame_dt`: 0 while paused) for the controlled character (FUN_0011caa0's
/// 0x11cbb9-0x11cc23, its type's key) unless he runs a turret (`turret_control::connected`), isn't
/// in the world yet (`Player::absent`) or is the map editor's stand-in. Dead, his time goes on until
/// the hand-over, as the slot still points at the body (leads §2.5, an inference). From play_flags.rs
/// `deaths`, every frame on every map; `fold` and `run_ends` with 0 to take the last ones.
pub fn pass(stats: &mut Stats, game: &Game, player: &Player, squad: &Squad, dt: f32) {
    for e in take_events() {
        stats.count(e, game, player, squad);
    }
    if dt > 0.0 && player.controlled && !player.stand_in && !player.absent && !turret_control::connected() {
        stats.slot.add(Field::TimePlayed, label(game, player.kind), dt);
    }
}

impl Stats {
    /// One noted count added to the slot's record (see `Event`).
    fn count(&mut self, e: Event, game: &Game, player: &Player, squad: &Squad) {
        // (`Who::Squad(OTHER)` is a grenade's thrower that Reloaded doesn't name: an AI's, a level's)
        let name = |w: Who| if w == Who::Squad(OTHER) { "a thrower not named".to_string() } else { who_name(w, game) };
        match e {
            Event::Fired { by, t } => {
                let key = label(game, kind_of(by, player, squad));
                self.change(game, Field::ShotsFired, 1, key, t, &format!("{} fires", name(by)), "FUN_0022f690, 0x22f707");
            }
            Event::Hit { by, victim, site, t } => {
                let (key, who) = match by {
                    Shooter::Character(w) => (label(game, kind_of(w, player, squad)), name(w)),
                    Shooter::Turret => (TURRET.load(Ordering::Relaxed), "the player's turret".to_string()),
                };
                self.change(game, Field::ShotsHit, 1, key, t, &format!("{who} strikes {}", name(victim)), site);
            }
            Event::Died { victim, kind, team, slot, cause } => {
                let t = player.sim_time;
                // (the attacker slot's squad's team: the player's; the table as `damage::hostile` reads it)
                let a = player.team;
                let d = Death {
                    slot: cause.slot,
                    victim_slot: slot,
                    // (one slot, the player's: the record's and the victim's are the same when both are his)
                    own_slot: cause.slot && slot,
                    attacker: cause.by.is_some() || cause.object_attacker,
                    by_self: cause.by == Some(victim),
                    same_team: a == team,
                    hostile: damage::hostile(a, team),
                    self_hostile: damage::hostile(a, a),
                    // (#884: a deathmatch's alone; squad deathmatch's score is its rounds)
                    own_burst: cause.own_burst == molotov::OwnBurst::Own && damage::slots(),
                };
                // (the attacker object's key: a character's type, a turret's for its bolt, 0 for a
                // record with none, a turret's ray's)
                let attacker_key = if cause.object_attacker {
                    TURRET.load(Ordering::Relaxed)
                } else {
                    cause.by.map_or(0, |w| label(game, kind_of(w, player, squad)))
                };
                let note = match cause.own_burst {
                    molotov::OwnBurst::Own if d.own_burst => " (Self-Destruct: no point off)",
                    molotov::OwnBurst::Together => " (Self-Destructs together)",
                    _ => "",
                };
                let what = format!("{} kills {}{note}", killer_name(&cause, &name), name(victim));
                let counts = death_counts(d);
                if counts.is_empty() && self.log {
                    // (an AI's kill of an AI: neither the record nor the victim is the player's slot)
                    println!("stats: t {t:.2}: {what}: nothing counted (no player slot in the record or the victim)");
                }
                for (f, amount, whose, site) in counts {
                    let key = match whose {
                        Whose::Attacker => attacker_key,
                        Whose::Victim => label(game, kind),
                    };
                    self.change(game, f, amount, key, t, &what, site);
                }
            }
        }
    }

    /// `amount` added to field `f` of the slot's record and `key`'s entry, logged with BF_STATS_LOG:
    /// the new total and the character's, `what` happened and the game's `site`.
    #[allow(clippy::too_many_arguments)]
    fn change(&mut self, game: &Game, f: Field, amount: i32, key: u32, t: f32, what: &str, site: &str) {
        self.slot.add(f, key, amount as f32);
        if self.log {
            let mine = if key == 0 { " (no character's key)".to_string() } else { format!(" ({} {})", key_name(game, key), self.slot.of(key, f) as i32) };
            println!("stats: t {t:.2}: {} {amount:+} -> {}{mine}: {what} ({site})", f.name(), self.slot.total.get(f) as i32);
        }
    }

    /// The record `tally` for the log under `title`: in all, then each character's.
    fn print(&self, game: &Game, title: &str, tally: &Tally) {
        println!("stats: {title}: {}", tally.total.describe());
        for (key, r) in &tally.characters {
            println!("stats:   {}: {}", key_name(game, *key), r.describe());
        }
    }
}

/// A level's start (play_flags.rs `begin_level`): the player slot's stats made anew (FUN_0008b010,
/// filled from default-playerstats by S.vt+0x168: zeros), in `mode`; BF_STATS_LOG read.
pub fn begin(stats: &mut Stats, level: &str, mode: Mode) {
    stats.log = std::env::var("BF_STATS_LOG").is_ok();
    // (the counts noted by the last world after its last pass were its fold's: none are left)
    take_events();
    TURRET.store(0, Ordering::Relaxed);
    stats.slot.clear();
    stats.mode = mode;
    stats.level = level.to_string();
    if stats.log {
        println!("stats: {level} starts, {}: the player's record is zero", mode.name());
    }
}

/// A level's end (play.rs `end_play`, every way out of a map: the world's teardown FUN_000d6b30 and
/// the player manager's 0x8cdf0): the last counts taken, the slot's stats taken out (cleared, as
/// FUN_0008df10 clears them after the fold) and added into its mode's running total (FUN_0008dd20,
/// S.vt+0x16c's step 4), then given back with the mode: the same `end_play` adds them to the profile's
/// saved stats (#745, play_profile_stats.rs `after_game`: S.vt+0x16c's load, add and write). With
/// BF_STATS_LOG the record and the total are printed.
pub fn fold(stats: &mut Stats, game: Option<&Game>, player: Option<&Player>, squad: Option<&Squad>) -> (Mode, Tally) {
    match (game, player, squad) {
        (Some(game), Some(player), Some(squad)) => pass(stats, game, player, squad, 0.0),
        _ => {
            take_events();
        }
    }
    let mode = stats.mode;
    if let Some(game) = game.filter(|_| stats.log) {
        stats.print(game, &format!("{} ends: the record, {}", stats.level, mode.name()), &stats.slot);
    }
    let slot = std::mem::take(&mut stats.slot);
    match mode {
        Mode::Campaign => stats.campaign.fold(&slot),
        Mode::Match => stats.matches.fold(&slot),
        Mode::Test => {}
    }
    if let Some(game) = game.filter(|_| stats.log && mode != Mode::Test) {
        let total = if mode == Mode::Match { &stats.matches } else { &stats.campaign };
        stats.print(game, &format!("the running total, {}", mode.name()), total);
    }
    (mode, slot)
}

impl Stats {
    /// Whether BF_STATS_LOG is on (the profile's save logs under it too, #745).
    pub fn logging(&self) -> bool {
        self.log
    }
}

/// A capture's run ending (play.rs `capture`, BF_CAPTURE_FRAMES): the last counts taken and, with
/// BF_STATS_LOG, the record so far printed. Not folded: the map isn't left (`end_play` doesn't run).
pub fn run_ends(stats: &mut Stats, game: &Game, player: &Player, squad: &Squad) {
    pass(stats, game, player, squad, 0.0);
    if stats.log {
        stats.print(game, &format!("the run ends on {}: the record so far, not folded", stats.level), &stats.slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kill by the campaign player, on team 0, of a character on team `victim` (the table as
    /// `damage::hostile` reads it: no bot match in a test).
    fn kill(victim: u8) -> Death {
        Death { slot: true, attacker: true, same_team: victim == 0, hostile: damage::hostile(0, victim), self_hostile: damage::hostile(0, 0),
                ..Default::default() }
    }

    /// Each row of the leads' §2.4 table, by FUN_00125f40's rules.
    #[test]
    fn the_death_rules() {
        use Field::*;
        use Whose::*;
        let counts = |d: Death| death_counts(d).into_iter().map(|(f, n, w, _)| (f, n, w)).collect::<Vec<_>>();
        // he kills an enemy (team 1, 7, 8) by any means: kills +1, score +1, his character's (or
        // the turret's) key
        for enemy in [1, 7, 8] {
            assert_eq!(counts(kill(enemy)), vec![(Kills, 1, Attacker), (Score, 1, Attacker)], "team {enemy}");
        }
        // a character of team 2 or 9, not hostile and not his: kills +1, score 0
        for other in [2, 9] {
            assert_eq!(counts(kill(other)), vec![(Kills, 1, Attacker)], "team {other}");
        }
        // an AI squad member: score -1, no kill; nobody's death
        assert_eq!(counts(kill(0)), vec![(Score, -1, Attacker)]);
        // himself (his own grenade or missile): score -1, deaths +1, no -1 more (the record has an
        // attacker)
        let himself = Death { victim_slot: true, by_self: true, ..kill(0) };
        assert_eq!(counts(himself), vec![(Score, -1, Attacker), (Deaths, 1, Victim)]);
        // a fall, a liquid, a damage area: no attacker, no slot
        let fall = Death { slot: false, victim_slot: true, attacker: false, ..Default::default() };
        assert_eq!(counts(fall), vec![(Score, -1, Victim), (Deaths, 1, Victim)]);
        // an enemy, or an AI squad member, kills him: deaths +1 only
        let by_enemy = Death { slot: false, victim_slot: true, attacker: true, ..Default::default() };
        assert_eq!(counts(by_enemy), vec![(Deaths, 1, Victim)]);
        // an AI squad member kills an enemy: nothing for anyone
        assert!(counts(Death { slot: false, attacker: true, hostile: true, ..Default::default() }).is_empty());
        // a deathmatch: two of teams 3-6, hostile to each other: kills +1, score +1
        let dm = Death { slot: true, attacker: true, same_team: false, hostile: damage::hostile(3, 4), ..Default::default() };
        assert_eq!(counts(dm), vec![(Kills, 1, Attacker), (Score, 1, Attacker)]);
        // a turret's ray: no attacker object but the slot, so his kill all the same (the key 0)
        assert_eq!(counts(Death { attacker: false, ..kill(1) }), vec![(Kills, 1, Attacker), (Score, 1, Attacker)]);
        // a team hostile to itself (7): one of his own team is a kill, and a hostile's
        let seven = Death { slot: true, attacker: true, same_team: true, hostile: damage::hostile(7, 7), self_hostile: damage::hostile(7, 7),
                            ..Default::default() };
        assert_eq!(counts(seven), vec![(Kills, 1, Attacker), (Score, 1, Attacker)]);
        // #853, a deathmatch's slots (play_slots.rs): a slot's kill of another slot's character, hostile sides: the
        // attacker's kill and score, the victim's death; the victim's slot is a slot, not the record's
        let other = Death { slot: true, victim_slot: true, attacker: true, hostile: damage::hostile(3, 4), ..Default::default() };
        assert_eq!(counts(other), vec![(Kills, 1, Attacker), (Score, 1, Attacker), (Deaths, 1, Victim)]);
        // the record's slot the victim's own with no character on it (his turret's ray): self all the same
        let own = Death { slot: true, victim_slot: true, own_slot: true, ..Default::default() };
        assert_eq!(counts(own), vec![(Score, -1, Attacker), (Deaths, 1, Victim)]);
        // #884 (Reloaded's own, play_molotov_mutant.rs): his own Self-Destruct in a deathmatch takes no
        // point off by either -1, his own cloud's (by himself) or his 500 FLAME's (no attacker); the
        // death still counts
        let cloud = Death { slot: true, victim_slot: true, own_slot: true, attacker: true, by_self: true, own_burst: true, ..Default::default() };
        assert_eq!(counts(cloud), vec![(Deaths, 1, Victim)]);
        let flame = Death { victim_slot: true, own_burst: true, ..Default::default() };
        assert_eq!(counts(flame), vec![(Deaths, 1, Victim)]);
    }

    /// The team table's rows the rules lean on (0x3ffd80, `damage::hostile`): the squad's 0 hostile to
    /// 1, 7 and 8 only; 3-6 to each other, not to themselves; 7 to itself.
    #[test]
    fn the_table_as_the_rules_read_it() {
        assert_eq!((0..10).filter(|&v| damage::hostile(0, v)).collect::<Vec<u8>>(), vec![1, 7, 8]);
        assert!(damage::hostile(3, 4) && !damage::hostile(3, 3));
        assert!(damage::hostile(7, 7));
    }

    /// FUN_0008e620's derived values: min(x, 1) x 100, 0 for a zero divisor, kills over score as the
    /// game divides (a negative score gives a negative value), the time's 30 s and 100 s.
    #[test]
    fn the_derived_values() {
        let r = Record { score: 2, kills: 3, deaths: 1, shots_fired: 20, shots_hit: 30, time_played: 60.0, ..Default::default() };
        assert_eq!(r.value(9), 100.0, "more hits than rounds: capped");
        assert_eq!(r.value(10), 100.0, "3 kills / score 2: capped");
        assert_eq!(r.value(11), 75.0);
        assert_eq!(r.value(12), 100.0, "20 x 3 / 20: capped");
        assert_eq!(r.value(13), 100.0, "10 x 3 / 30");
        assert_eq!(r.value(14), 100.0, "3 kills in 60 s: capped");
        assert_eq!(r.value(15), 100.0, "1 death in 60 s: capped");
        let few = Record { score: 4, kills: 2, deaths: 2, shots_fired: 80, shots_hit: 40, time_played: 200.0, ..Default::default() };
        assert_eq!(few.value(9), 50.0);
        assert_eq!(few.value(10), 50.0);
        assert_eq!(few.value(11), 50.0);
        assert_eq!(few.value(12), 50.0);
        assert_eq!(few.value(13), 50.0);
        assert!((few.value(14) - 2.0 / (200.0 * 0.033333) * 100.0).abs() < 1e-3);
        assert!((few.value(15) - 100.0).abs() < 1e-3, "2 deaths in 200 s: one per 100 s");
        let none = Record::default();
        assert!((9..=15).all(|n| none.value(n) == 0.0), "no divisor: 0");
        let negative = Record { score: -2, kills: 1, ..Default::default() };
        assert_eq!(negative.value(10), -50.0);
        assert_eq!(r.value(0), 2.0);
        assert_eq!(r.value(5), 60.0);
        assert_eq!(r.value(16), 0.0);
    }

    /// FUN_0008df50's add (the global record, and a key's entry made when missing, none for key 0),
    /// FUN_0008dd20's fold (totals and entries, a new key appended) and FUN_0008df10's clear.
    #[test]
    fn the_tally() {
        let (brutus, tex) = (0xFF49_E30F, 0xECCB_7800);
        let mut a = Tally::default();
        a.add(Field::Kills, brutus, 1.0);
        a.add(Field::Kills, 0, 1.0);
        a.add(Field::Score, brutus, -1.0);
        a.add(Field::TimePlayed, brutus, 0.25);
        assert_eq!(a.total.kills, 2);
        assert_eq!(a.total.score, -1);
        assert_eq!(a.characters.len(), 1);
        assert_eq!(a.of(brutus, Field::Kills), 1.0);
        assert_eq!(a.of(tex, Field::Kills), 0.0);
        let mut b = Tally::default();
        b.add(Field::Kills, tex, 1.0);
        b.add(Field::Kills, brutus, 1.0);
        b.add(Field::TimePlayed, tex, 1.5);
        a.fold(&b);
        assert_eq!(a.total.kills, 4);
        assert_eq!(a.total.time_played, 1.75);
        assert_eq!(a.characters.iter().map(|c| c.0).collect::<Vec<_>>(), vec![brutus, tex], "the entries in the order made");
        assert_eq!(a.of(brutus, Field::Kills), 2.0);
        assert_eq!(a.of(tex, Field::TimePlayed), 1.5);
        a.clear();
        assert_eq!(a, Tally::default());
    }

    /// The ints truncate toward 0 as cvttss2si does (FUN_0008e950), the time keeps its fraction.
    #[test]
    fn a_record_adds_as_the_game_writes() {
        let mut r = Record::default();
        r.add(Field::ShotsFired, 1.0);
        r.add(Field::ShotsFired, 0.75);
        assert_eq!(r.shots_fired, 1);
        r.add(Field::Score, -1.0);
        r.add(Field::Score, -0.5);
        assert_eq!(r.score, -1);
        r.add(Field::TimePlayed, 0.75);
        r.add(Field::TimePlayed, 0.75);
        assert_eq!(r.time_played, 1.5);
    }

    /// The attributes' names hash to the ids default-playerstats.xmb has (`Field::hash`), so the save
    /// (#745) can write them by name.
    #[test]
    fn the_field_names_are_the_files() {
        for f in Field::ALL {
            assert_eq!(bf_viewer::bf::hash::h(f.name()), f.hash(), "{}", f.name());
        }
    }

    /// A bolt counts on anyone not of the player's team, and on his own team only when it is
    /// hostile to itself (team 7).
    #[test]
    fn a_bolts_friend_test() {
        assert!(bolt_counts(0, 1));
        assert!(bolt_counts(0, 2));
        assert!(!bolt_counts(0, 0));
        assert!(bolt_counts(7, 7));
    }

    /// The log's killer (`killer_name`): a character by name; the player's turret for a record with
    /// his slot and no character (its bolt, its ray: the review's turret-ray kill logged "nothing");
    /// another turret for an attacker object without his slot; else nothing.
    #[test]
    fn the_killer_named() {
        use chatter::Cause;
        let named = |c: Cause| killer_name(&c, |_| "tex".to_string());
        assert_eq!(named(Cause { by: Some(Who::Squad(0)), slot: true, ..Default::default() }), "tex");
        assert_eq!(named(Cause { slot: true, object_attacker: true, ..Default::default() }), "the player's turret", "its bolt");
        assert_eq!(named(Cause { slot: true, null_attacker: true, ..Default::default() }), "the player's turret", "its ray");
        assert_eq!(named(Cause { object_attacker: true, ..Default::default() }), "a turret", "an AI's turret's bolt");
        assert_eq!(named(Cause { null_attacker: true, ..Default::default() }), "nothing", "an AI's turret's ray, a trigger");
        assert_eq!(named(Cause::default()), "nothing");
    }
}
