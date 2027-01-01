//! The front end's MULTIPLAYER submenu (#310; viewer/docs/menu.md § MULTIPLAYER): Reloaded's own
//! main menu entry that groups the game's DEATHMATCH and SQUAD DEATHMATCH, which the game lists
//! on its main menu itself (play_menu.rs `MAIN`), and the match's screens after it. A child of
//! play_menu.rs.
//!
//! The submenu is CAMPAIGN TYPE's screen (game-options h_f9728897, the menu the game's CAMPAIGN
//! entry opens: play_campaign_menus.rs), made from that menu's own items so it looks and moves as
//! the game's sub-menus do: the panel (picture set h_ff6b96da), the typed title (style h_189b1ae9,
//! 484 x 38 at (90, 50)), the group's first two buttons (200 x 20 at (80, 152) and (80, 180),
//! style h_ea5acf71: no font of its own, so the body font at 14 points; `color-normal`, the
//! selected one in `color-selected` with its echo), each button's description (216 x 254 at
//! (314, 118), style h_15405823, shown with its button: its buddy-control) and the A SELECT and
//! B BACK legends (86, 410) and (242, 410). Their animations are the items' own (translation-
//! anims sliding the buttons in, color-anim fading the texts in, the title typed, select-anim
//! echoing the selected button) and play on the menu's clock as CAMPAIGN TYPE's do; so do the
//! sounds: the first button's slide sound as the screen opens, h_ed2b5e99 as the selection moves
//! (round at the ends, as every menu's of the game: `campaign::step_pick`, #950), the select sound
//! going on to the mode's panel.
//!
//! What differs from CAMPAIGN TYPE, all of it Reloaded's choice (the game has no MULTIPLAYER
//! entry):
//!  * the title says MULTIPLAYER (Reloaded's text, `play_menu.rs` `MULTIPLAYER`);
//!  * the group has DEATHMATCH and SQUAD DEATHMATCH in the places of CAMPAIGN and QUICK CAMPAIGN,
//!    in the game's words: the labels of the first buttons of the game's own DEATHMATCH and SQUAD
//!    DEATHMATCH panels (game-options h_1854a812 and h_ec00d7fa: h_f4475e09 and h_0e51acdd; the
//!    main menu's SQUAD DEATHMATCH, h_18653c47, is two lines for its two-line box), and the
//!    descriptions the game's main menu gives the two entries (h_163f7c9d, h_1e9ff6eb), their line
//!    breaks (made for the main menu's 270-unit box) made spaces so the 216-unit box wraps them,
//!    in Reloaded's words for the Xbox ones, as the panels' (`reloaded_words`, the product owner's
//!    call on #785 after D2): "on one PC" for "on one Xbox console", "over a network" for "over
//!    System Link";
//!  * PLATOON takes the third button for the setup preview (#908, play_platoon_menu.rs).
//!  * no RESUME LAST, no System Link group: those are the mode panels' (below);
//!  * no heading band: CAMPAIGN TYPE's SINGLE XBOX CONSOLE band (h_1cc9f852, at (70, 118) in
//!    style h_e8b4c2d6) is dropped along with its SYSTEM LINK one: the product owner's choice
//!    (#310), since the descriptions speak of both ways of playing ("... up to 4 players on one
//!    Xbox console, or up to 8 players over System Link", the game's words), which a band over them
//!    would contradict. The buttons stay where CAMPAIGN TYPE's data puts them, (80, 152) and (80,
//!    180), not moved up into the band's place.
//! Each entry goes on to the game's own panel for its mode (#785, below). Back from the panel
//! returns here, on that mode; Back from here returns to the main menu on MULTIPLAYER. It opens on
//! DEATHMATCH each time it is entered from the main menu (the product owner's choice; CAMPAIGN
//! TYPE too opens on its first button).
//!
//! **The mode's panel** (#785, the product owner's D1): DEATHMATCH TYPE (h_1854a812) or SQUAD
//! DEATHMATCH TYPE (h_ec00d7fa), the panels the game's main menu entries open, drawn from their
//! records as CAMPAIGN TYPE is: the panel, the typed title (the game's DEATHMATCH TYPE, SQUAD
//! DEATHMATCH TYPE), the two bands, the three buttons (the mode's word at (80, 152) under the first
//! band, HOST SESSION at (80, 280) and JOIN SESSION at (80, 308) under the second; Up / Down step
//! from the first to the second over the gap), each with its description, and the legends. The
//! words are the game's but for its Xbox ones (the product owner's D2): the bands say LOCAL PLAY and
//! NETWORK PLAY for SINGLE XBOX CONSOLE and SYSTEM LINK, and the host and join descriptions "over a
//! network" for "over System Link". The first button runs the local match (the game's sequence
//! h_1609e51b / h_eb78e16e: SELECT MISSION, the rules page, SELECT SQUAD in squad deathmatch, the
//! join page; Reloaded's BOTS page is opened from a deathmatch's BOTS row, #809, #874); HOST
//! SESSION runs the host's path (#788, play_host_menu.rs: SELECT PROFILE, Reloaded's SESSION NAME,
//! SELECT MISSION, the rules page without BOTS, SELECT SQUAD in squad deathmatch,
//! then WAITING FOR PEERS in the join page's place); JOIN SESSION opens the session list (#789,
//! play_join_menu.rs: the game's h_fa89ed70 / h_1e0bfe6b, the list, WAITING FOR PEERS as a client,
//! JOIN). The panel opens on its first button (0x100d10: a menu opens on its first selectable item).
//!
//! The mouse works on the submenu and the panel as on the main menu and the campaign path's
//! screens: each button has an invisible target on its own box; pointing at it selects it, a click
//! selects and goes on.
//!
//! **The match's screens** (#420, #785, #786), in the order the game's own do (a capture of its SQUAD
//! DEATHMATCH flow, docs/menu.md; the sequences h_1609e51b and h_eb78e16e): SELECT MISSION first (the
//! map), then the mode's rules page, then SELECT SQUAD in squad deathmatch (two teams, each assigned
//! one of the game's squad deathmatch squads: Brute Force, Ferguson Platoon and the rest), then the join
//! page, JOIN DEATHMATCH or JOIN SQUAD DEATHMATCH (the player's profile, team and character). A local
//! deathmatch's rules page also opens Reloaded's own BOTS page from its BOTS row (#809, #874: each bot's
//! character, team and difficulty), on the way to the join page.
//!  * The rules page (#785) is the game's DEATHMATCH RULES (h_f7b53d0d) or SQUAD DEATHMATCH RULES
//!    (h_ff959b89), drawn from its record: the panel (h_e462c760), the typed title, the rule line,
//!    SCORE LIMIT: and TIME LIMIT: (right-aligned in their boxes, the selected one in its style's
//!    selected colour with its echo), each with its value spinner beside it (the value centred, the
//!    selected row's between the spinner's arrows) and its description under them, and the legends.
//!    The values are the game's (FUN_000efe40, FUN_000eff50: below); Left / Right step them and hold
//!    at the ends, as the game's do. DEATHMATCH RULES has Reloaded's own third row, **BOTS:** (NONE,
//!    1 to 7; the product owner's D4 and their call on #785, a bot squad of four a value before #852),
//!    made from TIME LIMIT's items 40 lower, handed to `Rules::bots`: the bots play_bots.rs puts up
//!    against the player, one character each in the slots after the player's (#852), so one player
//!    with bots may start (the game needs two players). Picking a map sets it to the map's own count
//!    (play_bots.rs `map_bots`: its recommended most less one, #852's guess) until the player changes
//!    it; then a pick keeps theirs (`Setup::map_picked`, #883). A goes on to the join page, but on the
//!    BOTS row with BOTS at 1 or more to the BOTS page (`opens_bots`, #874); while the keys are on that
//!    row the A legend says "Set Up Bots" and a help line under the row's description says what Left /
//!    Right and A do (`OWN_BOTS_HELP`), and a click on BOTS' label does that A (`click_bots_row`). The
//!    limits and BOTS' count are kept until Reloaded quits (play_menu.rs `open_menu`) and nothing saves
//!    them: Reloaded's own rule, as the game writes NO LIMIT and 5:00 back into its match rules each
//!    time a rules page opens (`Setup`).
//!  * The BOTS page (#809, `BotPage`) is Reloaded's own (the game has no bots): DEATHMATCH RULES'
//!    panel and legends, the title BOTS, and a row for each bot BOTS shows, "BOT 1" to "BOT 7" with its
//!    character (RANDOM, then the join page's list: game-options' twenty and Reloaded's fourteen),
//!    its team (the join page's Blue, Red, Green, Yellow and No Allegiance) and its difficulty (SELECT
//!    DIFFICULTY's words STANDARD, HARD and BRUTAL, the game-options levels n -4, 0 and 4), under the
//!    string table's column heads, in the game's styles (`build_bots`); a row starts RANDOM, No
//!    Allegiance, STANDARD (#874; HARD before), so bots nobody set up play those. Up / Down pick the bot,
//!    Q / E (LB / RB) the column, Left / Right the value (round the list), A goes on to the join page and
//!    B back to the rules page; a line says which keys switch the columns. The mouse (#874): pointing at
//!    a value picks its bot and column, a click on its left arrow steps it back and on the value or its
//!    right arrow on, and the A and B legends are A and B (`bots_point`). The rows are kept until changed
//!    or Reloaded quits, through every match (the product owner's decisions of 2026-12-20), and
//!    `Menu::rules` hands the rows BOTS shows to the match as `Rules::bot_list` (play_bots.rs puts them
//!    up: each bot's accuracy at its own level).
//!  * SELECT SQUAD (#420) is the game's page, drawn from its record since #786 (h_e13a3df2,
//!    `M_SELECT_SQUAD`) as the rules pages are from theirs: the panel, the typed title, Team 1 and Team 2
//!    (the record's buttons, the body font at 14 points, the selected one in its style's selected colour
//!    with its echo), each team's squad in its spinner beside it (the selected row's between the arrows),
//!    VS between them, each team's squad's picture (128 x 128, at the right) and the A Select / B Back
//!    legends. A squad with a member still locked (#740, FUN_000f2d50: each of its four through S.vt+0x154,
//!    play_unlocks.rs `Unlocks::locked`; of a Reloaded squad, the members that are game characters,
//!    `own_seat_characters`) has its picture greyed under its team's padlock (FUN_000f0270), and the page
//!    opens with a team whose kept squad is locked on the list's first, Brute Force (FUN_000f1e60: take14
//!    opens on Brute Force vs Brute Force; the game keeps no squad before the first change, 0x30b540, where
//!    Reloaded's start is #420's Brute Force vs the Feral Hunting Pack: `Teams::default`). Up / Down move
//!    between its rows, Left / Right change the row's squad (round the list), A goes on to the join page
//!    (with either team's squad locked, the error sound and "Unlock all members to use squad.":
//!    FUN_000f4380) and B back to the rules page.
//!  * The join page (#786, #787) is the game's: JOIN CAMPAIGN's record (h_0130d4e8: the panel
//!    h_e462c760, A Select and B Back) with the title by the mode (0xf2450: JOIN DEATHMATCH, JOIN SQUAD
//!    DEATHMATCH) and its four quadrant menus (232 x 129, as JOIN CAMPAIGN's: play_campaign_menus.rs),
//!    each a device's (#787, `Teams::seats`; the keyboard and the mouse are one device, each pad
//!    another). The first is woken as the page opens by the device that came through the menus
//!    (FUN_000f44c0); a free one says "Press START to Join", lit for each device there without a
//!    quadrant (FUN_000f37d0), dim otherwise, and A, START or the keyboard's Enter from a device without
//!    one wakes the first free one (FUN_000f3be0). A quadrant runs the matches' sequence h_1bafae47
//!    (`JoinPage`): Select Profile (the profiles DEFAULT, INVERTED and the made ones; the menus' device's
//!    quadrant on the one in force, another on DEFAULT as the game's fresh slot is, 0x7cd20; a made
//!    profile another quadrant holds refused, "Custom profile already selected.", FUN_000f27f0), Select
//!    Team (deathmatch: Blue, Red, Green, Yellow and No Allegiance, game-options' `<team-color>` list,
//!    with the team's flag; squad deathmatch: SELECT SQUAD's two teams' squads, with the squad's picture;
//!    a woken quadrant on the team 0x7cc60 gives: the first colour nobody has, the squad deathmatch team
//!    with fewer players; "Can't join a full team." past four others, FUN_000f2960, which four quadrants
//!    never reach), Select Character (deathmatch: all 20 game-options characters in the game's order,
//!    Tex, Flint, Brutus, Hawk and the other sixteen, then Reloaded's own fourteen
//!    (own_types.rs `DEATHMATCH`: the classes, Edward Kingman ... Private Cogburn, but the V-Squad's
//!    Confed Marine, whose deathmatch character is the game's own Confed Marine, #843, then the Feral
//!    Meancast, the Lesser Priest and the Seer Slave, #832), the four squad slots values 0-3, the
//!    other sixteen their game-options place 4-19 and Reloaded's 20-33; a game character still locked
//!    (#740: S.vt+0x158 asks S.vt+0x154 in deathmatch, play_unlocks.rs `Unlocks::locked`; all but the
//!    squad's four until their canisters are found) has its portrait greyed under the padlock,
//!    FUN_000f0480, and its A refused, "This character is locked.", FUN_000f2e40; Reloaded's fourteen are
//!    open until #848; squad deathmatch: the team's squad's four, a member a teammate on the ready line
//!    has refused, "This character has been taken.", FUN_0007fa90, its portrait drawn disabled,
//!    FUN_000f0480; the page opening on the first character not refused, FUN_000f2130; the character's
//!    picture over the team's flag) and the ready line ("Controller %d is ready! Press START to begin!", or "Controller
//!    %d ready! ..." while every quadrant awake is ready: FUN_000f2700's lines, which the game works out
//!    every frame, `ready_now`). Left / Right step the page's spinner (wrapping),
//!    A (or START) goes on a page, B goes back a page, and B on Select Profile puts the quadrant to sleep;
//!    B from a device without a quadrant leaves the page, back to SELECT SQUAD (squad deathmatch) or the
//!    rules page (a deathmatch, #874), only with every quadrant asleep (FUN_000f3960). On the ready line
//!    A or START runs the game's checks (FUN_000f2c60, `start_check`): "Still waiting on players." while
//!    a quadrant awake isn't ready, "Need at least two players to start." and "All players may not be on
//!    the same team!" in a deathmatch, "One of the squads is empty." in a squad deathmatch, each refusal
//!    with the error sound and its line queued on the status line for 4 s (a line shown is cut to 1 s once
//!    another waits, FUN_000fdfa0: play_mission.rs `Console`, so a second refusal's line follows at once,
//!    take15 of todo/27-saving-progress/). One player ready starts the match,
//!    with their quadrant's choices and their profile put in force (Reloaded's rule: a deathmatch with
//!    bots, a squad deathmatch against the AI squad; a deathmatch with no bots needs two, as
//!    the game's; since #809 one player whose bots all wear the player's colour gets "All players may
//!    not be on the same team!", the bots counted as players); two to four open Reloaded's box ("Play
//!    with 2 to 4 players on one PC isn't available yet.", `MembersBox`, A back to the page as it was),
//!    their roster kept in the `Menu` for #597 and #607.
//! The choices are kept in the `Menu` across screens, and `start_loading` hands them to the match as
//! `match_rules::Rules` (play_match.rs runs them, play_bots.rs puts the other team and the bots up);
//! the deathmatch team colour is kept for when the match plays by it (nothing reads it yet).
//!
//! The squads come from the game's own list (game-options' `<squad>` entries, the five the game
//! offers), then Reloaded's own thirteen (`character_class::RELOADED_SQUADS`, #795: the four squads
//! of classes and the nine presets the test map's squad menu offers too), each with its picture
//! (Reloaded's own for twelve of its thirteen: `character_class::group_picture`); a member is one of a
//! squad's four (game-options' character names, or a Reloaded squad's class or preset member, with
//! its select picture), and the member the player picks is the squad slot they play
//! (`Rules::character`), the other three their squadmates. The other team is a squad of
//! `Player`s on the team table's TEAM1, set to fight (play_bots.rs). Each squad keeps the game
//! deathmatch characters its members are (`SquadData::characters`), whose unlocks open it: a game
//! squad's four, a Reloaded squad's members made from the game's (`own_seat_characters`: the presets'
//! McTavish, Militia and the rest, by their select pictures, and the V-Squad's Confed Marine),
//! Reloaded's own characters open.
//!
//! Test hooks: play_menu.rs's BF_MENU_SCREEN=multiplayer with BF_MENU_PICK=<0|1|2> shows the submenu
//! on that entry, `dm_type` and `sdm_type` the mode's panel on its button BF_MENU_PICK (0 the local
//! match, 1 HOST SESSION, 2 JOIN SESSION), and `setup`, `bots`, `teams` and `members` those screens
//! (`bots`: the BOTS page with BF_MENU_PICK bots, 7 by default, #809; `members`: the join page on Select
//! Profile); BF_MENU_PRESS drives them (with BF_CAPTURE: menu_NNN.png), its
//! `p2:` to `p4:` presses a simulated pad's each (#787), its `point=` and `click=` the mouse's on a
//! target (#874); BF_JOIN_LOG=1 prints each join page press with
//! its device, its quadrant and what it did, and the roster of two to four players ready.
//!
//! The mouse on the join page is the keyboard's device (#787): a click on its own quadrant is A, on a
//! free quadrant while it has none wakes that one, on its own quadrant's spinner arrows Left / Right, on
//! the legends A or B (`click_press`); a click on another device's quadrant does nothing.

use std::collections::HashMap;

use bevy::prelude::*;
use bf_viewer::bf::character::{GameCharacter, GameTeamColor, LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::character_class::{ReloadedSquad, Who};
use bf_viewer::bf::own_types::{game_dm_twin, DEATHMATCH};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuItem, MenuStyle};

use super::super::fonts;
use super::super::mission::{endmenu, Console};
use super::super::profiles::{ProfileParams, Profiles, BUILT_IN_ROWS};
use super::super::{AppState, Settings};
use super::campaign::{self, CampaignMenus};
use super::devices::Device;
use super::{play, Asked, Assets2, Item, Menu, Screen, Sfx, MAIN, MULTIPLAYER, SND_CHANGE, SND_ERROR, SND_MOVE, SND_OPEN, SND_SELECT, SND_SLIDE};

/// DEATHMATCH's word: the label of the first button of the game's own DEATHMATCH panel
/// (game-options h_1854a812, at (80, 152)), one line as CAMPAIGN TYPE's buttons are (the main
/// menu's h_1d317bba is the same word).
const S_DEATHMATCH: u32 = 0xF447_5E09;
/// SQUAD DEATHMATCH's word: the label of the first button of the game's own SQUAD DEATHMATCH panel
/// (game-options h_ec00d7fa, at (80, 152)), "SQUAD DEATHMATCH" in one line; the main menu's
/// h_18653c47 is the same with a line break for its two-line box.
const S_SQUAD_DEATHMATCH: u32 = 0x0E51_ACDD;
/// DEATHMATCH's description: the one the game's main menu shows for it (h_163f7c9d, "Play
/// head-to-head, up to 4 players on one Xbox console, or up to 8 players over System Link."),
/// shown in Reloaded's words (`reloaded_words`: "... on one PC, or up to 8 players over a
/// network.").
const S_DEATHMATCH_ABOUT: u32 = 0x163F_7C9D;
/// SQUAD DEATHMATCH's description: the one the game's main menu shows for it (h_1e9ff6eb, "Fight
/// against friends, each commanding different squads.  Play up to 4 players on one Xbox console, or
/// up to 8 players over System Link."), shown in Reloaded's words as DEATHMATCH's is.
const S_SQUAD_DEATHMATCH_ABOUT: u32 = 0x1E9F_F6EB;
/// The style of CAMPAIGN TYPE's two group headings (h_e8b4c2d6: a fill band under a right-aligned
/// text): SINGLE XBOX CONSOLE (item h_1cc9f852, at (70, 118) in game-options h_f9728897) and SYSTEM
/// LINK (h_0e49a355, at (70, 246)). The submenu has neither: the product owner dropped them (#310),
/// since the descriptions they would head speak of both ways of playing (the mode panels keep
/// theirs).
const STYLE_HEADING: u32 = 0xE8B4_C2D6;
/// The style of CAMPAIGN TYPE's five descriptions (h_15405823), the static texts shown with a button.
pub(super) const STYLE_ABOUT: u32 = 0x1540_5823;

/// DEATHMATCH TYPE (game-options h_1854a812): the panel the game's main menu DEATHMATCH opens.
const M_DM_TYPE: u32 = 0x1854_A812;
/// SQUAD DEATHMATCH TYPE (game-options h_ec00d7fa): the panel the game's main menu SQUAD
/// DEATHMATCH opens.
const M_SDM_TYPE: u32 = 0xEC00_D7FA;
/// DEATHMATCH RULES (game-options h_f7b53d0d): the second page of the game's local deathmatch
/// sequence (h_1609e51b: SELECT MISSION, DEATHMATCH RULES, JOIN).
const M_DM_RULES: u32 = 0xF7B5_3D0D;
/// SQUAD DEATHMATCH RULES (game-options h_ff959b89): the second page of the local squad deathmatch
/// sequence (h_eb78e16e: SELECT MISSION, SQUAD DEATHMATCH RULES, SELECT SQUAD, JOIN).
const M_SDM_RULES: u32 = 0xFF95_9B89;
/// The game-options menus the matches' screens are drawn from (play_campaign_menus.rs `gather`
/// loads their pictures' textures with the path's).
pub(super) const MENUS: [u32; 4] = [M_DM_TYPE, M_SDM_TYPE, M_DM_RULES, M_SDM_RULES];

/// An entry of the submenu: its button's words, its description (both string ids), the level
/// kind of the maps it leads to (SELECT MISSION's list), and the game's panel and rules page for
/// the mode (game-options menus).
pub struct Mode {
    word: u32,
    about: u32,
    pub kind: u32,
    pub(super) panel: u32,
    pub(super) rules: u32,
}

/// The submenu's entries, in order (the menu's `multi`): DEATHMATCH, SQUAD DEATHMATCH.
pub const MODES: [Mode; 2] = [
    Mode { word: S_DEATHMATCH, about: S_DEATHMATCH_ABOUT, kind: LEVEL_DEATHMATCH, panel: M_DM_TYPE, rules: M_DM_RULES },
    Mode { word: S_SQUAD_DEATHMATCH, about: S_SQUAD_DEATHMATCH_ABOUT, kind: LEVEL_SQUAD_DEATHMATCH, panel: M_SDM_TYPE, rules: M_SDM_RULES },
];

/// The entry whose maps are a level kind's (the list SELECT MISSION shows); an unknown kind gives
/// the first, DEATHMATCH.
pub fn mode_of(kind: u32) -> usize {
    MODES.iter().position(|m| m.kind == kind).unwrap_or(0)
}

/// The main menu's MULTIPLAYER chosen: the submenu, on its first entry (as CAMPAIGN TYPE opens on
/// its first button).
pub fn open(menu: &mut Menu) {
    menu.screen = Screen::Multiplayer;
    menu.multi = 0;
}

/// Back from SELECT MISSION: the mode's panel on its local match (the button that led there), the
/// submenu's selection on that mode and the main menu's on MULTIPLAYER for the next Backs.
pub fn back_to(menu: &mut Menu) {
    menu.screen = Screen::MatchType;
    menu.match_type = PANEL_LOCAL;
    menu.multi = mode_of(menu.kind);
    menu.main = main_entry();
}

/// MULTIPLAYER's place on the main menu (every lookup of it goes through here, so they agree).
pub(super) fn main_entry() -> usize {
    MAIN.iter().position(|m| m.0 == MULTIPLAYER).unwrap_or(0)
}

/// Reloaded's extra menu words share the normal button and buddy drawing path.
pub fn add_words(strings: &mut HashMap<u32, String>) {
    strings.insert(h("reloaded_platoon"), "PLATOON".into());
    strings.insert(h("reloaded_platoon_about"), "Set up a large battle between two teams of squads. Choose a Conquest map and your squad. Setup preview only.".into());
}

/// The submenu's menu, made of CAMPAIGN TYPE's (`base`): its items but for the buttons past the
/// first `MODES.len() + 1` and their descriptions, and the group headings (STYLE_HEADING); the kept
/// buttons say the modes' words and their descriptions the modes' texts. Everything else of an
/// item (place, size, style, animations, buddies) is CAMPAIGN TYPE's.
fn derive(base: &GameMenu) -> GameMenu {
    let buddies: Vec<&Vec<u32>> = base.items.iter().filter_map(|i| match &i.kind {
        ItemKind::Button { buddies, .. } => Some(buddies),
        _ => None,
    }).collect();
    // (a button's description is its first buddy)
    let kept: Vec<u32> = buddies.iter().take(MODES.len() + 1).filter_map(|b| b.first().copied()).collect();
    let dropped: Vec<u32> = buddies.iter().skip(MODES.len() + 1).flat_map(|b| b.iter().copied()).collect();
    let mut button = 0;
    let mut items = vec![];
    for item in &base.items {
        let mut item = item.clone();
        match &mut item.kind {
            ItemKind::Button { text, .. } => {
                if button > MODES.len() { continue }
                *text = MODES.get(button).map_or_else(|| h("reloaded_platoon"), |mode| mode.word);
                button += 1;
            }
            ItemKind::Text(id) => {
                if let Some(k) = kept.iter().position(|&n| n == item.name) {
                    *id = MODES.get(k).map_or_else(|| h("reloaded_platoon_about"), |mode| mode.about);
                } else if dropped.contains(&item.name) || item.style == STYLE_HEADING {
                    continue;
                }
            }
            ItemKind::Picture { .. } | ItemKind::Legend { .. } => {}
            _ => continue,
        }
        items.push(item);
    }
    GameMenu { name: base.name, at: base.at, size: base.size, items }
}

/// Build the submenu (play_menu.rs `build` calls it when the menu changes), with entry `pick`
/// selected: CAMPAIGN TYPE's drawing (`campaign::build`'s order: the panel, the buttons, the
/// texts, the legends) of the derived menu, its animations running from when the screen opened
/// (the menu's Clock); the first button's slide sound when it has just `opened`.
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, pick: usize, now: f32,
             opened: bool) {
    let Some(base) = cm.menus.menus.get(&campaign::M_TYPE) else {
        eprintln!("menu: game-options has no menu h_{:08x}", campaign::M_TYPE);
        return;
    };
    let menu = derive(base);
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, &menu, menu.at, &none, None);
    let hidden = campaign::buttons(commands, screen, cm, strings, &menu, pick, now);
    // the title is Reloaded's word; a description's line breaks (the main menu's box is wider)
    // become spaces, and its Xbox words Reloaded's (`reloaded_words`, as the panels')
    let filled = |name: u32| -> Option<Option<String>> {
        let item = menu.items.iter().find(|i| i.name == name)?;
        match item.kind {
            ItemKind::Text(_) if item.style == campaign::STYLE_TYPED => Some(Some(MULTIPLAYER.text(strings))),
            ItemKind::Text(id) if item.style == STYLE_ABOUT => Some(Some(reloaded_words(&super::paragraph(&campaign::string(strings, id))))),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, strings, &menu, menu.at, &hidden, &filled);
    // the mouse's targets: each button's own box
    for (i, item) in menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).enumerate() {
        let at = menu.at + item.at;
        commands.spawn((Button, Item::Mode(i), super::super::hud::at(at.x, at.y, item.size.x, item.size.y), ChildOf(screen)));
    }
    legends(commands, screen, cm, strings, &menu);
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first item's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// A menu's button legends (A Select, B Back), as the campaign path draws them.
pub(super) fn legends(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu) {
    legends_worded(commands, screen, cm, strings, menu, None);
}

/// `legends`, with `select` for the A legend's word where one is given: the rules page's "Set Up Bots"
/// (#874).
fn legends_worded(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu,
                  select: Option<&str>) {
    for item in &menu.items {
        let ItemKind::Legend { button, label } = item.kind else { continue };
        match select.filter(|_| item.name == I_LEGEND_SELECT) {
            Some(word) => {
                let letter = campaign::string(strings, button).chars().next().unwrap_or(' ');
                campaign::legend_word(commands, screen, cm, menu.at, item, letter, word, true);
            }
            None => campaign::legend(commands, screen, cm, strings, menu.at, item, button, label, true),
        }
    }
}

/// The submenu takes the frame's presses: up and down move the selection (round at the ends, as
/// CAMPAIGN TYPE's: `campaign::step_pick`), A goes on to the mode's panel on its first button with the select
/// sound (its title's letters click as they type: campaign::animate), B goes back to the main menu
/// on MULTIPLAYER (no sound: the main menu plays its opening ones).
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx) {
    let mut pick = menu.multi.min(MODES.len());
    if campaign::step_pick(commands, sfx, &mut pick, MODES.len() + 1, asked) {
        menu.multi = pick;
    } else if asked.select {
        if pick == MODES.len() {
            menu.screen = Screen::Platoon(super::platoon::Page::Session);
            play(commands, sfx, SND_SELECT);
            return;
        }
        menu.kind = MODES[pick].kind;
        menu.match_type = PANEL_LOCAL;
        menu.screen = Screen::MatchType;
        play(commands, sfx, SND_SELECT);
    } else if asked.back {
        menu.screen = Screen::Main;
        menu.main = main_entry();
    }
}

// ---- the mode's panel: DEATHMATCH TYPE, SQUAD DEATHMATCH TYPE (#785) ----

/// The panel's first button, the local match (the mode's word: h_0979ed1b / h_0fa1422b at
/// (80, 152)), the game's sequence to SELECT MISSION, the rules page and the join page.
pub const PANEL_LOCAL: usize = 0;
/// The panel's second button, HOST SESSION (h_e292ad40 / h_fdb9e23f at (80, 280)).
pub const PANEL_HOST: usize = 1;
/// The panel's third button, JOIN SESSION (h_e40f27d3 / h_f6b9bd4b at (80, 308)).
pub const PANEL_JOIN: usize = 2;
/// The panel's buttons (both panels' records have these three, in this order).
const PANEL_BUTTONS: usize = 3;
/// The first band's text, SINGLE XBOX CONSOLE (h_ee9aa66d, item h_1cc9f852 at (70, 118)).
const S_BAND_LOCAL: u32 = 0xEE9A_A66D;
/// The second band's text, SYSTEM LINK (h_f30ddf1d, item h_0e49a355 at (70, 246)).
const S_BAND_NETWORK: u32 = 0xF30D_DF1D;
/// Reloaded's word for the first band (the product owner's D2, in place of SINGLE XBOX CONSOLE).
const OWN_LOCAL: &str = "LOCAL PLAY";
/// Reloaded's word for the second band (D2, in place of SYSTEM LINK).
const OWN_NETWORK: &str = "NETWORK PLAY";
/// The game's "System Link" in HOST SESSION's and JOIN SESSION's descriptions (h_e217041e,
/// h_f14107c8, h_ea6ce8a4, h_f93aeb72: "... with 2 to 8 players over System Link.") and the
/// submenu's (h_163f7c9d, h_1e9ff6eb: "... or up to 8 players over System Link."), and Reloaded's
/// words for it (D2).
const SYSTEM_LINK: (&str, &str) = ("System Link", "a network");
/// The game's "one Xbox console" in the submenu's descriptions (h_163f7c9d, h_1e9ff6eb: "... up to 4
/// players on one Xbox console, ..."), and Reloaded's words for it (the product owner's call on
/// #785, after D2). The panels' texts have none (their local descriptions say "split-screen").
const XBOX_CONSOLE: (&str, &str) = ("one Xbox console", "one PC");

/// The other Xbox words of the texts HOST SESSION's pages and CAMPAIGN TYPE show (#788, D2), each with
/// Reloaded's, in the order they're put in (a phrase before the words in it): the host's leave question
/// (h_e76f4da1, "Leave System Link game?"), CAMPAIGN TYPE's descriptions (h_186b7d31 "... on one
/// Xbox.", h_1919859b and h_0a4f864d "... on 2 to 4 Xbox consoles over System Link."), WAITING FOR
/// PEERS' host line (h_f8f5f38a, "Xbox 1 (Host)\nYour Xbox Console") and its rows' names ("Xbox %d",
/// h_0aa82cee).
const XBOX_WORDS: [(&str, &str); 5] =
    [("Leave System Link game?", "Leave the network game?"), ("Xbox consoles", "PCs"), ("one Xbox", "one PC"), ("Your Xbox Console", "Your PC"),
     ("Xbox ", "PC ")];

/// A game text with its Xbox words in Reloaded's (D2), the same on the submenu, the panels, CAMPAIGN
/// TYPE and HOST SESSION's pages (#788): "one PC" for "one Xbox console", the words of `XBOX_WORDS`,
/// "a network" for "System Link". The string table is English (bf::character reads
/// string-table-en.xmb), so the game's words are found as they are.
pub(super) fn reloaded_words(text: &str) -> String {
    let mut text = text.replace(XBOX_CONSOLE.0, XBOX_CONSOLE.1);
    for (game, own) in XBOX_WORDS {
        text = text.replace(game, own);
    }
    text.replace(SYSTEM_LINK.0, SYSTEM_LINK.1)
}

/// A text of the mode's panel in the words it shows: the game's, but for its Xbox words (D2): the
/// bands LOCAL PLAY and NETWORK PLAY, and a description's in `reloaded_words`' ("a network" for
/// "System Link"). CAMPAIGN TYPE's texts are shown in them too (#788: its bands are the panels').
pub(super) fn panel_word(strings: &HashMap<u32, String>, id: u32) -> String {
    match id {
        S_BAND_LOCAL => OWN_LOCAL.to_string(),
        S_BAND_NETWORK => OWN_NETWORK.to_string(),
        _ => reloaded_words(&campaign::string(strings, id)),
    }
}

/// Build the mode's panel (`mode` a place in MODES) with button `pick` selected, from its record
/// as CAMPAIGN TYPE is drawn (`campaign::build`'s order: the pictures, the buttons, the texts, the
/// legends): the buttons in the game's words, the bands and descriptions in `panel_word`'s; each
/// button a mouse target (`Item::MatchType`); the first button's slide sound when it has just
/// `opened`.
#[allow(clippy::too_many_arguments)]
pub fn build_panel(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, mode: usize, pick: usize,
                   now: f32, opened: bool) {
    let id = MODES[mode.min(MODES.len() - 1)].panel;
    let Some(menu) = cm.menus.menus.get(&id) else {
        eprintln!("menu: game-options has no menu h_{id:08x}");
        return;
    };
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    let hidden = campaign::buttons(commands, screen, cm, strings, menu, pick.min(PANEL_BUTTONS - 1), now);
    let filled = |name: u32| -> Option<Option<String>> {
        match menu.items.iter().find(|i| i.name == name)?.kind {
            ItemKind::Text(id) => Some(Some(panel_word(strings, id))),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, strings, menu, menu.at, &hidden, &filled);
    for (i, item) in menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).enumerate() {
        let at = menu.at + item.at;
        commands.spawn((Button, Item::MatchType(i), super::super::hud::at(at.x, at.y, item.size.x, item.size.y), ChildOf(screen)));
    }
    legends(commands, screen, cm, strings, menu);
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first button's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// The mode's panel takes the frame's presses: Up / Down move between its three buttons (round at
/// the ends, `campaign::step_pick`); A on the local match goes on to SELECT MISSION for the mode with the select
/// and open sounds (the error sound if the level list has none of its maps), on HOST SESSION to the
/// host's path (#788, play_host_menu.rs `open`: SELECT PROFILE on the profile in force, with the
/// select sound; the error sound without the campaign path's menus), on JOIN SESSION to the session
/// list (#789, play_join_menu.rs `open`, with the select sound); B goes back to the submenu on the
/// mode.
#[allow(clippy::too_many_arguments)]
pub fn panel_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, cm: Option<&CampaignMenus>,
                   profiles: &Profiles) {
    let mut pick = menu.match_type.min(PANEL_BUTTONS - 1);
    if campaign::step_pick(commands, sfx, &mut pick, PANEL_BUTTONS, asked) {
        menu.match_type = pick;
    } else if asked.select {
        if pick == PANEL_HOST {
            match cm {
                Some(cm) => super::host::open(commands, sfx, menu, super::host::Mode::of_kind(menu.kind), cm, profiles),
                None => play(commands, sfx, SND_ERROR),
            }
        } else if pick == PANEL_JOIN {
            super::join::open(commands, sfx, menu, super::host::Mode::of_kind(menu.kind), cm);
        } else if assets.maps.get(&menu.kind).is_some_and(|m| !m.is_empty()) {
            // (the map first, as the game's own sequence has it: SELECT MISSION, then its rules; a
            // local match, nothing hosted)
            menu.host = Default::default();
            menu.screen = Screen::Missions;
            play(commands, sfx, SND_SELECT);
            play(commands, sfx, SND_OPEN);
        } else {
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.back {
        menu.screen = Screen::Multiplayer;
        menu.multi = mode_of(menu.kind);
    }
}

// ---- the rules pages: DEATHMATCH RULES, SQUAD DEATHMATCH RULES (#785) ----

/// A value spinner's element in a menu record (`<h_fbe6d17c>`: bf::menus `ItemKind::Other`), the
/// game's text-spinner: SCORE LIMIT's h_0cddac1d and TIME LIMIT's h_f62780e7 on the rules pages.
const SPINNER: u32 = 0xFBE6_D17C;
/// The rules pages' rule line (item h_fdfbe3cd at (70, 118), 462 x 24, style h_1abb17bc: "Match
/// ends when kill limit or time limit is reached.", h_edd570fa, in deathmatch; "score limit",
/// h_e46ff524, in squad deathmatch). A static text is enabled, so shown in its normal colour
/// (FUN_000ee640, FUN_000ef3a0), and the pages' controller doesn't disable it (its item init 0xf49c0
/// has no case for it): drawn so here, not in the disabled grey `endmenu::text_item` gives a static
/// text by default.
pub(super) const I_RULE_LINE: u32 = 0xFDFB_E3CD;
/// SCORE LIMIT's button (h_1545bf52, at (70, 160) on both pages).
const I_SCORE_BUTTON: u32 = 0x1545_BF52;
/// TIME LIMIT's button, spinner and description (h_0b0417b5 at (70, 200), h_f62780e7 at (320, 200),
/// h_f4057fd3 at (74, 288)): Reloaded's BOTS row is made of copies of them (`with_bots`).
const I_TIME_BUTTON: u32 = 0x0B04_17B5;
const I_TIME_SPINNER: u32 = 0xF627_80E7;
const I_TIME_ABOUT: u32 = 0xF405_7FD3;
/// The pitch of the rules pages' rows where the record doesn't give both: SCORE LIMIT's button at
/// y 160, TIME LIMIT's at 200 (`with_bots` measures it from the record).
const ROW_PITCH: f32 = 40.0;
/// The game's NO LIMIT (h_0e5c5893): SCORE LIMIT's first value (FUN_000efe40).
const S_NO_LIMIT: u32 = 0x0E5C_5893;
/// Reloaded's BOTS row (the product owner's D4; #420 first had one, BOT SQUADS: until #852 made
/// each bot one character): its label, in the style of the game's "SCORE LIMIT:" and "TIME LIMIT:".
const OWN_BOTS: &str = "BOTS:";
/// BOTS' description, Reloaded's own, in the description box the other rows' share (two spaces
/// between sentences, as the game's descriptions have them): each bot plays a deathmatch character
/// with No Allegiance (play_bots.rs `slot_bots`, #852).
const OWN_BOTS_ABOUT: &str = "Add bots to the match.  Each one plays a character of its own and fights you and every other bot.";
/// BOTS' first value: no bots.
const OWN_NONE: &str = "NONE";
/// The BOTS row's place in `Setup::row`: the third row of DEATHMATCH RULES, under SCORE LIMIT and TIME
/// LIMIT.
const BOTS_ROW: usize = 2;
/// The help line under the BOTS row's description while the row is selected and BOTS is 1 or more
/// (#874, the product owner's choice of words: Reloaded's own): what Left / Right and A do there.
const OWN_BOTS_HELP: &str = "Left / Right: how many. A: choose each bot's character, team and difficulty.";
/// Reloaded's word for the rules page's A legend on the BOTS row while A opens the BOTS page (#874), in
/// place of the record's "Select".
const OWN_SET_UP_BOTS: &str = "Set Up Bots";
/// The ids of Reloaded's own words on the BOTS row (hashes of the words: the string table
/// hasn't them), which `setup_word` gives back as the words.
const S_OWN_BOTS: u32 = h(OWN_BOTS);
const S_OWN_BOTS_ABOUT: u32 = h(OWN_BOTS_ABOUT);
const S_OWN_BOTS_HELP: u32 = h(OWN_BOTS_HELP);
/// The names of BOTS' button, spinner and description items (Reloaded's own, hashes of these
/// names, kept from when the row was BOT SQUADS), and of its help line (#874).
const I_BOTS_BUTTON: u32 = h("reloaded bot squads button");
const I_BOTS_SPINNER: u32 = h("reloaded bot squads spinner");
const I_BOTS_ABOUT: u32 = h("reloaded bot squads description");
pub(super) const I_BOTS_HELP: u32 = h("reloaded bots help line");
/// The help line's top below its row's description's (74, 288): the description's two lines of 20 units
/// (`fonts::BODY12`'s height; it wraps to two in its 456) and 6 more. The help line wraps to two lines
/// as well, and at 6 more its second line ends clear of the panel's bottom edge (at y 376, measured on a
/// capture); Reloaded's own layout (`the_bots_page_fits_its_words`).
const BOTS_HELP_DROP: f32 = 46.0;
/// TIME LIMIT's values in minutes (FUN_000eff50, the spinner's fill as the page opens): 5 to 60 in
/// fives, each "%d:00"; it has no NO LIMIT.
const TIMES: [u32; 12] = [5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60];
/// SCORE LIMIT's highest value (FUN_000efe40): 50 in deathmatch, 15 when the session's mode is
/// squad deathmatch (h_efb18d28).
const SCORE_MOST: [u32; 2] = [50, 15];
/// The most bots BOTS offers: as many as a deathmatch puts up (play_bots.rs `BOTS_MOST`: the player
/// manager's eight slots less the player's).
const BOTS_MOST: usize = crate::play_bots::BOTS_MOST;
/// BOTS' value as the front end starts: one bot, so a deathmatch started from the front end has
/// someone to fight unless the row is set to NONE (the product owner's call on #785). Picking a map
/// sets it to the map's own count (play_menu.rs `missions_input`, play_bots.rs `map_bots`) until the
/// player changes it (`Setup::map_picked`, #883).
const BOTS_DEFAULT: usize = 1;

/// SCORE LIMIT's values in `mode` (FUN_000efe40): NO LIMIT (0), then 5 to SCORE_MOST in fives.
fn scores(mode: usize) -> Vec<u32> {
    std::iter::once(0).chain((5..=SCORE_MOST[mode.min(1)]).step_by(5)).collect()
}

/// The rules page's choices, kept in the `Menu` across screens and, until Reloaded quits, from one
/// front end's `Menu` to the next (play_menu.rs `open_menu`, #883): the row the keys are on and each
/// row's value. Keeping them is Reloaded's own rule (the product owner's of 2026-12-20 and
/// 2026-12-22). The game stores its limits in the session's match rules (session+0x5a8, the session's
/// vtable +0x1e4: +0 the score limit, +4 the time limit's minutes, written by the spinners' change
/// handlers FUN_000efcd0 / FUN_000efd40) but resets them each time a rules page opens: the fill of
/// each spinner (FUN_000efe40, FUN_000eff50) adds its first entry, NO LIMIT or 5:00, which is selected
/// as it lands and written into the record (at 0xefd28, 0xefd98) before the fill reads the record back
/// to select by value (by the code, not filmed). One record for both modes here too. `Default` is what
/// the game's page opens on for the limits, NO LIMIT and 5:00 (0 is no time value, so it shows the
/// first); BOTS starts at BOTS_DEFAULT, one bot (then the map's own count, `map_bots`, once a map is
/// picked, until the player changes it: `map_picked`). Nothing saves them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Setup {
    /// the row the keys are on: 0 SCORE LIMIT, 1 TIME LIMIT, 2 BOTS (deathmatch's)
    pub row: usize,
    /// SCORE LIMIT's value: 0 NO LIMIT, else kills (points in squad deathmatch)
    pub score: u32,
    /// TIME LIMIT's minutes (0: none set, shown and played as the first value, 5:00)
    pub time: u32,
    /// BOTS: how many (0 NONE)
    pub bots: usize,
    /// whether the player has changed BOTS (a Left or Right that moved it): from then on a map pick
    /// keeps their count (`map_picked`) instead of the map's own (#883)
    pub bots_changed: bool,
    /// when the row was selected (the menu's clock, play_menu.rs `menu_clock`): its label's echo
    /// runs from then, or from when the page opened, whichever is later; a value's change doesn't
    /// start it again (the button stays selected)
    pub since: f32,
}

impl Default for Setup {
    /// The page as the front end starts it (see `Setup`): the first row, NO LIMIT, 5:00, one bot.
    fn default() -> Self {
        Setup { row: 0, score: 0, time: 0, bots: BOTS_DEFAULT, bots_changed: false, since: 0.0 }
    }
}

impl Setup {
    /// The rows of `mode`'s rules page: SCORE LIMIT and TIME LIMIT, and in deathmatch BOTS.
    pub fn rows(mode: usize) -> usize {
        if mode == 0 { 3 } else { 2 }
    }

    /// SCORE LIMIT's place in `mode`'s values: the one equal to `score`, or the first when none is
    /// (as FUN_000efe40 selects by value; a deathmatch's 50, kept by Reloaded, isn't a squad
    /// deathmatch value).
    fn score_at(&self, mode: usize) -> usize {
        scores(mode).iter().position(|&v| v == self.score).unwrap_or(0)
    }

    /// TIME LIMIT's place in TIMES: the one equal to `time`, or the first (FUN_000eff50).
    fn time_at(&self) -> usize {
        TIMES.iter().position(|&m| m == self.time).unwrap_or(0)
    }

    /// Row `row`'s value as its spinner says it: the game's NO LIMIT or a number; a time as m:00
    /// (the game's "%d:00"); BOTS' NONE or a number.
    pub fn value(&self, mode: usize, row: usize, strings: &HashMap<u32, String>) -> String {
        match row {
            0 => match scores(mode)[self.score_at(mode)] {
                0 => word(strings, S_NO_LIMIT, "NO LIMIT"),
                s => s.to_string(),
            },
            1 => format!("{}:00", TIMES[self.time_at()]),
            _ => match self.bots.min(BOTS_MOST) {
                0 => OWN_NONE.to_string(),
                n => n.to_string(),
            },
        }
    }

    /// The limits and bots a map started from `mode`'s page plays by (play_match.rs,
    /// play_bots.rs), what the spinners show; the squads and the member are the squad pages'
    /// (play_menu.rs `Menu::rules`). Squad deathmatch has no bots: its other team is the AI
    /// squad. `bots` is whether the page offered BOTS (`shown_rows`): off on a host's page
    /// (#788: D4 adds the row to a local match only), whose match has none whatever the row was left
    /// at by a local one.
    pub fn rules(&self, mode: usize, bots: bool) -> crate::match_rules::Rules {
        let score = scores(mode)[self.score_at(mode)];
        crate::match_rules::Rules {
            time_limit: crate::match_rules::Rules::minutes(TIMES[self.time_at()]),
            score_limit: (score > 0).then_some(score),
            bots: if mode == 0 && bots { self.bots.min(BOTS_MOST) } else { 0 },
            ..Default::default()
        }
    }

    /// BOTS as a deathmatch map is picked (play_menu.rs `missions_input`), `most` the most players the
    /// map's record recommends: the map's own count (play_bots.rs `map_bots`, #852) until the player
    /// has changed BOTS, then theirs, on every arena, however few players its record recommends
    /// (Arena, mp1, recommends 4 at most). The only clamp is BOTS_MOST, 7, the room every arena has:
    /// the player's slot and seven bots' start points (play_bots.rs `SLOT_POINTS`). Reloaded's own
    /// rule, the product owner's: "if you change it then it is your number" (2026-12-20), up to 7 on
    /// every arena (2026-12-23), #883.
    pub fn map_picked(&mut self, most: usize) {
        self.bots = if self.bots_changed { self.bots.min(BOTS_MOST) } else { crate::play_bots::map_bots(most) };
    }

    /// Left / Right (`d` -1 or 1) on the selected row: its next or previous value, held at the ends
    /// (the rules spinners don't wrap: the item init 0xf49c0 clears both one's +0x80 bit 0 after
    /// filling them, so FUN_0010c7d0 holds their ends); whether it changed (the change sound plays
    /// only then: 0x10c410).
    fn step(&mut self, mode: usize, d: isize) -> bool {
        let to = |at: usize, n: usize| (at as isize + d).clamp(0, n as isize - 1) as usize;
        match self.row.min(Self::rows(mode) - 1) {
            0 => {
                let list = scores(mode);
                let at = self.score_at(mode);
                let next = to(at, list.len());
                if next == at {
                    return false;
                }
                self.score = list[next];
            }
            1 => {
                let at = self.time_at();
                let next = to(at, TIMES.len());
                if next == at {
                    return false;
                }
                self.time = TIMES[next];
            }
            _ => {
                let at = self.bots.min(BOTS_MOST);
                let next = to(at, BOTS_MOST + 1);
                if next == at {
                    return false;
                }
                // (a changed count is the player's from now on: `map_picked`, #883)
                (self.bots, self.bots_changed) = (next, true);
            }
        }
        true
    }
}

/// A word of the rules pages: Reloaded's own on BOTS' row (its ids are hashes of the words),
/// the string table's for the rest.
fn setup_word(strings: &HashMap<u32, String>, id: u32) -> String {
    match id {
        S_OWN_BOTS => OWN_BOTS.to_string(),
        S_OWN_BOTS_ABOUT => OWN_BOTS_ABOUT.to_string(),
        S_OWN_BOTS_HELP => OWN_BOTS_HELP.to_string(),
        _ => campaign::string(strings, id),
    }
}

/// DEATHMATCH RULES with Reloaded's BOTS row under TIME LIMIT (D4): copies of TIME LIMIT's
/// button and spinner a row lower (the record's pitch, SCORE LIMIT's button to TIME LIMIT's), and of
/// its description in its place, each named and worded as Reloaded's own (`setup_word`); every
/// other part (size, style, animations) is TIME LIMIT's. Each copy follows its original, so the
/// button is the page's third. Under the description the help line (#874), a copy of it two lines high and
/// `BOTS_HELP_DROP` lower, its buddy too, so it shows with the row.
pub(super) fn with_bots(base: &GameMenu) -> GameMenu {
    let y = |name: u32| base.items.iter().find(|i| i.name == name).map(|i| i.at.y);
    let pitch = match (y(I_SCORE_BUTTON), y(I_TIME_BUTTON)) {
        (Some(a), Some(b)) if b > a => b - a,
        _ => ROW_PITCH,
    };
    let mut items = vec![];
    for item in &base.items {
        items.push(item.clone());
        let mut copy = item.clone();
        match item.name {
            I_TIME_BUTTON => {
                copy.name = I_BOTS_BUTTON;
                copy.at.y += pitch;
                if let ItemKind::Button { text, buddies } = &mut copy.kind {
                    *text = S_OWN_BOTS;
                    *buddies = vec![I_BOTS_SPINNER, I_BOTS_ABOUT, I_BOTS_HELP];
                }
            }
            I_TIME_SPINNER => {
                copy.name = I_BOTS_SPINNER;
                copy.at.y += pitch;
            }
            I_TIME_ABOUT => {
                copy.name = I_BOTS_ABOUT;
                if let ItemKind::Text(id) = &mut copy.kind {
                    *id = S_OWN_BOTS_ABOUT;
                }
            }
            _ => continue,
        }
        items.push(copy);
        if item.name == I_TIME_ABOUT {
            items.push(MenuItem { kind: ItemKind::Text(S_OWN_BOTS_HELP), name: I_BOTS_HELP, at: item.at + Vec2::new(0.0, BOTS_HELP_DROP),
                                  size: Vec2::new(item.size.x, 2.0 * fonts::BODY12.height()), ..item.clone() });
        }
    }
    GameMenu { items, ..base.clone() }
}

/// The rules page's rows' spinners, in its buttons' order: each button's buddy that is a spinner
/// (its first buddy in the data; None where a button has none).
pub(super) fn spinners(menu: &GameMenu) -> Vec<Option<&MenuItem>> {
    menu.items.iter().filter_map(|b| match &b.kind {
        ItemKind::Button { buddies, .. } => Some(buddies),
        _ => None,
    }).map(|buddies| buddies.iter().find_map(|n| menu.items.iter().find(|i| i.name == *n && matches!(i.kind, ItemKind::Other(SPINNER)))))
        .collect()
}

/// The rows of `mode`'s rules page as it is shown: `Setup::rows`', but for a deathmatch's BOTS
/// when `bots` is off (a host's page, #788: the product owner's D4 adds bots to a local match
/// only, and the game's own DEATHMATCH RULES has SCORE LIMIT and TIME LIMIT).
fn shown_rows(mode: usize, bots: bool) -> usize {
    if bots { Setup::rows(mode) } else { Setup::rows(mode).min(2) }
}

/// Draw `mode`'s rules page (see the module notes) from its record (DEATHMATCH RULES with BOTS,
/// `with_bots`, but on a host's page: `bots` off, #788): the panel, the buttons (their labels,
/// the selected one in its style's selected colour with its echo, born at `echo_from`), the typed
/// title and the selected row's description (`campaign::texts`), the rule line in its normal colour,
/// each row's spinner with its value (the selected row's between its arrows) and the legends; the
/// first button's slide sound when it has just `opened`. While the keys are on BOTS at 1 or more
/// (`opens_bots`, #874) the A legend says "Set Up Bots" and the row's help line shows. BOTS' label is a
/// mouse target (`Item::BotsRow`, `click_bots_row`).
#[allow(clippy::too_many_arguments)]
pub fn build_setup(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, setup: &Setup, mode: usize,
                   bots: bool, echo_from: f32, opened: bool) {
    let mode = mode.min(MODES.len() - 1);
    let Some(base) = cm.menus.menus.get(&MODES[mode].rules) else {
        eprintln!("menu: game-options has no menu h_{:08x}", MODES[mode].rules);
        return;
    };
    let menu = if mode == 0 && bots { with_bots(base) } else { base.clone() };
    let row = setup.row.min(shown_rows(mode, bots) - 1);
    let opens = opens_bots(setup, mode, bots);
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, &menu, menu.at, &none, None);
    let hidden = campaign::buttons_worded(commands, screen, cm, &menu, row, echo_from, &|id| setup_word(strings, id));
    let filled = |name: u32| -> Option<Option<String>> {
        match menu.items.iter().find(|i| i.name == name)?.kind {
            // (the rule line: below, in its normal colour)
            ItemKind::Text(_) if name == I_RULE_LINE => Some(None),
            // (the help line only while A would open the BOTS page: not at NONE, #874)
            ItemKind::Text(_) if name == I_BOTS_HELP && !opens => Some(None),
            ItemKind::Text(id) => Some(Some(setup_word(strings, id))),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, strings, &menu, menu.at, &hidden, &filled);
    if let Some(item) = menu.items.iter().find(|i| i.name == I_RULE_LINE) {
        if let ItemKind::Text(id) = item.kind {
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            let normal = style.color.map(|c| vec![campaign::rgba(c)]);
            endmenu::text_item(commands, screen, menu.at, item, &style, &setup_word(strings, id), normal, 0.0);
        }
    }
    for (k, spinner) in spinners(&menu).into_iter().enumerate() {
        if let Some(item) = spinner {
            campaign::spinner(commands, screen, cm, menu.at, item, &setup.value(mode, k, strings), k == row);
        }
    }
    legends_worded(commands, screen, cm, strings, &menu, opens.then_some(OWN_SET_UP_BOTS));
    // (the mouse's target on the BOTS row, #874: its button's box, as the menus' buttons have; the
    // other rows have none)
    if let Some(item) = menu.items.iter().find(|i| i.name == I_BOTS_BUTTON) {
        let at = menu.at + item.at;
        commands.spawn((Button, Item::BotsRow, super::super::hud::at(at.x, at.y, item.size.x, item.size.y), ChildOf(screen)));
    }
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first button's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// The rules page takes the frame's presses (see the module notes): Up / Down the row (round at the
/// ends, `campaign::step_pick`; `now`, the menu's clock, starts the row's echo), Left / Right its value (held
/// at the ends, the change sound only when it moved), A on to SELECT SQUAD in squad deathmatch (each
/// team on its kept squad if that is open, else the list's first: `Teams::open_squads`, by `locked`),
/// in a local deathmatch to the join page, but on the BOTS row while BOTS is 1 or more to Reloaded's
/// BOTS page (#874, `opens_bots`: on its first bot's character), a host's deathmatch to WAITING FOR
/// PEERS (#788; the error sound if the mode has no map), and B back to SELECT MISSION, with no sound of
/// its own. A host's DEATHMATCH RULES has no BOTS row (`shown_rows`). The page keeps its row whichever
/// page it is come back to from.
pub fn setup_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, now: f32,
                   locked: &dyn Fn(u32) -> bool) {
    let mode = mode_of(menu.kind);
    let rows = shown_rows(mode, menu.host.mode.is_none());
    let mut s = menu.setup;
    s.row = s.row.min(rows - 1);
    let row = s.row;
    if campaign::step_pick(commands, sfx, &mut s.row, rows, asked) {
        if s.row != row {
            s.since = now;
        }
    } else if asked.left || asked.right {
        if s.step(mode, if asked.left { -1 } else { 1 }) {
            play(commands, sfx, SND_CHANGE);
        }
    } else if asked.select {
        if assets.maps.get(&menu.kind).is_some_and(|m| !m.is_empty()) {
            play(commands, sfx, SND_SELECT);
            play(commands, sfx, SND_OPEN);
            // (deathmatch has no squads to pick: the game's sequence h_1609e51b goes on to JOIN, a
            // host's to WAITING FOR PEERS in JOIN's place, #788)
            if menu.kind != LEVEL_DEATHMATCH {
                // (SELECT SQUAD's spinners filled as it opens, FUN_000f1e60: a locked squad kept falls
                // back to the list's first)
                menu.teams.open_squads(&assets.squads, locked);
                menu.screen = Screen::Teams;
            } else if !super::host::peers_instead(menu, super::host::Mode::Deathmatch) {
                if opens_bots(&s, mode, menu.host.mode.is_none()) {
                    // (Reloaded's BOTS page, #809, opened from its row, #874: on its first bot's
                    // character each time the rules page opens it; its rows are kept)
                    (menu.bot_page.row, menu.bot_page.column) = (0, 0);
                    menu.screen = Screen::Bots;
                } else {
                    // (its first quadrant the device that pressed A's, #787: a click's the keyboard's)
                    menu.teams.open_join(asked.device.unwrap_or(Device::Keys));
                    menu.screen = Screen::Members;
                }
            }
        } else {
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.back {
        menu.screen = Screen::Missions;
    }
    menu.setup = s;
}

/// A string of the string table (the game's), or `fallback` where the data has none.
fn word(strings: &HashMap<u32, String>, id: u32, fallback: &str) -> String {
    strings.get(&id).filter(|w| !w.is_empty()).cloned().unwrap_or_else(|| fallback.to_string())
}

// ---- the BOTS page (#809): each bot's character, team and difficulty ----

/// The BOTS page's title, Reloaded's own word (the string table has no "BOTS": the ticket's leads),
/// drawn whole in the place and style of DEATHMATCH RULES' typed title (its static text in style
/// h_189b1ae9 at (90, 50), 484 x 38): the page doesn't type it in as the game's pages do.
const OWN_BOTS_TITLE: &str = "BOTS";
/// A row's label, Reloaded's own word with the bot's number, "BOT 1" to "BOT 7" (the string table has
/// no "BOT"; its "PLAYER %d", h_1bf1c03d, is for players).
const OWN_BOT: &str = "BOT";
/// The character spinner's first value, Reloaded's own word: a character drawn as the match starts
/// (`Pick::Draw`, play_bots.rs `pick_bots`: one no one else plays, never the player's own, the product
/// owner's decision of 2026-12-20).
const OWN_RANDOM: &str = "RANDOM";
/// The page's line of help, Reloaded's own words (the lead's suggestion on #809, kept by the product
/// owner): the keys that move between the columns, which no legend says (the record's legends are A
/// Select and B Back). Q / E are the keyboard's LB / RB in the front end (play_menu.rs `input`).
const OWN_BOTS_KEYS: &str = "Q / E (LB / RB): switch columns";
/// The column heads, the string table's words (h_fd27288e "Character", h_103bc1dc "Team", h_ed4278d9
/// "Difficulty"; the ticket's leads), each with its word as the fallback where the data has none.
const S_BOTS_HEADS: [(u32, &str); 3] = [(0xFD27_288E, "Character"), (0x103B_C1DC, "Team"), (0xED42_78D9, "Difficulty")];
/// The rows' labels' style: SELECT SQUAD's row labels' (h_f0430e46: its Team 1 and Team 2 at (70, 190)
/// and (70, 270), 92 x 20; PROFILE OPTIONS' rows' too), the body font at 14 points, right-aligned and
/// centred down, 30 110 150 (the selected bot's 167 217 255) with a black edge.
const STYLE_BOT_LABEL: u32 = 0xF043_0E46;
/// The column heads' style: the rules pages' rule line's (h_1abb17bc, `I_RULE_LINE`), the body font at
/// 14 points, centred, in its normal colour 30 110 150 with a black edge, as the rule line is drawn.
const STYLE_BOT_HEAD: u32 = 0x1ABB_17BC;
/// The values' style: the join page's quadrant spinners' (h_e6eafcd9: Select Profile's h_017c025b,
/// Select Team's h_17e9b6bd and Select Character's h_f39f1075, each at (4, 98) 224 x 20 in its 232 x
/// 129 quadrant), the style the game shows a player's team and character in: SELECT SQUAD's spinner
/// style h_f6c52bd1 at 12 points, 30 110 150, the selected value 167 217 255 between the arrows
/// h_158f87c1. At 14 points the three columns' longest words with their arrows don't fit the panel's
/// width (`BOTS_COLUMNS`).
const STYLE_BOT_VALUE: u32 = 0xE6EA_FCD9;
/// The page's rows, Reloaded's own layout in DEATHMATCH RULES' panel ((66, 50) 518 x 366; the
/// record's items run from x 70 to 532: the rule line 70 + 462, the spinners 320 + 210; its picture's
/// inside from x 68 to 536.7 beside the rows): bot k's row
/// at y BOTS_TOP + BOTS_PITCH k, BOTS_ROW_HIGH high (the quadrant spinners' 20), seven rows ending at
/// y 296 above the help line; the heads a row higher at BOTS_HEAD_Y, under the line of the panel's
/// title band (y ~100 on screen; the rule line's box starts at 118).
const BOTS_TOP: f32 = 132.0;
const BOTS_PITCH: f32 = 24.0;
const BOTS_ROW_HIGH: f32 = 20.0;
const BOTS_HEAD_Y: f32 = 106.0;
/// The labels' box (x, width), Reloaded's own: "BOT 7" is 46 wide at 14 points (`fonts::BODY14`),
/// right-aligned to x 118, two left of the first column, so the labels start 4 in from the panel's
/// inner edge (x 68 on screen).
const BOTS_LABEL: (f32, f32) = (72.0, 46.0);
/// The three columns' boxes (x, width), Reloaded's own: character, team and difficulty side by side
/// from x 120 to 536, the right band of the panel's picture starting at x 536.7 beside the rows (a
/// still of the page). Each is its longest word at 12 points (`fonts::BODY12`: Edward Kingman 110, No
/// Allegiance 90, STANDARD 72) and `ARROW_ROOM` at each side (158, 138, 120), so a selected value
/// never runs under its arrows (`the_bots_page_fits_its_words`).
const BOTS_COLUMNS: [(f32, f32); 3] = [(120.0, 110.0 + 2.0 * ARROW_ROOM), (278.0, 90.0 + 2.0 * ARROW_ROOM), (416.0, 72.0 + 2.0 * ARROW_ROOM)];
/// The room a selected spinner's arrow takes at its box's edge: h_158f87c1 is 32 x 32 with its ink 3 to
/// 23 in from the side the spinner's draw (0x10c490) puts at the edge (`campaign::spinner`), and one
/// more to keep the words off it.
const ARROW_ROOM: f32 = 24.0;
/// The help line's box: PROFILE OPTIONS' description box ((74, 308) 456 x 64, record h_edfe1721) in
/// the descriptions' style (`STYLE_ABOUT`, h_15405823: the body font at 12 points, 153 209 251 with a
/// black edge, from the top left), under the rows.
const BOTS_KEYS_AT: Vec2 = Vec2::new(74.0, 308.0);
const BOTS_KEYS_SIZE: Vec2 = Vec2::new(456.0, 64.0);
/// The page's columns: character, team and difficulty.
const BOTS_COLUMN_COUNT: usize = 3;

/// The BOTS page's state (#809), kept in the `Menu`: the seven bots' rows (`match_rules::Bot`: a
/// character, a team and a difficulty), of which the rules page's BOTS shows the first `Setup::bots`,
/// and the bot and column the keys are on. The rows are kept from match to match until changed or
/// Reloaded quits (the product owner's decision of 2026-12-20: play_menu.rs `open_menu` carries them
/// into the next front end's `Menu`), a map pick's BOTS count showing more or fewer of them; the bot and
/// column start again on BOT 1's character each time the rules page opens the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BotPage {
    /// the seven rows, those BOTS doesn't show kept as they were; each starts as `Bot::default()`:
    /// RANDOM, No Allegiance and no difficulty set, which the page shows as STANDARD and `Menu::rules`
    /// plays as STANDARD (`BotDifficulty::default`, #874)
    pub rows: [crate::match_rules::Bot; BOTS_MOST],
    /// the bot the keys are on (0 is BOT 1)
    pub row: usize,
    /// the column the keys are on: 0 the character, 1 the team, 2 the difficulty
    pub column: usize,
}

/// Whether A on `mode`'s rules page opens the BOTS page (#874): the keys on the BOTS row (only a local
/// deathmatch's page has one: not squad deathmatch's, nor a host's, `bots` off, `shown_rows`) with BOTS
/// at 1 or more.
fn opens_bots(setup: &Setup, mode: usize, bots: bool) -> bool {
    setup.row.min(shown_rows(mode, bots) - 1) == BOTS_ROW && setup.bots > 0
}

/// A click on the rules page's BOTS row (#874, the mouse's: the other rows have no targets): the row is
/// picked (the move sound, and its echo from `now`, the menu's clock, as a move of the keys'), and with
/// BOTS at 1 or more the click is A, which opens the BOTS page (`setup_input`).
pub fn click_bots_row(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, asked: &mut Asked, now: f32) {
    if menu.setup.row != BOTS_ROW {
        (menu.setup.row, menu.setup.since) = (BOTS_ROW, now);
        play(commands, sfx, SND_MOVE);
    }
    asked.select |= menu.setup.bots > 0;
}

/// How many characters the character spinner offers after RANDOM: play_bots.rs `bot_characters`'
/// list, game-options' twenty (`CampaignMenus::characters`, the data's `<character>` list) and
/// Reloaded's own fourteen (`DEATHMATCH`).
fn bot_choices(cm: Option<&CampaignMenus>) -> usize {
    cm.map_or(0, |cm| cm.characters.len()) + DEATHMATCH.len()
}

/// Left / Right (`d` -1 or 1) on a bot's `column`, round its list at the ends (Reloaded's own wrap, as
/// SELECT SQUAD's and the join page's spinners go round; the rules page's spinners hold at theirs): the
/// character through RANDOM and the `characters` of `bot_choices`, the team through Blue, Red, Green,
/// Yellow and No Allegiance, the difficulty through STANDARD, HARD and BRUTAL (an unset one is
/// STANDARD, `BotDifficulty::default`, #874).
fn step_bot(bot: &mut crate::match_rules::Bot, column: usize, d: isize, characters: usize) {
    use crate::match_rules::{BotDifficulty, Pick, TEAM_COLORS};
    let step = |at: usize, n: usize| (at as isize + d).rem_euclid(n.max(1) as isize) as usize;
    match column {
        0 => {
            let n = characters + 1;
            let at = match bot.pick {
                Pick::Place(i) => (i + 1).min(n - 1),
                _ => 0,
            };
            bot.pick = match step(at, n) {
                0 => Pick::Draw,
                i => Pick::Place(i - 1),
            };
        }
        1 => bot.color = step(bot.color.min(TEAM_COLORS.len() - 1), TEAM_COLORS.len()),
        _ => {
            let at = bot.difficulty.unwrap_or_default().place();
            bot.difficulty = Some(BotDifficulty::ALL[step(at, BotDifficulty::ALL.len())]);
        }
    }
}

/// The BOTS page takes the frame's presses (#809, the product owner's decisions of 2026-12-20): Up /
/// Down the bot (round at the ends with the move sound: `campaign::step_pick`), Q / E (LB / RB)
/// the column, round at the ends with the move sound (as OPTIONS' Q / E step its tabs,
/// play_settings_menu.rs `open_tab`), Left / Right the selected value (`step_bot`, the change sound),
/// A on to the join page with the select and open sounds (its first quadrant the device that pressed
/// A's, as the rules page's A opens it with no bots) and B back to the rules page with no sound of its own (as the
/// rules page's B to SELECT MISSION). Only the bots BOTS shows can be picked.
pub fn bots_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: Option<&CampaignMenus>) {
    if asked.back {
        menu.screen = Screen::Setup;
        return;
    }
    if asked.select {
        menu.teams.open_join(asked.device.unwrap_or(Device::Keys));
        menu.screen = Screen::Members;
        play(commands, sfx, SND_SELECT);
        play(commands, sfx, SND_OPEN);
        return;
    }
    let count = menu.setup.bots.min(BOTS_MOST);
    if count == 0 {
        return;
    }
    let p = &mut menu.bot_page;
    p.row = p.row.min(count - 1);
    if campaign::step_pick(commands, sfx, &mut p.row, count, asked) {
        return;
    }
    if asked.tab_prev || asked.tab_next {
        p.column = (p.column + if asked.tab_prev { BOTS_COLUMN_COUNT - 1 } else { 1 }) % BOTS_COLUMN_COUNT;
        play(commands, sfx, SND_MOVE);
    } else if asked.left || asked.right {
        step_bot(&mut p.rows[p.row], p.column, if asked.left { -1 } else { 1 }, bot_choices(cm));
        play(commands, sfx, SND_CHANGE);
    }
}

/// What the mouse is on, on the BOTS page (#874, `bots_point`): a bot's value (its row, its column, and
/// whether on the left arrow's room, a step back, or on the rest of its box, a step on), or a legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotsTarget {
    Value { row: usize, column: usize, back: bool },
    Select,
    Back,
}

/// Whether a pointer on `target` changes nothing: a value that is picked already, or a legend. A hover
/// then mustn't mark the menu changed, which makes the screen again (`input`).
pub fn bots_still(menu: &Menu, target: BotsTarget) -> bool {
    match target {
        BotsTarget::Value { row, column, .. } => (menu.bot_page.row, menu.bot_page.column) == (row, column),
        BotsTarget::Select | BotsTarget::Back => true,
    }
}

/// What the mouse does on the BOTS page (#874, Reloaded's own, as OPTIONS' rows and the join page do:
/// play_settings_menu.rs `mouse`, `click_press`): pointing at a value (play_menu.rs `input` passes a
/// hover only in a frame the cursor moved, so a still cursor doesn't fight the keys) picks its bot and
/// column, with the move sound; a click picks it and steps it, back from the left arrow's room, on from
/// the rest of its box (the value itself and the right arrow), with the change sound (`step_bot`); a
/// click on the A legend is A and on the B legend B (`asked`, which `bots_input` takes as the keys').
pub fn bots_point(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, cm: Option<&CampaignMenus>, target: BotsTarget, click: bool,
                  asked: &mut Asked) {
    match target {
        BotsTarget::Select => asked.select |= click,
        BotsTarget::Back => asked.back |= click,
        BotsTarget::Value { row, column, back } => {
            if row >= menu.setup.bots.min(BOTS_MOST) {
                return;
            }
            let p = &mut menu.bot_page;
            let elsewhere = (p.row, p.column) != (row, column);
            (p.row, p.column) = (row, column);
            if click {
                step_bot(&mut p.rows[row], column, if back { -1 } else { 1 }, bot_choices(cm));
                play(commands, sfx, SND_CHANGE);
            } else if elsewhere {
                play(commands, sfx, SND_MOVE);
            }
        }
    }
}

/// An invisible mouse target on the BOTS page (play_menu.rs `input` hands it to `bots_point`).
fn bots_target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: BotsTarget) {
    commands.spawn((Button, Item::Bots(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// The BOTS page's words for its values: the characters in play_bots.rs `bot_characters`' order (the
/// data's names for game-options' twenty, `DmCharacter::name` for Reloaded's fourteen), the join page's
/// team words (Select Team's spinner's entries, `team_entries`) and the difficulty words (SELECT
/// DIFFICULTY's: `BotDifficulty::word_id`), each with Reloaded's words where the data has none.
struct BotWords {
    characters: Vec<String>,
    teams: Vec<String>,
    levels: [String; 3],
}

impl BotWords {
    /// The words from the menus' data and the string table.
    fn of(cm: &CampaignMenus, strings: &HashMap<u32, String>) -> Self {
        use crate::match_rules::{BotDifficulty, TEAM_COLORS};
        let characters = cm.characters.iter().map(|c| strings.get(&c.name).cloned().unwrap_or_else(|| format!("h_{:08x}", c.archetype)))
            .chain(DEATHMATCH.iter().map(|d| d.name().to_string())).collect();
        let entries = cm.menus.menus.get(&M_TEAM_PAGE)
            .and_then(|m| m.items.iter().find(|i| matches!(i.kind, ItemKind::Other(SPINNER))))
            .map(|i| i.entries.clone()).unwrap_or_default();
        let listed: Vec<String> = team_entries(false, &entries, &cm.team_colors, &Teams::default(), &[], strings).into_iter().map(|e| e.word).collect();
        let teams = if listed.len() == TEAM_COLORS.len() { listed } else { TEAM_COLORS.iter().map(|w| w.to_string()).collect() };
        let levels = BotDifficulty::ALL.map(|d| word(strings, d.word_id(), d.label()));
        BotWords { characters, teams, levels }
    }

    /// `bot`'s value in `column` as its spinner shows it.
    fn value(&self, bot: &crate::match_rules::Bot, column: usize) -> String {
        use crate::match_rules::Pick;
        match column {
            0 => match bot.pick {
                Pick::Place(i) => self.characters.get(i).cloned().unwrap_or_else(|| OWN_RANDOM.to_string()),
                _ => OWN_RANDOM.to_string(),
            },
            1 => self.teams[bot.color.min(NO_ALLEGIANCE)].clone(),
            _ => self.levels[bot.difficulty.unwrap_or_default().place()].clone(),
        }
    }
}

/// One static text of the BOTS page in its box: style `style_id`'s font, alignment and edge, in its
/// selected colour when `selected`, else its normal one (a static text is enabled, so drawn in
/// `color-normal`, as the rule line is: `I_RULE_LINE`).
#[allow(clippy::too_many_arguments)]
fn bots_text(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, style_id: u32, at: Vec2, size: Vec2, words: &str, selected: bool) {
    let style = cm.menus.styles.get(&style_id).cloned().unwrap_or_default();
    let colour = if selected { style.selected.or(style.color) } else { style.color };
    let item = MenuItem { kind: ItemKind::Text(0), name: 0, style: style_id, at, size, anims: vec![], entries: vec![] };
    endmenu::text_item(commands, screen, Vec2::ZERO, &item, &style, words, colour.map(|c| vec![campaign::rgba(c)]), 0.0);
}

/// Draw the BOTS page (#809), Reloaded's own layout of the game's pieces (no game page has rows of three
/// spinners: the ticket's leads): DEATHMATCH RULES' panel and legends (A Select, B Back) from its record,
/// the title (`OWN_BOTS_TITLE`) in the record's title's place and style, the column heads, and a row
/// for each of the `count` bots BOTS shows: its label (the selected bot's lit) and its three values,
/// the selected one between its spinner's arrows (`campaign::spinner`); then the help line. Nothing
/// slides or fades in, and the title isn't typed. The mouse's targets (#874): each value's box, split
/// at the left arrow's room (`ARROW_ROOM`), and the legends' boxes (`bots_point`).
pub fn build_bots(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, page: &BotPage, count: usize) {
    let Some(base) = cm.menus.menus.get(&M_DM_RULES) else {
        eprintln!("menu: game-options has no menu h_{M_DM_RULES:08x}");
        return;
    };
    campaign::pictures(commands, screen, cm, base, base.at, &|_| None, None);
    if let Some(title) = base.items.iter().find(|i| matches!(i.kind, ItemKind::Text(_)) && i.style == campaign::STYLE_TYPED) {
        bots_text(commands, screen, cm, title.style, base.at + title.at, title.size, OWN_BOTS_TITLE, false);
    }
    for ((x, w), (id, fallback)) in BOTS_COLUMNS.into_iter().zip(S_BOTS_HEADS) {
        bots_text(commands, screen, cm, STYLE_BOT_HEAD, Vec2::new(x, BOTS_HEAD_Y), Vec2::new(w, BOTS_ROW_HIGH), &word(strings, id, fallback), false);
    }
    let words = BotWords::of(cm, strings);
    let count = count.min(BOTS_MOST);
    let row = page.row.min(count.saturating_sub(1));
    for (k, bot) in page.rows.iter().take(count).enumerate() {
        let y = BOTS_TOP + BOTS_PITCH * k as f32;
        let (x, w) = BOTS_LABEL;
        bots_text(commands, screen, cm, STYLE_BOT_LABEL, Vec2::new(x, y), Vec2::new(w, BOTS_ROW_HIGH), &format!("{OWN_BOT} {}", k + 1), k == row);
        for (column, (x, w)) in BOTS_COLUMNS.into_iter().enumerate() {
            let item = MenuItem { kind: ItemKind::Other(SPINNER), name: 0, style: STYLE_BOT_VALUE, at: Vec2::new(x, y), size: Vec2::new(w, BOTS_ROW_HIGH),
                                  anims: vec![], entries: vec![] };
            campaign::spinner(commands, screen, cm, Vec2::ZERO, &item, &words.value(bot, column), k == row && column == page.column);
        }
    }
    bots_text(commands, screen, cm, STYLE_ABOUT, BOTS_KEYS_AT, BOTS_KEYS_SIZE, OWN_BOTS_KEYS, false);
    legends(commands, screen, cm, strings, base);
    for row in 0..count {
        let y = BOTS_TOP + BOTS_PITCH * row as f32;
        for (column, (x, w)) in BOTS_COLUMNS.into_iter().enumerate() {
            bots_target(commands, screen, Vec2::new(x, y), Vec2::new(ARROW_ROOM, BOTS_ROW_HIGH), BotsTarget::Value { row, column, back: true });
            bots_target(commands, screen, Vec2::new(x + ARROW_ROOM, y), Vec2::new(w - ARROW_ROOM, BOTS_ROW_HIGH),
                        BotsTarget::Value { row, column, back: false });
        }
    }
    for item in &base.items {
        let target = match item.name {
            I_LEGEND_SELECT => BotsTarget::Select,
            I_LEGEND_BACK => BotsTarget::Back,
            _ => continue,
        };
        bots_target(commands, screen, base.at + item.at, item.size, target);
    }
}

// ---- SELECT SQUAD (#420; drawn from its record since #786) ----

/// SELECT SQUAD's record (game-options h_e13a3df2, line 1828 of the decoded game-options-en.xml: the
/// third page of the squad deathmatch's local sequence h_eb78e16e): the panel (h_e462c760), the typed
/// title SELECT SQUAD (h_e8fd0364), Team 1 and Team 2 (h_f79a74f8, h_ec932542: the buttons h_f2db6a28
/// and h_e9d23b92 at (70, 190) and (70, 270), 92 x 20, style h_f0430e46: the body font at 14 points,
/// right-aligned, 30 110 150 and selected 167 217 255 with a black edge, sliding and fading in with
/// the selected one's echo), each with its squad spinner as its buddy (h_141bc930 and h_0f12988a at
/// (170, 190) and (170, 270), 222 x 20, style h_f6c52bd1: the body font at 14 points, its arrows
/// h_158f87c1), VS (h_109ca2fd, item h_1b7acd56 at (160, 226), 322 x 30, style h_fbb04fb2: the heading
/// font at 24 points, centred), the teams' squads' pictures (h_e6e5e3ad at (398, 102) and h_fdecb217
/// at (398, 244), 128 x 128 at their own size, their textures the code's), a padlock over each
/// (h_0f75ee82 and h_e87d25e0, texture h_eb0422cc, 64 x 64) and the A Select / B Back legends. The
/// front-end controller fills the spinners with the game's squads (FUN_000f1e60, from the item init
/// 0xf49c0: every game-options `<squad>`'s name, the team's squad selected).
pub(super) const M_SELECT_SQUAD: u32 = 0xE13A_3DF2;
/// SELECT SQUAD's VS (item h_1b7acd56): a static text its controller leaves enabled (the item init
/// 0xf49c0 has no case for it), so in its style's normal colour, 30 110 150 (FUN_000ee640,
/// FUN_000ef3a0), as the rules pages' rule line.
pub(super) const I_VS: u32 = 0x1B7A_CD56;
/// The teams' squads' pictures (items h_e6e5e3ad and h_fdecb217), whose textures FUN_000f0270 sets as
/// a team's squad changes (FUN_000f4320, the spinners' change): the squad's `<squad image>` (through the
/// session's vtable +0x108, the record's +4).
pub(super) const I_SQUAD_PICTURES: [u32; 2] = [0xE6E5_E3AD, 0xFDEC_B217];
/// The teams' padlocks (items h_0f75ee82 and h_e87d25e0: texture h_eb0422cc, 64 x 64 at (430, 134) and
/// (430, 276), over the pictures), which FUN_000f0270 shows over a squad with a member whose character is
/// still locked (`usable`: FUN_000f2d50, each of the squad's four through the session's vtable +0x154; its
/// picture is then disabled). take14: the padlock at x 880-968, y 270-393 of the 1280 x 960 frame for team
/// 1 and y 555-678 for team 2 (the texture's drawn part, inside the items' boxes).
pub(super) const I_SQUAD_LOCKS: [u32; 2] = [0x0F75_EE82, 0xE87D_25E0];
/// SELECT SQUAD's A with either team's squad locked (FUN_000f4380): "Unlock all members to use squad."
/// (h_1a12957e), on the status line for 4 s (the menu system's +8 given no time: `STATUS_SECS`), with the
/// error sound (S.vt+0x22c, h_fd890279). take14: the line 0.11-0.13 s after the press, 4.0 s, for either
/// team (46.51 s: team 2's Shrike Raiders with team 1 on Brute Force).
const S_SQUAD_LOCKED: u32 = 0x1A12_957E;

/// A squad the front end's squad page offers, as the game data has it (#420, play_menu.rs
/// `gather`): its name, the names of its four members and each one's portrait (in the game's own
/// order, the order their types go in when a map starts: play_bots.rs `team_squad`) — game-options'
/// five squad deathmatch squads, then Reloaded's thirteen (`character_class::RELOADED_SQUADS`, #795)
/// — and its picture's texture (`GameSquad::image`; a Reloaded squad's `ReloadedSquad::picture`).
pub struct SquadData {
    pub name: String,
    pub members: Vec<String>,
    /// each member's portrait, a texture of `CampaignMenus::images` (play_campaign_menus.rs `gather`
    /// loads them): a game-options character's picture (h_1b561f3f), a Reloaded member's select picture
    /// (`SquadMember::picture`); None where the data has none
    pub portraits: Vec<Option<u32>>,
    pub picture: Option<super::Rgba>,
    /// each member's game deathmatch character (a game-options `archetype-name`), whose unlock the squad
    /// needs (#740, `usable`): a game squad's four h_fed0689a (`GameSquad::members`, the names FUN_000f2d50
    /// hands S.vt+0x154); a Reloaded squad's by `own_seat_characters`, None for Reloaded's own characters
    pub characters: Vec<Option<u32>>,
}

/// A squad as the page draws it (play_menu.rs `install`): `SquadData` with its picture an image,
/// at its size in the page's picture box.
pub struct SquadRow {
    pub name: String,
    pub members: Vec<String>,
    /// each member's portrait (`SquadData::portraits`)
    pub portraits: Vec<Option<u32>>,
    pub picture: Option<Handle<Image>>,
    pub picture_size: Vec2,
    /// each member's game deathmatch character (`SquadData::characters`)
    pub characters: Vec<Option<u32>>,
}

/// Whether a squad is open (FUN_000f2d50, the squad is usable): none of its members' game deathmatch
/// characters (`SquadRow::characters`) is locked (`locked`: S.vt+0x154 on each of the four, play_unlocks.rs
/// `CharacterCheat::locks`). The character cheat that opens every squad first (vt+0x160) is in `locked`:
/// with it no member is locked (play_unlocks.rs's notes, #740). Brute Force is always open (its four are
/// unlocked by the defaults).
pub(super) fn usable(squad: &SquadRow, locked: &dyn Fn(u32) -> bool) -> bool {
    !squad.characters.iter().flatten().any(|&a| locked(a))
}

/// The game deathmatch characters a Reloaded squad's four seats are (`SquadData::characters`): its lock
/// follows the game's rule (the product owner's decision of 2026-12-19: a Reloaded squad opens when all
/// four of its members are unlocked, Reloaded's own characters counting as unlocked until they have
/// canisters of their own, #848). A type of the game's squad libraries (a preset's `Who::Type`,
/// "mctavish@mp_common/sdm_ferg") is the game-options character with its select picture (`Who::Type`'s
/// `picture` is that character's `<character h_1b561f3f>`, `GameCharacter::picture`: the twenty
/// characters' pictures are twenty different textures), so the match doesn't hang on a language's
/// names; a class made from one is that type's twin (`own_types::game_dm_twin`: the V-Squad's Confed
/// Marine, #843); Reloaded's own classes and tuned types are None, as is a picture no game-options
/// character has (the cut roster's, `feral_meancast.tga`).
pub fn own_seat_characters(squad: &ReloadedSquad, characters: &[GameCharacter]) -> Vec<Option<u32>> {
    squad.seats().iter().map(|(who, _, _)| match who {
        Who::Class(c) => game_dm_twin(c),
        Who::Type { picture, .. } => characters.iter().find(|c| c.picture == *picture).map(|c| c.archetype),
        Who::Tuned(_) => None,
    }).collect()
}

/// The box a squad's portrait fits in on SELECT SQUAD: the record's picture items, 128 x 128 (the
/// game's `<squad image>` textures are 128 x 128, drawn at their own size; Reloaded's squads' pictures
/// are fitted into it, all 128 x 128 too: `character_class::GROUP_SIZE`).
pub const SQUAD_PICTURE: Vec2 = Vec2::new(128.0, 128.0);

/// The four squad characters, in play.rs's CHARACTERS order (Brutus, Flint, Hawk and Tex): the index
/// is the squad slot the player controls (`Rules::character`). The join page's deathmatch list is
/// the game-options characters in the game's order (`character_entries`: Tex, Flint, Brutus, Hawk
/// first, then the other sixteen, then Reloaded's own fourteen), the four slots' choices keeping
/// these slots, the other sixteen their game-options place and Reloaded's `CLASS_CHOICE_FIRST` on
/// (`deathmatch_character`, `Teams::member`); the fallback without the data names the four so.
pub const CHARACTERS: [&str; 4] = ["Brutus", "Flint", "Hawk", "Tex"];
/// The first deathmatch choice of Reloaded's own deathmatch characters: the 20 game-options
/// characters take the four squad slots' values 0..3 and the other sixteen their game-options place
/// 4..19, and own_types.rs `DEATHMATCH` follows in its order from this value (the classes but the
/// V-Squad's Confed Marine, #843: Edward Kingman 20, Subversive 21 ... Filthy Mutant 27, Sgt.
/// Gonzales 28, Corporal Stout 29, Private Cogburn 30, then the Feral Meancast 31, the Lesser Priest
/// 32 and the Seer Slave 33, #832).
/// `deathmatch_character` resolves a choice from here on to that character's own type key in
/// "reloaded/dm" (`DmCharacter::type_key`).
pub const CLASS_CHOICE_FIRST: usize = 20;

/// SELECT SQUAD's rows: Team 1 and Team 2 (its record's two buttons), the player's team first.
const TEAM_ROWS: usize = 2;

/// The squad pages' choices, kept in the `Menu` across screens: SELECT SQUAD's row the keys are on
/// and the squad each team plays as (a place in the menu's squad list, play_menu.rs
/// `Assets2::squads`); the player's team (squad deathmatch: 0 or 1; deathmatch: a team colour) and
/// the character they play as (a deathmatch choice: `Entry::value`, 3 Tex the default, 0..3 the
/// squad slots, 4..19 the game-options characters' places and 20..33 Reloaded's own from
/// `CLASS_CHOICE_FIRST`; a place in their squad in squad deathmatch), which the match starts with
/// (play_menu.rs `Menu::rules`); and
/// the join page's (#786, #787) four quadrants (`Seat`), the device the menus came
/// through (`lead`, whose quadrant's choices are the player's: they open on those kept and keep them as
/// they move, as #786's one quadrant did) and how many free quadrants are lit for the devices there
/// without one (`lit`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Teams {
    pub row: usize,
    pub squads: [usize; 2],
    pub team: usize,
    pub member: usize,
    /// when SELECT SQUAD's row was selected (the menu's clock, play_menu.rs `menu_clock`): its button's
    /// echo runs from then, or from when the page opened, whichever is later (as `Setup::since`)
    pub since: f32,
    /// the deathmatch team the player joins: a place in game-options' `<team-color>` list (0 Blue ..
    /// 4 No Allegiance; Reloaded's one-player match doesn't play by it yet)
    pub color: usize,
    /// the join page's quadrants, in the game's order (JOIN's quadrant menus 0x11 .. 0x14: top left, top
    /// right, bottom left, bottom right, `campaign::QUADRANTS`)
    pub seats: [Seat; 4],
    /// the device the menus came through, which the join page opens with in its first quadrant (FUN_000f44c0
    /// joins the menus' controller as JOIN opens); None before the page first opens
    pub lead: Option<Device>,
    /// how many of the free quadrants are lit (FUN_000f37d0: a free quadrant's items are enabled for a
    /// pad that is there): one for each device there without a quadrant (play_menu_devices.rs `present`),
    /// the first free ones in the quadrants' order
    pub lit: usize,
}

impl Default for Teams {
    /// The front end's start: team 1's squad Brute Force, team 2's the next; the player on team 1 (Blue
    /// in deathmatch) as Tex (squad slot 3); the join page's quadrants asleep until it opens. The
    /// squads are Reloaded's own (#420): the game's front-end controller (the static object at
    /// 0x401060) starts with no squad for either team (its initialiser 0x30b540 zeroes +4 and +8), so
    /// its first SELECT SQUAD is Brute Force vs Brute Force whatever is unlocked (`open_squads`).
    fn default() -> Self {
        Teams { row: 0, squads: [0, 1], team: 0, member: 3, since: 0.0, color: 0, seats: [Seat::ASLEEP; 4], lead: None, lit: 0 }
    }
}

impl Teams {
    /// The squad row `row`'s team plays as (its place held to the list's length).
    fn squad<'a>(&self, row: usize, squads: &'a [SquadRow]) -> Option<&'a SquadRow> {
        squads.get(self.squads[row % 2] % squads.len().max(1))
    }

    /// The team the player joins (0 or 1).
    fn mine(&self) -> usize {
        self.team % 2
    }

    /// A row's value as the screen says it: its squad's name (the game's own words).
    pub fn value(&self, row: usize, squads: &[SquadRow]) -> String {
        self.squad(row, squads).map_or_else(|| "NONE".into(), |s| s.name.clone())
    }

    /// The player's squad's members (empty with no squad list).
    pub fn members<'a>(&self, squads: &'a [SquadRow]) -> &'a [String] {
        self.members_of(self.mine(), squads)
    }

    /// Team `team`'s squad's members (empty with no squad list).
    fn members_of<'a>(&self, team: usize, squads: &'a [SquadRow]) -> &'a [String] {
        self.squad(team % 2, squads).map_or(&[], |s| s.members.as_slice())
    }

    /// The portrait of team `team`'s squad's member `k` (`SquadRow::portraits`), None where it has none.
    fn portrait(&self, team: usize, squads: &[SquadRow], k: usize) -> Option<u32> {
        self.squad(team % 2, squads).and_then(|s| s.portraits.get(k).copied().flatten())
    }

    /// The member the keys are on (`member`, held to the player's squad's members).
    pub fn picked(&self, squads: &[SquadRow]) -> usize {
        self.member % self.members(squads).len().max(1)
    }

    /// Left / Right on SELECT SQUAD's row: its squad the list's previous or next, round a list of `n`;
    /// whether it moved (a spinner of fewer than two entries takes the press silently, 0x10c479).
    fn step_squad(&mut self, left: bool, n: usize) -> bool {
        if n < 2 {
            return false;
        }
        let row = self.row % TEAM_ROWS;
        self.squads[row] = (self.squads[row] % n + if left { n - 1 } else { 1 }) % n;
        true
    }

    /// Whether team `team`'s squad is open (`usable`); with no squad list, open (FUN_000f2d50 gives 1 when
    /// the session has no record of the squad).
    fn squad_open(&self, team: usize, squads: &[SquadRow], locked: &dyn Fn(u32) -> bool) -> bool {
        self.squad(team % 2, squads).is_none_or(|s| usable(s, locked))
    }

    /// SELECT SQUAD opening (FUN_000f1e60, the item init 0xf49c0's fill of each team's spinner with the
    /// team's kept squad, the front-end controller's +4 and +8): the list filled, the first add
    /// selecting its first squad (FUN_0010c660), then the kept squad selected only if there is one and
    /// it is open (FUN_000f2d50, FUN_0010c890). So a team whose squad is locked opens on the list's
    /// first, Brute Force. Reloaded's start, Brute Force vs the Feral Hunting Pack (`Default`), opens
    /// as Brute Force vs Brute Force by the unlocks' defaults, as take14 does; with the Feral Hunting
    /// Pack open it stays (the game keeps no squad before the first change, so its first visit is
    /// Brute Force vs Brute Force either way: `Default`).
    pub fn open_squads(&mut self, squads: &[SquadRow], locked: &dyn Fn(u32) -> bool) {
        for k in 0..TEAM_ROWS {
            if !self.squad_open(k, squads, locked) {
                self.squads[k] = 0;
            }
        }
    }

    /// The picks held to the squad list (`BF_MENU_GO`, a list of one), and in squad deathmatch the
    /// member to the player's squad's members; a deathmatch keeps its character choice (a place in
    /// the character list, not a squad slot).
    fn resolve(&mut self, squads: &[SquadRow], squad: bool) {
        let n = squads.len().max(1);
        self.squads = [self.squads[0] % n, self.squads[1] % n];
        self.team %= 2;
        if squad {
            self.member = self.picked(squads);
        }
    }
}

/// Draw SELECT SQUAD as the game does (see the module notes and M_SELECT_SQUAD), from its record as the
/// rules pages are drawn from theirs: the panel, Team 1 and Team 2 (the selected one in its style's
/// selected colour with its echo, born at `echo_from`), the typed title, VS in its normal colour,
/// each team's spinner with its squad's name (the selected row's between the spinner's arrows), each
/// team's squad's picture at its own size in its box (every squad has one: Reloaded's own for twelve
/// of Reloaded's thirteen, #795), a squad with a member still locked (`usable`, by `locked`) greyed under
/// its team's padlock (FUN_000f0270, I_SQUAD_LOCKS) and the A Select / B Back legends; the first button's
/// slide sound when it has just `opened`. The game sets a team's picture and padlock as its squad
/// changes (FUN_000f4320), so an unlock while the page is up shows at the next change (take17, take21);
/// Reloaded's unlocks can't change on the front end, and it draws them as they are whenever the page is
/// laid out, which comes to the same.
#[allow(clippy::too_many_arguments)]
pub fn build_teams(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, teams: &Teams, sfx: &Sfx, echo_from: f32,
                   opened: bool, locked: &dyn Fn(u32) -> bool) {
    let strings = &assets.strings;
    let Some(menu) = cm.menus.menus.get(&M_SELECT_SQUAD) else {
        eprintln!("menu: game-options has no menu h_{:08x}", M_SELECT_SQUAD);
        return;
    };
    let mut t = *teams;
    t.resolve(&assets.squads, true);
    let row = t.row % TEAM_ROWS;
    // the panel (the squads' pictures have no texture of their own; the padlocks come over the pictures)
    let panel = GameMenu { items: menu.items.iter().filter(|i| !I_SQUAD_LOCKS.contains(&i.name)).cloned().collect(), ..menu.clone() };
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, &panel, menu.at, &none, None);
    for (k, name) in I_SQUAD_PICTURES.into_iter().enumerate() {
        let (Some(item), Some(squad)) = (menu.items.iter().find(|i| i.name == name), t.squad(k, &assets.squads)) else { continue };
        if let Some(image) = &squad.picture {
            let at = menu.at + item.at + ((item.size - squad.picture_size) * 0.5).max(Vec2::ZERO);
            // (FUN_000f0270: the picture enabled only for an open squad; it has no style, so a locked
            // one's is the items' default disabled colour, 100 100 100 200: take14's darkened picture)
            let tint = if usable(squad, locked) { Color::WHITE } else { super::host::DISABLED };
            campaign::picture(commands, screen, image, at, squad.picture_size, tint, false, true);
        }
    }
    // (FUN_000f0270: each team's padlock shown over its picture while its squad isn't open, FUN_000ef180;
    // both at once when both teams' are locked, take14)
    for (k, name) in I_SQUAD_LOCKS.into_iter().enumerate() {
        let (Some(item), Some(squad)) = (menu.items.iter().find(|i| i.name == name), t.squad(k, &assets.squads)) else { continue };
        if !usable(squad, locked) {
            let one = GameMenu { items: vec![item.clone()], ..default() };
            campaign::pictures(commands, screen, cm, &one, menu.at, &none, None);
        }
    }
    let hidden = campaign::buttons(commands, screen, cm, strings, menu, row, echo_from);
    // (VS: below, in its normal colour)
    let filled = |name: u32| -> Option<Option<String>> { (name == I_VS).then_some(None) };
    campaign::texts(commands, screen, cm, strings, menu, menu.at, &hidden, &filled);
    if let Some(item) = menu.items.iter().find(|i| i.name == I_VS) {
        if let ItemKind::Text(id) = item.kind {
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            let normal = style.color.map(|c| vec![campaign::rgba(c)]);
            endmenu::text_item(commands, screen, menu.at, item, &style, &campaign::string(strings, id), normal, 0.0);
        }
    }
    for (k, spinner) in spinners(menu).into_iter().enumerate() {
        if let Some(item) = spinner {
            campaign::spinner(commands, screen, cm, menu.at, item, &t.value(k, &assets.squads), k == row);
        }
    }
    legends(commands, screen, cm, strings, menu);
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first button's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// SELECT SQUAD takes the frame's presses: Up / Down the row (round at the ends, `campaign::step_pick`; `now`,
/// the menu's clock, starts its button's echo), Left / Right the row's squad, round the list (the game's
/// five, then Reloaded's thirteen: the squad spinners keep the wrap bit their constructor sets, FUN_000f1e60
/// filling them; a list of one takes the press silently, 0x10c479), the change sound; A on to the join
/// page (FUN_000f4380: both teams' squads open, `Teams::squad_open` by `locked`, checked at the press as
/// take17 shows; `Teams::open_join`; a host's WAITING FOR PEERS, #788: the game's h_ef2b9292 has it after
/// SELECT SQUAD), or with either team's squad locked "Unlock all members to use squad." on the status line
/// (`console`, `STATUS_SECS`) and the error sound, the page staying as it was; B back to the rules page.
#[allow(clippy::too_many_arguments)]
pub fn teams_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, now: f32, console: &mut Console,
                   locked: &dyn Fn(u32) -> bool) {
    let mut t = menu.teams;
    t.resolve(&assets.squads, true);
    t.row %= TEAM_ROWS;
    let row = t.row;
    if campaign::step_pick(commands, sfx, &mut t.row, TEAM_ROWS, asked) {
        if t.row != row {
            t.since = now;
        }
    } else if asked.left || asked.right {
        if t.step_squad(asked.left, assets.squads.len()) {
            play(commands, sfx, SND_CHANGE);
        }
    } else if asked.select {
        if assets.squads.is_empty() {
            play(commands, sfx, SND_ERROR);
        } else if !(0..TEAM_ROWS).all(|k| t.squad_open(k, &assets.squads, locked)) {
            // (FUN_000f4380: the line through the menu system's +8 with no time, then S.vt+0x22c's
            // h_fd890279, once)
            console.say(&campaign::string(&assets.strings, S_SQUAD_LOCKED), STATUS_SECS);
            play(commands, sfx, SND_ERROR);
        } else {
            play(commands, sfx, SND_SELECT);
            play(commands, sfx, SND_OPEN);
            if !super::host::peers_instead(menu, super::host::Mode::SquadDeathmatch) {
                // (its first quadrant the device that pressed A's, #787: a click's the keyboard's)
                t.open_join(asked.device.unwrap_or(Device::Keys));
                menu.screen = Screen::Members;
            }
        }
    } else if asked.back {
        menu.screen = Screen::Setup;
    }
    menu.teams = t;
}

// ---- the join page: JOIN DEATHMATCH, JOIN SQUAD DEATHMATCH (#786, #787) ----

/// The join page's quadrant menus that JOIN CAMPAIGN doesn't draw (play_campaign_menus.rs `gather`
/// loads their pictures' and styles' textures with the path's): Select Profile (h_eff8bf10) and Select
/// Team (h_fa2e32b7). The others are JOIN CAMPAIGN's own: "Press START to Join" (h_1ca7cb7b), Select
/// Character (h_ebad668d) and the ready line (h_e3cb03c9).
pub(super) const JOIN_MENUS: [u32; 2] = [M_PROFILE_PAGE, M_TEAM_PAGE];
/// The quadrant's Select Profile (game-options h_eff8bf10): the button "Select Profile" (h_e24a4c5a,
/// item `player-profile`), the profile spinner (h_017c025b) and the frame.
const M_PROFILE_PAGE: u32 = 0xEFF8_BF10;
/// The quadrant's Select Team (game-options h_fa2e32b7): the button "Select Team" (h_ff2c953c, item
/// h_fd878545, `player-team`), the team spinner (h_17e9b6bd, its text entries Blue, Red, Green, Yellow
/// and No Allegiance), the profile's name, the frame and the team's flag.
const M_TEAM_PAGE: u32 = 0xFA2E_32B7;
/// The JOIN record's title (item h_fa76cdc3 at (90, 50), 484 x 38, in the typed style h_189b1ae9), whose
/// words the front-end controller's item init (0xf49c0) sets by the session's mode (0xf2450).
const I_JOIN_TITLE: u32 = 0xFA76_CDC3;
/// The titles 0xf2450 gives it: JOIN DEATHMATCH (h_189babe2) in a deathmatch (the mode 0x120785ef),
/// JOIN SQUAD DEATHMATCH (h_ee68f808) in a squad deathmatch (0xefb18d28); the record's own JOIN
/// CAMPAIGN (h_16884c7c) otherwise.
const S_JOIN_DM: u32 = 0x189B_ABE2;
const S_JOIN_SQUAD: u32 = 0xEE68_F808;
/// The team's flag of the quadrant's Select Team, Select Character and ready pages (item h_f8ab6c95 at
/// (52, -10), 128 x 128, its texture the code's: FUN_000f00a0), stretched to its size (its alignment
/// h_fd2e2796), under the character's picture.
const I_FLAG: u32 = 0xF8AB_6C95;
/// The lines FUN_000f2700 chooses from for the ready page's button (h_0e2d9ad9): "Controller %d
/// ready!\nPress START to begin!" (h_f6d05a7b, the record's own), "Controller %d is ready!\nPress START
/// to begin!" (h_138445b2) and a network session's client's "Controller %d is ready!\nWaiting on
/// Host." (h_e74aac22, `ready_line`).
const S_READY_ALL: u32 = 0xF6D0_5A7B;
const S_READY_ONE: u32 = 0x1384_45B2;
const S_READY_WAITING: u32 = 0xE74A_AC22;
/// The squad deathmatch team spinner's numbers, after each squad's name when both teams have the same
/// squad (FUN_000f4890, "%s%s" at 0x40cd58): " (1)" (h_fd31a31b) and " (2)" (h_e638f2a1).
const S_TEAM_NUMBER: [u32; 2] = [0xFD31_A31B, 0xE638_F2A1];
/// DEFAULT (h_0a6de845, the built-in profile's name): the profile the page shows where the profiles
/// aren't there (a world without them).
const S_DEFAULT: u32 = 0x0A6D_E845;
/// The JOIN record's legends (game-options h_0130d4e8): A Select (item h_0499ce0b) and B Back
/// (h_0e8204a4), each a mouse target.
const I_LEGEND_SELECT: u32 = 0x0499_CE0B;
const I_LEGEND_BACK: u32 = 0x0E82_04A4;

/// The pages of the join page's first quadrant: the matches' menu sequence h_1bafae47 (game-options
/// line 5951: h_1ca7cb7b, h_eff8bf10, h_fa2e32b7, h_ebad668d, h_e3cb03c9), which the JOIN menu's opening
/// (FUN_000f44c0) gives each of its four quadrants (JOIN CAMPAIGN's h_e2586729 is the same without
/// the team). The quadrant opens on Select Profile: the controller that came through the menus is
/// joined as JOIN opens (FUN_000f44c0 through FUN_00102120), so its "Press START to Join" passes at
/// once (0xf46a0), and Select Profile passes only for a profile chosen already (FUN_000f0700), which
/// nothing before it in a match chooses.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum JoinPage {
    /// "Press START to Join" (h_1ca7cb7b): the controller isn't joined (B on Select Profile drops it:
    /// FUN_000f3830 through FUN_001021a0)
    Free,
    /// Select Profile (h_eff8bf10)
    #[default]
    Profile,
    /// Select Team (h_fa2e32b7)
    Team,
    /// Select Character (h_ebad668d)
    Character,
    /// the ready line (h_e3cb03c9)
    Ready,
}

impl JoinPage {
    /// Its quadrant menu.
    fn menu(self) -> u32 {
        match self {
            JoinPage::Free => campaign::M_FREE,
            JoinPage::Profile => M_PROFILE_PAGE,
            JoinPage::Team => M_TEAM_PAGE,
            JoinPage::Character => campaign::M_CHARACTER,
            JoinPage::Ready => campaign::M_READY,
        }
    }

    /// The page A goes on to: the sequence's next (the ready line's A begins instead).
    fn next(self) -> JoinPage {
        match self {
            JoinPage::Free => JoinPage::Profile,
            JoinPage::Profile => JoinPage::Team,
            JoinPage::Team => JoinPage::Character,
            JoinPage::Character | JoinPage::Ready => JoinPage::Ready,
        }
    }

    /// The page B goes back to: the sequence's one before (the front-end controller's B, 0xf5d60, by the
    /// page: the ready line clears the ready and character bits of the player's slot, FUN_000efdf0 and
    /// FUN_000f3ba0; Select Character the character and team bits, FUN_000f3b20; Select Team the team and
    /// profile bits, FUN_000f3b60; Select Profile unjoins the controller, FUN_001021a0). None on "Press
    /// START to Join", whose B with no controller joined leaves the JOIN menu (FUN_000f3960).
    fn back(self) -> Option<JoinPage> {
        match self {
            JoinPage::Free => None,
            JoinPage::Profile => Some(JoinPage::Free),
            JoinPage::Team => Some(JoinPage::Profile),
            JoinPage::Character => Some(JoinPage::Team),
            JoinPage::Ready => Some(JoinPage::Character),
        }
    }
}

/// The lines the join page's checks put on the status line (the menu system's +8, 0xff280, given no
/// time: `STATUS_SECS`), each with the error sound (S.vt+0x22c, menu_error): Select Profile's A on a
/// made profile another quadrant holds, "Custom profile already selected." (h_e5aaad1d: FUN_000f2870
/// through FUN_000f27f0); Select Team's A on a squad deathmatch team of four already, "Can't join a full
/// team." (h_0eee8a51: FUN_000f2a30 through FUN_000f2960); Select Character's A on a squad member a
/// teammate has taken, "This character has been taken." (h_ed02be53: FUN_000f2e40 through S.vt+0x158,
/// FUN_0007fdb0, FUN_0007fa90).
const S_PROFILE_HELD: u32 = 0xE5AA_AD1D;
const S_TEAM_FULL: u32 = 0x0EEE_8A51;
const S_CHARACTER_TAKEN: u32 = 0xED02_BE53;
/// Select Character's A on a deathmatch character still locked (#740): "This character is locked."
/// (h_f04087f4, FUN_000f2e40's line for S.vt+0x158's reason 2), with the error sound. take13 and take15 of
/// todo/27-saving-progress/: the line 0.11-0.16 s after the press, 4.0 s (4.00-4.07 in all eight), at the
/// status line's place (text x 144-459, y 765-788 of the 1280 x 960 frame) in its pale blue.
const S_CHARACTER_LOCKED: u32 = 0xF040_87F4;
/// The ready line's START checks' lines (FUN_000f2c60, `start_check`): "Still waiting on players."
/// (h_e41e3614), "Need at least two players to start." (h_16f8a761), "All players may not be on the same
/// team!" (h_f0aa3e49) and "One of the squads is empty." (h_1f9546c0).
const S_WAITING: u32 = 0xE41E_3614;
const S_TWO_PLAYERS: u32 = 0x16F8_A761;
const S_ONE_TEAM: u32 = 0xF0AA_3E49;
const S_SQUAD_EMPTY: u32 = 0x1F95_46C0;
/// How long a check's line stays on the status line: 0xff280 hands 0xff2c0 no time, which takes the
/// menu system's settings+0x560, set by FUN_0019f960 from game-options' `<system-data>` h_e572609b
/// ("4", line 202). A line shown is cut to 1 s once another waits (FUN_000fdfa0, play_mission.rs
/// `Console`): a second A refused while the first's line is up shows its own line at once, for 4 s
/// (take15: A at 17.33 s with the line up since 14.97, off at 17.50 and on again at 17.53 for 4.00 s). The
/// character cheat's line is one too (play_campaign_menus.rs `profile_input`: take22, 4.00 s).
pub(super) const STATUS_SECS: f32 = 4.0;
/// A squad deathmatch team's most players: Select Team's A is refused when four other players have
/// joined the team (FUN_000f2960, S.vt+0x164 = 0x7cc00 counting the other slots with the team bit
/// 0x10 on that team). A console's four quadrants never reach it (three others at most): the game's
/// network sessions of eight do.
const TEAM_MOST: usize = 4;
/// No Allegiance's place in the `<team-color>` list (FUN_000efab0 gives the spinner's other words 0 to
/// 3, anything else 4): each player on it is a team of their own (FUN_000f23a0).
const NO_ALLEGIANCE: usize = 4;
/// Reloaded's own line for the box that two to four players ready get (#787: a match is one player's
/// until play on one PC with more lands, #597), in the game's message box (`build_players_box`).
const OWN_PLAYERS_BOX: &str = "Play with 2 to 4 players on one PC isn't available yet.";

/// A quadrant of the join page (#787): a device's, on its page with its choices, or asleep ("Press START
/// to Join": no device, the page `Free`). The game keeps a player slot for each controller joined (S.vt
/// +0x130, 0xa8 bytes: the joined bit, the profile +0xc, the character +0x10, the team +0x98 and a bit
/// for each page passed) and gives quadrant n pad n's (FUN_000efa30); Reloaded keeps the slot in the
/// quadrant the device woke. A page passed is the seat's page past it: the profile bit 0x02 on Select
/// Team and after, the team bit 0x10 on Select Character and after, the character bit 0x04 and the
/// ready bit 0x20 on the ready line (B clears them a page at a time: `JoinPage::back`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Seat {
    /// the device whose quadrant it is; None asleep
    pub device: Option<Device>,
    /// its page (`Free` asleep)
    pub page: JoinPage,
    /// the profile spinner's row while it moves (None: on the seat's own, `profile_row`)
    pub row: Option<usize>,
    /// the profile taken on Select Profile's A, a row of `profile_rows`, held while the quadrant is awake
    /// (the slot's +0xc, which B back to Select Profile leaves: FUN_000f3b60 clears the bit); None before
    /// it: a fresh slot's DEFAULT (0x7cd20), the profile in force for the menus' device (`Teams::lead`)
    pub profile: Option<usize>,
    /// the squad deathmatch team: 0 or 1
    pub team: usize,
    /// the character: a deathmatch choice (`Entry::value`: the four squad slots 0..3, the other
    /// sixteen their game-options place 4..19 and Reloaded's own fourteen 20..33 from
    /// `CLASS_CHOICE_FIRST`; `deathmatch_character`), a place in the team's squad in squad
    /// deathmatch; None for a fresh slot's none (+0x10 = 0), which Select Character opens on the first
    /// it can have (`open_character`)
    pub member: Option<usize>,
    /// the deathmatch team colour, a place in `<team-color>` (0 Blue .. 4 No Allegiance)
    pub color: usize,
}

impl Seat {
    /// A quadrant asleep: "Press START to Join", no device, no choices.
    pub const ASLEEP: Seat = Seat { device: None, page: JoinPage::Free, row: None, profile: None, team: 0, member: None, color: 0 };

    /// Whether a device has woken it.
    fn awake(&self) -> bool {
        self.device.is_some()
    }

    /// Its squad deathmatch team (0 or 1).
    fn mine(&self) -> usize {
        self.team % 2
    }

    /// The profile spinner's row: where it moved to, else the profile taken, else a fresh slot's DEFAULT
    /// (row 0) or, for the menus' device (`lead`), the profile in force (FUN_000f0700 selects the slot's
    /// profile as Select Profile opens; Reloaded's one player's is the profile in force: #786).
    fn profile_row(&self, lead: bool, in_force: usize) -> usize {
        self.row.or(self.profile).unwrap_or(if lead { in_force } else { 0 })
    }
}

/// One player of a match with two to four ready (#787): the quadrant, its device, its profile (a row of
/// `profile_rows` and its name), its team (deathmatch: the colour; squad deathmatch: 0 or 1) and its
/// character (see `Teams::member`). Kept in the `Menu` (`roster`) for the play on
/// one PC to come (#597, #607); printed as the box opens.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub quadrant: usize,
    pub device: Device,
    pub profile: usize,
    pub profile_name: String,
    pub team: usize,
    pub member: usize,
}

impl Teams {
    /// The join page as it opens from the page before it (SELECT SQUAD, or a deathmatch's rules page;
    /// BF_MENU_SCREEN's and BF_MENU_GO's jumps): every quadrant asleep but the first, which is woken by
    /// the device the menus came through (`lead`: FUN_000f44c0 joins the menus' controller as JOIN opens,
    /// so its "Press START to Join" passes at once, 0xf46a0) on Select Profile with the player's choices
    /// (`wake`). Select Profile passes only for a profile chosen already (FUN_000f0700), which nothing
    /// before it in a match chooses.
    pub fn open_join(&mut self, device: Device) {
        self.seats = [Seat::ASLEEP; 4];
        self.lead = Some(device);
        self.lit = 0;
        self.wake(0, device, false);
    }

    /// The join page as a match's results screen's Change Characters opens it (#217; todo/217-dm-results
    /// D6b Y: JOIN DEATHMATCH with the joined player on Select Character): the menus' device's quadrant as
    /// `open_join`'s, on Select Character with the player's choices.
    pub fn open_join_on_character(&mut self, device: Device) {
        self.open_join(device);
        self.seats[0].page = JoinPage::Character;
    }

    /// Quadrant `q` woken by `device` (FUN_000f3be0: "Press START to Join"'s A joins the controller,
    /// FUN_00102120, and goes on to Select Profile): the menus' device's with the player's choices kept
    /// (`team`, `member`, `color`; its profile spinner on the profile in force); another device's as the
    /// game joins a fresh slot (0x7cd20: DEFAULT's profile, no character, the team S.vt+0x264 gives,
    /// 0x7cc60: in a deathmatch the first of Blue, Red, Green and Yellow no other player has, else Blue;
    /// in a squad deathmatch team 2 when team 1 has more players, else team 1).
    fn wake(&mut self, q: usize, device: Device, squad: bool) {
        let seat = if self.lead == Some(device) {
            Seat { device: Some(device), page: JoinPage::Profile, team: self.team % 2, member: Some(self.member), color: self.color, ..Seat::ASLEEP }
        } else {
            let others: Vec<&Seat> = self.seats.iter().filter(|s| s.awake()).collect();
            let on = |team: usize| others.iter().filter(|s| s.mine() == team).count();
            let team = if squad && on(0) > on(1) { 1 } else { 0 };
            let color = if squad { 0 } else { (0..NO_ALLEGIANCE).find(|&c| !others.iter().any(|s| s.color == c)).unwrap_or(0) };
            Seat { device: Some(device), page: JoinPage::Profile, team, color, ..Seat::ASLEEP }
        };
        self.seats[q] = seat;
    }

    /// The menus' device's quadrant's choices kept as the player's (`team`, `member`, `color`): they open
    /// the next join page with them, and the match starts with them (play_menu.rs `Menu::rules`).
    fn keep_lead(&mut self, q: usize) {
        let s = self.seats[q];
        if s.awake() && s.device == self.lead {
            self.team = s.mine();
            self.member = s.member.unwrap_or(self.member);
            self.color = s.color;
        }
    }

    /// The quadrant of `device`, if it has woken one.
    fn seat_of(&self, device: Device) -> Option<usize> {
        self.seats.iter().position(|s| s.device == Some(device))
    }

    /// The quadrant of `device` and the quadrant's page, if it has woken one (#882: each page is a menu of
    /// the quadrant's, built with its repeat timer at zero, FUN_000ff7b0: play_menu_repeat.rs
    /// `Repeats::add_join` starts the device's again when this changes).
    pub(super) fn quadrant_page(&self, device: Device) -> Option<(usize, JoinPage)> {
        self.seat_of(device).map(|q| (q, self.seats[q].page))
    }
}

/// The join page's title (0xf2450, by the session's mode): JOIN SQUAD DEATHMATCH or JOIN DEATHMATCH.
fn join_title(squad: bool) -> u32 {
    if squad { S_JOIN_SQUAD } else { S_JOIN_DM }
}

/// The ready page's line (FUN_000f2700): with this console able to start (FUN_000efa70: a local match,
/// or a network session's host), "Controller %d ready!" when every controller joined is ready (the
/// count of the player slots with bit 0, FUN_000f22f0, against those with bit 0x20, FUN_000f22b0) and
/// the match isn't a versus match of one controller, else "Controller %d is ready!"; a network
/// session's client's "... Waiting on Host.". One controller in a deathmatch or a squad deathmatch
/// gives "is ready!" (the game's versus matches need two players; Reloaded's starts with one, against
/// bots: the product owner's D4). The number is the quadrant's (the game's slot +4, its controller,
/// plus one: quadrant n is pad n's).
fn ready_line(campaign: bool, joined: usize, ready: usize, can_start: bool) -> u32 {
    if !can_start {
        return S_READY_WAITING;
    }
    let one_versus = !campaign && joined == 1;
    if joined == ready && !one_versus { S_READY_ALL } else { S_READY_ONE }
}

/// The line every ready page of a match's join page shows now (`ready_line` over the quadrants awake and
/// those on their ready lines). The game works it out every frame: a menu's update (0x1006f0) calls its
/// controller's +0x34 each frame (0x100769), the front-end controller's 0xf6560 calls FUN_000f2610 for
/// the ready page (0xf65f6) and FUN_000f2610 calls FUN_000f2700 with no guard. So two players ready
/// both say "ready!", and a third device waking turns them back to "is ready!"; Reloaded's page is
/// made again on each change of its seats, which comes to the same.
fn ready_now(t: &Teams) -> u32 {
    let joined = t.seats.iter().filter(|s| s.awake()).count();
    let ready = t.seats.iter().filter(|s| s.awake() && s.page == JoinPage::Ready).count();
    ready_line(false, joined, ready, true)
}

/// An entry of the join page's team or character spinner: its words, its picture (a texture of
/// `CampaignMenus::images`: a deathmatch team's flag, a character's portrait), the choice it keeps
/// (`Seat::color` or `Seat::team`; a character's choice, `Seat::member`) and whether it is a deathmatch
/// character still locked (#740, `join_data`: S.vt+0x154; never a team, a squad deathmatch member or one
/// of Reloaded's own).
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    word: String,
    picture: Option<u32>,
    value: usize,
    locked: bool,
}

/// The team spinner's entries. Deathmatch: its text entries in the data (h_17e9b6bd's: Blue, Red, Green,
/// Yellow, No Allegiance), each with its `<team-color>`'s flag (FUN_000f00a0, the record through the
/// session's vtable +0x100), or the records' own names where the data has no entries. Squad
/// deathmatch: the two teams' squads (FUN_000f4890: each squad's name, with " (1)" and " (2)" after them
/// when both teams have the same squad), whose flags are their squads' pictures (`team_flag`).
fn team_entries(squad: bool, entries: &[u32], colors: &[GameTeamColor], teams: &Teams, squads: &[SquadRow],
                strings: &HashMap<u32, String>) -> Vec<Entry> {
    if squad {
        let n = squads.len().max(1);
        let same = teams.squads[0] % n == teams.squads[1] % n;
        return (0..2).map(|k| {
            let mut word = teams.value(k, squads);
            if same {
                word.push_str(&campaign::string(strings, S_TEAM_NUMBER[k]));
            }
            Entry { word, picture: None, value: k, locked: false }
        }).collect();
    }
    let names: Vec<u32> = if entries.is_empty() { colors.iter().map(|c| c.name).collect() } else { entries.to_vec() };
    names.iter().enumerate().map(|(k, &name)| Entry {
        word: campaign::string(strings, name),
        picture: colors.iter().find(|c| c.name == name).map(|c| c.flag).filter(|&f| f != 0),
        value: k,
        locked: false,
    }).collect()
}

/// The four squad slots' deathmatch type keys (`mp_<name>` in `CHARACTERS` order: Brutus, Flint,
/// Hawk, Tex), which the choice values 0..3 resolve to.
const SLOT_TYPES: [u32; 4] = [h("mp_brutus"), h("mp_flint"), h("mp_hawk"), h("mp_tex")];

/// The `CHARACTERS` slot of one of the squad's four types, by its deathmatch key (`SLOT_TYPES`);
/// None for any other type.
fn squad_slot_of(archetype: u32) -> Option<usize> {
    SLOT_TYPES.iter().position(|&k| k == archetype)
}

/// The character a deathmatch choice (`Teams::member`, `Seat::member`) plays as: its `archetype` in
/// game-options' `<character>` list (`Game::option_characters`), the type the match loads from
/// mp_common and plays (play.rs `load_match_squads`, `seat_deathmatch_type`), or from
/// `CLASS_CHOICE_FIRST` on the type key of one of Reloaded's own deathmatch characters in
/// "reloaded/dm" (`DmCharacter::type_key`: a class's own, a tuned one's; play.rs
/// `load_match_squads` loading its base and making Reloaded's types). The four squad slots 0..3 are
/// the `mp_<name>` archetype of `CHARACTERS[slot]`; a choice from 4 on below `CLASS_CHOICE_FIRST` is
/// that place in game-options' list; a choice from `CLASS_CHOICE_FIRST` on is that place in
/// own_types.rs `DEATHMATCH`. None when the data has no such character (a map without the
/// game-options character keeps the slot's campaign type; Reloaded's are static, whatever the list).
pub fn deathmatch_character(member: usize, characters: &[GameCharacter]) -> Option<u32> {
    if let Some(&want) = SLOT_TYPES.get(member) {
        characters.iter().find(|c| c.archetype == want).map(|c| c.archetype)
    } else if member < CLASS_CHOICE_FIRST {
        characters.get(member).map(|c| c.archetype)
    } else {
        DEATHMATCH.get(member - CLASS_CHOICE_FIRST).map(|d| d.type_key())
    }
}

/// The character spinner's entries (FUN_000f2130, by the session's mode). Deathmatch (FUN_000f1fb0:
/// every game-options `<character>`, in its order): all 20 of the data's characters (Tex, Flint,
/// Brutus, Hawk, then the other sixteen), each with its name, its portrait (h_1b561f3f) and the
/// choice its seat keeps (`Entry::value`): the four squad characters keep their `CHARACTERS` slot
/// (0..3: Brutus, Flint, Hawk, Tex) and every other character its place in game-options' list (4
/// on, the type the match plays: `deathmatch_character`); then Reloaded's own fourteen
/// (own_types.rs `DEATHMATCH`, its order: the classes but the V-Squad's Confed Marine, whose
/// deathmatch character is the game's Confed Marine above, #843, then the Feral Meancast, the Lesser
/// Priest and the Seer Slave, #832) from `CLASS_CHOICE_FIRST` on (20..33), each its name, its select
/// picture (the three tuned ones' the cut roster's `feral_meancast.tga`, `lesserpriest.tga` and
/// `slave.tga`) and its own type key (`DmCharacter::type_key`: play.rs
/// `load_match_squads`). Where the data has no game-options character, Reloaded's four in its own
/// order (the squad slots' `mp_*` types) and then the same fourteen. Squad deathmatch
/// (FUN_000f2010): team `team`'s squad's four in the squad's order, each its place in the squad,
/// with the portrait of the game-options character of its name, else its row's own
/// (`SquadRow::portraits`, `Teams::portrait`: a Reloaded squad's member's select picture, #795).
fn character_entries(squad: bool, characters: &[GameCharacter], teams: &Teams, team: usize, squads: &[SquadRow],
                     strings: &HashMap<u32, String>) -> Vec<Entry> {
    let name_of = |c: &GameCharacter| campaign::string(strings, c.name);
    if squad {
        return teams.members_of(team, squads).iter().enumerate().map(|(k, member)| Entry {
            word: member.clone(),
            picture: characters.iter().find(|c| !member.is_empty() && name_of(c) == *member).map(|c| c.picture).filter(|&p| p != 0)
                .or_else(|| teams.portrait(team, squads, k)),
            value: k,
            locked: false,
        }).collect();
    }
    let mut ours: Vec<Entry> = characters.iter().enumerate().filter_map(|(i, c)| {
        let slot = squad_slot_of(c.archetype);
        // (the four squad characters keep their slots, Tex's the default 3; the other sixteen keep
        // their game-options place, from `CHARACTERS.len()` on: the two choice sets don't collide)
        if slot.is_none() && i < CHARACTERS.len() {
            return None;
        }
        let word = Some(name_of(c)).filter(|w| !w.is_empty()).unwrap_or_else(|| match slot {
            Some(slot) => CHARACTERS[slot].to_string(),
            None => format!("h_{:08x}", c.archetype),
        });
        Some(Entry { word, picture: Some(c.picture).filter(|&p| p != 0), value: slot.unwrap_or(i), locked: false })
    }).collect();
    if ours.is_empty() {
        ours = CHARACTERS.iter().enumerate().map(|(k, n)| Entry { word: n.to_string(), picture: None, value: k, locked: false }).collect();
    }
    // (Reloaded's own fourteen after the game-options characters, or after Reloaded's four
    // without them: each its own name, its select picture and the choice from `CLASS_CHOICE_FIRST`
    // on that `deathmatch_character` resolves to its type's key)
    ours.extend(DEATHMATCH.iter().enumerate().map(|(k, d)| Entry {
        word: d.name().to_string(),
        picture: Some(d.picture()).filter(|&p| p != 0),
        value: CLASS_CHOICE_FIRST + k,
        locked: false,
    }));
    ours
}

/// The profile spinner's rows (FUN_00101a30 called with 0, 1, 0 at 0xf4ab1: no "New Profile", the
/// built-ins DEFAULT and INVERTED first, then the made profiles, none left out for a player holding it)
/// and the row of the profile in force, which the menus' device's quadrant opens on (Reloaded's one
/// player's: `Seat::profile_row`).
fn profile_rows(profiles: Option<&Profiles>, strings: &HashMap<u32, String>) -> (Vec<String>, usize) {
    match profiles {
        Some(p) => {
            let mut rows = p.rows(strings);
            rows.truncate(p.new_profile_row());
            (rows, p.current_row())
        }
        None => (vec![word(strings, S_DEFAULT, "DEFAULT")], 0),
    }
}

/// The join page's spinners as the data offers them now: the profile rows and the row in force
/// (`profile_rows`), the team entries (`team_entries`) and each team's character entries
/// (`character_entries`: a deathmatch's are the same for both).
struct JoinData {
    profiles: Vec<String>,
    in_force: usize,
    teams: Vec<Entry>,
    characters: [Vec<Entry>; 2],
}

impl JoinData {
    /// The character entries a quadrant's spinner offers: its team's.
    fn characters(&self, seat: &Seat) -> &[Entry] {
        &self.characters[seat.mine()]
    }
}

/// The join page's spinners (see JoinData) from the data: the team spinner's text entries in Select
/// Team's record and the `<team-color>` and `<character>` lists (`CampaignMenus`), the profiles, the
/// squads; in deathmatch each game character's lock (`locked`, by its type: `lock_characters`).
#[allow(clippy::too_many_arguments)]
fn join_data(cm: Option<&CampaignMenus>, profiles: Option<&Profiles>, teams: &Teams, squads: &[SquadRow], strings: &HashMap<u32, String>,
             squad: bool, locked: &dyn Fn(u32) -> bool) -> JoinData {
    let (rows, in_force) = profile_rows(profiles, strings);
    let entries = cm.and_then(|cm| cm.menus.menus.get(&M_TEAM_PAGE))
        .and_then(|m| m.items.iter().find(|i| matches!(i.kind, ItemKind::Other(SPINNER))))
        .map(|i| i.entries.clone()).unwrap_or_default();
    let colors = cm.map_or(&[][..], |cm| cm.team_colors.as_slice());
    let characters = cm.map_or(&[][..], |cm| cm.characters.as_slice());
    let mut lists = [0, 1].map(|team| character_entries(squad, characters, teams, team, squads, strings));
    if !squad {
        for list in &mut lists {
            lock_characters(list, characters, locked);
        }
    }
    JoinData {
        profiles: rows,
        in_force,
        teams: team_entries(squad, &entries, colors, teams, squads, strings),
        characters: lists,
    }
}

/// Deathmatch's locks on its character entries (#740: S.vt+0x158 in deathmatch asks S.vt+0x154, 0x7faf0,
/// `locked`): a game-options character's by its type (`deathmatch_character`: the four squad slots' mp_tex
/// and the rest, the other sixteen's own), so all but Tex, Flint, Brutus and Hawk until their canisters are
/// found. Reloaded's own fourteen (from `CLASS_CHOICE_FIRST` on) stay open until they have canisters of
/// their own (#848, the product owner's decision of 2026-12-19); so do the fallback's four without the data.
fn lock_characters(list: &mut [Entry], characters: &[GameCharacter], locked: &dyn Fn(u32) -> bool) {
    for e in list {
        e.locked = e.value < CLASS_CHOICE_FIRST && deathmatch_character(e.value, characters).is_some_and(locked);
    }
}

/// The spinner of a quadrant's page: how many entries it has and the one selected (the profile row,
/// `Seat::profile_row`; the team; the character's entry); None on the pages without one ("Press START
/// to Join", the ready line).
fn join_spinner(seat: &Seat, data: &JoinData, squad: bool, lead: bool) -> Option<(usize, usize)> {
    let held = |n: usize, k: usize| (n, k.min(n.saturating_sub(1)));
    match seat.page {
        JoinPage::Profile => Some(held(data.profiles.len(), seat.profile_row(lead, data.in_force))),
        JoinPage::Team => Some(held(data.teams.len(), if squad { seat.mine() } else { seat.color })),
        JoinPage::Character => {
            let list = data.characters(seat);
            Some((list.len(), list.iter().position(|e| Some(e.value) == seat.member).unwrap_or(0)))
        }
        JoinPage::Free | JoinPage::Ready => None,
    }
}

/// Entry `k` of the quadrant's spinner selected, and kept in its seat: a squad deathmatch team holds the
/// character to its squad's members.
fn join_select(seat: &mut Seat, data: &JoinData, squad: bool, k: usize) {
    match seat.page {
        JoinPage::Profile => seat.row = Some(k),
        JoinPage::Team if squad => {
            seat.team = data.teams.get(k).map_or(k, |e| e.value) % 2;
            let n = data.characters(seat).len().max(1);
            seat.member = seat.member.map(|m| m % n);
        }
        JoinPage::Team => seat.color = data.teams.get(k).map_or(k, |e| e.value),
        JoinPage::Character => {
            if let Some(e) = data.characters(seat).get(k) {
                seat.member = Some(e.value);
            }
        }
        JoinPage::Free | JoinPage::Ready => {}
    }
}

/// Whether another quadrant awake holds the made profile on row `row` (FUN_000f27f0: a built-in is
/// anyone's; a made one is refused when another joined slot on the console has it, +0xc, whichever page
/// it is on).
fn profile_held(t: &Teams, q: usize, row: usize) -> bool {
    row >= BUILT_IN_ROWS && t.seats.iter().enumerate().any(|(k, s)| k != q && s.awake() && s.profile == Some(row))
}

/// Whether team `team` of a squad deathmatch is full for quadrant `q` (FUN_000f2960: `TEAM_MOST` other
/// players have joined it, their team bit set: past Select Team).
fn team_full(t: &Teams, q: usize, team: usize) -> bool {
    let joined = |s: &Seat| matches!(s.page, JoinPage::Character | JoinPage::Ready);
    t.seats.iter().enumerate().filter(|(k, s)| *k != q && s.awake() && joined(s) && s.mine() == team).count() >= TEAM_MOST
}

/// Whether a squad deathmatch member is taken for quadrant `q` (S.vt+0x158 = FUN_0007fdb0 through
/// FUN_0007fa90: another joined slot on the same team has chosen it, its character bit set: on the
/// ready line). A deathmatch's characters are anyone's (its S.vt+0x158 asks only for the lock, `status`).
fn member_taken(t: &Teams, q: usize, squad: bool, member: usize) -> bool {
    let me = t.seats[q];
    squad && t.seats.iter().enumerate().any(|(k, s)| k != q && s.awake() && s.page == JoinPage::Ready && s.mine() == me.mine()
        && s.member == Some(member))
}

/// What S.vt+0x158 (FUN_0007fdb0, by the session's mode) says of a character for a quadrant, the status
/// Select Character draws and refuses by: free (0); taken by a teammate (1: squad deathmatch, FUN_0007fa90);
/// locked (2: deathmatch, S.vt+0x154 = 0x7faf0). The campaign's (FUN_0007fba0) is play_campaign_menus.rs's,
/// which refuses none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Free,
    Taken,
    Locked,
}

impl Status {
    /// The line FUN_000f2e40 puts on the status line for A refused, by the reason (1 "This character has been
    /// taken.", 2 "This character is locked."); None for a free character, which A takes.
    fn line(self) -> Option<u32> {
        match self {
            Status::Free => None,
            Status::Taken => Some(S_CHARACTER_TAKEN),
            Status::Locked => Some(S_CHARACTER_LOCKED),
        }
    }
}

/// S.vt+0x158 for quadrant `q`'s character choice `member` (`Status`): in squad deathmatch taken or free
/// (`member_taken`), in deathmatch locked or free (the entry's lock, `lock_characters`).
fn status(t: &Teams, q: usize, data: &JoinData, squad: bool, member: usize) -> Status {
    if squad {
        if member_taken(t, q, squad, member) { Status::Taken } else { Status::Free }
    } else if data.characters(&t.seats[q]).iter().any(|e| e.value == member && e.locked) {
        Status::Locked
    } else {
        Status::Free
    }
}

/// The character Select Character opens on (FUN_000f2130 as the page opens): the seat's own if the
/// spinner has it and S.vt+0x158 takes it (`status`: not taken, not locked), else the first entry it takes
/// (FUN_0010c7d0), else the seat's own as it was.
fn open_character(t: &Teams, q: usize, data: &JoinData, squad: bool) -> Option<usize> {
    let seat = t.seats[q];
    let list = data.characters(&seat);
    let free = |m: usize| status(t, q, data, squad, m) == Status::Free;
    seat.member.filter(|&m| list.iter().any(|e| e.value == m) && free(m))
        .or_else(|| list.iter().map(|e| e.value).find(|&m| free(m)))
        .or(seat.member)
}

/// The ready line's START checks (FUN_000f2c60, the ready button h_0e2d9ad9's press, 0xf5788): every
/// quadrant awake must be ready ("Still waiting on players.": the joined slots, FUN_000f22f0, against
/// the ready ones, FUN_000f22b0); a deathmatch needs two players ("Need at least two players to
/// start.") on two teams or more ("All players may not be on the same team!": FUN_000f23a0 counts the
/// ready players' teams, each No Allegiance player one of their own); a squad deathmatch needs both
/// teams ("One of the squads is empty."). Reloaded's own rule (the product owner's D4): one player ready
/// starts a deathmatch with bots and a squad deathmatch, against the other team's AI squad, as #786's
/// did. `bots` are the deathmatch's bots' teams (places in `TEAM_COLORS`: the BOTS page's, #809; none
/// with BOTS at NONE or on a host's page): one player with bots passes the team check only if the
/// player and the bots make two teams or more, as FUN_000f23a0 counts players (play_bots.rs
/// `teams_of`), so one player whose bots all wear the player's colour gets "All players may not be on
/// the same team!" here rather than a match with no bots (play_bots.rs `refused`). Two players or
/// more are checked as the game checks them, the bots aside. Ok with the players ready, or the
/// refusal's line.
fn start_check(t: &Teams, squad: bool, bots: &[usize]) -> Result<usize, u32> {
    let joined = t.seats.iter().filter(|s| s.awake()).count();
    let ready: Vec<&Seat> = t.seats.iter().filter(|s| s.awake() && s.page == JoinPage::Ready).collect();
    if joined != ready.len() {
        return Err(S_WAITING);
    }
    let mut teams: Vec<usize> = Vec::new();
    let mut alone = 0;
    for s in &ready {
        let team = if squad { s.mine() } else { s.color };
        if !squad && team == NO_ALLEGIANCE {
            alone += 1;
        } else if !teams.contains(&team) {
            teams.push(team);
        }
    }
    let sides = teams.len() + alone;
    match (squad, ready.len()) {
        (false, 1) if !bots.is_empty() => {
            if crate::play_bots::teams_of(std::iter::once(ready[0].color).chain(bots.iter().copied())) < 2 {
                Err(S_ONE_TEAM)
            } else {
                Ok(1)
            }
        }
        (false, n) if n < 2 => Err(S_TWO_PLAYERS),
        (false, _) if sides <= 1 => Err(S_ONE_TEAM),
        (true, 1) => Ok(1),
        (true, _) if sides <= 1 => Err(S_SQUAD_EMPTY),
        (_, n) => Ok(n),
    }
}

/// What a press did on the join page (`device_press`), for `join_input` to sound and act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JoinPress {
    /// nothing the page takes
    Nothing,
    /// a spinner moved (the change sound)
    Changed,
    /// A refused (the error sound), with the game's line for the status line where it has one (a
    /// character spinner with no entries has none)
    Refused(Option<u32>),
    /// a free quadrant woken by the device (FUN_000f3be0), on Select Profile (the select sound)
    Woke,
    /// a page's A taken (FUN_000f2870, FUN_000f2a30, FUN_000f2e40), on to the next page (the select sound)
    On,
    /// B: back a page (the page's bits cleared: `JoinPage::back`)
    Back,
    /// B on Select Profile: the quadrant asleep again, its device without one (FUN_000f3830 unjoins the
    /// controller, FUN_001021a0)
    Asleep,
    /// B from a device without a quadrant when no quadrant is awake: out of the join page (FUN_000f3960)
    Leave,
    /// the ready line's A (or START) with the START checks passed: this many players ready
    Begin(usize),
}

impl JoinPress {
    /// How BF_JOIN_LOG names it: as its Debug does, but a refusal's line by its id (`h_e41e3614`).
    fn describe(self) -> String {
        match self {
            JoinPress::Refused(Some(id)) => format!("Refused(h_{id:08x})"),
            JoinPress::Refused(None) => "Refused(no line)".to_string(),
            other => format!("{other:?}"),
        }
    }
}

/// A device's press on the join page (see the module notes): with a quadrant of its own, on it
/// (`seat_press`); without one, A (or START) wakes the first free quadrant (or `at`, a free quadrant the
/// mouse clicked) and B leaves the page when no quadrant is awake (FUN_000f3960: "Press START to Join"'s
/// B leaves JOIN only with no player joined; with one, it does nothing). The quadrant it pressed on comes
/// with it. `bots` are the deathmatch's bots' teams, for the START checks (`start_check`).
fn device_press(t: &mut Teams, device: Device, asked: &Asked, at: Option<usize>, data: &JoinData, squad: bool, bots: &[usize])
                -> (JoinPress, Option<usize>) {
    if let Some(q) = t.seat_of(device) {
        return (seat_press(t, q, asked, data, squad, bots), Some(q));
    }
    if asked.select {
        let free = at.filter(|&q| q < t.seats.len() && !t.seats[q].awake()).or_else(|| t.seats.iter().position(|s| !s.awake()));
        return match free {
            Some(q) => {
                t.wake(q, device, squad);
                (JoinPress::Woke, Some(q))
            }
            None => (JoinPress::Nothing, None),
        };
    }
    if asked.back && t.seats.iter().all(|s| !s.awake()) {
        return (JoinPress::Leave, None);
    }
    (JoinPress::Nothing, None)
}

/// A press on quadrant `q` by its device: Left / Right step the page's spinner, wrapping (the quadrant's
/// spinners keep the wrap bit their constructor sets: only the rules pages' are cleared, 0xf49c0), and
/// take the press silently with fewer than two entries (0x10c479); A (START is A here: play_menu.rs
/// `input`) goes on a page after its check (a made profile another quadrant holds, a full team, a member
/// a teammate has taken, a deathmatch character still locked: refused with the game's line), or on the
/// ready line runs the START checks
/// (`start_check`, with the bots' teams `bots`); B goes back a page, or to sleep from Select Profile. Up
/// and Down do nothing: each page has one button.
fn seat_press(t: &mut Teams, q: usize, asked: &Asked, data: &JoinData, squad: bool, bots: &[usize]) -> JoinPress {
    let lead = t.seats[q].device == t.lead;
    let press = if asked.left || asked.right {
        let seat = &mut t.seats[q];
        match join_spinner(seat, data, squad, lead) {
            Some((n, at)) if n >= 2 => {
                let next = if asked.left { (at + n - 1) % n } else { (at + 1) % n };
                join_select(seat, data, squad, next);
                JoinPress::Changed
            }
            _ => JoinPress::Nothing,
        }
    } else if asked.select {
        let seat = t.seats[q];
        match seat.page {
            JoinPage::Profile => {
                let row = seat.profile_row(lead, data.in_force).min(data.profiles.len().saturating_sub(1));
                if profile_held(t, q, row) {
                    JoinPress::Refused(Some(S_PROFILE_HELD))
                } else {
                    let s = &mut t.seats[q];
                    (s.profile, s.row, s.page) = (Some(row), None, s.page.next());
                    JoinPress::On
                }
            }
            JoinPage::Team if squad && team_full(t, q, seat.mine()) => JoinPress::Refused(Some(S_TEAM_FULL)),
            JoinPage::Team => {
                let member = open_character(t, q, data, squad);
                let s = &mut t.seats[q];
                (s.member, s.page) = (member, s.page.next());
                JoinPress::On
            }
            JoinPage::Character if data.characters(&seat).is_empty() => JoinPress::Refused(None),
            JoinPage::Character => {
                // (FUN_000f2e40: S.vt+0x158 for the spinner's entry, FUN_0010c850; a character taken or
                // locked refused with its line)
                let first = data.characters(&seat).first().map(|e| e.value);
                let member = seat.member.or(first);
                match member.and_then(|m| status(t, q, data, squad, m).line()) {
                    Some(line) => JoinPress::Refused(Some(line)),
                    None => {
                        let s = &mut t.seats[q];
                        s.member = member;
                        s.page = s.page.next();
                        JoinPress::On
                    }
                }
            }
            JoinPage::Ready => match start_check(t, squad, bots) {
                Ok(n) => JoinPress::Begin(n),
                Err(line) => JoinPress::Refused(Some(line)),
            },
            JoinPage::Free => JoinPress::Nothing,
        }
    } else if asked.back {
        match t.seats[q].page.back() {
            Some(JoinPage::Free) => {
                t.seats[q] = Seat::ASLEEP;
                JoinPress::Asleep
            }
            Some(page) => {
                let s = &mut t.seats[q];
                (s.page, s.row) = (page, None);
                JoinPress::Back
            }
            None => JoinPress::Nothing,
        }
    } else {
        JoinPress::Nothing
    };
    t.keep_lead(q);
    press
}

/// The team's flag a quadrant shows (FUN_000f00a0: the team spinner's entry on Select Team, the team
/// joined after it): a deathmatch team's `<team-color>` flag (h_13f4d0d5), a squad deathmatch team's
/// squad's picture (the `<squad>` image, through the session's vtable +0x108; Reloaded's own squads'
/// where they have one).
fn team_flag(cm: &CampaignMenus, assets: &Assets2, t: &Teams, seat: &Seat, data: &JoinData, squad: bool) -> Option<Handle<Image>> {
    if squad {
        return t.squad(seat.mine(), &assets.squads).and_then(|q| q.picture.clone());
    }
    let flag = data.teams.iter().find(|e| e.value == seat.color).and_then(|e| e.picture)?;
    cm.images.get(&flag).map(|(image, _)| image.clone())
}

/// A quadrant button's words in its box, each line centred across and the lines together centred down
/// on the box (as JOIN CAMPAIGN's: the ready line's two lines over its 26-unit box, take01 33.5 s), in
/// the style's font with its edge.
fn button_lines(commands: &mut Commands, screen: Entity, words: &str, corner: Vec2, size: Vec2, style: &MenuStyle, colour: Color) {
    let record = fonts::record_of(style);
    let lines: Vec<&str> = words.split('\n').collect();
    let pitch = record.height();
    let top = corner.y + ((size.y - lines.len() as f32 * pitch) * 0.5).floor();
    for (n, line) in lines.iter().enumerate() {
        campaign::line_in(commands, screen, line, Vec2::new(corner.x, top + n as f32 * pitch), Vec2::new(size.x, pitch), record, colour,
                          style.edge.map(campaign::rgba), (2, 0));
    }
}

/// The join page's four quadrants (232 x 129 at `campaign::QUADRANTS`, as JOIN CAMPAIGN's), each a seat's
/// (`Teams::seats`). An awake one on its page: the page's pictures (the frame, the team's flag under the
/// character's portrait, greyed for a character taken or locked, and on Select Character the padlock over
/// a locked one: #740, FUN_000f0480), its button (the page's words, the ready line `Seat::line` with the
/// quadrant's number), the profile's name and the spinner with its value between its arrows
/// (`campaign::spinner`). The texts come over the pictures, the padlock's too: take13 at 42.8 s and 45.0 s
/// show "Select Character" whole over it. A free one says "Press START to
/// Join": lit, in its styles' own colours, for a device there without a quadrant (`Teams::lit`, the first
/// free ones), else dim, its items in their styles' disabled colours (take01 31.5 s: FUN_000f37d0 enables a
/// free quadrant's items, FUN_000ffd60, only for a pad that is there; the lit one is a reading of the
/// code: no take shows it).
fn join_quadrants(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, t: &Teams, data: &JoinData, squad: bool) {
    let strings = &assets.strings;
    let line = ready_now(t);
    let mut free = 0;
    for (q, origin) in campaign::QUADRANTS.into_iter().enumerate() {
        let seat = &t.seats[q];
        let lead = seat.awake() && seat.device == t.lead;
        let active = seat.awake() || {
            free += 1;
            free <= t.lit
        };
        let page = if seat.awake() { seat.page } else { JoinPage::Free };
        let Some(menu) = cm.menus.menus.get(&page.menu()) else { continue };
        let profile = data.profiles.get(seat.profile_row(lead, data.in_force)).cloned().unwrap_or_else(|| word(strings, S_DEFAULT, "DEFAULT"));
        let place = join_spinner(seat, data, squad, lead).map(|(_, k)| k);
        // (the spinner's words on its page)
        let value = match page {
            JoinPage::Profile => place.and_then(|k| data.profiles.get(k)).cloned(),
            JoinPage::Team => place.and_then(|k| data.teams.get(k)).map(|e| e.word.clone()),
            JoinPage::Character => place.and_then(|k| data.characters(seat).get(k)).map(|e| e.word.clone()),
            JoinPage::Free | JoinPage::Ready => None,
        }.unwrap_or_default();
        // (the character's portrait: the spinner's on Select Character, the one taken on the ready line,
        // FUN_000f0480; the team's flag, FUN_000f00a0)
        let portrait = data.characters(seat).iter().find(|e| Some(e.value) == seat.member).and_then(|e| e.picture);
        let flag = team_flag(cm, assets, t, seat, data, squad);
        let ready = campaign::string(strings, line).replace("%d", &(q + 1).to_string());
        let fill = |n: u32| if n == campaign::I_PORTRAIT { portrait } else { None };
        // (a member a teammate has or a character still locked, its portrait disabled: FUN_000f0480, each
        // frame on Select Character through FUN_000f2560, enables the picture only for a character
        // S.vt+0x158 accepts, and shows the padlock for one it says is locked; the picture has no style,
        // so its disabled colour is the items' default, host::DISABLED: take16's Confed Marine, p90
        // luminance 207 open and 81 locked)
        let verdict = seat.member.filter(|_| page == JoinPage::Character).map_or(Status::Free, |m| status(t, q, data, squad, m));
        // the pictures first, in the record's order: the frame, the flag, the portrait and the padlock
        // (h_139b76d9: texture h_eb0422cc, 64 x 64 at (117, 32) of the quadrant, shown only for a
        // locked character: take13's x 390-478, y 295-418 of the 1280 x 960 frame for the first
        // quadrant, the texture's drawn part inside the item's box)
        for item in menu.items.iter().filter(|i| i.name != campaign::I_LOCK || verdict == Status::Locked) {
            let ItemKind::Picture { piece, .. } = &item.kind else { continue };
            if item.name == I_FLAG {
                if let (Some(image), Some(pc)) = (&flag, piece) {
                    campaign::picture(commands, screen, image, origin + item.at + pc.at, pc.size, campaign::rgba(pc.color), false, !pc.flipped);
                }
                continue;
            }
            let one = GameMenu { items: vec![item.clone()], ..default() };
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            let textured = piece.as_ref().is_some_and(|p| cm.images.contains_key(&p.texture));
            let tint = if !active && textured { style.disabled.map(campaign::rgba) } else { None };
            let tint = if verdict != Status::Free && item.name == campaign::I_PORTRAIT { Some(super::host::DISABLED) } else { tint };
            campaign::pictures(commands, screen, cm, &one, origin, &fill, tint);
        }
        for item in &menu.items {
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            match &item.kind {
                ItemKind::Button { text, .. } => {
                    let words = if page == JoinPage::Ready { ready.clone() } else { campaign::string(strings, *text) };
                    let colour = if active { style.selected.or(style.color) } else { style.disabled }.map_or(Color::WHITE, campaign::rgba);
                    button_lines(commands, screen, &words, origin + item.at, item.size, &style, colour);
                }
                ItemKind::Text(_) if item.name == campaign::I_PROFILE_NAME => {
                    // (in the style's normal colour, as JOIN CAMPAIGN's: take01 31.5 s)
                    let colour = style.color.map_or(Color::WHITE, campaign::rgba);
                    campaign::line_in(commands, screen, &profile, origin + item.at, item.size, fonts::record_of(&style), colour,
                                      style.edge.map(campaign::rgba), style.align);
                }
                ItemKind::Other(SPINNER) if active => campaign::spinner(commands, screen, cm, origin, item, &value, true),
                _ => {}
            }
        }
    }
}

/// Something of the join page to click (#787; play_menu.rs `Item::JoinSeat`): a quadrant (its place in
/// `Teams::seats`), a quadrant's spinner arrow (true the left), the A Select or B Back legend. Clicks
/// are the keyboard and mouse's (`click_press`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JoinTarget {
    Quadrant(usize),
    Arrow(usize, bool),
    Select,
    Back,
}

/// An invisible mouse target on the join page (play_menu.rs `input` hands its clicks to `join_input`).
fn join_target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: JoinTarget) {
    commands.spawn((Button, Item::JoinSeat(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// Draw the join page (see the module notes): JOIN CAMPAIGN's record (game-options h_0130d4e8) as the
/// matches use it: the panel, the title by the mode (0xf2450, typed as JOIN CAMPAIGN's), the four
/// quadrants (`join_quadrants`) and the A Select and B Back legends; the mouse's targets: each quadrant
/// (A, or a free one's waking), the spinners' arrows (Left / Right) and the legends. The record's items
/// have no animations but the typed title, so the page opens without the slide sound. Deathmatch's
/// characters are drawn with their locks as `locked` has them now (`lock_characters`: the game redraws
/// Select Character's every frame, FUN_000f2560, so an unlock shows at once, take16).
#[allow(clippy::too_many_arguments)]
pub fn build_join(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, teams: &Teams, squad: bool,
                  profiles: Option<&Profiles>, locked: &dyn Fn(u32) -> bool) {
    let strings = &assets.strings;
    let Some(menu) = cm.menus.menus.get(&campaign::M_JOIN) else {
        eprintln!("menu: game-options has no menu h_{:08x}", campaign::M_JOIN);
        return;
    };
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    let title = campaign::string(strings, join_title(squad));
    let filled = |name: u32| (name == I_JOIN_TITLE).then(|| Some(title.clone()));
    campaign::texts(commands, screen, cm, strings, menu, menu.at, &[], &filled);
    let mut t = *teams;
    t.resolve(&assets.squads, squad);
    let data = join_data(Some(cm), profiles, &t, &assets.squads, strings, squad, locked);
    join_quadrants(commands, screen, cm, assets, &t, &data, squad);
    for (q, corner) in campaign::QUADRANTS.into_iter().enumerate() {
        join_target(commands, screen, corner, campaign::QUADRANT_SIZE, JoinTarget::Quadrant(q));
    }
    // (the spinners' arrows step them: targets over the drawn arrows, on top of the quadrants')
    for (q, origin) in campaign::QUADRANTS.into_iter().enumerate() {
        let seat = &t.seats[q];
        if join_spinner(seat, &data, squad, seat.device == t.lead).is_none() {
            continue;
        }
        let page = cm.menus.menus.get(&seat.page.menu());
        if let Some(item) = page.and_then(|m| m.items.iter().find(|i| matches!(i.kind, ItemKind::Other(SPINNER)))) {
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            if let Some((_, own)) = cm.images.get(&style.textures[0]) {
                let corner = origin + item.at;
                let y = corner.y + (item.size.y - own.y) * 0.5;
                join_target(commands, screen, Vec2::new(corner.x, y), *own, JoinTarget::Arrow(q, true));
                join_target(commands, screen, Vec2::new(corner.x + item.size.x - own.x, y), *own, JoinTarget::Arrow(q, false));
            }
        }
    }
    legends(commands, screen, cm, strings, menu);
    for item in &menu.items {
        let legend = match item.name {
            I_LEGEND_SELECT => JoinTarget::Select,
            I_LEGEND_BACK => JoinTarget::Back,
            _ => continue,
        };
        join_target(commands, screen, menu.at + item.at, item.size, legend);
    }
}

/// A click on the join page as the keyboard and mouse's press (play_menu.rs `input`): on its own
/// quadrant A, on a free quadrant while it has none the waking of that one, on its own quadrant's spinner
/// arrows Left / Right, on the legends A or B; a click on another device's quadrant does nothing. The
/// press and the free quadrant clicked, if one.
fn click_press(t: &Teams, c: JoinTarget) -> Option<(Asked, Option<usize>)> {
    let own = t.seat_of(Device::Keys);
    let a = Asked { select: true, ..default() };
    match c {
        JoinTarget::Quadrant(q) if own == Some(q) => Some((a, None)),
        JoinTarget::Quadrant(q) if own.is_none() && t.seats.get(q).is_some_and(|s| !s.awake()) => Some((a, Some(q))),
        JoinTarget::Quadrant(_) => None,
        JoinTarget::Arrow(q, left) if own == Some(q) => Some((Asked { left, right: !left, ..default() }, None)),
        JoinTarget::Arrow(..) => None,
        JoinTarget::Select => Some((a, None)),
        JoinTarget::Back => Some((Asked { back: true, ..default() }, None)),
    }
}

/// The join page's devices each frame (play_menu.rs `join_refresh`): a quadrant whose pad has been
/// unplugged put to sleep (Reloaded's own: the game's quadrant is its pad's), and the free quadrants lit
/// for the devices there without one (`devices`: play_menu_devices.rs `present`; FUN_000f37d0). The page
/// as it changes, None when it doesn't (a change makes it again).
pub fn join_devices(teams: &Teams, devices: &[Device], pads: &[Entity]) -> Option<Teams> {
    let mut t = *teams;
    for s in &mut t.seats {
        if let Some(Device::Pad(e)) = s.device {
            if !pads.contains(&e) {
                *s = Seat::ASLEEP;
            }
        }
    }
    let free = t.seats.iter().filter(|s| !s.awake()).count();
    let without = devices.iter().filter(|&&d| t.seat_of(d).is_none()).count();
    t.lit = without.min(free);
    (t != *teams).then_some(t)
}

/// The roster of a match with two to four ready (`Player`), in the quadrants' order.
fn roster(t: &Teams, data: &JoinData, squad: bool) -> Vec<Player> {
    t.seats.iter().enumerate().filter_map(|(q, s)| {
        let device = s.device?;
        let profile = s.profile_row(s.device == t.lead, data.in_force);
        Some(Player {
            quadrant: q,
            device,
            profile,
            profile_name: data.profiles.get(profile).cloned().unwrap_or_default(),
            team: if squad { s.mine() } else { s.color },
            member: s.member.unwrap_or(0),
        })
    }).collect()
}

/// A roster's players as a log line: each quadrant's number, device, profile, team and character, in the
/// spinners' words.
fn roster_line(players: &[Player], data: &JoinData, squad: bool) -> String {
    players.iter().map(|p| {
        let team = data.teams.iter().find(|e| e.value == p.team).map_or_else(|| p.team.to_string(), |e| e.word.clone());
        let list = &data.characters[if squad { p.team % 2 } else { 0 }];
        let member = list.iter().find(|e| e.value == p.member).map_or_else(|| p.member.to_string(), |e| e.word.clone());
        format!("quadrant {} {} {} {} {}", p.quadrant + 1, p.device.describe(), p.profile_name, team, member)
    }).collect::<Vec<_>>().join("; ")
}

/// A line of the join page's trace (BF_JOIN_LOG=1): each device's press and what it did.
fn join_note(text: impl FnOnce() -> String) {
    if std::env::var("BF_JOIN_LOG").is_ok_and(|v| v != "0") {
        println!("join: {}", text());
    }
}

/// The join page takes the frame's presses a device at a time (`device_press`: `pressed`, each device's
/// asks, and the mouse's click, `click_press`) and acts on them: the change sound when a spinner moved,
/// the select sound for a page's A or a quadrant woken, the error sound for an A refused with the game's
/// line on the status line (`STATUS_SECS`), each refusal's queued as the game queues them (0xff2c0 adds a
/// line with no check for one the same; the line shown is cut to 1 s once another waits, FUN_000fdfa0:
/// play_mission.rs `Console`), deathmatch's characters locked as `locked` says (`lock_characters`), the
/// START checks counting the BOTS page's bots' teams (#809, `start_check`); out of the page to SELECT SQUAD
/// (squad deathmatch) or the rules page (a deathmatch, #874), with no sound of its own; the START checks passed, one player starts the map
/// picked on SELECT MISSION with their quadrant's choices and their profile put in force (as SELECT
/// PROFILE's A does, `ProfileParams::choose`: the game's FUN_00102210 installs the record with the
/// pressing slot's profile), and two to four open Reloaded's box (`MembersBox`), their roster kept in
/// the `Menu` and printed.
#[allow(clippy::too_many_arguments)]
pub fn join_input(commands: &mut Commands, menu: &mut Menu, (pressed, click): (&[(Device, Asked)], Option<JoinTarget>), sfx: &Sfx, assets: &Assets2,
                  cm: Option<&CampaignMenus>, (keep, settings): (&mut ProfileParams, &mut ResMut<Settings>), next: &mut NextState<AppState>,
                  squad: bool, locked: &dyn Fn(u32) -> bool) {
    let mut t = menu.teams;
    t.resolve(&assets.squads, squad);
    let data = join_data(cm, Some(&keep.profiles), &t, &assets.squads, &assets.strings, squad, locked);
    // (the bots' teams for the START checks: the BOTS page's rows the count shows, #809)
    let rules = menu.rules(cm.map_or(&[], |cm| cm.characters.as_slice()));
    let bots: Vec<usize> = rules.bot_list.iter().take(rules.bots).map(|b| b.color.min(NO_ALLEGIANCE)).collect();
    let mut presses: Vec<(Device, Asked, Option<usize>)> = pressed.iter().map(|(d, a)| (*d, a.clone(), None)).collect();
    if let Some((asked, at)) = click.and_then(|c| click_press(&t, c)) {
        presses.push((Device::Keys, asked, at));
    }
    for (device, asked, at) in presses {
        let (press, q) = device_press(&mut t, device, &asked, at, &data, squad, &bots);
        join_note(|| format!("{} {} on quadrant {}", device.describe(), press.describe(), q.map_or("none".into(), |q| (q + 1).to_string())));
        match press {
            JoinPress::Nothing | JoinPress::Back | JoinPress::Asleep => {}
            JoinPress::Changed => play(commands, sfx, SND_CHANGE),
            JoinPress::Woke | JoinPress::On => play(commands, sfx, SND_SELECT),
            JoinPress::Refused(line) => {
                play(commands, sfx, SND_ERROR);
                if let Some(id) = line {
                    keep.console.say(&campaign::string(&assets.strings, id), STATUS_SECS);
                }
            }
            JoinPress::Leave => {
                menu.screen = if squad { Screen::Teams } else { Screen::Setup };
                break;
            }
            JoinPress::Begin(1) => {
                let Some(seat) = q.map(|q| t.seats[q]) else { continue };
                let kind = menu.kind;
                let maps = assets.maps.get(&kind);
                let at = menu.pick.get(&kind).copied().unwrap_or(0) % maps.map_or(1, |m| m.len().max(1));
                match maps.and_then(|m| m.get(at)) {
                    Some(m) => {
                        let (file, solo) = (m.file.clone(), kind == LEVEL_DEATHMATCH);
                        // (the one player's choices are the match's, their profile the one in force)
                        (t.team, t.member, t.color) = (seat.mine(), seat.member.unwrap_or(t.member), seat.color);
                        keep.choose(seat.profile_row(seat.device == t.lead, data.in_force), settings);
                        play(commands, sfx, SND_SELECT);
                        play(commands, sfx, SND_OPEN);
                        menu.teams = t;
                        super::start_loading(commands, menu, next, &file, solo, false, cm);
                        return;
                    }
                    None => play(commands, sfx, SND_ERROR),
                }
            }
            JoinPress::Begin(n) => {
                let players = roster(&t, &data, squad);
                println!("join: {n} players ready, which Reloaded can't start yet (#597): {}", roster_line(&players, &data, squad));
                menu.roster = players;
                menu.screen = Screen::MembersBox;
                play(commands, sfx, SND_SELECT);
                break;
            }
        }
    }
    menu.teams = t;
}

/// The box two to four players ready get (#787): the game's message box h_0ec41ef2 alone over the
/// background, as the panels' box is (`build_box`): "Attention", Reloaded's line (`OWN_PLAYERS_BOX`), A
/// "Accept" alone.
pub fn build_players_box(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>) {
    let Some(menu) = cm.menus.menus.get(&super::options::M_MESSAGE_BOX) else {
        eprintln!("menu: game-options has no message box (h_{:08x})", super::options::M_MESSAGE_BOX);
        return;
    };
    campaign::message_box_words(commands, screen, cm, strings, menu, OWN_PLAYERS_BOX, false);
}

/// The box's presses: A back to the join page as it was (its quadrants on their pages: the roster
/// stays kept), with the select sound; B does nothing (the box has A alone, as the panels' has).
pub fn players_box_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx) {
    if asked.select {
        menu.screen = Screen::Members;
        play(commands, sfx, SND_SELECT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::character_class::{CLASSES, CONFED_MARINE};

    /// A deathmatch's bots' teams for the join page's START checks (`start_check`): one No Allegiance
    /// bot (BOTS' default row), or none (BOTS at NONE, a squad deathmatch).
    const ONE_BOT: &[usize] = &[NO_ALLEGIANCE];
    const NO_BOTS: &[usize] = &[];

    /// An item of a CAMPAIGN TYPE-like menu.
    fn item(name: u32, style: u32, kind: ItemKind, anims: &[u32]) -> MenuItem {
        MenuItem { kind, name, style, at: Vec2::new(name as f32, 1.0), size: Vec2::new(200.0, 20.0), anims: anims.to_vec(), entries: vec![] }
    }

    /// CAMPAIGN TYPE's shape (game-options h_f9728897): five buttons with a buddy each, the
    /// title, the two group headings, the five descriptions, the panel and the legends.
    fn campaign_type() -> GameMenu {
        let button = |name: u32, text: u32, buddy: u32| item(name, 0xEA5A_CF71, ItemKind::Button { text, buddies: vec![buddy] }, &[0xE202_7FA6]);
        let text = |name: u32, style: u32, id: u32| item(name, style, ItemKind::Text(id), &[]);
        GameMenu {
            name: campaign::M_TYPE, at: Vec2::ZERO, size: Vec2::new(640.0, 480.0),
            items: vec![
                button(0x02B3_42D3, 0x06E5_E6D8, 0xEA3D_AF3C), button(0x0024_5356, 0xF7E9_5A5E, 0xF4A5_6B36), button(0x1B74_4C5F, 0xE558_0964, 0x1632_AC3F),
                button(0xFE2C_7D14, 0xEF9D_D11D, 0x1412_FA83), button(0xED7A_7EC2, 0xFCCB_D2CB, 0x0744_F955),
                text(0x08E7_9DB2, campaign::STYLE_TYPED, 0xF6AD_E596), text(0x1CC9_F852, STYLE_HEADING, 0xEE9A_A66D), text(0x0E49_A355, STYLE_HEADING, 0xF30D_DF1D),
                text(0xEA3D_AF3C, STYLE_ABOUT, 0x186B_7D31), text(0xF4A5_6B36, STYLE_ABOUT, 0xF7C4_F81F), text(0x1632_AC3F, STYLE_ABOUT, 0x1A83_55C0),
                text(0x1412_FA83, STYLE_ABOUT, 0x1919_859B), text(0x0744_F955, STYLE_ABOUT, 0x0A4F_864D),
                item(0x0FBE_73AA, 0, ItemKind::Picture { set: 0xFF6B_96DA, piece: None }, &[]),
                item(0x0499_CE0B, 0xE35B_B628, ItemKind::Legend { button: 1, label: 2 }, &[]),
                item(0x0E82_04A4, 0xE35B_B628, ItemKind::Legend { button: 3, label: 4 }, &[]),
            ],
        }
    }

    /// The derived menu keeps CAMPAIGN TYPE's first three buttons, in their places (not moved up
    /// into the first heading's), as the two deathmatches and Platoon with their descriptions, and
    /// the title, the panel and the legends; the other two buttons, their descriptions and both
    /// heading bands (SINGLE XBOX CONSOLE and SYSTEM LINK) go.
    #[test]
    fn derives_from_campaign_type() {
        let base = campaign_type();
        let menu = derive(&base);
        let buttons: Vec<_> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
        assert_eq!(buttons.len(), 3);
        assert_eq!((buttons[0].name, buttons[1].name), (0x02B3_42D3, 0x0024_5356));
        assert_eq!((buttons[0].at, buttons[1].at), (base.items[0].at, base.items[1].at));
        let words: Vec<u32> = buttons.iter().map(|b| match &b.kind { ItemKind::Button { text, .. } => *text, _ => 0 }).collect();
        assert_eq!(words, [S_DEATHMATCH, S_SQUAD_DEATHMATCH, h("reloaded_platoon")]);
        let about = |name: u32| menu.items.iter().find(|i| i.name == name).map(|i| match i.kind { ItemKind::Text(id) => id, _ => 0 });
        assert_eq!(about(0xEA3D_AF3C), Some(S_DEATHMATCH_ABOUT));
        assert_eq!(about(0xF4A5_6B36), Some(S_SQUAD_DEATHMATCH_ABOUT));
        assert_eq!(about(0x1632_AC3F), Some(h("reloaded_platoon_about")));
        for gone in [0x1412_FA83, 0x0744_F955, 0x1CC9_F852, 0x0E49_A355, 0xFE2C_7D14, 0xED7A_7EC2] {
            assert!(menu.items.iter().all(|i| i.name != gone), "{gone:08x} stays");
        }
        assert!(menu.items.iter().all(|i| i.style != STYLE_HEADING));
        for kept in [0x08E7_9DB2, 0x0FBE_73AA, 0x0499_CE0B, 0x0E82_04A4] {
            assert!(menu.items.iter().any(|i| i.name == kept), "{kept:08x} goes");
        }
        // (the first button keeps its slide-in animation, the one with the sound)
        assert_eq!(buttons[0].anims, [0xE202_7FA6]);
    }

    /// The entries lead to the two deathmatch map lists, and a map list's entry is found by its
    /// kind (an unknown kind: the first).
    #[test]
    fn modes_lead_to_their_maps() {
        assert_eq!(MODES[0].kind, LEVEL_DEATHMATCH);
        assert_eq!(MODES[1].kind, LEVEL_SQUAD_DEATHMATCH);
        assert_eq!((mode_of(LEVEL_DEATHMATCH), mode_of(LEVEL_SQUAD_DEATHMATCH), mode_of(0)), (0, 1, 0));
    }

    /// The rules page's values are the game's (#785): SCORE LIMIT NO LIMIT then 5 to 50 in fives
    /// in deathmatch, to 15 in squad deathmatch (FUN_000efe40); TIME LIMIT 5:00 to 60:00 with no NO
    /// LIMIT (FUN_000eff50), each page's fill writing its first entry, NO LIMIT and 5:00; with one bot
    /// (BOTS_DEFAULT, the product owner's call) unless BOTS is set to NONE.
    #[test]
    fn setup_choices_are_the_game_values() {
        assert_eq!(scores(0), [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50]);
        assert_eq!(scores(1), [0, 5, 10, 15]);
        assert_eq!(TIMES.to_vec(), (5..=60).step_by(5).collect::<Vec<u32>>());
        let strings: HashMap<u32, String> = [(S_NO_LIMIT, "NO LIMIT".to_string())].into();
        let mut s = Setup::default();
        assert_eq!((s.value(0, 0, &strings), s.value(0, 1, &strings), s.value(0, 2, &strings)),
                   ("NO LIMIT".to_string(), "5:00".to_string(), "1".to_string()));
        let r = s.rules(0, true);
        assert_eq!((r.score_limit, r.time_limit, r.bots), (None, Some(300.0), 1));
        s.bots = 0;
        assert_eq!((s.value(0, 2, &strings), s.rules(0, true).bots), ("NONE".to_string(), 0), "NONE: no bots");
        s.score = 50;
        s.time = 60;
        s.bots = 2;
        let r = s.rules(0, true);
        assert_eq!((r.score_limit, r.time_limit, r.bots), (Some(50), Some(3600.0), 2));
        assert_eq!((s.value(0, 0, &strings), s.value(0, 1, &strings), s.value(0, 2, &strings)),
                   ("50".to_string(), "60:00".to_string(), "2".to_string()));
        // (a host's page has no BOTS row, #788: its match has none, whatever a local match left
        // the row at; the limits are the same)
        let r = s.rules(0, false);
        assert_eq!((r.score_limit, r.time_limit, r.bots), (Some(50), Some(3600.0), 0));
        // (squad deathmatch: 50 isn't one of its values, so its spinner shows its first and that
        // plays; it has no bots: its other team is the AI squad)
        let r = s.rules(1, true);
        assert_eq!((s.value(1, 0, &strings), r.score_limit, r.bots), ("NO LIMIT".to_string(), None, 0));
        s.score = 15;
        assert_eq!((s.value(1, 0, &strings), s.rules(1, true).score_limit), ("15".to_string(), Some(15)));
    }

    /// Left / Right change the row the keys are on and hold at the ends, saying whether anything
    /// moved (the change sound only then: the game's rules spinners don't wrap, 0xf49c0); BOTS is
    /// deathmatch's third row, from NONE to BOTS_MOST (seven bots, #852), starting at BOTS_DEFAULT
    /// (one, until a map is picked).
    #[test]
    fn the_rules_spinners_step_and_hold_at_their_ends() {
        let mut s = Setup::default();
        assert!(!s.step(0, -1), "NO LIMIT is the first: LEFT holds it, silently");
        assert!(s.step(0, 1));
        assert_eq!((s.score, s.time), (5, 0), "SCORE LIMIT: 5, the time left alone");
        s.row = 1;
        assert!(!s.step(0, -1), "5:00 is the first");
        assert!(s.step(0, 1));
        assert_eq!((s.score, s.time), (5, 10), "TIME LIMIT: 10:00, the score left alone");
        s.time = 60;
        assert!(!s.step(0, 1), "60:00 is the last: RIGHT holds it");
        s.row = 2;
        assert_eq!(s.bots, BOTS_DEFAULT);
        assert!(s.step(0, -1));
        assert_eq!(s.bots, 0, "LEFT from one: NONE");
        assert!(!s.step(0, -1), "NONE is the first");
        for _ in 0..BOTS_MOST {
            assert!(s.step(0, 1));
        }
        assert_eq!(s.bots, BOTS_MOST);
        assert!(!s.step(0, 1), "BOTS holds at its most");
        // (squad deathmatch has two rows: a row past them is TIME LIMIT's, BOTS left alone)
        let mut s = Setup { row: 2, score: 15, ..default() };
        assert!(s.step(1, 1));
        assert_eq!((s.time, s.bots), (10, BOTS_DEFAULT));
        s.row = 0;
        assert!(!s.step(1, 1), "15 is squad deathmatch's last score");
        assert_eq!((Setup::rows(0), Setup::rows(1)), (3, 2));
    }

    /// #883: a map pick sets BOTS to the map's own count until the player has changed it (a Left or
    /// Right that moved it; one held at an end, or one on SCORE LIMIT or TIME LIMIT, isn't a change);
    /// then a pick keeps the player's count, NONE included, held to BOTS_MOST.
    #[test]
    fn a_map_pick_keeps_a_changed_bots_count() {
        let mut s = Setup::default();
        for (most, bots) in [(4, 3), (8, 7), (6, 5)] {
            s.map_picked(most);
            assert_eq!((s.bots, s.bots_changed), (bots, false), "the map's own count, of {most}");
        }
        // (changing the limits, or a press held at the end, doesn't make the count the player's)
        assert!(s.step(0, 1));
        s.row = 1;
        assert!(s.step(0, 1));
        s.row = 2;
        s.bots = BOTS_MOST;
        assert!(!s.step(0, 1), "held at the end");
        s.map_picked(4);
        assert_eq!((s.bots, s.bots_changed, s.score, s.time), (3, false, 5, 10), "BOTS wasn't changed");
        assert!(s.step(0, -1));
        s.map_picked(8);
        assert_eq!((s.bots, s.bots_changed), (2, true), "the player's number");
        // (NONE is a number too)
        assert!(s.step(0, -1) && s.step(0, -1));
        s.map_picked(4);
        assert_eq!(s.bots, 0);
        // (the row can't pass BOTS_MOST; a pick holds a count to it all the same)
        s.bots = BOTS_MOST + 5;
        s.map_picked(4);
        assert_eq!(s.bots, BOTS_MOST, "no more than a map has room for");
    }

    /// The panel's words (D2): the bands LOCAL PLAY and NETWORK PLAY, "a network" for "System Link"
    /// in a description, the game's words otherwise.
    #[test]
    fn the_panel_says_reloaded_words_for_the_xbox_ones() {
        let strings: HashMap<u32, String> = [
            (S_BAND_LOCAL, "SINGLE XBOX CONSOLE".to_string()),
            (S_BAND_NETWORK, "SYSTEM LINK".to_string()),
            (0xE217_041E, "Setup a multiplayer Deathmatch game of 2 to 8 players over System Link.".to_string()),
            (0xEF4E_57F8, "A split-screen match with 2 to 4 players.".to_string()),
        ].into();
        assert_eq!(panel_word(&strings, S_BAND_LOCAL), "LOCAL PLAY");
        assert_eq!(panel_word(&strings, S_BAND_NETWORK), "NETWORK PLAY");
        assert_eq!(panel_word(&strings, 0xE217_041E), "Setup a multiplayer Deathmatch game of 2 to 8 players over a network.");
        assert_eq!(panel_word(&strings, 0xEF4E_57F8), "A split-screen match with 2 to 4 players.");
    }

    /// The submenu's descriptions in the panels' words (the product owner's call on #785): the
    /// game's main-menu texts (string-table-en.xml, their line breaks as the table has them) with
    /// "one PC" and "a network" for the Xbox words.
    #[test]
    fn the_submenu_says_reloaded_words_for_the_xbox_ones() {
        let dm = "Play head-to-head, up to 4 players \non one Xbox console, or up to 8 players \nover System Link.";
        let sdm = "Fight against friends, each commanding different squads.  Play up to 4 players on one Xbox console, or up to 8 players over System Link.";
        assert_eq!(reloaded_words(&super::super::paragraph(dm)),
                   "Play head-to-head, up to 4 players on one PC, or up to 8 players over a network.");
        assert_eq!(reloaded_words(&super::super::paragraph(sdm)),
                   "Fight against friends, each commanding different squads.  Play up to 4 players on one PC, or up to 8 players over a network.");
    }

    /// CAMPAIGN TYPE's descriptions and HOST SESSION's texts in Reloaded's words (#788, D2): "one PC",
    /// "PCs", "a network", "PC 1", "Your PC", the leave question's "the network game"; the panels' and the
    /// submenu's words as they were.
    #[test]
    fn the_host_and_campaign_texts_say_reloaded_words() {
        assert_eq!(reloaded_words("Start a new campaign or load a saved one.  Your campaign can host missions with up to 4 players on one Xbox."),
                   "Start a new campaign or load a saved one.  Your campaign can host missions with up to 4 players on one PC.");
        assert_eq!(reloaded_words("Setup a multiplayer campaign on 2 to 4 Xbox consoles over System Link."),
                   "Setup a multiplayer campaign on 2 to 4 PCs over a network.");
        assert_eq!(reloaded_words("Join a multiplayer campaign on 2 to 4 Xbox consoles over System Link."),
                   "Join a multiplayer campaign on 2 to 4 PCs over a network.");
        assert_eq!(reloaded_words("Xbox 1 (Host)\nYour Xbox Console"), "PC 1 (Host)\nYour PC");
        assert_eq!(reloaded_words("Xbox %d"), "PC %d");
        assert_eq!(reloaded_words("Leave System Link game?"), "Leave the network game?");
        assert_eq!(reloaded_words("Play up to 4 players on one Xbox console, or up to 8 players over System Link."),
                   "Play up to 4 players on one PC, or up to 8 players over a network.");
    }

    /// A host's DEATHMATCH RULES (#788) has the game's two rows, without Reloaded's BOTS; a local
    /// one has the three; SQUAD DEATHMATCH RULES has two either way.
    #[test]
    fn a_hosts_deathmatch_rules_have_no_bot_squads() {
        assert_eq!((shown_rows(0, true), shown_rows(0, false), shown_rows(1, true), shown_rows(1, false)), (3, 2, 2, 2));
    }

    /// DEATHMATCH RULES gains Reloaded's BOTS row (D4): TIME LIMIT's button and spinner a row
    /// lower, its description in its place, after their originals, so the button is the third and
    /// its spinner the third row's; squad deathmatch's page is the record as it is.
    #[test]
    fn deathmatch_rules_gain_the_bot_squads_row() {
        let at = |name: u32, x: f32, y: f32, kind: ItemKind| MenuItem { kind, name, style: 0, at: Vec2::new(x, y), size: Vec2::new(210.0, 30.0),
                                                                     anims: vec![campaign::ANIM_SLIDE[1]], entries: vec![] };
        let base = GameMenu {
            name: M_DM_RULES, at: Vec2::ZERO, size: Vec2::new(640.0, 480.0),
            items: vec![
                at(I_SCORE_BUTTON, 70.0, 160.0, ItemKind::Button { text: 0x115F_07ED, buddies: vec![0x0CDD_AC1D, 0xF56B_7A57] }),
                at(I_TIME_BUTTON, 70.0, 200.0, ItemKind::Button { text: 0x1258_7991, buddies: vec![I_TIME_SPINNER, I_TIME_ABOUT] }),
                at(0x0CDD_AC1D, 320.0, 160.0, ItemKind::Other(SPINNER)),
                at(I_TIME_SPINNER, 320.0, 200.0, ItemKind::Other(SPINNER)),
                at(I_RULE_LINE, 70.0, 118.0, ItemKind::Text(0xEDD5_70FA)),
                at(0xF56B_7A57, 74.0, 288.0, ItemKind::Text(0x13EB_63FB)),
                at(I_TIME_ABOUT, 74.0, 288.0, ItemKind::Text(0x117B_1846)),
            ],
        };
        let menu = with_bots(&base);
        let buttons: Vec<&MenuItem> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
        assert_eq!(buttons.len(), 3);
        assert_eq!((buttons[2].name, buttons[2].at), (I_BOTS_BUTTON, Vec2::new(70.0, 240.0)));
        assert!(matches!(&buttons[2].kind, ItemKind::Button { text, buddies }
                         if *text == S_OWN_BOTS && *buddies == vec![I_BOTS_SPINNER, I_BOTS_ABOUT, I_BOTS_HELP]));
        let rows: Vec<u32> = spinners(&menu).iter().map(|s| s.map_or(0, |s| s.name)).collect();
        assert_eq!(rows, [0x0CDD_AC1D, I_TIME_SPINNER, I_BOTS_SPINNER]);
        let spinner = menu.items.iter().find(|i| i.name == I_BOTS_SPINNER).map(|i| i.at);
        assert_eq!(spinner, Some(Vec2::new(320.0, 240.0)));
        let about = menu.items.iter().find(|i| i.name == I_BOTS_ABOUT);
        assert!(matches!(about.map(|i| (&i.kind, i.at)), Some((ItemKind::Text(id), at)) if *id == S_OWN_BOTS_ABOUT && at == Vec2::new(74.0, 288.0)));
        // (the help line under it, #874)
        let help = menu.items.iter().find(|i| i.name == I_BOTS_HELP);
        assert!(matches!(help.map(|i| (&i.kind, i.at)), Some((ItemKind::Text(id), at)) if *id == S_OWN_BOTS_HELP && at == Vec2::new(74.0, 334.0)));
        assert_eq!(setup_word(&HashMap::new(), S_OWN_BOTS), "BOTS:");
        assert_eq!(setup_word(&HashMap::new(), S_OWN_BOTS_HELP), OWN_BOTS_HELP);
    }

    /// The two squads pages' choices (#420): each team's squad from the menu's list, the team the
    /// player joins, and that team's squad's member — all held to what the data has.
    #[test]
    fn the_squad_pages_pick_the_two_teams() {
        let row = |name: &str, members: &[&str]| SquadRow {
            name: name.into(), members: members.iter().map(|m| m.to_string()).collect(),
            portraits: vec![], picture: None, picture_size: Vec2::ZERO, characters: vec![],
        };
        let squads = vec![
            row("Brute Force", &["Tex", "Flint", "Brutus", "Hawk"]),
            row("Feral Hunting Pack", &["A", "B", "C", "D"]),
            row("Ferguson Platoon", &["E", "F", "G", "H"]),
        ];
        let mut t = Teams::default();
        t.resolve(&squads, true);
        assert_eq!((t.value(0, &squads), t.value(1, &squads)), ("Brute Force".to_string(), "Feral Hunting Pack".to_string()));
        assert_eq!(t.members(&squads).len(), 4);
        assert_eq!(t.picked(&squads), 3, "Tex, the squad's last slot");
        // (the team the player joins picks whose squad they play in)
        t.squads = [2, 1];
        t.team = 1;
        assert_eq!((t.mine(), t.value(t.mine(), &squads)), (1, "Feral Hunting Pack".to_string()));
        assert_eq!(t.members(&squads)[0], "A");
        t.team = 0;
        assert_eq!((t.mine(), t.members(&squads)[3].as_str()), (0, "H"));
        t.member = 5;
        assert_eq!(t.picked(&squads), 1, "held to the squad's four");
        // (a list of one: both teams on it; an empty list: nothing to pick)
        t.squads = [1, 2];
        t.member = 3;
        t.resolve(&squads[..1], true);
        assert_eq!((t.squads, t.picked(&squads[..1])), ([0, 0], 3));
        t.squads = [1, 2];
        t.team = 5;
        t.resolve(&[], true);
        assert_eq!((t.mine(), t.value(0, &[]), t.members(&[]).len()), (1, "NONE".to_string(), 0));
    }

    /// A squad row of the menu's list, with no picture.
    fn squad_row(name: &str, members: &[&str]) -> SquadRow {
        SquadRow { name: name.into(), members: members.iter().map(|m| m.to_string()).collect(), portraits: vec![], picture: None, picture_size: Vec2::ZERO,
                   characters: vec![] }
    }

    /// The squad list's first two squads as the data has them (game-options' `<squad>` entries: Brute
    /// Force's members in its order, mp_tex mp_brutus mp_hawk mp_flint).
    fn two_squads() -> Vec<SquadRow> {
        vec![
            squad_row("Brute Force", &["Tex", "Brutus", "Hawk", "Flint"]),
            squad_row("Feral Hunting Pack", &["Feral Colonist", "Feral Hunter", "Feral Warrior", "Outcast Shaman"]),
        ]
    }

    /// Game-options' 20 deathmatch characters (lines 64-83: mp_tex, mp_flint, mp_brutus, mp_hawk, then
    /// the other sixteen in the file's order), with their names' and portraits' ids.
    fn game_characters() -> (Vec<GameCharacter>, HashMap<u32, String>) {
        let one = |archetype: u32, name: u32, picture: u32| GameCharacter { name, archetype, picture, ..default() };
        let characters = vec![
            one(h("mp_tex"), 0xECCB_7800, 0x0F35_D3D4),
            one(h("mp_flint"), 0xF904_AEA8, 0xF487_87CF),
            one(h("mp_brutus"), 0xFF49_E30F, 0xF319_E17D),
            one(h("mp_hawk"), 0xF422_32F9, 0x0006_5342),
            one(0x048B_8580, 0x0CE3_DAFE, 0x0A6B_0F31),
            one(0x055A_CB5F, 0x0311_49C8, 0x0109_73F3),
            one(0x1DC1_AA6D, 0x15A9_F513, 0x1EF5_BFA4),
            one(0x1E04_E3D4, 0xEA69_AEB1, 0x0A3F_B84C),
            one(0x086B_D9CC, 0xEBDE_EDA8, 0x17D9_93BD),
            one(0xF917_0E8A, 0xFB12_D801, 0xE49A_22DE),
            one(0xE3A3_13C1, 0xEBCB_4CBF, 0x0EDC_BC9A),
            one(0xE973_AF9E, 0x0BC4_BFCA, 0xEB50_1D6B),
            one(0xEC45_69C4, 0x0BB8_59A0, 0x0F7B_0488),
            one(0x1A55_2C2A, 0xFA8E_FFB1, 0x05FF_4302),
            one(0xF1DE_AD6F, 0x04E3_3C70, 0xFBC5_5B71),
            one(0x0C18_86C0, 0x1B05_308D, 0x1588_15E7),
            one(0x18CE_0512, 0x1ACB_D399, 0xE392_72CC),
            one(0x1AFB_57B7, 0x19BC_C17F, 0x1CD9_2A67),
            one(0x1FD6_ECFC, 0x1328_047B, 0xF16D_2763),
            one(0xE49F_DA49, 0xFB84_658A, 0x020F_7FFD),
        ];
        let names: [(u32, &str); 20] = [
            (0xECCB_7800, "Tex"), (0xF904_AEA8, "Flint"), (0xFF49_E30F, "Brutus"), (0xF422_32F9, "Hawk"),
            (0x0CE3_DAFE, "Confed Marine"), (0x0311_49C8, "Militia"), (0x15A9_F513, "Gunthar Ghent"),
            (0xEA69_AEB1, "McTavish"), (0xEBDE_EDA8, "Feral Colonist"), (0xFB12_D801, "Feral Shaman"),
            (0xEBCB_4CBF, "Feral Outcast"), (0x0BC4_BFCA, "Outcast Shaman"), (0x0BB8_59A0, "Seer Follower"),
            (0xFA8E_FFB1, "Seer Priest"), (0x04E3_3C70, "Shadoon"), (0x1B05_308D, "Fire Hound"),
            (0x1ACB_D399, "Shrike Hound"), (0x19BC_C17F, "Shrike Soldier"), (0x1328_047B, "Shrike Heavy"),
            (0xFB84_658A, "Hunter Lord"),
        ];
        let strings = names.into_iter().map(|(k, v)| (k, v.to_string())).collect();
        (characters, strings)
    }

    /// Game-options' `<team-color>` list (lines 99-118: each team's name and flag) and the team
    /// spinner's text entries (h_17e9b6bd's, the same five in the same order), with the names' words.
    fn game_teams() -> (Vec<GameTeamColor>, Vec<u32>, HashMap<u32, String>) {
        let teams = [(0x0685_B609, 0x1EF8_6276, "Blue"), (0xF506_71E3, 0x067F_E919, "Red"), (0x1B69_90E7, 0x0609_5769, "Green"),
                     (0x0368_8869, 0x1200_F886, "Yellow"), (0x1595_4C7A, 0x1E8E_DC06, "No Allegiance")];
        let colors = teams.iter().map(|&(name, flag, _)| GameTeamColor { name, flag, rgb: [0; 3] }).collect();
        let entries = teams.iter().map(|t| t.0).collect();
        let strings = teams.iter().map(|&(name, _, word)| (name, word.to_string())).collect();
        (colors, entries, strings)
    }

    /// The join page's title and ready line (0xf2450, FUN_000f2700): JOIN DEATHMATCH or JOIN SQUAD
    /// DEATHMATCH by the mode; "Controller %d ready!" only when every controller joined is ready and the
    /// match isn't a versus match of one controller (so one player in a deathmatch or a squad deathmatch
    /// is "is ready!", h_138445b2, as JOIN CAMPAIGN's one is "ready!", h_f6d05a7b); a network client's
    /// "Waiting on Host." line.
    #[test]
    fn the_join_page_says_the_games_title_and_ready_line() {
        assert_eq!((join_title(false), join_title(true)), (S_JOIN_DM, S_JOIN_SQUAD));
        assert_eq!(ready_line(false, 1, 1, true), S_READY_ONE, "one player in a match");
        assert_eq!(ready_line(true, 1, 1, true), S_READY_ALL, "one player in the campaign");
        assert_eq!(ready_line(false, 2, 2, true), S_READY_ALL, "two players, both ready");
        assert_eq!(ready_line(false, 2, 1, true), S_READY_ONE, "two players, one ready");
        assert_eq!(ready_line(true, 2, 1, true), S_READY_ONE);
        assert_eq!(ready_line(false, 1, 1, false), S_READY_WAITING, "a network session's client");
        assert_eq!((S_READY_ALL, S_READY_ONE, S_READY_WAITING), (0xF6D0_5A7B, 0x1384_45B2, 0xE74A_AC22));
    }

    /// The quadrant's pages run the matches' sequence h_1bafae47 forward on A and back on B (0xf5d60),
    /// each its game-options menu; B on "Press START to Join" has no page before it (it leaves).
    #[test]
    fn the_quadrant_runs_the_matches_sequence() {
        use JoinPage::*;
        let mut page = Free;
        let mut seen = vec![page];
        while page != Ready {
            page = page.next();
            seen.push(page);
        }
        assert_eq!(seen, [Free, Profile, Team, Character, Ready]);
        assert_eq!(Ready.next(), Ready);
        let back: Vec<Option<JoinPage>> = seen.iter().map(|p| p.back()).collect();
        assert_eq!(back, [None, Some(Free), Some(Profile), Some(Team), Some(Character)]);
        let menus: Vec<u32> = seen.iter().map(|p| p.menu()).collect();
        assert_eq!(menus, [0x1CA7_CB7B, 0xEFF8_BF10, 0xFA2E_32B7, 0xEBAD_668D, 0xE3CB_03C9]);
        // (the page opens with its first quadrant on Select Profile, the menus' device's: the controller
        // that came through the menus is joined; the other three asleep, whatever they were)
        let mut t = Teams::default();
        t.seats[2] = Seat { device: Some(Device::Hook(3)), page: Ready, ..Seat::ASLEEP };
        t.open_join(Device::Keys);
        let first = t.seats[0];
        assert_eq!((first.device, first.page, first.profile, first.row, t.lead), (Some(Device::Keys), Profile, None, None, Some(Device::Keys)));
        assert!(t.seats[1..].iter().all(|s| *s == Seat::ASLEEP));
        assert!(Teams::default().seats.iter().all(|s| *s == Seat::ASLEEP), "asleep until the page opens");
    }

    /// The team spinner: deathmatch's five teams in the entries' order, each with its `<team-color>`'s
    /// flag (the records' own names where the menu has no entries); squad deathmatch's two teams' squads,
    /// with " (1)" and " (2)" after them only when both teams have the same squad (FUN_000f4890).
    #[test]
    fn the_team_spinner_has_the_games_teams() {
        let (colors, entries, mut strings) = game_teams();
        let squads = two_squads();
        let t = Teams::default();
        let dm = team_entries(false, &entries, &colors, &t, &squads, &strings);
        let words: Vec<&str> = dm.iter().map(|e| e.word.as_str()).collect();
        assert_eq!(words, ["Blue", "Red", "Green", "Yellow", "No Allegiance"]);
        assert_eq!(dm.iter().map(|e| e.picture).collect::<Vec<_>>(),
                   [Some(0x1EF8_6276), Some(0x067F_E919), Some(0x0609_5769), Some(0x1200_F886), Some(0x1E8E_DC06)]);
        assert_eq!(dm.iter().map(|e| e.value).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
        assert_eq!(team_entries(false, &[], &colors, &t, &squads, &strings), dm, "no entries: the records' names");
        strings.extend([(S_TEAM_NUMBER[0], " (1)".to_string()), (S_TEAM_NUMBER[1], " (2)".to_string())]);
        let sdm = team_entries(true, &entries, &colors, &t, &squads, &strings);
        assert_eq!(sdm.iter().map(|e| (e.word.as_str(), e.picture, e.value)).collect::<Vec<_>>(),
                   [("Brute Force", None, 0), ("Feral Hunting Pack", None, 1)]);
        let same = Teams { squads: [1, 1], ..default() };
        let sdm = team_entries(true, &entries, &colors, &same, &squads, &strings);
        assert_eq!(sdm.iter().map(|e| e.word.as_str()).collect::<Vec<_>>(), ["Feral Hunting Pack (1)", "Feral Hunting Pack (2)"]);
    }

    /// The character spinner: deathmatch's all 20 game-options characters in the game's order (Tex,
    /// Flint, Brutus, Hawk, then the other sixteen from Confed Marine to Hunter Lord), then Reloaded's
    /// own fourteen (`DEATHMATCH`: the classes, Edward Kingman to Private Cogburn, but the V-Squad's
    /// Confed Marine, so one Confed Marine, the game's, #843; then the Feral Meancast, the Lesser
    /// Priest and the Seer Slave, #832), the four with their squad slots in `CHARACTERS`, the other
    /// sixteen their game-options places 4..19 and Reloaded's `CLASS_CHOICE_FIRST + k` 20..33, each
    /// with its name, portrait and type (`deathmatch_character`:
    /// the Feral Meancast's `mp_feral_meancast` with the cut roster's feral_meancast.tga, the two
    /// Seers' `mp_lesser_priest` and `mp_seer_slave` with lesserpriest.tga and slave.tga); Reloaded's
    /// four in its own order without the data; squad
    /// deathmatch's the joined team's squad's four in the squad's order,
    /// each its place, with the portrait of the game-options character of its name, else its squad
    /// row's own (#795), the list's team's own whichever team the player has joined.
    #[test]
    fn the_character_spinner_has_the_games_characters() {
        let (characters, strings) = game_characters();
        let squads = two_squads();
        let t = Teams::default();
        let dm = character_entries(false, &characters, &t, 0, &squads, &strings);
        let words: Vec<&str> = dm.iter().map(|e| e.word.as_str()).collect();
        let game_words = ["Tex", "Flint", "Brutus", "Hawk", "Confed Marine", "Militia", "Gunthar Ghent", "McTavish",
                          "Feral Colonist", "Feral Shaman", "Feral Outcast", "Outcast Shaman", "Seer Follower", "Seer Priest",
                          "Shadoon", "Fire Hound", "Shrike Hound", "Shrike Soldier", "Shrike Heavy", "Hunter Lord"];
        let class_words = ["Edward Kingman", "Subversive", "Red Hand", "Terrorist", "Supermutant", "Molotov Mutant", "Ugly Mutant",
                           "Filthy Mutant", "Sgt. Gonzales", "Corporal Stout", "Private Cogburn", "Feral Meancast", "Lesser Priest",
                           "Seer Slave"];
        assert_eq!(&words[..20], game_words);
        assert_eq!(&words[20..], class_words);
        assert_eq!(dm.len(), CLASS_CHOICE_FIRST + DEATHMATCH.len());
        assert_eq!(dm.len(), 34);
        assert_eq!(words.iter().filter(|w| **w == "Confed Marine").count(), 1, "one Confed Marine, the game's (#843)");
        let mut values: Vec<usize> = vec![3, 1, 0, 2];
        values.extend(4..20);
        values.extend(CLASS_CHOICE_FIRST..CLASS_CHOICE_FIRST + DEATHMATCH.len());
        assert_eq!(dm.iter().map(|e| e.value).collect::<Vec<_>>(), values);
        assert_eq!(dm.iter().take(4).map(|e| CHARACTERS[e.value]).collect::<Vec<_>>(), ["Tex", "Flint", "Brutus", "Hawk"]);
        assert_eq!(dm[0].picture, Some(0x0F35_D3D4));
        assert_eq!(dm[4].picture, Some(0x0A6B_0F31));
        let listed: Vec<_> = CLASSES.iter().filter(|c| c.key != CONFED_MARINE.key).collect();
        assert_eq!(dm[20..31].iter().map(|e| e.picture).collect::<Vec<_>>(), listed.iter().map(|c| Some(c.picture)).collect::<Vec<_>>());
        assert_eq!((dm[31].picture, dm[31].value), (Some(0x10B1_E538), 31), "the Feral Meancast's feral_meancast.tga");
        assert_eq!((dm[32].picture, dm[32].value), (Some(0xE155_5C19), 32), "the Lesser Priest's lesserpriest.tga");
        assert_eq!((dm[33].picture, dm[33].value), (Some(0xE848_500E), 33), "the Seer Slave's slave.tga");
        let slots = [h("mp_tex"), h("mp_flint"), h("mp_brutus"), h("mp_hawk")];
        for (k, c) in characters.iter().enumerate() {
            let want = if k < 4 { slots[k] } else { c.archetype };
            assert_eq!(deathmatch_character(dm[k].value, &characters), Some(want), "{}", words[k]);
        }
        for (k, c) in listed.iter().enumerate() {
            assert_eq!(deathmatch_character(CLASS_CHOICE_FIRST + k, &characters), Some(c.type_key()), "{}", c.name);
            assert_eq!(deathmatch_character(CLASS_CHOICE_FIRST + k, &[]), Some(c.type_key()), "{} without the data", c.name);
        }
        assert_eq!(CLASSES[0].type_key(), h("mp_edward_kingman"));
        assert_eq!(deathmatch_character(28, &characters), Some(h("mp_sgt_gonzales")), "Sgt. Gonzales, where the Confed Marine was");
        assert_eq!(deathmatch_character(31, &characters), Some(h("mp_feral_meancast")), "the Feral Meancast's own type");
        assert_eq!(deathmatch_character(31, &[]), Some(h("mp_feral_meancast")), "the Feral Meancast without the data");
        assert_eq!((deathmatch_character(32, &characters), deathmatch_character(33, &[])), (Some(h("mp_lesser_priest")), Some(h("mp_seer_slave"))),
                   "the two Seers' own types");
        assert_eq!(deathmatch_character(34, &characters), None, "past the Seer Slave");
        assert!((0..40).all(|m| deathmatch_character(m, &characters) != Some(CONFED_MARINE.type_key())), "the V-Squad's Confed Marine isn't a pick");
        assert_eq!(deathmatch_character(4, &characters), Some(0x048B_8580), "Confed Marine's dm type");
        assert_eq!(deathmatch_character(7, &characters), Some(0x1E04_E3D4), "McTavish's dm type");
        assert_eq!(deathmatch_character(3, &characters), Some(h("mp_tex")), "slot 3 is Tex");
        assert_eq!(deathmatch_character(99, &characters), None, "no such character");
        assert_eq!(deathmatch_character(CLASS_CHOICE_FIRST + DEATHMATCH.len(), &characters), None, "no such character of Reloaded's");
        assert_eq!(deathmatch_character(3, &[]), None, "no data: no type");
        let none = character_entries(false, &[], &t, 0, &squads, &strings);
        let mut want_none: Vec<(&str, usize)> = CHARACTERS.iter().enumerate().map(|(k, n)| (*n, k)).collect();
        want_none.extend(class_words.iter().enumerate().map(|(k, n)| (*n, CLASS_CHOICE_FIRST + k)));
        assert_eq!(none.iter().map(|e| (e.word.as_str(), e.value)).collect::<Vec<_>>(), want_none, "without the data: Reloaded's four, then its own fourteen");
        let sdm = character_entries(true, &characters, &t, 0, &squads, &strings);
        assert_eq!(sdm.iter().map(|e| (e.word.as_str(), e.value)).collect::<Vec<_>>(), [("Tex", 0), ("Brutus", 1), ("Hawk", 2), ("Flint", 3)]);
        assert_eq!(sdm.iter().map(|e| e.picture).collect::<Vec<_>>(), [Some(0x0F35_D3D4), Some(0xF319_E17D), Some(0x0006_5342), Some(0xF487_87CF)]);
        let feral = character_entries(true, &characters, &t, 1, &squads, &strings);
        assert_eq!(feral.iter().map(|e| (e.word.as_str(), e.picture)).collect::<Vec<_>>(),
                   [("Feral Colonist", Some(0x17D9_93BD)), ("Feral Hunter", None), ("Feral Warrior", None), ("Outcast Shaman", Some(0xEB50_1D6B))],
                   "the game-options portraits for the names it has, none for the others");
        // (#795: a member of no game-options character's name shows its row's own portrait, a Reloaded
        // squad's member's select picture: its own team's, whichever team the player has joined)
        let mut ours = two_squads();
        ours[1].members = ["Subversive", "Edward Kingman", "Terrorist", "The Red Hand"].map(String::from).to_vec();
        ours[1].portraits = vec![Some(0x0EDC_BC9A), None, Some(0xEB50_1D6B), Some(0xEB50_1D6B)];
        let want = [Some(0x0EDC_BC9A), None, Some(0xEB50_1D6B), Some(0xEB50_1D6B)];
        for joined in [0, 1] {
            let feral = character_entries(true, &characters, &Teams { team: joined, ..default() }, 1, &ours, &strings);
            assert_eq!(feral.iter().map(|e| e.picture).collect::<Vec<_>>(), want, "team 2's own, the player on team {}", joined + 1);
        }
        // (a game-options character of its name comes first)
        ours[0].portraits = vec![Some(1), Some(2), Some(3), Some(4)];
        let ours_sdm = character_entries(true, &characters, &Teams { team: 1, ..default() }, 0, &ours, &strings);
        assert_eq!(ours_sdm.iter().map(|e| e.picture).collect::<Vec<_>>(), [Some(0x0F35_D3D4), Some(0xF319_E17D), Some(0x0006_5342), Some(0xF487_87CF)]);
        // (the page without the profiles shows DEFAULT, the built-in profile)
        let (rows, at) = profile_rows(None, &[(S_DEFAULT, "DEFAULT".to_string())].into());
        assert_eq!((rows, at), (vec!["DEFAULT".to_string()], 0));
    }

    /// A deathmatch player's way through the quadrant: Right on Select Profile to INVERTED, A (that row
    /// held), Left on Select Team round to No Allegiance, A, Right on Select Character from Tex to Flint,
    /// A, A on the ready line begins (one player, with bots); then B back page by page, the profile
    /// still held, to sleep, and B again out of the page; A there wakes the quadrant again with the player's
    /// choices. A spinner of one entry takes Left / Right silently, the pages without one ignore them, and a
    /// character spinner with no entries refuses A with no line.
    #[test]
    fn a_player_goes_through_the_quadrant() {
        let (characters, mut strings) = game_characters();
        let (colors, entries, words) = game_teams();
        strings.extend(words);
        let squads = two_squads();
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        let data = |t: &Teams| JoinData {
            profiles: vec!["DEFAULT".into(), "INVERTED".into()],
            in_force: 0,
            teams: team_entries(false, &entries, &colors, t, &squads, &strings),
            characters: [0, 1].map(|k| character_entries(false, &characters, t, k, &squads, &strings)),
        };
        let d = data(&t);
        let press = |t: &mut Teams, asked: Asked| device_press(t, Device::Keys, &asked, None, &d, false, ONE_BOT).0;
        let (right, left, a, b) = (|| Asked { right: true, ..default() }, || Asked { left: true, ..default() },
                                   || Asked { select: true, ..default() }, || Asked { back: true, ..default() });
        assert_eq!(join_spinner(&t.seats[0], &d, false, true), Some((2, 0)), "on the profile in force");
        assert_eq!(press(&mut t, right()), JoinPress::Changed);
        assert_eq!(t.seats[0].row, Some(1));
        assert_eq!(press(&mut t, a()), JoinPress::On);
        assert_eq!((t.seats[0].page, t.seats[0].profile, t.seats[0].row), (JoinPage::Team, Some(1), None));
        assert_eq!(press(&mut t, left()), JoinPress::Changed);
        assert_eq!((t.seats[0].color, t.color), (4, 4), "Blue's Left wraps round to No Allegiance, the player's");
        assert_eq!(press(&mut t, a()), JoinPress::On);
        assert_eq!(t.seats[0].page, JoinPage::Character);
        assert_eq!(join_spinner(&t.seats[0], &d, false, true), Some((34, 0)), "on Tex, the list's first (20 of the game's, Reloaded's own 14)");
        assert_eq!(press(&mut t, right()), JoinPress::Changed);
        assert_eq!(CHARACTERS[t.member], "Flint");
        assert_eq!(press(&mut t, a()), JoinPress::On);
        assert_eq!((t.seats[0].page, ready_now(&t)), (JoinPage::Ready, S_READY_ONE), "one controller in a match: is ready!");
        assert_eq!(press(&mut t, right()), JoinPress::Nothing, "the ready line has no spinner");
        assert_eq!(press(&mut t, a()), JoinPress::Begin(1), "one player, with bots");
        assert_eq!(t.seats[0].page, JoinPage::Ready);
        for page in [JoinPage::Character, JoinPage::Team, JoinPage::Profile] {
            assert_eq!(press(&mut t, b()), JoinPress::Back);
            assert_eq!(t.seats[0].page, page);
        }
        assert_eq!(t.seats[0].profile, Some(1), "the profile taken is held back on Select Profile");
        assert_eq!(press(&mut t, b()), JoinPress::Asleep);
        assert_eq!(t.seats[0], Seat::ASLEEP);
        assert_eq!((t.color, CHARACTERS[t.member]), (4, "Flint"), "the player's choices are kept");
        assert_eq!(press(&mut t, left()), JoinPress::Nothing);
        assert_eq!(press(&mut t, b()), JoinPress::Leave, "B with no quadrant awake leaves the page");
        assert_eq!(press(&mut t, a()), JoinPress::Woke);
        let first = t.seats[0];
        assert_eq!((first.page, first.color, first.member, first.profile), (JoinPage::Profile, 4, Some(1), None), "woken with the player's choices");
        assert_eq!(press(&mut t, Asked { up: true, ..default() }), JoinPress::Nothing);
        // (one profile: Left / Right silent; no characters: A refused on Select Character, with no line)
        let one = JoinData { profiles: vec!["DEFAULT".into()], characters: [vec![], vec![]], ..data(&t) };
        assert_eq!(device_press(&mut t, Device::Keys, &right(), None, &one, false, ONE_BOT).0, JoinPress::Nothing);
        t.seats[0].page = JoinPage::Character;
        assert_eq!(device_press(&mut t, Device::Keys, &a(), None, &one, false, ONE_BOT).0, JoinPress::Refused(None));
        assert_eq!(t.seats[0].page, JoinPage::Character);
    }

    /// The unlocks' defaults (common's default-global-gameflags: the Brute Force squad's four true, the
    /// rest false) as `Unlocks::locked` reads them: every game character locked but Tex, Flint, Brutus
    /// and Hawk.
    fn default_locks(a: u32) -> bool {
        ![h("mp_tex"), h("mp_flint"), h("mp_brutus"), h("mp_hawk")].contains(&a)
    }

    /// Deathmatch's locks (#740): the sixteen game characters past the squad's four locked by their
    /// types (`deathmatch_character`), Tex, Flint, Brutus and Hawk open, Reloaded's own fourteen open
    /// until #848; with everything unlocked none; the list without the data none (no game character).
    #[test]
    fn deathmatch_locks_the_game_characters() {
        let (characters, strings) = game_characters();
        let squads = two_squads();
        let t = Teams::default();
        let mut dm = character_entries(false, &characters, &t, 0, &squads, &strings);
        assert!(dm.iter().all(|e| !e.locked), "no lock before `lock_characters`");
        lock_characters(&mut dm, &characters, &default_locks);
        let shut: Vec<&str> = dm.iter().filter(|e| e.locked).map(|e| e.word.as_str()).collect();
        assert_eq!(shut.len(), 16);
        assert_eq!((shut[0], shut[15]), ("Confed Marine", "Hunter Lord"));
        assert!(dm[..4].iter().all(|e| !e.locked), "the squad's four");
        assert!(dm[CLASS_CHOICE_FIRST..].iter().all(|e| !e.locked), "Reloaded's own fourteen");
        lock_characters(&mut dm, &characters, &|_| false);
        assert!(dm.iter().all(|e| !e.locked), "everything unlocked");
        let mut none = character_entries(false, &[], &t, 0, &squads, &strings);
        lock_characters(&mut none, &[], &|_| true);
        assert!(none.iter().all(|e| !e.locked), "without the data");
    }

    /// Select Character on a locked character (#740): its status Locked (its portrait greyed under the
    /// padlock, FUN_000f0480); A refused with "This character is locked." each time (FUN_000f2e40), the page
    /// and the pick kept; back and on again the page opens past it on the first open character, Tex
    /// (FUN_000f2130); an open one (Reloaded's own Seer Slave, Left from Tex) goes on.
    #[test]
    fn a_locked_character_is_refused() {
        let (characters, mut strings) = game_characters();
        let (colors, entries, words) = game_teams();
        strings.extend(words);
        let squads = two_squads();
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        let mut lists = [0, 1].map(|k| character_entries(false, &characters, &t, k, &squads, &strings));
        for list in &mut lists {
            lock_characters(list, &characters, &default_locks);
        }
        let d = JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: team_entries(false, &entries, &colors, &t, &squads, &strings),
                           characters: lists };
        let press = |t: &mut Teams, asked: Asked| device_press(t, Device::Keys, &asked, None, &d, false, ONE_BOT).0;
        let (right, left, a, b) = (|| Asked { right: true, ..default() }, || Asked { left: true, ..default() },
                                   || Asked { select: true, ..default() }, || Asked { back: true, ..default() });
        assert_eq!((press(&mut t, a()), press(&mut t, a())), (JoinPress::On, JoinPress::On));
        assert_eq!((t.seats[0].page, t.seats[0].member), (JoinPage::Character, Some(3)), "on Tex");
        assert_eq!(status(&t, 0, &d, false, 3), Status::Free);
        for _ in 0..4 {
            assert_eq!(press(&mut t, right()), JoinPress::Changed);
        }
        assert_eq!(t.seats[0].member, Some(4), "the Confed Marine");
        assert_eq!(status(&t, 0, &d, false, 4), Status::Locked);
        assert_eq!(press(&mut t, a()), JoinPress::Refused(Some(S_CHARACTER_LOCKED)));
        assert_eq!(press(&mut t, a()), JoinPress::Refused(Some(S_CHARACTER_LOCKED)), "again: another line");
        assert_eq!((t.seats[0].page, t.seats[0].member), (JoinPage::Character, Some(4)), "the page and the pick kept");
        assert_eq!(press(&mut t, b()), JoinPress::Back);
        assert_eq!(press(&mut t, a()), JoinPress::On);
        assert_eq!(t.seats[0].member, Some(3), "opened past the locked one on Tex");
        assert_eq!(press(&mut t, left()), JoinPress::Changed);
        assert_eq!(t.seats[0].member, Some(CLASS_CHOICE_FIRST + DEATHMATCH.len() - 1), "Left from Tex wraps to the Seer Slave");
        assert_eq!(press(&mut t, a()), JoinPress::On);
        assert_eq!(t.seats[0].page, JoinPage::Ready);
        // (the lines by the reason: 1 taken, 2 locked; a squad deathmatch's characters aren't locked)
        assert_eq!((Status::Free.line(), Status::Taken.line(), Status::Locked.line()), (None, Some(0xED02_BE53), Some(0xF040_87F4)));
        assert_eq!(status(&t, 0, &d, true, 0), Status::Free);
    }

    /// SELECT SQUAD's locks (#740): a squad is open only with none of its members' game characters locked
    /// (FUN_000f2d50: Brute Force open by the defaults, the Feral Hunting Pack not until all four of its are
    /// unlocked, take17; a squad of Reloaded's own characters open); the page opens a team on its kept squad
    /// only if that is open, else on the list's first (FUN_000f1e60: Brute Force vs Brute Force, take14);
    /// with everything unlocked the kept squads stay; no squad list is open.
    #[test]
    fn a_squad_with_a_locked_member_is_locked() {
        let mut squads = two_squads();
        squads[0].characters = [h("mp_tex"), h("mp_brutus"), h("mp_hawk"), h("mp_flint")].map(Some).to_vec();
        let feral = [0x086B_D9CC, 0xF917_0E8A, 0xE3A3_13C1, 0xE973_AF9E];
        squads[1].characters = feral.map(Some).to_vec();
        squads.push(SquadRow { characters: vec![None; 4], ..squad_row("Terrorist Cell", &["Terrorist", "Terrorist", "Subversive", "Subversive"]) });
        assert!(usable(&squads[0], &default_locks) && !usable(&squads[1], &default_locks) && usable(&squads[2], &default_locks));
        let three = |a: u32| default_locks(a) && !feral[..3].contains(&a);
        assert!(!usable(&squads[1], &three), "three of four unlocked: still locked");
        let four = |a: u32| default_locks(a) && !feral.contains(&a);
        assert!(usable(&squads[1], &four));
        let mut t = Teams::default();
        assert!(t.squad_open(0, &squads, &default_locks) && !t.squad_open(1, &squads, &default_locks));
        t.open_squads(&squads, &default_locks);
        assert_eq!(t.squads, [0, 0], "Brute Force vs Brute Force");
        let mut t = Teams { squads: [1, 2], ..default() };
        t.open_squads(&squads, &default_locks);
        assert_eq!(t.squads, [0, 2], "team 1's locked squad to the list's first, team 2's open one kept");
        let mut t = Teams::default();
        t.open_squads(&squads, &|_| false);
        assert_eq!(t.squads, [0, 1], "everything unlocked: as kept");
        assert!(Teams::default().squad_open(1, &[], &default_locks), "no squad list");
    }

    /// Reloaded's squads' locks (#740, the product owner's decision of 2026-12-19): each seat that is a
    /// game character (a preset's McTavish, Militia ... found by its select picture, whatever the
    /// characters' names; the V-Squad's Confed Marine, #843) needs that character unlocked, Reloaded's
    /// own classes and tuned types never. By the defaults the Terrorist Cell, the Kingman Posse, the
    /// Mutant Horde and The Red Hand are open, the other nine locked; with the sixteen unlocked all
    /// thirteen are.
    #[test]
    fn reloaded_squads_need_their_game_characters() {
        use bf_viewer::bf::character_class::RELOADED_SQUADS;
        let (characters, _) = game_characters();
        let pictures: std::collections::HashSet<u32> = characters.iter().map(|c| c.picture).collect();
        assert_eq!(pictures.len(), 20, "a picture names one game character");
        let mut open = vec![];
        for s in &RELOADED_SQUADS {
            let seats = own_seat_characters(s, &characters);
            assert_eq!(seats.len(), 4, "{}", s.library());
            for ((who, _, _), c) in s.seats().iter().zip(&seats) {
                match who {
                    Who::Type { .. } => assert!(c.is_some(), "{} of {}: a game character", who.name(), s.library()),
                    Who::Tuned(_) => assert_eq!(*c, None, "{} of {}", who.name(), s.library()),
                    Who::Class(k) => assert_eq!(*c, game_dm_twin(k), "{} of {}", who.name(), s.library()),
                }
            }
            let row = SquadRow { characters: seats, ..squad_row(s.library(), &[]) };
            if usable(&row, &default_locks) {
                open.push(s.library());
            }
            assert!(usable(&row, &|_| false), "{}: everything unlocked", s.library());
        }
        assert_eq!(open, ["terrorist_cell", "kingman_posse", "mutant_horde", "red_hand"]);
        let v_squad = RELOADED_SQUADS.iter().find(|s| s.library() == "v_squad").map(|s| own_seat_characters(s, &characters));
        assert!(v_squad.is_some_and(|v| v.contains(&Some(0x048B_8580))), "the V-Squad's Confed Marine is the game's");
        let clan = RELOADED_SQUADS.iter().find(|s| s.library() == "mctavish_clan").expect("the McTavish Clan");
        assert_eq!(own_seat_characters(clan, &characters), [Some(0x1E04_E3D4), None, None, None], "McTavish and three of Reloaded's");
        // (the names play no part: the same with no name strings at all, as in another language's file)
        let unnamed: Vec<GameCharacter> = characters.iter().map(|c| GameCharacter { name: 0, ..c.clone() }).collect();
        assert_eq!(own_seat_characters(clan, &unnamed), [Some(0x1E04_E3D4), None, None, None]);
        // (a picture no game character has: no game character, so open)
        assert!(own_seat_characters(clan, &[]).iter().all(Option::is_none));
    }

    /// A deathmatch pick beyond the four squad slots: Select Character steps the whole list (the 20
    /// game-options characters, then Reloaded's own 14: 11 of the 12 classes, the Feral Meancast, the
    /// Lesser Priest and the Seer Slave), a pick
    /// from 4 on (McTavish, 7) and a
    /// class's choice (Red Hand, 22 = `CLASS_CHOICE_FIRST` + 2) stay through `resolve` (not held to
    /// the squads' four) and the spinner shows them; the roster names them; `deathmatch_character`
    /// gives a game character's dm type or a class's own type key.
    #[test]
    fn a_deathmatch_pick_is_any_of_the_character_list() {
        let (characters, mut strings) = game_characters();
        let (colors, entries, words) = game_teams();
        strings.extend(words);
        let squads = two_squads();
        let mut t = Teams::default();
        t.resolve(&squads, false);
        assert_eq!(t.member, 3, "Tex, the default, kept by resolve in a deathmatch");
        t.resolve(&squads, true);
        assert_eq!(t.member, 3, "squad deathmatch: the member held to the squad's four");
        t.member = 7;
        t.resolve(&squads, false);
        assert_eq!(t.member, 7, "deathmatch keeps a place beyond the four");
        t.open_join(Device::Keys);
        let d = JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: team_entries(false, &entries, &colors, &t, &squads, &strings),
                           characters: [0, 1].map(|k| character_entries(false, &characters, &t, k, &squads, &strings)) };
        let a = Asked { select: true, ..default() };
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "Select Profile");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "Select Team");
        assert_eq!(t.seats[0].page, JoinPage::Character);
        assert_eq!(join_spinner(&t.seats[0], &d, false, true), Some((34, 7)), "McTavish, the eighth entry");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "to the ready line");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::Begin(1));
        assert_eq!(t.member, 7);
        assert_eq!(deathmatch_character(t.member, &characters), Some(0x1E04_E3D4));
        assert_eq!(roster_line(&roster(&t, &d, false), &d, false).split(' ').next_back(), Some("McTavish"));
        // (a Reloaded class: Red Hand's choice 22, shown and named as its class)
        let class = CLASS_CHOICE_FIRST + 2;
        let mut t = Teams { member: class, ..default() };
        t.resolve(&squads, false);
        assert_eq!(t.member, class, "deathmatch keeps a class's choice");
        t.open_join(Device::Keys);
        let d = JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: team_entries(false, &entries, &colors, &t, &squads, &strings),
                           characters: [0, 1].map(|k| character_entries(false, &characters, &t, k, &squads, &strings)) };
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "Select Profile");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "Select Team");
        assert_eq!(join_spinner(&t.seats[0], &d, false, true), Some((34, 22)), "Red Hand, the 23rd entry");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "to the ready line");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::Begin(1));
        assert_eq!(t.member, class);
        assert_eq!(deathmatch_character(t.member, &characters), Some(CLASSES[2].type_key()));
        assert_eq!(deathmatch_character(t.member, &characters), Some(h("mp_red_hand")));
        assert!(roster_line(&roster(&t, &d, false), &d, false).ends_with("Red Hand"));
        // (stepping round the whole spinner: each entry once, in the list's order, wrapping)
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        t.seats[0].page = JoinPage::Character;
        let right = Asked { right: true, ..default() };
        let mut seen = vec![t.seats[0].member.unwrap()];
        for _ in 1..d.characters[0].len() {
            assert_eq!(device_press(&mut t, Device::Keys, &right, None, &d, false, ONE_BOT).0, JoinPress::Changed);
            seen.push(t.seats[0].member.unwrap());
        }
        assert_eq!(seen, d.characters[0].iter().map(|e| e.value).collect::<Vec<_>>());
        assert_eq!(device_press(&mut t, Device::Keys, &right, None, &d, false, ONE_BOT).0, JoinPress::Changed);
        assert_eq!(t.seats[0].member, Some(3), "round to Tex again");
    }

    /// Squad deathmatch's Select Team picks the team the player joins, and the character follows the
    /// team's squad (held to its four); Select Character steps through that squad's members.
    #[test]
    fn a_squad_player_picks_a_team_and_a_member() {
        let (characters, strings) = game_characters();
        let squads = two_squads();
        let mut t = Teams { member: 7, ..default() };
        t.open_join(Device::Keys);
        t.seats[0].page = JoinPage::Team;
        let d = JoinData { profiles: vec![], in_force: 0, teams: team_entries(true, &[], &[], &t, &squads, &strings),
                           characters: [0, 1].map(|k| character_entries(true, &characters, &t, k, &squads, &strings)) };
        let press = |t: &mut Teams, asked: Asked| device_press(t, Device::Keys, &asked, None, &d, true, NO_BOTS).0;
        assert_eq!(join_spinner(&t.seats[0], &d, true, true), Some((2, 0)));
        assert_eq!(press(&mut t, Asked { right: true, ..default() }), JoinPress::Changed);
        assert_eq!((t.team, t.member), (1, 3), "team 2, the member held to the squad's four");
        assert_eq!(t.members(&squads)[t.picked(&squads)], "Outcast Shaman");
        assert_eq!(press(&mut t, Asked { select: true, ..default() }), JoinPress::On);
        assert_eq!(join_spinner(&t.seats[0], &d, true, true), Some((4, 3)));
        assert_eq!(press(&mut t, Asked { right: true, ..default() }), JoinPress::Changed);
        assert_eq!(t.members(&squads)[t.picked(&squads)], "Feral Colonist", "round to the squad's first");
    }

    /// A click on the join page is the keyboard and mouse's press: on its own quadrant A, on its spinner's
    /// arrows Left and Right, on the legends A and B; on a free quadrant while it has none, that one's
    /// waking; on another device's quadrant or arrows nothing.
    #[test]
    fn a_click_on_the_join_page_presses_its_key() {
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        let click = |t: &Teams, c: JoinTarget| click_press(t, c).map(|(a, at)| (a.select, a.back, a.left, a.right, at));
        assert_eq!(click(&t, JoinTarget::Quadrant(0)), Some((true, false, false, false, None)), "its own quadrant: A");
        assert_eq!(click(&t, JoinTarget::Quadrant(1)), None, "a free quadrant, with one of its own: nothing");
        assert_eq!(click(&t, JoinTarget::Select), Some((true, false, false, false, None)));
        assert_eq!(click(&t, JoinTarget::Back), Some((false, true, false, false, None)));
        assert_eq!(click(&t, JoinTarget::Arrow(0, true)), Some((false, false, true, false, None)));
        assert_eq!(click(&t, JoinTarget::Arrow(0, false)), Some((false, false, false, true, None)));
        assert_eq!(click(&t, JoinTarget::Arrow(1, true)), None, "another quadrant's arrows");
        // (a pad's page: the keyboard and mouse, without a quadrant, wakes the free one clicked)
        t.open_join(Device::Hook(2));
        assert_eq!(click(&t, JoinTarget::Quadrant(0)), None, "another device's quadrant");
        assert_eq!(click(&t, JoinTarget::Quadrant(3)), Some((true, false, false, false, Some(3))));
        let d = JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: vec![], characters: [vec![], vec![]] };
        let (asked, at) = click_press(&t, JoinTarget::Quadrant(3)).expect("a free quadrant");
        assert_eq!(device_press(&mut t, Device::Keys, &asked, at, &d, false, ONE_BOT), (JoinPress::Woke, Some(3)));
        assert_eq!(t.seats[3].device, Some(Device::Keys));
    }

    /// Each device wakes a quadrant of its own (the first free, or the free one the mouse clicked) on
    /// Select Profile and presses only there: a device other than the menus' with a fresh slot's choices
    /// (0x7cd20: DEFAULT's profile; 0x7cc60: deathmatch's first colour no other player has, squad
    /// deathmatch's team with fewer players). B on Select Profile puts it to sleep; B from a device without
    /// a quadrant leaves the page only with none awake (FUN_000f3960).
    #[test]
    fn devices_wake_their_own_quadrants() {
        let d = JoinData { profiles: vec!["DEFAULT".into(), "INVERTED".into()], in_force: 1, teams: vec![], characters: [vec![], vec![]] };
        let (a, b, right) = (Asked { select: true, ..default() }, Asked { back: true, ..default() }, Asked { right: true, ..default() });
        let mut t = Teams { color: 2, ..default() };
        t.open_join(Device::Hook(1));
        for (n, dev) in [2u8, 3, 4].into_iter().enumerate() {
            assert_eq!(device_press(&mut t, Device::Hook(dev), &a, None, &d, false, ONE_BOT), (JoinPress::Woke, Some(n + 1)));
        }
        assert_eq!(t.seats.map(|s| s.color), [2, 0, 1, 3], "the menus' player's Green kept; then Blue, Red, Yellow");
        assert_eq!(join_spinner(&t.seats[1], &d, false, false), Some((2, 0)), "a fresh slot's DEFAULT");
        assert_eq!(join_spinner(&t.seats[0], &d, false, true), Some((2, 1)), "the menus' player's profile in force");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT), (JoinPress::Nothing, None), "no quadrant free");
        // (a device's presses are its own quadrant's)
        assert_eq!(device_press(&mut t, Device::Hook(3), &right, None, &d, false, ONE_BOT), (JoinPress::Changed, Some(2)));
        assert_eq!((t.seats[2].row, t.seats[1].row, t.seats[3].row), (Some(1), None, None));
        assert_eq!(device_press(&mut t, Device::Hook(3), &b, None, &d, false, ONE_BOT), (JoinPress::Asleep, Some(2)));
        assert_eq!(t.seats[2], Seat::ASLEEP);
        assert_eq!(device_press(&mut t, Device::Hook(3), &b, None, &d, false, ONE_BOT), (JoinPress::Nothing, None), "others are awake");
        // (the mouse wakes the free quadrant clicked)
        assert_eq!(device_press(&mut t, Device::Keys, &a, Some(2), &d, false, ONE_BOT), (JoinPress::Woke, Some(2)));
        for dev in [Device::Hook(1), Device::Hook(2), Device::Keys, Device::Hook(4)] {
            assert_eq!(device_press(&mut t, dev, &b, None, &d, false, ONE_BOT).0, JoinPress::Asleep);
        }
        assert_eq!(device_press(&mut t, Device::Hook(3), &b, None, &d, false, ONE_BOT), (JoinPress::Leave, None));
        // (squad deathmatch: each new player on the team with fewer, team 1 when they're even)
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        for dev in 2..=4 {
            device_press(&mut t, Device::Hook(dev), &a, None, &d, true, NO_BOTS);
        }
        assert_eq!(t.seats.map(|s| s.team), [0, 1, 0, 1]);
    }

    /// A made profile is one quadrant's: Select Profile's A on one another quadrant holds is refused with
    /// "Custom profile already selected." (FUN_000f27f0), held from its A until its quadrant sleeps, back on
    /// Select Profile too; the built-ins are anyone's.
    #[test]
    fn a_made_profile_is_one_quadrants() {
        let d = JoinData { profiles: vec!["DEFAULT".into(), "INVERTED".into(), "KEVIN".into()], in_force: 0, teams: vec![], characters: [vec![], vec![]] };
        let (a, b) = (Asked { select: true, ..default() }, Asked { back: true, ..default() });
        let (p1, p2) = (Device::Hook(1), Device::Hook(2));
        let mut t = Teams::default();
        t.open_join(p1);
        device_press(&mut t, p2, &a, None, &d, false, ONE_BOT);
        (t.seats[0].row, t.seats[1].row) = (Some(2), Some(2));
        assert_eq!(device_press(&mut t, p1, &a, None, &d, false, ONE_BOT).0, JoinPress::On);
        assert_eq!(device_press(&mut t, p2, &a, None, &d, false, ONE_BOT).0, JoinPress::Refused(Some(S_PROFILE_HELD)));
        assert_eq!((t.seats[1].page, t.seats[1].profile), (JoinPage::Profile, None));
        device_press(&mut t, p1, &b, None, &d, false, ONE_BOT);
        assert_eq!((t.seats[0].page, t.seats[0].profile), (JoinPage::Profile, Some(2)));
        assert_eq!(device_press(&mut t, p2, &a, None, &d, false, ONE_BOT).0, JoinPress::Refused(Some(S_PROFILE_HELD)), "held back on Select Profile");
        device_press(&mut t, p1, &b, None, &d, false, ONE_BOT);
        assert_eq!(t.seats[0], Seat::ASLEEP);
        assert_eq!(device_press(&mut t, p2, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "free once its quadrant sleeps");
        // (the built-ins: anyone's)
        let mut t = Teams::default();
        t.open_join(p1);
        device_press(&mut t, p2, &a, None, &d, false, ONE_BOT);
        (t.seats[0].row, t.seats[1].row) = (Some(1), Some(1));
        assert_eq!(device_press(&mut t, p1, &a, None, &d, false, ONE_BOT).0, JoinPress::On);
        assert_eq!(device_press(&mut t, p2, &a, None, &d, false, ONE_BOT).0, JoinPress::On);
        assert_eq!(S_PROFILE_HELD, 0xE5AA_AD1D);
    }

    /// Squad deathmatch: a member a teammate on the ready line has is refused ("This character has been
    /// taken.", FUN_0007fa90), Select Character opening on the first member free (FUN_000f2130); the other
    /// team's members, and a deathmatch's characters, are anyone's. A team is full with four other players
    /// on it (FUN_000f2960), which a console's four quadrants never reach.
    #[test]
    fn a_squad_member_is_one_players() {
        let (characters, strings) = game_characters();
        let squads = two_squads();
        let a = Asked { select: true, ..default() };
        let (p1, p2) = (Device::Hook(1), Device::Hook(2));
        let mut t = Teams::default();
        t.open_join(p1);
        let data = |t: &Teams, squad: bool| JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: team_entries(squad, &[], &[], t, &squads, &strings),
                                                     characters: [0, 1].map(|k| character_entries(squad, &characters, t, k, &squads, &strings)) };
        let d = data(&t, true);
        device_press(&mut t, p2, &a, None, &d, true, NO_BOTS);
        // (Tex, Brute Force's first, on the ready line for team 1; the second player on team 1 too)
        t.seats[0] = Seat { page: JoinPage::Ready, member: Some(0), ..t.seats[0] };
        t.seats[1] = Seat { page: JoinPage::Team, team: 0, ..t.seats[1] };
        assert_eq!(device_press(&mut t, p2, &a, None, &d, true, NO_BOTS).0, JoinPress::On);
        assert_eq!(t.seats[1].member, Some(1), "Select Character opens on the first member free: Brutus");
        t.seats[1].member = Some(0);
        assert_eq!(device_press(&mut t, p2, &a, None, &d, true, NO_BOTS).0, JoinPress::Refused(Some(S_CHARACTER_TAKEN)));
        assert_eq!(t.seats[1].page, JoinPage::Character);
        t.seats[1].team = 1;
        assert_eq!(device_press(&mut t, p2, &a, None, &d, true, NO_BOTS).0, JoinPress::On, "team 2's first is another squad's");
        // (deathmatch: one character for any number of players)
        let d = data(&t, false);
        t.seats[0] = Seat { page: JoinPage::Ready, member: Some(3), ..t.seats[0] };
        t.seats[1] = Seat { page: JoinPage::Character, member: Some(3), ..t.seats[1] };
        assert_eq!(device_press(&mut t, p2, &a, None, &d, false, ONE_BOT).0, JoinPress::On);
        // (three others on a team: not full; the game's limit is four)
        let on = Seat { device: Some(p1), page: JoinPage::Ready, ..Seat::ASLEEP };
        t.seats = [on, Seat { device: Some(p2), ..on }, Seat { device: Some(Device::Hook(3)), page: JoinPage::Character, ..on },
                   Seat { device: Some(Device::Hook(4)), page: JoinPage::Team, ..on }];
        assert!(!team_full(&t, 3, 0));
        let d = data(&t, true);
        assert_eq!(device_press(&mut t, Device::Hook(4), &a, None, &d, true, NO_BOTS).0, JoinPress::On);
        assert_eq!((TEAM_MOST, S_TEAM_FULL, S_CHARACTER_TAKEN), (4, 0x0EEE_8A51, 0xED02_BE53));
    }

    /// The ready line's START checks (FUN_000f2c60), each refusal its line, and Reloaded's one-player rule:
    /// a deathmatch with bots and a squad deathmatch (against the AI squad) start with one.
    #[test]
    fn the_ready_lines_start_checks() {
        let ready = |team: usize, color: usize| Seat { device: Some(Device::Keys), page: JoinPage::Ready, team, color, member: Some(0), ..Seat::ASLEEP };
        let with = |seats: &[Seat]| {
            let mut t = Teams::default();
            t.seats[..seats.len()].copy_from_slice(seats);
            t
        };
        assert_eq!(start_check(&with(&[ready(0, 0)]), false, ONE_BOT), Ok(1), "a deathmatch with bots");
        assert_eq!(start_check(&with(&[ready(0, 0)]), false, NO_BOTS), Err(S_TWO_PLAYERS), "a deathmatch with none");
        assert_eq!(start_check(&with(&[ready(0, 0)]), true, NO_BOTS), Ok(1), "a squad deathmatch against the AI squad");
        let waiting = Seat { page: JoinPage::Team, ..ready(1, 1) };
        assert_eq!(start_check(&with(&[ready(0, 0), waiting]), false, ONE_BOT), Err(S_WAITING));
        assert_eq!(start_check(&with(&[waiting, ready(0, 0)]), true, NO_BOTS), Err(S_WAITING));
        assert_eq!(start_check(&with(&[ready(0, 0), ready(0, 1)]), false, NO_BOTS), Ok(2), "Blue and Red");
        assert_eq!(start_check(&with(&[ready(0, 2), ready(0, 2)]), false, ONE_BOT), Err(S_ONE_TEAM), "both Green, bots or not");
        assert_eq!(start_check(&with(&[ready(0, 4), ready(0, 4)]), false, NO_BOTS), Ok(2), "No Allegiance: each a team of their own");
        assert_eq!(start_check(&with(&[ready(0, 0), ready(1, 0)]), true, NO_BOTS), Ok(2));
        assert_eq!(start_check(&with(&[ready(1, 0), ready(1, 3)]), true, NO_BOTS), Err(S_SQUAD_EMPTY));
        assert_eq!(start_check(&with(&[ready(0, 0), ready(0, 1), ready(1, 2), ready(1, 3)]), true, NO_BOTS), Ok(4));
        // (#809: one player's bots count in the team check, by the BOTS page's teams)
        let blue = with(&[ready(0, 0)]);
        assert_eq!(start_check(&blue, false, &[0, 0]), Err(S_ONE_TEAM), "Blue with two Blue bots: one team");
        assert_eq!(start_check(&blue, false, &[0, 1]), Ok(1), "a Red bot makes two");
        assert_eq!(start_check(&blue, false, &[NO_ALLEGIANCE]), Ok(1), "a No Allegiance bot is a team of its own");
        assert_eq!(start_check(&with(&[ready(0, NO_ALLEGIANCE)]), false, &[NO_ALLEGIANCE]), Ok(1), "so is a No Allegiance player");
        assert_eq!(start_check(&with(&[Seat { page: JoinPage::Character, ..ready(0, 0) }]), false, &[0]), Err(S_WAITING), "waiting comes first");
        assert_eq!((S_WAITING, S_TWO_PLAYERS, S_ONE_TEAM, S_SQUAD_EMPTY), (0xE41E_3614, 0x16F8_A761, 0xF0AA_3E49, 0x1F95_46C0));
        // (BF_JOIN_LOG names a refusal's line by its id)
        assert_eq!((JoinPress::Refused(Some(S_WAITING)).describe(), JoinPress::Begin(2).describe()), ("Refused(h_e41e3614)".into(), "Begin(2)".into()));
        assert_eq!(JoinPress::Refused(Some(S_ONE_TEAM)).describe(), "Refused(h_f0aa3e49)");
    }

    /// The ready line's START with one player whose bots all wear the player's colour (#809): a refusal,
    /// "All players may not be on the same team!", as BF_JOIN_LOG names it, the player staying on the
    /// ready line; with one bot on another team the same press begins the match.
    #[test]
    fn one_player_and_bots_on_one_team_are_refused() {
        let (characters, mut strings) = game_characters();
        let (colors, entries, words) = game_teams();
        strings.extend(words);
        let squads = two_squads();
        let mut t = Teams::default();
        t.open_join(Device::Keys);
        let d = JoinData { profiles: vec!["DEFAULT".into()], in_force: 0, teams: team_entries(false, &entries, &colors, &t, &squads, &strings),
                           characters: [0, 1].map(|k| character_entries(false, &characters, &t, k, &squads, &strings)) };
        let a = Asked { select: true, ..default() };
        for page in ["Select Profile", "Select Team", "Select Character"] {
            assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, ONE_BOT).0, JoinPress::On, "{page}");
        }
        let blue = t.seats[0].color;
        let press = device_press(&mut t, Device::Keys, &a, None, &d, false, &[blue, blue]).0;
        assert_eq!(press.describe(), "Refused(h_f0aa3e49)");
        assert_eq!(t.seats[0].page, JoinPage::Ready, "still on the ready line");
        assert_eq!(device_press(&mut t, Device::Keys, &a, None, &d, false, &[blue, (blue + 1) % NO_ALLEGIANCE]).0, JoinPress::Begin(1));
    }

    /// Two players to the ready line: the ready lines say "is ready!" while one is, "ready!" once both
    /// are and "is ready!" again as a third device wakes (FUN_000f2700, every frame: `ready_now`); then
    /// START passes the checks with two (Blue and Red), and the roster has each quadrant's device,
    /// profile, team and character.
    #[test]
    fn two_players_get_ready() {
        let tex = Entry { word: "Tex".into(), picture: None, value: 3, locked: false };
        let d = JoinData { profiles: vec!["DEFAULT".into(), "INVERTED".into()], in_force: 1, teams: vec![],
                           characters: [vec![tex.clone()], vec![tex]] };
        let a = Asked { select: true, ..default() };
        let mut t = Teams::default();
        t.open_join(Device::Hook(1));
        device_press(&mut t, Device::Hook(2), &a, None, &d, false, NO_BOTS);
        for dev in [1, 2] {
            for _ in 0..3 {
                assert_eq!(device_press(&mut t, Device::Hook(dev), &a, None, &d, false, NO_BOTS).0, JoinPress::On);
            }
            assert_eq!(ready_now(&t), if dev == 1 { S_READY_ONE } else { S_READY_ALL }, "after device {dev}'s ready line");
        }
        let mut three = t;
        assert_eq!(device_press(&mut three, Device::Hook(3), &a, None, &d, false, NO_BOTS).0, JoinPress::Woke);
        assert_eq!(ready_now(&three), S_READY_ONE, "a third awake, not ready: is ready! again");
        assert_eq!(device_press(&mut t, Device::Hook(1), &a, None, &d, false, NO_BOTS).0, JoinPress::Begin(2));
        let players = roster(&t, &d, false);
        let got: Vec<(usize, Device, usize, usize, usize)> = players.iter().map(|p| (p.quadrant, p.device, p.profile, p.team, p.member)).collect();
        assert_eq!(got, [(0, Device::Hook(1), 1, 0, 3), (1, Device::Hook(2), 0, 1, 3)], "the menus' player on INVERTED, in force");
        assert_eq!(roster_line(&players, &d, false), "quadrant 1 p1 INVERTED 0 Tex; quadrant 2 p2 DEFAULT 1 Tex");
    }

    /// The join page's devices (`join_devices`): a free quadrant lit for each device there without one, the
    /// first free ones; a quadrant whose pad is gone asleep; None while nothing changes.
    #[test]
    fn free_quadrants_light_for_the_devices_there() {
        let mut t = Teams::default();
        t.open_join(Device::Hook(1));
        assert_eq!(join_devices(&t, &[Device::Hook(1)], &[]), None, "the one device has its quadrant: none lit");
        let lit = join_devices(&t, &[Device::Hook(1), Device::Hook(2), Device::Hook(3)], &[]).expect("two lit");
        assert_eq!(lit.lit, 2);
        let pad = Entity::from_raw(5);
        let mut p = Teams::default();
        p.open_join(Device::Keys);
        p.seats[1] = Seat { device: Some(Device::Pad(pad)), page: JoinPage::Team, ..Seat::ASLEEP };
        let gone = join_devices(&p, &[Device::Keys], &[]).expect("the pad unplugged");
        assert_eq!((gone.seats[1], gone.lit), (Seat::ASLEEP, 0));
        assert_eq!(join_devices(&p, &[Device::Keys, Device::Pad(pad)], &[pad]), None);
    }

    /// SELECT SQUAD's Left / Right step the selected row's squad round the list both ways, the other
    /// row's left alone; a list of one takes the press silently.
    #[test]
    fn select_squad_steps_round_the_list() {
        let mut t = Teams::default();
        assert!(t.step_squad(true, 15));
        assert_eq!(t.squads, [14, 1], "Left from the first: the last (Reloaded's Feral Colonist Pack)");
        assert!(t.step_squad(false, 15));
        assert_eq!(t.squads, [0, 1]);
        t.row = 1;
        assert!(t.step_squad(false, 15));
        assert_eq!(t.squads, [0, 2]);
        t.squads[1] = 14;
        assert!(t.step_squad(false, 15));
        assert_eq!(t.squads, [0, 0], "Right from the last: the first");
        assert!(!t.step_squad(false, 1));
        assert_eq!(t.squads, [0, 0]);
    }

    /// Back from SELECT MISSION lands on the mode's panel on its local match, the submenu's selection
    /// on that mode and the main menu's on MULTIPLAYER; opening from the main menu starts on the
    /// first entry.
    #[test]
    fn back_returns_to_the_mode() {
        let mut menu = Menu { screen: Screen::Missions, kind: LEVEL_SQUAD_DEATHMATCH, match_type: PANEL_JOIN, ..default() };
        back_to(&mut menu);
        assert_eq!((menu.screen, menu.match_type, menu.multi, MAIN[menu.main].0), (Screen::MatchType, PANEL_LOCAL, 1, MULTIPLAYER));
        menu.screen = Screen::Main;
        open(&mut menu);
        assert_eq!((menu.screen, menu.multi), (Screen::Multiplayer, 0));
    }

    /// The submenu's A opens the picked mode's panel on its first button; the panel's buttons are
    /// the records' three in order. (HOST SESSION's A runs the host's path since #788, JOIN SESSION's the
    /// session list since #789: play_join_menu.rs's tests.)
    #[test]
    fn the_mode_opens_its_panel() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Menu { screen: Screen::Multiplayer, multi: 1, match_type: PANEL_JOIN, ..default() });
        world.insert_resource(super::super::Sfx::default());
        world.run_system_once(|mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<super::super::Sfx>| {
            input(&mut commands, &mut menu, &Asked { select: true, ..default() }, &sfx)
        }).expect("input");
        let menu = world.resource::<Menu>();
        assert_eq!((menu.screen, menu.kind, menu.match_type), (Screen::MatchType, LEVEL_SQUAD_DEATHMATCH, PANEL_LOCAL));
        assert_eq!((PANEL_LOCAL, PANEL_HOST, PANEL_JOIN, PANEL_BUTTONS), (0, 1, 2, 3));
    }

    /// The BOTS page's keys (#809): Up / Down the bot among those BOTS shows (round at the ends, #950), Q / E
    /// (LB / RB) the column round its three, Left / Right the value round its list (the character
    /// through RANDOM and the list, the team through the five, the difficulty through STANDARD, HARD
    /// and BRUTAL, an unset one being STANDARD, #874), B back to the rules page and A on to the join page
    /// (its first quadrant the pressing device's), the rows kept throughout.
    #[test]
    fn the_bots_page_takes_its_keys() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::match_rules::{BotDifficulty, Pick};
        let press = |world: &mut World, asked: Asked| {
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<super::super::Sfx>| {
                bots_input(&mut commands, &mut menu, &asked, &sfx, None)
            }).expect("bots_input");
            world.resource::<Menu>().bot_page
        };
        let mut world = World::new();
        world.insert_resource(Menu { screen: Screen::Bots, kind: LEVEL_DEATHMATCH, setup: Setup { bots: 2, ..default() }, ..default() });
        world.insert_resource(super::super::Sfx::default());
        // (no menus' data: the character list is Reloaded's fourteen)
        let last = DEATHMATCH.len() - 1;
        assert_eq!(press(&mut world, Asked { left: true, ..default() }).rows[0].pick, Pick::Place(last), "RANDOM round to the last");
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].pick, Pick::Draw, "and back to RANDOM");
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].pick, Pick::Place(0));
        let page = press(&mut world, Asked { tab_next: true, ..default() });
        assert_eq!((page.row, page.column), (0, 1), "E: the team");
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].color, 0, "No Allegiance round to Blue");
        assert_eq!(press(&mut world, Asked { left: true, ..default() }).rows[0].color, NO_ALLEGIANCE);
        assert_eq!(press(&mut world, Asked { tab_prev: true, ..default() }).column, 0, "Q: the character");
        assert_eq!(press(&mut world, Asked { tab_prev: true, ..default() }).column, 2, "Q round to the difficulty");
        assert_eq!(press(&mut world, Asked { tab_next: true, ..default() }).column, 0, "E round to the character");
        press(&mut world, Asked { tab_prev: true, ..default() });
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].difficulty, Some(BotDifficulty::Hard), "STANDARD, unset, to HARD");
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].difficulty, Some(BotDifficulty::Brutal), "to BRUTAL");
        assert_eq!(press(&mut world, Asked { right: true, ..default() }).rows[0].difficulty, Some(BotDifficulty::Standard), "round to STANDARD");
        // (BOTS shows two: Down to BOT 2, round to BOT 1, and Up round to BOT 2; its own value changes, BOT 1's kept)
        assert_eq!(press(&mut world, Asked { down: true, ..default() }).row, 1);
        assert_eq!(press(&mut world, Asked { down: true, ..default() }).row, 0, "round from the last bot shown");
        assert_eq!(press(&mut world, Asked { up: true, ..default() }).row, 1, "and round from the first");
        let page = press(&mut world, Asked { left: true, ..default() });
        assert_eq!((page.rows[1].difficulty, page.rows[0].difficulty), (Some(BotDifficulty::Brutal), Some(BotDifficulty::Standard)), "round to BRUTAL");
        assert_eq!(page.rows[2], Default::default(), "a row BOTS doesn't show is untouched");
        let page = press(&mut world, Asked { back: true, ..default() });
        assert_eq!(world.resource::<Menu>().screen, Screen::Setup, "B: the rules page");
        assert_eq!(page.rows[0].pick, Pick::Place(0), "the rows kept");
        world.resource_mut::<Menu>().screen = Screen::Bots;
        press(&mut world, Asked { select: true, device: Some(Device::Hook(2)), ..default() });
        let menu = world.resource::<Menu>();
        assert_eq!(menu.screen, Screen::Members, "A: the join page");
        assert_eq!(menu.teams.seats[0].device, Some(Device::Hook(2)), "its first quadrant the pressing device's");
        assert!(menu.teams.seats[1..].iter().all(|s| !s.awake()));
    }

    /// The rules page's A opens the BOTS page only on the BOTS row of a local deathmatch with BOTS at 1
    /// or more (#874, `opens_bots`): not on another row, not with NONE, not on a host's page (no BOTS
    /// row), not in squad deathmatch (its page has two rows).
    #[test]
    fn only_the_bots_row_opens_the_bots_page() {
        let at = |row: usize, bots: usize| Setup { row, bots, ..default() };
        assert!(opens_bots(&at(BOTS_ROW, 3), 0, true));
        assert!(opens_bots(&at(BOTS_ROW, BOTS_MOST), 0, true));
        for row in 0..BOTS_ROW {
            assert!(!opens_bots(&at(row, 3), 0, true), "row {row}");
        }
        assert!(!opens_bots(&at(BOTS_ROW, 0), 0, true), "BOTS at NONE");
        assert!(!opens_bots(&at(BOTS_ROW, 3), 0, false), "a host's page has no BOTS row (#788)");
        assert!(!opens_bots(&at(BOTS_ROW, 3), 1, true), "squad deathmatch's page has two rows");
    }

    /// A click on the BOTS row (#874): the row is picked, and with bots the click is A; at NONE it is
    /// no press.
    #[test]
    fn a_click_on_the_bots_row_is_a_press_on_it() {
        use bevy::ecs::system::RunSystemOnce;
        let click = |world: &mut World| {
            let mut asked = Asked::default();
            let out = world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<super::super::Sfx>| {
                click_bots_row(&mut commands, &mut menu, &sfx, &mut asked, 4.0);
                (menu.setup.row, menu.setup.since, asked.select)
            }).expect("click_bots_row");
            out
        };
        let mut world = World::new();
        world.insert_resource(super::super::Sfx::default());
        world.insert_resource(Menu { kind: LEVEL_DEATHMATCH, setup: Setup { row: 0, bots: 2, ..default() }, ..default() });
        assert_eq!(click(&mut world), (BOTS_ROW, 4.0, true), "picked, then A");
        assert_eq!(click(&mut world), (BOTS_ROW, 4.0, true), "picked already: A");
        world.resource_mut::<Menu>().setup = Setup { row: 1, bots: 0, ..default() };
        assert_eq!(click(&mut world), (BOTS_ROW, 4.0, false), "NONE: picked, no A");
    }

    /// The BOTS page's mouse (#874): pointing at a value picks its bot and column and leaves the rows
    /// alone; a click picks it and steps it, back on its left arrow's room and on elsewhere; a row
    /// BOTS doesn't show takes nothing; the legends' clicks are A and B and their pointing nothing.
    #[test]
    fn the_bots_page_takes_the_mouse() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::match_rules::{BotDifficulty, Pick};
        let point = |world: &mut World, target: BotsTarget, click: bool| {
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<super::super::Sfx>| {
                let mut asked = Asked::default();
                bots_point(&mut commands, &mut menu, &sfx, None, target, click, &mut asked);
                (menu.bot_page, asked.select, asked.back)
            }).expect("bots_point")
        };
        let cell = |row, column, back| BotsTarget::Value { row, column, back };
        let mut world = World::new();
        world.insert_resource(Menu { screen: Screen::Bots, kind: LEVEL_DEATHMATCH, setup: Setup { bots: 2, ..default() }, ..default() });
        world.insert_resource(super::super::Sfx::default());
        assert!(!bots_still(world.resource::<Menu>(), cell(1, 2, false)));
        let (page, select, back) = point(&mut world, cell(1, 2, false), false);
        assert_eq!((page.row, page.column, select, back), (1, 2, false, false), "pointing picks");
        assert_eq!(page.rows, BotPage::default().rows, "and changes nothing");
        assert!(bots_still(world.resource::<Menu>(), cell(1, 2, true)), "picked already: nothing to do");
        // (no menus' data: the character list is Reloaded's fourteen)
        let last = DEATHMATCH.len() - 1;
        let (page, ..) = point(&mut world, cell(0, 0, true), true);
        assert_eq!((page.row, page.column, page.rows[0].pick), (0, 0, Pick::Place(last)), "the left arrow: back");
        assert_eq!(point(&mut world, cell(0, 0, false), true).0.rows[0].pick, Pick::Draw, "the value or the right arrow: on");
        assert_eq!(point(&mut world, cell(0, 1, true), true).0.rows[0].color, NO_ALLEGIANCE - 1, "No Allegiance back to Yellow");
        assert_eq!(point(&mut world, cell(1, 2, false), true).0.rows[1].difficulty, Some(BotDifficulty::Hard), "STANDARD on to HARD");
        assert_eq!(point(&mut world, cell(1, 2, true), true).0.rows[1].difficulty, Some(BotDifficulty::Standard));
        let before = world.resource::<Menu>().bot_page;
        let (page, ..) = point(&mut world, cell(2, 0, false), true);
        assert_eq!((page.row, page.column, page.rows), (before.row, before.column, before.rows), "BOT 3 isn't shown");
        for (target, a, b) in [(BotsTarget::Select, true, false), (BotsTarget::Back, false, true)] {
            assert!(bots_still(world.resource::<Menu>(), target));
            assert_eq!(point(&mut world, target, false).1, false);
            let (_, select, back) = point(&mut world, target, true);
            assert_eq!((select, back), (a, b), "{target:?}");
        }
    }

    /// The BOTS page's layout fits its words (#809): the columns side by side inside the panel (x 70 to
    /// 536, short of the picture's right band at 536.7), each value at 12 points with an
    /// arrow's room at both sides: every character a bot may play (Reloaded's fourteen here; the data's
    /// twenty are shorter, the longest Outcast Shaman), RANDOM, every team word and every difficulty
    /// word; the labels and heads at 14 points in their boxes, the help line in its box, and seven rows
    /// above it.
    #[test]
    fn the_bots_page_fits_its_words() {
        use crate::match_rules::{BotDifficulty, TEAM_COLORS};
        let fits = |words: &[String], width: f32, record: &fonts::Record, room: f32| {
            for w in words {
                assert!(record.measure(w) + 2.0 * room <= width, "{w} ({}) in {width}", record.measure(w));
            }
        };
        let characters: Vec<String> = DEATHMATCH.iter().map(|d| d.name().to_string())
            .chain(["Outcast Shaman", "Confed Marine", "Gunthar Ghent", OWN_RANDOM].map(String::from)).collect();
        let teams: Vec<String> = TEAM_COLORS.iter().map(|w| w.to_string()).collect();
        let levels: Vec<String> = BotDifficulty::ALL.iter().map(|d| d.label().to_string()).collect();
        let [character, team, level] = BOTS_COLUMNS;
        fits(&characters, character.1, &fonts::BODY12, ARROW_ROOM);
        fits(&teams, team.1, &fonts::BODY12, ARROW_ROOM);
        fits(&levels, level.1, &fonts::BODY12, ARROW_ROOM);
        assert_eq!(fonts::BODY12.measure("Edward Kingman"), 110.0, "the longest");
        for ((x, w), (_, head)) in BOTS_COLUMNS.into_iter().zip(S_BOTS_HEADS) {
            assert!(fonts::BODY14.measure(head) <= w, "{head}");
            assert!(x >= BOTS_LABEL.0 + BOTS_LABEL.1, "{head}: right of the labels");
        }
        assert!(BOTS_COLUMNS.windows(2).all(|c| c[0].0 + c[0].1 <= c[1].0), "side by side");
        assert!(BOTS_LABEL.0 >= 70.0 && level.0 + level.1 <= 536.0, "inside the panel");
        assert!(fonts::BODY14.measure(&format!("{OWN_BOT} {BOTS_MOST}")) <= BOTS_LABEL.1);
        assert!(fonts::BODY12.measure(OWN_BOTS_KEYS) <= BOTS_KEYS_SIZE.x);
        // (the rules page's help line under the BOTS row's description, #874: each two lines in their 456,
        // the help line below the description's and clear of the panel's bottom edge, y 376)
        assert_eq!(endmenu::lines(OWN_BOTS_ABOUT, 456.0, &fonts::BODY12).len(), 2);
        assert_eq!(endmenu::lines(OWN_BOTS_HELP, 456.0, &fonts::BODY12).len(), 2);
        let two = 2.0 * fonts::BODY12.height();
        assert!(two <= BOTS_HELP_DROP && 288.0 + BOTS_HELP_DROP + two <= 376.0);
        assert!(BOTS_HEAD_Y + BOTS_ROW_HIGH <= BOTS_TOP);
        assert!(BOTS_TOP + BOTS_PITCH * (BOTS_MOST - 1) as f32 + BOTS_ROW_HIGH <= BOTS_KEYS_AT.y, "seven rows above the help line");
        assert!(BOTS_KEYS_AT.y + BOTS_KEYS_SIZE.y <= 410.0, "the help line above the legends");
        assert_eq!((STYLE_BOT_LABEL, STYLE_BOT_HEAD, STYLE_BOT_VALUE, STYLE_ABOUT), (0xF043_0E46, 0x1ABB_17BC, 0xE6EA_FCD9, 0x1540_5823));
    }
}
