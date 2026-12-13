//! The front end's campaign path (#226; viewer/docs/menu.md § Campaign): CAMPAIGN on the main
//! menu, then CAMPAIGN TYPE, SELECT PROFILE, SELECT CAMPAIGN, ENTER NAME, SELECT DIFFICULTY and
//! JOIN CAMPAIGN, as take01 goes through them (todo/28-tutorial/, 6.8-35.4 s); START on JOIN
//! CAMPAIGN starts the campaign taken (a new one or a saved one, #741) at the difficulty chosen: its
//! zone's briefing movies (play_briefing.rs), LOADING and the zone (a new campaign's the tutorial). A
//! child of play_menu.rs.
//!
//! The screens are game-options' menus, drawn from their data (bf/menus.rs) in the game's font
//! records (play_fonts.rs), the static texts as the end screen draws them (play_endmenu.rs
//! `text_item`):
//!  * CAMPAIGN TYPE (h_f9728897): five buttons under the headings SINGLE XBOX CONSOLE and SYSTEM
//!    LINK, each button's description its buddy-control. CAMPAIGN's event-script (event 2, action
//!    1) runs the menu sequence h_0ff0b19d: SELECT PROFILE (h_14761942), SELECT CAMPAIGN
//!    (h_e61ae053), SELECT DIFFICULTY (h_1a6884c5), SELECT MISSION (h_16ddaa42), JOIN CAMPAIGN
//!    (h_0130d4e8). A new campaign has one mission open: take01 goes from SELECT DIFFICULTY to
//!    JOIN CAMPAIGN. ENTER NAME (h_e37b5c35) opens from SELECT CAMPAIGN's "New Campaign".
//!  * SELECT PROFILE and SELECT CAMPAIGN: a listbox (display-count rows in its height, each row
//!    centred; a longer list scrolls, the selection kept in view: SELECT CAMPAIGN's window moves only
//!    when the row picked is pushed past one of its edges, 0x102e60, `ListWindow`) the code fills: the
//!    profiles DEFAULT, INVERTED (profile-default.xmb's and profile-inverted.xmb's profile-id), the made
//!    ones and "New Profile" (FUN_00101a30; #744, play_profiles.rs), opening on the profile in force;
//!    the campaigns saved, then "New Campaign" (FUN_000f1430; #741: the store's list, play_saves.rs),
//!    opening from SELECT PROFILE on the install file's last campaign, else the first row, and back from
//!    a later screen on the campaign taken (take06 36.8 s).
//!  * SELECT PROFILE's buttons (#744): A takes the profile (FUN_000f55b0: in force, play_profiles.rs) or
//!    starts New Profile; Y is New Profile from any row (0xf66b0); X on a made profile asks "Are you sure
//!    you wish to delete this profile and lose its settings?" (FUN_00101e50: the message box alone over the
//!    background, take03 2.8 s; A deletes, FUN_00101e10, B keeps) and does nothing on the built-ins and New
//!    Profile, whose Delete Profile legend is grey (take03 17.3 s). New Profile (FUN_00101d30) opens the
//!    profile's ENTER NAME (h_105c24bb) on "PLAYER" and the first free number (0x7e310; take01 15.0 s), or
//!    the box "You have already created the maximum number of player profiles." at the limit; its DONE
//!    makes the profile ("Saving...", 0x7dbc0) and opens PROFILE OPTIONS (h_edfe1721, play_settings_menu.rs's
//!    page `PROFILE_TAB`: take01 18.1 s), or shows the refusal in the box, A only, whose A brings SELECT
//!    PROFILE back on New Profile (FUN_00101ef0; take04: an empty name, DEFAULT, a name taken). PROFILE
//!    OPTIONS' A saves the options ("Saving...", 0x7df10) and goes on to SELECT CAMPAIGN with the new profile
//!    chosen (FUN_000f0780; take01 23.6 s); its B drops the page's changes and brings SELECT PROFILE back on
//!    the new profile (Reloaded's own: no take shows that B, and the game's menu sequence would go back to
//!    ENTER NAME, whose DONE would then refuse the name it has just made).
//!  * SELECT CAMPAIGN's buttons (#741, FUN_000f3fb0): A on a campaign reads it (`Saves::load`) and goes to
//!    SELECT DIFFICULTY on the campaign's own, or shows "Unable to load ..." in the box; A on New Campaign
//!    opens ENTER NAME, or with 32 campaigns saved the box "You have already created the maximum number of
//!    campaigns." (FUN_000f3d40, h_0b883796). X on a campaign (the legend Delete Campaign, grey on New
//!    Campaign: take05 14.0 s) asks first (0xefc40: h_098e6d01, take08 9.5 s): A deletes its file (0xf6050,
//!    the session's +0x1c8: 0x7e190) and the list comes again on the last campaign or the first row
//!    (FUN_00100d10, take08 17.74 s), B keeps it. The list's messages (a save that can't be read, more
//!    than the limit) show in the box as it opens, each once a run.
//!  * The message box (h_0ec41ef2) of either list (`Ask`: `Step::ProfileBox`, `Step::CampaignBox`) is alone
//!    over the background, "Attention", the words and A Accept, with B Back for a question; closing it is
//!    a step back to its list (the title whole, the rows fading in again: take03 6.7 s).
//!  * ENTER NAME: the keyboard item h_f1eabb1b, its keys from the data, the name a new campaign
//!    gets: "CAMP%03d" from 1, the first not taken (0x7e1f0; format 0x40dc5c, h_eedaa81e "CAMP"),
//!    or with 32 campaigns saved a box instead (FUN_000f3d40, h_0b883796). DONE with nothing typed
//!    is the keyboard's own refusal (0x10d870: the error sound and h_06cd8112's box, no "Saving...",
//!    as take04's profile shows); with a name it saves the campaign: "Saving..." on the status line
//!    first (0x7e570 queues it before it looks at the name; take01 21.00-21.98 s), then its file made
//!    (`saves::name_refusal`, then `Saves::create`); a name refused (the game's words: taken, reserved,
//!    past the limit) gives the box (FUN_00102300). The box's A goes back to SELECT CAMPAIGN on New
//!    Campaign (take04's profile's, 11 s).
//!  * SELECT DIFFICULTY: STANDARD, HARD, BRUTAL, opening on the session's (FUN_000f1340: a new
//!    campaign's STANDARD, a saved one's own); A stores game-options' -4, 0 or 4 (FUN_000f13c0).
//!  * JOIN CAMPAIGN: the panel and four quadrant menus (232 x 129) the controller places: the
//!    first controller's character choice h_ebad668d (its profile's name, Tex's picture, "Select
//!    Character" and the character spinner), after A its ready line h_e3cb03c9 ("Controller 1
//!    ready! Press START to begin!", FUN_000f2700), the others' h_1ca7cb7b ("Press START to Join").
//!
//! START on JOIN CAMPAIGN starts the campaign taken (#741): its flags (a new one's the defaults, a
//! saved one's as its file holds them) with the difficulty written (play_flags.rs
//! `Campaign::start`), at the zone it resumes at (play_campaign_saves.rs `start_level`; a new
//! campaign's first mission, the tutorial), saved there (`campaign_saves::restart`, 0x7ede0) and
//! made the install file's last campaign (`campaign_saves::played`, FUN_00102210: the `GlobalData`
//! resource, with the profile in force its last profile); the status
//! line's "Saving...", "Saving Campaign...", "Saving..." (take01 35.85-38.38 s: 1, 1 and 0.5 s) over
//! the zone's pre-movies, then LOADING and the zone. The take freezes the screen for about half a
//! second after DONE and after START while the game saves (20.56-20.97 s, 35.35-35.83 s): Reloaded
//! writes its small files and goes on at once.
//!
//! Stubbed: SELECT MISSION (#742's: a saved campaign starts at its zone); QUICK CAMPAIGN, RESUME LAST
//! (#743's) and the System Link entries give the error sound. SELECT PROFILE's panel of the profile's
//! stats is #745's (its texts are left empty). The game's animations: the
//! buttons slide in from y 240 (translation-anims h_e2027fa6, h_f87fb560: 0.25 s), the texts fade
//! in (color-anim h_17494bb2: 0.5 s, the colour itself run up from 0 0 0 0, `fade_level`), the
//! titles type out (style h_189b1ae9: 0.125 s a letter, the first at 0.125 s, `typed_letters`), the
//! selected button or row echoes (select-anim h_e150ead3), as play_menu.rs's. The fade's and the
//! typing's rules are #507's measurements (todo/settings-epic/507-spec.md findings 2 and 3, the
//! product owner's decision D7): every screen these helpers draw follows them, the OPTIONS screen
//! too (play_settings_menu.rs).
//!
//! Test hook: play_menu.rs's BF_MENU_PRESS drives it (with BF_CAPTURE: menu_NNN.png).
//!
//! The helpers that draw a game-options menu (`pictures`, `buttons`, `texts`, `legend`,
//! `step_pick`) also draw the MULTIPLAYER submenu, CAMPAIGN TYPE's twin (play_multiplayer_menu.rs,
//! #310), and the OPTIONS screen's panel, title and legends (play_settings_menu.rs, #507).

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bf_viewer::bf::campaign::Campaign as Missions;
use bf_viewer::bf::character::Game;
use bf_viewer::bf::gameflags::GameFlags;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, GameMenus, ItemKind, Keyboard, MenuItem, MenuStyle};

use super::super::briefing::{self, List, Then};
use super::super::campaign_saves::{self, CampaignSaves};
use super::super::fonts::{self, record_text, Across, Record, RecordText, HEADING24};
use super::super::mission::{self, endmenu};
use super::super::profiles::{ProfileParams, Profiles};
use super::super::saves::{self, CampaignSave, Kind, Saves};
use super::super::triggers::panels::{legend_icon, ICON12_ATLAS};
use super::options::{self, Leave, OptionsParams};
use super::{play, Asked, Clock, Held, Menu, Screen, Sfx, ECHO_COLOR, ECHO_PULSE, ECHO_SCALE, ECHO_TIME, FADE_TIME, SLIDE_FROM, SLIDE_TIME,
            SND_ERROR, SND_MOVE, SND_OPEN, SND_SELECT, SND_SLIDE, TYPE_TIME};

/// The path's menus (game-options): CAMPAIGN TYPE, SELECT PROFILE, SELECT CAMPAIGN, ENTER NAME,
/// SELECT DIFFICULTY and JOIN CAMPAIGN (see the module notes).
pub(super) const M_TYPE: u32 = 0xF972_8897;
const M_PROFILE: u32 = 0x1476_1942;
pub(super) const M_SLOT: u32 = 0xE61A_E053;
pub(super) const M_NAME: u32 = 0xE37B_5C35;
/// The profiles' menus (#744): the profile's ENTER NAME (h_105c24bb: the same keyboard as the campaign's,
/// its title h_f63af33f and "Enter a name for your player profile" h_e3935311, its A legend's word
/// h_09b67ce0) and PROFILE OPTIONS (h_edfe1721, drawn as the OPTIONS screen's page: play_settings_menu.rs
/// `PROFILE_TAB`); the menu sequence h_0cc83d9b runs the two (FUN_00101d30).
const M_PROFILE_NAME: u32 = 0x105C_24BB;
const M_PROFILE_OPTIONS: u32 = 0xEDFE_1721;
const M_DIFFICULTY: u32 = 0x1A68_84C5;
const M_JOIN: u32 = 0x0130_D4E8;
/// JOIN CAMPAIGN's quadrant menus: a controller choosing its character (h_ebad668d), ready
/// (h_e3cb03c9), and a free controller's (h_1ca7cb7b).
const M_CHARACTER: u32 = 0xEBAD_668D;
const M_READY: u32 = 0xE3CB_03C9;
const M_FREE: u32 = 0x1CA7_CB7B;
/// Where JOIN CAMPAIGN's controller puts the four quadrant menus (232 x 129 each, the first
/// controller's at the top left): h_1ca7cb7b's own place, (68, 114), and its neighbours. take01
/// at 31.5 s: the quadrants' lines at x 68, 300 and 531, y 114, 243 and 371.
const QUADRANTS: [Vec2; 4] = [Vec2::new(68.0, 114.0), Vec2::new(300.0, 114.0), Vec2::new(68.0, 243.0), Vec2::new(300.0, 243.0)];
/// The quadrant items the code fills: the profile's name (h_f420b712), the character's picture
/// (h_0aecc0f9), the lock over a locked one (h_139b76d9, left out: Tex isn't) and the character
/// spinner (h_f39f1075, a value control h_fbe6d17c).
const I_PROFILE_NAME: u32 = 0xF420_B712;
const I_PORTRAIT: u32 = 0x0AEC_C0F9;
const I_LOCK: u32 = 0x139B_76D9;
const SPINNER: u32 = 0xFBE6_D17C;
/// Tex's picture (campaign-bf.xmb `<squad-char char-id="tex" h_1b561f3f>`, 128 x 128) and his
/// name (h_eccb7800 "Tex", mp_tex's h_07f2f670 in game-options): the tutorial's squad is Tex alone.
const TEX_PICTURE: u32 = 0x0F35_D3D4;
const S_TEX: u32 = 0xECCB_7800;
/// The rows the code puts in the lists: "New Campaign" (h_ebb41e5c, FUN_000f1430) and a new campaign's
/// name, "CAMP" (h_eedaa81e) and its number (0x7e1f0). SELECT PROFILE's are the profiles' (play_profiles.rs
/// `Profiles::rows`).
const S_NEW_CAMPAIGN: u32 = 0xEBB4_1E5C;
const S_CAMP: u32 = 0xEEDA_A81E;
/// The profiles' boxes' words (#744): Delete Profile's question (h_19a2352e "Are you sure you wish to delete
/// this profile and lose its settings?", FUN_00101e50; take03 2.8 s) and New Profile's refusal at the limit
/// (h_f8b6c887 "You have already created the maximum number of player profiles.", FUN_00101d30).
const S_DELETE_PROFILE: u32 = 0x19A2_352E;
const S_MAX_PROFILES: u32 = 0xF8B6_C887;
/// The message box's B legend (h_0e8204a4, "Back"), which a box that takes A alone leaves out (the game's
/// +0x34 box: take04's refusals show "Accept" alone).
const I_BOX_BACK: u32 = 0x0E82_04A4;
/// The keyboard's special keys' labels: BACK, EXTRA ALPHA, SPACE, DONE.
pub(super) const KEY_BACK: u32 = 0x0451_5786;
pub(super) const KEY_EXTRA: u32 = 0xFC72_6615;
pub(super) const KEY_SPACE: u32 = 0xE978_2CC5;
pub(super) const KEY_DONE: u32 = 0x043D_9074;
/// The animations the items name (game-options): the select-anim echoing the selected item.
pub(super) const ANIM_ECHO: u32 = 0xE150_EAD3;
/// The color-anim fading an item in, and the translation-anims sliding one in (the first with
/// its sound, h_e8ace091).
pub(super) const ANIM_FADE: u32 = 0x1749_4BB2;
pub(super) const ANIM_SLIDE: [u32; 2] = [0xE202_7FA6, 0xF87F_B560];
/// The typed titles' style (h_189b1ae9, its h_f78a2264: 0.125 s a letter).
pub(super) const STYLE_TYPED: u32 = 0x189B_1AE9;
/// The keyboard's name field: the box under the name (the default name stands selected), as take01
/// measures it at 20.6 s (199 199 254 over the text's width: a fit, the colour isn't in the style);
/// the selected key's word pulses between the style's disabled and selected colours once a
/// second (take01 18.0-20.6 s: brightest at 18.45, 19.45, 20.43 s: a fit), its key drawn in the
/// style's h_ed70ff4f (white), the others in its h_f679aef5 (100 100 100: take01's dim rims).
const FIELD_BOX: Color = Color::srgb(199.0 / 255.0, 199.0 / 255.0, 254.0 / 255.0);
const KEY_PULSE: f32 = 1.0;
/// A key is drawn 2 units in from each side of its slot (take01: keys 36 wide, 40 apart).
const KEY_INSET: f32 = 2.0;
/// A picture item whose texture isn't in the data (the quadrants' frame, h_19647c51) draws its
/// border, this wide, in its style's h_f679aef5 (153 209 251 at 100): take01's faint lines round
/// the quadrants (a reading of the footage: the code isn't traced).
const BORDER: f32 = 1.0;
/// A legend's word after its button: the 12-point icon glyph's offset and advance (1 + 17, as the
/// end screen's: play_endmenu.rs LEGEND_WORD_IN).
const LEGEND_WORD_IN: f32 = 18.0;
/// The legend for deleting (SELECT PROFILE's Delete Profile, SELECT CAMPAIGN's Delete Campaign,
/// h_1b0d073a): disabled with nothing to delete (a built-in profile, New Campaign's row).
const I_DELETE: u32 = 0x1B0D_073A;
/// X's question on a campaign's row (0xefc40 gives it to the message box, +0x38, with "Attention"):
/// "Are you sure you wish to delete this campaign and lose your progress?", h_098e6d01 (take08 9.5 s).
const S_DELETE_CAMPAIGN: u32 = 0x098E_6D01;
/// New Campaign with the limit of campaigns saved (FUN_000f3d40's box, +0x34): "You have already
/// created the maximum number of campaigns.", h_0b883796.
const S_MAX_CAMPAIGNS: u32 = 0x0B88_3796;
/// A campaign whose file doesn't read when it is taken: "Unable to load "%s".  Press 'A' to
/// continue.", h_1fc24bea (the store's words for a save it can't list, play_saves.rs).
const S_UNABLE_TO_LOAD: u32 = 0x1FC2_4BEA;
/// The keyboard's own refusal of DONE with nothing typed (0x10d870 at 0x10d8f2, under "Attention"
/// h_0cc05846): "Sorry, you cannot create a saved file with an empty name.", h_06cd8112 (take04 9.2 s,
/// a profile's: no "Saving..." under it).
const S_EMPTY_NAME: u32 = 0x06CD_8112;

/// The path's screens (play_menu.rs `Screen::Campaign`), in take01's order, SELECT PROFILE's own (#744:
/// the profile's ENTER NAME, PROFILE OPTIONS and the profiles' message box) and SELECT CAMPAIGN's message
/// box (#741).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Type,
    Profile,
    Slot,
    Name,
    Difficulty,
    Join,
    /// New Profile's ENTER NAME (h_105c24bb)
    ProfileName,
    /// PROFILE OPTIONS (h_edfe1721), the new profile's
    ProfileOptions,
    /// the message box (h_0ec41ef2) of Delete Profile's question or a refusal (`Path::ask`), alone over the
    /// background
    ProfileBox,
    /// the message box of SELECT CAMPAIGN (#741): Delete Campaign's question, a refusal (New Campaign at the
    /// limit, a campaign that doesn't read, ENTER NAME's DONE) or one of the list's messages; its parent is
    /// SELECT CAMPAIGN (play_menu.rs `b_target`), which closing it steps back to
    CampaignBox,
}

impl Step {
    /// Its menu.
    fn menu(self) -> u32 {
        match self {
            Step::Type => M_TYPE,
            Step::Profile => M_PROFILE,
            Step::Slot => M_SLOT,
            Step::Name => M_NAME,
            Step::Difficulty => M_DIFFICULTY,
            Step::Join => M_JOIN,
            Step::ProfileName => M_PROFILE_NAME,
            Step::ProfileOptions => M_PROFILE_OPTIONS,
            Step::ProfileBox | Step::CampaignBox => options::M_MESSAGE_BOX,
        }
    }
}

/// What the path's message box asks or says (#744's `Step::ProfileBox`, #741's `Step::CampaignBox`).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Ask {
    /// Delete Profile's question (h_19a2352e, FUN_00101e50) of the made profile on SELECT PROFILE's row: A
    /// deletes it (FUN_00101e10), B keeps it
    Delete,
    /// Delete Campaign's question (h_098e6d01, 0xefc40) of the saved campaign of this name: A deletes it
    /// (0xf6050), B keeps it
    DeleteCampaign(String),
    /// a refusal, A alone (the game's +0x34 box): its words (their text id when they are the game's,
    /// `saves::words_id`, else Reloaded's reason as it is) and the screen A goes back to
    Refused { id: Option<u32>, text: String, then: Step },
}

/// Where the player is on the path: each screen's choice.
#[derive(Clone, Default, Debug)]
pub struct Path {
    /// CAMPAIGN TYPE's button (0 CAMPAIGN .. 4 JOIN SESSION)
    kind: usize,
    /// SELECT PROFILE's row (0 DEFAULT, 1 INVERTED, the made profiles, then New Profile:
    /// play_profiles.rs `Profiles::rows`) and its first row shown (a list longer than its display
    /// count scrolls)
    profile: usize,
    top: usize,
    /// SELECT CAMPAIGN's row, and the rows its list shows (`ListWindow`: 33 rows with the limit of
    /// campaigns saved, 6 shown)
    slot: usize,
    slot_window: ListWindow,
    /// ENTER NAME: the name, whether it's still the default (shown selected: the first key typed
    /// replaces it, a guess: no take types), the key selected (its index in the data) and the
    /// EXTRA set on
    name: String,
    fresh: bool,
    key: usize,
    extra: bool,
    /// SELECT DIFFICULTY's button (0 STANDARD, 1 HARD, 2 BRUTAL)
    difficulty: usize,
    /// JOIN CAMPAIGN: the first controller has picked its character
    joined: bool,
    /// SELECT CAMPAIGN's saved campaigns, by name, as the store listed them when it opened (#741)
    campaigns: Vec<String>,
    /// the campaign taken: a saved one as its file was read (A on its row), a new one as DONE made it;
    /// None before (START then plays a new campaign that has no file)
    chosen: Option<CampaignSave>,
    /// the list's messages still to show, each in the box after the one up (`CampaignSaves::told`)
    queued: Vec<String>,
    /// PROFILE OPTIONS' page (play_settings_menu.rs `open_profile`), while it is up
    sheet: options::Page,
    /// what the path's message box asks or says, while it is up
    ask: Option<Ask>,
}

impl Path {
    /// PROFILE OPTIONS' page (play_settings_menu.rs `animate` runs its frame).
    pub(super) fn sheet(&self) -> options::Page {
        self.sheet
    }
}

/// A listbox's window over its rows: the row picked (the listbox item's +0x9c) and its place in the
/// window (+0xa0), both -1 as the item is made (FUN_00102700). Picking a row (0x102e60) moves the place
/// by the step, kept inside the window, so the window moves only when the pick is pushed past one of
/// its edges; the two stay with the menu when its rows are made again (0x102d50 deletes the rows
/// only), so a list that opens again on the same row shows the same window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListWindow {
    /// the row picked (-1: none yet)
    index: i32,
    /// its place in the window, 0 at the top (-1: none yet)
    place: i32,
}

impl Default for ListWindow {
    /// The listbox as FUN_00102700 makes it: no row picked, no place.
    fn default() -> Self {
        ListWindow { index: -1, place: -1 }
    }
}

impl ListWindow {
    /// Row `to` picked in a list of `rows` that shows `shown` at once (0x102e60): kept to the rows (the
    /// game's lists stop at their ends: only the constructor writes the wrap byte +0xa4); the same row
    /// again changes nothing; else the place moves by the step, from 0 to `shown` - 1.
    fn pick(&mut self, to: usize, rows: usize, shown: usize) {
        if rows == 0 {
            return;
        }
        let to = to.min(rows - 1) as i32;
        if to == self.index {
            return;
        }
        self.place = (self.place + to - self.index).max(0).min(shown.max(1) as i32 - 1);
        self.index = to;
    }

    /// The first row the window shows: the row picked less its place.
    fn top(&self) -> usize {
        (self.index - self.place).max(0) as usize
    }
}

/// A texture's pixels: its width, height and RGBA rows.
type Rgba = (u32, u32, Vec<u8>);

/// The path's data, gathered with the front end's (play_menu.rs `gather`): game-options' menus,
/// the textures they draw, the difficulties, the campaign's missions and its default flags.
pub struct CampaignData {
    /// game-options' menus, styles and picture sets
    menus: GameMenus,
    /// the textures the screens draw, by name: the panels' pieces, the list arrows (h_1cc0d333),
    /// the spinner's (h_158f87c1), the keys (h_e8d2f863, h_f942b4b2, h_e38f7784), the pad
    /// (h_e8047c6d), Tex's picture and the legends' icon font (ICON12_ATLAS); the OPTIONS
    /// screen's panel (h_e462c760's pieces)
    textures: Vec<(u32, Rgba)>,
    /// see CampaignMenus
    difficulties: [i64; 3],
    missions: Missions,
    default_flags: GameFlags,
}

/// The path's data in the world (see CampaignData): the textures as images with their sizes.
#[derive(Resource)]
pub struct CampaignMenus {
    /// game-options' menus, styles and picture sets (the MULTIPLAYER submenu draws from CAMPAIGN
    /// TYPE's too: play_multiplayer_menu.rs)
    pub(super) menus: GameMenus,
    /// each texture's image and its own size
    pub(super) images: HashMap<u32, (Handle<Image>, Vec2)>,
    /// game-options' `<difficulty-settings>`: STANDARD, HARD, BRUTAL's n (-4, 0, 4)
    difficulties: [i64; 3],
    /// campaign-bf's missions (`Game::missions`): the level START plays and the days the campaign's
    /// save sets its progress by (#741, play_campaign_saves.rs)
    missions: Missions,
    /// a new campaign's flags, common's default-gameflags (`Game::default_flags`): a new campaign's
    /// file holds them (0x7e570), and a saved one's file is read over them (#741)
    default_flags: GameFlags,
}

/// Gather the path's data (see CampaignData).
pub fn gather(game: &mut Game) -> CampaignData {
    let menus = game.menus.clone();
    let mut wanted: Vec<u32> = vec![TEX_PICTURE, ICON12_ATLAS];
    // (and the OPTIONS screen's menus: its panel, the spinner's arrows; play_settings_menu.rs)
    let path = [M_TYPE, M_PROFILE, M_SLOT, M_NAME, M_DIFFICULTY, M_JOIN, M_CHARACTER, M_READY, M_FREE, M_PROFILE_NAME];
    for m in path.into_iter().chain(super::options::MENUS) {
        let Some(menu) = menus.menus.get(&m) else { continue };
        for item in &menu.items {
            if let ItemKind::Picture { set, piece } = &item.kind {
                wanted.extend(menus.pictures.get(set).into_iter().flatten().map(|p| p.texture));
                wanted.extend(piece.iter().map(|p| p.texture));
            }
            if let Some(s) = menus.styles.get(&item.style) {
                wanted.extend(s.textures);
            }
        }
    }
    wanted.retain(|&t| t != 0);
    wanted.sort();
    wanted.dedup();
    let textures = wanted.into_iter().filter_map(|t| game.texture_rgba(t).map(|px| (t, px))).collect();
    CampaignData { menus, textures, difficulties: game.difficulty_settings.unwrap_or([-4, 0, 4]), missions: game.missions.clone(),
                   default_flags: game.default_flags.clone() }
}

/// Put the path's data in the world (its textures as images).
pub fn install(world: &mut World, data: CampaignData) {
    let CampaignData { menus, textures, difficulties, missions, default_flags } = data;
    let mut assets = world.resource_mut::<Assets<Image>>();
    let images = textures.into_iter().map(|(t, (w, hgt, px))| (t, (assets.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2, px, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default())), Vec2::new(w as f32, hgt as f32)))).collect();
    world.insert_resource(CampaignMenus { menus, images, difficulties, missions, default_flags });
}

/// What the path's input needs besides the front end's own: its data, the campaign's flags (the one
/// START plays) and the list's messages already shown (#741). The status line, the saves, the install
/// file's `GlobalData` and the profiles are the OPTIONS screen's parameters' (`OptionsParams`, which the
/// front end's input system has beside these: #744), so the system holds each once.
#[derive(SystemParam)]
pub struct PathParams<'w> {
    cm: Option<Res<'w, CampaignMenus>>,
    campaign: ResMut<'w, super::super::flags::Campaign>,
    kept: ResMut<'w, CampaignSaves>,
}

/// A text sliding in to its place as its screen opens (a translation-anim: from y 240 to its top,
/// `home`).
#[derive(Component)]
pub(super) struct SlideIn {
    home: f32,
}
/// A text fading in as its screen opens (color-anim h_17494bb2).
#[derive(Component)]
pub(super) struct FadeIn;
/// A static text's fill fading in with it (its colour at full).
#[derive(Component)]
pub(super) struct FadeFill(Color);
/// A title typing out (style h_189b1ae9): its whole text.
#[derive(Component)]
pub(super) struct Typed(String);
/// The typing clicks the shown screen has given (`animate`): when it opened (play_menu.rs
/// `Clock::opened`) and how many letters of each typed title on it have clicked. Kept, not worked
/// out from the frame's time, so a screen made again part-way through its title (the OPTIONS
/// screen, as its rows change) neither repeats a click nor drops one, whatever the frames' lengths.
#[derive(Resource, Default)]
pub(super) struct Clicked {
    opened: f32,
    letters: HashMap<String, usize>,
}
/// The selected item's echo (select-anim h_e150ead3): its centre, when the echo began and whether
/// it's past its first (pulsing).
#[derive(Component)]
pub(super) struct Echo {
    centre: Vec2,
    born: f32,
    pulsing: bool,
}
/// The selected key's word, pulsing (see KEY_PULSE).
#[derive(Component)]
pub(super) struct Pulse;

/// A colour from a style's RGBA.
pub(super) fn rgba(c: [u8; 4]) -> Color {
    Color::srgba_u8(c[0], c[1], c[2], c[3])
}

/// A string of the string table (empty if it isn't there).
pub(super) fn string(strings: &HashMap<u32, String>, id: u32) -> String {
    strings.get(&id).cloned().unwrap_or_default()
}

/// The first word of a key's label (its character; "EXTRA" of "EXTRA ALPHA"), or the EXTRA set's
/// (the label's second word) when that's on and the key has one.
pub(super) fn key_word(strings: &HashMap<u32, String>, label: u32, extra: bool) -> String {
    let s = string(strings, label);
    let mut words = s.split_whitespace();
    let first = words.next().unwrap_or_default().to_string();
    match words.next() {
        Some(second) if extra && label != KEY_EXTRA => second.to_string(),
        _ => first,
    }
}

/// A line of text in a record on `screen` with its shadow, placed in a box by an alignment (across
/// 0 left, 1 right, 2 centred; down 0 top, 1 bottom, 2 centred, as play_endmenu.rs `text_item`):
/// the node and the line's centre.
#[allow(clippy::too_many_arguments)]
pub(super) fn line_in(commands: &mut Commands, screen: Entity, text: &str, corner: Vec2, size: Vec2, record: &'static Record, colour: Color, shadow: Option<Color>,
           align: (i64, i64)) -> (Entity, Vec2) {
    let pitch = record.height();
    let top = match align.1 {
        2 => corner.y + ((size.y - pitch) * 0.5).floor(),
        1 => corner.y + size.y - pitch,
        _ => corner.y,
    };
    let width = record.measure(text);
    let (x, how, left) = match align.0 {
        1 => (corner.x + size.x, Across::Right, (corner.x + size.x - width).floor()),
        2 => (corner.x + size.x * 0.5, Across::Centre, (corner.x + size.x * 0.5 - width * 0.5).floor()),
        _ => (corner.x, Across::Left, corner.x),
    };
    let e = commands.spawn((record_text(text, x, top, record, vec![colour], shadow, how), ChildOf(screen))).id();
    (e, Vec2::new(left + width * 0.5, top + pitch * 0.5))
}

/// An echo of a line (select-anim h_e150ead3): a copy of it growing from its centre and fading.
fn echo(commands: &mut Commands, screen: Entity, text: &str, record: &'static Record, centre: Vec2, now: f32) {
    echo_at(commands, screen, text, record, centre, (now, false));
}

/// The echo of a line at a phase (`Echo::phase`: its start and whether it's past its first), so a
/// screen made again while the line stays selected carries its echo on from where it was rather
/// than starting it again (the OPTIONS screen's open tab, rebuilt as its rows change:
/// play_settings_menu.rs `Clocks::echo`). The node.
pub(super) fn echo_at(commands: &mut Commands, screen: Entity, text: &str, record: &'static Record, centre: Vec2, (born, pulsing): (f32, bool))
                      -> Entity {
    let [r, g, b, a] = ECHO_COLOR;
    commands.spawn((record_text(text, centre.x, centre.y - record.height() * 0.5, record, vec![Color::srgba_u8(r, g, b, a)], None, Across::Centre),
                    Echo { centre, born, pulsing }, ChildOf(screen))).id()
}

impl Echo {
    /// Its start and whether it's past its first: all a copy needs to run on as it does (`echo_at`).
    pub(super) fn phase(&self) -> (f32, bool) {
        (self.born, self.pulsing)
    }

    /// The echo at `now` (as play_menu.rs's: the select-anim's ECHO_TIME, then a pulse every
    /// ECHO_PULSE, each starting again at the first frame past the last's end): how far through its
    /// growth and fading it is, 0 to 1.
    fn step(&mut self, now: f32) -> f32 {
        let length = if self.pulsing { ECHO_PULSE } else { ECHO_TIME };
        if now - self.born >= length {
            self.born = now;
            self.pulsing = true;
        }
        ((now - self.born) / if self.pulsing { ECHO_PULSE } else { ECHO_TIME }).clamp(0.0, 1.0)
    }
}

/// A color-anim's level `t` s after its item appeared (h_17494bb2: 0.5 s, FADE_TIME): 0 to 1. The
/// anim runs the item's colour from 0 0 0 0 to its own (#507 finding 3, from the data), so a text's
/// red, green, blue and alpha are all times this (RecordText's `bright` and `alpha`): over the
/// screen behind it, it brightens about as the level squared in the game (todo/settings-epic
/// take01's description and buttons, take02's description: 0.2 at 0.25 s, 0.6 at 0.40 s, whole by
/// 0.5 s), not as the level, as an alpha ramp alone would. The OPTIONS screen's description fades
/// within 0.04 of the game's at each frame (the tester's measurement in #507's review).
pub(super) fn fade_level(t: f32) -> f32 {
    (t / FADE_TIME).clamp(0.0, 1.0)
}

/// A colour as a color-anim at `level` draws it (see `fade_level`): its red, green, blue and alpha
/// all times the level, in the sRGB values the styles give.
pub(super) fn faded(c: Color, level: f32) -> Color {
    if level >= 1.0 {
        return c;
    }
    let s = c.to_srgba();
    Color::srgba(s.red * level, s.green * level, s.blue * level, s.alpha * level)
}

/// How many letters of a typed title (style h_189b1ae9, its h_f78a2264: 0.125 s a letter,
/// TYPE_TIME) show `t` s after its menu opened: letter k (from 1) from k x 0.125 s, so none at
/// first (#507 finding 2: take01's "OPTIONS" O at +0.117, P +0.283, T +0.383 ...; take02's A at
/// +0.134: the first letter a step in, not at once). A ten-thousandth of a second's slack keeps a
/// step that lands on a capture frame's time (8 x 0.125 = 15 frames of 1/15 s) from rounding down.
pub(super) fn typed_letters(t: f32, letters: usize) -> usize {
    (((t + 1e-4) / TYPE_TIME).floor().max(0.0) as usize).min(letters)
}

/// A typed title of `letters` letters `t` s after its screen opened: the letters shown and the
/// clicks to give now, `done` being the letters clicked so far (`Clicked`'s, moved on here). Each
/// letter clicks as it comes (FUN_0010a880, a typing text's next character, sends h_f97ceaf0: the
/// sound h_f3a5b12b; todo/settings-epic/507-code-answers.md). On a step back (`back`, play_menu.rs
/// `Clock::back`) the title is whole at once and gives none (#507 spec finding 4).
fn type_on(t: f32, letters: usize, back: bool, done: &mut usize) -> (usize, usize) {
    if back {
        *done = letters;
        return (letters, 0);
    }
    let shown = typed_letters(t, letters);
    let clicks = shown.saturating_sub(*done);
    *done = (*done).max(shown);
    (shown, clicks)
}

/// A picture on `screen` at a place and size, flipped as the game's pictures are stored (bottom
/// row first), in a tint.
pub(super) fn picture(commands: &mut Commands, screen: Entity, image: &Handle<Image>, at: Vec2, size: Vec2, tint: Color, flip_x: bool, flip_y: bool) -> Entity {
    commands.spawn((super::super::hud::at(at.x, at.y, size.x, size.y), ImageNode { flip_x, flip_y, ..ImageNode::new(image.clone()) }.with_color(tint),
                    ChildOf(screen))).id()
}

/// A menu's picture items (its sets' pieces or its own piece) at `origin`: a texture at its own
/// size or stretched, in its piece's colour or `tint`; one the data hasn't got, its border
/// (BORDER). `fill` gives the code's picture for an item without a texture (JOIN's character
/// picture).
pub(super) fn pictures(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, menu: &GameMenu, origin: Vec2, fill: &dyn Fn(u32) -> Option<u32>,
                       tint: Option<Color>) {
    for item in &menu.items {
        let ItemKind::Picture { set, piece } = &item.kind else { continue };
        let corner = origin + item.at;
        let pieces = if *set != 0 { cm.menus.pictures.get(set).cloned().unwrap_or_default() } else { piece.iter().cloned().collect() };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        for pc in pieces {
            let texture = if pc.texture == 0 { fill(item.name) } else { Some(pc.texture) };
            let Some(texture) = texture else { continue };
            let at = corner + pc.at;
            let colour = tint.unwrap_or(rgba(pc.color));
            match cm.images.get(&texture) {
                Some((image, own)) => {
                    let size = if pc.stretched { pc.size } else { *own };
                    picture(commands, screen, image, at, size, colour, false, !pc.flipped);
                }
                None => {
                    // (no such texture: its border)
                    let Some(c) = style.fill else { continue };
                    let c = rgba(c);
                    for (x, y, w, hgt) in [(at.x, at.y, pc.size.x, BORDER), (at.x, at.y + pc.size.y - BORDER, pc.size.x, BORDER),
                                           (at.x, at.y, BORDER, pc.size.y), (at.x + pc.size.x - BORDER, at.y, BORDER, pc.size.y)] {
                        commands.spawn((super::super::hud::at(x, y, w, hgt), BackgroundColor(c), ChildOf(screen)));
                    }
                }
            }
        }
    }
}

/// A legend item (style h_e35bb628): its button's icon in the 12-point icon font and its word in
/// the body font at 12 points, in the style's colour, or its disabled colour (a delete with nothing
/// to delete: take01's grey "Delete Profile").
#[allow(clippy::too_many_arguments)]
pub(super) fn legend(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, origin: Vec2, item: &MenuItem,
                     button: u32, label: u32, enabled: bool) {
    let letter = string(strings, button).chars().next().unwrap_or(' ');
    legend_word(commands, screen, cm, origin, item, letter, &string(strings, label), enabled);
}

/// A legend item (see `legend`) with its button's letter (the icon font's: A, B, C for X, D for Y) and
/// a word of the caller's: the map editor's menu's own (play_editor_menu.rs, #309: "Delete", "Rename",
/// the message box's "Yes" and "No").
#[allow(clippy::too_many_arguments)]
pub(super) fn legend_word(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, letter: char, word: &str,
                          enabled: bool) {
    let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
    let corner = origin + item.at;
    let grey = style.disabled.map(rgba).unwrap_or(Color::srgb(0.4, 0.4, 0.4));
    if let Some((node, mut image)) = cm.images.get(&ICON12_ATLAS).and_then(|(i, _)| legend_icon(i.clone(), corner, letter)) {
        if !enabled {
            image.color = grey;
        }
        commands.spawn((node, image, ChildOf(screen)));
    }
    let colour = if enabled { style.color.map_or(Color::WHITE, rgba) } else { grey };
    commands.spawn((record_text(word, corner.x + LEGEND_WORD_IN, corner.y, &fonts::BODY12, vec![colour], style.edge.map(rgba), Across::Left),
                    ChildOf(screen)));
}

/// A screen's static texts (see `endmenu::text_item`), but for the buttons' descriptions not
/// selected (`hidden`) and the ones the code fills (`filled`: their text, or left out): each with
/// its animations (fade in; the title typed), which run on from when the screen opened.
#[allow(clippy::too_many_arguments)]
pub(super) fn texts(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, origin: Vec2,
                    hidden: &[u32], filled: &dyn Fn(u32) -> Option<Option<String>>) {
    for item in &menu.items {
        let ItemKind::Text(id) = item.kind else { continue };
        if hidden.contains(&item.name) {
            continue;
        }
        let text = match filled(item.name) {
            Some(Some(t)) => t,
            Some(None) => continue,
            None => string(strings, id),
        };
        if text.is_empty() {
            continue;
        }
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let nodes = endmenu::text_item(commands, screen, origin, item, &style, &text, None, 0.0);
        let fades = item.anims.contains(&ANIM_FADE);
        let has_fill = style.fill.is_some();
        for (k, &e) in nodes.iter().enumerate() {
            if k == 0 && has_fill {
                if fades {
                    commands.entity(e).insert(FadeFill(rgba(style.fill.unwrap_or([0; 4]))));
                }
                continue;
            }
            if fades {
                commands.entity(e).insert(FadeIn);
            }
            if item.style == STYLE_TYPED {
                commands.entity(e).insert(Typed(text.clone()));
            }
        }
    }
}

/// The buttons of a button menu (CAMPAIGN TYPE, SELECT DIFFICULTY) in their styles: the selected
/// one in `color-selected` with its echo, the others in `color-normal`; each sliding and fading
/// in as the screen opens (its translation- and color-anims). Returns the buttons' buddies (the
/// descriptions not selected, hidden).
pub(super) fn buttons(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, pick: usize,
                      now: f32) -> Vec<u32> {
    buttons_worded(commands, screen, cm, menu, pick, now, &|id| string(strings, id))
}

/// `buttons`, each button's words given by `word` from its text's id: the map editor's menu's own
/// (play_editor_menu.rs, #309: CREATE LEVEL .. TEST LEVEL, which the string table hasn't).
pub(super) fn buttons_worded(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, menu: &GameMenu, pick: usize, now: f32,
                             word: &dyn Fn(u32) -> String) -> Vec<u32> {
    let mut hidden = vec![];
    let all: Vec<&MenuItem> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
    for (k, item) in all.iter().enumerate() {
        let ItemKind::Button { text, buddies } = &item.kind else { continue };
        if k != pick {
            hidden.extend(buddies);
        }
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let record = fonts::record_of(&style);
        let colour = if k == pick { style.selected.or(style.color) } else { style.color }.map_or(Color::WHITE, rgba);
        let word = word(*text);
        let (e, centre) = line_in(commands, screen, &word, menu.at + item.at, item.size, record, colour, style.edge.map(rgba), style.align);
        if item.anims.iter().any(|a| ANIM_SLIDE.contains(a)) {
            let home = centre.y - record.height() * 0.5;
            commands.entity(e).insert(SlideIn { home });
        }
        if item.anims.contains(&ANIM_FADE) {
            commands.entity(e).insert(FadeIn);
        }
        if k == pick && item.anims.contains(&ANIM_ECHO) {
            echo(commands, screen, &word, record, centre, now);
        }
    }
    hidden
}

/// A listbox's rows (SELECT PROFILE, SELECT CAMPAIGN): `display-count` rows in its height from row
/// `top` (the window: SELECT CAMPAIGN's `ListWindow::top`, 0x102e60, the row picked less its place;
/// SELECT PROFILE's `Path::top`), each centred in its place, the selected one in `color-selected` with its
/// echo; the list's arrows (its style's texture-1) above and below it.
#[allow(clippy::too_many_arguments)]
fn list(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, menu: &GameMenu, rows: &[String], pick: usize, top: usize, now: f32) {
    for item in &menu.items {
        let ItemKind::List { rows: shown, .. } = item.kind else { continue };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let record = fonts::record_of(&style);
        let corner = menu.at + item.at;
        let pitch = item.size.y / shown.max(1) as f32;
        for (k, row) in rows.iter().enumerate().skip(top).take(shown as usize) {
            let colour = if k == pick { style.selected.or(style.color) } else { style.color }.map_or(Color::WHITE, rgba);
            let k_shown = k - top;
            // (a black shadow, as take01's rows have at 17.0 s: the style's h_ed70ff4f is white)
            let (e, centre) = line_in(commands, screen, row, Vec2::new(corner.x, corner.y + k_shown as f32 * pitch), Vec2::new(item.size.x, pitch), record,
                                      colour, Some(Color::BLACK), (2, 2));
            if item.anims.contains(&ANIM_FADE) {
                commands.entity(e).insert(FadeIn);
            }
            if k == pick && item.anims.contains(&ANIM_ECHO) {
                echo(commands, screen, row, record, centre, now);
            }
        }
        // the arrows: the texture as the game draws it points down (below the list); mirrored,
        // up (above it). take01 12.2 s: their ink at y 119-139 and 353-370
        if let Some((image, own)) = cm.images.get(&style.textures[0]) {
            let x = corner.x + (item.size.x - own.x) * 0.5;
            picture(commands, screen, image, Vec2::new(x, corner.y - own.y), *own, Color::WHITE, false, false);
            picture(commands, screen, image, Vec2::new(x, corner.y + item.size.y), *own, Color::WHITE, false, true);
        }
    }
}

/// The keyboard's slots: each key's box (its first slot's place to its last's), the slots centred
/// in the item's width and in its height under the name field (a fit: take01's first key at
/// (105.3, 168)).
pub(super) fn key_boxes(kb: &Keyboard, corner: Vec2, size: Vec2) -> Vec<(Vec2, Vec2)> {
    let across = kb.across.max(1);
    let left = corner.x + (size.x - across as f32 * kb.slot) * 0.5;
    let top = corner.y + kb.field + (size.y - kb.field - kb.rows as f32 * kb.slot) * 0.5;
    kb.keys.iter().map(|k| {
        let (row, col) = (k.slot / across, k.slot % across);
        (Vec2::new(left + col as f32 * kb.slot + KEY_INSET, top + row as f32 * kb.slot + KEY_INSET),
         Vec2::new(k.width as f32 * kb.slot - 2.0 * KEY_INSET, kb.slot - 2.0 * KEY_INSET))
    }).collect()
}

/// ENTER NAME's keyboard (see the module notes): the name in its field (in the style's selected
/// colour with a black shadow, take01's at 20.6 s), each key's picture (texture-1 one slot wide;
/// a wider one texture-2's end, texture-3 stretched, texture-2 mirrored) and word, the selected
/// key's lit and its word pulsing. `name` stands selected while `fresh` (its box under it), `key` is
/// the key selected (its index in the data) and `extra` the EXTRA set on: the path's (`Path`), or the
/// map editor menu's rename (play_editor_menu.rs, #309), whose names can be wider than the field: one
/// is drawn smaller to fit it.
#[allow(clippy::too_many_arguments)]
pub(super) fn keyboard(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, name: &str,
                       fresh: bool, key: usize, extra: bool) {
    for item in &menu.items {
        let ItemKind::Keyboard(kb) = &item.kind else { continue };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let corner = menu.at + item.at;
        let record: &'static Record = fonts::record_of(&style);
        // the name, centred at the top in the field's height, over its box while it's the default
        let width = record.measure(name);
        let top = corner.y + ((kb.field - record.height()) * 0.5).floor();
        let left = (corner.x + (item.size.x - width) * 0.5).floor();
        if fresh && !name.is_empty() {
            commands.spawn((super::super::hud::at(left, top, width, record.height()), BackgroundColor(FIELD_BOX), ChildOf(screen)));
        }
        let selected = style.selected.map_or(Color::WHITE, rgba);
        let shown = commands.spawn((record_text(name, corner.x + item.size.x * 0.5, top, record, vec![selected], Some(Color::BLACK), Across::Centre),
                                    ChildOf(screen))).id();
        if width > item.size.x {
            // (a name wider than the field, smaller to fit it: the campaign's names have 12 letters at most)
            let k = item.size.x / width;
            commands.entity(shown).entry::<RecordText>().and_modify(move |mut r| r.scale = k);
        }
        let lit = style.edge.map_or(Color::WHITE, rgba);
        let dim = style.fill.map_or(Color::srgb(0.4, 0.4, 0.4), rgba);
        let normal = style.color.map_or(Color::WHITE, rgba);
        let tex = |k: usize| cm.images.get(&style.textures[k]);
        for (k, (one, (at, size))) in kb.keys.iter().zip(key_boxes(kb, corner, item.size)).enumerate() {
            let on = k == key;
            let tint = if on { lit } else { dim };
            if one.width <= 1 {
                if let Some((image, _)) = tex(0) {
                    picture(commands, screen, image, at, size, tint, false, true);
                }
            } else if let (Some((end, _)), Some((middle, _))) = (tex(1), tex(2)) {
                let cap = size.y;
                picture(commands, screen, end, at, Vec2::new(cap, size.y), tint, false, true);
                picture(commands, screen, middle, at + Vec2::new(cap, 0.0), Vec2::new(size.x - 2.0 * cap, size.y), tint, false, true);
                picture(commands, screen, end, at + Vec2::new(size.x - cap, 0.0), Vec2::new(cap, size.y), tint, true, true);
            }
            let word = key_word(strings, one.label, extra);
            let (e, _) = line_in(commands, screen, &word, at, size, &HEADING24, normal, None, (2, 2));
            if on {
                commands.entity(e).insert(Pulse);
            }
        }
    }
}

/// JOIN CAMPAIGN's quadrants (see the module notes): the first controller's character choice or
/// its ready line, the free controllers' "Press START to Join" (their items in their styles'
/// disabled colours, as take01 shows them dim).
fn quadrants(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, path: &Path, profiles: Option<&Profiles>) {
    // (the profile in force: the one SELECT PROFILE took, #744)
    let profile = profiles.map(|p| Profiles::shown_name(p.current(), strings)).unwrap_or_default();
    for (q, origin) in QUADRANTS.into_iter().enumerate() {
        let name = if q > 0 { M_FREE } else if path.joined { M_READY } else { M_CHARACTER };
        let Some(menu) = cm.menus.menus.get(&name) else { continue };
        let active = q == 0;
        // the pictures first: the frame, the character's picture (the lock left out), the pad (a
        // free controller's in its style's disabled colour)
        let fill = |n: u32| if n == I_PORTRAIT { Some(TEX_PICTURE) } else { None };
        for item in menu.items.iter().filter(|i| i.name != I_LOCK) {
            let one = GameMenu { items: vec![item.clone()], ..default() };
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            let textured = matches!(&item.kind, ItemKind::Picture { piece: Some(p), .. } if cm.images.contains_key(&p.texture));
            let tint = if !active && textured { style.disabled.map(rgba) } else { None };
            pictures(commands, screen, cm, &one, origin, &fill, tint);
        }
        for item in &menu.items {
            let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
            let corner = origin + item.at;
            match &item.kind {
                ItemKind::Button { text, .. } => {
                    let colour = if active { style.selected.or(style.color) } else { style.disabled }.map_or(Color::WHITE, rgba);
                    let word = string(strings, *text).replace("%d", "1");
                    let record = fonts::record_of(&style);
                    let lines: Vec<&str> = word.split('\n').collect();
                    let pitch = record.height();
                    let top = corner.y + ((item.size.y - lines.len() as f32 * pitch) * 0.5).floor();
                    for (n, l) in lines.iter().enumerate() {
                        line_in(commands, screen, l, Vec2::new(corner.x, top + n as f32 * pitch), Vec2::new(item.size.x, pitch), record, colour,
                                style.edge.map(rgba), (2, 0));
                    }
                }
                ItemKind::Text(_) if item.name == I_PROFILE_NAME => {
                    // (in the style's normal colour, as take01 shows it at 31.5 s, not a static
                    // text's disabled grey: read from the footage, the code that fills it isn't
                    // traced)
                    let colour = style.color.map_or(Color::WHITE, rgba);
                    line_in(commands, screen, &profile, corner, item.size, fonts::record_of(&style), colour, style.edge.map(rgba), style.align);
                }
                ItemKind::Other(SPINNER) => {
                    // the character's name between the style's arrows (texture-1, the right one
                    // mirrored): take01 31.5 s, "Tex" centred at 184, the arrows' ink from 75 and 273
                    let colour = style.selected.or(style.color).map_or(Color::WHITE, rgba);
                    let shadow = Some(Color::BLACK);
                    line_in(commands, screen, &string(strings, S_TEX), corner, item.size, fonts::record_of(&style), colour, shadow, (2, 2));
                    if let Some((image, own)) = cm.images.get(&style.textures[0]) {
                        let y = corner.y + (item.size.y - own.y) * 0.5;
                        picture(commands, screen, image, Vec2::new(corner.x, y), *own, Color::WHITE, false, true);
                        picture(commands, screen, image, Vec2::new(corner.x + item.size.x - own.x, y), *own, Color::WHITE, true, true);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Build a screen of the path (play_menu.rs `build` calls it when the menu changes): its panel and
/// pictures, texts, buttons, list or keyboard, quadrants and legends, their animations running
/// from when it opened (the menu's Clock); its first item's sound when it has just `opened`.
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, step: Step, path: &Path,
             profiles: Option<&Profiles>, now: f32, opened: bool) {
    let Some(menu) = cm.menus.menus.get(&step.menu()) else {
        eprintln!("menu: game-options has no menu h_{:08x}", step.menu());
        return;
    };
    if matches!(step, Step::ProfileBox | Step::CampaignBox) {
        // (the box alone over the background, as the game's: take03 2.8 s, take04, take08 9.5 s)
        message_box(commands, screen, cm, strings, menu, path.ask.as_ref());
        return;
    }
    let none = |_: u32| None;
    pictures(commands, screen, cm, menu, menu.at, &none, None);
    let hidden = match step {
        Step::Type => buttons(commands, screen, cm, strings, menu, path.kind, now),
        Step::Difficulty => buttons(commands, screen, cm, strings, menu, path.difficulty, now),
        _ => vec![],
    };
    // (SELECT PROFILE's detail texts are the profile's settings: left empty, #27)
    texts(commands, screen, cm, strings, menu, menu.at, &hidden, &|_| None);
    let rows = profiles.map(|p| p.rows(strings)).unwrap_or_default();
    match step {
        Step::Profile => list(commands, screen, cm, menu, &rows, path.profile, path.top, now),
        Step::Slot => list(commands, screen, cm, menu, &slot_rows(strings, path), path.slot, path.slot_window.top(), now),
        Step::Name | Step::ProfileName => keyboard(commands, screen, cm, strings, menu, &path.name, path.fresh, path.key, path.extra),
        Step::Join => quadrants(commands, screen, cm, strings, path, profiles),
        _ => {}
    }
    // (Delete Profile on a made profile only, FUN_00101e50; Delete Campaign on a saved campaign's row, grey
    // on New Campaign's: take05 14.0 s)
    let deletable = match step {
        Step::Profile => profiles.is_some_and(|p| p.made_at(path.profile).is_some()),
        Step::Slot => path.slot < path.campaigns.len(),
        _ => true,
    };
    for item in &menu.items {
        if let ItemKind::Legend { button, label } = item.kind {
            let enabled = item.name != I_DELETE || deletable;
            legend(commands, screen, cm, strings, menu.at, item, button, label, enabled);
        }
    }
    if opened {
        // the first item's translation-anim sound (h_e2027fa6's h_e8ace091)
        if menu.items.iter().any(|i| i.anims.first() == Some(&ANIM_SLIDE[0])) {
            play(commands, sfx, SND_SLIDE);
        }
    }
}

/// The path's message box (`Ask`: #744's profiles', #741's campaigns'), as the Video tab's "Keep these
/// settings?" box is drawn (play_settings_menu.rs `keep_box`, after play_endmenu.rs `confirm_box`): its frame
/// at `endmenu::BOX_AT`, the title "Attention" in the item constructor's colours, the words in the message's
/// style, the legends A "Accept" and B "Back", B left out of a refusal (take04: "Accept" alone; take08 9.5 s:
/// Delete Campaign's question with both).
fn message_box(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, ask: Option<&Ask>) {
    let Some(ask) = ask else { return };
    let (words, both) = match ask {
        Ask::Delete => (string(strings, S_DELETE_PROFILE), true),
        Ask::DeleteCampaign(_) => (string(strings, S_DELETE_CAMPAIGN), true),
        Ask::Refused { id, text, .. } => (id.and_then(|i| strings.get(&i).cloned()).unwrap_or_else(|| text.clone()), false),
    };
    let none = |_: u32| None;
    pictures(commands, screen, cm, menu, endmenu::BOX_AT, &none, None);
    for item in &menu.items {
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        match &item.kind {
            ItemKind::Text(_) => {
                let (text, style, colours) = if item.name == h("Title") {
                    (string(strings, options::S_ATTENTION), MenuStyle { font: Some((0, 16.0)), color: Some([180, 180, 230, 255]), edge: None, ..default() }, None)
                } else {
                    let normal = style.color.map(|c| vec![rgba(c)]);
                    (words.clone(), style, normal)
                };
                endmenu::text_item(commands, screen, endmenu::BOX_AT, item, &style, &text, colours, 0.0);
            }
            ItemKind::Legend { button, label } if both || item.name != I_BOX_BACK => legend(commands, screen, cm, strings, endmenu::BOX_AT, item, *button, *label, true),
            _ => {}
        }
    }
}

/// The rows a menu's listbox shows at once: its `display-count` (FUN_000fcc60 puts it at the listbox item's
/// +0xa8; SELECT PROFILE's and SELECT CAMPAIGN's 6, take01 12.2 s); 1 for a menu without a list.
fn shown_rows(cm: &CampaignMenus, menu: u32) -> usize {
    cm.menus.menus.get(&menu).and_then(|m| m.items.iter().find_map(|i| match i.kind {
        ItemKind::List { rows, .. } => Some(rows as usize),
        _ => None,
    })).unwrap_or(1).max(1)
}

/// The first row a list of `n` rows, `shown` at a time, shows so that row `pick` is among them: one row at a
/// time past an edge, the far end at once (the OPTIONS screen's rows' rule, play_settings_menu.rs `scrolled`,
/// after the game's listbox: no take has a list longer than its display).
fn window(top: usize, pick: usize, n: usize, shown: usize) -> usize {
    let top = if pick < top {
        pick
    } else if pick >= top + shown {
        pick + 1 - shown
    } else {
        top
    };
    top.min(n.saturating_sub(shown))
}

/// SELECT PROFILE on row `row` of `profiles`' rows, the row in view.
fn select_profile_row(path: &mut Path, cm: &CampaignMenus, profiles: &Profiles, row: usize) {
    let n = profiles.new_profile_row() + 1;
    path.profile = row.min(n - 1);
    path.top = window(path.top, path.profile, n, shown_rows(cm, M_PROFILE));
}

/// SELECT CAMPAIGN's rows (FUN_000f1430: the campaigns saved, by name, then "New Campaign",
/// h_ebb41e5c). The store sorts the names; the game lists its campaigns in the order its start
/// found them and puts one made in the run last (take06 36.8 s: CAMP001, QUICK001, CAMP002).
fn slot_rows(strings: &HashMap<u32, String>, path: &Path) -> Vec<String> {
    path.campaigns.iter().cloned().chain(std::iter::once(string(strings, S_NEW_CAMPAIGN))).collect()
}

/// SELECT CAMPAIGN's list read (#741): the campaigns the store lists now, and the row picked: `on`'s (the
/// campaign taken, coming back from a later screen: take06 36.8 s) if it is there, else `last`'s (the install
/// file's last campaign: FUN_000f1430 picks the row whose id is the session's +0x590), else the first. The
/// list's messages not shown yet this run (`CampaignSaves::told`) are queued for the box (`next_message`).
fn open_slots(path: &mut Path, saves: &mut Saves, last: Option<&str>, kept: &mut CampaignSaves, on: Option<&str>) {
    let listing = saves.list(Kind::Campaign);
    path.campaigns = listing.names;
    let row = |name: &str| path.campaigns.iter().position(|c| c.eq_ignore_ascii_case(name));
    path.slot = on.and_then(row).or_else(|| last.and_then(row)).unwrap_or(0);
    for m in listing.messages {
        if !kept.told.contains(&m) {
            kept.told.push(m.clone());
            path.queued.push(m);
        }
    }
}

/// SELECT CAMPAIGN opened (#741: from SELECT PROFILE, PROFILE OPTIONS' A, SELECT DIFFICULTY's B, the delete
/// box's A): its list read now (`open_slots`, over the install file's `GlobalData`) and the screen up, or the
/// first of the list's messages not shown yet over it in the box (`next_message`). The caller plays the
/// press's sound.
fn show_slots(menu: &mut Menu, keep: &mut ProfileParams, kept: &mut CampaignSaves, on: Option<&str>) {
    let last = keep.global.last_campaign.clone();
    open_slots(&mut menu.path, &mut keep.saves, last.as_deref(), kept, on);
    menu.screen = Screen::Campaign(Step::Slot);
    next_message(menu);
}

/// The next of the list's messages (`Path::queued`: the store's words, with a save's name where it has one)
/// up in SELECT CAMPAIGN's box, A alone, whose A brings the list back (or the next message); false with none
/// queued.
fn next_message(menu: &mut Menu) -> bool {
    if menu.path.queued.is_empty() {
        return false;
    }
    let text = menu.path.queued.remove(0);
    menu.path.ask = Some(Ask::Refused { id: saves::words_id(&text), text, then: Step::Slot });
    menu.screen = Screen::Campaign(Step::CampaignBox);
    true
}

/// A refusal in SELECT CAMPAIGN's box (#741), A alone, whose A brings SELECT CAMPAIGN back: its words (`id`
/// their string-table id when they are the game's, `saves::words_id`), opened under the sound of the press
/// (`sound`: the keyboard's DONE sends `menu_selection_made`, SND_SELECT, for a name and `menu_error`,
/// SND_ERROR, for none, 0x10d870; the list's A the select sound, a guess as for the profiles' boxes).
fn refuse(commands: &mut Commands, sfx: &Sfx, sound: u32, menu: &mut Menu, id: Option<u32>, text: String) {
    menu.path.ask = Some(Ask::Refused { id, text, then: Step::Slot });
    menu.screen = Screen::Campaign(Step::CampaignBox);
    play(commands, sfx, sound);
}

/// SELECT DIFFICULTY's button for a campaign's flags (FUN_000f1340: the session's difficulty,
/// `campaign/difficulty-setting`: HARD's or BRUTAL's n gives its button, any other STANDARD).
fn difficulty_button(cm: &CampaignMenus, flags: &GameFlags) -> usize {
    let n = flags.value(&[h("campaign"), h("difficulty-setting")]).map_or(cm.difficulties[0], |v| v.as_int() as i64);
    match cm.difficulties.iter().position(|&d| d == n) {
        Some(b @ 1..=2) => b,
        _ => 0,
    }
}

/// The path's opening: CAMPAIGN TYPE on its first button.
pub fn open() -> (Screen, Path) {
    (Screen::Campaign(Step::Type), Path::default())
}

/// ENTER NAME's start: a new campaign's name (0x7e1f0, `campaign_saves::default_name`: "CAMP" and the
/// first number no campaign listed has, 1 with nothing saved; take06's CAMP002 beside CAMP001),
/// standing selected, the selection on DONE.
fn new_name(path: &mut Path, strings: &HashMap<u32, String>, cm: &CampaignMenus) {
    let word = string(strings, S_CAMP);
    let name = campaign_saves::default_name(&path.campaigns, &word).unwrap_or_else(|| format!("{word}001"));
    start_name(path, name, cm, M_NAME);
}

/// An ENTER NAME's start (the campaign's, `new_name`; the profile's, #744): `name` standing selected, the
/// EXTRA set off, the selection on the keyboard's DONE (`menu`'s keyboard; take01 15.0 s: DONE lit on
/// PLAYER001).
fn start_name(path: &mut Path, name: String, cm: &CampaignMenus, menu: u32) {
    path.name = name;
    path.fresh = true;
    path.extra = false;
    path.key = cm.menus.menus.get(&menu).and_then(|m| m.items.iter().find_map(|i| match &i.kind {
        ItemKind::Keyboard(kb) => kb.keys.iter().position(|k| k.label == KEY_DONE),
        _ => None,
    })).unwrap_or(0);
}

/// BF_MENU_SCREEN's screens of the path (campaign, profile, slot, name, difficulty, join): the
/// screen with its first choices, as a run through the path leaves them.
pub fn for_shot(name: &str, strings: &HashMap<u32, String>, cm: Option<&CampaignMenus>) -> (Screen, Path) {
    let step = match name {
        "profile" => Step::Profile,
        "slot" => Step::Slot,
        "name" => Step::Name,
        "difficulty" => Step::Difficulty,
        "join" => Step::Join,
        _ => Step::Type,
    };
    let mut path = Path::default();
    if let Some(cm) = cm {
        new_name(&mut path, strings, cm);
    }
    (Screen::Campaign(step), path)
}

/// Step a selection by one up or down within `n`, the error sound at the ends (as the main
/// menu's): whether it moved.
pub(super) fn step_pick(commands: &mut Commands, sfx: &Sfx, pick: &mut usize, n: usize, asked: &Asked) -> bool {
    if !(asked.up || asked.down) {
        return false;
    }
    let to = if asked.up { pick.checked_sub(1) } else { Some(*pick + 1).filter(|&i| i < n) };
    match to {
        Some(i) => {
            *pick = i;
            play(commands, sfx, SND_MOVE);
        }
        None => play(commands, sfx, SND_ERROR),
    }
    true
}

/// Open the next screen with the select sound. Its title's letters click as they type in
/// (`animate`): the game's "open" sound is that click (FUN_0010a880, #507), so there is no
/// separate one here.
fn go_to(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, step: Step) {
    menu.screen = Screen::Campaign(step);
    play(commands, sfx, SND_SELECT);
}

/// A screen of the path takes the frame's presses (see the module notes; PROFILE OPTIONS takes its own every
/// frame, `sheet_input`); then SELECT CAMPAIGN's window follows its row (`follow_slot`).
#[allow(clippy::too_many_arguments)]
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, params: &mut PathParams, opts: &mut OptionsParams,
             strings: &HashMap<u32, String>, next: &mut NextState<super::super::AppState>, now: f32) {
    step_input(commands, menu, asked, sfx, params, opts, strings, next, now);
    follow_slot(menu, params);
}

/// SELECT CAMPAIGN's window follows its row, whatever moved it (a step, the list read again, ENTER NAME's
/// refusal back on New Campaign: each a pick of the listbox, 0x102e60: `ListWindow::pick`).
fn follow_slot(menu: &mut Menu, params: &PathParams) {
    if let Some(cm) = params.cm.as_deref() {
        let shown = shown_rows(cm, M_SLOT);
        let path = &mut menu.path;
        path.slot_window.pick(path.slot, path.campaigns.len() + 1, shown);
    }
}

/// New Profile (FUN_00101d30; from A on its row or Y anywhere, 0xf66b0): the profile's ENTER NAME on
/// "PLAYER" and the first free number (0x7e310) with the select sound, or at the limit the box saying so
/// (A only; its A brings SELECT PROFILE back on New Profile).
fn new_profile(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, cm: &CampaignMenus, profiles: &Profiles, strings: &HashMap<u32, String>) {
    select_profile_row(&mut menu.path, cm, profiles, profiles.new_profile_row());
    match profiles.default_name(strings) {
        Some(name) => {
            start_name(&mut menu.path, name, cm, M_PROFILE_NAME);
            go_to(commands, sfx, menu, Step::ProfileName);
        }
        None => {
            let text = string(strings, S_MAX_PROFILES);
            menu.path.ask = Some(Ask::Refused { id: Some(S_MAX_PROFILES), text, then: Step::Profile });
            go_to(commands, sfx, menu, Step::ProfileBox);
        }
    }
}

/// SELECT PROFILE's presses (#744, the module notes): Up / Down move (the error sound at the ends), A takes
/// the profile (then SELECT CAMPAIGN, its list read: `show_slots`, #741) or starts New Profile, Y starts New
/// Profile, X asks to delete a made profile (nothing on the others), B goes back to CAMPAIGN TYPE.
#[allow(clippy::too_many_arguments)]
fn profile_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, keep: &mut ProfileParams,
                 settings: &mut ResMut<super::super::Settings>, strings: &HashMap<u32, String>, kept: &mut CampaignSaves) {
    let n = keep.profiles.new_profile_row() + 1;
    let mut pick = menu.path.profile.min(n - 1);
    if step_pick(commands, sfx, &mut pick, n, asked) {
        select_profile_row(&mut menu.path, cm, &keep.profiles, pick);
    } else if asked.y || (asked.select && pick == keep.profiles.new_profile_row()) {
        new_profile(commands, menu, sfx, cm, &keep.profiles, strings);
    } else if asked.select {
        keep.choose(pick, settings);
        play(commands, sfx, SND_SELECT);
        show_slots(menu, keep, kept, None);
    } else if asked.x {
        // (the question for a made profile; nothing, no sound, on the others: FUN_00101e50's 0. The box's
        // sound is a guess, the select sound: no take's sound has it apart from the music)
        if keep.profiles.made_at(pick).is_some() {
            menu.path.ask = Some(Ask::Delete);
            go_to(commands, sfx, menu, Step::ProfileBox);
        }
    } else if asked.back {
        menu.screen = Screen::Campaign(Step::Type);
    }
}

/// The path's message box's presses (#744's profiles', #741's campaigns'). Delete Profile's A deletes the
/// profile (FUN_00101e10) and brings SELECT PROFILE back on the profile in force (DEFAULT if it was the one
/// deleted: take03 11.7 s), its B keeps it (SELECT PROFILE on it again: take03 6.7 s). Delete Campaign's A
/// deletes the campaign's file (0xf6050, the session's +0x1c8: 0x7e190) and brings SELECT CAMPAIGN back, its
/// list read again, on the last campaign or the first row (FUN_00100d10: take08 17.74 s); a campaign deleted
/// that was taken is no more (the install file's last campaign stays as it is, as the game leaves it); its B
/// keeps it (take08 12.21 s). A refusal's A goes back to the screen it names (SELECT PROFILE on New Profile:
/// take04; SELECT CAMPAIGN on its row), or to the next of SELECT CAMPAIGN's messages; its B nothing. A has
/// the select sound (a guess, as for the box's opening), B none (the front end's B is silent: take02 91.4).
#[allow(clippy::too_many_arguments)]
fn box_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, keep: &mut ProfileParams,
             settings: &mut ResMut<super::super::Settings>, kept: &mut CampaignSaves) {
    let Some(ask) = menu.path.ask.clone() else {
        let list = if menu.screen == Screen::Campaign(Step::CampaignBox) { Step::Slot } else { Step::Profile };
        menu.screen = Screen::Campaign(list);
        return;
    };
    match ask {
        Ask::Delete if asked.select => {
            match keep.delete(menu.path.profile, settings) {
                Ok(()) => {
                    let row = keep.profiles.current_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    menu.path.ask = None;
                    go_to(commands, sfx, menu, Step::Profile);
                }
                Err(why) => {
                    // (the store's reason, said on the console too: a box of its own, A back to the list)
                    menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::Profile });
                    play(commands, sfx, SND_SELECT);
                }
            }
        }
        Ask::Delete if asked.back => {
            menu.path.ask = None;
            menu.screen = Screen::Campaign(Step::Profile);
        }
        Ask::DeleteCampaign(name) if asked.select => {
            match keep.saves.delete(Kind::Campaign, &name) {
                Ok(()) => {
                    if menu.path.chosen.as_ref().is_some_and(|c| c.name.eq_ignore_ascii_case(&name)) {
                        menu.path.chosen = None;
                    }
                    menu.path.ask = None;
                    play(commands, sfx, SND_SELECT);
                    show_slots(menu, keep, kept, None);
                }
                Err(why) => {
                    // (as Delete Profile's: the store's reason in a box of its own, A back to the list)
                    menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::Slot });
                    play(commands, sfx, SND_SELECT);
                }
            }
        }
        Ask::DeleteCampaign(_) if asked.back => {
            menu.path.ask = None;
            menu.screen = Screen::Campaign(Step::Slot);
        }
        Ask::Refused { then, .. } if asked.select => {
            menu.path.ask = None;
            play(commands, sfx, SND_SELECT);
            if !(then == Step::Slot && next_message(menu)) {
                menu.screen = Screen::Campaign(then);
            }
        }
        _ => {}
    }
}

/// PROFILE OPTIONS' frame (#744; play_menu.rs `input` calls it every frame the page is up, a press or not, as
/// the OPTIONS screen's, so it takes the menu as the resource and changes it only when something changed: a
/// change makes the screen again): the page's own input (play_settings_menu.rs `input`: its rows change the
/// options in force, X sets DEFAULT's). Its A (Accept) saves them into the new profile (FUN_00105110 through
/// 0x7df10: "Saving...") and goes on to SELECT CAMPAIGN with the select sound (FUN_000f0780; take01 23.6 s),
/// its list read (`show_slots`, #741); a save the store refuses shows its reason in the box, whose A comes back
/// here. Its B drops the page's changes (0x1060d0) and brings SELECT PROFILE back on the new profile (the
/// module notes).
#[allow(clippy::too_many_arguments)]
pub fn sheet_input(commands: &mut Commands, menu: &mut ResMut<Menu>, asked: &Asked, held: &Held, sfx: &Sfx, params: &mut PathParams,
                   opts: &mut OptionsParams, moved: bool, dt: f32, now: f32, strings: &HashMap<u32, String>) {
    let mut page = menu.path.sheet;
    let leave = options::input(commands, &mut page, asked, held, sfx, opts, options::Fit::Menu, moved, dt, now);
    if page != menu.path.sheet {
        menu.path.sheet = page;
    }
    let (keep, settings) = opts.profiles();
    match leave {
        Leave::Stay => {}
        Leave::Accept => match keep.accept(settings, strings) {
            Ok(()) => {
                play(commands, sfx, SND_SELECT);
                show_slots(menu, keep, &mut params.kept, None);
                follow_slot(menu, params);
            }
            Err(why) => {
                menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::ProfileOptions });
                go_to(commands, sfx, menu, Step::ProfileBox);
            }
        },
        Leave::Back => {
            keep.revert(settings);
            if let Some(cm) = params.cm.as_deref() {
                let row = keep.profiles.current_row();
                select_profile_row(&mut menu.path, cm, &keep.profiles, row);
            }
            menu.screen = Screen::Campaign(Step::Profile);
        }
    }
}

/// `input`'s presses on the screen up (see the module notes).
#[allow(clippy::too_many_arguments)]
fn step_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, params: &mut PathParams, opts: &mut OptionsParams,
              strings: &HashMap<u32, String>, next: &mut NextState<super::super::AppState>, now: f32) {
    let Screen::Campaign(step) = menu.screen else { return };
    let Some(cm) = params.cm.as_deref() else { return };
    match step {
        Step::Type => {
            let n = cm.menus.menus.get(&M_TYPE).map_or(0, |m| m.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).count());
            let mut kind = menu.path.kind;
            if step_pick(commands, sfx, &mut kind, n, asked) {
                menu.path.kind = kind;
            } else if asked.select {
                // CAMPAIGN runs the sequence; the rest aren't here (#27, System Link). SELECT PROFILE opens
                // on the profile in force (FUN_00101a30: the controller's, else the last one)
                if kind == 0 {
                    let (keep, _) = opts.profiles();
                    let row = keep.profiles.current_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    go_to(commands, sfx, menu, Step::Profile);
                } else {
                    play(commands, sfx, SND_ERROR);
                }
            } else if asked.back {
                menu.screen = Screen::Main;
                menu.main = 0;
            }
        }
        Step::Profile => {
            let (keep, settings) = opts.profiles();
            profile_input(commands, menu, asked, sfx, cm, keep, settings, strings, &mut params.kept);
        }
        Step::ProfileName => profile_name_input(commands, menu, asked, sfx, cm, opts, strings, now),
        Step::ProfileBox | Step::CampaignBox => {
            let (keep, settings) = opts.profiles();
            box_input(commands, menu, asked, sfx, cm, keep, settings, &mut params.kept);
        }
        // (its presses are `sheet_input`'s, every frame)
        Step::ProfileOptions => {}
        Step::Slot => {
            let mut pick = menu.path.slot;
            let saved = menu.path.campaigns.get(pick).cloned();
            if step_pick(commands, sfx, &mut pick, slot_rows(strings, &menu.path).len(), asked) {
                menu.path.slot = pick;
            } else if asked.select {
                match saved {
                    // a saved campaign: read, then SELECT DIFFICULTY on its own (FUN_000f3fb0, FUN_000f1340)
                    Some(name) => match opts.profiles().0.saves.load::<CampaignSave>(&name, &cm.default_flags) {
                        Ok(Some(save)) => {
                            menu.path.difficulty = difficulty_button(cm, &save.flags);
                            menu.path.chosen = Some(save);
                            go_to(commands, sfx, menu, Step::Difficulty);
                        }
                        // (gone or unreadable since the list: the game's words for a save it can't load)
                        Ok(None) | Err(_) => {
                            let text = string(strings, S_UNABLE_TO_LOAD).replacen("%s", &name, 1);
                            refuse(commands, sfx, SND_SELECT, menu, None, text);
                        }
                    },
                    // New Campaign: ENTER NAME, the new name standing selected, on DONE; with the
                    // limit saved, FUN_000f3d40's box instead (the session's +0x19c fails)
                    None if campaign_saves::default_name(&menu.path.campaigns, "").is_none() => {
                        refuse(commands, sfx, SND_SELECT, menu, Some(S_MAX_CAMPAIGNS), string(strings, S_MAX_CAMPAIGNS));
                    }
                    None => {
                        new_name(&mut menu.path, strings, cm);
                        go_to(commands, sfx, menu, Step::Name);
                    }
                }
            } else if asked.x {
                // Delete Campaign (0xefc40): the question, for a saved campaign's row only
                if let Some(name) = saved {
                    menu.path.ask = Some(Ask::DeleteCampaign(name));
                    go_to(commands, sfx, menu, Step::CampaignBox);
                }
            } else if asked.back {
                menu.screen = Screen::Campaign(Step::Profile);
            }
        }
        Step::Name => name_input(commands, menu, asked, sfx, cm, strings, opts.profiles().0),
        Step::Difficulty => {
            let mut pick = menu.path.difficulty;
            if step_pick(commands, sfx, &mut pick, 3, asked) {
                menu.path.difficulty = pick;
            } else if asked.select {
                // (SELECT MISSION passed: a new campaign's one mission; a saved one's is #742's)
                menu.path.joined = false;
                go_to(commands, sfx, menu, Step::Join);
            } else if asked.back {
                // (SELECT CAMPAIGN again, on the campaign taken: take06 36.8 s, CAMP002 just made)
                let on = menu.path.chosen.as_ref().map(|c| c.name.clone());
                show_slots(menu, opts.profiles().0, &mut params.kept, on.as_deref());
            }
        }
        Step::Join => {
            if asked.left || asked.right {
                // the spinner has Tex alone (0x1038e0's menu_error)
                if !menu.path.joined {
                    play(commands, sfx, SND_ERROR);
                }
            } else if (asked.start || asked.select) && menu.path.joined {
                let (keep, _) = opts.profiles();
                begin(commands, menu, sfx, (cm, strings), (keep, &mut params.campaign), next);
            } else if asked.select || asked.start {
                menu.path.joined = true;
                play(commands, sfx, SND_SELECT);
            } else if asked.back {
                if menu.path.joined {
                    menu.path.joined = false;
                } else {
                    menu.screen = Screen::Campaign(Step::Difficulty);
                }
            }
        }
    }
}

/// What an ENTER NAME's keys did this frame (`keys_input`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Entered {
    /// a move, a key typed, or nothing
    Nothing,
    /// B
    Back,
    /// A on DONE (the name is the path's)
    Done,
}

/// The campaign's ENTER NAME's presses: its keys (`keys_input`), B back to SELECT CAMPAIGN. DONE (0x10d870)
/// with nothing typed is the keyboard's own refusal: the error sound and its box, no "Saving...". With a name
/// the campaign is saved (the menu's A, 0x100ea0 -> FUN_000f3140 -> the session's +0x1b0, 0x7e570):
/// "Saving..." first, whatever the name (0x7e570 queues it before it looks), then the name's rule
/// (`saves::name_refusal`, #744's for both kinds) and its file made (`Saves::create`, over the defaults) and
/// SELECT DIFFICULTY on STANDARD; a name refused gives the box (FUN_00102300) under the select sound the
/// keyboard sent. Either box's A goes back to SELECT CAMPAIGN on New Campaign (take04's profile's, 11 s).
#[allow(clippy::too_many_arguments)]
fn name_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, strings: &HashMap<u32, String>,
              keep: &mut ProfileParams) {
    match keys_input(commands, &mut menu.path, asked, sfx, cm, strings, M_NAME) {
        Entered::Nothing => {}
        Entered::Back => menu.screen = Screen::Campaign(Step::Slot),
        Entered::Done => {
            menu.path.slot = menu.path.campaigns.len();
            if menu.path.name.is_empty() {
                refuse(commands, sfx, SND_ERROR, menu, Some(S_EMPTY_NAME), string(strings, S_EMPTY_NAME));
                return;
            }
            keep.console.say(&string(strings, mission::S_SAVING), 1.0);
            let name = menu.path.name.clone();
            let made = match saves::name_refusal(Kind::Campaign, &name, &menu.path.campaigns) {
                Some(words) => Err(words.to_string()),
                None => keep.saves.create(&CampaignSave::new(&name, &cm.default_flags), &cm.default_flags),
            };
            match made {
                Ok(()) => {
                    menu.path.chosen = Some(CampaignSave::new(&name, &cm.default_flags));
                    menu.path.difficulty = 0;
                    go_to(commands, sfx, menu, Step::Difficulty);
                }
                Err(why) => refuse(commands, sfx, SND_SELECT, menu, saves::words_id(&why), why),
            }
        }
    }
}

/// The profile's ENTER NAME's presses (#744): its keys as the campaign's (`keys_input`), B back to SELECT
/// PROFILE (on New Profile, where it was), DONE (FUN_00101ef0) the new profile made (play_profiles.rs
/// `ProfileParams::create`: "Saving...", in force) and PROFILE OPTIONS opened on it with the select sound
/// (take01 18.1 s), or the refusal's box, with no sound (its DONE returns 0: take04).
#[allow(clippy::too_many_arguments)]
fn profile_name_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, opts: &mut OptionsParams,
                      strings: &HashMap<u32, String>, now: f32) {
    match keys_input(commands, &mut menu.path, asked, sfx, cm, strings, M_PROFILE_NAME) {
        Entered::Nothing => {}
        Entered::Back => menu.screen = Screen::Campaign(Step::Profile),
        Entered::Done => {
            let name = menu.path.name.clone();
            let (keep, settings) = opts.profiles();
            match keep.create(&name, settings, strings) {
                Ok(()) => {
                    keep.edit(settings);
                    let row = keep.profiles.current_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    menu.path.sheet = options::open_profile(opts.clocks(), now);
                    go_to(commands, sfx, menu, Step::ProfileOptions);
                }
                Err(why) => {
                    let row = keep.profiles.new_profile_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::Profile });
                    menu.screen = Screen::Campaign(Step::ProfileBox);
                }
            }
        }
    }
}

/// An ENTER NAME's keys (the campaign's, the profile's: `menu` names its keyboard): the d-pad moves over
/// the keys (round at the edges), A types the key (BACK takes the last character, SPACE adds one, EXTRA
/// ALPHA switches the set), and says DONE's A and B for the caller.
#[allow(clippy::too_many_arguments)]
fn keys_input(commands: &mut Commands, path: &mut Path, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: u32) -> Entered {
    let Some(kb) = cm.menus.menus.get(&menu).and_then(|m| m.items.iter().find_map(|i| match &i.kind {
        ItemKind::Keyboard(kb) => Some(kb.clone()),
        _ => None,
    })) else { return Entered::Nothing };
    if kb.keys.is_empty() {
        return Entered::Nothing;
    }
    let key = &kb.keys[path.key.min(kb.keys.len() - 1)];
    if let Some(k) = key_step(&kb, path.key, asked) {
        path.key = k;
        play(commands, sfx, SND_MOVE);
        return Entered::Nothing;
    }
    if asked.back {
        return Entered::Back;
    }
    if !asked.select {
        return Entered::Nothing;
    }
    let label = key.label;
    let longest = kb.longest.max(1) as usize;
    match label {
        KEY_DONE => return Entered::Done,
        KEY_BACK => {
            // (a guess: BACK on the default name, standing selected, clears it all, as the
            // first key typed replaces it; no take shows either)
            if path.fresh {
                path.name.clear();
            } else {
                path.name.pop();
            }
            path.fresh = false;
            play(commands, sfx, SND_SELECT);
        }
        KEY_EXTRA => {
            path.extra = !path.extra;
            play(commands, sfx, SND_SELECT);
        }
        _ => {
            let c = if label == KEY_SPACE { " ".to_string() } else { key_word(strings, label, path.extra) };
            if path.fresh {
                path.name.clear();
                path.fresh = false;
            }
            if path.name.chars().count() < longest {
                path.name.push_str(&c);
                play(commands, sfx, SND_SELECT);
            } else {
                play(commands, sfx, SND_ERROR);
            }
        }
    }
    Entered::Nothing
}

/// The key the d-pad moves to from key `key` (its index in the data) on keyboard `kb`: along its row or
/// column, round at the edges, a wide key taking its first slot's column (ENTER NAME's, `name_input`;
/// the map editor menu's rename, play_editor_menu.rs). None without a direction asked, or no keys.
pub(super) fn key_step(kb: &Keyboard, key: usize, asked: &Asked) -> Option<usize> {
    let key = kb.keys.get(key.min(kb.keys.len().checked_sub(1)?))?;
    let across = kb.across.max(1);
    let at = |slot: u32| kb.keys.iter().position(|k| (k.slot..k.slot + k.width).contains(&slot));
    let (row, col) = (key.slot / across, key.slot % across);
    let rows = kb.rows.max(1);
    if asked.left {
        at(row * across + (col + across - 1) % across)
    } else if asked.right {
        at(row * across + (col + key.width) % across)
    } else if asked.up {
        at(((row + rows - 1) % rows) * across + col)
    } else if asked.down {
        at(((row + 1) % rows) * across + col)
    } else {
        None
    }
}

/// JOIN CAMPAIGN's START (see the module notes): the campaign taken (a new one's flags the defaults,
/// a saved one's its file's) at the difficulty chosen and at the zone it resumes at
/// (`campaign_saves::start_level`), saved there (`campaign_saves::restart`, 0x7ede0) and made the
/// install file's last campaign, with the profile in force its last profile (`campaign_saves::played`,
/// FUN_00102210); the status line's saves (take01's three, whatever was written), the zone's
/// pre-movies, then LOADING and the zone.
fn begin(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, (cm, strings): (&CampaignMenus, &HashMap<u32, String>),
         (keep, campaign): (&mut ProfileParams, &mut super::super::flags::Campaign), next: &mut NextState<super::super::AppState>) {
    let (flags, save) = match &menu.path.chosen {
        Some(c) => (c.flags.clone(), Some(c.name.clone())),
        None => (cm.default_flags.clone(), None),
    };
    let Some((mission_id, zone, file)) = campaign_saves::start_level(&cm.missions, &flags) else {
        eprintln!("menu: the campaign has no mission to start");
        play(commands, sfx, SND_ERROR);
        return;
    };
    let n = cm.difficulties[menu.path.difficulty.min(2)];
    campaign.start(flags, save.clone(), n);
    let (_, wrote) = campaign_saves::restart(campaign, &cm.missions, &cm.default_flags, &mut keep.saves, &file);
    let profile = keep.profiles.current().name.clone();
    let kept_last = campaign_saves::played(&mut keep.global, &mut keep.saves, save.as_deref(), &profile);
    for (text, secs) in [(mission::S_SAVING, 1.0), (mission::S_SAVING_CAMPAIGN, 1.0), (mission::S_SAVING, 0.5)] {
        keep.console.say(&string(strings, text), secs);
    }
    if std::env::var("BF_MISSION_LOG").is_ok() {
        let saved = |w: bool| if w { "saved" } else { "not saved" };
        println!("menu: the campaign {:?} at difficulty {n}: mission h_{mission_id:08x}, {file} (zone {zone}); the campaign {}, the last played {}",
                 save.as_deref().unwrap_or(""), saved(wrote), saved(kept_last));
    }
    play(commands, sfx, SND_SELECT);
    briefing::start(commands, next, mission_id, zone, List::Pre, Then::Zone(file));
}

/// What the path's animations (`Animations::run`) move: the texts and fills that slide, fade, type and
/// echo, and the typed titles' clicks (their sounds and the letters clicked so far).
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub(super) struct Animations<'w, 's> {
    commands: Commands<'w, 's>,
    sfx: Option<Res<'w, Sfx>>,
    clicked: ResMut<'w, Clicked>,
    texts: Query<'w, 's, (&'static mut RecordText, Option<&'static SlideIn>, Option<&'static FadeIn>, Option<&'static Typed>, Option<&'static mut Echo>,
                          Option<&'static Pulse>)>,
    fills: Query<'w, 's, (&'static FadeFill, &'static mut BackgroundColor)>,
    cm: Option<Res<'w, CampaignMenus>>,
}

/// The path's animations (see the module notes) in the front end, on the menu's clock (`Animations::run`).
pub fn animate(time: Res<Time>, clock: Res<Clock>, mut a: Animations) {
    a.run(super::menu_clock(&time), clock.opened, clock.back);
}

impl Animations<'_, '_> {
    /// The path's animations at `now` on its host's clock, the shown screen having opened at `opened`
    /// (`back`: by a step back, play_menu.rs `Clock::back`): the texts sliding, fading (`fade_level`:
    /// their colour and alpha both) and typing in (`typed_letters`, a click a letter) as their screen
    /// opens, a title whole at once on a step back, the echoes growing and fading (then pulsing), the
    /// selected key's word pulsing. The front end's screens run them on its clock (`animate`), the
    /// OPTIONS screen over the paused game on the pause menu's (play_pause_settings.rs, #514).
    pub(super) fn run(&mut self, now: f32, opened: f32, back: bool) {
        let Animations { commands, sfx, clicked, texts, fills, cm } = self;
        animations(commands, sfx.as_deref(), clicked, texts, fills, cm.as_deref(), now, opened, back);
    }
}

/// `Animations::run`'s work (see there), on its parts.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn animations(commands: &mut Commands, sfx: Option<&Sfx>, clicked: &mut Clicked,
              texts: &mut Query<(&mut RecordText, Option<&SlideIn>, Option<&FadeIn>, Option<&Typed>, Option<&mut Echo>, Option<&Pulse>)>,
              fills: &mut Query<(&FadeFill, &mut BackgroundColor)>, cm: Option<&CampaignMenus>, now: f32, opened: f32, back: bool) {
    let t = now - opened;
    let fade = fade_level(t);
    if clicked.opened != opened {
        *clicked = Clicked { opened, letters: HashMap::new() };
    }
    let k = (t / SLIDE_TIME).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    for (mut r, slide, fade_in, typed, echo, pulse) in texts.iter_mut() {
        if let Some(s) = slide {
            let y = SLIDE_FROM + (s.home - SLIDE_FROM) * ease;
            if r.y != y {
                r.y = y;
            }
        }
        if fade_in.is_some() && (r.alpha != fade || r.bright != fade) {
            r.alpha = fade;
            r.bright = fade;
        }
        if let Some(Typed(full)) = typed {
            let done = clicked.letters.entry(full.clone()).or_insert(0);
            let (shown, clicks) = type_on(t, full.chars().count(), back, done);
            if let Some(sfx) = sfx {
                for _ in 0..clicks {
                    play(commands, sfx, SND_OPEN);
                }
            }
            let text: String = full.chars().take(shown).collect();
            if r.text != text {
                r.text = text;
            }
        }
        if let Some(mut e) = echo {
            let k = e.step(now);
            let scale = 1.0 + (ECHO_SCALE - 1.0) * k;
            let [cr, cg, cb, ca] = ECHO_COLOR;
            let colour = Color::srgba_u8(cr, cg, cb, ca).with_alpha(ca as f32 / 255.0 * (1.0 - k));
            r.scale = scale;
            r.y = e.centre.y - r.record.height() * scale * 0.5;
            if r.colours.first() != Some(&colour) {
                r.colours = vec![colour];
                r.redraw();
            }
        }
        if pulse.is_some() {
            let style = cm.and_then(|cm| cm.menus.menus.get(&M_NAME)).and_then(|m| m.items.iter().find(|i| matches!(i.kind, ItemKind::Keyboard(_))))
                .and_then(|i| cm.and_then(|cm| cm.menus.styles.get(&i.style)).cloned()).unwrap_or_default();
            let (lo, hi) = (style.disabled.unwrap_or([100, 100, 100, 200]), style.selected.unwrap_or([255; 4]));
            let phase = (t % KEY_PULSE) / KEY_PULSE;
            let k = if phase < 0.5 { phase * 2.0 } else { 2.0 - phase * 2.0 };
            let mix = |a: u8, b: u8| a as f32 + (b as f32 - a as f32) * k;
            let colour = Color::srgba_u8(mix(lo[0], hi[0]) as u8, mix(lo[1], hi[1]) as u8, mix(lo[2], hi[2]) as u8, mix(lo[3], hi[3]) as u8);
            if r.colours.first() != Some(&colour) {
                r.colours = vec![colour];
                r.redraw();
            }
        }
    }
    for (f, mut c) in fills.iter_mut() {
        let want = faded(f.0, fade);
        if c.0 != want {
            c.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::menus::Key;

    /// ENTER NAME's keys from the data's layout: ten 40-unit slots a row, centred in the 420-unit
    /// item, five rows under the 38-unit field (take01: the first key at (105.3, 168), 36 wide).
    #[test]
    fn keys_sit_where_take01_has_them() {
        let kb = Keyboard { field: 38.0, slot: 40.0, longest: 12, across: 10, rows: 5,
                            keys: vec![Key { label: 0, slot: 0, width: 1 }, Key { label: 0, slot: 47, width: 3 }] };
        let boxes = key_boxes(&kb, Vec2::new(94.0, 124.0), Vec2::new(420.0, 248.0));
        assert!((boxes[0].0.x - 105.3).abs() < 1.5, "{:?}", boxes[0]);
        assert!((boxes[0].0.y - 168.0).abs() < 1.5, "{:?}", boxes[0]);
        assert_eq!(boxes[0].1, Vec2::new(36.0, 36.0));
        // DONE: 3 slots from the eighth of the last row (take01: 385-502 across)
        assert!((boxes[1].0.x - 385.3).abs() < 1.5 && (boxes[1].1.x - 116.0).abs() < 1.5, "{:?}", boxes[1]);
    }

    /// A typed title (#507 finding 2, D7): no letter as its screen opens, the first at 0.125 s, one
    /// more every 0.125 s; at the capture's 15 frames a second "OPTIONS" (7 letters) is whole on
    /// frame 14 (0.933 s), and the clicks (`type_on`, as `animate` gives them) come one a letter, at
    /// the frame its letter shows, with none again for a screen made again part-way (the letters
    /// clicked are kept). On a step back the title is whole at once, without a click (finding 4).
    #[test]
    fn a_title_types_a_letter_a_step_and_clicks_once_a_letter() {
        assert_eq!(typed_letters(0.0, 7), 0);
        assert_eq!(typed_letters(0.124, 7), 0);
        assert_eq!(typed_letters(0.125, 7), 1);
        assert_eq!(typed_letters(0.25, 7), 2);
        assert_eq!(typed_letters(10.0, 7), 7);
        let dt = 1.0 / 15.0;
        let shown: Vec<usize> = (0..16).map(|f| typed_letters(f as f32 * dt, 7)).collect();
        assert_eq!(shown, [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]);
        let (mut done, mut clicks) = (0, vec![]);
        for f in 0..30 {
            let (_, n) = type_on(f as f32 * dt, 7, false, &mut done);
            clicks.extend((0..n).map(|_| f));
            if f == 5 {
                // the same frame again (a screen made again): nothing more
                assert_eq!(type_on(f as f32 * dt, 7, false, &mut done), (2, 0));
            }
        }
        assert_eq!(clicks, [2, 4, 6, 8, 10, 12, 14]);
        let mut done = 0;
        assert_eq!(type_on(0.0, 7, true, &mut done), (7, 0));
        assert_eq!(type_on(0.5, 7, true, &mut done), (7, 0));
    }

    /// The color-anim's level (D7): 0 to 1 over 0.5 s, and the colour with it, all four of red, green,
    /// blue and alpha (from 0 0 0 0), whole at the end.
    #[test]
    fn a_fade_runs_the_colour_up_from_black() {
        assert_eq!(fade_level(-0.1), 0.0);
        assert_eq!(fade_level(0.25), 0.5);
        assert_eq!(fade_level(0.6), 1.0);
        let c = Color::srgba(0.6, 0.8, 1.0, 0.5);
        let half = faded(c, 0.5).to_srgba();
        assert!((half.red - 0.3).abs() < 1e-6 && (half.green - 0.4).abs() < 1e-6 && (half.blue - 0.5).abs() < 1e-6 && (half.alpha - 0.25).abs() < 1e-6);
        assert_eq!(faded(c, 1.0), c);
    }

    /// An echo made again from a running one's phase (#507: the OPTIONS screen's tab, as its rows
    /// change) runs on frame for frame as the first would have. A start worked out from when the line
    /// was selected wouldn't: each pulse starts at the first frame past the last's end, so at the
    /// capture's 15 frames a second a 0.3 s pulse takes 5 frames (0.333 s), and by 5.9 s the running
    /// echo's start is 5.867 s where the worked-out one's is 5.9.
    #[test]
    fn an_echo_carries_on_across_a_rebuild() {
        let dt = 1.0 / 15.0;
        let mut first = Echo { centre: Vec2::ZERO, born: 0.0, pulsing: false };
        let mut copy = None;
        for f in 1..90 {
            let now = f as f32 * dt;
            if f == 40 {
                copy = Some(Echo { centre: Vec2::ZERO, born: first.born, pulsing: first.pulsing });
                assert_eq!(copy.as_ref().map(Echo::phase), Some(first.phase()));
            }
            let k = first.step(now);
            if let Some(c) = copy.as_mut() {
                assert_eq!(c.step(now), k, "frame {f}");
            }
        }
        let (born, pulsing) = first.phase();
        let worked_out = ECHO_TIME + ((89.0 * dt - ECHO_TIME) / ECHO_PULSE).floor() * ECHO_PULSE;
        assert!(pulsing && born == 88.0 * dt && (worked_out - 5.9).abs() < 1e-4, "{born} {worked_out}");
    }

    /// SELECT CAMPAIGN's window (0x102e60) over 33 rows, 6 shown: it opens at the top on the first row,
    /// stays while the pick moves inside it, moves a row for each step past its bottom edge and back
    /// past its top; a list that opens on row 20 shows it at the bottom; the same row again keeps the
    /// window, and a pick past the end stops on the last row.
    #[test]
    fn the_list_window_moves_at_its_edges() {
        let mut w = ListWindow::default();
        w.pick(0, 33, 6);
        assert_eq!((w.top(), w.place), (0, 0));
        for to in 1..=5 {
            w.pick(to, 33, 6);
        }
        assert_eq!((w.top(), w.place), (0, 5), "the sixth row is still inside");
        w.pick(8, 33, 6);
        assert_eq!((w.top(), w.place), (3, 5));
        w.pick(7, 33, 6);
        assert_eq!((w.top(), w.place), (3, 4), "up inside the window");
        w.pick(0, 33, 6);
        assert_eq!((w.top(), w.place), (0, 0));
        let mut fresh = ListWindow::default();
        fresh.pick(19, 33, 6);
        assert_eq!((fresh.top(), fresh.place), (14, 5));
        fresh.pick(19, 33, 6);
        assert_eq!((fresh.top(), fresh.place), (14, 5));
        fresh.pick(40, 33, 6);
        assert_eq!((fresh.index, fresh.top()), (32, 27));
    }
}
