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
//! (the error sound at the ends), the select sound going on to the mode's panel.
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
//! join page); HOST SESSION runs the host's path (#788, play_host_menu.rs: SELECT PROFILE, Reloaded's
//! SESSION NAME, SELECT MISSION, the rules page without BOT SQUADS, SELECT SQUAD in squad deathmatch,
//! then WAITING FOR PEERS in the join page's place); JOIN SESSION opens the game's message box
//! (h_0ec41ef2, "Attention") with Reloaded's "not available yet" line, A alone, until joining lands
//! (#789). The panel opens on its first button (0x100d10: a menu opens on its first selectable item).
//!
//! The mouse works on the submenu and the panel as on the main menu and the campaign path's
//! screens: each button has an invisible target on its own box; pointing at it selects it, a click
//! selects and goes on. The box's A legend is a click target too.
//!
//! **The match's screens** (#420, #785), in the order the game's own do (a capture of its SQUAD
//! DEATHMATCH flow, docs/menu.md): SELECT MISSION first (the map), then the mode's rules page,
//! then SELECT SQUAD (two teams, each assigned one of the game's squad deathmatch squads: Brute
//! Force, Ferguson Platoon and the rest), then JOIN SQUAD DEATHMATCH (the team the player joins and
//! the member of that squad they play).
//!  * The rules page (#785) is the game's DEATHMATCH RULES (h_f7b53d0d) or SQUAD DEATHMATCH RULES
//!    (h_ff959b89), drawn from its record: the panel (h_e462c760), the typed title, the rule line,
//!    SCORE LIMIT: and TIME LIMIT: (right-aligned in their boxes, the selected one in its style's
//!    selected colour with its echo), each with its value spinner beside it (the value centred, the
//!    selected row's between the spinner's arrows) and its description under them, and the legends.
//!    The values are the game's (FUN_000efe40, FUN_000eff50: below); Left / Right step them and hold
//!    at the ends, as the game's do. DEATHMATCH RULES has Reloaded's own third row, **BOT SQUADS:**
//!    (NONE, 1 to 3, 1 by default; the product owner's D4 and their call on #785), made from TIME
//!    LIMIT's items 40 lower, handed to `Rules::bots`: the squads of bots play_bots.rs puts up
//!    against the player, so one player with bots may start (the game needs two players).
//!  * SELECT SQUAD and the join page are still Reloaded's own drawing of the game's pages (#420): the
//!    game's words where the string table has them, drawn as the submenu is (CAMPAIGN TYPE's panel,
//!    an outlined typed title, the menu's fonts and colours), each row's label left and its value
//!    right, the selected row in the menu's selected colour.
//! Up / Down move between rows, Left / Right change the row's value, A goes on and B back; the
//! choices are kept in the `Menu` across screens, and `start_loading` hands them to the match as
//! `match_rules::Rules` (play_match.rs runs them, play_bots.rs puts the other team and the bots up).
//!
//! The squads come from the game's own list (game-options' `<squad>` entries, the five the game
//! offers, then Reloaded's own four (character_class::SQUADS); a member is one of a squad's
//! four (game-options' character names), and the member the player picks is the squad slot they
//! play (`Rules::character`), the other three their squadmates. The other team is a squad of
//! `Player`s on the team table's TEAM1, set to fight (play_bots.rs).
//!
//! Test hooks: play_menu.rs's BF_MENU_SCREEN=multiplayer with BF_MENU_PICK=<0|1> shows the submenu
//! on that entry, `dm_type` and `sdm_type` the mode's panel on its button BF_MENU_PICK (0 the local
//! match, 1 HOST SESSION, 2 JOIN SESSION), and `setup`, `teams` and `members` those screens;
//! BF_MENU_PRESS drives them (with BF_CAPTURE: menu_NNN.png).

use std::collections::HashMap;

use bevy::prelude::*;
use bf_viewer::bf::character::{LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuItem};

use super::super::mission::endmenu;
use super::super::profiles::Profiles;
use super::campaign::{self, CampaignMenus};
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
const STYLE_ABOUT: u32 = 0x1540_5823;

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
    panel: u32,
    rules: u32,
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

/// The submenu's menu, made of CAMPAIGN TYPE's (`base`): its items but for the buttons past the
/// first `MODES.len()` and their descriptions, and the group headings (STYLE_HEADING); the kept
/// buttons say the modes' words and their descriptions the modes' texts. Everything else of an
/// item (place, size, style, animations, buddies) is CAMPAIGN TYPE's.
fn derive(base: &GameMenu) -> GameMenu {
    let buddies: Vec<&Vec<u32>> = base.items.iter().filter_map(|i| match &i.kind {
        ItemKind::Button { buddies, .. } => Some(buddies),
        _ => None,
    }).collect();
    // (a button's description is its first buddy)
    let kept: Vec<u32> = buddies.iter().take(MODES.len()).filter_map(|b| b.first().copied()).collect();
    let dropped: Vec<u32> = buddies.iter().skip(MODES.len()).flat_map(|b| b.iter().copied()).collect();
    let mut button = 0;
    let mut items = vec![];
    for item in &base.items {
        let mut item = item.clone();
        match &mut item.kind {
            ItemKind::Button { text, .. } => {
                let Some(mode) = MODES.get(button) else { continue };
                button += 1;
                *text = mode.word;
            }
            ItemKind::Text(id) => {
                if let Some(k) = kept.iter().position(|&n| n == item.name) {
                    *id = MODES[k].about;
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
fn legends(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu) {
    for item in &menu.items {
        if let ItemKind::Legend { button, label } = item.kind {
            campaign::legend(commands, screen, cm, strings, menu.at, item, button, label, true);
        }
    }
}

/// The submenu takes the frame's presses: up and down move the selection (the error sound at the
/// ends, as CAMPAIGN TYPE's), A goes on to the mode's panel on its first button with the select
/// sound (its title's letters click as they type: campaign::animate), B goes back to the main menu
/// on MULTIPLAYER (no sound: the main menu plays its opening ones).
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx) {
    let mut pick = menu.multi.min(MODES.len() - 1);
    if campaign::step_pick(commands, sfx, &mut pick, MODES.len(), asked) {
        menu.multi = pick;
    } else if asked.select {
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
/// The message box's line for JOIN SESSION, Reloaded's own until joining lands (#789).
const OWN_JOIN_BOX: &str = "Joining a network session isn't available yet.";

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

/// The mode's panel takes the frame's presses: Up / Down move between its three buttons (the error
/// sound at the ends); A on the local match goes on to SELECT MISSION for the mode with the select
/// and open sounds (the error sound if the level list has none of its maps), on HOST SESSION to the
/// host's path (#788, play_host_menu.rs `open`: SELECT PROFILE on the profile in force, with the
/// select sound; the error sound without the campaign path's menus), on JOIN SESSION opens the "not
/// available yet" box with the select sound; B goes back to the submenu on the mode.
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
            menu.screen = Screen::MatchTypeBox;
            play(commands, sfx, SND_SELECT);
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

/// JOIN SESSION's box (HOST SESSION has its own path since #788): the game's message box h_0ec41ef2
/// alone over the background, as the campaign path's are (play_campaign_menus.rs
/// `message_box_words`): "Attention", Reloaded's "not available yet" line, A "Accept" alone.
pub fn build_box(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>) {
    let Some(menu) = cm.menus.menus.get(&super::options::M_MESSAGE_BOX) else {
        eprintln!("menu: game-options has no message box (h_{:08x})", super::options::M_MESSAGE_BOX);
        return;
    };
    campaign::message_box_words(commands, screen, cm, strings, menu, OWN_JOIN_BOX, false);
}

/// The box takes A (or START, which the front end makes A) back to the panel, on the button that
/// opened it, with the select sound, as the campaign path's refusals do (play_campaign_menus.rs
/// `box_input`); B does nothing there either: the box has A alone.
pub fn box_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx) {
    if asked.select {
        menu.screen = Screen::MatchType;
        play(commands, sfx, SND_SELECT);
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
const I_RULE_LINE: u32 = 0xFDFB_E3CD;
/// SCORE LIMIT's button (h_1545bf52, at (70, 160) on both pages).
const I_SCORE_BUTTON: u32 = 0x1545_BF52;
/// TIME LIMIT's button, spinner and description (h_0b0417b5 at (70, 200), h_f62780e7 at (320, 200),
/// h_f4057fd3 at (74, 288)): Reloaded's BOT SQUADS row is made of copies of them (`with_bots`).
const I_TIME_BUTTON: u32 = 0x0B04_17B5;
const I_TIME_SPINNER: u32 = 0xF627_80E7;
const I_TIME_ABOUT: u32 = 0xF405_7FD3;
/// The pitch of the rules pages' rows where the record doesn't give both: SCORE LIMIT's button at
/// y 160, TIME LIMIT's at 200 (`with_bots` measures it from the record).
const ROW_PITCH: f32 = 40.0;
/// The game's NO LIMIT (h_0e5c5893): SCORE LIMIT's first value (FUN_000efe40).
const S_NO_LIMIT: u32 = 0x0E5C_5893;
/// Reloaded's BOT SQUADS row (the product owner's D4; #420 first had one): its label, in the style
/// of the game's "SCORE LIMIT:" and "TIME LIMIT:".
const OWN_BOTS: &str = "BOT SQUADS:";
/// BOT SQUADS' description, Reloaded's own, in the description box the other rows' share (two
/// spaces between sentences, as the game's descriptions have them).
const OWN_BOTS_ABOUT: &str = "Add squads of bots to the match.  Each squad of four fights you and every other squad.";
/// BOT SQUADS' first value: no bots.
const OWN_NONE: &str = "NONE";
/// The ids of Reloaded's own words on the BOT SQUADS row (hashes of the words: the string table
/// hasn't them), which `setup_word` gives back as the words.
const S_OWN_BOTS: u32 = h(OWN_BOTS);
const S_OWN_BOTS_ABOUT: u32 = h(OWN_BOTS_ABOUT);
/// The names of BOT SQUADS' button, spinner and description items (Reloaded's own, hashes of these
/// names).
const I_BOTS_BUTTON: u32 = h("reloaded bot squads button");
const I_BOTS_SPINNER: u32 = h("reloaded bot squads spinner");
const I_BOTS_ABOUT: u32 = h("reloaded bot squads description");
/// TIME LIMIT's values in minutes (FUN_000eff50, the spinner's fill as the page opens): 5 to 60 in
/// fives, each "%d:00"; it has no NO LIMIT.
const TIMES: [u32; 12] = [5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60];
/// SCORE LIMIT's highest value (FUN_000efe40): 50 in deathmatch, 15 when the session's mode is
/// squad deathmatch (h_efb18d28).
const SCORE_MOST: [u32; 2] = [50, 15];
/// The most bot squads BOT SQUADS offers: as many as play_bots.rs can put up (one a bot team).
const BOTS_MOST: usize = crate::play_bots::SQUADS_MAX;
/// BOT SQUADS' value as the front end starts: one squad, so a deathmatch started from the front end
/// has someone to fight unless the row is set to NONE (the product owner's call on #785).
const BOTS_DEFAULT: usize = 1;

/// SCORE LIMIT's values in `mode` (FUN_000efe40): NO LIMIT (0), then 5 to SCORE_MOST in fives.
fn scores(mode: usize) -> Vec<u32> {
    std::iter::once(0).chain((5..=SCORE_MOST[mode.min(1)]).step_by(5)).collect()
}

/// The rules page's choices, kept in the `Menu` across screens: the row the keys are on and each
/// row's value, as the game keeps them in the session's match rules (session+0x5a8, the session's
/// vtable +0x1e4: +0 the score limit, +4 the time limit's minutes, which the spinners' change
/// handlers FUN_000efcd0 / FUN_000efd40 write and their fills read back to select by value).
/// `Default` is the game's for the limits: the session starts them at 0 (FUN_00079e70), which shows
/// NO LIMIT and, 0 being no time value, the time spinner's first, 5:00; BOT SQUADS starts at
/// BOTS_DEFAULT, one squad.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Setup {
    /// the row the keys are on: 0 SCORE LIMIT, 1 TIME LIMIT, 2 BOT SQUADS (deathmatch's)
    pub row: usize,
    /// SCORE LIMIT's value: 0 NO LIMIT, else kills (points in squad deathmatch)
    pub score: u32,
    /// TIME LIMIT's minutes (0: none set, shown and played as the first value, 5:00)
    pub time: u32,
    /// BOT SQUADS: how many (0 NONE)
    pub bots: usize,
    /// when the row was selected (the menu's clock, play_menu.rs `menu_clock`): its label's echo
    /// runs from then, or from when the page opened, whichever is later; a value's change doesn't
    /// start it again (the button stays selected)
    pub since: f32,
}

impl Default for Setup {
    /// The page as the front end starts it (see `Setup`): the first row, NO LIMIT, 5:00, one bot
    /// squad.
    fn default() -> Self {
        Setup { row: 0, score: 0, time: 0, bots: BOTS_DEFAULT, since: 0.0 }
    }
}

impl Setup {
    /// The rows of `mode`'s rules page: SCORE LIMIT and TIME LIMIT, and in deathmatch BOT SQUADS.
    pub fn rows(mode: usize) -> usize {
        if mode == 0 { 3 } else { 2 }
    }

    /// SCORE LIMIT's place in `mode`'s values: the one equal to `score`, or the first when none is
    /// (FUN_000efe40 selects by value: a deathmatch's 50 isn't a squad deathmatch value).
    fn score_at(&self, mode: usize) -> usize {
        scores(mode).iter().position(|&v| v == self.score).unwrap_or(0)
    }

    /// TIME LIMIT's place in TIMES: the one equal to `time`, or the first (FUN_000eff50).
    fn time_at(&self) -> usize {
        TIMES.iter().position(|&m| m == self.time).unwrap_or(0)
    }

    /// Row `row`'s value as its spinner says it: the game's NO LIMIT or a number; a time as m:00
    /// (the game's "%d:00"); BOT SQUADS' NONE or a number.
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

    /// The limits and bot squads a map started from `mode`'s page plays by (play_match.rs,
    /// play_bots.rs), what the spinners show; the squads and the member are the squad pages'
    /// (play_menu.rs `Menu::rules`). Squad deathmatch has no bot squads: its other team is the AI
    /// squad. `bots` is whether the page offered BOT SQUADS (`shown_rows`): off on a host's page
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
                self.bots = next;
            }
        }
        true
    }
}

/// A word of the rules pages: Reloaded's own on BOT SQUADS' row (its ids are hashes of the words),
/// the string table's for the rest.
fn setup_word(strings: &HashMap<u32, String>, id: u32) -> String {
    match id {
        S_OWN_BOTS => OWN_BOTS.to_string(),
        S_OWN_BOTS_ABOUT => OWN_BOTS_ABOUT.to_string(),
        _ => campaign::string(strings, id),
    }
}

/// DEATHMATCH RULES with Reloaded's BOT SQUADS row under TIME LIMIT (D4): copies of TIME LIMIT's
/// button and spinner a row lower (the record's pitch, SCORE LIMIT's button to TIME LIMIT's), and of
/// its description in its place, each named and worded as Reloaded's own (`setup_word`); every
/// other part (size, style, animations) is TIME LIMIT's. Each copy follows its original, so the
/// button is the page's third.
fn with_bots(base: &GameMenu) -> GameMenu {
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
                    *buddies = vec![I_BOTS_SPINNER, I_BOTS_ABOUT];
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
    }
    GameMenu { items, ..base.clone() }
}

/// The rules page's rows' spinners, in its buttons' order: each button's buddy that is a spinner
/// (its first buddy in the data; None where a button has none).
fn spinners(menu: &GameMenu) -> Vec<Option<&MenuItem>> {
    menu.items.iter().filter_map(|b| match &b.kind {
        ItemKind::Button { buddies, .. } => Some(buddies),
        _ => None,
    }).map(|buddies| buddies.iter().find_map(|n| menu.items.iter().find(|i| i.name == *n && matches!(i.kind, ItemKind::Other(SPINNER)))))
        .collect()
}

/// The rows of `mode`'s rules page as it is shown: `Setup::rows`', but for a deathmatch's BOT SQUADS
/// when `bots` is off (a host's page, #788: the product owner's D4 adds bot squads to a local match
/// only, and the game's own DEATHMATCH RULES has SCORE LIMIT and TIME LIMIT).
fn shown_rows(mode: usize, bots: bool) -> usize {
    if bots { Setup::rows(mode) } else { Setup::rows(mode).min(2) }
}

/// Draw `mode`'s rules page (see the module notes) from its record (DEATHMATCH RULES with BOT
/// SQUADS, `with_bots`, but on a host's page: `bots` off, #788): the panel, the buttons (their labels,
/// the selected one in its style's selected colour with its echo, born at `echo_from`), the typed
/// title and the selected row's description (`campaign::texts`), the rule line in its normal colour,
/// each row's spinner with its value (the selected row's between its arrows) and the legends; the
/// first button's slide sound when it has just `opened`.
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
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, &menu, menu.at, &none, None);
    let hidden = campaign::buttons_worded(commands, screen, cm, &menu, row, echo_from, &|id| setup_word(strings, id));
    let filled = |name: u32| -> Option<Option<String>> {
        match menu.items.iter().find(|i| i.name == name)?.kind {
            // (the rule line: below, in its normal colour)
            ItemKind::Text(_) if name == I_RULE_LINE => Some(None),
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
    legends(commands, screen, cm, strings, &menu);
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first button's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// The rules page takes the frame's presses (see the module notes): Up / Down the row (the error
/// sound at the ends; `now`, the menu's clock, starts the row's echo), Left / Right its value (held
/// at the ends, the change sound only when it moved), A on to SELECT SQUAD in squad deathmatch or
/// the join page in deathmatch (a host's deathmatch WAITING FOR PEERS, #788; the error sound if the
/// mode has no map) and B back to SELECT MISSION, with no sound of its own. A host's DEATHMATCH
/// RULES has no BOT SQUADS row (`shown_rows`).
pub fn setup_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, now: f32) {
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
            // (deathmatch has no squads to pick: its join page's one character is the pick; a host's
            // waits for its peers there, #788)
            if !(menu.kind == LEVEL_DEATHMATCH && super::host::peers_instead(menu, super::host::Mode::Deathmatch)) {
                menu.screen = if menu.kind == LEVEL_DEATHMATCH { Screen::Members } else { Screen::Teams };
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

/// The heading font's capital height a title needs to fit the panel (the game's own titles are
/// smaller where they're long: JOIN SQUAD DEATHMATCH is the longest of these).
fn title_cap(font: &super::AtlasFont, word: &str) -> f32 {
    let w = font.width(word, font.cap);
    if w > 560.0 {
        font.cap * 560.0 / w
    } else {
        font.cap
    }
}

/// The game's own words of the squad pages (string-table ids, from the SQUAD DEATHMATCH sequence of
/// a capture of the game: see docs/menu.md).
const S_SELECT_SQUAD: u32 = 0xE8FD_0364; // "SELECT SQUAD"
const S_JOIN_SQUAD: u32 = 0xEE68_F808; // "JOIN SQUAD DEATHMATCH"
const S_JOIN_DM: u32 = 0x189B_ABE2; // "JOIN DEATHMATCH"
const S_SELECT_PROFILE: u32 = 0xE24A_4C5A; // "Select Profile"
const S_SELECT_TEAM: u32 = 0xFF2C_953C; // "Select Team"
const S_SELECT_CHARACTER: u32 = 0xEB9E_AE95; // "Select Character"
const S_DEFAULT: u32 = 0x0A6D_E845; // "DEFAULT"
const S_VS: u32 = 0x109C_A2FD; // "VS"
const S_READY: u32 = 0xE74A_AC22; // "Controller %d is ready!\nPress START to begin!"

// ---- SELECT SQUAD and SELECT MEMBER (#420, the demo's) ----

/// A squad the front end's squad page offers, as the game data has it (#420, play_menu.rs
/// `gather`): its name, the names of its four members (in the game's own order, the order their
/// types go in when a map starts: play_bots.rs `team_types`) — game-options' five squad
/// deathmatch squads, then Reloaded's four (character_class::SQUADS) — and its portrait's texture
/// (`GameSquad::image`, or the Kingman Posse's cut picture).
pub struct SquadData {
    pub name: String,
    pub members: Vec<String>,
    pub picture: Option<super::Rgba>,
}

/// A squad as the page draws it (play_menu.rs `install`): `SquadData` with its portrait an image,
/// at its size in the page's picture box.
pub struct SquadRow {
    pub name: String,
    pub members: Vec<String>,
    pub picture: Option<Handle<Image>>,
    pub picture_size: Vec2,
}

/// The box a squad's portrait fits in on the 640 x 480 page: the panel's right-hand column, one
/// picture on each team's row (the game's stand there at about 86 x 105: four members together).
pub const SQUAD_PICTURE: Vec2 = Vec2::new(132.0, 100.0);
/// The pictures' column's centre across the page (the game's: 380 to 466).
const SQUAD_PICTURE_X: f32 = 423.0;

/// The four characters the front end offers, in the demo's CHARACTERS order (play.rs: Brutus,
/// Flint, Hawk and Tex): a deathmatch's single pick names them so, and they are the squad page's
/// fallback where a squad's members aren't in the data. The index is the squad slot the player
/// controls (`Rules::character`).
pub const CHARACTERS: [&str; 4] = ["Brutus", "Flint", "Hawk", "Tex"];
/// The squad page's rows: the player's team (team 0's squad) and the other's, the game's words.
pub const TEAM_ROWS: [&str; 2] = ["Team 1", "Team 2"];
/// The squad page's rows' tops, under the title (VS between them), roomy enough for a picture on
/// each row between them (the game's lines are at 191 and 269 on its 640 x 480 screen).
const TEAM_ROW_Y: [f32; 2] = [185.0, 295.0];
/// JOIN SQUAD DEATHMATCH's rows' tops (Select Team, Select Character).
const JOIN_ROW_Y: [f32; 2] = [196.0, 240.0];

/// The squad page's choices, kept in the `Menu` across screens: the row the keys are on, the squad
/// each team plays as (a place in the menu's squad list, play_menu.rs `Assets2::squads`), the team
/// the player joins (0 or 1: the join page's Select Team) and the member of that team's squad they
/// play as (3, Tex, the campaign's start character).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Teams {
    pub row: usize,
    pub squads: [usize; 2],
    pub team: usize,
    pub member: usize,
}

impl Default for Teams {
    fn default() -> Self {
        Teams { row: 0, squads: [0, 1], team: 0, member: 3 }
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
        self.squad(self.mine(), squads).map_or(&[], |s| s.members.as_slice())
    }

    /// The member the keys are on (`member`, held to the player's squad's members).
    pub fn picked(&self, squads: &[SquadRow]) -> usize {
        self.member % self.members(squads).len().max(1)
    }

    /// The picks held to the squad list (`BF_MENU_GO`, a list of one).
    fn resolve(&mut self, squads: &[SquadRow]) {
        let n = squads.len().max(1);
        self.squads = [self.squads[0] % n, self.squads[1] % n];
        self.team %= 2;
        self.member = self.picked(squads);
    }
}

/// The panel the demo's screens are drawn on (the menu's pieces at their places, alpha 180).
fn panel(commands: &mut Commands, screen: Entity, assets: &Assets2) {
    let at = |x: f32, y: f32| Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() };
    for (picture, place, size) in &assets.panel {
        commands.spawn((ImageNode { flip_y: true, ..ImageNode::new(picture.clone()) }, super::Tint::new(Color::WHITE.with_alpha(super::PANEL_ALPHA)),
                        Node { width: Val::Px(size.x), height: Val::Px(size.y), ..at(place.x, place.y) }, ChildOf(screen)));
    }
}

/// Draw SELECT SQUAD as the game's page (see the module notes): the panel and its typed title (the
/// game's word), TEAM 1 and TEAM 2 with their squads' names between arrows (on the selected row),
/// VS between them, their squads' portraits (the game's `<squad>` pictures, each team's in the
/// panel's right-hand column) and the keys' line. Their locks aren't drawn: the game's are only
/// for a squad another player has.
pub fn build_teams(commands: &mut Commands, screen: Entity, assets: &Assets2, strings: &HashMap<u32, String>, teams: &Teams,
                   sfx: &Sfx, opened: bool) {
    let at = |x: f32, y: f32| Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() };
    panel(commands, screen, assets);
    let cap = assets.font.cap;
    let title_word = word(strings, S_SELECT_SQUAD, "SELECT SQUAD");
    let title = assets.font.text(commands, &title_word, title_cap(&assets.font, &title_word),
                                 super::Look { color: super::ABOUT, outline: None, typed: true }, false,
                                 at(90.0, 50.0 + (38.0 - assets.font.height("A", cap)) * 0.5));
    commands.entity(title).insert(ChildOf(screen));
    for row in 0..TEAM_ROWS.len() {
        let on = row == teams.row % TEAM_ROWS.len();
        let colour = if on { super::SELECTED } else { super::TEAL };
        // (the team's word small at the left, as the game has it; the squad's name between the
        // arrows the game puts round the selected one)
        let label = assets.body.text(commands, TEAM_ROWS[row], super::BODY_CAP, super::Look::outlined(colour), false,
                                     at(161.0, TEAM_ROW_Y[row]));
        commands.entity(label).insert(ChildOf(screen));
        let value = teams.value(row, &assets.squads);
        let w = assets.body.width(&value, super::BODY_CAP);
        let x = 292.0 - w * 0.5;
        let name = assets.body.text(commands, &value, super::BODY_CAP, super::Look::outlined(colour), false, at(x, TEAM_ROW_Y[row]));
        commands.entity(name).insert(ChildOf(screen));
        if on {
            let left = assets.body.text(commands, "<", super::BODY_CAP, super::Look::outlined(colour), true, at(x - 30.0, TEAM_ROW_Y[row]));
            commands.entity(left).insert(ChildOf(screen));
            let right = assets.body.text(commands, ">", super::BODY_CAP, super::Look::outlined(colour), true, at(x + w + 12.0, TEAM_ROW_Y[row]));
            commands.entity(right).insert(ChildOf(screen));
        }
        // (the squad's portrait, the game's: its four members together, in the panel's right-hand
        // column, centred on the team's own row)
        if let Some(squad) = teams.squad(row, &assets.squads) {
            if let Some(picture) = &squad.picture {
                let p = squad.picture_size;
                let top = TEAM_ROW_Y[row] + 4.0 - p.y * 0.5;
                commands.spawn((ImageNode { flip_y: true, ..ImageNode::new(picture.clone()) }, super::Tint::new(Color::WHITE),
                                Node { width: Val::Px(p.x), height: Val::Px(p.y), ..at(SQUAD_PICTURE_X - p.x * 0.5, top) },
                                ChildOf(screen)));
            }
        }
    }
    let vs = word(strings, S_VS, "VS");
    let w = assets.font.width(&vs, cap);
    let vs = assets.font.text(commands, &vs, cap, super::Look::outlined(super::ABOUT), true, at(super::SCREEN.x * 0.5 - w * 0.5, 229.0));
    commands.entity(vs).insert(ChildOf(screen));
    let keys = assets.body.text(commands, "Left / Right change    Enter NEXT    Backspace BACK", super::BODY_CAP,
                                super::Look::outlined(super::ABOUT), false, at(96.0, 402.0));
    commands.entity(keys).insert(ChildOf(screen));
    if opened {
        play(commands, sfx, SND_SLIDE);
    }
}

/// Draw JOIN SQUAD DEATHMATCH, the game's join page for the one player the demo has (see the module
/// notes): the panel and its typed title, the profile line (Select Profile DEFAULT), Select Team
/// (which of the two squads you play in, with its team's number) and Select Character (one of that
/// squad's four; arrows on the selected row, as the game's quadrant has), the game's "ready" line
/// and the keys' line. A deathmatch's page (`squad`: false) has Select Character alone, one of the
/// four characters: its mode has no squads.
pub fn build_join(commands: &mut Commands, screen: Entity, assets: &Assets2, strings: &HashMap<u32, String>, teams: &Teams,
                  squad: bool, sfx: &Sfx, opened: bool) {
    let at = |x: f32, y: f32| Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() };
    panel(commands, screen, assets);
    let cap = assets.font.cap;
    // (the game's own word for each mode's join page)
    let (title_id, title_fallback) = if squad { (S_JOIN_SQUAD, "JOIN SQUAD DEATHMATCH") } else { (S_JOIN_DM, "JOIN DEATHMATCH") };
    let title_word = word(strings, title_id, title_fallback);
    let title = assets.font.text(commands, &title_word, title_cap(&assets.font, &title_word),
                                 super::Look { color: super::ABOUT, outline: None, typed: true }, false,
                                 at(90.0, 50.0 + (38.0 - assets.font.height("A", cap)) * 0.5));
    commands.entity(title).insert(ChildOf(screen));
    let profile = format!("{}  {}", word(strings, S_SELECT_PROFILE, "Select Profile"), word(strings, S_DEFAULT, "DEFAULT"));
    let line = assets.body.text(commands, &profile, super::BODY_CAP, super::Look::outlined(super::ABOUT), false, at(96.0, 140.0));
    commands.entity(line).insert(ChildOf(screen));
    // (the picks: the team you join, then a member of its squad; a deathmatch's one character)
    let picks: Vec<(String, String)> = if squad {
        let picked = teams.picked(&assets.squads);
        let member = teams.members(&assets.squads).get(picked).cloned()
            .unwrap_or_else(|| CHARACTERS[picked % CHARACTERS.len()].to_string());
        vec![(word(strings, S_SELECT_TEAM, "Select Team"), format!("{} ({})", teams.value(teams.mine(), &assets.squads), teams.mine() + 1)),
             (word(strings, S_SELECT_CHARACTER, "Select Character"), member)]
    } else {
        vec![(word(strings, S_SELECT_CHARACTER, "Select Character"), CHARACTERS[teams.member % CHARACTERS.len()].to_string())]
    };
    let rows = picks.len();
    for (row, (label, value)) in picks.into_iter().enumerate() {
        let on = row == teams.row % rows;
        let colour = if on { super::SELECTED } else { super::TEAL };
        // (the game's quadrant draws these small, in the body font: the team's number's brackets
        // aren't in the heading font's set either)
        let label = assets.body.text(commands, &label, super::BODY_CAP, super::Look::outlined(colour), false,
                                     at(96.0, JOIN_ROW_Y[row] + 6.0));
        commands.entity(label).insert(ChildOf(screen));
        let w = assets.body.width(&value, super::BODY_CAP);
        let shown = assets.body.text(commands, &value, super::BODY_CAP, super::Look::outlined(colour), false,
                                     at(508.0 - w, JOIN_ROW_Y[row] + 6.0));
        commands.entity(shown).insert(ChildOf(screen));
        if on {
            let left = assets.body.text(commands, "<", super::BODY_CAP, super::Look::outlined(colour), false, at(508.0 - w - 30.0, JOIN_ROW_Y[row] + 6.0));
            commands.entity(left).insert(ChildOf(screen));
            let right = assets.body.text(commands, ">", super::BODY_CAP, super::Look::outlined(colour), false, at(516.0, JOIN_ROW_Y[row] + 6.0));
            commands.entity(right).insert(ChildOf(screen));
        }
    }
    let ready = word(strings, S_READY, "Controller 1 is ready! Press START to begin!").replace("%d", "1").replace('\n', " ");
    let line = assets.body.text(commands, &ready, super::BODY_CAP, super::Look::outlined(super::ABOUT), false, at(96.0, 352.0));
    commands.entity(line).insert(ChildOf(screen));
    let keys = assets.body.text(commands, "Left / Right change    Enter START    Backspace BACK", super::BODY_CAP,
                                super::Look::outlined(super::ABOUT), false, at(96.0, 402.0));
    commands.entity(keys).insert(ChildOf(screen));
    if opened {
        play(commands, sfx, SND_SLIDE);
    }
}

/// SELECT SQUAD takes the frame's presses: Up / Down the row (the error sound at the ends),
/// Left / Right the row's squad (round the list: the game's five, then Reloaded's four), A on to
/// SELECT MEMBER (a host's WAITING FOR PEERS, #788: the game's h_ef2b9292 has it after SELECT SQUAD),
/// B back to the rules page.
pub fn teams_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2) {
    let step = |v: usize, d: isize, n: usize| ((v as isize + d).rem_euclid(n as isize)) as usize;
    let mut t = menu.teams;
    t.resolve(&assets.squads);
    if asked.up || asked.down {
        let to = if asked.up { t.row.checked_sub(1) } else { Some(t.row + 1).filter(|&r| r < TEAM_ROWS.len()) };
        match to {
            Some(r) => {
                t.row = r;
                play(commands, sfx, SND_MOVE);
            }
            None => play(commands, sfx, SND_ERROR),
        }
    } else if asked.left || asked.right {
        let n = assets.squads.len();
        if n == 0 {
            play(commands, sfx, SND_ERROR);
        } else {
            let d = if asked.left { -1 } else { 1 };
            let row = t.row % TEAM_ROWS.len();
            t.squads[row] = step(t.squads[row], d, n);
            play(commands, sfx, SND_CHANGE);
        }
    } else if asked.select {
        if assets.squads.is_empty() {
            play(commands, sfx, SND_ERROR);
        } else {
            play(commands, sfx, SND_SELECT);
            play(commands, sfx, SND_OPEN);
            if !super::host::peers_instead(menu, super::host::Mode::SquadDeathmatch) {
                menu.screen = Screen::Members;
            }
        }
    } else if asked.back {
        menu.screen = Screen::Setup;
    }
    menu.teams = t;
}

/// JOIN SQUAD DEATHMATCH takes the frame's presses: Up / Down the pick (Select Team, Select
/// Character; the error sound at the ends), Left / Right its value (the team you join, round the
/// two, or your squad's four members), A starts the map picked on SELECT MISSION with the rules
/// the screens set (play_menu.rs `start_loading`), B back to SELECT SQUAD.
pub fn join_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2,
                  next: &mut NextState<super::super::AppState>, squad: bool) {
    let step = |v: usize, d: isize, n: usize| ((v as isize + d).rem_euclid(n as isize)) as usize;
    let mut t = menu.teams;
    t.resolve(&assets.squads);
    let rows = if squad { 2 } else { 1 };
    if asked.up || asked.down {
        let to = if asked.up { t.row.checked_sub(1) } else { Some(t.row + 1).filter(|&r| r < rows) };
        match to {
            Some(r) => {
                t.row = r;
                play(commands, sfx, SND_MOVE);
            }
            None => play(commands, sfx, SND_ERROR),
        }
    } else if asked.left || asked.right {
        let d = if asked.left { -1 } else { 1 };
        if !squad {
            // (deathmatch: the character alone)
            t.member = step(t.member % CHARACTERS.len(), d, CHARACTERS.len());
            play(commands, sfx, SND_CHANGE);
        } else if t.row == 0 {
            // (the team you join: the other team's squad becomes the enemy)
            t.team = step(t.mine(), d, 2);
            t.member = t.picked(&assets.squads);
            play(commands, sfx, SND_CHANGE);
        } else if t.members(&assets.squads).is_empty() {
            play(commands, sfx, SND_ERROR);
        } else {
            let n = t.members(&assets.squads).len();
            t.member = step(t.picked(&assets.squads), d, n);
            play(commands, sfx, SND_CHANGE);
        }
    } else if asked.select {
        let kind = menu.kind;
        let maps = assets.maps.get(&kind);
        let at = menu.pick.get(&kind).copied().unwrap_or(0) % maps.map_or(1, |m| m.len().max(1));
        match maps.and_then(|m| m.get(at)) {
            Some(m) => {
                let (file, solo) = (m.file.clone(), kind == LEVEL_DEATHMATCH);
                play(commands, sfx, SND_SELECT);
                play(commands, sfx, SND_OPEN);
                menu.teams = t;
                super::start_loading(commands, menu, next, &file, solo, false);
                return;
            }
            None => play(commands, sfx, SND_ERROR),
        }
    } else if asked.back {
        // (a deathmatch came straight from its rules page: it has no squad page behind it)
        menu.screen = if squad { Screen::Teams } else { Screen::Setup };
    }
    menu.teams = t;
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The derived menu keeps CAMPAIGN TYPE's first two buttons, in their places (not moved up
    /// into the first heading's), as DEATHMATCH and SQUAD DEATHMATCH with their descriptions, and
    /// the title, the panel and the legends; the other three buttons, their descriptions and both
    /// heading bands (SINGLE XBOX CONSOLE and SYSTEM LINK) go.
    #[test]
    fn derives_from_campaign_type() {
        let base = campaign_type();
        let menu = derive(&base);
        let buttons: Vec<_> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
        assert_eq!(buttons.len(), 2);
        assert_eq!((buttons[0].name, buttons[1].name), (0x02B3_42D3, 0x0024_5356));
        assert_eq!((buttons[0].at, buttons[1].at), (base.items[0].at, base.items[1].at));
        let words: Vec<u32> = buttons.iter().map(|b| match &b.kind { ItemKind::Button { text, .. } => *text, _ => 0 }).collect();
        assert_eq!(words, [S_DEATHMATCH, S_SQUAD_DEATHMATCH]);
        let about = |name: u32| menu.items.iter().find(|i| i.name == name).map(|i| match i.kind { ItemKind::Text(id) => id, _ => 0 });
        assert_eq!(about(0xEA3D_AF3C), Some(S_DEATHMATCH_ABOUT));
        assert_eq!(about(0xF4A5_6B36), Some(S_SQUAD_DEATHMATCH_ABOUT));
        for gone in [0x1632_AC3F, 0x1412_FA83, 0x0744_F955, 0x1CC9_F852, 0x0E49_A355, 0x1B74_4C5F, 0xFE2C_7D14, 0xED7A_7EC2] {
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
    /// LIMIT (FUN_000eff50); and the session's zeros show NO LIMIT and 5:00 and play so, with one bot
    /// squad (BOTS_DEFAULT, the product owner's call) unless BOT SQUADS is set to NONE.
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
        // (a host's page has no BOT SQUADS row, #788: its match has none, whatever a local match left
        // the row at; the limits are the same)
        let r = s.rules(0, false);
        assert_eq!((r.score_limit, r.time_limit, r.bots), (Some(50), Some(3600.0), 0));
        // (squad deathmatch: 50 isn't one of its values, so its spinner shows its first and that
        // plays; it has no bot squads: its other team is the AI squad)
        let r = s.rules(1, true);
        assert_eq!((s.value(1, 0, &strings), r.score_limit, r.bots), ("NO LIMIT".to_string(), None, 0));
        s.score = 15;
        assert_eq!((s.value(1, 0, &strings), s.rules(1, true).score_limit), ("15".to_string(), Some(15)));
    }

    /// Left / Right change the row the keys are on and hold at the ends, saying whether anything
    /// moved (the change sound only then: the game's rules spinners don't wrap, 0xf49c0); BOT
    /// SQUADS is deathmatch's third row, from NONE to SQUADS_MAX, starting at one.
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
        assert!(!s.step(0, 1), "BOT SQUADS holds at its most");
        // (squad deathmatch has two rows: a row past them is TIME LIMIT's, BOT SQUADS left alone)
        let mut s = Setup { row: 2, score: 15, ..default() };
        assert!(s.step(1, 1));
        assert_eq!((s.time, s.bots), (10, BOTS_DEFAULT));
        s.row = 0;
        assert!(!s.step(1, 1), "15 is squad deathmatch's last score");
        assert_eq!((Setup::rows(0), Setup::rows(1)), (3, 2));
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

    /// A host's DEATHMATCH RULES (#788) has the game's two rows, without Reloaded's BOT SQUADS; a local
    /// one has the three; SQUAD DEATHMATCH RULES has two either way.
    #[test]
    fn a_hosts_deathmatch_rules_have_no_bot_squads() {
        assert_eq!((shown_rows(0, true), shown_rows(0, false), shown_rows(1, true), shown_rows(1, false)), (3, 2, 2, 2));
    }

    /// DEATHMATCH RULES gains Reloaded's BOT SQUADS row (D4): TIME LIMIT's button and spinner a row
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
        assert!(matches!(&buttons[2].kind, ItemKind::Button { text, buddies } if *text == S_OWN_BOTS && *buddies == vec![I_BOTS_SPINNER, I_BOTS_ABOUT]));
        let rows: Vec<u32> = spinners(&menu).iter().map(|s| s.map_or(0, |s| s.name)).collect();
        assert_eq!(rows, [0x0CDD_AC1D, I_TIME_SPINNER, I_BOTS_SPINNER]);
        let spinner = menu.items.iter().find(|i| i.name == I_BOTS_SPINNER).map(|i| i.at);
        assert_eq!(spinner, Some(Vec2::new(320.0, 240.0)));
        let about = menu.items.iter().find(|i| i.name == I_BOTS_ABOUT);
        assert!(matches!(about.map(|i| (&i.kind, i.at)), Some((ItemKind::Text(id), at)) if *id == S_OWN_BOTS_ABOUT && at == Vec2::new(74.0, 288.0)));
        assert_eq!(setup_word(&HashMap::new(), S_OWN_BOTS), "BOT SQUADS:");
    }

    /// The two squads pages' choices (#420): each team's squad from the menu's list, the team the
    /// player joins, and that team's squad's member — all held to what the data has.
    #[test]
    fn the_squad_pages_pick_the_two_teams() {
        let row = |name: &str, members: &[&str]| SquadRow {
            name: name.into(), members: members.iter().map(|m| m.to_string()).collect(),
            picture: None, picture_size: Vec2::ZERO,
        };
        let squads = vec![
            row("Brute Force", &["Tex", "Flint", "Brutus", "Hawk"]),
            row("Feral Hunting Pack", &["A", "B", "C", "D"]),
            row("Ferguson Platoon", &["E", "F", "G", "H"]),
        ];
        let mut t = Teams::default();
        t.resolve(&squads);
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
        t.resolve(&squads[..1]);
        assert_eq!((t.squads, t.picked(&squads[..1])), ([0, 0], 3));
        t.squads = [1, 2];
        t.team = 5;
        t.resolve(&[]);
        assert_eq!((t.mine(), t.value(0, &[]), t.members(&[]).len()), (1, "NONE".to_string(), 0));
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
    /// the records' three in order, and JOIN SESSION's A opens the box, whose A closes it on the same
    /// button (B does nothing there). (HOST SESSION's A runs the host's path since #788.)
    #[test]
    fn the_mode_opens_its_panel_and_its_box() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Menu { screen: Screen::Multiplayer, multi: 1, match_type: PANEL_JOIN, ..default() });
        world.insert_resource(super::super::Sfx::default());
        let run = |world: &mut World, asked: Asked, on: fn(&mut Commands, &mut Menu, &Asked, &super::super::Sfx)| {
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<super::super::Sfx>| on(&mut commands, &mut menu, &asked, &sfx))
                .expect("input");
        };
        run(&mut world, Asked { select: true, ..default() }, input);
        let menu = world.resource::<Menu>();
        assert_eq!((menu.screen, menu.kind, menu.match_type), (Screen::MatchType, LEVEL_SQUAD_DEATHMATCH, PANEL_LOCAL));
        world.resource_mut::<Menu>().screen = Screen::MatchTypeBox;
        world.resource_mut::<Menu>().match_type = PANEL_JOIN;
        run(&mut world, Asked { back: true, ..default() }, box_input);
        assert_eq!(world.resource::<Menu>().screen, Screen::MatchTypeBox, "B does nothing on the box");
        run(&mut world, Asked { select: true, ..default() }, box_input);
        let menu = world.resource::<Menu>();
        assert_eq!((menu.screen, menu.match_type), (Screen::MatchType, PANEL_JOIN));
        assert_eq!((PANEL_LOCAL, PANEL_HOST, PANEL_JOIN, PANEL_BUTTONS), (0, 1, 2, 3));
    }
}
