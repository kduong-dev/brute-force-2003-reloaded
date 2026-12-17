//! The campaign's state (#221, the tutorial's step 2 of #28; viewer/docs/campaign.md): the game
//! flags, the save-game squad slots, the squad member flags and the mission's cash, kept as
//! default.xbe's session and campaign mode keep them. The level's gamevar and score triggers
//! (play_triggers.rs) read and write them; the objectives menu (play_objectives.rs) shows them.
//!
//! The flags. The session keeps a flag tree per save slot (vtable +0x210, 0x78d60): a new
//! campaign's is `common/default-gameflags.xmb` (`Game::default_flags`). Here one tree lives as
//! long as bf_play does (`Campaign::flags`), level after level, as a campaign carries it: the
//! front end's START gives it (`Campaign::start`: a new campaign's from the defaults, a saved
//! one's from its file, #741), and a run with no front end (BF_MAP) makes it from the defaults at
//! its first level. The campaign's save (play_campaign_saves.rs) writes it at the game's moments,
//! after the progress and the zone to resume at are set in it (`Campaign::mark_progress`, 0x7e9b0)
//! and the extra marines' slots put out (`Campaign::extras_out`, FUN_00082160).
//!
//! The squad, two sets of flags:
//!  * the save-game slots `campaign/save-game/character-1..4/{archetype, h_03761692, ...}`. When the
//!    level asked for is its mission's first zone (or has no mission, FUN_0007f730), the session's
//!    +0xb4 (0x841e0) clears them (FUN_00083fb0) and the save-game cash (FUN_000846b0), then fills them
//!    (FUN_00084230): first the campaign's squad members the zone has (the session's +0xec,
//!    FUN_00080f20: campaign-bf's `squad-char`s not in the zone's h_ed54d255), alive; then as
//!    many of the campaign's extra members (h_1f45a087: the three Confed marine types) as the
//!    zone lacks (+0xf0, 0x80ff0), alive only if a player controls the type. So in the tutorial
//!    (h_ed54d255 "brutus hawk flint"): Tex alive, Gonzales, Cogburn and Stout not.
//!  * the member flags `<type>/h_03761692` (default-gameflags' top-level `<tex>`, `<hawk>`,
//!    `<brutus>`, `<flint>` and the marine types; all false by default), written by the
//!    session's +0xbc (FUN_000814b0, in a mission only): to 1 by every squad-type character's
//!    set-up (FUN_0012f440: the level's placed ones as it loads, a spawn's clone), to 0 by its
//!    death and back to 1 by its revival (its +0x144, FUN_00112830), at a spawn-trigger's link
//!    (FUN_00209890, a trigger with h_0fa4f510 and a squad-type template) to whether the session
//!    counts the template in the squad (+0xb8, 0x83ee0: its save-game slot alive, or a player
//!    controlling its type, or no slot of its type at all), and to 1 by a spawn from a trigger
//!    without h_0fa4f510 (FUN_00209900). That gives the takes' flags: tex 1 and the marines 0 at
//!    the tutorial's start (take03's `1|0|0|0`: the marines' placements set theirs, then their
//!    spawn-triggers' links clear them), 0|0|0|0 while Tex is dead (take05, take08), and Cogburn
//!    and Stout 1 once the V-squad's spawns (no h_0fa4f510) have run (take11's `1|0|1|1`). The
//!    member check of a spawn (FUN_00209900, play_triggers.rs) reads the save-game slots
//!    (`Campaign::in_squad`), the level's gamevar-triggers the member flags.
//!
//! The cash: the campaign mode's squad (mode+0x1c, made with the mode at each level's start)
//! keeps it (`Cash`). A score-trigger adds its amount (FUN_0005c5e0, x 1 + 0.1 x the difficulty:
//! the tutorial's 5000 and 1000 are $3000 and $600 on STANDARD, take12's end screen); a death
//! pays or costs its type's award (FUN_00157070, `deaths`: the Red Hand +$60 each, Tex -$3000).
//!
//! Test hooks:
//!  * BF_FLAG_LOG=1: at a level's start the squad slots, the member flags and the mission's
//!    objectives' flags; then every flag write (who, the path, the value before and after) and
//!    every member check. BF_FLAG_LOG=all lists the whole tree at the start as well.
//!  * BF_FLAG_SET=<path>=<value>[;...]: sets flags at the level's start, after the squad's set-up
//!    and before the triggers' first update. The path: names or h_xxxxxxxx joined by `/`
//!    (`h_f48ed65e/h_03761692`, `missions/m00/h_eaf792f4/state`); the value a number or
//!    true / false.
//!  * BF_CASH_LOG=1: every change to the cash (who, the amount and its scaling, the total), and
//!    each amount handed to the cash display (`Campaign::show`: `cash display: +780, the
//!    player's own`); play_cash_display.rs adds a line for each popup taken or merged into.

use std::collections::HashMap;

use bf_viewer::bf::campaign::{Campaign as Missions, Objective};
use bf_viewer::bf::character::Game;
use bf_viewer::bf::gameflags::{FlagValue, GameFlags};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::triggers::Class;

use super::*;

/// The campaign's state, the session's and the campaign mode's (see the module notes).
pub fn plugin(app: &mut App) {
    app.init_resource::<Campaign>()
        .add_systems(OnEnter(AppState::Playing), (begin_level.after(setup), restore_squad.after(begin_level)))
        .add_systems(Update, deaths.after(update_player).run_if(in_state(AppState::Playing)));
}

/// The member flag's name under a type's folder (`<tex><h_03761692>`; the save-game slots' alive
/// flag has the same name): 0x401f74, the path's last part in FUN_000814b0 (0x81502) and 0x83ee0.
pub const H_MEMBER: u32 = 0x0376_1692;
/// The save-game folder's path, {campaign, save-game} (0x401f68, 0x401f6c).
const SAVE_GAME: [&str; 2] = ["campaign", "save-game"];
/// The save-game squad's slots, character-1..4 (the format "character-%d" at 0x40dbe8; FUN_00083fb0
/// and 0x83d10 count four).
const SLOTS: usize = 4;
/// What FUN_00083fb0 sets back to its default in each slot: archetype (0x401f70), h_03761692
/// (0x401f74), current-weapon (0x401f88), h_f02f13eb (0x401f98), h_10323f44 (0x401f9c).
const SLOT_RESETS: [u32; 5] = [0xE0D7_811B, H_MEMBER, 0xFE3F_3014, 0xF02F_13EB, 0x1032_3F44];
/// A slot's current-weapon (0x401f88): FUN_00084230 writes 0 to it with each slot it fills.
const CURRENT_WEAPON: u32 = 0xFE3F_3014;
/// The save-game slots' weapon fields (FUN_000816f0): the two weapon keys and their clips.
const WEAPON_ONE: u32 = h("weapon-one");
const WEAPON_TWO: u32 = h("weapon-two");
const WEAPON_ONE_CLIP: u32 = 0xE876_9C0A;
const WEAPON_TWO_CLIP: u32 = 0x157B_B0D2;
/// The slot's hit points (0x401f90, readable "hit-points") and inventory selection pair
/// (front+0x1c0 / +0x1c4, written to h_07694553 / h_0800dc00: FUN_000816f0).
const HIT_POINTS: u32 = h("hit-points");
const SELECT_GROUP: u32 = 0x0769_4553;
const SELECT_INDEX: u32 = 0x0800_DC00;
/// The saved squad store's folder: campaign/save-game/squad/inventory (FUN_00081d10, FUN_00089ea0),
/// its item count, item-1..30 (30 slots in default-gameflags) and each item's archetype and amount.
const SQUAD_INV: [u32; 4] = [h("campaign"), h("save-game"), h("squad"), h("inventory")];
const SQUAD_ITEMS: usize = 30;
/// The campaign's progress, `campaign/h_f8ea029f` (0x401f50: {campaign (0x401f68), h_f8ea029f}), an
/// int of default-gameflags, 0 there: the furthest mission open, its 1-based index (0x7e9b0,
/// `Campaign::mark_progress`; the leads' §1.3: "the zone's mission index + 1"; B3 stages 4 for
/// missions 1-4, todo/27-saving-progress). The session's campaign entry keeps a copy (+0x48) that
/// FUN_000f3fb0 reads: under 2, a new campaign, START skips SELECT MISSION.
pub const PROGRESS: [u32; 2] = [h("campaign"), 0xF8EA_029F];
/// The zone to resume the campaign at, `campaign/h_fa24c672` (0x401f58), an int of default-gameflags,
/// 0 there: the zone's file-name hashed as a name (0x7e9b0; FUN_002383b0), which FUN_000f4c00 starts a
/// chosen mission at when it is one of its zones (take07b's 0x1b65a547, m01_a after the tutorial).
pub const RESUME_ZONE: [u32; 2] = [h("campaign"), 0xFA24_C672];
/// The campaign's mission results, `campaign/mission-results/<mission id>` (leads for #27 §1.1
/// and §4.1; #742): a folder the game adds as the first mission ends, not in
/// default-gameflags. `best-score` and `max-score` are ints (the end screen's earned and the
/// level's max), `medals/<bit>` bools: completed (difficulty order STANDARD, HARD, BRUTAL),
/// all-cash (the same order), DNA (bit 6) and no-loss (bit 7).
pub const MISSION_RESULTS: [u32; 2] = [h("campaign"), h("mission-results")];
/// A result's best score (`h_5a8f4f2`, recovered by hashing; #27 leads §1.1).
pub const BEST_SCORE: u32 = h("best-score");
/// A result's max score (`h_8a4ea0e`, recovered by hashing; #27 leads §1.1).
pub const MAX_SCORE: u32 = h("max-score");
/// The result's medal bits' folder (h_4dfb6ef, recovered by hashing; #27 leads §1.1).
pub const MEDALS: u32 = h("medals");
/// The bits' names, by the leads' order (#27 §1.3; hashed from the folders' names): completed
/// for STANDARD, HARD and BRUTAL, then all-cash for the three, DNA and no-loss.
pub const MEDAL_BITS: [u32; 8] = [0xE5F4_6DD4, 0x128B_A530, 0xFD0B_BEE7, 0x0600_2363, 0x1631_122C, 0x1EFF_F050, 0x094A_D261, 0xE999_7F6E];
/// The medal folder's bit for a difficulty: STANDARD's (n < 0) 0, HARD's 1, BRUTAL's (n > 0) 2.
pub fn difficulty_bit(difficulty: i64) -> usize {
    if difficulty < 0 { 0 } else if difficulty > 0 { 2 } else { 1 }
}
/// The path of a mission result's field (`field` is `BEST_SCORE`, `MAX_SCORE`, or `MEDALS` then a
/// bit): campaign/mission-results/<mission>/<field>.
pub fn mission_result_path(mission: u32, field: &[u32]) -> Vec<u32> {
    let mut path = MISSION_RESULTS.to_vec();
    path.push(mission);
    path.extend_from_slice(field);
    path
}

/// Adds every campaign mission's result records to a fresh flag tree (`GameFlags::ensure`), at the
/// values a mission starts from (0 and false), so a saved campaign's results read into it (#742).
/// The game's common/default-gameflags has no `mission-results`; the game adds them at the first
/// mission's end, and a campaign's save carries them from then on.
pub fn ensure_mission_results(flags: &mut GameFlags, missions: &Missions) {
    for m in missions.missions.iter().filter(|m| m.id != 0 && m.day > 0) {
        for field in [BEST_SCORE, MAX_SCORE] {
            flags.ensure(&mission_result_path(m.id, &[field]), FlagValue::Int(0));
        }
        for bit in MEDAL_BITS {
            flags.ensure(&mission_result_path(m.id, &[MEDALS, bit]), FlagValue::Bool(false));
        }
    }
}
/// The save-game cash folder campaign/save-game/cash's (0x402000-0x402008; h_ee573b51 hashes
/// "cash") three totals (0x40200c-0x402014: h_e4a36406, h_19fd3207, h_f2a54161): FUN_000846b0
/// writes 0 to each.
const CASH_TOTALS: [u32; 3] = [0xE4A3_6406, 0x19FD_3207, 0xF2A5_4161];
/// Its entries' folder, h_1f4d6a99 (0x402018).
const CASH_ENTRIES: u32 = 0x1F4D_6A99;
/// The two other save-game flags FUN_000846b0 writes 0 to: dna-archetype (0x402030, in
/// {campaign, save-game, ..} at 0x402028) and h_08b97eea (0x402024).
const SAVE_GAME_CLEARED: [u32; 2] = [0x1C32_7BAB, 0x08B9_7EEA];
/// Each entry's fields, {key, h_1c785ea9, amount, h_eac34649} (FUN_000846b0 writes 0 to each).
const CASH_ENTRY_FIELDS: [u32; 4] = [0xF66A_B3A9, 0x1C78_5EA9, 0xE01A_523C, 0xEAC3_4649];
/// How many entries, entry-1..12 (FUN_000846b0's "entry-%d" at 0x40dbd4; the schema's twelve).
const CASH_ENTRY_COUNT: usize = 12;
/// A cash key that FUN_0005c5e0 also puts in the record's own totals, besides the null name
/// (0x5c62f-0x5c637: h_0c07b477, name not recovered).
const CASH_KEY_TOTALS: u32 = 0x0C07_B477;
/// A death award's key for a type with no display name: h_1ac9db24, "NO NICE NAME" (FUN_00154a20
/// at 0x154a9a).
const NO_NICE_NAME: u32 = 0x1AC9_DB24;
/// The scaling of a score-trigger's amount and a death's award: 1 + 0.1 x the difficulty
/// (0x20bac7 and FUN_00157070: 0x3a4ff0 0.1, 0x3a4f78 1.0). STANDARD's -4 gives 0.6.
const CASH_STEP: f32 = 0.1;
/// The campaign squad's team (squad+0xc), the side whose deaths cost it (FUN_00157070 compares
/// the dead's team with it): the squad's, 0, CONFEDERATION.
const SQUAD_SIDE: u8 = 0;
/// The objectives menu's suffix for state -1 (FUN_000f8310: a space, 0x40cd24, then the string):
/// "(failed)", h_fdc04956.
const FAILED: u32 = 0xFDC0_4956;
/// The suffix for state 1: "(completed)", h_eb2ff8cb.
const COMPLETED: u32 = 0xEB2F_F8CB;
/// The flag names the logs know (hashed; the rest show as h_xxxxxxxx): the decoder's readable
/// ones and the missions' folder (h_0630ae70 "missions", recovered by hashing).
const FLAG_NAMES: [&str; 31] = ["campaign", "save-game", "character-1", "character-2", "character-3", "character-4", "archetype",
    "weapon-one", "weapon-two", "current-weapon", "hit-points", "squad", "inventory", "item-count", "amount", "key", "cash",
    "difficulty-setting", "tex", "brutus", "hawk", "flint", "missions", "state", "enabled", "max-score", "num-brief", "dna-archetype",
    "mission-results", "best-score", "medals"];

/// One entry of the cash record's map (FUN_0005c5e0 / FUN_0005c730's std::map node: key +0xc, sum
/// +0x10, count +0x14).
#[derive(Clone, Debug)]
pub struct CashEntry {
    /// a death's type's display name (type+0x120), a score-trigger's own key
    pub key: u32,
    /// the cash under it
    pub sum: f32,
    /// how many times something was added under it (the end screen's "24 x Red Hand")
    pub count: u32,
}

/// The campaign squad's cash (the mode's squad, mode+0x1c; FUN_0005c5e0, FUN_0005c730): its own
/// totals, what went in under the null name (the score-triggers', above and below 0), and its
/// entries by key (the deaths' of a type whose award kind is 2, by type; any other kind's is
/// unnamed, in the own totals: `award_key`). The end screen reads it (take12: Cash Awards +$5040 =
/// the objectives' 3000 + 600 and "24 x Red Hand +$1440"; Cash Penalties "1 x Tex -$3000").
#[derive(Clone, Debug, Default)]
pub struct Cash {
    /// +0x2c: added under the null name, above 0
    pub awards: f32,
    /// +0x30: added under the null name, below 0
    pub penalties: f32,
    /// +0x38: the entries, in key order (a std::map)
    pub entries: Vec<CashEntry>,
    /// +0x20: the squad's members who died on the level, the end screen's "Operatives Lost"
    /// (FUN_00115d50 at 0x115e10 counts a character's death into its squad's record, char+0x59c,
    /// unless a cutscene has the world; the session's +0x1d4 adds the save-game's count,
    /// h_08b97eea, 0 on a new level: take12's 1, Tex's death in the lava)
    pub lost: u32,
}

impl Cash {
    /// `amount` under `key` (FUN_0005c5e0, FUN_0005c730): the null name (and h_0c07b477) to the
    /// own totals by its sign, nothing for 0; any other key to its entry, one more in its count.
    pub fn add(&mut self, key: u32, amount: f32) {
        if key == 0 || key == CASH_KEY_TOTALS {
            if amount > 0.0 {
                self.awards += amount;
            } else if amount < 0.0 {
                self.penalties += amount;
            }
            return;
        }
        match self.entries.binary_search_by_key(&key, |e| e.key) {
            Ok(i) => {
                self.entries[i].sum += amount;
                self.entries[i].count += 1;
            }
            Err(i) => self.entries.insert(i, CashEntry { key, sum: amount, count: 1 }),
        }
    }

    /// The cash in all: the own totals and every entry.
    pub fn total(&self) -> f32 {
        self.awards + self.penalties + self.entries.iter().map(|e| e.sum).sum::<f32>()
    }
}

/// One amount for the player's cash display (play_cash_display.rs): what FUN_0005c730 and
/// FUN_0005c5e0 hand the cash widget of a human player's HUD (FUN_000b1bb0 takes a popup, then
/// FUN_000b1d70 sets its value and colour) beside each amount they add to the cash record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    /// the amount, signed (a gain "+", a loss "-")
    pub amount: f32,
    /// the widget's own flag (FUN_000b1d70's second argument): the amount is this player's own
    /// (FUN_0005c730: the killing hit's attacker is the player's character; FUN_0005c5e0: always),
    /// shown green or bright red, not the pale blue or dark red of another's
    pub own: bool,
}

/// The campaign's state (see the module notes).
#[derive(Resource, Default)]
pub struct Campaign {
    /// the current slot's game flags (the session's vtable +0x210): default-gameflags at the first
    /// mission, carried on from level to level
    pub flags: GameFlags,
    /// the flags have been made (from the defaults, or given by the front end's START: `start`)
    started: bool,
    /// the campaign's save, by name (the session's current campaign entry, +0x58c, which its save
    /// 0x7ee90 needs before it writes): the one START took on the front end (`start`, #741); None in a
    /// run that started at a map (BF_MAP), which saves nothing
    pub save: Option<String>,
    /// the names the logs know have their character types (`type_names`, once a level's data is there)
    typed: bool,
    /// a mission, not a multiplayer map (the session's level kind 0x17506391, which
    /// FUN_000814b0 and the campaign mode need)
    pub in_mission: bool,
    /// the mission's objectives (campaign-bf's for the level), for the objectives menu
    pub objectives: Vec<Objective>,
    /// the campaign squad's cash on this level
    pub cash: Cash,
    /// the amounts the cash display has yet to take (`show`; play_cash_display.rs drains them
    /// each frame, in the order they were added)
    pub shown: Vec<Shown>,
    /// how many levels have begun (`begin_level`): the cash display's popups belong to one
    /// level, and start again when this changes
    pub serial: u32,
    /// the difficulty, n (`damage::Difficulty`): the cash's scaling
    pub difficulty: i64,
    /// the controlled character's type (the session's player slots, +0x130: a member a player
    /// controls is in the squad, 0x83ee0)
    pub player_kind: u32,
    /// the last character the player controlled (Reloaded's own; the original game's campaign
    /// flags have no such record and its player slots, FUN_000820d0 / FUN_000823b0 / FUN_00082160,
    /// are runtime state): carried in the campaign file's `[campaign] last_character` and put back
    /// in control at START/RESUME and the next zone when it is there and alive. Only a main squad
    /// character is recorded: a joined extra marine (the tutorial's V-squad) leaves the mission's
    /// leader here, so the next mission starts as the leader (tex) (`controlled`)
    pub last_character: Option<u32>,
    /// the campaign's main squad types (campaign-bf's `<squad-char>`s: tex, brutus, flint, hawk),
    /// set at a mission's start (`begin_level`): the only types `last_character` records
    main_squad: Vec<u32>,
    /// the level's leader (the first main squad member the zone has; tex in every campaign zone),
    /// set at `begin_level`: the character kept as `last_character` while an extra marine is
    /// controlled (Reloaded's own)
    leader: u32,
    /// a saved last character not in this level's squad yet (a joined marine's spawn trigger hasn't
    /// fired): the join takes control when it comes (Reloaded's own)
    pub pending_character: Option<u32>,
    /// the character in control when `pending_character` began waiting: a switch to another one
    /// cancels the wait (Reloaded's own)
    pending_from: u32,
    /// the extra marines this level's zone can join through a spawn trigger without h_0fa4f510
    /// (the first of campaign-bf's h_1f45a087 types, as many as the zone's h_ed54d255 names): a
    /// saved last character among them waits for that join even when its save-game slot isn't
    /// alive yet (Reloaded's own)
    joinable: Vec<u32>,
    /// BF_FLAG_LOG is set
    log: bool,
    /// BF_CASH_LOG is set
    cash_log: bool,
    /// names for the logs (FLAG_NAMES, the mission ids, the character types)
    names: HashMap<u32, String>,
    /// the characters seen this level and whether each was dead (`deaths`)
    seen: HashMap<Who, bool>,
    /// this level continues its mission from an earlier zone (not its first zone, and not a fresh
    /// BF_MAP run): the squad's saved state is restored (`restore_squad`) and the store carried
    pub carried: bool,
}

/// One squad member's state in the save-game slots (FUN_000816f0's fields, FUN_00129080's restore):
/// alive, the two weapon keys and their clips, the 1-based current weapon slot, hit points, the
/// inventory selection pair (group, index: h_07694553 / h_0800dc00), and whether the member is
/// restored (alive with a current weapon; a fresh slot's `current-weapon` 0 makes the placement
/// apply, FUN_00129080).
pub struct SavedMember {
    pub alive: bool,
    pub weapons: [u32; 2],
    pub clips: [i64; 2],
    pub current: i64,
    pub health: f32,
    pub item: Option<(i64, i64)>,
    pub restored: bool,
}

impl Campaign {
    /// A campaign the front end starts (START on JOIN CAMPAIGN, #226; play_campaign_menus.rs): its
    /// flags, `flags` (a new campaign's the defaults, a saved one's as its file holds them), with
    /// SELECT DIFFICULTY's n (-4, 0, 4) written to `campaign/difficulty-setting` (the session's +0x230,
    /// 0x7c750), its save's name (`save`) and its last played character (`last_character`, from
    /// the save's `[campaign] last_character`; None for a new campaign or a save without it). The
    /// next level plays on them: `begin_level` makes no flags of its own. Logged with BF_FLAG_LOG.
    pub fn start(&mut self, flags: GameFlags, save: Option<String>, difficulty: i64, last_character: Option<u32>) {
        self.log = std::env::var("BF_FLAG_LOG").is_ok();
        self.static_names();
        self.flags = flags;
        self.started = true;
        self.carried = false;
        self.last_character = last_character;
        self.pending_character = None;
        self.pending_from = 0;
        // (the saved character is not in control yet: `extras_out` protects its slot, and
        // `begin_level` sets `player_kind` to the level's leader until `restore_squad` puts the
        // saved character in `Player` or waits for its join)
        self.player_kind = 0;
        if self.log {
            let from = save.as_ref().map_or_else(|| "a new campaign's, from the defaults".to_string(), |s| format!("the campaign {s:?}'s"));
            println!("flags: {from} ({} flags)", self.flags.records(&[]).len());
        }
        self.save = save;
        self.write_int(&[h("campaign"), h("difficulty-setting")], difficulty as i32, "0x7c750: SELECT DIFFICULTY");
    }

    /// Records the character in control (Reloaded's own): `player_kind` and `last_character`, and
    /// clears any wait for a saved character that joins later. A joined extra marine (the
    /// tutorial's V-squad) is the controlled character but not the campaign's last played one: the
    /// mission's leader stays in `last_character`, so the next mission starts as the leader (tex).
    pub fn controlled(&mut self, kind: u32) {
        self.player_kind = kind;
        if self.main_squad.is_empty() || self.main_squad.contains(&kind) {
            self.last_character = Some(kind);
        } else if self.leader != 0 {
            self.last_character = Some(self.leader);
        } else {
            self.last_character = None;
        }
        self.pending_character = None;
        self.pending_from = 0;
    }

    /// Drops a saved last played character that is an extra marine without a join-capable spawn in
    /// this level (the tutorial's V-squad in m01_a): the level's leader stays, so the mission starts
    /// as the leader (tex) and the extra's start-marine spawn is taken away (Reloaded's own).
    fn drop_unjoinable_extra(&mut self, extras: &[u32]) -> Option<u32> {
        let kind = self.last_character.filter(|k| extras.contains(k) && !self.joinable.contains(k))?;
        self.last_character = if self.leader != 0 { Some(self.leader) } else { None };
        Some(kind)
    }

    /// Whether the saved last character `kind` is waiting to join this level's squad (Reloaded's own).
    pub fn awaits_character(&self, kind: u32) -> bool {
        self.pending_character == Some(kind)
    }

    /// The session's 0x7e9b0, which its save (0x7ee90) runs in a campaign before it writes (#741): the
    /// progress (`PROGRESS`) raised to the 1-based index of the mission of the level asked for
    /// (`requested`), or, when nothing is asked for after the last mission (`last`), to the index of
    /// the mission of the level just played (`previous`, the session's +0x68); the zone to resume at
    /// (`RESUME_ZONE`) the name hash of the level asked for (FUN_002383b0 of the zone's file-name),
    /// or after the last mission 0 (the value at 0x46d064, a zero in the XBE's BSS). Neither moves for
    /// a level no mission has. Logged with BF_FLAG_LOG.
    pub fn mark_progress(&mut self, missions: &bf_viewer::bf::campaign::Campaign, requested: Option<&str>, previous: &str, last: bool) {
        let asked = requested.and_then(|r| missions.mission_of(r));
        let index = |m: &bf_viewer::bf::campaign::Mission| missions.missions.iter().position(|x| x.id == m.id).map(|i| i as i64 + 1);
        let progress = match asked {
            Some((m, _)) => index(m),
            None if last => missions.mission_of(previous).and_then(|(m, _)| index(m)),
            None => None,
        };
        let now = self.flags.value(&PROGRESS).map_or(0, |v| v.as_int() as i64);
        if let Some(progress) = progress.filter(|&d| d > now) {
            self.write_int(&PROGRESS, progress as i32, "0x7e9b0: the progress, the mission's index");
        }
        let zone = match asked {
            Some((_, z)) => Some(h(&z.file)),
            None if last => Some(0),
            None => None,
        };
        if let Some(zone) = zone {
            self.write_int(&RESUME_ZONE, zone as i32, "0x7e9b0: the zone to resume at");
        }
    }

    /// Writes a mission's result when its end screen opens (#742): its folder made if the tree has
    /// none, its best and max scores (the earned clamped above only by the max, so a negative best
    /// stays negative), and the medals the mission earned at this difficulty (completed, all-cash,
    /// DNA, no-loss), as the game does before it saves the campaign (0x106ef0). A best below the
    /// stored one leaves it; a medal once earned stays. Logged with BF_FLAG_LOG.
    pub fn record_mission_results(&mut self, mission: u32, earned: i32, max: i32, difficulty: i64, dna: bool, no_losses: bool, t: f32) {
        let level = difficulty_bit(difficulty);
        let best = if max > 0 { earned.min(max) } else { earned };
        for field in [BEST_SCORE, MAX_SCORE] {
            self.flags.ensure(&mission_result_path(mission, &[field]), FlagValue::Int(0));
        }
        let best_path = mission_result_path(mission, &[BEST_SCORE]);
        let old_best = self.flags.value(&best_path).map_or(0, |v| v.as_int());
        if best > old_best {
            self.write_int(&best_path, best, "the mission's best score (#742)");
        }
        let max_path = mission_result_path(mission, &[MAX_SCORE]);
        let old_max = self.flags.value(&max_path).map_or(0, |v| v.as_int());
        if max > old_max {
            self.write_int(&max_path, max.max(0), "the mission's max score (#742)");
        }
        let mut set = |bit: usize, on: bool| {
            if !on {
                return;
            }
            let path = mission_result_path(mission, &[MEDALS, MEDAL_BITS[bit]]);
            self.flags.ensure(&path, FlagValue::Bool(false));
            if !self.flags.value(&path).is_some_and(|v| v.as_bool()) {
                self.write(&path, 1.0, "a mission's medal (#742)", t);
            }
        };
        set(level, true);
        set(3 + level, max > 0 && earned >= max);
        set(6, dna);
        set(7, no_losses);
    }

    /// FUN_00082160, before each save of the campaign (0x7ed30, 0x7ec40, 0x7ede0): the extra marines
    /// the zone asked for takes in its missing members' places (the session's +0xf0, 0x80ff0: the first
    /// of campaign-bf's h_1f45a087 types, as many as the zone's h_ed54d255 names) that no player
    /// controls (`player_kind`) and that aren't the saved last played character (`last_character`,
    /// which may be waiting to join) have their save-game slot (0x83d10) put out: its alive flag
    /// (h_03761692) and current-weapon 0. Logged with BF_FLAG_LOG.
    pub fn extras_out(&mut self, missions: &bf_viewer::bf::campaign::Campaign, requested: Option<&str>) {
        let lacks = requested.and_then(|r| missions.mission_of(r)).map_or(0, |(_, z)| z.unavailable.len());
        for kind in missions.extras.iter().copied().take(lacks).filter(|&k| k != self.player_kind && Some(k) != self.last_character).collect::<Vec<_>>() {
            let Some(n) = self.slot_of(kind) else { continue };
            let why = format!("FUN_00082160: slot {n}, {}, an extra no player controls", self.type_name(kind));
            self.write_int(&Self::slot(n, H_MEMBER), 0, &why);
            self.write_int(&Self::slot(n, CURRENT_WEAPON), 0, &why);
        }
    }

    /// A flag path for the logs: its parts' names joined by `/`.
    pub fn path_name(&self, path: &[u32]) -> String {
        path.iter().map(|n| self.names.get(n).cloned().unwrap_or_else(|| format!("h_{n:08x}"))).collect::<Vec<_>>().join("/")
    }

    /// A type's name for the logs: its own (tex) or its key, with its display name.
    fn type_name(&self, kind: u32) -> String {
        self.names.get(&kind).cloned().unwrap_or_else(|| format!("h_{kind:08x}"))
    }

    /// Writes `v` to the flag at `path` (FUN_00077eb0), logged with `why` at time `t`: its value
    /// before and after, None without such a flag (nothing is written then).
    pub fn write(&mut self, path: &[u32], v: f32, why: &str, t: f32) -> Option<(FlagValue, FlagValue)> {
        let r = self.flags.write(path, v);
        if self.log {
            match r {
                Some((old, new)) => println!("t {t:.2}: flag {} {old} -> {new} ({why})", self.path_name(path)),
                None => println!("t {t:.2}: flag {}: no such flag, nothing written ({why})", self.path_name(path)),
            }
        }
        r
    }

    /// Writes the whole number `v` to the flag at `path` (`GameFlags::write_int`), logged with
    /// `why`.
    fn write_int(&mut self, path: &[u32], v: i32, why: &str) {
        let r = self.flags.write_int(path, v);
        if self.log {
            match r {
                Some((old, new)) => println!("flag {} {old} -> {new} ({why})", self.path_name(path)),
                None => println!("flag {}: no such flag, nothing written ({why})", self.path_name(path)),
            }
        }
    }

    /// Sets the flag at `path` back to its default, logged with `why`.
    fn reset(&mut self, path: &[u32], why: &str) {
        if let (Some((old, new)), true) = (self.flags.reset(path), self.log) {
            if old != new {
                println!("flag {} {old} -> {new} ({why})", self.path_name(path));
            }
        }
    }

    /// The session's +0xbc (FUN_000814b0): in a mission, a character type's member flag
    /// `<type>/h_03761692` set to `v` (written as 1 or 0), logged with `why`.
    pub fn set_member(&mut self, kind: u32, v: bool, why: &str, t: f32) {
        if self.in_mission {
            self.write(&[kind, H_MEMBER], if v { 1.0 } else { 0.0 }, why, t);
        }
    }

    /// The path of save-game slot `n` (1-4) field `field`.
    fn slot(n: usize, field: u32) -> Vec<u32> {
        vec![h(SAVE_GAME[0]), h(SAVE_GAME[1]), h(&format!("character-{n}")), field]
    }

    /// The saved state of the squad member of type `kind` (the slot whose archetype is `kind`),
    /// None if no slot holds it. Reads the fields FUN_000816f0 writes: alive (H_MEMBER), the two
    /// weapon keys and clips, current-weapon, hit-points and the selection pair. `restored` is the
    /// game's FUN_00129080 test: alive with a current weapon above 0; a fresh slot's 0 lets the
    /// placement's inventory apply.
    pub fn saved_member(&self, kind: u32) -> Option<SavedMember> {
        let n = self.slot_of(kind)?;
        let int = |f: u32| self.flags.value(&Self::slot(n, f)).map_or(0, |v| v.as_int());
        let alive = self.flags.value(&Self::slot(n, H_MEMBER)).is_some_and(|v| v.as_bool());
        let weapons = [WEAPON_ONE, WEAPON_TWO].map(|f| int(f) as u32);
        let clips = [WEAPON_ONE_CLIP, WEAPON_TWO_CLIP].map(|f| int(f) as i64);
        let current = int(CURRENT_WEAPON) as i64;
        let health = int(HIT_POINTS) as f32;
        let (group, index) = (int(SELECT_GROUP), int(SELECT_INDEX));
        let item = (group != 0 || index != 0).then_some((group as i64, index as i64));
        Some(SavedMember { alive, weapons, clips, current, health, item, restored: alive && current > 0 })
    }

    /// The items the saved squad store holds (FUN_00089ea0's read of item-count and item-1..30:
    /// each one's archetype and amount, in the saved order), skipping empty or unknown pairs.
    pub fn saved_items(&self) -> Vec<(u32, i64)> {
        let count = self.flags.value(&[SQUAD_INV.as_slice(), &[h("item-count")]].concat()).map_or(0, |v| v.as_int()).clamp(0, SQUAD_ITEMS as i32) as usize;
        let mut out = vec![];
        for n in 1..=count {
            let item = [SQUAD_INV.as_slice(), &[h(&format!("item-{n}"))]].concat();
            let kind = self.flags.value(&[item.as_slice(), &[h("archetype")]].concat()).map_or(0, |v| v.as_int() as u32);
            let amount = self.flags.value(&[item.as_slice(), &[h("amount")]].concat()).map_or(0, |v| v.as_int() as i64);
            if kind != 0 && amount > 0 {
                out.push((kind, amount));
            }
        }
        out
    }

    /// Writes an int flag only when its value differs, with `why` (keeps BF_FLAG_LOG quiet for
    /// unchanged fields of a save).
    fn write_int_changed(&mut self, path: &[u32], v: i32, why: &str) {
        if self.flags.value(path).is_some_and(|f| f.as_int() == v) {
            return;
        }
        self.write_int(path, v, why);
    }

    /// The squad's state into the save-game slots and the squad store at a zone's end (the
    /// session's +0xa0, FUN_00082920: FUN_000816f0 each slot, FUN_00081d10 the store). Each living
    /// or dead member in the squad record gets its slot (by archetype, `slot_of`): alive, its two
    /// weapons and clips, its 1-based current weapon, rounded hit points and inventory selection
    /// pair; a dead one has its weapons, clips, hit points and selection zeroed and current-weapon 1
    /// (the game's fallback), so `restore_squad` takes it out of the next zone. The store is
    /// written from the controlled character's inventory (Reloaded's one squad store):
    /// reserve ammo, grenades, Medkits and the other items, in the store's (category, index)
    /// order (play_inventory.rs `carried_stacks`). Logged with BF_FLAG_LOG.
    pub fn save_squad(&mut self, game: &Game, player: &Player, squad: &Squad, reserve: &super::ammo::Reserve, kits: &super::grenade::GrenadeKits) {
        // (Reloaded's own: the character in control is the last played one kept with the camp,
        // unless it is a joined extra marine: then the mission's leader stays)
        self.controlled(player.kind);
        let pair = super::inventory::item_pair(game, kits, player.item);
        for u in std::iter::once(player).chain(squad.0.iter()).filter(|u| u.in_squad()) {
            let Some(n) = self.slot_of(u.kind) else { continue };
            let alive = !u.dead;
            let why = format!("FUN_000816f0: slot {n}, {} {}", self.type_name(u.kind), if alive { "alive" } else { "dead" });
            let complete = alive && u.loaded.is_some();
            // (the gun slots keep their places: a released slot 0 stays 0, its gun in slot 1;
            // the clips and current-weapon index the same slots)
            let weapons = if complete {
                [0, 1].map(|i| u.loaded.as_ref().and_then(|l| l.weapons.get(i)).filter(|w| !w.empty).map_or(0, |w| w.def.name))
            } else {
                [0, 0]
            };
            let clips = [0, 1].map(|i| if complete && weapons[i] != 0 { u.ammo.get(i).map_or(0, |a| a[0].max(0)) } else { 0 });
            let current = if complete { (u.weapon as i64 + 1).clamp(1, 2) } else if alive { 0 } else { 1 };
            let health = if alive { u.health.round().clamp(0.0, i32::MAX as f32) as i32 } else { 0 };
            let (group, index) = if alive && complete { (pair.0 as i32, pair.1 as i32) } else { (0, 0) };
            let mut int = |field: u32, v: i32| {
                let path = Self::slot(n, field);
                self.write_int_changed(&path, v, &why);
            };
            int(h("archetype"), u.kind as i32);
            int(H_MEMBER, alive as i32);
            int(WEAPON_ONE, weapons[0] as i32);
            int(WEAPON_ONE_CLIP, clips[0] as i32);
            int(WEAPON_TWO, weapons[1] as i32);
            int(WEAPON_TWO_CLIP, clips[1] as i32);
            int(CURRENT_WEAPON, current as i32);
            int(HIT_POINTS, health);
            int(SELECT_GROUP, group);
            int(SELECT_INDEX, index);
        }
        let stacks = super::inventory::carried_stacks(player, game, reserve, kits);
        let count = stacks.len().min(SQUAD_ITEMS);
        let count_path = [SQUAD_INV.as_slice(), &[h("item-count")]].concat();
        self.write_int_changed(&count_path, count as i32, "FUN_00081d10: the squad store's item count");
        for n in 1..=SQUAD_ITEMS {
            let (kind, amount) = stacks.get(n - 1).copied().unwrap_or((0, 0));
            let item = [SQUAD_INV.as_slice(), &[h(&format!("item-{n}"))]].concat();
            let why = format!("FUN_00081d10: the squad store's item {n}");
            self.write_int_changed(&[item.as_slice(), &[h("archetype")]].concat(), kind as i32, &why);
            self.write_int_changed(&[item.as_slice(), &[h("amount")]].concat(), amount as i32, &why);
        }
    }

    /// The save-game slot holding type `kind`, 1-4 (0x83d10: the first whose archetype, read as an
    /// int, is the type's name).
    fn slot_of(&self, kind: u32) -> Option<usize> {
        (1..=SLOTS).find(|&n| self.flags.value(&Self::slot(n, h("archetype"))).is_some_and(|v| v.as_int() as u32 == kind))
    }

    /// A character type's member flag `<type>/h_03761692` (the session's +0xbc writes it).
    pub fn member(&self, kind: u32) -> bool {
        self.flags.value(&[kind, H_MEMBER]).is_some_and(|v| v.as_bool())
    }

    /// Whether `u` is in the campaign squad's record (the mode's +0x1c: the members FUN_0005baf0
    /// counts alive for the squad-dead countdown, FUN_00089d30; the deaths FUN_00115d50 counts as
    /// operatives lost), in the world: the demo's own squad (a level character that joined it is one,
    /// `in_squad`: the V-squad's marines at their spawn, #265, FUN_00209900's join), or a squad type
    /// on its side that the session counts as a member, its member flag set, that stayed outside the
    /// squad (a join the demo refuses: a living member of its type is there, 0x8d430's rule, or its
    /// slot is held; the start marines are taken away at their spawn, the member check).
    pub fn in_squad_record(&self, game: &Game, u: &Player) -> bool {
        if u.stand_in || u.absent {
            return false;
        }
        u.in_squad() || (u.team == SQUAD_SIDE && game.character_type(u.kind).is_some_and(|t| t.player_type) && self.member(u.kind))
    }

    /// The session's +0xb8 (0x83ee0): whether a character of type `kind` counts as in the squad:
    /// true when no save-game slot holds its type (the session doesn't track it); else its slot's
    /// alive flag (h_03761692), or, that false, whether a player controls its type.
    pub fn in_squad(&self, kind: u32) -> bool {
        let Some(n) = self.slot_of(kind) else { return true };
        self.flags.value(&Self::slot(n, H_MEMBER)).map_or(true, |v| v.as_bool()) || kind == self.player_kind
    }

    /// Adds `amount` to the cash under `key` (FUN_0005c5e0 / FUN_0005c730), logged with `why`.
    pub fn add_cash(&mut self, key: u32, amount: f32, why: &str, t: f32) {
        self.cash.add(key, amount);
        if self.cash_log {
            let key = if key == 0 { String::new() } else { format!(" [{}]", self.names.get(&key).cloned().unwrap_or_else(|| format!("h_{key:08x}"))) };
            println!("t {t:.2}: cash {amount:+.0}{key} ({why}); total {:.0}: {}", self.cash.total(), self.cash_text());
        }
    }

    /// Hands `amount` to the player's cash display (play_cash_display.rs), `own` or another's
    /// (`Shown::own`), at time `t`: the call FUN_0005c730 and FUN_0005c5e0 make on each human
    /// player's widget after they add to the record. Logged with BF_CASH_LOG.
    pub fn show(&mut self, amount: f32, own: bool, t: f32) {
        self.shown.push(Shown { amount, own });
        if self.cash_log {
            println!("t {t:.2}: cash display: {amount:+.0}, {}", if own { "the player's own" } else { "another's" });
        }
    }

    /// The cash record for the logs: its totals and entries.
    fn cash_text(&self) -> String {
        let mut parts = vec![format!("awards {:.0}", self.cash.awards), format!("penalties {:.0}", self.cash.penalties)];
        for e in &self.cash.entries {
            parts.push(format!("{} x {} {:+.0}", e.count, self.names.get(&e.key).cloned().unwrap_or_else(|| format!("h_{:08x}", e.key)), e.sum));
        }
        parts.join(", ")
    }

    /// The scaling of a cash amount at this difficulty (score-triggers with h_11819686, the death
    /// awards): 1 + 0.1 x n.
    pub fn cash_scale(&self) -> f32 {
        1.0 + CASH_STEP * self.difficulty as f32
    }

    /// One line of the objectives menu (FUN_000f8310): none when the objective's `enabled` flag
    /// is false or missing; else its text, and " (completed)" when its `state` is 1, " (failed)"
    /// when -1.
    pub fn objective_line(&self, o: &Objective, game: &Game) -> Option<String> {
        let enabled = self.flags.value(&[o.path.as_slice(), &[h("enabled")]].concat())?;
        if !enabled.as_bool() {
            return None;
        }
        let mut line = game.strings.get(&o.text).cloned().unwrap_or_else(|| format!("h_{:08x}", o.text));
        let suffix = match self.flags.value(&[o.path.as_slice(), &[h("state")]].concat()).map(|v| v.as_int()) {
            Some(-1) => Some(FAILED),
            Some(1) => Some(COMPLETED),
            _ => None,
        };
        if let Some(s) = suffix.and_then(|s| game.strings.get(&s)) {
            line.push(' ');
            line.push_str(s);
        }
        Some(line)
    }

    /// The names the logs use that need no level's data: FLAG_NAMES, m00-m19, entry-1..12 (the front
    /// end's START logs with them, `start`).
    fn static_names(&mut self) {
        for n in FLAG_NAMES {
            self.names.insert(h(n), n.to_string());
        }
        for k in 0..20 {
            let m = format!("m{k:02}");
            self.names.insert(h(&m), m);
        }
        for k in 1..=CASH_ENTRY_COUNT {
            let e = format!("entry-{k}");
            self.names.insert(h(&e), e);
        }
    }

    /// The names the logs use: `static_names`, then the loaded character types' (a level's data).
    fn make_names(&mut self, game: &Game) {
        self.static_names();
        self.typed = true;
        for (&k, t) in &game.character_types {
            let label = game.strings.get(&t.label).cloned();
            let own = self.names.get(&k).cloned();
            let name = match (own, label) {
                (Some(o), _) => o,
                (None, Some(l)) => format!("h_{k:08x} ({l})"),
                (None, None) => format!("h_{k:08x}"),
            };
            self.names.insert(k, name);
            if let Some(l) = game.strings.get(&t.label) {
                self.names.entry(t.label).or_insert_with(|| l.clone());
            }
        }
    }
}

/// Whether the level `file` is its mission's first zone, or has no mission (FUN_0007f730's test for
/// the session's +0xb4: its +0x6c, 0x80dc0, gives the first zone of the mission of the level asked
/// for, and a null one passes; FUN_00234c90 compares in any case).
pub fn first_zone(mission: Option<(&bf_viewer::bf::campaign::Mission, &bf_viewer::bf::campaign::Zone)>, file: &str) -> bool {
    mission.is_none_or(|(m, _)| m.zones.first().is_none_or(|z| z.file.eq_ignore_ascii_case(file)))
}

/// A map starts (after `setup`, before the triggers' first update): the flags made from the
/// defaults the first time, unless the front end's START gave them (`Campaign::start`), then in a
/// mission, as the game goes about a level:
///  * the difficulty the session's +0x234 reads, `campaign/difficulty-setting` (0x7c720: -4
///    STANDARD by the defaults; BF_DIFFICULTY overrides it), into `damage::Difficulty`;
///  * a mission's first zone (or a level no mission has): the session's +0xb4 (see the module
///    notes); also the first level of a run that made its flags here (Reloaded's own: a BF_MAP run
///    of a later zone starts with its slots filled, as it did before #741);
///  * the level's squad-type characters set up (FUN_0012f440: each placed one, and the demo's
///    squad members in the world), their member flags 1;
///  * each spawn-trigger with h_0fa4f510 and a squad-type character template linked
///    (FUN_00209890): the type's member flag set to whether the session counts it in the squad;
///  * BF_FLAG_SET;
///  * the cash record new (the campaign mode is made with the level, FUN_000d6490), and the cash
///    display's queue emptied (its widget is made with the HUD, play_cash_display.rs).
#[allow(clippy::too_many_arguments)]
pub fn begin_level(mut campaign: ResMut<Campaign>, game: Res<GameData>, map: Res<MapLevel>, current: Res<CurrentMap>, player: Res<Player>,
                   squad: Res<Squad>, mut difficulty: ResMut<damage::Difficulty>, mut stats: ResMut<super::stats::Stats>) {
    let c = &mut *campaign;
    let game = &game.0;
    c.log = std::env::var("BF_FLAG_LOG").is_ok();
    c.cash_log = std::env::var("BF_CASH_LOG").is_ok();
    // (the player slot's stats, new with the world: #214, play_stats.rs)
    super::stats::begin(&mut stats, &current.0, super::stats::Mode::of(game, &current.0, map.0.is_some()));
    if !c.typed {
        c.make_names(game);
    }
    let fresh = !c.started;
    if fresh {
        c.started = true;
        c.flags = game.default_flags.clone();
        if c.log {
            println!("flags: a new campaign's, from {}.xmb ({} flags)", game.missions.flags_file, c.flags.records(&[]).len());
        }
    }
    c.in_mission = map.0.is_some() && !damage::multiplayer_map(game, &current.0) && !c.flags.is_empty();
    // the session's +0x234 (0x7c720): the difficulty is the slot's flag, in a mission
    if c.in_mission && std::env::var("BF_DIFFICULTY").is_err() {
        if let Some(n) = c.flags.value(&[h("campaign"), h("difficulty-setting")]).map(|v| v.as_int() as i64).filter(|&n| n != difficulty.n) {
            difficulty.n = n;
            difficulty.name = match n { -4 => "STANDARD", 0 => "HARD", 4 => "BRUTAL", _ => "set" };
        }
    }
    c.cash = Cash::default();
    c.shown.clear();
    c.serial = c.serial.wrapping_add(1);
    c.seen.clear();
    c.difficulty = difficulty.n;
    // (the level's leader is in control until `restore_squad` puts the saved last played
    // character in `Player` or waits for its join)
    c.player_kind = player.kind;
    c.main_squad = game.missions.squad.clone();
    c.leader = player.kind;
    let mission = game.missions.mission_of(&current.0);
    c.objectives = mission.map(|(m, _)| m.objectives.clone()).unwrap_or_default();
    let Some(level) = map.0.as_ref().filter(|_| c.in_mission) else { c.carried = false; return };
    let squad_type = |kind: u32| game.character_type(kind).is_some_and(|t| t.player_type);
    // (a spawn-trigger without h_0fa4f510 joins its squad type whatever the save-game slots say:
    // the tutorial's V-squad; a saved last character with one waits for that join, while one
    // without (the start-marine spawns) is dropped for the level's leader in `begin_level`)
    let join_capable: Vec<u32> = level.triggers.iter().filter_map(|t| match t.class {
        Class::Spawn { template, member_check: false, .. } => level.objects.iter().find(|o| o.name == template && o.tag == h("character-object")).map(|o| o.kind),
        _ => None,
    }).filter(|&k| squad_type(k)).collect();
    // FUN_00084230's extras: the first of campaign-bf's h_1f45a087 types, as many as the zone's
    // h_ed54d255 names
    let missing = mission.map_or(0, |(_, z)| z.unavailable.len());
    let extras: Vec<u32> = game.missions.extras.iter().copied().take(missing).collect();
    c.joinable = extras.iter().copied().filter(|k| join_capable.contains(k)).collect();
    // (Reloaded's own: a joined extra marine (the tutorial's V-squad) is not carried to the next
    // mission: a saved last character that is an extra without a join-capable spawn here is
    // dropped, so the level starts as its leader (tex) and the extra's start-marine spawn is taken
    // away)
    if let Some(kind) = c.drop_unjoinable_extra(&game.missions.extras) {
        if c.log {
            println!("flags: the last played {} is an extra marine here: starting as {} (Reloaded's own)",
                     c.type_name(kind), c.type_name(c.leader));
        }
    }
    // the session's +0xb4 (0x841e0): FUN_0007f730 runs it for a level asked for that is its mission's
    // first zone (the session's +0x6c, compared in any case: FUN_00234c90) or that no mission has; a
    // later zone keeps the slots the last zone's save left (a campaign resumed there, its file's)
    let first = fresh || first_zone(mission, &current.0);
    c.carried = !first;
    if first {
        // FUN_00083fb0: each slot's archetype, alive, current-weapon, h_f02f13eb, h_10323f44
        for n in 1..=SLOTS {
            for f in SLOT_RESETS {
                c.reset(&Campaign::slot(n, f), "FUN_00083fb0: the save-game squad cleared");
            }
        }
        // FUN_000846b0: the save-game cash (logged where it changes something)
        let cash = [h(SAVE_GAME[0]), h(SAVE_GAME[1]), h("cash")];
        let fields: Vec<Vec<u32>> = CASH_TOTALS.iter().map(|&f| [&cash[..], &[f]].concat())
            .chain((1..=CASH_ENTRY_COUNT).flat_map(|e| CASH_ENTRY_FIELDS.map(|f| [&cash[..], &[CASH_ENTRIES, h(&format!("entry-{e}")), f]].concat())))
            .chain(SAVE_GAME_CLEARED.iter().map(|&f| vec![h(SAVE_GAME[0]), h(SAVE_GAME[1]), f]))
            .collect();
        for path in fields {
            if let (Some((old, new)), true) = (c.flags.write(&path, 0.0), c.log) {
                if old != new {
                    println!("flag {} {old} -> {new} (FUN_000846b0: the save-game cash cleared)", c.path_name(&path));
                }
            }
        }
        // FUN_00089ea0 / FUN_00081d10: a fresh mission's squad store is cleared and refilled from
        // the save (empty here); the placements' inventories fill it (play_inventory.rs `start`).
        // A later zone keeps the saved store, which `start` restores and `save_squad` writes.
        let inv_count = [SQUAD_INV.as_slice(), &[h("item-count")]].concat();
        c.reset(&inv_count, "FUN_00089ea0: the saved squad store cleared");
        for n in 1..=SQUAD_ITEMS {
            let item = [SQUAD_INV.as_slice(), &[h(&format!("item-{n}"))]].concat();
            c.reset(&[item.as_slice(), &[h("archetype")]].concat(), "FUN_00089ea0: the saved squad store cleared");
            c.reset(&[item.as_slice(), &[h("amount")]].concat(), "FUN_00089ea0: the saved squad store cleared");
        }
        // FUN_00084230: the zone's squad members alive (+0xec), then the extras in the places of
        // those it lacks (+0xf0), alive if a player controls them (the leader at a mission's first
        // zone, so the tutorial's V-squad join through their spawns and m01_a's start-marine spawns
        // are taken away)
        let present: Vec<u32> = match mission {
            Some((_, zone)) => game.missions.squad.iter().copied().filter(|k| !zone.unavailable.contains(k) && game.character_type(*k).is_some()).collect(),
            None => vec![],
        };
        if c.log {
            let names = |l: &[u32]| l.iter().map(|&k| c.type_name(k)).collect::<Vec<_>>().join(", ");
            println!("campaign squad {}; extras {}; zone {} lacks {}", names(&game.missions.squad), names(&game.missions.extras), current.0,
                     mission.map_or(String::new(), |(_, z)| names(&z.unavailable)));
        }
        let controlled = c.player_kind;
        let fills: Vec<(u32, bool)> = present.iter().map(|&k| (k, true))
            .chain(extras.iter().map(|&k| (k, k == controlled))).collect();
        for (n, (kind, alive)) in (1..=SLOTS).zip(fills) {
            let why = format!("FUN_00084230: slot {n}, {}", c.type_name(kind));
            // (the type's name in an int record, as its bits: `slot_of` reads it back)
            c.write_int(&Campaign::slot(n, h("archetype")), kind as i32, &why);
            c.write(&Campaign::slot(n, H_MEMBER), if alive { 1.0 } else { 0.0 }, &why, 0.0);
            c.write(&Campaign::slot(n, CURRENT_WEAPON), 0.0, &why, 0.0);
        }
    }
    // FUN_0012f440: the level's characters set up as it loads (each placed one; and the demo's
    // squad members in the world, the session's own), a squad type's member flag 1
    for o in level.objects.iter().filter(|o| o.tag == h("character-object") && squad_type(o.kind)) {
        c.set_member(o.kind, true, &format!("FUN_0012f440: placed {} set up", c.path_name(&[o.name])), 0.0);
    }
    for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.stand_in && u.in_squad() && squad_type(u.kind)) {
        c.set_member(u.kind, true, &format!("FUN_0012f440: the squad's {} set up", unit_name(u)), 0.0);
    }
    // FUN_00209890: each spawn-trigger with h_0fa4f510 whose template is a squad-type character,
    // linked in the file's order
    for t in &level.triggers {
        let Class::Spawn { template, member_check: true, .. } = t.class else { continue };
        let Some(o) = level.objects.iter().find(|o| o.name == template && o.tag == h("character-object")).filter(|o| squad_type(o.kind)) else { continue };
        let kept = c.in_squad(o.kind);
        let why = format!("FUN_00209890: spawn-trigger h_{:08x}'s template {}, {} the squad", t.name, c.path_name(&[template]),
                          if kept { "in" } else { "not in" });
        c.set_member(o.kind, kept, &why, 0.0);
    }
    // test hook: BF_FLAG_SET
    if let Ok(v) = std::env::var("BF_FLAG_SET") {
        for item in v.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let Some((path, value)) = item.rsplit_once('=') else { continue };
            let path: Vec<u32> = path.split('/').map(str::trim).filter(|s| !s.is_empty())
                .map(|p| p.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok()).unwrap_or_else(|| h(p))).collect();
            let v = match value.trim() { "true" => Some(1.0), "false" => Some(0.0), s => s.parse::<f32>().ok() };
            match v {
                Some(v) => {
                    let r = c.flags.write(&path, v);
                    println!("BF_FLAG_SET: {} {}", c.path_name(&path), r.map_or("isn't a flag: nothing written".to_string(), |(o, n)| format!("{o} -> {n}")));
                }
                None => println!("BF_FLAG_SET: {item}: the value isn't a number or true / false"),
            }
        }
    }
    if c.log {
        for n in 1..=SLOTS {
            let kind = c.flags.value(&Campaign::slot(n, h("archetype"))).map_or(0, |v| v.as_int() as u32);
            let alive = c.flags.value(&Campaign::slot(n, H_MEMBER)).is_some_and(|v| v.as_bool());
            if kind != 0 {
                println!("save-game slot {n}: {}, {}", c.type_name(kind), if alive { "alive" } else { "not alive" });
            }
        }
        let mut members: Vec<String> = c.flags.records(&[]).into_iter().filter(|(p, _, _)| p.len() == 2 && p[1] == H_MEMBER)
            .map(|(p, v, _)| format!("{} {}", c.type_name(p[0]), v.as_int())).collect();
        members.sort();
        println!("member flags: {}", members.join(", "));
        for o in &c.objectives {
            let state = c.flags.value(&[o.path.as_slice(), &[h("state")]].concat());
            let enabled = c.flags.value(&[o.path.as_slice(), &[h("enabled")]].concat());
            println!("objective {} ({}, ${}): enabled {}, state {}", c.path_name(&o.path), if o.primary { "primary" } else { "secondary" }, o.cash,
                     enabled.map_or("-".into(), |v| v.to_string()), state.map_or("-".into(), |v| v.to_string()));
        }
        if std::env::var("BF_FLAG_LOG").is_ok_and(|v| v == "all") {
            for (p, v, d) in c.flags.records(&[]) {
                println!("  {} = {v} (default {d})", c.path_name(&p));
            }
        }
    }
}

/// Restores the squad's carried state at a later zone's start (FUN_00129080, after `begin_level`
/// and `setup` built the level's members from its spawns), and the last played character at a
/// campaign's START/RESUME and every zone (Reloaded's own: the original game has no `last_character`
/// campaign flag, its player slots being runtime state). The saved `last_character` is put in
/// control when it is in this level's squad and its saved slot is alive (swapped into `Player`);
/// otherwise the level leader stays (or, on a carried level whose controlled member is dead in the
/// save, a living squad member takes control, as before). A joinable extra marine whose fresh
/// save-game slot isn't alive yet also waits for its spawn trigger's join. On a level that continues its mission
/// (`Campaign::carried`), a member whose save-game slot is dead is taken out: out of the squad, so
/// its spawn-trigger makes nothing (Reloaded's own handover when it was the controlled character;
/// FUN_00129080 removes a dead member but doesn't say who takes control). A member whose slot is
/// alive with a current weapon (`SavedMember::restored`) gets its saved weapons on `enemy.weapons`
/// (so `spawn_unit` builds those guns; none if both keys are 0), its clips, weapon slot, hit points
/// and inventory selection in `CarrySpawn`; `spawn_unit` puts them on its body and
/// `play_inventory.rs` restores the squad store and skips its placement's inventory. A member with
/// current-weapon 0 keeps its placement's inventory (FUN_00129080's fresh path). Logged with
/// BF_FLAG_LOG.
fn saved_alive(c: &Campaign, u: &Player) -> bool {
    c.saved_member(u.kind).is_none_or(|m| m.alive)
}

pub fn restore_squad(mut campaign: ResMut<Campaign>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let c = &mut *campaign;
    let campaign_mode = c.in_mission && c.save.is_some();
    // (Reloaded's own: the campaign's last played character takes control again when it is there
    // and alive in this level's squad; one that joins later (a marine's spawn trigger) waits for
    // its join; an unavailable or dead one leaves the level's leader in place. BF_CHARACTER, the
    // test hook, still wins.)
    if campaign_mode && std::env::var_os("BF_CHARACTER").is_none() {
        if let Some(kind) = c.last_character.filter(|&kind| kind != player.kind) {
            if let Some(i) = squad.0.iter().position(|m| m.kind == kind && !m.dead && saved_alive(c, m)) {
                let previous = player.kind;
                std::mem::swap(&mut *player, &mut squad.0[i]);
                c.pending_character = None;
                c.pending_from = 0;
                if c.log {
                    println!("flags: the last played {} takes control from {} (Reloaded's own)",
                             c.type_name(player.kind), c.type_name(previous));
                }
            } else {
                let saved = c.saved_member(kind);
                let waitable = saved.as_ref().is_none_or(|m| m.alive)
                    || (c.joinable.contains(&kind) && saved.as_ref().is_some_and(|m| !m.alive && m.current == 0));
                if waitable {
                    c.pending_character = Some(kind);
                    c.pending_from = player.kind;
                    if c.log {
                        println!("flags: the last played {} isn't in this level's squad yet: waiting for its join (Reloaded's own)",
                                 c.type_name(kind));
                    }
                } else {
                    c.pending_character = None;
                    c.pending_from = 0;
                }
            }
        } else {
            c.pending_character = None;
            c.pending_from = 0;
        }
    }
    if c.carried {
        if c.saved_member(player.kind).is_some_and(|m| !m.alive) {
            if let Some(i) = squad.0.iter().position(|m| saved_alive(c, m)) {
                let dead = player.kind;
                let mut other = squad.0.remove(i);
                std::mem::swap(&mut *player, &mut other);
                if c.log {
                    println!("flags: the controlled {} is dead in the save: taken out, {} takes control (Reloaded's own)",
                             c.type_name(dead), c.type_name(player.kind));
                }
            }
        }
        let removed: Vec<u32> = squad.0.iter().filter(|m| !saved_alive(c, m)).map(|m| m.kind).collect();
        squad.0.retain(|m| saved_alive(c, m));
        for kind in removed {
            if c.log {
                println!("flags: {} is dead in the save: taken out of the squad (FUN_00129080)", c.type_name(kind));
            }
        }
        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            let Some(s) = c.saved_member(u.kind) else { continue };
            if !s.restored {
                continue;
            }
            // (the gun slots keep their places: slot 0 stays empty while slot 1's gun and clip are
            // kept, and `spawn_unit` makes an empty stand-in for a gap)
            let asked = (s.current - 1).clamp(0, 1) as usize;
            let weapon = if s.weapons[asked] != 0 { asked } else { [0, 1].into_iter().find(|&i| s.weapons[i] != 0).unwrap_or(0) };
            u.enemy.weapons = Some(if s.weapons.iter().any(|&w| w != 0) { s.weapons.to_vec() } else { vec![] });
            u.carry = Some(CarrySpawn { clips: s.clips, weapon, health: s.health, item: s.item });
            if c.log {
                println!("flags: {} restored (FUN_00129080): weapon slot {}, clip {:?}, hit points {:.0}, selection {:?}",
                         c.type_name(u.kind), weapon + 1, s.clips, s.health, s.item);
            }
        }
    }
    if campaign_mode {
        if c.pending_character.is_some() {
            c.player_kind = player.kind;
        } else {
            c.controlled(player.kind);
        }
    }
}

/// Each frame after the characters' update: a character that has died (its +0x144(1)) or come
/// back to life (+0x144(0)): FUN_00112830 sets a squad type's member flag to whether it lives,
/// and at a death FUN_00157070 pays its type's award. Characters are told apart by `Who`; one
/// seen for the first time is only noted. First, on every map, the player's stats take the
/// frame's counts and time (`stats::pass`, #214).
pub(crate) fn deaths(mut campaign: ResMut<Campaign>, game: Res<GameData>, player: Res<Player>, squad: Res<Squad>,
                     mut stats: ResMut<super::stats::Stats>, time: Res<Time>) {
    super::stats::pass(&mut stats, &game.0, &player, &squad, frame_dt(&time));
    let c = &mut *campaign;
    if !c.in_mission {
        return;
    }
    // (Reloaded's own: the campaign's last played character follows control each frame, except a
    // joined extra marine (the tutorial's V-squad), which leaves the mission's leader; a saved
    // character waiting for its join stays the last played one until it takes control or the
    // player switches to another)
    if c.save.is_some() {
        if let Some(target) = c.pending_character {
            if player.kind == target || player.kind != c.pending_from {
                c.controlled(player.kind);
            } else {
                c.player_kind = player.kind;
            }
        } else {
            c.controlled(player.kind);
        }
    } else {
        c.player_kind = player.kind;
    }
    for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.stand_in) {
        let was = c.seen.insert(u.who(), u.dead);
        if was.is_none_or(|d| d == u.dead) {
            continue;
        }
        let t = player.sim_time;
        // FUN_00115d50: a death of the campaign squad's (its record: the demo's squad and the
        // marines that joined it) counts in the record's +0x20, "Operatives Lost", unless a
        // cutscene has the world
        if u.dead && c.in_squad_record(&game.0, u) && !script::in_cutscene() {
            c.cash.lost += 1;
            if c.cash_log {
                println!("t {t:.2}: operatives lost {} ({} died)", c.cash.lost, unit_name(u));
            }
        }
        let Some(ty) = game.0.character_type(u.kind) else { continue };
        if ty.player_type {
            let why = format!("FUN_00112830: {} {}", unit_name(u), if u.dead { "died" } else { "came back" });
            c.set_member(u.kind, !u.dead, &why, t);
        }
        if u.dead {
            award(c, &game.0, u, player.who(), t);
        }
    }
}

/// The cash key of a death's award (FUN_00157070 0x1571f7: `mov eax, [esi+8]`, `xor edi, edi`,
/// `cmp eax, 2` at 0x1571fc): with the award's kind (h_e925f48b) 2 the dead is handed to
/// FUN_0005c730, which keys the record by its type's display name (`name`, h_1ac9db24 "NO NICE
/// NAME" when it has none, FUN_00154a20); any other kind hands it none, and FUN_0005c730 adds the
/// amount to the unnamed totals by its sign (the null key, `Cash::add`: it counts in the cash in all
/// and the end screen's awards and penalties, but has no line of its own). The cash display's
/// popup is the same either way (FUN_0005c730 shows it after both branches).
fn award_key(kind: i64, name: u32) -> u32 {
    if kind != 2 {
        0
    } else if name != 0 {
        name
    } else {
        NO_NICE_NAME
    }
}

/// FUN_00157070 at a character's death, in a campaign: its type's award (`Award`) x (its max
/// hit points with h_ffc62853) x 1 + 0.1 x the difficulty, keyed by the type's display name when
/// its award kind is 2, else unnamed (`award_key`), to the campaign squad (h_f61ecbaf: whoever killed it) and, for one on the squad's side, to its
/// own squad (h_199ff965). Both are the same record here.
///
/// Each share also goes to the player's cash display (`Campaign::show`), as FUN_0005c730 does it:
/// the first with the hit's attacker (0x157233 passes the character that dealt the killing hit,
/// `Player::killer`, or none), so it is the player's own when that character is the one
/// `controlled` and another's when it is anyone else (an AI squad member, an enemy, nobody); the
/// second with no attacker (0x157243 pushes 0), so always another's: a squad member's death
/// penalty shows in the dark red of another's loss, the controlled character's own death too.
/// That rule is the code's. The footage agrees where it shows a penalty: the Friendly Fire 2 and
/// Sonic Grenade videos' "3000", and #145's take15, which is a staged `!hit hawk 9999` on the
/// controlled Hawk, with no attacker, so it can't tell the second share's rule from the first's.
fn award(c: &mut Campaign, game: &Game, u: &Player, controlled: Who, t: f32) {
    let Some(ty) = game.character_type(u.kind) else { return };
    let a = ty.award;
    if a.amount == 0.0 || !(a.to_squad || a.to_own) {
        return;
    }
    let base = if a.per_damage { a.amount * u.max_health } else { a.amount };
    let amount = base * c.cash_scale();
    let key = award_key(a.kind, ty.label);
    // (the killer for the log: an explosion chain's is whoever set off its first object, #492)
    let by = u.killer.map_or_else(|| "nobody".to_string(), |w| who_name(w, game));
    let what = format!("{} died, killed by {by}: {} x {:.2}", unit_name(u), a.amount, c.cash_scale());
    if a.to_squad {
        c.add_cash(key, amount, &format!("FUN_00157070: {what}, to the squad"), t);
        c.show(amount, u.killer == Some(controlled), t);
    }
    if a.to_own && u.team == SQUAD_SIDE && !damage::hostile(u.team, u.team) {
        c.add_cash(key, amount, &format!("FUN_00157070: {what}, to its own squad"), t);
        c.show(amount, false, t);
    }
}

/// FUN_00157070 at an object's death, in a campaign (a turret's, from its handler 0x22a450, #475:
/// play_turrets.rs): its type's award (`ObjectType::award`, `kill-reward`) x 1 + 0.1 x the
/// difficulty, to the campaign squad (h_f61ecbaf). It is keyed by the type's display name only
/// for award kind 2 (`award_key`); a turret's is 1, so it is unnamed and has no "Turret" line on
/// the end screen (#491). FUN_00157070 reads the hit's attacker (the damage record's +0x14, kept
/// only when its object type is 3, a character: 0x15707d-0x15709f) but in a campaign pays the
/// mode's squad record (mode+0x1c, 0x1570b1-0x1570bf) whoever it is, even none; the attacker only
/// picks whose cash display shows it and has them remark on it (FUN_0005c730, FUN_00140a60).
/// So the first share's popup (0x157233) is the player's own when `killer`, the character the
/// object kept as its killer (play_scenery.rs `Scenery::killer`, #492), is the one `controlled`,
/// and another's (pale) for an AI squad member's kill, an enemy's, a turret's bolt's (its record
/// names the turret, dropped as no character) and a kill by nobody: #233's take24, the AI squad's
/// turret kill, is a pale "+ 600". Outside a campaign, where the demo pays nothing, it pays the
/// attacker's squad record (the record's +0x1c's +0x28, the attacking player's slot's squad, else
/// the attacking character's +0x59c) and nothing when there is none. With h_ffc62853
/// (type+0x128) the amount is x the dead object's +0x50, its full hit points: no turret type sets
/// it, so it isn't applied here. The second share (h_199ff965) is for a dead character on the
/// squad's side; an object isn't one. The human turret's 1000, the Shrike ones' 1500, m03_b's 0
/// (todo/233 leads2 §4.1). `what` names the object for the log.
pub(crate) fn object_award(c: &mut Campaign, game: &Game, kind: u32, killer: Option<Who>, controlled: Who, what: &str, t: f32) {
    if !c.in_mission {
        return;
    }
    let Some(ty) = game.object_types.get(&kind) else { return };
    let a = ty.award;
    if a.amount == 0.0 || !a.to_squad {
        return;
    }
    let amount = a.amount * c.cash_scale();
    let key = award_key(a.kind, ty.display);
    let by = killer.map_or_else(|| "nobody".to_string(), |w| who_name(w, game));
    c.add_cash(key, amount, &format!("FUN_00157070: {what} destroyed by {by}: {} x {:.2}, to the squad", a.amount, c.cash_scale()), t);
    // (the cash display too, with the hit's attacker, FUN_0005c730: the player's own when his
    // character killed the object)
    c.show(amount, killer == Some(controlled), t);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The save-game slots and the squad store's empty records (default-gameflags' shape), for the
    /// tests of the slots' reads and `restore_squad`.
    fn flags_tree() -> GameFlags {
        use bf_viewer::bf::bxml::{Element, Value};
        let int = |name: u32| Element { name, attrs: vec![(h("default"), Value::Int(0)), (h("value"), Value::Int(0))], ..Default::default() };
        let boolean = |name: u32| Element { name, attrs: vec![(h("default"), Value::Bool(false)), (h("value"), Value::Bool(false))], ..Default::default() };
        let slot = |n: usize| Element {
            name: h(&format!("character-{n}")),
            children: vec![int(h("archetype")), boolean(H_MEMBER), int(WEAPON_ONE), int(WEAPON_ONE_CLIP), int(WEAPON_TWO), int(WEAPON_TWO_CLIP),
                           int(CURRENT_WEAPON), int(HIT_POINTS), int(SELECT_GROUP), int(SELECT_INDEX)],
            ..Default::default()
        };
        let item = |n: usize| Element { name: h(&format!("item-{n}")), children: vec![int(h("archetype")), int(h("amount"))], ..Default::default() };
        let mut inventory = vec![int(h("item-count"))];
        inventory.extend((1..=SQUAD_ITEMS).map(item));
        let root = Element {
            name: h("gameflags-file"),
            children: vec![Element {
                name: h("campaign"),
                children: vec![Element {
                    name: h("save-game"),
                    children: vec![slot(1), slot(2), slot(3), slot(4),
                        Element { name: h("squad"), children: vec![Element { name: h("inventory"), children: inventory, ..Default::default() }], ..Default::default() }],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        GameFlags::from_root(&root)
    }

    /// Only kind 2 keys the record by the type's name (FUN_00157070 at 0x1571fc); kind 1 (the
    /// turret records) and the rest go to the unnamed totals, the null key.
    #[test]
    fn only_award_kind_2_is_keyed() {
        assert_eq!(award_key(2, 0x1E0E_7531), 0x1E0E_7531);
        assert_eq!(award_key(2, 0), NO_NICE_NAME);
        assert_eq!(award_key(1, 0x1E0E_7531), 0);
        assert_eq!(award_key(0, 0x1E0E_7531), 0);
    }

    /// A mission's result (#742): the earned cash clamped to the max, the max kept, the current
    /// difficulty's completed and all-cash bits, the DNA and the no-loss bits; a worse run leaves
    /// the best, and a medal once earned stays.
    #[test]
    fn a_mission_result_keeps_the_best_and_medals() {
        let mut campaign = Campaign::default();
        fn bit(c: &Campaign, n: usize) -> bool {
            c.flags.value(&mission_result_path(h("m02"), &[MEDALS, MEDAL_BITS[n]])).is_some_and(|v| v.as_bool())
        }
        campaign.record_mission_results(h("m02"), 50, 100, 0, true, true, 0.0);
        assert_eq!(campaign.flags.value(&mission_result_path(h("m02"), &[BEST_SCORE])).map(|v| v.as_int()), Some(50));
        assert_eq!(campaign.flags.value(&mission_result_path(h("m02"), &[MAX_SCORE])).map(|v| v.as_int()), Some(100));
        assert_eq!((bit(&campaign, 0), bit(&campaign, 1), bit(&campaign, 2)), (false, true, false), "HARD completed");
        assert_eq!((bit(&campaign, 3), bit(&campaign, 4), bit(&campaign, 5)), (false, false, false), "50 of 100 isn't all-cash");
        assert!(bit(&campaign, 6) && bit(&campaign, 7), "DNA and no-loss");
        campaign.record_mission_results(h("m02"), 40, 100, -4, false, false, 0.0);
        assert_eq!(campaign.flags.value(&mission_result_path(h("m02"), &[BEST_SCORE])).map(|v| v.as_int()), Some(50), "a worse run leaves the best");
        assert!(bit(&campaign, 0), "STANDARD's completed bit is added; HARD's stays");
        assert!(bit(&campaign, 1) && bit(&campaign, 6) && bit(&campaign, 7), "earned medals stay");
        campaign.record_mission_results(h("m02"), 120, 100, 4, false, false, 0.0);
        assert_eq!(campaign.flags.value(&mission_result_path(h("m02"), &[BEST_SCORE])).map(|v| v.as_int()), Some(100), "the earned cash is clamped to the max");
        assert!(bit(&campaign, 2) && bit(&campaign, 5), "BRUTAL completed and all-cash");
        // (a negative best: the end screen's cash can be below 0, take05's -$3000; no clamp to 0)
        let m03 = mission_result_path(h("m03"), &[BEST_SCORE]);
        campaign.flags.ensure(&m03, FlagValue::Int(0));
        campaign.flags.set(&m03, FlagValue::Int(-200));
        campaign.record_mission_results(h("m03"), -100, 100, -4, false, false, 0.0);
        assert_eq!(campaign.flags.value(&m03).map(|v| v.as_int()), Some(-100), "a negative run can improve a negative best");
    }

    /// The save-game slots and the squad store's records: `saved_member` reads the game's fields
    /// (alive, weapons, clips, current weapon, hit points, selection), a dead slot is not restored
    /// and has no selection, and `saved_items` reads only `item-count` items in order.
    #[test]
    fn saved_members_and_items_read_the_slots() {
        let mut c = Campaign { flags: flags_tree(), ..Default::default() };
        let (tex, hawk) = (0x1111_2222u32, 0x3333_4444u32);
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 2, h("archetype"), tex as i32);
        set(&mut c, 2, H_MEMBER, 1);
        set(&mut c, 2, WEAPON_ONE, 0xAAAA_0001u32 as i32);
        set(&mut c, 2, WEAPON_ONE_CLIP, 17);
        set(&mut c, 2, WEAPON_TWO, 0xAAAA_0002u32 as i32);
        set(&mut c, 2, WEAPON_TWO_CLIP, 4);
        set(&mut c, 2, CURRENT_WEAPON, 2);
        set(&mut c, 2, HIT_POINTS, 73);
        set(&mut c, 2, SELECT_GROUP, 6);
        set(&mut c, 2, SELECT_INDEX, 0);
        let m = c.saved_member(tex).expect("tex's slot");
        assert!(m.alive && m.restored);
        assert_eq!(m.weapons, [0xAAAA_0001, 0xAAAA_0002]);
        assert_eq!(m.clips, [17, 4]);
        assert_eq!((m.current, m.health, m.item), (2, 73.0, Some((6, 0))));
        assert!(c.saved_member(hawk).is_none(), "no slot of hawk's type");
        set(&mut c, 3, h("archetype"), hawk as i32);
        set(&mut c, 3, CURRENT_WEAPON, 1);
        let dead = c.saved_member(hawk).expect("hawk's slot");
        assert!(!dead.alive && !dead.restored && dead.item.is_none(), "a dead slot isn't restored");
        let inv = SQUAD_INV;
        c.flags.write_int(&[inv.as_slice(), &[h("item-count")]].concat(), 2);
        for (n, kind, amount) in [(1, 0xEE0C_4C1Eu32, 200), (2, 0x1143_3446, 1), (3, 0x9999_9999, 9)] {
            let item = [inv.as_slice(), &[h(&format!("item-{n}"))]].concat();
            c.flags.write_int(&[item.as_slice(), &[h("archetype")]].concat(), kind as i32);
            c.flags.write_int(&[item.as_slice(), &[h("amount")]].concat(), amount);
        }
        assert_eq!(c.saved_items(), vec![(0xEE0C_4C1E, 200), (0x1143_3446, 1)], "item-count bounds the store");
    }

    /// A later zone's restore (FUN_00129080): the controlled member dead in the save is swapped
    /// with a living squadmate (Reloaded's own handover) and dropped from the squad; the living
    /// member gets its saved weapons, clips, current weapon slot, hit points and selection.
    #[test]
    fn restore_squad_brings_back_the_carried_state() {
        let (hawk, tex) = (squad_type(2), squad_type(3));
        let mut c = Campaign { flags: flags_tree(), carried: true, ..Default::default() };
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), hawk as i32);
        set(&mut c, 1, H_MEMBER, 0);
        set(&mut c, 1, CURRENT_WEAPON, 1);
        set(&mut c, 2, h("archetype"), tex as i32);
        set(&mut c, 2, H_MEMBER, 1);
        set(&mut c, 2, WEAPON_ONE, 0xAAAA_0001u32 as i32);
        set(&mut c, 2, WEAPON_ONE_CLIP, 13);
        set(&mut c, 2, WEAPON_TWO, 0xAAAA_0002u32 as i32);
        set(&mut c, 2, WEAPON_TWO_CLIP, 4);
        set(&mut c, 2, CURRENT_WEAPON, 2);
        set(&mut c, 2, HIT_POINTS, 57);
        set(&mut c, 2, SELECT_GROUP, 6);
        set(&mut c, 2, SELECT_INDEX, 0);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(2));
        world.insert_resource(Squad(vec![Player::new(3)]));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(restore_squad).expect("restore_squad");
        let p = world.resource::<Player>();
        assert_eq!(p.kind, tex, "the living squadmate takes control");
        assert_eq!(p.enemy.weapons, Some(vec![0xAAAA_0001, 0xAAAA_0002]));
        let carry = p.carry.expect("the carried state");
        assert_eq!(carry.clips, [13, 4]);
        assert_eq!((carry.weapon, carry.health, carry.item), (1, 57.0, Some((6, 0))));
        assert!(world.resource::<Squad>().0.is_empty(), "the dead member is dropped from the squad");
    }

    /// A saved slot with weapon-one 0 and weapon-two a gun keeps the gun in slot 2 and its clip
    /// (the place is kept, not moved to slot 1).
    #[test]
    fn restore_squad_keeps_an_empty_weapon_slot() {
        let tex = squad_type(3);
        let mut c = Campaign { flags: flags_tree(), carried: true, ..Default::default() };
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), tex as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 1, WEAPON_TWO, 0xAAAA_0002u32 as i32);
        set(&mut c, 1, WEAPON_TWO_CLIP, 7);
        set(&mut c, 1, CURRENT_WEAPON, 2);
        set(&mut c, 1, HIT_POINTS, 50);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(2));
        world.insert_resource(Squad(vec![Player::new(3)]));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(restore_squad).expect("restore_squad");
        let m = &world.resource::<Squad>().0[0];
        assert_eq!(m.enemy.weapons, Some(vec![0, 0xAAAA_0002]));
        let carry = m.carry.expect("the carried state");
        assert_eq!((carry.clips, carry.weapon), ([0, 7], 1));
    }

    /// A living member whose saved slot has current-weapon above 0 but no saved guns still
    /// restores its hit points and selection, with no guns (its placement's inventory skipped).
    #[test]
    fn restore_squad_keeps_health_and_selection_without_guns() {
        let tex = squad_type(3);
        let mut c = Campaign { flags: flags_tree(), carried: true, ..Default::default() };
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), tex as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 1, CURRENT_WEAPON, 1);
        set(&mut c, 1, HIT_POINTS, 42);
        set(&mut c, 1, SELECT_GROUP, 6);
        set(&mut c, 1, SELECT_INDEX, 0);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(2));
        world.insert_resource(Squad(vec![Player::new(3)]));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(restore_squad).expect("restore_squad");
        let tex_member = &world.resource::<Squad>().0[0];
        assert_eq!(tex_member.enemy.weapons, Some(vec![]));
        let carry = tex_member.carry.expect("the carried state");
        assert_eq!((carry.weapon, carry.health, carry.item), (0, 42.0, Some((6, 0))));
    }

    /// Reloaded's own last character: a campaign's START/RESUME or next zone puts the saved
    /// character in control when it is in the level's squad (even on a mission's first zone, not
    /// carried); the leader swapped into the squad keeps its place, and the campaign records it.
    #[test]
    fn restore_squad_puts_the_last_played_character_in_control() {
        let (hawk, tex) = (squad_type(2), squad_type(3));
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(hawk), ..Default::default() };
        c.save = Some("C1".into());
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(2), Player::new(0)]));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(restore_squad).expect("restore_squad");
        let p = world.resource::<Player>();
        assert_eq!((p.kind, p.character), (hawk, 2), "the saved last played character takes control");
        let squad = world.resource::<Squad>();
        assert_eq!(squad.0.len(), 2);
        assert_eq!((squad.0[0].kind, squad.0[0].character), (tex, 3), "the leader takes its squad place");
        let c = world.resource::<Campaign>();
        assert_eq!((c.player_kind, c.last_character), (hawk, Some(hawk)));
    }

    /// A carried zone's restore puts the last played character in control and gives it its saved
    /// weapons, clips, hit points and selection from its slot.
    #[test]
    fn restore_squad_restores_the_last_played_character_state_next_zone() {
        let (hawk, tex) = (squad_type(2), squad_type(3));
        let mut c = Campaign { flags: flags_tree(), carried: true, in_mission: true, last_character: Some(hawk), ..Default::default() };
        c.save = Some("C1".into());
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), hawk as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 1, WEAPON_ONE, 0xAAAA_0001u32 as i32);
        set(&mut c, 1, WEAPON_ONE_CLIP, 9);
        set(&mut c, 1, CURRENT_WEAPON, 1);
        set(&mut c, 1, HIT_POINTS, 42);
        set(&mut c, 2, h("archetype"), tex as i32);
        set(&mut c, 2, H_MEMBER, 1);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(2)]));
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(restore_squad).expect("restore_squad");
        let p = world.resource::<Player>();
        assert_eq!(p.kind, hawk, "the last played character leads the next zone");
        let carry = p.carry.expect("the carried state");
        assert_eq!((carry.health, carry.weapon, carry.clips), (42.0, 0, [9, 0]));
        assert_eq!(world.resource::<Squad>().0[0].kind, tex);
    }

    /// The last played character not in this level's squad, or dead in the save, leaves the
    /// leader in control and the campaign records the character actually played.
    #[test]
    fn restore_squad_leaves_the_leader_when_the_last_played_character_is_unavailable() {
        let (hawk, tex) = (squad_type(2), squad_type(3));
        use bevy::ecs::system::RunSystemOnce;
        // a mission's first zone (not carried) where hawk isn't in its squad: it waits for a join
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(hawk), ..Default::default() };
        c.save = Some("C1".into());
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(0)]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, tex, "the leader stays when hawk is not there");
        assert_eq!(world.resource::<Campaign>().last_character, Some(hawk), "the saved choice waits for its join");
        assert!(world.resource::<Campaign>().awaits_character(hawk));
        // a carried zone where hawk's slot is dead and the leader (tex) is alive
        let mut c = Campaign { flags: flags_tree(), carried: true, in_mission: true, last_character: Some(hawk), ..Default::default() };
        c.save = Some("C1".into());
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), hawk as i32);
        set(&mut c, 1, H_MEMBER, 0);
        set(&mut c, 1, CURRENT_WEAPON, 1);
        set(&mut c, 2, h("archetype"), tex as i32);
        set(&mut c, 2, H_MEMBER, 1);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(2)]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, tex, "a dead last played character doesn't take control");
        assert_eq!(world.resource::<Campaign>().last_character, Some(tex));
        assert!(world.resource::<Squad>().0.is_empty(), "the dead hawk is taken out of the squad");
    }

    /// A saved last played joined marine (not one of the four squad slots) waits for its spawn
    /// trigger's join; when it is in the squad it takes control like any other type, and a
    /// controlled character clears the wait.
    #[test]
    fn restore_squad_waits_for_a_joined_marine_and_restores_it_when_there() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        use bevy::ecs::system::RunSystemOnce;
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(marine), ..Default::default() };
        c.save = Some("C1".into());
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(0)]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, tex);
        assert!(world.resource::<Campaign>().awaits_character(marine), "the marine waits for its join");
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(marine), ..Default::default() };
        c.save = Some("C1".into());
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        let mut joined = Player::new(2);
        joined.kind = marine;
        world.insert_resource(Squad(vec![joined]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, marine, "the joined marine takes control when it is there");
        assert!(!world.resource::<Campaign>().awaits_character(marine));
        let mut c = Campaign::default();
        c.pending_character = Some(marine);
        c.controlled(tex);
        assert_eq!((c.last_character, c.pending_character), (Some(tex), None));
    }

    /// A joinable extra marine whose save-game slot isn't alive yet (the zone's fresh slot) waits
    /// for its spawn trigger's join; a dead extra marine (current-weapon 1) doesn't wait.
    #[test]
    fn restore_squad_waits_for_a_joinable_extra_marine_without_an_alive_slot() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        use bevy::ecs::system::RunSystemOnce;
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(marine), joinable: vec![marine], ..Default::default() };
        c.save = Some("C1".into());
        set(&mut c, 1, h("archetype"), tex as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 2, h("archetype"), marine as i32);
        set(&mut c, 2, H_MEMBER, 0);
        set(&mut c, 2, CURRENT_WEAPON, 0);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(0)]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, tex);
        assert!(world.resource::<Campaign>().awaits_character(marine), "the extra marine waits for its join");
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(marine), joinable: vec![marine], ..Default::default() };
        c.save = Some("C1".into());
        set(&mut c, 1, h("archetype"), tex as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 2, h("archetype"), marine as i32);
        set(&mut c, 2, H_MEMBER, 0);
        set(&mut c, 2, CURRENT_WEAPON, 1);
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        world.insert_resource(Squad(vec![Player::new(0)]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert!(!world.resource::<Campaign>().awaits_character(marine), "a dead extra marine doesn't wait");
    }

    /// A joined extra marine (the tutorial's V-squad) is the controlled character but not the
    /// campaign's last played one: the mission's leader stays, so the next mission starts as tex.
    #[test]
    fn an_extra_marine_does_not_become_the_last_played_character() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        let mut c = Campaign { main_squad: vec![tex], leader: tex, ..Default::default() };
        c.controlled(marine);
        assert_eq!(c.player_kind, marine, "the extra marine is the controlled character");
        assert_eq!(c.last_character, Some(tex), "the campaign keeps the leader as the last played character");
        c.controlled(tex);
        assert_eq!((c.player_kind, c.last_character), (tex, Some(tex)));
    }

    /// A saved extra marine without a join-capable spawn in this level (the tutorial's V-squad in
    /// m01_a) is dropped for the level's leader; a joinable one waits for its join.
    #[test]
    fn a_saved_extra_marine_is_dropped_where_it_cannot_join() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        let mut c = Campaign { last_character: Some(marine), leader: tex, joinable: vec![], ..Default::default() };
        assert_eq!(c.drop_unjoinable_extra(&[marine]), Some(marine));
        assert_eq!(c.last_character, Some(tex), "the leader stays where the extra cannot join");
        let mut c = Campaign { last_character: Some(marine), leader: tex, joinable: vec![marine], ..Default::default() };
        assert_eq!(c.drop_unjoinable_extra(&[marine]), None);
        assert_eq!(c.last_character, Some(marine), "a joinable extra waits for its join");
    }

    /// A saved joined marine restored in the tutorial doesn't stay the campaign's last played
    /// character: the mission's leader does, so the next mission starts as tex.
    #[test]
    fn a_restored_joined_marine_leaves_the_leader_as_the_last_played_character() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        use bevy::ecs::system::RunSystemOnce;
        let mut c = Campaign { flags: flags_tree(), in_mission: true, last_character: Some(marine), main_squad: vec![tex], leader: tex, ..Default::default() };
        c.save = Some("C1".into());
        let mut world = World::new();
        world.insert_resource(c);
        world.insert_resource(Player::new(3));
        let mut joined = Player::new(2);
        joined.kind = marine;
        world.insert_resource(Squad(vec![joined]));
        world.run_system_once(restore_squad).expect("restore_squad");
        assert_eq!(world.resource::<Player>().kind, marine, "the joined marine takes control");
        assert_eq!(world.resource::<Campaign>().last_character, Some(tex), "the campaign keeps the leader as the last played character");
    }

    /// A saved last character isn't counted as controlled before it joins; its alive save-game
    /// slot or the actual controlled type makes it count.
    #[test]
    fn a_saved_last_character_is_not_in_the_squad_before_it_joins() {
        let (tex, marine) = (squad_type(3), 0xA5A5_0001u32);
        let mut c = Campaign { flags: flags_tree(), ..Default::default() };
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 2, h("archetype"), marine as i32);
        set(&mut c, 2, H_MEMBER, 0);
        c.last_character = Some(marine);
        c.player_kind = tex;
        assert!(!c.in_squad(marine), "the saved character doesn't count as controlled before it joins");
        set(&mut c, 2, H_MEMBER, 1);
        assert!(c.in_squad(marine), "its alive slot counts it in the squad");
        set(&mut c, 2, H_MEMBER, 0);
        c.player_kind = marine;
        assert!(c.in_squad(marine), "a player controlling its type counts it in the squad");
    }

    /// FUN_00082160 keeps the saved last character's extra slot, and puts out the other extras.
    #[test]
    fn extras_out_keeps_the_saved_last_character() {
        use bf_viewer::bf::campaign::{Campaign as Missions, Mission, Zone};
        let (marine, other) = (0xA5A5_0001u32, 0xA5A5_0002u32);
        let missions = Missions {
            squad: vec![],
            extras: vec![marine, other],
            missions: vec![Mission { id: h("m00"), zones: vec![Zone { file: "tutorial".into(), unavailable: vec![1, 2] }], day: 1, ..Mission::default() }],
            flags_file: "default-gameflags".into(),
            ..Missions::default()
        };
        let mut c = Campaign { flags: flags_tree(), last_character: Some(marine), ..Default::default() };
        let set = |c: &mut Campaign, n: usize, field: u32, v: i32| { c.flags.write_int(&Campaign::slot(n, field), v); };
        set(&mut c, 1, h("archetype"), marine as i32);
        set(&mut c, 1, H_MEMBER, 1);
        set(&mut c, 2, h("archetype"), other as i32);
        set(&mut c, 2, H_MEMBER, 1);
        c.extras_out(&missions, Some("tutorial"));
        assert!(c.saved_member(marine).is_some_and(|m| m.alive), "the saved last character's slot stays alive");
        assert!(c.saved_member(other).is_some_and(|m| !m.alive), "another extra's slot is put out");
    }

    /// An unnamed amount counts in the record's totals and the cash in all, with no entry.
    #[test]
    fn an_unnamed_award_has_no_entry_but_counts() {
        let mut cash = Cash::default();
        cash.add(award_key(1, 0x1E0E_7531), 600.0);
        cash.add(award_key(2, 0x1E0E_7531), 300.0);
        assert_eq!(cash.awards, 600.0);
        assert_eq!(cash.entries.len(), 1);
        assert_eq!(cash.total(), 900.0);
        cash.add(0, -200.0);
        assert_eq!(cash.penalties, -200.0);
        assert_eq!(cash.entries.len(), 1);
    }
}
