//! Match rules and the match's clock (#420): the time limit, the score limit and the bots the
//! front end's rules page sets and the character and team its join page picks
//! (play_multiplayer_menu.rs `Setup`, `Teams`), carried into the map as `Rules` and run here (the
//! bots are play_bots.rs': a deathmatch's one character per slot since #852, `slot_bots`); and squad
//! deathmatch's rounds (#800): their score, the banner, the intermission and the restart, from the
//! squad deathmatch mode's code (todo/800 leads, spec).
//!
//! The rules page is the game's own since #785 (DEATHMATCH RULES h_f7b53d0d, SQUAD DEATHMATCH RULES
//! h_ff959b89, with the game's values: FUN_000efe40, FUN_000eff50) but for Reloaded's BOTS row
//! (BOT SQUADS before #852); in a local deathmatch with bots the BOTS row opens Reloaded's own BOTS
//! page (#809, #874, play_multiplayer_menu.rs `BotPage`: each bot's character, team and difficulty,
//! `Bot`). What the match does with them:
//!  - **The clock** runs on the real clock while a multiplayer map plays (`match_step`), through
//!    the round banners, and stands while the LOADING cover is up: the squad deathmatch mode's time
//!    limit is wall-clock time from its first update, intermissions included (FUN_00088250:
//!    KeTickCount), and the product owner's decision of #800 takes it so for both modes. Every live
//!    frame counts whole (#929, the product owner's of 2026-12-26: a 10 minute match lasts 10
//!    minutes), from `Time<Real>`: the world's clock, Bevy's `Time<Virtual>`, counts at most 0.25 s of
//!    a long frame, which took a 15 s limit to 16.14 s of wall time under load. The world's steps,
//!    the banners, fades and respawns keep that clock. A single freeze counts 5 s at most
//!    (`LONGEST_FRAME`, the product owner's of 2026-12-26, Reloaded's own rule). **With one
//!    human it stands under the match's menus too**, as the world does: the pause menu, the item list
//!    and squad deathmatch's Squad Command menu (`MATCH_MENUS`). Reloaded's own rule (#881, the product
//!    owner's of 2026-12-20 and 2026-12-22): the game has no one-player deathmatch (its START refuses a
//!    deathmatch with fewer than two ready players, and a squad deathmatch whose players are all one
//!    team: FUN_000f2c60), so no pause of its own ever froze a match it was timing. With two or more
//!    humans those menus leave it running, the game's rule (a pause needs one player: 0x100a90);
//!    Reloaded has one human until #597 / #867 (`humans`). Nothing is kept from one open to the next, so
//!    opening a menu over and over adds up to no drift. Not the game's `Player::sim_time`, whose steps
//!    are capped at 0.1 s where this one counts a long frame whole up to its 5 s. `BF_TEST_HITCH` (`Hitch`) stalls
//!    one frame and logs what each clock made of it. Under `BF_CAPTURE` it counts the
//!    capture's steps instead (`frame_dt`: a 6 s time limit ends at captured frame 91, and the clock
//!    stops while any holder has the frame, the cover too), so the frames of a capture are the same from
//!    run to run (#240). The log has a line as a menu stops it and as it goes on, naming the menu
//!    (`match: the clock stops at <s> s: the item list`), a match that ends or is left under one among
//!    them (`go_on`).
//!  - **A deathmatch of slots** (on an arena, its characters each a slot: play_bots.rs
//!    `slot_bots`, #852) keeps its score, its limit and its end in play_slots.rs (#853): each death
//!    credited to its slots by the game's rules (FUN_00125f40), a colour team's scores added up, the
//!    match over at the top score or the time limit (0x893d0), then the world's end step's 0.5 s fade
//!    to black (`END_FADE`) and `end_match`. Its clock is this module's (`update`).
//!  - **Any other deathmatch's score** is the kills: a character not of the player's side
//!    (`damage::same_side`: another team, `Player::team`, or in a deathmatch any other player on No
//!    Allegiance, whose side 7 is hostile to itself, #852) that was alive at the last frame and isn't
//!    now counts for the player's side whoever fired it, a stand-in, the player's own death never.
//!    `BF_MATCH_KILLS` (the test hook) credits kills at the start, so a score limit can be reached
//!    with no enemy to kill it (in a deathmatch of slots, the player's slot's score and kills). At a
//!    limit that match ends at once (`end_match`).
//!  - **Squad deathmatch's score is rounds won**, a count per team (the mode's +0xb0 / +0xb4): a
//!    round ends on the update a team has nobody alive (FUN_00088a20), the other team is credited
//!    one round (FUN_00088ac0), both when both teams are wiped in the same update (a tie,
//!    0x883df-0x883f0); the kills add nothing (h_f0201e83, "Kill all members of the enemy squad to
//!    score a point!"). The score limit is compared with each team's rounds after the credit
//!    (FUN_00088b40; NO LIMIT never). Then **the banner** (play_round_banner.rs) on that same frame,
//!    with the world's cutscene bit set (FUN_00088840 / FUN_00088770, 0x88880: nobody is hurt, no
//!    gun fires, the AI's included, the player's controls and START are off) and every open menu
//!    closed (0x88899: the pause menu and its settings screen, the Squad Command menu; the item list
//!    closes itself as the controls go). It stays **4.0 s of the game's time** (`BANNER_TIME`,
//!    FUN_000888f0: the update that opens it doesn't count), with no darkening before the cut (the
//!    code's 1.0 s fade restarted on every update of the last 1.2 s never shows: #800 spec §3.1, not
//!    ported). Then either **the next round** (`next_round`, FUN_00088980): the banner gone, both
//!    teams made again where the match's start put them with the sides swapped every other round,
//!    the world swept (`restart_world`: what is left of the fight goes, the map stays as it is), and
//!    a 1.0 s fade from black from that frame (`RESTART_FADE`), the cutscene bit cleared so control
//!    comes back at the cut (0x88a11); or, with a team at the score limit, **the match's end**: the
//!    banner gone and a 0.5 s fade to black from that frame (`END_FADE`, the world's end step
//!    FUN_000e0410), then the results screen (`end_match`; play_results.rs, #217).
//!  - **The time limit** (squad deathmatch) is looked at first in every update (FUN_00088250): once
//!    the clock reaches it the TIME IS UP banner opens, over a round's banner too (a fresh 4.0 s,
//!    counted from that update on), once, and the match ends after it whatever the rounds.
//!  - `BF_MATCH_ROUND` (the test hook, `forced_round`) ends a round at given times of the clock, with
//!    nobody dead, crediting the team it names (team 1 by default, as the game's debug byte 0x469b28
//!    does).
//!
//! Only a map the front end's match screens started has rules (`start_loading` inserts them: a start
//! with `BF_MAP`, the test tools' switches or the map editor plays as it did), and only while a
//! multiplayer map is played (`damage::multiplayer_map`): a mission's map never sees them. Squad
//! deathmatch's rounds need both teams' squads (`Rules::squads`) and the mode not deathmatch; split
//! screen with two humans is blocked (#606 / #609).

use std::collections::HashMap;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::character::Game;

use super::round_banner::{self, Outcome};
use super::*;

/// The rules the front end set for the match about to start (play_menu.rs `start_loading`, from
/// the rules page's and the squad pages' choices). `Default`: an open match with no limit and no character
/// picked (one started any other way).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Rules {
    /// the time limit (s), None for none
    pub time_limit: Option<f32>,
    /// the score limit (deathmatch: kills; squad deathmatch: rounds won by a team), None for none
    pub score_limit: Option<u32>,
    /// the squad slot the player controls (`CHARACTERS` index), None for `start_character`'s own
    pub character: Option<usize>,
    /// the deathmatch character's own type: a game-options character's `archetype`, an `mp_*` type of
    /// mp_common's deathmatch library `dm`, or a Reloaded class's type key (`Class::type_key`:
    /// play.rs `load_match_squads` loads it, `seat_deathmatch_type` seats it), None for the squad
    /// slot's campaign type (a squad deathmatch's member, a mission, a map started with BF_MAP)
    pub character_type: Option<u32>,
    /// the bots the match puts up, 0 for none: in a deathmatch on an arena that many bots, one
    /// character each, the slots after the player's (#852, play_bots.rs `slot_bots`: up to
    /// `play_bots::BOTS_MOST`, each by `bot_list`); on any other multiplayer map that many bot
    /// squads of four (play_bots.rs `spawn`)
    pub bots: usize,
    /// a deathmatch's bots in slot order (bot k, the game's slot k + 1, starts on
    /// `start_point<k>`): each one's character, team and difficulty (`Bot`). A local deathmatch's
    /// from the front end are the BOTS page's rows (#809, play_menu.rs `Menu::rules`: a row whose
    /// difficulty was never changed plays the STANDARD it shows, #874); `BF_BOTS`'s are its entries;
    /// `BF_MATCH`'s are each the default (`Bot::default`). Those past `bots` aren't played
    pub bot_list: [Bot; play_bots::BOTS_MOST],
    /// whether `bots` and `bot_list` are `BF_BOTS`'s (`from_env`): a deathmatch's list, which a map
    /// that isn't a deathmatch on an arena takes as bot squads, saying so (play.rs `begin_play`,
    /// #852's review)
    pub listed: bool,
    /// the team the player joined in a deathmatch: a place in game-options' `<team-color>` list
    /// (`TEAM_COLORS`; the join page's Select Team, `Teams::color`), which its side is
    /// (`damage::deathmatch_side`, #852). None for none: a start with neither the front end's
    /// rules nor `BF_TEAM` nor bots, where the player stays on the squad's team 0 as before #852
    pub color: Option<usize>,
    /// the two teams' squads: each a place in the front end's squad list (play_menu.rs
    /// `Menu::squads`: the game's five, then Reloaded's thirteen; play_bots.rs `team_squad`), the
    /// player's team then the other's; None for no squad (a deathmatch: its join page picks the
    /// single character)
    pub squads: [Option<usize>; 2],
    /// the squad deathmatch team the player joined, 0 for Team 1 and 1 for Team 2 (the join page's
    /// Select Team, play_multiplayer_menu.rs `Teams::team`; `BF_MATCH`'s sixth value): the player's
    /// squad starts on that team's points and the other squad on the other's (play_bots.rs
    /// `start_match`, #798: the game puts member M of team T on `start_point<T><M>`, FUN_000884b0),
    /// the sides swapping each round as before. A deathmatch has none (`color` is its team)
    pub team: usize,
}

/// The deathmatch teams' names in game-options' `<team-color>` order, the join page's Select Team
/// (FUN_000efab0 gives the spinner's words 0 to 3, anything else 4), for `BF_BOTS`, `BF_TEAM` and
/// the log: a place in it is what `Rules::color` and `Bot::color` hold.
pub const TEAM_COLORS: [&str; 5] = ["Blue", "Red", "Green", "Yellow", "No Allegiance"];

/// No Allegiance's place in `TEAM_COLORS` (play_multiplayer_menu.rs `NO_ALLEGIANCE`): each player on
/// it is a team of its own (FUN_000f23a0), its side 7, hostile to everyone (`damage::deathmatch_side`).
pub const NO_ALLEGIANCE: usize = 4;

/// The character a deathmatch bot plays (`Bot::pick`, #852), as play_bots.rs `slot_bots` finds it
/// among those a bot may play (`bot_characters`, the join page's Select Character: game-options'
/// twenty dm characters, Tex first, then Reloaded's own fourteen, the product owner's decision of
/// 2026-12-19).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pick {
    /// one drawn at random from the list's characters that no one else plays (the product owner's
    /// decision of 2026-12-19: all 34; play_bots.rs `pick_bots`, its seed `draw_seed`): the BOTS
    /// page's RANDOM (#809) and where its rows start, Reloaded's own default
    #[default]
    Draw,
    /// the list's character at this place (0 Tex .. 19 Hunter Lord in game-options' order, then
    /// Reloaded's own at Select Character's values, 20 Edward Kingman .. 33 Seer Slave)
    Place(usize),
    /// by a word: `name` is the hash of the word lowercased with its letters and digits alone
    /// ("shrikeheavy" for "Shrike Heavy"), matched against the characters' names; `key` the hash of
    /// the word lowercased as it was given, matched against their types' keys ("mp_tex")
    Named { name: u32, key: u32 },
}

/// The three difficulty levels where game-options has no `<difficulty-settings>` (`levels`): the values
/// the data holds, `easy` -4, `normal` 0, `hard` 4 (game-options-en.xml lines 6-8), as the campaign
/// menus fall back to them (play_campaign_menus.rs `CampaignData::difficulties`).
pub const LEVELS_FALLBACK: [i64; 3] = [-4, 0, 4];

/// The game's three difficulty levels' n, `[easy, normal, hard]`: game-options' `<difficulty-settings>`
/// (`Game::difficulty_settings`, the game options object's +0x50, +0x54, +0x58: FUN_00208bb0,
/// FUN_00106b10), or `LEVELS_FALLBACK` where the data has none.
pub fn levels(game: &Game) -> [i64; 3] {
    game.difficulty_settings.unwrap_or(LEVELS_FALLBACK)
}

/// A deathmatch bot's own difficulty (#809), the BOTS page's third column and `BF_BOTS`' third field:
/// the game's three levels in SELECT DIFFICULTY's order and words (FUN_000f13c0's buttons h_087c40bb,
/// h_e4969005 and h_10839388, labelled STANDARD h_f7567dbb, HARD h_eafe233e and BRUTAL h_efa9ae88: the
/// product owner's decision of 2026-12-20), each the n of game-options' `<difficulty-settings>` in its
/// place (`levels`: `easy` -4, `normal` 0, `hard` 4), as SELECT DIFFICULTY stores them. A bot's n reaches
/// its accuracy alone (FUN_00024ae0, the AI's only reader of the difficulty: play_brain.rs `accuracy_at`),
/// never the damage step, which keeps the match's (`damage::Difficulty`: 0x125600 steps a hit by its
/// victim's team, so a bot's own n there would step the colours and No Allegiance opposite ways).
/// `Default` is STANDARD, n -4: what the BOTS page shows, and `Menu::rules` plays, for a row never
/// changed (the product owner's choice on #874: untouched bots aim worse than at the match's own n 0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BotDifficulty {
    /// STANDARD (h_f7567dbb, "For the novice"): the data's `easy`, n -4
    #[default]
    Standard,
    /// HARD (h_eafe233e): the data's `normal`, n 0
    Hard,
    /// BRUTAL (h_efa9ae88): the data's `hard`, n 4
    Brutal,
}

impl BotDifficulty {
    /// The three in SELECT DIFFICULTY's order (FUN_000f13c0's buttons, top to bottom): the BOTS page's
    /// spinner steps through them in this order.
    pub const ALL: [Self; 3] = [Self::Standard, Self::Hard, Self::Brutal];

    /// Its place in `ALL` and in `levels` (`[easy, normal, hard]`): 0, 1 or 2.
    pub fn place(self) -> usize {
        match self {
            Self::Standard => 0,
            Self::Hard => 1,
            Self::Brutal => 2,
        }
    }

    /// Its word's id in the string table: SELECT DIFFICULTY's labels (STANDARD h_f7567dbb, HARD
    /// h_eafe233e, BRUTAL h_efa9ae88), which the BOTS page shows.
    pub fn word_id(self) -> u32 {
        [0xF756_7DBB, 0xEAFE_233E, 0xEFA9_AE88][self.place()]
    }

    /// Its word as the English string table has it (`word_id`'s), for the log and where the data lacks
    /// the string.
    pub fn label(self) -> &'static str {
        ["STANDARD", "HARD", "BRUTAL"][self.place()]
    }

    /// The name of its level in the data (game-options' `<difficulty-settings>` attributes `easy`,
    /// `normal` and `hard`), for the log: a bot's HARD is the data's `normal`.
    pub fn data_name(self) -> &'static str {
        ["easy", "normal", "hard"][self.place()]
    }

    /// Its n among `levels` (`[easy, normal, hard]`, the data's or `LEVELS_FALLBACK`).
    pub fn n(self, levels: [i64; 3]) -> i64 {
        levels[self.place()]
    }

    /// `BF_BOTS`' third field (`parse_bots`): the menu's word, standard, hard or brutal in any case
    /// (`BF_DIFFICULTY`'s words: hard is HARD, n 0, not the data's `hard`), or the data's n of a level,
    /// -4, 0 or 4 (`LEVELS_FALLBACK`). None for anything else, the data's `easy` and `normal` too.
    fn parse(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        if let Ok(n) = s.parse::<i64>() {
            return LEVELS_FALLBACK.iter().position(|&v| v == n).map(|k| Self::ALL[k]);
        }
        Self::ALL.into_iter().find(|d| d.label().eq_ignore_ascii_case(&s))
    }
}

/// A deathmatch bot as the match asks for it (`Rules::bot_list`, #852, #809): its character, the team
/// it joins (a place in `TEAM_COLORS`) and its own difficulty. `Default` (a `BF_MATCH` bot, `BF_BOTS`'
/// fields left out, a BOTS page row as it starts): a character drawn at random on No Allegiance,
/// Reloaded's own defaults (the product owner's calls on #852), at the match's difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bot {
    /// its character (`Pick::Draw`: RANDOM)
    pub pick: Pick,
    /// its team, a place in `TEAM_COLORS`
    pub color: usize,
    /// its own difficulty, which its accuracy takes (`BotDifficulty`); None plays at the match's n
    /// (`damage::Difficulty`, `BF_DIFFICULTY`'s where it is set): a `BF_MATCH` bot and a `BF_BOTS` entry
    /// with no third field. The front end fills a BOTS page row's None with the STANDARD the page shows
    /// (play_menu.rs `Menu::rules`, #874)
    pub difficulty: Option<BotDifficulty>,
}

impl Default for Bot {
    /// RANDOM on No Allegiance, at the match's difficulty (see `Bot`).
    fn default() -> Self {
        Bot { pick: Pick::Draw, color: NO_ALLEGIANCE, difficulty: None }
    }
}

/// A letters-and-digits form of `word` for matching names: lowercased, everything else dropped
/// ("No Allegiance" and "no_allegiance" both "noallegiance").
pub fn letters(word: &str) -> String {
    word.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect()
}

/// A deathmatch team as `BF_BOTS` and `BF_TEAM` name it: a place in `TEAM_COLORS` (0 to 4), or its
/// name in any case ("blue", "Red", "no allegiance"; "none" for No Allegiance). None for anything
/// else.
pub fn parse_color(word: &str) -> Option<usize> {
    let w = letters(word);
    if let Ok(n) = w.parse::<usize>() {
        return (n < TEAM_COLORS.len()).then_some(n);
    }
    if w == "none" {
        return Some(NO_ALLEGIANCE);
    }
    TEAM_COLORS.iter().position(|c| letters(c) == w)
}

/// `BF_BOTS="<character>:<team>[:<difficulty>];..."`, the test hook (#852; the difficulty #809): a
/// deathmatch's bots, one entry each in slot order, at most `play_bots::BOTS_MOST` (those past it are
/// left out, with a line). The character is a place in the list a bot plays from (play_bots.rs
/// `bot_characters`: 0 Tex .. 19 Hunter Lord, then Reloaded's own, 20 Edward Kingman .. 33 Seer
/// Slave), a name ("Shrike Heavy", "shrike_heavy", "Edward Kingman"), a type key ("mp_tex",
/// "mp_lesser_priest"), or empty or `-` for one drawn at random (`Pick::Draw`); the team is a place in
/// `TEAM_COLORS` or its name (`parse_color`), No Allegiance where it is left out or can't be read; the
/// difficulty is the menu's word, standard, hard or brutal, or the data's n of a level, -4, 0 or 4
/// (`BotDifficulty::parse`: hard is HARD, n 0, as `BF_DIFFICULTY=hard` is), and where it is left out,
/// empty or can't be read (with a line) the bot plays at the match's n (`Bot::difficulty` None).
/// `"tex:blue;flint:blue;-:none"` is Tex and Flint on Blue and a character drawn at random on No
/// Allegiance; `"tex:blue:brutal;flint:red:-4"` Tex on Blue at BRUTAL and Flint on Red at STANDARD.
pub fn parse_bots(spec: &str) -> Vec<Bot> {
    let mut list = vec![];
    for entry in spec.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        if list.len() == play_bots::BOTS_MOST {
            eprintln!("BF_BOTS: at most {} bots: {entry} and the rest left out", play_bots::BOTS_MOST);
            break;
        }
        let mut fields = entry.split(':');
        let character = fields.next().unwrap_or("");
        let team = fields.next().unwrap_or("");
        let level = fields.next().unwrap_or("").trim();
        let difficulty = if level.is_empty() { None } else {
            BotDifficulty::parse(level).or_else(|| {
                eprintln!("BF_BOTS: {level} isn't a difficulty (standard, hard, brutal, or the levels' n -4, 0, 4): the match's");
                None
            })
        };
        let character = character.trim();
        let pick = if character.is_empty() || character == "-" {
            Pick::Draw
        } else if let Ok(n) = character.parse::<usize>() {
            Pick::Place(n)
        } else {
            Pick::Named { name: bf_viewer::bf::hash::h(&letters(character)), key: bf_viewer::bf::hash::h(&character.to_lowercase()) }
        };
        let color = match team.trim() {
            "" => NO_ALLEGIANCE,
            t => parse_color(t).unwrap_or_else(|| {
                eprintln!("BF_BOTS: {t} isn't a team (blue, red, green, yellow, none or 0 to 4): No Allegiance");
                NO_ALLEGIANCE
            }),
        };
        list.push(Bot { pick, color, difficulty });
    }
    list
}

impl Rules {
    /// A limit in minutes (the screen's choice) in seconds.
    pub fn minutes(m: u32) -> Option<f32> {
        Some(m as f32 * 60.0)
    }

    /// Whether it sets a limit (a character alone doesn't make a match of it).
    pub fn any(&self) -> bool {
        self.time_limit.is_some() || self.score_limit.is_some()
    }

    /// Whether a match at `clock` (s) with `kills` has reached one of `self`'s limits, and which:
    /// the time one first when both have (`update` ends a deathmatch on it either way).
    pub fn reached(&self, clock: f32, kills: u32) -> Option<End> {
        if self.time_limit.is_some_and(|t| clock >= t) {
            Some(End::Time)
        } else if self.score_limit.is_some_and(|s| kills >= s) {
            Some(End::Score)
        } else {
            None
        }
    }

    /// `BF_MATCH="<minutes>,<score>"`, the test hook: a time limit in minutes (a fraction for a
    /// short match) and a score limit (kills, or rounds in squad deathmatch), `-` or empty for none
    /// (`"0.05,-"` is three seconds and no score limit). The front end doesn't set it;
    /// `start_loading` inserts the screen's rules. A third value is the bots (`Rules::bots`: in a
    /// deathmatch on an arena that many bots, each the default, `Bot::default`; elsewhere that
    /// many bot squads), a fourth and fifth the two teams' squads (`Rules::squads`), a sixth the
    /// player's team in a squad deathmatch (`Rules::team`, #798).
    pub fn parse(spec: &str) -> Rules {
        let mut parts = spec.split(',');
        let minutes = parts.next().unwrap_or_default().trim().parse::<f32>().ok().filter(|m| *m > 0.0);
        let score = parts.next().unwrap_or_default().trim().parse::<u32>().ok().filter(|s| *s > 0);
        let bots = parts.next().unwrap_or_default().trim().parse::<usize>().ok().unwrap_or(0);
        // (the two teams' squads, then, as the squad page's rows from 0 pick them: "1,5,0,1,2" is the
        // Feral Hunting Pack's squad against the Shrike Raiders', "1,5,0,0,1" Brute Force's against
        // the Feral Hunting Pack's)
        let squads = [parts.next().and_then(|v| v.trim().parse().ok()), parts.next().and_then(|v| v.trim().parse().ok())];
        // (the sixth value is the team the player's squad is on, 0 for Team 1 or 1 for Team 2:
        // "1,5,0,0,1,1" puts Brute Force on Team 2's points; anything else is Team 1, #798)
        let team = parts.next().and_then(|v| v.trim().parse().ok()).filter(|&t| t == 1).unwrap_or(0);
        Rules { time_limit: minutes.map(|m| m * 60.0), score_limit: score, bots, squads, team, ..Rules::default() }
    }

    /// The rules a start takes: `BF_MATCH`'s where it is set (a map started with `BF_MAP`), else
    /// none (`Default`); with `BF_BOTS` (`parse_bots`) its bots, as many as it lists; and the
    /// player's deathmatch team, `BF_TEAM=<team>` (`parse_color`: blue, red, green, yellow, none or
    /// 0 to 4), else Blue where there are bots (the join page's first, as `Teams` starts), else none.
    pub fn from_env() -> Rules {
        let mut rules = std::env::var("BF_MATCH").ok().map_or_else(Rules::default, |s| Rules::parse(&s));
        if let Ok(spec) = std::env::var("BF_BOTS") {
            let list = parse_bots(&spec);
            rules.bots = list.len();
            rules.listed = true;
            for (slot, bot) in rules.bot_list.iter_mut().zip(list) {
                *slot = bot;
            }
        }
        let team = std::env::var("BF_TEAM").ok().and_then(|t| {
            let c = parse_color(&t);
            if c.is_none() {
                eprintln!("BF_TEAM: {t} isn't a team (blue, red, green, yellow, none or 0 to 4)");
            }
            c
        });
        rules.color = team.or((rules.bots > 0).then_some(0));
        rules
    }
}

/// Which limit ended a match (`Rules::reached`; squad deathmatch's own), for the line `end_match`
/// prints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Time,
    Score,
}

/// The banner's time on the screen, s of the game's time: the squad deathmatch mode's
/// intermission countdown, +0x94 = 4.0 as a banner opens (FUN_00088840 at 0x8886d, FUN_00088770 at
/// 0x887b6), counted down by the world's dt (FUN_000888f0 at 0x88900). #800 spec §3.1: 3.87-4.04 s
/// of the app clock in the takes' 13 banners.
const BANNER_TIME: f32 = 4.0;
/// The restart's fade from black (s): FUN_00069780(ECX 0, 1.0 s, black) at the end of the next
/// round (FUN_00088980). #800 spec §4.1: the picture is black on the frame after the banner's last
/// and back to 50 % at +0.50-0.60 s, 97 % at +0.97-1.08 s, in nine takes.
const RESTART_FADE: f32 = 1.0;
/// The match end's fade to black (s): the world's end step FUN_000e0410 calls FUN_00069780(ECX 1,
/// 0.5 s) at 0xe0494 once the mode reports the match over (+0xa4 bit 2; the deathmatch mode's +0x28
/// bit 1, play_slots.rs). #800 spec §5: black 0.48-0.57 s after the banner goes (take06, 08, 09,
/// 10); todo/dm-bots D6: the picture darkening 0.2 s after the kill (sampled every 0.1 s) and black
/// by 0.5 s, BLUE WINS on it 0.6 s after.
pub(super) const END_FADE: f32 = 0.5;
/// What is left of a countdown that counts as run out: a capture's 60 steps of 1/15 s add up to a
/// hair under 4.0 in f32.
const RUN_OUT: f32 = 1e-4;

/// Where a squad deathmatch's rounds stand (the mode's +0xa4: bit 1 a banner on, bit 2 the match
/// over).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// a round is played
    #[default]
    Play,
    /// the banner is up (bit 1): `left` s of its countdown to go (+0x94); `last`: the match ends
    /// with it (a team at the score limit, FUN_00088b40, or the time limit's banner)
    Banner { left: f32, last: bool },
    /// the match is over (bit 2): the fade to black under way, then the front end
    Closing,
}

/// The match in progress on a multiplayer map.
#[derive(Resource, Default)]
pub struct Match {
    /// how long it has run (s, the real clock's time, a freeze counted up to LONGEST_FRAME, less what a match's menu or the
    /// LOADING cover held: see the module notes)
    pub clock: f32,
    /// the menu that has the clock stopped (`stopping_menu`), as the last frame left it, so the log says
    /// each stop and go once
    stopped: Option<&'static str>,
    /// the player's side's kills (deathmatch's score; a deathmatch of slots keeps its scores in
    /// play_slots.rs `Slots`, this one standing at `BF_MATCH_KILLS`'s)
    pub kills: u32,
    /// each character living at the last frame and its team, so a death is seen once
    alive: HashMap<Who, u8>,
    /// the round being played (squad deathmatch: 1 at the start, one more at each restart)
    pub round: u32,
    /// squad deathmatch's score: the rounds each team has won, team 0 the player's side, team 1 the
    /// other team's squad (the mode's +0xb0 / +0xb4)
    pub rounds: [u32; 2],
    /// where the rounds stand (squad deathmatch)
    phase: Phase,
    /// the banner's root while it is up (`round_banner::spawn`)
    banner: Option<Entity>,
    /// the time limit's banner has opened: FUN_00088250 runs only while the elapsed time is under
    /// the limit, so it opens once
    timed_out: bool,
    /// the banner's text, for the log
    said: String,
    /// its limit was reached: it has ended (the menu is on its way; under a capture, the capture's end)
    pub over: bool,
    /// BF_TEST_HITCH's state in this match
    hitch: Hitch,
}

impl Match {
    /// A match starting with `BF_MATCH_KILLS`'s kills (the test hook), none by default.
    pub fn new() -> Match {
        let credited = std::env::var("BF_MATCH_KILLS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        Match { kills: credited, round: 1, ..Match::default() }
    }

    /// Says in the log that the clock goes on where a menu had it (`stopped`), once: `how` is what let
    /// it go, the menu closing or the match ending or being left under it (#881).
    pub(super) fn go_on(&mut self, how: &str) {
        if let Some(menu) = self.stopped.take() {
            println!("match: the clock goes on at {:.2} s: {menu}{how}", self.clock);
        }
    }

    /// Takes the round's banner down, if one is up: at its countdown's end, before the next one opens,
    /// and with the menus at the results screen's request (#217: a QUIT accepted in the frame a round
    /// ends is taken after its banner opened).
    pub(super) fn drop_banner(&mut self, commands: &mut Commands) {
        if let Some(e) = self.banner.take() {
            commands.entity(e).despawn();
        }
    }

    /// This frame's deaths: the characters `player` and `squad` have that were alive at the last
    /// frame and aren't now, those not of the player's side counted (`damage::same_side`: another
    /// team, or in a deathmatch No Allegiance's 7, whose players are each a side of their own, #852),
    /// the player's own death never. `alive` is brought up to date, so a character seen dead never
    /// counts again and one not seen yet counts for nothing.
    fn deaths(&mut self, player: &Player, squad: Option<&Squad>) -> u32 {
        let (me, mine) = (player.who(), player.team);
        let mut living: HashMap<Who, u8> = HashMap::new();
        for u in std::iter::once(player).chain(squad.into_iter().flat_map(|s| s.0.iter())) {
            // (one not in the world yet is no death when it goes: it was never seen alive)
            if u.dead || u.absent {
                continue;
            }
            living.insert(u.who(), u.team);
        }
        let kills = self.alive.iter().filter(|(who, &team)| **who != me && !damage::same_side(team, mine) && !living.contains_key(who)).count() as u32;
        self.alive = living;
        kills
    }
}

/// Whether a squad deathmatch's round is over and how (FUN_00088a20, then FUN_00088ac0 for each
/// team): a team wins when the other has nobody left, the player's side (team 0: its character and
/// the squad's own slots) or the other team's characters (`play_bots::spawn_enemy`'s,
/// `damage::BOT_TEAMS[0]`); both wiped in the same update is a tie, both credited
/// (0x883df-0x883f0). A character out of the world (`absent`) or dead counts for nobody. None while
/// both have someone, or when no other squad was put up.
fn wiped(player: &Player, squad: &Squad) -> Option<Outcome> {
    let alive = |p: &Player| !p.dead && !p.absent;
    let mut foes = squad.0.iter().filter(|m| m.team == damage::BOT_TEAMS[0]);
    if foes.clone().count() == 0 {
        return None; // no other squad was put up: nothing to wipe
    }
    let mine = alive(player) || squad.0.iter().any(|m| m.in_squad() && m.team == player.team && alive(m));
    let foe = foes.any(alive);
    match (mine, foe) {
        (true, true) => None,
        (true, false) => Some(Outcome::Won(0)),
        (false, true) => Some(Outcome::Won(1)),
        (false, false) => Some(Outcome::Tie),
    }
}

/// Test hook: `BF_MATCH_ROUND=<s>[@<team>][,<s>[@<team>]...]` ends a squad deathmatch's round at
/// those times of the match's clock (the n-th entry round n's), with nobody dead, through the same
/// banner, intermission and restart as a wipe (#792, #800). `<team>` is who is credited: `1` (the
/// default) as the game's debug byte 0x469b28 credits team 1 with everyone alive (FUN_00088a20,
/// FUN_00088ac0: #800 take11 and take12's `BRUTE FORCE [2]`), `0`, or `tie` for both (the
/// banners of #800 spec §2.1 without a fight). `spec` is the hook's value.
fn forced_round(spec: &str, clock: f32, round: u32) -> Option<Outcome> {
    let entry = spec.split(',').nth(round.saturating_sub(1) as usize)?;
    let (at, team) = entry.split_once('@').unwrap_or((entry, "1"));
    let at: f32 = at.trim().parse().ok()?;
    if clock < at {
        return None;
    }
    Some(match team.trim() {
        "0" => Outcome::Won(0),
        t if t.eq_ignore_ascii_case("tie") => Outcome::Tie,
        _ => Outcome::Won(1),
    })
}

/// A round's credit (FUN_00088ac0's winners, +1 each to the mode's +0xb0 + 4 x team): one team's,
/// both for a tie; the time limit credits nobody.
fn credit(rounds: &mut [u32; 2], outcome: Outcome) {
    match outcome {
        Outcome::Won(t) => rounds[t.min(1)] += 1,
        Outcome::Tie => {
            rounds[0] += 1;
            rounds[1] += 1;
        }
        Outcome::Time => {}
    }
}

/// FUN_00088b40: a team has reached the score limit (its rounds at it or over; NO LIMIT, None,
/// never).
fn at_limit(rounds: [u32; 2], limit: Option<u32>) -> bool {
    limit.is_some_and(|s| rounds.iter().any(|&r| r >= s))
}

/// FUN_00088730: the match's winner once a team is at the score limit `limit`: that team, a tie
/// (0xff) when both are. The match's banner says it (FUN_00088770 sets +0xa8 to it): a tie that
/// takes one team to the limit is that team's game.
fn match_winner(rounds: [u32; 2], limit: u32) -> Outcome {
    match (rounds[0] >= limit, rounds[1] >= limit) {
        (true, false) => Outcome::Won(0),
        (false, true) => Outcome::Won(1),
        _ => Outcome::Tie,
    }
}

/// The next round (FUN_00088980, `round` its number): every character of both teams removed,
/// living or dead (FUN_00088b70), and made again, a fresh character of its type each
/// (`testsquad::fresh`; its body made by `spawn_player`) with the loadout it started the match with
/// (#795: a Reloaded preset's guns, `enemy.weapons`, play_bots.rs `TeamSquad::guns`), full
/// clips and its type's full hit points at once (`fresh_hit_points`, #796); the player keeps the
/// member it controls (#800 take11, take12: the footage's, where the leads read the type it
/// picked); the squad's shared store emptied (FUN_0014bc50 on the squad's store:
/// `inventory::stock` gives the start's again as the body is made) and a new follow camera
/// (`camera::Rig::default`: made with the character, its cut flag set). Each character let go of
/// the cover and hide points its brain held (`cover::dead`, `hide::dead`, as a death does) and put
/// on one clock, the latest of theirs (a dead one's stopped at its death). Started by the match's
/// start's plan with the sides swapped every other round, as the game's next round does
/// (`play_bots::start_round`, `start` the match's: #792). The other squads a test hook adds
/// (`Rules::bots`) aren't brought back. The bodies (the old roots, a slide's dust) go with them;
/// the rest of the world is `restart_world`'s.
fn next_round(commands: &mut Commands, player: &mut Player, squad: &mut Squad, start: Option<&play_bots::MatchStart>, round: u32,
              mut graph: Option<&mut bf_viewer::bf::nav::Graph>) {
    let clock = squad.0.iter().map(|u| u.sim_time).fold(player.sim_time, f32::max);
    cover::dead(player, graph.as_deref_mut());
    hide::dead(player, graph.as_deref_mut());
    let mut fresh = testsquad::fresh(player.character, player.kind, player, true);
    fresh.enemy.weapons = player.enemy.weapons.clone();
    fresh_hit_points(&mut fresh, player);
    (fresh.grenades, fresh.medkits, fresh.medkit_kind, fresh.others, fresh.stocked, fresh.item) = (vec![], 0, 0, vec![], false, None);
    fresh.rig = camera::Rig::default();
    fresh.sim_time = clock;
    // (#938) the new character's weapon panel opens at the cut with both switch sounds (todo/800's takes)
    fresh.panel_due = Some(weapon_panel::Start::Loud);
    take_body(player, commands);
    *player = fresh;
    let mut respawned = vec![];
    for (i, m) in squad.0.iter_mut().enumerate() {
        if !(m.in_squad() || m.team == damage::BOT_TEAMS[0]) {
            continue;
        }
        cover::dead(m, graph.as_deref_mut());
        hide::dead(m, graph.as_deref_mut());
        let mut fresh = testsquad::fresh(m.character, m.kind, m, false);
        fresh.npc = m.npc;
        // (a bot's own difficulty goes with it, #809; no character a squad deathmatch's round makes
        // has one today: only a deathmatch's slot bots do, made again by play_slots.rs)
        fresh.bot_difficulty = m.bot_difficulty;
        fresh.enemy.weapons = m.enemy.weapons.clone();
        fresh_hit_points(&mut fresh, m);
        fresh.sim_time = clock;
        take_body(m, commands);
        *m = fresh;
        respawned.push(i);
    }
    play_bots::start_round(player, squad, start, &respawned, round);
}

/// Gives the next round's fresh character `fresh` the most hit points of `old`, whose place it
/// takes and whose type it is, as its own and full. `spawn_unit` sets them at the load of the body,
/// a frame on, and until then `Player::new`'s 100 would stand: the HUD's health flash compares each
/// member's health with the last it saw (play_hud.rs `update_flashes`), so a look in between would
/// read the fall to the type's 70 or 75 as a hit, a red portrait for a second (#796).
fn fresh_hit_points(fresh: &mut Player, old: &Player) {
    (fresh.health, fresh.max_health) = (old.max_health, old.max_health);
}

/// A character's body out of the world (the next round's FUN_00088b70 removes every character):
/// its root, ragdoll and all, and its slide's dust (play_testsquad.rs `change` takes both so too).
fn take_body(u: &mut Player, commands: &mut Commands) {
    if let Some(l) = u.loaded.take() {
        commands.entity(l.root).despawn();
    }
    if let Some(e) = u.slide_fx.take() {
        commands.entity(e).despawn();
    }
}

/// The restart's world (FUN_00088cf0, the sweep of the next round): what is left of the round's
/// fight taken out, each module's own (its `round_sweep`): every live grenade and mine, thrown,
/// placed or the level's (OT_INVENTORY_GRENADE with +0x1bc bit 1: play_grenade.rs, play_sentry.rs),
/// every missile in flight (OT_MESH_PROJECTILE) and bolt, every lying gun whose vanish timer runs
/// (a death's or a swap's, a walked-over one), and the blasts and gas clouds still going (the
/// world's blast pool, world+0x1fc, emptied: FUN_00088cf0 erases its entries with the list erase
/// FUN_00089f40: play_grenade.rs's, play_missile.rs's, play_energy.rs's and play_sonic.rs's waiting
/// damage, play_gas.rs's clouds, play_effects.rs's damage areas held by no staying effect), with
/// the effects riding the characters; then Reloaded's drivable hummers put back
/// (play_round_hummers.rs, the product owner's rule). The rest stays as the round left it: pickups
/// and their timers, breakables, doors, gates, panels, triggers, decals, placed effects. A command,
/// so it runs once the frame's systems are done and the old bodies have gone. A line in the log
/// says what the sweep took.
fn restart_world(world: &mut World) {
    let grenades = grenade::round_sweep(world);
    let mines = sentry::round_sweep(world);
    let missiles = missile::round_sweep(world);
    let bolts = bolts::round_sweep(world);
    let guns = weapon_pickups::round_sweep(world);
    let clouds = gas::round_sweep(world);
    let energy = energy::round_sweep(world);
    let rings = sonic::round_sweep(world);
    let (areas, riding) = effects::round_sweep(world);
    println!("match: the sweep: {grenades} grenades, {mines} mines, {missiles} missiles, {bolts} bolts, {guns} lying guns, {clouds} gas clouds, \
              {energy} Energy bolts, {rings} Sonic rings and hits, {areas} damage areas, {riding} body effects");
    round_hummers::reset(world);
}

/// The menus a banner closes as it opens (0x88899, the menu manager's +0x1c): the pause menu (with
/// its settings screen) and the Squad Command menu, each at its own next step.
type Menus<'w> = (ResMut<'w, pause_menu::PauseMenu>, ResMut<'w, squad_menu::SquadMenu>);

/// Opens the banner for `outcome` (FUN_00088840 for a round, FUN_00088770 for the match: `limit`,
/// a team at the score limit): its words (`round_banner::words`, the teams' squads' names from
/// `rules`), the old one gone if one is up (the time limit's over a round's), the world's cutscene
/// bit set (0x88880) and every open menu closed (0x88899). Its text, for the log.
fn open_banner(state: &mut Match, commands: &mut Commands, game: &Game, rules: &Rules, outcome: Outcome, limit: bool, menus: &mut Menus) -> String {
    let names = rules.squads.map(|s| s.map_or(String::new(), |p| round_banner::squad_name(game, p)));
    let same = rules.squads[0] == rules.squads[1];
    let text = round_banner::words(outcome, limit, [names[0].as_str(), names[1].as_str()], same, |id| mission::string(game, id));
    state.drop_banner(commands);
    state.banner = round_banner::spawn(commands, game, &text);
    script::set_cutscene(true);
    menus.0.shut();
    menus.1.shut();
    state.said = text.clone();
    text
}

/// The banner's text on one line, for the log ("BRUTE FORCE [1] / WINS THE ROUND").
fn one_line(text: &str) -> String {
    text.replace('\n', " / ")
}

/// The match's end (deathmatch at a limit; squad deathmatch once its last banner and fade are
/// over; a deathmatch of slots once its fade is, play_slots.rs): one line in the log, `match over:
/// <what> in <s> s (<why>): the results screen` (a deathmatch's `what` as before #800: `3 kills`, `the
/// score limit`), then the results screen (#217, play_results.rs), which fades to black first where the
/// end didn't (a deathmatch with no slots) and, under `BF_CAPTURE` without `BF_MENU_PRESS`, ends the
/// capture a while after it is up (#432: it would never end). `state.over` stops the rounds and the
/// limits being read again.
pub(super) fn end_match(state: &mut Match, what: String, why: String, commands: &mut Commands) {
    state.over = true;
    println!("match over: {what} in {:.1} s ({why}): the results screen", state.clock);
    results::request(commands, false);
}

/// The schedule squad deathmatch's rounds run in (`rounds`): after `Update` (every character's step,
/// death and shot of the frame done, so the banner opens on the frame of the last death and a
/// capture of that frame shows it) and before `PostUpdate` (the banner's nodes laid out and drawn
/// that frame). A schedule of its own: a system added to `Update`, or one ordered there after the
/// deaths, re-sorts it (`BF_SCHEDULE_DUMP`, play_determinism.rs; testtools/captures.md), where
/// `update` keeps its place, unordered, as before #800.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct MatchUpdate;

/// The match's schedule and its rounds' system (added last of play.rs's plugins; `update` is in
/// play.rs's `Update` tuple).
pub fn plugin(app: &mut App) {
    app.init_schedule(MatchUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(PostUpdate, MatchUpdate);
    app.add_systems(MatchUpdate, rounds.run_if(in_state(AppState::Playing)));
}

/// How many humans play the match: one, the player, in every match there is today (its bots are no
/// humans). More come with #597 (up to four players, local versus in v0.5.0), who take slots among the
/// bots' (#867): their count is to come from there, for the match menus' rule (`stopping_menu`).
fn humans() -> usize {
    1
}

/// The menu that stops the match's clock, of the match's menu holding the game's (`menu`,
/// `match_menu_holding`: the pause menu, the item list, Squad Command), with `humans` playing: with
/// one it does, as it stops the world (Reloaded's own rule, #881, the product owner's of 2026-12-20
/// and 2026-12-22: the game has no one-player deathmatch to take one from, FUN_000f2c60). With two or
/// more none does and the clock runs on, the game's rule: a modal menu pauses only with one player
/// (0x100a90), and the time limits count the wall clock (FUN_00088250, 0x89403: KeTickCount).
fn stopping_menu(menu: Option<&'static str>, humans: usize) -> Option<&'static str> {
    menu.filter(|_| humans <= 1)
}

/// This frame's step of the match's clock (s, see the module notes): under BF_CAPTURE (`capture`,
/// `frame_dt`) the simulation's own step, which is 0 whatever holds the game's clock, the match's
/// menus and the LOADING cover among them, so a capture's frames are the same from run to run (#240);
/// live the frame's time on the real clock `wall`, which stands under the LOADING `cover` (#800) and while a menu
/// has the clock `stopped` (`stopping_menu`), and runs on through everything else, the banners and
/// intermissions too.
fn clock_step(capture: Option<f32>, wall: f32, cover: bool, stopped: bool) -> f32 {
    match capture {
        Some(sim) => sim,
        None if cover || stopped => 0.0,
        None => wall,
    }
}

/// The most (s) of one frame the match's clock counts live, however long it took: Reloaded's own rule, by the product
/// owner's decision of 2026-12-26 (#929: a freeze of minutes, a PC woken from sleep say, doesn't end the match at once).
const LONGEST_FRAME: f32 = 5.0;

/// This frame's step of the match's clock from the app's clocks (`clock_step`): live, the real clock's delta (#929), a
/// long frame whole up to `LONGEST_FRAME`, not the world's `time` (Bevy's `Time<Virtual>`, at most 0.25 s of a frame);
/// under BF_CAPTURE the capture's step (`frame_dt`).
fn match_step(time: &Time, real: &Time<Real>, cover: bool, stopped: bool) -> f32 {
    let capture = std::env::var("BF_CAPTURE").is_ok().then(|| frame_dt(time));
    clock_step(capture, real.delta_secs().min(LONGEST_FRAME), cover, stopped)
}

/// The test hook BF_TEST_HITCH=<at>,<ms> (#929): once the match's clock reaches `at` s, that frame stalls `ms` ms, so a
/// long frame follows; the log gives the next three frames' `Time<Real>` and `Time<Virtual>` deltas, and as the clock
/// reaches the time limit, the wall time since the match's first counted frame. Kept in the `Match`, so each match has
/// its own.
#[derive(Default)]
struct Hitch {
    /// when the match's first counted frame began
    since: Option<std::time::Instant>,
    /// the stall made: how many of the frames after it are still to be logged
    after: Option<u8>,
    /// the limit's line said
    limit: bool,
}

impl Hitch {
    /// One frame of the match's clock: `step` of it counted, the clock now at `clock`, the real and world deltas.
    fn frame(&mut self, step: f32, clock: f32, limit: Option<f32>, (real, world): (f32, f32)) {
        let Some((at, ms)) = std::env::var("BF_TEST_HITCH").ok().and_then(|v| {
            let (at, ms) = v.split_once(',')?;
            Some((at.trim().parse::<f32>().ok()?, ms.trim().parse::<u64>().ok()?))
        }) else {
            return;
        };
        if self.since.is_none() && step > 0.0 {
            self.since = Some(std::time::Instant::now() - std::time::Duration::from_secs_f32(step));
        }
        match self.after {
            Some(n) if n > 0 => {
                self.after = Some(n - 1);
                println!("BF_TEST_HITCH: a frame after the stall: Time<Real> {real:.3} s, Time<Virtual> {world:.3} s, counted {step:.3} s, the match's clock {clock:.2} s");
            }
            None if clock >= at => {
                self.after = Some(3);
                println!("BF_TEST_HITCH: a {ms} ms stall at {clock:.2} s of the match's clock");
                std::thread::sleep(std::time::Duration::from_millis(ms));
            }
            _ => {}
        }
        if !self.limit && limit.is_some_and(|t| clock >= t) {
            self.limit = true;
            let wall = self.since.map_or(0.0, |s| s.elapsed().as_secs_f32());
            println!("BF_TEST_HITCH: the time limit at {clock:.2} s of the match's clock, {wall:.2} s of wall time since its first counted frame");
        }
    }
}

/// Whether `rules` play squad deathmatch's rounds: both teams' squads, and not the deathmatch mode.
pub(super) fn squad_rounds(rules: &Rules, mode: Option<&Mode>) -> bool {
    rules.squads.iter().all(Option::is_some) && mode.is_none_or(|m| !m.deathmatch)
}

/// The match's clock and its kills each frame, and a deathmatch's end at a limit, in `Update` where
/// the whole match ran before #800 (its place there keeps that schedule's order, `BF_SCHEDULE_DUMP`;
/// testtools/captures.md). Squad deathmatch's rounds, banners and end are `rounds`'s, after it in
/// the frame; a deathmatch of slots has the clock alone from here, its scores and end being
/// play_slots.rs's (#853). With no rules (and no two teams), on a map that isn't a multiplayer one,
/// or once the match has ended, it does nothing.
#[allow(clippy::too_many_arguments)]
pub(super) fn update(time: Res<Time>, real: Res<Time<Real>>, rules: Option<Res<Rules>>, data: Option<Res<GameData>>, map: Option<Res<CurrentMap>>,
                     mode: Option<Res<Mode>>, player: Option<Res<Player>>, squad: Option<Res<Squad>>, mut state: ResMut<Match>,
                     mut commands: Commands) {
    let (Some(rules), Some(data), Some(map)) = (rules, data, map) else { return };
    let rounds = squad_rounds(&rules, mode.as_deref());
    if !(rules.any() || rounds) || !damage::multiplayer_map(&data.0, &map.0) {
        return;
    }
    if state.over {
        // (ended under a menu, a QUIT from the pause menu among them: no later frame counts the clock,
        // so the log says it goes on here, #881)
        if state.stopped.is_some() {
            state.go_on(", the match over");
        }
        return;
    }
    let (Some(player), Some(squad)) = (player, squad) else { return };
    // (under a capture the simulation's own steps: the wall clock's count the frames the LOADING cover
    // and the warm-up take, whose number differs from run to run, #240. Live, the wall clock, every
    // frame whole (#929), through squad deathmatch's banners too (#800: the game's time limit is the
    // wall clock's, FUN_00088250), but not while the LOADING cover is up, nor, with one human, under a
    // match's menu, #881)
    let stops = stopping_menu(match_menu_holding(), humans());
    // (a line in the log as a menu stops it and as it lets go, naming the menu)
    match (state.stopped, stops) {
        (None, Some(menu)) => println!("match: the clock stops at {:.2} s: {menu}", state.clock),
        (Some(_), None) => state.go_on(" closed"),
        _ => {}
    }
    state.stopped = stops;
    let step = match_step(&time, &real, loading_cover(), stops.is_some());
    state.clock += step;
    let clock = state.clock;
    state.hitch.frame(step, clock, rules.time_limit, (real.delta_secs(), time.delta_secs()));
    // (a deathmatch of slots, #853: each death credited to its slots, the top score against the limit
    // and the match's end are play_slots.rs's, after the frame's deaths; the clock stays this one)
    if damage::slots() {
        return;
    }
    state.kills += state.deaths(&player, Some(&squad));
    if rounds {
        return;
    }
    // (deathmatch: the kills, and the match's end at a limit at once)
    let Some(end) = rules.reached(state.clock, state.kills) else { return };
    let what = format!("{} {}", state.kills, if state.kills == 1 { "kill" } else { "kills" });
    let why = match end { End::Time => "the time limit", End::Score => "the score limit" }.to_string();
    end_match(&mut state, what, why, &mut commands);
}

/// Squad deathmatch's rounds each frame (see the module notes), in `MatchUpdate`, after the frame's
/// deaths: the time limit's banner, a round's end, its credit and its banner, the banner's 4 s, the
/// next round, and the match's end after its banner and fade. Only while `update` counts the match
/// (its clock is that one's, this frame's step taken).
#[allow(clippy::too_many_arguments)]
fn rounds(time: Res<Time>, rules: Option<Res<Rules>>, data: Option<Res<GameData>>, map: Option<Res<CurrentMap>>, mode: Option<Res<Mode>>,
          player: Option<ResMut<Player>>, squad: Option<ResMut<Squad>>, mut state: ResMut<Match>, start: Option<Res<play_bots::MatchStart>>,
          mut commands: Commands, (mut fade, mut nodes): (ResMut<mission::Fade>, Query<&mut BackgroundColor>),
          mut menus: Menus, (mut reserve, mut nav, mut stats): (ResMut<ammo::Reserve>, ResMut<nav::Nav>, ResMut<stats::Stats>)) {
    let (Some(rules), Some(data), Some(map)) = (rules, data, map) else { return };
    if !squad_rounds(&rules, mode.as_deref()) || state.over || !damage::multiplayer_map(&data.0, &map.0) {
        return;
    }
    let (Some(mut player), Some(mut squad)) = (player, squad) else { return };
    let game = &data.0;
    let dt = frame_dt(&time);
    // FUN_00088250, first in the update: the time limit reached opens TIME IS UP (over a round's
    // banner too), once, and the match ends after it
    if rules.time_limit.is_some_and(|t| state.clock >= t) && !state.timed_out && state.phase != Phase::Closing {
        state.timed_out = true;
        let text = open_banner(&mut state, &mut commands, game, &rules, Outcome::Time, true, &mut menus);
        state.phase = Phase::Banner { left: BANNER_TIME, last: true };
        let lead = match state.rounds[0].cmp(&state.rounds[1]) {
            std::cmp::Ordering::Greater => "team 0 ahead",
            std::cmp::Ordering::Less => "team 1 ahead",
            std::cmp::Ordering::Equal => "level",
        };
        println!("match: round {}: the time limit at {:.1} s ({}): {}-{}, {lead}", state.round, state.clock, one_line(&text), state.rounds[0], state.rounds[1]);
    }
    match state.phase {
        Phase::Play => {
            // FUN_00088a20: a team with nobody left (or BF_MATCH_ROUND's time); its credit, then the
            // round's banner or, a team at the score limit, the match's (FUN_00088730's winner)
            let hook = std::env::var("BF_MATCH_ROUND").ok();
            let forced = || hook.as_deref().and_then(|h| forced_round(h, state.clock, state.round));
            let Some(outcome) = wiped(&player, &squad).or_else(forced) else { return };
            credit(&mut state.rounds, outcome);
            // (the player's team's round, for the profile's sdm-rounds-won: FUN_00088ca0 with 7, 0x883da;
            // it stays counted if the match is quit or restarted later, #217)
            if matches!(outcome, Outcome::Won(0) | Outcome::Tie) {
                stats.slot.add(stats::Field::SdmRoundsWon, 0, 1.0);
            }
            let limit = at_limit(state.rounds, rules.score_limit);
            let shown = match rules.score_limit.filter(|_| limit) {
                Some(s) => match_winner(state.rounds, s),
                None => outcome,
            };
            let text = open_banner(&mut state, &mut commands, game, &rules, shown, limit, &mut menus);
            state.phase = Phase::Banner { left: BANNER_TIME, last: limit };
            let how = match outcome {
                Outcome::Won(t) => format!("team {t} wins"),
                Outcome::Tie => "a tie, both teams credited".to_string(),
                Outcome::Time => String::new(),
            };
            let why = if hook.is_some() && wiped(&player, &squad).is_none() { " (BF_MATCH_ROUND)" } else { "" };
            println!("match: round {}: {how}{why} ({}): {}-{}{}", state.round, one_line(&text), state.rounds[0], state.rounds[1],
                     if limit { ": the score limit, the match's banner" } else { "" });
        }
        Phase::Banner { left, last } => {
            // FUN_000888f0: the countdown by the world's time (the update that opened it doesn't
            // count; the time limit's does, as 0x88250 comes first)
            let left = left - dt;
            if left > RUN_OUT {
                state.phase = Phase::Banner { left, last };
                return;
            }
            state.drop_banner(&mut commands);
            if last {
                // the match over (+0xa4 bit 2): the end step's 0.5 s fade to black from this frame
                state.phase = Phase::Closing;
                fade.start_now([0, 0, 0], END_FADE, true, &mut nodes);
                println!("match: the banner goes: a {END_FADE} s fade to black, then the match's end");
                return;
            }
            // the next round (FUN_00088980): the teams made again, the world swept, a fade from
            // black from this frame, control back at the cut (the cutscene bit cleared, 0x88a11)
            state.round += 1;
            state.phase = Phase::Play;
            next_round(&mut commands, &mut player, &mut squad, start.as_deref(), state.round, nav.graph.as_mut());
            // (the other team's new characters hunt again, #936: temporary until #856; before their bodies load)
            if let Some(start) = start.as_deref() {
                play_bots::give_squad_brains(game, &mut squad, start, &map.0);
            }
            reserve.restock();
            commands.queue(restart_world);
            fade.start_now([0, 0, 0], RESTART_FADE, false, &mut nodes);
            script::set_cutscene(false);
            println!("match: round {}: the next round: {}-{}", state.round, state.rounds[0], state.rounds[1]);
        }
        Phase::Closing => {
            if fade.running() {
                return;
            }
            let end = if state.timed_out { "time limit" } else { "score limit" };
            let what = format!("rounds {}-{}", state.rounds[0], state.rounds[1]);
            let why = format!("{}; the {end}", one_line(&state.said));
            end_match(&mut state, what, why, &mut commands);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A character of squad slot `c` on team `t`, alive.
    fn member(c: usize, t: u8) -> Player {
        let mut p = Player::new(c);
        p.team = t;
        p
    }

    /// A character of another team that dies is one kill, counted once; the squad's own deaths
    /// aren't, and one not seen alive before it dies counts for nothing.
    #[test]
    fn a_death_of_another_team_is_one_kill() {
        let me = member(3, 0);
        let foe = member(1, 1);
        let mut m = Match::default();
        let mut squad = Squad(vec![foe]);
        assert_eq!(m.deaths(&me, Some(&squad)), 0, "the first frame only sees them");
        squad.0[0].dead = true;
        assert_eq!(m.deaths(&me, Some(&squad)), 1, "a foe's death is a kill");
        assert_eq!(m.deaths(&me, Some(&squad)), 0, "counted once");
        // a teammate's death isn't one
        let mut mate = Squad(vec![member(2, 0)]);
        assert_eq!(m.deaths(&me, Some(&mate)), 0, "seen alive");
        mate.0[0].dead = true;
        assert_eq!(m.deaths(&me, Some(&mate)), 0, "the squad's own");
        // one already dead when first seen: nothing
        let mut gone = Squad(vec![member(1, 1)]);
        gone.0[0].dead = true;
        assert_eq!(m.deaths(&me, Some(&gone)), 0);
        // and the player's own death isn't a kill of theirs
        let mut dead_me = member(3, 0);
        dead_me.dead = true;
        assert_eq!(m.deaths(&dead_me, Some(&Squad::default())), 0);
    }

    /// #852: in a deathmatch on No Allegiance (side 7, hostile to itself) another No Allegiance
    /// player's death is a kill, the player's own still isn't; on a colour, a bot of the same colour
    /// is of the player's side, its death no kill.
    #[test]
    fn a_no_allegiance_players_death_is_a_kill() {
        let bot = |id: u32, team: u8| {
            let mut b = member(4, team);
            b.npc = Some(testtools::Npc { id, fight: true, face: 0.0, follow: false });
            b
        };
        let mut me = member(3, 7);
        let mut m = Match::default();
        let mut squad = Squad(vec![bot(1, 7), bot(2, 3)]);
        assert_eq!(m.deaths(&me, Some(&squad)), 0);
        squad.0[0].dead = true;
        assert_eq!(m.deaths(&me, Some(&squad)), 1, "No Allegiance against No Allegiance");
        me.dead = true;
        assert_eq!(m.deaths(&me, Some(&squad)), 0, "the player's own death on side 7 isn't a kill");
        let mut m = Match::default();
        let blue = member(3, 3);
        let mut squad = Squad(vec![bot(1, 3), bot(2, 4)]);
        assert_eq!(m.deaths(&blue, Some(&squad)), 0);
        squad.0[0].dead = true;
        squad.0[1].dead = true;
        assert_eq!(m.deaths(&blue, Some(&squad)), 1, "the Blue bot is a friend, the Red one a foe");
    }

    /// A squad deathmatch's round is over when one team has nobody left, and the other wins it: the
    /// player's side is its character and the squad's slots, the other side its team's characters;
    /// both at once is a tie (0x883df: both credited), where Reloaded had the player's side lose.
    #[test]
    fn a_squad_with_nobody_left_ends_the_round() {
        let me = member(3, 0);
        let mut squad = Squad(vec![member(2, 0), member(1, damage::BOT_TEAMS[0])]);
        assert_eq!(wiped(&me, &squad), None, "both sides stand");
        squad.0[0].dead = true;
        let mut dead_me = member(3, 0);
        dead_me.dead = true;
        assert_eq!(wiped(&dead_me, &squad), Some(Outcome::Won(1)), "the player's side: its character and the squad's slots");
        assert_eq!(wiped(&me, &squad), None, "the player stands");
        squad.0[1].dead = true;
        assert_eq!(wiped(&me, &squad), Some(Outcome::Won(0)), "the other squad's last character");
        assert_eq!(wiped(&dead_me, &squad), Some(Outcome::Tie), "both at once: a tie");
        assert_eq!(wiped(&me, &Squad(vec![member(2, 0)])), None, "no other squad: no round");
    }

    /// The credit and the score limit: the winner's rounds, both teams' for a tie, nobody's at the time
    /// limit; a team at the limit is the match's winner, a tie when both are (FUN_00088730), so a tie
    /// that takes one team there is that team's game.
    #[test]
    fn rounds_are_credited_and_reach_the_limit() {
        let mut rounds = [0, 0];
        credit(&mut rounds, Outcome::Won(0));
        assert_eq!(rounds, [1, 0]);
        credit(&mut rounds, Outcome::Tie);
        assert_eq!(rounds, [2, 1], "a tie credits both");
        credit(&mut rounds, Outcome::Time);
        assert_eq!(rounds, [2, 1], "the time limit credits nobody");
        assert!(!at_limit(rounds, None), "NO LIMIT");
        assert!(!at_limit(rounds, Some(3)));
        assert!(at_limit(rounds, Some(2)), "either team at it");
        assert_eq!(match_winner(rounds, 2), Outcome::Won(0));
        assert_eq!(match_winner([1, 2], 2), Outcome::Won(1));
        assert_eq!(match_winner([2, 2], 2), Outcome::Tie, "both at the limit: TIE ROUND");
    }

    /// `BF_MATCH_ROUND`: the n-th entry ends round n at its time, crediting team 1 unless it names
    /// team 0 or a tie.
    #[test]
    fn bf_match_round_names_its_times_and_teams() {
        let hook = "4, 12@0 ,20@tie,x";
        assert_eq!(forced_round(hook, 3.9, 1), None, "not yet");
        assert_eq!(forced_round(hook, 4.0, 1), Some(Outcome::Won(1)), "team 1 by default, as the game's debug byte");
        assert_eq!(forced_round(hook, 11.0, 2), None);
        assert_eq!(forced_round(hook, 12.5, 2), Some(Outcome::Won(0)));
        assert_eq!(forced_round(hook, 30.0, 3), Some(Outcome::Tie));
        assert_eq!(forced_round(hook, 99.0, 4), None, "an entry it can't read: no round's end");
        assert_eq!(forced_round(hook, 99.0, 5), None, "past the list");
    }

    /// The next round brings both squads back: a fresh character of its type each (no body yet:
    /// `spawn_player` makes it), full health and alive, the enemy still fighting, the squad's store
    /// emptied (the start's comes back as the body is made), the controlled member kept and every
    /// character on the latest clock; on the test's empty world nobody moves.
    #[test]
    fn the_next_round_brings_both_squads_back() {
        let mut world = World::new();
        let mut player = member(3, 0);
        player.dead = true;
        player.health = 0.0;
        player.sim_time = 5.0;
        (player.medkits, player.stocked, player.grenades) = (4, true, vec![2, 1]);
        let mut foe = member(1, damage::BOT_TEAMS[0]);
        foe.dead = true;
        foe.health = 0.0;
        foe.npc = Some(testtools::Npc { id: 9, fight: true, face: 0.0, follow: false });
        let mut mate = member(2, 0);
        mate.sim_time = 9.0;
        let mut squad = Squad(vec![mate, foe]);
        squad.0[0].dead = true;
        let mut commands = world.commands();
        next_round(&mut commands, &mut player, &mut squad, None, 2, None);
        world.flush();
        assert!(!player.dead && player.health == player.max_health, "the player comes back");
        assert_eq!(player.kind, member(3, 0).kind, "its type kept");
        assert_eq!(player.character, 3, "the member it controlled");
        assert!(player.medkits == 0 && !player.stocked && player.grenades.is_empty(), "the squad's store emptied");
        assert!(squad.0.iter().all(|m| !m.dead && m.health == m.max_health), "the squads come back");
        assert_eq!(squad.0[1].team, damage::BOT_TEAMS[0]);
        assert!(squad.0[1].npc.is_some_and(|n| n.id == 9 && n.fight), "the enemy still fights");
        assert!(std::iter::once(&player).chain(squad.0.iter()).all(|u| u.sim_time == 9.0), "one clock, the latest");
        // (#938) the controlled character's panel opens at the cut with both sounds, nobody else's
        assert_eq!(player.panel_due, Some(super::super::weapon_panel::Start::Loud));
        assert!(squad.0.iter().all(|m| m.panel_due.is_none()));
    }

    /// #796: at a new round the portraits' health flash finds no fall. Each fresh character has
    /// the type's hit points from the round change on (70 and 75 here, sdm_e34's Feral Colonist's
    /// and the Meancast's), so neither the HUD's look before its body loads nor the one after, when
    /// `spawn_unit` sets them again, reads a hit (with `Player::new`'s 100 in between, the second
    /// would).
    #[test]
    fn a_new_rounds_characters_never_read_as_hit() {
        use crate::portrait_parts::{FaceTint, Flash};
        let mut world = World::new();
        let mut player = member(3, 0);
        (player.health, player.max_health) = (70.0, 70.0);
        let mut mate = member(2, 0);
        (mate.health, mate.max_health) = (75.0, 75.0);
        let mut squad = Squad(vec![mate]);
        let mut flashes = [Flash::default(); 2];
        // (one look of the HUD at the player's and the squadmate's portraits)
        let mut look = |player: &Player, squad: &Squad| {
            for (flash, u) in flashes.iter_mut().zip([player, &squad.0[0]]) {
                flash.update(u.health, u.max_health, 1.0 / 15.0);
                assert_eq!(flash.face, FaceTint::White, "{} of {}", u.health, u.max_health);
            }
        };
        look(&player, &squad);
        let mut commands = world.commands();
        next_round(&mut commands, &mut player, &mut squad, None, 2, None);
        world.flush();
        assert_eq!((player.health, player.max_health, squad.0[0].health, squad.0[0].max_health), (70.0, 70.0, 75.0, 75.0));
        look(&player, &squad);
        // (the bodies loaded: `spawn_unit` sets the types' hit points)
        (player.health, player.max_health) = (70.0, 70.0);
        (squad.0[0].health, squad.0[0].max_health) = (75.0, 75.0);
        look(&player, &squad);
    }

    /// `BF_MATCH`'s two limits: minutes in seconds, `-` or 0 for none.
    #[test]
    fn bf_match_parses_its_two_limits() {
        assert_eq!(Rules::parse("1,5"), Rules { time_limit: Some(60.0), score_limit: Some(5), ..Rules::default() });
        assert_eq!(Rules::parse("0.5,-"), Rules { time_limit: Some(30.0), score_limit: None, ..Rules::default() });
        // (the two teams' squads, the squad page's picks)
        assert_eq!(Rules::parse("1,5,0,1,2").squads, [Some(1), Some(2)]);
        assert_eq!(Rules::parse("1,5").squads, [None, None]);
        // (the sixth value is the player's team, #798: 1 for Team 2, anything else Team 1)
        assert_eq!(Rules::parse("1,5,0,1,2,1").team, 1);
        assert_eq!(Rules::parse("1,5,0,1,2,0").team, 0);
        assert_eq!(Rules::parse("1,5,0,1,2").team, 0);
        assert_eq!(Rules::parse("1,5,0,1,2,2").team, 0, "no such team");
        assert_eq!(Rules::parse("1,5,0,1,2,x").team, 0);
        assert_eq!(Rules::parse("0.5,10,2").bots, 2, "two bot squads (play_bots.rs)");
        assert_eq!(Rules::parse("0.5,10,x").bots, 0, "nothing it can read: none");
        assert!(!Rules::parse(",").any(), "neither: an open match");
        assert_eq!(Rules::parse("2,0").score_limit, None, "a 0 is no limit");
        assert_eq!(Rules::parse("x,y"), Rules::default(), "nothing it can read: none");
        assert_eq!(Rules::parse("0.5,10,2").bot_list, [Bot::default(); play_bots::BOTS_MOST], "each bot the default");
        assert_eq!(Rules::parse("0.5,10,2").color, None, "no team: BF_TEAM's, or Blue with bots, is `from_env`'s");
    }

    /// #852: BF_BOTS names each bot's character (drawn, a place, a name or a type key) and team
    /// (a colour, a place or none), No Allegiance where it says none or can't be read, seven at most;
    /// the teams read as the join page's places, in any case.
    #[test]
    fn bf_bots_lists_each_bots_character_and_team() {
        use bf_viewer::bf::hash::h;
        let list = parse_bots("tex:blue; 17:Red ;-:none;Shrike Heavy;mp_flint:3;:green;x:purple");
        assert_eq!(list.len(), 7);
        assert_eq!(list[0], Bot { pick: Pick::Named { name: h("tex"), key: h("tex") }, color: 0, difficulty: None });
        assert_eq!(list[1], Bot { pick: Pick::Place(17), color: 1, difficulty: None });
        assert_eq!(list[2], Bot { pick: Pick::Draw, color: NO_ALLEGIANCE, difficulty: None });
        assert_eq!(list[3], Bot { pick: Pick::Named { name: h("shrikeheavy"), key: h("shrike heavy") }, color: NO_ALLEGIANCE, difficulty: None }, "no team: No Allegiance");
        assert_eq!(list[4], Bot { pick: Pick::Named { name: h("mpflint"), key: h("mp_flint") }, color: 3, difficulty: None });
        assert_eq!(list[5], Bot { pick: Pick::Draw, color: 2, difficulty: None });
        assert_eq!(list[6].color, NO_ALLEGIANCE, "a team it can't read: No Allegiance");
        assert_eq!(parse_bots("1;2;3;4;5;6;7;8;9").len(), play_bots::BOTS_MOST, "seven at most");
        assert!(parse_bots("").is_empty() && parse_bots(" ; ").is_empty());
        assert_eq!([parse_color("Blue"), parse_color("YELLOW"), parse_color("No Allegiance"), parse_color("no_allegiance"), parse_color("none")],
                   [Some(0), Some(3), Some(4), Some(4), Some(4)]);
        assert_eq!([parse_color("4"), parse_color("5"), parse_color("pink")], [Some(4), None, None]);
    }

    /// A score limit ends the match at its count, a time limit at its seconds, and neither where
    /// it isn't set (a match with only a score limit runs on whatever its clock says).
    #[test]
    fn either_limit_ends_a_match() {
        let both = Rules { time_limit: Some(30.0), score_limit: Some(2), ..default() };
        assert_eq!(both.reached(0.0, 0), None);
        assert_eq!(both.reached(10.0, 1), None);
        assert_eq!(both.reached(10.0, 2), Some(End::Score), "two kills: the score limit");
        assert_eq!(both.reached(30.0, 0), Some(End::Time), "half a minute: the time limit");
        assert_eq!(both.reached(30.0, 2), Some(End::Time), "both at once: the time one");
        let score_only = Rules { score_limit: Some(1), ..default() };
        assert_eq!(score_only.reached(9999.0, 0), None, "no time limit");
        assert_eq!(score_only.reached(0.0, 1), Some(End::Score));
        let time_only = Rules { time_limit: Some(2.0), ..default() };
        assert_eq!(time_only.reached(1.99, 99), None, "no score limit");
        assert_eq!(time_only.reached(2.0, 0), Some(End::Time));
    }

    /// #881: live, with one human each of the match's menus stops its clock as it stops the world (the
    /// pause menu, the item list, Squad Command), with two or more none does; the other holders of the
    /// game's clock are no match's menu; the LOADING cover stops it whoever plays, and every other frame
    /// counts its time, the banners and intermissions too (nothing holds the clock under them). Under
    /// BF_CAPTURE it counts the simulation's step, which is 0 already while anything holds the game's clock.
    #[test]
    fn a_match_menu_stops_the_clock_with_one_human() {
        let live = |cover, menu, humans| clock_step(None, 0.25, cover, stopping_menu(menu, humans).is_some());
        for (bit, name) in [(PAUSE_MENU, "the pause menu"), (PAUSE_ITEMS, "the item list"), (PAUSE_SQUAD, "the Squad Command menu")] {
            let menu = match_menu(bit);
            assert_eq!(menu, Some(name));
            assert_eq!(stopping_menu(menu, 1), menu, "one human under {name}");
            assert_eq!(live(false, menu, 1), 0.0, "one human under {name}");
            assert_eq!(live(false, menu, 2), 0.25, "two humans under {name}: the game's rule, the clock runs on");
        }
        for bits in [0, PAUSE_OBJECTIVES, PAUSE_PANELS, PAUSE_LOADING, PAUSE_FREEZE, PAUSE_EDITOR] {
            assert_eq!(match_menu(bits), None, "{bits}: no match's menu");
        }
        assert_eq!(match_menu(PAUSE_ITEMS | PAUSE_LOADING), Some("the item list"));
        assert_eq!(live(false, None, 1), 0.25, "a frame of play, a banner's too");
        assert_eq!(live(true, None, 1), 0.0, "the LOADING cover");
        assert_eq!(live(true, None, 2), 0.0, "the cover whoever plays");
        for (cover, stopped) in [(false, false), (false, true), (true, true)] {
            assert_eq!(clock_step(Some(0.0625), 0.25, cover, stopped), 0.0625, "a capture counts its own step");
        }
        assert_eq!(clock_step(Some(0.0), 0.25, false, true), 0.0, "which is 0 under a hold");
    }

    /// #929: the match's clock takes the real clock's delta, so a long frame counts whole, where Bevy's world clock
    /// (`Time<Virtual>`, `Time` in `Update`) counts 0.25 s of a 1.5 s frame; under a menu none of it.
    #[test]
    fn a_long_frame_counts_whole() {
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(1500)));
        app.update();
        app.update();
        let (time, real) = (app.world().resource::<Time>(), app.world().resource::<Time<Real>>());
        assert_eq!((real.delta_secs(), time.delta_secs()), (1.5, 0.25), "Bevy's cap on the world's clock");
        assert_eq!(match_step(time, real, false, false), 1.5);
        assert_eq!(match_step(time, real, false, true), 0.0, "under a menu");
        assert_eq!(match_step(time, real, true, false), 0.0, "under the LOADING cover");
    }

    /// #929: a single freeze counts `LONGEST_FRAME` (5 s) at most on the match's clock, a shorter stall whole.
    #[test]
    fn a_freeze_counts_five_seconds_at_most() {
        for (stall, counted) in [(1500, 1.5), (4999, 4.999), (5000, 5.0), (3_600_000, 5.0)] {
            let mut app = App::new();
            app.add_plugins(bevy::time::TimePlugin)
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(stall)));
            app.update();
            app.update();
            let (time, real) = (app.world().resource::<Time>(), app.world().resource::<Time<Real>>());
            assert!((real.delta_secs_f64() - stall as f64 / 1000.0).abs() < 1e-6, "{stall} ms real");
            assert!((match_step(time, real, false, false) - counted).abs() < 1e-4, "{stall} ms counts {counted} s");
        }
    }

    /// #881: a menu open n seconds puts a time limit's end n seconds back where there is one human (here
    /// 3 s on frames of 1/8 s: 24 frames), opened once or over and over (nothing is kept from one open to
    /// the next), and doesn't move it where there are two.
    #[test]
    fn a_pause_of_n_seconds_ends_a_timed_match_n_seconds_later() {
        let rules = Rules { time_limit: Some(2.0), ..default() };
        let ends_at = |held: &dyn Fn(u32) -> bool, humans| {
            let mut clock = 0.0;
            (1..200).find(|&frame| {
                let menu = held(frame).then_some("the item list");
                clock += clock_step(None, 0.125, false, stopping_menu(menu, humans).is_some());
                rules.reached(clock, 0).is_some()
            })
        };
        assert_eq!(ends_at(&|_| false, 1), Some(16), "no pause: 2 s of frames");
        assert_eq!(ends_at(&|f| (5..29).contains(&f), 1), Some(40), "3 s of pause, 3 s later");
        // (eight opens of 3 frames, a frame of play after each: 24 frames held again)
        assert_eq!(ends_at(&|f| (5..37).contains(&f) && (f - 5) % 4 != 3, 1), Some(40), "in eight opens, as late");
        assert_eq!(ends_at(&|f| (5..29).contains(&f), 2), Some(16), "two humans: the pause changes nothing");
    }

    /// A limit in minutes is seconds; no rules, no limit; a character alone sets no limit.
    #[test]
    fn rules_are_what_the_screen_set() {
        assert_eq!(Rules::minutes(10), Some(600.0));
        assert_eq!(Rules::minutes(0), Some(0.0));
        let open = Rules { character: Some(1), ..default() };
        assert!(!open.any());
        let limited = Rules { time_limit: Rules::minutes(15), score_limit: Some(10), ..default() };
        assert!(limited.any());
        assert_eq!(limited.time_limit, Some(900.0));
    }

    /// #809: BF_BOTS' third field is a bot's difficulty, the menu's word in any case or a level's n
    /// (-4, 0, 4), the match's where it is left out, empty or can't be read: the data's `easy` and
    /// `normal` are no words of it, and `hard` is HARD, n 0 (as BF_DIFFICULTY's), not the data's
    /// `hard` (n 4, BRUTAL). Each level's n is game-options' value in its place, the fallback's
    /// without the data, and its accuracy for a type of 50 % (FUN_00024ae0) the leads' 0.30, 0.50,
    /// 0.60; 60 % and 70 % (four of Reloaded's own) 0.40 / 0.60 / 0.70 and 0.50 / 0.70 / 0.80.
    #[test]
    fn bf_bots_third_field_is_a_bots_difficulty() {
        use BotDifficulty::{Brutal, Hard, Standard};
        let bots = parse_bots("tex:blue:standard;flint:red:HARD;-:none:Brutal;1:green:-4;2;3::4;4:red: 0 ");
        assert_eq!(bots.iter().map(|b| b.difficulty).collect::<Vec<_>>(),
                   [Some(Standard), Some(Hard), Some(Brutal), Some(Standard), None, Some(Brutal), Some(Hard)]);
        assert_eq!((bots[0].color, bots[5].color), (0, NO_ALLEGIANCE), "the team still the second field, empty No Allegiance");
        let odd = parse_bots("tex:blue:easy;tex:blue:normal;tex:blue:2;tex:blue:-;tex:blue:");
        assert!(odd.iter().all(|b| b.difficulty.is_none()), "the data's names, another n, a dash, empty: the match's");
        assert_eq!(Bot::default().difficulty, None, "BF_MATCH's bots: the match's");
        assert_eq!(BotDifficulty::default(), Standard, "an untouched BOTS page row's, n -4 (#874)");
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        assert_eq!(levels(&game), LEVELS_FALLBACK, "no difficulty-settings: the fallback");
        assert_eq!(BotDifficulty::ALL.map(|d| d.n(levels(&game))), [-4, 0, 4]);
        game.difficulty_settings = Some([-5, 1, 6]);
        assert_eq!(BotDifficulty::ALL.map(|d| d.n(levels(&game))), [-5, 1, 6], "the data's, in place");
        let at = |a: f32| BotDifficulty::ALL.map(|d| (brain::accuracy_at(a, d.n(LEVELS_FALLBACK), false) * 100.0).round() as i32);
        assert_eq!([at(50.0), at(60.0), at(70.0)], [[30, 50, 60], [40, 60, 70], [50, 70, 80]]);
        assert_eq!(BotDifficulty::ALL.map(BotDifficulty::word_id), [0xF756_7DBB, 0xEAFE_233E, 0xEFA9_AE88]);
        assert_eq!(BotDifficulty::ALL.map(|d| (d.label(), d.data_name())), [("STANDARD", "easy"), ("HARD", "normal"), ("BRUTAL", "hard")]);
    }
}
