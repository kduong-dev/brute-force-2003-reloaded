//! HOST SESSION's pages (#788; viewer/docs/menu.md § HOST SESSION): the host's own path from the mode's
//! panel (DEATHMATCH TYPE, SQUAD DEATHMATCH TYPE: play_multiplayer_menu.rs) or CAMPAIGN TYPE
//! (play_campaign_menus.rs, the product owner's D5), up to WAITING FOR PEERS, where it stops: the
//! network is a stub (#612 wires it), so nobody joins and A there says so. A child of play_menu.rs.
//!
//! The game's sequences (game-options' `<menu-sequence>`s): DEATHMATCH TYPE's HOST SESSION runs
//! h_f3343d22 (SELECT PROFILE, SELECT MISSION, DEATHMATCH RULES, WAITING FOR PEERS, JOIN), SQUAD
//! DEATHMATCH TYPE's h_ef2b9292 (SELECT PROFILE, SELECT MISSION, SQUAD DEATHMATCH RULES, SELECT SQUAD,
//! WAITING FOR PEERS, JOIN) and CAMPAIGN TYPE's h_e9d283fc (SELECT PROFILE, SELECT CAMPAIGN, SELECT
//! DIFFICULTY, SELECT MISSION, WAITING FOR PEERS, JOIN). Reloaded runs them on its own pages for those
//! (the campaign path's SELECT PROFILE and SELECT CAMPAIGN on, the matches' SELECT MISSION, rules page
//! and SELECT SQUAD), with two differences:
//!  * **SESSION NAME** (Reloaded's own page, after SELECT PROFILE): the game names the session after
//!    the host's profile as SELECT PROFILE's A takes it (FUN_000f50f0 on System Link: "%s's Game ",
//!    h_15165525, into the session parameters' +4, 64 characters) and has no page to type one. Here
//!    that name opens standing selected on ENTER NAME's keyboard (play_text_entry.rs), so DONE takes
//!    it at once; it can be typed over, up to SESSION_MOST characters, those the field's heading font
//!    draws (`text_entry::field_char`: its apostrophe drawn as the font's acute accent). The game's
//!    trailing space is left off. An empty name puts the default back (Reloaded's own: the game's
//!    keyboard refuses an empty name with a box about saved files, 0x10d870).
//!  * DEATHMATCH RULES without Reloaded's BOT SQUADS row (D4 adds it to a local match only), and the
//!    host's rules without bot squads (play_multiplayer_menu.rs `Setup::rules`).
//!
//! **WAITING FOR PEERS** (h_e3366b5d) is drawn from its record as the code fills it on the host
//! (FUN_000f3520, called as the page opens): the panel, the title, the host's console picture, which
//! FUN_000f3240 selects on the host, so it pulses from black to its own colours and back, a second a
//! cycle (its item's colour block: `CONSOLE_PULSE`, the code's reading), with "Xbox 1 (Host) / Your
//! Xbox Console" (h_f8f5f38a, FUN_000f3240: this console is the host, index 0) under it, the faint
//! ring between the consoles, the three rows of the sub-menu h_12ba26a5 (each row button's
//! `h_e854b791`) at the buttons' places, each "Xbox %d" (h_0aa82cee, 2 to 4) and "Not Joined"
//! (h_f5066a57: FUN_000f32e0, nobody's joined), and the session's name on the "%s" line (h_eb15d5be,
//! FUN_000f31e0: the parameters' +4). A row nobody joined is disabled (FUN_000f32e0 clears the button's
//! +0x28 bit 1, which its vtable +0x24, 0x109a40, hands to the row's items, FUN_000ffd60), so its texts
//! are in their styles' `color-disabled` and its picture in an item's default disabled colour, 100 100
//! 100 at 200 (FUN_000ee640; a picture's draw 0x103530 takes FUN_000ef3a0's colour). The words are
//! Reloaded's for the Xbox ones (the product owner's D2): "PC 1 (Host) / Your PC", "PC 2" to "PC 4"
//! (play_multiplayer_menu.rs `reloaded_words`); the console picture is the data's (h_ecc13de0, an
//! Xbox). Under the session's name, Reloaded's own place for its join code (#682's), empty until that
//! ticket fills it (`BF_HOST_CODE` shows one there). JOIN SESSION's client page (#789,
//! play_join_menu.rs) is the same record drawn here as FUN_000f3520 fills it on a client the host
//! hasn't admitted (`draw_peers` with `Seat::Client`): the picture unselected, "Xbox 1 (Host)" alone
//! (h_0f2e162a, "PC 1 (Host)" in D2's words), the joined session's name, the A legend disabled and the
//! title typing in with no clicks (the menu's sounds off).
//!
//! The keys of WAITING FOR PEERS: A or START (the game's goes on to JOIN with the peers that joined)
//! opens the message box (h_0ec41ef2) with Reloaded's "not available yet" line, A alone, whose A
//! brings the page back. B steps back a page with the session kept: the game's B handler (0xf5d60)
//! asks the host nothing there (it asks a client, "Leave System Link game?", callback 0xf974b529) and
//! the menu steps back (0x100e60); the question is the host's on SELECT MISSION (a match's) and SELECT
//! CAMPAIGN (a campaign's) once the session is up (0xf5ec2, 0xf5f65: network on, FUN_001ec340 the
//! host), "Leave System Link game?" (h_e76f4da1, "Leave the network game?" in D2's words) with A
//! Accept and B Back; its A ends the session and opens the main menu (0xf6050's 0xe3cedbb7:
//! FUN_000f3f70, FUN_000f3e30 with h_f228042f), here on MULTIPLAYER or CAMPAIGN, the entry the path
//! began from (Reloaded's choice: the game's main menu opens on its first item, 0x100d10); its B
//! leaves the page as it was. The session is "up" from WAITING FOR PEERS' first opening (the game
//! hosts as the page opens, 0xf51b0 from the open handler at 0xf472e, with no network session up);
//! before that SELECT MISSION's B steps back to SESSION NAME, SELECT CAMPAIGN's too.
//!
//! The game's status lines are left out: "Started session '%s'" (h_f6daa12f, FUN_000f50f0) and
//! "Created and joined session: %s" (h_e596a1f4, 0xf51b0) say a network session was made, and none
//! is; the log says what the page stands for instead.
//!
//! Test hooks: play_menu.rs's BF_MENU_SCREEN=host_name (SESSION NAME) and peers (WAITING FOR PEERS,
//! the session up), BF_MENU_PICK the mode (0 deathmatch, 1 squad deathmatch, 2 the campaign);
//! BF_MENU_PRESS drives the path (`type=`, `erase` and `done` the name); BF_HOST_CODE=<code> shows a
//! join code in its place.

use std::collections::HashMap;

use bevy::prelude::*;
use bf_viewer::bf::character::{LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuItem};

use super::super::mission::endmenu;
use super::super::pause_menu::Pulse;
use super::super::profiles::Profiles;
use super::campaign::{self, CampaignMenus, Step};
use super::text_entry::{self, Entered, Rules, TextEntry};
use super::{multiplayer, play, Asked, Assets2, Item, Menu, Say, Screen, Sfx, MAIN, MULTIPLAYER, S_CAMPAIGN, SND_ERROR, SND_MOVE, SND_OPEN,
            SND_SELECT};

/// WAITING FOR PEERS (game-options h_e3366b5d): the host's page before JOIN in the System Link
/// sequences (h_f3343d22, h_ef2b9292, h_e9d283fc).
const M_PEERS: u32 = 0xE336_6B5D;
/// The sub-menu each of WAITING FOR PEERS' three row buttons names (their `h_e854b791`): 300 x 60, a
/// console picture at (0, 0), the status at (130, 2), the console's name at (64, 32).
const M_PEERS_ROW: u32 = 0x12BA_26A5;
/// The menus the host's pages draw that the campaign path's don't (play_campaign_menus.rs `gather`
/// loads their pictures' textures: the console h_ecc13de0 and the ring h_143d194f).
pub(super) const MENUS: [u32; 2] = [M_PEERS, M_PEERS_ROW];
/// WAITING FOR PEERS' items the code fills (FUN_000f3520 finds them by name): this console's line
/// under its picture ("Xbox 1", h_e76d703d, at (104, 242), style h_f57d9843), the session's name ("%s",
/// h_0e1a54c6, at (200, 352), 330 x 20, style h_f28ce4f1: right-aligned) and the three rows (buttons
/// 200 x 20 at (218, 122), (278, 200), (218, 278)).
const I_HOST_LINE: u32 = 0xE131_2F33;
const I_SESSION_LINE: u32 = 0xEB15_D5BE;
const I_ROWS: [u32; 3] = [0xE44E_EEDF, 0xEFCE_7048, 0x12CC_84B5];
/// The row sub-menu's texts (FUN_000f32e0): the status ("Not Joined", h_f5066a57, its own text in the
/// data; style h_e4d778a1) and the console's name (empty in the data, "Xbox %d" by the code; style
/// h_f57d9843).
const I_ROW_STATUS: u32 = 0xFCE1_6CC8;
const I_ROW_NAME: u32 = 0x08FB_3FDF;
/// The legends' item names on the host's pages (ENTER NAME's and WAITING FOR PEERS' records): A
/// (h_0499ce0b: "Enter", "Select") and B (h_0e8204a4, "Back").
const I_LEGEND_A: u32 = 0x0499_CE0B;
const I_LEGEND_B: u32 = 0x0E82_04A4;
/// The host's line (FUN_000f3240 with this console the host): "Xbox 1 (Host)\nYour Xbox Console".
const S_HOST: u32 = 0xF8F5_F38A;
/// The same line on a client's page (FUN_000f3240 with any other index: #789's JOIN SESSION):
/// "Xbox 1 (Host)", h_0f2e162a.
const S_HOST_OF: u32 = 0x0F2E_162A;
/// A row's console name (FUN_000f32e0): "Xbox %d", the row's number from 2.
const S_CONSOLE: u32 = 0x0AA8_2CEE;
/// The session's name as the game makes it (FUN_000f50f0): "%s's Game " with the host profile's name.
const S_GAME_OF: u32 = 0x1516_5525;
/// The host's leave question (0xf5ec2, 0xf5f65: "Attention" over it): "Leave System Link game?".
const S_LEAVE: u32 = 0xE76F_4DA1;
/// SESSION NAME's title and line, Reloaded's own (the string table has no title for a session's
/// name: ENTER NAME, NEW CAMPAIGN NAME and NEW PROFILE NAME), after the game's ENTER NAME lines ("Enter
/// a name for your campaign", h_1512715a; "... for your player profile", h_e3935311).
const OWN_NAME_TITLE: &str = "SESSION NAME";
const OWN_NAME_LINE: &str = "Enter a name for your session";
/// A session name's longest, Reloaded's own: enough for the default of a profile's longest name (12,
/// ENTER NAME's h_1ef5b830) with "'s Game" after it. The game's buffer holds 64 (FUN_000f50f0).
const SESSION_MOST: usize = 19;
/// What SESSION NAME takes (play_text_entry.rs `Rules`): SESSION_MOST characters the field draws.
const NAME_RULES: Rules = Rules { longest: SESSION_MOST, accept: text_entry::field_char };
/// WAITING FOR PEERS' A, Reloaded's own line in the message box until network play lands (#612).
const OWN_PEERS_BOX: &str = "Network play isn't available yet: no one can join this session.";
/// The join code's place on WAITING FOR PEERS (#682 fills it; Reloaded's own: the data has none):
/// under the session's name, in its box's width and style (h_f28ce4f1, right-aligned), and its words.
const CODE_AT: Vec2 = Vec2::new(200.0, 374.0);
const OWN_CODE: &str = "Join code: %s";
/// A menu item's disabled colour when its style gives none (FUN_000ee640: 0xc8646464, 100 100 100 at
/// alpha 200): a row's console picture nobody's joined (the template's picture has no style); the join
/// page's portrait of a member a teammate has (#787, play_multiplayer_menu.rs `join_quadrants`).
pub(super) const DISABLED: Color = Color::srgba(100.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0, 200.0 / 255.0);
/// WAITING FOR PEERS' picture of this console (h_13e1ac63: its own piece, the texture h_ecc13de0
/// stretched to 128 x 64 at (72, 200); no style), which FUN_000f3240 selects on the host.
const I_HOST_PICTURE: u32 = 0x13E1_AC63;
/// The host's console picture's colour block, the one every menu item is made with (FUN_000ee640:
/// FUN_000b2020's colours, opaque black 0xff000000 to opaque white 0xffffffff, then its period set to
/// 0.5 s, the pause menu's `Pulse`'s, and its mode to 0, back and forth), at black as the items are
/// made. FUN_000f3240 selects the picture on the host (FUN_000ef210 with CL 1, 0xf328e-0xf329d), the
/// menu's update steps a selected item's block by its frame time (0x10071e) and a selected, enabled
/// item with the pulse bit (FUN_000ee640's default) draws in the block's colour (FUN_000ef3a0,
/// FUN_000b2110; the picture's draw 0x103530). So the picture pulses from black to its own colours and
/// back, a second a cycle: the code's reading, no take shows the page.
const CONSOLE_PULSE: [[u8; 4]; 2] = [[0, 0, 0, 255], [255, 255, 255, 255]];

/// The host's console picture on WAITING FOR PEERS, pulsing (`animate`, `CONSOLE_PULSE`).
#[derive(Component)]
pub(super) struct ConsolePulse;

/// What the session is of: the mode's panel's HOST SESSION (a deathmatch or a squad deathmatch) or
/// CAMPAIGN TYPE's (D5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Deathmatch,
    SquadDeathmatch,
    Campaign,
}

impl Mode {
    /// A match's mode by its level kind (the panel's: play_menu.rs `Menu::kind`).
    pub fn of_kind(kind: u32) -> Mode {
        if kind == LEVEL_SQUAD_DEATHMATCH { Mode::SquadDeathmatch } else { Mode::Deathmatch }
    }

    /// A match's mode (the panels'), not the campaign's.
    pub(super) fn is_match(self) -> bool {
        self != Mode::Campaign
    }

    /// Its word in the log.
    pub(super) fn word(self) -> &'static str {
        match self {
            Mode::Deathmatch => "deathmatch",
            Mode::SquadDeathmatch => "squad deathmatch",
            Mode::Campaign => "campaign",
        }
    }
}

/// The host's own screens (play_menu.rs `Screen::Host`); WAITING FOR PEERS and its boxes carry the
/// mode, which their parent depends on (`b_target`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    /// SESSION NAME, Reloaded's own page after SELECT PROFILE
    Name,
    /// WAITING FOR PEERS (h_e3366b5d)
    Peers(Mode),
    /// WAITING FOR PEERS' "not available yet" box
    Box(Mode),
    /// the host's leave question, from SELECT MISSION (a match's) or SELECT CAMPAIGN (the campaign's)
    /// with the session up
    Leave(Mode),
}

/// Something of the host's pages to point at with the mouse (play_menu.rs `Item::Host`): a key of
/// SESSION NAME's keyboard (its index in the data), or a legend (A, B).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Key(usize),
    Select,
    Back,
}

/// The host's session as the pages set it up (kept in the `Menu`): what it's of (None: not hosting),
/// SESSION NAME's entry, the default name it opened on, the name taken, whether it's up (WAITING FOR
/// PEERS has opened) and its join code (#682's; `BF_HOST_CODE`).
#[derive(Clone, Debug, Default)]
pub struct Host {
    pub mode: Option<Mode>,
    pub entry: TextEntry,
    pub default: String,
    pub session: String,
    pub up: bool,
    pub code: Option<String>,
}

/// Whose WAITING FOR PEERS it is, as FUN_000f3520 tells by this console's index: the host's (0) or a
/// client's the host hasn't admitted yet (-1: #789's JOIN SESSION, play_join_menu.rs), each with the
/// session's name (FUN_000f31e0: the session parameters' +4, on a client the joined session's).
#[derive(Clone, Copy, Debug)]
pub(super) enum Seat<'a> {
    /// this PC hosts, with its join code (#682's; `BF_HOST_CODE`)
    Host { session: &'a str, code: Option<&'a str> },
    /// this PC has asked to join the session
    Client { session: &'a str },
}

/// BF_HOST_CODE: a join code shown in its place on WAITING FOR PEERS (none without it).
fn code_hook() -> Option<String> {
    std::env::var("BF_HOST_CODE").ok().map(|c| c.trim().to_string()).filter(|c| !c.is_empty())
}

/// The game's name for a session hosted by `profile` (FUN_000f50f0's "%s's Game ", h_15165525), its
/// trailing space left off (it would stand selected at the field's end and shift the right-aligned
/// line on WAITING FOR PEERS).
fn default_name(strings: &HashMap<u32, String>, profile: &str) -> String {
    let format = strings.get(&S_GAME_OF).filter(|s| s.contains("%s")).cloned().unwrap_or_else(|| "%s's Game ".into());
    format.replacen("%s", profile, 1).trim().to_string()
}

/// HOST SESSION chosen (`mode`: the panel's match, or CAMPAIGN TYPE's): a new session, and SELECT
/// PROFILE on the profile in force with the select sound, the sequences' first page
/// (play_campaign_menus.rs `open_profiles`; a match's host starts the path's choices afresh).
pub fn open(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, mode: Mode, cm: &CampaignMenus, profiles: &Profiles) {
    menu.host = Host { mode: Some(mode), code: code_hook(), ..default() };
    campaign::open_profiles(commands, sfx, menu, cm, profiles, mode.is_match());
}

/// SELECT PROFILE's A on a profile (or New Profile's PROFILE OPTIONS' Accept) while hosting: the
/// session's name made from the profile's (`default_name`, as FUN_000f50f0 makes it there: at the end
/// of SELECT PROFILE's A, FUN_000f55b0, and for a new profile from SELECT PROFILE's return handler,
/// 0xf6700, at 0xf6737 while New Profile's flag [0x469a04] is set) and SESSION NAME opened on it,
/// standing selected on DONE. The caller has played the select sound.
pub fn name_session(menu: &mut Menu, cm: &CampaignMenus, strings: &HashMap<u32, String>, profile: &str) {
    let default = default_name(strings, profile);
    let Some((_, kb)) = cm.menus.menus.get(&campaign::M_NAME).and_then(text_entry::keyboard_of) else { return };
    menu.host.entry = TextEntry::start(default.clone(), kb);
    menu.host.default = default;
    menu.screen = Screen::Host(Page::Name);
}

/// SELECT PROFILE's B while hosting: back where HOST SESSION was chosen, the mode's panel on it or
/// CAMPAIGN TYPE (on it: the path's button stays), the session dropped. False when not hosting (the
/// campaign path's own B).
pub fn leave_profiles(menu: &mut Menu) -> bool {
    let Some(mode) = menu.host.mode else { return false };
    menu.host = Host::default();
    if mode.is_match() {
        menu.screen = Screen::MatchType;
        menu.match_type = multiplayer::PANEL_HOST;
    } else {
        menu.screen = Screen::Campaign(Step::Type);
    }
    true
}

/// SELECT MISSION's B while hosting a match: the leave question once the session is up, else back to
/// SESSION NAME (the page before it on the host's path). False when not hosting a match.
pub fn back_from_missions(menu: &mut Menu) -> bool {
    match menu.host.mode {
        Some(mode) if mode.is_match() => {
            menu.screen = Screen::Host(if menu.host.up { Page::Leave(mode) } else { Page::Name });
            true
        }
        _ => false,
    }
}

/// SELECT CAMPAIGN's B while hosting the campaign: the leave question once the session is up (0xf5f65),
/// else back to SESSION NAME. False when not hosting the campaign.
pub fn back_from_campaigns(menu: &mut Menu) -> bool {
    if menu.host.mode != Some(Mode::Campaign) {
        return false;
    }
    menu.screen = Screen::Host(if menu.host.up { Page::Leave(Mode::Campaign) } else { Page::Name });
    true
}

/// The page after `mode`'s last one before JOIN (DEATHMATCH RULES' A, SELECT SQUAD's, the campaign's
/// SELECT DIFFICULTY's or SELECT MISSION's) while hosting that mode: WAITING FOR PEERS in JOIN's place,
/// the session up (`open_peers`). False when not hosting `mode` (the caller opens JOIN).
pub fn peers_instead(menu: &mut Menu, mode: Mode) -> bool {
    if menu.host.mode != Some(mode) {
        return false;
    }
    open_peers(menu, mode);
    true
}

/// WAITING FOR PEERS opened: the session is up from now (the game hosts as the page first opens,
/// 0xf51b0), said in the log the first time.
fn open_peers(menu: &mut Menu, mode: Mode) {
    if !menu.host.up {
        println!("host: WAITING FOR PEERS for \"{}\" ({}): no network yet, nobody can join (#612)", menu.host.session, mode.word());
    }
    menu.host.up = true;
    menu.screen = Screen::Host(Page::Peers(mode));
}

/// The screen B goes back to from a host page (play_menu.rs `b_target`): SESSION NAME to SELECT
/// PROFILE; WAITING FOR PEERS to DEATHMATCH RULES, SELECT SQUAD, or the campaign's SELECT MISSION
/// (whose own parent is SELECT DIFFICULTY, where B goes when the path passed the mission list); its box
/// to it; the leave question to SELECT MISSION or SELECT CAMPAIGN.
pub fn b_target(page: Page) -> Screen {
    match page {
        Page::Name => Screen::Campaign(Step::Profile),
        Page::Peers(Mode::Deathmatch) => Screen::Setup,
        Page::Peers(Mode::SquadDeathmatch) => Screen::Teams,
        Page::Peers(Mode::Campaign) => Screen::Campaign(Step::SelectMission),
        Page::Box(mode) => Screen::Host(Page::Peers(mode)),
        Page::Leave(Mode::Campaign) => Screen::Campaign(Step::Slot),
        Page::Leave(_) => Screen::Missions,
    }
}

/// A shared screen's parent on the host's path, beside its own (play_menu.rs `stepped_back` walks
/// both): SELECT PROFILE's is the mode's panel (a match's host comes from there), SELECT MISSION's and
/// SELECT CAMPAIGN's SESSION NAME.
pub fn parent(screen: Screen) -> Option<Screen> {
    match screen {
        Screen::Campaign(Step::Profile) => Some(Screen::MatchType),
        Screen::Missions | Screen::Campaign(Step::Slot) => Some(Screen::Host(Page::Name)),
        _ => None,
    }
}

/// Whether `screen` takes the PC's typing (play_menu.rs `input`: SESSION NAME's).
pub fn typing(screen: Screen) -> bool {
    screen == Screen::Host(Page::Name)
}

/// A host page takes the frame's presses (see the module notes): SESSION NAME's `name_input`, the
/// other pages' `answer`.
#[allow(clippy::too_many_arguments)]
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, page: Page, path: &mut campaign::PathParams,
             opts: &mut super::options::OptionsParams) {
    match page {
        Page::Name => name_input(commands, menu, asked, sfx, assets, path, opts),
        _ => answer(commands, menu, asked, sfx, page),
    }
}

/// SESSION NAME's presses (`input`): its keyboard (`TextEntry::input`), B back to SELECT PROFILE, DONE
/// the name taken (an empty one puts the default back, standing selected, with the error sound) and
/// on to SELECT MISSION for a match (with the select and open sounds, as the panel's local match; the
/// error sound if the level list has none of its maps) or SELECT CAMPAIGN for the campaign
/// (play_campaign_menus.rs `open_campaigns`).
fn name_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2, path: &mut campaign::PathParams,
              opts: &mut super::options::OptionsParams) {
    let Some(cm) = path.cm() else { return };
    let Some((_, kb)) = cm.menus.menus.get(&campaign::M_NAME).and_then(text_entry::keyboard_of) else { return };
    match menu.host.entry.input(commands, sfx, kb, asked, &assets.strings, &NAME_RULES) {
        Entered::Nothing => {}
        Entered::Back => menu.screen = Screen::Campaign(Step::Profile),
        Entered::Done => {
            let name = menu.host.entry.text.trim().to_string();
            if name.is_empty() {
                menu.host.entry = TextEntry::start(menu.host.default.clone(), kb);
                play(commands, sfx, SND_ERROR);
                return;
            }
            // (the name stands selected when the page comes back: B from the next page)
            menu.host.entry.text = name.clone();
            menu.host.entry.fresh = true;
            menu.host.session = name;
            match menu.host.mode {
                Some(Mode::Campaign) => campaign::open_campaigns(commands, sfx, menu, path, opts),
                Some(_) if assets.maps.get(&menu.kind).is_some_and(|m| !m.is_empty()) => {
                    menu.screen = Screen::Missions;
                    play(commands, sfx, SND_SELECT);
                    play(commands, sfx, SND_OPEN);
                }
                _ => play(commands, sfx, SND_ERROR),
            }
        }
    }
}

/// WAITING FOR PEERS', its box's and the leave question's presses (`input`; SESSION NAME's are
/// `name_input`'s). WAITING FOR PEERS: A (START) its box with the select sound, B back a page (a
/// campaign's to the page before JOIN CAMPAIGN's place: `campaign::before_join`). The box: A back to
/// the page. The leave question: A leaves (`leave`), B back to the page it was asked on.
fn answer(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, page: Page) {
    match page {
        Page::Name => {}
        Page::Peers(mode) => {
            if asked.select {
                menu.screen = Screen::Host(Page::Box(mode));
                play(commands, sfx, SND_SELECT);
            } else if asked.back {
                menu.screen = match b_target(page) {
                    Screen::Campaign(_) => Screen::Campaign(campaign::before_join(&menu.path)),
                    s => s,
                };
            }
        }
        Page::Box(mode) => {
            if asked.select {
                menu.screen = Screen::Host(Page::Peers(mode));
                play(commands, sfx, SND_SELECT);
            }
        }
        Page::Leave(mode) => {
            if asked.select {
                leave(commands, sfx, menu, mode);
            } else if asked.back {
                menu.screen = b_target(page);
            }
        }
    }
}

/// The leave question's A (0xf6050's 0xe3cedbb7: FUN_000f3f70 ends the session, FUN_000f3e30 opens the
/// main menu, h_f228042f): the session dropped and the main menu, with the select sound. It opens on
/// the entry the path began from, MULTIPLAYER or CAMPAIGN: Reloaded's choice, as its main menu has
/// MULTIPLAYER where the game's has DEATHMATCH and SQUAD DEATHMATCH (the game's opens h_f228042f on its
/// first item, 0x100d10: a menu opens on its first selectable item).
fn leave(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, mode: Mode) {
    println!("host: left the session \"{}\" ({})", menu.host.session, mode.word());
    menu.host = Host::default();
    let entry = if mode.is_match() { MULTIPLAYER } else { Say::Game(S_CAMPAIGN) };
    menu.screen = Screen::Main;
    menu.main = MAIN.iter().position(|m| m.0 == entry).unwrap_or(0);
    play(commands, sfx, SND_SELECT);
}

/// The mouse on a host page (play_menu.rs `input`, for a press or, the cursor moved, a hover):
/// pointing at a key of SESSION NAME's keyboard selects it (the move sound), a click types it; a click
/// on a legend does its button (A, B), on the boxes' too (the message box's legends are the campaign
/// path's targets: `campaign::message_box_words`). The menu is changed only when something is.
#[allow(clippy::too_many_arguments)]
pub fn point(commands: &mut Commands, menu: &mut ResMut<Menu>, sfx: &Sfx, item: Item, click: bool, asked: &mut Asked, cm: Option<&CampaignMenus>) {
    match item {
        Item::Host(Target::Key(k)) => {
            let Some((_, kb)) = cm.and_then(|cm| cm.menus.menus.get(&campaign::M_NAME)).and_then(text_entry::keyboard_of) else { return };
            if menu.host.entry.key != k && k < kb.keys.len() {
                menu.host.entry.point(k, kb);
                play(commands, sfx, SND_MOVE);
            }
            asked.select |= click;
        }
        Item::Host(Target::Select) | Item::Campaign(campaign::Target::Legend(campaign::Legend::Select)) if click => asked.select = true,
        Item::Host(Target::Back) | Item::Campaign(campaign::Target::Legend(campaign::Legend::Back)) if click => asked.back = true,
        _ => {}
    }
}

/// A legend's mouse target on a host page.
fn target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: Target) {
    commands.spawn((Button, Item::Host(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// What a legend item asks when clicked (A, B), by its name.
fn legend_target(item: &MenuItem) -> Option<Target> {
    match item.name {
        I_LEGEND_A => Some(Target::Select),
        I_LEGEND_B => Some(Target::Back),
        _ => None,
    }
}

/// Build a host page (play_menu.rs `build` calls it when the menu changes; `opened`: it has just
/// opened): SESSION NAME (`text_entry::build` with Reloaded's title and line), WAITING FOR PEERS
/// (`draw_peers`), or one of the message boxes alone over the background as the campaign path's are
/// (`campaign::message_box_words`): the "not available yet" line with A alone, the leave question
/// with A and B.
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, host: &Host, page: Page,
             opened: bool) {
    match page {
        Page::Name => {
            let Some(menu) = cm.menus.menus.get(&campaign::M_NAME) else {
                eprintln!("menu: game-options has no menu h_{:08x}", campaign::M_NAME);
                return;
            };
            let (keys, legends) = text_entry::build(commands, screen, cm, strings, sfx, menu, &host.entry, &NAME_RULES, (OWN_NAME_TITLE, OWN_NAME_LINE),
                                                    opened);
            for (k, at, size) in keys {
                target(commands, screen, at, size, Target::Key(k));
            }
            for item in &legends {
                if let Some(t) = legend_target(item) {
                    target(commands, screen, menu.at + item.at, item.size, t);
                }
            }
        }
        Page::Peers(_) => {
            let seat = Seat::Host { session: &host.session, code: host.code.as_deref() };
            for (item, lit) in draw_peers(commands, screen, cm, strings, seat) {
                if let (true, Some(t)) = (lit, legend_target(&item)) {
                    target(commands, screen, item.at, item.size, t);
                }
            }
        }
        Page::Box(_) | Page::Leave(_) => {
            let Some(menu) = cm.menus.menus.get(&super::options::M_MESSAGE_BOX) else {
                eprintln!("menu: game-options has no message box (h_{:08x})", super::options::M_MESSAGE_BOX);
                return;
            };
            let (words, both) = match page {
                Page::Leave(_) => (multiplayer::reloaded_words(&campaign::string(strings, S_LEAVE)), true),
                _ => (OWN_PEERS_BOX.to_string(), false),
            };
            campaign::message_box_words(commands, screen, cm, strings, menu, &words, both);
        }
    }
}

/// WAITING FOR PEERS (see the module notes) from its record, as FUN_000f3520 fills it for `seat`: the
/// pictures (the panel, the host's console, the ring), each row's sub-menu at its button's place
/// (nobody joined: disabled), the typed title, the host's line and the session's name in their styles'
/// normal colours (the code fills and enables them), and the A Select and B Back legends. On the host
/// its console picture pulses (FUN_000f3240 selects it), its line is "Xbox 1 (Host)\nYour Xbox Console"
/// and the join code has its place; on a client (#789) the picture is left unselected, in its own
/// colours, the line is "Xbox 1 (Host)" (h_0f2e162a), the A legend is disabled (FUN_000f3520 on a
/// client, 0xf3757-0xf37a5: the legend h_0499ce0b found among the menu's items at 0xf376c, its enabled
/// bit, +0x28 bit 1, cleared at 0xf379d and its vtable +0x24 run at 0xf37a2: only the host goes on) and
/// the title types in with no clicks (the menu's sound bit, +0x66 bit 0, cleared at 0xf37a5, or at
/// 0xf377f-0xf3786 without the legend; the typing text clicks only with it set, 0x10aa85: `Quiet`).
/// Returns the legends' items, placed on the screen, each with whether it's lit, for the caller's
/// mouse targets (none without the record).
pub(super) fn draw_peers(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, seat: Seat)
                         -> Vec<(MenuItem, bool)> {
    let Some(menu) = cm.menus.menus.get(&M_PEERS) else {
        eprintln!("menu: game-options has no menu h_{M_PEERS:08x}");
        return vec![];
    };
    let (session, code, host_line, client) = match seat {
        Seat::Host { session, code } => (session, code, S_HOST, false),
        Seat::Client { session } => (session, None, S_HOST_OF, true),
    };
    let none = |_: u32| None;
    // (the pictures in the record's order: the panel, this console's, pulsing on the host, the ring)
    for item in menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Picture { .. })) {
        if item.name == I_HOST_PICTURE && !client {
            console_picture(commands, screen, cm, menu.at, item);
        } else {
            let one = GameMenu { items: vec![item.clone()], ..default() };
            campaign::pictures(commands, screen, cm, &one, menu.at, &none, None);
        }
    }
    if let Some(row) = cm.menus.menus.get(&M_PEERS_ROW) {
        for (k, name) in I_ROWS.iter().enumerate() {
            let Some(button) = menu.items.iter().find(|i| i.name == *name) else { continue };
            peer_row(commands, screen, cm, strings, row, menu.at + button.at + row.at, k + 2);
        }
    }
    // (the title types in as the path's titles do, a client's silently; the two lines the code fills
    // are drawn below)
    let filled = |name: u32| if matches!(name, I_HOST_LINE | I_SESSION_LINE) { Some(None) } else { None };
    let texts = campaign::texts(commands, screen, cm, strings, menu, menu.at, &[], &filled);
    if client {
        for e in texts {
            commands.entity(e).insert(campaign::Quiet);
        }
    }
    // (the "%s" line, h_0e1a54c6, is the session's name as it is: FUN_000f31e0)
    let host_line = multiplayer::reloaded_words(&campaign::string(strings, host_line));
    for (name, text) in [(I_HOST_LINE, host_line), (I_SESSION_LINE, session.to_string())] {
        if let Some(item) = menu.items.iter().find(|i| i.name == name) {
            enabled_text(commands, screen, cm, menu.at, item, &text);
        }
    }
    if let (Some(code), Some(item)) = (code, menu.items.iter().find(|i| i.name == I_SESSION_LINE)) {
        let line = MenuItem { at: CODE_AT, ..item.clone() };
        enabled_text(commands, screen, cm, menu.at, &line, &OWN_CODE.replacen("%s", code, 1));
    }
    let mut legends = vec![];
    for item in &menu.items {
        if let ItemKind::Legend { button, label } = item.kind {
            let lit = !(client && item.name == I_LEGEND_A);
            campaign::legend(commands, screen, cm, strings, menu.at, item, button, label, lit);
            legends.push((MenuItem { at: menu.at + item.at, ..item.clone() }, lit));
        }
    }
    legends
}

/// This console's picture on WAITING FOR PEERS (`item`, h_13e1ac63, at `origin`): its piece's texture
/// at the piece's size (stretched, as the data has it), marked to pulse (`animate` gives it its
/// block's colour in the frame it's made: it runs after `build`). The piece's own colour is white, so
/// the block's is the picture's.
fn console_picture(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem) {
    let ItemKind::Picture { piece: Some(pc), .. } = &item.kind else { return };
    let Some((image, own)) = cm.images.get(&pc.texture) else { return };
    let size = if pc.stretched { pc.size } else { *own };
    let e = campaign::picture(commands, screen, image, origin + item.at + pc.at, size, console_colour(Pulse::START), false, !pc.flipped);
    commands.entity(e).insert(ConsolePulse);
}

/// The host's console picture's colour with its block at `pulse` (`CONSOLE_PULSE`): FUN_000b2110's mix
/// of the block's two colours (the pause menu's `Pulse::mix`).
fn console_colour(pulse: Pulse) -> Color {
    let [r, g, b, a] = pulse.mix(CONSOLE_PULSE[0], CONSOLE_PULSE[1]);
    Color::srgba_u8(r, g, b, a)
}

/// The host's console picture pulsing on WAITING FOR PEERS (`ConsolePulse`; play_menu.rs runs it after
/// `build`, beside the campaign path's `animate`): its block (`pulse`, at black, `Pulse::START`, until
/// the page first opens) stepped by the menu's frame time while the page is shown (FUN_000b2070's mode
/// 0, the pause menu's `Pulse::step`), and not rewound when the page opens again: the item's block
/// runs only while it's selected and carries on from its phase (0x10071e).
pub fn animate(time: Res<Time>, mut pulse: Local<Option<Pulse>>, mut pictures: Query<&mut ImageNode, With<ConsolePulse>>) {
    if pictures.is_empty() {
        return;
    }
    let block = pulse.get_or_insert(Pulse::START);
    block.step(time.delta_secs());
    let colour = console_colour(*block);
    for mut image in &mut pictures {
        if image.color != colour {
            image.color = colour;
        }
    }
}

/// A static text the code fills and leaves enabled: drawn in its style's `color-normal` (FUN_000ef3a0),
/// not the disabled colour `endmenu::text_item` gives a static text by default.
fn enabled_text(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, text: &str) {
    let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
    let normal = style.color.map(|c| vec![campaign::rgba(c)]);
    endmenu::text_item(commands, screen, origin, item, &style, text, normal, 0.0);
}

/// A row of WAITING FOR PEERS nobody has joined (FUN_000f32e0 on the host): the sub-menu `row` at
/// `origin`, its console picture in the default disabled colour, "Not Joined" and "Xbox `number`" (in
/// D2's words, "PC 2") in their styles' disabled colours.
fn peer_row(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, row: &GameMenu, origin: Vec2, number: usize) {
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, row, origin, &none, Some(DISABLED));
    for item in &row.items {
        let ItemKind::Text(id) = item.kind else { continue };
        let text = match item.name {
            I_ROW_NAME => multiplayer::reloaded_words(&campaign::string(strings, S_CONSOLE).replacen("%d", &number.to_string(), 1)),
            I_ROW_STATUS => campaign::string(strings, id),
            _ => continue,
        };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let disabled = style.disabled.map(|c| vec![campaign::rgba(c)]);
        endmenu::text_item(commands, screen, origin, item, &style, &text, disabled, 0.0);
    }
}

/// BF_MENU_SCREEN's host pages (play_menu.rs `shot`): `host_name` (SESSION NAME on `profile`'s default
/// name) or `peers` (WAITING FOR PEERS, the session up under that name), hosting the mode `pick` (0
/// deathmatch, 1 squad deathmatch, 2 the campaign), the selections behind it as the path leaves them.
pub fn for_shot(menu: &mut Menu, which: &str, pick: Option<usize>, strings: &HashMap<u32, String>, cm: Option<&CampaignMenus>, profile: &str) {
    let mode = [Mode::Deathmatch, Mode::SquadDeathmatch, Mode::Campaign][pick.unwrap_or(0).min(2)];
    let name = default_name(strings, profile);
    let entry = cm.and_then(|cm| cm.menus.menus.get(&campaign::M_NAME)).and_then(text_entry::keyboard_of)
        .map(|(_, kb)| TextEntry::start(name.clone(), kb)).unwrap_or_default();
    menu.host = Host { mode: Some(mode), entry, default: name.clone(), session: name, up: which == "peers", code: code_hook() };
    if mode.is_match() {
        menu.main = multiplayer::main_entry();
        menu.multi = if mode == Mode::SquadDeathmatch { 1 } else { 0 };
        menu.kind = if mode == Mode::SquadDeathmatch { LEVEL_SQUAD_DEATHMATCH } else { LEVEL_DEATHMATCH };
        menu.match_type = multiplayer::PANEL_HOST;
    } else {
        menu.main = MAIN.iter().position(|m| m.0 == Say::Game(S_CAMPAIGN)).unwrap_or(0);
        menu.path = campaign::hosting_path();
    }
    menu.screen = Screen::Host(if which == "peers" { Page::Peers(mode) } else { Page::Name });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The session's default name is the game's "%s's Game " with the host profile's name, its
    /// trailing space left off; a 12-letter name's fits SESSION_MOST.
    #[test]
    fn the_default_name_is_the_games() {
        let strings: HashMap<u32, String> = [(S_GAME_OF, "%s's Game ".to_string())].into();
        assert_eq!(default_name(&strings, "Tex"), "Tex's Game");
        assert_eq!(default_name(&HashMap::new(), "DEFAULT"), "DEFAULT's Game");
        assert_eq!(default_name(&strings, "ABCDEFGHIJKL").chars().count(), SESSION_MOST);
    }

    /// D2's words on WAITING FOR PEERS and the leave question (the string table's texts).
    #[test]
    fn the_pages_say_reloaded_words() {
        assert_eq!(multiplayer::reloaded_words("Xbox 1 (Host)\nYour Xbox Console"), "PC 1 (Host)\nYour PC");
        assert_eq!(multiplayer::reloaded_words("Xbox %d").replacen("%d", "3", 1), "PC 3");
        assert_eq!(multiplayer::reloaded_words("Leave System Link game?"), "Leave the network game?");
    }

    /// The host's way through its pages: HOST SESSION's SELECT PROFILE, SESSION NAME, the match's or
    /// the campaign's pages, WAITING FOR PEERS in JOIN's place; B steps back, and once the session is up
    /// SELECT MISSION's (SELECT CAMPAIGN's) B asks to leave, whose A goes to the main menu.
    #[test]
    fn the_host_walks_its_pages() {
        let mut menu = Menu { kind: LEVEL_DEATHMATCH, ..default() };
        menu.host = Host { mode: Some(Mode::Deathmatch), session: "LAN".into(), ..default() };
        assert!(back_from_missions(&mut menu));
        assert_eq!(menu.screen, Screen::Host(Page::Name), "before the session is up, SELECT MISSION's B is SESSION NAME");
        assert!(!peers_instead(&mut menu, Mode::SquadDeathmatch), "a deathmatch's host has no squad page");
        assert!(peers_instead(&mut menu, Mode::Deathmatch));
        assert_eq!((menu.screen, menu.host.up), (Screen::Host(Page::Peers(Mode::Deathmatch)), true));
        assert_eq!(b_target(Page::Peers(Mode::Deathmatch)), Screen::Setup);
        assert!(back_from_missions(&mut menu));
        assert_eq!(menu.screen, Screen::Host(Page::Leave(Mode::Deathmatch)), "then it asks to leave");
        assert!(!back_from_campaigns(&mut menu), "the campaign's B is its own");
        assert!(leave_profiles(&mut menu));
        assert_eq!((menu.screen, menu.match_type, menu.host.mode), (Screen::MatchType, multiplayer::PANEL_HOST, None));
        assert!(!back_from_missions(&mut menu), "a local match's B is its own");
        let mut menu = Menu::default();
        menu.host = Host { mode: Some(Mode::Campaign), ..default() };
        assert!(back_from_campaigns(&mut menu));
        assert_eq!(menu.screen, Screen::Host(Page::Name));
        assert!(peers_instead(&mut menu, Mode::Campaign));
        assert!(back_from_campaigns(&mut menu));
        assert_eq!(menu.screen, Screen::Host(Page::Leave(Mode::Campaign)));
        assert_eq!(b_target(Page::Leave(Mode::Campaign)), Screen::Campaign(Step::Slot));
        assert!(leave_profiles(&mut menu));
        assert_eq!(menu.screen, Screen::Campaign(Step::Type));
    }

    /// The presses of the pages past SESSION NAME, through `answer` (what `input` hands them to): the
    /// leave question's A drops the session and opens the main menu on the path's entry, its B goes
    /// back to the page it was asked on; WAITING FOR PEERS' A opens its box and the box's A closes it;
    /// WAITING FOR PEERS' B steps back a page with the session kept (a new campaign's to SELECT
    /// DIFFICULTY, `campaign::before_join`).
    #[test]
    fn the_boxes_answer() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Sfx::default());
        let run = |world: &mut World, menu: Menu, asked: Asked| -> Menu {
            world.insert_resource(menu);
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>| {
                let Screen::Host(page) = menu.screen else { return };
                answer(&mut commands, &mut menu, &asked, &sfx, page);
            }).expect("answer");
            world.remove_resource::<Menu>().expect("menu")
        };
        let hosting = |mode, page| {
            let mut m = Menu { screen: Screen::Host(page), ..default() };
            m.host = Host { mode: Some(mode), up: true, ..default() };
            m
        };
        let select = || Asked { select: true, ..default() };
        let back = || Asked { back: true, ..default() };
        let left = run(&mut world, hosting(Mode::SquadDeathmatch, Page::Leave(Mode::SquadDeathmatch)), select());
        assert_eq!((left.screen, MAIN[left.main].0, left.host.mode), (Screen::Main, MULTIPLAYER, None));
        let left = run(&mut world, hosting(Mode::Campaign, Page::Leave(Mode::Campaign)), select());
        assert_eq!((left.screen, MAIN[left.main].0), (Screen::Main, Say::Game(S_CAMPAIGN)));
        let kept = run(&mut world, hosting(Mode::Deathmatch, Page::Leave(Mode::Deathmatch)), back());
        assert_eq!((kept.screen, kept.host.up), (Screen::Missions, true));
        let boxed = run(&mut world, hosting(Mode::Deathmatch, Page::Peers(Mode::Deathmatch)), select());
        assert_eq!(boxed.screen, Screen::Host(Page::Box(Mode::Deathmatch)));
        let closed = run(&mut world, boxed, select());
        assert_eq!(closed.screen, Screen::Host(Page::Peers(Mode::Deathmatch)));
        let stepped = run(&mut world, hosting(Mode::SquadDeathmatch, Page::Peers(Mode::SquadDeathmatch)), back());
        assert_eq!((stepped.screen, stepped.host.up), (Screen::Teams, true));
        let mut campaign = hosting(Mode::Campaign, Page::Peers(Mode::Campaign));
        campaign.path = campaign::hosting_path();
        let stepped = run(&mut world, campaign, back());
        assert_eq!((stepped.screen, stepped.host.up), (Screen::Campaign(Step::Difficulty), true));
    }

    /// The host's console picture's block, stepped as `animate` steps it: black as it's made (the
    /// block's colour A), white half a second on, black again at one (FUN_000b2070's mode 0 with
    /// FUN_000ee640's 0.5 s period), half way between at a quarter going up and at three quarters
    /// coming down.
    #[test]
    fn the_console_pulses() {
        let rgba = |p: Pulse| console_colour(p).to_srgba().to_u8_array();
        let mut block = Pulse::START;
        assert_eq!(rgba(block), [0, 0, 0, 255]);
        block.step(0.25);
        let up = rgba(block);
        assert_eq!(up, [127, 127, 127, 255], "half way up");
        block.step(0.25);
        assert_eq!(rgba(block), [255, 255, 255, 255]);
        block.step(0.25);
        assert_eq!((rgba(block), block.rate < 0.0), (up, true), "half way down");
        block.step(0.25);
        assert_eq!(rgba(block), [0, 0, 0, 255], "a second a cycle");
    }
}
