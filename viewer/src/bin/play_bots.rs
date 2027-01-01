//! The front end's bots (#420, Reloaded's own): a deathmatch's bots, each one character in a slot
//! of its own (#852, below), and the bot squads of the other matches: the squad page's second team
//! (play_multiplayer_menu.rs `Teams`, carried as `Rules::squads` in play_match.rs) is a squad of
//! the game's own, put up to fight the player's, and `BF_MATCH`'s third value may add up to three
//! more (`Rules::bots`), each on a team of its own.
//!
//! **A deathmatch's bots are players** (#852, todo/dm-bots/leads.md §1.2, §5 B). The game's
//! deathmatch has no bots and no AI: each of its 2 to 8 players is one character in a player slot,
//! which the mode's set-up (0x89080) makes on that slot's start point (0x89230: slot i on
//! `start_point<i>`, the table at 0x3f7ef0) on its team's side (the join page's colour + 3, No
//! Allegiance 7: `damage::deathmatch_side`), each player a squad of its own, whatever its colour
//! (`damage::same_squad`: the set-up's 0x8da70 call at 0x890aa). Reloaded's bots take
//! the slots after the player's, so a deathmatch on an arena (an mp map, `testworld::arena`) played
//! by match rules (`Rules::bots`, `Rules::color`) is made so (play.rs `begin_play`):
//!  - **The player** is slot 0, on `start_point0` (where no test hook put it elsewhere), on the side
//!    of the team it joined on the join page (`Rules::color`; Blue for a hook's bots, `BF_TEAM` to
//!    pick).
//!  - **Bot k** (1 to BOTS_MOST, the player manager's eight slots less the player's) is one
//!    character of the join page's Select Character (`bot_characters`, `slot_bots`): a game-options
//!    `<character>`'s dm type (mp_common's `dm` library, with that type's guns) or, after the
//!    game's twenty, one of Reloaded's own fourteen (own_types.rs `DEATHMATCH`, its type in
//!    "reloaded/dm" with its own guns: the product owner's decision of 2026-12-19). It fights with
//!    a level character's brain (#854, `give_brain`, below), on `start_point<k>`
//!    (`start_slots`: its feet on the floor under the point), on the side of its team, at its own
//!    difficulty (below). Each bot is a row of the front end's BOTS page (#809, play_multiplayer_menu.rs
//!    `BotPage`: its character, RANDOM or one of the 34, its team and its difficulty) or a `BF_BOTS`
//!    entry (`Rules::bot_list`). Reloaded's own defaults, where the page's rows start: the map's
//!    recommended most players less one (`map_bots`, a guess), each No Allegiance, each RANDOM: drawn at
//!    random from all 34 (the product owner's decision of 2026-12-19: `pick_bots`), no character
//!    twice and none the player plays or another bot is given. A bot given a character on the page may
//!    play the player's own (the product owner's decision of 2026-12-20). The draw is seeded (`draw_seed`): a real
//!    match draws afresh each time; a capture or a run with a test hook always draws with
//!    `TEST_SEED`, so its bots are the same every run (#240); `BF_BOTS_SEED` pins a seed. No
//!    padlock (#740) keeps a bot from a character, the game's or Reloaded's: the product owner's
//!    call until #848's canisters. A slot whose point the map lacks or someone stands on takes the
//!    farthest free point (`farthest`). No formation places.
//!  - **Who fights whom** is the team table's (0x3ffd80, `damage::hostile`): the colours fight each
//!    other and No Allegiance, No Allegiance fights everyone, two bots on one colour let each other
//!    be. Reloaded's squad-and-bots rule (`damage::bots_hostile`) is off. Each player is a squad
//!    alone (`damage::same_squad`): only the shooter's own blast takes the FRIENDLY share; a hit on
//!    anyone else, a player of its own colour too, takes none.
//!  - **The START check** refuses a match whose players are all one team (FUN_000f23a0 counting
//!    each No Allegiance player a team of its own: `refused`), as the join page does. The join page's
//!    START counts the BOTS page's bots with the player since #809 (play_multiplayer_menu.rs
//!    `start_check`), so a match from the front end never gets this far; `BF_BOTS` with `BF_TEAM` can
//!    still ask for one, and the map then starts with no bots.
//!  - **Its difficulty** (#809, `match_rules::BotDifficulty`): STANDARD, HARD or BRUTAL, the n of
//!    game-options' `<difficulty-settings>` (`easy` -4, `normal` 0, `hard` 4; `match_rules::levels`, the
//!    [-4, 0, 4] fallback without them), which `slot_bot` puts on the bot (`Player::bot_difficulty`) and
//!    the brain takes for the bot's accuracy in the match's n's place (FUN_00024ae0, play_brain.rs
//!    `accuracy_at`: the type's `<ai>` accuracy h_12a04758 / 100 plus 0.05 n, halved when positive,
//!    within half and one and a half of it: 0.30, 0.50 and 0.60 for the game's twenty). That is all
//!    the game's difficulty changes in its AI. The damage step keeps the match's n
//!    (`damage::Difficulty`: 0x125600 steps by the victim's team). A bot no level was set for (a
//!    `BF_MATCH` bot, a `BF_BOTS` entry without a third field) plays at the match's n. `give_brains`
//!    prints a `bots:` line for each bot: its level, its n, its accuracy and where each came from.
//!  - **Its name** (#887, the product owner's of 2026-12-20; the game has no bots, and names its players
//!    by their profiles): its character's, as Select Character and the BOTS page give it
//!    (`bot_characters`), numbered "(1)", "(2)" ... in slot order where two or more of the match's
//!    bots play that character (`number_bots`, once the draw is done and the bots are made:
//!    `spawn_slots`). The player keeps the profile's name and isn't counted. The score board shows
//!    it (play_slots.rs `Slot::display_name`, which the kill message, #886, now uses too:
//!    play_kill_message.rs), and the log lines name a bot by it (`SlotBot::label`).
//!  - **Its brain** (#854, `give_brain`, play_brain.rs `bot`): the game's deathmatch runs no AI
//!    (todo/dm-bots/leads.md §1.1), so a bot runs the campaign brain a level character runs
//!    (play_brain.rs `think`: its sight and contacts, its personality's goals, the attack goals'
//!    approach, cover, fallback and throws, its calls for help and what it hears), made as the game
//!    makes a squad type's brain (FUN_00017b60), its leash on with no bound, in FREEWILL with its
//!    type's personality-freewill, `default` where personality.xml lacks it (FUN_00018390; six of the
//!    game's twenty types, each with a `bots:` line). It has no home (Reloaded's own: the game's squad
//!    brain takes its own point as one, and a bot walked back to where it started after a fight) and
//!    follows no one. `BF_GOAL_WATCH` shows its goals, `BF_BRAIN_LOG` its brain.
//!  - The log's `starts:` lines name each character's point and give its feet's height against the
//!    point's. A bot's respawn and the kill credit are play_slots.rs's (#853: `slot_bot` makes it
//!    again, `respawn_on` puts it on the game's respawn point), and `give_brain` gives the respawned
//!    bot a fresh brain there (#854).
//!
//! Reloaded's own, not the game's: a multiplayer map places no opponents (mp1's and sdm_e40's only
//! characters are the squad's four), and #420 traced no AI opponents in the game's own match. A
//! bot is a `Player` of the squad's four types with `Player::npc`'s fight AI — the test map's NPC
//! tools' (play_testtools.rs `Npc`, `npc_ai`), a brainless level character's goals (play_goals.rs
//! `npc_fight`) — pushed into `Squad`: `spawn_player` gives it its body, weapons and clips, and
//! `update_player` drives it as it drives a test map NPC.
//!
//!  - **Its team**: the team table's TEAM1-TEAM3 (3, 4, 5: damage::BOT_TEAMS), which the game's
//!    table makes hostile to each other already. The squad's team 0 has no row against them, so a
//!    bot match adds it (`damage::set_bot_match`, Reloaded's own rule) while its map plays: the
//!    player's squad and the bots see each other as hostiles, the crosshair locks them, and a
//!    bot's death is the player's side's kill (play_match.rs `Match::deaths`).
//!  - **Where it starts** (#792, `start_match`): each squad together, the squads as far apart as
//!    the map's start points allow, by the game's own two rules for placing its players:
//!     * a squad deathmatch puts member M of team T on the start point named `start_point<T><M>`
//!       (FUN_000884b0, `TEAM_POINTS`). Every sdm map has team 0's four (start_point00-03) together
//!       in one place and team 1's (start_point10-13) in another, 68 to 423 m off. The player's
//!       squad takes the points of the team the player joined (`Rules::team`, #798: the join page's
//!       Team 1 or Team 2, or `BF_MATCH`'s sixth value) and the other team's squad the other's,
//!       each member the point of its number on the squad page (`own_side`; that the page's member
//!       M is the mode's entry M is an inference: what fills the mode's entries isn't traced),
//!       unless someone already stands near them (`team_spots`);
//!     * a squad with no team points (a bot squad: the game has none; the other team's on an mp
//!       map, whose start_point10-13 are a deathmatch's, spread over the map) starts where the game
//!       respawns a deathmatch player (0x8d530): its first on the free point farthest from everyone
//!       placed before it (`farthest`), the rest on the free points within TOGETHER of that one,
//!       nearest first, and past them in formation round it (`spread`), as the player's squad
//!       stands round the player's start.
//!
//!    The player starts where it always has (`player_at_start`: the map's first point, or
//!    `BF_START`'s), its squad in formation round that point, unless the squad takes its team's
//!    points; it doesn't where the player is alone (a deathmatch: the game's player 1 starts on
//!    start_point0, 0x89230, the first point of every mp map's list), on an mp map (no team points),
//!    or where a test hook (`BF_START`, `BF_TEST_GOTO`) or a squad spawn-trigger put it. The log has
//!    a line per squad (`starts: ...`: its points by name and number, how far it is from those
//!    placed before it) and the least distance between two squads. On a map with no start points
//!    (the flat floor) the squads stand in its formation, a place a character, as before #792; on
//!    one with fewer points than squads the squads past them take the farthest point again, in
//!    formation round it (no multiplayer map has so few: 15 to 26 each).
//!
//!    A squad deathmatch's next round (play_match.rs `next_round`, `start_round`) starts the squads
//!    it makes again by the same plan, with the sides swapped every other round where the player's
//!    squad took its team's points: the game's next round flips the squad deathmatch mode's +0xa4
//!    bit 0 (FUN_00088980) before both teams are made again, and FUN_000884b0 then gives team T
//!    the points of team 1 - T. Each character of the player's side goes by its own member number,
//!    whoever control was handed to (`MatchStart`); where the side took no team points, each
//!    starts where it stood at the match's start.
//!  - **What it does**: `npc_fight` walks it in to its gun's range and `npc_ai` aims and fires at
//!    a hostile in its sight (its type's sight distance and field of view), as a test map NPC set
//!    to fight: a squad stands where it starts until one of them sees an enemy. Since #854 the route
//!    the approach or pursuit of one of a type of its own plans lasts from frame to frame
//!    (play_follow.rs `let_go_followed`); one of the squad's four types, which no drive walks, drops
//!    it each frame as before, and stands and fires. Not on a squad deathmatch map since #936: every
//!    character of these squads has a deathmatch bot's brain there and hunts (`give_squad_brains`,
//!    Reloaded's own, temporary until #856), and the drive walks a squad type's too (play_enemies.rs
//!    `driven`).
//!
//! The squads are the game's own (game-options' `<squad>` list, the five the front end's squad
//! page offers first: Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson
//! Platoon), each member the type its entry's character names in the squad's library, and
//! Reloaded's own thirteen after them (`character_class::RELOADED_SQUADS`, #795): the four squads
//! of classes (the Terrorist Cell, the Kingman Posse, the Mutant Horde and the V-Squad), each
//! member the type of its seat, and the nine presets the test map's squad menu offers too (the
//! McTavish Clan, The Red Hand, the Ferguson Militias, Ghent's Crew, the Feral Outcast Pack, the
//! Feral Colonist Pack, the Hunter Lodge, the Shrike Assault Team and the Seer Zealots), each
//! member its type with its loadout in place of its type's guns
//! (`team_squad`, `TeamSquad`). A Reloaded squad's members sit round the radar at
//! `character_class::OWN_PLACES`, the leader at Tex's place (play.rs `begin_play`); the other
//! team's keep their member numbers, as the game's squads' do.
//!
//! Test hooks: `BF_MATCH`'s third value (play_match.rs `Rules::parse`), `"0.5,10,2"` for two extra
//! squads, and its fourth and fifth the two teams' squads (`team_squad`, the squad page's rows from
//! 0: `"0.5,10,0,0,1"` with Brute Force's against the Feral Hunting Pack's, `"0.5,10,0,1,2"` the
//! Feral Hunting Pack's against the Shrike Raiders', `"0.5,10,0,9,14"` the McTavish Clan's against
//! the Feral Colonist Pack's). `BF_START=<n>` starts the player's squad at
//! point n, in formation round the player, and the other squads spread from there.
//! `BF_BOTS_START=<n>` starts them as before #792, for the recipes written then that put the player
//! beside the bots (`BF_BOTS_START=1` gives those starts back): the player's side as `BF_START`
//! leaves it, the bot squads on the map's points in list order from n on and the other team's
//! squad after them (`bots_start`), and a squad deathmatch's next rounds as before #792 too
//! (`start_round`). play_match.rs's `BF_MATCH_ROUND=<s>[@0|@1|@tie][,...]` ends the rounds at
//! those times of the match's clock with nobody dead (each next round 4 s on, after its banner,
//! #800), to look at where they start without a fight.
//!
//! A deathmatch's (#852): with `BF_DEATHMATCH=1` on an arena, `BF_MATCH`'s third value is that many
//! bots, each the default (`"0.5,-,7"`: seven); `BF_BOTS="<character>:<team>[:<difficulty>];..."` lists
//! them, a character, a team and (#809) a difficulty each (play_match.rs `parse_bots`:
//! `"tex:blue;flint:blue;-:none"`; `"edward kingman;mp_lesser_priest;33"` three of Reloaded's own, by
//! name, type key and place; `"tex:blue:brutal;flint:red:standard"`, the difficulty the menu's word or
//! a level's n, -4, 0 or 4, the match's where it is left out);
//! `BF_TEAM=<team>` is the player's (`parse_color`: blue, red, green, yellow, none, or 0 to 4); and
//! `BF_BOTS_SEED=<n>` seeds the draw of the bots a hook leaves to chance (`SEED_HOOK`: the log's
//! `bots: the draw's seed ...` line gives a match's, to draw it again), `fresh` for a real match's.
//! `BF_START` and `BF_TEST_GOTO` keep the player where they put it; `BF_BOTS_START=<n>` puts bot k on
//! the map's point n + k - 1 in list order, as `place` puts the old recipes' bots.

use std::ops::Range;

use bf_viewer::bf::hash::h;

use super::*;

/// The characters in a bot squad: the game's four to a squad (`SQUAD`), one of the squad's own
/// types each, in `CHARACTERS`' order.
pub const SQUAD_SIZE: usize = SQUAD;

/// How many bot squads a match may add: one to each of the table's TEAM1-TEAM3.
pub const SQUADS_MAX: usize = damage::BOT_TEAMS.len();

/// The most bots a deathmatch puts up (#852): the game's set-up (0x89080) walks the player
/// manager's eight slots (its count, 8, at 0x890c0), and the player holds the first, so seven more.
pub const BOTS_MOST: usize = 7;

/// The bots a deathmatch on a map starts with from the front end (#852: the BOTS row once the map
/// is picked, play_menu.rs `missions_input`, until the player has changed the row, #883:
/// play_multiplayer_menu.rs `Setup::map_picked`): the most players its level record recommends
/// (dm-data h_0398b8bf, `CampaignLevel::players`, "Recommended for %d - %d players.": mp1 4; mp2,
/// mp6, mp7 and mp8 6; mp3 and mp4 8) less the player's slot, 1 to BOTS_MOST. Reloaded's own
/// default, a guess (the product owner's call); the BOTS page (#809) then shows that many of its
/// rows, the others kept as they were.
pub fn map_bots(most: usize) -> usize {
    most.saturating_sub(1).clamp(1, BOTS_MOST)
}

/// The start point of each deathmatch slot, by slot: `start_point0` .. `start_point7`, the table
/// at 0x3f7ef0 that 0x89230 walks beside the slots as it makes their characters (read from
/// default.xbe: 0xf6710c40 ... 0x121599e3, the hashes of those names). The player is slot 0 and bot
/// k slot k. Every arena (mp1-mp8) has all eight among its 15 or 16.
pub const SLOT_POINTS: [u32; BOTS_MOST + 1] = [h("start_point0"), h("start_point1"), h("start_point2"), h("start_point3"),
                                               h("start_point4"), h("start_point5"), h("start_point6"), h("start_point7")];

/// A deathmatch bot as `slot_bots` finds it (#852): its slot, the character it plays and its team.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotBot {
    /// its slot, 1 to BOTS_MOST (the player's is 0): the game's slot of that number, which starts on
    /// `SLOT_POINTS[slot]`
    pub slot: usize,
    /// its character's type: a game-options `<character>`'s `archetype` (mp_common's deathmatch
    /// library `dm`, `mp_tex` ...) or the type key of one of Reloaded's own deathmatch characters
    /// (`DmCharacter::type_key`, `mp_edward_kingman` ..., its type in "reloaded/dm"), with that
    /// type's guns (`inventory_of`)
    pub kind: u32,
    /// the character's name (game-options' string, "Shrike Heavy"; Reloaded's own
    /// `DmCharacter::name`, "Edward Kingman")
    pub name: String,
    /// its place among the match's bots that play its character (#887: `number_bots`, in slot order
    /// from 1), which its name shows (`display_name`); None where no other bot plays it, and until
    /// `spawn_slots` has made the bots and numbered them
    pub number: Option<usize>,
    /// its team, a place in `match_rules::TEAM_COLORS` (its side `damage::deathmatch_side`)
    pub color: usize,
    /// its own difficulty (#809, its row's `Bot::difficulty`) and that level's n (`match_rules::levels`:
    /// game-options' `<difficulty-settings>`, or the [-4, 0, 4] fallback), which `slot_bot` puts on the
    /// bot; None for the match's n
    pub difficulty: Option<(match_rules::BotDifficulty, i64)>,
}

impl SlotBot {
    /// The name the screen and the log give it (#887, Reloaded's own): its character's (`name`), with
    /// its number where another bot plays the same character, "Feral Shaman (2)": the form of the
    /// score board's two squads of one name (FUN_000f9e10, with two spaces there), one space, as the
    /// ticket writes it.
    pub fn display_name(&self) -> String {
        self.number.map_or_else(|| self.name.clone(), |n| format!("{} ({n})", self.name))
    }

    /// Its name in the log: "bot <slot> (<name>, <team>)", the name `display_name`'s (#887), the slot
    /// the test hooks' (`BF_TEST_HURT`'s `by=npc<k>`).
    pub fn label(&self) -> String {
        format!("bot {} ({}, {})", self.slot, self.display_name(), match_rules::TEAM_COLORS[self.color.min(match_rules::NO_ALLEGIANCE)])
    }
}

/// Numbers the bots of a match that play the same character (#887, the product owner's rule): each of
/// them gets its place among them, from 1 in `bots`' order (the slots'), and a bot whose character no
/// other plays gets none. Characters are told apart by their names, so no two bots go by one name (no
/// two of the 34 share one). The player isn't among them: a bot playing the player's own character
/// gets no number for it.
pub fn number_bots(bots: &mut [SlotBot]) {
    let numbers: Vec<Option<usize>> = (0..bots.len())
        .map(|i| {
            let of = bots.iter().filter(|b| b.name == bots[i].name).count();
            (of > 1).then(|| 1 + bots[..i].iter().filter(|b| b.name == bots[i].name).count())
        })
        .collect();
    for (b, n) in bots.iter_mut().zip(numbers) {
        b.number = n;
    }
}

/// The characters a deathmatch bot may play (#852), in Select Character's order, each its type's
/// key and its name: game-options' `<character>` list (`Game::option_characters`, the join
/// page's twenty, Tex first: its `mp_*` archetype, the data's string for its name), then Reloaded's
/// own fourteen (own_types.rs `DEATHMATCH`, Select Character's values 20 - 33 after the game's:
/// `DmCharacter::type_key`, its type in "reloaded/dm", and `DmCharacter::name`), the product
/// owner's decision of 2026-12-19. A place in it is `Pick::Place`'s (0 Tex .. 19 Hunter Lord, 20
/// Edward Kingman .. 33 Seer Slave). No padlock (#740) leaves a character out: the product owner's
/// call until #848's canisters.
pub fn bot_characters(game: &Game) -> Vec<(u32, String)> {
    let named = |c: &bf_viewer::bf::character::GameCharacter| game.strings.get(&c.name).cloned().unwrap_or_else(|| format!("h_{:08x}", c.archetype));
    game.option_characters.iter().map(|c| (c.archetype, named(c)))
        .chain(bf_viewer::bf::own_types::DEATHMATCH.iter().map(|d| (d.type_key(), d.name().to_string())))
        .collect()
}

/// `BF_BOTS_SEED=<n>`, the test hook (#852): the seed of a deathmatch's draw of its bots'
/// characters (`draw_seed`), a number (decimal, or hex after `0x`) to pin a draw, as the log's
/// `bots: the draw's seed <n> ...` line gives a match's; `fresh` draws as a real match does (a seed
/// of its own each match), in a capture or a test run too.
pub const SEED_HOOK: &str = "BF_BOTS_SEED";

/// The draw's seed in a test run (`draw_seed`): Reloaded's own number (the ticket's), the same in
/// every capture and every run with a test hook, so that their bots repeat (#240,
/// viewer/docs/testtools/captures.md).
pub const TEST_SEED: u64 = 852;

/// Where a match's draw of its bots' characters got its seed (#852, `draw_seed`), for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seeded {
    /// `BF_BOTS_SEED`'s number
    Hook,
    /// a test run's `TEST_SEED`: the variable that makes the run one (play_settings.rs `test_run`)
    Test(String),
    /// a real match's own (`fresh_seed`), or `BF_BOTS_SEED=fresh`'s
    Fresh,
    /// the replayed or restarted match's (#217: the results screen's A and the pause menu's RESTART,
    /// `replay_draw`)
    Replay,
}

impl Seeded {
    /// How the log's `bots: the draw's seed` line says where `seed` came from.
    pub fn describe(&self, seed: u64) -> String {
        match self {
            Seeded::Hook => format!("{SEED_HOOK}'s"),
            Seeded::Test(why) => format!("a test run's ({why}), the same every run; {SEED_HOOK}=<n> draws with another"),
            Seeded::Fresh => format!("this match's own; {SEED_HOOK}={seed} draws the same bots again"),
            Seeded::Replay => "the replayed or restarted match's, so that it has the same bots".to_string(),
        }
    }
}

/// This match's seed (`draw_seed`), for a Replay or a RESTART to draw with again (`replay_draw`).
static LAST_SEED: std::sync::Mutex<Option<u64>> = std::sync::Mutex::new(None);

/// The seed the next `draw_seed` takes instead of one of its own, once (`replay_draw`).
static REPLAYED: std::sync::Mutex<Option<u64>> = std::sync::Mutex::new(None);

/// The next match's bots drawn with this match's seed: the results screen's A Replay and the pause
/// menu's RESTART play the same players, those left to chance too (#217, todo/217-dm-results spec §3 and
/// the product owner's decision of 2026-12-22; Reloaded's own, the game's players being people, whom a
/// replay keeps). Only for a match that draws bots: the next one to draw takes it (play_menu.rs
/// `restart_match`).
pub fn replay_draw() {
    *REPLAYED.lock().unwrap_or_else(|p| p.into_inner()) = *LAST_SEED.lock().unwrap_or_else(|p| p.into_inner());
}

/// A `replay_draw` given up: the map it was for didn't load (play_menu.rs `finish_loading`), so the
/// next match to draw, another one, mustn't take it (#217).
pub fn forget_replay() {
    *REPLAYED.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

/// The seed of this match's draw of its bots' characters (#852: `pick_bots`), and where it came
/// from. `BF_BOTS_SEED`'s number where it is set; `TEST_SEED` in a test run (play_settings.rs
/// `test_run`: `BF_CAPTURE`, `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG` or any `BF_TEST_*`,
/// `BF_MENU_*`, `BF_END_*` or `BF_RESULTS_*` hook), so its bots are the same every run; else a seed of the match's
/// own (`fresh_seed`), so each real match draws its bots afresh. Reloaded has no seed of a match
/// to take it from: every other random stream is seeded with a fixed number or from the simulation
/// (play_determinism.rs). A replayed or restarted match (`replay_draw`, #217) takes the last one's seed.
pub fn draw_seed() -> (u64, Seeded) {
    let replayed = REPLAYED.lock().unwrap_or_else(|p| p.into_inner()).take();
    let (seed, from) = replayed.map(|s| (s, Seeded::Replay)).unwrap_or_else(|| {
        let hook = std::env::var(SEED_HOOK).ok();
        seed_of(hook.as_deref(), settings::test_run(&settings::Env::current()), fresh_seed)
    });
    *LAST_SEED.lock().unwrap_or_else(|p| p.into_inner()) = Some(seed);
    (seed, from)
}

/// `draw_seed`'s rule: `hook` `BF_BOTS_SEED`'s value, `test` why this is a test run (if it is one),
/// `fresh` the maker of a match's own seed. A value it can't read is left out, with a line.
fn seed_of(hook: Option<&str>, test: Option<String>, fresh: impl FnOnce() -> u64) -> (u64, Seeded) {
    if let Some(v) = hook.map(str::trim).filter(|v| !v.is_empty()) {
        if v.eq_ignore_ascii_case("fresh") {
            return (fresh(), Seeded::Fresh);
        }
        let n = match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
            Some(hex) => u64::from_str_radix(hex, 16).ok(),
            None => v.parse::<u64>().ok(),
        };
        match n {
            Some(n) => return (n, Seeded::Hook),
            None => eprintln!("{SEED_HOOK}: {v} isn't a number (or fresh): left out"),
        }
    }
    match test {
        Some(why) => (TEST_SEED, Seeded::Test(why)),
        None => (fresh(), Seeded::Fresh),
    }
}

/// A real match's own seed (`draw_seed`): the system clock's nanoseconds, mixed with how many seeds
/// this run has made before (so two matches in one run differ on a coarse clock too), through
/// `Draw`'s mixing.
fn fresh_seed() -> u64 {
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    Draw(now ^ made.wrapping_mul(0xD1B5_4A32_D192_ED03)).next()
}

/// The random numbers of a draw (#852, `pick_bots`): splitmix64 (Steele, Lea and Flood's
/// generator, Java's `SplittableRandom`), whose numbers follow from its seed alone. Reloaded's own
/// choice: the game draws no bots.
struct Draw(u64);

impl Draw {
    /// The next number.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `n` (above 0): the next number's top 32 bits scaled to `n`.
    fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }
}

/// The bots `rules` asks for in a deathmatch (#852): `Rules::bots` of them (BOTS_MOST at most), bot
/// k (from 1) by `Rules::bot_list[k - 1]`, each one of the characters a bot may play
/// (`bot_characters`: the game's twenty, then Reloaded's fourteen), those left to chance drawn with
/// `seed` (`draw_seed`, `pick_bots`), its team and its difficulty the entry's (the difficulty's n
/// the data's, `match_rules::levels`). The bots' types are loaded with the map's match
/// (`load_match_squads`) before they are made (`spawn_slots`).
pub fn slot_bots(game: &Game, rules: &match_rules::Rules, mine: &[u32], seed: u64) -> Vec<SlotBot> {
    if rules.bots > BOTS_MOST {
        println!("bots: {} asked for, {BOTS_MOST} at most (the player manager's eight slots, the player's the first)", rules.bots);
    }
    pick_bots(&bot_characters(game), &rules.bot_list[..rules.bots.min(BOTS_MOST)], mine, seed, match_rules::levels(game))
}

/// `slot_bots`' picks from `list` (`bot_characters`' keys and names), bot k (from 1) by `asked[k -
/// 1]`: its character by place, by name or type key, or drawn at random (`Pick::Draw`: the product
/// owner's decision of 2026-12-19) with `seed` from the list's characters that no one has yet: not
/// the player's own (`mine`, its type keys), nor one another bot is given by name or place, nor
/// one drawn for a bot before it. With none left (a list shorter than the bots), any but the
/// player's. A bot whose character isn't in the list is left out, with a line. Each keeps its own
/// entry's team and difficulty, the difficulty's n its level's among `levels` (`[easy, normal,
/// hard]`), so a bot left out moves no other bot's.
fn pick_bots(list: &[(u32, String)], asked: &[match_rules::Bot], mine: &[u32], seed: u64, levels: [i64; 3]) -> Vec<SlotBot> {
    use match_rules::Pick;
    // (each bot's character by place or name first, so the draw leaves them out)
    let given: Vec<Option<usize>> = asked.iter().map(|bot| match bot.pick {
        Pick::Draw => None,
        Pick::Place(p) => (p < list.len()).then_some(p),
        Pick::Named { name, key } => list.iter().position(|(k, word)| *k == key || h(&match_rules::letters(word)) == name),
    }).collect();
    let mut taken: Vec<u32> = mine.iter().copied().chain(given.iter().flatten().map(|&p| list[p].0)).collect();
    let mut draw = Draw(seed);
    let mut out = vec![];
    for (k, (bot, given)) in asked.iter().zip(given).enumerate() {
        let slot = k + 1;
        let place = match bot.pick {
            Pick::Draw => {
                let free: Vec<usize> = (0..list.len()).filter(|&p| !taken.contains(&list[p].0)).collect();
                let pool = if free.is_empty() { (0..list.len()).filter(|&p| !mine.contains(&list[p].0)).collect() } else { free };
                let drawn = (!pool.is_empty()).then(|| pool[draw.below(pool.len())]);
                if let Some(p) = drawn {
                    taken.push(list[p].0);
                }
                drawn
            }
            _ => given,
        };
        let Some((kind, name)) = place.map(|p| &list[p]) else {
            println!("bots: bot {slot}: no such character among the {} a bot may play (the game's and Reloaded's own): left out", list.len());
            continue;
        };
        out.push(SlotBot { slot, kind: *kind, name: name.clone(), number: None, color: bot.color.min(match_rules::NO_ALLEGIANCE),
                           difficulty: bot.difficulty.map(|d| (d, d.n(levels))) });
    }
    out
}

/// FUN_000f23a0's count of a match's teams, its START check (FUN_000f2c60): each colour of
/// `colors` (places in `TEAM_COLORS`) one team, each No Allegiance player a team of its own.
pub fn teams_of(colors: impl IntoIterator<Item = usize>) -> usize {
    let mut seen: Vec<usize> = vec![];
    let mut alone = 0;
    for c in colors {
        if c >= match_rules::NO_ALLEGIANCE {
            alone += 1;
        } else if !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen.len() + alone
}

/// "All players may not be on the same team!" (h_f0aa3e49): the START check's refusal of a match
/// whose players, two or more, are all one team (FUN_000f2c60 when FUN_000f23a0 counts fewer than
/// two), as the join page's ready line gives it.
pub const ONE_TEAM: u32 = 0xF0AA_3E49;

/// Whether the game's START check refuses a deathmatch of the player on `mine` and `bots` (#852):
/// two or more players all on one team (`teams_of`, `ONE_TEAM`). The join page refuses such a match
/// from the front end at START (play_multiplayer_menu.rs `start_check`, which counts the BOTS page's
/// bots since #809), so only `BF_BOTS` with `BF_TEAM` gets here with one; `begin_play` then puts no
/// bot up.
pub fn refused(mine: usize, bots: &[SlotBot]) -> bool {
    !bots.is_empty() && teams_of(std::iter::once(mine).chain(bots.iter().map(|b| b.color))) < 2
}

/// Puts the deathmatch's bots into `squad` (#852, `begin_play`), one character each: of its type
/// (`SlotBot::kind`, with its type's guns: `inventory_of`), on its team's side
/// (`damage::deathmatch_side`), set to fight as a test map NPC (`testtools::Npc`, its number its
/// slot; its own random stream, seeded as the test tools seed theirs), a type of its own (not a
/// squad slot: `squad_of`), with no brain yet: `begin_play` gives each one its brain (`give_brains`)
/// once `start_slots` has put it on its point. A bot whose type didn't load with its model is left
/// out, with a line. The ones made are numbered where they share a character (#887, `number_bots`),
/// so a bot left out takes no number. Returns where each one made is in `squad`, with its bot.
pub fn spawn_slots(game: &Game, squad: &mut Squad, bots: &[SlotBot]) -> Vec<(usize, SlotBot)> {
    spawn_loaded(squad, bots, |b| game.character_type(b.kind).is_some_and(|t| game.has_model(t)))
}

/// `spawn_slots` with its test of whether a bot's type is loaded with its model given as `loaded`
/// (`Game::has_model`).
fn spawn_loaded(squad: &mut Squad, bots: &[SlotBot], loaded: impl Fn(&SlotBot) -> bool) -> Vec<(usize, SlotBot)> {
    let mut playing = vec![];
    for b in bots {
        if !loaded(b) {
            println!("bots: {}: its type h_{:08x} isn't loaded with a model: left out", b.label(), b.kind);
            continue;
        }
        playing.push(b.clone());
    }
    number_bots(&mut playing);
    let mut made = vec![];
    for b in playing {
        made.push((squad.0.len(), b.clone()));
        squad.0.push(slot_bot(&b));
    }
    made
}

/// Gives the deathmatch's bots their brains (#854, `begin_play` once `start_slots` has put them on
/// their points; `bots` where they are in `squad`): `give_brain` for each, with the line of its
/// difficulty first (#809, `difficulty_line`; `matched` the match's difficulty, which a bot with no
/// level of its own plays at). Once a match: a respawn gives the bot its brain again but no line.
pub fn give_brains(game: &Game, squad: &mut Squad, bots: &[(usize, SlotBot)], matched: &damage::Difficulty) {
    for (i, b) in bots {
        let accuracy = game.character_type(b.kind).map(|t| t.ai.accuracy);
        println!("bots: {}", difficulty_line(b, accuracy, game.difficulty_settings.is_some(), matched));
        give_brain(game, &mut squad.0[*i], b);
    }
}

/// The `bots:` line of bot `b`'s difficulty (#809), after its label: its level and n and where they
/// came from, the BOTS page's or `BF_BOTS`' level (game-options' `<difficulty-settings>` value in its
/// place, `from_data`, else the [-4, 0, 4] fallback: `match_rules::levels`), or the match's
/// (`matched`, `damage::Difficulty`: its name, "none" on a multiplayer map, a level's word under
/// `BF_DIFFICULTY`, "set" for its number); then the accuracy that gives its brain (`accuracy` its
/// type's `<ai>` h_12a04758, %, as play_brain.rs `bot` makes `Brain::accuracy`; `accuracy_at` with no
/// player's squad, FUN_00024ae0). "bot 1 (Tex, Blue): STANDARD, n -4 (game-options difficulty-settings
/// easy), accuracy 0.30 (its type's 50%, FUN_00024ae0)".
fn difficulty_line(b: &SlotBot, accuracy: Option<f32>, from_data: bool, matched: &damage::Difficulty) -> String {
    let (level, n) = match b.difficulty {
        Some((d, n)) if from_data => (format!("{}, n {n} (game-options difficulty-settings {})", d.label(), d.data_name()), n),
        Some((d, n)) => (format!("{}, n {n} (the [-4, 0, 4] fallback: game-options has no difficulty-settings)", d.label()), n),
        None => (format!("the match's difficulty, n {} ({})", matched.n, matched.name), matched.n),
    };
    let aim = match accuracy {
        Some(a) => format!("accuracy {:.2} (its type's {a}%, FUN_00024ae0)", brain::accuracy_at(a, n, false)),
        None => "no type: no accuracy".to_string(),
    };
    format!("{}: {level}, {aim}", b.label())
}

/// Bot `b`'s brain (#854, play_brain.rs `bot`: a level character's, in FREEWILL, with no home), `p`
/// the bot as `spawn_slots` made it, on its point. Where its type names a personality-freewill that
/// personality.xml lacks (six of the game's twenty: mp_tex, the Confed Marine, the Feral Colonist,
/// the Feral Outcast, the Outcast Shaman and the Hunter Lord), a line says what took its place
/// (FUN_00018390: `default`; `BF_TEST_PERSONALITY`'s where the hook names the bot). A respawn that
/// makes the bot again (#853, play_slots.rs `respawn`) calls this again once it has put it on its
/// point.
pub fn give_brain(game: &Game, p: &mut Player, b: &SlotBot) {
    let Some(ty) = game.character_type(b.kind) else { return };
    if let Some(how) = brain::bot(p, game, ty, b.label()) {
        let by = if how == brain::BY_HOOK { "" } else { " (FUN_00018390)" };
        println!("bots: {}: its type's FREEWILL personality h_{:08x} isn't in personality.xml: {how} (h_{:08x}) in its place{by}",
                 b.label(), ty.ai.personalities[brain::Mode::Freewill.index()], p.enemy.personality);
    }
}

/// A squad deathmatch's other squads hunt (#936). **Temporary, until #856 makes the other team a squad with a leader
/// and followers**, and Reloaded's own rule: every team in the game has a human, whom its AI members follow (#856),
/// so no AI team moves on its own there. Each character that `start`'s squads put in (the other team's, and a test
/// hook's bot squads) gets a deathmatch bot's brain (play_brain.rs `bot`, #854): it fights what it sees with the
/// campaign brain's combat, and after 3 s of calm it hunts the nearest hostile or, with none alive, roams to a
/// start point (#810, play_bot_hunt.rs). There is no formation and no leader. Only on a squad deathmatch map
/// (`throw::squad_deathmatch_map` of `map`); elsewhere they stand as before, fighting on sight.
///
/// Called where the squads are made (`begin_play`, once `start_match` has placed them) and again after a round
/// makes them anew (play_match.rs `rounds`), before their bodies load: a character of a campaign squad type (a
/// hook's bot squads) needs its brain then for its drive's motions (play_enemies.rs `driven`). Each is named
/// "squad bot <n> (<type>)", n its place in the squad's list, as BF_TEST_SQUAD_BRAINS names them (#855).
/// A character that has a brain keeps it (the hook's squads a round doesn't bring back).
pub fn give_squad_brains(game: &Game, squad: &mut Squad, start: &MatchStart, map: &str) {
    if !throw::squad_deathmatch_map(game, map) {
        return;
    }
    let mut given = 0;
    for i in start.added.iter().flat_map(|a| a.at.clone()) {
        let m = &mut squad.0[i];
        if m.brain.is_some() || !m.npc.is_some_and(|n| n.fight) {
            continue;
        }
        let Some(ty) = game.character_type(m.kind) else { continue };
        brain::bot(m, game, ty, format!("squad bot {i} ({})", game.type_label(m.kind)));
        given += 1;
    }
    if given > 0 {
        println!("bots: squad deathmatch: {given} characters of the other squads given a bot's brain, which hunts (#936, until #856)");
    }
}

/// Bot `b` as `spawn_slots` makes it, before its body (`spawn_player` gives it that, its weapons
/// and clips) and its brain (`give_brain`, once it stands on its point), its own difficulty's n on it
/// (`Player::bot_difficulty`, #809: None, the match's, where it has no level); its respawn makes it
/// so again (play_slots.rs `respawn`, #853), its brain given again there and its level kept.
pub(super) fn slot_bot(b: &SlotBot) -> Player {
    let mut p = Player::new(squad_of(b.kind));
    p.kind = b.kind;
    p.bot_difficulty = b.difficulty.map(|(_, n)| n);
    p.team = damage::deathmatch_side(b.color);
    let id = b.slot as u32;
    p.npc = Some(testtools::Npc { id, fight: true, face: 0.0, follow: false });
    p.rng ^= id.wrapping_mul(0x9E37_79B9) | 1;
    p.surface = usize::MAX;
    p
}

/// Starts a deathmatch's characters on their slots' points (#852, `begin_play` once
/// `spawn_slots` has put the bots in `squad`, `bots` where they are): the player on start_point0
/// where `put_player` (no test hook put it elsewhere) and bot k on start_point<k> (`SLOT_POINTS`,
/// 0x89230), each found by its name, its feet on the floor under it (`put`). A slot whose point
/// the map lacks, or someone already stands on (within ON_POINT: the player a hook put there),
/// takes the free point farthest from everyone placed before it (`farthest`, the game's respawn
/// rule, 0x8d530: Reloaded's own use of it here). No formation places. With `BF_BOTS_START=<n>`,
/// bot k on the map's point n + k - 1 in list order instead (`place`, as the recipes before #792 put
/// their bots). Prints a `starts:` line for each character (its point by name and number, how it
/// got it, its feet against the point's height) and the least distance between two.
pub fn start_slots(player: &mut Player, squad: &mut Squad, bots: &[(usize, SlotBot)], put_player: bool) {
    let (starts, names) = map_points();
    start_slots_on(player, squad, bots, put_player, &starts, &names, bots_start());
}

/// `start_slots` on the start points `starts`, named `names` (`map_points`), `hook` the point
/// `BF_BOTS_START` names. With no start points (no arena), each bot in the floor's formation
/// (`place`).
fn start_slots_on(player: &mut Player, squad: &mut Squad, bots: &[(usize, SlotBot)], put_player: bool, starts: &[(Vec3, f32)], names: &[u32],
                  hook: Option<usize>) {
    if starts.is_empty() {
        for (n, (i, _)) in bots.iter().enumerate() {
            place(&mut squad.0[*i], starts, n + 1);
        }
        println!("starts: no start points: the bots in the floor's formation");
        return;
    }
    let points = points_of(starts, names);
    let find = |slot: usize| SLOT_POINTS.get(slot).and_then(|&name| points.iter().position(|p| p.name == name));
    let feet = |p: &Player| p.position + Vec3::Y * GROUND;
    // (the player on its slot's point unless a hook put it)
    let mine = find(0).filter(|_| put_player);
    if let Some(i) = mine {
        put(player, Spot::On(i), starts, world::Body::Player);
    }
    let how_mine = match mine {
        Some(_) => "its slot's point".to_string(),
        None if put_player => "the map's own start, as it has no start_point0".to_string(),
        None => "where a test hook put it".to_string(),
    };
    // (the player's name in the log is its colour's, as a bot's label names its team; each line
    // then gives the side the team table reads)
    let colour = |team: u8| match team {
        3..=7 => match_rules::TEAM_COLORS[(team - 3) as usize].to_string(),
        t => format!("team {t}"),
    };
    let mut lines: Vec<(String, String, Vec<Vec3>)> =
        vec![(format!("you ({})", colour(player.team)),
              format!("side {}, {}, {how_mine}; {}", player.team, nearest_label(feet(player), &points), height_label(feet(player), &points)),
              vec![feet(player)])];
    let mut taken = vec![feet(player)];
    let mut used: Vec<bool> = points.iter().map(|p| on_point(feet(player), p.at)).collect();
    for (k, (i, b)) in bots.iter().enumerate() {
        let own = find(b.slot);
        let (n, how) = match (hook, own.filter(|&n| !used[n])) {
            (Some(from), _) => ((from + k) % points.len(), format!("the map's points in list order from {from} on (BF_BOTS_START)")),
            (None, Some(n)) => (n, "its slot's point".to_string()),
            (None, None) => {
                let why = match own {
                    Some(n) => format!("{} has someone on it", point_label(points[n].name)),
                    None => format!("the map has no {}", point_label(SLOT_POINTS.get(b.slot).copied().unwrap_or(0))),
                };
                (farthest(&points, &used, &taken), format!("the farthest point from those before it ({why})"))
            }
        };
        let u = &mut squad.0[*i];
        if hook.is_some() {
            place(u, starts, n);
        } else {
            put(u, Spot::On(n), starts, world::Body::Character);
        }
        used[n] = true;
        taken.push(feet(u));
        lines.push((b.label(), format!("side {}, {} ({n}), {how}; {}", u.team, point_label(points[n].name), height_label(feet(u), &points)),
                    vec![feet(u)]));
    }
    log(&lines, "", "the characters");
}

/// How a character's feet stand against the start point under them (the nearest across within
/// ON_POINT), for the log: its feet's height and the point's.
fn height_label(feet: Vec3, points: &[Point]) -> String {
    let near = points.iter().map(|p| (p.at.xz().distance(feet.xz()), p)).filter(|&(d, _)| d <= ON_POINT).min_by(|x, y| x.0.total_cmp(&y.0));
    match near {
        Some((_, p)) => format!("feet at y {:.2}, the point's {:.2} ({:+.2})", feet.y, p.at.y, feet.y - p.at.y),
        None => format!("feet at y {:.2}", feet.y),
    }
}

/// A squad deathmatch's team points, by team and member: `start_point<team><member>`. The squad
/// deathmatch mode's set-up (FUN_00088490: FUN_00088610 for team 0, then team 1) makes each
/// member's record with FUN_000884b0, which names member M of team T's start point by writing
/// '0' + T and '0' + M over the last two characters of "start_point00" (0x40dba4), and
/// FUN_0008b300 makes the member there (FUN_0008b190 finds the point by that name, FUN_0008b130).
/// Member M is the mode's entry M of the team (FUN_00088610 walks the four); that the squad page's
/// member M is that entry is an inference (what fills the mode's entries isn't traced). Every sdm
/// map has both teams' four, each team's within 10.1 m of its first; the mp maps name
/// start_point10-13 too, but as a deathmatch's points, tens of metres apart (`team_spots` tells
/// them apart).
const TEAM_POINTS: [[u32; SQUAD_SIZE]; 2] = [
    [h("start_point00"), h("start_point01"), h("start_point02"), h("start_point03")],
    [h("start_point10"), h("start_point11"), h("start_point12"), h("start_point13")],
];

/// How near (m, in 3D) start points stand together: a team's four within it of the team's first
/// are a team's points (`team_spots`), and a squad without them takes the free points within it of
/// its first (`spread`); a team's point with someone already within it isn't taken. Reloaded's own:
/// the widest team in the data (sdm_e13's start_point03, 10.1 m from start_point00) and a little
/// more. A few of an mp map's points pair up within it, on two heights: mp2's start_point6 and
/// start_point11 are 7.6 m apart (2.9 m across, 7.0 m of height), mp1's start_point14 and
/// start_point15 10.0 m (7.5 m across, 6.6 m of height), so a squad can start split across two
/// heights (mp1 with three bot squads: the second on start_point14 at y 36.3 and start_point15 at
/// y 29.8, the other two round the first).
const TOGETHER: f32 = 12.0;

/// How near a start point (m, across the ground: x and z, `on_point`) a character stands on it:
/// one placed there has its feet on the floor under it (`put`, `player_at_start`: `stand_y` from
/// 1 m over the point), centimetres off across, however far down the floor lies (the feet stand
/// 0.66 to 2.18 m under an arena's point, 1.00 under most); 1.5 m leaves room for a point over a
/// slope.
/// Such a point isn't free to the plan (`plan`, `start_slots`), and the log names it as where that
/// character stands (`nearest_label`). No two start points of the data are within it of each
/// other (the nearest, sdm_e34's start_point00 and start_point02, are 2.19 m apart). Reloaded's
/// own. Measured in 3D before #852's review, a point over a low floor wasn't taken by the player a
/// hook stood on it (BF_START=11 on mp2 started a bot 0.0 m from the player).
const ON_POINT: f32 = 1.5;

/// Whether a character whose feet are at `feet` stands on the start point at `point`: within
/// ON_POINT of it across the ground.
fn on_point(feet: Vec3, point: Vec3) -> bool {
    feet.xz().distance(point.xz()) <= ON_POINT
}

/// A squad `spawn_enemy` or `spawn` put into the match, for `start_match`: where its characters
/// are in `Squad` (in member order: member j plays `TeamSquad`'s type j) and, relative to the
/// player's side, the team whose points it starts on where the map has them (`TEAM_POINTS`):
/// 1 for the other team's squad (the team opposite the one the player's side takes), None for a
/// bot squad (the game's squad deathmatch has two teams).
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    pub at: Range<usize>,
    pub team: Option<usize>,
}

/// Put `bots` squads (up to SQUADS_MAX) into the match about to start: each of SQUAD_SIZE
/// characters of the squad's own types, on team `damage::BOT_TEAMS[s]`, set to fight. Called by
/// `begin_play` before the map plays, which then starts them (`start_match`): their bodies,
/// weapons and clips come from `spawn_player` (`spawn_unit`), as any character's. Returns each
/// squad's place in `squad`.
pub fn spawn(squad: &mut Squad, bots: usize) -> Vec<Added> {
    let mut added = vec![];
    for (s, &team) in damage::BOT_TEAMS.iter().enumerate().take(bots.min(SQUADS_MAX)) {
        added.push(Added { at: add(squad, &TeamSquad::default(), team, 1 + s * SQUAD_SIZE), team: None });
        println!("bots: squad {} of {bots}: {SQUAD_SIZE} characters on team {team}", s + 1);
    }
    added
}

/// Put the other team's squad into the match (`begin_play`): the SQUAD_SIZE members the squad page
/// picked for it (`team_squad`: their types, and a preset's loadouts), on `team`, set to fight, their
/// NPC numbers from `id` on (after the extra bot squads'). Its start is `start_match`'s, on team 1's
/// points where the map has them.
pub fn spawn_enemy(squad: &mut Squad, members: &TeamSquad, team: u8, id: usize) -> Added {
    let at = add(squad, members, team, id);
    println!("bots: the other team's squad: {SQUAD_SIZE} characters on team {team}");
    Added { at, team: Some(1) }
}

/// A squad of `members` on `team` (a type None: the slot's own type, as the campaign squad's; a
/// loadout on `enemy.weapons`, which `spawn_unit` arms it with: `inventory_of`), fighting, their NPC
/// numbers from `id`, at the end of `squad`: where they are in it. Each keeps its member number as
/// its slot (`TeamSquad::places` seats the player's side only: the other team's has no radar). Where
/// they start is `start_match`'s.
fn add(squad: &mut Squad, members: &TeamSquad, team: u8, id: usize) -> Range<usize> {
    let first = squad.0.len();
    for (j, (kind, guns)) in members.types.iter().zip(&members.guns).enumerate() {
        let mut b = Player::new(j % SQUAD);
        if let Some(k) = *kind {
            b.kind = k;
        }
        if let Some(list) = guns {
            b.enemy.weapons = Some(list.clone());
        }
        b.team = team;
        b.npc = Some(testtools::Npc { id: 1 + id as u32 + j as u32, fight: true, face: 0.0, follow: false });
        b.surface = usize::MAX;
        squad.0.push(b);
    }
    first..squad.0.len()
}

/// A team's squad as a match plays it (#795, `team_squad`): each member's type and guns, in the
/// squad page's member order (the order the join page's Select Character lists them in, which
/// `Rules::character` and `own_side` go by), and where a Reloaded squad's members sit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamSquad {
    /// each member's type; None: the slot's own (a type the map hasn't loaded with its model)
    pub types: [Option<u32>; SQUAD_SIZE],
    /// each member's guns in place of its type's own: a preset's loadout (`character_class::OwnSquad`,
    /// the guns the test map's squad menu gives it too: play_testsquad.rs `Preset::guns`), or for a
    /// loadout with a gun that can't be held (`gun_choice::gun_usable`) the guns of the type the
    /// member falls back on (`own_team`); None for its type's own (the game's squads and the class
    /// squads, a member whose type isn't loaded)
    pub guns: [Option<Vec<u32>>; SQUAD_SIZE],
    /// the slot (a `CHARACTERS` index: its place round the radar) each member of the player's side
    /// sits at: a Reloaded squad's `character_class::OWN_PLACES`, as the squad menu seats a preset,
    /// the leader at Tex's place (play.rs `take_team`); None for the game's squads, which play.rs
    /// `seat_squad` seats by their types' HUD slots
    pub places: Option<[usize; SQUAD_SIZE]>,
}

/// The members the squad at `place` of the front end's squad list plays as (play_menu.rs
/// `Assets2::squads`): game-options' squad deathmatch squads in the file's order
/// (`Game::option_squads`: Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson
/// Platoon), each member the type its `<squad>` entry's character names (`GameCharacter::squad_type`,
/// the type of that name in the squad's library: #339), then Reloaded's thirteen
/// (`character_class::RELOADED_SQUADS`, #795: the four squads of classes, each member the type of its
/// seat, then the nine presets, each member its type with its loadout), seated at
/// `character_class::OWN_PLACES`. A type the map hasn't loaded with its model keeps its slot's own (the
/// squad menu's rule: play_testsquad.rs `presets`), and its loadout goes with it; a loadout with a gun
/// that can't be held (`gun_choice::gun_usable`: not in the data, or its model doesn't load) is
/// dropped for the guns of the type the member falls back on (`SquadMember::fallback`: a class's
/// own key, its deathmatch type or, for the V-Squad's Confed Marine since #843, its member type's
/// copy under that key with the same guns; the data's type), the member keeping its type and so its seat (`own_team`), with
/// a line ("squads: Red Hand of red_hand: loadout dropped ...") naming the gun and why. Since #832
/// each member's type is its seat's member type in "reloaded/<library>" (`SquadMember::kind`,
/// own_types.rs `own_types`: the seat's slot and skull, and the preset's loadout, which goes on
/// `guns` too).
pub fn team_squad(game: &Game, place: usize) -> Option<TeamSquad> {
    let loaded = |k: u32| game.character_type(k).is_some_and(|t| game.has_model(t));
    if let Some(s) = game.option_squads.get(place) {
        let types = std::array::from_fn(|c| s.members.get(c)
            .and_then(|a| game.option_characters.iter().find(|ch| ch.archetype == *a))
            .map(|ch| ch.squad_type)
            .filter(|&k| loaded(k)));
        return Some(TeamSquad { types, ..default() });
    }
    let s = bf_viewer::bf::character_class::RELOADED_SQUADS.get(place.checked_sub(game.option_squads.len())?)?;
    let members = s.members();
    let types: [Option<u32>; SQUAD_SIZE] = members.map(|m| game.member_type(&m).filter(|&k| loaded(k)));
    let (team, dropped) = own_team(&members, types, |g| gun_choice::gun_usable(game, g),
                                   |m| game.kind_type(m.fallback).and_then(|k| game.character_type(k)).map(|t| t.weapons.clone()));
    for (j, g, why) in dropped {
        let fallback = game.kind_type(members[j].fallback).map_or_else(|| "its type".into(), |k| game.type_label(k));
        eprintln!("squads: {} of {}: loadout dropped for {fallback}'s guns, its seat kept, as its gun {} (h_{g:08x}) can't be held: {why}",
                 members[j].name, s.library(), gun_choice::gun_label(&game.weapons, Some(g)));
    }
    Some(team)
}

/// A Reloaded squad as a match plays it (`team_squad`): `members` its members
/// (`ReloadedSquad::members`), `types` their types as found loaded with their models (each its seat's
/// member type; None: the slot's own), `held` whether a gun can be held (`gun_choice::gun_usable`),
/// `fallback_guns` the guns of the type a member falls back on (`SquadMember::fallback`, where it is
/// loaded). Each member plays its type at its place (`character_class::OWN_PLACES`) with its loadout
/// (`SquadMember::guns`, which its member type carries too) where every gun of it can be held. A
/// loadout with one that can't is dropped whole for the fallback's guns, those it played with before
/// #832 (a class's own, by its own key; the data type's; a tuned member's deathmatch type's), and the member keeps its
/// type, so its seat with it (the seat's slot and skull: own_types.rs `OwnType::make`): as on main, a
/// dropped loadout costs the loadout and nothing else (#832's review). Where the fallback isn't loaded
/// the member keeps its type's own guns, the loadout (which doesn't come about: the fallback is made
/// from the member type's own base, so it is loaded whenever the member type is). Also the dropped
/// loadouts, by member, with the gun that can't be held and why, for the log.
fn own_team(members: &[bf_viewer::bf::character_class::SquadMember; SQUAD_SIZE], types: [Option<u32>; SQUAD_SIZE],
                held: impl Fn(u32) -> Result<(), String>, fallback_guns: impl Fn(&bf_viewer::bf::character_class::SquadMember) -> Option<Vec<u32>>)
                -> (TeamSquad, Vec<(usize, u32, String)>) {
    let mut dropped = vec![];
    let guns = std::array::from_fn(|j| {
        let list = members[j].guns.filter(|g| types[j].is_some() && !g.is_empty())?;
        match list.iter().find_map(|&g| held(g).err().map(|why| (g, why))) {
            None => Some(list.to_vec()),
            Some((g, why)) => {
                dropped.push((j, g, why));
                fallback_guns(&members[j])
            }
        }
    });
    (TeamSquad { types, guns, places: Some(bf_viewer::bf::character_class::OWN_PLACES) }, dropped)
}

/// Puts `b` at the map's start point `n`, a start point a character as `player_at_start` puts the
/// player, facing its way (its feet 1 m over the point: it drops onto the floor there); with no
/// start points, in the flat floor's formation at place `n`. How every squad started before #792:
/// now only with `BF_BOTS_START` (`start_match`, and `start_round` for a squad deathmatch's next
/// round) or on a map with no start points; otherwise the match's start and its rounds are
/// `arrange`'s (`put`).
pub(super) fn place(b: &mut Player, starts: &[(Vec3, f32)], n: usize) {
    let Some(&(at, yaw)) = starts.get(n % starts.len().max(1)) else {
        place_in_formation(b, None, n);
        return;
    };
    b.position = Vec3::new(at.x, at.y + 1.0 - GROUND, at.z);
    b.fall_from = at.y;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    b.prev_xz = Vec2::new(at.x, at.z);
    // (#919: on a start point, as `put`'s. It does nothing here on the arenas: 1 m over the point there is no step up for a
    // wall to refuse, the sweep pushes the body out of one it's in as it falls, and a bot put so on any of their 111 start
    // points lands clear of the walls, on mp4's start_point6 0.5 m off it, where the flag goes off)
    b.start_wall = true;
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

/// A start point as the plan reads it: where it is (`Arena::starts`) and its name
/// (`Arena::start_names`, what `TEAM_POINTS` are looked up by).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub at: Vec3,
    pub name: u32,
}

/// Where the plan starts a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// on start point n (its index in the map's list)
    On(usize),
    /// at formation place k (play.rs `FORMATION`, `place_in_formation`) round start point n,
    /// facing its way: a squad member with no point of its own near its squad's first
    Round(usize, usize),
}

impl Spot {
    /// The start point it's on or round.
    pub fn point(self) -> usize {
        match self {
            Spot::On(n) | Spot::Round(n, _) => n,
        }
    }
}

/// A squad the plan starts: its members' numbers (in the order their spots come back; a team's
/// member M takes start_point<team>M) and the team whose points it takes where the map has them
/// (`TEAM_POINTS`; None: none, it spreads).
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub members: Vec<usize>,
    pub team: Option<usize>,
}

/// Team `team`'s points for `members`, in their order: member M on `start_point<team><M>`
/// (FUN_000884b0), each found by its name and free (not `used`). None, so the squad spreads
/// (`spread`), where one isn't in the map, the team's four aren't together (each within TOGETHER
/// of the team's first: an mp map's start_point10-13 are a deathmatch's), or someone already stands
/// within TOGETHER of one of them (`taken`, their feet).
fn team_spots(points: &[Point], team: usize, members: &[usize], used: &[bool], taken: &[Vec3]) -> Option<Vec<Spot>> {
    let names = TEAM_POINTS.get(team)?;
    let find = |m: usize| names.get(m).and_then(|&name| points.iter().position(|p| p.name == name));
    let first = points[find(0)?].at;
    if (0..names.len()).any(|m| find(m).is_some_and(|i| points[i].at.distance(first) > TOGETHER)) {
        return None;
    }
    let mut spots = vec![];
    for &m in members {
        let i = find(m)?;
        let at = points[i].at;
        if used.get(i).copied().unwrap_or(true) || spots.contains(&Spot::On(i)) || taken.iter().any(|t| t.distance(at) <= TOGETHER) {
            return None;
        }
        spots.push(Spot::On(i));
    }
    Some(spots)
}

/// The start point for the first of a squad with no team points: of the free points (all of them
/// when none is free), the one whose nearest character placed before it (`taken`, their feet) is
/// the farthest, measured in 3D; the earlier in the map's list where two are as far; the first
/// with nobody placed. The game's own respawn rule for a deathmatch player (0x8d530, the player
/// manager's +0x84: the start point whose nearest other player's character, FUN_0008d690's squared
/// 3D distance, is the farthest, a later point taken only when strictly farther; the first point
/// with no player), here from every character placed before it, not the players' alone.
fn farthest(points: &[Point], used: &[bool], taken: &[Vec3]) -> usize {
    let free: Vec<usize> = (0..points.len()).filter(|&i| !used.get(i).copied().unwrap_or(false)).collect();
    let pool = if free.is_empty() { (0..points.len()).collect() } else { free };
    let mut best = (pool.first().copied().unwrap_or(0), f32::NEG_INFINITY);
    for &i in &pool {
        let near = taken.iter().map(|t| t.distance_squared(points[i].at)).fold(f32::INFINITY, f32::min);
        if near > best.1 {
            best = (i, near);
        }
    }
    best.0
}

/// The spots of a squad of `n` with no team points: its first on the `farthest` point, the next on
/// the free points within TOGETHER of it (nearest first, the earlier in the list where two are as
/// near: a team's or a pair of an mp map's), the rest at formation places round it.
fn spread(points: &[Point], n: usize, used: &[bool], taken: &[Vec3]) -> Vec<Spot> {
    if n == 0 || points.is_empty() {
        return vec![];
    }
    let first = farthest(points, used, taken);
    let at = points[first].at;
    let mut near: Vec<(f32, usize)> = (0..points.len())
        .filter(|&i| i != first && !used.get(i).copied().unwrap_or(false))
        .map(|i| (points[i].at.distance(at), i))
        .filter(|&(d, _)| d <= TOGETHER)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut spots = vec![Spot::On(first)];
    let mut round = 0;
    for k in 1..n {
        match near.get(k - 1) {
            Some(&(_, i)) => spots.push(Spot::On(i)),
            None => {
                spots.push(Spot::Round(first, round));
                round += 1;
            }
        }
    }
    spots
}

/// Where `groups` start, in order, each a list of spots in its members' order: a squad with a
/// team on its team's points where it may take them (`team_spots`), else spread from everyone
/// placed before it (`spread`): `taken` (the feet of the characters already in place) and the
/// squads planned before it (a formation member counted at its squad's first). A point is one
/// character's: one someone stands on (within ON_POINT) or the plan gave out isn't free, and only
/// when none is free does a squad go to the farthest of them again. The same map and squads give
/// the same spots (no randomness), so a capture repeats (#240). No points: no spots
/// (`start_match` puts them in the flat floor's formation).
pub fn plan(points: &[Point], taken: &[Vec3], groups: &[Group]) -> Vec<Vec<Spot>> {
    // (a point someone already stands on isn't free)
    let mut used: Vec<bool> = points.iter().map(|p| taken.iter().any(|&t| on_point(t, p.at))).collect();
    let mut taken = taken.to_vec();
    let mut out = vec![];
    for g in groups {
        if points.is_empty() {
            out.push(vec![]);
            continue;
        }
        let spots = g.team.and_then(|t| team_spots(points, t, &g.members, &used, &taken))
            .unwrap_or_else(|| spread(points, g.members.len(), &used, &taken));
        for s in &spots {
            if let Spot::On(i) = *s {
                used[i] = true;
            }
            taken.push(points[s.point()].at);
        }
        out.push(spots);
    }
    out
}

/// The player's side's member numbers, the player's then its squad's in their order in `Squad`:
/// their slots before `seat_squad` moves them round the radar, the squad page's member order (the
/// slot plays that member's type: `begin_play`, `team_squad`), which `start_match` puts them on
/// their team's points by (member M on start_point0M; the game gives the player the member whose
/// type it picked, FUN_00088610). That the squad page's member M is the mode's entry M, whose
/// point FUN_000884b0 names, is an inference: what fills the mode's entries isn't traced. Which
/// team's points they are is `start_match`'s `team`, the one the player joined (`Rules::team`, the
/// other's in the rounds the sides swap): the join page puts its team's squad first in
/// `Rules::squads` whichever it was (play_menu.rs `Menu::rules`). None, so the side starts where
/// `player_at_start` and `squad_at_start` put it, where the player is alone (`deathmatch`: the
/// game's player 1 starts on start_point0, 0x89230's table at 0x3f7ef0, which is the first point
/// of every mp map's list, as `player_at_start` puts it), its squad's spawn-triggers put it
/// (`spawned`), or a test hook does (`BF_START`, `BF_TEST_GOTO`, `BF_BOTS_START`).
pub fn own_side(player: &Player, squad: &Squad, deathmatch: bool, spawned: bool) -> Option<Vec<usize>> {
    if deathmatch || spawned || std::env::var("BF_START").is_ok() || test_goto().is_some() || bots_start().is_some() {
        return None;
    }
    Some(side_characters(player, squad))
}

/// The player's side's slots (`Player::character`), the player's then its squad's in their order
/// in `Squad`: before `seat_squad` the squad page's member numbers (`own_side`), after it the
/// radar's seats, which go with the character (`Home`).
fn side_characters(player: &Player, squad: &Squad) -> Vec<usize> {
    std::iter::once(player.character).chain(squad.0.iter().filter(|m| m.in_squad()).map(|m| m.character)).collect()
}

/// A match's start as `start_match` made it, which `begin_play` keeps for the match's rounds
/// (`start_round`, play_match.rs `next_round`). `Default`: a start with no squads put in.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct MatchStart {
    /// the player's side, a character each (the player's then its squad's)
    home: Vec<Home>,
    /// whether the side took its team's points (`arrange`): its rounds then swap the sides
    teams: bool,
    /// the team the player's side started on (`Rules::team`, #798): its rounds swap from this one
    team: usize,
    /// the squads `spawn_enemy` and `spawn` put in
    added: Vec<Added>,
}

/// A character of the player's side at the match's start (`MatchStart`): its slot
/// (`Player::character` as the radar seats it, which goes with the character: a hand-over, play.rs,
/// swaps the player with the squad member it hands control to), its member number on the squad page
/// (`own_side`; None where the side took none) and where it stood once started.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Home {
    /// its slot (`Player::character`)
    character: usize,
    /// its member number on the squad page, which its team's point goes by (`TEAM_POINTS`)
    member: Option<usize>,
    /// its feet (`Player::position` + GROUND)
    feet: Vec3,
    /// its facing (`Player::yaw`)
    yaw: f32,
    /// whether the start put it on a start point (`Player::start_wall`, #919: not one in formation or on its
    /// squad's spawn-trigger), which its rounds then do too (`stand`)
    start_wall: bool,
}

impl MatchStart {
    /// The member numbers of the player's side as it stands now, the player's then its squad's in
    /// `Squad` order, each found by its character (a hand-over swaps the player with a squad member,
    /// the character going along). None where the side took none (`own_side`) or a character isn't
    /// one of the start's.
    fn members(&self, player: &Player, squad: &Squad) -> Option<Vec<usize>> {
        side_characters(player, squad).iter().map(|&c| self.home.iter().find(|h| h.character == c).and_then(|h| h.member)).collect()
    }
}

/// The map's start points (`Arena::starts`) and their names (`Arena::start_names`); none without
/// an arena.
fn map_points() -> (Vec<(Vec3, f32)>, Vec<u32>) {
    world::arena().map_or_else(|| (vec![], vec![]), |a| (a.starts.clone(), a.start_names.clone()))
}

/// Starts the match's squads (`begin_play`, once `spawn_enemy` and `spawn` have put them in
/// `squad`; see the module notes): the player's side on the points of `team` (`Rules::team`, the
/// team the player joined, 0 or 1) where `side` (`own_side`) has its member numbers and the map has
/// them, then each squad of `added` by the plan (`plan`), from where the player's side stands; with
/// `BF_BOTS_START`, or on a map with no start points (or no arena), as before #792
/// (`legacy_firsts`). Prints a line per squad and the least distance between two squads (`arrange`,
/// `log`). Returns the start for the rounds.
pub fn start_match(player: &mut Player, squad: &mut Squad, side: Option<&[usize]>, team: usize, added: Vec<Added>) -> MatchStart {
    let (starts, names) = map_points();
    start_match_on(player, squad, side, team, added, &starts, &names, bots_start())
}

/// `start_match` on the start points `starts`, named `names` (`map_points`), `hook` the point
/// `BF_BOTS_START` names.
#[allow(clippy::too_many_arguments)]
fn start_match_on(player: &mut Player, squad: &mut Squad, side: Option<&[usize]>, team: usize, added: Vec<Added>,
                  starts: &[(Vec3, f32)], names: &[u32], hook: Option<usize>) -> MatchStart {
    // (as before #792, BF_BOTS_START's points in list order; and with no start points, the flat
    // floor's, or no arena, its formation, a place a character: `place`)
    let legacy = hook.or_else(|| starts.is_empty().then_some(1));
    if let Some(from) = legacy {
        for (g, first) in added.iter().zip(legacy_firsts(&added, from)) {
            for (j, i) in g.at.clone().enumerate() {
                place(&mut squad.0[i], starts, first + j);
            }
        }
        if starts.is_empty() {
            println!("starts: no start points: the squads in the floor's formation");
            return MatchStart { added, team, ..default() };
        }
    }
    let points = points_of(starts, names);
    let side = side.filter(|_| legacy.is_none());
    let (teams, home) = arrange(player, squad, starts, &points, side, team, false, None, &added, legacy, "");
    MatchStart { home, teams, team, added }
}

/// The start of a squad deathmatch's next round (play_match.rs `next_round`, once it has made the
/// player and the characters of `respawned`, their places in `squad`, afresh; `round` the new
/// round's number, 2 for the first after the start): `start`'s plan again (`start_round_on`).
/// With `BF_BOTS_START`, or no `start`, as before #792: the player on the map's first point and
/// the others on the points after it, in `respawned`'s order (`place`); with no start points,
/// where they were made.
pub fn start_round(player: &mut Player, squad: &mut Squad, start: Option<&MatchStart>, respawned: &[usize], round: u32) {
    let (starts, names) = map_points();
    if starts.is_empty() {
        return;
    }
    if let Some(start) = start.filter(|_| bots_start().is_none()) {
        start_round_on(player, squad, start, respawned, round, &starts, &names);
        return;
    }
    place(player, &starts, 0);
    for (n, &i) in respawned.iter().enumerate() {
        place(&mut squad.0[i], &starts, n + 1);
    }
    println!("starts: round {round}: the player on the map's point 0 and the {} made again on the points after it, \
              as before #792 (BF_BOTS_START)", respawned.len());
}

/// `start_round`'s plan on the start points `starts`, named `names`: the match's start again
/// (`arrange`) for its squads all of whose characters were made again, each character of the
/// player's side by its own member number however control was handed round
/// (`MatchStart::members`), with the sides swapped every other round where the side took its
/// team's points (`MatchStart::teams`): the game's next round flips the squad deathmatch mode's
/// +0xa4 bit 0 (FUN_00088980) before both teams are made again, and FUN_000884b0 then gives team T
/// the points of team 1 - T. A side that took none starts where it started the match, each
/// character where it stood (`Home`).
fn start_round_on(player: &mut Player, squad: &mut Squad, start: &MatchStart, respawned: &[usize], round: u32,
                  starts: &[(Vec3, f32)], names: &[u32]) {
    let points = points_of(starts, names);
    let swap = start.teams && round % 2 == 0;
    let groups: Vec<Added> = start.added.iter()
        .filter(|g| !g.at.is_empty() && g.at.clone().all(|i| respawned.contains(&i)))
        .cloned().collect();
    let side = start.members(player, squad);
    arrange(player, squad, starts, &points, side.as_deref(), start.team, swap, Some(&start.home), &groups, None,
            &format!("round {round}: "));
}

/// The map's start points for the plan: each one's place (`Arena::starts`) and name
/// (`Arena::start_names`).
fn points_of(starts: &[(Vec3, f32)], names: &[u32]) -> Vec<Point> {
    starts.iter().enumerate().map(|(i, &(at, _))| Point { at, name: names.get(i).copied().unwrap_or(0) }).collect()
}

/// Starts the player's side and the squads of `groups` and prints the lines (`start_match_on`,
/// `start_round_on`): the side on its team's points where `side` has its member numbers (the
/// player's then its squad's) and the map has them (`team`'s, the other's when `swap`), else each
/// character at its `home` where given (a round: where it stood at the match's start) or where it
/// stands; then each squad by `plan` from there (a squad with a team on the other team's points
/// from the side's, as its `Added::team` says), or with `legacy` (`BF_BOTS_START`) where `place`
/// put them already
/// (the spots for the log alone). `prefix` begins each line after `starts: ` (a round's number).
/// Returns whether the side took team points and where each of its characters stands (`Home`, with
/// its member number from `side`).
#[allow(clippy::too_many_arguments)]
fn arrange(player: &mut Player, squad: &mut Squad, starts: &[(Vec3, f32)], points: &[Point], side: Option<&[usize]>, team: usize,
           swap: bool, home: Option<&[Home]>, groups: &[Added], legacy: Option<usize>, prefix: &str) -> (bool, Vec<Home>) {
    let mates: Vec<usize> = (0..squad.0.len()).filter(|&i| squad.0[i].in_squad()).collect();
    // (the team whose points the player's side takes: its own, the other's when the sides swap)
    let side_team = team ^ usize::from(swap);
    // (the player's squad on its team's points: the player's member number first)
    let mine = side.filter(|m| m.len() == mates.len() + 1)
        .and_then(|m| team_spots(points, side_team, m, &vec![false; points.len()], &[]));
    if let Some(spots) = &mine {
        put(player, spots[0], starts, world::Body::Player);
        for (&i, &s) in mates.iter().zip(&spots[1..]) {
            put(&mut squad.0[i], s, starts, world::Body::Character);
        }
    } else if let Some(home) = home {
        // (each character where it stood: a hand-over has swapped the player with a squad member)
        let at = |b: &Player| home.iter().find(|h| h.character == b.character);
        let first = at(player);
        stand(player, first);
        for &i in &mates {
            let its = at(&squad.0[i]);
            stand(&mut squad.0[i], its);
        }
    }
    let feet = |p: &Player| p.position + Vec3::Y * GROUND;
    let side_feet: Vec<Vec3> = std::iter::once(&*player).chain(mates.iter().map(|&i| &squad.0[i])).map(feet).collect();
    let planned: Vec<Vec<Spot>> = match legacy {
        // (where `place` put them, for the log)
        Some(from) => groups.iter().zip(legacy_firsts(groups, from))
            .map(|(g, first)| (0..g.at.len()).map(|j| Spot::On((first + j) % points.len())).collect()).collect(),
        None => {
            let teams: Vec<Group> = groups.iter().map(|g| Group { members: (0..g.at.len()).collect(), team: g.team.map(|t| t ^ side_team) }).collect();
            let planned = plan(points, &side_feet, &teams);
            for (g, spots) in groups.iter().zip(&planned) {
                for (i, &s) in g.at.clone().zip(spots) {
                    put(&mut squad.0[i], s, starts, world::Body::Character);
                }
            }
            planned
        }
    };
    // the log: the player's side, then each squad, as they stand now
    let who = if mates.is_empty() { "you" } else { "your squad" };
    let at_side = match &mine {
        Some(spots) => format!("{}, team {side_team}'s points", spots_label(spots, points)),
        None => {
            let how = if home.is_some() { "where it started the match" } else { "its own start" };
            match round_label(&side_feet[1..], points) {
                Some(round) => format!("{}, {} round {round}, {how}", nearest_label(side_feet[0], points), mates.len()),
                None => format!("{}, {how}", nearest_label(side_feet[0], points)),
            }
        }
    };
    let mut lines: Vec<(String, String, Vec<Vec3>)> = vec![(who.to_string(), at_side, side_feet)];
    let mut bots = 0;
    for (g, spots) in groups.iter().zip(&planned) {
        let name = match g.team {
            Some(_) => "the other team's squad".to_string(),
            None => {
                bots += 1;
                format!("bot squad {bots}")
            }
        };
        let how = match (legacy, g.team.map(|t| t ^ side_team).filter(|&t| on_team_points(spots, points, t))) {
            (Some(from), _) => format!("the map's points in list order from {from} on, as before #792 (BF_BOTS_START)"),
            (None, Some(t)) => format!("team {t}'s points"),
            (None, None) => "the farthest point from those before it".to_string(),
        };
        lines.push((name, format!("{}, {how}", spots_label(spots, points)), g.at.clone().map(|i| feet(&squad.0[i])).collect()));
    }
    log(&lines, prefix, "the squads");
    let home = std::iter::once(&*player).chain(mates.iter().map(|&i| &squad.0[i])).enumerate()
        .map(|(k, p)| Home { character: p.character, member: side.and_then(|s| s.get(k).copied()), feet: feet(p), yaw: p.yaw, start_wall: p.start_wall })
        .collect();
    (mine.is_some(), home)
}

/// Puts `b` back where a character of the player's side stood at the match's start (`at`; None:
/// where it is), facing that way, its camera behind it, as `put` does, and on a start point again
/// only where that was one (`Home::start_wall`).
fn stand(b: &mut Player, at: Option<&Home>) {
    let Some(&Home { feet, yaw, start_wall, .. }) = at else { return };
    b.position = feet - Vec3::Y * GROUND;
    b.prev_xz = feet.xz();
    b.start_wall = start_wall;
    b.fall_from = feet.y;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

/// Whether `spots`, a squad's members 0, 1, 2 ... in order, are team `team`'s points (member M on
/// `start_point<team><M>`: `team_spots`), for the log.
fn on_team_points(spots: &[Spot], points: &[Point], team: usize) -> bool {
    let Some(names) = TEAM_POINTS.get(team) else { return false };
    !spots.is_empty() && spots.iter().enumerate().all(|(m, s)| match *s {
        Spot::On(i) => names.get(m).is_some_and(|&n| points.get(i).is_some_and(|p| p.name == n)),
        Spot::Round(..) => false,
    })
}

/// Test hook: `BF_BOTS_START=<n>` starts a match's squads as before #792, for the recipes written
/// then that put the player beside the bots (`BF_BOTS_START=1` gives their starts back): the
/// player's side where `player_at_start` and `squad_at_start` put it (`own_side`), and the other
/// squads on the map's start points in list order from point n on (`legacy_firsts`, `place`).
fn bots_start() -> Option<usize> {
    std::env::var("BF_BOTS_START").ok().and_then(|v| v.trim().parse().ok())
}

/// The start point number (`place`'s n, the map's list wrapping) of the first of each squad of
/// `added` as before #792 (`BF_BOTS_START`, and the flat floor), its members on the ones after it:
/// the bot squads one after the other from `from` on, the other team's squad after them, as
/// `spawn` and `spawn_enemy` numbered them then.
fn legacy_firsts(added: &[Added], from: usize) -> Vec<usize> {
    let bots = added.iter().filter(|g| g.team.is_none()).count();
    let mut s = 0;
    added.iter().map(|g| match g.team {
        Some(_) => from + bots * SQUAD_SIZE,
        None => {
            s += 1;
            from + (s - 1) * SQUAD_SIZE
        }
    }).collect()
}

/// Prints `arrange`'s lines (and `start_slots_on`'s): each squad or character (its name, where it
/// starts, its characters' feet) and how far it stands from those before it, then the least
/// distance between two (3D, between their nearest characters), `what` naming them ("the squads",
/// "the characters"); `prefix` after `starts: ` (a round's number).
fn log(lines: &[(String, String, Vec<Vec3>)], prefix: &str, what: &str) {
    let apart = |a: &[Vec3], b: &[Vec3]| a.iter().flat_map(|p| b.iter().map(move |q| p.distance(*q))).fold(f32::INFINITY, f32::min);
    let mut least: Option<(f32, usize, usize)> = None;
    for (n, (name, at, feet)) in lines.iter().enumerate() {
        let before = (0..n).map(|m| (apart(feet, &lines[m].2), m)).min_by(|x, y| x.0.total_cmp(&y.0));
        match before {
            Some((d, m)) => {
                println!("starts: {prefix}{name}: {at}; {d:.1} m from {}", lines[m].0);
                if least.is_none_or(|l| d < l.0) {
                    least = Some((d, m, n));
                }
            }
            None => println!("starts: {prefix}{name}: {at}"),
        }
    }
    if let Some((d, m, n)) = least {
        println!("starts: {prefix}{what} {d:.1} m apart at the least ({} and {})", lines[m].0, lines[n].0);
    }
}

/// A squad's spots for the log: each point's name and number, then how many stand round its first.
fn spots_label(spots: &[Spot], points: &[Point]) -> String {
    let on: Vec<String> = spots.iter().filter_map(|s| match *s {
        Spot::On(i) => Some(format!("{} ({i})", point_label(points[i].name))),
        Spot::Round(..) => None,
    }).collect();
    let round = spots.iter().filter(|s| matches!(s, Spot::Round(..))).count();
    if round == 0 { on.join(", ") } else { format!("{}, {round} round it", on.join(", ")) }
}

/// What the player's squad stands round, for the log (`feet`: its members' feet; None without
/// any): the point its formation is made round (`formation_point`), wherever the player stands,
/// where their middle is within TOGETHER of it, across; else that middle (a squad its
/// spawn-triggers put). Not the point nearest their middle: an sdm map's team points lie 2 to 6 m
/// apart, nearer than a formation's members stand from its point.
fn round_label(feet: &[Vec3], points: &[Point]) -> Option<String> {
    if feet.is_empty() {
        return None;
    }
    let mid = feet.iter().copied().sum::<Vec3>() / feet.len() as f32;
    let n = formation_point(points.len());
    Some(points.get(n).filter(|p| p.at.xz().distance(mid.xz()) <= TOGETHER)
        .map_or_else(|| format!("({:.1}, {:.1}, {:.1})", mid.x, mid.y, mid.z), |p| format!("{} ({n})", point_label(p.name))))
}

/// The start point (its number in the map's list of `len`) the player's squad is made in formation
/// round at a map's start: `BF_START`'s, else the first, as play.rs `squad_at_start` reads it.
fn formation_point(len: usize) -> usize {
    std::env::var("BF_START").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0) % len.max(1)
}

/// The start point a character stands on, for the log: the nearest within ON_POINT (across),
/// else where it stands.
fn nearest_label(feet: Vec3, points: &[Point]) -> String {
    points.iter().enumerate().map(|(i, p)| (p.at.xz().distance(feet.xz()), i)).filter(|&(d, _)| d <= ON_POINT)
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map_or_else(|| format!("({:.1}, {:.1}, {:.1})", feet.x, feet.y, feet.z), |(_, i)| format!("{} ({i})", point_label(points[i].name)))
}

/// A start point's name for the log: `start_point<n>` as the data names them (0 to 29, and 00 to
/// 03 for team 0's four), else its hash.
fn point_label(name: u32) -> String {
    (0..100).map(|n| format!("start_point{n}")).chain((0..10).map(|n| format!("start_point0{n}")))
        .find(|s| h(s) == name).unwrap_or_else(|| format!("h_{name:08x}"))
}

/// Puts `b` at `spot`: on its start point, its feet on the floor there (`stand_y` from 1 m over
/// it, as `player_at_start` stands the player; `body` the floors it stands on), or at its formation
/// place round it (`place_in_formation`); facing the point's way, a fighting NPC's idle facing too.
fn put(b: &mut Player, spot: Spot, starts: &[(Vec3, f32)], body: world::Body) {
    let Some(&(at, yaw)) = starts.get(spot.point()) else { return };
    match spot {
        Spot::On(_) => {
            b.position = Vec3::new(at.x, stand_y(at.x, at.z, at.y + 1.0, body) - GROUND, at.z);
            b.prev_xz = Vec2::new(at.x, at.z);
            b.start_wall = true;
        }
        Spot::Round(_, k) => place_in_formation(b, Some((at, yaw)), k),
    }
    b.fall_from = b.position.y + GROUND;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

/// Where a deathmatch slot's character made again stands (play_slots.rs `respawn`, #853): the point
/// `respawn_on_points` picks on the map's start points (`map_points`). None on a map with none.
pub(super) fn respawn_on(b: &mut Player, others: &[Vec3], body: world::Body) -> Option<(usize, String, Vec3)> {
    let (starts, names) = map_points();
    respawn_on_points(b, others, body, &starts, &names)
}

/// Puts `b` on the start point a deathmatch player respawns on, its feet on the floor under it and
/// facing its way (`put`; `body` the floors it stands on): the player manager's 0x8d530, which
/// FUN_0008b190 asks once a slot's record names no point (a deathmatch's record has its name
/// cleared after the first spawn): of every start point of the map's list, the one whose nearest
/// other slot's character is the farthest (FUN_0008d690's squared distance in x, y and z to each
/// slot's character but the respawning one's own, a dead one's body too: `others`, their feet), a
/// later point only when strictly farther, the first with nobody else; none is left out for
/// someone standing on it (`farthest` with no point used). The point's number, its name for the log
/// and where it is; None with no start points (`starts`, named `names`), `b` left where it was made.
pub(super) fn respawn_on_points(b: &mut Player, others: &[Vec3], body: world::Body, starts: &[(Vec3, f32)], names: &[u32])
                                -> Option<(usize, String, Vec3)> {
    if starts.is_empty() {
        return None;
    }
    let points = points_of(starts, names);
    let n = farthest(&points, &vec![false; points.len()], others);
    put(b, Spot::On(n), starts, body);
    Some((n, point_label(points[n].name), points[n].at))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three squads are the game's four characters each, on the table's TEAM1, TEAM2 and TEAM3,
    /// all fighting and none of them a squad slot (they can't be handed control or walked into
    /// the formation), each with an NPC number of its own.
    #[test]
    fn bot_squads_are_four_fighting_characters_a_team() {
        let mut squad = Squad::default();
        let added = spawn(&mut squad, 3);
        assert_eq!(squad.0.len(), 3 * SQUAD_SIZE);
        for (s, &team) in damage::BOT_TEAMS.iter().enumerate() {
            let of = squad.0.iter().filter(|b| b.team == team).count();
            assert_eq!(of, SQUAD_SIZE, "squad {} is on team {team}", s + 1);
            assert_eq!(added[s], Added { at: s * SQUAD_SIZE..(s + 1) * SQUAD_SIZE, team: None }, "where squad {} is", s + 1);
        }
        assert!(squad.0.iter().all(|b| b.npc.is_some_and(|n| n.fight)), "every one fights");
        assert!(squad.0.iter().all(|b| !b.in_squad()), "none is a squad slot");
        let mut ids: Vec<u32> = squad.0.iter().filter_map(|b| b.npc.map(|n| n.id)).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3 * SQUAD_SIZE, "a number each");
    }

    /// The other team's squad plays the types the squad page picked for it, on its team, fighting
    /// (play_bots.rs `spawn_enemy`), and starts on team 1's points.
    #[test]
    fn the_other_team_plays_the_types_it_is_given() {
        let mut squad = Squad::default();
        let added = spawn_enemy(&mut squad, &TeamSquad { types: [Some(7), Some(8), Some(9), Some(10)], ..default() }, damage::BOT_TEAMS[0], 1);
        assert_eq!(squad.0.len(), SQUAD_SIZE);
        assert_eq!(added, Added { at: 0..SQUAD_SIZE, team: Some(1) });
        assert_eq!(squad.0.iter().map(|b| b.kind).collect::<Vec<_>>(), [7, 8, 9, 10]);
        assert!(squad.0.iter().all(|b| b.enemy.weapons.is_none()), "their types' own guns");
        assert!(squad.0.iter().all(|b| b.team == damage::BOT_TEAMS[0] && b.npc.is_some_and(|n| n.fight)));
        assert!(squad.0.iter().all(|b| !b.in_squad()), "none is a squad slot");
    }

    /// A preset on the other team (#795): each member its type and its loadout, in the squad page's
    /// member order; a member of its type's own guns has none put on it. Its members keep their
    /// member numbers as their slots (only the player's side is seated round the radar).
    #[test]
    fn the_other_team_carries_its_loadouts() {
        const A: &[u32] = &[0xAAAA_0001];
        const B: &[u32] = &[0xBBBB_0001, 0xBBBB_0002];
        let members = TeamSquad { types: [Some(7), Some(8), Some(9), None], guns: [Some(A.to_vec()), None, Some(B.to_vec()), None], places: Some([3, 1, 0, 2]) };
        let mut squad = Squad::default();
        spawn_enemy(&mut squad, &members, damage::BOT_TEAMS[0], 1);
        assert_eq!(squad.0.iter().map(|b| b.enemy.weapons.clone()).collect::<Vec<_>>(),
                   [Some(A.to_vec()), None, Some(B.to_vec()), None]);
        assert_eq!(squad.0.iter().map(|b| b.character).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(squad.0[3].kind, Player::new(3).kind, "a type not loaded: the slot's own");
    }

    /// A member whose loadout has a gun that can't be held keeps its seat (#832's review): it plays
    /// its type still (its seat's member type, with the seat's slot and skull) at its place, and
    /// carries the guns of the type it falls back on (here its fallback's key stands for them) in place
    /// of the loadout, which is dropped whole; the others carry their loadouts, and a member of no
    /// type none (its slot's own).
    #[test]
    fn a_dropped_loadout_keeps_the_seat() {
        use bf_viewer::bf::character_class::{MemberKind, OWN_PLACES, RELOADED_SQUADS};
        let clan = RELOADED_SQUADS.iter().find(|s| s.library() == "mctavish_clan").expect("the McTavish Clan");
        let members = clan.members();
        assert!(members.iter().all(|m| m.guns.is_some_and(|g| !g.is_empty())), "each of the four has a loadout");
        let bad = members[1].guns.unwrap()[0];
        assert!(members.iter().enumerate().all(|(j, m)| j == 1 || !m.guns.unwrap().contains(&bad)), "the Terrorist's gun alone");
        let types = [Some(0x11), Some(0x22), Some(0x33), None];
        let held = |g: u32| if g == bad { Err("its model doesn't load".to_string()) } else { Ok(()) };
        let fallback_guns = |m: &bf_viewer::bf::character_class::SquadMember| match m.fallback {
            MemberKind::Key(k) => Some(vec![k]),
            MemberKind::Named(_) => Some(vec![0]),
        };
        let (team, dropped) = own_team(&members, types, held, fallback_guns);
        assert_eq!(team.types, types, "each keeps its type: its seat's member type");
        assert_eq!(team.places, Some(OWN_PLACES));
        let MemberKind::Key(terrorist) = members[1].fallback else { panic!("the Terrorist falls back on the class's deathmatch type") };
        assert_eq!(team.guns, [members[0].guns.map(<[u32]>::to_vec), Some(vec![terrorist]), members[2].guns.map(<[u32]>::to_vec), None]);
        assert_eq!(dropped, vec![(1, bad, "its model doesn't load".to_string())]);
        let (all, none) = own_team(&members, types, |_| Ok(()), fallback_guns);
        assert_eq!((all.guns[1].as_deref(), none), (members[1].guns, vec![]), "a loadout that can be held: carried");
    }

    /// As many squads as asked, up to the three teams; past them it stops at three.
    #[test]
    fn as_many_squads_as_asked() {
        let mut squad = Squad::default();
        spawn(&mut squad, 2);
        assert_eq!(squad.0.len(), 2 * SQUAD_SIZE);
        assert!(squad.0.iter().all(|b| b.team != damage::BOT_TEAMS[2]), "no third squad's team");
        let mut squad = Squad::default();
        assert_eq!(spawn(&mut squad, SQUADS_MAX + 6).len(), SQUADS_MAX);
        assert_eq!(squad.0.len(), SQUADS_MAX * SQUAD_SIZE);
    }

    /// Start points of `list` (name, x, z) on flat ground, in that order.
    fn points(list: &[(&str, f32, f32)]) -> Vec<Point> {
        list.iter().map(|&(name, x, z)| Point { at: Vec3::new(x, 0.0, z), name: h(name) }).collect()
    }

    /// An sdm map's points as sdm_e34 lists them (sorted by name): team 0's four together, team
    /// 1's 100 m off, then five more spread round them and start_point8 and 9.
    fn sdm() -> Vec<Point> {
        points(&[("start_point00", 0.0, 0.0), ("start_point01", 3.0, 0.0), ("start_point02", 0.0, 3.0), ("start_point03", 3.0, 3.0),
                 ("start_point10", 100.0, 0.0), ("start_point11", 103.0, 0.0), ("start_point12", 100.0, 3.0), ("start_point13", 103.0, 3.0),
                 ("start_point14", 50.0, 10.0), ("start_point15", 40.0, -60.0), ("start_point16", 60.0, 70.0), ("start_point17", 20.0, 40.0),
                 ("start_point18", 80.0, 40.0), ("start_point8", 50.0, -10.0), ("start_point9", -40.0, 60.0)])
    }

    /// The least distance between two squads' spots (their points; a formation member at its
    /// squad's first).
    fn least_apart(points: &[Point], squads: &[Vec<Spot>]) -> f32 {
        let mut least = f32::INFINITY;
        for (a, x) in squads.iter().enumerate() {
            for y in &squads[a + 1..] {
                for s in x {
                    for t in y {
                        least = least.min(points[s.point()].at.distance(points[t.point()].at));
                    }
                }
            }
        }
        least
    }

    /// A squad deathmatch's two squads start on their teams' points, member M on
    /// start_point<team>M (FUN_000884b0), whatever order the members come in.
    #[test]
    fn each_team_starts_on_its_own_points() {
        let points = sdm();
        let groups = [Group { members: vec![3, 0, 1, 2], team: Some(0) }, Group { members: vec![0, 1, 2, 3], team: Some(1) }];
        let spots = plan(&points, &[], &groups);
        assert_eq!(spots[0], [Spot::On(3), Spot::On(0), Spot::On(1), Spot::On(2)], "the player's squad: Tex, member 3, on start_point03");
        assert_eq!(spots[1], [Spot::On(4), Spot::On(5), Spot::On(6), Spot::On(7)], "the other team's on start_point10-13");
        assert!(on_team_points(&spots[1], &points, 1), "the log calls them team 1's");
        assert!(least_apart(&points, &spots) >= 97.0);
    }

    /// Bot squads spread from the player's squad: each squad's first on the point farthest from
    /// everyone placed before it, its others on the free points near it or in formation round it;
    /// every squad together and the squads far apart, the same each time.
    #[test]
    fn bot_squads_start_far_apart_and_together() {
        let points = sdm();
        let mine: Vec<Vec3> = points[..4].iter().map(|p| p.at).collect();
        let groups = vec![Group { members: vec![0, 1, 2, 3], team: None }; 3];
        let spots = plan(&points, &mine, &groups);
        // the first: team 1's four, 100 m off (start_point11 and start_point13 tie at 100 m from
        // the nearest of the squad: the earlier, 11, is its first), the other three nearest first
        assert_eq!(spots[0], [Spot::On(5), Spot::On(4), Spot::On(7), Spot::On(6)]);
        // the second: start_point16 (60, 70), 78.0 m from the nearest placed (start_point12); the
        // third: start_point15 (40, -60), 70.5 m from start_point01
        assert_eq!((spots[1][0], spots[2][0]), (Spot::On(10), Spot::On(9)));
        for squad in &spots {
            let first = points[squad[0].point()].at;
            assert!(squad.iter().all(|s| points[s.point()].at.distance(first) <= TOGETHER), "together: {squad:?}");
            assert_eq!(squad.len(), SQUAD_SIZE);
        }
        assert!(spots[1][1..].iter().all(|s| matches!(s, Spot::Round(10, _))), "no point near start_point16: in formation round it");
        let mut all = vec![vec![Spot::On(0), Spot::On(1), Spot::On(2), Spot::On(3)]];
        all.extend(spots.iter().cloned());
        assert!(least_apart(&points, &all) > 70.0, "{}", least_apart(&points, &all));
        assert_eq!(plan(&points, &mine, &groups), spots, "the same each time");
    }

    /// An mp map's start_point10-13 are a deathmatch's, spread over the map: no team's points, so
    /// the other team's squad spreads (the farthest point, the rest in formation round it).
    #[test]
    fn a_deathmatch_maps_points_are_no_teams() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 0.0, 80.0), ("start_point10", 0.0, 50.0),
                              ("start_point11", 50.0, 0.0), ("start_point12", -50.0, 0.0), ("start_point13", 0.0, -50.0)]);
        let spots = plan(&points, &[Vec3::ZERO], &[Group { members: vec![0, 1, 2, 3], team: Some(1) }]);
        assert_eq!(spots[0], [Spot::On(1), Spot::Round(1, 0), Spot::Round(1, 1), Spot::Round(1, 2)]);
        assert!(!on_team_points(&spots[0], &points, 1));
        // (spread onto start_point10 alone: not team 1's points either, for the log)
        assert!(!on_team_points(&[Spot::On(2), Spot::Round(2, 0)], &points, 1));
        // and an sdm map's team 1 with someone standing among its points: spread too
        let points = sdm();
        let spots = plan(&points, &[Vec3::new(101.0, 0.0, 1.0)], &[Group { members: vec![0, 1, 2, 3], team: Some(1) }]);
        assert!(spots[0].iter().all(|s| !(4..8).contains(&s.point())), "{spots:?}");
    }

    /// A map with fewer points than squads still starts everyone: the squads past its points take
    /// the farthest again, in formation round it; one with none plans nothing (the flat floor's
    /// formation is `start_match`'s).
    #[test]
    fn fewer_points_than_squads_still_starts_everyone() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 60.0, 0.0)]);
        let groups = vec![Group { members: vec![0, 1, 2, 3], team: None }; 3];
        let spots = plan(&points, &[Vec3::ZERO], &groups);
        assert_eq!(spots[0], [Spot::On(1), Spot::Round(1, 0), Spot::Round(1, 1), Spot::Round(1, 2)]);
        assert!(spots.iter().all(|s| s.len() == SQUAD_SIZE), "{spots:?}");
        assert_eq!(plan(&[], &[Vec3::ZERO], &groups), vec![Vec::<Spot>::new(); 3]);
    }

    /// Where a character stands, across (x, z).
    fn across(p: &Player) -> Vec2 {
        p.position.xz()
    }

    /// The player (member 3) and its three on an sdm map, the other team's squad put in after them.
    fn sdm_match() -> (Player, Squad, Vec<Added>) {
        let mut squad = Squad(vec![Player::new(0), Player::new(1), Player::new(2)]);
        let added = vec![spawn_enemy(&mut squad, &TeamSquad::default(), damage::BOT_TEAMS[0], 1)];
        (Player::new(3), squad, added)
    }

    /// `points` as the arena has them (`map_points`): each one's place and facing, and its name.
    fn arena_of(points: &[Point]) -> (Vec<(Vec3, f32)>, Vec<u32>) {
        (points.iter().map(|p| (p.at, 0.0)).collect(), points.iter().map(|p| p.name).collect())
    }

    /// Every character of `squad`, as `next_round` makes them all again (`start_round`'s
    /// `respawned`).
    fn all(squad: &Squad) -> Vec<usize> {
        (0..squad.0.len()).collect()
    }

    /// A squad deathmatch's rounds start by the match's plan, the sides swapped every other round
    /// (FUN_00088980 flips the mode's side bit; FUN_000884b0 then gives team T team 1 - T's
    /// points): round 2 puts the player's squad on start_point10-13, member M on start_point1M, and
    /// the other team's on start_point00-03; round 3 puts them back.
    #[test]
    fn the_sides_swap_every_other_round() {
        let points = sdm();
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), 0, added, &starts, &names, None);
        assert!(start.teams, "team 0's points");
        let at = |i: usize| points[i].at.xz();
        assert_eq!(across(&player), at(3), "the player, member 3, on start_point03");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2)]);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6), at(7)], "the other team on team 1's");
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 2, &starts, &names);
        assert_eq!(across(&player), at(7), "round 2: the player on start_point13");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6)]);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2), at(3)], "the other team on team 0's");
        start_round_on(&mut player, &mut squad, &start, &respawned, 3, &starts, &names);
        assert_eq!(across(&player), at(3), "round 3: back on start_point03");
        assert_eq!(across(&squad.0[3]), at(4));
    }

    /// #798: a player who joined Team 2 starts on its points, start_point10-13, member M on
    /// start_point1M, and the other squad on Team 1's; the rounds swap the sides from there, and a
    /// side without team points (a hooked start) leaves the other squad on the other team's points.
    #[test]
    fn a_side_that_joined_team_2_starts_on_its_points() {
        let points = sdm();
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), 1, added, &starts, &names, None);
        assert!(start.teams, "team 1's points");
        let at = |i: usize| points[i].at.xz();
        assert_eq!(across(&player), at(7), "the player, member 3, on start_point13");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6)]);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2), at(3)], "the other team on team 0's");
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 2, &starts, &names);
        assert_eq!(across(&player), at(3), "round 2: the sides swap");
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6), at(7)]);
        start_round_on(&mut player, &mut squad, &start, &respawned, 3, &starts, &names);
        assert_eq!(across(&player), at(7), "round 3: back on start_point13");
        // (no team points for the side, which stands clear of both teams' points: the other squad
        // still takes the other team's)
        let (mut player, mut squad, added) = sdm_match();
        for b in std::iter::once(&mut player).chain(squad.0[..3].iter_mut()) {
            b.position = Vec3::new(50.0, 0.0, 100.0) - Vec3::Y * GROUND;
        }
        let start = start_match_on(&mut player, &mut squad, None, 1, added, &starts, &names, None);
        assert!(!start.teams);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2), at(3)]);
    }

    /// Each character of the player's side starts a round on its own member's point however
    /// control was handed round: the radar's seats (`seat_squad`) give the slots other numbers than
    /// the squad page's members, and a hand-over (play.rs) swaps the player with a squad member.
    #[test]
    fn a_round_starts_each_character_on_its_own_point_after_a_hand_over() {
        let points = sdm();
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        // (seated: the player, member 3, in slot 1; members 0, 1 and 2 in slots 2, 3 and 0)
        player.character = 1;
        for (m, c) in squad.0[..3].iter_mut().zip([2, 3, 0]) {
            m.character = c;
        }
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), 0, added, &starts, &names, None);
        let at = |i: usize| points[i].at.xz();
        assert_eq!(across(&player), at(3), "the player, member 3, on start_point03");
        // (the player hands control to member 1, in slot 3)
        std::mem::swap(&mut player, &mut squad.0[1]);
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 3, &starts, &names);
        assert_eq!(across(&player), at(1), "member 1 on start_point01");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(0), at(3), at(2)], "member 3 on start_point03");
    }

    /// A side that takes no team points (here an mp map's: none) starts each round where it
    /// started the match, each character where it stood wherever it died and whoever has control,
    /// and the other squads spread from it as at the start; on a start point again (#919) only the
    /// one that was put on one.
    #[test]
    fn a_side_without_team_points_starts_each_round_where_it_started() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 0.0, 80.0), ("start_point10", 0.0, 50.0),
                              ("start_point11", 50.0, 0.0), ("start_point12", -50.0, 0.0), ("start_point13", 0.0, -50.0)]);
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        player.position = Vec3::new(1.0, 0.0, 2.0) - Vec3::Y * GROUND;
        // (as `player_at_start` leaves it, its squad in formation round it)
        player.start_wall = true;
        for (k, m) in squad.0[..3].iter_mut().enumerate() {
            m.position = Vec3::new(-1.0 - k as f32, 0.0, 3.0) - Vec3::Y * GROUND;
        }
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), 0, added, &starts, &names, None);
        assert!(!start.teams, "no team points");
        let first: Vec<Vec2> = squad.0[3..].iter().map(across).collect();
        assert_eq!(first[0], points[1].at.xz(), "the other team on the farthest point");
        // (they die elsewhere and control goes to member 0; the next round, unswapped:
        // `start_round_on` swaps only a side on team points)
        player.position = Vec3::new(30.0, 0.0, 30.0);
        player.start_wall = false;
        squad.0[1].position = Vec3::new(-30.0, 0.0, 10.0);
        squad.0[1].start_wall = true;
        std::mem::swap(&mut player, &mut squad.0[0]);
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 2, &starts, &names);
        assert_eq!(across(&squad.0[0]), Vec2::new(1.0, 2.0), "member 3, the first player, back where it started");
        assert_eq!(across(&player), Vec2::new(-1.0, 3.0), "member 0 back where it started");
        assert_eq!(across(&squad.0[1]), Vec2::new(-2.0, 3.0));
        assert_eq!([&player, &squad.0[0], &squad.0[1], &squad.0[2]].map(|p| p.start_wall), [false, true, false, false], "member 3's alone a start point");
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), first, "the other team as at the start");
    }

    /// BF_BOTS_START's numbering, as before #792: the bot squads one after the other from the
    /// hook's point on, the other team's squad (spawned first) after them.
    #[test]
    fn the_old_starts_number_the_bots_first() {
        let enemy = Added { at: 0..4, team: Some(1) };
        let bot = |s: usize| Added { at: 4 + 4 * s..8 + 4 * s, team: None };
        assert_eq!(legacy_firsts(&[enemy.clone(), bot(0), bot(1)], 1), [9, 1, 5]);
        assert_eq!(legacy_firsts(&[enemy], 1), [1], "no bots: the other team's right after the player's");
        assert_eq!(legacy_firsts(&[bot(0), bot(1), bot(2)], 4), [4, 8, 12]);
    }

    /// #852: the slots' start points are the table at 0x3f7ef0 (read from default.xbe), the hashes
    /// of start_point0 to start_point7.
    #[test]
    fn the_slots_points_are_the_games_table() {
        assert_eq!(SLOT_POINTS, [0xf671_0c40, 0xff76_3cd6, 0xe47f_6d6c, 0xed78_5dfa, 0x091c_c859, 0x001b_f8cf, 0x1b12_a975, 0x1215_99e3]);
        assert_eq!(SLOT_POINTS.len(), BOTS_MOST + 1, "the player's slot and seven bots'");
    }

    /// #852: a map's bots from the front end are its recommended most less the player, one to seven.
    #[test]
    fn a_maps_bots_are_its_recommended_most_less_one() {
        assert_eq!([map_bots(4), map_bots(6), map_bots(8)], [3, 5, 7], "mp1; mp2, mp6, mp7, mp8; mp3, mp4");
        assert_eq!([map_bots(0), map_bots(1), map_bots(20)], [1, 1, BOTS_MOST]);
    }

    /// #852: FUN_000f23a0's teams: each colour one, each No Allegiance player one of its own; the
    /// START check refuses a match all on one colour, not one with a No Allegiance player in it.
    #[test]
    fn a_match_all_on_one_team_is_refused() {
        use match_rules::NO_ALLEGIANCE as NONE;
        assert_eq!(teams_of([0, 0, 0]), 1);
        assert_eq!(teams_of([0, 1, 0]), 2);
        assert_eq!(teams_of([NONE, NONE]), 2, "two No Allegiance players are two teams");
        assert_eq!(teams_of([0, NONE, 0]), 2);
        let bot = |color: usize| SlotBot { slot: 1, kind: 0, name: String::new(), number: None, color, difficulty: None };
        assert!(refused(0, &[bot(0), bot(0)]), "everyone on Blue");
        assert!(!refused(0, &[bot(0), bot(1)]));
        assert!(!refused(0, &[bot(NONE)]), "a No Allegiance bot against a Blue player");
        assert!(!refused(NONE, &[bot(NONE)]), "No Allegiance against No Allegiance");
        assert!(!refused(0, &[]), "no bots: nothing to refuse (the player alone, as before)");
    }

    /// A game whose game-options list has `names`' characters, each `mp_<name>` its type key (the
    /// list's order, Tex first as the data has it), its name its string.
    fn characters(names: &[&str]) -> Game {
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        for (k, &n) in names.iter().enumerate() {
            let id = 0x5000 + k as u32;
            game.strings.insert(id, n.to_string());
            game.option_characters.push(bf_viewer::bf::character::GameCharacter { name: id, archetype: h(&format!("mp_{}", n.to_lowercase().replace(' ', "_"))),
                                                                                   ..Default::default() });
        }
        game
    }

    /// The game-options list's twenty, in the data's order (Tex first), as `characters` names them.
    const TWENTY: [&str; 20] = ["Tex", "Flint", "Brutus", "Hawk", "Confed Marine", "Militia", "Gunthar Ghent", "McTavish", "Feral Colonist",
                                "Feral Shaman", "Feral Outcast", "Outcast Shaman", "Seer Follower", "Seer Priest", "Shadoon", "Fire Hound",
                                "Shrike Hound", "Shrike Soldier", "Shrike Heavy", "Hunter Lord"];

    /// The bots' characters' names, in slot order.
    fn names(bots: &[SlotBot]) -> Vec<String> {
        bots.iter().map(|b| b.name.clone()).collect()
    }

    /// The names the bots go by (#887), in slot order.
    fn shown(bots: &[SlotBot]) -> Vec<String> {
        bots.iter().map(SlotBot::display_name).collect()
    }

    /// #887: the bots that share a character are numbered in slot order, "(1)", "(2)" ..., and one
    /// whose character no other plays has no number; the log's label names each by the same name.
    #[test]
    fn bots_are_numbered_where_a_character_repeats() {
        let game = characters(&TWENTY);
        let mut rules = match_rules::Rules { bots: 6, ..default() };
        rules.bot_list[..6].copy_from_slice(&match_rules::parse_bots("feral shaman;brutus;feral shaman:red;edward kingman;feral shaman;brutus"));
        let mut bots = slot_bots(&game, &rules, &[h("mp_tex")], TEST_SEED);
        assert_eq!(shown(&bots), names(&bots), "no numbers until the match's bots are made");
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Feral Shaman (1)", "Brutus (1)", "Feral Shaman (2)", "Edward Kingman", "Feral Shaman (3)", "Brutus (2)"]);
        assert_eq!(bots[2].label(), "bot 3 (Feral Shaman (2), Red)");
        assert_eq!(bots[3].label(), "bot 4 (Edward Kingman, No Allegiance)");
        // (numbering again gives the same: a number goes by the list, not by the last one)
        let (one, two) = (bots[0].clone(), bots[1].clone());
        let mut alone = [one, two];
        number_bots(&mut alone);
        assert_eq!(shown(&alone), ["Feral Shaman", "Brutus"], "a character alone in the list has no number");
    }

    /// #887: a RANDOM row is named by the character drawn for it, numbered once the draw is done: a
    /// draw from the 34 repeats none, so no numbers; one from fewer characters than bots repeats,
    /// with a given row too, and is numbered.
    #[test]
    fn drawn_bots_are_numbered_after_the_draw() {
        use match_rules::{Bot, Pick, Rules};
        let mut bots = slot_bots(&characters(&TWENTY), &Rules { bots: 7, ..default() }, &[h("mp_tex")], TEST_SEED);
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Feral Shaman", "Brutus", "Seer Slave", "Shadoon", "Molotov Mutant", "Edward Kingman", "Hunter Lord"]);
        let short = [(h("mp_tex"), "Tex".to_string()), (h("mp_flint"), "Flint".to_string())];
        let random = Bot { pick: Pick::Draw, color: 2, difficulty: None };
        let mut bots = pick_bots(&short, &[random; 3], &[h("mp_tex")], TEST_SEED, match_rules::LEVELS_FALLBACK);
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Flint (1)", "Flint (2)", "Flint (3)"], "drawn three times");
        let flint = Bot { pick: Pick::Place(1), ..random };
        let mut bots = pick_bots(&short, &[random, flint], &[h("mp_tex")], TEST_SEED, match_rules::LEVELS_FALLBACK);
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Flint (1)", "Flint (2)"], "a drawn one and a given one of a character");
    }

    /// #887: the player keeps the profile's name, so the player's own character takes no number: one
    /// bot playing it has none, two are numbered between themselves.
    #[test]
    fn the_players_own_character_is_not_counted() {
        let game = characters(&TWENTY);
        let mut rules = match_rules::Rules { bots: 2, ..default() };
        rules.bot_list[..2].copy_from_slice(&match_rules::parse_bots("tex;flint"));
        let mut bots = slot_bots(&game, &rules, &[h("mp_tex")], TEST_SEED);
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Tex", "Flint"], "the player plays Tex and so does bot 1: no number");
        rules.bot_list[..2].copy_from_slice(&match_rules::parse_bots("tex;tex"));
        let mut bots = slot_bots(&game, &rules, &[h("mp_tex")], TEST_SEED);
        number_bots(&mut bots);
        assert_eq!(shown(&bots), ["Tex (1)", "Tex (2)"]);
    }

    /// #887: the numbers go to the bots the match makes, in slot order: one left out (its type not
    /// loaded with a model) takes none.
    #[test]
    fn a_left_out_bot_takes_no_number() {
        let bot = |slot: usize, name: &str| SlotBot { slot, kind: h(name), name: name.into(), number: None, color: 0, difficulty: None };
        let bots = [bot(1, "Tex"), bot(2, "Flint"), bot(3, "Tex"), bot(4, "Flint")];
        let mut squad = Squad(vec![]);
        let made = spawn_loaded(&mut squad, &bots, |b| b.slot != 3);
        assert_eq!(made.iter().map(|(at, b)| (*at, b.slot, b.display_name())).collect::<Vec<_>>(),
                   [(0, 1, "Tex".to_string()), (1, 2, "Flint (1)".to_string()), (2, 4, "Flint (2)".to_string())]);
        assert_eq!(squad.0.len(), 3);
    }

    /// #852: the bots' characters are drawn at random, each No Allegiance by default: never the
    /// player's, never one another bot is given by place or name, never one twice; a hook's entries
    /// pick by place, by name or by type key, with their teams; an entry with no such character is
    /// left out; seven at most.
    #[test]
    fn the_bots_draw_their_characters() {
        use match_rules::{Bot, Pick, Rules, NO_ALLEGIANCE};
        let game = characters(&["Tex", "Flint", "Brutus", "Hawk", "Confed Marine", "Militia", "Gunthar Ghent", "McTavish", "Shrike Heavy"]);
        for seed in 0..200 {
            let bots = slot_bots(&game, &Rules { bots: 7, ..default() }, &[h("mp_tex")], seed);
            assert_eq!(bots.iter().map(|b| (b.slot, b.color)).collect::<Vec<_>>(), (1..=7).map(|k| (k, NO_ALLEGIANCE)).collect::<Vec<_>>());
            let mut drawn = names(&bots);
            assert!(!drawn.contains(&"Tex".to_string()), "the player's Tex is never drawn: {drawn:?}");
            drawn.sort();
            drawn.dedup();
            assert_eq!(drawn.len(), 7, "no character twice (seed {seed})");
        }
        let mut rules = Rules { bots: 5, ..default() };
        rules.bot_list[..5].copy_from_slice(&match_rules::parse_bots("8:red;shrike_heavy:blue;mp_militia;-;99"));
        for seed in 0..200 {
            let bots = slot_bots(&game, &rules, &[h("mp_tex")], seed);
            assert_eq!(bots[..3].iter().map(|b| (b.slot, b.name.as_str(), b.color)).collect::<Vec<_>>(),
                       [(1, "Shrike Heavy", 1), (2, "Shrike Heavy", 0), (3, "Militia", NO_ALLEGIANCE)], "a place, a name, a type key");
            assert_eq!(bots.len(), 4, "place 99 left out, its slot's number kept by none");
            assert_eq!((bots[3].slot, bots[3].color), (4, NO_ALLEGIANCE));
            assert!(!["Tex", "Shrike Heavy", "Militia"].contains(&bots[3].name.as_str()), "the draw leaves out the player's and the named: {}", bots[3].name);
        }
        let short = [(h("mp_tex"), "Tex".to_string()), (h("mp_flint"), "Flint".to_string())];
        let bots = pick_bots(&short, &[Bot { pick: Pick::Draw, color: 2, difficulty: None }; 3], &[h("mp_tex")], TEST_SEED, match_rules::LEVELS_FALLBACK);
        assert_eq!(names(&bots), ["Flint", "Flint", "Flint"], "with none left, any but the player's");
        let bots = slot_bots(&game, &Rules { bots: 12, bot_list: [Bot { pick: Pick::Draw, color: 2, difficulty: None }; BOTS_MOST], ..default() }, &[], TEST_SEED);
        assert_eq!(bots.len(), BOTS_MOST, "seven at most");
        assert!(bots.iter().all(|b| b.color == 2));
        assert!(pick_bots(&[], &[Bot::default(); 2], &[], TEST_SEED, match_rules::LEVELS_FALLBACK).is_empty(), "no list: no bots");
        let bots = slot_bots(&characters(&[]), &Rules { bots: 2, ..default() }, &[], TEST_SEED);
        assert!(bots.len() == 2 && bots.iter().all(|b| bf_viewer::bf::own_types::DEATHMATCH.iter().any(|d| d.type_key() == b.kind)),
                "no game-options list: Reloaded's own alone: {:?}", names(&bots));
    }

    /// #217: the results screen's A and the pause menu's RESTART (`replay_draw`) draw with the last
    /// match's seed, once: the draw after that is a match's own again, and so is the next one where
    /// the map didn't load (`forget_replay`).
    #[test]
    fn a_replay_draws_with_the_last_seed_once() {
        let (first, _) = draw_seed();
        replay_draw();
        assert_eq!(draw_seed(), (first, Seeded::Replay));
        assert_ne!(draw_seed().1, Seeded::Replay);
        replay_draw();
        forget_replay();
        assert_ne!(draw_seed().1, Seeded::Replay, "a restart that didn't load");
    }

    /// #852: a draw is its seed's. The same seed draws the same bots, and a test run's seed is always
    /// `TEST_SEED`, so two runs with the same hooks give the same bots (#240); a real match draws with
    /// a seed of its own, a new one each match, so its bots vary; `BF_BOTS_SEED` pins a seed.
    #[test]
    fn a_draw_repeats_with_its_seed_and_varies_without() {
        use match_rules::Rules;
        let game = characters(&TWENTY);
        let draw = |seed: u64| slot_bots(&game, &Rules { bots: 7, ..default() }, &[h("mp_tex")], seed).iter().map(|b| b.kind).collect::<Vec<_>>();
        // (a test run: TEST_SEED whatever made it one)
        let test = |why: &str| seed_of(None, Some(why.to_string()), || panic!("a test run makes no seed of its own"));
        assert_eq!(test("BF_CAPTURE"), (TEST_SEED, Seeded::Test("BF_CAPTURE".into())));
        assert_eq!(test("BF_MENU_PRESS").0, TEST_SEED);
        assert_eq!(draw(TEST_SEED), draw(TEST_SEED), "two runs with the same hooks: the same bots");
        // (the hook: a number, decimal or hex, over a test run's; `fresh` a real match's; anything else left out)
        assert_eq!(seed_of(Some("1234"), None, || 0), (1234, Seeded::Hook));
        assert_eq!(seed_of(Some(" 0x4D2 "), Some("BF_CAPTURE".into()), || 0), (1234, Seeded::Hook));
        assert_eq!(seed_of(Some("fresh"), Some("BF_CAPTURE".into()), || 77), (77, Seeded::Fresh));
        assert_eq!(seed_of(Some("purple"), Some("BF_CAPTURE".into()), || 0).0, TEST_SEED);
        // (a real match: a seed of its own, another each match, and other seeds draw other bots)
        assert_eq!(seed_of(None, None, || 99), (99, Seeded::Fresh));
        let (a, b) = (fresh_seed(), fresh_seed());
        assert_ne!(a, b, "two matches in one run draw with two seeds");
        assert_ne!(draw(a), draw(b));
        let lineups: std::collections::HashSet<Vec<u32>> = (0..50).map(draw).collect();
        assert_eq!(lineups.len(), 50, "fifty seeds, fifty line-ups");
    }

    /// #852, the product owner's decisions of 2026-12-19: the bots play Reloaded's own fourteen as
    /// well as the game's twenty (own_types.rs `DEATHMATCH`, Select Character's values 20 - 33),
    /// drawn from all 34 or given by name, by type key or by place; the player's own is left out
    /// of the draw whichever it is; no padlock leaves one out.
    #[test]
    fn the_bots_play_reloadeds_own_characters_too() {
        use bf_viewer::bf::own_types::DEATHMATCH;
        use match_rules::{Rules, NO_ALLEGIANCE};
        let game = characters(&TWENTY);
        let list = bot_characters(&game);
        assert_eq!(list.len(), 34, "the game's twenty, then Reloaded's fourteen");
        for (i, d) in DEATHMATCH.iter().enumerate() {
            assert_eq!(list[20 + i], (d.type_key(), d.name().to_string()), "Select Character's value {}", 20 + i);
        }
        assert_eq!((list[20].1.as_str(), list[33].1.as_str()), ("Edward Kingman", "Seer Slave"));
        let own = |b: &SlotBot| DEATHMATCH.iter().any(|d| d.type_key() == b.kind);
        // (a test run's seven with the player on Tex: three of Reloaded's among them)
        let seven = |mine: u32, seed: u64| slot_bots(&game, &Rules { bots: 7, ..default() }, &[mine], seed);
        let bots = seven(h("mp_tex"), TEST_SEED);
        assert_eq!(names(&bots), ["Feral Shaman", "Brutus", "Seer Slave", "Shadoon", "Molotov Mutant", "Edward Kingman", "Hunter Lord"]);
        assert_eq!(bots.iter().filter(|b| own(b)).count(), 3);
        // (300 seeds: every one of the 34 but the player's drawn, one of Reloaded's in 296 of the sevens)
        let mut drawn = std::collections::HashSet::new();
        let mut with_own = 0;
        for seed in 0..300 {
            let bots = seven(h("mp_tex"), seed);
            drawn.extend(bots.iter().map(|b| b.kind));
            with_own += usize::from(bots.iter().any(own));
        }
        assert_eq!((drawn.len(), with_own), (33, 296));
        assert!((0..300).all(|seed| seven(h("mp_edward_kingman"), seed).iter().all(|b| b.kind != h("mp_edward_kingman"))),
                "the player's Edward Kingman is never drawn");
        // (by name, by type key and by place, with their teams)
        let mut rules = Rules { bots: 4, ..default() };
        rules.bot_list[..4].copy_from_slice(&match_rules::parse_bots("edward kingman:red;mp_lesser_priest;33:blue;Sgt. Gonzales"));
        let bots = slot_bots(&game, &rules, &[h("mp_tex")], TEST_SEED);
        assert_eq!(bots.iter().map(|b| (b.name.as_str(), b.kind, b.color)).collect::<Vec<_>>(),
                   [("Edward Kingman", h("mp_edward_kingman"), 1), ("Lesser Priest", h("mp_lesser_priest"), NO_ALLEGIANCE),
                    ("Seer Slave", h("mp_seer_slave"), 0), ("Sgt. Gonzales", h("mp_sgt_gonzales"), NO_ALLEGIANCE)]);
    }

    /// #852: each bot is one character of its type on its side, set to fight, a number of its own
    /// (its slot), no squad slot.
    #[test]
    fn a_deathmatch_bot_is_one_character_of_its_type() {
        let b = slot_bot(&SlotBot { slot: 3, kind: h("mp_shrike_heavy"), name: "Shrike Heavy".into(), number: None, color: 1, difficulty: None });
        assert_eq!((b.kind, b.team, b.npc.map(|n| (n.id, n.fight, n.follow))), (h("mp_shrike_heavy"), 4, Some((3, true, false))));
        assert!(!b.in_squad() && b.own_type(), "a type of its own, not a squad slot");
        let none = slot_bot(&SlotBot { slot: 1, kind: h("mp_flint"), name: "Flint".into(), number: None, color: match_rules::NO_ALLEGIANCE, difficulty: None });
        assert_eq!(none.team, 7, "No Allegiance: side 7");
        assert_ne!(none.rng, b.rng, "a random stream of its own");
        assert_eq!((b.bot_difficulty, none.bot_difficulty), (None, None), "no level: the match's n");
        let brutal = slot_bot(&SlotBot { slot: 2, kind: h("mp_flint"), name: "Flint".into(), number: None, color: 0, difficulty: Some((match_rules::BotDifficulty::Brutal, 4)) });
        assert_eq!(brutal.bot_difficulty, Some(4), "its level's n on it, for its accuracy");
        assert_eq!(Player::new(3).bot_difficulty, None, "every other character: none");
    }

    /// #809: each bot keeps its own row's difficulty (its level and the data's n for it), whatever
    /// the draw does or a bot left out before it; the n is game-options' value in the level's place,
    /// the [-4, 0, 4] fallback without the data; a row with none has none (the match's).
    #[test]
    fn each_bot_keeps_its_rows_difficulty() {
        use match_rules::{BotDifficulty::{Brutal, Hard, Standard}, Rules};
        let mut game = characters(&TWENTY);
        let mut rules = Rules { bots: 5, ..default() };
        rules.bot_list[..5].copy_from_slice(&match_rules::parse_bots("-:none:brutal;99:red:standard;tex:blue:hard;-;flint::-4"));
        let bots = slot_bots(&game, &rules, &[h("mp_hawk")], TEST_SEED);
        assert_eq!(bots.iter().map(|b| (b.slot, b.difficulty)).collect::<Vec<_>>(),
                   [(1, Some((Brutal, 4))), (3, Some((Hard, 0))), (4, None), (5, Some((Standard, -4)))], "slot 2 left out, the rest their own");
        assert_eq!((bots[1].name.as_str(), bots[3].name.as_str()), ("Tex", "Flint"));
        game.difficulty_settings = Some([-6, 1, 8]);
        let bots = slot_bots(&game, &rules, &[h("mp_hawk")], TEST_SEED);
        assert_eq!(bots.iter().map(|b| b.difficulty.map(|d| d.1)).collect::<Vec<_>>(), [Some(8), Some(1), None, Some(-6)], "the data's n");
        let made = slot_bot(&bots[0]);
        assert_eq!(made.bot_difficulty, Some(8));
    }

    /// #809: the `bots:` line of each bot's difficulty names its level, its n and their source (the
    /// data's level, the fallback without the data, or the match's), and the accuracy that gives its
    /// type's (FUN_00024ae0).
    #[test]
    fn each_bots_difficulty_line_says_where_it_came_from() {
        use match_rules::BotDifficulty::{Brutal, Standard};
        let bot = |difficulty| SlotBot { slot: 1, kind: h("mp_tex"), name: "Tex".into(), number: None, color: 0, difficulty };
        let none = damage::Difficulty { n: 0, name: "none" };
        assert_eq!(difficulty_line(&bot(Some((Standard, -4))), Some(50.0), true, &none),
                   "bot 1 (Tex, Blue): STANDARD, n -4 (game-options difficulty-settings easy), accuracy 0.30 (its type's 50%, FUN_00024ae0)");
        assert_eq!(difficulty_line(&bot(Some((Brutal, 4))), Some(70.0), false, &none),
                   "bot 1 (Tex, Blue): BRUTAL, n 4 (the [-4, 0, 4] fallback: game-options has no difficulty-settings), accuracy 0.80 (its type's 70%, FUN_00024ae0)");
        assert_eq!(difficulty_line(&bot(None), Some(50.0), true, &damage::Difficulty { n: 4, name: "BRUTAL" }),
                   "bot 1 (Tex, Blue): the match's difficulty, n 4 (BRUTAL), accuracy 0.60 (its type's 50%, FUN_00024ae0)");
        assert_eq!(difficulty_line(&bot(None), None, true, &none), "bot 1 (Tex, Blue): the match's difficulty, n 0 (none), no type: no accuracy");
    }

    /// #854: each bot gets a level character's brain once it stands on its point, in FREEWILL (its type's
    /// personality-freewill), following no one; a type whose FREEWILL personality personality.xml lacks (the Hunter
    /// Lord's h_145901da) runs `default`; a bot whose type isn't loaded gets none. (Its lack of a home and its leash:
    /// play_brain.rs's `a_deathmatch_bots_brain_is_a_squad_types_set_up_in_freewill`.)
    #[test]
    fn each_deathmatch_bot_gets_a_brain_in_freewill() {
        use bf_viewer::bf::character_type::{CharacterType, TypeAi};
        use bf_viewer::bf::personality::Personality;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let of = |freewill: u32| CharacterType {
            player_type: true,
            ai: TypeAi { personalities: [freewill, 0x169b_2725, 0, 0, 0, 0], vision_range: 50.0, half_fov: 90.0, accuracy: 50.0, ..Default::default() },
            ..Default::default()
        };
        let (brutus, lord, freewill) = (h("mp_brutus"), h("mp_hunter_lord"), 0xee0b_b6d4);
        game.character_types.insert(brutus, of(freewill));
        game.character_types.insert(lord, of(0x1459_01da));
        game.personalities.insert(freewill, Personality { parent: 0, events: vec![] });
        game.personalities.insert(brain::DEFAULT_PERSONALITY, Personality { parent: 0, events: vec![] });
        let bot = |slot: usize, kind: u32| SlotBot { slot, kind, name: format!("b{slot}"), number: None, color: match_rules::NO_ALLEGIANCE, difficulty: None };
        let made = vec![(0, bot(2, brutus)), (1, bot(7, lord)), (2, bot(3, h("mp_nobody")))];
        let mut squad = Squad(made.iter().map(|(_, b)| slot_bot(b)).collect());
        give_brains(&game, &mut squad, &made, &damage::Difficulty { n: 0, name: "none" });
        let b = squad.0[0].brain.as_deref().expect("a brain");
        assert_eq!((b.personality(), squad.0[0].enemy.personality), (freewill, freewill), "its type's FREEWILL");
        assert!(!b.follows(), "it follows no one");
        assert!(b.is_bot(), "a bot's, which the way out of a hold is for (#869, #933, play.rs `update_player`)");
        assert_eq!(b.label(), "bot 2 (b2, No Allegiance)", "named in the log as the `starts:` lines name it");
        assert_eq!(squad.0[1].brain.as_deref().map(|b| b.personality()), Some(brain::DEFAULT_PERSONALITY), "`default` for one missing");
        assert!(squad.0[2].brain.is_none(), "no type, no brain");
        assert!(squad.0.iter().all(|p| p.npc.is_some_and(|n| n.fight && !n.follow)), "still fighting NPCs, as play.rs dispatches them");
    }

    /// #936: on a squad deathmatch map every character of the match's other squads gets a bot's brain, which hunts,
    /// and one of a squad type is moved by the drive as an enemy's type is (`enemies::driven`). On any other map none
    /// does, nor does anyone who isn't set to fight, who has a brain already or whose type isn't loaded, and the
    /// player's own squad stays as it was.
    #[test]
    fn a_squad_deathmatchs_other_squads_get_hunting_brains() {
        use bf_viewer::bf::character::{CampaignLevel, LEVEL_SQUAD_DEATHMATCH};
        use bf_viewer::bf::character_type::{CharacterType, TypeAi};
        use bf_viewer::bf::personality::Personality;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let level = |file: &str, kind: u32| CampaignLevel { file: file.into(), zones: vec![file.into()], name: 0, description: 0,
                                                            preview: 0, planet: 0, kind, players: (0, 0), id: 0, movies: vec![] };
        game.campaign = vec![level("sdm_e34", LEVEL_SQUAD_DEATHMATCH), level("mp1", 0)];
        let freewill = 0xee0b_b6d4;
        let of = || CharacterType {
            player_type: true,
            ai: TypeAi { personalities: [freewill, 0x169b_2725, 0, 0, 0, 0], vision_range: 50.0, half_fov: 90.0, accuracy: 50.0, ..Default::default() },
            ..Default::default()
        };
        let feral = h("feral_hunter");
        for kind in (0..SQUAD).map(squad_type).chain([feral]) {
            game.character_types.insert(kind, of());
        }
        game.personalities.insert(freewill, Personality { parent: 0, events: vec![] });
        // (the player's own squadmate, then the other team: its own slot's type, a feral, a squad type, and one not
        // loaded; then a bot squad of the four)
        let mut squad = Squad(vec![Player::new(1)]);
        let members = TeamSquad { types: [None, Some(feral), Some(squad_type(3)), Some(h("nobody"))], ..default() };
        let mut added = vec![spawn_enemy(&mut squad, &members, damage::BOT_TEAMS[0], 5)];
        added.extend(spawn(&mut squad, 1));
        squad.0[9 - 1].npc = Some(testtools::Npc { id: 99, fight: false, face: 0.0, follow: false });
        let start = MatchStart { added, ..default() };

        give_squad_brains(&game, &mut squad, &start, "mp1");
        assert!(squad.0.iter().all(|u| u.brain.is_none()), "not a squad deathmatch: as before");

        give_squad_brains(&game, &mut squad, &start, "SDM_E34");
        let brained: Vec<bool> = squad.0.iter().map(|u| u.brain.is_some()).collect();
        assert_eq!(brained, [false, true, true, true, false, true, true, true, false], "not the squadmate, the type not loaded or the dummy");
        for (i, u) in squad.0.iter().enumerate().filter(|(_, u)| u.brain.is_some()) {
            let b = u.brain.as_deref().unwrap();
            assert!(b.is_bot() && !b.follows(), "a bot's brain, which hunts");
            assert_eq!(b.label(), format!("squad bot {i} ({})", game.type_label(u.kind)));
            assert!(enemies::driven(u), "{i}: the drive moves it");
        }
        assert!(!enemies::enemy(&squad.0[1]) && enemies::enemy(&squad.0[2]), "a squad type and an enemy's type");
        assert!(!enemies::driven(&squad.0[0]), "a squad type with no brain has no drive");

        // (a brain it has already is kept: a round that doesn't bring a hook's squad back leaves it as it was)
        let label = "another".to_string();
        brain::bot(&mut squad.0[1], &game, &of(), label.clone());
        give_squad_brains(&game, &mut squad, &start, "sdm_e34");
        assert_eq!(squad.0[1].brain.as_deref().map(|b| b.label()), Some(label.as_str()));
    }

    /// An arena's start points as mp1 lists them: start_point0, 1, then 10 to 15, then 2 to 9 (the
    /// data's order, sorted by name), 20 m apart along x, the x its list place's.
    fn arena() -> Vec<Point> {
        let order = [0, 1, 10, 11, 12, 13, 14, 15, 2, 3, 4, 5, 6, 7, 8, 9];
        order.iter().enumerate().map(|(i, &n)| Point { at: Vec3::new(20.0 * i as f32, 0.0, 0.0), name: h(&format!("start_point{n}")) }).collect()
    }

    /// #852: the player starts on start_point0 and bot k on start_point<k>, whatever the list's
    /// order; a slot whose point someone stands on, or the map lacks, takes the farthest free point.
    #[test]
    fn each_slot_starts_on_its_own_point() {
        let points = arena();
        let (starts, names) = arena_of(&points);
        let bot = |slot: usize| SlotBot { slot, kind: 0, name: format!("b{slot}"), number: None, color: match_rules::NO_ALLEGIANCE, difficulty: None };
        let at = |name: &str| points.iter().find(|p| p.name == h(name)).map(|p| p.at.xz()).unwrap();
        let mut player = Player::new(3);
        player.position = Vec3::new(500.0, 0.0, 0.0);
        let mut squad = Squad(vec![]);
        let made: Vec<(usize, SlotBot)> = (1..=BOTS_MOST).map(|k| (k - 1, bot(k))).collect();
        squad.0 = made.iter().map(|(_, b)| slot_bot(b)).collect();
        start_slots_on(&mut player, &mut squad, &made, true, &starts, &names, None);
        assert_eq!(across(&player), at("start_point0"));
        for (k, m) in squad.0.iter().enumerate() {
            assert_eq!(across(m), at(&format!("start_point{}", k + 1)), "bot {} on its slot's point", k + 1);
        }
        // (the player put on start_point2 by a hook: bot 2 takes the free point farthest from those
        // placed before it, start_point9 at x 300, 140 m from the player)
        let mut player = Player::new(3);
        player.position = Vec3::new(at("start_point2").x, -GROUND, 0.0);
        start_slots_on(&mut player, &mut squad, &made, false, &starts, &names, None);
        assert_eq!(across(&player), at("start_point2"), "where the hook put it");
        assert_eq!(across(&squad.0[0]), at("start_point1"));
        assert_eq!(across(&squad.0[1]), at("start_point9"), "start_point2 has the player on it: the farthest free point");
        let feet: Vec<Vec2> = std::iter::once(across(&player)).chain(squad.0.iter().map(across)).collect();
        assert!(feet.iter().enumerate().all(|(i, a)| feet[i + 1..].iter().all(|b| a.distance(*b) > 1.0)), "a point each: {feet:?}");
        // (#852's review: the player on start_point2's floor 2.18 m under it, as under mp2's
        // start_point6, still stands on it: measured across, bot 2 goes elsewhere)
        let mut player = Player::new(3);
        player.position = Vec3::new(at("start_point2").x, -2.18 - GROUND, 0.0);
        start_slots_on(&mut player, &mut squad, &made, false, &starts, &names, None);
        assert_eq!(across(&squad.0[1]), at("start_point9"), "start_point2 has the player on it, 2.18 m down");
        // (a map with no start_point7: bot 7 on the farthest free point)
        let fewer: Vec<Point> = points.iter().copied().filter(|p| p.name != h("start_point7")).collect();
        let (starts, names) = arena_of(&fewer);
        start_slots_on(&mut player, &mut squad, &made, true, &starts, &names, None);
        assert!(fewer.iter().any(|p| p.at.xz() == across(&squad.0[6])), "bot 7 on one of the map's points");
        assert!(squad.0[..6].iter().all(|m| across(m) != across(&squad.0[6])));
    }

    /// The log names the data's start points (the two-digit team points and the single-digit
    /// ones apart) and gives any other its hash.
    #[test]
    fn start_points_are_named_in_the_log() {
        assert_eq!(point_label(h("start_point03")), "start_point03");
        assert_eq!(point_label(h("start_point3")), "start_point3");
        assert_eq!(point_label(h("start_point29")), "start_point29");
        assert_eq!(point_label(0x1234_5678), "h_12345678");
    }
}
