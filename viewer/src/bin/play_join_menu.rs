//! JOIN SESSION's pages (#789; viewer/docs/menu.md § JOIN SESSION): the client's path from the mode's
//! panel (DEATHMATCH TYPE, SQUAD DEATHMATCH TYPE: play_multiplayer_menu.rs) or CAMPAIGN TYPE
//! (play_campaign_menus.rs, the product owner's D5), the game's sequences h_fa89ed70, h_1e0bfe6b and
//! h_17106743 (the session list, WAITING FOR PEERS, JOIN), up to WAITING FOR PEERS, where it stops: the
//! network is a stub (#612 wires it), so nothing finds a session and no host answers. A child of
//! play_menu.rs.
//!
//! **The session list** (h_e5a73e1d) is drawn from its record as the code fills it, every frame (the
//! controller's update 0xf6560 runs the menu's open again, 0x100d10, whose item init 0xf49c0 calls
//! FUN_000f0870 for the title and FUN_000f1990 for the list, which makes its rows again only when the
//! sessions found change): the panel (h_e462c760), the typed title by
//! the mode (FUN_000f0870: DEATHMATCH SESSIONS h_174e6f92, SQUAD DM SESSIONS h_ebc8dad3, CAMPAIGN
//! SESSIONS h_05707e91), "Searching for System Link Sessions ..." (h_e9a26c73 at (72, 100): no code
//! touches it, so it always shows), "No System Link games currently available." (h_17781b28 at (120,
//! 200): FUN_000f1990 shows it with no rows and hides it with any), the list box (h_0cf1c4b9, (72, 134),
//! 460 x 234, three rows shown) and the legends: A Select (shown with rows only, FUN_000f1990's end), B
//! Back, and Reloaded's Y **Enter Code** (the product owner's D3) in the place and style of SELECT
//! PROFILE's New Profile (h_0955f252 at (312, 410), the icon font's D). Both lines are static texts with
//! no style: the body font at 14 points (the static text's constructor, FUN_00109f80: h_0c626fd5 at 14)
//! in an item's default normal colour (FUN_000ee640: 180 180 230), no shadow, in Reloaded's words for
//! the System Link ones (D2: "Searching for network sessions ...", "No network games currently
//! available.").
//!
//! Each row is the sub-menu h_01ccac63 (the listbox's h_e854b791, 460 x 60) centred in its slot
//! (0x102e60: the slot the box's height over the three shown, 78, the row 9 down in it: rows at y 143,
//! 221 and 299): the console picture (h_ecc13de0, 96 x 48), the session's name (h_e4e62039 at (98, 2):
//! FUN_000f17a0, the session's +4, "%s's Game " on a game's host), the bar (h_f3bb8e61, 352 x 28 at
//! (104, 30)) and the map's name (h_e33b8410 at (110, 34): FUN_000f17a0 names the session's level by its
//! record). The texts have no style either: 180 180 230. **The selected row's items pulse** from black
//! to white and back, a second a cycle: 0x102e60 selects the row, whose vtable +0x20 (0x1094e0) and
//! +0x40 (0x109a90) hand the selection to every item of its template (FUN_000ff970); the row's update
//! (0x109ae0) runs its template menu's update, which steps every selected item's colour block
//! (0x10071e: FUN_000ee640's, opaque black to opaque white, 0.5 s each way), and FUN_000ef3a0 draws a
//! selected item with the pulse bit in its block's colour (the picture's draw 0x103530 too). The code's
//! reading, as #788's console picture: no take shows the page.
//!
//! The list's keys (its listbox's input, 0x102820): Up / Down step the row (0x102e60: held at the ends,
//! the window moving only when the pick is pushed past an edge), with the move sound h_e29fd995 when
//! the row changed and none at the ends (0x10296c; always taken, so no error sound either); A (START)
//! on a row asks to join it (the controller's A 0xf5630, FUN_000f52f0) and opens WAITING FOR PEERS as
//! a client, with the select sound; with no rows A gives the error sound (0x102820: no row, A not
//! taken); Y opens ENTER CODE with the select sound (Reloaded's own: the game's Y, 0xf66b0, has no case
//! for the list; a Y taken sounds h_f06bc0ab, 0x1028fd); B goes back to the panel on JOIN SESSION, or
//! CAMPAIGN TYPE on it (0xf5d60 has no case for the list: a plain step back). The client's box and its
//! leave question open the list afresh (`afresh`), as the game's do: FUN_000f39c0 (at 0xf3a49) and
//! 0xf6050's answer 0xf974b529 (at 0xf6137-0xf613f) open it by its name through FUN_000f3e30, so its
//! title types in again, with its clicks. Its rows are made again from a search started anew
//! (FUN_001ef8f0 clears the sessions found; the list's update 0xf6560 starts it while the network
//! isn't searching), the first picked (`relist`). B from ENTER CODE, Reloaded's own page over the list,
//! is a step back: the list whole, its title too, searched again the same way. Nothing finds a session
//! until #612: `BF_TEST_SESSIONS` fills the rows for captures.
//!
//! **ENTER CODE** (Reloaded's own, D3): ENTER NAME's keyboard (play_text_entry.rs) with Reloaded's
//! title and line, taking letters and digits only (`code_char`: no space, dash or EXTRA ALPHA's
//! accented capitals), in capitals, CODE_MOST at most (#682 sets the codes' length; the ticket's
//! proposal, 8). SPACE and EXTRA ALPHA are off (play_text_entry.rs `key_on`: nothing they type is
//! taken), their words in the keyboard style's disabled colour, the d-pad passing over them. It opens
//! empty on the keyboard's first key, or with the code typed so far as B left it, typing going on from
//! it. DONE takes it: the "not available yet" box (#682 wires the code, and its "wrong or expired
//! code" line), whose A brings the page back; an empty code gives the error sound. B goes back to the
//! list with the code kept.
//!
//! **WAITING FOR PEERS as a client** (h_e3366b5d, drawn by play_host_menu.rs `draw_peers` with
//! `Seat::Client`) as FUN_000f3520 fills it on a console the host hasn't admitted (index -1): "Xbox 1
//! (Host)" (h_0f2e162a, "PC 1 (Host)" in D2's words) under the host's console picture, unselected, the
//! three rows "Not Joined" and disabled, the session's name on the "%s" line, the A legend disabled
//! (only the host goes on), and "Awaiting join notification from host." (h_15adf98f, which FUN_000f32e0
//! puts on the status line while the console isn't admitted), drawn with the page in the status line's
//! place and look. A client's page makes no sound (FUN_000f3520 clears its menu's +0x66 bit 0 at
//! 0xf37a5, as it opens, 0xf4751, and every frame, 0xf65a8): its title types in silently (the typing
//! text's click wants the bit, 0x10aa85), and its A does nothing (FUN_000f53a0 goes on only on the
//! host). **B asks "Leave System Link game?"** (0xf5d60 on a client with one local player; "Leave the
//! network game?" in D2's words), A Accept and B Back: A opens the session list afresh (0xf6050's
//! answer 0xf974b529), B goes back to the page. No host answers a stub's request: after `OWN_WAIT` on
//! the page its "not available yet" box opens by itself, A alone, whose A opens the list afresh, as a
//! client the host turned away gets (FUN_000f39c0: the session list with the message box "The host has
//! cancelled the session." over it).
//!
//! Test hooks: play_menu.rs's BF_MENU_SCREEN=sessions (the list), join_code (ENTER CODE) and
//! join_peers (WAITING FOR PEERS as a client of the list's first session), BF_MENU_PICK the mode (0
//! deathmatch, 1 squad deathmatch, 2 the campaign); BF_TEST_SESSIONS="<name>,<map>;..." the list's
//! sessions; BF_MENU_PRESS drives the pages (`y` Enter Code; `type=`, `erase` and `done` the code).

use std::collections::HashMap;

use bevy::prelude::*;
use bf_viewer::bf::character::{LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::menus::{GameMenu, ItemKind, Keyboard, MenuItem, MenuStyle};

use super::super::fonts::RecordText;
use super::super::mission::endmenu;
use super::super::pause_menu::Pulse;
use super::campaign::{self, CampaignMenus, Step};
use super::host::{self, Mode, Seat};
use super::text_entry::{self, Entered, Rules, TextEntry};
use super::{multiplayer, play, Asked, Assets2, Item, Map, Menu, Say, Screen, Sfx, MAIN, S_CAMPAIGN, SND_ERROR, SND_MOVE, SND_SELECT};

/// The session list (game-options h_e5a73e1d): the first page of the System Link join sequences
/// (h_fa89ed70 a deathmatch's, h_1e0bfe6b a squad deathmatch's, h_17106743 the campaign's).
const M_SESSIONS: u32 = 0xE5A7_3E1D;
/// The sub-menu each row of the list is made of (its listbox's h_e854b791): 460 x 60, the console
/// picture at (0, 0), the session's name at (98, 2), the bar at (104, 30), the map's name at (110, 34).
const M_SESSION_ROW: u32 = 0x01CC_AC63;
/// The menus the pages draw that the paths before them don't (play_campaign_menus.rs `gather` loads
/// their pictures' textures: the rows' bar h_f3bb8e61 and console h_ecc13de0).
pub(super) const MENUS: [u32; 2] = [M_SESSIONS, M_SESSION_ROW];
/// SELECT PROFILE (game-options h_14761942) and its New Profile legend (h_0955f252: Y, at (312, 410),
/// 134 x 20, style h_e35bb628), whose place and style the list's Enter Code takes (D3).
const M_SELECT_PROFILE: u32 = 0x1476_1942;
const I_NEW_PROFILE: u32 = 0x0955_F252;
/// The list's items the code fills or shows (FUN_000f1990, FUN_000f0870): the listbox, the title,
/// "Searching ..." and "No ... games".
const I_LIST: u32 = 0x0CF1_C4B9;
const I_TITLE: u32 = 0x1788_56EC;
const I_SEARCHING: u32 = 0xE606_0C6C;
const I_NONE: u32 = 0xECCC_5848;
/// The legends' item names on the pages (the list's, ENTER NAME's and WAITING FOR PEERS' records): A
/// (h_0499ce0b, "Select", "Enter") and B (h_0e8204a4, "Back").
const I_LEGEND_A: u32 = 0x0499_CE0B;
const I_LEGEND_B: u32 = 0x0E82_04A4;
/// A row's texts (FUN_000f17a0): the session's name and its map's.
const I_ROW_NAME: u32 = 0xE4E6_2039;
const I_ROW_MAP: u32 = 0xE33B_8410;
/// The list's title by the mode (FUN_000f0870): DEATHMATCH SESSIONS, SQUAD DM SESSIONS, CAMPAIGN
/// SESSIONS.
const S_DM_SESSIONS: u32 = 0x174E_6F92;
const S_SDM_SESSIONS: u32 = 0xEBC8_DAD3;
const S_CAMPAIGN_SESSIONS: u32 = 0x0570_7E91;
/// A client's status line while the host hasn't admitted it (FUN_000f32e0, index -1): "Awaiting join
/// notification from host.".
const S_AWAITING: u32 = 0x15AD_F98F;
/// A client's leave question (0xf5d60, "Attention" over it): "Leave System Link game?".
const S_LEAVE: u32 = 0xE76F_4DA1;
/// The list's phrases with System Link in them and Reloaded's words for them (D2), put in before
/// `multiplayer::reloaded_words`, whose "a network" would read "Searching for a network Sessions".
const OWN_WORDS: [(&str, &str); 2] = [("System Link Sessions", "network sessions"), ("No System Link games", "No network games")];
/// The list's Y legend's word, Reloaded's own (D3).
const OWN_ENTER_CODE: &str = "Enter Code";
/// ENTER CODE's title and line, Reloaded's own (the string table has no title for a code), after the
/// game's ENTER NAME and "Enter a name for your campaign" (h_1512715a).
const OWN_CODE_TITLE: &str = "ENTER CODE";
const OWN_CODE_LINE: &str = "Enter the session's join code";
/// A join code's longest: #682 sets the codes' length; the ticket's proposal, 8.
const CODE_MOST: usize = 8;
/// What ENTER CODE takes (play_text_entry.rs `Rules`): CODE_MOST letters and digits (`code_char`), so
/// its SPACE and EXTRA ALPHA are off (`text_entry::key_on`).
const CODE_RULES: Rules = Rules { longest: CODE_MOST, accept: code_char };
/// ENTER CODE's DONE, Reloaded's own line in the message box until #682 sends the code (and words its
/// "wrong or expired code").
const OWN_CODE_BOX: &str = "Joining by code isn't available yet.";
/// The client's box when no host answers, Reloaded's own line until network play lands (#612): the one
/// #785's JOIN SESSION box said.
const OWN_JOIN_BOX: &str = "Joining a network session isn't available yet.";
/// How long the client's WAITING FOR PEERS waits for the host before its box opens (s): Reloaded's
/// own. The game's client waits for the host's notification (the network's +0xa4, FUN_000f3520) with
/// no limit found in the code; long enough here to read the page's lines.
const OWN_WAIT: f32 = 3.0;
/// An item's default normal colour, for the texts with no style (FUN_000ee640: 0xffe6b4b4, its bytes
/// R, G, B, A in memory: 180 180 230 255, the message box's "Title" in the takes).
const NORMAL: Color = Color::srgba(180.0 / 255.0, 180.0 / 255.0, 230.0 / 255.0, 1.0);
/// The status line (FUN_000fcfd0's item from game-options' `<console-text>`: (72, 378), 464 x 20,
/// style h_f57d9843: 153 209 251, a black shadow, the body font at 12 points; play_mission.rs
/// `Console`).
const STATUS_AT: Vec2 = Vec2::new(72.0, 378.0);
const STATUS_SIZE: Vec2 = Vec2::new(464.0, 20.0);
const STYLE_STATUS: u32 = 0xF57D_9843;
/// The colour block every menu item is made with (FUN_000ee640: FUN_000b2020's opaque black to opaque
/// white, its period 0.5 s, mode 0, back and forth), at black as the item is made: the selected row's.
const ROW_PULSE: [[u8; 4]; 2] = [[0, 0, 0, 255], [255, 255, 255, 255]];

/// JOIN SESSION's own screens (play_menu.rs `Screen::Join`), each with what the list is of, which the
/// list's parent depends on (`b_target`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    /// the session list (h_e5a73e1d)
    List(Mode),
    /// ENTER CODE, Reloaded's own page (D3)
    Code(Mode),
    /// ENTER CODE's "not available yet" box
    CodeBox(Mode),
    /// WAITING FOR PEERS as a client (h_e3366b5d)
    Peers(Mode),
    /// its "not available yet" box, when no host answers
    PeersBox(Mode),
    /// the client's leave question
    Leave(Mode),
}

/// Something of JOIN SESSION's pages to point at with the mouse (play_menu.rs `Item::Join`): a row of
/// the list (its index in the sessions), a key of ENTER CODE's keyboard (its index in the data), or a
/// legend (A, B, Y Enter Code).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Row(usize),
    Key(usize),
    Select,
    Back,
    Code,
}

/// A session the list shows: its name and its map (`BF_TEST_SESSIONS`'s until #612 finds them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub name: String,
    /// its map: a level list file (shown by its name there, `map_name`) or any text
    pub map: String,
}

/// JOIN SESSION's state (kept in the `Menu`): the sessions the list shows, the row picked and the
/// list's window over the rows, the session asked to join, ENTER CODE's entry (its code kept when B
/// leaves it), when the client's WAITING FOR PEERS opened (the menu's clock, s), and the list's
/// openings (the selected row's pulse starts afresh on each: `animate`).
#[derive(Clone, Debug, Default)]
pub struct Join {
    pub sessions: Vec<Session>,
    pub pick: usize,
    pub window: campaign::ListWindow,
    pub joined: usize,
    pub code: TextEntry,
    pub since: f32,
    pub opening: u32,
}

/// An item of the list's selected row (`animate` pulses it): its row and the list's opening.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct RowPulse {
    row: usize,
    opening: u32,
}

/// BF_TEST_SESSIONS: the list's sessions (`parse_sessions`); none without it, as nothing finds any
/// until #612.
fn sessions_hook() -> Vec<Session> {
    std::env::var("BF_TEST_SESSIONS").map(|v| parse_sessions(&v)).unwrap_or_default()
}

/// BF_TEST_SESSIONS's sessions, "<name>,<map>;...": in order, each name everything before its entry's
/// last comma (a session's name may have one), the map after it (none without a comma); blank entries
/// left out.
fn parse_sessions(v: &str) -> Vec<Session> {
    v.split(';').filter_map(|entry| {
        let entry = entry.trim();
        if entry.is_empty() {
            return None;
        }
        let (name, map) = entry.rsplit_once(',').unwrap_or((entry, ""));
        Some(Session { name: name.trim().to_string(), map: map.trim().to_string() })
    }).collect()
}

/// A character of a join code (D3, Reloaded's rule): a letter or a digit, in capitals; anything else
/// refused, the keyboard's SPACE and EXTRA ALPHA's accented capitals too.
pub(super) fn code_char(c: char) -> Option<char> {
    c.is_ascii_alphanumeric().then(|| c.to_ascii_uppercase())
}

/// The rows the list shows at once (its listbox's `display-count`, FUN_000fcc60: 3), 3 without the
/// record.
fn shown(cm: Option<&CampaignMenus>) -> usize {
    cm.and_then(|cm| cm.menus.menus.get(&M_SESSIONS)).and_then(|m| m.items.iter().find_map(|i| match i.kind {
        ItemKind::List { rows, .. } => Some(rows as usize),
        _ => None,
    })).unwrap_or(3).max(1)
}

/// ENTER NAME's keyboard (ENTER CODE types on it), if the data has it.
fn keyboard(cm: Option<&CampaignMenus>) -> Option<&Keyboard> {
    cm.and_then(|cm| cm.menus.menus.get(&campaign::M_NAME)).and_then(text_entry::keyboard_of).map(|(_, kb)| kb)
}

/// The list's title for the mode (FUN_000f0870, by the session's level kind).
fn title_of(mode: Mode) -> u32 {
    match mode {
        Mode::Deathmatch => S_DM_SESSIONS,
        Mode::SquadDeathmatch => S_SDM_SESSIONS,
        Mode::Campaign => S_CAMPAIGN_SESSIONS,
    }
}

/// A text of the list in Reloaded's words (D2): `OWN_WORDS`, then `multiplayer::reloaded_words`.
fn session_words(text: &str) -> String {
    let mut text = text.to_string();
    for (game, own) in OWN_WORDS {
        text = text.replace(game, own);
    }
    multiplayer::reloaded_words(&text)
}

/// A session's map as its row names it (FUN_000f17a0 names the session's level by its record): the
/// level list's name for the map of that file (the mode's own maps first, then the other mode's; the
/// file's case and extension aside), else the text as it is (a campaign's mission, any words).
fn map_name(maps: &HashMap<u32, Vec<Map>>, map: &str, mode: Mode) -> String {
    let kinds = if mode == Mode::SquadDeathmatch { [LEVEL_SQUAD_DEATHMATCH, LEVEL_DEATHMATCH] } else { [LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH] };
    let base = |s: &str| s.rsplit_once('.').map_or(s, |(b, _)| b).to_ascii_lowercase();
    kinds.iter().filter_map(|k| maps.get(k)).flatten().find(|m| base(&m.file) == base(map)).map_or_else(|| map.to_string(), |m| m.title.clone())
}

/// Row `k` of the list's `count` shown, placed in the listbox (`at`, `size`) as 0x102e60 centres a row
/// of `element` in its slot (the box's height over the count; (slot - element) x 0.5 down, (width -
/// element) x 0.5 across): its corner.
fn row_corner(at: Vec2, size: Vec2, element: Vec2, count: usize, k: usize) -> Vec2 {
    let pitch = size.y / count.max(1) as f32;
    at + Vec2::new((size.x - element.x) * 0.5, (pitch - element.y) * 0.5 + k as f32 * pitch)
}

/// JOIN SESSION chosen (`mode`: the panel's match, or CAMPAIGN TYPE's): the session list (`relist`),
/// no code typed yet and nothing hosted, with the select sound; its title types in
/// (play_campaign_menus.rs `animate`).
pub fn open(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, mode: Mode, cm: Option<&CampaignMenus>) {
    menu.join = Join { opening: menu.join.opening, ..default() };
    relist(menu, mode, cm);
    menu.host = Default::default();
    menu.screen = Screen::Join(Page::List(mode));
    play(commands, sfx, SND_SELECT);
}

/// The list as it opens, afresh (JOIN SESSION; the client's box and leave question, FUN_000f3e30: see
/// `afresh`) or by a step back from ENTER CODE: the search starts again (FUN_001ef8f0, which clears
/// the sessions found; the list's update 0xf6560 runs it while the network isn't searching), so
/// FUN_000f1990 makes the rows again from what's found: the first picked (0x102e60), the window at the
/// top (the listbox's +0x9c and +0xa0 set to -1 as its rows go), the picked row's pulse from black
/// (`animate`, by `opening`). Here the sessions are BF_TEST_SESSIONS' at once (no network yet, #612);
/// the code typed is kept.
fn relist(menu: &mut Menu, mode: Mode, cm: Option<&CampaignMenus>) {
    let join = &mut menu.join;
    join.sessions = sessions_hook();
    join.pick = 0;
    join.window = campaign::ListWindow::default();
    join.window.pick(0, join.sessions.len(), shown(cm));
    join.opening = join.opening.wrapping_add(1);
    match join.sessions.len() {
        0 => println!("join: the session list ({}): no sessions, no network yet (#612)", mode.word()),
        n => println!("join: the session list ({}): {n} sessions (BF_TEST_SESSIONS)", mode.word()),
    }
}

/// The screen B goes back to from a JOIN SESSION page (play_menu.rs `b_target`): the list to the mode's
/// panel (on JOIN SESSION) or CAMPAIGN TYPE (on it); ENTER CODE and WAITING FOR PEERS to the list (the
/// sequence's page before it); ENTER CODE's box to it; the client's box and its leave question to
/// WAITING FOR PEERS.
pub fn b_target(page: Page) -> Screen {
    match page {
        Page::List(mode) if mode.is_match() => Screen::MatchType,
        Page::List(_) => Screen::Campaign(Step::Type),
        Page::Code(mode) | Page::Peers(mode) => Screen::Join(Page::List(mode)),
        Page::CodeBox(mode) => Screen::Join(Page::Code(mode)),
        Page::PeersBox(mode) | Page::Leave(mode) => Screen::Join(Page::Peers(mode)),
    }
}

/// Whether opening `to` from `from` (play_menu.rs `stepped_back`) opens the session list afresh
/// though it's an ancestor of `from`: from the client's box or its leave question, as the game opens
/// it by its name there (FUN_000f39c0 at 0xf3a49, 0xf6050's answer 0xf974b529 at 0xf6137-0xf613f,
/// both through FUN_000f3e30), so its title types in again, with its clicks.
pub fn afresh(from: Option<Screen>, to: Screen) -> bool {
    matches!((from, to), (Some(Screen::Join(Page::PeersBox(_) | Page::Leave(_))), Screen::Join(Page::List(_))))
}

/// Whether `screen` takes the PC's typing (play_menu.rs `input`: ENTER CODE's).
pub fn typing(screen: Screen) -> bool {
    matches!(screen, Screen::Join(Page::Code(_)))
}

/// Whether `screen` takes Y (play_menu.rs `input`: the list's Enter Code).
pub fn takes_y(screen: Screen) -> bool {
    matches!(screen, Screen::Join(Page::List(_)))
}

/// The client's WAITING FOR PEERS has waited `OWN_WAIT` on the menu's clock `now` (play_menu.rs
/// `input` asks every frame, pressed or not): the mode, for `give_up`.
pub fn waited(menu: &Menu, now: f32) -> Option<Mode> {
    match menu.screen {
        Screen::Join(Page::Peers(mode)) if now - menu.join.since >= OWN_WAIT => Some(mode),
        _ => None,
    }
}

/// No host answered: the client's "not available yet" box, opened unpressed and with no sound (a
/// client's page makes none: FUN_000f3520 clears its menu's +0x66 bit 0).
pub fn give_up(menu: &mut Menu, mode: Mode) {
    let name = menu.join.sessions.get(menu.join.joined).map_or("", |s| s.name.as_str());
    println!("join: no answer from \"{name}\" ({}): joining isn't available yet (#612)", mode.word());
    menu.screen = Screen::Join(Page::PeersBox(mode));
}

/// A JOIN SESSION page takes the frame's presses (see the module notes): the list's `list_input`, ENTER
/// CODE's `code_input`, the other pages' `answer`. `now`: the menu's clock (the client's wait starts
/// from it).
#[allow(clippy::too_many_arguments)]
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, page: Page, cm: Option<&CampaignMenus>,
             now: f32) {
    match page {
        Page::List(mode) => list_input(commands, menu, asked, sfx, cm, mode, now),
        Page::Code(mode) => {
            if let Some(kb) = keyboard(cm) {
                code_input(commands, menu, asked, sfx, &assets.strings, kb, mode, cm);
            }
        }
        _ => answer(commands, menu, asked, sfx, page, cm, now),
    }
}

/// The presses of the pages past the list and ENTER CODE (`input`): ENTER CODE's box, A back to ENTER
/// CODE; the client's WAITING FOR PEERS, B its leave question (A does nothing there: its legend is
/// disabled, FUN_000f53a0 goes on only on the host; no sound, a client's page makes none); its box, A
/// the list afresh (`relist`, `afresh`); the leave question, A the list afresh, B back to the page,
/// its wait from `now` again. The boxes' A has the select sound (the message box's own).
fn answer(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, page: Page, cm: Option<&CampaignMenus>, now: f32) {
    match page {
        Page::List(_) | Page::Code(_) => {}
        Page::CodeBox(mode) => {
            if asked.select {
                menu.screen = Screen::Join(Page::Code(mode));
                play(commands, sfx, SND_SELECT);
            }
        }
        Page::Peers(mode) => {
            if asked.back {
                menu.screen = Screen::Join(Page::Leave(mode));
            }
        }
        Page::PeersBox(mode) => {
            if asked.select {
                relist(menu, mode, cm);
                menu.screen = Screen::Join(Page::List(mode));
                play(commands, sfx, SND_SELECT);
            }
        }
        Page::Leave(mode) => {
            if asked.select {
                let name = menu.join.sessions.get(menu.join.joined).map_or("", |s| s.name.as_str());
                println!("join: left \"{name}\" ({})", mode.word());
                relist(menu, mode, cm);
                menu.screen = Screen::Join(Page::List(mode));
                play(commands, sfx, SND_SELECT);
            } else if asked.back {
                menu.screen = Screen::Join(Page::Peers(mode));
                menu.join.since = now;
            }
        }
    }
}

/// Row `to` of the list picked, its window following (0x102e60).
fn pick_row(menu: &mut Menu, to: usize, cm: Option<&CampaignMenus>) {
    let n = menu.join.sessions.len();
    menu.join.pick = to;
    menu.join.window.pick(to, n, shown(cm));
}

/// The list's presses (`input`, see the module notes): Up / Down step the row, held at the ends, with
/// the move sound when it changed; A joins the row picked (WAITING FOR PEERS as a client, its wait from
/// `now`, the select sound), or with no rows the error sound; Y ENTER CODE (an empty code on the
/// keyboard's first key, or the code typed so far as B left it, its key too, for typing to go on), the
/// select sound; B back to the panel or CAMPAIGN TYPE.
#[allow(clippy::too_many_arguments)]
fn list_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: Option<&CampaignMenus>, mode: Mode, now: f32) {
    let n = menu.join.sessions.len();
    if asked.up || asked.down {
        let at = menu.join.pick;
        let to = if asked.up { at.saturating_sub(1) } else { (at + 1).min(n.saturating_sub(1)) };
        if n > 0 && to != at {
            pick_row(menu, to, cm);
            play(commands, sfx, SND_MOVE);
        }
    } else if asked.select {
        if n == 0 {
            play(commands, sfx, SND_ERROR);
            return;
        }
        let at = menu.join.pick.min(n - 1);
        println!("join: asked to join \"{}\" ({}): no network yet, no host answers (#612)", menu.join.sessions[at].name, mode.word());
        menu.join.joined = at;
        menu.join.since = now;
        menu.screen = Screen::Join(Page::Peers(mode));
        play(commands, sfx, SND_SELECT);
    } else if asked.y {
        if menu.join.code.text.is_empty() {
            menu.join.code = TextEntry::default();
        }
        menu.screen = Screen::Join(Page::Code(mode));
        play(commands, sfx, SND_SELECT);
    } else if asked.back {
        menu.screen = b_target(Page::List(mode));
    }
}

/// ENTER CODE's presses (`input`) on the keyboard `kb` (`TextEntry::input` under CODE_RULES: SPACE and
/// EXTRA ALPHA off): B back to the list (`relist`), the code kept; DONE with a code its "not available
/// yet" box with the select sound (the keyboard's DONE sends `menu_selection_made` for a text,
/// 0x10d870), with none the error sound.
#[allow(clippy::too_many_arguments)]
fn code_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, strings: &HashMap<u32, String>, kb: &Keyboard, mode: Mode,
              cm: Option<&CampaignMenus>) {
    match menu.join.code.input(commands, sfx, kb, asked, strings, &CODE_RULES) {
        Entered::Nothing => {}
        Entered::Back => {
            relist(menu, mode, cm);
            menu.screen = Screen::Join(Page::List(mode));
        }
        Entered::Done if menu.join.code.text.is_empty() => play(commands, sfx, SND_ERROR),
        Entered::Done => {
            println!("join: code {} ({}): joining by code isn't available yet (#682)", menu.join.code.text, mode.word());
            menu.screen = Screen::Join(Page::CodeBox(mode));
            play(commands, sfx, SND_SELECT);
        }
    }
}

/// The mouse on a JOIN SESSION page (play_menu.rs `input`, for a press or, the cursor moved, a hover):
/// pointing at a row of the list or a key of ENTER CODE selects it (the move sound), a click does A
/// there; a click on a legend does its button (A, B, Y Enter Code), on the boxes' too (the message box's
/// legends are the campaign path's targets: `campaign::message_box_words`). The menu is changed only
/// when something is.
#[allow(clippy::too_many_arguments)]
pub fn point(commands: &mut Commands, menu: &mut ResMut<Menu>, sfx: &Sfx, item: Item, click: bool, asked: &mut Asked, cm: Option<&CampaignMenus>) {
    let Screen::Join(page) = menu.screen else { return };
    match (page, item) {
        (Page::List(_), Item::Join(Target::Row(k))) => {
            if k < menu.join.sessions.len() {
                if menu.join.pick != k {
                    pick_row(menu, k, cm);
                    play(commands, sfx, SND_MOVE);
                }
                asked.select |= click;
            }
        }
        (Page::Code(_), Item::Join(Target::Key(k))) => {
            let Some(kb) = keyboard(cm) else { return };
            if menu.join.code.key != k && k < kb.keys.len() {
                menu.join.code.point(k, kb);
                play(commands, sfx, SND_MOVE);
            }
            asked.select |= click;
        }
        (_, Item::Join(Target::Select) | Item::Campaign(campaign::Target::Legend(campaign::Legend::Select))) if click => asked.select = true,
        (_, Item::Join(Target::Back) | Item::Campaign(campaign::Target::Legend(campaign::Legend::Back))) if click => asked.back = true,
        (_, Item::Join(Target::Code)) if click => asked.y = true,
        _ => {}
    }
}

/// A mouse target on a JOIN SESSION page.
fn target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: Target) {
    commands.spawn((Button, Item::Join(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// What a legend asks when clicked, by its item's name: A, B, Y Enter Code (SELECT PROFILE's New
/// Profile's place).
fn legend_target(name: u32) -> Option<Target> {
    match name {
        I_LEGEND_A => Some(Target::Select),
        I_LEGEND_B => Some(Target::Back),
        I_NEW_PROFILE => Some(Target::Code),
        _ => None,
    }
}

/// Build a JOIN SESSION page (play_menu.rs `build` calls it when the menu changes; `opened`: it has
/// just opened): the list (`build_list`), ENTER CODE (`text_entry::build` with Reloaded's title and
/// line), WAITING FOR PEERS as a client (play_host_menu.rs `draw_peers`, with the status line's
/// "Awaiting join notification from host."), or one of the message boxes alone over the background
/// as the campaign path's are (`campaign::message_box_words`): the "not available yet" lines with A
/// alone, the leave question with A and B.
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, sfx: &Sfx, join: &Join, page: Page, opened: bool) {
    let strings = &assets.strings;
    match page {
        Page::List(mode) => build_list(commands, screen, cm, assets, join, mode),
        Page::Code(_) => {
            let Some(menu) = cm.menus.menus.get(&campaign::M_NAME) else {
                eprintln!("menu: game-options has no menu h_{:08x}", campaign::M_NAME);
                return;
            };
            let (keys, legends) = text_entry::build(commands, screen, cm, strings, sfx, menu, &join.code, &CODE_RULES, (OWN_CODE_TITLE, OWN_CODE_LINE),
                                                    opened);
            // (the keys that are on: SPACE and EXTRA ALPHA have no target)
            for (k, at, size) in keys {
                target(commands, screen, at, size, Target::Key(k));
            }
            for item in &legends {
                if let Some(t) = legend_target(item.name) {
                    target(commands, screen, menu.at + item.at, item.size, t);
                }
            }
        }
        Page::Peers(_) => {
            let session = join.sessions.get(join.joined).map_or("", |s| s.name.as_str());
            for (item, lit) in host::draw_peers(commands, screen, cm, strings, Seat::Client { session }) {
                if let (true, Some(t)) = (lit, legend_target(item.name)) {
                    target(commands, screen, item.at, item.size, t);
                }
            }
            status_line(commands, screen, cm, &campaign::string(strings, S_AWAITING));
        }
        Page::CodeBox(_) | Page::PeersBox(_) | Page::Leave(_) => {
            let Some(menu) = cm.menus.menus.get(&super::options::M_MESSAGE_BOX) else {
                eprintln!("menu: game-options has no message box (h_{:08x})", super::options::M_MESSAGE_BOX);
                return;
            };
            let (words, both) = match page {
                Page::Leave(_) => (multiplayer::reloaded_words(&campaign::string(strings, S_LEAVE)), true),
                Page::CodeBox(_) => (OWN_CODE_BOX.to_string(), false),
                _ => (OWN_JOIN_BOX.to_string(), false),
            };
            campaign::message_box_words(commands, screen, cm, strings, menu, &words, both);
        }
    }
}

/// The session list (see the module notes) from its record: the panel, the typed title by the mode,
/// "Searching ..." and, with no rows, "No ... games" in an item's default colour, the rows in the
/// list's window (each a mouse target over its slot; the picked one pulsing), the A legend with rows,
/// B, and Enter Code (Y).
fn build_list(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, join: &Join, mode: Mode) {
    let Some(menu) = cm.menus.menus.get(&M_SESSIONS) else {
        eprintln!("menu: game-options has no menu h_{M_SESSIONS:08x}");
        return;
    };
    let strings = &assets.strings;
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    // (the title types in as the path's titles do; the two lines are drawn below)
    let title = campaign::string(strings, title_of(mode));
    let filled = |name: u32| -> Option<Option<String>> {
        match name {
            I_TITLE => Some(Some(title.clone())),
            I_SEARCHING | I_NONE => Some(None),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, strings, menu, menu.at, &[], &filled);
    let n = join.sessions.len();
    for item in &menu.items {
        let ItemKind::Text(id) = item.kind else { continue };
        if item.name == I_SEARCHING || (item.name == I_NONE && n == 0) {
            endmenu::text_item(commands, screen, menu.at, item, &MenuStyle::default(), &session_words(&campaign::string(strings, id)),
                               Some(vec![NORMAL]), 0.0);
        }
    }
    let list = menu.items.iter().find_map(|i| match i.kind {
        ItemKind::List { rows, element } if i.name == I_LIST => Some((i, rows as usize, element)),
        _ => None,
    });
    if let (Some((list, count, element)), Some(row)) = (list, cm.menus.menus.get(&M_SESSION_ROW)) {
        let count = count.max(1);
        let corner = menu.at + list.at;
        let pitch = list.size.y / count as f32;
        let top = join.window.top();
        for (k, session) in join.sessions.iter().enumerate().skip(top).take(count) {
            let at = row_corner(corner, list.size, element, count, k - top);
            let pulse = (k == join.pick).then_some(RowPulse { row: k, opening: join.opening });
            session_row(commands, screen, cm, row, at, (&session.name, &map_name(&assets.maps, &session.map, mode)), pulse);
            target(commands, screen, Vec2::new(corner.x, corner.y + (k - top) as f32 * pitch), Vec2::new(list.size.x, pitch), Target::Row(k));
        }
    }
    for item in &menu.items {
        let ItemKind::Legend { button, label } = item.kind else { continue };
        // (FUN_000f1990 shows A Select with rows only)
        if item.name == I_LEGEND_A && n == 0 {
            continue;
        }
        campaign::legend(commands, screen, cm, strings, menu.at, item, button, label, true);
        if let Some(t) = legend_target(item.name) {
            target(commands, screen, menu.at + item.at, item.size, t);
        }
    }
    let new_profile = cm.menus.menus.get(&M_SELECT_PROFILE).and_then(|m| m.items.iter().find(|i| i.name == I_NEW_PROFILE).map(|i| (m.at, i)));
    if let Some((origin, item)) = new_profile {
        // (the icon font's D is the pad's Y)
        campaign::legend_word(commands, screen, cm, origin, item, 'D', OWN_ENTER_CODE, true);
        target(commands, screen, origin + item.at, item.size, Target::Code);
    }
}

/// A row of the list at `corner` (FUN_000f17a0's fill of the template `row`): its pictures in their
/// pieces' colours, then the session's name and map in an item's default colour (the front end's order,
/// as `campaign::build` draws a screen: so the map's name stands on the bar); the picked row's items
/// marked to pulse (`pulse`: `animate` gives them their block's colour in the frame they're made, as it
/// runs after `build`), its texts in white for it to darken.
fn session_row(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, row: &GameMenu, corner: Vec2, (name, map): (&str, &str),
               pulse: Option<RowPulse>) {
    let mut made = vec![];
    for item in &row.items {
        let ItemKind::Picture { piece: Some(pc), .. } = &item.kind else { continue };
        let Some((image, own)) = cm.images.get(&pc.texture) else { continue };
        let size = if pc.stretched { pc.size } else { *own };
        made.push(campaign::picture(commands, screen, image, corner + item.at + pc.at, size, campaign::rgba(pc.color), false, !pc.flipped));
    }
    let colour = if pulse.is_some() { Color::WHITE } else { NORMAL };
    for item in &row.items {
        let text = match (&item.kind, item.name) {
            (ItemKind::Text(_), I_ROW_NAME) => name,
            (ItemKind::Text(_), I_ROW_MAP) => map,
            _ => continue,
        };
        made.extend(endmenu::text_item(commands, screen, corner, item, &MenuStyle::default(), text, Some(vec![colour]), 0.0));
    }
    if let Some(p) = pulse {
        for e in made {
            commands.entity(e).insert(p);
        }
    }
}

/// `text` where the status line shows it (see the module notes): the line's place and its style
/// h_f57d9843's font, normal colour and shadow.
fn status_line(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, text: &str) {
    let style = cm.menus.styles.get(&STYLE_STATUS).cloned().unwrap_or_default();
    let item = MenuItem { kind: ItemKind::Text(S_AWAITING), name: 0, style: STYLE_STATUS, at: STATUS_AT, size: STATUS_SIZE, anims: vec![], entries: vec![] };
    let normal = style.color.map(|c| vec![campaign::rgba(c)]);
    endmenu::text_item(commands, screen, Vec2::ZERO, &item, &style, text, normal, 0.0);
}

/// The selected row's items pulsing on the list (`RowPulse`; play_menu.rs runs it after `build`): each
/// row's block (at black as the list opens, `Pulse::START`) stepped by the menu's frame time while its
/// row is the picked one (the menu's update steps only a selected item's block and never rewinds it,
/// 0x10071e), its colour (FUN_000b2110's mix of the block's black and white) given to the row's
/// pictures and, as their brightness over white, to its texts. The blocks start afresh with each
/// opening of the list (the game makes its rows again).
pub fn animate(time: Res<Time>, mut blocks: Local<(u32, HashMap<usize, Pulse>)>, mut texts: Query<(&RowPulse, &mut RecordText)>,
               mut pictures: Query<(&RowPulse, &mut ImageNode)>) {
    let Some(row) = texts.iter().map(|(p, _)| *p).chain(pictures.iter().map(|(p, _)| *p)).next() else { return };
    if blocks.0 != row.opening {
        *blocks = (row.opening, HashMap::new());
    }
    let block = blocks.1.entry(row.row).or_insert(Pulse::START);
    block.step(time.delta_secs());
    let [v, _, _, a] = block.mix(ROW_PULSE[0], ROW_PULSE[1]);
    let bright = v as f32 / 255.0;
    for (_, mut text) in &mut texts {
        if text.bright != bright {
            text.bright = bright;
        }
    }
    let colour = Color::srgba_u8(v, v, v, a);
    for (_, mut image) in &mut pictures {
        if image.color != colour {
            image.color = colour;
        }
    }
}

/// BF_MENU_SCREEN's JOIN SESSION pages (play_menu.rs `shot`): `sessions` (the list), `join_code` (ENTER
/// CODE, empty) or `join_peers` (WAITING FOR PEERS as a client of the list's first session, its wait
/// from `now`), for the mode `pick` (0 deathmatch, 1 squad deathmatch, 2 the campaign), the list read
/// from BF_TEST_SESSIONS and the selections behind it as JOIN SESSION leaves them.
pub fn for_shot(menu: &mut Menu, which: &str, pick: Option<usize>, cm: Option<&CampaignMenus>, now: f32) {
    let mode = [Mode::Deathmatch, Mode::SquadDeathmatch, Mode::Campaign][pick.unwrap_or(0).min(2)];
    if mode.is_match() {
        menu.main = multiplayer::main_entry();
        menu.multi = if mode == Mode::SquadDeathmatch { 1 } else { 0 };
        menu.kind = multiplayer::MODES[menu.multi].kind;
        menu.match_type = multiplayer::PANEL_JOIN;
    } else {
        menu.main = MAIN.iter().position(|m| m.0 == Say::Game(S_CAMPAIGN)).unwrap_or(0);
        menu.path = campaign::joining_path();
    }
    menu.join = Join { opening: menu.join.opening, since: now, ..default() };
    relist(menu, mode, cm);
    menu.screen = Screen::Join(match which {
        "join_code" => Page::Code(mode),
        "join_peers" => Page::Peers(mode),
        _ => Page::List(mode),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::menus::Key;

    /// BF_TEST_SESSIONS's entries: a name and a map each, the name up to the last comma, blanks left out.
    #[test]
    fn the_hook_reads_sessions() {
        let got = parse_sessions("Tex's Game,mp1; LAN, party ,sdm_e40;;Solo;");
        let pairs: Vec<(&str, &str)> = got.iter().map(|s| (s.name.as_str(), s.map.as_str())).collect();
        assert_eq!(pairs, [("Tex's Game", "mp1"), ("LAN, party", "sdm_e40"), ("Solo", "")]);
        assert!(parse_sessions("").is_empty());
    }

    /// A code takes letters and digits (D3), in capitals; the dash, the space and the accented
    /// capitals EXTRA ALPHA types are refused.
    #[test]
    fn a_code_is_letters_and_digits() {
        for (c, want) in [('a', Some('A')), ('Z', Some('Z')), ('7', Some('7'))] {
            assert_eq!(code_char(c), want);
        }
        for c in ['-', ' ', '\u{c9}', '\'', '.'] {
            assert_eq!(code_char(c), None, "{c:?} is refused");
        }
    }

    /// The list's texts in Reloaded's words (D2), and the client's lines: "network" for System Link,
    /// "PC 1 (Host)" for "Xbox 1 (Host)", "Leave the network game?".
    #[test]
    fn the_list_says_reloaded_words() {
        assert_eq!(session_words("Searching for System Link Sessions ..."), "Searching for network sessions ...");
        assert_eq!(session_words("No System Link games currently available."), "No network games currently available.");
        assert_eq!(multiplayer::reloaded_words("Xbox 1 (Host)"), "PC 1 (Host)");
        assert_eq!(multiplayer::reloaded_words("Leave System Link game?"), "Leave the network game?");
        assert_eq!(title_of(Mode::SquadDeathmatch), S_SDM_SESSIONS);
    }

    /// The rows as 0x102e60 places them in the list box (72, 134), 460 x 234, three shown: 78 apart, each
    /// 9 down in its slot, at y 143, 221 and 299.
    #[test]
    fn the_rows_sit_in_their_slots() {
        let ys: Vec<f32> = (0..3).map(|k| row_corner(Vec2::new(72.0, 134.0), Vec2::new(460.0, 234.0), Vec2::new(460.0, 60.0), 3, k).y).collect();
        assert_eq!(ys, [143.0, 221.0, 299.0]);
        assert_eq!(row_corner(Vec2::new(72.0, 134.0), Vec2::new(460.0, 234.0), Vec2::new(460.0, 60.0), 3, 0).x, 72.0);
    }

    /// A row's map by the level list's name, its file's case and extension aside; any other text as it is.
    #[test]
    fn a_rows_map_is_named_by_the_level_list() {
        let map = |file: &str, title: &str| Map { file: file.into(), title: title.into(), players: String::new(), planet: String::new(),
                                                  text: String::new(), preview: None };
        let maps: HashMap<u32, Vec<Map>> = [(LEVEL_DEATHMATCH, vec![map("mp1", "Shipwreck")]), (LEVEL_SQUAD_DEATHMATCH, vec![map("sdm_e40", "Ruins")])].into();
        assert_eq!(map_name(&maps, "MP1.bfl", Mode::Deathmatch), "Shipwreck");
        assert_eq!(map_name(&maps, "sdm_e40", Mode::Deathmatch), "Ruins", "the other mode's maps too");
        assert_eq!(map_name(&maps, "Ice Palace", Mode::Campaign), "Ice Palace");
    }

    /// ENTER NAME's keyboard as the data lays it out (play_text_entry.rs's tests): 36 one-slot keys, then
    /// BACK, EXTRA ALPHA, SPACE and DONE.
    fn keyboard() -> Keyboard {
        let mut keys: Vec<Key> = (0..36).map(|k| Key { label: 0x100 + k, slot: k, width: 1 }).collect();
        for (label, slot, width) in [(campaign::KEY_BACK, 36, 4), (campaign::KEY_EXTRA, 40, 3), (campaign::KEY_SPACE, 43, 4), (campaign::KEY_DONE, 47, 3)] {
            keys.push(Key { label, slot, width });
        }
        Keyboard { field: 38.0, slot: 40.0, longest: 12, across: 10, rows: 5, keys }
    }

    /// A page's presses run in a world (the sounds need commands; the data's keyboard is the test's,
    /// and the list's three rows shown the record's): the menu after them.
    fn run(menu: Menu, page: Page, asked: Asked, now: f32) -> Menu {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Sfx::default());
        world.insert_resource(menu);
        world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>| {
            let strings: HashMap<u32, String> = (0..36).map(|k| (0x100 + k, format!("{} x", (b'A' + (k % 26) as u8) as char))).collect();
            match page {
                Page::List(mode) => list_input(&mut commands, &mut menu, &asked, &sfx, None, mode, now),
                Page::Code(mode) => code_input(&mut commands, &mut menu, &asked, &sfx, &strings, &keyboard(), mode, None),
                _ => answer(&mut commands, &mut menu, &asked, &sfx, page, None, now),
            }
        }).expect("input");
        world.remove_resource::<Menu>().expect("menu")
    }

    /// The list with `n` sessions, on `mode`'s list.
    fn listing(n: usize, mode: Mode) -> Menu {
        let mut menu = Menu { screen: Screen::Join(Page::List(mode)), ..default() };
        menu.join.sessions = (0..n).map(|k| Session { name: format!("S{k}"), map: "mp1".into() }).collect();
        menu.join.window.pick(0, n, 3);
        menu
    }

    /// The list's keys: Down and Up step the row and hold at the ends, the window moving only past its
    /// edge (a fourth row scrolls it); A joins the row picked (WAITING FOR PEERS, its wait from now);
    /// with no rows A stays; Y opens ENTER CODE; B goes back to the panel, or CAMPAIGN TYPE.
    #[test]
    fn the_list_steps_joins_and_steps_back() {
        let dm = Mode::Deathmatch;
        let down = || Asked { down: true, ..default() };
        let mut menu = listing(4, dm);
        for (want_pick, want_top) in [(1, 0), (2, 0), (3, 1), (3, 1)] {
            menu = run(menu, Page::List(dm), down(), 0.0);
            assert_eq!((menu.join.pick, menu.join.window.top()), (want_pick, want_top));
        }
        menu = run(menu, Page::List(dm), Asked { up: true, ..default() }, 0.0);
        assert_eq!((menu.join.pick, menu.join.window.top()), (2, 1), "up inside the window keeps it");
        let joined = run(menu, Page::List(dm), Asked { select: true, ..default() }, 5.0);
        assert_eq!((joined.screen, joined.join.joined, joined.join.since), (Screen::Join(Page::Peers(dm)), 2, 5.0));
        let empty = run(listing(0, dm), Page::List(dm), Asked { select: true, ..default() }, 0.0);
        assert_eq!(empty.screen, Screen::Join(Page::List(dm)), "A with no rows: the error sound, nothing else");
        let empty = run(empty, Page::List(dm), down(), 0.0);
        assert_eq!(empty.join.pick, 0);
        let code = run(listing(0, dm), Page::List(dm), Asked { y: true, ..default() }, 0.0);
        assert_eq!((code.screen, code.join.code.key, code.join.code.fresh), (Screen::Join(Page::Code(dm)), 0, false), "an empty code on the first key");
        assert_eq!(run(listing(1, dm), Page::List(dm), Asked { back: true, ..default() }, 0.0).screen, Screen::MatchType);
        let camp = Mode::Campaign;
        assert_eq!(run(listing(1, camp), Page::List(camp), Asked { back: true, ..default() }, 0.0).screen, Screen::Campaign(Step::Type));
    }

    /// ENTER CODE: letters and digits typed in capitals up to eight, the rest refused; DONE with no
    /// code stays (the error sound); B back to the list with the code kept; Y there brings it back as it
    /// was, typing going on from it (not standing selected: the first key doesn't replace it), and DONE
    /// takes it to its box, whose A brings the page back with the code.
    #[test]
    fn the_code_types_and_is_kept() {
        let sdm = Mode::SquadDeathmatch;
        let mut menu = Menu { screen: Screen::Join(Page::Code(sdm)), ..default() };
        menu = run(menu, Page::Code(sdm), Asked { done: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::Code(sdm)), "no code: the error sound");
        menu = run(menu, Page::Code(sdm), Asked { typed: "7k2q-9x".into(), ..default() }, 0.0);
        assert_eq!(menu.join.code.text, "7K2Q9X", "the dash refused");
        menu.join.code.key = 5;
        menu = run(menu, Page::Code(sdm), Asked { back: true, ..default() }, 0.0);
        assert_eq!((menu.screen, menu.join.code.text.as_str()), (Screen::Join(Page::List(sdm)), "7K2Q9X"), "the code kept");
        menu = run(menu, Page::List(sdm), Asked { y: true, ..default() }, 0.0);
        assert_eq!((menu.screen, menu.join.code.text.as_str(), menu.join.code.fresh, menu.join.code.key),
                   (Screen::Join(Page::Code(sdm)), "7K2Q9X", false, 5), "back as B left it");
        menu = run(menu, Page::Code(sdm), Asked { typed: "h".into(), ..default() }, 0.0);
        assert_eq!(menu.join.code.text, "7K2Q9XH", "typing goes on");
        menu = run(menu, Page::Code(sdm), Asked { typed: "p42".into(), ..default() }, 0.0);
        assert_eq!(menu.join.code.text, "7K2Q9XHP", "eight at most");
        menu = run(menu, Page::Code(sdm), Asked { done: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::CodeBox(sdm)));
        menu = run(menu, Page::CodeBox(sdm), Asked { back: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::CodeBox(sdm)), "the box has A alone");
        menu = run(menu, Page::CodeBox(sdm), Asked { select: true, ..default() }, 0.0);
        assert_eq!((menu.screen, menu.join.code.text.as_str()), (Screen::Join(Page::Code(sdm)), "7K2Q9XHP"));
    }

    /// The client's WAITING FOR PEERS: A does nothing; its box comes after OWN_WAIT on the menu's
    /// clock and its A goes back to the list, searched again (the first row picked, the pulse afresh);
    /// B asks to leave, whose A goes back to the list and whose B back to the page, its wait started
    /// again.
    #[test]
    fn the_client_waits_then_gives_up() {
        let dm = Mode::Deathmatch;
        let mut menu = listing(2, dm);
        menu.join.pick = 1;
        menu.join.window.pick(1, 2, 3);
        let opening = menu.join.opening;
        menu.screen = Screen::Join(Page::Peers(dm));
        menu.join.since = 1.0;
        menu = run(menu, Page::Peers(dm), Asked { select: true, ..default() }, 2.0);
        assert_eq!(menu.screen, Screen::Join(Page::Peers(dm)), "A is the host's");
        assert_eq!(waited(&menu, 1.0 + OWN_WAIT - 0.01), None);
        assert_eq!(waited(&menu, 1.0 + OWN_WAIT), Some(dm));
        give_up(&mut menu, dm);
        assert_eq!(menu.screen, Screen::Join(Page::PeersBox(dm)));
        assert_eq!(waited(&menu, 99.0), None, "the box is up");
        menu = run(menu, Page::PeersBox(dm), Asked { select: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::List(dm)));
        assert_eq!((menu.join.pick, menu.join.window.top(), menu.join.opening), (0, 0, opening + 1), "the list searched again");
        menu.screen = Screen::Join(Page::Peers(dm));
        menu = run(menu, Page::Peers(dm), Asked { back: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::Leave(dm)));
        assert_eq!(waited(&menu, 99.0), None, "the question stops the wait");
        menu = run(menu, Page::Leave(dm), Asked { back: true, ..default() }, 7.0);
        assert_eq!((menu.screen, menu.join.since), (Screen::Join(Page::Peers(dm)), 7.0));
        menu.screen = Screen::Join(Page::Leave(dm));
        menu = run(menu, Page::Leave(dm), Asked { select: true, ..default() }, 0.0);
        assert_eq!(menu.screen, Screen::Join(Page::List(dm)));
        assert_eq!(b_target(Page::Leave(dm)), Screen::Join(Page::Peers(dm)));
        assert_eq!(b_target(Page::Peers(dm)), Screen::Join(Page::List(dm)));
    }

    /// The list opens afresh from the client's box and its leave question (FUN_000f3e30), and only
    /// from them: not from ENTER CODE, its own box, or the page itself.
    #[test]
    fn the_box_and_the_question_open_the_list_afresh() {
        let list = Screen::Join(Page::List(Mode::Campaign));
        for (from, fresh) in [(Page::PeersBox(Mode::Campaign), true), (Page::Leave(Mode::Campaign), true), (Page::Code(Mode::Campaign), false),
                              (Page::CodeBox(Mode::Campaign), false), (Page::Peers(Mode::Campaign), false)] {
            assert_eq!(afresh(Some(Screen::Join(from)), list), fresh, "{from:?}");
        }
        assert!(!afresh(None, list));
        assert!(!afresh(Some(Screen::Join(Page::Leave(Mode::Deathmatch))), Screen::Join(Page::Peers(Mode::Deathmatch))), "the question's B");
    }
}
